/* zl_rt_bare.c —— 真机档运行时（STM32F103C8T6 / Cortex-M3）。
 *
 * 与宿主档同一套 `zl_*` 接口（zl_rt.h），差别：
 *   - 节拍来自 SysTick 中断（1ms），不是主循环计数；
 *   - 无 stdio：状态摘要与事件模拟都不存在；
 *   - 外设访问走寄存器（芯片/板级包提供绑定，见 P1n）。
 */
#include "zl_rt.h"

/* 调试打印的**唯一实现**（拼接 / 定宽十六进制 / 行缓冲 / 有界超时 / 丢弃计数）。
 * 两个档位原语在 `zl_rt.h` 里已声明、在本文件后面定义（`zl_dbg_sink_ready` / `_write`）。 */
#include "zl_rt_dbg.h"

/* 有芯片包时把它的 `drivers.h` 引进来 —— 这是 spec/packages.md §4.3 接管机制的**必需环节**：
 * 芯片包在自己的 drivers.h 里 `#define ZL_CHIP_OWNS_TICK / _IRQ / _RESET` 来接管对应挂钩。
 * 没有这一步，那几个 `#ifndef` 永远为真，芯片包一实现就**重复定义**、链接期报错。
 * 用 `__has_include` 是为了在没有芯片包（宿主档 / 纯内核目标）时也能编过。 */
#if defined(__has_include)
#if __has_include("drivers.h")
#include "drivers.h"
#endif
/* 中断号来自芯片包（`zl svd` 生成）：生成代码发 `zl_rt_register_irq(ZL_IRQ_USART1, …)`
 * 用的是**芯片号**，芯片包的向量表/陷阱入口也按同一个号分发 —— 这里把表也放进来，
 * 是为了让"这个芯片报了哪些中断号"在运行时可见（诊断/断言用得到），
 * 登记本身不再按号开数组（见下面的 `irq_regs`：小表 + 线性查找，省 RAM）。 */
#if __has_include("interrupts.h")
#include "interrupts.h"
#endif
#endif

/* ── 编译器的运行时助手：大块零初始化 / 拷贝 ───────────────────────────────
 *
 * 真机档是 `-nostdlib`：clang 会把"局部大数组的零初始化"lower 成
 * `__aeabi_memclr`（4/8 字节对齐时是 `__aeabi_memclr4/8`），这是 AAPCS 的
 * 编译器运行时接口，不是 C 库。运行时以前**没有**提供它们 ⇒ 任何超过约 16 字节的
 * 零初始化局部数组（WS2812 的一帧就是 9n 字节）都会在链接期报
 * `undefined symbol: __aeabi_memclr`（真机档才暴露，宿主档有 libc）。
 *
 * 同一个家族的 **`__aeabi_memcpy`** 也会被 `-O0` 的 clang 生成（4/8 字节对齐时是
 * `__aeabi_memcpy4/8`）：典型触发是**用字符串字面量直接初始化一个局部数组**——
 * 生成的 C 里是 `((u8[19]){ … })` 这样的复合字面量，`-O0` 不折叠，而是从
 * `.rodata` 逐字节拷过去。`espressif/esp8266ex` 的 `at_tcp_connect` 就因此
 * 在 debug 档链接失败 `undefined symbol: __aeabi_memcpy`（release 的 -O2 把这次
 * 拷贝消掉了，所以只有真机档的 debug 构建才暴露）。它同样只由编译器生成，
 * 语义就是 memcpy(dst, src, n)。
 *
 * 这里给最小的逐字节实现（**按 AAPCS 的签名**：`void (void *, const void *, unsigned)`）。
 * 不引 libc、不分配、不做对齐假设（未对齐也能跑，只是慢一点）；`memcpy` 的源与
 * 目的本来就不许重叠，这里不额外做 memmove 的处理。 */
void __aeabi_memclr(void *dst, unsigned n) {
  unsigned char *d = (unsigned char *)dst;
  while (n-- != 0u) {
    *d++ = 0u;
  }
}
void __aeabi_memclr4(void *dst, unsigned n) { __aeabi_memclr(dst, n); }
void __aeabi_memclr8(void *dst, unsigned n) { __aeabi_memclr(dst, n); }

void __aeabi_memcpy(void *dst, const void *src, unsigned n) {
  unsigned char *d = (unsigned char *)dst;
  const unsigned char *s = (const unsigned char *)src;
  while (n-- != 0u) {
    *d++ = *s++;
  }
}
void __aeabi_memcpy4(void *dst, const void *src, unsigned n) {
  __aeabi_memcpy(dst, src, n);
}
void __aeabi_memcpy8(void *dst, const void *src, unsigned n) {
  __aeabi_memcpy(dst, src, n);
}

/* `memset` 也是同一类编译器运行时助手：`-O2` 会把"逐字节清零/填充"的循环
 * 识别成 `memset`（GD32VF103 的 `zl_uart_take_line` 在 release 档就触发了
 * `undefined symbol: memset`）。签名按 C 标准；`__aeabi_memset` 是 AAPCS 的
 * `(dst, n, c)` 参数序，别写成 `(dst, c, n)`。 */
void *memset(void *dst, int c, unsigned n) {
  /* `volatile` 是为了**不让 clang 把这层循环再识别成 `memset` 调用自己**：
   * 真机档 -O2 下曾经把定义整条消掉、链接期只剩 `undefined symbol: memset`。
   * 代价只是这层逐字节写不做向量化——它本来就只用于清零/填充。 */
  volatile unsigned char *d = (volatile unsigned char *)dst;
  while (n-- != 0u) {
    *d++ = (unsigned char)c;
  }
  return dst;
}
void __aeabi_memset(void *dst, unsigned n, int c) { (void)memset(dst, c, n); }
void __aeabi_memset4(void *dst, unsigned n, int c) { (void)memset(dst, c, n); }
void __aeabi_memset8(void *dst, unsigned n, int c) { (void)memset(dst, c, n); }

