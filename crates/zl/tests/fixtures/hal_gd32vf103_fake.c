/* 假寄存器夹具：在**宿主上真跑** GD32VF103 芯片包的 `registers.c`（真源码，不是复制品）。
 *
 * 编译/运行由 `crates/zl/tests/hal_gd32vf103.rs` 负责（`cc -I <芯片包> -I <运行时>` + 运行）。
 *
 * 做法与 `gd32vf103_clock_fake.c` / `hal_ch32v003_fake.c` 同一条：
 *   ① 先 `#include "registers.h"` 拿类型（include guard：后面 registers.c 再包含是空操作）；
 *   ② `#undef` / `#define` 把 `ZL_RCU` / `ZL_GPIOA` / `ZL_USART0` 重定向到假内存；
 *      本夹具只建模 USART0 + GPIOA + RCU 的 `APB2EN`（这三块就是 §3 会碰的全部）；
 *   ③ 再 `#include "registers.c"`（**真源码**；只有 RISC-V 的 `csrci/csrsi` 被
 *      `ZL_CHIP_HOST_TEST` 关掉 —— 宿主 x86/arm64 汇编器不认它们）。
 *
 * **"硬件"怎么模拟**：USART0 的 STAT/DATA/BAUD/CTLx 就是 RAM 里的 32 位字段。
 * 每个用例在调用前把假寄存器摆成某个**起始状态**：
 *   · TBE=1、TC=1：等价于"数据寄存器空、上一帧发完"（UM §16.4.1 p.324 的复位值 0xC0）；
 *   · TBE=0：等价于"数据寄存器还满" ⇒ 驱动器**必须**在写 DATA 前等它，不许直接写；
 *   · TBE 永不置位 ⇒ 驱动器必须**有界**返回/点名停机（本夹具用 `zl_panic` 捕获）。
 * 断言直接读假内存：CRL/CRH 等效的 4 位引脚配置、`RCU_APB2EN` 的 bit14、`BAUD`、
 * `CTL0/CTL1/CTL2`、`DATA`。
 *
 * **位号在这里再写一遍是故意的**（断言不能与被测对象共用同一个宏；来源逐条标 UM 页码）：
 *   STAT @0x00（UM §16.4.1 p.324-326，复位值 0x0000 00C0）
 *     TBE=bit7、TC=bit6、RBNE=bit5、ORERR=bit3、NERR=bit2、FERR=bit1、PERR=bit0；
 *   DATA @0x04（§16.4.2 p.326）DATA[8:0]；
 *   BAUD @0x08（§16.4.3 p.327）INTDIV[15:4] + FRADIV[3:0]；
 *   CTL0 @0x0C（§16.4.4 p.327-328）UEN=bit13、WL=bit12、PCEN=bit10、TEN=bit3、REN=bit2；
 *   CTL1 @0x10（§16.4.5 p.329）STB[13:12]；
 *   CTL2 @0x14（§16.4.6 p.330）。
 *   RCU_APB2EN @0x18（§5.3.7 p.82）：PAEN=bit2、USART0EN=bit14。
 *   GPIOx_CTL0/CTL1（§7.5.1 p.111-113）：每脚 4 位 = MD[1:0] + CTL[1:0]，
 *     AFIO 推挽 50MHz = 0xB、浮空输入 = 0x4。
 *
 * 断言全部打印 `PASS <名字>` / `FAIL <名字>`，最后打印 `SUMMARY pass=N fail=M`；
 * `main` 的返回码 = 是否有失败（0 = 全过）。Rust 侧再核对 pass 数，避免"什么都没跑也算通过"。
 */
#include <setjmp.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

#include "registers.h" /* 先拿类型（include guard）*/

/* ── 假外设（结构体就是寄存器文件；字段偏移由 registers.h 保证）── */
static zl_rcu_t g_rcu;
static zl_gpioa_t g_gpioa;
static zl_usart0_t g_usart0;

#undef ZL_RCU
#define ZL_RCU (&g_rcu)
#undef ZL_GPIOA
#define ZL_GPIOA (&g_gpioa)
#undef ZL_USART0
#define ZL_USART0 (&g_usart0)

