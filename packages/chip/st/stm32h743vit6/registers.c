/* st/stm32h743vit6 GPIO 驱动实现（**手写**）
 *
 * 编码来源：厂商参考手册里 GPIO 的 MODER / OTYPER / OSPEEDR / PUPDR / BSRR / IDR 各表
 *（寄存器名与位号由 registers.h 给出；这里只写"哪个字段填什么值"）。
 * 复位后 MODER 全 0 = 模拟模式，所以输出脚**必须**显式配成 01（通用输出）。
 */
#include "drivers.h"
/* ══ `ZL_ADC_SIMULTANEOUS` 守卫（task-168）════════════════════════════════════════════════════
 * 本包实现了 `zl_adc_read_dual()`（ADC1 master + ADC2 slave 的 regular simultaneous、单次、
 * 软件触发；RM0433 p.1038/p.1040/p.1042/p.979），但「多个独立 ADC 各自连续采样」的板级语义
 * **仍未实现（未做 ✗）**：不要用 `-DZL_ADC_SIMULTANEOUS` 假装支持。 */
#if defined(ZL_ADC_SIMULTANEOUS)
#  error "E8002: 本包的「多 ADC 同时采样」只实现了 `zl_adc_read_dual()`（ADC1 master + ADC2 slave、各 1 通道、单次、软件触发的 regular simultaneous，RM0433 p.1038/p.1040/p.1042/p.979）；板级 `ZL_ADC_SIMULTANEOUS` 这种「多个独立 ADC 各自连续采样」仍未实现（未做 ✗）。请用 zl_adc_read_dual()，或去掉该宏改用单 ADC。"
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

