# zhul/gps

GNSS 模块驱动（`kind = "driver"`）：**u-blox NEO-6M（GPS）** 与 **中科微 ATGM336H（北斗）**
共用一个包、一个解析器 —— 因为两者说的是同一套 NMEA 句子：GPS 用 `$GP`、北斗用 `$BD`
（ATGM336H 实抓）或 `$GB`（u-blox 默认）、组合解算用 `$GN`，**句子格式由句子标识符决定，
talker 只表示"谁在说"**。所以 `feed` 不按 talker 分支，北斗与 GPS 的字节混在一条串口流里
也能解析（`examples/gps-uart` 的混合流断言就是这件事）。

## 一句话用法

```zl
import "zhul/gps" as gps

state Nav = {
  line: gps.Line = 0        // 句子缓冲（96 字节）
  st: gps.St = 0            // 驱动状态仓（64 字节；布局是本包内部约定）
}

// 串口每来一个字节就喂一次（buf = 已经到达的字节，收到多少喂多少）
fn pump() {
  for i in 0u16..96u16 {
    match console.read() {
      Empty => { break }
      b => { gps.feed(inout state.line, inout state.st, b, now()) }
    }
  }
}

// 判"最近一次有效定位还新鲜吗"（2 秒没更新 = 过期）
fn update() {
  let p: gps.Position = gps.position(inout state.st, now(), 2_000u32)
  if p.status == gps.POS_VALID {
    // p.fix.lat_e7 / lon_e7 / alt_cm / sats / utc_cs / year / month / day /
    // speed_kn_c / course_cdeg / quality / talker / age_ms …
  }
}
```

**用户不用切字符串**：`Position.fix` 就是语义结构体（见下），越界/过期/无解都是**具名状态**。

## `Fix` 字段（单位与口径）

| 字段 | 含义 | 单位 |
| --- | --- | --- |
| `valid` | 最近一句定位句子的有效标志（GGA `quality != 0` / RMC `status == 'A'`） | — |
| `talker` | `nmea.TLK_GP` / `TLK_BD` / `TLK_GB` / `TLK_GN` / `TLK_OTHER` | — |
| `quality` | GGA 的定位质量（0 无解 / 1 单点 / 2 差分 / 4 RTK 固定 / 5 RTK 浮动 / 6 推算） | — |
| `sats` | 参与解算的卫星数（GGA 的 numSV；GSA 的星数另走 `gsa_sats()`） | 颗 |
| `lat_e7` / `lon_e7` | 纬度 / 经度（南/西为负） | **1e-7 度**（≈1.1 cm） |
| `alt_cm` | 海拔（MSL，可负） | **cm** |
| `utc_cs` | UTC 时刻（当日） | **0.01 秒**（0..8639999） |
| `year` / `month` / `day` | 日期（**只有 RMC 带**，没有 ⇒ 0） | — |
| `speed_kn_c` | 地速（RMC 的字段单位就是**节**） | **1/100 节** |
| `course_cdeg` | 真航向 | **1/100 度** |
| `stamp_ms` / `age_ms` | 最近一次有效定位的时刻 / 距它多久 | ms |

> 要 m/s：`1 kn = 1852 m/h`（海里的定义），本包**不做**这个换算 —— 多一条可能出错的链，
> 而 RMC 给的就是节。要"度分秒"：`deg = e7 / 1e7`、`min = (e7 % 1e7) * 60 / 1e7`。

## 三个状态（**超时不给旧坐标**）

| `Position.status` | 含义 | `fix` 里有数据吗 |
| --- | --- | --- |
| `POS_VALID` | 有有效定位且 `age_ms <= timeout_ms` | 有，完整 |
| `POS_NO_FIX` | 从来没定过位（或最近一句明确说无解） | **零值** |
| `POS_STALE` | 定过位，但已超过 `timeout_ms` | **零值**（只有 `age_ms` 有意义） |

想要"最后已知位置"（比如地图上留个灰点）必须**显式**用 `last_fix(st, t_ms)` 并自己看
`age_ms` —— 那是一个看得见的选择，而不是一个静默的旧值。这也是为什么两个函数名字不同。

## API

| 函数 | 说明 |
| --- | --- |
| `feed(inout line, inout st, b, t_ms)` | 喂一个字节（内部四相状态机 + 按句子分派） |
| `feed_bytes(inout line, inout st, in chunk, n, t_ms)` | 喂一段（逐字节，**分片不改结果**） |
| `position(inout st, t_ms, timeout_ms) -> Position` | **安全**的三态读取（推荐） |
| `last_fix(inout st, t_ms) -> Fix` | **原始**的最近一次定位（可能过期） |
| `stale(inout st, t_ms, timeout_ms) -> bool` / `has_fix` / `age_ms` | 三个谓词 |
| `msgs` / `bad` / `ignored` / `gga_count` / `rmc_count` / `gsv_count` / `frames` / `frame_errors` | 计数 |
| `error` / `kind` / `gsa_nav_mode` / `gsa_sats` | 最近一次具名错误、最近句子种类、GSA 的两个值 |
| `reset(inout st)` | 清零状态仓 |

