/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：ATSAMR21E16A（CPU CM0+，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t COMPCTRL0;
  volatile uint32_t COMPCTRL1;
} zl_ac_t;

/* AC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CTRLB@0x1(8 位)、EVCTRL@0x2(16 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STATUSA@0x8(8 位)、STATUSB@0x9(8 位)、STATUSC@0xA(8 位)、WINCTRL@0xC(8 位)、SCALER0@0x20(8 位)、SCALER1@0x21(8 位)
 */
#define ZL_AC ((zl_ac_t *)0x42004400u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t INPUTCTRL;
} zl_adc_t;

/* ADC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、REFCTRL@0x1(8 位)、AVGCTRL@0x2(8 位)、SAMPCTRL@0x3(8 位)、CTRLB@0x4(16 位)、WINCTRL@0x8(8 位)、SWTRIG@0xC(8 位)、EVCTRL@0x14(8 位)、INTENCLR@0x16(8 位)、INTENSET@0x17(8 位)、INTFLAG@0x18(8 位)、STATUS@0x19(8 位)、RESULT@0x1A(16 位)、WINLT@0x1C(16 位)、WINUT@0x20(16 位)、GAINCORR@0x24(16 位)、OFFSETCORR@0x26(16 位)、CALIB@0x28(16 位)、DBGCTRL@0x2A(8 位)
 */
#define ZL_ADC ((zl_adc_t *)0x42004000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac_t;

/* DAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CTRLB@0x1(8 位)、EVCTRL@0x2(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STATUS@0x7(8 位)、DATA@0x8(16 位)、DATABUF@0xC(16 位)
 */
#define ZL_DAC ((zl_dac_t *)0x42004800u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CRCDATAIN;
  volatile uint32_t CRCCHKSUM;
  volatile uint32_t RESERVED_C;
  volatile uint32_t SWTRIGCTRL;
  volatile uint32_t PRICTRL0;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t INTSTATUS;
  volatile uint32_t BUSYCH;
  volatile uint32_t PENDCH;
  volatile uint32_t ACTIVE;
  volatile uint32_t BASEADDR;
  volatile uint32_t WRBADDR;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t CHCTRLB;
} zl_dmac_t;

/* DMAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(16 位)、CRCCTRL@0x2(16 位)、CRCSTATUS@0xC(8 位)、DBGCTRL@0xD(8 位)、QOSCTRL@0xE(8 位)、INTPEND@0x20(16 位)、CHID@0x3F(8 位)、CHCTRLA@0x40(8 位)、CHINTENCLR@0x4C(8 位)、CHINTENSET@0x4D(8 位)、CHINTFLAG@0x4E(8 位)、CHSTATUS@0x4F(8 位)
 */
#define ZL_DMAC ((zl_dmac_t *)0x41004800u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t ADDR;
  volatile uint32_t LENGTH;
  volatile uint32_t DATA;
  volatile uint32_t DCC0;
  volatile uint32_t DCC1;
  volatile uint32_t DID;
  volatile uint32_t RESERVED_1C[1017];
  volatile uint32_t ENTRY0;
  volatile uint32_t ENTRY1;
  volatile uint32_t END;
  volatile uint32_t RESERVED_100C[1008];
  volatile uint32_t MEMTYPE;
  volatile uint32_t PID4;
  volatile uint32_t RESERVED_1FD4[3];
  volatile uint32_t PID0;
  volatile uint32_t PID1;
  volatile uint32_t PID2;
  volatile uint32_t PID3;
  volatile uint32_t CID0;
  volatile uint32_t CID1;
  volatile uint32_t CID2;
  volatile uint32_t CID3;
} zl_dsu_t;

/* DSU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、STATUSA@0x1(8 位)、STATUSB@0x2(8 位)
 */
#define ZL_DSU ((zl_dsu_t *)0x41002000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t EVCTRL;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t WAKEUP;
  volatile uint32_t CONFIG0;
  volatile uint32_t CONFIG1;
} zl_eic_t;

/* EIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、STATUS@0x1(8 位)、NMICTRL@0x2(8 位)、NMIFLAG@0x3(8 位)
 */
#define ZL_EIC ((zl_eic_t *)0x40001800u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CHANNEL;
  volatile uint32_t RESERVED_8;
  volatile uint32_t CHSTATUS;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
} zl_evsys_t;

/* EVSYS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、USER@0x8(16 位)
 */
#define ZL_EVSYS ((zl_evsys_t *)0x42000400u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t GENCTRL;
  volatile uint32_t GENDIV;
} zl_gclk_t;

/* GCLK：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、STATUS@0x1(8 位)、CLKCTRL@0x2(16 位)
 */
