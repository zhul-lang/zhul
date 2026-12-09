/* gigadevice/gd32f103c8t6 驱动实现（**手写**）
 *
 * GigaDevice 的寄存器是 STM32F1 那一代的**布局**、GD 自己的**名字**：
 *   RCU（复位与时钟单元）＝ ST 的 RCC；GPIO 的 `CTL0`/`CTL1`＝CRL/CRH、
 *   `ISTAT`＝IDR、`OCTL`＝ODR、`BOP`＝BSRR；`USART0`＝ST 的 USART1
 *   （`STAT`/`DATA`/`BAUD`/`CTL0` ＝ SR/DR/BRR/CR1）。地址与偏移逐个相同。
 *
 * ── 出处（每个数值都可核对）────────────────────────────────────────────────
 *
 * 位号/偏移优先以**生成物**为准：`registers.h`（由包内 `vendor/GD32F10x_MD.svd`
 * 生成）。SVD 只出**外设/寄存器/字段**，不出"某个位是什么意思"⇒ 语义逐条来自
 * **GD32F10x User Manual Rev2.5**（PDF SHA-256 与 URL 见同目录 SOURCE），
 * 注释里的 `UM p.NN` 就是那份 PDF 的**印刷页码**（与 pdf 页序一致，本文件写作时核对过）：
 *
 *   · RCU_CTL   HXTALEN=16 / HXTALSTB=17 / PLLEN=24 / PLLSTB=25   UM §5.3.1 p.88-89
 *   · RCU_CFG0  SCS[1:0] / SCSS[3:2] / AHBPS[7:4] / APB1PSC[10:8] /
 *               APB2PSC[13:11] / PLLSEL=16 / PREDV0=17 /
 *               PLLMF[3:0]=21:18 / PLLMF[4]=27                    UM §5.3.2 p.90-92
 *   · RCU_APB2EN/APB1EN 偏移 0x18/0x1C；GPIOAEN=2、USART0EN=14、
 *               USART1EN=17、USART2EN=18                         UM §5.3.7-8 p.102-106
 *   · GPIOx_CTL0/CTL1 每脚 4 位：`CTL[1:0]` @3:2（高）＋ `MD[1:0]` @1:0（低）；
 *               输入 MD=00：CTL 00 模拟 / 01 浮空 / **10 上拉或下拉**；
 *               输出 MD>0：CTL 00 推挽 / **01 开漏** / 10 复用推挽 / 11 复用开漏；
 *               MD：01=10MHz、**10=2MHz**、11=50MHz；上下拉由 **OCTL** 位选
 *               （1 = 上拉、0 = 下拉）                          UM §7.5.1 p.169-172
 *               `ISTAT`@0x08（输入状态，不是 OCTL 锁存值）、`OCTL`@0x0C、
 *               `BOP`@0x10（低 16 位置位 / 高 16 位复位）        UM §7.5.3-7.5.5 p.172-173
 *   · USART_STAT TBE=7 / TC=6 / RBNE=5 / ORERR=3 / NERR=2 / FERR=1 / PERR=0；
 *               复位值 0x0000 00C0（TBE 与 TC 复位为 1）         UM §16.4.1 p.463-465
 *               `DATA[8:0]` @0x04、`BAUD` @0x08（INTDIV[15:4]+FRADIV[3:0]，
 *               **UEN=1 时不许写**）、`CTL0` @0x0C（UEN=13 / WL=12 / PCEN=10 /
 *               TEN=3 / REN=2）                                  UM §16.4.2-4 p.464-466
 *               `USARTDIV = PCLK/(16×Baud)`                      UM §16.3.2 式 16-1 p.451
 *   · 外设基址 RCU 0x4002 1000（UM §2.3 p.38）、GPIOA/B/C 0x4001 0800/0C00/1000
 *               （UM §2.3 p.39）、USART0/1/2 0x4001 3800 / 0x4000 4400 / 0x4000 4800
 *               （UM §16.4 p.463）
 *
 * ── 与 STM32F103 逐条对照（"能复用就复用"的依据，不是"抄"）───────────────────
 *
 * 同（数值逐条相同）：GPIO 4 位编码 0x2/0x6/0x4/0x8/0xB/0xF；USART 的 STAT/CTL0 位号；
 *   `BRR = round(PCLK/baud)` 的编码；APB 预分频字段；RCU/RCC 的 CTL/CFG0 位号。
 * 异（会造成"编得过、上板错"的两处）：
 *   ① **PLL 倍频 5 位**：GD 的 `PLLMF[4]` 在 bit27（STM32F1 没有这一位，×16 到顶），
 *      且 108MHz = `HXTAL/2 × 27`（PREDV0=1 + PLLMF=27）。ST 的公式 `(mul-2)<<18`
 *      在 GD 上只对 ×2…×16 成立；
 *   ② **改波特率必须先清 UEN**（GD 手册明说 UEN=1 时不许写 BAUD；STM32F1 允许直接写）。
 *
 * ── 寄存器访问的**唯一入口**（`ZL_HW_R` / `ZL_HW_W`）──────────────────────────
 *
 * 真机档：展开成一次 `*(volatile uint32_t *)…` 访存，clang 生成的就是 LDR/STR，零开销。
 * 宿主档：`crates/zl/tests/hal_gd32f103.rs` 的夹具把这两个宏指向"假寄存器文件 + 设备模型"
 * （`crates/zl/tests/fixtures/hal_gd32f103_fake.c`），于是**本文件的真实现**在开发机上被
 * 逐字节断言（时钟配置位、GPIO 的 4 位编码、USART 的 BAUD/DATA 与错误路径）。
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

/* ── RCU_CTL（UM §5.3.1 p.88-89） ── */
#define ZL_RCU_CTL_HXTALEN (1u << 16)  /* 外部 4~16MHz 晶振使能 */
#define ZL_RCU_CTL_HXTALSTB (1u << 17) /* 晶振稳定标志 */
#define ZL_RCU_CTL_PLLEN (1u << 24)
#define ZL_RCU_CTL_PLLSTB (1u << 25)

