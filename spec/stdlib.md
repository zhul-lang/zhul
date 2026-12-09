# zhul标准库与外设 API

> zhul（Zhul）产品 · 规范（规范性文本） · 版本 0.3 · 2026-10-12 · 状态：草案（可评审）
>
> 权威文法：[`grammar.ebnf`](grammar.ebnf) ｜ 类型规则：[`type-system.md`](type-system.md)
> ｜ 外设语义：[`../docs/05-外设与协议.md`](../docs/05-外设与协议.md) ｜ 诊断码：[`diagnostics.json`](diagnostics.json)

本文件是**内建函数与外设 API 的唯一权威**。方法集合是**闭集**：新增必须提升语言版本。
签名中出现 `inout` 的参数表示调用方需显式写出（`f(inout buf)`）。

---

## 1. 内建函数

| 名称 | 签名 | 语义 | 可用上下文 |
| --- | --- | --- | --- |
| `assert` | `assert expr` | 条件为假 → trap 并记录故障码；`--no-assert` 可整体关闭 | 任意 |
| `panic` | `panic "msg"` | 立即 trap；按 manifest 的 `panic` 策略记录后复位或停机 | 任意 |
| `barrier` | `barrier()` | 编译器屏障：禁止跨此点重排与消除 | 任意 |
| `now` | `now() -> u32` | 系统 tick 计数（调度时基），单调、可回绕 | main |
| `us_now` | `us_now() -> u32` | 单调微秒计数（自由运行定时器）。**已实现**（见 §1.3）：宿主档读**假微秒时钟**（与 `busy_wait_us` 同一个，`fake_clock_us()` 是它的直读、`fake_clock_advance_us(n)` 能推进）⇒ 测试可确定性驱动；真机档转调芯片包的 `zl_chip_us_now()`（STM32F1 = DWT 的 `CYCCNT` 换算成 µs，与 `zl_delay_us` 同一个计数器），芯片包没实现 ⇒ **C 编译期 `#error` 点名**。32 位**无符号回绕**（72MHz 下 ≈71.6 分钟一次）。**资源检查（`E9209`）尚未接入**——与 `now` / `busy_wait_us` 同一条现状 | 任意 |
| `us_since` | `us_since(t0: u32) -> u32` | **回绕安全**的微秒差 = `us_now() - t0`（按 32 位无符号回绕）。**已实现**：`zl_rt.h` 的 `static inline`（两档同一份实现）—— 必须走运行时辅助、**不能**降成语言层的 `-`（debug 档的 `u32` 减法有下溢检查 `zl_sub_chk`，而"跨过 2^32"正是它的正常输入，见 §1.3 的反证） | 任意 |
| `busy_wait_us` | `busy_wait_us(n: u32)` | 忙等 `n` 微秒（阻塞式）。**已实现**：宿主档写进**假微秒时钟**（不真的 sleep，见 §1.2）；真机档转调芯片包的 `zl_delay_us`（STM32F1 = DWT 周期计数器），芯片包没实现 ⇒ **C 编译期 `#error` 点名**。`n = 0` 立即返回；大于芯片分块上界由芯片实现分块（每块 ≤1ms，`us × 周期/微秒` 不溢出） | 任意 |
| `min` / `max` | `min(a: T, b: T) -> T` | 同类型比较（`T` 为整数类型）；各实参必须同型（否则 `E3001`） | 任意 |
| `clamp` | `clamp(v: T, lo: T, hi: T) -> T` | 夹取到 `[lo, hi]`；两侧都是字面量且 `lo > hi` → `E3004` | 任意 |
| `abs` | `abs(v: iN) -> uN` | 取绝对值并转为同宽无符号 | 任意 |
| `step` | `step(dt: Duration)` | **仅 `test`**：推进虚拟时间并触发到期任务（毫秒粒度，`step(10ms)` = 走 10 次节拍）；**已实现**（宿主档），参数必须是时长字面量 | test |
| `fake_clock_us` | `fake_clock_us() -> u32` | **仅 `test`**（宿主档）：假微秒时钟的**当前值**（等待之和 + 推进量） | test |
| `fake_waited_us` | `fake_waited_us() -> u32` | **仅 `test`**（宿主档）：`busy_wait_us` 的**累计**微秒数 | test |
| `fake_wait_us` | `fake_wait_us(i: u32) -> u32` | **仅 `test`**（宿主档）：第 `i` 次 `busy_wait_us` 的值（0 起）；越界 **点名停机**（不返回 0） | test |
| `fake_clock_advance_us` | `fake_clock_advance_us(n: u32)` | **仅 `test`**（宿主档）：把假时钟往前推 `n` 微秒（不发生等待） | test |
| `fake_clock_reset` | `fake_clock_reset()` | **仅 `test`**（宿主档）：清零假时钟（值 + 序列） | test |
| `bind` | `bind name = expr` | **仅 `test`**：把外设绑定替换为替身或模型 | test |

### 1.1 测试替身（`bind` 用）

| 替身 | 说明 | 状态 |
| --- | --- | --- |
| `FakeGpio` | 记录写入与切换次数的 GPIO：`writes() -> u32` / `transitions() -> u32` / `last() -> bool`；同时**拥有被替换能力的方法**（`set` / `high` / `low` / `toggle` / `is_high` / `is_low`）。**假 1-Wire 从机模型**：`onewire([0u8, 1u8, …])` 让这条线在**读时隙**里按脚本回放下一位（0 = 从机拉低、1 = 放开），`onewire_presence(high_us, low_us)` 设定**存在脉冲**（复位低电平 ≥480µs 后，从机在 `high_us` 之后拉低并持续 `low_us`；不设 = 总线上没器件）。`onewire_wave(durs_us)` 回放一条**完整电平波形**：电平从**高**开始逐段交替，第 i 段持续 `durs_us[i]` 微秒（≤160 段、每段 >0µs）；主机拉低 ≥1000µs 后释放 = 脚本从头开始（DHT11/22 的整帧、HC-SR04 的回波都能这样给）。时间基是**假微秒时钟** ⇒ 存在脉冲宽度、写 0/写 1 时隙、读时隙采样点、**任意脉宽**全部可逐微秒断言（DS18B20 的位时序与 DHT 的脉宽解码就是这么测的）。它也**同时替换 `Timer` 族**（`also` 链：捕获脚就是一根输入脚，**仅为测试替身**）⇒ `bind cap = FakeGpio()` 之后 `cap.capture_edge(...)` 有确定语义，`onewire_presence` 就成了"时间驱动的假从机"（§1.3 的捕获测试正是这么写的）| **已实现** |
| `FakeAnalog` | 按序列给出模拟读数的 ADC（`FakeAnalog(series = [120, 25, 5])`）：`reads() -> u32`；序列走完**停在最后一个值**（确定、可预期）| **已实现** |
| `FakeUart` | 串口：可装一条**脚本化接收流**（`FakeUart(rx = [79, 75, 13, 10])` 或 `rx = <字符串字面量 / str 常量>`，宿主档的 `read` / `take_line` / `take_frame` / `rx_len` 都从这个脚本按字节交付）；`feed([...])` 之后再追加（模拟分片/晚到的字节）；查询 `served() -> u32`（**已交付给程序的接收字节数**）/ `bytes() -> u32`（发送字节）/ `frames() -> u32`（发送写入次数）/ `lines() -> u32`（取行次数）/ `flushes() -> u32`；同时拥有 `write` / `write_line` / `flush` 等被替换能力的方法。**不写 `rx` 就一个字节都没有**（确定、可预期；不再按时间伪造 `AT+RST` 行）| **已实现** |
| `FakeI2c` | **假 I²C 总线**：`FakeI2c(rx = [0x42, 0x00])` 装一条**脚本化应答流**（读事务按它逐字节交付；取完 → 事务返 `Timeout`，**不静默补 0**）；`nak(addr)` 把某个 7 位地址标成**永不应答**（此后该地址的事务返 `Nack`）；`feed([...])` 追加应答流。查询 `transactions() -> u32`（事务数）/ `bytes() -> u32`（写出去的数据字节）/ `served() -> u32`（交给程序的读字节）；**每个事务逐字节打印**（`zl: i2c[0] txn=1 [S 0x50+W 0x10 0xA5 P] -> Ok`）⇒ 起始 / 地址7位+W / 寄存器 / 数据 / 停止可以逐字节对账。同时拥有 `write` / `write_read` / `read` / `probe` | **已实现** |
| `FakeSpi` | **假 SPI 主机**：`FakeSpi(miso = [0x3C, 0x00])` 装一条**脚本化 MISO 流**（`transfer` 按它逐字节回放，`feed([...])` 追加）；MOSI **逐字节记录并打印**（`zl: spi[1] txn=1 [S mosi 0xA5 0x01 \| miso 0x3C 0x00] -> Ok`）。MISO 脚本不够时剩余字节填 `0x00` 并计入 `short() -> u32`（**可断言、不静默**）；查询 `transactions()` / `mosi_bytes()` / `miso_bytes()`；同时拥有 `transfer` / `write` | **已实现** |
| `FakeCan` | **假 CAN 总线**（task-78，方案 B 标量 API）：`FakeCan(rx = [...])` 装一条**扁平帧编码**的接收脚本（每帧 `id_b3..id_b0 flags dlc data[dlc]`，`rx_script([...])` 追加）；查询 `sent()`（帧数，含失败帧）/ `sent_id(i)` / `sent_dlc(i)` / `sent_byte(i, j)` / `bus_errors()`；注入 `error_after(n)`（第 n 次发送后返 `BusError`）/ `inject_error(bits)`（**错误码快照**替换为 `bits & 0xF`，0 = 清错）/ `inject_busoff()`（快照置 bit3 = bus-off）。**每帧逐字节打印**（`zl: can[0] txn=0 [id=0x123 ext=0 rtr=0 dlc=8 data 11 22 …] -> Ok\|MailboxFull\|BusError`）；帧缓冲 32 帧（写满返 `MailboxFull`，**绕回不覆盖**）；同时拥有 `send` / `recv_ready` / `recv_into` / `rx_id` / `rx_dlc` / `rx_flags` | **已实现（宿主档）**；真机档 `Can` 无芯片驱动 ⇒ 声明级 `E8002` 点名。验收 `crates/zl/tests/fake_can.rs`（真跑 `zl test`） |

替身只在 `test` 块里通过 `bind` 使用（[`12-仿真与测试.md`](../docs/12-仿真与测试.md)）。四条硬规矩：

1. **只在 `test` 块里有效**：`bind` 不出现在生产代码里，生产代码零测试痕迹；
2. **只在宿主档**：真机档出现 `bind` 直接报 `E8002` —— 真机上没有「观察外设」这回事；写在 `test` 块**之外**则由 HIR 报 `E2005`（这条以前没人查：`step` 会漏到 C 编译器报「`zl_step_ms` 未声明」，而 `bind` 更糟 —— 它**静默生效**，把生产外设悄悄换成了替身）；
3. **约束由类型系统保证**：`led.writes()` 只有在同一作用域里 `bind led = FakeGpio()` 之后才解析得到
   （替身通过 `also` 链复用被替换能力的方法，见 `zl-spec::also`）。
4. **替身句柄可以传给「它替换的能力族」的形参**：`bind console = FakeUart(rx = […])` 之后
   `f(console)`（形参类型 `Uart`）合法 —— 运行期就是同一个句柄值，替身已在 `also` 链里
   声明"我替换 Uart 族"；传给**别的**族（如 `Gpio.Output`）仍然报 `E3001`。
   这条是"驱动包收句柄 + 宿主档用替身注入回包"能成立的前提（否则协议驱动只能断言"能编译"）。

**注入数据必须是整数字面量**：越界（`rx = [300]`）或非字面量元素（`rx = [esp.CR]`）
一律**点名报错**（`E8002`），不许静默截断、也不许静默变成空脚本 —— 后者会让测试
"断言在空气上"（注入 0 字节，而 `Timeout` 断言照样过）。

```zl
periph led: Gpio.Output on chip.pc13

fn open_gate() { led.high() }        // 生产代码：不知道替身的存在

test "开门一次就是一次写入" {
  bind led = FakeGpio()
  open_gate()
  assert led.writes() == 1u32
  assert led.last() == true
}
```

**跨包 `bind`（已支持，2026-11-02 task-50）**：除同模块裸名（`bind led = …`）外，也接受**跨包外设路径**
（`bind board.led1 = FakeGpio()`）。验收：`crates/zl/tests/fake_devices.rs` **18 条 e2e** 真跑
（含跨包 `FakeGpio`/`FakeUart`/`FakeAnalog`、错误用法诊断；错误码沿用 `E3001`/`E2001`/`E2005`）。
**跨包外设的生产驱动（已支持，2026-11-02 task-52）**：板级包用 `pub periph` 导出的外设（如 `board.led1`）
可以在**生产代码**里直接驱动（`board.led1.high()`）——MIR 按 HIR 记录的导出属性合成**带引脚的真 periph**
（`active_low` 继承板级包），`crates/zl/tests/cross_periph.rs` **7 条** e2e 覆盖（含真机档固件构建断言）。
`test` 块里对同一个外设 `bind … = Fake…()` **仍然优先**（替身只在测试代码里生效，真机档不编替身）。
可运行示例：`examples/test-double`（`zl test examples/test-double/src/main.zl`，5 个测试）；
**脚本化回包**的实战例子是 `examples/esp8266-at`（ESP8266 AT 驱动：16 个测试逐字节对账，
`FakeUart(rx = [...])` + `feed(...)` + `served()`，不需要模块与 AP）。

### 1.2 微秒等待与假微秒时钟

`busy_wait_us(n)` 是**阻塞式**等待：真机档必须真的等够（1-Wire、DHT11/22、HC-SR04、WS2812 的时序全在微秒级）。
两档的实现**接口同名、语义分开**：

| 档位 | 实现 | 结果 |
| --- | --- | --- |
| 宿主档（`zl test` / `zl build` 本机） | `zl_rt_host.c` 的 `zl_busy_wait_us`：**不真的 sleep**，写进一张假时钟表 | 累计值、**逐次序列**、当前值都能查；还能 `fake_clock_advance_us(n)` 推进 |
| 真机档（`--target …`） | cgen 生成 `void zl_busy_wait_us(u32 us) { zl_delay_us(us); }`，实现归**芯片包** | STM32F1 走 **DWT 周期计数器**（`zl_delay_us`，分块 ≤1ms）；芯片包没实现 ⇒ **C 编译期 `#error` 点名** |

为什么宿主档要"假"：一轮 `zl test` 里 1-Wire 的等待会出现几百次（复位 601µs、每字节 8 个时隙 × 60µs…），
真睡就把单元测试变成秒级；而**假的时钟反而更强** —— 它让"等待序列"成为可断言的事实：
驱动的典型错法是"某个时隙宽度写错 1µs"或"顺序反了"，只看总和可能碰巧对（70+60 = 60+70）。

```zl
test "复位：tRSTL 480µs + 存在脉冲 30/120 + 恢复 1µs" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_presence(30u16, 120u16)   // 假 1-Wire 从机：30µs 后拉低、低 120µs
  let p = ds.reset(line)
  assert p.seen == true
  assert p.high_us == 30u16              // 测出来的存在脉冲上升延迟（tPDHIGH 15–60）
  assert p.low_us == 120u16              // 测出来的存在脉冲低电平宽度（tPDLOW 60–240）
  assert fake_wait_us(0u32) == 480u32    // 复位低电平
  assert fake_waited_us() == 631u32      // 480 + 30×1 + 120×1 + 1
}
```

四条边界（都有可执行断言）：

1. **`n = 0` 不等待**：立即返回（但**记录这次调用**，所以"驱动调了 0µs"本身可断言）；
2. **极大值由芯片实现分块**：glue 只转发、**不做算术** ⇒ 生成代码不可能溢出；分块（每块 ≤1ms）在芯片实现里，
   `zl_delay_us(1_000_000)` 在宿主夹具上要凑够 72 000 000 个假周期；
3. **`busy_wait_us` 不推进调度时基**：它是"忙等"，不是"时间流逝"（宿主档为了确定性不推进 `zl_tick_ms`，
   真机上 SysTick 中断照常走）；要推进虚拟时间请用 `step(ms)`；
4. **`fake_*` 只在 `test` 块里**：写在生产代码里由 HIR 报 `E2005`（与 `step` 同一条规矩）。

**实现状态**（`zl-*` 后端）：`min` / `max` / `clamp` / `abs` / `now` 已实现——按实参类型内联到运行时
辅助（`zl_min_u16`、`zl_clamp_i32`、`zl_abs_i16`、`zl_now`），全部 `static inline`，宿主档与真机档同语义；
**`us_now` / `us_since` 已实现**（§1.3：宿主档 = 假微秒时钟、真机档 = 芯片包 `zl_chip_us_now`）、
**`busy_wait_us` 已实现**（宿主档 = 假微秒时钟、真机档 = 芯片包 `zl_delay_us`，见 §1.2）；
`barrier` **仍未实现**（报 `E8002`，不静默出错）；`bind` / `step` 与
`FakeGpio` / `FakeAnalog` / `FakeUart` / `FakeI2c` / `FakeSpi` / `FakeCan` **均已实现**（见 §1.1）；
`FakeGpio`/`FakeAnalog`/`FakeUart`/`FakeI2c`/`FakeSpi` 自 task-45/50，`FakeCan` 自 task-78
（**方案 B 标量 API**：不引入内建 `Frame` 记录；`Can` 族在真机档仍无 C 驱动 ⇒ `E8002` 点名）。

### 1.3 微秒时基与输入捕获（`us_now` / `us_since` / `Timer.Capture`）

`busy_wait_us` 只能"等"，而 DHT11/22、HC-SR04、旋转编码器要的是**测**：位宽（26–28µs vs 70µs）、
ECHO 高电平（58µs/cm）、抖动窗口都得先取到**两个时刻**再相减。所以补两件东西 —— 一个**时基**、一个**捕获**：

