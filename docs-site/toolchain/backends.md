---
title: 自研后端 vs clang
description: zhul 两条代码生成后端的原理、选型建议与能力支持范围
---

# 自研后端 vs clang

zhul 提供两个代码生成后端，可根据项目需求随时切换：

| 对比项 | `zl` 自研原生后端 | `clang` 后端（默认） |
| --- | --- | --- |
| 编译管线 | `MIR → 目标机器码 → 自包含 ELF/BIN/HEX` | `MIR → C 源码 → C 编译器 → 外部链接器` |
| 外部工具依赖 | **无（单进程零依赖）** | 需要 `clang` / `arm-none-eabi-gcc` + 链接器 |
| 编译速度 | **141.4 ms（快 3.3×–3.5×）** | 460.4 ms（Debug）/ 492.8 ms（Release） |
| 产物形式 | `.elf`、`.bin`、`.hex` | `.c`、`.o`、`.elf`、`.bin` |
| 可审阅 C 源码 | 否（支持反汇编与 `--stats` 解释执行） | 是（通过 `--emit-c` 输出） |
| 语言与外设覆盖 | 核心计算、状态、调度、中断与多架构原生编码 | 全量语言特性与芯片包外设驱动 |

## 如何切换后端

既可以在命令行通过 `--backend` 指定，也可以在 `zl.toml` 中设置默认值：

```toml
# zl.toml
[build]
backend = "zl"     # 可选 "zl" 或 "clang"
```

```console
$ zl build --target thumbv7m-none-eabi --backend zl src/main.zl
$ zl build --target thumbv7m-none-eabi --backend clang src/main.zl
```

优先级：`--backend` > `zl.toml [build] backend` > 芯片包默认后端 > `clang`。

## `zl` 自研原生后端

zhul 的自研原生后端完全用 Rust 实现，跳过 C 转译与 LLVM，直接把 MIR 编码为目标架构机器码并在进程内组装最终固件：

- **ARMv7-M（`zl-arm`）**：直接编码 Thumb-2 指令集，产出标准 ELF 与 BIN，包含向量表与 `Reset_Handler`。支持 `--stats` 调用内置 Thumb 解释器直接验证结果并统计指令数与估算周期。
- **AVR（`zl-cgen-avr`）**：直接编码 AVR 指令集（如 ATmega328P / Arduino Uno）。
- **8051（`zl-cgen-8051`）**：直接编码 8051 指令集并直接生成 Intel HEX。
- **Xtensa LX7（`zl-cgen-xtensa`）**：直接编码 ESP32-S3 原生指令集。

### `zl-arm` 当前支持范围

| 类别 | 支持状态 | 说明 |
| --- | --- | --- |
| 算术、位运算、整除与取余 | ✅ 支持 | 含硬件除法 `UDIV`/`SDIV` 与规范化的溢出/除零语义 |
| 局部变量、函数调用（含嵌套） | ✅ 支持 | 自动寄存器分配（`r4–r7`）与栈帧管理 |
| 控制流（`if`/`else`/`while`/`for`/`loop`） | ✅ 支持 | 循环变量优先驻留寄存器 |
| `state` 状态字段与 `.data` 初值 | ✅ 支持 | 自动布局到 RAM 并生成启动初始化 |
| 数组下标与记录字段读写 | ✅ 支持 | 动态数组下标内置运行期越界检查 |
| 联合类型（含无载荷与带载荷）+ 穷尽 `match` | ✅ 支持 | 完整支持构造与模式绑定 |
| 并发原语（`every`/`after`/`interrupt`/`critical`） | ✅ 支持 | 内置 SysTick 调度、NVIC 中断向量安装与 PRIMASK 临界区 |
| 复杂外设驱动与外设事件 `on <外设>.<事件>` | ⛔ 暂走 `clang` | 遇到未覆盖构造会明确报 `E8002` 并指出原因，不会静默出错 |

## `clang` 后端

`clang` 后端将 MIR 降级为干净、受限的 C 子集，再交由系统或交叉 C 编译器与链接器构建：

- **全量覆盖**：支持所有外设驱动（GPIO、ADC、PWM、UART、I2C、SPI 等）、外设事件、看门狗以及宿主档仿真（`--run`）。
- **可审阅输出**：通过 `--emit-c build/main.c` 可导出生成的 C 源码用于审计或调试。
- **发布优化**：使用 `--release` 自动启用 `-O2` 与 `--gc-sections` 死代码消除。

## 选型建议

- **追求极速编译、零外部工具链依赖，或目标为 AVR / 8051 / Xtensa / ARM 核心算法与调度**：优先选择 `--backend zl`。
- **需要完整外设生态（I2C/SPI/UART/ADC/PWM 等）或需要在本机运行 `--run` 宿主仿真**：使用默认的 `--backend clang`。

## 相关

- [编译性能与底层架构](/toolchain/performance)
- [架构与能力矩阵](/reference/capabilities)
- [命令行参考](/toolchain/cli)
