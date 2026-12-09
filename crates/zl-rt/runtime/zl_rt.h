/* zl_rt.h —— zhul运行时接口（由 `zl build` 复制到产物目录）。
 *
 * 宿主档（--target host）：节拍固定 1ms，外设是可观测的桩；
 * 真机档（--target thumbv7m-none-eabi）：同接口，实现由 HAL 提供。
 */
#ifndef ZL_RT_H
#define ZL_RT_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef uint64_t u64;
typedef int8_t i8;
typedef int16_t i16;
typedef int32_t i32;
typedef int64_t i64;
typedef float f32;

/* ── 时间（宿主档以 1ms 为节拍） ──
 *
 * `zl_tick_ms` **必须是 `volatile`**：真机档里它由 SysTick 中断（`zl_tick_isr`）
 * **异步**改写，而主循环那一侧读它来判"节拍变了没有"（生成代码：
 * `u32 now = zl_tick_ms; if (now == zl_last) continue;`）。
 *
 * 不写 `volatile` 时优化器有权把主循环里的读当**冗余读**折叠掉 —— 它看不见中断，
 * 只看见"这一段里没人写过这个全局" —— 于是第二轮的 `now` 与 `zl_last` 恒等，
 * `continue` 被编成一条**永不退出、也不再重读**的 `b .` 自旋。
 * 症状极有欺骗性：SysTick 的 `CTRL/LOAD/VAL` 全对、`zl_tick_ms` 每秒 +1000，
 * 而所有 `every …` 的任务只在上电第一轮（tick 0，任何周期的整数倍）各跑一次。
 * 实测（`-O2`，见 `crates/zl/tests/bare_tick_schedule.rs`）：`zl_tick_ms` 涨到 1100，
 * 两个周期任务各只触发 1 次。详见 docs/15 S32。 */
extern volatile u32 zl_tick_ms;
u32 zl_now(void);

/* ── 微秒级时间（`busy_wait_us`，spec/stdlib.md §1） ──
 *
 * **两档两种实现，接口同名**：
 *  · 宿主档（本头文件 + `zl_rt_host.c`）：**不真的 sleep** —— 写进一个可注入的
 *    **假微秒时钟**（累计值、每次调用的序列、当前值都能查，还能 `advance_us` 推进）。
 *    理由：`zl test` 里连续 480+70+1µs 的等待若真睡，跑一遍测试要真等；而假时钟
 *    让"等待序列"变成**可断言的事实**（1-Wire/DHT 这类驱动的时序逻辑因此能测）。
 *  · 真机档：**由芯片包提供** `zl_delay_us(u32)`（STM32F1 走 DWT 周期计数器；
 *    `n = 0` 立即返回、大于分块上界的值由芯片实现分块）。cgen 生成的 glue 只做
 *    一次转发 + 计数，**不做算术**（所以不会溢出）；芯片包没实现时是 **C 编译期
 *    `#error` 点名**，不是链接期缺符号。
 *
 * 与 `zl_tick_ms`（毫秒调度时基）的关系：`busy_wait_us` **不推进**调度时基 ——
 * 它是"忙等"，不是"时间流逝"（真机上 SysTick 中断照常走，宿主档为了确定性不推进；
 * 这条差别写在 spec/stdlib.md §1.2，测试里要推进虚拟时间请用 `step(ms)`）。 */
void zl_busy_wait_us(u32 us);

/* 假微秒时钟（**宿主档专用**、仅 `test` 块；真机档不定义，`test` 块也不进固件）：
 *  - `zl_fake_clock_us`：当前值 = 所有等待之和 + 推进量；
 *  - `zl_fake_waited_us`：所有 `busy_wait_us` 之和（不含推进）；
 *  - `zl_fake_wait_us(i)`：第 i 次等待的值（0 起）；越界**点名停机**，不返回 0；
 *  - `zl_fake_clock_advance_us`：推进（不发生等待）；
 *  - `zl_fake_clock_reset`：清零（值 + 序列）。 */
u32 zl_fake_clock_us(void);
u32 zl_fake_waited_us(void);
u32 zl_fake_wait_us(u32 i);
void zl_fake_clock_advance_us(u32 us);
void zl_fake_clock_reset(void);

/* ── 微秒时基（`us_now()` / `us_since()` / `Timer.Capture`，spec/stdlib.md §1.3） ──
 *
 * **测脉宽**要的是"读时刻"而不是"等一段"：DHT11/22 的位宽（26–28µs vs 70µs）、
 * HC-SR04 的 ECHO 高电平（58µs/cm）、旋转编码器的抖动窗口全是**测出来的**。
 * 两档同一个接口名、同一套 32 位无符号语义：
 *  · **宿主档**：`zl_us_now()` 读的就是 `busy_wait_us` 的那个**假微秒时钟**
 *    （`zl_fake_clock_us()` 是它的直读、`zl_fake_clock_advance_us(n)` 能推进）
 *    ⇒ 测试可以确定性驱动，不必真的等。
 *  · **真机档**：由芯片包提供 `zl_chip_us_now()`（STM32F1 = 读 DWT 的 `CYCCNT` 再换算成
 *    µs，与 `zl_delay_us` **同一个计数器**；32 位在 72MHz 下 59.6 秒回绕一次）。
 *    cgen 生成的 glue 只做一次转发（`u32 zl_us_now(void) { return zl_chip_us_now(); }`）；
 *    芯片包没实现时是 **C 编译期 `#error` 点名**，不是链接期缺符号。
 *
 * **回绕**：计数是 32 位、按无符号回绕。所以差值**一律**用 `zl_us_since(t)`
 * （`(u32)(now - t)`，C 的无符号减法天然回绕）；不要自己写 `now - t` —— 语言层的
 * debug 档 `-` 走 `zl_sub_chk`，下溢就 trap，而"跨过 2^32"恰恰是这里的正常输入。 */
u32 zl_us_now(void);

/* `us_since(t)` = 到 `t` 为止经过的微秒数（**回绕安全**，两档同一份实现）。
 *
 * 写成 `static inline`：没有状态、没有分支，两档逐字相同；也避免"宿主一份、裸机一份"
 * 的同一个减法写两遍（写两遍就会有一天只改了一边）。 */
