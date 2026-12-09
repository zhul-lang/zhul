/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：GD32F10x_MD（CPU CM3，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t STAT;
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t SAMPT0;
  volatile uint32_t SAMPT1;
  volatile uint32_t IOFF0;
  volatile uint32_t IOFF1;
  volatile uint32_t IOFF2;
  volatile uint32_t IOFF3;
  volatile uint32_t WDHT;
  volatile uint32_t WDLT;
  volatile uint32_t RSQ0;
  volatile uint32_t RSQ1;
  volatile uint32_t RSQ2;
  volatile uint32_t ISQ;
  volatile uint32_t IDATA0;
  volatile uint32_t IDATA1;
  volatile uint32_t IDATA2;
  volatile uint32_t IDATA3;
  volatile uint32_t RDATA;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x40012400u)
#define ZL_ADC1 ((zl_adc0_t *)0x40012800u)
typedef struct {
  volatile uint32_t EC;
  volatile uint32_t PCF0;
  volatile uint32_t EXTISS0;
  volatile uint32_t EXTISS1;
  volatile uint32_t EXTISS2;
  volatile uint32_t EXTISS3;
  volatile uint32_t RESERVED_18;
  volatile uint32_t PCF1;
} zl_afio_t;

#define ZL_AFIO ((zl_afio_t *)0x40010000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t DATA0;
  volatile uint32_t DATA1;
  volatile uint32_t DATA2;
  volatile uint32_t DATA3;
  volatile uint32_t DATA4;
  volatile uint32_t DATA5;
  volatile uint32_t DATA6;
  volatile uint32_t DATA7;
  volatile uint32_t DATA8;
  volatile uint32_t DATA9;
  volatile uint32_t OCTL;
  volatile uint32_t TPCTL;
  volatile uint32_t TPCS;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t DATA10;
  volatile uint32_t DATA11;
  volatile uint32_t DATA12;
  volatile uint32_t DATA13;
  volatile uint32_t DATA14;
  volatile uint32_t DATA15;
  volatile uint32_t DATA16;
  volatile uint32_t DATA17;
  volatile uint32_t DATA18;
  volatile uint32_t DATA19;
  volatile uint32_t DATA20;
  volatile uint32_t DATA21;
  volatile uint32_t DATA22;
  volatile uint32_t DATA23;
  volatile uint32_t DATA24;
  volatile uint32_t DATA25;
  volatile uint32_t DATA26;
  volatile uint32_t DATA27;
  volatile uint32_t DATA28;
  volatile uint32_t DATA29;
  volatile uint32_t DATA30;
  volatile uint32_t DATA31;
  volatile uint32_t DATA32;
  volatile uint32_t DATA33;
  volatile uint32_t DATA34;
  volatile uint32_t DATA35;
  volatile uint32_t DATA36;
  volatile uint32_t DATA37;
  volatile uint32_t DATA38;
  volatile uint32_t DATA39;
  volatile uint32_t DATA40;
  volatile uint32_t DATA41;
} zl_bkp_t;

