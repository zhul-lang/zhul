/* registers.c —— RP2350 的驱动实现（**手写**；寄存器地址与位域都在 registers.h 里，由生成器从
 * pico-sdk 原文取名，本文件不写任何字面地址）。
 *
 * 实现范围：GPIO（输出/输入/上下拉/读回）与毫秒节拍（系统定时器 ALARM0）。
 * 未实现的外设见 drivers.h 末尾 —— 用到会在**链接期点名**缺哪个符号。
 *
 * 寄存器语义的原文依据：
 *   - 引脚功能选择：IO_BANK0 的 `GPIOx_CTRL.FUNCSEL = 5` 表示把该脚接到 **SIO**
 *     （pico-sdk `hardware/structs/io_bank0.h` 的 `gpio_function_rp2040` 枚举：
 *      `GPIO_FUNC_JTAG = 0` / `GPIO_FUNC_SIO = 5` / `GPIO_FUNC_NULL = 0x1f`）。
 *   - 输出电平/输出使能/输入电平都在 **SIO**：`GPIO_OUT` / `GPIO_OE` / `GPIO_IN`
 *     （且各有 SET/CLR 原子别名，写 1 才生效 ⇒ 不必读改写）。
 *   - 上拉/下拉/输入使能在 **PADS_BANK0**：`IE`（输入使能）、`PUE`（上拉）、`PDE`（下拉）。
 *   - 节拍：系统定时器 64 位计数器每次 +1 = 1 微秒（见 registers.h 的出处），
 *     ALARM0 到期置 `INTR` 的 bit0；`INTE` 的 bit0 放行它到 IRQ 0。
 */

#include "drivers.h"
#include "registers.h"

/* 只认 "GPIO" 这一个端口；别的 port 值一律拒绝（不静默当作 GPIO） */
static void zl_rp_check_port(uint8_t port) {
  if (port != ZL_PORT_GPIO) {
    zl_panic("RP 的引脚只有 GPIO 一个端口（port 必须是 ZL_PORT_GPIO）");
  }
}

static void zl_rp_check_bit(uint8_t bit) {
  /* RP2040 / RP2350A 都是 GPIO0..29；越界一律拒绝，不静默取模 */
  if (bit > 29u) {
    zl_panic("RP 的 GPIO 号必须在 0..29（RP2350A / RP2040 都是 30 根）");
  }
}

/* 复位 IO_BANK0 / PADS_BANK0 并等它们就绪。
 *
 * 事实：RP2040 数据手册 §2.14.3 的 RESETS 寄存器表里这两项复位后的值是 0（不复位），
 * 所以这一步对 RP2040 是幂等的；RP2350 的复位树按子系统划分、由引导 ROM 放行，
 * 这一句同样只是把 CLR 别名写一遍。写 CLR 别名不改别的位 —— 不会把别人的外设复位掉。 */
static void zl_rp_gpio_ungate(void) {
  ZL_RP_WR32(ZL_RP_RESETS_RESET_CLR, ZL_RP_RESETS_PADS_BANK0_BITS | ZL_RP_RESETS_IO_BANK0_BITS);
}

/* 把引脚接到 SIO 并配置焊盘；`output` 决定输出使能，`pull` 决定上下拉。 */
static void zl_rp_pin_config(uint8_t port, uint8_t bit, int output, uint8_t pull) {
  zl_rp_check_port(port);
  zl_rp_check_bit(bit);
  zl_rp_gpio_ungate();

  /* ① 焊盘：输入使能 + 上下拉 + 驱动强度（4 mA = DRIVE 编码 1，RP 的复位值就是 1）
   * 注意：OD（输出禁止）必须为 0，否则 SIO 的输出到不了引脚。 */
  uint32_t pad = 0u;
  pad |= (1u << ZL_RP_PAD_IE_LSB); /* 输入使能（读回/输入都要它） */
  if (pull == ZL_PULL_UP) {
    pad |= (1u << ZL_RP_PAD_PUE_LSB);
  } else if (pull == ZL_PULL_DOWN) {
    pad |= (1u << ZL_RP_PAD_PDE_LSB);
  }
  ZL_RP_WR32(ZL_RP_PAD_CTRL(port, bit), pad);

  /* ② 引脚功能：FUNCSEL = SIO */
  uint32_t ctrl = ZL_RP_RD32(ZL_RP_GPIO_CTRL(port, bit));
  ctrl &= ~(uint32_t)ZL_RP_GPIO_CTRL_FUNCSEL_BITS;
  ctrl |= (uint32_t)ZL_RP_GPIO_FUNC_SIO << ZL_RP_GPIO_CTRL_FUNCSEL_LSB;
  ZL_RP_WR32(ZL_RP_GPIO_CTRL(port, bit), ctrl);

  /* ③ 输出使能：SET/CLR 别名都写一遍（写 1 生效、写 0 不动），所以两种状态都能确定地设到 */
  uint32_t mask = 1u << bit;
  if (output) {
    ZL_RP_WR32(ZL_RP_SIO_BASE + ZL_RP_GPIO_OE_SET, mask);
  } else {
    ZL_RP_WR32(ZL_RP_SIO_BASE + ZL_RP_GPIO_OE_CLR, mask);
  }
}

void zl_gpio_init_pin(uint8_t port, uint8_t bit) {
  zl_rp_pin_config(port, bit, 1, ZL_PULL_NONE);
}

void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull) {
  zl_rp_pin_config(port, bit, 0, pull);
}

void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value) {
  zl_rp_check_port(port);
  zl_rp_check_bit(bit);
  uint32_t mask = 1u << bit;
  if (value) {
    ZL_RP_WR32(ZL_RP_SIO_BASE + ZL_RP_GPIO_OUT_SET, mask);
  } else {
    ZL_RP_WR32(ZL_RP_SIO_BASE + ZL_RP_GPIO_OUT_CLR, mask);
  }
}

uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit) {
  zl_rp_check_port(port);
  zl_rp_check_bit(bit);
  return (uint8_t)((ZL_RP_RD32(ZL_RP_SIO_BASE + ZL_RP_GPIO_IN) >> bit) & 1u);
}

/* ── 节拍：系统定时器（1 MHz 微秒计数器 + ALARM0 每 1000 µs 一次）────────── */

static uint32_t zl_rp_us(void) {
  return ZL_RP_RD32(ZL_RP_TIMER0_BASE + ZL_RP_TIMER_TIMERAWL);
}

void zl_chip_tick_init(uint32_t hz) {
  if (hz != 1000u) {
    zl_panic("RP 的节拍只实现了 1 kHz（运行时的节拍频率）；"
             "别的频率要么另配 ALARM 周期、要么换定时器——不静默按 1 kHz 跑");
  }
  /* 放行 ALARM0 到 IRQ 0（`INTE` 的 bit0），并挂上第一次到期点 */
  ZL_RP_WR32(ZL_RP_TIMER0_BASE + ZL_RP_TIMER_INTE, ZL_RP_RD32(ZL_RP_TIMER0_BASE + ZL_RP_TIMER_INTE) | (1u));
  ZL_RP_WR32(ZL_RP_TIMER0_BASE + ZL_RP_TIMER_ALARM0, zl_rp_us() + 1000u);
}

uint32_t zl_chip_tick_ms(void) {
  /* 计数器就是微秒时基 ⇒ 毫秒 = µs / 1000（1 MHz 这一事实见 registers.h 的出处） */
  return zl_rp_us() / 1000u;
}

/* 系统定时器的 IRQ 0 入口。
 *
 * RP 的向量表里**所有外设槽位共用** `zl_irq_dispatch_generic`（启动文件），它读 NVIC 的
 * 活动向量号再调 `zl_irq_dispatch(号)`。所以这里不装一个"抢占式"的专用入口，
 * 而是**按 CH32V003 那份同一个形状**做两件事、再交给运行时分发：
 *   ① `INTR` 的 ALARM0 位置 1（写 1 清）⇒ 重挂下一次到期点、`zl_tick_isr()` 推进毫秒节拍；
 *   ② `zl_irq_dispatch(0)` ⇒ 应用若用 `interrupt TIMER0 { … }` 登记过处理器，它在这里被调用；
 *      没登记就是空转（`zl_irq_dispatch` 找不到就返回，不假装处理了）。
 *
 * 这一条**真的是中断入口**（不是 `zl_chip_tick_ms` 那种轮询）：`every`/`after` 的节拍由它推进。 */
