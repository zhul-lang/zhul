---
title: 语句与控制流
description: let、赋值、if、while、loop、match、assert 与 panic
---

# 语句与控制流

<!-- capabilities:page-status -->

::: info 本页能力状态（由脚本实测生成）
下面这些能力都出现在本页。状态来自 [能力矩阵](/reference/capabilities)，每一行都有对应的编译/构建断言，不是手写的。

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| match 漏分支：报 E3007 | ✅ | ✅ | 穷尽性由编译器保证——新增状态时所有漏掉的地方都会报错 |
| `while` 条件循环 | ✅ | ✅ | 循环体里的赋值目标是状态字段或局部变量 |
| `loop` 无条件循环 | ✅ | ✅ | 没有 break / return，因此是永不退出的循环，只能放在不返回的函数/任务末尾 |
| 受限 `for`（`for i in 起点..终点`，整数半开区间） | ✅ | ✅ | 只支持整数**半开**区间 [起点, 终点)；MIR 里脱糖成 `while`，所以两个后端自动都支持。`for` / `in` 是**上下文关键字**（只有 `for IDENT in` 这个形状才当语句，别处仍可作标识符），保留字总数因此仍是 29（规范要求「新增必须替换而不是追加」）。循环变量是普通局部：体里可以改它（与 C 的 for 一致），但不能在体里重新声明（`E2002`） |
| `break` / `continue` | ✅ | ✅ | 两个后端都支持。`for` + `continue` 的语义要特别对待：**递增步必须照跑** —— 所以 `for` 没有脱糖成 `while`（`while` 没有递增的概念，`continue` 跳到循环顶会跳过递增 → 死循环）；C 后端直接用 C 的 `for`，自研后端用显式标签把 `continue` 指向递增步。`break` / `continue` 是**上下文关键字**（保留字仍是 29）。循环外写它们报 `E2001` |
| `assert`（调试档断言） | ✅ | ✅ | 两个后端都支持：宿主档 `ZL_ASSERT`（失败即 panic、非零退出），自研后端走 `eval_cond` + 条件分支跳陷阱（所以比较表达式也能用） |
| `panic "消息"`（显式停机） | ✅ | ◐ | 宿主档 `zl_panic("…")` 打消息并非零退出；自研后端**跳陷阱但不输出消息**（它没有运行时串口）——消息仍在编译产物里 |
| `match` 分支体写成块（`A => { state.n = 1u16 }`） | ✅ | ✅ | 块分支体两个后端都能用了。真因不在 MIR 而在**定型**：HIR 有条路径不给分支体里的字面量记录类型，MIR 于是拿不到类型、报「字面量」。修法是让 MIR 的 `literal()` 多一条兜底 —— **用字面量自己的后缀**（`1u16`）定型。后缀本来就是权威信息，不该反过来求 HIR |
| `match` 块分支体里的类型检查 | ✅ | ✅ | 块分支体里的类型错误在 `zl check` 就会报，且**指向那个字面量**。真因：HIR 的 `stmt_ty` **没有 `K::Block` 分支** —— 块里的语句一句都没被定型，于是 `A => { state.n = true }` 报「无问题」，只有 `build` 会以「字面量」这种绕的原因失败。顺带修正：赋值**不是表达式**，语句类型恒为 `Void` —— 以前 `return rt`，导致"以赋值结尾的块"被当成有值、各分支体类型不一致，报错位置与措辞都会指错地方 |
:::

<!-- capabilities:page-status:end -->


## `break` / `continue`

跳出与跳过，只允许出现在循环体内（否则报 `E2001`）：

```zl
for i in 0u16..10u16 {
  if state.buf[i] == 0u8 { break }      // 跳出整个循环
  if state.buf[i] == 0xFFu8 { continue } // 跳到下一次迭代
  state.sum = state.sum +% state.buf[i]
}
```

- 两者都是**上下文关键字**：别处仍可作标识符（保留字总数仍是 29）；
- `break` 只跳出**最近一层**循环；
- `for` 里 `continue` **仍会执行递增步**（不会死循环）—— 这也是 `for` 没有实现成 `while` 语法糖的原因。


## 受限 `for`

只支持**整数半开区间** —— 不引入迭代器协议，也就不需要泛型与动态分派：

```zl
for i in 0u16..8u16 {
  state.buf[i] = i
}
```

- 区间是 **[起点, 终点)**：`0..0` 一次都不执行；
- `for` / `in` 是**上下文关键字**：只有 `for IDENT in` 这个形状才当语句，别处仍能用作标识符；
- 循环变量是**普通局部**：体里可以改它（与 C 的 `for` 一致），但不能在体里重新声明同名（`E2002`）；
- 它是语法糖：MIR 里脱糖成 `while`，所以 clang 与自研 zl 后端**都支持**，语义只有一处定义。

## 语句一览

