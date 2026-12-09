/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：nrf51（CPU CM0，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[30];
  volatile uint32_t TASKS_CONSTLAT;
  volatile uint32_t TASKS_LOWPWR;
  volatile uint32_t RESERVED_80[34];
  volatile uint32_t EVENTS_POFWARN;
  volatile uint32_t RESERVED_10C[126];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[61];
  volatile uint32_t RESETREAS;
  volatile uint32_t RESERVED_404[9];
  volatile uint32_t RAMSTATUS;
  volatile uint32_t RESERVED_42C[53];
  volatile uint32_t SYSTEMOFF;
  volatile uint32_t RESERVED_504[3];
  volatile uint32_t POFCON;
  volatile uint32_t RESERVED_514[2];
  volatile uint32_t GPREGRET;
  volatile uint32_t RESERVED_520;
  volatile uint32_t RAMON;
  volatile uint32_t RESERVED_528[7];
  volatile uint32_t RESET;
  volatile uint32_t RESERVED_548[3];
  volatile uint32_t RAMONB;
  volatile uint32_t RESERVED_558[8];
  volatile uint32_t DCDCEN;
  volatile uint32_t RESERVED_57C[291];
  volatile uint32_t DCDCFORCE;
} zl_power_t;

#define ZL_POWER ((zl_power_t *)0x40000000u)
typedef struct {
  volatile uint32_t TASKS_HFCLKSTART;
  volatile uint32_t TASKS_HFCLKSTOP;
  volatile uint32_t TASKS_LFCLKSTART;
  volatile uint32_t TASKS_LFCLKSTOP;
  volatile uint32_t TASKS_CAL;
  volatile uint32_t TASKS_CTSTART;
  volatile uint32_t TASKS_CTSTOP;
  volatile uint32_t RESERVED_1C[57];
  volatile uint32_t EVENTS_HFCLKSTARTED;
  volatile uint32_t EVENTS_LFCLKSTARTED;
  volatile uint32_t RESERVED_108;
  volatile uint32_t EVENTS_DONE;
  volatile uint32_t EVENTS_CTTO;
  volatile uint32_t RESERVED_114[124];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[63];
  volatile uint32_t HFCLKRUN;
  volatile uint32_t HFCLKSTAT;
  volatile uint32_t RESERVED_410;
  volatile uint32_t LFCLKRUN;
  volatile uint32_t LFCLKSTAT;
  volatile uint32_t LFCLKSRCCOPY;
  volatile uint32_t RESERVED_420[62];
  volatile uint32_t LFCLKSRC;
  volatile uint32_t RESERVED_51C[7];
  volatile uint32_t CTIV;
  volatile uint32_t RESERVED_53C[5];
  volatile uint32_t XTALFREQ;
} zl_clock_t;

#define ZL_CLOCK ((zl_clock_t *)0x40000000u)
typedef struct {
  volatile uint32_t RESERVED_0[330];
  volatile uint32_t PERR0;
  volatile uint32_t RLENR0;
  volatile uint32_t RESERVED_530[52];
  volatile uint32_t PROTENSET0;
  volatile uint32_t PROTENSET1;
  volatile uint32_t DISABLEINDEBUG;
  volatile uint32_t PROTBLOCKSIZE;
} zl_mpu_t;

