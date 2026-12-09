/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：XMC4400（CPU CM4，优先级位宽 6） */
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
  volatile uint32_t RESERVED_38[2];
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
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t G0ORCEN;
  volatile uint32_t G1ORCEN;
  volatile uint32_t DTEMPLIM;
  volatile uint32_t DTEMPALARM;
  volatile uint32_t RESERVED_B0[5];
  volatile uint32_t MIRRSTS;
  volatile uint32_t RMACR;
  volatile uint32_t RMDATA;
  volatile uint32_t MIRRALLSTAT;
  volatile uint32_t MIRRALLREQ;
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
  volatile uint32_t LPACCONF;
  volatile uint32_t LPACTH0;
  volatile uint32_t LPACTH1;
  volatile uint32_t LPACST;
  volatile uint32_t LPACCLR;
  volatile uint32_t LPACSET;
  volatile uint32_t HINTST;
  volatile uint32_t HINTCLR;
  volatile uint32_t HINTSET;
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
  volatile uint32_t PPS_CONTROL;
  volatile uint32_t RESERVED_730[564];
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
  volatile uint32_t RESERVED_120[8];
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
  volatile uint32_t MOFCR;
  volatile uint32_t MOFGPR;
  volatile uint32_t MOIPR;
  volatile uint32_t MOAMR;
  volatile uint32_t MODATAL;
  volatile uint32_t MODATAH;
  volatile uint32_t MOAR;
  union {
    volatile uint32_t MOCTR;
    volatile uint32_t MOSTAT;
  };
} zl_can_mo0_t;

#define ZL_CAN_MO0 ((zl_can_mo0_t *)0x48015000u)
#define ZL_CAN_MO1 ((zl_can_mo0_t *)0x48015020u)
#define ZL_CAN_MO2 ((zl_can_mo0_t *)0x48015040u)
#define ZL_CAN_MO3 ((zl_can_mo0_t *)0x48015060u)
#define ZL_CAN_MO4 ((zl_can_mo0_t *)0x48015080u)
#define ZL_CAN_MO5 ((zl_can_mo0_t *)0x480150A0u)
#define ZL_CAN_MO6 ((zl_can_mo0_t *)0x480150C0u)
#define ZL_CAN_MO7 ((zl_can_mo0_t *)0x480150E0u)
#define ZL_CAN_MO8 ((zl_can_mo0_t *)0x48015100u)
#define ZL_CAN_MO9 ((zl_can_mo0_t *)0x48015120u)
#define ZL_CAN_MO10 ((zl_can_mo0_t *)0x48015140u)
#define ZL_CAN_MO11 ((zl_can_mo0_t *)0x48015160u)
#define ZL_CAN_MO12 ((zl_can_mo0_t *)0x48015180u)
#define ZL_CAN_MO13 ((zl_can_mo0_t *)0x480151A0u)
#define ZL_CAN_MO14 ((zl_can_mo0_t *)0x480151C0u)
#define ZL_CAN_MO15 ((zl_can_mo0_t *)0x480151E0u)
#define ZL_CAN_MO16 ((zl_can_mo0_t *)0x48015200u)
#define ZL_CAN_MO17 ((zl_can_mo0_t *)0x48015220u)
#define ZL_CAN_MO18 ((zl_can_mo0_t *)0x48015240u)
#define ZL_CAN_MO19 ((zl_can_mo0_t *)0x48015260u)
#define ZL_CAN_MO20 ((zl_can_mo0_t *)0x48015280u)
#define ZL_CAN_MO21 ((zl_can_mo0_t *)0x480152A0u)
#define ZL_CAN_MO22 ((zl_can_mo0_t *)0x480152C0u)
#define ZL_CAN_MO23 ((zl_can_mo0_t *)0x480152E0u)
#define ZL_CAN_MO24 ((zl_can_mo0_t *)0x48015300u)
#define ZL_CAN_MO25 ((zl_can_mo0_t *)0x48015320u)
#define ZL_CAN_MO26 ((zl_can_mo0_t *)0x48015340u)
#define ZL_CAN_MO27 ((zl_can_mo0_t *)0x48015360u)
#define ZL_CAN_MO28 ((zl_can_mo0_t *)0x48015380u)
#define ZL_CAN_MO29 ((zl_can_mo0_t *)0x480153A0u)
#define ZL_CAN_MO30 ((zl_can_mo0_t *)0x480153C0u)
#define ZL_CAN_MO31 ((zl_can_mo0_t *)0x480153E0u)
#define ZL_CAN_MO32 ((zl_can_mo0_t *)0x48015400u)
#define ZL_CAN_MO33 ((zl_can_mo0_t *)0x48015420u)
#define ZL_CAN_MO34 ((zl_can_mo0_t *)0x48015440u)
#define ZL_CAN_MO35 ((zl_can_mo0_t *)0x48015460u)
#define ZL_CAN_MO36 ((zl_can_mo0_t *)0x48015480u)
#define ZL_CAN_MO37 ((zl_can_mo0_t *)0x480154A0u)
#define ZL_CAN_MO38 ((zl_can_mo0_t *)0x480154C0u)
#define ZL_CAN_MO39 ((zl_can_mo0_t *)0x480154E0u)
#define ZL_CAN_MO40 ((zl_can_mo0_t *)0x48015500u)
#define ZL_CAN_MO41 ((zl_can_mo0_t *)0x48015520u)
#define ZL_CAN_MO42 ((zl_can_mo0_t *)0x48015540u)
#define ZL_CAN_MO43 ((zl_can_mo0_t *)0x48015560u)
#define ZL_CAN_MO44 ((zl_can_mo0_t *)0x48015580u)
#define ZL_CAN_MO45 ((zl_can_mo0_t *)0x480155A0u)
#define ZL_CAN_MO46 ((zl_can_mo0_t *)0x480155C0u)
#define ZL_CAN_MO47 ((zl_can_mo0_t *)0x480155E0u)
#define ZL_CAN_MO48 ((zl_can_mo0_t *)0x48015600u)
#define ZL_CAN_MO49 ((zl_can_mo0_t *)0x48015620u)
#define ZL_CAN_MO50 ((zl_can_mo0_t *)0x48015640u)
#define ZL_CAN_MO51 ((zl_can_mo0_t *)0x48015660u)
#define ZL_CAN_MO52 ((zl_can_mo0_t *)0x48015680u)
#define ZL_CAN_MO53 ((zl_can_mo0_t *)0x480156A0u)
#define ZL_CAN_MO54 ((zl_can_mo0_t *)0x480156C0u)
#define ZL_CAN_MO55 ((zl_can_mo0_t *)0x480156E0u)
#define ZL_CAN_MO56 ((zl_can_mo0_t *)0x48015700u)
#define ZL_CAN_MO57 ((zl_can_mo0_t *)0x48015720u)
#define ZL_CAN_MO58 ((zl_can_mo0_t *)0x48015740u)
#define ZL_CAN_MO59 ((zl_can_mo0_t *)0x48015760u)
#define ZL_CAN_MO60 ((zl_can_mo0_t *)0x48015780u)
#define ZL_CAN_MO61 ((zl_can_mo0_t *)0x480157A0u)
#define ZL_CAN_MO62 ((zl_can_mo0_t *)0x480157C0u)
#define ZL_CAN_MO63 ((zl_can_mo0_t *)0x480157E0u)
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
  volatile uint32_t RESERVED_1C[13];
  volatile uint32_t ECRD;
  volatile uint32_t RESERVED_54[11];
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
  volatile uint32_t RESERVED_20[12];
  volatile uint32_t ECRD;
  volatile uint32_t RESERVED_54[11];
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
  volatile uint32_t HRBSC;
  volatile uint32_t RESERVED_4;
  volatile uint32_t MIDR;
  volatile uint32_t RESERVED_C[2];
  volatile uint32_t GLBANA;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t CSGCFG;
  volatile uint32_t CSGSETG;
  volatile uint32_t CSGCLRG;
  volatile uint32_t CSGSTATG;
  volatile uint32_t CSGFCG;
  volatile uint32_t CSGFSG;
  volatile uint32_t CSGTRG;
  volatile uint32_t CSGTRC;
  volatile uint32_t CSGTRSG;
  volatile uint32_t RESERVED_44[7];
  volatile uint32_t HRCCFG;
  volatile uint32_t HRCSTRG;
  volatile uint32_t HRCCTRG;
  volatile uint32_t HRCSTSG;
  volatile uint32_t HRGHRS;
} zl_hrpwm0_t;

