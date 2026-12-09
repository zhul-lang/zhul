/* zl_rt_host.c —— 宿主档运行时：外设是可观测的桩，便于"源码 → C → 可执行 → 断言行为"。
 *
 * 模拟输入：每个模拟通道按一张固定序列循环，因此示例（如夜灯）会出现可预期的切换。
 */
#include "zl_rt.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* 调试打印的**唯一实现**（拼接 / 定宽十六进制 / 行缓冲 / 有界超时 / 丢弃计数）。
 * 放在文件顶部：两个档位原语已经在 `zl_rt.h` 里**声明**（定义在本文件后面），
 * 而下面的 `zl_fake_uart` / `zl_rt_init` 都要复位它的丢弃计数表。 */
#include "zl_rt_dbg.h"

#define ZL_MAX_PERIPH 32
#define ZL_MAX_IRQ 16
#define ZL_SERIES_LEN 6

/* 与真机档**同源**的声明（`zl_rt.h`）：宿主档的节拍虽然由主循环推进、没有中断，
 * 但两档共用同一份头文件与同一份调度循环语义 —— 定义也必须逐字一致。 */
volatile u32 zl_tick_ms = 0;

u32 zl_now(void) { return zl_tick_ms; }

/* ── 假微秒时钟（`busy_wait_us` 的宿主档；spec/stdlib.md §1）────────────────
 *
 * 宿主档**不真的 sleep**：`busy_wait_us(us)` 只把 `us` 记进这个时钟 —— 累计值、
 * **每次调用的序列**、当前值都能查，还能 `advance_us` 推进。于是
 * "DS18B20 复位 480 + 存在脉冲 120 + 恢复 1"这类时序在开发机上能**逐微秒断言**，
 * 而不用真等 601µs（一轮 `zl test` 里这种等待会有几百次）。
 *
 * 为什么记录而不是只记总和：驱动的错法常常是"某个时隙宽度写错 1µs"或"顺序反了"，
 * 只看总和可能碰巧对（70+60 = 60+70）。序列能把这些错钉住。 */
/* 容量按"整帧要逐微秒轮询"的器件定：DHT11/22 一帧 40 位 ×（50µs 低 + 26/70µs 高）
 * 约 3200 次 1µs 等待，一条测试里读两帧就 6800+ ⇒ 512 已不够（会在第 513 次
 * busy_wait_us 处点名停机）。16384 次 = 64KB（**只占宿主测试进程的静态 RAM**，
 * 真机档没有这份记录表），足够两帧并留余量。 */
#define ZL_FAKE_CLOCK_MAX_WAITS 16384

static u32 fake_clock_us;  /* 当前虚拟微秒 = 等待之和 + 推进量 */
static u32 fake_waited_us; /* 只有 busy_wait_us 的和 */
static u32 fake_waits[ZL_FAKE_CLOCK_MAX_WAITS];
static u32 fake_waits_n;

void zl_fake_clock_reset(void) {
  fake_clock_us = 0u;
  fake_waited_us = 0u;
  fake_waits_n = 0u;
}

u32 zl_fake_clock_us(void) { return fake_clock_us; }
u32 zl_fake_waited_us(void) { return fake_waited_us; }

u32 zl_fake_wait_us(u32 i) {
  if (i >= fake_waits_n) {
    char msg[96];
    snprintf(msg, sizeof msg, "假时钟只记录了 %u 次等待：第 %u 次不存在",
             (unsigned)fake_waits_n, (unsigned)i);
    zl_panic(msg);
  }
  return fake_waits[i];
}

void zl_fake_clock_advance_us(u32 us) { fake_clock_us += us; }

void zl_busy_wait_us(u32 us) {
  if (fake_waits_n >= ZL_FAKE_CLOCK_MAX_WAITS)
    zl_panic("假微秒时钟的等待记录超过上限（16384 次）—— 测试里 busy_wait_us 调用太多，"
             "加一条 fake_clock_reset() 或把循环拆小");
  fake_waits[fake_waits_n++] = us;
  fake_waited_us += us;
  fake_clock_us += us;
}

/* ── 微秒时基（`us_now()` / `us_since()`；spec/stdlib.md §1.3）──────────────
 *
 * **与 `busy_wait_us` 同一个假微秒时钟**（这句话就是全部设计）：
 *   · `us_now()` 读到的就是 `fake_clock_us()`；
 *   · `fake_clock_advance_us(n)` 推进它也推进 `us_now()`；
 *   · `busy_wait_us(n)` 既记等待、也让 `us_now()` 前进 n。
 * 于是"测脉宽"在开发机上可以**确定性**驱动：推进虚拟时间 → 读时刻 → 两个时刻相减，
 * 不需要真的等（DHT22 一帧就有 40 个位、每个位 50–70µs）。
 *
 * `us_since` 不在这里实现：它是 `zl_rt.h` 的 `static inline`（两档同一份减法）。 */
u32 zl_us_now(void) { return fake_clock_us; }

/* `Timer.Capture.capture_edge(timeout_us)`：**软件轮询**捕获（真机档同一套逻辑，
 * 见 `zl_rt_bare.c`）。宿主档只有一处差别：时间不会自己走 —— 没人替它推进假时钟，
 * 所以**每次轮询推 1µs**（"这一轮花了 1µs"）。于是：
 *   · 等一条由**时间驱动的假从机**（如 `onewire_presence`）的边沿时，推进到那一刻就
 *     停 ⇒ 返回的时间戳是**确定**的；
 *   · 超时也确定：`fake_clock_us` 恰好 +timeout_us，不早不晚（可以断言）；
 *   · 分辨率就是 1µs（真机档是轮询周期）。
 * 返回值是**时刻**、没有能表达超时的值（0 也是合法时刻）⇒ 超时**点名停机**，
 * 不返回哨兵值糊过去。 */
u32 zl_timer_capture_edge(int h, u32 timeout_us) {
  bool level0 = zl_gpio_read(h);
  u32 i;
  for (i = 0; i < timeout_us; i++) {
    zl_fake_clock_advance_us(1u);
    if (zl_gpio_read(h) != level0) {
      return fake_clock_us;
    }
  }
  {
    char msg[128];
    snprintf(msg, sizeof msg,
             "Timer.Capture.capture_edge 超时：%u µs 内没有电平变化"
             "（宿主档把假时钟推了同样多的 µs）",
             (unsigned)timeout_us);
    zl_panic(msg);
  }
  return 0u; /* 走不到：zl_panic 不返回 */
}

/* ── 假 1-Wire 从机模型（宿主档；`bind line = FakeGpio()` + `line.onewire(…)`）──
 *
 * 一条 1-Wire 线是**线与**：主机拉低就是低，否则由从机/上拉决定。这个模型就按这条
 * 物理事实实现，时间基是上面的假微秒时钟：
 *   · 主机拉低 ≥ `tRSTL`(480µs) 后释放 ⇒ 从机在 `presence_high_us` 之后把线拉低
 *     `presence_low_us`（DS18B20 的 tPDHIGH 15–60 / tPDLOW 60–240，AC 表 p.4）；
 *   · 读时隙（主机释放后 ≤ `tRDV` 采样）：按脚本回放**下一位**（0 = 从机拉低、1 = 放开）；
 *   · 其余时候线空闲为高（外部上拉）。
 * 位流**取完就停**（返回高），不循环、不补 0 —— "没有更多位"与"从机放开"在电气上
 * 是同一件事，测试要断言的就是这个确定的状态。 */
/* 位脚本上限：**128 位**。定这个数的理由不是拍脑袋 —— 它要装得下真实器件的
 * 最小完整事务：DS18B20 的「Skip ROM(0xCC) → Convert T(0x44) → 等转换 →
 * Skip ROM → Read Scratchpad(0xBE) → 读 9 字节暂存器（含第 9 字节 CRC）」
 * 的读阶段就是 **9 × 8 = 72 位**；ROM 命令的 8 字节 = 64 位。
 * 以前是 64 ⇒ 一次装不下 72 位，测 DS18B20 只能分两段装脚本（假器件的上限
 * 漏进了测试写法）。到 128 位有 56 位余量（足以覆盖 1-Wire 的 64 位 ROM + 命令
 * 之外的读回），同时仍是宿主档每个句柄 128 B 的静态内存量级，可忽略。
 * 超了照旧**点名停机**（不许静默截断：静默截断会让"读到全 1"看起来像器件数据）。 */
#define ZL_FAKE_1W_MAX_BITS 128
/* 复位低电平门限：tRSTL ≥ 480µs（DS18B20 AC 表）。时隙低电平最长 120µs，两者能分开。 */
#define ZL_FAKE_1W_RESET_US 480u
/* 读时隙的采样窗口：手册 tRDV ≤ 15µs；这里放到 30µs，给"实现余量"留空间，
 * 同时仍远小于一个时隙（60µs）—— 写时隙（60µs 低）不会被误当读时隙。 */
#define ZL_FAKE_1W_SAMPLE_US 30u

static bool fake_1w_on[ZL_MAX_PERIPH];
static u8 fake_1w_bits[ZL_MAX_PERIPH][ZL_FAKE_1W_MAX_BITS];
static u32 fake_1w_nbits[ZL_MAX_PERIPH];
static u32 fake_1w_at[ZL_MAX_PERIPH];
static u16 fake_1w_presence_high_us[ZL_MAX_PERIPH];
static u16 fake_1w_presence_low_us[ZL_MAX_PERIPH];
static bool fake_1w_host_low[ZL_MAX_PERIPH];
static bool fake_1w_was_low[ZL_MAX_PERIPH];
static u32 fake_1w_low_at[ZL_MAX_PERIPH];
static u32 fake_1w_high_at[ZL_MAX_PERIPH];
static bool fake_1w_presence_on[ZL_MAX_PERIPH];
static u32 fake_1w_presence_start[ZL_MAX_PERIPH];
static bool fake_1w_post_presence[ZL_MAX_PERIPH];

/* ── 假波形回放（`bind line = FakeGpio()` + `line.onewire_wave(durs_us)`）──
 *
 * 1-Wire 的位脚本只能表达"读时隙里回放一位"，表达不了**脉宽**（DHT11/22 的 0 位
 * 高电平 26–28µs、1 位 70µs，响应 80µs 低 + 80µs 高）。这里的模型把一条**完整波形**
 * 按假微秒时钟逐段回放：电平从**高**开始逐段交替，第 i 段持续 `durs[i]` 微秒；
 * 段用完 = 空闲高。单线传感器的一帧天然就是"高-低-高-低"交替的（连续同电平只会
 * 被合并成一段），所以一个时长数组就够，不用再传一份电平数组。
 *
 * **触发点**是主机的一次释放：拉低 ≥1000µs 再放高（DHT22 的起始 ≥1ms、DHT11 ≥18ms
 * 都满足；DS18B20 的 480µs 复位不会误触发，两套模型互不干扰）。每次触发都从脚本
 * 第 0 段重新开始 ⇒ 同一个脚本可以反复读同一帧。
 *
 * 这是**测试替身**，不是器件模型：它不知道 DHT 的字节/校验和，只回放电平与时间。 */