#define ZL_MPU ((zl_mpu_t *)0x40000000u)
typedef struct {
  volatile uint32_t TASKS_TXEN;
  volatile uint32_t TASKS_RXEN;
  volatile uint32_t TASKS_START;
  volatile uint32_t TASKS_STOP;
  volatile uint32_t TASKS_DISABLE;
  volatile uint32_t TASKS_RSSISTART;
  volatile uint32_t TASKS_RSSISTOP;
  volatile uint32_t TASKS_BCSTART;
  volatile uint32_t TASKS_BCSTOP;
  volatile uint32_t RESERVED_24[55];
  volatile uint32_t EVENTS_READY;
  volatile uint32_t EVENTS_ADDRESS;
  volatile uint32_t EVENTS_PAYLOAD;
  volatile uint32_t EVENTS_END;
  volatile uint32_t EVENTS_DISABLED;
  volatile uint32_t EVENTS_DEVMATCH;
  volatile uint32_t EVENTS_DEVMISS;
  volatile uint32_t EVENTS_RSSIEND;
  volatile uint32_t RESERVED_120[2];
  volatile uint32_t EVENTS_BCMATCH;
  volatile uint32_t RESERVED_12C[53];
  volatile uint32_t SHORTS;
  volatile uint32_t RESERVED_204[64];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[61];
  volatile uint32_t CRCSTATUS;
  volatile uint32_t RESERVED_404;
  volatile uint32_t RXMATCH;
  volatile uint32_t RXCRC;
  volatile uint32_t DAI;
  volatile uint32_t RESERVED_414[60];
  volatile uint32_t PACKETPTR;
  volatile uint32_t FREQUENCY;
  volatile uint32_t TXPOWER;
  volatile uint32_t MODE;
  volatile uint32_t PCNF0;
  volatile uint32_t PCNF1;
  volatile uint32_t BASE0;
  volatile uint32_t BASE1;
  volatile uint32_t PREFIX0;
  volatile uint32_t PREFIX1;
  volatile uint32_t TXADDRESS;
  volatile uint32_t RXADDRESSES;
  volatile uint32_t CRCCNF;
  volatile uint32_t CRCPOLY;
  volatile uint32_t CRCINIT;
  volatile uint32_t TEST;
  volatile uint32_t TIFS;
  volatile uint32_t RSSISAMPLE;
  volatile uint32_t RESERVED_54C;
  volatile uint32_t STATE;
  volatile uint32_t DATAWHITEIV;
  volatile uint32_t RESERVED_558[2];
  volatile uint32_t BCC;
  volatile uint32_t RESERVED_564[39];
  volatile uint32_t DAB_0_;
  volatile uint32_t DAB_1_;
  volatile uint32_t DAB_2_;
  volatile uint32_t DAB_3_;
  volatile uint32_t DAB_4_;
  volatile uint32_t DAB_5_;
  volatile uint32_t DAB_6_;
  volatile uint32_t DAB_7_;
  volatile uint32_t DAP_0_;
  volatile uint32_t DAP_1_;
  volatile uint32_t DAP_2_;
  volatile uint32_t DAP_3_;
  volatile uint32_t DAP_4_;
  volatile uint32_t DAP_5_;
  volatile uint32_t DAP_6_;
  volatile uint32_t DAP_7_;
  volatile uint32_t DACNF;
  volatile uint32_t RESERVED_644[56];
  volatile uint32_t OVERRIDE0;
  volatile uint32_t OVERRIDE1;
  volatile uint32_t OVERRIDE2;
  volatile uint32_t OVERRIDE3;
  volatile uint32_t OVERRIDE4;
  volatile uint32_t RESERVED_738[561];
  volatile uint32_t POWER;
} zl_radio_t;

#define ZL_RADIO ((zl_radio_t *)0x40001000u)
typedef struct {
  volatile uint32_t TASKS_STARTRX;
  volatile uint32_t TASKS_STOPRX;
  volatile uint32_t TASKS_STARTTX;
  volatile uint32_t TASKS_STOPTX;
  volatile uint32_t RESERVED_10[3];
  volatile uint32_t TASKS_SUSPEND;
  volatile uint32_t RESERVED_20[56];
  volatile uint32_t EVENTS_CTS;
  volatile uint32_t EVENTS_NCTS;
  volatile uint32_t EVENTS_RXDRDY;
  volatile uint32_t RESERVED_10C[4];
  volatile uint32_t EVENTS_TXDRDY;
  volatile uint32_t RESERVED_120;
  volatile uint32_t EVENTS_ERROR;
  volatile uint32_t RESERVED_128[7];
  volatile uint32_t EVENTS_RXTO;
  volatile uint32_t RESERVED_148[46];
  volatile uint32_t SHORTS;
  volatile uint32_t RESERVED_204[64];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[93];
  volatile uint32_t ERRORSRC;
  volatile uint32_t RESERVED_484[31];
  volatile uint32_t ENABLE;
  volatile uint32_t RESERVED_504;
  volatile uint32_t PSELRTS;
  volatile uint32_t PSELTXD;
  volatile uint32_t PSELCTS;
  volatile uint32_t PSELRXD;
  volatile uint32_t RXD;
  volatile uint32_t TXD;
  volatile uint32_t RESERVED_520;
  volatile uint32_t BAUDRATE;
  volatile uint32_t RESERVED_528[17];
  volatile uint32_t CONFIG;
  volatile uint32_t RESERVED_570[675];
  volatile uint32_t POWER;
} zl_uart0_t;