/* ── RCU_CFG0（UM §5.3.2 p.90-92） ── */
#define ZL_RCU_CFG0_SCS_MASK 0x3u        /* SCS[1:0]：00 IRC8M / 01 HXTAL / 10 PLL */
#define ZL_RCU_CFG0_SCS_HXTAL 0x1u       /* 01 = CK_HXTAL（p.92） */
#define ZL_RCU_CFG0_SCS_PLL 0x2u         /* 10 = CK_PLL（p.92） */
#define ZL_RCU_CFG0_SCSS_MASK (0x3u << 2) /* SCSS[1:0]：硬件回读当前源 */
#define ZL_RCU_CFG0_AHB_MASK (0xFu << 4)  /* AHBPSC[3:0]，0xxx = /1 */
#define ZL_RCU_CFG0_APB1_MASK (0x7u << 8)
#define ZL_RCU_CFG0_APB1_DIV2 (0x4u << 8) /* 100 = CK_AHB/2（p.92） */
#define ZL_RCU_CFG0_APB2_MASK (0x7u << 11)
#define ZL_RCU_CFG0_PLLSEL_HXTAL (1u << 16) /* 1 = HXTAL 作为 PLL 源（p.91） */
#define ZL_RCU_CFG0_PREDV0_DIV2 (1u << 17)  /* 1 = PREDV0 输入 /2（p.91） */
#define ZL_RCU_CFG0_PLLMF_LOW_MASK (0xFu << 18)
#define ZL_RCU_CFG0_PLLMF4 (1u << 27) /* PLLMF[4]（p.90） */

/* 等某个寄存器的某些位全部置位；超时就点名停机（启动阶段没有可用时钟不能继续跑）。
 * 上限 ZL_HW_TIMEOUT（zl_rt.h）—— 不是死等。 */
static void wait_bits(volatile uint32_t *reg, uint32_t mask, const char *msg) {
  uint32_t n = ZL_HW_TIMEOUT;
  while ((ZL_R(*reg) & mask) != mask) {
    if (--n == 0u) {
      zl_panic(msg);
    }
  }
}