#define ZL_FAKE_WAVE_MAX 160
#define ZL_FAKE_WAVE_TRIGGER_US 1000u
static bool fake_wave_on[ZL_MAX_PERIPH];
static u16 fake_wave_dur[ZL_MAX_PERIPH][ZL_FAKE_WAVE_MAX];
static u32 fake_wave_n[ZL_MAX_PERIPH];
static bool fake_wave_armed[ZL_MAX_PERIPH];
static u32 fake_wave_start[ZL_MAX_PERIPH];
void zl_fake_onewire(int h, const u8 *bits, u32 n) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeGpio 句柄越界");
  if (n > ZL_FAKE_1W_MAX_BITS)
    zl_panic("假 1-Wire 的位流超过 128 位上限 —— 不许静默截断");
  for (u32 i = 0; i < n; i++)
    if (bits[i] > 1u)
      zl_panic("假 1-Wire 的位流只能是 0/1 —— 不许把 2 当成 1（那会把读时隙的语义改掉）");
  for (u32 i = 0; i < n; i++)
    fake_1w_bits[h][i] = bits[i];
  fake_1w_on[h] = true;
  fake_1w_nbits[h] = n;
  fake_1w_at[h] = 0;
  fake_1w_host_low[h] = false;
  fake_1w_was_low[h] = false;
  fake_1w_presence_on[h] = false;
  fake_1w_post_presence[h] = false;
  fake_wave_on[h] = false;
}

void zl_fake_onewire_presence(int h, u16 high_us, u16 low_us) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeGpio 句柄越界");
  /* 只设定存在脉冲也意味着「这条线上有从机」⇒ 打开 1-Wire 模式
   *（否则读回的还是 FakeGpio 的"上次写入值"，复位永远看不到存在脉冲）。 */
  fake_1w_on[h] = true;
  fake_1w_presence_high_us[h] = high_us;
  fake_1w_presence_low_us[h] = low_us;
  fake_wave_on[h] = false; /* 后装的存在脉冲模型生效（同一根线只有一个从机模型） */
}

/* 装一条完整电平波形（见上面的模型注释）：从高开始交替、每段 >0µs、总段数 ≤160 ——
 * 任一不满足都**点名停机**，不静默容忍。 */
void zl_fake_onewire_wave(int h, const u16 *durs_us, u32 n) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeGpio 句柄越界");
  if (n == 0u)
    zl_panic("假波形脚本不能为空 —— 至少给一段电平/时长");
  if (n > ZL_FAKE_WAVE_MAX)
    zl_panic("假波形脚本超过 160 段上限 —— 不许静默截断");
  for (u32 i = 0; i < n; i++) {
    if (durs_us[i] == 0u)
      zl_panic("假波形脚本不允许 0µs 的段 —— 时长为 0 的边沿在真实总线上不存在");
    fake_wave_dur[h][i] = durs_us[i];
  }
  fake_1w_on[h] = true;
  fake_wave_on[h] = true;
  fake_wave_n[h] = n;
  fake_wave_armed[h] = false;
  fake_wave_start[h] = 0u;
  /* 波形与「位脚本 / 存在脉冲」是同一根线上的两种从机模型：后装的那个生效。 */
  fake_1w_nbits[h] = 0u;
  fake_1w_at[h] = 0u;
  fake_1w_presence_on[h] = false;
  fake_1w_post_presence[h] = false;
}

/* 主机写：跟新线与的另一半；复位释放时安排存在脉冲。 */
static void fake_1w_host_write(int h, bool v) {
  if (!fake_1w_on[h])
    return;
  if (!v) {
    fake_1w_host_low[h] = true;
    fake_1w_was_low[h] = true;
    fake_1w_low_at[h] = fake_clock_us;
    fake_1w_presence_on[h] = false;
    fake_1w_post_presence[h] = false;
    return;
  }
  fake_1w_host_low[h] = false;
  fake_1w_high_at[h] = fake_clock_us;
  if (!fake_1w_was_low[h])
    return;
  fake_1w_was_low[h] = false;
  u32 held = fake_clock_us - fake_1w_low_at[h];
  /* 复位：拉低 ≥ tRSTL ⇒ 从机在 tPDHIGH 之后应答存在脉冲 */
  if (held >= ZL_FAKE_1W_RESET_US && fake_1w_presence_low_us[h] > 0u) {
    fake_1w_presence_on[h] = true;
    fake_1w_presence_start[h] = fake_clock_us + (u32)fake_1w_presence_high_us[h];
    fake_1w_at[h] = 0; /* 复位把位流指针拨回起点（下一次事务重新开始） */
  }
  /* 波形脚本：拉低 ≥1000µs 后释放 = 一帧开始，脚本从第 0 段重新回放
   *（DHT11/22 的起始信号都满足；「反复读同一帧」也靠这条）。 */
  if (fake_wave_on[h] && held >= ZL_FAKE_WAVE_TRIGGER_US) {
    fake_wave_armed[h] = true;
    fake_wave_start[h] = fake_clock_us;
  }
}

/* 主机读：线与后的电平。不消耗脚本的三种情况都先判掉（主机拉低 / 存在脉冲 / 脉冲刚结束）。 */
static bool fake_1w_read(int h) {
  u32 now = fake_clock_us;
  if (fake_1w_host_low[h])
    return false; /* 主机拉低 ⇒ 线与为低 */
  if (fake_wave_on[h]) {
    if (!fake_wave_armed[h])
      return true; /* 还没收到起始信号：空闲高 */
    u32 elapsed = now - fake_wave_start[h];
    u32 acc = 0;
    for (u32 i = 0; i < fake_wave_n[h]; i++) {
      acc += (u32)fake_wave_dur[h][i];
      if (elapsed < acc)
        return (i % 2u) == 0u; /* 第 0 段是高，之后逐段交替 */
    }
    return true; /* 脚本回放完 = 从机放开（空闲高） */
  }
  if (fake_1w_presence_on[h]) {
    if (now < fake_1w_presence_start[h])
      return true; /* 还没到从机应答的时刻 */
    if (now - fake_1w_presence_start[h] < (u32)fake_1w_presence_low_us[h])
      return false; /* 存在脉冲低电平 */
    fake_1w_presence_on[h] = false;
    fake_1w_post_presence[h] = true;
    return true;
  }
  if (fake_1w_post_presence[h])
    return true; /* 脉冲刚结束：高，且**不消耗**位流 */
  if (now - fake_1w_high_at[h] <= ZL_FAKE_1W_SAMPLE_US) {
    /* 读时隙：回放下一位 */
    if (fake_1w_at[h] < fake_1w_nbits[h]) {
      u8 b = fake_1w_bits[h][fake_1w_at[h]++];
      return b != 0u;
    }
    return true; /* 脚本取完 = 从机放开（高） */
  }
  return true; /* 空闲：外部上拉 */
}

/* 模拟输入序列：120 → 25 → 5 → 25 → 120 → 60（按通道相位错开） */
static const u16 analog_series[ZL_SERIES_LEN] = {120, 25, 5, 25, 120, 60};

static bool gpio_last[ZL_MAX_PERIPH];
/* `Gpio.Exti` 边沿极性的"上一拍电平"（task-156；`zl_fake_gpio` 绑定时要重置） */
static u8 gpio_poll_prev[ZL_MAX_PERIPH];
static bool gpio_poll_prev_valid[ZL_MAX_PERIPH];
static int gpio_writes[ZL_MAX_PERIPH];
static int gpio_transitions[ZL_MAX_PERIPH];
static u8 pwm_last[ZL_MAX_PERIPH];
static int pwm_writes[ZL_MAX_PERIPH];
static int uart_bytes[ZL_MAX_PERIPH];
static int uart_frames[ZL_MAX_PERIPH];
static int uart_lines[ZL_MAX_PERIPH];
static bool uart_handles[ZL_MAX_PERIPH];
static int rx_pending[ZL_MAX_PERIPH];
static bool rx_edge[ZL_MAX_PERIPH];
static bool tx_dirty[ZL_MAX_PERIPH];
static int uart_reads[ZL_MAX_PERIPH];
static int uart_flushes[ZL_MAX_PERIPH];
static int uart_write_lines[ZL_MAX_PERIPH];
static int uart_clears[ZL_MAX_PERIPH];
static int uart_error_reads[ZL_MAX_PERIPH];
static u32 uart_baud[ZL_MAX_PERIPH];
static int analog_reads[ZL_MAX_PERIPH];

// ── 测试替身（`bind`，宿主档专用；见 spec/stdlib.md §1.1）──────────────────
// FakeGpio：宿主档本来就在记账（写入/切换/最后值），bind 只是**清零并标记**，
// 让 test 块从确定的状态开始观察。
static bool fake_gpio[ZL_MAX_PERIPH];

/* 调试打印（R13）：某个句柄的发送路径"没有接收方"。
 * 两个写入端是同一个标志：ZL 源码的 `bind console = FakeUart(stall_tx = true)`
 * 与测试 C 侧的 `zl_dbg_set_stalled(h, true)`。 */
static bool dbg_stalled[ZL_MAX_PERIPH];

void zl_fake_gpio(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeGpio 句柄越界");
  fake_gpio[h] = true;
  gpio_writes[h] = 0;
  gpio_transitions[h] = 0;
  gpio_last[h] = false;
  if (h >= 0 && h < ZL_MAX_PERIPH)
    gpio_poll_prev_valid[h] = false; /* 重新绑定时以绑定时的电平为基准 */
  /* 1-Wire 从机模型也清掉：同一条线在下一个 test 块里必须从"没有模型"开始
   * （否则上一个块的位流指针会漏进来，测试之间就互相依赖了）。 */
  fake_1w_on[h] = false;
  fake_1w_nbits[h] = 0u;
  fake_1w_at[h] = 0u;
  fake_1w_presence_high_us[h] = 0u;
  fake_1w_presence_low_us[h] = 0u;
  fake_1w_presence_on[h] = false;
  fake_1w_post_presence[h] = false;
  fake_1w_host_low[h] = false;
  fake_1w_was_low[h] = false;
  fake_wave_on[h] = false;
  fake_wave_n[h] = 0u;
  fake_wave_armed[h] = false;
  fake_wave_start[h] = 0u;
}

u32 zl_fake_gpio_writes(int h) { return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)gpio_writes[h] : 0; }
u32 zl_fake_gpio_transitions(int h) { return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)gpio_transitions[h] : 0; }
bool zl_fake_gpio_last(int h) { return (h >= 0 && h < ZL_MAX_PERIPH) ? gpio_last[h] : false; }

// FakeAnalog：装一组注入读数。序列走完**停在最后一个值**（确定、可预期；
// 不像默认桩那样周期性变化，也不产生超时变体）。
#define ZL_FAKE_SERIES_MAX 64
static u16 fake_series[ZL_MAX_PERIPH][ZL_FAKE_SERIES_MAX];
static int fake_series_len[ZL_MAX_PERIPH];
static int fake_series_at[ZL_MAX_PERIPH];

void zl_fake_analog(int h, const u16 *series, int n) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeAnalog 句柄越界");
  if (n > ZL_FAKE_SERIES_MAX)
    n = ZL_FAKE_SERIES_MAX;
  for (int i = 0; i < n; i++)
    fake_series[h][i] = series[i];
  fake_series_len[h] = n;
  fake_series_at[h] = 0;
  analog_reads[h] = 0;
}

u32 zl_fake_analog_reads(int h) { return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)analog_reads[h] : 0; }