/* ══ ADC 同步时钟/BOOST 选择（task-91，2026-11-06）══════════════════════════════════════════
 * 有板级时钟事实时：adc_hclk = HCLK = SYSCLK / ZL_ADC_HCLK_DIV（芯片级事实见 drivers.h），
 * 按 `CKMODE = ceil(adc_hclk / fADC_max)` 在 adc_hclk/1(01)、/2(10)、/4(11) 里取最小满足档
 * （RM0433 §25.7 p.1039）；同时设 `ADC_CR.BOOST[1:0]=11`（RM0433 p.1009 bits 9:8）以支撑
 * 36 MHz 档：DS12110 rev Y p.168 BOOST=1→36MHz、rev V p.276 BOOST=11→50MHz。
 * 无事实 ⇒ 保持 task-73 的 CKMODE=/4 与 BOOST 复位 0（旧路径产物逐字节不变）。
 * 组合无解 ⇒ 编译期 `#error`（E8002 点名；典型：H743 SYSCLK=480MHz 时 /4=120MHz 超所有档）。*/
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
#  if (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_HCLK_DIV) <= ZL_ADC_FADC_MAX_HZ
#    define ZL_ADC_CKMODE_SEL 1u /* 01: adc_hclk */
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_HCLK_DIV) <= (ZL_ADC_FADC_MAX_HZ * 2u)
#    define ZL_ADC_CKMODE_SEL 2u /* 10: adc_hclk/2 */
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_HCLK_DIV) <= (ZL_ADC_FADC_MAX_HZ * 4u)
#    define ZL_ADC_CKMODE_SEL 3u /* 11: adc_hclk/4 */
#  else
#    error "E8002: ADC 时钟组合无解：adc_hclk/4 仍超过 fADC 上限（DS12110 p.168/p.276：BOOST=1 时 36MHz / BOOST[1:0]=11 时 50MHz）—— 降低 HCLK，或改用异步 ADC 时钟（D3CCIPR.ADCSEL+ADC_CCR.PRESC）"
#  endif
#  define ZL_ADC_BOOST_FACT 1
#else
#  define ZL_ADC_CKMODE_SEL 3u /* 无 HCLK 事实：保守 /4（旧路径）*/
#  define ZL_ADC_BOOST_FACT 0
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
  case ZL_PORT_J:
    return ZL_GPIOJ;
  case ZL_PORT_K:
    return ZL_GPIOK;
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
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOA;
    return;
  case ZL_PORT_B:
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOB;
    return;
  case ZL_PORT_C:
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOC;
    return;
  case ZL_PORT_D:
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOD;
    return;
  case ZL_PORT_E:
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOE;
    return;
  case ZL_PORT_F:
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOF;
    return;
  case ZL_PORT_G:
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOG;
    return;
  case ZL_PORT_H:
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOH;
    return;
  case ZL_PORT_I:
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOI;
    return;
  case ZL_PORT_J:
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOJ;
    return;
  case ZL_PORT_K:
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_GPIOK;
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
 * **H743 的 ADC2/ADC3（SVD 可证）**：ADC1 0x40022000（svd:26295，derivedFrom ADC3）、
 * ADC2 0x40022100（svd:26304）、ADC3 0x58026000（svd:24034）；时钟 ADC1/2 =
 * `AHB1ENR.ADC12EN`（bit5，svd:31530）、ADC3 = `AHB4ENR.ADC3EN`（bit24，svd:31982）；
 * 公共寄存器 `ADC12_Common`（0x40022300，svd:26899）与 `ADC3_Common`（0x58026300，
 * svd:26308，CKMODE 定义在 svd:26708）。
 * **只接 ADC3 的脚**：PC2/PC3（vendor/pinout.xml 的 `ADC3_IN0/IN1`）—— task-57 时这两个脚
 * 连 `Adc` 能力都没有（本次补 caps，见 chip.toml/SOURCE）。PC0/PC1 同时属 ADC1/2/3 ⇒ 优先 ADC1。
 * **精度项（task-73，2026-11-06）**：本包 `vendor/RM0433-ADC-ch25-p915-p1046.pdf`
 * （RM0433 Rev 9，3329 页；§25 ADC 章 p.915-1046）⇒ 真做了 ① **校准**（§25.4.8 p.927-931：
 * ADCAL=ADC_CR bit31 硬件完成自清；ADCALDIF bit30=0 单端、ADCALLIN bit16=0 只做偏移校准，
 * p.1008-1009；**H7 没有 EOCAL 完成标志**，只能轮询 ADCAL 自清）② **采样时间**（§25.4.13
 * p.936 的 SMP 编码 + §25.6.6 p.1019 的 ADC_SMPR1：SMP=111 = **810.5 ADC 周期**最大档；
 * ch<10 走 SMPR1、ch≥10 走 SMPR2 p.1020）③ **电压调节器就绪等待**（§25.4.6 p.926：
 * DEEPPWD=0 → ADVREGEN=1 → 等 LDORDY=ADC_ISR bit12，p.998）④ **同步时钟从 /1 改为
 * /4**（§25.4.3 p.920-922 + §25.7 p.1039 的 ADC_CCR.CKMODE[1:0]：01=adc_hclk/1 要求
 * AHB 预分频=1 且 50% 占空、10=/2、11=/4 ⇒ 取 /4 最保守）。
 * **电气上限（task-88，datasheet 已入库 `vendor/DS12110-ADC-electrical-p168-p171-and-p276-p283.pdf`）**：
 * DS12110 Rev 10（March 2023）给**两张硅版本表**：
 *   · **rev Y**（Table 87 **p.168**）：`fADC` max **BOOST=1 ⇒ 36 MHz / BOOST=0 ⇒ 20 MHz**
 *     （2V≤VDDA≤3.3V）；**p.169**：`tADCREG_STUP`(ADC LDO startup) **typ 5 / max 10 µs**、
 *     `tSTAB` **1 个转换周期**、`tCAL` **165010（1/fADC）max**、`tOFF_CAL` 1280、tS 1.5–810.5。
 *   · **rev V**（**p.276**）：`fADC` max **BOOST=11 ⇒ 50 / 10 ⇒ 25 / 01 ⇒ 12.5 / 00 ⇒ 6.25 MHz**
 *     （1.62V≤VDDA≤3.6V）；**p.277**：`tADCVREG_STUP` typ 5 / max 10 µs、`tSTAB` 1 周期。
 * **为什么 CKMODE 固定 /4、BOOST 保持复位（0）**：H7 的 **HCLK 运行值没有事实**（`chip.toml` 的
 * `cpu_hz/max_sysclk_hz=480MHz` 只是芯片上限；`drivers.h` 没有 `ZL_HCLK*`；没有 H743 板级包声明
 * `[clock]`）⇒ 算不出 fADC；而且 BOOST 档表**随硅版本不同**（rev Y 1 位 BOOST、rev V 2 位 BOOST[1:0]
 * 四档），芯片包不掌握硅版本 ⇒ **不自动写 BOOST**。按芯片上限粗算：HCLK=480MHz ⇒ /4 = 120MHz，
 * 远超任何一档 fADC ⇒ 该配置只在低主频下合法；上板前必须按实际 HCLK 与硅版本设 CKMODE/BOOST
 * （真板未验证 ✗）。**`tADCVREG_STUP` 用 LDORDY 状态位等待（不依赖时钟）已覆盖** —— RM0433
 * p.926 要求等它，DS12110 p.169/p.277 给 max 10µs；本驱动等 LDORDY（ISR bit12，p.998）而不是
 * 定时等待，比定时更稳（但没校准这 10µs 的绝对时间）。
 * **未做**：异步 ADCCLK（`RCC.D3CCIPR.ADCSEL` + `ADC_CCR.PRESC` 需要板级时钟树事实，保留同步
 * 模式；PRESC 只在 CKMODE=00 生效，p.1039）、BOOST（理由见上）、线性度校准（ADCALLIN=1 的
 * CALFACT2 读回流程 p.931）、按 fADC 自动选分频；多 ADC 同步模式未实现。**真板未验证 ✗**。
 */