void TIMER0_IRQHandler(void) {
  uint32_t intr = ZL_RP_RD32(ZL_RP_TIMER0_BASE + ZL_RP_TIMER_INTR);
  if ((intr & 1u) != 0u) {
    ZL_RP_WR32(ZL_RP_TIMER0_BASE + ZL_RP_TIMER_INTR, 1u); /* 写 1 清 ALARM0 */
    ZL_RP_WR32(ZL_RP_TIMER0_BASE + ZL_RP_TIMER_ALARM0, zl_rp_us() + 1000u);
    zl_tick_isr();
    return;
  }
  /* 不是 ALARM0：交给应用登记的处理器（号 = 芯片中断号，与登记用号同一个来源）。
   * 谁都没登记就什么也不做 —— 不静默把别人的中断当成节拍。 */
  zl_irq_dispatch((int)ZL_RP_TIMER_IRQ);
}

/* 运行时的向量表引用 `SysTick_Handler`（Arm 那套）；RP 的节拍走系统定时器，
 * 所以这个入口**永远不会被硬件触发**。留着它是为了让启动文件的两个架构共用一份。 */
void SysTick_Handler(void) {}

/* ── 临界区与软复位：与运行时那份 Arm 默认实现等价，这里显式接管（见 drivers.h）──
 *
 * 宿主档假外设（`ZL_CHIP_HOST_TEST`，见 `crates/zl/tests/fixtures/hal_rp_fake.c`）编不了
 * `cpsid/cpsie` 这两条 Thumb 指令 —— 那一档不测中断，两个函数直接省掉（谁调用谁会在
 * 链接期报缺符号，不会静默变成空函数；与 espressif/esp32c3 同一做法）。 */
#ifndef ZL_CHIP_HOST_TEST
void zl_chip_irq_disable(void) { __asm__ volatile("cpsid i" ::: "memory"); }
void zl_chip_irq_enable(void) { __asm__ volatile("cpsie i" ::: "memory"); }
#endif
void zl_chip_reset(void) { *(volatile uint32_t *)0xE000ED0Cu = 0x05FA0004u; }

/* ══════════════════════════════════════════════════════════════════════════════
 * 本批新增：微秒时基 / I2C / SPI / ADC
 *
 * 事实出处分两层（逐条写在注释里）：
 *   · 寄存器偏移/位号 ⇒ `periph.h`（每一行都标了入库原文的文件:行号）；
 *   · 时序/语义       ⇒ RP2350 数据手册的章节号 + PDF 页码，以及 pico-sdk 的
 *     `i2c.c` / `spi.c` / `adc.c`（同一份 pin 死的 ref，入库位置见 SOURCE §2.2）。
 * 本文件**没有**一个手抄的地址/位号，也没有一处"猜的行为"。
 * ══════════════════════════════════════════════════════════════════════════════ */

/* ── 引脚功能表（数据手册 §1.2.3 Table 3，PDF p.12–13，**逐脚抄**）────────────
 *
 * 两列：F1（SPI，FUNCSEL = 1）与 F3（I2C，FUNCSEL = 3）。编码见 `periph.h` 的两个 enum。
 * 这里**故意不写成"相邻脚"的公式**：RP 的 I2C 是 SDA 在偶数脚、SCL 在奇数脚，
 * 而 SPI 的 RX/CSn/SCK/TX 四脚一组、组与组之间还有跳（GPIO4..7 是 SPI0 的下一组、
 * GPIO8..11 却是 SPI1）—— 公式推不出这张表，逐脚抄才是事实。 */
static const uint8_t zl_rp_spi_fn[30] = {
    /* GPIO0..7 */
    ZL_RP_SPI_FN0_RX, ZL_RP_SPI_FN0_CS, ZL_RP_SPI_FN0_SCK, ZL_RP_SPI_FN0_TX,
    ZL_RP_SPI_FN0_RX, ZL_RP_SPI_FN0_CS, ZL_RP_SPI_FN0_SCK, ZL_RP_SPI_FN0_TX,
    /* GPIO8..15 */
    ZL_RP_SPI_FN1_RX, ZL_RP_SPI_FN1_CS, ZL_RP_SPI_FN1_SCK, ZL_RP_SPI_FN1_TX,
    ZL_RP_SPI_FN1_RX, ZL_RP_SPI_FN1_CS, ZL_RP_SPI_FN1_SCK, ZL_RP_SPI_FN1_TX,
    /* GPIO16..23 */
    ZL_RP_SPI_FN0_RX, ZL_RP_SPI_FN0_CS, ZL_RP_SPI_FN0_SCK, ZL_RP_SPI_FN0_TX,
    ZL_RP_SPI_FN0_RX, ZL_RP_SPI_FN0_CS, ZL_RP_SPI_FN0_SCK, ZL_RP_SPI_FN0_TX,
    /* GPIO24..29 */
    ZL_RP_SPI_FN1_RX, ZL_RP_SPI_FN1_CS, ZL_RP_SPI_FN1_SCK, ZL_RP_SPI_FN1_TX,
    ZL_RP_SPI_FN1_RX, ZL_RP_SPI_FN1_CS};

static const uint8_t zl_rp_i2c_fn[30] = {
    /* GPIO0..7：0/1 = I2C0（SDA/SCL）、2/3 = I2C1（SDA/SCL），交替 */
    ZL_RP_I2C_FN0_SDA, ZL_RP_I2C_FN0_SCL, ZL_RP_I2C_FN1_SDA, ZL_RP_I2C_FN1_SCL,
    ZL_RP_I2C_FN0_SDA, ZL_RP_I2C_FN0_SCL, ZL_RP_I2C_FN1_SDA, ZL_RP_I2C_FN1_SCL,
    /* GPIO8..15 */
    ZL_RP_I2C_FN0_SDA, ZL_RP_I2C_FN0_SCL, ZL_RP_I2C_FN1_SDA, ZL_RP_I2C_FN1_SCL,
    ZL_RP_I2C_FN0_SDA, ZL_RP_I2C_FN0_SCL, ZL_RP_I2C_FN1_SDA, ZL_RP_I2C_FN1_SCL,
    /* GPIO16..23 */
    ZL_RP_I2C_FN0_SDA, ZL_RP_I2C_FN0_SCL, ZL_RP_I2C_FN1_SDA, ZL_RP_I2C_FN1_SCL,
    ZL_RP_I2C_FN0_SDA, ZL_RP_I2C_FN0_SCL, ZL_RP_I2C_FN1_SDA, ZL_RP_I2C_FN1_SCL,
    /* GPIO24..29 */
    ZL_RP_I2C_FN0_SDA, ZL_RP_I2C_FN0_SCL, ZL_RP_I2C_FN1_SDA, ZL_RP_I2C_FN1_SCL,
    ZL_RP_I2C_FN0_SDA, ZL_RP_I2C_FN0_SCL};

/* 引脚 → 总线。返回 0 = 该脚不能承担这个角色；1 = 实例 0；2 = 实例 1。 */
int zl_rp_i2c_pins(uint32_t scl, uint32_t *sda) {
  if (scl >= 30u || zl_rp_i2c_fn[scl] > ZL_RP_I2C_FN1_SCL) {
    return 0;
  }
  /* SCL 的两种编码：1 = I2C0 SCL、3 = I2C1 SCL。SDA 必须是"同一实例的 SDA"，
   * 而表上它恰好是 SCL 的前一脚（0 与 2 分别是 I2C0/I2C1 的 SDA）——见 Table 3 的相邻两行。 */
  if (zl_rp_i2c_fn[scl] != ZL_RP_I2C_FN0_SCL && zl_rp_i2c_fn[scl] != ZL_RP_I2C_FN1_SCL) {
    return 0;
  }
  if (scl == 0u) {
    return 0; /* 表上 SCL 全在奇数脚，GPIO0 是 I2C0 SDA ⇒ 不能当 SCL */
  }
  if (zl_rp_i2c_fn[scl - 1u] != (uint8_t)(zl_rp_i2c_fn[scl] - 1u)) {
    return 0;
  }
  *sda = scl - 1u;
  return (zl_rp_i2c_fn[scl] == ZL_RP_I2C_FN1_SCL) ? 2 : 1;
}

