# STM32F103C8（Blue Pill）—— 在 Wokwi 上跑zhul产出的真机档固件

这是**最可能一次就跑起来**的那条路：STM32F103C8 的固件是**裸镜像**（向量表在 `0x08000000`，
不需要二级引导、不需要分区表、不需要镜像头），而 Wokwi 官方支持这块板子、也官方支持
STM32 家族直接吃 `.hex` / `.bin` / `.elf`。

- 固件源码：[`examples/wokwi-bluepill/main.zl`](../../examples/wokwi-bluepill/main.zl)
- 本目录固件（生成物，`./build.sh` 产出）：`fw/app.hex`（Wokwi 用它）、`fw/app.elf`、`fw/app.bin`
- 电路：本目录 [`diagram.json`](diagram.json)（`wokwi-cli 0.28.1 lint` → `✓ No issues found`）

---

## 1. 固件干什么（看到这些就算成功）

| 现象 | 由什么保证 | 只能靠这一跑才能证明吗 |
| --- | --- | --- |
| **按住按键（PA0 → 按键 → GND）时板载 LED（PC13）常亮、松开灭** | 板级包把 `board.btn1` 绑到 `PA0` 且声明 `Gpio.InputPullUp`；固件读 `btn.is_low()`（**IDR**，不是"上次写入值"），启动时把 PA0 配成上拉输入 | **是，而且这条最值钱**：S28 修好的正是它 —— 修之前 `is_low()` 恒真（按键永远"被按着"）、引脚还被配成推挽输出 |
| **外接 LED（PB12 → 330 Ω → GND）每 250 ms 翻转一次**（2 Hz） | 第二个 `Gpio.Output` + `diagram.json` 里的真实接线 | 是：接线与第二根引脚的寄存器写都对 |
| **串口（PA9 = USART1_TX，115200）每 1000 ms 一行** `t=<毫秒> p=<行号> b=<按键>` | `Uart(baud = 115_200)` → BRR = `72 MHz / 115200` = 625（`0x271`，RM0008 §27.3.4 的分数编码） | 是：HSE→PLL 真的到了 72 MHz、USART1 真的发得出去、`now()` 节拍真的在推进 |
| `t=` 每行相差 **1000 左右** | `now()` 是运行时节拍计数（毫秒） | 是：时钟树 + SysTick + 主循环三者真的自洽 |

`p=` 是已打印行数，从 1 开始递增；`b=` 是按键状态（1 = 正被按住）——
**按下按键时 `b=` 应该变成 1，同时板载 LED 常亮**。

精确一点说：上电后 **50 ms 内板载 LED 就会被按键状态决定**（松手 → 灭；按住 → 亮）。
它是 `active_low`（低电平点亮）：`led.high()` = 逻辑"亮" = 引脚写低 —— 引脚一被配成推挽输出时
输出寄存器复位值是低电平，所以**上电瞬间看着是亮一下再灭**，那是正常的，不是"卡住了"。
外接 LED（PB12，高电平点亮）每 250 ms 翻转。

---

## 2. 三步跑起来

```console
# ① 生成固件（真实命令；产出 fw/app.{elf,bin,hex,sym,map} 并现场核对向量表/ELF/HEX）
$ wokwi/stm32f103c8-bluepill/build.sh
```

**② 选一条 Wokwi 入口**：

- **A. Wokwi for VS Code（官方支持这条路，推荐）**
  1. VS Code 装扩展 *Wokwi for VS Code*，F1 → `Wokwi: Request a new License`（免费账号即可）。
  2. 用 VS Code 打开**仓库根目录**（`zhul/`），F1 → `Wokwi: Select Config File` → 选
     `wokwi/stm32f103c8-bluepill/wokwi.toml`。
  3. F1 → `Wokwi: Start Simulator`。
- **B. wokwi-cli（官方 CLI，同一套 `wokwi.toml` / `diagram.json`）**
  ```console
  $ WOKWI_CLI_TOKEN=<你的 wok 开头的 token> wokwi-cli wokwi/stm32f103c8-bluepill
  ```
  token 在 <https://wokwi.com/dashboard/ci> 生成（CLI 文档要求）。
