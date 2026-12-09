/* ch32v003 驱动行为（**手写**；寄存器映射见生成的 registers.h）
 *
 * 分工（与 st/stm32f103c8t6 一致）：
 *   registers.h —— 外设/寄存器映射与基址（由 `zl svd` 生成，勿手改）
 *   drivers.h   —— 运行时挂钩与驱动原型（手写）
 *   registers.c —— 实现（手写：时钟树、系统时基、临界区、复位、trap 分发、GPIO）
 *
 * **本包已实现**：§4.3 的运行时挂钩 + `zl_chip_trap_handler`（RISC-V trap/中断分发）
 * + **数字 GPIO**（`ch32v00x_gpio.c` + SVD 的 GPIOA/C/D）
 * + **USART1**（PD5/PD6）
 * + **I2C1 / SPI1 / ADC1 / PWM / µs 时基**（2026-10-19 落；事实来源逐条注在实现处，
 *   URL/ref/SHA-256/页码见包内 `SOURCE`）：
 *
 *   · **引脚复用按 AFIO 重映射表逐条实现**（RM V1.6 §7.3.2.1 的 `AFIO_PCFR1` 位域与
 *     四个 `TIM1_RM[1:0]`/`TIM2_RM[1:0]` 组合表，p.60–61）。**语言层只写一个脚**
 *     （沿用前几批的配对约定），所以每个外设的配对规则都是一张**查表**，不是算术：
 *       I2C1：SCL=PC2 → SDA=PC1（AFIO `00`）、SCL=PC5 → SDA=PC6（`1X`）；
 *             `01` 的 SCL=PD1 是 **SWIO 调试脚** ⇒ 本包**不给**（点名报错）。
 *       SPI1：SCK=PC5、MOSI=PC6、MISO=PC7（两档重映射只动 **NSS**：PC1↔PC0，
 *             而本包走软件 NSS，所以不写 `SPI1RM`）。
 *       ADC1：AIN2=PC4、AIN3=PD2、AIN4=PD3、AIN5=PD5、AIN6=PD6、AIN7=PD4
 *             （`AIN0=PA2`/`AIN1=PA1` 是 **HSE 晶振脚** ⇒ 不给）。
 *       PWM：TIM1_CH1=PD2、CH3=PC3、CH4=PC4；TIM2_CH1=PD4、CH2=PD3、CH3=PC0
 *             （`CH2=PA1` 晶振脚、`TIM2_CH4=PD7` 是 **RST** ⇒ 都不给）。
 *
 * **本包未实现**：USART1 的重映射档（`TX/PD0`、`TX/PD6`、`TX/PC0`）—— 表已经在手，
 * 但本轮不改已在跑的那一路；`Timer.Capture`（输入捕获）、DMA、I2C 从模式、SPI 从模式
 * 同样未做。用到未实现的映射时**点名报错**（不静默落到默认脚）。
 */
#ifndef ZL_CH32V003_DRIVERS_H
#define ZL_CH32V003_DRIVERS_H

#include "registers.h"
#include "zl_rt.h" /* 芯片层是运行时支撑代码：用 zl_panic 做不静默失败 */

/* ── 运行时挂钩的**接管声明**（spec/packages.md §4.3）──
 * RISC-V（青稞 V2A）没有 Arm 的 SysTick/NVIC：节拍走 WCH 的 **STK**（映射在
 * `0xE000F000` 起的外设空间，不是 CSR），临界区走 `mstatus.MIE`，复位走
 * `PFIC.SCTLR.SYSRESET`。声明之后 `zl_rt_bare.c` 里的 Arm 默认实现被条件编译掉。 */
#define ZL_CHIP_OWNS_TICK 1
#define ZL_CHIP_OWNS_IRQ 1
#define ZL_CHIP_OWNS_RESET 1
/* 时钟树**由本包的 `zl_chip_clock_init()` 配置**（非 Arm 目标：运行时的 `zl_clock_init()`
 * 只做转发，见 spec/packages.md §4.3）—— 所以这里**不**声明 `ZL_CHIP_OWNS_CLOCK`：
 * 那个宏是"连 `zl_clock_init` 一起接管"（Arm 芯片包提供整套时钟树）时才用的；
 * 非 Arm 的约定就是实现 `zl_chip_clock_init` 这一个挂钩。
 * 本包的实现按厂商 `EVT/EXAM/SRC/Startup/system_ch32v00x.c` 的
 * `SetSysClockTo_24MHz_HSE()`（HSE 直连）。 */