static inline u32 zl_us_since(u32 t) { return (u32)(zl_us_now() - t); }

/* `Timer.Capture.capture_edge(timeout_us)`：等 `on <引脚>` 上的**任意电平变化**，
 * 返回它发生的**微秒时刻**（与 `zl_us_now()` 同一时基 ⇒ 两次捕获用 `zl_us_since()` 相减
 * 就是脉宽，比如 HC-SR04 的 ECHO 高电平段）。
 *
 * `timeout_us` 内没有边沿 ⇒ **点名停机**（`zl_panic`，消息里带已等时长）：
 * 返回值是"时刻"，没有能表达超时的值（0 是合法时刻），所以不返回哨兵值糊过去。
 *
 * 实现是**软件轮询**（读引脚 + `zl_us_now()`），**不占**定时器的输入捕获通道 ——
 * 精度 = 轮询周期（真机未验证）。宿主档每次轮询把假时钟推 1µs，所以等待**消耗虚拟时间**，
 * 超时断言是确定的（`fake_clock_us` 恰好 +timeout_us）。 */
u32 zl_timer_capture_edge(int h, u32 timeout_us);

/* ── 类型由上下文决定的值（tag + 载荷） ──
 *
 * 外设方法（如 `AnalogIn.read()`）的返回类型来自应用侧的上下文
 * （`match sun.read() { Lux(v) => … }` → 应用的 `Reading`），
 * 运行时用 zl_any 传值，生成代码再按应用的类型适配。
 */
typedef struct {
  u8 tag;
  u64 payload;
} zl_any;

u16 zl_any_u16(zl_any a);

/* ── 外设桩（句柄由生成代码给出） ── */
void zl_gpio_set(int h, bool v);
bool zl_gpio_last_write(int h);

/* 读引脚电平（`Gpio.Input*.is_high()/is_low()` 落到这里 —— 见 spec/stdlib.json 的方法表）。
 *
 * **它不是 `zl_gpio_last_write`**：那是"上次写进去的值"（输入脚从不写 ⇒ 恒 false ⇒
 * `is_low()` 恒真、按键永远"被按着"）。这里要求真机档装一个**读钩子**
 * （`zl_rt_set_gpio_read_hook`，生成代码装、落到芯片包的 `zl_gpio_read_pin(port, bit)`
 * 读输入数据寄存器）；没装就是**运行期点名停机**，不退回"上次写入值"。
 * 宿主档没有引脚模型：只有 `bind` 的 FakeGpio 有确定值，其余句柄点名停机。 */
bool zl_gpio_read(int h);

// 测试替身（bind，宿主档专用）
void zl_fake_gpio(int h);
u32 zl_fake_gpio_writes(int h);
u32 zl_fake_gpio_transitions(int h);
bool zl_fake_gpio_last(int h);
/* **假 1-Wire 从机模型**（DS18B20 这类器件的宿主档替身；`bind line = FakeGpio()` 之后用）：
 * `bits` 里每个元素必须是 0/1（一位 = 从机在**读时隙**里回放的电平，按读的顺序取），
 * `onewire_presence(high_us, low_us)` 设定**存在脉冲**（主机把线拉低 ≥480µs 后释放，
 * 从机在 `high_us` 之后把线拉低、持续 `low_us`；不设定 = 总线上没有器件）。
 * 时间基是**假微秒时钟**（`zl_busy_wait_us` / `zl_fake_clock_advance_us`），所以
 * 「存在脉冲宽度 / 写 0 写 1 时隙 / 读时隙采样点」都能逐微秒断言。
 * 电平由**主机写 + 时间 + 脚本**共同决定（线与：主机拉低就一定是低）。 */
void zl_fake_onewire(int h, const u8 *bits, u32 n);
void zl_fake_onewire_presence(int h, u16 high_us, u16 low_us);
/* **假波形回放**（DHT11/22、HC-SR04 这类"用电平脉宽说话"的器件的宿主档替身）：
 * 电平从**高**开始逐段交替，第 i 段持续 `durs_us[i]` 微秒；总段数 ≤160、每段 >0µs；
 * 主机把线拉低 ≥1000µs 后释放 = 脚本从第 0 段重新开始，回放完 = 空闲高。
 * 于是「起始信号 → 响应 80+80µs → 40 位脉宽 → 校验」可以整帧在宿主档断言。 */
void zl_fake_onewire_wave(int h, const u16 *durs_us, u32 n);
void zl_fake_analog(int h, const u16 *series, int n);
u32 zl_fake_analog_reads(int h);
void zl_fake_uart(int h, const u8 *rx, int n);
u32 zl_fake_uart_bytes(int h);
u32 zl_fake_uart_frames(int h);
u32 zl_fake_uart_lines(int h);
u32 zl_fake_uart_flushes(int h);
/* 脚本化接收流：`FakeUart(rx = [...])` 装初始脚本，`feed(...)` 之后再追加
 * （模拟"分片/晚到"的字节）；`served` 是已交付给程序的接收字节数（可断言）。
 * 装了脚本的句柄**不产生**时间驱动的假数据 —— 没有字节就是 Empty。 */
void zl_fake_uart_feed(int h, const u8 *p, u32 n);
u32 zl_fake_uart_served(int h);
/* `FakeUart(stall_tx = true)`：这个假串口的**发送路径不交付字节**（模拟"没有接收方"）
 * —— 调试打印的行会被丢弃并计入 `zl_dbg_dropped()`，**绝不阻塞**（宿主档实现见
 * `zl_rt_host.c`；真机档没有替身，不需要它）。 */
void zl_fake_uart_stall_tx(int h, bool stalled);
void zl_pwm_set(int h, u8 percent);
u8 zl_pwm_last_percent(int h);
/* **Pwm 门控/原始比较值**（task-103；语义见 `spec/stdlib.md` 的 `Pwm` 表）：
 *  · `zl_pwm_set_raw(h, raw)`：直接写比较寄存器值（raw = 该定时器 TOP 范围内的比较值）；
 *    越界检查在**后端**做（AVR 常量 E4001 / 运行期 RJMP 自旋；C 宿主模型无 TOP，按 u16 收）。
 *  · `zl_pwm_enable(h)`：恢复输出门控（比较值不变；从未 set ⇒ 比较值 = 复位 0 ⇒ 0%）。
 *  · `zl_pwm_disable(h)`：输出断开、引脚回到 **GPIO 物理低**（与 invert 无关），比较值保留。
 * **真机档未做**：芯片驱动 hook（`zl_pwm_hook`）只有 percent 入口 ⇒ cgen 对真机档这 3 个方法
 * 报 `E8002` 点名（不留 undefined symbol，也不假装真机可用）。 */