| 入口 | 签名 | 语义 |
| --- | --- | --- |
| 内建 `us_now` | `us_now() -> u32` | 单调 µs 计数（自由运行）；**不需要句柄**，任何上下文都能读 |
| 内建 `us_since` | `us_since(t0: u32) -> u32` | `(u32)(us_now() - t0)`，**32 位回绕安全** |
| `Timer` | 无方法 | 自由运行的 µs 时基**句柄**：`periph t: Timer`（**不写 `on`**）。时间读数一律用**内建** `us_now()` —— 句柄上不再重复一份（"同一事实写两处"迟早对不上） |
| `Timer.Capture` | `capture_edge(timeout_us: u32) -> u32` | 等 `on <引脚>` 上的**任意电平变化**，返回它发生的**µs 时刻**（与 `us_now` 同一时基）；`timeout_us` 内没有边沿 ⇒ **点名停机** |

**为什么 `capture_edge` 是"等一个边沿并返回时刻"而不是"读一个计数"**：时刻可以直接进 `us_since`
⇒ 两个边沿（上升/下降）相减就是**脉宽**，而且**回绕安全**（HC-SR04 的 ECHO 高电平段 = 两个捕获相减）。
`capture_edge` 的返回类型是 `u32` 时刻、**没有**能表达超时的值（0 也是合法时刻），所以超时**点名停机**
（`Timer.Capture.capture_edge 超时：N µs 内没有电平变化`），不返回哨兵值糊过去。
`Timer.Capture` 的脚**必须**声明 `Timer.Capture` 能力（STM32F1：PA1 = TIM2_CH2、PA6 = TIM3_CH1），
启动时**按输入脚配置**（`pinRoles[Timer.Capture].input = true`）。

```zl
periph echo: Timer.Capture on chip.pa1

state S = { cm: u32 = 0 }

// HC-SR04 的测距骨架（触发脉冲与 PING 脚略）：ECHO 高电平 58µs/cm
every 100ms {
  let rise = echo.capture_edge(1_000u32)    // 上升沿的**时刻**（等不到 ⇒ 点名停机）
  let fall = echo.capture_edge(30_000u32)   // 下降沿的**时刻**
  state.cm = (fall - rise) / 58u32          // 脉宽 → 距离
}
```

**两个时刻相减的两种写法（都正确，选一种并写进驱动的注释）**：

| 写法 | 适用 | 回绕/检查语义 |
| --- | --- | --- |
| `fall - rise` | 两个时刻都在**手上**、先后确定（捕获返回的正是这种） | 无符号语义下就是模 2^32 的差；debug 档的 `-` 有下溢检查 ⇒ 只有"两次捕获之间**恰好**跨过 2^32"才会**点名停机**（不会给错值），release 档本来就对 |
| `us_since(rise) - us_since(fall)` | 想完全避开下溢检查（两个 `us_since` 都到"现在"，先后关系使差为正） | 两次读 `us_now()` 之间会过去几个指令周期（误差 ≪1µs） |

**两档的实现**（接口同名、语义分开）：

| 档位 | `us_now` 的实现 | 结果 |
| --- | --- | --- |
| 宿主档 | `zl_rt_host.c` 的 `zl_us_now` 直接返回**假微秒时钟** | 与 `busy_wait_us` **同一个时钟**：`fake_clock_us()` 是它的直读、`fake_clock_advance_us(n)` 推进它、`busy_wait_us(n)` 也让它前进 n ⇒ 测试**确定性**、不用真等 |
| 真机档 | cgen 生成 `u32 zl_us_now(void) { return zl_chip_us_now(); }`，实现归**芯片包** | STM32F1 = 读 DWT 的 `CYCCNT` 再换算（`zl_f1_cycles_to_us`，`1µs = SYSCLK/10^6` 个周期，与 `zl_delay_us` **同一个计数器**）；芯片包没实现 ⇒ **C 编译期 `#error` 点名**（与 `busy_wait_us` 缺 `zl_delay_us` 同一条先例） |

**捕获的实现是软件轮询**（`zl_timer_capture_edge`：读引脚 + 读 µs 时基），**不占**定时器的输入捕获通道。
理由：语言层要的是"测脉宽"，而"哪个脚接哪条 TIM 的哪个通道"是芯片事实（引脚复用表）；
轮询只用两件已经有的东西（读 IDR + µs 时基）⇒ 与芯片无关，不必为每颗芯片写一份输入捕获驱动。
代价是**精度 = 轮询周期**（几个 µs 量级；**真机未验证**）。宿主档每次轮询把假时钟推 1µs，所以
"等 120µs 的边沿"在测试里恰好消耗 120µs 虚拟时间、超时也恰好是 `timeout_us`（可断言）。

四条边界（都有可执行断言）：

1. **回绕安全**：`t = 0xFFFF_FFF0`、推进 32 ⇒ `us_since(t) == 32`（32 位无符号，跨过 2^32）；
2. **`us_since` 不能是语言层的 `-`**：debug 档的 `u32` 减法走 `zl_sub_chk`（下溢 trap）——
   反证见 `crates/zl/tests/us_time.rs`（直接写 `us_now() - t` 在回绕处真的 trap）；
3. **超时点名停机**：`capture_edge` 不返回哨兵值（0 是合法时刻）；
4. **`us_now` 与 `busy_wait_us` 是同一个时钟**（宿主档）：等 480µs 之后 `us_now()` 也前进 480。