/* ── 假 SysTimer：`registers.c` 的 `MTIME`/`MTIME_HI` 用 `#ifndef` 让夹具改写 ──
 *
 * 为什么能这样测：`zl_delay_us` 就是一个"读计数 → 比较差值"的忙等循环，把读数换成
 * **每读一次就前进 `g_mtime_step` 个计数**的假读数，它就能在开发机上真跑，断言的是
 * "至少等够多少个计数"（与 STM32F1 夹具把 `DWT_CYCCNT` 换成假读数同一条做法）。
 *
 * 计数频率按**这块板**的 `[clock]`：8 MHz 晶振 → 核心时钟 8 MHz → SysTimer =
 * 核心时钟 / 4 = **2 MHz** ⇒ 1 µs = 2 个计数（厂商 `n200_timer.h` 的 `TIMER_FREQ`）。
 *
 * 用 **64 位**计数器（hi/lo 两个宏都接进来），因为被测实现读的是 64 位的 `MTIMER`：
 * 只有假成 64 位，"跨过低 32 位回绕仍然算对 µs"这一条才有意义（假成 32 位它必然错，
 * 反而测不出东西）。`step` 由各用例自己摆：延时用非 0、纯读数用 0（确定性）。
 */
static uint64_t g_mtime;
static uint32_t g_mtime_step;

static uint32_t zl_sim_mtime_lo(void) {
  uint32_t v = (uint32_t)g_mtime;
  g_mtime += (uint64_t)g_mtime_step;
  return v;
}
static uint32_t zl_sim_mtime_hi(void) { return (uint32_t)(g_mtime >> 32); }

#undef ZL_GD32_SYSTIMER_MTIME
#define ZL_GD32_SYSTIMER_MTIME (zl_sim_mtime_lo())
#undef ZL_GD32_SYSTIMER_MTIME_HI
#define ZL_GD32_SYSTIMER_MTIME_HI (zl_sim_mtime_hi())

/* ── 位号（故意再写一遍；来源见文件头）── */
#define U_STAT_TBE (1u << 7)
#define U_STAT_TC (1u << 6)
#define U_STAT_RBNE (1u << 5)
#define U_STAT_ORERR (1u << 3)
#define U_STAT_NERR (1u << 2)
#define U_STAT_FERR (1u << 1)
#define U_STAT_PERR (1u << 0)
#define U_STAT_RESET 0xC0u /* TBE | TC（UM p.324 的复位值） */

#define U_CTL0_UEN (1u << 13)
#define U_CTL0_TEN (1u << 3)
#define U_CTL0_REN (1u << 2)

#define RCU_APB2EN_PA (1u << 2)
#define RCU_APB2EN_USART0 (1u << 14)

#define GPIO_RESET 0x44444444u /* UM §7.5.1 p.111 的复位值 */

#define ZL_CHIP_HOST_TEST 1
#include "registers.c"

/* ── 运行时符号（真机档由 zl_rt_bare.c 提供；这里给能链接的最小实现）── */
volatile u32 zl_tick_ms;
void zl_tick_isr(void) { zl_tick_ms++; }

static jmp_buf g_panic_env;
static char g_panic_msg[256];

