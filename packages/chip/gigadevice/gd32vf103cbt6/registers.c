/* gigadevice/gd32vf103cbt6 的运行时挂钩 + GPIO 驱动实现（**手写**）
 *
 * 两节：
 *   §1 运行时挂钩（spec/packages.md §4.3）—— 时钟树 / 系统时基 / 临界区 / 复位 /
 *      ECLIC 的 trap 分发与中断使能。出处逐条写在下面（SVD 里没有的部分点名厂商原文）。
 *   §2 数字 GPIO —— GigaDevice 的 GPIO 是 STM32F1 那一代的命名：`CTL0`/`CTL1`
 *      （等效 CRL/CRH）、`ISTAT`（输入状态）、`OCTL`（输出锁存）、`BOP`（置位/复位，
 *      等效 BSRR）。时钟使能在 **RCU**（GD32 把"复位与时钟单元"叫 RCU）的 `APB2EN`。
 *
 * **真板状态（2026-10-19）**：用户手上的 GD32VF103CBT6 真板已经用我们自己的串口引导烧过
 * 扫描固件（`written=3768`、`verify` 的 `mismatches=0`、`reset=run`，原始帧账见
 * `docs/15` §S59.8）。但「CLIC 中断真的送达」「SysTimer 真的按核心时钟 / 4 计数」
 * 「到底走了 HXTAL 还是 IRC8M」仍**没有读回**（Go 之后引导不再应答、板上没有 SWD）。
 * 下面的数字全部来自 `vendor/GD32VF103.svd`（生成的 `registers.h`）与厂商原文（见 SOURCE）。
 */
#include "drivers.h"
#include "interrupts.h" /* 生成物：外设中断号（`ZL_IRQ_*`）与 `ZL_IRQ_MAX` */

/* ══ §1 运行时挂钩 ══════════════════════════════════════════════════════════ */

/* ── ECLIC 的寄存器（SVD：ECLIC 段；8 位寄存器！生成的 registers.h 在结构体注释里
 *    明确写了"以下寄存器不是 32 位，要用请按字节访问"）──
 *
 * 编号（`id`）= `CLICINTIP/IE/ATTR/CTL` 的数组下标 = 中断号：
 *   0..18 是**核内部**（`SysTimerSW = 3`、`SysTimer = 7`，见 NMSIS `core_feature_eclic.h`
 *   与厂商 `env_Eclipse/start.S` 的向量表槽位），19 起才是外设 IRQ
 *   （厂商 `gd32vf103.h`：`WWDGT_IRQn = 19`、`TIMER0_UP_IRQn = 44` …）。
 *   本包生成的 `interrupts.h` 用的就是同一套号（WWDGT 那一格 SVD 写成 0，生成器按厂商
 *   `WWDGT_IRQn = 19` 更正并留了注释，见 SOURCE）。 */
#define ZL_GD32_ECLIC_CFG_OFF 0x0u      /* [SVD] CLICCFG（NLBITS@bit1..4） */
#define ZL_GD32_ECLIC_MTH_OFF 0xBu      /* [SVD] MTH（机器模式电平阈值） */
#define ZL_GD32_ECLIC_INT_OFF 0x1000u   /* [SVD] CLICINTIP_0 起，步长 4 */
#define ZL_GD32_ECLIC_INT_IP 0x0u       /* [SVD] CLICINTIP_x（bit0 = IP） */
#define ZL_GD32_ECLIC_INT_IE 0x1u       /* [SVD] CLICINTIE_x（bit0 = IE） */
#define ZL_GD32_ECLIC_INT_ATTR 0x2u     /* [SVD] CLICINTATTR_x（bit0 = SHV、bit1..2 = TRIG） */
#define ZL_GD32_ECLIC_INT_CTL 0x3u      /* [SVD] CLICINTCTL_x（电平 / 优先级） */

/* 电平与优先级编码（`CLICINTCTL` = 电平[7:5] | 优先级[4] | 硬连线 1[3:0]）：
 *   - 电平位宽 `NLBITS = 3`：厂商 `n200_func.h` 的 `ECLIC_GROUP_LEVEL3_PRIO1 = 3`
 *     （厂商示例 `eclic_set_nlbits(ECLIC_GROUP_LEVEL3_PRIO1)`）；
 *   - `CLICINTCTLBITS = 4`：厂商 `n200_eclic.h` —— 低位 4 位**硬连线为 1**
 *     （NMSIS `__ECLIC_SetPriorityIRQ()`：`mask = (uint8_t)(-1) >> intctlbits`）；
 *   - 电平 6 / 优先级 1：厂商示例 `eclic_irq_enable(TIMER0_TRG_CMT_IRQn, 6, 1)`
 *     （level 6 > `MTH = 0` ⇒ 一定不会被阈值挡掉；同电平同优先级时**号小者优先**，
 *      与 CLIC 规范一致）。 */
#define ZL_GD32_ECLIC_NLBITS 3u
#define ZL_GD32_ECLIC_LEVEL 6u
#define ZL_GD32_ECLIC_PRIO 1u
#define ZL_GD32_ECLIC_CTL_VALUE                                                                    \
  (((ZL_GD32_ECLIC_LEVEL << (8u - ZL_GD32_ECLIC_NLBITS)) | (ZL_GD32_ECLIC_PRIO << 4u)) | 0xFu)

/* SysTimer（核内机器定时器）的中断号：核内部号的 **7**（NMSIS `SysTimer_IRQn = 7`；
 * 厂商 `start.S` 的向量表第 7 槽 = `eclic_mtip_handler`；Zephyr 的 GD32VF103 dtsi 也写
 * `interrupts = <3 0>, <7 0>`）。它不是外设 IRQ，所以**不在** `interrupts.h` 里。 */
#define ZL_GD32_SYSTIMER_IRQ 7u

static volatile uint8_t *zl_gd32_eclic_byte(uint32_t off) {
  /* 基址取生成物里的 `ZL_ECLIC`（0xD2000000），不再手抄地址 */
  return (volatile uint8_t *)(void *)ZL_ECLIC + off;
}

static volatile uint8_t *zl_gd32_eclic_int(uint32_t id, uint32_t off) {
  return zl_gd32_eclic_byte(ZL_GD32_ECLIC_INT_OFF + id * 4u + off);
}

/* ── SysTimer：`0xD1000000` 起的核内定时器（**SVD 里没有这个外设**，出处点名厂商原文）──
 *
 * 厂商 `Firmware/RISCV/drivers/n200_timer.h`：
 *   `TIMER_CTRL_ADDR 0xd1000000`、`TIMER_MTIME 0x0`、`TIMER_MTIMECMP 0x8`、
 *   `TIMER_MSIP 0xFFC`、**`TIMER_FREQ = SystemCoreClock/4`**；
 * NMSIS `core_feature_timer.h` 的 `SysTimer_Type`：`MTIMER`（64 位@0x0）、
 *   `MTIMERCMP`（64 位@0x8）、`MTIMECTL@0xFF8`、`MSFTRST@0xFF0`（软件复位密钥
 *   `0x80000A5F`）、`MSIP@0xFFC`。
 *
 * **本包不改 `MTIMECTL`**：复位默认 `TIMESTOP = 0`（计数在跑）、`CMPCLREN = 0`
 * （不自动清零 MTIMER）—— 正是 NMSIS `SysTick_Config()` 注释里假定的那套。 */
