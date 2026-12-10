---
title: 外设与引脚绑定
description: periph 声明、引脚绑定、能力检查与配置参数
---

# 外设与引脚绑定


## 核心思想：外设是"能力对象"，引脚是包里的数据

```zl
import "zhul/bluepill" as board

periph led:  Gpio.Output(active_low = true) on board.led1
periph lamp: Pwm(hz = 1000) on board.pwm1
periph sun:  AnalogIn on board.ldr1
periph console: Uart(baud = 115_200) on board.usart1
periph btn:  Gpio.InputPullUp on board.btn1

state S = {
  lux:  u16 = 0
  note: u8[8] = 0
}

fn dark(lux: u16) -> bool {
  lux < 100u16
}

every 100ms {
  state.lux = sun.read()          // 先落到状态，后续判定是纯函数
  led.set(dark(state.lux))
  lamp.set(50u8)
  state.note[0] = 116u8           // 't'
  console.write_line(state.note)  // Uart 收发的是 u8[]，不是字符串
}
```

一行 `periph` 说了三件事：

| 部分 | 含义 | 谁负责 |
| --- | --- | --- |
| `led` | 句柄名（业务代码里用它） | 你 |
| `Gpio.Output(…)` | **能力类型**与配置参数 | 标准库（见[外设类型与方法](/stdlib/peripherals)） |
| `on board.led1` | **接在哪**（引脚来自板级包） | 板级包 |

因此换板子时，业务代码里的 `led.set(…)` 一个字都不用改——
改的是板级包里 `led1` 对应哪个引脚。

## 能力检查在编译期完成

芯片包的引脚表声明每个引脚**能做什么**：

```toml
# packages/chip/st/stm32f103c8t6/chip.toml
[pin.pc13]
port = "C"
bit = 13
caps = ["Gpio.Output", "Gpio.Input", "Gpio.InputPullUp", "Gpio.Exti"]

[pin.pa0]
port = "A"
bit = 0
caps = ["Gpio.Input", "Gpio.InputPullUp", "Adc", "Gpio.Exti"]
```

| 情况 | 结果 |
| --- | --- |
| 把 `Gpio.Output` 绑到只支持输入的引脚 | **编译期** `E9010`（并说明该引脚支持什么） |
| 同一引脚被两个外设占用 | **编译期** `E9011` |
| 引脚不存在 | 编译期 `E2001` |

```zl
// ✗ 故意写错：pa0 不具备 Gpio.Output 能力
periph wrong: Gpio.Output on board.btn1
```

::: info 为什么不做运行期检查
引脚接错在运行期表现为"灯不亮/读到随机值"，非常难查。
把它变成构建期错误，代价只是一张引脚表（芯片包可以生成，见 [由 SVD 生成芯片包](/packages/svd)）。
:::

## 配置参数

声明时用小括号给具名参数；参数名拼错报 `E9210`，取值非法报 `E9211`：

```zl
import "zhul/bluepill" as board

// 板载 LED 是低电平点亮 → active_low
periph led: Gpio.Output(active_low = true, speed_mhz = 2) on board.led1

// PWM 频率与互补输出
periph pwm: Pwm(hz = 1000, invert = false) on board.pwm1

// ADC 分辨率与连续转换
periph knob: AnalogIn on board.ldr1

// 串口参数
periph console: Uart(baud = 115_200, data_bits = 8, parity = None, stop = One, flow = None) on board.usart1
```

