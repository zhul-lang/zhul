# elecfreaks/hc_sr04

HC-SR04 超声波测距的协议侧驱动：**触发 10µs 高电平** → 量 **ECHO 高电平宽度** →
**毫米整数**；失败具名、不夹取、不写 out。

## 事实与出处

| 事实 | 值 | 出处 |
| --- | --- | --- |
| 触发脉宽 | **≥10 µs 高电平** | Rapid Online 74-1109 p.1 表「Trigger Input Pulse width: 10uS」、p.2「at least 10us」；ElecFreaks 手册 p.1、p.2 |
| 发射 | **8 个 40 kHz 周期**（= 200µs） | ElecFreaks p.1「eight 40 kHz」；Rapid p.1「8 cycle … 40kHz」 |
| 距离换算 | **cm = ECHO 高电平 µs ／ 58** | Rapid p.2「Distance in centimeters = Time / 58」；ElecFreaks p.2「uS / 58 = centimeters」 |
| 58 的来源 | **声速 340 m/s 往返**：2×0.01 m ÷ 340 m/s = **58.82 µs/cm** | Rapid p.2「speed of sound, which is 340m/s」；ElecFreaks p.1 公式「high level time × 340M/S / 2」 |
| 量程 | **2 cm – 400 cm** | Rapid p.1；ElecFreaks p.1 + 表「Max Range 4m / Min Range 2cm」 |
| 无回波 | ECHO 输出 **38 ms 高电平** | Rapid p.2「38ms if no obstacle」（**只有**这一份写了；ElecFreaks 未写） |
| 建议测量周期 | **≥60 ms** | ElecFreaks p.2；Rapid 未写 |
| 分辨率 | 0.3 cm（手册值） | Rapid p.1（**本包不承诺**，见下） |

两份手册的完整 URL、SHA-256、字节数、页码见同目录 `SOURCE`；原件在 `vendor/`。

## API

| 项 | 形状 | 说明 |
| --- | --- | --- |
| `read(trig, echo, inout st, inout out_mm) -> u8` | `trig: Gpio.Output`、`echo: Timer.Capture` | 触发 → 上升沿 → 下降沿 → 毫米 |
| `St` | `u32[2]` | `ST_TIMEOUT_US`（0 = 默认 45000µs）/ `ST_WIDTH_US`（最近宽度） |
| `Out` | `u16[1]` | `OUT_MM`：毫米整数（**成功才写**） |
| `us_to_mm(us) -> u16` | 纯函数 | `us × 10 ÷ 58`（整数除法） |
| `width_to_status(us) -> u8` | 纯函数 | `OK` / `NO_ECHO` / `OUT_OF_RANGE`（只判不改） |
| `timeout_ok(t)` / `timeout_us(st)` | 纯函数 | 配置校验 / 实际使用的超时 |

状态码：`OK`(0) / `NO_ECHO`(1) / `OUT_OF_RANGE`(2) / `BAD_ARG`(3)。

常量：`TRIGGER_US`(10)、`US_PER_CM`(58)、`MIN_RANGE_MM`(20)、`MAX_RANGE_MM`(4000)、
`NO_ECHO_US`(38000)、`RISE_TIMEOUT_US`(10000)、`FALL_TIMEOUT_US`(45000)、
`MIN_TIMEOUT_US`(40000)、`MAX_TIMEOUT_US`(100000)、`MEASURE_CYCLE_US`(60000)。

## 判据（逐条可复算，不夹取）

| 宽度（µs） | 毫米 | 状态 | 为什么 |
| --- | --- | --- | --- |
| 50 | 8 | `OUT_OF_RANGE` | < 2 cm |
| 115 | 19 | `OUT_OF_RANGE` | 毫米结果 19 < 20 |
| 116 | 20 | `OK` | 2 cm 下界 |
| 580 | 100 | `OK` | 10 cm |
| 5800 | 1000 | `OK` | 100 cm |
| 23200 | 4000 | `OK` | 400 cm 上界 |
| 23206 | 4001 | `OUT_OF_RANGE` | > 400 cm |
| 37999 | 6551 | `OUT_OF_RANGE` | 超量程但还没到无回波 |
| 38000 | 6551 | `NO_ECHO` | 手册的 38 ms 无回波波形 |

**失败一律不写 `out_mm`**（一个字节都不改）；`st[ST_WIDTH_US]` 只在两次捕获都成功后写。

## 精度：58 不是 58.82（点名，不掩饰）

手册给 `µs / 58 = cm`，同时给声速 340 m/s。按声速算，1 cm 往返是 **58.82µs**；
取整数 58 会**高估**距离约 **1.4%**：400 cm 处约 **+5.7 cm**。再加上整数毫米的截断
（≤1 mm），本包的输出不是手册写的 0.3 cm 分辨率。为什么仍然取 58：两份手册的公式都写
58，测试向量也按 58 给（580µs ⇒ 10 cm）；要贴 58.82 就得改系数并把所有断言重算 ——
这是**产品选择**，本包选了"跟手册公式一致"，把偏差写在这里和 `SOURCE` 里。

## 用法

```zl
import "st/stm32f103c8t6" as chip
import "elecfreaks/hc_sr04" as sonar

periph trig: Gpio.Output on chip.pa1
periph echo: Timer.Capture on chip.pa6   // PA6 有 Timer.Capture 能力

state S = {
  st: sonar.St = 0
  mm: sonar.Out = [0u16]
  last: u8 = 0
}

// 手册建议测量周期 ≥60 ms；驱动不阻塞等待，周期由 every 保证。
every 100ms {
  let rc: u8 = sonar.read(trig, echo, inout state.st, inout state.mm)
  state.last = rc
}
```

## 边界（语言层契约，别误读成驱动状态）

`Timer.Capture.capture_edge(timeout)` 在超时内**没有边沿**时是**点名停机**
（`0` 是合法时刻，语言层不返回哨兵值）。所以：

- 本包的 `NO_ECHO` 对应**模块正常工作但没收到回波**时的 **38 ms 高电平**；
- 若 ECHO 一根线被拉死（一直低/一直高），是运行时故障 ⇒ `capture_edge` 点名停机，
  **不是**本包的状态码。要覆盖这个故障，需要语言层给"可失败的捕获"（未做）。

`BAD_ARG` 只用于 `st[ST_TIMEOUT_US]` 非法（非 0 且不在 `[40000, 100000]`）；
此时**不碰触发脚、不等待、不写 out**。下限 40000 的理由是必须大于 38 ms 的无回波宽度。

## 校验

```console
$ zl test packages/driver/elecfreaks/hc_sr04/src/lib.zl   # 7 个测试
$ cargo test -p zl --test driver_hcsr04                     # CI：真机档 ELF + 包静态 RAM 0
```

## 未验证

- **真器件 / 真板一律未验证**：没有 HC-SR04、没有示波器/逻辑分析仪；10µs 触发、
  ECHO 宽度、38 ms 无回波、2–400 cm 都只在宿主档假时钟 + `FakeGpio.onewire_wave`
  上断言过，不是硅上波形。
- 58 vs 58.82 的系统偏差（400 cm 处约 +5.7 cm）没有用实测距离标定。
- 声速 340 m/s 是手册的常温值；温漂、多径、被测面角度都没有实测。
- `RISE_TIMEOUT_US = 10000` 是**本包的选择**（手册没给触发→上升的延迟）。
- ECHO 是 5V 输出、F103 是 3.3V 逻辑：直接接可能需要分压/电平转换（本包不碰电气）。
- 自研后端（`--backend zl`）不支持外设，能力矩阵 `zl` 列是 no。