#define ZL_GD32_SYSTIMER_BASE 0xd1000000u
/* `#ifndef`：宿主夹具（`crates/zl/tests/fixtures/hal_gd32vf103_fake.c`）把 MTIME 换成
 * **每读一次就前进若干计数的假读数**，于是"忙等循环"在开发机上也能真跑、还能断言
 * 它至少等够多少个计数（与 STM32F1 的 `ZL_DWT_CYCCNT` 同一条做法）。量产路径的宏不变。 */
#ifndef ZL_GD32_SYSTIMER_MTIME
#define ZL_GD32_SYSTIMER_MTIME (*(volatile uint32_t *)(ZL_GD32_SYSTIMER_BASE + 0x0u))
#endif
#ifndef ZL_GD32_SYSTIMER_MTIME_HI
#define ZL_GD32_SYSTIMER_MTIME_HI (*(volatile uint32_t *)(ZL_GD32_SYSTIMER_BASE + 0x4u))
#endif
#define ZL_GD32_SYSTIMER_MTIMECMP (*(volatile uint32_t *)(ZL_GD32_SYSTIMER_BASE + 0x8u))
#define ZL_GD32_SYSTIMER_MTIMECMP_HI (*(volatile uint32_t *)(ZL_GD32_SYSTIMER_BASE + 0xCu))
#define ZL_GD32_SYSTIMER_MSFTRST (*(volatile uint32_t *)(ZL_GD32_SYSTIMER_BASE + 0xFF0u))
#define ZL_GD32_SYSTIMER_MSFRST_KEY 0x80000A5Fu
/* SysTimer 的计数频率 = **核心时钟 / 4**（厂商 `n200_timer.h` 的 `TIMER_FREQ`；
 * 同一仓库 `systick.c` 的 `SystemCoreClock/4000.0*count` 等 1ms × count 互证） */
#define ZL_GD32_SYSTIMER_DIV 4u

/* 一拍（1 ms）折成多少个 SysTimer 计数。核心时钟来自板级 `[clock]`（构建期注入的宏）；
 * 没有它时是 0（构建期 E9104 已经拦过，这里是防御值 —— 运行期一律先 `zl_panic`）。 */
#if defined(ZL_CLOCK_SYSCLK_HZ)
#define ZL_GD32_SYSTIMER_TICKS_PER_MS ((ZL_CLOCK_SYSCLK_HZ / ZL_GD32_SYSTIMER_DIV) / 1000u)
#else
#define ZL_GD32_SYSTIMER_TICKS_PER_MS 0u
#endif

/* 一微秒折成多少个 SysTimer 计数（`TIMER_FREQ = 核心时钟 / 4`，见上）。
 *
 * **要求整除**：不整除时 µs↔计数 的换算会系统性偏（`us_now()` 快、`delay_us()` 短），
 * 宁可在**编译期**点名，也不上板跑一个悄悄偏掉的时基 —— 与 `ZL_CHIP_REQUIRES_BOARD_CLOCK`
 * 同一条取向。已知板级取值都整除（8 MHz→2、72 MHz→18、96 MHz→24、108 MHz→27）。
 * 未声明 `[clock]` 时是 0（构建期 E9104 已拦，这里是防御值）。 */
#if defined(ZL_CLOCK_SYSCLK_HZ)
#define ZL_GD32_SYSTIMER_TICKS_PER_US ((ZL_CLOCK_SYSCLK_HZ / ZL_GD32_SYSTIMER_DIV) / 1000000u)
#if ((ZL_CLOCK_SYSCLK_HZ / ZL_GD32_SYSTIMER_DIV) % 1000000u) != 0u
#error "GD32VF103 微秒时基：核心时钟/4 不是 1 MHz 的整数倍（µs 换算不能整除，拒绝悄悄偏掉）"
#endif
#else
#define ZL_GD32_SYSTIMER_TICKS_PER_US 0u
#endif

/* 读 64 位 `MTIMER`：高/低两半**必须**重读校验（计数器在两次读之间会进位）——
 * 与 NMSIS `SysTimer_GetLoadValue()` 和 Zephyr `riscv_machine_timer.c` 的 `mtime()` 同一手法。 */
static uint64_t zl_gd32_systimer_now(void) {
  uint32_t hi0;
  uint32_t lo;
  uint32_t hi1;
  do {
    hi0 = ZL_GD32_SYSTIMER_MTIME_HI;
    lo = ZL_GD32_SYSTIMER_MTIME;
    hi1 = ZL_GD32_SYSTIMER_MTIME_HI;
  } while (hi0 != hi1);
  return ((uint64_t)hi1 << 32) | (uint64_t)lo;
}

/* 写 64 位 `MTIMECMP`：先把**低字写成全 1**，再写高字、最后写低字 —— 否则中途可能
 * 出现"比较值瞬间小于当前计数"的假命中（NMSIS `SysTimer_SetHartCompareValue()` 的
 * `__SW(addr, -1U)` 与 Zephyr 的 `r[1] = 0xffffffff` 都是这个意思）。 */
static void zl_gd32_systimer_cmp(uint64_t v) {
  ZL_GD32_SYSTIMER_MTIMECMP = 0xFFFFFFFFu;
  ZL_GD32_SYSTIMER_MTIMECMP_HI = (uint32_t)(v >> 32);
  ZL_GD32_SYSTIMER_MTIMECMP = (uint32_t)v;
}

/* ── 临界区：`mstatus.MIE`（RISC-V 标准 CSR 0x300 的 bit3）──
 * 与 ch32v003 / esp32c3 同一写法（标准 CSR，不是某颗芯片的私货）。
 * 宿主夹具（`ZL_CHIP_HOST_TEST`）里编不了 `csrci/csrsi`（见 `crates/zl/tests/fixtures/
 * gd32vf103_clock_fake.c`）—— 那一档只测时钟，不测中断。 */
#ifndef ZL_CHIP_HOST_TEST
void zl_chip_irq_disable(void) { __asm__ volatile("csrci mstatus, 8" ::: "memory"); }
void zl_chip_irq_enable(void) { __asm__ volatile("csrsi mstatus, 8" ::: "memory"); }
#endif

