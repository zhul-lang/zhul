---
title: 安装与第一个程序
description: 从零到 LED 闪烁：宿主档先跑通，再上真机
---

# 安装与第一个程序

## 需要什么

| 依赖 | 用途 | 必需性 |
| --- | --- | --- |
| Rust 工具链（stable） | 从源码构建 `zl` | 从源码安装时必需 |
| C 编译器（`cc` / `clang` / `arm-none-eabi-gcc`） | `clang` 后端的后端编译器 | 用 `clang` 后端时必需 |
| `rust-lld`（随 Rust 提供） | 真机档链接（没有 `arm-none-eabi-gcc` 也能用） | 真机档必需 |
| `st-flash` / `openocd` | 把 BIN 烧进板子 | 烧写时必需 |
| Node.js + pnpm | **只**用于本地构建本文档站 | 可选 |

::: info 自研后端不需要 C 编译器
`zl build --backend zl` 由zhul自己产出机器码并自己写 ELF，
**不调用 C 编译器、也不调用链接器**。详见 [代码生成后端](/toolchain/backends)。
:::

## 安装

```console
# 从源码构建（当前推荐方式）
$ git clone <仓库地址> && cd zhul
$ cargo build --release -p zl
$ ./target/release/zl --help

# 把 zl 放进 PATH（可选）
$ export PATH="$PWD/target/release:$PATH"
```

本文档里所有命令都写作 `zl`，等价于 `cargo run -q -p zl --`（在源码树里）。

## 第一个程序：LED 闪烁

在zhul里，**"板子上有哪颗灯"属于板级包，"多久变一次"属于业务代码**。
业务代码只引用板级包导出的名字，因此换板子时改的是包，不是逻辑。

```zl
import "zhul/bluepill" as board

// 声明一个外设句柄：它是"输出"，接在板级包导出的 led1 上
periph led: Gpio.Output(active_low = true) on board.led1

// 状态：跨调度周期保留的数据
state S = {
  lit: bool = false
  ticks: u16 = 0
}

// 周期任务：每 100ms 执行一次
every 100ms {
  state.ticks = state.ticks +% 1
  state.lit = state.ticks % 2u16 == 0u16
  led.set(state.lit)
}
```

### 先在宿主档跑

宿主档把程序编成本机可执行文件直接运行，把状态与 GPIO 轨迹打印出来——
**不需要硬件**，适合快速迭代逻辑：

```console
$ zl build --run src/main.zl
zl: state lit=0 ticks=10
zl: ticks=1000
zl: gpio[0] writes=10 transitions=5 last=0
```

输出怎么读：

| 行 | 含义 |
| --- | --- |
| `zl: state …` | 结束时状态单例的字段值（记录按 `字段.子字段` 展开） |
| `zl: gpio[n] writes=… transitions=… last=…` | 第 n 个外设句柄被写了多少次、翻转了多少次、最后电平 |
| `zl: ticks=…` | 仿真推进了多少个 tick（默认 1000，用 `--ticks` 改） |

::: tip 宿主档能验证什么
行为逻辑、状态机分支、边界条件、GPIO 时序关系。
**不能**验证真实电气特性、寄存器细节、时序精度——那些属于真机档。
:::

### 再上真机档

```console
$ zl build --target thumbv7m-none-eabi src/main.zl
目标：thumbv7m-none-eabi（STM32F103C8T6）
Flash 7182/65536 B（11.0%）｜ RAM 静态 1848+栈上界 162=2010/20480 B（9.8%）
  栈上界口径：语言层调用链最长帧路径 + 每帧 16 B 余量 + 中断嵌套预留 128 B（不含运行时 C 函数自身的帧）
  .isr_vector       180 B  Flash
  .text             …
已链接 target/zl-build/thumbv7m-debug-src-main/app.elf；Flash 镜像 …/app.bin（7256 字节）
向量表：@0x08000000 SP=0x20005000 Reset=0x08000F0D
```

产物：

| 文件 | 用途 |
| --- | --- |
| `app.elf` | 带符号与段的完整镜像，用于调试器 / `objdump` / `nm` |
| `app.bin` | 纯 Flash 镜像，用于烧写 |

资源报告的四项含义与"栈上界"口径见 [构建、烧写与调试](/guide/build-and-flash#资源报告怎么读)。

## 用自研后端试一次

```console
$ zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl
后端：zl（自研 ARMv7-M 后端，不经 C 编译器/链接器）
已生成 …/app.elf（… 字节）｜ …/app.bin（… 字节）
入口：0x08000040（Reset_Handler）
  .data              32 B
  .isr_vector        64 B
  .text             758 B
符号（16 个）：$d、$t、Reset_Handler、at、bigger、fill、mix、…
```

自研后端目前只覆盖"纯计算 + 状态 + 数组/记录/联合"这一块，
遇到外设与周期任务会**明确报 `E8002` 并点名缺什么**（见 [后端覆盖范围](/toolchain/backends#自研后端-zl-arm-的覆盖范围)）。

## 下一步

- 写一个真实工程：[项目结构与 zl.toml](/guide/project)
- 把语言过一遍：[语言总览](/language/)
- 看别人怎么写：[示例导览](/guide/examples)
