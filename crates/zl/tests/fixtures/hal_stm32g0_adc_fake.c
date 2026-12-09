/* 假外设夹具：在**宿主上真跑** STM32G0 芯片包（G070）的 `registers.c`
 * （不是复制品、不是替身实现）。
 *
 * 编译/运行由 `crates/zl/tests/hal_stm32g0_adc.rs` 负责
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
static uint32_t g_rcc[64];
static uint32_t g_syscfg[8]; /* task-114: SYSCFG_CFGR1（BOOSTEN bit8）*/
static uint32_t g_gpioa[16];
static uint32_t g_gpiob[16];
static uint32_t g_gpioc[16];
static uint32_t g_gpiof[16];

#undef ZL_ADC
#define ZL_ADC ((zl_adc_t *)(void *)g_adc)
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

/* ── task-106 测试缝：把芯片包的 `zl_delay_us` 计数器换成宿主可跑的假模型 ──
 * 生产实现读 SysTick 的 CTRL/LOAD/VAL；夹具用假计数器，于是 `zl_delay_us(20)` 在开发机上也能真跑（F103 夹具同一做法）。 */
static uint32_t g_stk_ctrl = 0x7u;
static uint32_t g_stk_load = 63999u;
static uint32_t g_stk_val = 63999u;
static uint32_t g_stk_reads;
static uint32_t g_stk_step = 4u; /* 每次读下降的周期数；us_now 单测里设 0 以便精确控制 */
static uint32_t zl_sim_stk_val(void) {
  g_stk_reads++;
  if (g_stk_step == 0u) {
    return g_stk_val; /* us_now 单测：值由夹具直接设定 */
  }
  if (g_stk_val <= g_stk_step) {
    g_stk_val = g_stk_load;
  } else {
    g_stk_val -= g_stk_step;
  }
  return g_stk_val;
}

/* 运行时的 1ms 节拍（真实实现 = SysTick 中断里 `zl_tick_ms++`；夹具用可写的假值）*/
static uint32_t g_fake_tick_ms;
uint32_t zl_now(void) { return g_fake_tick_ms; }
#define ZL_DELAY_SYSTICK_CTRL (g_stk_ctrl)
#define ZL_DELAY_SYSTICK_LOAD (g_stk_load)
#define ZL_DELAY_SYSTICK_VAL (zl_sim_stk_val())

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

/* 每次 init 前预置状态位（"硬件会做的事"）：task-73 起 G0 的 init 会先走
 * 「校准（等 EOCAL=ADC_ISR bit11，RM0444 p.379）→ ADEN → 等 ADRDY（ISR bit0，p.347）」。
 * 假寄存器不会自置状态位 ⇒ 每次调 init 前预置 EOCAL 与 ADRDY。 */
static void adc_ready(void) {
  ZL_ADC->ISR |= (1u << 0) | (1u << 11);
}

