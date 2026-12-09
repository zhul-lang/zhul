/* 假外设夹具：在**宿主上真跑** STM32G474 芯片包（ADC1/2/3/4/5 实例）的 `registers.c`
 * （不是复制品、不是替身实现）。
 *
 * 编译/运行由 `crates/zl/tests/hal_stm32g4_adc.rs` 负责
 * （`cc -I <芯片包> -I <运行时>` + 运行结果）。做法与 `hal_esp32c3_fake.c` 同一形状：
 * 先 `#include "registers.h"` 拿类型，再把用到的外设指针 `#undef`/`#define` 重定向到 RAM 里的
 * 假寄存器数组，最后 `#include "registers.c"`（真源码）。ADC 的进度标志（EOC）由本夹具在
 * 调用前预置 —— 这是"硬件会做的事"，不是被测代码。
 *
 * 断言全部打印 `PASS <名字>` / `FAIL <名字>`，最后 `SUMMARY pass=N fail=M`；
 * Rust 侧再核对 pass 数 == 期望值，避免"什么都没跑也算通过"。
 * **真板未验证 ✗**：这里证明的是寄存器序列/换算/越界点名，不是硅上精度。
 */
#include <setjmp.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "registers.h" /* 先拿类型（include guard：后面 registers.c 里再包含是空操作） */

/* 原始 ZL_GPIOA 的表达式类型（先收成 typedef：宏重定义后不能再拿宏当类型名）。 */
typedef __typeof__(*ZL_GPIOA) zl_fake_gpio_t;

static int g_pass;
static int g_fail;

#define CHECK(name, cond)                                                                          \
  do {                                                                                             \
    if (cond) {                                                                                    \
      g_pass++;                                                                                    \
      printf("PASS %s\n", name);                                                                   \
    } else {                                                                                       \
      g_fail++;                                                                                    \
      printf("FAIL %s\n", name);                                                                   \
    }                                                                                              \
  } while (0)

static jmp_buf g_panic_env;
static char g_panic_msg[256];

void zl_panic(const char *msg) {
  snprintf(g_panic_msg, sizeof g_panic_msg, "%s", msg);
  longjmp(g_panic_env, 1);
}

#define EXPECT_PANIC(name, needle, stmt)                                                           \
  do {                                                                                             \
    g_panic_msg[0] = '\0';                                                                         \
    if (setjmp(g_panic_env) == 0) {                                                                \
      stmt;                                                                                        \
      printf("  (没有停机，消息为空)\n");                                                          \
      CHECK(name, 0);                                                                              \
    } else {                                                                                       \
      printf("  panic: %s\n", g_panic_msg);                                                        \
      CHECK(name, strstr(g_panic_msg, needle) != NULL);                                            \
    }                                                                                              \
  } while (0)

/* 假寄存器数组（只覆盖被测代码会碰的外设）。 */
static uint32_t g_adc[64];
static uint32_t g_adc2[64];
static uint32_t g_adc3[64];
static uint32_t g_adc4[64];
static uint32_t g_adc5[64];
static uint32_t g_rcc[64];
static uint32_t g_syscfg[8]; /* task-114: SYSCFG_CFGR1（BOOSTEN bit8）*/
static uint32_t g_gpioa[16];
static uint32_t g_gpiob[16];
static uint32_t g_gpioc[16];
static uint32_t g_gpiof[16];
static uint32_t g_common[16];
static uint32_t g_common345[16];

#undef ZL_ADC1
#define ZL_ADC1 ((zl_adc1_t *)(void *)g_adc)
#undef ZL_ADC2
#define ZL_ADC2 ((zl_adc1_t *)(void *)g_adc2)
#undef ZL_ADC3
#define ZL_ADC3 ((zl_adc1_t *)(void *)g_adc3)
#undef ZL_ADC4
#define ZL_ADC4 ((zl_adc1_t *)(void *)g_adc4)
#undef ZL_ADC5
#define ZL_ADC5 ((zl_adc1_t *)(void *)g_adc5)
#undef ZL_RCC
#define ZL_RCC ((zl_rcc_t *)(void *)g_rcc)
#undef ZL_SYSCFG
#define ZL_SYSCFG ((zl_syscfg_t *)(void *)g_syscfg)
#undef ZL_GPIOA
#define ZL_GPIOA ((zl_fake_gpio_t *)(void *)g_gpioa)
#undef ZL_GPIOB
#define ZL_GPIOB ((zl_fake_gpio_t *)(void *)g_gpiob)
#undef ZL_GPIOC
#define ZL_GPIOC ((zl_fake_gpio_t *)(void *)g_gpioc)
#undef ZL_GPIOF
#define ZL_GPIOF ((zl_fake_gpio_t *)(void *)g_gpiof)

