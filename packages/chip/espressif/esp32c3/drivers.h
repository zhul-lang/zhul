/* esp32c3 驱动行为（**手写**；寄存器映射见生成的 registers.h）
 *
 * 分工（与 st/stm32f103c8t6 一致）：
 *   registers.h —— 外设/寄存器映射与基址（由 `zl svd` 生成，勿手改）
 *   drivers.h   —— 运行时挂钩与驱动原型（手写）
 *   registers.c —— 实现（手写：SYSTIMER 节拍、临界区、复位、trap 分发）
 *
 * **本包已实现**：§4.3 的五个运行时挂钩 + `zl_chip_trap_handler`（RISC-V trap/中断分发）
 * + **数字 GPIO**（输入/输出；来源：esp-idf 的 `gpio_ll.h` 与 SVD 的 GPIO / IO_MUX）
 * + **UART0**（IO_MUX 直连的 GPIO21/GPIO20）
 * + **LEDC/PWM**（SVD 的位号 + `ledc_ll.h` 的时钟/分频语义）
 * + **本批新增：I2C 主机、SPI 主机、ADC1、微秒时基（SYSTIMER）**（2026-10-19）——
 *   来源全部是 esp-idf v5.1.4 的 esp32c3 HAL/SOC 原文（`i2c_ll.h` / `spi_ll.h` /
 *   `adc_ll.h` / `gpio_sig_map.h` / `*_reg.h` / `*_periph.c`；逐条 URL + ref + SHA-256
 *   在本包 `SOURCE` 的「本轮新增」一节），位号另与厂商 SVD 交叉核对
 *   （`crates/zl/tests/hal_esp32c3.rs` 的「位号 = SVD」断言）。
 * **本包未实现**：**WS2812**（板载 RGB LED 是单总线器件，普通 GPIO 电平点不亮它）；
 * ADC 的**校准**（要片内 REGI2C + eFuse 初始码，见 ADC 一节）；ADC2（GPIO5 故意不标
 * `Adc`）；SPI 的 DMA/段传输与四线/八线模式；I2C 的多阶段命令续写（>31 字节的写事务
 * 返回具名 `overrun`，见下）。这些都在**编译期/链接期**或运行期**点名**，不静默。
 */
#ifndef ZL_ESP32C3_DRIVERS_H
#define ZL_ESP32C3_DRIVERS_H

#include "registers.h"
#include "zl_rt.h" /* 芯片层是运行时支撑代码：用 zl_panic 做不静默失败 */

/* ── 运行时挂钩的**接管声明**（spec/packages.md §4.3）──
 * RISC-V 没有 Arm 的 SysTick/NVIC：节拍走 SYSTIMER，临界区走 `mstatus.MIE`，
 * 复位走 RTC_CNTL.SW_SYS_RST。声明之后 `zl_rt_bare.c` 里的 Arm 默认实现被条件编译掉。 */
#define ZL_CHIP_OWNS_TICK 1
#define ZL_CHIP_OWNS_IRQ 1
#define ZL_CHIP_OWNS_RESET 1

/* SYSTIMER 的计数频率：时钟源 = XTAL 40 MHz、硬件**固定 2.5 分频** → 16 MHz。
 * 来源：esp-idf `soc/esp32c3/include/soc/soc_caps.h`
 *   `#define SOC_SYSTIMER_FIXED_DIVIDER 1  // Clock source divider is fixed: 2.5`
 * ＋ `hal/esp32c3/include/hal/systimer_ll.h` 的 `systimer_ll_get_clock_source() = XTAL`
 * ＋ `soc/esp32c3/include/soc/soc.h` 的 `XTAL_CLK_FREQ = 40 MHz`。 */
#define ZL_SYSTIMER_CLK_HZ 16000000u

/* SYSTIMER TARGET0 中断路由到的 **CPU 中断线**（ESP32-C3 的中断矩阵取值 0..31）。
 * 本包自选一条空闲线：`SYSTIMER_TARGET0_INT_MAP` 写它、`CPU_INT_ENABLE` 按它置位，
 * 两处必须一致（改这里就够）。 */
#define ZL_SYSTIMER_CPU_INT_LINE 1u

/* RISC-V trap 入口（启动文件 `startup_riscv.c` 的通用入口）会把 mcause/mepc 交给它。
 * 芯片包提供、启动文件只声明 —— 缺了就是链接期缺符号。 */
void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc);

/* ── 数字 GPIO（真机档：cgen 在引脚描述符上调用这两个）──
 *
 * `port` 是**编译器**的端口号（字母序：A=0、B=1）。这颗芯片只有一个 GPIO 外设，
 * chip.toml 按命名约定把 GPIO0..15 记在端口 A、GPIO16..21 记在端口 B。 */
void zl_gpio_init_pin(uint8_t port, uint8_t bit);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
/* 输入引脚：`pull` 取 `ZL_PULL_NONE/UP/DOWN`（zl_rt.h）；读的是 `GPIO_IN` 寄存器 */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);

/* ── UART0（真机档串口；cgen 的 `zl_uart_pins_init` 调用这一组）──
 *
 * 引脚（事实来源见 registers.c 的注释）：**UART0 走 IO_MUX 直连**
 *   GPIO21 = U0TXD（IO_MUX `FUNC_U0TXD_U0TXD` = 0）、
 *   GPIO20 = U0RXD（IO_MUX `FUNC_U0RXD_U0RXD` = 0）。
 * 也就是说这两个脚**不需要 GPIO 矩阵的信号索引**（那是 UART1 才需要的）。
 * `port` 是**编译器的端口号**（A=0、B=1；GPIO20/21 记在端口 B 的 bit4/bit5）。
 * 别的引脚**点名停机**：本包没有"哪个脚是 U1TXD"的板级事实，不替用户选脚。 */
void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud);
void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte);
int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit);
int zl_uart_error_bits_pin(uint8_t port, uint8_t bit);
void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud);

/* ── LEDC（PWM；cgen 在 PWM 引脚描述符上调用这两个）──
 *
 * 事实来源逐条写在 `registers.c` 的 LEDC 一节（SVD 的 `TIMER%s_CONF`/`CH%s_CONF0`/`CH%s_DUTY`
 * 位号 + esp-idf `ledc_ll.h` 的时钟源取值与"分频是定点 8 位小数"的换算）。
 * 只支持"给定频率的 PWM 输出"：一个通道 = 一个定时器 0、分辨率固定 10 位、时钟源 APB。
 * 别的引脚（不是 GPIO0..21）与运行期改频率都**点名停机**，不静默给一个错的值。 */
void zl_pwm_init_pin(uint8_t port, uint8_t bit, uint32_t hz);
void zl_pwm_write_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t percent);

/* PWM 扩展接口（2026-11-03）：输出极性 invert（语义见 `zl_rt.h`；本包极性位 = GPIO 矩阵 INV_SEL）。 */
void zl_pwm_init_pin_ex(uint8_t port, uint8_t bit, uint32_t hz, uint8_t invert);

/* LEDC 定时器 `TIMERn_CONF` 的**位号**（来源：厂商 SVD `vendor/esp32c3.svd` 的
 * `LEDC.TIMER%s_CONF`：`DUTY_RES [3:0]`、`CLK_DIV [21:4]`（18 位）、`PAUSE [22]`、
 * `RST [23]`、`TICK_SEL [24]`、`PARA_UP [25]`）。
 *
 * **为什么单独列出来**：`crates/zl/tests/ledc_fields.rs` 会把它们与 SVD 里解析出来的
 * 位号**逐条比对**（同名 → 同一条事实只有一个来源）。驱动里只用这些宏，不再写裸数字 ——
 * 这样"位号写错"会在测试里红，而不是等上板写错寄存器。
 * `ZL_LEDC_DUTY_RES_MAX` 是 4 位字段的上限（15）；本包取 10 位（见 `ZL_C3_LEDC_DUTY_RES`）。 */
#define ZL_LEDC_TIMER_CONF_DUTY_RES_SHIFT 0u
#define ZL_LEDC_TIMER_CONF_DUTY_RES_MASK 0xFu
#define ZL_LEDC_TIMER_CONF_CLK_DIV_SHIFT 4u
#define ZL_LEDC_TIMER_CONF_CLK_DIV_MASK 0x3FFFFu
#define ZL_LEDC_TIMER_CONF_PAUSE_SHIFT 22u
#define ZL_LEDC_TIMER_CONF_RST_SHIFT 23u
#define ZL_LEDC_TIMER_CONF_TICK_SEL_SHIFT 24u
#define ZL_LEDC_TIMER_CONF_PARA_UP_SHIFT 25u
/* `CHn_CONF0`：`TIMER_SEL [1:0]`、`SIG_OUT_EN [2]`、`IDLE_LV [3]`、`PARA_UP [4]`（同一份 SVD） */
#define ZL_LEDC_CH_CONF0_TIMER_SEL_SHIFT 0u
#define ZL_LEDC_CH_CONF0_SIG_OUT_EN_SHIFT 2u
#define ZL_LEDC_CH_CONF0_IDLE_LV_SHIFT 3u
/* `CHn_DUTY`：`DUTY [18:0]`（19 位，同一份 SVD） */
#define ZL_LEDC_CH_DUTY_MASK 0x7FFFFu
/* esp-idf `components/hal/esp32c3/include/hal/ledc_ll.h`：`LEDC_LL_FRACTIONAL_BITS (8)` */
#define ZL_LEDC_FRACTIONAL_BITS 8u