/* ── 时钟树：HXTAL 直连（CK_SYS = HXTAL），失败回退 IRC8M（HSI，8 MHz）──
 *
 * 本包只实现**直连**（不过 PLL）：板级 `[clock]` 的 `sysclk_hz` 必须等于 `hse_hz`，
 * 否则**点名停机**（厂商固件库的 108MHz 是 HXTAL×PLL 那一档，本包未实现 —— 不猜）。
 *
 * 序列与取值的出处全部是 **GD32VF103 User Manual Rev1.5**（本仓库入库：
 * `packages/probe/zhul/gd32vf103-usart/vendor/gd32vf103-um-rev1.5.md` 记了
 * URL + PDF SHA-256 `7605cbe3…`；本机用同一份 PDF 重新抽取核对）：
 *
 *   - **§5.2.3 p.65**：IRC8M 是 8 MHz 内部 RC、「the default clock source selection for
 *     the CPU when the device is powered up」；**p.66**「After the system reset, the
 *     default CK_SYS source will be IRC8M and can be switched to HXTAL or CK_PLL by
 *     changing the System Clock Switch bits, SCS」+「When the SCS value is changed, the
 *     CK_SYS will continue to operate using the original clock source until the target
 *     clock source is stable」⇒ **先确认目标源稳定（STB=1），再写 SCS，最后读 SCSS 确认**。
 *   - **§5.3.1 p.68**：RCU_CTL 复位值 `0x0000xx83` ⇒ bit0（IRC8MEN）与 bit1（IRC8MSTB）
 *     复位即为 1（IRC8M 上电就在跑）；**p.69** `HXTALEN = bit16`、`HXTALSTB = bit17`；
 *     **p.70** `IRC8MEN = bit0`、`IRC8MSTB = bit1`。
 *   - **§5.3.2 p.73**：`SCS[1:0]`（bit1:0）= 00 IRC8M / 01 HXTAL / 10 PLL；
 *     `SCSS[1:0]`（bit3:2）同编码；原文「software should read SCSS to confirm whether
 *     the switching is complete or not」⇒ 切换后**必须**轮询 SCSS。
 *   - 厂商头 `gd32vf103_rcu.h`（SHA-256 记在 SOURCE）的宏名一一对应：
 *     `RCU_CTL_HXTALEN BIT(16)` / `RCU_CTL_HXTALSTB BIT(17)` / `RCU_CTL_IRC8MEN BIT(0)` /
 *     `RCU_CTL_IRC8MSTB BIT(1)`、`RCU_CKSYSSRC_HXTAL = CFG0_SCS(1)`、`RCU_SCSS_HXTAL = CFG0_SCSS(1)`。
 *
 * 取向（**保守、不静默**）：①先试 HXTAL（超时判定与以前一样，1,000,000 次轮询）；
 * ②HXTAL 没起来 ⇒ 回退 IRC8M：置 IRC8MEN、等 IRC8MSTB、写 SCS=00、读 SCSS=00；
 * ③把"实际用的是哪一路"记进 `zl_gd32_clock_source`（`zl_chip_clock_source()` 可读，
 * 不 printf）；④**两路都失败**（HXTALSTB 与 IRC8MSTB 都不置位）⇒ 点名 `zl_panic`；
 * ⑤回退后核心时钟固定 8 MHz，若板级 `sysclk_hz` 不是 8 MHz，节拍会算错 ⇒ **点名停机**
 * （宁可停，不静默跑错节拍）。**不动 AHB/APB 预分频**（复位全为 /1）⇒ HCLK = CK_SYS =
 * 板级声明的 `sysclk_hz`，这正是节拍挂钩算 `mtimecmp` 的依据。 */

/* 实际时钟来源（可观测；复位值 = 未知，时钟初始化完成后才写）。
 * `static volatile`：-O2 下有写就必须保留（volatile 是可见副作用），
 * 调试器/产物符号表里能直接读 `zl_gd32_clock_source`。 */
static volatile uint8_t zl_gd32_clock_source = ZL_CHIP_CLOCK_UNKNOWN;

uint8_t zl_chip_clock_source(void) { return zl_gd32_clock_source; }

/* 等 RCU->CTL 的某一位被硬件置 1；超时返回 0。超时值与原 HXTAL 路径一致（1,000,000 次）。 */
static uint32_t zl_gd32_wait_ctl_set(uint32_t bit) {
  uint32_t guard = 1000000u;
  while ((ZL_RCU->CTL & bit) == 0u && guard > 0u) {
    guard--;
  }
  return guard;
}

/* 等 RCU->CFG0 的 SCSS[3:2] 变成 want（UM Rev1.5 §5.3.2 p.73：切换后读 SCSS 确认）。 */
static uint32_t zl_gd32_wait_scss(uint32_t want) {
  uint32_t guard = 1000000u;
  while ((ZL_RCU->CFG0 & 0xCu) != want && guard > 0u) {
    guard--;
  }
  return guard;
}

void zl_chip_clock_init(void) {
#if !defined(ZL_CLOCK_SYSCLK_HZ) || !defined(ZL_CLOCK_HSE_HZ)
  /* 构建期已拦（`ZL_CHIP_REQUIRES_BOARD_CLOCK` + `zl build` 的检查）；这里是防御性停机 */
  zl_panic("GD32VF103 时钟：板级包没有声明 [clock]（HXTAL/SYSCLK 未知）");
#else
  if (ZL_CLOCK_SYSCLK_HZ != ZL_CLOCK_HSE_HZ) {
    zl_panic("GD32VF103 时钟：本包只实现 HXTAL 直连（SYSCLK = HXTAL）；PLL 序列未实现");
  }
  zl_gd32_clock_source = ZL_CHIP_CLOCK_UNKNOWN;

  /* ① 先试 HXTAL（与以前完全相同的超时值）：置 HXTALEN、等 HXTALSTB（UM p.69）。 */
  ZL_RCU->CTL |= (1u << 16); /* RCU_CTL_HXTALEN */
  if (zl_gd32_wait_ctl_set(1u << 17) != 0u) { /* RCU_CTL_HXTALSTB */
    ZL_RCU->CFG0 = (ZL_RCU->CFG0 & ~0x3u) | 0x1u; /* SCS = HXTAL（UM p.73） */
    if (zl_gd32_wait_scss(0x4u) == 0u) {           /* SCSS = HXTAL */
      zl_panic("GD32VF103 时钟：HXTAL 已稳定但 SYSCLK 未能切到 HXTAL（scss=01 等不到）");
    }
    zl_gd32_clock_source = ZL_CHIP_CLOCK_HXTAL;
    return;
  }

  /* ② HXTAL 超时 ⇒ 回退 IRC8M。先关掉没用上的 HXTAL（它没成为 CK_SYS/PLL 源，
   *    清 HXTALEN 是允许的：UM p.69 的限制只针对"正在被 CK_SYS/PLL 使用"的情形），
   *    再置 IRC8MEN、等 IRC8MSTB（UM p.70；复位后这两位本来就是 1，p.68）。 */
  ZL_RCU->CTL &= ~(1u << 16); /* HXTALEN = 0（回退后不再用它） */
  ZL_RCU->CTL |= (1u << 0);   /* RCU_CTL_IRC8MEN */
  if (zl_gd32_wait_ctl_set(1u << 1) == 0u) { /* RCU_CTL_IRC8MSTB */
    zl_panic("GD32VF103 时钟：HXTAL 未起振，IRC8M(HSI) 也未稳定 —— 两路都失败"
             "（查板载晶振/供电；IRC8M 复位即应稳定，UM Rev1.5 §5.3.1 p.68/70）");
  }
  /* 回退后 CK_SYS = IRC8M = 固定 8 MHz。板级 sysclk 不是 8 MHz 时 mtimecmp 会算错 ⇒ 停机。 */
  if (ZL_CLOCK_SYSCLK_HZ != 8000000u) {
    zl_panic("GD32VF103 时钟：HXTAL 失败已回退 IRC8M（固定 8 MHz），与板级 sysclk_hz 不符"
             "（节拍会算错，停机不静默）");
  }
  ZL_RCU->CFG0 = (ZL_RCU->CFG0 & ~0x3u) | 0x0u; /* SCS = IRC8M（UM p.73） */
  if (zl_gd32_wait_scss(0x0u) == 0u) {           /* SCSS = IRC8M */
    zl_panic("GD32VF103 时钟：HXTAL 未起振，回退 IRC8M 时 SYSCLK 未能切到 IRC8M（scss=00 等不到）");
  }
  zl_gd32_clock_source = ZL_CHIP_CLOCK_IRC8M;
#endif
}

