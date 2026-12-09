/* 假寄存器夹具：在**宿主上真跑** GD32VF103 芯片包的 `registers.c`（真源码，不是复制品）。
 *
 * 编译/运行由 `crates/zl/tests/gd32vf103_clock.rs` 负责（两次编译：
 * `-DZL_CLOCK_SYSCLK_HZ=8000000 -DZL_CLOCK_HSE_HZ=8000000` 与 `=12000000`）。
 *
 * 做法与 `hal_ch32v003_fake.c` 同一条：
 *   ① 先 `#include "registers.h"` 拿类型（include guard：后面 registers.c 里再包含是空操作）；
 *   ② `#undef`/`#define` 把 **RCU** 指针重定向到假内存 `g_rcu` —— 时钟初始化只碰
 *      `RCU->CTL`（0x0）与 `RCU->CFG0`（0x4），所以断言能逐位读回；
 *   ③ 再 `#include "registers.c"`（**真源码**；只有 RISC-V 的 `csrci/csrsi`
 *      被 `ZL_CHIP_HOST_TEST` 关掉 —— 宿主 x86 汇编器不认它们）。
 *
 * **"硬件"怎么模拟**：时钟初始化是"写使能位 → 轮询稳定位 → 写 SCS → 轮询 SCSS"。
 * 这里没有线程/定时器，所以每个用例在调用前把假 `RCU` 摆成某个**起始状态**：
 *   - HXTAL 正常：`HXTALSTB = 1`（等价于"晶振已经稳定"），`SCSS = 01`；
 *   - HXTAL 超时：`HXTALSTB = 0` 且没人置它 ⇒ 被测代码的 1,000,000 次轮询必然走完；
 *   - 两路都失败：`HXTALSTB = 0` 且 `IRC8MSTB = 0`（写入 `IRC8MEN` 也不会置 STB）；
 *   - 回退但板级频率不符（12 MHz 那一次编译）：`IRC8MSTB = 1`，HXTAL 仍超时。
 * 断言直接读假内存：`CTL` 的 HXTALEN/IRC8MEN、`CFG0` 的 SCS/SCSS，以及
 * `zl_chip_clock_source()` 这份"实际用了哪一路"的记录。
 *
 * 断言全部打印 `PASS <名字>` / `FAIL <名字>`，最后打印 `SUMMARY pass=N fail=M`；
 * `main` 返回码 = 是否有失败（0 = 全过）。Rust 侧再核对 pass 数，避免"什么都没跑也算通过"。
 */
#include <setjmp.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "registers.h" /* 先拿类型（include guard）*/

/* ── 假 RCU（结构体最高偏移 0x3C，留 0x200 字节足够）── */
static uint32_t g_rcu[0x80u];

#undef ZL_RCU
#define ZL_RCU ((zl_rcu_t *)(void *)g_rcu)

/* ── 位号（**故意在这里再写一遍**：断言不能与被测对象共用同一个宏；
 *    来源是 GD32VF103 User Manual Rev1.5 §5.3.1 p.69-70 与 §5.3.2 p.73）── */
#define RCU_CTL_IRC8MEN (1u << 0)
#define RCU_CTL_IRC8MSTB (1u << 1)
#define RCU_CTL_HXTALEN (1u << 16)
#define RCU_CTL_HXTALSTB (1u << 17)
#define RCU_CFG0_SCS_MASK 0x3u
#define RCU_CFG0_SCSS_MASK 0xCu
#define RCU_CFG0_SCS_IRC8M 0x0u
#define RCU_CFG0_SCS_HXTAL 0x1u
#define RCU_CFG0_SCSS_IRC8M 0x0u
#define RCU_CFG0_SCSS_HXTAL 0x4u

#define ZL_CHIP_HOST_TEST 1
#include "registers.c"

/* ── 运行时符号（真机档由 zl_rt_bare.c 提供；这里给能链接的最小实现）── */
volatile u32 zl_tick_ms;
void zl_tick_isr(void) { zl_tick_ms++; }

static jmp_buf g_panic_env;
static char g_panic_msg[256];
static int g_panic_caught;

void zl_panic(const char *msg) {
  snprintf(g_panic_msg, sizeof(g_panic_msg), "%s", msg != NULL ? msg : "(null)");
  g_panic_caught = 1;
  longjmp(g_panic_env, 1);
}

/* 本夹具不测中断链：给一个不静默的空实现（被调用会打印出来）。 */
void zl_irq_dispatch(int idx) { printf("  (zl_irq_dispatch(%d) —— 夹具未建模)\n", idx); }

/* ── 断言 ─────────────────────────────────────────────────────────────────── */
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

#define EXPECT_PANIC(name, needle1, needle2, stmt)                                                 \
  do {                                                                                             \
    g_panic_caught = 0;                                                                            \
    g_panic_msg[0] = '\0';                                                                         \
    if (setjmp(g_panic_env) == 0) {                                                                 \
      stmt;                                                                                         \
      printf("  (没有停机)\n");                                                                      \
      CHECK(name, 0);                                                                               \
    } else {                                                                                        \
      printf("  panic: %s\n", g_panic_msg);                                                        \
      CHECK(name, strstr(g_panic_msg, needle1) != NULL &&                                          \
                      strstr(g_panic_msg, needle2) != NULL);                                        \
    }                                                                                               \
  } while (0)

