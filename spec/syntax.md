# zhul语法规范

> zhul（Zhul）产品 · 规范（规范性文本） · 版本 0.3 · 2026-10-12 · 状态：草案（可评审）
>
> 权威文法：[`grammar.ebnf`](grammar.ebnf) ｜ 语义规则：`language-semantics.md`（待写）
> ｜ 诊断码：[`../docs/08-诊断接口与编辑器.md`](../docs/08-诊断接口与编辑器.md)§1.6 ｜ 索引：[`../README.md`](../README.md)

**地位**：本文件与 [`grammar.ebnf`](grammar.ebnf) 是语法的**唯一权威**，实现与 agent 均以此为准；
[`../docs/03-语法与类型系统.md`](../docs/03-语法与类型系统.md) 回答「为什么这样设计」。两者冲突时**以本文件为准**。

---

## 1. 词法

### 1.1 三类关键字

| 类别 | 数量 | 词 | 规则 |
| --- | --- | --- | --- |
| 保留字 | 29 | `type` `state` `const` `let` `fn` `periph` `pin` `import` `on` `if` `else` `match` `every` `after` `interrupt` `priority` `critical` `assert` `panic` `pub` `true` `false` `loop` `while` `and` `or` `not` `xor` `test` | 不可用作标识符 |
| 运算符关键字 | 1 | `as` | 唯一的值转换入口 |
| 上下文关键字 | 12 | `in` `inout` `hard` `queue` `budget` `bind` `invariant` `static` `stall` `for` `break` `continue` | **仅在固定位置有意义**；别处可正常用作标识符 |

预算：保留字 ≤ 30（现 29）；上下文关键字 ≤ 12（现 12，**已用满**：再加就要替换而不是追加）。
`in` / `inout` 修饰参数，`hard` / `queue(...)` / `budget ...` 修饰任务，`invariant ... [static]` 修饰状态声明，
`stall(...)` 是状态超时事件，`bind` 仅出现在 `test` 块内。

### 1.2 字面量

| 形式 | 说明 | 例 |
| --- | --- | --- |
| 十进制 / 十六进制 / 二进制 | `_` **只能位于数字之间** | `1_000`、`0xFF`、`0b1010_1010` |
| 类型后缀 | 紧跟整数，中间无空格 | `1u8`、`30u16`、`0xFFu32` |
| 浮点 | 小数点两侧都必须有数字；可带指数与 `f32` 后缀。**使用浮点需 `--allow-float`** | `87.5`、`1.0e-3`、`2.5f32` |
| 时间字面量 | 整数 + 单位，**中间不得有空格** | `100ms`、`10us`、`2s`、`500ns` |
| 字符串 | 单行；转义见下 | `"AT\r\n"` |
| 布尔 | 关键字字面量 | `true`、`false` |

转义：`\n` `\r` `\t` `\\` `\"` `\0` `\xNN` `\u{...}`；其它 → `E1005`。不支持跨行字符串。

**整数没有默认类型**：必须由上下文或类型后缀确定，否则 `E1004`。
数字后紧跟的字母序列只能是类型后缀或时间单位，否则 `E1003`（`1s` 是 1 秒，`1apple` 报错）。

### 1.3 注释、空白与语句分隔

- `//` 行注释；`/* */` 块注释**可嵌套**（按深度配对），未闭合 → `E1001`。
- 空白（空格 / 制表符 / 换行）不承载语义：**不是缩进敏感语言**。
- **换行结束一条语句**；`;` 可选，用于同一行写多条语句。
- 续行规则：括号 `(` `[` `{` 内的换行不结束语句；行尾停在双目运算符或 `,` 上时语句继续。

## 2. 文法

完整文法见 [`grammar.ebnf`](grammar.ebnf)（74 条产生式）。结构导览：

| 区段 | 产生式 | 内容 |
| --- | --- | --- |
| 1 | `program` … `whitespace` | 词法与程序结构 |
| 2 | `literal` … `string_lit` | 字面量 |
| 3 | `import_decl`、`item` | 导入与顶层项 |
| 4 | `type_decl` … `primary_type` | 类型与变体 |
| 5 | `const_decl` … `setting` | 声明（含外设、引脚、寄存器块） |
| 6 | `task_decl` … `test_decl` | 任务、中断、事件、测试 |
| 7 | `block` … `expr_stmt` | 语句 |
| 8 | `expr` … `pattern` | 表达式与匹配 |

## 3. 优先级与结合性

由文法层级直接体现（`or_expr` 最外层 → `postfix_expr` 最紧）：