/* ── 周期节拍：核内 SysTimer（`MTIMECMP` 比较中断）──
 *
 * 与厂商 `SysTick_Config()` 同一套做法：`MTIMECMP = 当前 MTIMER + 每拍计数`，
 * 再把 SysTimer 那一路中断（核内部号 7）在 ECLIC 侧配好并使能。
 * 计数值 = `(核心时钟 / 4) / hz`（`TIMER_FREQ` 见上）—— hz 是运行期参数，
 * rv32imac 有 M 扩展（`divu`），这个除法不会拉 `__udivsi3`。 */
void zl_chip_tick_init(uint32_t hz) {
  if (hz == 0u) {
    zl_panic("GD32VF103 节拍：hz 不能为 0");
  }
#if !defined(ZL_CLOCK_SYSCLK_HZ)
  /* 正常情况下 `zl build` 已在构建期拦下（ZL_CHIP_REQUIRES_BOARD_CLOCK） */
  zl_panic("GD32VF103 节拍：板级包没有声明 [clock]（核心时钟未知，算不出 mtimecmp）");
#else
  {
    const uint32_t ticks = (ZL_CLOCK_SYSCLK_HZ / ZL_GD32_SYSTIMER_DIV) / hz;
    if (ticks == 0u) {
      zl_panic("GD32VF103 节拍：核心时钟低于 4×hz（每拍 0 个 SysTimer 计数）");
    }
    /* ECLIC 全局配置：阈值 0（厂商 `eclic_init()` 写 MTH=0）、电平位宽 3（见上面的编码说明） */
    *zl_gd32_eclic_byte(ZL_GD32_ECLIC_MTH_OFF) = 0u;
    *zl_gd32_eclic_byte(ZL_GD32_ECLIC_CFG_OFF) = (uint8_t)(ZL_GD32_ECLIC_NLBITS << 1);
    zl_chip_irq_route_enable((int)ZL_GD32_SYSTIMER_IRQ);
    /* 自检：计数器必须真的在走（时钟/PLL 没切过来时这里就暴露，而不是等"节拍不动"） */
    {
      uint64_t a = zl_gd32_systimer_now();
      uint32_t guard = 100000u;
      while (zl_gd32_systimer_now() == a && guard > 0u) {
        guard--;
      }
      if (guard == 0u) {
        zl_panic("GD32VF103：SysTimer 没有在计数（检查 0xD1000000 与板级 [clock]）");
      }
    }
    zl_gd32_systimer_cmp(zl_gd32_systimer_now() + (uint64_t)ticks);
    /* ── **全局中断使能**（`mstatus.MIE`，CSR 0x300 的 bit3）──
     *
     * RISC-V 的 `mstatus.MIE` **复位值是 0**：上面把 ECLIC 的 IE/CTL/ATTR、mtimecmp 都配好了，
     * 中断**也永远不会被取**。Arm 那边不需要这一步（PRIMASK 复位为 0，`SysTick` 写完
     * CTRL.ENABLE 就会来），所以"照抄 Arm 的写法"在这颗上得到的正是"编译链接全绿、
     * 节拍永远不动"—— 那是 `every` 一行都出不来的原因之一。
     *
     * 厂商的分工也是这两步：`eclic_enable_interrupt()` 只写 IE（`Firmware/RISCV/drivers/
     * n200_func.c`），全局那一步由应用用 NMSIS 的 `__enable_irq()`（= `csrsi mstatus, 8`）做；
     * 它的 `env_Eclipse/start.S` 也不替你做（那里只设 mtvec/mtvt2 与 `mstatus.MPP/MPIE`，
     * `MPIE` 不是 `MIE`）⇒ 本包在这里补上，**且放在 mtimecmp 与 ECLIC 都配好之后**
     * （先开中断可能取到一个还没写好的比较值）。 */
#ifndef ZL_CHIP_HOST_TEST
    zl_chip_irq_enable();
#endif
  }
#endif
}

/* 单调毫秒：由节拍中断推进的运行时计数（`zl_tick_isr()`）——
 * 与 CH32V003 同一取向：读计数器换算会再引入"核心时钟/分频与声明是否一致"的假设，
 * 而每一拍就是一毫秒（`zl_rt_init` 按 1 kHz 启）。 */
uint32_t zl_chip_tick_ms(void) { return zl_tick_ms; }

/* ── 微秒忙等（语言层 `busy_wait_us`）与微秒时基（`us_now()` / `us_since()`）──
 *
 * **同一个计数器**：核内 SysTimer 的 `MTIMER@0x0`（64 位，计数频率 = 核心时钟/4，
 * 出处同上：厂商 `n200_timer.h` 的 `TIMER_FREQ`）。这与 STM32F1 用 DWT `CYCCNT` 让
 * "等一段"与"测两时刻之差"共用一条时间轴，是同一个取向。
 *
 * 三条刻意的边界（与 STM32F1 包的 `zl_delay_us` 逐条对应）：
 *  1. **懒自检**：第一次调用先验证计数器真的在走（板级 `[clock]` 写错 / PLL 没切过来时
 *     这里就点名停机，而不是给一个"永远等不到"的死循环）。运行期 IRC8M 回退会让实际
 *     计数频率与编译期宏不符 —— 那一条由 `zl_chip_clock_init()` 的 `zl_panic` 先拦住。
 *  2. **分块 ≤1ms**：`chunk × TICKS_PER_US` 最大 1000×27 = 27000，u32 不会溢出；
 *     块内按**无符号回绕**比较差值（`MTIMER` 低 32 位在 2 MHz 下 2147 秒回绕一次，
 *     但一次只等 ≤1ms，差值恒小）。
 *  3. **`us_now()` 是 32 位 µs、按无符号回绕**：语言层 `us_since()` 就是
 *     `(u32)(now - t)`，回绕是它承诺支持的正常输入（72 MHz 的 STM32F1 上 71.6 分钟
 *     回绕一次；本颗 8 MHz 板同理）。
 *
 * 为什么 `us_now()` 读 64 位再除：`MTIMER` 低 32 位在 2 MHz 下 2147 秒就回绕，直接
 * `lo / TICKS_PER_US` 会在回绕处跳掉半个 u32 量程。`TICKS_PER_US` 是**编译期常量**，
 * rv32im 的 `mulhu` 足够，不拉 `__udivdi3`（本机 clang 实测无 libcall）。
 *
 * **未验证（如实登记）**：真板上 `zl_delay_us` 的实际精度没有逻辑分析仪数据 ——
 * 宿主夹具能证明的只是"等够的计数 ≥ 请求值"与"换算与独立算出的值一致"。 */
static uint8_t zl_gd32_delay_ready;

static void zl_gd32_delay_init(void) {
  uint32_t first;
  uint32_t guard = 100000u;
  first = ZL_GD32_SYSTIMER_MTIME;
  while (ZL_GD32_SYSTIMER_MTIME == first && guard > 0u) {
    guard--;
  }
  if (guard == 0u) {
    zl_panic("GD32VF103 微秒延时：SysTimer 没有在计数（检查 0xD1000000 与板级 [clock]）");
  }
}