void zl_pwm_set_raw(int h, u16 raw);
void zl_pwm_enable(int h);
void zl_pwm_disable(int h);
/* **`PwmPair` 互补对（task-164）：只在 C 宿主档实现**（`zl_rt_host.c` 的假模型）。
 *
 * 宿主没有真实高级定时器 ⇒ 这里**只记录可断言的模型状态 + trace**：
 *  · `set(percent)`：记录每句柄**高电平占比**（u8，0..=100 语义，与 `spec/stdlib.md` 一致）；
 *  · `set_raw(a, b)`：记录 A/B 两个比较值（宿主没有 TOP 概念，按 u32 原样记）；
 *  · `enable/disable`：输出门控开关（模型只记状态，**不假装输出波形**）；
 *  · `trip/release/is_tripped`：软件 OST 锁存/释放（trip 同时把 enabled 置 false，
 *    与真机 OST 强制安全电平的方向一致；release 不自动恢复门控）；
 *  · `cbc_active`：本来要读 `FHx_STATUS.CBC_ON`（逐周期限流是否在起作用）——宿主没有
 *    故障源 ⇒ **恒 false**（如实返回，不假装有故障）；
 *  · `fault_event`：本来读 `FHx_STATUS` 的故障事件计数/状态——宿主**恒 0**。
 *
 * **真机档未做 ✗**：C 后端对真机档 `PwmPair` 仍是**声明级 E8002**（互补/死区需要高级定时器
 * 驱动接口与芯片事实，未取证）⇒ 裸机运行时不需要这些符号。**真板未验证 ✗**。 */
void zl_pwm_pair_set(int h, u8 percent);
void zl_pwm_pair_trip(int h);
void zl_pwm_pair_release(int h);
bool zl_pwm_pair_is_tripped(int h);
bool zl_pwm_pair_cbc_active(int h);
u32 zl_pwm_pair_fault_event(int h);
void zl_pwm_pair_set_raw(int h, u32 a, u32 b);
void zl_pwm_pair_enable(int h);
void zl_pwm_pair_disable(int h);
zl_any zl_analog_read(int h);
/* **`Adc.read_mv()`**（task-144）：返回**毫伏**（`u16`，整数截断）。
 *
 * **宿主档是假值，不是真实 VCC**：宿主没有真实电源/基准 —— 实现按
 * 「注入的原始码 × 3300 mV / 4095（12 位）」换算，默认口径 = **3.3 V / 12 位**；
 * 仅用于把「换算逻辑 + 业务代码」跑通，**不能当作真实电压**（真板未验证 ✗）。
 * 真机档：芯片包今天没有 `zl_analog_read_mv` 实现、也没有 VCC/BGV 校准事实
 * ⇒ cgen 对真机档 `read_mv()` 报 `E8002` 点名（不产生未定义符号、不假装可用），
 * 所以裸机运行时不需要这个符号。 */
u16 zl_analog_read_mv(int h);
void zl_uart_write(int h, const u8 *p, u32 n);
zl_any zl_uart_take_line(int h, u8 *buf, u32 cap);
zl_any zl_uart_take_frame(int h, u8 *buf, u32 cap);
zl_any zl_uart_read(int h);
u16 zl_uart_rx_len(int h);
/* 丢弃计数（`spec/stdlib.md` §2.3 的 `rx_dropped` / `tx_dropped`）：
 *
 * * `zl_uart_rx_dropped(h)`：接收方向**被丢掉**的字节数（行缓冲/环满、行还没被取走
 *   又来字节、没有接收方）。饱和计数（真机档 u16 到 65535 为止；AVR 后端自己的环是
 *   255，见 `zl-cgen-avr`），**读它不清零**。
 * * `zl_uart_tx_dropped(h)`：发送方向**没交出去**的字节数（没有装驱动、发送队列满）。
 *   宿主档没有发送队列 ⇒ 恒 0（如实返回 0，不假装有硬件丢包）。
 *
 * 这两个**不是错误码**：丢字节不产生 `rx_errors` 的那三个位（帧/校验/溢出），它是
 * "软件侧没接住"，所以单独计数、让应用自己判断。 */
u32 zl_uart_rx_dropped(int h);
u32 zl_uart_tx_dropped(int h);
zl_any zl_uart_flush(int h);
void zl_uart_write_line(int h, const u8 *p, u32 n);
void zl_uart_clear_errors(int h);
void zl_uart_rx_errors(int h);
void zl_uart_set_baud(int h, u32 baud);

/* ── I²C **主机**（`I2c.Master`，spec/stdlib.json 与 spec/stdlib.md §2.3）──
 *
 * 宿主档没有 I²C 控制器：只有 `bind bus = FakeI2c(...)` 之后这些调用才有确定的语义
 * （假总线：逐字节记录 + 脚本化应答 + 可把某个地址标成 NAK）；**没 bind 就点名停机**，
 * 不假装有硬件、也不静默返回一个"看起来成功"的值。真机档由芯片包的驱动实现同名符号 ——
 * 没实现就是**链接期点名缺符号**（今天就是这样，如实登记）。
 *
 * 返回 `zl_any`：`Ok | Nack | Timeout | ArbitrationLost` 的判别值按 spec 里的**声明序**
 * （0 = Ok、1 = Nack、2 = Timeout、3 = ArbitrationLost），由生成代码
 * `ZlRet_…_from_zl_any` 适配成语言层的联合体。
 *
 * 地址一律是 **7 位**（`0..=0x7F`）；越界**点名停机**，不静默截断
 * （10 位地址今天语言层表达不出来 ⇒ 不猜）。
 */
zl_any zl_i2c_write(int h, u8 addr, const u8 *p, u32 n);
zl_any zl_i2c_write_read(int h, u8 addr, const u8 *w, u32 wn, u8 *r, u32 rn);
zl_any zl_i2c_read(int h, u8 addr, u8 *r, u32 rn);
bool zl_i2c_probe(int h, u8 addr);