/* ── 纯换算：USART 波特率（UM §16.3.2 式 16-1 p.451 + §16.4.3 p.465-466）────────
 *
 * USARTDIV = PCLK/(16×Baud)，寄存器里是 INTDIV[15:4]（整数部分）与 FRADIV[3:0]
 * （小数部分，1/16 步进）⇒ 整个 16 位字段的数值 = round(PCLK/Baud)。
 * 例：8MHz、115200 ⇒ 69.44 ⇒ 69 = 0x045（INTDIV=4、FRADIV=5 ⇒ 4.3125）。
 * 不可表示（baud=0 / 太小 / 大到 16 位放不下）返回 0 —— 调用方点名停机。 */
uint32_t zl_gd32_usart_baud(uint32_t pclk_hz, uint32_t baud) {
  uint32_t div;
  if (baud == 0u || pclk_hz == 0u) {
    return 0u;
  }
  div = (pclk_hz + baud / 2u) / baud; /* 四舍五入；baud/2 不会溢出（baud ≤ 2^32/2） */
  /* USARTDIV ≥ 1 ⇒ BRR ≥ 16：16 倍过采样下最高波特率就是 PCLK/16（UM §16.3.2 p.450-451
   * 的 /16 与 USARTDIV 定义）。div < 16 意味着请求的波特率超过 PCLK/16，
   * 写进 BAUD 只会得到"一个更慢的波特率"，不是请求值 ⇒ 判为不可表示、点名停机。 */
  if (div < 16u || div > 0xFFFFu) {
    return 0u;
  }
  return div;
}

/* ── 纯换算：PLL 倍频（UM §5.3.2 p.90-91 的编码表 + 官方 system_clock_108m_hxtal）──
 *
 * 5 位 PLLMF 的编码不是"倍频数 − 2"到顶：`00000…01110` = ×2…×16，
 * `01111` **重复** ×16，`10000…11111` = ×17…×32（官方头文件 `RCU_PLL_MUL16 =
 * CFG0_PLLMF(14)`、`RCU_PLL_MUL17 = PLLMF_4 | CFG0_PLLMF(0)`、`RCU_PLL_MUL27 =
 * PLLMF_4 | CFG0_PLLMF(10)` 与这张表逐条对上）。高 1 位在 bit27、低 4 位在 21:18。 */
uint8_t zl_gd32_pllmf_bits(uint8_t pllmf, uint32_t *bits) {
  uint32_t code;
  if (bits == 0 || pllmf < 2u || pllmf > 32u) {
    return 0u;
  }
  code = (pllmf <= 16u) ? (uint32_t)(pllmf - 2u) : (uint32_t)(pllmf - 1u);
  *bits = ((code & 0xFu) << 18) | ((code >> 4) != 0u ? ZL_RCU_CFG0_PLLMF4 : 0u);
  return 1u;
}

/* 由 HSE 与目标 SYSCLK 反推 PLL 配置（支持半整数比 ⇒ 108MHz/8MHz = 13.5）：
 *   整数比 ⇒ PREDV0 不分频、PLLMF = 比；
 *   半整数比 ⇒ PREDV0 分频 2、PLLMF = 2×比（8MHz/2 × 27 = 108MHz，官方写法）。
 * 比 < 2（直连）或 > 32（超出 PLL 范围）⇒ 返回 0。 */
uint8_t zl_gd32_pll_cfg(uint32_t hse_hz, uint32_t sysclk_hz, uint8_t *prediv, uint8_t *pllmf) {
  uint32_t mul;
  uint8_t pd;
  if (hse_hz == 0u || sysclk_hz == 0u || prediv == 0 || pllmf == 0) {
    return 0u;
  }
  if (sysclk_hz % hse_hz == 0u) {
    mul = sysclk_hz / hse_hz;
    pd = 0u;
  } else if ((sysclk_hz * 2u) % hse_hz == 0u) {
    mul = (sysclk_hz * 2u) / hse_hz;
    pd = 1u;
  } else {
    return 0u;
  }
  if (mul < 2u || mul > 32u) {
    return 0u;
  }
  *prediv = pd;
  *pllmf = (uint8_t)mul;
  return 1u;
}

