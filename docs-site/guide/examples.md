<!-- 本页由 tools/gen-docs-site.py 生成，请勿手改：改 spec/ 或源码后重新生成 -->

# 示例导览

这里精选了 **15** 个适合入门与参考的代表性示例（完整示例集见仓库 `examples/` 目录）。大部分示例既可在**宿主档**直接仿真运行，也可编译为**真机固件**。


## 索引

| 示例 | 说明 |
| --- | --- |
| [`blink`](#blink) | 最小可运行示例（P1b 后端支持的子集）：读光照 → 决定是否点亮，并输出 PWM 亮度。 |
| [`street-light`](#street-light) | 路灯（文档里的示例，P1c 子集）：联合 + match + 周期任务 + PWM。 |
| [`running-light`](#running-light) | 流水灯：四个 LED 依次点亮、循环推进（每 120ms 走一格）。 |
| [`record-point`](#record-point) | 记录类型：定长、按声明序布局、名义等价（两个字段相同的记录**不兼容**）。 |
| [`interrupt-counter`](#interrupt-counter) | 中断计数（文档里的第三个示例）：EXTI0 在临界区里累加，周期任务据此驱动 LED / PWM。 |
| [`after-oneshot`](#after-oneshot) | after：一次性延时任务（相对启动时刻，非阻塞）。 |
| [`uart-echo`](#uart-echo) | Arduino UNO（ATmega328P）**串口自检固件**：逐字节回显 + 1 s 节拍 + PING/PONG。 |
| [`uart-line`](#uart-line) | UART 行缓冲：把一整行取进定长缓冲，再整段发回。 |
| [`stall-watchdog`](#stall-watchdog) | stall 监视：状态字段 900ms 不变就触发（看门狗式语义）。 |
| [`multi-file`](#multi-file) | 多文件：应用用**相对路径**导入子目录里的驱动模块，驱动模块再用 `../` 导入同包工具模块。 |
| [`pwm-s3`](#pwm-s3) | **ESP32-S3（Xtensa LX7）的 PWM 输出样本**：1 kHz、占空比 10% → 20% → … → 90% → 100% |
| [`blink-uno`](#blink-uno) | Arduino UNO（ATmega328P）最小可上板示例：**D13 每 0.5 s 翻转** + **USART0 每秒打印**。 |
| [`blink-8051`](#blink-8051) | **STC8H8K64U（8051）自研后端接进 `zl build` 的第一个 ZL 程序**（`docs/22` H3）。 |
| [`native-backend`](#native-backend) | 自研后端示例：**整数计算 + 控制流**（原生后端当前覆盖的构造）。 |
| [`bench-kernel`](#bench-kernel) | 基准内核：只用**两个后端都覆盖**的构造。 |

## 怎么跑

```console
$ zl build --run examples/blink/main.zl                                # 宿主档仿真
$ zl build --target thumbv7m-none-eabi examples/blink/main.zl          # ARM 真机固件
$ zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl  # 自研原生后端
```


## blink

最小可运行示例（P1b 后端支持的子集）：读光照 → 决定是否点亮，并输出 PWM 亮度。
跑法： zl build --run examples/blink/main.zy


源码：`examples/blink/main.zl`


```zl
// 最小可运行示例（P1b 后端支持的子集）：读光照 → 决定是否点亮，并输出 PWM 亮度。
// 跑法： zl build --run examples/blink/main.zy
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


## street-light

路灯（文档里的示例，P1c 子集）：联合 + match + 周期任务 + PWM。
跑法： zl build --run examples/street-light/main.zy


源码：`examples/street-light/main.zl`


```zl
// 路灯（文档里的示例，P1c 子集）：联合 + match + 周期任务 + PWM。
// 跑法： zl build --run examples/street-light/main.zy
import "zhul/bluepill" as board

type Phase   = Red | Green | Yellow
type Reading = Lux(u16) | NoData

state StreetLight = {
  phase: Phase = Red
  lux: u16 = 0
  bright: u8 = 0
} invariant phase != Green or lux >= 30

pub const THRESHOLD: u16 = 30

periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1
periph lamp: Pwm(hz = 1_000) on board.pwm1

// 暗 → 红，微亮 → 黄，够亮 → 绿
fn decide(lux: u16) -> Phase {
  if lux < 10 { Red } else {
    if lux < THRESHOLD { Yellow } else { Green }
  }
}

every 100ms {
  state.lux = match sun.read() {
    Lux(v) => v
    NoData => state.lux
  }
  state.phase = decide(state.lux)
  state.bright = if state.phase == Green { 100 } else { 0 }
  led.set(state.phase == Green)
  lamp.set(state.bright)
}
```


## running-light

流水灯：四个 LED 依次点亮、循环推进（每 120ms 走一格）。

这个例子想展示的是"嵌入式里最容易写错的东西"在本语言里怎么写：
- 流水位置用**联合**表示 → "下一个位置"由**穷尽 match** 保证不漏分支（漏一个就是 E3007）
- 灯的亮灭由**位置判定**导出 → 不存在"四个灯状态不同步"的可能
- 绑定写在 `on board.ledN` → 换板子只改板级包，不动这份业务代码

宿主档（能直接看到时序与每盏灯的翻转次数）：
zl build --run examples/running-light/main.zl
真机档（生成 STM32F103 的寄存器写，产出 app.elf/app.bin）：
zl build --target thumbv7m-none-eabi examples/running-light/main.zl


源码：`examples/running-light/main.zl`


```zl
// 流水灯：四个 LED 依次点亮、循环推进（每 120ms 走一格）。
//
// 这个例子想展示的是"嵌入式里最容易写错的东西"在本语言里怎么写：
//   - 流水位置用**联合**表示 → "下一个位置"由**穷尽 match** 保证不漏分支（漏一个就是 E3007）
//   - 灯的亮灭由**位置判定**导出 → 不存在"四个灯状态不同步"的可能
//   - 绑定写在 `on board.ledN` → 换板子只改板级包，不动这份业务代码
//
// 宿主档（能直接看到时序与每盏灯的翻转次数）：
//   zl build --run examples/running-light/main.zl
// 真机档（生成 STM32F103 的寄存器写，产出 app.elf/app.bin）：
//   zl build --target thumbv7m-none-eabi examples/running-light/main.zl
import "zhul/bluepill" as board

// 四个灯都是"输出"，具体引脚由板级包绑定（led1 = 板载 PC13）
periph led1: Gpio.Output on board.led1
periph led2: Gpio.Output on board.led2
periph led3: Gpio.Output on board.led3
periph led4: Gpio.Output on board.led4

// 流水位置：联合类型，穷尽 match 才能取下一个
type Spot = S1 | S2 | S3 | S4

state Walk = {
  spot: Spot = S1
  laps: u16 = 0
}

// 下一个位置。四个分支缺任何一个 → E3007（并提示缺少哪个）
fn next(spot: Spot) -> Spot {
  match spot {
    S1 => S2
    S2 => S3
    S3 => S4
    S4 => S1
  }
}

every 120ms {
  state.spot = next(state.spot)
  if state.spot == S1 {
    state.laps = state.laps +% 1
  }
  // 每盏灯只在"轮到自己"时为真 —— 流水效果由此导出
  led1.set(state.spot == S1)
  led2.set(state.spot == S2)
  led3.set(state.spot == S3)
  led4.set(state.spot == S4)
}
```


## record-point

记录类型：定长、按声明序布局、名义等价（两个字段相同的记录**不兼容**）。

演示：记录声明 / 构造式 `Point(x = …)`（**没有**记录字面量）/ 字段读写 /
记录作为函数参数与返回值。跑法： zl build --run examples/record-point/main.zl


源码：`examples/record-point/main.zl`


```zl
// 记录类型：定长、按声明序布局、名义等价（两个字段相同的记录**不兼容**）。
//
// 演示：记录声明 / 构造式 `Point(x = …)`（**没有**记录字面量）/ 字段读写 /
//       记录作为函数参数与返回值。跑法： zl build --run examples/record-point/main.zl
type Point = { x: i16
  y: i16 }

// 记录按值传递与返回（本语言没有指针/引用可选传参，记录直接按值）
fn shift(p: Point, dx: i16) -> Point {
  Point(x = p.x +% dx, y = p.y)
}

state S = {
  p: Point = Point(x = 1i16, y = 2i16)   // 初值必须是编译期常量
  sum: i16 = 0
  steps: u16 = 0
}

every 100ms {
  state.p = shift(state.p, 2i16)
  state.sum = state.p.x + state.p.y
  state.steps = state.steps +% 1
}
```


## interrupt-counter

中断计数（文档里的第三个示例）：EXTI0 在临界区里累加，周期任务据此驱动 LED / PWM。
宿主档跑法（中断按脚本注入，每 250ms 一次）：
zl build --run --irq EXTI0@250ms examples/interrupt-counter/main.zy


源码：`examples/interrupt-counter/main.zl`


```zl
// 中断计数（文档里的第三个示例）：EXTI0 在临界区里累加，周期任务据此驱动 LED / PWM。
// 宿主档跑法（中断按脚本注入，每 250ms 一次）：
//   zl build --run --irq EXTI0@250ms examples/interrupt-counter/main.zy
import "zhul/bluepill" as board

periph led:  Gpio.Output on board.led1
periph lamp: Pwm(hz = 1_000) on board.pwm1

state Counter = {
  presses: u16 = 0
  seen: u16 = 0
  level: u8 = 0
}

interrupt EXTI0 priority 2 {
  critical {
    state.presses = state.presses +% 1
  }
}

every 100ms {
  state.seen = state.presses
  state.level = if state.presses % 2 == 0 { 100 } else { 0 }
  led.set(state.presses % 2 == 0)
  lamp.set(state.level)
}
```


## after-oneshot

after：一次性延时任务（相对启动时刻，非阻塞）。
跑法： zl build --run examples/after-oneshot/main.zy


源码：`examples/after-oneshot/main.zl`


```zl
// after：一次性延时任务（相对启动时刻，非阻塞）。
// 跑法： zl build --run examples/after-oneshot/main.zy
import "zhul/bluepill" as board

periph led: Gpio.Output on board.led1

state Boot = {
  stage: u8 = 0
}

every 200ms {
  state.stage = state.stage +% 1
}

after 500ms {
  led.set(true)
}
```


## uart-echo

Arduino UNO（ATmega328P）**串口自检固件**：逐字节回显 + 1 s 节拍 + PING/PONG。

这不是"点灯"示例，而是 `tools/uart-selftest.py` 的**对端**：
· `--echo`   ：宿主发 N 轮（序列号 + CRC16）⇒ 本固件逐字节原样回显；
· `--stream` ：宿主只听 ⇒ 本固件每秒一行 `TICK:<n>,V:<n%100>`；
· PING       ：收到 `PING` 回 `PONG`（人肉/脚本的健康检查）。

三条硬约束（与 examples/blink-uno 的"最小"不同，这里是要**扛住**连续字节）：
1. **收发都非阻塞**：接收走 `USART_RX` 中断 + 128 B 环；发送走 `USART_UDRE`
中断 + 128 B 环。`every` 任务里没有任何"等 UDRE0"的自旋。
2. **不丢字节**：RX 环 128 B = 115200 下 11 ms 的流量；`every 1ms` 每拍最多
取 16 字节（16 kB/s > 11.52 kB/s 线速）。环满时后端计数（`rx_drop`/`tx_drop`，
饱和到 255），**不静默**。
3. **不靠人眼看**：TICK 行的 n 严格 +1、V = n%100，宿主可以判"节拍是不是稳"。

为什么不用 `u16`/`u32` 计数器 + `% 100`：AVR 自研后端没有除法/取余（也不做软件除法
运行时）。这里用 5 个十进制数字位 `t4..t0` 自增进位，`V` 直接就是 `t1 t0` 两位 ——
既不取余，也不做十进制转字符串的除法。

为什么每拍调 16 次 `pump()`：后端没有 `while`/数组，一次 `read()` 只取 1 字节。
16 次调用覆盖 16 kB/s（115200 8N1 的线速是 11520 B/s），留了 39% 余量；函数体只
生成一份（`CALL fn_pump`），不会把 flash 撑大。

跑法（仓库根）：
target/debug/zl build --target zhul/avr examples/uart-echo/main.zl
cd examples/uart-echo
../target/debug/zl probe flash ../../target/zl-build/avr-debug-uart-echo-main/app.hex \
--probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
../target/debug/zl probe verify ../../target/zl-build/avr-debug-uart-echo-main/app.hex \
--probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
python3 ../../tools/uart-selftest.py --port /dev/cu.usbserial-1110 --echo
python3 ../../tools/uart-selftest.py --port /dev/cu.usbserial-1110 --stream

串口：PD1 = TXD、PD0 = RXD（ATmega328P 数据手册 p.3 引脚表；板载 ATmega16U2
转 USB，所以一根 USB 线就够）。115200 8N1。


源码：`examples/uart-echo/main.zl`


```zl
// Arduino UNO（ATmega328P）**串口自检固件**：逐字节回显 + 1 s 节拍 + PING/PONG。
//
// 这不是"点灯"示例，而是 `tools/uart-selftest.py` 的**对端**：
//   · `--echo`   ：宿主发 N 轮（序列号 + CRC16）⇒ 本固件逐字节原样回显；
//   · `--stream` ：宿主只听 ⇒ 本固件每秒一行 `TICK:<n>,V:<n%100>`；
//   · PING       ：收到 `PING` 回 `PONG`（人肉/脚本的健康检查）。
//
// 三条硬约束（与 examples/blink-uno 的"最小"不同，这里是要**扛住**连续字节）：
//   1. **收发都非阻塞**：接收走 `USART_RX` 中断 + 128 B 环；发送走 `USART_UDRE`
//      中断 + 128 B 环。`every` 任务里没有任何"等 UDRE0"的自旋。
//   2. **不丢字节**：RX 环 128 B = 115200 下 11 ms 的流量；`every 1ms` 每拍最多
//      取 16 字节（16 kB/s > 11.52 kB/s 线速）。环满时后端计数（`rx_drop`/`tx_drop`，
//      饱和到 255），**不静默**。
//   3. **不靠人眼看**：TICK 行的 n 严格 +1、V = n%100，宿主可以判"节拍是不是稳"。
//
// 为什么不用 `u16`/`u32` 计数器 + `% 100`：AVR 自研后端没有除法/取余（也不做软件除法
// 运行时）。这里用 5 个十进制数字位 `t4..t0` 自增进位，`V` 直接就是 `t1 t0` 两位 ——
// 既不取余，也不做十进制转字符串的除法。
//
// 为什么每拍调 16 次 `pump()`：后端没有 `while`/数组，一次 `read()` 只取 1 字节。
// 16 次调用覆盖 16 kB/s（115200 8N1 的线速是 11520 B/s），留了 39% 余量；函数体只
// 生成一份（`CALL fn_pump`），不会把 flash 撑大。
//
// 跑法（仓库根）：
//   target/debug/zl build --target zhul/avr examples/uart-echo/main.zl
//   cd examples/uart-echo
//   ../target/debug/zl probe flash ../../target/zl-build/avr-debug-uart-echo-main/app.hex \
//     --probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
//   ../target/debug/zl probe verify ../../target/zl-build/avr-debug-uart-echo-main/app.hex \
//     --probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
//   python3 ../../tools/uart-selftest.py --port /dev/cu.usbserial-1110 --echo
//   python3 ../../tools/uart-selftest.py --port /dev/cu.usbserial-1110 --stream
//
// 串口：PD1 = TXD、PD0 = RXD（ATmega328P 数据手册 p.3 引脚表；板载 ATmega16U2
// 转 USB，所以一根 USB 线就够）。115200 8N1。
import "arduino/uno" as board
import "microchip/atmega328p" as chip

// USART0 的 TX（PD1）；RX（PD0）由同一个 USART0 一起配，后端在 `read()` 出现时
// 打开 RXCIE0。
periph console: Uart(baud = 115_200) on chip.pd1

state UartEcho = {
  // `TICK:<n>` 的十进制数字（t4 是万位，t0 是个位）；`V` = t1 t0 = n % 100。
  t0: u8 = 0
  t1: u8 = 0
  t2: u8 = 0
  t3: u8 = 0
  t4: u8 = 0
  // "距离上次收到字节过了多少 ms"（饱和到 200）：有回显流量时**暂停 TICK**，
  // 否则 `TICK:` 行会插进回显字节流里，宿主的逐字节比对就没法做了。
  quiet: u8 = 200
  // `PING` 的状态机（0 = 空闲，1 = 收到 P，2 = PI，3 = PIN）。
  pm: u8 = 0
}

// 取一个字节（如果有）⇒ 原样回显 ⇒ 喂 PING 状态机。**不阻塞**：RX 环空就立刻返回。
fn pump() {
  match console.read() {
    byte => {
      // 回显：`[byte]` 是运行期 u8 数组字面量（后端把它压进 TX 环，非阻塞）。
      console.write([byte])
      // 有流量 ⇒ 重置静默计数（TICK 暂停）。
      state.quiet = 0
      if state.pm == 0 {
        if byte == 80 {
          // 'P'
          state.pm = 1
        }
      } else {
        if state.pm == 1 {
          if byte == 73 {
            // 'I'
            state.pm = 2
          } else {
            state.pm = 0
          }
        } else {
          if state.pm == 2 {
            if byte == 78 {
              // 'N'
              state.pm = 3
            } else {
              state.pm = 0
            }
          } else {
            if byte == 71 {
              // 'G' ⇒ PING 完整
              console.write("PONG\r\n")
              state.pm = 0
            } else {
              state.pm = 0
            }
          }
        }
      }
    }
    Empty => {}
  }
}

// 每 1 ms：排空 RX 环（16 次 × 1 字节）＋ 推进静默计数。
every 1ms {
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  if state.quiet == 200 {
  } else {
    state.quiet = state.quiet +% 1
  }
}

// 每 1 s：静默满 200 ms 才发一行 `TICK:<n>,V:<n%100>`。
// n 只在**真的发出去**时 +1 ⇒ 宿主看到的相邻两行一定差 1（不会因为暂停而跳号）。
every 1s {
  if state.quiet == 200 {
    state.t0 = state.t0 +% 1
    if state.t0 == 10 {
      state.t0 = 0
      state.t1 = state.t1 +% 1
      if state.t1 == 10 {
        state.t1 = 0
        state.t2 = state.t2 +% 1
        if state.t2 == 10 {
          state.t2 = 0
          state.t3 = state.t3 +% 1
          if state.t3 == 10 {
            state.t3 = 0
            state.t4 = state.t4 +% 1
            if state.t4 == 10 {
              state.t4 = 0
            }
          }
        }
      }
    }
    console.write("TICK:")
    console.write([0x30 + state.t4])
    console.write([0x30 + state.t3])
    console.write([0x30 + state.t2])
    console.write([0x30 + state.t1])
    console.write([0x30 + state.t0])
    console.write(",V:")
    console.write([0x30 + state.t1])
    console.write([0x30 + state.t0])
    console.write("\r\n")
  }
}
```


## uart-line

UART 行缓冲：把一整行取进定长缓冲，再整段发回。
演示：定长数组、in/inout 切片、内建联合返回类型（`u16 | Empty`）与文档的裸绑定写法。
跑法： zl build --run examples/uart-line/main.zy


源码：`examples/uart-line/main.zl`


```zl
// UART 行缓冲：把一整行取进定长缓冲，再整段发回。
// 演示：定长数组、in/inout 切片、内建联合返回类型（`u16 | Empty`）与文档的裸绑定写法。
// 跑法： zl build --run examples/uart-line/main.zy
import "zhul/bluepill" as board

periph console: Uart(baud = 115_200) on board.usart1
periph led: Gpio.Output on board.led1

state Line = {
  buf: u8[16] = 0
  lines: u16 = 0
  got: u16 = 0
  len: u16 = 0
  flushes: u16 = 0
}

every 100ms {
  // 文档写法：裸绑定匹配成功情形，`Empty` 匹配无数据
  let n: u16 = match console.take_line(inout state.buf) {
    got => got
    Empty => 0
  }
  state.lines = state.lines +% 1
  state.got = state.got +% 1
  state.len = state.len +% n
  match console.flush(10ms) {
    Ok => state.flushes = state.flushes +% 1
    Timeout => state.flushes = state.flushes
  }
  console.write(state.buf)
  led.set(n > 0)
}
```


## stall-watchdog

stall 监视：状态字段 900ms 不变就触发（看门狗式语义）。
跑法： zl build --run --ticks 2000 examples/stall-watchdog/main.zy


源码：`examples/stall-watchdog/main.zl`


```zl
// stall 监视：状态字段 900ms 不变就触发（看门狗式语义）。
// 跑法： zl build --run --ticks 2000 examples/stall-watchdog/main.zy
import "zhul/bluepill" as board

periph led: Gpio.Output on board.led1

state Watch = {
  beat: u8 = 0
  resets: u16 = 0
}

every 400ms {
  if state.beat < 3 { state.beat = state.beat +% 1 }
}

on stall(state.beat, 900ms) {
  state.resets = state.resets +% 1
  led.set(true)
}
```


## multi-file

多文件：应用用**相对路径**导入子目录里的驱动模块，驱动模块再用 `../` 导入同包工具模块。

跑法： zl build --run examples/multi-file/src/main.zl


源码：`examples/multi-file/src/main.zl`


```zl
// 多文件：应用用**相对路径**导入子目录里的驱动模块，驱动模块再用 `../` 导入同包工具模块。
//
// 跑法： zl build --run examples/multi-file/src/main.zl
import "./driver/scale.zl" as scale   // 扩展名可省：写 "./driver/scale" 也行

state S = {
  n: u16 = scale.START      // 跨模块常量做初值
  steps: u16 = 0
}

every 100ms {
  state.n = scale.bump(state.n)
  state.steps = state.steps +% 1
}
```


## pwm-s3

**ESP32-S3（Xtensa LX7）的 PWM 输出样本**：1 kHz、占空比 10% → 20% → … → 90% → 100%
（从 `state.level` 运行期表达式调 `pwm.set(...)`，验证运行期百分比路径）。

用到的能力与出处（`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `PwmFacts` 里逐条带页号）：

1. **LEDC 通道 0**（基址 `0x6001_9000`，TRM p.408；第 35 章 p.1310 起）：`fn main` 入口初始化
SYSCON 开 LEDC 时钟/复位脉冲（`SYSTEM_LEDC_CLK_EN/RST` = PERIP_CLK_EN0/_RST_EN0 **bit12，
时钟门复位值 0**，TRM p.831/p.833）→ `LEDC_CONF`（CLK_EN｜APB_CLK_SEL=1）→ `LEDC_TIMER0_CONF`
（小数分频 `A+B/256`，p.1312；`fPWM = f_clk/(CLK_DIV·2^DUTY_RES)`，p.1313）→ 通道 0。
2. **占空比**：`duty = round(percent·2^DUTY_RES/100)`（四舍五入），写 `LEDC_CH0_DUTY`（bits18:0，
p.1321）并置 `PARA_UP_CH0`（**新值在下次计数器溢出生效**，p.1313/p.1315）。
3. **引脚经 GPIO 矩阵**（LEDC 的 IO MUX 直连 = no）：`ledc_ls_sig_out0` = 信号 **73**
（TRM p.485–486 Table 6.11-1），`GPIO_FUNC11_OUT_SEL_CFG` 的 `OUT_SEL=73`＋`OEN_SEL=0`（p.508），
IO_MUX `MCU_SEL=1`（p.477/p.514）；引脚 **GPIO11**（Datasheet p.16）。

**未验证 ✗**：本机没有 S3 板、没有示波器 ⇒ 波形一次都没量过；**APB=80 MHz 是假设**（本后端不配时钟树，
频率由 `fPWM = f_clk/(CLK_DIV·2^DUTY_RES)` 推出，实际频率取决于二级引导配的 APB 时钟）。
**未做 ✗**：`invert`/`complementary`/`dead_time_ns`（MIR 里还没有字段）、多通道、渐变/中断/dither。


源码：`examples/pwm-s3/main.zl`


```zl
// **ESP32-S3（Xtensa LX7）的 PWM 输出样本**：1 kHz、占空比 10% → 20% → … → 90% → 100%
// （从 `state.level` 运行期表达式调 `pwm.set(...)`，验证运行期百分比路径）。
//
// 用到的能力与出处（`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `PwmFacts` 里逐条带页号）：
//
//   1. **LEDC 通道 0**（基址 `0x6001_9000`，TRM p.408；第 35 章 p.1310 起）：`fn main` 入口初始化
//      SYSCON 开 LEDC 时钟/复位脉冲（`SYSTEM_LEDC_CLK_EN/RST` = PERIP_CLK_EN0/_RST_EN0 **bit12，
//      时钟门复位值 0**，TRM p.831/p.833）→ `LEDC_CONF`（CLK_EN｜APB_CLK_SEL=1）→ `LEDC_TIMER0_CONF`
//      （小数分频 `A+B/256`，p.1312；`fPWM = f_clk/(CLK_DIV·2^DUTY_RES)`，p.1313）→ 通道 0。
//   2. **占空比**：`duty = round(percent·2^DUTY_RES/100)`（四舍五入），写 `LEDC_CH0_DUTY`（bits18:0，
//      p.1321）并置 `PARA_UP_CH0`（**新值在下次计数器溢出生效**，p.1313/p.1315）。
//   3. **引脚经 GPIO 矩阵**（LEDC 的 IO MUX 直连 = no）：`ledc_ls_sig_out0` = 信号 **73**
//      （TRM p.485–486 Table 6.11-1），`GPIO_FUNC11_OUT_SEL_CFG` 的 `OUT_SEL=73`＋`OEN_SEL=0`（p.508），
//      IO_MUX `MCU_SEL=1`（p.477/p.514）；引脚 **GPIO11**（Datasheet p.16）。
//
// **未验证 ✗**：本机没有 S3 板、没有示波器 ⇒ 波形一次都没量过；**APB=80 MHz 是假设**（本后端不配时钟树，
// 频率由 `fPWM = f_clk/(CLK_DIV·2^DUTY_RES)` 推出，实际频率取决于二级引导配的 APB 时钟）。
// **未做 ✗**：`invert`/`complementary`/`dead_time_ns`（MIR 里还没有字段）、多通道、渐变/中断/dither。
import "espressif/esp32s3" as chip

// PWM 通道 0 的输出脚固定是 **GPIO11**（芯片包 `[pin.gpio11]` 的 caps 含 `Pwm`）；
// 频率 1 kHz 在 LEDC 可表示范围（约 4.77 Hz .. 40 MHz）内。
periph pwm: Pwm(hz = 1_000) on chip.gpio11

state S = {
  level: u8 = 10
}

fn main() {
  // 编译期常量 50% ⇒ 下译期直接算成 DUTY，不占运行期软乘/软除。
  pwm.set(50u8)
  // 运行期表达式 ⇒ 后端先做 `percent ≤ 100` 检查（越界 ⇒ a2=5 + ILL），再用软乘/软除助手算 DUTY。
  while state.level < 90u8 {
    state.level = state.level + 10u8
    pwm.set(state.level)
  }
  pwm.set(100u8)
}
```


## blink-uno

Arduino UNO（ATmega328P）最小可上板示例：**D13 每 0.5 s 翻转** + **USART0 每秒打印**。

为什么把两件事放在一起：一块 UNO 上"灯闪"只证明 GPIO 与定时器，"串口有字"只证明
USART 与波特率；两条都通，才说明**整台机器**通了（时钟真的在 16 MHz 跑、向量表/ISR
是对的、AVR 的机器码是这个后端发的、HEX 是它自己算的、烧写器是自己的 STK500）。

跑法（**不调 avr-gcc / avr-objcopy**：机器码与 Intel HEX 都由 zl-cgen-avr 出）：
zl build --target zhul/avr examples/blink-uno/main.zl          # 在仓库根跑
cd examples/blink-uno                                             # 烧写在这里跑：
zl probe flash ../../target/zl-build/avr-debug-blink-uno-main/app.hex \
--probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
zl probe verify ../../target/zl-build/avr-debug-blink-uno-main/app.hex \
--probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
（为什么烧写要在示例目录里跑：探针从**最近的 zl.toml** 的依赖里找芯片包，
`[boot.stk500]` 的页大小/波特率/签名都在那里 —— 在仓库根没有清单，就没有芯片事实。）

串口读回：115200 8N1（`screen /dev/cu.usbserial-1110 115200` 或任意串口工具）
预期：每 0.5 s 翻一次 D13，每秒一行 `UNO-ALIVE`。

引脚与事实的来源：
· **D13 = PB5**：Schematic Rev3 的 D13 网络 + ArduinoCore-avr `pins_arduino.h`
的 `LED_BUILTIN = 13`（见 packages/board/arduino/uno/zl.toml 的注释）；
· **PD1 = TXD、PD0 = RXD**：ATmega328P 数据手册 p.3 的引脚表（芯片包的 `[boot.stk500]`
里也是这两条）；板载 ATmega16U2 把它转成 USB 串口，所以一根 USB 线就够；
· **16 MHz**：板级包 `[clock] sysclk_hz`（板载 Y1 晶振）。


源码：`examples/blink-uno/main.zl`


```zl
// Arduino UNO（ATmega328P）最小可上板示例：**D13 每 0.5 s 翻转** + **USART0 每秒打印**。
//
// 为什么把两件事放在一起：一块 UNO 上"灯闪"只证明 GPIO 与定时器，"串口有字"只证明
// USART 与波特率；两条都通，才说明**整台机器**通了（时钟真的在 16 MHz 跑、向量表/ISR
// 是对的、AVR 的机器码是这个后端发的、HEX 是它自己算的、烧写器是自己的 STK500）。
//
// 跑法（**不调 avr-gcc / avr-objcopy**：机器码与 Intel HEX 都由 zl-cgen-avr 出）：
//   zl build --target zhul/avr examples/blink-uno/main.zl          # 在仓库根跑
//   cd examples/blink-uno                                             # 烧写在这里跑：
//   zl probe flash ../../target/zl-build/avr-debug-blink-uno-main/app.hex \
//     --probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
//   zl probe verify ../../target/zl-build/avr-debug-blink-uno-main/app.hex \
//     --probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
//   （为什么烧写要在示例目录里跑：探针从**最近的 zl.toml** 的依赖里找芯片包，
//     `[boot.stk500]` 的页大小/波特率/签名都在那里 —— 在仓库根没有清单，就没有芯片事实。）
//
//   串口读回：115200 8N1（`screen /dev/cu.usbserial-1110 115200` 或任意串口工具）
//   预期：每 0.5 s 翻一次 D13，每秒一行 `UNO-ALIVE`。
//
// 引脚与事实的来源：
//   · **D13 = PB5**：Schematic Rev3 的 D13 网络 + ArduinoCore-avr `pins_arduino.h`
//     的 `LED_BUILTIN = 13`（见 packages/board/arduino/uno/zl.toml 的注释）；
//   · **PD1 = TXD、PD0 = RXD**：ATmega328P 数据手册 p.3 的引脚表（芯片包的 `[boot.stk500]`
//     里也是这两条）；板载 ATmega16U2 把它转成 USB 串口，所以一根 USB 线就够；
//   · **16 MHz**：板级包 `[clock] sysclk_hz`（板载 Y1 晶振）。
import "arduino/uno" as board
import "microchip/atmega328p" as chip

// D13 的 LED（板载，PB5）
periph led: Gpio.Output on chip.pb5
// USART0 的 TX（PD1）。RX（PD0）由芯片的 USART0 一起配，本示例只发不收。
periph console: Uart(baud = 115_200) on chip.pd1

// 两个不同周期共用一个 Timer0 溢出中断：
//   基准周期取能被 500 与 1000 整除的最大 d（= 10 ms），
//   500 ms = 50 次溢出、1 s = 100 次溢出，各带一个 SRAM 软件计数器。
every 500ms {
  led.toggle()
}

every 1s {
  console.write("UNO-ALIVE\r\n")
}
```


## blink-8051

**STC8H8K64U（8051）自研后端接进 `zl build` 的第一个 ZL 程序**（`docs/22` H3）。

以前 `zl build --target stc/mcs51` 只会收到一句"还没有 ZL→8051 的下译，请用
`cargo run -p zl-cgen-8051 --example blink8051`"；现在这条链是：

`.zl` → MIR → `zl_cgen_8051::lower`（8051 IR）→ 机器码 → **我们自己的 Intel HEX**
（`target/zl-build/mcs51-release-blink-8051-main/app.{hex,bin,lst}`）

一个外部工具都不调：本机没有 sdcc，LLVM 也完全没有 8051 后端。

这个程序：P3.4 每约「一圈空转」翻转一次（`toggle()` = 一条 `CPL bit`，`B2 B4`；
P3.4 的位地址 = 0xB0 + 4 = 0xB4，STC8H 手册 §10.1 位寻址区 p.834）。
**没有精确周期**：本批不支持 `every` 的软件分频（16 位重装上限 2.73 ms），所以用
软件空转做延时；而且工程里没有板级 `[clock]` ⇒ 连"空转一圈多久"都不该声称。
想要精确闪烁要等 8051 的 Timer0 分频下译（H3 的下一批）。

引脚：芯片包 `[pin.p3_4]`（`port = "3"` / `bit = 4`；`zl_pkg::port_index` 把数字端口
`"0".."5"` 映射成索引 0..5）。这块最小系统板的 P3.4 有没有 LED **未取证**（手册只给
引脚功能；板子原理图不在库里）⇒ **极性/是否点亮都未验证 ✗**。

**未验证 ✗**：本批只到"编译期 + 产物"。STC8H8K64U 的 USB-ISP 烧写链路在 2026-10-20
用**手写的** `blink8051` 验过 INIT/ERASE/WRITE（`zl-stc-usb`），但**这份由 ZL 源码
生成的产物一次都没烧过**，也没有读回能力。


源码：`examples/blink-8051/main.zl`


```zl
// **STC8H8K64U（8051）自研后端接进 `zl build` 的第一个 ZL 程序**（`docs/22` H3）。
//
// 以前 `zl build --target stc/mcs51` 只会收到一句"还没有 ZL→8051 的下译，请用
// `cargo run -p zl-cgen-8051 --example blink8051`"；现在这条链是：
//
//   `.zl` → MIR → `zl_cgen_8051::lower`（8051 IR）→ 机器码 → **我们自己的 Intel HEX**
//   （`target/zl-build/mcs51-release-blink-8051-main/app.{hex,bin,lst}`）
//
// 一个外部工具都不调：本机没有 sdcc，LLVM 也完全没有 8051 后端。
//
// 这个程序：P3.4 每约「一圈空转」翻转一次（`toggle()` = 一条 `CPL bit`，`B2 B4`；
// P3.4 的位地址 = 0xB0 + 4 = 0xB4，STC8H 手册 §10.1 位寻址区 p.834）。
// **没有精确周期**：本批不支持 `every` 的软件分频（16 位重装上限 2.73 ms），所以用
// 软件空转做延时；而且工程里没有板级 `[clock]` ⇒ 连"空转一圈多久"都不该声称。
// 想要精确闪烁要等 8051 的 Timer0 分频下译（H3 的下一批）。
//
// 引脚：芯片包 `[pin.p3_4]`（`port = "3"` / `bit = 4`；`zl_pkg::port_index` 把数字端口
// `"0".."5"` 映射成索引 0..5）。这块最小系统板的 P3.4 有没有 LED **未取证**（手册只给
// 引脚功能；板子原理图不在库里）⇒ **极性/是否点亮都未验证 ✗**。
//
// **未验证 ✗**：本批只到"编译期 + 产物"。STC8H8K64U 的 USB-ISP 烧写链路在 2026-10-20
// 用**手写的** `blink8051` 验过 INIT/ERASE/WRITE（`zl-stc-usb`），但**这份由 ZL 源码
// 生成的产物一次都没烧过**，也没有读回能力。
import "stc/stc8h8k64u" as chip

// P3.4：芯片包 `[pin.p3_4]`（port = "3"、bit = 4）。
periph led: Gpio.Output on chip.p3_4

fn main() {
  loop {
    led.toggle()
    // 软件空转（本批没有 `every` 分频/时基）：只要求"能编出来并真的在转"
    let i: u16 = 0
    while i < 20000u16 {
      i = i + 1u16
    }
  }
}
```


## native-backend

自研后端示例：**整数计算 + 控制流**（原生后端当前覆盖的构造）。

zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl

与 clang 后端相比：不生成 C、不调用 C 编译器、也不调用链接器——
由 zl 自己编码 Thumb-2 指令、自己写出 ELF。
（进程内还有个极简 Thumb 解释器，用于在开发机上验证这些指令真的算对了。）


源码：`examples/native-backend/main.zl`


```zl
// 自研后端示例：**整数计算 + 控制流**（原生后端当前覆盖的构造）。
//
//   zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl
//
// 与 clang 后端相比：不生成 C、不调用 C 编译器、也不调用链接器——
// 由 zl 自己编码 Thumb-2 指令、自己写出 ELF。
// （进程内还有个极简 Thumb 解释器，用于在开发机上验证这些指令真的算对了。）
fn sum3(a: u16, b: u16, c: u16) -> u16 {
  a + b + c
}

fn scaled(v: u16) -> u16 {
  let k: u16 = 3
  v * k
}

// 条件分支：两个分支都要能走对
fn bigger(a: u16, b: u16) -> u16 {
  if a > b {
    a
  } else {
    b
  }
}

// 循环：1+2+…+n
fn sum_to(n: u16) -> u16 {
  let i: u16 = 1
  let acc: u16 = 0
  while i <= n {
    acc = acc + i
    i = i + 1u16
  }
  acc
}

// 函数间调用（含嵌套调用）
fn twice(v: u16) -> u16 {
  v * 2u16
}

fn quad(v: u16) -> u16 {
  twice(twice(v))
}

fn mix(n: u16) -> u16 {
  sum3(sum_to(n), bigger(n, 3u16), quad(2u16))
}

// 状态单例：一个程序只能有一个 `state`，所有字段都放进去
// （数组写入 + 变量下标读取，含运行期越界检查；越界跳陷阱而不是静默访问）
type Point = { x: i16, y: i16 }
type Phase = Red | Green | Blue

state S = {
  slots: u16[4] = 0
  p: Point = Point(x = 3i16, y = 4i16)
  phase: Phase = Green
}

fn fill(a: u16, b: u16) -> u16 {
  state.slots[0] = 1u16
  state.slots[1] = 2u16
  state.slots[2] = 3u16
  state.slots[3] = 4u16
  let s: u16 = state.slots[0] + state.slots[1]
  s + state.slots[2] + state.slots[3] + a + b
}

fn at(i: u16) -> u16 {
  state.slots[i]
}

// 记录：字段读写（布局与 C 结构体一致：声明序、自然对齐）

fn shift_x(dx: i16) -> i16 {
  state.p.x = state.p.x + dx
  state.p.x + state.p.y
}

// 联合 + match：判别值分派（穷尽 match 由 HIR 保证）

fn phase_code() -> u16 {
  match state.phase {
    Red => 1u16
    Green => 2u16
    Blue => 3u16
  }
}

fn to_blue() -> u16 {
  state.phase = Blue
  phase_code()
}
```


## bench-kernel

基准内核：只用**两个后端都覆盖**的构造。

为什么要单独写一个：要比就得比同一个东西。外设、任务、中断、记录构造、
类型转换目前只有 clang 后端支持（见 /reference/capabilities），比不了。
这里限制在交集里：整数与位运算、局部变量、if/while/loop、函数调用、
状态标量字段、状态数组下标（含运行期越界检查）。
于是这几个数字可以横向对比：体积、构建耗时、执行步数（zl 侧由解释器数）。


源码：`examples/bench-kernel/main.zl`


```zl
// 基准内核：只用**两个后端都覆盖**的构造。
//
// 为什么要单独写一个：要比就得比同一个东西。外设、任务、中断、记录构造、
// 类型转换目前只有 clang 后端支持（见 /reference/capabilities），比不了。
// 这里限制在交集里：整数与位运算、局部变量、if/while/loop、函数调用、
// 状态标量字段、状态数组下标（含运行期越界检查）。
// 于是这几个数字可以横向对比：体积、构建耗时、执行步数（zl 侧由解释器数）。

state S = {
  buf: u16[16] = 0
  acc: u16 = 0
  x: u16 = 1
  y: u16 = 2
}

// 变量下标写数组 + 求和
fn fill_and_sum(n: u16) -> u16 {
  let i: u16 = 0
  while i < n {
    state.buf[i and 15u16] = i
    i = i +% 1
  }
  let j: u16 = 0
  let sum: u16 = 0
  while j < 16u16 {
    sum = sum +% state.buf[j]
    j = j +% 1
  }
  sum
}

// 函数调用链 + 状态字段读写（点逐步走动）
fn bump(d: u16) {
  state.x = state.x +% d
  state.y = state.y +% (d *% 2u16)
}

fn walk(n: u16) -> u16 {
  let i: u16 = 0
  let acc: u16 = 0
  while i < n {
    bump(3u16)
    acc = acc +% state.x +% state.y
    i = i +% 1
  }
  acc
}

// 位运算与移位混合
fn mix_bits(n: u16) -> u16 {
  let i: u16 = 0
  let v: u16 = 1u16
  let k: u16 = 0u16
  while i < n {
    v = (v << 1) xor (v >> 2) xor k
    k = k +% 3u16
    i = i +% 1
  }
  v
}

// `for` 区间循环 + 记录数组式的逐元素累加。
//
// 单独放一条是为了**看住循环变量的寄存器分配**：循环变量若落栈槽，
// 每轮要多两次访存（实测约 +3 条/轮）。`for` 在两个后端的交集里，可以横向比。
fn sum_for(n: u16) -> u16 {
  let acc: u16 = 0u16
  for i in 0u16..n {
    acc = acc +% (i *% 3u16)
  }
  acc
}

// 零参入口：`zl build --backend zl --stats` 会跑它并打印执行步数
fn bench() -> u16 {
  state.acc = fill_and_sum(64u16) +% walk(32u16) +% mix_bits(64u16) +% sum_for(64u16)
  state.acc
}
```


## 相关

- [安装与快速上手](/guide/getting-started)
- [构建、烧写与调试](/guide/build-and-flash)