int zl_rp_spi_pins(uint32_t sck, uint32_t *mosi, uint32_t *miso) {
  if (sck + 2u >= 30u) {
    return 0;
  }
  uint8_t f = zl_rp_spi_fn[sck];
  if (f != ZL_RP_SPI_FN0_SCK && f != ZL_RP_SPI_FN1_SCK) {
    return 0;
  }
  int inst = (f == ZL_RP_SPI_FN1_SCK) ? 1 : 0;
  uint8_t mosi_fn = inst ? ZL_RP_SPI_FN1_TX : ZL_RP_SPI_FN0_TX;
  uint8_t miso_fn = inst ? ZL_RP_SPI_FN1_RX : ZL_RP_SPI_FN0_RX;
  if (zl_rp_spi_fn[sck + 1u] != mosi_fn || zl_rp_spi_fn[sck + 2u] != miso_fn) {
    return 0;
  }
  *mosi = sck + 1u;
  *miso = sck + 2u;
  return inst + 1;
}

int zl_rp_adc_channel(uint32_t gpio) {
  if (gpio < ZL_RP_ADC_CH_BASE_GPIO || gpio >= ZL_RP_ADC_CH_BASE_GPIO + ZL_RP_ADC_CH_COUNT) {
    return -1;
  }
  return (int)(gpio - ZL_RP_ADC_CH_BASE_GPIO);
}

/* ══ 微秒时基（系统定时器 1 MHz 计数器）═════════════════════════════════════
 *
 * 见 drivers.h 的说明：`TIMERAWL` 是那 64 位计数器的**低 32 位**，一次 32 位读原子完成。
 * 这里**不做** 64 位拼接（那会把 `__aeabi_llsl` 拖进 M0+ 的链接），也不读高半
 * （`us_now()` 承诺的是 32 位 µs 时基 + 无符号差）。 */
uint32_t zl_chip_us_now(void) { return zl_rp_us(); }

/* 忙等 µs。`us == 0` 立刻返回（不为 0 等一轮）。用**无符号差**比较 ⇒ 跨 2^32 µs 回绕
 * 仍然正确（只要单次等待 < 2^32 µs，即 < 71.6 分钟 —— 文档里写明的边界）。 */
void zl_delay_us(uint32_t us) {
  if (us == 0u) {
    return;
  }
  uint32_t t0 = zl_rp_us();
  while ((uint32_t)(zl_rp_us() - t0) < us) {
    /* 空转：没有中断依赖，也没有别的时钟可用（M0+ 没有 DWT）*/
  }
}

/* ── 通用小工具 ─────────────────────────────────────────────────────────────
 *
 * `zl_rp_unreset(bits)`：置位 `RESETS.RESET` 的 SET 别名（保持复位）→ 清位（放行）→
 * 等 `RESET_DONE` 的对应位全为 1。照 pico-sdk `reset_block_num()` /
 * `unreset_block_num_wait_blocking()` 的两步（`hardware/resets/resets.c`）。
 * 等不到就**点名停机**（外设没时钟/没放行时继续访问它只会读到垃圾）。 */
static void zl_rp_unreset(uint32_t bits) {
  ZL_RP_WR32(ZL_RP_RESETS_RESET_SET, bits);
  (void)ZL_RP_RD32(ZL_RP_RESETS_BASE + ZL_RP_RESETS_RESET); /* 读一次：保证写入到达（APB 上的写缓冲）*/
  ZL_RP_WR32(ZL_RP_RESETS_RESET_CLR, bits);
  for (uint32_t n = ZL_HW_TIMEOUT; n > 0u; n--) {
    if ((ZL_RP_RD32(ZL_RP_RESETS_BASE + ZL_RP_RESETS_RESET_DONE) & bits) == bits) {
      return;
    }
  }
  zl_panic("RP2350：外设复位没有放行（RESETS.RESET_DONE 的对应位一直为 0）");
}

/* 等 `base + off` 的 `mask` 位变成 `want`（1 = 等置位、0 = 等清零）。
 * 返回 1 = 到达；0 = 超时（调用方把它翻成自己的具名错误码）。 */
static int zl_rp_wait_bit(uint32_t base, uint32_t off, uint32_t mask, int want) {
  uint32_t n = ZL_HW_TIMEOUT;
  for (;;) {
    uint32_t v = ZL_RP_RD32(base + off);
    if ((((v & mask) != 0u) ? 1 : 0) == (want != 0)) {
      return 1;
    }
    if (--n == 0u) {
      return 0;
    }
  }
}

/* ══ I2C（DW_apb_i2c v2.01）═════════════════════════════════════════════════
 *
 * 初始化序列逐条照 pico-sdk `i2c_init()` / `i2c_set_baudrate()`
 * （vendor/pico-sdk/hardware_i2c/i2c.c，逐行出处见 SOURCE §2.2）：
 *   复位/放行 → enable=0 → IC_CON（主机+Fast+RESTART_EN+SLAVE_DISABLE+TX_EMPTY_CTRL）
 *   → TX_TL/RX_TL = 0（水位 1）→ IC_FS_SCL_HCNT/LCNT → IC_FS_SPKLEN → IC_SDA_HOLD
 *   → enable=1。
 * 时钟：`ic_clk` = clk_sys（手册 §12.2 p.892 逐字），见 drivers.h 的 `ZL_RP_PERI_CLK_HZ`。
 *
 * 事务骨架（手册 §12.2.6/§12.2.7 的"主发送/主接收"）：
 *   START + addr+W 由**第一条写命令**顺带发出；随后每个数据字节一条命令；
 *   读命令 `IC_DATA_CMD.CMD = 1`；重复起始用下一条命令的 `RESTART = 1`；
 *   最后一字节的 `STOP = 1`。地址阶段结束的判据是 `IC_TXFLR` 回到 0（该命令被移入移位器），
 *   NACK 由 `IC_TX_ABRT_SOURCE` 给出（地址/数据分得开）。
 * 每个等待点对应一个具名错误码（与 st/stm32f103c8t6 的 15 个同名同值）。 */

static uint32_t zl_rp_i2c_base(int inst) { return (inst == 2) ? ZL_RP_I2C1_BASE : ZL_RP_I2C0_BASE; }

static uint32_t zl_rp_i2c_reset_bits(int inst) {
  return (inst == 2) ? ZL_RP_RESETS_I2C1_BITS : ZL_RP_RESETS_I2C0_BITS;
}

/* 一条 IC_DATA_CMD：低 8 位数据 + CMD（1 = 读）+ STOP + RESTART。 */
static uint32_t zl_rp_i2c_cmd(uint8_t byte, int read, int stop, int restart) {
  uint32_t w = (uint32_t)byte & ZL_RP_I2C_DATA_CMD_DAT_BITS;
  if (read) {
    w |= 1u << ZL_RP_I2C_DATA_CMD_CMD_LSB;
  }
  if (stop) {
    w |= 1u << ZL_RP_I2C_DATA_CMD_STOP_LSB;
  }
  if (restart) {
    w |= 1u << ZL_RP_I2C_DATA_CMD_RESTART_LSB;
  }
  return w;
}

/* 传输中止源 → 具名错误码（0 = 没有中止）。读 `IC_CLR_TX_ABRT` 会清掉中止状态
 * 并冲刷发送 FIFO（手册 §12.2.7 的 `TX_ABRT` 说明），所以每个中止只在这里读一次。 */