没有内建数学库（三角函数 / 浮点）—— 需要时由驱动包提供，并显式启用浮点（[OQ-5](../docs/11-风险与待决问题.md#oq5)）。

## 2. 外设 API

**实现状态（真机档）**：`Gpio.*` 与 `Pwm` 已接真实寄存器——GPIO 输出走 `BSRR` 单次置位/清位（含 `active_low` 极性），
**GPIO 输入走输入数据寄存器**（STM32 `IDR`、ESP32-C3 `GPIO_IN`、CH32V003 `INDR`）：`is_high()` / `is_low()`
落到运行时的读钩子（生成代码安装、芯片包提供 `zl_gpio_read_pin`），**启动时按种类把输入脚配成输入/上拉**
（`Gpio.Input` = 浮空输入、`Gpio.InputPullUp` = 上拉输入、`Gpio.InputPullDown` = 下拉输入；
配置来源是 `spec/stdlib.json` 的 `pinRoles`）。
没有读钩子就**运行期点名停机**，绝不退回"上次写入值"（那正是 docs/15 S28 那个真 bug：
真机档 `is_low()` 恒真、输入脚还被配成推挽输出，按键类程序永远认为自己被按着）。
**`Gpio.OpenDrain` 也登记为可读**（`pinRoles[].input = true`）：开漏输出脚要读回 `IDR` ——
1-Wire/单总线就是「写 1 = 释放、读回看从机是否拉低」—— 所以它**要装读钩子**；但启动仍按
**开漏输出**配置（`zl_pin_od[]` → `zl_gpio_init_pin_od`），不会被当成高阻输入脚。以前它记成
`input: false` ⇒ 只用 `Gpio.OpenDrain` 的程序（含 `examples/dht22-read`）在真板上第一次
`is_low()` 就 `zl_panic("gpio 读：没有装引脚下层驱动")`（docs/15 S53）。
**宿主档没有引脚模型**：读输入**点名报错**（只有 `bind` 的 `FakeGpio` 有确定值）；
**下拉输入（2026-10-30 起语言层已支持）**：`Gpio.InputPullDown` 已进 `paths` 与 `pinRoles`（`up`/`down` 只差启动时的上下拉配置，见本文件 §2.1 的输入种类表；旧说法「语言层表达不出下拉」已作废 —— 决定与落地见 `docs/22` T4、芯片包 `caps` 已铺 17 个包），
PWM 走定时器通道（引脚 → 定时器/通道映射在芯片包里：PA1=TIM2_CH2、PA6=TIM3_CH1、PB0=TIM3_CH3、PB1=TIM3_CH4，
计数 1MHz，`ARR = 1MHz/hz − 1`，`CCRx = (ARR+1)×占空比/100`，非零占空比至少给 1 个计数）；
`AnalogIn` 走 ADC1 规则通道（引脚 → 通道：PA0..PA7 = IN0..IN7、PB0/PB1 = IN8/IN9，上电时复位校准 + 校准，转换等 EOC，超时停机）；
`Uart` 走 USART1（引脚配对由芯片包给出：PA9=TX / PA10=RX），波特率来自 `baud` 配置参数（BRR 按 `PCLK/baud` 的 1/16 分数编码，**不能用 64 位除法**——`-nostdlib` 下会拉 `__aeabi_uldivmod`）；
接收在**每拍的主循环**里排空 RXNE 到行缓冲（行结束或行满即交付），发送等 TXE；`take_frame`（Modbus 帧）仍未实现，明确返回 `Empty`。**注意**：上面这段是 **STM32F1** 的现状（`drivers.h` 没有声明 `zl_uart_rx_init_pin`）；支持**串口逐字节接收**的芯片走另一条路，见 §2.3 末尾的「两种接收模式」。

**`I2c.Master` / `Spi.Master`：语言层 + 宿主档 + 第一份真机驱动**（2026-10-18 补的主干，见 docs/17 §7）：
种类、方法集、配置参数、内建联合与假总线（`FakeI2c` / `FakeSpi`）都已就位 —— 器件驱动因此可以**写**出来、
也可以在宿主档**逐字节断言事务**。**真机档已有 `st/stm32f103c8t6` 与 `st/stm32f103cbt6` 两份实现**
（`zl_i2c_*` / `zl_spi_*`，同一份代码）；**其余芯片家族仍没有** ⇒ 绑上去仍是链接期点名缺符号
（不静默、不假装支持）。真机上的时序、上拉、时钟拉伸**仍未验证**（本机没有逻辑分析仪/示波器）。
宿主档的假总线**不会产生 `ArbitrationLost`**（只有一个主机，没有仲裁）—— 该变体是语言层承诺、只有真机驱动才会产生，**未验证**
（见 `crates/zl/tests/periph_bus.rs`）。

**按种类初始化**：每个句柄带种类标志（GPIO 输出 / 模拟输入 / PWM），启动时只初始化**同类**引脚——
否则会出现"ADC 初始化遍历所有引脚 → 对没有 ADC 通道的引脚停机"这类上电即死的问题。

#### `Uart` 的两种接收模式（`read()` 在真机档能不能拿到字节）

`read() -> u8 | Empty` 的语义是"取 **1 个字节**"，但真机档**能不能真的取到**取决于芯片包：

| 模式 | 条件 | `read()` 取哪里的字节 | `take_line()` / `rx_line` |
| --- | --- | --- | --- |
| **轮询 + 行缓冲** | 芯片包 `drivers.h` **没有** `zl_uart_rx_init_pin`（今天的 STM32F1 等） | 直接轮询硬件 `RBNE` —— 但每个 1 ms 节拍的 `uart_drain()` 会先把字节排空进 **32 B 行缓冲**（`ZL_UART_LINE_MAX`），所以 `read()` 常常取不到，`take_line()` 才是主路径 | 正常 |
| **逐字节（RX 中断 + 环）** | 芯片包**声明了** `zl_uart_rx_init_pin`，且程序**真的用** `read()`（`zl build` 据 MIR 判断，加 `-DZL_HAS_UART_RX_RING=1`） | USART RX 中断把字节搬进 **128 B/句柄环**，`read()` 从环里取（环空再回落轮询硬件）；**环满丢新字节并计入 `rx_dropped()`**（饱和） | **不保证**：逐字节模式下字节归环，`take_line()` 拿不到（同一个程序里别混用） |

判据的**唯一来源**是芯片包自己的声明（`drivers.h` 里有 `zl_uart_rx_init_pin` 这个名字），不是
cgen 猜的；不支持的芯片**保持轮询**（行为与以前完全一样，不静默换成另一套）。
首个实现的芯片是 `gigadevice/gd32vf103cbt6`（`USART0` 的 `CTL0.RBNEIE`，GD32VF103 User Manual
Rev1.5 §16.4.4 印刷 p.328；中断号 `ZL_IRQ_USART0 = 56`）。示例：`examples/uart-echo/gd32`。
**未验证 ✗**：真板上的逐字节回显（本机没有第二块 GD32VF103；离线证据见
`crates/zl/tests/gd32_uart_echo.rs` 与 `PROGRESS.md` §26）。



返回值中的 `Empty` / `WouldBlock` / `Nack` / `Timeout` 是内建联合变体（[`type-system.md`](type-system.md)§5）。

### 2.1 数字与模拟

| kind | 方法 | 语义 |
| --- | --- | --- |
| `Gpio.Output` | `set(v: bool)` / `high()` / `low()` / `toggle()` | 单次置位写（BSRR/BRR），**不产生 read-modify-write** |
| `Gpio.Input` / `Gpio.InputPullUp` / `Gpio.InputPullDown` | `is_high() -> bool` / `is_low() -> bool` | 读取即时电平（**输入数据寄存器**）；三种输入差别只在启动时的上下拉配置（`none` / `up` / `down`）|
| 任意 `Gpio.*` | `last_write() -> bool` | **仿真观测**：最近一次写入的值（宿主档与仿真用） |
| `Gpio.Exti` | `edge_count() -> u32` / `reset_count()` | 硬件边沿计数，读取即快照（**未实现**：引脚按输入配，但边沿检测/计数还没有任何芯片包实现，方法在 `pending` 里点名报错）|
| `Gpio.OpenDrain` | `set(v: bool)` / `is_low() -> bool` | 开漏；用于 1-Wire / 位操作 I²C |
| `Adc` | `read() -> u16` / `read_mv() -> u16` | 单次转换。**`read_mv` 已提升为方法（task-144，2026-11-07）**：8051 用内部 **1.19V BGV**（ADC 通道 15）反推 VCC 再换算（±1% 未校准、超出 u16 量程 ⇒ 停机 trap；公式/页号见 `crates/zl-cgen-8051/src/ir.rs` 的 `Stmt::AdcReadMv`）；**C 宿主档按默认 3.3V/12 位假值换算**（`zl_rt.h` 注释写明不是真实 VCC，真板未验证 ✗）；**C 真机档 / AVR / Xtensa 点名未实现**（缺 VCC/BGV 校准事实，不猜；AVR 数据手册 §23 只有 `REFS=AVCC` 参考档、Xtensa 只返回 12 位原始码、C 芯片包只有 `zl_analog_read` 原始码契约） **`Adc(irq = true)` + `read_mv()` 已可用（task-260）**：初始化先做一次**轮询 BGV 校准**（隐藏槽 `__zl_adc_bgv`），`read_mv()` 只用 ISR 存的 raw 换算（`mV = raw×1190/bgv`，不切通道、不打断续转）；**假定 VCC 运行期不变**（校准一次）；`trigger = Pwm` / `continuous = true` 下仍 E8002 ✗ **`continuous = true` + `read_mv()` 也已可用（task-261）**：同一份初始化 BGV 校准（插在续转首次启动之前），`read_mv()` = 一次续转读数 + 同一换算（`mV = raw×1190/bgv`）；`trigger = Pwm` 下仍 E8002 ✗ **`trigger = Pwm` + `read_mv()` 也已可用（task-262）**：校准插在 EPWMT 初始化之前，`read_mv()` = 等一次 TRGO 转换（不写 START）+ 同一换算 |
| `Adc` | `irq_count() -> u32` | **只读中断计数（peek，task-237）**。8051 已实现（需 `Adc(irq = true)`，否则 `E8002`「没有中断就没有计数」）：读 32 位隐藏计数 `__zl_adc_irqs`（**lazy**——用 `irq_count()` 或 `irq_count_reset()` 都会触发维护；不调用 ⇒ ISR 字节逐字节不变）；**读 4 字节不是原子快照**（ISR 可能在字节之间插入 ⇒ 可能读到撕裂值；不会丢计数；要强一致用 `irq_count_reset()`，它关 EA）；只支持 `let` / `state.` 两个根位置；**C / AVR / Xtensa 点名未实现** ✗；真板未验证 ✗ |
| `Adc` | `irq_count_reset() -> u32` | **取走 ADC 完成中断计数（返回并清零，task-235）**。**8051 已实现**（需 `Adc(irq = true)`，否则 `E8002`「没有中断就没有计数」）：ADC ISR（向量 **002BH**、`IE.B5=EADC`；§12.3 印刷 p.372）每次转换完成把 32 位隐藏计数 `__zl_adc_irqs` +1（**lazy 插桩**——只有程序里真的调用本方法才分配/维护该计数，否则 ISR 字节逐字节不变、既有 ADC 中断产物 SHA 不变）；本方法 `CLR EA` → 读 4 字节到目标 → 4 字节清零 → `SETB EA`（读+清不是原子的，关 EA 防 ISR 插入丢计数）；只支持 `let n = adc.irq_count_reset()` / `state.n = adc.irq_count_reset()` 两个根位置；**不建模中断时序/嵌套/排队**（Exec8051 无派发 ⇒ 人工置 PC），真板未验证 ✗。取走与 peek 的分工：peek 快速、可能撕裂；取走精确且清零；**C / AVR / Xtensa 点名未实现** ✗ |
| `Dac` | 待定（P5+） | —— |
| `Watchdog` | `feed()` | 喂狗；启用后编译器检查每个周期任务路径上都有喂狗点 |

### 2.2 定时与 PWM

| kind | 方法 | 语义 |
| --- | --- | --- |
| `Pwm` | `set(percent: u8)` | 0–100 百分比；编译期换算为比较值。**8051 多通道（task-256）**：每个 `Pwm` 句柄占 PWMA 一个通道（按引脚定通道），`set` 只写该通道的 `CCRx` ⇒ 各通道占空比独立、频率由组内共享的 PSCR/ARR 决定 |
| `Pwm` | `set_raw(raw: u16)` | **直接写比较寄存器值**（跳过百分比换算，用于逐周期细粒度调占空/校准）；有效范围 `0..=TOP`（AVR Timer0/2 恒 TOP=0xFF；Timer1 的 TOP 来自声明期 `hz`）。**常量越界 ⇒ `E4001`（note 写清有效范围），运行期越界 ⇒ trap（不夹取/不截断）**。已实现：C 宿主假模型 + AVR 真寄存器；C 真机档 `E8002`（hook 只有 `set(percent)` 入口）；Xtensa 点名未实现 ✗ |
| `Pwm` | `enable()` / `disable()` | `enable` = 恢复输出门控（不改变比较值；从未 `set`/`set_raw` 时比较值 = 复位 0 ⇒ 0% 输出）；`disable` = 输出与引脚断开、引脚回到 **GPIO 输出物理低**（与 `invert` 无关）、比较值保留。已实现：C 宿主假模型 + AVR `COM` 位；C 真机档 `E8002`；Xtensa 点名未实现 ✗ |
| `Pwm` | `hz(f: u32)` | **运行期改频（尽量保持当前占空比）**。**8051 已实现（task-149）**：PWMA 边沿对齐、ARR 固定 99（100 级占空比），按 `f_pwm = SYSclk/((PSCR+1)*(ARR+1))` 重算 PSCR，写 `PSCRH/PSCRL` 影子寄存器（高字节先）+ `EGR.UG` 生效；**要求 `SYSclk/100` 能被 `f` 整除**（常量 ⇒ `E8002`、运行期 ⇒ 停机 trap；不四舍五入假装精确），可达范围约 `[SYSclk/100/65536, SYSclk/100]`；中心对齐/死区/PWMB 未做。**C 后端点名 `E8002`**（无 `zl_pwm_set_hz` 运行时/驱动，不留 undefined symbol）；**AVR/Xtensa 点名未实现** |
| `Pwm` | `irq_count() -> u32` | **PWM 更新中断累计次数**（u32、单调递增；**本方法不清零**，要「返回并清零」用 `irq_count_reset()`）。**8051 已实现（task-219b 收尾）**：`Pwm(irq = true)` 时 ISR（向量 **00D3H**、次序 26，§12.3 印刷 p.373；使能 `PWMA_IER.UIE=B0`，`PWMA_IER=FEC4H`/`PWMA_SR1=FEC5H` 在 XFR 空间 ⇒ `MOVX @DPTR` + `EAXFR=1`，§12.4 印刷 p.375）每次更新事件**写 0 清 `UIF`**（§22.7.9 印刷 p.817；不是写 1 清）后把 32 位计数 +1；**`cc_irq = true` 时读的就是比较中断计数**（同一计数器 `__zl_pwm_irqs`）；只支持 `let n = pwm.irq_count()` / `state.n = pwm.irq_count()` 两个根位置；**不建模中断时序/嵌套/排队**，真板未验证 ✗。**C 后端点名 `E8002`**（C 的 PWM 是轮询/节拍模型，无 `zl_pwm_irq_count`，不留 undefined symbol）；**AVR/Xtensa 点名未实现** |
| `Pwm` | `irq_count_reset() -> u32` | **取走 PWM 更新中断计数（返回并清零，task-235）**。8051 已实现（需 `irq = true`，否则 `E8002`）：在 `irq_count()` 的读路径上加 `CLR EA`（`C2 AF`）→ 读 `__zl_pwm_irqs` 4 字节到目标 → `CLR A` + 4×`MOV direct,A`（`E4` + `F5 lo`，9 B；**8051 没有 AVR 的 `LDI`/`STS`**，计数字在 DATA、**不用 MOVX**）→ `SETB EA`（`D2 AF`）；读+清不是原子的，关 EA 防 ISR 在两者之间插入丢一次计数（`irq = true` 时 ISR 初始化必已 `SETB EA` ⇒ 恢复成 SETB 是对的；Exec8051 无派发 ⇒ **这条竞态测不出来**，不写成已验证）。只支持 `let n = …` / `state.n = …` 两个根位置；**PwmPair 的取走变体未做 ✗**（与 `Pwm` 共用同一个计数，做了一行；方法数会 114 → 115，排队；见 `PROGRESS §173.3`）；**C / AVR / Xtensa 点名未实现** ✗；真板未验证 ✗ |
| `PwmPair` | `irq_count() -> u32` | **PWM（互补对）更新中断累计次数**（u32 单调递增；**本方法不清零**）。8051 的 `PwmPair` 是 **PWMA 通道 1 的 PWM1P/PWM1N 互补输出** ⇒ 其更新中断就是 **PWMA 更新中断**（向量 **00D3H**），与 `Pwm.irq_count()` **共用同一个 32 位计数**；要求 `irq = true`（否则 E8002），同一程序 `Pwm` 与 `PwmPair` 不能都开 `irq`（单实例限制 E8002）。其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| `PwmPair` | `irq_count_reset() -> u32` | **取走计数（返回并清零，task-237）**。8051 已实现：与 `Pwm.irq_count_reset()` **共用同一个 32 位计数 `__zl_pwm_irqs`**（PwmPair 在 8051 就是 PWMA 通道 1 互补对 ⇒ 同一条 00D3H 向量）⇒ 同一程序 `Pwm` 与 `PwmPair` 只能一个开 `irq`（E8002 单实例）；`CLR EA`（`C2 AF`）→ 读 4 字节到目标 → `CLR A`+4×`MOV direct,A`（`E4`+4×`F5`，9 B）→ `SETB EA`（`D2 AF`）；只支持 `let` / `state.` 两个根位置；**C / AVR / Xtensa 点名未实现** ✗；真板未验证 ✗ |

**`Pwm(align = 2/3/4)` 中央对齐（8051，task-162 + task-166）**：`align` 1..4 映射
`PWMA_CR1.CMS[1:0]=00/01/10/11`（`CR1 = CEN | (CMS<<5)` ⇒ 边沿 `0x01`、模式 1/2/3 **`0x21`/`0x41`/`0x61`**；位定义见手册 §22.7.4 印刷 **p.811-812**；§22.3.6 印刷 **p.783** 只描述上/下计数）。
**三种中央对齐模式的差异只在输出比较中断标志 `CCxIF` 的置位方向**：模式 1 只在**向下**计数时置位、模式 2 只在**向上**、模式 3 **上/下均置位**（p.811-812 原文）；计数过程（0→ARR→0）与频率/占空比口径三者完全相同。**手册没有整条中心对齐频率公式** ⇒ 按"一周期 = 上计数（0→ARR）+ 下计数（ARR→0）"推导（**证据等级 B**）：`f = SYSclk/((PSCR+1)×2×(ARR+1))`（每方向 ARR+1 个 CK_CNT；`ARR=99` ⇒ 200 个计数）；**若芯片实际按 `2×ARR` 计，频率偏差 = 1/(ARR+1) ≈ 1%，真板未验证 ✗**。占空比 `CCR/(ARR+1)`（沿用 `set(percent)` 的 100 级语义）。`align=2` 时 `PSCR+1 = SYSclk/(hz×200)` 必须整除（否则 E8002，不四舍五入）；`hz()` 运行期改频同样按中心公式。**C/AVR/Xtensa 未实现 ⇒ 点名**（MIR 为 align=2/3/4 注入带模式号的内部 `center` 初始化语句，其它后端按未知方法 E8002，方法名自带"中心对齐 align=N"文案；C 不生成 undefined symbol）。
**Exec8051 未建模上/下计数方向与 `CCxIF` 时序** ⇒ 只按**寄存器值**断言（`CR1`/`PSCR`/`ARR`，模式间对照），**不验证周期/中断标志时序**；**真板未验证 ✗**。
| `PwmPair` | `set(percent: u8)` | 0–100 百分比 = **PWMxA（主输出）的高电平占比**；互补通道 = 反相减死区（硬件死区插入后两路不再重叠）|
| `PwmPair` | `set_raw(a: u32, b: u32)` | **双通道比较值**：一次写 `GENx_TSTMP_A/B`（TRM p.1374-1375；A=0x0040、B=0x0044 **独立**）——互补对必须同时给两个值（避免单路中间态）；单位 = 增计数 tick，有效 `0 ≤ a < b ≤ PERIOD`；常量越界 ⇒ `E4001`、运行期越界 ⇒ `a2=8`+ILL |
| `PwmPair` | `disable()` | **常规安全关断**（≠ 故障路径）：走 fault handler 软件 one-shot（`GENx_FORCE` 连续强制在互补对下会让 B 反相变高，不安全），A/B 都强制低并锁存；`enable()` 给 `CLR_OST` 上升沿恢复 PWM。与 `trip()/release()` 的区别**只在语义**（trip=故障响应），硬件同为软件 OST（p.1358-1359/p.1382）**8051 已实现（task-258）**：互补对 = PWMA 通道 1 的**两个 ENO 位**（`ENO1P|ENO1N` = B0/B1 ⇒ 0x03，§22.7.2 印刷 p.809；`PWMA_ENO=FEB1H`）——`enable()` 读-改-写置 0x03、`disable()` 读-改-写清 0x03（`A & 0xFC`）并把 **PWM1P/PWM1N 两脚**拉物理低（`CLR bit`，P1.0/P1.1 位地址 90H/91H；与 `invert` 无关、比较值保留、定时器继续跑）。`irq_count()`/`irq_count_reset()` 在 PwmPair 上已可用（与 `Pwm` 共用 `__zl_pwm_irqs` 与 00D3H 向量）。`set_raw`（spec 两个 u32、语义未取证）/`trip`/`release`/`is_tripped`/`cbc_active`/`fault_event` ⇒ E8002 点名；其它后端各自的实现口径见下文；真板未验证 ✗ |
| `PwmPair` | `enable()` | 解除 `disable()` 的 OST 锁存，恢复 `set()`/`set_raw()` 的 PWM **8051 已实现（task-258）**：互补对 = PWMA 通道 1 的**两个 ENO 位**（`ENO1P|ENO1N` = B0/B1 ⇒ 0x03，§22.7.2 印刷 p.809；`PWMA_ENO=FEB1H`）——`enable()` 读-改-写置 0x03、`disable()` 读-改-写清 0x03（`A & 0xFC`）并把 **PWM1P/PWM1N 两脚**拉物理低（`CLR bit`，P1.0/P1.1 位地址 90H/91H；与 `invert` 无关、比较值保留、定时器继续跑）。`irq_count()`/`irq_count_reset()` 在 PwmPair 上已可用（与 `Pwm` 共用 `__zl_pwm_irqs` 与 00D3H 向量）。`set_raw`（spec 两个 u32、语义未取证）/`trip`/`release`/`is_tripped`/`cbc_active`/`fault_event` ⇒ E8002 点名；其它后端各自的实现口径见下文；真板未验证 ✗ |
| `PwmPair` | `cbc_active()` | 查询 CBC（逐周期限流）动作当前是否在进行：读 `MCPWM_FHx_STATUS.CBC_ON`（bit0，p.1382 Register 36.29），返回 `bool` |
| `PwmPair` | `fault_event()` | 查询故障事件状态：读 `MCPWM_FAULT_DETECT.EVENT_F0/F1/F2`（bits 8:6，p.1400 Register 36.58），返回 `u32` 掩码（bit0=F0、bit1=F1、bit2=F2；只读、由硬件置/清） |
| `PwmPair` | `is_tripped()` | 查询 fault handler 是否处于 one-shot（OST）锁存状态：读 `MCPWM_FHx_STATUS.OST_ON`（bit1，p.1382 Register 36.29），返回 `bool`；`release()` 后可再查一次确认为 `false` |
| `PwmPair` | `trip()` | **急停/故障停机**：把 A/B 两路**立即强制为低电平**，进入硬件 **one-shot (OST) 锁存**（TRM §36.3.3.4 p.1358-1359：OST 动作在故障消失后**不会自动清除**）；可重复调用（每次翻转 `FORCE_OST` 触发一次）|
| `PwmCapture` | `timer_phase` | `u32` | 捕获定时器在同步事件上装载的相位值（`CAP_TIMER_PHASE(0x00EC)`，p.1401；**需要同时写 `timer`**，否则没有装载时刻 ⇒ E8002）|
| `PwmCapture` | `invert` | `bool` | 捕获输入反相（`CAPx_IN_INVERT` bit11，p.1402-1403）|
| `PwmCapture` | `sync()` | 软件触发一次**捕获定时器同步**（读改写 `CAP_TIMER_CFG.CAP_SYNC_SW` bit5，WT；TRM p.1401 Register 36.59「When reg_cap_synci_en is 1, write 1 will trigger a capture timer sync, capture timer is loaded with value in phase register」）：定时器按 `CAP_TIMER_PHASE`（`timer_phase`）重载。**前置条件**：写了 `timer`（`CAP_SYNCI_EN=1`），否则 bit5 不生效 ⇒ 后端 E8002 点名；没写 `timer_phase` 时相位寄存器为复位值 0（重载 0） |
| `PwmCapture` | `trigger()` | 软件强制触发一次捕获（读改写 `CAPx_CFG.CAPx_SW` bit12，p.1402-1403）；返回 `()` |
| `PwmCapture` | `read_ticks()` | 读最近一次捕获的 **32 位时间戳**（`MCPWM_CAP_CHx_REG(0x00FC/0x0100/0x0104)`，p.1403 Register 36.64；单位 = 捕获定时器 tick，APB_CLK 计数，p.1360）|
| `PwmCapture` | `status()` | 读 `MCPWM_CAP_STATUS(0x0108)`（p.1404 Register 36.67）：bit0/1/2 = CAP0/1/2 最近一次捕获触发边沿（0 rising、1 falling）|
| `PwmPair` | `release()` | **解除急停**：清 OST 锁存（对 `MCPWM_FHx_CLR_OST` 产生上升沿，p.1382），两路恢复按 `set()` 的正常 PWM |
| | `hz(f: u32)`（`PwmPair`） | **仍保留 pending**：互补对改频还要保住死区 < 周期 ⇒ 改频率请**重新声明** periph（`hz` 是声明期配置）；语言层对 `PwmPair.hz` 报 `E2001` 并附这条原因。**`Pwm.hz` 已提升为方法**（task-149，见 §2.2 方法表） |
| | **`PwmPair` 的 C 宿主档**（task-164） | **宿主档假模型**（`zl_rt_host.c` 的 `zl_pwm_pair_*`）：记录 `last percent`/`raw a,b`/`enabled`/`tripped` 并打印 trace（`zl: pwm_pair[h] set=75%`、`set_raw=…`、`trip=1/0`、`enabled=1/0`）；`cbc_active()`/`fault_event()` 在宿主上**如实返回 false/0**（没有故障源）。**不假装输出波形、互补/死区硬件不存在、`dead_time_ns` 等声明期配置不落**（未做 ✗）；**真机档仍是声明级 `E8002`**（C 侧没有互补通道/硬件死区的驱动接口与芯片事实）。**真板未验证 ✗** |
| `Timer` | ——（无方法） | 自由运行的 µs 时基：`periph t: Timer`（不写 `on`）。读数用**内建** `us_now()` / `us_since()`（§1.3）—— 句柄上不重复一份 |
| `Timer.Capture` | `capture_edge(timeout_us: u32) -> u32` | 等 `on <引脚>` 上的**任意电平变化**并返回它的**µs 时刻**（与 `us_now` 同一时基 ⇒ 两次捕获相减 = 脉宽）；`timeout_us` 内没有边沿 ⇒ **点名停机**。实现是**软件轮询**（不占定时器输入捕获通道），分辨率 = 轮询周期（真机未验证）。`on` 的脚必须声明 `Timer.Capture` 能力 |

**UART2 实例（8051，task-182，doc 面）**：`periph u2: Uart(baud = …) on chip.p1_1`（TxD2=P1.1，
S2_S=0 ⇒ RxD2=P1.0；也支持 P4.7/P4.6，S2_S=1）。8051 后端用 `S2CON(9AH)`/`S2BUF(9BH)`，
波特率由 **Timer2** 重装（`AUXR=8EH` 的 T2R/T2C/T/T2x12、`T2H=0D6H`/`T2L=0D7H`）：
`baud = SYSclk/(4×(65536−reload))`（由手册 §16.8.4 例推得、证据 B；**必须整除**否则 E8002）。
只做 `write`/`read` 子集与单 UART 实例（UART1+UART2 混合 ⇒ E8002）；UART3/4、中断式收发、
多实例混合未做 ✗；真板未验证 ✗。其它后端（C/AVR/Xtensa）对 UART2 引脚组合未实现 ⇒ 点名。

**UART3/4 实例（8051，task-185，doc 面）**：`periph u3: Uart(baud = …) on chip.p0_1`（S3_S=0 ⇒
TxD3=P0.1/RxD3=P0.0；1 ⇒ P5.1/P5.0）；`periph u4: Uart(baud = …) on chip.p0_3`（S4_S=0 ⇒
TxD4=P0.3/RxD4=P0.2；1 ⇒ P5.3/P5.2）。`S3CON=ACH`/`S3BUF=ADH`、`S4CON=84H`/`S4BUF=85H`；
**共享 Timer2** 波特率（与 UART2 同一公式，UART2/3/4 波特率必须一致否则 E8002）。
只做 write/read 子集；**每 UART 实例最多一个、不同实例可共存**。未做 ✗：中断式收发、DMA、
UART3 专用 Timer3 / UART4 专用 Timer4（手册 §16.8.6 p.587-590、§16.8.8 p.595-598 有例，
事实已记录）、9 位模式；真板未验证 ✗。其它后端（C/AVR/Xtensa）未实现 ⇒ 点名。

**UART3/4 专用 Timer3/Timer4 波特率（8051，task-188，doc 面）**：显式 `baud_timer = 3`（仅 UART3）
/ `= 4`（仅 UART4）。`T4T3M=0D1H`（B7 T4R/B6 T4_C/T/B5 T4x12/B4 T4CLKO/B3 T3R/B2 T3_C/T/B1 T3x12/
B0 T3CLKO，复位 0；§14.2 p.453、§14.5.1 p.465）；`T3H/T3L=0D4/0D5H`、`T4H/T4L=0D2/0D3H`；
官方例 `S3CON=50H`+`T3L/T3H`+`T4T3M=0AH`（§16.8.6 p.587-590）、`S4CON=50H`+`T4L/T4H`+
`T4T3M=0A0H`（§16.8.8 p.595-598）。1T 公式 `baud=SYSclk/(4×(65536−reload))`（由例推得、
证据 B；**12T 未做 ✗**）。缺省 2 = 共享 Timer2（task-185 行为逐字节不变）；T3/T4 与 `every`
（Timer0）无冲突。未做 ✗：中断式/DMA/模式 1/12T/时钟输出；真板未验证 ✗。

**PWM 实时触发 ADC（8051，task-191，doc 面）**：`Adc(trigger = Pwm)` ⇒ `ADC_CONTR =
ADC_POWER|ADC_EPWMT|ADC_CHS`（不写 START），PWM 侧 `PWMA_CR2.MMSA[2:0]=010`（**更新事件**
为 TRGO，PWM 周期重复触发；官方例 §22.8.18 印刷 p.877-878）。`ADC_EPWMT` 位定义 §19.1.1
印刷 p.678；`PWMA_CR2=FEC1H` 与 MMSA 表 §22.7.5 印刷 p.812-814；只有 PWMA 的 TRGO 能触发 ADC
（p.814）。只做单 ADC + 单个 PWMA 单通道 Pwm、更新事件触发、`read()` 子集；CEN 触发/比较触发/
read_mv/continuous 组合/中断/DMA 未做 ✗；Exec8051 只模拟一次 TRGO，真板未验证 ✗。

**PWM 触发 ADC 变体（8051，task-194，doc 面）**：`trigger = PwmCen`（MMSA=001，`PWMA_CR2=0x10`，CEN 使能时刻一次；官方例 §22.8.17 p.876-877）、`PwmCompare`（011=0x30，`CC1IF` 在 `CNT==CCR1` 时置位 ⇒ 每周期比较匹配触发；**仅手册位表 §22.7.5 p.813 + §22.7.9 p.817，无官方范例**；需先 `Pwm.set()` 写 CCR1，`CCMR1.OC1PE=1` 预装载 + UG）、`PwmOc1Ref`（100=0x40，OC1REF 为 TRGO；仅位表，无官方例）。`PwmOc2/3/4Ref`（101/110/111）需通道 2/3/4 ⇒ E8002 未做 ✗。缺省 `None`/既有 `Pwm` 产物逐字节不变；真板未验证 ✗。

### 2.3 串口与总线

| kind | 方法 | 语义 |
| --- | --- | --- |
| `Uart` / `Rs485` | `write(in bytes: u8[N] \| str \| u8 \| u16 \| u32)` | 入队，非阻塞；队列满 → `WouldBlock`。**字节视图按原始字节**发送；**标量整数按十进制 ASCII 文本**发送（无前导零，`0` 发 `"0"`；u8 ≤3 位、u16 ≤5 位、u32 ≤10 位）—— 类型集合由 `spec/stdlib.json` 的 `accepts` 声明（HIR 按它校验）|
| | `write_line(in bytes: u8[N] \| str \| u8 \| u16 \| u32)` | 同上，**追加行结束符 `\r\n` 后**入队（整数也是十进制文本 + CRLF）|
| | `rx_len() -> u16` | 已接收字节数（不清空） |
| | `rx_dropped() -> u32` | **接收方向被丢掉的字节数**：行缓冲/环满、行还没被取走又来字节、没有接收方。饱和计数（真机档 65535，AVR 环 255 —— 各自在实现里写清），读它不清零。应用用它判断「有没有静默丢字节」。**8051 两种模式口径不同（task-239）**：轮询 + 行缓冲 ⇒ 报**行缓冲**丢弃（行满 32 先交付再丢字节，饱和）；`rx_interrupt = true` ⇒ 报**接收环覆盖最旧未读字节**的次数（`u16` 不饱和）；**中断模式再叠加 `take_line` 时行满丢弃不进本计数**（仍是环覆盖次数）——如实说明 ✗ |
| | `tx_dropped() -> u32` | **发送方向没交出去的字节数**：没有装驱动、发送队列满。饱和计数、读它不清零。宿主档没有发送队列 ⇒ 恒 0（如实标注） |
| | `read() -> u8 \| Empty` | 取 1 字节 |
| | `take_line(inout buf: u8[N]) -> u16 \| Empty` | 取一整行，返回字节数 |
| | `take_frame(inout buf: u8[N]) -> u16 \| Empty` | 取一帧（配置帧检测时可用） |
| | `flush(timeout: Duration) -> Ok \| Timeout` | 等待发送完成，**必须有界** |
| | `rx_errors() -> {frame, parity, overrun}` | 错误计数快照 |
| | `clear_errors()` | 清除错误标志（ORE 必须清除，否则后续接收失效） |
| | `baud(f: u32)` | 运行期改波特率；误差 > 2% → `E9203` ；**8051（task-259）**：按 `baud_12t` 选公式写 `TH1/TL1`（1T `256−round(SYSclk/(16×f))`、12T `256−round(SYSclk/(192×f))`，§16.3.6 印刷 p.555）；修前 12T 误用 1T 公式（小 12 倍、静默），1T 产物不变；不可达/误差>2% ⇒ `E8002`；中断模式仍 E8002 ✗ |
| `Spi.Master` | `transfer(in data: u8[N], inout buf: u8[N])` | 全双工：MOSI 取 `data`、MISO 写进 `buf`，长度取**两个缓冲里较短的那个**（`buf` 超出部分不动）。原设计写的是 `transfer(...) -> u8[N]`；**`lang.array-return` 自 task-189 起语言层已开放、AVR 后端已实现**（值语义、返回即拷贝、隐藏返回缓冲指针；C/8051/Xtensa 后端点名未实现）⇒ 本驱动仍用 `inout` 表达同一件事，不改语义 |
| | `write(in data: u8[N])` | 只发不收（MOSI 逐字节；MISO 丢弃） |
| `I2c.Master` | `write(addr: u8, in data: u8[N]) -> I2cResult` | `I2cResult = Ok \| Nack \| Timeout \| ArbitrationLost`；事务形状 `S <addr7>+W <data…> P` |
| | `read(addr: u8, inout buf: u8[N]) -> I2cResult` | `S <addr7>+R <data…> P` |
| | `write_read(addr: u8, in reg: u8[N], inout buf: u8[N]) -> I2cResult` | **重复起始**（`Sr`）：`S +W <reg…> Sr +R <buf…> P` —— 器件寄存器读取的主路径（AT24C02 一类 EEPROM、传感器寄存器）|
| | `probe(addr: u8) -> bool` | 地址探测：发一个 `S <addr7>+W P`，有应答为真（**计入事务数**，不计数据字节）|
| `Can` | `send(id: u32, ext: bool, rtr: bool, data: u8[]) -> Ok \| MailboxFull \| BusError` | 经典 CAN 2.0A/B（方案 B：标量 + 数组，不引入 `Frame` 记录） |
| `Can` | `last_error() -> u32` | **错误码快照（新增 spec 定义，task-176）**：`0` = 无错；`bit0` = 位错误（bit error）、`bit1` = 格式错误（form error）、`bit2` = ACK 错误（acknowledgement error）、`bit3` = 总线关闭（bus-off）。位定义是**语言层稳定语义**，不暴露芯片寄存器位。宿主档由 FakeCan 注入（`inject_error(bits)` / `inject_busoff()`），`send()` 遇注入的 `BusError` 时自动记 `bit2`，且与 `on bus.error` 事件**共用同一份快照**（事件触发时读到同一份）。**真机档**无芯片 CAN 驱动 ⇒ `Can` 声明级 `E8002`（未做 ✗；真板未验证 ✗） |
| | `recv() -> CanFrame \| Empty` | 一步取帧：`Ok(CanFrame)` 或 `Empty`（无帧，不阻塞）。`CanFrame` 是**内置记录**（见下），**运行时构造、应用只读**：可字段访问/`match` 解构/`f.data[i]` 下标，**不能用 `CanFrame(…)` 自己构造**（HIR 报 `E8002` 具名点名）。与 `recv_ready/recv_into/rx_*` **共用同一个接收 FIFO**，混用会互相消费（不静默重复交付） |
| | `recv_ready() -> bool` ＋ `recv_into(inout u8[]) -> u8` | 两步取帧（`recv_into` 返回 dlc；0 = 无帧），避免阻塞/半帧 |
| | `rx_id() -> u32` / `rx_dlc() -> u8` / `rx_flags() -> u8` | 最近取出帧的 id/dlc/标志（flags bit0=ext、bit1=rtr） |
| | `set_filter(...)` / `bitrate()` | **pending**：滤波器组要编译期分配、运行期改速率要重算 BTR（属芯片驱动任务） |

**总线（`I2c.Master` / `Spi.Master`）的声明形状**：`on <引脚>` 是**可选**的 —— 一条总线不是单个引脚
（I²C 要 SCL+SDA，SPI 要 SCK/MOSI/MISO/CS），而语言层的 `on` 只能写一个脚，**也没有**「引脚复用」的表达。
今天要么写成 `periph bus: I2c.Master(speed = Standard)`（不绑脚，宿主档与假总线够用），要么绑一个脚只做
**能力校验**（该脚必须真的具备 `I2c.Master` / `Spi.Master` 能力）。引脚复用与配对归芯片包驱动（**未实现**）。

**`Can` 已实现（task-78，方案 B 标量 API）**：为了不先决定语言层的 `Frame` 记录形态，
`send` 用标量 + `u8[]`、`recv` 用 `recv_ready()` + `recv_into(buf)` 两步、id/flags 用读取器 ——
**不引入内建记录**。`Can` 是**总线类**（pins=2，TX/RX）：宿主档按 §2.3 上面那条"总线 `on` 可选"
的规则**不绑脚**也能用（`bind bus = FakeCan()`），真机档才需要绑脚 + 芯片驱动。
**证据边界（不装已有）**：C 端今天**没有任何芯片 CAN 驱动**（`packages/**/drivers.h` 里没有
`zl_can_send/recv_*`，只有个别芯片的寄存器结构体名）⇒ **真机档声明 `Can` 一律 `E8002` 点名**；
宿主档只有 `FakeCan` 是真模型（帧缓冲/脚本回放/错误注入可逐字节断言，**未验证真板 ✗**）。
未来项：`Frame` 内建记录（`id/ext/rtr/len/data[8]`）落地后，`recv() -> Frame | Empty` 可以作为
**新增**方法加回来（不破坏现有标量方法）；滤波器组 `set_filter` 与运行期 `bitrate()` 随驱动任务。

**`Can` 的事件（task-133，C 宿主 + `FakeCan`）**：`on bus.frame { … }` / `on bus.error { … }`
（`spec/stdlib.json` 的 `events`：`zl_can_poll_frame(handle)` / `zl_can_poll_error(handle)`）。
C 后端事件是 **main 上下文轮询**：`zl build --run` 在主循环每 tick 轮询；`zl test` 里用
`step(1ms)`（`zl_step_ms` 逐毫秒执行同一 `zl_tick_body`）驱动——**是真触发路径**。
语义：`frame` 电平（队列有未处理帧；处理器应消费）、`error` 边沿（`BusError` 后一次，读到即清）。
真机档 `Can` 仍是声明级 `E8002`（无芯片 CAN 驱动）⇒ 真机产物不会引用这两个轮询函数；**真板未验证 ✗**。

### 2.3.1 内置记录 `CanFrame`（task-111）

`records` 段（`spec/stdlib.json`）目前只有 `CanFrame`：**运行时构造、应用侧只读**的记录，
由 `Can.recv()` 作为 `Ok` 载荷返回。

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `id` | `u32` | 标识符（11 位标准帧 / 29 位扩展帧，由 `ext` 选） |
| `ext` | `bool` | 扩展帧（29 位） |
| `rtr` | `bool` | 远程帧 |
| `len` | `u8` | 数据长度 0..=8 |
| `data` | `u8[8]` | 载荷（前 `len` 字节有效；其余字节由运行时清 0） |

* **为什么是内建记录而不是库类型**：`recv()` 的返回形状（`CanFrame | Empty`）是语言层语义的一部分，
  放进 `records` 段才能让 HIR/MIR 的类型检查、`match` 解构与 C 结构布局都有唯一来源；
  用户侧看不到"记录在哪声明"，也不需要。
* **只读**：应用不能字面量构造（HIR 具名 `E8002`）；字段访问、`match` 解构、`f.data[i]` 下标都正常。
* **可用作显式类型标注 / 类型别名（task-115，2026-11-07）**：`CanFrame` 是**全局可用的内建记录名**
  （不需要 `import`）——`let f: CanFrame = …`、函数参数/返回类型 `CanFrame`、
  `type Frame = CanFrame` 别名都成立（别名是透明等价，见 `spec/type-system.md`）。
  经别名构造同样被禁止（`Frame(…)` 也是 `E8002` 具名诊断）。
* **实现状态（2026-11-07）**：C 宿主档 + `FakeCan` 真跑（`crates/zl/tests/fake_can.rs`）；
  真机档 `Can` 仍是声明级 `E8002`（无芯片 CAN 驱动）⇒ `recv()` 不产生产物；
  AVR/Xtensa/8051 不涉及（`Can` 声明即 E8002）。**未验证真板 ✗**。
* **产物不变**：只有用到 `recv()` 的程序才登记 `CanFrame` 记录/联合（懒登记）⇒ 不用的程序
  C 产物逐字节不变；记录载荷联合才补 `#include <string.h>`（`memcmp`/`memcpy` 需要）。

### 2.4 尚无规范的 kind

`Dac`、`Usb.Device`、`Rtc`、`Spi.Slave`、`I2c.Slave` 的完整方法集**待定**（P5+）。
在此之前，包不得依赖它们的具体签名。

### 2.5 调试打印

| kind | 方法 | 语义 |
| --- | --- | --- |
| `Dbg` | `println(...)` | **多参数拼接、无格式串**：实参是字符串字面量（原样打印）、`bool`（`true`/`false`）或任意宽度整数（按各自宽度转十进制）；一行以 `\r\n` 结束。实参的类型与宽度**在编译期定死**，运行期不解析任何格式串 ⇒ 无格式串漏洞 |
| | `print_hex(...)` | 十六进制：实参必须**成对**（标签字符串 + 整数值，至少一对），按该整数类型的**宽度**定长输出（`0x` + u8 2 位 / u16 4 位 / u32 8 位 / u64 16 位；带符号量按位模式）|
| | `dropped() -> u32` | **被丢弃的输出计数**：写路径**有界超时**，没有任何接收方时到点丢**整行**并计数，**绝不阻塞主循环** |

`dbg` 必须**显式绑定**一个已声明的 `Uart` 句柄（`periph dbg: Dbg on console`）——
不隐式猜"程序里第一个串口"（多串口程序里会静默写错口）。详见下面 `Dbg` 一节。

### 2.6 WiFi 与网络（`Wifi` / `Net`）

`Wifi` 有两组能力：**STA 的五个方法**（scan/join/ip/rssi/disconnect，ESP32-C3 先实现）
与 **AP 热点 + 一条阻塞式 HTTP 应答**（ap_start/ap_stop/ap_ip/http_serve，ESP32-C6 实现）。
`Net` 的签名**已声明**但目前**一个都没实现**（全部在 `pending` 里，用即点名）。两者
**不绑引脚**，句柄由应用自己声明：

```zl
periph wifi: Wifi        // 不写 `on`（WiFi 不是一根脚）
periph net: Net
```

| kind | 方法 | 语义 |
| --- | --- | --- |
| `Wifi` | `scan(inout out_ssids: u8[N], inout out_rssis: i16[N], inout out_n: u32[1], limit: u32) -> u32` | 阻塞扫描一次。`out_ssids` 每格 **33 字节**（32 字节 SSID + NUL，见芯片包 `drivers.h` 的 `ZL_WIFI_SSID_STRIDE`）⇒ 调用方按 `u8[limit × 33]` 开缓冲；`out_rssis` 每格一个 dBm；`out_n[0]` = 本次写入的 AP 数（≤ `limit`）。返回**具名状态码**（0 = 成功）。**为什么 SSID 还要从串口打一份**：ZL 没有字符串类型（§5 的类型表里只有数值/bool/Duration/ctx），格式化只能在 C 侧做 —— 语言层拿到的是**缓冲里的字节**（示例会在 ZL 里再读一遍 `out_rssis` 证明 out 参数真的填了） |
| | `join(in ssid: u8[N], in pass: u8[N]) -> u32` | 关联一个 AP，并等 DHCP 拿到地址（关联最多 20 s、地址最多 10 s）。凭据**只有两处来源**，按优先级：① **构建期注入**（`zl build` 读环境变量 `ZL_WIFI_SSID` / `ZL_WIFI_PASS`，编成 `-DZL_WIFI_SSID="…"` 传给 C）；② 实参（首字节 0 = 空 = 没有凭据）。**注入存在时实参被忽略** —— 写进源码的凭据不该盖掉环境变量。两处都没有 ⇒ `ZL_WIFI_ERR_NO_CRED(1)` 并在串口点名「未注入凭据」，**绝不内置默认凭据** |
| | `ip() -> u32` | 当前 STA 的 IPv4 地址，**四字节打包**：`a.b.c.d` = `(a<<24)\&#124;(b<<16)\&#124;(c<<8)\&#124;d`；未拿到地址 ⇒ 0（0 不是合法主机地址，所以可以当「没有」） |
| | `rssi() -> i32` | 已连接 AP 的 RSSI（dBm，负值）；未连接 ⇒ 0（**不编一个数**） |
| | `disconnect() -> u32` | 断开当前关联（0 = 已断开）。**没有用 `()`**：错误一律具名、不静默（本就没连着也算 0，没初始化过则 `ZL_WIFI_ERR_NOT_INIT`） |
| | `ap_start(in ssid: u8[N], in pass: u8[N]) -> u32` | **开热点**（`WIFI_MODE_AP`；DHCP 服务器由 esp_netif 的默认 AP 配置提供 ⇒ 热点地址 `192.168.4.1`）。**幂等**（已经在跑 ⇒ 0，不重启射频）。凭据与 `join` 同一优先级：① **构建期注入**（`ZL_WIFI_SSID` / `ZL_WIFI_PASS`，注入优先）；② 实参（首字节 0 = 空）。**密码为空 = 开放热点**（明确选择，不是降级）；1..7 字节密码按 WPA2 下限报 `ZL_WIFI_ERR_ARG`（不截断、不补零）；SSID 两处都没有 ⇒ `ZL_WIFI_ERR_NO_CRED` |
| | `ap_stop() -> u32` | 关掉热点（0 = 已关）；没起来过 ⇒ `ZL_WIFI_ERR_NOT_INIT` |
| | `ap_ip() -> u32` | 热点自己的 IPv4，**四字节打包**（与 `ip()` 同一口径；默认 `192.168.4.1` = `0xC0A80401`）；没起来 ⇒ 0 |
| | `http_serve(in page: u8[N], count: u32) -> u32` | **阻塞**服务一个 HTTP 客户端：`accept` → 读请求行 → 回一页 → 关连接（`listen(1)`、`Connection: close`）。`page` 是完整 HTML 文档的字节（示例用 `const` 的 `str`，`++` 在编译期折成一份 `.rodata`）；页面里**第一个** `%count%`（7 字节）替换成 `count` 的十进制 —— 这是页面里唯一的动态内容（ZL 没有字符串类型，拼 HTML 只能在 C 侧）。路径语义：`GET /` 与 `GET /led` 回页面（`/led` **先切 GPIO4** 再回页面）、`/favicon.ico` 回 204、其它 404、非 GET 405。返回具名状态码（`ZL_WIFI_ERR_HTTP` = socket/bind/listen/accept/recv/send 失败；`ZL_WIFI_ERR_PEER` = 客户端没发请求就断开；`ZL_WIFI_ERR_NOT_INIT` = 热点没起来），**不是** HTTP 状态码 |
| `Net` | `ping(ip: u32, timeout_ms: u32) -> u32` | **未实现**（`pending`）|
| | `tcp_connect(ip: u32, port: u16) -> u32` | **未实现**（`pending`）|
| | `tcp_send(in buf: u8[N]) -> u32` | **未实现**（`pending`）|
| | `tcp_recv(inout out: u8[N]) -> u32` | **未实现**（`pending`）|
| | `tcp_close() -> u32` | **未实现**（`pending`）|
| | `dns_resolve(in host: u8[N], inout out_ip: u32[1]) -> u32` | **未实现**（`pending`）|

**为什么 `Net` 全进 `pending`**：ESP32-C3 的 lwIP 已经在 `vendor/idf/` 里（esp_wifi 就依赖它），
但 **socket / DNS 的接线这一轮没做**。与其编一个"看起来能用"的实现，不如用时报 `E2001` 并
**逐个方法说明缺什么**（`spec/stdlib.json` 的 `pendingNotes`：ICMP raw socket 的许可、
`socket/connect/send/recv/close` 与 netif 的绑定、`netconn_gethostbyname()` 的回调）。
`ip` / `port` / 地址一律用 `ip()` 那种**主机字节序**的 u32（不要在两层各定义一套打包）。

**具名状态码**（0 = 成功；非 0 一律具名，芯片包 `drivers.h` 是唯一来源）：

| 码 | 含义 |
| --- | --- |
| `ZL_WIFI_OK` = 0 | 成功（`scan` 拿到结果 / `join` 关联到并拿到地址 / `disconnect` 已断开）|
| `ZL_WIFI_ERR_NO_CRED` = 1 | 没有凭据：既没注入、实参也是空（首字节 0）|
| `ZL_WIFI_ERR_INIT` = 2 | 初始化序列失败（`nvs_flash_init` / `esp_netif_init` / 事件循环 / `esp_wifi_init` / `esp_wifi_start`）|
| `ZL_WIFI_ERR_ARG` = 3 | 实参不合法（缓冲容量不够 / `limit` = 0 / SSID 或密码超长）—— 拒绝，不静默截断 |
| `ZL_WIFI_ERR_SCAN` = 4 | 扫描失败（`esp_wifi_scan_start` / `get_ap_num` / `get_ap_records` 报错）|
| `ZL_WIFI_ERR_JOIN` = 5 | 关联失败（`set_config` / `connect` 报错，或 20 s 没连上 / 10 s 没拿到 DHCP 地址）|
| `ZL_WIFI_ERR_DISCONNECT` = 6 | 断开失败（`esp_wifi_disconnect` 报错）|
| `ZL_WIFI_ERR_NOT_INIT` = 7 | 还没初始化就调了需要已初始化的入口 |
| `ZL_WIFI_ERR_AP` = 8 | AP 起不来（`set_mode(AP)` / `set_config` / `start` 报错，或 3 s 内没拿到 192.168.4.1）|
| `ZL_WIFI_ERR_HTTP` = 9 | HTTP 服务端失败（socket / bind / listen / accept / recv / send）|
| `ZL_WIFI_ERR_PEER` = 10 | 客户端在发出请求前就断开（如实报，不当成"服务了一次"）|

**实现状态 / 出处**：

| 芯片包 | 实现 | 真板状态 |
| --- | --- | --- |
| `espressif/esp32c3` | `wifi.c`（STA 五个入口；初始化序列每一步与 `esp_wifi.h` 行号写在该文件头部） | **未验证**（真板进不了下载模式那一轮） |
| `espressif/esp32c6` | `wifi.c`（AP 四个 + STA 五个；走 `vendor/idf/` 的 esp-idf v5.1.4 WiFi 栈） | **AP 已在真板起来**：`AP started, IP=192.168.4.1`、阻塞在 accept（见 `examples/wifi-ap-c6/README.md` 的串口原始字节）；**手机连热点看网页由用户验收**；STA 五个入口未单独验证 |

分区表必须带 `nvs`（`nvs_flash_init()` 找的就是 **data/nvs**）—— 见 `spec/packages.md` §4.5.1。
**没有 WiFi 驱动的芯片包**声明 `Wifi` / `Net` 时，cgen 在**编译期 `#error` 点名**
（判据：芯片包 `drivers.h` 有没有 `ZL_WIFI_OK`），不留到链接期。
**ESP32-C6 的构建门禁**：芯片包 `vendor/idf/idf.toml` 里是 `trigger = "wifi"` —— 只有
**声明了 `Wifi` / `Net` 的程序**才走 IDF 那条链（不用 WiFi 的 C6 程序产物逐字节不变）。

### 2.7 蓝牙、IEEE 802.15.4、Zigbee 与 Thread（`Bluetooth` / `Ieee802154` / `Zigbee` / `Thread`）

前两族是 ESP32-C6 的**射频底座**（与 `Wifi` 同一个芯片包：`vendor/idf/` 里同一 commit 的
预编译归档）。**不是协议栈**：GATT 服务/特征值、连接配对、Zigbee/Thread 的网络形成/路由/
安全都不在这一层。后两族**是协议栈**（`Zigbee` = ZBOSS、`Thread` = OpenThread），落在同一份
射频底座之上 —— 两者是两层、四个外设族、四个 cgen 开关（`Zigbee` 与 `Thread` **各一个**：
它们是并列的两条栈，不是彼此的别名）。四族都**不绑引脚**（射频/协议栈不是一根脚）：

```zl
periph bt: Bluetooth
periph radio: Ieee802154
periph zig: Zigbee
periph ot: Thread
```

| kind | 方法 | 语义 |
| --- | --- | --- |
| `Bluetooth` | `ble_advertise(in name: u8[N]) -> u32` | 开一条 **BLE 可连接非定向广播**（`ADV_TYPE_IND`，三个广播信道全开、公共地址），广播数据里带 **Complete Local Name** = 实参字节（名字上限 26 字节）；返回具名状态码（0 = 已开）|
| | `advertising() -> u32` | 广播是否开着：1 = 开，0 = 没开。**这是状态查询，不是发射证据** —— 空口上真在发只有手机/扫描器扫到才算 |
| | `stop() -> u32` | 停广播（0 = 已停或本来就没开；`ZL_BT_ERR_NOT_INIT` = 控制器还没初始化过）|
| `Ieee802154` | `tx_broadcast(in frame: u8[N]) -> u32` | 发一帧 **802.15.4 数据帧**（2006 版、PAN ID 压缩、短地址；目标 = `0xFFFF` 广播，PAN/源短地址 `0x1234`，信道 15）；返回具名状态码（0 = 已交给射频）|
| | `channel() -> u32` | 当前 802.15.4 信道（11..26，默认 15）；射频还没开 ⇒ 0（不编一个数）|
| `Zigbee` | `start_coordinator() -> u32` | **当协调器（ZC）自建网络**：初始化 ZBOSS → 注册端点（Basic + Identify）→ 起栈 → 发 BDB 建网请求。**幂等**、**立刻返回**（协议栈心跳在自己的 FreeRTOS 任务里跑，本调用只等「栈起来了」这个有界标志，3 s）；返回具名状态码（0 = `ZL_ZIGBEE_OK`）。返回 0 只说明**栈起来了**，网形成了没有看下面三个 |
| | `role() -> u32` | 当前角色，**具名码**：`0` = 没起栈、`1` = 协调器、`2` = 路由器、`3` = 终端设备、`4` = 其它/无。**0 不是协调器** —— 免得「没开始」与「已经是协调器」被同一个 0 混起来 |
| | `pan_id() -> u32` | 形成网络后的 **PAN ID**（16 位）；还没形成 ⇒ 0（0 不是合法 PAN ID）。值来自 `ESP_ZB_BDB_SIGNAL_FORMATION` 里对 `esp_zb_get_pan_id()` 的读取 |
| | `channel() -> u32` | 形成网络后的**信道**（11..26）；还没形成 ⇒ 0。建网给的是 11..26 全开的掩码 ⇒ 这个值是 BDB 能量扫描挑的，不是写死的 |
| `Thread` | `start() -> u32` | **起一个 Thread 网络并当 leader**：NVS → eventfd 的 VFS → `esp_openthread_init`（片内 802.15.4、不接主机）→ `esp_openthread_auto_start`（数据集由协议栈自己生成）→ 起任务跑 `esp_openthread_launch_mainloop`。**幂等**、**立刻返回**（只等「栈已起」的有界标志，5 s）；返回具名状态码（0 = `ZL_THREAD_OK`）。返回 0 只说明**栈起来了**，是不是 leader 看 `role()` |
| | `role() -> u32` | 当前角色，**具名码**：`0` = 没起来、`1` = detached、`2` = child、`3` = router、`4` = **leader**。值来自 `otThreadGetDeviceRole()`（在 OpenThread 的 API 锁里读）。**0 不是 leader** |
| | `rloc() -> u32` | 本机的 **RLOC16**（16 位，`otThreadGetRloc16()`）；栈没起 ⇒ 0。**0 也可能是一个合法 RLOC16** ⇒ 判断「入网没有」看 `role()` |
| | `channel() -> u32` | 当前 802.15.4 信道（11..26，`otLinkGetChannel()`）；栈没起 ⇒ 0。值是自建网络实际用的那个，不是写死的常数 |

**实现状态 / 出处**：实现落在芯片包 `espressif/esp32c6` 的 `bt.c` / `ieee802154.c` /
`zigbee.c` / `thread.c`；底座是同一 commit 的 `libbt.a`（Bluedroid）/ `libble_app.a`（BLE
控制器）/ `libbtbb.a`（BT 基带）/ `libieee802154.a`（802.15.4 MAC）/ `libesp_zb_api_zczr.a` +
`libzboss_stack.zczr.a` + `libzboss_port.a`（Zigbee 的 ZBOSS 栈与 ESP 移植层）/
`libopenthread.a`（OpenThread 协议栈 **＋ ESP port 层**）。
**没有对应驱动的芯片包**用到即**编译期 `#error` 点名**（cgen 按 `drivers.h` 有没有
`ZL_BT_OK` / `ZL_IEEE802154_OK` / `ZL_ZIGBEE_OK` / `ZL_THREAD_OK` 判 —— **四个判据各自独立**：
有 802.15.4 射频不等于有协议栈，有 Zigbee 也不等于有 Thread）。
**验证边界**：本机只有一块 C6，BLE 广播的"空口可见"要另一台设备扫；802.15.4 没有接收端、
且同芯片不支持自发自收（收发共用一条射频链）⇒ 只能验到"发送成功"；**Zigbee 的真板验收
已通过**（2026-10-21：`role=coordinator pan=0x10dc channel=25 short=0x0000`，三个值都是
`esp_zb_get_*()` 从协议栈读回来的；擦净 `zb_storage` 后真新建、不擦时沿用同一个 PAN；
路上修掉的四个问题——eventfd fd 0 / 断言钩子 /
链接脚本 KEEP / **分区表缺 `zb_fct`**——与串口原文见 `examples/zigbee-c6/README.md` §4），
**但"第二个节点加入"与 ZCL 业务面没验**（本机只有一块板 ⇒ 验的是协调器自己完成 BDB
network formation 这条规范行为）；**Thread 的真板验收已通过**（2026-10-21：`role=detached` → `role=leader rloc=0x7000
channel=15`，连续 16 行稳定；路上修掉的两个崩溃——VFS 的 `_reent` 形态与 printf 的 `*`
精度——见 `examples/thread-c6/README.md` §4.1/§4.2），**但组网互连没验**（本机只有一块板 ⇒
验的是"单节点自己当选 leader"这条 Thread 规范行为，第二个节点加入/路由转发没有观测）。
这四族的**真板验收状态以 `spec/stdlib.json` 的 `doc` 为准**（本节只描述签名与语义，
不改那里的事实）。

## 3. 通道与缓冲类型

| 类型 | 语义 | 约束 |
| --- | --- | --- |
| `Ring(N)` | 环形接收缓冲：中断写入、任务读取 | 静态分配；容量计入 RAM 预算（`E9120`）；`N` 必须是编译期常量 |
| `Queue(N)` | 后台发送队列（中断/DMA 驱动） | 同上 |
| `Frame(N)` | 帧缓冲（配合空闲线判帧） | 同上 |

溢出策略必须显式声明：`rx_overflow = "drop_oldest" \| "drop_newest" \| "reset"`，缺省 → `E9206`；策略生效时维护丢弃计数。

### 多 ADC 同步（`zl_adc_read_dual`，**C 侧芯片契约，不是语言方法**）

语言层 `Adc`/`AnalogIn` 只有**单通道**方法；「多 ADC 同时采样」目前**没有语言方法**，也不在
本 spec 的方法表里（避免方法数/MIR/HIR 扩散）。已实现 dual regular simultaneous 的芯片包
（STM32G431/G474、STM32H743、STM32F407）在 `drivers.h` 里暴露 **C 侧契约**
`uint32_t zl_adc_read_dual(uint8_t port_a, uint8_t bit_a, uint8_t port_b, uint8_t bit_b,
uint8_t resolution_bits)`：一次读两路，返回 `(slave << 16) | master`（按请求分辨率右移），
只支持 ADC1 master + ADC2 slave、单次、软件触发的 regular simultaneous（逐芯片事实/页号见各
芯片包 `SOURCE` 与 `drivers.h`）。其余多 ADC 语义（triple、injected/alternate/interleaved、
DMA、板级"多个独立 ADC 各自连续采样" 的 `-DZL_ADC_SIMULTANEOUS`）**未做 ✗**，仍 `E8002` 点名。
**真板未验证 ✗**（构建级/契约级证据）。

## 4. 事件名闭集

| kind | 事件 |
| --- | --- |
| `Gpio.Exti` | `edge`（触发极性由声明期 `edge` 配置决定：1 上升 / 2 下降 / 3 任意（缺省）；AVR 后端是 INT0/PD2 真 ISR；**C 后端：宿主档支持 1/2/3**（`zl_gpio_poll_edge_polarity`，假 GPIO 按"上一拍电平"判定，`crates/zl/tests/gpio_edge_polarity.rs` 真跑），**C 真机档仍点名**（芯片契约无极性事实）） |
| `Uart` / `Rs485` | `rx_line`、`rx_full`、`rx_error`、`tx_empty`、`frame` |
| `I2c.*` | `rx`、`nack`、`error`（**未实现**：今天的主机 API 是**阻塞式**的，`spec/stdlib.json` 的 `events` 是空表 —— 写上去就是空头承诺）|
| `Spi.*` | `rx_full`（**未实现**，同上）|
| `Can` | `frame`、`error`（**已实现：C 宿主 + `FakeCan`**，task-133；`frame` = 接收 FIFO 有未处理帧（**电平**：处理器应 `recv()` 消费）、`error` = 发送遇 `BusError` 后触发一次（**边沿**：轮询读到即清）；真机档 `Can` 声明级 `E8002`。测试用 `step(1ms)` 驱动节拍轮询（`zl_step_ms` 逐毫秒跑同一 `zl_tick_body`），`zl build --run` 走主循环；**真板未验证 ✗**）|
| `Wifi` / `Net` | 无（今天的 API 是阻塞式，`spec/stdlib.json` 的 `events` 是空表 —— 写上去就是空头承诺）|
| `Adc` | `conversion` |
| 状态机 | `stall(state.field, 时长)` |

拼错事件名 → 编译错误并列出该 kind 的可用事件。

**跨包事件（task-172）**：导出包用 `pub periph <名>: <族>(…) on <引脚>` 导出句柄后，依赖包可以
`on <别名>.<外设>.<事件> { … }`（例如 `on board.led.edge`）。**事件名仍受上表闭集约束**；
非 `pub` 的外设不导出事件（`E2001` 点名）；C 后端按 main 上下文轮询真跑，宿主档可用
`bind` 替身 + `step(ms)` 真触发。AVR/8051 的事件处理器护栏不变（整类点名），**真板未验证 ✗**。

## 5. 内建类型别名

| 名称 | 定义 | 用途 |
| --- | --- | --- |
| `Duration` | 编译期时间量（`100ms`） | `every` / `after` / 超时 / `stall` / `budget` |
| `Tick` | `u32` | `now()` 的返回值（系统 tick） |
| `Us` | `u32` | `us_now()` / `us_since()` 的返回值 |
| `Percent` | `u8`（0–100） | `Pwm.set` |

**内建联合的匹配写法**：`T | Empty` / `Ok | Timeout` 这类返回类型是内建联合
（`Ok(T)` 与各无载荷变体，声明序即判别值）。成功情形可以用**裸绑定**匹配：

```zl
state.len = match console.take_line(inout state.line) {
  n     => n        // 等价于 Ok(n) => n，n 的类型是 u16（载荷）
  Empty => 0
}
```

裸绑定只在"判别式是内建联合且该名字不是任何变体名"时按 `Ok(载荷)` 解释；
普通联合仍必须写出变体名。


## 6. 字符串 `str` 与固定缓冲 `Buf`

### 6.1 `str`：不可变 UTF-8 字节序列 + 显式长度

| 项 | 规则 |
| --- | --- |
| 表示 | **字节序列 + 长度**（`zl_str { const u8 *p; u32 n; }`）。**没有 NUL 终止符**：`"\0"` 是长度 1 的合法 `str`，不会被 C 字符串语义截断 |
| 编码 | 必须是**合法 UTF-8**。`"琦喻"` 是 6 个字节 `E7 90 A6 E5 96 BB`；`"\xFF"` 报 `E3001`（要发任意字节请用 `u8[N]` 数组字面量）。`dbg.*` 的标签**不校验**（调试打印承诺逐字节） |
| 形态 | **编译期常量**（字面量 / `const` / 它们的 `++`）或**运行期只读视图**（局部变量、形参、`Buf.as_str()` / `Buf.bytes()`） |
| 不可变 | 不能赋值、不能作 `inout` 实参、不能作状态字段（状态是运行期存储，要缓冲请用 `Buf`） |
| 状态字段 | `state { s: str = … }` → `E3001`（`str` 不拥有字节） |

**字面量转义**（`spec/syntax.md` §1.2）：`\"` `\\` `\r` `\n` `\t` `\0` `\xNN` `\u{…}`；UTF-8 原样保留。

### 6.2 `++`：只在编译期拼接

```zl
const HEAD: str = "AT+CWJAP=\""
const SSID: str = "琦喻"
const CMD: str = HEAD ++ SSID ++ "\"\r\n"     // 编译期折成**一个**静态字节数组
```

- 两个操作数都必须是**可编译期求值**的 `str`（字面量 / 常量 / 它们的 `++`）；
- 结果是一个 `.rodata` 静态数组（生成 C：`static const u8 ZL_STR_LIT_0[N]`），**零运行期开销、无 `memcpy`**；
- 只要有一侧是运行期值（局部变量、形参、`Buf.as_str()`）⇒ `E3001`：
  `期望 编译期字符串常量（str），实际 左侧是运行期值` ＋
  `运行时字符串拼接需要固定缓冲：用 Buf（…）`。

### 6.3 零拷贝互转：`str` 可以传给收只读字节的位置

| 目标形参 | `str` 实参 | 说明 |
| --- | --- | --- |
| `str` | ✓ | 视图按值传 |
| `in u8[]`（标准库切片，如 `Uart.write`、`Wifi.join`） | ✓ | C 侧传**指针 + 长度**两个实参，**不复制**。`Uart.write` 另收 u8/u16/u32 标量（十进制 ASCII，见 §2.4） |
| `in u8[N]`（只读定长数组） | ✓（编译期长度已知且 `len <= N`） | C 侧传指针；长度在编译期核对。驱动包的 `in data: Buf`（`type Buf = u8[64]`）就是这样直接收 `str` 的 |
| `inout u8[]` / `inout u8[N]`（可写） | ✗ `E3001` | `str` 是只读视图；要写请用 `Buf` |

方法/自由函数（`spec/stdlib.json` 的 `builtins` + 语言内建方法）：
`len(s)` / `s.len()`（字节数，编译期已知时折成常量）、`bytes(s)` / `s.bytes()`（只读 `u8[]` 视图）、
`eq(a, b)` / `a.eq(b)`、`has_prefix(s, p)` / `s.has_prefix(p)`（按字节）。

### 6.4 `Buf`：固定缓冲、无分配、写入有界

| 项 | 规则 |
| --- | --- |
| 类型 | `Buf`（**容量固定 128 字节**；`Buf(N)` 本版本只接受 N = 128，别的 N 报 `E3001` 并说明） |
| 表示 | `zl_buf { u8 d[128]; u16 n; }` —— 数据区 + 已写入长度；**无堆、无分配** |
| 声明位置 | `state` 字段（`buf: Buf = 0` 零初始化）或局部变量（`let b: Buf = 0`）；**不能作形参**（按值传会复制） |
| 下标 | `b[i]` 读**数据区**，越界边界是**容量**（常量下标编译期报 `E4002`，动态下标运行期检查） |

| 方法 | 签名 | 语义 |
| --- | --- | --- |
| `write_str(s)` | `(str 或 u8[]) -> bool` | 整段追加；装不下返回 `false` 且**一个字节都不写** |
| `write_u8(v)` | `(u8) -> bool` | 十进制 0..255 |
| `write_u32(v)` | `(u32) -> bool` | 十进制（无前导零） |
| `write_i32(v)` | `(i32) -> bool` | 十进制（负数带 `-`） |
| `write_hex(v, digits)` | `(u32, u8) -> bool` | 十六进制（小写 `a`–`f`），`digits` 1..8；非法位数返回 `false` |
| `len()` | `() -> u16` | 已写入字节数 |
| `as_str()` | `() -> str` | 缓冲数据区的**只读视图**（指针 + `len()`），零拷贝 |
| `bytes()` | `() -> u8[]` | 同上，类型是 `u8[]`（给收 `in u8[]` 的位置） |
| `clear()` | `() -> ()` | 长度清零（数据区不擦） |

**有界承诺**：`write_*` 返回 `bool`，`false` = 装不下且**没有任何部分写入**；没有静默截断。
运行期拼 `AT+CIPSEND=<n>` 的标准写法：

```zl
state.buf.clear()
let ok1: bool = state.buf.write_str("AT+CIPSEND=")
let ok2: bool = state.buf.write_u32(173u32)
let ok3: bool = state.buf.write_str("\r\n")
console.write(state.buf.bytes())      // 指针 + 长度，零拷贝
```

**同名 `type Buf` 会遮蔽内建 `Buf`**：`espressif/esp8266ex` 早就发布 `type Buf = u8[64]`，
驱动包一行不改地继续用数组语义；应用里没有同名声明时 `Buf` 才是上面的内建固定缓冲。

### 6.5 可执行断言

- `cargo test -p zl --test str_type`（11 条）：`++` 折叠成一份静态数组、UTF-8 逐字节、
  `Buf` 拼 `AT+CIPSEND=173\r\n`、驱动零改动（`at_send` 收 `str`）、有界写入、
  9 类负例（运行时 `++` / 可变数组 / 非 UTF-8 / 超长 / 状态字段等）；
- `zl test examples/str-demo/src/main.zl`（6 条）＋ 真机档 ELF（`llvm-nm -u` 为空）；
- `python3 tools/check-stdlib-methods.py` 覆盖新增的 `len` / `eq` / `has_prefix` / `bytes`。

## 7. 与设计文档的对应


| 本文件 | 设计文档 |
| --- | --- |
| §1 内建函数 | [04 §4](../docs/04-语义规范.md)（时间）、[12 §4](../docs/12-仿真与设备模型.md)（`bind` / `step`） |
| §2 外设 API | [05 §3](../docs/05-外设与协议.md)（种类与约束）、[05 §6](../docs/05-外设与协议.md)（协议级约束） |
| §3 通道与缓冲 | [05 §4](../docs/05-外设与协议.md) |
| §4 事件 | [05 §4](../docs/05-外设与协议.md) |

## 声明时的配置参数

每个种类族可以声明若干**配置参数**（`spec/stdlib.json` 的 `config`），写在 `periph` 声明的括号里：

| 种类族 | 参数 | 取值 | 含义 |
| --- | --- | --- | --- |
| `Gpio` | `active_low` | `bool`（默认 `false`） | 低电平有效：`set(true)` 写低电平（板载 LED 常见接法） |
| `Gpio` | `open_drain` | `bool` | 开漏输出（外部上拉） |
| `Gpio` | `speed_mhz` | `u32` | 输出速度 |
| `Gpio` | `edge` | `u32`（缺省 `3`） | **只对 `Gpio.Exti` 有意义**：`1` = 上升沿、`2` = 下降沿、`3` = 任意逻辑变化（缺省；旧写法「不写 `edge`」= 3，产物不变）。`0`（低电平触发，电平语义与 `on … .edge` 的「每条边沿一次」不同）与其它值 ⇒ 编译期点名。AVR 落地为 `EICRA.ISC01:0`（1→`11`、2→`10`、3→`01`，数据手册 §12.2.1 p.54 / Table 12-2 p.54）；**C 宿主档已支持 1/2/3**（1/2 用 `zl_gpio_poll_edge_polarity(h, edge)`；缺省/3 仍用旧 `zl_gpio_poll_edge` ⇒ 既有产物逐字节不变；宿主是假 GPIO，注释写清不是硬件边沿检测）；**C 真机档**仍声明级 `E8002`（芯片契约无边沿极性事实）。写在非 `Gpio.Exti` 的 `Gpio.*` 上 ⇒ `E8002` 点名（无意义的配置不静默忽略） |
| `Pwm` | `hz` | `u32` | PWM 频率。**PWMA 是单定时器四通道**（共用 PSCR/ARR/CR1）⇒ 同一程序里的多个 `Pwm` 句柄（各占一个通道）必须**同频同 align**，否则 E8002；8051 已支持 PWMA **通道 1~4 的正输出**（每通道独立占空比，task-256；脚表见 §22.7.1 印刷 p.808：ch1 P1.0/P2.0、ch2 P1.2/P2.2、ch3 P1.4/P2.4、ch4 P1.6/P2.6/P3.4），C/AVR/Xtensa 未实现 ⇒ 点名 |
| `Pwm` | `align` | `u32` | 对齐模式：**1 = 边沿对齐（缺省，产物与旧版逐字节相同）**、**2/3/4 = 中央对齐模式 1/2/3（`CR1.CMS=01/10/11`）**；其它值 E8002。三种中央对齐模式计数过程相同（0→ARR→0），频率按一周期=上+下两段推导（**证据 B**，若硬件按 2×ARR 计则偏差 ≈1%，真板未验证 ✗），差异只在 **CCxIF 置位方向**（模式1 只在向下、模式2 只在向上、模式3 上下均置位，§22.7.4 印刷 p.811-812）；8051 已实现；C/AVR/Xtensa 点名未实现 |
| `Pwm` | `invert` | `bool` | 输出反相 |
| `Pwm` | `complementary` | `bool` | 互补输出 |
| `Pwm` | `dead_time_ns` | `u32` | 死区时间（**只有 `PwmPair` 实现**：`Pwm` 族在 Xtensa/C 后端仍声明级点名，见 docs/14 决策 6）|
| `Pwm` | `irq` | `bool` | **PWM 更新事件中断**：**false = 无中断（缺省，旧产物逐字节不变）**；**true = 真 ISR**（8051：`PWMA_IER.UIE=B0` 置 1 + `EA`，向量 **00D3H**（§12.3 印刷 p.373，次序 26）；ISR 保护 ACC/PSW/DPL/DPH → **写 0 清 `UIF`**（`PWMA_SR1=FEC5H.B0`「由软件清 0」，§22.7.9 印刷 p.817）→ 32 位隐藏计数 +1 → `RETI`；计数由 `irq_count()` 读取）。**只配静态使能、不建模中断时序/嵌套/排队**（Exec8051 无派发）；**与 `cc_irq = true`（比较中断）互斥**（共用向量 00D3H 与同一计数）；**PWMB 中断（00DBH）/`PwmPair(irq)` 未做 ✗（E8002）**；C 后端 E8002；AVR/Xtensa 未实现 ⇒ 点名；真板未验证 ✗ |
| `Pwm` | `cc_irq` | `bool` | **PWMA 比较中断**：**false = 无中断（缺省，旧产物逐字节不变）**；**true = 真 ISR**（8051 已实现，task-257）：按该句柄所在通道（引脚决定的 PWMA 通道 1~4）置 **`PWMA_IER` 的 `CCxIE`（`PWMA_IER=FEC4H` 的 Bx；XFR ⇒ `MOVX` + `EAXFR=1`，§3.1.2 印刷 p.96）**，向量 **00D3H**（与更新中断共用，§12.3 印刷 p.372-373）；ISR 保护 ACC/PSW/DPL/DPH → **清本通道 `CCxIF`**（`PWMA_SR1=FEC5H` 的 Bx，**由软件写 0 清**：读-改-写 `A & ~(1<<channel)`，其余位写 1 不受影响）→ 32 位隐藏计数 `__zl_pwm_irqs` +1（与更新事件同一个计数器，`irq_count()`/`irq_count_reset()` 读它）→ `RETI`。**与 `irq = true` 互斥**（共用向量与计数 ⇒ 同时开 E8002）；**单实例**（同程序只能一个句柄开 `cc_irq`）；只做单路 `Pwm`（`PwmPair`/`PwmCapture` ⇒ E8002）。**只配静态使能、不建模中断时序/嵌套/排队**（Exec8051 无派发）；C/AVR/Xtensa 未实现 ⇒ 点名；真板未验证 ✗ |
| `Pwm` | `irq_priority` | `u32` | **PWM 更新中断的静态优先级** 0..=3（0 最低/3 最高）；**缺省 0 ⇒ 不生成任何位、旧产物逐字节不变**。8051 写 `IP2/IP2H` 的 **PPWMA/PPWMAH（B2）**（`IP2=B5H`/`IP2H=B6H`，§12.4.3 中断优先级寄存器 印刷 **p.386**；4 级编码 `IP2H.B2:IP2.B2`=0..3）；只改 B2，与 UART2 的 PS2/PS2H（B0）、SPI 的 PSPI/PSPIH（B1）、PWMB 的 PPWMB/PPWMBH（B3）**不互踩**；**只在 `irq = true` 时有意义**（否则 E8002）；重复配置 ⇒ E8002；只配静态位、不建模嵌套抢占/排队时序；C/AVR/Xtensa 未实现 ⇒ 点名；真板未验证 ✗ |
| `PwmPair` | `irq` | `bool` | **PWM（互补对）更新事件中断**：false = 无中断（缺省，旧产物不变）；true = 8051 打开 **PWMA 更新中断**（`PWMA_IER(FEC4H).B0=UIE` + EA；向量 **00D3H**、次序 26，§12.3 印刷 p.373；`PWMA_SR1(FEC5H).B0=UIF`「由软件清 0」，§22.7.9 印刷 p.817）——ISR PUSH ACC/PSW/DPL/DPH → 写 0 清 UIF → 32 位计数 +1 → RETI；与 `Pwm(irq = true)` **共用同一条向量/计数器** ⇒ **单实例**（两个都开 ⇒ E8002）；**要求 PWM 实际启动**（`set()`/`enable()`）否则中断天然不发生（如实说明）；不建模中断时序/嵌套；真板 ✗ |
| `PwmPair` | `irq_priority` | `u32` | **PWM（互补对）更新中断的静态优先级** 0..=3（0 最低/3 最高）；缺省 0 不生成位。8051 写 `IP2/IP2H` 的 **PPWMA/PPWMAH（B2）**（`IP2=B5H`/`IP2H=B6H`，§12.4.3 印刷 p.386；**证据 B**：位表排版断行、位号与既有 `PS2=B0` 交叉确认）；只改 B2，与 UART2 PS2(B0)/SPI PSPI(B1)/PWMB PPWMB(B3) 不互踩；只在 `irq = true` 时有意义（否则 E8002）；不建模嵌套抢占；其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| `PwmPair` | `hz` | `u32` | 互补对的 PWM 频率（Hz）|
| `PwmPair` | `dead_time_ns` | `u32` | 死区时间（ns；上升/下降沿同一个值）|
| `PwmPair` | `carrier_hz` | `u32` | **PCM carrier** 载波时钟频率（Hz）：载波时钟 = PWM_clk×(PRESCALE+1)（S3 PWM_clk=160 MHz ⇒ 160 MHz/(n+1)，n=1..=16）；必须能与请求值相差 ≤1%（不可表示 ⇒ 后端 `E8002`，不夹取）。**写了它才启用 carrier**，且 `carrier_duty`/`carrier_first_pulse` 必须同时写 |
| `PwmPair` | `carrier_duty` | `u32` | 载波占空比 = `carrier_duty`/8（TRM `PWM_CARRIERx_DUTY` 三位字段）⇒ 1..=7；0 的硬件行为 TRM 未定义 ⇒ 后端 `E8002` |
| `PwmPair` | `carrier_first_pulse` | `u32` | 载波开启后的第一个脉冲宽度，单位 = 载波周期数（TRM `PWM_CARRIERx_OSHTWTH` 五位字段）⇒ 0..=31 |
| `PwmPair` | `fault_gpio` | `u32` | **真实故障源**：驱动本对 fault 输入的 GPIO 号（S3 有 IO_MUX 的 **0..=21、26..=48**）。写它时 `fault_polarity` 必须同时写；后端把该脚路由到 `pwm{module}_f{operator}_in`（信号 163/164/165、172/173/174，p.489），打开 IO_MUX 数字输入（p.514）与 `MCPWM_FAULT_DETECT.F*_EN`（p.1400）|
| `PwmPair` | `fault_polarity` | `u32` | 故障极性（`F*_POLE`，p.1400）：**0 = 低电平有效（level low）**、**1 = 高电平有效（level high）**；低有效开内部上拉、高有效开内部下拉（p.514 `FUN_WPU/FUN_WPD`）|
| `PwmPair` | `fault_mode` | `u32` | 故障响应模式：**0 = one-shot（OST，锁存；已实现）**、**1 = cycle-by-cycle（CBC，逐周期限流；已实现）**；OST 与 CBC 在**同一个故障事件上互斥**（TRM p.1359「Every fault event can be configured individually to provide CBC action, OST action, or none」）——本族用一个开关二选一；不写默认 0 |
| `PwmCapture` | `edge` | `u32` | 捕获边沿（`CAPx_MODE` bits2:1，p.1402：「bit0 set ⇒ falling、bit1 set ⇒ rising」）⇒ **1 = rising、2 = falling、3 = both** |
| `PwmCapture` | `prescale` | `u32` | 捕获输入预分频 **1..=256**（寄存器字段 = prescale−1，p.1402）|
| `PwmCapture` | `timer` | `u32` | 可选：捕获定时器与 PWM timer 同步相位（0/1/2 ⇒ `CAP_SYNCI_SEL` = timer+1，p.1401）；不写 = 自由运行 |
| `PwmPair` | `sync_group` | `u32` | **timer 同步组**：同一个非 0 值的所有 `PwmPair` 强制共用同一 PWM timer（组内第一对 master，其余 slave 由 master 的 TEZ 同步）；同组 `hz` 必须相同（同一 timer 只有一份 `PERIOD/PRESCALE`，不同 ⇒ E8002）、不能跨 MCPWM 模块（TRM p.1338 §36.3.2.4）|
| `PwmPair` | `phase_ticks` | `u32` | 相位偏移（PT_clk tick，TRM `TIMERx_SYNC.PHASE` bits19:4，p.1366）：只对组内**非 master** 生效，1 tick = (PRESCALE+1)×6.25 ns（p.1364/p.1338），换算 ns = phase_ticks×(PRESCALE+1)×6.25、占周期百分比 = phase_ticks/(PERIOD+1)；必须 < PERIOD（否则 E8002）|
| `PwmPair` | `fault_cbc_pulse` | `u32` | CBC 恢复/刷新点（只在 `fault_mode = 1` 时生效；映射 `MCPWM_FHx_CBCPULSE` bits2:1，p.1382：**0 = TEZ**（周期起点，默认）、**1 = TEP**（周期中点）、**2 = 两者都置**）；TRM p.1359：CBC 动作在 `D/UTEP` 或 `D/UTEZ` 事件被清除、恢复 PWM |
| `AnalogIn` | `resolution_bits` | `u32` | 分辨率 |
| `AnalogIn` | `continuous` | `bool` | 连续采样。**8051 已实现（task-170，软件续转）**：STC8H8K64U 的 `ADC_CONTR`/`ADCCFG` **没有连续/自由运行硬件位**（位表 印刷 p.678-680；`ADC_START` 完成自动清零、`ADC_FLAG` 必须软件清零、写 0 不停转换）⇒ 按手册 ISR 例（印刷 p.690-691）在每次 `read()` 里：等 FLAG → 清 FLAG → 读 `ADC_RES/ADC_RESL` → **重写 `ADC_START` 续转**（一次只有一个转换在飞，无中断/DMA/后台采样；无 `stop()`）；`read_mv()` 在 continuous 下未做 ⇒ E8002；PWM 实时触发 ADC（`ADC_EPWMT`）未做 ✗；真板未验证 ✗。其它后端：C 已有驱动 continuous 语义、AVR/Xtensa 点名。 |
| `Adc` | `trigger` | `None` / `Pwm` / `PwmCen` / `PwmCompare` / `PwmOc1Ref` / `PwmOc2Ref` / `PwmOc3Ref` / `PwmOc4Ref` | ADC 触发源：**`None` = 软件启动（缺省，旧产物逐字节不变）**；**`Pwm` = PWMA 更新事件 TRGO（MMSA=010，每周期触发；官方例 §22.8.18 p.877-878）**；**`PwmCen` = CEN 使能信号 TRGO（MMSA=001，使能时刻一次；官方例 §22.8.17 p.876-877）**；**`PwmCompare` = 比较脉冲（MMSA=011，`CC1IF` 在 `CNT==CCR1` 时置位 ⇒ 每周期比较匹配触发；需先 `Pwm.set()` 写 CCR1；§22.7.9 p.817、§22.7.12 p.819-820）**；**`PwmOc1Ref` = OC1REF 为 TRGO（MMSA=100，仅通道 1）**；`PwmOc2Ref/3/4Ref`（101/110/111）需通道 2/3/4 ⇒ 8051 单通道 PWM1 **未做 ✗（E8002）**。MMSA 表/「只有 PWMA 的 TRGO 能触发 ADC」见 §22.7.5 p.812-814；**比较/OCxREF 触发仅手册位表、无官方范例（证据 B）**。要求单 ADC + 单个 PWMA 单通道 Pwm；`read_mv`/`continuous` 与触发互斥；8051 已实现，C/AVR/Xtensa 未实现 ⇒ 点名；真板 ✗ |
| `Uart` | `baud` | `u32` | 波特率（**模式 1 的可变波特率**；模式 0/2 是固定波特率 ⇒ 不能写 `baud`，MIR `E8002` 点名） |
| `Uart` | `mode` | `u32` | UART 工作模式：**1 = 模式 1（8 位 UART、可变波特率，缺省；旧产物逐字节不变）**；**0 = 模式 0（同步移位寄存器：8 位、低位在先、无起始/停止位；数据从 **RxD** 出入、**TxD** 输出同步移位脉冲；**固定波特率 SYSclk/12**，`UART_M0x6=1` 时 SYSclk/2——本批固定 `UART_M0x6=0`）**；**2 = 模式 2（9 位 UART：11 位帧 = 1 起始 + 8 数据 + 1 可编程位 + 1 停止；**固定波特率 SYSclk/64**，SMOD=1 时 SYSclk/32——本批固定 SMOD=0）**；3（9 位 + 可变波特率）⇒ `E8002` 未做 ✗。模式 0/2 **不占用定时器**（波特率由系统时钟分频直接得到，无需定时器提供）⇒ **不能再写 `baud`**，也不能与 `baud_12t`/`baud_timer` 组合（MIR `E8002` 点名，不静默忽略）；**接收/发送中断可用**（task-255 起放开：ISR 与模式 1 同路径——只读写 `SBUF`、清 `RI`/`TI`，不依赖定时器；模式 0 的 `TI`/`RI` 在「第 8 位结束」置位，§16.3.1 印刷 p.551），`irq_priority` 只在真开了中断时才有意义。本批只做 **8051 UART1**（UART2/3/4 只有模式 0/1，未做 ✗）；其它后端未实现 ⇒ 点名。手册页：模式表 §16.3.1 印刷 p.551、模式 0 §16.3.5 p.552-553（`UART_M0x6`=AUXR.B5 位表 §16.2 p.550）、模式 2 §16.3.7 p.556、SCON 位表 §16.2 p.550（复位 0000,0000 ⇒ 复位即模式 0）、SMOD=PCON.B7 §16.3.3 p.552（复位 0）；**⚠️ §16.8 没有模式 0/2 的官方例程**——16.8.2/16.8.3 标题里的「模式 0/2」指**定时器 1** 的模式，两例 `SCON` 都是 `0x50`（UART 模式 1），别误引；真板未验证 ✗ |
| `Uart` | `data_bits` | `u32` | 数据位 |
| `Uart` | `parity` | `None` / `Even` / `Odd` | 校验位（符号值） |
| `Uart` | `stop` | `One` / `Two` | 停止位（符号值） |
| `Uart` | `flow` | `None` / `RtsCts` | 流控（符号值） |
| `Uart` | `baud_timer` | `u32` | 波特率定时器：**2 = 共享 Timer2（缺省，旧产物逐字节不变）**；**3 = UART3 专用 Timer3**（`S3CON=50H`、`T3H/T3L`、`T4T3M` 的 T3R/T3x12=1T）；**4 = UART4 专用 Timer4**（`S4CON=50H`、`T4H/T4L`、T4T3M 的 T4R/T4x12=1T）。`3` 仅限 UART3 实例、`4` 仅限 UART4（其它 ⇒ E8002）。公式 `baud=SYSclk/(4×(65536−reload))`（由官方例 §16.8.6 p.587-590 / §16.8.8 p.595-598 推得、**证据 B**；12T 未做 ✗；T3CLKO/T4CLKO 保持 0）。`T4T3M=0D1H` 位序 B7 T4R/B6 T4_C/T/B5 T4x12/B4 T4CLKO/B3 T3R/B2 T3_C/T/B1 T3x12/B0 T3CLKO（§14.2 p.453、§14.5.1 p.465）。8051 已实现；C/AVR/Xtensa 未实现 ⇒ 点名 |
| `Uart` | `baud_12t` | `bool` | **波特率定时器速度**：**false = 1T（缺省，旧产物逐字节不变）**；**true = 12T**。8051 支持 **UART1~4**：UART1 走 Timer1 模式 2 的 12T 行（清 `AUXR.T1x12`=B6；`TH1=TL1 = 256 − 2^SMOD×SYSclk/(12×32×波特率)`，SMOD=1；§16.3.6 印刷 p.555 / 22 MB 副本 PDF 页 577；四舍五入、误差 >2% ⇒ E8002，与 1T 同口径）；**UART2/3/4** 走 Timer2/T3/T4 的 12T 行（Timer2 清 `AUXR.T2x12`=B2、专用 T3/T4 清 `T4T3M.T3x12/T4x12`=B1/B5；`65536 − SYSclk/(12×4×波特率)`，**要求整除**；§16.4.3 p.560 / §16.5.3 p.563 / §16.6.3 p.566）；**共享 Timer2 的 UART2/3/4 必须同波特率且同速**；其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| `Uart` | `rx_interrupt` | `bool` | **UART1~4 接收中断（按实例）**：**false = 轮询（缺省，旧产物逐字节不变）**；**true = 真 ISR**（UART1 向量 `0023H`+`IE.ES`；UART2/3/4 向量 `0043H/008BH/0093H`+`IE2` 的 ES2=B0/ES3=B3/ES4=B4；ISR 读 `SxBUF` 进该实例的 32 B XDATA 环形缓冲、`ANL SxCON,#0FEH` 清 SxRI、`RETI`；主循环 `read()` 从环取、非阻塞）。页号：向量表 §12.3 p.372、`IE2`/`IE` 位 §12.4.1 p.377、`SxCON.B0=SxRI` §16.2 p.550/§16.4.1 p.559、官方例 §16.8.3 p.576-577（UART1）/§16.8.4 p.580-583（UART2）/§16.8.5 p.584-586（UART3）/§16.8.7 p.591-595（UART4）。环形缓冲满时**覆盖最旧字节**（次数由 `rx_dropped()` 暴露，`u16` 不饱和）；同一实例重复配置 ⇒ E8002；**中断模式行缓冲（task-239）**：`take_line`/`rx_len` 已打通——行缓冲**从接收环 drain**（ISR 填环、主循环取行），换行/空行/行满/交付口径与轮询模式逐条相同（`take_line` 在两种模式下是同一段状态机，只换第 ① 步的来源）；`flush`/`baud()`/`take_frame` 在中断模式仍 E8002；与 `every` 可共存（各自清标志），优先级/嵌套未做 ✗；其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| `Uart` | `tx_interrupt` | `bool` | UART1~4 **TI 发送完成中断**：**false = 轮询等 TI（缺省，旧产物逐字节不变）**；**true = 真 ISR**（与接收**共用向量** 0023H/0043H/008BH/0093H，请求位 `RI\|\|TI`；先 TI 后 RI：`ANL SxCON,#0FDH` 清 TI → 从 32 B 环形发送队列取下一字节写 `SxBUF`，队列空停发；若 `rx_interrupt` 同开再清 RI 走接收环）。写路径非阻塞入队（字符串/单字节数组字面量/整数十进制；**task-241 起 `u8`/`u16`/`u32` 十进制打印也走入队**，与轮询模式同一算法；`write(65u8)` 与轮询模式同口径 = 十进制 "65"，原始字节用 `write([65u8])`），**队列满丢弃新字节、无丢失计数 ✗**（`tx_dropped()` 被用到时计数）；页号：TI §16.2 p.550/§16.3.1 p.551/§16.4.1 p.559，向量 §12.3 p.372，官方例 §16.8.3 p.576-577/§16.8.4 p.580-583/§16.8.5 p.584-586/§16.8.7 p.591-595。优先级/嵌套、DMA 未做 ✗；真板 ✗ |
| `Uart` | `irq_priority` | `u32` | 中断静态优先级 **0..=3**（0 最低/3 最高，`IPxH:IPx` 2 位编码）；**缺省 0 不注入/不生成代码 ⇒ 旧产物逐字节不变**。映射：UART1→`IP/IPH` 的 **PS/PSH(B4)**、UART2→`IP2/IP2H` 的 **PS2/PS2H(B0)**、UART3→`IP3/IP3H` 的 **PS3/PS3H(B0)**、UART4→`IP3/IP3H` 的 **PS4/PS4H(B1)**（`IP=B8H`/`IPH=B7H`/`IP2=B5H`/`IP2H=B6H`/`IP3=DFH`/`IP3H=EEH`，§12.4 印刷 p.375）。**只写自己那两位（ORL/ANL），不同中断源位不互踩**；**只配置静态位，不建模嵌套抢占/排队时序**（Exec8051 无中断派发）；`every`/Timer0 优先级本批未做 ✗；其它后端 E8002；真板未验证 ✗ |

### `PwmPair`（互补对）的**双引脚**写法

`PwmPair` 是**两根引脚**的种类（`spec/stdlib.json` 的 `kinds[].pins == 2`，docs/14 决策 6 的 B 路线）：
主输出（PWMxA）写在 `on` 后面，互补输出（PWMxB）有两种**等价**写法（产物逐字节相同）：

```zl
// 写法 ①：元组（推荐 —— 两根脚在同一行，一眼看全）
periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio4, chip.gpio5)

// 写法 ②：体内 pin_b（task-56 的既有写法，仍然支持）
periph drv2: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {
  pin_b = chip.gpio5
}

drv.set(50)   // 主输出 50%；互补输出 = 反相 − 死区（两条边各 500 ns）
```

**两种写法只能二选一**：同一 `periph` 里既写元组又写 `pin_b` ⇒ `E2001` 点名（无法判断哪个是互补脚，
不静默取舍）。元组必须**恰好两根**脚（`on (a)` 是语法错误 `E1000`）；单脚种类（`pins == 1`，如 `Pwm`）
写元组 ⇒ `E2001` 点名"该种类只有一根脚"（不静默忽略第二根脚）。
两根脚都要有该种类的引脚能力（S3 芯片包里是 `PwmPair`），且不能与别的绑定重复（`E9011`）。
语法层只接受元组形状，**`pins == 2` 校验在 HIR**（`check_periph`：元组 → 主脚 + 第二脚，
与 `pin_b` 落到同一份 `pair_pins`）。

**PCM carrier（载波调制，task-72）**：隔离变压器驱动的门极需要"高频载波叠加在原 PWM 上"
（TRM §36.3.3.3 **p.1356-1358** + `MCPWM_CARRIERx_CFG` **p.1380 Register 36.26**）。三个配置都是
**数据**、不新增语言方法：

```zl
periph drv: PwmPair(hz = 20_000, dead_time_ns = 500,
                    carrier_hz = 40_000_000, carrier_duty = 4, carrier_first_pulse = 2) on (chip.gpio4, chip.gpio5)
```

硬件字段（p.1380）：`EN`(bit0)、`PRESCALE`(bits4:1)、`DUTY`(bits7:5，Duty=DUTY/8)、
`OSHTWTH`(bits12:8，首个脉冲宽度 = 多少个载波周期)、`OUT_INVERT`(bit13)/`IN_INVERT`(bit14)。
`OUT_INVERT`/`IN_INVERT` 两位**本轮不进 spec**（极性语义与 `dead_time`/`invert` 的交互未设计，
只登记在芯片包 SOURCE 里）。

**Fault 急停（软件 one-shot，task-80）**：`trip()` / `release()` 是**方法**（运行期动作，不是配置）。
硬件走 MCPWM 的 fault handler 子模块的"**软件强制 one-shot**"（TRM §36.3.3.4 **p.1358-1359**：
"Support for software-force tripping"）：

* 初始化时（**只在该对用到 `trip()`/`release()` 时**）写 `MCPWM_FHx_CFG0`：`SW_OST`(bit4)=1 使能软件
  one-shot，`A_OST_U/D`、`B_OST_U/D` 四个动作字段全设 **1 = force low**（动作编码：0 do nothing /
  1 force low / 2 force high / 3 toggle，**p.1381 Register 36.27**）⇒ 无论定时器增/减计数，两路都被强制为低；
* `trip()`：**翻转** `MCPWM_FHx_CFG1.FORCE_OST`(bit4)（读-改-写；TRM p.1382："A toggle (software
  negate its value) triggers a one-shot mode action"）——每次调用都触发一次 OST 动作；
