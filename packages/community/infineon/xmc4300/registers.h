/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：XMC4300（CPU CM4，优先级位宽 6） */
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
  volatile uint32_t RESERVED_C;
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
  volatile uint32_t RESERVED_1C;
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
  volatile uint32_t RESERVED_188[14];
  volatile uint32_t BRSPND_0_;
  volatile uint32_t BRSPND_1_;
  volatile uint32_t RESERVED_1C8[14];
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
} zl_port3_t;

#define ZL_PORT3 ((zl_port3_t *)0x48028300u)
typedef struct {
  volatile uint32_t OUT;
  volatile uint32_t OMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IOCR0;
  volatile uint32_t RESERVED_14[4];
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
#define ZL_PORT5 ((zl_port3_t *)0x48028500u)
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
typedef struct {
  volatile uint32_t OUT;
  volatile uint32_t OMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IOCR0;
  volatile uint32_t IOCR4;
  volatile uint32_t IOCR8;
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t IN;
  volatile uint32_t RESERVED_28[14];
  volatile uint32_t PDISC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PPS;
  volatile uint32_t HWSEL;
} zl_port15_t;

#define ZL_PORT15 ((zl_port15_t *)0x48028F00u)

#endif /* ZL_CHIP_REGISTERS_H */
