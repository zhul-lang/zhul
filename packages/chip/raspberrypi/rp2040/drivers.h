/* drivers.h —— RP2040 的驱动契约（**手写**；寄存器映射见 registers.h）
 *
 * 分工（与 `st/stm32f103c8t6` 同款）：
 *   registers.h —— 外设基址/偏移/位域（由 `tools/gen-rp-registers.py` 从 pico-sdk 原文生成，勿手改）
 *   drivers.h   —— 引脚描述符、驱动原型、运行时挂钩的接管声明（手写）
 *   registers.c —— 驱动实现（手写：初始化序列、单次写、超时保护）
 *
 * **本包实现的**（本批从"只有 GPIO/节拍"扩到六路）：
 *   GPIO（输出/输入/上下拉/读回）、毫秒节拍（系统定时器 ALARM0）、
 *   **微秒时基与忙等**（系统定时器的 64 位 1 MHz 计数器）、
 *   **I2C 主机**（DW_apb_i2c v2.01）、**SPI 主机**（PL022）、**ADC**（SAR、12 位、单次）。
 * **本包没有实现的**：UART / PWM —— 见文件末尾的说明（用到会**链接期点名**报缺哪个符号，
 * 不会静默产出"编得过、上板不动"的固件）。
 *
 * 寄存器偏移/位号一律在 `periph.h`（手写、逐条标 `vendor/pico-sdk/…` 的**文件:行号**），
 * 引脚功能/时钟/语义一律标数据手册的**章节号 + PDF 页码**。本文件不写任何字面地址。
 */
#ifndef ZL_CHIP_DRIVERS_H
#define ZL_CHIP_DRIVERS_H

#include <stdint.h>

#include "periph.h" /* 本批新增：I2C/SPI/ADC 的寄存器与引脚功能表（手写，逐条带出处）*/
#include "registers.h"
#include "zl_rt.h" /* 芯片层是运行时支撑代码：用 zl_panic 做不静默失败 */

/* ── 运行时挂钩的接管声明（spec/packages.md §4.3）──────────────────────────
 *
 * 运行时只调用 `zl_chip_*`，不认识任何具体定时器。这里声明"这几项由本芯片包提供"，
 * 于是运行时那份 Arm 默认实现被条件编译掉 —— **少实现一个就会在链接期报出缺哪个符号**。 */
#define ZL_CHIP_OWNS_TICK 1  /* 节拍：系统定时器（1 MHz 微秒计数器）+ ALARM0 */
#define ZL_CHIP_OWNS_IRQ 1   /* 临界区：Cortex-M 的 PRIMASK（cpsid/cpsie） */
#define ZL_CHIP_OWNS_RESET 1 /* 软复位：AIRCR（与运行时默认写法相同，这里显式接管） */

void SysTick_Handler(void); /* 运行时在向量表里引用它；RP 上不会被触发（见 registers.c 的说明） */

/* 引脚描述符：RP 的 GPIO 只有一个端口，`port` 字段留着是为了与别的芯片包同一套原型。
 * `port` 取值见下面的宏；不是 "GPIO" 的 port 一律拒绝（不静默当成别的端口）。 */
#define ZL_PORT_GPIO 0u

typedef struct {
  uint8_t port;
  uint8_t bit;
} zl_pin_t;

/* ── GPIO ──────────────────────────────────────────────────────────────── */
void zl_gpio_init_pin(uint8_t port, uint8_t bit);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
/* 输入引脚：`pull` 取 `ZL_PULL_NONE/UP/DOWN`（zl_rt.h）；读的是 SIO 的 GPIO_IN（不是"上次写入值"） */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);

/* ── 节拍（系统定时器）──────────────────────────────────────────────────── */
/* `hz` 只接受 1000（运行时的节拍频率）；别的值点名 zl_panic，不静默按 1 kHz 跑。 */
void zl_chip_tick_init(uint32_t hz);
uint32_t zl_chip_tick_ms(void);

