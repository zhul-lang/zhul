/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：XMC4800（CPU CM4，优先级位宽 6） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t ACTLR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t SYST_CSR;
  volatile uint32_t SYST_RVR;
  volatile uint32_t SYST_CVR;
  volatile uint32_t SYST_CALIB;
  volatile uint32_t RESERVED_20[56];
  volatile uint32_t NVIC_ISER0;
  volatile uint32_t NVIC_ISER1;
  volatile uint32_t NVIC_ISER2;
  volatile uint32_t NVIC_ISER3;
  volatile uint32_t RESERVED_110[28];
  volatile uint32_t NVIC_ICER0;
  volatile uint32_t NVIC_ICER1;
  volatile uint32_t NVIC_ICER2;
  volatile uint32_t NVIC_ICER3;
  volatile uint32_t RESERVED_190[28];
  volatile uint32_t NVIC_ISPR0;
  volatile uint32_t NVIC_ISPR1;
  volatile uint32_t NVIC_ISPR2;
  volatile uint32_t NVIC_ISPR3;
  volatile uint32_t RESERVED_210[28];
  volatile uint32_t NVIC_ICPR0;
  volatile uint32_t NVIC_ICPR1;
  volatile uint32_t NVIC_ICPR2;
  volatile uint32_t NVIC_ICPR3;
  volatile uint32_t RESERVED_290[28];
  volatile uint32_t NVIC_IABR0;
  volatile uint32_t NVIC_IABR1;
  volatile uint32_t NVIC_IABR2;
  volatile uint32_t NVIC_IABR3;
  volatile uint32_t RESERVED_310[60];
  volatile uint32_t NVIC_IPR0;
  volatile uint32_t NVIC_IPR1;
  volatile uint32_t NVIC_IPR2;
  volatile uint32_t NVIC_IPR3;
  volatile uint32_t NVIC_IPR4;
  volatile uint32_t NVIC_IPR5;
  volatile uint32_t NVIC_IPR6;
  volatile uint32_t NVIC_IPR7;
  volatile uint32_t NVIC_IPR8;
  volatile uint32_t NVIC_IPR9;
  volatile uint32_t NVIC_IPR10;
  volatile uint32_t NVIC_IPR11;
  volatile uint32_t NVIC_IPR12;
  volatile uint32_t NVIC_IPR13;
  volatile uint32_t NVIC_IPR14;
  volatile uint32_t NVIC_IPR15;
  volatile uint32_t NVIC_IPR16;
  volatile uint32_t NVIC_IPR17;
  volatile uint32_t NVIC_IPR18;
  volatile uint32_t NVIC_IPR19;
  volatile uint32_t NVIC_IPR20;
  volatile uint32_t NVIC_IPR21;
  volatile uint32_t NVIC_IPR22;
  volatile uint32_t NVIC_IPR23;
  volatile uint32_t NVIC_IPR24;
  volatile uint32_t NVIC_IPR25;
  volatile uint32_t NVIC_IPR26;
  volatile uint32_t NVIC_IPR27;
  volatile uint32_t RESERVED_470[548];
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
  volatile uint32_t RESERVED_D30;
  volatile uint32_t MMFAR;
  volatile uint32_t BFAR;
  volatile uint32_t AFSR;
  volatile uint32_t RESERVED_D40[18];
  volatile uint32_t CPACR;
  volatile uint32_t RESERVED_D8C;
  volatile uint32_t MPU_TYPE;
  volatile uint32_t MPU_CTRL;
  volatile uint32_t MPU_RNR;
  volatile uint32_t MPU_RBAR;
  volatile uint32_t MPU_RASR;
  volatile uint32_t MPU_RBAR_A1;
  volatile uint32_t MPU_RASR_A1;
  volatile uint32_t MPU_RBAR_A2;
  volatile uint32_t MPU_RASR_A2;
  volatile uint32_t MPU_RBAR_A3;
  volatile uint32_t MPU_RASR_A3;
  volatile uint32_t RESERVED_DBC[81];
  volatile uint32_t STIR;
  volatile uint32_t RESERVED_F04[12];
  volatile uint32_t FPCCR;
  volatile uint32_t FPCAR;
  volatile uint32_t FPDSCR;
} zl_ppb_t;

#define ZL_PPB ((zl_ppb_t *)0xE000E000u)
typedef struct {
  volatile uint32_t OVRSTAT;
  volatile uint32_t OVRCLR;
  volatile uint32_t SRSEL0;
  volatile uint32_t SRSEL1;
  volatile uint32_t LNEN;
} zl_dlr_t;

#define ZL_DLR ((zl_dlr_t *)0x50004900u)
typedef struct {
  volatile uint32_t EXISEL;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t EXICON_0_;
  volatile uint32_t EXICON_1_;
  volatile uint32_t EXICON_2_;
  volatile uint32_t EXICON_3_;
  volatile uint32_t EXOCON_0_;
  volatile uint32_t EXOCON_1_;
  volatile uint32_t EXOCON_2_;
  volatile uint32_t EXOCON_3_;
} zl_eru0_t;

#define ZL_ERU0 ((zl_eru0_t *)0x50004800u)
#define ZL_ERU1 ((zl_eru0_t *)0x40044000u)
typedef struct {
  volatile uint32_t RAWTFR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t RAWBLOCK;
  volatile uint32_t RESERVED_C;
  volatile uint32_t RAWSRCTRAN;
  volatile uint32_t RESERVED_14;
  volatile uint32_t RAWDSTTRAN;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t RAWERR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t STATUSTFR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t STATUSBLOCK;
  volatile uint32_t RESERVED_34;
  volatile uint32_t STATUSSRCTRAN;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t STATUSDSTTRAN;
  volatile uint32_t RESERVED_44;
  volatile uint32_t STATUSERR;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t MASKTFR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t MASKBLOCK;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t MASKSRCTRAN;
  volatile uint32_t RESERVED_64;
  volatile uint32_t MASKDSTTRAN;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t MASKERR;
  volatile uint32_t RESERVED_74;
  volatile uint32_t CLEARTFR;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t CLEARBLOCK;
  volatile uint32_t RESERVED_84;
  volatile uint32_t CLEARSRCTRAN;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t CLEARDSTTRAN;
  volatile uint32_t RESERVED_94;
  volatile uint32_t CLEARERR;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t STATUSINT;
  volatile uint32_t RESERVED_A4;
  volatile uint32_t REQSRCREG;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t REQDSTREG;
  volatile uint32_t RESERVED_B4;
  volatile uint32_t SGLREQSRCREG;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t SGLREQDSTREG;
  volatile uint32_t RESERVED_C4;
  volatile uint32_t LSTSRCREG;
  volatile uint32_t RESERVED_CC;
  volatile uint32_t LSTDSTREG;
  volatile uint32_t RESERVED_D4;
  volatile uint32_t DMACFGREG;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t CHENREG;
  volatile uint32_t RESERVED_E4;
  volatile uint32_t ID;
  volatile uint32_t RESERVED_EC[19];
  volatile uint32_t TYPE;
  volatile uint32_t VERSION;
} zl_gpdma0_t;

#define ZL_GPDMA0 ((zl_gpdma0_t *)0x500142C0u)
typedef struct {
  volatile uint32_t SAR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t DAR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t LLP;
  volatile uint32_t RESERVED_14;
  volatile uint32_t CTLL;
  volatile uint32_t CTLH;
  volatile uint32_t SSTAT;
  volatile uint32_t RESERVED_24;
  volatile uint32_t DSTAT;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t SSTATAR;
  volatile uint32_t RESERVED_34;
  volatile uint32_t DSTATAR;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t CFGL;
  volatile uint32_t CFGH;
  volatile uint32_t SGR;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t DSR;
} zl_gpdma0_ch0_t;

#define ZL_GPDMA0_CH0 ((zl_gpdma0_ch0_t *)0x50014000u)
#define ZL_GPDMA0_CH1 ((zl_gpdma0_ch0_t *)0x50014058u)
typedef struct {
  volatile uint32_t SAR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t DAR;
  volatile uint32_t RESERVED_C[3];
  volatile uint32_t CTLL;
  volatile uint32_t CTLH;
  volatile uint32_t RESERVED_20[8];
  volatile uint32_t CFGL;
  volatile uint32_t CFGH;
} zl_gpdma0_ch2_t;

#define ZL_GPDMA0_CH2 ((zl_gpdma0_ch2_t *)0x500140B0u)
#define ZL_GPDMA0_CH3 ((zl_gpdma0_ch2_t *)0x50014108u)
#define ZL_GPDMA0_CH4 ((zl_gpdma0_ch2_t *)0x50014160u)
#define ZL_GPDMA0_CH5 ((zl_gpdma0_ch2_t *)0x500141B8u)
#define ZL_GPDMA0_CH6 ((zl_gpdma0_ch2_t *)0x50014210u)
#define ZL_GPDMA0_CH7 ((zl_gpdma0_ch2_t *)0x50014268u)
#define ZL_GPDMA1 ((zl_gpdma0_t *)0x500182C0u)
#define ZL_GPDMA1_CH0 ((zl_gpdma0_ch2_t *)0x50018000u)
#define ZL_GPDMA1_CH1 ((zl_gpdma0_ch2_t *)0x50018058u)
#define ZL_GPDMA1_CH2 ((zl_gpdma0_ch2_t *)0x500180B0u)
#define ZL_GPDMA1_CH3 ((zl_gpdma0_ch2_t *)0x50018108u)
typedef struct {
  volatile uint32_t CLC;
  volatile uint32_t RESERVED_4;
  volatile uint32_t ID;
} zl_fce_t;

#define ZL_FCE ((zl_fce_t *)0x50020000u)
typedef struct {
  volatile uint32_t IR;
  volatile uint32_t RES;
  volatile uint32_t CFG;
  volatile uint32_t STS;
  volatile uint32_t LENGTH;
  volatile uint32_t CHECK;
  volatile uint32_t CRC;
  volatile uint32_t CTR;
} zl_fce_ke0_t;

#define ZL_FCE_KE0 ((zl_fce_ke0_t *)0x50020020u)
#define ZL_FCE_KE1 ((zl_fce_ke0_t *)0x50020040u)
#define ZL_FCE_KE2 ((zl_fce_ke0_t *)0x50020060u)
#define ZL_FCE_KE3 ((zl_fce_ke0_t *)0x50020080u)
typedef struct {
  volatile uint32_t STS;
  volatile uint32_t WADDR;
} zl_pba0_t;

#define ZL_PBA0 ((zl_pba0_t *)0x40000000u)
#define ZL_PBA1 ((zl_pba0_t *)0x48000000u)
typedef struct {
  volatile uint32_t RESERVED_0[1026];
  volatile uint32_t ID;
  volatile uint32_t RESERVED_100C;
  volatile uint32_t FSR;
  volatile uint32_t FCON;
  volatile uint32_t MARP;
  volatile uint32_t RESERVED_101C;
  volatile uint32_t PROCON0;
  volatile uint32_t PROCON1;
  volatile uint32_t PROCON2;
} zl_flash0_t;

#define ZL_FLASH0 ((zl_flash0_t *)0x58001000u)
typedef struct {
  volatile uint32_t PCON;
} zl_pref_t;

#define ZL_PREF ((zl_pref_t *)0x58004000u)
typedef struct {
  volatile uint32_t ID;
} zl_pmu0_t;

#define ZL_PMU0 ((zl_pmu0_t *)0x58000508u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t CTR;
  volatile uint32_t SRV;
  volatile uint32_t TIM;
  volatile uint32_t WLB;
  volatile uint32_t WUB;
  volatile uint32_t WDTSTS;
  volatile uint32_t WDTCLR;
} zl_wdt_t;

#define ZL_WDT ((zl_wdt_t *)0x50008000u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t CTR;
  volatile uint32_t RAWSTAT;
  volatile uint32_t STSSR;
  volatile uint32_t MSKSR;
  volatile uint32_t CLRSR;
  volatile uint32_t ATIM0;
  volatile uint32_t ATIM1;
  volatile uint32_t TIM0;
  volatile uint32_t TIM1;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x50004A00u)
typedef struct {
  volatile uint32_t CLKSTAT;
  volatile uint32_t CLKSET;
  volatile uint32_t CLKCLR;
  volatile uint32_t SYSCLKCR;
  volatile uint32_t CPUCLKCR;
  volatile uint32_t PBCLKCR;
  volatile uint32_t USBCLKCR;
  volatile uint32_t EBUCLKCR;
  volatile uint32_t CCUCLKCR;
  volatile uint32_t WDTCLKCR;
  volatile uint32_t EXTCLKCR;
  volatile uint32_t MLINKCLKCR;
  volatile uint32_t SLEEPCR;
  volatile uint32_t DSLEEPCR;
  volatile uint32_t ECATCLKCR;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t CGATSTAT0;
  volatile uint32_t CGATSET0;
  volatile uint32_t CGATCLR0;
  volatile uint32_t CGATSTAT1;
  volatile uint32_t CGATSET1;
  volatile uint32_t CGATCLR1;
  volatile uint32_t CGATSTAT2;
  volatile uint32_t CGATSET2;
  volatile uint32_t CGATCLR2;
  volatile uint32_t CGATSTAT3;
  volatile uint32_t CGATSET3;
  volatile uint32_t CGATCLR3;
} zl_scu_clk_t;

#define ZL_SCU_CLK ((zl_scu_clk_t *)0x50004600u)
typedef struct {
  volatile uint32_t OSCHPSTAT;
  volatile uint32_t OSCHPCTRL;
  volatile uint32_t RESERVED_8;
  volatile uint32_t CLKCALCONST;
} zl_scu_osc_t;

#define ZL_SCU_OSC ((zl_scu_osc_t *)0x50004700u)
typedef struct {
  volatile uint32_t PLLSTAT;
  volatile uint32_t PLLCON0;
  volatile uint32_t PLLCON1;
  volatile uint32_t PLLCON2;
  volatile uint32_t USBPLLSTAT;
  volatile uint32_t USBPLLCON;
  volatile uint32_t RESERVED_18[4];
  volatile uint32_t CLKMXSTAT;
} zl_scu_pll_t;

#define ZL_SCU_PLL ((zl_scu_pll_t *)0x50004710u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t IDCHIP;
  volatile uint32_t IDMANUF;
  volatile uint32_t RESERVED_C;
  volatile uint32_t STCON;
  volatile uint32_t RESERVED_14[6];
  volatile uint32_t GPR0;
  volatile uint32_t GPR1;
  volatile uint32_t RESERVED_34[6];
  volatile uint32_t CCUCON;
  volatile uint32_t RESERVED_50[15];
  volatile uint32_t DTSCON;
  volatile uint32_t DTSSTAT;
  volatile uint32_t RESERVED_94[2];
  volatile uint32_t SDMMCDEL;
  volatile uint32_t G0ORCEN;
  volatile uint32_t G1ORCEN;
  volatile uint32_t RESERVED_A8[7];
  volatile uint32_t MIRRSTS;
  volatile uint32_t RMACR;
  volatile uint32_t RMDATA;
} zl_scu_general_t;

#define ZL_SCU_GENERAL ((zl_scu_general_t *)0x50004000u)
typedef struct {
  volatile uint32_t SRSTAT;
  volatile uint32_t SRRAW;
  volatile uint32_t SRMSK;
  volatile uint32_t SRCLR;
  volatile uint32_t SRSET;
  volatile uint32_t NMIREQEN;
} zl_scu_interrupt_t;

#define ZL_SCU_INTERRUPT ((zl_scu_interrupt_t *)0x50004074u)
typedef struct {
  volatile uint32_t PEEN;
  volatile uint32_t MCHKCON;
  volatile uint32_t PETE;
  volatile uint32_t PERSTEN;
  volatile uint32_t RESERVED_10;
  volatile uint32_t PEFLAG;
  volatile uint32_t PMTPR;
  volatile uint32_t PMTSR;
} zl_scu_parity_t;

#define ZL_SCU_PARITY ((zl_scu_parity_t *)0x5000413Cu)
typedef struct {
  volatile uint32_t TRAPSTAT;
  volatile uint32_t TRAPRAW;
  volatile uint32_t TRAPDIS;
  volatile uint32_t TRAPCLR;
  volatile uint32_t TRAPSET;
} zl_scu_trap_t;

#define ZL_SCU_TRAP ((zl_scu_trap_t *)0x50004160u)
typedef struct {
  volatile uint32_t HDSTAT;
  volatile uint32_t HDCLR;
  volatile uint32_t HDSET;
  volatile uint32_t HDCR;
  volatile uint32_t RESERVED_10;
  volatile uint32_t OSCSICTRL;
  volatile uint32_t OSCULSTAT;
  volatile uint32_t OSCULCTRL;
} zl_scu_hibernate_t;

#define ZL_SCU_HIBERNATE ((zl_scu_hibernate_t *)0x50004300u)
typedef struct {
  volatile uint32_t PWRSTAT;
  volatile uint32_t PWRSET;
  volatile uint32_t PWRCLR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t EVRSTAT;
  volatile uint32_t EVRVADCSTAT;
  volatile uint32_t RESERVED_18[5];
  volatile uint32_t PWRMON;
} zl_scu_power_t;

#define ZL_SCU_POWER ((zl_scu_power_t *)0x50004200u)
typedef struct {
  volatile uint32_t RSTSTAT;
  volatile uint32_t RSTSET;
  volatile uint32_t RSTCLR;
  volatile uint32_t PRSTAT0;
  volatile uint32_t PRSET0;
  volatile uint32_t PRCLR0;
  volatile uint32_t PRSTAT1;
  volatile uint32_t PRSET1;
  volatile uint32_t PRCLR1;
  volatile uint32_t PRSTAT2;
  volatile uint32_t PRSET2;
  volatile uint32_t PRCLR2;
  volatile uint32_t PRSTAT3;
  volatile uint32_t PRSET3;
  volatile uint32_t PRCLR3;
} zl_scu_reset_t;

#define ZL_SCU_RESET ((zl_scu_reset_t *)0x50004400u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t GLOBCTL;
  volatile uint32_t FNCTL;
  volatile uint32_t EVFR;
  volatile uint32_t TSVAL;
  volatile uint32_t LINE0;
  volatile uint32_t LINE1;
  volatile uint32_t LDCMP0;
  volatile uint32_t LDCMP1;
  volatile uint32_t TSCMP0;
  volatile uint32_t TSCMP1;
} zl_ledts0_t;

#define ZL_LEDTS0 ((zl_ledts0_t *)0x48010000u)
typedef struct {
  volatile uint32_t SDMMC_CON;
} zl_sdmmc_con_t;

#define ZL_SDMMC_CON ((zl_sdmmc_con_t *)0x500040B4u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t ARGUMENT1;
  volatile uint32_t RESERVED_C;
  volatile uint32_t RESPONSE0;
  volatile uint32_t RESPONSE2;
  volatile uint32_t RESPONSE4;
  volatile uint32_t RESPONSE6;
  volatile uint32_t DATA_BUFFER;
  volatile uint32_t PRESENT_STATE;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t CAPABILITIES;
  volatile uint32_t CAPABILITIES_HI;
  volatile uint32_t MAX_CURRENT_CAP;
  volatile uint32_t RESERVED_4C[10];
  volatile uint32_t DEBUG_SEL;
} zl_sdmmc_t;

/* SDMMC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BLOCK_SIZE@0x4(16 位)、BLOCK_COUNT@0x6(16 位)、TRANSFER_MODE@0xC(16 位)、COMMAND@0xE(16 位)、HOST_CTRL@0x28(8 位)、POWER_CTRL@0x29(8 位)、BLOCK_GAP_CTRL@0x2A(8 位)、WAKEUP_CTRL@0x2B(8 位)、CLOCK_CTRL@0x2C(16 位)、TIMEOUT_CTRL@0x2E(8 位)、SW_RESET@0x2F(8 位)、INT_STATUS_NORM@0x30(16 位)、INT_STATUS_ERR@0x32(16 位)、EN_INT_STATUS_NORM@0x34(16 位)、EN_INT_STATUS_ERR@0x36(16 位)、EN_INT_SIGNAL_NORM@0x38(16 位)、EN_INT_SIGNAL_ERR@0x3A(16 位)、ACMD_ERR_STATUS@0x3C(16 位)、FORCE_EVENT_ACMD_ERR_STATUS@0x50(16 位)、FORCE_EVENT_ERR_STATUS@0x52(16 位)、SLOT_INT_STATUS@0xFC(16 位)
 */
#define ZL_SDMMC ((zl_sdmmc_t *)0x4801C000u)
typedef struct {
  volatile uint32_t CLC;
  volatile uint32_t MODCON;
  volatile uint32_t ID;
  volatile uint32_t USERCON;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t ADDRSEL0;
  volatile uint32_t ADDRSEL1;
  volatile uint32_t ADDRSEL2;
  volatile uint32_t ADDRSEL3;
  volatile uint32_t BUSRCON0;
  volatile uint32_t BUSRAP0;
  volatile uint32_t BUSWCON0;
  volatile uint32_t BUSWAP0;
  volatile uint32_t BUSRCON1;
  volatile uint32_t BUSRAP1;
  volatile uint32_t BUSWCON1;
  volatile uint32_t BUSWAP1;
  volatile uint32_t BUSRCON2;
  volatile uint32_t BUSRAP2;
  volatile uint32_t BUSWCON2;
  volatile uint32_t BUSWAP2;
  volatile uint32_t BUSRCON3;
  volatile uint32_t BUSRAP3;
  volatile uint32_t BUSWCON3;
  volatile uint32_t BUSWAP3;
  volatile uint32_t SDRMCON;
  volatile uint32_t SDRMOD;
  volatile uint32_t SDRMREF;
  volatile uint32_t SDRSTAT;
} zl_ebu_t;

#define ZL_EBU ((zl_ebu_t *)0x58008000u)
typedef struct {
  volatile uint32_t ETH0_CON;
} zl_eth0_con_t;