#define ZL_UART0 ((zl_uart0_t *)0x40002000u)
typedef struct {
  volatile uint32_t RESERVED_0[66];
  volatile uint32_t EVENTS_READY;
  volatile uint32_t RESERVED_10C[126];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[125];
  volatile uint32_t ENABLE;
  volatile uint32_t RESERVED_504;
  volatile uint32_t PSELSCK;
  volatile uint32_t PSELMOSI;
  volatile uint32_t PSELMISO;
  volatile uint32_t RESERVED_514;
  volatile uint32_t RXD;
  volatile uint32_t TXD;
  volatile uint32_t RESERVED_520;
  volatile uint32_t FREQUENCY;
  volatile uint32_t RESERVED_528[11];
  volatile uint32_t CONFIG;
  volatile uint32_t RESERVED_558[681];
  volatile uint32_t POWER;
} zl_spi0_t;

#define ZL_SPI0 ((zl_spi0_t *)0x40003000u)
typedef struct {
  volatile uint32_t TASKS_STARTRX;
  volatile uint32_t RESERVED_4;
  volatile uint32_t TASKS_STARTTX;
  volatile uint32_t RESERVED_C[2];
  volatile uint32_t TASKS_STOP;
  volatile uint32_t RESERVED_18;
  volatile uint32_t TASKS_SUSPEND;
  volatile uint32_t TASKS_RESUME;
  volatile uint32_t RESERVED_24[56];
  volatile uint32_t EVENTS_STOPPED;
  volatile uint32_t EVENTS_RXDREADY;
  volatile uint32_t RESERVED_10C[4];
  volatile uint32_t EVENTS_TXDSENT;
  volatile uint32_t RESERVED_120;
  volatile uint32_t EVENTS_ERROR;
  volatile uint32_t RESERVED_128[4];
  volatile uint32_t EVENTS_BB;
  volatile uint32_t RESERVED_13C[3];
  volatile uint32_t EVENTS_SUSPENDED;
  volatile uint32_t RESERVED_14C[45];
  volatile uint32_t SHORTS;
  volatile uint32_t RESERVED_204[64];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[110];
  volatile uint32_t ERRORSRC;
  volatile uint32_t RESERVED_4C8[14];
  volatile uint32_t ENABLE;
  volatile uint32_t RESERVED_504;
  volatile uint32_t PSELSCL;
  volatile uint32_t PSELSDA;
  volatile uint32_t RESERVED_510[2];
  volatile uint32_t RXD;
  volatile uint32_t TXD;
  volatile uint32_t RESERVED_520;
  volatile uint32_t FREQUENCY;
  volatile uint32_t RESERVED_528[24];
  volatile uint32_t ADDRESS;
  volatile uint32_t RESERVED_58C[668];
  volatile uint32_t POWER;
} zl_twi0_t;

#define ZL_TWI0 ((zl_twi0_t *)0x40003000u)
#define ZL_SPI1 ((zl_spi0_t *)0x40004000u)
#define ZL_TWI1 ((zl_twi0_t *)0x40004000u)
typedef struct {
  volatile uint32_t RESERVED_0[9];
  volatile uint32_t TASKS_ACQUIRE;
  volatile uint32_t TASKS_RELEASE;
  volatile uint32_t RESERVED_2C[54];
  volatile uint32_t EVENTS_END;
  volatile uint32_t RESERVED_108[2];
  volatile uint32_t EVENTS_ENDRX;
  volatile uint32_t RESERVED_114[5];
  volatile uint32_t EVENTS_ACQUIRED;
  volatile uint32_t RESERVED_12C[53];
  volatile uint32_t SHORTS;
  volatile uint32_t RESERVED_204[64];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[61];
  volatile uint32_t SEMSTAT;
  volatile uint32_t RESERVED_404[15];
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_444[47];
  volatile uint32_t ENABLE;
  volatile uint32_t RESERVED_504;
  volatile uint32_t PSELSCK;
  volatile uint32_t PSELMISO;
  volatile uint32_t PSELMOSI;
  volatile uint32_t PSELCSN;
  volatile uint32_t RESERVED_518[7];
  volatile uint32_t RXDPTR;
  volatile uint32_t MAXRX;
  volatile uint32_t AMOUNTRX;
  volatile uint32_t RESERVED_540;
  volatile uint32_t TXDPTR;
  volatile uint32_t MAXTX;
  volatile uint32_t AMOUNTTX;
  volatile uint32_t RESERVED_550;
  volatile uint32_t CONFIG;
  volatile uint32_t RESERVED_558;
  volatile uint32_t DEF;
  volatile uint32_t RESERVED_560[24];
  volatile uint32_t ORC;
  volatile uint32_t RESERVED_5C4[654];
  volatile uint32_t POWER;
} zl_spis1_t;