/* ── 中断控制器 ─────────────────────────────────────────────────────────── */
/* Cortex-M 的 NVIC：RP 与别的 M 核相同（PM0214 §4.4.5），所以这里只声明中断号的事实。 */
#define ZL_IRQ_TIMER0 0u /* RP2040: TIMER_IRQ_0；RP2350: TIMER0_IRQ_0（见 registers.h 的出处） */

/* ── 外设时钟基数（I2C 的 ic_clk / SPI 的 clk_peri）───────────────────────────
 *
 * 事实：数据手册 §4.3.1.2（p.440）逐字 ——「All clocks in the I2C controller are connected to
 * clk_sys, including ic_clk which is mentioned in later sections.」；§2.15.3.1 Table 205
 * （p.183）—— `clk_peri` 的描述是「Peripheral clock. Typically runs from clk_sys」，
 * `clk_sys` 的典型值 125 MHz、`clk_sys`/`clk_peri` 上限 133 MHz。
 * ⇒ I2C/SPI 的分频基数取**板级 sysclk**：`zl build` 从板级包的 `[clock]` 注入
 * `-DZL_CLOCK_SYSCLK_HZ=…`（每一个编译单元都能看到，见 crates/zl/src/main.rs）；
 * 没有板级包时退回芯片额定 133 MHz（`chip.toml` 的 `cpu_hz`，数据手册 §1.2）。
 *
 * ⚠ **点名缺口（不静默）**：本包**没有实现 RP 的时钟树**（XOSC→PLL_SYS→CLOCKS 那一套）。
 * Arm 运行时那份 `zl_clock_init` 是 STM32 的 RCC 序列，在 RP 上落在 PADS_QSPI 的窗口里
 * （0x40021000/0x40022000 不是 RP 的 RCC）——既不起作用也不损坏，**实际 clk_sys 是引导 ROM
 * 留下的值**。所以这里的分频公式本身是对的、基数用的是"板级声明的那个频率"；真片上的
 * SCL/SCLK **实际速率取决于板级时钟是否真被配上**（未验证，见 SOURCE §4「点名缺口」）。 */
#ifndef ZL_CLOCK_SYSCLK_HZ
#define ZL_RP_PERI_CLK_HZ 133000000u /* 芯片额定：数据手册 §1.2（p.10）"up to 133MHz" */
#else
#define ZL_RP_PERI_CLK_HZ ZL_CLOCK_SYSCLK_HZ
#endif

/* ── 具名错误码：**与 `st/stm32f103c8t6` 逐个同名同值**（语言层的 glue 按这些宏的
 * 名字/值做映射，少一个名字就会在真机档编不过）────────────────────────────────
 *
 * 为什么要分开：`-1` 让现场分不清"器件没应答"和"总线被我方等待逻辑等死"——前者查接线/地址，
 * 后者查时序/上拉。0 = 成功；负数 = 失败。**值与 F1 完全一致**（含每个码的语义），
 * 只是"哪个等待点会产出它"按 DW_apb_i2c 的实际寄存器事实改写（见 registers.c 的逐点注释）。 */
#define ZL_I2C_OK 0
#define ZL_I2C_ERR_NO_BUS (-1)        /* 该脚不是本包实现的 I2C SCL（见 zl_rp_i2c_pins）*/
#define ZL_I2C_ERR_NOT_INIT (-2)      /* IC_ENABLE.ENABLE = 0（没先 zl_i2c_init_pin）*/
#define ZL_I2C_ERR_HZ (-3)            /* 频率超出 10kHz..400kHz，或 SCL 计数不可表示 */
#define ZL_I2C_ERR_TIMEOUT_BUSY (-4)  /* 等 IC_STATUS.ACTIVITY = 0 超时（总线被占/上拉缺失）*/
#define ZL_I2C_ERR_TIMEOUT_START (-5) /* 等 IC_RAW_INTR_STAT.START_DET 超时（START 没发出去）*/
#define ZL_I2C_ERR_NACK_ADDR (-6)     /* TX_ABRT_SOURCE.ABRT_7B_ADDR_NOACK（从机无应答）*/
#define ZL_I2C_ERR_TIMEOUT_ADDR (-7)  /* 等地址字节被移出 IC_TXFLR = 0 超时 */
#define ZL_I2C_ERR_NACK_DATA (-8)     /* TX_ABRT_SOURCE.ABRT_TXDATA_NOACK（从机拒收数据）*/
#define ZL_I2C_ERR_TIMEOUT_TXE (-9)   /* 等 IC_STATUS.TFNF（发送 FIFO 不满）超时 */
#define ZL_I2C_ERR_TIMEOUT_BTF (-10)  /* 等 IC_STATUS.TFE（发送 FIFO 全空 = 最后一字节发完）超时 */
#define ZL_I2C_ERR_TIMEOUT_RXNE (-11) /* 等 IC_STATUS.RFNE（接收 FIFO 非空）超时 */
#define ZL_I2C_ERR_TIMEOUT_STOP (-12) /* 等 ACTIVITY = 0（STOP 之后）超时 */
#define ZL_I2C_ERR_BERR (-13)         /* 其它 TX_ABRT_SOURCE 中止（MASTER_DIS / *_NORSTRT …）*/
#define ZL_I2C_ERR_ARLO (-14)         /* TX_ABRT_SOURCE.ARB_LOST（仲裁丢失）*/
#define ZL_I2C_ERR_OVR (-15)          /* IC_RAW_INTR_STAT.RX_OVER（接收 FIFO 溢出）*/

