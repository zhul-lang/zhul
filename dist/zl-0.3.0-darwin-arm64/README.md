# zhul（Zhul）

面向嵌入式系统的静态编译语言与工具链：**Rust 单栈**（编译器 + 包平台 + 仿真 + 硬件产出 + LSP）。
一个闭环软件 = 一个产品：

| 相 | 产品 | 闭环 | 状态 |
| --- | --- | --- | --- |
| 巨龙 | **zhul** — 语言与编译器 | 源码 → 编译 → 目标代码 / 固件 | 骨架 |
| 蛇身 | **赤虬** — 包平台 | 器件事实 → 包 → 复用 → 实测反馈 | 未开始 |
| 夜 | **幽烛** — 仿真平台 | 镜像 + 电路 → 仿真 → 断言 → 回归 | 设计完成（独立仓库 `zhulong-simulation/`）|
| 人形 | **执明** — 开发者工作台（后续） | 编辑 → 诊断 → 修复 → 运行 → 观察 | 未开始 |
| 昼 | **曜灵** — 真机与硬件产出（后续） | 声明 → 网表 / ERC → 烧录 → 实测 → 回写 | 未开始 |

## 仓库布局

```text
zhul/
├─ crates/        18 个 crate：zl-text → zl-syntax → zl-hir → zl-mir → 后端 / 包 / 仿真 / 硬件 / LSP / CLI
├─ docs/          设计文档（16 份，含文档完善规划）
├─ docs-site/     **官方文档站**（VitePress + bun），见 docs-site/README.md
├─ spec/          权威规范（文法、语法、类型系统、语言语义、stdlib、diagnostics.json、ABI、json-schema）
├─ packages/      随工具链发布的包：芯片包（SVD 生成）/ 板级包 / 驱动包
├─ examples/      10 个可运行示例（宿主档直接跑，真机档出 ELF/BIN）
├─ tests/         ui / mir / pkg / sim / qemu / device
└─ toolchain/     linker-scripts / startup
```

## 文档与规范的分工

- [`docs/`](docs/) 回答「**为什么这样设计**」：取舍、规则来源、路线与风险。入口是 [docs/README.md](docs/README.md)。
- [`spec/`](spec/) 回答「**到底是什么**」：规范性、可测试，是实现与 agent 的唯一依据。入口 [spec/README.md](spec/README.md)。
两者的一致性由 `tools/check-docs.py` 把关（码表逐条对账、关键字与文法对照、链接与小节引用、JSON 可解析）。

## 官方文档站

面向开发者的查阅入口是 **[`docs-site/`](docs-site/)**（VitePress + bun，56 页）：
指南 / 语言参考（关键字、运算符、文法速查）/ 标准库 / 包与构建 / 工具链 / 内部实现 / 设计文档 / 规范原文 / 示例。

```console
$ cd docs-site
$ bun install
$ bun run dev      # 本地预览
$ bun run build    # 构建静态站点
```

文档站与实现同源，纳入门禁：