/* **节拍必须要板级 `[clock]`**：系统时基（STK）的计数时钟是 HCLK，而 HCLK 的
 * 重装值只能由板级声明的频率算出来。没有 `[clock]` 时 `zl build` 会**在构建期点名报错**
 * （而不是编出一个猜的重装值、上板跑出错节拍）—— 这个宏是那条检查的开关，
 * 见 `crates/zl/src/main.rs` 的裸机档构建。 */
#define ZL_CHIP_REQUIRES_BOARD_CLOCK 1

/* 系统时基的时钟：HCLK。由板级包的 `[clock]` 给出（`zl build` 生成宏）。 */
#ifdef ZL_CLOCK_SYSCLK_HZ
#define ZL_STK_HCLK_HZ ZL_CLOCK_SYSCLK_HZ
#define ZL_STK_HCLK_KNOWN 1
#else
#define ZL_STK_HCLK_HZ 0u
#define ZL_STK_HCLK_KNOWN 0
#endif

/* ── 中断入口：**走厂商机制**（内存向量表 + 硬件压栈）──
 *
 * `ZL_CHIP_OWNS_MTVEC` 让启动文件（`startup_riscv.c`）不装"通用 trap 入口"，
 * 而是按厂商 `startup_ch32v00x.S` 的序列装 `mstatus`/`INTSYSCR(0x804)`/`mtvec`，
 * 表由本包提供（`zl_chip_vector_table`）。见 `registers.c` 里的来源说明。 */
#define ZL_CHIP_OWNS_MTVEC 1

/* 内存向量表（槽位号 = 中断号；每个槽位都指向同一个入口，见 registers.c）。 */
extern const uint32_t zl_chip_vector_table[];

/* RISC-V trap 入口（本包自己的向量入口）会把 mcause/mepc 交给它。 */
void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc);

/* 中断控制器（PFIC）侧使能一路中断：`zl_rt_register_irq` 登记时调用。 */
void zl_chip_irq_route_enable(int idx);

/* ── 数字 GPIO（真机档：cgen 在引脚描述符上调用这两个）──
 *
 * `port` 是**编译器**的端口号（字母序：A=0、C=2、D=3，见 registers.h 的 ZL_PORT_*），
 * `bit` 是 0..7（CH32V003 每个端口 8 个引脚）。 */
void zl_gpio_init_pin(uint8_t port, uint8_t bit);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
/* 输入引脚：`pull` 取 `ZL_PULL_NONE/UP/DOWN`（zl_rt.h）；读的是 `INDR` 寄存器 */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);

/* ── USART1（真机档串口；cgen 的 `zl_uart_pins_init` 调用这一组）──
 *
 * 引脚（厂商原文）：`EVT/EXAM/USART/USART_Polling/User/main.c` 的注释
 * 注释「USART1 TX-->D.5  RX-->D.6」＋ `GPIO_Init(GPIOD, Pin_5 AF_PP / Pin_6 IN_FLOATING)`；
 * 与 `EVT/EXAM/USART/USART_Printf/User/main.c` 的 `USART1_Tx(PD5)` 一致。
 * 波特率编码见下面的纯函数。`port` 是**编译器的端口号**（D=3）。 */
void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud);
void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte);
int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit);
int zl_uart_error_bits_pin(uint8_t port, uint8_t bit);
void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud);

/* 无符号除法（还原法，32 次循环）。d == 0 ⇒ 0（调用方必须先拒绝 0 除数）。 */
static inline uint32_t zl_v003_udiv(uint32_t n, uint32_t d) {
  uint32_t q = 0u;
  uint32_t r = 0u;
  int i;
  if (d == 0u) {
    return 0u;
  }
  for (i = 31; i >= 0; i--) {
    r = (r << 1) | ((n >> (uint32_t)i) & 1u);
    if (r >= d) {
      r -= d;
      q |= (1u << (uint32_t)i);
    }
  }
  return q;
}

/* 16 位被除数的版本（µs 时基每次读都要用，省一半循环）。n ≥ 2^16 时退回 32 位版。 */
static inline uint32_t zl_v003_udiv16(uint32_t n, uint32_t d) {
  uint32_t q = 0u;
  uint32_t r = 0u;
  int i;
  if (d == 0u) {
    return 0u;
  }
  if (n > 0xFFFFu) {
    return zl_v003_udiv(n, d);
  }
  for (i = 15; i >= 0; i--) {
    r = (r << 1) | ((n >> (uint32_t)i) & 1u);
    if (r >= d) {
      r -= d;
      q |= (1u << (uint32_t)i);
    }
  }
  return q;
}