#define ZL_ETH0_CON ((zl_eth0_con_t *)0x50004040u)
typedef struct {
  volatile uint32_t MAC_CONFIGURATION;
  volatile uint32_t MAC_FRAME_FILTER;
  volatile uint32_t HASH_TABLE_HIGH;
  volatile uint32_t HASH_TABLE_LOW;
  volatile uint32_t GMII_ADDRESS;
  volatile uint32_t GMII_DATA;
  volatile uint32_t FLOW_CONTROL;
  volatile uint32_t VLAN_TAG;
  volatile uint32_t VERSION;
  volatile uint32_t DEBUG;
  volatile uint32_t REMOTE_WAKE_UP_FRAME_FILTER;
  volatile uint32_t PMT_CONTROL_STATUS;
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t INTERRUPT_STATUS;
  volatile uint32_t INTERRUPT_MASK;
  volatile uint32_t MAC_ADDRESS0_HIGH;
  volatile uint32_t MAC_ADDRESS0_LOW;
  volatile uint32_t MAC_ADDRESS1_HIGH;
  volatile uint32_t MAC_ADDRESS1_LOW;
  volatile uint32_t MAC_ADDRESS2_HIGH;
  volatile uint32_t MAC_ADDRESS2_LOW;
  volatile uint32_t MAC_ADDRESS3_HIGH;
  volatile uint32_t MAC_ADDRESS3_LOW;
  volatile uint32_t RESERVED_60[40];
  volatile uint32_t MMC_CONTROL;
  volatile uint32_t MMC_RECEIVE_INTERRUPT;
  volatile uint32_t MMC_TRANSMIT_INTERRUPT;
  volatile uint32_t MMC_RECEIVE_INTERRUPT_MASK;
  volatile uint32_t MMC_TRANSMIT_INTERRUPT_MASK;
  volatile uint32_t TX_OCTET_COUNT_GOOD_BAD;
  volatile uint32_t TX_FRAME_COUNT_GOOD_BAD;
  volatile uint32_t TX_BROADCAST_FRAMES_GOOD;
  volatile uint32_t TX_MULTICAST_FRAMES_GOOD;
  volatile uint32_t TX_64OCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t TX_65TO127OCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t TX_128TO255OCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t TX_256TO511OCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t TX_512TO1023OCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t TX_1024TOMAXOCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t TX_UNICAST_FRAMES_GOOD_BAD;
  volatile uint32_t TX_MULTICAST_FRAMES_GOOD_BAD;
  volatile uint32_t TX_BROADCAST_FRAMES_GOOD_BAD;
  volatile uint32_t TX_UNDERFLOW_ERROR_FRAMES;
  volatile uint32_t TX_SINGLE_COLLISION_GOOD_FRAMES;
  volatile uint32_t TX_MULTIPLE_COLLISION_GOOD_FRAMES;
  volatile uint32_t TX_DEFERRED_FRAMES;
  volatile uint32_t TX_LATE_COLLISION_FRAMES;
  volatile uint32_t TX_EXCESSIVE_COLLISION_FRAMES;
  volatile uint32_t TX_CARRIER_ERROR_FRAMES;
  volatile uint32_t TX_OCTET_COUNT_GOOD;
  volatile uint32_t TX_FRAME_COUNT_GOOD;
  volatile uint32_t TX_EXCESSIVE_DEFERRAL_ERROR;
  volatile uint32_t TX_PAUSE_FRAMES;
  volatile uint32_t TX_VLAN_FRAMES_GOOD;
  volatile uint32_t TX_OSIZE_FRAMES_GOOD;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t RX_FRAMES_COUNT_GOOD_BAD;
  volatile uint32_t RX_OCTET_COUNT_GOOD_BAD;
  volatile uint32_t RX_OCTET_COUNT_GOOD;
  volatile uint32_t RX_BROADCAST_FRAMES_GOOD;
  volatile uint32_t RX_MULTICAST_FRAMES_GOOD;
  volatile uint32_t RX_CRC_ERROR_FRAMES;
  volatile uint32_t RX_ALIGNMENT_ERROR_FRAMES;
  volatile uint32_t RX_RUNT_ERROR_FRAMES;
  volatile uint32_t RX_JABBER_ERROR_FRAMES;
  volatile uint32_t RX_UNDERSIZE_FRAMES_GOOD;
  volatile uint32_t RX_OVERSIZE_FRAMES_GOOD;
  volatile uint32_t RX_64OCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t RX_65TO127OCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t RX_128TO255OCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t RX_256TO511OCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t RX_512TO1023OCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t RX_1024TOMAXOCTETS_FRAMES_GOOD_BAD;
  volatile uint32_t RX_UNICAST_FRAMES_GOOD;
  volatile uint32_t RX_LENGTH_ERROR_FRAMES;
  volatile uint32_t RX_OUT_OF_RANGE_TYPE_FRAMES;
  volatile uint32_t RX_PAUSE_FRAMES;
  volatile uint32_t RX_FIFO_OVERFLOW_FRAMES;
  volatile uint32_t RX_VLAN_FRAMES_GOOD_BAD;
  volatile uint32_t RX_WATCHDOG_ERROR_FRAMES;
  volatile uint32_t RX_RECEIVE_ERROR_FRAMES;
  volatile uint32_t RX_CONTROL_FRAMES_GOOD;
  volatile uint32_t RESERVED_1E8[6];
  volatile uint32_t MMC_IPC_RECEIVE_INTERRUPT_MASK;
  volatile uint32_t RESERVED_204;
  volatile uint32_t MMC_IPC_RECEIVE_INTERRUPT;
  volatile uint32_t RESERVED_20C;
  volatile uint32_t RXIPV4_GOOD_FRAMES;
  volatile uint32_t RXIPV4_HEADER_ERROR_FRAMES;
  volatile uint32_t RXIPV4_NO_PAYLOAD_FRAMES;
  volatile uint32_t RXIPV4_FRAGMENTED_FRAMES;
  volatile uint32_t RXIPV4_UDP_CHECKSUM_DISABLED_FRAMES;
  volatile uint32_t RXIPV6_GOOD_FRAMES;
  volatile uint32_t RXIPV6_HEADER_ERROR_FRAMES;
  volatile uint32_t RXIPV6_NO_PAYLOAD_FRAMES;
  volatile uint32_t RXUDP_GOOD_FRAMES;
  volatile uint32_t RXUDP_ERROR_FRAMES;
  volatile uint32_t RXTCP_GOOD_FRAMES;
  volatile uint32_t RXTCP_ERROR_FRAMES;
  volatile uint32_t RXICMP_GOOD_FRAMES;
  volatile uint32_t RXICMP_ERROR_FRAMES;
  volatile uint32_t RESERVED_248[2];
  volatile uint32_t RXIPV4_GOOD_OCTETS;
  volatile uint32_t RXIPV4_HEADER_ERROR_OCTETS;
  volatile uint32_t RXIPV4_NO_PAYLOAD_OCTETS;
  volatile uint32_t RXIPV4_FRAGMENTED_OCTETS;
  volatile uint32_t RXIPV4_UDP_CHECKSUM_DISABLE_OCTETS;
  volatile uint32_t RXIPV6_GOOD_OCTETS;
  volatile uint32_t RXIPV6_HEADER_ERROR_OCTETS;
  volatile uint32_t RXIPV6_NO_PAYLOAD_OCTETS;
  volatile uint32_t RXUDP_GOOD_OCTETS;
  volatile uint32_t RXUDP_ERROR_OCTETS;
  volatile uint32_t RXTCP_GOOD_OCTETS;
  volatile uint32_t RXTCP_ERROR_OCTETS;
  volatile uint32_t RXICMP_GOOD_OCTETS;
  volatile uint32_t RXICMP_ERROR_OCTETS;
  volatile uint32_t RESERVED_288[286];
  volatile uint32_t TIMESTAMP_CONTROL;
  volatile uint32_t SUB_SECOND_INCREMENT;
  volatile uint32_t SYSTEM_TIME_SECONDS;
  volatile uint32_t SYSTEM_TIME_NANOSECONDS;
  volatile uint32_t SYSTEM_TIME_SECONDS_UPDATE;
  volatile uint32_t SYSTEM_TIME_NANOSECONDS_UPDATE;
  volatile uint32_t TIMESTAMP_ADDEND;
  volatile uint32_t TARGET_TIME_SECONDS;
  volatile uint32_t TARGET_TIME_NANOSECONDS;
  volatile uint32_t SYSTEM_TIME_HIGHER_WORD_SECONDS;
  volatile uint32_t TIMESTAMP_STATUS;
  volatile uint32_t RESERVED_72C[565];
  volatile uint32_t BUS_MODE;
  volatile uint32_t TRANSMIT_POLL_DEMAND;
  volatile uint32_t RECEIVE_POLL_DEMAND;
  volatile uint32_t RECEIVE_DESCRIPTOR_LIST_ADDRESS;
  volatile uint32_t TRANSMIT_DESCRIPTOR_LIST_ADDRESS;
  volatile uint32_t STATUS;
  volatile uint32_t OPERATION_MODE;
  volatile uint32_t INTERRUPT_ENABLE;
  volatile uint32_t MISSED_FRAME_AND_BUFFER_OVERFLOW_COUNTER;
  volatile uint32_t RECEIVE_INTERRUPT_WATCHDOG_TIMER;
  volatile uint32_t RESERVED_1028;
  volatile uint32_t AHB_STATUS;
  volatile uint32_t RESERVED_1030[6];
  volatile uint32_t CURRENT_HOST_TRANSMIT_DESCRIPTOR;
  volatile uint32_t CURRENT_HOST_RECEIVE_DESCRIPTOR;
  volatile uint32_t CURRENT_HOST_TRANSMIT_BUFFER_ADDRESS;
  volatile uint32_t CURRENT_HOST_RECEIVE_BUFFER_ADDRESS;
  volatile uint32_t HW_FEATURE;
} zl_eth0_t;

#define ZL_ETH0 ((zl_eth0_t *)0x5000C000u)
typedef struct {
  volatile uint32_t CON;
  volatile uint32_t CONP0;
  volatile uint32_t CONP1;
} zl_ecat0_con_t;

#define ZL_ECAT0_CON ((zl_ecat0_con_t *)0x500041B0u)
typedef struct {
  volatile uint32_t RESERVED_0[64];
  volatile uint32_t ESC_DL_CONTROL;
  volatile uint32_t RESERVED_104[64];
  volatile uint32_t AL_EVENT_MASK;
  volatile uint32_t RESERVED_208[6];
  volatile uint32_t AL_EVENT_REQ;
  volatile uint32_t RESERVED_224[184];
  volatile uint32_t EEP_ADR;
  volatile uint32_t EEP_DATA_0_;
  volatile uint32_t EEP_DATA_1_;
  volatile uint32_t RESERVED_510[252];
  volatile uint32_t DC_RCV_TIME_PORT0;
  volatile uint32_t DC_RCV_TIME_PORT1;
  volatile uint32_t RESERVED_908[2];
  union {
    volatile uint32_t DC_SYS_TIME_0_;
    volatile uint32_t DC_SYS_TIME;
  };
  volatile uint32_t DC_SYS_TIME_1_;
  volatile uint32_t RECEIVE_TIME_PU_0_;
  volatile uint32_t RECEIVE_TIME_PU_1_;
  volatile uint32_t DC_SYS_TIME_OFFSET_0_;
  volatile uint32_t DC_SYS_TIME_OFFSET_1_;
  volatile uint32_t DC_SYS_TIME_DELAY;
  volatile uint32_t DC_SYS_TIME_DIFF;
  volatile uint32_t RESERVED_930[24];
  volatile uint32_t DC_CYC_START_TIME_0_;
  volatile uint32_t DC_CYC_START_TIME_1_;
  volatile uint32_t DC_NEXT_SYNC1_PULSE_0_;
  volatile uint32_t DC_NEXT_SYNC1_PULSE_1_;
  volatile uint32_t DC_SYNC0_CYC_TIME;
  volatile uint32_t DC_SYNC1_CYC_TIME;
  volatile uint32_t RESERVED_9A8[2];
  volatile uint32_t DC_LATCH0_TIME_POS_0_;
  volatile uint32_t DC_LATCH0_TIME_POS_1_;
  volatile uint32_t DC_LATCH0_TIME_NEG_0_;
  volatile uint32_t DC_LATCH0_TIME_NEG_1_;
  volatile uint32_t DC_LATCH1_TIME_POS_0_;
  volatile uint32_t DC_LATCH1_TIME_POS_1_;
  volatile uint32_t DC_LATCH1_TIME_NEG_0_;
  volatile uint32_t DC_LATCH1_TIME_NEG_1_;
  volatile uint32_t RESERVED_9D0[8];
  volatile uint32_t DC_ECAT_CNG_EV_TIME;
  volatile uint32_t RESERVED_9F4;
  volatile uint32_t DC_PDI_START_EV_TIME;
  volatile uint32_t DC_PDI_CNG_EV_TIME;
  volatile uint32_t RESERVED_A00[256];
  volatile uint32_t ID;
  volatile uint32_t RESERVED_E04;
  volatile uint32_t STATUS;
} zl_ecat0_t;

/* ECAT0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TYPE@0x0(8 位)、REVISION@0x1(8 位)、BUILD@0x2(16 位)、FMMU_NUM@0x4(8 位)、SYNC_MANAGER@0x5(8 位)、RAM_SIZE@0x6(8 位)、PORT_DESC@0x7(8 位)、FEATURE@0x8(16 位)、STATION_ADR@0x10(16 位)、STATION_ALIAS@0x12(16 位)、WR_REG_ENABLE@0x20(8 位)、WR_REG_PROTECT@0x21(8 位)、ESC_WR_ENABLE@0x30(8 位)、ESC_WR_PROTECT@0x31(8 位)、ESC_RESET_ECAT@0x40(8 位)、ESC_RESET_ECAT@0x40(8 位)、ESC_RESET_PDI@0x41(8 位)、ESC_RESET_PDI@0x41(8 位)、PHYSICAL_RW_OFFSET@0x108(16 位)、ESC_DL_STATUS@0x110(16 位)、AL_CONTROL@0x120(16 位)、AL_STATUS@0x130(16 位)、AL_STATUS_CODE@0x134(16 位)、RUN_LED@0x138(8 位)、ERR_LED@0x139(8 位)、PDI_CONTROL@0x140(8 位)、ESC_CONFIG@0x141(8 位)、PDI_CONFIG@0x150(8 位)、SYNC_LATCH_CONFIG@0x151(8 位)、PDI_EXT_CONFIG@0x152(16 位)、EVENT_MASK@0x200(16 位)、EVENT_REQ@0x210(16 位)、RX_ERR_COUNT0@0x300(16 位)、RX_ERR_COUNT1@0x302(16 位)、FWD_RX_ERR_COUNT0@0x308(8 位)、FWD_RX_ERR_COUNT1@0x309(8 位)、PROC_ERR_COUNT@0x30C(8 位)、PDI_ERR_COUNT@0x30D(8 位)、LOST_LINK_COUNT0@0x310(8 位)、LOST_LINK_COUNT1@0x311(8 位)、WD_DIVIDE@0x400(16 位)、WD_TIME_PDI@0x410(16 位)、WD_TIME_PDATA@0x420(16 位)、WD_STAT_PDATA@0x440(16 位)、WD_COUNT_PDATA@0x442(8 位)、WD_COUNT_PDI@0x443(8 位)、EEP_CONF@0x500(8 位)、EEP_STATE@0x501(8 位)、EEP_CONT_STAT@0x502(16 位)、MII_CONT_STAT@0x510(16 位)、MII_PHY_ADR@0x512(8 位)、MII_PHY_REG_ADR@0x513(8 位)、MII_PHY_DATA@0x514(16 位)、MII_ECAT_ACS_STATE@0x516(8 位)、MII_PDI_ACS_STATE@0x517(8 位)、DC_SPEED_COUNT_START@0x930(16 位)、DC_SPEED_COUNT_DIFF@0x932(16 位)、DC_SYS_TIME_FIL_DEPTH@0x934(8 位)、DC_SPEED_COUNT_FIL_DEPTH@0x935(8 位)、DC_CYC_CONT@0x980(8 位)、DC_ACT@0x981(8 位)、DC_PULSE_LEN@0x982(16 位)、DC_ACT_STAT@0x984(8 位)、DC_SYNC0_STAT@0x98E(8 位)、DC_SYNC1_STAT@0x98F(8 位)、DC_LATCH0_CONT@0x9A8(8 位)、DC_LATCH1_CONT@0x9A9(8 位)、DC_LATCH0_STAT@0x9AE(8 位)、DC_LATCH1_STAT@0x9AF(8 位)
 */
#define ZL_ECAT0 ((zl_ecat0_t *)0x54010000u)
typedef struct {
  volatile uint32_t FMMU_L_START_ADR;
} zl_ecat0_fmmu0_t;

/* ECAT0_FMMU0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FMMU_LEN@0x4(16 位)、FMMU_L_START_BIT@0x6(8 位)、FMMU_L_STOP_BIT@0x7(8 位)、FMMU_P_START_ADR@0x8(16 位)、FMMU_P_START_BIT@0xA(8 位)、FMMU_TYPE@0xB(8 位)、FMMU_ACT@0xC(8 位)
 */
#define ZL_ECAT0_FMMU0 ((zl_ecat0_fmmu0_t *)0x54010600u)
#define ZL_ECAT0_FMMU1 ((zl_ecat0_fmmu0_t *)0x54010610u)
#define ZL_ECAT0_FMMU2 ((zl_ecat0_fmmu0_t *)0x54010620u)
#define ZL_ECAT0_FMMU3 ((zl_ecat0_fmmu0_t *)0x54010630u)
#define ZL_ECAT0_FMMU4 ((zl_ecat0_fmmu0_t *)0x54010640u)
#define ZL_ECAT0_FMMU5 ((zl_ecat0_fmmu0_t *)0x54010650u)
#define ZL_ECAT0_FMMU6 ((zl_ecat0_fmmu0_t *)0x54010660u)
#define ZL_ECAT0_FMMU7 ((zl_ecat0_fmmu0_t *)0x54010670u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ecat0_sm0_t;

/* ECAT0_SM0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SM_P_START_ADR@0x0(16 位)、SM_LEN@0x2(16 位)、SM_CONTROL@0x4(8 位)、SM_STATUS@0x5(8 位)、SM_ACT@0x6(8 位)、SM_PDI_CTR@0x7(8 位)
 */
#define ZL_ECAT0_SM0 ((zl_ecat0_sm0_t *)0x54010800u)
#define ZL_ECAT0_SM1 ((zl_ecat0_sm0_t *)0x54010808u)
#define ZL_ECAT0_SM2 ((zl_ecat0_sm0_t *)0x54010810u)
#define ZL_ECAT0_SM3 ((zl_ecat0_sm0_t *)0x54010818u)
#define ZL_ECAT0_SM4 ((zl_ecat0_sm0_t *)0x54010820u)
#define ZL_ECAT0_SM5 ((zl_ecat0_sm0_t *)0x54010828u)
#define ZL_ECAT0_SM6 ((zl_ecat0_sm0_t *)0x54010830u)
#define ZL_ECAT0_SM7 ((zl_ecat0_sm0_t *)0x54010838u)
typedef struct {
  volatile uint32_t GOTGCTL;
  volatile uint32_t GOTGINT;
  volatile uint32_t GAHBCFG;
  volatile uint32_t GUSBCFG;
  volatile uint32_t GRSTCTL;
  union {
    volatile uint32_t GINTSTS_HOSTMODE;
    volatile uint32_t GINTSTS_DEVICEMODE;
  };
  union {
    volatile uint32_t GINTMSK_HOSTMODE;
    volatile uint32_t GINTMSK_DEVICEMODE;
  };
  union {
    volatile uint32_t GRXSTSR_HOSTMODE;
    volatile uint32_t GRXSTSR_DEVICEMODE;
  };
  union {
    volatile uint32_t GRXSTSP_DEVICEMODE;
    volatile uint32_t GRXSTSP_HOSTMODE;
  };
  volatile uint32_t GRXFSIZ;
  union {
    volatile uint32_t GNPTXFSIZ_HOSTMODE;
    volatile uint32_t GNPTXFSIZ_DEVICEMODE;
  };
  volatile uint32_t GNPTXSTS;
  volatile uint32_t RESERVED_30[3];
  volatile uint32_t GUID;
  volatile uint32_t RESERVED_40[7];
  volatile uint32_t GDFIFOCFG;
  volatile uint32_t RESERVED_60[40];
  volatile uint32_t HPTXFSIZ;
  volatile uint32_t DIEPTXF1;
  volatile uint32_t DIEPTXF2;
  volatile uint32_t DIEPTXF3;
  volatile uint32_t DIEPTXF4;
  volatile uint32_t DIEPTXF5;
  volatile uint32_t DIEPTXF6;
  volatile uint32_t RESERVED_11C[185];
  volatile uint32_t HCFG;
  volatile uint32_t HFIR;
  volatile uint32_t HFNUM;
  volatile uint32_t RESERVED_40C;
  volatile uint32_t HPTXSTS;
  volatile uint32_t HAINT;
  volatile uint32_t HAINTMSK;
  volatile uint32_t HFLBADDR;
  volatile uint32_t RESERVED_420[8];
  volatile uint32_t HPRT;
  volatile uint32_t RESERVED_444[239];
  volatile uint32_t DCFG;
  volatile uint32_t DCTL;
  volatile uint32_t DSTS;
  volatile uint32_t RESERVED_80C;
  volatile uint32_t DIEPMSK;
  volatile uint32_t DOEPMSK;
  volatile uint32_t DAINT;
  volatile uint32_t DAINTMSK;
  volatile uint32_t RESERVED_820[2];
  volatile uint32_t DVBUSDIS;
  volatile uint32_t DVBUSPULSE;
  volatile uint32_t RESERVED_830;
  volatile uint32_t DIEPEMPMSK;
  volatile uint32_t RESERVED_838[370];
  volatile uint32_t PCGCCTL;
} zl_usb0_t;

#define ZL_USB0 ((zl_usb0_t *)0x50040000u)
typedef struct {
  volatile uint32_t DIEPCTL0;
  volatile uint32_t RESERVED_4;
  volatile uint32_t DIEPINT0;
  volatile uint32_t RESERVED_C;
  volatile uint32_t DIEPTSIZ0;
  volatile uint32_t DIEPDMA0;
  volatile uint32_t DTXFSTS0;
  volatile uint32_t DIEPDMAB0;
  volatile uint32_t RESERVED_20[120];
  volatile uint32_t DOEPCTL0;
  volatile uint32_t RESERVED_204;
  volatile uint32_t DOEPINT0;
  volatile uint32_t RESERVED_20C;
  volatile uint32_t DOEPTSIZ0;
  volatile uint32_t DOEPDMA0;
  volatile uint32_t RESERVED_218;
  volatile uint32_t DOEPDMAB0;
} zl_usb0_ep0_t;

#define ZL_USB0_EP0 ((zl_usb0_ep0_t *)0x50040900u)
typedef struct {
  union {
    volatile uint32_t DIEPCTL_ISOCONT;
    volatile uint32_t DIEPCTL_INTBULK;
  };
  volatile uint32_t RESERVED_4;
  volatile uint32_t DIEPINT;
  volatile uint32_t RESERVED_C;
  volatile uint32_t DIEPTSIZ;
  volatile uint32_t DIEPDMA;
  volatile uint32_t DTXFSTS;
  volatile uint32_t DIEPDMAB;
  volatile uint32_t RESERVED_20[120];
  union {
    volatile uint32_t DOEPCTL_ISOCONT;
    volatile uint32_t DOEPCTL_INTBULK;
  };
  volatile uint32_t RESERVED_204;
  volatile uint32_t DOEPINT;
  volatile uint32_t RESERVED_20C;
  union {
    volatile uint32_t DOEPTSIZ_ISO;
    volatile uint32_t DOEPTSIZ_CONTROL;
  };
  volatile uint32_t DOEPDMA;
  volatile uint32_t RESERVED_218;
  volatile uint32_t DOEPDMAB;
} zl_usb0_ep1_t;

#define ZL_USB0_EP1 ((zl_usb0_ep1_t *)0x50040920u)
#define ZL_USB0_EP2 ((zl_usb0_ep1_t *)0x50040940u)
#define ZL_USB0_EP3 ((zl_usb0_ep1_t *)0x50040960u)
#define ZL_USB0_EP4 ((zl_usb0_ep1_t *)0x50040980u)
#define ZL_USB0_EP5 ((zl_usb0_ep1_t *)0x500409A0u)
#define ZL_USB0_EP6 ((zl_usb0_ep1_t *)0x500409C0u)
typedef struct {
  volatile uint32_t HCCHAR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t HCINT;
  volatile uint32_t HCINTMSK;
  union {
    volatile uint32_t HCTSIZ_BUFFERMODE;
    volatile uint32_t HCTSIZ_SCATGATHER;
  };
  union {
    volatile uint32_t HCDMA_BUFFERMODE;
    volatile uint32_t HCDMA_SCATGATHER;
  };
  volatile uint32_t RESERVED_18;
  volatile uint32_t HCDMAB;
} zl_usb0_ch0_t;

