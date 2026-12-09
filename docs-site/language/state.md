---
title: 状态与状态机
description: state 单例、初值、布局，以及用联合 + match 表达状态机
---

# 状态与状态机

<!-- capabilities:page-status -->

::: info 本页能力状态（由脚本实测生成）
下面这些能力都出现在本页。状态来自 [能力矩阵](/reference/capabilities)，每一行都有对应的编译/构建断言，不是手写的。

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| 无载荷联合 + 穷尽 match | ✅ | ✅ | 状态机的主力写法；声明序即判别值 |
| state 单例：字段读写与初值 | ✅ | ✅ | 只能在根模块声明；初值必须是编译期常量；真机档布局到 RAM |
| 数组字面量初值（`= [1u16, 2u16]`） | ✅ | ✅ | `buf: u16[3] = [1u16, 2u16, 3u16]`。两个后端都支持：自研后端按**元素步长**（对齐后的元素大小）逐个写进 RAM 镜像的 `.data`。步长只算一处、初值与下标寻址共用，免得两边各算一次而漂移 |
| `state` 单例：第二个声明报 E2002 | ✅ | ✅ | 整个程序只能有一个 `state`（名字不同也不行）；字段必须合并进去 |
| 访问未声明的 `state`：报 E2001（并说明） | ✅ | ✅ | 以前完全不报，一路漏到后端变成「C 编译失败：zl_state 未声明」 |
| `state` 字段名写错：报 E2001 并列出可用字段 | ✅ | ✅ | 字段清单来自 `state` 声明，避免用户来回猜 |
:::

<!-- capabilities:page-status:end -->


## 为什么要有 `state`

裸机程序里"跨调度周期保留的数据"是程序的主干：它决定 RAM 占用、决定并发访问点、
决定掉电重启后从哪继续。zhul把这部分**显式声明成单例**，而不是散落的全局变量：

```zl
import "zhul/bluepill" as board

periph led: Gpio.Output(active_low = true) on board.led1

state S = {
  lit:   bool = false
  ticks: u16  = 0
}

every 500ms {
  state.ticks = state.ticks +% 1
  state.lit = not state.lit
  led.set(state.lit)
}
```

| 规则 | 说明 |
| --- | --- |
| 数量 | **一个程序一个 `state`**，只能在根模块声明（别处写报 `E2004`） |
| 访问 | 一律写 `state.字段`（不会被局部变量遮蔽） |
| 初值 | 每个字段都要给编译期常量初值（数组/记录可用字面量或构造式） |
| 存放 | 裸机上放在 RAM 的静态区，地址在构建后可查（`nm app.elf`） |
| 并发 | 被中断与主循环同时访问时用 `critical { }` 保护 |

## 初值

```zl
type Phase = Red | Green | Blue
type Point = { x: i16, y: i16 }

state S = {
  count:  u16 = 0                                    // 标量
  buf:    u8[16] = 0                                 // 数组：初值 0 表示整体清零
  origin: Point = Point(x = 0i16, y = 0i16)          // 记录构造式
  phase:  Phase = Red                                // 联合变体
}
```

初值必须是**编译期常量**：真机档里这些值会随镜像一起放进 Flash 的初值段，
复位时由启动代码搬运到 RAM。

::: warning 数组的"字面量初值"还不支持
`buf: u16[4] = [1u16, 2u16, 3u16, 4u16]` 这种写法**两个后端都会拒绝**（`E8002`）。
数组的初值只能写 `= 0`（整体清零）；需要非零初值时在初始化函数里逐个赋值：

```zl
state S = { lut: u16[4] = 0 }

fn init_lut() {
  state.lut[0] = 10u16
  state.lut[1] = 20u16
  state.lut[2] = 30u16
  state.lut[3] = 40u16
}
```

状态见[能力矩阵](/reference/capabilities)。
:::

::: tip 上电初始化写在哪
"必须按顺序做一次的硬件初始化"（时钟、外设寄存器）属于**芯片包/板级包**的职责；
业务代码只写初值与后续逻辑。这样换板子时初始化不会漏。
:::

## 状态机：联合 + 穷尽 `match`

这是zhul推荐的表达方式——**用类型保证不漏状态**：

```zl
type Phase = Idle | Heating | Cooling

state S = {
  phase:  Phase = Idle
  temp:   i16 = 20i16
  target: i16 = 60i16
}

fn advance(temp: i16, target: i16, p: Phase) -> Phase {
  match p {
    Idle => if temp < target - 5i16 { Heating } else { Idle }
    Heating => if temp >= target { Cooling } else { Heating }
    Cooling => if temp <= target - 5i16 { Heating } else { Idle }
  }
}

every 100ms {
  state.phase = advance(state.temp, state.target, state.phase)
}
```

好处：

- 新增状态（比如 `Fault`）时，**所有 `match` 都会报 `E3007`**，逼你把每个地方补全；
- 状态转移是一个纯函数（`advance`），可以在宿主档里穷举测试；
- 状态值本身没有魔法数字（`Red` 比 `0` 好读，且不依赖具体判别值）。

::: warning 别用内建函数名当函数名
`step`、`min`、`max`、`clamp`、`abs`、`now` 等是**内建函数名**（保留），
自定义 `fn step(…)` 会报 `E2002 重复定义`。换个名字即可（上面的例子用 `advance`）。
:::

## 带数据的状态

状态机常常要"携带"数据。用带载荷的联合：

```zl
type Link = Up(u32) | Down(u16) | Never

state S = {
  link: Link = Never
  last_ms: u32 = 0
}

fn handle(l: Link) -> u16 {
  match l {
    Up(speed) => (speed / 100u32) as u16
    Down(code) => code
    Never => 0u16
  }
}
```

::: warning 后端差异
`--backend zl`（自研后端）目前只支持**无载荷变体**的 `match`；
带载荷的绑定会报 `E8002`，此时请用 `clang` 后端。
:::

## 状态的布局与资源

| 关注点 | 怎么看 |
| --- | --- |
| 静态占用 | 真机档资源报告的 `RAM 静态` 一行 |
| 每个字段多大 | 类型大小 × 字段数；数组是 `元素大小 × 长度` |
| 实际地址 | `nm app.elf` 看 `zl_state` 符号；生成的 C 里是 `static struct { … } zl_state` |
| 是否会被并发改 | 搜索 `critical { }` 与 `interrupt` 块；跨上下文写必须保护 |

::: tip 状态要"小"
RAM 只有 20KB（本芯片）。把"能算出来的"留成局部变量，
把"必须记住的"才放进 `state` —— 状态越大，并发保护面越大，掉电不变量越难维持。
:::

## 相关

- [类型系统](/language/types)
- [中断、周期任务与并发](/language/concurrency)
- [语义规范：状态与并发](/reference/language-semantics)