#define ZL_BKP ((zl_bkp_t *)0x40006C00u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t STAT;
  volatile uint32_t TSTAT;
  volatile uint32_t RFIFO0;
  volatile uint32_t RFIFO1;
  volatile uint32_t INTEN;
  volatile uint32_t ERR;
  volatile uint32_t BT;
  volatile uint32_t RESERVED_20[88];
  volatile uint32_t TMI0;
  volatile uint32_t TMP0;
  volatile uint32_t TMDATA00;
  volatile uint32_t TMDATA10;
  volatile uint32_t TMI1;
  volatile uint32_t TMP1;
  volatile uint32_t TMDATA01;
  volatile uint32_t TMDATA11;
  volatile uint32_t TMI2;
  volatile uint32_t TMP2;
  volatile uint32_t TMDATA02;
  volatile uint32_t TMDATA12;
  volatile uint32_t RFIFOMI0;
  volatile uint32_t RFIFOMP0;
  volatile uint32_t RFIFOMDATA00;
  volatile uint32_t RFIFOMDATA10;
  volatile uint32_t RFIFOMI1;
  volatile uint32_t RFIFOMP1;
  volatile uint32_t RFIFOMDATA01;
  volatile uint32_t RFIFOMDATA11;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t FCTL;
  volatile uint32_t FMCFG;
  volatile uint32_t RESERVED_208;
  volatile uint32_t FSCFG;
  volatile uint32_t RESERVED_210;
  volatile uint32_t FAFIFO;
  volatile uint32_t RESERVED_218;
  volatile uint32_t FW;
  volatile uint32_t RESERVED_220[8];
  volatile uint32_t F0DATA0;
  volatile uint32_t F0DATA1;
  volatile uint32_t F1DATA0;
  volatile uint32_t F1DATA1;
  volatile uint32_t F2DATA0;
  volatile uint32_t F2DATA1;
  volatile uint32_t F3DATA0;
  volatile uint32_t F3DATA1;
  volatile uint32_t F4DATA0;
  volatile uint32_t F4DATA1;
  volatile uint32_t F5DATA0;
  volatile uint32_t F5DATA1;
  volatile uint32_t F6DATA0;
  volatile uint32_t F6DATA1;
  volatile uint32_t F7DATA0;
  volatile uint32_t F7DATA1;
  volatile uint32_t F8DATA0;
  volatile uint32_t F8DATA1;
  volatile uint32_t F9DATA0;
  volatile uint32_t F9DATA1;
  volatile uint32_t F10DATA0;
  volatile uint32_t F10DATA1;
  volatile uint32_t F11DATA0;
  volatile uint32_t F11DATA1;
  volatile uint32_t F12DATA0;
  volatile uint32_t F12DATA1;
  volatile uint32_t F13DATA0;
  volatile uint32_t F13DATA1;
  volatile uint32_t F14DATA0;
  volatile uint32_t F14DATA1;
  volatile uint32_t F15DATA0;
  volatile uint32_t F15DATA1;
  volatile uint32_t F16DATA0;
  volatile uint32_t F16DATA1;
  volatile uint32_t F17DATA0;
  volatile uint32_t F17DATA1;
  volatile uint32_t F18DATA0;
  volatile uint32_t F18DATA1;
  volatile uint32_t F19DATA0;
  volatile uint32_t F19DATA1;
  volatile uint32_t F20DATA0;
  volatile uint32_t F20DATA1;
  volatile uint32_t F21DATA0;
  volatile uint32_t F21DATA1;
  volatile uint32_t F22DATA0;
  volatile uint32_t F22DATA1;
  volatile uint32_t F23DATA0;
  volatile uint32_t F23DATA1;
  volatile uint32_t F24DATA0;
  volatile uint32_t F24DATA1;
  volatile uint32_t F25DATA0;
  volatile uint32_t F25DATA1;
  volatile uint32_t F26DATA0;
  volatile uint32_t F26DATA1;
  volatile uint32_t F27DATA0;
  volatile uint32_t F27DATA1;
} zl_can_t;

#define ZL_CAN ((zl_can_t *)0x40006400u)
typedef struct {
  volatile uint32_t DATA;
  volatile uint32_t FDATA;
  volatile uint32_t CTL;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t SWT;
  volatile uint32_t DAC0_R12DH;
  volatile uint32_t DAC0_L12DH;
  volatile uint32_t DAC0_R8DH;
  volatile uint32_t DAC1_R12DH;
  volatile uint32_t DAC1_L12DH;
  volatile uint32_t DAC1_R8DH;
  volatile uint32_t DACC_R12DH;
  volatile uint32_t DACC_L12DH;
  volatile uint32_t DACC_R8DH;
  volatile uint32_t DAC0_DO;
  volatile uint32_t DAC1_DO;
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t CTL;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0xE0042000u)
typedef struct {
  volatile uint32_t INTF;
  volatile uint32_t INTC;
  volatile uint32_t CH0CTL;
  volatile uint32_t CH0CNT;
  volatile uint32_t CH0PADDR;
  volatile uint32_t CH0MADDR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t CH1CTL;
  volatile uint32_t CH1CNT;
  volatile uint32_t CH1PADDR;
  volatile uint32_t CH1MADDR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t CH2CTL;
  volatile uint32_t CH2CNT;
  volatile uint32_t CH2PADDR;
  volatile uint32_t CH2MADDR;
  volatile uint32_t RESERVED_40;
  volatile uint32_t CH3CTL;
  volatile uint32_t CH3CNT;
  volatile uint32_t CH3PADDR;
  volatile uint32_t CH3MADDR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t CH4CTL;
  volatile uint32_t CH4CNT;
  volatile uint32_t CH4PADDR;
  volatile uint32_t CH4MADDR;
  volatile uint32_t RESERVED_68;
  volatile uint32_t CH5CTL;
  volatile uint32_t CH5CNT;
  volatile uint32_t CH5PADDR;
  volatile uint32_t CH5MADDR;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t CH6CTL;
  volatile uint32_t CH6CNT;
  volatile uint32_t CH6PADDR;
  volatile uint32_t CH6MADDR;
} zl_dma0_t;

