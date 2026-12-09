/* 芯片包提供的寄存器操作实现（真机档链接；单一置位/清位，不做无谓的 read-modify-write）
 *
 * ── 本文件的六个接口与它们的出处（逐条可核对）──────────────────────────────
 *
 * 位号/偏移统一以**生成物**为准：`registers.h`（由包内 `vendor/STM32F103.svd` 生成）。
 * 注释里的 `svd:NNNN` 就是 `vendor/STM32F103.svd` 的那一行，`sed -n NNNNp` 可逐条核对。
 * 行为/时序/公式来自 **RM0008**（STM32F10xxx 参考手册）：本仓库已核对过的章号只用
 * RCC §7、GPIO §9.1.4–§9.1.5、USART §27；I2C（第 26 章）、SPI（第 28 章）、ADC 章、
 * 通用定时器章按 **章名 + 寄存器名** 给（本机没有 RM0008 的 PDF，不编造小节号）。
 *
 * ── 寄存器访问的**唯一入口**（`ZL_HW_R` / `ZL_HW_W`）──────────────────────────
 *
 * 真机档：展开成一次 `*(volatile uint32_t *)…` 访存，clang 生成的就是 LDR/STR，**零开销**。
 *
 * 宿主档：`crates/zl/tests/hal_stm32f103.rs` 的夹具把这两个宏指向自己的「假寄存器文件 +
 * 设备模型」（`crates/zl/tests/fixtures/hal_stm32f103_fake.c`），于是**本文件的真实现**
 * 可以在开发机上被逐字节断言（I2C 的地址/寄存器/数据、SPI 的 MOSI 序列、USART 的收发、
 * PWM 的 ARR/CCR、ADC 的通道/采样，以及 NACK/超时各自的**具名错误码**）—— 不需要硬件，
 * 也不需要手写一份"测试用的驱动"（两份实现必然漂移）。为什么必须集中到这两个宏：
 * 假外设要看见**每一次写入**（DR 写两次相同的数据也要看见，只比对寄存器内容是分不出来的）。
 */
#include "drivers.h"

#ifndef ZL_HW_R
#define ZL_HW_R(addr) (*(volatile uint32_t *)(addr))
#endif
#ifndef ZL_HW_W
#define ZL_HW_W(addr, val) (*(volatile uint32_t *)(addr) = (uint32_t)(val))
#endif

/* 各外设寄存器读写：只是给上面两个宏套一层地址，读起来还像寄存器名 */
#define ZL_R(reg) ZL_HW_R(&(reg))
#define ZL_W(reg, val) ZL_HW_W(&(reg), (val))

/* ── GPIO 引脚配置的 4 位编码（RM0008 §9.1.4：CNF[3:2] | MODE[1:0]）──
 *   0x2 = 推挽输出 2MHz（通用输出）
 *   0x6 = **开漏输出 2MHz**（通用输出，CNF=01；高电平 = 释放，靠外部上拉拉高）
 *   0x4 = 浮空输入
 *   0x8 = 上/下拉输入（上下拉由 **ODR 位**选：ODR=1 上拉、ODR=0 下拉）
 *   0xB = 复用推挽输出 50MHz（USART TX / SPI SCK、MOSI / 定时器 PWM）
 *   0xF = 复用开漏输出 50MHz（I2C 的 SCL/SDA：开漏 + 外部上拉）
 *   0x0 = 模拟输入（ADC）
 * 位号见 svd:2668（CRL：MODE0[1:0] CNF0[3:2] …）/ svd:2784（CRH）。
 *
 * 0x6 的出处：RM0008 §9.1.4 的「Output MODE bits」表（Table 20）——
 *   CNF=00 通用推挽、**CNF=01 通用开漏**、CNF=10 复用推挽、CNF=11 复用开漏；
 *   MODE=10 = 输出模式、最大 2MHz。即 CNF[1:0]=01、MODE[1:0]=10 ⇒ 4 位编码
 *   `0b0110` = 0x6。厂商 SVD 只给 CRL/CRH 的位域（MODE0[1:0]/CNF0[3:2]…，svd:2668），
 *   不区分推挽/开漏（那是 RM0008 的语义）——所以这条事实标 RM0008，不标 SVD。
 *
 * **为什么单独一个函数**：`zl_gpio_init_pin` 是推挽（通用输出的复位默认形态）；
 * 1-Wire / DHT11/22 / 多器件单总线要"写高 = 释放、由外部上拉拉高"，必须走开漏。
 * 这条以前**被静默忽略**：`Gpio.Output(open_drain = true)` 被语言层接受，芯片驱动却
 * 仍配推挽 ⇒ 从机拉低时主机推挽输出高会**对灌电流**。现在两条路都落到这里：
 * `Gpio.OpenDrain` 种类，以及 `Gpio.Output(open_drain = true)`（cgen 生成
 * `zl_pin_od[]` 并按它选函数）。 */
#define ZL_GPIO_CFG_OUT_PP 0x2u
#define ZL_GPIO_CFG_OUT_OD 0x6u
#define ZL_GPIO_CFG_IN_FLOAT 0x4u
#define ZL_GPIO_CFG_IN_PULL 0x8u
#define ZL_GPIO_CFG_AF_PP 0xBu
#define ZL_GPIO_CFG_AF_OD 0xFu
#define ZL_GPIO_CFG_ANALOG 0x0u

static zl_gpioa_t *port_of(uint8_t port) {
  switch (port) {
  case ZL_PORT_A:
    return ZL_GPIOA;
  case ZL_PORT_B:
    return ZL_GPIOB;
  default:
    return ZL_GPIOC;
  }
}

/* 使能某个 GPIO 端口的时钟（RM0008 §7 的 RCC_APB2ENR.IOPxEN，svd:2244） */
static void gpio_clock(uint8_t port) {
  uint32_t en = (port == ZL_PORT_A)   ? ZL_RCC_APB2EN_IOPA
                : (port == ZL_PORT_B) ? ZL_RCC_APB2EN_IOPB
                                      : ZL_RCC_APB2EN_IOPC;
  ZL_W(ZL_RCC->APB2ENR, ZL_R(ZL_RCC->APB2ENR) | en);
}

/* 写某个引脚的 4 位配置（CRL = bit 0..7、CRH = bit 8..15） */
static void gpio_cfg(uint8_t port, uint8_t bit, uint32_t cfg) {
  zl_gpioa_t *g = port_of(port);
  if (bit < 8u) {
    uint32_t sh = (uint32_t)bit * 4u;
    ZL_W(g->CRL, (ZL_R(g->CRL) & ~(0xFu << sh)) | (cfg << sh));
  } else {
    uint32_t sh = ((uint32_t)bit - 8u) * 4u;
    ZL_W(g->CRH, (ZL_R(g->CRH) & ~(0xFu << sh)) | (cfg << sh));
  }
}

/* 使能端口时钟并把引脚配置为**推挽**输出（2MHz，CNF=00） */
void zl_gpio_init_pin(uint8_t port, uint8_t bit) {
  gpio_clock(port);
  gpio_cfg(port, bit, ZL_GPIO_CFG_OUT_PP);
}

/* 使能端口时钟并把引脚配置为**开漏**输出（2MHz，CNF=01；RM0008 §9.1.4 Table 20）。
 *
 * 电气语义：输出 1 = **高阻/释放**（引脚电平由外部上拉决定），输出 0 = 强拉低。
 * 因此 `zl_gpio_read_pin` 读 IDR 仍然读到总线真实电平（RM0008 §9.1.5 的输入采样），
 * 这正是 1-Wire「写 1 = 释放、读回看从机拉低」需要的形态。
 *
 * 不开漏的后果不是"慢一点"：推挽输出高、从机同时拉低 ⇒ **对灌电流**（可能损坏
 * 主机或从机）。所以这里没有"退化回推挽"的分支 —— 要么按 RM0008 配 CNF=01，
 * 要么调用方根本不该用这个函数。 */
void zl_gpio_init_pin_od(uint8_t port, uint8_t bit) {
  gpio_clock(port);
  gpio_cfg(port, bit, ZL_GPIO_CFG_OUT_OD);
}

/* ── 输入引脚：按声明的上下拉配置（RM0008 §9.1.4 的 CRL/CRH 编码） ──
 *
 * 每个引脚的 4 位 = CNF[1:0] | MODE[1:0]：
 *   CNF=10（0b10）、MODE=00（输入模式）⇒ 上/下拉输入，上下拉由 **ODR 位**选：
 *   ODR=1 → 上拉，ODR=0 → 下拉（RM0008 表 20「输入模式」）。
 *   CNF=01（0b01）、MODE=00 ⇒ 浮空输入。
 * 也就是说「配成输入」这一笔以前**完全没做**：`Gpio.InputPullUp` 的脚被当成输出配成推挽，
 * 硬件在主动驱动它（还驱动低电平），按键类程序读到的电平与接线无关（docs/15 S28）。 */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull) {
  zl_gpioa_t *g = port_of(port);
  gpio_clock(port);
  /* 4 位配置：none = 浮空输入(0b0100)、up/down = 上/下拉输入(0b1000) */
  gpio_cfg(port, bit, (pull == ZL_PULL_NONE) ? ZL_GPIO_CFG_IN_FLOAT : ZL_GPIO_CFG_IN_PULL);
  if (pull == ZL_PULL_NONE) {
    return; /* 浮空：ODR 不参与 */
  }
  /* 上下拉由 ODR 决定；用 BSRR 单次置位/清位，不做 read-modify-write。
   * ZL_PULL_UP → ODR=1（上拉）；ZL_PULL_DOWN → ODR=0（下拉）。
   * 2026-10-30 语言层补了 `Gpio.InputPullDown`（spec/stdlib.json 的 Gpio 族 paths），
   * 本包 `chip.toml` 的 PC13/PA0 也已标上它 ⇒ "down"这一支会真的走到（原先的注释说
   * "语言层今天不存在"，那是 2026-10-30 之前的事实）。 */
  if (pull == ZL_PULL_UP) {
    ZL_W(g->BSRR, 1u << bit);
  } else {
    ZL_W(g->BSRR, 1u << (bit + 16u));
  }
}