/* ── 时钟树（接管运行时的 `zl_clock_init`；UM §5.3.1-§5.3.2 p.88-92）──────────
 *
 * 顺序与官方 `system_gd32f10x.c` 的 `system_clock_108m_hxtal()` 一致：
 *   ① 使能 HXTAL 并等 HXTALSTB；
 *   ② AHB /1、APB2 /1、APB1 /2（CK_APB1 ≤ 60MHz ⇒ 108/2 = 54MHz 合法）；
 *   ③ 系统时钟 = HXTAL 直连（SCS=01）**或** HXTAL→PLL（PLLSEL=1、PREDV0、PLLMF）；
 *   ④ 切 SCS 后读 **SCSS** 确认真的切过去了（UM p.92：切换有延迟，必须读 SCSS）。
 *
 * **Flash 等待周期不写**：GD32F103 数据手册 §1 p.7 原文「operating at 108 MHz
 * frequency with Flash accesses zero wait states」，官方 system 文件也**完全不碰**
 * FMC_WS ⇒ 复位值 0（UM §2.4.1 p.56：WSCNT=000 = 0 等待）就是目标值。
 * （写 1/2 个等待周期只会变慢；WSCNT 的 011~111 是保留值，写了没有意义。） */
__attribute__((noinline)) void zl_clock_init(void) {
#ifdef ZL_CLOCK_HSE_HZ
  const uint32_t hse = (uint32_t)ZL_CLOCK_HSE_HZ;
  const uint32_t sysclk = (uint32_t)ZL_CLOCK_SYSCLK_HZ;
  uint32_t cfg;
  uint32_t n;
  uint32_t pllbits = 0u;
  uint8_t prediv = 0u;
  uint8_t pllmf = 0u;

  /* ① 外部晶振 */
  ZL_W(ZL_RCU->CTL, ZL_R(ZL_RCU->CTL) | ZL_RCU_CTL_HXTALEN);
  wait_bits(&ZL_RCU->CTL, ZL_RCU_CTL_HXTALSTB,
            "时钟：HXTAL 未起振（检查板级 [clock] 的 hse_hz 与板载晶振）");

  /* ② 预分频：AHB /1、APB2 /1、APB1 /2 */
  cfg = ZL_R(ZL_RCU->CFG0);
  cfg &= ~(ZL_RCU_CFG0_AHB_MASK | ZL_RCU_CFG0_APB2_MASK | ZL_RCU_CFG0_APB1_MASK);
  cfg |= ZL_RCU_CFG0_APB1_DIV2;

  if (sysclk == hse) {
    /* ③a HXTAL 直连：SCS=01，等 SCSS=01 */
    ZL_W(ZL_RCU->CFG0, cfg | ZL_RCU_CFG0_SCS_HXTAL);
    n = ZL_HW_TIMEOUT;
    while ((ZL_R(ZL_RCU->CFG0) & ZL_RCU_CFG0_SCSS_MASK) != (ZL_RCU_CFG0_SCS_HXTAL << 2)) {
      if (--n == 0u) {
        zl_panic("时钟：切到 HXTAL 失败（SCSS 未跟上）");
      }
    }
    return;
  }

  /* ③b PLL：先算再写（不可表示就点名停机，不写半个配置） */
  if (zl_gd32_pll_cfg(hse, sysclk, &prediv, &pllmf) == 0u ||
      zl_gd32_pllmf_bits(pllmf, &pllbits) == 0u) {
    zl_panic("时钟：PLL 倍频不可表示（HSE→SYSCLK 比须为 2..32 的整数或半整数）");
  }
  cfg |= ZL_RCU_CFG0_PLLSEL_HXTAL | pllbits;
  if (prediv != 0u) {
    cfg |= ZL_RCU_CFG0_PREDV0_DIV2;
  }
  ZL_W(ZL_RCU->CFG0, cfg); /* SCS 仍是 00（IRC8M）：PLL 还没稳住，先不切 */
  ZL_W(ZL_RCU->CTL, ZL_R(ZL_RCU->CTL) | ZL_RCU_CTL_PLLEN);
  wait_bits(&ZL_RCU->CTL, ZL_RCU_CTL_PLLSTB, "时钟：PLL 未锁定（检查 PLLMF/PREDV0 与晶振）");
  ZL_W(ZL_RCU->CFG0, (ZL_R(ZL_RCU->CFG0) & ~ZL_RCU_CFG0_SCS_MASK) | ZL_RCU_CFG0_SCS_PLL);
  n = ZL_HW_TIMEOUT;
  while ((ZL_R(ZL_RCU->CFG0) & ZL_RCU_CFG0_SCSS_MASK) != (ZL_RCU_CFG0_SCS_PLL << 2)) {
    if (--n == 0u) {
      zl_panic("时钟：切到 PLL 失败（SCSS 未跟上）");
    }
  }
#else
  /* 没有板级 [clock]：保持复位后的 IRC8M 8MHz（`ZL_CHIP_REQUIRES_BOARD_CLOCK` 已在
   * 构建期把这种工程拦下 —— 这里只是防御性分支，不猜晶振频率）。 */
#endif
}