#define ZL_DMA0 ((zl_dma0_t *)0x40020000u)
typedef struct {
  volatile uint32_t SNCTL0;
  volatile uint32_t SNTCFG0;
  volatile uint32_t SNCTL1;
  volatile uint32_t SNTCFG1;
  volatile uint32_t SNCTL2;
  volatile uint32_t SNTCFG2;
  volatile uint32_t SNCTL3;
  volatile uint32_t SNTCFG3;
  volatile uint32_t RESERVED_20[16];
  volatile uint32_t NPCTL1;
  volatile uint32_t NPINTEN1;
  volatile uint32_t NPCTCFG1;
  volatile uint32_t NPATCFG1;
  volatile uint32_t RESERVED_70;
  volatile uint32_t NECC1;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t NPCTL2;
  volatile uint32_t NPINTEN2;
  volatile uint32_t NPCTCFG2;
  volatile uint32_t NPATCFG2;
  volatile uint32_t RESERVED_90;
  volatile uint32_t NECC2;
  volatile uint32_t RESERVED_98[2];
  volatile uint32_t NPCTL3;
  volatile uint32_t NPINTEN3;
  volatile uint32_t NPCTCFG3;
  volatile uint32_t NPATCFG3;
  volatile uint32_t PIOTCFG3;
  volatile uint32_t RESERVED_B4[20];
  volatile uint32_t SNWTCFG0;
  volatile uint32_t RESERVED_108;
  volatile uint32_t SNWTCFG1;
  volatile uint32_t RESERVED_110;
  volatile uint32_t SNWTCFG2;
  volatile uint32_t RESERVED_118;
  volatile uint32_t SNWTCFG3;
} zl_exmc_t;

#define ZL_EXMC ((zl_exmc_t *)0xA0000000u)
typedef struct {
  volatile uint32_t INTEN;
  volatile uint32_t EVEN;
  volatile uint32_t RTEN;
  volatile uint32_t FTEN;
  volatile uint32_t SWIEV;
  volatile uint32_t PD;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40010400u)
typedef struct {
  volatile uint32_t WS;
  volatile uint32_t KEY0;
  volatile uint32_t OBKEY;
  volatile uint32_t STAT0;
  volatile uint32_t CTL0;
  volatile uint32_t ADDR0;
  volatile uint32_t RESERVED_18;
  volatile uint32_t OBSTAT;
  volatile uint32_t WP;
  volatile uint32_t RESERVED_24[8];
  volatile uint32_t KEY1;
  volatile uint32_t RESERVED_48;
  volatile uint32_t STAT1;
  volatile uint32_t CTL1;
  volatile uint32_t ADDR1;
  volatile uint32_t RESERVED_58[41];
  volatile uint32_t WSEN;
  volatile uint32_t PID;
} zl_fmc_t;

#define ZL_FMC ((zl_fmc_t *)0x40022000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t PSC;
  volatile uint32_t RLD;
  volatile uint32_t STAT;
} zl_fwdgt_t;

