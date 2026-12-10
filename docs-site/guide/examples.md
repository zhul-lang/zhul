---
title: 示例导览
description: 精选可运行示例：从 LED 闪烁、状态机、中断、串口到自研原生后端
---

# 示例导览

本页精选了最具代表性的 zhul 示例，按由浅入深的顺序组织。你可以先用**宿主档**直接在本机仿真运行，再切换 `--target` 编译为真机固件。

```console
$ zl build --run examples/blink/main.zl                                         # 宿主仿真
$ zl build --target thumbv7m-none-eabi examples/blink/main.zl                   # ARM 真机固件
$ zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl  # 自研原生后端
```

## 示例索引

| 示例 | 核心知识点 |
| --- | --- |
| [`blink`](#blink) | 外设声明、常量、状态单例、`every` 周期任务 |
| [`street-light`](#street-light) | 联合类型、穷尽 `match` 状态机、ADC + PWM 联动 |
| [`running-light`](#running-light) | 多引脚控制与环形计数 |
| [`interrupt-counter`](#interrupt-counter) | 外部中断 `interrupt` 与 `critical` 临界区 |
| [`after-oneshot`](#after-oneshot) | `after` 一次性非阻塞延时任务 |
| [`uart-line`](#uart-line) | UART 外设事件 `on console.line` 与行缓冲 |
| [`stall-watchdog`](#stall-watchdog) | `on stall` 状态停滞看门狗 |
| [`multi-file`](#multi-file) | 多文件模块拆分与 `pub` 可见性 |
| [`native-backend`](#native-backend) | `--backend zl` 自研原生后端（零外部工具链、3.3×–3.5× 加速） |

---

## blink

读取光敏电阻（ADC），根据亮度阈值控制 LED 开关与 PWM 调光：

```zl
import "zhul/bluepill" as board

periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1
periph lamp: Pwm(hz = 1_000) on board.pwm1

const DARK_LEVEL: u16 = 30

state Blink = {
  lux: u16 = 120
  bright: u8 = 0
  ticks: u32 = 0
}

fn dark(lux: u16) -> bool {
  lux <= DARK_LEVEL
}

every 100ms {
  state.lux = sun.read()
  state.bright = if dark(state.lux) { 100 } else { 0 }
  state.ticks = state.ticks +% 1
  led.set(dark(state.lux))
  lamp.set(state.bright)
}
```

---

## street-light

使用**联合类型**建模路灯状态机，并在 `every` 周期任务中通过 `match` 保证状态转移不漏分支：

```zl
import "zhul/bluepill" as board

type Phase = Red | Yellow | Green

periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1
periph lamp: Pwm(hz = 1_000) on board.pwm1

const THRESHOLD: u16 = 30

state StreetLight = {
  phase: Phase = Red
  lux: u16 = 0
  bright: u8 = 0
}

fn decide(lux: u16) -> Phase {
  if lux < 10 {
    Red
  } else if lux < THRESHOLD {
    Yellow
  } else {
    Green
  }
}

every 100ms {
  state.lux = sun.read()
  state.phase = decide(state.lux)
  state.bright = match state.phase {
    Red    => 0
    Yellow => 50
    Green  => 100
  }
  led.set(state.phase == Green)
  lamp.set(state.bright)
}
```

---

## running-light

四个 LED 组成跑马灯，每 `120ms` 轮换一次当前点亮的引脚：

```zl
import "zhul/bluepill" as board

periph led0: Gpio.Output on board.led1
periph led1: Gpio.Output on board.led2
periph led2: Gpio.Output on board.led3
periph led3: Gpio.Output on board.led4

state Runner = {
  idx: u8 = 0
}

every 120ms {
  led0.set(state.idx == 0)
  led1.set(state.idx == 1)
  led2.set(state.idx == 2)
  led3.set(state.idx == 3)
  state.idx = (state.idx +% 1) % 4
}
```

---

## interrupt-counter

外部中断 `EXTI0` 与主循环共享状态时，通过 `critical { ... }` 关中断保护临界区：

```zl
import "zhul/bluepill" as board

periph led: Gpio.Output on board.led1

state Counter = {
  pulses: u32 = 0
}

interrupt EXTI0 priority 2 {
  critical {
    state.pulses = state.pulses +% 1
  }
}

every 200ms {
  let count = critical { state.pulses }
  led.set(count % 2 == 1)
}
```

在宿主档测试中断逻辑时，可以用 `--irq` 注入虚拟中断事件：

```console
$ zl build --run --irq EXTI0@250ms examples/interrupt-counter/main.zl
```

---

## after-oneshot

`after` 定义相对系统启动时刻的**一次性非阻塞延时任务**，适合上电自检或延迟初始化：

```zl
import "zhul/bluepill" as board

periph led: Gpio.Output on board.led1

state Boot = {
  ready: bool = false
}

after 500ms {
  state.ready = true
  led.set(true)
}
```

---

## uart-line

利用 `on console.line(max = 80)` 监听串口整行输入事件，把数据写入定长缓冲并回显：

```zl
import "zhul/bluepill" as board

periph console: Uart(baud = 115_200) on board.usart1

state Echo = {
  lines: u32 = 0
}

on console.line(max = 80) as buf {
  state.lines = state.lines +% 1
  console.write_bytes(buf)
}
```

---

## stall-watchdog

使用 `on stall(state.heartbeat, 900ms)` 监控关键状态是否在规定时间内被更新，超时即触发看门狗恢复逻辑：

```zl
import "zhul/bluepill" as board

periph alarm: Gpio.Output on board.led1

state Watch = {
  heartbeat: u32 = 0
  faulted: bool = false
}

on stall(state.heartbeat, 900ms) {
  state.faulted = true
  alarm.set(true)
}
```

---

## multi-file

大型固件可按功能拆分为多个 `.zl` 文件，使用相对路径导入并用 `pub` 控制对外可见性：

```zl
// src/math.zl
pub fn clamp_duty(v: u16) -> u8 {
  clamp(v, 0u16, 100u16) as u8
}
```

```zl
// src/main.zl
import "./math" as math

state S = {
  duty: u8 = 0
}

every 100ms {
  state.duty = math.clamp_duty(120u16)
}
```

---

## native-backend

使用 `--backend zl` 走自研单进程原生后端，跳过 C 编译器与外部链接器直接产出 ARMv7-M Thumb-2 机器码与 ELF/BIN：

```zl
state Acc = {
  total: u16 = 0
}

fn mix(x: u16, y: u16) -> u16 {
  let s = x +% y
  (s << 1) xor (s >> 2)
}

fn bench() -> u16 {
  let mut acc: u16 = 0
  for i in 0u16..32u16 {
    acc = acc +% mix(i, state.total)
  }
  state.total = acc
  acc
}
```

```console
$ zl build --target thumbv7m-none-eabi --backend zl --stats examples/native-backend/main.zl
```

更多目标板示例（STM32F4/G4/H7、ESP32-C3/C6/S3、CH32V003、RP2040/RP2350、Arduino Uno、8051）请参见仓库 [`examples/`](https://github.com/zhul-lang/zhul/tree/main/examples) 目录。

## 下一步

- [语言总览](/language/)
- [外设类型与方法](/stdlib/peripherals)
- [编译性能与底层架构](/toolchain/performance)
