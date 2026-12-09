---
title: 能力缺口与决策清单
description: 每条缺口的成因与归属（由能力矩阵生成，勿手改）。
---

<!-- 本页由 docs/14-gaps-decisions.md 同步复制（设计文档原文），请改原文件 -->

这份文档回答两个问题：**文档里那些 ❌ 各自为什么 ❌**，以及**哪些需要你拍板**。

下面的表**从 `spec/capabilities.json` 生成**（`tools/gen-docs-site.py`），所以不会漏项：
矩阵里每一条 ⛔/◐ 都会出现在表里。每条都带「为什么 ❌」与「下一步归属」，归属四类：

| 归属 | 含义 | 怎么算完成 |
| --- | --- | --- |
| **已修** | 查下来是**真 bug**（忘了做 / 做错了），已修好并加了回归测试 | 验收测试通过即关闭 |
| **待决策** | 需要产品/语言层面的取舍，请你选路线 | 你定了路线之后才动手 |
| **按设计哲学不做** | 与「能静态发现的绝不留给运行期」这类**设计边界**冲突，明确不做 | 永不做；写清是哪条原则，免得后人以为是漏做 |
| **立刻做** | 收尾性质的小活，不需要决策 | 直接做（当前没有积压） |

## 架构决策：内核 = 厂商无关的机制，包 = 厂商差异

这条是**分层判据**，不是风格偏好：内核里出现厂商名词，就意味着"再加一颗芯片要改内核"。

```
crates/**（内核）= 与厂商无关的机制
  判据：core 里不出现 esp_ / rp_ / wch_ / st_ 之类厂商名词
packages/**（厂商差异）
  能用【配置】表达的就配置（chip.toml / probe.toml / zl.toml）
  必须【代码】才能表达的，放包内代码（registers.c / wifi.c / drivers.h）或独立 crate
```

三条落地规矩：

1. **数值进包，算法留核**：偏移、窗口、对齐、`chip_id`、分区条目、`IMAGE_DEF` 的字节
   —— 全是**每颗芯片**的事实，写在 `chip.toml` 的声明段里（`[image.esp_app]` / `[boot.idf]`
   / `[boot.rp]` / `[entry]`），内核只读数值；CRC/MD5/段表/引导链装配这类**算法**留在
   `crates/**`（它们与"哪颗芯片"无关）。
2. **不认识就点名，不猜**：配置里出现内核不认识的值（`[chip.boot] layout`、
   `[boot.rp] checksum`、`[chip] image`）一律 `E8001`/`E8004` 点名报错，
   **绝不回退成某个默认值** —— 那正是"编得过、上板起不来"的来源。
3. **厂商专属的整块机制**（ESP 镜像格式、ESP 引导链装配、RP 引导 ROM 契约、
   `esp_rom` / `wch_isp` / `uf2` 三个探针后端）**不留在内核**：它们是独立的（子）系统，
   归 `packages/**` 的包内代码或独立 crate。当前状态与拆分顺序见
   [15-待办与验收计划](/design/15-待办与验收计划) 的 S54 节（逐条审计表）。

为什么这条值得写进决策清单：它直接决定"加一颗芯片要改几个文件"。
Step 1（2026-10-19）之前：ESP32-C3 的 `chip_id` / IROM·DROM 窗口 / MMU 页 / 分区表三条 /
`boot2` 长度 / `IMAGE_DEF` 20 字节全写死在 `crates/**` 里；之后：**只改 `chip.toml`**，
内核逐字节不变（证据见 S54 的 SHA-256 对照表）。

::: tip 状态是怎么标的
「完成」不看"写了多少代码"，只看**有没有可执行的验收断言**：
矩阵里 **183 条能力、182 条带可执行 verifier**，`python3 tools/check-capability-matrix.py` 一条条跑过才算绿。
未实现的构造一律**点名报错**（`E8002` 会说清缺什么），不存在"编不过就糊过去"的中间态。

> 下表由生成器写入（`docs/14` 源 + `tools/gen-docs-site.py`）：它的**行数**与
> "为什么 ❌"的文字来自 `spec/capabilities.json` 的 `detail` / `gap` 字段。
> **2026-10-20 已把三条滞后项改准**：① GD32VF103 的 USART「真板字节未验证」→ 真板已验证
> （`mismatches = 0` + 冷启动出 `ZL-ALIVE`，`docs/19` §3.3）；② 芯片包数量 9 → **18**
> （`find packages/chip -mindepth 2 -maxdepth 2 -type d`）；③ ESP32-C3 引导链「真板未验证」→
> 烧写 + 读回已验、**应用输出仍未验**（`docs/19` §3.5）。这三条只改 JSON 源并重生成，
> 生成物不手改；账目见 [`22-未做但预期要做.md`](/design/22-未做但预期要做) 的 T2。
>
> **2026-10-23 再核（同一批数据又长了一轮）**：① `packages/chip/` 现在 **20 颗**
> （`find` 可复核；多出 `espressif/esp32c6` 与 `espressif/esp8266`）；② ESP32-C3 的
> **应用输出 2026-10-20 已真板验证**（`C3-ALIVE` 每秒一行，`docs/15` §S70、`docs/19` §3.5 ④），
> 所以 `target.esp-app-image` / `target.esp-boot-chain` / `tool.probe-esp-rom` 三条的 gap 已从
> 「应用没跑起来」改成「两半都已验，剩 `Wifi.scan` 与 `zl probe flash` 的 `Broken pipe`」。
> 同样只改 `spec/capabilities.json` 并重生成。
:::

（下表由生成器写入，勿手工修改。）

<!-- capabilities:gaps -->