/* 假 I²C 总线的注入与查询（宿主档专用；真机档不定义、也不该被调用）。
 * `rx` = 读事务逐字节应答的脚本（取完 → 事务返 `Timeout`，不静默补 0）；
 * `nak(addr)` = 该 7 位地址此后**永不应答**；`feed` 追加脚本。 */
void zl_fake_i2c(int h, const u8 *rx, int n);
void zl_fake_i2c_feed(int h, const u8 *p, u32 n);
void zl_fake_i2c_nak(int h, u8 addr);
u32 zl_fake_i2c_transactions(int h);
u32 zl_fake_i2c_bytes(int h);
u32 zl_fake_i2c_served(int h);

/* ── SPI **主机**（`Spi.Master`）──
 *
 * 与 I²C 同一套边界：宿主档只有 `bind s = FakeSpi(...)` 才有确定语义；真机档缺符号。
 * `transfer` 的长度取**两个缓冲里较短的那个**（`inout` 缓冲超出部分不动），
 * MISO 由脚本回放；脚本不够时剩余字节填 `0x00` 并计入 `short()`（可断言、不静默）。
 */
void zl_spi_transfer(int h, const u8 *w, u32 wn, u8 *r, u32 rn);
void zl_spi_write(int h, const u8 *w, u32 n);

/* ── CAN（task-78，**方案 B 标量 API**；真机档无 C 驱动 ⇒ cgen 声明级 E8002） ──
 *
 * 语义与 `spec/stdlib.md §2.3` 一致：`send` 用标量 + 定长数组、`recv` 用
 * `recv_ready()` + `recv_into(buf)` 两步、id/flags 用读取器 —— **不引入 `Frame` 记录**。
 * `send` 的返回是内建联合（`Ok | MailboxFull | BusError`），宿主档按 `zl_any` 的 tag 传：
 * `ZL_CAN_OK`/`ZL_CAN_MAILBOX_FULL`/`ZL_CAN_BUS_ERROR`。
 *
 * **证据边界**：宿主档没有真 CAN 控制器 —— 只有 `bind bus = FakeCan()` 的假总线是真的
 *（帧缓冲/脚本回放/错误注入都可逐字节断言）；没 bind 就调 ⇒ **点名停机**，绝不假装发送。
 * 真机档（芯片包）今天**没有任何 CAN 驱动**（`drivers.h` 里没有 `zl_can_send`），
 * 所以 `Can` 声明在真机档被 `E8002` 点名（见 `zl-cgen` 的 `check_periph_config`）。 */
#define ZL_CAN_OK 0
#define ZL_CAN_MAILBOX_FULL 1
#define ZL_CAN_BUS_ERROR 2
zl_any zl_can_send(int h, u32 id, bool ext, bool rtr, const u8 *data, u32 n);
bool zl_can_recv_ready(int h);
u8 zl_can_recv_into(int h, u8 *buf, u32 cap);
/* `Can.recv() -> CanFrame | Empty`（task-111）：返回 `zl_any`。
 *
 * **载荷契约**（与生成的 `CanFrame` 结构体逐字节兼容）：
 * `zl_any.payload` = **指向帧结构的指针**（`(u64)(uintptr_t)&frame`）；该结构体布局固定为
 * `u32 id; bool ext; bool rtr; u8 len; u8 data[8];`（声明序 = `spec/stdlib.json` 的
 * `records.CanFrame.fields`）。宿主运行时用**静态存储**放帧（生命周期到下一次 recv 之前），
 * 且每次先清零（填充字节确定 ⇒ 联合 `memcmp` 比较才可复现）。
 * tag：`0` = Ok(CanFrame)、`1` = Empty（与 `CanFrame | Empty` 的声明序一致）。
 * 与 `recv_into/rx_*` **共用同一个接收 FIFO**，混用会互相消费。 */
zl_any zl_can_recv(int h);
/* **`on bus.frame` / `on bus.error` 的轮询助手**（task-133；宿主档，服务 FakeCan）：
 *  · `zl_can_poll_frame(h)`：接收 FIFO 里有**未处理帧** ⇒ 真（**电平**语义：
 *    处理器应调 `recv()`/`recv_into()` 消费，否则下一次轮询还会真）；
 *  · `zl_can_poll_error(h)`：自上次查询以来发生过 `BusError`（发送遇错）⇒ 真，
 *    读到即清（**边沿**语义，不静默重复触发）。
 * 真机档 `Can` 声明在 cgen 被声明级 `E8002` 拦住 ⇒ 真机产物不会引用这两个符号。 */
bool zl_can_poll_frame(int h);
bool zl_can_poll_error(int h);
/* `Can.last_error()`（task-176，**新增 spec 定义**）：错误码**快照** —— `0` = 无错；
 * `bit0` = 位错误（bit error）、`bit1` = 格式错误（form error）、`bit2` = ACK 错误
 * （acknowledgement error）、`bit3` = 总线关闭（bus-off）。位定义是**语言层稳定语义**，
 * 不暴露芯片寄存器位。宿主档由 FakeCan 注入（`zl_fake_can_set_error_bits` /
 * `zl_fake_can_inject_busoff`），与 `Can.error` 事件共用**同一份快照**（事件触发时
 * `last_error()` 读到同一份）。**真机档**：C 端没有芯片 CAN 驱动 ⇒ cgen 在 `Can` 声明处
 * 声明级 `E8002` 点名（未做 ✗；**真板未验证 ✗**）。 */
u32 zl_can_last_error(int h);
/* FakeCan 的错误码注入（**仅宿主假模型**，`bind bus = FakeCan()` 之后可用）：
 *  · `zl_fake_can_set_error_bits(h, bits)`：把快照**替换**为 `bits & 0xF`（0 = 清错）；
 *  · `zl_fake_can_inject_busoff(h)`：快照置 `bit3`（0x8，其余位清零）。 */
void zl_fake_can_set_error_bits(int h, u32 bits);
void zl_fake_can_inject_busoff(int h);
u32 zl_can_rx_id(int h);
u8 zl_can_rx_dlc(int h);
u8 zl_can_rx_flags(int h);
/* 假 CAN 总线（宿主档、bind 用）。脚本是**扁平帧编码**：
 * 每帧 = `id_b3 id_b2 id_b1 id_b0 flags dlc data[dlc]`（flags: bit0=ext, bit1=rtr）。 */
