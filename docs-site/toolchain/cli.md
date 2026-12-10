---
title: 命令行参考
description: zl CLI 全部子命令、常用参数、退出码与典型工作流示例
---

# 命令行参考

`zl` 是 zhul 的统一命令行入口，涵盖项目初始化、静态检查、编译构建、仿真测试、代码格式化、SVD 芯片包生成、固件烧录、硬件检查与 LSP 服务。

## 子命令总览

| 命令 | 用途 |
| --- | --- |
| `zl new <目录>` | 新建一个包含 `zl.toml` 与 `src/main.zl` 的应用工程 |
| `zl check [--json] <文件.zl>` | 语法、类型、引脚能力与资源静态检查 |
| `zl build [选项] <文件.zl>` | 编译宿主仿真程序或真机固件（ELF / BIN / HEX） |
| `zl test [文件.zl]` | 运行源码中的 `test` 单元测试块 |
| `zl fmt [--check\|--stdout] <文件.zl>` | 格式化 `.zl` 源码 |
| `zl pkg <install\|update\|remove\|list\|check\|init>` | 管理项目依赖包、`zl.lock` 与包骨架 |
| `zl flash [产物] [选项]` | 通过探针包将固件烧录到目标芯片 |
| `zl probe <list\|info\|reset\|halt\|debug\|...>` | 探测与调试硬件探针（ST-Link / J-Link / OpenOCD / UF2 / 串口） |
| `zl svd <文件.svd> --name <包名> -o <目录>` | 从厂商 CMSIS-SVD 文件生成芯片包 |
| `zl sim run <文件.zl> [--stats]` | 在内置 MIR 确定性解释器中运行并统计执行指标 |
| `zl hw <check\|export> <工程>` | 导出硬件网表、接线表、BOM 草稿并执行电气规则检查（ERC） |
| `zl explain <错误码\|--all>` | 查看诊断错误码的详细解释与修复建议 |
| `zl lsp` | 以 stdio 模式启动 Language Server（供 VS Code / JetBrains 调用） |

---

## `zl build` 常用选项

| 选项 | 说明 |
| --- | --- |
| `--run` | 宿主档编译完成后直接运行，打印状态与 GPIO 变化轨迹 |
| `--target <三元组>` | 指定目标架构（如 `thumbv7m-none-eabi`、`avr-unknown-unknown`、`mcs51-unknown-none`、`xtensa-esp32s3-none-elf`） |
| `--backend <zl\|clang>` | 选择代码生成后端：`zl`（自研原生后端，快 3.3×–3.5×、零外部依赖）或 `clang`（默认） |
| `--release` | 开启发布优化（`-O2` + `--gc-sections`，大幅缩减 Flash 占用） |
| `--rebuild` | 忽略增量构建缓存，强制全量重新编译链接 |
| `--emit-c <路径>` | 导出 `clang` 后端生成的 C 源码供人工审阅 |
| `--stats` | 使用 `--backend zl` 时运行内置解释器并输出执行步数与估算周期 |
| `--ticks <N>` | 宿主档仿真推进的 tick 数（默认 `1000`） |
| `--irq <名称>@<周期>` | 宿主档按指定周期注入虚拟中断（如 `--irq EXTI0@250ms`） |
| `--cc <路径>` | 手动指定 C 编译器路径（仅 `clang` 后端） |

---

## 常用工作流示例

```console
# 1. 新建并检查工程
$ zl new my-blink && cd my-blink
$ zl check src/main.zl

# 2. 宿主档无硬件仿真（可注入虚拟中断）
$ zl build --run src/main.zl
$ zl build --run --irq EXTI0@250ms src/main.zl

# 3. 编译真机固件（默认 clang 后端 / 自研原生 zl 后端）
$ zl build --target thumbv7m-none-eabi --release src/main.zl
$ zl build --target thumbv7m-none-eabi --backend zl src/main.zl

# 4. 格式化代码与运行单元测试
$ zl fmt src/main.zl
$ zl test src/main.zl

# 5. 从官方 SVD 文件生成芯片包并校验一致性
$ zl svd vendor/STM32F103xx.svd --name st/stm32f103c8t6 -o packages/chip
$ zl svd vendor/STM32F103xx.svd --name st/stm32f103c8t6 -o packages/chip --check

# 6. 烧录与调试
$ zl flash app.bin --probe zhul/stm32-an3155 --port /dev/cu.usbserial-0001
$ zl probe debug app.elf --probe zhul/stlink

# 7. 查询诊断码（支持 JSON 输出给 CI / AI）
$ zl explain E3007
$ zl check --json src/main.zl
```

---

## 退出码

| 退出码 | 含义 | CI / 自动化处理建议 |
| --- | --- | --- |
| `0` | 执行成功 | 继续后续流水线 |
| `1` | 编译错误或操作失败 | 结合 `zl check --json` 解析具体行号与诊断码 |
| `2` | 命令行参数用法错误 | 检查命令与选项拼写 |
| `3` | 外部工具链或硬件探针不可用 | 检查环境依赖、串口/探针连接，或改用 `--backend zl` |
| `4` | Flash 或 RAM 资源超限（`E9120`） | 查看构建输出的资源报告，裁剪缓冲区或开启 `--release` |
| `5` | 当前探针或目标不支持请求的动作 | 运行 `zl probe list --format json` 查看支持的能力 |

## 相关

- [自研后端 vs clang](/toolchain/backends)
- [编译性能与底层架构](/toolchain/performance)
- [构建、烧写与调试](/guide/build-and-flash)
- [错误码速查](/reference/diagnostics)