#define ZL_SPIS1 ((zl_spis1_t *)0x40004000u)
typedef struct {
  volatile uint32_t TASKS_OUT_0_;
  volatile uint32_t TASKS_OUT_1_;
  volatile uint32_t TASKS_OUT_2_;
  volatile uint32_t TASKS_OUT_3_;
  volatile uint32_t RESERVED_10[60];
  volatile uint32_t EVENTS_IN_0_;
  volatile uint32_t EVENTS_IN_1_;
  volatile uint32_t EVENTS_IN_2_;
  volatile uint32_t EVENTS_IN_3_;
  volatile uint32_t RESERVED_110[27];
  volatile uint32_t EVENTS_PORT;
  volatile uint32_t RESERVED_180[97];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[129];
  volatile uint32_t CONFIG_0_;
  volatile uint32_t CONFIG_1_;
  volatile uint32_t CONFIG_2_;
  volatile uint32_t CONFIG_3_;
  volatile uint32_t RESERVED_520[695];
  volatile uint32_t POWER;
} zl_gpiote_t;

#define ZL_GPIOTE ((zl_gpiote_t *)0x40006000u)
typedef struct {
  volatile uint32_t TASKS_START;
  volatile uint32_t TASKS_STOP;
  volatile uint32_t RESERVED_8[62];
  volatile uint32_t EVENTS_END;
  volatile uint32_t RESERVED_104[128];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[61];
  volatile uint32_t BUSY;
  volatile uint32_t RESERVED_404[63];
  volatile uint32_t ENABLE;
  volatile uint32_t CONFIG;
  volatile uint32_t RESULT;
  volatile uint32_t RESERVED_50C[700];
  volatile uint32_t POWER;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x40007000u)
typedef struct {
  volatile uint32_t TASKS_START;
  volatile uint32_t TASKS_STOP;
  volatile uint32_t TASKS_COUNT;
  volatile uint32_t TASKS_CLEAR;
  volatile uint32_t TASKS_SHUTDOWN;
  volatile uint32_t RESERVED_14[11];
  volatile uint32_t TASKS_CAPTURE_0_;
  volatile uint32_t TASKS_CAPTURE_1_;
  volatile uint32_t TASKS_CAPTURE_2_;
  volatile uint32_t TASKS_CAPTURE_3_;
  volatile uint32_t RESERVED_50[60];
  volatile uint32_t EVENTS_COMPARE_0_;
  volatile uint32_t EVENTS_COMPARE_1_;
  volatile uint32_t EVENTS_COMPARE_2_;
  volatile uint32_t EVENTS_COMPARE_3_;
  volatile uint32_t RESERVED_150[44];
  volatile uint32_t SHORTS;
  volatile uint32_t RESERVED_204[64];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[126];
  volatile uint32_t MODE;
  volatile uint32_t BITMODE;
  volatile uint32_t RESERVED_50C;
  volatile uint32_t PRESCALER;
  volatile uint32_t RESERVED_514[11];
  volatile uint32_t CC_0_;
  volatile uint32_t CC_1_;
  volatile uint32_t CC_2_;
  volatile uint32_t CC_3_;
  volatile uint32_t RESERVED_550[683];
  volatile uint32_t POWER;
} zl_timer0_t;

#define ZL_TIMER0 ((zl_timer0_t *)0x40008000u)
#define ZL_TIMER1 ((zl_timer0_t *)0x40009000u)
#define ZL_TIMER2 ((zl_timer0_t *)0x4000A000u)
typedef struct {
  volatile uint32_t TASKS_START;
  volatile uint32_t TASKS_STOP;
  volatile uint32_t TASKS_CLEAR;
  volatile uint32_t TASKS_TRIGOVRFLW;
  volatile uint32_t RESERVED_10[60];
  volatile uint32_t EVENTS_TICK;
  volatile uint32_t EVENTS_OVRFLW;
  volatile uint32_t RESERVED_108[14];
  volatile uint32_t EVENTS_COMPARE_0_;
  volatile uint32_t EVENTS_COMPARE_1_;
  volatile uint32_t EVENTS_COMPARE_2_;
  volatile uint32_t EVENTS_COMPARE_3_;
  volatile uint32_t RESERVED_150[109];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[13];
  volatile uint32_t EVTEN;
  volatile uint32_t EVTENSET;
  volatile uint32_t EVTENCLR;
  volatile uint32_t RESERVED_34C[110];
  volatile uint32_t COUNTER;
  volatile uint32_t PRESCALER;
  volatile uint32_t RESERVED_50C[13];
  volatile uint32_t CC_0_;
  volatile uint32_t CC_1_;
  volatile uint32_t CC_2_;
  volatile uint32_t CC_3_;
  volatile uint32_t RESERVED_550[683];
  volatile uint32_t POWER;
} zl_rtc0_t;