// FakeUart：串口的替身有两件事 —— ①把收发计数清零（查询走下面几个函数）；
// ②装一条**脚本化接收流**：宿主档的读路径（read / take_line / take_frame / rx_len）
// 从这个脚本里按字节交付。为什么必须有它：以前的替身只有"收发计数"，**没法注入模块回包**，
// 于是任何"按协议解析回包"的驱动（AT 指令、Modbus…）在宿主档根本测不了 ——
// 只能断言"能编译"，而那是弱断言（drivers 的门禁要求逐字节对账）。
// 语义是**确定的**：脚本没有字节就是 Empty，不再按时间伪造 `AT+RST` 行；
// `feed()` 追加字节（模拟分片/晚到），`served()` 报告已交付字节数（可核对）。
#define ZL_FAKE_UART_SCRIPT_MAX 1024
static u8 uart_script[ZL_MAX_PERIPH][ZL_FAKE_UART_SCRIPT_MAX];
static int uart_script_len[ZL_MAX_PERIPH];
static int uart_script_at[ZL_MAX_PERIPH];
static bool uart_script_on[ZL_MAX_PERIPH];
static int uart_served[ZL_MAX_PERIPH];
/* 丢弃计数（`rx_dropped` / `tx_dropped`，见 `zl_rt.h` 的说明）：
 *
 * * RX：`zl_rt_tick` 的时间驱动假到达在 `rx_pending == ZL_RX_CAP` 时丢**一整行**
 *   （不是字节）—— 这里按"丢了几个字节"记（一行按 `AT+RST\r\n` 的 8 字节算，
 *   与 `take_line` 交付的那条假行的长度一致），于是应用能看出"有没有静默丢"。
 * * TX：宿主档 `zl_uart_write` 直接交给假接收端（没有队列、没有阻塞），
 *   所以**恒 0** —— 这不是"假装支持"，是这条路径真的不会丢（`spec/stdlib.md` §2.3 写明）。
 */
#ifdef ZL_HAS_UART_DROPPED
static u32 uart_rx_drop[ZL_MAX_PERIPH];
#endif

void zl_fake_uart(int h, const u8 *rx, int n) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeUart 句柄越界");
  uart_bytes[h] = 0;
  uart_frames[h] = 0;
  uart_lines[h] = 0;
  uart_flushes[h] = 0;
  uart_write_lines[h] = 0;
  uart_reads[h] = 0;
  if (n > ZL_FAKE_UART_SCRIPT_MAX)
    zl_panic("FakeUart 的注入脚本超过上限（1024 字节）—— 不许静默截断");
  for (int i = 0; i < n; i++)
    uart_script[h][i] = rx[i];
  uart_script_len[h] = n;
  uart_script_at[h] = 0;
  uart_script_on[h] = true;
  uart_served[h] = 0;
  /* 时间驱动的假到达对脚本化句柄一律关闭（否则"确定"就没了） */
  rx_pending[h] = 0;
  rx_edge[h] = false;
  /* 新装一次替身 = 接收方就位（`stall_tx` 要显式再置上），丢弃计数也清零
   * —— 与其余替身计数（bytes/frames/…）的口径一致：**从确定的零点开始观察**。 */
  dbg_stalled[h] = false;
#ifdef ZL_HAS_UART_DROPPED
  uart_rx_drop[h] = 0u;
#endif
#ifdef ZL_HAS_DBG
  zl_dbg_dropped_count[h] = 0u;
#endif
}

void zl_fake_uart_feed(int h, const u8 *p, u32 n) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeUart 句柄越界");
  if (uart_script_len[h] + (int)n > ZL_FAKE_UART_SCRIPT_MAX)
    zl_panic("FakeUart 的注入脚本超过上限（1024 字节）—— 不许静默截断");
  for (u32 i = 0; i < n; i++)
    uart_script[h][uart_script_len[h] + (int)i] = p[i];
  uart_script_len[h] += (int)n;
  uart_script_on[h] = true;
}

u32 zl_fake_uart_served(int h) { return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)uart_served[h] : 0; }

/* 从脚本里取一个字节（没有则返回 -1）。取走的字节计入 served。 */
static int script_take(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH || !uart_script_on[h])
    return -1;
  if (uart_script_at[h] >= uart_script_len[h])
    return -1;
  int b = uart_script[h][uart_script_at[h]];
  uart_script_at[h]++;
  uart_served[h]++;
  return b;
}

u32 zl_fake_uart_bytes(int h) { return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)uart_bytes[h] : 0; }
u32 zl_fake_uart_frames(int h) { return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)uart_frames[h] : 0; }
u32 zl_fake_uart_lines(int h) { return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)uart_lines[h] : 0; }
u32 zl_fake_uart_flushes(int h) { return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)uart_flushes[h] : 0; }

static void (*zl_gpio_hook)(int, bool) = NULL;

void zl_rt_set_gpio_hook(void (*fn)(int, bool)) { zl_gpio_hook = fn; }

void zl_gpio_set(int h, bool v) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("gpio 句柄越界");
  // 记账用的是**逻辑值**（亮/灭），与引脚极性无关
  if (gpio_writes[h] > 0 && gpio_last[h] != v)
    gpio_transitions[h]++;
  if (gpio_writes[h] == 0 && v)
    gpio_transitions[h]++;
  gpio_last[h] = v;
  gpio_writes[h]++;
  /* 假 1-Wire 从机模型要知道**主机什么时候拉低/释放**（存在脉冲与读时隙都靠它定时） */
  fake_1w_host_write(h, v);
  if (zl_gpio_hook != NULL) {
    zl_gpio_hook(h, v); /* 真机档：写芯片寄存器（极性由引脚描述符决定） */
  }
}

bool zl_gpio_last_write(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? gpio_last[h] : false;
}

/* ── 读引脚（宿主档）：**不假装有硬件输入** ──
 *
 * 宿主档没有引脚模型，所以：
 *   - `bind` 过 FakeGpio 的句柄 → 给确定值（替身的语义是"观测写入"，见 spec/stdlib.md §1.1）；
 *   - 其它句柄 → **点名停机**。以前它返回"上次写入值"，于是真机档与宿主档
 *     **一致地错**（输入读恒为低、与接线无关），而且完全没有提示（docs/15 S28）。
 * 想读真实电平只有两条路：`bind` 替身，或在真机档跑。 */
static bool (*zl_gpio_read_hook)(int) = NULL;

void zl_rt_set_gpio_read_hook(bool (*fn)(int)) { zl_gpio_read_hook = fn; }

bool zl_gpio_read(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH) {
    zl_panic("gpio 句柄越界");
  }
  if (zl_gpio_read_hook != NULL) {
    return zl_gpio_read_hook(h); /* 生成代码装的钩子（宿主档不装；留给 `--emit-c` 对照） */
  }
  if (fake_1w_on[h]) {
    return fake_1w_read(h); /* 假 1-Wire 从机：线与 + 时间 + 脚本（见文件上面那段注释） */
  }
  if (fake_gpio[h]) {
    return gpio_last[h]; /* FakeGpio：确定、可预期（观测写入） */
  }
  zl_panic("宿主档没有输入引脚模型：Gpio.Input*.is_high()/is_low() 读不到真实电平"
           "（用 `bind` 换 FakeGpio，或把输入读放到真机档）");
  return false; /* 不会走到：zl_panic 不返回 */
}

/* 宿主档没有寄存器：输入脚不需要（也无法）配置。真机档由芯片包实现。 */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull) {
  (void)port;
  (void)bit;
  (void)pull;
}

static void (*zl_pwm_hook)(int, u8) = NULL;

void zl_rt_set_pwm_hook(void (*fn)(int, u8)) { zl_pwm_hook = fn; }

void zl_pwm_set(int h, u8 percent) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("pwm 句柄越界");
  pwm_last[h] = percent;
  pwm_writes[h]++;
  if (zl_pwm_hook != NULL) {
    zl_pwm_hook(h, percent); /* 真机档：写定时器比较寄存器 */
  }
}

u8 zl_pwm_last_percent(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? pwm_last[h] : 0;
}

/* ── Pwm 门控/原始比较值（task-103）──
 * 宿主档没有真实定时器：这里只维护**可断言的假模型**（raw 值、门控开关、调用计数）
 * 并打印轨迹。**不假装输出波形**（那是真板/驱动器的事，未验证 ✗）。
 * 语义与 `spec/stdlib.md` 一致：disable ⇒ 引脚物理低（模型只记 enabled=false）；
 * enable ⇒ 恢复门控（比较值不变；从未 set/set_raw 时比较值为复位 0 ⇒ 0%）。 */
static u16 pwm_last_raw[ZL_MAX_PERIPH];
static bool pwm_enabled[ZL_MAX_PERIPH];
static int pwm_raw_writes[ZL_MAX_PERIPH];
static int pwm_enable_calls[ZL_MAX_PERIPH];
static int pwm_disable_calls[ZL_MAX_PERIPH];

void zl_pwm_set_raw(int h, u16 raw) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("pwm 句柄越界");
  pwm_last_raw[h] = raw;
  pwm_raw_writes[h]++;
  printf("zl: pwm[%d] set_raw=%u\n", h, (unsigned)raw);
}

void zl_pwm_enable(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("pwm 句柄越界");
  pwm_enabled[h] = true;
  pwm_enable_calls[h]++;
  printf("zl: pwm[%d] enabled=1 (raw=%u)\n", h, (unsigned)pwm_last_raw[h]);
}

void zl_pwm_disable(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("pwm 句柄越界");
  pwm_enabled[h] = false;
  pwm_disable_calls[h]++;
  printf("zl: pwm[%d] enabled=0 (physical low)\n", h);
}


/* ── PwmPair 互补对（task-164）：宿主档假模型 ──
 * 没有真实高级定时器/互补输出/死区 ⇒ 只维护**可断言的模型状态 + trace**，
 * **不假装输出波形、不假装有故障源**（真板未验证 ✗）。
 * `cbc_active`/`fault_event` 恒 false/0（宿主没有故障检测硬件，如实返回）。 */
static u8 pwm_pair_last[ZL_MAX_PERIPH];
static bool pwm_pair_enabled[ZL_MAX_PERIPH];
static bool pwm_pair_tripped[ZL_MAX_PERIPH];
static u32 pwm_pair_raw_a[ZL_MAX_PERIPH];
static u32 pwm_pair_raw_b[ZL_MAX_PERIPH];

void zl_pwm_pair_set(int h, u8 percent) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("pwm_pair 句柄越界");
  pwm_pair_last[h] = percent;
  printf("zl: pwm_pair[%d] set=%u%%\n", h, (unsigned)percent);
}

void zl_pwm_pair_trip(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("pwm_pair 句柄越界");
  pwm_pair_tripped[h] = true;
  pwm_pair_enabled[h] = false; /* OST：输出被强制到安全电平（模型只记门控关闭） */
  printf("zl: pwm_pair[%d] trip=1 (enabled=0)\n", h);
}

void zl_pwm_pair_release(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("pwm_pair 句柄越界");
  pwm_pair_tripped[h] = false;
  printf("zl: pwm_pair[%d] trip=0 (需再 enable 才恢复门控)\n", h);
}

bool zl_pwm_pair_is_tripped(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? pwm_pair_tripped[h] : false;
}

/* 宿主没有故障源/逐周期限流：如实返回 false/0（不假装有硬件故障）。 */
bool zl_pwm_pair_cbc_active(int h) { (void)h; return false; }
u32 zl_pwm_pair_fault_event(int h) { (void)h; return 0u; }

void zl_pwm_pair_set_raw(int h, u32 a, u32 b) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("pwm_pair 句柄越界");
  pwm_pair_raw_a[h] = a;
  pwm_pair_raw_b[h] = b;
  printf("zl: pwm_pair[%d] set_raw=%u,%u\n", h, (unsigned)a, (unsigned)b);
}