/* 无符号乘法（移位加）。b 的位数决定循环次数。 */
static inline uint32_t zl_v003_umul(uint32_t a, uint32_t b) {
  uint32_t r = 0u;
  while (b != 0u) {
    if ((b & 1u) != 0u) {
      r += a;
    }
    a <<= 1;
    b >>= 1;
  }
  return r;
}

/* USART1 的 `BRR` 编码（**纯函数、不碰寄存器**，所以宿主上也能编能测）。
 *
 * 事实来源：厂商 `EVT/EXAM/SRC/Peripheral/src/ch32v00x_usart.c` 的 `USART_Init`
 *（`OVER8 = 0` 那一支，16 倍过采样）：
 *   integerdivider = (25 * apbclock) / (4 * baud);
 *   tmpreg = (integerdivider / 100) << 4;
 *   fractionaldivider = integerdivider - 100 * (tmpreg >> 4);
 *   tmpreg |= (((fractionaldivider * 16) + 50) / 100) & 0x0F;
 * 也就是 `USARTDIV = PCLK2 / (16 * baud)` 的整数/小数（1/16）编码。
 * 约束：`25 * pclk` 不能溢出 u32（pclk ≤ 24 MHz 时 6×10^8，安全）；`baud == 0` → 0。 */
static inline uint32_t zl_v003_usart_brr(uint32_t pclk, uint32_t baud) {
  uint32_t integerdivider;
  uint32_t mant;
  uint32_t frac;
  if (baud == 0u) {
    return 0u;
  }
  /* 式子与厂商原文逐字对应，但 `/` 与 `*` 换成上面的逐位助手（RV32EC 没有 M 扩展，
   * 而且 -nostdlib 下没有 libgcc ⇒ 一个 `/` 就是缺 `__udivsi3`）。只在初始化时调用。 */
  integerdivider = zl_v003_udiv(zl_v003_umul(25u, pclk), zl_v003_umul(4u, baud));
  mant = zl_v003_udiv(integerdivider, 100u);
  frac = integerdivider - zl_v003_umul(100u, mant);
  return (mant << 4) | (zl_v003_udiv(zl_v003_umul(frac, 16u) + 50u, 100u) & 0xFu);
}

/* ══ 引脚复用：AFIO 重映射表（RM V1.6 §7.3.2.1 `AFIO_PCFR1`，p.60–61）══════════
 *
 * 寄存器名/位号来自 SVD（`ZL_AFIO->PCFR`，offset 0x04；字段 `SPI1RM[0]`/`I2C1RM[1]`/
 * `TIM1RM[7:6]`/`TIM2RM[9:8]`/`I2C1REMAP1[22]`），**取值组合**来自参考手册的原文表格。
 * 两者互相核对过：厂商 EVT 的 `GPIO_Remap_*` 常量（`ch32v00x_gpio.h:77-94`）也是同一批位。
 *
 * **为什么这里的配对是表而不是算式**：这颗芯片的复用脚不是"SCL+1=SDA"那种规整关系
 * （I2C 默认 PC2/PC1 是 -1、全重映射 PC5/PC6 是 +1、SPI 的 SCK/MOSI/MISO 是 +0/+1/+2
 * 但 NSS 在另一头），所以只能逐条抄表 —— 抄错了就是"编得过、上板一根线都不通"。 */
#define ZL_V003_AFIO_SPI1RM (1u << 0)   /* SPI1 重映射：0=NSS/PC1、1=NSS/PC0（只动 NSS）*/
#define ZL_V003_AFIO_I2C1RM (1u << 1)   /* I2C1 重映射低位 */
#define ZL_V003_AFIO_I2C1RM1 (1u << 22) /* I2C1 重映射高位 */
#define ZL_V003_AFIO_TIM1RM_SHIFT 6u    /* TIM1_RM[1:0] */
#define ZL_V003_AFIO_TIM2RM_SHIFT 8u    /* TIM2_RM[1:0] */

/* I2C1 的三种映射（`(bit22,bit1)` = 00 / 01 / 1X）*/
#define ZL_V003_I2C_BUS_DEFAULT 0 /* SCL=PC2、SDA=PC1（复位默认）*/
#define ZL_V003_I2C_BUS_SWIO 1    /* SCL=PD1、SDA=PD0 —— **PD1 是 SWIO**，本包不提供 */
#define ZL_V003_I2C_BUS_REMAP 2   /* SCL=PC5、SDA=PC6 */