| 级 | 运算符 | 结合性 |
| --- | --- | --- |
| 1 | 后缀：`()` `[]` `.` `as` | 左 |
| 2 | 一元 `-` | 右 |
| — | `~` 按位取反（仅整数） | 前缀 |
| 3 | `*` `/` `%` `*%` `*\|` `*?` | 左 |
| 4 | `+` `-` `+%` `-%` `+\|` `-\|` `+?` `-?` | 左 |
| 5 | `<<` `>>` | 左 |
| 6 | `==` `!=` `<` `<=` `>` `>=` | **非结合**（`a < b < c` 非法 → `E1000`） |
| 7 | `not` | 右（**低于比较**：`not a == b` 即 `not (a == b)`） |
| 8 | `and` | 左（短路） |
| 9 | `xor` | 左 |
| 10 | `or` | 左（短路） |
| 11 | `=` | 不是表达式：仅出现在语句位置 |

混用不同类运算建议加括号；编译器对 `a + b << c` 给出 `W1005`。

## 4. 声明形式

| 形式 | 文法产生式 | 说明 |
| --- | --- | --- |
| `type T = ...` | `type_decl` | 记录 / 联合 / 别名 / 定长数组 |
| `state S = { ... } [invariant e [static]]` | `state_decl` | 每个模块至多一个；字段类型为联合者成为**状态变量** |
| `const C: T = 值` | `const_decl` | 编译期常量；类型标注可省略 |
| `let x: T = 值` | `let_stmt` | 局部变量，必须初始化 |
| `fn f(a: T, inout b: U) -> R { }` | `fn_decl` | `in` 只读引用、`inout` 可变引用；禁止递归 |
| `periph p: Kind(参数) on 目标 { 通道/设置 }` | `periph_decl` | `Kind` 来自芯片包/板级包；`on` 可省略（见 §7.2） |
| `pin p = Kind` | `pin_decl` | **仅板级包**：声明自由引脚能力 |
| `import "vendor/pkg" as alias` | `import_decl` | 包导入；别名可省略 |
| `import "./driver/x.zl" as alias` | `import_decl` | 包内路径导入：相对导入方文件，扩展名可省，不得越出包边界（07 §5） |
| `every 100ms [hard\|queue(n)\|budget 200us] { }` | `task_decl` | 周期任务 |
| `after 500ms { }` | `task_decl` | 一次性延时任务 |
| `interrupt NAME priority N { }` | `interrupt_decl` | `priority` 必填 |
| `on 事件 { }` | `event_decl` | 编译期绑定；含 `stall(...)` 形式 |
| `test "名称" { }` | `test_decl` | `assert` 仅在此作用域；**已可用 `zl test` 运行**（宿主档真跑，逐条打印名称，断言失败即非零退出）。`bind` / `step` 设备替身**已实现**（2026-11-02：`FakeGpio`/`FakeAnalog`/`FakeUart`/`FakeI2c`/`FakeSpi`/`FakeCan` ＋ `step(dt)`；`bind` 含**跨包**形式 `bind board.led1 = FakeGpio()`；`crates/zl/tests/fake_devices.rs` **18 条** ＋ `fake_can.rs` **5 条** e2e；见 [社区包标准 §8](/packages/standard)）。**`state.<字段>` 可直接读写**（S7 已收口 2026-11-07：标量/嵌套字段/数组元素；`test` 块按普通函数降级 ⇒ 与生产代码同一套 `state` 规则，`E2001`/`E3001` 等诊断不变；验收 `crates/zl/tests/test_state.rs`） |
| `for i in 0u16..8u16 { }` | `for_stmt` | **受限 for**：只支持整数**半开**区间 [起点, 终点)；MIR 里脱糖成 `while`，两个后端都支持。`for` / `in` 是上下文关键字（别处可作标识符） |

**可见性**：`pub` 前缀统一用于两种含义 —— ① 对本包之外可见；② 板级包向应用**导出**绑定能力。
> 变更记录：早期文档写作 `pub periph` / `pub pin`，现统一为 `pub periph` / `pub pin`，
> 以减少一个关键字（简单优先）。板级包的时钟等配置写为 `pub const clock: ClockConfig = { ... }`。

## 5. 语句与表达式

**语句**：`let` / `bind` / 赋值 / `assert` / `panic` / `critical { }` / `while` / `for i in 起点..终点 { }`（受限 for，整数半开区间）/ `loop` / `break` / `continue` / 表达式语句。（`break` / `continue` 只能出现在循环体内，否则报 `E2001`）
**表达式**：字面量、`ref`、`(...)`、`if` / `match`、块、数组字面量，以及后缀、一元、二元运算。