/* 节拍计数器：**`volatile` 不是可选项** —— 它由 SysTick 中断异步改写，主循环按
 * "变了没有"轮询它。少了 `volatile`，优化器会把主循环里的读折叠成常量，
 * `every …` 的任务只跑上电第一轮（原因与实测见 zl_rt.h 上的说明、docs/15 S32）。 */
volatile u32 zl_tick_ms = 0;

/* ── SysTick（1ms） ── */
#define ZL_SYSTICK_CTRL (*(volatile u32 *)0xE000E010u)
#define ZL_SYSTICK_LOAD (*(volatile u32 *)0xE000E014u)
#define ZL_SYSTICK_VAL (*(volatile u32 *)0xE000E018u)

/* 主频：优先用板级包声明的时钟（`zl build` 生成宏），否则退回默认 72MHz */
#ifndef ZL_CLOCK_SYSCLK_HZ
#define ZL_CLOCK_SYSCLK_HZ 72000000u
#endif

/* ── RCC（STM32F103，RM0008 §7） ── */
#define ZL_RCC_CR (*(volatile u32 *)0x40021000u)
#define ZL_RCC_CFGR (*(volatile u32 *)0x40021004u)
#define ZL_FLASH_ACR (*(volatile u32 *)0x40022000u)

#define ZL_RCC_CR_HSION (1u << 0)
#define ZL_RCC_CR_HSIRDY (1u << 1)
#define ZL_RCC_CR_HSEON (1u << 16)
#define ZL_RCC_CR_HSERDY (1u << 17)
#define ZL_RCC_CR_PLLON (1u << 24)
#define ZL_RCC_CR_PLLRDY (1u << 25)
#define ZL_RCC_CFGR_SW_PLL (0x2u << 0)
#define ZL_RCC_CFGR_SW_HSE (0x1u << 0)
#define ZL_RCC_CFGR_SWS_MASK (0x3u << 2)
#define ZL_RCC_CFGR_SWS_PLL (0x2u << 2)
#define ZL_RCC_CFGR_SWS_HSE (0x1u << 2)
#define ZL_RCC_CFGR_PLLSRC_HSE (1u << 16) /* PLL 源 = HSE */

#ifndef ZL_CHIP_OWNS_CLOCK
#ifdef ZL_CLOCK_HSE_HZ
#if defined(__arm__) || defined(__thumb__)
static bool wait_set(volatile u32 *reg, u32 mask) {
  u32 n = ZL_HW_TIMEOUT;
  while (((*reg) & mask) == 0u) {
    if (--n == 0u) {
      return false;
    }
  }
  return true;
}
#endif
#endif

/* 由板级包数据驱动的时钟初始化：HSE × PLL → SYSCLK，并设置 Flash 等待周期与总线分频。
 * 失败（晶振不起振/PLL 未锁定）→ 停机（启动阶段无可用时钟，不能继续跑）。
 *
 * `noinline` 是给 LTO 用的：构建期要确认「时钟初始化真的编出了代码」
 * （见 E8001 那条诊断，它按 `.text.zl_clock_init` 这个节判断）。LTO 把它内联掉之后
 * 节就没了，校验会分不清「被优化掉」与「没编进去」。这个函数只在启动时调用一次，
 * 不内联没有任何运行时代价，换来的是那条校验在整个 LTO 下依然成立。
 *
 * 芯片包可 `#define ZL_CHIP_OWNS_CLOCK` 接管它（那时由芯片包提供整个 `zl_clock_init`）。 */
__attribute__((noinline))
void zl_clock_init(void) {
#ifndef ZL_CLOCK_HSE_HZ
  return; /* 没有板级时钟声明：保持复位后的 HSI 8MHz */
#elif defined(__arm__) || defined(__thumb__)

  ZL_FLASH_ACR = (ZL_FLASH_ACR & ~0x7u) | (ZL_CLOCK_FLASH_LATENCY & 0x7u);
  /* APB1 最高 36MHz → 2 分频；APB2 与 AHB 同频 */
  ZL_RCC_CFGR = (ZL_RCC_CFGR & ~(0x7u << 8)) | (0x4u << 8);
  /* 使能 HSE */
  ZL_RCC_CR |= ZL_RCC_CR_HSEON;
  if (!wait_set(&ZL_RCC_CR, ZL_RCC_CR_HSERDY)) {
    zl_panic("HSE 未起振");
  }
#if ZL_CLOCK_PLL_MUL <= 1
  /* **HSE 直连**（`ZL_CLOCK_PLL_MUL == 1`）：不过 PLL，SYSCLK = HSE。
   * 以前 `[clock]` 只收 ×2…×16，于是"HSE 直接当主频"的板子根本表达不出来
   * （CH32V003 的评估板就是这种接法；Arm 板也有 8MHz 晶振直跑的）。 */
  ZL_RCC_CFGR = (ZL_RCC_CFGR & ~0x3u) | ZL_RCC_CFGR_SW_HSE;
  {
    u32 n = ZL_HW_TIMEOUT;
    while (((ZL_RCC_CFGR & ZL_RCC_CFGR_SWS_MASK) != ZL_RCC_CFGR_SWS_HSE) && n > 0u) {
      n--;
    }
    if (n == 0u) {
      zl_panic("SYSCLK 切换失败（HSE 直连）");
    }
  }
#else
  /* PLL：源 HSE、倍频 ZL_CLOCK_PLL_MUL */
  ZL_RCC_CFGR = (ZL_RCC_CFGR & ~(0xFu << 18)) | (((ZL_CLOCK_PLL_MUL - 2u) & 0xFu) << 18);
  ZL_RCC_CFGR |= ZL_RCC_CFGR_PLLSRC_HSE;
  ZL_RCC_CR |= ZL_RCC_CR_PLLON;
  if (!wait_set(&ZL_RCC_CR, ZL_RCC_CR_PLLRDY)) {
    zl_panic("PLL 未锁定");
  }
  /* 切换 SYSCLK 到 PLL */
  ZL_RCC_CFGR = (ZL_RCC_CFGR & ~0x3u) | ZL_RCC_CFGR_SW_PLL;
  {
    u32 n = ZL_HW_TIMEOUT;
    while (((ZL_RCC_CFGR & ZL_RCC_CFGR_SWS_MASK) != ZL_RCC_CFGR_SWS_PLL) && n > 0u) {
      n--;
    }
    if (n == 0u) {
      zl_panic("SYSCLK 切换失败");
    }
  }
#endif
#else
  /* 非 Arm（RISC-V 等）：时钟树**不是** STM32F1 那套 RCC —— 上面那段照搬过来只会
   * 把别的芯片的寄存器写坏（那正是"能编过、上电就挂"的来源）。所以这一支只转发给
   * 芯片包；没实现就是链接期缺 `zl_chip_clock_init`（点名，不静默）。 */
  zl_chip_clock_init();
#endif
}
#endif /* ZL_CHIP_OWNS_CLOCK */