#define ZL_RTC0 ((zl_rtc0_t *)0x4000B000u)
typedef struct {
  volatile uint32_t TASKS_START;
  volatile uint32_t TASKS_STOP;
  volatile uint32_t RESERVED_8[62];
  volatile uint32_t EVENTS_DATARDY;
  volatile uint32_t RESERVED_104[128];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[127];
  volatile uint32_t TEMP;
  volatile uint32_t RESERVED_50C[700];
  volatile uint32_t POWER;
} zl_temp_t;

#define ZL_TEMP ((zl_temp_t *)0x4000C000u)
typedef struct {
  volatile uint32_t TASKS_START;
  volatile uint32_t TASKS_STOP;
  volatile uint32_t RESERVED_8[62];
  volatile uint32_t EVENTS_VALRDY;
  volatile uint32_t RESERVED_104[63];
  volatile uint32_t SHORTS;
  volatile uint32_t RESERVED_204[64];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[126];
  volatile uint32_t CONFIG;
  volatile uint32_t VALUE;
  volatile uint32_t RESERVED_50C[700];
  volatile uint32_t POWER;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x4000D000u)
typedef struct {
  volatile uint32_t TASKS_STARTECB;
  volatile uint32_t TASKS_STOPECB;
  volatile uint32_t RESERVED_8[62];
  volatile uint32_t EVENTS_ENDECB;
  volatile uint32_t EVENTS_ERRORECB;
  volatile uint32_t RESERVED_108[127];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[126];
  volatile uint32_t ECBDATAPTR;
  volatile uint32_t RESERVED_508[701];
  volatile uint32_t POWER;
} zl_ecb_t;

#define ZL_ECB ((zl_ecb_t *)0x4000E000u)
typedef struct {
  volatile uint32_t TASKS_START;
  volatile uint32_t RESERVED_4;
  volatile uint32_t TASKS_STOP;
  volatile uint32_t RESERVED_C[61];
  volatile uint32_t EVENTS_END;
  volatile uint32_t EVENTS_RESOLVED;
  volatile uint32_t EVENTS_NOTRESOLVED;
  volatile uint32_t RESERVED_10C[126];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[61];
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_404[63];
  volatile uint32_t ENABLE;
  volatile uint32_t NIRK;
  volatile uint32_t IRKPTR;
  volatile uint32_t RESERVED_50C;
  volatile uint32_t ADDRPTR;
  volatile uint32_t SCRATCHPTR;
  volatile uint32_t RESERVED_518[697];
  volatile uint32_t POWER;
} zl_aar_t;

#define ZL_AAR ((zl_aar_t *)0x4000F000u)
typedef struct {
  volatile uint32_t TASKS_KSGEN;
  volatile uint32_t TASKS_CRYPT;
  volatile uint32_t TASKS_STOP;
  volatile uint32_t RESERVED_C[61];
  volatile uint32_t EVENTS_ENDKSGEN;
  volatile uint32_t EVENTS_ENDCRYPT;
  volatile uint32_t EVENTS_ERROR;
  volatile uint32_t RESERVED_10C[61];
  volatile uint32_t SHORTS;
  volatile uint32_t RESERVED_204[64];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[61];
  volatile uint32_t MICSTATUS;
  volatile uint32_t RESERVED_404[63];
  volatile uint32_t ENABLE;
  volatile uint32_t MODE;
  volatile uint32_t CNFPTR;
  volatile uint32_t INPTR;
  volatile uint32_t OUTPTR;
  volatile uint32_t SCRATCHPTR;
  volatile uint32_t RESERVED_518[697];
  volatile uint32_t POWER;
} zl_ccm_t;

#define ZL_CCM ((zl_ccm_t *)0x4000F000u)
typedef struct {
  volatile uint32_t TASKS_START;
  volatile uint32_t RESERVED_4[63];
  volatile uint32_t EVENTS_TIMEOUT;
  volatile uint32_t RESERVED_104[128];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[61];
  volatile uint32_t RUNSTATUS;
  volatile uint32_t REQSTATUS;
  volatile uint32_t RESERVED_408[63];
  volatile uint32_t CRV;
  volatile uint32_t RREN;
  volatile uint32_t CONFIG;
  volatile uint32_t RESERVED_510[60];
  volatile uint32_t RR_0_;
  volatile uint32_t RR_1_;
  volatile uint32_t RR_2_;
  volatile uint32_t RR_3_;
  volatile uint32_t RR_4_;
  volatile uint32_t RR_5_;
  volatile uint32_t RR_6_;
  volatile uint32_t RR_7_;
  volatile uint32_t RESERVED_620[631];
  volatile uint32_t POWER;
} zl_wdt_t;

