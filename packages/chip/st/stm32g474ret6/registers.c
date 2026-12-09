/* st/stm32g474ret6 GPIO 驱动实现（**手写**）
 *
 * 编码来源：厂商参考手册里 GPIO 的 MODER / OTYPER / OSPEEDR / PUPDR / BSRR / IDR 各表
 *（寄存器名与位号由 registers.h 给出；这里只写"哪个字段填什么值"）。
 * 复位后 MODER 全 0 = 模拟模式，所以输出脚**必须**显式配成 01（通用输出）。
 */
#include "drivers.h"

/* ══ 多 ADC 同时采样守卫（task-114）══
 * 驱动只有单实例单通道；多 ADC 同时/双 ADC 同步**未实现（未做 ✗）**。若板级/应用定义
 * `-DZL_ADC_SIMULTANEOUS=1`，这里**编译期点名 E8002**（不假装支持、不静默用单 ADC 上限）。
 * datasheet 多 ADC 的 fADC 上限（52/42/56MHz）已在 drivers.h 里登记为事实宏。*/
#if defined(ZL_ADC_SIMULTANEOUS)
#  error "E8002: 本包的「多 ADC 同时采样」只实现了 `zl_adc_read_dual()`（ADC1 master + ADC2 slave、各 1 通道、单次、软件触发的 regular simultaneous，RM0440 p.658/p.661/p.706/p.710）；板级 `ZL_ADC_SIMULTANEOUS` 这种「多个独立 ADC 各自连续采样」仍未实现（未做 ✗），也不假装支持。请用 zl_adc_read_dual()，或去掉该宏改用单 ADC。"
#endif

/* ══ µs 延时（task-106）：DWT 周期计数器 ════════════════════════════════════════════════════
 * 出处见 drivers.h 的 `zl_delay_us` 段（RM 页号 + PM0214 p.246 的 SysTick 寄存器页；DWT 寄存器
 * 地址 0xE0001000/0xE0001004 与 DEMCR.TRCENA=bit24 沿用 ARMv7-M 通用定义，与 F103 包同源）。
 * 宿主夹具可用下面三个 `#ifndef` 宏把计数器换成假模型（F103 夹具同一做法）。*/
#ifndef ZL_DELAY_DWT_CTRL
#define ZL_DELAY_DWT_CTRL (*(volatile uint32_t *)(uintptr_t)0xE0001000u)
#endif
#ifndef ZL_DELAY_DWT_CYCCNT
#define ZL_DELAY_DWT_CYCCNT (*(volatile uint32_t *)(uintptr_t)0xE0001004u)
#endif
#ifndef ZL_DELAY_DEMCR
#define ZL_DELAY_DEMCR (*(volatile uint32_t *)(uintptr_t)0xE000EDFCu)
#endif
#define ZL_DELAY_DWT_CTRL_CYCCNTENA 1u
#define ZL_DELAY_DEMCR_TRCENA (1u << 24)

static uint8_t zl_delay_ready;

static void zl_delay_init(void) {
  uint32_t a;
  uint32_t b;
  uint32_t i;
  ZL_DELAY_DEMCR |= ZL_DELAY_DEMCR_TRCENA;
  ZL_DELAY_DWT_CTRL |= ZL_DELAY_DWT_CTRL_CYCCNTENA;
  /* 验证计数器真的在走：没开 TRCENA / 调试电源域没上电时 CYCCNT 恒为 0 ⇒ 点名停机，
   * 不给上层一条冻住的时间轴。 */
  a = ZL_DELAY_DWT_CYCCNT;
  b = a;
  for (i = 0u; i < 64u && b == a; i++) {
    b = ZL_DELAY_DWT_CYCCNT;
  }
  if (a == b) {
    zl_panic("DWT 周期计数器没有在计数（DEMCR.TRCENA / DWT_CTRL.CYCCNTENA 没生效）");
  }
  zl_delay_ready = 1u;
}

void zl_delay_us(uint32_t us) {
  if (us == 0u) {
    return; /* 契约：n = 0 立即返回 */
  }
  if (zl_delay_ready == 0u) {
    zl_delay_init();
  }
  /* 分块 ≤1ms：cycles 的 u32 上界 = 1000 × (480MHz/1MHz) = 480000，不会溢出；
   * 块内按无符号回绕比较，CYCCNT 每 2^32 个内核周期回绕一次也不会算错。 */
  while (us > 0u) {
    uint32_t chunk = (us > 1000u) ? 1000u : us;
    uint32_t cycles = chunk * (ZL_DELAY_CPU_HZ / 1000000u);
    uint32_t start;
    us -= chunk;
    if (cycles == 0u) {
      cycles = 1u; /* 主频 < 1MHz 的极端情形：至少等 1 个周期，不空转成 0 */
    }
    start = ZL_DELAY_DWT_CYCCNT;
    while ((uint32_t)(ZL_DELAY_DWT_CYCCNT - start) < cycles) {
    }
  }
}

