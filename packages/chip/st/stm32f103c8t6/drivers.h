/* stm32f103c8t6 驱动行为（**手写**；寄存器映射见生成的 registers.h）
 *
 * 分工：
 *   registers.h —— 外设/寄存器映射、基址、时钟使能位（由 `zl svd` 生成，勿手改）
 *   drivers.h   —— 端口编号、引脚描述符、**纯换算函数**、驱动函数原型（手写）
 *   registers.c —— 驱动实现（手写：初始化序列、单次写、超时保护）
 *   devices/    —— 挂在 HAL 上的**参考器件驱动**（AT24C02；见 devices/at24c02.h）
 *
 * ── 六个接口的实现状态（本文件与 registers.c 是唯一实现）────────────────────
 *
 *   Gpio       已有（输出/输入/上下拉；读 IDR）
 *   Uart       已有 → **本轮补全**：波特率分数编码抽成纯函数、TXE/RXNE/TC 三态查询、
 *              发送完成等待（TC）、错误位查询与**按 RM0008 的清除序列**清错误位。
 *   Adc        已有 → **本轮修两处真缺陷**（见下）并把采样时间按**通道**写对。
 *   Pwm        已有 → **本轮补全**：PSC/ARR 由纯函数按板级主频算（不再写死 72MHz）、
 *              频率/占空比越界**点名报错**、`zl_pwm_write_pin` 换频率时同步更新 ARR、
 *              新增关闭通道。
 *   I2c        **本轮新增**：主机、标准/快速模式、7 位地址、起始/重复起始/地址/读写/
 *              停止、ACK/NACK 判定、**每个等待点一个具名错误码**（超时/NACK/总线错误
 *              分得开）、超时后的 SWRST 自恢复。
 *   Spi        **本轮新增**：主机、模式 0..3（CPOL/CPHA）、位序（LSB/MSB）、分频
 *              （SCLK = fPCLK / 2^(BR+1)）、全双工传输、MODF/OVR/超时具名错误码。
 *   微秒延时   **本轮新增**：`zl_delay_us()` 走 **DWT 周期计数器**（Cortex-M3 的
 *              `DWT_CYCCNT`），初始化时**验证它真的在计数**（没计数就点名停机，绝不
 *              返回一个假延时）；分块（每块 ≤1ms）避免 `us × 周期/微秒` 溢出 u32。
 *   微秒时基   **本轮新增**：`zl_chip_us_now()` = `CYCCNT` 换算成 µs（`1µs = SYSCLK/10^6`
 *              个周期），**与 `zl_delay_us` 同一个计数器** ⇒ "等一段"与"测两时刻之差"
 *              是同一条时间轴。语言层的 `us_now()` / `us_since()` / `Timer.Capture`
 *              建在它上面（32 位无符号回绕，差值一律用 `us_since`）。
 *
 * ── 事实来源的写法（不许猜）────────────────────────────────────────────────
 *
 * 位号/偏移/复位值一律以**生成物**为准：`registers.h`（由包内 `vendor/STM32F103.svd`
 * 生成）里的字段名与偏移；本文件里出现的位号都在注释里标了 **SVD 行号**（`svd:NNNN`
 * 指 `vendor/STM32F103.svd` 的那一行），可以逐条核对。
 *
 * 行为/时序/公式来自 **RM0008**（STM32F10xxx 参考手册）的对应章节，章名+寄存器名逐条
 * 写在实现处。本机没有 RM0008 的 PDF，所以**只写本仓库已经核对过的章号**（RCC §7、
 * GPIO §9.1.4/§9.1.5、USART §27、I2C 第 26 章、SPI 第 28 章、ADC 章），其余按
 * 「章名 + 寄存器名 + SVD 行号」给出，不编造小节号。DWT 不在 STM32F1 的 SVD 里
 * （`vendor/STM32F103.svd` 的 `DWT` 出现次数 = 0），出处是 **ARMv7-M 架构参考手册**
 * 的 DWT 章 + CMSIS `core_cm3.h` 的符号名（`DWT_CTRL` / `DWT_CYCCNT` / `DEMCR.TRCENA`）。
 */
#ifndef ZL_STM32F103C8T6_DRIVERS_H
#define ZL_STM32F103C8T6_DRIVERS_H

