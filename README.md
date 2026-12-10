<p align="center">
  <a href="https://zhul-lang.github.io/zhul/">
    <img src="assets/logo.svg" width="120" height="120" alt="zhul logo" />
  </a>
</p>

<h1 align="center">zhul</h1>

<p align="center">
  面向裸机 MCU 的现代嵌入式语言与高速原生 Rust 工具链<br />
  <a href="https://zhul-lang.github.io/zhul/">官方文档</a> · <a href="https://zhul-lang.github.io/zhul/guide/getting-started">快速开始</a> · <a href="https://zhul-lang.github.io/zhul/toolchain/performance">性能对比</a>
</p>

面向嵌入式系统的静态编译语言与工具链：**Rust 单栈**（编译器 + 包平台 + 仿真 + 硬件产出 + LSP）。
一个闭环软件 = 一个产品：

| 产品 | 闭环 | 状态 |
| --- | --- | --- |
| **zhul** — 语言与编译器 | 源码 → 编译 → 目标代码 / 固件 | **可用（v0.3）**：Arm / RISC-V / AVR 真机档都出产物，AVR 与 GD32VF103 已整机通 |
| **zhul-pkg** — 包平台 | 器件事实 → 包 → 复用 → 实测反馈 | **已落地**：145 个官方包 + 1483 个社区支持包（`check-packages`）|
| **zhul-simulation** — 仿真平台 | 镜像 + 电路 → 仿真 → 断言 → 回归 | 设计完成（独立仓库 `zhul-simulation/`）|
| **zhul-studio** — 开发者工作台（后续） | 编辑 → 诊断 → 修复 → 运行 → 观察 | 未开始 |
| **zhul-hardware** — 真机与硬件产出（后续） | 声明 → 网表 / ERC → 烧录 → 实测 → 回写 | 未开始 |

## 仓库布局

```text
zhul/
├─ crates/        31 个 crate：zl-text → zl-syntax → zl-hir → zl-mir → 后端（clang / ARMv7-M / AVR / 8051）/ 包 / 探针 / 仿真 / 硬件 / LSP / CLI
├─ docs/          设计文档（32 份，含文档完善规划、真板矩阵与文档审计）
├─ docs-site/     **官方文档站**（VitePress + bun），见 docs-site/README.md
├─ spec/          权威规范（文法、语法、类型系统、语言语义、stdlib、diagnostics.json、ABI、json-schema）
├─ packages/      随工具链发布的包：芯片包（SVD 生成）/ 板级包 / 驱动包
├─ examples/      81 个可运行示例（宿主档直接跑；真机档出 ELF/BIN/HEX）
├─ tests/         ui / mir / pkg / sim / qemu / device
└─ toolchain/     linker-scripts / startup
```

## 文档与规范的分工

- [`docs/`](docs/) 回答「**为什么这样设计**」：取舍、规则来源、路线与风险。入口是 [docs/README.md](docs/README.md)。
- [`spec/`](spec/) 回答「**到底是什么**」：规范性、可测试，是实现与 agent 的唯一依据。入口 [spec/README.md](spec/README.md)。
两者的一致性由 `tools/check-docs.py` 把关（码表逐条对账、关键字与文法对照、链接与小节引用、JSON 可解析）。

## 官方文档站

面向开发者的查阅入口是 **[`docs-site/`](docs-site/)**（VitePress + bun，70 页，由 `tools/gen-docs-site.py` 生成）：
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
| `docs/` 设计文档 | **32 份**：01–21 + 索引 + 附录 + 变更记录；真板逐格在 [docs/19](docs/19-真板测试矩阵.md)，文档审计在 [docs/21](docs/21-文档核对报告.md) |
| `spec/` 权威规范 | **22 个文件、3 206 行（8 份 Markdown）**：文法、语法、类型系统、语言语义、stdlib（**15 种类 / 56 方法 / 25 内建**）、**111 条诊断码**、ABI、JSON Schema、`capabilities.json`（**183 条能力**，182 条带可执行 verifier）|
| 示例 | **81 个**（宿主档 + 真机档）：`blink`、`street-light`、`running-light`、`interrupt-counter`、`stall-watchdog`、`after-oneshot`、`uart-line`、`uart-event`、`two-packages`、`str-demo`、`blink-uno`、`blink-gd32f103c8t6`、`gd32vf103-{hello,bringup,ladder,gpio-sweep}`、`dht11-at-wifi`、`wifi-scan` 等 |
| 后端 | 四条：`clang`（生成 C，默认）、**`zl`（自研 ARMv7-M，直接产机器码 + 自造 ELF）**、**`zl-cgen-avr`（自研 AVR，直接产机器码 + 自造 Intel HEX，不调 avr-gcc/avr-objcopy）**、`zl-cgen-8051`（自研 8051，**段 1 + 骨架，未接进 `zl build`**）、`zl-cgen-xtensa`（Xtensa LX106 / ESP8266，**第一阶段：ISA 取证 + 编码器 + 自己的 Intel HEX，未接 `zl build`**），见 `docs/07 §3.1`、`docs/17` §38/§39 |
| 芯片 / 板子 | **19 颗芯片包 + 11 块板级包 + 4 个指令集包 + 11 个探针包**；真板整机通：`arduino/uno`（AVR）、`gigadevice/gd32vf103cbt6_core`（RISC-V）、`zhul/bluepill`（除无线），见 `docs/19` |
| `crates/` 实现 | `zl-spec`、`zl-text`、`zl-diag`（111 条码表）、`zl-syntax`、`zl-hir`、`zl-mir`、`zl-cgen`（含真机档 main）、`zl-rt`、`zl-link`、`zl-pkg`、`zl-probe` / `zl-probe-core` / `zl-uf2` / `zl-esp-rom` / `zl-wch-isp` / `zl-stc-isp` / `zl-esp-image` / `zl-rp-boot`、`zl-svd`、`zl-sim`、`zl-hw`、`zl-lsp`、`zl-cgen-avr`、`zl-cgen-8051`、`zl-cgen-xtensa`、`zl-json`、`zl`；**1 400+ 条测试函数 / 96 个文件**（`check-assertions` 收尾实测；数字由收尾轮更新）。真机档已接芯片包寄存器层与板级时钟配置；`check-packages` **132 个结构检查项 / 65 个能编译**（官方包是其中一部分；数字由收尾轮更新）|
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

下一步（2026-10-20 口径）：① ESP32-C3 的"应用真的跑起来"（`docs/19` §3.5，只差一次重烧 + 读串口）；② GD32F103C8T6 的第一次上板（缺 ST-Link，`docs/19` §3.4）；③ 把自研 8051 后端接进 `zl build`（现在只能 `--example`，`docs/17` §39）；④ CH32V003 / RP2040 / RP2350 的硬件与烧写器（`docs/19` §4）。**没有实测的一律标"未验证"，不写"应该能跑"**。