#define ZL_GCLK ((zl_gclk_t *)0x40000C00u)
typedef struct {
  volatile uint32_t RESERVED_0[32];
  volatile uint32_t PRAS0;
  volatile uint32_t PRBS0;
  volatile uint32_t PRAS1;
  volatile uint32_t PRBS1;
  volatile uint32_t PRAS2;
  volatile uint32_t PRBS2;
  volatile uint32_t PRAS3;
  volatile uint32_t PRBS3;
  volatile uint32_t PRAS4;
  volatile uint32_t PRBS4;
  volatile uint32_t PRAS5;
  volatile uint32_t PRBS5;
  volatile uint32_t PRAS6;
  volatile uint32_t PRBS6;
  volatile uint32_t PRAS7;
  volatile uint32_t PRBS7;
  volatile uint32_t PRAS8;
  volatile uint32_t PRBS8;
  volatile uint32_t PRAS9;
  volatile uint32_t PRBS9;
  volatile uint32_t PRAS10;
  volatile uint32_t PRBS10;
  volatile uint32_t PRAS11;
  volatile uint32_t PRBS11;
  volatile uint32_t PRAS12;
  volatile uint32_t PRBS12;
  volatile uint32_t PRAS13;
  volatile uint32_t PRBS13;
  volatile uint32_t PRAS14;
  volatile uint32_t PRBS14;
  volatile uint32_t PRAS15;
  volatile uint32_t PRBS15;
  volatile uint32_t RESERVED_100[4];
  volatile uint32_t SFR0;
  volatile uint32_t SFR1;
  volatile uint32_t SFR2;
  volatile uint32_t SFR3;
  volatile uint32_t SFR4;
  volatile uint32_t SFR5;
  volatile uint32_t SFR6;
  volatile uint32_t SFR7;
  volatile uint32_t SFR8;
  volatile uint32_t SFR9;
  volatile uint32_t SFR10;
  volatile uint32_t SFR11;
  volatile uint32_t SFR12;
  volatile uint32_t SFR13;
  volatile uint32_t SFR14;
  volatile uint32_t SFR15;
} zl_hmatrix_t;

#define ZL_HMATRIX ((zl_hmatrix_t *)0x41007000u)
typedef struct {
  volatile uint32_t POSITION;
  volatile uint32_t MASTER;
  volatile uint32_t FLOW;
  volatile uint32_t BASE;
  volatile uint32_t RESERVED_10[956];
  volatile uint32_t ITCTRL;
  volatile uint32_t RESERVED_F04[39];
  volatile uint32_t CLAIMSET;
  volatile uint32_t CLAIMCLR;
  volatile uint32_t RESERVED_FA8[2];
  volatile uint32_t LOCKACCESS;
  volatile uint32_t LOCKSTATUS;
  volatile uint32_t AUTHSTATUS;
  volatile uint32_t DEVARCH;
  volatile uint32_t RESERVED_FC0[2];
  volatile uint32_t DEVID;
  volatile uint32_t DEVTYPE;
  volatile uint32_t PID4;
  volatile uint32_t PID5;
  volatile uint32_t PID6;
  volatile uint32_t PID7;
  volatile uint32_t PID0;
  volatile uint32_t PID1;
  volatile uint32_t PID2;
  volatile uint32_t PID3;
  volatile uint32_t CID0;
  volatile uint32_t CID1;
  volatile uint32_t CID2;
  volatile uint32_t CID3;
} zl_mtb_t;

#define ZL_MTB ((zl_mtb_t *)0x41006000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CTRLB;
  volatile uint32_t PARAM;
  volatile uint32_t RESERVED_C[4];
  volatile uint32_t ADDR;
} zl_nvmctrl_t;

/* NVMCTRL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(16 位)、INTENCLR@0xC(8 位)、INTENSET@0x10(8 位)、INTFLAG@0x14(8 位)、STATUS@0x18(16 位)、LOCK@0x20(16 位)
 */
#define ZL_NVMCTRL ((zl_nvmctrl_t *)0x41004000u)
typedef struct {
  volatile uint32_t WPCLR;
  volatile uint32_t WPSET;
} zl_pac0_t;

#define ZL_PAC0 ((zl_pac0_t *)0x40000000u)
#define ZL_PAC1 ((zl_pac0_t *)0x41000000u)
#define ZL_PAC2 ((zl_pac0_t *)0x42000000u)
typedef struct {
  volatile uint32_t RESERVED_0[5];
  volatile uint32_t AHBMASK;
  volatile uint32_t APBAMASK;
  volatile uint32_t APBBMASK;
  volatile uint32_t APBCMASK;
} zl_pm_t;

/* PM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、SLEEP@0x1(8 位)、CPUSEL@0x8(8 位)、APBASEL@0x9(8 位)、APBBSEL@0xA(8 位)、APBCSEL@0xB(8 位)、INTENCLR@0x34(8 位)、INTENSET@0x35(8 位)、INTFLAG@0x36(8 位)、RCAUSE@0x38(8 位)
 */