* `release()`：对 `MCPWM_FHx_CFG1.CLR_OST`(bit0) 产生**上升沿**（先写 0 再写 1；TRM p.1359：
  "One-shot actions must be cleared manually by setting the rising edge of the MCPWM_FHx_CLR_OST bit"）⇒
  清除锁存，恢复 PWM。

`FHx` 按 operator 偏移：`CFG0 = 0x0068 + 0x38·op`、`CFG1 = +4`、`STATUS = +8`（p.1362-1363 步长；
状态位 `OST_ON` bit1 / `CBC_ON` bit0，p.1382 Register 36.29）。**真实故障源**（GPIO 矩阵
`pwm0_f0/f1/f2_in` 信号 163/164/165、`FAULT_DETECT` 的 `F*_EN/F*_POLE`、CBC vs OST、`CBCPULSE`
刷新点、`INT_ENA` 的中断）**本轮只设计不实现**：需要在 spec 里新增族级 config（`fault_pin`/
`fault_polarity`/`fault_mode`）并做 HIR/MIR 的引脚解析，另立项。

**CBC（逐周期限流，task-87）**：`fault_mode = 1` 时，故障输入触发的不是锁存的 OST，而是
**cycle-by-cycle** 动作——该 PWM 周期内 A/B 立即被强制为安全电平（低），到 `fault_cbc_pulse`
指定的刷新点（`TEZ` = 周期起点 / `TEP` = 周期中点，p.1382 `FHx_CBCPULSE` bits2:1；"D/UTEP 或
D/UTEZ 事件"见 p.1359）自动恢复 PWM，**不锁存**：

