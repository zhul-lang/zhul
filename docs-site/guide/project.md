---
title: 项目结构与 zl.toml
description: 一个zhul工程的目录约定、清单字段与依赖形式
---

# 项目结构与 zl.toml

## 目录约定

```
my-firmware/
├── zl.toml                 # 清单：包名、依赖、可选的后端选择
└── src/
    ├── main.zl             # 程序入口（应用包：固定为 src/main.zl）
    ├── util.zl             # 包内模块（按文件路径导入）
    └── driver/
        └── scale.zl        # 子目录里的包内模块
```

依赖包（本地或来自包平台）有各自的目录，**入口固定为 `src/lib.zl`**：

```
packages/
├── chip/st/stm32f103c8t6/  # 芯片包：引脚能力 + 寄存器映射 + 驱动实现
│   ├── chip.toml
│   ├── registers.h         # 由 zl svd 生成
│   ├── interrupts.h        # 由 zl svd 生成
│   ├── drivers.h           # 手写
│   └── registers.c         # 手写
└── board/zhul/bluepill/ # 板级包：时钟树 + 引脚绑定
    ├── zl.toml
    └── src/lib.zl
```

::: info 为什么入口是 `main.zl` / `lib.zl`
应用包给"程序"，所以入口名表达"程序"（`src/main.zl`）；
库包给"能力"，所以入口名表达"这个包对外是什么"（`src/lib.zl`）。
包内其它文件按路径导入，见 [函数与模块](/language/functions-modules#import-的四种写法)。
:::

## zl.toml

```toml
[package]
name = "my-firmware"
version = "0.1.0"

[dependencies]
# 包名 = { path = "本地路径" }
"zhul/bluepill"   = { path = "../../packages/board/zhul/bluepill" }
"st/stm32f103c8t6"   = { path = "../../packages/chip/st/stm32f103c8t6" }

[build]
# 代码生成后端：clang（默认）或 zl（自研 ARMv7-M 后端）
backend = "clang"
```

| 段 | 字段 | 说明 |
| --- | --- | --- |
| `[package]` | `name` | 包名。官方命名空间是 `zhul/`；厂商芯片包按 `厂商/型号`（如 `st/stm32f103c8t6`） |
| | `version` | 语义化版本 |
| `[dependencies]` | `"包名" = { path = "…" }` 或 `{ git = "…" }` | 支持本地路径依赖、Git 仓库依赖与 `zl.lock` 锁文件 |
| `[build]` | `backend` | `clang` 或 `zl`；也可被 `--backend` 覆盖，或由芯片包 `[chip] backend` 给出默认值 |
| `[clock]` | `hse_hz` / `sysclk_hz` | **只有板级包**写：外部晶振与实际系统时钟（见 [板级包](/packages/board)） |

::: tip 依赖管理与锁文件
使用 `zl pkg install --path ...` 或 `zl pkg install gh:owner/repo --tag v0.1.0` 安装依赖时，工具链会自动写入 `zl.toml` 并生成确定性的 `zl.lock` 校验锁文件。详见 [包、依赖与构建](/packages/)。
:::

## 后端选择的三层优先级

```
--backend <clang|zl>          （命令行，最高）
  > zl.toml 的 [build] backend （项目清单）
    > chip.toml 的 [chip] backend （芯片包给的默认值）
      > clang                    （内置默认）
```

写成三层是有理由的：芯片包里可以写"这颗芯片我们推荐用哪个后端"，
项目可以按需覆盖，而临时实验用命令行覆盖最方便。未知后端会报 `E8003`。

## 构建产物放在哪

```
target/zl-build/
├── host-debug-blink-main/            # 宿主档：<目标>-<档位>-<父目录>-<入口名>
│   ├── main.c                        # 生成的 C（clang 后端）
│   └── app                           # 可直接运行的本机可执行文件
└── thumbv7m-debug-blink-main/        # 真机档
    ├── main.c
    ├── registers.o / startup.o / …
    ├── app.elf
    └── app.bin
```

目录名带上目标与档位，是为了让**同一个工程的不同构建产物互不覆盖**，
也方便在 CI 里缓存。

## 一个最小工程的完整示例

```toml
# zl.toml
[package]
name = "blink"
version = "0.1.0"

[dependencies]
"zhul/bluepill" = { path = "../packages/board/zhul/bluepill" }
```

```zl
// src/main.zl
import "zhul/bluepill" as board

periph led: Gpio.Output(active_low = true) on board.led1

state S = { lit: bool = false }

every 500ms {
  state.lit = not state.lit
  led.set(state.lit)
}
```

```console
$ zl build --run src/main.zl                                  # 宿主档
$ zl build --target thumbv7m-none-eabi src/main.zl            # 真机档
```

## 相关

- [包、依赖与构建](/packages/)
- [芯片包](/packages/chip) ｜ [板级包](/packages/board)
- [函数与模块](/language/functions-modules)
