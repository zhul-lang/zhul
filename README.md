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
  <a href="https://zhul-lang.github.io/zhul/reference/capabilities"><img src="https://img.shields.io/badge/ISAs-ARM%20%7C%20RISC--V%20%7C%20Xtensa%20%7C%20AVR%20%7C%208051-10b981?style=flat-square" alt="Supported ISAs" /></a>
  <a href="https://github.com/zhul-lang/zhul/discussions"><img src="https://img.shields.io/badge/community-Discussions-8b5cf6?style=flat-square" alt="Community Discussions" /></a>
  <a href="https://github.com/zhul-lang/zhul/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="License" /></a>
</p>

<p align="center">
  <a href="https://zhul-lang.github.io/zhul/">官方文档</a> ·
  <a href="https://zhul-lang.github.io/zhul/guide/getting-started">快速开始</a> ·
  <a href="https://zhul-lang.github.io/zhul/guide/examples">示例导览</a> ·
  <a href="https://zhul-lang.github.io/zhul/toolchain/performance">性能对比</a> ·
  <a href="https://github.com/zhul-lang/zhul/discussions">社区讨论</a>
</p>

---

**zhul** 是一门面向微控制器（MCU）裸机与轻量固件的静态编译语言，采用单栈 Rust 工具链 `zl`。它把引脚接线、寄存器与芯片差异沉淀到包里，让业务代码只关注控制逻辑；把能在编译期发现的错误全部拦在编译期；并通过自研单进程原生编译器带来 **比 `clang` 快 3.3×–3.5×** 的编译速度。

## 核心特性

- **一套语言覆盖 5 大 MCU 指令集**：ARM Cortex-M、RISC-V、Xtensa、AVR、8051 共用同一套语法与 `zl` 工具链，已内置 **21 个官方芯片包**、**14 个官方板级包** 与 **1,483 个社区芯片包**（覆盖 ST、NXP、Nordic、TI、Renesas、Infineon、Espressif、WCH、GigaDevice 等 16 家厂商）。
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

**macOS / Linux（Homebrew 或一键脚本）**

```bash
# Homebrew（macOS & Linux）
brew install zhul-lang/tap/zhul

# Linux / macOS 通用一键安装脚本（自动校验 SHA256）
curl -fsSL https://raw.githubusercontent.com/zhul-lang/zhul/main/install.sh | sh
```

**Linux 发行版包（Debian / Ubuntu / Fedora / Arch）**

```bash
# Debian / Ubuntu (.deb，来自 GitHub Releases)
sudo dpkg -i zl_0.3.0_amd64.deb

# Fedora / RHEL / openSUSE (.rpm，来自 GitHub Releases)
sudo dnf install ./zl-0.3.0-1.x86_64.rpm

# Arch Linux (AUR)
yay -S zhul-bin
```

**Windows（Scoop / Winget）**

```powershell
# Scoop
scoop bucket add zhul https://github.com/zhul-lang/scoop-bucket
scoop install zhul

# Winget（提交审核入库后生效）
winget install zhul-lang.zhul
```

**从源码构建（任意平台，需 Rust stable）**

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

## 支持的指令集与芯片生态

**zhul** 用一套统一的语言和工具链打通从 8 位经典单片机到 32 位高性能 MCU 的 **5 大主流指令集**：

| 指令集架构（ISA） | 官方已适配代表芯片 / 开发板 | `clang` 后端 | `zl` 原生后端 |
| --- | --- | --- | --- |
| **ARM Cortex-M** (M0+/M3/M4/M7/M33) | STM32F1/F4/G0/G4/H7、GD32F103、RP2040/RP2350（BluePill、Pico / Pico 2） | ✅ | ✅ (`zl-arm`) |
| **RISC-V** (RV32IMC / RV32EC) | ESP32-C3、ESP32-C6、CH32V003、CH592F、GD32VF103（Longan Nano） | ✅ | — |
| **Xtensa** (LX7 / LX106) | ESP32-S3、ESP8266 | ✅ | ✅ (`zl-cgen-xtensa`) |
| **AVR** (8-bit) | ATmega328P（Arduino Uno） | ✅ | ✅ (`zl-cgen-avr`) |
| **8051 / MCS-51** (8-bit) | STC8H8K64U（直出 Intel HEX） | — | ✅ (`zl-cgen-8051`) |
| **RISC-V 原生后端** (`zl-riscv`) | ESP32-C3/C6、CH32V003、GD32VF103、BL616 | ✅ | 🚧 开发中 |
| **MSP430** (16-bit) | TI MSP430G2 / FR 系列超低功耗 MCU | 🚧 开发中 | 🚧 规划中 |
| **PIC / dsPIC** (8/16-bit) | Microchip PIC16 / PIC18 / PIC24 | 🚧 开发中 | 🚧 规划中 |
| **STM8** (8-bit) | ST STM8S / STM8L 经典低成本 MCU | 🚧 开发中 | 🚧 规划中 |
| **RL78 / MIPS / 复古架构** | Renesas RL78、PIC32 (MIPS)、ESP32 (Xtensa LX6)、Z80 / 6502 | 🚧 探索中 | 🚧 欢迎认领 |

**芯片包生态**：已内置 **21 个官方芯片包**、**14 个官方板级包**，并在 `packages/community/` 预置 **1,483 个社区芯片包**（覆盖 **ST、NXP、Nordic nRF52/53、TI MSPM0、Renesas RA、Infineon、Silicon Labs、ArteryTek 雅特力 AT32、Atmel、Cypress、Espressif、GigaDevice、Raspberry Pi** 等 16 家厂商，其中 Nordic / NXP / TI / Renesas / 雅特力等主流芯片的完整外设驱动与真板验证正在持续推进中）。

### 欢迎加入适配更多芯片与指令集 Package

zhul 将「芯片事实」与「语言/业务」彻底解耦，让适配一颗新芯片像写一个轻量包一样简单，**非常欢迎社区开发者提交 PR 贡献更多芯片包与板级包**：

```bash
# 1. 用芯片厂商官方 CMSIS-SVD 自动生成寄存器映射与中断表
zl svd vendor/YOUR_CHIP.svd --name <vendor>/<chip> -o packages/chip

# 2. 在 chip.toml 补齐封装引脚能力表 [pin.*]，按需补充板级包 packages/board/
# 3. 校验包规范并提交 Pull Request
zl pkg check packages/chip/<vendor>/<chip>
```

详细适配教程见 [芯片包开发指南](https://zhul-lang.github.io/zhul/packages/chip) 与 [由 SVD 生成芯片包](https://zhul-lang.github.io/zhul/packages/svd)。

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

## 社区与贡献

- **社区讨论（Q&A / 芯片适配需求 / 作品展示）**：[GitHub Discussions](https://github.com/zhul-lang/zhul/discussions)
- **提交 Bug 或认领开发板适配**：[GitHub Issues](https://github.com/zhul-lang/zhul/issues/new/choose)
- **贡献指南**：请先阅读 [CONTRIBUTING.md](https://github.com/zhul-lang/.github/blob/main/CONTRIBUTING.md) 与 [SUPPORT.md](https://github.com/zhul-lang/.github/blob/main/SUPPORT.md)

```bash
# 运行完整测试套件
cargo test --workspace
```

## 许可证

本项目采用 **MIT OR Apache-2.0** 双许可证授权，详情见 [LICENSE-MIT](LICENSE-MIT) 与 [LICENSE-APACHE](LICENSE-APACHE)。
