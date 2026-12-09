/* **宿主对拍夹具**：把 `examples/swd-master-gd32vf103` 的**生成 C 在宿主上真跑**，
 * 记录每一次 SWCLK/SWDIO 动作，并按 ADIv5 的响应队列回给主机 ACK + DPIDR + parity。
 *
 * 为什么这么做：`docs/23 §7.2` 的验收判据是「代码层面用 `zl-swd` 的 `MockPins` 对拍位序列」。
 * 光"编译通过"证明不了位序对；把**同一份生成 C** 在宿主上跑起来、把它的 SWCLK/SWDIO
 * 动作逐条打出来，再与 `zl_swd::read_dpidr`（用同一套 `SwdPins` 原语实现的参考流程）
 * 的动作序列**逐条比对**，才是真的对拍。
 *
 * 编译方式（`crates/zl/tests/swd_master_gd32vf103.rs` 负责）：
 *   cc -I <emit 目录> -I <runtime 目录> -I <本目录> swd_gd32vf103_host_fake.c -o run
 * 其中 `<emit 目录>` 里是 `--emit-c` 产出的 `main.c` 与一份只 `#include` 本夹具头文件的
 * `drivers.h`（假芯片驱动：只声明生成 C 会调到的钩子）。
 *
 * **为什么不链接 `zl_rt_host.c`**：宿主运行时把 `Uart.write` 实现成"只记字节数、不交付
 * 内容"（`zl_uart_write` 里只有计数器，`zl_rt_set_uart_hooks` 是空实现）—— 那对
 * "断言打了几行"够用，但对"打印出来的 DPIDR 是不是读到的那个"不够。所以这里自己实现
 * 那十来个运行时入口（都是几行转发），把 UART 字节真的收下来。
 *
 * ## 假目标模型（够测 M1 的读 DPIDR，不多做）
 *   · 主机**不读**的相位：line reset / 8 bit 请求 / turnaround —— 目标只需"不干扰"。
 *   · 主机**要读**的相位：3 bit ACK、32 bit 数据、1 bit parity —— 由 `g_target[]` 队列
 *     在每次 `zl_gpio_read_pin(0,1)` 时给出下一位。
 *   · 开漏语义：`zl_gpio_write_pin(0,1,1)` = **释放**（外部上拉 = 高），
 *     `(0,1,0)` = 拉低。轨迹里分别记 `SWDIO RELEASE` / `SWDIO DRIVE_LOW`（与参考实现
 *     的 `swdio_in()` / `swdio_out(false)` 同义；参考实现里的 `swdio_out(true)` 也归一到
 *     `RELEASE`，因为开漏不能主动拉高 —— 这条归一在测试里有注释）。
 *
 * 输出（Rust 侧解析）：`OD_INIT=…`、`UART=…`、`DELAYS=…`，然后 `TRACE_BEGIN` … `TRACE_END`。
 */
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "swd_fake_drivers.h"

/* 同 TU 包含生成 C：这样能直接调它的 `zl_pins_init` / 钩子 / `zl_fn_main`（都是 static）。
 * `zl_busy_wait_us` 在生成 C 里是**芯片 glue**（`void zl_busy_wait_us(u32){ zl_delay_us(us); }`），
 * 而 `zl_rt_host.c` 里也有一个同名实现（假微秒时钟）⇒ 改名避开重复定义（见文件头）。 */
#define zl_busy_wait_us zl_busy_wait_us_chip_glue
#include "main.c"

/* ── 假目标的响应队列（ACK 3 bit + data 32 bit + parity 1 bit，按**读取顺序**）── */
static bool g_target[40];
static int g_target_n;
static int g_target_pos;

/* ── 轨迹（每条动作一行；Rust 侧解析成 `Op` 序列逐条比对）── */
#define TRACE_MAX 4096
static char g_trace[TRACE_MAX][24];
static int g_trace_n;