/* ══ 微秒时基 `zl_chip_us_now`（task-110）：DWT CYCCNT 累计 ═══════════════════════════════════
 * 与上面的 `zl_delay_us` **同一个计数器**（DWT CYCCNT）与同一份懒初始化：这里把
 * `(u32)(CYCCNT - 上次)` 累加进 64 位总周期（差值按 u32 回绕安全），再除以
 * `ZL_DELAY_CPU_HZ/1e6` ⇒ µs 计数每 2^32 µs（≈4294.97s）回绕一次，跨回绕由语言层
 * `zl_us_since` 的 `(u32)(now - t)` 处理。页号见 drivers.h 的 `zl_delay_us`/`zl_chip_us_now` 段。*/
static uint8_t zl_us_ready;
static uint32_t zl_us_last_cycles;
static uint64_t zl_us_total_cycles;
static uint32_t zl_us_cpu_mhz(void) {
  uint32_t mhz = ZL_DELAY_CPU_HZ / 1000000u;
  return (mhz == 0u) ? 1u : mhz;
}
uint32_t zl_chip_us_now(void) {
  uint32_t c;
  if (zl_us_ready == 0u) {
    if (zl_delay_ready == 0u) {
      zl_delay_init(); /* 同一段 DWT 懒初始化（含"计数器真的在走"的验证）*/
    }
    zl_us_last_cycles = ZL_DELAY_DWT_CYCCNT;
    zl_us_total_cycles = 0u;
    zl_us_ready = 1u;
  }
  c = ZL_DELAY_DWT_CYCCNT;
  zl_us_total_cycles += (uint32_t)(c - zl_us_last_cycles); /* u32 差值天然回绕安全 */
  zl_us_last_cycles = c;
  return (uint32_t)(zl_us_total_cycles / zl_us_cpu_mhz());
}

/* ══ tADCVREG_STUP 等待（task-101/106，2026-11-06）════════════════════════════════════════
 * ADVREGEN=1 后**必须等**稳压器建立时间（tADCVREG_STUP，max 20µs：G070 DS12766 p.68 /
 * G431 DS12589 p.119 / G474 DS12288 p.140；顺序要求 RM0444 p.344 / RM0440 p.603+p.605）
 * 才能置 ADCAL。task-106 起改用芯片包**真实** `zl_delay_us()`（DWT/SysTick 基，见文件顶部），
 * 不再依赖板级 `[clock]` 事实：无板级事实时按复位 HSI 频率换算，仍然"至少等够"。
 * 夹具可 `#define ZL_ADC_VREG_WAIT(a)` 覆盖来记录调用/参数（测试缝）。*/
#ifndef ZL_ADC_VREG_WAIT
#  define ZL_ADC_VREG_WAIT(a) zl_delay_us(ZL_ADC_VREG_STUP_US) /* max 20µs（drivers.h 事实）*/
#endif

/* ══ ADC 同步时钟分频（task-99，2026-11-06）═══════════════════════════════════════════════
 * 同 stm32g431cbt6 的规则：有板级 `-DZL_CLOCK_SYSCLK_HZ` 时按
 * `CKMODE = ceil(adc_hclk/60MHz)` 取 adc_hclk/1、/2、/4 的最小满足档（RM0440 §21.4.3
 * p.596-597 + ADCx_CCR p.707）；无事实 ⇒ 保持 task-68 的 `CKMODE=01`（旧路径不变）；
 * 无解 ⇒ 编译期 `#error E8002`。CKMODE=01 需要 HPRE=0xxx + 50% 占空（p.707 注）。*/
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
#  if (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_HCLK_DIV) <= ZL_ADC_FADC_MAX_HZ
#    define ZL_ADC_CKMODE_SEL 1u
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_HCLK_DIV) <= (ZL_ADC_FADC_MAX_HZ * 2u)
#    define ZL_ADC_CKMODE_SEL 2u
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_HCLK_DIV) <= (ZL_ADC_FADC_MAX_HZ * 4u)
#    define ZL_ADC_CKMODE_SEL 3u
#  else
#    error "E8002: ADC 时钟组合无解：adc_hclk/4 仍超过 fADC 上限（DS12288 p.139：单 ADC Range 1 = 60MHz；Range 2 = 26MHz）—— 降低 SYSCLK/调大 HPRE，或改用异步 ADC 时钟（RCC CCIPR.ADC12SEL/ADC345SEL）"
#  endif
#else
#  define ZL_ADC_CKMODE_SEL 1u /* 无 HCLK 事实：adc_hclk/1（旧路径，task-68 值）*/
#endif

/* 端口 → 寄存器块。类型用 `__typeof__(*ZL_GPIOA)`：厂商 SVD 里 GPIOB/C… 是 `derivedFrom`
 * GPIOA，生成器让它们共用同一个结构体类型 —— 那个类型叫什么名字不该由驱动写死。 */
static __typeof__(*ZL_GPIOA) *port_of(uint8_t port) {
  switch (port) {
  case ZL_PORT_A:
    return ZL_GPIOA;
  case ZL_PORT_B:
    return ZL_GPIOB;
  case ZL_PORT_C:
    return ZL_GPIOC;
  case ZL_PORT_D:
    return ZL_GPIOD;
  case ZL_PORT_E:
    return ZL_GPIOE;
  case ZL_PORT_F:
    return ZL_GPIOF;
  case ZL_PORT_G:
    return ZL_GPIOG;
  default:
    zl_panic("未知 GPIO 端口");
    return ZL_GPIOA; /* 到不了：zl_panic 会停机；这行只为编译通过，不做任何硬件动作 */
  }
}