```zl
periph drv: PwmPair(hz = 20_000, dead_time_ns = 500,
                    fault_gpio = 6, fault_polarity = 0, fault_mode = 1,
                    fault_cbc_pulse = 0) on (chip.gpio4, chip.gpio5)

fn main() {
  loop {
    if drv.cbc_active() { /* 本周期正在限流 */ }
    if drv.fault_event() != 0 { /* F0/F1/F2 事件掩码（只读） */ }
    drv.set(50)
  }
}
```

寄存器：`FHx_CFG0` 的 A/B 的 **CBC_U/D 动作**（0 do nothing / 1 force low / 2 force high /
3 toggle，p.1381）＋ `F{op}_CBC` 使能（F0_CBC=bit3、F1_CBC=bit2、F2_CBC=bit1）；`FHx_CFG1.CBCPULSE`
（bits2:1，p.1382）；状态 `FHx_STATUS.CBC_ON`(bit0)/事件 `FAULT_DETECT.EVENT_F*`(bits 8:6)。
**互斥规则（按手册）**：同一个故障事件只能配 CBC **或** OST（p.1359），本族用 `fault_mode` 二选一；
但 `trip()`/`release()` 走的是**软件事件**（`SW_OST`），与硬件 CBC 是不同事件、**可以并存**
（CBC 用于逐周期限流、`trip()` 用于硬停机）。