| 语句 | 写法 | 说明 |
| --- | --- | --- |
| 绑定 | `let x: T = 表达式` | 局部**不可变**绑定；作用域是所在块 |
| 赋值 | `state.f = 表达式`、`local = 表达式`、`buf[i] = 表达式` | 目标必须是状态字段、局部变量或数组元素 |
| 表达式语句 | `led.set(true)` | 求值后丢弃结果（类型必须是 `()`） |
| 条件 | `if 条件 { … } else { … }` | 也是表达式 |
| 条件循环 | `while 条件 { … }` | |
| 无条件循环 | `loop { … }` | 永不退出（没有 `break`/`return`） |
| 匹配 | `match 表达式 { 模式 => … }` | 穷尽性由编译器保证 |
| 临界区 | `critical { … }` | 关中断执行，退出后恢复 |
| 断言 | `assert 条件` | 调试档生效；失败进入故障处理 |
| 故障 | `panic "消息"` | 打印消息后停机 |
| 返回 | **函数体最后一个表达式**（没有 `return` 语句） | |

块 `{ … }` 本身是表达式；块内最后一个表达式若不跟分号，就是块的值。

## `if` / `else`

```zl
fn classify(lux: u16) -> u16 {
  if lux < 100 {
    0u16
  } else if lux < 500 {
    1u16
  } else {
    2u16
  }
}
```

`else if` 链是语法糖，缩进无关，花括号必写（不再有"悬挂 else"问题）。

## `while`

```zl
state S = { total: u16 = 0 }

fn sum_to(n: u16) -> u16 {
  let i: u16 = 1
  let acc: u16 = 0
  while i <= n {
    acc = acc +% i
    i = i +% 1
  }
  state.total = acc
  acc
}
```

::: warning 没有 `break` / `continue` / `for` / `return`
当前实现不支持循环跳转语句，没有 `for` 语法，**也没有 `return` 语句**：
函数的返回值就是**函数体最后一个表达式的值**。
循环里要"提前结束"请用标志位（下例），或把循环拆成带条件的 `while`：

```zl
fn find_first(limit: u16, target: u16) -> u16 {
  let i: u16 = 0
  let found: u16 = 0xFFFFu16
  let done: bool = false
  while i < limit and not done {
    if i == target {
      found = i
      done = true
    }
    i = i +% 1
  }
  found
}
```
:::

## `loop`

```zl
state S = { ticks: u16 = 0 }

fn main_forever() {
  loop {
    state.ticks = state.ticks +% 1
  }
}
```

`loop` 没有条件、也没有 `break`：它是一个**永不退出的循环**，
只能放在"本来就不返回"的函数或任务的最后一步。
需要条件退出就用 `while`（见上）。

## `match`

```zl
type Phase   = Red | Green | Yellow
type Reading = Lux(u16) | NoData

state S = {
  phase: Phase = Green
  last: u16 = 0
}

fn next(p: Phase) -> Phase {
  match p {
    Red => Green
    Green => Yellow
    Yellow => Red
  }
}

fn code() -> u16 {
  match state.phase {
    Red => 1u16
    Green => 2u16
    Yellow => 3u16
  }
}

fn payload(r: Reading) -> u16 {
  match r {
    Lux(v) => v
    NoData => 0u16
  }
}
```

| 规则 | 说明 |
| --- | --- |
| 穷尽性 | 漏掉任一变体 → `E3007` |
| 绑定 | `Lux(v) => …` 把载荷绑定到局部名 `v`（仅该分支可见） |
| 判别值 | 声明序即判别值（`Red`=0、`Green`=1…），不要依赖具体数值，用名字 |
| 位置 | 可作语句，也可作表达式（`state.last = match … { … }`） |

## 断言与故障

```zl
state S = { len: u16 = 0, buf: u8[16] = 0 }

fn push(v: u8) {
  assert state.len < 16
  state.buf[state.len] = v
  state.len = state.len +% 1
}

fn unreachable_branch() {
  panic "状态机进入非法分支"
}
```

| 写法 | 语义 |
| --- | --- |
| `assert 条件` | 调试档：失败 → 打印位置与消息 → 停机（`zl_panic`）；发布档：按规范编译掉 |
| `panic "消息"` | 一定生效：打印消息 → 停机 |
| 溢出（普通档） | 调试档失败 → 进入同一故障路径 |

::: tip 断言写在哪
把"绝不变量"的不变量写成 `assert`：数组长度、状态机不变量、协议字段范围。
它们在开发期替你抓错，在发布档不占 Flash —— 比注释可靠。
:::

## 临界区

```zl
state S = { count: u16 = 0 }

// 中断声明要写明**事件**（这里是 EXTI0）与优先级
interrupt EXTI0 priority 2 {
  critical {
    state.count = state.count +% 1   // 与主循环互斥
  }
}

every 100ms {
  critical {
    state.count = state.count +% 1
  }
}
```

`critical` 进出会关/开中断（由运行时保证嵌套计数正确），用于保护**跨上下文共享**的状态。

## 相关

- [表达式与运算符](/language/expressions)
- [中断、周期任务与并发](/language/concurrency)
- [语义规范原文](/reference/language-semantics)