typedef struct {
  uint8_t port;
  uint8_t bit;
  uint8_t inst; /* 1..N */
  uint8_t ch;
} zl_adc_map_t;

/* 按实例升序排列 ⇒ 一个脚同时属多个 ADC 时，首个匹配就是序号最小/优先的实例。 */
static const zl_adc_map_t zl_adc_map[] = {
    {ZL_PORT_A, 0u, 1u, 16u}, /* PA0 = ADC1_IN16（vendor/pinout.xml） */
    {ZL_PORT_A, 1u, 1u, 17u}, /* PA1 = ADC1_IN17（vendor/pinout.xml） */
    {ZL_PORT_A, 2u, 1u, 14u}, /* PA2 = ADC1_IN14（vendor/pinout.xml） */
    {ZL_PORT_A, 3u, 1u, 15u}, /* PA3 = ADC1_IN15（vendor/pinout.xml） */
    {ZL_PORT_A, 4u, 1u, 18u}, /* PA4 = ADC1_IN18（vendor/pinout.xml） */
    {ZL_PORT_A, 5u, 1u, 19u}, /* PA5 = ADC1_IN19（vendor/pinout.xml） */
    {ZL_PORT_A, 6u, 1u, 3u}, /* PA6 = ADC1_IN3（vendor/pinout.xml） */
    {ZL_PORT_A, 7u, 1u, 7u}, /* PA7 = ADC1_IN7（vendor/pinout.xml） */
    {ZL_PORT_B, 0u, 1u, 9u}, /* PB0 = ADC1_IN9（vendor/pinout.xml） */
    {ZL_PORT_B, 1u, 1u, 5u}, /* PB1 = ADC1_IN5（vendor/pinout.xml） */
    {ZL_PORT_C, 0u, 1u, 10u}, /* PC0 = ADC1_IN10（vendor/pinout.xml） */
    {ZL_PORT_C, 1u, 1u, 11u}, /* PC1 = ADC1_IN11（vendor/pinout.xml） */
    {ZL_PORT_C, 4u, 1u, 4u}, /* PC4 = ADC1_IN4（vendor/pinout.xml） */
    {ZL_PORT_C, 5u, 1u, 8u}, /* PC5 = ADC1_IN8（vendor/pinout.xml） */
    {ZL_PORT_A, 2u, 2u, 14u}, /* PA2 = ADC2_IN14（vendor/pinout.xml） */
    {ZL_PORT_A, 3u, 2u, 15u}, /* PA3 = ADC2_IN15（vendor/pinout.xml） */
    {ZL_PORT_A, 4u, 2u, 18u}, /* PA4 = ADC2_IN18（vendor/pinout.xml） */
    {ZL_PORT_A, 5u, 2u, 19u}, /* PA5 = ADC2_IN19（vendor/pinout.xml） */
    {ZL_PORT_A, 6u, 2u, 3u}, /* PA6 = ADC2_IN3（vendor/pinout.xml） */
    {ZL_PORT_A, 7u, 2u, 7u}, /* PA7 = ADC2_IN7（vendor/pinout.xml） */
    {ZL_PORT_B, 0u, 2u, 9u}, /* PB0 = ADC2_IN9（vendor/pinout.xml） */
    {ZL_PORT_B, 1u, 2u, 5u}, /* PB1 = ADC2_IN5（vendor/pinout.xml） */
    {ZL_PORT_C, 0u, 2u, 10u}, /* PC0 = ADC2_IN10（vendor/pinout.xml） */
    {ZL_PORT_C, 1u, 2u, 11u}, /* PC1 = ADC2_IN11（vendor/pinout.xml） */
    {ZL_PORT_C, 4u, 2u, 4u}, /* PC4 = ADC2_IN4（vendor/pinout.xml） */
    {ZL_PORT_C, 5u, 2u, 8u}, /* PC5 = ADC2_IN8（vendor/pinout.xml） */
    {ZL_PORT_C, 0u, 3u, 10u}, /* PC0 = ADC3_IN10（vendor/pinout.xml） */
    {ZL_PORT_C, 1u, 3u, 11u}, /* PC1 = ADC3_IN11（vendor/pinout.xml） */
    {ZL_PORT_C, 2u, 3u, 0u}, /* PC2 = ADC3_IN0（vendor/pinout.xml） */
    {ZL_PORT_C, 3u, 3u, 1u}, /* PC3 = ADC3_IN1（vendor/pinout.xml） */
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
static zl_adc3_t *zl_adc_of(uint8_t inst) {
  switch (inst) {
  case 1u: return ZL_ADC1; /* svd:26295 base 0x40022000（derivedFrom ADC3）*/
  case 2u: return ZL_ADC2; /* svd:26304-26307 base 0x40022100（derivedFrom ADC3）*/
  case 3u: return ZL_ADC3; /* svd:24034 base 0x58026000 */
  default: zl_panic("未知 ADC 实例"); return ZL_ADC1;
  }
}

/* 实例时钟使能位（SVD 的 RCC 字段，逐条见 SOURCE）。 */
static void zl_adc_clock_on(uint8_t inst) {
  if (inst <= 2u) {
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_ADC12; /* ADC1/2：bit5（svd:31530）*/
  } else {
    ZL_RCC->AHB4ENR |= ZL_RCC_AHB4EN_ADC3; /* ADC3：bit24（svd:31982）*/
  }
}

/* 公共寄存器里的同步时钟模式（SVD CKMODE；异步时钟源未配置）。 */
static volatile uint32_t *zl_adc_ccr(uint8_t inst) {
  return (inst <= 2u) ? &ZL_ADC12_Common->CCR : &ZL_ADC3_Common->CCR;
}

static void zl_adc_common_clk(uint8_t inst) {
  /* 同步时钟模式：CKMODE 定义在 ADC3_Common.CCR（svd:26708），ADC12_Common derivedFrom 它。
   * task-73（RM0433 §25.7 p.1039 / §25.4.3 p.920-922）：CKMODE[1:0] 01=adc_hclk 除 1（要求
   * AHB 预分频=1 且系统时钟 50% 占空）、10=除 2、11=除 4 ⇒ 取除 4 最保守（AHB 预分频未知，
   * 除 1 有占空比前提）。写它在 ADC 关闭时进行（p.1039 的写条件）。*/
  volatile uint32_t *ccr = zl_adc_ccr(inst);
  *ccr = (*ccr & ~(3u << 16)) | (ZL_ADC_CKMODE_SEL << 16); /* CKMODE：有 HCLK 事实按 fADC 选，无事实 11=/4 */
}

/* 电压调节器就绪：DEEPPWD=0 → ADVREGEN=1 → 等 LDORDY（RM0433 §25.4.6 p.926；LDORDY 在
 * ADC_ISR bit12，p.998："indicates that the ADC internal LDO output is ready and that the ADC
 * can be enabled or calibrated"）。TADCVREG_STUP 数值在 datasheet（p.926 原文）⇒ 不等待数值。*/
static void zl_h7_adc_advregen_ready(zl_adc3_t *a) {
  uint32_t n;
  a->CR &= ~(1u << 29); /* DEEPPWD=0：退出深度掉电（p.1008）*/
  a->CR |= (1u << 28);  /* ADVREGEN=1：电压调节器（p.1008）*/
  n = ZL_HW_TIMEOUT;
  while ((a->ISR & (1u << 12)) == 0u) { /* LDORDY（p.998）*/
    if (--n == 0u) {
      zl_panic("ADC 内部 LDO 未在超时内就绪（等 LDORDY；TADCVREG_STUP 数值在 datasheet，本仓库未取到）");
    }
  }
}

/* 偏移校准（RM0433 §25.4.8 p.927-931）：ADEN=0 时 ADCALDIF=0（单端）、ADCALLIN=0（仅偏移
 * 校准）、ADCAL=1 启动；**硬件完成后 ADCAL 自清**（p.928 原文 "It is then cleared by hardware
 * as soon the calibration completes"；无独立完成标志 ⇒ 轮询 ADCAL，p.928/p.1008）。*/
static void zl_h7_adc_calibrate(zl_adc3_t *a) {
  uint32_t n;
  zl_h7_adc_advregen_ready(a);
#if ZL_ADC_BOOST_FACT
  /* 有板级 HCLK 事实时按已选 CKMODE 开 BOOST[1:0]=11（RM0433 p.1009 bits 9:8；对应
   * DS12110 rev Y p.168 BOOST=1→36MHz / rev V p.276 BOOST[1:0]=11→50MHz）。无事实不动。*/
  a->CR = (a->CR & ~(3u << 8)) | (3u << 8);
#endif
  a->CR &= ~(1u << 0);  /* ADEN=0：校准要求（p.1008 "only when ADEN=0"）*/
  a->CR &= ~(1u << 30); /* ADCALDIF=0：单端校准（p.1008）*/
  a->CR &= ~(1u << 16); /* ADCALLIN=0：不做线性度校准（p.1009）*/
  a->CR |= (1u << 31);  /* ADCAL=1：开始校准（p.1008）*/
  n = ZL_HW_TIMEOUT;
  while ((a->CR & (1u << 31)) != 0u) { /* 硬件完成后自清（p.928）*/
    if (--n == 0u) {
      zl_panic("ADC 校准未在超时内完成（等 ADCAL 硬件自清，RM0433 p.928；无 EOCAL 标志）");
    }
  }
}

/* 采样时间：SMP[2:0]=111 = **810.5 ADC 周期**（本芯片最大档；RM0433 §25.4.13 p.936：
 * 000=1.5 / 001=2.5 / 010=8.5 / 011=16.5 / 100=32.5 / 101=64.5 / 110=387.5 / 111=810.5；
 * 每通道 3 位，ch<10 在 SMPR1（p.1019）、ch≥10 在 SMPR2（p.1020））。精度优先、转换变慢。*/
static void zl_h7_adc_smpr(zl_adc3_t *a, uint8_t ch) {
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
  case 16u: return 0u;
  case 14u: return 1u;
  case 12u: return 2u;
  case 10u: return 3u;
  case 8u: return 4u;
  default: return 0xFFu;
  }
}