/* ── GPIO ───────────────────────────────────────────────────────────────────
 *
 * 每根脚 4 位（UM §7.5.1 p.169-172）：高 2 位 `CTL[1:0]`、低 2 位 `MD[1:0]`
 *   0x2 = 推挽输出 2MHz（CTL=00、MD=10）
 *   0x6 = **开漏输出 2MHz**（CTL=01、MD=10）：高电平 = 释放，靠外部上拉
 *   0x4 = 浮空输入（CTL=01、MD=00）
 *   0x8 = 上/下拉输入（CTL=10、MD=00），上下拉由 **OCTL** 位选（1 上、0 下）
 *   0xB = 复用推挽 50MHz（CTL=10、MD=11）—— USART TX
 *
 * **为什么单列开漏**：1-Wire / DHT11/22 要"写 1 = 释放"，推挽输出高会与从机对灌。
 * cgen 按 `[pin.*].caps` 与 `Gpio.Output(open_drain = true)` 选函数（drivers.h 里
 * 没有 `zl_gpio_init_pin_od` 时它在**编译期** `#error` 点名）。 */
#define ZL_GPIO_CFG_OUT_PP 0x2u
#define ZL_GPIO_CFG_OUT_OD 0x6u
#define ZL_GPIO_CFG_IN_FLOAT 0x4u
#define ZL_GPIO_CFG_IN_PULL 0x8u
#define ZL_GPIO_CFG_AF_PP 0xBu

static zl_gpioa_t *port_of(uint8_t port) {
  switch (port) {
  case ZL_PORT_A:
    return ZL_GPIOA;
  case ZL_PORT_B:
    return ZL_GPIOB;
  case ZL_PORT_C:
    return ZL_GPIOC;
  default:
    zl_panic("未知 GPIO 端口（本包只声明 A/B/C；c8t6 的 LQFP48 没有 D..G 引出的脚）");
    return ZL_GPIOA; /* 到不了：zl_panic 会停机 */
  }
}

/* 使能端口时钟：RCU_APB2EN 的 GPIOAEN=2 / GPIOBEN=3 / GPIOCEN=4（UM §5.3.7 p.103；
 * 位号见生成物 `ZL_RCU_APB2EN_PA/PB/PC`） */
static void gpio_clock(uint8_t port) {
  switch (port) {
  case ZL_PORT_A:
    ZL_W(ZL_RCU->APB2EN, ZL_R(ZL_RCU->APB2EN) | ZL_RCU_APB2EN_PA);
    return;
  case ZL_PORT_B:
    ZL_W(ZL_RCU->APB2EN, ZL_R(ZL_RCU->APB2EN) | ZL_RCU_APB2EN_PB);
    return;
  case ZL_PORT_C:
    ZL_W(ZL_RCU->APB2EN, ZL_R(ZL_RCU->APB2EN) | ZL_RCU_APB2EN_PC);
    return;
  default:
    zl_panic("该端口没有 GPIO 时钟位（芯片包 [pin.*] 与驱动不一致）");
  }
}