#define ZL_WDT ((zl_wdt_t *)0x40010000u)
#define ZL_RTC1 ((zl_rtc0_t *)0x40011000u)
typedef struct {
  volatile uint32_t TASKS_START;
  volatile uint32_t TASKS_STOP;
  volatile uint32_t TASKS_READCLRACC;
  volatile uint32_t RESERVED_C[61];
  volatile uint32_t EVENTS_SAMPLERDY;
  volatile uint32_t EVENTS_REPORTRDY;
  volatile uint32_t EVENTS_ACCOF;
  volatile uint32_t RESERVED_10C[61];
  volatile uint32_t SHORTS;
  volatile uint32_t RESERVED_204[64];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[125];
  volatile uint32_t ENABLE;
  volatile uint32_t LEDPOL;
  volatile uint32_t SAMPLEPER;
  volatile uint32_t SAMPLE;
  volatile uint32_t REPORTPER;
  volatile uint32_t ACC;
  volatile uint32_t ACCREAD;
  volatile uint32_t PSELLED;
  volatile uint32_t PSELA;
  volatile uint32_t PSELB;
  volatile uint32_t DBFEN;
  volatile uint32_t RESERVED_52C[5];
  volatile uint32_t LEDPRE;
  volatile uint32_t ACCDBL;
  volatile uint32_t ACCDBLREAD;
  volatile uint32_t RESERVED_54C[684];
  volatile uint32_t POWER;
} zl_qdec_t;

#define ZL_QDEC ((zl_qdec_t *)0x40012000u)
typedef struct {
  volatile uint32_t TASKS_START;
  volatile uint32_t TASKS_STOP;
  volatile uint32_t TASKS_SAMPLE;
  volatile uint32_t RESERVED_C[61];
  volatile uint32_t EVENTS_READY;
  volatile uint32_t EVENTS_DOWN;
  volatile uint32_t EVENTS_UP;
  volatile uint32_t EVENTS_CROSS;
  volatile uint32_t RESERVED_110[60];
  volatile uint32_t SHORTS;
  volatile uint32_t RESERVED_204[64];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_30C[61];
  volatile uint32_t RESULT;
  volatile uint32_t RESERVED_404[63];
  volatile uint32_t ENABLE;
  volatile uint32_t PSEL;
  volatile uint32_t REFSEL;
  volatile uint32_t EXTREFSEL;
  volatile uint32_t RESERVED_510[4];
  volatile uint32_t ANADETECT;
  volatile uint32_t RESERVED_524[694];
  volatile uint32_t POWER;
} zl_lpcomp_t;

#define ZL_LPCOMP ((zl_lpcomp_t *)0x40013000u)
typedef struct {
  volatile uint32_t UNUSED;
} zl_swi_t;

#define ZL_SWI ((zl_swi_t *)0x40014000u)
typedef struct {
  volatile uint32_t RESERVED_0[256];
  volatile uint32_t READY;
  volatile uint32_t RESERVED_404[64];
  volatile uint32_t CONFIG;
  union {
    volatile uint32_t ERASEPAGE;
    volatile uint32_t ERASEPCR1;
  };
  volatile uint32_t ERASEALL;
  volatile uint32_t ERASEPCR0;
  volatile uint32_t ERASEUICR;
} zl_nvmc_t;