`error()` 的取值来自 `zhul/nmea`：`ERR_BAD_CHECKSUM` / `ERR_OVERFLOW` / `ERR_TRUNCATED` /
`ERR_BAD_HEX` / `ERR_RESYNC`（帧层）与 `ERR_NO_FIELD` / `ERR_EMPTY_FIELD` / `ERR_NOT_DIGIT` /
`ERR_BAD_FORMAT` / `ERR_BAD_RANGE` / `ERR_BAD_HEMI` / `ERR_BAD_TIME` / `ERR_BAD_DATE` /
`ERR_BAD_STATUS` / `ERR_BAD_QUALITY` / `ERR_FIELD_TOO_LONG`（解码层）。
**未知句子不进 `error()`**：它只加 `ignored` —— "看不懂"是允许的（NMEA 允许厂商自定义句子）。

## 资源（真机档实测：`thumbv7m-none-eabi` / `st/stm32f103c8t6`，示例 `examples/gps-uart`）

| 项 | debug 档 | release 档 |
| --- | --- | --- |
| `.text`（整个示例固件） | 16880 B | 7620 B |
| 其中两个包（gps + nmea）的可达函数 | 12922 B（60 个函数） | 其余被内联，独立符号 1452 B |
| `.data` | 0 B | 0 B |
| `.bss`（含运行时的 1 KB 串口环 + `zl_state` 196 B） | 1516 B | 1516 B |
| 包的**静态** RAM | **0 B**（状态全在调用方） | 0 B |
| 调用方要给的缓冲 | `Line` 96 + `St` 64 = **160 B** | 同 |
| `llvm-nm -u` | **空** | 空 |

> `.bss` 里那 1 KB 是芯片运行时的串口环（`uart_buf`），不是本包的；`zl_state` = 196 B
> = Line 96 + St 64 + 应用自己的计数器 36。**整份固件静态 RAM 1516 B < 2 KB**，
> 所以这一档（CH32V003 那种 2 KB SRAM 的 MCU）装得下 —— 但要把运行时的串口环调小
> （那是芯片包/运行时的配置，不在本包）。

## 校验与测试

```console
$ zl pkg check packages/driver/zhul/gps
$ zl test packages/driver/zhul/gps/src/lib.zl      # 12 个 test 块
$ zl test examples/gps-uart/src/main.zl               # 4 个 test 块（FakeUart 回放）
$ cargo test -p zl --test driver_gps                  # CI：包 + 示例 + 真机档 ELF + 体积
$ zl build --target thumbv7m-none-eabi examples/gps-uart/src/main.zl
```

断言用的都是**真实抓下来的样本**（中科微 ATGM336H-5N 模块手册 p.6 的整段输出）与
u-blox 手册的 GGA/GSV 例子，校验和**逐字节实算**；合成样本（只用于非法输入/北斗 `$GB` 变体）
在测试里现算 `checksum()`。混合流断言：同一条 `FakeUart` 流里 `$GNGGA` / `$BDGSA` / `$BDGSV` /
`$GNRMC` / `未知的 $GPTXT` 依次到达 ⇒ 四条被处理、一条被忽略、`bad == 0`。

## 未验证（点名）

- **真模块、真天线、真天空一律未验证**：没有 NEO-6M、没有 ATGM336H、没有示波器/逻辑分析仪。
  上面的断言只证明"字节 → 语义"、"生成物"、"链接产物"，**不证明接上模块就能定位**。
- **NEO-6M 的默认波特率缺出处**：示例的 9600 来自 ATGM336H 手册 p.5 的原文；
  u-blox 这一半只有 u-blox 8/M8 手册附录 C.15.1（p.453）的同族旁证，**没有逐字核对 NEO-6**。
- **模块出厂默认发哪些句子/几 Hz**：没有出处，不做假设（示例只按 GGA/RMC/GSA/GSV 解析，
  收到别的就忽略）。要改速率得走 UBX 配置，本包未实现。
- 时间判据依赖调用方传的 `t_ms`（`now()`）：宿主档是虚拟毫秒，真机档是 SysTick 毫秒；
  **毫秒时钟的精度/漂移未验证**（与定位精度相比不是瓶颈，但没有实测）。
- 1e-7 度的**绝对精度**没有外部基准（只有两家手册的算例逐位对上）；真机误差远大于 1.1 cm。
