---
title: 外设类型与方法
description: zhul 标准库外设类型、配置参数、常用方法与事件速查手册
---

# 外设类型与方法

在 zhul 中，外设是**显式绑定到引脚**的强类型对象：声明时说明「外设种类与参数」以及「绑定的板级引脚」，编译器会在构建期验证引脚能力（`E9010`）与引脚冲突（`E9011`）。

```zl
import "zhul/bluepill" as board

periph led:     Gpio.Output(active_low = true) on board.led1
periph button:  Gpio.InputPullUp               on board.btn1
periph knob:    AnalogIn                       on board.ldr1
periph lamp:    Pwm(hz = 1_000)                on board.pwm1
periph console: Uart(baud = 115_200)           on board.usart1
```

## 外设类型一览

| 外设族 | 具体类型路径 | 用途 |
| --- | --- | --- |
| **Gpio** | `Gpio.Output`、`Gpio.Input`、`Gpio.InputPullUp`、`Gpio.InputPullDown`、`Gpio.OpenDrain`、`Gpio.Exti` | 数字电平输出、输入读取与边沿触发中断 |
| **Pwm** | `Pwm` | 单通道 PWM 占空比与频率控制 |
| **PwmPair** | `PwmPair` | 带死区时间的互补 PWM 对（电机驱动 / 电源拓扑） |
| **PwmCapture** | `PwmCapture` | PWM 输入脉冲与边沿捕获 |
| **Timer** | `Timer`、`Timer.Capture` | 硬件定时器与输入捕获 |
| **AnalogIn** | `AnalogIn` / `Adc` | 模拟电压采样（ADC） |
| **Uart** | `Uart` | 异步串口收发与行缓冲事件 |
| **I2c** | `I2c` / `I2c.Master` | I²C 主机总线读写与设备探测 |
| **Spi** | `Spi` / `Spi.Master` | SPI 主机全双工传输 |
| **Can** | `Can` | CAN 总线帧收发 |
| **无线与网络** | `Wifi`、`Bluetooth`、`Ieee802154`、`Zigbee`、`Thread`、`Net` | ESP32-C3/C6/S3 等无线芯片的网络与短距协议栈 |

---

## 配置参数

声明外设时通过小括号具名参数进行配置。参数名拼写错误报 `E9210`，取值非法报 `E9211`。

| 外设族 | 参数 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| **Gpio** | `active_low` | `bool` | `false` | 低电平有效（如共阳 LED：`set(true)` 输出低电平） |
| **Gpio** | `open_drain` | `bool` | `false` | 配置为开漏输出（需外部上拉电阻） |
| **Gpio** | `speed_mhz` | `u32` | — | 引脚翻转速率等级（MHz） |
| **Gpio** | `edge` | `u32` | `3` | `Gpio.Exti` 边沿极性：`1`=上升沿、`2`=下降沿、`3`=双边沿 |
| **Pwm** | `hz` | `u32` | — | PWM 载波频率（Hz） |
| **Pwm** | `align` | `u32` | `1` | 对齐模式：`1`=边沿对齐、`2`/`3`/`4`=中央对齐 |
| **Pwm** | `invert` | `bool` | `false` | 输出极性反相 |
| **PwmPair** | `hz` | `u32` | — | 互补对频率（Hz） |
| **PwmPair** | `dead_time_ns` | `u32` | — | 互补通道死区时间（ns） |
| **PwmPair** | `fault_gpio` / `fault_polarity` / `fault_mode` | `u32` | — | 硬件过流/故障关断引脚、极性与响应模式（`0`=锁存 OST、`1`=逐周期 CBC） |
| **PwmPair** | `sync_group` / `phase_ticks` | `u32` | — | 多通道定时器同步组与相位偏移 |
| **PwmCapture** | `edge` / `prescale` / `invert` | `u32` / `bool` | — | 捕获边沿（`1`=上升、`2`=下降、`3`=双边沿）、输入预分频（`1..=256`）与输入反相 |
| **AnalogIn** | `resolution_bits` | `u32` | — | ADC 采样分辨率（如 10 / 12 位） |
| **AnalogIn** | `continuous` | `bool` | `false` | 启用连续转换模式 |
| **Uart** | `baud` | `u32` | — | 波特率（如 `115_200`、`9_600`） |
| **Uart** | `data_bits` / `parity` / `stop` | — | `8 / None / 1` | 串口帧格式配置 |
| **I2c** | `speed` | `enum` | `Standard` | 总线速率：`Standard`（100 kHz）或 `Fast`（400 kHz） |
| **I2c** | `addr_bits` | `u32` | `7` | 从机地址位数：`7` 或 `10` |
| **Spi** | `mode` | `u32` | `0` | SPI 时钟极性与相位模式（`0..=3`） |
| **Spi** | `hz` | `u32` | — | SPI 时钟频率（Hz） |
| **Can** | `bitrate` | `u32` | — | CAN 总线波特率（如 `500_000`） |

