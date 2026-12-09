/* st/stm32f407vgt6 GPIO 驱动实现（**手写**）
 *
 * 编码来源：厂商参考手册里 GPIO 的 MODER / OTYPER / OSPEEDR / PUPDR / BSRR / IDR 各表
 *（寄存器名与位号由 registers.h 给出；这里只写"哪个字段填什么值"）。
 * 复位后 MODER 全 0 = 模拟模式，所以输出脚**必须**显式配成 01（通用输出）。
 */
#include "drivers.h"
/* ══ `ZL_ADC_SIMULTANEOUS` 守卫（task-168）════════════════════════════════════════════════════
 * 本包实现了 `zl_adc_read_dual()`（ADC1 master + ADC2 slave 的 regular simultaneous、单次、
 * 软件触发；RM0090 p.399/p.426/p.427），但「多个独立 ADC 各自连续采样」的板级语义
 * **仍未实现（未做 ✗）**。 */
#if defined(ZL_ADC_SIMULTANEOUS)
#  error "E8002: 本包的「多 ADC 同时采样」只实现了 `zl_adc_read_dual()`（ADC1 master + ADC2 slave、各 1 通道、单次、软件触发的 regular simultaneous，RM0090 p.399/p.426/p.427）；板级 `ZL_ADC_SIMULTANEOUS` 这种「多个独立 ADC 各自连续采样」仍未实现（未做 ✗）。请用 zl_adc_read_dual()，或去掉该宏改用单 ADC。"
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

/* ══ ADC 时钟分频（task-91）：F4 家族 ADCPRE=/2,/4,/6,/8（RM0090 §13.3.2 p.388）。
 * 有板级时钟事实时按 ceil(PCLK2 / fADC_max) 取最小满足档；无事实 ⇒ /8 保守（旧路径）。
 * ⚠ 已知组合：SYSCLK=168MHz 且 VDDA<2.4V 时 ADCCLK=21MHz>18MHz —— 本式按 36MHz 上限
 * （VDDA≥2.4V）选档，低 VDDA 未做编译期校验（见 SOURCE）。*/
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
#  if (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK2_DIV) <= (ZL_ADC_FADC_MAX_HZ * 2u)
#    define ZL_ADC_ADCPRE_SEL 0u
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK2_DIV) <= (ZL_ADC_FADC_MAX_HZ * 4u)
#    define ZL_ADC_ADCPRE_SEL 1u
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK2_DIV) <= (ZL_ADC_FADC_MAX_HZ * 6u)
#    define ZL_ADC_ADCPRE_SEL 2u
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK2_DIV) <= (ZL_ADC_FADC_MAX_HZ * 8u)
#    define ZL_ADC_ADCPRE_SEL 3u
#  else
#    error "E8002: ADC 时钟组合无解：PCLK2 最快分频（/8）仍超过 fADC 上限（DS8626 p.132：36MHz@VDDA>=2.4V / 18MHz@VDDA<2.4V）—— 降低 SYSCLK，或改用异步/外部 ADC 时钟"
#  endif
#else
#  define ZL_ADC_ADCPRE_SEL 3u /* 无 PCLK2 事实：保守 /8（旧路径）*/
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
  case ZL_PORT_H:
    return ZL_GPIOH;
  case ZL_PORT_I:
    return ZL_GPIOI;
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
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_GPIOA;
    return;
  case ZL_PORT_B:
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_GPIOB;
    return;
  case ZL_PORT_C:
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_GPIOC;
    return;
  case ZL_PORT_D:
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_GPIOD;
    return;
  case ZL_PORT_E:
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_GPIOE;
    return;
  case ZL_PORT_F:
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_GPIOF;
    return;
  case ZL_PORT_G:
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_GPIOG;
    return;
  case ZL_PORT_H:
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_GPIOH;
    return;
  case ZL_PORT_I:
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_GPIOI;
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
 * **F407 的 ADC2/ADC3 实例（SVD 可证；但引脚与 ADC1 重叠 ⇒ 语言层按引脚绑定永远选 ADC1）**：
 * ADC2 base `registers.h` 0x40012100（SVD 的 ADC2 baseAddress 0x40012200 与 ADC3 重复，属 SVD 缺陷，
 * 见 SOURCE）、ADC3 base 0x40012200（svd:12516）；时钟 APB2ENR 的 ADC1EN/ADC2EN/ADC3EN
 * （svd:6557/6550/6543）；ADC2/3 的寄存器布局与 ADC1 相同（SVD `derivedFrom="ADC1"`）。
 * 本驱动保留 `zl_adc_init_inst/zl_adc_read_inst`（夹具直接调用以覆盖 ADC2/3 路径）。
 * **未做（无手册 PDF ⇒ 无时序出处）**：校准（ADCAL）、采样时间（SMPR）、ADCCLK 异步时钟树；
 * 多 ADC 同时采样/双 ADC 同步模式未实现（只做单实例单通道）。**真板未验证 ✗**。
 */