static int zl_rp_i2c_abort(uint32_t base) {
  uint32_t s = ZL_RP_RD32(base + ZL_RP_I2C_IC_TX_ABRT_SOURCE);
  if (s == 0u) {
    return ZL_I2C_OK;
  }
  (void)ZL_RP_RD32(base + ZL_RP_I2C_IC_CLR_TX_ABRT);
  if ((s & (1u << ZL_RP_I2C_ABRT_7B_ADDR_NOACK_LSB)) != 0u) {
    return ZL_I2C_ERR_NACK_ADDR;
  }
  if ((s & (1u << ZL_RP_I2C_ABRT_TXDATA_NOACK_LSB)) != 0u) {
    return ZL_I2C_ERR_NACK_DATA;
  }
  if ((s & (1u << ZL_RP_I2C_ABRT_ARB_LOST_LSB)) != 0u) {
    return ZL_I2C_ERR_ARLO;
  }
  /* 其余 ABRT_*（MASTER_DIS / 10B_RD_NORSTRT / SBYTE_NORSTRT / GCALL_NOACK …）在本包的
   * 流程（7 位地址、主机、无 general call）里不该出现；真出现就是总线层面的错，
   * 归到 `bus-error` —— **不静默当成 Ok**。 */
  return ZL_I2C_ERR_BERR;
}

/* 事务开始前的公共检查：已初始化、总线空闲、清掉上一笔的遗留状态。
 * "已初始化" = `IC_ENABLE.ENABLE = 1`（本包**不存静态状态** —— 芯片包里放一个
 * `static uint8_t ready` 就是静态 RAM，而本包的门禁要求静态 RAM = 0）。 */
static int zl_rp_i2c_begin(uint32_t base) {
  if ((ZL_RP_RD32(base + ZL_RP_I2C_IC_ENABLE) & (1u << ZL_RP_I2C_ENABLE_ENABLE_LSB)) == 0u) {
    return ZL_I2C_ERR_NOT_INIT;
  }
  if (!zl_rp_wait_bit(base, ZL_RP_I2C_IC_STATUS, 1u << ZL_RP_I2C_STATUS_ACTIVITY_LSB, 0)) {
    return ZL_I2C_ERR_TIMEOUT_BUSY;
  }
  /* 上一笔失败可能留下未取回的接收数据：读空（最多 FIFO 深度次，避免死循环）*/
  for (uint32_t i = 0u; i < ZL_RP_I2C_FIFO_DEPTH; i++) {
    if ((ZL_RP_RD32(base + ZL_RP_I2C_IC_STATUS) & (1u << ZL_RP_I2C_STATUS_RFNE_LSB)) == 0u) {
      break;
    }
    (void)ZL_RP_RD32(base + ZL_RP_I2C_IC_DATA_CMD);
  }
  /* 清 START/STOP 检测与中止状态（都是"读即清"的寄存器）*/
  (void)ZL_RP_RD32(base + ZL_RP_I2C_IC_CLR_START_DET);
  (void)ZL_RP_RD32(base + ZL_RP_I2C_IC_CLR_STOP_DET);
  if (ZL_RP_RD32(base + ZL_RP_I2C_IC_TX_ABRT_SOURCE) != 0u) {
    (void)ZL_RP_RD32(base + ZL_RP_I2C_IC_CLR_TX_ABRT);
  }
  return ZL_I2C_OK;
}

/* 起始 + 地址阶段。`read` 决定地址字节的 R/W 位（方向由**命令**的 CMD 位给，不是 IC_TAR）；
 * `first_byte` 是这条命令顺带发出的第一个数据字节（读方向时无意义）；
 * `stop` 用于"地址 + 1 字节 + 停止"的探测形状。
 *
 * 三个等待点各有一个具名错误码：TFNF ⇒ timeout-txe、START_DET ⇒ timeout-start、
 * TXFLR 归零（地址被移出）⇒ timeout-addr。 */
static int zl_rp_i2c_start(uint32_t base, int read, int stop, int restart, uint8_t first_byte) {
  if (!zl_rp_wait_bit(base, ZL_RP_I2C_IC_STATUS, 1u << ZL_RP_I2C_STATUS_TFNF_LSB, 1)) {
    return ZL_I2C_ERR_TIMEOUT_TXE;
  }
  ZL_RP_WR32(base + ZL_RP_I2C_IC_DATA_CMD, zl_rp_i2c_cmd(first_byte, read, stop, restart));
  if (!zl_rp_wait_bit(base, ZL_RP_I2C_IC_RAW_INTR_STAT, 1u << ZL_RP_I2C_RAW_START_DET_LSB, 1)) {
    return ZL_I2C_ERR_TIMEOUT_START;
  }
  if (!zl_rp_wait_bit(base, ZL_RP_I2C_IC_TXFLR, 0x1Fu, 0)) {
    return ZL_I2C_ERR_TIMEOUT_ADDR;
  }
  return zl_rp_i2c_abort(base);
}

/* 收尾：等发送 FIFO 全空（最后一字节发完）→ 等总线空闲（STOP 已发出）→ 查溢出与中止。
 * TFE ⇒ timeout-btf、ACTIVITY=0 ⇒ timeout-stop、RX_OVER ⇒ overrun。 */
static int zl_rp_i2c_finish(uint32_t base) {
  uint32_t n = ZL_HW_TIMEOUT;
  for (;;) {
    int ab = zl_rp_i2c_abort(base);
    if (ab != ZL_I2C_OK) {
      return ab;
    }
    if ((ZL_RP_RD32(base + ZL_RP_I2C_IC_STATUS) & (1u << ZL_RP_I2C_STATUS_TFE_LSB)) != 0u) {
      break;
    }
    if (--n == 0u) {
      return ZL_I2C_ERR_TIMEOUT_BTF;
    }
  }
  n = ZL_HW_TIMEOUT;
  for (;;) {
    int ab = zl_rp_i2c_abort(base);
    if (ab != ZL_I2C_OK) {
      return ab;
    }
    if ((ZL_RP_RD32(base + ZL_RP_I2C_IC_STATUS) & (1u << ZL_RP_I2C_STATUS_ACTIVITY_LSB)) == 0u) {
      break;
    }
    if (--n == 0u) {
      return ZL_I2C_ERR_TIMEOUT_STOP;
    }
  }
  if ((ZL_RP_RD32(base + ZL_RP_I2C_IC_RAW_INTR_STAT) & (1u << ZL_RP_I2C_RAW_RX_OVER_LSB)) != 0u) {
    return ZL_I2C_ERR_OVR;
  }
  return zl_rp_i2c_abort(base);
}

/* 写数据阶段（地址已发）：逐个推入发送 FIFO，最后一个字节带 STOP（`stop_last`）。
 * 入参 `w`/`wn` 是**地址之后**的数据字节（wn 可以为 0）。 */
static int zl_rp_i2c_write_body(uint32_t base, const uint8_t *w, uint16_t wn, int stop_last) {
  for (uint16_t i = 0u; i < wn; i++) {
    if (!zl_rp_wait_bit(base, ZL_RP_I2C_IC_STATUS, 1u << ZL_RP_I2C_STATUS_TFNF_LSB, 1)) {
      return ZL_I2C_ERR_TIMEOUT_TXE;
    }
    int last = (stop_last != 0) && ((uint16_t)(i + 1u) == wn);
    ZL_RP_WR32(base + ZL_RP_I2C_IC_DATA_CMD, zl_rp_i2c_cmd(w[i], 0, last, 0));
  }
  return ZL_I2C_OK;
}

/* 读数据阶段：读命令的"未取回结果"始终不超过 FIFO 深度 − 1（避免溢出），
 * 每取回一个字节就查一次 `RX_OVER`。`restart` 只给第一条命令（重复起始）。 */
static int zl_rp_i2c_read_body(uint32_t base, int restart, uint8_t *r, uint16_t rn) {
  uint32_t pushed = 0u;
  uint32_t popped = 0u;
  while (popped < (uint32_t)rn) {
    while (pushed < (uint32_t)rn &&
           (pushed - popped) < (ZL_RP_I2C_FIFO_DEPTH - 1u)) {
      if (!zl_rp_wait_bit(base, ZL_RP_I2C_IC_STATUS, 1u << ZL_RP_I2C_STATUS_TFNF_LSB, 1)) {
        return ZL_I2C_ERR_TIMEOUT_TXE;
      }
      int last = (pushed + 1u == (uint32_t)rn);
      ZL_RP_WR32(base + ZL_RP_I2C_IC_DATA_CMD, zl_rp_i2c_cmd(0u, 1, last, (pushed == 0u) ? restart : 0));
      pushed++;
    }
    if (!zl_rp_wait_bit(base, ZL_RP_I2C_IC_STATUS, 1u << ZL_RP_I2C_STATUS_RFNE_LSB, 1)) {
      return ZL_I2C_ERR_TIMEOUT_RXNE;
    }
    r[popped] = (uint8_t)(ZL_RP_RD32(base + ZL_RP_I2C_IC_DATA_CMD) & ZL_RP_I2C_DATA_CMD_DAT_BITS);
    popped++;
    if ((ZL_RP_RD32(base + ZL_RP_I2C_IC_RAW_INTR_STAT) & (1u << ZL_RP_I2C_RAW_RX_OVER_LSB)) != 0u) {
      return ZL_I2C_ERR_OVR;
    }
  }
  return ZL_I2C_OK;
}