| 能力 | clang 后端 | zl 后端 | 为什么 ❌ | 归属 / 下一步 |
| --- | --- | --- | --- | --- |
| [停滞看门狗 `on stall(state.x, 5s)`](/language/concurrency) | ✅ | ⛔ | stall 看门狗在 clang 后端可用（含真机档），zl 后端报 E8002 | **待决策** — 跟 zl 后端范围一起定 |
| [数组作函数返回值](/language/types#数组) | — | — | 数组返回值需要返回 ABI（谁分配、谁释放、是否用隐式输出参数） | **待决策** — 同上，跟「数组作参数」一起定；当前已改为报 E8002 而不是生成坏 C |
| [复合赋值（`+=` / `-=` / `*=`）](/language/operators) | ⛔ | ⛔ | 规范里**没有**复合赋值语法，所以 `+=` 报 E1000（文档之前误写成语法糖，已改） | **待决策** — 需要你定：加不加 `+=`/`-=`。加的话必须同时定溢出档：`x += y` 用哪一档（`+` 还是 `+%`） |
| [目标侧调试打印：`dbg.println` / `dbg.print_hex` / `dbg.dropped`（R13）](/design/15-待办与验收计划) | ✅ | ⛔ | clang 后端与两档运行时已实现（逐字节 CRLF、release 整段剔除、有界超时 + 丢弃计数都有可执行断言）；自研后端是**按设计不支持**（它跳过 C 编译器直接出机器码，产物里没有任何运行时符号，也就没有 `zl_dbg_*` 与串口驱动可绑） | **待决策** — 若要自研后端也支持调试打印，得先给它一条运行时调用/串口路径（等于把 `zl_rt_bare.c` 的串口层搬进自研后端）——这与「自研后端的外设寄存器访问」是同一块工作（见 `periph.handle-param` 那条的 gap） |
| [`panic "消息"`（显式停机）](/language/statements#断言与故障) | ✅ | ◐ | 自研后端能 trap，但**打不出消息**：裸机上要输出字符串得先有 UART/半主机（semihosting）支持 | **待决策** — 跟「zl 后端下一步范围」一起定：先做定时器/中断，再考虑 UART 与半主机输出（后者能直接让 panic 有输出） |
| [语言级测试替身：`bind` / `FakeGpio` / `FakeAnalog` / `FakeUart` / `step(dt)`](/design/15-待办与验收计划) | — | — | 已实现的替身与查询有测试（真实包自带测试）；未做：其余四个替身、`step(dt)`、跨包外设名 | **待决策** — 按需要补替身与 step；跨包名要与别名/作用域机制一起做 |
| [`test "…" { }` 块的**运行**（`zl test`）](/language/index) | ✅ | ⛔ | 宿主档可用；自研后端缺 `assert`。是否补，跟「自研后端定位」一起定 | **待决策** — 若自研后端要做成可替代路径，就补 `assert`；否则维持宿主档测试即可（端到端不在zhul） |
| [浮点字面量与 `f32`](/language/lexical) | ◐ | ⛔ | 宿主档已经对了；裸机档缺软浮点运行时。自研后端则是有意不做（没有 FPU） | **待决策** — 三选一：①裸机档链接时带上 compiler-rt 的软浮点（体积 +1~2 KB，且打破「运行时自己写」的现状）；②手写所需的 `__aeabi_*`（大工程）；③明确「裸机不用浮点」，把这条标成按设计哲学不做。另外自研后端要不要为了 `Duration`（毫秒整数，不需要 FPU）单独放行，是同一决策的一部分 |
| [LSP：引用查找 / 重命名 / 语义高亮](/toolchain/editor) | — | — | 引用查找/重命名/语义高亮未实现，请求回 MethodNotFound（不静默） | **待决策** — 引用查找+重命名可以基于现有的项目级分析做（中等工作量）；语义高亮与 TextMate 高亮有重叠，需要你定要不要做 |
| [一型号一芯片包：同批 9 颗 ARM/RISC-V 型号各自成包（`packages/chip/` 现有 20 颗芯片包），且每包都能被 `zl build` 用来出产物](/design/07-包与构建系统) | ✅ | ✅ | 9 个包的事实与引脚表都有出处、`zl svd --check` 逐包通过、**9 颗全部真出产物**（Arm 8 颗查向量表基址与初始 SP；RISC-V 那颗查入口 = `flash_origin`、`_estack` = `ram_origin+ram_len`、`zl_trap_entry` 64 字节对齐、三个挂钩不是空壳）。**但**：①`Adc`/`Pwm`/`Timer.Capture`/`Uart`/`Spi`/`I2c` 的驱动都没写（`[pin.*]` 里那些能力是引脚的硬件事实，驱动用到即链接期缺符号）；②这 9 颗里只有 `gigadevice/gd32vf103cbt6` 上过板（2026-10-19 自研串口 ISP 烧写 + `mismatches = 0` + `go` 逐秒出字节；2026-10-20 按 RESET 冷启动出 `ZL-ALIVE`，`docs/19` §3.3），其余 8 颗仍未上板；GD32VF103 的 ECLIC 只有 SVD 的名字与偏移（SysTimer 连 SVD 都没有），行为依据是厂商固件库源码 + RISC-V CLIC 规范。 | **待决策** — ① 按家族补 GPIO 之外的驱动（先 Uart，串口引导要用）；② 给 GD32VF103 补 PLL 108MHz 档（来源：厂商 `system_gd32vf103.c`）并上板核对 trap/节拍/点灯。 |
| [外设声明与引脚绑定（经板级包）](/language/peripherals) | ✅ | ⛔ | clang 后端可用；自研 zl 后端报 E8002（外设访问、能力检查、事件轮询在 zl 后端尚未覆盖） | **待决策** — 跟「zl 后端下一步范围」一起定；那一条是这批 ⛔ 的共同上游 |
| [引脚能力不符：编译期报 E9010](/language/peripherals#能力检查在编译期完成) | ✅ | ⛔ | clang 后端可用；自研 zl 后端报 E8002（外设访问、能力检查、事件轮询在 zl 后端尚未覆盖） | **待决策** — 跟「zl 后端下一步范围」一起定；那一条是这批 ⛔ 的共同上游 |
| [外设配置参数拼错：报 E9210](/stdlib/peripherals#配置参数) | ✅ | ⛔ | clang 后端可用；自研 zl 后端报 E8002（外设访问、能力检查、事件轮询在 zl 后端尚未覆盖） | **待决策** — 跟「zl 后端下一步范围」一起定；那一条是这批 ⛔ 的共同上游 |
| [外设事件 `on <句柄>.<事件>`](/language/peripherals#事件-on-是顶层声明) | ✅ | ⛔ | 事件在 clang 后端可用（宿主+真机档都验过），zl 后端报 E8002 | **待决策** — 跟 zl 后端范围一起定 |
| [事件的种类（Gpio `edge` / AnalogIn `conversion` / Uart `rx_full`·`tx_empty`）](/language/peripherals#事件-on-是顶层声明) | ✅ | ⛔ | clang 后端可用；自研 zl 后端报 E8002（外设访问、能力检查、事件轮询在 zl 后端尚未覆盖） | **待决策** — 跟「zl 后端下一步范围」一起定；那一条是这批 ⛔ 的共同上游 |
| [输入引脚：is_high()/is_low() 读**输入数据寄存器**，启动时也真的配成输入/上拉](/language/peripherals) | ✅ | ⛔ | 语言层今天表达不出 `Gpio.InputPullDown`（`spec/stdlib.json` 的 `paths` 里没有这个名字），芯片包的 `caps` 也就写不出来 —— 硬件支持（STM32 的 CNF=10 + ODR=0 那一档），但语言层不可表达。引脚配置里"下拉"这一支代码**已实现**（`ZL_PULL_DOWN` → BCR/BSRR 清位），缺的是语言层的种类名。 | **待决策** — 要支持就加 `Gpio.InputPullDown` 到 `spec/stdlib.json` 的 `paths` 与 `pinRoles`（生成器会校验覆盖），同步语法高亮（`editors/syntaxes` + 两个副本）与 `spec/json-schema/chip-toml.schema.json`，再给芯片包的 `caps` 补一条 —— 这是**语言版本变更**，需要拍板（docs/15 D6）。 |
| [外设句柄作函数参数](/language/peripherals#外设在两个后端上的差异) | ✅ | ⛔ | C 后端已经支持句柄作参数（含跨包）；自研后端连外设访问都还没做，所以它仍然不支持 | **待决策** — 自研后端的外设寄存器访问（等于自己实现 HAL）—— 这是它最后一个大块 |
| [CH32V003 的 I²C1 / SPI1 / ADC1 / PWM / µs 时基（AFIO 重映射表 + 2 KB SRAM）](/design/17-新增芯片与板子支持) | ✅ | ⛔ | ① **真板未验证**：没有 CH32V003 开发板、没有逻辑分析仪/示波器 —— I²C 的 100k/400k 波形与上拉、SPI 的相位与最高 SCLK、ADC 的实际读数（**未校准**）、PWM 的实际频率/占空比、STK 的实测节拍与 µs 分辨率都没有硅上数据。② **2 KB SRAM 的硬边界**：带驱动包的工程过不了 `zl build` 的容量门禁（E9120）——不是编不过（编译全过、手工链接也过），而是估算口径：共享运行时的静态 RAM 已占 1844 B（`uart_buf[32][32]`=1024、GPIO 记账 4×32×4=512），门禁的栈上界又按**全量调用图**算（驱动包全部函数都在图里）得 321 B ⇒ 估算 1868 + 321 = 2189 > 2048（Flash 估算同样超：16735 > 16384；`--gc-sections` 后的真实镜像 10382 / 静态 1864）。③ `01` 档 I²C（PD1/PD0）不提供（PD1=SWIO）；USART1 的另外三档重映射未扩（表已在手）。④ PWM 只做默认映射 `00` 的 6 个通道（PA1 晶振、PD7=RST、CHxN 不给）。⑤ PA1/PA2 在本包 HSE 时钟树下是晶振脚，而上一批 `[pin.pa1]`/`[pin.pa2]` 仍写着 Gpio 能力 —— **已知遗留冲突**（本批只保证不在这两脚新增 Adc/Pwm）。 | **待决策** — ① 把运行时的静态 RAM 按芯片 RAM 缩放（`crates/zl-rt/runtime/zl_rt_bare.c` 的 `uart_buf`/GPIO 记账），或把栈上界改成只算**可达**函数（`crates/zl/src/main.rs` 的 `frames_of`）—— 两条都不在本批写范围；② 真板到手后按 `tools/probe-hardware-check.sh` 的同一形状补一条 CH32V003 实测脚本；③ 需要时按同一张 AFIO 表扩 USART1 的三档重映射与 PWM 的完全重映射档。 |
| [外设种类 `I2c` / `Spi`（主机）+ 假总线 `FakeI2c` / `FakeSpi`（逐字节事务断言）](/design/17-新增芯片与板子支持) | — | — | **语言层与宿主档已真**：`cargo test -p zl --test periph_bus` 跑的是 ZL 语言层测试（`bind bus = FakeI2c(...)` + `bus.write(...)`），断言逐字节事务行、`Nack` / `Timeout` 具名错误、MOSI/MISO 与端到端「读器件寄存器」；`python3 tools/check-stdlib-methods.py` 的 6 个方法可解析、2 个配置参数被接受。**真机侧此后已补**：芯片侧驱动（`st/stm32f103c8t6` 的 `zl_i2c_*_pin` / `zl_spi_*_pin`）＋ cgen 的总线 glue 已接线（见 `periph.bus-glue` 与 `periph.stm32f1-hal`），真机档不再缺 `zl_i2c_write` 一类符号；**其余芯片家族仍没有总线驱动**（绑上去仍是链接期点名缺符号，不静默）。**未验证 / 未做**：①真机时序、上拉、时钟拉伸**全部未验证**（本机 ST-Link 不在线，无硅上数据）；②宿主档的假总线**不会产生 `ArbitrationLost`**（单主机、无仲裁），该变体只在真机驱动里才会出现；③`Can` **没做**（`send`/`recv` 的 `Frame` 记录类型没定位置），`FakeCan` 因此仍报 `E8002`；④事件的 `I2c.*` / `Spi.*`（`rx`/`nack`/`error`/`rx_full`）**未实现**（今天是阻塞式主机 API）。 | **待决策** — 器件驱动第 1 批（AT24C02 / SSD1306 / 传感器寄存器读写）直接用 `I2c` + `FakeI2c` 写在 `packages/driver/**` 里、自带 `test` 块逐字节对账；其余芯片家族按 `docs/17` 的六步顺序补总线驱动（补完把本行的 `tool: partial` 按实测改）。 |
| [外设访问在 zl 后端：明确报 E8002](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | ✅ | ⛔ | clang 后端可用；自研 zl 后端报 E8002（外设访问、能力检查、事件轮询在 zl 后端尚未覆盖） | **待决策** — 跟「zl 后端下一步范围」一起定；那一条是这批 ⛔ 的共同上游 |
| [ESP32-C3 的语言层 WiFi（`Wifi` / `Net` 种类 + esp-idf 的 esp_wifi 栈）](/design/17-新增芯片与板子支持) | ✅ | — | **整条 WiFi 路径未在硅上验证** ✗：扫到 AP、`join`、`ip`、`rssi`、`disconnect`、以及 **PHY 校准数据真的被写回 NVS** 都没有真板数据（本轮 `/dev/tty.usbmodem3101` 在，但板子进不了下载模式：置 RTS=1 时 USB 设备不消失 ⇒ EN 没被自动复位拉动）。另外 `nvs`/`phy_init` 的**尺寸**（0x6000 / 0x1000）取自 esp-idf v5.1.4 `partitions_singleapp.csv` 的默认值，本轮离线（网络不可用）没能重新抓取 CSV 原文 —— 仓库内可核的是子类型号（`vendor/gen_esp32part.py`）、对齐与「表占一个扇区」这条约束，以及产物与官方生成器逐字节相同。`join` 的两段超时（关联 20 s / DHCP 10 s）是本实现的选择，没有实测依据。 | **待决策** — ① 手动 BOOT+RST 进下载模式后跑 `examples/wifi-scan/README.md` §3 的两条命令，把串口输出贴回来（这才能划掉「未验证」）；② 再把 `Net` 的六个方法从 `pending` 挪进 `methods`（lwIP 的 ICMP / socket / DNS 接线 + 各自具名码），然后是 HTTP / BLE / 以太网（wiznet w5500）。 |
| [`pub pin` 便捷赋值（`board.pa5 = true`）](/language/peripherals#pub-pin-引脚能力导出-当前状态) | ⛔ | ⛔ | 设计里写了 `board.pa5 = true` 这种便捷赋值，但没接通：把布尔赋给引脚能力类型报 E3001 | **待决策** — 需要你确认语义：`board.pa5 = true` 是「把该引脚配成输出并置高」还是「写一个已配置的引脚」？前者隐式改配置（便捷但不够显式），后者需要先声明句柄（显式但啰嗦） |
| [注册表来源：`https://`（走 curl 取索引）](/packages/standard) | — | — | 本环境没有网络，只能验证「取索引这段代码被走到」（本地路径与之共用 `read_index_text`），无法验证真实 https 取回 | **待决策** — 有网络时补一条联网测试；或由你决定是否接受「本地已测、远程同码路径」的覆盖度 |
| [ESP 应用镜像打包（`[chip] image = "esp-app"`）](/packages/chip) | ✅ | — | 「板上真的跑起来」**已真板验证（2026-10-20）**：合并镜像烧写 + 读回对账 ✅，正常引导后串口读到 `C3-ALIVE` 每秒一行（`docs/19` §3.5 ②③④、`docs/15` §S70）。格式与偏移另有可执行断言与官方工具逐字节对拍。**仍未验证**：`Wifi.scan`（`docs/22` H1 的后半段）与 `zl probe flash` 的 `Broken pipe` 根因（`docs/15` §S70.6 ②）。 | **待决策** — ① `Wifi.scan` 的真板一轮；② 复现并定位 `zl probe flash` 的 `Broken pipe`（同镜像同线），再决定是否给后端加重试；③ 见 `target.esp-boot-chain` 的 gap（两半都已验，剩上面两条）。 |
| [ESP32-C3 的**启动链**：二级引导 + 分区表 + 应用合成一条能启动的镜像（`zl build --boot-chain`）](/packages/chip) | ✅ | — | **两半都已真板验证（2026-10-20，`docs/19` §3.5 ②③④）**：合并镜像 `flash.espimage.bin`（引导 17824 + 分区表 3072 + 应用）真板烧写 + 读回对账（`zl probe flash` 十步全 `ok`、`readbackChecked = true`，与 `esptool` 写出的镜像逐字节相同）；**复位后应用真的跑起来了** —— 正常引导后串口读到 `C3-ALIVE` 每秒一行（15 s 16 行、40 s 41 行，`ESP-ROM` 只出现 1 次、无 panic；原始字节与三个根因见 `docs/15` §S70）。host 侧证据齐：与官方工具逐字节相同、`esptool image_info` 判 valid、`E8004`/`E9303` 全点名。**仍是未验证/未做**：① `Wifi.scan` 扫到「琦喻」（属 `docs/22` H1 的后半段，与本条无关）；② `zl probe flash` 那一轮在第 423 帧（≈447 KB）遇到 `Broken pipe`（USB 中途掉线并复位），改用 `esptool.py write_flash` 才写完，**根因未定**（`docs/15` §S70.6 ②）。 | **待决策** — ① 先把 `zl probe flash` 的 `Broken pipe` 复现一次（同一镜像、同一根线）并定根因，再谈给后端加重试；② `Wifi.scan` 的真板一轮（`docs/22` H1）；③ 若想完全免外部二进制，用自己 ESP-IDF 构建的 `bootloader.bin`（Apache-2.0）走 `--bootloader` 复验一次。 |
| [固件签名与防降级：`zl build --sign` 产清单 + 签名块；`zl flash --verify-sig` 校验（R11）](/packages/probes) | — | — | host 侧这一层**已落地并有可执行断言**（改一字节被拒且不碰后端、四种点名报错、与 `zl_pkg::sha256` 的交叉一致、json/text 同源、私钥不进仓库的扫描断言、签名版本单调）；**未验证/未做**三条：①经探针把**真机 Flash 读回来**再验签**未实现**（真板也没有）②**目标侧验签**（芯片上的 bootloader 验）属 **R12** ③**非对称签名**（Ed25519 / 国密 SM2）**未做**。 | **待决策** — **待决策（产品，不许擅自拍板）**：①要不要做非对称签名（Ed25519 / 国密 SM2）②要不要做目标侧验签（R12 的 bootloader）③要不要为此**引入密码学依赖**（本仓库硬规矩：引入要先问，离线即可构建）。接口位置已留：算法名一处取值 + 不认识的算法点名报错；完整口径见 `spec/probes.md` §6.7 与 `docs/15` §6.8 的 R11 行。 |
| [烧写到开发板：`zl flash` / `zl probe <能力>`（探针来自包，统一命令面）](/design/15-待办与验收计划) | — | — | 命令面、契约、四条前置校验、能力点名与原生后端（flash/verify/reset/halt/run/step/regs/read/write/erase/bp）都已落地并有可执行断言；**未验证**：ST-Link / J-Link / CMSIS-DAP / Black Magic 的**真板**（本机 `st-info --probe` = `Found 0 stlink programmers`，没有任何调试探针）；`debug` 的 GDB 联动仍未做（现在只起 server）；串口引导（R4，STM32 AN3155）与 UF2 拖盘（R5，RP2040 / RP2350）**都已实现**，各自的断言见 `tool.probe-serial-*` / `tool.probe-uf2-*` 两行。 | **待决策** — 硬件到位后跑 tools/probe-hardware-check.sh（烧 + 读回逐字节校验 + 复位读寄存器 + zl_tick_ms 递增），把输出回填本行；随后按 R4/R5 补后端 |
| [依赖版本求解 / 包签名 / 官方托管（注册表索引与 zl.lock 已实现）](/packages/#依赖求解的现状) | — | — | 版本求解需要一个「候选版本集合」与求解策略；签名需要密钥与信任模型；官方托管需要运维与发布流程。三者都是产品决策，不是实现难度问题 | **待决策** — 需要你定：①是否允许多版本共存，还是保持「一个包一个版本、冲突即报」；②签名是否做（做的话用谁的密钥、怎么轮换）；③官方托管自建还是交给静态站点 |
| [ESP32-C3 ROM 串口引导的命令面：`zl probe flash\|verify\|reset … --probe zhul/esp32c3-serial --port /dev/tty.usbmodem*`](/packages/probes) | — | — | 离线路径全点名（`E9309`/`E9321`/`E9320`/`E9304`/`E9303`×3/`E9308`/`--baud` 超范围）+ json/text 同源（成功与失败两条路径）+ `probe list` 的能力矩阵；**真端口上另有两条只读断言**：识别到 ESP32-C3（魔数 `0x1B31506F` / `chip_id = 5` / `UARTDEV_BUF_NO = 3` 内置 USB Serial/JTAG）并把**原始响应字节**打印出来、`reset` 之后 `SYNC` 不通（真的离开了下载模式）。端口不在或打不开时**如实跳过并打印原因**。 | **待决策** — ① 把「烧进去的镜像真能启动」补上（依赖引导链路线）；② 顺手把 `--baud` 提到 921600 实测一遍（ROM 自适配，但没量过误码率）。 |
| [GD32VF103 的串口引导：`zl probe flash <app.bin> --probe zhul/gd32vf103-usart --port <串口>`（GD 的 USART ISP，复用 an3155 实现）](/packages/probes) | — | — | **真板全链已实测通过**（2026-10-19，`/dev/cu.usbserial-1110`，BOOT0 拉高 + RST）：原始字节 `7F → 79`（同步）、`00 FF → 79 0D 30 00 01 02 11 21 31 43 44 63 73 82 92 06 79`（版本 `0x30`、13 条命令）、`02 FD → 79 01 04 10 79`（PID `0x0410`）、`01 FE → 79 30 00 00 79`；`zl probe flash app.bin`（2436 B）`ok = true`、`eraseCommand = extended-erase`、`written = 2436`、`sentBytes = 2539`、14 条帧账；`zl probe verify` ⇒ **`mismatches = 0`**（2436 B 逐字节相同）；`zl probe reset` ⇒ `reset = run`、`go 0x08000000` 两个 ACK，之后 `0x7F`/`00 FF` 不再应答 ⇒ 芯片已离开引导、在执行 Flash 里的代码。离线断言：`cargo test -p zl --test gd32vf103_serial` **7 passed**、`cargo test -p zl-probe-core` **42 passed**（含同步帧的三种结局：ACK/`NACK`=已同步/超时后补发一个 `7F` 冲半帧）。**未验证**：①**板上 LED 是否真的在闪**（`blink` 每 100 ms 翻转 PA1，没有人眼确认）⇒ 只写到「CPU 已离开引导、在执行 Flash 里的代码」，不写「看到灯闪」；②**13 条命令表与「`0x7F` 只认一次」只有实测、没有手册原文**（厂商没公开这颗的 USART ISP 逐帧文档）；③按页擦除未实现（`erase --addr/--len` ⇒ `E9320`）；④`8E1` 仍是 AN027 例程的参数（实测可用，但不是这颗手册原话）。 | **待决策** — ①人眼确认板上 LED 在闪（这一步软件证明不了）；②`ZL_GD32VF103_PORT=/dev/cu.usbserial-1110 cargo test -p zl --test gd32vf103_serial` 在真板在引导里时跑那条只读用例；③让 `serial_plan` 的计划文本按设备命令表描述（`crates/zl/src/probe.rs`，本轮写范围外）；④若想让别的 GD32VF103 板复现，重点看 PID 是否也是 `0x0410`（芯片包现在把 `id` 当期望值检查）。 |
| [自研本机探针后端：`backend = "probe-rs"`（ST-Link / J-Link / CMSIS-DAP / Black Magic / WCH-Link）](/design/15-待办与验收计划) | — | — | 代码与契约齐（族分类 ×5、能力、`present`、点名错误都有单元断言）；**真板只走到 open**：WCH-Link 枚举/归族/`present` 实测通过，但探针固件 2.1 低于 `probe-rs` 要求的 2.7，`open` 解析失败，烧写/读回校验/寄存器读取仍未在真板跑通；ST-Link / J-Link / CMSIS-DAP / Black Magic 没有硬件记录。 | **待决策** — 换 WCH-LinkE（CH32V305）且固件 ≥2.7 后跑 `zl probe flash/verify/reset` 并把原始 JSON 回填 `docs/15` §S62.9；插上 ST-Link 后跑 tools/probe-hardware-check.sh；J-Link / CMSIS-DAP / Black Magic 各自需要硬件。 |
| [自研串口引导后端：`backend = "serial-bootloader"`（STM32 AN3155，逐帧自实现）](/packages/probes) | — | — | 协议层与 CLI 层都有可执行断言（假串口逐帧字节、点名错误与退出码、`--dry-run` 不开串口），但**真板未验证：缺 USB-TTL**（本机 `result.serialPorts` 里只有蓝牙/调试控制台，没有 USB 串口设备）。ESP32 ROM 与 WCH ISP 两种串口引导、以及按页擦除（要页大小这个数据手册事实）**未做**。 | **待决策** — 接上 USB-TTL + BOOT0=1（BOOT1=0）后跑 `tools/probe-serial-check.sh --port <串口>`：烧 + 读回逐字节校验 + Go，把输出回填这一行。克隆版 ST-Link 没有虚拟串口，顶替不了 USB-TTL。 |
| [自研 ESP32-C3 ROM 串口引导后端：`backend = "serial-bootloader"` + `protocol = "esp-rom"`（逐帧自实现，含真板实测）](/packages/probes) | — | — | 协议层每条帧与每条失败路径都有可执行断言（SLIP 固定向量含 `0xC0`/`0xDB` 转义、命令帧逐字节、末块补齐、假串口下的 `E9322` + `reason = download-mode`/`timeout` 与**有界重试**），并且**真板实测过**「进下载模式 + 只读识别（魔数 `0x1B31506F`、`chip_id = 5`、`UARTDEV_BUF_NO = 3`）+ 真烧 131120 B + 读回 `mismatches = 0`」。**「烧完复位真的跑起我们的 app」也已验（2026-10-20，`docs/15` §S70、`docs/19` §3.5 ④）**：合并引导链 + 分区表 + 应用烧进去之后，正常引导下串口读到 `C3-ALIVE` 每秒一行，`ESP-ROM` 只出现 1 次、无 panic（此前 `Illegal instruction` + `PC = 0` 的根因是镜像缺 DRAM 段 + 中断向量没进链接，已修）。**仍未验证/未做**：`Wifi.scan`（`docs/22` H1 后半段）；`zl probe flash` 在本板某轮出现 `Broken pipe`（根因未定，`docs/15` §S70.6 ②）；**加密烧写 / Secure Download Mode / 厂商 stub / 压缩传输（`FLASH_DEFL_*`）未做**。 | **待决策** — ① `Wifi.scan` 的真板一轮；② 复现 `zl probe flash` 的 `Broken pipe`（同镜像同线）再定根因；③ 加密烧写 / 厂商 stub / 压缩传输按需再排。 |
| [UF2 的命令面：`zl flash\|zl probe flash <产物> --probe zhul/uf2 --chip rp2040\|rp2350`（真实 RP 目标产物端到端）](/design/15-待办与验收计划) | — | — | 文件层面全部有可执行断言（真实 RP2040 = Cortex-M0+/thumbv6m 与 RP2350 = Cortex-M33/thumbv8m.main 的 `zl build` 产物 → `.uf2` → 独立读回器逐字节；`--test probe_uf2` 另有按规范字面偏移的独立读回器、476/477 边界与**官方 `uf2conv.py` 交叉验证**；`--test uf2_flash` 另有 `--family` 与 json/text 同源）。**未验证：无硬件** —— 本机没有 Pico / Pico 2，「按住 BOOTSEL 插 USB、把 `.uf2` 拖进去真的能烧」没有跑过；**2026-10-16 更新**：RP2040 / RP2350 的**正式芯片包**已落地（`packages/chip/raspberrypi/{rp2350,rp2040}` + 板级包 `packages/board/raspberrypi/{pico2,pico}`）⇒ 现在 `rangeChecked = true`、地址来源写「芯片包 `rp2350` 的 flash_origin」；引导契约（RP2040 二级引导 / RP2350 IMAGE_DEF）见 `tool.rp-boot-images`。 | **待决策** — 插上一块 Pico / Pico 2：`zl flash app.bin --probe packages/probe/zhul/uf2 --chip rp2350` → 按住 BOOTSEL 插 USB → `cp app.uf2 /Volumes/<盘>/` → 重新插拔看程序是否跑（与 `tool.rp-boot-images` 一起回填本行）。 |
| [WCH 的 ISP 串口下载：`zl probe flash <app.bin> --probe zhul/wch-isp --port <串口>`（CH59x / CH32V003，逐帧自研）](/packages/probes) | — | — | **离线断言面已落地**：`cargo test -p zl-wch-isp` **17 passed**（按文档手算的固定向量：IDENTIFY `57 AB A1 12 00 00 00 4D 43 55 20 49 53 50 20 26 20 57 43 48 2E 43 4E AB`、ERASE 8 扇区、PROGRAM/VERIFY 的 `len = 5+n` 与 XOR 载荷、READ_CONFIG、DATA_READ、SET_BAUD 1 Mbps、XOR 密钥 `24×7 B6` 与校验和 `0xB2`；假串口下的 `reason = download-mode`/`timeout`/`unexpected-byte`/`nack`/`length` 与**有界重试**）+ `cargo test -p zl --test ch592f_serial` **16 passed**（dry-run 逐帧计划且不开串口、json/text 同源（成功 + 失败）、`E9309`/`E9321`/`E9320`×3/`E9303`/`E9304`/`E9308` 各一条并断言不是 panic、`PATH=""` 下 dry-run 仍成功、探针能力矩阵、真端口只读握手在没给 `ZL_CH592_PORT` 时**跳过并打印原因**）。**未验证**：①**真板**（CH592F）—— 本机没有板子，`PB22 接地进 BootLoader`、串口握手、真烧一个镜像、读回**全都没跑过**；②**CodeFlash 读回逐字节对账**做不到（协议限制，见上）⇒ 只有芯片内部比对；③末块 **8 字节对齐**是三个实现共同暗示的**推断**（厂商文档没有这句话）；④`SET_BAUD` 的「切完重开串口」路径真机未验证（CLI 因此点名 `E9320`）；⑤内置 USB 下载未做。 | **待决策** — 插上 CH592F 板子（或 CH592 评估板）后：按住 DOWNLOAD（PB22 接地）→ 插 USB 上电/复位 → 松开，然后 `ZL_CH592_PORT=/dev/tty.usbserial-XXXX cargo test -p zl --test ch592f_serial real_port` 跑只读握手（把原始收发字节回填 `docs/15` §6.8 的这一行）；通了再 `zl probe flash app.bin --probe zhul/wch-isp --port …` 真烧一次，并把 `result.frames` / `rawResponse` / `mismatches` 贴回文档。 |
| [WCH ISP 的第二颗型号：CH32V003F4P6 的 `[boot.wch-isp]`（`device_type 0x21` / `chip_id 0x30`，**没有下载引脚**）](/packages/probes) | — | — | **离线断言面**：`cargo test -p zl --test ch32v003_serial` **6 passed** —— ①`zl-pkg` 把 `[boot.wch-isp]` 的每个字段读出来并与原始出处逐条对齐（`chip_id 0x30` / `device_type 0x21` / `mcu_type 0x11` / `PD5`/`PD6` / `download_pin = "无"` / `reset_pin = PD7` / `activation` 里点名 `FLASH_STATR.MODE` / `source` 里带 YAML 的 SHA-256）；②`--dry-run` 的形状（端口 / 115200 8N1 / **38 块 × 56 B**（2128 B）/ 8 个扇区 / 偏移 `0x00000000` / 计划文本里有 `PD5(TX)/PD6(RX)` 与 `FLASH_STATR.MODE`，且**没有** `PB22`/`PA9`/`PA8`）；③`chip_id` 与 CH591(0x91)/CH592(0x92)/`device_type 0x22` **都不相等**，`--chip CH592` 也换不来 `0x30` 之外的标识；④16 KB 窗口的边界（16384 B 过、16384+8 B ⇒ `E9304`）。协议层另加一条单测（`zl-wch-isp` **18 passed**）钉住「提示里的进法/引脚来自芯片包，CH32V003 的提示里不出现 PB22」。**未验证**：①**真板** —— 见 `docs/15` §S61 与 `docs/17` §32 的实测记录：这颗的串口 ISP **要求芯片先停在 BootLoader 里**，而「进 BootLoader」要么由用户区代码主动跳、要么靠冷上电的 `START_MODE`；本机两轮各 15 分钟的有界轮询（`/tmp/bkBN_isp_poll.log` 9022 轮 + `/tmp/bkBN_isp_poll2.log` 9037 轮，合计 1800 秒）一次握手都没等到；收到的字节是**我们自己那帧的尾部**（`sent 192` / `recv 16`，`00 00 4D 43 55 20 49 53 50 20 26 20`，前 4 字节每次不同）⇒ 判读为芯片侧 PD5 没在驱动（板子没电 / 没共地），不是协议问题 ⇒ 「真烧 / `mismatches = 0` / PD0 的灯」全部**未验证**；②BootLoader 的 115200 是 `wchisp` 的默认档，**WCH 文档没有逐字写这颗的波特率**；③`START_MODE` 的复位值来自 RM 表格与 yaml 的 `RDPR_USER` 复位值 `0x08F75AA5`（bit21=1）**两处一致**，但「冷上电一定会给握手窗口」这一步**没有原文直说**。**2026-10-19 补（WCH-Link 那条 SWIO 路）**：`zhul/probe-rs` 后端本轮补上了 `wchlink` 族（`crates/zl-probe/src/native.rs` 的 `family_of()` / `wire_protocol()`；包 `probe.toml` 的 `families`），`zl probe list` 从 `other WCH-Link 1a86:8010` / `present=false` 变成 `wchlink WCH-Link 1a86:8010` / `present=true`，宿主断言 12 条（假 USB 描述符认族、线协议钉 JTAG、WCH-Link `chip_id` 选 CH32V003 且不串 CH59x、内置 target 的 16 KB / 64 B 页）全过。**但真烧仍停在 `open`**：本机那只 WCH-Link 的 `GetProbeInfo` 回 `82 0D 02 02 01`（payload 只有 2 字节 = 2.1 级固件、没有 variant 字节），而 `probe-rs` 0.32 要求 ≥3 字节（固件 ≥2.7）⇒ `E9322 open-probe: Invalid payload`；`AttachChip` 另回 `81 55 01 01`（`0x55` = failed to connect with riscvchip）。`probe-rs` 与 `ch32-rs/wlink` 都把 **CH549 变体**标成不支持 CH32V003（RV32EC）。原始字节与判读见 `docs/15` §S62、`docs/17` §33。 | **待决策** — 先换 **WCH-LinkE（CH32V305）且固件 ≥ 2.7**（`GetProbeInfo` 会回 3 字节）；接线 SWIO→PD1 / GND→GND / 3V3（或板子自供电、共地）后：①`zl probe flash app.bin --probe zhul/probe-rs --chip wch/ch32v003 --addr 0x08000000` 真烧 ⇒ 贴 `steps` / `bytes` 原始 JSON；②`zl probe verify …` 要 `mismatches = 0`；③`zl probe reset` 后看 PD0 的 LED 是否 1 秒闪一次。若仍只有这只老 WCH-Link：它的固件升级要 `WCH-LinkUtility`（Windows）或 `cjacker/wlink-iap`（面向 LinkE），本机 macOS + 离线做不了；「先用 WCH-Link 烧一段置 `FLASH_STATR.MODE=1` 的引导固件」是**循环依赖**（那也要先能写 Flash）——不行。串口 ISP 那条路的前置条件（板子有电 + GND 共地 + 冷上电给握手窗口）仍然未满足。 |
| [记录数组（`P[2]` 作为状态字段）](/language/types#记录) | ✅ | ✅ | 读与遍历都通了；缺的是**元素字段赋值**（需要一个「下标 + 字段路径」的赋值目标）。现在明确报错，不会静默写错地方 | **待决策** — 给 MIR 的赋值目标加一种 `StateIndexPath`（下标 + 字段路径），两个后端各自实现寻址 —— C 端一行，自研后端复用现有的 index_addr + 字段偏移 |
| [合宙 AirM2M「CORE ESP32-C3」板级包（`air2m/core_esp32c3`，每一条事实都有厂商出处）](/packages/board) | ✅ | — | 板级事实全部有厂商出处（官方 wiki + PlatformIO 板定义交叉核对），`SOURCE` 里逐条给了复核用的 `grep` 词；`[flash] len` 由 `zl pkg check` 校验（只有 board 能写、`len` 与 `source` 缺一不可）。**未验证**：①**LED 在真板上真的亮**（我们烧的是不带 LED 逻辑的镜像）；②经典款（板上焊 CH343 USB-TTL）那条路（本机是新款 USB 直连）；③`[flash] len = 4MB` 与实际器件一致（来源是厂商 wiki + PlatformIO，**没有读 `RDID` 实测**）；④完整 32 脚排针丝印表（wiki 给的是模组编号顺序，与丝印对应需实物核对）。 | **external** — ① 烧一个 `led1.high()` 的镜像，用眼睛确认极性（同时给 `tool.probe-esp32c3-serial-cli` 那条「能不能跑起来」提供素材）；② 拿到这块板的原理图 PDF 再核一遍排针表。 |
| [ESP32-C3 SuperMini 板级包（用户手上那块）](/packages/board) | ✅ | — | ① SuperMini 的官方原理图/丝印未取得 ⇒ 完整排针表、LED 极性、按键丝印都只能靠用户实测（板载 LED 的 `active_low` 按「多数版本」声明，用户的板子若相反要改一行）。② ESP32-C3 的 CPU 时钟树（160 MHz）与 WS2812 时序仍缺来源。 | **external** — ① 用户提供 SuperMini 的原理图或实测极性；② TRM 的 SYSTEM/RTC_CNTL 章节（CPU 主频）；③ WS2812 数据手册（板载 RGB LED）。 |
| [固定缓冲 `Buf`：无分配、写入有界、`as_str()`/`bytes()` 零拷贝视图](/design/03-语法与类型系统) | ✅ | ⛔ | 自研后端（`zl build --backend zl`）还没有 `str`/`Buf` 的机器码表示：`str` 是「指针 + 长度」的肥指针、`Buf` 是 128 字节结构体，二者都要新的 ABI/布局；第一片只覆盖标量/数组/记录，遇到它们的表达式会**点名报错**（不静默生成错码） | **按设计哲学不做** — 在自研后端里加 `zl_str`（两个寄存器）/`zl_buf`（栈/状态布局）与相应辅助调用；在那之前真机档请用默认 clang 后端（本仓库所有真机示例都是 clang） |
| [`busy_wait_us(n)`：阻塞式微秒等待（宿主假时钟 / 真机转调芯片的 `zl_delay_us`）](/design/05-外设与协议) | ✅ | ⛔ | 自研后端（`--backend zl`）还不支持外设与时序原语（它只覆盖整数/控制流/函数/状态字段/数组下标/记录字段），`--backend zl` 遇到 `busy_wait_us` 会走它自己的能力表报错；C 后端的宿主档与真机档都已验证。 | **internal** — `zl-arm` 补外设调用后，把 `zl` 列改 yes 并补 `--backend zl` 的断言。 |
| [`pub const` 定长数组（字库/查表的常量表）](/design/03-语法与类型系统) | ✅ | ⛔ | 自研后端（`--backend zl`）遇到任何 `const` 都报 `E8002 常量（N 个）`（它的能力表里常量还没做）；C 后端（宿主档 clang 与真机档 thumbv7m）都已验证 —— 包括 `.rodata` 里的字节。 | **internal** — `zl-arm` 补常量折叠与 `.rodata` 段后，把 `zl` 列改 yes。 |
| [字符串 `str`：UTF-8 字节序列 + 显式长度、编译期 `++` 折叠、只读视图零拷贝](/design/03-语法与类型系统) | ✅ | ⛔ | 自研后端（`zl build --backend zl`）还没有 `str`/`Buf` 的机器码表示：`str` 是「指针 + 长度」的肥指针、`Buf` 是 128 字节结构体，二者都要新的 ABI/布局；第一片只覆盖标量/数组/记录，遇到它们的表达式会**点名报错**（不静默生成错码） | **按设计哲学不做** — 在自研后端里加 `zl_str`（两个寄存器）/`zl_buf`（栈/状态布局）与相应辅助调用；在那之前真机档请用默认 clang 后端（本仓库所有真机示例都是 clang） |
| [运行时字符串拼接：点名拒绝并指向 `Buf`](/design/03-语法与类型系统) | ✅ | ⛔ | 自研后端（`zl build --backend zl`）还没有 `str`/`Buf` 的机器码表示：`str` 是「指针 + 长度」的肥指针、`Buf` 是 128 字节结构体，二者都要新的 ABI/布局；第一片只覆盖标量/数组/记录，遇到它们的表达式会**点名报错**（不静默生成错码） | **按设计哲学不做** — 在自研后端里加 `zl_str`（两个寄存器）/`zl_buf`（栈/状态布局）与相应辅助调用；在那之前真机档请用默认 clang 后端（本仓库所有真机示例都是 clang） |
| [`us_now()` / `us_since()` / `Timer.Capture`：微秒时基与输入捕获（测脉宽，回绕安全）](/design/15-待办与验收计划) | ✅ | ⛔ | 自研后端（`--backend zl`）连 `Expr::Intrinsic` 都还没接（`zl_us_now` / `zl_us_since` 会报 `E8002 zl 后端第一片暂不支持该表达式：Intrinsic(...)`）——与 `busy_wait_us` 同一个空白；C 后端的宿主档与真机档都已验证。 | **internal** — `zl-arm` 补内建与外设方法后把 `zl` 列改 yes；另外 `capture_edge` 是**软件轮询**（精度 = 轮询周期），要做硬件输入捕获得先给芯片包定「引脚 → TIM 通道」的契约（真机未验证）。 |
| [字符串字面量（`str`）](/language/lexical) | ✅ | ⛔ | clang 后端的 `str` 已可用（S52：UTF-8 校验、编译期 `++` 折叠、`len`/`eq`/`has_prefix`/`bytes`，见 `lang.str`）；**自研 `zl` 后端**还没有 `str`/`Buf` 的机器码表示（肥指针 + 128 B 缓冲都要新的 ABI/布局），所以本条的执行断言钉在 zl 上：必须点名 `E8002` | **按设计哲学不做** — 在自研后端里加 `zl_str`（两个寄存器）/`zl_buf`（栈/状态布局）与相应辅助调用；在那之前真机档用 clang 后端 |
| [RISC-V 芯片包的运行时挂钩：trap 分发（ECLIC）/ 节拍 / 临界区 / 复位 / 时钟](/design/07-包与构建系统) | — | — | 构建与产物层面全部有可执行断言（`cargo test -p zl --test chip_packages`：`zl_trap_entry` 64 字节对齐、入口 = `flash_origin`、`_estack` = `ram_origin + ram_len`、三个挂钩的符号大小 > 阈值（空壳会红）、`e_machine = 243`、elf/bin/hex/sym/map 五件齐；`cargo test -p zl --test riscv_bare`：`registers.c` 与 `startup_riscv.c` 在 rv32ec / rv32imc / rv32imac 下都编得过、芯片包只留运行时要提供的未定义符号）。**未验证**：①**没有开发板** —— 「CLIC 模式下 ECLIC 真的按 `mcause` 交付中断」「SysTimer 真的按核心时钟 / 4 计数」「HXTAL 真的起振并切过去」三条只在源码 / 原文级对齐；②SysTimer 与 ECLIC 的**行为**没有用户手册章节（SVD 里只有 ECLIC 的名字与偏移，SysTimer 连 SVD 都没有）；③（已修）`interrupts.h` 里的 `ZL_IRQ_WWDGT` 现在按厂商 `WWDGT_IRQn = 19` 生成：SVD 原文写成 0，`zl-svd` 用逐条带出处的勘误表（`SVD_ERRATA`）更正，生成物里有注释。 | **external** — ① 等一块 GD32VF103（Longan Nano）做上板核对：trap / 节拍 / 点灯；② 用 GD32VF103 用户手册的 ECLIC 与 RCU 章节把「模式 3」「计数分频 = 4」「SCS = HXTAL」从厂商源码级升到手册级；③ 补 PLL 108MHz 档与时基之外的驱动。 |
| [开漏输出：`Gpio.OpenDrain` 与 `Gpio.Output(open_drain = true)`（真寄存器 CNF=01）](/language/peripherals) | ✅ | ⛔ | 自研后端（`--backend zl`）不支持外设/寄存器代码生成（遇到 `periph` 就报 `E8002`），所以开漏的寄存器配置只在 C 后端（宿主夹具 + thumbv7m 真机档）验证。 | **internal** — 自研后端补外设与寄存器模型后，把 `zl` 列改 yes（届时复用同一份 `zl_pin_od[]` 语义）。 |
| [ESP32-C3 的 I²C / SPI / ADC1 / µs 时基（GPIO matrix + SYSTIMER）](/design/17-新增芯片与板子支持) | ✅ | ⛔ | ① 真板未验证：I²C 的 100k/400k 波形与上拉、SPI 的相位与 GPIO matrix 下的最高 SCLK、ADC 的实际读数（**未校准**）、SYSTIMER 的实测频率（16 MHz 出自 `soc_caps.h` 的注释，不是量出来的）都没有硅上数据；「NACK 落在地址还是数据阶段」的判据（按 `SR.TXFIFO_CNT` 推断）也没核对。② **ADC 校准未实现**：`adc_ll_calibration_init()` 要走片内 REGI2C + eFuse 初始码，本批没取到可验证依据 ⇒ 读回的是未校准原始值。③ ADC2（GPIO5）不实现（要过仲裁器且与 WiFi 共用）。④ I²C 一次事务的 TX 总量 ≤ 32（地址 1 + 数据 31）：更长的写事务返回具名 `overrun`，不静默拆成多笔。⑤ SPI 只做 CPU 模式 8 位全双工（无 DMA/段传输/四线模式、无硬件 CS）。 | **external** — ① 上真板（用户那块 SuperMini / CORE ESP32-C3）：先用 `examples/bme280-c3` 读一次 ID，再用逻辑分析仪量 100k/400k 的 SCL 占空比与上拉、量 SPI 的 1 MHz 波形，并把 ADC 的读数与万用表对照（量化「未校准」的误差）；② 若要校准，先取 `regi2c_ctrl_ll.h` 的时序与 eFuse 的 `ADC_SAR1_INITIAL_CODE` 布局；③ 需要 >31 字节的 I²C 写时，按 `driver/i2c/i2c.c` 的「32 字节一次 + 中断续写命令表」补多阶段路径。 |
| [RP2040 / RP2350 的 I²C / SPI / ADC / µs 时基（DW_apb_i2c + PL022 + SAR ADC + 64 位 1 MHz 计时器）](/design/17-新增芯片与板子支持) | ✅ | ⛔ | ① **时钟树没实现**：本批没有写 XOSC/PLL_SYS/CLOCKS（Arm 运行时那份 `zl_clock_init` 是 STM32 的 RCC 序列，在 RP 上落在 PADS_QSPI 的空地址里），所以 I²C/SPI 的分频基数是「板级声明的 sysclk」（132 MHz），真片上的 clk_sys 与实测 SCL/SCLK 频率未验证 —— 这是最大的一处缺口；② **ADC 未校准**（出厂校准在工厂测试/OTP，未取到可验证布局）⇒ 读回未校准原始码；温度传感器不是引脚、不暴露；③ RP2350 只做 QFN-60（GPIO30..47 与 8 路 ADC 未声明）；④ `probe` 的形状是 `S+addrW+0x00+P`（DW 的写命令自带数据字节，IP 能力边界）；⑤ I²C 时序没做数据手册 §4.3.14.1 的 `+SPKLEN/+1` 补偿（与 pico-sdk 同口径，实际 SCL 略低于请求值）；⑥ I²C/SPI 只有轮询主机（中断/DMA 未接线）；⑦ SPI 不支持 LSB-first（PL022 没有位序位，点名停机）；⑧ 真板一律未验证；⑨ `us_now()` 是 32 位、按 2^32 µs（≈71.6 分钟）回绕。 | **external** — ① 上真板（用户那块 Pico / Pico 2）：先用 `examples/bme280-rp` 读一次 ID，再用逻辑分析仪量 100k/400k 的 SCL 占空比与上拉、量 SPI 的 1 MHz 波形，并把 ADC 的读数与万用表对照（量化「未校准」的误差）；② 若要时钟树，按数据手册 §2.15–§2.18 写 XOSC→PLL_SYS→CLOCKS 并用 `ZL_CHIP_OWNS_CLOCK` 接管；③ 若要 ADC 校准，先取 RP 的出厂校准值布局（OTP/工厂测试）的可验证依据；④ 需要 >N 字节的 I²C 突发或更高吞吐时，按 DW_apb_i2c 的中断/DMA 路径补。 |
| [中断链：登记 → 中断控制器使能 → 分发 → 语言层 ISR](/language/concurrency) | ✅ | ⛔ | CH32V003 的"厂商机制"对齐只做到**结构级**：`mtvec = 表\\|3`、`INTSYSCR = 3`、`mstatus = 0x1880` 与表形状都照厂商启动文件写，但"模式 3 的硬件语义（表项是入口地址、硬件压栈的寄存器集合与栈切换）"没有手册章节可核，也没有开发板可验；ESP32-C3 的**外设中断**（除 SYSTIMER 节拍）没有实现：它需要在中断矩阵里把源映射到 CPU 线，而"哪个外设用哪条线"是策略而非事实，本包没有这张表，因此 `zl_chip_irq_route_enable` 在 C3 上**缺失**（用 C3 的 `interrupt X` 会在链接期点名缺符号）。 | **external** — ①拿到青稞 V2A 手册的 `mtvec`/`INTSYSCR`/PFIC 章节（docs/15 W1）后逐条核对，并在一颗 CH32V003 评估板上真跑一次节拍中断 + 一路外设中断；②给 ESP32-C3 补一张"中断源 → CPU 线"的映射表（esp-idf 有 `ETS_*_INTR_SOURCE` 与 `*_INT_MAP` 寄存器；SVD 里有各外设的 `*_INT_MAP` 字段），再实现 `zl_chip_irq_route_enable`。 |
| [ESP32-C3 的 LEDC/PWM 驱动](/language/peripherals) | ✅ | ⛔ | APB 时钟频率是「复位默认档」的假设（本包不实现 CPU/APB 时钟树，缺 TRM 的 SYSTEM/RTC_CNTL 章节）⇒ 一旦时钟树被配上，分频要跟着改；`zl_pwm_write_pin` 也不支持运行期改频率（LEDC 定时器由通道共享），遇到不同频率会点名停机而不是装作改了。 | **external** — 要精确的频率就得先有 TRM 的时钟章节（实现 `zl_chip_clock_init`）。在此之前，本包把「10 位量化档下能产生的范围」与「运行期改频率」两条都做成**点名停机**，并如实登记。 |
| [GD32VF103CBT6 的 USART0（TX=PA9 / RX=PA10，8N1，115200）：真板上第一个可观测输出](/packages/chip) | ✅ | ⛔ | **真板已验证（2026-10-19 烧写 / 读回 / `go`；2026-10-20 按 RESET 冷启动）**：`zl probe flash` 2436 B（`extended-erase`）、`zl probe verify` 的 `mismatches = 0`、`zl probe reset`（`Go 0x08000000`）之后串口逐秒打印 `TICK:4,V:4` … `TICK:15,V:15`；**用户按板载 RESET 冷启动，串口出现 `ZL-ALIVE` 周期行**（修前 0 字节，根因与修法见 `docs/15` §S67）。原始字节与逐帧账在 `docs/19` §3.3 与 `spec/probes.md` §6.10。**仍未验证**：①`ZL-BOOT-OK` 的原始 hex 未单独留档（它与 `ZL-ALIVE` 同一条打印路径，实测到后者即证明 `fn main` 已进）；②板上 LED 有没有在闪没有人眼确认。**未实现**：USART1/USART2（引脚表还没有 PD5/PD6 等脚）、`USART0_REMAP=1`（PB6/PB7）、中断收发（cgen 仍是轮询，与 STM32F103 包同一状态）、`Rs485` 能力（DE/RE 是板级收发器接线事实，无原理图不声明）。 | **external** — ① 按 `docs/22` 的 Y4 补一份 `ZL-BOOT-OK` / `ZL-ALIVE` 的 8N1 / 115200 原始 hex 时间线（`docs/19` §3.3 现在只有「出现 `ZL-ALIVE`」）；② USART1/USART2、`USART0_REMAP=1` 与中断收发要等引脚表与 cgen 的 RX 中断路径。 |
| [两颗 RISC-V 芯片的 UART 驱动（CH32V003 USART1 / ESP32-C3 UART0）](/packages/chip) | ✅ | ⛔ | CH32V003 的 PWM/SPI/I2C/ADC/µs 已在 2026-10-19 落地（见 `periph.i2c-spi-adc-pwm-ch32v003`）；本条的缺口只剩：USART1 的另外三档重映射（表已在手、本批没扩）与真板未验证。 | **external** — 需要时按同一张 AFIO 表（RM V1.6 §7.3.2.1）扩 USART1 的 01/10/11 三档；真板到手后补实测。 |
| [驱动包：BME280（I²C 温湿压）：芯片 ID / 标定读取 / 手册 §4.2.3 整数补偿（定点）](/packages/standard) | ✅ | ⛔ | 自研后端（`--backend zl`）尚不支持**常量**与外设：`zl build --backend zl --target thumbv7m-none-eabi` 对这个包报 `E8002 后端尚不支持该构造：常量（N 个）`（实测）。宿主档（clang）与 clang 真机档都已验证。 | **internal** — zl 后端补常量折叠 + 外设 glue 之后，把本行的 `zl` 列改成 yes 并补一条 `--backend zl` 的断言。 |
| [驱动包：奥松 DHT11 / DHT22（AM2302）单总线温湿度：起始/响应/40 位脉宽解码 + 校验和 + 具名状态](/packages/standard) | ✅ | ⛔ | **真器件 / 真板未验证**：本机没有 DHT11、没有 DHT22，也没有逻辑分析仪 —— 起始 18ms、响应 80+80µs、40 位脉宽、校验和全部只在**宿主档假微秒时钟 + 假波形回放**上断言过，不是硅上波形；F103 的 `busy_wait_us`（DWT）实际 1µs 分辨率/抖动、开漏上拉下的边沿、传感器实际脉宽分布（DHT11 的 83/87µs、23–27µs）都没有实测；出厂精度 ±5%RH/±2℃ 与 ±2%RH/±0.5℃ 只是手册值。另有两条**语言/运行时现状**：自研后端（`--backend zl`）不支持常量与外设，`zl` 列只能 no；DHT 要开漏 + 外部上拉，而开漏是**引脚能力 + 芯片驱动**的事实（F103 已实现，其它芯片未验证）。 | **external** — ① 有 DHT11/DHT22 与逻辑分析仪后做 HIL：量起始低电平、响应 80+80µs、0/1 位高电平与 CheckSum，并核对温度/湿度与基准计；② 上电延时（≥1s）目前由调用方负责，要不要做成驱动状态机的一档需要拍板（手册只写「上电后至少等 1s」）；③ 自研后端补外设/常量后把 `zl` 列改 yes；④ 若要支持 DHT12 等 I²C 变体，另开包，不塞进本包。 |
| [驱动包：DS18B20（1-Wire）：位时序（复位/存在脉冲/写 0/写 1/读位）+ CRC8 + 温度解码](/packages/standard) | ✅ | ⛔ | **真板未验证**：本机没有 DS18B20、也没有逻辑分析仪 —— 真机上跑的是芯片包的 `zl_delay_us`（STM32F1 = DWT 周期计数器），它的精度、上拉电阻下的边沿、从机器件实际的 tPDHIGH/tPDLOW 分布都没有硅上数据。另有一条**语言层的电气前提没落地**：1-Wire 要开漏 + 外部上拉，而芯片包的 `[pin.*].caps` 里**没有 `Gpio.OpenDrain`** ⇒ 应用绑不上；`Gpio.Output(open_drain = true)` 这个配置参数**被接受但芯片驱动没有实现**（仍是推挽）。所以现在的位时序在宿主档与生成代码上是对的，**接上真器件不保证能通**。自研后端（`--backend zl`）不支持常量与外设，本行 `zl` 列仍是 no。 | **hardware** — ① 给 F103 的 `registers.c` 落 `open_drain` 的引脚配置（CR 寄存器 MODE/CNF），并让 `pin.*.caps` 声明 `Gpio.OpenDrain`；② 有器件后补：真板单器件读温度、示波器/逻辑分析仪量 tRSTL/tPDLOW/tLOW0/tRDV 的实测值。 |
| [驱动包：DS3231（I²C RTC）：BCD 时间读写 / 温度 / OSF 判据（逐字节事务）](/packages/standard) | ✅ | ⛔ | 自研后端（`--backend zl`）尚不支持**常量**与外设：`zl build --backend zl --target thumbv7m-none-eabi` 对这个包报 `E8002 后端尚不支持该构造：常量（N 个）`（实测）。宿主档（clang）与 clang 真机档都已验证。 | **internal** — zl 后端补常量折叠 + 外设 glue 之后，把本行的 `zl` 列改成 yes 并补一条 `--backend zl` 的断言。 |
| [驱动包：ESP8266EX（UART + AT）：初始化/连 AP/TCP 连接/收发（含 +IPD 帧解析）](/packages/standard) | ✅ | ⛔ | 真机未验证（没有 ESP8266 模块/AP）：字节级协议结论、回显、帧解析都在宿主档用脚本化回包验过，但真实握手、波特率误差、模块固件版本差异未验；被动模式的 `AT+CIPRECVDATA` 响应按行读（文档未定义载荷里的 CR/LF 转义）⇒ 载荷含 CR/LF 会截断；`AT+CIPDINFO=1` + IPv6 远端因地址含 `:` 判 BadFrame。 | **external** — 有模块后在真机上跑一遍 probe→join→connect→send→recv（并把结果回填本行）；要支持被动模式收二进制，需要模块侧的转义/长度约定（文档没有，先不猜）。 |
| [驱动包：GNSS 模块（u-blox NEO-6M + 中科微 ATGM336H）：逐字节 feed + 语义 Fix + 超时判据](/packages/standard) | ✅ | ⛔ | 自研后端不支持包导入/外设/数组形参，`zl` 列只能 no。**真模块、真天线、真天空一律未验证**（没有 NEO-6M、没有 ATGM336H、没有示波器）：断言只证明"字节→语义"、生成物与链接产物，不证明接上模块就能定位。另有两条**缺出处**如实登记：NEO-6M 的**默认波特率**只有同族（u-blox 8/M8 手册附录 C.15.1 p.453 的 `baudRate 9600`）旁证，示例的 9600 直接依据是 ATGM336H 手册 p.5；模块**出厂默认发哪些句子/几 Hz** 没有出处，不做假设（收到别的就忽略）。UBX 配置（改速率/波特率）未实现。 | **external** — 自研后端补包导入后改 `zl` 列；拿到 NEO-6M 的数据手册/集成手册后把默认波特率与出厂句子表补成有出处；有模块与天线后做 HIL：冷启动首次定位、遮挡后 STALE 的实测时延、9600 下的丢字节率。 |
| [驱动包：HC-SR04 超声波测距：触发 10 µs 高电平 + ECHO 高电平宽度 ÷ 58 ⇒ 毫米整数 + 具名失败](/packages/standard) | ✅ | ⛔ | **真器件 / 真板未验证**：没有 HC-SR04、没有示波器/逻辑分析仪 —— 10µs 触发、ECHO 宽度、38ms 无回波、2–400cm 量程只在**宿主档假微秒时钟 + `FakeGpio.onewire_wave`** 上断言过，不是硅上波形；58 vs 58.82 的 −1.4% 系统偏差没有实测距离标定；340m/s 是手册常温值，温漂/多径/被测面角度未测；`RISE_TIMEOUT_US` 10ms 是**本包选择**（手册未给）；ECHO 是 5V 输出、F103 是 3.3V 逻辑，真板可能需分压/电平转换（本包不碰电气）。另有两条语言/运行时现状：`capture_edge` 超时是**点名停机**（不返回哨兵）⇒ ECHO 被拉死是运行时故障、不是本包的状态码；自研后端（`--backend zl`）不支持外设，矩阵 `zl` 列只能 no。 | **external** — ① 有 HC-SR04 与逻辑分析仪后做 HIL：量触发 10µs、不同距离的回波宽度、38ms 无回波，并用实测距离标定 58/58.82 的偏差；② 评估 ECHO 的 5V→3.3V 分压/电平转换；③ 若要覆盖「ECHO 被拉死」的故障，需要语言层给可失败的捕获（未做）；④ 自研后端补外设后把 `zl` 列改 yes。 |
| [驱动包：NXP MFRC522（RC522 蓝板）NFC 驱动：SPI 逐字节事务 + REQA/ANTICOLL/SELECT + MIFARE 认证/读写 + 具名错误](/packages/standard) | ✅ | ⛔ | **真芯片 / 真模块（RC522 蓝板）/ 真卡 / 天线 / RF 场 / Crypto1 加密链路一律未验证**（本机没有这些硬件，也没有逻辑分析仪/示波器）：断言只证明「字节 → SPI 事务 → 寄存器状态机」、生成物与链接产物，不证明接上模块就能读到卡。**模块排针是缺来源的一条**：本仓库没有 RC522 模块的官方原理图/脚位表，示例的 SDA/SCK/MOSI/MISO/RST/3.3V/GND 是模块丝印的常见接法（未验证）；驱动本身只认芯片的 SPI/CS/RST 信号（MFRC522 §7 p.8–9）。自检第 2 步手册写「Config command」，但 Table 149 里没有这条命令，驱动用 `Mem`（0001b，25 字节）解释 —— 已标成解释。硬件 CRC 协处理器、中断脚、7 字节 UID 的 CL2、Value block 四命令未实现。自研后端不支持外设/包导入，`zl` 列只能 no。 | **external** — ① 拿到 RC522 模块与 MIFARE Classic 1K 卡后做 HIL：init 读版本、REQA、anticoll BCC、select SAK、用出厂 Key A 认证、读块 4，再用逻辑分析仪量 9 MHz SPI 的 NSS/SCLK/MISO 时序；② 认证后 HLTA 需要 Crypto1（未实现）——真卡上验证 `antenna_off()` 关场复位这条替代路径是否被卡接受；③ 拿 RC522 模块官方原理图入库，把排针表从「丝印常见接法」升级为有出处的事实；④ 自研后端补外设后改 `zl` 列。 |
| [驱动包：MPU-6050（I²C 六轴 IMU）：WHO_AM_I 校验 / 14 字节块读 / 量程换算](/packages/standard) | ✅ | ⛔ | 自研后端（`--backend zl`）尚不支持**常量**与外设：`zl build --backend zl --target thumbv7m-none-eabi` 对这个包报 `E8002 后端尚不支持该构造：常量（N 个）`（实测）。宿主档（clang）与 clang 真机档都已验证。 | **internal** — zl 后端补常量折叠 + 外设 glue 之后，把本行的 `zl` 列改成 yes 并补一条 `--backend zl` 的断言。 |
| [驱动包：EC11 类旋转编码器：A/B 两相正交 + 3 ms 去抖窗口 + 抖动计数 + 轮询式 delta](/packages/standard) | ✅ | ⛔ | **真器件 / 真板未验证**：没有 EC11、没有逻辑分析仪 —— 正交序列、方向、3ms 去抖、32 位回绕只在**宿主档假 GPIO + 假微秒时钟**上断言过，不是硅上波形；3ms 是 ALPS 在 **R=5kΩ 外部上拉**下的最大值，内部上拉/RC 滤波/旋转速度会改变抖动长度（窗口可配置，但没实测）；**方向符号（+1=顺时针）是本包约定**（ALPS 没给 CW/CCW 文字）；30 定位点/15 脉冲的机械-电气相位对应未实测；**B 相没有单独去抖**（方向在 A 上升沿现读 B，B 恰在此刻抖动可能判错）；轮询会漏掉两次调用之间的完整相位步（调用周期必须短于最短步进间隔）。另有语言现状：`Gpio.InputPullUp` 与 `Gpio.Input` 不相容（E3001）⇒ 形参收不到 InputPullUp 句柄，上拉只能靠外部电阻；`inout` 只支持数组 ⇒ `delta` 是 `i32[1]`；自研后端不支持外设，`zl` 列只能 no。 | **external** — ① 有 EC11 与逻辑分析仪后做 HIL：量 A/B 相位差、抖动长度、定位点与脉冲的相位对应，并核对方向符号；② 评估内部上拉（30–50kΩ）与 ALPS 的 R=5kΩ 条件的差别；③ 若需要内部上拉，语言层要支持输入类相容，或给驱动加 InputPullUp 变体（未做）；④ 自研后端补外设后把 `zl` 列改 yes。 |
| [驱动包：SG90（PWM 舵机）：角度↔脉宽 500/1500/2400 µs + 50 Hz 占空比量化 + 具名越界](/packages/standard) | ✅ | ⛔ | 自研后端不支持外设/PWM，也不支持包导入后的句柄方法；C 后端已端到端验证（示例真机档 ELF + `zl_pwm_hz[] = 50`）。**真板未验证**：没有 SG90、没有示波器。 | **external** — 自研后端补外设后改 `zl` 列；有舵机后量 500/1500/2400 µs 的实际脉宽与 ±100 µs 量化的角度偏差。 |
| [驱动包：SSD1306（I²C OLED 128×64）：控制字节 / 初始化序列 / 清屏 / 5×7 字库写字符](/packages/standard) | ✅ | ⛔ | 自研后端（`--backend zl`）遇到**任何** `const` 都报 `E8002 后端尚不支持该构造：常量（N 个）`（`crates/zl-arm` 的能力表里常量还没做），所以本行的 `zl` 列仍是 no —— 与"const 数组支不支持"无关：C 后端（宿主档与真机档）都已验证。 | **internal** — `zl-arm` 补常量折叠（标量常量进立即数、数组常量进 `.rodata` 段）之后，把本行 `zl` 改成 yes 并补 `--backend zl` 断言。 |
| [驱动包：Semtech SX1278（安信可 Ra-01/Ra-02）LoRa 收发：SPI 逐字节事务 + 有界等待 + 具名超时/CRC](/packages/standard) | ✅ | ⛔ | **真芯片/真模块/真天线/真实空中收发一律未验证**（没有 SX1278 模块，也没有逻辑分析仪/频谱仪/天线）：断言只证明「字节 → SPI 事务 → 寄存器状态机」、生成物与链接产物，不证明接上模块就能通。真板 9 MHz SPI 波形、NSS 建立/保持、+20 dBm 档、RSSI/SNR 绝对精度（手册 p.87 Note 2 说 -164/-157 要校准）、DIO0 中断路径都没测；SF6/隐式头/CAD/跳频/LoRaWAN 未实现。自研后端不支持外设/包导入，`zl` 列只能 no。**另有一个本轮实测到的编译器缺口（不在本包写范围，未修）**：`crates/zl-pkg/src/lib.rs` 在扫到芯片包（目录里有 `chip.toml`）时走 `continue`，跳过了「登记别名到引用方」，于是根模块 `root_imports` 里没有 `chip`；HIR 的 `resolve_binding` 在 `import_packages` 找不到 `chip` 时既不报错也不绑定。应用只要 import 了别的包，`periph cs: Gpio.Output on chip.pb12` 就编得过但 `zl_pins[]` 是 `{0xFF,0xFF}`（真机 `zl_gpio_init_pin(0xFF,0xFF)` 会点名停机/写错寄存器）。示例用 `src/pins.zl`（只 import 芯片包）绕行，并在该文件头写清了原因；编译器修好后这层可以删掉。 | **external** — ① 修 `zl-pkg` 的芯片包 import 别名登记（把 `root_imports`/`deps[i].imports` 的登记挪到 `chip_dir`/`chip_packages` 分支之前，或在分支里补一次），并加一条「chip + 第二个 import」的回归；② 有模块/天线后做 HIL：两块 Ra-01 同频同 SF/BW/CR/同步字，测 RSSI/SNR/丢包率；③ 用逻辑分析仪量 9 MHz SPI 的 tsetup/thold/tnsetup/tnhold 与 NSS 边沿；④ 自研后端补外设后改 `zl` 列。 |
| [驱动包：W25Q64JV（SPI NOR Flash 8 MB）：JEDEC ID 校验 / 读 / 页写 / 扇区擦 / 有界 BUSY 等待](/packages/standard) | ✅ | ⛔ | 自研后端（`--backend zl`）尚不支持**常量**与外设：`zl build --backend zl --target thumbv7m-none-eabi` 对这个包报 `E8002 后端尚不支持该构造：常量（N 个）`（实测）。宿主档（clang）与 clang 真机档都已验证。 | **internal** — zl 后端补常量折叠 + 外设 glue 之后，把本行的 `zl` 列改成 yes 并补一条 `--backend zl` 的断言。 |
| [驱动包：WS2812B（800 kHz 单线归零码）：SPI 3 位编码 + 临界区整帧 + 复位 ≥50 µs](/packages/standard) | ✅ | ⛔ | 自研后端不支持外设/SPI；C 后端已端到端验证（FakeSpi 逐字节事务 + 真机档 ELF + 临界区生成物）。**真板未验证**：没有 WS2812B、没有逻辑分析仪/示波器；5V 供电时 VIH=3.5V 而 F103 输出 3.3V，可能需电平转换（未验证）。 | **external** — 有灯珠/逻辑分析仪后量 SPI 波形与复位宽度；若 3.3V 电平不被接受，加电平转换并复测。自研后端补外设后改 `zl` 列。 |
| [真机示例：GD32F103C8T6（Cortex-M3 / Arm）的 GPIO + USART0 心跳 —— 国产 Arm 线的第一颗芯片包](/packages/chip) | ✅ | ⛔ | **真板未验证**：本机没有 GD32F103C8T6 板、也没有 ST-Link（`st-info --probe` = `Found 0 stlink programmers`）⇒ HXTAL 是否真的起振、PA5/PA9 实接、串口波形、ST-Link 烧写全部没有硅上数据；断言只证明寄存器序列/换算/错误路径/链接是对的。**另一个缺口在工具链**：`[clock]` 表达不了 13.5 倍频（108 MHz）—— `crates/zl-pkg::BoardClock::pll_mul()` 只收整数 ×1…×16（`crates/zl-pkg` 不在本轮写范围），补上后板级包改成 `sysclk_hz = 108_000_000` 即可，芯片包一行不用改。**未提供的驱动**：`Adc`/`Pwm`/`Timer.Capture`/`Spi`/`I2c`/`zl_chip_us_now`/`zl_delay_us`/`[boot.uart]`（用到是链接期缺符号或编译期 `#error`）。 | **external** —  |
| [真板示例：DHT11（PB12）→ STM32F103C8T6 → ESP-01S（USART1 AT）→ Mac 的 TCP 行 + Mac 侧接收端](/packages/standard) | ✅ | ⛔ | **Mac 端没有收到 `T=..,H=..` 行 —— 卡在 `AT+CWJAP` 关联 AP**（真板，2026-10-18）：`AT` 与 `AT+CWMODE=1` 都 `OK`，而 `AT+CWJAP="<SSID>","…"` 在 4 次重试 × 每次 45 s 窗口里只拿到 `busy p...`（还在处理）与 `WIFI DISCONNECT`（关联上又掉），从来没有 `WIFI CONNECTED`/`WIFI GOT IP`/`OK`。要查的三件事都**未验证**（需要动硬件/环境）：①AP 是不是 **2.4 GHz**（ESP8266EX 只支持 2.4 GHz：Espressif ESP8266EX Datasheet v7.1 §1.1/Table 1-1，本机取回 SHA-256 `3a038e2f…`；Mac 在 `192.168.1.x`，若 `<SSID>` 是同一路由器的 5 GHz SSID，模块根本扫不到）；②ESP-01S 供电能不能给到关联峰值 **170 mA**（Table 5-3，@3.0 V）+ 瞬态（给不出就掉电重启，表现正是 `WIFI DISCONNECT`）；③SSID/密码本身（中文 SSID 按 UTF-8 6 字节发，不转义）。另外四条既有缺陷中，**本轮（S53）已修掉三条**：㈠ **真机档 `-O0` 缺 `__aeabi_memcpy`** —— `espressif/esp8266ex` 把 19 字节数组字面量按值传给 `console.write`，`-O0` 下 clang 从 `.rodata` 逐字节拷进临时数组 ⇒ 发 `__aeabi_memcpy`，而 `zl_rt_bare.c` 只补了 `__aeabi_memclr` ⇒ debug 真机档链接失败；现在补了 `__aeabi_memcpy`/`__aeabi_memcpy4`/`__aeabi_memcpy8`，debug 也能链（`cargo test -p zl --test bare_crt`）；㈡ **`Gpio.OpenDrain` 不装 GPIO 读钩子** —— `pinRoles` 把它记成 `input: false` ⇒ 只用开漏的程序（含仓库自带 `examples/dht22-read`）真板第一次 `is_low()` 就 `zl_panic("gpio 读：没有装引脚下层驱动")`（实测 tick 冻在 1）；现在 `input: true` 且 cgen 仍按开漏**输出**配置（`cargo test -p zl --test gpio_open_drain`）；㈢ **`fn main()` 在真机档从不被调用** —— `emit_main_bare` 现在进调度循环前调一次 `zl_fn_main()`，可达性分析也把它当入口（`cargo test -p zl --test bare_main`）；㈣ **仍未修**：驱动的 `at_tcp_connect`/`at_send` 只发单连接形态（不带 link ID），`AT+CIPMUX=1` 下必然失败，示例因此用 `MUX_SINGLE`。**未验证**：模块自己的 AT 固件版本（没读 `AT+GMR`）；CIPSTART/CIPSEND/SEND OK/Mac 打印整条后半链；用手摸/哈气的强制变化对照（需人在板边，本轮只证明读数随时间变化且落在量程内）；`st-info` 报的 `voltage: 43 mV` 与「板子在工作」矛盾，判为克隆工具读数错误、未用万用表核对；DHT11 的 2 s 间隔只用 `TOO_SOON` 计数间接证明，没有逻辑分析仪波形。 | **external** — ① 先确认 `<SSID>` 是 **2.4 GHz** 且 ESP-01S 由独立 3.3 V（≥300 mA）供电、与板子共地，再跑一次；② 若仍不行，烧一支只发 `AT+CWLAP` 的固件把 `atline` 读回来（列表里有没有 `<SSID>` 能把「扫不到」与「密码错」分开，后者会给 `+CWJAP:2`）；③ 拿到 `WIFI GOT IP` 后验 `CIPSTART`/`CIPSEND`/`SEND OK` 与 Mac 端打印，并在 `tools/at-sink.py` 侧留原始行；④ 修剩下那条：`at_tcp_connect`/`at_send` 加 link 参数（`AT+CIPMUX=1` 形态）；㈠㈡㈢ 已由 S53 修掉，示例里的两处绕行可以删；⑤ 顺带读一次 `AT+GMR` 把模块固件版本记进 README。 |
| [真板示例：GD32VF103CBT6 的 GPIO 扫描固件 —— 把「第 k 根脚」编成「k 次 1 秒长脉冲」，用来测出板载 D1/D2 接在哪两根 GPIO](/packages/standard) | ✅ | ⛔ | **D1/D2 的脚未验证** —— 固件只负责把序号编成节奏，结论要等**持有实物的人**报「D1 闪了几下」；在那之前 `packages/board/gigadevice/gd32vf103cbt6_core/SOURCE` 一根 LED 脚都不写（不写「应该是 XXX」）。**盲区（本轮扫不到）**：`PA13`/`PB7`/`PB9`/`PB11` 与 `PC13`/`PC14`/`PC15` **不在芯片包 `[pin.*]` 里**（芯片包 SOURCE §3：LQFP48 上位置号不唯一 / 与 Type 不同行，没进表）⇒ 语言层写不出 `on chip.pc13`；`PA14` 在包里但本轮**策略性回避**（调试口那根脚）。**时钟是头号嫌疑**：芯片包的 `zl_chip_clock_init` 只做 HXTAL 直连（使能 → 等 `HXTALSTB` → 切 `CK_SYS`，失败 `zl_panic` 停机），**没有 IRC8M(HSI) 路径** ⇒ 板上没有 8 MHz 晶振时固件会停在时钟自检，一个灯都不亮（判读表写在示例 README §4）。**真板那一步没跑**：`flash`/`verify`/`reset` 三条命令只以 `--dry-run` 验过形状（从示例目录调用能读到芯片包的 `[boot.uart]`：USART0 / PA9 / PA10 / 115200 8E1 / 3428 B @ 0x08000000），进引导要人手 BOOT0 + RST。`zl build --backend zl` 对 `zhul/rv32imac` **一律报 `E8002`**（自研后端只发 Thumb-2）。 | **external** — ① 用户按示例 README §6 的步骤进引导（BOOT0 拉高 + RST）→ `zl probe flash/verify/reset`（`ZL_REAL_BOARD=1 ZL_GD32VF103_PORT=…` 时 `real_board_flash_is_gated_by_env` 会自动跑这三条）→ 数「D1 闪了几下」；② 拿到结论后把 D1/D2 的引脚与极性写进 `packages/board/gigadevice/gd32vf103cbt6_core`（出处写「用户实测确认」+ 日期），再把 `examples/blink-gd32vf103cbt6` 从 `sipeed/longan_nano` 指到它并复烧验证；③ 若判读成「两个灯都没反应」，先给芯片包加 **HSI(IRC8M)** 路径（`registers.c` 的 `zl_chip_clock_init`，本轮写范围外），再给芯片包补 `[pin.pc13..pc15]` 之类没进表的脚；④ 灯若在 PC13–PC15，扫描清单要跟着扩。 |
| [协议库：NMEA 0183（帧/校验和/talker 无关的 GGA·RMC·GSA·GSV + ddmm.mmmm 定点换算）](/packages/standard) | ✅ | ⛔ | 自研后端（`--backend zl`）不支持包导入后的记录/联合与数组形参组合，本包只用 C 后端验证。**与硬件无关**，所以没有"真机未验证"这一项；但 **NMEA 0183 标准原文（收费文档）未入库**，全部"标准"陈述来自 u-blox / 中科微 / ComNav 三份厂商公开手册的转述与实抓，逐条标了页码；**ATGM336H 的字段表是图片**（取不到文字），"北斗与 GPS 同构"靠 p.6 实抓 + p.7 talker 说明 + u-blox 字段表三处合起来（SOURCE §五 已写明这是最弱一环）。只做 GGA/RMC/GSA/GSV 四句，GLL/VTG/GNS/ZDA/GBS/GST 未做。 | **internal** — 自研后端补包导入与数组形参后把 `zl` 列改 yes；拿到 NMEA 0183 原文后补标准条款引用；要更多句子时按同一套 `Num`/`fld_*` 拼（字段表在 u-blox p.149/p.151/p.155/p.160/p.161）。 |
| [协议库：NXP MFRC522 的寄存器层与帧层（SPI 地址字节 + 寄存器/命令 + CRC-A + PICC 状态机 + 自检表）](/packages/standard) | ✅ | ⛔ | 自研后端（`--backend zl`）不支持包导入，本包只用 C 后端（宿主档）验证。与硬件无关，所以没有「真机未验证」这一项；但 **ISO/IEC 14443-3 原文（收费）未入库**，BCC 的 XOR 定义与 SELECT/HALT/READ 帧图用同厂 MF0ICU1 数据手册（p.10/p.14/p.16）作公开依据，**不引用 ISO 条款号**。另有两条没有由入库原件直证：CRC 低字节先发（来自 MF0ICU1 图 C0 C1 的画法）、4 字节 UID 卡的 BCC 公式（MF0ICU1 只逐字写 7 字节 UID 的 CL1/CL2 两式，4 字节情形是同一规则的直接代入）。7 字节 UID 的 CL2、Value block 的四个命令、Crypto1 未实现。 | **internal** — 自研后端补包导入后把 `zl` 列改 yes；拿到 ISO/IEC 14443-3 合法副本后把 BCC/CRC 字节序/CL2 的条款号补成直证；要做 CL2 时按 MF1S50 Table 9 的 95h/97h 与 MF0ICU1 §7.6.4 p.15 单独开一条路径，不要塞进 CL1。 |
| [协议库：Semtech SX1276/77/78/79 的 LoRa 寄存器层（频率/带宽/SF/CR/功率编码 + 状态机 + DIO/IRQ）](/packages/standard) | ✅ | ⛔ | 自研后端（`--backend zl`）不支持包导入后的常量/数组形参与外设，本包只用 C 后端（宿主档与真机档）验证。与硬件无关，所以没有「真机未验证」这一项；但数据手册是厂商公开 PDF、不是开源许可证，本仓库只引用数值/位域/页码，不复制正文与图表。SF6/隐式头/CAD/跳频/LoRaWAN 明确未实现（SF6 被具名拒绝）。 | **internal** — 自研后端补包导入与数组形参后把 `zl` 列改 yes；要做 SF6 时按 p.27 的 implicit header 三件套单独开一条配置路径，不要把它塞进 explicit 的 SF7..12。 |
| [GDB 联动：`zl probe debug <app.elf>` 起 GDB server + 用 GDB 客户端读我们的符号（R6）](/packages/probes) | — | — | 离线断言面**已落地**（`crates/zl/tests/gdb_debug.rs` 7 条：json/text 逐项同源（成功 + 失败）、拿 `zl build` 真机档 ELF 干跑并断言计划里有**我们的 ELF 路径**与 `target extended-remote 127.0.0.1:<端口>` 与 server 参数 `st-util -m -p 4242`、`--gdb-port` 能换端口（排除写死 4242）、`--dry-run` 不起进程、四种点名报错 `E9301`/`E9303`/`E9321`/`E9309` 各一条并断言**不是 panic** + 动手之前没起过进程）；**未验证**：①**真板**（ST-Link 插在 USB 上）的 `halt` / `step` / `regs` / `bp` 一轮 —— 本机 `st-info --probe` = `Found 0 stlink programmers`、`zl probe list --format json` 的 `result.devices = []`（列表里 `zhul/stlink` 的 `present=true` 是**工具在 PATH 里**，不是探针在 USB 上）；②**真连读符号** —— 宿主没有 `gdb` / `arm-none-eabi-gdb` / `gdb-multiarch`，测试走「跳过 + 打印原因」分支，**不假装连过**；③自研 `probe-rs` 后端**按设计不做 `debug`**（点名 `E9308`），它的 `halt` / `step` / `regs` / `bp` 同样要等硬件到位。 | **external** — ① 把 ST-Link 插上 USB 后跑 `tools/probe-hardware-check.sh` 与 `zl probe list --format json`，把 `halt` / `step` / `regs` / `bp` 一轮的原样输出贴回 `docs/15` §6.8 的 R6 行；② 装上 `arm-none-eabi-gdb` 后重跑 `cargo test -p zl --test gdb_debug`，让第 4 条真连断言从「跳过」变成真跑（命中 `connected` 与 `symbolsLoaded`）。 |
| [自研 UF2 拖盘后端：`backend = "uf2"`（RP2040 / RP2350，产 `.uf2` 文件，不经任何 host 工具）](/toolchain/backends) | — | — | 「拖进 BOOTSEL 盘真的能烧」**未验证：没有 Pico / Pico 2 硬件**（我们只产文件，不碰挂盘与 ROM 引导流程）；`.elf` 输入已用**真实 `zl build` 产物**验到（`crates/zl/tests/uf2_rp_targets.rs`：程序头 LMA、连续段合并，`.elf` 与 `.bin` 打出的 `.uf2` 逐字节相同；此前只有手工拼的 ELF 夹具）；`INFO_UF2.TXT` 认盘只在宿主的目录形状上验过；官方 `uf2conv.py` 的交叉验证已跑通（1000 B 回环逐字节相同），但它是**工具级**证据，不等于真板能烧。 | **external** — ① 一块 Pico 或 Pico 2：按住 BOOTSEL 插 USB → `zl flash app.bin --probe zhul/uf2 --chip rp2040` → 把产出的 `app.uf2` 拖进盘符 → 重新插拔看是否真的跑；② 官方 `microsoft/uf2` 的 `utils/uf2conv.py` 交叉验证**已完成**（`crates/zl/tests/probe_uf2.rs` 里跑，转回的 `.bin` 与输入逐字节相同），真板上再跑一遍更佳；③ RP2040 / RP2350 的芯片包（flash_origin / flash_len）排在 R14，补上后 Flash 范围检查从「如实说没查」转为真查。 |
| [RP2040 / RP2350 的可启动镜像：`zl build` 产出**引导 ROM 认得的** Flash 镜像（二级引导 / IMAGE_DEF）](/design/15-待办与验收计划) | — | — | 镜像层面**全部**有可执行断言（6 条：RP2350 链接地址 0x10000000 且 IMAGE_DEF 在前 4 KiB 内；RP2040 向量表在 +0x100、前 256 字节**逐字节 == 入库 boot2 blob**、末 4 字节校验和 == 0x2BB393DD（测试独立实现 + `zl_rt::bootrom_checksum` 各算一遍）；`.uf2` 首块 `targetAddr = 0x10000000`、各块 payload 按 `targetAddr` 拼回 == 输入 bin 逐字节相同；ELF 的 LMA 与 targetAddr 一致；json/text 同源；缺 blob/校验和错**点名报错**）。**未验证：真板拖盘** —— 本机没有 Pico / Pico 2，「按住 BOOTSEL 插 USB ⇒ 出现大容量盘 ⇒ `cp app.uf2 /Volumes/<盘>/` 真的能起」没有跑过。RP 的外设**只实现了 GPIO 与毫秒节拍**（UART/I2C/SPI/PWM/ADC 没有驱动，绑上去是链接期点名缺符号）；Pico 2 的 150 MHz 用 12 MHz 晶振配不出来（12×12.5 不是整数倍，PLL 模型只支持整数倍）⇒ 板级包写 144 MHz 并点名这个缺口。 | **user** — 插上一块 Pico 2：`zl build --release --target zhul/cortex-m33 src/main.zl` → `zl flash target/zl-build/cortex-m33-release-src-main/app.bin --probe packages/probe/zhul/uf2 --chip rp2350` → 按住 BOOTSEL 插 USB → `cp app.uf2 /Volumes/<盘>/` → 重新插拔看 LED；Pico 1 同理（`--target zhul/cortex-m0plus` + `--chip rp2040`）。 |
| [指针 / 引用类型](/language/types) | ⛔ | ⛔ | **设计边界**：裸机没有栈保护、没有 MMU，指针/引用/动态内存是最容易把「编译期能发现的问题」变成「上电之后才发现」的东西 —— 这与「能静态发现的绝不留给运行期」这条原则直接冲突 | **按设计哲学不做** — 不做。真需要 DMA 这类场景时，只加**外设窗口类型**（受能力系统约束的受限访问），而不是放开通用的指针/引用 |

合计 **79** 条：已修 **0** 条、待决策 **34** 条、按设计哲学不做 **5** 条、立刻做 **0** 条。

<!-- capabilities:gaps:end -->

## 写这份清单之后，已经做掉的（含证据）

清单里当时标 ❌ 的几件事，后来已经落地。这里逐条给出**验收在哪**，免得文档比实现旧：

| 当时的状态 | 现状 | 证据 |
| --- | --- | --- |
| 包管理「只有 path 依赖，注册表 / `zl.lock` 未实现」 | ✅ **已实现** | `zl_deps/` + 全局目录 + `zl.lock`（精确来源 + sha256 + 确定性序）+ `install` / `--frozen` / `list` / `remove` + 照锁冷装；离线 E2E：`cargo test -p zl --test pkg_install`、`--test pkg_registry` |
| 只有 `path` 来源 | ✅ **路径 / git / `gh:` 简写 / 索引注册表** 都支持 | 同上；注册表索引格式见[社区包标准 §3.2](/packages/standard) |
| 包管理器按名字装「未实现」 | ✅ 本地目录 / `file://` 索引已离线验证；`https://` 同码路径（本环境无网络未验证，矩阵里带 `gap`） | `pkg.install-registry` / `pkg.registry-http` |
| 自研后端「只覆盖整数与状态」 | ◐ 仍然只覆盖这些，但**修掉 4 个真错码**并做了两轮运行时优化 | `zl.multi-func-control-flow`、`zl.narrow-truncation`、`zl.locals-in-registers`（周期 −13.4%） |

两个真 bug 的追查记录（都是「看着像不支持，其实是实现错了」）：

### 1 嵌套记录：不是「不支持」，是 C 结构体顺序错了

现象：`type Out = { i: In }` 一直报 C 编译错误 `unknown type name 'In'` ✗，
看起来像「嵌套记录不支持」。真正原因：`zl-cgen` 按**声明顺序**输出 `typedef`，
`Out` 在内层 `In` 之前定义 ✗。改成**按依赖拓扑序**输出后，嵌套记录的初值、读、写全部正确
（实测 `state.o.i.a` 从 7 加到 17 无误）。顺带修了 MIR 里「嵌套记录初值被当成非常量」的判断。

### 2 数组字面量初值：MIR 少了这一个分支

现象：`buf: u16[3] = [10u16, 20u16, 30u16]` 报 `E8002 非常量的状态初值` ✗。
真正原因：MIR 的初值降级里没有「数组字面量」这一支，落到常量求值返回 `None` ✗。
补上 `Init::ArrayLit` + cgen 递归渲染后可用（实测 `sum=60` 正确）。

> 附带修正：**数组作返回值**以前会生成不存在的 `zl_array` 类型，报的是 C 编译错误 ✗；
> 现在改成 `E8002 数组作返回值（还没有数组返回的 ABI）` ✓ —— 未实现就点名，不生成坏码。

## 需要你决策的（按影响排序）

每一条都带「现状」，方便你看到它还卡在哪。

### 决策 1（最重要）：打通「指针/别名分析」这一层

**它一次性解开 4 条 ⛔**：数组作参数、数组作返回值、外设句柄作参数、**依赖模块里调用外设方法**。
**现状（2026-11-02 复核，已不是"未动"）**：`clang` 线已落地大半 —— 数组作参数（`lang.array-param` clang ✅/zl ✅）、
**外设句柄作函数参数（含跨包）**（`periph.handle-param` **clang ✅**；`crates/zl/tests/periph_param.rs` 7 条（含**返回值** `pick()`/`blink(pick())`），
含"跨驱动包"用例 ⇒ **驱动包封装硬件已成立**）、数组作返回值（`lang.array-return` **partial**：ABI 已定）、
依赖模块/跨包的句柄调用已通（直接"外部命名空间调用"仍拦）。**自研后端（`zl`）仍全 ⛔**：
没有外设寄存器访问/HAL（`periph.native-backend`/`periph.binding`/`periph.event` 等 7 条），
所以同一份"驱动包封装硬件"的写法在 Xtensa/AVR/8051 上仍点名。**剩下的真缺口是自研后端的外设访问，不是指针层本身**。

今天硬件访问只能写在**应用根模块** ✗ —— 这直接决定了驱动包只能做「协议与数据」（见[社区包标准 §1.1](/packages/standard)）。
三条路线：

| 路线 | 做法 | 代价 | 适合 |
| --- | --- | --- | --- |
| **A（我建议）** | 引入**受限 `inout` 引用**：只能作形参、不能保存、不能返回 | 中：需要别名规则与借用检查的最小实现 | 想写出「驱动包封装硬件」的写法，同时保住零成本与安全边界 |
| B | 数组退化为「指针 + 长度」两个参数；句柄按**单态化**（每个具体句柄生成一份函数） | 中高：代码体积上升，跨包单态化要处理 | 只想要数组参数，不想要通用引用 |
| C | 维持现状（只支持 `= 0` 初值与根模块访问） | 零 | 短期只做应用，不做驱动生态 |

### 决策 2：自研后端（zl）的下一步范围

14 条 ⛔ 都挂在这一条上（外设、任务、中断、事件、除法、浮点、Duration、assert、panic）。
当前 zl-arm 只覆盖「整数 + 控制流 + 调用 + 状态 + 数组下标 + 记录字段」✓。
现状：**范围未扩**，但**内部质量提升了** —— 修掉 4 个真错码（解释器译码、多调用表达式、标签跨函数撞名、
栈帧回填）、补齐窄类型按 C 语义截断、并把标量局部变量放进 `r4–r7`（周期 **−13.4%**，见[性能基线](/toolchain/performance)）。

| 路线 | 内容 | 价值 |
| --- | --- | --- |
| A | 停在「纯计算 + 状态」最小闭环 | 证明「不依赖 C 工具链」这条路可行（已完成使命） |
| **B（我建议）** | 补**定时器/中断**（`every`/`after`/`interrupt`/`critical`） | 裸机最需要的下一跳；不需要外设寄存器知识 |
| C | 再补外设寄存器访问（GPIO/UART…） | 等于自己实现 HAL，工作量最大，收益与 C 后端重叠 |

### 决策 3：记录字段默认值 —— ✅ 已按规范实现

规范 `spec/type-system.md` 早就写了 `{ f: T = 默认值 }` ✓，但实现一直报 `E3001 缺失字段` ✗ ——
这是**规范与实现不一致**，属于该补的基础，不是需要你拍板的事，已直接做完：

| 规则 | 行为 |
| --- | --- |
| 默认值形态 | **必须是编译期字面量常量**：整数（可带一元负号）或 `true`/`false`；其他写法报 `E3021` |
| `P()` | 允许（只要每个字段都有默认值） |
| 部分字段 | `P(y = 1i16)` 合法，省掉的字段取默认值 |
| 缺了没有默认值的字段 | 仍报 `E3001`，提示里**只列这些字段**（不再把有默认值的也算进去） |
| 跨包构造 | 默认值在 HIR 阶段就求成常量存进分析结果，所以包里声明的记录在应用里构造也正确 |

验收：`cargo test -p zl --test record_defaults`（全默认 / 部分默认 / 布尔 / 负数 / 函数体内构造 /
缺字段报错 / 非字面量报 `E3021`）。

> 顺带修掉一个相关的基础缺口：**状态初值里的负数字面量**（`P(x = -3i16)`）以前没被常量折叠，
> 会被报成「非常量的状态初值」✗；现在认得一元负号了 ✓。

### 决策 4：语言要不要加这三样

三条本轮都实测过，都是 `E1000` 语法错误（**明确报错，不是静默忽略** ✓）。

| 候选 | 现状 | 需要你定 |
| --- | --- | --- |
| 受限 `for` | ✅ **已实现**：`for i in 起点..终点 { }`（整数半开区间，MIR 脱糖成 `while`，两个后端都支持） | — |
| `break` / `continue` | ✅ **已实现**（只能出现在循环体内；`for` + `continue` 会正常执行递增步） | — |
| 复合赋值 `+=` | 没有（`E1000`） | 加不加；若加，溢出档用哪一档（`+` 还是 `+%`） |
| 按位取反 | ✅ **已加 `~`**（仅整数；`not` 保持逻辑非 —— 一个符号一种语义） | — |

### 决策 5：生态与工具

| 项 | 现状 | 需要你定 |
| --- | --- | --- |
| 注册表 / `zl.lock` | ✅ **已实现**（索引 v1、锁、install/frozen/list/remove/照锁冷装）；剩下**版本求解**（一个包多版本范围）、**签名**、**官方托管** | ①是否允许多版本共存；②签名做不做（密钥与轮换）；③官方托管自建还是静态站点 |
| `test { }` 运行 | ✅ **已实现 `zl test`**：宿主档真跑、逐条打印名称、断言失败非零退出、state 在测试之间保留（验收 `cargo test -p zl --test test_runner`，4 条） | — |
| `bind` / `step` 设备替身 | ✅ **已实现（2026-11-02，`FakeCan` 2026-11-07）**：`FakeGpio` / `FakeAnalog` / `FakeUart` / `FakeI2c` / `FakeSpi` / **`FakeCan`** ＋ `step(dt)` 全链路（`FakeCan` 另见 `fake_can` **5 条**）；`crates/zl/tests/fake_devices.rs` **18 条 e2e** 真跑（含 **跨包 `bind`**、I²C 事务/字节/NAK、SPI MOSI/MISO/short、绑定族校验、词法作用域、`assert` 失败非零退出；**真机档不编替身代码** —— `firmware_build_excludes_test_blocks_and_fake_devices`）。**跨包 `bind` 已支持（task-50，2026-11-02）**：`bind board.led1 = FakeGpio()` 已通，`fake_devices.rs` **18 条 e2e**（含跨包 FakeGpio/FakeUart/FakeAnalog、错误用法诊断）。**S7 已收口（task-81，2026-11-07）**：`test` 块**直接读写 `state.x`**（标量/嵌套记录字段/数组元素都行；测试之间共享同一个 `state` 单例）——`crates/zl/tests/test_state.rs` **4 条 e2e** 宿主真跑，`examples/test-double` 已去掉只读访问器；缺字段仍 `E2001`、非 test 的 `bind` 仍 `E2005`（`in_test` 开关没有被放宽）。`FakeCan`/`Can` 种类已于 task-78 落地（`fake_can` **5 条**；真机 E8002 ✗） | ~~`Can` 种类要不要进 spec~~（**已进 spec，task-78**）|
| LSP 引用查找 / 重命名 / 语义高亮 | 回 `MethodNotFound`（不静默） | 引用+重命名可基于现有项目级分析做（中等）；语义高亮与 TextMate 重叠，要不要做 |
| 运行期字符串 `str` | 只在编译期可用（`panic` 消息） | **按设计哲学不做**（见下节）；若你要，请说明日志/内存策略 |
| 记录数组 | `E8002` | 优先级：它与决策 1 共享底层能力 |
| 内置记录 `CanFrame` ＋ `Can.recv()`（task-111/176） | ✅ **已实现**：spec 顶层 `records` → `CanFrame`（`id/ext/rtr/len/data[8]`，运行时构造/应用只读；字面量构造 ⇒ 具名 `E8002`）；`Can.recv() -> CanFrame \| Empty` 共享 FIFO（`recv_into`/`rx_*` 句柄方法同一收件箱）；**`Can.last_error() -> u32`（task-176）**：0=无错/bit0 位错误/bit1 格式/bit2 ACK/bit3 bus-off（语言层稳定位域）+ FakeCan `inject_error`/`inject_busoff` 注入口（方法数 107→110）；宿主真跑 `can_last_error` **3**（0→1→6→8→0；与 `on bus.error` 共快照 state.e==4）；**真机档 Can 仍声明级 E8002（无芯片 CAN 驱动）✗**；**未做 ✗**：真机 CAN 驱动、错误码↔芯片寄存器映射、错误计数器/被动恢复 | **待决策** — 真机 CAN 驱动需芯片事实 |
| 外设句柄作参数的目标 | `E8002` | 若走决策 1 的 A 路线，这句柄参数是否也算在内 |
### 决策 6（新，2026-11-02）：互补 PWM / 死区 —— 要不要给语言加"第二根脚"

**现状**：`Pwm` 只绑一根脚，而 spec 的 `Pwm.config` 里 `complementary: bool` 的定义原文是
「互补输出（**需两个引脚**与死区）」、`dead_time_ns: u32` —— 两边对不上：

- **Xtensa（ESP32-S3）**：LEDC 逐寄存器（TRM **p.1319–1320** `CHn_CONF0`、**p.1320** `CHn_CONF1`、
  **p.1321** `CHn_DUTY`、**p.1322** `TIMERx_CONF`、**p.1316/p.1324** INT）**没有任何 dead-time/延时/相位字段**，
  且**每个 PWM 发生器只有一路 `sig_outn`**（**p.1314 §35.3.3** 原文 + Figure 35.3-1）⇒ **LEDC 做不出硬件互补**；
  波形上可以用第二通道 + `HPOINT` 相位差构造软件死区（主 `HPOINT=0/DUTY=dN−t`、反相
  `HPOINT=dN/DUTY=N−dN−t`），但 **① 第二根脚在语言层无法命名**、② 零死区严格互补需要"高电平窗口跨周期回绕"、
  TRM 未写该行为、③ 死区量化到 1 tick（1 Hz/RES=14 时 1 tick≈61 µs，500 ns 量化成 0）⇒ 本轮**不做**，
  只把 `E8002` 诊断升级为完整证据链（见 `PROGRESS.md §92.3`）。
- **S3 的硬件死区在 MCPWM**（TRM **第 36 章 p.1327**「Configurable dead-time on rising and falling edges；
  each set up independently」），`Pwm` 族走的是 LEDC ⇒ 真互补+死区需要 **MCPWM 后端**（另一个外设族）。
- **C 后端**：`invert` **已在 4 颗芯片落地**（2026-11-02 task-53：`zl_pwm_init_pin_ex` + `stm32f103c8t6`/`cbt6`、
  `ch32v003`、`esp32c3` 的 `[pwm].invert_driver = true`，按 `invert` 置/清 `CCxP` 或 `INV_SEL`）；
  **互补通道/死区仍没有接口与事实**（唯一线索仍是 STM32 `CCER.CCxP`，SVD 10127，未暴露）
  ⇒ `complementary`/`dead_time_ns` 声明级 `E8002`（`PROGRESS.md §92.2`）。
  **`PwmPair` 的 `set_raw(a,b)`/`enable()`/`disable()` 已实现（2026-11-09 task-107）**：双通道 `set_raw`（`GENx_TSTMP_A/B` p.1374-1375；`0 ≤ a < b ≤ PERIOD`、越界 `E4001`/运行期 trap、先求值再写）、disable/enable 复用软件 OST（`FORCE_OST`/`CLR_OST`，与 trip/release 只差语义）、disable/enable 计入 `needs_fault`（Lead 修）；`hz` 仍 pending；trap 码未统一登记/非对称死区未暴露 ✗；证据 228/34；**真板 ✗**。
  **`Pwm` 的 `set_raw`/`enable`/`disable` 已实现（2026-11-08 task-103）**：`set_raw` 常量越界 `E4001`/运行期 trap（AVR `RJMP .`）；`disable()` 后引脚回 **GPIO 物理低**（与 invert 无关）、比较值保留；C 宿主 3 方法+轨迹、C 真机档与 Xtensa 三方法 `E8002`、**AVR 已实现**（`zl-cgen-avr` **164**/`avr_build` **68**/`pwm_gate` **3**）；`hz` 仍 pending（`pendingNotes` 已写）、`PwmPair` 4 项 pending 保留；**真板 ✗**。
- **规格已有姿态**：`docs/05 §3.2` 写「互补输出与死区只有高级定时器（TIM1/TIM8）支持；芯片包 `features`
  不含该能力时请求它 → `E9204`」。

| 路线 | 内容 | 代价 / 风险 |
| --- | --- | --- |
| A | **保持现状**：`complementary`/`dead_time_ns` 在各后端声明级点名（诊断里写清"语言层缺第二脚 + 芯片无死区硬件"） | 零；但 spec 里有参数永远用不了 |
| **B（✅ 定稿 2026-11-02，选它）** | **先加一个独立的 `PwmPair`/`Motor` 族**（一对脚 + 死区显式建模），再按目标后端实现（S3 走 MCPWM；其它芯片有高级定时器才实现，否则点名） | 中：新族进 `spec/stdlib.json` + HIR/MIR + 各后端；不动现有 `Pwm` ⇒ 零回归 |
| C | 给 `Pwm` 加**第二个引脚参数**（`complementary_pin = …`） | 中高：把"可选第二脚"塞进单实例模型，`set(percent)` 语义要重定义（主通道？整对？） |
| D | 只做 **S3 MCPWM 后端**（新族或示例），再决定语言面 | 中：需 MCPWM 章（p.1327 起）寄存器/时钟/引脚事实 + 真板示波器；**没有真板时只能构建级** |

**定稿（2026-11-02）：用户口径是「只允许多功能、实用第一」⇒ 选 B（新增独立 `PwmPair`/`Motor` 族），不选 C。**
理由：C 把"可选第二脚"塞进单实例 `Pwm`，`set(percent)` 的语义（主通道？整对？）要重定义，语义坑多；
B 用**一对脚 + 死区显式建模**的新族表达，零回归且能跨芯片推广。路线与边界：

1. **spec**：`spec/stdlib.json` 新增 `PwmPair`（或 `Motor`）族：一对脚（如 `on (chip.pb1, chip.pb2)` 或两个 `on` 脚）、
   `hz`、`dead_time_ns`、`complementary` 等配置；生成 `zl-spec` 后再进 HIR/MIR（**不动现有 `Pwm`**）。
2. **后端**：**Xtensa 走 MCPWM**（S3 的硬件死区在 TRM **第 36 章 p.1327**「Configurable dead-time on rising and
   falling edges; each set up independently」，不是 LEDC）；其它芯片**有高级定时器（TIM1/TIM8 之类）才实现**，
   没有就在构建期点名（`E8002`/`E9204`，按 `docs/05` §3.2 的口径）。
3. **实现之前**：各后端对 `complementary`/`dead_time_ns` **仍然声明级 `E8002` 点名**（现状不变，已诚实）；
   **LEDC 不做软件互补**（TRM 逐寄存器证明：无 dead-time/相位字段、每个 PWM 发生器只有一路 `sig_outn`；
   软件两通道+HPOINT 可凑波形但 spec 要求两个引脚而 `Pwm` 只绑一根，且零死区需跨周期窗口回绕、TRM 未写该行为 ⇒ 不做）。
4. **登记**：这条的待办登记在 `docs/22` T4 行（按 B 路线），实现前不把任何后端写成"支持互补"。

**已落地：多对/多模块（task-56 一对 → task-60 多对，最多 6 对）**：**新 `PwmPair` 族**（`spec/stdlib.json` 的
`kinds[]`，`pins == 2`；`crates/zl-spec` 生成 `StdKind.pins`）＋ **Xtensa MCPWM 实现**（`crates/zl-cgen-xtensa` 的
`McpwmFacts`/`emit_mcpwm_init`）：
- **双引脚写法**：`on (chip.gpio4, chip.gpio5)`（元组，**推荐**）与 `on chip.gpio4 { pin_b = chip.gpio5 }` **等价**、
  产物**逐字节相同**（`crates/zl/tests/pair_syntax.rs` 3 条 e2e：三份产物哈希相同；两种同时写 ⇒ `E2001`、
  单脚种类写元组 ⇒ `E2001`、元组缺第二根 ⇒ `E1000`、双引脚缺第二根 ⇒ `E2001`）。权威语法见 `spec/syntax.md` §7.2。
- **资源上限**：每对占一个 operator，**MCPWM0 前 3 对 / MCPWM1 后 3 对 ⇒ 最多 6 对**（TRM p.1329 §36.3、p.408/p.409）；
  **第 7 对 ⇒ `E8002`** 资源上限点名。
- **timer 共享**：同一模块内 `hz` 相同 ⇒ 共享 timer（`TIMERx_CFG0` 只写一次）；不同 `hz` 各用新 timer；
  同一 timer 上的多对必然同频。`McpwmFacts::for_module(0|1)` 参数化模块事实（MCPWM0 `0x6001_E000`、
  MCPWM1 `0x6002_C000`、时钟/复位 bit18/bit21 p.831/p.833、GPIO 矩阵信号基址 **160/166** p.489）。
- **语义**：`set(percent)` = **主输出高电平占比**；互补 = 反相扣死区；中间档 `TSTMP_B = round(p·N/100)+RED`
  （TEZ 影子更新）；0/100% 用 `GENx_FORCE` 恒定电平；「占空比 + 2×死区」超周期 ⇒ 编译期 `E8002` / 运行期停机（不夹取）。
- **代码/测试**：`crates/zl-hir`/`zl-mir` 的 `pair_pins`/`Program::periph_pin_b`；e2e
  `crates/zl/tests/xtensa_build.rs::pwm_pair_mcpwm_lowers_into_a_buildable_image`（15 个 MCPWM 寄存器偏移/两脚矩阵/
  MOVI 160/161 + 5 个失败用例；**另有 2 对/4 对真构建断言 + 7 对 `E8002`**）；示例 `examples/pwm-pair-s3`（659 B / 65 条指令，一对）与 **`examples/pwm-pair-multi-s3`**（**三对**：GPIO4/5、6/7 同 20 kHz 共享 timer0、GPIO8/9 1 kHz 独立 timer1；1305 B / 139 条指令）。
  证据计数：`zl-cgen-xtensa` **244 条** ＋ `xtensa_build` **41 条**。
- **未实现（只做 TRM 取证 + 登记"spec 需要先定什么"，**不许写成已支持**）**：**Fault 中断只设计未实现 ✗**（Fault 其余已落地：软件急停 task-80、真实故障源 task-85、CBC task-87）、**timer 同步/相位已落地（task-95：`sync_group`/`phase_ticks`、master `SYNCO_SEL=TEZ`、slave `SYNCI_EN|PHASE<<4`+`TIMER_SYNCI_CFG.SYNCISEL`，p.1366/§36.3.2.4 p.1338；不配置零写、既有产物不变）**、
  **Capture 已落地（task-98 新族 `PwmCapture`：`pins=1`、`edge` 1/2/3、`prescale` 1..=256、`timer` 0/1/2、`read_ticks()`/`status()`；`CAP_TIMER_CFG` 0x00E8/`CAP_CHx_CFG`/`CAP_CHx_REG`/`CAP_STATUS` p.1401–1404、信号 166/167/168、175/176/177 p.489）、`read_and_clear()`/中断/`CAP_SYNC_SW`/外部 SYNC 未做 ✗**（`timer_phase`/`invert`/`trigger` 已由 task-119 落地）、**外部 sync 输入/`PHASE_DIRECTION`/up-down 未做 ✗**、**运行期改频率/死区**；`set_raw`/`hz`/`enable`/`disable` 仍 spec `pending`。
  C/AVR/8051 对新族**声明级 `E8002` 点名**（`crates/zl-cgen` 的 `"PwmPair"` 分支）；`Pwm` 族的
  `complementary`/`dead_time_ns` **仍点名**（本批不改 `Pwm`——这正是当初不选 C 的理由：语义会污染单通道 `Pwm`）。
  **真板未验证 ✗**（`PWM_clk = 160 MHz` 是 TRM 推论；需双通道示波器量 20 kHz/500 ns 死区/端点）。

证据链：`PROGRESS.md §92.2/§92.3`（C 后端声明级点名 + Xtensa LEDC 逐寄存器结论/五条证据链 + tick 量化参考）、
`docs/23` §7.3（LEDC 多通道/invert 现状、MCPWM 章号）。**真板未验证 ✗**（要等 MCPWM 后端 + 示波器）。


## 按设计哲学明确不做（跳过）

这些不是「还没做」，而是**按设计边界不做** —— 矩阵里的归属就是 `按设计哲学不做`，
写清原则以免后人以为是漏项：

| 项 | 为什么不做（哪条原则） |
| --- | --- |
| 通用指针 / 引用 / 动态内存 | **能静态发现的绝不留给运行期**：裸机没有栈保护、没有 MMU，指针与动态内存正是把编译期问题推到上电之后的入口。真要做 DMA，只加**外设窗口类型**（受能力系统约束），不放开通用的指针/引用 |
| 运行期字符串 `str` | 同上：运行期字符串要么要堆、要么要动态长度协议。裸机上「编译期消息 + 定长缓冲」已经够用，边界写清即可 |
| `not` 对整数变逐位取反 | **一个符号一种语义**：`not` 现在是 bool 逻辑非；让它对整数变逐位取反会造成「同名两义」，正是这类语言最容易出错的地方。要按位取反就加 `~` |

## 相关

- [能力矩阵](/reference/capabilities)（每条 ⛔ 都带可执行断言）
- [社区包标准 §1.1 硬件访问目前能写在哪](/packages/standard)（决策 1 的直接后果）
- [社区包标准 §3.2 索引注册表](/packages/standard)（决策 5 已完成的那部分）
- [后端与覆盖范围](/toolchain/backends)（决策 2）
- [性能基线](/toolchain/performance)（决策 2 里「内部质量提升」的数字）
