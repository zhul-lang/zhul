# `wokwi/` —— 把zhul的固件拿到 Wokwi 上跑（第一层"真芯片行为"验证）

这个目录是给**外部仿真环境**用的交付物：我们自己的验证只到"产物形状 / 符号 / 寄存器偏移"，
**没有任何东西上过真板子**。Wokwi 是第一个可以真的"上电跑一次"的地方。

| 子目录 | 目标 | 一句话结论 |
| --- | --- | --- |
| [`stm32f103c8-bluepill/`](stm32f103c8-bluepill/) | STM32F103C8（Cortex-M3） | ✅ **选了这条**：裸镜像形状正确，Wokwi 官方支持这块板子与 `.hex`/`.bin`/`.elf` |
| [`esp32c3-devkitm-1/`](esp32c3-devkitm-1/) | ESP32-C3（RISC-V） | ⛔ **现在喂不动**：缺 ESP-IDF 应用镜像格式（首字节 `0x17` ≠ 魔数 `0xE9`），`wokwi.toml` 预期报错 |

工具：官方 `wokwi-cli` **0.28.1**（`lint` 不需要 token；**跑仿真需要 `WOKWI_CLI_TOKEN`**，本机没有，
所以"能不能起来"一律标**未验证**）。

---

## 1. Wokwi 支持什么（只用官方来源核实）

| 问题 | 核实结果 | 来源 |
| --- | --- | --- |
| STM32F103C8 / Blue Pill 支持吗 | ✅ 支持。Cortex-M3、64 KiB Flash、20 KiB RAM、72 MHz；板载 LED 在 PC13；SysTick / GPIO / USART / I2C / SPI 都模拟 | <https://docs.wokwi.com/parts/board-stm32-bluepill> |
| 支持的 STM32 有哪几颗 | STM32C031、STM32L031、**STM32F103C8** | <https://docs.wokwi.com/getting-started/supported-hardware> |
| CH32V003 支持吗 | ❌ **不支持**。支持列表里没有任何 WCH 芯片；RISC-V 只出现在 ESP32 家族（C3/C5/C6/C61/H2/P4/S31）与 RP2040（Arm） | 同上 |
| STM32 吃什么固件格式 | **`.hex` / `.bin` / `.elf`** | <https://docs.wokwi.com/vscode/project-config>（*The extension of the firmware file depends on the board*） |
| `wokwi.toml` 怎么写 | `[wokwi]` 段：`version = 1`、`firmware = '<相对本文件的路径>'`、`elf = '<可选>'`；正斜杠；路径相对 `wokwi.toml` 所在目录 | 同上 |
| `diagram.json` 怎么写 | `version` / `author` / `editor` / `parts`（`id`+`type` 必需）/ `connections` / `serialMonitor`；可用官方 `wokwi-cli lint` 校验 | <https://docs.wokwi.com/diagram-format> |
| ESP32-C3 支持吗 | ✅ 芯片支持（RISC-V、GPIO、UART、Timers、Interrupts ✔） | <https://docs.wokwi.com/guides/esp32> |
| ESP32-C3 对**镜像**的要求 | 按 **ESP-IDF 启动链**跑：ROM 引导 → 二级引导 → 应用分区。只给应用 `.bin` 时 **Wokwi 自带引导 + 默认分区表、按偏移 `0x10000` 装**；最推荐的是"含 bootloader + 分区表 + application 的单个 bin"（`esptool merge_bin`） | <https://docs.wokwi.com/vscode/project-config>、<https://docs.wokwi.com/guides/esp32>、<https://docs.wokwi.com/vscode/esp-idf> |
| 在线 wokwi.com 能上传自己编的固件吗 | 官方文档**只在 ESP32 一节**写了 `F1 → Upload Firmware and Start Simulation…`；**STM32 在线是否也有这条命令没有文档**（本文档不猜，标"未验证"）。**明确支持的路**是 Wokwi for VS Code 扩展与 `wokwi-cli`（共用 `wokwi.toml`） | <https://docs.wokwi.com/guides/esp32>、<https://docs.wokwi.com/vscode/getting-started>、<https://docs.wokwi.com/wokwi-ci/cli-usage> |

---

## 2. 为什么选 STM32F103C8 这条路

1. **镜像形状天然对**：Cortex-M3 是**内核硬件**从上电读 `0x08000000` 的向量表（首字 = 初始栈顶、
   次字 = 复位入口），STM32F103 上**不存在**引导程序/分区表/镜像校验头这一套 —— 我们的
   `app.bin` 头 8 字节就是那两个（`0x20005000` / `0x080006C9`），CLI 与 VS Code 直接吃 `.hex`/`.bin`/`.elf`。
2. **板子与我们在意的外设都被官方保证**：SysTick（`every 500ms` 的节拍来源）、GPIO（板载 PC13 +
   外接 PB12）、USART（PA9 串口心跳）。
3. **ESP32-C3 那条路的拦路虎是真的**：它不是"固件能不能跑"的问题，而是"我们根本没产出
   ESP-IDF 格式的镜像"（实测首字节 `0x17`，魔数应为 `0xE9`）。硬凑一个跑不起来的壳没意义。
4. **CH32V003 直接出局**：Wokwi 不支持这颗芯片（官方支持列表里没有 WCH）。

---

## 3. 交付物清单与操作步骤（照做即可）

