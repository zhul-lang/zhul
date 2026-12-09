/* 假外设夹具：在**宿主上真跑** GD32F103C8T6 芯片包的 `registers.c`（不是复制品、不是替身实现）。
 *
 * 编译/运行由 `crates/zl/tests/hal_gd32f103.rs` 负责（`cc -I <芯片包> -I <运行时>` + 运行）。
 *
 * 原理与 `hal_stm32f103_fake.c` 相同：`registers.c` 的每一次寄存器访问都走
 * `ZL_HW_R` / `ZL_HW_W`（真机档 = 一次 volatile 访存，零开销）。本夹具把这两个宏指向
 * 「假寄存器文件 + 设备模型」：
 *   · 地址 → RAM 里的 32 位字（按外设基址分块；未映射的地址会被**计数**并让断言红）；
 *   · RCU 写 CTL 时按位"自答"晶振/PLL 稳定标志（HXTALSTB/PLLSTB），写 CFG0 时让
 *     **SCSS 镜像 SCS**（模拟"切换瞬间完成"，从而断言的是软件写下去的值）；
 *   · USART 的 STAT/DATA/BAUD/CTL0 是一个小状态机：TBE/TC/RBNE 可注入，写 DATA 记账，
 *     **读 STAT 再读 DATA** 的清错误序列可观察，`UEN=1 时写 BAUD` 会被记下来（准则违反）。
 *
 * 断言全部打印 `PASS <名字>` / `FAIL <名字>`，最后打印 `SUMMARY pass=N fail=M unmapped=K`；
 * `main` 的返回码 = 是否有失败。Rust 侧核对 pass 数 == 期望值（避免"什么都没跑也算通过"）。
 *
 * 同一个源文件按**两个变体**编译：8MHz（板级 `[clock]` 的真实配置，HXTAL 直连）与
 * 108MHz（PLL：PREDV0=/2 + PLLMF=×27，官方 `system_clock_108m_hxtal()` 的序列）。
 * 变体差异只由 `-DZL_CLOCK_SYSCLK_HZ=` 决定 —— 断言按它分支，代码一行不改。
 */
#include <setjmp.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static int g_pass;
static int g_fail;

#define CHECK(name, cond)                                                                          \
  do {                                                                                             \
    if (cond) {                                                                                     \
      g_pass++;                                                                                     \
      printf("PASS %s\n", name);                                                                    \
    } else {                                                                                        \
      g_fail++;                                                                                     \
      printf("FAIL %s\n", name);                                                                    \
    }                                                                                               \
  } while (0)

/* ── panic 捕获（芯片包用 zl_panic 做"不静默"失败；这里把消息记下来给断言核对）── */
static jmp_buf g_panic_env;
static char g_panic_msg[256];
static int g_panic_caught;

void zl_panic(const char *msg) {
  g_panic_caught = 1;
  snprintf(g_panic_msg, sizeof(g_panic_msg), "%s", msg ? msg : "(null)");
  longjmp(g_panic_env, 1);
}

/* ── 假寄存器文件（按外设基址分块；每块 0x800 字节）──────────────────────────── */
#define SIM_WORDS 0x100u /* 每块 0x400 字节：与相邻外设的间距一致（GPIOB/GPIOC 相隔 0x400） */

typedef struct {
  uint32_t base;
  uint32_t w[SIM_WORDS];
} sim_block;

/* 外设基址：与 `registers.h` 的 `#define ZL_*` 相同（这类"地址事实"在这里再写一遍是
 * **故意的** —— 断言不能与被测对象共用同一个宏，否则宏错了两边一起错）。 */
#define BASE_RCU 0x40021000u
#define BASE_GPIOA 0x40010800u
#define BASE_GPIOB 0x40010C00u
#define BASE_GPIOC 0x40011000u
#define BASE_USART0 0x40013800u
#define BASE_USART1 0x40004400u
#define BASE_USART2 0x40004800u
#define BASE_FMC 0x40022000u

static sim_block g_blocks[] = {
    {BASE_RCU, {0}},    {BASE_GPIOA, {0}},  {BASE_GPIOB, {0}},  {BASE_GPIOC, {0}},
    {BASE_USART0, {0}}, {BASE_USART1, {0}}, {BASE_USART2, {0}}, {BASE_FMC, {0}},
};

static int g_unmapped;