#define ZL_HRPWM0 ((zl_hrpwm0_t *)0x40020900u)
typedef struct {
  volatile uint32_t DCI;
  volatile uint32_t IES;
  volatile uint32_t SC;
  volatile uint32_t PC;
  volatile uint32_t DSV1;
  volatile uint32_t DSV2;
  volatile uint32_t SDSV1;
  volatile uint32_t SPC;
  volatile uint32_t CC;
  volatile uint32_t PLC;
  volatile uint32_t BLV;
  volatile uint32_t SRE;
  volatile uint32_t SRS;
  volatile uint32_t SWS;
  volatile uint32_t SWC;
  volatile uint32_t ISTAT;
} zl_hrpwm0_csg0_t;

#define ZL_HRPWM0_CSG0 ((zl_hrpwm0_csg0_t *)0x40020A00u)
#define ZL_HRPWM0_CSG1 ((zl_hrpwm0_csg0_t *)0x40020B00u)
#define ZL_HRPWM0_CSG2 ((zl_hrpwm0_csg0_t *)0x40020C00u)
typedef struct {
  volatile uint32_t GC;
  volatile uint32_t PL;
  volatile uint32_t GSEL;
  volatile uint32_t TSEL;
  volatile uint32_t SC;
  volatile uint32_t DCR;
  volatile uint32_t DCF;
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t SSC;
  volatile uint32_t SDCR;
  volatile uint32_t SDCF;
  volatile uint32_t SCR1;
  volatile uint32_t SCR2;
} zl_hrpwm0_hrc0_t;

#define ZL_HRPWM0_HRC0 ((zl_hrpwm0_hrc0_t *)0x40021300u)
#define ZL_HRPWM0_HRC1 ((zl_hrpwm0_hrc0_t *)0x40021400u)
#define ZL_HRPWM0_HRC2 ((zl_hrpwm0_hrc0_t *)0x40021500u)
#define ZL_HRPWM0_HRC3 ((zl_hrpwm0_hrc0_t *)0x40021600u)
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