#define ZL_PM ((zl_pm_t *)0x40000400u)
typedef struct {
  volatile uint32_t DIR0;
  volatile uint32_t DIRCLR0;
  volatile uint32_t DIRSET0;
  volatile uint32_t DIRTGL0;
  volatile uint32_t OUT0;
  volatile uint32_t OUTCLR0;
  volatile uint32_t OUTSET0;
  volatile uint32_t OUTTGL0;
  volatile uint32_t IN0;
  volatile uint32_t CTRL0;
  volatile uint32_t WRCONFIG0;
  volatile uint32_t RESERVED_2C[21];
  volatile uint32_t DIR1;
  volatile uint32_t DIRCLR1;
  volatile uint32_t DIRSET1;
  volatile uint32_t DIRTGL1;
  volatile uint32_t OUT1;
  volatile uint32_t OUTCLR1;
  volatile uint32_t OUTSET1;
  volatile uint32_t OUTTGL1;
  volatile uint32_t IN1;
  volatile uint32_t CTRL1;
  volatile uint32_t WRCONFIG1;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t PMUX1_0;
  volatile uint32_t PMUX1_1;
  volatile uint32_t PMUX1_2;
  volatile uint32_t PMUX1_3;
  volatile uint32_t PMUX1_4;
  volatile uint32_t PMUX1_5;
  volatile uint32_t PMUX1_6;
  volatile uint32_t PMUX1_7;
  volatile uint32_t PMUX1_8;
  volatile uint32_t PMUX1_9;
  volatile uint32_t PMUX1_10;
  volatile uint32_t PMUX1_11;
  volatile uint32_t PMUX1_12;
  volatile uint32_t PMUX1_13;
  volatile uint32_t PMUX1_14;
  volatile uint32_t PMUX1_15;
  volatile uint32_t PINCFG1_0;
  volatile uint32_t PINCFG1_1;
  volatile uint32_t PINCFG1_2;
  volatile uint32_t PINCFG1_3;
  volatile uint32_t PINCFG1_4;
  volatile uint32_t PINCFG1_5;
  volatile uint32_t PINCFG1_6;
  volatile uint32_t PINCFG1_7;
  volatile uint32_t PINCFG1_8;
  volatile uint32_t PINCFG1_9;
  volatile uint32_t PINCFG1_10;
  volatile uint32_t PINCFG1_11;
  volatile uint32_t PINCFG1_12;
  volatile uint32_t PINCFG1_13;
  volatile uint32_t PINCFG1_14;
  volatile uint32_t PINCFG1_15;
  volatile uint32_t PINCFG1_16;
  volatile uint32_t PINCFG1_17;
  volatile uint32_t PINCFG1_18;
  volatile uint32_t PINCFG1_19;
  volatile uint32_t PINCFG1_20;
  volatile uint32_t PINCFG1_21;
  volatile uint32_t PINCFG1_22;
  volatile uint32_t PINCFG1_23;
  volatile uint32_t PINCFG1_24;
  volatile uint32_t PINCFG1_25;
  volatile uint32_t PINCFG1_26;
  volatile uint32_t PINCFG1_27;
  volatile uint32_t PINCFG1_28;
  volatile uint32_t PINCFG1_29;
  volatile uint32_t PINCFG1_30;
  volatile uint32_t PINCFG1_31;
  volatile uint32_t DIR2;
  volatile uint32_t DIRCLR2;
  volatile uint32_t DIRSET2;
  volatile uint32_t DIRTGL2;
  volatile uint32_t OUT2;
  volatile uint32_t OUTCLR2;
  volatile uint32_t OUTSET2;
  volatile uint32_t OUTTGL2;
  volatile uint32_t IN2;
  volatile uint32_t CTRL2;
  volatile uint32_t WRCONFIG2;
  volatile uint32_t PMUX2_0;
  volatile uint32_t PMUX2_1;
  volatile uint32_t PMUX2_2;
  volatile uint32_t PMUX2_3;
  volatile uint32_t PMUX2_4;
  volatile uint32_t PMUX2_5;
  volatile uint32_t PMUX2_6;
  volatile uint32_t PMUX2_7;
  volatile uint32_t PMUX2_8;
  volatile uint32_t PMUX2_9;
  volatile uint32_t PMUX2_10;
  volatile uint32_t PMUX2_11;
  volatile uint32_t PMUX2_12;
  volatile uint32_t PMUX2_13;
  volatile uint32_t PMUX2_14;
  volatile uint32_t PMUX2_15;
  volatile uint32_t PINCFG2_0;
  volatile uint32_t PINCFG2_1;
  volatile uint32_t PINCFG2_2;
  volatile uint32_t PINCFG2_3;
  volatile uint32_t PINCFG2_4;
  volatile uint32_t PINCFG2_5;
  volatile uint32_t PINCFG2_6;
  volatile uint32_t PINCFG2_7;
  volatile uint32_t PINCFG2_8;
  volatile uint32_t PINCFG2_9;
  volatile uint32_t PINCFG2_10;
  volatile uint32_t PINCFG2_11;
  volatile uint32_t PINCFG2_12;
  volatile uint32_t PINCFG2_13;
  volatile uint32_t PINCFG2_14;
  volatile uint32_t PINCFG2_15;
  volatile uint32_t PINCFG2_16;
  volatile uint32_t PINCFG2_17;
  volatile uint32_t PINCFG2_18;
  volatile uint32_t PINCFG2_19;
  volatile uint32_t PINCFG2_20;
  volatile uint32_t PINCFG2_21;
  volatile uint32_t PINCFG2_22;
  volatile uint32_t PINCFG2_23;
  volatile uint32_t PINCFG2_24;
  volatile uint32_t PINCFG2_25;
  volatile uint32_t PINCFG2_26;
  volatile uint32_t PINCFG2_27;
  volatile uint32_t PINCFG2_28;
  volatile uint32_t PINCFG2_29;
  volatile uint32_t PINCFG2_30;
  volatile uint32_t PINCFG2_31;
} zl_port_t;