#define ZL_FWDGT ((zl_fwdgt_t *)0x40003000u)
typedef struct {
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t ISTAT;
  volatile uint32_t OCTL;
  volatile uint32_t BOP;
  volatile uint32_t BC;
  volatile uint32_t LOCK;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x40010800u)
#define ZL_GPIOB ((zl_gpioa_t *)0x40010C00u)
#define ZL_GPIOC ((zl_gpioa_t *)0x40011000u)
#define ZL_GPIOD ((zl_gpioa_t *)0x40011400u)
#define ZL_GPIOE ((zl_gpioa_t *)0x40011800u)
#define ZL_GPIOF ((zl_gpioa_t *)0x40011C00u)
#define ZL_GPIOG ((zl_gpioa_t *)0x40012000u)
typedef struct {
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t SADDR0;
  volatile uint32_t SADDR1;
  volatile uint32_t DATA;
  volatile uint32_t STAT0;
  volatile uint32_t STAT1;
  volatile uint32_t CKCFG;
  volatile uint32_t RT;
} zl_i2c0_t;

#define ZL_I2C0 ((zl_i2c0_t *)0x40005400u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40005800u)
typedef struct {
  volatile uint32_t ISER;
  volatile uint32_t RESERVED_4[31];
  volatile uint32_t ICER;
  volatile uint32_t RESERVED_84[31];
  volatile uint32_t ISPR;
  volatile uint32_t RESERVED_104[31];
  volatile uint32_t ICPR;
  volatile uint32_t RESERVED_184[31];
  volatile uint32_t IABR;
  volatile uint32_t RESERVED_204[767];
  volatile uint32_t STIR;
} zl_nvic_t;

/* NVIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IPR0@0x300(8 位)、IPR1@0x301(8 位)、IPR2@0x302(8 位)、IPR3@0x303(8 位)、IPR4@0x304(8 位)、IPR5@0x305(8 位)、IPR6@0x306(8 位)、IPR7@0x307(8 位)、IPR8@0x308(8 位)、IPR9@0x309(8 位)、IPR10@0x30A(8 位)、IPR11@0x30B(8 位)、IPR12@0x30C(8 位)、IPR13@0x30D(8 位)、IPR14@0x30E(8 位)、IPR15@0x30F(8 位)、IPR16@0x310(8 位)、IPR17@0x311(8 位)、IPR18@0x312(8 位)、IPR19@0x313(8 位)、IPR20@0x314(8 位)、IPR21@0x315(8 位)、IPR22@0x316(8 位)、IPR23@0x317(8 位)、IPR24@0x318(8 位)、IPR25@0x319(8 位)、IPR26@0x31A(8 位)、IPR27@0x31B(8 位)、IPR28@0x31C(8 位)、IPR29@0x31D(8 位)、IPR30@0x31E(8 位)、IPR31@0x31F(8 位)、IPR32@0x320(8 位)、IPR33@0x321(8 位)、IPR34@0x322(8 位)、IPR35@0x323(8 位)、IPR36@0x324(8 位)、IPR37@0x325(8 位)、IPR38@0x326(8 位)、IPR39@0x327(8 位)、IPR40@0x328(8 位)、IPR41@0x329(8 位)、IPR42@0x32A(8 位)、IPR43@0x32B(8 位)、IPR44@0x32C(8 位)、IPR45@0x32D(8 位)、IPR46@0x32E(8 位)、IPR47@0x32F(8 位)、IPR48@0x330(8 位)、IPR49@0x331(8 位)、IPR50@0x332(8 位)、IPR51@0x333(8 位)、IPR52@0x334(8 位)、IPR53@0x335(8 位)、IPR54@0x336(8 位)、IPR55@0x337(8 位)、IPR56@0x338(8 位)、IPR57@0x339(8 位)、IPR58@0x33A(8 位)、IPR59@0x33B(8 位)、IPR60@0x33C(8 位)、IPR61@0x33D(8 位)、IPR62@0x33E(8 位)、IPR63@0x33F(8 位)、IPR64@0x340(8 位)、IPR65@0x341(8 位)、IPR66@0x342(8 位)、IPR67@0x343(8 位)
 */