**Fault 中断（本轮只设计，未实现）**：TRM p.1406 `MCPWM_INT_ENA/INT_CLR/INT_ST`（Register 36.69）
有 `FAULT0/1/2_INT_ENA`(bit9/10/11)、`FAULT0/1/2_CLR_INT_ENA`(bit12/13/14) 与 FH0/1/2 的 CBC/OST
中断位。语言层**没有**"外设事件回调"语法（`irq` 只用于芯片固定外设向量），硬加就是造语义 ⇒
本轮只做**轮询**入口（`cbc_active()`/`fault_event()`/`is_tripped()`），中断入口等 spec 先定
"事件回调语法 + 中断号绑定 + 允许的上下文"再实现。**真板未验证 ✗**。

**真实故障源（GPIO 矩阵输入，task-85）**：在 `PwmPair` 上写 `fault_gpio`/`fault_polarity`（可选
`fault_mode = 0`）就把一个 GPIO 接成该对的**硬件故障输入**——不新增语言方法，也不改"两根输出脚"
的 `on (...)` 语法（族级 config 走整数 GPIO 号，后端算路由）：

```zl
periph drv: PwmPair(hz = 20_000, dead_time_ns = 500,
                    fault_gpio = 6, fault_polarity = 0) on (chip.gpio4, chip.gpio5)

fn main() {
  loop {
    if drv.is_tripped() {      // 硬件 fault 已触发（OST 锁存）
      drv.release()            // 清 OST，恢复 PWM
    }
    drv.set(50)
  }
}
```