void zl_pwm_pair_enable(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("pwm_pair 句柄越界");
  pwm_pair_enabled[h] = true;
  printf("zl: pwm_pair[%d] enabled=1\n", h);
}

void zl_pwm_pair_disable(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("pwm_pair 句柄越界");
  pwm_pair_enabled[h] = false;
  printf("zl: pwm_pair[%d] enabled=0 (physical low)\n", h);
}


/* 模拟输入：每 4 次读数返回一次"无数据"（tag = 1），其余返回有效读数（tag = 0）。
 * 这样示例里的 `match read() { Lux(v) => …, NoData => … }` 两个分支都会被走到。 */
static u16 (*zl_analog_hook)(int) = NULL;

void zl_rt_set_analog_hook(u16 (*fn)(int)) { zl_analog_hook = fn; }

zl_any zl_analog_read(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("adc 句柄越界");
  if (zl_analog_hook != NULL) {
    return (zl_any){.tag = 0, .payload = (u64)zl_analog_hook(h)}; /* 真机档：读 ADC 数据寄存器 */
  }
  // 装了替身序列就按它走（走完停在最后一个值）
  if (fake_series_len[h] > 0) {
    int i = fake_series_at[h];
    analog_reads[h]++;
    if (i + 1 < fake_series_len[h])
      fake_series_at[h] = i + 1;
    return (zl_any){.tag = 0, .payload = (u64)fake_series[h][i]};
  }
  int n = analog_reads[h]++;
  if (n % 4 == 3)
    return (zl_any){.tag = 1, .payload = 0};
  u16 v = analog_series[(n + h) % ZL_SERIES_LEN];
  return (zl_any){.tag = 0, .payload = (u64)v};
}

u16 zl_any_u16(zl_any a) { return (u16)a.payload; }

/* **`Adc.read_mv()` 的宿主假值**（task-144）：没有真实 VCC/基准 ⇒ 用
 * 「原始码 × 3300 / 4095」的**默认 3.3 V / 12 位**口径；注释写明不是真实电压，
 * 真板未验证 ✗。复用 `zl_analog_read` 的假模型读数（hook / FakeAnalog 序列 / 轮转序列），
 * 换算是 u32 中间量、整数截断（与 8051 实现的 `u16` 毫伏口径一致）。 */
#define ZL_HOST_ADC_VCC_MV 3300u
#define ZL_HOST_ADC_FULL_SCALE 4095u

u16 zl_analog_read_mv(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("adc 句柄越界");
  u16 raw = (u16)zl_analog_read(h).payload;
  return (u16)(((u32)raw * ZL_HOST_ADC_VCC_MV) / ZL_HOST_ADC_FULL_SCALE);
}

void zl_uart_write(int h, const u8 *p, u32 n) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("uart 句柄越界");
  (void)p;
  uart_bytes[h] += (int)n;
  uart_frames[h]++;
  tx_dirty[h] = true;
}

/* ── 接收模型：行按时间到达（每 ZL_RX_PERIOD_MS 一行），与"谁在轮询"无关 ──
 * 这样事件（rx_line）与取行（take_line）共享同一个到达模型：
 *   zl_rt_tick()  每拍推进：到点则 pending++ 并置边沿标志
 *   poll_rx_line  边沿触发：有到达则返回真（消费标志）
 *   take_line     从 pending 取一行；没有则 Empty（tag = 1）
 */
/* 宿主档不安装真实串口驱动：接收由时间驱动的模拟产生（docs/12） */
void zl_rt_set_uart_hooks(int h, const zl_uart_hooks *hooks) {
  (void)h;
  (void)hooks;
}

void zl_rt_register_uart(int h) {
  if (h >= 0 && h < ZL_MAX_PERIPH)
    uart_handles[h] = true;
}

void zl_rt_tick(void) {
  if (ZL_RX_PERIOD_MS == 0 || zl_tick_ms % ZL_RX_PERIOD_MS != 0)
    return;
  for (int h = 0; h < ZL_MAX_PERIPH; h++) {
    if (!uart_handles[h])
      continue;
    if (uart_script_on[h])
      continue; /* 脚本化句柄：字节只来自脚本，不产生时间驱动的假到达 */
    if (rx_pending[h] < ZL_RX_CAP) {
      rx_pending[h]++;
    } else {
#ifdef ZL_HAS_UART_DROPPED
      /* 满了：这一行**丢掉**，但计数（饱和）—— 宿主档也要能测出"没取走就丢" */
      if (uart_rx_drop[h] != 0xFFFFFFFFu) {
        uart_rx_drop[h] += 8u; /* 一行 = "AT+RST\r\n" 的 8 字节 */
      }
#endif
    }
    rx_edge[h] = true;
  }
}

bool zl_uart_poll_rx_line(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    return false;
  if (!rx_edge[h])
    return false;
  rx_edge[h] = false;
  return true;
}

/* 宿主的其余事件不产生（真机档由硬件中断置位） */
bool zl_uart_poll_rx_full(int h) { (void)h; return false; }
bool zl_uart_poll_rx_error(int h) { (void)h; return false; }
bool zl_uart_poll_frame(int h) { (void)h; return false; }
/* **`Gpio.Exti` 的宿主边沿检测**（task-156）：宿主是**假 GPIO**（没有真实输入引脚）——
 * "电平"取最近一次 `zl_gpio_set(h, v)` 的逻辑值（`FakeGpio` 绑定后测试用 `high()/low()`
 * 注入序列）。每次轮询记录上一拍电平：`edge=1` 仅 0→1、`edge=2` 仅 1→0、`edge=3` 任意变化；
 * 一条边沿只交付一次（同电平不再触发）。**不是硬件边沿检测；真板未验证 ✗**。 */
bool zl_gpio_poll_edge_polarity(int h, u8 edge) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    return false;
  u8 cur = zl_gpio_last_write(h) ? 1u : 0u;
  if (!gpio_poll_prev_valid[h]) {
    /* 第一次轮询只记基准，不把"上电电平"当边沿（否则每个事件处理器上电必触发一次）。 */
    gpio_poll_prev_valid[h] = true;
    gpio_poll_prev[h] = cur;
    return false;
  }
  u8 prev = gpio_poll_prev[h];
  gpio_poll_prev[h] = cur;
  switch (edge) {
  case 1:
    return prev == 0u && cur == 1u; /* 上升沿 */
  case 2:
    return prev == 1u && cur == 0u; /* 下降沿 */
  default:
    return cur != prev; /* 任意变化（与旧 `zl_gpio_poll_edge` 同口径） */
  }
}

bool zl_gpio_poll_edge(int h) { return zl_gpio_poll_edge_polarity(h, 3u); }
bool zl_analog_poll_conversion(int h) { (void)h; return false; }
bool zl_uart_poll_tx_empty(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH || !tx_dirty[h])
    return false;
  tx_dirty[h] = false;
  return true;
}

zl_any zl_uart_take_line(int h, u8 *buf, u32 cap) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("uart 句柄越界");
  uart_lines[h]++;
  /* 脚本化句柄：从脚本里取到 '\n' 为止（含 '\n'），没有剩余字节 → Empty。
   * 这是"注入模块回包"的那条路：一次调用交付一条完整行，行为和真机档的
   * 行缓冲一致（真机档由芯片驱动装配好后由 take_line 交付）。 */
  if (uart_script_on[h]) {
    u16 len = 0;
    int b = script_take(h);
    if (b < 0)
      return (zl_any){.tag = 1, .payload = 0};
    while (b >= 0 && len + 1u < cap) {
      buf[len++] = (u8)b;
      if (b == '\n')
        break;
      b = script_take(h);
    }
    buf[len] = 0;
    return (zl_any){.tag = 0, .payload = (u64)len};
  }
  if (rx_pending[h] <= 0)
    return (zl_any){.tag = 1, .payload = 0};
  rx_pending[h]--;
  const char *line = "AT+RST\r\n";
  u32 len = 0;
  for (const char *q = line; *q != '\0' && len + 1 < cap; q++)
    buf[len++] = (u8)*q;
  buf[len] = 0;
  return (zl_any){.tag = 0, .payload = (u64)len};
}

/* ── 中断与临界区 ── */
static zl_isr_t irq_table[ZL_MAX_IRQ];
static int irq_raises[ZL_MAX_IRQ];
static int irq_deferred[ZL_MAX_IRQ];
static bool irq_pending[ZL_MAX_IRQ];
static int critical_depth = 0;
static int critical_sections = 0;

void zl_rt_register_irq(int idx, zl_isr_t fn) {
  if (idx >= 0 && idx < ZL_MAX_IRQ)
    irq_table[idx] = fn;
}

void zl_irq_raise(int idx) {
  if (idx < 0 || idx >= ZL_MAX_IRQ || irq_table[idx] == NULL)
    zl_panic("未登记的中断");
  if (critical_depth > 0) {
    /* 临界区内：延迟到退出时执行（真机档由硬件挂起位实现） */
    irq_pending[idx] = true;
    irq_deferred[idx]++;
    return;
  }
  irq_raises[idx]++;
  irq_table[idx]();
}

void zl_critical_enter(void) {
  if (critical_depth == 0)
    critical_sections++;
  critical_depth++;
}

void zl_critical_exit(void) {
  if (critical_depth == 0)
    zl_panic("critical 不配对");
  critical_depth--;
  if (critical_depth == 0) {
    for (int i = 0; i < ZL_MAX_IRQ; i++) {
      if (irq_pending[i]) {
        irq_pending[i] = false;
        irq_raises[i]++;
        irq_table[i]();
      }
    }
  }
}

void zl_panic(const char *msg) {
  fprintf(stderr, "zl: panic: %s (tick=%u)\n", msg, (unsigned)zl_tick_ms);
  exit(3);
}

u32 zl_add_sat(u32 a, u32 b, u32 max) {
  u32 t = a + b;
  return t > max ? max : t;
}
u32 zl_sub_sat(u32 a, u32 b) { return a > b ? a - b : 0u; }
u32 zl_mul_sat(u32 a, u32 b, u32 max) {
  u64 t = (u64)a * (u64)b;
  return t > (u64)max ? max : (u32)t;
}
/* ── 除法与取余：规范要求「除零/模零 → 运行期 trap」 ──
 *
 * 以前直接生成 `a / b`：除零在 C 里是未定义行为，实测宿主档会静默算出 0，
 * 与规范写明的 trap 不符。这里把它补成与自研后端一致的行为：
 * 除零/模零一律 zl_panic；`INT_MIN / -1` 按 ARM 的 SDIV 语义**回绕**（不成 2 的补码溢出），
 * 显式算出来以避免 C 的 UB —— 两个后端因此逐位一致。 */
u32 zl_udiv_chk(u32 a, u32 b) {
  if (b == 0u)
    zl_panic("除零");
  return a / b;
}
u32 zl_urem_chk(u32 a, u32 b) {
  if (b == 0u)
    zl_panic("模零");
  return a % b;
}
u32 zl_sdiv_chk(u32 a, u32 b) {
  if (b == 0u)
    zl_panic("除零");
  i32 x = (i32)a, y = (i32)b;
  if (x == INT32_MIN && y == -1)
    return (u32)INT32_MIN; /* ARM SDIV 的回绕结果，两个后端一致 */
  return (u32)(x / y);
}
u32 zl_srem_chk(u32 a, u32 b) {
  if (b == 0u)
    zl_panic("模零");
  i32 x = (i32)a, y = (i32)b;
  if (x == INT32_MIN && y == -1)
    return 0u; /* 与 sdiv 的回绕配套：x - (x/y)*y = 0 */
  return (u32)(x % y);
}