#include "registers.h"
#include "zl_rt.h" /* 芯片层是运行时支撑代码：用 zl_panic 做不静默失败 */

/* ── 运行时挂钩的**接管声明**（spec/packages.md §4.3）─────────────────────────
 *
 * 运行时（`zl_rt_bare.c`）只调用 `zl_chip_*`，不认识任何具体定时器；它的 Arm 默认实现
 * 被 `#ifndef ZL_CHIP_OWNS_*` 包着。这里声明"这三组由本芯片包提供"，于是那份默认实现
 * 被条件编译掉 —— **少实现一个就会在链接期报出缺哪个符号**，不会静默退化。 */
#define ZL_CHIP_OWNS_TICK 1  /* SysTick：zl_chip_tick_init / zl_chip_tick_ms / SysTick_Handler */
#define ZL_CHIP_OWNS_IRQ 1   /* 临界区：zl_chip_irq_disable / zl_chip_irq_enable */
#define ZL_CHIP_OWNS_RESET 1 /* 软复位：zl_chip_reset */

void SysTick_Handler(void);

/* GPIO 端口编号（生成代码的引脚描述符用） */
#define ZL_PORT_A 0u
#define ZL_PORT_B 1u
#define ZL_PORT_C 2u

/* 引脚描述符：端口 + 位 */
typedef struct {
  uint8_t port;
  uint8_t bit;
} zl_pin_t;

/* ── 总线时钟（RM0008 §7 RCC：APB1 最高 36MHz ⇒ 运行时把 PPRE1 配成 /2；APB2 = HCLK）──
 *
 * 板级包声明了 `[clock]` 时 `zl build` 会注入 `-DZL_CLOCK_SYSCLK_HZ=…`；没有就退回 72MHz
 * （bluepill 的 8MHz 晶振 ×9）。**定时器时钟 = 2 × PCLK1 = SYSCLK**（PPRE1 ≠ 1 时翻倍，
 * 这是 RM0008 §7 的定时器时钟规则），所以 `ZL_TIMER_CLK_HZ` 与 `ZL_PCLK2_HZ` 同值。 */
#ifndef ZL_CLOCK_SYSCLK_HZ
#define ZL_CLOCK_SYSCLK_HZ 72000000u
#endif
#define ZL_PCLK1_HZ (ZL_CLOCK_SYSCLK_HZ / 2u) /* APB1：I2C1/2、SPI2、USART2/3… */
#define ZL_PCLK2_HZ (ZL_CLOCK_SYSCLK_HZ)      /* APB2：GPIO、ADC、SPI1、USART1… */
#define ZL_TIMER_CLK_HZ (ZL_CLOCK_SYSCLK_HZ)  /* TIM2..TIM5 的计数时钟 */

/* ── 纯换算函数（`static inline`：宿主上可直接跑，断言不依赖硬件）────────────
 *
 * 为什么把它们放在头文件里：波特率/分频/周期这类换算**最容易被写错**，而它们又完全
 * 不碰寄存器 —— 抽成纯函数就能在宿主上逐条对账（`crates/zl/tests/hal_stm32f103.rs`
 * 用**独立的 Rust 真值**比对，不复用这里的式子）。实现里直接调它们，一套式子两份证据。 */

/* USART 的分数波特率：USARTDIV = PCLK/baud，BRR = (DIV_Mantissa << 4) | DIV_Fraction
 * （RM0008 §27 的 USART_BRR；Mantissa[15:4]、Fraction[3:0] 见 svd:12414）。
 * 四舍五入到 1/16 位：((PCLK*2/baud)+1)/2。PCLK ≤ 72MHz ⇒ ×2 不溢出 u32。 */
static inline uint32_t zl_f1_uart_brr(uint32_t pclk_hz, uint32_t baud) {
  if (baud == 0u) {
    return 0u; /* 0 波特率没有意义：调用方必须先拒绝（本文件里的 init 会点名停机） */
  }
  uint32_t div = ((pclk_hz * 2u / baud) + 1u) / 2u;
  return ((div >> 4) << 4) | (div & 0xFu);
}

/* I2C 的时钟控制：标准模式 SCL = PCLK1 / (2 × CCR)（Tlow = Thigh = CCR × Tpclk1），
 * 快速模式 DUTY=0 时 Tlow = 2×CCR×Tpclk1、Thigh = CCR×Tpclk1 ⇒ SCL = PCLK1/(3×CCR)。
 * 出处：RM0008 第 26 章的 I2C_CCR（F/S 位选标准/快速模式、DUTY 位选快速模式的占空比、
 * CCR[11:0] 是分频值；位号见 svd:11825）。 */