/* 由 **SCL 脚**查总线号（表：RM V1.6 §7.3.2.1 的 bit22/bit1 两条组合）。-1 = 不是 I2C 脚。 */
static inline int zl_v003_i2c_bus(uint8_t scl_port, uint8_t scl_bit) {
  if (scl_port == ZL_PORT_C && scl_bit == 2u) {
    return ZL_V003_I2C_BUS_DEFAULT;
  }
  if (scl_port == ZL_PORT_D && scl_bit == 1u) {
    return ZL_V003_I2C_BUS_SWIO;
  }
  if (scl_port == ZL_PORT_C && scl_bit == 5u) {
    return ZL_V003_I2C_BUS_REMAP;
  }
  return -1;
}

/* SCL 脚 → SDA 脚（同一张表；返回总线号，-1/SWIO 原样返回给调用方点名）。 */
static inline int zl_v003_i2c_pins(uint8_t scl_port, uint8_t scl_bit, uint8_t *sda_port,
                                   uint8_t *sda_bit) {
  int bus = zl_v003_i2c_bus(scl_port, scl_bit);
  if (bus == ZL_V003_I2C_BUS_DEFAULT) {
    *sda_port = ZL_PORT_C;
    *sda_bit = 1u;
  } else if (bus == ZL_V003_I2C_BUS_REMAP) {
    *sda_port = ZL_PORT_C;
    *sda_bit = 6u;
  }
  return bus;
}

/* SPI1：SCK=PC5 ⇒ MOSI=PC6、MISO=PC7（RM V1.6 §7.3.2.1 的 `SPI1_RM` 两支都写
 * `CK/PC5, MISO/PC7, MOSI/PC6`，只有 NSS 在 PC1↔PC0 之间动）。返回 0 = 不是 SPI 的 SCK。 */
static inline int zl_v003_spi_pins(uint8_t sck_port, uint8_t sck_bit, uint8_t *mosi_port,
                                   uint8_t *mosi_bit, uint8_t *miso_port, uint8_t *miso_bit) {
  if (sck_port != ZL_PORT_C || sck_bit != 5u) {
    return 0;
  }
  *mosi_port = ZL_PORT_C;
  *mosi_bit = 6u;
  *miso_port = ZL_PORT_C;
  *miso_bit = 7u;
  return 1;
}

/* ADC1 通道表（**8 个外部通道**：-1 = 该脚没有通道；-2 = 有通道但被晶振占用）。
 * 来源：参考手册 §9.2.2「8 external channels」＋ 厂商官方 Arduino 核心
 * `variants/CH32V00x/CH32V003F4/PeripheralPins.c` 的 `PinMap_ADC` 逐条
 * （`PA_2=IN0 / PA_1=IN1 / PC_4=IN2 / PD_2=IN3 / PD_3=IN4 / PD_5=IN5 / PD_6=IN6 / PD_4=IN7`），
 * 并由厂商 EVT 的 ADC 示例注释交叉核对（`ADC_DMA`/`ADC/AnalogWatchdog` 写 "ADC channel 2 (PC4)"、
 * `Auto_Injection` 写 "channel 3 (PD2)"）。
 * **PA1/PA2 = HSE 的 XI/XO**：本包的 `zl_chip_clock_init` 按厂商 `SetSysClockTo_24MHz_HSE()`
 * 把 `AFIO_PCFR1.PA12RM` 置 1（晶振脚），所以这两个脚**当不了模拟输入** —— 返回 -2，
 * 调用方点名报错，`chip.toml` 也不给 `Adc` 能力。 */
static inline int zl_v003_adc_channel(uint8_t port, uint8_t bit) {
  if (port == ZL_PORT_A && (bit == 1u || bit == 2u)) {
    return -2; /* ADC_IN1 / ADC_IN0，但被 HSE 晶振占用 */
  }
  if (port == ZL_PORT_C && bit == 4u) {
    return 2;
  }
  if (port == ZL_PORT_D) {
    if (bit == 2u) {
      return 3;
    }
    if (bit == 3u) {
      return 4;
    }
    if (bit == 5u) {
      return 5;
    }
    if (bit == 6u) {
      return 6;
    }
    if (bit == 4u) {
      return 7;
    }
  }
  return -1;
}