typedef struct {
  uint8_t port;
  uint8_t bit;
  uint8_t inst; /* 1..N */
  uint8_t ch;
} zl_adc_map_t;

/* 按实例升序排列 ⇒ 一个脚同时属多个 ADC 时，首个匹配就是序号最小/优先的实例。 */
static const zl_adc_map_t zl_adc_map[] = {
    {ZL_PORT_A, 0u, 1u, 0u}, /* PA0 = ADC1_IN0（vendor/pinout.xml） */
    {ZL_PORT_A, 1u, 1u, 1u}, /* PA1 = ADC1_IN1（vendor/pinout.xml） */
    {ZL_PORT_A, 2u, 1u, 2u}, /* PA2 = ADC1_IN2（vendor/pinout.xml） */
    {ZL_PORT_A, 3u, 1u, 3u}, /* PA3 = ADC1_IN3（vendor/pinout.xml） */
    {ZL_PORT_A, 4u, 1u, 4u}, /* PA4 = ADC1_IN4（vendor/pinout.xml） */
    {ZL_PORT_A, 5u, 1u, 5u}, /* PA5 = ADC1_IN5（vendor/pinout.xml） */
    {ZL_PORT_A, 6u, 1u, 6u}, /* PA6 = ADC1_IN6（vendor/pinout.xml） */
    {ZL_PORT_A, 7u, 1u, 7u}, /* PA7 = ADC1_IN7（vendor/pinout.xml） */
    {ZL_PORT_B, 0u, 1u, 8u}, /* PB0 = ADC1_IN8（vendor/pinout.xml） */
    {ZL_PORT_B, 1u, 1u, 9u}, /* PB1 = ADC1_IN9（vendor/pinout.xml） */
    {ZL_PORT_C, 0u, 1u, 10u}, /* PC0 = ADC1_IN10（vendor/pinout.xml） */
    {ZL_PORT_C, 1u, 1u, 11u}, /* PC1 = ADC1_IN11（vendor/pinout.xml） */
    {ZL_PORT_C, 2u, 1u, 12u}, /* PC2 = ADC1_IN12（vendor/pinout.xml） */
    {ZL_PORT_C, 3u, 1u, 13u}, /* PC3 = ADC1_IN13（vendor/pinout.xml） */
    {ZL_PORT_C, 4u, 1u, 14u}, /* PC4 = ADC1_IN14（vendor/pinout.xml） */
    {ZL_PORT_C, 5u, 1u, 15u}, /* PC5 = ADC1_IN15（vendor/pinout.xml） */
    {ZL_PORT_A, 0u, 2u, 0u}, /* PA0 = ADC2_IN0（vendor/pinout.xml） */
    {ZL_PORT_A, 1u, 2u, 1u}, /* PA1 = ADC2_IN1（vendor/pinout.xml） */
    {ZL_PORT_A, 2u, 2u, 2u}, /* PA2 = ADC2_IN2（vendor/pinout.xml） */
    {ZL_PORT_A, 3u, 2u, 3u}, /* PA3 = ADC2_IN3（vendor/pinout.xml） */
    {ZL_PORT_A, 4u, 2u, 4u}, /* PA4 = ADC2_IN4（vendor/pinout.xml） */
    {ZL_PORT_A, 5u, 2u, 5u}, /* PA5 = ADC2_IN5（vendor/pinout.xml） */
    {ZL_PORT_A, 6u, 2u, 6u}, /* PA6 = ADC2_IN6（vendor/pinout.xml） */
    {ZL_PORT_A, 7u, 2u, 7u}, /* PA7 = ADC2_IN7（vendor/pinout.xml） */
    {ZL_PORT_B, 0u, 2u, 8u}, /* PB0 = ADC2_IN8（vendor/pinout.xml） */
    {ZL_PORT_B, 1u, 2u, 9u}, /* PB1 = ADC2_IN9（vendor/pinout.xml） */
    {ZL_PORT_C, 0u, 2u, 10u}, /* PC0 = ADC2_IN10（vendor/pinout.xml） */
    {ZL_PORT_C, 1u, 2u, 11u}, /* PC1 = ADC2_IN11（vendor/pinout.xml） */
    {ZL_PORT_C, 2u, 2u, 12u}, /* PC2 = ADC2_IN12（vendor/pinout.xml） */
    {ZL_PORT_C, 3u, 2u, 13u}, /* PC3 = ADC2_IN13（vendor/pinout.xml） */
    {ZL_PORT_C, 4u, 2u, 14u}, /* PC4 = ADC2_IN14（vendor/pinout.xml） */
    {ZL_PORT_C, 5u, 2u, 15u}, /* PC5 = ADC2_IN15（vendor/pinout.xml） */
    {ZL_PORT_A, 0u, 3u, 0u}, /* PA0 = ADC3_IN0（vendor/pinout.xml） */
    {ZL_PORT_A, 1u, 3u, 1u}, /* PA1 = ADC3_IN1（vendor/pinout.xml） */
    {ZL_PORT_A, 2u, 3u, 2u}, /* PA2 = ADC3_IN2（vendor/pinout.xml） */
    {ZL_PORT_A, 3u, 3u, 3u}, /* PA3 = ADC3_IN3（vendor/pinout.xml） */
    {ZL_PORT_C, 0u, 3u, 10u}, /* PC0 = ADC3_IN10（vendor/pinout.xml） */
    {ZL_PORT_C, 1u, 3u, 11u}, /* PC1 = ADC3_IN11（vendor/pinout.xml） */
    {ZL_PORT_C, 2u, 3u, 12u}, /* PC2 = ADC3_IN12（vendor/pinout.xml） */
    {ZL_PORT_C, 3u, 3u, 13u}, /* PC3 = ADC3_IN13（vendor/pinout.xml） */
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
  case 1u: return ZL_ADC1;
  case 2u: return ZL_ADC2; /* registers.h：0x40012100（SVD 的 ADC2 baseAddress 写成 0x40012200，与 ADC3 相同 —— SVD 缺陷；见 SOURCE）*/
  case 3u: return ZL_ADC3;
  default: zl_panic("未知 ADC 实例"); return ZL_ADC1;
  }
}