/* 使能端口时钟：位号来自 SVD 的时钟使能寄存器字段（registers.h 的宏）。
 * 不开时钟就去写 MODER/BSRR 是**无效写**（编得过、上板没反应）。 */
static void gpio_clock_on(uint8_t port) {
  switch (port) {
  case ZL_PORT_A:
    ZL_RCC->AHB2ENR |= ZL_RCC_AHB2EN_GPIOA;
    return;
  case ZL_PORT_B:
    ZL_RCC->AHB2ENR |= ZL_RCC_AHB2EN_GPIOB;
    return;
  case ZL_PORT_C:
    ZL_RCC->AHB2ENR |= ZL_RCC_AHB2EN_GPIOC;
    return;
  case ZL_PORT_D:
    ZL_RCC->AHB2ENR |= ZL_RCC_AHB2EN_GPIOD;
    return;
  case ZL_PORT_E:
    ZL_RCC->AHB2ENR |= ZL_RCC_AHB2EN_GPIOE;
    return;
  case ZL_PORT_F:
    ZL_RCC->AHB2ENR |= ZL_RCC_AHB2EN_GPIOF;
    return;
  case ZL_PORT_G:
    ZL_RCC->AHB2ENR |= ZL_RCC_AHB2EN_GPIOG;
    return;
  default:
    zl_panic("该端口没有 GPIO 时钟位（芯片包 [pin.*] 与驱动不一致）");
    return;
  }
}

/* 推挽输出。OSPEEDR=10（较高速度）：复位值是 00（低速），点灯/驱动 LED 够用，
 * 但通信类引脚需要更高速度时应当显式提高（本驱动只保证"是输出、能写电平"）。 */
void zl_gpio_init_pin(uint8_t port, uint8_t bit) {
  gpio_clock_on(port);
  __typeof__(*ZL_GPIOA) *g = port_of(port);
  const uint32_t m = 3u << (bit * 2u);
  g->MODER = (g->MODER & ~m) | (1u << (bit * 2u)); /* 01 = 通用输出 */
  g->OTYPER &= ~(1u << bit);                        /* 0 = 推挽 */
  g->OSPEEDR = (g->OSPEEDR & ~m) | (2u << (bit * 2u));
  g->PUPDR &= ~m;                                   /* 00 = 无上下拉 */
}

/* 输出电平：**单次写 BSRR**（低 16 位置位、高 16 位复位），不做 read-modify-write。 */
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value) {
  __typeof__(*ZL_GPIOA) *g = port_of(port);
  g->BSRR = value ? (1u << bit) : (1u << (bit + 16u));
}

/* 输入：MODER=00（输入），上下拉由 PUPDR 的 2 位选（01=上拉、10=下拉、00=浮空）。 */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull) {
  gpio_clock_on(port);
  __typeof__(*ZL_GPIOA) *g = port_of(port);
  const uint32_t m = 3u << (bit * 2u);
  g->MODER &= ~m; /* 00 = 输入 */
  const uint32_t pupdr = (pull == ZL_PULL_UP) ? 1u : (pull == ZL_PULL_DOWN) ? 2u : 0u;
  g->PUPDR = (g->PUPDR & ~m) | (pupdr << (bit * 2u));
}

/* 读引脚电平：**输入数据寄存器 IDR**，不是"上次写入值"。 */
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit) {
  __typeof__(*ZL_GPIOA) *g = port_of(port);
  return (uint8_t)((g->IDR >> bit) & 1u);
}

/* ══ ADC 多实例（2026-11-03，task-61）：按引脚自动选实例（ADC1/2/3/4/5）═══════════
 *
 * **接口不变**：`zl_adc_init_pin_ex(port, bit, resolution_bits, continuous)` /
 * `zl_adc_read_pin_ex(...)` 只有引脚参数 —— 实例由**引脚映射表**自动选（同一脚可属多个 ADC 时
 * 取序号小的，保持 task-57 的 ADC1 行为）。映射表出处：本包 `vendor/pinout.xml` 的
 * `ADCx_INy` 信号（逐行注在表里）；实例基址/时钟/公共寄存器出处见 SOURCE 的
 * 「## ADC 驱动（2026-11-03，task-57）」与「## ADC2/ADC3 实例（2026-11-03，task-61）」。
 * 语言层/cgen 不改（`_ex` 形态不变）。
 * **G474 的 ADC2/3/4/5（SVD 均可证）**：ADC2 0x50000100（svd:51259）、ADC3 0x50000400
 *（svd:51263）、ADC4 0x50000500（svd:51274）、ADC5 0x50000600（svd:51283），全部
 * `derivedFrom="ADC1"`（寄存器布局相同）；时钟 ADC1/2 = `AHB2ENR.ADC12EN`（bit13，svd:5975）、
 * ADC3/4/5 = `AHB2ENR.ADC345EN`（bit14，svd:5984）；公共寄存器 `ADC12_Common`（0x50000300，
 * svd:51292）与 `ADC345_Common`（0x50000700，svd:51776）的 `CKMODE`（svd:51658）。
 * **只接 ADC2 的脚**：PA4/PA5/PA6/PA7/PB2/PB15/PC4/PC5/PF1；**只接 ADC3 的脚**：PB13；
 * **只接 ADC4 的脚**：PB12/PB14（同时属 ADC1 ⇒ 按优先级走 ADC1）；**只接 ADC5 的脚**：PA8/PA9
 *（task-57 后 caps 有 Adc 但会点名"没有 ADC1 通道"，现在自动走 ADC5）。
 * **手册依据（RM0440 ADC 章节，见 SOURCE）**：已做 校准（ADCAL/EOCAL）、采样时间（SMPR 最大档）。
 * **未做**：ADCCLK 异步时钟源（上限在 datasheet，未取到 ⇒ 保持同步 CKMODE）；多 ADC 同步模式。
 * **真板未验证 ✗**。
 */