#define ZL_SPI_OK 0
#define ZL_SPI_ERR_NO_BUS (-1)       /* 该脚不是本包实现的 SPI SCK（见 zl_rp_spi_pins）*/
#define ZL_SPI_ERR_NOT_INIT (-2)     /* SSPCR1.SSE = 0（没先 zl_spi_init_pin）*/
#define ZL_SPI_ERR_HZ (-3)           /* 频率为 0、比 clk_peri 快、或低于 clk_peri/(254×256) */
#define ZL_SPI_ERR_MODE (-4)         /* mode 不在 0..3 */
#define ZL_SPI_ERR_TIMEOUT_TXE (-5)  /* 等 SSPSR.TNF（发送 FIFO 不满）超时 */
#define ZL_SPI_ERR_TIMEOUT_RXNE (-6) /* 等 SSPSR.RNE（接收 FIFO 非空）超时 */
#define ZL_SPI_ERR_TIMEOUT_BSY (-7)  /* 等 SSPSR.BSY = 0（移位器空闲）超时 */
#define ZL_SPI_ERR_MODF (-8)         /* **本包不会产出**：PL022 没有 STM32 那种 MODF 位（见下）*/
#define ZL_SPI_ERR_OVR (-9)          /* SSPSR.RFF / 接收溢出（读得比硬件慢）*/

/* 错误码 → 可读名（日志/断言用；未知码返回 "?"）。**不返回 NULL**，调用方不必判空。
 * 名字与 F1 **逐字一致**（glue 与测试都按名字/宏名两边对账）。 */
const char *zl_i2c_error_name(int code);
const char *zl_spi_error_name(int code);

/* ── 纯换算函数（`static inline`：宿主上直接跑，断言不依赖硬件）──────────────────
 *
 * 为什么抽出来：分频/通道/换算这类式子**最容易被写错**，而它们完全不碰寄存器 ⇒ 抽成纯函数
 * 就能在宿主上逐条与**独立真值**对账（`crates/zl/tests/hal_rp.rs` 用 Rust 重算一遍，
 * 不是复用这里的式子）。实现里直接调它们，一套式子两份证据。 */

/* I2C 的 SCL 高/低计数 `IC_FS_SCL_HCNT` / `IC_FS_SCL_LCNT`，外加 `IC_FS_SPKLEN` 与
 * `IC_SDA_HOLD.SDA_TX_HOLD`。**口径照 pico-sdk `i2c_set_baudrate()`
 * （vendor/pico-sdk/hardware_i2c/i2c.c，逐行见 SOURCE §2.2）**：
 *   period = round(clk/hz)；lcnt = period×3/5；hcnt = period−lcnt；
 *   spklen = lcnt < 16 ? 1 : lcnt/16；hold = clk×3/10^7 + 1（300 ns，`hz < 1MHz` 档）。
 * 返回 1 = 可表示；0 = 不可表示（hcnt < 8、lcnt < 8、超出 16 位、或 hold > lcnt−2）。
 *
 * **已知误差（与 pico-sdk 同款，不假装修掉）**：pico-sdk 在这一段的注释里逐字写着
 * 「TODO there are some subtleties to I2C timing which we are completely ignoring here」——
 * 数据手册 §4.3.14.1（p.459）说明 `*_LCNT` 实际是 `tLOW = LCNT+1`、
 * `tHIGH = HCNT + SPKLEN + 7`（含数字滤波与逻辑延迟），本实现**没有**做这两个补偿
 * （与 pico-sdk 一致），所以实际 SCL 会**略低于**请求值。这是登记在案的缺口，不是"算对了"。 */