void zl_panic(const char *msg) {
  snprintf(g_panic_msg, sizeof(g_panic_msg), "%s", msg != NULL ? msg : "(null)");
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

/* 期望某段代码 panic，且消息里含 `needle` */
#define EXPECT_PANIC(name, needle, stmt)                                                           \
  do {                                                                                             \
    g_panic_msg[0] = '\0';                                                                          \
    if (setjmp(g_panic_env) == 0) {                                                                 \
      stmt;                                                                                         \
      printf("  (没有停机，消息为空)\n");                                                            \
      CHECK(name, 0);                                                                                \
    } else {                                                                                          \
      printf("  panic: %s\n", g_panic_msg);                                                           \
      CHECK(name, strstr(g_panic_msg, needle) != NULL);                                              \
    }                                                                                                \
  } while (0)

/* 摆一个起始状态：CAPB2EN 复位为 0（UM §5.3.7 p.82），GPIO 复位值 0x44444444。 */
static void hw_reset(void) {
  memset(&g_rcu, 0, sizeof(g_rcu));
  memset(&g_gpioa, 0, sizeof(g_gpioa));
  memset(&g_usart0, 0, sizeof(g_usart0));
  g_gpioa.CTL0 = GPIO_RESET;
  g_gpioa.CTL1 = GPIO_RESET;
  g_usart0.STAT = U_STAT_RESET; /* TBE=1、TC=1（UM p.324） */
  g_panic_msg[0] = '\0';
}

/* 某根脚的 4 位配置（CTL0 管 0..7、CTL1 管 8..15；UM §7.5.1 p.111-113） */
static uint32_t pin_cfg(int bit) {
  uint32_t word = (bit < 8) ? g_gpioa.CTL0 : g_gpioa.CTL1;
  int idx = (bit < 8) ? bit : bit - 8;
  return (word >> (idx * 4)) & 0xFu;
}

/* 单调毫秒（只用于"有界"这一条：超时路径必须很快返回，不许死等） */
static double now_ms(void) {
  struct timespec ts;
  clock_gettime(CLOCK_MONOTONIC, &ts);
  return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1.0e6;
}

int main(void) {
  /* ══ 1. 初始化：引脚复用 4 位、USART0 时钟位、BAUD、8N1 ══════════════════ */
  {
    hw_reset();
    /* 故意把 PA10 的起始值清成 0（不是复位值 0x4）：这样"驱动真的写了 0x4"
     * 才能被断言到；PA9 的复位值也是 0x4，同样清 0。 */
    g_gpioa.CTL0 = 0u;
    g_gpioa.CTL1 = 0u;
    zl_uart_init_pin(ZL_PORT_A, 9u, 115200u);
    printf("  BAUD=0x%03X CTL0=0x%04X CTL1=0x%04X CTL2=0x%04X APB2EN=0x%08X\n",
           (unsigned)g_usart0.BAUD, (unsigned)g_usart0.CTL0, (unsigned)g_usart0.CTL1,
           (unsigned)g_usart0.CTL2, (unsigned)g_rcu.APB2EN);
    /* ① 引脚复用配置写对了 4 位：PA9 = 0xB（AFIO 推挽 50MHz）、PA10 = 0x4（浮空输入） */
    CHECK("init/PA9(TX) 的 4 位 = 0xB（MD=11 + CTL=10，UM p.112-113）", pin_cfg(9) == 0xBu);
    CHECK("init/PA10(RX) 的 4 位 = 0x4（MD=00 + CTL=01，浮空输入）", pin_cfg(10) == 0x4u);
    CHECK("init/PA8 没被误改（同一 CTL1 的邻居）", pin_cfg(8) == 0u);
    /* ② USART0 的时钟使能位：RCU_APB2EN 的 bit14（UM §5.3.7 p.82），GPIOA 是 bit2 */
    CHECK("init/APB2EN.USART0(bit14) 置起", (g_rcu.APB2EN & RCU_APB2EN_USART0) != 0u);
    CHECK("init/APB2EN.PA(bit2) 置起", (g_rcu.APB2EN & RCU_APB2EN_PA) != 0u);
    /* ③ 波特率寄存器 = round(PCLK2/baud) = round(8e6/115200) = 69 = 0x45
     *   （UM §16.3.2 p.312 式 16-1 的 USARTDIV×16，§16.4.3 p.327 的 INTDIV/FRADIV 编码） */
    CHECK("init/BAUD=0x45（8MHz/115200 的 INTDIV=4 + FRADIV=5）", g_usart0.BAUD == 0x45u);
    /* 8N1：UEN|TEN|REN，WL/PCEN/PM 全 0；CTL1 的 STB=00；CTL2 全 0 */
    CHECK("init/CTL0 = UEN|TEN|REN（8 位、无校验）",
          g_usart0.CTL0 == (U_CTL0_UEN | U_CTL0_TEN | U_CTL0_REN));
    CHECK("init/CTL0 的 WL/PCEN/PM 都是 0（8N1）",
          (g_usart0.CTL0 & ((1u << 12) | (1u << 10) | (1u << 9))) == 0u);
    CHECK("init/CTL1 = 0（STB=00 ⇒ 1 个停止位）", g_usart0.CTL1 == 0u);
    CHECK("init/CTL2 = 0（无流控/DMA/半双工）", g_usart0.CTL2 == 0u);
    CHECK("init/TBE 就绪查询 = 1", zl_uart_tx_ready_pin(ZL_PORT_A, 9u) == 1);
    CHECK("init/绑 RX 脚也认同一个 USART0", zl_uart_tx_ready_pin(ZL_PORT_A, 10u) == 1);
  }

  /* ══ 2. 发一个字节：**先等 TBE**，再写 DATA（UM §16.3.3 p.313 第 7-8 步）══ */
  {
    hw_reset();
    zl_uart_init_pin(ZL_PORT_A, 9u, 115200u);
    g_usart0.DATA = 0u;
    g_usart0.STAT = U_STAT_TBE | U_STAT_TC; /* 数据寄存器空 */
    zl_uart_tx_byte_pin(ZL_PORT_A, 9u, 0x4Fu);
    printf("  TX DATA=0x%03X\n", (unsigned)g_usart0.DATA);
    /* ④ 发一个字节 ⇒ DATA 写入该字节（DATA[8:0]，UM §16.4.2 p.326） */
    CHECK("tx/DATA=0x4F（写入的就是这个字节）", (g_usart0.DATA & 0x1FFu) == 0x4Fu);

    /* **"先等 TBE" 的直接证据**：TBE=0 时调用必须不写 DATA。
     * 这里把 DATA 先放一个哨兵值，TBE=0 ⇒ 期望 panic，且 DATA **仍是哨兵**
     * —— 如果实现不等待就直接写，这条会红。 */
    g_usart0.DATA = 0x155u;
    g_usart0.STAT = 0u; /* TBE=0、TC=0 */
    EXPECT_PANIC("tx/TBE=0 时点名停机（不是直接写）", "TBE",
                 zl_uart_tx_byte_pin(ZL_PORT_A, 9u, 0x5Au));
    printf("  TBE=0 之后 DATA=0x%03X（期望仍是哨兵 0x155）\n", (unsigned)g_usart0.DATA);
    CHECK("tx/TBE=0 时 DATA 没被写（先等 TBE 的证据）", (g_usart0.DATA & 0x1FFu) == 0x155u);

    /* ⑤ TBE 永不来 ⇒ **有界**返回/点名（本夹具用 zl_panic 捕获；不许死循环）：
     * 计时上限 5 秒，远大于 1,000,000 次空转（宿主机上约几毫秒）。 */
    {
      double t0 = now_ms();
      g_usart0.STAT = 0u;
      EXPECT_PANIC("tx/TBE 永不来 ⇒ 有界点名停机", "TBE",
                   zl_uart_tx_byte_pin(ZL_PORT_A, 9u, 0x5Au));
      double dt = now_ms() - t0;
      printf("  超时路径耗时 %.1f ms（上限 5000 ms）\n", dt);
      CHECK("tx/超时路径有界（< 5000 ms，不死等）", dt < 5000.0);
      CHECK("tx/超时后 DATA 仍没被写", (g_usart0.DATA & 0x1FFu) == 0x155u);
    }
  }

  /* ══ 3. TC（发送完成）与 RX、错误位 ══════════════════════════════════════ */
  {
    hw_reset();
    zl_uart_init_pin(ZL_PORT_A, 9u, 115200u);
    g_usart0.STAT = U_STAT_TBE | U_STAT_TC;
    zl_uart_tx_flush_pin(ZL_PORT_A, 9u); /* TC=1：不超时 */
    CHECK("flush/TC=1 时不 panic", 1);

    g_usart0.STAT = U_STAT_TBE; /* TC=0 */
    EXPECT_PANIC("flush/TC 不来 ⇒ 点名停机", "TC", zl_uart_tx_flush_pin(ZL_PORT_A, 9u));

    /* RX：RBNE=1 时读 DATA（UM §16.4.1 p.325 / §16.4.2 p.326） */
    g_usart0.DATA = 0x41u;
    g_usart0.STAT = U_STAT_RBNE;
    CHECK("rx/RBNE=1 查询 = 1", zl_uart_rx_ready_pin(ZL_PORT_A, 9u) == 1);
    CHECK("rx/读到 0x41", zl_uart_rx_byte_pin(ZL_PORT_A, 9u) == 0x41);
    g_usart0.STAT = 0u;
    CHECK("rx/RBNE=0 时查询 = 0", zl_uart_rx_ready_pin(ZL_PORT_A, 9u) == 0);
    CHECK("rx/RBNE=0 时读字节 = -1", zl_uart_rx_byte_pin(ZL_PORT_A, 9u) == -1);

    /* 错误位：STAT 低 4 位 = PERR(0) FERR(1) NERR(2) ORERR(3)，与语言层约定同名同位 */
    g_usart0.STAT = U_STAT_PERR | U_STAT_FERR | U_STAT_ORERR;
    printf("  error_bits=0x%X\n", (unsigned)zl_uart_error_bits_pin(ZL_PORT_A, 9u));
    CHECK("err/错误位 = PERR|FERR|ORERR（0xB）", zl_uart_error_bits_pin(ZL_PORT_A, 9u) == 0xB);
    g_usart0.STAT = U_STAT_NERR;
    CHECK("err/NERR 映射到 bit2", zl_uart_error_bits_pin(ZL_PORT_A, 9u) == 0x4);
    zl_uart_clear_errors_pin(ZL_PORT_A, 9u); /* 读 STAT 再读 DATA：不 panic、不动配置 */
    CHECK("err/清错误序列（读 STAT + 读 DATA）不 panic、CTL0 不变",
          g_usart0.CTL0 == (U_CTL0_UEN | U_CTL0_TEN | U_CTL0_REN));
  }

  /* ══ 4. 改波特率：UM p.326 要求 UEN=0 时写 BAUD（与 STM32F1 直接写 BRR 不同）══ */
  {
    hw_reset();
    zl_uart_init_pin(ZL_PORT_A, 9u, 115200u);
    g_usart0.STAT = U_STAT_TBE | U_STAT_TC;
    zl_uart_set_baud_pin(ZL_PORT_A, 9u, 9600u);
    printf("  BAUD(9600)=%u CTL0=0x%04X\n", (unsigned)g_usart0.BAUD, (unsigned)g_usart0.CTL0);
    CHECK("baud/9600 ⇒ BAUD=833（round(8e6/9600)）", g_usart0.BAUD == 833u);
    CHECK("baud/改完 UEN|TEN|REN 仍使能",
          g_usart0.CTL0 == (U_CTL0_UEN | U_CTL0_TEN | U_CTL0_REN));

    /* TC 不来 ⇒ 改波特率前就点名停机，BAUD 一个字都不写 */
    g_usart0.STAT = U_STAT_TBE;
    {
      uint32_t before = g_usart0.BAUD;
      EXPECT_PANIC("baud/等 TC 超时 ⇒ 点名停机", "TC",
                   zl_uart_set_baud_pin(ZL_PORT_A, 9u, 19200u));
      CHECK("baud/超时后 BAUD 没被改", g_usart0.BAUD == before);
    }
  }

  /* ══ 5. 边界：不是本包的串口脚 / 非法波特率（全部点名，不静默）══════════ */
  {
    hw_reset();
    EXPECT_PANIC("bad/PA8 不是 USART0 的脚", "不是本包实现的串口引脚",
                 zl_uart_init_pin(ZL_PORT_A, 8u, 115200u));
    EXPECT_PANIC("bad/波特率为 0", "波特率不能为 0", zl_uart_init_pin(ZL_PORT_A, 9u, 0u));
    /* 8MHz 下 100 baud ⇒ round(80000) = 80000 > 0xFFFF（INTDIV 超过 12 位） */
    EXPECT_PANIC("bad/太慢的波特率不可表示", "波特率不可表示",
                 zl_uart_init_pin(ZL_PORT_A, 9u, 100u));
  }

  /* ══ 6. 微秒忙等与微秒时基（语言层 `busy_wait_us` / `us_now` 的芯片实现）══════
   *
   * 被测的是 `registers.c` 里**真源码**的 `zl_delay_us` / `zl_chip_us_now`，假的是
   * SysTimer 的读数（见文件上部）。断言分三层：①计数器不走必须**点名停机**；
   * ②"至少等够"（纯忙等，不许少等）；③读的是 64 位、µs 按 u32 回绕，两次读的差
   * 跨过低 32 位计数回绕仍然对（这一条是 64 位读的**判别性**断言：只读低 32 位必红）。 */
  {
    hw_reset();
    /* ① 计数器不走 ⇒ 第一次调用就点名停机（不许返回一个"等过了"的假结果） */
    g_mtime = 100u;
    g_mtime_step = 0u;
    EXPECT_PANIC("delay/SysTimer 不计数 ⇒ 点名停机", "没有在计数", zl_delay_us(10u));

    /* ② 正常路径：8 MHz 板 ⇒ SysTimer 2 MHz ⇒ 1 µs = 2 个计数 */
    g_mtime = 1000u;
    g_mtime_step = 2u;
    zl_delay_us(1000u); /* 第一次调用会先做懒自检；此后的用例 ready 已置起 */

    {
      uint64_t before = g_mtime;
      zl_delay_us(0u);
      CHECK("delay/0us 不消耗计数", g_mtime == before);
    }
    {
      uint64_t before = g_mtime;
      uint64_t used;
      zl_delay_us(1000u);
      used = g_mtime - before;
      printf("  delay_us(1000) 消耗假计数 %llu（期望 >= 2000）\n", (unsigned long long)used);
      CHECK("delay/1000us 至少 2000 个计数（2 MHz 计数频率）", used >= 2000u);
    }
    {
      uint64_t before = g_mtime;
      uint64_t used;
      zl_delay_us(2500u); /* 分块 3 次：1000 + 1000 + 500 */
      used = g_mtime - before;
      printf("  delay_us(2500) 消耗假计数 %llu（期望 >= 5000）\n", (unsigned long long)used);
      CHECK("delay/2500us 分块后至少 5000 个计数", used >= 5000u);
    }

    /* ③ 纯读数：step 摆 0（确定性），µs = 计数 / 2（截断，不四舍五入） */
    g_mtime_step = 0u;
    g_mtime = 5000u;
    CHECK("us_now/5000 计数 = 2500 µs（8 MHz 板：1 µs = 2 计数）", zl_chip_us_now() == 2500u);
    g_mtime = 5201u;
    CHECK("us_now/5201 计数 = 2600 µs（截断到 µs）", zl_chip_us_now() == 2600u);

    /* ④ 读 64 位：低 32 位计数（2 MHz 下 2147 秒）回绕一次，µs 值不受影响；
     *    真正的 µs 回绕是每 2^32 µs（≈71.6 分钟）一次，且 u32 相减仍算得对。 */
    {
      uint32_t t0;
      uint32_t dt;
      g_mtime = ((uint64_t)1u << 33) - 2u; /* µs = 2^32 - 1（即将回绕） */
      t0 = zl_chip_us_now();
      printf("  us_now 回绕前 = 0x%08X（期望 0xFFFFFFFF）\n", (unsigned)t0);
      CHECK("us_now/µs 值 = 0xFFFFFFFF（即将回绕）", t0 == 0xFFFFFFFFu);
      g_mtime = ((uint64_t)1u << 33) + 2u; /* 已跨过 2^32 计数 ⇒ µs = 2^32 + 1 → u32 = 1 */
      dt = zl_chip_us_now() - t0;
      printf("  us_now 跨 u32 回绕后的差值 = %u（期望 2）\n", (unsigned)dt);
      CHECK("us_now/跨 u32 回绕的 us_since 差 = 2 µs（证明读的是 64 位）", dt == 2u);
    }

    /* ⑤ 端到端：等 1000 µs，同一条时间轴上的 us_now 差必须 >= 1000 */
    {
      uint32_t t0;
      uint32_t dt;
      g_mtime = 0u;
      g_mtime_step = 2u;
      t0 = zl_chip_us_now();
      zl_delay_us(1000u);
      dt = zl_chip_us_now() - t0;
      printf("  delay_us(1000) 前后 us_now 差 = %u（期望 >= 1000）\n", (unsigned)dt);
      CHECK("delay/us_now 同一条时间轴：等 1000 µs 后差 >= 1000", dt >= 1000u);
    }
  }

  /* ══ 7. 开漏输出（语言层 `Gpio.OpenDrain` 的芯片实现）════════════════════════
   *
   * 出处：UM Rev1.5 §7.5.1 印刷 p.112-113 —— 输出模式下 `CTL[1:0] = 01` 是**开漏**、
   * `MD[1:0] = 10` 是 2 MHz ⇒ 那根脚的 4 位 = `0b0110 = 0x6`。
   * 为什么必须开漏：推挽输出高、从机（或目标）同时拉低 ⇒ 抢线/对灌电流。
   * 读回必须是 **`ISTAT`**（§7.5.3 p.114，输入状态），**不是** `OCTL` 锁存值 ——
   * 开漏写 1 = 释线，之后线上电平由外部上拉/从机决定。这里把 `OCTL` 与 `ISTAT` 摆成
   * **相反**的值来区分这两条路径（读成 OCTL 的实现会红）。 */
  {
    hw_reset(); /* GPIO 复位值 0x44444444 ⇒ 每根脚 4 位 = 0x4（浮空输入） */

    zl_gpio_init_pin_od(ZL_PORT_A, 1u);
    printf("  CTL0=0x%08X（PA1 的 4 位 = 0x%X）APB2EN=0x%08X\n",
           (unsigned)g_gpioa.CTL0, (unsigned)pin_cfg(1), (unsigned)g_rcu.APB2EN);
    CHECK("od/PA1 的 4 位 = 0x6（CTL=01 开漏 + MD=10 2MHz，UM p.112-113）", pin_cfg(1) == 0x6u);
    CHECK("od/PA0 没被误改（同一 CTL0 的邻居）", pin_cfg(0) == 0x4u);
    CHECK("od/APB2EN.PA(bit2) 置起", (g_rcu.APB2EN & RCU_APB2EN_PA) != 0u);

    /* 写引脚走 BOP 的单次写：写 1 = 低 16 位置位、写 0 = 高 16 位复位（不读改写） */
    g_gpioa.BOP = 0u;
    zl_gpio_write_pin(ZL_PORT_A, 1u, 1u);
    printf("  BOP(写1)=0x%08X\n", (unsigned)g_gpioa.BOP);
    CHECK("od/写 1 走 BOP 低半（bit1 置位 = 释放总线）", g_gpioa.BOP == (1u << 1));
    g_gpioa.BOP = 0u;
    zl_gpio_write_pin(ZL_PORT_A, 1u, 0u);
    printf("  BOP(写0)=0x%08X\n", (unsigned)g_gpioa.BOP);
    CHECK("od/写 0 走 BOP 高半（bit17 复位 = 拉低）", g_gpioa.BOP == (1u << 17));

    /* 读回 = ISTAT，不是 OCTL：OCTL=1（最后写的）但 ISTAT=0（线上被拉低）⇒ 必须读到低 */
    g_gpioa.OCTL = (1u << 1);
    g_gpioa.ISTAT = 0u;
    CHECK("od/读回走 ISTAT（OCTL=1、ISTAT=0 ⇒ 读到低）", zl_gpio_read_pin(ZL_PORT_A, 1u) == 0u);
    g_gpioa.ISTAT = (1u << 1);
    CHECK("od/ISTAT bit1=1 ⇒ 读到高", zl_gpio_read_pin(ZL_PORT_A, 1u) == 1u);
    g_gpioa.ISTAT = (1u << 1);
    CHECK("od/只读请求的那一根（PA0 仍是低）", zl_gpio_read_pin(ZL_PORT_A, 0u) == 0u);
  }

  printf("\nSUMMARY pass=%d fail=%d\n", g_pass, g_fail);
  return g_fail == 0 ? 0 : 1;
}