/* task-68：G4 的 init 会走「校准→ADEN→等 ADRDY」，假寄存器不会自清/自置状态位，
 * 所以每次 init 前预置 EOCAL（ISR bit11）和 ADRDY（ISR bit0）。*/
static void adc_ready(uint32_t *base) {
  zl_adc1_t *a = (zl_adc1_t *)(void *)base;
  a->ISR |= (1u << 0) | (1u << 11);
}

#undef ZL_ADC12_Common
#define ZL_ADC12_Common ((zl_adc12_common_t *)(void *)g_common)
#undef ZL_ADC345_Common
#define ZL_ADC345_Common ((zl_adc12_common_t *)(void *)g_common345)

/* ── task-106 测试缝：把芯片包的 `zl_delay_us` 计数器换成宿主可跑的假模型 ──
 * 生产实现读 DWT 的 CTRL/CYCCNT/DEMCR；夹具用假计数器，于是 `zl_delay_us(20)` 在开发机上也能真跑（F103 夹具同一做法）。 */
static uint32_t g_dwt_ctrl;
static uint32_t g_demcr;
static uint32_t g_dwt_cycles;
static uint32_t g_dwt_reads;
static uint32_t g_dwt_step = 4u; /* 每次读前进的周期数；us_now 单测里设 0 以便精确控制 */
static uint32_t zl_sim_cycles(void) {
  g_dwt_reads++;
  g_dwt_cycles += g_dwt_step; /* 默认每读 +4 个内核周期（模拟 CYCCNT 在走）*/
  return g_dwt_cycles;
}
#define ZL_DELAY_DWT_CTRL (g_dwt_ctrl)
#define ZL_DELAY_DWT_CYCCNT (zl_sim_cycles())
#define ZL_DELAY_DEMCR (g_demcr)

/* 记录 driver 里 `ZL_ADC_VREG_WAIT(a)` 的调用：参数必须是 20（`ZL_ADC_VREG_STUP_US`），
 * 且调用时 ADVREGEN=1、ADCAL 尚未置位（= 在 ADCAL 之前），并且真的跑了 `zl_delay_us`。 */
static int g_vreg_wait_calls;
static int g_vreg_wait_arg;
static int g_vreg_wait_ok;
#define ZL_ADC_VREG_WAIT(a)                                                                        \
  do {                                                                                             \
    g_vreg_wait_calls++;                                                                           \
    g_vreg_wait_arg = (int)ZL_ADC_VREG_STUP_US;                                                    \
    if ((((a)->CR) & (1u << 28)) != 0u && (((a)->CR) & (1u << 31)) == 0u) {                        \
      g_vreg_wait_ok = 1;                                                                          \
    }                                                                                              \
    zl_delay_us(ZL_ADC_VREG_STUP_US);                                                              \
  } while (0)

#include "registers.c"

/* task-110 测试缝：宿主夹具没有运行时的 `zl_us_now` glue（真机档由 cgen 生成同一行转发），
 * 这里按同一形状补一行，用来测 `us_since()` 的回绕安全语义。 */
u32 zl_us_now(void) { return zl_chip_us_now(); }

/* task-99：有板级时钟事实（`-DZL_CLOCK_SYSCLK_HZ`，与 `zl build` 对板级 `[clock]` 的注入同一宏）
 * 时驱动按 ceil(adc_hclk/fADC_max) 选 CKMODE：01=adc_hclk/1、10=/2、11=/4（RM0440 p.707）。
 * 这里不复制选档算法，只验性质：选出档满足 fADC 上限，且再快一档就超限（=最小满足档）。
 * 无事实 ⇒ 旧路径 CKMODE=01（task-68 值）。 */
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
static int g4_ckmode_ok(uint32_t ccr) {
  unsigned code = (unsigned)((ccr >> 16) & 0x3u);
  unsigned div = (code == 1u) ? 1u : (code == 2u) ? 2u : (code == 3u) ? 4u : 0u;
  unsigned prev = (code == 1u) ? 1u : (code == 2u) ? 1u : (code == 3u) ? 2u : 1u;
  unsigned hclk = (unsigned)(ZL_CLOCK_SYSCLK_HZ / ZL_ADC_HCLK_DIV);
  if (div == 0u) return 0;
  if (hclk / div > (unsigned)ZL_ADC_FADC_MAX_HZ) return 0;
  if (code != 1u && hclk / prev <= (unsigned)ZL_ADC_FADC_MAX_HZ) return 0;
  return 1;
}
#endif