/* LEDC 的时钟源取值（来源：esp-idf `ledc_ll_set_slow_clk_sel()`：
 * `LEDC_SLOW_CLK_APB → 1`、`RC_FAST → 2`、`XTAL → 3`）。本包用 **APB**。 */
#define ZL_LEDC_SLOW_CLK_APB 1u
/* `CONF` 寄存器（同一份 SVD：`APB_CLK_SEL [1:0]`、`CLK_EN [31]`） */
#define ZL_LEDC_CONF_CLK_EN_SHIFT 31u
/* 引脚路由：esp-idf `soc/esp32c3/include/soc/gpio_sig_map.h` 的
 * `LEDC_LS_SIG_OUT0_IDX = 45 … LEDC_LS_SIG_OUT5_IDX = 50`（通道 n → 45+n）。 */
#define ZL_LEDC_LS_SIG_OUT0_IDX 45u
/* 本包取的分辨率与时钟频率（见 registers.c 的说明：APB 档位未核实）。 */
#define ZL_C3_LEDC_DUTY_RES 10u
#define ZL_C3_LEDC_APB_HZ 40000000u

/* LEDC 定时器分频（纯函数，不碰寄存器；宿主上也能编能测）。
 *
 * 厂商的式子（esp-idf `components/driver/ledc/ledc.c` 的 `ledc_calculate_divisor()`）：
 * ```text
 * return ( ((uint64_t) src_clk_freq << LEDC_LL_FRACTIONAL_BITS) + ((freq_hz * precision) / 2) )
 *        / (freq_hz * precision);
 * ```
 * `precision = 1 << res`。**分子要 64 位**（40e6 << 8 = 1.024e10），而 RV32IMC 没有 64 位
 * 除法指令 —— 照抄会拉 `__udivdi3`（实测链接期 `undefined symbol: __udivdi3`，本包不链
 * libgcc/compiler-rt）。所以这里带一份**只用 M 扩展指令**（`divu` + `mulhu`）的
 * "64 位 ÷ 32 位"助手，于是我们的分频值**逐位等于**厂商那条式子。 */

/* `hi:lo / den`（调用方保证 `hi < den`，商放得下 32 位）。`mulhu`/`divu` 属于 RISC-V 的
 * M 扩展（C3 是 RV32IMC）。非 RISC-V 目标编到这份头时**显式报错**，而不是悄悄用 `/`
 * 去引一个我们没提供的运行时符号。 */
#if defined(__riscv)
static inline uint32_t zl_c3_udiv64_32(uint32_t hi, uint32_t lo, uint32_t den) {
  if (den == 0u || hi >= den) {
    return 0xFFFFFFFFu; /* 除零或商放不下：饱和（调用方会判到上限并停机） */
  }
  uint32_t q;
  uint32_t t;
  /* 逐步推导：q = lo / den（`hi < den` ⇒ 这一步的商就是最终商）。
   * 余数 = hi:lo - q*den，其中
   *   `low(q*den)` 用 `mul`、`high(q*den)` 用 `mulhu`；
   * 于是 `lo' = lo - low(q*den)`（回绕即可）、`rem = hi - high(q*den)`。 */
  __asm__("divu  %0, %2, %4\n\t"
          "mulhu %3, %0, %4\n\t"
          "sub   %1, %2, %3\n\t"
          "mul   %3, %0, %4\n\t"
          "sub   %1, %1, %3\n\t"
          "sub   %3, %5, %3"
          : "=&r"(q), "=&r"(lo), "=&r"(t), "=&r"(hi)
          : "r"(lo), "r"(den), "0"(q));
  (void)t;
  (void)hi;
  return q;
}
#else
/* 宿主（x86-64/arm64）上直接算 —— **只是为了能在开发机上真跑并核对这条公式**
 * （`crates/zl/tests/ledc_pwm.rs`）。真机档永远是 RISC-V 那一支；
 * 这条分支不会进任何固件（芯片包的 `registers.c` 只按 `-march=rv32imc` 编）。 */
static inline uint32_t zl_c3_udiv64_32(uint32_t hi, uint32_t lo, uint32_t den) {
  if (den == 0u) {
    return 0u;
  }
  uint64_t num = ((uint64_t)hi << 32) | lo;
  uint64_t q = num / den;
  return q > 0xFFFFFFFFu ? 0xFFFFFFFFu : (uint32_t)q;
}
#endif

/* 分频值 = 厂商式子 `((src << 8) + (freq*precision)/2) / (freq*precision)`。
 *
 * 分子是 64 位（`hi:lo`），所以走上面的助手；`freq*precision` 在 PWM 的实际参数范围内
 * （`freq` 至少 1 Hz、`precision <= 2^14`）不会溢出 32 位（溢出时返回饱和值，调用方停机）。
 * `freq == 0` 或 `res` 不在 1..=14 时返回 0（点名停机的依据，不静默给假除数）。 */
static inline uint32_t zl_c3_ledc_clk_div(uint32_t src_hz, uint32_t freq, uint32_t res) {
  if (freq == 0u || res == 0u || res > 14u) {
    return 0u;
  }
  uint32_t precision = 1u << res;
  if (freq > (0xFFFFFFFFu / precision)) {
    return 0xFFFFFFFFu;
  }
  uint32_t den = freq * precision;
  uint32_t hi = src_hz >> (32u - ZL_LEDC_FRACTIONAL_BITS);
  uint32_t lo = src_hz << ZL_LEDC_FRACTIONAL_BITS;
  uint32_t round = den / 2u; /* = (freq*precision)/2：四舍五入项 */
  lo += round;
  if (lo < round) {
    hi += 1u; /* 加法进位（40 MHz 档不会走到，但写全了才不怕换时钟） */
  }
  return zl_c3_udiv64_32(hi, lo, den);
}


/* 定时器 `TIMERn_CONF` 的寄存器值：`DUTY_RES | CLK_DIV << 4 | PARA_UP`。
 * 位号全部来自上面的宏（它们与厂商 SVD 的逐条比对在 `crates/zl/tests/ledc_fields.rs`）。 */
static inline uint32_t zl_c3_ledc_timer_conf_value(uint32_t src_hz, uint32_t freq, uint32_t res) {
  uint32_t div = zl_c3_ledc_clk_div(src_hz, freq, res);
  if (div == 0u) {
    return 0u;
  }
  if (div > ZL_LEDC_TIMER_CONF_CLK_DIV_MASK) {
    div = ZL_LEDC_TIMER_CONF_CLK_DIV_MASK;
  }
  return ((res & ZL_LEDC_TIMER_CONF_DUTY_RES_MASK) << ZL_LEDC_TIMER_CONF_DUTY_RES_SHIFT) |
         ((div & ZL_LEDC_TIMER_CONF_CLK_DIV_MASK) << ZL_LEDC_TIMER_CONF_CLK_DIV_SHIFT) |
         (1u << ZL_LEDC_TIMER_CONF_PARA_UP_SHIFT);
}

/* UART 的 `CLKDIV` 编码（**纯函数、不碰寄存器**，宿主上也能编能测）。
 *
 * 事实来源：esp-idf `components/hal/esp32c3/include/hal/uart_ll.h` 的
 * `uart_ll_set_baudrate()` —— `clk_div = (sclk_freq << 4) / baud_rate`，
 * 整数部分写 `clkdiv.clkdiv`（bits[11:0]）、小数部分写 `clkdiv.clkdiv_frag`（bits[23:20]）。
 * `uart_reg.h` 给的位置：`UART_CLKDIV_FRAG bitpos:[23:20]`、`UART_CLKDIV bitpos:[11:0]`。
 * 本包把 UART 的时钟源**显式**选成 XTAL（`CLK_CONF` 的 `SCLK_SEL = 3`，也是它的复位值），
 * 频率 40 MHz（`soc.h` 的 `XTAL_CLK_FREQ (40*1000000)`）—— 这样波特率与 CPU/APB 时钟档位无关。 */