/* ── 芯片挂钩的 **Arm 默认实现**（spec/packages.md §4.3）─────────────────────────
 *
 * 运行时只调用 `zl_chip_*`，不认识任何具体定时器。芯片包在自己的 `drivers.h` 里
 * `#define ZL_CHIP_OWNS_TICK 1`（以及 `…_OWNS_IRQ` / `…_OWNS_RESET` / `…_OWNS_CLOCK`）
 * 来**接管**这几项 —— 那时这些函数不由本文件提供，改由芯片包实现（例如 ESP32-C3 用
 * SYSTIMER、CH32V003 用厂商定时器）。缺了会在**链接期**报出缺哪个符号，不会静默退化。
 */
#ifndef ZL_CHIP_OWNS_IRQ
/* `cpsid i`/`cpsie i` 是 **Arm** 的指令：非 Arm（RISC-V）目标上照搬会**编不过**
 *（clang：「unrecognized instruction mnemonic」，实测），而运行时文件是在**没有芯片包**的
 * 情况下也会被编译的（`zl_rt_bare.c` 总是编）。所以这里按架构分开：
 * - Arm：不声明接管时给这条默认实现；
 * - 非 Arm：**不给**默认实现，要求芯片包 `#define ZL_CHIP_OWNS_IRQ 1` 并自己写
 *   （内置的三颗 RISC-V 芯片都这么做了：`csrci/csrsi mstatus, 8`）。缺了就是**链接期**
 *   点名缺 `zl_chip_irq_enable`，不会静默产出一条目标根本不认识的指令。 */
#if defined(__arm__)
void zl_chip_irq_disable(void) { __asm__ volatile("cpsid i" ::: "memory"); }
void zl_chip_irq_enable(void) { __asm__ volatile("cpsie i" ::: "memory"); }
#endif
#endif

/* 中断控制器侧的**使能**（`zl_rt_register_irq` 会调用它）。
 *
 * 与上面那组"接管声明"同一个约定：Arm 上这条有唯一写法（`NVIC_ISERn`，PM0214 §4.4.5），
 * 所以没声明接管时由运行时给默认实现；非 Arm（PFIC / 中断矩阵）**必须**由芯片包实现
 * —— 缺了就是链接期点名缺 `zl_chip_irq_route_enable`。 */
#ifndef ZL_CHIP_OWNS_IRQ
#if defined(__arm__)
void zl_chip_irq_route_enable(int idx) {
  if (idx >= 0 && idx < 496) {
    /* ISER0..ISER15：每 32 条一个寄存器，写 1 使能（写 0 无效，所以不必读改写） */
    *((volatile u32 *)(0xE000E100u + 4u * ((u32)idx >> 5))) = 1u << ((u32)idx & 31u);
  }
}
#endif
#endif

#ifndef ZL_CHIP_OWNS_RESET
/* 同一条道理：`0xE000ED0C` 是 Arm 的 AIRCR。非 Arm 目标必须由芯片包接管。 */
#if defined(__arm__)
void zl_chip_reset(void) { *((volatile u32 *)0xE000ED0Cu) = 0x05FA0004u; }
#endif
#endif

#ifndef ZL_CHIP_OWNS_TICK
/* **这一份是 Arm 专属的**：`0xE000E010` 是 Arm 的 SysTick。
 *
 * 以前这里没有架构门禁，于是"非 Arm 芯片包忘了接管节拍"会被静默接受：`zl build` 全绿，
 * 产物里却写着 Arm 的 SysTick 地址（GD32VF103 上就是往一片没映射的地址写）—— 编得过、上板错。
 * 现在非 Arm **不给**默认实现：缺 `zl_chip_tick_init` 就是**构建期点名**
 * （`zl build` 的符号检查报 `E8001` 缺 `zl_chip_tick_init`），与 trap / IRQ / RESET 同一套约定。 */
#if defined(__arm__)
void zl_systick_init(u32 hz) {
  ZL_SYSTICK_LOAD = (ZL_CLOCK_SYSCLK_HZ / hz) - 1u;
  ZL_SYSTICK_VAL = 0u;
  ZL_SYSTICK_CTRL = 0x7u; /* 内核时钟 + 中断 + 使能 */
}