/* 读引脚电平：**输入数据寄存器 IDR**（RM0008 §9.1.5），不是"上次写入值"。
 * 这是 `is_high()` / `is_low()` 的唯一真值来源。
 * 顺带：开漏输出模式下 IDR 仍然反映引脚的真实电平（RM0008 §9.1.5 的输入采样），
 * 所以 I2C 的 ACK 读取也可以用这一份实现。 */
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit) {
  zl_gpioa_t *g = port_of(port);
  return (uint8_t)((ZL_R(g->IDR) >> bit) & 1u);
}

/* 单次置位/清位：BSRR 高 16 位清、低 16 位置（RM0008 §9.1.5，svd:3116）。
 * 用 BSRR 而不是读改写 ODR：别的位不会被这条写碰一下（无临界区也安全）。 */
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value) {
  zl_gpioa_t *g = port_of(port);
  ZL_W(g->BSRR, value ? (1u << bit) : (1u << (bit + 16u)));
}

/* ── 引脚 → ADC1 规则通道（RM0008 表 62：PA0..PA7 = IN0..IN7，PB0/PB1 = IN8/IN9） ──
 * 换算函数在 drivers.h 的 `zl_f1_adc_channel()`（宿主上可单独跑）。 */

void zl_adc_init_pin(uint8_t port, uint8_t bit) {
  int ch = zl_f1_adc_channel(port, bit);
  zl_adc1_t *a = ZL_ADC1;
  uint32_t adc_clk;
  if (ch < 0) {
    zl_panic("该引脚没有 ADC 通道（PA0..PA7 = IN0..IN7、PB0/PB1 = IN8/IN9）");
  }
  gpio_clock(port);
  ZL_W(ZL_RCC->APB2ENR, ZL_R(ZL_RCC->APB2ENR) | ZL_RCC_APB2EN_ADC1);
  /* ADC 时钟 = PCLK2 / ADCPRE。ADCPRE[15:14]（svd:1695）：00=/2、01=/4、10=/6、11=/8。
   * **以前这一笔完全没写** ⇒ 复位值 00 = PCLK2/2 = 36MHz，而 STM32F1 的 ADC 时钟上限是
   * 14MHz（数据手册的 ADC 特性表）—— 超频采样，读数会漂。取 /6：72/6 = 12MHz。 */
  ZL_W(ZL_RCC->CFGR, (ZL_R(ZL_RCC->CFGR) & ~(0x3u << 14)) | (0x2u << 14));
  adc_clk = ZL_PCLK2_HZ / 6u;
  if (adc_clk > 14000000u) {
    zl_panic("ADC 时钟超过 14MHz（ADCPRE=/6 后仍超）：这颗芯片的 ADC 不能跑这么快");
  }
  gpio_cfg(port, bit, ZL_GPIO_CFG_ANALOG);

  /* 上电 + 校准（RM0008 的 ADC 章「校准」：ADON=1 → 等待 tSTAB → RSTCAL → CAL） */
  ZL_W(a->CR2, ZL_R(a->CR2) | 1u); /* ADON[0]（svd:12879） */
  zl_delay_us(1u);                 /* tSTAB（微秒级；DWT 计数器，见文件末尾） */
  ZL_W(a->CR2, ZL_R(a->CR2) | (1u << 3)); /* RSTCAL[3]：复位校准寄存器 */
  {
    u32 n = ZL_HW_TIMEOUT;
    while ((ZL_R(a->CR2) & (1u << 3)) != 0u) {
      if (--n == 0u) {
        zl_panic("ADC 复位校准超时（RSTCAL 不落）");
      }
    }
  }
  ZL_W(a->CR2, ZL_R(a->CR2) | (1u << 2)); /* CAL[2]：开始校准 */
  {
    u32 n = ZL_HW_TIMEOUT;
    while ((ZL_R(a->CR2) & (1u << 2)) != 0u) {
      if (--n == 0u) {
        zl_panic("ADC 校准超时（CAL 不落）");
      }
    }
  }
  /* 采样时间：**按这个引脚的通道**写，不再一律写通道 3（以前那一笔把 SMP3 改了七次，
   * 被采的通道还停在 1.5 个周期）。编码 101 = 55.5 个 ADC 时钟（`ZL_ADC_SMP_55C5`）。 */
  if (zl_f1_adc_smp_in_smpr1(ch)) {
    uint32_t sh = zl_f1_adc_smp_shift(ch);
    ZL_W(a->SMPR1, (ZL_R(a->SMPR1) & ~(0x7u << sh)) | ((uint32_t)ZL_ADC_SMP_55C5 << sh));
  } else {
    uint32_t sh = zl_f1_adc_smp_shift(ch);
    ZL_W(a->SMPR2, (ZL_R(a->SMPR2) & ~(0x7u << sh)) | ((uint32_t)ZL_ADC_SMP_55C5 << sh));
  }
}

uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit) {
  int ch = zl_f1_adc_channel(port, bit);
  zl_adc1_t *a = ZL_ADC1;
  if (ch < 0) {
    zl_panic("该引脚没有 ADC 通道（PA0..PA7 = IN0..IN7、PB0/PB1 = IN8/IN9）");
  }
  /* 规则序列：长度 1（SQR1.L[23:20] = 0，svd:13237）、第一个转换 = 该通道（SQR3[4:0]，svd:13336）*/
  ZL_W(a->SQR1, ZL_R(a->SQR1) & ~(0xFu << 20));
  ZL_W(a->SQR3, (ZL_R(a->SQR3) & ~0x1Fu) | (uint32_t)ch);
  /* 软件触发：EXTSEL[19:17] = 111（SWSTART）、EXTTRIG[20] = 1、再置 SWSTART[22]
   * （RM0008 的 ADC 章「用软件触发规则转换」）。以前 EXTSEL 没写成 111。 */
  ZL_W(a->CR2, (ZL_R(a->CR2) & ~(0x7u << 17)) | (0x7u << 17) | (1u << 20));
  ZL_W(a->CR2, ZL_R(a->CR2) | (1u << 22)); /* SWSTART */
  {
    u32 n = ZL_HW_TIMEOUT;
    /* 等 **EOC[1]**（svd:12736）。以前等的是 bit0（= AWD 模拟看门狗标志）——
     * 那个位在普通转换里永远不置，于是每次读 ADC 都要走满超时再停机。 */
    while ((ZL_R(a->SR) & (1u << 1)) == 0u) {
      if (--n == 0u) {
        zl_panic("ADC 转换超时（EOC 未置位）");
      }
    }
  }
  /* 读 DR 同时清 EOC（RM0008 的 ADC 章：EOC 由读 DR 清除），数据在 DATA[15:0]（svd:13502）*/
  return (uint16_t)(ZL_R(a->DR) & 0xFFFu);
}

/* ── ADC 扩展接口（2026-11-02）：可配分辨率 + 连续转换（**无软件状态**）────────────
 *
 * 芯片包的 `.bss` 必须为 0（CH32V003 只有 2KB SRAM，`hal_*` 测试把这条钉死了）⇒ 这里**不存
 * 任何静态变量**：
 *   · 连续模式从硬件 `ADC_CR2.CONT` 读回（init_ex 写、read_ex 判），不靠软件标志；
 *   · 分辨率由调用方每次把 `resolution_bits` 传给 `zl_adc_read_pin_ex()`，按 `(12−N)` 右移
 *     （**取高位、不缩放**；LSB 代表的电压变大，读数仍是未校准原始码）。
 * 老接口 `zl_adc_read_pin()` 仍是「12 位满分辨率 + 单次」，默认路径行为与以前完全一致。
 *
 * 出处：`vendor/STM32F103.svd` 的 `ADC_CR2.CONT`（svd:12962-12965「Continuous conversion」）、
 * `SWSTART`（svd:12896）、规则序列 `SQR1/SQR3`（svd:13237/13336）、`DR`（svd:13503-13525）。
 * **真板未验证 ✗**。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous) {
  int ch = zl_f1_adc_channel(port, bit);
  zl_adc1_t *a = ZL_ADC1;
  if (ch < 0) {
    zl_panic("该引脚没有 ADC 通道（PA0..PA7 = IN0..IN7、PB0/PB1 = IN8/IN9）");
  }
  if (resolution_bits != 0u && resolution_bits > 12u) {
    zl_panic("ADC 分辨率超过硬件位数（STM32F103 固定 12 位）—— cgen 应先按 [adc] 事实拦住");
  }
  zl_adc_init_pin(port, bit); /* 上电/校准/采样时间（与老路径同一份实现）*/
  /* 规则序列（长度 1、该通道）——连续/单次都要配一次 */
  ZL_W(a->SQR1, ZL_R(a->SQR1) & ~(0xFu << 20));
  ZL_W(a->SQR3, (ZL_R(a->SQR3) & ~0x1Fu) | (uint32_t)ch);
  ZL_W(a->CR2, (ZL_R(a->CR2) & ~(0x7u << 17)) | (0x7u << 17) | (1u << 20));
  if (continuous != 0u) {
    ZL_W(a->CR2, ZL_R(a->CR2) | (1u << 1));  /* CONT[1]：连续转换 */
    ZL_W(a->CR2, ZL_R(a->CR2) | (1u << 22)); /* SWSTART：启动第一轮 */
  } else {
    ZL_W(a->CR2, ZL_R(a->CR2) & ~(1u << 1)); /* 单次：确保 CONT 关掉（同脚从连续切回）*/
  }
}

uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits) {
  int ch = zl_f1_adc_channel(port, bit);
  zl_adc1_t *a = ZL_ADC1;
  uint16_t raw;
  if (ch < 0) {
    zl_panic("该引脚没有 ADC 通道（PA0..PA7 = IN0..IN7、PB0/PB1 = IN8/IN9）");
  }
  if (resolution_bits != 0u && resolution_bits > 12u) {
    zl_panic("ADC 分辨率超过硬件位数（STM32F103 固定 12 位）—— cgen 应先按 [adc] 事实拦住");
  }
  if ((ZL_R(a->CR2) & (1u << 1)) == 0u) {
    /* 单次：每次读都重新触发（与老 read 同一序列）*/
    ZL_W(a->SQR1, ZL_R(a->SQR1) & ~(0xFu << 20));
    ZL_W(a->SQR3, (ZL_R(a->SQR3) & ~0x1Fu) | (uint32_t)ch);
    ZL_W(a->CR2, (ZL_R(a->CR2) & ~(0x7u << 17)) | (0x7u << 17) | (1u << 20));
    ZL_W(a->CR2, ZL_R(a->CR2) | (1u << 22));
  }
  {
    u32 n = ZL_HW_TIMEOUT;
    while ((ZL_R(a->SR) & (1u << 1)) == 0u) { /* 等 EOC（单次/连续都置位）*/
      if (--n == 0u) {
        zl_panic("ADC 转换超时（EOC 未置位）");
      }
    }
  }
  raw = (uint16_t)(ZL_R(a->DR) & 0xFFFu);
  if (resolution_bits != 0u && resolution_bits < 12u) {
    raw = (uint16_t)(raw >> (12u - (uint32_t)resolution_bits));
  }
  return raw;
}


/* ── 引脚 → USART（默认映射：PA9=USART1_TX / PA10=USART1_RX，RM0008 表 55） ── */
typedef struct {
  uint8_t tx_port;
  uint8_t tx_bit;
  uint8_t rx_port;
  uint8_t rx_bit;
  zl_usart1_t *usart;
  uint32_t apb2en;
  uint32_t pclk_hz; /* 该 USART 所在总线的时钟 */
} zl_uart_map_t;

static const zl_uart_map_t zl_uart_map[] = {
    {ZL_PORT_A, 9, ZL_PORT_A, 10, ZL_USART1, ZL_RCC_APB2EN_USART1, ZL_PCLK2_HZ},
};

/* 认 TX 或 RX 任一脚：板级包把 Uart 绑在 PA9，但 `[pin.pa10]` 也声明了 Uart 能力，
 * 绑在 RX 上也应当能用（两脚一起配，收发的都是同一路 USART）。 */
static const zl_uart_map_t *uart_of(uint8_t port, uint8_t bit) {
  for (unsigned i = 0; i < sizeof(zl_uart_map) / sizeof(zl_uart_map[0]); i++) {
    const zl_uart_map_t *m = &zl_uart_map[i];
    if ((m->tx_port == port && m->tx_bit == bit) || (m->rx_port == port && m->rx_bit == bit)) {
      return m;
    }
  }
  return 0;
}

/* USART 的 SR 位（RM0008 §27 的 USART_SR，svd:12315）：
 * TXE[7] 发送数据空、TC[6] 发送完成、RXNE[5] 接收非空、
 * ORE[3] 溢出、NE[2] 噪声、FE[1] 帧错、PE[0] 校验错。 */
#define ZL_USART_SR_TXE (1u << 7)
#define ZL_USART_SR_TC (1u << 6)
#define ZL_USART_SR_RXNE (1u << 5)
#define ZL_USART_SR_ERR_MASK 0xFu

/* USART 的 CR1 位（svd:12437）：UE[13] 使能、TE[3] 发送、RE[2] 接收 */
#define ZL_USART_CR1_UE (1u << 13)
#define ZL_USART_CR1_TE (1u << 3)
#define ZL_USART_CR1_RE (1u << 2)

void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  const zl_uart_map_t *m = uart_of(port, bit);
  zl_usart1_t *u;
  uint32_t brr;
  if (m == 0) {
    zl_panic("该引脚不是串口（USART1: TX=PA9 / RX=PA10）");
  }
  if (baud == 0u) {
    zl_panic("串口波特率不能为 0");
  }
  gpio_clock(m->tx_port);
  ZL_W(ZL_RCC->APB2ENR, ZL_R(ZL_RCC->APB2ENR) | m->apb2en);
  gpio_cfg(m->tx_port, m->tx_bit, ZL_GPIO_CFG_AF_PP);    /* 复用推挽 */
  gpio_cfg(m->rx_port, m->rx_bit, ZL_GPIO_CFG_IN_FLOAT); /* 浮空输入 */

  brr = zl_f1_uart_brr(m->pclk_hz, baud); /* 换算在 drivers.h（宿主上逐条对账） */
  if (brr > 0xFFFFu || brr == 0u) {
    zl_panic("波特率不可表示：BRR 超出 16 位（太快或太慢）");
  }
  u = m->usart;
  ZL_W(u->CR1, 0u); /* 先关掉再改（UE=0 才能改波特率/帧格式） */
  ZL_W(u->BRR, brr);
  /* 清掉复位残留的错误标志：读 SR 再读 DR（RM0008 §27：PE/FE/NE/ORE 的清除条件） */
  (void)ZL_R(u->SR);
  (void)ZL_R(u->DR);
  /* UE | TE | RE：使能、发送、接收（8 位、无校验、1 停止位 = 复位值，不动 CR1 的其余位）*/
  ZL_W(u->CR1, ZL_USART_CR1_UE | ZL_USART_CR1_TE | ZL_USART_CR1_RE);
}

void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  const zl_uart_map_t *m = uart_of(port, bit);
  uint32_t brr;
  if (m == 0) {
    zl_panic("该引脚不是串口（USART1: TX=PA9 / RX=PA10）");
  }
  if (baud == 0u) {
    zl_panic("串口波特率不能为 0");
  }
  brr = zl_f1_uart_brr(m->pclk_hz, baud);
  if (brr > 0xFFFFu || brr == 0u) {
    zl_panic("波特率不可表示：BRR 超出 16 位（太快或太慢）");
  }
  ZL_W(m->usart->BRR, brr);
}

int zl_uart_tx_ready_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  if (m == 0) {
    return -1;
  }
  return (ZL_R(m->usart->SR) & ZL_USART_SR_TXE) != 0u ? 1 : 0;
}

int zl_uart_rx_ready_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  if (m == 0) {
    return -1;
  }
  return (ZL_R(m->usart->SR) & ZL_USART_SR_RXNE) != 0u ? 1 : 0;
}

void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte) {
  const zl_uart_map_t *m = uart_of(port, bit);
  u32 n = ZL_HW_TIMEOUT;
  if (m == 0) {
    zl_panic("该引脚不是串口（USART1: TX=PA9 / RX=PA10）");
  }
  while ((ZL_R(m->usart->SR) & ZL_USART_SR_TXE) == 0u) { /* 等 TXE */
    if (--n == 0u) {
      zl_panic("串口发送超时（TXE 不置位）");
    }
  }
  ZL_W(m->usart->DR, byte);
}

/* 发送完成：等 **TC**（不是 TXE —— TXE 只表示 DR 空，最后一个字节可能还在移位寄存器里）。
 * 关掉串口/切 485 方向/复位前必须等这一步（RM0008 §27 的 USART_SR.TC）。 */
void zl_uart_tx_flush_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  u32 n = ZL_HW_TIMEOUT;
  if (m == 0) {
    zl_panic("该引脚不是串口（USART1: TX=PA9 / RX=PA10）");
  }
  while ((ZL_R(m->usart->SR) & ZL_USART_SR_TC) == 0u) {
    if (--n == 0u) {
      zl_panic("串口发送完成超时（TC 不置位）");
    }
  }
}

int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  if (m == 0) {
    return -1;
  }
  if ((ZL_R(m->usart->SR) & ZL_USART_SR_RXNE) == 0u) { /* RXNE */
    return -1;
  }
  return (int)(ZL_R(m->usart->DR) & 0xFFu);
}

int zl_uart_error_bits_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  if (m == 0) {
    return -1;
  }
  /* SR：PE(0) FE(1) NE(2) ORE(3) → 同名位（`zl_uart_hooks.error_bits` 的约定） */
  return (int)(ZL_R(m->usart->SR) & ZL_USART_SR_ERR_MASK);
}

/* 清错误位：RM0008 §27 规定 PE/FE/NE/ORE 的清除条件是**先读 SR 再读 DR**。
 * 代价：DR 读会顺带丢弃一个已收字节 —— 所以只在这里做，不在读字节的路径上偷偷清。 */