static void zl_adc_check(uint8_t port, uint8_t bit, uint8_t *want_bits, uint8_t *inst, uint8_t *ch) {
  uint8_t b = (*want_bits == 0u) ? 16u : *want_bits;
  uint8_t i = 0u;
  uint8_t c = 0u;
  if (zl_adc_auto(port, bit, &i, &c) < 0) {
    zl_panic("该引脚没有已实现的 ADC 通道（ADC1/2/3 的引脚表见包内 SOURCE；多实例脚优先 ADC1）");
  }
  if ((uint16_t)b > 16u) {
    zl_panic("ADC 分辨率超过硬件位数（本芯片 ADC 最大 16 位；cgen 应先按 [adc] 事实拦住）");
  }
  if (zl_adc_res_bits(b) == 0xFFu) {
    zl_panic("ADC 分辨率只支持 16/14/12/10/8 位（SVD 的 RES 枚举档位；本驱动不做缩放/四舍五入）");
  }
  *want_bits = b;
  *inst = i;
  *ch = c;
}

/* 单实例 init（宿主夹具直接调它覆盖 ADC2/3/4/5；公开接口先 auto 再走这里）。 */
static void zl_adc_init_inst(uint8_t port, uint8_t bit, uint8_t want_inst, uint8_t res, uint8_t continuous) {
  int ch = zl_adc_ch_of(want_inst, port, bit);
  zl_adc3_t *a;
  if (ch < 0) {
    zl_panic("该引脚不接该 ADC 实例（引脚→实例表见包内 SOURCE）");
  }
  if ((uint16_t)res > 16u || zl_adc_res_bits(res) == 0xFFu) {
    zl_panic("ADC 分辨率不合法（本芯片 16 位、只支持 16/14/12/10/8 档）");
  }
  gpio_clock_on(port);
  {
    __typeof__(*ZL_GPIOA) *g = port_of(port);
    uint32_t sh = (uint32_t)bit * 2u;
    g->MODER = (g->MODER & ~(3u << sh)) | (3u << sh); /* 11 = 模拟 */
  }
  zl_adc_clock_on(want_inst);
  zl_adc_common_clk(want_inst); /* 同步时钟 /4；写条件 ADEN=0（RM0433 p.1039）*/
  a = zl_adc_of(want_inst);
  /* ① 校准：DEEPPWD=0 → ADVREGEN=1 → 等 LDORDY → ADCALDIF=0/ADCALLIN=0 → ADCAL=1 → 等自清
   *（RM0433 §25.4.6 p.926 + §25.4.8 p.927-931；ADC_CR 位见 p.1008-1009）。*/
  zl_h7_adc_calibrate(a);
  /* ② 分辨率/对齐/连续/序列/采样时间（写条件 ADSTART=0 / ADEN=0：RM0433 p.1012/p.1019）*/
  a->CFGR = (a->CFGR & ~(7u << 2)) | ((uint32_t)zl_adc_res_bits(res) << 2);
  if (continuous != 0u) {
    a->CFGR |= (1u << 13);
  } else {
    a->CFGR &= ~(1u << 13);
  }
  a->SQR1 = (a->SQR1 & ~0xFu) & ~(0x1Fu << 6);
  a->SQR1 |= ((uint32_t)ch << 6);
  zl_h7_adc_smpr(a, (uint8_t)ch); /* 最大采样时间（RM0433 p.936/p.1019-1020）*/
  /* ③ 使能并等 ADRDY（RM0433 §25.4.9 p.933）*/
  a->CR |= (1u << 0); /* ADEN */
  {
    uint32_t n = ZL_HW_TIMEOUT;
    while ((a->ISR & (1u << 0)) == 0u) { /* ADRDY */
      if (--n == 0u) {
        zl_panic("ADC 未在超时内就绪（等 ADRDY）");
      }
    }
  }
  if (continuous != 0u) {
    a->CR |= (1u << 2); /* ADSTART */
  }
}