typedef struct {
  uint8_t port;
  uint8_t bit;
  uint8_t inst; /* 1..N */
  uint8_t ch;
} zl_adc_map_t;

/* 按实例升序排列 ⇒ 一个脚同时属多个 ADC 时，首个匹配就是序号最小/优先的实例。 */
static const zl_adc_map_t zl_adc_map[] = {
    {ZL_PORT_A, 0u, 1u, 1u}, /* PA0 = ADC1_IN1（vendor/pinout.xml） */
    {ZL_PORT_A, 1u, 1u, 2u}, /* PA1 = ADC1_IN2（vendor/pinout.xml） */
    {ZL_PORT_A, 2u, 1u, 3u}, /* PA2 = ADC1_IN3（vendor/pinout.xml） */
    {ZL_PORT_A, 3u, 1u, 4u}, /* PA3 = ADC1_IN4（vendor/pinout.xml） */
    {ZL_PORT_B, 0u, 1u, 15u}, /* PB0 = ADC1_IN15（vendor/pinout.xml） */
    {ZL_PORT_B, 1u, 1u, 12u}, /* PB1 = ADC1_IN12（vendor/pinout.xml） */
    {ZL_PORT_B, 11u, 1u, 14u}, /* PB11 = ADC1_IN14（vendor/pinout.xml） */
    {ZL_PORT_B, 12u, 1u, 11u}, /* PB12 = ADC1_IN11（vendor/pinout.xml） */
    {ZL_PORT_B, 14u, 1u, 5u}, /* PB14 = ADC1_IN5（vendor/pinout.xml） */
    {ZL_PORT_C, 0u, 1u, 6u}, /* PC0 = ADC1_IN6（vendor/pinout.xml） */
    {ZL_PORT_C, 1u, 1u, 7u}, /* PC1 = ADC1_IN7（vendor/pinout.xml） */
    {ZL_PORT_C, 2u, 1u, 8u}, /* PC2 = ADC1_IN8（vendor/pinout.xml） */
    {ZL_PORT_C, 3u, 1u, 9u}, /* PC3 = ADC1_IN9（vendor/pinout.xml） */
    {ZL_PORT_F, 0u, 1u, 10u}, /* PF0 = ADC1_IN10（vendor/pinout.xml） */
    {ZL_PORT_A, 0u, 2u, 1u}, /* PA0 = ADC2_IN1（vendor/pinout.xml） */
    {ZL_PORT_A, 1u, 2u, 2u}, /* PA1 = ADC2_IN2（vendor/pinout.xml） */
    {ZL_PORT_A, 4u, 2u, 17u}, /* PA4 = ADC2_IN17（vendor/pinout.xml） */
    {ZL_PORT_A, 5u, 2u, 13u}, /* PA5 = ADC2_IN13（vendor/pinout.xml） */
    {ZL_PORT_A, 6u, 2u, 3u}, /* PA6 = ADC2_IN3（vendor/pinout.xml） */
    {ZL_PORT_A, 7u, 2u, 4u}, /* PA7 = ADC2_IN4（vendor/pinout.xml） */
    {ZL_PORT_B, 2u, 2u, 12u}, /* PB2 = ADC2_IN12（vendor/pinout.xml） */
    {ZL_PORT_B, 11u, 2u, 14u}, /* PB11 = ADC2_IN14（vendor/pinout.xml） */
    {ZL_PORT_B, 15u, 2u, 15u}, /* PB15 = ADC2_IN15（vendor/pinout.xml） */
    {ZL_PORT_C, 0u, 2u, 6u}, /* PC0 = ADC2_IN6（vendor/pinout.xml） */
    {ZL_PORT_C, 1u, 2u, 7u}, /* PC1 = ADC2_IN7（vendor/pinout.xml） */
    {ZL_PORT_C, 2u, 2u, 8u}, /* PC2 = ADC2_IN8（vendor/pinout.xml） */
    {ZL_PORT_C, 3u, 2u, 9u}, /* PC3 = ADC2_IN9（vendor/pinout.xml） */
    {ZL_PORT_C, 4u, 2u, 5u}, /* PC4 = ADC2_IN5（vendor/pinout.xml） */
    {ZL_PORT_C, 5u, 2u, 11u}, /* PC5 = ADC2_IN11（vendor/pinout.xml） */
    {ZL_PORT_F, 1u, 2u, 10u}, /* PF1 = ADC2_IN10（vendor/pinout.xml） */
    {ZL_PORT_B, 0u, 3u, 12u}, /* PB0 = ADC3_IN12（vendor/pinout.xml） */
    {ZL_PORT_B, 1u, 3u, 1u}, /* PB1 = ADC3_IN1（vendor/pinout.xml） */
    {ZL_PORT_B, 13u, 3u, 5u}, /* PB13 = ADC3_IN5（vendor/pinout.xml） */
    {ZL_PORT_B, 12u, 4u, 3u}, /* PB12 = ADC4_IN3（vendor/pinout.xml） */
    {ZL_PORT_B, 14u, 4u, 4u}, /* PB14 = ADC4_IN4（vendor/pinout.xml） */
    {ZL_PORT_B, 15u, 4u, 5u}, /* PB15 = ADC4_IN5（vendor/pinout.xml） */
    {ZL_PORT_A, 8u, 5u, 1u}, /* PA8 = ADC5_IN1（vendor/pinout.xml） */
    {ZL_PORT_A, 9u, 5u, 2u}, /* PA9 = ADC5_IN2（vendor/pinout.xml） */
};
#define ZL_ADC_MAP_N (sizeof(zl_adc_map) / sizeof(zl_adc_map[0]))