static inline uint32_t zl_c3_uart_clkdiv(uint32_t sclk_hz, uint32_t baud) {
  if (baud == 0u) {
    return 0u;
  }
  uint32_t div = (sclk_hz << 4) / baud;
  return ((div & 0xFu) << 20) | ((div >> 4) & 0xFFFu);
}

/* ══ 本批新增：微秒时基（SYSTIMER）＋ I2C ＋ SPI ＋ ADC ═══════════════════════
 *
 * 目标（docs/17 §18）：**驱动包一行不改**就能在 ESP32-C3 上编过。语言层的外设钩子
 * 是句柄式的，芯片包按**引脚**实现；所以这里要补齐 `spec/stdlib` 那六个形状：
 *   I2c.Master  → zl_i2c_init_pin / write_pin / read_pin / write_read_pin / probe_pin
 *   Spi.Master  → zl_spi_init_pin / transfer_pin / write_pin
 *   Adc         → zl_adc_init_pin / read_pin
 *   us_now      → zl_chip_us_now           busy_wait_us → zl_delay_us
 *
 * 事实来源（逐条 URL/ref/SHA-256 见包内 `SOURCE` 的「本轮新增」一节；**不凭记忆写寄存器**）：
 *   · **信号索引（GPIO matrix）**：esp-idf `soc/esp32c3/include/soc/gpio_sig_map.h`
 *     —— `I2CEXT0_SCL_IN_IDX=53`/`I2CEXT0_SCL_OUT_IDX=53`/`I2CEXT0_SDA_IN_IDX=54`/
 *     `I2CEXT0_SDA_OUT_IDX=54`（:87-90）、`FSPICLK_OUT_IDX=63`/`FSPIQ_IN_IDX=64`/
 *     `FSPID_OUT_IDX=65`（:96-101）。**用 SPI2（FSPI）不用 SPI1**：SPI0/1 是 Flash 控制器
 *     （`spi_pins.h` 的 `SPI_IOMUX_PIN_NUM_*` = GPIO12..17、`SPI_FUNC_NUM 0`），拿它当用户 SPI
 *     会直接踩到片内 Flash 的引脚与控制器。
 *   · **谁连谁**（哪一路信号用哪一对信号索引）：esp-idf `soc/esp32c3/i2c_periph.c` 的
 *     `i2c_periph_signal[]` 与 `soc/esp32c3/spi_periph.c` 的 `spi_periph_signal[1]`。
 *   · **I2C 的 SCL 高低电平计数分频**：esp-idf `hal/esp32c3/include/hal/i2c_ll.h` 的
 *     `i2c_ll_cal_bus_clk()` + `i2c_ll_set_bus_timing()`（本节把它逐行搬成纯函数
 *     `zl_c3_i2c_timing()`，宿主上可跑、可断言）。
 *   · **SPI 的时钟分频/模式**：同目录 `spi_ll.h` 的 `spi_ll_master_cal_clock()`
 *     （pre/n/h/l 的穷举）、`spi_ll_master_set_mode()`（CPOL/CPHA 两位）、
 *     `spi_ll_master_init()`（`CLK_GATE`/`USER`/`SLAVE`）。
 *   · **ADC 的通道/衰减/启动/读回**：同目录 `adc_ll.h` 的 `adc_oneshot_ll_*` 一族 +
 *     `adc_ll_digi_clk_sel()`/`adc_ll_digi_set_fsm_time()`/`adc_ll_set_sample_cycle()`/
 *     `adc_ll_digi_set_power_manage()`；通道表来自 `soc/esp32c3/include/soc/adc_channel.h`。
 *   · **位号**：esp-idf 的 `soc/esp32c3/include/soc/{i2c_reg.h,spi_reg.h,apb_saradc_reg.h,
 *     gpio_reg.h,io_mux_reg.h}` 与厂商 SVD `vendor/esp32c3.svd`（两条互相独立，见
 *     `crates/zl/tests/hal_esp32c3.rs` 的「位号 = SVD」断言）。
 *
 * **时钟源**（这是本批最关键的一条设计选择）：I2C 与 SPI 都**显式选 XTAL 40 MHz**，
 * 不选 APB —— 因为本包不实现 CPU/APB 时钟树（缺 TRM 的 SYSTEM/RTC_CNTL 章节），而
 * APB 的频率取决于谁来启动这份固件（复位默认 vs 官方二级引导把 CPU 设成 80 MHz），
 * 那是一条**未验证**的输入。选 XTAL 后：
 *   · I2C：`CLK_CONF.SCLK_SEL = 0` 即 XTAL（`i2c_ll_set_source_clk()` 的注释原文
 *     「src_clk : (1) for RTC_CLK, (0) for XTAL」），波特率与 CPU 档位无关；
 *   · SPI：`CLK_GATE.MST_CLK_SEL = 0` 即 XTAL（`spi_reg.h` 的字段说明原文
 *     「1: PLL_CLK_80M. 0: XTAL CLK.」），SCLK 只由 40 MHz 分频得到；
 *   · ADC：只能用 APB（`adc_ll_digi_clk_sel()` 的原文「Only support APB clock, should always
 *     set to 1 or 2」）。**但 APB 的频率只影响转换快慢，不影响 12 位结果** ⇒ 采样时序按
 *     esp-idf 的默认分频（`ADC_LL_CLKM_DIV_NUM_DEFAULT=15` 等）配置，不依赖具体档位。
 *
 * **引脚约定（本包的约定，不是芯片事实）**：语言层的总线外设只能写**一个**引脚
 * （`periph bus: I2c.Master(speed = Fast) on chip.gpio4`），而 C3 的 I2C/SPI 每一路信号
 * 都要单独过 GPIO 矩阵 ⇒ 芯片包必须把「一个脚」翻成「一组脚」：
 *    I2C：传入的是 **SCL**，SDA = SCL + 1（SCL 必须是偶数号）
 *    SPI：传入的是 **SCK**，MOSI = SCK + 1，MISO = SCK + 2（SCK 必须是偶数号）
 * 芯片本身**任何** GPIO 都能配成这两路（GPIO matrix 是全交叉的），所以这条配对不是硬件
 * 限制 —— 要别的配对就改这张表。涉及**保留脚**时整组作废（见 `zl_c3_pin_reserved()`）。
 */

/* ── 外设寄存器的**读写入口**（宿主夹具靠它接管设备模型）──────────────────────
 *
 * 真机档 = 一次 `volatile` 访存（零开销，与 `st/stm32f103c8t6` 的 `ZL_R`/`ZL_W` 同一形状）。
 * 为什么本批新增的代码不直接写 `ZL_I2C0->REG`：I2C/SPI/ADC/SYSTIMER 的**数据通路**要能在
 * 宿主上被一个设备模型接管 —— FIFO 的推入/弹出（`DATA`）、`TRANS_DONE`/`CMD.UPDATE` 的
 * 自清、ADC 的 `DONE` 位、SYSTIMER 的计数值，都必须在**读/写的那一点**上由模型决定。
 * 夹具（`crates/zl/tests/fixtures/hal_esp32c3_fake.c`）把这两个宏换成对假寄存器窗口 +
 * 设备模型的调用，于是**真的 `registers.c`**（一行未改）能在开发机上逐寄存器跑起来。
 * 既有的 GPIO/UART/LEDC 代码保持直接访存：它们的断言是"写完之后读回假内存"，不需要模型参与。
 * 这两个宏只影响"宿主上跑得起来"，不影响真机档的代码生成（仍是单指令 load/store）。 */
#ifndef ZL_C3_RD32
#define ZL_C3_RD32(p) (*(volatile uint32_t *)(p))
#endif
#ifndef ZL_C3_WR32
#define ZL_C3_WR32(p, v) (*(volatile uint32_t *)(p) = (uint32_t)(v))
#endif

/* 编译器端口号 → GPIO 号（与 `zl_gpio_init_pin` 同一约定：A=GPIO0..15、B=GPIO16..21）。
 * 返回 **-1** = 这个 (端口,位) 不在这颗芯片的 22 个脚里（调用方点名停机）。 */
static inline int zl_c3_gpio_of(uint8_t port, uint8_t bit) {
  if (port == 0u && bit <= 15u) {
    return (int)bit;
  }
  if (port == 1u && bit <= 5u) {
    return 16 + (int)bit;
  }
  return -1;
}