static inline uint32_t zl_f1_i2c_ccr(uint32_t pclk1_hz, uint32_t hz, int fast_mode) {
  uint32_t div = fast_mode ? 3u : 2u;
  if (hz == 0u) {
    return 0u;
  }
  return pclk1_hz / (div * hz);
}

/* I2C 的上升时间：TRISE = (最大上升时间 / Tpclk1) + 1（RM0008 第 26 章 I2C_TRISE）。
 * 最大上升时间：标准模式 1000ns、快速模式 300ns（同一章的模式定义）。 */
static inline uint32_t zl_f1_i2c_trise(uint32_t pclk1_hz, int fast_mode) {
  uint32_t ns = fast_mode ? 300u : 1000u;
  uint32_t mhz = pclk1_hz / 1000000u;
  return (ns * mhz) / 1000u + 1u;
}

/* SPI 的波特率分频：SCLK = fPCLK / 2^(BR+1)，BR ∈ 0..7（RM0008 第 28 章 SPI_CR1 的 BR[5:3]，
 * 位号见 svd:11905）。返回 **不超过 hz 的最小分频对应的 BR**；最小可表示的 SCLK 是
 * fPCLK/256，连它都比 hz 大时返回 8（**哨兵值**：调用方点名停机，不静默给个错频率）。 */
static inline uint32_t zl_f1_spi_br(uint32_t pclk_hz, uint32_t hz) {
  uint32_t br = 0u;
  if (hz == 0u) {
    return 8u;
  }
  while (br < 7u && (pclk_hz >> (br + 1u)) > hz) {
    br++;
  }
  if ((pclk_hz >> (br + 1u)) > hz) {
    return 8u;
  }
  return br;
}

/* PWM 的时基：先把定时器时钟分到 **1MHz** 计数（PSC = clk/1e6 - 1），ARR = 1MHz/hz - 1。
 * 出处：RM0008 的通用定时器章（TIMx_PSC / TIMx_ARR，svd:10212 / svd:10229）。
 * 返回值 1 = 成功；0 = 频率不可表示（hz 为 0、hz > 1MHz、或 hz < 1MHz/65536 ≈ 15.26Hz）。
 * **不做静默夹取**：不可表示就让调用方点名停机。 */
static inline int zl_f1_pwm_psc_arr(uint32_t tim_clk_hz, uint32_t hz, uint32_t *psc,
                                    uint32_t *arr) {
  uint32_t p = tim_clk_hz / 1000000u;
  uint32_t counts;
  if (hz == 0u || p == 0u) {
    return 0;
  }
  counts = 1000000u / hz;
  if (counts == 0u || counts > 65536u) {
    return 0;
  }
  *psc = p - 1u;
  *arr = counts - 1u;
  return 1;
}

/* 占空比 → 比较值：CCR = (ARR + 1) × percent / 100（PWM 模式 1：CNT < CCR 时有效）。
 * percent 由调用方保证 ≤ 100（超出要点名停机）。 */
static inline uint32_t zl_f1_pwm_ccr(uint32_t arr, uint32_t percent) {
  return ((arr + 1u) * percent) / 100u;
}

/* 微秒 → DWT 周期数（**分块**用：每块 ≤ 1ms，所以 us ≤ 1000 ⇒ 1000 × 72 = 72000，
 * 不会溢出 u32）。1MHz = 10^6 周期/秒，所以每微秒的周期数 = SYSCLK / 10^6。 */
static inline uint32_t zl_f1_us_cycles(uint32_t us, uint32_t sysclk_hz) {
  uint32_t per_us = sysclk_hz / 1000000u;
  if (per_us == 0u) {
    per_us = 1u;
  }
  return us * per_us;
}