/* SysTick 中断：只推进节拍（docs/04：tick 中断里只做时基） */
void SysTick_Handler(void) { zl_tick_isr(); }

uint32_t zl_chip_tick_ms(void) { return zl_tick_ms; }
void zl_chip_tick_init(uint32_t hz) { zl_systick_init(hz); }
#endif
#endif /* ZL_CHIP_OWNS_TICK */

/* 节拍中断的**必需入口**（spec/packages.md §4.3：挂钩实现里必须调用 `zl_tick_isr()`）。
 *
 * 它在 `#ifndef ZL_CHIP_OWNS_TICK` **之外**：芯片包接管的只是"谁提供 SysTick/定时器"，
 * 而"一拍是什么"属于运行时 —— 两边各写一份 `zl_tick_ms++` 才是真的两处实现。 */
void zl_tick_isr(void) { zl_tick_ms++; }

u32 zl_now(void) { return zl_tick_ms; }

/* ── 静态缓冲的容量：按**芯片包声明的 RAM 与引脚数**缩放（docs/07 §6、docs/17 §21.4）──
 *
 * 这里原来是写死的 `#define ZL_MAX_PERIPH_BARE 32`：GPIO 记账 4 × 32 × 4 = 512 B、
 * `uart_buf[32][32]` = 1024 B，加上其余约 300 B 一共 **1844 B**。20 KB RAM 的 F103 上
 * 只占 9%，而 **2 KB SRAM 的 CH32V003** 上剩不到 200 B —— 一个"只调用驱动包一个函数"的
 * 工程被算成「静态 1868 + 栈上界 321 > 2048」，构建期误报 `E9120`（真实镜像能烧）。
 *
 * 容量从这里取，**优先顺序**（`#ifndef` 保证先定义者赢）：
 *   ① 芯片包的 `drivers.h`（它在文件顶部就被包含了）自己 `#define ZL_GPIO_TRACK_MAX` /
 *      `ZL_UART_BUF_COUNT` —— 特殊芯片想手工定档时用这条；
 *   ② `zl build` 写进构建目录的 `zl_chip_budget.h`（**默认路径**）：它按芯片包
 *      `chip.toml` 的 `ram_len` 与 `[pin.*]` 条数、以及本程序的外设句柄数算出来
 *      （规则与理由见 `crates/zl-rt/src/lib.rs` 的 `RuntimeBudget`：RAM > 4 KB 保持
 *      32 通道 / 1024+512 B 的历史值，**大 RAM 芯片一个字节都不缩**；小 RAM 芯片按
 *      `min(32, max(引脚数, 句柄数) + 2)`）；
 *   ③ 两者都没有（宿主夹具、单元测试、没有芯片包的纯内核目标）⇒ 32 通道的历史默认值。
 *
 * `ZL_UART_BUF_COUNT` 与 `ZL_GPIO_TRACK_MAX` **都按句柄号索引**，所以它们必须 ≥ 句柄数
 * （`zl build` 用实际句柄数兜底）；不按"程序里用了几个串口"缩 `uart_buf` —— 那会越界写。 */
#if defined(__has_include)
#if __has_include("zl_chip_budget.h")
#include "zl_chip_budget.h"
#endif
#endif
#ifndef ZL_GPIO_TRACK_MAX
#define ZL_GPIO_TRACK_MAX 32
#endif
#ifndef ZL_UART_BUF_COUNT
#define ZL_UART_BUF_COUNT ZL_GPIO_TRACK_MAX
#endif
/* 旧名字保留（本文件里的边界检查读它）：语义就是"一句柄一通道"。 */
#define ZL_MAX_PERIPH_BARE ZL_GPIO_TRACK_MAX
/* UART 的行缓冲按**自己的通道数**开：句柄号 ≥ 它时 uart_* 一律按越界停机（不越界写）。
 * 行缓冲与 GPIO 记账都是**按句柄号索引**的，所以 UART 那份不许比 GPIO 那份小 ——
 * 小了就有"句柄存在、行缓冲没有"的静默漏收。这条在编译期拦（不是运行期）。 */
#define ZL_UART_BUF_MAX ZL_UART_BUF_COUNT
#if ZL_UART_BUF_COUNT < ZL_GPIO_TRACK_MAX
#error "ZL_UART_BUF_COUNT 必须 >= ZL_GPIO_TRACK_MAX（UART 行缓冲按句柄号索引，见 zl_rt_bare.c 的预算段）"
#endif
static volatile u32 gpio_last[ZL_MAX_PERIPH_BARE];
static volatile u32 gpio_writes[ZL_MAX_PERIPH_BARE];
static volatile u32 gpio_transitions[ZL_MAX_PERIPH_BARE];
static volatile u32 pwm_last[ZL_MAX_PERIPH_BARE];

static void (*zl_gpio_hook)(int, bool) = NULL;

void zl_rt_set_gpio_hook(void (*fn)(int, bool)) { zl_gpio_hook = fn; }

void zl_gpio_set(int h, bool v) {
  if (h < 0 || h >= ZL_MAX_PERIPH_BARE)
    zl_panic("gpio 句柄越界");
  if (gpio_writes[h] > 0 && gpio_last[h] != (v ? 1u : 0u))
    gpio_transitions[h]++;
  if (gpio_writes[h] == 0 && v)
    gpio_transitions[h]++;
  gpio_last[h] = v ? 1u : 0u;
  gpio_writes[h]++;
  if (zl_gpio_hook != NULL) {
    zl_gpio_hook(h, v); /* 真机档：写芯片寄存器（极性由引脚描述符决定） */
  }
}

bool zl_gpio_last_write(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH_BARE) ? gpio_last[h] != 0u : false;
}