/* 保留脚：**不许**被本包当总线脚用（有出处，不是"看着不顺眼"）。
 *   GPIO11：IO_MUX 的 `PERIPHS_IO_MUX_VDD_SPI_U`（`FUNC_VDD_SPI_GPIO11=1`）—— 模组上这是
 *           SPI Flash 的**供电脚**（io_mux_reg.h:224-226）。
 *   GPIO12..17：片内 SPI Flash 的 HD/WP/CS/CLK/D/Q（`spi_pins.h` 的
 *           `SPI_IOMUX_PIN_NUM_{HD=12,WP=13,CS=14,CLK=15,MOSI=16,MISO=17}`；也是
 *           io_mux_reg.h 的 `SPI_HD_GPIO_NUM` 等）。把它们当 I2C/SPI 用 = 把固件自己
 *           脚下的 Flash 总线拆了。
 *   GPIO18/19：USB_D-/USB_D+（`USB_DM_GPIO_NUM=18`、`USB_DP_GPIO_NUM=19`，
 *           io_mux_reg.h:148-149）。C3 的内置 USB Serial/JTAG 就在这两个脚上；本包不把它们
 *           标成总线脚，免得引导用户占用烧写/日志通道（要用也行：GPIO matrix 通得过，
 *           在引脚表里加一行即可）。 */
static inline int zl_c3_pin_reserved(int gpio) {
  if (gpio < 0 || gpio > 21) {
    return 1;
  }
  if (gpio >= 11 && gpio <= 17) {
    return 1;
  }
  if (gpio == 18 || gpio == 19) {
    return 1;
  }
  return 0;
}

/* I2C 的一对脚：`scl_gpio` 必须是偶数号、`scl+1` 也得在表里且不保留。
 * 返回 1 = 有效（`*sda` 被写上），0 = 这组脚不能当 I2C 总线。 */
static inline int zl_c3_i2c_pins(int scl_gpio, int *sda_gpio) {
  if (scl_gpio < 0 || (scl_gpio & 1) != 0) {
    return 0;
  }
  if (scl_gpio + 1 > 21) {
    return 0;
  }
  if (zl_c3_pin_reserved(scl_gpio) || zl_c3_pin_reserved(scl_gpio + 1)) {
    return 0;
  }
  *sda_gpio = scl_gpio + 1;
  return 1;
}

/* SPI 的一组脚：`sck_gpio` 偶数号、`sck+1`(MOSI)、`sck+2`(MISO) 都在表里且不保留。 */
static inline int zl_c3_spi_pins(int sck_gpio, int *mosi_gpio, int *miso_gpio) {
  if (sck_gpio < 0 || (sck_gpio & 1) != 0) {
    return 0;
  }
  if (sck_gpio + 2 > 21) {
    return 0;
  }
  if (zl_c3_pin_reserved(sck_gpio) || zl_c3_pin_reserved(sck_gpio + 1) ||
      zl_c3_pin_reserved(sck_gpio + 2)) {
    return 0;
  }
  *mosi_gpio = sck_gpio + 1;
  *miso_gpio = sck_gpio + 2;
  return 1;
}

/* ── 微秒时基：SYSTIMER（16 MHz）→ µs ────────────────────────────────────────
 *
 * RISC-V 没有 Arm 的 DWT（`zl_chip_us_now` 在 STM32F1 上读 `DWT_CYCCNT`，这里没有那条路），
 * 时基走 **SYSTIMER UNIT0**：XTAL 40 MHz ÷ 硬件固定 2.5 分频 = **16 MHz**
 * （`soc_caps.h` 的 `SOC_SYSTIMER_FIXED_DIVIDER 1 // Clock source divider is fixed: 2.5`）。
 * 16 = 2^4 ⇒ **换算只是移位**，不需要 64 位除法（RV32IMC 的 `/` 在 64 位上会拉
 * `__udivdi3`，而 `-nostdlib` 下没有它 ⇒ 链接期 undefined symbol）。
 *
 * 52 位计数器（高 20 位 + 低 32 位）÷16 的**低 32 位**就是 µs，取模 2^32：
 *   ticks = hi·2^32 + lo   ⇒   ticks/16 = hi·2^28 + lo/16
 * 于是 `((hi & 0xF) << 28) | (lo >> 4)` **逐位等于** `floor(ticks/16) mod 2^32`
 * （`lo>>4 ≤ 2^28-1`，所以或 == 加）。µs 计数 2^32 µs ≈ **71.6 分钟**回绕一次 ——
 * 语言层的 `us_now`/`us_since` 用无符号差，回绕安全（与 STM32F1 同一语义）。 */
#define ZL_C3_SYSTIMER_TICKS_PER_US 16u

static inline uint32_t zl_c3_systimer_us(uint32_t hi, uint32_t lo) {
  return (((hi & 0xFu) << 28) | (lo >> 4));
}

/* ── I2C 的具名错误码：名字/值**与 st/stm32f103c8t6 完全一致** ────────────────
 *
 * 为什么必须一致：`crates/zl-cgen` 生成的 `zl_i2c_tag()` 按这些名字逐条
 * `case`（`NACK_ADDR`/`NACK_DATA`/`ARLO`/七个 `TIMEOUT_*`/`NO_BUS`/`NOT_INIT`/`HZ`/
 * `BERR`/`OVR`）把它们翻成语言层的 `Ok|Nack|Timeout|ArbitrationLost`。少定义一个名字
 * ⇒ 真机档的 C **编译期**就报 `use of undeclared identifier`（点名，不静默）。
 *
 * **ESP32-C3 会真的返回哪些**（每条都在 `registers.c` 的 I2C 一节写明来源）：
 *   NO_BUS / NOT_INIT / HZ / TIMEOUT_BUSY / TIMEOUT_START / TIMEOUT_BTF /
 *   TIMEOUT_TXE / TIMEOUT_RXNE / NACK_ADDR / NACK_DATA / ARLO / OVR
 * **不会返回**（C3 的硬件没有这些等待点/标志位，保留名字只为与 F1 的词汇表一致）：
 *   TIMEOUT_ADDR / TIMEOUT_STOP / BERR。 */
#define ZL_I2C_OK 0
#define ZL_I2C_ERR_NO_BUS (-1)       /* 该引脚不是本包实现的 I2C 总线脚（偶数号 SCL） */
#define ZL_I2C_ERR_NOT_INIT (-2)     /* 没有先 zl_i2c_init_pin 就传数据 */
#define ZL_I2C_ERR_HZ (-3)           /* 频率超出 10kHz..400kHz 或分频不可表示 */
#define ZL_I2C_ERR_TIMEOUT_BUSY (-4) /* 总线被判忙（SR.BUS_BUSY）或硬件 TO 到期 */
#define ZL_I2C_ERR_TIMEOUT_START (-5) /* 写命令后一个字节都没被取走（FSM 没起来） */
#define ZL_I2C_ERR_NACK_ADDR (-6)    /* 地址字节被 NACK（从机没应答：地址/接线） */
#define ZL_I2C_ERR_TIMEOUT_ADDR (-7) /* **C3 不产生**（与 F1 的词汇表一致） */
#define ZL_I2C_ERR_NACK_DATA (-8)    /* 数据阶段的字节被 NACK（从机拒收） */
#define ZL_I2C_ERR_TIMEOUT_TXE (-9)  /* trans_complete 时 TX FIFO 没排空 */
#define ZL_I2C_ERR_TIMEOUT_BTF (-10) /* 事务起了头但没等到 trans_complete */
#define ZL_I2C_ERR_TIMEOUT_RXNE (-11) /* 读命令完成但 RX FIFO 里的字节数不对 */
#define ZL_I2C_ERR_TIMEOUT_STOP (-12) /* **C3 不产生**（STOP 在命令表里，随 END 一起完成） */
#define ZL_I2C_ERR_BERR (-13)        /* **C3 不产生**（没有 BERR 位） */
#define ZL_I2C_ERR_ARLO (-14)        /* SR.ARB_LOST / INT.ARBITRATION_LOST：仲裁丢失 */
#define ZL_I2C_ERR_OVR (-15)         /* 一次事务装不进硬件 FIFO（TX 32 字节含地址 / RX 32） */

/* I2C 的硬件尺寸（来源：`soc_caps.h` 的 `SOC_I2C_FIFO_LEN (32)` 与
 * `SOC_I2C_CMD_REG_NUM (8)`）。命令表最多 8 条 ⇒ 一笔事务的全部命令必须一次写完
 * （本包不用中断续写命令表；续写的多阶段写法没有任何可验证的时序依据，见 SOURCE）。 */
#define ZL_C3_I2C_FIFO_LEN 32u
#define ZL_C3_I2C_CMD_MAX 8u
/* 一笔写事务能带的数据字节：FIFO 32 - 1 个地址字节 */
#define ZL_C3_I2C_WRITE_MAX (ZL_C3_I2C_FIFO_LEN - 1u)

/* I2C 源时钟：本包固定用 **XTAL 40 MHz**（`soc.h` 的 `XTAL_CLK_FREQ (40*1000000)`） */
#define ZL_C3_XTAL_HZ 40000000u
/* 总线速率的两端（I2C 规范：标准 100k、快速 400k；本包只收这两档范围，见 SOURCE） */
#define ZL_C3_I2C_MIN_HZ 10000u
#define ZL_C3_I2C_MAX_HZ 400000u