/* DWT 周期数 → 微秒（`zl_chip_us_now` 的换算式；与上面的 `us_cycles` **互逆**）。
 *
 * 取整是**截断**（`CYCCNT / 72`）：所以连续两次 `us_now()` 可能读到同一个值（±1µs 的
 * 量化误差），而两个时刻**相减**的脉宽误差 ≤1µs —— DHT22 的位宽差（26–28µs vs 70µs）
 * 与 HC-SR04 的 148µs 起步宽度都远大于它。
 * `cycles` 是 32 位自由运行的计数（72MHz 下 59.6 秒回绕一次），所以调用方**必须**用
 * 无符号差（`zl_us_since`）来测间隔，直接比大小只在一个回绕周期内成立。 */
static inline uint32_t zl_f1_cycles_to_us(uint32_t cycles, uint32_t sysclk_hz) {
  uint32_t per_us = sysclk_hz / 1000000u;
  if (per_us == 0u) {
    per_us = 1u;
  }
  return cycles / per_us;
}

/* ADC 的规则通道：PA0..PA7 = IN0..IN7、PB0/PB1 = IN8/IN9（RM0008 的 ADC 章 / 表 62
 * 「引脚与通道的对应」）。返回 -1 = 该引脚没有 ADC 通道（**不静默**：调用方点名停机）。 */
static inline int zl_f1_adc_channel(uint8_t port, uint8_t bit) {
  if (port == ZL_PORT_A && bit <= 7u) {
    return (int)bit;
  }
  if (port == ZL_PORT_B && bit <= 1u) {
    return 8 + (int)bit;
  }
  return -1;
}

/* ADC 采样时间字段的位置：通道 0..9 在 SMPR2（每通道 3 位，位偏移 3×ch），
 * 通道 10..17 在 SMPR1（位偏移 3×(ch-10)）。位号见 svd:12975（SMPR1）/ svd:13042（SMPR2）。 */
static inline int zl_f1_adc_smp_in_smpr1(int ch) { return ch >= 10; }
static inline uint32_t zl_f1_adc_smp_shift(int ch) {
  return 3u * (uint32_t)(ch >= 10 ? ch - 10 : ch);
}

/* 采样时间编码（RM0008 的 ADC 章 SMPx 编码表：101 = 55.5 个 ADC 时钟周期）。
 * 选 55.5 个周期是给**高阻信号源**（热敏电阻/光敏电阻分压）留够建立时间。 */
#define ZL_ADC_SMP_55C5 5u

/* ── 具名错误码（**不合并成 -1**）──────────────────────────────────────────────
 *
 * 为什么要分开：`-1` 让现场分不清「器件没应答」和「总线被我方等待逻辑等死」——
 * 前者要查接线/地址，后者要查时序/上拉。每个等待点一个码，`zl_*_error_name()` 给出
 * 可读名字（日志/断言里直接用）。0 = 成功；负数 = 失败。 */
#define ZL_I2C_OK 0
#define ZL_I2C_ERR_NO_BUS (-1)         /* 该引脚不是 I2C 的 SCL（I2C1=PB6、I2C2=PB10） */
#define ZL_I2C_ERR_NOT_INIT (-2)       /* 没有先 zl_i2c_init_pin 就传数据 */
#define ZL_I2C_ERR_HZ (-3)             /* 频率超出 10kHz..400kHz 或分频不可表示 */
#define ZL_I2C_ERR_TIMEOUT_BUSY (-4)   /* 等 SR2.BUSY=0 超时（总线被占/上拉缺失） */
#define ZL_I2C_ERR_TIMEOUT_START (-5)  /* 等 SR1.SB=1 超时（START 没发出去） */
#define ZL_I2C_ERR_NACK_ADDR (-6)      /* 地址阶段 SR1.AF=1（从机无应答：地址/接线） */
#define ZL_I2C_ERR_TIMEOUT_ADDR (-7)   /* 等 SR1.ADDR=1 超时 */
#define ZL_I2C_ERR_NACK_DATA (-8)      /* 数据阶段 SR1.AF=1（从机拒收） */
#define ZL_I2C_ERR_TIMEOUT_TXE (-9)    /* 等 SR1.TxE=1 超时 */
#define ZL_I2C_ERR_TIMEOUT_BTF (-10)   /* 等 SR1.BTF=1 超时 */
#define ZL_I2C_ERR_TIMEOUT_RXNE (-11)  /* 等 SR1.RxNE=1 超时 */
#define ZL_I2C_ERR_TIMEOUT_STOP (-12)  /* 等 SR2.BUSY=0（STOP 后）超时 */
#define ZL_I2C_ERR_BERR (-13)          /* SR1.BERR：起始/停止字节位置错（总线仲裁/干扰） */
#define ZL_I2C_ERR_ARLO (-14)          /* SR1.ARLO：仲裁丢失 */
#define ZL_I2C_ERR_OVR (-15)           /* SR1.OVR：接收溢出（没有及时读 DR） */

