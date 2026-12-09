/* st/stm32g070rbt6 GPIO 驱动实现（**手写**）
 *
 * 编码来源：厂商参考手册里 GPIO 的 MODER / OTYPER / OSPEEDR / PUPDR / BSRR / IDR 各表
 *（寄存器名与位号由 registers.h 给出；这里只写"哪个字段填什么值"）。
 * 复位后 MODER 全 0 = 模拟模式，所以输出脚**必须**显式配成 01（通用输出）。
 */
#include "drivers.h"

/* ══ 多 ADC 同时采样守卫（task-114）══
 * G070 只有 **ADC1**（DS12766 p.67 Table 52 没有"所有 ADC 同时"行），多 ADC 同时采样在硬件上
 * 不成立；驱动也未实现多实例。定义 `-DZL_ADC_SIMULTANEOUS=1` ⇒ 编译期 `#error E8002` 点名。*/
#if defined(ZL_ADC_SIMULTANEOUS)
#  error "E8002: G070 只有 ADC1（DS12766 p.67 的 fADC 只有单 ADC 档），多 ADC 同时采样不成立/未实现（未做 ✗）"
#endif

/* ══ µs 延时（task-106）：SysTick 的 VAL 递减计数（Cortex-M0+ 没有 DWT CYCCNT）════════════
 * 出处见 drivers.h 的 `zl_delay_us` 段（RM0444 p.160 SysTick 时钟源 + PM0223 p.70-71 的
 * STK_CTRL/RVR/CVR 地址 0xE000E010/14/18 与位定义）。**只读** SysTick 的 CTRL/LOAD/VAL：
 * 不改配置、不碰中断 —— 运行时 1ms 节拍（`zl_chip_tick_init`）已经把它打开。
 * 宿主夹具可用下面三个 `#ifndef` 宏换成假模型。*/
#ifndef ZL_DELAY_SYSTICK_CTRL
#define ZL_DELAY_SYSTICK_CTRL (*(volatile uint32_t *)(uintptr_t)0xE000E010u)
#endif
#ifndef ZL_DELAY_SYSTICK_LOAD
#define ZL_DELAY_SYSTICK_LOAD (*(volatile uint32_t *)(uintptr_t)0xE000E014u)
#endif
#ifndef ZL_DELAY_SYSTICK_VAL
#define ZL_DELAY_SYSTICK_VAL (*(volatile uint32_t *)(uintptr_t)0xE000E018u)
#endif
#define ZL_DELAY_SYSTICK_ENABLE 1u

void zl_delay_us(uint32_t us) {
  uint32_t cycles_per_us;
  if (us == 0u) {
    return; /* 契约：n = 0 立即返回 */
  }
  cycles_per_us = ZL_DELAY_CPU_HZ / 1000000u;
  if (cycles_per_us == 0u) {
    cycles_per_us = 1u;
  }
  /* SysTick 还没初始化（例如在 `zl_rt_init` 之前调用）：退化为保守自旋（每迭代 ≥4 周期），
   * 量级正确、宁长不短。正常运行（main 里）不会走到这里。 */
  if ((ZL_DELAY_SYSTICK_CTRL & ZL_DELAY_SYSTICK_ENABLE) == 0u || ZL_DELAY_SYSTICK_LOAD == 0u) {
    volatile uint32_t n = us * (cycles_per_us / 4u);
    if (n == 0u) {
      n = 1u;
    }
    while (n != 0u) {
      n--;
    }
    return;
  }
  while (us > 0u) {
    uint32_t chunk = (us > 1000u) ? 1000u : us;
    uint32_t want = chunk * cycles_per_us;
    uint32_t elapsed = 0u;
    uint32_t prev = ZL_DELAY_SYSTICK_VAL;
    uint32_t period = ZL_DELAY_SYSTICK_LOAD + 1u;
    us -= chunk;
    /* VAL 是递减计数器：每读两次的差值累加；回绕时补上 period。块内 cycles < period/?? 无需
     * 特殊处理（1ms 块最多 480000 周期；SysTick 的 LOAD 由运行时按 1ms 设 ⇒ 差值算法对回绕安全）。*/
    while (elapsed < want) {
      uint32_t v = ZL_DELAY_SYSTICK_VAL;
      if (v <= prev) {
        elapsed += prev - v;
      } else {
        elapsed += prev + (period - v);
      }
      prev = v;
    }
  }
}