static inline int zl_rp_i2c_counts(uint32_t clk_hz, uint32_t hz, uint32_t *hcnt, uint32_t *lcnt,
                                   uint32_t *spklen, uint32_t *sda_hold) {
  if (hz == 0u || clk_hz == 0u) {
    return 0;
  }
  uint32_t period = (clk_hz + hz / 2u) / hz;
  uint32_t l = period * 3u / 5u;
  uint32_t h = period - l;
  if (h < 8u || l < 8u || h > 0xFFFFu || l > 0xFFFFu) {
    return 0;
  }
  uint32_t hold = ((clk_hz * 3u) / 10000000u) + 1u; /* 300 ns ⇒ 3/10^7 秒 */
  if (hold > (l - 2u)) {
    return 0;
  }
  *hcnt = h;
  *lcnt = l;
  *spklen = (l < 16u) ? 1u : (l / 16u);
  *sda_hold = hold;
  return 1;
}

/* SPI 的 SCLK 分频：`SCLK = clk_peri / (CPSDVSR × (1 + SCR))`，CPSDVSR 是 **2..254 的偶数**、
 * SCR 是 0..255（数据手册 §4.4 的 `SSPCPSR.CPSDVSR` / `SSPCR0.SCR` 字段）。
 * 口径照 pico-sdk `spi_set_baudrate()`（vendor/pico-sdk/hardware_spi/spi.c）：
 *   ① prescale = 最小的偶数 2..254 使 `clk < prescale×256×hz`；
 *   ② postdiv = 1..256 中最大的使 `clk / (prescale×postdiv) <= hz`。
 * 返回 1 = 可表示（`*cpsdvsr` = CPSDVSR，`*scr` = postdiv−1）；0 = 不可表示（hz=0 / hz>clk / 太低）。 */
static inline int zl_rp_spi_div(uint32_t clk_hz, uint32_t hz, uint32_t *cpsdvsr, uint32_t *scr) {
  if (hz == 0u || clk_hz == 0u || hz > clk_hz) {
    return 0;
  }
  uint32_t pre = 2u;
  for (; pre <= 254u; pre += 2u) {
    /* pico-sdk 写的是 `freq_in < prescale * 256 * (uint64_t) baudrate`（64 位乘，为了不溢出）；
     * 这里换成等价的整数除法：正整数下 `clk/(pre*256) < hz` ⟺ `clk < pre*256*hz`，
     * 且 `pre*256 ≤ 65024` **不会**溢出 u32 ⇒ M0+ 上不必拉 64 位乘法助手。 */
    if (clk_hz / (pre * 256u) < hz) {
      break;
    }
  }
  if (pre > 254u) {
    return 0;
  }
  uint32_t post = 256u;
  for (; post > 1u; post--) {
    if (clk_hz / (pre * (post - 1u)) > hz) {
      break;
    }
  }
  *cpsdvsr = pre;
  *scr = post - 1u;
  return 1;
}

/* 12 位 ADC 原始码 → 毫伏。除数 4096（= 2^12）的推导与出处见 `periph.h` 的
 * `ZL_RP_ADC_FULL_SCALE`（数据手册 §4.9.5 的 891 ↔ 20.1 °C 例子可反算）。
 * 换算**截断**到毫伏；`vref_mV` 是调用方给的参考电压（手册 §4.9 的注：ADC 输入上限由
 * **IOVDD** 决定，不是 ADC_AVDD ⇒ 参考电压不是芯片事实，必须由板级给）。 */