/* 实例时钟使能位（SVD 的 RCC 字段，逐条见 SOURCE）。 */
static void zl_adc_clock_on(uint8_t inst) {
  switch (inst) {
  case 1u: ZL_RCC->APB2ENR |= ZL_RCC_APB2EN_ADC1; return; /* svd:6557 bit8 */
  case 2u: ZL_RCC->APB2ENR |= ZL_RCC_APB2EN_ADC2; return; /* svd:6550 bit9 */
  case 3u: ZL_RCC->APB2ENR |= ZL_RCC_APB2EN_ADC3; return; /* svd:6543 bit10 */
  default: zl_panic("未知 ADC 实例"); return;
  }
}


/* 采样时间：SMP[2:0]=111 = 最大档（RM0090 §13.5 p.395 + SMPR1/2 位定义 p.418-419：
 * 000=3/001=15/010=28/011=56/100=84/101=112/110=144/111=480 ADCCLK 周期）。
 * 取最大采样时间以降低对信号源内阻的要求（精度优先；Tconv = 采样 + 12 周期，转换会变慢）。*/
static void zl_f4_adc_smpr(zl_adc1_t *a, uint8_t ch) {
  uint32_t shift;
  if (ch < 10u) {
    shift = (uint32_t)ch * 3u;
    a->SMPR1 = (a->SMPR1 & ~(7u << shift)) | (7u << shift);
  } else {
    shift = ((uint32_t)ch - 10u) * 3u;
    a->SMPR2 = (a->SMPR2 & ~(7u << shift)) | (7u << shift);
  }
}