/* ══ 微秒时基 `zl_chip_us_now`（task-110）：SysTick 节拍 + VAL 细分 ═══════════════════════════
 * 只读运行时的 SysTick（不改配置）：
 *   us = zl_now() × 1000 + (LOAD - VAL) / (CPU_hz/1e6)
 * `zl_now()` 是运行时由 SysTick 中断推进的 1ms 节拍（`zl_tick_ms`）；两次读 `zl_now()` 一致
 * 才采用本次 VAL，避免刚好跨 1ms 边界时算出倒退的 µs。SysTick 尚未初始化（`zl_rt_init` 之前）
 * ⇒ 只有 ms 时基：返回 `zl_now() × 1000`（1ms 分辨率）。页号见 drivers.h 的 `zl_chip_us_now` 段。*/
uint32_t zl_chip_us_now(void) {
  uint32_t t1;
  uint32_t t2;
  uint32_t val;
  uint32_t load;
  uint32_t mhz = ZL_DELAY_CPU_HZ / 1000000u;
  if (mhz == 0u) {
    mhz = 1u;
  }
  load = ZL_DELAY_SYSTICK_LOAD;
  if ((ZL_DELAY_SYSTICK_CTRL & ZL_DELAY_SYSTICK_ENABLE) == 0u || load == 0u) {
    /* SysTick 还没由运行时初始化：只有 1ms 节拍可用（分辨率降级，不假装有 µs）*/
    return zl_now() * 1000u;
  }
  for (;;) {
    t1 = zl_now();
    val = ZL_DELAY_SYSTICK_VAL;
    t2 = zl_now();
    if (t1 == t2) {
      break;
    }
  }
  return t1 * 1000u + (load - val) / mhz;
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

/* ══ ADC 同步时钟分频（task-91，2026-11-06）═══════════════════════════════════════════════
 * 有板级时钟事实时：PCLK = SYSCLK / ZL_ADC_PCLK_DIV（芯片级事实见 drivers.h），按
 * `CKMODE = ceil(PCLK / fADC_max)` 在 PCLK(11)、PCLK/2(01)、PCLK/4(10) 里取最小满足档
 * （RM0444 §15.12.5 p.387）。无事实 ⇒ 保持 task-73 的 PCLK/2 = 01 保守值（旧路径不变）。
 * 组合无解 ⇒ 编译期 `#error`（E8002 点名，不静默超频）。*/
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
#  if (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK_DIV) <= ZL_ADC_FADC_MAX_HZ
#    define ZL_ADC_CKMODE_SEL 3u /* 11: PCLK */
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK_DIV) <= (ZL_ADC_FADC_MAX_HZ * 2u)
#    define ZL_ADC_CKMODE_SEL 1u /* 01: PCLK/2 */
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK_DIV) <= (ZL_ADC_FADC_MAX_HZ * 4u)
#    define ZL_ADC_CKMODE_SEL 2u /* 10: PCLK/4 */
#  else
#    error "E8002: ADC 时钟组合无解：PCLK/4 仍超过 fADC 上限（DS12766 p.67 Range 1 = 35MHz；Range 2 = 16MHz 需 VDDA<2.4V+BOOSTEN）—— 降低 SYSCLK 或改异步 ADC 时钟（CCIPR.ADCSEL）"
#  endif
#else
#  define ZL_ADC_CKMODE_SEL 1u /* 无 PCLK 事实：保守 PCLK/2（旧路径）*/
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
  case ZL_PORT_F:
    return ZL_GPIOF;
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
    ZL_RCC->IOPENR |= ZL_RCC_IOPEN_GPIOA;
    return;
  case ZL_PORT_B:
    ZL_RCC->IOPENR |= ZL_RCC_IOPEN_GPIOB;
    return;
  case ZL_PORT_C:
    ZL_RCC->IOPENR |= ZL_RCC_IOPEN_GPIOC;
    return;
  case ZL_PORT_D:
    ZL_RCC->IOPENR |= ZL_RCC_IOPEN_GPIOD;
    return;
  case ZL_PORT_F:
    ZL_RCC->IOPENR |= ZL_RCC_IOPEN_GPIOF;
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

