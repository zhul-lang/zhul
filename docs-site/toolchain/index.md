---
title: 工具链
description: zl 命令、两个代码生成后端与编辑器集成
---

# 工具链

zhul的工具链就是一个命令：`zl`。它把**解析、检查、构建、芯片包生成、诊断解释**收在一个入口里。

## 组成部分

| 组件 | 作用 |
| --- | --- |
| `zl` CLI | 唯一入口：`check` / `parse` / `build` / `svd` / `pkg` / `lsp` / `explain` |
| `zl-cgen` + C 编译器 | `clang` 后端：生成 C → 汇编/编译 → 链接 |
| `zl-arm` | `zl` 后端：直接产 Thumb-2 机器码 + 自造 ELF（覆盖范围见[后端](/toolchain/backends)） |
| `zl-link` | 自己的 ELF 解析、资源报告、栈上界、链接 |
| `zl-svd` | 由 SVD 生成芯片包的寄存器映射与中断表 |
| `zl-sim` / `zl-hw` | 仿真与设备模型（宿主档的 GPIO/ADC/PWM/UART 替身已在用；替身尚未接通为外设种类） |
| `zl-lsp` | 编辑器集成：诊断 / 补全 / 悬停 / 跳转 / 大纲 / 格式化（`zl lsp`，见[编辑器与 LSP](/toolchain/editor)） |

::: tip 状态以能力矩阵为准
上面只列**职责**。每个能力"现在能不能用"，见[能力矩阵](/reference/capabilities)，
那里每行都对应一条编译/构建断言。
:::

## 两条代码生成路线

```console
# 路线一：clang（默认）—— 生成 C，交给 C 编译器与链接器
$ zl build --target thumbv7m-none-eabi src/main.zl
$ zl build --target thumbv7m-none-eabi --emit-c build/main.c src/main.zl   # 只生成 C

# 路线二：zl（自研）—— 自己出机器码、自己写 ELF，零外部工具
$ zl build --target thumbv7m-none-eabi --backend zl src/main.zl
```

| | `clang` 后端 | `zl` 后端 |
| --- | --- | --- |
| 中间产物 | C 源码（可人工审阅） | Thumb-2 机器码 |
| 外部依赖 | C 编译器 + 链接器 | **无** |
| 覆盖范围 | 全部语言能力（含外设/任务/中断） | 纯计算 + 状态 + 数组/记录/联合 |
| 适用场景 | 生产、需要优化与 DWARF | 验证自研后端、无工具链环境、教学 |

详细对比与自研后端的覆盖清单见 **[代码生成后端](/toolchain/backends)**。

## 诊断与错误码

```console
$ zl check src/main.zl              # 文本诊断
$ zl check --json src/main.zl       # 机器可读
$ zl explain E3007                  # 解释单条
$ zl explain --all                  # 全部（74 条）
```

错误码分段与完整表格见 [错误码全表](/reference/diagnostics)。

## 相关

- [命令行参考](/toolchain/cli)（生成，取自 `zl --help`）
- [代码生成后端](/toolchain/backends)
- [编辑器与 LSP](/toolchain/editor)