int main(void) {
  printf("== hal_stm32g4_adc_fake.c ADC 夹具 ==\n");
  /* ══ 1. init：RES/ALIGN/SQR1(L/SQ1)/ADEN/ADVREGEN/DEEPPWD/GPIO/时钟/CKMODE ══ */
  {
    memset(g_adc, 0, sizeof g_adc);
    memset(g_common, 0, sizeof g_common);
    memset(g_gpioa, 0, sizeof g_gpioa);
    memset(g_rcc, 0, sizeof g_rcc);
    ZL_ADC1->ISR = (1u << 0); /* ADRDY */
    adc_ready(g_adc);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_pin_ex(0u, 0u, 10u, 0u); /* PA0 = ADC1_IN1，10 位 */
    CHECK("adc_ex/CFGR.RES=01（10 位，Bits10=1）", ((ZL_ADC1->CFGR >> 3) & 0x3u) == 1u);
    CHECK("adc_ex/CFGR.ALIGN=0（右对齐）", (ZL_ADC1->CFGR & (1u << 15)) == 0u);
    CHECK("adc_ex/SQR1.L=0（规则序列长度 1）", (ZL_ADC1->SQR1 & 0xFu) == 0u);
    CHECK("adc_ex/SQR1.SQ1=1（PA0 = IN1）", ((ZL_ADC1->SQR1 >> 6) & 0x1Fu) == 1u);
    CHECK("adc_ex/CR.ADEN=1", (ZL_ADC1->CR & 1u) != 0u);
    CHECK("adc_ex/CR.ADVREGEN=1", (ZL_ADC1->CR & (1u << 28)) != 0u);
    CHECK("adc_ex/CR.DEEPPWD=0（退出深度掉电）", (ZL_ADC1->CR & (1u << 29)) == 0u);
    CHECK("adc_ex/GPIOA.MODER[1:0]=11（模拟模式）", (ZL_GPIOA->MODER & 0x3u) == 0x3u);
    CHECK("adc_ex/RCC.AHB2ENR.ADC12EN=1", (ZL_RCC->AHB2ENR & ZL_RCC_AHB2EN_ADC12) != 0u);
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
    CHECK("adc_ex/CKMODE 自动选档：adc_hclk/N<=fADC 且最小（task-99 事实路径）",
          g4_ckmode_ok(ZL_ADC12_Common->CCR));
#else
    CHECK("adc_ex/ADC12_Common.CCR.CKMODE=01（adc_hclk/1，无 HCLK 事实；RM0440 p.707）",
          ((ZL_ADC12_Common->CCR >> 16) & 0x3u) == 1u);
#endif
    adc_ready(g_adc);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_pin_ex(5u, 0u, 12u, 0u); /* PF0 = ADC1_IN10（换端口 F）*/
    CHECK("adc_ex/SQR1.SQ1=10（PF0 = IN10）", ((ZL_ADC1->SQR1 >> 6) & 0x1Fu) == 10u);
    CHECK("adc_ex/GPIOF.MODER[1:0]=11（模拟模式）", (ZL_GPIOF->MODER & 0x3u) == 0x3u);
  }
  /* ══ 2. read：N<hw 右移 ══ */
  {
    ZL_ADC1->DR = 0xFFCu;
    ZL_ADC1->ISR = (1u << 2);
    CHECK("adc_ex/10 位读回 = 右移 2（0xFFC>>2 = 0x3FF）", zl_adc_read_pin_ex(0u, 0u, 10u) == 0x3FFu);
    ZL_ADC1->DR = 0xFFCu;
    ZL_ADC1->ISR = (1u << 2);
    CHECK("adc_ex/8 位读回 = 右移 4（0xFFC>>4 = 0xFF）", zl_adc_read_pin_ex(0u, 0u, 8u) == 0xFFu);
  }
  /* ══ 3. continuous ══ */
  {
    ZL_ADC1->ISR = (1u << 0);
    adc_ready(g_adc);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_pin_ex(0u, 0u, 0u, 1u);
    CHECK("adc_ex/continuous=1 ⇒ CFGR.CONT=1", (ZL_ADC1->CFGR & (1u << 13)) != 0u);
    CHECK("adc_ex/continuous=1 ⇒ CR.ADSTART=1", (ZL_ADC1->CR & (1u << 2)) != 0u);
    ZL_ADC1->DR = 0x800u;
    ZL_ADC1->ISR = (1u << 2);
    CHECK("adc_ex/连续模式读回最新 DR（0x800>>0 = 0x800）",
          zl_adc_read_pin_ex(0u, 0u, 12u) == 0x800u);
    ZL_ADC1->ISR = (1u << 0);
    adc_ready(g_adc);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_pin_ex(0u, 0u, 12u, 0u);
    CHECK("adc_ex/切回单次 ⇒ CFGR.CONT=0", (ZL_ADC1->CFGR & (1u << 13)) == 0u);
  }
  /* ══ 4. 点名 ══ */
  EXPECT_PANIC("adc_ex/N>12 ⇒ 点名停机", "超过硬件位数", zl_adc_init_pin_ex(0u, 0u, 13u, 0u));
  EXPECT_PANIC("adc_ex/N=9（不在 RES 枚举）⇒ 点名停机", "只支持 12/10/8/6",
               adc_ready(g_adc);  /* task-68：预置 ADRDY/EOCAL */
               zl_adc_init_pin_ex(0u, 0u, 9u, 0u));
  EXPECT_PANIC("adc_ex/PD0（无已实现 ADC 通道）⇒ 点名停机", "没有已实现的 ADC 通道",
               adc_ready(g_adc);  /* task-68：预置 ADRDY/EOCAL */
               zl_adc_init_pin_ex(3u, 0u, 12u, 0u));



  /* ══ 5. ADC2 实例（task-61）：只接 ADC2 的脚不再点名 ══ */
  {
    uint8_t inst = 0u;
    uint8_t ch = 0u;
    memset(g_adc2, 0, sizeof g_adc2);
    CHECK("adc2/PA4 映射 ADC2_IN17（只接 ADC2 的脚）", zl_adc_ch_of(2u, 0u, 4u) == 17);
    CHECK("adc2/自动选实例：PA4 只有 ADC2 ⇒ inst=2/ch=17",
          zl_adc_auto(0u, 4u, &inst, &ch) == 0 && inst == 2u && ch == 17u);
    CHECK("adc2/多实例脚优先 ADC1：PA0 ⇒ ADC1_IN1", zl_adc_auto(0u, 0u, &inst, &ch) == 0 &&
                                                      inst == 1u && ch == 1u);
    ZL_ADC2->ISR = (1u << 0); /* ADRDY */
    adc_ready(g_adc2);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_inst(0u, 4u, 2u, 10u, 0u); /* PA4=ADC2_IN17，10 位 */
    CHECK("adc2/init：CFGR.RES=01（10 位）", ((ZL_ADC2->CFGR >> 3) & 0x3u) == 1u);
    CHECK("adc2/init：SQR1.SQ1=17（PA4 = ADC2_IN17）", ((ZL_ADC2->SQR1 >> 6) & 0x1Fu) == 17u);
    CHECK("adc2/init：AHB2ENR.ADC12EN=1", (ZL_RCC->AHB2ENR & ZL_RCC_AHB2EN_ADC12) != 0u);
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
    CHECK("adc2/init：CKMODE 自动选档（task-99 事实路径）", g4_ckmode_ok(ZL_ADC12_Common->CCR));
#else
    CHECK("adc2/init：ADC12_Common.CCR.CKMODE=01（adc_hclk/1）",
          ((ZL_ADC12_Common->CCR >> 16) & 0x3u) == 1u);
#endif
    ZL_ADC2->DR = 0xFFCu;
    ZL_ADC2->ISR = (1u << 2); /* EOC */
    CHECK("adc2/8 位读回 = 右移 4（0xFFC>>4 = 0xFF）", zl_adc_read_inst(0u, 4u, 2u, 8u) == 0xFFu);
    ZL_ADC2->ISR = (1u << 0);
    adc_ready(g_adc2);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_inst(0u, 4u, 2u, 12u, 1u);
    CHECK("adc2/continuous ⇒ CFGR.CONT=1 + CR.ADSTART=1",
          (ZL_ADC2->CFGR & (1u << 13)) != 0u && (ZL_ADC2->CR & (1u << 2)) != 0u);
    ZL_ADC2->DR = 0x800u;
    ZL_ADC2->ISR = (1u << 2);
    CHECK("adc2/连续模式读回最新 DR（0x800>>0 = 0x800）", zl_adc_read_inst(0u, 4u, 2u, 12u) == 0x800u);
    ZL_ADC2->ISR = (1u << 0);
    adc_ready(g_adc2);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_pin_ex(0u, 4u, 12u, 0u); /* 公开接口：PA4 自动选 ADC2 */
    CHECK("adc2/公开接口 auto：PA4 ⇒ ADC2（SQR1.SQ1=17）", ((ZL_ADC2->SQR1 >> 6) & 0x1Fu) == 17u);
  }

  /* ══ 6. ADC3/ADC4/ADC5 实例（task-61，G474 独有）══ */
  {
    uint8_t inst = 0u;
    uint8_t ch = 0u;
    memset(g_adc3, 0, sizeof g_adc3);
    memset(g_adc4, 0, sizeof g_adc4);
    memset(g_adc5, 0, sizeof g_adc5);
    memset(g_common345, 0, sizeof g_common345);
    CHECK("adc3/PB13 映射 ADC3_IN5（只接 ADC3 的脚）", zl_adc_ch_of(3u, 1u, 13u) == 5);
    CHECK("adc3/自动选实例：PB13 只有 ADC3 ⇒ inst=3/ch=5",
          zl_adc_auto(1u, 13u, &inst, &ch) == 0 && inst == 3u && ch == 5u);
    ZL_ADC3->ISR = (1u << 0); /* ADRDY */
    adc_ready(g_adc3);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_inst(1u, 13u, 3u, 12u, 0u);
    CHECK("adc3/init：CFGR.RES=00（12 位）", ((ZL_ADC3->CFGR >> 3) & 0x3u) == 0u);
    CHECK("adc3/init：SQR1.SQ1=5（PB13 = ADC3_IN5）", ((ZL_ADC3->SQR1 >> 6) & 0x1Fu) == 5u);
    CHECK("adc3/init：RCC.AHB2ENR.ADC345EN=1", (ZL_RCC->AHB2ENR & ZL_RCC_AHB2EN_ADC345) != 0u);
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
    CHECK("adc3/init：CKMODE 自动选档（task-99 事实路径）", g4_ckmode_ok(ZL_ADC345_Common->CCR));
#else
    CHECK("adc3/init：ADC345_Common.CCR.CKMODE=01（adc_hclk/1）",
          ((ZL_ADC345_Common->CCR >> 16) & 0x3u) == 1u);
#endif
    ZL_ADC3->DR = 0xABCu;
    ZL_ADC3->ISR = (1u << 2);
    CHECK("adc3/12 位读回原样 0xABC", zl_adc_read_inst(1u, 13u, 3u, 12u) == 0xABCu);
    ZL_ADC3->ISR = (1u << 0);
    adc_ready(g_adc3);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_inst(1u, 13u, 3u, 12u, 1u);
    CHECK("adc3/continuous ⇒ CFGR.CONT=1 + CR.ADSTART=1",
          (ZL_ADC3->CFGR & (1u << 13)) != 0u && (ZL_ADC3->CR & (1u << 2)) != 0u);

    CHECK("adc4/PB12 映射 ADC4_IN3（同时属 ADC1）", zl_adc_ch_of(4u, 1u, 12u) == 3);
    CHECK("adc4/多实例脚优先 ADC1：PB12 ⇒ ADC1_IN11",
          zl_adc_auto(1u, 12u, &inst, &ch) == 0 && inst == 1u && ch == 11u);
    ZL_ADC4->ISR = (1u << 0);
    adc_ready(g_adc4);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_inst(1u, 12u, 4u, 10u, 0u);
    CHECK("adc4/init：SQR1.SQ1=3 + CFGR.RES=01（10 位）",
          ((ZL_ADC4->SQR1 >> 6) & 0x1Fu) == 3u && ((ZL_ADC4->CFGR >> 3) & 0x3u) == 1u);

    CHECK("adc5/PA8 映射 ADC5_IN1（只接 ADC5 的脚）", zl_adc_ch_of(5u, 0u, 8u) == 1);
    CHECK("adc5/自动选实例：PA8 只有 ADC5 ⇒ inst=5/ch=1",
          zl_adc_auto(0u, 8u, &inst, &ch) == 0 && inst == 5u && ch == 1u);
    ZL_ADC5->ISR = (1u << 0);
    adc_ready(g_adc5);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_inst(0u, 8u, 5u, 10u, 0u);
    CHECK("adc5/init：SQR1.SQ1=1 + RES=01（10 位）",
          ((ZL_ADC5->SQR1 >> 6) & 0x1Fu) == 1u && ((ZL_ADC5->CFGR >> 3) & 0x3u) == 1u);
    ZL_ADC5->DR = 0xFFCu;
    ZL_ADC5->ISR = (1u << 2);
    CHECK("adc5/10 位读回 = 右移 2（0xFFC>>2 = 0x3FF）",
          zl_adc_read_inst(0u, 8u, 5u, 10u) == 0x3FFu);
    EXPECT_PANIC("adc3/PA0 不接 ADC3 ⇒ 点名", "不接该 ADC 实例", zl_adc_init_inst(0u, 0u, 3u, 12u, 0u));
    EXPECT_PANIC("adc5/PC15 无已实现 ADC 通道 ⇒ 点名", "没有已实现的 ADC 通道",
                 adc_ready(g_adc);  /* task-68：预置 ADRDY/EOCAL */
                 zl_adc_init_pin_ex(2u, 15u, 12u, 0u));
  }

  /* ══ 6. 精度相关（task-68，RM0440 出处见 SOURCE）：校准序列 + 最大采样时间 + CKMODE ══ */
  {
    ZL_ADC1->ISR |= (1u << 0) | (1u << 11); /* ADRDY/EOCAL 预置 */
    adc_ready(g_adc);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_pin_ex(0u, 0u, 12u, 0u);    /* PA0 = ADC1_IN1 */
    CHECK("精度/校准：ADVREGEN=1（RM0440 p.603）", (ZL_ADC1->CR & (1u << 28)) != 0u);
    CHECK("精度/校准：DEEPPWD=0（退出深度掉电）", (ZL_ADC1->CR & (1u << 29)) == 0u);
    CHECK("精度/校准：ADCAL 已置起（真实硬件完成后自清）", (ZL_ADC1->CR & (1u << 31)) != 0u);

    CHECK("精度/校准：tADCVREG_STUP 等待 = zl_delay_us(20)，且在 ADVREGEN 后、ADCAL 前（task-106）",
          g_vreg_wait_calls >= 1 && g_vreg_wait_arg == 20 && g_vreg_wait_ok);
    CHECK("精度/校准：zl_delay_us(20) 真的跑了（假计数器前进 ≥ 20µs 的周期数/4）",
          g_dwt_reads >= ((20u * (ZL_DELAY_CPU_HZ / 1000000u)) / 4u));
    CHECK("精度/校准：驱动写了 ISR（EOCAL 是 W1C；假寄存器只会整字覆盖 ⇒ 保留 bit11=1）",
          (ZL_ADC1->ISR & (1u << 11)) != 0u);
    CHECK("精度/使能：ADEN=1（RM0440 p.607；ADRDY 已在等之前预置并通过）",
          (ZL_ADC1->CR & 1u) != 0u);
    CHECK("精度/采样：ch1 SMPR1[5:3]=111（640.5 周期，RM0440 p.610）",
          ((ZL_ADC1->SMPR1 >> 3) & 0x7u) == 0x7u);
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
    CHECK("精度/时钟：CKMODE 自动选档（task-99 事实路径）", g4_ckmode_ok(ZL_ADC12_Common->CCR));
#else
    CHECK("精度/时钟：CKMODE=01（adc_hclk/1，无 HCLK 事实；DS12288 p.139 上限见 SOURCE）",
          ((ZL_ADC12_Common->CCR >> 16) & 0x3u) == 0x1u);
#endif
  }

  /* ══ 7. 精度相关（G474 的 ADC3/ADC5）══ */
  {
    ZL_ADC3->ISR |= (1u << 0) | (1u << 11);
    adc_ready(g_adc3);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_inst(1u, 13u, 3u, 12u, 0u); /* PB13 = ADC3_IN5 */
    CHECK("精度/ADC3 校准：ADVREGEN=1 + ADEN=1",
          (ZL_ADC3->CR & (1u << 28)) != 0u && (ZL_ADC3->CR & 1u) != 0u);
    CHECK("精度/ADC3 ch5（PB13）SMPR1[17:15]=111", ((ZL_ADC3->SMPR1 >> 15) & 0x7u) == 0x7u);
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
    CHECK("精度/ADC345_Common.CKMODE 自动选档（task-99 事实路径）", g4_ckmode_ok(ZL_ADC345_Common->CCR));
#else
    CHECK("精度/ADC345_Common.CKMODE=01", ((ZL_ADC345_Common->CCR >> 16) & 0x3u) == 0x1u);
#endif
    ZL_ADC5->ISR |= (1u << 0) | (1u << 11);
    adc_ready(g_adc5);  /* task-68：预置 ADRDY/EOCAL */
    zl_adc_init_inst(0u, 8u, 5u, 10u, 0u); /* PA8 = ADC5_IN1 */
    CHECK("精度/ADC5 校准+使能（ADVREGEN=1/ADEN=1）",
          (ZL_ADC5->CR & (1u << 28)) != 0u && (ZL_ADC5->CR & 1u) != 0u);
  }


  /* ══ task-110：微秒时基 zl_chip_us_now（DWT CYCCNT 累计）══ */
  {
    uint32_t mhz = ZL_DELAY_CPU_HZ / 1000000u;
    if (mhz == 0u) mhz = 1u;
    zl_delay_ready = 1u;   /* 跳过懒初始化（假计数器在下面手动控制）*/
    zl_us_ready = 0u;
    zl_us_total_cycles = 0u;
    g_dwt_step = 0u;
    g_dwt_cycles = 0u;
    CHECK("精度/us_now：起点为 0（DWT 周期 → µs）", zl_chip_us_now() == 0u);
    g_dwt_cycles = 1000u * mhz;
    {
      uint32_t t = zl_chip_us_now();
      CHECK("精度/us_now：1000µs 的周期数换算回 1000µs", t == 1000u);
      g_dwt_cycles += 250u * mhz;
      CHECK("精度/us_now：us_since(t) 差值 = 250µs", zl_us_since(t) == 250u);
    }
    /* CYCCNT 32 位回绕：last=0xFFFFFF00、now=0x100 ⇒ 差值 0x200 = 512 周期 */
    zl_us_ready = 0u;
    zl_us_total_cycles = 0u;
    g_dwt_cycles = 0xFFFFFF00u;
    (void)zl_chip_us_now();
    g_dwt_cycles = 0x100u;
    CHECK("精度/us_now：CYCCNT 回绕安全（512 周期 → 512/MHz µs）",
          zl_chip_us_now() == (512u / mhz));
    g_dwt_step = 4u;
  }

  /* ══ task-114：BOOSTEN（VDDA<2.4V 时 SYSCFG_CFGR1.bit8=1）══ */
  {
#if defined(ZL_VDDA_MV) && (ZL_VDDA_MV < 2400) && !(defined(ZL_VDD_MV) && (ZL_VDD_MV >= 2400))
    CHECK("精度/BOOSTEN：VDDA<2.4V ⇒ SYSCFG_CFGR1.BOOSTEN(bit8)=1（DS 注 2 / RM p.248/p.366）",
          (ZL_SYSCFG->CFGR1 & (1u << 8)) != 0u);
#else
    CHECK("精度/BOOSTEN：无低 VDDA 事实 ⇒ 不写 BOOSTEN（复位 0；默认产物不变）",
          (ZL_SYSCFG->CFGR1 & (1u << 8)) == 0u);
#endif
  }
  printf("\nSUMMARY pass=%d fail=%d\n", g_pass, g_fail);
  return g_fail == 0 ? 0 : 1;
}