#define ZL_USB0_CH0 ((zl_usb0_ch0_t *)0x50040500u)
#define ZL_USB0_CH1 ((zl_usb0_ch0_t *)0x50040520u)
#define ZL_USB0_CH2 ((zl_usb0_ch0_t *)0x50040540u)
#define ZL_USB0_CH3 ((zl_usb0_ch0_t *)0x50040560u)
#define ZL_USB0_CH4 ((zl_usb0_ch0_t *)0x50040580u)
#define ZL_USB0_CH5 ((zl_usb0_ch0_t *)0x500405A0u)
#define ZL_USB0_CH6 ((zl_usb0_ch0_t *)0x500405C0u)
#define ZL_USB0_CH7 ((zl_usb0_ch0_t *)0x500405E0u)
#define ZL_USB0_CH8 ((zl_usb0_ch0_t *)0x50040600u)
#define ZL_USB0_CH9 ((zl_usb0_ch0_t *)0x50040620u)
#define ZL_USB0_CH10 ((zl_usb0_ch0_t *)0x50040640u)
#define ZL_USB0_CH11 ((zl_usb0_ch0_t *)0x50040660u)
#define ZL_USB0_CH12 ((zl_usb0_ch0_t *)0x50040680u)
#define ZL_USB0_CH13 ((zl_usb0_ch0_t *)0x500406A0u)
#define ZL_USIC0 ((zl_pmu0_t *)0x40030008u)
#define ZL_USIC1 ((zl_pmu0_t *)0x48020008u)
#define ZL_USIC2 ((zl_pmu0_t *)0x48024008u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CCFG;
  volatile uint32_t RESERVED_8;
  volatile uint32_t KSCFG;
  volatile uint32_t FDR;
  volatile uint32_t BRG;
  volatile uint32_t INPR;
  volatile uint32_t DX0CR;
  volatile uint32_t DX1CR;
  volatile uint32_t DX2CR;
  volatile uint32_t DX3CR;
  volatile uint32_t DX4CR;
  volatile uint32_t DX5CR;
  volatile uint32_t SCTR;
  volatile uint32_t TCSR;
  union {
    volatile uint32_t PCR;
    volatile uint32_t PCR_ASCMode;
    volatile uint32_t PCR_SSCMode;
    volatile uint32_t PCR_IICMode;
    volatile uint32_t PCR_IISMode;
  };
  volatile uint32_t CCR;
  volatile uint32_t CMTR;
  union {
    volatile uint32_t PSR;
    volatile uint32_t PSR_ASCMode;
    volatile uint32_t PSR_SSCMode;
    volatile uint32_t PSR_IICMode;
    volatile uint32_t PSR_IISMode;
  };
  volatile uint32_t PSCR;
  volatile uint32_t RBUFSR;
  volatile uint32_t RBUF;
  volatile uint32_t RBUFD;
  volatile uint32_t RBUF0;
  volatile uint32_t RBUF1;
  volatile uint32_t RBUF01SR;
  volatile uint32_t FMR;
  volatile uint32_t RESERVED_6C[5];
  volatile uint32_t TBUF_0_;
  volatile uint32_t TBUF_1_;
  volatile uint32_t TBUF_2_;
  volatile uint32_t TBUF_3_;
  volatile uint32_t TBUF_4_;
  volatile uint32_t TBUF_5_;
  volatile uint32_t TBUF_6_;
  volatile uint32_t TBUF_7_;
  volatile uint32_t TBUF_8_;
  volatile uint32_t TBUF_9_;
  volatile uint32_t TBUF_10_;
  volatile uint32_t TBUF_11_;
  volatile uint32_t TBUF_12_;
  volatile uint32_t TBUF_13_;
  volatile uint32_t TBUF_14_;
  volatile uint32_t TBUF_15_;
  volatile uint32_t TBUF_16_;
  volatile uint32_t TBUF_17_;
  volatile uint32_t TBUF_18_;
  volatile uint32_t TBUF_19_;
  volatile uint32_t TBUF_20_;
  volatile uint32_t TBUF_21_;
  volatile uint32_t TBUF_22_;
  volatile uint32_t TBUF_23_;
  volatile uint32_t TBUF_24_;
  volatile uint32_t TBUF_25_;
  volatile uint32_t TBUF_26_;
  volatile uint32_t TBUF_27_;
  volatile uint32_t TBUF_28_;
  volatile uint32_t TBUF_29_;
  volatile uint32_t TBUF_30_;
  volatile uint32_t TBUF_31_;
  volatile uint32_t BYP;
  volatile uint32_t BYPCR;
  volatile uint32_t TBCTR;
  volatile uint32_t RBCTR;
  volatile uint32_t TRBPTR;
  volatile uint32_t TRBSR;
  volatile uint32_t TRBSCR;
  volatile uint32_t OUTR;
  volatile uint32_t OUTDR;
  volatile uint32_t RESERVED_124[23];
  volatile uint32_t IN_0_;
  volatile uint32_t IN_1_;
  volatile uint32_t IN_2_;
  volatile uint32_t IN_3_;
  volatile uint32_t IN_4_;
  volatile uint32_t IN_5_;
  volatile uint32_t IN_6_;
  volatile uint32_t IN_7_;
  volatile uint32_t IN_8_;
  volatile uint32_t IN_9_;
  volatile uint32_t IN_10_;
  volatile uint32_t IN_11_;
  volatile uint32_t IN_12_;
  volatile uint32_t IN_13_;
  volatile uint32_t IN_14_;
  volatile uint32_t IN_15_;
  volatile uint32_t IN_16_;
  volatile uint32_t IN_17_;
  volatile uint32_t IN_18_;
  volatile uint32_t IN_19_;
  volatile uint32_t IN_20_;
  volatile uint32_t IN_21_;
  volatile uint32_t IN_22_;
  volatile uint32_t IN_23_;
  volatile uint32_t IN_24_;
  volatile uint32_t IN_25_;
  volatile uint32_t IN_26_;
  volatile uint32_t IN_27_;
  volatile uint32_t IN_28_;
  volatile uint32_t IN_29_;
  volatile uint32_t IN_30_;
  volatile uint32_t IN_31_;
} zl_usic0_ch0_t;

#define ZL_USIC0_CH0 ((zl_usic0_ch0_t *)0x40030000u)
#define ZL_USIC0_CH1 ((zl_usic0_ch0_t *)0x40030200u)
#define ZL_USIC1_CH0 ((zl_usic0_ch0_t *)0x48020000u)
#define ZL_USIC1_CH1 ((zl_usic0_ch0_t *)0x48020200u)
#define ZL_USIC2_CH0 ((zl_usic0_ch0_t *)0x48024000u)
#define ZL_USIC2_CH1 ((zl_usic0_ch0_t *)0x48024200u)
typedef struct {
  volatile uint32_t CLC;
  volatile uint32_t RESERVED_4;
  volatile uint32_t ID;
  volatile uint32_t FDR;
  volatile uint32_t RESERVED_10[60];
  volatile uint32_t LIST_0_;
  volatile uint32_t LIST_1_;
  volatile uint32_t LIST_2_;
  volatile uint32_t LIST_3_;
  volatile uint32_t LIST_4_;
  volatile uint32_t LIST_5_;
  volatile uint32_t LIST_6_;
  volatile uint32_t LIST_7_;
  volatile uint32_t LIST_8_;
  volatile uint32_t LIST_9_;
  volatile uint32_t LIST_10_;
  volatile uint32_t LIST_11_;
  volatile uint32_t LIST_12_;
  volatile uint32_t LIST_13_;
  volatile uint32_t LIST_14_;
  volatile uint32_t LIST_15_;
  volatile uint32_t MSPND_0_;
  volatile uint32_t MSPND_1_;
  volatile uint32_t MSPND_2_;
  volatile uint32_t MSPND_3_;
  volatile uint32_t MSPND_4_;
  volatile uint32_t MSPND_5_;
  volatile uint32_t MSPND_6_;
  volatile uint32_t MSPND_7_;
  volatile uint32_t RESERVED_160[8];
  volatile uint32_t MSID_0_;
  volatile uint32_t MSID_1_;
  volatile uint32_t MSID_2_;
  volatile uint32_t MSID_3_;
  volatile uint32_t MSID_4_;
  volatile uint32_t MSID_5_;
  volatile uint32_t MSID_6_;
  volatile uint32_t MSID_7_;
  volatile uint32_t RESERVED_1A0[8];
  volatile uint32_t MSIMASK;
  volatile uint32_t PANCTR;
  volatile uint32_t MCR;
  volatile uint32_t MITR;
} zl_can_t;

#define ZL_CAN ((zl_can_t *)0x48014000u)
typedef struct {
  volatile uint32_t NCR;
  volatile uint32_t NSR;
  volatile uint32_t NIPR;
  volatile uint32_t NPCR;
  volatile uint32_t NBTR;
  volatile uint32_t NECNT;
  volatile uint32_t NFCR;
} zl_can_node0_t;