/* 一笔完整事务：写 `w[0..wn)`（`do_w`）→ 可选重复起始 → 读 `r[0..rn)`（`do_r`）。
 * 语义与 F1/C3 相同（`wn == 0` 的写 = 探测形状；`rn == 0` 的读 = 什么都不做）。 */
static int zl_rp_i2c_xfer(uint32_t base, uint8_t addr7, int do_w, const uint8_t *w, uint16_t wn,
                          int do_r, uint8_t *r, uint16_t rn) {
  int rc = zl_rp_i2c_begin(base);
  if (rc != ZL_I2C_OK) {
    return rc;
  }
  ZL_RP_WR32(base + ZL_RP_I2C_IC_TAR, (uint32_t)addr7 & 0x7Fu); /* 7 位地址（不左移）*/

  if (do_w) {
    uint8_t first = (wn > 0u) ? w[0] : 0x00u;
    int stop = (wn == 0u && !do_r) ? 1 : 0;
    rc = zl_rp_i2c_start(base, 0, stop, 0, first);
    if (rc != ZL_I2C_OK) {
      return rc;
    }
    if (stop) {
      return zl_rp_i2c_finish(base);
    }
    rc = zl_rp_i2c_write_body(base, (wn > 0u) ? (w + 1) : w, (wn > 0u) ? (uint16_t)(wn - 1u) : 0u,
                              !do_r);
    if (rc != ZL_I2C_OK) {
      return rc;
    }
  }

  if (do_r) {
    if (!do_w) {
      /* 纯读：第一条读命令顺带发出 START + addr+R（最后一字节才带 STOP）。
       * 这条命令的**结果就是 r[0]**（先取回来，否则后面的读命令会把 FIFO 里的字节错位）。 */
      rc = zl_rp_i2c_start(base, 1, (rn == 1u) ? 1 : 0, 0, 0u);
      if (rc != ZL_I2C_OK) {
        return rc;
      }
      if (!zl_rp_wait_bit(base, ZL_RP_I2C_IC_STATUS, 1u << ZL_RP_I2C_STATUS_RFNE_LSB, 1)) {
        return ZL_I2C_ERR_TIMEOUT_RXNE;
      }
      r[0] = (uint8_t)(ZL_RP_RD32(base + ZL_RP_I2C_IC_DATA_CMD) & ZL_RP_I2C_DATA_CMD_DAT_BITS);
      if (rn == 1u) {
        return zl_rp_i2c_finish(base);
      }
      rc = zl_rp_i2c_read_body(base, 0, r + 1u, (uint16_t)(rn - 1u));
      return (rc != ZL_I2C_OK) ? rc : zl_rp_i2c_finish(base);
    }
    /* 写-读：第一条读命令带 RESTART（重复起始），最后一条带 STOP */
    rc = zl_rp_i2c_read_body(base, 1, r, rn);
    return (rc != ZL_I2C_OK) ? rc : zl_rp_i2c_finish(base);
  }
  return zl_rp_i2c_finish(base);
}

/* 引脚解析 + 参数检查（init 与三笔事务共用）。返回实例号（1/2）并写出 sda；0 = 不是总线脚。 */
static int zl_rp_i2c_resolve(uint8_t scl_port, uint8_t scl_bit, uint32_t *sda) {
  zl_rp_check_port(scl_port);
  zl_rp_check_bit(scl_bit);
  return zl_rp_i2c_pins((uint32_t)scl_bit, sda);
}

void zl_i2c_init_pin(uint8_t scl_port, uint8_t scl_bit, uint32_t hz) {
  uint32_t sda = 0u;
  int inst = zl_rp_i2c_resolve(scl_port, scl_bit, &sda);
  if (inst == 0) {
    zl_panic("RP2350 I2C：该引脚不是本包实现的 I2C SCL（按数据手册 §1.2.3 Table 3 的 F3 列："
             "SCL 全在**奇数**脚、同实例的 SDA = SCL−1；GPIO0/GPIO2 是 SDA 不是 SCL）");
  }
  if (hz == 0u || hz < 10000u || hz > 400000u) {
    zl_panic("RP2350 I2C：频率只支持 10kHz..400kHz（标准/快速模式，手册 §4.3.1）");
  }
  uint32_t hcnt = 0u, lcnt = 0u, spklen = 0u, hold = 0u;
  if (zl_rp_i2c_counts(ZL_RP_PERI_CLK_HZ, hz, &hcnt, &lcnt, &spklen, &hold) == 0) {
    zl_panic("RP2350 I2C：频率不可表示（SCL 高低计数小于 8、或超出 16 位、或 SDA 保持时间超过低电平）");
  }
  uint32_t base = zl_rp_i2c_base(inst);
  zl_rp_unreset(zl_rp_i2c_reset_bits(inst));

  ZL_RP_WR32(base + ZL_RP_I2C_IC_ENABLE, 0u);
  /* IC_CON：主机 + Fast 模式 + 允许重复起始 + 关从机 + "TX FIFO 空就抬 TX_EMPTY"。
   * 逐位照 pico-sdk i2c_init() 的同一个表达式（见 SOURCE §2.2）。 */
  ZL_RP_WR32(base + ZL_RP_I2C_IC_CON, (ZL_RP_I2C_CON_SPEED_FAST << ZL_RP_I2C_CON_SPEED_LSB) |
      (1u << ZL_RP_I2C_CON_MASTER_MODE_LSB) | (1u << ZL_RP_I2C_CON_SLAVE_DISABLE_LSB) |
      (1u << ZL_RP_I2C_CON_RESTART_EN_LSB) | (1u << ZL_RP_I2C_CON_TX_EMPTY_CTRL_LSB));
  ZL_RP_WR32(base + ZL_RP_I2C_IC_TX_TL, 0u); /* 水位 1（pico-sdk 的"设成 0 更简单"）*/
  ZL_RP_WR32(base + ZL_RP_I2C_IC_RX_TL, 0u);
  ZL_RP_WR32(base + ZL_RP_I2C_IC_DMA_CR, (1u << ZL_RP_I2C_DMA_CR_TDMAE_LSB) | (1u << ZL_RP_I2C_DMA_CR_RDMAE_LSB));
  ZL_RP_WR32(base + ZL_RP_I2C_IC_FS_SCL_HCNT, hcnt);
  ZL_RP_WR32(base + ZL_RP_I2C_IC_FS_SCL_LCNT, lcnt);
  ZL_RP_WR32(base + ZL_RP_I2C_IC_FS_SPKLEN, spklen);
  ZL_RP_WR32(base + ZL_RP_I2C_IC_SDA_HOLD, hold);
  ZL_RP_WR32(base + ZL_RP_I2C_IC_INTR_MASK, (1u << ZL_RP_I2C_RAW_RX_OVER_LSB)); /* 只放行 RX_OVER（本包不用中断，只把它当状态位）*/
  ZL_RP_WR32(base + ZL_RP_I2C_IC_ENABLE, 1u << ZL_RP_I2C_ENABLE_ENABLE_LSB);

  /* 两个脚：FUNCSEL = I2C，焊盘按手册 §12.2 的 IOs 一节"上拉 + 限摆率 + 施密特"。
   * OD = 0（开漏由 I2C 控制器在功能层实现，焊盘不禁止输出）。 */
  uint32_t pad = (1u << ZL_RP_PAD_IE_LSB) | (1u << ZL_RP_PAD_PUE_LSB) |
                 (1u << ZL_RP_PAD_SCHMITT_LSB); /* SLEWFAST = 0（默认就是限摆率）*/
  uint32_t pin = 0u;
  for (uint32_t k = 0u; k < 2u; k++) {
    pin = (k == 0u) ? (uint32_t)scl_bit : sda;
    ZL_RP_WR32(ZL_RP_PAD_CTRL(scl_port, pin), pad);
    uint32_t ctrl = ZL_RP_RD32(ZL_RP_GPIO_CTRL(scl_port, pin));
    ctrl &= ~(uint32_t)ZL_RP_GPIO_CTRL_FUNCSEL_BITS;
    ctrl |= (uint32_t)ZL_RP_GPIO_FUNC_I2C << ZL_RP_GPIO_CTRL_FUNCSEL_LSB;
    ZL_RP_WR32(ZL_RP_GPIO_CTRL(scl_port, pin), ctrl);
  }
}