/* PORT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PMUX0_0@0x30(8 位)、PMUX0_1@0x31(8 位)、PMUX0_2@0x32(8 位)、PMUX0_3@0x33(8 位)、PMUX0_4@0x34(8 位)、PMUX0_5@0x35(8 位)、PMUX0_6@0x36(8 位)、PMUX0_7@0x37(8 位)、PMUX0_8@0x38(8 位)、PMUX0_9@0x39(8 位)、PMUX0_10@0x3A(8 位)、PMUX0_11@0x3B(8 位)、PMUX0_12@0x3C(8 位)、PMUX0_13@0x3D(8 位)、PMUX0_14@0x3E(8 位)、PMUX0_15@0x3F(8 位)、PINCFG0_0@0x40(8 位)、PINCFG0_1@0x41(8 位)、PINCFG0_2@0x42(8 位)、PINCFG0_3@0x43(8 位)、PINCFG0_4@0x44(8 位)、PINCFG0_5@0x45(8 位)、PINCFG0_6@0x46(8 位)、PINCFG0_7@0x47(8 位)、PINCFG0_8@0x48(8 位)、PINCFG0_9@0x49(8 位)、PINCFG0_10@0x4A(8 位)、PINCFG0_11@0x4B(8 位)、PINCFG0_12@0x4C(8 位)、PINCFG0_13@0x4D(8 位)、PINCFG0_14@0x4E(8 位)、PINCFG0_15@0x4F(8 位)、PINCFG0_16@0x50(8 位)、PINCFG0_17@0x51(8 位)、PINCFG0_18@0x52(8 位)、PINCFG0_19@0x53(8 位)、PINCFG0_20@0x54(8 位)、PINCFG0_21@0x55(8 位)、PINCFG0_22@0x56(8 位)、PINCFG0_23@0x57(8 位)、PINCFG0_24@0x58(8 位)、PINCFG0_25@0x59(8 位)、PINCFG0_26@0x5A(8 位)、PINCFG0_27@0x5B(8 位)、PINCFG0_28@0x5C(8 位)、PINCFG0_29@0x5D(8 位)、PINCFG0_30@0x5E(8 位)、PINCFG0_31@0x5F(8 位)
 */
#define ZL_PORT ((zl_port_t *)0x41004400u)
#define ZL_PORT_IOBUS ((zl_port_t *)0x60000000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rfctrl_t;

/* RFCTRL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FECFG@0x0(16 位)
 */
#define ZL_RFCTRL ((zl_rfctrl_t *)0x42005400u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  union {
    volatile uint32_t MODE0_COUNT;
    volatile uint32_t MODE2_CLOCK;
  };
  volatile uint32_t RESERVED_14;
  union {
    volatile uint32_t MODE0_COMP0;
    volatile uint32_t MODE2_ALARM0;
  };
} zl_rtc_t;

/* RTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MODE0_CTRL@0x0(16 位)、MODE1_CTRL@0x0(16 位)、MODE2_CTRL@0x0(16 位)、MODE0_READREQ@0x2(16 位)、MODE1_READREQ@0x2(16 位)、MODE2_READREQ@0x2(16 位)、MODE0_EVCTRL@0x4(16 位)、MODE1_EVCTRL@0x4(16 位)、MODE2_EVCTRL@0x4(16 位)、MODE0_INTENCLR@0x6(8 位)、MODE1_INTENCLR@0x6(8 位)、MODE2_INTENCLR@0x6(8 位)、MODE0_INTENSET@0x7(8 位)、MODE1_INTENSET@0x7(8 位)、MODE2_INTENSET@0x7(8 位)、MODE0_INTFLAG@0x8(8 位)、MODE1_INTFLAG@0x8(8 位)、MODE2_INTFLAG@0x8(8 位)、MODE0_STATUS@0xA(8 位)、MODE1_STATUS@0xA(8 位)、MODE2_STATUS@0xA(8 位)、MODE0_DBGCTRL@0xB(8 位)、MODE1_DBGCTRL@0xB(8 位)、MODE2_DBGCTRL@0xB(8 位)、MODE0_FREQCORR@0xC(8 位)、MODE1_FREQCORR@0xC(8 位)、MODE2_FREQCORR@0xC(8 位)、MODE1_COUNT@0x10(16 位)、MODE1_PER@0x14(16 位)、MODE1_COMP0@0x18(16 位)、MODE1_COMP1@0x1A(16 位)、MODE2_MASK0@0x1C(8 位)
 */