int main(void) {
  printf("== hal_stm32g0_adc_fake.c ADC 夹具 ==\n");
  /* ══ 1. init：RES/ALIGN/CKMODE/CHSELR0/ADEN/ADVREGEN/GPIO/时钟 ══ */
  {
    memset(g_adc, 0, sizeof g_adc);
    memset(g_rcc, 0, sizeof g_rcc);
    memset(g_gpioa, 0, sizeof g_gpioa);
    ZL_ADC->ISR = (1u << 0); /* ADRDY：硬件就绪 */
    adc_ready();
    zl_adc_init_pin_ex(0u, 0u, 10u, 0u); /* PA0 = IN0，10 位 */
    CHECK("adc_ex/CFGR1.RES=01（10 位，Bits10=1）", ((ZL_ADC->CFGR1 >> 3) & 0x3u) == 1u);
    CHECK("adc_ex/CFGR1.ALIGN=0（右对齐）", (ZL_ADC->CFGR1 & (1u << 5)) == 0u);
    CHECK("adc_ex/CFGR2.CKMODE=01（PCLK/2 同步，RM0444 p.387）", ((ZL_ADC->CFGR2 >> 30) & 0x3u) == 1u);
    CHECK("adc_ex/CHSELR0=1<<0（单通道 IN0）", ZL_ADC->CHSELR0 == 1u);
    CHECK("adc_ex/CR.ADEN=1", (ZL_ADC->CR & 1u) != 0u);
    CHECK("adc_ex/CR.ADVREGEN=1（电压调节器）", (ZL_ADC->CR & (1u << 28)) != 0u);
    CHECK("adc_ex/GPIOA.MODER[1:0]=11（模拟模式）", (ZL_GPIOA->MODER & 0x3u) == 0x3u);
    CHECK("adc_ex/RCC.APBENR2.ADCEN=1", (ZL_RCC->APBENR2 & ZL_RCC_APBENR2_ADC) != 0u);
    adc_ready();
    zl_adc_init_pin_ex(1u, 2u, 12u, 0u); /* PB2 = ADC1_IN10（换脚 ⇒ CHSELR0 跟着变）*/
    CHECK("adc_ex/CHSELR0=1<<10（PB2 = IN10）", ZL_ADC->CHSELR0 == (1u << 10));
  }
  /* ══ 2. read：N<hw 右移 ══ */
  {
    ZL_ADC->DR = 0xFFCu;
    ZL_ADC->ISR = (1u << 2); /* EOC */
    CHECK("adc_ex/10 位读回 = 右移 2（0xFFC>>2 = 0x3FF）", zl_adc_read_pin_ex(0u, 0u, 10u) == 0x3FFu);
    ZL_ADC->DR = 0xFFCu;
    ZL_ADC->ISR = (1u << 2);
    CHECK("adc_ex/8 位读回 = 右移 4（0xFFC>>4 = 0xFF）", zl_adc_read_pin_ex(0u, 0u, 8u) == 0xFFu);
  }
  /* ══ 3. continuous：CFGR1.CONT + CR.ADSTART；切回单次清 CONT ══ */
  {
    ZL_ADC->ISR = (1u << 0);
    adc_ready();
    zl_adc_init_pin_ex(0u, 0u, 0u, 1u);
    CHECK("adc_ex/continuous=1 ⇒ CFGR1.CONT=1", (ZL_ADC->CFGR1 & (1u << 13)) != 0u);
    CHECK("adc_ex/continuous=1 ⇒ CR.ADSTART=1（启动第一轮）", (ZL_ADC->CR & (1u << 2)) != 0u);
    ZL_ADC->DR = 0x800u;
    ZL_ADC->ISR = (1u << 2);
    CHECK("adc_ex/连续模式读回最新 DR（0x800>>0 = 0x800）",
          zl_adc_read_pin_ex(0u, 0u, 12u) == 0x800u);
    ZL_ADC->ISR = (1u << 0);
    adc_ready();
    zl_adc_init_pin_ex(0u, 0u, 12u, 0u);
    CHECK("adc_ex/切回单次 ⇒ CFGR1.CONT=0", (ZL_ADC->CFGR1 & (1u << 13)) == 0u);
  }
  /* ══ 4. 点名 ══ */
  EXPECT_PANIC("adc_ex/N>12 ⇒ 点名停机", "超过硬件位数", zl_adc_init_pin_ex(0u, 0u, 13u, 0u));
  EXPECT_PANIC("adc_ex/N=9（不在 RES 枚举）⇒ 点名停机", "只支持 12/10/8/6",
               zl_adc_init_pin_ex(0u, 0u, 9u, 0u));
  EXPECT_PANIC("adc_ex/PD1（无 ADC1 通道）⇒ 点名停机", "没有 ADC1 通道",
               zl_adc_init_pin_ex(3u, 1u, 12u, 0u));



  /* ══ 5. 精度项（task-73，RM0444 出处见 SOURCE）：校准 + 最大采样时间 + CKMODE=/2 ══ */
  {
    memset(g_adc, 0, sizeof g_adc);
    adc_ready();
    zl_adc_init_pin_ex(0u, 0u, 12u, 0u);
    CHECK("精度/校准：ADCAL 已置起（真实硬件完成后自清，RM0444 p.383）",
          (ZL_ADC->CR & (1u << 31)) != 0u);

    CHECK("精度/校准：tADCVREG_STUP 等待 = zl_delay_us(20)，且在 ADVREGEN 后、ADCAL 前（task-106）",
          g_vreg_wait_calls >= 1 && g_vreg_wait_arg == 20 && g_vreg_wait_ok);
    CHECK("精度/校准：zl_delay_us(20) 真的跑了（假计数器前进 ≥ 20µs 的周期数/4）",
          g_stk_reads >= ((20u * (ZL_DELAY_CPU_HZ / 1000000u)) / 4u));
    CHECK("精度/校准：ADVREGEN=1（电压调节器，RM0444 p.383/p.344）",
          (ZL_ADC->CR & (1u << 28)) != 0u);
    CHECK("精度/校准：驱动写了 ISR 清 EOCAL（W1C；假寄存器整字覆盖 ⇒ bit11 仍为 1，RM0444 p.379）",
          (ZL_ADC->ISR & (1u << 11)) != 0u);
    CHECK("精度/采样：SMPR.SMP1=111（160.5 周期，RM0444 p.389）",
          (ZL_ADC->SMPR & 0x7u) == 0x7u);
    CHECK("精度/采样：SMPSELx 全清（各通道用 SMP1，RM0444 p.389）",
          (ZL_ADC->SMPR & ((0x7FFFFu) << 8)) == 0u);
    CHECK("精度/时钟：CFGR2.CKMODE=01（PCLK/2，RM0444 p.387）",
          ((ZL_ADC->CFGR2 >> 30) & 0x3u) == 1u);
  }


  /* ══ task-110：微秒时基 zl_chip_us_now（SysTick 节拍 ×1000 + VAL 细分）══ */
  {
    uint32_t mhz = ZL_DELAY_CPU_HZ / 1000000u;
    if (mhz == 0u) mhz = 1u;
    g_stk_ctrl = ZL_DELAY_SYSTICK_ENABLE | 0x6u; /* 内核时钟|中断|使能（与运行时一致）*/
    g_stk_load = 63999u;
    g_stk_step = 0u;
    g_fake_tick_ms = 5u;
    g_stk_val = g_stk_load - 100u * mhz;
    CHECK("精度/us_now：5ms 节拍 + 100µs VAL 细分 = 5100µs", zl_chip_us_now() == 5100u);
    g_fake_tick_ms = 6u;
    g_stk_val = g_stk_load;
    CHECK("精度/us_now：节拍前进到 6ms ⇒ 6000µs（单调）", zl_chip_us_now() == 6000u);
    g_stk_val = g_stk_load - 50u * mhz;
    CHECK("精度/us_now：us_since(5100) = 950µs", zl_us_since(5100u) == 950u);
    g_stk_ctrl = 0u; /* SysTick 未初始化（zl_rt_init 之前）⇒ 只有 ms 时基 */
    g_fake_tick_ms = 7u;
    CHECK("精度/us_now：SysTick 未开 ⇒ 退回 1ms 分辨率（7ms → 7000µs）",
          zl_chip_us_now() == 7000u);
    g_stk_ctrl = ZL_DELAY_SYSTICK_ENABLE | 0x6u;
    g_stk_step = 4u;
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