- **C. wokwi.com 在线编辑器**（你要的"在线跑"这条）——**这一步没被验证过**，见 §5.1。
  做法：新建一个 STM32 项目（例如 <https://wokwi.com/projects/new/st-nucleo-c031c6>），
  按官方文档「可以直接编辑 diagram.json」，把 [`diagram.json`](diagram.json) 的内容整段替换进去；
  然后在代码编辑器里按 **F1**，看命令列表里**有没有** `Upload Firmware and Start Simulation…`：
  有 → 选 `fw/app.hex`；没有 → 这条路当前对 STM32 不开放，改用 A 或 B。

**③ 看现象**：**按住蓝色按键 → 板载 LED 常亮、串口那行的 `b=` 变 1**（松手灭、回 0）、
外接 LED 2 Hz 闪、串口每行 `t=… p=… b=…`（若用 VS Code，串口在
"Wokwi Terminal" 面板；`diagram.json` 里 `serialMonitor.display` 已设成 `always`）。

---

## 3. 本地已经验证过的（数字都能自己复现）

| 项 | 实测值 | 怎么验的 |
| --- | --- | --- |
| `app.bin` 字节数 | **2788 B**（占 64 KiB Flash 的 4.3%） | `./build.sh` 打印；`fw/PROVENANCE.txt` |
| 向量表首字（初始栈顶） | **`0x20005000`** = RAM 末尾（20 KiB） | `build.sh` 读 `fw/app.bin` 前 4 字节 |
| 向量表次字（复位入口） | **`0x080006C9`**：Thumb 位置 1、落在 64 KiB Flash 内 | 同上 |
| ELF `e_machine` / `e_entry` | **40（ARM）/ `0x080006C9`**，与向量表入口一致 | `build.sh` 读 `fw/app.elf` |
| Intel HEX | 基址 `0x08000000`（类型 04 记录）；读回来与 `app.bin` **逐字节相同** | `build.sh` 往返核对 |
| 时钟链路（静态） | 板级包声明 HSE 8 MHz → PLL×9 → 72 MHz；SysTick 重装值 `72000000/1000-1 = 71999` | `zl_rt_bare.c` 里的 `ZL_CLOCK_SYSCLK_HZ / hz` |
| USART1 波特率（静态） | USART1 在 APB2 = 72 MHz；`BRR = 625`（115200 的标准值） | `packages/chip/st/stm32f103c8t6/registers.c` 的 `zl_uart_map[]` |
| 电路文件 | `wokwi-cli 0.28.1 lint` → **`✓ No issues found`** | `wokwi-cli lint wokwi/stm32f103c8-bluepill` |
| 引脚名 | 用的是官方板卡的引脚名 `A9/A10/B12/GND.1`（**不是** `PA9`）——`A9/B12` 都是 lint 报错时才列出的合法名 | `wokwi-cli lint`（故意写错引脚会列出全部合法引脚） |
| 板载 LED 极性 | PC13 阳极接 3V3、阴极接 C13 ⇒ **低电平点亮**，与板级包 `active_low = true` 一致 | `wokwi-boards` 的 `boards/stm32-bluepill/board.json` |
| 门禁 | `crates/zl/tests/wokwi_handoff.rs` 把上面这些钉成可执行断言 | `cargo test -p zl --test wokwi_handoff` |

`wokwi.toml` 的字段名与取值按官方文档：`[wokwi] version = 1`、`firmware`、`elf`；
官方固件类型表里 **STM32 Family = `.hex` / `.bin` / `.elf`**（我们三种都产）。

---

## 4. 为什么这条路的镜像形状是对的

Wokwi 的 ESP32 家族是"ROM 引导 → 二级引导 → 应用分区"，裸镜像喂不进去（见
[`../esp32c3-devkitm-1/README.md`](../esp32c3-devkitm-1/README.md)）。STM32 不是：

| 启动步骤 | 谁做 | 我们的产物 |
| --- | --- | --- |
| 从 Flash 起始取初始 SP / 复位入口 | **Cortex-M3 内核硬件**（不是引导程序） | `app.bin` 头 8 字节就是这两个字 ✔ |
| 搬运 `.data`、清零 `.bss` | `Reset_Handler`（我们的启动文件） | 在镜像里 ✔ |
| 时钟树、SysTick、GPIO、USART | 我们的运行时 + 芯片包 | 在镜像里 ✔ |
| 分区表 / 二级引导 / 镜像校验头 | **STM32F103 上根本不存在这套东西** | 不需要 ✔ |