/* 摆一个起始状态：`ctl` 是 RCU_CTL，`cfg0` 是 RCU_CFG0（SCSS 也在里面）。 */
static void rcu_set(uint32_t ctl, uint32_t cfg0) {
  memset(g_rcu, 0, sizeof(g_rcu));
  g_rcu[0] = ctl;
  g_rcu[1] = cfg0;
  g_panic_caught = 0;
  g_panic_msg[0] = '\0';
}

/* ══ ① HXTAL 正常：SCS=HXTAL，记录为 HXTAL，不 panic ═══════════════════════ */
static void case_hxtal_normal(void) {
  printf("[case] hxtal_normal\n");
  /* 复位后 IRC8M 已稳定（CTL bit0/bit1 = 1，UM p.68）；这里再让 HXTALSTB 已置位。 */
  rcu_set(RCU_CTL_IRC8MEN | RCU_CTL_IRC8MSTB | RCU_CTL_HXTALSTB, RCU_CFG0_SCSS_HXTAL);
  zl_chip_clock_init();
  CHECK("hxtal_normal/no_panic", g_panic_caught == 0);
  CHECK("hxtal_normal/state_is_hxtal", zl_chip_clock_source() == ZL_CHIP_CLOCK_HXTAL);
  CHECK("hxtal_normal/hxtalen_written", (g_rcu[0] & RCU_CTL_HXTALEN) != 0u);
  CHECK("hxtal_normal/scs_is_hxtal",
        (g_rcu[1] & RCU_CFG0_SCS_MASK) == RCU_CFG0_SCS_HXTAL);
  CHECK("hxtal_normal/scss_is_hxtal",
        (g_rcu[1] & RCU_CFG0_SCSS_MASK) == RCU_CFG0_SCSS_HXTAL);
}

#if ZL_CLOCK_SYSCLK_HZ == 8000000u
/* ══ ② HXTAL 超时：回退 IRC8M，SCS=IRC8M，不 panic ══════════════════════════ */
static void case_hxtal_timeout_falls_back(void) {
  printf("[case] hxtal_timeout_falls_back\n");
  /* IRC8M 复位即稳定（bit1=1）、但 HXTALSTB 永远不置位；SCSS 复位为 00（IRC8M）。 */
  rcu_set(RCU_CTL_IRC8MSTB, RCU_CFG0_SCSS_IRC8M);
  zl_chip_clock_init();
  CHECK("fallback/no_panic", g_panic_caught == 0);
  CHECK("fallback/state_is_irc8m", zl_chip_clock_source() == ZL_CHIP_CLOCK_IRC8M);
  CHECK("fallback/irc8men_set", (g_rcu[0] & RCU_CTL_IRC8MEN) != 0u);
  CHECK("fallback/hxtalen_cleared", (g_rcu[0] & RCU_CTL_HXTALEN) == 0u);
  CHECK("fallback/scs_is_irc8m", (g_rcu[1] & RCU_CFG0_SCS_MASK) == RCU_CFG0_SCS_IRC8M);
  CHECK("fallback/scss_is_irc8m", (g_rcu[1] & RCU_CFG0_SCSS_MASK) == RCU_CFG0_SCSS_IRC8M);
}
#endif

/* ══ ③ 两路都失败：点名停机（消息里 HXTAL 与 IRC8M 都要有），不静默 ════════ */
static void case_both_fail(void) {
  printf("[case] both_fail\n");
  rcu_set(0u, RCU_CFG0_SCSS_IRC8M); /* 两个 STB 都不置位（写使能位也不会置） */
  EXPECT_PANIC("both_fail/named_panic", "HXTAL", "IRC8M", zl_chip_clock_init());
  CHECK("both_fail/state_stays_unknown",
        zl_chip_clock_source() == ZL_CHIP_CLOCK_UNKNOWN);
  CHECK("both_fail/scs_not_switched", (g_rcu[1] & RCU_CFG0_SCS_MASK) == RCU_CFG0_SCS_IRC8M);
}

#if ZL_CLOCK_SYSCLK_HZ != 8000000u
/* ══ ④ 回退后核心时钟固定 8 MHz，与板级 sysclk 不符 ⇒ 点名停机（不跑错节拍）══ */
static void case_fallback_frequency_mismatch(void) {
  printf("[case] fallback_frequency_mismatch\n");
  rcu_set(RCU_CTL_IRC8MSTB, RCU_CFG0_SCSS_IRC8M);
  EXPECT_PANIC("mismatch/named_panic", "IRC8M", "sysclk", zl_chip_clock_init());
  CHECK("mismatch/state_stays_unknown",
        zl_chip_clock_source() == ZL_CHIP_CLOCK_UNKNOWN);
}
#endif

int main(void) {
  case_hxtal_normal();
#if ZL_CLOCK_SYSCLK_HZ == 8000000u
  case_hxtal_timeout_falls_back();
#endif
  case_both_fail();
#if ZL_CLOCK_SYSCLK_HZ != 8000000u
  case_fallback_frequency_mismatch();
#endif
  printf("SUMMARY pass=%d fail=%d\n", g_pass, g_fail);
  return g_fail == 0 ? 0 : 1;
}