/* 写某根脚的 4 位配置（CTL0 管 0..7、CTL1 管 8..15）—— 只改这 4 位，不做整体覆盖 */
static void ctl_write(uint8_t port, uint8_t bit, uint32_t nibble) {
  zl_gpioa_t *g = port_of(port);
  const uint8_t idx = (bit < 8u) ? bit : (uint8_t)(bit - 8u);
  const uint32_t sh = (uint32_t)idx * 4u;
  if (bit < 8u) {
    ZL_W(g->CTL0, (ZL_R(g->CTL0) & ~(0xFu << sh)) | (nibble << sh));
  } else {
    ZL_W(g->CTL1, (ZL_R(g->CTL1) & ~(0xFu << sh)) | (nibble << sh));
  }
}

void zl_gpio_init_pin(uint8_t port, uint8_t bit) {
  gpio_clock(port);
  ctl_write(port, bit, ZL_GPIO_CFG_OUT_PP);
}

void zl_gpio_init_pin_od(uint8_t port, uint8_t bit) {
  gpio_clock(port);
  ctl_write(port, bit, ZL_GPIO_CFG_OUT_OD);
}

void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull) {
  gpio_clock(port);
  ctl_write(port, bit, (pull == ZL_PULL_NONE) ? ZL_GPIO_CFG_IN_FLOAT : ZL_GPIO_CFG_IN_PULL);
  if (pull == ZL_PULL_NONE) {
    return;
  }
  /* 上下拉选择写 **OCTL**（UM §7.5.1 p.170：输入模式下 CTL=10 时由 OCTL 决定上/下拉）；
   * 走 BOP 的单次置位/复位，不读改写别的位。 */
  if (pull == ZL_PULL_UP) {
    ZL_W(port_of(port)->BOP, (1u << bit));
  } else {
    ZL_W(port_of(port)->BOP, (1u << (bit + 16u)));
  }
}

void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value) {
  /* BOP：低 16 位置位、高 16 位复位（UM §7.5.5 p.173）—— 单次写，不做 read-modify-write */
  ZL_W(port_of(port)->BOP, value ? (1u << bit) : (1u << (bit + 16u)));
}

uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit) {
  /* ISTAT = **引脚真实电平**（UM §7.5.3 p.172），不是 OCTL 锁存值 */
  return (uint8_t)((ZL_R(port_of(port)->ISTAT) >> bit) & 1u);
}

/* ── USART（UM 第 16 章 p.449-466）──────────────────────────────────────────── */
typedef struct {
  uint8_t tx_port;
  uint8_t tx_bit;
  uint8_t rx_port;
  uint8_t rx_bit;
  zl_usart0_t *usart;
  uint32_t apben_bit; /* APB2EN 或 APB1EN 里的那一位 */
  uint8_t on_apb1;    /* 1 = 挂 APB1（PCLK1），0 = 挂 APB2（PCLK2） */
} zl_uart_map_t;

/* 默认复用（数据手册 Table 2-8 印刷 p.42-43）；不做重映射 ⇒ 不碰 AFIO。
 * 时钟位：UM §5.3.7-8 p.103/106（生成物里的 `ZL_RCU_APB2EN_USART0` 等）。 */
static const zl_uart_map_t zl_uart_map[] = {
    {ZL_PORT_A, 9, ZL_PORT_A, 10, ZL_USART0, ZL_RCU_APB2EN_USART0, 0u}, /* PA9/PA10 */
    {ZL_PORT_A, 2, ZL_PORT_A, 3, ZL_USART1, ZL_RCU_APB1EN_USART1, 1u},  /* PA2/PA3 */
    {ZL_PORT_B, 10, ZL_PORT_B, 11, ZL_USART2, ZL_RCU_APB1EN_USART2, 1u}, /* PB10/PB11 */
};

