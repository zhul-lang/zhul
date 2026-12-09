/* st/stm32f401ccu6 GPIO 驱动实现（**手写**）
 *
 * 编码来源：厂商参考手册里 GPIO 的 MODER / OTYPER / OSPEEDR / PUPDR / BSRR / IDR 各表
 *（寄存器名与位号由 registers.h 给出；这里只写"哪个字段填什么值"）。
 * 复位后 MODER 全 0 = 模拟模式，所以输出脚**必须**显式配成 01（通用输出）。
 */
#include "drivers.h"
/* ══ 多 ADC 同时采样（task-168）：本芯片**只有 ADC1** ⇒ 硬件上不存在 dual/triple 同步 ══ */
#if defined(ZL_ADC_SIMULTANEOUS)
#  error "E8002: STM32F401 只有 ADC1（单 ADC），不存在多 ADC 同时采样（未做 ✗）"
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

/* ══ ADC 时钟分频（task-91，2026-11-06）═══════════════════════════════════════════════════
 * 有板级时钟事实（`ZL_CLOCK_SYSCLK_HZ`，由板级 `[clock]` 经 `zl build` 注入）时：
 *   PCLK2 = SYSCLK / ZL_ADC_PCLK2_DIV（芯片级事实见 drivers.h），按
 *   `ADCPRE = ceil(PCLK2 / ZL_ADC_FADC_MAX_HZ)` 在 /2、/4、/6、/8 里取**最小满足**档
 *   （RM0368 §11.12.15 p.233 的 ADCPRE 编码：00=/2、01=/4、10=/6、11=/8）。
 * 无事实 ⇒ 保持 task-68/73 的 /8 保守值，**旧路径产物逐字节不变**。
 * 组合无解（连 /8 都超 fADC 上限）⇒ 编译期 `#error`（点名 E8002，不静默超频）。*/
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
#  if (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK2_DIV) <= (ZL_ADC_FADC_MAX_HZ * 2u)
#    define ZL_ADC_ADCPRE_SEL 0u /* 00: PCLK2/2 */
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK2_DIV) <= (ZL_ADC_FADC_MAX_HZ * 4u)
#    define ZL_ADC_ADCPRE_SEL 1u /* 01: PCLK2/4 */
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK2_DIV) <= (ZL_ADC_FADC_MAX_HZ * 6u)
#    define ZL_ADC_ADCPRE_SEL 2u /* 10: PCLK2/6 */
#  elif (ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK2_DIV) <= (ZL_ADC_FADC_MAX_HZ * 8u)
#    define ZL_ADC_ADCPRE_SEL 3u /* 11: PCLK2/8 */
#  else
#    error "E8002: ADC 时钟组合无解：PCLK2 最快分频（/8）仍超过 fADC 上限（DS9716 p.106：36MHz@VDDA>=2.4V / 18MHz@VDDA<2.4V）—— 降低 SYSCLK，或改用异步/外部 ADC 时钟"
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
  case ZL_PORT_H:
    return ZL_GPIOH;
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
  case ZL_PORT_H:
    ZL_RCC->AHB1ENR |= ZL_RCC_AHB1EN_GPIOH;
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
 *
 * 语义与已支持 ADC 的芯片一致（见 `crates/zl-rt/runtime/zl_rt.h` 的 `_ex` 契约）：
 *   · `resolution_bits == 0` 或 == 硬件满分辨率(12) ⇒ 满分辨率；
 *   · N < 12 ⇒ 读回原始码右移 (12-N)（只取高位，**不缩放**）；
 *   · N > 12 ⇒ `zl_panic`；N 不在 `CR1.RES` 枚举支持的档位（12/10/8/6）⇒ `zl_panic`（不四舍五入）。
 *   · `continuous != 0` ⇒ 写 `CR2.CONT` 并 `SWSTART` 启动第一轮；`read` 只等 `EOC`、读 `DR`
 *     （最新一次），不再重新触发；`continuous == 0` ⇒ 每次读重新 `SWSTART`。
 *
 * **出处**（本包 `vendor/stm32f401.svd`，逐条行号见 SOURCE「## ADC 驱动（2026-11-03）」）：
 *   `SR.EOC`（svd:261）、`CR1.RES`（svd:352，枚举 TwelveBit=0/TenBit=1/EightBit=2/SixBit=3）、
 *   `CR2.ALIGN`（svd:863）、`CR2.CONT`（svd:942）、`CR2.ADON`（svd:961）、
 *   `CR2.SWSTART`（svd:616）、`SQR1.L`（svd:1150）、`SQR3.SQ1`（svd:1212）、
 *   `DR.DATA[15:0]`（svd:1287）、`RCC.APB2ENR.ADC1EN`（svd:7358）。
 * **精度项（task-68/task-73/task-88，2026-11-03/06）**：`ADC_Common.CCR.ADCPRE=11 ⇒ PCLK2/8`
 * （RM0368 §11.12.15 p.233 ADCPRE[1:0]：00=/2、01=/4、10=/6、11=/8）+ 所选通道 `SMP=111`
 * （480 周期最大档，RM0368 §11.5 p.215 + §11.12.4 p.227 的 SMP 编码）。
 * **电气上限（task-88，datasheet 已入库 `vendor/DS9716-ADC-electrical-p106-p110.pdf`）**：
 * DS9716（DocID024738 Rev 4，May 2014）Table「ADC characteristics」**p.106**：
 * `fADC` 上限 **36 MHz**（VDDA 2.4–3.6 V，typ 30）/ **18 MHz**（VDDA 1.7–2.4 V，typ 15）；
 * **tSTAB（power-up time）typ 2 / max 3 µs**（p.107）。F4 **没有 tADCVREG_STUP**（该 DS 全文
 * 检索 0 命中；与"F4 无 ADCAL"一致，ADC 没有内部稳压器）。
 * **为什么仍是 /8 而不是"保证 ≤fADC 的最快分频"**：芯片包与板级包都没有 **PCLK2 频率事实**
 * （`chip.toml` 只有 `cpu_hz`/`max_sysclk_hz`；`drivers.h` 没有 `ZL_PCLK2_HZ`；没有 F401 板级包
 * 声明 `[clock]`）⇒ C 侧拿不到 fPCLK2，无法在编译期选分频。保守 /8 在 SYSCLK ≤84 MHz 时
 * ADCCLK ≤10.5 MHz，**连 VDDA <2.4 V 的 18 MHz 上限都满足**。等有板级 PCLK2 事实后再改成
 * "选满足 fADC(max) 的最快 /2、/4、/6、/8"（数据已在 SOURCE）。
 * **不做校准**：RM0368 全文（835 页）检索 `ADCAL` **0 命中** ⇒ F4 的 ADC 没有软件校准寄存器
 * （与 RM0090/RM0383 一致）。**真板未验证 ✗**（宿主机夹具只证明寄存器序列，不是硅上精度/时钟）。
 * GPIO 模拟模式 = MODER 的 11：F4 SVD 的 GPIO.MODER **没有枚举**，
 * 该编码依据同 IP 的其它 ST SVD（G0/G4/H7 明写 Analog=3，见各自 SOURCE）与本包 `registers.c`
 * 文件头的「编码来源：厂商参考手册 GPIO 的 MODER 各表」⇒ **次级证据**。
 */