#define ZL_NVMC ((zl_nvmc_t *)0x4001E000u)
typedef struct {
  volatile uint32_t TASKS_CHG_0_EN;
  volatile uint32_t TASKS_CHG_0_DIS;
  volatile uint32_t TASKS_CHG_1_EN;
  volatile uint32_t TASKS_CHG_1_DIS;
  volatile uint32_t TASKS_CHG_2_EN;
  volatile uint32_t TASKS_CHG_2_DIS;
  volatile uint32_t TASKS_CHG_3_EN;
  volatile uint32_t TASKS_CHG_3_DIS;
  volatile uint32_t RESERVED_20[312];
  volatile uint32_t CHEN;
  volatile uint32_t CHENSET;
  volatile uint32_t CHENCLR;
  volatile uint32_t RESERVED_50C;
  volatile uint32_t CH_0_EEP;
  volatile uint32_t CH_0_TEP;
  volatile uint32_t CH_1_EEP;
  volatile uint32_t CH_1_TEP;
  volatile uint32_t CH_2_EEP;
  volatile uint32_t CH_2_TEP;
  volatile uint32_t CH_3_EEP;
  volatile uint32_t CH_3_TEP;
  volatile uint32_t CH_4_EEP;
  volatile uint32_t CH_4_TEP;
  volatile uint32_t CH_5_EEP;
  volatile uint32_t CH_5_TEP;
  volatile uint32_t CH_6_EEP;
  volatile uint32_t CH_6_TEP;
  volatile uint32_t CH_7_EEP;
  volatile uint32_t CH_7_TEP;
  volatile uint32_t CH_8_EEP;
  volatile uint32_t CH_8_TEP;
  volatile uint32_t CH_9_EEP;
  volatile uint32_t CH_9_TEP;
  volatile uint32_t CH_10_EEP;
  volatile uint32_t CH_10_TEP;
  volatile uint32_t CH_11_EEP;
  volatile uint32_t CH_11_TEP;
  volatile uint32_t CH_12_EEP;
  volatile uint32_t CH_12_TEP;
  volatile uint32_t CH_13_EEP;
  volatile uint32_t CH_13_TEP;
  volatile uint32_t CH_14_EEP;
  volatile uint32_t CH_14_TEP;
  volatile uint32_t CH_15_EEP;
  volatile uint32_t CH_15_TEP;
  volatile uint32_t RESERVED_590[156];
  volatile uint32_t CHG_0_;
  volatile uint32_t CHG_1_;
  volatile uint32_t CHG_2_;
  volatile uint32_t CHG_3_;
} zl_ppi_t;

#define ZL_PPI ((zl_ppi_t *)0x4001F000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t CODEPAGESIZE;
  volatile uint32_t CODESIZE;
  volatile uint32_t RESERVED_18[4];
  volatile uint32_t CLENR0;
  volatile uint32_t PPFC;
  volatile uint32_t RESERVED_30;
  volatile uint32_t NUMRAMBLOCK;
  union {
    volatile uint32_t SIZERAMBLOCKS;
    volatile uint32_t SIZERAMBLOCK_0_;
  };
  volatile uint32_t SIZERAMBLOCK_1_;
  volatile uint32_t SIZERAMBLOCK_2_;
  volatile uint32_t SIZERAMBLOCK_3_;
  volatile uint32_t RESERVED_48[5];
  volatile uint32_t CONFIGID;
  volatile uint32_t DEVICEID_0_;
  volatile uint32_t DEVICEID_1_;
  volatile uint32_t RESERVED_68[6];
  volatile uint32_t ER_0_;
  volatile uint32_t ER_1_;
  volatile uint32_t ER_2_;
  volatile uint32_t ER_3_;
  volatile uint32_t IR_0_;
  volatile uint32_t IR_1_;
  volatile uint32_t IR_2_;
  volatile uint32_t IR_3_;
  volatile uint32_t DEVICEADDRTYPE;
  volatile uint32_t DEVICEADDR_0_;
  volatile uint32_t DEVICEADDR_1_;
  volatile uint32_t OVERRIDEEN;
  volatile uint32_t NRF_1MBIT_0_;
  volatile uint32_t NRF_1MBIT_1_;
  volatile uint32_t NRF_1MBIT_2_;
  volatile uint32_t NRF_1MBIT_3_;
  volatile uint32_t NRF_1MBIT_4_;
  volatile uint32_t RESERVED_C4[10];
  volatile uint32_t BLE_1MBIT_0_;
  volatile uint32_t BLE_1MBIT_1_;
  volatile uint32_t BLE_1MBIT_2_;
  volatile uint32_t BLE_1MBIT_3_;
  volatile uint32_t BLE_1MBIT_4_;
} zl_ficr_t;

