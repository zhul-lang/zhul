---
title: 中断、周期任务与并发
description: every / after / interrupt / critical 与事件处理器
---

# 中断、周期任务与并发


zhul没有"线程"和"锁"：并发面只有三样东西——
**周期任务**、**一次性延时**、**中断服务程序**，加上保护共享状态的 `critical`。

## `interrupt`：外设中断

```zl
import "st/stm32f103c8t6" as chip

interrupt EXTI0 priority 1 {
  state.presses = state.presses +% 1
}
```

- **向量号来自芯片包**：芯片包的 `interrupts.h`（由 `zl svd` 从 SVD 生成）提供 `ZL_IRQ_*` 映射，查不到中断名会直接在编译期报错；
- **自动使能 NVIC**：编译产物会在启动初始化阶段自动装填向量表、使能 NVIC 并配置中断优先级；
- **标准异常返回**：中断体写法与普通块一致，异常返回由硬件自动完成。

::: tip 别忘了 import
芯片包（以及板级包）**必须在源码里 import**，它的构建事实才会被登记。
只写进 `zl.toml` 的依赖不算 —— 这时会看到「中断名查不到」或「没有时钟」的报错。
:::


## 两个后端各自的实现

同样的 `every` / `after`，两个后端走的是完全不同的机制，但**语义逐字对齐**：

| | clang 后端 | 自研后端 `zl-arm` |
| --- | --- | --- |
| 节拍来源 | 运行时 C 里的 SysTick 初始化 | 自己装 SysTick：`SYST_RVR = sysclk/1000 - 1`、`SYST_CVR = 0`、`SYST_CSR = 7` |
| 中断里做什么 | 只加节拍 | 只加节拍（用 r0–r3，不碰 r4–r11） |
| 调度在哪 | `main` 上下文 | `main` 上下文的 `zl_tick_body` |
| `every` 判定 | `now % period == 0` | 同左（`UDIV` + `MLS`） |
| `after` 判定 | 一次性标志 + `now >= delay` | 同左（标志也在 RAM） |
| 系统时钟 | 板级包 `[clock]` | 同左（**该包必须被 import**） |


## 三类执行体

| 构造 | 触发 | 上下文 | 典型用途 |
| --- | --- | --- | --- |
| `every N` | 每个周期一次 | main（主循环） | 控制循环、采样、输出刷新 |
| `after N` | 到点一次 | main | 启动延时、一次性动作 |
| `interrupt <事件> priority N` | 硬件中断 | ISR | 响应外部事件、记录计数 |
| `on <句柄>.<事件> { … }` | 外设事件 | main（轮询） | 串口收到一行、ADC 完成 |

```zl
import "zhul/bluepill" as board

periph led: Gpio.Output(active_low = true) on board.led1
periph btn: Gpio.InputPullUp on board.btn1

state S = {
  presses: u16 = 0
  seen:    u16 = 0
  level:   u8  = 0
  ready:   bool = false
}

// ① 周期任务：主循环里每 100ms 跑一次
every 100ms {
  state.seen = state.presses
  state.level = if state.presses % 2u16 == 0u16 { 100u8 } else { 0u8 }
  led.set(state.presses % 2u16 == 0u16)
}

// ② 一次性延时：上电 1s 后置位
after 1s {
  state.ready = true
}

// ③ 中断服务程序：外部中断 EXTI0，优先级 2
interrupt EXTI0 priority 2 {
  critical {
    state.presses = state.presses +% 1
  }
}
```

## `interrupt` 的写法

```zl
state S = { edges: u16 = 0 }

interrupt EXTI0 priority 2 {
  critical {
    state.edges = state.edges +% 1
  }
}
```