/* 定时器通道表：**默认映射（`TIMx_RM = 00`）**，来源 RM V1.6 §7.3.2.1 的两张表：
 *   TIM1 `00`：CH1/PD2、CH2/PA1、CH3/PC3、CH4/PC4
 *   TIM2 `00`：CH1(ETR)/PD4、CH2/PD3、CH3/PC0、CH4/PD7
 * 本包只实现**默认映射**，并且只给"能真的输出电平"的通道：
 *   · `PA1`（TIM1_CH2）是晶振脚；`PD7`（TIM2_CH4）是 **RST**（这颗封装的复位脚）；
 *   · 互补通道 `CH1N/CH2N/CH3N`（PD0/PA2/PD1）不是 `Pwm` 语义（`Pwm.set` 给单脚占空比），
 *     且 PD1 还是 SWIO。
 * 所以 `Pwm` 的 cap 只落在这 6 个脚上；`tim` 返回 1 = TIM1、2 = TIM2，`ch` = 1..4。 */
static inline int zl_v003_pwm_channel(uint8_t port, uint8_t bit, uint8_t *tim, uint8_t *ch) {
  if (port == ZL_PORT_D && bit == 2u) {
    *tim = 1u;
    *ch = 1u;
    return 1;
  }
  if (port == ZL_PORT_C && bit == 3u) {
    *tim = 1u;
    *ch = 3u;
    return 1;
  }
  if (port == ZL_PORT_C && bit == 4u) {
    *tim = 1u;
    *ch = 4u;
    return 1;
  }
  if (port == ZL_PORT_D && bit == 4u) {
    *tim = 2u;
    *ch = 1u;
    return 1;
  }
  if (port == ZL_PORT_D && bit == 3u) {
    *tim = 2u;
    *ch = 2u;
    return 1;
  }
  if (port == ZL_PORT_C && bit == 0u) {
    *tim = 2u;
    *ch = 3u;
    return 1;
  }
  return 0;
}

/* ══ 纯换算函数（`static inline`：宿主上可直接跑，断言不依赖硬件）══════════════
 *
 * **为什么不用 `/` 和 `*`**：目标是 `zhul/rv32ec` —— 青稞 V2A **没有 M 扩展**，
 * clang 把 `/`、`%`、`*` 各编成一次 libcall（实测 `-march=rv32ec -O2`：`x/24` →
 * `__udivsi3`、`x*1000` → `__mulsi3`、`x%1000` → `__umodsi3`）。本包**不依赖运行时**：
 * 运行时的 `zl_rt_softdiv.c` 只提供 `__udivsi3/__umodsi3/__divsi3/__modsi3`，
 * **没有 `__mulsi3`** ⇒ 一个 `*` 就是链接期 `undefined symbol: __mulsi3`。
 * 所以这里用两个"逐位"助手（还原除法 / 移位加乘法）：只在初始化路径上调用（每次几十个循环），
 * 换来的是 `llvm-nm -u` **完全为空**（连 libgcc 的除法符号都不需要）。 */

/* I2C1 的 `CKCFGR.CCR`（逐字照厂商 `ch32v00x_i2c.c` 的 `I2C_Init`）：
 *   标准模式（`I2C_ClockSpeed <= 100000`）：`CCR = PCLK1 / (2·hz)`，**下限 4**；
 *   快速模式（> 100kHz，`DUTY=0`）：`CCR = PCLK1 / (3·hz)`，`F_S=1`，**下限 1**。
 * 返回 0 = 不可表示（hz=0 或 > 400kHz —— 手册 §13 只到 400kHz）。
 * `CTLR2.FREQ` 另外要写 PCLK1 的 MHz 数（同一函数的 `freqrange = pclk1/1000000`）。 */
static inline uint32_t zl_v003_i2c_ccr(uint32_t pclk1_hz, uint32_t hz) {
  uint32_t ccr;
  if (hz == 0u || hz > 400000u) {
    return 0u;
  }
  if (hz <= 100000u) {
    ccr = zl_v003_udiv(pclk1_hz, hz << 1);
    return (ccr < 4u) ? 4u : ccr;
  }
  ccr = zl_v003_udiv(pclk1_hz, zl_v003_umul(hz, 3u));
  return (ccr < 1u) ? 1u : ccr;
}

/* SPI1 的 `CTLR1.BR[2:0]`：`SCLK = FHCLK / 2^(BR+1)`（RM V1.6 §14.3.1 的 BR 表：
 * 000 = /2 … 111 = /256）。返回 8 = **不可表示**（hz=0，或比 FHCLK/256 还慢）——
 * 哨兵值，调用方点名停机，不静默给个错频率。 */