- **一切皆表达式**：`if` 与 `match` 有值，因此不需要三元运算符。
- **块的值** = 块内最后一条表达式语句的值；无则为 `()`。
- **赋值不是表达式**（`a = b = c` → `E1006`）。
- 实参支持具名形式：`Pwm(hz = 1_000)`、`bus.send(id = 0x123, data = [1, 2, 3])`；
  传给 `inout` 形参的实参必须显式写标记：`console.take_line(inout state.line)`。

## 6. 完整示例

```zl
// 应用：src/sensor.zl
import "st/stm32f103c8t6" as chip
import "zhul/bluepill"  as board

type Phase   = Red | Green | Yellow
type Reading = Lux(u16) | NoData

state StreetLight = {
  phase: Phase = Red
  lux: u16 = 0
  presses: u16 = 0
  line: u8[80] = 0
} invariant phase != Green or lux >= 30

const THRESHOLD: u16 = 30

periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1
periph lamp: Pwm(hz = 1_000) on board.pwm1
periph console: Uart(baud = 115_200, parity = None) on board.usart1 {
  rx: Ring(512)
  tx: Queue(256)
  rx_overflow = "drop_oldest"
}

fn decide(lux: u16) -> Phase {
  if lux < THRESHOLD { Yellow } else { Red }
}

every 100ms {
  state.lux = match sun.read() {
    Lux(v) => v
    NoData => state.lux
  }
  state.phase = decide(state.lux)
  led.set(state.phase == Green)
  lamp.set(if state.phase == Green { 100 } else { 0 })
}

on console.rx_line(max = 80) {
  let n = console.take_line(inout state.line)
  assert n <= 80
}

on stall(state.phase, 5s) { state.phase = Red }

interrupt EXTI0 priority 2 {
  critical {
    state.presses = state.presses +% 1
  }
}

test "夜间自动开灯" {
  bind led = FakeGpio()
  bind sun = FakeAnalog(series = [120, 25, 5])
  step(10ms)
  assert led.last_write() == true
}
```

板级包（`packages/board/zhul/bluepill/src/lib.zl`）——`pub` 导出外设（**生产代码里可直接驱动**；`test` 里可 `bind` 替身），`pin` 声明自由引脚：

```zl
pub periph led1: Gpio.Output      on chip.pc13
pub pin    pa5  = Gpio.Output
pub const  clock: ClockConfig = ClockConfig(source = "hse", hz = 8_000_000, pll = 9)
```

**`pub periph` 的事件导出（task-172，新增语义，已实现于 HIR/MIR/C 宿主档）**：导出包用
`pub periph <名>: <族>(…) on <引脚>` 导出的句柄，依赖包**除了能直接驱动**（`board.led1.high()`）
外，还可以给它挂**事件处理器**：`on <别名>.<外设>.<事件> { … }`（如 `on board.led.edge`）。
规则（HIR 强校验，均 `E2001` 点名）：

- **只有 `pub periph` 才导出事件**：普通 `periph` 不导出（下游写 `on board.x.edge` ⇒ E2001，
  文案指出需要 `pub periph`）；
- **事件名必须是该外设族 `events` 闭集的成员**（`spec/stdlib.md §4`）；没有事件的族不能挂
  处理器（错误里列出可用事件）——导出的是"句柄 + 绑定 + 配置 + 事件表"，不是任意新硬件能力；
- 每个 `(别名, 外设, 事件)` 只允许**一个**处理器（与单包规则一致）；
- 目标最多三段（`别名.外设.事件`）；两段是本模块 `外设.事件`；
- 后端：C 后端按 **main 上下文轮询** 真跑（宿主档可 `bind … = FakeGpio()` + `step(ms)` 真触发）；
  AVR/8051 对事件处理器整类点名的既有护栏不变（跨包不额外放行）。**真板未验证 ✗**。

## 7. 歧义消解规则

### 7.1 别名 vs 单变体联合

`type A = B` 中 `B` 是裸标识符、无 `|` 也无载荷 → **类型别名**（引用类型 `B`）；
出现 `|` 或载荷 `B(T)` → **联合类型**。因此单变体枚举无法直接书写，应写成带载荷的形式或避免使用。

### 7.2 `on 目标` 的三种形态

`periph p: Kind on X` 的 `X` 可以是：

1. 板级包**已绑定的实例**（`on board.led1`）—— 类型必须与 `Kind` 一致；
2. 板级包**自由引脚能力**（`on board.pa6`）—— 由本声明实例化 `Kind`；
3. 芯片包**裸引脚**（`on chip.pc13`）—— 仅供板级包或高级用法；
4. **双引脚种类的元组**（`on (chip.gpio4, chip.gpio5)`）—— 只对 `pins == 2` 的种类
   （如 `PwmPair`）合法，与体内 `pin_b = chip.gpio5` **等价**（产物逐字节相同）；
   同一 `periph` 两者都写 ⇒ `E2001`，单脚种类写元组 ⇒ `E2001`，元组缺第二根 ⇒ `E1000`。