static inline uint32_t zl_rp_adc_mv(uint32_t raw, uint32_t vref_mv) {
  return ((raw & ZL_RP_ADC_RESULT_BITS) * vref_mv) / ZL_RP_ADC_FULL_SCALE;
}

/* ── 引脚 → 总线（**逐脚按数据手册 §1.4.3 Table 2 核对**，不靠"相邻脚"推）─────
 *
 * 语言层只写一个脚（`periph bus: I2c.Master on chip.gpioN`），`zl_i2c_*_pin` 的第一个参数
 * 就是**SCL**（与 STM32F1/ESP32-C3 同一语义）。本包在这个前提下按**本芯片的功能表**
 * 逐脚核对出 SDA / MOSI / MISO，返回**实例号**（1 = 实例 0、2 = 实例 1）；0 = 该脚不行。
 *
 * · I2C：`zl_rp_i2c_pins(scl, &sda)` —— 数据手册 Table 2 的 F3 列里 I2C 的 SDA 在**偶数**脚、
 *   SCL 在**奇数**脚，且相邻两脚属于**同一个实例**（0/1 = I2C0、2/3 = I2C1、4/5 = I2C0 …）
 *   ⇒ **SDA = SCL − 1**，且 SCL 必须是奇数脚。**反例（会被点名拒绝）**：SCL = GPIO0
 *   （表里它是 I2C0 **SDA**，不是 SCL）、SCL = GPIO2（表里是 I2C1 **SDA**）。
 *   **注意**：ESP32-C3 的约定是"SCL ⇒ SDA = SCL+1"；在 RP 上那会跨到**另一个实例**
 *   （GPIO1 = I2C0 SCL、GPIO2 = I2C1 SDA）——**物理上不可能是同一条总线**，
 *   所以本包按 RP 的功能表把方向定为 −1，并把"为什么不是 +1"写在这里与 SOURCE 里。
 * · SPI：`zl_rp_spi_pins(sck, &mosi, &miso)` —— Table 2 的 F1 列里每个实例的
 *   `RX/CSn/SCK/TX` 四脚是固定的一组；本包要求 **MOSI = SCK+1**（表里必须是同一实例的 `TX`）、
 *   **MISO = SCK+2**（同实例的 `RX`）。60 脚表上只有 4 个 SCK 脚满足（GPIO2/10/18/26）；
 *   GPIO6/14/22 的 `SCK+2` 落到**另一个实例的 RX**，GPIO 表上不成立 ⇒ 点名拒绝。
 * · ADC：`zl_rp_adc_channel(gpio)` —— 只有 GPIO26..29 = AINSEL 0..3（手册 §4.9.2.1 p.559），
 *   别的脚返回 −1。 */
int zl_rp_i2c_pins(uint32_t scl, uint32_t *sda);
int zl_rp_spi_pins(uint32_t sck, uint32_t *mosi, uint32_t *miso);
int zl_rp_adc_channel(uint32_t gpio);

/* ── I2C（主机、7 位地址、DW_apb_i2c）────────────────────────────────────────
 *
 * `scl_port/scl_bit` 选总线（与别的芯片包同一原型）；SDA/MOSI/MISO 由本包按功能表一起配。
 * 地址是 **7 位**（不左移），驱动内部拼成 `addr7 << 1 | 方向`（手册 §4.3.6.2.1 p.447）。
 *
 * `zl_i2c_init_pin` 做四件事（逐条照 pico-sdk `i2c_init` / `i2c_set_baudrate`）：
 *   ① 复位 + 放行该实例（`RESETS.RESET` 的 SET/CLR 别名 + 等 `RESET_DONE`）；
 *   ② `IC_CON` = 主机 + Fast 模式 + RESTART_EN + SLAVE_DISABLE + TX_EMPTY_CTRL；
 *   ③ `IC_FS_SCL_HCNT/LCNT`、`IC_FS_SPKLEN`、`IC_SDA_HOLD` 由 `zl_rp_i2c_counts` 算；
 *   ④ 两个脚走 FUNCSEL = I2C，焊盘按手册 §4.3.1.3（p.440）配"上拉 + 限摆率 + 施密特"。
 * 频率只接受 **10 kHz..400 kHz**（越界点名停机；`bad-hz` 由 `zl_rp_i2c_counts` 的 0 返回给出）。
 *
 * 每个等待点一个具名错误码（与 F1 的 15 个同名同值）；**不静默**：超时/NACK/仲裁/溢出分得开。 */