#define ZL_SPI_OK 0
#define ZL_SPI_ERR_NO_BUS (-1)        /* 该引脚不是 SPI 的 SCK（SPI1=PA5、SPI2=PB13） */
#define ZL_SPI_ERR_NOT_INIT (-2)      /* 没有先 zl_spi_init_pin */
#define ZL_SPI_ERR_HZ (-3)            /* 频率太低（< fPCLK/256）或为 0 */
#define ZL_SPI_ERR_MODE (-4)          /* mode 不在 0..3 */
#define ZL_SPI_ERR_TIMEOUT_TXE (-5)   /* 等 SR.TXE=1 超时 */
#define ZL_SPI_ERR_TIMEOUT_RXNE (-6)  /* 等 SR.RXNE=1 超时 */
#define ZL_SPI_ERR_TIMEOUT_BSY (-7)   /* 等 SR.BSY=0 超时 */
#define ZL_SPI_ERR_MODF (-8)          /* SR.MODF：主/从模式错（NSS 被拉低） */
#define ZL_SPI_ERR_OVR (-9)           /* SR.OVR：接收溢出 */

/* 错误码 → 可读名（日志/断言用；未知码返回 "?"）。**不返回 NULL**，调用方不必判空。 */
const char *zl_i2c_error_name(int code);
const char *zl_spi_error_name(int code);

/* ── 数字 GPIO ── */
/* 推挽输出（CNF=00）。 */
void zl_gpio_init_pin(uint8_t port, uint8_t bit);
/* 开漏输出（CNF=01，RM0008 §9.1.4 Table 20）：写 1 = 释放（外部上拉拉高）、写 0 = 拉低。
 * 1-Wire / 多器件单总线 / DHT11/22 的电气形态。**没有**"缺实现就退回推挽"的分支。 */
void zl_gpio_init_pin_od(uint8_t port, uint8_t bit);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
/* 输入引脚：`pull` 取 `ZL_PULL_NONE/UP/DOWN`（zl_rt.h）；读的是 **IDR**（不是"上次写入值"） */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);

/* ── ADC（规则通道、单次转换）── */
void zl_adc_init_pin(uint8_t port, uint8_t bit);
uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit);

/* ADC 扩展接口（2026-11-02）：可配分辨率 + 连续转换；语义见 `zl_rt.h` 的同名声明。
 * 本包实现：固定 12 位（N<12 时读回右移取高位）、连续转换走 `ADC_CR2.CONT`。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous);
uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits);

/* ── USART（轮询档；波特率、收发、收发就绪、发送完成、错误位）──
 *
 * **中断路径未接线（如实登记）**：语言层的串口钩子（`zl_uart_hooks`）是**轮询**的
 * （`rx_byte` / `tx_byte` / `tx_ready` / `error_bits` / `set_baud`），cgen 不生成
 * `RXNEIE`/`TXEIE` 的使能，也没有 USART 的 ISR 分发。这里**不提供**一个没人调用、
 * 无法断言的"中断使能"函数（那等于假装支持）。CR1 的 `RXNEIE[5]`/`TXEIE[7]`
 * （svd:12437）与 `zl_chip_irq_route_enable` 都已就位，接线的缺口在 cgen 一侧。 */
void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud);
void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte);
int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit);
int zl_uart_tx_ready_pin(uint8_t port, uint8_t bit);  /* SR.TXE（svd:12315 位7） */
int zl_uart_rx_ready_pin(uint8_t port, uint8_t bit);  /* SR.RXNE（位5） */
void zl_uart_tx_flush_pin(uint8_t port, uint8_t bit); /* 等 SR.TC（位6）；超时点名停机 */
int zl_uart_error_bits_pin(uint8_t port, uint8_t bit);   /* bit0 PE / 1 FE / 2 NE / 3 ORE */
void zl_uart_clear_errors_pin(uint8_t port, uint8_t bit); /* SR 读 + DR 读（RM0008 的清序列）*/
void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud);