/* 某实例下该脚的通道号；该脚不接这个实例 ⇒ -1。 */
static int zl_adc_ch_of(uint8_t inst, uint8_t port, uint8_t bit) {
  for (unsigned i = 0u; i < ZL_ADC_MAP_N; i++) {
    if (zl_adc_map[i].inst == inst && zl_adc_map[i].port == port && zl_adc_map[i].bit == bit) {
      return (int)zl_adc_map[i].ch;
    }
  }
  return -1;
}

/* 引脚 → 实例 + 通道（表序 = 实例升序 ⇒ 优先级明确）。 */
static int zl_adc_auto(uint8_t port, uint8_t bit, uint8_t *inst, uint8_t *ch) {
  for (unsigned i = 0u; i < ZL_ADC_MAP_N; i++) {
    if (zl_adc_map[i].port == port && zl_adc_map[i].bit == bit) {
      *inst = zl_adc_map[i].inst;
      *ch = zl_adc_map[i].ch;
      return 0;
    }
  }
  return -1;
}

/* 实例的寄存器块（SVD baseAddress / `registers.h` 的 ZL_ADCx）。 */
static zl_adc1_t *zl_adc_of(uint8_t inst) {
  switch (inst) {
  case 1u: return ZL_ADC1; /* svd:49121 base 0x50000000 */
  case 2u: return ZL_ADC2; /* svd:51259-51262 base 0x50000100（derivedFrom ADC1）*/
  case 3u: return ZL_ADC3; /* svd:51263-51267 base 0x50000400（derivedFrom ADC1）*/
  case 4u: return ZL_ADC4; /* svd:51274-51277 base 0x50000500 */
  case 5u: return ZL_ADC5; /* svd:51283-51286 base 0x50000600 */
  default: zl_panic("未知 ADC 实例"); return ZL_ADC1;
  }
}

/* 实例时钟使能位（SVD 的 RCC 字段，逐条见 SOURCE）。 */
static void zl_adc_clock_on(uint8_t inst) {
  if (inst <= 2u) {
    ZL_RCC->AHB2ENR |= ZL_RCC_AHB2EN_ADC12; /* ADC1/2：bit13（svd:5975）*/
  } else {
    ZL_RCC->AHB2ENR |= ZL_RCC_AHB2EN_ADC345; /* ADC3/4/5：bit14（svd:5984）*/
  }
}

/* 公共寄存器里的同步时钟模式（SVD CKMODE；异步时钟源未配置）。 */
static volatile uint32_t *zl_adc_ccr(uint8_t inst) {
  return (inst <= 2u) ? &ZL_ADC12_Common->CCR : &ZL_ADC345_Common->CCR;
}

static void zl_adc_common_clk(uint8_t inst) {
  /* ADC1/2 走 ADC12_Common.CCR（svd:51658）；ADC3/4/5 走 ADC345_Common.CCR
   *（svd:51776 的 derivedFrom ADC12_Common ⇒ 同一 CKMODE 定义）。*/
  volatile uint32_t *ccr = zl_adc_ccr(inst);
  *ccr = (*ccr & ~(3u << 16)) | (ZL_ADC_CKMODE_SEL << 16); /* CKMODE：有 HCLK 事实按 fADC 选，无事实 01=/1 */
}


/* 采样时间：SMP[2:0]=111 = 640.5 ADCCLK 周期（RM0440 §21.4.12 p.610：
 * 000=2.5/001=6.5/010=12.5/011=24.5/100=47.5/101=92.5/110=247.5/111=640.5）。
 * 取最大档降低对信号源内阻的要求（精度优先；Tconv = 采样 + 12.5 周期，转换会变慢）。*/