/* I2C 的时序寄存器（**寄存器值**，不是"周期数"）—— 逐条对应
 * `i2c_ll_set_bus_timing()` 写进寄存器的那个值（`-1` 已经算好，实现里直接写）。 */
typedef struct {
  uint32_t clk_div_num;   /* CLK_CONF.SCLK_DIV_NUM（8 位）= clkm_div - 1 */
  uint32_t scl_low;       /* SCL_LOW_PERIOD（9 位） */
  uint32_t scl_high;      /* SCL_HIGH_PERIOD.period（9 位） */
  uint32_t scl_wait_high; /* SCL_HIGH_PERIOD.SCL_WAIT_HIGH（7 位） */
  uint32_t sda_hold;      /* SDA_HOLD（9 位） */
  uint32_t sda_sample;    /* SDA_SAMPLE（9 位） */
  uint32_t rstart_setup;  /* SCL_RSTART_SETUP（9 位） */
  uint32_t stop_setup;    /* SCL_STOP_SETUP（9 位） */
  uint32_t start_hold;    /* SCL_START_HOLD（9 位） */
  uint32_t stop_hold;     /* SCL_STOP_HOLD（9 位） */
  uint32_t tout;          /* TO.TIME_OUT_VALUE（5 位） */
} zl_c3_i2c_timing_t;

/* I2C 总线时序的计算（纯函数；逐行照 esp-idf `i2c_ll_cal_bus_clk()` +
 * `i2c_ll_set_bus_timing()`，两处 `-1` 的位置也照它：`scl_high` 与
 * `scl_wait_high` **不**减一，其余减一）。
 *
 * 返回 1 = 可表示；0 = 不可表示（频率为 0、分频字段溢出、或厂商断言的
 * `wait_high < sda_sample < scl_high` 不成立）⇒ 调用方点名停机/返回 `ZL_I2C_ERR_HZ`。 */
static inline int zl_c3_i2c_timing(uint32_t src_hz, uint32_t bus_hz, zl_c3_i2c_timing_t *t) {
  if (bus_hz == 0u || src_hz == 0u) {
    return 0;
  }
  /* clkm_div = src/(bus*1024) + 1；sclk = src/clkm_div；half = sclk/bus/2 */
  uint32_t clkm_div = src_hz / (bus_hz * 1024u) + 1u;
  uint32_t sclk = src_hz / clkm_div;
  uint32_t half = sclk / bus_hz / 2u;
  if (half < 3u || half > 0x1FFu) {
    return 0;
  }
  /* wait_high：≥80kHz 时 half/2-2（厂商注释：低频下 wait_high 会把频率推高），否则 half/4 */
  uint32_t wait_high = (bus_hz >= 80000u) ? (half / 2u - 2u) : (half / 4u);
  if (wait_high > 0x7Fu) {
    return 0;
  }
  uint32_t high = half - wait_high;
  /* 厂商的 HAL_ASSERT：wait_high < sda_sample < scl_high（不成立就说明这档频率配不出来） */
  if (!(wait_high < (half / 2u) && (half / 2u) < high)) {
    return 0;
  }
  /* tout = floor(log2(5*half)) + 2（厂商用 __builtin_clz；这里用移位，避免
   * RV32IMC 上没有 Zbb 时把 `__clzsi2` 拉进链接） */
  uint32_t v = 5u * half;
  uint32_t lg = 0u;
  while (v > 1u) {
    v >>= 1;
    lg++;
  }
  uint32_t tout = lg + 2u;
  if (tout > 0x1Fu) {
    return 0;
  }
  if (clkm_div - 1u > 0xFFu) {
    return 0;
  }
  t->clk_div_num = clkm_div - 1u;
  t->scl_low = half - 1u;      /* scl_low_period.period = scl_low - 1 */
  t->scl_high = high;          /* 不减一（厂商实测口径） */
  t->scl_wait_high = wait_high; /* 不减一 */
  t->sda_hold = (half / 4u) - 1u;
  t->sda_sample = (half / 2u) - 1u;
  t->rstart_setup = half - 1u;
  t->stop_setup = half - 1u;
  t->start_hold = half - 1u;
  t->stop_hold = half - 1u;
  t->tout = tout;
  return 1;
}

/* I2C 的寄存器位号/信号索引（来源：`soc/esp32c3/include/soc/i2c_reg.h` 的
 * `I2C_*_S/V` 与 `gpio_sig_map.h`；`i2c_struct.h` 的位域名与之一一对应）。 */
#define ZL_C3_I2C_CTR_SDA_FORCE_OUT_SHIFT 0u
#define ZL_C3_I2C_CTR_SCL_FORCE_OUT_SHIFT 1u
#define ZL_C3_I2C_CTR_MS_MODE_SHIFT 4u
#define ZL_C3_I2C_CTR_TRANS_START_SHIFT 5u
#define ZL_C3_I2C_CTR_TX_LSB_FIRST_SHIFT 6u
#define ZL_C3_I2C_CTR_RX_LSB_FIRST_SHIFT 7u
#define ZL_C3_I2C_CTR_CLK_EN_SHIFT 8u
#define ZL_C3_I2C_CTR_ARBITRATION_EN_SHIFT 9u
#define ZL_C3_I2C_CTR_FSM_RST_SHIFT 10u /* i2c_ll_master_fsm_rst()：自清位 */
#define ZL_C3_I2C_CTR_CONF_UPGATE_SHIFT 11u
#define ZL_C3_I2C_FIFO_CONF_RXFIFO_WM_THRHD_MASK 0x1Fu   /* [4:0] */
#define ZL_C3_I2C_FIFO_CONF_NONFIFO_EN_SHIFT 10u
#define ZL_C3_I2C_FIFO_CONF_RX_FIFO_RST_SHIFT 12u
#define ZL_C3_I2C_FIFO_CONF_TX_FIFO_RST_SHIFT 13u
#define ZL_C3_I2C_CLK_CONF_SCLK_DIV_NUM_MASK 0xFFu       /* [7:0] */
#define ZL_C3_I2C_CLK_CONF_SCLK_SEL_SHIFT 20u
#define ZL_C3_I2C_CLK_CONF_SCLK_ACTIVE_SHIFT 21u
#define ZL_C3_I2C_SR_RESP_REC_SHIFT 0u
#define ZL_C3_I2C_SR_ARB_LOST_SHIFT 3u
#define ZL_C3_I2C_SR_BUS_BUSY_SHIFT 4u
#define ZL_C3_I2C_SR_RXFIFO_CNT_SHIFT 8u
#define ZL_C3_I2C_SR_RXFIFO_CNT_MASK 0x3Fu
#define ZL_C3_I2C_SR_TXFIFO_CNT_SHIFT 18u
#define ZL_C3_I2C_SR_TXFIFO_CNT_MASK 0x3Fu
#define ZL_C3_I2C_INT_RXFIFO_OVF_SHIFT 2u
#define ZL_C3_I2C_INT_END_DETECT_SHIFT 3u
#define ZL_C3_I2C_INT_ARBITRATION_LOST_SHIFT 5u
#define ZL_C3_I2C_INT_TRANS_COMPLETE_SHIFT 7u
#define ZL_C3_I2C_INT_TIME_OUT_SHIFT 8u
#define ZL_C3_I2C_INT_NACK_SHIFT 10u
#define ZL_C3_I2C_INT_SCL_ST_TO_SHIFT 13u
#define ZL_C3_I2C_INT_SCL_MAIN_ST_TO_SHIFT 14u
/* 命令字（`i2c_ll_hw_cmd_t`：byte_num[7:0] / ack_en[8] / ack_exp[9] / ack_val[10] /
 * op_code[13:11]，`i2c_reg.h` 的 `I2C_COMMAND0 [13:0]`） */
#define ZL_C3_I2C_CMD_BYTE_NUM_MASK 0xFFu
#define ZL_C3_I2C_CMD_ACK_EN_SHIFT 8u
#define ZL_C3_I2C_CMD_ACK_EXP_SHIFT 9u
#define ZL_C3_I2C_CMD_ACK_VAL_SHIFT 10u
#define ZL_C3_I2C_CMD_OP_CODE_SHIFT 11u
#define ZL_C3_I2C_CMD_OP_CODE_MASK 0x7u
#define ZL_C3_I2C_OP_RESTART 6u /* i2c_ll.h 的 I2C_LL_CMD_RESTART */
#define ZL_C3_I2C_OP_WRITE 1u   /* I2C_LL_CMD_WRITE */
#define ZL_C3_I2C_OP_READ 3u    /* I2C_LL_CMD_READ */
#define ZL_C3_I2C_OP_STOP 2u    /* I2C_LL_CMD_STOP */
#define ZL_C3_I2C_OP_END 4u     /* I2C_LL_CMD_END */
/* 时序寄存器字段宽度（`i2c_reg.h`：SCL_LOW_PERIOD/SCL_HIGH_PERIOD/SDA_HOLD/SDA_SAMPLE/
 * SCL_START_HOLD/SCL_RSTART_SETUP/SCL_STOP_HOLD/SCL_STOP_SETUP 都是 9 位 [8:0]，
 * SCL_WAIT_HIGH 是 7 位 [15:9]） */
