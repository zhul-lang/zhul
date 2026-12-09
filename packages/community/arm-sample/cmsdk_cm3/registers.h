/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：CMSDK_CM3（CPU CM3，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t VALUE;
  volatile uint32_t RELOAD;
  union {
    volatile uint32_t INTSTATUS;
    volatile uint32_t INTCLEAR;
  };
} zl_timer0_t;

#define ZL_TIMER0 ((zl_timer0_t *)0x40000000u)
#define ZL_TIMER1 ((zl_timer0_t *)0x40001000u)
typedef struct {
  volatile uint32_t TIMER1LOAD;
  volatile uint32_t TIMER1VALUE;
  volatile uint32_t TIMER1CONTROL;
  volatile uint32_t TIMER1INTCLR;
  volatile uint32_t TIMER1RIS;
  volatile uint32_t TIMER1MIS;
  volatile uint32_t TIMER1BGLOAD;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t TIMER2LOAD;
  volatile uint32_t TIMER2VALUE;
  volatile uint32_t TIMER2CONTROL;
  volatile uint32_t TIMER2INTCLR;
  volatile uint32_t TIMER2RIS;
  volatile uint32_t TIMER2MIS;
  volatile uint32_t TIMER2BGLOAD;
} zl_dualtimer_t;

#define ZL_DUALTIMER ((zl_dualtimer_t *)0x40002000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t STATE;
  volatile uint32_t CTRL;
  union {
    volatile uint32_t INTSTATUS;
    volatile uint32_t INTCLEAR;
  };
  volatile uint32_t BAUDDIV;
} zl_uart0_t;

/* UART0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DATA@0x0(8 位)
 */
#define ZL_UART0 ((zl_uart0_t *)0x40004000u)
#define ZL_UART1 ((zl_uart0_t *)0x40005000u)
#define ZL_UART2 ((zl_uart0_t *)0x40006000u)
#define ZL_UART3 ((zl_uart0_t *)0x40007000u)
#define ZL_UART4 ((zl_uart0_t *)0x40009000u)
typedef struct {
  volatile uint32_t DATA;
  volatile uint32_t DATAOUT;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t OUTENSET;
  volatile uint32_t OUTENCLR;
  volatile uint32_t ALTFUNCSET;
  volatile uint32_t ALTFUNCCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTTYPESET;
  volatile uint32_t INTTYPECLR;
  volatile uint32_t INTPOLSET;
  volatile uint32_t INTPOLCLR;
  union {
    volatile uint32_t INTSTATUS;
    volatile uint32_t INTCLEAR;
  };
} zl_gpio0_t;

#define ZL_GPIO0 ((zl_gpio0_t *)0x40010000u)
#define ZL_GPIO1 ((zl_gpio0_t *)0x40011000u)
typedef struct {
  volatile uint32_t SPSTAT;
  volatile uint32_t SPDAT;
  volatile uint32_t SPCLK;
  volatile uint32_t SPCON;
} zl_spi_t;

#define ZL_SPI ((zl_spi_t *)0x40027000u)
typedef struct {
  volatile uint32_t WDOGLOAD;
  volatile uint32_t WDOGVALUE;
  volatile uint32_t WDOGCONTROL;
  volatile uint32_t WDOGINTCLR;
  volatile uint32_t WDOGRIS;
  volatile uint32_t WDOGMIS;
  volatile uint32_t RESERVED_18[762];
  volatile uint32_t WDOGLOCK;
} zl_wdt_t;

#define ZL_WDT ((zl_wdt_t *)0x40008000u)
typedef struct {
  volatile uint32_t LED;
  volatile uint32_t RESERVED_4;
  volatile uint32_t BUTTON;
  volatile uint32_t RESERVED_C;
  volatile uint32_t CLK1HZ;
  volatile uint32_t CLK100HZ;
  volatile uint32_t COUNTER;
  volatile uint32_t PRESCALER;
  volatile uint32_t PSCNTR;
  volatile uint32_t RESERVED_24[10];
  volatile uint32_t MISC;
} zl_fpgaio_t;

#define ZL_FPGAIO ((zl_fpgaio_t *)0x40028000u)
typedef struct {
  volatile uint32_t CFG_REG0;
  volatile uint32_t CFG_REG1;
  volatile uint32_t CFG_REG2;
  volatile uint32_t CFG_REG3;
  volatile uint32_t CFG_REG4;
  volatile uint32_t CFG_REG5;
  volatile uint32_t CFG_REG6;
  volatile uint32_t CFG_REG7;
  volatile uint32_t RESERVED_20[32];
  volatile uint32_t SYS_CFGDATA_RTN;
  volatile uint32_t SYS_CFGDATA_OUT;
  volatile uint32_t SYS_CFGCTRL;
  volatile uint32_t SYS_CFGSTAT;
  volatile uint32_t RESERVED_B0[20];
  volatile uint32_t DLL;
  volatile uint32_t RESERVED_104[957];
  volatile uint32_t AID;
  volatile uint32_t ID;
} zl_scc_t;

#define ZL_SCC ((zl_scc_t *)0x4002F000u)

#endif /* ZL_CHIP_REGISTERS_H */