static void zl_g4_adc_smpr(zl_adc1_t *a, uint8_t ch) {
  uint32_t shift;
  if (ch < 10u) {
    shift = (uint32_t)ch * 3u;
    a->SMPR1 = (a->SMPR1 & ~(7u << shift)) | (7u << shift);
  } else {
    shift = ((uint32_t)ch - 10u) * 3u;
    a->SMPR2 = (a->SMPR2 & ~(7u << shift)) | (7u << shift);
  }
}

/* 分辨率枚举 → 字段值（SVD 枚举档位，见 SOURCE）。 */
static uint8_t zl_adc_res_bits(uint8_t bits) {
  switch (bits) {
  case 12u: return 0u;
  case 10u: return 1u;
  case 8u: return 2u;
  case 6u: return 3u;
  default: return 0xFFu;
  }
}

static void zl_adc_check(uint8_t port, uint8_t bit, uint8_t *want_bits, uint8_t *inst, uint8_t *ch) {
  uint8_t b = (*want_bits == 0u) ? 12u : *want_bits;
  uint8_t i = 0u;
  uint8_t c = 0u;
  if (zl_adc_auto(port, bit, &i, &c) < 0) {
    zl_panic("该引脚没有已实现的 ADC 通道（ADC1/2/3/4/5 的引脚表见包内 SOURCE；多实例脚优先小序号）");
  }
  if ((uint16_t)b > 12u) {
    zl_panic("ADC 分辨率超过硬件位数（本芯片 ADC 最大 12 位；cgen 应先按 [adc] 事实拦住）");
  }
  if (zl_adc_res_bits(b) == 0xFFu) {
    zl_panic("ADC 分辨率只支持 12/10/8/6 位（SVD 的 RES 枚举档位；本驱动不做缩放/四舍五入）");
  }
  *want_bits = b;
  *inst = i;
  *ch = c;
}

/* 单实例 init（宿主夹具直接调它覆盖 ADC2/3/4/5；公开接口先 auto 再走这里）。 */
static void zl_adc_init_inst(uint8_t port, uint8_t bit, uint8_t want_inst, uint8_t res, uint8_t continuous) {
  int ch = zl_adc_ch_of(want_inst, port, bit);
  zl_adc1_t *a;
  if (ch < 0) {
    zl_panic("该引脚不接该 ADC 实例（引脚→实例表见包内 SOURCE）");
  }
  if ((uint16_t)res > 12u || zl_adc_res_bits(res) == 0xFFu) {
    zl_panic("ADC 分辨率不合法（本芯片 12 位、只支持 12/10/8/6 档）");
  }
  (void)ch;
  gpio_clock_on(port);
  {
    __typeof__(*ZL_GPIOA) *g = port_of(port);
    uint32_t sh = (uint32_t)bit * 2u;
    g->MODER = (g->MODER & ~(3u << sh)) | (3u << sh); /* 11 = 模拟 */
  }
  zl_adc_clock_on(want_inst);

/* ══ SYSCFG_CFGR1.BOOSTEN：VDDA < 2.4V 的 I/O 模拟开关升压（task-114，2026-11-06）════════
 * 依据：G070 DS12766 Rev 2 **p.69** Table 52 注 2 / G431 DS12589 Rev 6 **p.120** Table 60 注 2 /
 * G474 DS12288 Rev 5 **p.141** Table 66 注 2 原文："I/O analog switch voltage booster must be
 * enabled (BOOSTEN = 1 in the SYSCFG_CFGR1) when VDDA < 2.4 V and disabled when VDDA >= 2.4 V"；
 * 寄存器位：SYSCFG_CFGR1 **bit 8 = BOOSTEN**（G0：RM0444 p.248 "Bit 8 BOOSTEN"；G4：RM0440 p.366
 * "bit 8 (BOOSTEN)" + Table 60 p.367；SYSCFG 时钟使能位见 registers.h 的 RCC.APB2ENR.SYSCFG）。
 * **只有板级显式给 `-DZL_VDDA_MV` 时才动寄存器**：<2400 ⇒ 置 1；>=2400 ⇒ 清 0（保持 DS 要求）。
 * 无 VDDA 事实 ⇒ **一行代码都不生成**（默认路径产物逐字节不变），风险在 SOURCE 点名。
 * 若同时给了 `ZL_VDD_MV>=2400` 而 VDDA<2400：按 RM0440 Table 60 p.367 应设 ANASWVDD(bit9) 而不是
 * BOOSTEN —— 驱动未实现 ANASWVDD（未做 ✗）⇒ 编译期 `#error E8002` 点名。*/
#if defined(ZL_VDDA_MV)
#  if defined(ZL_VDD_MV) && (ZL_VDD_MV >= 2400) && (ZL_VDDA_MV < 2400)
#    error "E8002: VDD>=2.4V 且 VDDA<2.4V：按 RM0440 Table 60 p.367 应设 SYSCFG_CFGR1.ANASWVDD(bit9)，驱动未实现 ANASWVDD（未做 ✗）"
#  endif
  ZL_RCC->APB2ENR |= ZL_RCC_APB2EN_SYSCFG;
#  if (ZL_VDDA_MV) < 2400
  ZL_SYSCFG->CFGR1 |= (1u << 8); /* bit8 BOOSTEN=1：VDDA<2.4V（DS 注 2）*/
#  else
  ZL_SYSCFG->CFGR1 &= ~(1u << 8); /* bit8 BOOSTEN=0：VDDA>=2.4V（DS 注 2）*/
#  endif
#endif

  zl_adc_common_clk(want_inst);
  a = zl_adc_of(want_inst);
  /* ① 校准（ADEN=0）：RM0440 §21.4.6 p.603（DEEPPWD→ADVREGEN）、§21.4.8 p.605（ADCAL）、
   *    §21.4.9 p.607（ADEN/ADRDY）。ADCALDIF=0 单端；EOCAL=ISR bit11 为校准结束标志。*/
  a->CR &= ~((1u << 0) | (1u << 2)); /* ADEN=0、ADSTART=0：校准/配置要求（RM0440 p.605/p.608）*/
  a->CR &= ~(1u << 29); /* DEEPPWD=0：退出深度掉电 */
  a->CR |= (1u << 28);  /* ADVREGEN=1（稳压器）*/
  ZL_ADC_VREG_WAIT(a);  /* task-106：zl_delay_us(20) 等 tADCVREG_STUP（DS12288 p.140）后再 ADCAL */
  a->CR &= ~(1u << 30); /* ADCALDIF=0：单端校准 */
  a->CR |= (1u << 31);  /* ADCAL=1：开始校准（硬件完成后自清 ADCAL）*/
  {
    uint32_t n = ZL_HW_TIMEOUT;
    while ((a->ISR & (1u << 11)) == 0u) { /* EOCAL */
      if (--n == 0u) {
        zl_panic("ADC 校准未在超时内完成（等 EOCAL；校准起步时间在 datasheet，本仓库未取到）");
      }
    }
  }
  /* ② 使能 ADEN 并等 ADRDY（RM0440 §21.4.9 p.607）*/
  a->CR |= (1u << 0); /* ADEN=1 */
  {
    uint32_t n = ZL_HW_TIMEOUT;
    while ((a->ISR & (1u << 0)) == 0u) { /* ADRDY */
      if (--n == 0u) {
        zl_panic("ADC 未在超时内就绪（等 ADRDY）");
      }
    }
  }
  a->ISR = (1u << 11); /* 清 EOCAL（放 ADRDY 之后，避免假寄存器测试里清掉 ADRDY 位）*/
  /* ③ 配置（RM0440 p.608：CFGR/SMPRx/SQRy 只在 ADEN=1 且 ADSTART=0 时写）*/
  a->CFGR = (a->CFGR & ~(3u << 3)) | ((uint32_t)zl_adc_res_bits(res) << 3);
  a->CFGR &= ~(1u << 15); /* ALIGN=0 右对齐 */
  if (continuous != 0u) {
    a->CFGR |= (1u << 13);
  } else {
    a->CFGR &= ~(1u << 13);
  }
  a->SQR1 = (a->SQR1 & ~0xFu) & ~(0x1Fu << 6);
  a->SQR1 |= ((uint32_t)ch << 6); /* L=0（1 个转换）、SQ1=通道 */
  zl_g4_adc_smpr(a, (uint8_t)ch); /* 最大采样时间（RM0440 p.610）*/
  if (continuous != 0u) {
    a->CR |= (1u << 2); /* ADSTART：启动第一轮 */
  }
}