static void trace(const char *s) {
  if (g_trace_n < TRACE_MAX) {
    snprintf(g_trace[g_trace_n], sizeof(g_trace[0]), "%s", s);
    g_trace_n++;
  }
}
static void trace_u(const char *fmt, unsigned v) {
  if (g_trace_n < TRACE_MAX) {
    snprintf(g_trace[g_trace_n], sizeof(g_trace[0]), fmt, v);
    g_trace_n++;
  }
}

/* ── 假芯片驱动（生成 C 通过 "drivers.h" 调到这些）── */
static unsigned g_od_init;
static unsigned g_pp_init;
static unsigned g_delays;
static char g_uart[256];
static int g_uart_n;

void zl_gpio_init_pin(uint8_t port, uint8_t bit) {
  (void)port;
  (void)bit;
  g_pp_init++;
}
void zl_gpio_init_pin_od(uint8_t port, uint8_t bit) {
  (void)port;
  (void)bit;
  g_od_init++;
}
/* 注意：**不实现** `zl_gpio_init_input_pin` —— `zl_rt_host.c` 里已有一个（宿主档的
 * 输入脚桩），重复定义会撞链接。本示例没有输入脚，那个桩一次都不会被调用。 */

/* 写引脚：只关心 PA0（SWCLK）与 PA1（SWDIO）；其余（PA9 = USART0_TX）不管。 */
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value) {
  if (port == 0u && bit == 0u) {
    trace_u("CLK %u", value != 0u ? 1u : 0u);
    return;
  }
  if (port == 0u && bit == 1u) {
    trace(value != 0u ? "SWDIO RELEASE" : "SWDIO DRIVE_LOW");
    return;
  }
}

/* 读引脚：只有 PA1（SWDIO）有目标应答；读一次就交出队列里的下一位。 */
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit) {
  if (port == 0u && bit == 1u) {
    bool v = false;
    if (g_target_pos < g_target_n) {
      v = g_target[g_target_pos];
    }
    g_target_pos++;
    trace(v ? "READ 1" : "READ 0");
    return v ? 1u : 0u;
  }
  return 0u;
}

void zl_delay_us(uint32_t us) { g_delays += us; }

/* USART0：把发出去的字节收起来（本示例只发不收；接收路径返回"没有字节"）。 */
void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  (void)port;
  (void)bit;
  (void)baud;
}
void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte) {
  (void)port;
  (void)bit;
  if (g_uart_n < (int)sizeof(g_uart) - 1) {
    g_uart[g_uart_n++] = (char)byte;
    g_uart[g_uart_n] = '\0';
  }
}
int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit) {
  (void)port;
  (void)bit;
  return -1;
}
int zl_uart_tx_ready_pin(uint8_t port, uint8_t bit) {
  (void)port;
  (void)bit;
  return 1;
}
int zl_uart_rx_ready_pin(uint8_t port, uint8_t bit) {
  (void)port;
  (void)bit;
  return 0;
}
void zl_uart_tx_flush_pin(uint8_t port, uint8_t bit) {
  (void)port;
  (void)bit;
}
int zl_uart_error_bits_pin(uint8_t port, uint8_t bit) {
  (void)port;
  (void)bit;
  return 0;
}
void zl_uart_clear_errors_pin(uint8_t port, uint8_t bit) {
  (void)port;
  (void)bit;
}
void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  (void)port;
  (void)bit;
  (void)baud;
}

/* ── 生成 C 需要的**宿主运行时入口**（本夹具自己实现，见文件头的说明）──
 *
 * 全是"几行转发"：GPIO 写/读经钩子转到上面的假引脚实现；UART 写直接逐字节交给
 * `zl_uart_tx_byte_pin`（于是打印内容可断言）。时钟/节拍初始化在本对拍里无事可做
 * （`fn main` 不依赖节拍；示例也没有 `every`）。 */
volatile u32 zl_tick_ms; /* `zl_rt.h` 里就是 volatile */
static void (*g_gpio_hook)(int, bool);
static bool (*g_gpio_read_hook_fn)(int);
static const zl_uart_hooks *g_uart_drv[ZL_PIN_COUNT];