#define ZL_CAN_NODE0 ((zl_can_node0_t *)0x48014200u)
#define ZL_CAN_NODE1 ((zl_can_node0_t *)0x48014300u)
#define ZL_CAN_NODE2 ((zl_can_node0_t *)0x48014400u)
#define ZL_CAN_NODE3 ((zl_can_node0_t *)0x48014500u)
#define ZL_CAN_NODE4 ((zl_can_node0_t *)0x48014600u)
#define ZL_CAN_NODE5 ((zl_can_node0_t *)0x48014700u)
typedef struct {
  volatile uint32_t MO_0_MOFCR;
  volatile uint32_t MO_0_MOFGPR;
  volatile uint32_t MO_0_MOIPR;
  volatile uint32_t MO_0_MOAMR;
  volatile uint32_t MO_0_MODATAL;
  volatile uint32_t MO_0_MODATAH;
  volatile uint32_t MO_0_MOAR;
  union {
    volatile uint32_t MO_0_MOCTR;
    volatile uint32_t MO_0_MOSTAT;
  };
  volatile uint32_t MO_1_MOFCR;
  volatile uint32_t MO_1_MOFGPR;
  volatile uint32_t MO_1_MOIPR;
  volatile uint32_t MO_1_MOAMR;
  volatile uint32_t MO_1_MODATAL;
  volatile uint32_t MO_1_MODATAH;
  volatile uint32_t MO_1_MOAR;
  union {
    volatile uint32_t MO_1_MOCTR;
    volatile uint32_t MO_1_MOSTAT;
  };
  volatile uint32_t MO_2_MOFCR;
  volatile uint32_t MO_2_MOFGPR;
  volatile uint32_t MO_2_MOIPR;
  volatile uint32_t MO_2_MOAMR;
  volatile uint32_t MO_2_MODATAL;
  volatile uint32_t MO_2_MODATAH;
  volatile uint32_t MO_2_MOAR;
  union {
    volatile uint32_t MO_2_MOCTR;
    volatile uint32_t MO_2_MOSTAT;
  };
  volatile uint32_t MO_3_MOFCR;
  volatile uint32_t MO_3_MOFGPR;
  volatile uint32_t MO_3_MOIPR;
  volatile uint32_t MO_3_MOAMR;
  volatile uint32_t MO_3_MODATAL;
  volatile uint32_t MO_3_MODATAH;
  volatile uint32_t MO_3_MOAR;
  union {
    volatile uint32_t MO_3_MOCTR;
    volatile uint32_t MO_3_MOSTAT;
  };
  volatile uint32_t MO_4_MOFCR;
  volatile uint32_t MO_4_MOFGPR;
  volatile uint32_t MO_4_MOIPR;
  volatile uint32_t MO_4_MOAMR;
  volatile uint32_t MO_4_MODATAL;
  volatile uint32_t MO_4_MODATAH;
  volatile uint32_t MO_4_MOAR;
  union {
    volatile uint32_t MO_4_MOCTR;
    volatile uint32_t MO_4_MOSTAT;
  };
  volatile uint32_t MO_5_MOFCR;
  volatile uint32_t MO_5_MOFGPR;
  volatile uint32_t MO_5_MOIPR;
  volatile uint32_t MO_5_MOAMR;
  volatile uint32_t MO_5_MODATAL;
  volatile uint32_t MO_5_MODATAH;
  volatile uint32_t MO_5_MOAR;
  union {
    volatile uint32_t MO_5_MOCTR;
    volatile uint32_t MO_5_MOSTAT;
  };
  volatile uint32_t MO_6_MOFCR;
  volatile uint32_t MO_6_MOFGPR;
  volatile uint32_t MO_6_MOIPR;
  volatile uint32_t MO_6_MOAMR;
  volatile uint32_t MO_6_MODATAL;
  volatile uint32_t MO_6_MODATAH;
  volatile uint32_t MO_6_MOAR;
  union {
    volatile uint32_t MO_6_MOCTR;
    volatile uint32_t MO_6_MOSTAT;
  };
  volatile uint32_t MO_7_MOFCR;
  volatile uint32_t MO_7_MOFGPR;
  volatile uint32_t MO_7_MOIPR;
  volatile uint32_t MO_7_MOAMR;
  volatile uint32_t MO_7_MODATAL;
  volatile uint32_t MO_7_MODATAH;
  volatile uint32_t MO_7_MOAR;
  union {
    volatile uint32_t MO_7_MOCTR;
    volatile uint32_t MO_7_MOSTAT;
  };
  volatile uint32_t MO_8_MOFCR;
  volatile uint32_t MO_8_MOFGPR;
  volatile uint32_t MO_8_MOIPR;
  volatile uint32_t MO_8_MOAMR;
  volatile uint32_t MO_8_MODATAL;
  volatile uint32_t MO_8_MODATAH;
  volatile uint32_t MO_8_MOAR;
  union {
    volatile uint32_t MO_8_MOCTR;
    volatile uint32_t MO_8_MOSTAT;
  };
  volatile uint32_t MO_9_MOFCR;
  volatile uint32_t MO_9_MOFGPR;
  volatile uint32_t MO_9_MOIPR;
  volatile uint32_t MO_9_MOAMR;
  volatile uint32_t MO_9_MODATAL;
  volatile uint32_t MO_9_MODATAH;
  volatile uint32_t MO_9_MOAR;
  union {
    volatile uint32_t MO_9_MOCTR;
    volatile uint32_t MO_9_MOSTAT;
  };
  volatile uint32_t MO_10_MOFCR;
  volatile uint32_t MO_10_MOFGPR;
  volatile uint32_t MO_10_MOIPR;
  volatile uint32_t MO_10_MOAMR;
  volatile uint32_t MO_10_MODATAL;
  volatile uint32_t MO_10_MODATAH;
  volatile uint32_t MO_10_MOAR;
  union {
    volatile uint32_t MO_10_MOCTR;
    volatile uint32_t MO_10_MOSTAT;
  };
  volatile uint32_t MO_11_MOFCR;
  volatile uint32_t MO_11_MOFGPR;
  volatile uint32_t MO_11_MOIPR;
  volatile uint32_t MO_11_MOAMR;
  volatile uint32_t MO_11_MODATAL;
  volatile uint32_t MO_11_MODATAH;
  volatile uint32_t MO_11_MOAR;
  union {
    volatile uint32_t MO_11_MOCTR;
    volatile uint32_t MO_11_MOSTAT;
  };
  volatile uint32_t MO_12_MOFCR;
  volatile uint32_t MO_12_MOFGPR;
  volatile uint32_t MO_12_MOIPR;
  volatile uint32_t MO_12_MOAMR;
  volatile uint32_t MO_12_MODATAL;
  volatile uint32_t MO_12_MODATAH;
  volatile uint32_t MO_12_MOAR;
  union {
    volatile uint32_t MO_12_MOCTR;
    volatile uint32_t MO_12_MOSTAT;
  };
  volatile uint32_t MO_13_MOFCR;
  volatile uint32_t MO_13_MOFGPR;
  volatile uint32_t MO_13_MOIPR;
  volatile uint32_t MO_13_MOAMR;
  volatile uint32_t MO_13_MODATAL;
  volatile uint32_t MO_13_MODATAH;
  volatile uint32_t MO_13_MOAR;
  union {
    volatile uint32_t MO_13_MOCTR;
    volatile uint32_t MO_13_MOSTAT;
  };
  volatile uint32_t MO_14_MOFCR;
  volatile uint32_t MO_14_MOFGPR;
  volatile uint32_t MO_14_MOIPR;
  volatile uint32_t MO_14_MOAMR;
  volatile uint32_t MO_14_MODATAL;
  volatile uint32_t MO_14_MODATAH;
  volatile uint32_t MO_14_MOAR;
  union {
    volatile uint32_t MO_14_MOCTR;
    volatile uint32_t MO_14_MOSTAT;
  };
  volatile uint32_t MO_15_MOFCR;
  volatile uint32_t MO_15_MOFGPR;
  volatile uint32_t MO_15_MOIPR;
  volatile uint32_t MO_15_MOAMR;
  volatile uint32_t MO_15_MODATAL;
  volatile uint32_t MO_15_MODATAH;
  volatile uint32_t MO_15_MOAR;
  union {
    volatile uint32_t MO_15_MOCTR;
    volatile uint32_t MO_15_MOSTAT;
  };
  volatile uint32_t MO_16_MOFCR;
  volatile uint32_t MO_16_MOFGPR;
  volatile uint32_t MO_16_MOIPR;
  volatile uint32_t MO_16_MOAMR;
  volatile uint32_t MO_16_MODATAL;
  volatile uint32_t MO_16_MODATAH;
  volatile uint32_t MO_16_MOAR;
  union {
    volatile uint32_t MO_16_MOCTR;
    volatile uint32_t MO_16_MOSTAT;
  };
  volatile uint32_t MO_17_MOFCR;
  volatile uint32_t MO_17_MOFGPR;
  volatile uint32_t MO_17_MOIPR;
  volatile uint32_t MO_17_MOAMR;
  volatile uint32_t MO_17_MODATAL;
  volatile uint32_t MO_17_MODATAH;
  volatile uint32_t MO_17_MOAR;
  union {
    volatile uint32_t MO_17_MOCTR;
    volatile uint32_t MO_17_MOSTAT;
  };
  volatile uint32_t MO_18_MOFCR;
  volatile uint32_t MO_18_MOFGPR;
  volatile uint32_t MO_18_MOIPR;
  volatile uint32_t MO_18_MOAMR;
  volatile uint32_t MO_18_MODATAL;
  volatile uint32_t MO_18_MODATAH;
  volatile uint32_t MO_18_MOAR;
  union {
    volatile uint32_t MO_18_MOCTR;
    volatile uint32_t MO_18_MOSTAT;
  };
  volatile uint32_t MO_19_MOFCR;
  volatile uint32_t MO_19_MOFGPR;
  volatile uint32_t MO_19_MOIPR;
  volatile uint32_t MO_19_MOAMR;
  volatile uint32_t MO_19_MODATAL;
  volatile uint32_t MO_19_MODATAH;
  volatile uint32_t MO_19_MOAR;
  union {
    volatile uint32_t MO_19_MOCTR;
    volatile uint32_t MO_19_MOSTAT;
  };
  volatile uint32_t MO_20_MOFCR;
  volatile uint32_t MO_20_MOFGPR;
  volatile uint32_t MO_20_MOIPR;
  volatile uint32_t MO_20_MOAMR;
  volatile uint32_t MO_20_MODATAL;
  volatile uint32_t MO_20_MODATAH;
  volatile uint32_t MO_20_MOAR;
  union {
    volatile uint32_t MO_20_MOCTR;
    volatile uint32_t MO_20_MOSTAT;
  };
  volatile uint32_t MO_21_MOFCR;
  volatile uint32_t MO_21_MOFGPR;
  volatile uint32_t MO_21_MOIPR;
  volatile uint32_t MO_21_MOAMR;
  volatile uint32_t MO_21_MODATAL;
  volatile uint32_t MO_21_MODATAH;
  volatile uint32_t MO_21_MOAR;
  union {
    volatile uint32_t MO_21_MOCTR;
    volatile uint32_t MO_21_MOSTAT;
  };
  volatile uint32_t MO_22_MOFCR;
  volatile uint32_t MO_22_MOFGPR;
  volatile uint32_t MO_22_MOIPR;
  volatile uint32_t MO_22_MOAMR;
  volatile uint32_t MO_22_MODATAL;
  volatile uint32_t MO_22_MODATAH;
  volatile uint32_t MO_22_MOAR;
  union {
    volatile uint32_t MO_22_MOCTR;
    volatile uint32_t MO_22_MOSTAT;
  };
  volatile uint32_t MO_23_MOFCR;
  volatile uint32_t MO_23_MOFGPR;
  volatile uint32_t MO_23_MOIPR;
  volatile uint32_t MO_23_MOAMR;
  volatile uint32_t MO_23_MODATAL;
  volatile uint32_t MO_23_MODATAH;
  volatile uint32_t MO_23_MOAR;
  union {
    volatile uint32_t MO_23_MOCTR;
    volatile uint32_t MO_23_MOSTAT;
  };
  volatile uint32_t MO_24_MOFCR;
  volatile uint32_t MO_24_MOFGPR;
  volatile uint32_t MO_24_MOIPR;
  volatile uint32_t MO_24_MOAMR;
  volatile uint32_t MO_24_MODATAL;
  volatile uint32_t MO_24_MODATAH;
  volatile uint32_t MO_24_MOAR;
  union {
    volatile uint32_t MO_24_MOCTR;
    volatile uint32_t MO_24_MOSTAT;
  };
  volatile uint32_t MO_25_MOFCR;
  volatile uint32_t MO_25_MOFGPR;
  volatile uint32_t MO_25_MOIPR;
  volatile uint32_t MO_25_MOAMR;
  volatile uint32_t MO_25_MODATAL;
  volatile uint32_t MO_25_MODATAH;
  volatile uint32_t MO_25_MOAR;
  union {
    volatile uint32_t MO_25_MOCTR;
    volatile uint32_t MO_25_MOSTAT;
  };
  volatile uint32_t MO_26_MOFCR;
  volatile uint32_t MO_26_MOFGPR;
  volatile uint32_t MO_26_MOIPR;
  volatile uint32_t MO_26_MOAMR;
  volatile uint32_t MO_26_MODATAL;
  volatile uint32_t MO_26_MODATAH;
  volatile uint32_t MO_26_MOAR;
  union {
    volatile uint32_t MO_26_MOCTR;
    volatile uint32_t MO_26_MOSTAT;
  };
  volatile uint32_t MO_27_MOFCR;
  volatile uint32_t MO_27_MOFGPR;
  volatile uint32_t MO_27_MOIPR;
  volatile uint32_t MO_27_MOAMR;
  volatile uint32_t MO_27_MODATAL;
  volatile uint32_t MO_27_MODATAH;
  volatile uint32_t MO_27_MOAR;
  union {
    volatile uint32_t MO_27_MOCTR;
    volatile uint32_t MO_27_MOSTAT;
  };
  volatile uint32_t MO_28_MOFCR;
  volatile uint32_t MO_28_MOFGPR;
  volatile uint32_t MO_28_MOIPR;
  volatile uint32_t MO_28_MOAMR;
  volatile uint32_t MO_28_MODATAL;
  volatile uint32_t MO_28_MODATAH;
  volatile uint32_t MO_28_MOAR;
  union {
    volatile uint32_t MO_28_MOCTR;
    volatile uint32_t MO_28_MOSTAT;
  };
  volatile uint32_t MO_29_MOFCR;
  volatile uint32_t MO_29_MOFGPR;
  volatile uint32_t MO_29_MOIPR;
  volatile uint32_t MO_29_MOAMR;
  volatile uint32_t MO_29_MODATAL;
  volatile uint32_t MO_29_MODATAH;
  volatile uint32_t MO_29_MOAR;
  union {
    volatile uint32_t MO_29_MOCTR;
    volatile uint32_t MO_29_MOSTAT;
  };
  volatile uint32_t MO_30_MOFCR;
  volatile uint32_t MO_30_MOFGPR;
  volatile uint32_t MO_30_MOIPR;
  volatile uint32_t MO_30_MOAMR;
  volatile uint32_t MO_30_MODATAL;
  volatile uint32_t MO_30_MODATAH;
  volatile uint32_t MO_30_MOAR;
  union {
    volatile uint32_t MO_30_MOCTR;
    volatile uint32_t MO_30_MOSTAT;
  };
  volatile uint32_t MO_31_MOFCR;
  volatile uint32_t MO_31_MOFGPR;
  volatile uint32_t MO_31_MOIPR;
  volatile uint32_t MO_31_MOAMR;
  volatile uint32_t MO_31_MODATAL;
  volatile uint32_t MO_31_MODATAH;
  volatile uint32_t MO_31_MOAR;
  union {
    volatile uint32_t MO_31_MOCTR;
    volatile uint32_t MO_31_MOSTAT;
  };
  volatile uint32_t MO_32_MOFCR;
  volatile uint32_t MO_32_MOFGPR;
  volatile uint32_t MO_32_MOIPR;
  volatile uint32_t MO_32_MOAMR;
  volatile uint32_t MO_32_MODATAL;
  volatile uint32_t MO_32_MODATAH;
  volatile uint32_t MO_32_MOAR;
  union {
    volatile uint32_t MO_32_MOCTR;
    volatile uint32_t MO_32_MOSTAT;
  };
  volatile uint32_t MO_33_MOFCR;
  volatile uint32_t MO_33_MOFGPR;
  volatile uint32_t MO_33_MOIPR;
  volatile uint32_t MO_33_MOAMR;
  volatile uint32_t MO_33_MODATAL;
  volatile uint32_t MO_33_MODATAH;
  volatile uint32_t MO_33_MOAR;
  union {
    volatile uint32_t MO_33_MOCTR;
    volatile uint32_t MO_33_MOSTAT;
  };
  volatile uint32_t MO_34_MOFCR;
  volatile uint32_t MO_34_MOFGPR;
  volatile uint32_t MO_34_MOIPR;
  volatile uint32_t MO_34_MOAMR;
  volatile uint32_t MO_34_MODATAL;
  volatile uint32_t MO_34_MODATAH;
  volatile uint32_t MO_34_MOAR;
  union {
    volatile uint32_t MO_34_MOCTR;
    volatile uint32_t MO_34_MOSTAT;
  };
  volatile uint32_t MO_35_MOFCR;
  volatile uint32_t MO_35_MOFGPR;
  volatile uint32_t MO_35_MOIPR;
  volatile uint32_t MO_35_MOAMR;
  volatile uint32_t MO_35_MODATAL;
  volatile uint32_t MO_35_MODATAH;
  volatile uint32_t MO_35_MOAR;
  union {
    volatile uint32_t MO_35_MOCTR;
    volatile uint32_t MO_35_MOSTAT;
  };
  volatile uint32_t MO_36_MOFCR;
  volatile uint32_t MO_36_MOFGPR;
  volatile uint32_t MO_36_MOIPR;
  volatile uint32_t MO_36_MOAMR;
  volatile uint32_t MO_36_MODATAL;
  volatile uint32_t MO_36_MODATAH;
  volatile uint32_t MO_36_MOAR;
  union {
    volatile uint32_t MO_36_MOCTR;
    volatile uint32_t MO_36_MOSTAT;
  };
  volatile uint32_t MO_37_MOFCR;
  volatile uint32_t MO_37_MOFGPR;
  volatile uint32_t MO_37_MOIPR;
  volatile uint32_t MO_37_MOAMR;
  volatile uint32_t MO_37_MODATAL;
  volatile uint32_t MO_37_MODATAH;
  volatile uint32_t MO_37_MOAR;
  union {
    volatile uint32_t MO_37_MOCTR;
    volatile uint32_t MO_37_MOSTAT;
  };
  volatile uint32_t MO_38_MOFCR;
  volatile uint32_t MO_38_MOFGPR;
  volatile uint32_t MO_38_MOIPR;
  volatile uint32_t MO_38_MOAMR;
  volatile uint32_t MO_38_MODATAL;
  volatile uint32_t MO_38_MODATAH;
  volatile uint32_t MO_38_MOAR;
  union {
    volatile uint32_t MO_38_MOCTR;
    volatile uint32_t MO_38_MOSTAT;
  };
  volatile uint32_t MO_39_MOFCR;
  volatile uint32_t MO_39_MOFGPR;
  volatile uint32_t MO_39_MOIPR;
  volatile uint32_t MO_39_MOAMR;
  volatile uint32_t MO_39_MODATAL;
  volatile uint32_t MO_39_MODATAH;
  volatile uint32_t MO_39_MOAR;
  union {
    volatile uint32_t MO_39_MOCTR;
    volatile uint32_t MO_39_MOSTAT;
  };
  volatile uint32_t MO_40_MOFCR;
  volatile uint32_t MO_40_MOFGPR;
  volatile uint32_t MO_40_MOIPR;
  volatile uint32_t MO_40_MOAMR;
  volatile uint32_t MO_40_MODATAL;
  volatile uint32_t MO_40_MODATAH;
  volatile uint32_t MO_40_MOAR;
  union {
    volatile uint32_t MO_40_MOCTR;
    volatile uint32_t MO_40_MOSTAT;
  };
  volatile uint32_t MO_41_MOFCR;
  volatile uint32_t MO_41_MOFGPR;
  volatile uint32_t MO_41_MOIPR;
  volatile uint32_t MO_41_MOAMR;
  volatile uint32_t MO_41_MODATAL;
  volatile uint32_t MO_41_MODATAH;
  volatile uint32_t MO_41_MOAR;
  union {
    volatile uint32_t MO_41_MOCTR;
    volatile uint32_t MO_41_MOSTAT;
  };
  volatile uint32_t MO_42_MOFCR;
  volatile uint32_t MO_42_MOFGPR;
  volatile uint32_t MO_42_MOIPR;
  volatile uint32_t MO_42_MOAMR;
  volatile uint32_t MO_42_MODATAL;
  volatile uint32_t MO_42_MODATAH;
  volatile uint32_t MO_42_MOAR;
  union {
    volatile uint32_t MO_42_MOCTR;
    volatile uint32_t MO_42_MOSTAT;
  };
  volatile uint32_t MO_43_MOFCR;
  volatile uint32_t MO_43_MOFGPR;
  volatile uint32_t MO_43_MOIPR;
  volatile uint32_t MO_43_MOAMR;
  volatile uint32_t MO_43_MODATAL;
  volatile uint32_t MO_43_MODATAH;
  volatile uint32_t MO_43_MOAR;
  union {
    volatile uint32_t MO_43_MOCTR;
    volatile uint32_t MO_43_MOSTAT;
  };
  volatile uint32_t MO_44_MOFCR;
  volatile uint32_t MO_44_MOFGPR;
  volatile uint32_t MO_44_MOIPR;
  volatile uint32_t MO_44_MOAMR;
  volatile uint32_t MO_44_MODATAL;
  volatile uint32_t MO_44_MODATAH;
  volatile uint32_t MO_44_MOAR;
  union {
    volatile uint32_t MO_44_MOCTR;
    volatile uint32_t MO_44_MOSTAT;
  };
  volatile uint32_t MO_45_MOFCR;
  volatile uint32_t MO_45_MOFGPR;
  volatile uint32_t MO_45_MOIPR;
  volatile uint32_t MO_45_MOAMR;
  volatile uint32_t MO_45_MODATAL;
  volatile uint32_t MO_45_MODATAH;
  volatile uint32_t MO_45_MOAR;
  union {
    volatile uint32_t MO_45_MOCTR;
    volatile uint32_t MO_45_MOSTAT;
  };
  volatile uint32_t MO_46_MOFCR;
  volatile uint32_t MO_46_MOFGPR;
  volatile uint32_t MO_46_MOIPR;
  volatile uint32_t MO_46_MOAMR;
  volatile uint32_t MO_46_MODATAL;
  volatile uint32_t MO_46_MODATAH;
  volatile uint32_t MO_46_MOAR;
  union {
    volatile uint32_t MO_46_MOCTR;
    volatile uint32_t MO_46_MOSTAT;
  };
  volatile uint32_t MO_47_MOFCR;
  volatile uint32_t MO_47_MOFGPR;
  volatile uint32_t MO_47_MOIPR;
  volatile uint32_t MO_47_MOAMR;
  volatile uint32_t MO_47_MODATAL;
  volatile uint32_t MO_47_MODATAH;
  volatile uint32_t MO_47_MOAR;
  union {
    volatile uint32_t MO_47_MOCTR;
    volatile uint32_t MO_47_MOSTAT;
  };
  volatile uint32_t MO_48_MOFCR;
  volatile uint32_t MO_48_MOFGPR;
  volatile uint32_t MO_48_MOIPR;
  volatile uint32_t MO_48_MOAMR;
  volatile uint32_t MO_48_MODATAL;
  volatile uint32_t MO_48_MODATAH;
  volatile uint32_t MO_48_MOAR;
  union {
    volatile uint32_t MO_48_MOCTR;
    volatile uint32_t MO_48_MOSTAT;
  };
  volatile uint32_t MO_49_MOFCR;
  volatile uint32_t MO_49_MOFGPR;
  volatile uint32_t MO_49_MOIPR;
  volatile uint32_t MO_49_MOAMR;
  volatile uint32_t MO_49_MODATAL;
  volatile uint32_t MO_49_MODATAH;
  volatile uint32_t MO_49_MOAR;
  union {
    volatile uint32_t MO_49_MOCTR;
    volatile uint32_t MO_49_MOSTAT;
  };
  volatile uint32_t MO_50_MOFCR;
  volatile uint32_t MO_50_MOFGPR;
  volatile uint32_t MO_50_MOIPR;
  volatile uint32_t MO_50_MOAMR;
  volatile uint32_t MO_50_MODATAL;
  volatile uint32_t MO_50_MODATAH;
  volatile uint32_t MO_50_MOAR;
  union {
    volatile uint32_t MO_50_MOCTR;
    volatile uint32_t MO_50_MOSTAT;
  };
  volatile uint32_t MO_51_MOFCR;
  volatile uint32_t MO_51_MOFGPR;
  volatile uint32_t MO_51_MOIPR;
  volatile uint32_t MO_51_MOAMR;
  volatile uint32_t MO_51_MODATAL;
  volatile uint32_t MO_51_MODATAH;
  volatile uint32_t MO_51_MOAR;
  union {
    volatile uint32_t MO_51_MOCTR;
    volatile uint32_t MO_51_MOSTAT;
  };
  volatile uint32_t MO_52_MOFCR;
  volatile uint32_t MO_52_MOFGPR;
  volatile uint32_t MO_52_MOIPR;
  volatile uint32_t MO_52_MOAMR;
  volatile uint32_t MO_52_MODATAL;
  volatile uint32_t MO_52_MODATAH;
  volatile uint32_t MO_52_MOAR;
  union {
    volatile uint32_t MO_52_MOCTR;
    volatile uint32_t MO_52_MOSTAT;
  };
  volatile uint32_t MO_53_MOFCR;
  volatile uint32_t MO_53_MOFGPR;
  volatile uint32_t MO_53_MOIPR;
  volatile uint32_t MO_53_MOAMR;
  volatile uint32_t MO_53_MODATAL;
  volatile uint32_t MO_53_MODATAH;
  volatile uint32_t MO_53_MOAR;
  union {
    volatile uint32_t MO_53_MOCTR;
    volatile uint32_t MO_53_MOSTAT;
  };
  volatile uint32_t MO_54_MOFCR;
  volatile uint32_t MO_54_MOFGPR;
  volatile uint32_t MO_54_MOIPR;
  volatile uint32_t MO_54_MOAMR;
  volatile uint32_t MO_54_MODATAL;
  volatile uint32_t MO_54_MODATAH;
  volatile uint32_t MO_54_MOAR;
  union {
    volatile uint32_t MO_54_MOCTR;
    volatile uint32_t MO_54_MOSTAT;
  };
  volatile uint32_t MO_55_MOFCR;
  volatile uint32_t MO_55_MOFGPR;
  volatile uint32_t MO_55_MOIPR;
  volatile uint32_t MO_55_MOAMR;
  volatile uint32_t MO_55_MODATAL;
  volatile uint32_t MO_55_MODATAH;
  volatile uint32_t MO_55_MOAR;
  union {
    volatile uint32_t MO_55_MOCTR;
    volatile uint32_t MO_55_MOSTAT;
  };
  volatile uint32_t MO_56_MOFCR;
  volatile uint32_t MO_56_MOFGPR;
  volatile uint32_t MO_56_MOIPR;
  volatile uint32_t MO_56_MOAMR;
  volatile uint32_t MO_56_MODATAL;
  volatile uint32_t MO_56_MODATAH;
  volatile uint32_t MO_56_MOAR;
  union {
    volatile uint32_t MO_56_MOCTR;
    volatile uint32_t MO_56_MOSTAT;
  };
  volatile uint32_t MO_57_MOFCR;
  volatile uint32_t MO_57_MOFGPR;
  volatile uint32_t MO_57_MOIPR;
  volatile uint32_t MO_57_MOAMR;
  volatile uint32_t MO_57_MODATAL;
  volatile uint32_t MO_57_MODATAH;
  volatile uint32_t MO_57_MOAR;
  union {
    volatile uint32_t MO_57_MOCTR;
    volatile uint32_t MO_57_MOSTAT;
  };
  volatile uint32_t MO_58_MOFCR;
  volatile uint32_t MO_58_MOFGPR;
  volatile uint32_t MO_58_MOIPR;
  volatile uint32_t MO_58_MOAMR;
  volatile uint32_t MO_58_MODATAL;
  volatile uint32_t MO_58_MODATAH;
  volatile uint32_t MO_58_MOAR;
  union {
    volatile uint32_t MO_58_MOCTR;
    volatile uint32_t MO_58_MOSTAT;
  };
  volatile uint32_t MO_59_MOFCR;
  volatile uint32_t MO_59_MOFGPR;
  volatile uint32_t MO_59_MOIPR;
  volatile uint32_t MO_59_MOAMR;
  volatile uint32_t MO_59_MODATAL;
  volatile uint32_t MO_59_MODATAH;
  volatile uint32_t MO_59_MOAR;
  union {
    volatile uint32_t MO_59_MOCTR;
    volatile uint32_t MO_59_MOSTAT;
  };
  volatile uint32_t MO_60_MOFCR;
  volatile uint32_t MO_60_MOFGPR;
  volatile uint32_t MO_60_MOIPR;
  volatile uint32_t MO_60_MOAMR;
  volatile uint32_t MO_60_MODATAL;
  volatile uint32_t MO_60_MODATAH;
  volatile uint32_t MO_60_MOAR;
  union {
    volatile uint32_t MO_60_MOCTR;
    volatile uint32_t MO_60_MOSTAT;
  };
  volatile uint32_t MO_61_MOFCR;
  volatile uint32_t MO_61_MOFGPR;
  volatile uint32_t MO_61_MOIPR;
  volatile uint32_t MO_61_MOAMR;
  volatile uint32_t MO_61_MODATAL;
  volatile uint32_t MO_61_MODATAH;
  volatile uint32_t MO_61_MOAR;
  union {
    volatile uint32_t MO_61_MOCTR;
    volatile uint32_t MO_61_MOSTAT;
  };
  volatile uint32_t MO_62_MOFCR;
  volatile uint32_t MO_62_MOFGPR;
  volatile uint32_t MO_62_MOIPR;
  volatile uint32_t MO_62_MOAMR;
  volatile uint32_t MO_62_MODATAL;
  volatile uint32_t MO_62_MODATAH;
  volatile uint32_t MO_62_MOAR;
  union {
    volatile uint32_t MO_62_MOCTR;
    volatile uint32_t MO_62_MOSTAT;
  };
  volatile uint32_t MO_63_MOFCR;
  volatile uint32_t MO_63_MOFGPR;
  volatile uint32_t MO_63_MOIPR;
  volatile uint32_t MO_63_MOAMR;
  volatile uint32_t MO_63_MODATAL;
  volatile uint32_t MO_63_MODATAH;
  volatile uint32_t MO_63_MOAR;
  union {
    volatile uint32_t MO_63_MOCTR;
    volatile uint32_t MO_63_MOSTAT;
  };
  volatile uint32_t MO_64_MOFCR;
  volatile uint32_t MO_64_MOFGPR;
  volatile uint32_t MO_64_MOIPR;
  volatile uint32_t MO_64_MOAMR;
  volatile uint32_t MO_64_MODATAL;
  volatile uint32_t MO_64_MODATAH;
  volatile uint32_t MO_64_MOAR;
  union {
    volatile uint32_t MO_64_MOCTR;
    volatile uint32_t MO_64_MOSTAT;
  };
  volatile uint32_t MO_65_MOFCR;
  volatile uint32_t MO_65_MOFGPR;
  volatile uint32_t MO_65_MOIPR;
  volatile uint32_t MO_65_MOAMR;
  volatile uint32_t MO_65_MODATAL;
  volatile uint32_t MO_65_MODATAH;
  volatile uint32_t MO_65_MOAR;
  union {
    volatile uint32_t MO_65_MOCTR;
    volatile uint32_t MO_65_MOSTAT;
  };
  volatile uint32_t MO_66_MOFCR;
  volatile uint32_t MO_66_MOFGPR;
  volatile uint32_t MO_66_MOIPR;
  volatile uint32_t MO_66_MOAMR;
  volatile uint32_t MO_66_MODATAL;
  volatile uint32_t MO_66_MODATAH;
  volatile uint32_t MO_66_MOAR;
  union {
    volatile uint32_t MO_66_MOCTR;
    volatile uint32_t MO_66_MOSTAT;
  };
  volatile uint32_t MO_67_MOFCR;
  volatile uint32_t MO_67_MOFGPR;
  volatile uint32_t MO_67_MOIPR;
  volatile uint32_t MO_67_MOAMR;
  volatile uint32_t MO_67_MODATAL;
  volatile uint32_t MO_67_MODATAH;
  volatile uint32_t MO_67_MOAR;
  union {
    volatile uint32_t MO_67_MOCTR;
    volatile uint32_t MO_67_MOSTAT;
  };
  volatile uint32_t MO_68_MOFCR;
  volatile uint32_t MO_68_MOFGPR;
  volatile uint32_t MO_68_MOIPR;
  volatile uint32_t MO_68_MOAMR;
  volatile uint32_t MO_68_MODATAL;
  volatile uint32_t MO_68_MODATAH;
  volatile uint32_t MO_68_MOAR;
  union {
    volatile uint32_t MO_68_MOCTR;
    volatile uint32_t MO_68_MOSTAT;
  };
  volatile uint32_t MO_69_MOFCR;
  volatile uint32_t MO_69_MOFGPR;
  volatile uint32_t MO_69_MOIPR;
  volatile uint32_t MO_69_MOAMR;
  volatile uint32_t MO_69_MODATAL;
  volatile uint32_t MO_69_MODATAH;
  volatile uint32_t MO_69_MOAR;
  union {
    volatile uint32_t MO_69_MOCTR;
    volatile uint32_t MO_69_MOSTAT;
  };
  volatile uint32_t MO_70_MOFCR;
  volatile uint32_t MO_70_MOFGPR;
  volatile uint32_t MO_70_MOIPR;
  volatile uint32_t MO_70_MOAMR;
  volatile uint32_t MO_70_MODATAL;
  volatile uint32_t MO_70_MODATAH;
  volatile uint32_t MO_70_MOAR;
  union {
    volatile uint32_t MO_70_MOCTR;
    volatile uint32_t MO_70_MOSTAT;
  };
  volatile uint32_t MO_71_MOFCR;
  volatile uint32_t MO_71_MOFGPR;
  volatile uint32_t MO_71_MOIPR;
  volatile uint32_t MO_71_MOAMR;
  volatile uint32_t MO_71_MODATAL;
  volatile uint32_t MO_71_MODATAH;
  volatile uint32_t MO_71_MOAR;
  union {
    volatile uint32_t MO_71_MOCTR;
    volatile uint32_t MO_71_MOSTAT;
  };
  volatile uint32_t MO_72_MOFCR;
  volatile uint32_t MO_72_MOFGPR;
  volatile uint32_t MO_72_MOIPR;
  volatile uint32_t MO_72_MOAMR;
  volatile uint32_t MO_72_MODATAL;
  volatile uint32_t MO_72_MODATAH;
  volatile uint32_t MO_72_MOAR;
  union {
    volatile uint32_t MO_72_MOCTR;
    volatile uint32_t MO_72_MOSTAT;
  };
  volatile uint32_t MO_73_MOFCR;
  volatile uint32_t MO_73_MOFGPR;
  volatile uint32_t MO_73_MOIPR;
  volatile uint32_t MO_73_MOAMR;
  volatile uint32_t MO_73_MODATAL;
  volatile uint32_t MO_73_MODATAH;
  volatile uint32_t MO_73_MOAR;
  union {
    volatile uint32_t MO_73_MOCTR;
    volatile uint32_t MO_73_MOSTAT;
  };
  volatile uint32_t MO_74_MOFCR;
  volatile uint32_t MO_74_MOFGPR;
  volatile uint32_t MO_74_MOIPR;
  volatile uint32_t MO_74_MOAMR;
  volatile uint32_t MO_74_MODATAL;
  volatile uint32_t MO_74_MODATAH;
  volatile uint32_t MO_74_MOAR;
  union {
    volatile uint32_t MO_74_MOCTR;
    volatile uint32_t MO_74_MOSTAT;
  };
  volatile uint32_t MO_75_MOFCR;
  volatile uint32_t MO_75_MOFGPR;
  volatile uint32_t MO_75_MOIPR;
  volatile uint32_t MO_75_MOAMR;
  volatile uint32_t MO_75_MODATAL;
  volatile uint32_t MO_75_MODATAH;
  volatile uint32_t MO_75_MOAR;
  union {
    volatile uint32_t MO_75_MOCTR;
    volatile uint32_t MO_75_MOSTAT;
  };
  volatile uint32_t MO_76_MOFCR;
  volatile uint32_t MO_76_MOFGPR;
  volatile uint32_t MO_76_MOIPR;
  volatile uint32_t MO_76_MOAMR;
  volatile uint32_t MO_76_MODATAL;
  volatile uint32_t MO_76_MODATAH;
  volatile uint32_t MO_76_MOAR;
  union {
    volatile uint32_t MO_76_MOCTR;
    volatile uint32_t MO_76_MOSTAT;
  };
  volatile uint32_t MO_77_MOFCR;
  volatile uint32_t MO_77_MOFGPR;
  volatile uint32_t MO_77_MOIPR;
  volatile uint32_t MO_77_MOAMR;
  volatile uint32_t MO_77_MODATAL;
  volatile uint32_t MO_77_MODATAH;
  volatile uint32_t MO_77_MOAR;
  union {
    volatile uint32_t MO_77_MOCTR;
    volatile uint32_t MO_77_MOSTAT;
  };
  volatile uint32_t MO_78_MOFCR;
  volatile uint32_t MO_78_MOFGPR;
  volatile uint32_t MO_78_MOIPR;
  volatile uint32_t MO_78_MOAMR;
  volatile uint32_t MO_78_MODATAL;
  volatile uint32_t MO_78_MODATAH;
  volatile uint32_t MO_78_MOAR;
  union {
    volatile uint32_t MO_78_MOCTR;
    volatile uint32_t MO_78_MOSTAT;
  };
  volatile uint32_t MO_79_MOFCR;
  volatile uint32_t MO_79_MOFGPR;
  volatile uint32_t MO_79_MOIPR;
  volatile uint32_t MO_79_MOAMR;
  volatile uint32_t MO_79_MODATAL;
  volatile uint32_t MO_79_MODATAH;
  volatile uint32_t MO_79_MOAR;
  union {
    volatile uint32_t MO_79_MOCTR;
    volatile uint32_t MO_79_MOSTAT;
  };
  volatile uint32_t MO_80_MOFCR;
  volatile uint32_t MO_80_MOFGPR;
  volatile uint32_t MO_80_MOIPR;
  volatile uint32_t MO_80_MOAMR;
  volatile uint32_t MO_80_MODATAL;
  volatile uint32_t MO_80_MODATAH;
  volatile uint32_t MO_80_MOAR;
  union {
    volatile uint32_t MO_80_MOCTR;
    volatile uint32_t MO_80_MOSTAT;
  };
  volatile uint32_t MO_81_MOFCR;
  volatile uint32_t MO_81_MOFGPR;
  volatile uint32_t MO_81_MOIPR;
  volatile uint32_t MO_81_MOAMR;
  volatile uint32_t MO_81_MODATAL;
  volatile uint32_t MO_81_MODATAH;
  volatile uint32_t MO_81_MOAR;
  union {
    volatile uint32_t MO_81_MOCTR;
    volatile uint32_t MO_81_MOSTAT;
  };
  volatile uint32_t MO_82_MOFCR;
  volatile uint32_t MO_82_MOFGPR;
  volatile uint32_t MO_82_MOIPR;
  volatile uint32_t MO_82_MOAMR;
  volatile uint32_t MO_82_MODATAL;
  volatile uint32_t MO_82_MODATAH;
  volatile uint32_t MO_82_MOAR;
  union {
    volatile uint32_t MO_82_MOCTR;
    volatile uint32_t MO_82_MOSTAT;
  };
  volatile uint32_t MO_83_MOFCR;
  volatile uint32_t MO_83_MOFGPR;
  volatile uint32_t MO_83_MOIPR;
  volatile uint32_t MO_83_MOAMR;
  volatile uint32_t MO_83_MODATAL;
  volatile uint32_t MO_83_MODATAH;
  volatile uint32_t MO_83_MOAR;
  union {
    volatile uint32_t MO_83_MOCTR;
    volatile uint32_t MO_83_MOSTAT;
  };
  volatile uint32_t MO_84_MOFCR;
  volatile uint32_t MO_84_MOFGPR;
  volatile uint32_t MO_84_MOIPR;
  volatile uint32_t MO_84_MOAMR;
  volatile uint32_t MO_84_MODATAL;
  volatile uint32_t MO_84_MODATAH;
  volatile uint32_t MO_84_MOAR;
  union {
    volatile uint32_t MO_84_MOCTR;
    volatile uint32_t MO_84_MOSTAT;
  };
  volatile uint32_t MO_85_MOFCR;
  volatile uint32_t MO_85_MOFGPR;
  volatile uint32_t MO_85_MOIPR;
  volatile uint32_t MO_85_MOAMR;
  volatile uint32_t MO_85_MODATAL;
  volatile uint32_t MO_85_MODATAH;
  volatile uint32_t MO_85_MOAR;
  union {
    volatile uint32_t MO_85_MOCTR;
    volatile uint32_t MO_85_MOSTAT;
  };
  volatile uint32_t MO_86_MOFCR;
  volatile uint32_t MO_86_MOFGPR;
  volatile uint32_t MO_86_MOIPR;
  volatile uint32_t MO_86_MOAMR;
  volatile uint32_t MO_86_MODATAL;
  volatile uint32_t MO_86_MODATAH;
  volatile uint32_t MO_86_MOAR;
  union {
    volatile uint32_t MO_86_MOCTR;
    volatile uint32_t MO_86_MOSTAT;
  };
  volatile uint32_t MO_87_MOFCR;
  volatile uint32_t MO_87_MOFGPR;
  volatile uint32_t MO_87_MOIPR;
  volatile uint32_t MO_87_MOAMR;
  volatile uint32_t MO_87_MODATAL;
  volatile uint32_t MO_87_MODATAH;
  volatile uint32_t MO_87_MOAR;
  union {
    volatile uint32_t MO_87_MOCTR;
    volatile uint32_t MO_87_MOSTAT;
  };
  volatile uint32_t MO_88_MOFCR;
  volatile uint32_t MO_88_MOFGPR;
  volatile uint32_t MO_88_MOIPR;
  volatile uint32_t MO_88_MOAMR;
  volatile uint32_t MO_88_MODATAL;
  volatile uint32_t MO_88_MODATAH;
  volatile uint32_t MO_88_MOAR;
  union {
    volatile uint32_t MO_88_MOCTR;
    volatile uint32_t MO_88_MOSTAT;
  };
  volatile uint32_t MO_89_MOFCR;
  volatile uint32_t MO_89_MOFGPR;
  volatile uint32_t MO_89_MOIPR;
  volatile uint32_t MO_89_MOAMR;
  volatile uint32_t MO_89_MODATAL;
  volatile uint32_t MO_89_MODATAH;
  volatile uint32_t MO_89_MOAR;
  union {
    volatile uint32_t MO_89_MOCTR;
    volatile uint32_t MO_89_MOSTAT;
  };
  volatile uint32_t MO_90_MOFCR;
  volatile uint32_t MO_90_MOFGPR;
  volatile uint32_t MO_90_MOIPR;
  volatile uint32_t MO_90_MOAMR;
  volatile uint32_t MO_90_MODATAL;
  volatile uint32_t MO_90_MODATAH;
  volatile uint32_t MO_90_MOAR;
  union {
    volatile uint32_t MO_90_MOCTR;
    volatile uint32_t MO_90_MOSTAT;
  };
  volatile uint32_t MO_91_MOFCR;
  volatile uint32_t MO_91_MOFGPR;
  volatile uint32_t MO_91_MOIPR;
  volatile uint32_t MO_91_MOAMR;
  volatile uint32_t MO_91_MODATAL;
  volatile uint32_t MO_91_MODATAH;
  volatile uint32_t MO_91_MOAR;
  union {
    volatile uint32_t MO_91_MOCTR;
    volatile uint32_t MO_91_MOSTAT;
  };
  volatile uint32_t MO_92_MOFCR;
  volatile uint32_t MO_92_MOFGPR;
  volatile uint32_t MO_92_MOIPR;
  volatile uint32_t MO_92_MOAMR;
  volatile uint32_t MO_92_MODATAL;
  volatile uint32_t MO_92_MODATAH;
  volatile uint32_t MO_92_MOAR;
  union {
    volatile uint32_t MO_92_MOCTR;
    volatile uint32_t MO_92_MOSTAT;
  };
  volatile uint32_t MO_93_MOFCR;
  volatile uint32_t MO_93_MOFGPR;
  volatile uint32_t MO_93_MOIPR;
  volatile uint32_t MO_93_MOAMR;
  volatile uint32_t MO_93_MODATAL;
  volatile uint32_t MO_93_MODATAH;
  volatile uint32_t MO_93_MOAR;
  union {
    volatile uint32_t MO_93_MOCTR;
    volatile uint32_t MO_93_MOSTAT;
  };
  volatile uint32_t MO_94_MOFCR;
  volatile uint32_t MO_94_MOFGPR;
  volatile uint32_t MO_94_MOIPR;
  volatile uint32_t MO_94_MOAMR;
  volatile uint32_t MO_94_MODATAL;
  volatile uint32_t MO_94_MODATAH;
  volatile uint32_t MO_94_MOAR;
  union {
    volatile uint32_t MO_94_MOCTR;
    volatile uint32_t MO_94_MOSTAT;
  };
  volatile uint32_t MO_95_MOFCR;
  volatile uint32_t MO_95_MOFGPR;
  volatile uint32_t MO_95_MOIPR;
  volatile uint32_t MO_95_MOAMR;
  volatile uint32_t MO_95_MODATAL;
  volatile uint32_t MO_95_MODATAH;
  volatile uint32_t MO_95_MOAR;
  union {
    volatile uint32_t MO_95_MOCTR;
    volatile uint32_t MO_95_MOSTAT;
  };
  volatile uint32_t MO_96_MOFCR;
  volatile uint32_t MO_96_MOFGPR;
  volatile uint32_t MO_96_MOIPR;
  volatile uint32_t MO_96_MOAMR;
  volatile uint32_t MO_96_MODATAL;
  volatile uint32_t MO_96_MODATAH;
  volatile uint32_t MO_96_MOAR;
  union {
    volatile uint32_t MO_96_MOCTR;
    volatile uint32_t MO_96_MOSTAT;
  };
  volatile uint32_t MO_97_MOFCR;
  volatile uint32_t MO_97_MOFGPR;
  volatile uint32_t MO_97_MOIPR;
  volatile uint32_t MO_97_MOAMR;
  volatile uint32_t MO_97_MODATAL;
  volatile uint32_t MO_97_MODATAH;
  volatile uint32_t MO_97_MOAR;
  union {
    volatile uint32_t MO_97_MOCTR;
    volatile uint32_t MO_97_MOSTAT;
  };
  volatile uint32_t MO_98_MOFCR;
  volatile uint32_t MO_98_MOFGPR;
  volatile uint32_t MO_98_MOIPR;
  volatile uint32_t MO_98_MOAMR;
  volatile uint32_t MO_98_MODATAL;
  volatile uint32_t MO_98_MODATAH;
  volatile uint32_t MO_98_MOAR;
  union {
    volatile uint32_t MO_98_MOCTR;
    volatile uint32_t MO_98_MOSTAT;
  };
  volatile uint32_t MO_99_MOFCR;
  volatile uint32_t MO_99_MOFGPR;
  volatile uint32_t MO_99_MOIPR;
  volatile uint32_t MO_99_MOAMR;
  volatile uint32_t MO_99_MODATAL;
  volatile uint32_t MO_99_MODATAH;
  volatile uint32_t MO_99_MOAR;
  union {
    volatile uint32_t MO_99_MOCTR;
    volatile uint32_t MO_99_MOSTAT;
  };
  volatile uint32_t MO_100_MOFCR;
  volatile uint32_t MO_100_MOFGPR;
  volatile uint32_t MO_100_MOIPR;
  volatile uint32_t MO_100_MOAMR;
  volatile uint32_t MO_100_MODATAL;
  volatile uint32_t MO_100_MODATAH;
  volatile uint32_t MO_100_MOAR;
  union {
    volatile uint32_t MO_100_MOCTR;
    volatile uint32_t MO_100_MOSTAT;
  };
  volatile uint32_t MO_101_MOFCR;
  volatile uint32_t MO_101_MOFGPR;
  volatile uint32_t MO_101_MOIPR;
  volatile uint32_t MO_101_MOAMR;
  volatile uint32_t MO_101_MODATAL;
  volatile uint32_t MO_101_MODATAH;
  volatile uint32_t MO_101_MOAR;
  union {
    volatile uint32_t MO_101_MOCTR;
    volatile uint32_t MO_101_MOSTAT;
  };
  volatile uint32_t MO_102_MOFCR;
  volatile uint32_t MO_102_MOFGPR;
  volatile uint32_t MO_102_MOIPR;
  volatile uint32_t MO_102_MOAMR;
  volatile uint32_t MO_102_MODATAL;
  volatile uint32_t MO_102_MODATAH;
  volatile uint32_t MO_102_MOAR;
  union {
    volatile uint32_t MO_102_MOCTR;
    volatile uint32_t MO_102_MOSTAT;
  };
  volatile uint32_t MO_103_MOFCR;
  volatile uint32_t MO_103_MOFGPR;
  volatile uint32_t MO_103_MOIPR;
  volatile uint32_t MO_103_MOAMR;
  volatile uint32_t MO_103_MODATAL;
  volatile uint32_t MO_103_MODATAH;
  volatile uint32_t MO_103_MOAR;
  union {
    volatile uint32_t MO_103_MOCTR;
    volatile uint32_t MO_103_MOSTAT;
  };
  volatile uint32_t MO_104_MOFCR;
  volatile uint32_t MO_104_MOFGPR;
  volatile uint32_t MO_104_MOIPR;
  volatile uint32_t MO_104_MOAMR;
  volatile uint32_t MO_104_MODATAL;
  volatile uint32_t MO_104_MODATAH;
  volatile uint32_t MO_104_MOAR;
  union {
    volatile uint32_t MO_104_MOCTR;
    volatile uint32_t MO_104_MOSTAT;
  };
  volatile uint32_t MO_105_MOFCR;
  volatile uint32_t MO_105_MOFGPR;
  volatile uint32_t MO_105_MOIPR;
  volatile uint32_t MO_105_MOAMR;
  volatile uint32_t MO_105_MODATAL;
  volatile uint32_t MO_105_MODATAH;
  volatile uint32_t MO_105_MOAR;
  union {
    volatile uint32_t MO_105_MOCTR;
    volatile uint32_t MO_105_MOSTAT;
  };
  volatile uint32_t MO_106_MOFCR;
  volatile uint32_t MO_106_MOFGPR;
  volatile uint32_t MO_106_MOIPR;
  volatile uint32_t MO_106_MOAMR;
  volatile uint32_t MO_106_MODATAL;
  volatile uint32_t MO_106_MODATAH;
  volatile uint32_t MO_106_MOAR;
  union {
    volatile uint32_t MO_106_MOCTR;
    volatile uint32_t MO_106_MOSTAT;
  };
  volatile uint32_t MO_107_MOFCR;
  volatile uint32_t MO_107_MOFGPR;
  volatile uint32_t MO_107_MOIPR;
  volatile uint32_t MO_107_MOAMR;
  volatile uint32_t MO_107_MODATAL;
  volatile uint32_t MO_107_MODATAH;
  volatile uint32_t MO_107_MOAR;
  union {
    volatile uint32_t MO_107_MOCTR;
    volatile uint32_t MO_107_MOSTAT;
  };
  volatile uint32_t MO_108_MOFCR;
  volatile uint32_t MO_108_MOFGPR;
  volatile uint32_t MO_108_MOIPR;
  volatile uint32_t MO_108_MOAMR;
  volatile uint32_t MO_108_MODATAL;
  volatile uint32_t MO_108_MODATAH;
  volatile uint32_t MO_108_MOAR;
  union {
    volatile uint32_t MO_108_MOCTR;
    volatile uint32_t MO_108_MOSTAT;
  };
  volatile uint32_t MO_109_MOFCR;
  volatile uint32_t MO_109_MOFGPR;
  volatile uint32_t MO_109_MOIPR;
  volatile uint32_t MO_109_MOAMR;
  volatile uint32_t MO_109_MODATAL;
  volatile uint32_t MO_109_MODATAH;
  volatile uint32_t MO_109_MOAR;
  union {
    volatile uint32_t MO_109_MOCTR;
    volatile uint32_t MO_109_MOSTAT;
  };
  volatile uint32_t MO_110_MOFCR;
  volatile uint32_t MO_110_MOFGPR;
  volatile uint32_t MO_110_MOIPR;
  volatile uint32_t MO_110_MOAMR;
  volatile uint32_t MO_110_MODATAL;
  volatile uint32_t MO_110_MODATAH;
  volatile uint32_t MO_110_MOAR;
  union {
    volatile uint32_t MO_110_MOCTR;
    volatile uint32_t MO_110_MOSTAT;
  };
  volatile uint32_t MO_111_MOFCR;
  volatile uint32_t MO_111_MOFGPR;
  volatile uint32_t MO_111_MOIPR;
  volatile uint32_t MO_111_MOAMR;
  volatile uint32_t MO_111_MODATAL;
  volatile uint32_t MO_111_MODATAH;
  volatile uint32_t MO_111_MOAR;
  union {
    volatile uint32_t MO_111_MOCTR;
    volatile uint32_t MO_111_MOSTAT;
  };
  volatile uint32_t MO_112_MOFCR;
  volatile uint32_t MO_112_MOFGPR;
  volatile uint32_t MO_112_MOIPR;
  volatile uint32_t MO_112_MOAMR;
  volatile uint32_t MO_112_MODATAL;
  volatile uint32_t MO_112_MODATAH;
  volatile uint32_t MO_112_MOAR;
  union {
    volatile uint32_t MO_112_MOCTR;
    volatile uint32_t MO_112_MOSTAT;
  };
  volatile uint32_t MO_113_MOFCR;
  volatile uint32_t MO_113_MOFGPR;
  volatile uint32_t MO_113_MOIPR;
  volatile uint32_t MO_113_MOAMR;
  volatile uint32_t MO_113_MODATAL;
  volatile uint32_t MO_113_MODATAH;
  volatile uint32_t MO_113_MOAR;
  union {
    volatile uint32_t MO_113_MOCTR;
    volatile uint32_t MO_113_MOSTAT;
  };
  volatile uint32_t MO_114_MOFCR;
  volatile uint32_t MO_114_MOFGPR;
  volatile uint32_t MO_114_MOIPR;
  volatile uint32_t MO_114_MOAMR;
  volatile uint32_t MO_114_MODATAL;
  volatile uint32_t MO_114_MODATAH;
  volatile uint32_t MO_114_MOAR;
  union {
    volatile uint32_t MO_114_MOCTR;
    volatile uint32_t MO_114_MOSTAT;
  };
  volatile uint32_t MO_115_MOFCR;
  volatile uint32_t MO_115_MOFGPR;
  volatile uint32_t MO_115_MOIPR;
  volatile uint32_t MO_115_MOAMR;
  volatile uint32_t MO_115_MODATAL;
  volatile uint32_t MO_115_MODATAH;
  volatile uint32_t MO_115_MOAR;
  union {
    volatile uint32_t MO_115_MOCTR;
    volatile uint32_t MO_115_MOSTAT;
  };
  volatile uint32_t MO_116_MOFCR;
  volatile uint32_t MO_116_MOFGPR;
  volatile uint32_t MO_116_MOIPR;
  volatile uint32_t MO_116_MOAMR;
  volatile uint32_t MO_116_MODATAL;
  volatile uint32_t MO_116_MODATAH;
  volatile uint32_t MO_116_MOAR;
  union {
    volatile uint32_t MO_116_MOCTR;
    volatile uint32_t MO_116_MOSTAT;
  };
  volatile uint32_t MO_117_MOFCR;
  volatile uint32_t MO_117_MOFGPR;
  volatile uint32_t MO_117_MOIPR;
  volatile uint32_t MO_117_MOAMR;
  volatile uint32_t MO_117_MODATAL;
  volatile uint32_t MO_117_MODATAH;
  volatile uint32_t MO_117_MOAR;
  union {
    volatile uint32_t MO_117_MOCTR;
    volatile uint32_t MO_117_MOSTAT;
  };
  volatile uint32_t MO_118_MOFCR;
  volatile uint32_t MO_118_MOFGPR;
  volatile uint32_t MO_118_MOIPR;
  volatile uint32_t MO_118_MOAMR;
  volatile uint32_t MO_118_MODATAL;
  volatile uint32_t MO_118_MODATAH;
  volatile uint32_t MO_118_MOAR;
  union {
    volatile uint32_t MO_118_MOCTR;
    volatile uint32_t MO_118_MOSTAT;
  };
  volatile uint32_t MO_119_MOFCR;
  volatile uint32_t MO_119_MOFGPR;
  volatile uint32_t MO_119_MOIPR;
  volatile uint32_t MO_119_MOAMR;
  volatile uint32_t MO_119_MODATAL;
  volatile uint32_t MO_119_MODATAH;
  volatile uint32_t MO_119_MOAR;
  union {
    volatile uint32_t MO_119_MOCTR;
    volatile uint32_t MO_119_MOSTAT;
  };
  volatile uint32_t MO_120_MOFCR;
  volatile uint32_t MO_120_MOFGPR;
  volatile uint32_t MO_120_MOIPR;
  volatile uint32_t MO_120_MOAMR;
  volatile uint32_t MO_120_MODATAL;
  volatile uint32_t MO_120_MODATAH;
  volatile uint32_t MO_120_MOAR;
  union {
    volatile uint32_t MO_120_MOCTR;
    volatile uint32_t MO_120_MOSTAT;
  };
  volatile uint32_t MO_121_MOFCR;
  volatile uint32_t MO_121_MOFGPR;
  volatile uint32_t MO_121_MOIPR;
  volatile uint32_t MO_121_MOAMR;
  volatile uint32_t MO_121_MODATAL;
  volatile uint32_t MO_121_MODATAH;
  volatile uint32_t MO_121_MOAR;
  union {
    volatile uint32_t MO_121_MOCTR;
    volatile uint32_t MO_121_MOSTAT;
  };
  volatile uint32_t MO_122_MOFCR;
  volatile uint32_t MO_122_MOFGPR;
  volatile uint32_t MO_122_MOIPR;
  volatile uint32_t MO_122_MOAMR;
  volatile uint32_t MO_122_MODATAL;
  volatile uint32_t MO_122_MODATAH;
  volatile uint32_t MO_122_MOAR;
  union {
    volatile uint32_t MO_122_MOCTR;
    volatile uint32_t MO_122_MOSTAT;
  };
  volatile uint32_t MO_123_MOFCR;
  volatile uint32_t MO_123_MOFGPR;
  volatile uint32_t MO_123_MOIPR;
  volatile uint32_t MO_123_MOAMR;
  volatile uint32_t MO_123_MODATAL;
  volatile uint32_t MO_123_MODATAH;
  volatile uint32_t MO_123_MOAR;
  union {
    volatile uint32_t MO_123_MOCTR;
    volatile uint32_t MO_123_MOSTAT;
  };
  volatile uint32_t MO_124_MOFCR;
  volatile uint32_t MO_124_MOFGPR;
  volatile uint32_t MO_124_MOIPR;
  volatile uint32_t MO_124_MOAMR;
  volatile uint32_t MO_124_MODATAL;
  volatile uint32_t MO_124_MODATAH;
  volatile uint32_t MO_124_MOAR;
  union {
    volatile uint32_t MO_124_MOCTR;
    volatile uint32_t MO_124_MOSTAT;
  };
  volatile uint32_t MO_125_MOFCR;
  volatile uint32_t MO_125_MOFGPR;
  volatile uint32_t MO_125_MOIPR;
  volatile uint32_t MO_125_MOAMR;
  volatile uint32_t MO_125_MODATAL;
  volatile uint32_t MO_125_MODATAH;
  volatile uint32_t MO_125_MOAR;
  union {
    volatile uint32_t MO_125_MOCTR;
    volatile uint32_t MO_125_MOSTAT;
  };
  volatile uint32_t MO_126_MOFCR;
  volatile uint32_t MO_126_MOFGPR;
  volatile uint32_t MO_126_MOIPR;
  volatile uint32_t MO_126_MOAMR;
  volatile uint32_t MO_126_MODATAL;
  volatile uint32_t MO_126_MODATAH;
  volatile uint32_t MO_126_MOAR;
  union {
    volatile uint32_t MO_126_MOCTR;
    volatile uint32_t MO_126_MOSTAT;
  };
  volatile uint32_t MO_127_MOFCR;
  volatile uint32_t MO_127_MOFGPR;
  volatile uint32_t MO_127_MOIPR;
  volatile uint32_t MO_127_MOAMR;
  volatile uint32_t MO_127_MODATAL;
  volatile uint32_t MO_127_MODATAH;
  volatile uint32_t MO_127_MOAR;
  union {
    volatile uint32_t MO_127_MOCTR;
    volatile uint32_t MO_127_MOSTAT;
  };
  volatile uint32_t MO_128_MOFCR;
  volatile uint32_t MO_128_MOFGPR;
  volatile uint32_t MO_128_MOIPR;
  volatile uint32_t MO_128_MOAMR;
  volatile uint32_t MO_128_MODATAL;
  volatile uint32_t MO_128_MODATAH;
  volatile uint32_t MO_128_MOAR;
  union {
    volatile uint32_t MO_128_MOCTR;
    volatile uint32_t MO_128_MOSTAT;
  };
  volatile uint32_t MO_129_MOFCR;
  volatile uint32_t MO_129_MOFGPR;
  volatile uint32_t MO_129_MOIPR;
  volatile uint32_t MO_129_MOAMR;
  volatile uint32_t MO_129_MODATAL;
  volatile uint32_t MO_129_MODATAH;
  volatile uint32_t MO_129_MOAR;
  union {
    volatile uint32_t MO_129_MOCTR;
    volatile uint32_t MO_129_MOSTAT;
  };
  volatile uint32_t MO_130_MOFCR;
  volatile uint32_t MO_130_MOFGPR;
  volatile uint32_t MO_130_MOIPR;
  volatile uint32_t MO_130_MOAMR;
  volatile uint32_t MO_130_MODATAL;
  volatile uint32_t MO_130_MODATAH;
  volatile uint32_t MO_130_MOAR;
  union {
    volatile uint32_t MO_130_MOCTR;
    volatile uint32_t MO_130_MOSTAT;
  };
  volatile uint32_t MO_131_MOFCR;
  volatile uint32_t MO_131_MOFGPR;
  volatile uint32_t MO_131_MOIPR;
  volatile uint32_t MO_131_MOAMR;
  volatile uint32_t MO_131_MODATAL;
  volatile uint32_t MO_131_MODATAH;
  volatile uint32_t MO_131_MOAR;
  union {
    volatile uint32_t MO_131_MOCTR;
    volatile uint32_t MO_131_MOSTAT;
  };
  volatile uint32_t MO_132_MOFCR;
  volatile uint32_t MO_132_MOFGPR;
  volatile uint32_t MO_132_MOIPR;
  volatile uint32_t MO_132_MOAMR;
  volatile uint32_t MO_132_MODATAL;
  volatile uint32_t MO_132_MODATAH;
  volatile uint32_t MO_132_MOAR;
  union {
    volatile uint32_t MO_132_MOCTR;
    volatile uint32_t MO_132_MOSTAT;
  };
  volatile uint32_t MO_133_MOFCR;
  volatile uint32_t MO_133_MOFGPR;
  volatile uint32_t MO_133_MOIPR;
  volatile uint32_t MO_133_MOAMR;
  volatile uint32_t MO_133_MODATAL;
  volatile uint32_t MO_133_MODATAH;
  volatile uint32_t MO_133_MOAR;
  union {
    volatile uint32_t MO_133_MOCTR;
    volatile uint32_t MO_133_MOSTAT;
  };
  volatile uint32_t MO_134_MOFCR;
  volatile uint32_t MO_134_MOFGPR;
  volatile uint32_t MO_134_MOIPR;
  volatile uint32_t MO_134_MOAMR;
  volatile uint32_t MO_134_MODATAL;
  volatile uint32_t MO_134_MODATAH;
  volatile uint32_t MO_134_MOAR;
  union {
    volatile uint32_t MO_134_MOCTR;
    volatile uint32_t MO_134_MOSTAT;
  };
  volatile uint32_t MO_135_MOFCR;
  volatile uint32_t MO_135_MOFGPR;
  volatile uint32_t MO_135_MOIPR;
  volatile uint32_t MO_135_MOAMR;
  volatile uint32_t MO_135_MODATAL;
  volatile uint32_t MO_135_MODATAH;
  volatile uint32_t MO_135_MOAR;
  union {
    volatile uint32_t MO_135_MOCTR;
    volatile uint32_t MO_135_MOSTAT;
  };
  volatile uint32_t MO_136_MOFCR;
  volatile uint32_t MO_136_MOFGPR;
  volatile uint32_t MO_136_MOIPR;
  volatile uint32_t MO_136_MOAMR;
  volatile uint32_t MO_136_MODATAL;
  volatile uint32_t MO_136_MODATAH;
  volatile uint32_t MO_136_MOAR;
  union {
    volatile uint32_t MO_136_MOCTR;
    volatile uint32_t MO_136_MOSTAT;
  };
  volatile uint32_t MO_137_MOFCR;
  volatile uint32_t MO_137_MOFGPR;
  volatile uint32_t MO_137_MOIPR;
  volatile uint32_t MO_137_MOAMR;
  volatile uint32_t MO_137_MODATAL;
  volatile uint32_t MO_137_MODATAH;
  volatile uint32_t MO_137_MOAR;
  union {
    volatile uint32_t MO_137_MOCTR;
    volatile uint32_t MO_137_MOSTAT;
  };
  volatile uint32_t MO_138_MOFCR;
  volatile uint32_t MO_138_MOFGPR;
  volatile uint32_t MO_138_MOIPR;
  volatile uint32_t MO_138_MOAMR;
  volatile uint32_t MO_138_MODATAL;
  volatile uint32_t MO_138_MODATAH;
  volatile uint32_t MO_138_MOAR;
  union {
    volatile uint32_t MO_138_MOCTR;
    volatile uint32_t MO_138_MOSTAT;
  };
  volatile uint32_t MO_139_MOFCR;
  volatile uint32_t MO_139_MOFGPR;
  volatile uint32_t MO_139_MOIPR;
  volatile uint32_t MO_139_MOAMR;
  volatile uint32_t MO_139_MODATAL;
  volatile uint32_t MO_139_MODATAH;
  volatile uint32_t MO_139_MOAR;
  union {
    volatile uint32_t MO_139_MOCTR;
    volatile uint32_t MO_139_MOSTAT;
  };
  volatile uint32_t MO_140_MOFCR;
  volatile uint32_t MO_140_MOFGPR;
  volatile uint32_t MO_140_MOIPR;
  volatile uint32_t MO_140_MOAMR;
  volatile uint32_t MO_140_MODATAL;
  volatile uint32_t MO_140_MODATAH;
  volatile uint32_t MO_140_MOAR;
  union {
    volatile uint32_t MO_140_MOCTR;
    volatile uint32_t MO_140_MOSTAT;
  };
  volatile uint32_t MO_141_MOFCR;
  volatile uint32_t MO_141_MOFGPR;
  volatile uint32_t MO_141_MOIPR;
  volatile uint32_t MO_141_MOAMR;
  volatile uint32_t MO_141_MODATAL;
  volatile uint32_t MO_141_MODATAH;
  volatile uint32_t MO_141_MOAR;
  union {
    volatile uint32_t MO_141_MOCTR;
    volatile uint32_t MO_141_MOSTAT;
  };
  volatile uint32_t MO_142_MOFCR;
  volatile uint32_t MO_142_MOFGPR;
  volatile uint32_t MO_142_MOIPR;
  volatile uint32_t MO_142_MOAMR;
  volatile uint32_t MO_142_MODATAL;
  volatile uint32_t MO_142_MODATAH;
  volatile uint32_t MO_142_MOAR;
  union {
    volatile uint32_t MO_142_MOCTR;
    volatile uint32_t MO_142_MOSTAT;
  };
  volatile uint32_t MO_143_MOFCR;
  volatile uint32_t MO_143_MOFGPR;
  volatile uint32_t MO_143_MOIPR;
  volatile uint32_t MO_143_MOAMR;
  volatile uint32_t MO_143_MODATAL;
  volatile uint32_t MO_143_MODATAH;
  volatile uint32_t MO_143_MOAR;
  union {
    volatile uint32_t MO_143_MOCTR;
    volatile uint32_t MO_143_MOSTAT;
  };
  volatile uint32_t MO_144_MOFCR;
  volatile uint32_t MO_144_MOFGPR;
  volatile uint32_t MO_144_MOIPR;
  volatile uint32_t MO_144_MOAMR;
  volatile uint32_t MO_144_MODATAL;
  volatile uint32_t MO_144_MODATAH;
  volatile uint32_t MO_144_MOAR;
  union {
    volatile uint32_t MO_144_MOCTR;
    volatile uint32_t MO_144_MOSTAT;
  };
  volatile uint32_t MO_145_MOFCR;
  volatile uint32_t MO_145_MOFGPR;
  volatile uint32_t MO_145_MOIPR;
  volatile uint32_t MO_145_MOAMR;
  volatile uint32_t MO_145_MODATAL;
  volatile uint32_t MO_145_MODATAH;
  volatile uint32_t MO_145_MOAR;
  union {
    volatile uint32_t MO_145_MOCTR;
    volatile uint32_t MO_145_MOSTAT;
  };
  volatile uint32_t MO_146_MOFCR;
  volatile uint32_t MO_146_MOFGPR;
  volatile uint32_t MO_146_MOIPR;
  volatile uint32_t MO_146_MOAMR;
  volatile uint32_t MO_146_MODATAL;
  volatile uint32_t MO_146_MODATAH;
  volatile uint32_t MO_146_MOAR;
  union {
    volatile uint32_t MO_146_MOCTR;
    volatile uint32_t MO_146_MOSTAT;
  };
  volatile uint32_t MO_147_MOFCR;
  volatile uint32_t MO_147_MOFGPR;
  volatile uint32_t MO_147_MOIPR;
  volatile uint32_t MO_147_MOAMR;
  volatile uint32_t MO_147_MODATAL;
  volatile uint32_t MO_147_MODATAH;
  volatile uint32_t MO_147_MOAR;
  union {
    volatile uint32_t MO_147_MOCTR;
    volatile uint32_t MO_147_MOSTAT;
  };
  volatile uint32_t MO_148_MOFCR;
  volatile uint32_t MO_148_MOFGPR;
  volatile uint32_t MO_148_MOIPR;
  volatile uint32_t MO_148_MOAMR;
  volatile uint32_t MO_148_MODATAL;
  volatile uint32_t MO_148_MODATAH;
  volatile uint32_t MO_148_MOAR;
  union {
    volatile uint32_t MO_148_MOCTR;
    volatile uint32_t MO_148_MOSTAT;
  };
  volatile uint32_t MO_149_MOFCR;
  volatile uint32_t MO_149_MOFGPR;
  volatile uint32_t MO_149_MOIPR;
  volatile uint32_t MO_149_MOAMR;
  volatile uint32_t MO_149_MODATAL;
  volatile uint32_t MO_149_MODATAH;
  volatile uint32_t MO_149_MOAR;
  union {
    volatile uint32_t MO_149_MOCTR;
    volatile uint32_t MO_149_MOSTAT;
  };
  volatile uint32_t MO_150_MOFCR;
  volatile uint32_t MO_150_MOFGPR;
  volatile uint32_t MO_150_MOIPR;
  volatile uint32_t MO_150_MOAMR;
  volatile uint32_t MO_150_MODATAL;
  volatile uint32_t MO_150_MODATAH;
  volatile uint32_t MO_150_MOAR;
  union {
    volatile uint32_t MO_150_MOCTR;
    volatile uint32_t MO_150_MOSTAT;
  };
  volatile uint32_t MO_151_MOFCR;
  volatile uint32_t MO_151_MOFGPR;
  volatile uint32_t MO_151_MOIPR;
  volatile uint32_t MO_151_MOAMR;
  volatile uint32_t MO_151_MODATAL;
  volatile uint32_t MO_151_MODATAH;
  volatile uint32_t MO_151_MOAR;
  union {
    volatile uint32_t MO_151_MOCTR;
    volatile uint32_t MO_151_MOSTAT;
  };
  volatile uint32_t MO_152_MOFCR;
  volatile uint32_t MO_152_MOFGPR;
  volatile uint32_t MO_152_MOIPR;
  volatile uint32_t MO_152_MOAMR;
  volatile uint32_t MO_152_MODATAL;
  volatile uint32_t MO_152_MODATAH;
  volatile uint32_t MO_152_MOAR;
  union {
    volatile uint32_t MO_152_MOCTR;
    volatile uint32_t MO_152_MOSTAT;
  };
  volatile uint32_t MO_153_MOFCR;
  volatile uint32_t MO_153_MOFGPR;
  volatile uint32_t MO_153_MOIPR;
  volatile uint32_t MO_153_MOAMR;
  volatile uint32_t MO_153_MODATAL;
  volatile uint32_t MO_153_MODATAH;
  volatile uint32_t MO_153_MOAR;
  union {
    volatile uint32_t MO_153_MOCTR;
    volatile uint32_t MO_153_MOSTAT;
  };
  volatile uint32_t MO_154_MOFCR;
  volatile uint32_t MO_154_MOFGPR;
  volatile uint32_t MO_154_MOIPR;
  volatile uint32_t MO_154_MOAMR;
  volatile uint32_t MO_154_MODATAL;
  volatile uint32_t MO_154_MODATAH;
  volatile uint32_t MO_154_MOAR;
  union {
    volatile uint32_t MO_154_MOCTR;
    volatile uint32_t MO_154_MOSTAT;
  };
  volatile uint32_t MO_155_MOFCR;
  volatile uint32_t MO_155_MOFGPR;
  volatile uint32_t MO_155_MOIPR;
  volatile uint32_t MO_155_MOAMR;
  volatile uint32_t MO_155_MODATAL;
  volatile uint32_t MO_155_MODATAH;
  volatile uint32_t MO_155_MOAR;
  union {
    volatile uint32_t MO_155_MOCTR;
    volatile uint32_t MO_155_MOSTAT;
  };
  volatile uint32_t MO_156_MOFCR;
  volatile uint32_t MO_156_MOFGPR;
  volatile uint32_t MO_156_MOIPR;
  volatile uint32_t MO_156_MOAMR;
  volatile uint32_t MO_156_MODATAL;
  volatile uint32_t MO_156_MODATAH;
  volatile uint32_t MO_156_MOAR;
  union {
    volatile uint32_t MO_156_MOCTR;
    volatile uint32_t MO_156_MOSTAT;
  };
  volatile uint32_t MO_157_MOFCR;
  volatile uint32_t MO_157_MOFGPR;
  volatile uint32_t MO_157_MOIPR;
  volatile uint32_t MO_157_MOAMR;
  volatile uint32_t MO_157_MODATAL;
  volatile uint32_t MO_157_MODATAH;
  volatile uint32_t MO_157_MOAR;
  union {
    volatile uint32_t MO_157_MOCTR;
    volatile uint32_t MO_157_MOSTAT;
  };
  volatile uint32_t MO_158_MOFCR;
  volatile uint32_t MO_158_MOFGPR;
  volatile uint32_t MO_158_MOIPR;
  volatile uint32_t MO_158_MOAMR;
  volatile uint32_t MO_158_MODATAL;
  volatile uint32_t MO_158_MODATAH;
  volatile uint32_t MO_158_MOAR;
  union {
    volatile uint32_t MO_158_MOCTR;
    volatile uint32_t MO_158_MOSTAT;
  };
  volatile uint32_t MO_159_MOFCR;
  volatile uint32_t MO_159_MOFGPR;
  volatile uint32_t MO_159_MOIPR;
  volatile uint32_t MO_159_MOAMR;
  volatile uint32_t MO_159_MODATAL;
  volatile uint32_t MO_159_MODATAH;
  volatile uint32_t MO_159_MOAR;
  union {
    volatile uint32_t MO_159_MOCTR;
    volatile uint32_t MO_159_MOSTAT;
  };
  volatile uint32_t MO_160_MOFCR;
  volatile uint32_t MO_160_MOFGPR;
  volatile uint32_t MO_160_MOIPR;
  volatile uint32_t MO_160_MOAMR;
  volatile uint32_t MO_160_MODATAL;
  volatile uint32_t MO_160_MODATAH;
  volatile uint32_t MO_160_MOAR;
  union {
    volatile uint32_t MO_160_MOCTR;
    volatile uint32_t MO_160_MOSTAT;
  };
  volatile uint32_t MO_161_MOFCR;
  volatile uint32_t MO_161_MOFGPR;
  volatile uint32_t MO_161_MOIPR;
  volatile uint32_t MO_161_MOAMR;
  volatile uint32_t MO_161_MODATAL;
  volatile uint32_t MO_161_MODATAH;
  volatile uint32_t MO_161_MOAR;
  union {
    volatile uint32_t MO_161_MOCTR;
    volatile uint32_t MO_161_MOSTAT;
  };
  volatile uint32_t MO_162_MOFCR;
  volatile uint32_t MO_162_MOFGPR;
  volatile uint32_t MO_162_MOIPR;
  volatile uint32_t MO_162_MOAMR;
  volatile uint32_t MO_162_MODATAL;
  volatile uint32_t MO_162_MODATAH;
  volatile uint32_t MO_162_MOAR;
  union {
    volatile uint32_t MO_162_MOCTR;
    volatile uint32_t MO_162_MOSTAT;
  };
  volatile uint32_t MO_163_MOFCR;
  volatile uint32_t MO_163_MOFGPR;
  volatile uint32_t MO_163_MOIPR;
  volatile uint32_t MO_163_MOAMR;
  volatile uint32_t MO_163_MODATAL;
  volatile uint32_t MO_163_MODATAH;
  volatile uint32_t MO_163_MOAR;
  union {
    volatile uint32_t MO_163_MOCTR;
    volatile uint32_t MO_163_MOSTAT;
  };
  volatile uint32_t MO_164_MOFCR;
  volatile uint32_t MO_164_MOFGPR;
  volatile uint32_t MO_164_MOIPR;
  volatile uint32_t MO_164_MOAMR;
  volatile uint32_t MO_164_MODATAL;
  volatile uint32_t MO_164_MODATAH;
  volatile uint32_t MO_164_MOAR;
  union {
    volatile uint32_t MO_164_MOCTR;
    volatile uint32_t MO_164_MOSTAT;
  };
  volatile uint32_t MO_165_MOFCR;
  volatile uint32_t MO_165_MOFGPR;
  volatile uint32_t MO_165_MOIPR;
  volatile uint32_t MO_165_MOAMR;
  volatile uint32_t MO_165_MODATAL;
  volatile uint32_t MO_165_MODATAH;
  volatile uint32_t MO_165_MOAR;
  union {
    volatile uint32_t MO_165_MOCTR;
    volatile uint32_t MO_165_MOSTAT;
  };
  volatile uint32_t MO_166_MOFCR;
  volatile uint32_t MO_166_MOFGPR;
  volatile uint32_t MO_166_MOIPR;
  volatile uint32_t MO_166_MOAMR;
  volatile uint32_t MO_166_MODATAL;
  volatile uint32_t MO_166_MODATAH;
  volatile uint32_t MO_166_MOAR;
  union {
    volatile uint32_t MO_166_MOCTR;
    volatile uint32_t MO_166_MOSTAT;
  };
  volatile uint32_t MO_167_MOFCR;
  volatile uint32_t MO_167_MOFGPR;
  volatile uint32_t MO_167_MOIPR;
  volatile uint32_t MO_167_MOAMR;
  volatile uint32_t MO_167_MODATAL;
  volatile uint32_t MO_167_MODATAH;
  volatile uint32_t MO_167_MOAR;
  union {
    volatile uint32_t MO_167_MOCTR;
    volatile uint32_t MO_167_MOSTAT;
  };
  volatile uint32_t MO_168_MOFCR;
  volatile uint32_t MO_168_MOFGPR;
  volatile uint32_t MO_168_MOIPR;
  volatile uint32_t MO_168_MOAMR;
  volatile uint32_t MO_168_MODATAL;
  volatile uint32_t MO_168_MODATAH;
  volatile uint32_t MO_168_MOAR;
  union {
    volatile uint32_t MO_168_MOCTR;
    volatile uint32_t MO_168_MOSTAT;
  };
  volatile uint32_t MO_169_MOFCR;
  volatile uint32_t MO_169_MOFGPR;
  volatile uint32_t MO_169_MOIPR;
  volatile uint32_t MO_169_MOAMR;
  volatile uint32_t MO_169_MODATAL;
  volatile uint32_t MO_169_MODATAH;
  volatile uint32_t MO_169_MOAR;
  union {
    volatile uint32_t MO_169_MOCTR;
    volatile uint32_t MO_169_MOSTAT;
  };
  volatile uint32_t MO_170_MOFCR;
  volatile uint32_t MO_170_MOFGPR;
  volatile uint32_t MO_170_MOIPR;
  volatile uint32_t MO_170_MOAMR;
  volatile uint32_t MO_170_MODATAL;
  volatile uint32_t MO_170_MODATAH;
  volatile uint32_t MO_170_MOAR;
  union {
    volatile uint32_t MO_170_MOCTR;
    volatile uint32_t MO_170_MOSTAT;
  };
  volatile uint32_t MO_171_MOFCR;
  volatile uint32_t MO_171_MOFGPR;
  volatile uint32_t MO_171_MOIPR;
  volatile uint32_t MO_171_MOAMR;
  volatile uint32_t MO_171_MODATAL;
  volatile uint32_t MO_171_MODATAH;
  volatile uint32_t MO_171_MOAR;
  union {
    volatile uint32_t MO_171_MOCTR;
    volatile uint32_t MO_171_MOSTAT;
  };
  volatile uint32_t MO_172_MOFCR;
  volatile uint32_t MO_172_MOFGPR;
  volatile uint32_t MO_172_MOIPR;
  volatile uint32_t MO_172_MOAMR;
  volatile uint32_t MO_172_MODATAL;
  volatile uint32_t MO_172_MODATAH;
  volatile uint32_t MO_172_MOAR;
  union {
    volatile uint32_t MO_172_MOCTR;
    volatile uint32_t MO_172_MOSTAT;
  };
  volatile uint32_t MO_173_MOFCR;
  volatile uint32_t MO_173_MOFGPR;
  volatile uint32_t MO_173_MOIPR;
  volatile uint32_t MO_173_MOAMR;
  volatile uint32_t MO_173_MODATAL;
  volatile uint32_t MO_173_MODATAH;
  volatile uint32_t MO_173_MOAR;
  union {
    volatile uint32_t MO_173_MOCTR;
    volatile uint32_t MO_173_MOSTAT;
  };
  volatile uint32_t MO_174_MOFCR;
  volatile uint32_t MO_174_MOFGPR;
  volatile uint32_t MO_174_MOIPR;
  volatile uint32_t MO_174_MOAMR;
  volatile uint32_t MO_174_MODATAL;
  volatile uint32_t MO_174_MODATAH;
  volatile uint32_t MO_174_MOAR;
  union {
    volatile uint32_t MO_174_MOCTR;
    volatile uint32_t MO_174_MOSTAT;
  };
  volatile uint32_t MO_175_MOFCR;
  volatile uint32_t MO_175_MOFGPR;
  volatile uint32_t MO_175_MOIPR;
  volatile uint32_t MO_175_MOAMR;
  volatile uint32_t MO_175_MODATAL;
  volatile uint32_t MO_175_MODATAH;
  volatile uint32_t MO_175_MOAR;
  union {
    volatile uint32_t MO_175_MOCTR;
    volatile uint32_t MO_175_MOSTAT;
  };
  volatile uint32_t MO_176_MOFCR;
  volatile uint32_t MO_176_MOFGPR;
  volatile uint32_t MO_176_MOIPR;
  volatile uint32_t MO_176_MOAMR;
  volatile uint32_t MO_176_MODATAL;
  volatile uint32_t MO_176_MODATAH;
  volatile uint32_t MO_176_MOAR;
  union {
    volatile uint32_t MO_176_MOCTR;
    volatile uint32_t MO_176_MOSTAT;
  };
  volatile uint32_t MO_177_MOFCR;
  volatile uint32_t MO_177_MOFGPR;
  volatile uint32_t MO_177_MOIPR;
  volatile uint32_t MO_177_MOAMR;
  volatile uint32_t MO_177_MODATAL;
  volatile uint32_t MO_177_MODATAH;
  volatile uint32_t MO_177_MOAR;
  union {
    volatile uint32_t MO_177_MOCTR;
    volatile uint32_t MO_177_MOSTAT;
  };
  volatile uint32_t MO_178_MOFCR;
  volatile uint32_t MO_178_MOFGPR;
  volatile uint32_t MO_178_MOIPR;
  volatile uint32_t MO_178_MOAMR;
  volatile uint32_t MO_178_MODATAL;
  volatile uint32_t MO_178_MODATAH;
  volatile uint32_t MO_178_MOAR;
  union {
    volatile uint32_t MO_178_MOCTR;
    volatile uint32_t MO_178_MOSTAT;
  };
  volatile uint32_t MO_179_MOFCR;
  volatile uint32_t MO_179_MOFGPR;
  volatile uint32_t MO_179_MOIPR;
  volatile uint32_t MO_179_MOAMR;
  volatile uint32_t MO_179_MODATAL;
  volatile uint32_t MO_179_MODATAH;
  volatile uint32_t MO_179_MOAR;
  union {
    volatile uint32_t MO_179_MOCTR;
    volatile uint32_t MO_179_MOSTAT;
  };
  volatile uint32_t MO_180_MOFCR;
  volatile uint32_t MO_180_MOFGPR;
  volatile uint32_t MO_180_MOIPR;
  volatile uint32_t MO_180_MOAMR;
  volatile uint32_t MO_180_MODATAL;
  volatile uint32_t MO_180_MODATAH;
  volatile uint32_t MO_180_MOAR;
  union {
    volatile uint32_t MO_180_MOCTR;
    volatile uint32_t MO_180_MOSTAT;
  };
  volatile uint32_t MO_181_MOFCR;
  volatile uint32_t MO_181_MOFGPR;
  volatile uint32_t MO_181_MOIPR;
  volatile uint32_t MO_181_MOAMR;
  volatile uint32_t MO_181_MODATAL;
  volatile uint32_t MO_181_MODATAH;
  volatile uint32_t MO_181_MOAR;
  union {
    volatile uint32_t MO_181_MOCTR;
    volatile uint32_t MO_181_MOSTAT;
  };
  volatile uint32_t MO_182_MOFCR;
  volatile uint32_t MO_182_MOFGPR;
  volatile uint32_t MO_182_MOIPR;
  volatile uint32_t MO_182_MOAMR;
  volatile uint32_t MO_182_MODATAL;
  volatile uint32_t MO_182_MODATAH;
  volatile uint32_t MO_182_MOAR;
  union {
    volatile uint32_t MO_182_MOCTR;
    volatile uint32_t MO_182_MOSTAT;
  };
  volatile uint32_t MO_183_MOFCR;
  volatile uint32_t MO_183_MOFGPR;
  volatile uint32_t MO_183_MOIPR;
  volatile uint32_t MO_183_MOAMR;
  volatile uint32_t MO_183_MODATAL;
  volatile uint32_t MO_183_MODATAH;
  volatile uint32_t MO_183_MOAR;
  union {
    volatile uint32_t MO_183_MOCTR;
    volatile uint32_t MO_183_MOSTAT;
  };
  volatile uint32_t MO_184_MOFCR;
  volatile uint32_t MO_184_MOFGPR;
  volatile uint32_t MO_184_MOIPR;
  volatile uint32_t MO_184_MOAMR;
  volatile uint32_t MO_184_MODATAL;
  volatile uint32_t MO_184_MODATAH;
  volatile uint32_t MO_184_MOAR;
  union {
    volatile uint32_t MO_184_MOCTR;
    volatile uint32_t MO_184_MOSTAT;
  };
  volatile uint32_t MO_185_MOFCR;
  volatile uint32_t MO_185_MOFGPR;
  volatile uint32_t MO_185_MOIPR;
  volatile uint32_t MO_185_MOAMR;
  volatile uint32_t MO_185_MODATAL;
  volatile uint32_t MO_185_MODATAH;
  volatile uint32_t MO_185_MOAR;
  union {
    volatile uint32_t MO_185_MOCTR;
    volatile uint32_t MO_185_MOSTAT;
  };
  volatile uint32_t MO_186_MOFCR;
  volatile uint32_t MO_186_MOFGPR;
  volatile uint32_t MO_186_MOIPR;
  volatile uint32_t MO_186_MOAMR;
  volatile uint32_t MO_186_MODATAL;
  volatile uint32_t MO_186_MODATAH;
  volatile uint32_t MO_186_MOAR;
  union {
    volatile uint32_t MO_186_MOCTR;
    volatile uint32_t MO_186_MOSTAT;
  };
  volatile uint32_t MO_187_MOFCR;
  volatile uint32_t MO_187_MOFGPR;
  volatile uint32_t MO_187_MOIPR;
  volatile uint32_t MO_187_MOAMR;
  volatile uint32_t MO_187_MODATAL;
  volatile uint32_t MO_187_MODATAH;
  volatile uint32_t MO_187_MOAR;
  union {
    volatile uint32_t MO_187_MOCTR;
    volatile uint32_t MO_187_MOSTAT;
  };
  volatile uint32_t MO_188_MOFCR;
  volatile uint32_t MO_188_MOFGPR;
  volatile uint32_t MO_188_MOIPR;
  volatile uint32_t MO_188_MOAMR;
  volatile uint32_t MO_188_MODATAL;
  volatile uint32_t MO_188_MODATAH;
  volatile uint32_t MO_188_MOAR;
  union {
    volatile uint32_t MO_188_MOCTR;
    volatile uint32_t MO_188_MOSTAT;
  };
  volatile uint32_t MO_189_MOFCR;
  volatile uint32_t MO_189_MOFGPR;
  volatile uint32_t MO_189_MOIPR;
  volatile uint32_t MO_189_MOAMR;
  volatile uint32_t MO_189_MODATAL;
  volatile uint32_t MO_189_MODATAH;
  volatile uint32_t MO_189_MOAR;
  union {
    volatile uint32_t MO_189_MOCTR;
    volatile uint32_t MO_189_MOSTAT;
  };
  volatile uint32_t MO_190_MOFCR;
  volatile uint32_t MO_190_MOFGPR;
  volatile uint32_t MO_190_MOIPR;
  volatile uint32_t MO_190_MOAMR;
  volatile uint32_t MO_190_MODATAL;
  volatile uint32_t MO_190_MODATAH;
  volatile uint32_t MO_190_MOAR;
  union {
    volatile uint32_t MO_190_MOCTR;
    volatile uint32_t MO_190_MOSTAT;
  };
  volatile uint32_t MO_191_MOFCR;
  volatile uint32_t MO_191_MOFGPR;
  volatile uint32_t MO_191_MOIPR;
  volatile uint32_t MO_191_MOAMR;
  volatile uint32_t MO_191_MODATAL;
  volatile uint32_t MO_191_MODATAH;
  volatile uint32_t MO_191_MOAR;
  union {
    volatile uint32_t MO_191_MOCTR;
    volatile uint32_t MO_191_MOSTAT;
  };
  volatile uint32_t MO_192_MOFCR;
  volatile uint32_t MO_192_MOFGPR;
  volatile uint32_t MO_192_MOIPR;
  volatile uint32_t MO_192_MOAMR;
  volatile uint32_t MO_192_MODATAL;
  volatile uint32_t MO_192_MODATAH;
  volatile uint32_t MO_192_MOAR;
  union {
    volatile uint32_t MO_192_MOCTR;
    volatile uint32_t MO_192_MOSTAT;
  };
  volatile uint32_t MO_193_MOFCR;
  volatile uint32_t MO_193_MOFGPR;
  volatile uint32_t MO_193_MOIPR;
  volatile uint32_t MO_193_MOAMR;
  volatile uint32_t MO_193_MODATAL;
  volatile uint32_t MO_193_MODATAH;
  volatile uint32_t MO_193_MOAR;
  union {
    volatile uint32_t MO_193_MOCTR;
    volatile uint32_t MO_193_MOSTAT;
  };
  volatile uint32_t MO_194_MOFCR;
  volatile uint32_t MO_194_MOFGPR;
  volatile uint32_t MO_194_MOIPR;
  volatile uint32_t MO_194_MOAMR;
  volatile uint32_t MO_194_MODATAL;
  volatile uint32_t MO_194_MODATAH;
  volatile uint32_t MO_194_MOAR;
  union {
    volatile uint32_t MO_194_MOCTR;
    volatile uint32_t MO_194_MOSTAT;
  };
  volatile uint32_t MO_195_MOFCR;
  volatile uint32_t MO_195_MOFGPR;
  volatile uint32_t MO_195_MOIPR;
  volatile uint32_t MO_195_MOAMR;
  volatile uint32_t MO_195_MODATAL;
  volatile uint32_t MO_195_MODATAH;
  volatile uint32_t MO_195_MOAR;
  union {
    volatile uint32_t MO_195_MOCTR;
    volatile uint32_t MO_195_MOSTAT;
  };
  volatile uint32_t MO_196_MOFCR;
  volatile uint32_t MO_196_MOFGPR;
  volatile uint32_t MO_196_MOIPR;
  volatile uint32_t MO_196_MOAMR;
  volatile uint32_t MO_196_MODATAL;
  volatile uint32_t MO_196_MODATAH;
  volatile uint32_t MO_196_MOAR;
  union {
    volatile uint32_t MO_196_MOCTR;
    volatile uint32_t MO_196_MOSTAT;
  };
  volatile uint32_t MO_197_MOFCR;
  volatile uint32_t MO_197_MOFGPR;
  volatile uint32_t MO_197_MOIPR;
  volatile uint32_t MO_197_MOAMR;
  volatile uint32_t MO_197_MODATAL;
  volatile uint32_t MO_197_MODATAH;
  volatile uint32_t MO_197_MOAR;
  union {
    volatile uint32_t MO_197_MOCTR;
    volatile uint32_t MO_197_MOSTAT;
  };
  volatile uint32_t MO_198_MOFCR;
  volatile uint32_t MO_198_MOFGPR;
  volatile uint32_t MO_198_MOIPR;
  volatile uint32_t MO_198_MOAMR;
  volatile uint32_t MO_198_MODATAL;
  volatile uint32_t MO_198_MODATAH;
  volatile uint32_t MO_198_MOAR;
  union {
    volatile uint32_t MO_198_MOCTR;
    volatile uint32_t MO_198_MOSTAT;
  };
  volatile uint32_t MO_199_MOFCR;
  volatile uint32_t MO_199_MOFGPR;
  volatile uint32_t MO_199_MOIPR;
  volatile uint32_t MO_199_MOAMR;
  volatile uint32_t MO_199_MODATAL;
  volatile uint32_t MO_199_MODATAH;
  volatile uint32_t MO_199_MOAR;
  union {
    volatile uint32_t MO_199_MOCTR;
    volatile uint32_t MO_199_MOSTAT;
  };
  volatile uint32_t MO_200_MOFCR;
  volatile uint32_t MO_200_MOFGPR;
  volatile uint32_t MO_200_MOIPR;
  volatile uint32_t MO_200_MOAMR;
  volatile uint32_t MO_200_MODATAL;
  volatile uint32_t MO_200_MODATAH;
  volatile uint32_t MO_200_MOAR;
  union {
    volatile uint32_t MO_200_MOCTR;
    volatile uint32_t MO_200_MOSTAT;
  };
  volatile uint32_t MO_201_MOFCR;
  volatile uint32_t MO_201_MOFGPR;
  volatile uint32_t MO_201_MOIPR;
  volatile uint32_t MO_201_MOAMR;
  volatile uint32_t MO_201_MODATAL;
  volatile uint32_t MO_201_MODATAH;
  volatile uint32_t MO_201_MOAR;
  union {
    volatile uint32_t MO_201_MOCTR;
    volatile uint32_t MO_201_MOSTAT;
  };
  volatile uint32_t MO_202_MOFCR;
  volatile uint32_t MO_202_MOFGPR;
  volatile uint32_t MO_202_MOIPR;
  volatile uint32_t MO_202_MOAMR;
  volatile uint32_t MO_202_MODATAL;
  volatile uint32_t MO_202_MODATAH;
  volatile uint32_t MO_202_MOAR;
  union {
    volatile uint32_t MO_202_MOCTR;
    volatile uint32_t MO_202_MOSTAT;
  };
  volatile uint32_t MO_203_MOFCR;
  volatile uint32_t MO_203_MOFGPR;
  volatile uint32_t MO_203_MOIPR;
  volatile uint32_t MO_203_MOAMR;
  volatile uint32_t MO_203_MODATAL;
  volatile uint32_t MO_203_MODATAH;
  volatile uint32_t MO_203_MOAR;
  union {
    volatile uint32_t MO_203_MOCTR;
    volatile uint32_t MO_203_MOSTAT;
  };
  volatile uint32_t MO_204_MOFCR;
  volatile uint32_t MO_204_MOFGPR;
  volatile uint32_t MO_204_MOIPR;
  volatile uint32_t MO_204_MOAMR;
  volatile uint32_t MO_204_MODATAL;
  volatile uint32_t MO_204_MODATAH;
  volatile uint32_t MO_204_MOAR;
  union {
    volatile uint32_t MO_204_MOCTR;
    volatile uint32_t MO_204_MOSTAT;
  };
  volatile uint32_t MO_205_MOFCR;
  volatile uint32_t MO_205_MOFGPR;
  volatile uint32_t MO_205_MOIPR;
  volatile uint32_t MO_205_MOAMR;
  volatile uint32_t MO_205_MODATAL;
  volatile uint32_t MO_205_MODATAH;
  volatile uint32_t MO_205_MOAR;
  union {
    volatile uint32_t MO_205_MOCTR;
    volatile uint32_t MO_205_MOSTAT;
  };
  volatile uint32_t MO_206_MOFCR;
  volatile uint32_t MO_206_MOFGPR;
  volatile uint32_t MO_206_MOIPR;
  volatile uint32_t MO_206_MOAMR;
  volatile uint32_t MO_206_MODATAL;
  volatile uint32_t MO_206_MODATAH;
  volatile uint32_t MO_206_MOAR;
  union {
    volatile uint32_t MO_206_MOCTR;
    volatile uint32_t MO_206_MOSTAT;
  };
  volatile uint32_t MO_207_MOFCR;
  volatile uint32_t MO_207_MOFGPR;
  volatile uint32_t MO_207_MOIPR;
  volatile uint32_t MO_207_MOAMR;
  volatile uint32_t MO_207_MODATAL;
  volatile uint32_t MO_207_MODATAH;
  volatile uint32_t MO_207_MOAR;
  union {
    volatile uint32_t MO_207_MOCTR;
    volatile uint32_t MO_207_MOSTAT;
  };
  volatile uint32_t MO_208_MOFCR;
  volatile uint32_t MO_208_MOFGPR;
  volatile uint32_t MO_208_MOIPR;
  volatile uint32_t MO_208_MOAMR;
  volatile uint32_t MO_208_MODATAL;
  volatile uint32_t MO_208_MODATAH;
  volatile uint32_t MO_208_MOAR;
  union {
    volatile uint32_t MO_208_MOCTR;
    volatile uint32_t MO_208_MOSTAT;
  };
  volatile uint32_t MO_209_MOFCR;
  volatile uint32_t MO_209_MOFGPR;
  volatile uint32_t MO_209_MOIPR;
  volatile uint32_t MO_209_MOAMR;
  volatile uint32_t MO_209_MODATAL;
  volatile uint32_t MO_209_MODATAH;
  volatile uint32_t MO_209_MOAR;
  union {
    volatile uint32_t MO_209_MOCTR;
    volatile uint32_t MO_209_MOSTAT;
  };
  volatile uint32_t MO_210_MOFCR;
  volatile uint32_t MO_210_MOFGPR;
  volatile uint32_t MO_210_MOIPR;
  volatile uint32_t MO_210_MOAMR;
  volatile uint32_t MO_210_MODATAL;
  volatile uint32_t MO_210_MODATAH;
  volatile uint32_t MO_210_MOAR;
  union {
    volatile uint32_t MO_210_MOCTR;
    volatile uint32_t MO_210_MOSTAT;
  };
  volatile uint32_t MO_211_MOFCR;
  volatile uint32_t MO_211_MOFGPR;
  volatile uint32_t MO_211_MOIPR;
  volatile uint32_t MO_211_MOAMR;
  volatile uint32_t MO_211_MODATAL;
  volatile uint32_t MO_211_MODATAH;
  volatile uint32_t MO_211_MOAR;
  union {
    volatile uint32_t MO_211_MOCTR;
    volatile uint32_t MO_211_MOSTAT;
  };
  volatile uint32_t MO_212_MOFCR;
  volatile uint32_t MO_212_MOFGPR;
  volatile uint32_t MO_212_MOIPR;
  volatile uint32_t MO_212_MOAMR;
  volatile uint32_t MO_212_MODATAL;
  volatile uint32_t MO_212_MODATAH;
  volatile uint32_t MO_212_MOAR;
  union {
    volatile uint32_t MO_212_MOCTR;
    volatile uint32_t MO_212_MOSTAT;
  };
  volatile uint32_t MO_213_MOFCR;
  volatile uint32_t MO_213_MOFGPR;
  volatile uint32_t MO_213_MOIPR;
  volatile uint32_t MO_213_MOAMR;
  volatile uint32_t MO_213_MODATAL;
  volatile uint32_t MO_213_MODATAH;
  volatile uint32_t MO_213_MOAR;
  union {
    volatile uint32_t MO_213_MOCTR;
    volatile uint32_t MO_213_MOSTAT;
  };
  volatile uint32_t MO_214_MOFCR;
  volatile uint32_t MO_214_MOFGPR;
  volatile uint32_t MO_214_MOIPR;
  volatile uint32_t MO_214_MOAMR;
  volatile uint32_t MO_214_MODATAL;
  volatile uint32_t MO_214_MODATAH;
  volatile uint32_t MO_214_MOAR;
  union {
    volatile uint32_t MO_214_MOCTR;
    volatile uint32_t MO_214_MOSTAT;
  };
  volatile uint32_t MO_215_MOFCR;
  volatile uint32_t MO_215_MOFGPR;
  volatile uint32_t MO_215_MOIPR;
  volatile uint32_t MO_215_MOAMR;
  volatile uint32_t MO_215_MODATAL;
  volatile uint32_t MO_215_MODATAH;
  volatile uint32_t MO_215_MOAR;
  union {
    volatile uint32_t MO_215_MOCTR;
    volatile uint32_t MO_215_MOSTAT;
  };
  volatile uint32_t MO_216_MOFCR;
  volatile uint32_t MO_216_MOFGPR;
  volatile uint32_t MO_216_MOIPR;
  volatile uint32_t MO_216_MOAMR;
  volatile uint32_t MO_216_MODATAL;
  volatile uint32_t MO_216_MODATAH;
  volatile uint32_t MO_216_MOAR;
  union {
    volatile uint32_t MO_216_MOCTR;
    volatile uint32_t MO_216_MOSTAT;
  };
  volatile uint32_t MO_217_MOFCR;
  volatile uint32_t MO_217_MOFGPR;
  volatile uint32_t MO_217_MOIPR;
  volatile uint32_t MO_217_MOAMR;
  volatile uint32_t MO_217_MODATAL;
  volatile uint32_t MO_217_MODATAH;
  volatile uint32_t MO_217_MOAR;
  union {
    volatile uint32_t MO_217_MOCTR;
    volatile uint32_t MO_217_MOSTAT;
  };
  volatile uint32_t MO_218_MOFCR;
  volatile uint32_t MO_218_MOFGPR;
  volatile uint32_t MO_218_MOIPR;
  volatile uint32_t MO_218_MOAMR;
  volatile uint32_t MO_218_MODATAL;
  volatile uint32_t MO_218_MODATAH;
  volatile uint32_t MO_218_MOAR;
  union {
    volatile uint32_t MO_218_MOCTR;
    volatile uint32_t MO_218_MOSTAT;
  };
  volatile uint32_t MO_219_MOFCR;
  volatile uint32_t MO_219_MOFGPR;
  volatile uint32_t MO_219_MOIPR;
  volatile uint32_t MO_219_MOAMR;
  volatile uint32_t MO_219_MODATAL;
  volatile uint32_t MO_219_MODATAH;
  volatile uint32_t MO_219_MOAR;
  union {
    volatile uint32_t MO_219_MOCTR;
    volatile uint32_t MO_219_MOSTAT;
  };
  volatile uint32_t MO_220_MOFCR;
  volatile uint32_t MO_220_MOFGPR;
  volatile uint32_t MO_220_MOIPR;
  volatile uint32_t MO_220_MOAMR;
  volatile uint32_t MO_220_MODATAL;
  volatile uint32_t MO_220_MODATAH;
  volatile uint32_t MO_220_MOAR;
  union {
    volatile uint32_t MO_220_MOCTR;
    volatile uint32_t MO_220_MOSTAT;
  };
  volatile uint32_t MO_221_MOFCR;
  volatile uint32_t MO_221_MOFGPR;
  volatile uint32_t MO_221_MOIPR;
  volatile uint32_t MO_221_MOAMR;
  volatile uint32_t MO_221_MODATAL;
  volatile uint32_t MO_221_MODATAH;
  volatile uint32_t MO_221_MOAR;
  union {
    volatile uint32_t MO_221_MOCTR;
    volatile uint32_t MO_221_MOSTAT;
  };
  volatile uint32_t MO_222_MOFCR;
  volatile uint32_t MO_222_MOFGPR;
  volatile uint32_t MO_222_MOIPR;
  volatile uint32_t MO_222_MOAMR;
  volatile uint32_t MO_222_MODATAL;
  volatile uint32_t MO_222_MODATAH;
  volatile uint32_t MO_222_MOAR;
  union {
    volatile uint32_t MO_222_MOCTR;
    volatile uint32_t MO_222_MOSTAT;
  };
  volatile uint32_t MO_223_MOFCR;
  volatile uint32_t MO_223_MOFGPR;
  volatile uint32_t MO_223_MOIPR;
  volatile uint32_t MO_223_MOAMR;
  volatile uint32_t MO_223_MODATAL;
  volatile uint32_t MO_223_MODATAH;
  volatile uint32_t MO_223_MOAR;
  union {
    volatile uint32_t MO_223_MOCTR;
    volatile uint32_t MO_223_MOSTAT;
  };
  volatile uint32_t MO_224_MOFCR;
  volatile uint32_t MO_224_MOFGPR;
  volatile uint32_t MO_224_MOIPR;
  volatile uint32_t MO_224_MOAMR;
  volatile uint32_t MO_224_MODATAL;
  volatile uint32_t MO_224_MODATAH;
  volatile uint32_t MO_224_MOAR;
  union {
    volatile uint32_t MO_224_MOCTR;
    volatile uint32_t MO_224_MOSTAT;
  };
  volatile uint32_t MO_225_MOFCR;
  volatile uint32_t MO_225_MOFGPR;
  volatile uint32_t MO_225_MOIPR;
  volatile uint32_t MO_225_MOAMR;
  volatile uint32_t MO_225_MODATAL;
  volatile uint32_t MO_225_MODATAH;
  volatile uint32_t MO_225_MOAR;
  union {
    volatile uint32_t MO_225_MOCTR;
    volatile uint32_t MO_225_MOSTAT;
  };
  volatile uint32_t MO_226_MOFCR;
  volatile uint32_t MO_226_MOFGPR;
  volatile uint32_t MO_226_MOIPR;
  volatile uint32_t MO_226_MOAMR;
  volatile uint32_t MO_226_MODATAL;
  volatile uint32_t MO_226_MODATAH;
  volatile uint32_t MO_226_MOAR;
  union {
    volatile uint32_t MO_226_MOCTR;
    volatile uint32_t MO_226_MOSTAT;
  };
  volatile uint32_t MO_227_MOFCR;
  volatile uint32_t MO_227_MOFGPR;
  volatile uint32_t MO_227_MOIPR;
  volatile uint32_t MO_227_MOAMR;
  volatile uint32_t MO_227_MODATAL;
  volatile uint32_t MO_227_MODATAH;
  volatile uint32_t MO_227_MOAR;
  union {
    volatile uint32_t MO_227_MOCTR;
    volatile uint32_t MO_227_MOSTAT;
  };
  volatile uint32_t MO_228_MOFCR;
  volatile uint32_t MO_228_MOFGPR;
  volatile uint32_t MO_228_MOIPR;
  volatile uint32_t MO_228_MOAMR;
  volatile uint32_t MO_228_MODATAL;
  volatile uint32_t MO_228_MODATAH;
  volatile uint32_t MO_228_MOAR;
  union {
    volatile uint32_t MO_228_MOCTR;
    volatile uint32_t MO_228_MOSTAT;
  };
  volatile uint32_t MO_229_MOFCR;
  volatile uint32_t MO_229_MOFGPR;
  volatile uint32_t MO_229_MOIPR;
  volatile uint32_t MO_229_MOAMR;
  volatile uint32_t MO_229_MODATAL;
  volatile uint32_t MO_229_MODATAH;
  volatile uint32_t MO_229_MOAR;
  union {
    volatile uint32_t MO_229_MOCTR;
    volatile uint32_t MO_229_MOSTAT;
  };
  volatile uint32_t MO_230_MOFCR;
  volatile uint32_t MO_230_MOFGPR;
  volatile uint32_t MO_230_MOIPR;
  volatile uint32_t MO_230_MOAMR;
  volatile uint32_t MO_230_MODATAL;
  volatile uint32_t MO_230_MODATAH;
  volatile uint32_t MO_230_MOAR;
  union {
    volatile uint32_t MO_230_MOCTR;
    volatile uint32_t MO_230_MOSTAT;
  };
  volatile uint32_t MO_231_MOFCR;
  volatile uint32_t MO_231_MOFGPR;
  volatile uint32_t MO_231_MOIPR;
  volatile uint32_t MO_231_MOAMR;
  volatile uint32_t MO_231_MODATAL;
  volatile uint32_t MO_231_MODATAH;
  volatile uint32_t MO_231_MOAR;
  union {
    volatile uint32_t MO_231_MOCTR;
    volatile uint32_t MO_231_MOSTAT;
  };
  volatile uint32_t MO_232_MOFCR;
  volatile uint32_t MO_232_MOFGPR;
  volatile uint32_t MO_232_MOIPR;
  volatile uint32_t MO_232_MOAMR;
  volatile uint32_t MO_232_MODATAL;
  volatile uint32_t MO_232_MODATAH;
  volatile uint32_t MO_232_MOAR;
  union {
    volatile uint32_t MO_232_MOCTR;
    volatile uint32_t MO_232_MOSTAT;
  };
  volatile uint32_t MO_233_MOFCR;
  volatile uint32_t MO_233_MOFGPR;
  volatile uint32_t MO_233_MOIPR;
  volatile uint32_t MO_233_MOAMR;
  volatile uint32_t MO_233_MODATAL;
  volatile uint32_t MO_233_MODATAH;
  volatile uint32_t MO_233_MOAR;
  union {
    volatile uint32_t MO_233_MOCTR;
    volatile uint32_t MO_233_MOSTAT;
  };
  volatile uint32_t MO_234_MOFCR;
  volatile uint32_t MO_234_MOFGPR;
  volatile uint32_t MO_234_MOIPR;
  volatile uint32_t MO_234_MOAMR;
  volatile uint32_t MO_234_MODATAL;
  volatile uint32_t MO_234_MODATAH;
  volatile uint32_t MO_234_MOAR;
  union {
    volatile uint32_t MO_234_MOCTR;
    volatile uint32_t MO_234_MOSTAT;
  };
  volatile uint32_t MO_235_MOFCR;
  volatile uint32_t MO_235_MOFGPR;
  volatile uint32_t MO_235_MOIPR;
  volatile uint32_t MO_235_MOAMR;
  volatile uint32_t MO_235_MODATAL;
  volatile uint32_t MO_235_MODATAH;
  volatile uint32_t MO_235_MOAR;
  union {
    volatile uint32_t MO_235_MOCTR;
    volatile uint32_t MO_235_MOSTAT;
  };
  volatile uint32_t MO_236_MOFCR;
  volatile uint32_t MO_236_MOFGPR;
  volatile uint32_t MO_236_MOIPR;
  volatile uint32_t MO_236_MOAMR;
  volatile uint32_t MO_236_MODATAL;
  volatile uint32_t MO_236_MODATAH;
  volatile uint32_t MO_236_MOAR;
  union {
    volatile uint32_t MO_236_MOCTR;
    volatile uint32_t MO_236_MOSTAT;
  };
  volatile uint32_t MO_237_MOFCR;
  volatile uint32_t MO_237_MOFGPR;
  volatile uint32_t MO_237_MOIPR;
  volatile uint32_t MO_237_MOAMR;
  volatile uint32_t MO_237_MODATAL;
  volatile uint32_t MO_237_MODATAH;
  volatile uint32_t MO_237_MOAR;
  union {
    volatile uint32_t MO_237_MOCTR;
    volatile uint32_t MO_237_MOSTAT;
  };
  volatile uint32_t MO_238_MOFCR;
  volatile uint32_t MO_238_MOFGPR;
  volatile uint32_t MO_238_MOIPR;
  volatile uint32_t MO_238_MOAMR;
  volatile uint32_t MO_238_MODATAL;
  volatile uint32_t MO_238_MODATAH;
  volatile uint32_t MO_238_MOAR;
  union {
    volatile uint32_t MO_238_MOCTR;
    volatile uint32_t MO_238_MOSTAT;
  };
  volatile uint32_t MO_239_MOFCR;
  volatile uint32_t MO_239_MOFGPR;
  volatile uint32_t MO_239_MOIPR;
  volatile uint32_t MO_239_MOAMR;
  volatile uint32_t MO_239_MODATAL;
  volatile uint32_t MO_239_MODATAH;
  volatile uint32_t MO_239_MOAR;
  union {
    volatile uint32_t MO_239_MOCTR;
    volatile uint32_t MO_239_MOSTAT;
  };
  volatile uint32_t MO_240_MOFCR;
  volatile uint32_t MO_240_MOFGPR;
  volatile uint32_t MO_240_MOIPR;
  volatile uint32_t MO_240_MOAMR;
  volatile uint32_t MO_240_MODATAL;
  volatile uint32_t MO_240_MODATAH;
  volatile uint32_t MO_240_MOAR;
  union {
    volatile uint32_t MO_240_MOCTR;
    volatile uint32_t MO_240_MOSTAT;
  };
  volatile uint32_t MO_241_MOFCR;
  volatile uint32_t MO_241_MOFGPR;
  volatile uint32_t MO_241_MOIPR;
  volatile uint32_t MO_241_MOAMR;
  volatile uint32_t MO_241_MODATAL;
  volatile uint32_t MO_241_MODATAH;
  volatile uint32_t MO_241_MOAR;
  union {
    volatile uint32_t MO_241_MOCTR;
    volatile uint32_t MO_241_MOSTAT;
  };
  volatile uint32_t MO_242_MOFCR;
  volatile uint32_t MO_242_MOFGPR;
  volatile uint32_t MO_242_MOIPR;
  volatile uint32_t MO_242_MOAMR;
  volatile uint32_t MO_242_MODATAL;
  volatile uint32_t MO_242_MODATAH;
  volatile uint32_t MO_242_MOAR;
  union {
    volatile uint32_t MO_242_MOCTR;
    volatile uint32_t MO_242_MOSTAT;
  };
  volatile uint32_t MO_243_MOFCR;
  volatile uint32_t MO_243_MOFGPR;
  volatile uint32_t MO_243_MOIPR;
  volatile uint32_t MO_243_MOAMR;
  volatile uint32_t MO_243_MODATAL;
  volatile uint32_t MO_243_MODATAH;
  volatile uint32_t MO_243_MOAR;
  union {
    volatile uint32_t MO_243_MOCTR;
    volatile uint32_t MO_243_MOSTAT;
  };
  volatile uint32_t MO_244_MOFCR;
  volatile uint32_t MO_244_MOFGPR;
  volatile uint32_t MO_244_MOIPR;
  volatile uint32_t MO_244_MOAMR;
  volatile uint32_t MO_244_MODATAL;
  volatile uint32_t MO_244_MODATAH;
  volatile uint32_t MO_244_MOAR;
  union {
    volatile uint32_t MO_244_MOCTR;
    volatile uint32_t MO_244_MOSTAT;
  };
  volatile uint32_t MO_245_MOFCR;
  volatile uint32_t MO_245_MOFGPR;
  volatile uint32_t MO_245_MOIPR;
  volatile uint32_t MO_245_MOAMR;
  volatile uint32_t MO_245_MODATAL;
  volatile uint32_t MO_245_MODATAH;
  volatile uint32_t MO_245_MOAR;
  union {
    volatile uint32_t MO_245_MOCTR;
    volatile uint32_t MO_245_MOSTAT;
  };
  volatile uint32_t MO_246_MOFCR;
  volatile uint32_t MO_246_MOFGPR;
  volatile uint32_t MO_246_MOIPR;
  volatile uint32_t MO_246_MOAMR;
  volatile uint32_t MO_246_MODATAL;
  volatile uint32_t MO_246_MODATAH;
  volatile uint32_t MO_246_MOAR;
  union {
    volatile uint32_t MO_246_MOCTR;
    volatile uint32_t MO_246_MOSTAT;
  };
  volatile uint32_t MO_247_MOFCR;
  volatile uint32_t MO_247_MOFGPR;
  volatile uint32_t MO_247_MOIPR;
  volatile uint32_t MO_247_MOAMR;
  volatile uint32_t MO_247_MODATAL;
  volatile uint32_t MO_247_MODATAH;
  volatile uint32_t MO_247_MOAR;
  union {
    volatile uint32_t MO_247_MOCTR;
    volatile uint32_t MO_247_MOSTAT;
  };
  volatile uint32_t MO_248_MOFCR;
  volatile uint32_t MO_248_MOFGPR;
  volatile uint32_t MO_248_MOIPR;
  volatile uint32_t MO_248_MOAMR;
  volatile uint32_t MO_248_MODATAL;
  volatile uint32_t MO_248_MODATAH;
  volatile uint32_t MO_248_MOAR;
  union {
    volatile uint32_t MO_248_MOCTR;
    volatile uint32_t MO_248_MOSTAT;
  };
  volatile uint32_t MO_249_MOFCR;
  volatile uint32_t MO_249_MOFGPR;
  volatile uint32_t MO_249_MOIPR;
  volatile uint32_t MO_249_MOAMR;
  volatile uint32_t MO_249_MODATAL;
  volatile uint32_t MO_249_MODATAH;
  volatile uint32_t MO_249_MOAR;
  union {
    volatile uint32_t MO_249_MOCTR;
    volatile uint32_t MO_249_MOSTAT;
  };
  volatile uint32_t MO_250_MOFCR;
  volatile uint32_t MO_250_MOFGPR;
  volatile uint32_t MO_250_MOIPR;
  volatile uint32_t MO_250_MOAMR;
  volatile uint32_t MO_250_MODATAL;
  volatile uint32_t MO_250_MODATAH;
  volatile uint32_t MO_250_MOAR;
  union {
    volatile uint32_t MO_250_MOCTR;
    volatile uint32_t MO_250_MOSTAT;
  };
  volatile uint32_t MO_251_MOFCR;
  volatile uint32_t MO_251_MOFGPR;
  volatile uint32_t MO_251_MOIPR;
  volatile uint32_t MO_251_MOAMR;
  volatile uint32_t MO_251_MODATAL;
  volatile uint32_t MO_251_MODATAH;
  volatile uint32_t MO_251_MOAR;
  union {
    volatile uint32_t MO_251_MOCTR;
    volatile uint32_t MO_251_MOSTAT;
  };
  volatile uint32_t MO_252_MOFCR;
  volatile uint32_t MO_252_MOFGPR;
  volatile uint32_t MO_252_MOIPR;
  volatile uint32_t MO_252_MOAMR;
  volatile uint32_t MO_252_MODATAL;
  volatile uint32_t MO_252_MODATAH;
  volatile uint32_t MO_252_MOAR;
  union {
    volatile uint32_t MO_252_MOCTR;
    volatile uint32_t MO_252_MOSTAT;
  };
  volatile uint32_t MO_253_MOFCR;
  volatile uint32_t MO_253_MOFGPR;
  volatile uint32_t MO_253_MOIPR;
  volatile uint32_t MO_253_MOAMR;
  volatile uint32_t MO_253_MODATAL;
  volatile uint32_t MO_253_MODATAH;
  volatile uint32_t MO_253_MOAR;
  union {
    volatile uint32_t MO_253_MOCTR;
    volatile uint32_t MO_253_MOSTAT;
  };
  volatile uint32_t MO_254_MOFCR;
  volatile uint32_t MO_254_MOFGPR;
  volatile uint32_t MO_254_MOIPR;
  volatile uint32_t MO_254_MOAMR;
  volatile uint32_t MO_254_MODATAL;
  volatile uint32_t MO_254_MODATAH;
  volatile uint32_t MO_254_MOAR;
  union {
    volatile uint32_t MO_254_MOCTR;
    volatile uint32_t MO_254_MOSTAT;
  };
  volatile uint32_t MO_255_MOFCR;
  volatile uint32_t MO_255_MOFGPR;
  volatile uint32_t MO_255_MOIPR;
  volatile uint32_t MO_255_MOAMR;
  volatile uint32_t MO_255_MODATAL;
  volatile uint32_t MO_255_MODATAH;
  volatile uint32_t MO_255_MOAR;
  union {
    volatile uint32_t MO_255_MOCTR;
    volatile uint32_t MO_255_MOSTAT;
  };
} zl_can_mo_t;

