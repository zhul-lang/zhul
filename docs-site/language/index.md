---
title: 语言是什么样子的
description: 用一段完整程序建立整体印象，并对照 C 看差异
---

# 语言是什么样子的

## 一段完整程序

这是一个能跑的真实示例（[`examples/street-light`](/guide/examples#street-light) 的简化版）：
读光照、按阈值决定亮灭、用 PWM 输出亮度。

```zl
import "zhul/bluepill" as board

// ① 类型：联合（枚举）+ 记录
type Phase   = Red | Green | Yellow
type Reading = Lux(u16) | NoData

// ② 外设：声明"是什么"与"接哪里"，引脚由板级包给出
periph led:  Gpio.Output(active_low = true) on board.led1
periph lamp: Pwm(hz = 1000) on board.pwm1
periph sun:  AnalogIn on board.ldr1

// ③ 状态：跨调度周期保留的数据（裸机上就是静态 RAM）
state S = {
  phase:  Phase = Red
  lux:    u16 = 0
  bright: u8 = 0
}

// ④ 函数：纯逻辑与判定
fn decide(lux: u16) -> Phase {
  if lux < 100 {
    Red
  } else if lux < 500 {
  Yellow
  } else {
    Green
  }
}

// ⑤ 周期任务：调度与副作用
every 100ms {
  state.lux = match sun.read() {
    Lux(v) => v
    NoData => state.lux
  }
  state.phase = decide(state.lux)
  state.bright = if state.phase == Green { 100u8 } else { 0u8 }
  led.set(state.phase == Green)
  lamp.set(state.bright)
}
```

这段代码里有几个"和 C 不一样"的地方，值得先记住：

| 现象 | 说明 |
| --- | --- |
| `type Phase = Red \| Green \| Yellow` | 联合类型（枚举），`match` 必须**穷尽**，漏分支是编译错误 |
| `periph … on board.led1` | 外设与引脚的绑定写在声明处；引脚名来自板级包，**接错是编译期错误** |
| `state S = { … }` | 状态是显式声明的单例，裸机上静态分配；没有隐式全局变量 |
| `every 100ms { … }` | 调度是语言的一部分，不是运行时库的选择 |
| `match … { Lux(v) => v }` | 带载荷变体的模式匹配与绑定 |
| `state.bright = if … { 100 } else { 0 }` | `if` 是**表达式**，有值 |
| `decide(lux)` 返回 `Phase` | 返回值是联合，调用方 `match` 处理所有情况 |

## 与 C 的对照

| 你熟悉的写法 | zhul写法 | 为什么 |
| --- | --- | --- |
| `#define LED_PIN 13` + `HAL_GPIO_WritePin(...)` | `periph led: Gpio.Output on board.led1` + `led.set(true)` | 引脚是**包**里的数据，不是散落的宏 |
| `volatile uint16_t lux;` | `state S = { lux: u16 = 0 }` | 状态集中声明，可静态分析布局 |
| `switch (phase) { case … }` | `match state.phase { … }` | 穷尽性由编译器保证 |
| `if (a > b) x = a; else x = b;` | `let x: u16 = if a > b { a } else { b }` | `if` 有值，少写临时变量 |
| `while (1) { … }` | `every 100ms { … }` | 调度意图显式化 |
| `ISR(TIM2_vect) { … }` | `interrupt TIM2 priority 2 { … }` | 中断必须**点名事件**（`EXTI0`/`TIM2`…），优先级是声明的一部分 |
| `uint8_t buf[16];` | `state S = { buf: u8[16] = 0 }` | 数组是类型的一部分，带越界检查 |
| `(uint32_t)w` | `w as u32` | 显式转换，没有隐式提升 |
| `(a + b)`（可能溢出） | `a +? b` / `a +% b` / `a +\| b` | 溢出行为**必须显式选择** |

::: tip 这张表只讲"怎么写"，不讲"现在能不能用"
每个写法的**真实状态**（含未实现的子能力）见本节后面的
[语言的边界](#语言的边界当前实现状态)，那里是从 `spec/capabilities.json` 生成的，
每行都有编译断言。
:::

## 设计取向（为什么长这样）

1. **引脚与芯片事实属于包，不属于业务代码**。业务代码里出现的 `board.led1`
   是一个**名字**；换板子改包，逻辑不动。
2. **能静态发现的问题不留给运行期**。引脚能力不符（`E9010`）、引脚冲突（`E9011`）、
   `match` 漏分支（`E3007`）、溢出（调试档）、越界（编译期常量下标）——都在构建期拦。
3. **不确定性要显式**。溢出有四档写法；时间用 `Duration` 字面量（`100ms`）；
   并发用 `interrupt` / `critical` 表达，而不是靠注释约定。
4. **未实现的东西要报错，不要静默**。后端不支持某构造时报 `E8002` 并**点名缺什么**，
   绝不生成"看起来对"的错码。

## 能力支持一览

完整的目标架构与双后端特性支持情况见 [架构与能力矩阵](/reference/capabilities)。

## 下一步

- [词法与关键字](/language/lexical) —— 语言的最小构成单位
- [类型系统](/language/types) —— 数据结构怎么表达
- [状态与状态机](/language/state) —— 嵌入式程序的主干
- [关键字速查](/language/keywords) / [运算符速查](/language/operators)