void zl_fake_can(int h, const u8 *script, int n);
void zl_fake_can_feed(int h, const u8 *p, u32 n);
void zl_fake_can_error_after(int h, u32 n);
u32 zl_fake_can_sent(int h);
u32 zl_fake_can_sent_id(int h, u32 i);
u8 zl_fake_can_sent_dlc(int h, u32 i);
u8 zl_fake_can_sent_byte(int h, u32 i, u32 j);
u32 zl_fake_can_bus_errors(int h);

void zl_fake_spi(int h, const u8 *miso, int n);
void zl_fake_spi_feed(int h, const u8 *p, u32 n);
u32 zl_fake_spi_transactions(int h);
u32 zl_fake_spi_mosi_bytes(int h);
u32 zl_fake_spi_miso_bytes(int h);
u32 zl_fake_spi_short(int h);

/* ── 调试打印（R13；spec/stdlib.md §2.5 与 `Dbg` 一节） ──
 *
 * 生成代码不解析任何格式串：每个实参的类型与宽度在**编译期**定死，cgen 为每个实参
 * 发一个调用（`Stmt::Dbg`），最后 `zl_dbg_end` 把整行刷给**显式绑定**的那个串口。
 *
 * 三条硬约束（都由运行时保证，可执行断言见 `crates/zl/tests/dbg_print.rs`）：
 *  ① 行结束符是 `\r\n`；
 *  ② 写路径**有界超时** —— 最多等 `ZL_DBG_TX_TRIES` 轮（每轮问一次 `zl_dbg_sink_ready`），
 *     到点把**整行**丢弃并让 `zl_dbg_dropped()` 计数加一：**没有接收方时绝不阻塞主循环**；
 *  ③ 行缓冲溢出（超过 `ZL_DBG_LINE_MAX`）同样按「整行丢弃 + 计数」处理 —— **不静默截断**。
 *
 * release 档（`zl build --release`）里这些函数**一个都不会被调用**：降级阶段把
 * `dbg.*` 整段剔除（生成的 C 里搜不到 `zl_dbg_`）。
 */
#define ZL_DBG_LINE_MAX 96u
#define ZL_DBG_TX_TRIES 256u

void zl_dbg_str(int h, const char *s);
/// **逐字节**输出（长度由生成代码给出）：字符串字面量走这条，标签里的 `\0` 不截断。
void zl_dbg_bytes(int h, const u8 *p, u32 n);
void zl_dbg_u64(int h, u64 v);
void zl_dbg_i64(int h, i64 v);
void zl_dbg_bool(int h, int v);
/// 定宽十六进制（`digits` = 十六进制位数：u8→2 … u64→16；带 `0x` 前缀）。
void zl_dbg_hex(int h, u64 v, int digits);
/// 刷出当前行（补 `\r\n`）。**有界超时**：丢整行 + 计数，不阻塞。
void zl_dbg_end(int h);
/// 被丢弃的输出行数（没有任何接收方 / 行缓冲溢出）。
u32 zl_dbg_dropped(int h);

/* 调试打印的两个**档位原语**（每档一份实现；`zl_rt_dbg.h` 的写路径只认这两个）：
 *  - `zl_dbg_sink_ready`：现在能不能把整行交出去（真机档 = 串口 TXE 就绪；
 *    宿主档 = 该句柄没有被测试钩子置成"没有接收方"）；
 *  - `zl_dbg_sink_write`：真交出去（真机档 = `zl_uart_write`；宿主档 = 计数 + 原样写到 stdout，
 *    便于测试**逐字节**对账）。 */
bool zl_dbg_sink_ready(int h);
void zl_dbg_sink_write(int h, const u8 *p, u32 n);

/* 宿主档专用（真机档不定义、也不该被调用）：把某个句柄的发送路径置成"没有接收方"，
 * 用来验证「写路径按超时返回 + 丢弃计数递增 + 程序继续」。真机上对应"串口驱动没装"。 */
void zl_dbg_set_stalled(int h, bool stalled);

/* 事件到达周期（宿主档）：每 250ms 到达一行 */
#define ZL_RX_PERIOD_MS 250u
#define ZL_RX_CAP 8

/* ── 节拍钩子与事件（宿主档按时间产生事件；真机档由硬件中断产生） ── */
void zl_rt_register_uart(int h);
void zl_rt_tick(void);
/// 节拍中断里**必须**调用的运行时函数（spec/packages.md §4.3）：推进 `zl_tick_ms`。
///
/// 芯片包的 `zl_chip_tick_init(hz)` 会在自己的 ISR 里调用它 —— 以前运行时没有这个入口，
/// 芯片包接管节拍后只能直接写 `zl_tick_ms++`（绕过运行时），或者什么都不做（固件不会滴答）。
void zl_tick_isr(void);

bool zl_uart_poll_rx_line(int h);
bool zl_uart_poll_rx_full(int h);
bool zl_uart_poll_rx_error(int h);
bool zl_uart_poll_tx_empty(int h);
bool zl_uart_poll_frame(int h);
bool zl_gpio_poll_edge(int h);
/* **`Gpio.Exti(edge = 1|2)` 的宿主边沿极性契约**（task-156）：`edge`：1=仅上升沿、
 * 2=仅下降沿、3=任意变化（与旧 `zl_gpio_poll_edge` 一致）。
 *
 * **宿主是假 GPIO**：没有真实输入引脚 —— "电平"取**最近一次 `zl_gpio_set(h, v)` 的逻辑值**
 * （`bind btn = FakeGpio()` 后测试用 `btn.high()/low()` 注入序列）。每次轮询记录"上一拍电平"，
 * 一条边沿只交付一次。**不是硬件边沿检测**；真机档仍需芯片契约，且当前无极性事实 ⇒ 点名。
 * 旧函数 `zl_gpio_poll_edge(h)` 保持不动（≡ `…_polarity(h, 3)`）⇒ `edge=3`/缺省产物逐字节不变。
 * 真板未验证 ✗。 */