#define ZL_CAN_MO ((zl_can_mo_t *)0x48015000u)
typedef struct {
  volatile uint32_t CLC;
  volatile uint32_t RESERVED_4;
  volatile uint32_t ID;
  volatile uint32_t RESERVED_C[7];
  volatile uint32_t OCS;
  volatile uint32_t RESERVED_2C[21];
  volatile uint32_t GLOBCFG;
  volatile uint32_t RESERVED_84[7];
  volatile uint32_t GLOBICLASS_0_;
  volatile uint32_t GLOBICLASS_1_;
  volatile uint32_t RESERVED_A8[4];
  volatile uint32_t GLOBBOUND;
  volatile uint32_t RESERVED_BC[9];
  volatile uint32_t GLOBEFLAG;
  volatile uint32_t RESERVED_E4[23];
  volatile uint32_t GLOBEVNP;
  volatile uint32_t RESERVED_144[7];
  volatile uint32_t GLOBTF;
  volatile uint32_t RESERVED_164[7];
  volatile uint32_t BRSSEL_0_;
  volatile uint32_t BRSSEL_1_;
  volatile uint32_t BRSSEL_2_;
  volatile uint32_t BRSSEL_3_;
  volatile uint32_t RESERVED_190[12];
  volatile uint32_t BRSPND_0_;
  volatile uint32_t BRSPND_1_;
  volatile uint32_t BRSPND_2_;
  volatile uint32_t BRSPND_3_;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t BRSCTRL;
  volatile uint32_t BRSMR;
  volatile uint32_t RESERVED_208[30];
  volatile uint32_t GLOBRCR;
  volatile uint32_t RESERVED_284[31];
  volatile uint32_t GLOBRES;
  volatile uint32_t RESERVED_304[31];
  volatile uint32_t GLOBRESD;
  volatile uint32_t RESERVED_384[27];
  volatile uint32_t EMUXSEL;
} zl_vadc_t;