void zl_delay_us(uint32_t us) {
  if (zl_gd32_delay_ready == 0u) {
    zl_gd32_delay_init();
    zl_gd32_delay_ready = 1u;
  }
#if defined(ZL_CLOCK_SYSCLK_HZ) && (ZL_GD32_SYSTIMER_TICKS_PER_US > 0u)
  while (us > 0u) {
    uint32_t chunk = (us > 1000u) ? 1000u : us;
    uint32_t start;
    uint32_t want;
    us -= chunk;
    want = chunk * ZL_GD32_SYSTIMER_TICKS_PER_US;
    start = ZL_GD32_SYSTIMER_MTIME;
    while ((uint32_t)(ZL_GD32_SYSTIMER_MTIME - start) < want) {
    }
  }
#else
  (void)us;
  zl_panic("GD32VF103 微秒延时：板级包没有声明 [clock]（计数频率未知，等不出 µs）");
#endif
}

uint32_t zl_chip_us_now(void) {
#if defined(ZL_CLOCK_SYSCLK_HZ) && (ZL_GD32_SYSTIMER_TICKS_PER_US > 0u)
  return (uint32_t)(zl_gd32_systimer_now() / (uint64_t)ZL_GD32_SYSTIMER_TICKS_PER_US);
#else
  zl_panic("GD32VF103 微秒时基：板级包没有声明 [clock]（计数频率未知，换算不出 µs）");
  return 0u;
#endif
}

/* ── 软复位：SysTimer 的软件复位请求（NMSIS `SysTimer_SoftwareReset()`：
 *    往 `MSFTRST@0xFF0` 写密钥 `0x80000A5F`）── 复位若没生效则**停机**，不假装复位成功。 */
void zl_chip_reset(void) {
  ZL_GD32_SYSTIMER_MSFTRST = ZL_GD32_SYSTIMER_MSFRST_KEY;
  for (;;) {
    __asm__ volatile("nop");
  }
}

/* ── ECLIC 侧使能一路中断（`zl_rt_register_irq` 登记时调用）──
 *
 * 三件事缺一不可（厂商 `n200_func.c` 一一对应）：
 *   ① `CLICINTIE[id].IE = 1`（`eclic_enable_interrupt()`）—— 不使能 ⇒ 中断永远不来；
 *   ② `CLICINTATTR[id].SHV = 0` —— **非向量**：中断走 `mtvec`/`mtvt2` 的入口
 *      （本仓库的通用 trap 入口），而不是从 `mtvt` 表里取地址（那张表我们没提供）；
 *      保留 TRIG 位不动（边沿/电平由外设与芯片包决定，厂商有 `eclic_set_posedge_trig` 等）；
 *   ③ `CLICINTCTL[id] = 电平 6 / 优先级 1` —— 复位/`eclic_init()` 之后这一格是 0，
 *      而"电平必须高于 `MTH`"（`MTH = 0`），写 0 有被阈值挡掉的风险。 */
void zl_chip_irq_route_enable(int idx) {
  if (idx < 0 || idx > ZL_IRQ_MAX) {
    return; /* 超出本芯片声明的中断范围：不写寄存器（登记侧另有检查） */
  }
  const uint32_t id = (uint32_t)idx;
  *zl_gd32_eclic_int(id, ZL_GD32_ECLIC_INT_ATTR) &= (uint8_t)0xFEu; /* SHV = 0 */
  *zl_gd32_eclic_int(id, ZL_GD32_ECLIC_INT_CTL) = (uint8_t)ZL_GD32_ECLIC_CTL_VALUE;
  *zl_gd32_eclic_int(id, ZL_GD32_ECLIC_INT_IE) = 0x1u;
}

/* ── RISC-V trap / 中断分发 ──
 *
 * 入口是启动文件的 `zl_trap_entry`（CLIC 模式下 `mtvec`/`mtvt2` 都指向它，见
 * `startup_riscv.c` 的 `ZL_CHIP_MTVEC_CLIC` 分支）。中断号**直接从 `mcause` 取**：
 * CLIC 规范（`riscv-fast-interrupt/clic.adoc` 的 `mcause` 表）规定 CLIC 模式下
 * 取 trap 时 `mcause[XLEN-1] = 1`（中断）、`mcause[11:0] = 中断或异常的号`。
 * 比"扫 `CLICINTIP` 看谁挂起"可靠：**边沿**触发的中断在取 trap 时挂起位已被硬件清掉，
 * 扫描法会漏掉它（那正是"编得过、上板中断不来"的一类）。
 *
 * 异常（`mcause` 最高位 = 0）一律**停机**：原样 `mret` 会原地再 trap。
 * 本包没接管的核内部号（0..18 里除 7）与超范围号也点名停机，不假装处理了。 */
void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc) {
  (void)mepc; /* 只用于诊断；`zl_panic` 不接收数字，停机后由调试器看 mepc */
  if ((mcause & 0x80000000u) == 0u) {
    zl_panic("GD32VF103：CPU 异常（本包只做中断分发；异常原样 mret 会原地再 trap）");
  }
  {
    const uint32_t id = mcause & 0xFFFu; /* CLIC：mcause[11:0] = 中断号 */
    if (id == ZL_GD32_SYSTIMER_IRQ) {
      if (ZL_GD32_SYSTIMER_TICKS_PER_MS == 0u) {
        zl_panic("GD32VF103 节拍：没有板级 [clock]，无法续上下一拍");
      }
      /* 电平中断：不清就立刻再来一次。SysTimer 的"清"= 把比较值推到当前计数之后
       * （与 Zephyr `riscv_machine_timer.c` 的 `set_mtimecmp(UINT64_MAX)` 同一道理，
       * 这里直接续上下一拍，避免每次中断都重读一遍）。 */
      zl_gd32_systimer_cmp(zl_gd32_systimer_now() + (uint64_t)ZL_GD32_SYSTIMER_TICKS_PER_MS);
      zl_tick_isr();
      return;
    }
    /* 外设中断：号从 19 起（0..18 是核内部的，厂商 `gd32vf103.h` 的 `WWDGT_IRQn = 19`
     * 与 NMSIS 的 `SysTimer_IRQn = 7` 给的就是这套编号），与 `interrupts.h` /
     * `zl_rt_register_irq` 用的是同一套号。 */
    if (id >= 19u && id <= ZL_IRQ_MAX) {
      zl_irq_dispatch((int)id);
      return;
    }
    zl_panic("GD32VF103：未接管的中断号（核内部号里本包只实现系统时基 7）");
  }
}

/* ══ §2 数字 GPIO ══════════════════════════════════════════════════════════ */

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
  default:
    zl_panic("未知 GPIO 端口");
    return ZL_GPIOA; /* 到不了：zl_panic 会停机 */
  }
}

