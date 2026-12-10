<p align="center">
  <a href="https://zhul-lang.github.io/zhul/">
    <img src="assets/logo.svg" width="120" height="120" alt="zhul logo" />
  </a>
</p>

<h1 align="center">zhul</h1>

<p align="center">
  <strong>面向裸机 MCU 的现代嵌入式编程语言与高速原生 Rust 工具链</strong>
</p>

<p align="center">
  <a href="https://zhul-lang.github.io/zhul/"><img src="https://img.shields.io/badge/docs-zhul--lang.github.io-7c3aed?style=flat-square" alt="Documentation" /></a>
  <a href="https://github.com/zhul-lang/zhul/releases"><img src="https://img.shields.io/github/v/release/zhul-lang/zhul?style=flat-square&color=f59e0b" alt="Release" /></a>
  <a href="https://github.com/zhul-lang/zhul/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="License" /></a>
</p>

<p align="center">
  <a href="https://zhul-lang.github.io/zhul/">官方文档</a> ·
  <a href="https://zhul-lang.github.io/zhul/guide/getting-started">快速开始</a> ·
  <a href="https://zhul-lang.github.io/zhul/guide/examples">示例导览</a> ·
  <a href="https://zhul-lang.github.io/zhul/toolchain/performance">性能对比</a>
</p>

---

**zhul** 是一门面向微控制器（MCU）裸机与轻量固件的静态编译语言，采用单栈 Rust 工具链 `zl`。它把引脚接线、寄存器与芯片差异沉淀到包里，让业务代码只关注控制逻辑；把能在编译期发现的错误全部拦在编译期；并通过自研单进程原生编译器带来 **比 `clang` 快 3.3×–3.5×** 的编译速度。

## 核心特性

- **极速自研原生后端（比 `clang` 快 3.3×–3.5×）**：单进程 Rust 直接完成 `MIR → 目标机器码 → 自包含 ELF/BIN/HEX`，跳过 C 转译、LLVM 管线与外部链接器，零外部工具链依赖。
- **引脚与硬件能力编译期检查**：`periph led: Gpio.Output on board.led1` 在构建期静态校验引脚能力（`E9010`）与引脚冲突（`E9011`），不把接线错误留到上电排查。
- **显式溢出语义**：`+` / `+%` / `+|` / `+?` 明确区分默认检查、环绕、饱和与强制检查，算术行为不依赖编译器开关。
- **内建状态机与调度原语**：`state` 单例、穷尽 `match`、`every` / `after` 周期调度、`interrupt` 与 `critical` 临界区均为语言一级语法。
- **无硬件宿主仿真**：`zl build --run` 直接在本机运行逻辑并输出状态与 GPIO 变化轨迹，支持 `--irq` 注入虚拟中断。
- **官方 SVD 自动生成芯片包**：`zl svd` 直接解析厂商 CMSIS-SVD 生成寄存器映射与中断向量表。
- **开箱即用的工具链**：内置 `zl fmt`、`zl test`、`zl pkg`、`zl flash`、`zl explain` 与 `zl lsp`（支持 VS Code / JetBrains）。

## 编译速度对比（`zl` 原生后端 vs `clang`）

同一基准内核（`examples/bench-kernel/main.zl`，Apple Silicon 实测 5 轮中位数）：

| 构建方式 | 中位耗时 | 相对速度 | 固件体积 | 外部依赖 |
| --- | --- | --- | --- | --- |
| **`zl` 自研原生后端 (`--backend zl`)** | **141.4 ms** | **快 3.3×–3.5×** | **710 B** | **无** |
| `clang` 后端（Debug 冷构建） | 460.4 ms | 1.0× | 710 B | `clang` + 链接器 |
| `clang` 后端（Release 冷构建） | 492.8 ms | 0.93× | 710 B | `clang` + 链接器 |

> 完整架构解析与复现方法见 [编译性能与底层架构](https://zhul-lang.github.io/zhul/toolchain/performance)。

## 快速开始

### 安装

需要 Rust stable 工具链：

```bash
git clone https://github.com/zhul-lang/zhul.git
cd zhul
cargo build --release -p zl
export PATH="$PWD/target/release:$PATH"
```

### 第一个程序

```zl
import "zhul/bluepill" as board

periph led: Gpio.Output(active_low = true) on board.led1

state S = {
  lit: bool = false
  ticks: u16 = 0
}

every 100ms {
  state.ticks = state.ticks +% 1
  state.lit = state.ticks % 2u16 == 0u16
  led.set(state.lit)
}
```

### 运行与构建

```bash
# 1. 宿主仿真（无需硬件）
zl build --run examples/blink/main.zl

# 2. 真机构建（产出 ELF/BIN 与 Flash/RAM/栈报告）
zl build --target thumbv7m-none-eabi --release examples/blink/main.zl

# 3. 使用自研原生后端（零外部工具链、极速编译）
zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl
```

## 支持的目标架构

| 架构家族 | 代表芯片 / 开发板 | `clang` 后端 | `zl` 原生后端 |
| --- | --- | --- | --- |
| **ARM Cortex-M** | STM32F1/F4/G0/G4/H7、GD32F103、APM32F103、RP2040/RP2350 | ✅ | ✅ (`zl-arm`) |
| **RISC-V (RV32)** | ESP32-C3、ESP32-C6、CH32V003、GD32VF103 | ✅ | — |
| **Xtensa LX7** | ESP32-S3 | ✅ | ✅ (`zl-cgen-xtensa`) |
| **AVR (8-bit)** | ATmega328P (Arduino Uno) | ✅ | ✅ (`zl-cgen-avr`) |
| **8051 (8-bit)** | STC8H / STC89C52 | — | ✅ (`zl-cgen-8051`) |

## 生态与仓库结构

- [**`zhul`**](https://github.com/zhul-lang/zhul) — 语言编译器、原生后端、`zl` CLI、包管理、LSP 与官方芯片/板级包
- [**`zhul-simulation`**](https://github.com/zhul-lang/zhul-simulation) — 独立电路与多架构固件仿真平台
- **官方文档站**：https://zhul-lang.github.io/zhul/

```text
zhul/
├── crates/       # 编译器前端、MIR、多架构代码生成后端、包管理、LSP 与 CLI
├── packages/     # 官方芯片包（SVD 生成）、板级包与驱动包
├── examples/     # 可运行示例集（宿主仿真与真机固件）
├── editors/      # VS Code 与 JetBrains 插件（经由 zl lsp）
├── docs-site/    # 官方文档站（VitePress）
└── spec/         # 语言文法、标准库与诊断码权威规范
```

## 参与贡献

欢迎提交 Issue 和 Pull Request！贡献前请先阅读 [CONTRIBUTING.md](https://github.com/zhul-lang/.github/blob/main/CONTRIBUTING.md)。

```bash
# 运行完整测试套件
cargo test --workspace
```

## 许可证

本项目采用 **MIT OR Apache-2.0** 双许可证授权，详情见 [LICENSE-MIT](LICENSE-MIT) 与 [LICENSE-APACHE](LICENSE-APACHE)。