数据通路（TRM）：故障脚 → **GPIO 矩阵输入选择** `GPIO_FUNC{signal}_IN_SEL_CFG`（`0x0154+4·signal`，
p.507 Register 6.19：`GPIO_SIGy_IN_SEL`(bit7)=1 经矩阵、`FUNCy_IN_SEL`(bits5:0)=GPIO 号）→
输入信号 `pwm0_f0/f1/f2_in` = **163/164/165**（MCPWM1：172/173/174，p.489）→
`MCPWM_FAULT_DETECT(0x00E4)`（p.1400 Register 36.58：`F{op}_EN` 使能、`F{op}_POLE` 极性）→
fault handler `FHx_CFG0` 的 `F{op}_OST` 使能位 + A/B 动作（**1 = force low**，p.1381）→ A/B 立即
变低并**锁存**（p.1359：OST 不自动清除，必须 `release()` 给的 `CLR_OST` 上升沿）。
`is_tripped()` 读 `FHx_STATUS.OST_ON`（bit1，p.1382）。多对时第 `op` 对用 `F{op}`（每模块 3 个
故障输入），MCPWM0 的前 3 对与 MCPWM1 的后 3 对各自独立。

**CBC（cycle-by-cycle）与故障中断本轮只设计**：CBC 需要 `FHx_CFG0` 的 `A/B_CBC_U/D` 动作
（p.1381）＋ `FHx_CFG1.CBCPULSE` 的 TEZ/TEP 刷新点（p.1382，每周期清除/刷新，p.1359）；
中断需要 `INT_ENA/INT_CLR/INT_ST`（p.1406）＋ 语言层的中断语法。`fault_mode = 1` 目前
**后端 E8002 点名**（不假实现）。**真板未验证 ✗**（故障脉冲宽度要求 ≥ 2 APB + 1 PWM_clk，p.1359）。