bool zl_gpio_poll_edge_polarity(int h, u8 edge);
bool zl_analog_poll_conversion(int h);

/* ── 中断与临界区 ──
 *
 * 宿主档：ISR 由生成代码登记，中断按脚本注入（真机档由向量表与硬件触发）。
 * `zl_critical_enter/exit` 实现"临界区内中断延迟到退出时执行"的语义。
 */
typedef void (*zl_isr_t)(void);

void zl_rt_register_irq(int idx, zl_isr_t fn);
void zl_irq_raise(int idx);
/// 按**芯片中断号**分发到已登记的 ISR（真机档由向量表/陷阱入口调用；宿主档由注入调用）。
///
/// 声明在头文件里是因为**芯片包也要用它**：非 Arm 的向量表/陷阱入口（CH32V003 的
/// `zl_chip_trap_handler`）拿到中断号之后要回到运行时的这张表。
void zl_irq_dispatch(int idx);
/* 芯片挂钩（spec/packages.md §4.3）：运行时只调用它们，不认识具体定时器。
 * Arm 的默认实现在 zl_rt_bare.c 里；芯片包可 `#define ZL_CHIP_OWNS_*` 接管。 */
void zl_chip_tick_init(uint32_t hz);
uint32_t zl_chip_tick_ms(void);
void zl_chip_irq_enable(void);
void zl_chip_irq_disable(void);
/// 让**某一个外设中断**在中断控制器侧可达（登记 ISR 时由运行时调用）。
///
/// 为什么单独一个挂钩：向量表里有槽位、`zl_rt_register_irq` 也登记了处理函数，
/// 但**中断控制器那一侧没使能**的后果是"中断永远不来"——编译、链接、门禁全绿，
/// 只有上板才看得见。Arm 的默认实现写 `NVIC_ISERn`（PM0214 §4.4.5）；
/// 非 Arm（PFIC / 中断矩阵）没有通用写法，芯片包必须自己实现 —— 缺了就是**链接期**
/// 点名缺符号，不会静默退化成一个什么都不做的空函数。
void zl_chip_irq_route_enable(int idx);
void zl_chip_reset(void);
/// 时钟树初始化（**非 Arm 目标必需**）：板级包声明了 `[clock]` 时，
/// 运行时的 `zl_clock_init()` 会转发到这里 —— 因为运行时只认识 STM32F1 的 RCC，
/// 照搬会把别的芯片的寄存器写坏。芯片包没实现时链接期报缺符号。
void zl_chip_clock_init(void);

void zl_critical_enter(void);
void zl_critical_exit(void);

/* ── 致命错误 ── */
void zl_panic(const char *msg);
#define ZL_ASSERT(cond)                                                        \
  do {                                                                         \
    if (!(cond))                                                               \
      zl_panic("assert 失败: " #cond);                                          \
  } while (0)

/* ── 溢出档辅助（无符号；饱和与检查运算用） ── */
u32 zl_add_sat(u32 a, u32 b, u32 max);
u32 zl_sub_sat(u32 a, u32 b);
u32 zl_mul_sat(u32 a, u32 b, u32 max);
u32 zl_add_chk(u32 a, u32 b, u32 max);
u32 zl_udiv_chk(u32 a, u32 b);
u32 zl_urem_chk(u32 a, u32 b);
u32 zl_sdiv_chk(u32 a, u32 b);
u32 zl_srem_chk(u32 a, u32 b);
u32 zl_sub_chk(u32 a, u32 b);
u32 zl_mul_chk(u32 a, u32 b, u32 max);

/* ── 64 位除法/取余辅助（`u64`/`i64` 的 `/`、`%`）──
 *
 * 为什么必须有这一组、而不是把 64 位操作数塞进上面那四个 32 位辅助：
 * 那等于**把 64 位除法静默截断成 32 位**（以前 cgen 生成的就是
 * `zl_udiv_chk((u32)a, (u32)b)`，`(1<<40)/1000` 算出来是错的、却不报任何错）。
 * 64 位除法**要么算对、要么点名报错**，所以四个宽度各有一个入口。
 *
 * 实现在哪一份文件里取决于档位（**同一份语义、两处实现**）：
 * - 宿主档：`zl_rt_host.c`，直接用宿主 C 的 64 位 `/`、`%`（除零仍 panic）；
 * - 真机档：`zl_rt_softdiv.c`，走运行时可移植的 64 位长除法核心
 *   （`zl_sd_uldivmod`/`zl_sd_ldivmod`）—— 与 32 位那条一样，**目标有没有硬件除法都编它**
 *   （64 位除法在任何 Cortex-M / RV32 裸核上都没有硬件指令，clang 只会发
 *   `__aeabi_uldivmod` / `__udivdi3` 这类库调用）。
 */
u64 zl_udiv64_chk(u64 a, u64 b);
u64 zl_urem64_chk(u64 a, u64 b);
i64 zl_sdiv64_chk(i64 a, i64 b);
i64 zl_srem64_chk(i64 a, i64 b);

/* 64 位长除法的**可移植核心**（真机档的 `zl_rt_softdiv.c` 提供；上面那四个就是它们的
 * 除零包装）。声明在这里是为了让"谁调用谁"只有一个说法：那份文件不许再写第二遍算法。 */
u64 zl_sd_uldivmod(u64 num, u64 den, u64 *rem_out);
i64 zl_sd_ldivmod(i64 num, i64 den, i64 *rem_out);

/* ── 宿主运行控制 ── */
/* 等待硬件就绪的通用超时（约百万次空转）。超时即停机：
 * 真机上"无限等一个永不到来的标志"就是死机，必须显式失败。 */
#define ZL_HW_TIMEOUT 1000000u

/* ── 内建函数的类型化实现（spec/stdlib.json 的 min/max/clamp/abs） ──
 *
 * `ctx` 参数按上下文定型，HIR 把具体类型交给 MIR，MIR 选对应的辅助名
 * （`zl_min_u16`、`zl_clamp_i32` …）。全部 `static inline`：无 libc 依赖，
 * 宿主档与真机档共用同一份语义。
 */
#define ZL_DEF_MINMAX(T, S)                                                                        \
  static inline T zl_min_##S(T a, T b) { return a < b ? a : b; }                                    \
  static inline T zl_max_##S(T a, T b) { return a > b ? a : b; }                                    \
  static inline T zl_clamp_##S(T v, T lo, T hi) {                                                   \
    return v < lo ? lo : (v > hi ? hi : v);                                                         \
  }