#define ZL_C3_I2C_PERIOD_MASK 0x1FFu
#define ZL_C3_I2C_WAIT_HIGH_SHIFT 9u
#define ZL_C3_I2C_WAIT_HIGH_MASK 0x7Fu
#define ZL_C3_I2C_TO_VALUE_MASK 0x1Fu
#define ZL_C3_I2C_TO_EN_SHIFT 5u
/* 信号索引（`gpio_sig_map.h:87-90`；与 `i2c_periph.c` 的 `i2c_periph_signal[]` 同值） */
#define ZL_C3_I2C_SCL_IN_IDX 53u
#define ZL_C3_I2C_SDA_IN_IDX 54u
#define ZL_C3_I2C_SCL_OUT_IDX 53u
#define ZL_C3_I2C_SDA_OUT_IDX 54u
/* 系统时钟门（`system_reg.h` 的 `SYSTEM_I2C_EXT0_CLK_EN (BIT(7))`，复位值 **0** ⇒ 必须开） */
#define ZL_C3_SYSTEM_I2C_EXT0_CLK_EN (1u << 7)

/* ── SPI 的具名错误码（cgen 只需要 `ZL_SPI_OK` + `zl_spi_error_name()`）──────────
 * C3 会返回：NO_BUS / NOT_INIT / HZ / MODE / TIMEOUT_BSY。
 * **不产生**：TIMEOUT_TXE / TIMEOUT_RXNE / MODF / OVR —— C3 的 SPI 主机没有
 * 「发送空/接收满/MODF/OVR」这四个等待点（CPU 模式一次性搬 W0..W15，见 `spi_ll.h`）；
 * 保留名字只为词汇表与 F1 一致。 */
#define ZL_SPI_OK 0
#define ZL_SPI_ERR_NO_BUS (-1)
#define ZL_SPI_ERR_NOT_INIT (-2)
#define ZL_SPI_ERR_HZ (-3)
#define ZL_SPI_ERR_MODE (-4)
#define ZL_SPI_ERR_TIMEOUT_TXE (-5)
#define ZL_SPI_ERR_TIMEOUT_RXNE (-6)
#define ZL_SPI_ERR_TIMEOUT_BSY (-7)
#define ZL_SPI_ERR_MODF (-8)
#define ZL_SPI_ERR_OVR (-9)
#define ZL_SPI_MODE0 0u
#define ZL_SPI_MODE1 1u
#define ZL_SPI_MODE2 2u
#define ZL_SPI_MODE3 3u

/* SPI 的硬件上限：`SOC_SPI_MAXIMUM_BUFFER_SIZE (64)`（W0..W15 × 4 字节）。
 * 更长的传输由驱动**分块**（每块 ≤64 字节，同一条 CS 内），不分块就会静默丢字节。 */
#define ZL_C3_SPI_MAX_BYTES 64u
/* SPI 源时钟：XTAL 40 MHz（`CLK_GATE.MST_CLK_SEL = 0`，见文件头的说明） */
#define ZL_C3_SPI_SRC_HZ ZL_C3_XTAL_HZ

/* SPI 时钟寄存器（`spi_reg.h` 的 `SPI_CLKCNT_N [17:12]`/`SPI_CLKCNT_H [11:6]`/
 * `SPI_CLKCNT_L [5:0]`/`SPI_CLKDIV_PRE [21:18]`/`SPI_CLK_EQU_SYSCLK [31]`）。 */
#define ZL_C3_SPI_CLOCK_CLKCNT_L_SHIFT 0u
#define ZL_C3_SPI_CLOCK_CLKCNT_L_MASK 0x3Fu
#define ZL_C3_SPI_CLOCK_CLKCNT_H_SHIFT 6u
#define ZL_C3_SPI_CLOCK_CLKCNT_H_MASK 0x3Fu
#define ZL_C3_SPI_CLOCK_CLKCNT_N_SHIFT 12u
#define ZL_C3_SPI_CLOCK_CLKCNT_N_MASK 0x3Fu
#define ZL_C3_SPI_CLOCK_CLKDIV_PRE_SHIFT 18u
#define ZL_C3_SPI_CLOCK_CLKDIV_PRE_MASK 0xFu
#define ZL_C3_SPI_CLOCK_EQU_SYSCLK_SHIFT 31u

/* SPI 时钟分频：**逐行**照 esp-idf `spi_ll_master_cal_clock()`（duty_cycle = 128）。
 *
 * 硬件：SCLK = src / (pre × n)，pre ∈ 1..16、n ∈ 2..64，写进寄存器的都是「值 - 1」。
 * 厂商的做法是**穷举 n**（2..64）、对每个 n 取 `pre = round((src/n)/hz)` 并夹到 1..16，
 * 选误差最小的那个（`errval <= besterr` ⇒ 平手时取更大的 n，占空比分辨率更好）。
 *
 * 返回 = CLOCK 寄存器的值；**0 = 不可表示**（`hz` 为 0、超过 src/2、或低于 src/1024）。
 * 这两个边界是"硬件能配出来"的边界（pre=16,n=64 ⇒ src/1024；pre=1,n=2 ⇒ src/2），不是拍的。
 * 本包**不用** `CLK_EQU_SYSCLK`（直通源时钟）：它要求 hz > 3/4×源时钟，而过 GPIO matrix 的
 * SCLK 上限本包压到 src/2（矩阵路由的时序未验证），所以那一支永远走不到。 */
static inline uint32_t zl_c3_spi_clock_reg(uint32_t src_hz, uint32_t hz) {
  if (hz == 0u || src_hz == 0u) {
    return 0u;
  }
  if (hz > src_hz / 2u || hz < src_hz / 1024u) {
    return 0u;
  }
  uint32_t best_n = 0u;
  uint32_t best_pre = 0u;
  uint32_t best_err = 0xFFFFFFFFu;
  for (uint32_t n = 2u; n <= 64u; n++) {
    /* pre = round((src/n)/hz)，全部用整数（先乘 2 再除，避免浮点） */
    uint32_t pre = (src_hz / n + hz / 2u) / hz;
    if (pre == 0u) {
      pre = 1u;
    }
    if (pre > 16u) {
      pre = 16u;
    }
    uint32_t f = src_hz / (pre * n);
    uint32_t err = (f > hz) ? (f - hz) : (hz - f);
    if (err <= best_err) { /* 平手取更大的 n（厂商的同一口径） */
      best_err = err;
      best_n = n;
      best_pre = pre;
    }
  }
  if (best_n == 0u) {
    return 0u;
  }
  uint32_t duty = 128u; /* 50%：h = round(duty*n/256) = (128n+127)/256 */
  uint32_t h = (duty * best_n + 127u) / 256u;
  if (h == 0u) {
    h = 1u;
  }
  return ((best_pre - 1u) << ZL_C3_SPI_CLOCK_CLKDIV_PRE_SHIFT) |
         (((best_n - 1u) & ZL_C3_SPI_CLOCK_CLKCNT_N_MASK) << ZL_C3_SPI_CLOCK_CLKCNT_N_SHIFT) |
         (((h - 1u) & ZL_C3_SPI_CLOCK_CLKCNT_H_MASK) << ZL_C3_SPI_CLOCK_CLKCNT_H_SHIFT) |
         (((best_n - 1u) & ZL_C3_SPI_CLOCK_CLKCNT_L_MASK) << ZL_C3_SPI_CLOCK_CLKCNT_L_SHIFT);
}

/* 从 CLOCK 寄存器值反算实际 SCLK（**只给断言/日志用**：`zl_spi_error_name` 之外不参与逻辑）。
 * 与 `zl_c3_spi_clock_reg()` 互逆（`equ_sysclk` 档返回 src）。 */
static inline uint32_t zl_c3_spi_eff_hz(uint32_t src_hz, uint32_t reg) {
  if ((reg & (1u << ZL_C3_SPI_CLOCK_EQU_SYSCLK_SHIFT)) != 0u) {
    return src_hz;
  }
  uint32_t pre = ((reg >> ZL_C3_SPI_CLOCK_CLKDIV_PRE_SHIFT) & ZL_C3_SPI_CLOCK_CLKDIV_PRE_MASK) + 1u;
  uint32_t n = ((reg >> ZL_C3_SPI_CLOCK_CLKCNT_N_SHIFT) & ZL_C3_SPI_CLOCK_CLKCNT_N_MASK) + 1u;
  return src_hz / (pre * n);
}