#define ZL_VADC ((zl_vadc_t *)0x40004000u)
typedef struct {
  volatile uint32_t RESERVED_0[32];
  volatile uint32_t ARBCFG;
  volatile uint32_t ARBPR;
  volatile uint32_t CHASS;
  volatile uint32_t RESERVED_8C[5];
  volatile uint32_t ICLASS_0_;
  volatile uint32_t ICLASS_1_;
  volatile uint32_t RESERVED_A8[2];
  volatile uint32_t ALIAS;
  volatile uint32_t RESERVED_B4;
  volatile uint32_t BOUND;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t SYNCTR;
  volatile uint32_t RESERVED_C4;
  volatile uint32_t BFL;
  volatile uint32_t BFLS;
  volatile uint32_t BFLC;
  volatile uint32_t BFLNP;
  volatile uint32_t RESERVED_D8[10];
  volatile uint32_t QCTRL0;
  volatile uint32_t QMR0;
  volatile uint32_t QSR0;
  volatile uint32_t Q0R0;
  union {
    volatile uint32_t QINR0;
    volatile uint32_t QBUR0;
  };
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t ASCTRL;
  volatile uint32_t ASMR;
  volatile uint32_t ASSEL;
  volatile uint32_t ASPND;
  volatile uint32_t RESERVED_130[20];
  volatile uint32_t CEFLAG;
  volatile uint32_t REFLAG;
  volatile uint32_t SEFLAG;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t CEFCLR;
  volatile uint32_t REFCLR;
  volatile uint32_t SEFCLR;
  volatile uint32_t RESERVED_19C;
  volatile uint32_t CEVNP0;
  volatile uint32_t RESERVED_1A4[3];
  volatile uint32_t REVNP0;
  volatile uint32_t REVNP1;
  volatile uint32_t RESERVED_1B8[2];
  volatile uint32_t SEVNP;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t SRACT;
  volatile uint32_t RESERVED_1CC[9];
  volatile uint32_t EMUXCTR;
  volatile uint32_t RESERVED_1F4;
  volatile uint32_t VFR;
  volatile uint32_t RESERVED_1FC;
  volatile uint32_t CHCTR_0_;
  volatile uint32_t CHCTR_1_;
  volatile uint32_t CHCTR_2_;
  volatile uint32_t CHCTR_3_;
  volatile uint32_t CHCTR_4_;
  volatile uint32_t CHCTR_5_;
  volatile uint32_t CHCTR_6_;
  volatile uint32_t CHCTR_7_;
  volatile uint32_t RESERVED_220[24];
  volatile uint32_t RCR_0_;
  volatile uint32_t RCR_1_;
  volatile uint32_t RCR_2_;
  volatile uint32_t RCR_3_;
  volatile uint32_t RCR_4_;
  volatile uint32_t RCR_5_;
  volatile uint32_t RCR_6_;
  volatile uint32_t RCR_7_;
  volatile uint32_t RCR_8_;
  volatile uint32_t RCR_9_;
  volatile uint32_t RCR_10_;
  volatile uint32_t RCR_11_;
  volatile uint32_t RCR_12_;
  volatile uint32_t RCR_13_;
  volatile uint32_t RCR_14_;
  volatile uint32_t RCR_15_;
  volatile uint32_t RESERVED_2C0[16];
  volatile uint32_t RES_0_;
  volatile uint32_t RES_1_;
  volatile uint32_t RES_2_;
  volatile uint32_t RES_3_;
  volatile uint32_t RES_4_;
  volatile uint32_t RES_5_;
  volatile uint32_t RES_6_;
  volatile uint32_t RES_7_;
  volatile uint32_t RES_8_;
  volatile uint32_t RES_9_;
  volatile uint32_t RES_10_;
  volatile uint32_t RES_11_;
  volatile uint32_t RES_12_;
  volatile uint32_t RES_13_;
  volatile uint32_t RES_14_;
  volatile uint32_t RES_15_;
  volatile uint32_t RESERVED_340[16];
  volatile uint32_t RESD_0_;
  volatile uint32_t RESD_1_;
  volatile uint32_t RESD_2_;
  volatile uint32_t RESD_3_;
  volatile uint32_t RESD_4_;
  volatile uint32_t RESD_5_;
  volatile uint32_t RESD_6_;
  volatile uint32_t RESD_7_;
  volatile uint32_t RESD_8_;
  volatile uint32_t RESD_9_;
  volatile uint32_t RESD_10_;
  volatile uint32_t RESD_11_;
  volatile uint32_t RESD_12_;
  volatile uint32_t RESD_13_;
  volatile uint32_t RESD_14_;
  volatile uint32_t RESD_15_;
} zl_vadc_g0_t;