static uint16_t zl_adc_read_inst(uint8_t port, uint8_t bit, uint8_t want_inst, uint8_t res) {
  int ch = zl_adc_ch_of(want_inst, port, bit);
  zl_adc3_t *a;
  uint32_t n;
  uint32_t raw;
  if (ch < 0) {
    zl_panic("该引脚不接该 ADC 实例（引脚→实例表见包内 SOURCE）");
  }
  if ((uint16_t)res > 16u || zl_adc_res_bits(res) == 0xFFu) {
    zl_panic("ADC 分辨率不合法（本芯片 16 位、只支持 16/14/12/10/8 档）");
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
  return (uint16_t)(raw >> (16u - res));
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
void zl_adc_init_pin(uint8_t port, uint8_t bit) { zl_adc_init_pin_ex(port, bit, 16u, 0u); }
uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit) { return zl_adc_read_pin_ex(port, bit, 16u); }

/* ══ 双 ADC 常规同步（task-168）：**ADC1 master + ADC2 slave、各 1 通道、单次、软件触发** ══
 * 事实（RM0433 Rev 9 第 25 章 ADC，仓库内 PDF）：
 *  · ADC1 与 ADC2 可一起做 dual mode（**ADC1 是 master**），DUAL[4:0] 在公共寄存器
 *    `ADCx_CCR`（`ADC12_Common`，offset **0x08** = 0x40022308，§25.7.2 **p.1038**；
 *    寄存器映射 **p.1046** 的 `0x08 ADCx_CCR`）。
 *  · `DUAL[4:0]` = **0b00110** = Regular simultaneous mode only（**p.1040**）。
 *  · 触发只配 master：slave 的 EXTEN/JEXTEN 无效（**p.979**）；`EXTEN[1:0]=00` = 硬件触发关、
 *    软件启动（CFGR bits 11:10，**p.1015**；EXTSEL bits 9:5，p.1016）。
 *  · regular simultaneous：写 master 的 ADSTART 会**自动同置 slave 的 ADSTART**（**p.979**）；
 *    转换数据从公共寄存器 `ADCx_CDR`（offset **0x0C**，**p.1042**）读：
 *    **RDATA_SLV[31:16] / RDATA_MST[15:0]**。
 *  · 标志：`ADCx_ISR` 的 EOC=bit2 / EOS=bit3 / OVR=bit4，**写 1 清**（**p.999-1000**）。
 * 只做上述一种组合；**未做 ✗**：triple（ADC1+2+3）/ADC3 参与、injected/alternate/interleaved、
 * DMA、AUTDLY、过采样。**真板未验证 ✗**。返回值：`(slave << 16) | master`（按分辨率右移）。*/
uint32_t zl_adc_read_dual(uint8_t port_a, uint8_t bit_a, uint8_t port_b, uint8_t bit_b,
                          uint8_t resolution_bits) {
  zl_adc3_common_t *c = ZL_ADC12_Common;
  zl_adc3_t *m;
  zl_adc3_t *s;
  int ch_a;
  int ch_b;
  uint32_t n;
  uint32_t mst;
  uint32_t slv;
  if ((uint16_t)resolution_bits > 16u || zl_adc_res_bits(resolution_bits) == 0xFFu) {
    zl_panic("ADC 分辨率不合法（本芯片 16 位、只支持 16/14/12/10/8 档）");
  }
  ch_a = zl_adc_ch_of(1u, port_a, bit_a);
  ch_b = zl_adc_ch_of(2u, port_b, bit_b);
  if (ch_a < 0 || ch_b < 0) {
    zl_panic("双 ADC 同步：主通道必须接 ADC1、从通道必须接 ADC2（其他组合未做 ✗）");
  }
  /* ① 校准/使能时 DUAL 必须为 0（p.1040 校准注：DUAL[4:0]=0b00000）*/
  c->CCR &= ~0x1Fu;
  /* ② 两个实例各自按单次模式初始化（复用单通道路径：校准/使能/SQR/SMPR）*/
  zl_adc_init_inst(port_a, bit_a, 1u, resolution_bits, 0u);
  zl_adc_init_inst(port_b, bit_b, 2u, resolution_bits, 0u);
  m = zl_adc_of(1u);
  s = zl_adc_of(2u);
  /* ③ 写 DUAL 的前提：两个 ADSTART/JADSTART 都为 0（p.1040 的写条件注）*/
  m->CR &= ~((1u << 2) | (1u << 3));
  s->CR &= ~((1u << 2) | (1u << 3));
  /* ④ 软件触发：EXTEN=00（硬件触发关）+ EXTSEL 归零（slave 的触发不参与，p.979/p.1015）*/
  m->CFGR &= ~((3u << 10) | (0x1Fu << 5));
  s->CFGR &= ~((3u << 10) | (0x1Fu << 5));
  /* ⑤ 开 dual regular simultaneous（DUAL=0b00110，其余 CCR 位保留）*/
  c->CCR = (c->CCR & ~0x1Fu) | 0x06u;
  /* ⑥ 只写 master 的 ADSTART（slave 由硬件自动同置，p.979）*/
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
  /* ⑦ 一次读 `ADCx_CDR`：master 低半字、slave 高半字（p.1042）*/
  {
    uint32_t cdr = c->CDR;
    mst = cdr & 0xFFFFu;
    slv = (cdr >> 16) & 0xFFFFu;
  }
  /* ⑧ 收尾：清 EOC/EOS/OVR（写 1 清，p.999-1000）；恢复 independent、清两个 ADSTART */
  m->ISR = (1u << 4) | (1u << 3) | (1u << 2);
  s->ISR = (1u << 4) | (1u << 3) | (1u << 2);
  c->CCR &= ~0x1Fu;
  m->CR &= ~(1u << 2);
  s->CR &= ~(1u << 2);
  /* ⑨ 分辨率：与单通道同一口径（N<16 取高 N 位、右移不缩放）*/
  mst >>= (16u - resolution_bits);
  slv >>= (16u - resolution_bits);
  return (slv << 16) | mst;
}