| 门禁 | 命令 |
| --- | --- |
| 生成物与 spec/源码一致（含侧边栏链接与 front-matter 检查） | `python3 tools/gen-docs-site.py --check` |
| 文档里的 ```zl 代码块必须真的能编译 | `python3 tools/check-doc-snippets.py` |
| 站点可构建（死链、语法高亮、渲染） | `cd docs-site && bun run build` |

## 构建

```console
$ cargo check --workspace     # 骨架阶段即可通过
$ cargo test  --workspace
```

目标平台（`thumbv7m-none-eabi`）需要额外 target：

```console
$ rustup target add thumbv7m-none-eabi
```

### 凭据（WiFi / 云端 token）**不进仓库**

任何"要连某个 AP / 某个服务器"的凭据（SSID、密码、token）都**不许**写进源码、清单、
示例或测试。做法是**构建期注入**：`zl build` 把环境变量翻成 `-D` 宏
（例：`ZL_WIFI_SSID` / `ZL_WIFI_PASS` → `-DZL_WIFI_SSID="…"`），示例的 C 侧只在宏**存在**时
才尝试连接，没注入就打一行说明并**不连接**。需要放本地文件时，文件名必须是
`*.local.toml` / `.env`（已在 `.gitignore` 里），并在文件头写「不要提交」。

参考实现：`examples/wifi-scan/README.md` §5、`packages/chip/espressif/esp32c3/wifi.c` 的
`zl_wifi_join()`。

## 安装与发布包

发一个能用、能验的包，只需要一条命令：

```console
$ python3 tools/release-package.py          # 打出 dist/zl-<版本>-<平台>.tar.gz
发布打包通过：dist/zl-0.3.0-darwin-arm64.tar.gz（1255 KiB）；
解包后 `zl --version`、真机档示例构建、五种产物、内置包均可用
```

它同时做两件事：**打包**（`bin/zl` + README/LICENSE + 跑得起来的 `examples/blink` 与它依赖的包 + `SHA256SUMS`）
和**从零解包验证** —— 在临时目录解开、用**解出来的那个二进制**跑 `--version`、真机档构建示例、
检查五种产物与向量表、并装一次自带全局包。**只打包不验证等于没验证**：这条检查第一次跑就抓出两个真实缺口
（发行包里漏了示例共用清单 `examples/zl.toml`；路径布局与仓库不同）。

拿到 tarball 的人这么用：

```console
$ tar xf zl-0.3.0-<平台>.tar.gz && cd zl-0.3.0-<平台>
$ sha256sum -c SHA256SUMS
$ bin/zl --version
$ bin/zl build --release --target thumbv7m-none-eabi examples/blink/main.zl   # 产出 elf/bin/hex/sym/map
```

内置包（探针 / 指令集）是 `include_str!` 进二进制的，**不需要**随包发目录。

## 当前状态

| 部分 | 状态 |
| --- | --- |
| `docs/` 设计文档 | 16 份、2456 行；15 个模块 + 索引 + 规划，已达「可实现 / 可测试 / 可评审」判据 |
| `spec/` 权威规范 | 12 份、1903 行：文法（74 条产生式）、语法、类型系统、语言语义、stdlib、61 条诊断码、ABI、3 份 JSON Schema |
| 示例 | blink、street-light、**running-light（流水灯）**、interrupt-counter、stall-watchdog、after-oneshot、uart-line、uart-event、two-packages |
| 后端 | 可选：`clang`（生成 C，默认）或 **`zl`（自研 ARMv7-M 后端，直接产机器码 + 自造 ELF）**，见 `docs/07 §3.1` |
| `crates/` 实现 | **P0 → P1n 完成**：`zl-spec`、`zl-text`、`zl-diag`（68 条码表）、`zl-syntax`、`zl-hir`（含**跨模块可见性/类型**与**引脚绑定检查**）、`zl-mir` + `zl-cgen`（含**真机档 main**）、`zl-rt`（宿主 + **裸机运行时/SysTick/向量表/链接脚本**）、`zl-pkg`（`zl.toml` + 模块图 + **芯片包数据**）、`zl-link`（**自研 ELF 解析 + 资源报告 + 静态栈上界 + 真链接**）、`zl`；共 **117 个测试**。真机档已接**芯片包寄存器层**（引脚绑定 → 单次置位/清位写，含**低电平有效**极性）与**板级时钟配置**（HSE×PLL→72MHz，带构建期校验）、**PWM 定时器通道**、**ADC 规则通道**、**USART 收发**（全部落到真实寄存器）。支持包：`packages/chip/st/stm32f103c8t6`（芯片，寄存器映射由 **`zl svd` 生成**）+ `packages/board/zhul/bluepill`（板级）。 |
| 工程化 | `cargo fmt` / `clippy -D warnings` / `test` 全绿；文档自校验 + CI 双 job |

```console
$ zl check main.zl          # 语法 + 语义诊断（文本）
$ zl check --json main.zl   # 诊断（机器可读，字段见 spec/json-schema）
$ zl parse --dump main.zl   # 无损 CST
$ zl explain E3007          # 错误码解释

# 端到端：源码 → C → 宿主可执行 → 运行（不需要交叉工具链）
$ zl build --run examples/blink/main.zl
zl: ticks=1000
zl: gpio[0] writes=10 transitions=4 last=0
zl: adc[1] reads=10
zl: pwm[2] writes=10 last=0

# 联合 + match（文档里的路灯示例）
$ zl build --run examples/street-light/main.zl
zl: state phase.tag=1 lux=120 bright=100
zl: gpio[0] writes=10 transitions=3 last=1
zl: pwm[2] writes=10 last=100

# 中断 + 临界区（宿主档中断按脚本注入）
$ zl build --run --irq EXTI0@250ms examples/interrupt-counter/main.zl
zl: state presses=4 seen=4 level=100
zl: irq[0] raises=4 deferred=0
zl: critical sections=4

# on stall 看门狗
$ zl build --run --ticks 2000 examples/stall-watchdog/main.zl
zl: state beat=3 resets=1

# after 一次性任务
$ zl build --run examples/after-oneshot/main.zl
zl: state stage=5

# 数组 + in/inout 切片（UART 行缓冲）
$ zl build --run examples/uart-line/main.zl
zl: state buf[16]=65 lines=10 got=10 len=32
zl: uart[0] bytes=160 frames=10

# 真机档：交叉编译 + ELF 检查 + 资源报告 + 链接出固件
$ zl build --target thumbv7m-none-eabi examples/blink/main.zl
目标：thumbv7m-none-eabi（STM32F103C8T6）
Flash 1627/65536 B（2.5%）｜ RAM 460+162=622/20480 B（3.0%）
  .isr_vector       188 B  Flash
  .text.Reset_Handler    108 B  Flash
  .text.zl_main      94 B  Flash
  ...
链接器：rust-lld
已链接 target/zl-build/thumbv7m-debug-blink-main/app.elf；Flash 镜像 .../app.bin（1668 字节）
向量表：@0x08000000 SP=0x20005000 Reset=0x080005A5

# 事件处理器（main 上下文轮询；文档里的 on console.rx_line）
$ zl build --run examples/uart-event/main.zl
zl: state lines=4 toggles=4
zl: gpio[1] writes=6 transitions=5 last=1

# 不变式运行期检查（debug 档违反即 trap；release 档不做检查）
$ zl build --run bad-invariant.zl ; echo $?
zl: panic: invariant 失败 #1: phase != Green or lux >= 30 (tick=0)
3
```

下一步（P1 端到端切片）：`zl-hir` 最小集（名字 + 类型）→ `zl-mir` → 后端（C 或汇编）→ `zl-rt`/`zl-link`，让示例产出可在 STM32F103 上运行的固件。语义级检查（`E3007` / `E4001` / `E5012` / `W5010` / `E3020`）随 P2/P3 落地。