#define ZL_VADC_G0 ((zl_vadc_g0_t *)0x40004400u)
#define ZL_VADC_G1 ((zl_vadc_g0_t *)0x40004800u)
#define ZL_VADC_G2 ((zl_vadc_g0_t *)0x40004C00u)
#define ZL_VADC_G3 ((zl_vadc_g0_t *)0x40005000u)
typedef struct {
  volatile uint32_t CLC;
  volatile uint32_t RESERVED_4;
  volatile uint32_t ID;
  volatile uint32_t RESERVED_C[7];
  volatile uint32_t OCS;
  volatile uint32_t RESERVED_2C[21];
  volatile uint32_t GLOBCFG;
  volatile uint32_t RESERVED_84;
  volatile uint32_t GLOBRC;
  volatile uint32_t RESERVED_8C[5];
  volatile uint32_t CGCFG;
  volatile uint32_t RESERVED_A4[15];
  volatile uint32_t EVFLAG;
  volatile uint32_t EVFLAGCLR;
} zl_dsd_t;

#define ZL_DSD ((zl_dsd_t *)0x40008000u)
typedef struct {
  volatile uint32_t MODCFG;
  volatile uint32_t RESERVED_4;
  volatile uint32_t DICFG;
  volatile uint32_t RESERVED_C[2];
  volatile uint32_t FCFGC;
  volatile uint32_t FCFGA;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t IWCTR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t BOUNDSEL;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t RESM;
  volatile uint32_t RESERVED_34;
  volatile uint32_t OFFM;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t RESA;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t TSTMP;
  volatile uint32_t RESERVED_54[19];
  volatile uint32_t CGSYNC;
  volatile uint32_t RESERVED_A4;
  volatile uint32_t RECTCFG;
} zl_dsd_ch0_t;