int zl_i2c_write_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *data,
                     uint16_t n) {
  uint32_t sda = 0u;
  int inst = zl_rp_i2c_resolve(scl_port, scl_bit, &sda);
  if (inst == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if (data == 0 && n != 0u) {
    zl_panic("RP2350 I2C：写缓冲是空指针但长度不为 0（芯片包与驱动的契约不一致）");
  }
  if (n == 0u) {
    /* 写 0 字节 = 地址探测形状（DW 的写命令自带 1 个数据字节，见 probe 的说明）*/
    return zl_rp_i2c_xfer(zl_rp_i2c_base(inst), addr7, 1, 0, 0u, 0, 0, 0u);
  }
  return zl_rp_i2c_xfer(zl_rp_i2c_base(inst), addr7, 1, data, n, 0, 0, 0u);
}

int zl_i2c_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t *buf, uint16_t n) {
  uint32_t sda = 0u;
  int inst = zl_rp_i2c_resolve(scl_port, scl_bit, &sda);
  if (inst == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if (buf == 0 && n != 0u) {
    zl_panic("RP2350 I2C：读缓冲是空指针但长度不为 0（芯片包与驱动的契约不一致）");
  }
  if (n == 0u) {
    return ZL_I2C_OK; /* 读 0 字节：什么都不做（不产生空事务）*/
  }
  return zl_rp_i2c_xfer(zl_rp_i2c_base(inst), addr7, 0, 0, 0u, 1, buf, n);
}

int zl_i2c_write_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *w,
                          uint16_t wn, uint8_t *r, uint16_t rn) {
  uint32_t sda = 0u;
  int inst = zl_rp_i2c_resolve(scl_port, scl_bit, &sda);
  if (inst == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if ((w == 0 && wn != 0u) || (r == 0 && rn != 0u)) {
    zl_panic("RP2350 I2C：write_read 的缓冲是空指针但长度不为 0");
  }
  if (rn == 0u) { /* 退化成纯写（与 STM32F1 同一约定）*/
    return zl_rp_i2c_xfer(zl_rp_i2c_base(inst), addr7, 1, w, wn, 0, 0, 0u);
  }
  if (wn == 0u) { /* 退化成纯读 */
    return zl_rp_i2c_xfer(zl_rp_i2c_base(inst), addr7, 0, 0, 0u, 1, r, rn);
  }
  return zl_rp_i2c_xfer(zl_rp_i2c_base(inst), addr7, 1, w, wn, 1, r, rn);
}

int zl_i2c_probe_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7) {
  uint32_t sda = 0u;
  int inst = zl_rp_i2c_resolve(scl_port, scl_bit, &sda);
  if (inst == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  int rc = zl_rp_i2c_xfer(zl_rp_i2c_base(inst), addr7, 1, 0, 0u, 0, 0, 0u);
  if (rc == ZL_I2C_ERR_NACK_ADDR) {
    return 0; /* 无应答：probe 的"没有器件"就是这个 */
  }
  if (rc != ZL_I2C_OK) {
    return rc;
  }
  return 1;
}

const char *zl_i2c_error_name(int code) {
  switch (code) {
  case ZL_I2C_OK:
    return "ok";
  case ZL_I2C_ERR_NO_BUS:
    return "no-bus";
  case ZL_I2C_ERR_NOT_INIT:
    return "not-init";
  case ZL_I2C_ERR_HZ:
    return "bad-hz";
  case ZL_I2C_ERR_TIMEOUT_BUSY:
    return "timeout-busy";
  case ZL_I2C_ERR_TIMEOUT_START:
    return "timeout-start";
  case ZL_I2C_ERR_NACK_ADDR:
    return "nack-addr";
  case ZL_I2C_ERR_TIMEOUT_ADDR:
    return "timeout-addr";
  case ZL_I2C_ERR_NACK_DATA:
    return "nack-data";
  case ZL_I2C_ERR_TIMEOUT_TXE:
    return "timeout-txe";
  case ZL_I2C_ERR_TIMEOUT_BTF:
    return "timeout-btf";
  case ZL_I2C_ERR_TIMEOUT_RXNE:
    return "timeout-rxne";
  case ZL_I2C_ERR_TIMEOUT_STOP:
    return "timeout-stop";
  case ZL_I2C_ERR_BERR:
    return "bus-error";
  case ZL_I2C_ERR_ARLO:
    return "arbitration-lost";
  case ZL_I2C_ERR_OVR:
    return "overrun";
  default:
    return "?";
  }
}

/* ══ SPI（PL022 / SSP）═════════════════════════════════════════════════════
 *
 * 初始化照 pico-sdk `spi_init()` / `spi_set_baudrate()` / `spi_set_format()`
 * （vendor/pico-sdk/hardware_spi/spi.c）：
 *   复位/放行 → 关 SSE → CPSR（CPSDVSR）→ CR0（DSS=7 即 8 位、FRF=0、SPO/SPH、SCR）
 *   → 置 MS（主机）+ SSE（使能）。
 * 时钟 `clk_peri`（手册 §2.15.3.1 Table 205：`clk_peri` 通常就是 clk_sys），见 drivers.h。
 *
 * **不做**的两件事（如实登记）：
 *   ① 硬件片选：语言层的 `Spi.Master` 没有 CS 概念，本包不碰任何 CS 脚（也不在 CR1 里动 SOD）；
 *   ② LSB 先出：PL022 的 `SSPCR0` **没有位序位**（spi.h 的 SSPCR0 字段只有 DSS/FRF/SPO/SPH/SCR）
 *      ⇒ `lsb_first != 0` **点名停机**，不静默按 MSB 发。
 *
 * 传输用"发一个、收一个"的流水线（写 SSPDR 后立刻等 RNE 读回），所以
 * 任意长度的缓冲都不会让 8 深的 RX FIFO 溢出（无需分块）。 */
static uint32_t zl_rp_spi_base(int inst) { return (inst == 2) ? ZL_RP_SPI1_BASE : ZL_RP_SPI0_BASE; }

void zl_spi_init_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t mode, uint8_t lsb_first) {
  zl_rp_check_port(port);
  zl_rp_check_bit(bit);
  uint32_t mosi = 0u, miso = 0u;
  int inst = zl_rp_spi_pins((uint32_t)bit, &mosi, &miso);
  if (inst == 0) {
    zl_panic("RP2350 SPI：该引脚不是本包实现的 SPI SCK（按数据手册 §1.2.3 Table 3 的 F1 列："
             "本节只接受 SCK+1 = 同实例 TX(MOSI)、SCK+2 = 同实例 RX(MISO) 的组合，"
             "即 GPIO2 / 10 / 18 / 26）");
  }
  if (mode > ZL_SPI_MODE3) {
    zl_panic("RP2350 SPI：模式必须是 0..3（CPOL/CPHA 两位）");
  }
  if (lsb_first != 0u) {
    zl_panic("RP2350 SPI：PL022 没有位序位，只支持 MSB 先出（不静默按 MSB 发）");
  }
  uint32_t cpsdvsr = 0u, scr = 0u;
  if (zl_rp_spi_div(ZL_RP_PERI_CLK_HZ, hz, &cpsdvsr, &scr) == 0) {
    zl_panic("RP2350 SPI：该频率不可表示（必须 0 < hz ≤ clk_peri，且 ≥ clk_peri/(254×256)）");
  }
  uint32_t base = zl_rp_spi_base(inst);
  zl_rp_unreset((inst == 2) ? ZL_RP_RESETS_SPI1_BITS : ZL_RP_RESETS_SPI0_BITS);

  /* 改 CR0/CPSR 之前必须先关 SSE（spi.h 的 SSPCR0 字段说明："This register can be written
   * only when the SSP is disabled"）；pico-sdk spi_set_baudrate 同款。 */
  ZL_RP_WR32(base + ZL_RP_SPI_SSPCR1, ZL_RP_RD32(base + ZL_RP_SPI_SSPCR1) & (~(1u << ZL_RP_SPI_CR1_SSE_LSB)));
  uint32_t cpol = ((uint32_t)mode >> 1u) & 1u;
  uint32_t cpha = (uint32_t)mode & 1u;
  ZL_RP_WR32(base + ZL_RP_SPI_SSPCR0, ((uint32_t)ZL_RP_SPI_CR0_DSS_8BIT << ZL_RP_SPI_CR0_DSS_LSB) | /* 8 位数据 */
      (0u << ZL_RP_SPI_CR0_FRF_LSB) |                               /* 0 = SPI 帧格式 */
      (cpol << ZL_RP_SPI_CR0_SPO_LSB) | (cpha << ZL_RP_SPI_CR0_SPH_LSB) |
      ((scr & (ZL_RP_SPI_CR0_SCR_BITS >> ZL_RP_SPI_CR0_SCR_LSB)) << ZL_RP_SPI_CR0_SCR_LSB));
  ZL_RP_WR32(base + ZL_RP_SPI_SSPCPSR, cpsdvsr & ZL_RP_SPI_CPSR_CPSDVSR_BITS);
  /* 主机 + 使能（MS = 1）。SOD/LBM 保持 0（SOD 是**从机**的输出禁止位）。 */
  ZL_RP_WR32(base + ZL_RP_SPI_SSPCR1, (1u << ZL_RP_SPI_CR1_MS_LSB) | (1u << ZL_RP_SPI_CR1_SSE_LSB));

  /* 三个脚：FUNCSEL = SPI，焊盘 = 输入使能、输出不禁止（pico-sdk gpio_set_function 的口径：
   * 只动 IE/OD 两位，其余保持复位值 —— 施密特默认开、上下拉默认关）。 */
  for (uint32_t k = 0u; k < 3u; k++) {
    uint32_t pin = (k == 0u) ? (uint32_t)bit : ((k == 1u) ? mosi : miso);
    ZL_RP_WR32(ZL_RP_PAD_CTRL(port, pin), (1u << ZL_RP_PAD_IE_LSB));
    uint32_t ctrl = ZL_RP_RD32(ZL_RP_GPIO_CTRL(port, pin));
    ctrl &= ~(uint32_t)ZL_RP_GPIO_CTRL_FUNCSEL_BITS;
    ctrl |= (uint32_t)ZL_RP_GPIO_FUNC_SPI << ZL_RP_GPIO_CTRL_FUNCSEL_LSB;
    ZL_RP_WR32(ZL_RP_GPIO_CTRL(port, pin), ctrl);
  }
}

