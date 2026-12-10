---
title: 安装与快速上手
description: 5 分钟从零安装 zhul 并跑通第一个 LED 闪烁程序
---

## 环境准备

| 依赖 | 用途 | 是否必需 |
| --- | --- | --- |
| Rust 工具链（stable） | 从源码编译 `zl` | 从源码安装时必需 |
| `clang` / `arm-none-eabi-gcc` | 使用默认 `clang` 后端编译真机固件 | 仅使用 `clang` 后端时需要 |
| `st-flash` / `openocd` / `probe-rs` | 将编译好的固件烧录到开发板 | 烧录真机时需要 |

:::tip[零外部工具链模式]
使用自研原生后端（`zl build --backend zl`）时，编译器直接产出机器码与 ELF/BIN/HEX，**不需要安装 `clang`、`gcc` 或任何外部链接器**。详见 [自研后端 vs clang](/toolchain/backends)。
:::

## 安装 `zl`

### macOS（Homebrew / 一键脚本）

```console
$ brew install zhul-lang/tap/zhul
$ zl --version
```

### Linux（一键脚本 / `.deb` / `.rpm` / Homebrew / AUR）

```console
# 通用一键安装脚本（自动识别架构并校验 SHA256）
$ curl -fsSL https://raw.githubusercontent.com/zhul-lang/zhul/main/install.sh | sh

# Debian / Ubuntu（从 GitHub Releases 下载 .deb）
$ sudo dpkg -i zl_0.3.0_amd64.deb

# Fedora / RHEL / openSUSE（从 GitHub Releases 下载 .rpm）
$ sudo dnf install ./zl-0.3.0-1.x86_64.rpm

# Arch Linux（AUR）
$ yay -S zhul-bin

# Homebrew on Linux
$ brew install zhul-lang/tap/zhul
```

### Windows（Scoop / Winget）

```powershell
# Scoop（推荐，免审核即时更新）
scoop bucket add zhul https://github.com/zhul-lang/scoop-bucket
scoop install zhul

# Winget（官方源收录后可用）
winget install zhul-lang.zhul
```

### 从源码构建（任意平台）

```console
$ git clone https://github.com/zhul-lang/zhul.git
$ cd zhul
$ cargo build --release -p zl
$ export PATH="$PWD/target/release:$PATH"
$ zl --help
```

## 第一个程序：LED 闪烁

在 zhul 中，**板子上有哪些引脚属于板级包，控制逻辑属于应用代码**。新建 `src/main.zl`：

```zl
import "zhul/bluepill" as board

// 将板载 led1 绑定为输出外设
periph led: Gpio.Output(active_low = true) on board.led1

// 跨周期持久化的状态
state S = {
  lit: bool = false
  ticks: u16 = 0
}

// 每 100ms 执行一次
every 100ms {
  state.ticks = state.ticks +% 1
  state.lit = state.ticks % 2u16 == 0u16
  led.set(state.lit)
}
```

### 1. 先在宿主档仿真运行（无需开发板）

宿主档会把程序编译为本机可执行文件运行，并输出状态与 GPIO 变化轨迹，非常适合快速验证逻辑：

```console
$ zl build --run src/main.zl
zl: state lit=0 ticks=10
zl: ticks=1000
zl: gpio[0] writes=10 transitions=5 last=0
```

- `zl: state ...`：仿真结束时的状态字段值。
- `zl: gpio[0] ...`：外设句柄的写入次数、电平翻转次数与最终电平。
- `zl: ticks=1000`：默认仿真 1000 个 tick，可通过 `--ticks` 自定义。

### 2. 编译为真机固件

指定目标三元组即可产出可直接烧录的 `app.elf` / `app.bin`，并自动打印 Flash、RAM 与栈上界报告：

```console
$ zl build --target thumbv7m-none-eabi --release src/main.zl
目标：thumbv7m-none-eabi（STM32F103C8T6）
Flash 3628/65536 B（5.5%）｜ RAM 静态 120+栈上界 162=282/20480 B（1.4%）
已链接 target/zl-build/thumbv7m-release-src-main/app.elf；Flash 镜像 …/app.bin
向量表：@0x08000000 SP=0x20005000 Reset=0x08000205
```

- `app.elf`：带符号表的完整镜像，用于调试器与反汇编。
- `app.bin`：纯二进制 Flash 镜像，可直接烧录到开发板。

### 3. 体验自研原生后端（比 `clang` 快 3.3×–3.5×）

无需任何外部 C 编译器或链接器，单进程直接编码机器码并输出 ELF + BIN：

```console
$ zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl
后端：zl（自研 ARMv7-M 后端，不经 C 编译器/链接器）
已生成 …/app.elf ｜ …/app.bin
入口：0x08000040（Reset_Handler）
```

## 下一步

- [项目结构与 zl.toml](/guide/project)：配置工程依赖与默认构建选项
- [语言总览](/language/)：系统了解语法、类型、状态机与外设
- [编译性能与底层架构](/toolchain/performance)：了解自研原生后端为什么更快
- [示例导览](/guide/examples)：浏览更多可直接运行的示例
