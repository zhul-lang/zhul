---
title: 构建、烧写与调试
description: 真机档构建、资源报告怎么读、烧写与调试手段
---

# 构建、烧写与调试

## 两个档位

| 档位 | 命令 | 产物 | 用来做什么 |
| --- | --- | --- | --- |
| 宿主档（默认） | `zl build --run src/main.zl` | 本机可执行文件 | 跑逻辑、看状态与 GPIO 轨迹、快速迭代 |
| 真机档 | `zl build --target thumbv7m-none-eabi src/main.zl` | `app.elf` + `app.bin` | 烧进板子 |

加 `--release` 切到发布档。**溢出语义会随档位变化**：调试档的普通 `+` 溢出进入故障处理，
发布档是环绕；需要固定语义时用显式的 `+%` / `+|` / `+?`（见 [运算符速查](/language/operators#溢出四档是怎么选的)）。

## 资源报告怎么读

```console
$ zl build --target thumbv7m-none-eabi src/main.zl
目标：thumbv7m-none-eabi（STM32F103C8T6）
Flash 7182/65536 B（11.0%）｜ RAM 静态 1848+栈上界 162=2010/20480 B（9.8%）
  栈上界口径：语言层调用链最长帧路径 + 每帧 16 B 余量 + 中断嵌套预留 128 B（不含运行时 C 函数自身的帧）
  .isr_vector       180 B  Flash
  .text             …
  …
已链接 …/app.elf；Flash 镜像 …/app.bin（7256 字节）
向量表：@0x08000000 SP=0x20005000 Reset=0x08000F0D
```

| 项 | 含义 |
| --- | --- |
| `Flash a/容量` | 所有落在 Flash 的段（`.isr_vector`、`.text`、`.rodata` 的初值部分） |
| `RAM 静态` | `.data` + `.bss`：状态单例、运行时缓冲、外设影子数组等 |
| `栈上界` | **上界估计**，见下 |
| `合计` | `RAM 静态 + 栈上界`，与 RAM 容量比较；超了报 `E9120`（退出码 4） |
| 段清单 | 每个段的字节数与归属（Flash / RAM / Flash+RAM） |
| `向量表` | 向量表所在地址、初始栈顶、复位入口地址——便于和芯片手册对照 |

::: warning 栈上界是"语言层"的上界
它的算法是：**语言层调用链的最长帧路径 + 每帧 16 B 余量 + 中断嵌套预留 128 B**，
其中**不包含**运行时 C 函数（如 `zl_uart_write`、`printf` 风格的格式化）自身的帧。
所以它是保守下界，不是精确值；对栈敏感的项目请用调试器实测栈水位（见下）。
:::

## 烧写

`app.bin` 是纯 Flash 镜像，从 `0x08000000` 开始，用任何 STM32 烧写工具都可以：

```console
# st-link
$ st-flash write target/zl-build/thumbv7m-debug-src-main/app.bin 0x08000000

# OpenOCD
$ openocd -f interface/stlink.cfg -f target/stm32f1x.cfg \
    -c "program target/zl-build/thumbv7m-debug-src-main/app.elf verify reset exit"
```

## 调试

| 手段 | 怎么做 |
| --- | --- |
| 看状态 | 宿主档每次运行都会打印状态与 GPIO 轨迹；真机档可用 `zl_rt` 的打印钩子（UART） |
| 断点/单步 | `app.elf` 带符号与段信息，用 GDB + OpenOCD 直接调试：`gdb-multiarch app.elf -ex 'target remote :3333'` |
| 反汇编核对 | `objdump -d --no-show-raw-insn app.elf`（自研后端产物也用它核对，见 [后端](/toolchain/backends)） |
| 符号表 | `nm app.elf` 查看 `zl_main`、`Reset_Handler`、各函数地址 |
| 栈水位实测 | 调试器里观察 `SP` 与 RAM 上界差值，或临时把栈顶区域填魔数后检查残留 |
| 断言 | `assert cond`（调试档生效）与 `panic "msg"` 会进入 `zl_panic`，便于定位"不该发生"的路径 |

## 常见构建问题

| 现象 | 原因与处理 |
| --- | --- |
| `错误：C 编译失败` | `clang` 后端调用的 C 编译器不可用或版本不支持 `--target=thumbv7m-none-eabi`；用 `--cc` 指定，或改用 `--backend zl` |
| `error[E9120]` 资源超限 | 看资源报告哪一项超了：Flash 超了通常是查表/常量太大，RAM 超了通常是缓冲/状态太大 |
| `error[E8002] 后端尚不支持该构造` | 当前用的是自研后端而该构造还没实现；换 `--backend clang` 或按提示简化 |
| 链接失败、缺少 `__aeabi_*` | 真机档是 `-nostdlib`，64 位除法等会引入运行库符号；改用 32 位算术或等运行时补齐 |

## 相关

- [命令行参考](/toolchain/cli)
- [代码生成后端](/toolchain/backends)
- [测试与质量（设计）](/design/09-测试与质量)