static uint16_t zl_adc_read_inst(uint8_t port, uint8_t bit, uint8_t want_inst, uint8_t res) {
  int ch = zl_adc_ch_of(want_inst, port, bit);
  zl_adc1_t *a;
  uint32_t n;
  uint32_t raw;
  if (ch < 0) {
    zl_panic("该引脚不接该 ADC 实例（引脚→实例表见包内 SOURCE）");
  }
  if ((uint16_t)res > 12u || zl_adc_res_bits(res) == 0xFFu) {
    zl_panic("ADC 分辨率不合法（本芯片 12 位、只支持 12/10/8/6 档）");
  }
  a = zl_adc_of(want_inst);
  if ((a->CFGR & (1u << 13)) == 0u) {
    a->CR |= (1u << 2); /* 单次：每次读重新 ADSTART */
  }
  n = ZL_HW_TIMEOUT;
  while ((a->ISR & (1u << 2)) == 0u) { /* EOC */
    if (--n == 0u) {
      zl_panic("ADC 转换未在超时内完成（未做校准/时钟配置，时序未取证）");
    }
  }
  raw = a->DR & 0xFFFFu;
  return (uint16_t)(raw >> (12u - res));
}

void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous) {
  uint8_t res = resolution_bits;
  uint8_t inst = 0u;
  uint8_t ch = 0u;
  zl_adc_check(port, bit, &res, &inst, &ch);
  zl_adc_init_inst(port, bit, inst, res, continuous);
}

uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits) {
  uint8_t res = resolution_bits;
  uint8_t inst = 0u;
  uint8_t ch = 0u;
  zl_adc_check(port, bit, &res, &inst, &ch);
  return zl_adc_read_inst(port, bit, inst, res);
}

