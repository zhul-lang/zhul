---
title: 包、依赖与构建
description: 包的类型、依赖声明、构建流水线、后端选择与生成物校验
---

# 包、依赖与构建

## 四类包

| 类型 | 作用 | 目录例子 | 入口 |
| --- | --- | --- | --- |
| 应用包 | 一个可烧写的程序 | `my-firmware/` | `src/main.zl` |
| 库包 | 可复用的能力 | `deps/sensor/` | `src/lib.zl` |
| **芯片包** | 芯片事实：引脚能力、寄存器映射、中断表、驱动实现 | `packages/chip/st/stm32f103c8t6/` | 纯数据（+ `drivers.h`/`registers.c`） |
| **板级包** | 板的接线事实：时钟树、引脚绑定 | `packages/board/zhul/bluepill/` | `src/lib.zl` |

依赖方向是单向的：**应用 → 板级包 → 芯片包**。芯片包不认识板级包，板级包不认识应用。

```
应用（业务逻辑、状态、任务）
  └── 板级包（HSE 晶振、sysclk、led1 接在哪个引脚）
        └── 芯片包（引脚能力表、寄存器映射、中断号、驱动实现）
```

## 依赖声明

```toml
[package]
name = "my-firmware"
version = "0.1.0"

[dependencies]
"zhul/bluepill" = { path = "../../packages/board/zhul/bluepill" }
"example/sensor"   = { path = "deps/sensor" }
```

### 依赖求解的现状

| 能力 | 现状 |
| --- | --- |
| 路径依赖（`path = "…"`） | 已实现（含传递依赖：依赖自己的依赖也会被解析） |
| 依赖环检测 | 已实现，报 `E9133` |
| 模块拓扑排序 | 已实现（保证被依赖者先编译） |
| 版本约束求解与 `zl.lock` | **未实现**（写这类依赖会被 `zl pkg check` 报 `E9146`） |
| 从包平台拉取（registry / git） | **未实现** |

::: warning 诚实说明
目前所有依赖都写成 `path`。文档里的"包平台"（zhul-pkg）在设计里，
但**尚未实现**——不要按 registry 语法写 `zl.toml`，会解析失败。
:::

## 依赖安装（`zl_deps` / 全局 / `zl.lock`）

分工只有三句话：**清单（`zl.toml`）写意图、锁文件（`zl.lock`）记结果、`zl_deps/` 放依赖实物**。

```console
$ zl pkg install --path ../acme-sensor     # 本地路径
$ zl pkg install gh:acme/lcd --tag v0.2.0  # GitHub 简写（gh: 会展开成 https://github.com/acme/lcd.git）
$ zl pkg install --git /path/to/repo.git   # 任意 git
$ zl pkg install -g gh:acme/lcd            # 装到全局（$ZL_HOME，默认 ~/.zhul）
$ zl pkg install                           # 按清单装齐（含传递依赖）
$ zl pkg install --frozen                  # CI：只校验，不写任何文件
$ zl pkg list [--json]                     # 看装了哪些
$ zl pkg remove acme/lcd                    # 删依赖（同时更新清单与 zl.lock）
$ zl pkg install                            # 新克隆的机器上：照 zl.lock 取齐（git 地址 + 精确 commit）

# 索引注册表：一个 index.json 把「包名 + 版本」映射到「git 地址 + git ref」
$ zl pkg install acme/mathx --registry ./registry          # 取最高版本（本地目录，可离线）
$ zl pkg install acme/mathx --version 0.1.0 --registry ./registry
$ ZL_REGISTRY=./registry zl pkg install acme/mathx          # 也可以用环境变量
```

## 更新依赖

```console
$ zl pkg update                      # 全部依赖
$ zl pkg update acme/ssd1306         # 只更新一个
已更新 acme/ssd1306：0.1.0@3f2a1b9 → 0.2.0@8c4d0e1
已是最新 zhul/bluepill：0.3.0@1ab77c0
```

`install` 与 `update` 的分工（这是设计里最容易混淆的一处）：