**PwmCapture（MCPWM 硬件捕获，task-98）**：新族，`pins = 1`（捕获脚走 GPIO 矩阵输入
`pwm0_cap0/1/2_in` = 166/167/168、MCPWM1 = 175/176/177，p.489）。语义是**硬件时间戳捕获**：
捕获定时器是 32 位、按 APB_CLK 连续计数（p.1360 §36.3.4.2），通道对输入做 1..256 预分频后按
`edge` 指定的边沿把定时器值存进 `CAP_CHx_REG`（p.1360 §36.3.4.3）；`timer` 可选让捕获定时器
在同步事件上装载 `CAP_TIMER_PHASE`（p.1401/p.1360）。**与既有 `Timer.Capture`（轮询毫秒/微秒）
是两件事**：那是以轮询为主的时间测量，这里是"硬件边沿 + 32 位 tick 时间戳"，单位与触发点都不同；
需要微秒换算请自行按捕获定时器时钟（APB_CLK）与 `timer` 的 PWM tick 关系换算（真板 ✗）。
**不做中断/回调**：语言层没有外设事件语法，只提供轮询 `read_ticks()`/`status()`；
**没有 `read_and_clear()`**：时间戳寄存器只读（p.1403 `(RO)`），硬件没有清语义（pending 已说明）。

**timer 同步/相位（task-95）**：多对默认只在 `hz` 相同时自动共享 timer；写 `sync_group` 可**显式**把
多对绑成同步组（组内第一对 master）。TRM §36.3.2.4 **p.1338**：每个 PWM timer 有 sync_in 与
sync_out（可来自同步输入 / TEZ / TEP / 软件），同步时按 `PHASE` 重载相位、prescaler 计数器复位；
`TIMERx_SYNC`（p.1366 Register 36.4）`SYNCI_EN`(bit0)/`SYNCO_SEL`(bits3:2，1=TEZ)/`PHASE`(bits19:4)/
`PHASE_DIRECTION`(bit20)；`TIMER_SYNCI_CFG`（p.1372 Register 36.14）每 timer 3 位选 sync 源
（1/2/3 = timer0/1/2 的 sync_out、4/5/6 = GPIO 矩阵 SYNC0/1/2）。

实现（Xtensa）：master 写 `SYNCO_SEL=TEZ`（每周期输出同步脉冲）；**`phase_ticks = 0` 的 slave 直接
共享 master timer**（天然同相，省 timer）；**`phase_ticks > 0` 的 slave 用自己的 timer**（相位只能在
两个 timer 之间产生），写 `SYNCI_EN=1 | PHASE<<4`，并在 `TIMER_SYNCI_CFG` 里把它的 `SYNCISEL` 指到
master timer 的 sync_out。`phase_ticks` 单位 = **PT_clk tick**：PT_clk = PWM_clk/(PRESCALE+1)、
PWM_clk = 160 MHz（p.1364）⇒ 1 tick = (PRESCALE+1)×6.25 ns；例如 20 kHz（PRESCALE=0、N=8000）时
phase_ticks=100 ⇒ 625 ns、占周期 1.25%。同组跨模块/不同 hz/相位在 master 上/相位 ≥ 周期 ⇒ E8002。
**未做**：外部 sync 输入（GPIO 矩阵 SYNC0/1/2 → `TIMER_SYNCI_CFG` 的 4/5/6 档）只设计（要 GPIO
矩阵输入路由 + `sync_input` config，另立项）；`PHASE_DIRECTION`（up-down 模式）固定 0（本族用增计数）。
**真板未验证 ✗**（实际相位/同步时刻只能上板量）。

**Capture（本轮只设计，不做）**：MCPWM 的 capture 子模块（§36.3.4 p.1359-1361；
`CAP_TIMER_CFG(0x00E8)`/`CAP_TIMER_PHASE(0x00EC)` p.1401、`CAP_CH0/1/2_CFG`(0x00F0/0x00F4/0x00F8)、
32 位时间戳 0x00FC/0x0100/0x0104、`CAP_STATUS(0x0108)` p.1402；通道输入 `pwm0_cap0/1/2_in` = 信号
166/167/168，p.489；边沿极性/预分频/软件同步/SYNC 源）。**方案取舍**：
A) 新族 `PwmCapture`（pins=1 捕获脚 + config 边沿/预分频/同步源 + 方法 `read()/read_ticks()`）——语义
清晰但要新族（HIR/MIR 引脚机制、能力面）；B) 扩展语言层已有的 `Timer.capture_edge(...)` 族做芯片
后端二实现——复用现有语义、但 MCPWM 硬件捕获是**32 位时间戳 + 硬件边沿/同步**，与轮询实现的语义
（返回最近边沿计数）不完全一致，需先定 spec；C) 本轮只做 Sync、Capture 只设计（**本任务选择 C**）。
建议下一步：先定 A 的 spec（捕获数据的单位/是否 32 位 tick、同步源、事件/轮询），再实现。

**实现状态（2026-11-02）**：**Xtensa MCPWM0 已实现一对**（硬件死区；`examples/pwm-pair-s3`；e2e
`crates/zl/tests/xtensa_build.rs::pwm_pair_mcpwm_lowers_into_a_buildable_image`）；**C / AVR / 8051 对新族声明级
`E8002` 点名**（没有互补通道/死区驱动接口）；`Pwm` 族的 `complementary`/`dead_time_ns` **仍点名**。
本批只做一对（MCPWM0 operator0/timer0/gen0/dt0）；多对/Fault/Carrier/Capture/同步/运行期改频率死区未做。
**真板未验证 ✗**（PWM_clk=160 MHz 是 TRM 推论，要示波器量）。
| `I2c` | `speed` | `Standard` / `Fast` | 总线速率（符号值）：`Standard` = 100 kHz、`Fast` = 400 kHz（I²C-bus Specification UM10204 的两个标准档）|
| `Spi` | `mode` | `u32`（**0..3**）| SPI 模式（CPOL/CPHA）：0 = CPOL0/CPHA0、1 = CPOL0/CPHA1、2 = CPOL1/CPHA0、3 = CPOL1/CPHA1 |
| `Spi` | `hz` | `u32` | SCLK 频率（Hz）。**与 `Pwm` 的 `hz` 是两件事** —— cgen 按种类族判定，`Spi` 的 `hz` 不会被当成定时器频率 |

约束：

- 未声明的参数名 → `E9210`（附该族可用参数列表）
- 取值不合法（类型不符，或符号值不在集合内）→ `E9211`（附期望类型或允许的取值）
- `active_low` 属于**板子接线事实**，应声明在板级包；应用声明的同名参数优先，
  否则沿绑定链继承（应用 → 板级包 → 芯片引脚）

## `Dbg`：目标侧调试打印（R13：**已实现**）

面向"没有它就等于没法调试"（用户定性为**刚需**）的目标侧输出。方法签名见 §2.5，设计与边界：

- `println(...)`：**多参数拼接，不用格式串**（不解析 `%d` ⇒ 无格式串漏洞；每个实参的类型与宽度编译期定）；产出 `\r\n` 行结束符（顺带收口缺口 G1：`write_line` 两档运行时原先都没发 CRLF）。
- `print_hex(...)`：按十六进制输出（调试寄存器/缓冲区用）：标签 + 值成对，宽度由值类型定。
- `dropped()`：**被丢弃的输出计数** —— 写路径**有界超时**（有限轮重试），行缓冲溢出也按整行丢弃计数（**不静默截断**），没有任何接收方时也**绝不阻塞主循环**。release 档（`dbg.*` 已被整段剔除）里它的值是**常量 `0`**：没有输出就没有丢弃（不报错 —— `test` 块的函数体在非 test 档也会被降级，报错会让带 `dbg.dropped()` 断言的工程编不过 release）。
- **字符串转义**：标签按 `spec/syntax.md` §1.2 的转义表在**编译期解码**（`\n \r \t \\ \" \0 \xNN \u{...}`），生成代码再**逐字节**（三位八进制，不用 C 的贪婪 `\x`）交给运行时；因此标签里可以含 `\0`，**不会**被 C 字符串的终止符截断。
- **编译期开关**：`zl_mir::Options.debug` 为假（`zl build --release`）时 `dbg.*`（`Stmt::Dbg`）在**降级阶段整段剔除** ⇒ release 档**零体积、零运行开销**，生成的 C 里一个 `zl_dbg_*` 都不出现（可执行断言：`cargo test -p zl --test dbg_print`）。
- **显式绑定**：`dbg` 必须显式绑定到某个 `Uart`（`periph dbg: Dbg on console`），**不隐式猜**；没绑定就用 `E2006` 点名。
- 发射：`Stmt::Dbg` → 逐个实参调运行时 `zl_dbg_bytes`（标签，带长度）/ `zl_dbg_u64` / `zl_dbg_i64` / `zl_dbg_bool` / `zl_dbg_hex`，行尾 `zl_dbg_end` 刷出（宿主档同时把整行**原样写到 stdout**，便于逐字节对账）。

**已知边界（如实登记）**：
- 自研后端（`zl build --backend zl`）**没有运行时与串口** ⇒ 用到 `dbg.*` 时**点名报错**（提示改用默认的 clang 后端），不静默丢弃、也不生成空实现。
- 宿主档的"没有接收方"由宿主运行时的测试钩子 `zl_dbg_set_stalled()` / `FakeUart(stall_tx = true)` 模拟（真机上对应"串口驱动没装/发送不可用"）。
- 可选 SWO/RTT 输出未做（后续）。

## 附：8051 union 返回值约定（task-174，doc 面）

`fn f(...) -> U`（U 为 union 类型）在 **8051 后端**的支持口径（**仅后端约定，不是语言级保证**；真板未验证 ✗）：

- **静态返回槽**：每个 union 返回函数分配 `<fn>$ret`（tag，u8）＋ `<fn>$ret__pl`（定宽 payload，u8/u16/u32 取变体最大宽度；无载荷 union 不分配）两个**静态 DATA 槽**；函数内 `return <Variant>` / `return <union 局部/state/形参>` 先写这两个槽，调用点再**整块复制**到目标。不采用"调用方缓冲/隐藏指针"（8051 的 `@Ri`/DPTR 间接写要多层约定，本批未走；指令面见 STC8H 手册指令集 印刷 p.364-366）。
- **仅"立即消费"位置**：只允许 `let x: U = f(...)` / `state.u = f(...)`；`g(f(...))`（实参/嵌套）、`if f(...)`（条件）、`return f(...)`（转发）、表达式运算等位置 **E8002 点名**（文案含"union 返回值"/"立即消费"）。
- **正确性依据（不可重入）**：8051 后端的形参槽/局部/返回槽都是静态帧、无栈无重入；`check_call_graph` **禁止调用环**（E8002「递归/可重入调用」）并**禁止 Timer0 中断与主循环共用函数**（E8002「Timer0 中断与主循环共用函数」）⇒ 任一时刻最多一个尚未复制的 union 返回值 ⇒ 静态槽不会互相覆盖。`interrupt`/事件处理器本批本就 E8002 点名。
- **未做 ✗**：union 返回值参与表达式嵌套/条件；`return f()` 转发；多返回值/元组；真板未验证 ✗。



**UART1 接收中断（8051，task-199，doc 面）**：`Uart(rx_interrupt = true)` ⇒ 向量 `0023H` 的真 ISR
（§12.3 p.372；`IE.ES`/`EA` §12.4.1 p.377），ISR 读 `SBUF` 进 32 B 环形缓冲、清 `RI`（§16.2 p.550 /
§16.3.3 p.554）、`RETI`；`read()` 从环取。官方例 §16.8.3 p.576-577。环形缓冲满时覆盖最旧（无丢失计数
✗）；仅 UART1；`take_line` 等行缓冲类方法 E8002；与 `every` 共存但优先级/嵌套未做 ✗；真板未验证 ✗。


**UART2/3/4 接收中断（8051，task-206，doc 面）**：`rx_interrupt` 按实例生效到 UART1~4。UART2/3/4
向量 `0043H/008BH/0093H`（§12.3 p.372），使能 `IE2` 的 ES2=B0(0x01)/ES3=B3(0x08)/ES4=B4(0x10)+`EA`
（§12.4.1 p.377；官方例 §16.8.4 p.580-583/§16.8.5 p.584-586/§16.8.7 p.591-595）；ISR 读 `SxBUF`、
清 `SxCON.B0`（§16.2 p.550/§16.4.1 p.559）、写 32 B 独立环、`RETI`。多实例各环独立；同一实例重复 ⇒
E8002；满覆盖最旧、无丢失计数 ✗；优先级/嵌套、TI 发送中断、DMA 未做 ✗；真板未验证 ✗。