# alps/rotary_encoder

EC11 类增量式旋转编码器的协议侧驱动：**A/B 两相正交**判方向、**3 ms 去抖窗口**、
**抖动也计数**、轮询式累加 `delta`。

## 事实与出处

| 事实 | 值 | 出处 |
| --- | --- | --- |
| 输出 | **两相 A 和 B** | EC11E18244AU 数据手册 p.1「Output signal: Two phase A and B」；EC11E 目录 p.1 同句 |
| 波形 | A/B 方波与相位差 | 同手册 p.2「Output Wave」 |
| 去抖（R=5kΩ） | **Chattering: 3 ms max. Bounce: 2 ms max.** | 同手册 p.3「Sliding Noise」 |
| 触点额定 | 10 mA 5 V DC | 同手册 p.1 |
| 工作寿命 | 15,000 周期 | 同手册 p.1 |
| 定位点／脉冲 | EC11E15204A3：**30 / 15**；EC11E18244AU：**36 / 18** | EC11E 目录 p.1；EC11E18244AU 手册 p.1 |

两份 ALPS 资料的完整 URL、SHA-256、字节数、页码见同目录 `SOURCE`；原件在 `vendor/`。

**ALPS 只给两相波形，没有「哪一相领先 = 顺时针」的文字**：本包约定 **A 上升沿时
B 为低 ⇒ `delta +1`（顺时针）**、B 为高 ⇒ `−1`。要反号就在应用侧取负。

## API

| 项 | 形状 | 说明 |
| --- | --- | --- |
| `update(a, b, inout st, inout delta) -> u8` | `a: Gpio.Input`、`b: Gpio.Input` | 轮询一次：读两相、按 A 上升沿累加 |
| `poll(...)` | 同上 | **同义入口**（名字对齐"轮询"的说法） |
| `St` | `u32[7]` | `ST_LAST_A` / `ST_LAST_B` / `ST_LAST_EDGE_US` / `ST_BOUNCED` / `ST_PRIMED` / `ST_DEBOUNCE_US` / `ST_AMBIGUOUS` |
| `Delta` | `i32[1]` | `DELTA`：累计步数（顺时针 +） |
| `debounce_ok(t)` / `debounce_us(st)` | 纯函数 | 窗口校验 / 实际窗口 |

状态码：`OK`(0) / `BOUNCED`(1) / `BAD_ARG`(2)。

常量：`DEBOUNCE_US`(3000)、`MIN_DEBOUNCE_US`(1)、`MAX_DEBOUNCE_US`(50000)。

## 去抖窗口（有出处，也可配置）

ALPS 手册 p.3 给的是「**At R=5kΩ** Chattering: 3ms max. Bounce: 2ms max.」：
本包默认 **3000µs**（取较大者，同时盖住 Bounce 2ms 与 Chattering 3ms）。
上拉阻值、RC 滤波、旋转速度都会改变实际抖动长度，所以窗口是显式的：

- `st[ST_DEBOUNCE_US] = 0` ⇒ 默认 3000µs；
- `1 … 50000` ⇒ 用这个值；
- 其它值 ⇒ `BAD_ARG`，**不读引脚、不改 st、不改 delta**。

落在窗口内的 **A 上升沿**判为抖动：`delta` 不变，`st[ST_BOUNCED]` +1，返回 `BOUNCED`。
**抖动不静默丢**：它会出现在计数里，调用方看得见。

## 计数单位与方向

- 一个正交周期 `00→10→11→01→00`（顺时针）或 `00→01→11→10→00`（逆时针）
  产生 **1 个 A 上升沿 = 1 个计数**；
- **A 下降沿、只动 B 的变化按协议不是步进事件**，明确忽略（状态仍更新）；
- **两相在同一个轮询间隔里都变**（00↔11 的斜跳，正交状态机里的非法迁移）⇒
  方向不可判定，**明确忽略**并计入 `st[ST_AMBIGUOUS]`（不猜 +1/−1，也不静默丢）；
- EC11E15204A3 目录是 30 定位点 / 15 脉冲、EC11E18244AU 是 36 / 18 —— 按字面
  **2 个定位点对应 1 个脉冲周期**。本包不把定位点写死；要"每定位点 1 计数"需要
  应用侧按型号换算，机械/电气的相位对应**未验证**。

## 用法

```zl
import "st/stm32f103c8t6" as chip
import "alps/rotary_encoder" as enc

periph a: Gpio.Input on chip.pa0
periph b: Gpio.Input on chip.pa1   // A/B 各经 5kΩ 外部上拉到 VCC

state S = {
  st: enc.St = 0
  delta: enc.Delta = [0i32]
  last: u8 = 0
  pos: i32 = 0
  bounces: u32 = 0
}

// 轮询周期要短于最短步进间隔；1ms 对 3ms 窗口是 3 个采样点。
every 1ms {
  let rc: u8 = enc.update(a, b, inout state.st, inout state.delta)
  state.last = rc
  state.pos = state.delta[enc.DELTA]
  state.bounces = state.st[enc.ST_BOUNCED]
}
```

## 边界（都点名，不静默）

1. **第一次调用只建立初始状态**（`ST_PRIMED = 1`）：之前有没有边沿观察不到，
   不凭空产生计数。第一次**被接受**的边沿之后才开始用去抖窗口。
2. **轮询会漏掉整个相位步**：若两次调用之间 A 升又降，就看不到这个边沿 ——
   这是轮询式接口的固有边界，调用周期必须短于最短步进间隔。不是"静默丢事件"，
   而是根本没有采样到；降低轮询周期或改用 `Gpio.Exti` 中断（本包未实现）才能改善。
3. **B 相没有单独去抖**：方向在 A 上升沿**现读** B；若 B 恰好在此刻抖动，方向可能
   判错。去抖窗口只作用于 A 的上升沿。
4. **`delta` 是 `i32[1]` 而不是标量**：语言层 `inout` 只支持数组（`E3001`），
   所以用 `Delta` 包一层、下标 `DELTA`；语义仍是"每次调用累加"。
5. **A/B 需要上拉，且驱动形参是 `Gpio.Input`**：ALPS 的 3ms 规格条件是
   **R=5kΩ 外部上拉**，示例就按外部上拉接线。语言层 `Gpio.InputPullUp` 与
   `Gpio.Input` **类型不相容**（`E3001`）⇒ 声明成 `InputPullUp` 的句柄传不进
   `update` / `poll`；F103 也只有 PA0/PC13 有 InputPullUp 能力，两脚都用内部上拉
   本来也做不到。要支持内部上拉，得给语言层加"输入类的相容"或再开一个变体
   （**未做**，已登记在 `SOURCE` 五）。

## 校验

```console
$ zl test packages/driver/alps/rotary_encoder/src/lib.zl   # 7 个测试
$ cargo test -p zl --test driver_encoder                     # CI：真机档 ELF + 包静态 RAM 0
```

## 未验证

- **真器件 / 真板一律未验证**：没有 EC11 编码器、没有逻辑分析仪；正交序列、方向、
  3ms 去抖、32 位回绕都只在宿主档假 GPIO + 假时钟上断言过，不是硅上波形。
- 触点抖动分布没有实测（3ms 是手册在 R=5kΩ 下的最大值）。
- **方向符号（+1 = 顺时针）是本包约定**；真机上 A 领先 B 对应哪个转向未验证。
- 30 定位点 / 15 脉冲的相位对应未实测。
- 内部上拉与 R=5kΩ 的等价性、RC 滤波后的边沿未测。
- 自研后端（`--backend zl`）不支持外设，能力矩阵 `zl` 列是 no。