static void gpio_clock_on(uint8_t port) {
  switch (port) {
  case ZL_PORT_A:
    ZL_RCU->APB2EN |= ZL_RCU_APB2EN_PA;
    return;
  case ZL_PORT_B:
    ZL_RCU->APB2EN |= ZL_RCU_APB2EN_PB;
    return;
  case ZL_PORT_C:
    ZL_RCU->APB2EN |= ZL_RCU_APB2EN_PC;
    return;
  case ZL_PORT_D:
    ZL_RCU->APB2EN |= ZL_RCU_APB2EN_PD;
    return;
  case ZL_PORT_E:
    ZL_RCU->APB2EN |= ZL_RCU_APB2EN_PE;
    return;
  default:
    zl_panic("该端口没有 GPIO 时钟位（芯片包 [pin.*] 与驱动不一致）");
    return;
  }
}

/* 每根脚 4 位配置（CTL0 管 0..7、CTL1 管 8..15）：MODE[1:0] + CNF[1:0]。
 * 推挽输出 2MHz = MODE=10、CNF=00 ⇒ 0b0010。 */
static void ctl_write(uint8_t port, uint8_t bit, uint32_t nibble) {
  __typeof__(*ZL_GPIOA) *g = port_of(port);
  const uint8_t idx = (bit < 8u) ? bit : (uint8_t)(bit - 8u);
  volatile uint32_t *ctl = (bit < 8u) ? &g->CTL0 : &g->CTL1;
  *ctl = (*ctl & ~(0xFu << (idx * 4u))) | (nibble << (idx * 4u));
}

void zl_gpio_init_pin(uint8_t port, uint8_t bit) {
  gpio_clock_on(port);
  ctl_write(port, bit, 0x2u); /* 推挽输出，2MHz */
}

/* ── 开漏输出（语言层 `Gpio.OpenDrain` 绑定的引脚）──
 *
 * 出处：GD32VF103 User Manual Rev1.5（PDF SHA-256 `7605cbe33581…`，本机下载后核对一致）
 *   · §7.5.1 印刷 p.111-113：每个引脚在 `GPIOx_CTL0/CTL1` 里占 **4 位** =
 *     `CTL[1:0]`（bits 3:2）+ `MD[1:0]`（bits 1:0）；
 *   · 同一节 p.112：**输出模式**（`MD != 00`）下 `CTL[1:0]` = `00` 推挽、**`01` 开漏**、
 *     `10` AFIO 推挽、`11` AFIO 开漏；
 *   · p.113：`MD[1:0]` = `00` 输入、`01` 10 MHz、**`10` 2 MHz**、`11` 50 MHz。
 * ⇒ 开漏输出 2 MHz = `CTL=01` + `MD=10` ⇒ 4 位 = `0b0110` = **0x6**（与
 * `st/stm32f103c8t6` 的 `ZL_GPIO_CFG_OUT_OD` 取同一个数，两包的 4 位语义同构）。
 *
 * **为什么不开漏就不行**：推挽输出高电平、从机（或目标芯片）同时拉低 ⇒ 对灌电流。
 * 所以这里**没有"退化回推挽"的分支** —— 要么按手册配 CTL=01，要么调用方根本不该用。
 *
 * **读回**走 `zl_gpio_read_pin` → `GPIOx_ISTAT`（§7.5.3 印刷 p.114：0=低、1=高）：
 * 开漏写 1 = 释放总线（靠外部上拉），此时 ISTAT 读到的是**线上真实电平**（不是 OCTL 锁存值）
 * —— 这正是 SWD/JTAG 这类双向线要的语义。 */
void zl_gpio_init_pin_od(uint8_t port, uint8_t bit) {
  gpio_clock_on(port);
  ctl_write(port, bit, 0x6u); /* CTL=01 开漏 + MD=10 2MHz（UM §7.5.1 p.112-113） */
}

void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value) {
  __typeof__(*ZL_GPIOA) *g = port_of(port);
  /* BOP：低 16 位置位、高 16 位复位（单次写，不做 read-modify-write） */
  g->BOP = value ? (1u << bit) : (1u << (bit + 16u));
}

void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull) {
  gpio_clock_on(port);
  /* CNF=10（0b10）+ MODE=00 ⇒ 上/下拉输入（上下拉由 OCTL 位选）；CNF=01 ⇒ 浮空输入 */
  ctl_write(port, bit, (pull == ZL_PULL_NONE) ? 0x4u : 0x8u);
  if (pull == ZL_PULL_NONE) {
    return;
  }
  __typeof__(*ZL_GPIOA) *g = port_of(port);
  if (pull == ZL_PULL_UP) {
    g->BOP = (1u << bit);
  } else {
    g->BOP = (1u << (bit + 16u));
  }
}

uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit) {
  __typeof__(*ZL_GPIOA) *g = port_of(port);
  return (uint8_t)((g->ISTAT >> bit) & 1u); /* ISTAT = 输入状态（不是 OCTL 锁存值） */
}

/* ══ §3 USART0（轮询档，8N1）══════════════════════════════════════════════════
 *
 * **为什么是 USART0 / PA9 / PA10**（不是按 STM32F1 的 USART1 类推 —— 这颗的编号从 0 起）：
 *   - USART0 基址 `0x4001 3800`：UM Rev1.5 **§16.4 p.324** 原文
 *     「USART0 base address: 0x4001 3800」（生成的 `registers.h` 的 `ZL_USART0` 同值）；
 *   - PA9 = USART0_TX、PA10 = USART0_RX：UM **Table 7-6 p.108** 的 `USART0_REMAP = 0` 行；
 *     Datasheet Rev2.3 **Table 2-6 印刷 p.30** 的 LQFP48 第 30/31 脚；
 *   - 时钟：`RCU_APB2EN` 的 **USART0EN = bit14**：UM **§5.3.7 p.82**（寄存器 @offset 0x18）；
 *   - 该外设挂在 **APB2**：同页把 USART0EN 列在 APB2 enable register；Figure 5-2 p.63 的
 *     时钟树写明 APB2 预分频复位为 /1 ⇒ **PCLK2 = CK_AHB = CK_SYS**（本包不动 AHB/APB
 *     预分频，见 §1 的时钟小节）。APB1 才是 /2 的那条（USART1/2 在 APB1）。
 *
 * 寄存器位（全部逐条来自 UM，不照抄 ST 的位号 —— 虽然 GD 与 STM32F1 同代、布局同构）：
 *   STAT @0x00（§16.4.1 p.324-326，复位值 0x0000 00C0）：TBE=7、TC=6、RBNE=5、
 *     IDLEF=4、ORERR=3、NERR=2、FERR=1、PERR=0；
 *   DATA @0x04（§16.4.2 p.326）：DATA[8:0]；
 *   BAUD @0x08（§16.4.3 p.326-327）：INTDIV[15:4] + FRADIV[3:0]，**UEN=1 时不许写**；
 *   CTL0 @0x0C（§16.4.4 p.327-329，复位值 0）：UEN=13、WL=12、PCEN=10、PM=9、TEN=3、REN=2；
 *   CTL1 @0x10（§16.4.5 p.329，复位值 0）：STB[13:12] = 00 表示 1 个停止位；
 *   CTL2 @0x14（§16.4.6 p.330-332，复位值 0）。
 *
 * 引脚配置（UM §7.5.1 p.111-113）：每脚 4 位 = `MD[1:0]`（低 2 位）+ `CTL[1:0]`（高 2 位）；
 * 输出模式 `MD=11`（50MHz）+ `CTL=10`（AFIO 推挽）⇒ **0xB**；输入模式 `MD=00` +
 * `CTL=01`（浮空输入）⇒ **0x4**。与 STM32F1 的 CRL/CRH 编码**数值相同**（同代 IP），
 * 但这里写的是 GD 手册的字段名与页码。
 *
 * 取向（**阻塞有界**）：每个等待点都用 `ZL_HW_TIMEOUT`（= 1,000,000 次轮询，
 * 见 `zl_rt.h`）计数；到点 `zl_panic` 点名是哪个位没来（TBE / TC），**不死等**。 */