参数全集（含默认值）见 [外设类型与方法 § 配置参数](/stdlib/peripherals#配置参数)。

::: warning 配置参数的后端支持面（2026-11-02）
参数在**语言层**都合法（`spec/stdlib.json` 校验名字/类型），但"后端支持与否"要按目标看：

- **Xtensa（ESP32-S3）**：`Pwm` 的 `hz`/`invert` 已实现；`Adc` 的 `resolution_bits` 接受 9..=12，
  `continuous` 声明级点名；`Pwm` 的 `complementary`/`dead_time_ns` 声明级点名（LEDC 无死区硬件，
  详见 `docs/23` §7.3）。
- **C 后端（clang 目标）**：`Adc` 的 `resolution_bits`/`continuous` 与 `Pwm` 的 `invert`/`complementary`/
  `dead_time_ns` **目前一律 `E8002` 点名**——芯片包与 `zl_adc_*`/`zl_pwm_*` 驱动里没有这些事实/接口，
  不允许"写了却被静默忽略"。默认值（不写）行为不变。
- **AVR/8051**：尚未接 ADC/PWM 配置（只支持已经实现的部分；其余 `E8002` 点名）。

写配置前先看目标后端的支持表（`docs/19` §8 有逐能力矩阵）。
:::

## `pub pin`：引脚能力导出（当前状态）

板级包除了导出**已绑定的实例**（`pub periph led1: Gpio.Output on chip.pc13`），
还可以导出**引脚能力**：

```zl
// packages/board/zhul/bluepill/src/lib.zl
pub periph led1: Gpio.Output(active_low = true) on chip.pc13   // ← 业务代码用这个
pub periph pwm1: Pwm on chip.pa1
pub pin    pa5 = Gpio.Output                                   // 导出引脚能力（见下）
```

业务代码引用板级包导出的**实例**（推荐用法，所有示例都这么写）：

```zl
import "zhul/bluepill" as board
import "./driver/scale.zl" as scale

periph led:  Gpio.Output(active_low = true) on board.led1
periph lamp: Pwm(hz = 1000) on board.pwm1

state S = { lux: u16 = 0 }

every 100ms {
  led.set(scale.dark(state.lux))
  lamp.set(50u8)
}
```

::: info 串口方法收/发的是 `u8[]`，不是字符串
`Uart.write(in u8[])` / `write_line(in u8[])` / `take_line(inout u8[])` /
`take_frame(inout u8[])` 的参数都是**字节数组**（`u8[]`），不是 `str`。
传字符串会报 `E3001`。可用缓冲区写法见 [uart-line 示例](/guide/examples#uart-line)。
:::

::: warning `pub pin` 的"便捷赋值"尚未接通
设计上 `pub pin pa5 = Gpio.Output` 应允许应用侧写 `board.pa5 = true`
（**便捷赋值**）。
当前实现里这两条路都会报错：

| 写法 | 现在的行为 |
| --- | --- |
| `periph cs: Gpio.Output on board.pa5` | `E9010 引脚能力不符：board.pa5 不能用作 periph 绑定` |
| `board.pa5 = true` | `E3001 类型不匹配：期望 Gpio.Output，实际 bool` |

**要暴露引脚给业务代码，请用 `pub periph`**（板级包里 `pub periph <名字>: <能力> on chip.<引脚>`），
它在两个后端与所有示例里都已验证可用。`pub pin` 的便捷赋值属于待实现能力。
:::

## 事件：`on` 是**顶层声明**

事件处理器不是写在 `every` 里的语句，而是一条顶层声明：

```zl
import "zhul/bluepill" as board

periph console: Uart(baud = 115_200) on board.usart1
periph led: Gpio.Output on board.led1

state Ev = {
  lines: u16 = 0
  toggles: u8 = 0
}

// 收到一整行时触发（main 上下文轮询，见语义规范 §8）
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
| `on <句柄>.<事件>(max = 80) { … }` | 带参数（如行缓冲上限） |
| `on <句柄>.<事件>(timeout = 100ms) { … }` | 带超时 |
| `on stall(<句柄>.<事件>, 1s) { … }` | 失速看门狗（见 [stall-watchdog 示例](/guide/examples#stall-watchdog)） |

事件在**主上下文**轮询检查（不是中断上下文），因此不会与 `critical` 段竞争。

## 外设在两个后端上的差异

| 后端 | 外设支持 | 说明 |
| --- | --- | --- |
| `clang`（默认） | 可用 | 生成对芯片包驱动函数的调用 |
| `zl`（自研） | 不可用 | 报 `E8002`；只覆盖纯计算 + 状态（逐条见[能力矩阵](/reference/capabilities)） |

宿主档下外设是**有记录的替身**：`set` 会累计写入次数与翻转次数，
运行结束打印 `zl: gpio[n] writes=… transitions=… last=…`，因此逻辑可以在没有硬件时验证。

## 相关

- [外设类型与方法](/stdlib/peripherals)（生成，含全部参数与方法）
- [芯片包](/packages/chip) ｜ [板级包](/packages/board)