前三种形态文法相同，区别由类型检查处理（`E9010` / `E9011`）；第 4 种是**语法糖**，
HIR 把第二根脚落到与 `pin_b` 同一份 `pair_pins`。

### 7.3 记录值用构造式，不引入记录字面量

记录值一律写成**构造式** `Type(field = value, ...)`（与 `Pwm(hz = 1_000)` 同形），
**不提供**记录字面量 `{ field = value }`。理由：块表达式也是 `{ ... }`，
`{ x = 1 }` 会被读成"记录"还是"含一条赋值语句的块"无法在语法层区分 —— 与其加特例，
不如少一个构造（简单优先）。块的用途保持不变：函数体、任务体、`match` 分支体、`if` 分支。

### 7.4 其他

| 情形 | 规则 |
| --- | --- |
| `not` 与比较 | `not` 低于比较：`not a == b` ≡ `not (a == b)` |
| 比较链 | 非结合，`a < b < c` → `E1000` |
| 换行 | 换行即语句结束；括号内或行尾运算符处续行 |
| `stall` 与同名外设 | `stall(...)` 是保留形态；名为 `stall` 的外设事件写作 `mystall.frame` 形式仍合法（`stall` 不是保留字） |
| 双引号字符串 | 唯一字符串形式；不用单引号，避免与字符字面量混淆 |

## 8. 合法 / 非法对照（语言守卫用例来源）

| # | 合法 | 非法 | 码 |
| --- | --- | --- | --- |
| 1 | `100ms` | `100 ms` | `E1000` |
| 2 | `1_000`、`0xFFu32` | `_1000`、`1000_`、`1__0` | `E1002` |
| 3 | `1s` | `1apple` | `E1003` |
| 4 | `let x: u8 = 200` | `let x: u8 = 300` | `E4001` |
| 5 | `let y: u16 = 5`（有标注） | `let z = 5`（无标注无后缀） | `E1004` |
| 6 | `let c = (a == b)` | `let c = (a = b)` | `E1006` |
| 7 | `match p { Red => 1, Green => 2, Yellow => 3 }` | 漏掉 `Yellow` | `E3007` |
| 8 | `state S = { p: Phase = Red }` | `state S = { p: Phase }`（无初始值） | `E3020` |
| 9 | `not a == b` | `a < b < c` | `E1000` |
| 10 | `"AT\r\n"` | `"AT\q"` | `E1005` |
| 11 | `/* a /* b */ c */` | `/* a /* b */` | `E1001` |
| 12 | `every 1ms { }` | `every 100us { }`（tick 1 kHz，偏差 > 5%） | `E5012` |
| 13 | `every 10ms { }` | 周期不是 tick 整数倍（如 tick 10 kHz 时的 `every 3ms`）| `W5010`（偏差 > 5% 时 `E5012`）。注：**当前不可达**：tick 固定 1 kHz（`zl_systick_init(1000u)`），任何整数毫秒周期都是 tick 的整数倍 —— 这两条码要等 tick 频率可配置之后才会有实际触发路径（实测：`every 7ms` 现在不产生任何诊断） |
| 14 | `periph d: Pwm on board.pwm1` | `board.pa0 = true`（非输出能力） | `E9010` |
| 15 | `87.5`、`1.0e-3` | `1.`、`.5`（小数点两侧必须都有数字） | `E1000` |

上表每行都将成为语言守卫（`spec` 一致性套件）中的一个用例对。

## 9. 与设计文档的对应

| 本文件章节 | 设计文档 |
| --- | --- |
| §1 词法 | [`../docs/03-语法与类型系统.md`](../docs/03-语法与类型系统.md)§2 |
| §3 优先级 | 同上 §5 |
| §4 声明 | 同上 §4、[`05-外设与协议.md`](../docs/05-外设与协议.md)§2/§4、[`07-包与构建系统.md`](../docs/07-包与构建系统.md)§4 |
| §5 语句与表达式 | [`../docs/03-语法与类型系统.md`](../docs/03-语法与类型系统.md)§5、[`04-语义规范.md`](../docs/04-语义规范.md)§9 |
| §7 歧义消解 | 本文件（语法层决定） |
| §8 合法性 | [`../docs/08-诊断接口与编辑器.md`](../docs/08-诊断接口与编辑器.md)§1.6 |