void zl_uart_clear_errors_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  if (m == 0) {
    zl_panic("该引脚不是串口（USART1: TX=PA9 / RX=PA10）");
  }
  (void)ZL_R(m->usart->SR);
  (void)ZL_R(m->usart->DR);
}

/* ── 引脚 → 定时器通道（STM32F103 无重映射时的默认映射，RM0008 表 9） ──
 * 只登记当前板级包用到的组合；不支持的引脚 → 初始化时停机（不静默）。 */
typedef struct {
  uint8_t port;
  uint8_t bit;
  zl_tim2_t *tim;
  uint32_t apb1en;
  uint8_t channel; /* 1..4 */
} zl_pwm_map_t;

static const zl_pwm_map_t zl_pwm_map[] = {
    {ZL_PORT_A, 1, ZL_TIM2, ZL_RCC_APB1EN_TIM2, 2}, /* PA1 = TIM2_CH2 */
    {ZL_PORT_A, 6, ZL_TIM3, ZL_RCC_APB1EN_TIM3, 1}, /* PA6 = TIM3_CH1 */
    {ZL_PORT_B, 0, ZL_TIM3, ZL_RCC_APB1EN_TIM3, 3}, /* PB0 = TIM3_CH3 */
    {ZL_PORT_B, 1, ZL_TIM3, ZL_RCC_APB1EN_TIM3, 4}, /* PB1 = TIM3_CH4 */
};

static const zl_pwm_map_t *pwm_of(uint8_t port, uint8_t bit) {
  for (unsigned i = 0; i < sizeof(zl_pwm_map) / sizeof(zl_pwm_map[0]); i++) {
    if (zl_pwm_map[i].port == port && zl_pwm_map[i].bit == bit) {
      return &zl_pwm_map[i];
    }
  }
  return 0;
}

/* TIMx 的位（RM0008 的通用定时器章）：
 * CR1.CEN[0] 计数使能、CR1.ARPE[7] 自动重装预装载（svd:9501）
 * CCMR1/2 的 OCxM[2:0] = 110（PWM 模式 1）、OCxPE 预装载（svd:9865）
 * CCER 的 CCxE 使能、CCxP 极性（svd:10127）
 * EGR.UG[0] 产生更新事件（把 PSC/ARR 真正装进影子寄存器，svd:9814） */
#define ZL_TIM_CR1_CEN (1u << 0)
#define ZL_TIM_CR1_ARPE (1u << 7)
#define ZL_TIM_EGR_UG (1u << 0)
#define ZL_TIM_OCM_PWM1 0x6u
/* CCER 每通道 4 位一组：CCxE = 组内 bit0、CCxP = 组内 bit1（TIM2/TIM3 同布局；
 * 出处：vendor/STM32F103.svd 的 TIM2.CCER（svd:10127）字段 CC1P/CC2P/CC3P/CC4P
 * bitOffset 1/5/9/13，见 svd:10138-10184）。task-53 用它做输出极性。 */
#define ZL_TIM_CCxE_SHIFT(ch) (((uint32_t)(ch) - 1u) * 4u)
#define ZL_TIM_CCxP_SHIFT(ch) (ZL_TIM_CCxE_SHIFT(ch) + 1u)

static volatile uint32_t *tim_ccr_reg(const zl_pwm_map_t *m) {
  switch (m->channel) {
  case 1u:
    return &m->tim->CCR1;
  case 2u:
    return &m->tim->CCR2;
  case 3u:
    return &m->tim->CCR3;
  default:
    return &m->tim->CCR4;
  }
}

void zl_pwm_init_pin(uint8_t port, uint8_t bit, uint32_t hz) {
  const zl_pwm_map_t *m = pwm_of(port, bit);
  zl_tim2_t *t;
  uint32_t psc = 0u, arr = 0u;
  if (m == 0) {
    zl_panic("该引脚不支持 PWM（PA1=TIM2_CH2、PA6=TIM3_CH1、PB0=TIM3_CH3、PB1=TIM3_CH4）");
  }
  if (zl_f1_pwm_psc_arr(ZL_TIMER_CLK_HZ, hz, &psc, &arr) == 0) {
    zl_panic("PWM 频率不可表示（1MHz 计数下支持 16Hz..1MHz）");
  }
  gpio_clock(port);
  ZL_W(ZL_RCC->APB1ENR, ZL_R(ZL_RCC->APB1ENR) | m->apb1en);
  gpio_cfg(port, bit, ZL_GPIO_CFG_AF_PP);

  t = m->tim;
  ZL_W(t->CR1, 0u); /* 先停：改 PSC/ARR 前把计数器关掉 */
  ZL_W(t->PSC, psc);
  ZL_W(t->ARR, arr);
  /* PWM 模式 1 + 预装载：CCMR 的 OCxM=110、OCxPE=1 */
  if (m->channel <= 2u) {
    uint32_t sh = (m->channel == 1u) ? 4u : 12u;
    ZL_W(t->CCMR1_Output, ZL_R(t->CCMR1_Output) | (ZL_TIM_OCM_PWM1 << sh) | (1u << (sh - 1u)));
  } else {
    uint32_t sh = (m->channel == 3u) ? 4u : 12u;
    ZL_W(t->CCMR2_Output, ZL_R(t->CCMR2_Output) | (ZL_TIM_OCM_PWM1 << sh) | (1u << (sh - 1u)));
  }
  ZL_W(t->CCER, ZL_R(t->CCER) | (1u << ((uint32_t)(m->channel - 1u) * 4u))); /* CCxE */
  ZL_W(t->EGR, ZL_TIM_EGR_UG); /* 装载 PSC/ARR */
  ZL_W(t->CR1, ZL_TIM_CR1_ARPE | ZL_TIM_CR1_CEN);
}

void zl_pwm_write_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t percent) {
  const zl_pwm_map_t *m = pwm_of(port, bit);
  volatile uint32_t *ccr;
  uint32_t psc = 0u, arr = 0u;
  if (m == 0) {
    zl_panic("该引脚不支持 PWM（PA1=TIM2_CH2、PA6=TIM3_CH1、PB0=TIM3_CH3、PB1=TIM3_CH4）");
  }
  if (percent > 100u) {
    zl_panic("PWM 占空比超出 0..100（不静默夹取）");
  }
  if (zl_f1_pwm_psc_arr(ZL_TIMER_CLK_HZ, hz, &psc, &arr) == 0) {
    zl_panic("PWM 频率不可表示（1MHz 计数下支持 16Hz..1MHz）");
  }
  /* 频率变了就同步 ARR/PSC —— 以前只写 CCR，ARR 还留在 init 的那个频率上，
   * 于是"换频率"实际上只改了占空比的换算基准（读数与实际输出对不上）。 */
  if (ZL_R(m->tim->ARR) != arr) {
    ZL_W(m->tim->PSC, psc);
    ZL_W(m->tim->ARR, arr);
    ZL_W(m->tim->EGR, ZL_TIM_EGR_UG);
  }
  ccr = tim_ccr_reg(m);
  ZL_W(*ccr, zl_f1_pwm_ccr(arr, percent));
}

/* 关通道：清 CCxE（svd:10127 的 CCxE 位），引脚回到普通 GPIO 输出（调用方可再配） */
void zl_pwm_off_pin(uint8_t port, uint8_t bit) {
  const zl_pwm_map_t *m = pwm_of(port, bit);
  if (m == 0) {
    zl_panic("该引脚不支持 PWM（PA1=TIM2_CH2、PA6=TIM3_CH1、PB0=TIM3_CH3、PB1=TIM3_CH4）");
  }
  ZL_W(m->tim->CCER, ZL_R(m->tim->CCER) & ~(1u << ((uint32_t)(m->channel - 1u) * 4u)));
}

/* ── PWM 扩展接口（2026-11-03）：输出极性 invert（task-53）────────────────────
 *
 * 老接口 `zl_pwm_init_pin()` 逐字保留（默认 = 硬件复位极性/非反相，生成 C 与产物不变）。
 * 极性位 = `TIMx_CCER` 的 `CCxP`（每通道 4 位一组的 bit1，即 `CCxE` 的相邻高位）：
 *   SVD 出处：本包 `vendor/STM32F103.svd` 的 TIM2.CCER（svd:10127，resetValue 0x0000
 *   svd:10135）—— `CC1P` bitOffset 1（svd:10180-10184）、`CC2P` bitOffset 5
 *   （svd:10166-10170）、`CC3P` bitOffset 9（svd:10152-10156）、`CC4P` bitOffset 13
 *   （svd:10138-10142），字段描述均为「Capture/Compare N output Polarity」；
 *   TIM3 在 SVD 里与 TIM2 同布局（TIM3 由 TIM2 派生）。
 * **出处等级（如实登记）**：SVD 只给"这是极性子段"与位号，**没有 0/1 的枚举值**；
 * 本包按"CCER 复位值 0x0000 = 现有非反相默认行为"实现 **invert != 0 ⇒ 置 1**
 *（低电平有效），这是"字段名 + 复位值"级的推断，没有 RM0008 的页号 ⇒ **真板未验证 ✗**。
 * 占空比语义不变：`zl_pwm_write_pin(..., percent)` 的 percent 仍是高电平占比，
 * 反相完全由这个硬件极性位完成（不把 percent 换成 100-percent：0%/100% 边界会错）。 */