/* 公共寄存器里的同步时钟模式（SVD CKMODE；异步时钟源未配置）。 */
static void zl_adc_common_clk(uint8_t inst) {
  (void)inst; /* ADC_Common.CCR 是 ADC1/2/3 共用的预分频（RM0090 p.425-426）*/
  /* ADCPRE[1:0]=11 ⇒ PCLK2/8（RM0090 §13.3.2 p.388：只能 /2,/4,/6,/8）。
   * 上限（task-88，DS8626 p.132，已入库 `vendor/DS8626-ADC-electrical-p132-p135.pdf`）：
   * `fADC` max **36MHz**（VDDA 2.4–3.6V，typ 30）/ **18MHz**（VDDA 1.7–2.4V，typ 15）；
   * tSTAB typ 2 / max 3µs（p.133）；F4 无 tADCVREG_STUP（全文 0 命中）。
   * **没有 PCLK2 频率事实**（芯片包/板级包都没有）⇒ 不能自动选最快分频，保持 /8 保守。
   * ⚠ 风险登记：F407 的 SYSCLK 上限 168MHz ⇒ PCLK2=168MHz 时 ADCCLK=21MHz：
   * VDDA≥2.4V 时 ≤36MHz ✓；**VDDA<2.4V 时超过 18MHz ✗，而 F4 的 ADCPRE 最细只到 /8 ⇒
   * 该组合在 168MHz 下无解，必须降 SYSCLK 或保证 VDDA≥2.4V（未在编译期校验，真板 ✗）**。*/
  ZL_ADC_Common->CCR = (ZL_ADC_Common->CCR & ~(3u << 16)) | (ZL_ADC_ADCPRE_SEL << 16);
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
    zl_panic("该引脚没有已实现的 ADC 通道（F407 的 ADC1/2/3 引脚见 SOURCE 的实例引脚表；多实例脚优先 ADC1）");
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

/* 单实例 init（宿主的夹具直接调它来覆盖 ADC2/3/4/5；公开接口先 auto 再走这里）。 */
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
  zl_adc_common_clk(want_inst);
  a = zl_adc_of(want_inst);
  a->CR1 = (a->CR1 & ~(3u << 24)) | ((uint32_t)zl_adc_res_bits(res) << 24);
  a->CR2 = (a->CR2 & ~(1u << 11)); /* ALIGN=0 右对齐 */
  if (continuous != 0u) {
    a->CR2 |= (1u << 1); /* CONT */
  } else {
    a->CR2 &= ~(1u << 1); /* 单次：把 CONT 关掉（同脚从连续切回）*/
  }
  a->SQR1 = a->SQR1 & ~(0xFu << 20); /* L = 0 ⇒ 规则序列长度 1 */
  a->SQR3 = (a->SQR3 & ~0x1Fu) | (uint32_t)ch;
  zl_f4_adc_smpr(a, (uint8_t)ch); /* 最大采样时间（RM0090 p.418-419）*/
  a->CR2 |= (1u << 0); /* ADON */
  if (continuous != 0u) {
    a->CR2 |= (1u << 30); /* SWSTART：连续模式启动第一轮 */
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
  if ((a->CR2 & (1u << 1)) == 0u) {
    a->CR2 |= (1u << 30); /* 单次：每次读重新 SWSTART */
  }
  n = ZL_HW_TIMEOUT;
  while ((a->SR & (1u << 1)) == 0u) { /* EOC */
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
 * 事实（RM0090 Rev 6 第 13 章 ADC，仓库内 PDF）：
 *  · 多 ADC 模式由公共寄存器 `ADC_CCR`（offset **0x04** = 0x40012304，§13.13.16 **p.425**）
 *    的 `MULTI[4:0]` 选；**00110 = Regular simultaneous mode only**（**p.426**）。
 *  · `ADC1 master` 启动并把同步触发给 `ADC2/ADC3 slaves`（§13.9 **p.399**）；触发只配 master
 *    （p.399 注）；规则同步模式的外部触发来自 master 的 `ADC1_CR2`，slave 收同步触发
 *    （§13.9.2 **p.403**）。
 *  · 数据：公共寄存器 `ADC_CDR`（offset **0x08** = 0x40012308，§13.13.17 **p.427**）：
 *    `DATA2[31:16]` = 第 2 个（ADC2 slave）常规转换、`DATA1[15:0]` = 第 1 个（ADC1 master）
 *    （p.400 图 51 注 2 + p.404「ADC2 上半字 / ADC1 下半字」）。
 *  · 软件触发：`CR2.EXTEN[1:0]=00` + `SWSTART`(bit30)（CR2 位定义 **p.416**；SWSTART 仅
 *    ADON=1 时可置）；EOC = `SR` bit1（**p.413**），读 DR 清。
 * 只做上述一种组合；**未做 ✗**：triple（ADC1+2+3）/injected/alternate/interleaved/DMA。
 * **真板未验证 ✗**。返回值：`(slave << 16) | master`（按分辨率右移）。*/
uint32_t zl_adc_read_dual(uint8_t port_a, uint8_t bit_a, uint8_t port_b, uint8_t bit_b,
                          uint8_t resolution_bits) {
  zl_adc_common_t *c = ZL_ADC_Common;
  zl_adc1_t *m;
  zl_adc1_t *s;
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
  /* ① 两个实例各自按单次模式初始化（复用单通道路径：ADON/分辨率/SQR/SMPR）*/
  zl_adc_init_inst(port_a, bit_a, 1u, resolution_bits, 0u);
  zl_adc_init_inst(port_b, bit_b, 2u, resolution_bits, 0u);
  m = zl_adc_of(1u);
  s = zl_adc_of(2u);
  /* ② 都停掉连续转换；slave 不写 SWSTART（只从 master 触发，p.399 注）*/
  m->CR2 &= ~(1u << 1);
  s->CR2 &= ~(1u << 1);
  /* ③ 触发选软件（EXTEN=00）+ EXTSEL=0（CR2 bits 29:28 / 27:24，p.416）*/
  m->CR2 &= ~((3u << 28) | (0xFu << 24));
  s->CR2 &= ~((3u << 28) | (0xFu << 24));
  /* ④ 开 dual regular simultaneous（MULTI=0b00110；其余 CCR 位保留，p.426）*/
  c->CCR = (c->CCR & ~0x1Fu) | 0x06u;
  /* ⑤ 只写 master 的 SWSTART（slave 由硬件同步触发，p.403）*/
  m->CR2 |= (1u << 30);
  n = ZL_HW_TIMEOUT;
  while ((m->SR & (1u << 1)) == 0u) { /* EOC master */
    if (--n == 0u) {
      zl_panic("双 ADC 同步：master 未在超时内完成（未做校准/时钟取证）");
    }
  }
  n = ZL_HW_TIMEOUT;
  while ((s->SR & (1u << 1)) == 0u) { /* EOC slave */
    if (--n == 0u) {
      zl_panic("双 ADC 同步：slave 未在超时内完成");
    }
  }
  /* ⑥ 一次读 `ADC_CDR`：master 低半字、slave 高半字（p.427）*/
  {
    uint32_t cdr = c->CDR;
    mst = cdr & 0xFFFFu;
    slv = (cdr >> 16) & 0xFFFFu;
  }
  /* ⑦ 读 DR 清两个 EOC（p.413），恢复 independent */
  (void)m->DR;
  (void)s->DR;
  c->CCR &= ~0x1Fu;
  /* ⑧ 分辨率：与单通道同一口径 */
  mst >>= (12u - resolution_bits);
  slv >>= (12u - resolution_bits);
  return (slv << 16) | mst;
}