u32 zl_add_chk(u32 a, u32 b, u32 max) {
  u32 t = a + b;
  if (t < a || t > max)
    zl_panic("加法溢出 (+?)");
  return t;
}
u32 zl_sub_chk(u32 a, u32 b) {
  if (b > a)
    zl_panic("减法溢出 (-?)");
  return a - b;
}
u32 zl_mul_chk(u32 a, u32 b, u32 max) {
  u64 t = (u64)a * (u64)b;
  if (t > (u64)max)
    zl_panic("乘法溢出 (*?)");
  return (u32)t;
}

/* ── 64 位除法/取余（宿主档：直接用宿主的 64 位运算，除零仍 panic）──
 *
 * 语义与真机档那份（`zl_rt_softdiv.c` 的 64 位长除法核心）**必须逐位一致**：
 * 宿主档是语言行为的参照物，它要是和真机档不一样，"宿主上跑通了"就毫无意义。
 * 边界只有两处会分叉，都按 32 位那套的既有约定显式写出来：
 * 除零/模零 → panic；`INT64_MIN / -1` → 回绕成 `INT64_MIN`（ARM SDIV 的语义）。 */
u64 zl_udiv64_chk(u64 a, u64 b) {
  if (b == 0ull)
    zl_panic("除零");
  return a / b;
}
u64 zl_urem64_chk(u64 a, u64 b) {
  if (b == 0ull)
    zl_panic("模零");
  return a % b;
}
i64 zl_sdiv64_chk(i64 a, i64 b) {
  if (b == 0ll)
    zl_panic("除零");
  if (a == INT64_MIN && b == -1ll)
    return INT64_MIN; /* C 里是 UB（实测宿主上直接 SIGFPE），显式回绕 */
  return a / b;
}
i64 zl_srem64_chk(i64 a, i64 b) {
  if (b == 0ll)
    zl_panic("模零");
  if (a == INT64_MIN && b == -1ll)
    return 0ll; /* 与 sdiv 的回绕配套：a - (a/b)*b = 0 */
  return a % b;
}

/* ── 其余 Uart 方法（宿主档：只做可观测的记录） ──
 * 内建联合的 tag 顺序遵循 spec/stdlib.json：`u16 | Empty` → 0=Ok(载荷), 1=Empty；
 * `u8 | Empty` → 0=Ok(载荷), 1=Empty；`Ok | Timeout` → 0=Ok, 1=Timeout。
 */
zl_any zl_uart_take_frame(int h, u8 *buf, u32 cap) {
  return zl_uart_take_line(h, buf, cap);
}

zl_any zl_uart_read(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("uart 句柄越界");
  uart_reads[h]++;
  /* 脚本化句柄：逐字节交付（字节级协议解析 —— `+IPD,<len>:` 的载荷不是按行结束的，
   * 只有逐字节读才可能既对又不断流）。脚本取完就是 Empty。 */
  if (uart_script_on[h]) {
    int b = script_take(h);
    if (b < 0)
      return (zl_any){.tag = 1, .payload = 0};
    return (zl_any){.tag = 0, .payload = (u64)(u8)b};
  }
  if (rx_pending[h] <= 0)
    return (zl_any){.tag = 1, .payload = 0};
  /* 宿主的简化：有待取行时给一个确定的字节，不消耗队列 */
  return (zl_any){.tag = 0, .payload = (u64)('A' + (u8)(uart_reads[h] % 26))};
}

#ifdef ZL_HAS_UART_DROPPED
u32 zl_uart_rx_dropped(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? uart_rx_drop[h] : 0u;
}

u32 zl_uart_tx_dropped(int h) {
  (void)h; /* 宿主档没有发送队列 ⇒ 恒 0（见文件头那段的说明） */
  return 0u;
}
#endif

u16 zl_uart_rx_len(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    return 0;
  if (uart_script_on[h]) {
    int left = uart_script_len[h] - uart_script_at[h];
    return (u16)(left > 0 ? left : 0);
  }
  return (u16)(rx_pending[h] * 8);
}

zl_any zl_uart_flush(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("uart 句柄越界");
  uart_flushes[h]++;
  /* 宿主档发送立即完成 → Ok */
  return (zl_any){.tag = 0, .payload = 0};
}

void zl_uart_write_line(int h, const u8 *p, u32 n) {
  /* G1：行结束符是 `\r\n`（规范 spec/stdlib.md §2.3 说"追加行结束符"，两档运行时
   * 原先都只 write、不发 CRLF —— 于是按规范写的 AT 驱动在真机上发不出完整命令行）。
   * 行结束符**只有这一处**（同一个函数），两档语义一致。 */
  static const u8 crlf[2] = {'\r', '\n'};
  zl_uart_write(h, p, n);
  zl_uart_write(h, crlf, 2u);
  if (h >= 0 && h < ZL_MAX_PERIPH)
    uart_write_lines[h]++;
}

void zl_uart_clear_errors(int h) {
  if (h >= 0 && h < ZL_MAX_PERIPH)
    uart_clears[h]++;
}

void zl_uart_rx_errors(int h) {
  if (h >= 0 && h < ZL_MAX_PERIPH)
    uart_error_reads[h]++;
}

void zl_uart_set_baud(int h, u32 baud) {
  if (h >= 0 && h < ZL_MAX_PERIPH)
    uart_baud[h] = baud;
}

/* ── I²C 主机（宿主档）：假总线 + 逐字节事务记录 ──────────────────────────
 *
 * 为什么需要这一层：`I2c.Master` 是"读器件寄存器"这类驱动的主干（AT24C02 的
 * 「写 word address → 重复起始 → 读回」、传感器的寄存器读写），而宿主档没有任何
 * 总线控制器。替身把**每一个字节**记下来并打印成一行：
 *
 *   zl: i2c[0] txn=1 [S 0x50+W 0x10 0xA5 P] -> Ok
 *   zl: i2c[0] txn=2 [S 0x50+W 0x00 Sr 0x50+R 0x42 0x00 P] -> Ok
 *   zl: i2c[0] txn=3 [S 0x50+W] -> Nack
 *
 * 于是一个**语言层**测试就能对「起始 / 地址 7 位 + W / 寄存器 / 数据 / 停止」逐字节
 * 对账，而不只是数一数"调用了几次"（弱断言）。
 *
 * 语义是**确定的**：同一份 ZL 片段每次都跑出同一串事务；读方向由脚本回放
 * （`FakeI2c(rx = [...])`），脚本取完**不静默补 0** —— 事务返 `Timeout`。
 * 没 bind 的句柄**点名停机**（宿主档读不到真实总线，不假装成功）。
 */
#define ZL_FAKE_I2C_SCRIPT_MAX 256
#define ZL_I2C_ADDRS 128

static bool i2c_fake[ZL_MAX_PERIPH];
static u8 i2c_script[ZL_MAX_PERIPH][ZL_FAKE_I2C_SCRIPT_MAX];
static int i2c_script_len[ZL_MAX_PERIPH];
static int i2c_script_at[ZL_MAX_PERIPH];
static bool i2c_nak[ZL_MAX_PERIPH][ZL_I2C_ADDRS];
static int i2c_txns[ZL_MAX_PERIPH];
static int i2c_wbytes[ZL_MAX_PERIPH];
static int i2c_served[ZL_MAX_PERIPH];

/* 结果判别值：与 `spec/stdlib.json` 里 `Ok | Nack | Timeout | ArbitrationLost` 的
 * **声明序**一致（生成代码的 `ZlRet_…_from_zl_any` 按 tag 取值）。 */
#define ZL_I2C_OK 0u
#define ZL_I2C_NACK 1u
#define ZL_I2C_TIMEOUT 2u
#define ZL_I2C_ARB_LOST 3u

static const char *i2c_result_name(u8 tag) {
  switch (tag) {
  case ZL_I2C_NACK:
    return "Nack";
  case ZL_I2C_TIMEOUT:
    return "Timeout";
  case ZL_I2C_ARB_LOST:
    return "ArbitrationLost";
  default:
    return "Ok";
  }
}

void zl_fake_i2c(int h, const u8 *rx, int n) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeI2c 句柄越界");
  if (n > ZL_FAKE_I2C_SCRIPT_MAX)
    zl_panic("FakeI2c 的注入脚本超过上限（256 字节）—— 不许静默截断");
  i2c_fake[h] = true;
  for (int i = 0; i < n; i++)
    i2c_script[h][i] = rx[i];
  i2c_script_len[h] = n;
  i2c_script_at[h] = 0;
  i2c_txns[h] = 0;
  i2c_wbytes[h] = 0;
  i2c_served[h] = 0;
  for (int a = 0; a < ZL_I2C_ADDRS; a++)
    i2c_nak[h][a] = false;
}

void zl_fake_i2c_feed(int h, const u8 *p, u32 n) {
  if (h < 0 || h >= ZL_MAX_PERIPH || !i2c_fake[h])
    zl_panic("FakeI2c 句柄未注入（先 `bind bus = FakeI2c(...)`）");
  if (i2c_script_len[h] + (int)n > ZL_FAKE_I2C_SCRIPT_MAX)
    zl_panic("FakeI2c 的注入脚本超过上限（256 字节）—— 不许静默截断");
  for (u32 i = 0; i < n; i++)
    i2c_script[h][i2c_script_len[h] + (int)i] = p[i];
  i2c_script_len[h] += (int)n;
}

void zl_fake_i2c_nak(int h, u8 addr) {
  if (h < 0 || h >= ZL_MAX_PERIPH || !i2c_fake[h])
    zl_panic("FakeI2c 句柄未注入（先 `bind bus = FakeI2c(...)`）");
  if (addr >= (u8)ZL_I2C_ADDRS)
    zl_panic("FakeI2c 的 NAK 地址必须是 7 位（0..0x7F）");
  i2c_nak[h][addr] = true;
}

u32 zl_fake_i2c_transactions(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)i2c_txns[h] : 0;
}
u32 zl_fake_i2c_bytes(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)i2c_wbytes[h] : 0;
}
u32 zl_fake_i2c_served(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)i2c_served[h] : 0;
}

/* 从脚本里取一个应答字节（没有则返回 -1）。取走的字节计入 served。 */
static int i2c_script_take(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    return -1;
  if (i2c_script_at[h] >= i2c_script_len[h])
    return -1;
  int b = i2c_script[h][i2c_script_at[h]];
  i2c_script_at[h]++;
  i2c_served[h]++;
  return b;
}

/* 句柄必须已 bind 成假总线：宿主档没有硬件控制器，**不假装成功**。 */
static void i2c_need_fake(int h, const char *what) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("i2c 句柄越界");
  if (!i2c_fake[h])
    zl_panic(what);
}

/* 7 位地址范围：越界**点名停机**（10 位地址今天语言层表达不出来 ⇒ 不猜、不截断）。 */
static void i2c_check_addr(u8 addr) {
  if (addr >= (u8)ZL_I2C_ADDRS)
    zl_panic("I2C 地址必须是 7 位（0..=0x7F）；10 位地址今天语言层不支持");
}

static void i2c_trace_open(int h, u8 addr, char dir) {
  printf("zl: i2c[%d] txn=%d [S 0x%02X+%c", h, i2c_txns[h], (unsigned)addr, dir);
}