#define ZL_DSD_CH0 ((zl_dsd_ch0_t *)0x40008100u)
#define ZL_DSD_CH1 ((zl_dsd_ch0_t *)0x40008200u)
#define ZL_DSD_CH2 ((zl_dsd_ch0_t *)0x40008300u)
#define ZL_DSD_CH3 ((zl_dsd_ch0_t *)0x40008400u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t DAC0CFG0;
  volatile uint32_t DAC0CFG1;
  volatile uint32_t DAC1CFG0;
  volatile uint32_t DAC1CFG1;
  volatile uint32_t DAC0DATA;
  volatile uint32_t DAC1DATA;
  volatile uint32_t DAC01DATA;
  volatile uint32_t DAC0PATL;
  volatile uint32_t DAC0PATH;
  volatile uint32_t DAC1PATL;
  volatile uint32_t DAC1PATH;
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x48018000u)
typedef struct {
  volatile uint32_t GCTRL;
  volatile uint32_t GSTAT;
  volatile uint32_t GIDLS;
  volatile uint32_t GIDLC;
  volatile uint32_t GCSS;
  volatile uint32_t GCSC;
  volatile uint32_t GCST;
  volatile uint32_t RESERVED_1C[25];
  volatile uint32_t MIDR;
} zl_ccu40_t;

#define ZL_CCU40 ((zl_ccu40_t *)0x4000C000u)
#define ZL_CCU41 ((zl_ccu40_t *)0x40010000u)
#define ZL_CCU42 ((zl_ccu40_t *)0x40014000u)
#define ZL_CCU43 ((zl_ccu40_t *)0x48004000u)
typedef struct {
  volatile uint32_t INS;
  volatile uint32_t CMC;
  volatile uint32_t TCST;
  volatile uint32_t TCSET;
  volatile uint32_t TCCLR;
  volatile uint32_t TC;
  volatile uint32_t PSL;
  volatile uint32_t DIT;
  volatile uint32_t DITS;
  volatile uint32_t PSC;
  volatile uint32_t FPC;
  volatile uint32_t FPCS;
  volatile uint32_t PR;
  volatile uint32_t PRS;
  volatile uint32_t CR;
  volatile uint32_t CRS;
  volatile uint32_t RESERVED_40[12];
  volatile uint32_t TIMER;
  volatile uint32_t C0V;
  volatile uint32_t C1V;
  volatile uint32_t C2V;
  volatile uint32_t C3V;
  volatile uint32_t RESERVED_84[7];
  volatile uint32_t INTS;
  volatile uint32_t INTE;
  volatile uint32_t SRS;
  volatile uint32_t SWS;
  volatile uint32_t SWR;
  volatile uint32_t RESERVED_B4;
  volatile uint32_t ECRD0;
  volatile uint32_t ECRD1;
} zl_ccu40_cc40_t;

#define ZL_CCU40_CC40 ((zl_ccu40_cc40_t *)0x4000C100u)
#define ZL_CCU40_CC41 ((zl_ccu40_cc40_t *)0x4000C200u)
#define ZL_CCU40_CC42 ((zl_ccu40_cc40_t *)0x4000C300u)
#define ZL_CCU40_CC43 ((zl_ccu40_cc40_t *)0x4000C400u)
#define ZL_CCU41_CC40 ((zl_ccu40_cc40_t *)0x40010100u)
#define ZL_CCU41_CC41 ((zl_ccu40_cc40_t *)0x40010200u)
#define ZL_CCU41_CC42 ((zl_ccu40_cc40_t *)0x40010300u)
#define ZL_CCU41_CC43 ((zl_ccu40_cc40_t *)0x40010400u)
#define ZL_CCU42_CC40 ((zl_ccu40_cc40_t *)0x40014100u)
#define ZL_CCU42_CC41 ((zl_ccu40_cc40_t *)0x40014200u)
#define ZL_CCU42_CC42 ((zl_ccu40_cc40_t *)0x40014300u)
#define ZL_CCU42_CC43 ((zl_ccu40_cc40_t *)0x40014400u)
#define ZL_CCU43_CC40 ((zl_ccu40_cc40_t *)0x48004100u)
#define ZL_CCU43_CC41 ((zl_ccu40_cc40_t *)0x48004200u)
#define ZL_CCU43_CC42 ((zl_ccu40_cc40_t *)0x48004300u)
#define ZL_CCU43_CC43 ((zl_ccu40_cc40_t *)0x48004400u)
typedef struct {
  volatile uint32_t GCTRL;
  volatile uint32_t GSTAT;
  volatile uint32_t GIDLS;
  volatile uint32_t GIDLC;
  volatile uint32_t GCSS;
  volatile uint32_t GCSC;
  volatile uint32_t GCST;
  volatile uint32_t GPCHK;
  volatile uint32_t RESERVED_20[24];
  volatile uint32_t MIDR;
} zl_ccu80_t;

#define ZL_CCU80 ((zl_ccu80_t *)0x40020000u)
#define ZL_CCU81 ((zl_ccu80_t *)0x40024000u)
typedef struct {
  volatile uint32_t INS;
  volatile uint32_t CMC;
  volatile uint32_t TCST;
  volatile uint32_t TCSET;
  volatile uint32_t TCCLR;
  volatile uint32_t TC;
  volatile uint32_t PSL;
  volatile uint32_t DIT;
  volatile uint32_t DITS;
  volatile uint32_t PSC;
  volatile uint32_t FPC;
  volatile uint32_t FPCS;
  volatile uint32_t PR;
  volatile uint32_t PRS;
  volatile uint32_t CR1;
  volatile uint32_t CR1S;
  volatile uint32_t CR2;
  volatile uint32_t CR2S;
  volatile uint32_t CHC;
  volatile uint32_t DTC;
  volatile uint32_t DC1R;
  volatile uint32_t DC2R;
  volatile uint32_t RESERVED_58[6];
  volatile uint32_t TIMER;
  volatile uint32_t C0V;
  volatile uint32_t C1V;
  volatile uint32_t C2V;
  volatile uint32_t C3V;
  volatile uint32_t RESERVED_84[7];
  volatile uint32_t INTS;
  volatile uint32_t INTE;
  volatile uint32_t SRS;
  volatile uint32_t SWS;
  volatile uint32_t SWR;
  volatile uint32_t STC;
  volatile uint32_t ECRD0;
  volatile uint32_t ECRD1;
} zl_ccu80_cc80_t;

#define ZL_CCU80_CC80 ((zl_ccu80_cc80_t *)0x40020100u)
#define ZL_CCU80_CC81 ((zl_ccu80_cc80_t *)0x40020200u)
#define ZL_CCU80_CC82 ((zl_ccu80_cc80_t *)0x40020300u)
#define ZL_CCU80_CC83 ((zl_ccu80_cc80_t *)0x40020400u)
#define ZL_CCU81_CC80 ((zl_ccu80_cc80_t *)0x40024100u)
#define ZL_CCU81_CC81 ((zl_ccu80_cc80_t *)0x40024200u)
#define ZL_CCU81_CC82 ((zl_ccu80_cc80_t *)0x40024300u)
#define ZL_CCU81_CC83 ((zl_ccu80_cc80_t *)0x40024400u)
typedef struct {
  volatile uint32_t PCONF;
  volatile uint32_t PSUS;
  volatile uint32_t PRUNS;
  volatile uint32_t PRUNC;
  volatile uint32_t PRUN;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t MIDR;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t HALP;
  volatile uint32_t HALPS;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t MCM;
  volatile uint32_t MCSM;
  volatile uint32_t MCMS;
  volatile uint32_t MCMC;
  volatile uint32_t MCMF;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t QDC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PFLG;
  volatile uint32_t PFLGE;
  volatile uint32_t SPFLG;
  volatile uint32_t RPFLG;
  volatile uint32_t RESERVED_80[32];
  volatile uint32_t PDBG;
} zl_posif0_t;

#define ZL_POSIF0 ((zl_posif0_t *)0x40028000u)
#define ZL_POSIF1 ((zl_posif0_t *)0x4002C000u)
typedef struct {
  volatile uint32_t OUT;
  volatile uint32_t OMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IOCR0;
  volatile uint32_t IOCR4;
  volatile uint32_t IOCR8;
  volatile uint32_t IOCR12;
  volatile uint32_t RESERVED_20;
  volatile uint32_t IN;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t PDR0;
  volatile uint32_t PDR1;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t PDISC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PPS;
  volatile uint32_t HWSEL;
} zl_port0_t;

#define ZL_PORT0 ((zl_port0_t *)0x48028000u)
#define ZL_PORT1 ((zl_port0_t *)0x48028100u)
#define ZL_PORT2 ((zl_port0_t *)0x48028200u)
#define ZL_PORT3 ((zl_port0_t *)0x48028300u)
typedef struct {
  volatile uint32_t OUT;
  volatile uint32_t OMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IOCR0;
  volatile uint32_t IOCR4;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t IN;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t PDR0;
  volatile uint32_t RESERVED_44[7];
  volatile uint32_t PDISC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PPS;
  volatile uint32_t HWSEL;
} zl_port4_t;

#define ZL_PORT4 ((zl_port4_t *)0x48028400u)
typedef struct {
  volatile uint32_t OUT;
  volatile uint32_t OMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IOCR0;
  volatile uint32_t IOCR4;
  volatile uint32_t IOCR8;
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t IN;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t PDR0;
  volatile uint32_t PDR1;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t PDISC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PPS;
  volatile uint32_t HWSEL;
} zl_port5_t;

#define ZL_PORT5 ((zl_port5_t *)0x48028500u)
#define ZL_PORT6 ((zl_port4_t *)0x48028600u)
#define ZL_PORT7 ((zl_port5_t *)0x48028700u)
#define ZL_PORT8 ((zl_port5_t *)0x48028800u)
#define ZL_PORT9 ((zl_port5_t *)0x48028900u)
typedef struct {
  volatile uint32_t OUT;
  volatile uint32_t OMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IOCR0;
  volatile uint32_t IOCR4;
  volatile uint32_t IOCR8;
  volatile uint32_t IOCR12;
  volatile uint32_t RESERVED_20;
  volatile uint32_t IN;
  volatile uint32_t RESERVED_28[14];
  volatile uint32_t PDISC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PPS;
  volatile uint32_t HWSEL;
} zl_port14_t;

#define ZL_PORT14 ((zl_port14_t *)0x48028E00u)
#define ZL_PORT15 ((zl_port14_t *)0x48028F00u)

#endif /* ZL_CHIP_REGISTERS_H */