#define ZL_FICR ((zl_ficr_t *)0x10000000u)
typedef struct {
  volatile uint32_t CLENR0;
  volatile uint32_t RBPCONF;
  volatile uint32_t XTALFREQ;
  volatile uint32_t RESERVED_C;
  volatile uint32_t FWID;
  union {
    volatile uint32_t BOOTLOADERADDR;
    volatile uint32_t NRFFW_0_;
  };
  volatile uint32_t NRFFW_1_;
  volatile uint32_t NRFFW_2_;
  volatile uint32_t NRFFW_3_;
  volatile uint32_t NRFFW_4_;
  volatile uint32_t NRFFW_5_;
  volatile uint32_t NRFFW_6_;
  volatile uint32_t NRFFW_7_;
  volatile uint32_t NRFFW_8_;
  volatile uint32_t NRFFW_9_;
  volatile uint32_t NRFFW_10_;
  volatile uint32_t NRFFW_11_;
  volatile uint32_t NRFFW_12_;
  volatile uint32_t NRFFW_13_;
  volatile uint32_t NRFFW_14_;
  volatile uint32_t NRFHW_0_;
  volatile uint32_t NRFHW_1_;
  volatile uint32_t NRFHW_2_;
  volatile uint32_t NRFHW_3_;
  volatile uint32_t NRFHW_4_;
  volatile uint32_t NRFHW_5_;
  volatile uint32_t NRFHW_6_;
  volatile uint32_t NRFHW_7_;
  volatile uint32_t NRFHW_8_;
  volatile uint32_t NRFHW_9_;
  volatile uint32_t NRFHW_10_;
  volatile uint32_t NRFHW_11_;
  volatile uint32_t CUSTOMER_0_;
  volatile uint32_t CUSTOMER_1_;
  volatile uint32_t CUSTOMER_2_;
  volatile uint32_t CUSTOMER_3_;
  volatile uint32_t CUSTOMER_4_;
  volatile uint32_t CUSTOMER_5_;
  volatile uint32_t CUSTOMER_6_;
  volatile uint32_t CUSTOMER_7_;
  volatile uint32_t CUSTOMER_8_;
  volatile uint32_t CUSTOMER_9_;
  volatile uint32_t CUSTOMER_10_;
  volatile uint32_t CUSTOMER_11_;
  volatile uint32_t CUSTOMER_12_;
  volatile uint32_t CUSTOMER_13_;
  volatile uint32_t CUSTOMER_14_;
  volatile uint32_t CUSTOMER_15_;
  volatile uint32_t CUSTOMER_16_;
  volatile uint32_t CUSTOMER_17_;
  volatile uint32_t CUSTOMER_18_;
  volatile uint32_t CUSTOMER_19_;
  volatile uint32_t CUSTOMER_20_;
  volatile uint32_t CUSTOMER_21_;
  volatile uint32_t CUSTOMER_22_;
  volatile uint32_t CUSTOMER_23_;
  volatile uint32_t CUSTOMER_24_;
  volatile uint32_t CUSTOMER_25_;
  volatile uint32_t CUSTOMER_26_;
  volatile uint32_t CUSTOMER_27_;
  volatile uint32_t CUSTOMER_28_;
  volatile uint32_t CUSTOMER_29_;
  volatile uint32_t CUSTOMER_30_;
  volatile uint32_t CUSTOMER_31_;
} zl_uicr_t;

#define ZL_UICR ((zl_uicr_t *)0x10001000u)
typedef struct {
  volatile uint32_t RESERVED_0[321];
  volatile uint32_t OUT;
  volatile uint32_t OUTSET;
  volatile uint32_t OUTCLR;
  volatile uint32_t IN;
  volatile uint32_t DIR;
  volatile uint32_t DIRSET;
  volatile uint32_t DIRCLR;
  volatile uint32_t RESERVED_520[120];
  volatile uint32_t PIN_CNF_0_;
  volatile uint32_t PIN_CNF_1_;
  volatile uint32_t PIN_CNF_2_;
  volatile uint32_t PIN_CNF_3_;
  volatile uint32_t PIN_CNF_4_;
  volatile uint32_t PIN_CNF_5_;
  volatile uint32_t PIN_CNF_6_;
  volatile uint32_t PIN_CNF_7_;
  volatile uint32_t PIN_CNF_8_;
  volatile uint32_t PIN_CNF_9_;
  volatile uint32_t PIN_CNF_10_;
  volatile uint32_t PIN_CNF_11_;
  volatile uint32_t PIN_CNF_12_;
  volatile uint32_t PIN_CNF_13_;
  volatile uint32_t PIN_CNF_14_;
  volatile uint32_t PIN_CNF_15_;
  volatile uint32_t PIN_CNF_16_;
  volatile uint32_t PIN_CNF_17_;
  volatile uint32_t PIN_CNF_18_;
  volatile uint32_t PIN_CNF_19_;
  volatile uint32_t PIN_CNF_20_;
  volatile uint32_t PIN_CNF_21_;
  volatile uint32_t PIN_CNF_22_;
  volatile uint32_t PIN_CNF_23_;
  volatile uint32_t PIN_CNF_24_;
  volatile uint32_t PIN_CNF_25_;
  volatile uint32_t PIN_CNF_26_;
  volatile uint32_t PIN_CNF_27_;
  volatile uint32_t PIN_CNF_28_;
  volatile uint32_t PIN_CNF_29_;
  volatile uint32_t PIN_CNF_30_;
  volatile uint32_t PIN_CNF_31_;
} zl_gpio_t;

#define ZL_GPIO ((zl_gpio_t *)0x50000000u)

#endif /* ZL_CHIP_REGISTERS_H */