/* 寄存器偏移（同样按 UM 手写一遍，见芯片包 registers.c 的页码引用） */
#define OFF_RCU_CTL 0x00u
#define OFF_RCU_CFG0 0x04u
#define OFF_RCU_APB2EN 0x18u
#define OFF_RCU_APB1EN 0x1Cu
#define OFF_GPIO_CTL0 0x00u
#define OFF_GPIO_CTL1 0x04u
#define OFF_GPIO_ISTAT 0x08u
#define OFF_GPIO_OCTL 0x0Cu
#define OFF_GPIO_BOP 0x10u
#define OFF_USART_STAT 0x00u
#define OFF_USART_DATA 0x04u
#define OFF_USART_BAUD 0x08u
#define OFF_USART_CTL0 0x0Cu
#define OFF_FMC_WS 0x00u

/* RCU_CTL 位（UM §5.3.1 p.88-89） */
#define RCU_CTL_HXTALEN (1u << 16)
#define RCU_CTL_HXTALSTB (1u << 17)
#define RCU_CTL_PLLEN (1u << 24)
#define RCU_CTL_PLLSTB (1u << 25)

/* USART_STAT 位（UM §16.4.1 p.463-465） */
#define USART_STAT_TBE (1u << 7)
#define USART_STAT_TC (1u << 6)
#define USART_STAT_RBNE (1u << 5)

typedef struct {
  int tbe;      /* 1 = 发送缓冲空（复位值 1） */
  int tc;       /* 1 = 发送完成（复位值 1） */
  int rbne;     /* 1 = 收到一个字节 */
  int rx_byte;  /* rbne=1 时 DATA 读到的值 */
  uint32_t err; /* STAT 的低 4 位 */
  uint32_t ctl0;
  uint32_t baud;
  int data_writes;
  uint32_t last_data;
  int stat_reads;
  int data_reads;
  int baud_writes;
  int baud_while_uen; /* 写 BAUD 时 UEN 还是 1 ⇒ 违反 UM §16.4.3 p.465 */
  int ctl0_writes;
} usart_model;

static usart_model g_usart[3]; /* 0=USART0, 1=USART1, 2=USART2 */

static int g_fmc_writes;

static sim_block *block_of(uint32_t addr, uint32_t *off) {
  for (unsigned i = 0; i < sizeof(g_blocks) / sizeof(g_blocks[0]); i++) {
    if (addr >= g_blocks[i].base && addr < g_blocks[i].base + SIM_WORDS * 4u) {
      *off = addr - g_blocks[i].base;
      return &g_blocks[i];
    }
  }
  return 0;
}

static int usart_index(uint32_t addr) {
  if (addr >= BASE_USART0 && addr < BASE_USART0 + 0x400u) {
    return 0;
  }
  if (addr >= BASE_USART1 && addr < BASE_USART1 + 0x400u) {
    return 1;
  }
  if (addr >= BASE_USART2 && addr < BASE_USART2 + 0x400u) {
    return 2;
  }
  return -1;
}

static uint32_t zl_sim_read(uint32_t addr) {
  uint32_t off = 0;
  sim_block *b = block_of(addr, &off);
  if (b == 0) {
    g_unmapped++;
    return 0;
  }
  const uint32_t word = b->w[off / 4u];
  const uint32_t reg = off & ~3u;

  if (b->base == BASE_RCU) {
    return word;
  }
  if (b->base == BASE_FMC && reg == OFF_FMC_WS) {
    return word;
  }
  const int ui = usart_index(addr);
  if (ui >= 0) {
    usart_model *m = &g_usart[ui];
    if (reg == OFF_USART_STAT) {
      m->stat_reads++;
      uint32_t v = m->err & 0xFu;
      if (m->tbe) {
        v |= USART_STAT_TBE;
      }
      if (m->tc) {
        v |= USART_STAT_TC;
      }
      if (m->rbne) {
        v |= USART_STAT_RBNE;
      }
      return v;
    }
    if (reg == OFF_USART_DATA) {
      m->data_reads++;
      if (m->rbne) {
        m->rbne = 0; /* RBNE 由读 DATA 清除（UM §16.4.1 p.463） */
        return (uint32_t)m->rx_byte;
      }
      return 0u;
    }
    if (reg == OFF_USART_BAUD) {
      return m->baud;
    }
    if (reg == OFF_USART_CTL0) {
      return m->ctl0;
    }
  }
  return word;
}