/* ── 读引脚：**不是** `zl_gpio_last_write`（docs/15 S28）──
 *
 * `is_high()` / `is_low()` 以前落到"上次写入值"，而输入脚从不写 ⇒ `is_low()` 恒真、
 * `is_high()` 恒假 —— 读到的值与接线无关，却看起来一切正常。现在要求下层提供真实读：
 * 生成代码装读钩子（`zl_rt_set_gpio_read_hook`）→ 芯片包的 `zl_gpio_read_pin(port,bit)`
 * 读输入数据寄存器（STM32 是 `IDR`）。**没有读钩子就点名停机**，
 * 绝不退回"上次写入值"（那正是这个 bug 的形状）。 */
static bool (*zl_gpio_read_hook)(int) = NULL;

void zl_rt_set_gpio_read_hook(bool (*fn)(int)) { zl_gpio_read_hook = fn; }

bool zl_gpio_read(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH_BARE) {
    zl_panic("gpio 句柄越界");
  }
  if (zl_gpio_read_hook == NULL) {
    /* 真机档：没有芯片包/没有生成代码装钩子 ⇒ 点名（链接期本应已缺符号，这里是兜底） */
    zl_panic("gpio 读：没有装引脚下层驱动（芯片包缺 zl_gpio_read_pin）");
  }
  return zl_gpio_read_hook(h);
}

/* `Timer.Capture.capture_edge(timeout_us)`：**软件轮询**捕获（宿主档同一套逻辑，见
 * `zl_rt_host.c`；那边每次轮询把假时钟推 1µs）。
 *
 * 为什么是轮询而不是定时器输入捕获：语言层要的是"**测**脉宽"（DHT11/22 的位宽 26–28µs
 * vs 70µs、HC-SR04 的 ECHO 高电平 58µs/cm），而"哪个引脚接哪条 TIM 的哪个通道"是**芯片
 * 事实**（STM32F1 = TIM2_CH2/TIM3_CH1 的引脚复用表）。轮询只用两件已经有的东西：
 * `zl_gpio_read`（读 IDR）+ `zl_us_now`（µs 时基）⇒ 与芯片无关，不必为每颗芯片写一份
 * 输入捕获驱动。代价是**精度 = 轮询周期**（几个 µs 量级；真机上未验证）。
 *
 * 边界：`zl_us_now` 的 glue 由 cgen 生成（芯片包提供 `zl_chip_us_now`）；本函数只要被
 * 引用（`--gc-sections` 之前），那个 glue 就一定在 —— cgen 的判据里带了
 * "程序有没有调 `capture_edge`"，见 `zl_cgen` 的 `program_uses_method`。 */
u32 zl_timer_capture_edge(int h, u32 timeout_us) {
  bool level0 = zl_gpio_read(h);
  u32 start = zl_us_now();
  for (;;) {
    if (zl_us_since(start) >= timeout_us) {
      /* 返回值是**时刻**，没有能表达超时的值（0 也是合法时刻）⇒ 点名停机。 */
      zl_panic("Timer.Capture.capture_edge 超时：timeout_us 内没有电平变化"
               "（真机档是软件轮询：分辨率 = 轮询周期）");
    }
    if (zl_gpio_read(h) != level0) {
      return zl_us_now();
    }
  }
}

static void (*zl_pwm_hook)(int, u8) = NULL;

void zl_rt_set_pwm_hook(void (*fn)(int, u8)) { zl_pwm_hook = fn; }

void zl_pwm_set(int h, u8 percent) {
  if (h < 0 || h >= ZL_MAX_PERIPH_BARE)
    zl_panic("pwm 句柄越界");
  pwm_last[h] = percent;
  if (zl_pwm_hook != NULL) {
    zl_pwm_hook(h, percent); /* 真机档：写定时器比较寄存器 */
  }
}

u8 zl_pwm_last_percent(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH_BARE) ? (u8)pwm_last[h] : 0u;
}

static u16 (*zl_analog_hook)(int) = NULL;

void zl_rt_set_analog_hook(u16 (*fn)(int)) { zl_analog_hook = fn; }

zl_any zl_analog_read(int h) {
  if (zl_analog_hook != NULL) {
    return (zl_any){.tag = 0, .payload = (u64)zl_analog_hook(h)}; /* 读 ADC 数据寄存器 */
  }
  (void)h;
  return (zl_any){.tag = 1, .payload = 0}; /* 未接 ADC 时不假装有数据 */
}

u16 zl_any_u16(zl_any a) { return (u16)a.payload; }

/* ── 串口：行缓冲 + 芯片层钩子（真机档） ── */
static const zl_uart_hooks *uart_hooks[ZL_UART_BUF_MAX];
static u8 uart_buf[ZL_UART_BUF_MAX][ZL_UART_LINE_MAX];

/* 丢弃计数（`rx_dropped` / `tx_dropped`）：**饱和**到 65535 而不是回绕。
 * 声明放在 RX 环之前 —— `zl_uart_rx_isr` 在环满时要给它自增（同一个文件的定义顺序）。 */
#ifdef ZL_HAS_UART_DROPPED
static u16 uart_rx_drop[ZL_UART_BUF_MAX];
static u16 uart_tx_drop[ZL_UART_BUF_MAX];
#endif

/* ── 逐字节模式：RX 环形缓冲（只在 `-DZL_HAS_UART_RX_RING=1` 时存在）──
 *
 * 单生产者（USART 中断）＋单消费者（`zl_uart_read`，主上下文）：`head` 只由中断写、
 * `tail` 只由读方写，`u16` 访问在 32 位目标上是单条存储 ⇒ 不需要关中断。
 * 满时**丢新字节并计数**（饱和）——不静默，也不覆盖旧数据（覆盖会让回显错位）。 */