ZL_DEF_MINMAX(u8, u8)
ZL_DEF_MINMAX(u16, u16)
ZL_DEF_MINMAX(u32, u32)
ZL_DEF_MINMAX(i8, i8)
ZL_DEF_MINMAX(i16, i16)
ZL_DEF_MINMAX(i32, i32)

static inline u8 zl_abs_u8(u8 x) { return x; }
static inline u16 zl_abs_u16(u16 x) { return x; }
static inline u32 zl_abs_u32(u32 x) { return x; }
/* `abs(iN) -> uN`：取绝对值并转为同宽无符号（spec/stdlib.md §1） */
static inline u8 zl_abs_i8(i8 x) { return (u8)(x < 0 ? -x : x); }
static inline u16 zl_abs_i16(i16 x) { return (u16)(x < 0 ? -x : x); }
static inline u32 zl_abs_i32(i32 x) { return (u32)(x < 0 ? -x : x); }
static inline f32 zl_abs_f32(f32 x) { return x < 0.0f ? -x : x; }

static inline f32 zl_min_f32(f32 a, f32 b) { return a < b ? a : b; }
static inline f32 zl_max_f32(f32 a, f32 b) { return a > b ? a : b; }
static inline f32 zl_clamp_f32(f32 v, f32 lo, f32 hi) {
  return v < lo ? lo : (v > hi ? hi : v);
}

/* ── 真机档：生成代码安装的引脚写钩子（芯片包提供寄存器实现） ── */

/// 引脚描述符：端口编号 + 位号 + 极性（`0xFF` 端口表示该句柄没有物理引脚）。
///
/// `invert != 0` 表示**低电平点亮**（如 Blue Pill 板载 LED 阴极接 PC13）：
/// 写寄存器时按逻辑值取反，因此语言层的 `set(true)` 永远表示"亮"。
typedef struct {
  unsigned char port;
  unsigned char bit;
  unsigned char invert;
} zl_rt_pin;

/// 安装 GPIO 写钩子：真机档由生成代码安装，落到芯片包的寄存器写。
void zl_rt_set_gpio_hook(void (*fn)(int handle, bool value));

/// 安装 GPIO **读**钩子（`zl_gpio_read` 的下层）：真机档由生成代码安装，
/// 落到芯片包的 `zl_gpio_read_pin(port, bit)`（输入数据寄存器）。
void zl_rt_set_gpio_read_hook(bool (*fn)(int handle));

/// 引脚输入配置的上下拉档（cgen 按 `spec/stdlib.json` 的 `pinRoles[].pull` 发这个值）。
///
/// 这三个数值是 Rust 侧 `zl_spec::pull_code()` 的对端，由测试
/// `pull_codes_match_the_runtime_header` 读本文件钉住一致。
#define ZL_PULL_NONE 0u
#define ZL_PULL_UP 1u
#define ZL_PULL_DOWN 2u

/// 把引脚配成**输入**（真机档由生成代码对输入类引脚调用，落到芯片包的寄存器写）。
///
/// 以前启动时只配置输出脚（`zl_gpio_init_pin`），输入脚停在复位态 ——
/// 于是"按键/跳线"类程序读到的电平与接线无关。`pull` 取 `ZL_PULL_*`。
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);

/// 安装 PWM 写钩子：真机档由生成代码安装，落到芯片包的定时器比较寄存器写。
void zl_rt_set_pwm_hook(void (*fn)(int handle, u8 percent));

/* ── PWM 扩展接口（2026-11-03）：输出极性 `invert` ──
 *
 * **老接口原样保留**：`zl_pwm_init_pin(port, bit, hz)` / `zl_pwm_write_pin(port, bit, hz, percent)`
 * （各芯片包 `drivers.h` 里声明）仍是默认路径 —— 语言层不写 `invert` 时生成代码与行为不变
 * （硬件复位默认极性 = 非反相）。同 ADC 的 `_ex` 模式：**只加新函数，不给老函数加参数**，
 * 因为老签名被所有芯片包/cgen/夹具引用，改签名会让默认路径的生成代码/产物变化。
 *
 * 语义（芯片包实现必须满足；做不到的必须 `zl_panic` 点名，**不许静默降级**）：
 *   · `invert == 0` → 与 `zl_pwm_init_pin(port, bit, hz)` **完全相同的配置**，
 *     并把该通道的极性位清成"非反相/高电平有效"（复位默认）；
 *   · `invert != 0` → 在完成老 init 的全部配置（引脚复用/定时器/PSC/ARR/OCxM/CCxE/开跑）后，
 *     把该通道的输出极性位置成"反相/低电平有效"；
 *   · 占空比语义不变：`zl_pwm_write_pin(..., percent)` 的 percent 始终表示**高电平占比**，
 *     反相由硬件极性位完成（不是把 percent 换成 100-percent —— 那在 0%/100% 边界是错的）；
 *   · 芯片硬件没有极性控制 ⇒ `zl_panic` 点名（例如将来接 PWM 但无极性位的芯片包）。
 *
 * **不引入 `.bss` 静态状态**：极性写在硬件寄存器里，后续读写不依赖软件记忆。
 * 只有实现了本函数的芯片包才能被 cgen 用 `Pwm(hz = …, invert = true)` 绑定
 *（判据是芯片包 `chip.toml` 的 `[pwm].invert_driver`；缺键/false ⇒ cgen 发 `E8002`）。 */
void zl_pwm_init_pin_ex(uint8_t port, uint8_t bit, uint32_t hz, uint8_t invert);

/// 安装 ADC 读钩子：真机档由生成代码安装，落到芯片包的规则通道转换。
void zl_rt_set_analog_hook(u16 (*fn)(int handle));