---

## 5. 未验证项（必须你点一次才能收口；不许当已过）

### 5.1 「在线 wokwi.com 能不能上传 STM32 的自定义固件」——**未验证**

官方文档里 **"Upload Firmware and Start Simulation…" 只出现在 ESP32 那一节**
（<https://docs.wokwi.com/guides/esp32> 的 *Custom Application Firmware*）。
STM32 在线是否也有这条命令、是否接受 `.hex`，文档没写、我也没有账号可以点，**所以不写结论**。
10 秒自证：打开任意 STM32 项目 → 按 **F1** → 看命令列表里有没有 `Upload Firmware…`。

**官方明确支持**的是另外两条入口：VS Code 扩展与 wokwi-cli（二者共用 `wokwi.toml`），
其 `wokwi.toml` 文档的固件类型表里 **STM32 Family 明确列出 `.hex` / `.bin` / `.elf`**。

### 5.2 「Wokwi 里到底能不能起来」——**未验证**（本地无法验证）

wokwi-cli 运行仿真需要 `WOKWI_CLI_TOKEN`（我这边没有），所以**只做了静态核对，一次仿真都没跑过**。
逐条列清楚这一跑要证伪/证实什么：

| 待证事实 | 失败时你会看到 | 如果失败，最可能的原因 |
| --- | --- | --- |
| Wokwi 的 RCC 模型让 **HSE 起振 + PLL 锁定** | **两个 LED 都不亮、串口无输出**（我们的 `zl_clock_init()` 等 `HSERDY`/`PLLRDY`，超时即 `zl_panic` = 静默死循环） | Wokwi 对 STM32F1 的 RCC/HSE 建模不完整 |
| **SysTick 中断**真的按期到达 | LED 不闪（或只闪一次），串口可能有输出但 `t=` 不递增 | 中断没被使能/优先级不对 |
| **USART1** 真的发得出去、波特率对 | 串口无输出或乱码 | PCLK 与 BRR 不一致（静态核对是 72 MHz / 625） |
| 外接 LED 的接线与第二根引脚 | 外接 LED 不闪、板载 LED 正常 | `diagram.json` 与板子引脚排布（lint 只验引脚名合法，不验电气） |

调试手段（Wokwi 官方支持）：在 `wokwi.toml` 里加 `gdbServerPort = 3333`，用 VS Code
`Wokwi: Start Simulator and Wait for Debugger`，看 PC 卡在哪 —— 卡在 `zl_clock_init`
那一圈就是 HSE/PLL 没起来。

---

## 6. 官方依据（都是官方来源）

| 事实 | 来源 |
| --- | --- |
| STM32F103C8 / Blue Pill 被支持（Cortex-M3、64 KiB Flash、20 KiB RAM、72 MHz；板载 LED 在 PC13；SysTick / GPIO / USART / I2C / SPI ✔） | <https://docs.wokwi.com/parts/board-stm32-bluepill> |
| 支持的 MCU 家族里有 STM32F103C8；**没有 WCH / CH32V003** | <https://docs.wokwi.com/getting-started/supported-hardware> |
| `wokwi.toml` 字段（`version`/`firmware`/`elf`）、路径相对 `wokwi.toml`、**STM32 Family 支持 `.hex`/`.bin`/`.elf`**、ESP32 家族"只给应用镜像时 Wokwi 自带引导与默认分区表" | <https://docs.wokwi.com/vscode/project-config> |
| `diagram.json` 的 `parts` / `connections` / `serialMonitor` 字段与 `wokwi-cli lint` | <https://docs.wokwi.com/diagram-format> |
| `$serialMonitor` 的接法（`TX→RX`、`RX→TX`）与 `serialMonitor` 配置 | <https://docs.wokwi.com/guides/serial-monitor> |
| 自定义固件上传只写在 ESP32 一节（模板 + F1 命令 + "建议合成含引导/分区表的单个 bin"） | <https://docs.wokwi.com/guides/esp32> |
| 板载 LED 的电气接法（`A → 3V3.1`、`C → C13`） | <https://github.com/wokwi/wokwi-boards/blob/main/boards/stm32-bluepill/board.json> |
| `wokwi-cli lint` 命令（本目录用的就是它，版本 0.28.1） | <https://docs.wokwi.com/wokwi-ci/cli-usage> |