#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t CS;
} zl_pmu_t;

#define ZL_PMU ((zl_pmu_t *)0x40007000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t CFG0;
  volatile uint32_t INT;
  volatile uint32_t APB2RST;
  volatile uint32_t APB1RST;
  volatile uint32_t AHBEN;
  volatile uint32_t APB2EN;
  volatile uint32_t APB1EN;
  volatile uint32_t BDCTL;
  volatile uint32_t RSTSCK;
  volatile uint32_t RESERVED_28[3];
  volatile uint32_t DSV;
} zl_rcu_t;

#define ZL_RCU ((zl_rcu_t *)0x40021000u)
typedef struct {
  volatile uint32_t INTEN;
  volatile uint32_t CTL;
  volatile uint32_t PSCH;
  volatile uint32_t PSCL;
  volatile uint32_t DIVH;
  volatile uint32_t DIVL;
  volatile uint32_t CNTH;
  volatile uint32_t CNTL;
  volatile uint32_t ALRMH;
  volatile uint32_t ALRML;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40002800u)
typedef struct {
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t STAT;
  volatile uint32_t DATA;
  volatile uint32_t CRCPOLY;
  volatile uint32_t RCRC;
  volatile uint32_t TCRC;
  volatile uint32_t I2SCTL;
  volatile uint32_t I2SPSC;
} zl_spi0_t;

#define ZL_SPI0 ((zl_spi0_t *)0x40013000u)
#define ZL_SPI1 ((zl_spi0_t *)0x40003800u)
typedef struct {
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t SMCFG;
  volatile uint32_t DMAINTEN;
  volatile uint32_t INTF;
  volatile uint32_t SWEVG;
  union {
    volatile uint32_t CHCTL0_Output;
    volatile uint32_t CHCTL0_Input;
  };
  union {
    volatile uint32_t CHCTL1_Output;
    volatile uint32_t CHCTL1_Input;
  };
  volatile uint32_t CHCTL2;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t CAR;
  volatile uint32_t CREP;
  volatile uint32_t CH0CV;
  volatile uint32_t CH1CV;
  volatile uint32_t CH2CV;
  volatile uint32_t CH3CV;
  volatile uint32_t CCHP;
  volatile uint32_t DMACFG;
  volatile uint32_t DMATB;
} zl_timer0_t;

#define ZL_TIMER0 ((zl_timer0_t *)0x40012C00u)
typedef struct {
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t SMCFG;
  volatile uint32_t DMAINTEN;
  volatile uint32_t INTF;
  volatile uint32_t SWEVG;
  union {
    volatile uint32_t CHCTL0_Output;
    volatile uint32_t CHCTL0_Input;
  };
  union {
    volatile uint32_t CHCTL1_Output;
    volatile uint32_t CHCTL1_Input;
  };
  volatile uint32_t CHCTL2;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t CAR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CH0CV;
  volatile uint32_t CH1CV;
  volatile uint32_t CH2CV;
  volatile uint32_t CH3CV;
  volatile uint32_t RESERVED_44;
  volatile uint32_t DMACFG;
  volatile uint32_t DMATB;
} zl_timer1_t;

#define ZL_TIMER1 ((zl_timer1_t *)0x40000000u)
#define ZL_TIMER2 ((zl_timer1_t *)0x40000400u)
#define ZL_TIMER3 ((zl_timer1_t *)0x40000800u)
typedef struct {
  volatile uint32_t STAT;
  volatile uint32_t DATA;
  volatile uint32_t BAUD;
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t CTL2;
  volatile uint32_t GP;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x40013800u)
#define ZL_USART1 ((zl_usart0_t *)0x40004400u)
#define ZL_USART2 ((zl_usart0_t *)0x40004800u)
typedef struct {
  volatile uint32_t EP0CS;
  volatile uint32_t EP1CS;
  volatile uint32_t EP2CS;
  volatile uint32_t EP3CS;
  volatile uint32_t EP4CS;
  volatile uint32_t EP5CS;
  volatile uint32_t EP6CS;
  volatile uint32_t EP7CS;
  volatile uint32_t RESERVED_20[8];
  volatile uint32_t CTL;
  volatile uint32_t INTF;
  volatile uint32_t STAT;
  volatile uint32_t DADDR;
  volatile uint32_t BADDR;
} zl_usbd_t;