static void i2c_trace_byte(u8 b) { printf(" 0x%02X", (unsigned)b); }

static void i2c_trace_close(const char *note, u8 tag) {
  if (note != NULL)
    printf(" %s", note);
  printf("] -> %s\n", i2c_result_name(tag));
  fflush(stdout);
}

zl_any zl_i2c_write(int h, u8 addr, const u8 *p, u32 n) {
  i2c_need_fake(
      h, "宿主档没有 I2C 主机模型：`I2c.Master.write()` 读不到真实总线"
         "（用 `bind bus = FakeI2c(...)` 换假总线，或把总线调用放到真机档）");
  i2c_check_addr(addr);
  i2c_txns[h]++;
  i2c_trace_open(h, addr, 'W');
  if (i2c_nak[h][addr]) {
    i2c_trace_close(NULL, ZL_I2C_NACK);
    return (zl_any){.tag = ZL_I2C_NACK, .payload = 0};
  }
  for (u32 i = 0; i < n; i++) {
    i2c_trace_byte(p[i]);
    i2c_wbytes[h]++;
  }
  i2c_trace_close("P", ZL_I2C_OK);
  return (zl_any){.tag = ZL_I2C_OK, .payload = 0};
}

zl_any zl_i2c_read(int h, u8 addr, u8 *r, u32 rn) {
  i2c_need_fake(
      h, "宿主档没有 I2C 主机模型：`I2c.Master.read()` 读不到真实总线"
         "（用 `bind bus = FakeI2c(...)` 换假总线，或把总线调用放到真机档）");
  i2c_check_addr(addr);
  i2c_txns[h]++;
  i2c_trace_open(h, addr, 'R');
  if (i2c_nak[h][addr]) {
    i2c_trace_close(NULL, ZL_I2C_NACK);
    return (zl_any){.tag = ZL_I2C_NACK, .payload = 0};
  }
  for (u32 i = 0; i < rn; i++) {
    int b = i2c_script_take(h);
    if (b < 0) {
      /* 脚本取完：**不静默补 0** —— 具名错误 `Timeout`（"器件没在时限内给数据"） */
      i2c_trace_close(NULL, ZL_I2C_TIMEOUT);
      return (zl_any){.tag = ZL_I2C_TIMEOUT, .payload = 0};
    }
    r[i] = (u8)b;
    i2c_trace_byte(r[i]);
  }
  i2c_trace_close("P", ZL_I2C_OK);
  return (zl_any){.tag = ZL_I2C_OK, .payload = 0};
}

zl_any zl_i2c_write_read(int h, u8 addr, const u8 *w, u32 wn, u8 *r, u32 rn) {
  i2c_need_fake(
      h, "宿主档没有 I2C 主机模型：`I2c.Master.write_read()` 读不到真实总线"
         "（用 `bind bus = FakeI2c(...)` 换假总线，或把总线调用放到真机档）");
  i2c_check_addr(addr);
  i2c_txns[h]++;
  i2c_trace_open(h, addr, 'W');
  if (i2c_nak[h][addr]) {
    i2c_trace_close(NULL, ZL_I2C_NACK);
    return (zl_any){.tag = ZL_I2C_NACK, .payload = 0};
  }
  for (u32 i = 0; i < wn; i++) {
    i2c_trace_byte(w[i]);
    i2c_wbytes[h]++;
  }
  /* 重复起始（Sr）：不发停止位，直接再来一个起始 + 地址 + R */
  printf(" Sr 0x%02X+R", (unsigned)addr);
  for (u32 i = 0; i < rn; i++) {
    int b = i2c_script_take(h);
    if (b < 0) {
      i2c_trace_close(NULL, ZL_I2C_TIMEOUT);
      return (zl_any){.tag = ZL_I2C_TIMEOUT, .payload = 0};
    }
    r[i] = (u8)b;
    i2c_trace_byte(r[i]);
  }
  i2c_trace_close("P", ZL_I2C_OK);
  return (zl_any){.tag = ZL_I2C_OK, .payload = 0};
}

bool zl_i2c_probe(int h, u8 addr) {
  i2c_need_fake(
      h, "宿主档没有 I2C 主机模型：`I2c.Master.probe()` 读不到真实总线"
         "（用 `bind bus = FakeI2c(...)` 换假总线，或把总线调用放到真机档）");
  i2c_check_addr(addr);
  i2c_txns[h]++;
  i2c_trace_open(h, addr, 'W');
  if (i2c_nak[h][addr]) {
    i2c_trace_close(NULL, ZL_I2C_NACK);
    return false;
  }
  i2c_trace_close("P", ZL_I2C_OK);
  return true;
}

/* ── SPI 主机（宿主档）：假主机 + MOSI/MISO 逐字节记录 ────────────────────
 *
 * 与 I²C 同一套边界（没 bind 就点名停机；真机档由芯片包实现同名符号）。
 * 事务一行：
 *   zl: spi[0] txn=1 [S mosi 0xA5 0x01 | miso 0x3C 0x00] -> Ok
 *   zl: spi[0] txn=2 [S mosi 0x00 | miso -] -> Ok            （`write`：只发不收）
 * MISO 由脚本回放（`FakeSpi(miso = [...])`）；脚本不够时剩余字节填 `0x00` 并计入
 * `short()` —— **可断言**，不静默。
 */
#define ZL_FAKE_SPI_SCRIPT_MAX 256

static bool spi_fake[ZL_MAX_PERIPH];
static u8 spi_script[ZL_MAX_PERIPH][ZL_FAKE_SPI_SCRIPT_MAX];
static int spi_script_len[ZL_MAX_PERIPH];
static int spi_script_at[ZL_MAX_PERIPH];
static int spi_txns[ZL_MAX_PERIPH];
static int spi_mosi[ZL_MAX_PERIPH];
static int spi_miso[ZL_MAX_PERIPH];
static int spi_short[ZL_MAX_PERIPH];

void zl_fake_spi(int h, const u8 *miso, int n) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeSpi 句柄越界");
  if (n > ZL_FAKE_SPI_SCRIPT_MAX)
    zl_panic("FakeSpi 的注入脚本超过上限（256 字节）—— 不许静默截断");
  spi_fake[h] = true;
  for (int i = 0; i < n; i++)
    spi_script[h][i] = miso[i];
  spi_script_len[h] = n;
  spi_script_at[h] = 0;
  spi_txns[h] = 0;
  spi_mosi[h] = 0;
  spi_miso[h] = 0;
  spi_short[h] = 0;
}

void zl_fake_spi_feed(int h, const u8 *p, u32 n) {
  if (h < 0 || h >= ZL_MAX_PERIPH || !spi_fake[h])
    zl_panic("FakeSpi 句柄未注入（先 `bind s = FakeSpi(...)`）");
  if (spi_script_len[h] + (int)n > ZL_FAKE_SPI_SCRIPT_MAX)
    zl_panic("FakeSpi 的注入脚本超过上限（256 字节）—— 不许静默截断");
  for (u32 i = 0; i < n; i++)
    spi_script[h][spi_script_len[h] + (int)i] = p[i];
  spi_script_len[h] += (int)n;
}

u32 zl_fake_spi_transactions(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)spi_txns[h] : 0;
}
u32 zl_fake_spi_mosi_bytes(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)spi_mosi[h] : 0;
}
u32 zl_fake_spi_miso_bytes(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)spi_miso[h] : 0;
}
/* ── CAN（task-78，方案 B 标量 API；**宿主档只有 FakeCan 是真模型**） ──
 *
 * 证据边界（绝不假装有硬件）：
 *  · 未 `bind bus = FakeCan()` 就调 `send/recv_*` ⇒ **点名停机**（宿主没有真 CAN 控制器）；
 *  · 真机档今天没有芯片驱动（`drivers.h` 无 `zl_can_send`）⇒ cgen 在声明处 `E8002`；
 *  · 假总线：发送帧逐字节记录并打印；接收脚本按**扁平帧编码**回放：
 *    每帧 `id_b3 id_b2 id_b1 id_b0 flags dlc data[dlc]`（flags: bit0=ext, bit1=rtr）。
 *  · 帧缓冲 **32 帧 × 14 B**（id4+flags1+dlc1+data8）；写满后 `send` 返 `MailboxFull`，
 *    **不绕回覆盖**（覆盖会静默丢掉旧帧，比报错更糟）。
 */
#define ZL_FAKE_CAN_FRAMES 32
#define ZL_FAKE_CAN_FRAME_BYTES 14 /* id4 + flags1 + dlc1 + data8 = 14（不是 13） */
#define ZL_FAKE_CAN_SCRIPT_MAX 512
#define ZL_CAN_DLC_MAX 8

static bool can_fake[ZL_MAX_PERIPH];
static u8 can_tx[ZL_MAX_PERIPH][ZL_FAKE_CAN_FRAMES][ZL_FAKE_CAN_FRAME_BYTES];
static int can_tx_count[ZL_MAX_PERIPH];
static int can_bus_errors[ZL_MAX_PERIPH];
static int can_error_after[ZL_MAX_PERIPH]; /* -1 = 不注入 */
static u8 can_script[ZL_MAX_PERIPH][ZL_FAKE_CAN_SCRIPT_MAX];
static int can_script_len[ZL_MAX_PERIPH];
/* 解析后的接收帧队列（`rx_script`/`feed` 的脚本按帧解析；取完即消费） */
static u8 can_rx[ZL_MAX_PERIPH][ZL_FAKE_CAN_FRAMES][ZL_FAKE_CAN_FRAME_BYTES];
static int can_rx_count[ZL_MAX_PERIPH];
static int can_rx_at[ZL_MAX_PERIPH];
/* 最近一次 `recv_into` 取出的帧（读取器用） */
static u32 can_cur_id[ZL_MAX_PERIPH];
/* `on bus.error` 的边沿标记（发送遇 BusError 置位；`zl_can_poll_error` 读到即清） */
static bool can_error_pending[ZL_MAX_PERIPH];
static u32 can_last_error[ZL_MAX_PERIPH];
/* `Can.last_error()` 的错误码快照（task-176；bit0 位错误 / bit1 格式错误 / bit2 ACK
 * 错误 / bit3 bus-off；0 = 无错）。宿主假模型由 FakeCan 注入，与 `on bus.error` 共用。*/
static u8 can_cur_flags[ZL_MAX_PERIPH];
static u8 can_cur_dlc[ZL_MAX_PERIPH];

static void can_need_fake(int h, const char *what) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("CAN 句柄越界");
  if (!can_fake[h])
    zl_panic(what);
}

/* 把扁平脚本按帧解析进接收队列（追加）。malformed ⇒ 点名停机，不静默截断。 */
static void can_parse_script(int h, const u8 *p, int n) {
  int at = 0;
  while (at < n) {
    if (n - at < 6)
      zl_panic("FakeCan 的接收脚本不完整（每帧至少 6 字节：id4+flags+dlc）");
    u8 dlc = p[at + 5];
    if (dlc > ZL_CAN_DLC_MAX)
      zl_panic("FakeCan 的接收脚本 dlc > 8（经典 CAN 帧最多 8 字节）");
    if (n - at - 6 < (int)dlc)
      zl_panic("FakeCan 的接收脚本不完整（dlc 声明的数据字节不够）");
    if (can_rx_count[h] >= ZL_FAKE_CAN_FRAMES)
      zl_panic("FakeCan 的接收队列满（32 帧）—— 不许静默丢弃");
    u8 *f = can_rx[h][can_rx_count[h]++];
    for (int i = 0; i < 6; i++)
      f[i] = p[at + i];
    for (int i = 0; i < (int)dlc; i++)
      f[6 + i] = p[at + 6 + i];
    at += 6 + (int)dlc;
  }
}