/* 认 TX 或 RX 任一脚：绑在 RX 上也能用（两脚一起配，收发的都是同一路 USART） */
static const zl_uart_map_t *uart_of(uint8_t port, uint8_t bit) {
  for (unsigned i = 0; i < sizeof(zl_uart_map) / sizeof(zl_uart_map[0]); i++) {
    const zl_uart_map_t *m = &zl_uart_map[i];
    if ((m->tx_port == port && m->tx_bit == bit) || (m->rx_port == port && m->rx_bit == bit)) {
      return m;
    }
  }
  return 0;
}

static uint32_t uart_pclk(const zl_uart_map_t *m) {
  return (m->on_apb1 != 0u) ? (uint32_t)ZL_PCLK1_HZ : (uint32_t)ZL_PCLK2_HZ;
}

/* USART_STAT 位（UM §16.4.1 p.463-465）：TBE=7 发送缓冲空、TC=6 发送完成、
 * RBNE=5 接收非空、ORERR=3 溢出、NERR=2 噪声、FERR=1 帧错、PERR=0 校验错。 */
#define ZL_USART_STAT_TBE (1u << 7)
#define ZL_USART_STAT_TC (1u << 6)
#define ZL_USART_STAT_RBNE (1u << 5)
#define ZL_USART_STAT_ERR_MASK 0xFu /* bit3..0 = ORERR/NERR/FERR/PERR，与 zl_uart_hooks 同序 */

/* USART_CTL0 位（UM §16.4.4 p.466）：UEN=13 使能、TEN=3 发送、REN=2 接收 */
#define ZL_USART_CTL0_UEN (1u << 13)
#define ZL_USART_CTL0_TEN (1u << 3)
#define ZL_USART_CTL0_REN (1u << 2)

void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  const zl_uart_map_t *m = uart_of(port, bit);
  uint32_t brr;
  if (m == 0) {
    zl_panic("该引脚不是串口（USART0: TX=PA9/RX=PA10、USART1: PA2/PA3、USART2: PB10/PB11）");
  }
  if (baud == 0u) {
    zl_panic("串口波特率不能为 0");
  }
  brr = zl_gd32_usart_baud(uart_pclk(m), baud);
  if (brr == 0u) {
    zl_panic("波特率不可表示：USARTDIV 超出 16 位（太快或太慢）");
  }

  /* 引脚：TX 复用推挽（0xB）、RX 浮空输入（0x4）—— 数据手册 Table 2-8 印刷 p.42-43 */
  gpio_clock(m->tx_port);
  gpio_clock(m->rx_port);
  ctl_write(m->tx_port, m->tx_bit, ZL_GPIO_CFG_AF_PP);
  ctl_write(m->rx_port, m->rx_bit, ZL_GPIO_CFG_IN_FLOAT);

  /* 外设时钟（APB2EN 或 APB1EN） */
  if (m->on_apb1 != 0u) {
    ZL_W(ZL_RCU->APB1EN, ZL_R(ZL_RCU->APB1EN) | m->apben_bit);
  } else {
    ZL_W(ZL_RCU->APB2EN, ZL_R(ZL_RCU->APB2EN) | m->apben_bit);
  }

  /* 先关 UEN 再写 BAUD（UM §16.4.3 p.465：UEN=1 时不许写 BAUD）；
   * 清掉复位残留的错误标志（UM §16.4.1：读 STAT 再读 DATA 依次清 PERR/FERR/NERR/ORERR）；
   * 最后 UEN|TEN|REN = 8 位、无校验、1 停止位（复位值，不动 CTL1/CTL2）。 */
  ZL_W(m->usart->CTL0, 0u);
  ZL_W(m->usart->BAUD, brr);
  (void)ZL_R(m->usart->STAT);
  (void)ZL_R(m->usart->DATA);
  ZL_W(m->usart->CTL0, ZL_USART_CTL0_UEN | ZL_USART_CTL0_TEN | ZL_USART_CTL0_REN);
}