static inline uint32_t zl_v003_spi_br(uint32_t fhclk_hz, uint32_t hz) {
  uint32_t br = 0u;
  if (hz == 0u) {
    return 8u;
  }
  while (br < 7u && (fhclk_hz >> (br + 1u)) > hz) {
    br++;
  }
  if ((fhclk_hz >> (br + 1u)) > hz) {
    return 8u;
  }
  return br;
}

/* PWM 时基：先把定时器时钟分到 **1MHz** 计数（`PSC = clk/1e6 - 1`），
 * 再 `ARR = 1MHz/hz - 1`（RM V1.6 第 10/11 章的 `PSC`/`ATRLR` 都是 16 位）。
 * 返回 1 = 成功；0 = 不可表示（hz=0、hz>1MHz、或 hz < 1MHz/65536 ≈ 15.26Hz）。 */
static inline int zl_v003_pwm_psc_arr(uint32_t tim_clk_hz, uint32_t hz, uint32_t *psc,
                                      uint32_t *arr) {
  uint32_t p;
  uint32_t counts;
  if (hz == 0u) {
    return 0;
  }
  p = zl_v003_udiv(tim_clk_hz, 1000000u);
  if (p == 0u) {
    return 0;
  }
  counts = zl_v003_udiv(1000000u, hz);
  if (counts == 0u || counts > 65536u) {
    return 0;
  }
  *psc = p - 1u;
  *arr = counts - 1u;
  return 1;
}

/* 占空比 → 比较值：`CCR = (ARR+1)·percent/100`（PWM 模式 1：CNT < CCR 时有效）。
 * percent 由调用方保证 ≤ 100（超出点名停机）。 */
static inline uint32_t zl_v003_pwm_ccr(uint32_t arr, uint32_t percent) {
  return zl_v003_udiv(zl_v003_umul(arr + 1u, percent), 100u);
}

/* ══ µs 时基：**系统时基 STK**（不是 Arm 的 SysTick，也不在 CSR 里）══════════════
 *
 * 事实出处（逐条入 `SOURCE`）：
 *   · STK 的寄存器在 **0xE000F000** 起的外设空间（STK_CTLR/SR/CNTL/CMPLR），
 *     **`CNT[31:0]` 与 `CMP[31:0]` 都是 32 位** —— RM V1.6 §6.5.4.3/§6.5.4.4（p.48–49）
 *     原文「The current counter count value is 32 bits.」「Set the comparison counter value
 *     to 32 bits.」；§6.2（p.18）也写「32-bit add counter (SysTick)」。
 *     **注意**：任务书里写的是「SysTick 是 24 位」——与本手册 **V1.6 的原文不一致**。
 *     本包按手册实现，但**回绕照样处理**（下面这段不依赖位宽：CMP 是从寄存器读的）。
 *   · `STK_CTLR.STCLK`：1 = HCLK、0 = HCLK/8（§6.5.4.1，p.48）；`STRE`=1 时
 *     「Re-counting from 0 after counting up to the comparison value」⇒ **到 CMP 归零**，
 *     所以 `CNT ∈ [0, CMP]`，一个周期正好 `CMP+1 = HCLK/1000` 个计数 = 1ms。
 *   · `STK_SR.CNTIF` 是「写 0 清除」的比较命中标志（§6.5.4.2）。
 *
 * 于是 **µs = 毫秒节拍 × 1000 + 本周期的计数 / 每微秒计数**：
 *   · 毫秒节拍用运行时那份 `zl_tick_ms`（1kHz 节拍中断推进它，`zl_chip_tick_ms` 读它）——
 *     **同一颗计数器、同一根时间轴**，不需要本包再存一份；
 *   · 每微秒计数 = `HCLK/10^6`（板级 `[clock]` 的 sysclk，编译期常量）。24MHz ⇒ 24。
 *   · 32 位无符号回绕（2^32 µs ≈ 71.6 分钟）⇒ 两时刻之差一律用无符号差（`us_since`）。
 *
 * **`us_now` 必须单调**，而这个读法有个真实的竞态：计数器越过 CMP 归零的那一刻与
 * 节拍中断把 `zl_tick_ms` 加一的那一刻**不是同一瞬间**（中断有几拍的延迟）。处理办法：
 *   · 读 `ms → CNT → CNTIF → ms`，两次 `ms` 不同就重读（有中断插进来时重来）；
 *   · 若 `CNTIF` 仍置着（边界已经发生、中断还没跑），**报边界值** `(ms+1)×1000`：
 *     中断跑完之后读到的正好也是这个值 ⇒ **单调不减**；中断被关超过 1ms 时它会**停住**
 *     （plateau，绝不倒流），这是无状态实现的已知边界（写进 docs/17）。
 * 本包**没有静态 RAM**（`llvm-nm -S` 里没有任何 b/B/d/D），所以"上一次的值"这类状态
 * 一个都不存 —— 上面两条是它换来的代价，也是它能在 2KB SRAM 上存在的理由。 */