/* ── PWM（定时器通道）── */
void zl_pwm_init_pin(uint8_t port, uint8_t bit, uint32_t hz);
void zl_pwm_write_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t percent);

/* PWM 扩展接口（2026-11-03）：输出极性 invert（语义见 `zl_rt.h`；本包极性位 = CCER.CCxP）。 */
void zl_pwm_init_pin_ex(uint8_t port, uint8_t bit, uint32_t hz, uint8_t invert);
void zl_pwm_off_pin(uint8_t port, uint8_t bit); /* 关掉该通道的 CCxE（引脚回到普通输出）*/

/* ── I2C（主机、7 位地址）──
 *
 * 引脚即总线：`scl_port/scl_bit` 选总线（I2C1: SCL=PB6 / SDA=PB7；I2C2: SCL=PB10 / SDA=PB11，
 * 见 chip.toml 的 `[pin.*]` 与 RM0008 的引脚复用表）。地址是 **7 位**（不左移），
 * 驱动内部拼成 8 位地址字节（`addr7 << 1`）。
 *
 * 成功返回 `ZL_I2C_OK`，失败返回上面的具名错误码 —— **每个函数都不静默**：超时/NACK/
 * 总线错误各自可辨；`zl_i2c_recover_pin()` 用 CR1.SWRST 做一次软复位（总线被拉死时）。 */
void zl_i2c_init_pin(uint8_t scl_port, uint8_t scl_bit, uint32_t hz);
int zl_i2c_write_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *data,
                     uint16_t n);
int zl_i2c_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t *buf, uint16_t n);
/* 写寄存器：START + addr(W) + reg + data… + STOP（AT24C02 这类器件的「字地址 + 数据」） */
int zl_i2c_write_reg_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t reg,
                         const uint8_t *data, uint16_t n);
/* 「写若干字节 → **重复起始** → 读若干字节 → 停止」：语言层的 `I2c.Master.write_read`
 * （`spec/stdlib.json` 的方法表）就是这一条事务；`w == NULL && wn == 0` 时退化成纯读。 */
int zl_i2c_write_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *w,
                          uint16_t wn, uint8_t *r, uint16_t rn);
/* 地址探测（语言层 `I2c.Master.probe`）：发 `START + addr(W) + STOP`。
 * 返回 1 = 有应答、0 = 无应答（NACK）、负数 = 别的失败（具名错误码，调用方按需区分）。 */
int zl_i2c_probe_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7);
/* 读寄存器：START + addr(W) + reg + **重复起始** + addr(R) + 读 n 字节 + STOP */
int zl_i2c_read_reg_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t reg,
                        uint8_t *buf, uint16_t n);
/* 软复位（CR1.SWRST，svd:11427 的 bit15）：总线被判死（BUSY 不落）后的自恢复；
 * 成功后总线回到「已初始化、PE=1」的状态，失败返回具名错误码。 */
int zl_i2c_recover_pin(uint8_t scl_port, uint8_t scl_bit);

/* ── SPI（主机、8 位、全双工）──
 *
 * 引脚即总线：`port/bit` 是 **SCK** 脚（SPI1: PA5；SPI2: PB13）。MOSI/MISO 由驱动一起配。
 * `mode` 取 `ZL_SPI_MODE0..3`（bit0 = CPHA、bit1 = CPOL，RM0008 第 28 章 SPI_CR1 的
 * CPOL[1]/CPHA[0]，svd:11905）；`lsb_first != 0` 走 LSBFIRST（同一位表）。
 * `zl_spi_transfer_pin` 的 `tx`/`rx` 都可为 NULL（`tx == NULL` 时发 0xFF —— 「只读时钟」）。 */
#define ZL_SPI_MODE0 0u /* CPOL=0 CPHA=0 */
#define ZL_SPI_MODE1 1u /* CPOL=0 CPHA=1 */
#define ZL_SPI_MODE2 2u /* CPOL=1 CPHA=0 */
#define ZL_SPI_MODE3 3u /* CPOL=1 CPHA=1 */

void zl_spi_init_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t mode, uint8_t lsb_first);
int zl_spi_transfer_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint8_t *rx, uint16_t n);
int zl_spi_write_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint16_t n); /* 丢掉回读 */