#define ZL_GD32_USART_STAT_TBE (1u << 7)  /* UM §16.4.1 p.324 */
#define ZL_GD32_USART_STAT_TC (1u << 6)   /* UM §16.4.1 p.325 */
#define ZL_GD32_USART_STAT_RBNE (1u << 5) /* UM §16.4.1 p.325 */
#define ZL_GD32_USART_STAT_ERR_MASK 0xFu  /* PERR|FERR|NERR|ORERR（bit0..3） */

#define ZL_GD32_USART_CTL0_UEN (1u << 13) /* UM §16.4.4 p.327 */
#define ZL_GD32_USART_CTL0_TEN (1u << 3)  /* UM §16.4.4 p.328 */
#define ZL_GD32_USART_CTL0_REN (1u << 2)  /* UM §16.4.4 p.328 */

/* USART0 的时钟：本包的时钟树只把 CK_SYS 切到 HXTAL（或回退 IRC8M），**不动 AHB/APB
 * 预分频**（复位全 /1，Figure 5-2 p.63）⇒ PCLK2 = 板级 `[clock]` 的 sysclk_hz。
 * 没有板级 `[clock]` 时构建期已拦（`ZL_CHIP_REQUIRES_BOARD_CLOCK`，E9104），
 * 这里是防御性停机（不拿一个猜的时钟去算波特率）。 */
static uint32_t zl_gd32_pclk2(void) {
#ifdef ZL_CLOCK_SYSCLK_HZ
  return ZL_CLOCK_SYSCLK_HZ;
#else
  zl_panic("GD32VF103 USART0：没有板级 [clock]（PCLK2 未知，算不出 BAUD）");
  return 0u;
#endif
}

/* 引脚 → USART0（只认默认映射 PA9/PA10；USART0_REMAP=1 的 PB6/PB7 未实现，不猜） */
static zl_usart0_t *zl_gd32_usart_of(uint8_t port, uint8_t bit) {
  if (port == ZL_PORT_A && (bit == 9u || bit == 10u)) {
    return ZL_USART0;
  }
  return 0;
}

/* 把 USART0 的两个脚配好：PA9 = AFIO 推挽输出（0xB）、PA10 = 浮空输入（0x4）。
 * 两个脚一起配（与 STM32F103 包同一取向：板级把 Uart 绑在 TX 或 RX 任一脚都该能用）。 */
static void zl_gd32_usart_gpio(void) {
  gpio_clock_on(ZL_PORT_A);
  ctl_write(ZL_PORT_A, 9u, 0xBu);  /* MD=11(50MHz) + CTL=10(AFIO 推挽) */
  ctl_write(ZL_PORT_A, 10u, 0x4u); /* MD=00(输入) + CTL=01(浮空) */
}

void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  zl_usart0_t *u = zl_gd32_usart_of(port, bit);
  uint32_t baud_reg;
  if (u == 0) {
    zl_panic("GD32VF103 USART0：不是本包实现的串口引脚（TX=PA9 / RX=PA10，UM Table 7-6 p.108）");
  }
  if (baud == 0u) {
    zl_panic("GD32VF103 USART0：波特率不能为 0");
  }
  /* 先把波特率算出来并校验（不碰硬件）：不可表示时**一个寄存器都不写**，只点名停机。 */
  baud_reg = zl_gd32_usart_baud(zl_gd32_pclk2(), baud);
  if (baud_reg == 0u || baud_reg > 0xFFFFu) {
    zl_panic("GD32VF103 USART0：波特率不可表示（BAUD 的 INTDIV 超出 12 位：太快或太慢）");
  }

  /* 时钟：GPIOA（bit2）与 USART0（bit14）都在 RCU_APB2EN（UM §5.3.7 p.82） */
  ZL_RCU->APB2EN |= ZL_RCU_APB2EN_PA | ZL_RCU_APB2EN_USART0;
  zl_gd32_usart_gpio();

  /* 顺序照 UM §16.3.3 p.313 的发送流程与 §16.4.3 p.326 的限制：
   * UEN=0 → 写 BAUD/CTL1/CTL2（帧格式）→ TEN/REN → UEN=1。 */
  u->CTL0 = 0u;                    /* UEN=0：允许改 BAUD/帧格式 */
  u->BAUD = baud_reg;              /* INTDIV[15:4] + FRADIV[3:0]（§16.4.3 p.327） */
  u->CTL1 = 0u;                    /* STB[13:12]=00 ⇒ 1 个停止位（§16.4.5 p.329） */
  u->CTL2 = 0u;                    /* 无流控/DMA/半双工（§16.4.6 p.330） */
  /* 清复位残留的错误标志：PERR/FERR/NERR/ORERR 的清除序列是「读 STAT 再读 DATA」
   * （UM §16.4.1 p.325-326）。此时 UEN=0、接收器未开，读 DATA 不会丢掉有用的字节。 */
  (void)u->STAT;
  (void)u->DATA;
  /* WL=0（8 位数据）、PCEN=0（无校验）、TEN=1、REN=1、UEN=1 ⇒ 8N1（UM p.327-328） */
  u->CTL0 = ZL_GD32_USART_CTL0_UEN | ZL_GD32_USART_CTL0_TEN | ZL_GD32_USART_CTL0_REN;
}

/* ── 逐字节接收（语言层 `Uart.read()`）：打开 **RBNE/ORERR 中断** ＋ 登记 USART0 中断 ──
 *
 * 出处：UM Rev1.5 **§16.4.4 印刷 p.327-328**：`USART_CTL0`（@0x0C，复位 0）**bit5 =
 * RBNEIE**（"Read data buffer not empty interrupt and overrun error interrupt enable"：
 * RBNE **或** ORERR 置位就进中断）、bit2 = REN（接收使能）、bit13 = UEN。
 * 本函数不重配帧格式/波特率 —— 那些由 `zl_uart_init_pin` 按同一条 8N1 路径做完。
 * 中断号 `ZL_IRQ_USART0 = 56` 来自生成的 `interrupts.h`（厂商 `IRQn_Type` 与 SVD 一致）。
 *
 * 为什么要中断（`docs/22` H9）：真机档的 main 循环每 1 ms 才跑一拍，115200 下每毫秒
 * 来约 11 个字节；**轮询 + 32 B 行缓冲**在连续流量下会丢字节（`read()` 甚至拿不到，
 * 因为字节先被 `uart_drain()` 收进了行缓冲）。逐字节模式下改由中断把 DATA 搬进
 * 运行时的 128 B 环（每句柄），`read()` 从环里取 —— 与 AVR 后端同一个模型。
 *
 * 运行时的 `zl_uart_rx_isr()` 是**目标无关**的：它遍历已安装驱动的句柄、用本包的
 * `zl_uart_rx_byte_pin`（读 STAT+DATA，清 RBNE）把硬件抽干。所以芯片包这边只需要
 * "开 RBNEIE + 把中断号接到它"。
 *
 * **条件编译**：只在 `-DZL_HAS_UART_RX_RING=1`（`zl build` 在"程序真的逐字节读串口"
 * 且本包声明了本函数时才加）下编 —— 否则这个强符号会引用运行时的 `zl_uart_rx_isr`，
 * 而那个函数同样只在宏开着时才存在 ⇒ 会把"不用 read() 的程序"也拖成链接失败。
 * 不用 `read()` 的程序因此**一个字节的代码与 RAM 都不多**。 */