#ifdef ZL_HAS_UART_RX_RING
static u8 uart_rx_ring[ZL_UART_BUF_MAX][ZL_UART_RX_RING_MAX];
static volatile u16 uart_rx_head[ZL_UART_BUF_MAX];
static volatile u16 uart_rx_tail[ZL_UART_BUF_MAX];

/* 中断入口：把硬件里已有的字节搬到环里。**有界**（每句柄每次最多 64 B），
 * 且无论环满不满都要把硬件抽干 —— 否则 RBNE 一直置位，中断会反复进（活锁）。
 * 环满之后继续 `rx_byte`（读 DATA 会清 RBNE），只计数不保存。 */
void zl_uart_rx_isr(void) {
  int budget = 64;
  for (int h = 0; h < ZL_UART_BUF_MAX; h++) {
    const zl_uart_hooks *k = uart_hooks[h];
    if (k == 0 || k->rx_byte == 0) {
      continue;
    }
    for (;;) {
      int b = k->rx_byte(h);
      if (b < 0) {
        break;
      }
      if (budget > 0) {
        budget--;
      }
      u16 head = uart_rx_head[h];
      u16 next = (u16)((head + 1u) % ZL_UART_RX_RING_MAX);
      if (next == uart_rx_tail[h]) {
#ifdef ZL_HAS_UART_DROPPED
        if (uart_rx_drop[h] != 0xFFFFu) {
          uart_rx_drop[h]++; /* 环满：记一次丢弃（饱和），继续抽干硬件 */
        }
#endif
      } else {
        uart_rx_ring[h][head] = (u8)b;
        uart_rx_head[h] = next;
      }
      if (budget == 0) {
        break;
      }
    }
  }
}
#endif /* ZL_HAS_UART_RX_RING */
static u16 uart_len[ZL_UART_BUF_MAX];
static bool uart_line_ready[ZL_UART_BUF_MAX];
/* 丢弃计数（`rx_dropped` / `tx_dropped`）：**饱和**到 65535 而不是回绕 ——
 * 应用要的是"有没有丢"，不是精确到字节的统计；回绕会把"丢了 65536 次"读成 0。
 *
 * **只在程序真的读这两个计数时才编**（`zl build` 按 MIR 事实发 `-DZL_HAS_UART_DROPPED=1`，
 * 与 `ZL_HAS_DBG` 同一条规矩）：不用它们的程序连这 40~128 B 静态 RAM 都不该多占
 * （CH32V003 只有 2 KB），所以未打开宏时**数组、自增、取值函数一起不存在**。 */

void zl_rt_set_uart_hooks(int h, const zl_uart_hooks *hooks) {
  if (h >= 0 && h < ZL_UART_BUF_MAX) {
    uart_hooks[h] = hooks;
  }
}

void zl_uart_write(int h, const u8 *p, u32 n) {
  if (h < 0 || h >= ZL_UART_BUF_MAX) {
    zl_panic("uart 句柄越界");
  }
  const zl_uart_hooks *k = uart_hooks[h];
  if (k == 0 || k->tx_byte == 0) {
#ifdef ZL_HAS_UART_DROPPED
    /* 未接驱动：不假装发出去，但**计数**（饱和）—— 静默丢字节正是 H10 要消灭的 */
    u32 left = n;
    while (left > 0u && uart_tx_drop[h] != 0xFFFFu) {
      uart_tx_drop[h]++;
      left--;
    }
#endif
    return;
  }
  for (u32 i = 0; i < n; i++) {
    k->tx_byte(h, p[i]);
  }
}

zl_any zl_uart_take_line(int h, u8 *buf, u32 cap) {
  if (h < 0 || h >= ZL_UART_BUF_MAX || !uart_line_ready[h]) {
    return (zl_any){.tag = 1, .payload = 0}; /* Empty */
  }
  u16 len = uart_len[h];
  u16 n = (len < cap) ? len : (u16)cap;
  for (u16 i = 0; i < n; i++) {
    buf[i] = uart_buf[h][i];
  }
  uart_len[h] = 0;
  uart_line_ready[h] = false;
  return (zl_any){.tag = 0, .payload = (u64)n};
}

zl_any zl_uart_read(int h) {
  if (h < 0 || h >= ZL_UART_BUF_MAX) {
    return (zl_any){.tag = 1, .payload = 0};
  }
  const zl_uart_hooks *k = uart_hooks[h];
  if (k == 0 || k->rx_byte == 0) {
    return (zl_any){.tag = 1, .payload = 0};
  }
#ifdef ZL_HAS_UART_RX_RING
  /* **逐字节模式**：先取中断搬进环里的字节；环空再直接问硬件一次。
   * 为什么还要回落：中断使能之前（`zl_uart_rx_init_pin` 之前）或目标没有中断时，
   * 轮询读仍然得能拿到字节（与旧行为**完全一致**），不会因为"环是空的"就丢字节。 */
  {
    u16 tail = uart_rx_tail[h];
    if (tail != uart_rx_head[h]) {
      u8 b = uart_rx_ring[h][tail];
      uart_rx_tail[h] = (u16)((tail + 1u) % ZL_UART_RX_RING_MAX);
      return (zl_any){.tag = 0, .payload = (u64)b};
    }
  }
#endif
  int b = k->rx_byte(h);
  if (b < 0) {
    return (zl_any){.tag = 1, .payload = 0};
  }
  return (zl_any){.tag = 0, .payload = (u64)(u8)b};
}

u16 zl_uart_rx_len(int h) {
  return (h >= 0 && h < ZL_UART_BUF_MAX) ? uart_len[h] : 0u;
}

#ifdef ZL_HAS_UART_DROPPED
u32 zl_uart_rx_dropped(int h) {
  return (h >= 0 && h < ZL_UART_BUF_MAX) ? (u32)uart_rx_drop[h] : 0u;
}

