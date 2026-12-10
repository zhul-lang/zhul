---
title: 编译性能与底层架构
description: zhul 新一代单进程原生编译器架构解析，以及与 clang 的实测编译速度对比
---

# 编译性能与底层架构

嵌入式开发每天都在重复「改代码 → 编译 → 验证」循环。传统嵌入式编译流程高度依赖外部 C/C++ 工具链，即使只有几十行代码，冷构建也常在半秒到数秒之间。

zhul 在底层引入了**全新的单进程 Rust 原生编译后端**，在实测基准内核上实现了比 `clang` 快 **3.3×–3.5×** 的端到端编译速度，同时完全消除外部 C 编译器与链接器依赖。

## 底层编译架构对比

### 传统 `clang` 后端路径（多进程 + 多次解析）

```
.zl 源码 ──► 前端解析 & 类型检查 ──► MIR ──► 生成 .c 源码
                                                    │
    ELF / BIN ◄── 外部链接器 (lld/ld) ◄── 外部 clang 进程（预处理/词法/语法/LLVM IR/优化/目标码）
```

走 `clang` 路线时，即使 zhul 前端已经完成了完整的语义分析与类型检查，仍然必须：
1. 将 MIR 序列化为 C 源码文本；
2. 拉起外部 `clang` 进程，重新进行 C 预处理、词法/语法解析、语义分析、LLVM IR 构建与多遍优化；
3. 再拉起外部链接器（`lld` / `ld`）完成重定位与镜像生成。

### zhul 新一代原生后端架构（单进程直出机器码）

```
.zl 源码 ──► 前端解析 & 类型检查 ──► MIR ──► 目标原生编码器 ──► 进程内 ELF / BIN / HEX 组装
                                          (zl-arm / avr / 8051 / xtensa)
```

zhul 的原生后端在**同一个 Rust 进程内**直接完成从 MIR 到最终固件的全流程：

- **零 C 代码生成**：不生成中间 `.c` 文件，不重复解析文本语法。
- **零 LLVM / 外部进程开销**：不启动 `clang` 或 `gcc` 子进程，省去重量级优化管线与进程创建开销。
- **内置目标机器码编码器**：
  - `zl-arm`：直接编码 ARMv7-M Thumb-2 指令集（Cortex-M3/M4 等）
  - `zl-cgen-avr`：直接编码 AVR 指令集（ATmega328P 等）
  - `zl-cgen-8051`：直接编码 Intel 8051 指令集并输出 Intel HEX
  - `zl-cgen-xtensa`：直接编码 ESP32-S3 Xtensa LX7 指令集
- **进程内自包含链接**：直接布局向量表、`.text`、`.data`、`.bss` 并输出标准 `app.elf` / `app.bin` / `app.hex`，无需外部链接器。

## 实测对比：`zl` 原生后端 vs `clang`

测试对象为两个后端完全覆盖的同一基准内核 `examples/bench-kernel/main.zl`（包含循环、状态读写、数组、记录、函数调用与位运算），在 Apple Silicon（macOS）上使用 release 构建的 `zl` 二进制各运行 **5 轮**取中位数：

| 构建方式 | 命令选项 | 中位耗时 | 最快耗时 | 相对 `zl` 后端 | 固件体积 | 外部依赖 |
| --- | --- | --- | --- | --- | --- | --- |
| **`zl` 原生后端** | `--backend zl` | **141.4 ms** | **137.4 ms** | **1.0×（最快）** | **710 B** | **无** |
| `clang` 后端（Debug 冷构建） | `--backend clang --rebuild` | 460.4 ms | 439.6 ms | 慢 **3.3×** | 710 B | `clang` + 链接器 |
| `clang` 后端（Release 冷构建） | `--backend clang --release --rebuild` | 492.8 ms | 487.7 ms | 慢 **3.5×** | 710 B | `clang` + 链接器 |

核心结论：
- **编译速度提升 3.3×–3.5×**：从近 500 ms 降至 ~140 ms，带来接近即时反馈的开发体验。
- **固件体积紧凑**：同等内核下原生后端直接输出 **710 B** 裸机二进制镜像，不含冗余 C 运行时胶水。
- **零环境配置成本**：在 CI 容器、教学环境或轻量机器上，只需一个 `zl` 可执行文件即可编译裸机固件。

## 固件体积与编译优化建议

### 1. 发布构建使用 `--release`

使用 `clang` 后端构建发布固件时，加上 `--release` 会开启 `-O2` 优化与 `--gc-sections` 死代码消除（宿主档额外开启 `-flto`），通常可缩减 **40%–44%** Flash 体积并显著提升运行速度：

```console
$ zl build --target thumbv7m-none-eabi --release src/main.zl
```

### 2. 利用增量构建缓存

使用 `clang` 后端反复构建时，`zl` 会自动缓存未变化的构建产物（缓存键基于生成代码内容、编译选项、编译器版本与 `zl` 指纹）。如需强制完整重编，传入 `--rebuild` 即可。

### 3. 使用 `--stats` 查看指令与周期估算

使用自研 ARM 后端时，可通过 `--stats` 在内置 Thumb 解释器中直接执行基准入口，查看执行步数与周期估算：

```console
$ zl build --target thumbv7m-none-eabi --backend zl --stats examples/bench-kernel/main.zl
```

## 自行复现基准测试

在仓库根目录构建 release 版 `zl` 后，即可直接对比两种后端的实际耗时：

```console
$ cargo build --release -p zl
$ time ./target/release/zl build --target thumbv7m-none-eabi --backend zl examples/bench-kernel/main.zl
$ time ./target/release/zl build --target thumbv7m-none-eabi --backend clang --rebuild examples/bench-kernel/main.zl
$ time ./target/release/zl build --target thumbv7m-none-eabi --backend clang --release --rebuild examples/bench-kernel/main.zl
```

## 相关

- [自研后端 vs clang](/toolchain/backends)
- [命令行参考](/toolchain/cli)
- [架构与能力矩阵](/reference/capabilities)