/* 老接口（cgen 默认路径 = 满分辨率 + 单次）：同一份实现。 */
void zl_adc_init_pin(uint8_t port, uint8_t bit) { zl_adc_init_pin_ex(port, bit, 12u, 0u); }
uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit) { return zl_adc_read_pin_ex(port, bit, 12u); }

/* ══ 双 ADC 常规同步（task-168）：**ADC1 master + ADC2 slave、各 1 通道、单次、软件触发** ══
 * 事实（RM0440 Rev 9 第 21 章 ADC）：
 *  · **DUAL[4:0]** 在公共寄存器 `ADCx_CCR`（offset **0x308** = 0x50000300+0x08，§21.8.2 p.706）；
 *    “Regular simultaneous mode with independent injected” 编码 = **0b00110**（§21.4.30 p.661）。
 *  · 同步触发源来自 **master ADC 的 EXTSEL**，slave 由硬件同步触发（p.661）；
 *    写 master 的 **ADSTART** 会自动置 slave 的 ADSTART（p.658）。
 *  · 数据：公共寄存器 `ADCx_CDR`（offset **0x30C**，p.710）：**RDATA_SLV[31:16] / RDATA_MST[15:0]**。
 *  · `EXTEN[1:0]=00` ⇒ 软件触发，写 ADSTART 即启动（CFGR 的 EXTEN 段，p.684/p.687）。
 * 只做上述一种组合；**未做 ✗**：triple（ADC1+2+3）、ADC3/4/5 参与的组合、injected/alternate/
 * interleaved、DMA 搬运、AUTDLY、过采样。**真板未验证 ✗**（寄存器序列按 RM 推演）。
 * 返回值：`(slave << 16) | master`（与 CDR 的半字布局一致，均按请求分辨率右移取高位）。*/
uint32_t zl_adc_read_dual(uint8_t port_a, uint8_t bit_a, uint8_t port_b, uint8_t bit_b,
                          uint8_t resolution_bits) {
  zl_adc12_common_t *c = ZL_ADC12_Common;
  zl_adc1_t *m = ZL_ADC1;
  zl_adc1_t *s = ZL_ADC2;
  int ch_a;
  int ch_b;
  uint32_t n;
  uint32_t mst;
  uint32_t slv;
  if ((uint16_t)resolution_bits > 12u || zl_adc_res_bits(resolution_bits) == 0xFFu) {
    zl_panic("ADC 分辨率不合法（本芯片 12 位、只支持 12/10/8/6 档）");
  }
  ch_a = zl_adc_ch_of(1u, port_a, bit_a);
  ch_b = zl_adc_ch_of(2u, port_b, bit_b);
  if (ch_a < 0 || ch_b < 0) {
    zl_panic("双 ADC 同步：主通道必须接 ADC1、从通道必须接 ADC2（其他组合未做 ✗）");
  }
  /* ① 两个实例各自按单次模式初始化（复用单通道路径：校准/使能/CFGR/SQR1/SMPR）*/
  zl_adc_init_inst(port_a, bit_a, 1u, resolution_bits, 0u);
  zl_adc_init_inst(port_b, bit_b, 2u, resolution_bits, 0u);
  /* ② 写 CCR.DUAL 的前提：两个 ADSTART 都为 0（RM0440 p.706 的写保护注）*/
  m->CR &= ~(1u << 2);
  s->CR &= ~(1u << 2);
  /* ③ 软件触发：master/slave 的 EXTEN=00（写 ADSTART 即启动；slave 由硬件同步）*/
  m->CFGR &= ~((3u << 10) | (0x1Fu << 5));
  s->CFGR &= ~((3u << 10) | (0x1Fu << 5));
  /* ④ 开 dual regular simultaneous（DUAL=0b00110；其余 CCR 位保留）*/
  c->CCR = (c->CCR & ~0x1Fu) | 0x06u;
  /* ⑤ 只写 master 的 ADSTART（slave 由硬件自动同置，RM0440 p.658）*/
  m->CR |= (1u << 2);
  n = ZL_HW_TIMEOUT;
  while ((m->ISR & (1u << 2)) == 0u) { /* EOC master */
    if (--n == 0u) {
      zl_panic("双 ADC 同步：master 未在超时内完成（未做校准/时钟取证）");
    }
  }
  n = ZL_HW_TIMEOUT;
  while ((s->ISR & (1u << 2)) == 0u) { /* EOC slave */
    if (--n == 0u) {
      zl_panic("双 ADC 同步：slave 未在超时内完成");
    }
  }
  /* ⑥ 一次读 ADCx_CDR：master 低半字、slave 高半字（RM0440 p.710）*/
  {
    uint32_t cdr = c->CDR;
    mst = cdr & 0xFFFFu;
    slv = (cdr >> 16) & 0xFFFFu;
  }
  /* ⑦ 收尾：恢复 independent、清两个 ADSTART（避免影响后续单通道读）*/
  c->CCR &= ~0x1Fu;
  m->CR &= ~(1u << 2);
  s->CR &= ~(1u << 2);
  /* ⑧ 分辨率：与单通道同一口径（N<12 取高 N 位、右移不缩放）*/
  mst >>= (12u - resolution_bits);
  slv >>= (12u - resolution_bits);
  return (slv << 16) | mst;
}