| | `zl pkg install` | `zl pkg update` |
| --- | --- | --- |
| 旧锁 `zl.lock` | **尊重**（依赖已在 `zl_deps/` 就不重复取） | **不看**（重新解析一遍） |
| 注册表依赖 | 按清单的版本要求解析 | 重读索引取**最高**匹配版本 |
| git 依赖 | 用锁里钉死的 commit | 按**分支/标签**重新解析 |
| 清单 `zl.toml` | 会写入依赖条目 | **一字不改**（清单是意图，锁才是结果） |
| 幂等 | — | 重复执行逐字节相同 |

## 给包写测试

包里可以直接写 `test` 块，`zl test` 会在**宿主档真跑**一遍：

```zl
// packages/driver/acme/ssd1306/src/lib.zl
pub fn double(v: u8) -> u8 {
  v *% 2u8
}

test "加倍要正确" {
  assert double(3u8) == 6u8
}
```

```console
$ zl test                       # 默认 src/main.zl
$ zl test src/lib.zl
运行测试：src/lib.zl
[1/1] 加倍要正确
全部 1 个测试通过
```

语义（都有测试钉住）：

| 项 | 行为 |
| --- | --- |
| 怎么跑 | 编译成**宿主档**程序真跑，不是静态检查；断言失败 → 进程非零退出 |
| 失败定位 | **逐条打印名称再执行**，所以最后打印的那条就是失败项 |
| 状态 | 同一个进程里顺序执行，`state` 在测试之间**保留**（可以断言「前一个测试留下的状态」） |
| 没有 test 块 | 明确提示「没有找到 test 块」，不算失败 |
| 设备替身 | `bind` / `step` **还没实现**：测试目前只能断言纯计算与状态，不能替换外设 |

## 依赖解析优先级

`zl build` 按以下顺序查找依赖包：
1. `zl.toml` 中声明的本地 `path` 依赖（开发期优先）；
2. 项目内的 `zl_deps/<命名空间>/<包名>`；
3. 全局目录 `$ZL_HOME/packages/<命名空间>/<包名>`（默认 `~/.zhul`）。

## 构建流水线

```
zl build
  │
  ├─ 1. 解析：读 zl.toml → 建立依赖图（path 依赖、传递依赖、环检测）
  ├─ 2. 词法/语法：每个模块 → CST（错误恢复，一次报多个错）
  ├─ 3. 语义（HIR）：类型检查、状态/外设/并发检查、跨模块可见性、引脚能力与冲突
  ├─ 4. 降级（MIR）：表达式/语句/任务/中断 → 中间表示；常量求值
  ├─ 5. 代码生成（按 backend 分流）
  │      ├─ clang：生成 C → 调用 C 编译器 → 链接（rust-lld / arm-none-eabi-gcc）
  │      └─ zl   ：直接编码 Thumb-2 机器码 → 自造 ELF
  └─ 6. 静态验证：符号、段布局、资源报告（Flash / RAM / 栈上界）、向量表
```

## 后端选择

```toml
# zl.toml
[build]
backend = "clang"     # 或 "zl"
```

```console
$ zl build --target thumbv7m-none-eabi --backend zl src/main.zl
```

优先级：`--backend` > `zl.toml [build] backend` > `chip.toml [chip] backend` > `clang`。
未知值报 `E8003`。两个后端的差别与覆盖范围见 [代码生成后端](/toolchain/backends)。

## 构建产物与目录

```
target/zl-build/<目标>-<档位>-<父目录>-<入口名>/
├── main.c            （clang 后端）生成的 C，可人工审阅
├── *.o / app.elf / app.bin   （真机档）
└── app               （宿主档：可直接运行）
```

## 生成物与源的一致性

芯片包里的 `registers.h` 与 `interrupts.h` 是**生成物**，用 `--check` 做回归：

```console
$ zl svd vendor/STM32F103xx.svd --name st/stm32f103c8t6 -o packages/chip --check
packages/chip/st/stm32f103c8t6：生成物与 SVD 一致
```

有人手改生成物会立刻被发现（报 `E9131`）。见 [由 SVD 生成芯片包](/packages/svd)。

## 相关

- [项目结构与 zl.toml](/guide/project)
- [芯片包](/packages/chip) ｜ [板级包](/packages/board)
- [由 SVD 生成芯片包](/packages/svd)
