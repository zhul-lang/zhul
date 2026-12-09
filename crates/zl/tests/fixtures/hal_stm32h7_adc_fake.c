/* 假外设夹具：在**宿主上真跑** STM32H7 芯片包（H743）的 `registers.c`
 * （不是复制品、不是替身实现）。
 *
 * 编译/运行由 `crates/zl/tests/hal_stm32h7_adc.rs` 负责
 * （`cc -I <芯片包> -I <运行时>` + 运行结果）。做法与 `hal_esp32c3_fake.c` 同一形状：
 * 先 `#include "registers.h"` 拿类型，再把用到的外设指针 `#undef`/`#define` 重定向到 RAM 里的
 * 假寄存器数组，最后 `#include "registers.c"`（真源码）。ADC 的进度标志（EOC）由本夹具在
 * 调用前预置 —— 这是"硬件会做的事"，不是被测代码。task-73：H7 的**校准完成只有 ADCAL 硬件自清**（无 EOCAL）
 * ⇒ 假寄存器不会自清，所以用 SIGALRM（100µs）模拟硬件完成校准（见下面的假硬件模型）。
 *
 * 断言全部打印 `PASS <名字>` / `FAIL <名字>`，最后 `SUMMARY pass=N fail=M`；
 * Rust 侧再核对 pass 数 == 期望值，避免"什么都没跑也算通过"。
 * **真板未验证 ✗**：这里证明的是寄存器序列/换算/越界点名，不是硅上精度。
 */
#include <setjmp.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/time.h>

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
static uint32_t g_rcc[128];
static uint32_t g_gpioa[16];
static uint32_t g_gpiob[16];
static uint32_t g_gpioc[16];
static uint32_t g_gpiof[16];
static uint32_t g_common[16];
static uint32_t g_common3[16];

/* ── 假硬件模型：校准完成（task-73）──
 * H7 的校准完成**只有**「ADCAL 由硬件在完成时自清」（RM0433 §25.4.8 p.928 原文
 * "It is then cleared by hardware as soon the calibration completes"；ADC_CR bit31，
 * p.1008），**没有 EOCAL 之类的完成标志**（ADC_ISR 里没有，p.998）。假寄存器不会自清，
 * 所以这里用 SIGALRM（周期 100µs）模拟"硬件在若干 µs 后完成校准"：看到 ADCAL=1 就清零。
 * 驱动侧的有界轮询（ZL_HW_TIMEOUT = 1000000 次 volatile 读，约 ms 量级）远长于 100µs
 * ⇒ 这个模型是确定的，不是"碰运气"。g_cal_count 记录"硬件清过几次 ADCAL"，供断言用。 */
static volatile int g_cal_count;
static void fake_adc_hw_alarm(int sig) {
  (void)sig;
  if (g_adc[2] & (1u << 31)) {
    g_adc[2] &= ~(1u << 31);
    g_cal_count++;
  }
  if (g_adc2[2] & (1u << 31)) {
    g_adc2[2] &= ~(1u << 31);
    g_cal_count++;
  }
  if (g_adc3[2] & (1u << 31)) {
    g_adc3[2] &= ~(1u << 31);
    g_cal_count++;
  }
}
static void hw_arm(void) {
  struct sigaction sa;
  struct itimerval it;
  memset(&sa, 0, sizeof sa);
  sa.sa_handler = fake_adc_hw_alarm;
  sigaction(SIGALRM, &sa, NULL);
  it.it_value.tv_sec = 0;
  it.it_value.tv_usec = 100; /* 100µs 后第一次 */
  it.it_interval.tv_sec = 0;
  it.it_interval.tv_usec = 100; /* 之后每 100µs 一次 */
  setitimer(ITIMER_REAL, &it, NULL);
}
static void hw_disarm(void) {
  struct itimerval it;
  memset(&it, 0, sizeof it);
  setitimer(ITIMER_REAL, &it, NULL);
}


#undef ZL_ADC1
#define ZL_ADC1 ((zl_adc3_t *)(void *)g_adc)
#undef ZL_ADC2
#define ZL_ADC2 ((zl_adc3_t *)(void *)g_adc2)
#undef ZL_ADC3
#define ZL_ADC3 ((zl_adc3_t *)(void *)g_adc3)
#undef ZL_RCC
#define ZL_RCC ((zl_rcc_t *)(void *)g_rcc)
#undef ZL_GPIOA
#define ZL_GPIOA ((zl_fake_gpio_t *)(void *)g_gpioa)
#undef ZL_GPIOB
#define ZL_GPIOB ((zl_fake_gpio_t *)(void *)g_gpiob)
#undef ZL_GPIOC
#define ZL_GPIOC ((zl_fake_gpio_t *)(void *)g_gpioc)
#undef ZL_GPIOF
#define ZL_GPIOF ((zl_fake_gpio_t *)(void *)g_gpiof)
#undef ZL_ADC12_Common
#define ZL_ADC12_Common ((zl_adc3_common_t *)(void *)g_common)
#undef ZL_ADC3_Common
#define ZL_ADC3_Common ((zl_adc3_common_t *)(void *)g_common3)
#include "registers.c"