void zl_pwm_init_pin_ex(uint8_t port, uint8_t bit, uint32_t hz, uint8_t invert) {
  const zl_pwm_map_t *m;
  uint32_t sh;
  zl_pwm_init_pin(port, bit, hz); /* 老路径：校验/引脚复用/PSC/ARR/CCMR/CCxE/开跑 */
  m = pwm_of(port, bit);
  if (m == 0) {
    zl_panic("该引脚不支持 PWM（PA1=TIM2_CH2、PA6=TIM3_CH1、PB0=TIM3_CH3、PB1=TIM3_CH4）");
  }
  sh = ZL_TIM_CCxP_SHIFT(m->channel);
  if (invert != 0u) {
    ZL_W(m->tim->CCER, ZL_R(m->tim->CCER) | (1u << sh)); /* 反相：低电平有效 */
  } else {
    ZL_W(m->tim->CCER, ZL_R(m->tim->CCER) & ~(1u << sh)); /* 非反相：高电平有效 */
  }
}

/* ══ I2C（主机、7 位地址）══════════════════════════════════════════════════════
 *
 * 出处：**RM0008 第 26 章「Inter-integrated circuit (I2C)」** —— 主发送/主接收的
 * 事件流程（SB / ADDR / TxE / BTF / RxNE / AF / STOPF）、CCR/TRISE 的时钟公式、
 * AF 的清除条件（写 0）、ADDR 的清除条件（读 SR1 再读 SR2）、STOP 后等 BUSY 落下。
 * 位号见 svd:11427（CR1）、11524（CR2）、11631（DR）、11648（SR1）、11762（SR2）、
 * 11825（CCR）、11855（TRISE）。
 *
 * 引脚：I2C1 = SCL/PB6 + SDA/PB7；I2C2 = SCL/PB10 + SDA/PB11（STM32F103 数据手册的
 * 引脚定义表，无重映射）。两脚都配 **复用开漏**（I2C 是线与总线，必须开漏 + 外部上拉）。
 */
#define ZL_I2C_CR1_PE (1u << 0)
#define ZL_I2C_CR1_START (1u << 8)
#define ZL_I2C_CR1_STOP (1u << 9)
#define ZL_I2C_CR1_ACK (1u << 10)
#define ZL_I2C_CR1_SWRST (1u << 15)

#define ZL_I2C_SR1_SB (1u << 0)
#define ZL_I2C_SR1_ADDR (1u << 1)
#define ZL_I2C_SR1_BTF (1u << 2)
#define ZL_I2C_SR1_RXNE (1u << 6)
#define ZL_I2C_SR1_TXE (1u << 7)
#define ZL_I2C_SR1_BERR (1u << 8)
#define ZL_I2C_SR1_ARLO (1u << 9)
#define ZL_I2C_SR1_AF (1u << 10)
#define ZL_I2C_SR1_OVR (1u << 11)

#define ZL_I2C_SR2_MSL (1u << 0)
#define ZL_I2C_SR2_BUSY (1u << 1)

#define ZL_I2C_CCR_FS (1u << 15)

typedef struct {
  uint8_t scl_port;
  uint8_t scl_bit;
  uint8_t sda_port;
  uint8_t sda_bit;
  zl_i2c1_t *regs;
  uint32_t apb1en;
} zl_i2c_map_t;

static const zl_i2c_map_t zl_i2c_map[] = {
    {ZL_PORT_B, 6, ZL_PORT_B, 7, ZL_I2C1, ZL_RCC_APB1EN_I2C1},     /* I2C1 默认引脚 */
    {ZL_PORT_B, 10, ZL_PORT_B, 11, ZL_I2C2, ZL_RCC_APB1EN_I2C2},   /* I2C2 默认引脚 */
};

static uint32_t zl_i2c_hz[sizeof(zl_i2c_map) / sizeof(zl_i2c_map[0])];

static const zl_i2c_map_t *i2c_of(uint8_t scl_port, uint8_t scl_bit, unsigned *idx) {
  for (unsigned i = 0; i < sizeof(zl_i2c_map) / sizeof(zl_i2c_map[0]); i++) {
    if (zl_i2c_map[i].scl_port == scl_port && zl_i2c_map[i].scl_bit == scl_bit) {
      if (idx != 0) {
        *idx = i;
      }
      return &zl_i2c_map[i];
    }
  }
  return 0;
}

/* 有界等待：真 ⇒ 1；用光 `ZL_HW_TIMEOUT` ⇒ 0（**调用方必须报具名错误**，不许当作成功）*/
static int wait_set(volatile uint32_t *reg, uint32_t mask) {
  u32 n = ZL_HW_TIMEOUT;
  while ((ZL_R(*reg) & mask) == 0u) {
    if (--n == 0u) {
      return 0;
    }
  }
  return 1;
}

static int wait_clear(volatile uint32_t *reg, uint32_t mask) {
  u32 n = ZL_HW_TIMEOUT;
  while ((ZL_R(*reg) & mask) != 0u) {
    if (--n == 0u) {
      return 0;
    }
  }
  return 1;
}

/* SR1 里「写 0 清除」的几个位（RM0008 第 26 章 SR1 的 BERR/ARLO/AF/OVR）*/
static void i2c_clear_error_flags(const zl_i2c_map_t *m, uint32_t mask) {
  ZL_W(m->regs->SR1, ~mask);
}

static int i2c_bus_error(const zl_i2c_map_t *m) {
  uint32_t sr1 = ZL_R(m->regs->SR1);
  if (sr1 & ZL_I2C_SR1_BERR) {
    i2c_clear_error_flags(m, ZL_I2C_SR1_BERR);
    return ZL_I2C_ERR_BERR;
  }
  if (sr1 & ZL_I2C_SR1_ARLO) {
    i2c_clear_error_flags(m, ZL_I2C_SR1_ARLO);
    return ZL_I2C_ERR_ARLO;
  }
  if (sr1 & ZL_I2C_SR1_OVR) {
    i2c_clear_error_flags(m, ZL_I2C_SR1_OVR);
    return ZL_I2C_ERR_OVR;
  }
  return ZL_I2C_OK;
}

/* 时序寄存器：PE=0 → FREQ/CCR/TRISE → PE=1（RM0008 第 26 章：PE=0 时才能改配置）*/
static int i2c_set_clock(const zl_i2c_map_t *m, uint32_t hz) {
  uint32_t pclk1_mhz = ZL_PCLK1_HZ / 1000000u;
  int fast = (hz > 100000u);
  uint32_t ccr = zl_f1_i2c_ccr(ZL_PCLK1_HZ, hz, fast);
  uint32_t trise = zl_f1_i2c_trise(ZL_PCLK1_HZ, fast);
  if (hz < 10000u || hz > 400000u) {
    return ZL_I2C_ERR_HZ; /* 标准模式 ≤100k、快速模式 ≤400k（RM0008 第 26 章模式定义）*/
  }
  if (pclk1_mhz == 0u || pclk1_mhz > 0x3Fu) {
    return ZL_I2C_ERR_HZ; /* CR2.FREQ[5:0] 是 MHz，1..63（svd:11524）*/
  }
  if (ccr < (fast ? 1u : 4u) || ccr > 0xFFFu) {
    return ZL_I2C_ERR_HZ; /* CCR[11:0] 的范围（标准模式要求 ≥4）*/
  }
  if (trise > 0x3Fu) {
    return ZL_I2C_ERR_HZ; /* TRISE[5:0] 只有 6 位（svd:11855）*/
  }
  ZL_W(m->regs->CR1, 0u);                        /* PE=0 */
  ZL_W(m->regs->CR2, pclk1_mhz & 0x3Fu);         /* FREQ[5:0] */
  ZL_W(m->regs->CCR, (fast ? ZL_I2C_CCR_FS : 0u) | (ccr & 0xFFFu)); /* DUTY=0 */
  ZL_W(m->regs->TRISE, trise & 0x3Fu);
  ZL_W(m->regs->CR1, ZL_I2C_CR1_PE | ZL_I2C_CR1_ACK); /* 使能，ACK 默认回 */
  return ZL_I2C_OK;
}

void zl_i2c_init_pin(uint8_t scl_port, uint8_t scl_bit, uint32_t hz) {
  unsigned idx = 0;
  const zl_i2c_map_t *m = i2c_of(scl_port, scl_bit, &idx);
  int rc;
  if (m == 0) {
    zl_panic("该引脚不是 I2C 的 SCL（I2C1: SCL=PB6/SDA=PB7、I2C2: SCL=PB10/SDA=PB11）");
  }
  gpio_clock(m->scl_port);
  gpio_clock(m->sda_port);
  ZL_W(ZL_RCC->APB1ENR, ZL_R(ZL_RCC->APB1ENR) | m->apb1en);
  gpio_cfg(m->scl_port, m->scl_bit, ZL_GPIO_CFG_AF_OD);
  gpio_cfg(m->sda_port, m->sda_bit, ZL_GPIO_CFG_AF_OD);
  /* 软复位一次：把可能被上次异常拉死的总线状态清掉（RM0008 第 26 章的 CR1.SWRST）*/
  ZL_W(m->regs->CR1, ZL_I2C_CR1_SWRST);
  ZL_W(m->regs->CR1, 0u);
  rc = i2c_set_clock(m, hz);
  if (rc != ZL_I2C_OK) {
    zl_panic("I2C 频率不可表示（支持 10kHz..400kHz：标准模式 ≤100kHz、快速模式 ≤400kHz）");
  }
  zl_i2c_hz[idx] = hz;
}