void zl_rt_set_gpio_hook(void (*fn)(int, bool)) { g_gpio_hook = fn; }
void zl_rt_set_gpio_read_hook(bool (*fn)(int)) { g_gpio_read_hook_fn = fn; }
void zl_rt_set_uart_hooks(int h, const zl_uart_hooks *hooks) {
  if (h >= 0 && (unsigned)h < ZL_PIN_COUNT) {
    g_uart_drv[h] = hooks;
  }
}
void zl_gpio_set(int h, bool v) {
  if (g_gpio_hook != NULL) {
    g_gpio_hook(h, v);
  }
}
bool zl_gpio_read(int h) { return g_gpio_read_hook_fn != NULL ? g_gpio_read_hook_fn(h) : false; }
void zl_uart_write(int h, const u8 *p, u32 n) {
  if (h < 0 || (unsigned)h >= ZL_PIN_COUNT) {
    return;
  }
  for (u32 i = 0; i < n; i++) {
    zl_uart_tx_byte_pin(zl_pins[h].port, zl_pins[h].bit, p[i]);
  }
}
void zl_clock_init(void) {}
void zl_rt_init(void) {}
void zl_rt_tick(void) {}

/* ── 断言（失败不静默：返回码非 0 且打印哪一条）── */
static int g_fail;
static void check(const char *name, int cond) {
  if (!cond) {
    printf("FAIL %s\n", name);
    g_fail++;
  } else {
    printf("PASS %s\n", name);
  }
}

/* 预置 DPIDR：`0x6BA0_2477`（dpversion=1 在 bit0、DESIGNER 段、PARTNO、REVISION 都有位）。
 * parity 由 `zl-sw` 的口径（偶校验）在 Rust 侧算好后一起传进来 —— 这里不重算，
 * 避免"两边都错得一样"。 */
static void feed_target(void) {
  /* 本文件不生成响应；Rust 侧通过命令行参数把 **36 个 bit** 传进来（见 main）。 */
}

int main(int argc, char **argv) {
  /* argv[1] = 36 个 '0'/'1'（ACK 3 + data 32 + parity 1，按读取顺序）。 */
  if (argc >= 2) {
    const char *s = argv[1];
    g_target_n = 0;
    for (int i = 0; s[i] != '\0' && g_target_n < (int)(sizeof(g_target) / sizeof(g_target[0])); i++) {
      if (s[i] == '0' || s[i] == '1') {
        g_target[g_target_n++] = (s[i] == '1');
      }
    }
  }
  feed_target();

  /* 与生成的 `zl_main()` 同一条启动顺序里**只取对拍需要的部分**：
   * 引脚初始化（会把 sdi 配成开漏）→ 装 GPIO 钩子 → 跑语言层 `fn main`。
   * 不跑后面的节拍循环（本示例没有 `every`）。 */
  zl_pins_init();
  zl_rt_set_gpio_hook(zl_gpio_hook);
  zl_rt_set_gpio_read_hook(zl_gpio_read_hook_fn);
  zl_uart_pins_init();
  zl_fn_main();

  printf("OD_INIT=%u\n", g_od_init);
  printf("PP_INIT=%u\n", g_pp_init);
  printf("DELAYS=%u\n", g_delays);
  printf("TARGET_CONSUMED=%d/%d\n", g_target_pos, g_target_n);
  /* UART 内容按十六进制打印：串口里有 `\r\n`，直接打印会把后面前缀切断（Rust 侧按行解析）。 */
  printf("UART_HEX=");
  for (int i = 0; i < g_uart_n; i++) {
    printf("%02X", (unsigned char)g_uart[i]);
  }
  printf("\n");
  printf("TRACE_BEGIN\n");
  for (int i = 0; i < g_trace_n; i++) {
    printf("%s\n", g_trace[i]);
  }
  printf("TRACE_END\n");
  return g_fail == 0 ? 0 : 1;
}