/* task-91：有板级时钟事实时驱动按 ceil(adc_hclk/fADC_max) 在 CKMODE 01(/1)、10(/2)、11(/4)
 * 里选最小满足档，并设 BOOST[1:0]=11。这里不复制算法，只验"≤上限且最小"性质；无事实 ⇒
 * 旧路径 CKMODE=11(/4)、BOOST=0。 */
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
static int h7_ckmode_ok(uint32_t ccr) {
  unsigned code = (unsigned)((ccr >> 16) & 0x3u); /* 01=/1、10=/2、11=/4 */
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
  printf("== hal_stm32h7_adc_fake.c ADC 夹具 ==\n");
  hw_arm(); /* task-73：装假硬件模型（ADCAL 自清）*/
  /* ══ 1. init：RES/SQR1(L/SQ1)/ADEN/ADVREGEN/DEEPPWD/GPIO/时钟/CKMODE ══ */
  {
    memset(g_adc, 0, sizeof g_adc);
    memset(g_common, 0, sizeof g_common);
    memset(g_gpioa, 0, sizeof g_gpioa);
    memset(g_rcc, 0, sizeof g_rcc);
    ZL_ADC1->ISR = (1u << 0) | (1u << 12); /* ADRDY + LDORDY */
    zl_adc_init_pin_ex(0u, 0u, 12u, 0u); /* PA0 = ADC1_IN16，12 位 */
    CHECK("adc_ex/CFGR.RES=010（12 位，TwelveBit=2）", ((ZL_ADC1->CFGR >> 2) & 0x7u) == 2u);
    CHECK("adc_ex/SQR1.L=0（规则序列长度 1）", (ZL_ADC1->SQR1 & 0xFu) == 0u);
    CHECK("adc_ex/SQR1.SQ1=16（PA0 = IN16）", ((ZL_ADC1->SQR1 >> 6) & 0x1Fu) == 16u);
    CHECK("adc_ex/CR.ADEN=1", (ZL_ADC1->CR & 1u) != 0u);
    CHECK("adc_ex/CR.ADVREGEN=1", (ZL_ADC1->CR & (1u << 28)) != 0u);
    CHECK("adc_ex/CR.DEEPPWD=0", (ZL_ADC1->CR & (1u << 29)) == 0u);
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
    CHECK("精度/BOOST=11（task-91 事实路径，RM0433 p.1009；DS12110 p.168/p.276）",
          ((ZL_ADC1->CR >> 8) & 0x3u) == 3u);
#else
    CHECK("精度/BOOST=0（无 HCLK 事实，保持复位）", ((ZL_ADC1->CR >> 8) & 0x3u) == 0u);
#endif
    CHECK("adc_ex/GPIOA.MODER[1:0]=11（模拟模式）", (ZL_GPIOA->MODER & 0x3u) == 0x3u);
    CHECK("adc_ex/RCC.AHB1ENR.ADC12EN=1", (ZL_RCC->AHB1ENR & ZL_RCC_AHB1EN_ADC12) != 0u);
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
    CHECK("adc_ex/CKMODE 自动选档：adc_hclk/N<=fADC 且最小（task-91 事实路径）",
          h7_ckmode_ok(ZL_ADC12_Common->CCR));
#else
    CHECK("adc_ex/ADC12_Common.CCR.CKMODE=11（adc_hclk/4，RM0433 p.1039）",
          ((ZL_ADC12_Common->CCR >> 16) & 0x3u) == 3u);
#endif
    zl_adc_init_pin_ex(1u, 1u, 12u, 0u); /* PB1 = ADC1_IN5（换脚 ⇒ SQ1 跟着变）*/
    CHECK("adc_ex/SQR1.SQ1=5（PB1 = IN5）", ((ZL_ADC1->SQR1 >> 6) & 0x1Fu) == 5u);
  }
  /* ══ 2. read：16 位右对齐，N<hw 右移 ══ */
  {
    ZL_ADC1->DR = 0xABCDu;
    ZL_ADC1->ISR = (1u << 2);
    CHECK("adc_ex/12 位读回 = 16 位原始码右移 4（0xABCD>>4 = 0xABC）",
          zl_adc_read_pin_ex(0u, 0u, 12u) == 0xABCu);
    ZL_ADC1->DR = 0xABCDu;
    ZL_ADC1->ISR = (1u << 2);
    CHECK("adc_ex/8 位读回 = 右移 8（0xABCD>>8 = 0xAB）", zl_adc_read_pin_ex(0u, 0u, 8u) == 0xABu);
    ZL_ADC1->DR = 0x1234u;
    ZL_ADC1->ISR = (1u << 2);
    CHECK("adc_ex/满分辨率（16）读回原样 0x1234", zl_adc_read_pin_ex(0u, 0u, 16u) == 0x1234u);
  }
  /* ══ 3. continuous ══ */
  {
    ZL_ADC1->ISR = (1u << 0) | (1u << 12); /* ADRDY + LDORDY */
    zl_adc_init_pin_ex(0u, 0u, 0u, 1u);
    CHECK("adc_ex/continuous=1 ⇒ CFGR.CONT=1", (ZL_ADC1->CFGR & (1u << 13)) != 0u);
    CHECK("adc_ex/continuous=1 ⇒ CR.ADSTART=1", (ZL_ADC1->CR & (1u << 2)) != 0u);
    ZL_ADC1->DR = 0x8000u;
    ZL_ADC1->ISR = (1u << 2);
    CHECK("adc_ex/连续模式读回最新 DR（0x8000>>0 = 0x8000）",
          zl_adc_read_pin_ex(0u, 0u, 16u) == 0x8000u);
    ZL_ADC1->ISR = (1u << 0) | (1u << 12); /* ADRDY + LDORDY */
    zl_adc_init_pin_ex(0u, 0u, 16u, 0u);
    CHECK("adc_ex/切回单次 ⇒ CFGR.CONT=0", (ZL_ADC1->CFGR & (1u << 13)) == 0u);
  }
  /* ══ 4. 点名 ══ */
  EXPECT_PANIC("adc_ex/N>16 ⇒ 点名停机", "超过硬件位数", zl_adc_init_pin_ex(0u, 0u, 17u, 0u));
  EXPECT_PANIC("adc_ex/N=9（不在 RES 枚举）⇒ 点名停机", "只支持 16/14/12/10/8",
               zl_adc_init_pin_ex(0u, 0u, 9u, 0u));
  EXPECT_PANIC("adc_ex/PD0（无已实现 ADC 通道）⇒ 点名停机", "没有已实现的 ADC 通道",
               zl_adc_init_pin_ex(3u, 0u, 12u, 0u));



  /* ══ 5. ADC2/ADC3 实例（task-61）══ */
  {
    uint8_t inst = 0u;
    uint8_t ch = 0u;
    memset(g_adc2, 0, sizeof g_adc2);
    memset(g_adc3, 0, sizeof g_adc3);
    memset(g_common3, 0, sizeof g_common3);
    CHECK("adc2/PC4 映射 ADC2_IN4", zl_adc_ch_of(2u, 2u, 4u) == 4);
    CHECK("adc2/自动选实例：PC4 同属 ADC1/2 ⇒ 优先 ADC1",
          zl_adc_auto(2u, 4u, &inst, &ch) == 0 && inst == 1u && ch == 4u);
    ZL_ADC2->ISR = (1u << 0) | (1u << 12); /* ADRDY + LDORDY */
    zl_adc_init_inst(2u, 4u, 2u, 12u, 0u);
    CHECK("adc2/init：CFGR.RES=010（12 位）", ((ZL_ADC2->CFGR >> 2) & 0x7u) == 2u);
    CHECK("adc2/init：SQR1.SQ1=4（PC4 = ADC2_IN4）", ((ZL_ADC2->SQR1 >> 6) & 0x1Fu) == 4u);
    CHECK("adc2/init：RCC.AHB1ENR.ADC12EN=1", (ZL_RCC->AHB1ENR & ZL_RCC_AHB1EN_ADC12) != 0u);
    ZL_ADC2->DR = 0xABCDu;
    ZL_ADC2->ISR = (1u << 2);
    CHECK("adc2/12 位读回 = 右移 4（0xABCD>>4 = 0xABC）", zl_adc_read_inst(2u, 4u, 2u, 12u) == 0xABCu);

    CHECK("adc3/PC2 映射 ADC3_IN0（只接 ADC3 的脚）", zl_adc_ch_of(3u, 2u, 2u) == 0);
    CHECK("adc3/自动选实例：PC2 只有 ADC3 ⇒ inst=3/ch=0",
          zl_adc_auto(2u, 2u, &inst, &ch) == 0 && inst == 3u && ch == 0u);
    ZL_ADC3->ISR = (1u << 0) | (1u << 12); /* ADRDY + LDORDY */
    zl_adc_init_inst(2u, 2u, 3u, 12u, 0u);
    CHECK("adc3/init：CFGR.RES=010 + SQR1.SQ1=0",
          ((ZL_ADC3->CFGR >> 2) & 0x7u) == 2u && ((ZL_ADC3->SQR1 >> 6) & 0x1Fu) == 0u);
    CHECK("adc3/init：RCC.AHB4ENR.ADC3EN=1", (ZL_RCC->AHB4ENR & ZL_RCC_AHB4EN_ADC3) != 0u);
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
    CHECK("adc3/init：CKMODE 自动选档（task-91 事实路径）", h7_ckmode_ok(ZL_ADC3_Common->CCR));
#else
    CHECK("adc3/init：ADC3_Common.CCR.CKMODE=11（adc_hclk/4，RM0433 p.1039）",
          ((ZL_ADC3_Common->CCR >> 16) & 0x3u) == 3u);
#endif
    ZL_ADC3->DR = 0xABCDu;
    ZL_ADC3->ISR = (1u << 2);
    CHECK("adc3/12 位读回 = 右移 4（0xABCD>>4 = 0xABC）", zl_adc_read_inst(2u, 2u, 3u, 12u) == 0xABCu);
    ZL_ADC3->ISR = (1u << 0) | (1u << 12); /* ADRDY + LDORDY */
    zl_adc_init_inst(2u, 2u, 3u, 12u, 1u);
    CHECK("adc3/continuous ⇒ CFGR.CONT=1 + CR.ADSTART=1",
          (ZL_ADC3->CFGR & (1u << 13)) != 0u && (ZL_ADC3->CR & (1u << 2)) != 0u);
    ZL_ADC3->ISR = (1u << 0) | (1u << 12); /* ADRDY + LDORDY */
    zl_adc_init_pin_ex(2u, 2u, 12u, 0u); /* 公开接口：PC2 自动选 ADC3 */
    CHECK("adc3/公开接口 auto：PC2 ⇒ ADC3（SQR1.SQ1=0）", ((ZL_ADC3->SQR1 >> 6) & 0x1Fu) == 0u);
    EXPECT_PANIC("adc3/PA0 不接 ADC3 ⇒ 点名", "不接该 ADC 实例", zl_adc_init_inst(0u, 0u, 3u, 12u, 0u));
  }

  /* ══ 6. 精度项（task-73，RM0433 出处见 SOURCE）：校准 + 最大采样时间 + 同步时钟 /4 ══ */
  {
    memset(g_adc, 0, sizeof g_adc);
    memset(g_common, 0, sizeof g_common);
    ZL_ADC1->ISR = (1u << 0) | (1u << 12); /* ADRDY + LDORDY */
    g_cal_count = 0;                       /* 只统计这一次 init 的校准 */
    zl_adc_init_pin_ex(0u, 6u, 12u, 0u);   /* PA6 = ADC1_IN3（ch3 < 10 ⇒ 走 SMPR1）*/
    CHECK("精度/校准：驱动置过 ADCAL 并由（假）硬件清零（RM0433 p.928/p.1008）", g_cal_count >= 1);
    CHECK("精度/校准：ADCALDIF=0（单端校准，RM0433 p.1008）", (ZL_ADC1->CR & (1u << 30)) == 0u);
    CHECK("精度/校准：ADCALLIN=0（只做偏移校准，RM0433 p.1009）", (ZL_ADC1->CR & (1u << 16)) == 0u);
    CHECK("精度/校准：ADVREGEN=1 + DEEPPWD=0（RM0433 §25.4.6 p.926）",
          (ZL_ADC1->CR & (1u << 28)) != 0u && (ZL_ADC1->CR & (1u << 29)) == 0u);
    CHECK("精度/采样：SMPR1.SMP3=111（ch3 = 810.5 周期，RM0433 p.936/p.1019）",
          ((ZL_ADC1->SMPR1 >> 9) & 0x7u) == 0x7u);
    CHECK("精度/采样：SMPR1 的其它通道位未被误写（SMP0 仍为 0）",
          (ZL_ADC1->SMPR1 & 0x7u) == 0u);
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
    CHECK("精度/时钟：CKMODE 自动选档（task-91 事实路径）", h7_ckmode_ok(ZL_ADC12_Common->CCR));
#else
    CHECK("精度/时钟：ADC12_Common.CCR.CKMODE=11（adc_hclk/4，RM0433 p.1039）",
          ((ZL_ADC12_Common->CCR >> 16) & 0x3u) == 3u);
#endif
    /* ch≥10 走 SMPR2：PC0 = ADC1_IN10 */
    ZL_ADC1->ISR = (1u << 0) | (1u << 12);
    zl_adc_init_pin_ex(2u, 0u, 12u, 0u);
    CHECK("精度/采样：ch10（PC0/IN10）的 SMP10=111 写在 SMPR2（RM0433 p.1020）",
          (ZL_ADC1->SMPR2 & 0x7u) == 0x7u);
  }
  hw_disarm();
  printf("\nSUMMARY pass=%d fail=%d\n", g_pass, g_fail);
  return g_fail == 0 ? 0 : 1;
}