u32 zl_uart_tx_dropped(int h) {
  return (h >= 0 && h < ZL_UART_BUF_MAX) ? (u32)uart_tx_drop[h] : 0u;
}
#endif

bool zl_uart_poll_rx_line(int h) {
  return (h >= 0 && h < ZL_UART_BUF_MAX) && uart_line_ready[h];
}

bool zl_uart_poll_rx_error(int h) {
  if (h < 0 || h >= ZL_UART_BUF_MAX) {
    return false;
  }
  const zl_uart_hooks *k = uart_hooks[h];
  if (k == 0 || k->error_bits == 0) {
    return false;
  }
  return k->error_bits(h) > 0;
}

void zl_uart_rx_errors(int h) {
  (void)h; /* 错误计数由 `rx_errors()` 的可选记录提供（P2） */
}

void zl_uart_clear_errors(int h) {
  /* 硬件错误位由"读 SR 再读 DR"清除——`zl_uart_rx_byte_pin` 每次读取都会完成这个序列，
   * 因此这里无需额外动作（保留接口以与宿主档一致）。 */
  (void)h;
}

bool zl_uart_poll_frame(int h) {
  /* 帧接收（Modbus 之类）尚未实现：明确返回 false，不假装有帧 */
  (void)h;
  return false;
}

bool zl_uart_poll_rx_full(int h) {
  return (h >= 0 && h < ZL_UART_BUF_MAX) && uart_len[h] >= ZL_UART_LINE_MAX;
}

bool zl_uart_poll_tx_empty(int h) {
  if (h < 0 || h >= ZL_UART_BUF_MAX) {
    return false;
  }
  const zl_uart_hooks *k = uart_hooks[h];
  return (k != 0 && k->tx_ready != 0 && k->tx_ready(h) != 0);
}

void zl_uart_set_baud(int h, u32 baud) {
  if (h < 0 || h >= ZL_UART_BUF_MAX) {
    return;
  }
  const zl_uart_hooks *k = uart_hooks[h];
  if (k != 0 && k->set_baud != 0) {
    k->set_baud(h, baud);
  }
}

/* 每个节拍把收到的字节收进行缓冲（真机档没有宿主的"时间驱动注入"）。
 *
 * **逐字节模式（`ZL_HAS_UART_RX_RING`）下这里是空操作**：字节归 USART 中断搬进环，
 * 由 `read()` 取。留着轮询会把字节从环里抢走（硬件只有一个 RBNE/DATA），
 * `read()` 就变成永远读不到 —— 那正是 H9 要消灭的形态。
 * 行模式（没有这个宏）保持原行为不变 ⇒ 不用 `read()` 的程序产物逐字节不变。 */
static void uart_drain(void) {
#ifndef ZL_HAS_UART_RX_RING
  for (int h = 0; h < ZL_UART_BUF_MAX; h++) {
    const zl_uart_hooks *k = uart_hooks[h];
    if (k == 0 || k->rx_byte == 0) {
      continue;
    }
    int guard = 64; /* 每拍最多收 64 字节，避免长帧独占一拍 */
    for (;;) {
      int b = k->rx_byte(h);
      if (b < 0 || --guard <= 0) {
        break;
      }
      if (b == '\n' || b == '\r') {
        if (uart_len[h] > 0u) {
          uart_line_ready[h] = true; /* 行结束：交给事件轮询/取行 */
        }
      } else if (uart_len[h] < ZL_UART_LINE_MAX) {
        uart_buf[h][uart_len[h]++] = (u8)b;
      } else {
        /* 行满也交付（已有的一行先让人取走），**这一个字节计数**后再丢：
         * 既不静默，也不把整行一直卡在缓冲里。 */
        uart_line_ready[h] = true;
#ifdef ZL_HAS_UART_DROPPED
        if (uart_rx_drop[h] != 0xFFFFu) {
          uart_rx_drop[h]++;
        }
#endif
      }
    }
  }
#endif /* !ZL_HAS_UART_RX_RING */
}

/* ── 中断登记（真机档由向量表/陷阱入口分发） ──
 *
 * 表里存的是 **(中断号, 处理函数)** 对，不是"按号索引的数组"：
 * 号是**芯片**的号（`interrupts.h` 给的，最大可以到 60 多），而 CH32V003 只有 2 KiB RAM
 * —— 按号开数组一次要 150+ 字节（实测把 `examples/blink-v003` 顶出了 RAM 上限）。
 * 登记是按名字来的、数量很少（<= 8），所以小表 + 线性查找既省 RAM 又支持任意号。
 *
 * **登记不下就点名停机**（不静默丢弃）：静默丢弃的形状是"ISR 永远不会被调用"，
 * 而那正是这一轮要消灭的那类错。 */
typedef void (*zl_isr_t)(void);
#define ZL_MAX_IRQS 8
static struct {
  int idx;
  zl_isr_t fn;
} irq_regs[ZL_MAX_IRQS];

void zl_rt_register_irq(int idx, zl_isr_t fn) {
  if (idx < 0) {
    zl_panic("中断号不合法");
  }
  for (int i = 0; i < ZL_MAX_IRQS; i++) {
    if (irq_regs[i].fn == 0 || irq_regs[i].idx == idx) {
      irq_regs[i].idx = idx;
      irq_regs[i].fn = fn;
      /* 中断控制器那一侧也要**可达**，否则中断根本不会来（见 zl_rt.h） */
      zl_chip_irq_route_enable(idx);
      return;
    }
  }
  zl_panic("中断登记表满（ZL_MAX_IRQS=8）");
}