/* ══ ADC（2026-11-03，task-57）：单通道、单次/连续、可配分辨率 ══════════════════
 * 语义见 `crates/zl-rt/runtime/zl_rt.h` 的 `_ex` 契约；老接口 = 满分辨率(12)+单次包装。
 * **出处**（本包 `vendor/stm32g070.svd`，逐条见 SOURCE「## ADC 驱动（2026-11-03）」）：
 *   `ISR.ADRDY`(svd:47) / `ISR.EOC`(svd:112) / `CR.ADEN`(svd:506) /
 *   `CR.ADSTART`(svd:574) / `CR.ADVREGEN`(svd:646) /
 *   `CFGR1.RES`(svd:783，Bits12=0/Bits10=1/Bits8=2/Bits6=3) / `CFGR1.ALIGN`(svd:815) /
 *   `CFGR1.CONT`(svd:943) / `CFGR2.CKMODE`(svd:1305，PCLK=3 ⇒ 同步 PCLK) /
 *   `CHSELR0`(svd:1521，CHSELRMOD 复位 0 = 每通道一位) / `DR.DATA[15:0]`(svd:1699) /
 *   `RCC.APBENR2.ADCEN`(svd:4580)。
 * **精度项（task-73，2026-11-06）**：本包 `vendor/RM0444-ADC-ch15-p341-p399.pdf`（RM0444 Rev 6，
 * 1384 页；§15 ADC 章 p.341-399）⇒ 真做了 ① **校准**（§15.3.3 p.345-346：ADVREGEN=1/ADEN=0
 * 时置 ADCAL，硬件完成自清、结束时 EOCAL 置位；EOCAL 在 ADC_ISR bit11，p.379；ADCAL 在
 * ADC_CR bit31、ADVREGEN bit28，p.383）② **采样时间**（§15.12.6 p.389 的 ADC_SMPR：SMP1[2:0]
 * bits 2:0、SMPSELx bits 26:8；取 SMP1=111 = **160.5 ADC 周期**最大档）③ **同步时钟改为
 * PCLK/2**（§15.12.5 p.387 的 CFGR2.CKMODE[1:0]：01=PCLK/2、10=PCLK/4、11=PCLK；CKMODE=11
 * 要求 PCLK 50% 占空且 APB 预分频旁路 ⇒ 取 /2 更稳）。
 * **电气上限（task-88，datasheet 已入库 `vendor/DS12766-ADC-electrical-p67-p71.pdf`）**：
 * DS12766 Rev 2（March 2020）Table 52 **p.67**：`fADC` 上限 **Range 1 = 35 MHz / Range 2 = 16 MHz**
 * （VDDA 2.0–3.6V；该表未直接给 Range 1/2 的 VDDA 分界，注 2 只规定 VDDA<2.4V 时必须
 * `SYSCFG_CFGR1.BOOSTEN=1`、VDDA≥2.4V 时必须关）。**p.68**：`tSTAB`（ADC power-up time）
 * **2 个转换周期**、`tCAL`（校准时间）**2.35 µs / 82 周期 @fADC=35MHz**、
 * **`tADCVREG_STUP`（电压调节器起振）max 20 µs**；tS 1.5–160.5 周期、tCONV=采样+12.5 周期。
 * **为什么 CKMODE 仍是 /2 而不是按 fADC 选**：G0 的 PCLK 频率没有事实（`chip.toml` 只有
 * `cpu_hz=64MHz` 上限；`drivers.h` 没有 `ZL_PCLK*`；没有 G070 板级包声明 `[clock]`）⇒ C 侧只知道
 * "PCLK/2"。按芯片上限 64MHz 算 ADCCLK=32MHz：Range 1（35MHz）✓、**Range 2（16MHz）✗**；
 * 该组合无编译期校验，上板前须按实际 PCLK 与 VDDA 复核（真板未验证 ✗）。
 * **`tADCVREG_STUP`（task-101/106）**：ADVREGEN=1 后、ADCAL 前等 max 20µs（RM0444 p.344 要求），
 * task-106 起用芯片包**真实** `zl_delay_us()`（SysTick VAL 基）——**不再依赖板级 `[clock]`**：
 * 无板级事实时按复位 HSI 频率换算，仍然"至少等够"（详见 drivers.h 与 SOURCE）。
 * **未做**：① 异步时钟源（CCIPR.ADCSEL 未动，保留同步模式）② VDDA<2.4V 时
 * `SYSCFG_CFGR1.BOOSTEN=1`（属 SYSCFG 不属 ADC 寄存器，未设）③ 校准因子回读/平均（p.346 可选）。
 * 校准因子/`tCAL` 上限 82 周期 ⇒ 轮询 EOCAL 已够，无需定长等待。
 * GPIO 模拟模式 MODER=11 出处：本包 SVD GPIO.MODER%（svd:8432-8456（Analog=3））。
 */