---

## 常用方法

### Gpio

| 方法 | 返回 | 说明 |
| --- | --- | --- |
| `set(level: bool)` | `()` | 设置输出逻辑电平（自动处理 `active_low`） |
| `high()` / `low()` | `()` | 输出逻辑高 / 低电平 |
| `toggle()` | `()` | 翻转当前输出电平 |
| `is_high()` / `is_low()` | `bool` | 读取输入引脚当前电平状态 |
| `last_write()` | `bool` | 读取该输出句柄最近一次写入的逻辑值 |

### Pwm / PwmPair / PwmCapture

| 方法 | 返回 | 说明 |
| --- | --- | --- |
| `set(percent: u8)` | `()` | 按百分比（`0..=100`）设置占空比 |
| `set_raw(raw: u16)` | `()` | 直接设置比较寄存器原始值 |
| `enable()` / `disable()` | `()` | 开启或安全关断 PWM 输出 |
| `hz(freq: u32)` | `()` | 运行期动态调整 PWM 频率 |
| `capture()` | `u32` | 读取最近一次输入捕获计数（`PwmCapture`） |

### AnalogIn（ADC）

| 方法 | 返回 | 说明 |
| --- | --- | --- |
| `read()` | `u16` | 执行一次 ADC 采样并返回原始数字值 |
| `read_mv()` | `u16` | 返回换算后的毫伏电压值（mV） |

### Uart

| 方法 | 返回 | 说明 |
| --- | --- | --- |
| `write(data)` | `()` | 发送字节数组、字符串或数值 |
| `write_bytes(buf)` | `()` | 批量发送字节切片 |
| `read()` | `u8` | 读取一个接收字节 |
| `available()` | `u32` | 返回接收缓冲区当前可读字节数 |

### I2c & Spi

| 外设 | 方法 | 说明 |
| --- | --- | --- |
| **I2c** | `write(addr, data)` | 向指定从机地址写入数据 |
| **I2c** | `read(addr, out)` | 从指定从机地址读取数据 |
| **I2c** | `write_read(addr, tx, rx)` | 写寄存器地址后重复起始读取（传感器读寄存器常用） |
| **I2c** | `probe(addr)` | 探测总线上指定地址是否有设备应答（返回 `bool`） |
| **Spi** | `write(tx)` | 仅发送字节序列 |
| **Spi** | `transfer(tx, rx)` | 全双工同步收发 |

---

## 外设事件（`on <句柄>.<事件>`）

zhul 允许在顶层声明外设事件处理器，以声明式风格响应硬件状态变化：

| 外设族 | 事件 | 说明 |
| --- | --- | --- |
| **Gpio** | `on btn.edge` | 输入引脚电平边沿变化时触发 |
| **AnalogIn** | `on adc.conversion` | ADC 转换完成时触发 |
| **Uart** | `on console.line(max = N) as buf` | 收到完整一行（以 `\n` 结尾）时触发，自动填入定长缓冲 |
| **Uart** | `on console.rx_full` / `tx_empty` | 接收缓冲满或发送队列空时触发 |

## 相关

- [外设与引脚绑定](/language/peripherals)
- [芯片包](/packages/chip) ｜ [板级包](/packages/board)
- [内建函数](/stdlib/)