/* 按**中断号**分发（启动文件/芯片包的陷阱入口调用；宿主档由注入调用） */
void zl_irq_dispatch(int idx) {
  for (int i = 0; i < ZL_MAX_IRQS; i++) {
    if (irq_regs[i].fn != 0 && irq_regs[i].idx == idx) {
      irq_regs[i].fn();
      return;
    }
  }
}

/* 临界区：路由到芯片挂钩（Arm 默认走上面的 cpsid/cpsie 实现） */
void zl_critical_enter(void) { zl_chip_irq_disable(); }
void zl_critical_exit(void) { zl_chip_irq_enable(); }

void zl_rt_init(void) {
  zl_tick_ms = 0;
  zl_chip_tick_init(1000u); /* 节拍频率由芯片挂钩落实（Arm 默认 = SysTick 1 kHz） */
}

void zl_rt_tick(void) {
  /* 节拍由 SysTick 中断推进；这里做每拍一次的 main 侧工作：收串口 */
  uart_drain();
}

void zl_rt_register_uart(int h) { (void)h; }

bool zl_gpio_poll_edge(int h) {
  (void)h;
  return false;
}
bool zl_analog_poll_conversion(int h) {
  (void)h;
  return false;
}

void zl_panic(const char *msg) {
  (void)msg;
  for (;;) {
    /* 真机档：停机（可接调试器看 PC；P2 接入 fault 记录） */
    __asm__ volatile("nop");
  }
}

void zl_rt_finish(void) {}

u32 zl_add_sat(u32 a, u32 b, u32 max) {
  u32 t = a + b;
  return t > max ? max : t;
}
u32 zl_sub_sat(u32 a, u32 b) { return a > b ? a - b : 0u; }
u32 zl_mul_sat(u32 a, u32 b, u32 max) {
  u64 t = (u64)a * (u64)b;
  return t > (u64)max ? max : (u32)t;
}
/* ── 除法与取余：规范要求「除零/模零 → 运行期 trap」 ──
 *
 * 以前直接生成 `a / b`：除零在 C 里是未定义行为，实测宿主档会静默算出 0，
 * 与规范写明的 trap 不符。这里把它补成与自研后端一致的行为：
 * 除零/模零一律 zl_panic；`INT_MIN / -1` 按 ARM 的 SDIV 语义**回绕**（不成 2 的补码溢出），
 * 显式算出来以避免 C 的 UB —— 两个后端因此逐位一致。 */
u32 zl_udiv_chk(u32 a, u32 b) {
  if (b == 0u)
    zl_panic("除零");
  return a / b;
}
u32 zl_urem_chk(u32 a, u32 b) {
  if (b == 0u)
    zl_panic("模零");
  return a % b;
}
u32 zl_sdiv_chk(u32 a, u32 b) {
  if (b == 0u)
    zl_panic("除零");
  i32 x = (i32)a, y = (i32)b;
  if (x == INT32_MIN && y == -1)
    return (u32)INT32_MIN; /* ARM SDIV 的回绕结果，两个后端一致 */
  return (u32)(x / y);
}
u32 zl_srem_chk(u32 a, u32 b) {
  if (b == 0u)
    zl_panic("模零");
  i32 x = (i32)a, y = (i32)b;
  if (x == INT32_MIN && y == -1)
    return 0u; /* 与 sdiv 的回绕配套：x - (x/y)*y = 0 */
  return (u32)(x % y);
}

u32 zl_add_chk(u32 a, u32 b, u32 max) {
  u32 t = a + b;
  if (t < a || t > max)
    zl_panic("加法溢出 (+?)");
  return t;
}
u32 zl_sub_chk(u32 a, u32 b) {
  if (b > a)
    zl_panic("减法溢出 (-?)");
  return a - b;
}
u32 zl_mul_chk(u32 a, u32 b, u32 max) {
  u64 t = (u64)a * (u64)b;
  if (t > (u64)max)
    zl_panic("乘法溢出 (*?)");
  return (u32)t;
}

/* ── 芯片层钩子已覆盖的接口之外，仍需提供的少量运行时函数 ── */
zl_any zl_uart_take_frame(int h, u8 *buf, u32 cap) {
  /* 帧接收（Modbus 之类）尚未实现：明确返回 Empty，不假装有帧 */
  (void)h;
  (void)buf;
  (void)cap;
  return (zl_any){.tag = 1, .payload = 0};
}

/* 与头文件一致：`zl_uart_read` 返回联合（u16 | Empty），`zl_uart_flush` 返回联合 */
zl_any zl_uart_flush(int h) {
  (void)h;
  return (zl_any){.tag = 1, .payload = 0};
}

void zl_uart_write_line(int h, const u8 *p, u32 n) {
  /* G1：行结束符是 `\r\n`（与宿主档逐字一致；见 spec/stdlib.md §2.3 与 zl_rt_host.c） */
  static const u8 crlf[2] = {'\r', '\n'};
  zl_uart_write(h, p, n);
  zl_uart_write(h, crlf, 2u);
}

/* ── 调试打印（R13）的真机档原语：见 zl_rt.h 与 zl_rt_dbg.h ──
 *
 * "发送就绪"问的是串口的 **TXE 钩子**（芯片包提供）：没装驱动 / 发送不可用时恒假 ——
 * 于是 `zl_dbg_end` 走完有界重试就丢整行 + 计数，**绝不阻塞主循环**（真机上"没接接收方"
 * 的典型形态就是驱动没装）。**不做任何等待**：等的次数由 `zl_rt_dbg.h` 统一管。 */
bool zl_dbg_sink_ready(int h) { return zl_uart_poll_tx_empty(h); }

void zl_dbg_sink_write(int h, const u8 *p, u32 n) { zl_uart_write(h, p, n); }

void zl_irq_raise(int idx) { zl_irq_dispatch(idx); }
