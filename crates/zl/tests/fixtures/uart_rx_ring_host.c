/* **串口 RX 环宿主夹具**（`docs/22` H9）：把**真** `zl_rt_bare.c` 编进宿主程序，用假
 * `zl_uart_hooks` 模拟 USART 硬件（`rx_byte` 从脚本队列里取字节 = 读 DATA 清 RBNE），
 * 断言"USART RX 中断 → 128 B 环 → `read()`"这条链的语义。
 *
 * 为什么这样做：H9 的核心不是"能不能编译"，而是**真机档 `read()` 到底还丢不丢字节**。
 * 真机那半本机没有板子（未验证 ✗），但"中断搬字节 → 环 → read()"这段逻辑是**目标无关**
 * 的 C，可以在宿主上把每一个字节的顺序、上下界、环满计数都钉死。
 *
 * 编译（`crates/zl/tests/gd32_uart_echo.rs` 负责）：
 *   cc -I <runtime> -DZL_HAS_UART_RX_RING=1 -DZL_HAS_UART_DROPPED=1 \
 *      uart_rx_ring_host.c <runtime>/zl_rt_bare.c -o run
 *
 * 打印 `PASS <名字>` / `FAIL <名字>`，最后 `SUMMARY pass=N fail=M`；返回码 = 有没有失败。
 */
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "zl_rt.h"

/* ── 假 USART 硬件：`rx_byte` 每调一次等于"读一次 DATA（清 RBNE）" ── */
static unsigned char g_hw[512];
static int g_hw_n;
static int g_hw_pos;

static int fake_rx_byte(int h) {
  (void)h;
  if (g_hw_pos >= g_hw_n) {
    return -1; /* RBNE=0：没有新字节 */
  }
  return (int)g_hw[g_hw_pos++];
}
static void fake_tx_byte(int h, u8 b) {
  (void)h;
  (void)b;
}
static int fake_tx_ready(int h) {
  (void)h;
  return 1;
}
static int fake_error_bits(int h) {
  (void)h;
  return 0;
}
static void fake_set_baud(int h, u32 baud) {
  (void)h;
  (void)baud;
}

static const zl_uart_hooks g_drv = {
    fake_rx_byte, fake_tx_byte, fake_tx_ready, fake_error_bits, fake_set_baud,
};

/* ── 运行时需要的芯片钩子桩（本夹具不测这些：时钟/节拍/中断控制器都在别处测过）── */
void zl_chip_tick_init(u32 hz) { (void)hz; }
void zl_chip_irq_enable(void) {}
void zl_chip_irq_disable(void) {}
void zl_chip_irq_route_enable(int idx) { (void)idx; }
u32 zl_us_now(void) { return 0u; }
/* clang 会把 `zl_rt_bare.c` 里某段清零循环降成 `bzero`。macOS SDK 把 `bzero` 定义成
 * 宏（`__bzero_chk_func`），所以先 `#undef` 再给一个真函数 —— 否则声明会与宏冲突。 */
#undef bzero
void bzero(void *p, size_t n) { memset(p, 0, n); }

/* ── 断言 ── */
static int g_pass;
static int g_fail;
static void check(const char *name, int cond) {
  if (cond) {
    g_pass++;
    printf("PASS %s\n", name);
  } else {
    g_fail++;
    printf("FAIL %s\n", name);
  }
}

/* 环形缓冲的可用容量：单槽留空判满 ⇒ 127（不是 128）。这个数被断言钉住，
 * 改实现（比如用"计数"判满）必须同时改这里与测试。 */
#define RING_USABLE (ZL_UART_RX_RING_MAX - 1u)

static void hw_reset(void) {
  g_hw_n = 0;
  g_hw_pos = 0;
}

/* 把环读空（场景之间必须做：环是**有状态**的，上一条用例的残留会让下一条读到别人的字节） */
static void drain_ring(void) {
  for (;;) {
    zl_any v = zl_uart_read(0);
    if (v.tag != 0u) {
      break;
    }
  }
}

static void hw_feed(int first, int n) {
  for (int i = 0; i < n && g_hw_n < (int)sizeof(g_hw); i++) {
    g_hw[g_hw_n++] = (unsigned char)(first + i);
  }
}