#define ZL_USBD ((zl_usbd_t *)0x40005C00u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t CFG;
  volatile uint32_t STAT;
} zl_wwdgt_t;

#define ZL_WWDGT ((zl_wwdgt_t *)0x40002C00u)

#define ZL_RCU_AHBEN_DMA0 (1u << 0)
#define ZL_RCU_AHBEN_DMA1 (1u << 1)
#define ZL_RCU_AHBEN_SRAMSP (1u << 2)
#define ZL_RCU_AHBEN_FMCSP (1u << 4)
#define ZL_RCU_AHBEN_CRC (1u << 6)
#define ZL_RCU_AHBEN_EXMC (1u << 8)
#define ZL_RCU_AHBEN_SDIO (1u << 10)
#define ZL_RCU_APB2EN_AF (1u << 0)
#define ZL_RCU_APB2EN_PA (1u << 2)
#define ZL_RCU_APB2EN_PB (1u << 3)
#define ZL_RCU_APB2EN_PC (1u << 4)
#define ZL_RCU_APB2EN_PD (1u << 5)
#define ZL_RCU_APB2EN_PE (1u << 6)
#define ZL_RCU_APB2EN_PF (1u << 7)
#define ZL_RCU_APB2EN_PG (1u << 8)
#define ZL_RCU_APB2EN_ADC0 (1u << 9)
#define ZL_RCU_APB2EN_ADC1 (1u << 10)
#define ZL_RCU_APB2EN_TIMER0 (1u << 11)
#define ZL_RCU_APB2EN_SPI0 (1u << 12)
#define ZL_RCU_APB2EN_TIMER7 (1u << 13)
#define ZL_RCU_APB2EN_USART0 (1u << 14)
#define ZL_RCU_APB2EN_ADC2 (1u << 15)
#define ZL_RCU_APB2EN_TIMER8 (1u << 19)
#define ZL_RCU_APB2EN_TIMER9 (1u << 20)
#define ZL_RCU_APB2EN_TIMER10 (1u << 21)
#define ZL_RCU_APB1EN_TIMER1 (1u << 0)
#define ZL_RCU_APB1EN_TIMER2 (1u << 1)
#define ZL_RCU_APB1EN_TIMER3 (1u << 2)
#define ZL_RCU_APB1EN_TIMER4 (1u << 3)
#define ZL_RCU_APB1EN_TIMER5 (1u << 4)
#define ZL_RCU_APB1EN_TIMER6 (1u << 5)
#define ZL_RCU_APB1EN_TIMER11 (1u << 6)
#define ZL_RCU_APB1EN_TIMER12 (1u << 7)
#define ZL_RCU_APB1EN_TIMER13 (1u << 8)
#define ZL_RCU_APB1EN_WWDGT (1u << 11)
#define ZL_RCU_APB1EN_SPI1 (1u << 14)
#define ZL_RCU_APB1EN_SPI2 (1u << 15)
#define ZL_RCU_APB1EN_USART1 (1u << 17)
#define ZL_RCU_APB1EN_USART2 (1u << 18)
#define ZL_RCU_APB1EN_UART3 (1u << 19)
#define ZL_RCU_APB1EN_UART4 (1u << 20)
#define ZL_RCU_APB1EN_I2C0 (1u << 21)
#define ZL_RCU_APB1EN_I2C1 (1u << 22)
#define ZL_RCU_APB1EN_USBD (1u << 23)
#define ZL_RCU_APB1EN_CAN0 (1u << 25)
#define ZL_RCU_APB1EN_BKPI (1u << 27)
#define ZL_RCU_APB1EN_PMU (1u << 28)
#define ZL_RCU_APB1EN_DAC (1u << 29)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */
#define ZL_PORT_G 6u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