static int zl_g0_adc1_channel(uint8_t port, uint8_t bit) {
  switch (port) {
  case ZL_PORT_A:
    if (bit == 0u) return 0;
    if (bit == 1u) return 1;
    if (bit == 2u) return 2;
    if (bit == 3u) return 3;
    if (bit == 4u) return 4;
    if (bit == 5u) return 5;
    if (bit == 6u) return 6;
    if (bit == 7u) return 7;
    return -1;
  case ZL_PORT_B:
    if (bit == 0u) return 8;
    if (bit == 1u) return 9;
    if (bit == 2u) return 10;
    if (bit == 10u) return 11;
    if (bit == 11u) return 15;
    if (bit == 12u) return 16;
    return -1;
  case ZL_PORT_C:
    if (bit == 4u) return 17;
    if (bit == 5u) return 18;
    return -1;
  default:
    return -1;
  }
}

static uint8_t zl_g0_adc1_res_bits(uint8_t bits) {
  switch (bits) {
  case 12u: return 0u;
  case 10u: return 1u;
  case 8u:  return 2u;
  case 6u:  return 3u;
  default:  return 0xFFu;
  }
}

static void zl_g0_adc1_check(uint8_t port, uint8_t bit, uint8_t *want_bits) {
  uint8_t b = (*want_bits == 0u) ? 12u : *want_bits;
  if (zl_g0_adc1_channel(port, bit) < 0) {
    zl_panic("该引脚没有 ADC1 通道（本包 pinout.xml：PA0..PA7=IN0..IN7、PB0/PB1=IN8/IN9、PB2=IN10、PB10=IN11、PB11=IN15、PB12=IN16、PC4=IN17、PC5=IN18）");
  }
  if ((uint16_t)b > 12u) {
    zl_panic("ADC 分辨率超过硬件位数（STM32G0 ADC 最大 12 位；cgen 应先按 [adc] 事实拦住）");
  }
  if (zl_g0_adc1_res_bits(b) == 0xFFu) {
    zl_panic("ADC 分辨率只支持 12/10/8/6 位（CFGR1.RES 的 4 个枚举值；本驱动不做缩放/四舍五入）");
  }
  *want_bits = b;
}