void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  const zl_uart_map_t *m = uart_of(port, bit);
  uint32_t brr;
  uint32_t ctl0;
  uint32_t n;
  if (m == 0) {
    zl_panic("该引脚不是串口（USART0: TX=PA9/RX=PA10、USART1: PA2/PA3、USART2: PB10/PB11）");
  }
  if (baud == 0u) {
    zl_panic("串口波特率不能为 0");
  }
  brr = zl_gd32_usart_baud(uart_pclk(m), baud);
  if (brr == 0u) {
    zl_panic("波特率不可表示：USARTDIV 超出 16 位（太快或太慢）");
  }
  /* 改波特率前先等 TC（最后一个字节移完），再清 UEN ⇒ 写 BAUD ⇒ 恢复 CTL0。
   * 顺序照 UM §16.4.3 p.465 的"UEN=1 时不许写"与 §16.3.3 p.451 的"关串口前等 TC"。 */
  n = ZL_HW_TIMEOUT;
  while ((ZL_R(m->usart->STAT) & ZL_USART_STAT_TC) == 0u) {
    if (--n == 0u) {
      zl_panic("串口发送完成超时（TC 不置位）");
    }
  }
  ctl0 = ZL_R(m->usart->CTL0);
  ZL_W(m->usart->CTL0, ctl0 & ~ZL_USART_CTL0_UEN);
  ZL_W(m->usart->BAUD, brr);
  ZL_W(m->usart->CTL0, ctl0);
}

int zl_uart_tx_ready_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  if (m == 0) {
    return -1;
  }
  return (ZL_R(m->usart->STAT) & ZL_USART_STAT_TBE) != 0u ? 1 : 0;
}

int zl_uart_rx_ready_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  if (m == 0) {
    return -1;
  }
  return (ZL_R(m->usart->STAT) & ZL_USART_STAT_RBNE) != 0u ? 1 : 0;
}

void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte) {
  const zl_uart_map_t *m = uart_of(port, bit);
  uint32_t n = ZL_HW_TIMEOUT;
  if (m == 0) {
    zl_panic("该引脚不是串口（USART0: TX=PA9/RX=PA10、USART1: PA2/PA3、USART2: PB10/PB11）");
  }
  while ((ZL_R(m->usart->STAT) & ZL_USART_STAT_TBE) == 0u) { /* 等 TBE */
    if (--n == 0u) {
      zl_panic("串口发送超时（TBE 不置位）");
    }
  }
  ZL_W(m->usart->DATA, byte);
}

/* 发送完成：等 **TC**（不是 TBE —— TBE 只表示 DATA 空，最后一个字节可能还在移位寄存器）。
 * 关串口 / 切 485 方向 / 复位 / 改波特率前都要等这一步（UM §16.3.3 p.451-452）。 */
void zl_uart_tx_flush_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  uint32_t n = ZL_HW_TIMEOUT;
  if (m == 0) {
    zl_panic("该引脚不是串口（USART0: TX=PA9/RX=PA10、USART1: PA2/PA3、USART2: PB10/PB11）");
  }
  while ((ZL_R(m->usart->STAT) & ZL_USART_STAT_TC) == 0u) {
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
  if ((ZL_R(m->usart->STAT) & ZL_USART_STAT_RBNE) == 0u) {
    return -1;
  }
  return (int)(ZL_R(m->usart->DATA) & 0xFFu); /* DATA[8:0]（UM §16.4.2 p.465），取低 8 位 */
}

int zl_uart_error_bits_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  if (m == 0) {
    return -1;
  }
  /* STAT：PERR(0) FERR(1) NERR(2) ORERR(3) → `zl_uart_hooks.error_bits` 的同名位约定 */
  return (int)(ZL_R(m->usart->STAT) & ZL_USART_STAT_ERR_MASK);
}

/* 清错误位：UM §16.4.1 p.463-465 的清除条件是**先读 STAT 再读 DATA**。
 * 代价：读 DATA 会顺带丢掉一个已收字节 —— 所以只在这里做，不在读字节的路径上偷偷清。 */
void zl_uart_clear_errors_pin(uint8_t port, uint8_t bit) {
  const zl_uart_map_t *m = uart_of(port, bit);
  if (m == 0) {
    zl_panic("该引脚不是串口（USART0: TX=PA9/RX=PA10、USART1: PA2/PA3、USART2: PB10/PB11）");
  }
  (void)ZL_R(m->usart->STAT);
  (void)ZL_R(m->usart->DATA);
}