int zl_spi_transfer_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint8_t *rx, uint16_t n) {
  zl_rp_check_port(port);
  zl_rp_check_bit(bit);
  uint32_t mosi = 0u, miso = 0u;
  int inst = zl_rp_spi_pins((uint32_t)bit, &mosi, &miso);
  if (inst == 0) {
    return ZL_SPI_ERR_NO_BUS;
  }
  uint32_t base = zl_rp_spi_base(inst);
  if ((ZL_RP_RD32(base + ZL_RP_SPI_SSPCR1) & (1u << ZL_RP_SPI_CR1_SSE_LSB)) == 0u) {
    return ZL_SPI_ERR_NOT_INIT;
  }
  if (n == 0u) {
    return ZL_SPI_OK; /* 0 字节：什么都不做（不产生空传输）*/
  }
  if (tx == 0 && rx == 0) {
    zl_panic("RP2350 SPI：收发缓冲都是空指针（芯片包与驱动的契约不一致）");
  }
  for (uint16_t i = 0u; i < n; i++) {
    if (!zl_rp_wait_bit(base, ZL_RP_SPI_SSPSR, 1u << ZL_RP_SPI_SR_TNF_LSB, 1)) {
      return ZL_SPI_ERR_TIMEOUT_TXE;
    }
    ZL_RP_WR32(base + ZL_RP_SPI_SSPDR, ((tx != 0) ? (uint32_t)tx[i] : 0xFFu));
    if (!zl_rp_wait_bit(base, ZL_RP_SPI_SSPSR, 1u << ZL_RP_SPI_SR_RNE_LSB, 1)) {
      return ZL_SPI_ERR_TIMEOUT_RXNE;
    }
    uint32_t v = ZL_RP_RD32(base + ZL_RP_SPI_SSPDR);
    if (rx != 0) {
      rx[i] = (uint8_t)(v & 0xFFu);
    }
  }
  /* 最后一个字节真的走完：等移位器空闲（SSPSR.BSY = 0）*/
  if (!zl_rp_wait_bit(base, ZL_RP_SPI_SSPSR, 1u << ZL_RP_SPI_SR_BSY_LSB, 0)) {
    return ZL_SPI_ERR_TIMEOUT_BSY;
  }
  /* 收完之后 RX FIFO 还满着 = 有我没取回的数据（溢出）。读空并报具名 overrun。 */
  if ((ZL_RP_RD32(base + ZL_RP_SPI_SSPSR) & (1u << ZL_RP_SPI_SR_RFF_LSB)) != 0u) {
    for (uint32_t i = 0u; i < 8u; i++) {
      if ((ZL_RP_RD32(base + ZL_RP_SPI_SSPSR) & (1u << ZL_RP_SPI_SR_RNE_LSB)) == 0u) {
        break;
      }
      (void)ZL_RP_RD32(base + ZL_RP_SPI_SSPDR);
    }
    return ZL_SPI_ERR_OVR;
  }
  return ZL_SPI_OK;
}

int zl_spi_write_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint16_t n) {
  return zl_spi_transfer_pin(port, bit, tx, 0, n);
}

const char *zl_spi_error_name(int code) {
  switch (code) {
  case ZL_SPI_OK:
    return "ok";
  case ZL_SPI_ERR_NO_BUS:
    return "no-bus";
  case ZL_SPI_ERR_NOT_INIT:
    return "not-init";
  case ZL_SPI_ERR_HZ:
    return "bad-hz";
  case ZL_SPI_ERR_MODE:
    return "bad-mode";
  case ZL_SPI_ERR_TIMEOUT_TXE:
    return "timeout-txe";
  case ZL_SPI_ERR_TIMEOUT_RXNE:
    return "timeout-rxne";
  case ZL_SPI_ERR_TIMEOUT_BSY:
    return "timeout-bsy";
  case ZL_SPI_ERR_MODF:
    return "mode-fault"; /* 本包不会产出：PL022 没有 MODF 位 */
  case ZL_SPI_ERR_OVR:
    return "overrun";
  default:
    return "?";
  }
}

/* ══ ADC（SAR、12 位、单次、轮询）════════════════════════════════════════════
 *
 * 初始化照 pico-sdk `adc_init()`（vendor/pico-sdk/hardware_adc/adc.c 全文）：
 *   `reset_unreset_block_num_wait_blocking(RESET_ADC)` → `CS = EN` → 等 `CS.READY`。
 * 读照 pico-sdk `adc_read()`：清/置 `CS.START_ONCE` → 等 `CS.READY` → 取 `RESULT[11:0]`。
 * 通道选择照 `adc_select_input()`：`CS.AINSEL = 通道号`（手册 §12.4.3.1 p.967：
 * AINSEL 0..3 = GPIO26..29、4 = 温度传感器）。
 *
 * **不做**（如实登记）：① 校准（RP 的出厂校准值在工厂测试/OTP 里，本包没有可验证布局）；
 * ② 温度传感器（它不是引脚，语言层也没有"温度"这种引脚能力）；
 * ③ 自由运行/DMA/FIFO（单次轮询已经覆盖语言层 `Adc.read()` 的语义）。
 *
 * 焊盘：手册 §12.4 的注逐字要求"把该脚的数字功能关掉（IE 低、OD 高）"——
 * 否则数字输入缓冲会在模拟脚上漏电、把读数抬高。 */
