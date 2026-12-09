---
title: 表达式与运算符
description: 四档溢出、位运算、比较、内置函数与求值顺序
---

# 表达式与运算符

<!-- capabilities:page-status -->

::: info 本页能力状态（由脚本实测生成）
下面这些能力都出现在本页。状态来自 [能力矩阵](/reference/capabilities)，每一行都有对应的编译/构建断言，不是手写的。

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| `if` 是表达式（有值） | ✅ | ✅ | 两分支类型必须一致；可直接赋给变量或作为返回值 |
| 位运算与移位 | ✅ | ✅ | `and` / `or` / `xor` 按操作数类型分派：bool 走逻辑，整数走逐位；有符号右移是算术右移 |
| 比较与逻辑运算（`>` `!=` / `and` `or` `not`） | ✅ | ✅ | `and`/`or`/`not` 对布尔是逻辑运算；`and`/`or`/`xor` 对整数是逐位运算 |
:::

<!-- capabilities:page-status:end -->


## 一句话概括

zhul没有"隐式的东西"：**溢出必须显式选档**、**宽度必须显式转换**、**记录只能用构造式**。
完整清单见 [运算符速查](/language/operators)（生成页）。

## 溢出四档

同一个加法有四种写法，语义**不依赖编译开关**：

```zl
fn ticks_after(n: u16) -> u16 {
  n +% 1        // 总是环绕（计数器常用）
}

fn bright_after(v: u8) -> u8 {
  v +| 10        // 饱和到类型上下界（亮度常用）
}

fn count_checked(v: u16) -> u16 {
  v +? 1         // 溢出即故障（发布档也检查）
}

fn plain(a: u16, b: u16) -> u16 {
  a + b          // 调试档溢出进故障处理；发布档环绕
}
```

| 写法 | 调试档 | 发布档 | 典型场景 |
| --- | --- | --- | --- |
| `+` | 溢出 → 故障 | 环绕 | 默认：开发期尽早暴露 |
| `+%` | 环绕 | 环绕 | 计数器、CRC、协议字段 |
| `+\|` | 饱和 | 饱和 | 亮度、占空比等物理量 |
| `+?` | 溢出 → 故障 | 溢出 → 故障 | 明确"溢出就是 bug"的地方 |

`-` `*` 同样有四档：`-%` `-|` `-?`、`*%` `*|` `*?`。

::: tip 为什么不用编译器开关
`-fwrapv` 这类开关是**全局**的，而"这个加法该不该回绕"是**每个表达式**的局部决定。
把它写进语法，读代码的人不用去翻构建配置就知道这里的行为。
:::

## 算术与位运算

```zl
fn mix(a: u16, b: u16) -> u16 {
  let q: u16 = a / b        // 整除
  let r: u16 = a % b        // 取余
  let s: u16 = q << 2       // 左移
  let t: u16 = s >> 1       // 右移（有符号类型是算术右移）
  let m: u16 = t and 0x0Fu16 // 逐位与
  let n: u16 = m or 0x10u16  // 逐位或
  let p: u16 = n xor 0x03u16 // 逐位异或
  p + r
}
```

::: warning `and` / `or` / `xor` 的两种含义
`bool` 操作数是**逻辑**运算，整数操作数是**逐位**运算。
这不是重载魔法，而是同一关键字按类型分派，规范里写明了两套语义。
:::

## 比较与逻辑

```zl
fn dark(lux: u16) -> bool {
  lux < 100
}

fn ready(lux: u16, ok: bool) -> bool {
  ok and dark(lux)         // 逻辑与
}

fn either(a: bool, b: bool) -> bool {
  a or b                   // 逻辑或
}

fn blocked(ready_flag: bool) -> bool {
  not ready_flag           // 逻辑非
}
```

比较结果类型是 `bool`；比较不做链式（`a < b < c` 不合法）。

## `if` 是表达式

```zl
fn bright_of(phase_ok: bool, v: u8) -> u8 {
  if phase_ok { v } else { 0u8 }
}

fn clamp_high(v: u16, limit: u16) -> u16 {
  if v > limit { limit } else { v }
}
```

`if` 的两个分支类型必须一致；不写 `else` 时整体类型是 `()`（只作语句用）。

## `match` 是表达式

```zl
type Reading = Lux(u16) | NoData

state S = { last: u16 = 0 }

fn value_of(r: Reading) -> u16 {
  match r {
    Lux(v) => v
    NoData => 0u16
  }
}

fn keep_last(r: Reading) -> u16 {
  state.last = match r {
    Lux(v) => v
    NoData => state.last
  }
  state.last
}
```

::: info 自研后端的限制
`--backend zl` 目前只支持**无载荷变体**的 `match`；`Lux(v) => v` 这类绑定会报 `E8002`。
`clang` 后端两种都支持。见 [后端覆盖范围](/toolchain/backends#自研后端-zl-arm-的覆盖范围)。
:::

## 内置函数

内建函数无需 `import`，且内联到类型化辅助（无调用开销）：

```zl
fn scale(raw: u16) -> u16 {
  let bounded: u16 = clamp(raw, 0u16, 4095u16)
  let big: u16 = max(bounded, 100u16)
  let small: u16 = min(big, 3000u16)
  small
}

fn magnitude(v: i16) -> u16 {
  abs(v)          // 注意：返回**无符号**同宽度类型
}
```

完整清单与参数见 [内建函数](/stdlib/)。

## 记录与数组的访问

```zl
type Point = { x: i16, y: i16 }

state S = {
  p: Point = Point(x = 1i16, y = 2i16)
  buf: u16[4] = 0
}

fn move_and_read(dx: i16, i: u16) -> i16 {
  state.p.x = state.p.x + dx     // 字段赋值
  state.buf[0] = 7u16            // 常量下标（编译期查越界）
  let v: u16 = state.buf[i]      // 动态下标（运行期查越界）
  state.p.x + state.p.y + (v as i16)
}
```

| 情况 | 检查时机 |
| --- | --- |
| 常量下标越界 | **编译期**：`E4002` |
| 动态下标越界 | **运行期**：进入故障处理（不静默访问） |
| 字段不存在 | 编译期：`E2001`（并列出该记录有哪些字段） |
| 记录类型不匹配 | 编译期：`E3001`（名义类型，字段相同也不兼容） |

## 求值顺序与短路

| 构造 | 求值顺序 |
| --- | --- |
| 二元运算符 | 左 → 右（同优先级左结合） |
| 函数实参 | **从左到右**求值，全部求值完再传参 |
| `and` / `or` | 整数：按位；`bool`：不求值右侧即可判定时**短路** |
| `if` / `match` | 只求值被选中的分支 |

括号 `()` 可显式改变顺序；`as` 的优先级高于二元运算符，但为了可读性建议加括号：
`(raw as u32) * 3300u32 / 4095u32`。

## 相关

- [运算符速查](/language/operators)（生成）
- [类型系统](/language/types)
- [标准库：内建函数](/stdlib/)
