/* 假外设夹具：在**宿主上真跑** STM32F407 芯片包（ADC1/2/3 实例）的 `registers.c`
 * （不是复制品、不是替身实现）。
 *
 * 编译/运行由 `crates/zl/tests/hal_stm32f4{01,07,11}*.rs` 负责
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
static uint32_t g_adc[32];
static uint32_t g_adc2[32];
static uint32_t g_adc3[32];
static uint32_t g_common[16];
static uint32_t g_rcc[64];
static uint32_t g_gpioa[16];
static uint32_t g_gpiob[16];
static uint32_t g_gpioc[16];

#undef ZL_ADC1
#define ZL_ADC1 ((zl_adc1_t *)(void *)g_adc)
#undef ZL_ADC2
#define ZL_ADC2 ((zl_adc1_t *)(void *)g_adc2)
#undef ZL_ADC3
#define ZL_ADC3 ((zl_adc1_t *)(void *)g_adc3)
#undef ZL_ADC_Common
#define ZL_ADC_Common ((zl_adc_common_t *)(void *)g_common)
#undef ZL_RCC
#define ZL_RCC ((zl_rcc_t *)(void *)g_rcc)
#undef ZL_GPIOA
#define ZL_GPIOA ((zl_fake_gpio_t *)(void *)g_gpioa)
#undef ZL_GPIOB
#define ZL_GPIOB ((zl_fake_gpio_t *)(void *)g_gpiob)
#undef ZL_GPIOC
#define ZL_GPIOC ((zl_fake_gpio_t *)(void *)g_gpioc)
#include "registers.c"

/* task-91：有板级时钟事实（`-DZL_CLOCK_SYSCLK_HZ`，与 `zl build` 对板级 `[clock]` 的注入同一宏）
 * 时，驱动按 ceil(PCLK2/fADC_max) 选 ADCPRE。这里**不复制选档算法**，只验性质：
 * 选出的分频满足 fADC 上限，且再快一档就超限（= 最小满足档）。无事实 ⇒ 旧路径 /8。 */
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
static int f4_adcpre_ok(void) {
  unsigned code = (unsigned)((ZL_ADC_Common->CCR >> 16) & 0x3u);
  unsigned div = (code == 0u) ? 2u : (code == 1u) ? 4u : (code == 2u) ? 6u : 8u;
  unsigned prev = (code == 0u) ? 1u : (code == 1u) ? 2u : (code == 2u) ? 4u : 6u;
  unsigned pclk2 = (unsigned)(ZL_CLOCK_SYSCLK_HZ / ZL_ADC_PCLK2_DIV);
  if (pclk2 / div > (unsigned)ZL_ADC_FADC_MAX_HZ) return 0;         /* 超上限 */
  if (code != 0u && pclk2 / prev <= (unsigned)ZL_ADC_FADC_MAX_HZ) return 0; /* 不是最小档 */
  return 1;
}
#endif