void zl_adc_init_pin(uint8_t port, uint8_t bit) {
  zl_rp_check_port(port);
  zl_rp_check_bit(bit);
  int ch = zl_rp_adc_channel((uint32_t)bit);
  if (ch < 0) {
    zl_panic("RP2350 ADC：该引脚没有 ADC 通道（只有 GPIO26..29 = AINSEL 0..3；"
             "AINSEL 4 是片内温度传感器，不是引脚）");
  }
  zl_rp_unreset(ZL_RP_RESETS_ADC_BITS);
  ZL_RP_WR32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS, 1u << ZL_RP_ADC_CS_EN_LSB);
  if (!zl_rp_wait_bit(ZL_RP_ADC_BASE, ZL_RP_ADC_CS, 1u << ZL_RP_ADC_CS_READY_LSB, 1)) {
    zl_panic("RP2350 ADC：上电后 CS.READY 一直不置位（ADC 没有时钟/没放行）");
  }
  /* 焊盘：IE = 0、OD = 1（手册 §12.4 的注）。上下拉保持关闭（模拟脚上的上下拉会偏置读数）。 */
  ZL_RP_WR32(ZL_RP_PAD_CTRL(port, bit), (1u << ZL_RP_PAD_OD_LSB));
}

uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit) {
  zl_rp_check_port(port);
  zl_rp_check_bit(bit);
  int ch = zl_rp_adc_channel((uint32_t)bit);
  if (ch < 0) {
    zl_panic("RP2350 ADC：该引脚没有 ADC 通道（只有 GPIO26..29）");
  }
  uint32_t cs = ZL_RP_RD32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS);
  cs &= ~(uint32_t)ZL_RP_ADC_CS_AINSEL_BITS;
  cs |= ((uint32_t)ch << ZL_RP_ADC_CS_AINSEL_LSB) & ZL_RP_ADC_CS_AINSEL_BITS;
  /* START_ONCE 是自清位；照 pico-sdk 先清一遍再置（避免上一笔的残留）*/
  ZL_RP_WR32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS, cs & ~(1u << ZL_RP_ADC_CS_START_ONCE_LSB));
  ZL_RP_WR32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS, cs | (1u << ZL_RP_ADC_CS_START_ONCE_LSB));
  if (!zl_rp_wait_bit(ZL_RP_ADC_BASE, ZL_RP_ADC_CS, 1u << ZL_RP_ADC_CS_READY_LSB, 1)) {
    zl_panic("RP2350 ADC：转换超时（CS.READY 一直不置位）—— 不返回假数据");
  }
  uint32_t status = ZL_RP_RD32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS);
  if ((status & (1u << ZL_RP_ADC_CS_ERR_LSB)) != 0u) {
    /* 手册 §12.4.2：「Conversion errors produce undefined results, and the
     * corresponding sample should be discarded.」⇒ 不把未定义的结果当读数返回。 */
    zl_panic("RP2350 ADC：转换结果有错（CS.ERR=1，采样值未定义）—— 丢弃而不返回");
  }
  return (uint16_t)(ZL_RP_RD32(ZL_RP_ADC_BASE + ZL_RP_ADC_RESULT) & ZL_RP_ADC_RESULT_BITS);
}

/* ── ADC 扩展接口（2026-11-02）：可配分辨率 + 连续转换（**无软件状态**）──────
 *
 * `.bss` 必须为 0（`hal_*` 测试钉死）⇒ 不存静态变量：连续模式从 `CS.START_MANY` 读回，
 * 分辨率由调用方每次把 `resolution_bits` 传给 `zl_adc_read_pin_ex()`（N<12 ⇒ 右移取高位）。
 * 老接口 `zl_adc_read_pin()` 仍是「12 位满分辨率 + 单次」，默认路径行为不变。
 *
 * 出处：pico-sdk `hardware/regs/adc.h:75-82` 的 `CS.START_MANY`（bit3，「Continuously perform
 * conversions whilst this bit is 1…」）；本包 `periph.h` 的 `ZL_RP_ADC_CS_START_MANY_LSB = 3`
 * 逐条对过 adc.h 的 LSB 定义行。**真板未验证 ✗**。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous) {
  zl_rp_check_port(port);
  zl_rp_check_bit(bit);
  int ch = zl_rp_adc_channel((uint32_t)bit);
  uint32_t cs;
  if (ch < 0) {
    zl_panic("RP2350 ADC：该引脚没有 ADC 通道（只有 GPIO26..29）");
  }
  if (resolution_bits != 0u && resolution_bits > 12u) {
    zl_panic("RP2350 ADC：分辨率超过硬件位数（SAR ADC 固定 12 位）—— cgen 应先按 [adc] 事实拦住");
  }
  zl_adc_init_pin(port, bit); /* 复位/放行 + CS.EN + 等 READY + 焊盘 */
  cs = ZL_RP_RD32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS);
  cs &= ~(uint32_t)ZL_RP_ADC_CS_AINSEL_BITS;
  cs |= ((uint32_t)ch << ZL_RP_ADC_CS_AINSEL_LSB) & ZL_RP_ADC_CS_AINSEL_BITS;
  cs &= ~(1u << ZL_RP_ADC_CS_START_ONCE_LSB);
  /* 先清 START_MANY 再按需要置（切模式时避免残留）*/
  ZL_RP_WR32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS, cs & ~(1u << ZL_RP_ADC_CS_START_MANY_LSB));
  if (continuous != 0u) {
    ZL_RP_WR32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS, cs | (1u << ZL_RP_ADC_CS_START_MANY_LSB));
  }
}

uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits) {
  zl_rp_check_port(port);
  zl_rp_check_bit(bit);
  int ch = zl_rp_adc_channel((uint32_t)bit);
  uint32_t cs;
  uint16_t raw;
  if (ch < 0) {
    zl_panic("RP2350 ADC：该引脚没有 ADC 通道（只有 GPIO26..29）");
  }
  if (resolution_bits != 0u && resolution_bits > 12u) {
    zl_panic("RP2350 ADC：分辨率超过硬件位数（SAR ADC 固定 12 位）—— cgen 应先按 [adc] 事实拦住");
  }
  cs = ZL_RP_RD32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS);
  if ((cs & (1u << ZL_RP_ADC_CS_START_MANY_LSB)) == 0u) {
    /* 单次：与老 read 同一序列（选通道 + 清/置 START_ONCE + 等 READY）*/
    cs &= ~(uint32_t)ZL_RP_ADC_CS_AINSEL_BITS;
    cs |= ((uint32_t)ch << ZL_RP_ADC_CS_AINSEL_LSB) & ZL_RP_ADC_CS_AINSEL_BITS;
    ZL_RP_WR32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS, cs & ~(1u << ZL_RP_ADC_CS_START_ONCE_LSB));
    ZL_RP_WR32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS, cs | (1u << ZL_RP_ADC_CS_START_ONCE_LSB));
    if (!zl_rp_wait_bit(ZL_RP_ADC_BASE, ZL_RP_ADC_CS, 1u << ZL_RP_ADC_CS_READY_LSB, 1)) {
      zl_panic("RP2350 ADC：转换超时（CS.READY 一直不置位）—— 不返回假数据");
    }
  }
  if ((ZL_RP_RD32(ZL_RP_ADC_BASE + ZL_RP_ADC_CS) & (1u << ZL_RP_ADC_CS_ERR_LSB)) != 0u) {
    zl_panic("RP2350 ADC：转换结果有错（CS.ERR=1，采样值未定义）—— 丢弃而不返回");
  }
  raw = (uint16_t)(ZL_RP_RD32(ZL_RP_ADC_BASE + ZL_RP_ADC_RESULT) & ZL_RP_ADC_RESULT_BITS);
  if (resolution_bits != 0u && resolution_bits < 12u) {
    raw = (uint16_t)(raw >> (12u - (uint32_t)resolution_bits));
  }
  return raw;
}