static void zl_sim_write(uint32_t addr, uint32_t v) {
  uint32_t off = 0;
  sim_block *b = block_of(addr, &off);
  if (b == 0) {
    g_unmapped++;
    return;
  }
  const uint32_t reg = off & ~3u;

  if (b->base == BASE_RCU && reg == OFF_RCU_CTL) {
    b->w[off / 4u] = v;
    /* 模型自答稳定标志：置了 EN 就置 STB（真芯片有延迟，软件必须等 STB —— 这里让"等"能过） */
    if ((v & RCU_CTL_HXTALEN) != 0u) {
      b->w[off / 4u] |= RCU_CTL_HXTALSTB;
    }
    if ((v & RCU_CTL_PLLEN) != 0u) {
      b->w[off / 4u] |= RCU_CTL_PLLSTB;
    }
    return;
  }
  if (b->base == BASE_RCU && reg == OFF_RCU_CFG0) {
    /* SCSS[3:2] 由硬件镜像 SCS[1:0]（模拟"切换瞬间完成"，UM p.92 说要读 SCSS 确认） */
    uint32_t val = v & ~0xCu;
    val |= (v & 0x3u) << 2;
    b->w[off / 4u] = val;
    return;
  }
  if (b->base == BASE_GPIOA || b->base == BASE_GPIOB || b->base == BASE_GPIOC) {
    if (reg == OFF_GPIO_BOP) {
      /* BOP：低 16 位置位 OCTL、高 16 位复位 OCTL（UM §7.5.5 p.173） */
      b->w[OFF_GPIO_OCTL / 4u] |= (v & 0xFFFFu);
      b->w[OFF_GPIO_OCTL / 4u] &= ~((v >> 16) & 0xFFFFu);
      b->w[off / 4u] = v; /* 也存一次原值，便于断言"单次写" */
      return;
    }
    b->w[off / 4u] = v;
    return;
  }
  if (b->base == BASE_FMC) {
    if (reg == OFF_FMC_WS) {
      g_fmc_writes++;
    }
    b->w[off / 4u] = v;
    return;
  }
  const int ui = usart_index(addr);
  if (ui >= 0) {
    usart_model *m = &g_usart[ui];
    if (reg == OFF_USART_DATA) {
      m->data_writes++;
      m->last_data = v;
      b->w[off / 4u] = v;
      return;
    }
    if (reg == OFF_USART_BAUD) {
      m->baud_writes++;
      if ((m->ctl0 & (1u << 13)) != 0u) { /* UEN=13 */
        m->baud_while_uen = 1;
      }
      m->baud = v;
      b->w[off / 4u] = v;
      return;
    }
    if (reg == OFF_USART_CTL0) {
      m->ctl0_writes++;
      m->ctl0 = v;
      b->w[off / 4u] = v;
      return;
    }
  }
  b->w[off / 4u] = v;
}

/* ── 把芯片包的真实现接到假外设上（必须在 `#include "registers.c"` 之前定义）── */
#define ZL_HW_R(addr) zl_sim_read((uint32_t)(uintptr_t)(addr))
#define ZL_HW_W(addr, val) zl_sim_write((uint32_t)(uintptr_t)(addr), (uint32_t)(val))

#include "registers.c"

/* ── 便利读取 ─────────────────────────────────────────────────────────────── */
static uint32_t rcu_ctl(void) { return g_blocks[0].w[OFF_RCU_CTL / 4u]; }
static uint32_t rcu_cfg0(void) { return g_blocks[0].w[OFF_RCU_CFG0 / 4u]; }
static uint32_t rcu_apb2en(void) { return g_blocks[0].w[OFF_RCU_APB2EN / 4u]; }
static uint32_t rcu_apb1en(void) { return g_blocks[0].w[OFF_RCU_APB1EN / 4u]; }
static uint32_t gpio_w(int blk, uint32_t off) { return g_blocks[blk].w[off / 4u]; }
static uint32_t nib(uint32_t v, unsigned bit) { return (v >> ((bit % 8u) * 4u)) & 0xFu; }

enum { BLK_RCU = 0, BLK_GPIOA = 1, BLK_GPIOB = 2, BLK_GPIOC = 3, BLK_FMC = 7 };

/* 清掉 RCU/GPIO 的记录，避免前一条用例的写入干扰后一条 */
static void reset_models(void) {
  for (unsigned i = 0; i < sizeof(g_blocks) / sizeof(g_blocks[0]); i++) {
    memset(g_blocks[i].w, 0, sizeof(g_blocks[i].w));
  }
  memset(g_usart, 0, sizeof(g_usart));
  for (unsigned i = 0; i < 3; i++) {
    g_usart[i].tbe = 1; /* 复位值：TBE=TC=1（UM §16.4.1 p.463 复位值 0x0000 00C0） */
    g_usart[i].tc = 1;
  }
  g_unmapped = 0;
  g_fmc_writes = 0;
  g_panic_caught = 0;
  g_panic_msg[0] = 0;
}