static inline uint32_t zl_v003_us_from_counts(uint32_t ms, uint32_t cnt,
                                              uint32_t counts_per_us) {
  uint32_t base;
  if (counts_per_us == 0u) {
    return 0u;
  }
  /* ms × 1000 = (ms << 10) − (ms << 4) − (ms << 3)：只用移位/减法（没有 M 扩展）。 */
  base = (ms << 10) - (ms << 4) - (ms << 3);
  return base + zl_v003_udiv16(cnt, counts_per_us);
}

/* ══ 具名错误码（**值与名字都与 stm32f103c8t6 完全一致**，少一个名字真机档就编不过）══
 *
 * 为什么要分开：`-1` 让现场分不清「器件没应答」和「总线被我方等待逻辑等死」——
 * 前者要查接线/地址，后者要查时序/上拉。0 = 成功，负数 = 失败。 */
#define ZL_I2C_OK 0
#define ZL_I2C_ERR_NO_BUS (-1)         /* 该引脚不是本包实现的 I2C SCL */
#define ZL_I2C_ERR_NOT_INIT (-2)       /* 没有先 zl_i2c_init_pin（CTLR1.PE = 0）*/
#define ZL_I2C_ERR_HZ (-3)             /* 频率超出 10kHz..400kHz 或分频不可表示 */
#define ZL_I2C_ERR_TIMEOUT_BUSY (-4)   /* 等 STAR2.BUSY=0 超时（总线被占/上拉缺失）*/
#define ZL_I2C_ERR_TIMEOUT_START (-5)  /* 等 STAR1.SB=1 超时（START 没发出去）*/
#define ZL_I2C_ERR_NACK_ADDR (-6)      /* 地址阶段 STAR1.AF=1（从机无应答：地址/接线）*/
#define ZL_I2C_ERR_TIMEOUT_ADDR (-7)   /* 等 STAR1.ADDR=1 超时 */
#define ZL_I2C_ERR_NACK_DATA (-8)      /* 数据阶段 STAR1.AF=1（从机拒收）*/
#define ZL_I2C_ERR_TIMEOUT_TXE (-9)    /* 等 STAR1.TxE=1 超时 */
#define ZL_I2C_ERR_TIMEOUT_BTF (-10)   /* 等 STAR1.BTF=1 超时 */
#define ZL_I2C_ERR_TIMEOUT_RXNE (-11)  /* 等 STAR1.RxNE=1 超时 */
#define ZL_I2C_ERR_TIMEOUT_STOP (-12)  /* 等 STAR2.BUSY=0（STOP 后）超时 */
#define ZL_I2C_ERR_BERR (-13)          /* STAR1.BERR：起始/停止字节位置错 */
#define ZL_I2C_ERR_ARLO (-14)          /* STAR1.ARLO：仲裁丢失 */
#define ZL_I2C_ERR_OVR (-15)           /* STAR1.OVR：接收溢出（没有及时读 DATAR）*/

#define ZL_SPI_OK 0
#define ZL_SPI_ERR_NO_BUS (-1)        /* 该引脚不是本包实现的 SPI SCK */
#define ZL_SPI_ERR_NOT_INIT (-2)      /* 没有先 zl_spi_init_pin（CTLR1.SPE = 0）*/
#define ZL_SPI_ERR_HZ (-3)            /* 频率太低（< FHCLK/256）或为 0 */
#define ZL_SPI_ERR_MODE (-4)          /* mode 不在 0..3 */
#define ZL_SPI_ERR_TIMEOUT_TXE (-5)   /* 等 STATR.TXE=1 超时 */
#define ZL_SPI_ERR_TIMEOUT_RXNE (-6)  /* 等 STATR.RXNE=1 超时 */
#define ZL_SPI_ERR_TIMEOUT_BSY (-7)   /* 等 STATR.BSY=0 超时 */
#define ZL_SPI_ERR_MODF (-8)          /* STATR.MODF：主/从模式错（NSS 被拉低）*/
#define ZL_SPI_ERR_OVR (-9)           /* STATR.OVR：接收溢出 */

/* PWM（没有错误码：越界一律点名停机，与 stm32f103c8t6 同一口径） */