void zl_i2c_init_pin(uint8_t scl_port, uint8_t scl_bit, uint32_t hz);
int zl_i2c_write_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *data,
                     uint16_t n);
int zl_i2c_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t *buf, uint16_t n);
/* 「写若干字节 → **重复起始** → 读若干字节 → 停止」：语言层 `I2c.Master.write_read`。
 * `w == NULL && wn == 0` 退化成纯读；`r == NULL || rn == 0` 退化成纯写（与 F1 同一约定）。 */
int zl_i2c_write_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *w,
                          uint16_t wn, uint8_t *r, uint16_t rn);
/* 地址探测（语言层 `I2c.Master.probe`）。返回 1 = 有应答、0 = 无应答（NACK，**这是答案**）、
 * 负数 = 别的具名失败。
 * ⚠ 事务形状与 F1/C3 **不完全相同**：DW_apb_i2c 的写命令**自带 1 个数据字节**，
 * 没法只发 `S + addrW + P` ⇒ 本包的 probe 是 `S + addrW + 0x00 + P`（器件会不会因此
 * 产生副作用取决于器件；bme280 的寄存器指针会被置 0）。这是 IP 的能力边界，登记在此。 */
int zl_i2c_probe_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7);

/* ── SPI（主机、8 位、全双工、PL022）─────────────────────────────────────────
 *
 * `port/bit` 是 **SCK** 脚（与 STM32F1/ESP32-C3 同语义）；MOSI/MISO 按 `zl_rp_spi_pins` 配。
 * `mode` 取 `ZL_SPI_MODE0..3`（bit0 = CPHA、bit1 = CPOL —— 与 F1 的宏定义**同值**：
 * PL022 的 `SPO`=CPOL、`SPH`=CPHA，见 periph.h 的位号）；`lsb_first != 0` 走 LSB 先出。
 * 分频 `SCLK = clk_peri / (CPSDVSR × (1+SCR))`，由 `zl_rp_spi_div` 算，不可表示 → 点名停机。
 *
 * **片选**：语言层的 `Spi.Master` 没有 CS 概念（驱动包自己拿一根 GPIO 当 CS，见
 * `winbond/w25q64`）⇒ 本包不碰任何 CS 脚，两次 `transfer` 之间总线空闲（块间会有短暂停）。
 * `zl_spi_transfer_pin` 的 `tx`/`rx` 都可为 NULL（`tx == NULL` 时发 0xFF ——「只读时钟」）。
 * 传输**不分块**：PL022 的 FIFO 只有 8 深，本包用"发一个收一个"的流水线，
 * 任意长度都不会溢出（见 registers.c 的 `ZL_RP_SPI_RX_WINDOW`）。 */
#define ZL_SPI_MODE0 0u /* CPOL=0 CPHA=0 */
#define ZL_SPI_MODE1 1u /* CPOL=0 CPHA=1 */
#define ZL_SPI_MODE2 2u /* CPOL=1 CPHA=0 */
#define ZL_SPI_MODE3 3u /* CPOL=1 CPHA=1 */

void zl_spi_init_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t mode, uint8_t lsb_first);
int zl_spi_transfer_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint8_t *rx, uint16_t n);
int zl_spi_write_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint16_t n); /* 丢掉回读 */