```console
# ① 生成 STM32 固件（真实构建命令 + 现场核对，产出 wokwi/stm32f103c8-bluepill/fw/）
$ wokwi/stm32f103c8-bluepill/build.sh

# ② 跑（二选一；都需要你本地的 Wokwi 账号/扩展）
#    A. VS Code：装 Wokwi 扩展 → 打开**仓库根** → F1: Wokwi: Select Config File → 选
#       wokwi/stm32f103c8-bluepill/wokwi.toml → F1: Wokwi: Start Simulator
#    B. CLI：WOKWI_CLI_TOKEN=... wokwi-cli wokwi/stm32f103c8-bluepill
```

| 交付物 | 说明 |
| --- | --- |
| [`stm32f103c8-bluepill/wokwi.toml`](stm32f103c8-bluepill/wokwi.toml) | `firmware = "fw/app.hex"`、`elf = "fw/app.elf"`（官方示例用单引号，两种在 TOML 里等价；这里用双引号是为了让仓库自带的 TOML 子集解析器也能读） |
| [`stm32f103c8-bluepill/diagram.json`](stm32f103c8-bluepill/diagram.json) | Blue Pill + 外接 LED（PB12→330 Ω→GND）+ `$serialMonitor`（PA9/PA10）；`lint` 通过 |
| [`stm32f103c8-bluepill/build.sh`](stm32f103c8-bluepill/build.sh) | 真机构建 + 拷产物 + 核对向量表/ELF/HEX + 写 `fw/PROVENANCE.txt` |
| [`stm32f103c8-bluepill/fw/`](stm32f103c8-bluepill/) | `app.elf` / `app.bin` / `app.hex` / `app.sym` / `app.map` + `PROVENANCE.txt`（生成物） |
| [`examples/wokwi-bluepill/main.zl`](../examples/wokwi-bluepill/main.zl) | 示例源码（本仓库新增，进 `examples/` 门禁与文档站示例导览） |
| [`crates/zl/tests/wokwi_handoff.rs`](../crates/zl/tests/wokwi_handoff.rs) | 可执行验收断言：固件形状 + `wokwi.toml` 指向的文件真的在、且与源码同源 |
| [`esp32c3-devkitm-1/`](esp32c3-devkitm-1/) | 备好的 `wokwi.toml`/`diagram.json` + **缺口分析与最小方案**（预期失败的那条路） |

看到什么算成功：

| 现象 | 含义 |
| --- | --- |
| 板载 LED（PC13）**1 Hz** 闪 | SysTick 节拍真的来了、GPIO 真的被写、板级包的 `active_low` 极性对 |
| 外接 LED（PB12）**2 Hz** 闪 | 第二根引脚与 `diagram.json` 的接线都对 |
| 串口每行 `t=<毫秒> p=<行号>`，每行差约 1000 | 72 MHz 时钟树 + SysTick + USART1（BRR = 625）+ `now()` 全链路自洽 |

---

## 4. 本地已核对（数字证据；详细清单在 `stm32f103c8-bluepill/README.md` §3）

| 项 | 实测 |
| --- | --- |
| `app.bin` | **2788 B**（64 KiB Flash 的 4.3%） |
| 向量表 | SP = `0x20005000`（RAM 末尾）、复位入口 = `0x080006C9`（Thumb 位 1、在 Flash 内） |
| ELF | `e_machine = 40`（ARM）、`e_entry` 与向量表**一致** |
| Intel HEX | 基址 `0x08000000`，与 `app.bin` **逐字节相同**（往返核对） |
| `diagram.json` | `wokwi-cli 0.28.1 lint` → `✓ No issues found`；引脚名用官方的 `A9/A10/B12/GND.1`（`PA9` 会被 lint 判非法 —— 实测） |
| ESP32-C3 镜像 | 1380 B，**首字节 `0x17`**（≠ `0xE9`）、`e_machine = 243`、`e_entry = 0x42000000` |

---

## 5. 未验证项（**必须你点一次 Wokwi**；一律不许当已过）

| 未验证项 | 为什么本地验不了 | 谁来确认 |
| --- | --- | --- |
| **Wokwi 里到底能不能起来**（STM32：LED 闪、串口出 `t=`） | 跑仿真要 `WOKWI_CLI_TOKEN`，本机没有；也接不上在线编辑器 | 你，点一次 §3 的步骤 |
| **HSE 8 MHz 起振 + PLL 锁 72 MHz** 在 Wokwi 的 RCC 模型里成不成立 | 同上。失败症状很明确：`zl_clock_init()` 等 `HSERDY`/`PLLRDY`，超时即 `zl_panic` = 静默死循环 ⇒ **两个 LED 都不亮、串口没输出** | 你（或 `gdbServerPort = 3333` 看 PC 卡在哪） |
| **在线 wokwi.com 是否支持上传 STM32 固件** | 官方文档只在 ESP32 一节写了这条命令 | 你，10 秒：按 F1 看命令列表 |
| **ESP32-C3 的镜像打包器**（方案 A）做出来能不能启动 | 未实现；即使实现也只能靠 Wokwi 实测 | 先做 `esp32c3-devkitm-1/README.md` §4 的**方案 C**（拿官方参考镜像对照） |

---

## 6. 下一步（按性价比）

1. **你点一次** STM32 那条（§3）→ 把结果（成功现象 / 失败症状 / 串口输出）贴回来，
   这条待办就能从"未验证"变成"已验证"，顺带确定 Wokwi 的 STM32 RCC 建模到什么程度。
2. 若在线路径可用（F1 有 `Upload Firmware…`），把 §3 第 ② 步换成在线版，`wokwi.toml` 仍然有效（VS Code/CLI 用）。
3. ESP32-C3 想跑通：先做**方案 C**（官方 ESP-IDF 模板的镜像当对照物），再决定做不做方案 A。