#ifdef ZL_HAS_UART_RX_RING
void zl_uart_rx_init_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  zl_usart0_t *u;
  zl_uart_init_pin(port, bit, baud); /* 同一条 8N1 配置（UEN/TEN/REN 都在里面） */
  u = zl_gd32_usart_of(port, bit);
  if (u == 0) {
    return; /* 上面已经点名停机过；这里只是防御（保持"不静默"） */
  }
  u->CTL0 |= (1u << 5); /* RBNEIE=1（UM §16.4.4 印刷 p.328） */
  /* `zl_rt_register_irq` 会调用本包的 `zl_chip_irq_route_enable`（ECLIC 的 IE 置位） */
  zl_rt_register_irq(ZL_IRQ_USART0, zl_uart_rx_isr);
}
#endif /* ZL_HAS_UART_RX_RING */

void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  zl_usart0_t *u = zl_gd32_usart_of(port, bit);
  uint32_t baud_reg;
  uint32_t ctl0;
  uint32_t n;
  if (u == 0) {
    zl_panic("GD32VF103 USART0：不是本包实现的串口引脚（TX=PA9 / RX=PA10）");
  }
  if (baud == 0u) {
    zl_panic("GD32VF103 USART0：波特率不能为 0");
  }
  baud_reg = zl_gd32_usart_baud(zl_gd32_pclk2(), baud);
  if (baud_reg == 0u || baud_reg > 0xFFFFu) {
    zl_panic("GD32VF103 USART0：波特率不可表示（BAUD 的 INTDIV 超出 12 位）");
  }
  /* UM §16.4.3 p.326 原文「The software must not write this register when the USART is
   * enabled (UEN=1)」—— 与 STM32F1 直接写 BRR 不同，这里必须先等发送完成、
   * 清 UEN、写 BAUD、再恢复 CTL0。等待同样有界（TC 不来就点名停机）。 */
  n = ZL_HW_TIMEOUT;
  while ((u->STAT & ZL_GD32_USART_STAT_TC) == 0u && n > 0u) {
    n--;
  }
  if (n == 0u) {
    zl_panic("GD32VF103 USART0：改波特率前等发送完成超时（STAT.TC 不置位）");
  }
  ctl0 = u->CTL0;
  u->CTL0 = ctl0 & ~ZL_GD32_USART_CTL0_UEN;
  u->BAUD = baud_reg;
  u->CTL0 = ctl0;
}

int zl_uart_tx_ready_pin(uint8_t port, uint8_t bit) {
  zl_usart0_t *u = zl_gd32_usart_of(port, bit);
  if (u == 0) {
    return -1;
  }
  return (u->STAT & ZL_GD32_USART_STAT_TBE) != 0u ? 1 : 0;
}

int zl_uart_rx_ready_pin(uint8_t port, uint8_t bit) {
  zl_usart0_t *u = zl_gd32_usart_of(port, bit);
  if (u == 0) {
    return -1;
  }
  return (u->STAT & ZL_GD32_USART_STAT_RBNE) != 0u ? 1 : 0;
}

void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte) {
  zl_usart0_t *u = zl_gd32_usart_of(port, bit);
  uint32_t n;
  if (u == 0) {
    zl_panic("GD32VF103 USART0：不是本包实现的串口引脚（TX=PA9 / RX=PA10）");
  }
  /* UM §16.3.3 p.313 的第 7-8 步：**先等 TBE=1，再写 DATA**。
   * TBE 由写 DATA 清 0、数据进移位寄存器后由硬件置 1（§16.4.1 p.324）。 */
  n = ZL_HW_TIMEOUT;
  while ((u->STAT & ZL_GD32_USART_STAT_TBE) == 0u && n > 0u) {
    n--;
  }
  if (n == 0u) {
    zl_panic("GD32VF103 USART0：发送超时（STAT.TBE 不置位，1,000,000 次轮询）");
  }
  u->DATA = (uint32_t)byte & 0x1FFu; /* DATA[8:0]（UM §16.4.2 p.326） */
}

/* 发送完成：等 **TC**（不是 TBE —— TBE 只表示数据寄存器空，最后一个字节可能还在
 * 移位寄存器里）。UM §16.3.3 p.313 原文「It is necessary to wait for the TC bit to be
 * asserted before disabling the USART or entering the power saving mode」。 */
void zl_uart_tx_flush_pin(uint8_t port, uint8_t bit) {
  zl_usart0_t *u = zl_gd32_usart_of(port, bit);
  uint32_t n;
  if (u == 0) {
    zl_panic("GD32VF103 USART0：不是本包实现的串口引脚（TX=PA9 / RX=PA10）");
  }
  n = ZL_HW_TIMEOUT;
  while ((u->STAT & ZL_GD32_USART_STAT_TC) == 0u && n > 0u) {
    n--;
  }
  if (n == 0u) {
    zl_panic("GD32VF103 USART0：发送完成超时（STAT.TC 不置位，1,000,000 次轮询）");
  }
}

int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit) {
  zl_usart0_t *u = zl_gd32_usart_of(port, bit);
  if (u == 0) {
    return -1;
  }
  if ((u->STAT & ZL_GD32_USART_STAT_RBNE) == 0u) {
    return -1;
  }
  return (int)(u->DATA & 0x1FFu);
}

int zl_uart_error_bits_pin(uint8_t port, uint8_t bit) {
  zl_usart0_t *u = zl_gd32_usart_of(port, bit);
  if (u == 0) {
    return -1;
  }
  /* STAT 的低 4 位：PERR(0) FERR(1) NERR(2) ORERR(3) —— 与 `zl_uart_hooks.error_bits`
   * 约定的 bit0 校验 / bit1 帧 / bit2 噪声 / bit3 溢出**同名同位**（UM p.326）。 */
  return (int)(u->STAT & ZL_GD32_USART_STAT_ERR_MASK);
}

/* 清错误位：UM p.325-326 三条（IDLEF/ORERR/NERR/FERR）都写「read STAT and DATA
 * registers one by one」，PERR 写「read STAT, and then read or write DATA」。
 * 代价：读 DATA 会顺带丢掉一个已收字节 —— 所以只在这里做，不在读字节的路径上偷偷清。 */
void zl_uart_clear_errors_pin(uint8_t port, uint8_t bit) {
  zl_usart0_t *u = zl_gd32_usart_of(port, bit);
  if (u == 0) {
    zl_panic("GD32VF103 USART0：不是本包实现的串口引脚（TX=PA9 / RX=PA10）");
  }
  (void)u->STAT;
  (void)u->DATA;
}