/* SPI 的寄存器位号/信号索引（来源：`spi_reg.h` 的 `SPI_*_S/V` 与 `gpio_sig_map.h`）。 */
#define ZL_C3_SPI_CMD_USR_SHIFT 24u
#define ZL_C3_SPI_CMD_UPDATE_SHIFT 23u
#define ZL_C3_SPI_USER_DOUTDIN_SHIFT 0u
#define ZL_C3_SPI_USER_CK_OUT_EDGE_SHIFT 9u
#define ZL_C3_SPI_USER_USR_MOSI_SHIFT 27u
#define ZL_C3_SPI_USER_USR_MISO_SHIFT 28u
#define ZL_C3_SPI_CTRL_WR_BIT_ORDER_SHIFT 26u
#define ZL_C3_SPI_CTRL_RD_BIT_ORDER_SHIFT 25u
#define ZL_C3_SPI_MISC_CS0_DIS_SHIFT 0u
#define ZL_C3_SPI_MISC_CS_DIS_MASK 0x3Fu /* CS0..CS5 六位 */
#define ZL_C3_SPI_MISC_CK_IDLE_EDGE_SHIFT 29u
#define ZL_C3_SPI_MISC_CS_KEEP_ACTIVE_SHIFT 30u
#define ZL_C3_SPI_MS_DLEN_MASK 0x3FFFFu /* [17:0] = bitlen - 1 */
#define ZL_C3_SPI_INT_TRANS_DONE_SHIFT 12u
#define ZL_C3_SPI_CLK_GATE_CLK_EN_SHIFT 0u
#define ZL_C3_SPI_CLK_GATE_MST_CLK_ACTIVE_SHIFT 1u
#define ZL_C3_SPI_CLK_GATE_MST_CLK_SEL_SHIFT 2u
/* 信号索引（`gpio_sig_map.h:96-101`；与 `spi_periph.c` 的 `spi_periph_signal[1]` 同值）*/
#define ZL_C3_SPI_CLK_OUT_IDX 63u
#define ZL_C3_SPI_Q_IN_IDX 64u
#define ZL_C3_SPI_D_OUT_IDX 65u
/* 系统时钟门（`system_reg.h`：`SYSTEM_SPI2_CLK_EN (BIT(6))` 复位 **1**，
 * `SYSTEM_SPI2_DMA_CLK_EN (BIT(22))` 复位 **1** —— 本包仍显式置位，不靠复位值） */
#define ZL_C3_SYSTEM_SPI2_CLK_EN (1u << 6)

/* ── ADC（ADC1、单次、轮询）────────────────────────────────────────────────
 *
 * 通道表（`soc/esp32c3/include/soc/adc_channel.h` 逐行）：
 *   `ADC1_GPIO0_CHANNEL 0` … `ADC1_GPIO4_CHANNEL 4`（即 **GPIO0..4 = ADC1_CH0..4**）
 *   `ADC2_GPIO5_CHANNEL 0`（GPIO5 = ADC2_CH0）
 * **本包只实现 ADC1**：ADC2 要过仲裁器（`adc_ll_set_arbiter_work_mode()` /
 * `adc_ll_set_arbiter_priority()` / `APB_ADC_ARB_CTRL` 的 grant force）且与 WiFi 共用，
 * 本机没有可验证的依据 ⇒ GPIO5 **不标 `Adc`**、也不实现（点名缺，不假装）。
 *
 * 衰减：`adc_oneshot_ll_set_atten()` 写 `ONETIME_SAMPLE.ONETIME_ATTEN`（2 位，全通道共用）。
 * 语言层的 `Adc` 没有衰减参数 ⇒ 本包固定取 **12 dB**（码 3，esp-idf 的
 * `adc_oneshot_config_t.atten` 默认值 `ADC_ATTEN_DB_12`，量程最大）。
 *
 * **校准未实现**（如实登记）：ESP32-C3 的校准要写片内 REGI2C（`adc_ll_calibration_init()`
 * → `REGI2C_WRITE_MASK(I2C_SAR_ADC, ADC_SAR1_DREF_ADDR, 1)`）并用 eFuse 里的初始码
 * （`adc_ll_set_calibration_param()`）⇒ 需要 `regi2c_ctrl_ll.h` 的时序与 eFuse 布局，
 * 本批没有取到可验证的依据，**不写半个实现**。`zl_adc_read_pin()` 给的是**未校准的
 * 12 位原始值**（这一点写在函数注释与 SOURCE 里，不静默当成"已校准电压"）。 */
#define ZL_C3_ADC_ATTEN_DB12 3u /* adc_atten_t：ADC_ATTEN_DB_12 */
#define ZL_C3_ADC_MAX_CHANNEL 4u
#define ZL_C3_ADC_RESULT_MASK 0xFFFu /* 12 位（`adc_ll.h`：C3 的 oneshot 只支持 12 位） */
/* 时钟/时序默认值（`adc_ll.h` 的 `ADC_LL_CLKM_DIV_NUM_DEFAULT 15` / `..._DIV_B 1` /
 * `..._DIV_A 0` / `ADC_LL_FSM_RSTB_WAIT_DEFAULT 8` / `ADC_LL_FSM_START_WAIT_DEFAULT 5` /
 * `ADC_LL_FSM_STANDBY_WAIT_DEFAULT 100` / `ADC_LL_SAMPLE_CYCLE_DEFAULT 2` /
 * `ADC_LL_DIGI_SAR_CLK_DIV_DEFAULT 1`） */
#define ZL_C3_ADC_CLKM_DIV_NUM 15u
#define ZL_C3_ADC_CLKM_DIV_B 1u
#define ZL_C3_ADC_CLKM_DIV_A 0u
#define ZL_C3_ADC_FSM_RSTB_WAIT 8u
#define ZL_C3_ADC_FSM_START_WAIT 5u
#define ZL_C3_ADC_FSM_STANDBY_WAIT 100u
#define ZL_C3_ADC_SAMPLE_CYCLE 2u
#define ZL_C3_ADC_SAR_CLK_DIV 1u
/* ADC 的寄存器位号（`apb_saradc_reg.h`：CTRL/CTRL2/FSM_WAIT/ONETIME_SAMPLE/INT/CLKM_CONF）。 */
#define ZL_C3_ADC_CTRL_START_FORCE_SHIFT 0u
#define ZL_C3_ADC_CTRL_START_SHIFT 1u
#define ZL_C3_ADC_CTRL_SAR_CLK_GATED_SHIFT 6u
#define ZL_C3_ADC_CTRL_SAR_CLK_DIV_SHIFT 7u
#define ZL_C3_ADC_CTRL_SAR_CLK_DIV_MASK 0xFFu
#define ZL_C3_ADC_CTRL_XPD_SAR_FORCE_SHIFT 27u
#define ZL_C3_ADC_CTRL_XPD_SAR_FORCE_MASK 0x3u
#define ZL_C3_ADC_FSM_WAIT_XPD_SHIFT 0u
#define ZL_C3_ADC_FSM_WAIT_RSTB_SHIFT 8u
#define ZL_C3_ADC_FSM_WAIT_STANDBY_SHIFT 16u
#define ZL_C3_ADC_FSM_WAIT_MASK 0xFFu
#define ZL_C3_ADC_ONETIME_ATTEN_SHIFT 23u
#define ZL_C3_ADC_ONETIME_ATTEN_MASK 0x3u
#define ZL_C3_ADC_ONETIME_CHANNEL_SHIFT 25u
#define ZL_C3_ADC_ONETIME_CHANNEL_MASK 0xFu
#define ZL_C3_ADC_ONETIME_START_SHIFT 29u
#define ZL_C3_ADC_ONETIME_ADC2_SAMPLE_SHIFT 30u
#define ZL_C3_ADC_ONETIME_ADC1_SAMPLE_SHIFT 31u
#define ZL_C3_ADC_INT_ADC1_DONE_SHIFT 31u
#define ZL_C3_ADC_INT_ADC2_DONE_SHIFT 30u
#define ZL_C3_ADC_DATA_MASK 0x1FFFFu /* ADC1_DATA [16:0]（低 12 位有效） */
#define ZL_C3_ADC_CLKM_CONF_DIV_NUM_MASK 0xFFu
#define ZL_C3_ADC_CLKM_CONF_DIV_B_SHIFT 8u
#define ZL_C3_ADC_CLKM_CONF_DIV_A_SHIFT 14u
#define ZL_C3_ADC_CLKM_CONF_CLK_EN_SHIFT 20u
#define ZL_C3_ADC_CLKM_CONF_CLK_SEL_SHIFT 21u
#define ZL_C3_ADC_CLK_SEL_APB 2u /* `adc_ll_digi_clk_sel()` 原地写 2（"Only support APB"） */
#define ZL_C3_SYSTEM_APB_SARADC_CLK_EN (1u << 28) /* 复位值 1；仍显式置位 */