/* 跑一段可能 panic 的代码；返回 1 = 没 panic */
#define NO_PANIC(expr) (setjmp(g_panic_env) == 0 ? ((expr), 1) : 0)

int main(void) {
  /* ══ 1. 时钟树（`zl_clock_init` 由本包接管）══ */
  reset_models();
  {
    const int ok = NO_PANIC(zl_clock_init());
    CHECK("clock: 不 panic", ok);
    CHECK("clock: HXTALEN(bit16) 置位", (rcu_ctl() & RCU_CTL_HXTALEN) != 0u);
    CHECK("clock: 等过 HXTALSTB(bit17)", (rcu_ctl() & RCU_CTL_HXTALSTB) != 0u);
    CHECK("clock: APB1PSC=100 (/2)", ((rcu_cfg0() >> 8) & 0x7u) == 0x4u);
    CHECK("clock: APB2PSC=000 (/1)", ((rcu_cfg0() >> 11) & 0x7u) == 0u);
    CHECK("clock: AHBPSC=0000 (/1)", ((rcu_cfg0() >> 4) & 0xFu) == 0u);
#if ZL_CLOCK_SYSCLK_HZ == 8000000u
    /* 8MHz：HXTAL 直连（SCS=01，不过 PLL） */
    CHECK("clock[8M]: SCS=01 (CK_HXTAL)", (rcu_cfg0() & 0x3u) == 0x1u);
    CHECK("clock[8M]: SCSS 回读=01", ((rcu_cfg0() >> 2) & 0x3u) == 0x1u);
    CHECK("clock[8M]: PLLEN 未置位", (rcu_ctl() & RCU_CTL_PLLEN) == 0u);
    CHECK("clock[8M]: PLLSEL 未置位", (rcu_cfg0() & (1u << 16)) == 0u);
#else
    /* 108MHz：PREDV0=/2 + PLLMF=×27（官方 system_clock_108m_hxtal 的 4MHz×27） */
    CHECK("clock[108M]: PLLSEL=1 (HXTAL 作 PLL 源)", (rcu_cfg0() & (1u << 16)) != 0u);
    CHECK("clock[108M]: PREDV0=1 (/2)", (rcu_cfg0() & (1u << 17)) != 0u);
    CHECK("clock[108M]: PLLMF[3:0]=1010", ((rcu_cfg0() >> 18) & 0xFu) == 0xAu);
    CHECK("clock[108M]: PLLMF[4]=1 (bit27)", (rcu_cfg0() & (1u << 27)) != 0u);
    CHECK("clock[108M]: PLLEN 置位", (rcu_ctl() & RCU_CTL_PLLEN) != 0u);
    CHECK("clock[108M]: 等过 PLLSTB", (rcu_ctl() & RCU_CTL_PLLSTB) != 0u);
    CHECK("clock[108M]: SCS=10 (CK_PLL)", (rcu_cfg0() & 0x3u) == 0x2u);
    CHECK("clock[108M]: SCSS 回读=10", ((rcu_cfg0() >> 2) & 0x3u) == 0x2u);
#endif
    /* GD 数据手册 p.7：108MHz 也是 Flash 零等待 ⇒ 不写 FMC_WS（复位值 0，UM p.56） */
    CHECK("clock: 没写 FMC_WS（零等待，数据手册 p.7）", g_fmc_writes == 0);
    CHECK("clock: FMC_WS 仍是 0", gpio_w(BLK_FMC, OFF_FMC_WS) == 0u);
    CHECK("clock: 没有未映射的寄存器访问", g_unmapped == 0);
  }

  /* ══ 2. 纯换算函数 ══ */
  {
    CHECK("baud(8MHz,115200)=0x45", zl_gd32_usart_baud(8000000u, 115200u) == 0x45u);
    CHECK("baud(8MHz,9600)=0x341", zl_gd32_usart_baud(8000000u, 9600u) == 0x341u);
    CHECK("baud(4MHz,115200)=0x23", zl_gd32_usart_baud(4000000u, 115200u) == 0x23u);
    CHECK("baud(108MHz,115200)=0x3AA", zl_gd32_usart_baud(108000000u, 115200u) == 0x3AAu);
    CHECK("baud(8MHz,460800)=0x11", zl_gd32_usart_baud(8000000u, 460800u) == 0x11u);
    CHECK("baud(8MHz,921600)=0（USARTDIV<1，不可表示）",
          zl_gd32_usart_baud(8000000u, 921600u) == 0u);
    CHECK("baud(8MHz,500000)=0x10 (USARTDIV=1 边界)",
          zl_gd32_usart_baud(8000000u, 500000u) == 0x10u);
    CHECK("baud(8MHz,1000000)=0（USARTDIV<1，不可表示）",
          zl_gd32_usart_baud(8000000u, 1000000u) == 0u);
    CHECK("baud(_,0)=0", zl_gd32_usart_baud(8000000u, 0u) == 0u);
    CHECK("baud(0,_)=0", zl_gd32_usart_baud(0u, 9600u) == 0u);

    uint8_t pd = 0xAAu;
    uint8_t mul = 0xAAu;
    CHECK("pll_cfg(8M,108M)=PREDV0/2 ×27",
          zl_gd32_pll_cfg(8000000u, 108000000u, &pd, &mul) == 1u && pd == 1u && mul == 27u);
    CHECK("pll_cfg(8M,96M)=×12 不分频",
          zl_gd32_pll_cfg(8000000u, 96000000u, &pd, &mul) == 1u && pd == 0u && mul == 12u);
    CHECK("pll_cfg(8M,72M)=×9", zl_gd32_pll_cfg(8000000u, 72000000u, &pd, &mul) == 1u &&
                                  pd == 0u && mul == 9u);
    CHECK("pll_cfg(8M,104M)=×13（不是半整数比）",
          zl_gd32_pll_cfg(8000000u, 104000000u, &pd, &mul) == 1u && pd == 0u && mul == 13u);
    CHECK("pll_cfg(8M,8M)=0（直连不走 PLL）",
          zl_gd32_pll_cfg(8000000u, 8000000u, &pd, &mul) == 0u);
    CHECK("pll_cfg(8M,4M)=0（比 <2）", zl_gd32_pll_cfg(8000000u, 4000000u, &pd, &mul) == 0u);
    CHECK("pll_cfg(8M,264M)=0（比 >32）", zl_gd32_pll_cfg(8000000u, 264000000u, &pd, &mul) == 0u);
    CHECK("pll_cfg(0,72M)=0", zl_gd32_pll_cfg(0u, 72000000u, &pd, &mul) == 0u);

    uint32_t bits = 0u;
    CHECK("pllmf(27)=RCU_PLL_MUL27=0x08280000",
          zl_gd32_pllmf_bits(27u, &bits) == 1u && bits == 0x08280000u);
    CHECK("pllmf(12)=0x00280000", zl_gd32_pllmf_bits(12u, &bits) == 1u && bits == 0x00280000u);
    CHECK("pllmf(16)=0x00380000（编码 14，UM p.91 的重复 ×16 用 14）",
          zl_gd32_pllmf_bits(16u, &bits) == 1u && bits == 0x00380000u);
    CHECK("pllmf(17)=0x08000000（编码 16 ⇒ 高位置 1、低 4 位 0）",
          zl_gd32_pllmf_bits(17u, &bits) == 1u && bits == 0x08000000u);
    CHECK("pllmf(32)=0x083C0000", zl_gd32_pllmf_bits(32u, &bits) == 1u && bits == 0x083C0000u);
    CHECK("pllmf(1)=0（越界）", zl_gd32_pllmf_bits(1u, &bits) == 0u);
    CHECK("pllmf(33)=0（越界）", zl_gd32_pllmf_bits(33u, &bits) == 0u);
  }

  /* ══ 3. GPIO 的 4 位编码（UM §7.5.1 p.169-172）══ */
  reset_models();
  {
    zl_gpio_init_pin(ZL_PORT_A, 5);
    CHECK("gpio: GPIOA 时钟位 APB2EN bit2", (rcu_apb2en() & (1u << 2)) != 0u);
    CHECK("gpio: PA5 推挽输出 2MHz = 0x2", nib(gpio_w(BLK_GPIOA, OFF_GPIO_CTL0), 5) == 0x2u);

    zl_gpio_init_pin(ZL_PORT_A, 6);
    CHECK("gpio: PA6 也是 0x2", nib(gpio_w(BLK_GPIOA, OFF_GPIO_CTL0), 6) == 0x2u);
    CHECK("gpio: 写 PA6 没弄坏 PA5（只改 4 位）",
          nib(gpio_w(BLK_GPIOA, OFF_GPIO_CTL0), 5) == 0x2u);

    zl_gpio_init_pin_od(ZL_PORT_B, 12);
    CHECK("gpio: GPIOB 时钟位 APB2EN bit3", (rcu_apb2en() & (1u << 3)) != 0u);
    CHECK("gpio: PB12 开漏输出 2MHz = 0x6", nib(gpio_w(BLK_GPIOB, OFF_GPIO_CTL1), 12) == 0x6u);

    zl_gpio_init_pin_od(ZL_PORT_C, 13);
    CHECK("gpio: GPIOC 时钟位 APB2EN bit4", (rcu_apb2en() & (1u << 4)) != 0u);
    CHECK("gpio: PC13 开漏 = 0x6", nib(gpio_w(BLK_GPIOC, OFF_GPIO_CTL1), 13) == 0x6u);

    zl_gpio_init_input_pin(ZL_PORT_A, 10, ZL_PULL_NONE);
    CHECK("gpio: PA10 浮空输入 = 0x4", nib(gpio_w(BLK_GPIOA, OFF_GPIO_CTL1), 10) == 0x4u);

    zl_gpio_init_input_pin(ZL_PORT_A, 0, ZL_PULL_UP);
    CHECK("gpio: PA0 上/下拉输入 = 0x8", nib(gpio_w(BLK_GPIOA, OFF_GPIO_CTL0), 0) == 0x8u);
    CHECK("gpio: 上拉 ⇒ OCTL bit0 = 1", (gpio_w(BLK_GPIOA, OFF_GPIO_OCTL) & 1u) != 0u);
    zl_gpio_init_input_pin(ZL_PORT_A, 0, ZL_PULL_DOWN);
    CHECK("gpio: 下拉 ⇒ OCTL bit0 = 0", (gpio_w(BLK_GPIOA, OFF_GPIO_OCTL) & 1u) == 0u);

    zl_gpio_write_pin(ZL_PORT_A, 5, 1u);
    CHECK("gpio: 写高 ⇒ BOP = 1<<5（低 16 位置位）",
          gpio_w(BLK_GPIOA, OFF_GPIO_BOP) == (1u << 5));
    CHECK("gpio: 写高后 OCTL bit5 = 1", (gpio_w(BLK_GPIOA, OFF_GPIO_OCTL) & (1u << 5)) != 0u);
    zl_gpio_write_pin(ZL_PORT_A, 5, 0u);
    CHECK("gpio: 写低 ⇒ BOP = 1<<21（高 16 位复位）",
          gpio_w(BLK_GPIOA, OFF_GPIO_BOP) == (1u << 21));
    CHECK("gpio: 写低后 OCTL bit5 = 0", (gpio_w(BLK_GPIOA, OFF_GPIO_OCTL) & (1u << 5)) == 0u);

    /* 读的是 **ISTAT**（引脚真实电平），不是 OCTL 锁存值 */
    zl_gpio_write_pin(ZL_PORT_A, 5, 1u);
    g_blocks[BLK_GPIOA].w[OFF_GPIO_ISTAT / 4u] = 0u;
    CHECK("gpio: read 跟随 ISTAT（不是 OCTL）", zl_gpio_read_pin(ZL_PORT_A, 5) == 0u);
    g_blocks[BLK_GPIOA].w[OFF_GPIO_ISTAT / 4u] = (1u << 5);
    CHECK("gpio: ISTAT bit5=1 ⇒ read=1", zl_gpio_read_pin(ZL_PORT_A, 5) == 1u);
    CHECK("gpio: 别的脚不受影响", zl_gpio_read_pin(ZL_PORT_A, 6) == 0u);
    CHECK("gpio: 没有未映射的寄存器访问", g_unmapped == 0);
  }

  /* ══ 4. USART（UM 第 16 章 p.449-466）══ */
  reset_models();
  {
    const int ok = NO_PANIC(zl_uart_init_pin(ZL_PORT_A, 9, 115200u));
    CHECK("uart: init 不 panic", ok);
    CHECK("uart: GPIOA 时钟", (rcu_apb2en() & (1u << 2)) != 0u);
    CHECK("uart: USART0 时钟 APB2EN bit14", (rcu_apb2en() & (1u << 14)) != 0u);
    CHECK("uart: PA9 = 复用推挽 50MHz = 0xB", nib(gpio_w(BLK_GPIOA, OFF_GPIO_CTL1), 9) == 0xBu);
    CHECK("uart: PA10 = 浮空输入 = 0x4", nib(gpio_w(BLK_GPIOA, OFF_GPIO_CTL1), 10) == 0x4u);
#if ZL_CLOCK_SYSCLK_HZ == 8000000u
    CHECK("uart[8M]: BAUD = 0x45（8MHz/115200）", g_usart[0].baud == 0x45u);
#else
    CHECK("uart[108M]: BAUD = 0x3AA（108MHz/115200）", g_usart[0].baud == 0x3AAu);
#endif
    CHECK("uart: CTL0 = UEN|TEN|REN = 0x200C", g_usart[0].ctl0 == 0x200Cu);
    CHECK("uart: 写 BAUD 时 UEN 是 0（手册要求）", g_usart[0].baud_while_uen == 0);
    CHECK("uart: 初始化读过 STAT 再读 DATA（清错误序列）",
          g_usart[0].stat_reads >= 1 && g_usart[0].data_reads >= 1);

    /* 发字节：等 TBE 再写 DATA */
    g_usart[0].tbe = 1;
    g_usart[0].data_writes = 0;
    zl_uart_tx_byte_pin(ZL_PORT_A, 9, 0x5Au);
    CHECK("uart: tx 写 DATA = 0x5A", g_usart[0].data_writes == 1 && g_usart[0].last_data == 0x5Au);

    /* TBE 不置位 ⇒ 有界超时 + 点名，且**不写** DATA（不能"没就绪也发"） */
    g_usart[0].tbe = 0;
    g_usart[0].data_writes = 0;
    const int tx_ok = NO_PANIC(zl_uart_tx_byte_pin(ZL_PORT_A, 9, 0xA5u));
    CHECK("uart: TBE 不来 ⇒ panic（有界，不死等）", tx_ok == 0);
    CHECK("uart: TBE 不来时 DATA 一次都没写", g_usart[0].data_writes == 0);
    CHECK("uart: panic 文案点名 TBE", strstr(g_panic_msg, "TBE") != 0);
    g_usart[0].tbe = 1;

    /* 发送完成等 TC */
    g_usart[0].tc = 1;
    CHECK("uart: TC=1 时 flush 直接返回", NO_PANIC(zl_uart_tx_flush_pin(ZL_PORT_A, 9)) == 1);
    g_usart[0].tc = 0;
    CHECK("uart: TC 不来 ⇒ panic", NO_PANIC(zl_uart_tx_flush_pin(ZL_PORT_A, 9)) == 0);
    CHECK("uart: panic 文案点名 TC", strstr(g_panic_msg, "TC") != 0);
    g_usart[0].tc = 1;

    /* 收字节 */
    g_usart[0].rbne = 0;
    CHECK("uart: 无数据 ⇒ rx 返回 -1", zl_uart_rx_byte_pin(ZL_PORT_A, 9) == -1);
    g_usart[0].rbne = 1;
    g_usart[0].rx_byte = 0x3Cu;
    CHECK("uart: RBNE=1 ⇒ rx 返回 0x3C", zl_uart_rx_byte_pin(ZL_PORT_A, 9) == 0x3C);
    CHECK("uart: 读 DATA 清 RBNE（模型已清）", g_usart[0].rbne == 0);

    /* 就绪查询与错误位 */
    g_usart[0].tbe = 1;
    g_usart[0].rbne = 1;
    CHECK("uart: tx_ready=1", zl_uart_tx_ready_pin(ZL_PORT_A, 9) == 1);
    CHECK("uart: rx_ready=1", zl_uart_rx_ready_pin(ZL_PORT_A, 9) == 1);
    g_usart[0].tbe = 0;
    g_usart[0].rbne = 0;
    CHECK("uart: tx_ready=0", zl_uart_tx_ready_pin(ZL_PORT_A, 9) == 0);
    CHECK("uart: rx_ready=0", zl_uart_rx_ready_pin(ZL_PORT_A, 9) == 0);
    g_usart[0].err = 0xBu; /* ORE|NE|FE */
    CHECK("uart: error_bits = STAT[3:0]", zl_uart_error_bits_pin(ZL_PORT_A, 9) == 0xBu);
    g_usart[0].err = 0u;

    /* 清错误：读 STAT 再读 DATA（并顺带丢掉一个已收字节 —— 只在显式入口做） */
    g_usart[0].stat_reads = 0;
    g_usart[0].data_reads = 0;
    g_usart[0].rbne = 1;
    g_usart[0].rx_byte = 0x77u;
    zl_uart_clear_errors_pin(ZL_PORT_A, 9);
    CHECK("uart: clear_errors 读了 STAT", g_usart[0].stat_reads >= 1);
    CHECK("uart: clear_errors 读了 DATA", g_usart[0].data_reads >= 1);

    /* 改波特率：先等 TC、清 UEN、写 BAUD、恢复 CTL0 —— 每一拍都可断言 */
    g_usart[0].tc = 1;
    g_usart[0].baud_writes = 0;
    g_usart[0].baud_while_uen = 0;
    zl_uart_set_baud_pin(ZL_PORT_A, 9, 9600u);
    CHECK("uart: set_baud 写了 BAUD", g_usart[0].baud_writes == 1);
#if ZL_CLOCK_SYSCLK_HZ == 8000000u
    CHECK("uart[8M]: set_baud 9600 ⇒ 0x341", g_usart[0].baud == 0x341u);
#endif
    CHECK("uart: 写 BAUD 时 UEN 已清（手册要求）", g_usart[0].baud_while_uen == 0);
    CHECK("uart: set_baud 后 CTL0 恢复 UEN|TEN|REN", g_usart[0].ctl0 == 0x200Cu);
    g_usart[0].tc = 0;
    CHECK("uart: TC 不来时 set_baud 不停写 BAUD（先 panic）",
          NO_PANIC(zl_uart_set_baud_pin(ZL_PORT_A, 9, 19200u)) == 0);
    g_usart[0].tc = 1;

    /* 参数与引脚校验 */
    CHECK("uart: baud=0 ⇒ panic", NO_PANIC(zl_uart_init_pin(ZL_PORT_A, 9, 0u)) == 0);
    CHECK("uart: baud=0 的文案点名波特率", strstr(g_panic_msg, "波特率") != 0);
    CHECK("uart: 非串口脚 PA5 ⇒ panic", NO_PANIC(zl_uart_init_pin(ZL_PORT_A, 5, 9600u)) == 0);
    CHECK("uart: tx_ready 对非串口脚返回 -1", zl_uart_tx_ready_pin(ZL_PORT_A, 5) == -1);
    CHECK("uart: rx_byte 对非串口脚返回 -1", zl_uart_rx_byte_pin(ZL_PORT_A, 5) == -1);
    CHECK("uart: 没有未映射的寄存器访问", g_unmapped == 0);
  }

  /* ══ 5. USART1 / USART2（挂 APB1，PCLK1 = SYSCLK/2）══ */
  reset_models();
  {
    CHECK("uart1: PA2 初始化不 panic", NO_PANIC(zl_uart_init_pin(ZL_PORT_A, 2, 115200u)) == 1);
    CHECK("uart1: APB1EN bit17", (rcu_apb1en() & (1u << 17)) != 0u);
    CHECK("uart1: PA2 = 0xB / PA3 = 0x4",
          nib(gpio_w(BLK_GPIOA, OFF_GPIO_CTL0), 2) == 0xBu &&
              nib(gpio_w(BLK_GPIOA, OFF_GPIO_CTL0), 3) == 0x4u);
#if ZL_CLOCK_SYSCLK_HZ == 8000000u
    CHECK("uart1[8M]: PCLK1=4MHz ⇒ BAUD=0x23", g_usart[1].baud == 0x23u);
#else
    CHECK("uart1[108M]: PCLK1=54MHz ⇒ BAUD=0x1D5", g_usart[1].baud == 0x1D5u);
#endif
    CHECK("uart2: PB10 初始化不 panic", NO_PANIC(zl_uart_init_pin(ZL_PORT_B, 10, 115200u)) == 1);
    CHECK("uart2: APB1EN bit18", (rcu_apb1en() & (1u << 18)) != 0u);
    CHECK("uart2: PB10 = 0xB / PB11 = 0x4",
          nib(gpio_w(BLK_GPIOB, OFF_GPIO_CTL1), 10) == 0xBu &&
              nib(gpio_w(BLK_GPIOB, OFF_GPIO_CTL1), 11) == 0x4u);
    CHECK("uart2: 没有未映射的寄存器访问", g_unmapped == 0);
  }

  printf("SUMMARY pass=%d fail=%d unmapped=%d\n", g_pass, g_fail, g_unmapped);
  return g_fail == 0 ? 0 : 1;
}