/* 采样时间：SMP1[2:0]=111 = 160.5 ADC 周期（本芯片最大档；RM0444 §15.12.6 p.389：
 * 000=1.5 / 001=3.5 / 010=7.5 / 011=12.5 / 100=19.5 / 101=39.5 / 110=79.5 / 111=160.5）。
 * SMPSELx（bits 26:8）全清 ⇒ 各通道都用 SMP1。精度优先、转换变慢（tCONV = 采样 + 12.5，p.353）。*/
static void zl_g0_adc_smpr(zl_adc_t *a) {
  a->SMPR &= ~(0x7FFFFu << 8); /* SMPSELx[18:0]（p.389 bits 26:8）*/
  a->SMPR = (a->SMPR & ~0x7u) | 0x7u; /* SMP1=111（160.5 周期）*/
}

/* 校准（RM0444 §15.3.3 p.345-346）：条件 = ADVREGEN=1、ADEN=0、AUTOFF=0；置 ADCAL=1 后
 * 硬件完成校准并把 ADCAL 自清、同时置 EOCAL（ADC_ISR bit11，p.379）。ADCAL=ADC_CR bit31、
 * ADVREGEN=ADC_CR bit28（p.383）。
 * **时序（task-101/106）**：RM0444 p.344 要求 ADVREGEN 起振（tADCVREG_STUP，DS12766 p.68 max 20µs）
 * 后再校准/使能；ADVREGEN 写完后 `ZL_ADC_VREG_WAIT(a)` → `zl_delay_us(20)`（真实 µs 延时基）。
 * tCAL 上限 82 周期（p.68）⇒ 轮询 EOCAL 已够。*/
static void zl_g0_adc_calibrate(zl_adc_t *a) {
  uint32_t n;
  a->CR &= ~(1u << 0);  /* ADEN=0：校准要求（p.383 "only when the ADC is disabled"）*/
  a->CR |= (1u << 28);  /* ADVREGEN=1：电压调节器（p.383/p.344）*/
  ZL_ADC_VREG_WAIT(a);  /* task-106：zl_delay_us(20) 等 tADCVREG_STUP（DS12766 p.68）后再 ADCAL */
  a->CR |= (1u << 31);  /* ADCAL=1：开始校准（p.383）*/
  n = ZL_HW_TIMEOUT;
  while ((a->ISR & (1u << 11)) == 0u) { /* EOCAL：校准完成（p.379）*/
    if (--n == 0u) {
      zl_panic("ADC 校准未在超时内完成（等 EOCAL；tADCVREG_STUP 数值在 datasheet，本仓库未取到）");
    }
  }
}