/* SPI 模式：bit0 = CPHA、bit1 = CPOL（`CTLR1.CPOL[1]`/`CPHA[0]`，SVD 字段名一致）*/
#define ZL_SPI_MODE0 0u /* CPOL=0 CPHA=0 */
#define ZL_SPI_MODE1 1u /* CPOL=0 CPHA=1 */
#define ZL_SPI_MODE2 2u /* CPOL=1 CPHA=0 */
#define ZL_SPI_MODE3 3u /* CPOL=1 CPHA=1 */

/* ── I2C1（主机、7 位地址、标准/快速模式）──
 *
 * **引脚即总线**：`scl_port/scl_bit` 选总线（SCL=PC2 → SDA=PC1；SCL=PC5 → SDA=PC6），
 * SDA 由 `zl_v003_i2c_pins()` 按重映射表推导，并写 `AFIO_PCFR1` 的 `I2C1RM`/`I2C1RM1`
 * 两位。地址是 **7 位**（不左移），驱动内部拼成 8 位地址字节（`addr7 << 1`）。
 * 每个等待点一个具名错误码，**失败不静默**。 */
void zl_i2c_init_pin(uint8_t scl_port, uint8_t scl_bit, uint32_t hz);
int zl_i2c_write_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *data,
                     uint16_t n);
int zl_i2c_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t *buf, uint16_t n);
int zl_i2c_write_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *w,
                          uint16_t wn, uint8_t *r, uint16_t rn);
int zl_i2c_probe_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7);
const char *zl_i2c_error_name(int code);

/* ── SPI1（主机、8 位、全双工）──
 *
 * `port/bit` 是 **SCK** 脚（只有 PC5），MOSI=PC6、MISO=PC7 由驱动一起配好。
 * `mode` 取 `ZL_SPI_MODE0..3`；`lsb_first != 0` 走 `LSBFIRST`。NSS 走**软件管理**
 * （`SSM=SSI=1`），片选由调用方的 `Gpio.Output` 负责 —— 这也是本包不写 `SPI1RM` 的原因。
 * `tx == NULL` 时发 0xFF（「只读时钟」）。 */
void zl_spi_init_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t mode, uint8_t lsb_first);
int zl_spi_transfer_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint8_t *rx, uint16_t n);
int zl_spi_write_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint16_t n);
const char *zl_spi_error_name(int code);

/* ── ADC1（规则通道、单次转换、10 位右对齐）──
 *
 * `ADCCLK = AHBCLK / ADCPRE`；本包取 **除以 8**（24MHz 时为 3MHz；手册 §9 的上限是 4MHz 或 6MHz）。
 * 采样时间写该通道的 `SMPx = 101`（55.5 个 ADCCLK，给高阻信号源留建立时间）。
 * 读回值 **10 位**（`RDATAR[9:0]`，右对齐），不做任何换算（电压换算需要 VDDA，属应用）。 */
void zl_adc_init_pin(uint8_t port, uint8_t bit);
uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit);

/* ADC 扩展接口（2026-11-02）：可配分辨率 + 连续转换；语义见 `zl_rt.h`。
 * 本包实现：固定 10 位（N<10 时读回右移取高位）、连续转换走 `CTLR2.CONT`。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous);
uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits);

/* ── PWM（定时器通道）── 与 stm32f103c8t6 的同名同签名 */
void zl_pwm_init_pin(uint8_t port, uint8_t bit, uint32_t hz);
void zl_pwm_write_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t percent);

/* PWM 扩展接口（2026-11-03）：输出极性 invert（语义见 `zl_rt.h`；本包极性位 = CCER.CCxP）。 */
void zl_pwm_init_pin_ex(uint8_t port, uint8_t bit, uint32_t hz, uint8_t invert);
void zl_pwm_off_pin(uint8_t port, uint8_t bit); /* 关掉该通道的 CCxE（引脚回到普通输出）*/

/* ── 微秒时基（`us_now()` / `us_since()` / `Timer.Capture` 的底座）──
 *
 * **与 `zl_delay_us` 同一条时间轴**（都是 STK 计数 + `zl_tick_ms`），32 位无符号回绕
 * （2^32 µs ≈ 71.6 分钟）；第一次调用前必须先 `zl_rt_init()`（它调 `zl_chip_tick_init(1000)`），
 * 否则 `us_now` 点名停机 —— 不返回一个冻住的时刻。 */
uint32_t zl_chip_us_now(void);
void zl_delay_us(uint32_t us);

#endif /* ZL_CH32V003_DRIVERS_H */