void zl_fake_can(int h, const u8 *script, int n) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeCan 句柄越界");
  if (n > ZL_FAKE_CAN_SCRIPT_MAX)
    zl_panic("FakeCan 的注入脚本超过上限（512 字节）—— 不许静默截断");
  can_fake[h] = true;
  for (int i = 0; i < n; i++)
    can_script[h][i] = script[i];
  can_script_len[h] = n;
  can_tx_count[h] = 0;
  can_bus_errors[h] = 0;
  can_error_after[h] = -1;
  can_last_error[h] = 0u;
  can_rx_count[h] = 0;
  can_rx_at[h] = 0;
  can_cur_id[h] = 0;
  can_cur_flags[h] = 0;
  can_cur_dlc[h] = 0;
  can_parse_script(h, script, n);
}

void zl_fake_can_feed(int h, const u8 *p, u32 n) {
  if (h < 0 || h >= ZL_MAX_PERIPH || !can_fake[h])
    zl_panic("FakeCan 句柄未注入（先 `bind bus = FakeCan(...)`）");
  if (can_script_len[h] + (int)n > ZL_FAKE_CAN_SCRIPT_MAX)
    zl_panic("FakeCan 的注入脚本超过上限（512 字节）—— 不许静默截断");
  for (u32 i = 0; i < n; i++)
    can_script[h][can_script_len[h] + (int)i] = p[i];
  can_script_len[h] += (int)n;
  can_parse_script(h, p, (int)n);
}

void zl_fake_can_error_after(int h, u32 n) {
  if (h < 0 || h >= ZL_MAX_PERIPH || !can_fake[h])
    zl_panic("FakeCan 句柄未注入（先 `bind bus = FakeCan(...)`）");
  can_error_after[h] = (int)n;
}

u32 zl_fake_can_sent(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)can_tx_count[h] : 0;
}

static const u8 *can_frame_at(int h, u32 i) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("FakeCan 句柄越界");
  if ((int)i >= can_tx_count[h])
    zl_panic("FakeCan 帧下标越界（sent_id/sent_dlc/sent_byte 读的是已发送帧 0..sent()-1）");
  return can_tx[h][i];
}

u32 zl_fake_can_sent_id(int h, u32 i) {
  const u8 *f = can_frame_at(h, i);
  return ((u32)f[0] << 24) | ((u32)f[1] << 16) | ((u32)f[2] << 8) | (u32)f[3];
}

u8 zl_fake_can_sent_dlc(int h, u32 i) { return can_frame_at(h, i)[5]; }

u8 zl_fake_can_sent_byte(int h, u32 i, u32 j) {
  const u8 *f = can_frame_at(h, i);
  if (j >= ZL_CAN_DLC_MAX)
    zl_panic("FakeCan sent_byte 的字节下标越界（0..=7）");
  return f[6 + j];
}

u32 zl_fake_can_bus_errors(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)can_bus_errors[h] : 0;
}

/* 真 `Can` API 的宿主实现：**只服务 FakeCan**；没 bind 就点名停机。 */
zl_any zl_can_send(int h, u32 id, bool ext, bool rtr, const u8 *data, u32 n) {
  can_need_fake(h,
                "宿主档没有真 CAN 控制器：`Can.send()` 发不出去"
                "（test 里先 `bind bus = FakeCan()`，或把 CAN 调用放到真机档）");
  if (n > ZL_CAN_DLC_MAX)
    zl_panic("Can.send 的数据超过 8 字节（经典 CAN 2.0A/B 单帧上限）");
  if (can_tx_count[h] >= ZL_FAKE_CAN_FRAMES) {
    printf("zl: can[%d] txn=%d -> MailboxFull（32 帧缓冲已满，不绕回覆盖）\n", h,
           can_tx_count[h]);
    return (zl_any){.tag = ZL_CAN_MAILBOX_FULL, .payload = 0};
  }
  u8 *f = can_tx[h][can_tx_count[h]];
  f[0] = (u8)(id >> 24);
  f[1] = (u8)(id >> 16);
  f[2] = (u8)(id >> 8);
  f[3] = (u8)id;
  f[4] = (u8)((ext ? 1 : 0) | (rtr ? 2 : 0));
  f[5] = (u8)n;
  for (u32 i = 0; i < n; i++)
    f[6 + i] = data[i];
  int txn = can_tx_count[h]++;
  printf("zl: can[%d] txn=%d [id=0x%03X ext=%d rtr=%d dlc=%u data", h, txn, (unsigned)id,
         ext ? 1 : 0, rtr ? 1 : 0, (unsigned)n);
  for (u32 i = 0; i < n; i++)
    printf(" %02X", data[i]);
  if (can_error_after[h] >= 0 && txn >= can_error_after[h]) {
    can_bus_errors[h]++;
    can_error_pending[h] = true; /* `on bus.error` 的边沿触发源 */
    /* 与 `Can.error` **同一份快照**：BusError（ACK 缺失/总线错误）记 bit2（ACK 错误），
     * 事件被轮询到的同一 tick 里 `bus.last_error()` 读到它（task-176）。 */
    can_last_error[h] |= 0x4u;
    printf("] -> BusError（注入：error_after=%d）\n", can_error_after[h]);
    return (zl_any){.tag = ZL_CAN_BUS_ERROR, .payload = 0};
  }
  printf("] -> Ok\n");
  return (zl_any){.tag = ZL_CAN_OK, .payload = 0};
}

bool zl_can_recv_ready(int h) {
  can_need_fake(h, "宿主档没有真 CAN 控制器：`Can.recv_ready()` 读不到总线"
                   "（test 里先 `bind bus = FakeCan(...)`）");
  return can_rx_at[h] < can_rx_count[h];
}

u8 zl_can_recv_into(int h, u8 *buf, u32 cap) {
  can_need_fake(h, "宿主档没有真 CAN 控制器：`Can.recv_into()` 读不到总线"
                   "（test 里先 `bind bus = FakeCan(...)`）");
  if (can_rx_at[h] >= can_rx_count[h])
    return 0; /* 没有帧：dlc=0（调用前应查 `recv_ready()`） */
  const u8 *f = can_rx[h][can_rx_at[h]++];
  can_cur_id[h] = ((u32)f[0] << 24) | ((u32)f[1] << 16) | ((u32)f[2] << 8) | (u32)f[3];
  can_cur_flags[h] = f[4];
  can_cur_dlc[h] = f[5];
  u32 dlc = can_cur_dlc[h];
  u32 copy = dlc < cap ? dlc : cap;
  for (u32 i = 0; i < copy; i++)
    buf[i] = f[6 + i];
  return (u8)dlc;
}

/* `Can.recv() -> CanFrame | Empty`（task-111）：与 `recv_into/rx_*` 共用同一个 FIFO。
 *
 * 载荷 = 指向**静态**帧结构的指针（生命周期到下一次 recv 之前，见 `zl_rt.h` 的契约）；
 * 每次先 `memset` 0 —— 生成的联合 `_eq` 用 `memcmp`，填充字节必须确定。
 * 结构布局必须与生成的 `CanFrame` 一致：`u32 id; bool ext; bool rtr; u8 len; u8 data[8];`
 * （声明序 = `spec/stdlib.json` 的 `records.CanFrame.fields`）。 */
static struct {
  u32 id;
  bool ext;
  bool rtr;
  u8 len;
  u8 data[8];
} can_frame_host;

zl_any zl_can_recv(int h) {
  can_need_fake(h, "宿主档没有真 CAN 控制器：`Can.recv()` 读不到总线"
                   "（test 里先 `bind bus = FakeCan(...)`）");
  if (can_rx_at[h] >= can_rx_count[h])
    return (zl_any){.tag = 1, .payload = 0}; /* Empty（声明序第二变体） */
  const u8 *f = can_rx[h][can_rx_at[h]++];
  memset(&can_frame_host, 0, sizeof can_frame_host);
  can_frame_host.id =
      ((u32)f[0] << 24) | ((u32)f[1] << 16) | ((u32)f[2] << 8) | (u32)f[3];
  can_frame_host.ext = (f[4] & 1u) != 0u;
  can_frame_host.rtr = (f[4] & 2u) != 0u;
  can_frame_host.len = f[5];
  for (u32 i = 0; i < 8u; i++)
    can_frame_host.data[i] = (i < (u32)f[5]) ? f[6 + i] : 0u;
  /* 同步标量读取器（`rx_id/rx_dlc/rx_flags` 与 `recv()` 看到同一帧） */
  can_cur_id[h] = can_frame_host.id;
  can_cur_flags[h] = f[4];
  can_cur_dlc[h] = f[5];
  return (zl_any){.tag = 0, .payload = (u64)(uintptr_t)&can_frame_host};
}

bool zl_can_poll_frame(int h) {
  can_need_fake(h, "宿主档没有真 CAN 控制器：`on <bus>.frame` 读不到总线"
                   "（test 里先 `bind bus = FakeCan(rx = [...])`）");
  return can_rx_at[h] < can_rx_count[h];
}

bool zl_can_poll_error(int h) {
  can_need_fake(h, "宿主档没有真 CAN 控制器：`on <bus>.error` 读不到总线"
                   "（test 里先 `bind bus = FakeCan(...)`）");
  bool pending = can_error_pending[h];
  can_error_pending[h] = false; /* 读到即清：边沿语义，不重复触发 */
  return pending;
}

/* `Can.last_error()`（task-176，新增 spec 定义）：错误码快照 —— 见 `zl_rt.h` 的位定义。
 * **宿主假模型**（FakeCan）：由 `zl_fake_can_set_error_bits` / `zl_fake_can_inject_busoff`
 * 注入，`send()` 遇注入的 BusError 时自动记 bit2（ACK 错误），与 `on bus.error` 同一快照。
 * **不是真芯片的错误寄存器**（真机档没有 CAN 驱动；真板未验证 ✗）。 */
u32 zl_can_last_error(int h) {
  can_need_fake(h, "宿主档没有真 CAN 控制器：`Can.last_error()` 读不到总线状态"
                   "（test 里先 `bind bus = FakeCan()`，或把 CAN 调用放到真机档——"
                   "真机档当前无 CAN 驱动）");
  return can_last_error[h];
}

void zl_fake_can_set_error_bits(int h, u32 bits) {
  if (h < 0 || h >= ZL_MAX_PERIPH || !can_fake[h])
    zl_panic("FakeCan 句柄未注入（先 `bind bus = FakeCan(...)`）");
  can_last_error[h] = bits & 0xFu; /* 0 = 清错；bit0 位错误 / bit1 格式 / bit2 ACK / bit3 bus-off */
}

void zl_fake_can_inject_busoff(int h) {
  if (h < 0 || h >= ZL_MAX_PERIPH || !can_fake[h])
    zl_panic("FakeCan 句柄未注入（先 `bind bus = FakeCan(...)`）");
  can_last_error[h] = 0x8u; /* bit3 = bus-off（其余位清零，快照语义明确） */
}

u32 zl_can_rx_id(int h) {
  can_need_fake(h, "宿主档没有真 CAN 控制器：`Can.rx_id()` 读不到总线");
  return can_cur_id[h];
}
u8 zl_can_rx_dlc(int h) {
  can_need_fake(h, "宿主档没有真 CAN 控制器：`Can.rx_dlc()` 读不到总线");
  return can_cur_dlc[h];
}
u8 zl_can_rx_flags(int h) {
  can_need_fake(h, "宿主档没有真 CAN 控制器：`Can.rx_flags()` 读不到总线");
  return can_cur_flags[h];
}