void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous) {
  uint8_t res = resolution_bits;
  zl_adc_t *a = ZL_ADC;
  uint32_t n;
  zl_g0_adc1_check(port, bit, &res);
  gpio_clock_on(port);
  {
    __typeof__(*ZL_GPIOA) *g = port_of(port);
    uint32_t sh = (uint32_t)bit * 2u;
    g->MODER = (g->MODER & ~(3u << sh)) | (3u << sh); /* 11 = 模拟 */
  }
  ZL_RCC->APBENR2 |= ZL_RCC_APBENR2_ADC;

/* ══ SYSCFG_CFGR1.BOOSTEN：VDDA < 2.4V 的 I/O 模拟开关升压（task-114，2026-11-06）════════
 * 依据：G070 DS12766 Rev 2 **p.69** Table 52 注 2 / G431 DS12589 Rev 6 **p.120** Table 60 注 2 /
 * G474 DS12288 Rev 5 **p.141** Table 66 注 2 原文："I/O analog switch voltage booster must be
 * enabled (BOOSTEN = 1 in the SYSCFG_CFGR1) when VDDA < 2.4 V and disabled when VDDA >= 2.4 V"；
 * 寄存器位：SYSCFG_CFGR1 **bit 8 = BOOSTEN**（G0：RM0444 p.248 "Bit 8 BOOSTEN"；G4：RM0440 p.366
 * "bit 8 (BOOSTEN)" + Table 60 p.367；SYSCFG 时钟使能位见 registers.h 的 RCC.APBENR2.SYSCFG）。
 * **只有板级显式给 `-DZL_VDDA_MV` 时才动寄存器**：<2400 ⇒ 置 1；>=2400 ⇒ 清 0（保持 DS 要求）。
 * 无 VDDA 事实 ⇒ **一行代码都不生成**（默认路径产物逐字节不变），风险在 SOURCE 点名。
 * 若同时给了 `ZL_VDD_MV>=2400` 而 VDDA<2400：按 RM0440 Table 60 p.367 应设 ANASWVDD(bit9) 而不是
 * BOOSTEN —— 驱动未实现 ANASWVDD（未做 ✗）⇒ 编译期 `#error E8002` 点名。*/
#if defined(ZL_VDDA_MV)
#  if defined(ZL_VDD_MV) && (ZL_VDD_MV >= 2400) && (ZL_VDDA_MV < 2400)
#    error "E8002: VDD>=2.4V 且 VDDA<2.4V：按 RM0440 Table 60 p.367 应设 SYSCFG_CFGR1.ANASWVDD(bit9)，驱动未实现 ANASWVDD（未做 ✗）"
#  endif
  ZL_RCC->APBENR2 |= ZL_RCC_APBENR2_SYSCFG;
#  if (ZL_VDDA_MV) < 2400
  ZL_SYSCFG->CFGR1 |= (1u << 8); /* bit8 BOOSTEN=1：VDDA<2.4V（DS 注 2）*/
#  else
  ZL_SYSCFG->CFGR1 &= ~(1u << 8); /* bit8 BOOSTEN=0：VDDA>=2.4V（DS 注 2）*/
#  endif
#endif

  /* ① 校准（RM0444 §15.3.3 p.345-346）：必须在 ADEN=0 时做 */
  zl_g0_adc_calibrate(a);
  /* ② 时钟/分辨率/对齐/连续/通道/采样时间（都要求 ADEN=0：p.387/p.389 的写条件）*/
  a->CFGR2 = (a->CFGR2 & ~(3u << 30)) | (ZL_ADC_CKMODE_SEL << 30); /* CKMODE：有事实按 fADC 选，无事实 01=PCLK/2（RM0444 p.387）*/
  a->CFGR1 = (a->CFGR1 & ~(3u << 3)) | ((uint32_t)zl_g0_adc1_res_bits(res) << 3);
  a->CFGR1 &= ~(1u << 5); /* ALIGN=0 右对齐 */
  if (continuous != 0u) {
    a->CFGR1 |= (1u << 13);
  } else {
    a->CFGR1 &= ~(1u << 13);
  }
  a->CHSELR0 = (1u << zl_g0_adc1_channel(port, bit)); /* 单通道 */
  zl_g0_adc_smpr(a); /* 最大采样时间（RM0444 p.389）*/
  /* ③ 使能并等 ADRDY（RM0444 §15.3.4 p.347）*/
  a->CR |= (1u << 0); /* ADEN=1 */
  n = ZL_HW_TIMEOUT;
  while ((a->ISR & (1u << 0)) == 0u) { /* ADRDY */
    if (--n == 0u) {
      zl_panic("ADC 未在超时内就绪（等 ADRDY）");
    }
  }
  a->ISR = (1u << 11); /* 清 EOCAL（W1C，p.379；放在 ADRDY 之后，避免在假寄存器上清掉 ADRDY）*/
  if (continuous != 0u) {
    a->CR |= (1u << 2); /* ADSTART：启动第一轮 */
  }
}

uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits) {
  uint8_t res = resolution_bits;
  zl_adc_t *a = ZL_ADC;
  uint32_t n;
  uint32_t raw;
  zl_g0_adc1_check(port, bit, &res);
  if ((a->CFGR1 & (1u << 13)) == 0u) {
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

void zl_adc_init_pin(uint8_t port, uint8_t bit) { zl_adc_init_pin_ex(port, bit, 12u, 0u); }
uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit) { return zl_adc_read_pin_ex(port, bit, 12u); }