/* ── ADC（SAR、12 位、单次、轮询）────────────────────────────────────────────
 *
 * 只有 GPIO26..29（AINSEL 0..3，手册 §4.9.2.1 p.559）。`zl_adc_init_pin` 做三件事：
 *   ① 复位 + 放行 ADC 块（照 pico-sdk `adc_init` 的 `reset_unreset_block_wait(RESET_ADC)`）；
 *   ② `CS.EN = 1` 并等 `CS.READY`（手册 §4.9.2.1：写完 EN 后几个时钟就绪，**电源上电序列**）；
 *   ③ 该脚的焊盘：**数字功能必须关**（手册 §4.9 的注逐字：「the pin's digital functions must be
 *      disabled by setting IE low and OD high in the pin's pad control register」）⇒ IE=0、OD=1。
 * `zl_adc_read_pin` 照 pico-sdk `adc_read()`：写 `CS.AINSEL` → 清/置 `CS.START_ONCE` →
 * 等 `CS.READY` → 读 `RESULT[11:0]`。转换超时**点名停机**（不返回假数据）。
 * **未校准**：RP 的 ADC 出厂校准值在 OTP/工厂测试里，本包没有取到可验证的布局 ⇒ 读回的是
 * **原始 12 位码**；换算成电压请用 `zl_rp_adc_mv()`（除数 4096，出处见 periph.h）。 */
void zl_adc_init_pin(uint8_t port, uint8_t bit);
uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit);

/* ADC 扩展接口（2026-11-02）：可配分辨率 + 连续转换；语义见 `zl_rt.h`。
 * 本包实现：固定 12 位（N<12 时读回右移取高位）、连续转换走 `CS.START_MANY`。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous);
uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits);

/* ── 微秒时基与忙等（系统定时器 1 MHz 计数器）───────────────────────────────
 *
 * 事实：数据手册 §4.6.1（p.534）逐字「A single 64-bit counter, incrementing once per
 * microsecond」⇒ **不需要 DWT**（而且 Cortex-M0+ 本来就没有 DWT 周期计数器）。
 * 计数器地址 `TIMER0_BASE + TIMERAWL`（`registers.h` 的 `ZL_RP_TIMER_TIMERAWL` 0x28，
 * 出处 pico-sdk `hardware/regs/timer.h` L143）：`TIMERAWL` 是那 64 位计数器的**低 32 位**、
 * 一次 32 位读是原子的 ⇒ `us_now()` 直接读它，**不需要**把 64 位拼起来。
 * 因此本包**不发出** 64 位加/减/移位 ⇒ M0+ 上不需要 `__aeabi_llsl/llsr/lasr`
 * （这三个助手本仓库的运行时也没有提供；实证见 `crates/zl/tests/hal_rp.rs` 的
 * "两目标 `llvm-nm -u` 为空 + 产物里没有 `__aeabi_ll*`"断言）。
 *
 * 语义（与语言层一致，别在这里"顺手修"）：**32 位无符号回绕**（2^32 µs ≈ 71.6 分钟一次），
 * 两个时刻的间隔一律用无符号差（语言层是 `us_since`）；本包不额外维护"防回绕"状态。
 * 高 32 位（`TIMERAWL` 的姊妹寄存器）**没有**被读 ⇒ 64 位回绕对本包不可见，也不影响差值。
 *
 * 名字为什么带 `zl_chip_` 前缀：语言层符号叫 `zl_us_now`（cgen 的 glue 提供），
 * 芯片钩子若同名，glue 就变成 `zl_us_now() { return zl_us_now(); }` —— 自己调自己。 */
uint32_t zl_chip_us_now(void);
void zl_delay_us(uint32_t us);

/* ── 未实现的外设（**如实声明**，不留空壳）──────────────────────────────────
 *
 * 本包**没有** UART 与 PWM 的驱动（各自的寄存器表本可以从同一批 pico-sdk 原文生成，但
 * 波特率/分数分频、PWM 的分数分频与相位、以及 UART 的 FIFO 阈值必须逐条对着手册写，
 * 本轮没做 ⇒ 这里不声明那些原型）：
 *   - 板级包若把某个 periph 绑到 `Uart` / `Pwm` 引脚，编译出的 C 会引用
 *     `zl_uart_init_pin` / `zl_pwm_init_pin` / … ⇒ **链接期点名缺哪个符号**（可定位），
 *     而不是"编得过、上板不动作"。
 *   - 也就是说：本包当前支持 **GPIO / 节拍 / µs / I2C / SPI / ADC**。这是范围，不是遗漏。
 */
#endif /* ZL_CHIP_DRIVERS_H */