static int zl_f4_adc1_channel(uint8_t port, uint8_t bit) {
  switch (port) {
  case ZL_PORT_A:
    if (bit <= 7u) return (int)bit; /* PA0..PA7 = ADC1_IN0..IN7 */
    return -1;
  case ZL_PORT_B:
    if (bit <= 1u) return 8 + (int)bit; /* PB0/PB1 = ADC1_IN8/IN9 */
    return -1;
  default:
    return -1;
  }
}

/* CRx.RES 的枚举 → 位（SVD 枚举：TwelveBit=0 / TenBit=1 / EightBit=2 / SixBit=3）。 */
static uint8_t zl_f4_adc1_res_bits(uint8_t bits) {
  switch (bits) {
  case 12u: return 0u;
  case 10u: return 1u;
  case 8u:  return 2u;
  case 6u:  return 3u;
  default:  return 0xFFu;
  }
}


/* 采样时间：SMP[2:0]=111 = 最大档（本包 F401 自己的手册 RM0368 §11.5 p.215 +
 * §11.12.4 p.227；同一 ADC IP 在 RM0090 §13.5 p.395 + SMPR1/2 位定义 p.418-419 也是这套编码：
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

static void zl_f4_adc1_check(uint8_t port, uint8_t bit, uint8_t *want_bits) {
  int ch = zl_f4_adc1_channel(port, bit);
  uint8_t b = (*want_bits == 0u) ? 12u : *want_bits;
  if (ch < 0) {
    zl_panic("该引脚没有 ADC1 通道（本包 pinout.xml：PA0..PA7=IN0..IN7、PB0/PB1=IN8/IN9）");
  }
  if ((uint16_t)b > 12u) {
    zl_panic("ADC 分辨率超过硬件位数（STM32F4 ADC 最大 12 位；cgen 应先按 [adc] 事实拦住）");
  }
  if (zl_f4_adc1_res_bits(b) == 0xFFu) {
    zl_panic("ADC 分辨率只支持 12/10/8/6 位（CR1.RES 的 4 个枚举值；本驱动不做缩放/四舍五入）");
  }
  *want_bits = b;
}

void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous) {
  uint8_t res = resolution_bits;
  zl_adc1_t *a = ZL_ADC1;
  zl_f4_adc1_check(port, bit, &res);
  gpio_clock_on(port);
  {
    __typeof__(*ZL_GPIOA) *g = port_of(port);
    uint32_t sh = (uint32_t)bit * 2u;
    g->MODER = (g->MODER & ~(3u << sh)) | (3u << sh); /* 11 = 模拟 */
  }
  ZL_RCC->APB2ENR |= ZL_RCC_APB2EN_ADC1;
  /* ADCCLK 预分频：ADC_CCR.ADCPRE[1:0]=11 ⇒ PCLK2/8（RM0368 §11.12.15 p.233：只能 /2,/4,/6,/8）。
   * 上限：DS9716 p.106 `fADC` max 36MHz（VDDA 2.4–3.6V）/18MHz（VDDA 1.7–2.4V）。
   * **没有 PCLK2 频率事实**（芯片包/板级包都没有）⇒ 不能自动选"≤fADC 的最快分频"，取 /8 保守：
   * SYSCLK≤84MHz ⇒ ADCCLK≤10.5MHz，即使 VDDA<2.4V 也满足 18MHz 上限（详见 SOURCE「ADC datasheet 电气特性」）。*/
  ZL_ADC_Common->CCR = (ZL_ADC_Common->CCR & ~(3u << 16)) | (ZL_ADC_ADCPRE_SEL << 16);
  a->CR1 = (a->CR1 & ~(3u << 24)) | ((uint32_t)zl_f4_adc1_res_bits(res) << 24);
  a->CR2 = (a->CR2 & ~(1u << 11)); /* ALIGN = 0：右对齐（SVD 枚举 Right=0，复位默认）*/
  if (continuous != 0u) {
    a->CR2 |= (1u << 1); /* CONT */
  } else {
    a->CR2 &= ~(1u << 1); /* 单次：把 CONT 关掉（同一个脚从连续切回时）*/
  }
  a->SQR1 = a->SQR1 & ~(0xFu << 20); /* L = 0 ⇒ 规则序列长度 1 */
  {
    int ch = zl_f4_adc1_channel(port, bit);
    a->SQR3 = (a->SQR3 & ~0x1Fu) | (uint32_t)ch;
    zl_f4_adc_smpr(a, (uint8_t)ch); /* 最大采样时间（见上）*/
  }
  a->CR2 |= (1u << 0); /* ADON */
  if (continuous != 0u) {
    a->CR2 |= (1u << 30); /* SWSTART：连续模式下启动第一轮，之后硬件自己转 */
  }
}

uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits) {
  uint8_t res = resolution_bits;
  zl_adc1_t *a = ZL_ADC1;
  uint32_t n;
  uint32_t raw;
  zl_f4_adc1_check(port, bit, &res);
  if ((a->CR2 & (1u << 1)) == 0u) {
    a->CR2 |= (1u << 30); /* 单次：每次读重新启动一次转换 */
  }
  n = ZL_HW_TIMEOUT;
  while ((a->SR & (1u << 1)) == 0u) { /* EOC */
    if (--n == 0u) {
      zl_panic("ADC 转换未在超时内完成（未做校准/时钟配置，时序未取证）");
    }
  }
  raw = a->DR & 0xFFFFu; /* DR.DATA[15:0]；12 位右对齐 ⇒ 高 4 位为 0 */
  return (uint16_t)(raw >> (12u - res));
}

/* 老接口（cgen 默认路径 = 满分辨率 + 单次）：与上面同一份实现，逐字保留语义。 */
void zl_adc_init_pin(uint8_t port, uint8_t bit) {
  zl_adc_init_pin_ex(port, bit, 12u, 0u);
}

uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit) {
  return zl_adc_read_pin_ex(port, bit, 12u);
}