int zl_i2c_recover_pin(uint8_t scl_port, uint8_t scl_bit) {
  unsigned idx = 0;
  const zl_i2c_map_t *m = i2c_of(scl_port, scl_bit, &idx);
  if (m == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  /* 软复位：PE 先清，再 SWRST=1 → 0（RM0008 第 26 章 CR1.SWRST 的用法）*/
  ZL_W(m->regs->CR1, 0u);
  ZL_W(m->regs->CR1, ZL_I2C_CR1_SWRST);
  ZL_W(m->regs->CR1, 0u);
  if (zl_i2c_hz[idx] == 0u) {
    return ZL_I2C_ERR_NOT_INIT;
  }
  return i2c_set_clock(m, zl_i2c_hz[idx]);
}

/* 发起始：`repeated != 0` 表示**重复起始**（还在主机态、BUSY 一直是 1）。
 *
 * 为什么"重复起始不能等 BUSY 落"：BUSY 表示**总线**忙（RM0008 第 26 章 SR2.BUSY），
 * 重复起始的整个前提就是"总线仍被我方占着" —— 等 BUSY=0 会一直等到超时，
 * 于是「写寄存器 → 重复起始 → 读」这条最常用的 EEPROM/传感器读法直接失败。 */
static int i2c_start(const zl_i2c_map_t *m, int repeated) {
  zl_i2c1_t *r = m->regs;
  if (!repeated && !wait_clear(&r->SR2, ZL_I2C_SR2_BUSY)) {
    return ZL_I2C_ERR_TIMEOUT_BUSY;
  }
  ZL_W(r->CR1, ZL_R(r->CR1) | ZL_I2C_CR1_START);
  if (!wait_set(&r->SR1, ZL_I2C_SR1_SB)) {
    return ZL_I2C_ERR_TIMEOUT_START;
  }
  return i2c_bus_error(m);
}

/* 地址阶段：写地址字节 → 等 ADDR（ACK）或 AF（NACK）→ 读 SR1+SR2 清 ADDR
 *
 * `nread` 只在读方向有意义：RM0008 第 26 章「主接收者」的 **1 字节** 情形要求在清 ADDR
 * **之前**就把 ACK 清掉（方法 2）—— 等到清完 ADDR 再清 ACK，第一个字节的应答位可能已经
 * 采样过了，从机会继续发第二个字节。多字节读则在"最后一个字节之前"清 ACK（见 i2c_get）。 */
static int i2c_send_addr_n(const zl_i2c_map_t *m, uint8_t addr7, uint8_t rd, uint16_t nread) {
  zl_i2c1_t *r = m->regs;
  u32 n = ZL_HW_TIMEOUT;
  ZL_W(r->DR, ((uint32_t)addr7 << 1) | (uint32_t)(rd & 1u));
  for (;;) {
    uint32_t sr1 = ZL_R(r->SR1);
    int be;
    if ((sr1 & ZL_I2C_SR1_AF) != 0u) {
      i2c_clear_error_flags(m, ZL_I2C_SR1_AF);
      return ZL_I2C_ERR_NACK_ADDR;
    }
    if ((sr1 & ZL_I2C_SR1_ADDR) != 0u) {
      if (rd != 0u && nread == 1u) {
        ZL_W(r->CR1, ZL_R(r->CR1) & ~ZL_I2C_CR1_ACK); /* 1 字节读：先清 ACK，再清 ADDR */
      }
      break;
    }
    if ((be = i2c_bus_error(m)) != ZL_I2C_OK) {
      return be;
    }
    if (--n == 0u) {
      return ZL_I2C_ERR_TIMEOUT_ADDR;
    }
  }
  (void)ZL_R(r->SR1); /* 清 ADDR：读 SR1 … */
  (void)ZL_R(r->SR2); /* … 再读 SR2（RM0008 第 26 章 SR1.ADDR 的清除条件）*/
  return ZL_I2C_OK;
}

static int i2c_send_addr(const zl_i2c_map_t *m, uint8_t addr7, uint8_t rd) {
  return i2c_send_addr_n(m, addr7, rd, (rd != 0u) ? 0u : 1u);
}

/* 写一个字节（最后一个是"等 BTF 再停"——RM0008 第 26 章主发送流程）*/
static int i2c_put(const zl_i2c_map_t *m, uint8_t byte, int last) {
  zl_i2c1_t *r = m->regs;
  int be;
  if (!wait_set(&r->SR1, ZL_I2C_SR1_TXE)) {
    return ZL_I2C_ERR_TIMEOUT_TXE;
  }
  ZL_W(r->DR, byte);
  if (last) {
    u32 n = ZL_HW_TIMEOUT;
    while ((ZL_R(r->SR1) & ZL_I2C_SR1_BTF) == 0u) {
      uint32_t sr1 = ZL_R(r->SR1);
      if ((sr1 & ZL_I2C_SR1_AF) != 0u) {
        i2c_clear_error_flags(m, ZL_I2C_SR1_AF);
        return ZL_I2C_ERR_NACK_DATA;
      }
      if (--n == 0u) {
        return ZL_I2C_ERR_TIMEOUT_BTF;
      }
    }
  }
  if ((ZL_R(r->SR1) & ZL_I2C_SR1_AF) != 0u) {
    i2c_clear_error_flags(m, ZL_I2C_SR1_AF);
    return ZL_I2C_ERR_NACK_DATA;
  }
  if ((be = i2c_bus_error(m)) != ZL_I2C_OK) {
    return be;
  }
  return ZL_I2C_OK;
}

/* 读 n 个字节：只有最后一个回 NACK（RM0008 第 26 章主接收流程）*/
static int i2c_get(const zl_i2c_map_t *m, uint8_t *buf, uint16_t n) {
  zl_i2c1_t *r = m->regs;
  uint16_t i;
  if (n == 0u) {
    return ZL_I2C_OK;
  }
  if (n > 1u) {
    ZL_W(r->CR1, ZL_R(r->CR1) | ZL_I2C_CR1_ACK);
  }
  for (i = 0; i < n; i++) {
    if (n > 1u && (uint16_t)(i + 1u) == n) {
      ZL_W(r->CR1, ZL_R(r->CR1) & ~ZL_I2C_CR1_ACK); /* 最后一个：回 NACK */
    }
    if (!wait_set(&r->SR1, ZL_I2C_SR1_RXNE)) {
      return ZL_I2C_ERR_TIMEOUT_RXNE;
    }
    buf[i] = (uint8_t)(ZL_R(r->DR) & 0xFFu);
  }
  return ZL_I2C_OK;
}

static int i2c_stop(const zl_i2c_map_t *m) {
  zl_i2c1_t *r = m->regs;
  ZL_W(r->CR1, ZL_R(r->CR1) | ZL_I2C_CR1_STOP);
  if (!wait_clear(&r->SR2, ZL_I2C_SR2_BUSY)) {
    return ZL_I2C_ERR_TIMEOUT_STOP;
  }
  ZL_W(r->CR1, ZL_R(r->CR1) | ZL_I2C_CR1_ACK); /* 恢复默认回 ACK */
  return ZL_I2C_OK;
}

/* 出错时尽力发 STOP 把总线还给别人（返回值以**首个**错误为准，不覆盖）*/
static int i2c_abort(const zl_i2c_map_t *m, int rc) {
  if ((ZL_R(m->regs->SR2) & ZL_I2C_SR2_MSL) != 0u) {
    (void)i2c_stop(m);
  }
  return rc;
}

int zl_i2c_write_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *data,
                     uint16_t n) {
  unsigned idx = 0;
  const zl_i2c_map_t *m = i2c_of(scl_port, scl_bit, &idx);
  int rc;
  uint16_t i;
  if (m == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if (zl_i2c_hz[idx] == 0u) {
    return ZL_I2C_ERR_NOT_INIT;
  }
  if ((rc = i2c_start(m, 0)) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  if ((rc = i2c_send_addr(m, addr7, 0u)) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  for (i = 0; i < n; i++) {
    if ((rc = i2c_put(m, data[i], (uint16_t)(i + 1u) == n)) != ZL_I2C_OK) {
      return i2c_abort(m, rc);
    }
  }
  return i2c_stop(m);
}

int zl_i2c_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t *buf, uint16_t n) {
  unsigned idx = 0;
  const zl_i2c_map_t *m = i2c_of(scl_port, scl_bit, &idx);
  int rc;
  if (m == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if (zl_i2c_hz[idx] == 0u) {
    return ZL_I2C_ERR_NOT_INIT;
  }
  if ((rc = i2c_start(m, 0)) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  if ((rc = i2c_send_addr_n(m, addr7, 1u, n)) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  if ((rc = i2c_get(m, buf, n)) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  return i2c_stop(m);
}

int zl_i2c_write_reg_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t reg,
                         const uint8_t *data, uint16_t n) {
  unsigned idx = 0;
  const zl_i2c_map_t *m = i2c_of(scl_port, scl_bit, &idx);
  int rc;
  uint16_t i;
  if (m == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if (zl_i2c_hz[idx] == 0u) {
    return ZL_I2C_ERR_NOT_INIT;
  }
  if ((rc = i2c_start(m, 0)) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  if ((rc = i2c_send_addr(m, addr7, 0u)) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  if ((rc = i2c_put(m, reg, (n == 0u))) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  for (i = 0; i < n; i++) {
    if ((rc = i2c_put(m, data[i], (uint16_t)(i + 1u) == n)) != ZL_I2C_OK) {
      return i2c_abort(m, rc);
    }
  }
  return i2c_stop(m);
}

int zl_i2c_write_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *w,
                          uint16_t wn, uint8_t *r, uint16_t rn) {
  unsigned idx = 0;
  const zl_i2c_map_t *m = i2c_of(scl_port, scl_bit, &idx);
  int rc;
  uint16_t i;
  if (m == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if (zl_i2c_hz[idx] == 0u) {
    return ZL_I2C_ERR_NOT_INIT;
  }
  if ((rc = i2c_start(m, 0)) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  if ((rc = i2c_send_addr(m, addr7, 0u)) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  for (i = 0; i < wn; i++) {
    if ((rc = i2c_put(m, w[i], (uint16_t)(i + 1u) == wn)) != ZL_I2C_OK) {
      return i2c_abort(m, rc);
    }
  }
  if (rn != 0u) {
    /* 重复起始：不发 STOP，直接再置 START（RM0008 第 26 章「主接收者」的重复起始）。
     * 注意这里**不能**等 BUSY 落：总线还在我方手里。 */
    if ((rc = i2c_start(m, 1)) != ZL_I2C_OK) {
      return i2c_abort(m, rc);
    }
    if ((rc = i2c_send_addr_n(m, addr7, 1u, rn)) != ZL_I2C_OK) {
      return i2c_abort(m, rc);
    }
    if ((rc = i2c_get(m, r, rn)) != ZL_I2C_OK) {
      return i2c_abort(m, rc);
    }
  }
  return i2c_stop(m);
}

int zl_i2c_read_reg_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t reg,
                        uint8_t *buf, uint16_t n) {
  return zl_i2c_write_read_pin(scl_port, scl_bit, addr7, &reg, 1u, buf, n);
}

int zl_i2c_probe_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7) {
  unsigned idx = 0;
  const zl_i2c_map_t *m = i2c_of(scl_port, scl_bit, &idx);
  int rc;
  if (m == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if (zl_i2c_hz[idx] == 0u) {
    return ZL_I2C_ERR_NOT_INIT;
  }
  if ((rc = i2c_start(m, 0)) != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  rc = i2c_send_addr(m, addr7, 0u);
  if (rc == ZL_I2C_ERR_NACK_ADDR) {
    (void)i2c_abort(m, rc);
    return 0; /* 无应答：这是 probe 的**正常**答案（0），不是错误 */
  }
  if (rc != ZL_I2C_OK) {
    return i2c_abort(m, rc);
  }
  return i2c_stop(m) == ZL_I2C_OK ? 1 : ZL_I2C_ERR_TIMEOUT_STOP;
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

/* ══ SPI（主机、8 位、全双工）════════════════════════════════════════════════
 *
 * 出处：**RM0008 第 28 章「Serial peripheral interface (SPI)」** —— CR1 的
 * MSTR/BR/CPOL/CPHA/LSBFIRST/SPE/SSM/SSI/DFF、SR 的 TXE/RXNE/BSY/MODF/OVR。
 * 位号见 svd:11905（CR1）、12003（CR2）、12052（SR）、12118（DR）。
 *
 * 引脚（STM32F103 数据手册的引脚定义表，无重映射）：
 *   SPI1：SCK=PA5、MISO=PA6、MOSI=PA7（APB2）
 *   SPI2：SCK=PB13、MISO=PB14、MOSI=PB15（APB1）
 * SCK/MOSI 配复用推挽、MISO 配浮空输入 —— 主机模式下 MISO 是输入，配成推挽会打架。
 */
#define ZL_SPI_CR1_CPHA (1u << 0)
#define ZL_SPI_CR1_CPOL (1u << 1)
#define ZL_SPI_CR1_MSTR (1u << 2)
#define ZL_SPI_CR1_SPE (1u << 6)
#define ZL_SPI_CR1_LSBFIRST (1u << 7)
#define ZL_SPI_CR1_SSI (1u << 8)
#define ZL_SPI_CR1_SSM (1u << 9)

#define ZL_SPI_SR_RXNE (1u << 0)
#define ZL_SPI_SR_TXE (1u << 1)
#define ZL_SPI_SR_MODF (1u << 5)
#define ZL_SPI_SR_OVR (1u << 6)
#define ZL_SPI_SR_BSY (1u << 7)

typedef struct {
  uint8_t port;
  uint8_t bit;
  uint8_t miso_port;
  uint8_t miso_bit;
  uint8_t mosi_port;
  uint8_t mosi_bit;
  zl_spi1_t *regs;
  uint32_t apb2en; /* SPI1 在 APB2；SPI2 在 APB1（下面按 `apb2` 标志选寄存器）*/
  uint32_t apb1en;
  uint32_t pclk_hz;
} zl_spi_map_t;

static const zl_spi_map_t zl_spi_map[] = {
    {ZL_PORT_A, 5, ZL_PORT_A, 6, ZL_PORT_A, 7, ZL_SPI1, ZL_RCC_APB2EN_SPI1, 0u, ZL_PCLK2_HZ},
    {ZL_PORT_B, 13, ZL_PORT_B, 14, ZL_PORT_B, 15, ZL_SPI2, 0u, ZL_RCC_APB1EN_SPI2, ZL_PCLK1_HZ},
};

static uint8_t zl_spi_inited[sizeof(zl_spi_map) / sizeof(zl_spi_map[0])];

static const zl_spi_map_t *spi_of(uint8_t port, uint8_t bit, unsigned *idx) {
  for (unsigned i = 0; i < sizeof(zl_spi_map) / sizeof(zl_spi_map[0]); i++) {
    if (zl_spi_map[i].port == port && zl_spi_map[i].bit == bit) {
      if (idx != 0) {
        *idx = i;
      }
      return &zl_spi_map[i];
    }
  }
  return 0;
}

void zl_spi_init_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t mode, uint8_t lsb_first) {
  unsigned idx = 0;
  const zl_spi_map_t *m = spi_of(port, bit, &idx);
  uint32_t br;
  uint32_t cr1;
  if (m == 0) {
    zl_panic("该引脚不是 SPI 的 SCK（SPI1: SCK=PA5/MISO=PA6/MOSI=PA7、SPI2: SCK=PB13/"
             "MISO=PB14/MOSI=PB15）");
  }
  if (mode > 3u) {
    zl_panic("SPI 模式必须是 0..3（CPOL=bit1、CPHA=bit0）");
  }
  br = zl_f1_spi_br(m->pclk_hz, hz); /* SCLK = fPCLK / 2^(BR+1)（换算在 drivers.h）*/
  if (br > 7u) {
    zl_panic("SPI 频率太低：最小可表示 fPCLK/256（提高 hz 或换到更快的总线）");
  }
  gpio_clock(m->port);
  gpio_clock(m->miso_port);
  gpio_clock(m->mosi_port);
  if (m->apb2en != 0u) {
    ZL_W(ZL_RCC->APB2ENR, ZL_R(ZL_RCC->APB2ENR) | m->apb2en);
  }
  if (m->apb1en != 0u) {
    ZL_W(ZL_RCC->APB1ENR, ZL_R(ZL_RCC->APB1ENR) | m->apb1en);
  }
  gpio_cfg(m->port, m->bit, ZL_GPIO_CFG_AF_PP);             /* SCK */
  gpio_cfg(m->mosi_port, m->mosi_bit, ZL_GPIO_CFG_AF_PP);   /* MOSI */
  gpio_cfg(m->miso_port, m->miso_bit, ZL_GPIO_CFG_IN_FLOAT); /* MISO */

  cr1 = ZL_SPI_CR1_MSTR | ZL_SPI_CR1_SSM | ZL_SPI_CR1_SSI | (br << 3) | ZL_SPI_CR1_SPE;
  if ((mode & 2u) != 0u) {
    cr1 |= ZL_SPI_CR1_CPOL;
  }
  if ((mode & 1u) != 0u) {
    cr1 |= ZL_SPI_CR1_CPHA;
  }
  if (lsb_first != 0u) {
    cr1 |= ZL_SPI_CR1_LSBFIRST;
  }
  /* SPE=0 时才能改 BR/CPOL/CPHA/LSBFIRST（RM0008 第 28 章 CR1.SPE）*/
  ZL_W(m->regs->CR1, 0u);
  ZL_W(m->regs->CR2, 0u);
  ZL_W(m->regs->CR1, cr1);
  zl_spi_inited[idx] = 1u;
}

int zl_spi_transfer_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint8_t *rx, uint16_t n) {
  unsigned idx = 0;
  const zl_spi_map_t *m = spi_of(port, bit, &idx);
  zl_spi1_t *r;
  uint16_t i;
  if (m == 0) {
    return ZL_SPI_ERR_NO_BUS;
  }
  if (zl_spi_inited[idx] == 0u) {
    return ZL_SPI_ERR_NOT_INIT;
  }
  r = m->regs;
  if (!wait_set(&r->SR, ZL_SPI_SR_TXE)) {
    return ZL_SPI_ERR_TIMEOUT_TXE;
  }
  for (i = 0; i < n; i++) {
    /* `tx == NULL` ⇒ 发 0xFF（「只读时钟」：很多器件只要时钟就吐数据）*/
    ZL_W(r->DR, (tx != 0) ? (uint32_t)tx[i] : 0xFFu);
    if (!wait_set(&r->SR, ZL_SPI_SR_RXNE)) {
      return ZL_SPI_ERR_TIMEOUT_RXNE;
    }
    if (rx != 0) {
      rx[i] = (uint8_t)(ZL_R(r->DR) & 0xFFu);
    } else {
      (void)ZL_R(r->DR);
    }
    if ((ZL_R(r->SR) & ZL_SPI_SR_OVR) != 0u) {
      return ZL_SPI_ERR_OVR;
    }
    if (!wait_set(&r->SR, ZL_SPI_SR_TXE)) {
      return ZL_SPI_ERR_TIMEOUT_TXE;
    }
  }
  if (!wait_clear(&r->SR, ZL_SPI_SR_BSY)) {
    return ZL_SPI_ERR_TIMEOUT_BSY;
  }
  if ((ZL_R(r->SR) & ZL_SPI_SR_MODF) != 0u) {
    return ZL_SPI_ERR_MODF;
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
    return "mode-fault";
  case ZL_SPI_ERR_OVR:
    return "overrun";
  default:
    return "?";
  }
}

/* ══ 微秒延时（DWT 周期计数器）════════════════════════════════════════════════
 *
 * 出处：**ARMv7-M 架构参考手册**的 DWT 章 + CMSIS `core_cm3.h` 的符号名：
 *   DWT_CTRL   0xE0001000  bit0 = CYCCNTENA（计数器使能）
 *   DWT_CYCCNT 0xE0001004  32 位周期计数（每个内核时钟 +1）
 *   DEMCR      0xE000EDFC  bit24 = TRCENA（DWT 的总开关）
 * **STM32F1 的厂商 SVD 里没有 DWT**（`vendor/STM32F103.svd` 的 `DWT` 出现次数 = 0），
 * 所以这三个地址不在 generated `registers.h` 里 —— 出处只能是 Arm 规范/CMSIS。
 *
 * 为什么不用 SysTick：它已经被 1ms 节拍占着（`zl_chip_tick_init`），拿来做延时会把
 * 节拍搅乱。为什么不用空闲 TIM：TIM2/TIM3 是 PWM，TIM4 留给用户；DWT 是**核内**的、
 * 不占任何外设，也不需要在 SVD 里存在。
 *
 * 宿主档（假外设）把这三个宏换成自己的模型（见 `crates/zl/tests/fixtures/`）：
 * CYCCNT 换成一个**每读一次 +N 的假读数**，于是"延时循环"在开发机上也能真跑。 */
#ifndef ZL_DWT_CTRL
#define ZL_DWT_CTRL (*(volatile uint32_t *)(uintptr_t)0xE0001000u)
#endif
#ifndef ZL_DWT_CYCCNT
#define ZL_DWT_CYCCNT (*(volatile uint32_t *)(uintptr_t)0xE0001004u)
#endif
#ifndef ZL_DEMCR
#define ZL_DEMCR (*(volatile uint32_t *)(uintptr_t)0xE000EDFCu)
#endif

#define ZL_DWT_CTRL_CYCCNTENA 1u
#define ZL_DEMCR_TRCENA (1u << 24)

static uint8_t zl_delay_ready;

void zl_delay_init(void) {
  uint32_t a;
  uint32_t b;
  uint32_t i;
  ZL_DEMCR |= ZL_DEMCR_TRCENA;
  ZL_DWT_CTRL |= ZL_DWT_CTRL_CYCCNTENA;
  /* **验证它真的在计数**：读两次必须不同。没开 TRCENA / 调试电源域没上电时
   * CYCCNT 恒为 0，这时给它一个"延时"就是给 WS2812/DHT 一个错位的时间轴。 */
  a = ZL_DWT_CYCCNT;
  b = a;
  for (i = 0; i < 64u && b == a; i++) {
    b = ZL_DWT_CYCCNT;
  }
  if (a == b) {
    zl_panic("DWT 周期计数器没有在计数（DEMCR.TRCENA / DWT_CTRL.CYCCNTENA 没生效）");
  }
  zl_delay_ready = 1u;
}

void zl_delay_us(uint32_t us) {
  if (zl_delay_ready == 0u) {
    zl_delay_init();
  }
  /* 分块：每块 ≤1ms（1000µs × 72 周期 = 72000，u32 不会溢出）；块内按无符号回绕比较，
   * CYCCNT 在 72MHz 下 59.6 秒回绕一次也不会算错。 */
  while (us > 0u) {
    uint32_t chunk = (us > 1000u) ? 1000u : us;
    uint32_t start;
    uint32_t want;
    us -= chunk;
    want = zl_f1_us_cycles(chunk, ZL_CLOCK_SYSCLK_HZ);
    start = ZL_DWT_CYCCNT;
    while ((uint32_t)(ZL_DWT_CYCCNT - start) < want) {
    }
  }
}

/* 微秒时基（语言层 `us_now()` / `us_since()` / `Timer.Capture`，spec/stdlib.md §1.1）：
 * **与上面的 `zl_delay_us` 同一个 DWT 计数器**（`DWT_CYCCNT`，出处见文件顶部那段
 * ARMv7-M DWT 章的注释），只是方向反过来 —— 那边是"等 N 个周期"，这边是"读走了多少
 * 个周期再换算成 µs"。
 *
 * 三条刻意的边界：
 *  1. **懒初始化**：第一次调用走 `zl_delay_init`（开 TRCENA/CYCCNTENA 并**验证计数器
 *     真的在走**）。没在走就由 `zl_delay_init` 点名停机 —— 返回一个冻住的时刻会让
 *     上层算出"脉宽 = 0"，那是比停机更坏的静默错。
 *  2. **32 位无符号回绕**：CYCCNT 在 72MHz 下 59.6 秒回绕一次，除以 72 之后 µs 计数
 *     在 4294.97 秒（≈71.6 分钟）回绕。芯片层**不做**额外的"防回绕"状态 —— 语言层
 *     的 `us_since` 就是 `(u32)(now - t)`，回绕是它承诺支持的正常输入。
 *  3. **截断到 µs**：`cycles / 72`，量化误差 ≤1µs（两次相减的脉宽误差也 ≤1µs）。 */
uint32_t zl_chip_us_now(void) {
  if (zl_delay_ready == 0u) {
    zl_delay_init();
  }
  return zl_f1_cycles_to_us(ZL_DWT_CYCCNT, ZL_CLOCK_SYSCLK_HZ);
}

/* ── 运行时挂钩：STM32F103 芯片包**接管**节拍、临界区与复位（spec/packages.md §4.3）──
 *
 * drivers.h 里的 `ZL_CHIP_OWNS_TICK / _IRQ / _RESET` 让 `zl_rt_bare.c` 不再提供这几项
 * Arm 默认实现；实现搬到这里（对外行为与搬之前逐位一致）。 */

/* SysTick（Cortex-M3 内核外设，PM0214 §4.5） */
#define ZL_SYSTICK_CTRL (*(volatile uint32_t *)(uintptr_t)0xE000E010u)
#define ZL_SYSTICK_LOAD (*(volatile uint32_t *)(uintptr_t)0xE000E014u)
#define ZL_SYSTICK_VAL (*(volatile uint32_t *)(uintptr_t)0xE000E018u)

/* 临界区：PRIMASK（PM0214 §4.4）。
 * 宿主档假外设（`ZL_CHIP_HOST_TEST`）编不了 `cpsid/cpsie` —— 那一档不测中断，
 * 两个函数直接省掉（缺了谁调用谁会在链接期报缺符号，不会静默变成一个空函数）。 */
#ifndef ZL_CHIP_HOST_TEST
void zl_chip_irq_disable(void) { __asm__ volatile("cpsid i" ::: "memory"); }
void zl_chip_irq_enable(void) { __asm__ volatile("cpsie i" ::: "memory"); }
#endif

/* 中断控制器（NVIC）侧使能一路外设中断：`zl_rt_register_irq` 登记时调用。
 *
 * 来源：PM0214 §4.4.5（`NVIC_ISER0..15` 在 `0xE000E100` 起、每 32 条一个寄存器，
 * 写 1 使能、写 0 无效果）。**以前完全没有这一步** —— 向量表里有槽位、
 * `zl_irq_dispatch` 也登记了处理函数，但 NVIC 没使能 ⇒ 中断永远不来，
 * 而且编译/链接/门禁全绿（"看着对、实际不响"）。 */
void zl_chip_irq_route_enable(int idx) {
  if (idx >= 0 && idx < 496) {
    *(volatile uint32_t *)(uintptr_t)(0xE000E100u + 4u * ((uint32_t)idx >> 5)) = 1u << ((uint32_t)idx & 31u);
  }
}

/* 周期节拍：SysTick 走内核时钟，LOAD = SYSCLK/hz - 1，CTRL = 内核时钟|中断|使能 */
void zl_chip_tick_init(uint32_t hz) {
  if (hz == 0u) {
    zl_panic("节拍频率不能为 0");
  }
  ZL_SYSTICK_LOAD = (ZL_CLOCK_SYSCLK_HZ / hz) - 1u;
  ZL_SYSTICK_VAL = 0u;
  ZL_SYSTICK_CTRL = 0x7u;
}

uint32_t zl_chip_tick_ms(void) { return zl_tick_ms; }

/* ISR 只做时基：一拍的定义在运行时（`zl_tick_isr`），不在芯片包 —— 两处各写一份
 * `zl_tick_ms++` 才是真的两处实现。 */
void SysTick_Handler(void) { zl_tick_isr(); }

/* 软复位：AIRCR 写 VECTKEY(0x05FA) | SYSRESETREQ(bit2)（PM0214 §4.3.5） */
void zl_chip_reset(void) { *(volatile uint32_t *)(uintptr_t)0xE000ED0Cu = 0x05FA0004u; }