#define ZL_RTC ((zl_rtc_t *)0x40001400u)
typedef struct {
  union {
    volatile uint32_t I2CM_CTRLA;
    volatile uint32_t I2CS_CTRLA;
    volatile uint32_t SPI_CTRLA;
    volatile uint32_t USART_CTRLA;
  };
  union {
    volatile uint32_t I2CM_CTRLB;
    volatile uint32_t I2CS_CTRLB;
    volatile uint32_t SPI_CTRLB;
    volatile uint32_t USART_CTRLB;
  };
  volatile uint32_t RESERVED_8;
  volatile uint32_t I2CM_BAUD;
  volatile uint32_t RESERVED_10[3];
  union {
    volatile uint32_t I2CM_SYNCBUSY;
    volatile uint32_t I2CS_SYNCBUSY;
    volatile uint32_t SPI_SYNCBUSY;
    volatile uint32_t USART_SYNCBUSY;
  };
  volatile uint32_t RESERVED_20;
  union {
    volatile uint32_t I2CM_ADDR;
    volatile uint32_t I2CS_ADDR;
    volatile uint32_t SPI_ADDR;
  };
  volatile uint32_t SPI_DATA;
} zl_sercom0_t;

/* SERCOM0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SPI_BAUD@0xC(8 位)、USART_BAUD@0xC(16 位)、USART_BAUD_FRAC_MODE@0xC(16 位)、USART_BAUD_FRACFP_MODE@0xC(16 位)、USART_BAUD_USARTFP_MODE@0xC(16 位)、USART_RXPL@0xE(8 位)、I2CM_INTENCLR@0x14(8 位)、I2CS_INTENCLR@0x14(8 位)、SPI_INTENCLR@0x14(8 位)、USART_INTENCLR@0x14(8 位)、I2CM_INTENSET@0x16(8 位)、I2CS_INTENSET@0x16(8 位)、SPI_INTENSET@0x16(8 位)、USART_INTENSET@0x16(8 位)、I2CM_INTFLAG@0x18(8 位)、I2CS_INTFLAG@0x18(8 位)、SPI_INTFLAG@0x18(8 位)、USART_INTFLAG@0x18(8 位)、I2CM_STATUS@0x1A(16 位)、I2CS_STATUS@0x1A(16 位)、SPI_STATUS@0x1A(16 位)、USART_STATUS@0x1A(16 位)、I2CM_DATA@0x28(8 位)、I2CS_DATA@0x28(8 位)、USART_DATA@0x28(16 位)、I2CM_DBGCTRL@0x30(8 位)、SPI_DBGCTRL@0x30(8 位)、USART_DBGCTRL@0x30(8 位)
 */
#define ZL_SERCOM0 ((zl_sercom0_t *)0x42000800u)
#define ZL_SERCOM1 ((zl_sercom0_t *)0x42000C00u)
#define ZL_SERCOM2 ((zl_sercom0_t *)0x42001000u)
#define ZL_SERCOM3 ((zl_sercom0_t *)0x42001400u)
#define ZL_SERCOM4 ((zl_sercom0_t *)0x42001800u)
#define ZL_SERCOM5 ((zl_sercom0_t *)0x42001C00u)
typedef struct {
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t PCLKSR;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t OSC32K;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t OSC8M;
  volatile uint32_t RESERVED_24;
  volatile uint32_t DFLLVAL;
  volatile uint32_t DFLLMUL;
  volatile uint32_t RESERVED_30;
  volatile uint32_t BOD33;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t VREF;
  volatile uint32_t RESERVED_44;
  volatile uint32_t DPLLRATIO;
  volatile uint32_t DPLLCTRLB;
} zl_sysctrl_t;

/* SYSCTRL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   XOSC@0x10(16 位)、XOSC32K@0x14(16 位)、OSCULP32K@0x1C(8 位)、DFLLCTRL@0x24(16 位)、DFLLSYNC@0x30(8 位)、VREG@0x3C(16 位)、DPLLCTRLA@0x44(8 位)、DPLLSTATUS@0x50(8 位)
 */
#define ZL_SYSCTRL ((zl_sysctrl_t *)0x40000800u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t COUNT32_COUNT;
  volatile uint32_t RESERVED_14;
  volatile uint32_t COUNT32_CC0;
  volatile uint32_t COUNT32_CC1;
} zl_tc3_t;