int main(void) {
  printf("== STM32F4 ADC 夹具 ==\n");

  /* ══ 1. init：RES/ALIGN/序列长度/通道/ADON/GPIO 模拟/时钟 ══ */
  {
    memset(g_adc, 0, sizeof g_adc);
    memset(g_rcc, 0, sizeof g_rcc);
    memset(g_gpioa, 0, sizeof g_gpioa);
    zl_adc_init_pin_ex(0u, 0u, 10u, 0u); /* PA0 = ADC1_IN0，10 位 */
    CHECK("adc_ex/RES=01（10 位，CR1.RES 枚举 TenBit=1）", ((ZL_ADC1->CR1 >> 24) & 0x3u) == 1u);
    CHECK("adc_ex/ALIGN=0（右对齐）", (ZL_ADC1->CR2 & (1u << 11)) == 0u);
    CHECK("adc_ex/SQR1.L=0（规则序列长度 1）", ((ZL_ADC1->SQR1 >> 20) & 0xFu) == 0u);
    CHECK("adc_ex/SQR3.SQ1=0（PA0 = IN0）", (ZL_ADC1->SQR3 & 0x1Fu) == 0u);
    CHECK("adc_ex/CR2.ADON=1（ADC 上电）", (ZL_ADC1->CR2 & 1u) != 0u);
    CHECK("adc_ex/GPIOA.MODER[1:0]=11（模拟模式）", (ZL_GPIOA->MODER & 0x3u) == 0x3u);
    CHECK("adc_ex/RCC.APB2ENR.ADC1EN=1", (ZL_RCC->APB2ENR & ZL_RCC_APB2EN_ADC1) != 0u);
    zl_adc_init_pin_ex(1u, 1u, 12u, 0u); /* PB1 = ADC1_IN9（三颗 F4 同通道）*/
    CHECK("adc_ex/SQR3.SQ1=9（PB1 = IN9）", (ZL_ADC1->SQR3 & 0x1Fu) == 9u);
  }
  /* ══ 2. read：N<hw 右移取高位 ══ */
  {
    ZL_ADC1->DR = 0xFFCu;
    ZL_ADC1->SR = (1u << 1); /* EOC：硬件转换完成 */
    CHECK("adc_ex/10 位读回 = 12 位原始码右移 2（0xFFC>>2 = 0x3FF）",
          zl_adc_read_pin_ex(0u, 0u, 10u) == 0x3FFu);
    ZL_ADC1->DR = 0xFFCu;
    ZL_ADC1->SR = (1u << 1);
    CHECK("adc_ex/8 位读回 = 右移 4（0xFFC>>4 = 0xFF）", zl_adc_read_pin_ex(0u, 0u, 8u) == 0xFFu);
    ZL_ADC1->DR = 0xABCu;
    ZL_ADC1->SR = (1u << 1);
    CHECK("adc_ex/满分辨率（12）读回原样 0xABC", zl_adc_read_pin_ex(0u, 0u, 12u) == 0xABCu);
  }
  /* ══ 3. continuous：CONT + SWSTART；切回单次清 CONT ══ */
  {
    zl_adc_init_pin_ex(0u, 0u, 0u, 1u);
    CHECK("adc_ex/continuous=1 ⇒ CR2.CONT=1", (ZL_ADC1->CR2 & (1u << 1)) != 0u);
    CHECK("adc_ex/continuous=1 ⇒ CR2.SWSTART=1（启动第一轮）",
          (ZL_ADC1->CR2 & (1u << 30)) != 0u);
    ZL_ADC1->DR = 0x800u;
    ZL_ADC1->SR = (1u << 1);
    CHECK("adc_ex/连续模式读回最新 DR（0x800>>0 = 0x800）",
          zl_adc_read_pin_ex(0u, 0u, 12u) == 0x800u);
    zl_adc_init_pin_ex(0u, 0u, 12u, 0u);
    CHECK("adc_ex/切回单次 ⇒ CR2.CONT=0", (ZL_ADC1->CR2 & (1u << 1)) == 0u);
  }
  /* ══ 4. 点名（不静默/不猜）══ */
  EXPECT_PANIC("adc_ex/N>12 ⇒ 点名停机", "超过硬件位数", zl_adc_init_pin_ex(0u, 0u, 13u, 0u));
  EXPECT_PANIC("adc_ex/N=9（不在 RES 枚举）⇒ 点名停机", "只支持 12/10/8/6",
               zl_adc_init_pin_ex(0u, 0u, 9u, 0u));
  EXPECT_PANIC("adc_ex/PC13（无已实现 ADC 通道）⇒ 点名停机", "没有已实现的 ADC 通道",
               zl_adc_init_pin_ex(2u, 13u, 12u, 0u));

  /* ══ 5. ADC2/ADC3 实例（task-61；F407 的 ADC2/3 引脚与 ADC1 重叠 ⇒ 语言层优先 ADC1，
   *       这里用 zl_adc_init_inst/read_inst 直接覆盖实例代码路径）══ */
  {
    uint8_t inst = 0u;
    uint8_t ch = 0u;
    memset(g_adc2, 0, sizeof g_adc2);
    memset(g_adc3, 0, sizeof g_adc3);
    CHECK("adc2/PC5 映射 ADC2_IN15", zl_adc_ch_of(2u, 2u, 5u) == 15);
    CHECK("adc2/自动选实例：PA0 同时属 ADC1/2/3 ⇒ 优先 ADC1",
          zl_adc_auto(0u, 0u, &inst, &ch) == 0 && inst == 1u && ch == 0u);
    zl_adc_init_inst(2u, 5u, 2u, 10u, 0u); /* PC5=ADC2_IN15，10 位 */
    CHECK("adc2/init：CR1.RES=01（10 位）", ((ZL_ADC2->CR1 >> 24) & 0x3u) == 1u);
    CHECK("adc2/init：SQR3.SQ1=15（PC5 = ADC2_IN15）", (ZL_ADC2->SQR3 & 0x1Fu) == 15u);
    CHECK("adc2/init：RCC.APB2ENR.ADC2EN=1", (ZL_RCC->APB2ENR & ZL_RCC_APB2EN_ADC2) != 0u);
    ZL_ADC2->DR = 0xFFCu;
    ZL_ADC2->SR = (1u << 1); /* EOC */
    CHECK("adc2/8 位读回 = 右移 4（0xFFC>>4 = 0xFF）", zl_adc_read_inst(2u, 5u, 2u, 8u) == 0xFFu);
    zl_adc_init_inst(0u, 0u, 2u, 12u, 1u);
    CHECK("adc2/continuous ⇒ CR2.CONT=1 + SWSTART=1",
          (ZL_ADC2->CR2 & (1u << 1)) != 0u && (ZL_ADC2->CR2 & (1u << 30)) != 0u);

    CHECK("adc3/PA2 映射 ADC3_IN2", zl_adc_ch_of(3u, 0u, 2u) == 2);
    zl_adc_init_inst(0u, 2u, 3u, 12u, 0u);
    CHECK("adc3/init：SQR3.SQ1=2（PA2 = ADC3_IN2）", (ZL_ADC3->SQR3 & 0x1Fu) == 2u);
    CHECK("adc3/init：RCC.APB2ENR.ADC3EN=1", (ZL_RCC->APB2ENR & ZL_RCC_APB2EN_ADC3) != 0u);
    ZL_ADC3->DR = 0xABCu;
    ZL_ADC3->SR = (1u << 1);
    CHECK("adc3/12 位读回原样 0xABC", zl_adc_read_inst(0u, 2u, 3u, 12u) == 0xABCu);
    EXPECT_PANIC("adc3/PA4 不接 ADC3 ⇒ 点名", "不接该 ADC 实例", zl_adc_init_inst(0u, 4u, 3u, 12u, 0u));
    EXPECT_PANIC("adc2/N=9（不在 RES 枚举）⇒ 点名", "只支持 12/10/8/6",
                 zl_adc_init_inst(0u, 0u, 2u, 9u, 0u));
  }

  /* ══ 6. 精度相关（task-68）：ADCPRE=/8 + 各实例通道最大采样时间 ══ */
  {
    memset(g_common, 0, sizeof g_common);
    zl_adc_init_pin_ex(0u, 0u, 12u, 0u); /* 走一次 init，让公共寄存器被写 */
#if defined(ZL_CLOCK_SYSCLK_HZ) && defined(ZL_ADC_FADC_MAX_HZ)
    CHECK("精度/ADCPRE 自动选档：ADCCLK<=fADC 且最小满足（task-91 事实路径）", f4_adcpre_ok());
#else
    CHECK("精度/ADCPRE=11（PCLK2/8 保守，无 PCLK2 事实）", ((ZL_ADC_Common->CCR >> 16) & 0x3u) == 0x3u);
#endif
    CHECK("精度/ADC1 ch0 SMPR1[2:0]=111", (ZL_ADC1->SMPR1 & 0x7u) == 0x7u);
    CHECK("精度/ADC2 PC5（ch15）SMPR2[17:15]=111", ((ZL_ADC2->SMPR2 >> 15) & 0x7u) == 0x7u);
    CHECK("精度/ADC3 PA2（ch2）SMPR1[8:6]=111", ((ZL_ADC3->SMPR1 >> 6) & 0x7u) == 0x7u);
  }

  printf("\nSUMMARY pass=%d fail=%d\n", g_pass, g_fail);
  return g_fail == 0 ? 0 : 1;
}