/* ── ADC 扩展接口（2026-11-02）：分辨率可配 + 连续转换 ──
 *
 * **老接口原样保留**：`zl_adc_init_pin(port, bit)` / `zl_adc_read_pin(port, bit)`（各芯片包
 * 的 `drivers.h` 里声明）仍是默认路径 —— 语言层不写 `resolution_bits` / `continuous` 时，
 * 生成代码与行为都不变（硬件满分辨率、单次转换）。要配置时才调用下面这个**新函数**；
 * 为什么不是给老函数加参数：老签名被所有芯片包/cgen/夹具引用，改签名会让默认路径的
 * 生成代码与产物变化，而这里要的是"默认路径逐字节不变、扩展只在真配置时才出现"。
 *
 * 接口是**两个函数**（`init` 配硬件 + `read` 取数），**不存软件状态**：芯片包的 `.bss` 必须为 0
 * （CH32V003 只有 2KB SRAM，`hal_*` 测试把这条钉死了）⇒ 连续模式从硬件寄存器读回（`CR2.CONT` /
 * `CS.START_MANY` / `CTLR2.CONT`），分辨率由调用方每次把 `resolution_bits` 传下来。
 *
 * 语义（芯片包实现必须满足；做不到的必须 `zl_panic` 点名，**不许静默降级**）：
 *   · `zl_adc_init_pin_ex(port, bit, resolution_bits, continuous)`：
 *       - `resolution_bits == 0` → 满分辨率（与老接口同）；`> 硬件位数` → `zl_panic`
 *         （编译期由 cgen 用 `[adc]` 事实先拦住）；
 *       - 硬件有分辨率字段（如 STM32F4 的 `ADC_CR1.RES[25:24]`）⇒ 写字段，硬件直接给 N 位；
 *       - 硬件固定位宽（RP2040/RP2350 12 位、CH32V003 10 位、STM32F103 12 位）⇒ 初始化不需要
 *         N（读的时候由 `read` 右移）；
 *       - `continuous != 0` → 启动连续转换（写 `CONT`/`START_MANY` 并发起第一轮）；
 *         不支持的芯片包（例如 ESP32-C3：数字控制器/DMA 模式未取证）⇒ `zl_panic` 点名；
 *       - `continuous == 0` → 单次转换（与老接口同，并清掉连续位）。
 *   · `zl_adc_read_pin_ex(port, bit, resolution_bits)`：
 *       - 返回**右对齐的 N 位原始码**；固定位宽的芯片右移 `(硬件位数 − N)`（**取高位、不缩放**：
 *         LSB 代表的电压变大，读数仍是未校准原始码）；
 *       - 若该脚处于连续模式 ⇒ 读**最新一次**转换结果（不重新触发）；
 *         否则按单次转换（触发一笔再读），与老接口同一序列；
 *       - `resolution_bits == 0` 或 == 硬件位数 ⇒ 原样返回。
 *
 * 只有实现了这两个函数的芯片包才能被 cgen 用 `Adc(resolution_bits=…, continuous=…)` 绑定；
 * 没实现的芯片包**不定义这些符号**（下一任务 cgen 按 `[adc]` 的 `resolution_driver` /
 * `continuous_driver` 事实判断，缺事实就 `E8002` 点名，不生成调用）。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous);
uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits);

/// 真机档每路串口的行缓冲容量（与宿主档模拟的队列长度一致）。
#define ZL_UART_LINE_MAX 32u

/* ── 串口 **RX 环形缓冲**（逐字节模式；`read()` 用）──
 *
 * 什么时候编：`zl build` 只在**程序真的逐字节读串口**（`Uart.read()`）**且**芯片包声明了
 * `zl_uart_rx_init_pin` 时，才给运行时发 `-DZL_HAS_UART_RX_RING=1`。不用的程序
 * 一个字节静态 RAM 都不多占（CH32V003 只有 2 KB）。
 *
 * 为什么需要它：真机档每个 1 ms 节拍会 `uart_drain()` 把硬件字节搬进 32 B **行缓冲**，
 * `read()` 再去轮询硬件就晚了（字节已被行缓冲吃走）。所以逐字节模式改成：
 * **USART RX 中断 → 环（128 B/句柄）→ `read()` 从环里取**，与 AVR 后端同一个模型。
 *
 * 容量取舍：128 B ≈ 115200 波特率下 11 ms 的流量，与 AVR 后端的 128 B RX 环同一个数；
 * 满时**丢新字节并计数**（`rx_dropped`，饱和到 65535），不静默。
 *
 * **逐字节模式与行模式不混用**：`ZL_HAS_UART_RX_RING` 打开时 `take_line()`/`rx_line`
 * 事件不再从硬件取字节（字节归环）——同一个程序里别既 `read()` 又 `take_line()`。 */
#define ZL_UART_RX_RING_MAX 128u

/// 串口 RX 中断入口（**由芯片包的中断处理里调用**）。
///
/// 目标无关：遍历所有已安装驱动的句柄，用 `rx_byte` 钩子把硬件里已有的字节**抽干**
/// （每次中断最多 64 B，防长帧独占中断），推进各自环里。芯片包只负责
/// "配好 `RBNEIE` + 把 USART 中断登记到这个函数"，不需要知道句柄编号。
void zl_uart_rx_isr(void);

/// 串口驱动钩子：真机档由生成代码安装，落到芯片包的 USART 寄存器；
/// 宿主档不安装（宿主用时间驱动的接收模拟）。
typedef struct {
  /// 取一个收到的字节；无数据返回 -1。
  int (*rx_byte)(int handle);
  /// 发送一个字节（内部等 TXE）。
  void (*tx_byte)(int handle, u8 byte);
  /// 是否可继续发送（TXE）；返回 0 表示暂时写不进去。
  int (*tx_ready)(int handle);
  /// 通信错误位（bit0 校验、bit1 帧、bit2 噪声、bit3 溢出）；-1 表示不支持查询。
  int (*error_bits)(int handle);
  /// 重新设置波特率。
  void (*set_baud)(int handle, u32 baud);
} zl_uart_hooks;

/// 安装某个句柄的串口驱动；`hooks == NULL` 表示卸载。
void zl_rt_set_uart_hooks(int handle, const zl_uart_hooks *hooks);

/// 真机档：按板级包声明的时钟初始化（HSE × PLL → SYSCLK）。
/// 没有板级声明时为空操作（保持复位默认 HSI）。宿主档为空操作。
void zl_clock_init(void);

void zl_rt_init(void);
void zl_rt_finish(void);

#endif /* ZL_RT_H */