u32 zl_fake_spi_short(int h) {
  return (h >= 0 && h < ZL_MAX_PERIPH) ? (u32)spi_short[h] : 0;
}

static void spi_need_fake(int h, const char *what) {
  if (h < 0 || h >= ZL_MAX_PERIPH)
    zl_panic("spi 句柄越界");
  if (!spi_fake[h])
    zl_panic(what);
}

/* 一个 MISO 字节：脚本给就回放，没脚本就填 0 并计入 short()（不静默）。 */
static u8 spi_take_miso(int h) {
  if (spi_script_at[h] >= spi_script_len[h]) {
    spi_short[h]++;
    return 0u;
  }
  u8 b = spi_script[h][spi_script_at[h]];
  spi_script_at[h]++;
  spi_miso[h]++;
  return b;
}

static void spi_trace_mosi(int h, const u8 *w, u32 n) {
  printf("zl: spi[%d] txn=%d [S mosi", h, spi_txns[h]);
  for (u32 i = 0; i < n; i++) {
    printf(" 0x%02X", (unsigned)w[i]);
    spi_mosi[h]++;
  }
}

void zl_spi_transfer(int h, const u8 *w, u32 wn, u8 *r, u32 rn) {
  spi_need_fake(
      h, "宿主档没有 SPI 主机模型：`Spi.Master.transfer()` 读不到真实总线"
         "（用 `bind s = FakeSpi(...)` 换假总线，或把总线调用放到真机档）");
  spi_txns[h]++;
  /* 长度取**两个缓冲里较短的那个**（`inout` 缓冲超出部分不动） */
  u32 n = wn < rn ? wn : rn;
  spi_trace_mosi(h, w, n);
  printf(" | miso");
  for (u32 i = 0; i < n; i++) {
    r[i] = spi_take_miso(h);
    printf(" 0x%02X", (unsigned)r[i]);
  }
  printf("] -> Ok\n");
  fflush(stdout);
}

void zl_spi_write(int h, const u8 *w, u32 n) {
  spi_need_fake(
      h, "宿主档没有 SPI 主机模型：`Spi.Master.write()` 读不到真实总线"
         "（用 `bind s = FakeSpi(...)` 换假总线，或把总线调用放到真机档）");
  spi_txns[h]++;
  spi_trace_mosi(h, w, n);
  /* 只发不收：MISO 一个字节都不消耗（`-` 表示"这一趟没有读"） */
  printf(" | miso -] -> Ok\n");
  fflush(stdout);
}

void zl_clock_init(void) {
  /* 宿主档没有时钟树：空操作（真机档见 zl_rt_bare.c） */
}

/* ── 调试打印（R13）的宿主档原语：见 zl_rt.h 与 zl_rt_dbg.h ──
 *
 * 宿主档的"发送路径"就是可观测的桩：`zl_uart_write` 记账（bytes/frames），另外把整行
 * **原样写到 stdout** —— 于是 `t=1234\r\n` 这种逐字节断言可以在 stdout 上做
 * （crates/zl/tests/dbg_print.rs）。
 *
 * `dbg_stalled` 是**测试钩子**，模拟"没有任何接收方"（真机上对应串口驱动没装/发送不可用）：
 * 置上之后 `zl_dbg_sink_ready` 恒假 ⇒ 写路径走完有界重试后丢整行 + 计数，主循环不卡。
 * 状态本身声明在文件顶部（`zl_fake_uart` 复位它时要用）。 */
bool zl_dbg_sink_ready(int h) {
  return h >= 0 && h < ZL_MAX_PERIPH && !dbg_stalled[h];
}

void zl_dbg_sink_write(int h, const u8 *p, u32 n) {
  zl_uart_write(h, p, n);
  if (n > 0u) {
    (void)fwrite(p, 1u, (size_t)n, stdout);
    (void)fflush(stdout);
  }
}

void zl_dbg_set_stalled(int h, bool stalled) {
  if (h >= 0 && h < ZL_MAX_PERIPH) {
    dbg_stalled[h] = stalled;
  }
}

/* `FakeUart(stall_tx = true)` 与上面的 C 钩子是**同一个标志**：
 * 一个从 ZL 源码写（bind 参数），一个从测试的 C 侧写。 */
void zl_fake_uart_stall_tx(int h, bool stalled) { zl_dbg_set_stalled(h, stalled); }

void zl_rt_init(void) {
  memset(gpio_last, 0, sizeof(gpio_last));
  memset(gpio_writes, 0, sizeof(gpio_writes));
  memset(gpio_transitions, 0, sizeof(gpio_transitions));
  memset(pwm_last, 0, sizeof(pwm_last));
  memset(pwm_writes, 0, sizeof(pwm_writes));
  memset(uart_bytes, 0, sizeof(uart_bytes));
  memset(uart_frames, 0, sizeof(uart_frames));
  memset(uart_lines, 0, sizeof(uart_lines));
  memset(uart_handles, 0, sizeof(uart_handles));
  memset(rx_pending, 0, sizeof(rx_pending));
  memset(rx_edge, 0, sizeof(rx_edge));
  memset(tx_dirty, 0, sizeof(tx_dirty));
  memset(uart_reads, 0, sizeof(uart_reads));
  memset(uart_flushes, 0, sizeof(uart_flushes));
  memset(uart_write_lines, 0, sizeof(uart_write_lines));
  memset(uart_clears, 0, sizeof(uart_clears));
  memset(uart_error_reads, 0, sizeof(uart_error_reads));
  memset(uart_baud, 0, sizeof(uart_baud));
  memset(uart_script_len, 0, sizeof(uart_script_len));
  memset(uart_script_at, 0, sizeof(uart_script_at));
  memset(uart_script_on, 0, sizeof(uart_script_on));
  memset(uart_served, 0, sizeof(uart_served));
  memset(analog_reads, 0, sizeof(analog_reads));
  memset(dbg_stalled, 0, sizeof(dbg_stalled));
  /* 假 I²C 总线 / 假 SPI：**连"绑定标记"一起清**（与其余替身同一口径：从确定的零点开始） */
  memset(i2c_fake, 0, sizeof(i2c_fake));
  memset(i2c_script_len, 0, sizeof(i2c_script_len));
  memset(i2c_script_at, 0, sizeof(i2c_script_at));
  memset(i2c_nak, 0, sizeof(i2c_nak));
  memset(i2c_txns, 0, sizeof(i2c_txns));
  memset(i2c_wbytes, 0, sizeof(i2c_wbytes));
  memset(i2c_served, 0, sizeof(i2c_served));
  memset(spi_fake, 0, sizeof(spi_fake));
  memset(spi_script_len, 0, sizeof(spi_script_len));
  memset(spi_script_at, 0, sizeof(spi_script_at));
  memset(spi_txns, 0, sizeof(spi_txns));
  memset(spi_mosi, 0, sizeof(spi_mosi));
  memset(spi_miso, 0, sizeof(spi_miso));
  memset(spi_short, 0, sizeof(spi_short));
  /* 假微秒时钟与假 1-Wire 从机：程序启动时从零点开始。
   * （`fake_clock_reset()` 仍然可以单独调用——test 块之间要隔离的是**测试**的观察窗口，
   * 而这里是"整个程序还没跑过任何等待"的状态。） */
  zl_fake_clock_reset();
  memset(fake_1w_on, 0, sizeof(fake_1w_on));
  memset(fake_1w_nbits, 0, sizeof(fake_1w_nbits));
  memset(fake_1w_at, 0, sizeof(fake_1w_at));
  memset(fake_1w_presence_high_us, 0, sizeof(fake_1w_presence_high_us));
  memset(fake_1w_presence_low_us, 0, sizeof(fake_1w_presence_low_us));
  memset(fake_1w_presence_on, 0, sizeof(fake_1w_presence_on));
  memset(fake_1w_post_presence, 0, sizeof(fake_1w_post_presence));
  memset(fake_1w_host_low, 0, sizeof(fake_1w_host_low));
  memset(fake_1w_was_low, 0, sizeof(fake_1w_was_low));
  memset(fake_1w_low_at, 0, sizeof(fake_1w_low_at));
  memset(fake_1w_high_at, 0, sizeof(fake_1w_high_at));
  memset(fake_1w_presence_start, 0, sizeof(fake_1w_presence_start));
#ifdef ZL_HAS_DBG
  /* 丢弃计数表只有在用到 `dbg.*` 时才编进来（见 zl_rt_dbg.h 的 `#ifdef`） */
  for (int i = 0; i < ZL_DBG_MAX_HANDLE; i++)
    zl_dbg_dropped_count[i] = 0u;
#endif
  memset(irq_table, 0, sizeof(irq_table));
  memset(irq_raises, 0, sizeof(irq_raises));
  memset(irq_deferred, 0, sizeof(irq_deferred));
  memset(irq_pending, 0, sizeof(irq_pending));
  critical_depth = 0;
  critical_sections = 0;
  zl_tick_ms = 0;
}

/* 结束时的可观测摘要（宿主档专用，供测试断言） */
void zl_rt_finish(void) {
  printf("zl: ticks=%u\n", (unsigned)zl_tick_ms);
  for (int h = 0; h < ZL_MAX_PERIPH; h++) {
    if (gpio_writes[h] > 0)
      printf("zl: gpio[%d] writes=%d transitions=%d last=%d\n", h,
             gpio_writes[h], gpio_transitions[h], gpio_last[h] ? 1 : 0);
    if (pwm_writes[h] > 0)
      printf("zl: pwm[%d] writes=%d last=%u\n", h, pwm_writes[h],
             (unsigned)pwm_last[h]);
    if (uart_bytes[h] > 0)
      printf("zl: uart[%d] bytes=%d frames=%d\n", h, uart_bytes[h],
             uart_frames[h]);
    if (uart_lines[h] > 0)
      printf("zl: uart[%d] lines=%d\n", h, uart_lines[h]);
    if (uart_reads[h] > 0)
      printf("zl: uart[%d] reads=%d\n", h, uart_reads[h]);
    if (uart_flushes[h] > 0)
      printf("zl: uart[%d] flushes=%d\n", h, uart_flushes[h]);
    if (uart_write_lines[h] > 0)
      printf("zl: uart[%d] write_lines=%d\n", h, uart_write_lines[h]);
    if (analog_reads[h] > 0)
      printf("zl: adc[%d] reads=%d\n", h, analog_reads[h]);
    if (i2c_txns[h] > 0)
      printf("zl: i2c[%d] txns=%d wbytes=%d rbytes=%d\n", h, i2c_txns[h],
             i2c_wbytes[h], i2c_served[h]);
    if (spi_txns[h] > 0)
      printf("zl: spi[%d] txns=%d mosi=%d miso=%d short=%d\n", h, spi_txns[h],
             spi_mosi[h], spi_miso[h], spi_short[h]);
  }
  for (int i = 0; i < ZL_MAX_IRQ; i++) {
    if (irq_raises[i] > 0 || irq_deferred[i] > 0)
      printf("zl: irq[%d] raises=%d deferred=%d\n", i, irq_raises[i],
             irq_deferred[i]);
  }
  if (critical_sections > 0)
    printf("zl: critical sections=%d\n", critical_sections);
}