/* 引脚 → ADC1 通道（纯函数；返回 -1 = 该脚没有 ADC1 通道 ⇒ 调用方点名停机）。
 * 只认 GPIO0..4（`adc_channel.h` 的 `ADC1_GPIO0_CHANNEL … ADC1_GPIO4_CHANNEL`）。 */
static inline int zl_c3_adc_channel(int gpio) {
  if (gpio < 0 || gpio > (int)ZL_C3_ADC_MAX_CHANNEL) {
    return -1;
  }
  return gpio;
}

/* ── 钩子原型（真机档 cgen 直接调；签名与 st/stm32f103c8t6 **完全一致**）──────── */

/* 微秒时基（SYSTIMER 16 MHz）。语言层 `us_now()` 的 glue 只做一次转发：
 * `u32 zl_us_now(void) { return zl_chip_us_now(); }`。**不提供假的回落**：
 * SYSTIMER 没在计数（读两次一样）就点名停机，绝不返回一个冻住的时刻。 */
uint32_t zl_chip_us_now(void);
/* 微秒忙等（语言层 `busy_wait_us`）。与 `zl_chip_us_now` **同一个计数器/同一条时间轴**，
 * 每块 ≤1ms（与 F1 同一条约定），块内用无符号差比较 ⇒ 回绕安全。 */
void zl_delay_us(uint32_t us);

/* I2C：主机、7 位地址、一次事务一条命令表（详见 registers.c 的 I2C 一节）。
 * `scl_port/scl_bit` 选总线（偶数号 SCL 脚；SDA = SCL+1，见文件头的"引脚约定"）。 */
void zl_i2c_init_pin(uint8_t scl_port, uint8_t scl_bit, uint32_t hz);
int zl_i2c_write_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *data,
                     uint16_t n);
int zl_i2c_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t *buf, uint16_t n);
int zl_i2c_write_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *w,
                          uint16_t wn, uint8_t *r, uint16_t rn);
int zl_i2c_probe_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7);
const char *zl_i2c_error_name(int code);

/* SPI：主机、8 位、全双工、模式 0..3、MSB first（语言层没有位序配置）。
 * `port/bit` 是 **SCK** 脚（偶数号）；MOSI = SCK+1、MISO = SCK+2。
 * 片选由调用方用普通 GPIO 驱动（语言层 `Spi.Master` 没有 CS 概念）——所以本包把硬件的
 * 六路 CS 全部关掉（`MISC.CS0_DIS..CS5_DIS = 1`），不与用户脚抢。 */
void zl_spi_init_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t mode, uint8_t lsb_first);
int zl_spi_transfer_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint8_t *rx, uint16_t n);
int zl_spi_write_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint16_t n);
const char *zl_spi_error_name(int code);

/* ADC：ADC1、单次、12 位、轮询；`pull`/衰减固定（见上面的说明）。读回的是**未校准**原始值。 */
void zl_adc_init_pin(uint8_t port, uint8_t bit);
uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit);

/* ADC 扩展接口（2026-11-02）：可配分辨率（固定 12 位 → N<12 读回右移）；
 * **连续转换未实现**：`continuous != 0` 时点名停机（数字控制器/DMA 未取证）。语义见 `zl_rt.h`。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous);
uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits);

/* ── WiFi STA（`spec/stdlib.md` §2.6；语言层的 `Wifi` 种类落在这一套）────────────
 *
 * **为什么在这里而不是运行时**：`spec/stdlib.json` 的方法模板（`zl_wifi_scan(...)` 等）
 * 直接调这三处声明 —— 扫描/关联/取 IP 的调用序列是**芯片事实**（esp-idf 的 esp_wifi +
 * NVS + lwIP），与 UART/I²C/SPI 落在本包同一条规矩。实现见同目录 `wifi.c`。
 *
 * **单实例**：ESP32-C3 只有一个 WiFi 硬件（esp_wifi 是全局单例），所以入口**不带句柄**
 * （`{handle}` 不出现）—— 这点与 `zl_i2c_*` 的"引脚即总线"不同，别照抄。
 *
 * **错误一律具名状态码**（0 = `ZL_WIFI_OK`，非 0 具名）：语言层返回 `u32`，函数同时把
 * 失败原因打到串口 —— 既不静默，也不编一个"看起来成功"的 0。
 *
 * **凭据不进仓库**：`zl_wifi_join()` 的 SSID/密码来自**构建期**注入的宏
 * `ZL_WIFI_SSID` / `ZL_WIFI_PASS`（`zl build` 读同名环境变量，见 `crates/zl/src/main.rs`
 * 的 `wifi_credential_defines()`）；没注入就是**没有**这个宏，`join()` 返回
 * `ZL_WIFI_ERR_NO_CRED` 并点名「未注入凭据」。
 */
#define ZL_WIFI_OK 0u
/* 没有凭据：既没注入（`ZL_WIFI_SSID`/`ZL_WIFI_PASS`），实参也是空（首字节 0） */
#define ZL_WIFI_ERR_NO_CRED 1u
/* 初始化序列失败（nvs_flash_init / esp_netif_init / 事件循环 / esp_wifi_init / start） */
#define ZL_WIFI_ERR_INIT 2u
/* 实参不合法（缓冲太小 / `limit` = 0 / SSID 或密码超长）—— 拒绝而不是静默截断 */
#define ZL_WIFI_ERR_ARG 3u
/* 扫描失败（esp_wifi_scan_start / get_ap_num / get_ap_records 报错） */
#define ZL_WIFI_ERR_SCAN 4u
/* 关联失败（set_config / connect 报错，或 20 s 内没连上，或 10 s 内没拿到 DHCP 地址） */
#define ZL_WIFI_ERR_JOIN 5u
/* 断开失败（esp_wifi_disconnect 报错） */
#define ZL_WIFI_ERR_DISCONNECT 6u
/* 还没初始化就调了需要已初始化的入口（disconnect） */
#define ZL_WIFI_ERR_NOT_INIT 7u

/* `Wifi.scan` 的 `out_ssids` 缓冲**每格多少字节**：32 字节 SSID + 1 个 NUL。
 * 这是**语言层的契约**（ZL 没有字符串类型 ⇒ 调用方按 `u8[limit * 33]` 开缓冲、
 * 自己按这个步长取第 i 个 SSID）。改这个数就是改契约。 */
#define ZL_WIFI_SSID_STRIDE 33u
/* SSID / 密码的长度上限（802.11 的 SSID 是 32 字节；WPA2 口令 8..63 字节，
 * 而 `wifi_config_t.sta.password` 是 `uint8_t[64]`，见 esp_wifi 的类型定义）。 */
#define ZL_WIFI_SSID_MAX 32u
#define ZL_WIFI_PASS_MAX 63u

/* `Wifi.scan(out_ssids, out_rssis, out_n, limit) -> u32`（阻塞扫描；0 = 成功）。
 * 参数里的 `*_cap` 是**调用方缓冲的容量**（元素个数），cgen 由数组长度传进来：
 *   out_ssids 容量必须 ≥ limit × ZL_WIFI_SSID_STRIDE、out_rssis ≥ limit、out_n ≥ 1，
 *   否则返回 `ZL_WIFI_ERR_ARG`（不写越界、也不静默少写）。 */
uint32_t zl_wifi_scan(uint8_t *out_ssids, uint32_t out_ssids_cap, int16_t *out_rssis,
                      uint32_t out_rssis_cap, uint32_t *out_n, uint32_t out_n_cap, uint32_t limit);

/* `Wifi.join(ssid, pass) -> u32`：凭据优先级 = 构建期注入 > 实参（详见 wifi.c 的注释）。
 * 两者都没有 ⇒ `ZL_WIFI_ERR_NO_CRED`（并在串口点名「未注入凭据」）。 */
uint32_t zl_wifi_join(const uint8_t *ssid, uint32_t ssid_len, const uint8_t *pass,
                      uint32_t pass_len);

/* `Wifi.ip() -> u32`：IPv4 **四字节打包**（`a.b.c.d` = `(a<<24)|(b<<16)|(c<<8)|d`）；
 * 未拿到地址 ⇒ 0。 */
uint32_t zl_wifi_ip(void);
/* `Wifi.rssi() -> i32`：已连接 AP 的 RSSI（dBm，负值）；未连接 ⇒ 0（不编一个数）。 */
int32_t zl_wifi_rssi(void);
/* `Wifi.disconnect() -> u32`：断开当前关联（0 = 已断开；本就没连着也算 0）。 */
uint32_t zl_wifi_disconnect(void);

#endif /* ZL_ESP32C3_DRIVERS_H */