int main(void) {
  zl_rt_set_uart_hooks(0, &g_drv);

  /* ══ 1. 中断搬字节 → 环 → read() 按顺序取 ═════════════════════════════════ */
  {
    hw_reset();
    drain_ring();
    hw_feed('A', 5);
    zl_uart_rx_isr();
    int ok = 1;
    for (int i = 0; i < 5; i++) {
      zl_any v = zl_uart_read(0);
      if (v.tag != 0u || (int)v.payload != (int)('A' + i)) {
        ok = 0;
        printf("  byte %d: tag=%u payload=%u\n", i, v.tag, (unsigned)v.payload);
      }
    }
    check("isr/5 个字节经环后按顺序读出", ok);
    zl_any empty = zl_uart_read(0);
    check("isr/环空且硬件空 ⇒ Empty（tag=1）", empty.tag == 1u);
    check("isr/硬件队列被抽干（pos == 5）", g_hw_pos == 5);
  }

  /* ══ 2. `zl_rt_tick()` **不吞**环里的字节（H9 的要害）═════════════════════
   * 修前：每拍 `uart_drain()` 把字节收进行缓冲 ⇒ `read()` 永远读不到。 */
  {
    hw_reset();
    drain_ring();
    hw_feed('x', 3);
    zl_uart_rx_isr();
    zl_rt_tick(); /* 修前这里会把 3 个字节搬进 32 B 行缓冲 */
    int ok = 1;
    for (int i = 0; i < 3; i++) {
      zl_any v = zl_uart_read(0);
      if (v.tag != 0u || (int)v.payload != (int)('x' + i)) {
        ok = 0;
      }
    }
    check("tick/每拍的行缓冲不再抢走 read() 的字节", ok);
  }

  /* ══ 3. 一次中断有界（每句柄 ≤64 B），不独占 CPU ═══════════════════════ */
  {
    hw_reset();
    drain_ring();
    hw_feed(0, 200);
    zl_uart_rx_isr();
    printf("  一次中断抽走 %d 个字节（上限 64）\n", g_hw_pos);
    check("isr/一次中断最多搬 64 B", g_hw_pos == 64);
    /* 把剩下的抽干（每次 64） */
    while (g_hw_pos < g_hw_n) {
      zl_uart_rx_isr();
    }
  }

  /* ══ 4. 环满：丢新字节并计数（饱和），旧字节不被覆盖 ═══════════════════ */
  {
    hw_reset();
    drain_ring();
    /* 丢弃计数是**累计**的（上一条用例也丢过）⇒ 断言"本轮增量"。 */
    unsigned before = zl_uart_rx_dropped(0);
    hw_feed(1, 200); /* 字节 1..200 */
    while (g_hw_pos < g_hw_n) {
      zl_uart_rx_isr();
    }
    unsigned delta = zl_uart_rx_dropped(0) - before;
    printf("  环满后本轮 dropped 增量=%u（期望 %u）\n", delta, 200u - RING_USABLE);
    check("ring/环满计数增量 = 送进来的 - 可用容量",
          delta == (200u - RING_USABLE));
    int ok = 1;
    for (unsigned i = 1; i <= RING_USABLE; i++) {
      zl_any v = zl_uart_read(0);
      if (v.tag != 0u || v.payload != (u64)i) {
        ok = 0;
        printf("  环里第 %u 个字节 = tag %u / %u（期望 %u）\n", i, v.tag,
               (unsigned)v.payload, i);
        break;
      }
    }
    check("ring/环里的字节仍是**最早**的那批（不覆盖、按序）", ok);
  }

  /* ══ 5. 环空时回落轮询硬件（中断使能之前/没有中断的目标也要能读）═════════ */
  {
    hw_reset();
    drain_ring();
    hw_feed('Q', 1);
    zl_uart_rx_isr();      /* 环里拿到 'Q'… */
    zl_any a = zl_uart_read(0);
    hw_feed('R', 1);       /* …再往硬件塞一个，但**不**调中断 */
    zl_any b = zl_uart_read(0);
    check("fallback/环空时回落直接读硬件（不丢字节）",
          a.tag == 0u && a.payload == (u64)'Q' && b.tag == 0u && b.payload == (u64)'R');
  }

  printf("\nSUMMARY pass=%d fail=%d\n", g_pass, g_fail);
  return g_fail == 0 ? 0 : 1;
}