/* ── 微秒延时（DWT 周期计数器）──
 *
 * 出处：**ARMv7-M 架构参考手册**的 DWT（Data Watchpoint and Trace）章 ——
 * `DWT_CTRL`（0xE0001000，bit0 = CYCCNTENA）、`DWT_CYCCNT`（0xE0001004，32 位周期计数器）、
 * 以及 `DEMCR`（0xE000EDFC，bit24 = TRCENA，DWT 的总开关）；符号名与位号同 CMSIS
 * `core_cm3.h`（`DWT_CTRL_CYCCNTENA_Msk` / `CoreDebug_DEMCR_TRCENA_Msk`）。
 * **STM32F1 的厂商 SVD 里没有 DWT**（`vendor/STM32F103.svd` 的 DWT 出现次数 = 0），
 * 所以这三个地址是核内固件地址，不是外设映射 —— 出处只能来自 Arm 规范/CMSIS。
 *
 * 计数频率 = **内核时钟**（CYCCNT 每个 core clock 加 1）⇒ 1µs = SYSCLK/10^6 个周期。
 * 32 位计数器在 72MHz 下 59.6 秒回绕一次；`zl_delay_us` 的差值按无符号回绕安全比较，
 * 且分块（每块 ≤1ms）避免乘法溢出。
 *
 * **初始化会验证计数器真的在计数**（读两次必须不同）：没开 TRCENA / 调试电源域没上电时
 * CYCCNT 恒为 0，这时**点名停机**，绝不返回一个短得离谱的"延时"（WS2812 的时序会因此
 * 静默错位）。
 *
 * ── 给外部执行环境（仿真器/调试器）的**三条计数契约**（详情：`docs/18` §1.1）──
 * 固件把 CYCCNT 当时间基准，所以这几条**必须**成立；违反时代价是"延时变假值而没人发现"：
 *   A1 **未使能时 CYCCNT 恒不计数**（`DEMCR.TRCENA` 与 `DWT_CTRL.CYCCNTENA` 都为 1 才走）——
 *      反过来，"顺手让计数器动起来"会让上面那段自检变成永远通过的空检查 ✗；
 *   A2 **使能瞬间把基准对齐到当前周期数**（只累加使能之后的周期，真机不从复位补算）；
 *   A3 **写 CYCCNT 让它从写入值重新开始数**（写 0 清零），32 位回绕、按无符号差值比较。
 * 出处：ARMv7-M 架构参考手册的 DWT 章 + CMSIS `core_cm3.h` 的符号名（与上面的地址出处同一处）。 */
void zl_delay_init(void);
void zl_delay_us(uint32_t us);

/* ── 微秒时基：`us_now()` / `us_since()` / `Timer.Capture`（语言层，spec/stdlib.md §1.3）──
 *
 * **与 `zl_delay_us` 同一个 DWT 计数器**（同一份出处：ARMv7-M 的 DWT 章 + CMSIS
 * `core_cm3.h` 的符号名），所以"等 480µs"与"两次读数的差是 120µs"是**同一条时间轴**：
 * `zl_chip_us_now()` = `zl_f1_cycles_to_us(CYCCNT, SYSCLK)`。
 *
 * 语义边界（与语言层一致，别在这里"顺手修"）：
 *  · **32 位无符号回绕**（72MHz 下 59.6 秒一次）⇒ 两时刻的间隔一律用无符号差
 *    （语言层是 `us_since`）算，**不**在芯片包里做"防回绕"的额外状态（那会把两次
 *    读的语义变成"引擎里又有一份时基"）；
 *  · **截断到 µs** 是刻意的：语言层承诺的是 µs 时基，量化误差 ≤1µs（见
 *    `zl_f1_cycles_to_us` 的注释）；
 *  · 第一次调用会**懒初始化**并验证计数器真的在走（与 `zl_delay_us` 同一套
 *    `zl_delay_init`）⇒ 没在计数就点名停机，**不**返回一个冻住的时刻（否则"脉宽
 *    永远是 0"这种静默错会一路传到驱动里）。
 *
 * 名字为什么带 `zl_chip_` 前缀：语言层符号叫 `zl_us_now`（宿主运行时或 cgen 的 glue
 * 提供），芯片钩子若同名，glue 就变成 `zl_us_now() { return zl_us_now(); }` —— 自己调自己。 */
uint32_t zl_chip_us_now(void);

#endif /* ZL_STM32F103C8T6_DRIVERS_H */