/* TC3：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   COUNT8_CTRLA@0x0(16 位)、COUNT16_CTRLA@0x0(16 位)、COUNT32_CTRLA@0x0(16 位)、COUNT8_READREQ@0x2(16 位)、COUNT16_READREQ@0x2(16 位)、COUNT32_READREQ@0x2(16 位)、COUNT8_CTRLBCLR@0x4(8 位)、COUNT16_CTRLBCLR@0x4(8 位)、COUNT32_CTRLBCLR@0x4(8 位)、COUNT8_CTRLBSET@0x5(8 位)、COUNT16_CTRLBSET@0x5(8 位)、COUNT32_CTRLBSET@0x5(8 位)、COUNT8_CTRLC@0x6(8 位)、COUNT16_CTRLC@0x6(8 位)、COUNT32_CTRLC@0x6(8 位)、COUNT8_DBGCTRL@0x8(8 位)、COUNT16_DBGCTRL@0x8(8 位)、COUNT32_DBGCTRL@0x8(8 位)、COUNT8_EVCTRL@0xA(16 位)、COUNT16_EVCTRL@0xA(16 位)、COUNT32_EVCTRL@0xA(16 位)、COUNT8_INTENCLR@0xC(8 位)、COUNT16_INTENCLR@0xC(8 位)、COUNT32_INTENCLR@0xC(8 位)、COUNT8_INTENSET@0xD(8 位)、COUNT16_INTENSET@0xD(8 位)、COUNT32_INTENSET@0xD(8 位)、COUNT8_INTFLAG@0xE(8 位)、COUNT16_INTFLAG@0xE(8 位)、COUNT32_INTFLAG@0xE(8 位)、COUNT8_STATUS@0xF(8 位)、COUNT16_STATUS@0xF(8 位)、COUNT32_STATUS@0xF(8 位)、COUNT8_COUNT@0x10(8 位)、COUNT16_COUNT@0x10(16 位)、COUNT8_PER@0x14(8 位)、COUNT8_CC0@0x18(8 位)、COUNT16_CC0@0x18(16 位)、COUNT8_CC1@0x19(8 位)、COUNT16_CC1@0x1A(16 位)
 */
#define ZL_TC3 ((zl_tc3_t *)0x42002C00u)
#define ZL_TC4 ((zl_tc3_t *)0x42003000u)
#define ZL_TC5 ((zl_tc3_t *)0x42003400u)
#define ZL_TC6 ((zl_tc3_t *)0x42003800u)
#define ZL_TC7 ((zl_tc3_t *)0x42003C00u)
typedef struct {
  volatile uint32_t CTRLA;
  volatile uint32_t RESERVED_4;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t FCTRLA;
  volatile uint32_t FCTRLB;
  volatile uint32_t WEXCTRL;
  volatile uint32_t DRVCTRL;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t EVCTRL;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t STATUS;
  union {
    volatile uint32_t COUNT;
    volatile uint32_t COUNT_DITH4;
    volatile uint32_t COUNT_DITH5;
    volatile uint32_t COUNT_DITH6;
  };
  volatile uint32_t RESERVED_38;
  volatile uint32_t WAVE;
  union {
    volatile uint32_t PER;
    volatile uint32_t PER_DITH4;
    volatile uint32_t PER_DITH5;
    volatile uint32_t PER_DITH6;
  };
  union {
    volatile uint32_t CC0;
    volatile uint32_t CC0_DITH4;
    volatile uint32_t CC0_DITH5;
    volatile uint32_t CC0_DITH6;
  };
  union {
    volatile uint32_t CC1;
    volatile uint32_t CC1_DITH4;
    volatile uint32_t CC1_DITH5;
    volatile uint32_t CC1_DITH6;
  };
  union {
    volatile uint32_t CC2;
    volatile uint32_t CC2_DITH4;
    volatile uint32_t CC2_DITH5;
    volatile uint32_t CC2_DITH6;
  };
  union {
    volatile uint32_t CC3;
    volatile uint32_t CC3_DITH4;
    volatile uint32_t CC3_DITH5;
    volatile uint32_t CC3_DITH6;
  };
  volatile uint32_t RESERVED_54[5];
  volatile uint32_t WAVEB;
  union {
    volatile uint32_t PERB;
    volatile uint32_t PERB_DITH4;
    volatile uint32_t PERB_DITH5;
    volatile uint32_t PERB_DITH6;
  };
  union {
    volatile uint32_t CCB0;
    volatile uint32_t CCB0_DITH4;
    volatile uint32_t CCB0_DITH5;
    volatile uint32_t CCB0_DITH6;
  };
  union {
    volatile uint32_t CCB1;
    volatile uint32_t CCB1_DITH4;
    volatile uint32_t CCB1_DITH5;
    volatile uint32_t CCB1_DITH6;
  };
  union {
    volatile uint32_t CCB2;
    volatile uint32_t CCB2_DITH4;
    volatile uint32_t CCB2_DITH5;
    volatile uint32_t CCB2_DITH6;
  };
  union {
    volatile uint32_t CCB3;
    volatile uint32_t CCB3_DITH4;
    volatile uint32_t CCB3_DITH5;
    volatile uint32_t CCB3_DITH6;
  };
} zl_tcc0_t;

