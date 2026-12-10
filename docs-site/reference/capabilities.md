---
title: 架构与能力矩阵
description: zhul 支持的目标 MCU 架构、语言特性与双后端能力支持总览
---

# 架构与能力矩阵

本页汇总 zhul 当前支持的目标平台与核心语言特性，便于快速确认项目选型。

## 支持的目标架构

| 架构家族 | 代表芯片 / 开发板 | 目标三元组 | `clang` 后端 | `zl` 原生后端 |
| --- | --- | --- | --- | --- |
| **ARM Cortex-M3/M4/M7/M0+** | STM32F103 (BluePill)、STM32F4/G0/G4/H7、GD32F103、APM32F103、RP2040/RP2350 | `thumbv7m-none-eabi` / `thumbv7em-none-eabihf` / `thumbv6m-none-eabi` | ✅ | ✅（`zl-arm`，ARMv7-M） |
| **RISC-V (RV32)** | ESP32-C3、ESP32-C6、CH32V003、GD32VF103 | `riscv32imc-unknown-none-elf` / `riscv32ec-unknown-none-elf` | ✅ | — |
| **Xtensa LX7** | ESP32-S3 | `xtensa-esp32s3-none-elf` | ✅ | ✅（`zl-cgen-xtensa`） |
| **AVR (8-bit)** | ATmega328P (Arduino Uno) | `avr-unknown-unknown` | ✅ | ✅（`zl-cgen-avr`） |
| **8051 (8-bit)** | STC8H8K64U / 经典 8051 | `mcs51-unknown-none` | — | ✅（`zl-cgen-8051`） |
| **宿主仿真（本机）** | macOS / Linux / Windows | 默认（`--run`） | ✅ | — |

### 正在开发中 / 欢迎社区认领

以下主流与特色指令集/芯片正在持续适配中，欢迎开发者通过 Issue 认领或提交 PR：

| 指令集 / 芯片家族 | 代表型号 | 当前状态 |
| --- | --- | --- |
| **RISC-V 原生后端 (`zl-riscv`)** | ESP32-C3/C6、CH32V003、GD32VF103、博流 BL616 | 🚧 开发中（免外部工具链直出 RV32 机器码） |
| **主流 ARM Cortex-M 芯片深化** | Nordic nRF52840/nRF5340、NXP LPC / i.MX RT、Renesas RA4M1（Uno R4）、TI MSPM0、雅特力 AT32、国民技术 N32 | 🚧 社区包外设驱动完善中 |
| **Xtensa LX6** | ESP32 经典款 | 🚧 开发中 |
| **MSP430 (16-bit)** | TI MSP430G2 / FR 超低功耗系列 | 🚧 开发中 |
| **PIC / dsPIC (8/16-bit)** | Microchip PIC16 / PIC18 / PIC24 | 🚧 开发中 |
| **STM8 (8-bit)** | ST STM8S / STM8L | 🚧 开发中 |
| **RL78 / PIC32 / 复古架构** | Renesas RL78、PIC32 (MIPS)、Z80 / 6502 | 🚧 探索中（欢迎社区认领） |

::: tip 1,500+ 芯片包生态与社区贡献
除上述 **21 个官方芯片包** 与 **14 个官方板级包**外，仓库 `packages/community/` 已预置 **1,483 个社区芯片包**（覆盖 ST、NXP、Nordic、TI、Renesas、Infineon、Silicon Labs、ArteryTek、Atmel、Cypress、Espressif、GigaDevice 等 16 家厂商）。欢迎使用 `zl svd` 适配并提交更多芯片与板级包，详见 [芯片包指南](/packages/chip)。
:::

## 语言特性支持总览

| 特性 | `clang` 后端 | `zl` 原生后端（`zl-arm`） | 说明 |
| --- | --- | --- | --- |
| 定宽整数（`u8`–`u64` / `i8`–`i64`）、`bool` | ✅ | ✅ | 无隐式提升，必须显式 `as` 转换 |
| 显式溢出运算（`+` / `+%` / `+|` / `+?` 等） | ✅ | ✅ | 语义一致，不依赖编译器开关 |
| 整除与取余（`/`、`%`） | ✅ | ✅ | 除零/模零确定性触发 trap |
| `if` / `else`、`while`、`for`、`loop` | ✅ | ✅ | 支持块表达式返回值 |
| 函数、多模块 `import`、`const` | ✅ | ✅ | 跨文件静态类型检查 |
| `state` 状态单例与记录 `record` | ✅ | ✅ | 编译期确定内存布局 |
| 定长数组与运行期越界检查 | ✅ | ✅ | 动态下标自动插入边界检查 |
| 联合类型（无载荷与带载荷）+ 穷尽 `match` | ✅ | ✅ | 漏写分支报 `E3007` |
| 调度与并发（`every`、`after`、`interrupt`、`critical`） | ✅ | ✅ | 语言内置周期任务、中断与临界区 |
| 外设绑定与操作（GPIO、ADC、PWM、UART、I2C、SPI） | ✅ | ⛔（报 `E8002`） | 引脚能力与冲突编译期校验（`E9010` / `E9011`） |
| 外设事件 `on <外设>.<事件>` 与看门狗 `on stall` | ✅ | ⛔（报 `E8002`） | 支持边缘触发、串口接收行缓冲等 |
| 浮点数（`f32` / `f64`）与字符串 `str` / `Buf` | ✅ | ⛔（报 `E8002`） | — |

::: tip 遇到不支持的特性时
如果代码中使用了 `zl` 原生后端暂未覆盖的特性，编译器会明确报 `E8002` 并指明具体位置与原因，此时去掉 `--backend zl` 即可使用 `clang` 后端构建。
:::

## 相关

- [自研后端 vs clang](/toolchain/backends)
- [编译性能与底层架构](/toolchain/performance)
- [错误码速查](/reference/diagnostics)
