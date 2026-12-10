---
title: 工具链总览
description: zl 命令行工具、双代码生成后端、诊断系统与编辑器支持
---

# 工具链总览

zhul 将解析、类型检查、宿主仿真、真机编译、SVD 芯片包生成、代码格式化与语言服务器统一整合在一个二进制命令 **`zl`** 中。

## 核心能力

| 命令 | 用途 |
| --- | --- |
| `zl check` | 静态语法、类型、引脚与资源检查（支持 `--json` 输出） |
| `zl build --run` | 宿主档仿真运行，无需硬件即可验证状态机与 GPIO 轨迹 |
| `zl build --target ...` | 编译真机固件（`ELF` / `BIN` / `HEX`）并输出 Flash/RAM/栈报告 |
| `zl fmt` | 格式化 `.zl` 源码 |
| `zl svd` | 从厂商 CMSIS-SVD 文件生成芯片包寄存器映射与中断表 |
| `zl explain <码>` | 查看任意诊断错误码的详细说明与修复建议 |
| `zl lsp` | 启动 Language Server Protocol 服务，接入 VS Code 等编辑器 |

## 双代码生成后端

`zl build` 支持两条代码生成路线，可通过 `--backend` 或 `zl.toml` 切换：

```console
# 自研原生后端：单进程直出机器码与 ELF/BIN/HEX，比 clang 快 3.3×–3.5×，零外部依赖
$ zl build --target thumbv7m-none-eabi --backend zl src/main.zl

# clang 后端（默认）：生成干净的 C 代码并交由 C 编译器与链接器构建，覆盖全量外设
$ zl build --target thumbv7m-none-eabi --backend clang src/main.zl
```

| 维度 | `zl` 自研原生后端 | `clang` 后端 |
| --- | --- | --- |
| 编译方式 | MIR → 目标机器码 → 进程内组装 ELF/BIN/HEX | MIR → C 源码 → `clang`/`gcc` → 外部链接器 |
| 编译速度 | **极快（实测比 clang 快 3.3×–3.5×）** | 标准 C 工具链速度 |
| 外部依赖 | **无** | C 编译器 + 链接器 |
| 适用场景 | 极速迭代、无工具链环境、纯计算/调度固件、AVR/8051/Xtensa 原生构建 | 完整外设驱动、生产发布、需要 `--emit-c` 审阅 |

详见 [自研后端 vs clang](/toolchain/backends) 与 [编译性能与底层架构](/toolchain/performance)。

## 诊断与错误排查

```console
$ zl check src/main.zl              # 终端可读诊断
$ zl check --json src/main.zl       # JSON 结构化输出（适合 CI 与 AI 工具）
$ zl explain E3007                  # 查看单条错误码解释
$ zl explain --all                  # 列出所有诊断码
```

## 相关

- [命令行参考](/toolchain/cli)
- [自研后端 vs clang](/toolchain/backends)
- [编译性能与底层架构](/toolchain/performance)
- [编辑器与 LSP](/toolchain/editor)