/* TCC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLBCLR@0x4(8 位)、CTRLBSET@0x5(8 位)、DBGCTRL@0x1E(8 位)、PATT@0x38(16 位)、PATTB@0x64(16 位)
 */
#define ZL_TCC0 ((zl_tcc0_t *)0x42002000u)
#define ZL_TCC1 ((zl_tcc0_t *)0x42002400u)
#define ZL_TCC2 ((zl_tcc0_t *)0x42002800u)
typedef struct {
  volatile uint32_t RESERVED_0[9];
  union {
    volatile uint32_t DEVICE_DESCADD;
    volatile uint32_t HOST_DESCADD;
  };
} zl_usb_t;

/* USB：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DEVICE_CTRLA@0x0(8 位)、HOST_CTRLA@0x0(8 位)、DEVICE_SYNCBUSY@0x2(8 位)、HOST_SYNCBUSY@0x2(8 位)、DEVICE_QOSCTRL@0x3(8 位)、HOST_QOSCTRL@0x3(8 位)、DEVICE_CTRLB@0x8(16 位)、HOST_CTRLB@0x8(16 位)、DEVICE_DADD@0xA(8 位)、HOST_HSOFC@0xA(8 位)、DEVICE_STATUS@0xC(8 位)、HOST_STATUS@0xC(8 位)、DEVICE_FSMSTATUS@0xD(8 位)、HOST_FSMSTATUS@0xD(8 位)、DEVICE_FNUM@0x10(16 位)、HOST_FNUM@0x10(16 位)、HOST_FLENHIGH@0x12(8 位)、DEVICE_INTENCLR@0x14(16 位)、HOST_INTENCLR@0x14(16 位)、DEVICE_INTENSET@0x18(16 位)、HOST_INTENSET@0x18(16 位)、DEVICE_INTFLAG@0x1C(16 位)、HOST_INTFLAG@0x1C(16 位)、DEVICE_EPINTSMRY@0x20(16 位)、HOST_PINTSMRY@0x20(16 位)、DEVICE_PADCAL@0x28(16 位)、HOST_PADCAL@0x28(16 位)、DEVICE_EPCFG0@0x100(8 位)、HOST_PCFG0@0x100(8 位)、HOST_BINTERVAL0@0x103(8 位)、DEVICE_EPSTATUSCLR0@0x104(8 位)、HOST_PSTATUSCLR0@0x104(8 位)、DEVICE_EPSTATUSSET0@0x105(8 位)、HOST_PSTATUSSET0@0x105(8 位)、DEVICE_EPSTATUS0@0x106(8 位)、HOST_PSTATUS0@0x106(8 位)、DEVICE_EPINTFLAG0@0x107(8 位)、HOST_PINTFLAG0@0x107(8 位)、DEVICE_EPINTENCLR0@0x108(8 位)、HOST_PINTENCLR0@0x108(8 位)、DEVICE_EPINTENSET0@0x109(8 位)、HOST_PINTENSET0@0x109(8 位)、DEVICE_EPCFG1@0x120(8 位)、HOST_PCFG1@0x120(8 位)、HOST_BINTERVAL1@0x123(8 位)、DEVICE_EPSTATUSCLR1@0x124(8 位)、HOST_PSTATUSCLR1@0x124(8 位)、DEVICE_EPSTATUSSET1@0x125(8 位)、HOST_PSTATUSSET1@0x125(8 位)、DEVICE_EPSTATUS1@0x126(8 位)、HOST_PSTATUS1@0x126(8 位)、DEVICE_EPINTFLAG1@0x127(8 位)、HOST_PINTFLAG1@0x127(8 位)、DEVICE_EPINTENCLR1@0x128(8 位)、HOST_PINTENCLR1@0x128(8 位)、DEVICE_EPINTENSET1@0x129(8 位)、HOST_PINTENSET1@0x129(8 位)、DEVICE_EPCFG2@0x140(8 位)、HOST_PCFG2@0x140(8 位)、HOST_BINTERVAL2@0x143(8 位)、DEVICE_EPSTATUSCLR2@0x144(8 位)、HOST_PSTATUSCLR2@0x144(8 位)、DEVICE_EPSTATUSSET2@0x145(8 位)、HOST_PSTATUSSET2@0x145(8 位)、DEVICE_EPSTATUS2@0x146(8 位)、HOST_PSTATUS2@0x146(8 位)、DEVICE_EPINTFLAG2@0x147(8 位)、HOST_PINTFLAG2@0x147(8 位)、DEVICE_EPINTENCLR2@0x148(8 位)、HOST_PINTENCLR2@0x148(8 位)、DEVICE_EPINTENSET2@0x149(8 位)、HOST_PINTENSET2@0x149(8 位)、DEVICE_EPCFG3@0x160(8 位)、HOST_PCFG3@0x160(8 位)、HOST_BINTERVAL3@0x163(8 位)、DEVICE_EPSTATUSCLR3@0x164(8 位)、HOST_PSTATUSCLR3@0x164(8 位)、DEVICE_EPSTATUSSET3@0x165(8 位)、HOST_PSTATUSSET3@0x165(8 位)、DEVICE_EPSTATUS3@0x166(8 位)、HOST_PSTATUS3@0x166(8 位)、DEVICE_EPINTFLAG3@0x167(8 位)、HOST_PINTFLAG3@0x167(8 位)、DEVICE_EPINTENCLR3@0x168(8 位)、HOST_PINTENCLR3@0x168(8 位)、DEVICE_EPINTENSET3@0x169(8 位)、HOST_PINTENSET3@0x169(8 位)、DEVICE_EPCFG4@0x180(8 位)、HOST_PCFG4@0x180(8 位)、HOST_BINTERVAL4@0x183(8 位)、DEVICE_EPSTATUSCLR4@0x184(8 位)、HOST_PSTATUSCLR4@0x184(8 位)、DEVICE_EPSTATUSSET4@0x185(8 位)、HOST_PSTATUSSET4@0x185(8 位)、DEVICE_EPSTATUS4@0x186(8 位)、HOST_PSTATUS4@0x186(8 位)、DEVICE_EPINTFLAG4@0x187(8 位)、HOST_PINTFLAG4@0x187(8 位)、DEVICE_EPINTENCLR4@0x188(8 位)、HOST_PINTENCLR4@0x188(8 位)、DEVICE_EPINTENSET4@0x189(8 位)、HOST_PINTENSET4@0x189(8 位)、DEVICE_EPCFG5@0x1A0(8 位)、HOST_PCFG5@0x1A0(8 位)、HOST_BINTERVAL5@0x1A3(8 位)、DEVICE_EPSTATUSCLR5@0x1A4(8 位)、HOST_PSTATUSCLR5@0x1A4(8 位)、DEVICE_EPSTATUSSET5@0x1A5(8 位)、HOST_PSTATUSSET5@0x1A5(8 位)、DEVICE_EPSTATUS5@0x1A6(8 位)、HOST_PSTATUS5@0x1A6(8 位)、DEVICE_EPINTFLAG5@0x1A7(8 位)、HOST_PINTFLAG5@0x1A7(8 位)、DEVICE_EPINTENCLR5@0x1A8(8 位)、HOST_PINTENCLR5@0x1A8(8 位)、DEVICE_EPINTENSET5@0x1A9(8 位)、HOST_PINTENSET5@0x1A9(8 位)、DEVICE_EPCFG6@0x1C0(8 位)、HOST_PCFG6@0x1C0(8 位)、HOST_BINTERVAL6@0x1C3(8 位)、DEVICE_EPSTATUSCLR6@0x1C4(8 位)、HOST_PSTATUSCLR6@0x1C4(8 位)、DEVICE_EPSTATUSSET6@0x1C5(8 位)、HOST_PSTATUSSET6@0x1C5(8 位)、DEVICE_EPSTATUS6@0x1C6(8 位)、HOST_PSTATUS6@0x1C6(8 位)、DEVICE_EPINTFLAG6@0x1C7(8 位)、HOST_PINTFLAG6@0x1C7(8 位)、DEVICE_EPINTENCLR6@0x1C8(8 位)、HOST_PINTENCLR6@0x1C8(8 位)、DEVICE_EPINTENSET6@0x1C9(8 位)、HOST_PINTENSET6@0x1C9(8 位)、DEVICE_EPCFG7@0x1E0(8 位)、HOST_PCFG7@0x1E0(8 位)、HOST_BINTERVAL7@0x1E3(8 位)、DEVICE_EPSTATUSCLR7@0x1E4(8 位)、HOST_PSTATUSCLR7@0x1E4(8 位)、DEVICE_EPSTATUSSET7@0x1E5(8 位)、HOST_PSTATUSSET7@0x1E5(8 位)、DEVICE_EPSTATUS7@0x1E6(8 位)、HOST_PSTATUS7@0x1E6(8 位)、DEVICE_EPINTFLAG7@0x1E7(8 位)、HOST_PINTFLAG7@0x1E7(8 位)、DEVICE_EPINTENCLR7@0x1E8(8 位)、HOST_PINTENCLR7@0x1E8(8 位)、DEVICE_EPINTENSET7@0x1E9(8 位)、HOST_PINTENSET7@0x1E9(8 位)
 */
#define ZL_USB ((zl_usb_t *)0x41005000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_wdt_t;

/* WDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、CONFIG@0x1(8 位)、EWCTRL@0x2(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STATUS@0x7(8 位)、CLEAR@0x8(8 位)
 */
#define ZL_WDT ((zl_wdt_t *)0x40001000u)

#endif /* ZL_CHIP_REGISTERS_H */