| 部分 | 说明 |
| --- | --- |
| `EXTI0` | 事件名（来自芯片包的中断表，由 SVD 生成，见 [芯片包](/packages/chip#中断)） |
| `priority N` | 中断优先级；数值语义由芯片包/运行时映射（Cortex-M3 是 4 位优先级） |
| `critical { … }` | 在 ISR 里访问共享状态时的保护（进出关/开中断） |

宿主档里可以用 `--irq` **注入中断**来测试 ISR 逻辑：

```console
$ zl build --run --irq EXTI0@250ms src/main.zl
```

## `critical`：保护共享状态

```zl
state S = { count: u16 = 0 }

fn bump_from_task() {
  critical {
    state.count = state.count +% 1
  }
}

interrupt EXTI0 priority 1 {
  critical {
    state.count = state.count +% 1
  }
}

every 100ms {
  bump_from_task()
}
```

规则很简单：**只要一个状态字段既被中断写、又被主上下文读写，就用 `critical` 包住**。
运行时保证嵌套计数正确（不会因为嵌套 `critical` 而提前开中断）。

::: warning 中断里不要做的事
- **不要**在里面做长耗时计算（会阻塞其它中断、影响实时性）；
- **不要**在里面写串口（缓冲与调度由运行时在 main 上下文处理，事件机制就是为此设计的）；
- **要**只做"记录事实"（计数、置标志、拷贝少量数据），把处理留给 `every`。

这也是 `interrupt EXTI0 { critical { state.presses = … } }` 只写一行加法的原因。
:::

## 任务调度模型

| 项目 | 规则 |
| --- | --- |
| 调度基准 | SysTick（真机档）／脚本时钟（宿主档，`--ticks` 决定总时长） |
| 任务周期 | `every N` 的 N 是 `Duration`；调度器按 tick 计数推进 |
| 执行顺序 | 多个任务按**声明顺序**在同一个 tick 内依次执行（不是抢占式线程） |
| 中断 | 可以打断 main 上下文；`critical` 段内中断被关 |
| 事件 | `on` 处理器在 main 上下文轮询；不会与 `critical` 竞争 |
| 时间函数 | `now()` 返回当前 tick；`us_now()` / `us_since(t)` / `busy_wait_us(n)` 走更高精度计时源 |

::: info 没有抢占式线程，是刻意的
抢占式调度把"数据竞争"变成概率问题。zhul的模型是：**main 上下文顺序执行，
中断只做最小记录**；这样并发点有限、可枚举、可审查。
:::

## 事件处理器

```zl
import "zhul/bluepill" as board

periph console: Uart(baud = 115_200) on board.usart1
periph led: Gpio.Output on board.led1

state Ev = {
  lines: u16 = 0
  toggles: u8 = 0
}

// 收到一整行触发；max 是行缓冲上限
on console.rx_line(max = 80) {
  state.lines = state.lines +% 1
  state.toggles = state.toggles +% 1
  led.toggle()
}

every 500ms {
  led.set(false)
}
```

| 形式 | 说明 |
| --- | --- |
| `on <句柄>.<事件> { … }` | 事件到达时执行 |
| `on <句柄>.<事件>(max = N) { … }` | 带参数（如行缓冲上限） |
| `on <句柄>.<事件>(timeout = N) { … }` | 带超时 |
| `on stall(<句柄>.<事件>, N) { … }` | 失速看门狗：N 时间内没有事件则执行 |

事件名由标准库定义（`rx_line` / `rx_full` / `rx_error` / `tx_empty` / `frame` / `edge` / `conversion` 等），
完整清单见 [外设类型与方法](/stdlib/peripherals)。

## 后端差异

| 后端 | 并发支持 |
| --- | --- |
| `clang`（默认） | `every` / `after` / `interrupt` / `critical` / 外设事件 `on` 全部支持 |
| `zl`（自研原生） | `every` / `after` / `interrupt` / `critical` 已支持；外设事件 `on` 暂走 `clang` 后端（详见 [架构与能力矩阵](/reference/capabilities)） |

宿主档不是"假装并发"：它真的按 tick 推进、真的注入中断、
真的按声明顺序执行任务，因此时序相关的 bug 在宿主档就能暴露。

## 相关

- [状态与状态机](/language/state)
- [外设与引脚绑定](/language/peripherals)
