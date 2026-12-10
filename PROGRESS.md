# zhul（Zhul）进度总账

> ⚠️ **本文件有并发写者**（2026-10-23 发现：另一会话在 2026-10-28 追加了 §17/§18/§19）✗ ⇒ 追加内容前**先读一遍现有节号**，避免撞号。
>
> **唯一入口**：本文件合并了 `docs/22`（32 条路线图）、`docs/23 §7`（下一步实施清单）、`docs/21 §8`（TODO）、
> `docs/25`（会话交接）与本仓库代码里所有 `TODO(P0)` 的内容。
> 最后更新：**2026-12-10**。仓库：`/Users/zhouqiyu/Documents/InteElectron/zhul`（**已建立 git 基线** ✓，`v0.3.0`；145 个官方包 / 66 个可编译 / 1,483 个社区包；7 条 Python 门禁全绿）。
> **A 组 7 项全部完成（2026-10-28）**：① `delay_us`（§17）✅；② SWD 主机示例（§19）✅；③ Y7 文档复核（§25）✅；④ H9 逐字节回显（§26）✅；⑤ §7.3 Xtensa MIR 下译（七批，§27/§28/§31–§34/§35）✅；⑥ H3 8051 下译（§29）✅；⑦ §7.4 S3 启动/镜像（§30）✅。**真板未验证 ✗**（没有 GD32VF103 第二块板 / 没有 ESP32-S3 / 没有 S3 与 8051 真板运行）与**本项之外另立**的余项见各节。

> **B 组继续（不需要真机）**：**S3 分区表产物 ✅**（`partitions.bin`，与 IDF `gen_esp32part.py` 逐字节相同，§36）；
> 后续：二级引导产物、Xtensa 窗口 ABI / 外设 / 数组 / `every`、`zl-sim`、AVR H4 等。

---

## 0 环境与工具（实测）

| 项 | 值 |
| --- | --- |
| Python | `/Users/zhouqiyu/.dsh/dsh-runtimes/dsh-primary-runtime/dependencies/python/bin/python3` |
| clang | `/opt/homebrew/opt/llvm/bin/clang`（有 riscv32 / avr 后端）|
| **本机没有** | sdcc ✗ ／ avr-gcc ✗ ／ avrdude ✗ ／ ST-Link ✗ |
| macOS 注意 | **没有 `timeout` 命令** ✗（别在脚本里用）|
| 子代理 | **很不稳** ✗（多次启动即失败）⇒ 大改用主 agent 自己做，或每批只给 2 条任务 |
| 文档站 | `cd docs-site && bunx vitepress dev --host 0.0.0.0 --port 5199` |

---

## 1 已完成（真板实测 ✓✓）

| 芯片 | 架构 | 代码生成 | 烧写器 | 真板状态 |
| --- | --- | --- | --- | --- |
| **ATmega328P（UNO）** | AVR | **全自研 `zl-cgen-avr`** | **全自研 STK500** | **整机通**：D13 灯闪 ✓ `UNO-ALIVE` 周期 0.9983 s ✓ echo 100/100 零丢字节 ✓ |
| **GD32VF103** | RISC-V | 自有 | **全自研 AN3155** | **整机通**：`TICK:n` 每秒 ✓ **按 RESET 冷启动也跑** ✓（`ZL_CHIP_BOOT_ALIAS` 修复）|
| **STM32F103（bluepill）** | Cortex-M3 | 自有 HAL | 自研 AN3155 ＋ ST-Link | 整机通：PC13 闪 ✓ **DHT11 实测 `T=24.0 H=66.7`** ✓ ESP-01S AT 探活 ✓ |
| **STC8H8K64U** | 8051 | **全自研 `zl-cgen-8051`** | **全自研 USB-ISP（HID）** | **烧写 8/8 步 ✓ `verifiedOnHardware=true`**；LED（P3.4 低电平点亮）常亮 ✓ |
| **ESP32-C3** | RISC-V(IDF) | IDF 栈 | 自研 ESP ROM | 已验：`C3-ALIVE` 每秒一行 ✓（剩 `Wifi.scan` ✗）|
| **ESP32-C6** | RISC-V(IDF) | IDF 栈 | 自研 ESP ROM | 已验：`C6-ALIVE` ✓ |

**其中 AVR / GD32VF103 / STC8H8K64U 三颗的【编译器后端 ＋ 烧写器】完全自研** ✓（不依赖 clang 对应后端、不依赖 avr-gcc/sdcc/avrdude/STC-ISP ✓）。

---

## 2 已完成（不需要硬件的部分 ✓）

### 2.1 文档
- `docs/19` 真板矩阵**整篇重写**（11 块板，逐格只记实测 ✓）
- `docs/21` **文档核对报告**（40 条：缺 13 / 错 9 / 过时 10 / 缺章节 8 ✓）
- `docs/22` **路线图**（32 条，**第一档 6 条全部清空** ✓）
- `docs/23` **大工程设计**（D3/D5/L4/L6 ＋ M1–M5 里程碑 ＋ **§7 下一步实施清单** ✓）
- `docs/25` 会话交接 ✓；`docs/24`？无 ✓；`docs/README` 文档地图已补 21/22/23/25 ✓

### 2.2 工具链
- `stc/mcs51` target 包建成并注册 ✓；`zl build --target stc/mcs51` 现在**点名报 `E8003`**（不再误导成 `E8001` riscv32 ✗）
- **T3 真 bug 修好** ✓：`tools/backend-compare.py` 的模型漏了 `sum_for(64)` ⇒ 差 **6048**（= 3×63×64/2）⇒ `expected` 41526→47574 ＝ `zl_result` ⇒ **`model.agree=true`** ✓（后端是对的 ✓ 模型是错的 ✓）
- `BUILTIN_PROBES` **11 → 13** ✓（`stc-isp` / `esp32c6-serial` 现可在 `zl probe list` 看到 ✓）
- **X1 测试隔离** ✓：18 个测试文件改到各自 `target/zl-e2e/<测试名>`，并发两遍 **27 个产物 SHA-256 逐条相同** ✓；并拆出一个**隐性跨测试依赖** ✓
- **T1 板级 `[clock]`** ✓：支持 PREDV0 ＋ 分数倍频 ⇒ **GD32F103 108 MHz** 能表达（生成 C 与 `zl_gd32_pll_cfg(8e6,108e6)` 逐项一致 ✓；8 个板级包其余 7 个新旧完全一致 ✓）
- **H10** `Uart.rx_dropped()/tx_dropped()` ✓（零足迹：不用的程序里符号 0 命中 ✓）
- **H4（AVR 算术）** `-`/`*` ✓；**`/` `%` 点名不支持** ✓（理由：无 AVR 模拟器 ⇒ 无法断言语义 ✗ 不许假实现）

### 2.3 SWD（D3 的协议层）
- 三份 Arm 规范入库 ✓：`ADIv5（IHI0031）` ／ `ADIv6（IHI0074F）` ／ `Armv7-M ARM（DDI0403E）`，全部带 SHA-256
- `crates/zl-swd` ✓：`line_reset` / `jtag_to_swd(0xE79E)` / 8bit 请求（Start/APnDP/RnW/A[2:3]/Parity/Stop/Park）/ `data_bits` / `Ack` 三态 / `SwdPins` trait / **`read_dpidr`** / `MockPins` ⇒ **15 测试** ✓
- 硬件选型已定 ✓：**GD32VF103 做 SWD 主机，bluepill 做目标**（PA0→PA14、PA1→PA13、共地 ✓ 3.3V 直连 ✗ 不用 UNO 因 5V ✗）

### 2.4 Xtensa LX7 线
**资料 9 份全部入库**（每份 SHA-256 ＋ 用途 ＋ 页码）✓：
```
packages/chip/espressif/esp32s3/vendor/
  ESP32-S3-TRM.pdf                    15,215,232 B  （内存映射 p.403/405，外设 p.408）
  ESP32-S3-Datasheet.pdf               1,098,115 B  （LX7/240MHz/45GPIO p.1/3/4，引脚 p.16-17）
  ESP32-S3-WROOM-1-Datasheet.pdf       1,280,501 B  （N16R8 = 16MB Flash + 8MB PSRAM，p.3）
  ESP32-S3-DevKitC-1-schematic.pdf       410,526 B  （RGB LED=GPIO48 / BOOT=GPIO0 / RESET=EN / 自动复位，p.2）
  ESP32-S3-Image-Format.md                 4,964 B  （esptool 官方文档抓取）
  esptool-targets-esp32s3.py              13,996 B  （IMAGE_CHIP_ID=9 ✓ / IROM+DROM 窗口 / UF2_FAMILY_ID）
packages/target/espressif/xtensa-lx7/vendor/
  Xtensa-ISA.pdf                         280,423 B  （27 页：寄存器 / window ABI / 指令格式 / 指令表）
  Xtensa-LX-Handbook-2004.pdf          2,641,721 B  （MUL16/MUL32/MAC16 语义；**无操作码** ✗）
  xtensa-isa-doc/                       LaTeX 源    （CoreInstructions 等 7 个指令表文件）
```

**两个包过门禁** ✓：
- `packages/chip/espressif/esp32s3/`（内存映射 ＋ 外设基址 ＋ 6 个引脚，全部带页码 ✓）
- `packages/board/espressif/esp32s3_n16r8/`（16MB/8MB、40MHz、LED/BOOT/RESET/自动复位，全部带页码 ✓）

**编码器** ✓：`crates/zl-cgen-xtensa/src/isa.rs` — **46 条指令**（每条带 `.tex`/手册行号 ＋ 位模式注释），**86 条测试全绿** ✓
覆盖：算术 ✓ 位运算 ✓ 移位＋`SAR` 设置 ✓ 32/16/8 位访存 ✓ 条件分支 ✓ 条件移动 ✓ `CALL0`/`RET`/`ENTRY`/`RETW` ✓ `L32R` ✓ 同步指令 ✓

**下译地基** ✓：`crates/zl-cgen-xtensa/src/lower.rs` — `XtensaTarget` / `materialize_u32/i32`（MOVI vs 字面池）/ **`LiteralPool`（`L32R` 字偏移推导）** / **`Assembler`（RRI8 / BRI12 / CALL0 三种跳转回填）** / `unsupported()` 出口

---

## 3 ✅ 原 P0 三个空壳 crate 已全部实现最小可用版本（2026-12-09/10）

| crate | 位置 | 作用 | 当前状态（实测） |
| --- | --- | --- | --- |
| **`zl-sim`** | `crates/zl-sim/src/lib.rs` | MIR 确定性解释器、`zl sim run --stats`、虚拟时间推进、双引擎对拍 | **已实现 ✓**：5 条单测 + 10 组 C 后端逐行对拍（`backend_compare_smoke`）+ AVR `/` `%` 双引擎对拍（`sim_div_rem_compare`）全绿 |
| **`zl-lsp`** | `crates/zl-lsp/src/lib.rs` | 语言服务器（诊断/补全/悬停/跳转/大纲/格式化/引用/重命名/语义高亮） | **已实现 ✓**：15 条单测与协议/stdio 端到端全绿；格式化器亦已接入 `zl fmt [--check\|--stdout]` |
| **`zl-hw`** | `crates/zl-hw/src/lib.rs` | 硬件声明解析、确定性网表 IR、基础 ERC（`H1001`/`H1002`/`H1004`/`H1040`/`H1090`）、交接物导出 | **已实现 ✓**：`zl hw check [--json]` / `zl hw export --out <dir>` 与 `hw_cli` 集成测试全绿 |

---

## 4 未完成（不需要硬件，按建议顺序 ✓）

> ✅ = 本轮（2026-10-28）已完成，逐条证据在 §17（**做完一个标记一个**）。

| # | 项 | 落点 | 体量 |
| --- | --- | --- | --- |
| **4.0** | **实现 `zl-sim`**（P0 解锁器；先做能跑 `bench-kernel` 与 `--stats` 的最小版）| `crates/zl-sim/` | **1–2 周** |
| **4.1** ✅ | ZL 的微秒忙等（**`busy_wait_us`，语言层早已有**）在今天有前端的每个目标上端到端可用：GD32VF103 芯片包补 `zl_delay_us`／`zl_chip_us_now` ✓、AVR 后端出延时循环 ✓（8051 归 4.6）| `packages/chip/gigadevice/gd32vf103cbt6/` / `crates/zl-cgen-avr/` / `docs/23 §7.1` | **1–2 天**（实际 ~1 天）|
| **4.2** ✅ | `examples/swd-master-gd32vf103`（纯 ZL 的 bit-bang SWD 主机；**生成 C 在宿主上真跑**，与 `zl_swd::read_dpidr` 的动作序列逐条对拍）。前置：GD32VF103 补开漏输出（`zl_gpio_init_pin_od`）✓ | `examples/swd-master-gd32vf103/` ＋ `packages/chip/gigadevice/gd32vf103cbt6/` | **1 天**（实际 ~1 天）|
| **4.3** ✅ | **Y7**：`docs/16` 与 `docs/18` 逐条复核 —— 查出 **1 处事实错误＋2 处过期**，已改；`docs/18` 的四条待办 3 条其实早已完成（补记）、第 2 条本轮补进芯片包 `drivers.h` | `docs/16`、`docs/18`、`packages/chip/st/stm32f103c8t6/drivers.h` | 几小时 |
| **4.4** ✅ | **H9**：GD32VF103 逐字节回显 —— 运行期 128 B RX 环 ＋ USART0 RX 中断 ＋ 示例改逐字节 ＋ 宿主语义夹具 8 条 ＋ 产物断言 3 条。**真板验收未做 ✗**（没有第二块板）| `crates/zl-rt/runtime/zl_rt_bare.c`、`zl_rt.h`、GD32VF103 芯片包、`examples/uart-echo/gd32/` | 2–3 天 |
| **4.5** ✅ | **7.3 Xtensa MIR 下译** —— **完成（2026-10-28，七批；真板未验证 ✗）**：整数/比较/控制流/CALL0/字面池/Intel HEX；GPIO 输出输入；接进 `zl build`；UART0 TX；运行期移位+越界 `ILL` trap；软件乘；软件除/模（除零 trap）。证据 = **112 条 crate 测试** ＋ **7 条端到端** ＋ 独立解码器宿主解释器 ＋ 与 esptool 4.7.0 `elf2image` **逐字节相同**（§27/§28/§31–§35）。**本项之外另立**：窗口 ABI、SPI/I²C/ADC、数组/记录、`every`/中断、UART 读、`state` 非零初值 | `crates/zl-cgen-xtensa/src/mir_lower.rs` | **2–4 周**（已完成）|
| **4.6** ✅ | **H3**：`stc/mcs51` 的 **ZL→8051 IR lowering** —— `zl-cgen-8051/src/lower.rs`（MIR→8051 IR）＋ `zl build --target stc/mcs51` 分流（出 `app.hex`/`app.bin`/`app.lst`）；支持 u8/u16 变量与加减、常量移位、六种比较、`if`/`while`/`loop`、`Gpio.Output`（high/low/set/toggle）、`Uart.write`（UART1）、`every`（16 位重装内的周期）；证据 = crate **29 条测试** ＋ **5 条端到端测试** ＋ 示例产物逐字节核对（§29）。**真板未验证 ✗**（这份产物没烧过；USB-ISP 链路验过的是手写 blink8051）| `crates/zl-cgen-8051/src/lower.rs`（新）＋ `crates/zl/src/main.rs` | **2–4 周**（本轮完成约 1/2）|
| **4.7** ✅ | **7.4 S3 启动/运行期 ＋ 镜像头** —— **完成（2026-10-28；分区表 2026-10-29 补齐；真板未验证 ✗）**：启动垫片（设栈顶 → 清 `state` → `call0 main` → 自旋）＋ `app.espimage.bin`（头 24 B ＋ 段表 ＋ 校验和 ＋ SHA-256，`chip_id=9`，数值全来自芯片包 `[image.esp_app]`）＋ **与 esptool 4.7.0 `elf2image` 逐字节相同**（`tools/xtensa-elf2image-compare.py`；端到端测试在无 esptool 环境跳过）；证据 = 解释器跑整张镜像（state 清零/栈顶/GPIO 写轨迹）＋ 独立解析镜像 ＋ 对拍（§30）。**本项之外另立**：二级引导/分区表产物、非零初值 `state` 的 `.data` 拷贝 | `crates/zl-cgen-xtensa/src/mir_lower.rs` ＋ `crates/zl/src/main.rs` ＋ `tools/xtensa-elf2image-compare.py` | **2–4 周**（本轮完成）|
| **4.8** | **H4**：AVR 补 SPI/I²C/ADC（语义验证要等 `zl-sim` 或真板）| `zl-cgen-avr` ＋ 芯片包 | 1–2 周 |
| **4.9** | **D5**：RISC-V Debug Module（ESP32-C3 JTAG；设计已写 `docs/23 §2`）| `crates/zl-swd` 扩展 | 3–5 周 |
| **4.10** | **L4** 自研 bootloader ／ **L6** 全自主烧录器（设计已写 `docs/23 §3/§4`）| 新 crate | 3–4 周 ／ D3-D5 后 1–2 周 |
| **4.11** | `zl-lsp` ／ `zl-hw`（P0 表里另两个）| 各自目录 | 各 1–3 周 |

---

## 5 未完成（需要硬件，**按用户决定：延后** ✗）

| 项 | 缺什么 |
| --- | --- |
| **D1 / D2**：`probe-rs` 的 `halt/run/step/regs/bp` ＋ GDB 真连 | **ST-Link** ✗ |
| **H2**：GD32F103C8T6 首次上板 ＋ Adc/Pwm/Spi/I2c 驱动 | **ST-Link** ✗ |
| **H5**：CH32V003（冷启动别名宏未加 ＋ 需要能烧的 WCH-LinkE）| WCH-LinkE ≥2.7 ✗ |
| **H6**：RP2040 / RP2350（拖 UF2）| **能传数据的 USB 线** ✗ |
| **H7**：CH592F（进 BootLoader/握手/烧写/读回）| USB-TTL 或 WCH-Link ✗ |
| **H1 / H8**：其它 ESP32-C3 板 ＋ `sipeed/longan_nano` | 无实物 ✗ |
| **7.5**：D3-M1 真机（GD32VF103 PA0→bluepill PA14、PA1→PA13、共地）| 板子在公司 ✗ |

---

## 6 本会话新发现、还没收口 ✗

| # | 内容 | 现状 |
| --- | --- | --- |
| 1 | **STC8H8K64U 的新 UART 固件**（显式 `P_SW1=00H` ＋ P3.1 推挽 ＋ 打印移出 ISR，**988 B**）| 代码 ✓ 但**没再烧真板** ✗（真机延后）|
| 2 | **ESP8266 ROM sync 收到的是回声**（应答像我们请求去掉前 5 字节，缺 `01` 前缀）| 已修 **SLIP 帧间共享分隔符** bug ✓ 症状仍在 ✗ ⇒ 下一步：跑 `python3 .tooling/esptool/esptool.py --port /dev/cu.usbserial-310 chip_id` **做对照** ⇒ 分清是代码还是硬件 ✓ |
| 3 | **`MUL16/MUL32` 的操作码** | 9 份资料都**没有** ✗（只有语义 ✗）⇒ 需 Tensilica Instruction Reference ✗；**SWD 主机不需要乘法** ✓ 不阻塞 |
| 4 | `docs-site/reference/capabilities.md` | 要跑全量 `check-capability-matrix.py` 才刷新 ✗（约 1 小时）|

---

## 7 包内 8 个 `TODO(出处)`（缺资料，按铁律不猜 ✗）

```
chip/espressif/esp32s3: UART2 基址要核（TRM p.408 只摘到 UART0/1）
chip/espressif/esp32s3: 完整 GPIO 矩阵要 TRM IO_MUX 第 5 章 ＋ 原理图
chip/espressif/esp8266: 中断/异常向量表、GPIO_PINn 位域、启动模式原文、VECBASE
chip/stc/stc8h8k64u: registers.h 的生成（若将来要给 C 后端）
board/espressif/esp32s3_n16r8: 完整排针引脚表
```

## 8 `docs/21 §8` 仍开的 3 条

```
T2  UNO 周期 0.9983 vs 0.9984 的口径（未决；采用可追溯的 0.9984 ✓）
T3  GD32VF103 冷启动没有原始十六进制时间线（只记到出现 ZL-ALIVE）
T6  docs/16 与 docs/18 未逐条复核（= docs/22 的 Y7）
```
（T1/T4/T5 已收口 ✓）

## 9 已登记、决定不做 ✓

```
Y1  docs/17 有两个 `## 7`（改号会打断全仓库交叉引用 ✗）
Y2  docs/15 的 S 段缺号与 S25 乱序（同上 ✗）
```

---

## 10 门禁（一条命令块，期望值都写了）

```bash
cd /Users/zhouqiyu/Documents/InteElectron/zhul
PY=/Users/zhouqiyu/.dsh/dsh-runtimes/dsh-primary-runtime/dependencies/python/bin/python3
$PY tools/check-packages.py --quiet          # 133 结构 / 65 编译（2026-10-28 起；新增 swd-master 示例）
$PY tools/check-assertions.py                # 0 弱断言
$PY tools/check-docs.py docs                 # 全部通过
$PY tools/gen-docs-site.py --check           # 与源码一致
$PY tools/check-stdlib-methods.py            # 当前数字（H10 落地后已 >124）
cargo test -p zl-cgen-xtensa                 # 86 passed
cargo clippy --workspace --all-targets -- -D warnings   # 0
cargo test --workspace                       # 最近一次：1175 passed / 0 failed / 3 ignored（150 二进制）
```

## 11 铁律（违反过就会退步 ✓）

1. **没有出处不写**：芯片/板级每个字段都要**页码或 URL ＋ SHA-256**；找不到就标 `TODO(出处)` 或**不写** ✗（MUL 的操作码至今没找到 ⇒ 不写 ✓）。
2. **不许假实现**：无法验证语义的能力**编译期点名**（`E8002`）；不许"看起来对"地写一个 ✗（AVR 的 `/` `%` 因此点名不支持 ✓）。
3. **零行为变化要逐字节对拍**：用 `dist/` 旧二进制或 `/tmp/bk*` 备份对比；"改了没影响"不算证据 ✗。
4. **没真板就写"未验证"** ✗：不许假装烧过/看见灯。
5. 表格里**不许裸 `|`**；Python 脚本里只用「」；`release-check.py` 属收尾轮。

## 12 事故复盘（避免重犯）

- **正则批量删"重复"函数**时 `count=1` 删到了**原有定义** ⇒ 5 个基线函数丢失 ✗（从 `/tmp/bk_isa.rs` 恢复 ✓）⇒ **批量删除前先确认匹配位置**。
- 手算位段出错 3 次（`SSAI` 的 `sh[4]`／`ENTRY` 的 `imm12` 位段／`L32R` 字面地址公式）⇒ **都是测试抓出来的** ⇒ 加指令时**先写位模式断言** ✓。
- `chip.toml` 的 **`target` 字段在 `zl.toml` 的 `[package]` 里** ✗（不是 `chip.toml`）；芯片包**至少要有一个 `[pin.*]`** ✗（否则 `E9145`）。
- `zl-cgen-8051`/`zl-cgen-xtensa` 有些函数返回 `Result` ✗（`movi`/`bnez`/`call0`）⇒ 调用处要 `.expect()`。

---

## 13 下一步（推荐顺序，全部不需要真机 ✓）

```
① zl-sim 最小版（1–2 周）—— 解锁语义验证，后面所有“能不能对”的问题都靠它
② ✅ delay_us（§17）→ ✅ SWD 主机示例（§19）→ ✅ Y7 文档复核（§25）→ ✅ H9 逐字节回显（§26）→ ✅ H3 8051 下译（§29）→ **A 组已全部完成；下一步是 B 组（不阻塞验收的增强项）：窗口 ABI / SPI/I²C/ADC / 数组 / `every`，以及 §7.5 的真机（用户已延后）**
③ ✅ Y7 文档复核（§25）→ ✅ H9 GD32VF103 回显（§26；真板未验证 ✗）
④ Xtensa MIR 下译（2–4 周，最大）→ H3 的 8051 lowering（2–4 周）→ S3 启动/镜像（2–4 周）
⑤ 之后才是 D5 / L4 / L6 / zl-lsp / zl-hw
真机（第 5 节）按用户决定延后 ✗
```

---

## 14 代码级「未实现」（2026-10-23 二次扫描发现，逐条带文件:行）

这些不是"没找到资料"，而是**代码里明确写着"未实现"** ✗ —— 属于真正的功能缺口 ✓。

| # | 缺口 | 落点 | 影响 | 估时 |
| --- | --- | --- | --- | --- |
| **14.1** | **真机读回（`--readback`）未实现** ✗ | `crates/zl/src/probe.rs:76`、`:297`、`:314` | 现在"读回校验"是**用文件替换**的诚实做法 ✓；真机读回路径没有 ⇒ 烧写验证只能靠写应答/独立重读 | 1–2 周（每个后端都要实现 read）|
| **14.2** | **按范围擦除（`erase --addr/--len`）未实现** ✗ | `crates/zl/src/probe.rs:2119` | 给范围会点名 `E9320` ⇒ 只能整片擦 ✗ | 3–5 天 |
| **14.3** | **8051 后端只做 u8/u16，`u32` 未实现** ✗ | `crates/zl-cgen-8051/src/emit.rs:53`、`:971` | 8051 上 `u32` 变量/十进制转换都不支持（要求用户改成 u16）| 1 周（多字加减/移位/十进制转换）|
| **14.4** | **`zl pkg install` 的注册表/版本依赖/git 依赖未实现** ✗ | `crates/zl-pkg/src/standard.rs:608`、`:616`、`:618`、`crates/zl-pkg/src/lib.rs:33` | 只能装本地目录/压缩包 ✗；`registry::resolve_from` 已有部分 ✓ | 1–2 周 |
| **14.5** | **`fwsign` 只支持 HMAC-SHA256** ✗ | `crates/zl-pkg/src/fwsign.rs:241` | 其它签名算法点名"尚未实现"✗ | 按需 |
| **14.6** | `zl-cgen-8051` 是**骨架**：只覆盖最小 IR（GPIO/`every`/`console.write`/u8·u16）| `crates/zl-cgen-8051/src/` | 与 `PROGRESS.md §4.6`（ZL→8051 lowering）是同一件事的两面 | 见 §4.6 |
| **14.7** | `zl-cgen-xtensa` 的 **MIR 下译**只有地基（target/常量物化/字面池/汇编器/回填），**没有任何 `Stmt`/`Expr` 映射** ✗ | `crates/zl-cgen-xtensa/src/lower.rs` | 见 `PROGRESS.md §4.5` | 见 §4.5 |

### 14.8 `docs/15` 里仍然开着的（S65–S70 段，逐条筛过）

| 段 | 仍然开着的条目 | 归到哪 |
| --- | --- | --- |
| S66.7 | **SDCC 下复合字面量能不能过**（尤其 `__code` 数组实参）未验证 | 属 STC/8051 走 SDCC 的**备选路线**；我们自己出机器码 ⇒ **不再需要** ✓（可标"不做"）|
| S67.9 | 已被 **S67.10 取代**（冷启动已通 ✓）⇒ 只剩：**HXTAL 是否真起振**（`zl_chip_clock_source()` 没读回）、**CLIC 中断硅上送达**未验证 | 需真板 ✗ 与"读回寄存器"能力 ⇒ 依赖 §14.1 |
| S68.6 | USB-ISP 的 **TCC/独占**是否会挡（macOS 权限）未验证 | 需真机 ✗（当前 8/8 步成功过 ⇒ 实际没挡 ✓）|
| S69.7 | `OPTIONS 0x04` **不发**（设计决定 ✓ 不写选项字节）| 不做 ✓ |
| 全局 | `docs/15` 里共 **194 处**「未做/未验证/TODO」标记 —— 是**历史总账** ✓ 大部分已被后续段取代（如 S67.9→S67.10）⇒ **要逐段筛"是否仍开"约需半天** ✗ 本轮只筛了 S65–S70 ✓ | 待做（半天）|

### 14.9 `docs/21 §8` 里已收口但原文没更新的（属于文档滞后 ✗）

```
T1  capabilities.json 的 detail 滞后 —— 已在 docs/22 T2 里修了 5 处 ✓，但 docs/21 §8 原文仍写着"建议下一轮专门做"✗（历史报告 ✓ 可不改）
T4  mpu6050 包索引 —— 核实**不是问题** ✓（spec/capabilities.json:2916 已登记）⇒ 原文滞后 ✗
T5  STM32F4 七颗 nm -u —— 已实测：实际只有 **3 颗**，三颗 undefined=0 ✓ ⇒ 原文"七颗"错 ✗
```

### 14.10 还没扫过的（下一步"继续找"的地方）

```
⬜ docs/15 的 S1–S64 段（194 处标记的绝大部分在这里；要逐段判"是否仍开"）
⬜ docs/16、docs/17、docs/18 与代码现状的逐条复核（Y7 只排了 16/18）
⬜ spec/*.json 里 status=partial/planned 的条目（哪些其实已经做了 / 哪些是死的）
⬜ examples/ 里是否有"能编译但没真板验证"的（docs/19 已列大部分 ✓）
⬜ tools/ 下每个脚本的已知限制（如 check-capability-matrix 要跑 1 小时）
⬜ .tooling/ 里 vendored 的第三方件是否有过期/未用的（如 esptool 版本）
```

---

## 15 `spec/capabilities.json` 自己承认的 **20 条 partial**（2026-10-23 二次扫描）

> 这是**能力矩阵内部**的诚实标记（`status` 字段里带 `partial` / `no` / `decided`）✓ —— 比我们的待办清单更权威。

| id | 名称 | status | detail（截断）|
| --- | --- | --- | --- |
| tool.pkg-registry | 依赖版本求解 / 包签名 / 官方托 | {tool: partial} | 已实现：`zl_deps/`、全局目录、索引注册表（本地目录 / `file://` 已验证，` |
| lang.panic | `panic "消息"`（显式停机） | {clang: yes, zl: partial} | 宿主档 `zl_panic("…")` 打消息并非零退出；自研后端**跳陷阱但不输出消息**（它 |
| lang.array-return | 数组作函数返回值 | {impl: partial, abi: decided} | 还没有数组返回的 ABI；后端点名缺什么（曾经生成不存在的 `zl_array` 类型，报的是  |
| lex.float-literal | 浮点字面量与 `f32` | {clang: partial, zl: no} | `1.5` 是浮点字面量，按 `f32` 处理（**不是**被截断成 `1.0f`）。**断言强 |
| pkg.registry-http | 注册表来源：`https://`（走 | {tool: partial} | 与本地来源同一段代码，只是取索引时用 `curl`；**本环境无法离线验证**（需要网络与 cu |
| lang.test-bind | 语言级测试替身：`bind` / ` | {tool: partial} | `bind <外设> = Fake…(…)`：把外设绑定换成测试替身，只在 `test` 块里有 |
| tool.flash | 烧写到开发板：`zl flash`  | {tool: partial} | 把真机档产物写进芯片，并做调试类动作（复位 / 停住 / 读寄存器 / 读写内存 / 断点 /  |
| tool.probe-native | 自研本机探针后端：`backend  | {tool: partial} | `packages/probe/zhul/probe-rs` + `crates/zl-p |
| tool.probe-serial-an3155 | 自研串口引导后端：`backend  | {tool: partial} | **第一段完全由我们自己实现的烧录协议**（不经 `stm32flash` / `esptool |
| tool.probe-wch-isp | WCH 的 ISP 串口下载：`zl | {tool: partial} | `backend = "serial-bootloader"` + **新协议取值** `pro |
| tool.probe-wch-isp-ch32v003 | WCH ISP 的第二颗型号：CH3 | {tool: partial} | 同一套 `zhul/wch-isp` 后端（`backend = "serial-boot |
| tool.probe-gd32vf103-usart | GD32VF103 的串口引导：`z | {tool: partial} | `backend = "serial-bootloader"` + `protocol = "a |
| tool.probe-uf2-rp-targets | UF2 的命令面：`zl flash | {tool: partial} | UF2 走**同一套命令面与同一份 `Report`**（`spec/probes.md` §1 |
| tool.firmware-sign | 固件签名与防降级：`zl build | {tool: partial} | 产物旁产 `<产物>.manifest.json` + `<产物>.sig`：清单含 `sche |
| tool.probe-debug-gdb | GDB 联动：`zl probe d | {tool: partial} | 把**我们的真机档 ELF**（`zl build … --target <真机档>` 的 `a |
| pkg.example-dht11-at-wifi | 真板示例：DHT11（PB12）→  | {clang: yes, zl: no, tool: partial | `examples/dht11-at-wifi`：**唯一目标**是把 DHT11 的温湿度经  |
| pkg.example-gd32vf103-gpio-sweep | 真板示例：GD32VF103CBT6 | {clang: yes, zl: no, tool: partial | `examples/gd32vf103-gpio-sweep`：这块 GD32VF103CBT6 |
| pkg.example-blink-gd32f103c8t6 | 真机示例：GD32F103C8T6（ | {clang: yes, zl: no, tool: partial | `examples/blink-gd32f103c8t6`：PA5 每秒翻转 + USART0（ |

**分类看这 20 条**：
- **`tool.pkg-registry` / `pkg.registry-http` / `lang.test-bind`** ⇒ 与 **§14.4（`zl pkg install` 注册表未实现）** 是同一件事 ✓
- **`tool.flash` / `tool.probe-native` / `tool.probe-serial-an3155` / `tool.probe-wch-isp`** ⇒ 与 **§14.1（真机读回未实现）** 及真板未验证相关 ✓
- **`lang.panic`（`zl` 侧 partial）** ⇒ `zl` 后端的 panic 路径没接完 ✗
- **`lex.float-literal`（`zl` 侧 no）** ⇒ **浮点字面量在 `zl` 后端完全不支持** ✗
- **`lang.array-return`（`impl: partial`，`abi: decided`）** ⇒ 数组返回**设计已定、实现没完** ✗

### 15.1 还有一处**没扫到底**的地方（留给下一次"继续找"）

```
⬜ spec/capabilities.json 的 clang=113 / zl=109 / tool=63 三个字段的**逐条对比**
   （哪些 clang=yes 而 zl=no ⇒ 这些就是「zl 后端还没做到」的清单；本轮只看了 status 里的 partial）
⬜ 同上的 `verify` 字段（哪些条目"真板已验证" vs "只有宿主断言"）
⬜ examples/ 里哪些示例从来没进过 docs/19 的矩阵
```

---

## 16 `clang=yes` 而 `zl=no/partial` 的 **48 条**（2026-10-23 三次扫描）

> 这是**「zl 后端还没做到」的权威清单** ✓ —— 由 `spec/capabilities.json` 的 `status` 字段自己给出，
> 比任何待办列表都准 ✓。**这 48 条就是 `zl` 后端（不走 clang 的那条路）的差距** ✗。

| id | 名称 | zl 侧 | detail（截断）|
| --- | --- | --- | --- |
| periph.binding | 外设声明与引脚绑定（经板级包） | zl=no | 引脚名来自板级包，能力来自芯片包；这条同时验证了**路径依赖与传递依赖**解析 |
| periph.capability | 引脚能力不符：编译期报 E9010 | zl=no | 把 `Gpio.Output` 绑到只有输入能力的引脚（`board.btn1` = PA0 |
| periph.config-unknown | 外设配置参数拼错：报 E9210 | zl=no | 参数全集见标准库参考；取值非法报 E9211 |
| periph.native-backend | 外设访问在 zl 后端：明确报 E800 | zl=no | zl 后端当前只覆盖纯计算 + 状态；不静默生成错码，而是点名缺什么 |
| periph.handle-param | 外设句柄作函数参数 | zl=no | `fn drive(dev: Gpio.Output, enabled: bool) { d |
| periph.event | 外设事件 `on <句柄>.<事件>` | zl=no | 事件挂在周期任务里等待外设状态变化，可带参数（`max = 80` 行缓冲上限）与超时；事件 |
| lang.panic | `panic "消息"`（显式停机） | zl=partial | 宿主档 `zl_panic("…")` 打消息并非零退出；自研后端**跳陷阱但不输出消息** |
| lang.test-block | `test "…" { }` 块的**运 | zl=no | `test "…" { }` 块的运行：宿主档（clang 路径）已可用；自研 zl 后端跑 |
| lex.string-literal | 字符串字面量（`str`） | zl=no | 字面量就是 `str`（不可变 UTF-8 字节序列 + 显式长度，无 NUL）：clang |
| periph.event-kinds | 事件的种类（Gpio `edge` /  | zl=no | 闭集来自 spec/stdlib.json，每种都能在宿主档与**真机档**构建 |
| lang.dbg-print | 目标侧调试打印：`dbg.println | zl=no | `periph dbg: Dbg on <已声明的 Uart 句柄>`（**显式绑定，不隐式 |
| periph.gpio-input-read | 输入引脚：is_high()/is_lo | zl=no | 真 bug（docs/15 S28）：is_high/is_low 的 C 映射是 zl_g |
| periph.uart-riscv | 两颗 RISC-V 芯片的 UART 驱 | zl=no | 以前这两颗芯片**只有数字 GPIO**：绑 UART 会在链接期报缺符号（不静默，但用户用 |
| periph.interrupt-chain | 中断链：登记 → 中断控制器使能 → 分 | zl=no | 三处真缺口（都会让编译链接门禁全绿、中断就是不来）：①cgen 发的中断号是**声明序**、 |
| periph.i2c-spi-adc-esp32c3 | ESP32-C3 的 I²C / SPI | zl=no | 修前这四路是「缺来源、不写半个实现」：绑 `I2c`/`Spi`/`Adc` 在**链接期* |
| periph.i2c-spi-adc-rp | RP2040 / RP2350 的 I² | zl=no | 修前两块 RP 芯片只有 GPIO 与毫秒节拍：绑 `I2c`/`Spi`/`Adc` 在链 |
| periph.pwm-ledc-esp32c3 | ESP32-C3 的 LEDC/PWM  | zl=no | 以前 C3 只有数字 GPIO 与 UART0，绑 `Pwm` 会在链接期报缺符号（点名，不 |
| pkg.driver-esp8266-at | 驱动包：ESP8266EX（UART + | zl=no | 元器件驱动包 `espressif/esp8266ex`（UART + AT 指令），走本仓 |
| pkg.driver-ds3231 | 驱动包：DS3231（I²C RTC）： | zl=no | 元器件驱动包 `maxim/ds3231`（I²C，7 位地址 0x68）。器件事实逐条来自 |
| pkg.driver-mpu6050 | 驱动包：MPU-6050（I²C 六轴  | zl=no | 元器件驱动包 `invensense/mpu6050`（I²C，0x68/0x69 由 AD |
| pkg.driver-bme280 | 驱动包：BME280（I²C 温湿压）： | zl=no | 元器件驱动包 `bosch/bme280`（I²C 0x76/0x77，芯片 ID 0xD0 |
| pkg.driver-ssd1306 | 驱动包：SSD1306（I²C OLED | zl=no | 驱动包 `solomon/ssd1306`（I²C OLED 128×64）。本轮把 5×7 |
| pkg.driver-w25q64 | 驱动包：W25Q64JV（SPI NOR | zl=no | 元器件驱动包 `winbond/w25q64`（SPI Mode 0/3，MSB first |
| pkg.driver-ds18b20 | 驱动包：DS18B20（1-Wire）： | zl=no | 驱动包 `maxim/ds18b20`（1-Wire）。本轮把**位时序**补上了（语言层这 |
| lang.busy-wait-us | `busy_wait_us(n)`：阻塞 | zl=no | `busy_wait_us(n: u32)`（`spec/stdlib.json` 的内建函 |
| lang.us-time | `us_now()` / `us_sin | zl=no | DHT11/22、HC-SR04、旋转编码器的共同前置：它们要**测**微秒脉宽，不是只「等 |
| lang.const-array | `pub const` 定长数组（字库/ | zl=no | `pub const FONT: u8[475] = [0x7Cu8, …]`：顶层常量的值 |
| periph.gpio-open-drain | 开漏输出：`Gpio.OpenDrain | zl=no | 修前 **配置被接受但芯片驱动仍推挽**：`Gpio.Output(open_drain = |
| periph.i2c-spi-adc-pwm-ch32v003 | CH32V003 的 I²C1 / SP | zl=no | 这颗芯片以前只有 GPIO + UART（绑 I²C/SPI/ADC/PWM 会在链接期报缺 |
| pkg.driver-sg90 | 驱动包：SG90（PWM 舵机）：角度↔ | zl=no | `zhul/sg90`：脉宽行程 **500–2400 µs** 与中位 **1500 |
| pkg.driver-ws2812 | 驱动包：WS2812B（800 kHz  | zl=no | `zhul/ws2812`：位时序 **T0H 0.4 / T0L 0.85 / T1 |
| pkg.driver-dht | 驱动包：奥松 DHT11 / DHT22 | zl=no | `aosong/dht`（`kind = "driver"`）：**一个包管两个型号**（` |
| pkg.driver-hc-sr04 | 驱动包：HC-SR04 超声波测距：触发 | zl=no | `elecfreaks/hc_sr04`（`kind = "driver"`）：**触发 → |
| pkg.driver-rotary-encoder | 驱动包：EC11 类旋转编码器：A/B  | zl=no | `alps/rotary_encoder`（`kind = "driver"`）：**EC1 |
| pkg.nmea | 协议库：NMEA 0183（帧/校验和/ | zl=no | `zhul/nmea`（`kind = "lib"`，纯解析、不碰硬件 ⇒ **宿主上 |
| pkg.driver-gps | 驱动包：GNSS 模块（u-blox N | zl=no | `zhul/gps`（`kind = "driver"`，共用于**两家**厂商 ⇒  |
| pkg.sx127x | 协议库：Semtech SX1276/7 | zl=no | `zhul/sx127x`（`kind = "lib"`，纯计算、不碰硬件 ⇒ 宿主上 |
| pkg.driver-sx1278 | 驱动包：Semtech SX1278（安 | zl=no | `zhul/sx1278`（`kind = "driver"`）：初始化（复位 100 |
| pkg.nxp-mfrc522 | 协议库：NXP MFRC522 的寄存器 | zl=no | `nxp/mfrc522`（`kind = "lib"`，纯计算、不碰硬件 ⇒ 宿主上完全可 |
| pkg.driver-mfrc522 | 驱动包：NXP MFRC522（RC52 | zl=no | `zhul/mfrc522`（`kind = "driver"`）：协议事实全部复用  |
| pkg.example-dht11-at-wifi | 真板示例：DHT11（PB12）→ ST | zl=no | `examples/dht11-at-wifi`：**唯一目标**是把 DHT11 的温湿度 |
| lang.str | 字符串 `str`：UTF-8 字节序列 | zl=no | `str` 是不可变 UTF-8 字节序列 + 显式长度（无 NUL）；字面量/常量的 `+ |
| lang.str-runtime-concat-rejected | 运行时字符串拼接：点名拒绝并指向 `Bu | zl=no | `++` 的操作数只要有一侧是运行期值（局部变量/形参/`Buf.as_str()`）就报  |
| lang.buf | 固定缓冲 `Buf`：无分配、写入有界、 | zl=no | `Buf` = 128 字节数据区 + `u16` 长度；`write_str`/`writ |
| pkg.example-gd32vf103-gpio-sweep | 真板示例：GD32VF103CBT6 的 | zl=no | `examples/gd32vf103-gpio-sweep`：这块 GD32VF103CB |
| periph.uart-gd32vf103 | GD32VF103CBT6 的 USAR | zl=no | 修前 `chip.pa9` 只有 `Gpio.Output` / `Gpio.Input`： |
| pkg.example-blink-gd32f103c8t6 | 真机示例：GD32F103C8T6（Co | zl=no | `examples/blink-gd32f103c8t6`：PA5 每秒翻转 + USART |

**按类别归纳**（从上面 48 条里读出来的模式）：
- **`periph.*`（外设声明/引脚绑定/能力校验/事件）** ⇒ **最多的一类** ✗：`zl` 后端不支持**外设与引脚绑定**（`examples/` 里凡是带 `periph` 的示例都只能走 clang ✓）
- **`lang.*`（panic / test 绑定 / 数组返回…）** ⇒ 语言级能力在 `zl` 侧不完整 ✗
- **`lex.float-literal`** ⇒ **浮点字面量在 `zl` 后端完全不支持** ✗
- **`target.*` / `tool.*`** ⇒ 目标与工具面（注册表、真机读回等）✗

### 16.1 `verify` 字段的性质（很重要 ✗）

`spec/capabilities.json` 的 `verify` 字段分布：
```
112 × {"kind":"cargo","args":["test","-p","zl…"]}   ← 【宿主侧 cargo 测试】✓ 绝大多数
 12 × {"kind":"build","backend":"clang"}            ← 只证明能编 ✓
  3 × {"kind":"build","backend":"zl"}               ← 只证明 zl 后端能编 ✓
  2 × {"kind":"build","backend":"zl","expect":"E8002"}  ← 证明"正确地点名不支持" ✓
  2 × {"kind":"run-zl"}                              ← 用 zl 解释器跑 ✓
  其余：check / E4002 等 ✓
```
⇒ **结论** ✗：能力矩阵的"验证"**几乎全是宿主测试** ✓，**不是真板实测** ✗。
真板的证据只在 `docs/19`（11 块板逐格）✓ ⇒ 两个体系要**对照看** ✓：矩阵说"支持"+ `docs/19` 说"真板到哪一步" ✓ 才完整 ✓。

### 16.2 `docs/19` 与 `capabilities.json` 的**口径差** ✗

```
capabilities.json：183 条能力 × (clang / zl / tool) 三列 × status
docs/19         ：11 块板 × 8 个环节（编译/烧写/读回/启动可视化/GPIO/UART/外设/无线）
⇒ 两者【没有交叉索引】✗：从能力条目跳不到"哪块板验过它" ✗
⇒ 下一步值得做：给 capabilities.json 的条目加 `board_verified: ["uno", …]` 或在 docs/19 加"验证了哪些能力 id" ✗
```

---

## 17 本轮进展（2026-10-28）：`docs/23 §7.1` 微秒延时 —— ✅ 已完成

> 口径先说清：**语言层没有新加一个 `delay_us` 名字** —— `spec/stdlib.json` 里早就有
> `busy_wait_us(u32) -> ()`（2026-10-18 落地，宿主假时钟 ＋ 芯片包 `zl_delay_us` 转发 ＋
> 缺实现时 C 编译期 `#error` 点名）。`docs/23 §7.1` 的 8 个落点里 **1–5、8 早已完成**，
> 清单写于 10-23 时没回头核对 ⇒ 是**过期**的。真正的缺口只有两个后端 ＋ 一颗芯片包。
> 再加一个 `delay_us` 名字会让「同一事实写两处」，所以不做。

### 17.1 GD32VF103CBT6：补 `zl_delay_us` ＋ `zl_chip_us_now` ✓

- **落点**：`packages/chip/gigadevice/gd32vf103cbt6/registers.c`（实现）、`drivers.h`（契约）、
  `crates/zl/tests/fixtures/hal_gd32vf103_fake.c`（宿主夹具）、`crates/zl/tests/hal_gd32vf103.rs`（断言数 34 → 43）
- **时间轴**：核内 SysTimer 的 64 位 `MTIMER@0xD1000000`，计数频率 = 核心时钟 / 4
  （厂商 `n200_timer.h` 的 `TIMER_FREQ`；出处本来就在包 SOURCE §5）。
- `zl_delay_us(n)`：**纯忙等**（不用 `every`/调度器 ⇒ 上界可控）；按 ≤1 ms 分块
  （`1000 × 27` 不会溢出 u32）；块内按 **32 位无符号回绕**比较差值；第一次调用先
  **自检计数器真的在走**（不走就点名停机，不返回"等过了"的假结果）。
- `zl_chip_us_now()`：读 64 位再除以 **编译期常量** `TICKS_PER_US`（本机 clang 实测编成
  `srli`/`or`，**不拉 `__udivdi3`**）⇒ µs 按 u32 回绕，正是 `us_since()` 的语义。
- **编译期硬约束**：`sysclk_hz / 4` 必须是 1 MHz 的整数倍，否则 `#error` 点名（不悄悄偏掉）。
- **宿主夹具**把 `MTIME` 换成"每读一次前进 N 个计数"的假读数（`#ifndef` 接缝，与 STM32F1
  的 `ZL_DWT_CYCCNT` 同一做法），于是忙等循环在开发机上**真跑**、还能断"至少等够多少计数"。

证据（可复跑）：

```
cargo test -p zl --test hal_gd32vf103      → 5 passed
  夹具 SUMMARY pass=43 fail=0，其中判别性的几条：
  PASS delay/SysTimer 不计数 ⇒ 点名停机
  PASS delay/1000us 至少 2000 个计数（2 MHz 计数频率）
  PASS delay/2500us 分块后至少 5000 个计数
  PASS us_now/5000 计数 = 2500 µs
  PASS us_now/跨 u32 回绕的 us_since 差 = 2 µs     ← 只读低 32 位的实现必红
  PASS delay/us_now 同一条时间轴：等 1000 µs 后差 >= 1000
```

端到端（临时探针，跑完即删）：一个用 `us_now`/`busy_wait_us`/`us_since` 的 GD32VF103 程序
`zl build --release --target zhul/rv32imac` 成功；`llvm-nm -u` **未定义符号 0 个**；
符号表有 `zl_delay_us` / `zl_chip_us_now`。

### 17.2 AVR 自研后端：`busy_wait_us` 出延时循环 ✓

- **落点**：`crates/zl-cgen-avr/src/lib.rs`（`AvrDelayPlan` / `avr_delay_plan` /
  `avr_delay_plan_cycles` / `Cg::emit_delay_us` / `Asm::brne` ＋ `Fixup::Rel7`）、
  `crates/zl/tests/avr_build.rs`（端到端用例）
- **做法**：**纯忙等**（不碰 Timer0、不开中断、不用调度器）。周期数在**编译期**算
  `ceil(F_CPU·n/1e6)`：单层 `LDI r24/r25 → SBIW r24,1 → BRNE`（`4k+1` 周期），
  超 262 141 周期转**双层**（外层 `r26:r27`）。单层**超出量 ≤3 周期**。
- 实参必须是**编译期常量**（AVR 没有 32 位乘除运行时）；非常量 ／ 缺 F_CPU ／ 超量程
  一律 `E8002` **点名**，不猜不糊。`n = 0` 一条指令都不发。
- 周期数出典：AVR Instruction Set Manual §4 指令汇总表（仓库内
  `packages/chip/microchip/atmega328p/vendor/AVR-Instruction-Set-Manual.pdf`）——
  `LDI` 1 周期（p.19）、`SBIW` 2（p.17）、`BRNE` 1/2（p.19）。

证据（可复跑）：

```
cargo test -p zl-cgen-avr     → 47 passed（本轮新增 7 条）
  delay_plan_never_waits_short              4 种 F_CPU × 16 个 µs 值：周期模型**永不短于**请求
  delay_plan_switches_to_two_levels_only_when_needed
  delay_plan_refuses_zero_and_overflow
  brne_backpatch_writes_k_into_bits_9_to_3  ← 位段：k 在 bits 9..3、**s(Z) 位不许被覆盖**
  busy_wait_us_lowers_to_a_delay_loop
  busy_wait_us_zero_emits_nothing
  delay_refuses_runtime_arg_and_missing_f_cpu
  gpio_high_and_low_use_the_language_method_names

cargo test -p zl --test avr_build  → 5 passed（新增 1 条）
  avr_busy_wait_us_emits_a_delay_loop
  → UNO 夹具（两次 `busy_wait_us(500_000u32)`）出 326 B HEX；产物含
    `SBIW r24,1`(0x9701)、`BRNE` k=−2(0xF7F1)、外层 `SBIW r26,1`(0x9711)，
    以及 `led.high()`→`SBI 0x05,5`、`led.low()`→`CBI 0x05,5`。
```

**零行为变化（逐字节对拍，真做了）**：先把改动前的 `zl` 二进制留在
`/tmp/zl-baseline-noavrdelay`，用它构建 `blink-uno` 存下 `app.hex`；改完再用新 `zl`
构建同一示例：

```
MD5 (/tmp/blink-uno-baseline.hex)                        = f26748b1f5396df5ae91b8db2bee5988
MD5 (target/zl-build/avr-release-blink-uno-main/app.hex) = f26748b1f5396df5ae91b8db2bee5988
⇒ app.hex 逐字节相同 ✓
```

### 17.3 顺带修的 AVR 后端真缺陷：`Gpio` 方法名对不上 ✗→✓

后端 match 的是 `set_high` / `set_low`，而**语言层方法名**是 `set`/`high`/`low`/`toggle`
（`spec/stdlib.json` 的 `Gpio` 方法表）⇒ 那两条是**死代码**，任何 `led.high()` 都掉进
`E8002`。`blink-uno` 只用 `toggle()`（那条一直是好的），所以这个洞没被现有示例暴露。
现在 `high`/`low` 真的发 `SBI`/`CBI`，由 `gpio_high_and_low_use_the_language_method_names`
与 AVR 端到端用例两条测试盯住。

### 17.4 8051 的延时：**结构性前置是 4.6（H3）**，不是拖延

`crates/zl-cgen-8051` 吃的是它**自己的 IR**（`crate::ir`），而 **ZL → 8051 IR 的 lowering
（H3）根本还没做** ⇒ 今天连一条 `busy_wait_us(...)` 都写不进 8051 的程序，"8051 后端的
延时"没有可被调用的入口。因此把"8051 延时"并入 **4.6 H3 的验收**（届时与其它语句一起
下译、一起按 STC8H 手册的指令周期表核），不单列成 7.1 的尾巴。

### 17.5 本轮的未验证 ✗（如实登记）

- **真板上的实际延时精度/波形**：没有逻辑分析仪，也没有第二路独立时基 ⇒ GD32VF103 与
  AVR 两条延时的"硅上等了多久"都**没有实测数据**。宿主断言只证明"计数/周期账不少于
  请求值"与"换算与独立算出的真值一致"。
- **GD32VF103 的 SysTimer 是否真按核心时钟/4 计数**：出典是厂商 `n200_timer.h` 与 Zephyr
  dtsi（两条独立来源），但没有本机示波器核对。
- AVR 的 `busy_wait_us` **运行期实参不支持**（`E8002` 点名）—— 有意的能力边界。

### 17.6 本轮门禁（全绿，可复跑）

```
$PY tools/check-packages.py --quiet   → 132 结构 / 65 编译 ✓
$PY tools/check-assertions.py         → 96 文件、1465 条测试函数、无弱断言 ✓（本轮 1463 → 1465）
$PY tools/check-docs.py docs          → 28 份文档 / 443 表 / 374 围栏，全部通过 ✓
$PY tools/check-stdlib-methods.py     → 143 项断言通过 ✓
cargo test -p zl-cgen-avr             → 47 passed ✓
cargo test -p zl --test hal_gd32vf103 → 5 passed ✓
cargo test -p zl --test avr_build     → 5 passed ✓
```

**下一步**：§4 的 **4.2 `examples/swd-master-gd32vf103`**（纯 ZL bit-bang SWD 主机，
用 `zl-swd` 的 `MockPins` 离线对拍位序列）—— 它的前提（GD32VF103 的 `busy_wait_us`）本轮已落地 ✓。

---

## 18 下一项（4.2 / `docs/23 §7.2`）的前置发现：**GD32VF103 缺开漏输出** ✗

> **2026-10-28 已解决 ✓**：本包已补 `zl_gpio_init_pin_od`（CTL=01 开漏 + MD=10 2 MHz ⇒ 4 位 `0x6`，UM Rev1.5 §7.5.1 p.112-113），`[pin.*].caps` 也按 §7.1 p.101 全部补了 `Gpio.OpenDrain`。下面这段保留为当时的判断记录；实际落地与验收见 **§19**。

`examples/swd-master-gd32vf103` 要 bit-bang SWD：**SWDIO（PA1）必须能双向** ——
主机写 1 时**放开**总线（否则与目标抢线），读 ACK/数据时由目标驱动，主机读回。

今天语言层能表达"读回"（`is_high()` 在任一 `Gpio` 路径上都可解析，`spec/stdlib.json`），
但**电气上不成立**：`Gpio.Output` 是**推挽**，主机写 1 时目标拉低就是抢线（短路），
所以必须走 `Gpio.OpenDrain`（写 1 = 释放，靠外部上拉；写 0 = 拉低）。

实测（2026-10-28）：

```
哪些芯片包 drivers.h 里声明了 zl_gpio_init_pin_od（cgen 用它判断"这颗芯片支不支持开漏"）：
  YES packages/chip/gigadevice/gd32f103c8t6/
  YES packages/chip/st/stm32f103c8t6/
  YES packages/chip/st/stm32f103cbt6/
  GD32VF103CBT6 —— **没有** ✗
```

⇒ 在 GD32VF103 上写 `periph sdi: Gpio.OpenDrain on chip.pa1` 会被 C 后端**编译期点名**
（`#error` 说缺 `zl_gpio_init_pin_od`，这是正确行为，不是 bug）。所以 4.2 的**第一步**是：

| 步 | 内容 | 落点 | 出处要求 |
| --- | --- | --- | --- |
| a | GD32VF103 芯片包**补开漏输出**（`gpio_init_pin_od`：`CTL` 的 `MD`/`CTL` 位段 = 输出速度 + **开漏**）＋ 读回（`ISTAT`）| `packages/chip/gigadevice/gd32vf103cbt6/registers.c` / `drivers.h` | 必须是 User Manual 的 §7.5（GPIO）**页码** ＋ 位段；拿不到就不写 ✗ |
| b | 宿主夹具断言：开漏配置写出的 4 位、`istat` 读回路径、开漏写 1 不改变电平 | `crates/zl/tests/fixtures/hal_gd32vf103_fake.c` | 同 STM32F1 的 `gpio_open_drain.rs` 那条先例 |
| c | `examples/swd-master-gd32vf103`（纯 ZL：56 拍 line reset → `0xA5` 请求 → turnaround → 3 bit ACK → 32 bit ＋ parity → 串口打印 DPIDR）| `examples/` | — |
| d | **离线对拍**：`zl-swd` 的 `MockPins` 位序列 ↔ 示例在同一位序下产生的位序列（同一条 `read_dpidr` 流程）| `crates/zl/tests/` | 这是 `docs/23 §7.2` 给的验收判据 |

**"离线对拍"怎么落地（先想清楚，别写成假对拍）**：ZL 侧不调 `zl-swd`（那是 Rust 库）。
可行的两条路，二选一并在实现时写清理由：
1. 把示例里**同一份位序表**（line reset 拍数、请求字节、ACK 期望、数据 LSB-first）用
   `const` 常量声明，测试用 `zl-swd` 独立算出同样的表，逐项比对**源码里的常量**（弱一些，但可断言）；
2. 让 `zl-sim` 跑该程序、记录 GPIO 写序列，再与 `MockPins` 的 `swclk_log`/`swdio_out_log`
   逐位比对（强得多；依赖 `zl-sim` 的 GPIO 观测能力，需先确认它记不记 `zl_gpio_set`）。

**未验证**：真机（板子在公司 ✗，`docs/23 §7.5`）—— 7.2 这条本来就把真机验收列为"延后"。

---

## 19 本轮进展（续）：`docs/23 §7.2` `examples/swd-master-gd32vf103` —— ✅ 已完成

> 只写可复核的事实：落点、判据、复跑命令、**未验证**。

### 19.1 前置：GD32VF103 补开漏输出 ＋ 读回 ✓

SWDIO 是**双向线**：主机必须能"释放总线"（写 1 = 高阻+外部上拉），否则推挽输出高遇到
目标拉低就是抢线。所以第一件事是让这颗芯片支持 `Gpio.OpenDrain`：

| 落点 | 内容 | 出处 |
| --- | --- | --- |
| `packages/chip/gigadevice/gd32vf103cbt6/registers.c` | `zl_gpio_init_pin_od`：4 位 = **`0x6`**（`CTL=01` 开漏 + `MD=10` 2 MHz）| UM Rev1.5 **§7.5.1 印刷 p.112-113** |
| 同上 | 读回走 `zl_gpio_read_pin` → **`GPIOx_ISTAT`**（开漏释线后读到的是**线上真实电平**，不是 OCTL 锁存值）| UM **§7.5.3 p.114**（原实现已经是 ISTAT ✓）|
| `packages/chip/gigadevice/gd32vf103cbt6/chip.toml` | 28 个引脚的 `caps` 全补 `Gpio.OpenDrain`（**每根 GPIO 都能开漏**，不是某几根的特例）| UM **§7.1 p.101** |
| `drivers.h` | 声明 `zl_gpio_init_pin_od`（cgen 按"头文件里有没有这个名字"判断芯片支不支持开漏；没有就 `#error` 点名）| — |
| `SOURCE` | 新增 **§4.1**：把上面每条页码、4 位编码表、以及"本机重新下载 UM 后 SHA-256 与原先引用一致"都记下来 | — |
| `crates/zl/tests/fixtures/hal_gd32vf103_fake.c` | 8 条新断言（4 位 = `0x6`、邻居不动、APB2EN、BOP 置/清位、**读回走 ISTAT 而非 OCTL**、只读请求的那一根）| 夹具 **43 → 51** 条 |

复跑：`cargo test -p zl --test hal_gd32vf103` → 5 passed（夹具 `SUMMARY pass=51 fail=0`）。

**零行为变化（逐字节对拍，真做了）**：`caps` 只是编译期**许可**（HIR 用它判"这根脚能不能这么用"），
不进代码生成。为证明这点，把 `caps` 临时回退后重建 `examples/gd32vf103-hello`：

```
cmp /tmp/hello-with-caps.c   …/rv32imac-release-gd32vf103-hello-main/main.c  ⇒ 逐字节相同 ✓
cmp /tmp/hello-with-caps.bin …/rv32imac-release-gd32vf103-hello-main/app.bin ⇒ 逐字节相同 ✓
```

（另外还留了一条旁证：与 2026-10-20 的缓存产物比，生成 C 只差一行 `zl_tick_ms` → `zl_now_tick`
—— 那是**上一个会话**的节拍修复，与本轮的 `caps` 无关。）

### 19.2 示例：`examples/swd-master-gd32vf103`（纯 ZL）✓

- **文件**：`main.zl`（位时序 + 串口打印）、`zl.toml`、`README.md`（接线/判读表/位时序/未验证）。
- **引脚**：PA0 = SWCLK（`Gpio.Output`）、PA1 = SWDIO（**`Gpio.OpenDrain`**）、PA9 = USART0_TX。
- **流程**（与 `zl-swd` 的 `read_dpidr` **逐拍同构**）：
  line reset 56 拍 → 8 bit 请求 `0xA5`（读 DPIDR@0x0）→ turnaround → 3 bit ACK →
  turnaround → 32 bit 数据 + 1 bit 偶校验 → 串口打印 `DPIDR=0x…  P=…`。
- **半时钟 = `busy_wait_us(1)`** ⇒ SWCLK ≈ 500 kHz（纯忙等，上界可控）。
- **产物**：rv32imac ELF 8092 字节，**未定义符号 0 个**，符号表有
  `zl_gpio_init_pin_od` / `zl_gpio_read_pin` / `zl_delay_us`。

### 19.3 验收：**位序列逐条对拍**（不是"编译过就算"）✓

`crates/zl/tests/swd_master_gd32vf103.rs` 三条测试，`cargo test -p zl --test swd_master_gd32vf103`：

```
test example_constants_match_the_protocol_crate ... ok
test target_image_uses_open_drain_and_microsecond_delay ... ok
test bit_sequence_matches_the_zl_swd_reference ... ok       ← §7.2 的验收判据
```

第 2 条是重头：把**同一份生成 C 在宿主上真跑**（夹具 `swd_gd32vf103_host_fake.c`：假芯片驱动
记录每一次 SWCLK/SWDIO、假目标按队列回 36 个 bit），再与 `zl_swd::read_dpidr`（参考实现，
用同一套 `SwdPins` 原语）的**动作序列逐条比对**。实测输出：

```
OD_INIT=1  PP_INIT=1  DELAYS=204  TARGET_CONSUMED=36/36
UART_HEX = "SWD-MASTER\r\nDPIDR=0x6BA02477 P=1\r\n"
轨迹：与参考实现**完全一致**（CLK 边沿位置/值、RELEASE/DRIVE_LOW、每个采样点）
```

- `DELAYS=204` 是"拍了多少下半时钟"的账：112(line reset) + 16(8 bit 请求) + 2 + 6(ACK)
  + 2 + 64(32 bit) + 2(parity) = 204 —— 与参考流程一一对应。
- **一处归一（已在测试里写明）**：参考侧 `swdio_out(true)`（推挽驱动高）与 `swdio_in()`
  都归一成"释放"（开漏不能主动拉高，电气语义一致）。**没有**归一的是每一次 SWCLK 边沿与
  每一个采样点的位置/值 —— 那正是 SWD 位时序的全部内容。
- 第 1 条钉产物形状（零未定义符号、`zl_pin_od[]` 只有 SWDIO 是 1、读回走 `zl_gpio_read_pin`）；
  第 3 条钉**协议常量**（示例手写的 `0xA5` / `56` / `1` 必须与 `zl_swd` 独立算的一致）。

### 19.4 门禁（本轮收尾，全绿）

```
$PY tools/check-packages.py --quiet   → **133** 结构 / 65 编译 ✓（新增示例包；原 132）
$PY tools/check-assertions.py         → 97 文件、1485 条测试函数、无弱断言 ✓
$PY tools/check-docs.py docs          → 全部通过 ✓
$PY tools/gen-docs-site.py --check    → 与 spec/源码一致 ✓（新增示例的 guide 页已重生成）
$PY tools/check-stdlib-methods.py     → 143 项断言通过 ✓
cargo test -p zl --test swd_master_gd32vf103 → 3 passed ✓
cargo test -p zl --test hal_gd32vf103        → 5 passed ✓（夹具 51/51）
cargo test -p zl --test gpio_open_drain      → 4 passed ✓
cargo clippy --workspace --all-targets -- -D warnings → 0 ✓
```

### 19.5 未验证（如实登记）✗

- **真板**：SWDIO 的外部上拉、500 kHz 下目标的采样余量、"目标真的回 DPIDR" —— 本机没有
  第二块板 / 逻辑分析仪（`docs/23 §7.5` 延后）。**示例的串口输出一次都没在真板上出现过。**
- **JTAG→SWD 切换序列（`0xE79E`）没做**：只在目标还停在 JTAG 状态时需要；与 `zl-swd` 的
  `read_dpidr` 现状一致，留给 M2。
- 只有 **读** 事务（DPIDR）；**写**事务 / AP 访问 / halt / 断点 —— M2..M5。

**下一步**：§4 的 **4.3 Y7**（`docs/16` 与 `docs/18` 逐条复核，几小时）。


---

## 20 `docs/15` 的 S1–S64 扫描结果（2026-10-23 四次扫描；原编号 17 与并发写者撞号，改 20）

- **带未完成标记的小节：64 个** ✗ —— 但**绝大多数是历史记录**（已收口 ✓，如 S7「已收口」、S19b「已收口」）⇒ 不能当活待办看 ✓。
- **这轮扫出的「活的、不需要真机」的只有一条** ✓：

### 17.1 **S27 Wokwi 在线仿真验收** ✗（**不需要真机** ✓ 但**需要人点一下** ✔）

```
要做什么：把「zhul产出的镜像能不能在【真芯片行为】下跑起来」第一次交给外部仿真器（Wokwi）验证。
已交付（代码/配置都在 ✓）：
  wokwi/stm32f103c8-bluepill/   （wokwi.toml + diagram.json + build.sh + 现成固件 + fw/PROVENANCE.txt ✓）
  wokwi/esp32c3-devkitm-1/      （如实登记「镜像格式不兼容」✗ 不做空壳 ✓）
  examples/wokwi-bluepill/main.zl ✓
  cargo test -p zl --test wokwi_handoff ⇒ 4 条 ✓（固件形状 / 引脚名与官方一致 / SHA-256 对账 / 示例能构建）
  wokwi-cli 0.28.1 lint diagram.json ⇒ ✓ No issues found ✓
差什么：**人在 Wokwi for VS Code 里点一次** ✗（F1 → Select Config File → wokwi.toml → Start Simulator）
验收判据（见到才算过）：PC13 板载 LED 1 Hz 翻转 ＋ PB12 外接 LED 2 Hz 翻转 ＋ 串口每 1000 ms 一行 t=<ms> p=<行号>
  任何一条不成立 ⇒ 记「未通过」并把失败症状写回 S27
⚠️ 为什么值得做：这是**唯一能证实**「SysTick 真按期、HSE→PLL 真锁到 72 MHz、USART1 真按 BRR=625 发得出」的办法 ✗
   现在这些都只是**静态推断** ✗
⇒ 归属：**不需要硬件、但需要一个 Wokwi 账号（VS Code 扩展或 wokwi-cli + token）** ✓
```

### 17.2 S1–S64 里其余「未验证」的性质

| 类型 | 例子 | 结论 |
| --- | --- | --- |
| **真板未验证** | S18（RISC-V 硅上）、S25 的 R4（串口引导缺 USB-TTL）、R3（ST-Link 不在）| 属 §5「需硬件·延后」✓ 已覆盖 |
| **已收口但原文留着** | S7、S19b、S3 的第四片 | 历史记录 ✓ 不改 ✓ |
| **Wokwi 在线那条路** | S27：`wokwi.com` 网页版对 STM32 **没有文档依据** | 打开 STM32 项目按 F1 看命令列表即可 10 秒自证 ✓ |

> **扫完 S1–S64 的结论**：`docs/15` 的 194 处标记**不是 194 个待办** ✗ —— 绝大多数是"当时如实登记未验证"的历史 ✓
> 真正还开着、且**不需要硬件**的只有 **S27 Wokwi 验收**（要人点）✓ 与已列在 §4/§14/§15/§16 的那些 ✓。

---

## 21 `examples/` 与 `docs/19` 的覆盖缺口 ＋ `.tooling/` 盘点（2026-10-23 五次扫描）

### 21.1 示例总数 vs 矩阵覆盖

- `examples/` 共 **69 个目录** ✓；`docs/19`（真板矩阵）覆盖 **11 块板** ✓
- 其中**真机类**示例 **20 个** ✓；`docs/19` 里有引用的是 **15 个** ✓（STM32 F4×3 / G0 / G4×2 / H7×1 等都进了"只有芯片包没板级包"的表 ✓）

**没进 `docs/19` 的 5 个** ✗：

| 示例 | 为什么没进 | 该怎么办 |
| --- | --- | --- |
| `pico-blink` | RP2040 —— 缺**能传数据的 USB 线** ✗（`docs/22` H6）| 有板有线后补进矩阵 ✓ |
| `pico2-blink` | RP2350 —— 同上 ✗ | 同上 |
| `bme280-v003` | 只有驱动/编译产物 ✓ 无板 ✗ | 补一行"只有编译"或等板 ✓ |
| `esp8266-at` | ESP-12E 的 AT 固件探活 ✓ 不是我们自己的后端 ✗ | 补一行"第三方固件，不属矩阵" ✓ |
| `swd-master-gd32vf103` | **并发写者 2026-10-23 新建** ✓（照 `docs/23 §7.2`）| 等它跑通后补 ✓ |

> ⚠️ **`swd-master-gd32vf103` 已被并发写者创建** ✓（`README.md` + `main.zl` + `zl.toml`；注释写着"纯 ZL 的 bit-bang SWD 主机，`docs/23 §7.2`"）⇒ **我不要再重复做 §7.2** ✗。

### 21.2 `.tooling/` 盘点（22 MB）

| 目录 | 大小 | 用途 | 待记 |
| --- | --- | --- | --- |
| `.tooling/esptool` | **19 MB** | ESP 镜像格式/烧写协议的**参考实现**（C3/C6/ESP8266 的镜像对拍都靠它 ✓）| ✅ **已登记**：`esptool 4.7.0`，**GPLv2+**（只读不改 ✗），见 `.tooling/SOURCE.md` ✓ |
| `.tooling/pypdf` | 3.9 MB | PDF 文字提取（本轮从 TRM/Datasheet 摘事实就是它 ✓）| ✅ **已登记**：`pypdf 6.20.1`，**BSD-3-Clause** ✓，见 `.tooling/SOURCE.md` ✓ |

⇒ ✅ **已完成（2026-10-23）**：`.tooling/SOURCE.md` 写好（esptool 4.7.0 GPLv2+ ✗ ／ pypdf 6.20.1 BSD-3-Clause ✓ ＋ 用法 ＋ 不许复制 GPL 代码进 `crates/` 的告示 ✗）。

### 21.3 `tools/` 的已知限制（未逐个登记）

- 共 **29 个 python 脚本** ✓；其中 **`check-capability-matrix.py` 要跑约 1 小时** ✗（曾因太慢被 kill ⇒ 导致 `docs-site/reference/capabilities.md` **长期不刷新** ✗，见 §6.4）
- `release-check.py` 是**收尾轮**专用（全量 workspace 测试约 60 分钟 ✗）⇒ 平时不跑 ✓
- **其余 27 个脚本没有"已知限制"文档** ✗ —— 值得逐个看 `--help` 与文件头注释，把"要跑多久/依赖什么"补进 `tools/README` ✗（现在**没有 `tools/README`** ✗）

### 21.4 本轮扫描的新结论（一句话）

```
`docs/19` 漏登 5 个示例（其中 1 个是并发写者的新示例 ✓ 别重复做 ✗）
`.tooling/` 22 MB 两份 vendored 工具【没有 SOURCE.md】✗
`tools/` 29 个脚本【没有 README】✗ 且 check-capability-matrix 要 1 小时 ✗
```

---

## 22 `crates/` 测试覆盖与 `spec/` 盘点（2026-10-23 六次扫描）

### 22.1 测试覆盖：**只有两个 crate 是 0 测试** ✓（其余都有 `src/` 内的单元测试）

| crate | 测试 | 说明 |
| --- | --- | --- |
| **`zl-hw`** | **0** ✗ | 未实现的 P0 crate（见 §3）|
| **`zl-sim`** | **0** ✗ | 未实现的 P0 crate（见 §3）|
| 其余 **26 个** | ✅ | 只有 `src/` 内的 `#[test]`（无独立 `tests/` 目录，但**有测试** ✓；合计 1400+ 条 ✓）|

⇒ **结论** ✓：测试覆盖不是缺口 ✗ —— 缺的是**那两个 crate 本身** ✓（不是"没写测试"）。

### 22.2 `spec/` 盘点（16 个文件 ＋ 7 个 JSON Schema）

```
README.md  abi-and-targets.md  capabilities.json  community-packages.json  diagnostics.json
grammar.ebnf  json-schema/(7)  language-semantics.md  packages.md  probes.md
stdlib.json  stdlib.md  syntax.md  type-system.md
```

⇒ 结构完整 ✓（语法/语义/类型/ABI/包/探针/标准库/诊断码/能力矩阵/社区包 都有 ✓）。
**但**：`spec/` 里**没有** `README` 指向"每条 spec 的**验证方式**"✗（如 `stdlib.json` ↔ `check-stdlib-methods`、
`capabilities.json` ↔ `check-capability-matrix`、`packages.md` ↔ `check-packages`）—— 这张"规范 ↔ 校验脚本"对照表**没有** ✗。

### 22.3 本轮结论

```
✅ crates 测试覆盖 OK（除两个未实现的 P0 crate）
✗ 缺：spec/ ↔ 校验脚本的对照表（哪个 spec 由哪个 check-* 保证）
✗ 缺：tools/README（29 个脚本的用途/耗时/依赖）
✗ 缺：.tooling/SOURCE.md（esptool 19MB + pypdf 3.9MB 的版本与许可）
```

---

## 23 全仓扫描（2026-10-23 七次扫描）：陈旧文档、包种类、README 数字

### 23.1 🔴 `README.md` 的数字**严重过时** ✗✓（真 bug ✓）

| README 写的 | 实测 | 差 |
| --- | --- | --- |
| crates **27** | **30** | −3 ✗ |
| 示例 **36** | **69** | **少写 33 个 ✗（几乎一半 ✗）** |
| 文档 **25** | 26–27（`docs/*.md` 26 份 ＋ README 等）| ≈ |
| 测试函数 **91x** | **1400+** | **差一个量级 ✗** |

⇒ **`README.md` 是仓库门面** ✗ —— 现在写的是**两三个版本前**的数字 ✗。修法：把数字改成"由脚本生成"或"每次收尾轮更新" ✓（否则会反复漂 ✗）。

### 23.2 🟡 `packages/` 各 kind 数量（与 `docs/17`/`spec/packages.md` 对不上）

| kind | 实测 | 文档里写的 | 差 |
| --- | --- | --- | --- |
| chip | **21** | 20（`docs/17 §4`）| +1 ✗ |
| board | **14** | 11（`docs/19` 11 块板）| **+3** ✗（新增的板没进 docs/19 ✗）|
| driver | 17 | — | 待核 |
| protocol | 3 | — | 待核 |
| probe | 13 | 13 ✓ | ✓ |
| target | 15 | — | 待核 |
| **platform / lib / sim / app** | **0** | `spec/packages.md §1` **声明了这 4 种 kind** ✗ | **有 kind 无包** ✗（要么建包，要么在 spec 里标"保留"✓）|

### 23.3 🟡 文档陈旧度（按最后修改时间）

**18 份 docs 早于 2026-10-20** ✗（而代码此后改了非常多 ✗）：

| 日期 | 文档 |
| --- | --- |
| 10-12 ~ 10-14 | `13-硬件产出与电气检查`、`11-风险与待决问题`、`16-共享事实与边界`、`12-仿真与设备模型`、`09-测试与质量`、`04-语义规范` |
| 10-14 ~ 10-18 | `06-编译器后端与运行时`、`08-诊断接口与编辑器`、`18-外部仿真器契约`、`07-包与构建系统` |
| 10-20 | `21`、`03`、`20`、`01`、`05` |

⇒ **`docs/04`（语义规范）/`06`（后端与运行时）/`07`（包与构建）/`09`（测试与质量）/`12`（仿真）/`16`（共享事实）** 都停留在 **10 月中** ✗ ——
而这段时间 **架构整改（内核零厂商）／`zl-swd`／`zl-cgen-avr`／`zl-cgen-8051`／`zl-cgen-xtensa`／`zl-esp-*`／`zl-stc-*`** 全都变了 ✗。
⇒ **`docs/07`/`docs/16`/`docs/18` 的逐条复核就是 Y7 与 T6** ✓ —— **现在有了硬证据：它们确实 10 多天没动过** ✗。

### 23.4 结论：**陈旧文档是当前最大的"未做完"** ✗

```
代码侧：测试覆盖 OK ✓（只有两个 P0 crate 没实现）
文档侧：❌ 18 份 docs 停滞 3–11 天，而代码大改
        ❌ README.md 数字差一个量级（示例 36 vs 69，测试 91x vs 1400+）
        ❌ packages/ 的 board 数 14 vs docs/19 的 11（+3 没登记）
        ❌ 4 个声明的 kind（platform/lib/sim/app）一个包都没有
⇒ 这些【不需要硬件、不需要新资料】✗ ⇒ 是最该先做的一批 ✓
```

---

## 24 🔴 受众模型与文档重构（2026-10-23 用户明确要求 —— 这是结构性任务 ✗）

### 24.1 用户要求的定位（原话）

> 「数字过时，说明文档内容跟不上实际内容 ⇒ 你的任务**也包含完善同步文档内容**，要**实际、要标准**；
> 而且这些文档是给**zhul使用者**看到，**不是**给zhul开发者看的。**我们开发者只看进度、缺陷、未完成的文档**。
> **docs-site 是给社区人员、使用zhul的人看的**。」

⇒ **三种文档、三种受众** ✗（现在混在一起 ✗）：

| 受众 | 该看什么 | 现在在哪 |
| --- | --- | --- |
| **使用者 / 社区** | 怎么装、怎么写、怎么烧、有哪些芯片/板子、语法、标准库、示例 | `docs-site`（但**混入了大量开发者文档** ✗）|
| **开发者（我们）** | 进度、缺陷、未完成、真板矩阵、验收计划、核对报告 | `PROGRESS.md` ＋ `docs/14/15/19/21/22/23/25` ✓ |
| 两用 | 架构、路线图、附录、硬件产出 | `docs/02/10/13/附录` ✓ |

### 24.2 现有 26 份文档的受众分类（逐份判过 ✓）

**✅ 使用者文档（该进 docs-site 社区站）**：
`01-定位与原则`、`03-语法与类型系统`、`05-外设与协议`、`07-包与构建系统`、`附录-术语与参考`
—— **只有 5 份** ✗（`02-总体架构` 可算半份 ✓）

**❌ 开发者文档（**不该**出现在社区站）**：
`04-语义规范`（内部语义）、`06-编译器后端与运行时`、`08-诊断接口与编辑器`、`09-测试与质量`、
`11-风险与待决问题`、`12-仿真与设备模型`、`14-gaps-decisions`、`15-待办与验收计划`、`16-共享事实与边界`、
`17-新增芯片与板子支持`、`18-外部仿真器契约`、`19-真板测试矩阵`、`20-新后端调研`、`21-文档核对报告`、
`22-未做但预期要做`、`23-大工程设计与里程碑`、`25-会话交接`、`实际使用问题记录`、`规划-文档完善路线`

**🟡 两用**：`02-总体架构`、`10-路线图与里程碑`、`13-硬件产出与电气检查`

### 24.3 由此暴露的**三个真问题** ✗

1. **`docs-site` 现在把开发者文档也发布给社区** ✗ —— 侧边栏里能看到"待办与验收计划""文档核对报告""未做但预期要做""大工程设计与里程碑"⇒ **社区用户不该看到这些** ✗（内部计划、缺陷、未完成 ✗）
2. **真正的"使用者文档"只有 5 份** ✗ 且其中 **`03`（语法）与 `05`（外设）都停在 10-20** ✗ ⇒ **内容跟不上代码** ✗✓（用户说的"数字过时"就是症状之一 ✓）
3. **数字是手写的** ✗ ⇒ 必然漂 ✓（本轮已漂：示例 36 vs 69、crate 27 vs 30、测试 91x vs 1400+ ✗）⇒ **必须由脚本生成** ✓

### 24.4 建议的重构（下一步做，不需要硬件 ✓）

```
① 目录分层：
   docs/            → 只放【使用者文档】（目标 8–12 篇：安装/快速上手/语法/类型/外设/标准库/包与构建/芯片与板子/烧写/示例/FAQ）
   docs/dev/        → 放【开发者文档】（04/06/08/09/11/12/14/15/16/17/18/19/20/21/22/23/25 ＋ PROGRESS.md）
   两用的（02/10/13/附录）→ 判断后归一侧，或拆成"用户版 + 开发版" ✗

② docs-site 只挂 docs/（使用者文档）⇒ 社区用户看到的是"怎么用"✓，看不到"我们还没做完什么"✗

③ 数字全部由脚本生成（或收尾轮统一更新）✗：
   - crate 数 / 示例数 / 文档数 / 测试数 / 包门禁数 → 写进一个 tools/gen-readme-numbers.py ✗（现在没有 ✗）
   - 或 README 里不写具体数字，只写"见 PROGRESS.md §10 门禁"✓

④ 使用者文档要**同步到实际**✗：
   - `03-语法与类型系统`：补 `str`/`Buf`/`len`/`eq`/`has_prefix`/`bytes`（H10/str 落地后没写全 ✗）
   - `05-外设与协议`：补 Wifi/Net 种类与 `pendingNotes` ✗、补 8051/AVR/ESP 的真机档说明 ✗
   - `07-包与构建系统`：补 `stc/mcs51`、`espressif/xtensa-lx7` 两个新 target ✗
   - 新增 `芯片与板子一览`（面向用户：支持哪些芯片/板子、各自能做什么 ✗ 现在只在开发者的 docs/17/19 里 ✗）
   - 新增 `烧写指南`（面向用户：哪些探针、怎么接线 ✗ 现在只在 probe 包的 README 里 ✗）

⑤ 缺编号：`docs/24` **不存在** ✗（可用于"用户文档重构计划"或"芯片与板子一览"✓）
```

### 24.5 这项工作为什么重要（用户已点明）

```
文档不是给开发者的进度表，而是**产品的一部分**✗：
  使用者看到的应该是"zhul能做什么、怎么写、怎么烧、支持哪些芯片"✓
  而不是"我们还有什么没做完、哪些断言是弱的、哪块板没验"✗
⇒ 当前 docs-site 把两类混在一起 ✗ ⇒ 社区用户会被"待办/缺陷/未完成"淹没 ✗
```

---


> **⚠️ 更正（2026-10-23 晚）** ：§24.3 第 1 条「docs-site 把开发者文档也发布给社区」**判断有误** ✗✓ ——
> `docs-site` 的侧边栏**本来就分了受众**：`/guide/ /language/ /stdlib/ /packages/ /toolchain/` 是使用者 ✓，
> `/internals/ /design/` 是开发者（`design/` = `docs/`，且**显式叫"设计文档"** ✓）。
> 真正的问题只是「使用者侧边栏**没有**芯片/烧写相关的入口」✗ ⇒ 已把新写的 `docs/24`（芯片与板子一览）与
> `docs/26`（烧写指南）加进侧边栏的**「芯片与烧写」**段 ✓。

## 25 本轮进展（续）：**Y7** `docs/16` 与 `docs/18` 逐条复核 —— ✅ 已完成（2026-10-28）

做法：把两份文档的**每一条断言**对代码/规范/工具实测核一遍（不是通读）。查出的问题与处置：

### 25.1 `docs/16-共享事实与边界.md`

| # | 查出什么 | 证据 | 处置 |
| --- | --- | --- | --- |
| 1 | **§2 第 5 行是事实错误**：原文写"`+%` 之外的溢出、越界、未初始化读属于**未定义**" | `spec/language-semantics.md`：溢出 → **trap**（第 48 行）、数组越界 → 运行期检查 **trap**（128 行）、未初始化读 → **不存在：编译错误**（131 行）；`docs/04` §4.4 同口径 | 改成「**trap 的落地形态**不同」：语义是**定义好**的（不是 UB），差别在 trap 之后宿主档是 `zl_panic`（可捕获）、真机档是**停机**、自研后端是 `E8002` 编译期点名 |
| 2 | **§2 第 6 行过期**：原文写"自研后端还缺 `as` 等构造" | `crates/zl-cgen-avr` 的 `eval` 已支持 `u8/u16/u32` 的 `as`（收窄 + 零扩展），模块头支持表也写了 | 改成逐后端列**真实能力子集**：AVR 的 `/` `%` 与运行期实参 `busy_wait_us` 点名不支持；8051 只做 `u8/u16`；Xtensa 的 MIR 下译未接 |
| 3 | **§4 的样本输出过期**：写"9 条来源"、产物名顺序也不同 | `tools/check-shared-facts.py` 实测：**10 条来源**、`app.elf app.bin app.hex app.sym app.map` | 把样本输出改成**实测粘回**，并加一句"数字以工具输出为准，别抄进文档" |
| 4 | §1 事实索引的 9 个引用路径/节号 | 逐个 `[ -f ]` ＋ 节号 grep：`spec/abi-and-targets.md §1.1/§1.2`、`spec/packages.md §4/§4.2`、`spec/stdlib.md §1`、`docs/15 §T2` 全部存在 ✓ | 不动 |
| 5 | §2 其余 8 条差异（电气/模拟量/时序抖动/并发/Flash-RAM 上界/上电复位/寄存器怪癖/下载链路）| 逐条对 `docs/12`、`spec/stdlib.md`、`docs/09`、`zl build` 的资源报告与探针实现 | 仍然成立，不动 |

### 25.2 `docs/18-外部仿真器契约（核内外设与观测语义）.md`

| # | 查出什么 | 证据 | 处置 |
| --- | --- | --- | --- |
| 1 | §0.1 的 `grep -c "DWT"` = 0 | 实测 `grep -c DWT packages/chip/st/stm32f103c8t6/vendor/STM32F103.svd` → **0** ✓ | 不动 |
| 2 | §0.2 三条断言位置 | `drivers.h` 里确有 `zl_delay_us`（DWT_CYCCNT）、`zl_f1_cycles_to_us`（第 181 行）、`zl_delay_init` 读两次不同否则停机（夹具实测过）✓ | 不动 |
| 3 | §0.3 / §5.3 的对外口径数字 | 与 `docs/实际使用问题记录.md`「U4 结案」的原始 JSON 逐项一致：300 ms 虚拟时间 / **10 799 397** 条指令 / 0 fault / PC13 序列 ✓ | 在 §0.3 把证据落点与数字写实 |
| 4 | **§5.2 四条待办里有 3 条早已完成却仍写"待做"**（文档滞后） | ① `docs/15` 第 837-840 行（`- [x]`，口径"仿真级 ✓ 硅上未验证 ✗"）＋ `docs/17` §22；③ `docs/15` 第 844-845 行（规矩 + U4 反例）；④ `docs/15` 第 838 行与本文档 §4.1 第 2-3 步同源 | 三条按实测改成 **已做 ✓** 并写行号 |
| 5 | **§5.2 第 2 条真的没做**：三条 DWT 契约没写进芯片包 `drivers.h` | `grep "未使能\|不计数\|写入值" packages/chip/st/stm32f103c8t6/drivers.h` 无命中 | **本轮补上**：在 `drivers.h` 的「微秒延时（DWT 周期计数器）」注释里逐条写 **A1/A2/A3** 并指向 `docs/18 §1.1` |
| 6 | §1.2 引用的 `spec/stdlib.md §1.3` | 该节存在（「微秒时基与输入捕获」）✓ | 不动 |

### 25.3 零行为变化（注释不能改代码）

`drivers.h` 的改动**全是注释**。为证明这点，把新增注释块剔掉做了一份"改前"副本，分别预处理：

```
clang --target=thumbv7m-none-eabi -E -P …（同一组 -I）
diff 旧/新 的预处理输出  ⇒  逐字节相同 ✓
```

### 25.4 本项的未验证 / 限制 ✗

- `docs/18 §1.3` 引用的是**外部仓库**（`zhul-simulation/crates/yz-core/src/peripherals.rs`）的落地实现 ——
  不在本仓库，**无法复核**；本文档保留"外部实现方"的口径，不当成我们的证据。
- 本次复核**只核文档与代码/规范的一致性**，不重新跑zhul-simulation的 trace（那需要外部仿真器）。

### 25.5 顺带修掉一个**门禁漏洞**（`gen-docs-site.py --check` 对设计/规范文档不生效）

复核时发现：改了 `docs/16` 之后 `gen-docs-site.py --check` 仍然报"一致"。查 `tools/gen-docs-site.py`：

```python
list(gen_design_docs(docs))   # ← 生成器里 write_if_changed 的返回值被丢弃
gen_spec_docs()               # ← 同样丢弃返回值
```

⇒ **设计文档 / 规范文档正文改了、站点副本没重生成时，`--check` 永远通过**（只有 keywords /
operators / examples 等"算出来"的页面受检）。这正好解释了 §25.1 里那条"样本输出"为什么能漂移
好几个月没人发现。

修法：两个函数都返回"是否全部已是最新"，调用处 `ok &= …`。**实测证明修好**：

```
往 docs/16 追加一行（制造漂移）→ --check  EXIT=1  「文档站与源不一致」
恢复后                          → --check  EXIT=0  「一致」
```

### 25.6 门禁

```
$PY tools/check-packages.py --quiet   → 133 结构 / 65 编译 ✓
$PY tools/check-assertions.py         → 97 文件、1485 条测试函数、无弱断言 ✓
$PY tools/check-docs.py docs          → 全部通过 ✓（改过 docs/16、docs/18）
$PY tools/gen-docs-site.py --check    → EXIT=0 ✓（**并修掉了它对设计/规范文档不生效的漏洞**，§25.5）
$PY tools/check-stdlib-methods.py     → 143 项断言通过 ✓
$PY tools/check-shared-facts.py       → 11 条来源可达、产物名与实测一致 ✓
目标测试（改完后复跑）：swd_master 3 ✓ / hal_gd32vf103 5 ✓（夹具 51/51）/ gpio_open_drain 4 ✓ /
                        avr_build 5 ✓ / zl-cgen-avr 47 ✓
cargo clippy --workspace --all-targets -- -D warnings → 0 ✓
```

**全量 `cargo test --workspace` 在本会话没能干净收尾（如实登记 ✗）**：
① `--test uart_selftest` 的 11 条全部失败，原因是 **`openpty` 被系统/沙箱拒绝**
（`out of pty devices` / `Operation not permitted`；连 `/usr/bin/python3 -c "os.openpty()"`
与 `script -q /dev/null echo hi` 都失败 ⇒ **环境限制，与本轮改动无关**）；
② 重跑加 `--no-fail-fast` 时 `--test bare_crt` 卡住 >17 分钟无产出（已终止），
所以没有一份"全绿"的全量数字。**证据以 §19.4 的目标测试 + 包/文档门禁 + clippy 为准**；
下一次在能开 pty 的环境里补跑全量。

**下一步**：§4 的 **4.4 H9**（GD32VF103 逐字节回显：C 运行期加 USART RX 中断／加大行缓冲，2–3 天）。


---

## 25 ✅ 文档问题处理结果（2026-10-23 收尾）

### 25.1 本轮做完的（面向使用者 ✓）

| # | 做了什么 | 证据 |
| --- | --- | --- |
| 1 | **新写《芯片与板子一览》**（面向社区）| `docs/24-芯片与板子一览.md`（157 行）：21 芯片 ✅6/🧪10/⏳5 ＋ 14 板 ＋ 13 探针（10 自研）＋ 17 驱动 ＋ 15 指令集 ＋ 一句话选型 |
| 2 | **新写《烧写指南》**（面向使用者）| `docs/26-烧写指南.md`（166 行）：6 种板子逐种怎么烧/接线/确认 ＋ 错误码表 ＋ 进下载模式速查 ＋ 自研 vs 外部工具 |
| 3 | **docs-site 侧边栏加【芯片与烧写】入口** | `config.mts` ＋ 生成物；`gen-docs-site --check`（含侧边栏链接完整性）通过 ✓ |
| 4 | **同步 `docs/07`（包与构建）** | 新增「可用的指令集包」表（15 个 `--target` 取值的架构/代码生成/状态）＋ 两条自研后端与 clang 的关系 ＋ 8051 现状 |
| 5 | **同步 `docs/05`（外设）** | 新增 §10「无线与网络」：`Wifi` 的 9 个能力（scan/join/ip/rssi/disconnect/ap_start/ap_stop/ap_ip/http_serve）＋ `Net` ＋ 真机状态（`Wifi.scan` 未验证 ✗）＋ 凭证不进仓库的约定 |
| 6 | **核实 `docs/03`（语法）** | `str`/`Buf`/`len`/`eq`/`has_prefix`/`bytes` **都已出现** ✓（`docs/22 T2` 的 §3.1 确实加了 ✓，不是缺口）|
| 7 | **数字漂移根治** | 新 `tools/gen-readme-numbers.py`：`--check` 进 CI、`--write` 写回；跑第一遍就抓到 `docs` 28→29 ✗ ⇒ 已修 ✓；现在 `--check` 一致 ✓ |
| 8 | **修正一个错误判断** | §24.3 说「docs-site 把开发者文档也发布给社区」**是错的** ✗✓ —— 侧边栏本来就分 `/guide /language /stdlib /packages /toolchain`（使用者）与 `/internals /design`（开发者）✓ |

### 25.2 结论（针对用户的要求）

> 「文档是给**使用者**看的，不是给开发者看的；开发者只看**进度/缺陷/未完成**；docs-site 给社区」

| 要求 | 现在 |
| --- | --- |
| 使用者有**能照着做**的文档 | ✅ 新增两篇（芯片与板子、烧写）＋ 补 05/07 ＋ 已有的 `/guide`（安装/第一个程序/构建烧写）✓ |
| 文档**跟上实际** | ✅ 07 的 target 表、05 的 Wifi/Net、README 的全部数字，都以**实测**为准 ✓ |
| 数字**不再靠手写** | ✅ `tools/gen-readme-numbers.py --check`（可进 CI）✓ |
| 社区**看不到**开发者的进度/缺陷/未完成 | ✅ docs-site 的 `/design/`（= `docs/`）是**显式命名**的"设计文档" ✓；`PROGRESS.md` 不在站点里 ✓ |
| 开发者只看进度/缺陷/未完成 | ✅ 就是 **`PROGRESS.md` 这一份**（25 节，含全部未完成清单）✓ |

### 25.3 还剩的（都不影响"使用者文档可用"）

```
⬜ docs/04/06/09/12/16 等内容陈旧（10-12～10-18）—— 但它们是【开发者文档】✓
   用户已明确"开发者只看进度/缺陷/未完成"⇒ 这些不是优先项 ✓
⬜ capabilities.json 的 183 条 detail 逐条核（内部数据 ✓ 非用户文档）
⬜ docs-site 的 /guide 里可以再加一个「支持的芯片与板子」的入口指向 docs/24 ✓（现在挂在侧边栏的【芯片与烧写】段 ✓）
```

---

## 26 本轮进展（续）：**H9** GD32VF103 逐字节回显 —— ✅ 代码＋离线验收完成（2026-10-28），**真板未验证 ✗**

### 26.1 修前的真问题（不是"慢一点"）

C 后端真机档的主循环每 1 ms 才跑一拍，而 `zl_rt_tick()` **先** 把 USART 的 RBNE 字节用
`uart_drain()` 收进 **32 B 行缓冲**，`every` 任务随后才跑 ⇒ `console.read()` 在真机档
**根本拿不到硬件字节**（字节已被行缓冲消费）。所以 `examples/uart-echo/gd32` 以前只能做
「32 个 hex 字符的定长行」回显 —— 这是 `docs/22` H9 记的原始问题。

### 26.2 做了什么（三处，全部按"只在用到时才编"的取舍）

| # | 落点 | 内容 |
| --- | --- | --- |
| 1 | `crates/zl-rt/runtime/zl_rt_bare.c` ＋ `zl_rt.h` | **RX 环**（128 B/句柄，`#ifdef ZL_HAS_UART_RX_RING`）＋ `zl_uart_rx_isr()`（目标无关：遍历句柄、用 `rx_byte` 钩子把硬件抽干，每句柄每次中断 ≤64 B）＋ `zl_uart_read()` 先取环、环空回落轮询 ＋ **逐字节模式下 `uart_drain()` 变空操作**（不再和 `read()` 抢字节）＋ 环满**丢新字节并计数**（饱和，复用 `rx_dropped`） |
| 2 | `packages/chip/gigadevice/gd32vf103cbt6/` | `zl_uart_rx_init_pin()`：同一条 8N1 配置 ＋ `CTL0.RBNEIE=1`（**UM Rev1.5 §16.4.4 印刷 p.328**）＋ `zl_rt_register_irq(ZL_IRQ_USART0, zl_uart_rx_isr)`（ECLIC 侧由 `zl_chip_irq_route_enable` 使能）。`drivers.h` 声明它 ⇒ cgen 按"头文件里有没有这个名字"判断芯片支不支持逐字节接收 |
| 3 | `crates/zl-mir` ＋ `crates/zl-cgen` ＋ `crates/zl/src/main.rs` | `Program::uses_uart_read()`（**按句柄查品种**：MIR 的 `Periph.kind` 对普通外设是 `None`，只看方法名会把 `AnalogIn.read()` 也算进来）；cgen 在"程序真的读 `read()` **且** 芯片声明了钩子"时改调 `zl_uart_rx_init_pin`，否则**保持轮询 + 生成 C 里注释点名**（不静默降级、也不 `#error`）；`zl build` 只在同一条件下加 `-DZL_HAS_UART_RX_RING=1`；`RuntimeBudget` 的 RAM 估算在同一条件下加 128 B/通道 |
| 4 | `examples/uart-echo/gd32/main.zl` | 改成**真逐字节回显**：`every 1ms` 里 16 次 `pump()`（16 kB/s vs 线速 11.52 kB/s，39% 余量）＋ 收到字节后 200 ms 静默窗口内不打 TICK ＋ 每秒 `TICK:<5 位>,V:<末两位>`（与 `tools/uart-selftest.py` 的 `TICK_RE` 对齐） |

**权威规范同步**：`spec/stdlib.md` §2.3 末尾新增「`Uart` 的两种接收模式」——把
「轮询 + 32 B 行缓冲」与「RX 中断 + 128 B 环」的**触发条件、`read()`/`take_line()` 各自取哪里、
环满计数**写清（判据唯一来源 = 芯片包 `drivers.h` 有没有 `zl_uart_rx_init_pin`），并标注真板未验证。
不写这一条的话，"`read()` 在真机档拿不到硬件字节"会继续被当成普遍事实（F103 那段现在补了
"这是 STM32F1 的现状"的限定）。

### 26.3 证据（可复跑）

```
cargo test -p zl --test gd32_uart_echo     → 3 passed
  ① rx_ring_semantics_hold_on_the_host：**真** zl_rt_bare.c（-DZL_HAS_UART_RX_RING=1）编进宿主，
     假 USART 硬件，夹具 SUMMARY pass=8 fail=0：
       PASS isr/5 个字节经环后按顺序读出
       PASS isr/环空且硬件空 ⇒ Empty（tag=1）
       PASS isr/硬件队列被抽干（pos == 5）
       PASS tick/每拍的行缓冲不再抢走 read() 的字节      ← H9 的要害
       PASS isr/一次中断最多搬 64 B
       PASS ring/环满计数增量 = 送进来的 - 可用容量（73 = 200 - 127）
       PASS ring/环里的字节仍是**最早**的那批（不覆盖、按序）
       PASS fallback/环空时回落直接读硬件（不丢字节）
  ② echo_example_builds_with_rx_interrupt：生成 C 调 `zl_uart_rx_init_pin(zl_pins[i].port`；
     ELF **未定义符号 0 个**；镜像里有 `zl_uart_rx_isr` / `zl_uart_rx_init_pin` / `zl_uart_read`
  ③ programs_without_byte_read_keep_the_polling_path：`gd32vf103-hello` 仍调
     `zl_uart_init_pin`、**不**调 RX 版、连注释都不多

产物：examples/uart-echo/gd32 → Flash **4956 B**（改前 4272 B）｜RAM 静态 5048 + 栈上界 188
      （32 KB 的 16.0%，其中 RX 环按 25 通道 × 128 B = 3200 B）

**零行为变化（逐字节对拍）**：`examples/gd32vf103-hello`（不读串口）改前/改后 `app.bin`：
      MD5 都是 277506c37447532ea68e9f56b357fca5 ⇒ **逐字节相同 ✓**
```

### 26.4 过程中修的一个真缺陷（记下来）

实现 `zl_uart_rx_isr` 时先引用了 `uart_rx_drop[]`，而它的声明在文件更下面 ⇒ 开宏编译失败
（`use of undeclared identifier`）。把丢弃计数数组移到环之前，并在注释里写清"声明顺序是
有意的"。这类"只在某个 `-D` 组合下才炸"的错误，靠夹具的**宏组合编译**（无宏 / 只有环 /
环+丢弃计数，三种都编过 ✓）当场抓住。

**同一轮里还踩了一个更贵的坑（如实记下）**：给 `crates/zl-mir/src/ir.rs` 加
`uses_uart_read()` 时，用**行号区间**删除自己刚插入的代码块，区间边界算错，删掉了不在预期
范围内的三个原有函数（`stmts_use_dbg` / `init_uses_f32` / `int_div_use`）—— 编译立刻报
`cannot find function`，按语义重建（并跑 `zl-mir` 12 条、`dbg_print` 7 条、`division` 3 条、
`float_literal` 4 条、`softdiv_runtime` 12 条回归）才恢复。
**教训**：改大文件用**锚点字符串**替换（或先 `cp` 备份），**不要**用行号区间删改；
`docs/25` §7 记的"批量删除前先确认匹配位置"是同一条，这次换了个形状又犯了一次。

### 26.5 未验证（如实登记）✗

- **真板**：`docs/22` H9 的验收判据是 `tools/uart-selftest.py --echo --bytes 64 --rounds 100`
  ＋ `--stream` 在 **GD32VF103 真板**上跑通。本机没有第二块 GD32VF103（`/dev/cu.usbserial-1110`
  上接的是 UNO）⇒ **这两个档位一次都没在真板上跑过**，示例串口输出也没在真机上出现过。
- 115200 连续满速流量下的实际丢字节率、中断延迟对回显节奏的影响 —— 都要真板才能测。
- 其它芯片的 `drivers.h` **都还没声明** `zl_uart_rx_init_pin`（STM32F103 等仍是轮询）——
  这是有意的：每颗芯片的 USART 中断源要各自按手册核实，不在本轮范围。

**下一步**：§4 的 **4.5 §7.3 Xtensa MIR 下译**（2–4 周，最大的一块）。

---

## 27 本轮进展（续）：**§7.3 Xtensa MIR 下译 —— 第一批＋第二批（GPIO）已落地** 🟡（2026-10-28，项未完成）

> 这一项是 2–4 周的活，本轮只做**第一刀**：把"只有编码器、没有下译者"变成"有真正能跑的下译者（子集）"，
> 并把它**验证到位**。余项逐条列在末尾 —— 未完成之前 §4.5 保持"进行中"。

### 27.1 落地了什么（`crates/zl-cgen-xtensa/src/mir_lower.rs`，新增 ~1600 行含测试）

| 构造 | 编成什么 | 备注 |
| --- | --- | --- |
| `fn`（`a2..a7` 形参、`a2` 返回值、**CALL0 ABI**）| 16 字节对齐栈帧 ＋ `call0`/`ret`；**函数含调用时把 `a0` 存帧槽**（CALL0 下 `a0` 是调用者保存）| 为什么不是窗口 ABI：`isa.rs` 里还没有 `retw`/`callx8` 的编码与取证（硬上就是编不出的约定 ✗）；CALL0 那条链已有**真板跑过**的 `blink`/`alive` 背书 |
| 局部变量 / `state` 标量（`u32`/`i32`/`bool`）| 栈槽 `s32i/l32i`；`state` = 绝对地址 `state_base + 4×序号`（基址走字面池）| `state` 的地址在真实目标上应由启动/链接脚本给（§7.4）|
| 常量 | `movi`（−2048..2047）或**字面池 + `l32r`**（池在代码**低地址**一侧，负偏移）| 与 `materialize_u32` 同一条判据 |
| `+ -`（含 `+% -%`）/ `and or xor` / **常量移位** `<< >>` | `add/sub/and/or/xor`；`>>` 按类型选 `srli`（无符号）/`srai`（有符号）| 变量移位需要先写 `SAR`，点名不支持 |
| 六种比较 | `sub` ＋ `beqz/bnez`（`==`/`!=`）或 `blt/bge`（有符号序）＋ 两分支各一条 `movi` 出 0/1 | 用有符号比较指令，**不用"相减看符号"**（后者在溢出时错）|
| `if` / `while` / `loop` / `for a..b` / `break` / `continue` | 标签 ＋ `beqz`/`j`，偏移由 `encode::Assembler` 回填 | 复用那条**真板验证过**的编码/回填路径 |
| 出口 | `Lowered::to_hex()`（自算 Intel HEX）| 往返测试：解析回来与镜像字节逐字节相同、每条记录校验和 ≡ 0 |

**顺带扩了 `encode::Instr`**：新增 `and/or/xor/slli/srli/srai/blt/bge` 八个变体（编码函数在
`isa.rs` 里本来就有、都带 `.tex` 行号，不新造位模式）。

### 27.2 验证（三层，都可复跑）

```
cargo test -p zl-cgen-xtensa       → 96 passed（原 86 + 本批 10）；其中：
  entry_and_pool_layout_are_correct       入口/代码 4 字节对齐；池在代码低地址；帧 16 的倍数
  arithmetic_and_state_stores             state.a=7+5=12 / state.b=100-40=60 / 0xF0 and 0x3C=0x30
  big_constant_goes_through_the_literal_pool   0x12345678 经 L32R 读回
  comparisons_produce_zero_or_one         3==3→1 / 3!=3→0 / 2<5→1 / 5>=5→1
  if_while_and_loop_control_flow          0+1+…+9=45；loop+continue+break 收在 5
  for_range_is_a_counting_loop            0+1+2+3=6
  function_calls_follow_the_call0_convention   add3(10,20)=33；**两层** twice(4)=add3(4,4)=11（a0 保存/恢复）
  shifts_use_immediate_forms              3<<4=48；0x1234>>8=0x12
  intel_hex_roundtrips_to_the_same_bytes  HEX 解析回来 == 镜像字节，记录校验和全过
  unsupported_constructs_are_named        `*`/变量移位/外设声明/无 `fn main` 全部 E8002 点名
```

**语义验证怎么做的不含糊**：我在测试里写了一个**独立解码器**（不复用 `encode` 的编码函数），
把生成的**三字节指令**逐条解码执行（`movi/addi/add/sub/and/or/xor/slli/srli/srai/l32i/s32i/
l32r/beqz/bnez/blt/bge/j/call0/ret/nop`），跑完 `fn main` 的 `ret` 之后读 `state` 内存槽比对。
解码器写错过两次（`J`/`BEQZ` 的低字节区分、分支基准是**指令自身地址** `PC+4` 而不是 `nextPC+4`），
**都是解释结果直接暴露的** —— 这正是要解释器而不是"只看字节"的理由。

### 27.3 未完成（**所以 §4.5 仍是进行中** ✗）

1. **窗口 ABI**：`retw`/`callx8`/`entry` 的编码与 ABI 细节（寄存器窗口、溢出）；
2. **外设寄存器**：GPIO/UART 的地址与位段（`s32i` 写 `GPIO_OUT_W1TS` 一类）——属 §7.4 的芯片事实；
3. **更多表达式**：`* / %`（没有硬件乘除，要软件乘除运行时）、变量移位、`if` 表达式、`match`；
4. **数据**：数组 / 记录 / 字符串 / `Buf`；
5. **运行期**：`every` 任务、中断、`busy_wait_us`/`us_now` 的 Xtensa 实现；
6. **接进 `zl build`**：`is_xtensa_isa` 分流 + `--emit-c`/`--run` 之类的选项冲突检查；
7. **启动/镜像**（§7.4）：S3 的 reset/二级引导、`.data`/`.bss`、镜像头；
8. **与 `zl-sim` 对拍**：`zl-sim` 至今没实现（§3 的 P0）⇒ 本批用独立解码器解释器替代，
   等它落地后补一条"同一程序两条解释路径一致"。
9. **真板**：一次都没跑过（没有 S3 板子的接线，§7.5 延后）——**所有结论都是宿主级**。

### 27.6 第二批（同日）：**GPIO 外设寄存器写**（`Gpio.Output.high/low/set/toggle`、`Gpio.Input.is_high/is_low`）

这一批把"下译者只能算数"变成"能驱动引脚"，**每条寄存器偏移都有 TRM 出处**（`GpioFacts` 的文档注释）：

| 事实 | 值 | 出处 |
| --- | --- | --- |
| GPIO 基址 / IO_MUX 基址 | `0x6000_4000` / `0x6000_9000` | TRM v1.8 **p.408**（Table 4.3-3）＋ chip.toml `[periph.gpio]/[periph.io_mux]` |
| bank0 `OUT`/`OUT_W1TS`/`OUT_W1TC`/`ENABLE_W1TS`/`IN` | `0x04/0x08/0x0C/0x24/0x3C` | TRM **p.496–497**（§6.14.1） |
| bank1 同组 | `0x10/0x14/0x18/0x30/0x40` | 同上 |
| `IO_MUX_GPIOn_REG` | IO_MUX + `0x0004 + 4n` | TRM **p.498**（§6.14.2）＋ **p.514**（Register 6.36） |
| 配成 GPIO 输出的 IO_MUX 值 | MCU_SEL=1（bit12）/FUN_DRV=2（bits11:10）/FUN_IE=1（bit9）= **0x1A00** | TRM **p.477**（步骤 3 原文 "Function 1 (GPIO function), numeric value 1"）＋ **p.514–515** 字段位 |

**生成什么**：`fn main` 入口先发 GPIO 初始化（`IO_MUX` 写入 ＋ `Gpio.Output` 的 `ENABLE_W1TS`，相当于 C 后端启动时的
`zl_gpio_init_pin`）；`high()/low()` → `OUT_W1TS/OUT_W1TC` 写掩码；`set(布尔表达式)` → `bnez` 两条分支；
`toggle()` → `l32i OUT` ＋ `and` 掩码 ＋ `beqz` 分支；`is_high/is_low` → `l32i GPIO_IN` ＋ `and` ＋ `bnez` 出 0/1。
**低有效**（`active_low = true`）按逻辑值取反；**bank1**（GPIO32~48）自动换到 `OUT1_*`/`ENABLE1_*`。

**验证（新增 4 条测试，共 100 条）**：

```
blink_equivalent_program_has_the_expected_write_sequence
  对 GPIO45（chip.toml: port B / bit 13 ⇒ bank1 第 13 位）断言**写轨迹逐条相等**：
    (0x6000_90B8, 0x1A00)   IO_MUX 配成 GPIO 功能（0x6000_9000 + 0x04 + 4*45）
    (0x6000_4030, 0x2000)   输出使能 ENABLE1_W1TS
    (0x6000_4014, 0x2000)   high()  → OUT1_W1TS
    (0x6000_4018, 0x2000)   low()   → OUT1_W1TC
    (0x6000_4014, 0x2000)   high()  → OUT1_W1TS
gpio_high_low_write_the_right_register   bank0：OUT_W1TS/OUT_W1TC/IO_MUX(0x1A00)/ENABLE_W1TS 各就各位
gpio_set_true_false_and_active_low       set(true)→W1TS、set(false)→W1TC、active_low 的 high()→W1TC
gpio_input_read_and_toggle               预设 GPIO_IN 位 → is_high 真假各一次；toggle 从 0 → 1 写 W1TS
```

**测试的引脚事实不是手抄常量**：测试用 `zl_pkg::load_chip("packages/chip/espressif/esp32s3")` 读**真芯片包**的
`[pin.*]`（与 `zl build` 同一个加载器），再喂给 `zl_mir::lower_units` —— 走的是 `zl build` 同一条
`parse → analyze → lower_units` 管线。

**过程中抓到的两个真 bug**（都是解释器/断言暴露的，不是"看代码猜"）：
1. `ENABLE_W1TS` 一开始写到了 **IO_MUX 基址**（0x6000_9030）—— 写轨迹断言显示地址差 0x5000；
2. `is_high` 的判零方向写反（`beqz` 当 `bnez` 用）—— 输入预设为 1 时 `is_high` 返回 0。

**仍未做 ✗**：UART/SPI/I²C/ADC、GPIO 开漏（要 `GPIO_PINn_PAD_DRIVER`）、PWM、`last_write`（仿真观测）；
以及 §27.3 列的窗口 ABI、乘除、变量移位、数组/记录、`every`/中断、`zl build` 分流、启动镜像。
**真板**：一次没跑过（无 S3 板子接线，§7.5 延后）。

**下一步**：继续 4.5 —— 把 `mir_lower::lower` 接进 `zl build` 的 `is_xtensa_isa` 分流
（能对 `--target espressif/xtensa-lx7` 出 Intel HEX），再继续 §7.4 的启动/镜像。

---

## 28 本轮进展（续）：**§7.3 第三批 —— Xtensa 后端接进 `zl build`** ✅（2026-10-28，项仍未完成）

### 28.1 做了什么

| 落点 | 内容 |
| --- | --- |
| `crates/zl/src/main.rs` | `is_xtensa_isa`（只看目标事实：`triple`/`arch` 以 `xtensa` 开头）；`Backend::Xtensa`（`--backend xtensa`）；**在生成 C 之前分流**到 `finish_xtensa_build`；`--emit-c`/`--run`/`--stats`/`--sign`/`--boot-chain` 一律 `E8003`；非 Xtensa 目标上显式 `--backend xtensa` 也 `E8003` |
| `finish_xtensa_build` | 芯片事实全来自芯片包：`[chip] flash_origin/ram_origin` → 镜像/`state` 起点、`[periph.gpio]/[periph.io_mux] base` → GPIO 事实、`[pin.*]` → 引脚；出 `app.hex`/`app.bin`/`app.lst`；HEX **写盘前自检**（记录校验和 ＋ 长度自洽）；报告里**点名"还不是能烧的应用镜像"**（缺启动/镜像头，§7.4）|
| `crates/zl-pkg` | `Chip` 新增 `periphs: HashMap<String, u32>`（解析 `[periph.*] base`，**芯片事实一份来源**，C 后端 `registers.h` 与自研后端用同一组数）；新增 `zl_pkg::port_index(letter)` —— 端口字母→索引（`A=0/B=1/…`）**唯一来源** |
| `examples/blink-s3/`（新，第 134 个包）| 端到端样本：`periph led: Gpio.Output on chip.gpio45` ＋ `high/low/high`；模块头写清生成的三步寄存器写与出处、以及"未验证" |
| `tools/check-packages` | 包数 133 → **134**（新示例）|

**顺手修的一个真 bug（端口索引 vs 字母）**：`zl_mir::Periph.pin.0` 存的是**端口索引**（A=0、B=1，与 C 后端 `zl_pins[].port` 同口径），而我在 GPIO 下译器里按**字母**比（`port as char`）。单测里喂的是字符码所以"过"了，真实管线一跑就报"端口字母 `\u{1}`"。修法不是打补丁，而是把映射抽成唯一来源 `zl_pkg::port_index` 并在 `zl build`、后端、测试三处共用。

### 28.2 证据（可复跑）

```
target/debug/zl build --release --target espressif/xtensa-lx7 examples/blink-s3/main.zl
已生成 target/zl-build/xtensa-release-blink-s3-main/app.hex（代码 60 B + 字面池 12 B = 72 B，20 条指令）
  镜像起点 0x42000000（字面池）｜代码起点 0x4200000C（4 字节对齐）｜fn main 入口 0x4200000C
  扁平镜像 …/app.bin（72 B，逐字节与 HEX 一致）｜Intel HEX：6 条数据记录 + EOF（记录自检 7/7 通过）
  指令清单 …/app.lst｜栈帧：main=0B
  ⚠ 还没有启动代码与 ESP 应用镜像头（docs/23 §7.4）⇒ 这张 HEX 不是能直接烧成 S3 应用镜像的那张；未验证 ✗

cargo test -p zl --test xtensa_build → 5 passed
  ① emits_hex_bin_and_lst_without_external_tools：**PATH 清空**也出产物；独立解析 HEX ⇒ 与 app.bin 逐字节相同；
     字面池前三个字 = [0x6000_4000(GPIO), 0x6000_9000(IO_MUX), 0x0000_1A00(MCU_SEL=1/DRV=2/IE=1)]；
     指令清单首地址 4200000C（池 12 B 后 4 字节对齐）
  ② rejects_incompatible_options：--emit-c/--run/--stats/--backend clang 全 E8003
  ③ refuses_non_xtensa_target：rv32imac + --backend xtensa ⇒ E8003
  ④ names_unsupported_constructs：`*` ⇒ E8002「二元运算」
  ⑤ names_the_chip_gap_for_other_chips：临时造一个非 S3 的 Xtensa 芯片包 ⇒ E8002「只对 ESP32-S3 取证过」
```

产物里的寄存器写序列（`app.lst` 逐条可核）：`IO_MUX(0x600090B8) ← 0x1A00` → `ENABLE1_W1TS(0x60004030) ← 1<<13`
→ `OUT1_W1TS(0x60004014) ← 1<<13` → `OUT1_W1TC(0x60004018)` → `OUT1_W1TS`。

### 28.3 未验证 / 未做 ✗

- **真板**：本机没有 ESP32-S3（§7.5 延后）⇒ 产物一次都没烧过、没跑过；
- **启动与镜像头**（§7.4）：ESP 应用镜像要 16 字节对齐 header（magic 0xE9 + segment 表 + entry）、
  `.data/.bss` 归零、二级引导 —— 今天这张 HEX 只是"映射地址处的代码 ＋ 字面池"，
  **报告里每次都点名**，不假装能烧；
- 窗口 ABI、UART/SPI/I²C/ADC、`* / %`、变量移位、数组/记录、`every`/中断。

**下一步**：4.5 剩下的最大一块其实与 ④ 的 7.4 连在一起 —— 继续 §7.4（S3 启动/镜像头），
或按 A 组顺序先做 ⑥ H3（8051 lowering）。**按清单顺序先做 ⑥**，§7.4 留作 ⑦。

---

## 29 本轮进展（续）：**H3 完成 —— ZL 源码 → 8051 机器码 → Intel HEX，`zl build --target stc/mcs51` 通了** ✅（2026-10-28）

### 29.1 修前的墙

`crates/zl-cgen-8051` 已有**自己的 IR**（`ir.rs`）与完整的编码/内存规划/Intel HEX（`emit.rs`/`asm.rs`/`hex.rs`，
手写 `blink8051`/`blink_uart8051` 两个 example 能出可烧的 HEX，USB-ISP 那条线 2026-10-20 在真板上验过）。
**缺的正是 H3**：没有 `zl_mir::Program → 8051 IR` 的下译 ⇒ `zl build --target stc/mcs51` 只能点名报错，
用户必须手写 Rust 才能出 HEX。

### 29.2 做了什么

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-8051/src/lower.rs`（新，~700 行含测试）| MIR → 8051 IR：`state`/`let` 标量（u8/u16/u32→点名）、`+ -`、常量 `<< >>`、六种比较、`if`/`while`/`loop`、`Gpio.Output`（high/low/set/toggle，端口取 `Periph.pin`）、`Uart.write`（UART1 字面量/单字节数组）、`every`（单个任务；**只在能装进 16 位重装数时**才做，24 MHz/1T 上限约 2.73 ms）、`not` 取反比较符、bool 局部当条件（`!= 0`）。不支持的构造一律 `E8002` 点名并写清原因 |
| `crates/zl-cgen-8051/src/emit.rs` | **时钟只在真正需要时才要求**：以前 `clock_hz == 0` 一律拒编，把"纯 GPIO、没有板级 `[clock]`"的程序挡在门外；现在只有 `every`/串口写才要时钟（`program_needs_clock`）|
| `crates/zl/src/main.rs` | 8051 从"点名报错"改成真分流：`is_8051_isa` → `finish_8051_build`（芯片包事实 / 下译 / 编码 / HEX 写盘前自检 / `app.hex`+`app.bin`+`app.lst` / 报告）；`--emit-c`/`--run`/`--stats`/`--sign`/`--boot-chain`/`--backend clang` 一律 `E8003`；非 STC8H8K64U 芯片点名"只取证过这颗" |
| `crates/zl-pkg` | `port_index` 支持**数字端口**（8051 的 `port = "0".."5"` → 0..5）—— 与 Xtensa 那轮抽出的唯一来源同一处，不另写一份 |
| `examples/blink-8051/`（新，第 **135** 个包）| 端到端样本：`periph led: Gpio.Output on chip.p3_4` ＋ `loop { led.toggle(); <软件空转> }`；模块头写清"没有精确周期/未验证" |
| `packages/target/stc/mcs51/target.toml`、`docs/22` H3、`docs/17` §39.1 | 状态从"未接线"改成"已接 + 真板仍未验证"，并写清子集边界 |

### 29.3 证据（可复跑）

```
zl build --release --target stc/mcs51 examples/blink-8051/main.zl
已生成 …/mcs51-release-blink-8051-main/app.hex（代码 126 B）
  扁平镜像 …/app.bin（126 B，逐字节与 HEX 一致）｜Intel HEX：8 条数据记录 + EOF（记录自检 9/9 通过）
  内存计划：DATA 18 B / 80 B｜XDATA 0 B｜时钟 0 Hz（本程序不需要时基）
  ⚠ 本批只做到「ZL 源码 → 8051 机器码 → Intel HEX」；这份产物一次都没在 STC8H8K64U 真板上跑过（未验证 ✗）

产物形状（app.lst 逐字节可核）：
  0000: 02 00 30        ← 复位向量 `LJMP 0030H`（main）
  …   : B2 B4          ← `CPL P3.4`（位地址 0xB0+4 = 0xB4；手册 §10.1 位寻址区）
     （ZL 的 `led.toggle()` 就编成这一条）

cargo test -p zl --test mcs51_build → 5 passed
  ① emits_hex_bin_and_lst_without_external_tools：PATH 清空也出产物；独立解析 HEX == app.bin；
     复位向量 LJMP 落在向量区之后；镜像里有 `CPL P3.4`（B2 B4）
  ② rejects_incompatible_options：--emit-c/--run/--stats/--backend clang 全 E8003
  ③ names_unsupported_constructs：u32 ⇒ E8002「u32」；函数定义/调用 ⇒ E8002「函数定义」
  ④ names_the_chip_gap_for_other_chips：临时造非 STC8H8K64U 芯片包 ⇒ E8002「只对 STC8H8K64U 取证过」
  ⑤ every_names_the_missing_board_clock：没有板级 [clock] 的 `every` ⇒ E8002「[clock]」

cargo test -p zl-cgen-8051 → 29 passed（原 25 + 下译 4 条：GPIO 三种形状 / state+let+while+loop / u32 与多函数点名 / every 的时钟与 16 位上限）
```

### 29.4 未做 / 未验证 ✗

- **真板**：这份 ZL 生成的产物**一次都没烧过**。`zl-stc-usb` 的 INIT/ERASE/WRITE 是 2026-10-20 用**手写**
  `blink8051` 验的（另一份产物），且协议**没有读回**命令 ⇒ "烧进去对不对"连间接证据都没有；
  `02` 后续块 ACK / `07` 收尾包语义仍只有手册参考代码与社区实现两处对照，**没有真板抓包**。
- **`every` 的软件分频**：周期 > 16 位重装上限（24 MHz/1T ≈ 2.73 ms）时本批点名不支持；
  0.5 s 闪灯要么等下一批做分频，要么写 ≤2 ms 的周期（但那样 ISR 会很频繁）。
- **8051 IR 本身没有的形状**：`u32`、乘除/取模、位运算、变量移位、数组/记录/字符串、函数调用、
  `Gpio.Input`、UART2、`break`/`continue`/`for`、多个 `every`、其它中断。
- `emit` 的每条编码都已有手册出处（crate 头写的），本批**没有新增编码**，只新增了下译层。

**下一步**：A 组只剩 ⑦ —— **§7.4 S3 启动/运行期 ＋ ESP 应用镜像头**（把 §27/§28 的 Xtensa
"代码 ＋ 字面池"变成能烧的应用镜像；真板仍没有）。

---

## 30 本轮进展（续）：**§7.4 完成 —— S3 启动垫片 ＋ ESP 应用镜像 ＋ esptool 逐字节对拍** ✅（2026-10-28，真板未验证 ✗）

### 30.1 修前 ⑦ 的两块空

`docs/23 §7.4` 要的是"S3 能启动的镜像"，而 §27/§28 的 Xtensa 产物只有"映射地址处的代码 ＋ 字面池"：
① 没有启动代码（谁设栈指针？谁清 `state`？谁进 `main`？）；② 没有 ESP 应用镜像头
（ROM/二级引导认的是带头/段表/校验和/SHA-256 的镜像，不是裸二进制）。

### 30.2 做了什么

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | `LowerTarget::startup`（新）：镜像布局变成 `j code_origin`（3 B）＋ 1 B 填充 ＋ 字面池 ＋ 启动垫片 ＋ 函数；垫片做「`a1 ← stack_top`（池里 `l32r`）→ `state` 逐字 `s32i 0` → `call0 main` → `j .` 自旋」；**入口 = 镜像起点**。带初值的 `state` 点名（要 `.data` 拷贝，未做）|
| `crates/zl/src/main.rs` | `finish_xtensa_build` 用芯片包 RAM 高端算栈顶、装启动垫片、调 `zl_esp_image::image::pack_segments` 出 `app.espimage.bin`（`chip_id=9`、IROM/DROM 窗口、MMU 页对齐均来自 `[image.esp_app]`）；报告写清"应用镜像已成型，但**缺二级引导/分区表，不能单独启动**、真板未验证" |
| `crates/zl/tests/xtensa_build.rs` | 新增 1 条端到端：**独立解析** `app.espimage.bin` 的头/段表/校验和/SHA-256（不复用打包器）；原有用例补启动垫片的入口/池布局断言 |
| `crates/zl-cgen-xtensa` 测试 | 新增 2 条：解释器**从 `entry` 跑整张镜像**（RAM 先抹 `0xAA`，断言 state 被清零后被 main 写成 7/8、`a1` = 给定栈顶、GPIO 写轨迹最后一条 `OUT1_W1TS`）；非零初值 state 点名 |

### 30.3 证据（可复跑）

```
zl build --release --target espressif/xtensa-lx7 examples/blink-s3/main.zl
  app.hex（代码 72 B + 字面池 16 B = 92 B，24 条指令）
  镜像起点 0x42000000（入口跳转 + 字面池）｜代码起点 0x42000014｜入口 0x42000000
  ESP 应用镜像 app.espimage.bin（65664 B：头 24 ＋ 2 段（1 段对齐填充）＋ 校验和/摘要；
      chip_id=9｜checksum 0xDB｜entry 0x42000000）
  ⚠ 应用镜像已成型，但缺二级引导/分区表 ⇒ 不能单独启动；无 S3 真板 ⇒ 未验证 ✗

cargo test -p zl --test xtensa_build → 6 passed（原 5 ＋ 新 1）
  esp_app_image_has_a_well_formed_s3_header_and_digest（独立解析）：
    magic 0xE9／段数 2／entry 0x42000000／chip_id=9／wp_pin=0xEE／append_digest=1；
    IROM 段数据与扁平 app.bin **逐字节相同**；
    校验和 = 0xEF 起逐字节 XOR（独立累加，与文件字节一致）；
    末尾 32 字节 = 前缀 SHA-256（独立 `zl_pkg::sha256` 复算）
cargo test -p zl-cgen-xtensa → 102 passed（+2：startup_shim_sets_sp_zeroes_state_and_calls_main、
    startup_names_nonzero_state_initialisers）
```

### 30.4 未做 / 未验证 ✗

- **不能单独启动**：S3 的 ROM 从 flash 偏移 0 取**二级引导**，二级引导再按**分区表**（app 默认
  `0x10000`）跳进应用镜像 —— 这两样本仓库不产出（要 ESP-IDF 的 bootloader 二进制）。
  所以这张 `app.espimage.bin` 是"应用镜像"，`esptool write_flash 0x10000` 也需要板上有匹配的
  二级引导/分区表；
- **`.data` 拷贝**未做：`state` 只能全零初值（点名）；
- **esptool `elf2image` 逐字节对拍**没做：本机 esptool 已不在（`/tmp/esptool_venv` 只剩空壳），
  也没有 S3 的 ELF 输入；改用"布局逐字段 ＋ 独立解析 ＋ 解释器跑整张镜像"（口径已写进 docs/23 §7.4）；
- **真板**：没有 S3 板子 ⇒ 一次都没烧过；
- 窗口 ABI、UART/SPI/I²C、乘除、数组/记录、`every`/中断仍属 §7.3 未做项。

### 30.5 本轮补齐：**与 esptool `elf2image` 逐字节对拍**（docs/23 §7.4 的验收口径）

新增 `tools/xtensa-elf2image-compare.py`：把扁平 `app.bin` 包成**最小 Xtensa ELF**
（ELF32 小端 / `e_machine = EM_XTENSA(94)` / 一个 `PT_LOAD` / `e_entry` = 装载地址 / 一个 `SHT_NULL`），
调 **esptool 4.7.0** 的 `elf2image --use_segments` 出参考镜像，再与本仓库 `zl-esp-image` 的产物逐字节比。
脚本在**没有 esptool 的环境里返回 77（跳过）**，端到端测试据此跳过而不是失败。

```
python3 tools/xtensa-elf2image-compare.py --flat …/app.bin --origin 0x42000000 \
  --ours …/app.espimage.bin --esptool-python /tmp/esp_venv/bin/python
✅ 逐字节相同：esptool elf2image（65664 B）== zl-esp-image（65664 B）；扁平镜像 92 B @ 0x42000000
```

**一个必须记下的坑**：esptool `elf2image` 缺省走 ELF 的**节**（`cmds.py:1012`：`image.segments =
e.segments if args.use_segments else e.sections`）。这份最小 ELF 只有 `PT_LOAD`、没有 PROGBITS 节 ⇒
不加 `--use_segments` 会得到一张 **64 字节、0 段**的"镜像"（它没坏，是输入口径不同）。第一次对拍就是这么错的。

### 30.6 本项结论

§7.4 的验收口径（"出 S3 镜像，与 esptool 的 `elf2image` 逐字节对拍"）**已满足**；
`state` 清零与栈顶初始化由启动垫片完成。**真板未验证 ✗**（没有 S3 板子）。
**本项之外另立**（不影响本项验收）：二级引导 + 分区表产物（要 ESP-IDF bootloader 二进制）、
非零初值 `state` 的 `.data` 拷贝。

**下一步**：A 组只剩 **⑤ §7.3 Xtensa 下译的余项**（窗口 ABI、UART/SPI/I²C/ADC、`* / %`、
变量移位、数组/记录、`every`/中断）。下一轮继续 ⑤。

---

## 31 本轮进展（续）：**§7.3 第四批 —— Xtensa UART 输出** 🟡（2026-10-28，项仍未完成）

### 31.1 做了什么

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | `UartFacts`（**每个偏移都有 TRM 出处**：UART0 基址 p.408、`UART_FIFO_REG` 0x0000 写即推字节 p.928、`UART_STATUS_REG` 0x001C 且 `TXFIFO_CNT` bits 25:16 p.961、TX 脚 GPIO43 IO_MUX Function 0 p.494）；`console.write("…")`/`write([u8])` 在**语句位置**下译成"每字节：读 STATUS → 取 TXFIFO_CNT → `bge` 等空间 → `movi` 字节 → `s8i` 写 FIFO"；`fn main` 入口给 TX 脚写 IO_MUX（`MCU_SEL=0`/`DRV=2` = 0x800）|
| `encode.rs` | 新增 `S8i` 变体（`isa::s8i` 本来就有、带 `InstructionsRRI8.tex:40` 行号）|
| 解释器 | 支持 `S8I` 解码执行；写 UART FIFO 的字节进 `uart_out`（测试断言"串口到底发了什么"）|
| `examples/blink-s3/main.zl` | 加 `periph console: Uart(baud = 115_200) on chip.u0txd` ＋ 首行 `console.write("S3-OK\r\n")` |
| `packages/chip/espressif/esp32s3/chip.toml` | **修一个真数据错**：`u0txd`/`u0rxd` 的能力名写成了 `Uart.Tx`/`Uart.Rx`，而 `spec/stdlib.json` 的 Uart 族只有裸名 `Uart` ⇒ HIR 的能力检查（`E9010`）**永远匹配不上**，这块板子的 UART 引脚根本绑不上。改成 `Uart`，方向写进注释 |

### 31.2 顺手抓出来的三个真 bug（都是"跑起来对不上"暴露的）

1. **`isa::srli` 静默截断**：SRLI 的移位字段只有 **4 位**（0..=15），而实现断言 `sh < 32` 又 `& 0x0F`
   ⇒ `srli 16`（取 UART `TXFIFO_CNT` 必须右移 16）被编成"不移位"。改成断言 0..=15，并在
   下译器里把 16 拆成两次；`mir_lower` 的 UART 轮询测试（预置 FIFO=100 ⇒ 必须等）当场抓住。
2. **`ty_supported(..)?` 静默失败**：类型不支持时**不推诊断**直接返回 `None`，`?` 让整个函数
   悄悄停在下译中途（`let b: u8` 会得到"少了写操作"的半成品、`lower()` 还返回 Ok）。改成
   `ty_check()`（点名 `E8002`），并给 `function()` 的语句循环加"失败但没诊断 ⇒ 内部不变量"兜底。
3. **ESP 镜像的段补齐**：esptool 的 `ImageSegment.__init__` 对**真段**（addr != 0）做
   `pad_to_alignment(4)`，我们没做 ⇒ 代码长度不是 4 的倍数时（265 B）镜像与
   `esptool elf2image` **不一致**（esptool 写 268 B 段长、我们写 265）。在 `pack_segments`
   的入口统一补零，并把原来"esptool 同样拒绝非 4 倍数"的测试与注释改正。

### 31.3 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → 105 passed（+5：UART 三形状/FIFO 忙时等待/u8 点名回归）
  uart_write_pushes_bytes_and_configures_the_tx_pin：解释执行后 TX 上收到 "S3-OK\r\n"；
    IO_MUX_GPIO43（0x6000_90B0）= 0x800（Function 0）；7 个字节 ⇒ 7 次 FIFO 写
  uart_write_waits_while_the_tx_fifo_is_busy：预置 TXFIFO_CNT=100 ⇒ 200 步内一个字节都不写；
    清 0 后继续跑 ⇒ 收到 "AB"（轮询真在等）
  unsupported_byte_types_are_named_not_skipped：`let b: u8` ⇒ E8002 点名，不再静默跳过

zl build --release --target espressif/xtensa-lx7 examples/blink-s3/main.zl
  代码 237 B + 字面池 24 B = 265 B（79 条指令）；ESP 应用镜像 65840 B（chip_id=9｜checksum 0xA3）

tools/xtensa-elf2image-compare.py …（esptool 4.7.0）
✅ 逐字节相同：esptool elf2image（65840 B）== zl-esp-image（65840 B）；扁平镜像 265 B @ 0x42000000
cargo test -p zl --test xtensa_build → 7 passed（镜像里能找到 `movi aX,'S'` ＋ `s8i`）
cargo test -p zl-esp-image → 30 passed（新增：非 4 倍数段被补零而不是拒绝）
```

### 31.4 未做 / 未验证 ✗

- **UART 只做 TX 字节输出**：接收/RX 环、`take_line`、`flush`、`.baud()` 运行期改速率都点名不支持；
  **波特率/时钟配置不做**（`UART_CLKDIV` 依赖 APB 时钟，假设 ROM/二级引导已把 UART0 配成日志波特率）；
- 真板：没有 ESP32-S3 ⇒ 串口输出**没在真板上看见过**（`未验证 ✗`）；镜像仍不能单独启动（缺二级引导/分区表）；
- 窗口 ABI、SPI/I²C/ADC、`* / %`、变量移位、数组/记录、`every`/中断仍是 §7.3 余项。

**下一步**：继续 ⑤ —— `* / %`（LX7 的 MUL/DIV 要先从完整 ISA RM 取证）或窗口 ABI。

---

## 32 本轮进展（续）：**§7.3 第五批 —— 运行期移位 ＋ 越界 trap** 🟡（2026-10-28，项仍未完成）

### 32.1 做了什么

| 落点 | 内容 |
| --- | --- |
| `isa.rs` / `encode.rs` | 新增 `ILL` 常量（**RM p.382**：全 24 位 0，"guaranteed to raise an illegal instruction exception in all implementations"）与 `Ssl`/`Ssr`/`Sll`/`Srl`/`Sra` 五个变体（编码函数本来就有，带 `InstructionsRRR.tex:26/28/31/35/36` 行号）|
| `mir_lower.rs` | MIR 的 `<<`/`>>` 右操作数**不是常量**时走 `eval_shift_var`：`SSL n`（SAR ← 32−n）＋ `SLL` 左移 / `SSR n`（SAR ← n）＋ `SRL`（u32）或 `SRA`（i32）；**`n >= 32` 编 `ILL`**（`docs/04` L112：运行期 trap）；**`n == 0` 跳过**（`SSL 0` 会把 SAR 设成 32，而 RM p.548 原文对 SAR > 32 的 SLL 结果称"undefined"）|
| 解释器 | 加 `SAR` 寄存器；支持 `SSL/SSR/SLL/SRL/SRA` 解码执行；**全零字 = ILL ⇒ 报 `trap: ILL`**（不当普通指令继续跑）|

### 32.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → 108 passed（+3）
  runtime_shifts_match_the_language_semantics：
    1u32 << (1+2) = 8；256u32 >> (2+2) = 16（逻辑）；5u32 << 0 = 5（跳过路径）；
    (0-8) as i32 >> 1 = -4（算术右移，state 里读回 0xFFFF_FFFC）
  runtime_shift_out_of_range_traps_via_ill：
    镜像里确有 `ILL`（全零指令字）；移位量 32 时解释器报 "trap: ILL"
  ill_is_all_zero_bits：ILL = 0、24 位小端 [0,0,0]
```

### 32.3 未做 / 未验证 ✗

- **没有异常向量/处理器**：`ILL` 在真机上会触发非法指令异常，但本批不安装异常处理器 ⇒
  具体去向由芯片 ROM 决定（不是"静默继续"）。trap 的**行为**因此只保证"不会编出错码继续跑"；
- 真板：没有 S3 ⇒ 一次没跑过；
- `*` / `%` / `/`、数组/记录、`every`/中断、窗口 ABI、SPI/I²C/ADC、UART 读仍是余项。

**下一步**：继续 ⑤ —— 窗口 ABI（`retw`/`callx8` 编码取证）或数组/记录。

---

## 33 本轮进展（续）：**§7.3 第六批 —— 软件乘法** 🟡（2026-10-28，项仍未完成）

### 33.1 做了什么（以及**为什么不用硬件乘**）

| 落点 | 内容 |
| --- | --- |
| `mir_lower.rs` | MIR 的 `*` / `*%` 编成 `call0 __zl_mul`：`__zl_mul` 是**软件乘助手**（32 次 shift-add，只发一次、放镜像末尾、4 字节对齐），CALL0 ABI：`a2 × a3` 低 32 位 → `a2`；只用基础 ISA（`add/slli/srl/ssr/and/addi/beqz/bnez/ret`）|
| 解释器/测试 | 解释执行验证 u32/i32/回绕三种情形 |

**为什么不用 `MULL`**：Xtensa 的 32 位整数乘是**可选配置项**（ISA RM §4.3.5「32-bit Integer Multiply Option」；
`MULL` 编码在 RM p.474）。"ESP32-S3 这颗 LX7 到底有没有开这个选项"——S3 Datasheet 与 TRM 都**没写**，
仓库里的 LX Handbook 只讲"选项是什么"不讲"这颗核开了哪些"。**没有出处 ⇒ 不写硬件乘**，用基础 ISA 软件乘。

### 33.2 过程中抓到的一个真 bug（死循环）

`__zl_mul` 走 `call0` ⇒ **`a0`（返回地址）被改写**。而 Xtensa 的 prologue 只在
`body_has_call(...)` 为真时才保存 `a0`，那个函数只数 `Expr::Call` **不数乘法** ⇒ 含 `a * b` 的
`fn main` **不保存 a0**，最后的 `ret` 跳到 `__zl_mul` 的返回地址继续执行后面的代码 ——
解释器跑 10 万步不结束。修法：`expr_has_call` 把 `Mul`/`MulWrap` 也算"有调用"。

### 33.3 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → 109 passed（+1）
  multiplication_uses_the_software_helper_and_is_exact：
    12345u32 * 6789u32 = 83,811,405；0 * u32::MAX = 0；
    65536 * 65536 低 32 位 = 0（`*` 与 `*%` 一样只看低 32 位）；
    (-7) * 6 = -42（i32）
```

### 33.4 未做 / 未验证 ✗

- **`/` `%` 仍未接**（除法要软件实现：无符号比较/长除法；且 ZL 语义是"向零截断 + 除零 trap"）；
- **真板**：没有 S3 ⇒ 一次没跑过；软件乘的**周期数**也没实测（只是"语义对"）；
- 窗口 ABI、SPI/I²C/ADC、数组/记录、`every`/中断、UART 读仍是余项。

**下一步**：继续 ⑤ —— 软件除法/取模（带除零 trap），或窗口 ABI。

---

## 34 本轮进展（续）：**§7.3 第七批 —— 软件除法/取模 ＋ 除零 trap** 🟡（2026-10-28，项仍未完成）

### 34.1 做了什么

| 落点 | 内容 |
| --- | --- |
| `encode.rs` | 新增 `Beq`/`Bne`（长除法要比较两个寄存器；`isa::beq/bne` 本来就有，带 `InstructionsRRI8.tex:17/30` 行号）|
| `mir_lower.rs` | 两个**软件除法助手**：`__zl_udivmod`（32 次移位-减；**用 r 的 bit31 当进位**避免 33 位比较；`b >= 2³¹` 时走专门分支）→ 商 `a2`、余 `a3`；`__zl_sdivmod`（取符号 → 绝对值 → 调无符号 → 商取 `sa^sb`、余取被除数符号，**符合 docs/04「向零截断、`%` 符号跟随被除数」**）。**除数为 0 ⇒ `ILL` trap**（docs/04 L111）。常量除零在下译期点名（不发助手）|
| 解释器 | 支持 `BEQ/BNE` 解码（配合已有的 ILL trap 语义）|

### 34.2 过程中抓到的一个真 bug

`__zl_sdivmod` 自己有一条 `call0 __zl_udivmod` —— 而 `call0` 会**改写 `a0`**。我没在 sdivmod 里保存自己的 `a0`，
于是它的 `ret` 跳回**自己内部的地址**（解释器：10 万步死循环）。修法：sdivmod 进/出各存/恢复 `a0`
（16 字节帧，保持 ABI 对齐）。**同一类坑第二次出现**（上一轮是"`*` 走 call0 而 main 不存 a0"）——
这次把它写进 PROGRESS，提醒"任何新增 `call0` 都要检查 a0 保存链"。

### 34.3 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → 112 passed（+3）
  unsigned_division_and_remainder_are_exact：
    100/7=14、100%7=2；u32::MAX/3=1431655765、%3=0；2^31/3=715827882、%3=2
  signed_division_truncates_toward_zero_and_remainder_follows_dividend：
    -7/2=-3、-7%2=-1；7/-2=-3、7%-2=1；-7/-2=3、-7%-2=-1
  division_by_zero_traps：u32 的 `/`、i32 的 `%` 除零都报 "trap: ILL"
cargo test -p zl --test xtensa_build → 7 passed
esptool 对拍：✅ 逐字节相同（65840 B == 65840 B，现有产物字节未变）
```

### 34.4 未做 / 未验证 ✗

- **真板**：没有 S3 ⇒ 一次没跑过；软件除法的**周期数**（32 次迭代 × 每迭代约 12 条指令）没实测；
- `INT_MIN / -1` 的溢出按 32 位回绕（RM 对 QUOS 也是"不检测"；ZL 规范没写，登记在案）；
- 窗口 ABI、SPI/I²C/ADC、数组/记录、`every`/中断、UART 读仍是余项。

**下一步**：继续 ⑤ —— 窗口 ABI（`retw`/`callx8` 编码取证）或数组/记录。

---

## 35 A 组收官：7 项逐条核验（2026-10-28）

> 这是 `docs/22` 未完成清单 **A 组**的收尾核验：每一项都给出**可复跑的判据**与**如实登记的未验证项**。
> 原则没变：**不许假实现、没有出处不写、没真板写未验证**。

| # | 项 | 状态 | 判据（可复跑） | 未验证 / 本项之外 |
| --- | --- | --- | --- | --- |
| ① | `docs/23 §7.1` **`delay_us`**（GD32VF103 ＋ AVR）| ✅ | `cargo test -p zl-cgen-avr`（47 条）；`hal_gd32vf103` 夹具 51 条断言（假 SysTimer 的延时累计/逐次序列）；blink-uno `app.hex` MD5 与改前一致 | GD32 真板延时未用示波器测；8051 的延时归 ⑥（仍未做）|
| ② | `§7.2` **SWD 主机示例** | ✅ | `cargo test -p zl --test swd_master_gd32vf103`（3 条：镜像形状、宿主逐字节对拍 `zl_swd`、协议常量）| 真板上未接 SWD 从机（本机没有第二块 GD32VF103）|
| ③ | **Y7**（`docs/16` ＋ `docs/18` 复核）| ✅ | `check-docs` ＋ 两份文档的逐条修订；`docs-site` 重生成；`E8002` 用法核对 | —— |
| ④ | **H9** GD32VF103 逐字节回显 | ✅ | `cargo test -p zl --test gd32_uart_echo`（3 条：宿主 RX 环 8 条语义、产物符号、零行为变化）；`gd32vf103-hello` 的 `app.bin` 逐字节不变 | **真板 `--echo 100×64B` 未跑**（没有第二块板）；其它芯片的 USART 中断源未取证 |
| ⑤ | `§7.3` **Xtensa MIR 下译** | ✅ | `cargo test -p zl-cgen-xtensa`（112 条）；`cargo test -p zl --test xtensa_build`（7 条）；`tools/xtensa-elf2image-compare.py`（与 esptool 4.7.0 **逐字节相同**）| **真板未验证**；本项之外：窗口 ABI、SPI/I²C/ADC、数组/记录、`every`/中断、UART 读、`state` 非零初值 |
| ⑥ | **H3** `stc/mcs51` 下译接进 `zl build` | ✅ | `cargo test -p zl-cgen-8051`（29 条）；`cargo test -p zl --test mcs51_build`（5 条：产物形状、`CPL P3.4`、选项/芯片/时钟点名）| **真板未验证**（USB-ISP 链路验过的是手写 blink8051，且协议无读回）；`02`/`07` 语义无真板抓包 |
| ⑦ | `§7.4` **S3 启动/镜像** | ✅ | `cargo test -p zl --test xtensa_build`（镜像头/段表/校验和/SHA-256 独立解析 ＋ esptool 对拍）；解释器从 `entry` 跑整张镜像（栈顶/`state` 清零/GPIO 写轨迹）| **真板未验证**；本项之外：二级引导/分区表产物、`state` 非零初值、`.data` 拷贝 |

### 35.1 总门禁（本轮最后一次全量跑）

```
check-packages        135 个包结构合规 / 65 个能编译 / 无空壳目录
check-assertions      100 个文件 / 1527 条测试函数 / 0 高置信弱断言
check-docs            ✓ ｜ check-doc-status 75 页 ✓ ｜ gen-docs-site --check EXIT=0
check-stdlib-methods  143 项 ✓ ｜ check-shared-facts 11 条 ✓
clippy --workspace --all-targets -D warnings → 0
```

### 35.2 如实说明：这个"完成"的边界

- **真板**：① 的第二块 GD32VF103、④ 的 `--echo`、⑤/⑦ 的 ESP32-S3、⑥ 的 STC8H 上电运行 —— **全部没有**。
  所有涉及硬件的结论都停在"产物 ＋ 离线语义/结构验证"，并在各节标 `未验证 ✗`；
- **`zl-sim` 未实现**：`§7.3` 原文的"与 `zl-sim` 对拍"用**独立解码器的宿主解释器**替代（口径调整已写进 docs/23 §7.3）；
- **B 组**（窗口 ABI、SPI/I²C/ADC、数组/记录、`every`/中断、UART RX、`.data` 初值）是**后续增强**，
  不是 A 组的验收条件；它们不影响"7 项完成"的判定，但会继续按 `docs/22` 的 B 组清单推进。

---

## 36 本轮进展（续，**不需要真机**）：S3 分区表产物（`partitions.bin`）✅（2026-10-29）

### 36.1 做了什么

`docs/23 §7.4` 的余项里"分区表产物"这一件**不需要真板也不需要外部二进制**，本轮补上：

| 落点 | 内容 |
| --- | --- |
| `packages/chip/espressif/esp32s3/chip.toml` | 新增 `[boot.idf]`（分区表偏移 `0x8000`、占 1 个扇区、app/data 对齐）＋ `[boot.idf.partition.{nvs,phy_init,factory}]`（IDF 默认单 app 表三条；factory 1 MB）。事实出处写在段注释里：ESP-IDF v5.1.4 的 `Kconfig.projbuild` / `partitions_singleapp.csv` / `gen_esp32part.py` / `api-guides/startup.html`。**不写 `bootloader_*`** —— S3 的二级引导产物没有入库，`--boot-chain` 会照 `boot_chain_complete()` 点名缺它 |
| `crates/zl/src/main.rs` | 把原来内嵌在 C3 `--boot-chain` 里的"条目 → 打包 → 读回校验"抽成 **`pack_boot_partition_table(&ChipBootIdf, flash_len)`**（**一处实现两处用**，两边口径不会漂）；`finish_xtensa_build` 在有 `[boot.idf]` 时产出 `partitions.bin`，报告里打印条目/偏移/读回复算的 MD5，并**点名真正缺的那一件**（二级引导）|
| `crates/zl/tests/xtensa_build.rs` | 新增 `s3_partition_table_is_packed_and_matches_gen_esp32part`：独立按 `gen_esp32part.py` 的 `<2sBBLL16sL` 解三条目、核 MD5 条目与 `0xFF` 补齐、用内核解析器读回，然后**与官方 `gen_esp32part.py`（入库副本）逐字节对拍** |

### 36.2 证据（可复跑）

```
zl build --release --target espressif/xtensa-lx7 examples/blink-s3/main.zl
  分区表 target/zl-build/xtensa-release-blink-s3-main/partitions.bin（3072 B：3 条 ＋ MD5 条目；
    放在 Flash 0x8000，读回复算 MD5 = f4ad4f4538564b5d7435b62c75b69524）
    ｜nvs@0x9000/0x6000、phy_init@0xF000/0x1000、factory@0x10000/0x100000

cargo test -p zl --test xtensa_build s3_partition_table -- --nocapture
  ✓ S3 分区表与 gen_esp32part.py 逐字节相同（3072 字节）
cargo test -p zl --test esp_boot_chain      → 4 passed（C3 的 --boot-chain 重构后仍与官方对拍相同）
cargo test -p zl-pkg                        → 54 passed（S3 芯片包新段可解析）
```

### 36.3 未做 / 未验证 ✗

- **二级引导产物**：S3 的 bootloader 二进制没有入库（要 ESP-IDF 编出来的，带许可证与 SHA-256 记录才能像 C3 那样用）
  ⇒ 现在还拼不出"可烧整片镜像"；报告里已点名；
- 真板：没有 S3 ⇒ 分区表**没有在真板上被二级引导读过**（未验证 ✗）；
- 分区表条目内容"对不对"仍是 IDF 默认单 app 表的抄录（出处见芯片包），不是按用户工程自定义的
  （自定义分区表属后续：`zl.toml` 的 `[partitions]` 段）。

**下一步（仍不需要真机）**：Xtensa 结构补全（数组/`every`/UART 接收）、`zl-sim` 最小执行器、或 C3 `--boot-chain` 的自定义分区表。

---

## 37 本轮进展（续，**不需要真机**）：清单一致性补正（Y7 状态、A 组登记）✅（2026-10-29）

### 37.1 查出什么

`docs/22` 是"未做项索引"，**已完成项要在自己那一行改状态**（已有 D4/T2/T3/X1/Y5/Y6/H9/H10 的先例）。
A 组收官时漏了一处：**Y7（`docs/16` 与 `docs/18` 复核）2026-10-28 就完成了，`docs/22` 里却还写着"未开始"**
——这是"文档说有、台账说没有"的典型漂移（门禁抓不到：`check-docs` 只查格式与链接，不核对
"这一项到底做完没有"）。

### 37.2 改了什么

| 落点 | 内容 |
| --- | --- |
| `docs/22` Y7 行 | 状态 `未开始` → **已完成（2026-10-28）**，补一条长"完成情况"：`docs/16` 的 1 处事实错误（溢出/越界/未初始化读是 **trap/编译错误**的已定义语义，不是 UB）＋ 2 处过期（`as` 已支持、来源/产物名按工具实测改成 10 条）；`docs/18` §5.2 三条"待做"其实早已完成（改准）、第 4 条真没做 ⇒ DWT 三条契约 A1/A2/A3 已补进 `drivers.h`；`drivers.h` 改动全是注释 ＋ `clang -E` 零行为变化证明；顺带修掉 `gen-docs-site.py --check` 对设计/规范文档不生效的门禁漏洞 |
| `docs/22` 顶部 | "最后核对"改成 **2026-10-29**，写明本批只做 Y7 状态补正 ＋ S3 分区表（后者在 §36，不在本文件重复列）|
| `docs/21` §8 T6 | 历史报告**不改原文结论**，只在表末加一条 **T6 补记（2026-10-29）** 指向 `PROGRESS.md §25` 与 `docs/22` Y7 |

### 37.3 证据

```
python3 tools/check-docs.py docs                       → 全部检查通过
python3 tools/gen-docs-site.py --check                 → EXIT=0（改完已重生成站点副本）
python3 tools/check-doc-status.py                      → 75 个页面通过
grep "Y7" docs/22-未做但预期要做.md                     → 状态行 = 已完成（2026-10-28）
```

### 37.4 说明

本轮**没有改代码**（只改文档与清单状态），所以没有新增测试；门禁与测试数字与 §36 相同。
真正的"新能力"进展见 §36（S3 分区表）。**下一步（仍不需要真机）**：自定义分区表
（`zl.toml [partitions]`）、Xtensa 数组/`every`、或 AVR H4 的 SPI/I²C/ADC。

---

## 38 本轮进展（续，**不需要真机**）：自定义分区表（`--partitions <file.csv>`）✅（2026-10-29）

### 38.1 做了什么

| 落点 | 内容 |
| --- | --- |
| `crates/zl-esp-image/src/boot_chain.rs` | 新增 **`parse_partition_csv`**：按 ESP-IDF `gen_esp32part.py` 的 CSV 口径解析（`name, type, subtype, offset, size[, flags]`；注释/表头行；`K`/`M` 后缀；subtype 名字表 `factory/ota/phy/nvs/coredump/nvs_keys/efuse/fat/spiffs` 或数字）。错误**逐行点名**（列数、type、subtype、offset/size、size=0）|
| `crates/zl/src/main.rs` | 新 CLI：**`zl build --partitions <file.csv>`**；`load_custom_partitions` 做三条构建期检查（**不许压在分区表自身区间、条目不许重叠、不许越过板载 Flash 容量**）；`pack_boot_partition_table` 增加 `custom` 分支（自定义表按芯片包对齐规则打包，仍读回复核）；S3 报告点名来源（`来自 --partitions …`）；给了 `--partitions` 但芯片包没有 `[boot.idf]` ⇒ `E8004` 点名，不静默忽略 |
| `crates/zl/tests/xtensa_build.rs` | 新 e2e `custom_partition_csv_overrides_the_chip_default_table`：自定义 4 条表 → 报告点名来源与条目 → **同一份 CSV 交官方 `gen_esp32part.py` 逐字节相同** → 重叠坏表被 `E8004` 拒 |

### 38.2 证据（可复跑）

```
zl build --release --target espressif/xtensa-lx7 --partitions target/zl-e2e/s3-custom.csv examples/blink-s3/main.zl
  分区表 …（3072 B：4 条 ＋ MD5 条目；放在 Flash 0x8000；MD5 = 5e6e5482132f96d06e93e6891f2e4ab1）
  ｜来自 `--partitions target/zl-e2e/s3-custom.csv`｜nvs@0x9000/0x4000、otadata@0xD000/0x2000、
    phy_init@0xF000/0x1000、factory@0x10000/0x100000

cargo test -p zl --test xtensa_build custom_partition -- --nocapture
  ✓ 自定义分区表与 gen_esp32part.py 逐字节相同（3072 字节）
cargo test -p zl-esp-image            → 32 passed（+2：CSV 解析、CSV→打包读回）
cargo test -p zl --test xtensa_build  → 9 passed
cargo test -p zl --test esp_boot_chain→ 4 passed（C3 引导链未回归）
```

### 38.3 未做 / 未验证 ✗

- C3 的 `--boot-chain` 路径**还没接** `--partitions`（`pack_boot_partition_table(..., None)`）——
  下一轮接上（同一处实现，改动很小）；
- 真板：没有 S3 ⇒ 自定义表**没被真实二级引导读过**（未验证 ✗）；
- 分区表 CSV 的 `flags` 只解析不参与语义（加密标志位属于 Flash 加密，未做）；
- 二级引导产物仍缺（要 ESP-IDF 的 bootloader 二进制）⇒ 仍拼不出可烧整片镜像。

**下一步（仍不需要真机）**：C3 引导链接 `--partitions`、Xtensa 数组/`every`、AVR H4 SPI/I²C/ADC。

---

## 39 本轮进展（续，**不需要真机**）：`--partitions` 接到 C3 引导链 ＋ 缓存键修正 ✅（2026-10-29）

### 39.1 做了什么

§38 留下的"C3 的 `--boot-chain` 还没接 `--partitions`"这一件补齐：

| 落点 | 内容 |
| --- | --- |
| `crates/zl/src/main.rs` | ① `BootChainRequest` 新增 `partitions`，CLI 的 `--partitions` 原样带进去；② `make_boot_chain_artifacts` 增加参数，打包前调**同一个** `load_custom_partitions`（压表/重叠/越界三条检查一处实现两处用）；③ **缓存键修正**：`variant` 里加 `partitions=…` —— 否则"改了 CSV 但 ELF 没变"会复用旧合并镜像（这是"能烧但分区表是旧的"这类经典坑）|
| `crates/zl/tests/esp_boot_chain.rs` | `build_with_chain` 支持附加参数（3 个旧调用点补 `&[]`）；新增 `custom_partition_csv_applies_to_the_c3_boot_chain`：C3 引导链 + 自定义 4 条表 → 断言合并镜像 0x8000 处就是自定义表（**不是**默认三条）→ 与官方 `gen_esp32part.py` 同一份 CSV **逐字节相同** |

### 39.2 证据（可复跑）

```
cargo test -p zl --test esp_boot_chain → 5 passed（+1）
cargo test -p zl --test esp_boot_chain custom_partition -- --nocapture
  ✓ C3 引导链的自定义分区表与 gen_esp32part.py 逐字节相同
cargo test -p zl --test xtensa_build   → 9 passed（S3 线未回归）
```

### 39.3 未做 / 未验证 ✗

- 真板：C3 的 `--partitions` 合并镜像**没有烧过**（本机 C3 板在 docs/19 里可用，但本轮是离线工作，未上板；
  未验证 ✗）；
- S3 的二级引导产物仍缺 ⇒ S3 仍拼不出可烧整片镜像；
- CSV 的 `flags` 只解析不参与语义（Flash 加密标志未做）。

**下一步（仍不需要真机）**：Xtensa 数组 / `every`、AVR H4 的 SPI/I²C/ADC、或 `zl-sim` 最小执行器。

---

## 40 本轮进展（续，**不需要真机**）：Xtensa `Uart.write_line`（自动 CRLF）✅（2026-10-29）

### 40.1 做了什么

`§7.3` 的 UART 输出之前只认 `write`；本轮补 **`write_line`**：按 `spec/stdlib.md` 的 G1 收口口径
（语言层行结束符是 **`\r\n`**，不是单个 `\n`）在字节列表后追加 CRLF，仍然逐字节走
"轮询 `TXFIFO_CNT` → `s8i` 写 `UART_FIFO`"的同一条路径。

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | 语句位置的 Periph 分派同时接受 `write` / `write_line`；`uart_write_stmt` 加 `line` 参数（追加 `\r\n`）；表达式位置的点名文案同步成 "只做语句位置的 `write`/`write_line`" |
| 测试 | 新 `uart_write_line_appends_crlf_like_the_other_runtimes`：解释执行后 TX 上收到的字节流必须正好是 `OK\r\n`，且 FIFO 写次数 = 4（逐字节推）|

### 40.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → 113 passed（+1）
  uart_write_line_appends_crlf_like_the_other_runtimes：
    write_line("OK") ⇒ TX 上 "OK\r\n"（4 字节），FIFO 写 4 次
cargo test -p zl --test xtensa_build → 9 passed（示例产物未变）
```

### 40.3 未做 / 未验证 ✗

- 真板：没有 ESP32-S3 ⇒ `write_line` 的 CRLF **没在真板串口上看过**（未验证 ✗）；
- `take_line` / `read` / `rx_len` 等接收方向仍不支持（要 `Option`/`Empty` 类型下译，属后续）；
- 波特率/时钟仍不碰（假设 ROM/二级引导配好 UART0）。

**下一步（仍不需要真机）**：Xtensa 接收方向需要 `Empty`/`Option` 下译；或数组；或 AVR H4。

---

## 41 本轮进展（续，**不需要真机**）：Xtensa `state` 非零初值（`.data` 拷贝）✅（2026-10-29）

### 41.1 做了什么

`§7.3`/`§7.4` 一直挂着的"`state` 非零初值要 `.data` 拷贝"本轮落地。

做法（比"从 Flash 搬一张表"简单，且**不依赖二级引导**）：启动垫片本来就是
"设栈顶 → 整块清零 state → call0 main"；现在在清零循环之后**把非零字段逐个写回**：

```
l32r a1, <栈顶>
l32r a8, <state_base>
movi a9, 0
movi a10, <state 字数>
loop:  s32i a9, a8, 0 ; addi a8, a8, 4 ; addi a10, a10, -1 ; bnez a10, loop
l32r a8, <state_base>          ; 重新取基址（上面被 +4 走掉了）
movi/字面池 a9, <初值 1> ; s32i a9, a8, <off1>
…（每个非零字段两条）
call0 main
spin: j spin
```

* 只收**标量常量**初值（`u32`/`i32`/`bool`；`Init::Scalar`）；记录/数组/联合初值继续 `E8002` 点名；
* 初值顺序按 `state` 字段序，偏移 = 下标 × 4（与该后端的 state 布局同一处来源 `state_index`）；
* **不需要 Flash 表、不需要 RAM 段** ⇒ 不依赖二级引导是否加载 RAM 段（这很关键：S3 的二级引导产物还没有）。

### 41.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → 113 passed（+1，另一条"非零初值必须被点名"的旧测试正好反转成新测试）
  startup_applies_nonzero_state_initialisers：
    state S = { a: u32 = 42, b: u32 = 0, c: i32 = -7, d: bool = true }，main 里把 b 改成 1
    解释执行后读回：a=42、b=1、c=0xFFFFFFF9（-7）、d=1 ✓
cargo test -p zl --test xtensa_build → 9 passed（示例无 state 初值 ⇒ 产物未变）
```

### 41.3 未做 / 未验证 ✗

- 真板：没有 ESP32-S3 ⇒ 初值写入**没在真板上跑过**（未验证 ✗）；
- 只收标量常量初值；记录/数组/联合初值、以及**非 `state` 的全局数组**仍点名；
- state 字数 > 2047 时启动垫片清零循环要先分块（继续点名，未做）。

**下一步（仍不需要真机）**：Xtensa 数组、`every`（CCOUNT 协作式调度）、AVR H4 的 SPI/I²C/ADC。

---

## 42 本轮进展（续，**不需要真机**）：应用镜像 vs app 分区大小判据 ✅（2026-10-29）

### 42.1 做了什么

上一轮把 `--partitions` 接到两条引导链之后，留下一个真实的坏产物空间：**分区表说 app 只有 4 KB，
而应用镜像 64 KB** —— 之前会照样产出"能烧、但烧上去只能跑一半"的合并镜像/分区表。本轮补上判据：

| 落点 | 内容 |
| --- | --- |
| `crates/zl/src/main.rs` | ① S3 路径：`finish_xtensa_build` 记下 `app.espimage.bin` 的长度，在写 `partitions.bin` **之前**与 app 分区大小比较，装不下 ⇒ `E8004` 点名（镜像字节数 / 分区 label / 大小 / 偏移）；② C3 引导链：`make_boot_chain_artifacts` 在打包应用镜像后、合并前做同一条判据（`parts` 里第一条 `PART_TYPE_APP`）|
| `crates/zl/tests/xtensa_build.rs` | 新 e2e `an_app_image_that_does_not_fit_the_app_partition_is_named`：4 KB app 分区 + 自定义 CSV ⇒ 构建失败且诊断含 `E8004`/`装不进`/`0x1000` |
| `crates/zl/tests/esp_boot_chain.rs` | 新 e2e `an_app_image_that_does_not_fit_the_c3_app_partition_is_named`：C3 `--boot-chain --partitions` 同一条判据 |

### 42.2 证据（可复跑）

```
zl build --release --target espressif/xtensa-lx7 --partitions target/zl-e2e/s3-tiny-app.csv examples/blink-s3/main.zl
  error[E8004]: 应用镜像 65840 B 装不进 app 分区 `factory`（0x1000 = 4096 B，偏移 0x10000）——
    改大分区（`--partitions` 的 CSV / 芯片包 `[boot.idf.partition.*]`）或缩小程序

cargo test -p zl --test xtensa_build    → 10 passed（+1）
cargo test -p zl --test esp_boot_chain → 6 passed（+1）
```

### 42.3 未做 / 未验证 ✗

- 真板：没有 ESP32-S3 ⇒ 这一判据**只停留在构建期**（未验证 ✗，真板行为不需要它——它拦的是坏产物）；
- 判据用"第一条 app 分区"；**多 app/OTA 布局**（ota_0/ota_1 双槽）还没做（要 OTA 语义与数据分区选择）；
- 分区表 `flags`（加密）仍未参与语义。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC、或 OTA 双槽布局。

---

## 43 本轮进展（续，**不需要真机**）：`--partitions` 的适用范围与用法文本收口 ✅（2026-10-29）

### 43.1 查出什么

`--partitions` 在 §38/§39 接上两条引导链之后，还有三种"静默"空间：

1. `zl build` 的 **USAGE 文本没列出 `--partitions`**（用户看不到这个选项）；
2. **AVR / 8051 目标收到 `--partitions` 会被静默忽略**（它们不产出分区表）；
3. **C 目标只给 `--partitions` 而没给 `--boot-chain`** 同样被静默忽略（用户以为改了分区表、产物里却没有）。

### 43.2 改了什么

| 落点 | 内容 |
| --- | --- |
| `crates/zl/src/main.rs` | ① USAGE 补 `--partitions <file.csv>`（写明格式、S3/C3 的适用范围、装不进分区的 `E8004`）；② AVR / 8051 的选项黑名单加 `--partitions`（**独立判定**，不是 `--boot-chain` 的附属 —— 第一版就写错了，测试当场抓住）；③ C 目标若 `partitions.is_some() && !boot_chain` ⇒ `E8003` 点名"需要配合 `--boot-chain` 或 S3 目标" |
| `crates/zl/tests/mcs51_build.rs` / `avr_build.rs` | 选项拒绝用例各加一条 `--partitions` |
| `crates/zl/tests/gd32_uart_echo.rs` | 新 `partitions_without_boot_chain_is_named_on_c_targets`：C 目标单独 `--partitions` ⇒ `E8003` 且诊断点名 `--boot-chain` |

### 43.3 证据（可复跑）

```
cargo test -p zl --test mcs51_build     → 5 passed
cargo test -p zl --test avr_build       → 5 passed
cargo test -p zl --test gd32_uart_echo  → 4 passed（+1）
cargo test -p zl --test xtensa_build    → 10 passed（S3 的 --partitions 仍正常）
```

### 43.4 未做 / 未验证 ✗

- 真板：与 §42 同（构建期判据，不依赖真板）；S3/C3 的 `--partitions` 产物仍未烧过（未验证 ✗）；
- 分区表 `flags`（加密）仍未参与语义；OTA 双槽布局未做。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC。

---

## 44 本轮进展（续，**不需要真机**）：app 分区余量进报告 ＋ Y3 收口 ✅（2026-10-29）

### 44.1 做了什么

| 落点 | 内容 |
| --- | --- |
| `crates/zl/src/main.rs` | S3 的分区表容量判据通过后，报告里补 **`｜app 分区 \`factory\` 余量 N B`** —— 不只给"通过/失败"，还给出"程序还能长多少"（`分区大小 − 镜像字节数`，饱和到 0）|
| `crates/zl/tests/xtensa_build.rs` | 默认分区表 e2e 增加断言：报告必须含 `app 分区 \`factory\` 余量` |
| `docs/22` Y3 | 状态 `未决` → **已完成（2026-10-29，按"只留可追溯值"收口；没有新测量）**，并写清：`docs/19` §3.2 保留可追溯的 **0.9984 s**（100 次溢出 × 156 tick × 64 µs），口述的 0.9983 s 视为同一次实测的舍入/抖动、不另立事实也不再并列；**未补原始时间线**（UNO 不在手上），如实登记 |

### 44.2 证据（可复跑）

```
zl build --release --target espressif/xtensa-lx7 examples/blink-s3/main.zl
  …｜来自芯片包 `[boot.idf.partition.*]`｜nvs@…、phy_init@…、factory@0x10000/0x100000
    ｜app 分区 `factory` 余量 982736 B

cargo test -p zl --test xtensa_build → 10 passed（默认分区表 e2e 已加"余量"断言）
grep "Y3" docs/22-未做但预期要做.md → 状态行 = 已完成（2026-10-29）
```

### 44.3 未做 / 未验证 ✗

- 真板：余量是构建期算术（不依赖真板）；S3/C3 的产物仍未烧过（未验证 ✗）；
- Y3 的"原始时间线"仍未补（要 UNO 在手再采一次）；本轮**没有**新增真板数据；
- 分区表 `flags`（加密）与 OTA 双槽仍未做。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC。

---

## 45 本轮进展（续，**不需要真机**）：C3 引导链报告补 app 分区余量（与 S3 口径一致）✅（2026-10-29）

### 45.1 做了什么

上一轮只把"app 分区余量"加到了 S3 的分区表报告里；C3 的 `--boot-chain` 报告还是只写
"应用 N 字节 / 入口 …"。本轮补成同口径：

| 落点 | 内容 |
| --- | --- |
| `crates/zl/src/main.rs` | `make_boot_chain_artifacts` 的容量判据里顺手算 `app 分区余量 = 分区大小 − 应用镜像字节`（饱和到 0），写进报告括号；没有 app 分区时写"（无 app 分区）" |
| `crates/zl/tests/esp_boot_chain.rs` | 主引导链 e2e 增加断言：stdout 必须含 `app 分区余量` |

### 45.2 证据（可复跑）

```
cargo test -p zl --test esp_boot_chain → 6 passed（主 e2e 已加"app 分区余量"断言）
cargo test -p zl --test xtensa_build   → 10 passed（S3 那条线未回归）
```

### 45.3 未做 / 未验证 ✗

- 真板：余量是构建期算术（不依赖真板）；C3/S3 产物仍未烧过（未验证 ✗）；
- 分区表 `flags`（加密）与 OTA 双槽仍未做。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC。

---

## 46 本轮进展（续，**不需要真机**）：C3 引导链"应用偏移跟着自定义表走"（真 bug）＋ 并行竞态修复 ✅（2026-10-29）

### 46.1 抓到一个真 bug

C3 的 `--boot-chain` 里，应用偏移 / 应用分区一直取自 **`boot.partitions`（芯片包默认表）**：

```rust
let app_entry = boot.partitions.iter().find(|p| p.kind == "app")…;
let app_offset = app_entry.offset;
```

配 `--partitions <csv>` 把 factory 挪到别的偏移（例如 0x20000）时，**合并镜像仍把应用放在芯片包默认的
0x10000，而分区表写的是 0x20000** —— 这正是"烧上去跑不起来"的那类自相矛盾产物。上一轮的
自定义分区测试用 factory 0x10000（与默认相同），所以没抓出来。

修法：`--partitions` 的自定义表在**打包分区表之前**就算好，应用偏移从**真正打进镜像的那份 entries**
（`parts`）里取；与 `[boot.esp-rom] app_offset` 的交叉核对只在"用芯片包默认表"时做（用户显式换布局
时不该被芯片包烧写默认值否掉）。测试把自定义 factory 改到 **0x20000**，并断言：
合并镜像 `[0x20000..]` 就是应用镜像、`[0x10000..0x20000)` 全 `0xFF`。

### 46.2 顺手修掉一个测试基建问题（假失败来源）

`esp_boot_chain.rs` 的 6 个用例共用同一份 fixture 与 `target/zl-build` 产物目录，**并行跑会互相踩**
（`remove_dir_all` 撞别人的构建）；本轮新加的两个构建用例把这个竞态放大成"全量跑偶发红、单跑一定过"。
加 `static BUILD_LOCK`（含注释说明这是测试基建真 bug），6 个构建用例串行。

### 46.3 证据（可复跑）

```
cargo test -p zl --test esp_boot_chain → 6 passed（串行；含"应用必须在自定义 app 偏移 0x20000"）
cargo test -p zl --test xtensa_build   → 10 passed
✓ C3 引导链的自定义分区表与 gen_esp32part.py 逐字节相同
```

### 46.4 未做 / 未验证 ✗

- 真板：没有在 C3 上烧过自定义偏移的合并镜像（未验证 ✗）；
- 分区表 `flags`（加密）与 OTA 双槽仍未做；
- `--partitions` 的 `app_align` 检查仍按芯片包（自定义表不覆盖对齐规则）。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC。

---

## 47 本轮进展（台账同步）：docs/22 的 X1 补记 ＋ "最后核对"日期对齐 ✅（2026-10-29）

### 47.1 做了什么（只动文档，不动代码）

| 落点 | 内容 |
| --- | --- |
| `docs/22` X1 行 | 状态加"2026-10-29 补记一处漏网"：`crates/zl/tests/esp_boot_chain.rs` 当时没迁（六个用例共用同一份 fixture 与 `target/zl-build/rv32imc-release-src-chain-ok`，还有 `remove_dir_all`），新加两个构建用例后排开成"全量偶发红、单跑必过"；已加 `static BUILD_LOCK` 串行。指向 `PROGRESS.md §46.2` |
| `docs/22` 顶部 | "最后核对"改成一份**准确的完成清单**（Y7 / S3 分区表 / 自定义 `--partitions`（S3＋C3）/ 容量与余量 / C3 应用偏移修复 / X1 补锁），并写明这些不在本文件重复列（本文档只列"未做"）|
| 本节 | 台账自身也记一笔（每轮都标） |

### 47.2 证据（可复跑）

```
python3 tools/check-docs.py docs        → 全部检查通过
python3 tools/gen-docs-site.py --check → EXIT=0（改完已重生成）
python3 tools/check-doc-status.py      → 75 个页面通过
grep "X1" docs/22-未做但预期要做.md     → 状态行含"2026-10-29 补记一处漏网"
```

### 47.3 未做 / 未验证 ✗

本轮**没有改代码、没有新增真板数据**；S3/C3 的产物仍未烧过（未验证 ✗）；分区表 `flags`（加密）
与 OTA 双槽仍未做。

**下一步（仍不需要真机）**：Xtensa 数组、`every`（CCOUNT 协作式调度）、AVR H4 的 SPI/I²C/ADC。

---

## 48 本轮进展（续，**不需要真机**）：Xtensa `~x`（按位取反）✅（2026-10-29）

### 48.1 做了什么

`~x` 之前是 `E8002` 点名不支持。Xtensa **没有 `NOT` 指令**，等价写法是 `x ^ 0xFFFF_FFFF`；
`movi` 的立即数是 12 位有符号（−2048..2047）⇒ −1 装得下，直接 `movi t, -1; xor dst, dst, t`。
两处都只用已取证指令（`movi`：`InstructionsRRI8.tex`；`xor`：`InstructionsRRR.tex`）。

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | `UnOp::BitNot` 从"点名不支持"改成 `movi t, -1` ＋ `xor dst, dst, t`（临时寄存器照旧申请/释放）|
| 测试 | 新 `bitwise_not_is_xor_with_minus_one`：`~255 = 0xFFFF_FF00`、`~0 = 0xFFFF_FFFF`（解释执行后从 state 读回）|
| `docs/23 §7.3` | "七批已落地"的第 ① 批补上 `~` 按位取反 |

### 48.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **114 passed**（+1）
  bitwise_not_is_xor_with_minus_one：~255 = 0xFFFFFF00、~0 = 0xFFFFFFFF
cargo test -p zl --test xtensa_build → 10 passed（示例未用 ~ ⇒ 产物未变）
```

### 48.3 未做 / 未验证 ✗

- 真板：没有 ESP32-S3 ⇒ 未在真板上跑过（未验证 ✗）；
- 数组、`every`、UART 接收（要 `Empty`/`Option`）、`state` 记录/数组初值仍是余项。

**下一步（仍不需要真机）**：Xtensa 数组、`every`（CCOUNT 协作式调度）、AVR H4 的 SPI/I²C/ADC。

---

## 49 本轮进展（续，**不需要真机**）：Xtensa `assert`（失败 ⇒ `ILL` trap）✅（2026-10-29）

### 49.1 做了什么

`Stmt::Assert` 之前落到兜底分支"语句 `assert`"点名不支持。`docs/03` L210 规定
「`assert 条件`：可被 `--no-assert` 关闭，**失败 → trap**」；本后端的 trap 出口与
移位越界 / 除零一致：`ILL`（RM p.382，保证触发非法指令异常，绝不静默继续）。

```text
评估 cond → aX
bnez aX, ok
ill              ; assert 失败 = trap
ok:
```

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | `Stmt::Assert(e)` 分支（临时寄存器申请/释放、`bnez` + `ILL` + 标签）|
| 测试 | 新 `assert_passes_when_true_and_traps_when_false`：通过时 main 继续（`state.r = 7`）；失败时解释器报 `trap: ILL`，且**trap 前的写入保留**（没有回滚语义，如实断言）|
| `docs/23 §7.3` | "七批已落地"第 ① 批补 `assert` |

### 49.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **115 passed**（+1）
  assert_passes_when_true_and_traps_when_false：
    assert 1<2 ⇒ main 跑完（state.r=7）；assert 2<1 ⇒ "trap: ILL"，state.r 保留 trap 前的 5
cargo test -p zl --test xtensa_build → 10 passed（示例未用 assert ⇒ 产物未变）
```

### 49.3 未做 / 未验证 ✗

- 真板：没有 ESP32-S3 ⇒ 未在真板上跑过（未验证 ✗）；
- `--no-assert` 的**编译期删除**（release 去掉 assert）本后端未做 —— 目前 `assert` 一律编进去；
- 数组、`every`、UART 接收（要 `Empty`/`Option`）、`state` 记录/数组初值仍是余项。

**下一步（仍不需要真机）**：Xtensa 数组、`every`（CCOUNT 协作式调度）、AVR H4 的 SPI/I²C/ADC。

---

## 50 本轮进展（续，**不需要真机**）：Xtensa 命名常量（`const`，标量）✅（2026-10-29）

### 50.1 做了什么

`Expr::ConstRef`（源码 `const LIMIT: u32 = 6` 的引用）之前落到兜底"表达式 `命名常量`"点名不支持。
本轮补上**标量常量**物化；数组/记录/浮点常量继续点名（要数组/记录下译）。

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | ① `eval` 的 `Expr::ConstRef`：在 `program.consts` 里按 `name` / `prefix+name` 找定义，`Init::Scalar(Int)` 走 `emit_const_into`（与字面量同一条路，大值自动进字面池）、`Scalar(Bool)` 走 `movi 0/1`、浮点/非标量点名；② **字面池预置**：`collect_literals` 扫描 `program.consts` 的标量值，凡装不进 `movi` 的（如 `305419896`）先 intern（否则 lowering 时会报"常量没有登记进字面池"——这是本轮实现时踩到并修掉的顺序问题）|
| 测试 | `named_constants_are_scalar_materialised`：`LIMIT=6`（`LIMIT + 1 = 7`）、`BIG=305419896`（进池后原样读回）、`FLAG: bool = true` 当 `if` 条件；`array_constants_are_named`：数组常量在类型检查处点名 `u8`（`E8002`），不静默 |

### 50.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **117 passed**（+2）
  named_constants_are_scalar_materialised：
    LIMIT + 1 = 7；BIG（305419896）原样读回；FLAG 当条件成立（state.c = 9）
  array_constants_are_named：数组常量 ⇒ E8002 点名（含 `u8`）
cargo test -p zl --test xtensa_build → 10 passed（示例未用 const ⇒ 产物未变）
```

### 50.3 未做 / 未验证 ✗

- 真板：没有 ESP32-S3 ⇒ 未在真板上跑过（未验证 ✗）；
- **数组/记录/浮点常量**仍点名（要数组/记录下译 + 浮点语义）；
- `--no-assert` 的编译期删除、数组、`every`、UART 接收仍是余项。

**下一步（仍不需要真机）**：Xtensa 数组、`every`（CCOUNT 协作式调度）、AVR H4 的 SPI/I²C/ADC。

---

## 51 本轮进展（续，**不需要真机**）：Xtensa `if` 表达式 ✅（2026-10-29）

### 51.1 做了什么

`let x = if c { a } else { b }`（MIR 的 `Expr::If(cond, then_stmts, els_stmts, ty)`）之前落到兜底
"表达式 `if 表达式`"点名不支持。MIR 的约定是：**分支是语句块，末尾的 `Stmt::Return(Some(e))`
表示"这个分支的值是 e"**（与 C 后端的 GNU 语句表达式同一套）。实现：

* `Cg` 新增 `if_exprs: Vec<(dst, 汇合标签)>` 栈（支持嵌套 `if` 表达式）；
* `eval` 的 `Expr::If`：条件求值 → `beqz` 到 else → 压栈后逐条下译 then 分支 → `j 汇合` →
  else 分支（空 else ⇒ 值 0，与 C 后端 `t = 0` 同口径）→ 汇合标签；
* `Stmt::Return(Some(e))` / `Stmt::Return(None)`：**栈非空时**改成"写 dst ＋ 跳到汇合标签"
  （分支取值）；栈空时保持原来的"函数返回"语义。

### 51.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **118 passed**（+1）
  if_expression_yields_the_taken_branch_value：
    cond=true ⇒ 11；cond=false ⇒ 22；`if false {5} else {5} + 1` ⇒ 6
cargo test -p zl --test xtensa_build → 10 passed（示例未用 if 表达式 ⇒ 产物未变）
```

顺带把 `unsupported` 清单里"if 表达式必须点名"的旧用例换成了仍未支持的 `u8` 用例。

### 51.3 未做 / 未验证 ✗

- 真板：没有 ESP32-S3 ⇒ 未在真板上跑过（未验证 ✗）；
- **`if` 表达式分支里的真 `return`** 现在会被解释成"分支取值"（MIR 同一套约定；ZL 语义下
  `if` 表达式块里写 `return` 的写法本身就该避免）—— 已在代码注释里写明；
- 数组/记录/`match`/`every`/UART 接收仍是余项。

**下一步（仍不需要真机）**：Xtensa 数组、`every`（CCOUNT 协作式调度）、AVR H4 的 SPI/I²C/ADC。

---

## 52 本轮进展（续，**不需要真机**）：Xtensa `critical` 块 ✅（2026-10-29）

### 52.1 做了什么

`critical { … }` 之前落到兜底"语句 `critical`"点名不支持。本后端**没有任何中断源**（`every`/中断未接、
也从不开 `INTENABLE`）⇒ 临界区就是**原样下译块体**：不是"假装关了中断"，而是确实没有中断需要关。
代码里写清了这一点，并注明"等中断接进来时这里要配 `rsil`/`wsr intenable`"（到那时再改）。

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | `Stmt::Critical(body)` 分支：逐条下译块体（含注释说明语义边界）|
| 测试 | 新 `critical_block_lowers_inline_since_this_backend_has_no_interrupts`：块内两次写入按顺序生效（3、7）|
| `docs/23 §7.3` | 第 ① 批补 `critical` 块 |

### 52.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **119 passed**（+1）
  critical_block_lowers_inline_since_this_backend_has_no_interrupts：state.a=3、state.b=7
cargo test -p zl --test xtensa_build → 10 passed（示例未用 critical ⇒ 产物未变）
```

### 52.3 未做 / 未验证 ✗

- 真板：没有 ESP32-S3 ⇒ 未在真板上跑过（未验证 ✗）；
- **中断/`every` 仍未接**：接进来时 `critical` 要改成真正关/开中断（代码注释已留位置）；
- `panic`（带消息的停机）仍是点名不支持：本后端没有串口格式化输出路径；
- 数组/记录/`match`/UART 接收仍是余项。

**下一步（仍不需要真机）**：Xtensa 数组、`every`（CCOUNT 协作式调度）、AVR H4 的 SPI/I²C/ADC。

---

## 53 本轮进展（**不需要真机**）：全仓 lib 单测总复跑（726 条）✅（2026-10-29）

### 53.1 做了什么

本轮不改代码，做一次**全仓单元测试的总复跑**（把前 16 轮改动的回归面一次跑出来）：

```
cargo test --workspace --lib
  ⇒ **29 个 crate 的 lib 测试全绿：726 passed、0 failed、3 ignored**
```

逐个 crate 的数字（按输出顺序）：

```
60 / 40 / 29 / 47 / 119 / 10 / 32 / 34 / 28 / 0 / 5 / 12 / 10 / 12 / 54
49 / 42 / 3 / 10 / 0 / 4 / 11 / 21 / 21 / 15 / 24 / 3 / 13 / 18
```

（其中 `zl-cgen-xtensa` **119**、`zl-esp-image` **32**、`zl-pkg` **54**、`zl-cgen-avr` **47**、
`zl-cgen-8051` **29** —— 正是本轮各批次改动最集中的五个 crate。）

### 53.2 一次**没有跑完**的尝试（如实登记）

先试了 `cargo test --workspace`（含全部 e2e）。它超出本次会话窗口仍未结束，被我中止 ——
**没有观察到任何失败**，只是这类全量 e2e 的耗时不可控（历史上 `docs/15` 也记过"不要并发跑
两个 cargo/门禁"的环境约束）。因此本轮证据以 **lib 单测全绿** ＋ **前几轮各自的关键 e2e**
（`xtensa_build` 10、`esp_boot_chain` 6、`mcs51_build` 5、`avr_build` 5、`gd32_uart_echo` 4、
`hal_gd32vf103` 5、`swd_master_gd32vf103` 3 …）为准，**不冒充"全量 e2e 已跑"**。

### 53.3 证据（可复跑）

```
cargo test --workspace --lib → 726 passed / 0 failed / 3 ignored（29 个 crate）
cargo test -p zl-cgen-xtensa -p zl-cgen-8051 -p zl-cgen-avr -p zl-esp-image -p zl-pkg
  → 29 / 47 / 119 / 4 / 32 / 54 passed（单跑一遍也在）
python3 tools/check-assertions.py → 100 文件 / 1533 条 / 0 弱断言
```

### 53.4 未做 / 未验证 ✗

- **全量 e2e 套件**（`cargo test --workspace` 含集成测试）本轮**没跑完**（超时中止，未见失败）——
  需要单独安排一次长时间窗口再跑；这不是"全绿"，是"没跑完"；
- 真板：所有涉及硬件的结论仍停在离线验证（没有 ESP32-S3 / 第二块 GD32VF103 / STC8H 上电）。

**下一步（仍不需要真机）**：Xtensa 数组、`every`（CCOUNT 协作式调度）、AVR H4 的 SPI/I²C/ADC；
或安排一次长窗口把全量 e2e 跑完。

---

## 54 本轮进展（续，**不需要真机**）：Xtensa `panic`（trap）✅（2026-10-29）

### 54.1 做了什么

`Stmt::Panic(msg)` 之前落到兜底"语句 `panic`"点名不支持。`docs/03` L211 规定
「`panic "消息"`：**trap**；按项目 manifest 的 `panic` 策略复位并记录故障码到保留 RAM」。
本后端把"trap"落成 `ILL`（RM p.382），与 `assert` 失败、除零、移位越界同一个出口。

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | `Stmt::Panic(_)` → `ILL`；**代码注释如实写了两处未做**：① 消息字符串不输出（本后端没有串口格式化输出路径）；② manifest 的 `panic` 策略（复位 + 保留 RAM 故障码）未接 |
| 测试 | 新 `panic_traps_via_ill`：解释器报 `trap: ILL`，且 trap 前的写入（`state.r = 1`）保留 |
| `docs/23 §7.3` | 第 ① 批补 `panic`（trap）|

### 54.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **120 passed**（+1）
  panic_traps_via_ill：panic 后解释器报 "trap: ILL"；state.r 保留 trap 前的 1
cargo test -p zl --test xtensa_build → 10 passed（示例未用 panic ⇒ 产物未变）
```

### 54.3 未做 / 未验证 ✗

- **panic 的消息字符串不输出**（要串口格式化/字符串表下译）；
- **manifest 的 `panic` 策略（复位 + 保留 RAM 故障码）未接** —— 需要启动代码里的 `zl_panic` 等价物；
- 真板：没有 ESP32-S3 ⇒ 未在真板上跑过（未验证 ✗）；
- 数组/记录/`match`/`every`/UART 接收仍是余项。

**下一步（仍不需要真机）**：Xtensa 数组、`every`（CCOUNT 协作式调度）、AVR H4 的 SPI/I²C/ADC。

---

## 55 本轮进展（续，**不需要真机**）：`zl flash --partition-table auto --partitions <csv>` ✅（2026-10-29）

### 55.1 补上的缺口

`zl build --partitions <csv>` 早就支持自定义表（§38/§39），但**烧写那条线**（`zl flash`）的
`--partition-table auto` 仍只认芯片包默认表 —— 想换数据分区布局（例如更大的 nvs）就没法烧。本轮打通：

| 落点 | 内容 |
| --- | --- |
| `crates/zl-probe-core/src/session.rs` | `Request` 新增 `partitions: Option<&str>`（文档写明：只影响 `auto`；**app 偏移仍必须等于芯片包 `[boot.esp-rom] app_offset`** —— 烧写偏移不会跟着自定义表走）|
| `crates/zl/src/probe.rs` | 解析 `--partitions <csv>` 并透传进 `Request` |
| `crates/zl-esp-rom/src/lib.rs` | `partition_table_plan(..., partitions_csv)`：`auto` ＋ 给 CSV ⇒ 用 `zl_esp_image::boot_chain::parse_partition_csv`（**与 build 同一个解析器**）打表，来源字段写 `auto（--partitions … 的自定义表）`；app 偏移校验（规则 4）照旧生效 |
| `crates/zl/src/main.rs` | USAGE 的 `zl flash` 段补 `--partitions` |
| `spec/probes.md` §2 | 选项表补 `--partitions` 一行（含"app 偏移必须与芯片包一致"这条约束）|
| 测试 | `zl-esp-rom` 新单测 `auto_partition_table_can_come_from_a_custom_csv`（自定义 label 生效 ＋ app 偏移不符 ⇒ `E9303`）；`esp_partition_table` 新 e2e 两条：`--dry-run` 自定义 CSV 的计划与条目、以及 app 偏移不符被拒 |

### 55.2 证据（可复跑）

```
cargo test -p zl-esp-rom → **35 passed**（+1）
cargo test -p zl --test esp_partition_table dry_run → 2 passed
  ① dry_run_packs_the_table_from_a_custom_csv：来源含 `--partitions …my-partitions.csv`、
     条目 `nvs_custom data@0x00009000+0x6000`、`factory app@0x00010000+0x1D0000`
  ② a_custom_csv_with_a_different_app_offset_is_refused：E9303 且点名 app_offset
```

### 55.3 未做 / 未验证 ✗

- 真板：没有在 C6/C3 上真烧过"自定义 CSV"的表（未验证 ✗）；
- 自定义表**不能改 app 偏移**（烧写偏移来自芯片包；要改得先有"按分区表定位烧写偏移"的能力，属后续）；
- OTA 双槽、`flags`（加密）仍未做。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC。

---

## 56 本轮进展（续，**不需要真机**）：分区表布局校验**一处实现两处用**（build ＋ flash）✅（2026-10-29）

### 56.1 查出什么

上一轮给 `zl flash --partition-table auto` 接了 `--partitions <csv>`，但那条路**只解析不校验布局**：
build 侧的"不压表 / 不重叠 / 不越界"三条检查写在 `crates/zl/src/main.rs` 的
`load_custom_partitions` 里，flash 侧（`zl-esp-rom`）根本走不到 —— 同一份 CSV 在 build 被拒、
在 flash 却可能被打成一张"条目互相重叠"的表烧下去。**同一事实两处实现，漏一处就是坑。**

### 56.2 改了什么

| 落点 | 内容 |
| --- | --- |
| `crates/zl-esp-image/src/boot_chain.rs` | 新增 **`validate_partition_layout(parts, pt_offset, pt_flash_size, flash_len)`**（三条判据；**不做**"条目首尾相接"——那是芯片包默认单 app 表的约束）＋ 单测（合法/压表/重叠/越界四种）|
| `crates/zl/src/main.rs` | `load_custom_partitions` 改为调用它（删掉本地那份重复实现）|
| `crates/zl-esp-rom/src/lib.rs` | `--partitions <csv>` 解析后先过**同一个**校验，不合格 ⇒ `E9307` 点名 CSV 与原因 |

### 56.3 证据（可复跑）

```
cargo test -p zl-esp-image → **33 passed**（+1）
  custom_layout_validation_rejects_overlap_and_pressure：合法过；压表/重叠/越界三种都点名拒绝
cargo test -p zl-esp-rom → 35 passed（flash 侧同一条校验已接）
cargo build -p zl → ok（build 侧改为委托，行为不变）
```

### 56.4 未做 / 未验证 ✗

- 真板：没有在 C6/C3 上真烧过自定义表（未验证 ✗）；
- 自定义表仍**不能改 app 偏移**（烧写偏移来自芯片包）；
- `flags`（加密）与 OTA 双槽仍未做。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC。

---

## 57 本轮进展（**不需要真机**）：20 轮改动后的关键 e2e ＋ 两条"金标准"对拍复跑 ✅（2026-10-29）

### 57.1 复跑了什么

从 §36 到 §56 一共改了 20 轮（分区表/自定义 `--partitions`/容量判据/应用偏移/校验复用/…），
本轮把它们碰过的**关键 e2e** 与两条"金标准"对拍一次跑完：

```
cargo test -p zl --test esp_partition_table  → 5 passed
cargo test -p zl --test esp_boot_chain       → 6 passed（串行，含自定义 app 偏移 0x20000）
cargo test -p zl --test xtensa_build         → 10 passed
cargo test -p zl --test mcs51_build          → 5 passed
cargo test -p zl --test gd32_uart_echo       → 4 passed
cargo test -p zl --test avr_build            → 5 passed
                                                   —— 合计 **35 条 e2e 全绿**
```

两条"金标准"：

```
tools/xtensa-elf2image-compare.py（esptool 4.7.0）
  ✅ 逐字节相同：esptool elf2image（65840 B）== zl-esp-image（65840 B）；扁平镜像 265 B @ 0x42000000

examples/gd32vf103-hello 的 app.bin vs H9 改动前的基线（/tmp/hello-before-h9.bin）
  ✅ 逐字节相同（零行为变化）
```

### 57.2 说明

- 本轮**没有改代码**，纯粹是回归/证据核对；上面 35 条 e2e ＋ 两条对拍都可在本机复跑；
- 前 20 轮累计新增/修改的测试：`zl-cgen-xtensa` 120 条、`zl-esp-image` 33 条、`zl-esp-rom` 35 条、
  `zl-pkg` 54 条，`check-assertions` 从 1527 → **1537** 条；
- **全量 `cargo test --workspace`（含全部 e2e）仍未跑完**（§53 已登记：超时中止，未见失败）——
  这条仍是"没跑完"，不是"全绿"。

### 57.3 未做 / 未验证 ✗

- 真板：所有硬件结论仍停在离线验证；
- Xtensa 数组/记录/`match`/`every`/UART 接收、AVR H4 的 SPI/I²C/ADC 仍未做；
- 分区表 `flags`（加密）与 OTA 双槽仍未做。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4。

---

## 58 本轮进展（续，**不需要真机**）：`zl probe flash` 这条入口的自定义分区表也钉住了 ✅（2026-10-29）

### 58.1 做了什么

`--partitions` 的解析与透传在 `crates/zl/src/probe.rs` 里只有**一处**，但本轮之前只有
`zl flash …` 这条入口有 e2e 覆盖；`zl probe flash …` 走的是同一个 `session::Request`，
却没有断言。补一条 e2e：

| 落点 | 内容 |
| --- | --- |
| `crates/zl/tests/esp_partition_table.rs` | 新 `probe_flash_dry_run_also_accepts_a_custom_csv`：`zl probe flash … --partition-table auto --partitions <csv> --dry-run --format json` ⇒ `partitionTableSource` 含自定义 CSV、`partitionTableEntries[0]` 是 `nvs_custom data@0x00009000+0x6000` |

### 58.2 证据（可复跑）

```
cargo test -p zl --test esp_partition_table → **6 passed**（+1）
  probe_flash_dry_run_also_accepts_a_custom_csv：`zl probe flash` 也吃同一份 `--partitions`
```

### 58.3 未做 / 未验证 ✗

- 真板：两条入口都仍**没有**在 C6/C3 上真烧过（未验证 ✗）；
- 自定义表仍不能改 app 偏移；`flags`（加密）与 OTA 双槽仍未做。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC。

---

## 59 本轮进展（续，**不需要真机**）：`--partitions` 单给 ⇒ 用法错点名（不许静默忽略）✅（2026-10-29）

### 59.1 查出什么

`--partitions <csv>` 只在 `--partition-table auto` 下有定义（它替换 auto 的打表来源）。
单独给 `--partitions`、或配一个已打好的 `partition-table.bin` 路径时，之前会被**静默忽略** ——
又是"用户以为换了表、产物里却没有"那类坑。

### 59.2 改了什么

| 落点 | 内容 |
| --- | --- |
| `crates/zl-esp-rom/src/lib.rs` | flash 路径入口加判据：`partitions.is_some() && partition_table != Some("auto")` ⇒ 用法错（点名"必须配合 `--partition-table auto`"，并解释 `.bin` 路径时表已打好、不需要 `--partitions`）|
| `crates/zl/tests/esp_partition_table.rs` | 新 e2e `partitions_without_an_auto_table_is_a_usage_error`：单给 `--partitions` ⇒ 非零退出且诊断点名两者关系 |

### 59.3 证据（可复跑）

```
cargo test -p zl --test esp_partition_table → **7 passed**（+1）
  partitions_without_an_auto_table_is_a_usage_error：单给 --partitions 被拒，诊断含
  `--partition-table auto` 与 `--partitions`
cargo build -p zl-esp-rom → ok
```

### 59.4 未做 / 未验证 ✗

- 真板：仍没有在 C6/C3 上真烧过自定义表（未验证 ✗）；
- 自定义表不能改 app 偏移；`flags`（加密）与 OTA 双槽仍未做。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC。

---

## 60 本轮进展（**不需要真机**）：`--partitions` 的用法约束写进规范 ✅（2026-10-29）

### 60.1 做了什么

§59 加了"单给 `--partitions` ⇒ 用法错"的运行期判据；本轮把同一事实写进 `spec/probes.md` §2，
避免规范与实现再次分叉：

| 落点 | 内容 |
| --- | --- |
| `spec/probes.md` §2 | 在 `--partition-table` / `--partitions` 两行之后补一段"用法约束"：① 只在 `auto` 下有定义、单给即点名拒绝；② 必须过 `validate_partition_layout`（不压表/不重叠/不越界，`build` 与 `flash` 共用一处实现）；③ app 偏移必须仍等于芯片包 `app_offset`（自定义表只换数据分区布局）|

### 60.2 证据（可复跑）

```
python3 tools/check-docs.py docs        → 全部检查通过
python3 tools/gen-docs-site.py --check → EXIT=0
python3 tools/check-doc-status.py      → 75 个页面通过
grep -n "只在 .--partition-table auto. 下有定义" spec/probes.md → 命中
```

### 60.3 未做 / 未验证 ✗

- 本轮没改代码；真板仍没有在 C6/C3 上真烧过自定义表（未验证 ✗）；
- Xtensa 数组/`every`/UART 接收、AVR H4 的 SPI/I²C/ADC 仍未做。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC。

---

## 61 本轮进展（**不需要真机**）：Xtensa 目标包的支持清单与 `docs/23` 表格补齐 ✅（2026-10-29）

### 61.1 做了什么

前十几轮（§48–§59）陆续补了 `~`/`assert`/`panic`/`critical`/`if` 表达式/`const`/`state` 初值等构造，
但 **`packages/target/espressif/xtensa-lx7/target.toml` 的"已支持/还没有"清单和
`docs/23 §7.3` 的表格没跟上** —— 能力状态文档与实现再次分叉（这正是本目标一直要防的）。
本轮把两处对齐：

| 落点 | 内容 |
| --- | --- |
| `packages/target/espressif/xtensa-lx7/target.toml` | "已支持"清单列全（整数/比较/控制流、`if` 表达式、`~`、`assert`、`panic`、`critical`、`const` 标量、CALL0、GPIO、UART0 TX `write`/`write_line`、运行期移位、软件乘除、`state` 非零初值）；"还没有"清单列全（窗口 ABI、SPI/I²C/ADC、数组/记录/字符串、`match`、`every`/中断、UART 接收、浮点/`u8`/`u16`、`dbg`）|
| `docs/23 §7.3` 表格 | 新增"**语言构造补齐（2026-10-29）**"一行，逐项列 `if` 表达式 / `~` / `assert` / `panic` / `critical` / `const`，并指向 `PROGRESS.md` §48–§54 的逐条证据 |

### 61.2 证据（可复跑）

```
python3 tools/check-docs.py docs        → 全部检查通过
python3 tools/gen-docs-site.py --check → EXIT=0
python3 tools/check-packages.py --quiet → 135 个包结构合规 / 65 个能编译（target.toml 仍是合法包）
python3 tools/check-doc-status.py      → 75 个页面通过
```

### 61.3 未做 / 未验证 ✗

- 本轮只改文档/包清单，**没有改代码**；
- 仍未做的能力与清单里写的一致：窗口 ABI、SPI/I²C/ADC、数组/记录/字符串、`match`、`every`/中断、
  UART 接收、浮点/`u8`/`u16`、`dbg`；
- 真板：所有硬件结论仍停在离线验证。

**下一步（仍不需要真机）**：Xtensa 数组、`every`、AVR H4 的 SPI/I²C/ADC。

---

## 62 本轮进展（续，**不需要真机**）：Xtensa 局部 `u8[N]` 数组（常量下标）✅（2026-10-29）

### 62.1 做了什么（第一刀，边界写清）

Xtensa 后端的数组支持切出**第一刀**：局部 `u8[N]` ＋ **常量下标** ＋ 零初值/常量元素字面量。
其它数组形态（运行期下标、`state` 数组、`u32[]` 等）继续 `E8002` **点名**，不静默。

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | ① 帧分配：`collect_locals` 认识 `Ty::Array`，`u8[N]` 按 **N 字节**（4 对齐）占帧，其余形态不占（交给 Let 的 arm 点名）；② `let b: u8[N] = 0` 全零写帧、`= [1u8, 2u8, …]` 逐元素写；③ `b[k]`（常量 k）用 **`l8ui`** 读、`b[k] = v` 用 **`s8i`** 写，u8 读出**零扩展**（配 `as u32` 直通）；④ 元素地址须在 8 位偏移内（≤255 字节），超出点名 |
| `crates/zl-cgen-xtensa/src/encode.rs` | 新增 `Instr::L8ui`（`isa::l8ui` 本来就有，带 `InstructionsRRI8.tex:34` 行号）|
| 解释器 | 新增 `L8UI` 解码（零扩展读，地址分区检查沿用 `byte()`）|
| 测试 | 三个：零初值+常量下标读写（65+0+200=265）、字面量初值+覆盖（10+25+30）、边界点名（常量越界由**前端**报编译错误；运行期下标由后端点名）|

### 62.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **123 passed**（+3）
  u8_array_zero_init_and_constant_index_roundtrip：state.r = 65+0+200 = 265
  u8_array_literal_initialises_elementwise：state.r = 10+25+30 = 65
  array_limits_are_named：常量越界 ⇒ 前端 "数组下标越界"；运行期下标 ⇒ 后端点名
```

### 62.3 未做 / 未验证 ✗

- **运行期下标**（要无符号比较 + 越界 `ILL` trap）未做；
- **`state` 数组**（当前 `state` 布局是 4 字节/字段）未做；**`u32[]`/其它元素类型**未做；
- 数组作实参/返回值（要肥指针/地址传递）未做；
- 真板：没有 ESP32-S3 ⇒ 未在真板上跑过（未验证 ✗）。

**下一步（仍不需要真机）**：数组的运行期下标（越界 trap）与 `state` 数组；`every`；AVR H4。

---

## 63 本轮进展（续，**不需要真机**）：Xtensa 数组的**运行期下标**（越界 ⇒ `ILL` trap）✅（2026-10-29）

### 63.1 做了什么（§62 的第二刀）

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | ① **无符号**越界检查 `emit_bounds_check`：先 `srai` 拦掉高位（无符号里的巨大值），再 `movi len` ＋ `blt`，越界执行 `ILL`（trap）；② 读：`addr = sp + off + idx`（`emit_sp_plus` 用分块 `addi` 绕开 8 位立即数），再 `l8ui dst, addr, 0`；③ 写：**先算值、再算下标**（`buf[i] = buf[i+1]` 这样写才不撞"4 个临时寄存器用尽"）；④ 帧分配在数组之后**重新 4 字节对齐**（否则后面标量槽的 `l32i/s32i` 偏移不是 4 的倍数，编码器会拒绝——本轮实测撞到并修掉）|
| 测试 | 新 `u8_array_runtime_index_works_and_traps_out_of_bounds`：for 循环里求和（10）＋ `buf[i] = buf[i+1]` 左移一格再求和（13）；运行期越界**读/写**都 ⇒ `trap: ILL` |

### 63.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **124 passed**（+1）
  u8_array_runtime_index_works_and_traps_out_of_bounds：
    运行期下标读 = 10；左移一格后再读 = 13；越界读/写均 "trap: ILL"
```

### 63.3 未做 / 未验证 ✗

- **`state` 数组**（当前 state 布局 4 字节/字段）未做；**`u32[]`/其它元素类型**未做；
- 数组作实参/返回值（要地址/肥指针传递）未做；
- 数组元素地址仍受 8 位 `l8ui/s8i` 偏移限制（≤255 字节），更大数组要点名（当前用 `u8[N]` 的 N 小）；
- 真板：没有 ESP32-S3 ⇒ 未在真板上跑过（未验证 ✗）。

**下一步（仍不需要真机）**：`state` 数组或 `every`；AVR H4。

---

## 64 本轮进展（续，**不需要真机**）：Xtensa 数组扩到 **4 字节元素**（`u32[N]`/`i32[N]`/`bool[N]`）✅（2026-10-29）

### 64.1 做了什么（§62/§63 的自然延伸）

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | 数组表从 `(偏移, 长度)` 扩成 `(偏移, 长度, 元素类型)`；帧分配按元素宽度（`u8`=1 B，`u32/i32/bool`=4 B，末尾重新 4 字节对齐）；零初值/常量字面量按宽度用 `s8i` 或 `s32i`；下标读/写对宽元素用 `l32i`/`s32i`，**运行期下标先 `slli` 2 位**再算地址；`u16[]` 等其它元素类型继续点名 |
| 测试 | 新 `u32_array_zero_init_const_and_runtime_index`：零初值 + 两个常量下标写 + for 循环运行期下标写/读，求和 3+5+7+9=24 |

### 64.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **125 passed**（+1）
  u32_array_zero_init_const_and_runtime_index：state.r = 24
  u8_array_*（零初值/字面量/运行期下标/越界 trap）全部仍绿
```

### 64.3 未做 / 未验证 ✗

- **`state` 数组**（当前 state 布局 4 字节/字段）仍未做；
- `u16[]`/`u64[]`/记录数组等仍未做（都点名）；数组作实参/返回值未做；
- `u8[N]` 元素地址仍受 8 位 `l8ui/s8i` 偏移（≤255 字节）限制；
- 真板：没有 ESP32-S3 ⇒ 未在真板上跑过（未验证 ✗）。

**下一步（仍不需要真机）**：`state` 数组或 `every`；AVR H4。

---

## 65 本轮进展（**不需要真机**）：数组能力写进目标包与 `docs/23` ＋ 回归 ✅（2026-10-29）

### 65.1 做了什么

§62–§64 三轮把 Xtensa 后端的数组从零做到"局部 `u8[N]` / 4 字节元素、常量与运行期下标、越界
`ILL` trap"，但能力清单还停在"数组未做"。本轮对齐并复跑：

| 落点 | 内容 |
| --- | --- |
| `packages/target/espressif/xtensa-lx7/target.toml` | "已支持"补**局部数组**（`u8[N]`、`u32[N]`/`i32[N]`/`bool[N]`；零初值/常量字面量/常量与运行期下标/越界 trap）；"还没有"里把"数组"改成更准确的 **`state` 数组、`u16[]`/记录数组** |
| `docs/23 §7.3` 表格 | 新增"**局部数组（2026-10-29）**"一行（含边界与证据指针 §62–§64）|

### 65.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **125 passed**（含 4 条数组测试）
  u8_array_zero_init_and_constant_index_roundtrip / u8_array_literal_initialises_elementwise /
  u8_array_runtime_index_works_and_traps_out_of_bounds / u32_array_zero_init_const_and_runtime_index
cargo test -p zl --test xtensa_build → 10 passed（示例未用数组 ⇒ 产物未变）
python3 tools/check-docs.py docs        → 全部检查通过
python3 tools/gen-docs-site.py --check → EXIT=0
python3 tools/check-packages.py --quiet → 135 个包结构合规 / 65 个能编译
```

### 65.3 未做 / 未验证 ✗

- `state` 数组、`u16[]`/记录数组、数组作实参/返回值都未做（点名）；
- `u8` 元素地址受 8 位 `l8ui/s8i` 偏移（≤255 B）限制；
- 真板：没有 ESP32-S3 ⇒ 数组相关代码未在真板上跑过（未验证 ✗）。

**下一步（仍不需要真机）**：`state` 数组、`every`、AVR H4。

---

## 66 收官核验（30 轮目标末轮）：门禁 ＋ 关键测试 ＋ 两条"金标准"对拍 ✅（2026-10-29）

### 66.1 全门禁（一次跑完）

```
check-packages         135 个包结构合规 / 65 个能编译 / 无空壳目录 / 官方白名单一致
check-assertions       100 个文件 / 1541 条测试函数 / 0 高置信弱断言
check-docs             全部检查通过
gen-docs-site --check  EXIT=0
check-doc-status       75 个页面通过
check-stdlib-methods   143 项断言通过
check-shared-facts     11 条来源可达、产物名与实测一致
clippy --workspace --all-targets -D warnings → 0
```

### 66.2 关键测试（后端 crate ＋ e2e）

```
zl-cgen-xtensa 125 ｜ zl-cgen-avr 47 ｜ zl-cgen-8051 29 ｜ zl-esp-image 33 ｜ zl-esp-rom 35
zl-pkg 54 ｜ zl-esp-rom 集成测试 3
e2e：esp_boot_chain 6 ｜ esp_partition_table 7 ｜ xtensa_build 10 ｜ mcs51_build 5 ｜
     avr_build 5 ｜ gd32_uart_echo 4
```

### 66.3 两条"金标准"对拍（构建期真字节）

```
tools/xtensa-elf2image-compare.py（esptool 4.7.0）
  ✅ 逐字节相同：esptool elf2image（65840 B）== zl-esp-image（65840 B）
examples/gd32vf103-hello 的 app.bin vs H9 改动前基线（/tmp/hello-before-h9.bin）
  ✅ 逐字节相同（零行为变化）
```

### 66.4 这 30 轮（B 组目标）的净增量

1. **S3 分区表/镜像链**：`partitions.bin` 产出 ＋ 与 IDF `gen_esp32part.py` 逐字节相同；
   自定义 CSV `--partitions`（S3 build ＋ C3 `--boot-chain` ＋ `zl flash`/`zl probe flash` 两条入口）；
   应用镜像 vs app 分区**容量判据与余量**；**修了一个真 bug**（C3 合并镜像的应用偏移没跟自定义表走）；
   分区布局校验收成**一处实现两处用**；`--partitions` 的误用（单给/配 `.bin`）点名拒绝。
2. **Xtensa 结构补全**：`~`、`assert`、`panic`、`critical`、`if` 表达式、`const` 标量、
   `state` 非零初值、**局部数组**（`u8[N]`/`u32[N]`/`i32[N]`/`bool[N]`，常量与运行期下标，越界 `ILL` trap）。
3. **清单一致性**：`docs/22` Y7/X1 状态补正、`docs/23 §7.3/§7.4` 与目标包能力清单对齐、
   `spec/probes.md` 写清 `--partitions` 约束。
4. 期间修掉的真 bug：`srli` 4 位截断、`ty_supported(..)?` 静默中断、ESP 镜像段未按 esptool 补齐、
   S3 芯片包 `Uart.Tx` 非法能力名、`call0` 的 `a0` 保存链（两处）、`esp_boot_chain` 并行竞态、
   C3 应用偏移不跟自定义表、帧内数组后的槽未 4 字节对齐。

### 66.5 仍未做 / 未验证 ✗（如实）

- **Xtensa**：`state` 数组、`u16[]`/记录数组、数组作实参/返回值、窗口 ABI、SPI/I²C/ADC、
  `match`、`every`/中断、UART 接收、浮点/`u8`/`u16` 标量、`dbg` 打印；
- **AVR H4**：SPI/I²C/ADC 驱动与真板环溢出标记未做（`/` `%` 仍点名）；
- **真板**：没有 ESP32-S3、第二块 GD32VF103、STC8H 上电 ⇒ 所有硬件结论停在离线验证；
- **全量 `cargo test --workspace`（含全部 e2e）**：§53 记过一次超时中止（未见失败），仍未跑完。

**结论**：目标里的 (a) S3 分区表/镜像链 与 (c) 清单一致性已按计划推进；(b) Xtensa 结构补全
完成了数组/控制流/内建等大头，但 `every`、UART 接收、`state` 数组等仍未做 ⇒ **目标未全部达成**，
余项与验收方式都记在 `docs/22` B 组与本文档，下一轮从这里继续。

---

## 67 本轮进展（续，**不需要真机**）：Xtensa **`state` 数组** ✅（2026-10-29）

### 67.1 做了什么

把 §62–§64 的局部数组机制扩到 `state` 数组：

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | ① **state 布局重算**：标量 4 B，数组按元素宽度排在标量之后（4 字节对齐），`state_words` = 总字节/4（启动垫片的清零循环自然覆盖数组）；② 新增 `state_offsets` / `state_arrays` 两张表，`state_index` 改查表（标量偏移不再假设 ="下标×4"）；③ `Expr::Index` 的基址支持 `Expr::StateField`（常量/运行期下标、越界 `ILL` trap），写同理（`Target::Index.is_state`）；④ `state` 数组**只收零初值**（非零数组初值点名）|
| 测试 | `state_arrays_work_with_const_and_runtime_index`：`state = { n, buf: u8[4], w: u32[2] }` 混排；`buf[1]=7`、`w[0]=11`、`w[1]=13`，运行期下标求和 ⇒ `n = 7+11+13 = 31`；`state_array_bounds_trap_at_runtime`：运行期越界写 ⇒ `trap: ILL` |

### 67.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **127 passed**（+2，另有一条"state 数组未做"的旧断言改成"非零初值点名"）
  state_arrays_work_with_const_and_runtime_index：state.n = 31
  state_array_bounds_trap_at_runtime：越界写 ⇒ "trap: ILL"
cargo test -p zl --test xtensa_build → 10 passed（示例未用 state 数组 ⇒ 产物未变）
```

### 67.3 未做 / 未验证 ✗

- `state` 数组的**非零初值**未做（点名）；`u16[]`/记录数组未做；数组作实参/返回值未做；
- 真板：没有 ESP32-S3 ⇒ 未在真板上跑过（未验证 ✗）；
- 目标包与 `docs/23` 的能力清单已同步（`state` 数组从"还没有"移到"已支持"）。

**下一步（仍不需要真机）**：`every`（CCOUNT 协作式调度）、UART 接收、AVR H4。

---

## 68 本轮进展（续，**不需要真机**）：Xtensa **`every` 周期任务（CCOUNT 协作式调度）** ✅（2026-10-30）

### 68.1 做了什么

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/isa.rs` / `encode.rs` | 新增 **`RSR at, sr`**（`InstructionsRSR.tex:4`，24 位字段 `0000 0011 sr[7:0] t 0000`）与 `Instr::Rsr`；本批只读 **`CCOUNT`（SR 234）**（`SpecReg.tex:17`「CPU cycle counter」）|
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | ① `LowerTarget.cpu_hz`（来自芯片包 `cpu_hz`）：周期换算 `cycles = ms × cpu_hz / 1000`（超 31 位或没给频率 ⇒ `E8002` 点名）；② `every` 的**调度循环**发在启动垫片里：`rsr CCOUNT` → 每任务读时间戳（放在 `state` 块末尾、启动垫片整块清零）→ `sub` 求 delta → `blt delta, cycles` 跳过 → 写回时间戳 → `call0` 任务 → 再取一次 `CCOUNT`（任务可能跑很久）→ 下一轮；**没有中断/异常向量**；③ 任务体发成普通函数（CALL0）；`after` 一次性任务与 `interrupt` 仍点名；④ 字面池预置周期数（大值装不进 `movi`）与 `state_base`（有任务但 `state` 为空也要）|
| `crates/zl/src/main.rs` | 构建报告新增一行：任务数/周期 + **"按芯片包 `cpu_hz = 240000000 Hz`（S3 Datasheet 第 3 页上限）换算；二级引导若配别的频率会按比例偏 —— 真板未验证 ✗"** |
| 解释器 | `CCOUNT` 每条指令 +1（`SpecReg.tex:17` 语义：周期计数器）；新增 `RSR` 解码（非 234 的 SR 报错）|
| 测试 | 单元 2 条：`every 1ms`（cpu_hz=1 MHz）跑 4200 步触发 2..=5 次；没有启动垫片/没有 `cpu_hz` 两条点名。e2e 1 条：临时工程带 `every 10ms` 构建成功、报告点名调度与"真板未验证" |

### 68.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **129 passed**（+2）
  every_tasks_fire_from_the_cooperative_scheduler：1 ms 周期跑 ~4200 步 ⇒ 任务触发 2..=5 次
  every_limits_are_named：缺启动垫片/缺 cpu_hz 都点名
cargo test -p zl --test xtensa_build → **11 passed**（+1）
  every_tasks_build_into_the_image_with_a_scheduler：报告含 "`every` 任务：1 个"＋"CCOUNT 协作式调度循环"＋"真板未验证"
```

### 68.3 未做 / 未验证 ✗

- **周期换算的频率假设**：按芯片包 `cpu_hz`（S3 = 240 MHz **上限**）；二级引导若把 CPU 配到
  别的频率，`every` 周期会按比例偏 ⇒ **真板未验证 ✗**（报告里点名）；
- **无中断**：调度是协作式轮询（任务体里跑太久会推迟别的任务）；`interrupt`/`after` 仍未做；
- 任务里的调用/数组等受同一个后端子集限制；
- 真板：没有 ESP32-S3 ⇒ 一次没跑过。

**下一步（仍不需要真机）**：UART 接收（要先有 `Empty`/长度类型下译）、`interrupt` 处理器、AVR H4。

---

## 69 本轮进展（续，**不需要真机**）：Xtensa **`after` 一次性任务** ✅（2026-10-30）

### 69.1 做了什么

§68 的调度循环只认 `every`（周期任务），`after` 仍 `E8002`。本轮补上：

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | ① 任务表带 `oneshot` 标记；② 调度循环对 `after`：时间戳槽**兼作"已跑过"标记**（`state` 块被整块清零 ⇒ 0 = 没跑过；跑过写 1），用 `movi 1` ＋ `beq` 跳过已跑过的，`sub delta = now − 0 = now` 与周期比较，到期后写标记 → `call0` 任务 → 重取 `CCOUNT`；③ 校验不再拒绝 `after` |
| `crates/zl/src/main.rs` | 报告的任务列表区分 `every 10ms` / `after 500ms`，标签改成 "`every`/`after` 任务" |
| 测试 | 新 `after_tasks_run_exactly_once`：`after 1ms`（cpu_hz = 1 MHz）跑 5000 步 ⇒ `n = 1`；再跑 5000 步**仍然 1**（一次性）；e2e 断言跟着新标签走 |

### 69.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **130 passed**（+1）
  after_tasks_run_exactly_once：after 1ms 跑 5000 步 n=1；再跑 5000 步仍 n=1
  every_tasks_fire_from_the_cooperative_scheduler / every_limits_are_named 仍绿
cargo test -p zl --test xtensa_build → 11 passed（报告标签已更新）
```

### 69.3 未做 / 未验证 ✗

- 频率仍是**芯片包 `cpu_hz` 上限**（S3 = 240 MHz）假设 ⇒ 真板未验证 ✗（报告点名）；
- **无中断**（协作式轮询）；`interrupt` 处理器、UART 接收、数组作实参/返回值仍未做；
- 真板：没有 ESP32-S3 ⇒ 一次没跑过。

**下一步（仍不需要真机）**：UART 接收（需先下译 `Empty`/长度类型）、`interrupt` 处理器、AVR H4。

---

## 70 本轮进展（续，**不需要真机**）：Xtensa **`Gpio.InputPullUp`（上拉输入）** ＋ 修正输入脚配置 ✅（2026-10-30）

### 70.1 做了什么

回 TRM v1.8 **p.514**（`IO_MUX_GPIOn_REG`）核对字段位：`MCU_SEL`=14:12、`FUN_DRV`=11:10、
`FUN_IE`=bit9、`FUN_WPU`=bit8、`FUN_WPD`=bit7。

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | ① `GpioFacts` 新增 `iomux_input_value`（MCU_SEL+FUN_IE = 0x1200）与 `iomux_input_pullup_value`（＋FUN_WPU = 0x1300）；② `emit_gpio_init` 按种类选 IO_MUX 值 —— **顺手修正一个真 bug：以前输入脚也写"输出配置"（DRV／无上拉）**；③ 字面池**按需**收录输入/上拉值（输出示例的池不变 ⇒ 与 `esptool` 对拍的产物仍逐字节相同）；④ 顺带把 `is_high()` 的临时寄存器从 3 个降到 2 个（`if` 表达式里读引脚不再撞"4 层用尽"）|
| 测试 | 新 `gpio_input_pullup_configures_the_iomux_wpu_bit`：`Gpio.InputPullUp` ⇒ IO_MUX_GPIO0 写 **0x1300**（FUN_IE|FUN_WPU）、`Gpio.Input` ⇒ IO_MUX_GPIO1 写 **0x1200**（FUN_IE）|

### 70.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **131 passed**（+1）
  gpio_input_pullup_configures_the_iomux_wpu_bit：0x1300 / 0x1200 两条都命中
cargo test -p zl --test xtensa_build → 11 passed
tools/xtensa-elf2image-compare.py（esptool 4.7.0）→ ✅ 逐字节相同（65840 B）
```

### 70.3 未做 / 未验证 ✗

- **真板**：没有 ESP32-S3 ⇒ 上拉输入的实际电平/上拉强度没在板上量过（未验证 ✗）；
- 下拉输入（`FUN_WPD`）、开漏输出（GPIO 矩阵的 OD 位）未做（点名）；
- `every` 的频率仍是芯片包 `cpu_hz` 上限假设（真板未验证 ✗）。

**下一步（仍不需要真机）**：下拉输入/开漏输出、UART 接收、`interrupt`、AVR H4。

---

## 71 本轮进展（续，**不需要真机**）：Xtensa **`Gpio.OpenDrain`（开漏输出）** ✅（2026-10-30）

### 71.1 做了什么

回 TRM v1.8 取证：**p.477 §6.5.2 步骤 2**「For an open drain output, set the bit
`GPIO_PINx_PAD_DRIVER` in register `GPIO_PINx_REG`」＋ **p.507 Register 6.18**
`GPIO_PINn_REG (0x0074+4n)` 字段表（`PAD_DRIVER` = **bit 2**）。⇒ 每根输出脚都能开漏。

| 落点 | 内容 |
| --- | --- |
| `packages/chip/espressif/esp32s3/chip.toml` | 凡 `Gpio.Output` 的 5 个引脚补 `Gpio.OpenDrain` 能力（+ 文件头注明两条 TRM 出处）|
| `packages/chip/espressif/esp32s3/SOURCE` | 事实表补"GPIO 开漏"（TRM p.477/p.507）与"IO_MUX 引脚字段位"（TRM p.514）两行 |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | ① `GpioFacts.pin_reg0 = 0x0074`；② `emit_gpio_init` 把 `Gpio.OpenDrain`/`open_drain = true` 当**输出**初始化，并额外写 `GPIO_PINn_REG = 1<<2`（PAD_DRIVER）；③ 该寄存器地址按需进字面池（其它示例产物不变）；④ 删掉原来"开漏未接"的 `E8002` 守卫（电平读写本来就走 OUT/IN，写 1 = 释放）|
| 测试 | 新 `gpio_open_drain_sets_the_pad_driver_bit`：`Gpio.OpenDrain on chip.gpio45` ⇒ IO_MUX 写输出配置、`GPIO_PIN45_REG（base+0x74+4*45）` 写 **4（bit2）**、`high()/low()` 走 bank1 的 W1TS/W1TC |

### 71.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **132 passed**（+1）
  gpio_open_drain_sets_the_pad_driver_bit：PAD_DRIVER bit2 与 W1TS/W1TC 轨迹都命中
cargo test -p zl --test xtensa_build → 11 passed
cargo test -p zl-pkg → 54 passed（芯片包能力表改动仍合法）
check-packages → 135 个包结构合规 / 65 个能编译
tools/xtensa-elf2image-compare.py（esptool 4.7.0）→ ✅ 逐字节相同（示例未用开漏 ⇒ 产物未变）
```

### 71.3 未做 / 未验证 ✗

- **真板**：没有 ESP32-S3 ⇒ 开漏波形/上拉电阻没在板上量过（未验证 ✗）；
- 开漏时的内部上/下拉（TRM 步骤 3 提到可配 `FUN_WPU/WPD`）本批不主动配（交给外部上拉）；
- `Gpio.InputPullDown` 在 `spec/stdlib.json` 里还没有这个种类（只有 `Gpio.InputPullUp`），所以下拉输入做不了；
- `every` 频率仍是芯片包 `cpu_hz` 上限假设（真板未验证 ✗）。

**下一步（仍不需要真机）**：UART 接收、`interrupt` 处理器、AVR H4。

---

## 72 本轮进展（续，**不需要真机**）：开漏脚的**读回**验证 ＋ 收官门禁 ✅（2026-10-30）

### 72.1 做了什么

`§71` 只验证了开漏的**写**（IO_MUX 输出配置 + `PAD_DRIVER=bit2` + W1TS/W1TC）。本轮补**读回**：
开漏脚的 IO_MUX 输出配置里 `FUN_IE=1`（0x1A00 已含 bit9），所以 `is_high()/is_low()` 走 `GPIO_IN`
应当可用。测试里预置输入寄存器的高/低各读一次：

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs`（测试） | `gpio_open_drain_sets_the_pad_driver_bit` 扩充：`set_peri_word(GPIO_IN, 1<<13)` ⇒ `is_high()` 为真（state=1）；清 0 ⇒ 为假（state=0）|

### 72.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **132 passed**（同一测试内 +2 断言）
  gpio_open_drain_sets_the_pad_driver_bit：PAD_DRIVER=bit2 ＋ W1TS/W1TC ＋ **读回高/低**
```

### 72.3 未做 / 未验证 ✗

- **真板**：没有 ESP32-S3 ⇒ 开漏读回的电平没在板上量过（未验证 ✗）；
- `Gpio.InputPullDown` 在 `spec/stdlib.json` 里**没有这个种类**（本轮不动规范层）；
- UART 接收、`interrupt` 处理器、AVR H4 仍未做。

**下一步（仍不需要真机）**：UART 接收（需 `Empty`/长度类型下译）、`interrupt` 处理器、AVR H4。

---

## 73 本轮进展（续，**不需要真机**）：**`Gpio.InputPullDown`（下拉输入）** —— 规范 → 后端 → 芯片包三层打通 ✅（2026-10-30）

### 73.1 背景

`Gpio.InputPullDown` 之前**在 `spec/stdlib.json` 里根本没有这个种类**（只有 `Gpio.Input`/
`Gpio.InputPullUp`），所以"下拉输入"在语言层不可表达。本轮三层一起动：

| 层 | 落点 | 内容 |
| --- | --- | --- |
| 规范 | `spec/stdlib.json` | Gpio 族 `paths` 加 `Gpio.InputPullDown`；`pinRoles` 加一条 `{input: true, pull: "down"}`（C 后端按 pinRoles 自动生成 `zl_gpio_init_input_pin(..., ZL_PULL_DOWN)`，而 `ZL_PULL_DOWN` 与 C3 等 `registers.c` 早已支持）|
| 规范 | `crates/zl-spec/src/stdlib.rs` | 由 `tools/gen-stdlib.py` 重新生成（19 个种类 / 17 配置参数 / 75 方法 / 25 内建），`--check` 通过 |
| 规范/文档 | `spec/stdlib.md`、`docs/05`、`docs/07` | 种类表与 pinRoles 列表补 `Gpio.InputPullDown`（并删掉"今天语言层不可表达"的旧注）|
| 后端 | `crates/zl-cgen-xtensa/src/mir_lower.rs` | `GpioFacts.iomux_input_pulldown_value = 0x1280`（MCU_SEL=0x1000|FUN_IE=0x200|**FUN_WPD=bit7=0x80**；TRM **p.514**）；`emit_gpio_init` 加下拉分支；字面池按需收录该值 |
| 芯片包 | `packages/chip/espressif/esp32s3/chip.toml` + `SOURCE` | 凡 `Gpio.InputPullUp` 的输入脚补 `Gpio.InputPullDown` 能力；文件头与 SOURCE 写 TRM p.514 的 `FUN_WPD=bit7` 出处 |
| 测试 | `crates/zl-cgen-xtensa` | 新 `gpio_input_pulldown_configures_the_iomux_wpd_bit`：IO_MUX_GPIO0 写 **0x1280**，且输入低 ⇒ `is_low()` 为真 |

### 73.2 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → **133 passed**（+1）
cargo test -p zl-spec → 4 passed ｜ zl --test xtensa_build → 11 passed
tools/gen-stdlib.py --check → 最新（19 种类 / 17 配置 / 75 方法 / 25 内建）
check-stdlib-methods → 143 项通过 ｜ check-doc-snippets → 73 块通过
check-packages → 135 结构合规 / 65 能编译 ｜ check-docs / gen-docs-site --check / check-doc-status 全绿
```

### 73.3 未做 / 未验证 ✗

- **真板**：没有 ESP32-S3 ⇒ 下拉电阻的实际电平/阻值没在板上量过（未验证 ✗）；
- 只有 **S3** 芯片包标了 `Gpio.InputPullDown`（其它芯片要各自查数据手册确认 `FUN_WPD`/CNF 是否支持后再标，**不按芯片推**）；
- 8051/AVR 等后端仍按各自子集点名；`every` 频率仍是 `cpu_hz` 上限假设（真板未验证 ✗）。

**下一步（仍不需要真机）**：给其它芯片补下拉能力（逐颗查手册）、UART 接收、`interrupt`、AVR H4。

---

## 74 本轮进展（续，**不需要真机**）：**ESP32-C3** 也标上 `Gpio.InputPullDown`（逐颗查手册）✅（2026-10-30）

### 74.1 做了什么（§73 的延续：不按芯片推，逐颗取证）

| 落点 | 内容 |
| --- | --- |
| `packages/chip/espressif/esp32c3/chip.toml` | 22 只 GPIO 里凡标 `Gpio.InputPullUp` 的脚补 `Gpio.InputPullDown`（文件头注明出处）|
| `packages/chip/espressif/esp32c3/SOURCE` | 新增「GPIO 上下拉（2026-10-30）」节：`registers.c` 的 `ZL_C3_FUN_PD (1u << 7)` ＋ esp-idf `soc/esp32c3/include/soc/io_mux_reg.h` 的 `FUN_IE (BIT(9)) / FUN_PU (BIT(8)) / FUN_PD (BIT(7))`；并注明"真板未验证" |
| 测试 | `crates/zl/tests/hal_esp32c3.rs` 新增 `pins_with_pullup_also_support_pulldown`：**上拉与下拉成对**、下拉脚必是输入脚、22 只脚全对上拉/下拉 —— 能力表不许只标一半 |

> 为什么只做 C3：`registers.c` 的 `zl_gpio_init_input_pin()` 对 `ZL_PULL_UP/DOWN` 都写同一组
> IO_MUX 字段（位号有 esp-idf 头文件出处），是**本仓库里除 S3 外唯一"下拉路径 + 出处"都齐**的
> 芯片。其它芯片（STM32/GD32/CH32/RP2040/C6）下一轮逐颗查数据手册页再标，不按家族推。

### 74.2 证据（可复跑）

```
cargo test -p zl --test hal_esp32c3 → **8 passed**（+1）
  pins_with_pullup_also_support_pulldown：22 只脚上拉/下拉成对、下拉 ⇒ 输入
check-packages → 135 结构合规 / 65 能编译 ｜ check-assertions → 100 文件 / **1544** 条 / 0 弱断言
```

### 74.3 未做 / 未验证 ✗

- **真板**：没有 ESP32-C3 开发板 ⇒ 下拉电阻实际值与电平没量过（未验证 ✗）；
- C6 的 `rom_pad_pulldown` 走 ROM API（出处是 ROM 函数表，本轮未逐条取证）⇒ 暂不标；
- STM32/GD32/CH32/RP2040 的 `registers.c` 已有下拉分支，但引脚能力表要逐颗查手册后标；
- 8051/AVR 等后端仍按各自子集点名。

**下一步（仍不需要真机）**：给 STM32/GD32/CH32/RP2040/C6 逐颗取证后标下拉能力；UART 接收；AVR H4。

---

## 75 本轮进展（续，**不需要真机**）：**STM32F103C8T6** 标上 `Gpio.InputPullDown` ＋ 生成物断言 ✅（2026-10-30）

### 75.1 做了什么（§74 的延续）

| 落点 | 内容 |
| --- | --- |
| `packages/chip/st/stm32f103c8t6/chip.toml` | PC13 / PA0 两只输入脚补 `Gpio.InputPullDown`（此前只有 `Gpio.InputPullUp`）|
| `packages/chip/st/stm32f103c8t6/registers.c` | 修正过时注释：以前写"`pull` 只可能 NONE/UP —— 语言层 `Gpio.InputPullDown` 今天不存在"；现在它存在，`else` 支（清 ODR 位）**就是下拉路径**，按 RM0008 表 20「输入模式」（ODR=1 上拉、ODR=0 下拉）|
| `packages/chip/st/stm32f103c8t6/SOURCE` | 事实句补明"ODR=1 上拉、ODR=0 下拉（RM0008 表 20）⇒ 上/下拉都能表达（2026-10-30）"|
| 测试 | `crates/zl/tests/gpio_input.rs` 新增 `pull_down_input_selects_the_down_pull_role`：临时工程 `periph btn: Gpio.InputPullDown on chip.pa0` 能构建（⇒ 规范种类、芯片包能力、HIR E9010 三层都通）＋ `--emit-c` 解析 `zl_pin_pull[]` = **[2]**（`ZL_PULL_DOWN` 的数值来自 `spec/stdlib.json` 的 pinRoles）|

### 75.2 证据（可复跑）

```
cargo test -p zl --test gpio_input → **4 passed**（+1）
  pull_down_input_selects_the_down_pull_role：构建通过 ＋ zl_pin_pull = [2]
check-packages → 135 结构合规 / 65 能编译
```

### 75.3 未做 / 未验证 ✗

- **真板**：蓝药丸上没实测下拉后的电平（未验证 ✗）；
- 其余 STM32/GD32/CH32/RP2040/C6 仍逐颗待取证；
- 8051/AVR 等后端仍按各自子集点名；`every` 频率仍是 `cpu_hz` 上限假设（真板未验证 ✗）。

**下一步（仍不需要真机）**：给 GD32/STM32F4/H7/G4/G0、CH32V003、RP2040、C6 逐颗取证后标下拉能力；UART 接收；AVR H4。

---

## 76 本轮进展（续，**不需要真机**）：下拉能力再扩 **RP2040 / RP2350 / GD32F103 / GD32VF103** 四颗 ✅（2026-10-30）

### 76.1 做了什么（逐颗取证，不按家族推）

| 芯片包 | 引脚数 | 出处（都是包内已有的引用，不新造）|
| --- | --- | --- |
| `raspberrypi/rp2040` | 30 只脚补 `Gpio.InputPullDown` | pico-sdk `hardware/regs/pads_bank0.h` 的 `IE`/`PUE`/`PDE` 位（逐文件 SHA-256 已在包内 SOURCE 表格登记）；`registers.c` 的 `ZL_RP_PAD_PDE_LSB` 分支 |
| `raspberrypi/rp2350` | 30 | 同上（pico-sdk `rp2350` 那份 `pads_bank0.h`）|
| `gigadevice/gd32f103c8t6` | 28 | GD32F10x 用户手册 **UM §7.5.1 p.170**：输入模式 CTL=10 时由 **OCTL** 选上/下拉；`registers.c` 用 BOP 置/复位 |
| `gigadevice/gd32vf103cbt6` | 28（同时补了 `Gpio.InputPullUp`）| GD32VF103 **UM Rev1.5 §7.1 p.101**（每根 GPIO 都能配成输入）＋ **§7.5.1 p.111–113**（CTL=10 输入、OCTL 选上/下拉）；该芯片包此前**两只输入档都没标** |

每个包的 `SOURCE` 末尾新增「GPIO 上下拉（2026-10-30）」一节：写清驱动里的上下拉实现与出处，
并注明**真板未验证**。

### 76.2 证据（可复跑）

```
check-packages → 135 结构合规 / 65 能编译（4 个包的 caps/SOURCE 改动仍合规）
cargo test -p zl-pkg → 54 passed
cargo test -p zl --test gd32vf103_gpio_sweep → 6 passed（扫描夹具读 caps 的表没被改坏）
cargo test -p zl --test gpio_input → **5 passed**（+1）
  pull_down_input_builds_for_gd32vf103：rv32imac 真机档构建通过 ＋ `zl_pin_pull = [2]`
  ＋ 断言 GD32VF103 `registers.c` 的下拉走 OCTL 清位（BOP 高 16 位）
```

### 76.3 未做 / 未验证 ✗

- **真板**：四颗芯片都没有实测量过下拉电平（未验证 ✗）；
- CH32V003 / STM32F4 系列（F401/F411/F407/F411/F429 等）/ STM32H7/G4/G0 / C6 仍逐颗待取证
  （它们的 `registers.c` 已有下拉分支，但要么缺手册页引用、要么走 ROM API）；
- 8051/AVR 等后端仍按各自子集点名。

**下一步（仍不需要真机）**：CH32V003 与 STM32F4 系列取证后标下拉；UART 接收；AVR H4。

---

## 77 本轮进展（续，**不需要真机**）：**CH32V003** 标上下拉 ＋ 跨包能力表不变量测试 ✅（2026-10-30）

### 77.1 做了什么

| 落点 | 内容 |
| --- | --- |
| `packages/chip/wch/ch32v003/chip.toml` | 18 只脚（凡 `Gpio.InputPullUp` 的）补 `Gpio.InputPullDown`；文件头写清出处：厂商 EVT 源码 `ch32v00x_gpio.c` 的 `GPIO_Init`（包内已登记逐文件 SHA-256）——`GPIO_Mode_IPU = 0x48` / `GPIO_Mode_IPD = 0x28` 都写 CFGLR 的 4 位 `0b1000`（CNF=10 上/下拉输入），方向由 `BSHR` 置位（上拉）/`BCR` 清位（下拉）选；参考手册 V1.6 §7.2 模式表 p.53–55 同义 |
| `packages/chip/wch/ch32v003/SOURCE` | 新增「GPIO 上下拉（2026-10-30）」一节（同上事实 ＋ 真板未验证 ✗）|
| `crates/zl/tests/chip_packages.rs` | 新增 **`pin_caps_never_mark_half_a_pull_role`**：扫全官方芯片包 `chip.toml`，断言①`Gpio.InputPullDown` ⇒ 必须有 `Gpio.InputPullUp` 与 `Gpio.Input`；②`Gpio.InputPullUp` ⇒ 必须有 `Gpio.Input`；③已补下拉的 8 个包（S3/C3/F103/GD32F103/GD32VF103/RP2040/RP2350/CH32V003）一个都不许掉 —— 防"补数据时漏标" |

> 顺手修了一次**自己造成的事故**：给 CH32V003 插入说明块时把文件头注释劈断了（`# 由 zl svd 生成…（`
> 与下一行 `[pin.*]` / `[clock]` 等手写段会被保留）` 拆成两句），`check-packages` 立刻报
> `E9145: chip.toml 缺少关键字段` —— 已修复并复跑门禁全绿（这条也说明门禁真的在拦）。

### 77.2 证据（可复跑）

```
cargo test -p zl --test chip_packages pin_caps → **1 passed**
  pin_caps_never_mark_half_a_pull_role：20+ 个官方芯片包逐个扫，0 条半标；8 个包都有下拉
check-packages → 135 结构合规 / 65 能编译（修好后）
```

### 77.3 未做 / 未验证 ✗

- **真板**：CH32V003 上的下拉电平没量过（未验证 ✗）；
- STM32F4 全系 / H7 / G4 / G0 / C6 仍逐颗待取证（F4 各包只有 SVD、没有手册页出处；C6 走 ROM API）——
  **没有出处就不写**，宁可不标；
- 8051/AVR 等后端仍按各自子集点名。

**下一步（仍不需要真机）**：STM32F4/H7/G4/G0 补手册页出处后标下拉；UART 接收；AVR H4。

---

## 78 本轮进展（续，**不需要真机**）：**ESP32-C6** 标上下拉（ROM API 出处）✅（2026-10-30）

### 78.1 做了什么

C6 的上下拉走 **ROM API**（不是 IO_MUX 寄存器）：`gpio_pad_pullup`（`0x400006fc`）/
`gpio_pad_pulldown`（`0x400006f8`），地址与出处本来就在包内 SOURCE 的「ROM 符号表」里
（`rom.ld:270/271`，原型 `esp_rom/include/esp32c6/rom/gpio.h`，vendor 副本带 SHA-256）。

| 落点 | 内容 |
| --- | --- |
| `packages/chip/espressif/esp32c6/chip.toml` | 31 只脚（凡 `Gpio.InputPullUp`）补 `Gpio.InputPullDown`；文件头写清 ROM API 与地址出处 |
| `packages/chip/espressif/esp32c6/SOURCE` | 新增「GPIO 上下拉（2026-10-30）」一节（同上 ＋ 真板未验证 ✗）|
| `crates/zl/tests/chip_packages.rs` | 不变量测试的"已补下拉包"清单加 `espressif/esp32c6`（防回退）|

> 又是同一类**自己造成的事故**：插说明块时落在文件头注释中间，把 `# 由 zl svd 生成…（` 与
> `[pin.*]` / `[clock]` 等手写段会被保留）` 劈断 ⇒ `check-packages` 报 `E9145: chip.toml 缺少关键字段`。
> 已修复复跑全绿。教训记下：**插入注释前要先看文件头是否含 `[pin.` 字样**（这两颗包的头注释都有）。

### 78.2 证据（可复跑）

```
check-packages → 135 结构合规 / 65 能编译（修好后）
cargo test -p zl --test chip_packages pin_caps → 1 passed（9 个包有下拉，0 条半标）
cargo test -p zl-pkg → 54 passed
```

### 78.3 未做 / 未验证 ✗

- **真板**：C6 上的下拉电平没量过（未验证 ✗）；
- STM32F4 全系 / H7 / G4 / G0 仍缺**手册页出处**（包内只有 SVD）⇒ 宁可不标；H7/G4/G0 的
  `registers.c` 虽已有 PUPDR 分支，但没有出处就不写；
- 8051/AVR 等后端仍按各自子集点名。

**下一步（仍不需要真机）**：STM32F4/H7/G4/G0 补手册页出处后标下拉；UART 接收；AVR H4。

---

## 79 本轮进展（**多 agent 并行批次**，全部硬件无关）：Xtensa UART RX ＋ AVR SPI 主机 ＋ 下拉能力再扩 8 包 ✅（2026-10-31）

用户授权"多开 subagent"，本轮用 3 个 teammate 并行做三条互不重叠的线（任务板 `task-1/2/3`，
写入范围先划分：`packages/chip` / `crates/zl-cgen-xtensa` / `crates/zl-cgen-avr`），Lead 负责
清单对账（`docs/22` T4/H4）＋ 补 e2e ＋ 独立复核（全门禁 ＋ 两条金标准对拍）。

### 79.1 Xtensa **UART RX**（teammate `xtensa-uart-rx`；PROGRESS §79-A）

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | ① `UartFacts` 补 RX 事实：`UART_STATUS` = +0x1C、`RXFIFO_CNT[9:0]`（TRM **p.961**），`UART_FIFO` = +0x00、读 = RX 出队（**p.947 / p.928**），RX 脚 GPIO44 的 IO_MUX 值 0x300（Function 0 = U0RXD；**p.494/499/514**）；② `Cg::uart_read`：读 STATUS → 清位取 `RXFIFO_CNT`（SLLI/SRLI 拆块）→ 0 则哨兵 `0xFFFF_FFFF`（= `Empty`），否则 `l8ui` 读 FIFO 得 0..255（= `Ok(字节)`）；③ **联合值约定**（写进模块头/注释/`docs/23`）：只对内建 `Ok(u8)+Empty` 用哨兵，其它联合/`Expr::Variant` 仍 `E8002`；④ 语句位置 `match` 下译（源码顺序分派、每处 match 独立绑定槽、遮蔽同名局部）；⑤ **`u8` 值类型**（零扩展、`as u8` 截断、算术掩码回 8 位）|
| `crates/zl/tests/xtensa_build.rs`（Lead 补）| 新 e2e `uart_rx_match_lowers_into_a_buildable_image`：临时工程 `Uart on chip.u0txd` + `Uart on chip.u0rxd`，`match keyboard.read()` 两支；断言构建成功、无 `E8002`、五件产物齐、指令清单首址在 IROM、**扁平镜像里含 UART0 基址 0x6000_0000 的小端 4 字节**（FIFO 读的池字）|
| 证据 | `cargo test -p zl-cgen-xtensa` → **141 passed**（+8：读字节/空 FIFO/两种分支顺序/嵌套槽位/TX+RX 同程序/绑 TX 脚报错/值位置 match 报错/u8 零扩展与回绕）；`clippy -p zl-cgen-xtensa -D warnings` 0；`cargo test -p zl --test xtensa_build` → **12 passed** |
| 未做 ✗ | `take_line`/`take_frame`/`rx_len`/`flush`/`on rx_line`；值位置 `match`（`state.x = match …`）；用户自定义联合/`state` 联合字段；**TX 仍只收编译期字节**（`write([b])` 运行期字节未接 ⇒ 还写不回刚读到的字节，echo 要等这一项）；波特率/接收时钟仍假设 ROM/二级引导配好（**真板未验证 ✗**）|

### 79.2 AVR **SPI 主机**（teammate `avr-spi`；PROGRESS §79-B）

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-avr/src/lib.rs` | `AvrSpi`（PB5=SCK/PB4=MISO/PB3=MOSI；引脚 p.3＋§13.3.1 p.65 Table 13-3、方向 p.66）；`spi_clock_div`（Table 18-5 **p.141**：取不超过 hz 的最快档，慢于 fosc/128 ⇒ 编译期 `E8002`）；初始化 DDRB(MOSI/SCK) ＋ SPSR(SPI2X) ＋ SPCR(`SPE|MSTR|CPOL/CPHA|SPR1:SPR0`，位号 **p.140**)；`spi.write` / `spi.transfer(MOSI, inout MISO)` 逐字节 `OUT SPDR → IN SPSR/SBRS SPIF 轮询 → IN SPDR`（**p.137/p.141**，读 DR 清 SPIF 不能省）；为 `inout` 缓冲新增 `state` 定长 `u8[N]`；误用一律 `E8002` 点名 |
| `packages/chip/microchip/atmega328p/` | `chip.toml` 补 `SPCR=0x4C / SPSR=0x4D / SPDR=0x4E`（**p.279** Register Summary）；`SOURCE` 新增 §6「SPI 主机」（引脚复用/寄存器与位/初始化/分频/传输时序/未做清单，全部带页号）|
| `crates/zl/tests/avr_build.rs` | 新端到端 `avr_spi_master_emits_init_and_byte_transfer_sequences`：临时工程 `Spi.Master(mode=0,hz=1e6) on chip.pb5`，解析自算 HEX 断言 `SBI DDRB,3/5`、`LDI r16,0x51 + OUT SPCR`、4×（OUT SPDR/IN SPSR/SBRS 7/IN SPDR）、MISO 的 `STS` 写回 |
| 证据 | `cargo test -p zl-cgen-avr` → **55 passed**（+8）；`clippy -p zl-cgen-avr -D warnings` 0；`cargo test -p zl --test avr_build` → **6 passed** |
| 未做 ✗ | **真板未验证 ✗**（没有 SPI 从机/示波器）；SS 片选不配（应用用 `Gpio.Output` 管）；SPI 中断/从机/LSB-first/运行期长度不做；I²C/ADC 与环溢出标记仍未做 |

### 79.3 `Gpio.InputPullDown` 能力再扩 **8 个芯片包（+335 脚）**（teammate `chip-caps`；PROGRESS §79-C）

| 包 | 脚数 | 出处 |
| --- | --- | --- |
| st/stm32f401ccu6 / f407vgt6 / f411ceu6 / g070rbt6 / g431cbt6 / g474ret6 / h743vit6 | 36 / 82 / 36 / 59 / 38 / 52 / 82 | 各包 **vendor SVD 的 `PUPDR` 枚举**（`Floating=0 / PullUp=1 / PullDown=2`，逐包给出 SVD 的 SHA-256 与精确行号；`addressOffset 0xC`）|
| st/stm32f103cbt6 | 2（PC13/PA0）| **RM0008 §9.1.4 CRL/CRH ＋ 表 20「输入模式」**（CNF=10 时 ODR 位选上/下拉；包内 `registers.c` 注释已有原文）＋ 同芯片 c8t6 已补的口径 |

- 每包 `SOURCE` 末尾新增「## GPIO 上下拉（2026-10-31）」：实现位置/字段位、出处、能力表同步、**真板未验证 ✗**。
- **如实不标** 4 个"只有 `registers.h`、没有 GPIO 驱动实现"的包：`esp8266` / `ch592f` / `stc8h8k64u` / `atmega328p`；并用反例证明门是真的：对 esp8266 的 gpio0 写 `Gpio.InputPullDown` ⇒ `E9010 引脚能力不符`，**无产物**（不会假成功）。
- 行为证据：`Gpio.InputPullDown on chip.pa0`（f401 / f103cbt6）实建成功且生成的 C 里 `zl_pin_pull[] = { 2u }`（`ZL_PULL_DOWN`）。
- 证据：`check-packages` 通过（135/65）｜`cargo test -p zl-pkg` **54 passed**｜`cargo test -p zl --test chip_packages pin_caps` 通过（**17 个包**有下拉、0 条半标，测试清单已加这 8 包）。

### 79.4 Lead 侧复核（不看 teammate 的自述，只看可复跑输出）

```
cargo test -p zl-cgen-xtensa 141 ✓ ｜ zl-cgen-avr 55 ✓ ｜ zl-pkg 54 ✓ ｜ zl-esp-image 33 ✓
cargo test -p zl --test xtensa_build 12 ✓ ｜ avr_build 6 ✓ ｜ chip_packages::pin_caps ✓
check-packages 135/65 ✓ ｜ check-assertions 100 文件 / **1554** 条 / 0 弱断言 ✓
check-docs ✓ ｜ gen-docs-site --check EXIT=0 ｜ check-doc-status 75 页 ✓
gen-stdlib --check ✓ ｜ check-stdlib-methods 143 ✓ ｜ check-doc-snippets 73 块 ✓
clippy --workspace --all-targets -D warnings → 0 ✓
金标准①：esptool 4.7.0 对拍 → ✅ 逐字节相同（65840 B）
金标准②：examples/gd32vf103-hello app.bin 与 H9 前基线**逐字节相同** ✓
```

（复核时发现并修掉 Lead 自己新 e2e 的 2 处**弱断言**：`contains("420000")` 数字子串、`exists()` 存在性；
已改成解析后比较与读回非空断言 —— `check-assertions` 从红转绿。）

### 79.5 仍未做 / 未验证 ✗

- 三条线**全部没有真板验证**（没有 ESP32-S3/UNO/SPI 从机/示波器）：RX 的波特率与接收时钟、SPI 的
  SCK 波形与 MISO 回读、各芯片下拉的阻值/电平，都是"只到构建与代码生成级"；
- Xtensa：`take_line`/值位置 `match`/用户联合/`interrupt`/SPI/I²C/ADC；**TX 运行期字节**（echo 的前置）；
- AVR：I²C/ADC、`/` `%`、SS 片选、SPI 从机/中断/运行期长度；
- `docs/22` T4/H4 已同步记这一批（含"如实不标"的 4 个包）。

---

## 80 本轮进展（**多 agent 批次·二**，全部硬件无关）：8051 `for` 循环 ＋ 文档/能力矩阵对账 ＋ 规范旧注修正 ✅（2026-10-31）

### 80.1 8051 后端补 `for i in lo..hi`（Lead 自己写；§79 的 AVR/Xtensa 之外的第三条后端）

`crates/zl-cgen-8051` 的 IR **没有 `for`**，以前 `for` 直接 `E8002`。本轮在**下译层**把它下沉成
IR 已有的形状（不动 IR/编码器）：

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-8051/src/lower.rs` | ① `stmts()` 改 `flat_map`，新增 `stmt()` 把 `ForRange` 单独分流（其余仍走 `stmt_one()`，既有分支一行不动）；② `for_range()`：`let i: T = lo; let __zl_for_hi_N: T = hi; while i < hi_N { body; i = i + 1 }`（上界**只求值一次**；循环变量/上界**同宽** u8 或 u16）；③ 混宽界 / `u32` 界 → `E8002` 点名；④ 模块头支持表同步（`for` 从"点名"移到"支持"，`break`/`continue` 仍点名）|
| 测试 | 单元 2 条：`for_range_lowers_to_two_lets_and_a_while`（逐条核 IR：两条 `Let` ＋ `While`、`Cmp::Lt`、循环体末尾 `i = i + 1`、两个变量都进 globals、**下沉后的 IR 能真出机器码**）；`for_range_mixed_or_u32_bounds_are_named`。e2e 1 条：`mcs51_build_supports_for_range_as_a_real_loop` —— 真构建 + **解析逐字节清单**断言 `CPL P3.4`（`B2 B4`）只出现 **1 次**（多了就是把循环展开了）＋ `app.bin` 与清单逐字节一致 |

### 80.2 文档/能力矩阵对账（teammate `docs-reconcile`）

teammate 逐文件核实代码后改了 10 个文件（**先核实再改，不删断言**）：`docs/15`（2 条追记）、
`docs/17`、`docs/19`、`docs/21`、`docs/22`、`docs/23`、`spec/stdlib.md`、
`packages/target/espressif/xtensa-lx7/target.toml`、`packages/target/zhul/avr/target.toml` ＋
docs-site 生成物。关键修正（都是"文档在说假话"）：

| 假话 | 改成 |
| --- | --- |
| `docs/23 §7.3` "10 条测试 / 96 条编码测试"、"余项里 if 表达式/数组/`every`/开漏没做" | 实测 **142 条** crate 测试（`isa` 15 条指令/36 条编码测试）；余项按 10-29/30 已落地重写（真正余项：窗口 ABI、SPI/I²C/ADC/PWM、记录/字符串、值位置 `match`、interrupt、`take_line`、**TX 运行期字节**、二级引导）|
| `docs/23 §7.4` "`state` 只能全零初值"、"分区表不由本仓库产出" | 标量非零初值已支持（10-29）；分区表已产出（10-29），只缺二级引导 |
| `docs/17 §4.1` 芯片 20 颗 / 板 11 块 | **21 颗 / 14 块**（缺的 `esp32s3` 行补上；板数指向 `docs/24 §3`，不替没证据的板编格）|
| `docs/17 §38.x` AVR "未支持：`-`/`*`/SPI/函数调用…" | 改准：`-`/`*`(u8/u16)/SPI 主机/无参函数调用/`state u8[N]`/`match read()` 已落地；`/` `%`、u32 乘、`Gpio.Input` 仍点名；e2e 4→6、单测 34→55 |
| `docs/19 §2` C3 应用输出 "未验证" | **✅（10-20 `C3-ALIVE`，`docs/19 §3.5`）**；新增 **§8**：Xtensa 数组/`every`+`after`/GPIO 上下拉开漏/UART RX、AVR SPI 等 **七行全部登记"未验证 ✗"**（不许写已验证）|
| `spec/stdlib.md` "语言层今天表达不出下拉"、`docs/15 D6` | 2026-10-30 起已支持（`paths`/`pinRoles`/17 包）|
| `packages/target/espressif/xtensa-lx7/target.toml` 的 `[target].notes` "自研后端未实现；ESP8266 编码器只有 15 条指令" | 改成现状（已接 `zl build`、已支持/仍缺、真板未验证 ✗）；AVR target 包补"已支持/不支持"清单 |
| `docs/21` | 新增 **§11「最后核对（2026-10-31）」**：8 条能力 × 代码位置 × 文档处理 ＋ 未改清单 N1–N6 |

### 80.3 规范旧注修正（Lead 补 teammate 的 N1）

`spec/stdlib.json` 的 `pinRoleNote` 仍写「`Gpio.InputPullDown` 今天**不在语言层**（paths 里没有
这个名字，芯片包 caps 也写不出来）」—— 与 10-30 的落地直接矛盾。已改成现状（2026-10-30 起
`paths`/`pinRoles` 都有、17 个芯片包已标），并 `tools/gen-stdlib.py` 重生成（`--check` 绿）。

### 80.4 证据（可复跑）

```
cargo test -p zl-cgen-8051            → **31 passed**（+2 单测）
cargo test -p zl --test mcs51_build   → **6 passed**（+1 e2e；`CPL P3.4` 只 1 份）
cargo clippy -p zl-cgen-8051 -D warnings → 0
check-assertions → 100 文件 / **1556** 条 / 0 弱断言
gen-stdlib --check → 最新（19 种类/17 配置/75 方法/25 内建）
check-docs / gen-docs-site --check / check-doc-status / check-doc-snippets / check-shared-facts 全绿（teammate 复核）
```

### 80.5 未做 / 未验证 ✗

- 8051：`break`/`continue`、`Gpio.Input`、u32、除法/取模、函数调用、`assert`/`panic` 仍点名；
  **真板未验证 ✗**（没有 STC8H8K64U 板在手）；
- 文档对账遗留（`docs/21 §11` N2–N6）：`crates/zl-cgen-avr` 与 `crates/zl-cgen-xtensa` 的模块头还有
  陈旧表述（**正在被另两个 teammate 改，本轮不碰**）；3 个新板级包未进 `docs/19 §2` 真板矩阵；
  `docs/22 §8` 仍是 10-22 的优先级快照（整体重排会牵动交叉引用，未动）。

---

## 81 本轮进展（**多 agent 批次·二收尾**，全部硬件无关）：Xtensa TX 运行期字节（echo 打通）＋ AVR I²C 主机 ＋ 陈旧断言清理 ✅（2026-10-31）

### 81.1 Xtensa **TX 运行期字节** —— echo 现在能在语言层写出来（teammate `xtensa-tx-runtime`）

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | ① `write([expr…])` 的元素可为**运行期 `u8` 表达式**（Local/StateField/Index/Bin/Cast），与常量混排**按源码顺序**推；② **整个 `u8[N]` 数组**（局部 `buf` / `state.buf`）可当实参：`pb/end` 指针循环逐字节推（`beq` 到头即停、`l8ui`＋`s8i`）；③ 等空间序列重写为 **2 寄存器**：`l32i STATUS` → `slli 6`（把 bits29..31 的 TXD/RTSN/DTRN 电平**挤出**）→ `srli 15`＋`srli 7`（= 右移 22，SRLI 只有 4 位）→ `srli 6`＋`bnez`（`cnt≥64` ⇔ 半满；FIFO 深度 128 B 有 **TRM p.947** `UART_TX_SIZE` 复位值出处，阈值必须是 2 的幂否则点名内部不变量）；④ `write_line` 仍末尾追加编译期 CRLF |
| `crates/zl/tests/xtensa_build.rs` | e2e：临时工程 `on chip.u0txd`＋`u0rxd`，`match rx.read() { b => { tx.write([b]) } … }` 真构建；**解码 `app.lst` 的 24 位指令字 ＋ `app.hex` 字面池**，断言存在 `l32r → 0x6000_0000` 及随后的 `l8ui aT,aS,0`（RX 出队）与 `s8i aT,aS,0`（TX FIFO 写）——不是子串/非空 |
| 事实出处 | TRM **p.961**（`UART_STATUS.TXFIFO_CNT[25:16]`，且 29..31 是 TXD/RTSN/DTRN 电平）、**p.947**（FIFO 寄存器、`UART_TX_SIZE` 默认 128 B）、**p.928**（写 FIFO 路径原文） |
| 证据 | `cargo test -p zl-cgen-xtensa` → **147 passed**（+6：echo 字节序列、TX 满轮询（TXFIFO_CNT=100 时 150 步不写）、混排保序+CRLF、`state` 字段、局部数组整体推、`state` 数组含运行期元素）；`cargo test -p zl --test xtensa_build` → **13 passed** |
| 未做 ✗ | `str` 变量/视图写 TX、4 字节元素数组整体、值位置 `write`、运行期字节表达式里含函数调用（根位置调用限制）都 `E8002`；**真板未验证 ✗**（波特率/接收时钟仍假设引导已配好）|

### 81.2 AVR **I²C（TWI）主机最小闭环**（teammate `avr-i2c`）

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-avr/src/lib.rs` | `AvrI2c`（PC5=SCL / PC4=SDA；`TWEN` 接管引脚 ⇒ **不配 DDRC/PORTC**，出处 p.68/Table 13-7 p.69）；`i2c_twbr`（`SCL = F_CPU/(16+2·TWBR·Prescaler)` **§21.5.2 p.180**，预分频 1 见 **Table 21-8 p.200**；取不超频的最小 TWBR，>255 点名）；初始化 TWSR/TWBR/TWCR；`write`/`read`/`write_read` 的**语句位置**时序（START→SLA+R/W→数据→（重复起始）→STOP；状态码按 **Table 21-3 p.186 / Table 21-4 p.189** 校验；STOP 后 TWINT 不置位见 p.182）；**非期望状态码 ⇒ 跳 `__i2c_halt__` 停机**（不静默当成功，停机点只在真用 I²C 时发射）；13 类误用全 `E8002` 点名 |
| `packages/chip/microchip/atmega328p/` | `[pin.pc5]`/`[pin.pc4]`（caps 含 `I2c.Master`）＋ `[avr.reg]` `TWBR=0xD8/TWSR=0xD9/TWDR=0xDB/TWCR=0xDC`（**p.276 Register Summary**）；`SOURCE` 新增 **§7 I²C 主机**（引脚/寄存器/公式/时序/未做，页号全标）|
| 证据 | `cargo test -p zl-cgen-avr` → **62 passed**（+7）；`cargo test -p zl --test avr_build` → **7 passed**（新端到端：独立解码 HEX 断言 `TWBR=12/TWSR=0/TWCR=TWEN`、TWCR 写序列 `0xA4/0x84/0x94/0xC4`、`SLA 0xA0/0xA3`、`TWDR` 写 7、11 条停机 `JMP`）；`check-packages` 通过 |
| 未做 ✗ | **真板未验证 ✗**（没有 I²C 从机；SCL 波形/时钟拉伸/上拉没实测）；`probe`（bool 结果骨架 `if` 用不了）、`match bus.write(...)`（4 变体联合的**运行期 tag 分派**未做）、`Timeout`（手册无超时值 ⇒ 不编假超时）、从机模式、TWI 中断、运行期地址 |

### 81.3 Lead 侧清理：陈旧断言（docs/21 §11 的 N1–N3 ＋ TX 运行期字节 6 处）

teammate `docs-reconcile` 发现 3 处"代码注释/规范旧注"在它的写范围外，本轮由 Lead 清掉：

| 陈旧断言 | 改成 |
| --- | --- |
| `spec/stdlib.json` 的 `pinRoleNote`："`Gpio.InputPullDown` 今天**不在语言层**（paths 里没有、芯片包 caps 写不出来）" | 现状（2026-10-30 起 `paths`/`pinRoles` 都有、17 个包已标），并 `tools/gen-stdlib.py` 重生成 |
| `crates/zl-cgen-avr` 模块头"有意留白"："**减法**：`SUB` 编码提不出来 ⇒ `-` 点名；**乘除取余**：`*`/`/`/`%` 点名" | 现状：`-`/`-%`（10-20）与 `*`/`*%`（10-22）已落地（编码出处 LLVM AVR 后端逐位对拍）；只剩 `/` `%` 点名 |
| `crates/zl-cgen-xtensa` 的 `critical` 注释："`every`/中断未接" | 现状：`every` 是启动垫片的**协作式轮询**（10-30 已落地，不靠中断）；`interrupt` 未做仍未变 |
| `docs/23 §7.3` / `docs/22 T4` / `docs/21 §11` / `target.toml` 的"UART TX 运行期字节未接" | 全部改成"已支持"（§81.1），并把 `docs/23` 的 crate 测试数 142→**147**、`xtensa_build` 12→**13** |
| `docs/22 H4` / `docs/17` / `docs/19 §8` 的"A I²C 未写" | 改成"I²C 主机最小闭环已落地、真板未验证 ✗"，并补 `probe`/`match`/`Timeout` 未做清单 |

### 81.4 证据（可复跑）

```
cargo test -p zl-cgen-xtensa → 147 ｜ zl-cgen-avr → 62 ｜ zl-cgen-8051 → 31 ｜ zl-pkg → 54 ｜ zl-esp-image → 33
cargo test -p zl --test xtensa_build → 13 ｜ avr_build → 7 ｜ mcs51_build → 6
check-packages 135/65 ✓ ｜ check-docs ✓ ｜ gen-docs-site --check EXIT=0 ｜ check-doc-status 75 页 ✓
gen-stdlib --check ✓ ｜ check-stdlib-methods 143 ✓ ｜ check-doc-snippets 73 块 ✓ ｜ check-shared-facts 11 ✓
check-assertions 100 文件 / 1560 条 / 0 弱断言 ✓ ｜ clippy --workspace -D warnings → 0 ✓
金标准①：esptool 4.7.0 对拍 ✅ **65856 B 逐字节相同**（`app.bin` 280 B @ 0x42000000）
金标准②：gd32vf103-hello 与 H9 前基线逐字节相同 ✓
```

> **镜像尺寸 +16 B 的解释（不是回归）**：`examples/blink-s3` 里有 `console.write("S3-OK\r\n")`，
> 而 §81.1 把"等 TX 空间"的序列**重写**了：旧写法 `l32i STATUS → bge cnt,64`（**有符号**比较，
> 且 `STATUS[31:29]` 是 TXD/RTSN/DTRN 电平 —— 真机上 TXD 空闲为 1 会让计数"永远不满"而**卡死**），
> 新写法 `l32i → slli 6 → srli 15 → srli 7 → srli 6 → bnez`（把高位电平挤出、按 `cnt≥64` 判半满）。
> 这是**修正**，代价是多几条指令：扁平镜像 265→**280 B**、ESP 应用镜像 65840→**65856 B**；
> 与 esptool 的**逐字节一致性仍然成立**（这是本条金标准的判据）。

### 81.5 仍未做 / 未验证 ✗

- 三条线（Xtensa TX 运行期字节、AVR I²C、8051 `for`）**全部没有真板验证**：echo 的串口回环、I²C 的
  SCL/ACK 波形、8051 的循环时序都没在硅上量过；
- Xtensa 仍缺：`take_line`/`flush`、值位置 `match`、用户联合、`interrupt`、SPI/I²C/ADC/PWM、记录/字符串、窗口 ABI；
- AVR 仍缺：I²C 的 `probe`/`match` 联合值/`Timeout`/从机/中断、ADC、`/` `%`、u32 乘、SS 片选；
- 8051 仍缺：`break`/`continue`、`Gpio.Input`、u32、除法/取模、函数调用、`assert`/`panic`；
- 文档：3 个新板级包未进 `docs/19 §2` 真板矩阵（要逐板核证据）；`docs/22 §8` 仍是 10-22 的优先级快照。

---

## 82 本轮进展（**多 agent 批次·三**，全部硬件无关）：Xtensa ADC1 ＋ AVR ADC ＋ 8051 `Gpio.Input` ＋ **修掉 AVR I²C 地址缺陷** ✅（2026-11-01）

三个 teammate（`xtensa-adc` / `avr-adc` / 8051 那条由 Lead 自己做）并行；Lead 另做**集成修复**：
队友报的 AVR I²C 寄存器地址缺陷（真板级 bug）本轮就修掉了。

### 82.1 Xtensa **ADC1 单通道轮询读**（teammate `xtensa-adc`）

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-xtensa/src/mir_lower.rs` | `AdcFacts`（**RTC ADC1 控制器**，寄存器在 SENS = LP+0x800 = **0x6000_8800**，TRM **p.1487–1492** Reg 39.10–39.38）；`emit_adc_init`：开 SARADC 时钟 → 撤复位 → `FORCE_XPD_SAR=2`（强制上电）→ `SAR1_DIG_FORCE=0`（归 RTC 控制器）→ 全通道 **12 dB**（p.1489 Reg 39.13）；每个 ADC1 脚按 TRM **p.480 §6.7.3** 四条步骤配成"模拟、浮空"（`RTC_IO_TOUCH_PADn_REG` = RTC IO 基址+0x84+4n；位段 **p.521** Reg 6.52）；`adc_read`：写 `SAR_MEAS1_CTRL2`（`EN_PAD_FORCE|EN_PAD(ch)|START_FORCE`）→ 再写 `START_SAR` 触发 → 轮询 `DONE_SAR`（bit16，**超时 `ILL` trap，不返回假数据**）→ 读 `DATA_SAR[15:0]` 掩到 12 位 |
| `packages/chip/espressif/esp32s3/` | `[periph.sens]`/`[periph.rtc_io]` 基址；GPIO1..10 标 `"Adc"`（新增 9 个 `[pin.gpioN]`，Datasheet p.16 逐脚对上）；SOURCE 新增「ADC（SAR ADC）」事实表（逐条页号）|
| 通道映射 | **ADC1_CHn = GPIO(n+1)**，三处互证：Datasheet **p.24 Table 2-8** ＋ TRM **p.1468 Table 39.3-1** ＋ TRM **p.495–496 Table 6.13-2**；ADC2（GPIO11..20）**故意不标能力**（仲裁器 p.1474 ＋ DIG ADC2 在 S3 上不正常 p.1466）|
| 证据 | `cargo test -p zl-cgen-xtensa` → **155 passed**（+8：通道映射/初始化写序列逐条 (地址,值)/RMW 保持其它位/12 位掩码/两通道 EN_PAD/子表达式 temp 压力/**超时 ILL trap**/u16 上下文点名）；`xtensa_build` → **14 passed**（+1：解析 HEX/BIN/LST 断言池里有 `0x6000_8800`/`0x6000_8400` 等、`s32i` 落在 SENS+0x00C、写 RTC IO+0x0094 与 +0x0014）|
| 未做 ✗ | **校准**（REGI2C+eFuse 无可引依据 ⇒ 未校准原始码）、**ADC2**、`continuous`/`resolution_bits` 配置（**根因：MIR `Periph` 没有这两个字段**，后端看不到；C 后端同样忽略，属仓库级缺口）、`read_mv`/`conversion`、采样时钟分频（RTC_FAST_CLK 频率未取证）、上电等待、衰减可配；**真板未验证 ✗** |

### 82.2 AVR **ADC 单通道读**（teammate `avr-adc`）

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-avr/src/lib.rs` | `AvrAdc`（PC0..PC5 = ADC0..ADC5；**PC6=RESET 不是 ADC**）、`adc_prescaler`（**Table 23-5 p.219**，16 MHz ⇒ /128 = 125 kHz 落在 50–200 kHz）、初始化（`DIDR0` 省电 ＋ `ADMUX=AVCC/右对齐` ＋ `ADCSRA=ADEN\|ADPS` ＋ **上电丢一次转换**，§23.4 p.208）、`read()`（选通道 → 启动 → `LDS ADCSRA; SBRS ADSC` 轮询自清 → **先 `ADCL` 再 `ADCH`**，§23.2 p.206）；数据地址 `ADCL/ADCH/ADCSRA/ADCSRB/ADMUX/DIDR0 = 0x78–0x7E`（**p.278**）；9 类误用 `E8002`（没绑脚/PC6/芯片无 ADC 事实/分频越界/u8 结果会截 10 位/main 与 `every` 同时读…）|
| 芯片包 | `[avr.reg]` 补 6 个寄存器；`[pin.pc0..pc3]` 新增、pc4/pc5 加 `Adc` cap；SOURCE 新增 §8（8.1–8.6 事实/位/初始化/预分频/未做/读时序，全带页号）|
| 证据 | `cargo test -p zl-cgen-avr` → **68 passed**（+6）；`avr_build` → **8 passed**（+1：解析自算 HEX 断言 DIDR0/ADMUX/ADCSRA/ADSC 轮询/`ADCL`→`ADCH` 顺序/写回 SRAM）|
| 未做 ✗ | **真板未验证 ✗**（没有模拟信号源）、`resolution_bits`/`continuous` 到不了后端（同 §82.1 的 MIR 缺口）、内部 1.1V/外部 AREF、温度通道、ADC6/7、ADC 中断/自动触发、`ADSC` 等待无超时上界 |

### 82.3 8051 **`Gpio.Input` 读引脚**（Lead 自己写）

`crates/zl-cgen-8051` 的 IR 新增 `Expr::GpioBit { port, bit }`；`emit` 编码 **`MOV C, bit`（A2 bit）→ `CLR A`（E4）→ `RLC A`（33）→ 存变量**；`lower` 把 `btn.is_high()/is_low()` 翻成它（`active_low` **编译期取反** `1 - bit`），条件位置翻成 `Cond{GpioBit != 0}`（`active_low` 时 `== 0`）。**不主动配输入模式**：STC8H 复位后除 P3.0/P3.1 都是准双向/弱上拉，而手册 §10.1.1 印刷 **p.327** 明说"读：直接读端口管脚上的电平"⇒ 读引脚不需要初始化；要高阻输入需配 `PnM1/PnM0=10`（§10.2 印刷 **p.331**）——本骨架没做，模块头如实说明。位寻址沿用输出侧 `gpio_bit_address` 的点名规则。

- 测试：`zl-cgen-8051` **35 passed**（+4：IR 形状/`is_low` 取反/`active_low` 极性/输出句柄读电平被点名）；`mcs51_build` **7 passed**（+1 e2e：解析逐字节清单断言 `A2 B2`（`MOV C,P3.2`）、`E4 33`、以及输出脚仍推挽 `43 B2 10`）。
- 未做/未验证 ✗：**真板未验证 ✗**（没有 STC8H8K64U 板）；高阻输入模式、`Gpio.InputPullUp` 的上拉电阻使能（`PnPU` 未取证）未做。

### 82.4 **修掉 AVR I²C 寄存器地址缺陷**（Lead；teammate 报的真缺陷）

teammate `avr-adc` 在核对手册时发现：`packages/chip/microchip/atmega328p/chip.toml` 的 TWI 四个**数据地址**
此前写成 `0xD8/0xD9/0xDB/0xDC`（把数据手册 p.276 那行 `0xB8 (0xD8) TWBR` 的**另一列**当成了数据地址）。
正确值 **`TWBR=0xB8 / TWSR=0xB9 / TWDR=0xBB / TWCR=0xBC`** —— 证据是仓库内 avr-libc 头
`packages/probe/zhul/avr-stk500/vendor/avr-libc-iom328p.h:678/688/707/717` 的 `_SFR_MEM8(0xB8/0xB9/0xBB/0xBC)`
（同文件 `TIMSK0 0x6E`/`UDR0 0xC6` 与手册 p.278 括号值逐条一致）。**后果**：按 0xD8.. 发 `STS` 在真硅上是
保留地址 ⇒ I²C 会"什么都没发生"；而此前测试断言的正是错地址，所以全绿也发现不了。

已同步改：`chip.toml`（值 ＋ 出处注释）、`SOURCE`（§2 与 §7.2 行）、`lib.rs`（注释与对拍常量）、
`avr_build.rs`（e2e 断言）。重跑 `zl-cgen-avr` **68 passed**、`avr_build` **8 passed**、clippy 0。
**真板仍未验证 ✗**（没有 I²C 从机）。

### 82.5 Lead 侧独立复核（只看可复跑输出）

```
zl-cgen-xtensa 155 ｜ zl-cgen-avr 68 ｜ zl-cgen-8051 35 ｜ zl-pkg 54 ｜ zl-esp-image 33 ｜ zl-spec 4
xtensa_build 14 ｜ avr_build 8 ｜ mcs51_build 7 ｜ chip_packages 2
check-packages 135/65 ✓ ｜ check-assertions 100 文件 / 1566 条 / 0 弱断言 ✓
check-docs ✓ ｜ gen-docs-site --check EXIT=0 ｜ check-doc-status 75 页 ✓
gen-stdlib --check ✓ ｜ check-stdlib-methods 143 ✓ ｜ check-doc-snippets 73 块 ✓ ｜ check-shared-facts 11 ✓
```

文档已同步：`docs/23 §7.3`（ADC 段 ＋ 余项去 ADC ＋ 数字 155/14）、`docs/19 §8`（Xtensa ADC/AVR ADC 两行
"未验证 ✗"＋ AVR I²C 地址修正注）、`docs/22`（T4 加 Xtensa ADC、H4 加 AVR ADC 与 I²C 地址修正两行、H3 加
8051 `Gpio.Input`）、`docs/17`（AVR 行补 ADC 与 I²C 地址修正）。

### 82.6 仍未做 / 未验证 ✗

- **三条新线全部真板未验证**（无 S3 板/模拟信号源/STC8H 板）：ADC 读数与参考档、I²C 波形、8051 读引脚时序；
- **仓库级缺口（建议下一轮）**：`crates/zl-mir` 的 `Periph` 没有 `resolution_bits`/`continuous` 字段 ⇒
  spec 里这两个 ADC 配置项**被静默忽略**（Xtensa 与 AVR 后端都读不到；C 后端同样）；
- Xtensa：ADC 校准/ADC2/`read_mv`/采样时钟分频；SPI/I²C/PWM、`interrupt`、`take_line`、值位置 `match`；
- AVR：ADC 校准/连续转换、I²C 的 `probe`/`match`/`Timeout`/从机、`/` `%`、u32 乘；
- 8051：高阻输入模式、上拉使能、`break`/`continue`、u32、除法/取模、函数调用、`assert`/`panic`。

---

## 83 本轮进展（**多 agent 批次·四**，全部硬件无关）：echo 示例 ＋ MIR 补 ADC 配置字段 ＋ AVR GPIO 输入 ＋ 文档收口 ✅（2026-11-01）

三个 teammate（`xtensa-adc` / `avr-adc` / `docs-reconcile`）并行；Lead 做 echo 示例、文档同步与独立复核。

### 83.1 新示例 `examples/echo-s3`（Lead）

`examples/echo-s3/{zl.toml,main.zl}`：ESP32-S3 UART0 **字节回环** —— `match keyboard.read()` 读到就
`console.write([b])` 原样写回（运行期 `u8`），并把计数放进 `state.n`；`loop {}` 主循环。
这是"语言层能表达 echo"之后第一个端到端样本，注释里逐条写了 RX/TX 的寄存器出处（TRM p.928/947/961/494/514）。

实测构建：`zl build --release --target espressif/xtensa-lx7 examples/echo-s3/main.zl` →
**扁平镜像 403 B（代码 375 B ＋ 池 24 B，125 条指令）**、`app.hex`/`app.bin`/`app.lst`/
`app.espimage.bin`（65984 B）/`partitions.bin`（3072 B，MD5 复算通过）；`check-packages` 现在
**136 个包**（原 135，+echo-s3）。**真板未验证 ✗**。

### 83.2 MIR `Periph` 补 **ADC 配置字段**（teammate `xtensa-adc`）—— 消灭"配置被静默忽略"

根因：config 在 HIR 只做名字/类型校验（E9210/E9211），真正丢在 **MIR `Periph` 没有字段** ⇒ 后端读不到。

| 落点 | 内容 |
| --- | --- |
| `crates/zl-mir/src/ir.rs` | `Periph` 加 `resolution_bits: Option<u32>` 与 `continuous: Option<bool>`（三态：没写/显式 false/显式 true；文档里写清"以前静默忽略"）|
| `crates/zl-mir/src/lib.rs` | `lower_periph` **从 CST 直接读**这两个 setting（与 `hz`/`baud` 同一既有做法，不新造第二套事实）＋ `node_setting_bool`（区分 `None`/`Some(false)`）＋ 单测 `adc_configs_reach_the_periph_struct` |
| `crates/zl-cgen-xtensa` | **声明级校验**：`continuous = true` ⇒ `E8002`（要 DIG ADC1 的定时器/模式表/DMA 或 ADC2 仲裁器，未取证）；`resolution_bits` 只收 **9..=12**（越界 `E8002`）；`adc_read` 按 `12−N` 右移取高 N 位（**只掩位、不缩放/不换算伏特**，理由写进注释：S3 无位宽寄存器、也未校准）；`resolution_bits=12` 与不写**产物逐字节相同**，`=10` 产物必变（多一条 `srli`）|
| `crates/zl-cgen-avr` | `resolution_bits` **只接受 10**（手册 §23.1 p.205「10-bit resolution」；8 位要 `ADLAR=1` 读 ADCH，未实现）；`continuous=true` ⇒ `E8002`（`ADATE`/`ADTS` 未取证）；`=10` 与不写产物逐字节相同 |
| `crates/zl-cgen`（C 后端） | **只加注释、不生成新代码**：明确登记"C 后端本批没有消费这两个字段"（各芯片包位宽/连续模式配置没有逐颗取证，硬接就是"编得过、真机不知道"）⇒ 产物逐字节不变 |
| 证据 | `zl-mir` **13** ／ `zl-hir` **28** ／ `zl-cgen` **40** ／ `zl-cgen-xtensa` **158** ／ `zl-cgen-avr` **70**（当时）／ `zl-cgen-8051` **35** 全绿；`xtensa_build` **15**（+1：12 位与不写逐字节相同、10 位必变、9 位可构建、`continuous`/8 位点名）、`avr_build` **9**（+1）|
| 未做 ✗ | C 后端消费（登记）、连续转换（两后端都点名、**未假实现**）、Xtensa 的伏特缩放/校准、AVR 8 位左对齐、board 级 config 继承、真板未验证 ✗ |

### 83.3 AVR **`Gpio.Input` / `InputPullUp`**（teammate `avr-adc`）

| 落点 | 内容 |
| --- | --- |
| `crates/zl-cgen-avr/src/lib.rs` | `GpioIn` 事实：初始化 **`CBI DDRx,n`**（输入方向，手册 **§13.2.1 p.59**）＋ 仅 `InputPullUp` 再 **`SBI PORTx,n`**（内部上拉，同页原句 ＋ **Table 13-1 p.60**）；读引脚 **`SBIS PINx,n` ＋ 两条 `LDI` 出 0/1**（`PINx` 只读、与 DDR 无关，**§13.2.4 p.60**），`active_low` 只在**编译期**换常量；`bool` 定为 **1 字节 0/1**（`!`/`&&`/`==`/`as u8` 同一不变量）；`if` 条件接受 bool 表达式（`CPI + BRNE`）；`Gpio.InputPullDown` **点名 `E8002`**（Table 13-1 p.60 只有 pull-up 一列、§13.2.6 p.62 建议外部电阻 ⇒ **ATmega328P 无内部下拉**）；6 类误用点名；顺手补了 `ty_of` 对 `Expr::Periph`/`Expr::If` 返回 `Ty::Error` 的洞 |
| 芯片包 | `[avr.reg]` 补 `PINC/DDRC/PORTC`（§13.4.5-7 p.73）；新增 `[pin.pd2]`（p.3 ＋ §13.3.3 p.70 Table 13-9）；**10 条 I/O 脚补 `Gpio.InputPullUp`**（§13.1 p.58 ＋ §13.2.1 p.59），**不加** `InputPullDown`；SOURCE 新增 §9（9.1–9.6，页号全标）|
| 证据 | `zl-cgen-avr` **78 passed**（+7）＋ `avr_build` **11 passed**（+2：真构建断言 `CBI DDRD,2`/`SBI PORTD,2`/`SBIS PIND,2`/`LDI 0↔1`/`CPI+BRNE`/bool 只占 1 字节；另一条三条误用分别 E9010/E8002×2）|
| 未做 ✗ | 真板（没接按键）、`Gpio.Exti`/外部中断、`Gpio.OpenDrain`（引脚无开漏配置位）、输出句柄读引脚、bool 的 `\|\|`/`~`、**值位置 `if` 表达式** |

### 83.4 文档收口（teammate `docs-reconcile`）

| 文档 | 改动 |
| --- | --- |
| `docs/19` | §2 真板矩阵 **11 → 14 行**（补 C6/G474/S3）＋ 新增 **§3.7 C6**（应用真板跑起来：`C6-BOOT-OK`/`C6-ALIVE` 原始字节 ＋ 用户目视双灯；读回/无线留 `—`）、**§3.8 G474**（点灯链路真板验过：D1=PC13 用户 2026-10-21 目视 ＋ 外接 ST-Link；产物五件 ＋ `llvm-nm -u` = 0）、**§3.9 S3**（产物齐全、**真板未验证 ✗**）；§4 阻塞项补 3 行；§8 标题改 2026-10-29～11-01 |
| `docs/22` | §8 节首加 **2026-11-01 注记**（声明是 10-22 快照 ＋ 已完成项/仍未做清单），第 5/9/11/17 条标「（历史）」；第 11 条改成"只剩环溢出标记" |
| `docs/21` | §11 的 N1/N2/N3/N5/N6 **全部核实为已修/已收**（带代码现文与门禁证据）；新增 **§11.1 2026-11-01 续核**（4 条新能力 × 代码位置 × 文档处理 ＋ 7 类修掉的假话 ＋ **6 项仍不能写的证据缺口**）|
| `docs/24` `docs/17` `docs/02` `docs/15` | 修掉"S3/ESP8266/Xtensa 代码生成未实现"等旧话；AVR/8051 的"未接 `zl build`""I²C/ADC 未写"等改准；G474 🧪→✅（点灯）；各加追记 |
| 证据 | `check-docs` / `gen-docs-site --check` / `check-doc-status` / `check-doc-snippets`（**74 块**）/ `check-shared-facts` 全绿；**没有重排任何整节、交叉引用零位移** |

### 83.5 Lead 侧独立复核（只看可复跑输出）

```
zl-mir 13 ｜ zl-hir 28 ｜ zl-cgen 40 ｜ zl-cgen-xtensa 158 ｜ zl-cgen-avr 78 ｜ zl-cgen-8051 35
zl-pkg 54 ｜ zl-esp-image 33 ｜ xtensa_build 15 ｜ avr_build 11 ｜ mcs51_build 7 ｜ chip_packages 2
check-packages **136/65** ✓（+echo-s3）｜ check-assertions 100 文件 / **1573** 条 / 0 弱断言 ✓
check-docs ✓ ｜ gen-docs-site --check EXIT=0 ｜ check-doc-status 75 页 ✓
check-doc-snippets 74 块 ✓ ｜ check-shared-facts 11 ✓ ｜ gen-stdlib --check ✓ ｜ check-stdlib-methods 143 ✓
示例：`examples/echo-s3` 构建成功（403 B / 125 条指令 / 五件产物）
```

### 83.6 仍未做 / 未验证 ✗

- **全部没有真板验证**（无 S3/UNO/STC8H 板、无 SPI/I²C 从机、无模拟信号源）：echo 串口回环、ADC 读数、
  GPIO 输入电平与上拉、I²C 波形全部"只到构建/代码生成级"；
- Xtensa：ADC 校准/ADC2/`read_mv`/采样时钟分频；SPI/I²C/PWM、`interrupt`、`take_line`、值位置 `match`；
- AVR：ADC 校准/连续/8 位左对齐、I²C `probe`/`match`/`Timeout`/从机、GPIO 外部中断/开漏、`/` `%`、u32 乘、值位置 `if`；
- C 后端仍未消费 ADC 的 `resolution_bits`/`continuous`（已登记，需逐颗芯片取证）；
- 8051：高阻输入模式、上拉使能、`break`/`continue`、u32、除法/取模、函数调用。

---

## 84 本轮进展（**多 agent 批次·五**，全部硬件无关）：Xtensa SPI 主机 ＋ 8051 break/continue ＋ AVR 逻辑运算与值位置 `if` ＋ **修 Xtensa for+continue 死循环 bug** ✅（2026-11-01）

三个 teammate（`xtensa-adc` / `xtensa-uart-rx` / `avr-adc`）并行；Lead 修了 8051 线队友**发现的一个真 bug**。

### 84.1 Xtensa **SPI 主机（GP-SPI2）**（teammate `xtensa-adc`）

| 落点 | 内容 |
| --- | --- |
| 控制器选择 | S3 有 4 个 SPI，**SPI0/SPI1 是 flash/PSRAM 专用**（TRM **p.1106 §30.1** 原文）⇒ 通用主机用 **GP-SPI2**（基址 **`0x6002_4000`**，TRM **p.409**）；FSPI 前缀 = GP-SPI2 信号（p.1107/p.1109）|
| **引脚路由（做成了）** | **走 IO MUX Function2 直连**：GPIO34=CS0 / 35=MOSI(FSPID) / 36=SCLK / 37=MISO(FSPIQ)，出处 TRM **p.493 Table 6.12-1** ＋ **p.486–487 Table 6.11-1**（这些信号"Direct via IO MUX = yes"）；**不需要 GPIO 矩阵信号索引**（索引表在 p.483–492 备查，未硬编码）|
| 寄存器/时序 | `SPI_CMD.USR=bit24`（写 1 触发、完成后自清，**p.1153**）、`SPI_UPDATE`（同步进 SPI 时钟域）、`SPI_CLOCK`（`f=f_APB/((PRE+1)(N+1))`、主机要求 `L=N, H=(N+1)/2−1`，**p.1164**）、`SPI_USER`/`SPI_MS_DLEN`/`SPI_W0..W15`（**p.1154-1163**）、mode 0..3 按 **Table 30.7-1 p.1144**；初始化还开 SPI2 时钟/复位脉冲（**p.825/p.831/p.833**：`SYSTEM_SPI2_CLK_EN`=PERIP_CLK_EN0 bit6、`SYSTEM_SPI2_RST` 复位位必须软件清）|
| 实现 | `spi.write`（半双工）/`spi.transfer`（全双工）：W 字组装 → `MS_DATA_BITLEN` → `USER` → 复位三 AFIFO → `UPDATE` 轮询 → `USR` 轮询 → 全双工把 W 拆回 `inout` 缓冲；长度取两缓冲较短者、1..=64 B；`hz` 可表示范围 **78 125..40 MHz**（不夹取）；缓冲只收字符串/数组字面量/定长 `state u8[N]`，运行期长度点名；全 E8002 诊断带页号 |
| 证据 | `zl-cgen-xtensa` → **164 passed**（+6 SPI 单测）；`xtensa_build` → **16 passed**（+1 e2e：池里有 `0x6002_4000`/`0x6002_6000`/`0x2800`/`0x2200` 与四脚 IO_MUX，有 9 个 SPI2 寄存器 + SYSCON 两位的 `s32i`；3 个失败用例点名）|
| 未做 ✗ | **CS setup/hold 调优**（用复位值）、CS1..5（只用 CS0）、DMA/分段/2-4-8 线、**时钟树假设 80 MHz**（二级引导配）、8 线 flash/PSRAM 模组上 GPIO34..37 被占用（Datasheet p.26 P3）、**真板未验证 ✗** |

### 84.2 8051 **`break` / `continue`**（teammate `xtensa-uart-rx`）

| 落点 | 内容 |
| --- | --- |
| IR/emit | `Stmt::Break`/`Continue` ＋ emit 的**循环栈**（`While`/`LoopForever` 压栈、`break`→出口 `LJMP`、`continue`→下一轮落点；循环外 ⇒ `CgError` 点名）；另加内部 `Stmt::ContinueTarget` 专解 8051 的 `for` 下沉问题 |
| **`for` + `continue` 语义** | 8051 把 `for` 下沉成 `While` ＋ 体末尾 `i=i+1`，所以 continue 必须落在**增量之前**（否则跳过递增）；`lower` 在增量前插 `ContinueTarget`，emit 把本循环 continue 标签落在那里。依据 **`docs/14-gaps-decisions.md:243` 决策 4 表**「`for`+`continue` 仍执行递增步」＋ ARM 后端 `top/cont/end` 同口径 |
| 证据 | `zl-cgen-8051` → **45 passed**（+10）；`mcs51_build` → **8 passed**（+1 e2e：逐字节清单断言回跳→出口+3、出口被 trampoline＋`break` 各跳一次、`continue` 落点=回跳前 13 字节且完整匹配增量形状、`CPL P3.4` 只 1 份）|
| 未做 ✗ | 真板未验证 ✗；带标签 `break` 无此语法；ISR 里 break/continue 由"不在循环里"点名 |

### 84.3 AVR **bool `and`/`or` 短路、`~`、值位置 `if`/`==`·`!=`**（teammate `avr-adc`）

| 落点 | 内容 |
| --- | --- |
| 规范依据 | `docs/03:128`（按类型分派、`and`/`or` **短路**）、`docs/04:206`（左侧已定则右侧不求值）、`spec/syntax.md:73/79/81` ⇒ **bool 短路、整数逐位**；顺带把旧的"eager `and`"改成短路 |
| 实现 | bool `or`/`and` 短路（分支跳过 rhs、真/假归一化 0/1）；整数 `or` 逐字节 `OR`（u8/u16/u32）；`~` 每字节 `COM`（u8/u16/u32；`~bool` 点名）；**值位置 `==`/`!=`** 材化成 0/1（`or` 的必要配套）；**值位置 `if`** 用 `alloc_temp` 临时槽 ＋ 分支汇合（嵌套可编）；抽 `emit_cond_jump` 复用 |
| **顺手修掉一个真 bug** | 旧标签名用 `code.len()` 当后缀 ⇒ **嵌套时内外层在同长度上建同名标签**，`labels.insert` 静默覆盖、跳转指错（编得过跑错）。新增单调 `label_seq`/`fresh_label`；并用"临时改回旧实现"实验证实（嵌套 `or` distinct RJMP 目标 7 → 旧 6；嵌套值位置 `if` 6 → 旧 4），留 2 条回归测试 |
| 证据 | `zl-cgen-avr` → **85 passed**（+9）；`avr_build` → **12 passed**（+1 e2e：三项能力同程序，断言 `SBIS`×2/`CPI`×3/`BRNE`×3/`BREQ`×0（防 or/and 写反）/`COM`×2（`~u16`）/临时槽 STS+LDS）|
| 证据边界 | **形状断言，不是语义验证**：仓库**没有 AVR 模拟器**（`zl_arm` 只覆盖 Arm）⇒ 短路"rhs 真没执行"、`~` 位语义、值位置 `if` 分支选择都只能在真机/模拟器验；模块头已加固定「证据边界」一节。**未验证 ✗** |
| 未做 ✗ | 值位置与 `if` 条件的 `<`/`<=`/`>`/`>=`（`==`/`!=` 之外仍点名）、值位置 `if` 临时槽不回收（与既有表达式临时量同口径）、真板未验证 ✗ |

### 84.4 Lead 修 **Xtensa `for` + `continue` 死循环 bug**（8051 队友发现）

`crates/zl-cgen-xtensa` 的 `ForRange` 把 `continue` 目标压成**条件标签**（`start`），于是 `continue` 跳过
`i = i + 1` ⇒ `for i in 0..n { continue }` 死循环，违反 `docs/14` 决策 4。修法：`ForRange` 生成
**`for_cont` 标签落在增量步之前**，`loops.push((cont, end))`。加回归测试
`for_continue_still_runs_the_increment_step`（`for i in 0..4 { if i==1 { continue } sum+=i }` ⇒ **sum=5**；
修前 Sim 会报"跑了 100000 步还没结束"）。证据：`zl-cgen-xtensa` **165 passed**（+1）。

### 84.5 Lead 侧独立复核

```
zl-cgen-xtensa 165 ｜ zl-cgen-avr 85 ｜ zl-cgen-8051 45 ｜ zl-mir 13 ｜ zl-hir 28 ｜ zl-pkg 54
xtensa_build 16 ｜ avr_build 12 ｜ mcs51_build 8
check-packages 136/65 ✓ ｜ check-assertions 100 文件 / 1582 条 / 0 弱断言 ✓ ｜ check-docs ✓
gen-docs-site --check EXIT=0 ｜ clippy --workspace -D warnings → 0 ✓
```

文档已同步：`docs/23 §7.3`（SPI 段、余项去 SPI、数字 164/16）、`docs/19 §8`（Xtensa SPI / 8051 break-continue /
AVR 逻辑三行"未验证 ✗"）、`docs/22 T4`（新增 SPI/8051 break-continue/AVR 逻辑/for+continue 修复四条）。

### 84.6 仍未做 / 未验证 ✗

- **全部真板未验证**（无 S3/UNO/STC8H 板、无 SPI/I²C 从机、无模拟信号源）；
- Xtensa：SPI 的 CS 时序/多 CS/DMA/多线、ADC 校准/ADC2、I²C/PWM、`interrupt`、`take_line`、值位置 `match`、窗口 ABI；
- AVR：值位置 `<` 等比较、AVR 模拟器（把形状断言升级成语义验证）、I²C `probe`/`match`/`Timeout`、`/` `%`、u32 乘；
- 8051：高阻输入模式、上拉使能、u32、除法/取模、函数调用、`assert`/`panic`；
- 仓库级：C 后端仍未消费 ADC 配置字段；`docs/19 §2` 的板级真板验证仍差 S3/UNO 实测。

---

## 85 本轮进展（**多 agent 批次·六**，全部硬件无关）：新 crate `zl-avr-sim`（语义验证）＋ Xtensa I²C `write` ＋ 8051 u32 ＋ **sim 抓到并修掉 2 个 AVR 真 bug** ✅（2026-11-01）

三个 teammate（`avr-adc` / `xtensa-adc` / `xtensa-uart-rx`）并行；Lead 修了 sim 抓到的 2 个后端 bug 并做集成复核。

### 85.1 新 crate `zl-avr-sim`：AVR 最小指令解释器（teammate `avr-adc`）—— 证据等级升级

背景：AVR 后端的 85 条单测全是"编码形状断言"（模块头自己写了"证据边界"），因为仓库没有 AVR 模拟器。

| 落点 | 内容 |
| --- | --- |
| 新 crate `crates/zl-avr-sim` | 与 `zl-arm` 并列的独立解释器（解码**不复用**后端 `isa`，互相对照）；`Machine::new/step/run/set_trace/trace/set_adc_value`；字地址 PC、SREG 全标志、数据空间 0x900、栈/RCALL/RET 语义；**未覆盖指令显式报错（绝不 nop）**，`run` 未到停机点返回 `StepLimit`（不假成功）；**35 条指令**覆盖（LDI/MOV/MOVW/IN/OUT/LDS/STS/LD/ST/PUSH/POP/ADD/ADC/SUB/SBC/SUBI/SBCI/MUL/INC/SBIW/AND/OR/EOR/COM/LSR/ROR/CP/CPC/CPI/SBI/CBI/SBIC/SBIS/SBRC/SBRS/RJMP/RCALL/JMP/CALL/RET/RETI/BRBS/BRBC/SEI/CLI）|
| 语义出处 | 仓库内 **`packages/chip/microchip/atmega328p/vendor/AVR-Instruction-Set-Manual.pdf`**（DS40002198A）逐条页号：ADD p.24、ADC p.23、SUB p.141、SBC p.114、MUL p.98、CP p.64、CPC p.65、LDI p.90、STS p.139、RJMP p.111、SBRS p.122 等 |
| **真跑语义测试** `crates/zl-cgen-avr/tests/semantics.rs` | **11 条 passed（0 ignored）**：减法 u8/u16、乘法 u8 回绕、**bool `or`/`and` 短路（用执行轨迹证明 rhs 到底有没有跑）**、`~` u8/u16/u32、值位置 `if` 两分支、GPIO 输入分支、u16 乘法回归、ADC 读序回归；每条都是"后端出机器码 → sim 装载 → 跑到停机 → 读 SRAM/轨迹" |
| 依赖 | `zl-cgen-avr` 只加 **`[dev-dependencies]`**（生产构建不引入 sim）；根 `Cargo.toml` members +1 |
| 证据 | `cargo test -p zl-avr-sim` **22 passed**；`zl-cgen-avr` **85 passed** ＋ semantics **11 passed**；`avr_build` **12 passed**；clippy 0 |

**⚠ 最重要的产出：sim 抓到 2 个后端真 bug（形状断言永远发现不了）—— 本批已修（Lead）**：

1. **AVR u16 乘法结果错**：`BinOp::Mul` 的 u16 分支先 `mov(ACC, 0)` 把 **b0 覆盖**成 res0，后两次 `MUL` 用的"b0"其实是 res0 ⇒
   sim 真跑 `0x1234 × 0x0010` 得 **0x8340**（正确 **0x2340**；差 0x60 与算法逐项手算吻合）。
   修法：第一句 MUL 前先把 b0 存到 **`OP+3`**，后两次 MUL 用 `OP+3`；既有形状测试（只数 MUL 条数）同步改成检查 `mov(OP+3, ACC)`。
2. **AVR ADC 轮询条件写反**：`adc_wait_done` 用 `SBRS`（位为 1 则跳过 ⇒ 等 ADSC **置位**），而手册 **§23.3 p.207** 说转换
   **进行中读回 1、完成时硬件清零** ⇒ 真板写完 ADSC 立刻读到 1 ⇒ 轮询立即退出（可能读到未完成/上次结果）；sim 下变死循环。
   修法：`SBRS` → **`SBRC`**（位为 0 则跳过 ⇒ 等清零）；`zl/tests/avr_build.rs` 的 ADC e2e 断言同步改成 `SBRC r16,6` 并新增
   "不该再有 SBRS r16,6" 的反断言；`zl-cgen-avr` 单测同步。
   两条回归测试去掉 `#[ignore]` 后 **11 passed / 0 ignored**。

### 85.2 Xtensa **I²C 主机 `write`（I2C0）**（teammate `xtensa-adc`）

| 落点 | 内容 |
| --- | --- |
| 控制器 | **I2C0**（`0x6001_3000`，TRM **p.408–409**；SYSCON `0x6002_6000`）；I2C0 的时钟门 **`SYSTEM_I2C_EXT0_CLK_EN`=PERIP_CLK_EN0 bit7 复位值 0**（p.831/p.833，**必须显式开**）|
| **引脚路由（关键：与 SPI 不同）** | TRM **p.486 Table 6.11-1** 的 `I2CEXT0_SCL/SDA` 信号索引 **89/90**，且「Direct via IO MUX = **no**」⇒ **I²C0 没有 IO MUX 直连功能，只能走 GPIO 矩阵**：输出 `GPIO_FUNCx_OUT_SEL_CFG`（`OUT_SEL=89/90`、`OEN_SEL=0` 用外设 oe，p.477/p.508）＋ 输入 `GPIO_FUNC89/90_IN_SEL_CFG`（`FUNC_IN_SEL=引脚号`、`SIG_IN_SEL=1`，p.475/p.507）；两线开漏（`CTR.FORCE_OUT` ＋ `GPIO_PINn.PAD_DRIVER=1`）；固定 **SCL=GPIO18 / SDA=GPIO17**（Datasheet p.17/p.27）|
| 寄存器/时序 | `CTR 0x0004`（`MS_MODE`/`TRANS_START`/`CONF_UPGATE` 等，p.1022）、`SR 0x0008`（`RESP_REC`/`ARB_LOST`/`BUS_BUSY`/RX/TX FIFO_CNT，p.1027）、`DATA 0x001C`（p.1028）、`INT_RAW/INT_CLR 0x0020/0x0024`（`TRANS_COMPLETE`=7/`NACK`=10/`TIME_OUT`=8/`ARB`=5，p.1029–1031）、`CLK_CONF 0x0054`（`DIV_NUM/A/B/SCLK_SEL/ACTIVE`，p.1025）、`COMD0..7=0x0058+4n`（p.1034–1035）；命令表（RSTART=6/WRITE=1/READ=3/STOP=2/END=4 与 `byte_num`/`ack_*`）出自 **p.993–994 §27.4.9**、事务步骤 **p.997–998 §27.5.1**；时序九条公式与约束 **p.991–992 §27.4.7**，实配 **Standard 98.04 kHz / Fast 370.37 kHz**（都 ≤ 请求值）|
| **⚠ 命令字位号是跨仓引用** | S3 TRM 的 **Figure 27.4-2 是矢量图、无文本层**（pypdf 抽不出位号）⇒ 位号取自同 IP 的 IDF 头（本仓 C3 包 `registers.c` 已引用，且抽页确认 C3/S3 的 I²C 寄存器逐位一致）；代码/SOURCE 里**明确标注"非 S3 TRM 抽页、真板未验证 ✗"**，没有硬编码来路不明的东西 |
| 实现 | `i2c.write(addr, buf)`（语句位置）：地址必须编译期常量 0x00..=0x7F；TX FIFO 先 `addr<<1`；命令表 `RSTART → WRITE(byte_num=1+n, ack_check) → STOP`；`UPGATE` 轮询自清 → `TRANS_START` → 轮询 `INT_RAW` 的 TRANS_COMPLETE/NACK/TIME_OUT/ARB；**非期望状态 ⇒ 错误码写 `a2` + `ILL` 停机**（语句位置没有返回值位置，不静默当成功）；全 E8002 误用点名（缺事实/绑错脚/速率不可表示/地址非常量/地址越界/数据 0 字节/TX>32 B/多句柄/`read`·`write_read`·`probe` 未做/值位置）|
| 证据 | `zl-cgen-xtensa` **170 passed**（+5 I²C 单测）；`xtensa_build` **17 passed**（+1 e2e：HEX/BIN/LST 证 4 个 GPIO 矩阵寄存器 + I2C0 CTR/CLK_CONF/COMD0..2/DATA 被写；3 个失败用例）|
| 未做 ✗ | `read`/`write_read`/`probe`（READ/RSTART 与 RX FIFO 读回未接）、4 变体联合运行期 tag、10 位地址、时钟拉伸、多主机恢复、外部上拉（内部 WPU 只兜底）、**真板未验证 ✗** |

### 85.3 8051 **u32 L1/L2**（teammate `xtensa-uart-rx`）

| 分级 | 内容 |
| --- | --- |
| **L1（全做）** | u32 常量（`0..=2^32−1`，越界/负数点名）→ `Expr::U32`，emit 4 条小端 `MOV direct,#imm`；`state`/局部/赋值/互拷（4 B，DATA 满溢出 XDATA 走 `MOVX`）；`==`/`!=` 4 字节 `MOV A`+`XRL`+`JNZ`；`+` **4 字节进位链**（`ADD` + 3×`ADDC`）/`-` **4 字节借位链**（`CLR C` + 4×`SUBB`）；`as` 宽化零扩展（`CLR A`）/窄化截断（只搬低字节），新 IR `Expr::Cast` |
| **L2（顺手做）** | u32 **常量**移位 ≤31（左：低字节自加出进位 + 3×`RLC`；右：`CLR C` + 高→低 `RRC`）|
| **L3（点名不做）** | u32 `*` `/` `%`、`<`/`<=`/`>`/`>=`、十进制打印、`for` 界——都有明确诊断（手册 PDF **p.364** 已抽页确认 `MUL AB`/`DIV AB` 只是 8 位，u32 乘除要 8×8 部分积/32 轮移减，风险大 ⇒ 不做）|
| 实现细节 | 临时槽**按宽度取槽**（u32 = 两个 2 B 槽）；`add_places`/`sub_places`/`shift_place` 泛化到任意字节宽度（**u8/u16 产物逐字节不变**）；编码全部复用既有 `asm` 封装（**零新指令**）|
| 证据 | `zl-cgen-8051` **56 passed**（+11）；`mcs51_build` **9 passed**（+1 e2e：u32 `state.acc` 累加/减法/`== 30`，逐字节断言 2 条进位链 + 1 条借位链 + 4 字节比较）|
| 证据边界 | **无 8051 模拟器 ⇒ 指令形状断言，不是执行语义验证**；另如实登记：`as` 窄化文档写"运行期检查"，但 C/AVR 后端都是截断、8051 也无可引 trap 来源 ⇒ 本批同口径截断并在注释写明（**待全后端统一决策**）|

### 85.4 新示例 `examples/spi-s3`（Lead）

GP-SPI2 读 3 字节 ID 并从 UART 打印：`spi.write([0x9F])` + `spi.transfer([0,0,0], state.rx)` + `console.write([state.rx[0..2], CR, LF])`；
实测构建 **736 B / 212 条指令**，五件产物齐全；README 写清引脚（CS0=GPIO34 / MOSI=35 / SCLK=36 / MISO=37）、
TRM 页号、时钟树假设与**真板验证步骤**（未验证 ✗）。`check-packages` 现 **137 个包**（+echo-s3 +spi-s3，前一示例是 136）。

### 85.5 Lead 侧独立复核

```
zl-avr-sim 22 ｜ zl-cgen-avr 85 + semantics 11 ｜ zl-cgen-xtensa 170 ｜ zl-cgen-8051 56
zl-mir 13 ｜ zl-pkg 54 ｜ xtensa_build 17 ｜ avr_build 12 ｜ mcs51_build 9
check-packages **137/65** ✓ ｜ check-assertions 101 文件 / 1612 条 / 0 弱断言 ✓ ｜ check-docs ✓
gen-docs-site --check EXIT=0 ｜ clippy --workspace -D warnings → 0 ✓
（修完 sim 报的 2 个 bug 后重跑：全部绿；ADC e2e 断言已从 SBRS 改成 SBRC）
```

文档已同步：`docs/23 §7.3`（I²C 段 + 数字 170/17）、`docs/19 §8`（Xtensa I²C / AVR sim 语义验证 / 8051 u32 三行）、
`docs/22 T4`（新增 I²C/AVR sim+两 bug/8051 u32 三条）。

### 85.6 仍未做 / 未验证 ✗

- **真板全未验证**（无 S3/UNO/STC8H 板、无 SPI/I²C 从机、无模拟信号源）；
- **sim 的边界**：只覆盖后端发射的 35 条指令、ADC 是简化模型、UART/SPI/TWI/Timer 与中断派发未建模 ⇒ "真跑"≠真芯片；
- Xtensa：I²C `read`/`write_read`/`probe`/联合 tag、PWM、`interrupt`、`take_line`、值位置 `match`、窗口 ABI；
- AVR：值位置 `<` 等比较、`for`/`while` 仍未实现（sim 已就绪，实现后可立即语义验证）、u32 乘、I²C `probe`/`match`、中断/定时器外设模型；
- 8051：u32 乘除/顺序比较/十进制打印、高阻输入、上拉使能、函数调用、`assert`/`panic`，以及**没有 8051 sim**（形状断言）；
- 仓库级：C 后端仍未消费 ADC 配置字段；`as` 窄化语义的文档-实现不一致待统一决策。

---

## 86 本轮进展（**多 agent 批次·七**，全部硬件无关）：AVR 循环（sim 真跑验证）＋ Xtensa I²C `read`/`write_read` ＋ 8051 u32 顺序比较 ＋ 新示例 `i2c-s3` ✅（2026-11-01）

三个 teammate（`avr-adc` / `xtensa-adc` / `xtensa-uart-rx`）并行；Lead 做示例、文档与独立复核。

### 86.1 AVR **循环：`while`/`loop`/`for`/`break`/`continue`**（teammate `avr-adc`）—— 新能力全部有 sim 真跑证据

| 落点 | 内容 |
| --- | --- |
| 语义依据 | `docs/14-gaps-decisions.md:243` 决策 4 表：`for` 半开区间、**`for`+`continue` 仍执行递增步**；对照 C 后端（`for(;;i++)`）与 ARM 后端（`top/cont/end` 三标签）⇒ AVR 按 C/ARM 口径：`hi` **每轮重算**、`continue` 落递增步、`break` 只跳最近一层 |
| 实现 | `Cg.loops: Vec<LoopCtx>{continue_label, break_label}` + `emit_loop_body()`（体内报错也弹栈）；`while` 头重算条件、`loop` 唯一出口 break、`for` 用 SRAM 槽 + `cmp(hi,i)`/`BRBS C` 条件 + **`L_inc` 递增落点**（支持 u8/u16/u32）；嵌套同名循环变量用"临时槽遮罩"正确遮蔽；循环外 break/continue ⇒ `E8002` |
| 顺手补的前置能力 | 值位置比较从 `==`/`!=` 扩到 **六种**（`while i < 5` 必需）；**修掉一个真问题**：`cmp(lhs,rhs)` 实际发的是 `CP(rhs,lhs)`（`C=1` 表示 `lhs > rhs`）⇒ `<` 类比较交换实参并在注释写清 |
| **sim 真跑（11 条，全部 passed）** | while 求和 =10/5 ✓；loop+break =3 ✓；**for+continue ⇒ sum=5** ✓（跳过递增会死循环）；for+break ⇒ 3 ✓；**嵌套 break 只跳内层 ⇒ 33** ✓；while+continue ⇒ 12 ✓；u16 for 300 轮 ✓；break+continue 混用 ⇒ 4 ✓；**u32 for 300 轮**（4 字节 CP/CPC 链）✓；`<=`/`>` 条件 ✓；嵌套同名 for ⇒ 4 ✓ |
| `every`/ISR 交互 | `every` 是 **Timer0 中断**；ISR 保存/恢复 `r0+SREG+r16..19+r24..27(+Z)` ⇒ 循环跨迭代状态只在 SRAM、寄存器只用于单条表达式、SREG 被恢复（cmp→分支间被打断也安全）。**sim 不建模中断派发 ⇒ 这层运行时未验证 ✗**（只有静态依据 + `loops_inside_every_task_compile` 形状测试）|
| 证据 | `zl-cgen-avr` **89 passed**（+4 单测）＋ semantics **21 passed**（+10）；`zl-avr-sim` 22；`avr_build` 12；clippy 0 |

### 86.2 Xtensa I²C **`read` / `write_read`**（teammate `xtensa-adc`）

| 落点 | 内容 |
| --- | --- |
| 读命令表 | TRM **p.1006 §27.5.5.2**：`RSTART → WRITE(1)[addr<<1|1] → READ(N−1, ack_value=0) → READ(1, ack_value=1) → STOP`；N=1 只发 `READ(1, NACK)`（`byte_num`≥1，p.994 第 6 条）|
| 写读命令表 | TRM **p.1010 §27.5.7.2**（"two 7-bit addresses in one command sequence"）7 条命令：`RSTART → WRITE(1+wn)[addr<<1, w…] → RSTART → WRITE(1)[addr<<1|1] → READ(rn−1, ACK) → READ(1, NACK) → STOP`；**TX RAM 字节序 `[(addr<<1)|0, M, (addr<<1)|1]` 见该页 step 7**（重复起始后的地址字节也要先入 TX FIFO）|
| RX FIFO 读回 | **p.994–995 §27.4.10** 原文：CPU 从固定地址 `I2C_DATA_REG` 读 RX RAM、地址自动递增；且**必须等传输完成后读**；`DATA 0x001C` 只有 bits7:0 有效（p.1028）|
| **读空判据（本轮新事实）** | `INT_RAW.RXFIFO_UDF`=**bit12**（p.1029 位图）＋ 语义 **p.1015 §27.6**（"reads RX FIFO via APB but FIFO is empty"）⇒ 读空 = 错误码 **4（RX FIFO 欠载）** + `ILL` 停机；**刻意不用 `SR.RXFIFO_CNT`**（p.1027 的字段说明在抽取里疑似写反，依据不可靠），取舍写进源码/SOURCE |
| 失败码 | NACK=1 / TIMEOUT=2 / ARBITRATION_LOST=3 / **RX FIFO 欠载=4** ⇒ 全部 `a2` 错误码 + `ILL`，不静默成功；正常路径不写 a2（测试断言）|
| Si m 读回断言 | Sim 新增 `i2c_rx` 预置从机字节 → TRANS_START 搬进 FIFO → 读 `DATA` 逐字节出队、读空置 UDF；单测断言 `state.buf` 三个字节真的等于预置值、`i2c_tx` 地址字节、COMD 逐条等于 TRM 命令表、`a2` 标记、"从 DATA 正好读 n 次" |
| 证据 | `zl-cgen-xtensa` **175 passed**（+5）；`xtensa_build` **18 passed**（+1 e2e：解析 HEX/LST 证 COMD 偏移、READ 命令字、`l32i` 落在 DATA/INT_RAW）|
| 未做 ✗ | `probe`、4 变体联合运行期 tag、10 位地址、**>32 B 分段传输**（END 续传，§27.5.8 p.1012–1014 有出处）、时钟拉伸、多主机仲裁恢复；真板未验证 ✗ |

### 86.3 8051 **u32 顺序比较（L1.5）＋ 修掉既有 u16 `<=`/`>` 误判 bug**（teammate `xtensa-uart-rx`）

| 落点 | 内容 |
| --- | --- |
| 比较形状 | `CLR C` + 宽度参数化的**低→高** `MOV A,lhs_i` / `SUBB A,rhs_i` 链，**只判 C**（`SUBB = A − direct − C`，低位借位一路传到最高字节 ⇒ `C=1 ⇔ lhs < rhs`）；`<`/`>=` 算 `lhs−rhs` 用 `JC`/`JNC`，**`>`/`<=` 交换操作数**算 `rhs−lhs`（避开"末尾字节 Z ≠ 整体相等"的坑）|
| **修掉既有 bug** | 旧 u16 `<=`/`>` 用 `JC/JZ` 组合，会把 `0x0100 <= 0x0001` 误判为真（反例已写进注释）；切到统一 `cond_unsigned` 后修复，**临时回滚验证过新测试能抓到**；u8 单字节不动 |
| 解锁 | **u32 `for i in 0u32..n`**（下沉形状同 u8/u16，条件走 4 字节借位链、增量 `i+1u32`）；`while` 的 u32 `<=`/`>=` 也可用 |
| **证据升级** | 加了一个**测试专用受限 8051 执行器**（`Exec8051`，只解码 13 个纯算术/控制流操作码，不认识就报错；无中断/外设/定时器/栈/XDATA），在**真实生成机器码**上跑：u32 四运算符 ×17 组边界、u16 四运算符 ×13 组（bug 回归）、u32 `for`/`while` 圈数与终值与 Rust 对拍 |
| 证据 | `zl-cgen-8051` **62 passed**（+6）；`mcs51_build` **10 passed**（+1 e2e：2 条比较链 + trampoline + 2 条加法链 + 唯一回跳 `LJMP`）|
| 边界 | e2e 仍是形状断言；执行器不能外推到 GPIO/UART/Timer0/中断；**真板未验证 ✗** |

### 86.4 新示例 `examples/i2c-s3`（Lead）

I2C0 往 0x50 从机写「寄存器 0x00 = 0x5A」并从 UART 打印：`bus.write(0x50u8, [0x00u8, 0x5Au8])`；
实测构建 **910 B / 222 条指令**，五件产物齐全；README 写清 **SCL=GPIO18/SDA=GPIO17**（必须走 GPIO 矩阵、
必须外部上拉）、TRM 页号、跨仓引用标注与真板验证步骤（**未验证 ✗**）。`check-packages` 现 **138 个包**。

### 86.5 Lead 侧独立复核

```
zl-avr-sim 22 ｜ zl-cgen-avr 89 + semantics 21 ｜ zl-cgen-xtensa 175 ｜ zl-cgen-8051 62
zl-mir 13 ｜ zl-pkg 54 ｜ xtensa_build 18 ｜ avr_build 12 ｜ mcs51_build 10
check-packages **138/65** ✓ ｜ check-assertions 101 文件 / 1643 条 / 0 弱断言 ✓ ｜ check-docs ✓
gen-docs-site --check EXIT=0 ｜ clippy --workspace -D warnings → 0 ✓
```

文档已同步：`docs/23 §7.3`（I²C read/write_read 段、数字 175/18）、`docs/19 §8`（AVR 循环行、Xtensa I²C 行更新）、
`docs/22 T4`（新增 AVR 循环 / I²C read·write_read / 8051 u32 比较 / i2c-s3 四条）。

### 86.6 仍未做 / 未验证 ✗

- **真板全未验证**；AVR 循环+`every` 的**中断并发**只有静态依据（sim 不建模中断派发）；
- Xtensa：I²C `probe`/联合 tag/10 位地址/>32 B 分段、PWM、`interrupt`、`take_line`、值位置 `match`、窗口 ABI；
- AVR：值位置 `<` 之外还差？—— 六种比较已支持；剩 u32 乘、I²C `probe`/`match`、sim 加 Timer0/中断派发；
- 8051：u32 乘除（可扩 `Exec8051` 验证）、十进制打印、高阻输入、上拉、函数调用、`assert`/`panic`；
- 仓库级：C 后端仍未消费 ADC 配置字段；`as` 窄化语义文档-实现不一致待统一决策。

---

## 87 本轮进展（**多 agent 批次·八**，全部硬件无关）：AVR sim 加 Timer0+中断派发（又抓 2 个 bug）＋ Xtensa I²C `probe` ＋ 8051 乘法（u8/u16/u32）✅（2026-11-01）

三个 teammate（`avr-adc` / `xtensa-adc` / `xtensa-uart-rx`）并行；Lead 做文档与独立复核。

### 87.1 `zl-avr-sim` 加 **Timer0 + 中断派发**（teammate `avr-adc`）—— 又把 `every` 升级为真跑验证，并抓到 **2 个 bug**

| 落点 | 内容 |
| --- | --- |
| sim 新能力 | **周期计数**（逐条按数据手册 §31 p.281–284 的 Cycles 列；分支/跳过按实际 1/2/3）、`interrupts_taken()`、**Timer0 模型**（`TCCR0B.CS0x` 预分频 1/8/64/256/1024、`TCNT0` 计数、255→0 置 `TIFR0.TOV0`、`OCR0A/B` 匹配置 `OCF0A/B`、`TIFR0` **写 1 清零**）、**中断派发**（指令边界；`TIMSK0`+`SREG.I` ⇒ 清 I、压 PC、清 flag、跳向量、记 4 周期；**SEI 后一条指令先执行**，§6.7.1 p.16；`RETI` 弹 PC + 置 I）、`SREG` 映射到 I/O 0x3F / 数据 0x5F |
| 未建模（明确列出） | 外部 T0 引脚时钟、`WGM≠000`、`TIFR0` 硬件延迟、`PRR`、OC 输出、Timer1/2、UART/SPI/TWI 时序、睡眠/EEPROM；**停机点后不再派发**；**不是周期精确** |
| **bug ①（后端，已最小修复）** | **`fn main` 没有 `RET`**：有 `every` 时主程序返回后**落进紧跟的 `__isr_timer0__` 体**多跑一遍、`RETI` 把 `RCALL fn_main` 压的返回地址弹走（修前实测 ticks=4 / 向量只 3 次）。修复：所有 fn 统一结尾 `RET`；回归单测 `every_fn_ends_with_ret_including_main`；既有 `nested_loops_use_distinct_labels` 期望 5→6（badvec 自环成独立目标）|
| **bug ②（sim 模型，已修）** | `SREG` 没映射到 I/O 0x3F ⇒ ISR 的 `IN r0,SREG`/`OUT SREG,r0` 把主程序被打断时的 C/Z 清掉 ⇒ 主循环条件跳错（多任务测试里 `while a<6` 在 a=3 提前退出）。修复 + 单测 `sreg_is_mapped_at_io_0x3f_and_data_0x5f` |
| **未修复风险（如实登记 ✗）** | ISR 现场**只在用到 UART 环时**才保存 `Z`（r30:r31）；若 `every` 任务体调用带缓冲的外设方法（`spi.write(buf)` 等缓冲循环用 Z）且主程序也在 Z 中，ISR 可能 clobber Z ⇒ 建议加"任务体是否用 Z"分析或有 `every` 时无条件保存 Z（sim 不建模 SPI/I²C 时序，无法确定性复现 ⇒ 本轮不做无证据改动）|
| **真跑断言（4 条全绿）** | ① `every 1ms{ticks+=1}` + `while ticks<3{}` ⇒ **ticks=3、中断 3 次、49313 周期**；② ISR 改 state 主循环可见；③ 主循环 u32 累加 1500 次期间被 ISR 打断 ⇒ **sum=1124250 一字不错**（ISR 现场保存的运行时证据）；④ 1ms/2ms 两任务共享 Timer0 ⇒ **a=6/b=3** |
| 证据 | sim **32 passed**（+10）；`zl-cgen-avr` **90 passed**（+1）＋ semantics **25 passed**（+4）；`avr_build` 12；clippy 0 |

### 87.2 Xtensa I²C **`probe`**（teammate `xtensa-adc`）—— I²C 四方法闭环

| 落点 | 内容 |
| --- | --- |
| 命令表 | `RSTART → WRITE(1, ack_check_en=1, ack_exp=0)[addr<<1|0] → STOP` = 写事务命令表 **p.997–998 §27.5.1** 的"只发地址"特例；`ack_check_en`/`ack_exp` 语义 **p.994 §27.4.9 第 5 条**；`INT_RAW.NACK`=bit10（p.1029）、语义 **p.1015 §27.6**。**S3 TRM 无独立 probe 示例页 ⇒ 不编页号**，沿用上述两处 |
| **语义关键**：NACK 不是错误 | 从机应答 ⇒ **true**；无器件 ⇒ NACK ⇒ **false，正常继续（不写 a2、不 trap）**；只有 `TIME_OUT`/`ARBITRATION_LOST` ⇒ `a2=2/3` + `ILL`（bool 装不下总线故障，不许静默当 false）。代码/诊断/SOURCE/测试四处都写清 |
| bool 落点 | spec `probe` 是 `ret: "bool"`；本后端 bool = 寄存器 0/1 + 4 字节槽 ⇒ **`let`/`state`/`if` 全部支持**（无需"只在条件位置"降级）|
| 实现 | `probe_commands`、`i2c_probe`（TX 只推 1 字节地址）；顺手把 `i2c_arm_and_wait` 拆成 `i2c_arm`/`i2c_poll_done`/`i2c_fail_on_bit` 复用（write/read/write_read 语义与错误码不变，回归全绿）|
| 证据 | `zl-cgen-xtensa` **179 passed**（+4）；`xtensa_build` **19 passed**（+1 e2e：命令字 RSTART/WRITE(1)/STOP 与 COMD0..2 写入、`beqz` 分支、movi 1/2）|
| 未做 ✗ | 4 变体联合运行期 tag、10 位地址、双地址、非 FIFO、从机、时钟拉伸、>32 B 分段；命令字位号仍跨仓引用；真板未验证 ✗ |

### 87.3 8051 **乘法（u8/u16/u32 从零接上）**（teammate `xtensa-uart-rx`）

| 落点 | 内容 |
| --- | --- |
| 调研发现 | 本任务前 8051 后端**完全没有乘法**（IR 无 `Mul`、asm 无 `MUL`、lower 一律点名）⇒ 实际是"从零接乘法（u8/u16/u32 同一套形状）"，u8/u16 也一并新实现 |
| 部分积推演 | 8051 只有 `MUL AB`（`A4`：A×B ⇒ **A=低、B=高**，C 清 0；手册 PDF p.364）；n 字节乘只累加 `i+j ≤ n−1` 的项（u8=1/u16=3/**u32=10**），高位丢弃 = 模 2^(8n)；每项 `acc[pos]+=lo`（`ADD` 出 C）→ `acc[pos+1]+=hi+C`（`ADDC A,B`=`35 F0`）→ 进位用 `ADDC A,#0`（`34 00`）立刻传完；`pos=n−1` 只加 lo |
| 语义验证（硬要求） | 扩 `Exec8051`（直接寻址扩到 0xFF、`B=F0H`、新增 **`MUL AB`**、**`ADDC A,#imm`**，现 **16 操作码**，未知仍报错）；真实机器码上 u32 **36 组**边界（含 `0xFFFF_FFFF×2` 回绕、最高字节交叉项、`0x0100_0000² = 2^48 ⇒ 低 32 位 0`）、u16 12 组、u8 8 组与 Rust `wrapping_mul` **全部一致**；**反空转自检**：临时把 `ADDC A,B` 改成 `ADDC A,#0` ⇒ 测试立刻红，还原 ⇒ 对拍非空转 |
| 证据 | `zl-cgen-8051` **67 passed**（+5）；`mcs51_build` **12 passed**（+2：u32 部分积计数 `MOV B,A`=10/`ADDC A,B`=6/`ADDC A,#0`=4/无 `DIV AB`；u32 除法 CLI 点名）|
| 未做 ✗ | u32 除法/取模（L3b，32 轮移位-减）、u32 十进制打印、饱和/检查乘法档（`*|`/`*?`）；嵌套 u32 乘法会命中"临时槽用尽"明确 `E8002`；受限执行器不外推到 GPIO/UART/Timer0；真板未验证 ✗ |

### 87.4 金标准：① ✅ 复跑通过；② **基线被 /tmp 清理，已入库持久化**

- **① esptool 对拍 ✅**：本轮 `/tmp/esp_venv` 被系统清理（临时目录被删）⇒ Lead 用
  `pip install --target .esp_pkgs --no-deps esptool==4.7.0` ＋ 运行期依赖（`intelhex`/`ecdsa`/`reedsolo`/`pyserial`）
  重装到**工作区**并复跑：**逐字节相同，esptool 65856 B == zl-esp-image 65856 B**，扁平镜像 280 B @ 0x42000000。
  ⇒ 从此 esptool 不再依赖 `/tmp`（安装/复跑步骤写进 `tools/golden/README.md`）。
- **② GD32 `app.bin` 对拍：本轮未复跑 ✗（基线被 /tmp 清理删除）**。事实与补救：
  - `/tmp/hello-before-h9.bin`（H9 改动前基线）已不存在；本轮无法再 `cmp`；
  - 但本轮改动**没有触碰 C 路径**：`crates/zl-cgen/src/lib.rs` mtime 11-01 03:10（批 6 只加注释，当批已验
    产物逐字节不变）、`crates/zl-arm/src/lib.rs` 10-19、`crates/zl/src/main.rs` 10-30；本批改的是
    `zl-avr-sim`/`zl-cgen-avr`/`zl-cgen-xtensa`/`zl-cgen-8051` 与测试；
  - **补救**：把当前 `app.bin`（**3600 B**，sha256 `07d6dffaae8c044d350449622e7092a6dba4086ac0c18ca651f2e9fe2a19bf4c`）
    复制进 `tools/golden/gd32vf103-hello.app.bin` 并写 `tools/golden/README.md`（含 sha256/来源/复跑命令）
    ⇒ 此后每一批都能用**入库基线**复跑"零行为变化"判据，不再依赖 `/tmp`。

### 87.5 Lead 侧独立复核

```
zl-avr-sim 32 ｜ zl-cgen-avr 90 + semantics 25 ｜ zl-cgen-xtensa 179 ｜ zl-cgen-8051 67
zl-mir 13 ｜ zl-pkg 54 ｜ xtensa_build 19 ｜ avr_build 12 ｜ mcs51_build 12
check-packages **138/65** ✓ ｜ check-assertions 101 文件 / 1660 条 / 0 弱断言 ✓ ｜ check-docs ✓
gen-docs-site --check EXIT=0 ｜ clippy --workspace -D warnings → 0 ✓
金标准① esptool 逐字节 ✅（65856 B）｜ 金标准② 基线已入库（sha256 07d6dffa…），本轮未复跑 ✗（原基线被 /tmp 清理）
```

文档已同步：`docs/23 §7.3`（I²C probe 段、数字 179/19）、`docs/19 §8`（AVR sim 行更新、8051 乘法行、
I²C 行更新）、`docs/22 T4`（新增 I²C probe / AVR sim Timer0 / 8051 乘法三条）。

### 87.6 仍未做 / 未验证 ✗

- **真板全未验证**；sim 的 Timer0/中断模型是简化（非周期精确、无 UART/SPI/TWI 时序）；
- **AVR 剩余风险**：ISR 只在 UART 环存在时保存 `Z` ⇒ `every` 任务体用缓冲外设时 Z 可能被 clobber（建议下一轮修：加"任务体是否用 Z"分析）；
- Xtensa：I²C 联合 tag/10 位地址/>32 B 分段、PWM、`interrupt`、`take_line`、值位置 `match`、窗口 ABI；
- AVR：UART RX 的 ISR（USART 收发时序模型）、`/` `%`、u32 乘（AVR 后端 u32 乘仍点名？确认现状）、`probe`/`match`；
- 8051：u32 除法/十进制打印、高阻输入、上拉、函数调用、`assert`/`panic`；
- 仓库级：C 后端仍未消费 ADC 配置字段；`as` 窄化语义文档-实现不一致待统一决策。

---

## 88 本轮进展（**多 agent 批次·九**，全部硬件无关）：Xtensa **PWM（LEDC CH0）** ＋ 8051 **除法/取模** ＋ AVR **ISR 保存 Z 硬化（纠正上轮误报）** ✅（2026-11-01）

三个 teammate（`xtensa-adc` / `xtensa-uart-rx` / `avr-adc`）并行；Lead 做文档、金标准持久化后的复跑与独立复核。

### 88.1 Xtensa **PWM（LEDC 通道 0）**（teammate `xtensa-adc`）

| 落点 | 内容 |
| --- | --- |
| spec 真相 | 族名 **`Pwm`**（不是 `AnalogOut`）：`set(u8)` 0..100%、config = **`hz` 必填** ＋ `invert`/`complementary`/`dead_time_ns`；**MIR 只有 `hz`** ⇒ 后三个配置在冻结的 MIR 里没字段，后端读不到也**点不了名**（已知缺口，需补 MIR，做法同 `resolution_bits`）|
| TRM 事实 | LEDC 第 35 章（p.1310 起），基址 `0x6001_9000`（**p.408**）；`SYSTEM_LEDC_CLK_EN/RST` = PERIP_CLK_EN0/_RST_EN0 **bit12（时钟门复位值 0，必须显式开）**（**p.831/p.833**）；`LEDC_CONF.APB_CLK_SEL=1`（APB_CLK，**p.1312**）；小数分频 `CLK_DIV = A + B/256`（**p.1312 §35.3.2.2**）；**`fPWM = f_clk/(CLK_DIV·2^DUTY_RES)`**（**p.1313 §35.3.2.3**）；占空比 `Lpoint = DUTY + HPOINT`（p.1314–1315）；寄存器偏移/位段 **p.1317–1322** |
| **引脚路由** | **必须走 GPIO 矩阵**：`ledc_ls_sig_out0` = 信号 **73**（TRM **p.485–486 Table 6.11-1**，IO MUX 直连 = **no**），`GPIO_FUNCx_OUT_SEL_CFG` 的 `OUT_SEL=73`＋`OEN_SEL=0`（p.508），IO_MUX `MCU_SEL=1`（p.477/p.514）；引脚 **GPIO11**（Datasheet p.16）|
| 实现 | 初始化（SYSCON 时钟/复位脉冲 → `LEDC_CONF` → `TIMER0_CONF`（取当前 hz 下最大可用分辨率 1..=14 ＋ 1/256 四舍五入小数分频，**不可表示点名不夹取**，可表示约 4.77 Hz..40 MHz）→ 通道 0（HPOINT=0/DUTY=0/SIG_OUT_EN/IDLE_LV=0）→ GPIO 矩阵/IO_MUX）；`set(percent)`：`duty = round(percent·2^RES/100)`，写 `CH0_DUTY` ＋ `PARA_UP_CH0`（下次溢出生效）；**编译期常量**下译期算好、>100 点名；**运行期表达式**先做 `percent ≤ 100` 检查（越界 ⇒ `a2=5` + `ILL`，不夹取）再用软乘/软除助手算 |
| 顺手修的坑 | ① `eval_bin_inner` 对 Div/Mul 会先各算一遍操作数（dst 是临时寄存器时耗尽 a8..a11）⇒ 先算乘除、最后取基址 store；② `__zl_udivmod` 把 a8/a9/a10 当 scratch ⇒ 助手调用期间不能有活着的临时寄存器；③ `expr_has_call` 补"运行期 `Pwm.set` 也算调用"（否则 main 不存 a0，助手返回 `ret` 会飞）|
| 证据 | `zl-cgen-xtensa` **184 passed**（+5）；`xtensa_build` **20 passed**（+1 e2e：TIMER0_CONF 配置字 DUTY_RES=14/DIV=4+226/256、50%⇒DUTY=8192、6 个 LEDC 偏移 `s32i`、GPIO 矩阵/IO_MUX 地址、运行期 set 有 ≥2 条 `call0`；3 个失败用例）|
| 未做 ✗ | `invert`/`complementary`/`dead_time_ns`（MIR 缺字段）、多通道（8 通道/4 定时器 + 同定时器频率一致性检查）、渐变/中断/dither、**真板波形未验证 ✗**（APB=80 MHz 是假设）|

### 88.2 8051 **除法/取模（u8/u16/u32）**（teammate `xtensa-uart-rx`）

| 落点 | 内容 |
| --- | --- |
| 除零决定（先查规范） | `docs/03:140`/`docs/04:111`：常量除零 = 编译错误、运行期 = trap；**8051 没有 trap/非法指令可引用** ⇒ 常量 0 除数在 `lower`+`emit` **两层点名**；**运行期除数为 0** 逐字节检查后 **`SJMP $`（`80 FE`）原地停机**（可观测、**绝不静默返回 0**），代码/测试/报告都写明这是 **"trap 的近似"** 而非真 trap |
| 算法 | u8 用一条 `DIV AB`（`84`：A=商、B=余数，手册 PDF p.364）；u16/u32 用经典 **restoring 移位-减长除**（`RLC` 取 Q 最高位 → R/Q 各 n 字节左移 → `SUBB` 借位链比较 → `JC` 跳过或不减 → `ORL Q[0],#1` → `CJNE A,#8n` 循环），u32 只用 7/8 临时槽（未降级到 u16）|
| 语义验证 | `Exec8051` 扩到 **21 操作码**（`DIV AB`/`RLC A`/`INC direct`/`ORL direct,#imm`/`CJNE A,#imm` + `SJMP` 自旋停机检测）；真实机器码上 **u32 47 组 × (`/`、`%`) = 94 次运行**、u16 22×2、u8 12×2 与 Rust（`checked_div`/`checked_rem`）**全一致**；除零停机 u8/u16/u32 × `/`/`%` 六组合各验证一次；**反空转自检**：把 `JC` 改 `JNC` ⇒ 测试立刻红，还原 |
| 证据 | `zl-cgen-8051` **73 passed**（+6）；`mcs51_build` **13 passed**（+1：u32 双长除 2 条 `CJNE A,#32`、无 `DIV AB`、≥2 停机点；另 u32 常量除零 CLI 点名）|
| 未做 ✗ | u32 十进制打印、饱和/检查档、**"停机"≠真 trap**（8051 无异常机制，如实登记）、嵌套 u32 除法会命中"表达式过深" `E8002`、受限执行器不外推、真板未验证 ✗ |

### 88.3 AVR **ISR 保存 Z 硬化**（teammate `avr-adc`）—— 含一次诚实的**自我纠错**

| 落点 | 内容 |
| --- | --- |
| **纠正上轮误报** | 上轮登记的"SPI/I²C 缓冲循环用 Z" **是误报**：逐处 grep + 读发射代码核实，**Z（r30:r31）的唯一 4 处使用点全部是 UART 收发环**（`uart_tx_enqueue`/`match read()` 环 pop/两个 USART ISR）；SPI/I²C 缓冲是**编译期展开成常量地址 `LDS/STS`**（不碰 Z）；u16/u32 乘法只用 ACC/OP；`state.u8[N]` 下标读写根本没实现（`E8002`）⇒ 旧条件 `uart_ring.is_some()` 实际已覆盖全部真实使用点，**当前无可观察 bug** |
| 仍然硬化 | `Cg::isr_saves_z() = uart_ring.is_some() || has_timer_isr` ⇒ **有 Timer0 `every` 就无条件保存/恢复 Z**（+2 B 栈、每次中断 4 周期），去掉"ISR 不碰 Z 因为用 Z 的形状都恰好带 UART 环"这个隐含假设；不做静态分析（当前分析结果恒为"不用 Z"⇒ 等于不修），注释写清 Z 形状清单与取舍 |
| 修前红 / 修后绿 | 形状单测：修前 ISR 只有 **11 条 push** ⇒ 断言期望 13 条**红**；修后 **13 条 push**（多 `93EF`/`93FF`）+ 镜像 `pop r31/pop r30` + `RETI` ⇒ **绿**。sim 手写真跑 2 条：主程序 `Z=0x0300`（内容 0xAB）循环 200 次 `LD Z` 累加、Timer0 ISR 故意把 Z 改 0 —— **ISR 保存 Z ⇒ r20=0x98 正确**；**不保存 ⇒ r20≠0x98**（证明保存必要性）。**如实说明**：无法用后端生成的程序做 sim 红→绿（后端无纯 CPU 用 Z 形状），不假装验证 |
| 影响面 | 仅含 `every` 的程序产物变化（ISR 多 2 push/2 pop）；UART 环程序与无 ISR 程序**逐字节不变**；`avr_build` 12 全过 |
| 证据 | `zl-cgen-avr` **90 + semantics 25**；`zl-avr-sim` **34 passed**（+2）|

### 88.4 金标准（本轮起不再依赖 `/tmp`）

- **① esptool 对拍**：用工作区 `.esp_pkgs`（上轮持久化）复跑 ⇒ **逐字节相同 65856 B ✅**；
- **② GD32 `app.bin`**：用上轮入库的 `tools/golden/gd32vf103-hello.app.bin`（sha256 `07d6dffa…`）`cmp` ⇒ **逐字节相同 ✅**（零行为变化）。

### 88.5 Lead 侧独立复核

```
zl-avr-sim 34 ｜ zl-cgen-avr 90 + semantics 25 ｜ zl-cgen-xtensa 184 ｜ zl-cgen-8051 73
zl-mir 13 ｜ zl-pkg 54 ｜ xtensa_build 20 ｜ avr_build 12 ｜ mcs51_build 13
check-packages **138/65** ✓ ｜ check-assertions 101 文件 / 1665 条 / 0 弱断言 ✓ ｜ check-docs ✓
gen-docs-site --check EXIT=0 ｜ clippy --workspace -D warnings → 0 ✓
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② 入库基线 `cmp` 逐字节 ✅
```

文档已同步：`docs/23 §7.3`（PWM 段）、`docs/19 §8`（PWM 行、8051 除法行、计数更新）、`docs/22 T4`（PWM/8051 除法/AVR Z 硬化三条）。

### 88.6 仍未做 / 未验证 ✗

- **真板全未验证**（无 S3/UNO/STC8H 板、无示波器/信号源）；PWM 波形、8051 除法时序、AVR 中断时序都没上板；
- Xtensa：PWM 的 `invert`/`complementary`/`dead_time_ns`（**需补 MIR 字段**）、多通道/渐变/中断/dither；I²C 联合 tag/10 位地址/>32 B 分段；`interrupt`；`take_line`；值位置 `match`；窗口 ABI；
- AVR：USART 收发时序模型（sim 里还没有）、`/` `%`、u32 乘、I²C `probe`/`match`；
- 8051：u32 十进制打印、真 trap 机制（需语言级决策）、高阻输入、上拉、函数调用；
- 仓库级：C 后端仍未消费 ADC/PWM 配置字段；`as` 窄化语义文档-实现不一致待统一决策。

---

## 89 本轮进展（**多 agent 批次·十**，全部硬件无关）：MIR 补 **PWM 配置字段**（invert 真消费）＋ **AVR USART 模型**（又抓 1 个真缺口）＋ **8051 十进制打印** ＋ 新示例 `pwm-s3` ✅（2026-11-01）

三个 teammate（`xtensa-adc` / `avr-adc` / `xtensa-uart-rx`）并行；Lead 做示例、文档与独立复核。

### 89.1 MIR 补 **PWM 配置字段** ＋ Xtensa **消费 `invert`**（teammate `xtensa-adc`）

| 落点 | 内容 |
| --- | --- |
| MIR 链路 | `crates/zl-mir` 的 `Periph` 新增 **`invert: Option<bool>`、`complementary: Option<bool>`、`dead_time_ns: Option<u32>`**（文档写明"以前只到 HIR 就被静默丢掉"）；`lower_periph` 从 CST 原样搬运（与 ADC 的 `resolution_bits`/`continuous` 同一条做法）；所有 `Periph {…}` 构造点补齐（avr lib 10 处 / avr semantics 1 处 / 8051 lower 3 处，**均为 `#[cfg(test)]` literal**）|
| **`invert` 真消费** | TRM **p.1314–1315**：`cnt==Hpoint`→输出 1、`Lpoint = DUTY + HPOINT`；本批 `HPOINT=0` ⇒ 高电平占比 = `DUTY/2^RES`；**percent 定义 = 高电平占比**（`docs/05 §3.2`）⇒ `invert=true` 中间档写 `2^RES − duty`、两端点极性互换 |
| 端点不猜 | `DUTY=0` 时 Hpoint/Lpoint 重合、`DUTY=2^RES` 越界，**TRM 没写比较器谁优先 ⇒ 不猜**；改用 `SIG_OUT_EN=0` ＋ **`IDLE_LV`**（p.1319–1320「关断时输出电平」）给出确定恒定电平；运行期百分比也按 0/100/中间三支生成 |
| `complementary`/`dead_time_ns` | **声明级 `E8002`**：LEDC 第 35 章**没有死区硬件**，互补要第二通道+相位（未取证）⇒ 不做也不静默；`dead_time_ns` 写了就点名（"写了却不生效"比拒绝更糟）|
| C 后端 | **只加注释登记未消费**（C 侧驱动没有极性/死区参数）⇒ 产物逐字节不变 |
| 证据 | `zl-mir` **40**；`zl-cgen-xtensa` **187**（+3）；`xtensa_build` **21**（+1：不写 invert ≡ 显式 false 产物逐字节相同、`invert=true` 指令流不同，用"常量是否真被 `l32r`/`movi` 装入"作判据避免同值陷阱；两条声明级失败用例）|
| 未做 ✗ | C 后端消费、AVR/8051 接 PWM、互补+死区（需第二通道+相位）、多通道/渐变/中断/dither、真板波形 ✗ |

### 89.2 `zl-avr-sim` 加 **USART0 模型**（teammate `avr-adc`）—— 又抓到一个真缺口

| 落点 | 内容 |
| --- | --- |
| sim 新能力 | CPU 视角的 `UCSR0A/B/C`/`UBRR0`/`UDR0` 语义（写 `UDR0`=TX 捕获＋`UDRE0`/`TXC0`；读 `UDR0`=RX 弹字节并清 `RXC0`；`RXEN0=0` 冲刷）；**三个中断向量** `USART_RX`=字 36 / `USART_UDRE`=38 / `USART_TX`=40（向量号优先级、响应清标志规则按手册 **§19.6.3 p.151 / §19.7.3 p.154**）；API `inject_usart_rx`/`usart_tx_bytes` |
| 页号事实 | USART 章 §19 p.143–162；`UDR0` p.159（2 级 FIFO）、`UCSR0A` p.159–160（初值 0x20 UDRE0=1）、`UCSR0B` p.160–161、`UCSR0C` p.161–162、`UBRR0` p.162；向量表 Table 11-1 **p.49** |
| 未建模（列清） | 波特率/移位移位时间/帧错误/DOR/2 级 FIFO 溢出/9 位/校验/同步/MSPIM/"UDRE0=0 时写 UDR 被忽略"/中断延迟 |
| **抓到的真缺口（已最小修复）** | **AVR 的 `write_line` 完全缺失**：规范 `spec/stdlib.md` G1 定义 = 追加行结束符（Xtensa 已发 CRLF），AVR 旧 `uart_write` 直接 `E8002`。修复：`write`/`write_line` 都接受、直写与环路径都追加 **`\r\n`**、`expr_needs_uart_ring` 认 write_line 运行期实参、抽 `uart_send_polled` 复用；+4 条单测（修前红→修后绿）|
| **真跑断言（5 条）** | ① `write("AB")+write_line("CD")` ⇒ TX=`"ABCD\r\n"`；② 注入 `"X"` ⇒ `read()` 得 0x58；③ 注入 10 字节 ⇒ `count=10/last='!'/total=0x2A/done=1` 不丢字节；④ 空环 ⇒ `Empty` 分支；⑤ TX 环经 UDRE ISR 排空 ⇒ `"abcde\r\n"`、UART 中断 ≥7 次 |
| 证据 | `zl-avr-sim` **40**（+6）；`zl-cgen-avr` **94**（+4）＋ semantics **30**（+5）；`avr_build` 12 |

### 89.3 8051 **十进制打印（u8/u16/u32）**（teammate `xtensa-uart-rx`）

| 落点 | 内容 |
| --- | --- |
| 算法 | **重复减法、高→低输出、无需缓冲**：对 10 的幂表逐位反复减、减几次就是数字；前导零抑制 + 最低位强制（`n=0` 打 `"0"`）；4 字节比较/减法用 `CLR C` + `SUBB` 借位链（幂是编译期常量 ⇒ 立即数）。**不用 `/10 %10`** 是因为那要先出低位、需最多 10 字节缓冲逆序，而 IR/内存计划没有局部字节缓冲设施（不偷偷加隐藏全局）|
| 语义验证 | `Exec8051` 扩到 **27 操作码**（`SUBB A,#imm`/`ADD A,#imm`/`MOV Rn,#imm`/`DJNZ`/`SETB`/`ANL direct,#imm`/`CJNE` 补 C 标志）＋ **建模 UART 字节流捕获**（`MOV SBUF,A`→output+TI、`JNB TI`、`CLR TI`）；真实机器码上捕获字节流与 Rust `format!` **逐字节一致**：u8 **12 组**、u16 **12 组**、u32 **20 组**（含 0/位数跃迁/10 位全 9/`0xFFFF_FFFF`）；**反空转自检**（把 `b'0'` 改 `b'1'` 立刻红）|
| **⚠ 如实登记的阻塞** | **端到端源码入口未打通**：HIR 把 `Uart.write` 实参收紧成 `u8[]`/`str`，`console.write(state.n)` 在 HIR 报 **`E3001`**；本任务范围内改不了 HIR ⇒ e2e 改成**钉住该边界**（`mcs51_build_names_decimal_print_source_gap`）。后端能力已完成 + 有语义证据，但源码入口缺一条 HIR 放行（下一轮任务）|
| 证据 | `zl-cgen-8051` **78**（+5）；`mcs51_build` **14**（+1）|
| 未做 ✗ | 源码入口（HIR）、`Buf.write_u32`、UART 时序模拟、真板未验证 ✗ |

### 89.4 新示例 `examples/pwm-s3`（Lead）

LEDC CH0 / GPIO11 / 1 kHz：`pwm.set(50u8)`（编译期常量）＋ `while` 里 `state.level` 10%→90%（**运行期表达式路径**，含 `≤100` 检查 + 软乘/软除）＋ `set(100u8)`；
实测构建 **908 B / 152 条指令**；README 写清 GPIO 矩阵信号 73、`fPWM = f_clk/(CLK_DIV·2^DUTY_RES)`（p.1313）、`IDLE_LV` 端点、APB=80 MHz 假设与真板验证步骤（**未验证 ✗**）。`check-packages` 现 **139 个包**。

### 89.5 Lead 侧独立复核

```
zl-avr-sim 40 ｜ zl-cgen-avr 94 + semantics 30 ｜ zl-cgen-xtensa 187 ｜ zl-cgen-8051 78
zl-mir 40 ｜ zl-cgen 77 ｜ xtensa_build 21 ｜ avr_build 12 ｜ mcs51_build 14
check-packages **139/65** ✓ ｜ check-assertions 101 文件 / 1687 条 / 0 弱断言 ✓ ｜ check-docs ✓
gen-docs-site --check EXIT=0 ｜ clippy --workspace -D warnings → 0 ✓
```

文档已同步：`docs/23 §7.3`（PWM 配置字段/invert 段、数字 187/21）、`docs/19 §8`（AVR UART 真跑行、8051 十进制行、计数更新）、`docs/22 T4`（MIR PWM/AVR USART/8051 十进制/pwm-s3 四条）。

### 89.6 仍未做 / 未验证 ✗

- **真板全未验证**（无 S3/UNO/STC8H 板、无示波器/串口对端）：PWM 波形、UART 时序、8051 打印都没上板；
- **待打通**：HIR 放行 `console.write(<整数>)`（8051 后端已就绪；AVR/C/Xtensa 也受同一限制）；
- Xtensa：PWM 互补+死区/多通道/渐变、I²C 联合 tag/10 位地址/>32 B 分段、`interrupt`、`take_line`、值位置 `match`、窗口 ABI；
- AVR：sim 的波特率/帧时长/DOR/2 级 FIFO、`/` `%`、u32 乘、I²C `probe`/`match`；
- 8051：`Buf.write_u32`、真 trap 机制、高阻输入、上拉、函数调用；
- 仓库级：C 后端仍未消费 ADC/PWM 配置字段；`as` 窄化语义文档-实现不一致待统一决策。

---

## 90 本轮进展（**多 agent 批次·十一**，全部硬件无关）：**HIR/spec 放行 `console.write(整数)`**（C/8051 打通）＋ **Xtensa PWM 多通道** ＋ **AVR USART 时序模型** ✅（2026-11-01）

三个 teammate（`xtensa-uart-rx` / `xtensa-adc` / `avr-adc`）并行；Lead 做文档（含 `docs/05 §3.3` 同步）与独立复核。

### 90.1 **HIR/spec 放行 `console.write(<整数>)`**（teammate `xtensa-uart-rx`）—— 一次解锁四后端的源码入口

| 落点 | 内容 |
| --- | --- |
| spec 机制 | `spec/stdlib.json` 给 `Uart.write`/`write_line` 新增 **`accepts` 实参类型集合**：`["in u8[]", "u8", "u16", "u32"]`（`str` 由 `in u8[]` 零拷贝接受，`params` 主签名不动）；`tools/gen-stdlib.py` 生成 `StdMethod.accepts`（非空才生效，其它方法 `&[]` 走原路径）；`zl-spec` 重生成 + `--check` 通过 |
| HIR | 新增 `check_arg_accepts`：无后缀整数字面量按集合里**第一个整数类型**（u8）定型（不报 E1004；`write(300)` 仍按 u8 报越界）；其它实参逐候选探测并**回滚探测期诊断**；全不匹配 ⇒ `E3001` 且 expected 写清 `u8[] | u8 | u16 | u32` |
| **后端现状（逐个真构建验证）** | **C 后端：已实现**（`uart_write_int` 内联十进制 → `zl_uart_write`/`_line`；**不走切片模板**，避免 `{0:len}` 展开成 0 静默发空；host 运行 + ARM `thumbv7m` 交叉编译链接通过 + FakeUart 字节计数 = 十进制位数）；**8051：源码入口打通**（e2e 从"钉 E3001 边界"改成**正面**：`write(state.n:u32)`+`write(255u8)`+`write(65535u16)` 真构建，20 个位块形状断言、无 `DIV AB`）；**AVR/Xtensa：未实现但优雅 `E8002` 点名**（不 panic、不静默发空）——列为下一轮缺口 |
| 不回归 | `write("str")`/`write([u8])`/`write_line` 语义与产物不变：`avr_build` 12、`xtensa_build` 22、`mcs51_build` 14、`dbg_print` 7 条 e2e 全绿 |
| 证据 | `zl-hir` **30**（+2）、`zl-spec` 14、`zl-mir` 4、`zl-cgen` **41**（+1）、`zl-cgen-8051` 78、`zl-cgen-avr` 94+33、`zl-cgen-xtensa` 190 |
| 备注 | 队友为打通 spec→生成物**改了 `tools/gen-stdlib.py`（约 8 行）**，超出原定写范围但属必经路径（JSON 的 `accepts` 否则到不了 HIR），已在报告与本节备案；`gen-stdlib --check` 通过 |

### 90.2 Xtensa **PWM 多通道**（teammate `xtensa-adc`）

| 落点 | 内容 |
| --- | --- |
| TRM 依据 | **8 个 PWM 发生器 + 4 个定时器**（**p.1310 §35.2**）；`CONF0.TIMER_SEL`=bits1:0 把通道绑到定时器（**p.1319**），每定时器只有一份 `TIMERx_CONF`（`DUTY_RES`+小数分频，**p.1322**）；S3 只有 LS 一组：`ledc_ls_sig_out0..7` = GPIO 矩阵信号 **73..80**（p.485–486，Direct via IO MUX=no）|
| 分配规则 | 通道号 = `Pwm` 句柄**声明顺序**（0..7）；定时器号 = 通道号 % 4（策略，硬件允许任意 `TIMER_SEL` 映射）；**CH0 单通道产物逐字节不变** |
| 频率一致性 | 同一物理定时器上出现两种以上 `hz` ⇒ **E8002 点名 TIMER 号与每个句柄/hz**（`docs/05 §3.2` 语义），不静默挑一个；不同定时器可不同频率 |
| 其它错误 | >8 句柄 ⇒ 点名 8 通道上限；`complementary`/`dead_time_ns` 仍声明级点名（LEDC 无死区硬件）|
| 证据 | `zl-cgen-xtensa` **190**（+3 单测、既有 8 条 PWM 单测全保留 ⇒ CH0 行为未变）；`xtensa_build` **22**（+1 e2e：双通道真构建，两个 TIMER_CONF/DUTY/CONF0 偏移、`MOVI` 16/17 的 TIMER_SEL、两个 GPIO 矩阵地址与信号 73/74；失败用例频率冲突与 9 句柄）|
| chip.toml | 新增 PWM 脚 gpio12/13/14/21（Datasheet p.16/p.17），gpio2..6 追补 `Pwm` 能力（TRM p.476 §6.5.1：LEDC 经矩阵可到 GPIO0~21/26~48）|

### 90.3 `zl-avr-sim` **USART 时序模型**（teammate `avr-adc`）

| 落点 | 内容 |
| --- | --- |
| L1 | **2 级接收 FIFO**：注入字节按波特率逐帧到达；FIFO 满（2 个未读）时第 3 个**丢弃 + `DOR0=1`**；读 `UDR0` 弹一级并清 `DOR0`；`RXEN0=0` 冲刷 |
| L2 | TX = 发送缓冲+移位寄存器+位时钟（一位 = `divisor·(UBRR0+1)`，divisor 16/8 按 `U2X0`；一帧 10 位）；**`UDRE0=0` 时写 `UDR0` 按手册忽略**并计数；新增 `usart_tx_cycle_marks()`/`usart_frame_cycles()`/`usart_tx_idle()`/`usart_tx_ignored_writes()` |
| L3 | `FE0`/`UPE0` 可注入（读出该字节时置位、再读清）；`TXC0/TXCIE` 响应清 TXC |
| 页号 | `UDR0` §19.10.1 **p.159**（2 级 FIFO、"UDRE0=0 时写入被忽略"）；`RXC0`/`DOR0`/`FE0`/`UPE0` §19.7.3–4 **p.154**；`UDRE0`/`TXC0` §19.6.3 **p.151–152**；帧/波特率 §19.4 **p.148** / Table 19-1 **p.146** |
| 真跑 | sim 手写机器码 6 条（FIFO+DOR、写忽略、每字节时间≈一帧且 U2X 减半、UDRE/TXC 时序、FE/UPE）；semantics 8 条 UART（新增 RX 时间、TX 轮询时间、**后端 ISR 与 2 级 FIFO 一致性**；其余按真实时序重写）|
| 反空转 | 3 处故意变异（去 FIFO 深度/去 UDRE 忽略/忽略 U2X）均使对应测试**红**，还原全绿 |
| 诚实边界 | 后端 ISR（~100 周期）总能在最小帧（160 周期）前排空 FIFO ⇒ **DOR 无法用后端程序构造**（这其实是后端不丢字节的好事）⇒ DOR 证据在 sim 手写流；未建模：起始位检测/过采样/真实帧解码/校验/9 位/MPCM/中断抖动 |
| 证据 | `zl-avr-sim` **45**（+5）；`zl-cgen-avr` 94 + semantics **33**（+3）；`cgen-avr/src/lib.rs` **零改动**（后端无 UART bug）|

### 90.4 Lead 侧独立复核

```
zl-avr-sim 45 ｜ zl-cgen-avr 94 + semantics 33 ｜ zl-cgen-xtensa 190 ｜ zl-cgen-8051 78
zl-spec 14 ｜ zl-hir 30 ｜ zl-mir 4 ｜ zl-cgen 41 ｜ xtensa_build 22 ｜ avr_build 12 ｜ mcs51_build 14
check-packages **139/65** ✓ ｜ check-assertions 101 文件 / 1697 条 / 0 弱断言 ✓ ｜ check-docs ✓
gen-stdlib --check ✓（19 种类/17 配置/75 方法/25 内建）｜ gen-docs-site --check EXIT=0
clippy --workspace -D warnings → 0 ✓
```

文档已同步：`docs/05 §3.3`（`console.write` 实参类型集合与整数十进制语义，以及后端能力差异）、
`docs/23 §7.3`（PWM 多通道 + `console.write(int)` 源码入口现状）、`docs/19 §8`（PWM 多通道行、
8051 十进制"源码入口已打通"、新增"跨后端 HIR accepts"行）、`docs/22 T4`（PWM 多通道 / HIR 整数实参 / AVR USART 时序三条）。

### 90.5 仍未做 / 未验证 ✗

- **真板全未验证**；
- **十进制打印缺口**：**AVR 与 Xtensa 后端仍未实现 `console.write(<整数>)`**（优雅 E8002；下一轮两小任务即可补齐：AVR 用软件换算、Xtensa 复用自研 `__zl_udivmod` + 11 字节缓冲逆序发，路径已由两位队友对齐、无需 ISA 预研）；
- Xtensa：PWM 互补+死区/渐变/中断/dither、I²C 联合 tag/10 位地址/>32 B 分段、`interrupt`、`take_line`、值位置 `match`、窗口 ABI；
- AVR：`/` `%`、u32 乘、I²C `probe`/`match`、sim 的真实帧解码/校验；
- 8051：`Buf.write_u32`、真 trap、高阻输入、上拉、函数调用；
- 仓库级：C 后端仍未消费 ADC/PWM 配置字段；`as` 窄化语义文档-实现不一致待统一决策。

---

## 91 本轮进展（**多 agent 批次·十二**）：**`console.write(<整数>)` 四后端闭环**（AVR + Xtensa 补齐）＋ 文档对账 ＋ 新示例 `echo-uno` ✅（2026-11-01/02）

三个 teammate（`avr-adc` / `xtensa-adc` / `docs-reconcile`）并行；Lead 做示例、文档与独立复核。

### 91.1 AVR **十进制打印**（teammate `avr-adc`）—— 四后端闭环的最后一格之一

| 落点 | 内容 |
| --- | --- |
| 算法（**10 的幂重复减法，不做软件除法**） | AVR 无硬件除法（`Div/Rem` 仍点名）⇒ 照 8051 的形状：值求值到 SRAM 临时槽 → 对 10 的幂表从高到低反复"减到不够减"数出该位（`CP/CPC` 比较链 + `SUB/SBC` 减链 + `INC` 计数）→ **前导零抑制**（`started` 槽）+ 最低位强制输出（`0` ⇒ `"0"`）→ `'0'+digit` 经环/直写发出；`write_line` 仍追加 `\r\n` |
| 临时槽/寄存器 | **u8 3 B / u16 4 B / u32 6 B** SRAM 临时槽（`alloc_temp` 单调，用尽 ⇒ `E8002`）；寄存器只用 `ACC`(r24..27)/`OP`(r16..19)，两者都在 ISR 现场保存范围内 |
| 运行期值 | `eval` 通用求值路径 ⇒ `console.write(state.n)`、`write(state.a + state.b)` 都真算（不是常量折叠）|
| **真跑对拍（4 条，逐字节）** | u8 常量 `0,9,10,99,100,255` ⇒ `b"091099100255"` ✓；u32 运行期 `0xFFFF_FFFF` ⇒ `b"4294967295"` ✓；`write_line(65535u16)` ⇒ `b"65535\r\n"` ✓；运行期 `300+45` ⇒ `b"345"` ✓；每条断言 `ignored_writes==0`、忙等后发送空闲 |
| 形状/e2e | crate 单测 +3（重复减法形状/u32 1e9 逐字节 `LDI 00,CA,9A,3B`/误用点名）；`avr_build` +1（真构建，自算 HEX 断言 20 条 JMP 向量、`CP/CPC×3`、`SUB/SBC×3`、`ADD`、`CPI 0`、`INC`）|
| 证据 | `zl-cgen-avr` **97**（+3）＋ semantics **37**（+4）；`zl-avr-sim` 45（未改）；`avr_build` **13**（+1）|
| 未做 ✗ | `u64`/有符号/浮点/bool 仍点名；无十六进制/补零格式化；**真板未验证 ✗** |

### 91.2 Xtensa **十进制打印**（teammate `xtensa-adc`）—— 四后端闭环完成

| 落点 | 内容 |
| --- | --- |
| 分流 | `WriteItem` 新增 `Int(&Expr)`：**编译期常量** ⇒ 下译期展开成十进制字节（0 条 `call0`）；**运行期值** ⇒ CALL0 助手；`write([65u8])`（字节 0x41）与 `write(65u8)`（文本 `"65"`）**语义显式区分** |
| CALL0 助手 `__zl_uart_dec` | 栈帧 32 B（存调用者 a0、11 字节数字缓冲、写指针、位数）；`0` 特例先写 `'0'`；循环 `movi a3,10; call0 __zl_udivmod`（商 a2、余 a3）→ `digit+'0'` → **逆序**写缓冲；再从最高位正向 `l8ui` → 复用 `emit_uart_wait_space` 等 TX FIFO 空间 → `s8i` 到 `UART_FIFO` |
| **两个关键坑（已处理并写注释）** | ① **a0**：助手内部还要 `call0 __zl_udivmod` ⇒ 助手入口存/出口恢复调用者 a0，且 `expr_has_call` 认 `write/write_line` 的运行期整数实参 ⇒ 调用方 prologue 存 a0（与 PWM 运行期 set 同一约定）；② **a4..a10**：`__zl_udivmod` 长除把这些全当 scratch ⇒ 助手不能把写指针/位数放寄存器跨调用（放栈槽每轮取回）；调用方先释放 `base` 临时寄存器再 eval + call0 |
| **真跑对拍（逐字节 vs `format!`）** | 常量 9 个边界（`0/1/9/10/99/100/255/65535/4294967295`）全一致且 **0 条 call0**；运行期 u32 `12345`/`0`/MAX、u8 `255`/`0` 全一致且 call0 ≥2；`write_line` ⇒ `"42949672957\r\n"`；`write([65u8])` vs `write(65u8)` 语义区分 ✓ |
| e2e | `xtensa_build` +1：真构建断言 `call0 ≥3`（垫片+助手+长除）、`s8i ≥6`、UART 基址入池、`MOVI 55/13/10`；`write("Hi")`/`write([65u8])` 旧路径**逐字节不回归** |
| **顺带修掉的既有缺口** | `state` 的**非零标量初值**（> `movi` 12 位范围）没进字面池 ⇒ 任何 `state n: u32 = 12345` 都会发射期 `E8002`（与十进制无关的旧 bug，本轮 e2e 暴露）⇒ 已在 `collect_literals` 补上 |
| 证据 | `zl-cgen-xtensa` **194**（+4）；`xtensa_build` **23**（+1）|
| 未做 ✗ | `u16` **变量**（本后端 `ty_supported` 只收 u8/u32/i32/bool ⇒ 运行期只覆盖 u8/u32，u16 只覆盖常量）；`i32`/负数 HIR 已挡；**真板未验证 ✗** |

### 91.3 文档对账（teammate `docs-reconcile`）—— 收口批次 9–11

| 文档 | 改动 |
| --- | --- |
| `docs/17` | §4.1 包数 18→**19 颗**、新增 `espressif/esp32s3` 行（UART TX/RX、SPI GP-SPI2、I²C 四方法、PWM 多通道+invert、ADC1、`console.write(<整数>)`，**真板未验证 ✗**）；AVR 行补 `write_line`/循环/六种比较/短路/GPIO 输入/十进制；STC 行补 u32/`*`/`/`/`%`/十进制/`break`·`continue`；§7 HAL 矩阵新增 Xtensa 行、改 AVR/8051 行；§38.3/§38.5/§39.1/§39.3 重写（证据 97+12、sim 45、semantics 37）|
| `docs/21` | 新增 **§11.2 批次 8–11 续核**（8 条能力 × 代码位置 × 文档处理 ＋ 7 类修掉的假话 ＋ 仍不能写表）|
| `docs/24` | §2 S3 能力面；§7 四个 S3 新示例（echo-s3/spi-s3/i2c-s3/pwm-s3）；**Lead 另补 `examples/echo-uno`**（见 §91.4）|
| `docs/19` | §2 第 14 行补 S3 能力面；§3.9 补示例与计数；§8 **计数归一**（xtensa 194/22、avr 97/37/12、8051 78/14、sim 45、hir 30/cgen 41）、修"十行"→**24 行**、跨后端十进制行改准；intro 核对时点改 2026-11-05 |
| `docs/22` | §8 注记补批次 8–11 完成清单（不重排）；T4「仍未做」行按现状重写 + 历史说明（移出已落地项）|
| `docs/02` | `zl-cgen-8051`/`zl-cgen-xtensa` crate 行补能力 |
| 额外修 stale | `docs/05 §3.3` 与 `docs/23 §7.3` 原写"C/8051 已实现、AVR/Xtensa 仍 E8002" ⇒ 已被 task-34/35 推翻，改准为**四后端都实现 + 全部真板未验证 ✗** |
| 门禁 | `check-docs` / `gen-docs-site --check` / `check-doc-status` / `check-doc-snippets`（**77 块**）/ `check-shared-facts` 全绿；**不重排整节、交叉引用零位移** |

### 91.4 新示例 `examples/echo-uno`（Lead）—— AVR 后端 UART 端到端样本

UNO 串口字节回环：`write_line("UNO-ECHO")`（CRLF）→ `loop { match console.read() { b => write([b]); n+=1, Empty => {} } }`；
`F_CPU` 来自板级包 `arduino/uno` 的 `[clock] sysclk_hz = 16 MHz`（缺了会 `E8002 what=F_CPU`，不猜）。
实测构建 **1904 B / 952 条指令**（`app.hex`/`app.bin`/`app.lst` ＋ STK500 烧写计划）；README 写清
`write_line` CRLF、RX 环/`RXC0` 清（p.154）、`UDRE0`（p.151）、真板烧写/串口验证步骤（**未验证 ✗**）。
`check-packages` 现 **140 个包**。

### 91.5 Lead 侧独立复核

```
zl-avr-sim 45 ｜ zl-cgen-avr 97 + semantics 37 ｜ zl-cgen-xtensa 194 ｜ zl-cgen-8051 78
zl-cgen 41 ｜ zl-hir 30 ｜ zl-spec 14 ｜ zl-mir 4
xtensa_build 23 ｜ avr_build 13 ｜ mcs51_build 14
check-packages **140/65** ✓ ｜ check-assertions 101 文件 / 1711 条 / 0 弱断言 ✓ ｜ check-docs ✓
gen-stdlib --check ✓ ｜ gen-docs-site --check EXIT=0 ｜ clippy --workspace -D warnings → 0 ✓
```

### 91.6 仍未做 / 未验证 ✗

- **真板全未验证**（S3/UNO/STC8H 板、从机/示波器/信号源、串口对端都没有）；
- Xtensa：十进制只覆盖 u8/u32 **变量**（u16 变量后端不支持，只覆盖常量）、PWM 互补+死区/渐变/中断/dither、I²C 联合 tag/10 位地址/>32 B 分段、`interrupt`、`take_line`、值位置 `match`、窗口 ABI；
- AVR：`/` `%`、u32 乘、I²C `probe`/`match`、PWM、sim 的真实帧解码/校验；
- 8051：`Buf.write_u32`、真 trap（除零是 `SJMP $` 停机近似）、高阻输入、上拉、函数调用；
- 仓库级：C 后端仍未消费 ADC/PWM 配置字段；`as` 窄化语义文档-实现不一致待统一决策。

---

## 92 本轮进展（**多 agent 批次·十三**）：**AVR `/` `%`（软件长除，sim 真跑）** ＋ **C 后端消灭 ADC/PWM 配置"静默忽略"** ＋ **Xtensa PWM 互补/死区取证结论** ＋ 新示例 `print-uno` ✅（2026-11-02）

三个 teammate（`avr-adc` / `xtensa-uart-rx` / `xtensa-adc`）并行；Lead 做示例、文档与独立复核。

### 92.1 AVR **除法/取模**（teammate `avr-adc`）—— AVR 后端最后两个算术缺口

| 落点 | 内容 |
| --- | --- |
| 算法 | **restoring 移位-减长除**（AVR 无除法指令；8n 轮）：`D<<=1`（`ADD`/`ADC` 链取最高位）→ `R=(R<<1)\|C`（`ADC` 链）→ `CP/CPC` 比较 → `R≥V` 则 `SUB/SBC` 减并 `INC` 置商位；结束 `D`=商、`R`=余数。u8/u16/u32 全支持；**常量 1 特化**（`x/1=x`、`x%1=0`）；常量 2 的幂未特化（正确性一致，不增错误面）|
| 临时槽/寄存器 | `D`+`V`+`R`：u8 3 B / u16 6 B / u32 12 B；`ACC`/`OP` + 循环计数 r20（ISR 不碰）。**发现 u32 循环体超 `BRNE` ±63 字** ⇒ 回跳改 `BREQ +1` + `RJMP`（±2K 字）|
| 除零（先查规范） | `docs/03:140`/`docs/04:111`/`spec/language-semantics.md:52`：常量 0 ⇒ 编译错误、运行期 ⇒ trap；AVR 无 trap 设施 ⇒ 常量 0 `E8002`；**运行期 0 ⇒ `RJMP .` 自旋停机（trap 近似，绝不静默返回 0）**；限制（`ConstRef` 到 0 走运行期检查）已登记 |
| **sim 真跑（5 条）** | u8 8 组 / u16 10 组 / u32 9 组（0/x、x/1、x/x、最大/次大、被除数<除数、跨字节）与 Rust `/` `%` **逐字节一致**；**运行期除零 trap：停在自旋点且 `q` 哨兵未被改写** ✓ |
| 反空转 | 变异 `LDI r20,8w → 8w−1` ⇒ u16 测试**红**（商 0x807F ≠ 255），还原后绿 |
| e2e | `avr_build` +1（真构建 u16 `q=a/b; r=a%b`，自算 HEX 断言 `LDI r20,16`/`SUBI`/`BREQ`/`ADD`/`ADC`/`CP/CPC`/`SUB/SBC`/`INC`/除零 `OR`+`CPI`/`RJMP .`）|
| 证据 | `zl-cgen-avr` **99**（+2 净）＋ semantics **41**（+4）；`zl-avr-sim` 45（未改）；`avr_build` **14**（+1）|
| 未做 ✗ | 有符号/浮点/u64 仍点名；常量仅 0/1 特化；运行期除零是**停机近似**（不复位/不进异常向量）；真板未验证 ✗ |

### 92.2 C 后端 **消灭 ADC/PWM 配置"静默忽略"**（teammate `xtensa-uart-rx`）

| 落点 | 内容 |
| --- | --- |
| 芯片事实核查 | `packages/chip/*/chip.toml` 对 `resolution_bits`/`continuous`/`invert`/`complementary`/`dead_time_ns` 与 `[adc]`/`[pwm]` 段 **全部 0 命中**；驱动接口 `zl_adc_init_pin(port,bit)`、`zl_pwm_init_pin(port,bit,hz)`、`zl_pwm_write_pin(..,percent)` **只有引脚/频率/百分比**；唯一线索是 STM32 `registers.c:430` 注释的 `CCER.CCxP`（SVD 10127）但接口未暴露 |
| 实现（只点名，不假实现） | `crates/zl-cgen` 新增 **`Gen::check_periph_config()`**（发射代码前调用、**声明级**）：ADC `continuous = Some(true)`、任意 `resolution_bits`；PWM `invert = Some(true)`、`complementary = Some(true)`、`dead_time_ns`（**即使 complementary=false 也报**）⇒ 全部 `E8002` 中文点名 + 操作建议；两条/多条同时写 ⇒ 分别报 |
| **默认值零变化（证据）** | 两个真实 C 目标（bluepill/stm32f103c8t6、chip-only stm32f103cbt6）改前/改后 `--rebuild` 的 **`app.bin`/`app.hex`/`main.c` SHA-256 完全相同**；单测 `default_periph_config_keeps_generated_c_identical`（默认 vs 显式 false 生成的 C 逐字符相同）；全仓现有 `.zl` 程序 0 处使用这 5 个配置 ⇒ 不会误伤 |
| CLI 手工验证 | bluepill 夹具写全 5 条配置 ⇒ 真构建输出 **5 条 E8002** 并中止、不写产物 |
| 证据 | `zl-cgen` **45**（+4）；`dbg_print` 7、`periph_glue` 6 回归 |
| 未做 ✗ | **五条配置一条都没实现**（真支持需扩 `packages/chip/**` 驱动接口 + 逐颗取证 ⇒ 另立项）；真板未验证 ✗ |

### 92.3 Xtensa PWM **互补 + 死区：取证后判定不做**（teammate `xtensa-adc`）—— 诚实结论 + 诊断精确化

| 落点 | 内容 |
| --- | --- |
| TRM 证据链 | 穷尽搜 TRM 第 35 章（p.1308–1327）：`CHn_CONF0`（p.1319–1320）/`CHn_CONF1`（p.1320，仅渐变）/`CHn_DUTY`（p.1321）/`TIMERx_CONF`（p.1322）/INT（p.1316/p.1324）**没有任何 dead-time/延时/相位字段**；**每个 PWM 发生器只有一路 `sig_outn`**（**p.1314 §35.3.3** 原文 + Figure 35.3-1）⇒ 无硬件互补 |
| 关键发现 | **S3 的硬件死区在 MCPWM**（TRM **第 36 章 p.1327**「Configurable dead-time on rising and falling edges」），而 `Pwm` 族走 LEDC |
| 软件推导与三条否决理由 | 两通道同 timer：主 `HPOINT=0/DUTY=dN−t`、反相 `HPOINT=dN/DUTY=N−dN−t` ⇒ 波形上可构造死区；但 ① **spec 的 `complementary` 语义"需两个引脚"，而 `Pwm` 只绑一根 ⇒ 语言层无法命名反相脚**；② 零死区严格互补需窗口跨周期回绕，TRM 未写 ⇒ 不猜；③ 死区量化 1 tick（1 Hz/RES=14 时 1 tick≈61 µs ⇒ 500 ns 量化成 0）⇒ 多数场景不可表示 |
| 改动（无功能变化） | `E8002` 诊断升级为**五条证据链**（spec 原文 + docs/05 §3.2 + LEDC 逐寄存器页号 + 软件推导与否决点 + MCPWM p.1327）；`dead_time_ns` 另给 **tick 量化参考（含 ±误差）**；`PwmFacts`/模块头/SOURCE（芯片包事实表）同步精确化；单测断言诊断含 7 条证据 token；e2e 验证拒绝理由 + `complementary=false` 不误伤 |
| 证据 | `zl-cgen-xtensa` **194**；`xtensa_build` **24**（+1）；既有 CH0/多通道/invert/十进制测试全部无回归 |
| 未做 ✗ | 真互补+死区需 **MCPWM 后端（第 36 章）+ 语言层第二脚**（另立项）；LEDC 侧不再尝试；真板未验证 ✗ |

### 92.4 新示例 `examples/print-uno`（Lead）—— AVR 十进制打印 + `every` 组合

UNO 每秒在 `every 1s`（Timer0 中断）里打印 `n=<十进制 u32>`（`console.write(state.n)` → 10 的幂重复减法）并自增；
构建 **4770 B / 2385 条指令**（十进制换算内联在 ISR 里；32 KB Flash 仍够），README 写清代价、ISR 现场保护、
真板烧写/串口验证步骤（**未验证 ✗**）。`check-packages` 现 **141 个包**。

### 92.5 Lead 侧独立复核

```
zl-cgen 45 ｜ zl-cgen-avr 99 + semantics 41 ｜ zl-cgen-xtensa 194 ｜ zl-cgen-8051 78
zl-avr-sim 45 ｜ zl-hir 30 ｜ zl-spec 14 ｜ zl-mir 4
xtensa_build 24 ｜ avr_build 14 ｜ mcs51_build 14 ｜ dbg_print 7
check-packages **141/65** ✓ ｜ check-assertions 101 文件 / 1726 条 / 0 弱断言 ✓ ｜ check-docs ✓
gen-stdlib --check ✓ ｜ gen-docs-site --check EXIT=0 ｜ clippy --workspace -D warnings → 0 ✓
```

文档已同步：`docs/24`（+`examples/print-uno`）、`docs/23 §7.3`（PWM 互补/死区的 MCPWM 事实链）、
`docs/05`（ADC/PWM 配置在各后端的现状：Xtensa 消费 invert、C 后端全部点名）、`docs/22 T4`（AVR 除法 /
C 后端配置点名 / PWM 互补结论 三条）。

### 92.6 仍未做 / 未验证 ✗

- **真板全未验证**（S3/UNO/STC8H 板、从机/示波器/信号源/串口对端都没有）；
- AVR：有符号/浮点/u64、常量除数优化、**真 trap**（除零是停机近似）、PWM、I²C `probe`/`match`、sim 真实帧解码；
- C 后端：ADC/PWM 五条配置**仍未实现**（需扩芯片包驱动接口 + 逐颗取证）、真 trap；
- Xtensa：真互补+死区需 **MCPWM 后端 + 语言层第二脚**；I²C 联合 tag/10 位地址/>32 B 分段；`interrupt`；`take_line`；值位置 `match`；窗口 ABI；
- 8051：`Buf.write_u32`、真 trap、高阻输入、上拉、函数调用；
- 仓库级：`as` 窄化语义文档-实现不一致待统一决策。

### 92.7 连带修：C 后端配置点名导致**文档片段构建**失败（Lead 收口）

`tools/check-doc-snippets.py` 的 6 处片段（`docs-site/` 手写页 + `tools/check-doc-snippets.py` 的桩 +
`tools/gen-docs-site.py` 的生成片段）用 `AnalogIn(resolution_bits = 12)` 作示例，任务 37 之后在 C 后端
（bluepill 桩目标）**必然构建失败**。修法不是改后端，而是**让文档示例与当前支持面对齐**：
把手写页与生成器里的示例改成裸 `AnalogIn`（配置参数仍在 `spec/stdlib.md` 的"配置参数"表里），
并在 `docs-site/language/peripherals.md` 的配置参数段后加 **`::: warning` 后端支持面**：Xtensa 支持
`resolution_bits` 9..=12 / `invert`、`continuous` 与 `complementary`/`dead_time_ns` 点名；C 后端对 5 条配置
一律声明级 `E8002`（默认值不变）；AVR/8051 未接。重跑：`check-doc-snippets` **78 块全过**（6 处失败清零）、
`gen-docs-site --check` EXIT=0。

---

## 93 本轮进展（**多 agent 批次·十四**）：**AVR PWM（Timer1，寄存器级真跑）** ＋ **芯片包 ADC 事实 + C 后端消费** ＋ **《真板验证手册》docs/26** ＋ 新示例 `pwm-uno` ✅（2026-11-02）

三个 teammate（`avr-adc` / `chip-caps` / `xtensa-uart-rx` / `docs-reconcile` 四条线轮转）＋ Lead 做示例/文档/复核。

### 93.1 AVR **PWM**（teammate `avr-adc`）—— AVR 后端最后一个外设缺口

| 落点 | 内容 |
| --- | --- |
| 手册事实（pypdf 实抽） | PB1=OC1A、PB2=OC1B（**p.3 Figure 1-1**）；Timer1 16 位、Fast PWM **WGM13:0=14（TOP=ICR1）**（**Table 15-5 p.109**）；非反相 = BOTTOM 置位/比较清零、反相相反（**§15.9.3 p.101**）；**`f=F_CPU/(N·(1+TOP))`**（p.102）；CS 分频表（**Table 15-6 p.110**）；16 位寄存器**高字节先**（§15.3 p.91-93）；`OCR=TOP` 是特例（**Table 15-3 注 1 p.108**）；寄存器数据地址（**p.278**）|
| hz→(N,TOP) | `TOP+1 = round(F_CPU/(N·hz))`，N 从 1 起取第一个 `TOP+1 ∈ 2..=65536`；装不下 ⇒ `E8002` 报可表达范围（不夹取）。实测 1 kHz@16 MHz ⇒ TOP=15999/N=1 |
| percent→OCR | 非反相 `high=round(p·(TOP+1)/100)`、`OCR=high−1`；**0/100 端点用 COM 断开 + GPIO 电平**（避开 OCR=0/TOP 歧义）；**运行期 p** 走"重复加法乘 + 复用 task-38 的软件长除"真算；`p>100` ⇒ `RJMP .` 自旋停机（trap 近似，不夹取）；`invert` 用反相 COM（`OCR=TOP−high`）|
| 冲突/点名 | **Timer0 PWM 脚（PD6/PD5）点名**（8 位 + Timer0 已给 `every` 的节拍源）；Timer2 脚点名；同一 Timer1 两通道**必须同频**否则点名；`complementary`/`dead_time_ns` 点名；`every`(Timer0) 与 Timer1 PWM **可共存** |
| **寄存器级真跑（4 条）** | `Pwm(hz=1000) on pb1 + set(25)` ⇒ **`TCCR1A=0x82`、`TCCR1B=0x19`、`ICR1=15999`、`OCR1A=3999`、DDRB.PB1=1、PORTB.PB1=0`**；运行期 40% ⇒ `OCR1A=6399`（真走长除）；端点 0/100/101（101 停机、COM 未打开）；反相通道 B 25% ⇒ `TCCR1A=0x32`、`OCR1B=11999` |
| 构建级 e2e | `avr_build` +1：自算 HEX 断言单条 JMP 向量、`TCCR1B←0`/`TCCR1A←0x02`/`ICR1H←0x3E` 在 `ICR1L←0x7F` 前、`TCCR1B←0x19`、`OCR1AH←0x0F` 在 `OCR1AL←0x9F` 前、`TCCR1A` 读-改-写、`SBI DDRB,1`、`CBI PORTB,1` |
| 重构 | 长除核心抽成 `Cg::emit_udivmod` 供除法与 PWM 运行期换算复用（除法 4 条真跑仍绿）|
| 芯片包 | PB1/PB2 补 `Pwm` 能力（p.3）、`[avr.reg]` 补 Timer1 全部数据地址（p.278）、`SOURCE §10` |
| 证据 | `zl-cgen-avr` **106**（+7）＋ semantics **45**（+4）；`avr_build` **15**（+1）|
| 未做 ✗ | **sim 未建模 Timer1 计数/OC 输出 ⇒ 无"25%⇒高电平 25% 周期"的时序真跑**（如实登记）；Timer0/Timer2 PWM、`set_raw`/`enable`/`disable`（spec pending）、互补/死区、真板 ✗ |

### 93.2 芯片包 **ADC 事实**（teammate `chip-caps`）

6 个有 `zl_adc_*` 驱动的 C 后端包新增 `chip.toml` 的 **`[adc]` 段** + `SOURCE`「## ADC 事实（2026-11-02）」：

| 包 | 位数 | 对齐 | 连续 | max_clock | 出处 |
| --- | --- | --- | --- | --- | --- |
| rp2040 / rp2350 | 12 | right | true | 48 MHz | pico-sdk `adc.h` 行号 + 数据手册 §4.9/§12.4 + Table 205 p.183 |
| esp32c3 | 12 | right | true | — | IDF `soc_caps.h` 行号 + SVD 行号 |
| ch32v003 | 10 | **缺出处跳过** | true | — | 参考手册第 9 章 p.71–77 + SVD `CTLR2.CONT` |
| stm32f103c8t6/cbt6 | **缺出处跳过** | **缺出处跳过** | true | — | SVD `ADC_CR2.CONT`（vendor 只有 SVD、无数据手册页号）|

约定：**缺键 = 未取证**（消费方必须点名）；`full_scale` 不写（=2^bits−1 可导出）。按协调**跳过 atmega328p/esp32s3**（自研后端）。
43 条引用行号逐行回读核对；`zl svd --check` 证明 `[adc]` 能被生成器原样保留；9 个"有 Adc 能力但无驱动"的包未写（报告里给了 SVD `RES` 枚举线索）。证据：`zl-pkg` 54、`chip_packages` 2、check-packages 142。

### 93.3 C 后端 **消费 ADC 事实**（teammate `xtensa-uart-rx`）—— 含唯一写范围外改动（Lead 批准）

| 落点 | 内容 |
| --- | --- |
| 链路 | `zl-pkg` 新增 `ChipAdc`/`AdcRawAlign`/`Chip.adc`（缺段/缺键 ⇒ None、类型/取值写错 ⇒ 报错、未知键忽略）→ `zl-cgen` 新增 `AdcFacts` + `Options.chip_adc` → **`crates/zl/src/main.rs` 仅一处 `Options` literal 映射**（本任务唯一范围外改动，已跑 `cargo build -p zl` + clippy bin）|
| 校验语义（**校验-only**） | `resolution_bits == 硬件位数` ⇒ **合法**（产物与不写逐字节相同）；`≠` ⇒ `E8002`（事实值 + 出处 + n<hw 给"右移 hw−n 位"建议 + 重申 C 后端不假装配置分辨率）；无 `[adc]` 段/缺键 ⇒ 点名；`continuous=true` ⇒ **"芯片硬件支持（出处）+ C 驱动接口未暴露（`zl_adc_*` 只单次轮询）"**；事实 false ⇒ 不支持；缺键 ⇒ 无事实 |
| **默认值零变化（实测）** | bluepill/stm32f103cbt6 两目标改后 `app.bin`/`app.hex`/`main.c` 哈希与 §92.2 基线**逐一相同**；rp2040 写 `resolution_bits=12` vs 不写 ⇒ 产物**完全相同**；单测"默认 vs 写对位数"生成的 C 逐字符相同 |
| 证据 | `zl-cgen` **49**（+4）、`zl-pkg` **56**（+2）；CLI 逐芯片真构建（rp2040/rp2350/esp32c3/ch32v003/stm32f103 × 对/错/缺三种）|
| 未做 ✗ | `N<hw` 真右移配置、`continuous` 真实现（均需扩驱动接口 + 逐颗取证）、`max_clock_hz` 已解析未消费；真板 ✗ |

### 93.4 **《真板验证手册》`docs/26`**（teammate `docs-reconcile`）＋ Lead 定稿

- **6 块板逐板六件套**（UNO / ESP32-S3 / STC8H8K64U / bluepill / RP2040 / CH32V003）：接线→烧写命令→预期现象→
  对应示例/测试→**验收判据（含边界）**→已知假设；另 6 组"有历史证据/未上板"的板。
- **B1–B12 边界判据表**（PWM 0/100%、ADC 0/满量程、波特率 ≤2%、256 字节不丢、CRLF、十进制位数、除零、I²C NACK…）、
  **A1–A12 已知假设表**、**回填 `docs/19` 规则（行永不删除 + 证据三件套）**、**§10 失败/阻塞跟踪模板**。
- 编号定稿：**`docs/26` = 真板验证手册、`docs/27` = 烧写指南**（原 26 顺延、引用/站点侧边栏全同步）；
  证据图片路径定 `assets/board-evidence/<板>/<YYYY-MM-DD>-<项目>.png`。
- 门禁：check-docs 31 份/486 表/420 围栏/232 链接、gen-docs-site --check EXIT=0、doc-status 76 页、doc-snippets 79 块、shared-facts ✓。

### 93.5 新示例 `examples/pwm-uno`（Lead）

UNO 呼吸灯：PB1（OC1A）1 kHz PWM，`every 20ms` 占空比 ±5% 在 0↔100 呼吸（**运行期 `set(state.level)`**
走软件长除真算），0/100 端点用 COM 断开 + GPIO 电平；构建 **870 B / 435 条指令**。README 写清 Timer1 页号、
`s = round(p·(TOP+1)/100)−1` 推演、寄存器级真跑证据与"**sim 未建模 Timer1 ⇒ 无波形时序真跑**"的边界。
`check-packages` 现 **142 个包**。

### 93.6 Lead 侧独立复核

```
zl-cgen 49 ｜ zl-cgen-avr 106 + semantics 45 ｜ zl-cgen-xtensa 194 ｜ zl-cgen-8051 78
zl-avr-sim 45 ｜ zl-pkg 56 ｜ zl-hir 30 ｜ zl-spec 14 ｜ zl-mir 4
avr_build 15 ｜ xtensa_build 24 ｜ mcs51_build 14 ｜ dbg_print 7
check-packages **142/65** ✓ ｜ check-assertions 101 文件 / 1734 条 / 0 弱断言 ✓ ｜ check-docs ✓
gen-stdlib --check ✓ ｜ gen-docs-site --check EXIT=0 ｜ 金标准①② 逐字节 ✅
clippy --workspace -D warnings → 0 ✓
```

文档已同步：`docs/24`（+`examples/pwm-uno`）、`docs/26`（UNO PWM 实验节）、`docs/17`（AVR PWM 行 + HAL 矩阵）、
`docs/19 §8`（AVR PWM / C ADC 事实两行 + 计数归一）、`docs/22 T4`（AVR PWM / C ADC 事实 / docs26 / 手册四条）、
`docs/14` 决策 6（互补 PWM / MCPWM 语言层缺口，需拍板 B 新族 vs C 第二脚）。

### 93.7 仍未做 / 未验证 ✗

- **真板全未验证**（手册已就绪，等设备）；
- AVR：Timer0/Timer2 PWM、`set_raw`/`hz`/`enable`/`disable`、**sim 的 Timer1 时序模型**、有符号/浮点除法、真 trap；
- C 后端：`N<hw` 右移真配置、`continuous` 真实现、PWM 极性/互补/死区（需扩芯片包驱动接口 + 逐颗取证）、真 trap；
- Xtensa：互补+死区需 **MCPWM 后端 + 语言层第二脚**（决策 6 待拍板）；I²C 联合 tag/10 位地址/>32 B 分段；`interrupt`；`take_line`；值位置 `match`；窗口 ABI；
- 8051：`Buf.write_u32`、真 trap、高阻输入、上拉、函数调用；
- 仓库级：`as` 窄化语义文档-实现不一致待统一决策。

---

## 94 方向调整 + 本轮进展（**批次·十五**）：**实用第一、功能不追求最小** —— `zl new` 上手命令 ＋ bind/Fake 真相核对（14 条 e2e）＋ AVR PWM 三定时器六脚 ＋ C 侧 ADC `_ex` 真功能 ✅（2026-11-02）

### 94.0 用户目标更新（本轮起生效）

> **实用为第一：目标好用、功能不能少、只允许多功能（不追求最小可用）。**

据此调整排期：不再以"点名/最小闭环"为主要交付，而是**补真功能、补易用性**；未验证项仍然如实标 ✗。

### 94.1 `bind`/`step` **真相核对**（teammate `xtensa-uart-rx`）—— 纠正了长期过期认知

调研发现（**代码 + 实跑证据**）：`bind`/`step` **早已实现**，`FakeGpio`/`FakeAnalog`/`FakeUart`/**`FakeI2c`/`FakeSpi`** + `step(dt)` 全链路（语法→HIR 族校验→MIR→cgen→宿主 `zl_rt_host.c`），`zl test` 真跑可用；真机档不编替身代码。
交付：**`crates/zl/tests/fake_devices.rs` 14 条 e2e**（I²C 事务轨迹逐字节、SPI MOSI/MISO/short、Analog、step 假时钟、未 bind 的 E2001 + bind 提示、test 外 E2005、错误族 E3001、词法作用域、真机排除、断言失败非零退出、跨包/FakeCan 现状钉住）＋ HIR 诊断改进（未 bind 时 note 直接教 `bind led = FakeGpio()`）。

**真实剩余缺口（已登记）**：① **跨包 `bind board.led1 = …`** 解析期 `E1000`（需语法支持路径名，见 §94.7 任务）；② **`FakeCan` 不可达**因为语言层没有 `Can` 种类（`E9208`）；③ `test` 块读 `state.x` 报"跨模块引用"（误报，真因把类型名当命名空间；`docs/15 §S7` 已纠正）；④ `FakeGpio` 1-Wire 假从机实现存在但缺驱动组合的 e2e。
证据：`zl-hir` 32、`zl-mir` 14、`zl-cgen` 49、`fake_devices` **14**、`test_runner` 4、`periph_glue` 6、check-assertions 1769（当时）。

### 94.2 AVR **PWM 补全**（teammate `avr-adc`）

| 落点 | 内容 |
| --- | --- |
| 定时器/脚 | **6 个硬件 PWM 脚**：Timer1（PB1=OC1A/PB2=OC1B，16 位，WGM13:0=14/TOP=ICR1，p.102/Table 15-5 p.109）、**Timer0（PD6=OC0A/PD5=OC0B，8 位，WGM=3/TOP=0xFF，§14.9.3 p.80、Table 14-8 p.86、预分频 Table 14-9 p.87）**、**Timer2（PB3=OC2A/PD3=OC2B，8 位，§17.7.3 p.122、Table 17-8 p.130、预分频 Table 17-9 p.131）** |
| hz→预分频（8 位） | TOP 固定 0xFF ⇒ `f=F_CPU/(N·256)`，按**相对误差最小**选 N（16 MHz 可达 62.5 kHz..61 Hz），超出 ⇒ E8002 提示"更低频用 Timer1（16 位）" |
| **与 `every` 的真实资源仲裁** | `program.tasks` 非空（有 `every`）⇒ Timer0 的 PWM 脚一律 E8002 点名（提示 Timer1/Timer2 或去掉 every）；**无 `every` ⇒ Timer0 PWM 放开**；三颗定时器可同程序共存；同定时器多通道必须同频 |
| spec pending | `set_raw`/`hz`/`enable`/`disable` 在 `spec/stdlib.json` 仍 `pending` ⇒ **不实现、逐个点名**（等规范定语义）|
| 证据 | 单测 +5、**寄存器级真跑 +5**（Timer2 常量 25% ⇒ `TCCR2A=0x83`/`TCCR2B=0x01`/`OCR2A=63`；运行期 50% ⇒ 127；端点 0/100/101；通道 B 反相 ⇒ `TCCR2A=0x33`/`OCR2B=191`；Timer0 无 every ⇒ `TCCR0A=0x83`/`OCR0A=63`）、`avr_build` +1（Timer2 真构建自算 HEX）。`zl-cgen-avr` **111** + semantics **50**、`avr_build` **16** |
| 未做 ✗ | 波形时序真跑（sim 不建模定时器计数/OC）、`set_raw/hz/enable/disable`（spec pending）、Timer2 异步模式、互补/死区、真板 ✗ |

### 94.3 **C 侧 ADC 真功能**（teammate `chip-caps`）—— 从"校验-only"到真支持

| 落点 | 内容 |
| --- | --- |
| 接口（`crates/zl-rt/runtime/zl_rt.h`） | 新增 **`zl_adc_init_pin_ex(port,bit,resolution_bits,continuous)`** / **`zl_adc_read_pin_ex(port,bit,resolution_bits)`**；**老函数逐字保留**（默认路径零变化）；**不存静态状态**（芯片 `.bss` 必须为 0，CH32V003 仅 2KB SRAM）⇒ 连续模式从硬件寄存器读回、分辨率由调用方传 N |
| 芯片实现（有出处） | **stm32f103c8t6/cbt6**（`CR2.CONT` SVD:12962-12965 + SWSTART；N<12 右移）、**rp2040/rp2350**（`CS.START_MANY` pico-sdk `adc.h:75-82`；右移）、**ch32v003**（`CTLR2.CONT` SVD:6992-6995；N<10 右移）；**esp32c3** 分辨率已实现、连续 ⇒ `zl_panic` 点名（DMA/时序未取证）|
| 事实 | 6 包 `[adc]` 加 `resolution_programmable`/`resolution_driver`/`continuous_driver`；**7 颗 STM32**（F401/F411/F407/G070/G431/G474/H743）只写**硬件事实**（RES 枚举/ALIGN/CONT + SVD 行号；H743 是 16 位）**不写驱动**（F4 `EXTSEL=1110` 在 SVD 枚举缺失、G0/G4/H7 缺校准/ADCCLK 页号）|
| 验证（无板） | **4 套宿主夹具真跑 `registers.c`**（`hal_stm32f103` 6/123 断言、`hal_rp` 7/136、`hal_ch32v003` 7/171、`hal_esp32c3` 8/146）：`_ex(10)` 读回 `0xABC>>2`、`_ex(0,1)` 置 CONT/START_MANY/CTLR2.CONT、连续两次读最新值、切回单次清位、越界/不支持 panic；交叉编译/链接 + `chip_packages` 真产物全绿 |
| 现状边界 | **cgen 还没接**（下一任务）⇒ 语言层现在写 `Adc(resolution_bits=…)` 仍 `E8002`；`zl-rt`/芯片包级已可用 |
| 未做 ✗ | cgen 接线（task-49）、7 颗 STM32 驱动（缺手册页号）、C3 连续、真板 ✗ |

### 94.4 **`zl new` 上手命令**（Lead，实用向）

- `zl new <目录> [--name <命名空间/名字>]`：生成 `zl.toml`＋`src/main.zl`＋**`README.md`**（默认包名 `demo/<目录名>`，目录名归一化），打印**下一步**（`zl build … --run`、`zl test`、上真机步骤）；`zl pkg init --kind app` 也生成 README。实测：`zl new blink` → 骨架合规 ✓ → `zl build src/main.zl --run` 直接跑。
- 旧用法不回归；`docs/07` 命令表、`docs/24` 快速开始、`docs/26 §3.0` 已同步（docs 侧由 `docs-reconcile` 写入并实跑取证）。

### 94.5 文档口径转向（teammate `docs-reconcile`）

- `docs/14` 决策 6 **定稿 B 路线**（新增独立 `PwmPair`/`Motor` 族，而非给 `Pwm` 加第二脚）；`docs/22` 新增 **§0「实用优先、功能不追求最小」** 缺口优先级清单（① bind/跨包 bind；② C 后端 ADC/PWM 真配置；③ 自研后端外设访问/驱动封装；④ 真机验证；⑤ AVR/8051 外设补全），每条写"用户现在碰到什么/做完能做什么"。
- 过期条目按代码改准：bind/step「未实现」→「已实现 + 3 条真缺口」；FakeI2c/FakeSpi「未达成」→「已达成（14 条 e2e）」；`spec/stdlib.md` 的 FakeCan「E8002」→「**E9208**（无 Can 种类）」。

### 94.6 Lead 侧独立复核（截至 §94.4）

```
zl-hir 32 ｜ zl-mir 14 ｜ zl-cgen 49 ｜ zl-cgen-avr 111 + semantics 50 ｜ zl-avr-sim 45
zl-pkg 56 ｜ zl-rt 10 ｜ fake_devices 14 ｜ avr_build 16 ｜ chip_packages 2
check-packages **142/65** ✓ ｜ check-assertions 102 文件 / 1776 条 ✓ ｜ check-docs ✓
gen-docs-site --check EXIT=0 ｜ clippy --workspace -D warnings → **0** ✓
```

文档已同步：`docs/07`（`zl new`）、`docs/14`（决策 5/6）、`docs/15 §T2`、`docs/17`（AVR 6 脚/ADC 芯片行）、`docs/19 §8`（计数 111/50/16、C ADC 行）、`docs/22`（§0 优先级 + T4 ㊾/㊿）、`docs/24`、`docs/26`（§2.1 无板验证、§3.0 上手、UNO-PWM 六脚）、`docs/05 §3.2`、`spec/stdlib.md`（FakeCan 错误码）。

### 94.7 正在做（本轮后续，见 §95）

- `task-49`：**C 后端消费 ADC `_ex`**（写配置真生效、不写逐字节不变）；
- `task-50`：**跨包 `bind board.led1 = FakeGpio()`**（语法+HIR+MIR+cgen）。

---

## 95 批次·十五收尾：**C 后端 ADC 配置真生效** ＋ **跨包 bind 打通**（`bind board.led1 = FakeGpio()`）✅（2026-11-02）

### 95.1 C 后端消费 ADC 真配置（teammate `chip-caps`，task-49）

| 落点 | 内容 |
| --- | --- |
| 事实键贯通 | `zl-pkg::ChipAdc` +`resolution_programmable`/`resolution_driver`/`continuous_driver`（缺键=未取证）；`zl-cgen::AdcFacts` 同步；`crates/zl/src/main.rs` **仅 Options literal +6 行映射** |
| 两条生成路径 | **不写配置（含显式 `continuous=false`）⇒ 产物逐字节不变**（bluepill/F103、stm32f103cbt6、rp2040 三目标 **5 件产物哈希全 SAME**）；**写了配置 ⇒ 全部 ADC 句柄统一 `zl_adc_init_pin_ex(port,bit,N,cont)` + `zl_adc_read_pin_ex(port,bit,N)`**，每句柄 N/连续标志进 `zl_adc_res[]`/`zl_adc_cont[]`（句柄序表，解决运行期句柄查表问题）|
| 点名语义 | 驱动未实现 ⇒ `E8002` 区分"硬件支持但驱动没实现"与"硬件不支持"；`N > 硬件位数` 或 `N>255` ⇒ 点名；无 `[adc]` 段/缺键 ⇒ "未取证"点名 |
| F103 取舍（Lead 决定已落地） | `resolution_driver=true` 但 `resolution_bits` 缺 ⇒ **允许用户写任意 N**（编译期不猜 hw，运行期驱动 `N>12 ⇒ zl_panic` 兜底）|
| 逐芯片 | F103C8T6/CBT6、RP2040、RP2350、CH32V003 **分辨率+连续真生效**；ESP32C3 分辨率生效、连续点名；7 颗 STM32（F401/F407/F411/G070/G431/G474/H743）点名"驱动未实现"（有硬件事实值 12/16）|
| 证据 | 新 `crates/zl/tests/adc_config.rs` **7 条 e2e** 真构建/链接；4 套 `hal_*` 宿主夹具（6/7/7/8）真跑 `registers.c`；`zl-cgen` **51**、`zl-pkg` **56** |
| 顺带修 | `zl-cgen` 里 4 处重复 `#[test]`（测试配置此前编不过；真实测试数 51）|

### 95.2 **跨包 bind**（teammate `xtensa-uart-rx`，task-50）—— 用户能在宿主上测板级外设了

| 落点 | 内容 |
| --- | --- |
| 规范核对 | `spec/stdlib.md §1` 只写 `bind name = expr`，**没禁止路径**；§1.1 的"已知限制：只接受本模块裸名"与代码不符（实际解析期 `E1000`）⇒ 本任务支持两段路径，该限制解除 |
| 链路 | ① **syntax**：单名保持裸 `Ident`（旧 CST/HIR/MIR 零回归），有 `.` 时走既有 `path()`；② **HIR**：新增 `Analysis.cross_binds`（记录 `别名.外设 → 种类`），bind 按路径解析导入包 `Export::Periph`，族校验/作用域不变，方法解析新增 3 段路径分支（bind 覆盖优先）；③ **MIR**：句柄 = 导入包 C 前缀 + 外设名（如 `zhul_bluepill__led1`），`ensure_fake_periph()` 合成 `pin: None` 的替身专用 periph，方法调用 → `Expr::Periph { fake }`；④ **cgen 零改动**（复用既有 fake 链路）|
| **真跑** | `zl test` ⇒ `[1/1] 跨包 FakeGpio：写/切换/最后值` → `全部 1 个测试通过`；生成 C 可见 `zl_fake_gpio(ZL_PERIPH_zhul_bluepill__led1)` 与 `writes()==3` 断言；跨包 `FakeUart(rx=…)`（`bytes()/frames()/read()/served()`）与 `FakeAnalog(series=…)` 同样真跑通过 |
| 误用点名 | 族错 ⇒ `E3001`（note 写 `board.led1` 是 `Gpio.Output`）；包里没这个 periph ⇒ `E2001`；三段路径 ⇒ `E2001`；test 外 ⇒ `E2005`；无 bind 直接驱动跨包外设 ⇒ `E8002` 点名（生产写法是 `periph x: … on board.led1`）|
| 不回归 | 单名 bind（`examples/test-double` 5/5）、`dbg_print` 7、`test_runner` 4、`periph_glue` 6 全绿；真机档 `zl_fake_`/`__zl_test_` **0 处** |
| 证据 | `zl-syntax` **25**、`zl-hir` **33**、`zl-mir` **14**、`zl-cgen` **51**、`fake_devices` **18**（14→18，+跨包用例）|
| 已知代价（如实） | 跨包 bind 会为替身合成一个 `pin: None` 的 periph ⇒ 用该语法的**真机固件**多一个枚举常量 + `{0xFF,0xFF}` 引脚占位行（初始化按 `port != 0xFF` 跳过，无 fake 代码、不影响运行；既有程序产物不变）；彻底零痕迹需 MIR `fake_only` 标记（会破坏 avr/8051/xtensa 测试字面量，留下一轮）|

### 95.3 全门禁复核（本轮最终）

```
cargo build --workspace ✓
zl-syntax 25 ｜ zl-hir 33 ｜ zl-mir 14 ｜ zl-cgen 51 ｜ zl-pkg 56
adc_config 7 ｜ fake_devices 18 ｜ host_e2e 31 ｜ zl-cgen-avr 111 + semantics 50 ｜ avr_build 16
check-packages **142/65** ✓ ｜ check-assertions 103 文件 / 1808 条 / 0 弱断言 ✓
check-docs ✓ ｜ gen-docs-site --check ✓ ｜ gen-stdlib --check ✓
clippy --workspace -D warnings → **0** ✓
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② 入库基线 cmp ✅
```

### 95.4 仍未做 / 下一步（按"实用 + 功能不能少"排序）

1. **跨包外设的生产代码直接驱动**（`board.led1.high()` 不在 test 里）仍 `E8002`——需 MIR 合成带 pin 的真 periph（HIR 导出表已有 `pin/active_low/open_drain`，可行）；
2. **C 后端 PWM 配置真实现**（invert/complementary/dead_time 仍点名；需扩 `zl_pwm_*` 驱动接口 + 逐颗取证）；
3. **7 颗 STM32 的 ADC 驱动**（F4 缺 `EXTSEL=1110` 枚举证据、G0/G4/H7 缺校准/ADCCLK 手册页号）；
4. **MCPWM 后端 + `PwmPair`/`Motor` 新族**（互补 PWM/死区，决策 6 已定 B 路线）；
5. 1-Wire/DHT 假从机的端到端驱动测试（实现已有）；
6. `FakeCan` 需先有 `Can` 语言种类；spec/docs 里 `bind 只收裸名`/`bind 未实现` 的过期表述待文档任务订正；
7. 真板验证（docs/26 手册已就绪，缺设备）。

---

## 96 仓库/项目**改名收口**（`zhulong` → `zhul`、`zhulong-simulation` → `zhul-simulation`）＋ 批次·十六落地 ✅（2026-11-02/03）

### 96.1 改名结果（本轮由另一个并行 agent 主导、Lead 收口并验证）

| 对象 | 旧 | 新 | 状态 |
| --- | --- | --- | --- |
| 主仓库目录 | `InteElectron/zhulong` | **`InteElectron/zhul`** | ✅ 已改；工作区里曾出现的 `zhulong` 软链在改名收口时移除（现在只有 `zhul`）|
| 仿真器项目 | `zhulong-simulation` | **`zhul-simulation`** | ✅ 目录已改；`README.md` 标题 = `zhul-simulation（Youzhu）`（正文里的「zhul（Zhulong）生态」是父项目名，保留）|
| 目标包命名空间 | `zhulong/<target>` | **`zhul/<target>`** | ✅ `packages/target/zhul/*/{target.toml, zl.toml}` 的 `name` 全部 `zhul/...`；`crates/**`、`packages/**`、`tools/**`、`spec/**` 里的 target 引用同步 |
| 包**目录** | `packages/**/zhulong/`（迁移中的混态） | **`packages/**/zhul/`**（目录）与 `zhul/...`（包名）一致 | ✅ `board/driver/probe/protocol/target` 五个命名空间目录均为 `zhul/` |

**收口时修掉的连带问题**（都是"改名只做一半"造成，非功能 bug）：
- `crates/zl-pkg/src/builtin.rs` 的 `include_str!` 路径与 `packages/probe/` 实际目录不一致 ⇒ 改回真实目录名；
- `crates/zl-pkg/src/target.rs` 的 13 处 `include_str!` 与 `packages/target/` 实际目录不一致 ⇒ 同上；
- `packages/target/*/*/target.toml` 的 `[target] name` 与 `zl.toml` 的 `[package] name` 不一致（一半 `zhulong/`）⇒ 统一 `zhul/`；
- `crates/zl-pkg/src/standard.rs` 的 `OFFICIAL_PACKAGES` 白名单、`spec/community-packages.json` 的 `target_package`、`tools/import-cmsis-svd.py` 的 cpu→target 映射统一到 `zhul/`；
- `crates/zl/tests/pwm_invert.rs` 里改名后变成 no-op 的 `replacen("zhul/","zhul/")` ⇒ 改为 `strip_prefix`（clippy `no_effect_replace` 0 warning）。

### 96.2 批次·十六（原 task-52/53/54，三个并行 agent 完成；因改名中断由 Lead 收口验证）

| 任务 | 交付 | 证据（改名收口后复跑）|
| --- | --- | --- |
| **task-52 跨包外设生产驱动** | `board.led1.high()` 在**非 test 代码**可用：MIR 按 HIR 导出表（`Export::Periph { kind, pin, active_low, open_drain }`）合成**带 pin 的真 periph**；bind 替身路径仍优先（test 内）；不 bind/不用 ⇒ 不合成 | `cargo test -p zl --test cross_periph` **7 passed**；`zl-hir` 34、`zl-mir` 15、`zl-cgen` 54；既有程序产物逐字节不变 |
| **task-53 C 侧 PWM `invert` 真实现** | `zl-rt` 新增 `zl_pwm_init_pin_ex(port,bit,hz,invert)`（老函数逐字保留、默认路径不变、无 `.bss` 静态状态）；逐颗芯片极性位实现（STM32 `CCER.CCxP` 等，SVD/手册行号在 SOURCE）；`[pwm]` 事实段（`invert_driver`）；cgen 写了 invert 就生成 `_ex`，未实现驱动 ⇒ E8002 点名，`complementary`/`dead_time_ns` 仍点名 | `cargo test -p zl --test pwm_invert` **6 passed**；3 套 `hal_*` 夹具（6/7/8，逐寄存器断言 CCxP 置/清）；三目标不写 invert 的产物 **main.c/elf/bin/hex 全 SAME**；`zl-cgen` 54、`zl-pkg` 58 |
| **task-54 宿主真跑传感器驱动** | 新增 `crates/zl/tests/fake_sensor.rs`：内联 1-Wire DS18B20 驱动（复位/存在/写读字节/`0xCC 0x44`/`0xCC 0xBE` 9 字节 + CRC）＋ DHT11 40 位帧解码 ＋ 失败路径（无器件/坏校验和）＋ 真实驱动包（`maxim/ds18b20`、`aosong/dht`）接假器件的 e2e；`zl_rt_host.c` 的假 1-Wire 位上限 **64→128**（够读 9 字节=72 位，顺带修 rc 级限制）| `cargo test -p zl --test fake_sensor` **4 passed**（含真跑 `zl test` 的多个 test 块）；协议事实引用仓库内 `packages/driver/{maxim/ds18b20,aosong/dht}` 的手册原件（温度格式/CRC/帧格式页号见各自 SOURCE）；真板未验证 ✗ |

### 96.3 改名收口后的全门禁复核（Lead 实跑）

```
cargo build --workspace ✓ ｜ cargo clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-hir 34 ｜ zl-mir 15 ｜ zl-cgen 54 ｜ zl-pkg 58 ｜ zl-rt 10
zl-cgen-avr 111 + semantics 50 ｜ zl-cgen-xtensa 194 ｜ zl-cgen-8051 78 ｜ zl-avr-sim 45
fake_devices 18 ｜ cross_periph 7 ｜ pwm_invert 6 ｜ adc_config 7 ｜ fake_sensor 4
check-packages **142/65** ✓ ｜ check-assertions 106 文件 / 1888 条 / 0 弱断言 ✓
check-docs ✓ ｜ gen-docs-site --check EXIT=0 ｜ gen-stdlib --check ✓
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 96.4 仍未做 / 未验证 ✗

- **真板全未验证**（S3/UNO/STC8H 板、示波器、传感器/从机都没有）；本轮全部是宿主真跑/寄存器级/构建级证据；
- C 后端 `complementary`/`dead_time_ns`（需两路+死区，决策 6 定 B 路线：新 `PwmPair`/`Motor` 族 + MCPWM 后端）；
- 7 颗 STM32 的 ADC 驱动（有 `[adc]` 事实、缺手册页号证据，仍点名）；
- `FakeCan`（语言层需先有 `Can` 种类）；1-Wire/DHT 假从机已有 e2e（task-54），但**真板传感器**没有；
- 自研后端外设访问/驱动封装、8051 外设补全、AVR/8051 的 sim 时序模型（Timer1 PWM 等仍无波形真跑）；
- 仓库/文档里可能仍有 `zhulong` 历史字样（品牌名「zhul Zhulong」在中文文档中是**正确**的，只有**路径/包名/目录**才要求 `zhul`）——下一轮文档任务按此边界扫一遍。

---

## 97 批次·十七：**新 `PwmPair` 族 + Xtensa MCPWM（互补 PWM/硬件死区）** ＋ **7 颗 STM32 的 ADC 驱动** ＋ 示例/文档 ✅（2026-11-03）

### 97.1 新 `PwmPair` 族 + MCPWM0（teammate `xtensa-adc`，task-56）—— 决策 6 的 B 路线落地第一版

| 落点 | 内容 |
| --- | --- |
| **语法（零 zl-syntax 改动）** | `periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 { pin_b = chip.gpio5 }`：`on` = PWMxA 主输出、体内固定名 **`pin_b`** = PWMxB 互补输出（用的是 periph 体内**本来就有**的 `名字 = 路径` 设置语法）；`on (a, b)` 元组写法**不支持**（需改 syntax，已登记）|
| spec | 新族 `PwmPair`（`pins: 2` 新字段、config `hz`+`dead_time_ns` 必填、method `set(percent)`、`set_raw/hz/enable/disable` pending）；`tools/gen-stdlib.py` 生成 `StdKind.pins`（缺省 1、只允许 1/2）；`spec/stdlib.md` 加双引脚小节 |
| HIR/MIR | HIR 按 `pins` 判定双引脚种类：`on` 主脚 + `pin_b` 第二脚，**能力 E9010 / 重复占用 E9011**；`Analysis::pair_pins` 承载；MIR 用 **`Program::periph_pin_b`**（不往 `Periph` 加字段，避免破坏 avr/8051 的 17 处手搭 struct literal）|
| **Xtensa MCPWM0** | 时钟/复位（`SYSTEM_PWM0_CLK_EN/RST` bit18，p.831/p.833）→ `MCPWM_CLK(_CFG)`（`PWM_clk = 6.25 ns×(PRESCALE+1)`，p.1364）→ **`UPDATE_CFG` 影子总开关（p.1405）** → `TIMER0_CFG0/1`（`PRESCALE`/`PERIOD`/`START`/`MOD`，p.1364/1365；`fPWM = PT0_clk/(PERIOD+1)`，p.1333）→ `OPERATOR_TIMERSEL`(p.1373) → `GEN0_*`（`TSTMP_B` p.1375 / Figure 36.3-15 p.1344、A/B 动作 p.1377/1378、`FORCE` p.1376）→ **死区 `DT0_CFG`(p.1379，AHC Table 36.3-6 p.1352) + `DT0_RED/FED_CFG`(16 位 tick，p.1355/1379/1380，量化 6.25 ns/tick)** → **GPIO 矩阵信号 160/161（p.489）**、`GPIO_FUNCx_OUT_SEL_CFG`(p.508)、IO_MUX(p.514) |
| 语义 | `set(percent)` = **主输出高电平占比**；互补 = 反相扣死区；中间档 `TSTMP_B = round(p·N/100)+RED`（**TEZ 影子更新、无毛刺**）；0/100% 用 `GEN0_FORCE` 恒定电平；「占空比+2×死区」超周期 ⇒ 编译期 `E8002` / 运行期停机（**不夹取**）；`p>100` ⇒ a2=5、分辨率不足 ⇒ a2=7；频率可表示约 **9.54 Hz..80 MHz**；死区量化 6.25 ns/tick（500 ns=80 tick，<3.125 ns ⇒ 点名不静默变 0）|
| 其它后端 | C 后端对新族**声明级 E8002 点名**（模板永不发出，登记为例外）；AVR/8051 未改（本来就无此族）；`Pwm` 族的 `complementary`/`dead_time_ns` **仍点名**（本任务不动 `Pwm`）|
| 证据 | `zl-cgen-xtensa` **199**（+5：facts/初始化 **22 条写序列逐寄存器**/set 常量/运行期 trap/误用）、`zl-hir` **35**（+1 双引脚）、`zl-mir` 15、`zl-cgen` 54、`zl-spec` 4；e2e `xtensa_build` **25**（+1：真构建断言 15 个 MCPWM 偏移/两脚矩阵/MOVI 160/161 + 5 失败用例）|
| 未做 ✗ | 多对（operator1/2、MCPWM1）、Fault/Carrier/Capture/同步/相位、运行期改频率/死区、`Pwm` 族互补仍点名、**真板未验证 ✗**（**PWM_clk=160 MHz 是 TRM 公式推论，不是实测**）|

### 97.2 **7 颗 STM32 的 ADC 驱动**（teammate `chip-caps`，task-57）

| 落点 | 内容 |
| --- | --- |
| 驱动 | `packages/chip/st/{f401ccu6,f407vgt6,f411ceu6,g070rbt6,g431cbt6,g474ret6,h743vit6}/registers.c` 新增 **`zl_adc_init_pin_ex`/`zl_adc_read_pin_ex`** + 老接口包装（默认路径可链接）；`_ex` 语义：`N==hw` 满分辨率、`N<hw` 右移取高位、`N>hw`/非法 RES 档位 `zl_panic`、`continuous` 写 CONT+启动并读最新 `DR`；每颗逐条按 **vendor SVD 行号**实现（RES 枚举/ALIGN/CONT/SWSTART/ADSTART/ADEN/ADVREGEN/DEEPPWD/CKMODE/SQR1/CHSELR0/DR）|
| 事实/能力 | 7 颗 `chip.toml [adc]` 补 `resolution_driver=true`/`continuous_driver=true`；**H743 补 14 个脚的 `Adc` 能力**（此前有事实无能力、语言层绑不上）；通道映射来自各包 `vendor/pinout.xml` |
| 未做 ✗（仓库**没有 ST 参考手册 PDF**，如实登记）| **校准 ADCAL 不写**、**采样时间 SMPR 保持复位值**、**ADCCLK/异步时钟源不配**（改用 SVD 可自证的同步 `CKMODE`）⇒ **精度未标定**；**ADC2/ADC3 实例未实现**（G4 部分 Adc 脚点名）；H743 无 ALIGN 字段 ⇒ 右对齐是驱动假设（已写 SOURCE）；**真板未验证 ✗** |
| 证据 | 7 个新宿主夹具（真编 `registers.c`，断言 **18/18/18/18/21/21/20** 条全 PASS：RES/ALIGN/CKMODE/SQR/CHSELR/右移/CONT/切回/越界 panic）；`adc_stm32_drivers` e2e **4**（F401/G431/H743 真构建出 ELF + 默认老接口可链接）；`chip_packages` 9 颗真产物 |

### 97.3 示例（Lead）

- **`examples/test-board`**：生产代码直接驱动板级外设（`board.led1.high()`）+ 宿主 `bind board.led1 = FakeGpio()` 断言 `writes()==2/transitions()==1`；`zl test` 真跑 1 条通过，真机档构建成功。
- **`examples/pwm-pair-s3`**：`PwmPair` GPIO4/GPIO5、20 kHz、死区 500 ns；构建 **659 B / 65 条指令**；README 写清 TRM 页号、双引脚语法、示波器真板判据（周期 50 µs/死区 500 ns/端点恒定/换脚矩阵）与未验证 ✗。

### 97.4 Lead 侧独立复核（本轮末）

```
cargo build --workspace ✓ ｜ cargo clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-spec 4 ｜ zl-hir 35 ｜ zl-mir 15 ｜ zl-cgen 54 ｜ zl-cgen-xtensa 199
zl-cgen-avr 111 + semantics 50 ｜ zl-cgen-8051 78 ｜ zl-avr-sim 45 ｜ zl-pkg 58 ｜ zl-rt 10
xtensa_build 25 ｜ adc_config 7 ｜ adc_stm32_drivers 4 ｜ cross_periph 7 ｜ fake_devices 18 ｜ pwm_invert 6
check-packages **144/66** ✓（含新示例 `test-board`、`pwm-pair-s3`）｜ check-assertions 114 文件 / 1935 条 / 0 弱断言 ✓ ｜ gen-stdlib --check ✓（20 种类/19 配置/76 方法）
```

### 97.5 仍未做 / 未验证 ✗

- **真板全未验证**（S3/UNO/STC8H 板、示波器、传感器都没有）：MCPWM 互补/死区（需双通道示波器）、PWM 极性、ADC 精度、跨包外设电平都只能上板量；
- MCPWM：多对/多模块、Fault/Carrier/Capture、timer 同步/相位、运行期改频率/死区；`Pwm` 族 `complementary`/`dead_time_ns` 仍点名；
- STM32 ADC：校准/SMPR/ADCCLK、ADC2/3 实例；
- 语言层：`on (a, b)` 元组绑定需改 zl-syntax；`FakeCan` 需先有 `Can` 种类；自研后端外设访问/驱动封装；8051 外设补全；
- AVR/8051 的 sim 时序模型（Timer1 PWM、USART 真实帧解码）；
- 文档里生成物（`target/`、`node_modules`、`dist`）仍含旧绝对路径 `zhulong`（重建即更新，源码已清零）。

---

## 98 批次·十八（**全部不需要真板**）：MCPWM **多对/多模块** ＋ `on (a,b)` **元组语法** ＋ STM32 **ADC2/3/4/5 实例** ＋ **AVR sim 波形/帧时序** ✅（2026-11-03）

> 本轮目标：用户明确"不需要真实板子验证的先完成"。四条线全部是 **TRM/手册取证 + 单测/真跑/真构建**，**真板一律未验证 ✗**。

### 98.1 MCPWM 多对/多模块（teammate `xtensa-adc`，task-60）

| 落点 | 内容 |
| --- | --- |
| 资源分配 | 每对占一个 operator；**MCPWM0 前 3 对、MCPWM1 后 3 对 ⇒ 最多 6 对**，第 7 对 ⇒ `E8002`（TRM **p.1329 §36.3** / p.408/p.409）。同一模块内 **`hz` 相同 ⇒ 共享一个 timer**（`TIMERx_CFG0` 只写一次），不同 `hz` 各占新 timer ⇒ 同一 timer 上必然同频 |
| 参数化事实 | `McpwmFacts::for_module(0\|1)`：基址 **`0x6001_E000` / `0x6002_C000`**（p.408/p.409）；时钟/复位 **bit18 / bit21**（p.831/p.833）；信号基址 **160 / 166**（p.489），`sig_out_a(op)=base+2·op`；timer/gen/dt 偏移按 op/timer 参数化（p.1361-1363）；`op_timersel_shift=2·op`（p.1373）、`op_up_en_bit=3+2·op`（p.1405）|
| 初始化/`set` | 按 模块→timer→operator→引脚 发射；**单对写序列与第一版逐字节一致**（既有单测原样通过）；`set` 写各自 operator 的 `GENx_TSTMP_B`/`GENx_FORCE`（TEZ 影子生效）|
| 证据 | `zl-cgen-xtensa` **202**（+4：多模块 facts/2 对不同 hz 独立 timer/2 对同 hz 共享 timer/4 对用 MCPWM1）；`xtensa_build` **26**（+1：2 对/4 对真构建断言 MCPWM0/1 偏移、两组引脚矩阵、信号 160..167；7 对 ⇒ E8002）|
| **未实现 ✗（只取证）** | **Fault**（`FAULT_DETECT` p.1400、`FH0_CFG0/1/STATUS` p.1381-1382、§36.3.3.4 p.1358）、**Carrier**（`CARRIER0_CFG` p.1380、§36.3.3.3 p.1356）、**Capture**（`CAP_*` p.1401-1402、§36.3.4 p.1359）、**timer 同步/相位**（`TIMERx_SYNC` p.1366、`TIMER_SYNCI_CFG` p.1372-1373）、**运行期改 hz/死区**（`set_raw`/`hz`/`enable`/`disable` 仍 spec pending）——**spec 需要先定语义**，报告已列清单 |

### 98.2 `on (a, b)` 元组双引脚语法（teammate `xtensa-uart-rx`，task-63）

- **两种等价写法**：`on (chip.gpio4, chip.gpio5)`（推荐）↔ `on chip.gpio4 { pin_b = chip.gpio5 }`；**零 cgen/MIR 改动**（元组第 2 位与 `pin_b` 落同一份 `pair_pins`）。
- CST 新增 `PinTuple`；单路径形状不变（旧用例零回归）；`on (a)` 解析期 `E1000`。
- 错误集：两种同时写 ⇒ `E2001`；单脚种类写元组 ⇒ `E2001`（不静默忽略第二根脚）；元组缺第二根 ⇒ `E1000`；双引脚缺第二根 ⇒ `E2001`（note 列两种写法）。
- **逐字节相同证据**：同包同 `main` 只差写法 ⇒ `app.hex`/`app.lst`/`app.bin` 三份产物**哈希逐一相同**（`crates/zl/tests/pair_syntax.rs` 3 条，`assert_eq!` 逐字节 + 断言指令清单非空壳）。
- spec：`spec/syntax.md §7.2` 第 4 种 `on` 形态、`spec/stdlib.md` PwmPair 段（两种等价写法/推荐元组/错误集）。

### 98.3 STM32 ADC2/ADC3/ADC4/ADC5 实例（teammate `chip-caps`，task-61）

- **接口/语言层/cgen 全不变**：驱动内部**按引脚自动选实例**（映射来自各包 `vendor/pinout.xml` 的 `ADCx_INy`，同脚多实例按升序优先）；`registers.c` 另留 `zl_adc_init_inst/read_inst` 供夹具直调。
- 逐颗：F407 ADC1/2/3（**SVD 把 ADC2 baseAddress 写成与 ADC3 相同 ⇒ SVD 缺陷**，改用包内生成头并登记 `SOURCE`）；G431 ADC1/2（`0x50000100` svd:2159）；G474 ADC1..5（svd:51259/51263/51274/51283 + ADC12EN/ADC345EN）；H743 ADC1/2/3（svd:26295/26304/24034 + AHB1ENR/AHB4ENR）+ **补 PC2/PC3 的 `Adc` 能力**；F401/F411/G070 仅 ADC1（SVD 无 ADC2/3）。
- **验收**：G431 的 7 个只接 ADC2 的脚（PA4/PA5/PA6/PA7/PB2/PB15/PF1）、G474 的只接 ADC2/3/5 脚（含 PB13、PA8/PA9）、H743 的 PC2/PC3 **不再点名**；F407 无只接 ADC2/3 的脚（实例代码由夹具直调覆盖）。
- 证据：夹具 **F407 31 / G431 32 / G474 49 / H743 35** 条断言；`adc_stm32_drivers` e2e **7**（含 4 条实例专属脚真构建出 ELF）。
- **未做 ✗**：校准 ADCAL / SMPR / ADCCLK（仓库**仍无 ST 参考手册 PDF** ⇒ 精度未标定）、双 ADC 同步模式、显式实例选择接口。

### 98.4 AVR sim 波形/帧时序（teammate `avr-adc`，task-62）——**首次给出波形级证据**

- `zl-avr-sim` 改为**逐 CPU 周期推进**（边沿精度 1 周期）；Timer0/1/2：预分频→计数→输出比较→引脚电平；Fast PWM（Timer0/2 WGM=3 TOP=0xFF；Timer1 WGM=14 TOP=ICR1）+ 16 位 TEMP 锁存；新 API `pin_level/trace_pins/pin_events/run_for_cycles/is_halted/usart_tx_line`。
- **USART 逐位 TX/RX**：起始低 + 8 数据 **LSB 先** + 停止高（10 位/帧、帧间无空拍）；RX 逐位采样含 FE/DOR；`UBRR=0` 按手册为合法最快档。
- 真跑实测：Timer1 `Pwm(1000Hz)+set(25)` ⇒ PB1 **高 3999 / 周期 16000**；Timer2/Timer0 `set(25)` ⇒ **高 63 / 周期 256**；0/100% **恒定**；`write("AB")` ⇒ 位宽 136/帧 1360、解码 A/B；`write_line` 三帧 `A\r\n`；接收到达前 Empty、之后 0x58。
- 反空转自检：PWM 比较动作写反 ⇒ 波形测试红；USART 改 MSB 先 ⇒ 帧测试红（0x82≠0x41），均还原。
- 证据：`zl-avr-sim` **53**、`zl-cgen-avr` **111 + semantics 57**、`avr_build` 16；手册页号：Timer0 §14 p.74-87、Timer1 §15 p.89-110、Timer2 §17 p.116-131、USART §19 p.146-162、引脚 p.3。
- **未建模**（模块头同步）：电气/时钟误差、CTC/相位修正/捕获、Timer1/2 中断、OCR 双缓冲、USART 过采样/波特率误差；**sim ≠ 真板 ✗**。

### 98.5 文档（teammate `docs-reconcile`，task-64）＋ Lead 复核

- 8 份 docs 对账：`docs/05 §3.2.1`（元组推荐 + 6 对上限/timer 共享 + 未实现项）、`docs/14` 决策 6（多对/多模块已落地）、`docs/19 §8`（+3 行：元组语法/ADC2/3/4/5 实例/AVR sim 时序；PwmPair 行改写；表 33 行）、`docs/22` §0/T4（+58/59/60/61 行）、`docs/17`/`docs/23 §7.3`/`docs/24`/`docs/26`（多对验证要点与资源上限）；`spec/` 由 task-63 改、docs 只核对。
- 计数归一：`zl-cgen-xtensa` **202**、`xtensa_build` **26**、`zl-hir` **36**、`zl-syntax` **26**、`zl-avr-sim` **53**、`zl-cgen-avr` **111+57**、check-assertions **1977 条 / 115 文件**、check-packages **144/66**。

### 98.6 Lead 侧最终复核（本批末，实跑）

```
cargo build --workspace ✓ ｜ cargo clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-spec 4 ｜ zl-hir 36 ｜ zl-mir 15 ｜ zl-cgen 54 ｜ zl-cgen-xtensa 202
zl-avr-sim 53 ｜ zl-cgen-avr 111 + semantics 57 ｜ zl-pkg 58 ｜ zl-rt 10
xtensa_build 26 ｜ pair_syntax 3 ｜ adc_stm32_drivers 7 ｜ avr_build 16 ｜ chip_packages 2
adc_config 7 ｜ pwm_invert 6 ｜ cross_periph 7 ｜ fake_devices 18
check-packages **144/66** ✓ ｜ check-assertions 115 文件 / 1977 条 / 0 弱断言 ✓
check-docs ✓ ｜ gen-docs-site --check EXIT=0 ｜ doc-status 76 页 ｜ doc-snippets 80 块 ｜ shared-facts ✓
gen-stdlib --check ✓（20 种类 / 19 配置 / 76 方法 / 25 内建）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 98.7 仍未做 / 未验证 ✗（不需要真板的下一批候选）

- **MCPWM**：Fault/Carrier/Capture/timer 同步/运行期改 hz·死区（**需先改 spec 定语义**，TRM 页号已备）；
- **`as` 窄化运行期检查**：`spec/type-system.md §3` 承诺"越界 trap"，但实现只有字面量 `E4001`、`as` 窄化是**静默截断**（MIR/cgen 直落 C 转换）——真缺口，下一批做（MIR 带检查窄化 + 四后端 trap 路径）；
- **STM32 ADC 精度**：校准 ADCAL/SMPR/ADCCLK（缺 ST 参考手册 PDF）、双 ADC 同步/显式实例选择；
- **`FakeCan`**：需先在 spec 定 `Can` 种类；**8051 外设补全**（I²C/SPI/ADC/函数调用等）；AVR/8051 更多外设；
- **真板验证 ✗**：一切波形（MCPWM 互补/死区、AVR PWM、USART 帧）、ADC 精度、跨包外设电平都只能上板量。

---

## 99 批次·十九（**全部不需要真板**）：`as` 窄化**运行期检查**（四后端）＋ 8051 **UART 接收/GPIO 输入模式/开漏** ＋ **AVR sim CTC/捕获/中断** ＋ **STM32 ADC 校准/采样/ADCCLK（手册证据）** ✅（2026-11-07）

### 99.1 `as` 宽→窄运行期检查（task-65；owner 中途失败，Lead 收口）

**背景（真缺口）**：`spec/type-system.md §3` 一直承诺「宽 → 窄 `as` 运行期检查、越界 → trap（`E4001` 覆盖常量情形）」，
但实现只有字面量检查；`u16 x = 300; x as u8` 会**静默截断成 44**。

| 落点 | 内容 |
| --- | --- |
| 判据（唯一一处） | `crates/zl-mir` 的 `cast_needs_runtime_check(from, to)`：`to.bits() < from.bits()` ⇒ 发新 `Expr::CastChecked`；**等宽（含跨符号性）= 位重解释**、**窄→宽 = 数值扩展** ⇒ 仍发普通 `Expr::Cast`（合法路径产物不变）|
| C 后端 | GNU 语句表达式 + `zl_panic("E4001: as 窄化越界（src -> dst）")`（宿主档 `panic:` + 非零退出）；e2e `crates/zl/tests/cast_check.rs` **3 条**（四组越界 trap / 范围内通过 / 等宽 `-1i8 as u8 = 255` 与扩展不查）|
| AVR 后端 | 判据下沉；越界 ⇒ `ILL`（自旋停机语义同除零）——`zl-cgen-avr/tests/semantics.rs` 真跑越界/范围内各一条 |
| Xtensa 后端 | 越界 ⇒ `ILL`（RM p.382）；`mir_lower` 单测：越界 trap、范围内、等宽；**修了两个真坑**：① SLLI/SRLI 立即数只有 4 位（`24` 会 panic）⇒ 改为数值判界（`movi 255` + `blt`）；② 临时寄存器必须在 `eval(inner,dst)` **之前**分配（否则 `t==dst` 时 `t−dst≡0`，检查永不 trap）|
| 8051 后端 | 被丢的高字节必须全 0，否则 `SJMP $`（`80 FE`）**确定停机**（8051 无 trap 编码，与运行期除零同一出口）；新增 Exec8051 真跑单测（越界停机 / 200 通过），并把模块里"未实现"的旧注释改准 |
| 规范 | `spec/type-system.md` 新增 **§3.1 实现状态**：四后端的越界出口与证据列成表；编译期常量仍由 HIR 报 `E4001`；**真板 trap 行为未验证 ✗** |

**顺手修掉的真 bug（e2e 发现）**：宿主档 `zl build --run` **根本不执行语言层 `fn main`** ——
`emit_main_host` 只跑节拍循环/测试序列，`zl_fn_main` 有定义无调用点（链接期被丢）。已补成与真机档一致：
非 `zl test` 时在节拍循环前 `zl_fn_main();` 一次。`cast_check` 的宿主真跑就是靠这条修复才能验证。

### 99.2 8051：UART 接收 + GPIO 输入模式/开漏（task-67；owner 中途失败，Lead 收口）

| 落点 | 内容 |
| --- | --- |
| UART RX | `match console.read()` 降成 `Stmt::UartRead` + 分支：非阻塞轮询 `SCON.RI`（`JNB RI`）→ 有字节读 `SBUF`、**软件清 `RI`**、跑 `Ok` 分支；无字节跑 `Empty`。出处：STC8H 手册 §16.2 印刷 p.550（`SCON=98H`/`SBUF=99H`）、§16.3.1 p.551、§16.3.6 p.554 |
| GPIO 输入模式 | `PnM1/PnM0` 显式配置：`Input` ⇒ 高阻（`10`）、`InputPullUp` ⇒ 准双向/弱上拉（`00`）、`OpenDrain` ⇒ 开漏（`11`）、`Output` ⇒ 推挽（`01`）；`InputPullDown`（无内部下拉）/`Exti` 点名。出处 §10 p.324-327（复位值 `PnM1=FFH/PnM0=00H`，"读的是引脚电平"）|
| 证据 | `zl-cgen-8051` **88** 条（含 exec 真跑）；`mcs51_build` **16** 条（含 uart polling 的 `MOV SCON,#50H`/`JNB RI`/`MOV A,SBUF`/`CLR RI` 逐字节断言；GPIO 输入模式断言）；**修了测试夹具缺板级 `[clock]`**（8051 UART 初始化需要系统时钟；时钟事实只来自板级包 ⇒ 测试里建了 `test/mcs51-uart-rx-board` 24 MHz 夹具）|
| 未做 ✗ | 函数调用/数组/大外设（I²C/SPI/ADC/PWM）仍点名；真板未验证 ✗ |

### 99.3 AVR sim 二次补强（task-69，teammate `avr-adc`）

- sim 新增：**CTC（Timer0/1/2，TOP=OCR/ICR）**、**相位修正 PWM**（周期 = Fast PWM 的 2 倍、占空比语义）、
  **输入捕获 ICP1/ICR1**（ICES 极性、ICNC 4 周期延迟）、**Timer1/2 中断派发**（向量 14..32、按地址优先级、响应时硬件清 flag）、
  **FOC 强制比较**（仅非 PWM、strobe、不置 flag）、**OCR 双缓冲**（Fast PWM 在 BOTTOM 生效）。
- 真跑断言（手写机器码逐周期）：CTC 1000/500/250/200 周期翻转；相位修正周期 510 / 高 128（≈25%）；捕获极性/延迟；中断向量/flag 清；FOC/双缓冲。
- **反空转自检**：把"到 TOP 清零"改成"到 MAX 清零" ⇒ CTC 测试立刻红，还原后 **66 passed**。
- 未建模清单同步（phase&frequency correct、模拟比较器触发、ICP 同步器、T1 采样延迟、TCR 写屏蔽、预分频相位、电气/时钟误差）；**真板 ✗**。

### 99.4 STM32 ADC 精度（task-68，teammate `chip-caps`）—— **真取到 ST 参考手册**

- 手册获取（ST 官网被反爬，改 GitHub 镜像；**全部实际抽页**）：RM0090（F407/F4，ADC 章 13：p.388/390/395/418-419/425-426；**全文 `ADCAL` 0 命中 ⇒ F4 无软件校准**）、RM0383（F411，章 11）、RM0440（G431/G474，章 21：p.596/603/605/607/608/610）——ADC 章节摘录已**入库**各包 `vendor/`。**未取到**：RM0368（F401）、RM0444（G070）、RM0433 正文（H743 只有目录页码）⇒ 这三颗**不做**精度项（SOURCE 如实登记）。
- 实现（有页号才做）：**F4**：`ADC_CCR.ADCPRE=11`（PCLK2/8，保守；上限在 datasheet 未取到）+ 所选通道 `SMP=111`（480 周期，p.418-419）；**G4**：完整校准序列（ADEN/ADSTART→DEEPPWD=0→ADVREGEN=1→ADCALDIF=0→ADCAL=1→等 EOCAL→清 EOCAL，p.603/605/607）+ ADEN/ADRDY + 把 CFGR/SQR/SMPR 写序移到 ADEN=1/ADSTART=0 之后（p.608）+ `SMP=111`（640.5 周期，p.610）。
- 夹具断言：F401 21/21、F411 21/21、F407 35/35、G431 39/39 在环境恢复正常后**实跑 PASS**（本轮由 Lead 复跑）；G474 夹具 60 条设计值（已更新 hal 期望）。
- 未做 ✗：ADCCLK 异步源/上限（datasheet 未取到）、采样时间语言参数（spec 无入口 ⇒ 驱动内部固定取最大采样）、F401/G070/H743 精度项；真板未验证 ✗。

### 99.5 环境级误判的纠正（重要经验）

本轮一度认为"新编译二进制在 dyld 卡死"——实际是 **bash 里 `( cmd & P=$!; sleep; kill -0 … )` 这种后台+job-control 写法在本会话沙箱里会挂住**；
**前台直接 exec（或工具层后台任务）完全正常**。各 teammate 已收到更正，任务按正常方式复跑门禁。

### 99.6 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ cargo clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-spec 4 ｜ zl-hir 56 ｜ zl-mir 88 ｜ zl-cgen 111 ｜ zl-cgen-avr 111 + semantics 59
zl-cgen-xtensa 205 ｜ zl-cgen-8051 88 ｜ zl-pkg 58 ｜ zl-rt 10 ｜ zl-avr-sim 66
cast_check 3 ｜ mcs51_build 16 ｜ xtensa_build 26 ｜ avr_build 16 ｜ pair_syntax 3 ｜ host_e2e 31 ｜ dbg_print 7 ｜ chip_packages 2
check-packages **145/66** ✓ ｜ check-assertions 116 文件 / 1992 条 / 0 弱断言 ✓
check-docs ✓ ｜ gen-docs-site --check EXIT=0 ｜ doc-status 76 页 ｜ doc-snippets 81 块 ｜ shared-facts ✓
gen-stdlib --check ✓（20 种类 / 19 配置 / 76 方法 / 25 内建）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 99.7 仍未做 / 未验证 ✗（不需要真板的下一批）

- **MCPWM**：Fault/Carrier/Capture/timer 同步/运行期改 hz·死区（需先改 spec 定语义）；
- **`FakeCan`**（spec 需先定 `Can` 种类）、**外设句柄作函数参数/返回值**（驱动封装缺口）、8051 函数调用/数组；
- **STM32 ADC**：ADCCLK 异步源（需 datasheet）、F401/G070/H743 精度（需 RM0368/RM0444/RM0433 正文）、双 ADC 同步/显式实例；
- AVR sim 剩余（phase&frequency correct、模拟比较器触发等）；`Pwm` 族 pending 方法（需 spec 定语义）；
- **真板验证 ✗**：所有波形/电平/精度/trap 行为都只有宿主/sim/寄存器级证据。

---

## 100 批次·二十（**全部不需要真板**）：**外设句柄作形参/返回值** ＋ **MCPWM PCM carrier** ＋ **STM32 ADC 三本手册齐了（G070/H743 校准实现）** ＋ **AVR sim 三次补强** ✅（2026-11-07）

### 100.1 外设句柄作函数参数/返回值（task-71）—— 驱动封装的语言层缺口收口

**方案结论**：函数**不做单态化**（每个 `fn` 一个 C 函数体）；句柄在 MIR 里是 `Ty::Handle`、C 侧就是 `u8` 标签（全局 `ZL_PERIPH_<名>`、形参/局部 `u8 v_<名>`）⇒ 形参/返回值天然可做，不需要句柄表。

| 级别 | 结果 |
| --- | --- |
| L1 形参 | `fn blink(led: Gpio.Output) { led.high() }` + `blink(led)`：C 真编链出 ELF（`static void zl_fn_blink(u8 v_led)` + `zl_fn_blink(ZL_PERIPH_led)`）；宿主 `zl test` 里 `bind led = FakeGpio()` 传参后 `led.writes()==1`（含转发/同一句柄传两次）；族不符 ⇒ `E3001` |
| L2 返回值 | `fn pick() -> Gpio.Output { led }`、`blink(pick())`、`let x = pick(); x.high()` 全部真构建/真跑（C 侧 `static u8 zl_fn_pick(void)`）；**未做 ✗** `pick().high()`（需合成临时句柄，spec §7.1 已点名推荐先 `let`）|
| 边界 | 跨包 `blink(board.led1)` 复用 task-52 合成（`ZL_PERIPH_zhul_bluepill__led1`）；`state` 存句柄 ⇒ `E3001`（note 指向形参写法）；替身可传给 `Gpio.Output` 形参（`also` 族关系）|
| 其它后端 | **AVR/Xtensa/8051 未做 ✗**：各自卡在更前面的骨架限制（AVR 用户函数不带参数；Xtensa 形参只支持 u32/i32/bool/u8；8051 表达式语句未支持）——MIR 表示后端无关，骨架补齐后可直接复用 |
| 证据 | 新 e2e `periph_param.rs` **7 passed**（L1 构建+宿主 3 test、L2 构建+宿主 2 test、族不符、state 禁存、跨包）；HIR +4 / MIR +1 单测；`spec/type-system.md §7.1` |

### 100.2 MCPWM PCM carrier（task-72）—— 先定 spec 再实现

- **spec（已落地）**：`PwmPair.config` +3 条数据配置：`carrier_hz`（载波时钟 = PWM_clk/(n+1) = 160 MHz/(n+1)，n=1..=16，与请求差 **≤1%**）、`carrier_duty`（= DUTY/8，**1..=7**；0 的硬件行为 TRM 未定义 ⇒ 点名）、`carrier_first_pulse`（= OSHTWTH，**0..=31**）；`gen-stdlib` → **22 个配置参数**。
- **实现（Xtensa MCPWM）**：`carrier_cfg_off(op)=0x0064+0x38·op`（p.1380 Register 36.26，p.1362-1363 步长）；`carrier_prescale` 按 p.1380 原文「PC_clk = PWM_clk×(PRESCALE+1)」+ p.1364 PWM_clk 公式；MIR 用 `Program::pwm_pair_carrier`（同 `periph_pin_b` 的理由：不往 `Periph` 加字段，避免破坏 avr/8051 字面量）；**仅当该对写了 carrier 才写一条 `CARRIERx_CFG`**；三条必须同时写、不可表示频率/duty 越界/first_pulse 越界 ⇒ `E8002` 点名（不夹取）。
- **只设计未实现 ✗（报告里给了 spec 草案）**：Fault（真实故障源 config + `trip()`/`release()` 方法；`FH0_CFG0/1/STATUS` p.1381-1382、`FAULT_DETECT` p.1400）、Capture（建议不混入 `PwmPair`，已有 `Timer.Capture`）、timer 同步/相位（`sync_group`+`phase_ticks` 草案；`TIMERx_SYNC` p.1366）、carrier 的 `IN_INVERT/OUT_INVERT`（交互未设计）。
- **证据**：`zl-cgen-xtensa` **208**、`xtensa_build` **27**（carrier e2e：真构建断言 `CARRIER0_CFG=0x0064` 与值、不配置时零写、3 个失败用例）；**既有单对/两对产物逐字节不变**（app.hex md5 前后相同）。

### 100.3 STM32 ADC 三本手册齐了：F401/G070/H743（task-73）

- **手册全部取到并入库**（ST 官网 567 反爬 → 公开 GitHub 镜像；页号均来自入库 PDF）：
  * **RM0368**（F401）Rev 3 / 835 页 → `vendor/RM0368-ADC-ch11-p207-p235.pdf`；**全文 `ADCAL` 0 命中 ⇒ F401 无软件校准**；ADCPRE p.233 / SMP 编码 p.227。
  * **RM0444**（G0x1）Rev 6 / 1384 页 → `vendor/RM0444-ADC-ch15-p341-p399.pdf`；校准 p.345-346、EOCAL p.379、ADCAL p.383、SMP p.389、CKMODE p.387。
  * **RM0433**（H742/743/753）Rev 9 / 3329 页 → `vendor/RM0433-ADC-ch25-p915-p1046.pdf`；校准 p.926-931、LDORDY p.998、SMP p.936-1019、CKMODE p.1039。
- **实现**：**F401** 证据等级从"F4 家族推断"升级为 RM0368 页码（ADCPRE=11 + SMP=111，代码/产物不变）；**G070 新实现**：校准（ADVREGEN→ADCAL→等 EOCAL→清）+ SMP1=111（160.5 周期最大档）+ CKMODE 11→01（PCLK/2）；**H743 新实现**：校准（DEEPPWD→ADVREGEN→等 LDORDY→ADCALDIF/ADCALLIN=0→ADCAL→**轮询硬件自清（H7 无 EOCAL）**）+ SMP=111（810.5 周期，SMPR1/2 分档）+ CKMODE /1→/4。
- 夹具：**F401 21 / G070 24 / H743 43** 条断言（H7 用 SIGALRM 假硬件模型模拟 ADCAL 自清，已如实说明）；`adc_stm32_drivers` 7、`chip_packages` 2、`zl-rt/zl-pkg` 10/58 全绿。
- **未做 ✗**：tADCVREG_STUP / ADCCLK 上限 / H7 BOOST 档表 / H7 异步 ADCCLK（需板级时钟树事实）/ 线性度校准；**真板 ✗**。

### 100.4 AVR sim 三次补强（task-75）

- **phase & frequency correct PWM**（Timer1 WGM=8/9）：双斜率、周期 2·TOP、**OCR 缓冲在 BOTTOM 更新**（与 phase correct 的 TOP 更新区分；实测 WGM=1 首高 254 vs WGM=8 首高 190，与手册推导一致）。
- **模拟比较器捕获**：新增 `ACSR`（数据地址 0x50，§22.3.2 p.203）模型 + ACO 注入；`ACIC=1` 抓发源从 ICP1 切到 ACO（§15.6.1 p.96），ACO 只读/ACI 写 1 清；真跑验证源切换与 ICR1/ICF1。
- **写 `TCNTx` 屏蔽下一个比较匹配**（§14.9.3 p.87 等）、**OCF 延迟一个定时器时钟**（§14.6 p.76）、**预分频自由运行/换 CS 不清相位**（§16.2 p.114；Timer0/1 共享相位）。
- 反空转：把 PFC 的 OCR 更新点改回 TOP ⇒ 更新点测试红，还原后 **74 passed**；未建模清单与真板 ✗ 已同步。

### 100.5 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ cargo clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-spec 4 ｜ zl-hir 41 ｜ zl-mir 18 ｜ zl-cgen 56 ｜ zl-cgen-avr 111+semantics 59
zl-cgen-xtensa 208 ｜ zl-cgen-8051 88 ｜ zl-pkg 58 ｜ zl-rt 10 ｜ zl-avr-sim 74
periph_param 7 ｜ xtensa_build 27 ｜ cast_check 3 ｜ mcs51_build 16 ｜ avr_build 16 ｜ pair_syntax 3
adc_stm32_drivers 7 ｜ host_e2e 31 ｜ fake_devices 7 ｜ cross_periph 7 ｜ pwm_invert 6 ｜ adc_config 7 ｜ chip_packages 2 ｜ dbg_print 7
check-packages **145/66** ✓ ｜ check-assertions **2035 条 / 117 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site --check EXIT=0（spec 改动后已重生成）｜ doc-status 76 页 ｜ doc-snippets 81 块 ｜ shared-facts ✓
gen-stdlib --check ✓（20 种类 / **22 配置参数** / 76 方法 / 25 内建）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 100.6 仍未做 / 未验证 ✗（不需要真板的下一批）

- **MCPWM**：Fault（真实故障源 config + `trip()`/`release()`）、Capture（建议另族）、timer 同步/相位；carrier `IN_INVERT/OUT_INVERT`；
- **`FakeCan` + `Can` 种类**（已派 task-74：先调研 C 端有无 Can 驱动，无则只出设计）；
- **STM32 ADC**：datasheet 数值（ADCCLK 上限/tADCVREG_STUP/BOOST）、H7 异步 ADCCLK（需板级时钟树事实）、线性度校准；
- **AVR sim**：模拟比较器中断/ACBG/ACIS、GTCCR 显式预分频复位；**8051**：函数调用/数组/大外设（I²C/SPI/ADC/PWM）；`Pwm` 族 pending 方法（spec 需先定语义）；外设句柄形参在 AVR/Xtensa/8051 的落地（等各骨架补参数支持）；
- **真板验证 ✗**：所有波形/电平/精度/trap/载体调制的行为都只有宿主/sim/寄存器级证据。

---

## 101 批次·二十一（**不需要真板**）：**`Can` 种类 + `FakeCan` 真实现**（方案 B 标量 API；宿主真跑、真机档 `E8002`）✅（2026-11-07）

### 101.1 决策：方案 B（标量 API）而不是内建 `Frame` 记录

task-74 调研证明：`Can` 种类不存在且是"故意不写"（`send/recv` 依赖 `Frame` 记录类型，而语言层没有内建记录机制）；C 端也**没有 CAN 驱动**（全仓 `zl_can_send/recv/init` 0 命中，只有 H743 的寄存器结构体名）。

Lead 裁决 **方案 B（Scalar API）**：①内建 `Frame` 记录属语言层设计决定，不应在收尾任务里单方面拍板；②不引入新类型机制即可让 CAN 驱动**在宿主上真跑**（实用价值立即可得）；③`Frame` 写成未来项、不装已有。

### 101.2 spec（已落地，重新生成）

- **`Can`**：`pins: 2`（TX/RX，可用 task-63 的元组 `on (tx, rx)`）、`capabilities: ["can_tx","can_rx"]`、config `bitrate(u32)`；方法：
  * `send(id: u32, ext: bool, rtr: bool, data: u8[]) -> Ok | MailboxFull | BusError`（数组实参与 `Uart.write([..])` 同形；`BusError` 为新增内建变体）；
  * **两步接收**（语言层无 inout 数组返回）：`recv_ready() -> bool` + `recv_into(inout u8[]) -> u8`（返回 dlc，0=无帧）；
  * 读取器 `rx_id() -> u32` / `rx_dlc() -> u8` / `rx_flags() -> u8`（bit0=ext、bit1=rtr）；
  * pending：`set_filter`（编译期滤波组）、`bitrate()`（运行期改速率需重算 BTR）。
- **`FakeCan`**：`also: ["Can"]`、查询 `sent()/sent_id(i)/sent_dlc(i)/sent_byte(i,j)/bus_errors()`、注入 `rx_script(in u8[])`/`error_after(n)`、`implemented: false → true`。
- 计数：**22 种类 / 23 配置参数 / 89 方法 / 25 内建**。

### 101.3 实现链路

| 层 | 内容 |
| --- | --- |
| HIR | `Can` 是**总线类**（pins=2）⇒ 宿主档允许不绑脚（沿用 §2.3 "总线 `on` 可选"）；给 `on (tx,rx)` 时仍走两脚能力/占用校验 |
| MIR | `Fake::Can`（`name/parse/injects_bytes/takes_script`） |
| cgen | `Stmt::Bind` 发 `zl_fake_can(handle, script, n)`；**真机档 `Can` 声明级 `E8002`**（点名"C 端没有芯片 CAN 驱动，要上板先做该芯片包 CAN 驱动"） |
| 宿主运行时 | `zl_fake_can`：**32 帧 × 14 B**（`id4+flags1+dlc1+data8`；任务描述写 13 B 是笔误，已按 14 实现并注释）帧缓冲；写满 ⇒ `MailboxFull`（**绕回不覆盖**）；扁平脚本编码 `id_b3..id_b0 | flags | dlc | data[dlc]`（残缺/dlc>8/队列满 ⇒ 点名停机）；trace `zl: can[h] txn=N [id=0x… ext=… rtr=… dlc=… data …] -> Ok|MailboxFull|BusError`；`error_after` 注入；未 bind 调 `send/recv_*` ⇒ 点名停机 |

### 101.4 真跑证据（`crates/zl/tests/fake_can.rs`，5 条全绿）

1. **发送逐字节**：`send(0x123,false,false,[11,22,…,88])` + `send(0x7FF,true,true,[A5])` ⇒ `sent()==2`、`sent_id(0/1)`、`sent_dlc(0)=8/1`、`sent_byte(...)` 逐字节、trace 逐字节断言；
2. **接收脚本回放**：扁平帧 id=0xABC/flags=0x03/dlc=2/data AA BB ⇒ `recv_ready()==true`、`recv_into` 返回 2、`rx_id/rx_dlc/rx_flags` 与 buf 逐字节；取完 `recv_ready()==false`；
3. **真机档 `E8002`**：`zl build --target thumbv7m-none-eabi` 声明 `Can` ⇒ 失败并点名（含 CAN/FakeCan 提示，不产半成品）；
4. **错误注入**：`error_after(1)` ⇒ 第 1 次 Ok、第 2 次 `BusError`、`bus_errors()==1`、trace 有 `-> BusError`；
5. **未 bind 用 `sent()`** ⇒ `E2001` 点名（真 `Can` 族没有查询方法）。
- 回归：`fake_devices` **18 passed**（旧"FakeCan 不可用（E9208）"用例按新事实改为"不再被缺失种类阻塞"）。

### 101.5 Lead 侧复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-spec 4 ｜ zl-hir 41 ｜ zl-mir 18 ｜ zl-cgen 56 ｜ zl-cgen-avr 111+59 ｜ zl-cgen-xtensa 208 ｜ zl-cgen-8051 88 ｜ zl-pkg 58 ｜ zl-rt 10 ｜ zl-avr-sim 74
fake_can 5 ｜ fake_devices 18 ｜ periph_param 7 ｜ xtensa_build 27 ｜ cast_check 3 ｜ mcs51_build 16 ｜ avr_build 16
check-packages **145/66** ✓ ｜ check-assertions **2045 条 / 118 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib --check ✓（**22 种类 / 23 配置 / 89 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 101.6 仍未做 / 未验证 ✗

- **`Frame` 内建记录 + `recv() -> Frame | Empty`**：语言层设计项，留未来（不装已有）；
- `set_filter`（编译期滤波组）/ 运行期 `bitrate()`：pending，随芯片 CAN 驱动任务；
- **真机 CAN 驱动 / 真板 ✗**：`drivers.h` 无 `zl_can_send/recv_*` ⇒ 真机档只有 `E8002`；宿主假总线不是硬件模型（时序/仲裁/电气未建模）；
- 其它不变：MCPWM Fault/Capture/Sync（先 spec）、8051 函数调用/数组、`Pwm` pending 方法、AVR sim 模拟比较器中断、外设句柄形参在自研三后端、STM32 ADC datasheet 数值项。

---

## 102 批次·二十二（**不需要真板**）：**MCPWM Fault 急停 `trip()`/`release()`** ＋ **AVR sim 四次补强** ＋ Lead 修 `zl-rt` 接口对齐 bug ✅（2026-11-07）

### 102.1 MCPWM Fault 软件急停（task-80）—— spec 先定、再实现

**spec（已落地）**：`PwmPair.methods` 新增 `trip()` / `release()`（`ret: ()`，C 模板 `zl_pwm_pair_trip/release`；方法表 + `spec/stdlib.md`「Fault 急停（软件 one-shot）」小节）；`gen-stdlib` → **22 种类 / 23 配置 / 91 方法 / 25 内建**。

**语义**：`trip()` = 立即把 A/B 两路强制为**低电平**并进入硬件 **one-shot (OST) 锁存**（故障消失也不自动恢复）；`release()` = 给 `FHx_CLR_OST` 制造**上升沿**清锁存，回到 `set()` 的正常 PWM。

**TRM 页号（实抽，并纠正早前笔误）**：
- §36.3.3.4 **p.1358-1359**（支持 software-force tripping；OST 需手动清）；
- `FH0_CFG0(0x0068)` **p.1381 Reg 36.27**：`SW_OST` bit4；A/B 的 `OST_U/D` 动作编码 **0 do nothing / 1 force low / 2 force high / 3 toggle —— 没有"高阻"**（task-60/72 在 SOURCE 写的"3=高阻"是笔误，本轮已改）；
- `FH0_CFG1(0x006C)` **p.1382 Reg 36.28**：`FORCE_OST` bit4 翻转触发、`CLR_OST` bit0 上升沿清除；
- `FH0_STATUS(0x0070)` p.1382（`OST_ON` bit1）；`FAULT_DETECT` p.1400、`INT_ENA` p.1406（真实故障源用，本轮只设计）；
- `FHx` 步长 p.1362-1363：FH0/1/2 = `0x0068/0x00A0/0x00D8`（+0x38）。

**实现**（Xtensa MCPWM，单对/多对/多模块）：
- 初始化**仅当该对用到 trip/release** 时写 `FHx_CFG0 = 0x505010`（`SW_OST` + A/B 四个 OST 动作=force low）；不用的对**零写**；
- `trip()`：读-改-写**翻转** `FORCE_OST`（每次调用都触发一次，可重复）；
- `release()`：清后置 `CLR_OST` 制造 0→1 上升沿（两次写，保留其它位）；
- MIR 新增公共 `Program::uses_periph_method(handle, method)` 决定是否写 `FHx_CFG0`；方法调用复用现有 `Expr::Periph` 路径（无新 `Stmt`）；
- C/AVR/8051：`Pwm.trip()` 在 HIR 就 `E2001` 点名；`PwmPair` 在 C/AVR/8051 本来就是族级 `E8002` ⇒ 不会漏到不支持后端。

**证据**：`zl-cgen-xtensa` **212**（+4 单测：facts 偏移/`0x505010` 逐位、仅用时写、trip/release 写序列 `[16]`/`[0,1]`/`[16,16,17]`、第二 operator 偏移）；`xtensa_build` **28**（+1 e2e：普通程序零 `FH` 写、trip/release 程序有 `FH0_CFG0=0x505010` 与 `FH0_CFG1` 读改写、`Pwm.trip()` ⇒ `E2001`）；**既有单对/两对产物 `app.hex`/`app.lst` 逐字节不变**。

**未做 ✗（设计稿已写进 SOURCE/spec）**：真实故障源族级 config（`fault_pin` 信号 163-165/172-173/177 p.489、`fault_polarity`、`fault_mode` OST/CBC）、CBC 逐周期限流、`FHx_STATUS.OST_ON/CBC_ON` 只读查询（新方法 `is_tripped()`）、`INT_ENA/INT_CLR/INT_ST` 中断；**真板 ✗**（软件 OST 的引脚电平/锁存、故障脉冲 ≥2 APB+1 PWM_clk 只能上板量）。

### 102.2 AVR sim 四次补强（task-82）

| 级别 | 内容（手册页号实抽） |
| --- | --- |
| L1 模拟比较器中断 | `Irq::AnalogComp` + **ANALOG COMP 向量字地址 46**（Table 11-1 p.49 No.24）；`ACIE=1 && ACI=1` 才派发、响应时**硬件清 ACI**；`ACIS1:0` 四模式真跑（00 翻转/01 保留/10 下降/11 上升，Table 22-2 p.204）；`ACBG` 读写、`ACI` 写 1 清 |
| L2 GTCCR 预分频复位 | `PSRSYNC`（Timer0/1 共享）/`PSRASY`（Timer2）复位相位；`TSM=1` 时保持复位、`GTCCR` 读回、写 0 释放（§16.4.1 p.115）；用 CPU 周期精确的 OC 事件对比三次运行证明"各复位各的" |
| L3 ICP1 同步器 | 边沿先过 2 周期同步器再进边沿检测：立即/1 拍后 `ICR1` 不变、**第 2 拍捕获且 `ICR1 = 边沿时刻 TCNT1 + 2`**；ICNC 总延迟改为 **2+4=6**（§15.6.1 p.96/§16.3 p.114） |
| L4 外部时钟 | `CS=110`=T1(PD5) 下降沿、`CS=111`=T0(PD4) 上升沿（Table 14-9 p.87/Table 15-6 p.110）；无内部时钟推进、按注入引脚边沿计数（经 2 周期同步）；外部时钟不再标记 `unmodeled` |

反空转：把 ACIS 上/下降沿判断写反 ⇒ 模式测试红，还原后 **82 passed**；未建模清单（比较器电气特性/ACO 同步延迟/外部时钟精确 2.5-3.5 周期/TSM 亚周期相位）与 **真板 ✗** 已同步。

### 102.3 Lead 修掉的集成 bug：`zl-rt` 裸机接口对齐

合入 `Can`/`FakeCan`（批次·二十一）后，`crates/zl-rt` 的 `bare_runtime_covers_host_interface` 变红：宿主运行时新增了 14 个符号（`zl_can_*` 6 个 + `zl_fake_can*` 8 个），裸机运行时没有对应实现。按既有分类修正：
- **`zl_fake_can*` ⇒ `ELSEWHERE_IS_FINE`**（宿主档测试专用替身：`bind` 只在宿主 test 块成立，真机档不定义也不该有）；
- **`zl_can_*` ⇒ `CHIP_PROVIDED`**（真机档的 CAN 驱动入口归芯片包 `drivers.h`；**今天没有任何芯片包实现 CAN** ⇒ `Can` 声明在 cgen 被**声明级 `E8002`** 拦住，真机档根本不产生产物、不会链接这些符号；将来某颗芯片做 CAN 时从表里移除）。
- 结果：`zl-rt` **10 passed**（修前 9 passed / 1 failed）。

### 102.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-spec 4 ｜ zl-hir 41 ｜ zl-mir 18 ｜ zl-cgen 56 ｜ zl-cgen-avr 111+59 ｜ zl-cgen-xtensa 212 ｜ zl-cgen-8051 89 ｜ zl-pkg 58 ｜ zl-rt 10 ｜ zl-avr-sim 82
xtensa_build 28 ｜ cast_check 3 ｜ fake_can 5 ｜ periph_param 7 ｜（fake_devices 18 等回归）
check-packages **145/66** ✓ ｜ check-assertions **2052 条 / 118 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site --check EXIT=0（spec 改动后已重生成）｜ gen-stdlib ✓（**22 种类 / 23 配置 / 91 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 102.5 仍未做 / 未验证 ✗

- **MCPWM**：真实故障源 config（`fault_pin`/极性/OST·CBC）、CBC、`is_tripped()`/状态查询、Fault 中断；Capture/timer 同步（先 spec）；
- **AVR sim**：比较器电气特性、ACO 同步延迟、外部时钟精确 2.5-3.5 周期、TSM 亚周期相位；
- 其它不变：`Frame` 内建记录、CAN 真机驱动、8051 函数调用/数组、`Pwm` pending 方法、外设句柄形参在自研三后端、STM32 ADC datasheet 数值项；
- **真板验证 ✗**：所有波形/电平/急停/精度行为只有宿主/sim/寄存器级证据。

---

## 103 批次·二十三（**不需要真板**）：`test` 块直接读写 `state.<字段>`（S7 收口：真实缺口=文档过期，补回归锁）✅（2026-11-07）

### 103.1 根因：代码路径早已通，缺的是"回归锁 + 文档对账"

task-81 调研（含不动源码的实测）证明 `docs/14` 决策 5 的 S7 描述**已过期**：
- **HIR**：`in_test` 开关**只**门禁替身（`bind`/`step`/`fake_*` ⇒ `E2005`）；`state.<字段>` 的类型检查走普通 `expr_ty` 路径，**没有"test 里禁用 state"的分支**。
- **MIR**：`lower_test` 把 test 块降级成**普通无参 MIR 函数**（与生产函数同一套语句降级）⇒ `state.n` 自然降成 `Expr::StateField("n", Ty::U16)`，与生产代码同一条 cgen/运行时路径。
- 实测（未改任何 src）：根模块 test 读 `state.n`、嵌套 `state.o.i.a`、数组 `state.buf[1]`、test 内写 state 且后续测试可见、缺字段 `state.nope` 仍 `E2001` —— 全部符合现有语义。

### 103.2 交付（不"放宽"生产规则）

1. **新 e2e `crates/zl/tests/test_state.rs`（4 条宿主真跑）**：① 直接读（标量/数组元素/嵌套记录）；② test 里写 state 的**既有语义保持**（写后自己读到、且后续测试可见——钉住不静默改）；③ 缺字段仍 `E2001`（不静默 0、不换错误码）；④ 生产规则不变（普通函数读 state 仍可用 + 非 test 里 `bind` 仍 `E2005`）。
2. **HIR 单测** `test_block_reads_and_writes_state_fields`（读/写/数组允许 + 缺字段 E2001）；**MIR 单测** `test_block_state_access_lowers_to_state_field`（断言 test 降级函数体里是 `Expr::StateField`）。
3. **`examples/test-double/src/main.zl`**：删掉 3 个只读访问器与过时注释，测试直接读写 `state.*` ⇒ `zl test` **5/5 通过**（示例不再教"绕路"）。
4. **文档**：`docs/14` 决策 5 的 `bind`/`step` 行把 S7 标**已收口（task-81）**并附证据；`spec/syntax.md` 的 test 作用域说明补"`state.<字段>` 可直接读写（S7 已收口）+ 诊断不变 + 验收 `test_state.rs`"。

### 103.3 Lead 侧复核（全实跑）

```
cargo test -p zl-hir -p zl-mir → 42 / 19 passed ✓
cargo test -p zl --test test_state → 4 passed ✓
zl test examples/test-double/src/main.zl → 5/5 通过 ✓（去掉访问器后）
check-assertions → 119 文件 / 2065 条 / 0 弱断言 ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0
（本轮未改 spec/stdlib.json，gen-stdlib 仍 22 种类/23 配置/91 方法/25 内建）
```

### 103.4 边界与未做 ✗

- **跨模块 test 读根 state**：不在本任务范围。`state` 只能声明在根模块（`E2004`），导入模块里的 test 读**根** state 属"跨模块可见性"设计问题（`zl test` 也只收集根模块 test）——要支持需另立规格。
- **测试间 state 隔离/重置**：现有语义允许 test 里写 state 且测试间保留（state 单例），本任务**保持不变并加断言钉住**；"每个测试独立 state"是另一条产品语义，未做。
- 真板不涉及（纯语言层/宿主档）✗。

### 103.5 下一批已派出（不需要真板）

- **task-84 8051 数组**（state 数组/索引寻址/循环；`Exec8051` 真跑 + `mcs51_build` 逐字节断言；无索引寻址 → IRAM `@R0/R1` 或 XRAM `MOVX @DPTR`，先按手册确认空间）；
- **task-85 MCPWM Fault 真实故障源**（先 spec 草案：推荐路线 B = `fault_gpio`/`fault_polarity` 整数 config + GPIO 矩阵输入路由信号 163-165/172-173/177；one-shot 真实源 + `is_tripped()` 尽量做，CBC/中断只设计）。

---

## 104 批次·二十四（**不需要真板**）：**8051 后端数组（L0–L3）** ＋ **MCPWM 真实故障源 + `is_tripped()`** ✅（2026-11-08）

### 104.1 8051 后端数组（task-84）—— 从"完全没有"到"读/写/循环/初值"

**调研结论（先核实再动手）**：`mem.rs` 早就支持缓冲（`Global.len > 1` ⇒ `alloc_auto` 落 **XDATA 0x0000..=0x1FFF**；小标量 DATA 0x30..=0x7F，DATA 满 spill XDATA）；缺的是 IR/emit/lower 的"按下标读写"。MIR 实形（真 dump 过）：读 = `Expr::Index { base, index, ty: Array(idx), elem }`；写 = `Target::Index { name, is_state, index, len, elem }`；局部数组 = `Stmt::Let { ty: Array, value: ArrayLit }`。

**实现**：
| 级别 | 内容 |
| --- | --- |
| L0 读 | `state.buf[i]` 常量/运行期下标：XDATA `MOV DPTR,#base` + 低位 `ADD` + **`ADDC` 进位到 DPH** + `MOVX A,@DPTR`；DATA `MOV A,#base; ADD A,idx; MOV R0,A; MOV A,@R0`；常量下标折进 `DPTR=base+k`（免运行期检查）|
| L1 写 | 同两条路径的 `MOVX @DPTR,A` / `MOV @R0,A`（**先求值再算地址**，算地址会破坏 A/DPTR）；**运行期越界** `CLR C`+`SUBB A,#len`+`JC` ⇒ 越界 `SJMP $`（`80 FE`）确定停机（与除零/`as` 窄化同一出口）|
| L2 局部数组 | `let buf: u8[N] = 0`（零初值不落代码）/ `=[…]`（逐元素 `IndexAssign`，元素可为运行期表达式）；`for i in 0u8..4u8 { buf[i] = … }` 真构建 |
| L3 初值 | `state` 数组非零初值逐元素写回；**顺手修了一个 pre-existing 静默错**：8051 的 `state` **标量**非零初值原先被完全忽略（只认"全零"假设）⇒ 现在也写回；零初值仍不落代码（8051 无 `.data`、上电 RAM 内容手册没写清 ⇒ 程序先写后读）|
| L4 数组参数 | **未做 ✗**：`fn f(buf: u8[4])`/`inout u8[]`/Buf 需调用约定+缓冲视图，E8002 点名（`take_line`/`read_line` 同样点名）|

**证据**：`zl-cgen-8051` **101 passed**（89→101，+12：常量下标 MOVX、运行期下标循环**跨 0x100 边界**（filler 240B ⇒ buf@0x00F0、i=16 地址 0x0100，逐字节 + sum + filler 未被污染）、DATA `@R0` 路径、越界停机、数组当标量点名、**ISR 保存 DPTR/ACC 与 R0**、`asm` 固定指令向量）；`mcs51_build` **20 passed**（16→20，HEX 逐字节断言 `90 00 0k`/`F0`/`E0`/完整 DPL-DPH 进位链/`C3 94 04`/`80 FE`）；**反空转**：删 `ADDC` ⇒ 跨页测试红、`MOVX @DPTR,A` 换 `MOV @R0,A` ⇒ 写读红，恢复后 `diff` 逐字节相同；`cargo fmt --check` EXIT 0。真板 ✗（无 STC 板；证据=产物自检+宿主执行器，不外推外设/中断）。

### 104.2 MCPWM 真实故障源 + `is_tripped()`（task-85）—— 路线 B（整数 GPIO 号，不改 `on (...)` 语法）

**spec（已落地）**：`PwmPair.config` +3：`fault_gpio`（GPIO 号，S3 有 IO_MUX 的 0..=21/26..=48）、`fault_polarity`（0 低有效/1 高有效）、`fault_mode`（0=one-shot 已实现；1=CBC 只设计）；方法 +1：`is_tripped() -> bool`；`gen-stdlib` → **22 种类 / 26 配置 / 92 方法 / 25 内建**。

**TRM 页号（实抽，纠正两处）**：
- GPIO 矩阵输入选择 `GPIO_FUNCy_IN_SEL_CFG = 0x0154+4y` **p.507 Reg 6.19**（bit7 经矩阵、bits5:0=GPIO pin 号、bit6 反相）；
- 输入信号表 **p.489**：`pwm0_f0/f1/f2_in`=**163/164/165**、`pwm1_f0/f1/f2_in`=**172/173/174**（任务描述里 177 是 `pwm1_cap2_in`，已纠正）；
- `FAULT_DETECT(0x00E4)` **p.1400**（`F*_EN` bit0-2、`F*_POLE` bit3-5、`EVENT_F*` bit6-8 只读）；`FHx_CFG0` **p.1381**（`F0/F1/F2_OST` bit7/6/5、A/B 动作 **1=force low**）；`FHx_CFG1/STATUS` p.1382；§36.3.3.4 p.1358-1359；IO_MUX **p.514**（`MCU_SEL`/`FUN_DRV`/`FUN_IE`/`FUN_WPU`/`FUN_WPD`）。

**实现（仅配置时写；不写零写）**：每对用自己的 `F{op}` 输入：① `GPIO_FUNC{signal}_IN_SEL_CFG = (1<<7)|gpio`；② `IO_MUX_GPIOn = MCU_SEL=1|FUN_DRV=2|FUN_IE=1|(极性0?WPU:WPD)`；③ 模块级一次 `FAULT_DETECT = Σ((1<<op)|(polarity<<(3+op)))`；④ 每对 `FHx_CFG0` 的 `F{op}_OST` + A/B force low（可叠加 `SW_OST`）；`is_tripped()` 读 `FHx_STATUS.OST_ON`（`and 2`+`srli 1`，值位置可用）。

**只设计 / 点名 ✗**：CBC（`fault_mode=1` ⇒ E8002 并给设计要点 `CBC_U/D`+`CBCPULSE` TEZ/TEP）；故障中断（`INT_ENA/INT_CLR/INT_ST` p.1406，语言层无事件语法，只登记）；输入脚语法（路线 A 需 pinRoles 扩展，未做）；`CBC_ON`/`EVENT_F*` 查询（未加）。
**失败用例（全 E8002 中文点名）**：缺极性、极性越界、GPIO 22/23/24/25 不可路由、故障脚与输出脚冲突、只写 mode。
**证据**：`zl-cgen-xtensa` **217 passed**（+5 单测）、`xtensa_build` **29 passed**（+1 e2e）、**既有单对/两对产物 `cmp` 逐字节不变**；真板 ✗（故障脉冲宽度 ≥2 APB+1 PWM_clk、极性上下拉、OST 锁存电平只能上板量）。

### 104.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 101 ｜ zl-cgen-xtensa 217 ｜ zl-hir 42 ｜ zl-mir 20 ｜ zl-spec 4 ｜（其余 crate 回归全绿）
mcs51_build 20 ｜ xtensa_build 29 ｜ test_state 4 ｜ cast_check 3 ｜ fake_can 5 ｜ periph_param 7
check-packages **145/66** ✓ ｜ check-assertions **2080 条 / 119 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**22 种类 / 26 配置 / 92 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 104.4 下一批已派出（不需要真板）

- **task-86 8051 数组增强**：u16 运行期下标（DPL/DPH 带 ADDC）+ 4 字节元素数组（i*4 地址、4 字节 MOVX 读写、初值/越界按字节数）；
- **task-87 MCPWM CBC + Fault 中断**：`fault_mode=1` 做真（`CBC_U/D`+`CBCPULSE`）、`cbc_active()`/`fault_event()` 只读查询；中断语言层不支持则只设计；
- **task-88 STM32 ADC datasheet 数值**：DS9716/DS12288/DS12110/DS8626 的 `fADC`/`tADCVREG_STUP`/H7 BOOST 档表；有页号才精确分频，否则保持保守值 + 注释依据（产物不变）。

### 104.5 仍未做 / 未验证 ✗

- 8051：数组参数/`inout u8[]`/Buf、u16 下标（下一任务）、4 字节元素（下一任务）、函数调用（无调用约定）、`I2c`/`Spi`/`Adc`/`Pwm`、UART2/3/4、接收中断、`PxPU` 强上拉、`Gpio.Exti`；
- MCPWM：CBC/中断/输入脚语法/`CBC_ON`/`EVENT_F*` 查询；
- 其它：`Frame` 内建记录、CAN 真机驱动、`Pwm` pending 方法、外设句柄形参在自研三后端、STM32 ADC datasheet 数值项；
- **真板验证 ✗**：所有波形/电平/急停/数组寻址行为只有宿主/sim/寄存器级证据。

---

## 105 批次·二十五（**不需要真板**）：**8051 u16/多字节数组** ＋ **MCPWM CBC** ＋ **STM32 ADC datasheet 数值（5 份全入库）** ✅（2026-11-08）

### 105.1 8051 数组增强（task-86；owner 在收尾门禁阶段被 Lead interrupt，Lead 独立复核后 complete）

| 能力 | 实现与证据 |
| --- | --- |
| **u16 运行期下标** | XDATA 16 位地址 = base + idx：`MOV DPTR,#base`；DPL `ADD A,idx_lo`；DPH **`ADDC A,idx_hi`**（进位必须传）；**DATA 数组的 u16 下标 ⇒ E8002 点名**（8 位地址）|
| **元素宽度 u8/u16/u32** | XDATA 多字节元素逐字节 `MOVX` + `INC DPTR`；DATA 用 `RL A` 做 ×2/×4 后 `@R0` 间接；常量下标 <256 时直接折进 `DPTR=base+k` |
| **u16/u32 运行期越界** | 两字节 `SUBB` 借位链比较 ⇒ 越界 `SJMP $`（与除零/窄化同出口）；`u32` 运行期下标**点名**（容量 ≤8192 B，u16 够用）|
| **初值** | `state` 数组初值（u8/u16/u32 元素）`main` 开头逐元素写回；零初值不落代码 |
| 证据 | `zl-cgen-8051` **108 passed**（101→108：u16 下标跨 0x100 边界、u32 元素逐字节、u16 元素 2 字节、DATA u16 下标记名等）、`mcs51_build` **23 passed**（20→23：u16 下标完整 DPL/DPH 链、u32 数组逐字节、u32 下标记名）；crate clippy 0、`cargo fmt --check` EXIT 0 |
| 未做 ✗ | 数组参数/`inout u8[]`/Buf、DATA 数组 u16 下标、u32 运行期下标、记录/字符串、**真板 ✗** |

> 过程说明：owner（xtensa-tx-runtime）在代码落定后长时间卡在收尾门禁（>2h 无文件变化、持有 build 锁），Lead 按"不得留半成品"原则 **interrupt** 并用独立复核（crate 108 / e2e 23 / clippy 0 / fmt 0）确认后 complete；未采信其未发出的报告。

### 105.2 MCPWM CBC 逐周期限流（task-87）—— spec 先定、再实现；中断只设计

**spec（已落地）**：`PwmPair` 新增 config `fault_cbc_pulse`（0=TEZ、1=TEP、2=两者；映射 `FHx_CBCPULSE` bits2:1，p.1382；**按 TRM 原文纠正**：寄存器 bit1=TEZ、bit2=TEP，"两位同置=两者"，不存在 3=both 的独立含义）；`fault_mode` 文档改为 0=OST / **1=CBC（已实现）**；新增只读方法 `cbc_active() -> bool`（`FHx_STATUS.CBC_ON` bit0）、`fault_event() -> u32`（`FAULT_DETECT.EVENT_F0/F1/F2` bits8:6，掩码 0..=7）。`gen-stdlib` → **22 种类 / 27 配置 / 94 方法 / 25 内建**。

**TRM 页号（实抽，纠正两处任务描述错误）**：
- `FHx_CFG0` **p.1381 Reg 36.27**：A/B 的 `CBC_U/D` 动作 bits **9:8 / 11:10 / 17:16 / 19:18**（1=force low）；**`F0/F1/F2_CBC` = bit3/2/1**（CBC 使能在 FH_CFG0，**不在** `FAULT_DETECT`）；
- `FHx_CFG1` **p.1382 Reg 36.28**：`CBCPULSE` bits2:1（原文 "bit0 set ⇒ TEZ; bit1 set ⇒ TEP"）；
- `FHx_STATUS` p.1382（`CBC_ON` bit0 / `OST_ON` bit1）；§36.3.3.4 **p.1358-1359**（CBC 每周期清除/刷新、恢复点由 CBCPULSE 在 `D/UTEP`/`D/UTEZ` 决定、**同一故障事件 CBC/OST 二选一**）；`INT_ENA` p.1406（中断只设计）。

**实现**：仅 `fault_mode=1` 时写 `FHx_CFG0`（CBC 动作 force low + `F{op}_CBC`；若同对还用 `trip()/release()` 则加 `SW_OST`）与 `FHx_CFG1`（CBCPULSE）；不配置 CBC ⇒ **零写、既有产物逐字节不变**；`cbc_active()`/`fault_event()` 用 `l32i` 取位，可在值位置用；**同一故障事件由 `fault_mode` 强制二选一**（单测逐位断言 CBC 值里 OST 动作位全 0），`trip()/release()` 属软件事件可与 CBC 并存。
**失败用例（E8002 中文点名）**：`fault_mode=2`、`fault_cbc_pulse=3`、OST 模式下写 `fault_cbc_pulse`（只在 mode=1 生效）。
**Fault 中断 ⇒ 只设计 ✗**：语言层无外设事件/回调语法（`irq` 只绑芯片固定外设向量）；spec 提案：未来 `PwmPair.on_fault(fn)` 或只做轮询（本轮已提供 `cbc_active()/fault_event()/is_tripped()`），需先定事件类型/回调内可调用性/中断号绑定/优先级。
**证据**：`zl-cgen-xtensa` **220 passed**（+3 单测）、`xtensa_build` **30 passed**（+1 e2e：FH_CFG0 CBC 值、不误置 F0_OST、FH_CFG1=TEP、FAULT_DETECT、GPIO 路由、STATUS/FAULT_DETECT 读、零写、pulse=3 失败）；**既有产物 `cmp` 逐字节不变**；真板 ✗。

### 105.3 STM32 ADC datasheet 数值（task-88）—— 5 份 datasheet 全部取到并入库

| 芯片 | datasheet（封面版本） | `fADC` 上限 | 其它 |
| --- | --- | --- | --- |
| F401 | **DS9716** Rev 4 | 36 MHz（VDDA≥2.4V）/ 18 MHz（<2.4V）（p.106） | `tSTAB` 2/3 µs；**全本无 `tADCVREG_STUP`** ⇒ F4 无内部稳压器（与"无 ADCAL"一致）|
| F407 | **DS8626** Rev 5 | 36/18 MHz（p.132） | `tSTAB` 2/3 µs（p.133）|
| F411 | **DS10314** Rev 4 | 36/18 MHz（p.110） | `tSTAB` 2/3 µs（p.111）|
| G070 | **DS12766** Rev 2（**不是** DS12288） | Range1 35 / Range2 16 MHz（p.67） | `tADCVREG_STUP` max 20 µs、`tCAL` 2.35 µs/82 周期、`tSTAB` 2 周期（p.68）；VDDA<2.4V 需 `SYSCFG.BOOSTEN=1` |
| H743 | **DS12110** Rev 10 | rev Y：BOOST=1→36 / 0→20 MHz（p.168）；rev V：BOOST[1:0] 4 档 50/25/12.5/6.25 MHz（p.276） | `tADCREG_STUP` typ5/max10 µs、`tSTAB` 1 周期、`tCAL` 165010 周期 |

**实现决策（按"缺时钟事实"路径）**：5 颗的构建里都**没有 PCLK/HCLK 运行频率事实**（`chip.toml` 只有 `cpu_hz/max_sysclk_hz` 上限；`drivers.h` 无 `ZL_PCLK*`；无板级 `[clock]`）⇒ **精确分频 5 颗全部保持现状、产物不变**（脚本验证 5 个 `registers.c` 去注释后逐字相同），只把上限/依据/上板硬约束写进 SOURCE + 注释（F407 168 MHz+低 VDDA 组合无解；G070 Range2；H743 /4+BOOST=0 只在低主频合法）。
**未做 ✗**：按 PCLK 自动选 `ADCPRE`/`CKMODE`/`BOOST`（需板级 `[clock]` 或 `ZL_PCLK*` 事实）、**G070 `tADCVREG_STUP` 20 µs 等待**（缺 µs 延时依据，上板前必须补）、G070 VDDA<2.4V `BOOSTEN`、H743 BOOST/异步 ADCCLK/硅版本差异、线性度校准；**真板 ✗**。

### 105.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 108 ｜ zl-cgen-xtensa 220 ｜ zl-spec 4 ｜ zl-hir 42 ｜ zl-mir 20 ｜ zl-cgen 56 ｜ zl-cgen-avr 111+59 ｜ zl-pkg 58 ｜ zl-rt 10 ｜ zl-avr-sim 82
mcs51_build 23 ｜ xtensa_build 30
check-packages **145/66** ✓ ｜ check-assertions **2092 条 / 119 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**22 种类 / 27 配置 / 94 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 105.5 仍未做 / 未验证 ✗

- 8051：数组参数/`inout u8[]`/Buf、DATA 数组 u16 下标、u32 运行期下标、`u16` 数组参数、函数调用（无调用约定）、`I2c`/`Spi`/`Adc`/`Pwm`、UART2/3/4、接收中断、`PxPU` 强上拉、`Gpio.Exti`；
- MCPWM：**Fault 中断**（语言层事件语法缺失，只设计）、Capture/timer 同步、运行期改 hz·死区、输入脚语法（路线 A）；
- STM32 ADC：按 PCLK 自动分频/BOOST、G070 20µs 稳压等待、H7 异步 ADCCLK/线性度；
- 其它：`Frame` 内建记录、CAN 真机驱动、`Pwm` pending 方法、外设句柄形参在自研三后端；
- **真板验证 ✗**：所有波形/电平/急停/数组寻址/ADC 时钟行为只有宿主/sim/寄存器级证据。

---

## 106 批次·二十六（**不需要真板**）：**8051 用户函数/数组参数/`inout u8[N]` 缓冲视图** ＋ **STM32 ADC 时钟事实与编译期自动分频** ✅（2026-11-08）

### 106.1 8051 用户函数 + 数组参数 + inout 缓冲视图（task-92）—— 8051 最大缺口打通

**调研修正（重要）**：① ZL 用户函数数组形参**必须是具体长度 `u8[N]`**（`u8[]` 是 E1000 语法错）⇒ 缓冲视图的落地形态是 `inout buf: u8[N]`，长度编译期已知、只传基址；② **`inout` 在 MIR 里没有痕迹**（HIR 已按 inout 控制"数组形参可写"）⇒ 8051 IR 不需要 inout 标记；③ ZL **没有 `return` 关键字**（末表达式即返回值）。

**静态帧模型（无栈帧/重入，同既有"局部变量静态分配"口径）**：
- 形参槽/返回槽（`<fn>$<param>` / `<fn>$<ret>`）＋局部（`<fn>$<local>`）都在 **DATA 固定地址**，**命名空间隔离**；
- 调用 = 实参写形参槽 ＋ **`LCALL`(12)**；被调方 **`RET`(22)**；硬件栈只存返回地址（每层 2 B，SP=07H 向上，栈预算 41 B = 0x30−0x07；有 ISR 时预留 23 B ⇒ 各 ≤9 层）；
- **数组实参 = 16 位基址写槽**（`75 槽,#lo` / `75 槽+1,#hi`）；被调方 `MOV direct,direct`(85) 抄进 DPL/DPH 后走既有 MOVX 下标路径。

| 级别 | 内容 |
| --- | --- |
| L1 数组参数 | `fn fill(inout buf: u8[4])`、`fn sum(buf: u8[4]) -> u16` 落地；实参支持 `state` 数组、局部数组、**调用方自己的数组形参**（继续往下传）|
| L2 inout 缓冲视图 | `inout buf: u8[N]` 可写 + 返回长度（`take_line` 风格"写 2 字节 + 返回 2"真跑）；**方法级 `Uart.take_line`/`read_line` 未接线 ✗**（缺 `u16|Empty` 联合与行缓冲策略，本次只把"缓冲视图"原语做通）|
| L3 点名 ✗ | 函数返回数组（HIR E8002）、递归/环（HIR E7001 + lower 调用图双保险）、ISR 与主循环共用函数（重入）、调用深度超栈预算、**子表达式里的调用**（E8002 根位置限定）、多字节元素数组形参、DATA 数组作数组实参、数组字面量作缓冲、函数指针/句柄形参 |

**证据**：`zl-cgen-8051` **112 passed**（+4：`fill/sum` Exec8051 真跑（filler 把 buf 顶到 XDATA 0002H，断言 `75 槽 02/75 槽+1 00/12`、被调方 `85 槽 82`、`RET`、真跑 `XDATA[2..6]=[1,2,3,4]` 且 `sum=10`）、`inout` 写回长度、三层 `LCALL/RET` 嵌套、lower IR 形状+命名空间）；`mcs51_build` **25 passed**（+2 e2e：静态槽基址=3 的逐字节断言、inout 缓冲 2 次 `MOVX @DPTR,A`；并**修掉过期 e2e**：原"函数调用应点名"改为 5 个现在真正点名的构造——子表达式调用/`u32[N]` 形参/数组字面量缓冲/DATA 数组实参/递归 E7001）；**反空转**：删调用点"写基址槽"⇒两条测试红，`diff -q` 恢复逐字节相同；crate clippy 0、fmt 0、**workspace clippy 0**。

### 106.2 STM32 ADC 时钟事实 + 编译期自动分频（task-91）

**schema 结论（不改 schema）**：`[clock]`（`BoardClock{hse_hz,sysclk_hz,pll_input_div}`）是**板级事实**（仅 9 个板级包有、0 个 chip.toml 有）；`zl_pkg::Chip` 无 pclk/hclk 字段；运行频率经 `crates/zl/src/main.rs` 以 `-DZL_CLOCK_SYSCLK_HZ` 注入**每个编译单元（含 registers.c）**。⇒ **不把板级晶振写进芯片事实**；改用**已有** `[adc] max_clock_hz`（=fADC 上限）登记 + `drivers.h` 写芯片关系事实；`packages/board`/`zl-pkg`/`zl-spec` **零改动**。

**事实（5 颗，全带页号）**：F401/F407/F411 `max_clock_hz=36 MHz`（DS9716 p.106 / DS8626 p.132 / DS10314 p.110）+ `PCLK2=SYSCLK/1`（RM0368 p.104）；G070 `35 MHz`（DS12766 p.67）+ `PCLK=SYSCLK/1`（RM0444 p.178）；H743 `36 MHz`（DS12110 p.168/p.276）+ `adc_hclk=HCLK=SYSCLK/1`（RM0433 p.395）。新增测试 `adc_clock_facts` 锁死「chip.toml `max_clock_hz` == drivers.h `ZL_ADC_FADC_MAX_HZ`」。

**编译期自动选档**：有板级事实（`-DZL_CLOCK_SYSCLK_HZ`）时
- F4：`ADCPRE = ceil(PCLK2/fADC_max)`，在 `/2,/4,/6,/8` 取最小满足；
- G070：`CKMODE = ceil(PCLK/35 MHz)`，在 PCLK、/2、/4 取最小满足；
- H743：`CKMODE = ceil(adc_hclk/36 MHz)`，在 adc_hclk、/2、/4 取最小满足，且事实路径同时设 `ADC_CR.BOOST[1:0]=11`；
- **无解 ⇒ 编译期 `#error "E8002: ADC 时钟组合无解…"`**（F407@400 MHz、H743@480 MHz 两条失败用例）；实际选档验证：84 MHz→/4、168 MHz→/6、100 MHz→/4、G070 64 MHz→/2、H743 64 MHz→/2+BOOST=11。
- **无事实 ⇒ 保持保守分频**（F4 /8、G070 /2、H743 /4+BOOST=0），**5 颗改前后汇编 `diff` 逐字节相同**。

**证据**：`hal_stm32*` 8 target **20 条**（含事实路径 + 2 条失败用例 E8002）、`adc_clock_facts` 1；`zl-rt/zl-pkg/zl-spec` 58/10/4。**未做 ✗**：真 ELF HEX/e2e（这 5 颗无真实板级包，不编造板级晶振；事实路径用与 `zl build` 相同的 `-D` 宏真编 `registers.c` 覆盖）、VDDA 低档校验（无 VDDA 事实）、**G4 自动分频（缺 G4 datasheet 的 fADC 上限，没有出处不做）**、H743 异步 ADCCLK；真板 ✗。

### 106.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 112 ｜ zl-cgen-xtensa 220 ｜ zl-spec 4 ｜ zl-hir 42 ｜ zl-mir 20 ｜ zl-cgen 56 ｜ zl-cgen-avr 111+59 ｜ zl-pkg 58 ｜ zl-rt 10 ｜ zl-avr-sim 82
mcs51_build 25 ｜ xtensa_build 30 ｜ hal_stm32* 20（8 target）｜ adc_clock_facts 1
check-packages **145/66** ✓ ｜ check-assertions **2116 条 / 120 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（22 种类 / 27 配置 / 94 方法 / 25 内建）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 106.4 仍未做 / 未验证 ✗

- 8051：**函数返回数组**、多字节元素数组形参、多维数组、**子表达式里的调用**、ISR 与主循环共用函数（重入）、`Uart.take_line`/`read_line` 方法级接线、`I2c`/`Spi`/`Adc`/`Pwm`、UART2/3/4 与接收中断、`PxPU`、`Gpio.Exti`；
- STM32 ADC：真 ELF/板级事实、VDDA 低档校验、G4 自动分频（缺 datasheet fADC）、H743 异步 ADCCLK/线性度；
- MCPWM：Fault 中断（语言层事件语法缺失，只设计）、Capture/timer 同步、运行期改 hz·死区、输入脚语法；
- 其它：`Frame` 内建记录、CAN 真机驱动、`Pwm` pending 方法、外设句柄形参在自研三后端；
- **真板验证 ✗**：所有波形/电平/急停/数组寻址/函数调用/ADC 时钟行为只有宿主/sim/寄存器级/编译期证据。

---

## 107 批次·二十七（**不需要真板**）：**8051 `take_line` 行缓冲** ＋ **MCPWM timer 同步/相位**（Capture 只设计）✅（2026-11-08）

### 107.1 8051 `take_line` 行缓冲 + `rx_len`/`rx_dropped`（task-94）—— 8051 指令级行缓冲打通

**调研结论**：`spec/stdlib.json` 的 `Uart` 族里 **`take_line(inout u8[]) -> u16 | Empty` 才是行缓冲原语**（`rx_len()->u16`、`rx_dropped()->u32`、`read()->u8|Empty`、`flush(Duration)->Ok|Timeout`、`take_frame(inout u8[])->u16|Empty`、`clear_errors()`、`baud(u32)`）；**spec 里没有 `read_line`** ⇒ 8051 行缓冲只由 `take_line` 承担（如实记录，不虚构）。C 端真机档（`zl_rt_bare.c` `uart_drain()`/`zl_uart_take_line()`，`ZL_UART_LINE_MAX=32u`）策略被**逐条复刻**：
- 行缓冲 = 每实例 `u8 buf[32]` + `len/line_ready/rx_drop(u16 饱和)`；主上下文每拍**有界抽干**（≤64 B/拍）；
- 行结束：`b == '\n' || b == '\r'` 任一 ⇒ **`len > 0` 才置 ready**（空行不交付、`\r\n` 不多出空行）；
- 行满 32：**先置 ready 交付当前行，再丢该字节并 `rx_drop++`（饱和）**（不静默丢、不卡整行）；
- 交付：`n = min(len, cap)` 拷进目标缓冲、清缓冲、返回 n。

**实现**：
- 新 IR：`UartTakeLine { buf, len, flag }` / `UartRxLen` / `UartRxDropped`；`asm.rs` 加 `CJNE A,direct,rel`（PDF 389/印刷 p.367）。
- emit：`JNB RI`→`MOV A,SBUF`→**`CLR RI`（先读后清，与 `read()` 同序）**→`\n`/`\r` 判据→**XDATA 行缓冲**（`MOVX @DPTR,A`）；交付走 `CJNE A,direct` 拷贝循环（`MOVX` 读行缓冲/写目标）；行缓冲 `$rxline` 32 B XDATA + `$rxlen/$rxready/$rxdrop/$rxi/$rxn/$rxbyte` DATA，**只在用到行缓冲 API 时分配 ⇒ 不用者产物不变**。
- lower：`match take_line {…}` 的**语句位置与值位置**下译、`rx_len`/`rx_dropped` 右值、L3 点名（`take_frame`/`flush`/`clear_errors`/`baud`/`tx_dropped`/多串口实例同时行缓冲/DATA 目标缓冲/`take_line` 当语句用）。
- Exec8051：新增**接收字节队列**（`CLR RI` 后若有下一字节立刻再置 RI，才能一次注入多字节）与 `CJNE A,direct`。

**证据**：`zl-cgen-8051` **120 passed**（+8：4 条 Exec8051 真跑——`"AB\n"` ⇒ n=2/缓冲 AB/再取 Empty/`rx_len=0`；`"\nA\r\n"` ⇒ 空行不交付、CRLF 只算一次行尾、n=1(`A`)；只到 `"AB"` ⇒ 本次 Empty 且 `rx_len=2`（半行保留）；40×`'x'` 容量 32 ⇒ n=32、`rx_dropped=8`（**与 C 端口径逐字节一致**）；4 条 lower）；`mcs51_build` **27 passed**（+2 e2e：XDATA 40 B=32+8，逐字节 `75 98 50`/`30 98`/`E5 99`/`C2 98`/`B4 0A`/`B4 0D`/`B5`/`F0`/`E0`；L3 点名 3 条 E8002）；**反空转**：换行判据 `\n`→0x00 ⇒ 5 条红、漏行缓冲 `MOVX` 写 ⇒ 3 条真跑红，`diff -q` 恢复逐字节相同；crate clippy 0、fmt 0。**未做 ✗**：`take_frame`（C 端 `poll_frame` 本就恒 false）、`flush`/`clear_errors`/`baud`/`tx_dropped`、多实例、`read_line`（spec 无）、真板 ✗。

### 107.2 MCPWM timer 同步/相位（task-95）—— 相位只能在两个 timer 间产生

**spec（已落地）**：`PwmPair` 新增 config **`sync_group: u32`**（非 0 ⇒ 同组强制共用同一 PWM timer，组内第一对 = master 由其 TEZ 同步其余 slave；同组必须同模块、同 `hz`，否则 E8002）与 **`phase_ticks: u32`**（PT_clk tick，映射 `TIMERx_SYNC.PHASE` bits19:4；只对非 master 生效；1 tick = (PRESCALE+1)×6.25 ns（PWM_clk=160 MHz，p.1364）；须 < PERIOD）。`gen-stdlib` → **22 种类 / 29 配置 / 94 方法**。

**TRM 页号**：§36.3.2.4 **p.1338**（timer 间 sync_in/sync_out 链、相位锁定、同步时 prescaler 复位）；`TIMERx_SYNC` **p.1366 Reg 36.4**（`SYNCI_EN` bit0、`SYNC_SW` bit1、`SYNCO_SEL` bits3:2=0 sync_in / 1 TEZ / 2 TEP、`PHASE` bits19:4、`PHASE_DIRECTION` bit20）；`TIMER_SYNCI_CFG` **p.1372 Reg 36.14**（每 timer 3 位 `SYNCISEL`：1/2/3=其他 timer sync_out、4/5/6=GPIO 矩阵 SYNC）；外部 sync 信号 `pwm0_sync0/1/2_in`=160/161/162、`pwm1`=169/170/171（p.489，只设计）；Capture `CAP_*` **p.1401-1402**、§36.3.4 **p.1359-1361**、`pwm0_cap0/1/2_in`=166/167/168（p.489，只设计）。

**实现（关键设计决定）**：相位差**只能在两个 timer 之间产生**（同一 timer 上两对天然同相）⇒
- master（组内第一对）：`TIMERx_SYNC = SYNCO_SEL=TEZ`（每周期输出同步）；
- slave 且 `phase_ticks = 0`：**直接共享 master 的 timer**（省 timer、天然同相）；
- slave 且 `phase_ticks > 0`：占自己的 timer，写 `SYNCI_EN | PHASE<<4`，并在 `TIMER_SYNCI_CFG` 把该 timer 的 `SYNCISEL` 指到 master 的 sync_out（值 = master_t+1）。
**校验（E8002 中文点名）**：phase 无 sync_group、同组跨模块、同组 hz 不同、phase 写在 master、`phase_ticks ≥ PERIOD+1`、相位 slave 需要额外 timer 但模块 3 个 timer 已用完。**未配置 ⇒ 零写、既有产物 `cmp` 逐字节不变**。
**Capture ⇒ 只设计 ✗**：方案 A 新族 `PwmCapture`（推荐：1 捕获脚 + 边沿极性/预分频/SYNC 源 + 32 位时间戳读法，需先定 spec）vs B 扩展 `Timer.capture_edge` 芯片后端二实现（需对齐硬件捕获 32 位时间戳/边沿语义）vs C 本轮只做 Sync（已选）。
**证据**：`zl-cgen-xtensa` **223 passed**（+3）、`xtensa_build` **31 passed**（+1 e2e：同步组写 `0x000C/0x001C/0x0034` 且值 master=4/slave=1601/synci=8；普通两对零写；同组 hz 冲突 E8002）；真板 ✗。

### 107.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（Lead 顺手修掉 task-95 e2e 里一处多余 u32 cast）
zl-cgen-8051 120 ｜ zl-cgen-xtensa 223 ｜ zl-spec 4 ｜ zl-hir 42 ｜ zl-mir 20 ｜ zl-cgen 56 ｜ zl-cgen-avr 111+59 ｜ zl-pkg 58 ｜ zl-rt 10 ｜ zl-avr-sim 82
mcs51_build 27 ｜ xtensa_build 31
check-packages **145/66** ✓ ｜ check-assertions **2128 条 / 120 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**22 种类 / 29 配置 / 94 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 107.4 仍未做 / 未验证 ✗

- 8051：`take_frame`/`flush`/`clear_errors`/`baud`/`tx_dropped`、多串口实例行缓冲、`read_line`（spec 无）、`I2c`/`Spi`/`Adc`/`Pwm`、UART2/3/4 与接收中断、`PxPU`、`Gpio.Exti`、函数返回数组/子表达式调用/ISR 重入；
- MCPWM：**Capture**（新族 `PwmCapture` 需先定 spec）、外部 sync 输入（GPIO 矩阵路由）、`PHASE_DIRECTION`/up-down、Fault 中断（语言层事件语法）、运行期改 hz·死区；
- STM32 ADC：真 ELF/板级事实、VDDA 低档、G4 自动分频（缺 datasheet fADC）、H743 异步 ADCCLK/线性度；
- 其它：`Frame` 内建记录、CAN 真机驱动、`Pwm` pending 方法、外设句柄形参在自研三后端；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位同步行为只有宿主/sim/寄存器级证据。

---

## 108 批次·二十八（**不需要真板**）：**8051 UART 收尾** ＋ **MCPWM `PwmCapture` 新族** ＋ **STM32 G4 ADC 自动分频** ✅（2026-11-08）

### 108.1 8051 UART 收尾：`clear_errors` / `tx_dropped` / 运行期 `baud` / `flush`（task-97）

**调研（逐个读 C 端真机档 `zl_rt_bare.c`/`zl_rt.h`）**：
- `clear_errors()`：C 端真机档就是 **no-op**（硬件错误位由"读 SR 再读 DR"序列清）⇒ 8051 同口径**不产机器码**（不假清 `rx_dropped`）；
- `tx_dropped()`：C 端只在"没接驱动"时计数；8051 的写是**有界等 TI**、超时即丢 ⇒ 8051 口径 = 等 TI 超时的字节数（`$txdrop` u16 饱和 → u32 零扩展）；
- **`baud(u32)`（常量）**：8051 模式 1 运行期写 `TH1=TL1=重装值`，公式 `重装 = 256 − round(SYSclk/(16×baud))`（§16.3.6 印刷 p.555，与初始化同公式同 2% 容差）；等 TI 上界改为按**程序里出现过的所有波特率里最慢的那个**算（改速后不误超时）；变参/不可达/误差>2% ⇒ E8002；
- `flush(Duration)`：C 端真机档**恒 Timeout**（不做等待）；8051 写同步等 TI（没有后台发送队列）⇒ 清残留 TI 后返回 **Ok**（差异已在代码注释/报告注明）；
- `take_frame`：C 端 `poll_frame` **恒 false**（帧接收未实现）⇒ 8051 **E8002 点名**（如实写）。
**证据**：`zl-cgen-8051` **124 passed**（+4：baud/TH1-TL1 Exec 真跑、tx_dropped Exec 真跑+超时饱和自增结构、lower 形状/点名）；`mcs51_build` **29 passed**（+2 e2e：`75 8D 64`/`75 8B 64`/`C2 99`/`B4 FF` 逐字节；变参 baud、1 Bd 不可达 E8002）；**反空转**：改坏 TL1 重装值 ⇒ baud 测试红、`clear_errors` 误实现成产 `UartRxLen` ⇒ lower 测试红，恢复后逐字节相同。**未做 ✗**：`baud` 变参、`rx_errors`（spec pending）、UART2/3/4、多串口并发、真板 ✗。

### 108.2 MCPWM 硬件 Capture 新族 `PwmCapture`（task-98）—— 方案 A 落地

**spec（已落地）**：新种类 **`PwmCapture`**（`pins: 1`、`capabilities: ["capture"]`）：
- config：`edge`（必填；**1 = rising / 2 = falling / 3 = both**，映射 `CAPx_MODE` bits2:1：p.1402「bit0 set ⇒ falling、bit1 set ⇒ rising」）、`prescale`（1..=256，寄存器字段 = prescale−1）、`timer`（可选 0/1/2，让捕获定时器在同步事件装载相位、`CAP_SYNCI_SEL` = timer+1）；
- 方法：`read_ticks() -> u32`（32 位时间戳 `CAP_CHx_REG`）、`status() -> u32`（`CAP_STATUS` 的 `CAPx_EDGE` bits0-2：0 rising/1 falling）；
- **`read_and_clear()` 未做 ✗**（时间戳寄存器只读、`CAP_STATUS` 也只读 ⇒ 硬件无"清时间戳"语义，不造假方法；登记 pending）；
- `pinRoles` 加 `PwmCapture`（input、无上下拉）。`gen-stdlib` → **23 种类 / 32 配置 / 96 方法 / 25 内建**；`spec/stdlib.md` 写清"这是硬件边沿 + APB_CLK tick 时间戳"，与既有 `Timer.Capture`（轮询毫秒/微秒）区分。

**TRM 页号**：§36.3.4 **p.1359-1361**（32 位捕获定时器 APB_CLK 计数、输入预分频 1..256、边沿/软件触发、`CAP_SYNCI_EN` 时按 `CAP_TIMER_PHASE` 重载）；`CAP_TIMER_CFG(0x00E8)` **p.1401**（`CAP_TIMER_EN` bit0、`CAP_SYNCI_EN` bit1、`CAP_SYNCI_SEL` bits4:2、`CAP_SYNC_SW` bit5）；`CAP_TIMER_PHASE(0x00EC)` **p.1401**；`CAP_CHx_CFG(0x00F0/0x00F4/0x00F8)` **p.1402-1403**（`CAPx_EN` bit0、`CAPx_MODE` bits2:1、`CAPx_PRESCALE` bits10:3=prescale−1、`CAPx_IN_INVERT` bit11、`CAPx_SW` bit12）；时间戳 `CAP_CHx_REG(0x00FC/0x0100/0x0104)` **p.1403**（只读）；`CAP_STATUS(0x0108)` **p.1404**；GPIO 输入信号 `pwm0_cap0/1/2_in`=**166/167/168**、MCPWM1=**175/176/177**（p.489）；`GPIO_FUNC{signal}_IN_SEL_CFG = 0x0154+4·signal` **p.507**；IO_MUX 输入 **p.514**。

**实现**：按声明顺序 **module=i/3、channel=i%3**（最多 2 模块 × 3 通道 = 6，超出 E8002）；仅配置时写：SYSCON 开时钟/复位 → `CAP_TIMER_CFG`（模块级一次，含可选 `SYNCI_EN|SYNCI_SEL`）→ 每通道 `CAP_CHx_CFG` → GPIO 矩阵输入路由 `(1<<7)|gpio` → IO_MUX 输入使能；`read_ticks()`/`status()` 用 `l32i`；校验 `edge` 必填且 ∈{1,2,3}、`prescale` 1..=256、`timer` 0/1/2 且**同模块捕获必须同一 timer**、引脚可路由、最多 6 个；C 后端新增 `PwmCapture` **声明级 E8002**（`spec_c_templates_match_runtime_header` 把 `PwmCapture` 与 `PwmPair` 一起登记为"C 后端声明级拒绝"）。
**证据**：`zl-cgen-xtensa` **226 passed**（+3）、`xtensa_build` **32 passed**（+1 e2e：`CAP_TIMER_CFG=7`/`CAP_CH0_CFG=27` 字面池、GPIO 路由地址与值、IO_MUX 值、`l32i CAP_CH0(0x00FC)`/`CAP_STATUS(0x0108)`、普通程序零写、edge=0 E8002）；**既有产物 `cmp` 逐字节不变**；真板 ✗。

### 108.3 STM32 G4 ADC datasheet + 自动分频（task-99）

- **datasheet 全部取到并入库**：**G431 = DS12589 Rev 6（Oct 2021）**、**G474 = DS12288 Rev 5（Oct 2020）**（task-88 的"DS12288 猜测"这次封面确认是 G474）；RM0440 Rev 9 用于时钟页号核对。
- **G4 ADC 电气事实**：`fADC` **Range 1 单 ADC = 60 MHz**（Range 2 = 26 MHz；全 ADC 单端 52/42 MHz、差分 56 MHz —— G431 p.118 Table 60 / G474 p.139 Table 66）；`tSTAB` = 1 转换周期、`tCAL` = 1.93 µs/116 周期 @60 MHz、**`tADCVREG_STUP` max 20 µs**（G431 p.119 / G474 p.140）；**G4 的 `ADC_CCR` 没有 BOOST 位**（DS 里的 BOOST 是 SYSCFG 的 analog switch booster，VDDA<2.4V 需 `BOOSTEN`）。时钟关系：`adc_hclk = HCLK = SYSCLK/1`（RM0440 p.279/290），CKMODE `01/10/11 = /1,/2,/4`（p.596-597/p.707）。
- **实现**：G431/G474 `chip.toml` 补 `[adc] max_clock_hz = 60_000_000`；`drivers.h` 写 `ZL_ADC_FADC_MAX_HZ=60000000u` + `ZL_ADC_HCLK_DIV=1u`（芯片级关系，不写板级晶振）；`registers.c` 编译期 `CKMODE = ceil(adc_hclk/60MHz)` 在 `01/10/11` 取最小满足、连 `/4` 都超 ⇒ `#error "E8002: ADC 时钟组合无解…"`；**无事实 ⇒ 保持 task-68 的 `CKMODE=01`，两芯片汇编 `diff` 逐字节相同**；`adc_clock_facts` 扩到 **7 颗**锁死 chip.toml/drivers.h 一致；实测（假设 170 MHz 板级事实）⇒ **CKMODE=11（/4）= 42.5 MHz**。
- **证据**：`hal_stm32*` 8 target **24 条**全过（G431 39/39、G474 60/60 默认+事实两套；失败用例 300 MHz ⇒ 编译期 E8002）；**未做 ✗**：多 ADC 同时/双 ADC 同步的 fADC 分支（52/42/56 MHz）、G4 异步 ADC 时钟、VDDA<2.4V `BOOSTEN`、**`tADCVREG_STUP` 20 µs 等待（上板前必须补）**、真 ELF e2e、真板 ✗。

### 108.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 124 ｜ zl-cgen-xtensa 226 ｜ zl-spec 4 ｜ zl-hir 42 ｜ zl-mir 20 ｜ zl-cgen 56 ｜ zl-cgen-avr 111+59 ｜ zl-pkg 58 ｜ zl-rt 10 ｜ zl-avr-sim 82
mcs51_build 29 ｜ xtensa_build 32 ｜ hal_stm32* 24（8 target）
check-packages **145/66** ✓ ｜ check-assertions **2141 条 / 120 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 32 配置 / 96 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 108.5 仍未做 / 未验证 ✗

- 8051：`baud` 变参、`rx_errors`、UART2/3/4、多串口并发、`take_frame`、`I2c`/`Spi`/`Adc`/`Pwm`、函数返回数组/子表达式调用/ISR 重入；
- MCPWM：`read_and_clear`（硬件不可清）、Capture 中断/回调（语言层无事件语法）、`CAPx_SW` 软件触发、外部 SYNC 输入、`CAP_TIMER_PHASE`、`CAPx_IN_INVERT`、Fault 中断、运行期改 hz·死区；
- STM32 ADC：多 ADC 同时 fADC 分支、G4 异步时钟、VDDA<2.4V BOOSTEN、`tADCVREG_STUP` 20 µs 等待（G070/G4 上板前必须补）、真 ELF e2e、H743 异步；
- 其它：`Frame` 内建记录、CAN 真机驱动、`Pwm` pending 方法、外设句柄形参在自研三后端；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/ADC 时钟行为只有宿主/sim/寄存器级/编译期证据。

---

## 109 批次·二十九（**不需要真板**）：**STM32 ADC 稳压建立等待** ＋ **8051 硬件 I²C probe** ＋ **`Pwm` set_raw/enable/disable** ✅（2026-11-08）

### 109.1 STM32 G070/G4 ADC `tADCVREG_STUP` 20 µs 等待（task-101）—— 校准前置补上

**调研结论**：仓库 `busy_wait_us` 的真机档要求芯片包提供 `zl_delay_us`，而 G070（Cortex-M0+ **无 DWT CYCCNT**）/G431/G474 都没有 ⇒ **不引入假 delay**，选**方案 B（编译期换算忙等）**：
- `drivers.h` 给 `ZL_ADC_VREG_STUP_US 20u`；`registers.c` 在 **`ADVREGEN=1` 之后、`ADCAL` 之前**调用 `ZL_ADC_VREG_WAIT(a)`：
  * **有板级时钟事实**（`-DZL_CLOCK_SYSCLK_HZ`，由板级 `[clock]` 注入每个编译单元）⇒ 真忙等 `n ≈ (20µs × f_SYSCLK)/4000` 次 volatile 迭代（≈4 周期/迭代；**近似**但迭代数随主频线性放大 ⇒ 任意 ≤ 芯片上限主频下都 ≥20µs 量级；G070@64 MHz = 320 次、G4@170 MHz = 850 次）；
  * **无板级时钟事实** ⇒ 宏空展开，**旧路径产物逐字节不变**，风险（校准可能无效，上板前必须给板级 `[clock]`）在 SOURCE 点名。**没有选 `#error E8002`**（会让所有现有无板级时钟的构建直接失败，与"无事实路径逐字节不变"冲突）。

**页号（实抽，顺序+数值都有直接出处）**：RM0444 §15.3.2 **p.344** 原文 "The software must wait for the ADC voltage regulator startup time (tADCVREG_STUP) before launching a calibration or enabling the ADC"（+ 校准流程 p.346）；RM0440 Rev 9 §21.4.6 **p.603** 步骤 3 "Wait for the startup time…" + §21.4.8 **p.605** 第 1 步；数值 **`tADCVREG_STUP` max 20 µs**（G070 DS12766 Rev 2 **p.68** Table 52 / G431 DS12589 Rev 6 **p.119** Table 60 / G474 DS12288 Rev 5 **p.140** Table 66；无 typ/min ⇒ 取上界）。

**证据**：夹具 G070 **25** / G431 **40** / G474 **61** pass（默认/事实两套；事实断言"**ADVREGEN=1 且 ADCAL 尚未置位时**有等待调用"= 顺序正确，假 hook 记录 CR 位）；事实路径预处理可见等待循环；**无事实路径三颗汇编 `diff` 逐字节相同**；新增 guard 测试 `adc_clock_facts::g0_g4_vreg_stup_wait_is_ordered_and_risk_is_documented` 锁死「`ZL_ADC_VREG_STUP_US 20u` + `ADVREGEN < WAIT < ADCAL` 顺序 + SOURCE 风险点名」防回归。**未做 ✗**：精确周期级校准、VDDA<2.4V `BOOSTEN`、异步 ADC 时钟、真板 ✗。

### 109.2 8051 硬件 I²C（task-102）—— 先取证再选路：硬件 I²C，L1 `probe` 落地

**取证（STC8H 手册，印刷页 = PDF 页 − 22）**：**STC8H 有硬件 I²C**（§21 印刷 **p.735**）；寄存器表 `I2CCFG=FE80H / I2CMSCR=FE81H / I2CMSST=FE82H / I2CSLCR=FE83H / I2CSLST=FE84H / I2CSLADR=FE85H / I2CTXD=FE86H / I2CRXD=FE87H / I2CMSAUX=FE88H`（**p.736**）；速度公式 `FOSC/2/(MSSPEED*2+4)`（**p.737**）；`MSCMD` 命令 0001=START/0010=send/0011=收 ACK/0100=recv/0101=发 ACK/0110=STOP/1001/1010/1011/1100 组合（**p.738-739**）；`I2CMSST`（B7=MSBUSY、B6=MSIF、B1=MSACKI=0 表示 ACK、B0=MSACKO，**p.739-740**）；引脚切换 `P_SW2.I2C_S`（缺省 SCL=P1.5/SDA=P1.4，**p.735**）；**手册明确两条缺口**：发送 START 后**不进行仲裁**、SCL 停在低电平时**不做超时检测**（p.735）⇒ 真机也报不出 `ArbitrationLost`/`Timeout`。**选路理由**：硬件路径寄存器/命令/状态/速度公式全有页号级出处；软件模拟只能引 NXP UM10204（仓库无页级副本，证据更弱）；Exec8051 只需扩 XFR 窗口 + 命令级状态机（约 +180 行），成本低于 GPIO 位级从机模型。

**实现**：L1 `probe(addr7)` ✓ —— 新增 IR `Stmt::I2cProbe`，`emit` 展开 **EAXFR=1 → I2C_S 选脚 → `I2CCFG`(ENI2C|MSSL|MSSPEED) → MSCMD=START → 等/清 MSIF → I2CTXD=addr<<1 → MSCMD=1010（发送+收 ACK）→ 读 MSACKI（0=ACK）→ MSCMD=STOP**；`MSSPEED` 在下译期按板级 `[clock]` 与 `speed` 用 p.737 公式算，**不整除/超 6 位/缺板级时钟 ⇒ E8002 点名**（不猜 FOSC）。
**证据**：`zl-cgen-8051` **125 passed**；Exec8051 扩 **XFR 窗口 + 硬件 I²C 命令级模型**（写 `I2CMSCR` 即时完成：置 MSIF、START 进地址阶段、0x0A 在地址阶段比对从机地址并写 MSACKI；**时序不建模**，如实登记；协议判定与真机一致）；单测真跑三种注入（应答 ⇒ 1 / 无器件 ⇒ 0 / **故意 NACK ⇒ 0**，反空转自检）并断言寄存器序列字节 `43 BA 80`/`90 FE 80/FE86/FE81`/`20 E6`；`mcs51_build` **31 passed**（+2 e2e：临时板级 `[clock]` 24 MHz 的 HEX↔bin 逐字节 + XFR 序列可查；`write`/条件位置点名）。**未做 ✗**：`write`/`read`/`write_read`（返回四变体联合，8051 IR 无 union/match 表示；且硬件不仲裁/不超时）、多主机/从机/10 位地址/SMBus、`if bus.probe(…)`（要求先 `let`）、真板 ✗。

### 109.3 `Pwm` 族 pending 方法：`set_raw` / `enable` / `disable`（task-103）—— `hz` 保留 pending

**spec（已落地）**：`Pwm.methods` 从 `[set]` → **`[set, set_raw, enable, disable]`**：
- `set_raw(raw: u16)`：**直接写比较寄存器值**、范围 `0..=TOP`；**常量越界 ⇒ 后端 `E4001`**（note 写有效范围）；**运行期越界 ⇒ trap**（AVR `CP/CPC` 比较 + `RJMP .` 自旋，与除零同一出口），**不夹取、不静默截断**；
- `enable()`：恢复输出门控、**不改变比较值**；从未 `set`/`set_raw` ⇒ 0%（比较值=复位 0）；
- `disable()`：输出断开、引脚回到 **GPIO 物理低**（与 `invert` 无关）、比较值保留；
- **`set` 的 C 模板保持原样**（`zl_pwm_set({handle}, (u8){0})`——曾被重写时漏掉 `(u8)` 强转，`emits_complete_host_program` 抓住并恢复 ⇒ 既有宿主产物不变）；
- `Pwm.pending` 4 → **仅 `hz`**，并**新增 `Pwm.pendingNotes.hz`**（运行期改频要重算 prescaler/TOP 并按新周期重量化占空；AVR Timer0/2 8 位 TOP、Timer1 受 ICR1 约束；真板未验证 ✗；建议重新声明 periph）；`PwmPair` 4 项 pending 全部保留（`enable/disable` 已被 `trip()/release()` 覆盖、`set_raw` 要双通道 API）。
**实现**：C 宿主 `zl_pwm_set_raw/enable/disable` 假模型 + 轨迹（`zl: pwm[h] set_raw=… / enabled=1 (raw=…) / enabled=0 (physical low)`），**不假装波形**；**C 真机档 3 方法 `E8002` 点名**（`zl_pwm_hook(int,u8)` 只有 percent 入口，真机 hook 未做，不留 undefined symbol）；**AVR**：`set_raw` 常量 ⇒ E4001（note 含 0..=TOP）、运行期 CP/CPC + `0xCFFF` 自旋；`enable` 置 COM（invert ⇒ 0b11）+ DDR；`disable` 清 COM + `pwm_emit_port_level(...,0)` 保证物理低；Timer1 `OCR` 高字节先写（§15.3 p.91-93）；**Xtensa（LEDC）3 方法显式 `E8002`**（需 per-handle `DUTY_RES` 状态，如实说明）；方法分派重构（set u8 / set_raw u16 / 无参各走各校验）。
**证据**：`zl-cgen-avr` **115 passed**（+4 单测：`set_raw(4000)` ⇒ OCR1A 0x0F/0xA0 + COM 0x80 + DDRB；Timer0 `set_raw(300)` ⇒ E4001 note 含 300/255；`set→disable→enable` ⇒ TCCR1A RMW 3 次 + COM 立即数 0x80/0x00 + `CBI PORTB,1`；运行期越界 ⇒ CP/CPC + `0xCFFF`；`semantics.rs` 13 条 PWM 回归全绿）；`avr_build` **18 passed**（+2 e2e：真构建解码断言 OCR1A=0x0FA0/COM 0x80/`CBI PORTB,1`；`set_raw(300)` 构建失败含 E4001+255）；`pwm_gate` **3 passed**（C 宿主 `--run` 轨迹逐条；C 真机档 E8002；`Pwm.hz(2000)` ⇒ E2001 + pending 原因）；**反空转**：`disable` 的 COM 改 0b10 ⇒ `pwm_enable_disable_gate_output_and_drive_low` 红，还原绿；**不调用新方法时产物与改动前一致**（既有逐字机器码断言全绿）。**未做 ✗**：`hz`（pending）、`PwmPair` 三项、C 真机/Xtensa 三方法、真板 ✗。
**附带修**：`zl-rt` 的 `bare_runtime_covers_host_interface` 因宿主新增 3 个 PWM 接口变红 ⇒ 按先例加入 `ELSEWHERE_IS_FINE`（真机档 cgen 已 E8002 ⇒ 不会链接），`zl-rt` **10 passed**；workspace clippy 3 条（多余括号/多余 `as u8`/单元素循环）修掉。

### 109.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-rt 10 ｜ zl-cgen-8051 125 ｜ zl-cgen-avr 115 ｜ zl-cgen 56 ｜ zl-spec 4 ｜ zl-hir 42 ｜ zl-mir 20 ｜ zl-cgen-xtensa 226 ｜ zl-pkg 58 ｜ zl-avr-sim 82
mcs51_build 31 ｜ avr_build 18 ｜ xtensa_build 32 ｜ pwm_gate 3 ｜ host_e2e 31 ｜ hal_stm32* 24 ｜ adc_clock_facts 2
check-packages **145/66** ✓ ｜ check-assertions **2162 条 / 121 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 32 配置 / 99 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 109.5 仍未做 / 未验证 ✗

- 8051：I²C `write`/`read`/`write_read`（需 8051 IR 的 union/match 表示）、多主机/从机/10 位地址/SMBus、`baud` 变参、`rx_errors`、UART2/3/4、多串口并发、`I2c` 条件位置、`Spi`/`Adc`/`Pwm`、函数返回数组/子表达式调用/ISR 重入；
- MCPWM：Capture 中断/回调（语言层事件语法缺失）、`CAPx_SW`、外部 SYNC、`CAP_TIMER_PHASE`、`CAPx_IN_INVERT`、Fault 中断、运行期改 hz·死区；
- Pwm：`hz`（pending）、`PwmPair` `set_raw`/`enable`/`disable`（pending）、C 真机档/Xtensa 三方法（E8002 点名）；
- STM32 ADC：精确周期级 tADCVREG_STUP 校准、多 ADC/双 ADC fADC 分支、G4 异步时钟、VDDA<2.4V BOOSTEN、真 ELF e2e、H743 异步；
- 语言层：`Frame` 内建记录、外设句柄形参在自研三后端、8051 IR union/match；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/ADC 时钟/I²C 协议行为只有宿主/sim/寄存器级/编译期证据。

---

## 110 批次·三十（**不需要真板**）：**8051 I²C write/read（union tag 最小子集）** ＋ **STM32 真实 `zl_delay_us`** ＋ **`PwmPair` set_raw/enable/disable** ✅（2026-11-09）

### 110.1 8051 I²C `write`/`read`/`write_read` + union tag 最小子集（task-105）

**union 方案（最小子集）**：8051 IR **不做** `zl_any`（tag+payload），只做 **1 字节 tag + 无载荷变体**：
- MIR 的 union 值在 8051 里就是 `u8` tag；`match` 降成 **If 链**（`tag == 变体下标`，下标 = MIR `UnionDef` 声明序，与 `Ok|Nack|Timeout|ArbitrationLost` 一致）；
- 判别式支持：语句位置 `match bus.write(…) {…}`、`let r = …` 后 `match r`、直接 `match bus.read(…)`；**带载荷变体 / `match` 值位置 / `if bus.write(...)` 条件位置 ⇒ E8002 点名**（先 `let` 再 `match`）。

**实现**：`I2cWrite`（START → `addr<<1`(W) → 逐字节 `I2CTXD` + MSCMD=1010（发送+收 ACK）→ 任一 NACK ⇒ `Nack`、否则 `Ok` → STOP）、`I2cRead`（`addr<<1|1`、MSCMD=1011 收 ACK / 末字节 1100 收 NAK、读 `I2CRXD` 进 `inout u8[]`）、`I2cWriteRead`（写阶段 → **重复 START**（MSCMD=0001 忙时触发，§21.3.2 p.738）→ 读阶段 → STOP）；`asm.rs` 加 `INC A`（0x04）；长跳转用 `LJMP`。
**`Timeout`/`ArbitrationLost` 永不返回**：STC8H 手册 §21 **p.735** 明确「发送 START 后不进行仲裁」「SCL 停在低电平时不做超时检测」⇒ 硬件报不出这两变体（**不是假实现**，已在 spec/SOURCE 点名）。
**证据**：`zl-cgen-8051` **126 passed**；Exec8051 真跑（ACK ⇒ Ok；**从机 NACK ⇒ Nack**（反空转：忽略 MSACKI 必红）；地址不匹配 ⇒ Nack；read 注入 `[0x12,0x34]` 逐字节读回；write_read 写 0xC3 读回 0x77）；`mcs51_build` **32 passed**（+1 e2e：write+read+write_read+match 真构建，HEX↔bin 逐字节，HEX 里断言 `90 FE 80/FE86/FE87`、`65`（XRL tag 比较）、`60`（JZ）、`75 addr 00/01`（Ok/Nack tag 写回））。**未做 ✗**：union 带载荷/值位置 match/条件位置、多主机/从机/10 位地址/SMBus、Exec8051 时序不建模、真板 ✗。

### 110.2 STM32 真实 `zl_delay_us`（SysTick/DWT）+ ADC 稳压等待精确化（task-106）

**延时基**：M4/M7（F401/F407/F411/G431/G474/H743）用 **DWT CYCCNT**（`DEMCR.TRCENA` + `DWT_CTRL.CYCCNTENA`，RMW 不动其它位；懒初始化并**验证计数器真的在走**否则 `zl_panic`；块 ≤1000µs 防 u32 溢出/回绕）；M0+（G070，**无 DWT CYCCNT**）用 **SysTick 的 VAL 递减计数**（只读 CTRL/LOAD/VAL，不改配置/不碰中断；VAL 差值累加 + 回绕补 `LOAD+1`）。**cgen/zl-rt 零改动**（既有 `zl_busy_wait_us → zl_delay_us` glue 机制已够，`zl_rt.h` 契约不变）。

**契约与主频依赖（关键）**：`zl_delay_us(n)` = 忙等**至少** n µs、`n=0` 立即返回、不推进调度时基/不依赖中断；`ZL_DELAY_CPU_HZ` 优先取板级 `[clock]` 注入的 `ZL_CLOCK_SYSCLK_HZ`，**无板级事实时取复位 HSI**（F4 16 MHz RM0368 **p.46**；G0 16 MHz RM0444 **p.79**；G4 16 MHz RM0440 **p.104**；H7 64 MHz RM0433 **p.385**）⇒ **无事实也准确**（无时钟配置时 CPU 就是 HSI），更高时钟只会偏长（安全方向）。

**ADC 等待替换**：`ZL_ADC_VREG_WAIT(a)` 从 task-101 的"SYSCLK 换算忙等（无事实**不等待**）"改为**无条件** `zl_delay_us(ZL_ADC_VREG_STUP_US)`（20µs 真实延时），ADVREGEN 后/ADCAL 前一定等——**不再依赖板级 `[clock]`**；这是对 task-101 登记风险（"无事实 ⇒ 校准可能无效"）的行为修正，旧近似循环函数删除。

**页号**：PM0214 Rev10 **p.246**（M4 SysTick 寄存器）、PM0223 **p.70-71**（M0+ SysTick）、RM0368 p.92/p.46/p.813-814、RM0444 p.160/p.79、RM0440 p.436-437/p.104/p.2103-2104、RM0433 p.752-753/p.3202-3203/p.3215/p.385；**DWT 寄存器地址证据 = ARMv7-M 架构参考手册/CMSIS（与既有 F103 包同源；H7 另有 RM0433 p.3202-3203 佐证），证据等级已在 SOURCE 标注**；F407/F411 的 RM0090/RM0383 无 PDF ⇒ 借同族 RM0368 页号并标注。
**证据**：夹具 G070 **26** / G431 **41** / G474 **62**（假计数器断言：参数=20、ADVREGEN 后/ADCAL 前、假计数器前进 ≥ 20µs × CPU_HZ）；新 e2e `busy_wait_stm32` **3**（F401 M4F / G070 M0+ / H743 M7 真构建，生成 C 含 `void zl_busy_wait_us(u32 us) { zl_delay_us(us); }`、无 `#error`、**ELF 真链接成功**）；guard 测试 `stm32_delay_us_and_adc_vreg_wait_are_pinned` 锁 7 包声明/实现/ADC 顺序/等待体。**未做 ✗**：真板延时精度实测、`zl_chip_us_now`/`us_now`（仍 cgen 点名）、低功耗模式下 DWT/SysTick 停走、PM0253 未取到、真板 ✗。

### 110.3 `PwmPair.set_raw(a,b)` / `enable()` / `disable()`（task-107）

**spec（已落地）**：`PwmPair` 从 pending 提升 3 个方法：
- **`set_raw(a: u32, b: u32)`**——双通道取舍 **A**：互补对必须同时给 A/B 两个比较值（Xtensa `GENx_TSTMP_A/B` 是**独立**寄存器，TRM **p.1374-1375**，A=0x0040、B=0x0044）；选项 B（两方法有中间态危险）与 C（单值表达不了非对称死区）不采用；常量范围 **`0 ≤ a < b ≤ PERIOD`** 越界 ⇒ **E4001**；运行期越界 ⇒ trap；**先求值 a、b 再依次写 A/B**（无单路中间态）；
- **`disable()` / `enable()`**——常规安全关断/恢复；**与 `trip()/release()` 的区别只在语义**（trip=故障路径）；硬件都不能用 `GENx_FORCE` 连续强制（互补对下让 xA 低会让 B 反相变高，不安全），所以 `disable` 复用故障处理器的**软件 one-shot**（翻转 `FHx_CFG1.FORCE_OST` ⇒ A/B 强制低并锁存），`enable` 给 `CLR_OST` 上升沿恢复（TRM p.1358-1359/p.1381/p.1382）；
- `hz` 继续 pending（`Pwm` 同样 pending；PwmPair 还有死区/PERIOD 约束）。`gen-stdlib` → **23 种类 / 32 配置 / 102 方法**。
**Lead 修复**：task-107 报告登记"`disable()` 依赖 `FHx_CFG0` force-low 动作被初始化，而初始化条件只看 trip/release ⇒ 只用 disable/enable 的程序不会写 `FHx_CFG0`（静默不生效）"——Lead 把 `disable`/`enable` 也计入 `needs_fault` 初始化条件（1 处改动），`zl-cgen-xtensa` **227**、`xtensa_build` **33** 复验通过。
**证据**：crate 单测（`set_raw(100,4000)` 写 TSTMP_A=100/TSTMP_B=4000（偏移 0x0040/0x0044）；`set_raw(4000,100)` ⇒ E4001；`disable();enable()` 对 `FH0_CFG1` 写序列 `[FORCE_OST, FORCE_OST, FORCE_OST|CLR_OST]`）；`xtensa_build` **33**（+1 e2e：A/B 时间戳 `s32i` + `FH0_CFG1` 写；只 `set()` 的程序 TSTMP_A 零写）；既有产物不变；真板 ✗。

### 110.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（Lead 修 cgen-xtensa 3 条 let-else、xtensa_build 1 条多余 cast）
zl-cgen-8051 126 ｜ zl-cgen-xtensa 227 ｜ zl-cgen-avr 115 ｜ zl-cgen 56 ｜ zl-spec 4 ｜ zl-hir 42 ｜ zl-mir 20 ｜ zl-rt 10 ｜ zl-pkg 58 ｜ zl-avr-sim 82
mcs51_build 32 ｜ xtensa_build 33 ｜ hal_stm32* 24 ｜ busy_wait_stm32 3 ｜ adc_clock_facts 2
check-packages **145/66** ✓ ｜ check-assertions **2178 条 / 122 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 32 配置 / 102 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 110.5 仍未做 / 未验证 ✗

- 8051：I²C union 带载荷/值位置 match/条件位置、多主机/从机/10 位地址/SMBus、`baud` 变参、`rx_errors`、UART2/3/4、**Spi/Adc/Pwm**、函数返回数组/子表达式调用/ISR 重入；
- MCPWM：Capture 中断/回调（语言层事件语法缺失）、`CAPx_SW`、外部 SYNC、`CAP_TIMER_PHASE`/`IN_INVERT`、Fault 中断、运行期改 hz·死区；
- Pwm：`hz`（pending）、C 真机/Xtensa 三方法（E8002 点名）；
- STM32 ADC：多 ADC fADC 分支、G4 异步时钟、VDDA<2.4V BOOSTEN、真 ELF e2e；`us_now` 未实现；
- 语言层：`Frame` 内建记录、外设句柄形参在自研三后端、8051 IR union 带载荷；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C 协议/延时精度只有宿主/sim/寄存器级/编译期证据。

---

## 111 批次·三十一（**不需要真板**）：**8051 硬件 SPI** ＋ **STM32 `zl_chip_us_now`** ＋ **`CanFrame` 内建记录 / `Can.recv()`** ✅（2026-11-09）

### 111.1 8051 硬件 SPI 主机（task-109）—— 先取证再选路：硬件 SPI

**取证（STC8H 手册，印刷页 = PDF 页 − 22）**：**STC8H 有硬件 SPI**（§20 印刷 **p.713**）；寄存器是**直接 SFR**（不是 XFR）：`SPSTAT=CDH`（B7=SPIF、B6=WCOL，**写 1 清**）、`SPCTL=CEH`（B7=SSIG、B6=SPEN、B5=DORD、B4=MSTR、B3=CPOL、B2=CPHA、B1:B0=SPR）、`SPDAT=CFH`（**p.713-715**）；主机模式 `SSIG=1（忽略 SS）+ MSTR=1 + SPEN=1`（**p.716-718**）；速度表 `SPR`：SYSclk/4、/8、/16、/32（**p.714**；`SPR=11` 在 B/C/D 版本是 /2 快速 SPI——芯片包未声明版本 ⇒ `hz` 低于 SYSclk/16 时点名不猜）；功能脚切换 `P_SW1.SPI_S`（**p.713**，00 ⇒ SS=P1.2/MOSI=P1.3/MISO=P1.4/SCLK=P1.5）；引脚模式 p.327。**选硬件 SPI 理由**：直接 SFR 比 I²C 的扩展 SFR 简单；Exec8051 只需命令级模型（写 `SPDAT` = 完成一字节、置 SPIF、从注入队列取 MISO）；GPIO 模拟要引 SPI 时序规范（仓库无页级出处）。

**spec 实际方法（如实修正任务描述）**：`Spi` 族只有 **`write(in u8[])`** 与 **`transfer(in u8[], inout u8[])`**（都返回 `()`；**没有 `read`/`write_read`**）。
**实现**：write（`SPI_S` 选脚 → MOSI/SCLK 推挽、MISO 高阻 → `SPCTL=SSIG|SPEN|MSTR|DORD0|CPOL|CPHA|SPR` → 清 `SPSTAT`（W1C）→ 逐字节 `SPDAT` → 等 SPIF → 写 1 清）、transfer（同套逐字节收发 + 读 `SPDAT` 写回 `inout u8[]`，长度取两缓冲较短）。
**未做 ✗**：从机模式、SPI DMA（DMA 外设另有章）、片选自动管理（语言层无 CS，用普通 Gpio）、多主机、非 8 位帧、`SPR=11` 快速 SPI（版本未声明）、真板 ✗。
**证据**：`zl-cgen-8051` **127 passed**；Exec8051 扩 SPI SFR 模型（写 `SPDAT` 记 MOSI+取 MISO+置 SPIF、`SPSTAT` W1C、**SPIF 未清读 SPDAT 返回 0xFF** 的反空转设计）；单测真跑（`spi_sent` 逐字节顺序、注入 MISO 后 rx 逐字节、形状字节 `75 CE D2`/`F5 CF`/`E5 CD`/`30 E7`/`75 CD 80`/`E5 CF`）；`mcs51_build` **34 passed**（+2 e2e：write+transfer 真构建，HEX 逐字节 `53 A2 F3`/`75 CE D2`/`F5 CF`/`E5 CF`/`E5 CD`/`30 E7`/`75 CD 80`/`43 92`/`53 91`；数组字面量 E8002）。

### 111.2 STM32 7 包 `zl_chip_us_now()`（task-110）—— `us_now()`/`us_since()` 真机档可用

**方案**：M4/M7（F401/F407/F411/G431/G474/H743）**复用 `zl_delay_us` 的 DWT CYCCNT 懒初始化**（同一计数器）：每次调用把 **`(u32)(CYCCNT − 上次)` 累加进 64 位总周期**（u32 差值天然回绕安全），再 ÷ `ZL_DELAY_CPU_HZ/1e6` ⇒ µs 计数每 **2^32 µs ≈ 4294.97 秒**回绕一次（不是 CYCCNT 的 59.6 s@72 MHz——那只影响单次差值）；M0+（G070，**无 DWT**）**SysTick 节拍 × 1000 + VAL 细分**：`us = zl_now()×1000 + (LOAD−VAL)/(CPU_hz/1e6)`，读 tick/VAL 之间用"两次 `zl_now()` 一致"保证采样自洽（避免跨 1 ms 边界倒退），**只读不改** SysTick 配置，`zl_rt_init` 前 SysTick 未开 ⇒ 退回 `zl_now()×1000`（1 ms 分辨率，不假装 µs）。**契约**：单调递增 u32 µs、无符号回绕（`us_since=(u32)(now-t)`）、**不推进**调度时基。**cgen/zl-rt 零改动**（既有 `zl_chip_us_now` 声明 → `u32 zl_us_now(void) { return zl_chip_us_now(); }` glue 机制；缺声明时 cgen `#error` 点名）。主频沿用 `ZL_DELAY_CPU_HZ`（板级 `[clock]` 或复位 HSI）。页号沿用 task-106 同一批（RM0368 p.92/p.46/p.813-814；RM0440 p.436-437/p.104/p.2103-2104；RM0433 p.752-753/p.3202-3203/p.3215/p.385；PM0214 p.246、PM0223 p.70-71；RM0444 p.160/p.79），DWT 地址的 ARMv7-M/CMSIS 证据等级已标注。
**证据**：新 e2e `us_now_stm32` **4 passed**（F401 M4F / G070 M0+ / H743 M7 用 `us_now()` 真构建：生成 C 含 glue、无 `#error`、**ELF 链接成功且 `nm` 有 `zl_chip_us_now` 符号**；第 4 条：不用 `us_now` 的程序**不生成 glue** = 产物边界）；夹具单测 G4 4 条（起点 0、1000µs 换算、`us_since=250µs`、**CYCCNT 回绕 512 周期**）+ G0 4 条（`5ms×1000+100µs=5100µs`、单调到 6000、`us_since=950`、SysTick 未开退回 1ms 分辨率）；夹具通过数 G070 **30**/G431 **45**/G474 **66**（两模式同数）；guard 测试锁 7 包 `zl_chip_us_now` 声明与实现形状。**未做 ✗**：真板 µs 精度/回绕实测、G070 依赖 SysTick 中断（长关中断会停）、DWT 低功耗行为、F4/H7 无宿主 us_now 单测（同形状 G4 覆盖）、真板 ✗。

### 111.3 `CanFrame` 内建记录 + `Can.recv() -> CanFrame | Empty`（task-111）—— 方案 A，最小可用

**spec（已落地）**：新增顶层 **`records`** 段 → `CanFrame`（字段 `id: u32`、`ext: bool`、`rtr: bool`、`len: u8`、`data: u8[8]`；**运行时构造、应用只读**，字面量构造 ⇒ 具名 **`E8002`**）；`Can.methods` **追加 `recv()`**（`ret: "CanFrame | Empty"`、`returnsAny`、`c: zl_can_recv({handle})`——形状照抄 task-78 的 `Can.send`，无新 schema 键），**保留全部标量方法**；合并联合名自然为 **`ZlRet_Ok_CanFrame_Empty`**；`recv()` 与 `recv_into/rx_*` **共用同一 FIFO、混用互相消费**（doc/注释写明）。`gen-stdlib` → **23 种类 / 32 配置 / 103 方法 / 25 内建**。
**实现**：HIR `StdTy::Record/Array` → `Type::Record/Array`（**懒创建**，只在解析 `recv` 联合载荷时 ⇒ 不用 recv 的程序 `records` 表为空），字段访问/`match` 解构/`f.data[i]` 全放行；**MIR 未改逻辑**（`intern_record`/`intern_union` 现成，单测确认懒登记与 union payload `Ty::Record`）；C 后端：`CanFrame` typedef（字段序 = spec）、记录载荷联合 `_from_zl_any` 用 **memcpy 指针**、`_eq` 用 memcmp、**`<string.h>` 条件 include**、`records` typedef 仅在有记录载荷联合时才先于 union 发射；宿主 `zl_any zl_can_recv(int)` 从既有 rx FIFO 取帧（**静态存储 + memset 清零**保证 `memcmp` 可复现），`zl_can_recv` 归 **CHIP_PROVIDED** 白名单（`zl-rt --lib` 10 passed）；真机档 `Can` 声明级 `E8002` ⇒ `recv()` 不进真机产物（8051/AVR/Xtensa 同）。
**证据**：`fake_can` **8 passed**（+3：① 字段逐字节（id=0x123/ext/rtr/len=2/data 前 len 有效、`data[2]/[7]`=0）；② 空 FIFO ⇒ `Empty`（不阻塞、不给零帧）；③ **共享 FIFO 消费顺序**（`recv_into` 取第 1 帧后 `recv()` 取第 2 帧、再 `recv()` ⇒ Empty，不重复交付））；HIR/MIR/cgen 单测；**反空转**：宿主帧结构 `ext`/`rtr` 字段顺序写反 ⇒ e2e 红，还原绿；**产物不变**：不用 `recv()` 的程序无 `CanFrame`/无 `<string.h>`（cgen 单测 + 既有宿主程序测试全绿）。**未做 ✗**：`CanFrame` 显式类型标注（`let f: CanFrame`，只在 `recv` 路径懒创建；`match`/字段访问已通）、`type Frame = CanFrame` 类型别名机制、真机 CAN 驱动（`Can` 声明级 E8002）、真板 ✗。

### 111.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen 58 ｜ zl-hir 43 ｜ zl-mir 21 ｜ zl-spec 4 ｜ zl-cgen-8051 127 ｜ zl-cgen-xtensa 227 ｜ zl-cgen-avr 115 ｜ zl-rt 10 ｜ zl-pkg 58 ｜ zl-avr-sim 82
fake_can 8 ｜ us_now_stm32 4 ｜ mcs51_build 34 ｜ busy_wait_stm32 3 ｜ xtensa_build 33 ｜ avr_build 18 ｜ hal_stm32* 24
check-packages **145/66** ✓ ｜ check-assertions **2196 条 / 123 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 32 配置 / 103 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 111.5 仍未做 / 未验证 ✗

- 8051：SPI 从机/DMA/片选自动管理/多主机/非 8 位帧/快速 SPI 版本、I²C union 带载荷/多主机/10 位地址、`baud` 变参/`rx_errors`、UART2-4、**Adc/Pwm**、函数返回数组/子表达式/ISR 重入；
- STM32：`zl_chip_us_now` 真板精度/回绕实测、G070 依赖 SysTick 中断、DWT 低功耗行为、ADC 多 ADC fADC 分支/G4 异步时钟/VDDA<2.4 BOOSTEN；
- MCPWM：Capture 中断/回调（语言层事件语法缺失）、`CAPx_SW`、外部 SYNC、`CAP_TIMER_PHASE`/`IN_INVERT`、Fault 中断、运行期改 hz·死区；
- Pwm：`hz`、C 真机/Xtensa 三方法（E8002）；
- 语言层：`CanFrame` 显式类型标注/类型别名、外设句柄形参在自研三后端、8051 IR union 带载荷；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI 协议/延时与 µs 时基/ADC 时钟只有宿主/sim/寄存器级/编译期证据。

---

## 112 批次·三十二（**不需要真板**）：**8051 union 带载荷/值位置 match** ＋ **STM32 多 ADC 事实/BOOSTEN** ＋ **`CanFrame` 标注/别名** ✅（2026-11-09）

### 112.1 8051 union 带载荷变体 + `match` 值位置（task-113）—— 静态槽方案，不新增机器码形状

**IR 方案**：union 值 = **1 字节 tag 槽**（变量本身，u8）＋ **定宽 payload 槽**（`<变量>__pl`，按该 union 所有变体载荷的**最大宽度**取 u8/u16/u32）；构造/解包全部落在既有 IR 的 `Assign`/`If`/`Cast` 上（`MOV direct,#imm`/`MOV A,direct`/`MOV direct,A`/`CMP+JZ`，编码沿用 STC8H 手册印刷 p.364-367 / PDF 386-389）。**tag-only union 不分配 payload 槽**（I²C 的 `Ok|Nack|Timeout|ArbitrationLost` 走原路径 ⇒ 既有产物字节不变）。
- 构造 `Lux(300)`：`MOV tag,#variant` + payload 槽**小端逐字节**写（窄→宽零扩展、宽→窄截断由 `Cast` 表达）；
- 解包（带载荷分支）：`Cast(payload 槽 → 绑定类型)` 拷进绑定变量再走分支体；
- **分支绑定别名**：MIR 允许不同分支复用同名绑定且类型不同（`Lux(v)` u16 / `Small(v)` u8），8051 静态槽是平坦命名空间 ⇒ 每个分支绑定登记唯一 IR 名 `v__b<seq>`，分支体内引用经作用域别名表解析，出分支解除；
- **`match` 值位置**：结果槽 + 逐分支 `If` 链（分支体取单表达式），最后赋给目标（`let`/`state` 标量字段）；结果类型是 union 的值位置 ⇒ E8002 点名。

**证据**：`zl-cgen-8051` **128 passed**；Exec8051 真跑单测 `union_payload_and_value_match_run`（u16 `Lux(300)` ⇒ 语句位置绑定/值位置都得 300；`NoData` 值位置得 7；**嵌套 match** 内层 `NoData` 分支把外层 `z` 写 b=300；u32 `Big(0x12345678)` 值位置得 0x12345678（抓槽宽/字节序）；u8 `Small(0x5A)` 从 u32 槽截断读 0x5A；tag 比较 `XRL A,direct`(65)+`JZ`(60)）；`mcs51_build` **36 passed**（+2 e2e：`type Reading = Lux(u16) | NoData` 构造+语句/值位置 match，HEX 逐字节 tag `75 addr 00/01`、payload `2C`/`01`、`65`/`60`；`type Wide = Big(u32) | Small(u8)` 的 0x12345678 **小端** 78/56/34/12 + u8 截断 + 嵌套 match，HEX↔bin 相同）。**既有产物 SHA-256 逐字节不变**（实测：i2c-probe `a81e2a62…`、i2c-write-read `7820688f…`、spi `a50d7f17…` 改动前后一致）——过程中发现并修掉一次回归：新路径起初给 tag-only union 也分配 payload 槽导致 I²C 夹具地址布局变化，改为"无载荷 union 不分配槽"后恢复。
**未做/边界 ✗**：union 值整体复制/赋值、union 作函数参数/返回值、`state` 字段的 union、`match` 结果仍是 union（E8002）、值位置多语句分支体（点名）、>4 字节载荷（记录/数组/字符串，点名）、真板 ✗。

### 112.2 STM32 ADC 多 ADC fADC 事实 + VDDA<2.4V BOOSTEN（task-114）

**取舍**：**多 ADC 同时/双 ADC 同步：不做驱动，只登记事实 + 编译期点名**（驱动只有单实例单通道、语言层无"多 ADC 同时采样"能力、双 ADC 同步要 RCC/ADC 共享寄存器 + DMA 的完整配置，非低成本）⇒ 按任务允许的"只事实 + E8002"分支，**不假装支持**。**BOOSTEN：实现最小写路径**（受 `-DZL_VDDA_MV` 编译期事实门控；无事实零代码生成）。
**页号（实抽）**：多 ADC fADC —— DS12589（G431）**p.118 Table 60** / DS12288（G474）**p.139 Table 66**：单 ADC 60MHz；**所有 ADC 同时**·单端·VDDA≥2.7V=**52MHz**、单端·VDDA≥1.62V=**42MHz**、差分=**56MHz**；Range2=26MHz；G070 **DS12766 p.67 Table 52 没有"所有 ADC 同时"行**（只有 ADC1）。BOOSTEN —— DS 注 2 **G070 p.69 / G431 p.120 / G474 p.141**；位定义 **G0 RM0444 p.248 Bit 8 BOOSTEN**、**G4 RM0440 p.366 bit8 + Table 60 p.367**（VDD>2.4V 且 VDDA<2.4V ⇒ 应设 **ANASWVDD bit9**）。
**实现**：G431/G474 `drivers.h` 登记 `ZL_ADC_FADC_MULTI_SE_HIGH_VDDA_MAX_HZ 52000000u` / `..._SE_MAX_HZ 42000000u` / `..._DIFF_MAX_HZ 56000000u`（带页号）；3 包 `registers.c`：`-DZL_ADC_SIMULTANEOUS` ⇒ **`#error "E8002: 多 ADC 同时采样驱动未实现（未做 ✗）…"`**；BOOSTEN 写路径（使能 SYSCFG 时钟 + `CFGR1` bit8：VDDA<2400 置 1、≥2400 清 0）；`VDD≥2.4V + VDDA<2.4V` ⇒ `#error E8002` 点名"ANASWVDD(bit9) 未实现 ✗"；**无 VDDA 事实 ⇒ 一行代码都不生成**。
**证据**：夹具假 SYSCFG（默认断言 bit8=0 不写；`-DZL_VDDA_MV=1800` ⇒ bit8=1；3300 ⇒ 清 0），通过数 **G070 31 / G431 46 / G474 67**（两模式同数）；失败用例（多 ADC ⇒ E8002+"多 ADC" 3 包；VDD/VDDA 冲突 ⇒ E8002+"ANASWVDD" G4 两包）；`adc_clock_facts` 新增 guard 锁死宏数值/页号/守卫/门控；**默认路径三颗汇编逐字节不变**。**未做 ✗**：多 ADC 同步驱动、ANASWVDD、差分模式（56MHz 档）、VDDA 板级事实源、真板 ✗。

### 112.3 `CanFrame` 显式类型标注 + 类型别名（task-115）—— 别名语法本就存在，实测可用

**关键发现**：类型别名 `type A = B` **语言已有语法且已实现**（`spec/grammar.ebnf` 78-81、`spec/syntax.md` 196、`spec/type-system.md` 透明等价；`type Buf = u8[64]` 等既有用例在用）⇒ 不需要新机制，只需把内建记录名接进类型解析，别名自然通。
**实现**：HIR `builtin_or_named` 在用户 `type_decls` 之后、外设种类之前查 `zl_spec::record(path)` ⇒ `Type::Record(RecordTy{name:"CanFrame", …})`（与 task-111 同一来源；**全局可用、无需 import；用户同名 `type` 优先；惰性**）；构造守卫扩展为**按类型判定**——经别名的 `Frame(…)` 同样具名 `E8002`（运行时构造、应用只读）；**MIR/C 后端零改动**（`intern_record` 按名去重、`CanFrame` typedef 由通用发射处理）；`spec/type-system.md` + `spec/stdlib.md §2.3.1` 补"内建记录名可用于标注/别名、不可构造、产物不变"。
**证据**：`fake_can` **10 passed**（+2：① 标注+别名宿主 `zl test` 真跑——`type Frame = CanFrame`、`fn frame_id(f: CanFrame) -> u32 { f.id }`、`let g: CanFrame = f`、`let h: Frame = g` ⇒ `frame_id(h)==0x123`、`g.len/data[0]` 逐字节；② C 真构建含 `} CanFrame;` typedef 且对照程序**无**该 typedef = 产物不变）；HIR 单测（标注/参数/别名放行、未知类型名仍 E3002、经别名构造被拒 E8002）、MIR 单测（多处标注只登记一条、不用时 records 空）。
**未做 ✗**：`CanFrame` 作**返回类型**目前只在 HIR 层验证（无可构造返回值来源，除 `recv()` 联合载荷；需真机 CAN 驱动才有用例）、真机 CAN、真板 ✗。

### 112.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen 58 ｜ zl-cgen-8051 128 ｜ zl-hir 44 ｜ zl-mir 22 ｜ zl-spec 4 ｜ zl-cgen-xtensa 227 ｜ zl-cgen-avr 115 ｜ zl-rt 10 ｜ zl-pkg 58 ｜ zl-avr-sim 82
mcs51_build 36 ｜ fake_can 10 ｜ hal_stm32* 32（8 target）｜ adc_clock_facts 3 ｜ us_now_stm32 4 ｜ busy_wait_stm32 3 ｜ xtensa_build 33 ｜ avr_build 18
check-packages **145/66** ✓ ｜ check-assertions **2216 条 / 123 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 32 配置 / 103 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 112.5 仍未做 / 未验证 ✗

- 8051：union 值复制/作参数/返回值/`state` 字段 union、值位置多语句分支、>4 字节载荷、SPI 从机/DMA/CS 自动管理/多主机/非 8 位/快速 SPI、I²C 多主机/10 位地址、`baud` 变参/`rx_errors`、UART2-4、**Adc/Pwm**、函数返回数组/子表达式/ISR 重入；
- STM32：多 ADC 同步驱动、ANASWVDD、差分模式、VDDA 板级事实源、`us_now` 真板精度、DWT 低功耗；
- MCPWM：Capture 中断/回调（语言层事件语法缺失）、`CAPx_SW`、外部 SYNC、`CAP_TIMER_PHASE`/`IN_INVERT`、Fault 中断、运行期改 hz·死区；
- Pwm：`hz`、C 真机/Xtensa 三方法（E8002）；
- 语言层：外设句柄形参在自研三后端、`CanFrame` 返回类型用例（需真机 CAN）；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI 协议/延时与 µs 时基/ADC 时钟/union 布局只有宿主/sim/寄存器级/编译期证据。

---

## 113 批次·三十三（**不需要真板**）：**8051 12 位 ADC** ＋ **`PwmCapture` phase/trigger/invert** ＋ **AVR 句柄形参** ✅（2026-11-09）

### 113.1 8051 STC8H 12 位 ADC（task-117）—— 先取证，注入 0xABC 真跑

**取证（STC8H 手册实抽，印刷页 = PDF 页 − 22）**：STC8H8K64U 是 **12 位、15 通道 ADC**（§19 表头 **p.677**；10 位只存在于 STC8H1K08/1K28 系列，**不猜**）；`ADC_CONTR = BCH`（B7=ADC_POWER、B6=ADC_START（写 1 启动、完成后**硬件自动清**）、B5=ADC_FLAG（**必须软件清零**）、B4=ADC_EPWMT、B3:0=ADC_CHS，**p.678**）；**通道表** ADC0..7=P1.0..P1.7、ADC8..14=P0.0..P0.6、ADC15=内部 1.19V（**p.678-679**）+ 通道脚必须设**高阻输入**（p.678）；`ADCCFG = DEH`（B5=RESFMT：0 左对齐 / 1 右对齐；B3:0=SPEED；`FADC = SYSclk/2/(SPEED+1)`，**12 位最快 800 kHz**，**p.679-680**）；12 位右对齐结果：`ADC_RES`=D11:D8（低 4 位）、`ADC_RESL`=D7:D0（**p.679**）；`ADC_RES=BDH`、`ADC_RESL=BEH`（**p.680**）；上电后建议等约 **1 ms** 再工作（p.678）；内部 1.19V（BGV ±1%）/`ADC_VRef+` 不能浮空（p.677）。

**L1-L3**：spec `Adc` 族**唯一方法 `read()`** 返回内建联合（成功读数 = 带 u16 载荷的变体）；`read_mv` 在 spec 里是 **pending**（语言层没有这个方法）。
- **L1 `read()` ✓**（单次转换）：脚设高阻输入 → `ADCCFG = RESFMT=1 | SPEED`（SPEED 由板级 SYSCLK 按 800 kHz 上限算；24 MHz ⇒ SPEED=14，FADC=800 kHz）→ `ADC_CONTR = ADC_POWER | 通道` → **约 1 ms 简化软件等待（两个 u8 计数循环；非精确延时，已在代码/报告标明）** → `ADC_START` → 轮询 `ADC_FLAG` → **软件清 flag** → 读 `ADC_RES/ADC_RESL` 右对齐组装 u16（`((RES&0x0F)<<8)|RESL`）。支持三种上下文：union 上下文（`match sun.read() { Lux(v) => …, NoData => … }` / `let r: Reading = sun.read()`）、标量上下文（`let x: u16 = sun.read()`，语义同 C 侧 `zl_any_u16` 取载荷）、`state.x = …`。
- **L2 `read_mv()` 未做 ✗（点名）**：spec 里本身是 pending；且**无板级 VCC/参考电压事实**（`[clock]` 只有时钟）⇒ 不换算、不猜电压；手册只有内部 1.19V BGV（p.677）与"用通道 15 反推 VCC"的方法，需要真实校准值/板级电压事实才能给出 mV 语义。
- **L3 点名（E8002）**：`resolution_bits = 10`（本芯片 12 位，不猜）、`continuous = true`（序列/连续转换）、多通道扫描、DMA（§30.4 另有 DMA 外设）、中断/比较器、内部 1.19V 校准值读取、非 ADC 脚/缺脚/缺 `[clock]`/替身、真板 ✗。

**证据**：`zl-cgen-8051` **129 passed**；Exec8051 扩 ADC SFR 命令级模型（写 `ADC_CONTR` START=1 ⇒ 完成一次转换：按 `ADCCFG.RESFMT` 把注入的 12 位值摆进 RES/RESL、置 ADC_FLAG、清 START；**ADC_FLAG 未清就读 RES/RESL 返回 0xFF** 的反空转）；新单测真跑机器码：注入 **0xABC** ⇒ 组装出 u16 == **0xABC**（漏读 RESL / 字节序反 / 右对齐掩码错都会红），形状字节 `75 DE 2E`/`75 BC 80`/`75 BC C0`/`E5 BC`+`30 E5`/`53 BC DF`/`E5 BD`+`54 0F`/`E5 BE`；`mcs51_build` **38 passed**（+2 e2e：`periph sun: AnalogIn on chip.p1_0` + `match sun.read()` + 标量 `let x: u16 = sun.read()` 真构建，HEX↔bin 逐字节，断言上述字节 + P1.0 高阻 `43 91 01`/`53 92 FE`；`resolution_bits=10`/`continuous=true` ⇒ E8002）；`DEC direct`(0x15) 补进 asm。**未做 ✗**：`read_mv`、10 位模式、连续/序列/DMA/中断/比较器/1.19V 校准、精确 1ms 延时、真板 ✗。

### 113.2 `PwmCapture` 剩余位：`CAP_TIMER_PHASE` / `CAPx_SW` / `CAPx_IN_INVERT`（task-119）

**spec（已落地）**：`PwmCapture` 新增 **`timer_phase: u32`**（捕获定时器在同步事件上装载的相位值，映射 `MCPWM_CAP_TIMER_PHASE(0x00EC)`，TRM **p.1401 Reg 36.60** + **p.1360 §36.3.4.2**；**必须先写 `timer`**（`CAP_SYNCI_EN` 才有装载时刻），否则后端 E8002 点名）、**`invert: bool`**（捕获输入反相，`CAPx_IN_INVERT` bit11，"CAPx from GPIO matrix is inverted before prescale"，**p.1402-1403**；三态：不写=不反相）、方法 **`trigger() -> ()`**（软件强制触发一次捕获，读改写 `CAPx_CFG.CAPx_SW` bit12，"Write 1 will trigger a software forced capture"，**p.1402-1403**）。`gen-stdlib` → **23 种类 / 34 配置 / 104 方法 / 25 内建**。
**实现**：MIR `PwmCaptureCfg` 加 `timer_phase: Option<u32>`/`invert: Option<bool>`；初始化仅在配置时写 `CAP_TIMER_PHASE`（模块级，任何通道有 timer_phase 才写，取第一个）与 `CAP_CHx_CFG` 的 `IN_INVERT`；`trigger()` 语句位置分派做 RMW 置 `CAPx_SW`（保留 EN/MODE/PRESCALE/IN_INVERT 其它位）；`timer_phase` 无 `timer` ⇒ E8002（引 p.1401/p.1360）；**未配置/不调用 ⇒ 零写**，`invert` 默认 false ⇒ `CAP_CHx_CFG` 值与 task-98 完全一致。
**未做 ✗**：`CAP_SYNC_SW` 软件同步触发（`CAP_TIMER_CFG` bit5，p.1401）、`read_and_clear`（时间戳只读）、中断/回调（语言层无事件语法）、真板 ✗（phase 装载值/SW 触发时间戳/IN_INVERT 极性只能上板量）。`invert×edge` 无额外校验（硬件语义为"先反相再按边沿触发"，p.1360 §36.3.4.3）。
**证据**：`zl-cgen-xtensa` **228 passed**（+1：facts `CAP_TIMER_PHASE=0x00EC`/`CAP_IN_INVERT_BIT=11`/`CAP_SW_BIT=12`；初始化写 `CAP_TIMER_PHASE=8000` 与带 IN_INVERT 的 `CAP_CH0_CFG`；`trigger()` 再写 `CAPx_CFG` 且 bit12=1（2075→6171）；缺 timer 的 phase ⇒ E8002）；`xtensa_build` **34 passed**（+1 e2e：产物写 `CAP_TIMER_PHASE(0x00EC)` 且字面池有 8000、`CAP_CH0_CFG` 被写、字面池有 `CAPx_SW`(1<<12) 常量；不配 `timer_phase` 的捕获程序零写）。

### 113.3 AVR 外设句柄形参（task-118，L1 单态化）—— 编译期多态，无调用约定

**调研结论**：AVR 后端是**单文件** `crates/zl-cgen-avr/src/lib.rs`（原 11910 行，无 lower.rs）；句柄是**编译期标识**，在 `Cg` 的按名字 map（`gpio`/`gpio_in`/`uart`/`spi`/`i2c`/`adc`/`pwm`）里，`Expr::Periph{handle,..}` 在 lower 时按名字查 map ⇒ 句柄**没有运行期值**；原代码对任何函数形参/实参直接 E8002。**MIR 侧已就绪**：`Fn.params` 里句柄形参是 `Ty::Handle`、方法调用是 `Expr::Periph{handle: 形参名}`、句柄值是 `Expr::Handle(name)`（C 后端 task-93 已支持）⇒ **本任务没有改 MIR/HIR**（diff=0）。
**方案（实现于 `lower()` 入口）**：按调用点的具体外设**复制函数**（单态化）：① 收集句柄形参函数（L1 守卫）；② 递归检测（句柄函数间直接调用图 DFS，有环 ⇒ E8002）；③ 重写：非句柄函数体里 `f(periph)` → `f__h_<periph>()`（**去掉句柄实参**，实参必须是已声明全局外设）；对每个 `(f, periph)` 克隆函数体、把形参名替换成该具体外设名（`Expr::Periph.handle`/`Expr::Handle`），体内对其它句柄函数的调用继续队列式展开（`(fn,periph)` 去重）；原句柄函数替换为实例（按外设名字典序 ⇒ 输出确定）；实例是**无参**函数 ⇒ 走既有 `CALL fn_<name>`；④ 兜底：重写后仍残留 `Expr::Handle` ⇒ E8002（句柄被当值用/存数组/记录/state）；⑤ **没有句柄形参函数 ⇒ 早退**（产物逐字节不变）。
**未做 ✗（全部 E8002 点名）**：值形参混用、多句柄形参、句柄作返回值、递归（直接/间接）、实参不是已声明全局外设（局部句柄变量/表达式）、跨模块（prefix）、句柄存数组/记录/state/当普通值用；**AVR 通用调用约定（值形参）仍未实现**（本任务只让句柄形参绕开它）；Xtensa/8051 句柄形参未做；真板 ✗（单态化是纯编译期变换，无新硬件动作）。
**证据**：`zl-cgen-avr` **118 passed**（+3：`lamp`(PB5)/`led`(PB0) 调用同一声柄形参函数 ⇒ 机器码逐字断言含 `SBI PORTB,5`(0x9A2D)、`SBI PORTB,0`(0x9A28)、main 里 **2 条 4 字节 CALL**；无句柄形参时 `Program` 逐字段相等 + `lower` 指令逐字节相等；5 类不支持 + 跨模块 E8002 文本断言）+ semantics **59**；`avr_build` **20 passed**（+2：真构建 UNO 夹具，HEX 解析出 `SBI 0x05,5`(0x9A2D)/`SBI 0x05,1`(0x9A29) 与 2 条 CALL；`fn drive(dev: Gpio.Output, n: u8)` ⇒ 构建失败含 E8002；既有 18 条精确机器码断言全过 = 无句柄形参产物不变）。

### 113.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（Lead 修 xtensa_build 1 条多余 cast）
zl-cgen 58 ｜ zl-cgen-8051 129 ｜ zl-cgen-avr 118 + semantics 59 ｜ zl-cgen-xtensa 228 ｜ zl-hir 44 ｜ zl-mir 22 ｜ zl-spec 4 ｜ zl-rt 10 ｜ zl-pkg 58 ｜ zl-avr-sim 82
mcs51_build 38 ｜ xtensa_build 34 ｜ avr_build 20 ｜ fake_can 10 ｜ hal_stm32* 32 ｜ adc_clock_facts 3 ｜ us_now_stm32 4 ｜ busy_wait_stm32 3
check-packages **145/66** ✓ ｜ check-assertions **2232 条 / 123 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 34 配置 / 104 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 113.5 仍未做 / 未验证 ✗

- 8051：ADC `read_mv`/10 位/连续/序列/DMA/中断/比较器、union 复制/参数/返回值/state 字段、值位置多语句分支、>4 字节载荷、SPI 从机/DMA/CS/多主机/非 8 位/快速 SPI、I²C 多主机/10 位、`baud` 变参/`rx_errors`、UART2-4、**Pwm**、函数返回数组/子表达式/ISR 重入；
- AVR：通用调用约定（值形参）仍未实现；句柄形参只 L1（单句柄/根模块/无返回值）；句柄不进数组/记录/state；
- Xtensa/8051：外设句柄形参未做；`PwmCapture` `CAP_SYNC_SW`/中断回调未做；
- STM32：多 ADC 同步驱动、ANASWVDD、差分模式、VDDA 板级事实源、`us_now` 真板精度、DWT 低功耗；
- MCPWM：Capture 中断/回调（语言层事件语法缺失）、Fault 中断、运行期改 hz·死区；
- Pwm：`hz`、C 真机/Xtensa 三方法（E8002）；
- 语言层：`CanFrame` 返回类型用例（需真机 CAN）；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI 协议/ADC 读数/延时与 µs 时基/union 布局/单态化寄存器写只有宿主/sim/寄存器级/编译期证据。

---

## 114 批次·三十四（**不需要真板**）：**AVR 值形参调用约定** ＋ **Xtensa 句柄形参** ＋ **8051 高级 PWM** ✅（2026-11-09）

### 114.1 AVR 通用调用约定：u8/u16 值形参与返回值（task-121）—— 最大语言缺口打通

**背景**：AVR 后端此前对**任何函数值形参/返回值**直接 E8002（task-118 只用"句柄形参→单态化"绕开它），是 AVR 上最大的语言能力缺口。本任务实现 L1-L3。
**ABI 出处（无出处不写）**：**Microchip AVR273 §2.1 "GCC Calling Convention"**（固定参数表从左到右分配到 **r25 → r18**；**每个参数占偶数个寄存器**（`char` 也占两个）；超出走栈；**Table 2-1 字节序 `b0=r24, b1=r25, b2=r22, b3=r23, b4=r20, b5=r21, b6=r18, b7=r19`**）+ **avr-libc 用户手册 FAQ #13**（call-used = **r18-r27、r30-r31**；call-saved = **r2-r17、r28-r29**；r0=临时、r1=零寄存器）+ **AVR Instruction Set Manual DS40002198 p.53（`CALL` 压 2 字节返回地址）/ p.109（`RET` 弹 2 字节）** + 数据手册 Register Summary **p.279**（`SPL/SPH` 数据地址 0x5D/0x5E）。
**实现**：槽 i 的低字节寄存器 = `24 - 2i`（槽 0 = r25:r24、槽 1 = r23:r22、槽 2 = r21:r20、槽 3 = r19:r18）；u8 用槽的低字节，u16 用整槽；返回值 u8 ⇒ **r24**、u16 ⇒ **r24:r25**（与本后端 `ACC = r24` 对齐 ⇒ **调用点不用搬返回值**）；**实参先落 SRAM 临时槽、全部求完再统一装参数寄存器**（避免第 2 个实参求值用 ACC 踩掉第 1 个已装好的寄存器）；**序言不 push/pop 被调用者保存寄存器**——本后端只用 r0/r16-r19/r24-r27/r30:r31，且**嵌套调用实参一律点名** ⇒ 调用点没有跨调用活跃寄存器（这是内部约定，**不承诺与 avr-gcc/C 互操作**：不生成 extern "C"、不做 extern 链接）；**不改 SP、不做栈传参**（>4 参数直接 E8002）。
**未做 ✗（E8002 点名）**：u32/f32/记录/数组/指针形参、可变参数、>4 个参数（栈传参未实现）、递归/可重入、ISR 内调用、嵌套函数调用实参、真板 ✗。
**证据**：`zl-cgen-avr` **124 passed**（`value_param_u8_is_loaded_into_r24_right_before_call`、`value_param_u16_uses_r25_r24_pair`、`value_param_returns_*` 等 + 既有 118 条全部保留）+ semantics **63**；`avr_build` **22 passed**（+2 e2e：`fn setn(v: u8)`/`fn inc(x: u8) -> u8` 真构建，HEX 解析断言 `LDI r16,7`/`LDI r16,41`（常量先进 OP 再搬 r24）、**main 里 3 条 `CALL`**、`STS 0x0101,r24`（返回值写回 state.y）、≥2 条 `RET`；u32 形参 ⇒ E8002 点名）。
**Lead 收尾**：avr-spi 的 agent 在门禁阶段崩溃，Lead 接手修了两处：① `crates/zl-cgen-avr/src/lib.rs` 的 clippy `let-else→?`（`self.cur_ret?;`）；② e2e 夹具误用 `return` 关键字——**ZL 没有 `return`（末表达式即返回值）**，改为末表达式后 `avr_build` 22 全绿。

### 114.2 Xtensa 外设句柄形参 L1（task-122）—— 复用 AVR 单态化设计

**实现**：在 `lower()` 最前面 `monomorphize_handle_params(program)`：收集句柄形参函数 + L1 守卫 → **递归 DFS**（句柄函数间直接调用图有环 ⇒ E8002）→ `HandleMono` 重写（`Expr::Periph.handle`/`Expr::Handle`/调用点改名 `{fn}__h_{periph}`）→ **队列式实例化**（`seen` 去重）→ 按 periph 名**排序输出**（确定性）→ 重写后残留 `Expr::Handle` 兜底点名 → **无句柄形参 ⇒ 早退（`program.clone()`，产物逐字节不变）**。Xtensa 的句柄 map 按 `program.periphs.name` 线性查找、MIR 已把句柄实参降成 `Expr::Handle` ⇒ 不需要 `handle_locals`。**顺带修复**：`Expr::Call` 原来对所有调用 `ty_check(ret)` ⇒ **void 返回被误判**；改为 `if *ret != Ty::Void { ty_check }`（句柄单态化实例是无返回值函数必须过；普通 void 函数调用也因此能下译）。
**未做 ✗（E8002）**：多句柄形参、句柄+值形参混用、有返回值的句柄形参函数、递归、跨模块（prefix）、局部句柄变量作实参、句柄当普通值用（存数组/记录/state/赋值/返回）、`tasks`/`every`/stall 处理器体内的句柄形参调用、真板 ✗。
**证据**：`zl-cgen-xtensa` **232 passed**（+4：同一 `fn raise(p: Gpio.Output)` 被 **GPIO0/GPIO1** 两 periph 调用 ⇒ `sim.writes` 的 OUT_W1TS = `[1,2]`（各写自己位）+ 两 IO_MUX 地址逐字节 0x1A00；同一 `fn set50(ch: Pwm)` 被**两 LEDC 句柄**调用 ⇒ 各写 CH0/CH1 通道寄存器；多句柄/混用/局部句柄实参 ⇒ E8002；无句柄形参早退不变）；`xtensa_build` **35 passed**（+1 e2e 真构建：两 GPIO + 句柄形参程序，用 `l32r` 反查字面池证明 **IO_MUX 基址被两份实例各加载一次（计数=2）**；多句柄 ⇒ E8002）；既有产物 `app.hex`/`app.lst` `cmp` **逐字节不变**。

### 114.3 8051 STC8H 高级 PWM（task-123）—— 先取证再实现，UG 预装载语义真跑

**取证（STC8H 手册实抽，印刷页 = PDF 页 − 22）**：STC8H8K64U 有 **16 位高级 PWM 定时器 PWMA（4 通道）/ PWMB**（§22 表头 **p.775**）；寄存器（XFR，需 EAXFR）：`PWMA_CR1=FEC0H`（B0=CEN、B7=ARPE）、`PWMA_EGR=FEC7H`（B0=UG）、`PWMA_CCMR1=FEC8H`、`PWMA_CCER1=FECCH`（B0=CC1E、B1=CC1P）、`PWMA_PSCR=FED0/1`、`PWMA_ARR=FED2/3`、`PWMA_CCR1=FED5/6`、`PWMA_BKR=FEDDH`（B7=MOE）、`PWMA_PS=FEB2H`、`PWMA_ENO=FEB1H`（SFR 总表 **p.316**；PS/ENO §22.7.1-2 **p.808-809**；BKR §22.7.33 **p.832**）；脚切换 `C1PS=00 ⇒ PWM1P=P1.0`、01 ⇒ P2.0、10 ⇒ P6.0（**p.808**）；PWM 模式 1（OC1M=110）+ 预装载 OC1PE=1（§22.7.6 **p.820**）；**16 位寄存器高字节先写、`EGR.UG` 生效**（**p.780/794**）；输出脚推挽（§10.1.2 p.327）。
**实现**：**L0 `set(percent)`**——`ARR=99`（TOP+1=100 ⇒ 100 级量化就是 `CCR=percent`，运行期无除法）；`PSCR+1 = SYSclk/(hz*100)` 必须整除且 1..=65536（否则 E8002 不猜/不夹）；端点 0%/100% 由 PWM 模式 1 比较器语义给出（CCR=0 恒低 / CCR>ARR 恒高）；**L1 `set_raw(raw)`**——范围 0..=99，常量越界 **E4001**、运行期越界**停机 trap**（不夹取）；**L2 `enable`/`disable`**——ENO 门控；disable 后 `CLR bit` 把引脚拉**物理低**（与 invert 无关）、定时器/比较值保留。
**未做 ✗（E8002 点名）**：`hz` 运行期改频（spec pending）、中心对齐（CMS）、互补/死锁（`PwmPair`）、死区时间 ns 换算（PWMA_DTR 未取证）、多通道同步、中断、PWMB、P6.0（非 bit 可寻址）、第二个 PWM 句柄、频率无法整除、缺 `[clock]`、真板 ✗。
**证据**：`zl-cgen-8051` **130 passed**、`mcs51_build` **40 passed**（+2 e2e：`periph lamp: Pwm(hz = 1_000) on chip.p1_0` + set(50)+set_raw(77)+enable+disable 真构建，HEX↔`app.bin` 逐字节，断言 `90 FE B2 74 00`（PS）、`90 FE D0 74 00`/`90 FE D1 74 EF`（PSCR=239）、`90 FE D2 74 00`/`90 FE D3 74 63`（ARR=99）、`90 FE C8 74 68`（CCMR1）、`90 FE CC 74 01`（CCER1）、`90 FE DD 74 80`（MOE）、`90 FE B1 74 01`（ENO1P）、`90 FE C7 74 01`（UG）、`90 FE C0 74 01`（CEN）、CCR 写路径、disable 的 `CLR P1.0`（`C2 90`）；`hz=1234`（不整除 100 级）/`complementary+dead_time` ⇒ E8002）；Exec8051 扩 **PWMA XFR 窗口（0xFEB0..=0xFEDF）+ 预装载/UG 影子语义**（写 CCR 不生效、`EGR.UG` 才生效——漏 UG 的实现会让断言红；反空转：运行期 `percent=150`/`raw=150` ⇒ trap）；`packages/target/stc/mcs51/target.toml` 注释段补 PWM。

### 114.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen 58 ｜ zl-cgen-avr 124 + semantics 63 ｜ zl-cgen-8051 130 ｜ zl-cgen-xtensa 232 ｜ zl-hir 44 ｜ zl-mir 22 ｜ zl-spec 4 ｜ zl-rt 10 ｜ zl-pkg 58 ｜ zl-avr-sim 82
avr_build 22 ｜ mcs51_build 40 ｜ xtensa_build 35 ｜ fake_can 10 ｜ hal_stm32* 32 ｜ adc_clock_facts 3 ｜ us_now_stm32 4 ｜ busy_wait_stm32 3
check-packages **145/66** ✓ ｜ check-assertions **2265 条 / 123 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 34 配置 / 104 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 114.5 仍未做 / 未验证 ✗

- AVR：>4 参数栈传参、u32/f32/记录/数组/指针形参、变参、递归/可重入、ISR 内调用、嵌套调用实参、句柄形参 L2；AVR 与 avr-gcc 互操作（extern "C"）不做；
- Xtensa：多句柄形参、句柄+值形参混用、句柄函数返回值、tasks 体内句柄形参调用；`CAP_SYNC_SW`；Capture 中断/回调（语言层事件语法缺失）；
- 8051：PWM `hz` 运行期改频、中心对齐/死区/互补/PWMB/P6.0/多通道同步/中断；ADC `read_mv`/连续/DMA；union 复制/参数/返回值；I²C 多主机/10 位；`baud` 变参/`rx_errors`；UART2-4；ISR 重入；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- Pwm：`hz`；C 真机/Xtensa 三方法（E8002）；
- 语言层：`CanFrame` 返回类型用例（需真机 CAN）；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数/PWM 占空/延时与 µs 时基/union 布局/单态化寄存器写/AVR 调用约定只有宿主/sim/寄存器级/编译期证据。

---

## 115 批次·三十五（**不需要真板**）：**8051 句柄形参 L1** ＋ **AVR 栈传参/嵌套调用** ＋ **Xtensa 句柄形参 L2** ✅（2026-11-09）

### 115.1 8051 外设句柄形参 L1（task-125）—— 四后端全部支持句柄形参

**实现**：照搬 AVR（task-118）/Xtensa（task-122）的 `monomorphize_handle_params` 五步模板（收集句柄形参函数 + L1 守卫 → **调用图 DFS 查环** → `HandleMono` 重写（`Expr::Periph.handle`/`Expr::Handle`/调用点改名 `{fn}__h_{periph}`）→ 队列式实例化去重、**按 periph 名排序**（确定性）→ **无句柄形参早退 `Ok(None)`（产物逐字节不变）** + 残留 `Expr::Handle` 兜底）。8051 的句柄是**编译期标识**（`program.periphs` 按名查表，无运行期值）⇒ 实例体内直接是具体句柄名，`lower` 无需新机制；`Ty::Handle` 形参以前落 E8002，现在在 `lower()` 入口先被单态化擦掉。本任务无新硬件寄存器/时序 ⇒ **无新页号**（无出处不写）。
**未做 ✗（E8002 点名）**：多句柄形参、句柄+值形参混用、有返回值、递归、局部句柄实参、跨模块（prefix）、句柄当值（存数组/记录/state/返回/赋值）、`fn main` 带句柄形参、真板 ✗。
**证据**：`zl-cgen-8051` **132 passed**（+2：`fn drive(dev: Gpio.Output)` 被 `led`(P3.4) 与 `led2`(P2.0) 两 periph 调用 ⇒ IR 里两份无参实例 `drive__h_led`/`drive__h_led2`、体内 `GpioWrite{3,4}`/`{2,0}`，机器码逐字节 `SETB P3.4`=`D2 B4`/`SETB P2.0`=`D2 A0` 各自可查；两句柄形参/递归/局部句柄实参/main 带句柄形参 ⇒ 各 E8002）；`mcs51_build` **42 passed**（+2 e2e：`drive(led)`/`drive(led2)` 真构建，HEX 含 `D2 90`（P1.0）与 `D2 A0`（P2.0）两份实例的 `SETB`；两句柄形参 ⇒ E8002 + "恰好一个"）；**既有产物 SHA-256 五项全同**（i2c-probe `a81e2a62…`/i2c-write-read `7820688f…`/spi `a50d7f17…`/adc `26f5719e…`/pwm `861077e8…`）。

### 115.2 AVR 栈传参（>4 参数）+ 嵌套函数调用实参（task-126）—— 调用约定补齐

**ABI 原文（重新实抽核对，AVR273 §2.1）**："Arguments in a fixed argument list are assigned, from left to right, to registers r25 through r18. All arguments use an even number of registers. This results in char arguments consuming two registers. **Additional arguments beyond that, which will fit in the registers, are passed on the stack.**" + "Arguments in a variable argument list are pushed on the stack in **right to left** order. Char arguments consume two bytes." ⇒ 前 4 参进 r25:r24/r23:r22/r21:r20/r19:r18（u8 也占两寄存器、只用低字节）；**第 5 个起压栈、每参数 2 B（char 在栈上也 2 B）、从右往左压**（fixed 超参顺序原文未单列，采用与 §2.1 变参同一顺序并注明这是选择）；**AVR273 §2.1 未规定清理方** ⇒ 本后端内部约定，**不承诺 avr-gcc/C 互操作**。指令页号（DS40002198）：`PUSH` **p.107**、`POP` **p.105**、`CALL` **p.53**（压 2 字节返回地址）、`RET` **p.109**；`SPL/SPH` 数据地址 0x5D/0x5E（ATmega328P Register Summary **p.279**）；call-used/call-saved 沿用 **avr-libc FAQ #13**。
**栈布局（精确到字节）**：调用点先求值全部实参到 SRAM 临时槽 → 装前 4 个参数寄存器 → **从右往左压栈参数，每参数先压低字节再压高字节**（u8 高字节按 0）；`CALL` 把返回地址压在最上面。被调方序言：`POP r0`（返回地址高）→ `POP r1`（返回地址低）→ 按形参声明顺序 `POP` 每个栈参数（先高后低）→ 存 SRAM 形参槽（u8 只存低字节）→ `PUSH r1`/`PUSH r0` 把返回地址**放回刚腾出的栈参数槽** ⇒ `RET` 正常返回，`CALL` 返回后 SP 自动回到压参之前 ⇒ **调用者不需要清理**（不需要 `ADIW SP`/`POP`）。**与 ISR 共存**：`every` ISR 自己 push/pop 成对平衡 ⇒ 中断发生在"压完栈参数、还没 CALL"之间也安全；但 **ISR 任务体里调用带值形参/返回值的用户函数仍 E8002**（共用 SRAM 临时槽 + 无栈溢出检测）。
**嵌套调用实参**：去掉 task-121 的 `expr_has_user_call ⇒ E8002`。实参含用户调用时，内层调用会复用**同一段 SRAM 临时槽区**覆盖外层已求值实参（真跑抓到过）⇒ 修复：检测到含嵌套调用时，**已求值的外层实参先压到硬件栈**（RAMEND 向下，与低地址 SRAM 槽区不重叠）→ 全部求完再逆序 `POP` 回 SRAM 临时槽 → 再装参数寄存器/压栈参数。**不含嵌套调用的老路径逐字节不变**（新代码只在 `nested==true` 分支）。
**`zl-avr-sim` 零改动**：原本就实现了 `PUSH/POP`（post-decrement/pre-increment）、`CALL/RET`（2 字节返回地址）、`SPL/SPH` 与数据空间栈内存（越界 `StackOutOfRange`）⇒ 真跑直接可用。
**未做 ✗**：u32/f32/记录/数组/指针形参、u32 返回值、递归/可重入、ISR 内调用、可变参数（语言层无此构造）、真板 ✗；**栈溢出无检测**；不承诺 avr-gcc/C 互操作。
**证据**：`zl-cgen-avr` **126 passed**（+2：机器码断言 6 形参程序 CALL 前 ≥4 PUSH、被调方 `POP r0`+`POP r1`、PUSH/POP ≥6、RET 结尾；嵌套调用 2 CALL + 栈中转 PUSH/POP）+ semantics **68 passed**（+5：真跑 `sum6(1000..6000)=21000`、`sum5u8(1..5)=15`、混排 `mix(…,500,600)=100`、`add2(add1(5),2)=8`、`add1(add1(9))=11`、`sum5u8(…,add1(5))=16`）；`zl-avr-sim` **82 passed**（回归）；`avr_build` **24 passed**（+2 e2e：真构建 HEX 断言 3 CALL/PUSH≥12/POP≥12/RET≥2；"≤4 参数寄存器传参程序 PUSH=0、POP=0"作为**既有产物不变**的直接证据）；**反空转**：压栈字节序改反 ⇒ `sum6` 真跑得 7994≠21000 红后还原。

### 115.3 Xtensa 句柄形参 L2（task-127）—— 多句柄/混用/返回值/任务体内

**调研**：Xtensa **值形参/返回值已支持**（形参落栈槽 a2..、`Stmt::Return` 有值返回、`Expr::Call` 用 CALL0 + a2..a7 传参、返回值 a2；既有 `add3`/`twice` 单测为证）⇒ L2b/L2c 可做；`program.tasks`（`Task{name,period_ms,oneshot,body}`）/`program.stalls` 的 body 与 `fns` 同构 ⇒ L2d 可做；跨模块 `Fn.prefix` 非空时调用解析/实例命名不可靠 ⇒ 仍 E8002。
**实现**：`handle_fns: HashMap<String, Vec<usize>>`（句柄形参下标列表）：
- **L2a 多句柄形参 ✅**：按调用点**具体外设组合**单态化，实例名按形参顺序拼 `{fn}__h_{p1}[_{p2}…]`；去重 key =（函数, periph 列表）；输出按**实例名字典序**排序；
- **L2b 句柄+值形参混用 ✅**：实例只去掉句柄形参、**保留值形参**（顺序不变）；调用点删除句柄实参（倒序删除、保留值实参顺序），值实参走 CALL0 正常约定；
- **L2c 有返回值 ✅**：实例保留 `ret`（返回类型/值返回走正常约定）；
- **L2d tasks/stall 体内调用 ✅**：`monomorphize_handle_params` 同时重写 `program.tasks`/`program.stalls` 的 body（调用点改名）；`every` 的启动垫片/cpu_hz 限制不变（另一条线）。
**未做 ✗**：跨模块（prefix）、`fn main` 带句柄形参、局部句柄实参、句柄当普通值用（残留 `Expr::Handle` 兜底）、递归（**HIR 已禁止递归**，后端守卫是防御性）、`every` 任务体端到端运行（受启动垫片限制）、真板 ✗。
**证据**：`zl-cgen-xtensa` **236 passed**（+4：`multi_handle_params_are_monomorphized_per_combination`——`both(a,b)`/`both(b,a)` ⇒ `sim.writes` W1TS 序列 `[1,2,2,1]`（两组合各用自己的实参顺序）；`mixed_handle_and_value_params_are_supported`——`fn setv(p, v: u32)` 实例保留值形参、`setv(a,1)` 拉高 GPIO0；`handle_param_function_may_return_value`——`fn highbit(p) -> bool` + `if highbit(a)`；`handle_param_functions_are_monomorphized_inside_tasks`——`every 10ms { raise(a) }` 任务体被重写、无残留句柄形参函数；原 L1 测试保留；失败用例改为局部句柄实参）；`xtensa_build` **36 passed**（+1 e2e：多句柄真构建，`l32r` 反查字面池 `0x6000_9000`（IO_MUX 基址）被加载 **2 次** ⇒ 两份组合实例；局部句柄实参 ⇒ E8002）；既有产物 `cmp` **逐字节不变**；顺带修 `Expr::Call` 对 `void` 返回的 `ty_check` 误判。

### 115.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 132 ｜ zl-cgen-avr 126 + semantics 68 ｜ zl-avr-sim 82 ｜ zl-cgen-xtensa 236 ｜ zl-cgen 58 ｜ zl-hir 44 ｜ zl-mir 22 ｜ zl-spec 4 ｜ zl-rt 10 ｜ zl-pkg 58
mcs51_build 42 ｜ avr_build 24 ｜ xtensa_build 36 ｜ fake_can 10 ｜ hal_stm32* 32 ｜ adc_clock_facts 3 ｜ us_now_stm32 4 ｜ busy_wait_stm32 3
check-packages **145/66** ✓ ｜ check-assertions **2295 条 / 123 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 34 配置 / 104 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 115.5 仍未做 / 未验证 ✗

- AVR：u32/f32/记录/数组/指针形参、u32 返回值、递归/可重入、ISR 内调用、可变参数、栈溢出检测；不承诺 avr-gcc/C 互操作；**已发现一个既有 cgen 问题待立项**：`u16 ∓ u8` 混合宽度算术在 u8 操作数只装低字节时高字节残留（真跑得 237 而非 493，非本批引入）；
- Xtensa：跨模块句柄形参、main 带句柄形参、局部句柄实参、句柄当值、`every` 任务体端到端运行；`CAP_SYNC_SW`；Capture 中断/回调（语言层事件语法缺失）；
- 8051：句柄形参 L2（多句柄/返回值/混用）、PWM `hz`/中心对齐/死区/PWMB、ADC `read_mv`/连续/DMA、union 复制/参数/返回值、I²C 多主机/10 位、`baud` 变参/`rx_errors`、UART2-4、ISR 重入；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- Pwm：`hz`；C 真机/Xtensa 三方法（E8002）；
- 语言层：`CanFrame` 返回类型用例（需真机 CAN）；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数/PWM 占空/延时与 µs 时基/union 布局/单态化寄存器写/AVR 调用约定/栈传参只有宿主/sim/寄存器级/编译期证据。

---

## 116 批次·三十六（**不需要真板**）：**AVR 混合宽度算术 bug 修复** ＋ **8051 句柄形参 L2** ＋ **事件处理器"静默丢弃"护栏（AVR/Xtensa）** ＋ **`Can.frame`/`Can.error` 事件** ✅（2026-11-09）

### 116.1 修既有 bug：AVR 混合宽度算术（u16 ∓ u8 高字节残留，真跑 237≠493）（task-129）

**根因（文件:行/机制）**：**语言层禁止隐式混合宽度**（HIR：`u16 - u8` ⇒ `E3001`「期望 u16，实际 u8」；`as` 是唯一转换入口（`docs/03`），`b as u16` 合法路径本来正确）。**bug 在 cgen 的 MIR 输入层**：`eval_bin`/`cmp` 按**结果类型宽度**递归求值操作数（`self.eval(lhs/rhs, ty)`），而 `eval` 的叶子分支 `Expr::Local/StateField` 只 `lds` **表达式自身宽度**的字节（`sw.min(w)`）、**没有把 ACC 高字节清零** ⇒ `u16 - u8` 里 u8 的 `r25` 残留前值、`SBC` 链高字节用错。**复现旧值（`zl-avr-sim` 真跑，直接混合宽度 MIR）**：`sub(500,7)`=**237**（正确 493）、`add(7,500)`=**763**（507）、`mul(300,3)`=**12164**（900）、`gt(256,7)` 走 else（应 then）。
**修复（只在 cgen-avr，改动小）**：新增 `Cg::eval_operand(e, want)`——先按**操作数自身类型** `ty_of(e)` 求值，再对 `ACC[own_w..want_w]` 发 `LDI 0` 零扩展；`own_w >= want_w` 时原样 `eval(e, want)`（同宽度程序指令序列不变）。新增 `Cg::cmp_operand_ty(lhs,rhs)`——比较宽度取两边**更宽**者（原实现取第一个有宽度的操作数，`u8 > u16` 会按 u8 截断右边）。`eval_bin` 的全部算术操作数（Add/Sub/And/Or/Xor/Mul/Div/Rem，含 Div 常量特化）、`cmp` 两边、`eval_cmp_bool`/`emit_cond_jump` 的宽度选择改用上述两函数（共 18 处 `eval` + 2 处宽度选择）。指令出处（DS40002198）：`ADD` p.23 / `ADC` p.24 / `SUB` p.124 / `SBC` p.121 / `LDI` p.89 / `LDS` p.91 / `CP` p.64 / `CPC` p.65。
**其它后端对照（只修 AVR）**：**C** 后端生成 C 表达式、宽度提升由 C 编译器 usual arithmetic conversions 处理 ⇒ 无同类 bug；**Xtensa** 值约定「`u8` 在寄存器/栈槽里零扩展成 32 位」（`l8ui` 零扩展读）⇒ 窄操作数高位恒 0，无同类"残留"；**8051** 8 位累加器 + 多字节槽、`as` 有 `CLR A` 零扩展，但**未加 MIR 级反例真跑**（HIR 禁止隐式混合宽度 ⇒ 用户路径安全）——**建议另立项核对**。
**证据**：`zl-cgen-avr` **128 passed**（+2 机器码单测：`mixed_width_sub_zero_extends_narrow_operand`——`u16 - u8` 的 `LDI r25,0` 必须在 `SBC r17,r25` 之前；`same_width_sub_has_no_zero_extension`——`u16 - u16` 不应出现该 LDI）+ semantics **73 passed**（+5 真跑：`u16 - u8`=493、`u8 + u16`=507、`u16 * u8`=900、`gt(256,7)`=1、显式 `b as u16`=493 对照）；`avr_build` **26 passed**（+1 e2e：语言合法写法 `a - b as u16`，HEX 断言 `LDI r25,0` 出现在 `SBC` 前；另实测不写 `as` 的 `a - b` 被 HIR 以 E3001 拒绝 = 语言事实）；**反空转**（还原修复 ⇒ 4 条混合宽度真跑全红：237/763/12164/2，恢复后全绿）。**产物不变**：同宽操作数走 `eval_operand` 的 else 分支（原样 `eval(e,want)`）；既有 22 条逐字 HEX 断言 + 63 条老 semantics 全过。

### 116.2 8051 句柄形参 L2：多句柄组合 / 值形参混用 / 返回值 / tasks 体内（task-130）

**Xtensa（task-127）复用点**：`handle_fns: HashMap<String, Vec<usize>>`（句柄形参下标列表）；组合实例名 `{fn}__h_{p1}[_{p2}…]`（按形参顺序拼）；去重 key=(函数名, 外设列表)；**L2b** 实例 `nf.params` = 原形参去掉句柄位置（值形参保留、顺序不变），调用点把句柄实参按位置**倒序删除**（值实参保留）再改名；**L2c** 实例 `ret` 照抄；**L2d** `program.tasks`/`program.stalls` 的 body 也参与重写；组装按**实例名**字典序排序 ⇒ 输出确定；无句柄形参函数时仍早退（产物逐字节不变）。
**8051 现状（实测纠正预设）**：8051 用户函数**本来就支持值形参**（`lower_function` 对非数组形参走 `ParamKind::Scalar` 静态形参槽）**与标量返回值**（`ret: Option<Type>` + `Stmt::Return`/`CallAssign`）⇒ **L2b/L2c 真正实现**（不是点名）；`Program.tasks` 存在（`every` ⇒ Timer0 ISR）。
**结果**：**L2a ✅**（`fn both(a: Gpio.Output, b: Gpio.Output)` 被 `(led,led2)` 与 `(led2,led)` 调用 ⇒ 两份实例 `both__h_led2_led`/`both__h_led_led2`（按实例名排序），体内位操作与形参顺序一致）；**L2b ✅**（`fn bump(dev: Gpio.Output, n: u8) -> u8` ⇒ 实例 `bump__h_led` 形参只剩 `n`）；**L2c ✅**（实例保留 `ret`）；**L2d ✅**（`every` 任务体里调用句柄形参函数 ⇒ ISR 体内 `Call("drive__h_led")`）。仍点名：递归（HIR E7001 先拦、合成 MIR 走后端 E8002）、局部句柄变量作实参、跨模块（prefix）、句柄当值、`fn main` 带句柄形参。
**证据**：`zl-cgen-8051` **135 passed**（+5 单测：L1 逐字节 `D2 B4`/`D2 A0`；L2a 两组合实例名/顺序/位操作；L2b·c 实例形参只剩值形参（`…$n`）、`ret=Some(U8)`、体内 `SETB P3.4`；L2d 任务体 → ISR 里 `Call("drive__h_led")` + Timer0 存在；失败用例：递归/局部句柄实参/main 带句柄形参 ⇒ E8002）；`mcs51_build` **43 passed**（3 条 e2e：L1；L2a `both(led,led2)`+`both(led2,led)`；**L2a+b+c+d 合并**的 `every 2ms` 用例——`fn both(a,b,n:u8)->u8` 被 main 与 `every 2ms` 各调用一次不同组合，HEX↔bin 逐字节、两种 SETB 顺序都在）；**既有 5 个夹具 SHA-256 五项全同**（早退路径未动）。**L2 无新硬件寄存器 ⇒ 无新页号**；真板 ✗。

### 116.3 修"静默丢弃"：AVR/Xtensa 对 `on <periph>.<event>` 必须 E8002 点名（task-132/134）—— 假实现风险

**发现（task-131 设计实测）**：`on <periph>.<event> { … }` 语法/HIR/MIR **本来就有**（MIR `Program.handlers: Vec<EventHandler{handle,event,body}>`；C 后端 `emit_events()` 在 main 上下文轮询实现）；**但 AVR 后端全文没有任何 `program.handlers`/`program.irqs` 读取** ⇒ 事件处理器被**静默丢弃**——同一程序带 `on btn.edge` 与删掉它：`app.hex` **128 B 逐字节相同**（sha256 `30331fae89e5…`）、`app.lst` grep 无 `edge/event/handler` 痕迹；**Xtensa 同样**（`lower()` 只检查 `program.irqs`、无 `handlers` 分支）。8051 已有点名（`lower.rs:762-766`）、C 已实现。
**护栏（两后端各自实现，不实现真 ISR）**：`lower()` 入口 `program.handlers` 非空 ⇒ **E8002**，文案含 `on {handle}.{event}`、**未做 ✗**、"AVR/Xtensa 的 GPIO 边沿/定时器中断向量与事件注册尚未实现"、指引 **C 后端（main 上下文轮询）可用**、明确"本后端拒绝生成（不静默丢弃）"；AVR 同时点名 `program.irqs`（中断服务程序未实现）；Xtensa 保留原有 `irqs` 点名。模块文档同步补说明。
**证据**：`zl-cgen-xtensa` **237 passed**（+1 单测 `event_handlers_are_named_not_silently_dropped`）、`xtensa_build` **37 passed**（+1 e2e：带 `on btn.edge` ⇒ 构建**失败**且 stderr 含 `E8002`+`on btn.edge`+`未做`；同一程序去掉 `on` ⇒ **正常构建**对照）；AVR 侧 `zl-cgen-avr` **128**、`avr_build` **26 passed**（同形 e2e `avr_on_event_handler_is_named_not_silently_dropped`；**修复前证据**：带/不带 `on` 的 sha256 相同 `30331fae…`；修复后无 `on` 程序重新构建 sha256 **仍为 `30331fae…`** = 逐字节不变）。**真 ISR 未做 ✗**：AVR 需 `EICRA/EIMSK/EIFR` 芯片事实 + 向量层；Xtensa 需向量表/trap 入口；8051 需 `IE/TCON` 事实 + 栈预算（41 B/有 ISR 23 B ⇒ 各 ≤9 层）。

### 116.4 第一个真事件功能：`Can.frame` / `Can.error`（C 宿主 + FakeCan）（task-133）

**调研关键结论**：C 后端事件 = **main 上下文轮询**（生成处理器函数 + `zl_tick_body` 按 spec `poll` 模板轮询）；**`zl test` 默认不跑 tick**（测试模式依次调用 test 块），但 **`step(1ms)` → `zl_step_ms()` → 逐毫秒执行同一个 `zl_tick_body()`** ⇒ **测试块里用 `step()` 驱动事件是真触发路径**（本任务 e2e 全部走这条）；`zl build --run` 走主循环轮询，两者共用 tick body。HIR **未强制**"每外设每事件 1 个处理器"（当前多个 `on` 会都被轮询调用——建议后续 E2001 护栏）。
**spec diff（已落地）**：`Can.events` 从空 → **`frame`（poll `zl_can_poll_frame({handle})`）、`error`（poll `zl_can_poll_error({handle})`）**；`Can.doc` 补事件语义；`spec/stdlib.md §4` 事件闭集 `Can` 行改为"已实现：C 宿主 + FakeCan"并补语义（`zl build --run` 主循环轮询 / `zl test` 用 `step(1ms)`；**frame = 电平**（接收 FIFO 有未处理帧、需消费）、**error = 边沿**（自上次查询有 BusError、读到即清）；真机档 E8002；真板 ✗）。未新增 schema 键（沿用 `events: [{name, poll}]`）。
**实现**：`zl_rt.h` 新增契约 `bool zl_can_poll_frame(int h)` / `bool zl_can_poll_error(int h)`；`zl_rt_host.c`：`zl_can_poll_frame` = `can_rx_at[h] < can_rx_count[h]`，新增 `can_error_pending[h]`（`zl_can_send` 的 BusError 分支置位）、`zl_can_poll_error` 读到即清、未 bind 时点名停机；**cgen/HIR/MIR 零改动**（事件轮询路径与闭集校验通用，spec 加条目即接线成功）；**Lead 修**：`zl-rt` 裸机接口白名单 `CHIP_PROVIDED` 补 `zl_can_poll_frame`/`zl_can_poll_error`（与既有 `zl_can_*` 同分类——真机档 `Can` 声明级 E8002 ⇒ 不会链接），`zl-rt` **10 passed**。
**证据**：新 `crates/zl/tests/can_event.rs` **4 passed**（`zl test` 真跑、`step(1ms)` 驱动：① 有帧触发 + 处理器内 `recv()` 逐字段断言（`frames==1`/`fid==0x123`/`flen==2`/`fdata0==0xAA`；再 `step` 仍 1 = 已消费、电平语义正确）；② 无帧不触发（`step(5ms)` ⇒ `frames==0`）；③ error 事件（`error_after(0)`+`send` ⇒ 轨迹 `-> BusError`，`step(1ms)` ⇒ `errors==1`，再 `step` 仍 1 = 边沿清除）；④ 两帧分两次 tick 消费（×1 frames=1/id=0x111、×2 frames=2/id=0x222、×3 仍 2））；**反空转**（`zl_can_poll_frame` 改恒 false ⇒ 用例 1 红，还原绿）；`fake_can` 10 回归；真机档 E8002 既有测试仍绿。
**未做 ✗**：真 ISR 版事件（`on irq` 属 task-131 的 Step 2）、HIR 重复处理器未强制、`Can.last_error()`（spec 草案建议：0=none/1=bus_error/2=ack_error，未加）、真机 CAN、真板 ✗。
**另发现既有 HIR 解析 bug（建议另立项）**：`on <本地 periph>.<event>` 在两种形状下被误当"跨包别名"报 E2001：① 单文件里 `state` 声明在 `periph` **之前**；② 工程同时 `import` 板级包（arduino/uno）+ 芯片包时（同一源文件去掉板级 import 即通过）。本任务 e2e 用的工程形状（无 imports、`periph` 在前）稳定通过。

### 116.5 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 135 ｜ zl-cgen-avr 128 + semantics 73 ｜ zl-cgen-xtensa 237 ｜ zl-cgen 58 ｜ zl-hir 44 ｜ zl-mir 22 ｜ zl-spec 4 ｜ zl-rt 10 ｜ zl-pkg 58 ｜ zl-avr-sim 82
mcs51_build 43 ｜ avr_build 26 ｜ xtensa_build 37 ｜ can_event 4 ｜ fake_can 10 ｜ hal_stm32* 32 ｜ adc_clock_facts 3 ｜ us_now_stm32 4 ｜ busy_wait_stm32 3
check-packages **145/66** ✓ ｜ check-assertions **2329 条 / 124 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 34 配置 / 104 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 116.6 仍未做 / 未验证 ✗

- AVR：u32/f32/记录/数组/指针形参、u32 返回值、递归/可重入、ISR 内调用、可变参数、栈溢出检测；不承诺 avr-gcc/C 互操作；**真 ISR 需 EICRA/EIMSK/EIFR 事实 + 向量层**；
- Xtensa：跨模块/`main`/局部句柄实参、句柄当值、`every` 任务体端到端；**真 ISR 需向量表/trap 入口**；`CAP_SYNC_SW`；
- 8051：句柄形参跨模块等 L2 边界、PWM `hz`/中心对齐/死区/PWMB、ADC `read_mv`/连续/DMA、union 复制/参数/返回值、I²C 多主机/10 位、`baud` 变参/`rx_errors`、UART2-4、ISR 重入（需 `IE/TCON` 事实 + 栈预算）；8051 MIR 级混合宽度反例未加（建议另立项）；
- 事件：`on irq` 真 ISR 语法/语义未定；HIR 重复处理器未强制；`Can.last_error()` 未加；**既有 HIR 解析 bug**（`on <本地 periph>.<event>` 在 `state` 先于 `periph` / 同时 import 板级包时误报 E2001）待立项修；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- Pwm：`hz`；C 真机/Xtensa 三方法（E8002）；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数/PWM 占空/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询只有宿主/sim/寄存器级/编译期证据。

---

## 117 批次·三十七（**不需要真板**）：**AVR 第一个真 ISR（INT0）** ＋ **HIR 事件解析修复/唯一处理器** ＋ **8051 混合宽度核对** ✅（2026-11-09）

### 117.1 AVR 第一个真 ISR：`Gpio.Exti.edge`（INT0/PD2）（task-138）—— "on 事件"从 E8002 升级为真 ISR

**手册事实（pypdf 实抽仓库内 ATmega328P 7810D PDF）**：**INT0 向量 Table 11-1 p.49** No.2「0x0002 INT0」⇒ 向量号 1（本后端 32 KB 用 4 字节 `JMP` 向量 ⇒ **字地址 2**，与 avr-libc `INT0_vect_num 1` 一致）；`EICRA` 数据地址 **0x69**（`– – – – ISC11 ISC10 ISC01 ISC00`，§12.2.1 **p.54** + Register Summary **p.278**；扩展 I/O ⇒ 只能 `LDS/STS`）；`ISc01:0` 语义 **Table 12-2 p.54**：`00` 低电平 / `01` 任意逻辑变化 / `10` 下降沿 / `11` 上升沿；`EIMSK` 数据地址 **0x3D**（I/O 0x1D）bit0=INT0（§12.2.2 **p.55**）；`EIFR` 数据地址 **0x3C**（I/O 0x1C）bit0=INTF0；§12.2.3 **p.55** 原文 "INTF0 becomes set when an edge or logic change on the INT0 pin triggers an interrupt request… The flag is cleared when the interrupt routine is executed. Alternatively, the flag can be cleared by writing a logical one to it. This flag is always cleared when INT0 is configured as a level interrupt."；**PD2 = INT0**（**p.3 Figure 1-1**「PD2 (INT0/PCINT18)」+ §13.3.3 **p.70 Table 13-9**）；`SREG.I` bit7（Register Summary **p.279**）；`SEI` 指令 **p.127** / `RETI` **p.112**（DS40002198）。芯片包补 `[avr.reg] EICRA=0x69/EIMSK=0x3D/EIFR=0x3C`、`[avr.vec] INT0=1`、`pin.pd2.caps += "Gpio.Exti"`，`SOURCE` 增逐条事实行（并修正"Gpio.Exti 未做"的旧结论）。
**方案（真 ISR，不是轮询）**：`on btn.edge`（句柄必须 `periph …: Gpio.Exti on chip.pd2`）在 AVR 上生成：① 初始化（`init_hardware` 内、最终 `SEI` 之前）：`EICRA←0x01`（任意逻辑变化）、`EIFR←0x01`（写 1 清残留 INTF0）、`EIMSK←0x01`（使能 INT0）；PD2 按 `Gpio.Exti` 输入种类清 DDR 位（**不开内部上拉**，spec `Gpio.Exti.pull = none`）；② 向量表 `[avr.vec] INT0`（字地址 2）→ `JMP __isr_int0__`；③ ISR 与 Timer0 ISR 同一套现场保存（`r0`+`SREG`+`r16..r19`+`r24..r27`+`Z` = 12 B；新增 `has_exti_isr` 让"有 ISR 就保存 Z"口径覆盖它）→ 处理器体 → 镜像恢复 → **`RETI`**；`INTF0` 由硬件在响应向量时清（§12.2.3 p.55），代码不额外写。
**边沿极性取舍（spec 未改）**：spec 的 `Gpio.Exti.edge` **没有极性配置项**，C 后端 poll 模板是"每条边沿"口径 ⇒ AVR 取 **`ISC01:0 = 01`（任意逻辑变化）**；rising/falling/low-level 若要暴露需 **spec 扩展**（本任务未擅改 spec/HIR/MIR）。`active_low` 对"任意变化"无影响（不做反相）。
**只支持一条（其余 E8002 点名，不静默丢弃）**：一个处理器、`Gpio.Exti` 句柄、`edge` 事件、INT0=PD2；非 `Gpio.Exti` 句柄（HIR 只按 Gpio 族查事件名，`Gpio.Input.edge` 会被 HIR 放行 ⇒ 这里点名）、非 `edge` 事件、非 PD2（INT1/PCINT）、多个处理器、处理器体内调用用户函数（ISR 与 main 共用 SRAM 临时槽、无重入/栈溢出保护）、`interrupt …` 自定义向量（保持原 E8002）。
**`zl-avr-sim` 扩展**：新增 **INT0 外部中断模型**——`EICRA/EIMSK/EIFR` 寄存器语义（`EIFR` 写 1 清、`EIMSK`/`EICRA` 保留位读 0、`EICRA` 只存 ISC01:0）；PD2 电平注入（沿用 `set_pin_input`），按 ISC 四种模式处理：`01` 任意变化/`10` 下降沿/`11` 上升沿置 `INTF0`；`00` 低电平不置标志、由 `pending_interrupt` 按引脚低电平请求；`EIMSK.INT0=1` 且（边沿模式 INTF0=1 / 电平模式引脚低）⇒ 派发 **INT0 向量字 2**；按 §6.7 p.15 地址最小 ⇒ **最高优先级**；响应 4 周期后清 INTF0。
**证据**：`zl-cgen-avr` **130 passed**（+2：`exti_edge_emits_init_vector_and_reti`——vector word2 = `JMP`、`EICRA` `LDI 1`+`STS 0x69`、`EIFR` `OUT 0x1C`、`EIMSK` `OUT 0x1D` 全在 `SEI` 之前、ISR ≥12 `PUSH`、结尾 `RETI`；`exti_edge_unsupported_shapes_are_point_named`——非 `Gpio.Exti`/非 edge/非 PD2/处理器体调用户函数/多处理器 ⇒ 各 E8002）；`zl-avr-sim` **86 passed**（+4 单测：任意变化派发+向量 2+清 INTF0、上升/下降沿选择、低电平模式、EIFR 写 1 清）；**sim 真跑** `semantics_exti_edge_int0_runs_real_isr`（MIR 构造 `Gpio.Exti on pd2` + 处理器 `state.n = state.n +% 1`：初始化后 `EICRA=01`、`EIMSK.INT0=1`；注入 PD2 **上升沿 ⇒ state.n 0→1**（轨迹含向量字 2）、**下降沿 ⇒ 1→2**；main 用忙循环——**空 `loop {}` 会编成 `RJMP .` 停机点、sim 不再派发中断**，测试已注明）；`avr_build` **27 passed**（+1 e2e：真源码 `periph btn: Gpio.Exti on chip.pd2` + `on btn.edge { state.n = state.n +% 1u8 }` 真构建；HEX 断言 **word2 = INT0 向量 JMP**、`STS 0x69`、`OUT 0x1C`、`OUT 0x1D`（都在 `SEI` 前）、`RETI`）；**反空转**：把 `EIMSK` 初始化写成 0x00 ⇒ 真跑 `state.n` 保持 0 且单测失败（缺 `OUT 0x1D`），还原后全绿；**产物不变**：无 `on` 的程序不进 EXT ISR 代码路径（只在 `program.handlers` 非空时生效）、`Gpio.Exti` 句柄即使无 `on` 也只按输入脚配置（不使能中断）、既有 cgen 128/73 + sim 82 + avr_build 26 全过（`every` 的 Timer0 ISR 无回归）。**未做 ✗**：INT1(PD3)/PCINT0/1/2、`interrupt` 自定义中断、边沿极性（需 spec 扩展）、ISR 体内调用用户函数（E8002）、真板中断延迟/抖动/去抖、真板 ✗。

### 117.2 HIR 事件解析 bug 修复 + "每外设每事件唯一处理器"护栏（task-136）

**① 修既有解析 bug**：`state` 声明在 `periph` **之前**时，顶层 `on bus.frame` 被上一个 periph 吞掉（以前误报"绑两根引脚"E2001）⇒ 现在按"声明顺序无关"解析正确；`on <本地periph>.<事件>` 在**同时 import 板级包 + 芯片包**的工程里也不再误判为跨包别名；**跨包三段路径** `on board.led.edge` 仍明确点名"跨包事件未支持"（不静默）。
**② 新增"每外设每事件只允许 1 个处理器"**：HIR 维护 `event_handlers` 注册表（`(handle, event, 首次 span)`），重复 `on bus.frame` ⇒ **E2001**，note 指出 `handle.event` 与**源码字节偏移**、说明"重复处理器会被轮询两次（事件被处理两遍），请合并成一个处理器"；不同 periph/不同 event 不误报。
**证据**：`zl-hir` **46 passed**（+2：`event_target_after_state_resolves_and_unknown_is_named`——`state` 先于 `periph` 的 `on bus.frame`（单行 state 与多行 state 都覆盖）+ Uart 事件都无诊断、未知事件源仍 E2001；`duplicate_event_handler_is_named`——重复 ⇒ E2001 文案含 `bus.frame`+"只允许"，不同 periph/event 不误报）；新 e2e `crates/zl/tests/event_parse.rs` **3 passed**（真实工程形状：`state` 先于 `periph` + import 板级包 + 顶层 `on btn.edge` ⇒ C 宿主档构建/运行成功且生成物确有事件处理器与轮询）；既有事件相关测试回归（`fake_devices`/`can_event`/`host_e2e`）全绿；**合法单处理器程序产物逐字节不变**。`zl-syntax` 58 / `zl-mir` 22 / `zl-cgen` 58 全绿。

### 117.3 8051 混合宽度算术核对（task-137）—— 核对通过：8051 没有 AVR 那种 bug

**实现现状（为什么结构不同）**：8051 `emit.rs` 的 `type_of(Add/Sub/Mul/Div/Rem)` **要求两边同类型**（否则 `CgError` "混合类型运算"）、`eval(e,dst)` 又要求表达式类型 == 目标槽类型（否则"类型不匹配"）⇒ **隐式混合宽度在 emit 层根本进不来，不会静默算错**；真正支持混合宽度的唯一入口是**显式 `as`**：`Expr::Cast` 覆盖"窄化截断/宽化零扩展"——宽化时逐字节搬 `min(from,to)`，**多出来的目标字节发 `CLR A` 再存** ⇒ 没有高字节残留；多字节 `ADD/ADDC/SUBB` 进位链、`MUL AB` 部分积、移位-减长除都作用在**同宽**的 DATA 临时槽上（`temp_pair(ty)` 按结果类型分配），无"窄槽装宽值"路径；比较（`Cond`）按操作数类型选 `cond_u8/u16/u32`，混合比较同样只经显式 Cast 到同宽。
**复现（MIR 级绕过 HIR，`Exec8051` 真跑）**：新增 2 条 crate 单测（**生产代码零改动**）：`mixed_width_arith_via_explicit_casts_runs`——`500u16 - (7u8 as u16)`=**493**、`(7u8 as u16) + 500u16`=**507**（窄操作数在左侧）、`300u16 * (3u8 as u16)`=**900**、`256u16 > (7u8 as u16)`=**true**、u32 宽化 `70000u32 - (3u16 as u32)`=**69997**；机器码断言宽化必须出现 `CLR A`（`E4`）；`mixed_width_without_cast_is_named_not_silently_wrong`——直接 `u16 - u8`（无 Cast）⇒ `compile` 必须返回 Err（"混合类型运算"/"类型不匹配"），**不允许编过**（这正是"不会有静默错值"的证据）。
**结论**：**8051 本来正确**（与 AVR 的 bug 形态不同：8051 是"显式 Cast + 零扩展"口径，且隐式混合宽度被点名），**无需修 bug**；加 2 条回归防退化——谁把 `Cast` 宽化的 `CLR A` 清零删掉 ⇒ 493/507/69997 数值断言红；谁把 `type_of` 放宽成隐式提升却没加零扩展 ⇒ "应报错"测试变"编过"⇒红。**既有产物逐字节不变**：无生产代码改动，重建 5 个 `mcs51_build` 夹具 SHA-256 **五项全同**。**未做 ✗**：8051 目前不支持隐式混合宽度（需显式 `as`，HIR 同样要求）——语言层口径；若将来放开隐式提升，需在 8051 `lower` 自动插 `Cast`（宽化零扩展已实现且被回归锁定）；真板 ✗。

### 117.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（Lead 修 event_parse.rs 一处 doc list 缩进 lint）
zl-syntax 58 ｜ zl-hir 46 ｜ zl-mir 22 ｜ zl-cgen 58 ｜ zl-cgen-8051 137 ｜ zl-cgen-avr 130 + semantics 74 ｜ zl-avr-sim 86 ｜ zl-spec 4 ｜ zl-rt 10 ｜ zl-pkg 58 ｜ zl-cgen-xtensa 237
avr_build 27 ｜ mcs51_build 43 ｜ event_parse 3 ｜ can_event 4 ｜ fake_can 10 ｜ xtensa_build 37 ｜ hal_stm32* 32
check-packages **145/66** ✓ ｜ check-assertions **2345 条 / 125 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 34 配置 / 104 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 117.5 仍未做 / 未验证 ✗

- AVR：INT1/PCINT 组、`interrupt` 自定义中断、边沿极性（需 spec 扩展）、ISR 体内用户函数调用、u32/f32/记录形参、递归、栈溢出检测、与 avr-gcc 互操作（不做）；真板中断延迟/抖动/去抖 ✗；
- 事件：`on irq` 语法/语义定稿（AVR INT0 已真跑，可据此推动 spec 的 `irq` 能力字段）、8051/Xtensa 真 ISR（需 IE/TCON 事实 + 栈预算 / 向量表）、`Can.last_error()`；
- Xtensa/8051：句柄形参跨模块等边界、`CAP_SYNC_SW`、Capture/Fault 中断；
- 8051：PWM `hz`/中心对齐/死区/PWMB、ADC `read_mv`/连续/DMA、union 复制/参数/返回值、I²C 多主机/10 位、`baud` 变参/`rx_errors`、UART2-4、ISR 重入；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- Pwm：`hz`；C 真机/Xtensa 三方法（E8002）；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数/PWM 占空/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询/EXTI 中断只有宿主/sim/寄存器级/编译期证据。

---

## 118 批次·三十八（**不需要真板**）：**`Gpio.Exti.edge` 边沿极性（spec 扩展 + AVR）** ＋ **`PwmCapture.sync()`** ＋ **8051 `read_mv` 底层能力** ✅（2026-11-09）

### 118.1 spec 扩展 `Gpio.Exti.edge` 边沿极性 + AVR 落地（task-140）—— 真 ISR 从"任意变化"扩到三档

**spec diff（已落地）**：`spec/stdlib.json` 的 `Gpio` 族 config 新增 **`edge: u32`**——**1 = rising / 2 = falling / 3 = any**（与 `PwmCapture.edge` 同编码风格）；`gen-stdlib` 重生成 → **23 种类 / 35 配置 / 105 方法 / 25 内建**；`spec/stdlib.md` 的 §4 事件表 `Gpio.Exti.edge` 行补极性说明 + 声明期配置表加 `Gpio.edge` 行。
**兼容性取舍（明确偏离任务建议"必填"）**：**缺省 = 3（任意逻辑变化）而非必填**——旧写法 `periph btn: Gpio.Exti on chip.pd2` 必须继续可用且**产物逐字节不变**（task-138 的 AVR 就是 01 任意变化）；若必填会让所有旧程序报错、与"既有产物不变"硬性要求冲突。因此「edge 缺」**不是** E8002；只有 `0`（低电平）与 `4+`（非法）才 E8002。
**HIR/MIR 落点**：**HIR 无需改代码**（periph 配置参数由 `zl_spec::config_of(family,name)` 白名单 + `cf.ty` 类型检查自动放行 u32；拼错/类型错仍是 E9210/E9211）。**MIR** 在 `lower_periph` 从 CST 读 `edge`（与 `resolution_bits`/`continuous`/`invert` 同一既有做法），并在**降级期**做值域/适用种类校验：`Some(1..=3)` 且 kind==`Gpio.Exti` ⇒ 写 `Program.exti_edge: BTreeMap<String,u32>`（外设全局名→极性）；缺省 ⇒ 表无条目（后端按 3 处理）；`edge=0` ⇒ **E8002**（低电平触发是电平语义，与 `on … .edge`「每条边沿一次」不同，数据手册 §12.2.3 p.55 电平模式 `INTF0` 恒清）；`4+`/非字面量 ⇒ E8002；写在非 `Gpio.Exti` 的 `Gpio.*` 上 ⇒ E8002（无意义配置不静默忽略）。**放在 `Program` 侧表而不是 `Periph` 字段**：`Periph` 是多后端测试手搭的字面量（含 8051 等），加字段会破坏不在写域的 crate；`Program` 侧表与 `pwm_pair_carrier`/`pwm_capture_cfg` 同一先例。
**AVR ISC 映射（数据手册 §12.2.1 p.54 / Table 12-2 p.54）**：`edge=1 → 0b11`（上升沿）、`2 → 0b10`（下降沿）、`3`/缺省 → `0b01`（任意逻辑变化）；实现 `Cg.exti_isc` 在 `init_hardware` 里 `LDI r16,exti_isc; STS 0x0069,r16`（EICRA 数据地址 0x69，扩展 I/O ⇒ STS），其余初始化（EIFR 写 1 清、EIMSK.INT0=1、SEI）与 task-138 相同；`0`/非法值 AVR 侧兜底再 E8002（防手搭 MIR）；**缺省与显式 `edge = 3` 整份机器码逐字节相同**（单测断言）；无 `on` 的程序完全不进新代码路径。
**C 后端取舍**：C 事件是 **main 上下文轮询** `zl_gpio_poll_edge({handle})`（spec poll 模板），**没有极性参数**、无法表达上升/下降沿 ⇒ **声明级 E8002 点名**：`Gpio.Exti(edge = 1|2)` 一律报错并提示"用 `edge = 3`（任意变化，缺省）或换 AVR 后端（真 ISR）"，**不静默忽略**；`edge=3`/缺省**行为与生成物逐字符不变**（测试断言 `edge = 3` 与不写 edge 的 C 源完全相同）；`edge` 写在非 `Gpio.Exti` 上同样 E8002。**不在 C 宿主加极性**：`crates/zl-rt` 不在本任务写域，且宿主 `zl_gpio_poll_edge` 是"每拍有无边沿"的无状态 poll，加极性需改运行期接口（另立项）。
**sim 真跑证据（spec 级源码，三档）**：`zl-avr-sim` **无需改执行器**（task-138 已按 §12.2.1 p.54 建模 `EICRA.ISC01:0` 四档、`EIMSK`、`EIFR`、INT0 向量字 2）；新增 `crates/zl-cgen-avr/tests/semantics.rs` 三条 spec 级真跑（`zl_mir::compile` 走语法→HIR→MIR；源码 `periph btn: Gpio.Exti(edge = N) on chip.pd2` + `on btn.edge { state.n = state.n +% 1 }`；单文件 `compile` 不装载包引脚表，测试里把 PD2=INT0 的芯片事实补上，`edge` 本身仍由全链路解析，代码注释已说明）：**edge=1** ⇒ `EICRA=0b11`，上升沿 ⇒ state.n=1、下降沿 ⇒ 仍 1；**edge=2** ⇒ `EICRA=0b10`，上升沿 ⇒ 0、下降沿 ⇒ 1；**edge=3** ⇒ `EICRA=0b01`，上升沿 ⇒ 1、下降沿 ⇒ 2（两条边沿都触发）。
**证据**：`zl-cgen-avr` **132 passed**（+2 lib：三档 EICRA 写值逐字节 + 缺省/显式 3 产物逐字节相同 + 非法值 0/4、非 `Gpio.Exti` 带 edge ⇒ E8002）+ semantics **77 passed**（+3 spec 级真跑）；`avr_build` **29 passed**（+2 e2e：三档 HEX 里 `STS 0x0069` 前的 `LDI r16` 分别为 3/2/1；`edge=0`/`edge=4` 构建失败含 E8002+原因）；`zl-cgen` **60 passed**（+2：C 后端 edge=1/2 声明级 E8002；edge=3 与不写 edge 的 C 源逐字符相同）；`zl-mir` **23 passed**（+1：三档合法值进 `Program.exti_edge`、缺省无条目、0/4/写在 `Gpio.Input` 上 ⇒ E8002）；**既有产物逐字节不变**（旧写法缺省⇒按 3 处理，AVR 机器码与 task-138 完全一致；既有 avr_build 27 条逐字 HEX 断言全过；`every` Timer0 ISR 无回归）。**未做 ✗**：低电平触发（`edge=0`，电平语义 ≠ 每条边沿一次，E8002 点名）、非常量/常量表达式 edge（`node_setting_u32` 只认整数字面量 ⇒ E8002）、C 后端极性（轮询无极性参数 ⇒ 声明级 E8002；将来需改 `crates/zl-rt` poll 接口）、Xtensa/8051 的 `Gpio.Exti`（种类本身未实现 ⇒ 整条 E8002）、`spec` config 是**族级**的（`edge` 写在 `Gpio.Input` 等上 HIR 会先按族放行，随后 MIR/C/AVR 一律 E8002 点名；想 HIR 就拒需 per-path config，更大改动未做）、真板沿抖动/去抖/中断延迟 ✗。

### 118.2 `PwmCapture.sync()`：`CAP_SYNC_SW`（CAP_TIMER_CFG bit5）软件同步触发（task-142）

**TRM 事实（实抽）**：**`MCPWM_CAP_TIMER_CFG(0x00E8)` p.1401 Register 36.59**：`CAP_SYNC_SW` = **bit5**（WT），原文「**When reg_cap_synci_en is 1, write 1 will trigger a capture timer sync, capture timer is loaded with value in phase register**」⇒ **前置条件 `CAP_SYNCI_EN=1`（即写了 `timer`）**，否则写 bit5 **静默不生效**；`CAP_TIMER_PHASE(0x00EC)` **p.1401 Register 36.60**：同步事件上装载的相位值（已由 task-119 的 `timer_phase` 写入）；**没写 `timer_phase` 时相位寄存器为复位值 0**，sync 会重载 0（合法、不报错，已写进 spec 文档）；§36.3.4.2 **p.1360**："…**Sync event can also generate by setting `MCPWM_CAP_SYNC_SW`**"。
**spec diff（已落地）**：`PwmCapture.methods` 新增 **`sync() -> ()`**（C 模板 `zl_pwm_capture_sync({handle})`）；`timer` config 文档补一句"也是 `sync()` 的前置条件"；`gen-stdlib` 重生成 + `--check` 绿（**23 种类 / 35 配置 / 105 方法**）；`spec/stdlib.md` 加 `sync()` 方法行（含 TRM 原文、前置条件、phase=0 语义）。
**实现（Xtensa）**：facts `McpwmFacts::CAP_SYNC_SW_BIT = 5`（注释引 p.1401 原文）；语句位置分派 `Stmt::Expr(Expr::Periph{method:"sync"})` + 句柄是 `PwmCapture` ⇒ `capture_sync(handle)`；`capture_sync()` **读-改-写 `CAP_TIMER_CFG`**（`l32i` → `OR (1<<5)` → `s32i`），保留 `CAP_TIMER_EN`/`CAP_SYNCI_EN`/`CAP_SYNCI_SEL` 其它位；不新增初始化写；**非法组合点名**：`program.uses_periph_method(handle, "sync")` 且该捕获声明的 `timer` 未写 ⇒ **E8002**（文案引 p.1401/p.1360：没有同步输入就没有"同步"可触发，避免"写了不生效"）；C/AVR/8051 族级 E8002 已有；**不调用 `sync()` ⇒ 零写、既有产物不变**。
**证据**：`zl-cgen-xtensa` **238 passed**（+1：`mcpwm_capture_sync_writes_cap_sync_sw_and_preserves_other_bits`——facts bit=5；配 `timer=0, timer_phase=8000` + `cap.sync()` 的 `CAP_TIMER_CFG` 写序列 = **`[7, 39]`**（初始化 7 = EN|SYNCI_EN|SEL(timer0)，sync RMW 只加 bit5、其它位保留）；不调用 ⇒ 无 bit5 写（零写边界）；没配 `timer` 调 `sync()` ⇒ E8002）；`xtensa_build` **38 passed**（+1 e2e：① `timer=0, timer_phase=8000` + `cap.sync()` 构建成功，LST 里 `CAP_TIMER_CFG(0x00E8)` 的 `s32i` **≥2 次**（初始化 + sync RMW），MOVI 常量含 **`1<<5 = 32`**；② 没写 `timer` 就 `sync()` ⇒ 构建失败、stderr 含 `E8002` + sync/timer；③ 对照：同捕获程序不调用 `sync()` 只用 `read_ticks()` ⇒ 正常构建）；**既有产物 `app.hex` 改动前后 `cmp` 完全一致**。**未做 ✗**：`CAP_SYNC_SW` 只在同步模式（`timer` 已配）下暴露（无 `timer` 的"自由运行捕获定时器软件复位"语义未定 ⇒ E8002）；`timer_phase` 未写时重载 0（硬件复位值行为，已文档化）；中断/回调仍只设计；`read_and_clear` 仍不做；真板 ✗（触发后按 phase 重载的实际时刻/值只能上板量）。

### 118.3 8051 ADC `read_mv()` 底层能力（task-141）—— **语言层仍 spec pending，如实记录**

**手册事实/页号/证据等级（STC8H 手册，印刷页 = PDF 页 − 22）**：内部参考 **BGV = 1.19 V**：标准值 **1190 mV（04A6H）**、误差约 **±1%**、**不受 VCC 影响**（可校准/反推）——§19 表头 **p.677**（PDF 699）；`CHIPID7/8` 说明 **p.245**（PDF 267）。**BGV 出厂校准值读法**：`CHIPID7=0xFDE7H`、`CHIPID8=0xFDE8H`（高/低字节，单位 **mV**）；也可从 Flash 0x3FF7 / RAM idata 0xEF 读——印刷 **p.245**、§8.5.1-8.5.3 **p.249-255**。**ADC 通道 15 = 内部 1.19V**（不是引脚通道）——§19.1.1 通道表 **p.678-679**（PDF 700-701）；12 位右对齐 `ADC_RES`=D11:D8、`ADC_RESL`=D7:D0（§19.1.2 **p.679**、§19.1.3 **p.680**）；**手册示例公式** `vcc = (int)(4096L * BGV / res)`（`BGV`=mV 值、`res`=通道 15 读数）——§19.6 示例 **p.697**（PDF 719）⇒ **证据等级 A（手册示例）**；"先按满量程算 VCC、再换算目标通道 mV"这步 = **B（分压关系推导）**。
**算式与精度（实现口径）**：`mv = raw_adc * 1190 / raw_bgv`（整数截断）。这是手册示例公式的**代数等价形**（先约去 4096，避免两次中间取整；手册示例 p.697 本身用 4096）；与任务里的 `×4095` 版本在注入点 `(2048,1000)` 结果相同（都是 2437）。**精度**：BGV 用**标称 1190 mV**（**未读 CHIPID7/8 每片校准值 ⇒ ±1% 误差，未做 ✗**）；单次转换（多次平均未做）；真板 ✗。**边界/guards**：`raw_bgv = 0` ⇒ **确定停机 trap**（不返回假值）；商 > 65535（raw_bgv 太小 ⇒ VCC 超 u16 量程）⇒ **停机 trap**（不夹取）。
**位宽/除法方案**：`raw_adc*1190 ≤ 4095*1190 = 4,873,050` 需要 **u32**（u16 会溢出）；8051 只有 8 位 `DIV AB`，通用 `divmod_places` 要 3 个 u32 槽 + 1 个 u8 计数槽（read_mv 临时槽预算不够）⇒ 实现**专用 u32÷u16 恢复余数长除**（`divmod_u32_by_u16`：u16 余数 + 进位位处理 17 位中间值，复用乘法的两个 u16 槽）——**精确整除/取余，不是近似**；`raw*1190` 用 `mul_u16_to_u32`（16×16→32 部分积累加）。
**实现**：IR `Stmt::AdcReadMv { pin, channel, adccfg, dst }`（文档含全部页号/证据等级/精度/guard）；`emit_adc_convert`（把原 `read()` 的转换序列抽出来，**字节不变**）+ `emit_adc_read_mv`（**两次转换**：通道 15 的 `0x8F`/`0xCF`、目标通道的 `0x80`/`0xC0`；随后 u32 乘、u32÷u16 长除、量程检查、写回 u16）+ 两个算术 helper；Exec8051 ADC 改为**按通道区分**（通道 15 读注入的 `adc_bgv`，其它读 `adc_value`），新增 `set_adc_bgv()`。
**真跑/反空转证据**：`adc_read_mv_computes_millivolts_via_bgv`（Exec8051 真跑机器码）：注入 `raw_adc=2048, raw_bgv=1000` ⇒ **mv = 2048*1190/1000 = 2437**（先算精确期望再断言）；边界 `raw=0 ⇒ 0`、`raw=4095 ⇒ 4873`、`raw=100, bgv=4095 ⇒ 29`；`raw_bgv=0` ⇒ 停机 trap；`raw_bgv=1`（商 4,873,050 > 65535）⇒ 停机 trap；形状：两次转换（`75 BC 8F`/`75 BC CF` 通道 15、`75 BC 80`/`75 BC C0` 目标通道）+ 系数 1190（`04A6H` 立即数）都在机器码里；**反空转**：数值断言 + trap 用例（改坏系数/算式 ⇒ 2437/4873 立刻红）。
**既有 `read()` 产物逐字节不变**：ADC `read()` 的转换序列抽成 `emit_adc_convert` 但**字节完全不变**——重建 ADC e2e 夹具 `app.bin` SHA-256 = `26f5719e…b0`，与 task-117 记录**完全相同**；`mcs51_build` **43 passed**。
**⚠️ 语言层状态**：`spec/stdlib.json` 的 `AnalogIn`/`Adc` 里 **`read_mv` 仍在 `pending`**（不是方法，HIR 不认）⇒ **ZL 源码目前无法调用 `adc.read_mv()`**，因此**任务要求的 `mcs51_build` e2e（ZL 程序 HEX + 两次转换序列）被 spec 挡住，未做 ✗**（不是实现缺失，是语言面未提升；报告已给 spec diff 提案：method + `ret u16` + C 运行时 `zl_analog_read_mv` + 其它后端实现/点名，下一步需 Lead 批准后跨 crate 落地；8051 侧能力已就绪，解禁后只需在 `lower` 接线）。

### 118.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（Lead 修 xtensa_build.rs 一处多余 cast）
zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 60 ｜ zl-cgen-8051 138 ｜ zl-cgen-avr 132 + semantics 77 ｜ zl-avr-sim 86 ｜ zl-cgen-xtensa 238 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 29 ｜ mcs51_build 43 ｜ xtensa_build 38 ｜ event_parse 3 ｜ can_event 4 ｜ fake_can 10 ｜ hal_stm32* 32
check-packages **145/66** ✓ ｜ check-assertions **2358 条 / 125 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 35 配置 / 105 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 118.5 仍未做 / 未验证 ✗

- **语言层 `read_mv`（spec pending）**：8051 底层能力已就绪但 ZL 源码不可调用；需 spec 提升 + C 运行时 `zl_analog_read_mv` + AVR/Xtensa 实现或点名 + HIR/MIR/测试；`CHIPID7/8` 每片 BGV 校准值、多次平均；
- AVR：INT1/PCINT 组、`interrupt` 自定义中断、ISR 体内用户函数调用、u32/f32/记录形参、递归、栈溢出检测；C 后端 `Gpio.Exti` 极性（需改 `zl-rt` poll 接口）；
- 事件：`on irq` 语法/语义定稿、8051/Xtensa 真 ISR（需 IE/TCON 事实 + 栈预算 / 向量表）、`Can.last_error()`；
- Xtensa/8051：句柄形参跨模块边界、Capture/Fault 中断、`CAP_SYNC_SW` 的自由运行语义（无 timer 时）；
- 8051：PWM `hz`/中心对齐/死区/PWMB、ADC 连续/DMA、union 复制/参数/返回值、I²C 多主机/10 位、`baud` 变参/`rx_errors`、UART2-4、ISR 重入；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- Pwm：`hz`；C 真机/Xtensa 三方法；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数/PWM 占空/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询/EXTI 中断/边沿极性只有宿主/sim/寄存器级/编译期证据。

---

## 119 批次·三十九（**不需要真板**）：**8051 union 复制/形参/state 字段** ＋ **AVR INT1（PD3）双向量真 ISR** ✅（2026-11-09）

### 119.1 8051 union 复制 / 作形参 / state 字段（task-145）

**布局与指令取证**：union 值 = **tag 槽**（u8，变量本名）＋ **payload 槽**（`<名>__pl`，按变体载荷最大宽度取 u8/u16/u32）；**tag-only union 不分配 payload 槽**（规则不变）；`match` 降 If 链（tag 比较）+ 值位置 match = 结果槽；`state` 字段命名 `state_<字段>` / `state_<字段>__pl`。复制走 `ir::Stmt::Assign`，emit 发 **`MOV A,direct`（E5）+ `MOV direct,A`（F5）** 逐段复制；**tag+payload ≤ 5 字节**（1+4），无循环、无 DMA；本后端静态槽恒在 DATA ⇒ 不存在 DATA↔XDATA 混合。指令出处：STC8H 手册指令集 **PDF p.386-388 / 印刷 p.364-366**。
**L1 复制 ✅**：`let b = a`、`a = b`、`state.u = a`、`let b = state.u` 全部落地（tag + payload 整块复制；tag-only union 只复制 tag）。实现：`union_expr_slots`（Local/StateField→槽）、`union_target_slots`（赋值目标）、`union_copy_stmts`。
**L2 作形参 ✅**：**不需要新 `ParamKind::Aggregate`**——复用静态形参槽机制，把 union 形参拆成 **tag（u8）+ payload（载荷宽度）两个 `ParamKind::Scalar` 形参**（无载荷 union 只 1 个）；调用点 `lower_call` 把实参拆成两个 IR 实参（整块复制）；函数体内 `match u` 直接用形参槽。**实参只做 union 局部变量 / `state` 字段**；字面量构造（`A(…)`）作实参 ⇒ **E8002 点名**（先 `let x = A(…)` 再传）。
**L3 作返回值 ✗ E8002 点名**：8051 只有**标量**返回槽（`ret: Option<Type>`），聚合返回需要调用方缓冲/指针约定——明确点名"返回 union 未做，请传 `inout` 目标或拆 tag+payload"，**不硬凑**。
**L4 `state` 字段是 union ✅**：`state_<字段>` / `state_<字段>__pl` 槽布局、读写、复制、`match state.u` 全部支持。初值：零标量 ⇒ 不落代码（既有一致口径）；`Init::Variant(无载荷变体)` ⇒ 写 tag；**带载荷变体的初值 ⇒ E8002 点名**（MIR `Init` 只有变体下标、**不携带载荷值**，缺什么已说清）。
**证据**：crate 单测 `union_copy_param_and_state_field_run`（Exec8051 真跑）：① L1 `let a = Lux(300); let b = a; let out = match b { Lux(v)=>v … }` ⇒ **out = 300**；② L2 `fn show(u: U) { match u { Lux(v) => state.out = v … } }` + `show(a)`（a=Lux(7)）⇒ **state_out = 7**；③ L4 `state.u = Lux(5)` → `let b = state.u` → match ⇒ **state_out = 5**；④ L3 `fn pick() -> U` ⇒ lower 返回 Err、消息含"返回 union"；`mcs51_build` **45 passed**（+2 e2e：① `mcs51_union_copy_param_state_build`——`type U = Lux(u16)|NoData`、`type P = On|Off`；`let b = a`、`fn show(u: U) -> u8`、`state.p = Off`、`let q = state.p`、match ⇒ 构建成功，HEX↔`app.bin` 逐字节相同、断言 **≥2 组 `E5 src / F5 dst` 复制序列** + tag 常量写入；② `mcs51_union_return_is_named`：`fn pick() -> U` ⇒ E8002 + "返回 union"；加上 task-113 的 2 条，union e2e 共 4 条全过）；**既有产物逐字节不变**（既有 union 夹具 SHA-256 与改前相同：`union-payload = 9993685e…8551`、`union-wide = d02d7f99…b97c`；核心 5 夹具 SHA 五项全同）；**反空转**：Exec8051 断言 300/7/5 三个数值——若复制漏 tag 或漏 payload、或 state 槽读写错，数值立刻变 0/错；e2e 的复制序列字节断言也抓形状退化。**未做 ✗**：union 作返回值（L3）、union 字面量构造直接作实参（先 `let`）、`state` union 的**带载荷变体初值**（MIR `Init` 不携带载荷值）、记录/数组作形参仍是既有点名、真板 ✗。

### 119.2 AVR 真 ISR 扩展：INT1（PD3）双向量（task-146）

**手册事实（pypdf 实抽 ATmega328P 7810D PDF）**：**INT1 向量 Table 11-1 p.49** No.3「0x0004 INT1 External interrupt request 1」⇒ 0 起算向量号 **2**；32 KB 4 字节 JMP 向量 ⇒ **字地址 4**（avr-libc `iom328p.h` 的 `INT1_vect_num 2` 一致）；`EICRA`：**`ISC11:10` = bit3:2**（INT1）、`ISC01:0` = bit1:0（INT0），四档 `00` 低电平 / `01` 任意变化 / `10` 下降沿 / `11` 上升沿——**§12.2.1 p.54** + **Table 12-1 p.54**，数据地址 0x69（Register Summary p.278）；`EIMSK` **bit1 = INT1** 使能（§12.2.2 **p.55**；数据地址 0x3D / I/O 0x1D）；`EIFR` **bit1 = INTF1**（**写 1 清**、执行向量时清，§12.2.3 **p.55**；数据地址 0x3C / I/O 0x1C）；**PD3 = INT1**（**p.3 Figure 1-1**「(PCINT19/OC2B/INT1) PD3」+ §13.3.3 **p.70 Table 13-9**）。芯片包补 `[avr.vec] INT1 = 2`、`pin.pd3.caps += "Gpio.Exti"`，`SOURCE` 增 INT1 向量/PD3/ISC11:10/EIMSK bit1/EIFR bit1 事实行，并把旧"INT1 未做"更新为"INT1 已做、PCINT 组未做"。
**双 ISR 设计**：`AvrExti` 扩成 INT0/INT1 两脚事实（`int1_port/int1_bit` + `is_int1` + `line_of`）；`Cg` 的单个 `exti_body/exti_isc` 改为 **`extis: Vec<ExtiCfg>`**（`line` 0/1、handle、body、isc）；每个处理器编译成**独立 ISR**：`__isr_int0__` / `__isr_int1__`，各自与 Timer0 ISR 同一套 12 B 现场保存 + 镜像恢复 + `RETI`；向量表按 `[avr.vec] INT0=1/INT1=2` 分别 JMP（字 2 / 字 4）。
**处理器约束**：最多两个、**每条线一个**；同一引脚两个处理器、超过两个、非 PD2/PD3（PCINT 组）、非 `Gpio.Exti`、非 `edge` 事件、低电平 `edge=0`、处理器体调用户函数 ⇒ **E8002 点名**（不静默、不假实现）。
**初始化（双线共存时）**：`EICRA` **一次写两 nibble**（`isc0 | isc1<<2`；未用线 nibble=0、该线未使能，安全）；`EIFR` 写 mask（用到的线写 1 清）；`EIMSK` 写 mask（bit0/bit1 使能）；最后统一 `SEI`。`edge` 极性沿用 task-140：1→`11`、2→`10`、3|缺省→`01`，对 INT1 放进 bit3:2（单测逐字节）。**INT0-only 产物不变**：只有 INT0 时 `EICRA=0x01`、`EIFR=0x01`、`EIMSK=0x01`、向量表只有字 2（word4 不是 JMP）——与 task-140 完全一致；单测显式断言 word4≠0x940C。
**`zl-avr-sim` 扩展**：INT1 模型——PD3 注入（`set_pin_input(3,3,…)`）、`EICRA` bit3:2 四档、`EIFR` bit1 INTF1、`EIMSK` bit1、`Irq::ExtInt1` **向量字 4**、响应时硬件清 INTF1；低电平模式按引脚低电平请求；优先级 pending 顺序 INT0（字 2）→ INT1（字 4）→ 其它（§6.7 p.15 "lower address … higher priority"）。
**证据**：`zl-cgen-avr` **136 passed**（+4：`exti_int1_emits_nibble_vector_word4_and_reti`——word4=JMP、EICRA 写 `0x04`（ISC11:10=01 在 bit3:2）、EIFR/EIMSK 写 `0b10`、RETI；`exti_int1_edge_polarity_maps_to_shifted_nibble`——edge 1→`0x0C`、2→`0x08`、3|缺省→`0x04`；`exti_int0_int1_combined_init_vector_and_two_isrs`——EICRA 一次写 `0b1011`、EIFR/EIMSK `0b11`、word2/word4 都是 JMP、两个 RETI、两 ISR 各自 ≥12 B 现场；`exti_duplicate_pin_or_too_many_handlers_point_named`——同线重复/三个处理器 ⇒ E8002）+ semantics **80 passed**（+3 spec 级真跑：`semantics_exti_int1_any_change_runs_real_isr`——`periph b1: Gpio.Exti(edge = 3) on chip.pd3` + `on b1.edge`，EICRA=0b0100、EIMSK/EIFR bit1，PD3 上升/下降 ⇒ `state.n0` **1 → 2**；`semantics_exti_int1_rising_only`——`edge=1` ⇒ EICRA=0b1100，上升沿 1、下降沿不再触发；`semantics_exti_int0_int1_two_handlers_run_independently`——pd2+pd3 两处理器，EICRA=0b0101、EIMSK=0b11，PD2 边沿只动 `n0`、PD3 边沿只动 `n1`，轨迹含向量字 2 与 4）；`zl-avr-sim` **89 passed**（+3 单测：INT1 任意变化派发/清 INTF1、INT1 上/下降沿选择、INT0+INT1 同时 pending 时 INT0 先（轨迹顺序 + 两个 ISR 各自 `INC`））；`avr_build` **31 passed**（+2 e2e：`avr_exti_int1_emits_vector_word4_and_nibble`——word4=INT1 向量 JMP、EICRA `LDI 0x04 + STS 0x69`、EIFR `OUT 0x1C`=0x02、EIMSK `OUT 0x1D`=0x02、RETI；`avr_exti_int0_int1_dual_vectors_and_nibbles`——word2 & word4 双向量、EICRA 一次写 `0x0B`（INT0=11 | INT1=10<<2）、EIFR/EIMSK `0x03`、两个 RETI；既有 INT0-only e2e 加断言「word4 不是 JMP ⇒ 无 INT1 向量」）；**反空转**：把初始化里 INT1 的 `EIMSK` 位写错（只 `mask |= 1<<0`）⇒ `semantics_exti_int1_any_change_runs_real_isr` **FAILED** 且单测 `exti_int1_emits_nibble_vector_word4_and_reti` **FAILED**，还原后全绿。**未做 ✗**：PCINT0/1/2 组（`PCICR`/`PCIFR`/`PCMSK*` 未入 facts、未建模）；低电平触发（`edge=0`，电平语义 ⇒ E8002）；每线最多一个处理器、总共最多两个；处理器体不允许调用用户函数（ISR 与 main 共用 SRAM 临时槽、无重入/栈溢出保护）；sim 不建模引脚同步器/I/O clock 门控（§12 p.53）；**真板中断延迟/抖动/去抖/中断嵌套优先级配置 ✗**。

### 119.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 60 ｜ zl-cgen-8051 139 ｜ zl-cgen-avr 136 + semantics 80 ｜ zl-avr-sim 89 ｜ zl-cgen-xtensa 238 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 31 ｜ mcs51_build 45 ｜ xtensa_build 38 ｜ event_parse 3 ｜ can_event 4 ｜ fake_can 10 ｜ hal_stm32* 32
check-packages **145/66** ✓ ｜ check-assertions **2375 条 / 125 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 35 配置 / 105 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 119.4 仍未做 / 未验证 ✗

- 8051：union 返回值/字面量构造实参/带载荷变体初值；PWM `hz`/中心对齐/死区/PWMB、ADC 连续/DMA、I²C 多主机/10 位、`baud` 变参/`rx_errors`、UART2-4、ISR 重入；
- AVR：PCINT0/1/2 组、`interrupt` 自定义中断、ISR 体内用户函数调用、u32/f32/记录形参、递归、栈溢出检测；C 后端 `Gpio.Exti` 极性（需改 `zl-rt` poll 接口）；
- 事件：`on irq` 语法/语义定稿、8051/Xtensa 真 ISR（需 IE/TCON 事实 + 栈预算 / 向量表）、`Can.last_error()`；
- 语言层：`Adc.read_mv` 提升（task-144 进行中）；
- Xtensa/8051：句柄形参跨模块边界、Capture/Fault 中断；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- Pwm：`hz`；C 真机/Xtensa 三方法；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数/PWM 占空/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询/EXTI 中断/边沿极性只有宿主/sim/寄存器级/编译期证据。

---

## 120 批次·四十（**不需要真板**）：**`Adc.read_mv()` 语言层解禁（四后端收口）** ＋ **§117.2 事件解析根因校正** ✅（2026-11-09）

### 120.1 `Adc.read_mv()` 语言层解禁：spec 提升 + 8051 接线 + C 宿主契约 + AVR/Xtensa 点名（task-144）

**spec diff（已落地）**：`AnalogIn`（`paths:["AnalogIn","Adc"]`）新增方法 **`read_mv() -> u16`**，C 模板 `zl_analog_read_mv({handle})`；`pending` 从 `["read_mv"]` → **`[]`**；`gen-stdlib` 重生成 + `--check` 绿 → **23 种类 / 35 配置 / 106 方法 / 25 内建**；`spec/stdlib.md` 的 `Adc` 行更新为四后端实现状态（含真板 ✗）。**HIR/MIR 零改动**（方法白名单来自 spec、`Expr::Periph` 方法透传）。
**各后端状态**：
- **8051 ✅**：`lower` 把 `Expr::Periph{method:"read_mv"}` 接到 `ir::Stmt::AdcReadMv`（与 `read()` 共用 `adc_setup` 的通道/`ADCCFG`/时钟推导；`AnalogIn`/`Adc` 两种句柄都覆盖；`read()` 路径不变）；语义 = 内部 **1.19V BGV**（ADC 通道 15）反推 VCC 再换算（±1% 未校准、超出 u16 量程/`raw_bgv=0` ⇒ **停机 trap**；公式/页号见 `Stmt::AdcReadMv` 注释与 §118.3）。
- **C 宿主 ✅ 但为假值**：`zl_rt.h` 新增契约 `u16 zl_analog_read_mv(int h)`（注释写明**"宿主假值、非真实 VCC"**）；宿主实现复用 `zl_analog_read` 假模型读数 → `raw×3300/4095`（`u32` 中间量、整数截断；常量 `ZL_HOST_ADC_VCC_MV=3300`/`FULL_SCALE=4095` 带注释）。**采用固定默认 3.3V**（不做可配置注入 API：宿主本来就没有真实 VCC，多一个"可配置"只会让测试误以为在测真实电压）。
- **C 真机档 E8002**：芯片包今天没有 `zl_analog_read_mv` 与 VCC/BGV 校准事实 ⇒ **声明级 E8002 点名**（不留 undefined symbol、不假装可用）；`zl_rt` 白名单按 PWM 先例放 `ELSEWHERE_IS_FINE`（宿主专用）。**芯片契约方案（报告）**：真机档应像 `zl_analog_read` 一样走芯片包驱动，但需新增 `zl_analog_read_mv` 入口 + VCC/BGV 校准事实。
- **AVR E8002**：数据手册 §23 只有 `REFS=AVCC` 参考档、芯片包 `[adc]` 无 `vcc_mv` ⇒ **不拿 3.3/5V 猜**，点名。
- **Xtensa E8002**：实测先被 **u16 类型闸门**挡住（Xtensa 本批不支持 u16），同样是 E8002/不静默；文案更新为"只返回 12 位原始码，缺 VCC/校准事实"。
**真跑证据**：**8051 e2e** `mcs51_adc_read_mv_builds_bgv_sequence`（ZL 源码 `state.mv = sun.read_mv()` 真构建 `--release --target stc/mcs51` 成功；`app.hex` == `app.bin`；断言机器码 `75 BC 8F`（BGV 上电）/`75 BC CF`（BGV 启动）/`75 BC 80`/`75 BC C0`（目标通道）+ 系数 **1190 = 0x04A6** 小端 `75 32 A6`/`75 33 04`）；**Exec8051 真跑 2437**（`adc_read_mv_computes_millivolts_via_bgv`，task-141 覆盖：2048 raw/bgv=1000 ⇒ 2437、边界 0/4095/100、`raw_bgv=0`/商超 u16 ⇒ 停机；8051 crate **139** 全绿）；**C 宿主 e2e** 新 `crates/zl/tests/read_mv.rs` **2 passed**（`FakeAnalog(series=[1000,2048,4095])` ⇒ `read_mv()` = **805 / 1650 / 3300**（默认 3.3V/12 位、整数截断）；C 真机档 `read_mv` ⇒ **E8002** 点名含 read_mv + VCC/校准）；**AVR 点名**（`avr_build` 新增 1 条：`zhul/avr` 构建失败 + E8002 + 文案含 `read_mv`/`VCC`）；**Xtensa 点名**（`xtensa_build` 新增 1 条，目标 `espressif/xtensa-lx7`：构建失败 + E8002，u16 类型闸门先点名，测试明确接受这条诚实路径）；**反空转**：把宿主 VCC 常量 3300→1000 ⇒ `host_adc_read_mv_converts_raw_with_default_3v3` 红、还原绿（已实测）；**产物不变**：本次只新增 spec 方法 + host 函数 + 8051 `read_mv` 分支 + C/AVR/Xtensa 的点名守卫，不调用 `read_mv` 的程序代码路径未变（既有 crate 测试/逐字节断言全绿）。
**未做 ✗**：C 真机档 `read_mv`（芯片包无 `zl_analog_read_mv` 与 VCC/BGV 校准事实 ⇒ E8002；要真做需逐颗芯片取 VCC/校准页号并实现驱动，另立项）；AVR/Xtensa `read_mv`（缺 VCC/校准事实；AVR 需板级 `vcc_mv` 事实、Xtensa 还需先支持 u16）；**宿主 3.3V/12 位是假值**、不是真实电压；真板 ✗。

### 120.2 校正：`§117.2` 事件解析 bug 的**真正根因**（task-136 最终报告）

§117.2 当时写的是"按声明顺序无关解析"，**精确根因如下**（task-136 用 instrumented HIR + `zl parse --dump` 定位）：**不是 HIR 别名解析优先级，而是 `zl-syntax` 的 `periph_decl` 可选 `on` 子句不判换行**（ZL 没有分号）——换行后的顶层事件声明 `on bus.frame { … }` 被当作同一条 periph 的 `on` 子句（CST 里 `PeriphDecl` 的子节点变成 `KwOn + NameRef(bus.frame) + PeriphBody`），HIR 于是把它当成 periph 的 `on` 引脚目标 ⇒ 抛"`Can` 绑两根引脚"（`periph_target` 返回 `bus.frame`）+ 跨包别名 **E2001**。**修复（最小、根治）**：`periph_decl` 里 `if self.at(KwOn) && !self.newline_before()`（复用表达式续行已有的 `newline_before()` 规则：换行即声明结束）；全仓扫描确认 **0 处**"periph 换行再写 on"的写法 ⇒ 合法既有写法不受影响。另：**跨包三段路径 `on board.led.edge`** 以前**静默忽略** ⇒ 现在 `E2001` 点名"跨包事件未支持"（不空头承诺；跨包 `bind` 已有、事件未做）。**e2e 形状说明**：**"同时 import 板级包 + 芯片包"在构建规则下不可行**（`E9132` 一次构建至多一个 chip 包；板级包已带芯片）⇒ e2e 拆成"板级形状"与"芯片形状"两条覆盖，报告如实说明。
**证据**：新增 `zl-syntax` 回归单测**先写（修前红）**：`event_decl_after_periph_is_not_swallowed_by_periph`——断言顶层结构 = `[StateDecl, PeriphDecl, EventDecl]`、periph 内无 `KwOn`、事件有独立 Block；`zl-hir` **46**、`event_parse` **3**、`fake_devices` **18**、`can_event` **4**、`host_e2e` **31**、`zl-syntax/mir/cgen` **60/23/27** 全绿；workspace clippy **0 error**；`check-assertions` 125 文件/2375（本批后 126/2391）；产物不变（只改 parser 换行判定 + HIR 诊断 ⇒ 合法既有程序 CST 不变、cgen/MIR 零改动）。

### 120.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 60 ｜ zl-cgen-8051 139 ｜ zl-cgen-avr 136 + semantics 80 ｜ zl-avr-sim 89 ｜ zl-cgen-xtensa 238 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 32 ｜ mcs51_build 46 ｜ xtensa_build 39 ｜ read_mv 2 ｜ host_e2e 31 ｜ event_parse 3 ｜ can_event 4 ｜ fake_can 10 ｜ hal_stm32* 32
check-packages **145/66** ✓ ｜ check-assertions **2391 条 / 126 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 35 配置 / 106 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 120.4 仍未做 / 未验证 ✗

- **read_mv**：C 真机档（需芯片包 `zl_analog_read_mv` + VCC/BGV 校准事实）、AVR（需板级 `vcc_mv`）、Xtensa（需先支持 u16 + VCC 事实）；8051 的 CHIPID7/8 每片 BGV 校准值、多次平均；宿主 3.3V/12 位为**假值**；真板 ✗；
- 8051：union 返回值/字面量构造实参/带载荷变体初值；PWM `hz`/中心对齐/死区/PWMB、ADC 连续/DMA、I²C 多主机/10 位、`baud` 变参/`rx_errors`、UART2-4、ISR 重入；
- AVR：PCINT0/1/2 组、`interrupt` 自定义中断、ISR 体内用户函数调用、u32/f32/记录形参、递归、栈溢出检测；C 后端 `Gpio.Exti` 极性（需改 `zl-rt` poll 接口）；
- 事件：跨包事件（`on board.led.edge`，需 `pub periph` 事件导出设计）、`on irq` 语法/语义定稿、8051/Xtensa 真 ISR、`Can.last_error()`、`on stall` 重复未加限制；
- Xtensa/8051：句柄形参跨模块边界、Capture/Fault 中断；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- Pwm：`hz`；C 真机/Xtensa 三方法；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询/EXTI 中断/边沿极性只有宿主/sim/寄存器级/编译期证据。

---

## 121 批次·四十一（**不需要真板**）：**AVR PCINT0/1/2 组** ＋ **8051 `Pwm.hz` 运行期改频** ＋ **真机 `read_mv` 取证阻塞（零改动）** ✅（2026-11-10）

### 121.1 AVR PCINT0/1/2 引脚变化中断组（task-150）—— 任意 GPIO 边沿

**手册事实（pypdf 实抽 ATmega328P 7810D）**：PCINT0/1/2 向量 **Table 11-1 p.49** No.4/5/6「0x0006/0x0008/0x000A PCINT0/1/2」⇒ 0 起算向量号 **3/4/5**，32 KB 4 字节 JMP ⇒ **字地址 6/8/10**（avr-libc `PCINT0/1/2_vect_num 3/4/5` 一致）；`PCICR` 数据 **0x68**（扩展 I/O ⇒ LDS/STS），bit2..0 = `PCIE2..PCIE0`（分别使能 PCINT23..16 / PCINT14..8 / PCINT7..0 组）——**§12.2.4 p.56** + Register Summary **p.279**；`PCIFR` 数据 **0x3B**（I/O **0x1B**），bit2..0 = `PCIF2..PCIF0`，**写 1 清**、执行对应向量时也清——**§12.2.5 p.56** + **p.280**；`PCMSK0/1/2` 数据 **0x6B/0x6C/0x6D**（扩展 I/O）：PCMSK0=PCINT7..0（PB7..PB0）、PCMSK1=PCINT14..8（PC6..PC0，**bit7 保留**）、PCMSK2=PCINT23..16（PD7..PD0）——**§12.2.6/12.2.7/12.2.8 p.57** + **p.278**；**引脚映射**：PB0..PB7=PCINT0..7（**§13.3.1 p.65 Table 13-3**）、PC0..PC6=PCINT8..14（**§13.3.2 p.68 Table 13-6**；PC6/RESET 见 p.69 Table 13-7）、PD0..PD7=PCINT16..23（**§13.3.3 p.70-71 Table 13-9**），p.3 Figure 1-1 同；**语义**：**任意逻辑变化触发、没有极性选择**；即使引脚配成输出也会触发；边沿异步检测——**§12 p.53**（"The pin change interrupt PCI0 will trigger if any enabled PCINT7..0 pin toggles…"；"…even if the INT0 and INT1 or PCINT23..0 pins are configured as outputs"；"Pin change interrupts on PCINT23..0 are detected asynchronously"）+ **§12.1 p.53 Figure 12-1**。芯片包补 `[avr.reg] PCICR=0x68/PCIFR=0x3B/PCMSK0/1/2=0x6B/0x6C/0x6D`、`[avr.vec] PCINT0/1/2=3/4/5`、新增 `pin.pb0`/`pin.pd4`（caps 含 `Gpio.Exti`）、给已有 GPIO 引脚补 `Gpio.Exti` 能力、`SOURCE` 增逐条事实行。
**设计（与 INT0/INT1 共存）**：`ExtiCfg` 扩成 `source: ExtiSource::{Int(line), Pcint(group)}`（line 0/1、group 0/1/2）+ `bit`；引脚→通道：**PD2/PD3 优先走 INT0/INT1**（有极性选择），其它 PB/PC/PD 引脚走对应 **PCINT 组**（组=端口：B→0、C→1、D→2；组内 bit=端口位）；**同组先只支持一个处理器**（每处理器一个引脚）：同一 PCINT 组第二个处理器 ⇒ **E8002 点名**（同组共用一个向量，多引脚需要"一个 ISR 里按 PCMSK 分发"的软件分发，**未做 ✗**）；同一 INT 线/同一引脚重复同理。**`edge` 极性**：INTn 三档照旧；**PCINT 硬件只有任意变化、没有极性选择 ⇒ `edge = 1/2` 在 PCINT 引脚上 E8002 点名**（不静默当成任意变化），`edge = 3`/缺省 = 任意变化。**初始化序列**（INT 与 PCINT 互相独立）：INT：`EICRA`（两 nibble）→ `EIFR` 写 1 清 → `EIMSK` 使能；PCINT：**先 `PCMSKx` 选脚 → `PCIFR` 写 1 清对应组 → `PCICR` 使能组**，最后统一 `SEI`。向量表 `__isr_pcint0__/1__/2` 分别挂字 6/8/10，每个处理器独立 ISR（12 B 现场保存 + 镜像恢复 + `RETI`）。**既有 INT0/INT1 产物逐字节不变**：不绑定 PCINT 引脚的程序完全不走新代码（无 PCMSK/PCICR/PCIFR 写、无 PCINT 向量）；单测/e2e 断言 INT0-only 的 word4/word6 不是 JMP。
**`zl-avr-sim` 扩展**：新增 PCICR/PCIFR/PCMSK0/1/2 寄存器语义（PCIFR 写 1 清、PCICR 保留位、PCMSK1 bit7 保留）；任意注入引脚**逻辑变化**且被 `PCMSKx` 选中 ⇒ 置对应 `PCIFn`（与极性无关）；`PCICR.PCIEn` 使能 ⇒ 派发到向量 `PCINTn`（字 6/8/10）；响应清 `PCIFn`；**无极性/电平模式**；优先级按向量地址：**INT0(2) < INT1(4) < PCINT0(6) < PCINT1(8) < PCINT2(10) < 定时器**。
**证据**：`zl-cgen-avr` **140 passed**（+4：`exti_pcint0_emits_mask_enable_flag_and_vector6`——`PCMSK0=0x01`（STS 0x6B）、`PCIFR=0x01`（OUT 0x1B）、`PCICR=0x01`（STS 0x68）、向量字 6 JMP、RETI；`exti_pcint2_pd4_emits_group2_and_vector10`——PCMSK2=0x10、PCIFR/PCICR=0x04、字 10 JMP；`exti_pcint_polarity_and_group_conflicts_point_named`——PCINT 上 edge=1 ⇒ E8002、同组两个处理器 ⇒ E8002；`exti_int0_and_pcint0_coexist_independently`——两套寄存器独立、word2/word6 双向量、两个 RETI）+ semantics **83 passed**（+3 spec 级真跑：`semantics_exti_pcint0_pb0_any_change_runs_real_isr`——PB0 上升/下降 ⇒ `state.n0` **1→2**；`semantics_exti_pcint2_pd4_any_change_runs_real_isr`——PD4 ⇒ 1→2；`semantics_exti_int0_and_pcint0_coexist_real_run`——PD2+PB0 两处理器各自触发、轨迹含字 2 与 6）+ `zl-avr-sim` **92 passed**（+3 单测：PCINT0 任意变化派发/清 PCIF0；组掩码与组使能门控（PCMSK 没选不置标志、PCICR 关不派发）；INT0/PCINT0/PCINT1 三 pending 的地址优先级）+ `avr_build` **35 passed**（+3 e2e：PCINT0 字 6/PCMSK0·PCIFR·PCICR/RETI；PCINT2 字 10/0x10/0x04/RETI；INT0+PCINT0 共存双向量/两套寄存器/两 RETI；既有 INT0-only e2e 加断言「word4/word6 都不是 JMP」）；**反空转**：把 `PCICR` 写值强制成 0（不使能组）⇒ 真跑 `state.n0` 保持 0 且单测失败，还原后全绿。**未做 ✗**：同组多引脚/多处理器（同组第二个 ⇒ E8002；需"一个 ISR 内按 PCMSK 分发"软件分发，另立项）；PCINT 无极性（edge=1/2 E8002）；**PC6/RESET（PCINT14）与 PB4/PB6/PB7/PD7 等未入包**（未补 facts ⇒ HIR 绑不上，不是静默忽略）；中断嵌套/优先级配置/临界区、ISR 体调用用户函数（仍 E8002）；sim 不建模引脚同步器/I/O clock 门控、注入即生效；真板 ✗（去抖/亚稳态/中断延迟抖动无证据）。

### 121.2 8051 `Pwm.hz(f)` 运行期改频（task-149）

**spec diff（已批准落地）**：`Pwm.hz(f: u32)` 从 pending 提升为方法（**方法数 106 → 107、pending 14 → 13**），C 模板 `zl_pwm_set_hz({handle}, {0})`；`PwmPair.hz` **继续 pending**；`gen-stdlib` 重生成 + `--check` 绿；`spec/stdlib.md` 更新。
**手册取证（STC8H §22，印刷页 = PDF 页 − 22）**：`fCK_CNT = fCK_PSC / (PSCR[15:0] + 1)` —— **§22.3.3 印刷 p.780**（PDF 802）**证据等级 A（手册原文公式）**；PWM 模式"由 **PWMA_ARR** 决定频率、由 **PWMA_CCRi** 决定占空比"——§22.7.7 印刷 **p.798**（PDF 820）**A**；边沿对齐组合公式 **`f_pwm = SYSclk/((PSCR+1)×(ARR+1))`** = 上面两条 + 向上计数一周期 ARR+1 个 CK_CNT 的**推导 ⇒ 证据等级 B**（分量都有页号）；PSCR 分频 1..65536（16 位，`PWMA_PSCR=FED0/FED1`）——印刷 **p.775/780**；ARR/CCR1 16 位、**先写高字节**、影子 + `EGR.UG` 生效——印刷 **p.780/794**、EGR 地址表 印刷 **p.316**；中心对齐模式频率关系不同——§22.3.6 印刷 **p.783** ⇒ **未做/点名**。
**条件 1（C 后端不留 undefined symbol，Lead 批准）**：`crates/zl-cgen/src/lib.rs::periph_call` 加 **`Pwm.hz` 声明式 E8002**（**所有 C 档，含 host**），文案"运行期改频需重算 prescaler/TOP 并保持占空比，C 运行时/芯片驱动没有 `zl_pwm_set_hz`（未做 ✗）；8051 已实现，AVR/Xtensa 未实现 ⇒ 请用声明期 `Pwm(hz=…)`"，并 `return "0"` ⇒ **不生成任何运行时符号**；C 侧失败用例 `c_backend_pwm_hz_is_named`（默认 C target：`st/stm32f103c8t6` + `Pwm on chip.pa1` + `lamp.hz(1000u32)` ⇒ 构建失败且日志含 **E8002 + hz**）。既有不调用 `hz` 的 C 程序产物不变（检查只在方法名为 hz 时触发）。
**条件 2（数值口径，不假装精确）**：**SYSclk 来源** = 板级 `[clock] sysclk_hz`（8051 PWM 初始化本来就要求）**且要求 `SYSclk % 100 == 0`** 才能定义 `SYSclk/100`（否则 lower **E8002**）。**占空比保持语义**：**`CCR1` 完全不动**（`set_percent` 的 100 级计数语义与 ARR 无关）⇒ 占空比保持；**`ARR` 固定 99**（TOP+1=100）。**公式**：`PSCR+1 = (SYSclk/100) / f`，**必须整除**：常量不可整除 ⇒ **E8002**；`f=0`/超出 `1..=SYSclk/100` ⇒ **E4001**；运行期余数≠0 / 商=0 / 商>65536 ⇒ **停机 trap**（不四舍五入、不夹取）。**可达范围**：`f ∈ [SYSclk/100/65536, SYSclk/100]`；24 MHz ⇒ **约 3.66 Hz .. 240 kHz**（且必须整除 240000）。合法时**频率误差 = 0**（只做可达值精确档）。
**实现**：`ir::Stmt::PwmSetHz { hz: Expr, clock_hz: u32 }`（页号/公式/证据等级/误差口径文档）；`emit_pwm_set_hz`（**常量**：编译期算 PSCR ⇒ 写 `PSCRH/PSCRL`（高字节先）+ `EGR.UG=1`；**运行期**：`SYSclk/100`（u32 常量）÷ f（`divmod_places` u32 长除）⇒ 余数/商范围检查 ⇒ trap 或 `PSCR-1` 写影子 + UG；**不重写 ARR/CCR1**）+ `pwm_write_pscr_ug` 助手；`lower.rs::pwm_stmt` 新增 `"hz"` 臂（periph/`Pwm` 校验、实参 u32、`SYSclk%100`/常量整除/范围 → E8002/E4001，运行期交 IR）；Exec8051 增加 **PSCR 生效值**跟踪（`EGR.UG` 时从 FED0/FED1 载入）+ `pwm_pscr()` getter；芯片包 `SOURCE` 新增 §9 "PWM 运行期改频事实"。
**证据**：`zl-cgen-8051` **140 passed**（Exec8051 真跑 `pwm_hz_recomputes_pscr_and_keeps_duty`：`set(50)` 后 `hz(2000)` ⇒ **PSCR=119**（240000/2000−1）、**ARR=99**、**CCR=50 不变（占空比保持）**；`hz(1000)` ⇒ **PSCR=239**；**运行期变量 hz32=1000**（走 u32 长除）⇒ 同样 239；机器码断言 `90 FE D0 74 00 F0`（PSCRH）、`90 FE D1 74 77 F0`（PSCRL=119）、`90 FE C7 74 01 F0`（UG）；**反空转**：运行期 `f=1234`（不可整除）/`f=0`/`f=1`（商>65536）⇒ **全部停机 trap**；改坏公式（漏 −1 或 SYSclk/100 算错）⇒ PSCR 数值/字节断言立刻红）+ `mcs51_build` **49 passed**（+3 e2e：① `mcs51_pwm_hz_builds_with_pscr_writes`——真源码 `periph lamp: Pwm(hz=1_000) on chip.p1_0` + `set(50)` + `lamp.hz(2_000u32)`：HEX↔bin 逐字节相同 + PSCRH/PSCRL=119/UG 三个 XFR 序列断言；② `mcs51_pwm_hz_constant_bounds_are_named`：`hz(1234)` ⇒ E8002、`hz(0)`/`hz(500000)` ⇒ E4001 且含 hz；③ C 后端失败用例）；**既有 PWM 夹具 SHA-256 `861077e8…a798` 与 task-123 记录完全相同**（不调用 hz 的程序只多新的 match 分支，产物不变）；`mcs51_build` 全量 49 条全绿（含 i2c/spi/adc/pwm 既有夹具重建）。**Lead 侧补**：`zl-cgen` 的 `spec_c_templates_match_runtime_header` 因新模板 `zl_pwm_set_hz` 报错 ⇒ 按既有"声明级拒绝的族登记例外"先例加**有意例外**（`Pwm.hz` 在 C 后端 E8002，模板永不发出），`zl-cgen` **60 passed**。
**未做 ✗**：中心对齐（频率关系不同，p.783）、死区/互补、PWMB、多通道同步；**C 后端运行期改频**（E8002，不留符号）、**AVR/Xtensa**（点名）；运行期可达范围外的频率（trap）；真板 ✗（证据 = 手册页号 + Exec8051 真跑 + 真构建 HEX + 既有 PWM 产物 SHA）。

### 121.3 两项"无出处"取证任务（task-151/152）—— 如实记录，**零代码改动**

- **task-151 真机 `read_mv` 事实源**：仓库内**没有**任何 `vref_mv`/`vcc_mv`/VDDA 事实——`ChipAdc`（`crates/zl-pkg/src/lib.rs:838-853`）只有 `resolution_bits`/`raw_align`/`continuous`/`max_clock_hz`/`resolution_programmable`/`resolution_driver`/`continuous_driver`；全仓 grep `vref_mv|vcc_mv|VDDA|VREF+` **0 命中**（zl-pkg、所有 board `zl.toml`、所有 target `target.toml`）；**Arduino UNO** SOURCE 只有 16 MHz/LED=D13/引脚映射/ATmega16U2/CLKPS（**无板级 5 V 事实/页号**）、**bluepill** 只有"LED 阳极接 3V3"的通用电路描述（无原理图页号，不能当 VDD 事实）、**ATmega328P** 数据手册只有 `REFS=AVCC` 参考档（Table 23-3 p.217、§23.2 p.205）与 AVCC±0.3 V 约束（p.205），**不给 VCC 数值**。⇒ **AVR/C 真机档 `read_mv` 保持 E8002 点名**，不写"5V/3.3V"常识当事实。
- **task-152 STM32 VREFINT 路径**：**pypdf 实抽到公式**——H743 `RM0433-ADC-ch25-p915-p1046.pdf` **印刷 p.996**：「Calculating the actual VDDA voltage using the internal reference voltage」＋`VREF+ = 3.3 V × VREFINT_CAL / VREFINT_DATA`＋「calibration data acquired by the ADC during the manufacturing process **at VDDA = 3.3 V**」＋`VCHANNELx = 3.3V × VREFINT_CAL × ADC_DATA / (VREFINT_DATA × FULL_SCALE)`；G431/G474 `RM0440` **印刷 p.674**：VREFINT 接 **ADC1_INP18**（Figure 155），公式用 `VREF+_Charac`（不是 3.3 V 常量）；G070 `RM0444` **印刷 p.376** 同形状；F411 `RM0383` 实抽到 **`VREFINT is connected to ADC1_IN17`**、`TSVREFE` 使能位，但该 RM 摘录**没有 VDDA 公式页**（全 PDF 搜 `VREFINT_CAL` 无命中），`DS10314` 摘录只有 ADC 电气特性（VREF+ 范围 1.7..VDDA）。**关键阻塞**：**`VREFINT_CAL` 的存放地址（如 0x1FFF7A2A）在所有仓库内 ST PDF（DS+RM 摘录共 8 份）里都没有出处**——只命中 RM 的公式/说明页，**没有任何一页给出系统存储区地址/位宽**；数据手册摘录不含 "Device electronic signature / memory map" 章节；SVD 只有 `VREFINT enable`/`TSVREFE` 位描述。⇒ 硬编码地址属"编造出处" ⇒ **停在取证，零代码改动**；C 真机档/AVR/Xtensa `read_mv` 维持 E8002、8051 BGV 精确实现不动、C 宿主假值（已注释）不动。
- **待办阻塞项（登记）**：① STM32 `read_mv` 落地需「`VREFINT_CAL` 系统存储地址 + 位宽」的**仓库内出处**（数据手册 memory map / device electronic signature 章节 PDF，或 ST CMSIS device header 的 `VREFINT_CAL_ADDR` 宏文件加入对应 `vendor/` 并在 SOURCE 写页号/文件出处）；② G4/G070 另需 `VREF+_Charac` 数值出处（RM0440 p.674 / RM0444 p.376 的公式已实抽，缺特征值）；③ 出处到位后按方案落地（`ChipAdc.vrefint{adc_channel,cal_addr,cal_bits}` + `crates/zl` 映射 + 新芯片契约 `zl_adc_read_vrefint()` + H743 形状 glue `vdda=3300*cal/vr` → `mv=raw*vdda/FULL_SCALE`，仅程序调用 `read_mv` 时生成 + e2e 常量断言/产物不变/反空转，约 1–1.5 d）。

### 121.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（Lead 修 zl-cgen 模板例外）
zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 60 ｜ zl-cgen-8051 140 ｜ zl-cgen-avr 140 + semantics 83 ｜ zl-avr-sim 92 ｜ zl-cgen-xtensa 238 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 35 ｜ mcs51_build 49 ｜ xtensa_build 39 ｜ read_mv 2 ｜ host_e2e 31 ｜ event_parse 3 ｜ can_event 4 ｜ fake_can 10 ｜ hal_stm32* 32
check-packages **145/66** ✓ ｜ check-assertions **2409 条 / 126 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 35 配置 / 107 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 121.5 仍未做 / 未验证 ✗

- AVR：同组多引脚 PCINT 分发、PC6/RESET 与 PB4/PB6/PB7/PD7 facts、`interrupt` 自定义中断、ISR 体内用户函数调用、u32/f32/记录形参、递归、栈溢出检测；C 后端 `Gpio.Exti` 极性（需改 `zl-rt` poll 接口）；
- 8051：PWM 中心对齐/死区/互补/PWMB/多通道同步、ADC 连续/DMA、union 返回值/字面量构造实参/带载荷变体初值、I²C 多主机/10 位、`baud` 变参/`rx_errors`、UART2-4、ISR 重入；
- 事件：跨包事件（`on board.led.edge`，需 `pub periph` 事件导出设计）、`on irq` 语法/语义定稿、8051/Xtensa 真 ISR、`Can.last_error()`、`on stall` 重复未加限制；
- **真机 `read_mv`**：C 真机档/AVR（缺 VCC 事实，E8002）、STM32 VREFINT 路径（**缺 `VREFINT_CAL` 地址出处**，见 §121.3 待办）、Xtensa（u16 未支持）；8051 CHIPID7/8 每片 BGV 校准值、多次平均；宿主 3.3V/12 位为**假值**；
- Pwm：`PwmPair.hz`（仍 pending）、C 真机/Xtensa 三方法；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询/EXTI·PCINT 中断/边沿极性只有宿主/sim/寄存器级/编译期证据。

---

## 122 批次·四十二（**不需要真板**）：**AVR `interrupt` 自定义向量（TIMER0_OVF）** ＋ **8051 PwmPair 死区/互补** ＋ **C host `Gpio.Exti` 极性** ✅（2026-11-10）

### 122.1 AVR `interrupt <向量>` 自定义向量 ISR（task-154，仅 TIMER0_OVF）

**语言层现状（调研）**：语法 `interrupt NAME priority N { … }`（`spec/syntax.md:101`，**priority 必填**、是保留字）→ HIR `ItemKind::Interrupt` → MIR `Irq { name, priority, body }`（`crates/zl-mir/src/ir.rs:957`；`lower_interrupt` 把 priority 常量降成 u8，缺省 0）；HIR 名字校验**只对有 `interrupts.h` 的芯片**做（`crates/zl-hir/src/lib.rs:2292`）——**AVR 芯片包没有 `interrupts.h` ⇒ HIR 放行任意名字，必须由 AVR 后端按 `[avr.vec]` 校验**（本任务这样做）。C 后端对照：`emit_irqs` 生成 `ZL_IRQ_<name>` 枚举 + `zl_irq_<name>(void)` + 启动注册（`crates/zl-cgen/src/lib.rs:1377/3017`），宿主 `--irq` 注入；`priority` 只进注释/宿主排序、**不是硬件优先级**。AVR 现状：`every` 用 **TIMER0_OVF**（向量字 32）、`on <exti>.edge` 用 INT0/INT1/PCINT0-2（字 2/4/6/8/10）；`program.irqs` 在 task-134 后一律 E8002。
**手册实抽（ATmega328P 7810D，pypdf）Table 11-1 p.49 完整 No.1..26 向量表（0 起算向量号 = No.−1，字地址 = 2×向量号）**：`RESET`0x0000 / `INT0`0x0002 / `INT1`0x0004 / `PCINT0`0x0006 / `PCINT1`0x0008 / `PCINT2`0x000A / `WDT`0x000C / `TIMER2_COMPA`0x000E / `TIMER2_COMPB`0x0010 / `TIMER2_OVF`0x0012 / `TIMER1_CAPT`0x0014 / `TIMER1_COMPA`0x0016 / `TIMER1_COMPB`0x0018 / `TIMER1_OVF`0x001A / `TIMER0_COMPA`0x001C / `TIMER0_COMPB`0x001E / **`TIMER0_OVF`0x0020（No.17 ⇒ 字 32）** / `SPI_STC`0x0022 / `USART_RX`0x0024 / `USART_UDRE`0x0026 / `USART_TX`0x0028 / `ADC`0x002A / `EE_READY`0x002C / `ANALOG_COMP`0x002E / `TWI`0x0030 / `SPM_READY`0x0032。`TIMSK0=0x6E`（TOIE0=bit0/OCIE0A=bit1/OCIE0B=bit2，§14.9.6 **p.88**）、`TIFR0=0x35`（§14.9.7 p.88）；`TIMSK1=0x6F`/`TIFR1=0x36`（§15.11.8/9 **p.112**）；`TIMSK2=0x70`/`TIFR2=0x37`（§17.11.6/7 **p.132**）；`SREG.I`=bit7（Register Summary p.279）；`RETI` 指令（指令集手册 **p.112**，置 I 位）；中断响应清 I（§6.7 p.15/16）；`TCCR0B` clk/1024 = CS02:0=0b101（Table 14-9 **p.87**）。芯片包 `[avr.vec]` 从 6 条扩到 **26 条完整表**（逐条页号注释）；`SOURCE` 增「完整中断向量表 / TIMSK·TIFR / SREG.I·RETI」三行。
**设计/约束（取舍）**：名字映射 → `[avr.vec]`，接受 `TIMER0_OVF` 或 avr-libc 风格 `TIMER0_OVF_vect`（剥 `_vect` 后缀）；**未登记名字 ⇒ E8002**。**唯一支持的自定义向量：`TIMER0_OVF`**——**没有 `every` 时由后端自开 Timer0 OVF**（Normal、`TCCR0A=0`、`TCCR0B=0x05` clk/1024、`TCNT0=0` ⇒ **256×1024/F_CPU ≈ 16.38 ms @16 MHz、周期不可配**、`TIMSK0=TOIE0`，**`SEI` 在这些写之后**），这是**唯一允许自开的中断源**；**有 `every` 时同向量 ⇒ E8002 冲突点名**（`every` 自己占用 TIMER0_OVF，二者不可兼得——这是对任务原建议的明确偏离，报告已说明）；`on` 的 INT0/INT1/PCINT 向量复用 ⇒ E8002（一条向量一个 ISR，不共享/不拆分）；其它向量（含 TIMER1_OVF）⇒ E8002（未使能/未做）。**priority**：AVR 优先级 = **向量地址**（字地址小者先响应，§6.7 p.15），不可运行期配置；多 `interrupt` 声明时若"向量地址更低却写数值更大 priority"（MIR 约定数值小=优先级高）⇒ **E8002 点名**（不静默忽略）；单条 `interrupt` 的数值只做记录。ISR 体限制同现有：12 B 现场保存（r0/SREG/r16-r19/r24-r27/Z）+ 镜像恢复 + `RETI`；**ISR 体调用用户函数 ⇒ E8002**（ISR 与 main 共用 SRAM 临时槽、无重入保护）。
**sim**：**无需新增寄存器模型**（Timer0 溢出派发 `TIMSK0.TOIE0`+`TIFR0.TOV0` ⇒ 向量字 32、`RETI`/`SREG.I` 已在 task-138/146 模型里）；只补文档说明。
**证据**：`zl-cgen-avr` **144 passed**（+4：`custom_irq_timer0_ovf_emits_init_vector_and_reti`——向量字 32 `JMP __isr_custom__`、**向量表恰 17 项**、`TCCR0A=0`/`TCCR0B=0x05`/`TCNT0=0`（OUT）+ `TIMSK0=0x01`（STS）、**TIMSK0 在 SEI 之前**、12 B 现场、`RETI`；`custom_irq_unsupported_shapes_are_point_named`——未登记名/TIMER1_OVF（未实现）/与 `every` 冲突/与 `on <exti>.edge` 冲突/同向量重复/ISR 体调用户函数 ⇒ 全部 E8002；`custom_irq_priority_conflict_point_named`——`TIMER1_OVF priority 5` + `TIMER0_OVF priority 1`（向量 13 硬件更高却写更低优先级）⇒ E8002；`no_custom_irq_means_no_timer0_init_or_custom_isr`——无 `interrupt` 的程序不写 TCCR0A/TIMSK0（产物不变））+ semantics **86 passed**（+3 spec 级真跑：`semantics_custom_irq_timer0_ovf_runs_real_isr`——无 `every`、真跑 ~300k 周期（clk/1024·256 = 262144 周期 ≈16.38 ms）：`TIMSK0.TOIE0=1`、轨迹出现向量字 **32**、`state.n ≥ 1`（ISR 真执行）；`semantics_custom_irq_conflicts_with_every` ⇒ E8002；`semantics_custom_irq_unknown_vector_point_named` ⇒ E8002）+ `avr_build` **37 passed**（+2 e2e：真构建 `interrupt TIMER0_OVF priority 0`：HEX 断言 word32=JMP、`TCCR0A`/`TCCR0B=0x05`/`TCNT0` OUT、`TIMSK0=0x01` STS、`RETI`；失败用例 `every`+`interrupt TIMER0_OVF` ⇒ E8002 且指出 `every`、`interrupt NOT_A_VECTOR` ⇒ E8002「没有这个中断向量」；既有 INT0-only e2e 加断言「无 Timer0 初始化/TIMSK0 写」⇒ 既有 `on` 产物不变）；**反空转**：把自定义 ISR 向量地址写成 `vec + 1` ⇒ 真跑 `state.n` 保持 0（轨迹无 32）且单测向量表 18 项 ≠ 17 双红，还原后全绿。**未做 ✗**：TIMER1_OVF/其它 TIMER/USART/ADC/SPI/TWI/WDT 向量、可配周期（按 ms 自定 timer reload）、中断嵌套/临界区/抢占优先级、INT/PCINT 复用（只冲突点名）、真板中断延迟/抖动 ✗。

### 122.2 8051 PWMA 死区/互补（PwmPair `set` + `dead_time_ns`）（task-155；中心对齐未做点名）

**取舍**：按手册实抽发现 **PWMA 死区硬件确实存在**（`PWMA_DTR=FEDEH`，§22.7.34 印刷 p.833 的 DTG 分段编码表），因此实现 **L2 死区/互补（PwmPair）**；**L1 中心对齐未做**但取证点名（`CR1.CMS[1:0]` §22.7.4 印刷 **p.811-812**、§22.3.6 印刷 **p.783**；手册**没有给出整条中心对齐频率公式** ⇒ 需"一周期=上+下两段"推导（证据 B），本批不做）。**spec diff = 无**：`PwmPair.set(percent)` 与 `hz`/`dead_time_ns` config 早已在 spec 中（pending 只有 `PwmPair.hz`）⇒ 零 spec 改动、`gen-stdlib --check` 保持绿（**107 方法**）。
**手册实抽（STC8H §22，印刷页 = PDF 页 − 22）**：**死区** `PWMA_DTR = FEDEH`（`DTGA[7:0]`），编码分段（**§22.7.34 印刷 p.833** / PDF 855）：`DTG[7:5]=000/001/010/011 ⇒ DTG[7:0]×tCK_PSC`；`100/101 ⇒ (64+DTG[6:0])×2×tCK_PSC`；`110 ⇒ (32+DTG[5:0])×8×tCK_PSC`；`111 ⇒ (32+DTG[4:0])×16×tCK_PSC`（`tCK_PSC` = PWMn 时钟脉冲）；输出模块/DTG 位置 **§22.5.4 印刷 p.796-797**。**互补输出**：`PWMA_CCER1` 的 `CC1E`(B0)/`CC1P`(B1)/`CC1NE`(B2)/`CC1NP`(B3)——两者都使能时 OC1 有效、OC1N 相反（带死区）——地址/位表 **p.316**、§22.5-22.6 **p.796-802**（只使能 OC1N 时不反相）。`PWMA_BKR.MOE`(B7) **p.832**；脚映射 `PWMA_PS.C1PS`（00=P1.0/P1.1、01=P2.0/P2.1、10=P6.0/P6.1）**p.808**；`PWMA_ENO`（B0=ENO1P、B1=ENO1N）**p.809**；**XFR 访问前提 `P_SW2.B7 = EAXFR = 1`**（§3.1.2 印刷 **p.96**）。
**实现（PwmPair 子集）**：只做 **`set(percent)` + `dead_time_ns`**，PWMA 通道 1 的 **PWM1P/PWM1N 互补输出 + 死区**：初始化（全 XFR 写，先 `EAXFR=1`）：两脚推挽 → `PS`（C1PS）→ `PSCR/ARR`（高字节先）→ `CCMR1=0x68`（PWM 模式 1 + 预装载）→ `CCER1=0x05`（CC1E|CC1NE）→ `ENO=0x03`（ENO1P|ENO1N）→ `DTR` → `BKR=0x80`（MOE）→ `CCR=0` → `EGR.UG` → `CR1.CEN=1`。频率/ARR 与单路边沿对齐同口径：**ARR=99、`PSCR+1=SYSclk/(hz*100)` 必须整除**（不可 ⇒ E8002）。**死区**：`tCK_PSC=1/SYSclk`；`dead_time_ns → ticks = ns×SYSclk/1e9` **必须为整数且能按 §22.7.34 分段表精确编码**（否则 **E8002，不近似**）；未写 `dead_time_ns` ⇒ DTR=0（无死区）。占空比：`CCR1=percent`（PWM 模式 1，占空比 = CCR/(ARR+1) = percent%）。脚对只做 C1PS=00（P1.0/P1.1）与 01（P2.0/P2.1）；C1PS=10（P6.0/P6.1）不是 bit 可寻址端口未做。
**证据**：`zl-cgen-8051` **141 passed**（Exec8051 真跑 `pwm_pair_complementary_dead_time_registers`：PwmPairInit（hz=1000 ⇒ PSCR=239、ARR=99；dead_time_ns=1000 @24MHz ⇒ ticks=24 ⇒ **DTR=0x18**）+ `set(50)`：断言 `PS=0x00`、**PSCR=239**、**ARR=99**、`CCMR1=0x68`、**`CCER1=0x05`（CC1E|CC1NE）**、**`ENO=0x03`**、**`DTR=0x18`**、`BKR=0x80`（MOE）、`CR1.CEN=1`、**CCR1=50（占空比 50%）**；机器码含 **`43 BA 80`**（EAXFR 置位）；**反空转**：DTR/CCER1/ENO/PSCR 全是精确值断言 ⇒ 改坏死区编码/漏 CC1NE/公式错立刻红）+ `mcs51_build` **51 passed**（+2 e2e：① `mcs51_pwmpair_deadtime_builds`——真源码 `periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.p1_0, chip.p1_1)` + `drv.set(50u8)` ⇒ 构建成功、HEX↔bin 逐字节相同、**11 条 XFR 序列断言**（EAXFR/PS/PSCRH/PSCRL=239/CCMR1/CCER1/ENO/DTR=0x18/BKR/UG/CEN）；② `mcs51_pwmpair_named_unsupported`——`set_raw` ⇒ E8002+`set_raw`、`dead_time_ns=1`（24MHz 下 0.024 tick 不可精确编码）⇒ E8002+`PWMA_DTR`、脚对写反（p1_1,p1_0）⇒ E8002+`P1.0/P1.1`）；**既有 PWM 夹具 SHA-256 `861077e8…a798` 与 task-123/149 记录完全相同**（未写 PwmPair 的程序只多新分支，产物不变）；`mcs51_build` 全量 51 条全绿。
**未做 ✗**：中心对齐（CMS，p.811-812）、PwmPair 其它方法（`set_raw`/`trip`/`release`/`enable`/`disable`/`is_tripped`/`cbc_active`/`fault_event` E8002 点名）、`PwmPair.hz`（仍 pending）、PWMB、多通道同步、P6.0/P6.1 死区脚对、单路 `Pwm.complementary/dead_time_ns`；真板 ✗。
**⚠️ 发现预置缺陷（登记，未擅自改产物）**：**既有单路 `Pwm` 初始化写 XFR 时没有置 `EAXFR=1`**（`P_SW2.B7`，印刷 **p.96**）——真板上访问 FEC0H 起的扩展 SFR 会失败；本任务的 PwmPair 新路径已置位；既有单路路径为保"产物逐字节不变"未改，**建议后续任务统一修（会改变既有 PWM 产物，需 Lead 批准）**。

### 122.3 C 后端 `Gpio.Exti` 边沿极性（host 档）（task-156）

**契约 diff**：新增宿主契约 **`bool zl_gpio_poll_edge_polarity(int h, u8 edge)`**（`zl_rt.h`）：edge=1 仅上升沿、2 仅下降沿、3 任意变化；**旧函数 `zl_gpio_poll_edge(int h)` 保持不动**（实现转为 `…_polarity(h, 3)` 的转调，生成物一个字符没改）⇒ `edge=3`/缺省程序**产物逐字节不变**；注释写清**宿主是假 GPIO**：没有真实输入引脚——"电平"取最近一次 `zl_gpio_set(h,v)` 的逻辑值（`bind btn = FakeGpio()` 后测试用 `high()/low()` 注入）；记录"上一拍电平"，一条边沿只交付一次；**不是硬件边沿检测、真板未验证 ✗**。
**host 实现**：`zl_rt_host.c` 增加 `gpio_poll_prev[]/prev_valid[]`（放在 gpio 数组区，`zl_fake_gpio` 绑定时重置 ⇒ 重绑定以当时电平为基准）；首次轮询只记基准不触发；switch 1/2/default；`crates/zl-rt/src/lib.rs` 白名单把 `zl_gpio_poll_edge_polarity` 加进宿主专用（真机档 edge=1/2 点名、不会引用）。
**cgen 接线**：`event_poll()`：`family=="Gpio" && event=="edge"` 且 `program.exti_edge[handle]` 为 1/2 ⇒ 生成 `zl_gpio_poll_edge_polarity(ZL_PERIPH_x, {edge}u)`；否则仍用 spec 模板（旧函数）。`check_periph_config`：`("Gpio.Exti", 1|2)` 在 **host 不再点名**（原 E8002 移除）；**真机档保留 E8002**，文案改为"芯片契约 `zl_gpio_poll_edge(h)` 无极性参数、无逐芯片边沿极性寄存器事实 ⇒ 真机档用 edge=3 或换 AVR 真 ISR"。
**证据**：新 `crates/zl/tests/gpio_edge_polarity.rs` **4 passed**（序列**非对称** 低→高→低→高：`edge=1` 触发 **2**（仅上升）、`edge=2` 触发 **1**（仅下降）、`edge=3` 触发 **3**（任意变化）——全部 `zl test` 真跑（`step(1ms)` 驱动真实 tick 轮询）；**反空转**：把 cgen 极性映射改成 `3-edge`（1↔2 写反）⇒ `edge_rising_only` **红**（assert tick=4），还原 ⇒ 4 passed）；**真机档点名**：`--target thumbv7m-none-eabi` + `edge=1` 编译失败，E8002 文案含"真机档/极性"（第 4 条 e2e）；cgen 单测 `gpio_exti_edge_polarity_host_supported_real_target_named`（host 生成 `_polarity(...,1u/2u)` 且不再用旧函数；真机档 E8002）+ 既有 `gpio_exti_edge_any_keeps_c_identical`（缺省/显式 3 逐字符相同）**2 passed**；**既有产物不变**（旧生成路径一字未动；只有声明 `edge=1/2` 的程序——以前编译失败、无产物——才用新函数）。**Lead 侧补**：`zl-cgen` 测试里 `Options` 字段赋值改为结构体更新（clippy `field_reassign_with_default`），workspace clippy 0。
**未做 ✗**：**C 真机档极性**（芯片契约无极性参数、无逐芯片边沿极性寄存器事实 ⇒ 保持 E8002；要做得逐芯片取 `EXTI`/`EICRA` 等寄存器事实，另立项）；8051/AVR/Xtensa 未碰（task 硬性）；宿主假 GPIO 的"电平"是软件模型（非真实引脚），仅供测试/演示；真板 ✗。

### 122.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（Lead 修 zl-cgen 测试字段赋值 lint）
zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 60 ｜ zl-cgen-8051 141 ｜ zl-cgen-avr 144 + semantics 86 ｜ zl-avr-sim 92 ｜ zl-cgen-xtensa 238 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 37 ｜ mcs51_build 51 ｜ xtensa_build 39 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ event_parse 3 ｜ can_event 4 ｜ fake_can 10 ｜ hal_stm32* 32
check-packages **145/66** ✓ ｜ check-assertions **2434 条 / 127 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 35 配置 / 107 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 122.5 仍未做 / 未验证 ✗

- AVR：TIMER1_OVF/其它 TIMER/USART/ADC/SPI/TWI/WDT 自定义向量、可配 period、中断嵌套/临界区/抢占优先级、INT/PCINT 复用（只冲突点名）、PCINT 同组多引脚分发、PC6/RESET 与 PB4/PB6/PB7/PD7 facts、u32/f32/记录形参、递归、栈溢出检测；C 真机档 `Gpio.Exti` 极性（需逐芯片边沿寄存器事实）；
- 8051：**单路 `Pwm` 未置 `EAXFR=1` 的预置缺陷待修（会改既有 PWM 产物，需 Lead 批准）**；PWM 中心对齐（p.811-812）/PwmPair 其它方法/`PwmPair.hz`（pending）/PWMB/多通道同步/P6.0·P6.1 死区脚对；ADC 连续/DMA；union 返回值/字面量构造实参/带载荷变体初值；I²C 多主机/10 位；`baud` 变参/`rx_errors`；UART2-4；ISR 重入；
- 事件：跨包事件（`on board.led.edge`，需 `pub periph` 事件导出设计）、`on irq` 语法/语义定稿、8051/Xtensa 真 ISR、`Can.last_error()`、`on stall` 重复未加限制；
- **真机 `read_mv`**：C 真机档/AVR（缺 VCC 事实，E8002）、STM32 VREFINT 路径（**缺 `VREFINT_CAL` 地址出处**，见 §121.3 待办）、Xtensa（u16 未支持）；8051 CHIPID7/8 每片 BGV 校准值、多次平均；宿主 3.3V/12 位为**假值**；
- Pwm：`PwmPair.hz`（pending）、C 真机/Xtensa 三方法；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询/EXTI·PCINT·TIMER 中断/边沿极性只有宿主/sim/寄存器级/编译期证据。

---

## 123 批次·四十三（**不需要真板**）：**AVR TIMER1/TIMER2 自定义向量** ＋ **8051 EAXFR/BKR 两处真板缺陷修复（含 SHA 变化）** ＋ **Xtensa `every` cpu_hz 换算** ✅（2026-11-10）

### 123.1 AVR 自定义向量扩展：TIMER1_OVF / TIMER2_OVF（task-159）

**手册实抽（ATmega328P 7810D，pypdf）**：**`TIMER1_OVF` Table 11-1 p.49 No.14**（0x001A ⇒ 0 起算 13 ⇒ **字 26**）、**`TIMER2_OVF` No.10**（0x0012 ⇒ 0 起算 9 ⇒ **字 18**）、`TIMER0_OVF` No.17 ⇒ 字 32（沿用）。**Timer1（16 位）**：`TCCR1A` **§15.11.1 p.108**、`TCCR1B` **§15.11.2 p.110**（`CS12:0`=bit2:0；clk/1024 = `0b101`，**Table 15-6 p.110**）、`TCNT1H/TCNT1L` **§15.11.4 p.111**（16 位 TEMP：**先写高字节再写低字节**才一起生效）、`TIMSK1` **§15.11.8 p.112**（`TOIE1`=bit0）、`TIFR1` **§15.11.9 p.113**（`TOV1`=bit0，执行向量时硬件清）；周期 = `(TOP+1)×prescaler/F_CPU` = 65536×1024/16 MHz ≈ **4.19 s**。**Timer2（8 位）**：`TCCR2A` **§17.11.1 p.127**、`TCCR2B` **§17.11.2 p.130**（`CS22:0`=bit2:0；clk/1024=0b101，Table 17-9 p.131）、`TCNT2` **§17.11.3 p.131**、`TIMSK2` **§17.11.6 p.132**（`TOIE2`=bit0）、`TIFR2` **§17.11.7 p.132**（`TOV2`=bit0）；周期 = 256×1024/16 MHz ≈ **16.38 ms**。芯片包补 `TIFR1=0x36`/`TIFR2=0x37` facts（SOURCE 行补 §15.11.9 p.113 / §17.11.7 p.132 地址）。
**设计/取舍**：支持 `interrupt TIMER0_OVF / TIMER1_OVF / TIMER2_OVF`（名字映射 `[avr.vec]`，接受 `_vect` 后缀）；**没有 `every` 时**由后端自开对应定时器（Normal 模式、`TCCRnB=0x05` clk/1024、`TCNTn=0`、`TIMSKn.TOIEn=1`；**周期固定不可配**：Timer0/Timer2 ≈16.38 ms、Timer1 ≈4.19 s）；`SEI` 在全部使能之后。**多个 `interrupt` 共存**：三颗定时器各自独立初始化/向量（`__isr_irq_timer*_ovf__`）/ISR（12 B 现场 + `RETI`）；`priority` 按"向量地址优先级"做**成对顺序检查**（地址更低却写数值更大的 priority ⇒ E8002）。**与 `every` 不冲突**：`every` 只占 Timer0 OVF；`interrupt TIMER1_OVF/TIMER2_OVF` + `every` 可共存（不同向量/各自 ISR）；与 `on` 的 INT/PCINT 向量、同向量重复、`every` + `TIMER0_OVF` 仍按原规则 **E8002 冲突**。**COMPA/COMPB 未做 ✗**：比较匹配需要 OCR/TOP 目标值配置，语言层没有可配置入口 ⇒ **E8002 点名**（不假装、也不给固定 magic 比较值）；USART/ADC/SPI/TWI/WDT 等未使能向量同样 E8002。ISR 体限制沿用 task-154（不许调用用户函数、无嵌套/临界区）。
**`zl-avr-sim`：既有模型可用 + 修到一个 16 位溢出 bug**：调研结论——sim **已建模** Timer0/1/2 计数、`TCCR1B/TCCR2B` 预分频、`TIMSK1/2`、`TIFR1/2` 与溢出派发、优先级（INT0(2)<INT1(4)<PCINT(6/8/10)<TIMER2(…)<TIMER1_OVF(26)<TIMER0_OVF(32)）⇒ 自定义向量无需新增寄存器语义。**修 bug（task-159 实跑抓到）**：Normal/CTC 分支原来用"`wrapping_add(1)` 回绕后 > max"判溢出，`0xFFFF+1` 在 u16 里回绕成 0 ⇒ **Timer1（16 位）溢出永远检测不到**（Timer0/2 的 8 位计数不受影响）；改为"回绕前先看 `prev >= max`"（§15.11.9 p.113 TOV1）。新增 sim 回归单测 `timer1_normal_overflow_sets_tov1_and_dispatches_vector_26`（`set_timer_counter(1,0xFFFD)` ⇒ 2 个定时器时钟后溢出、向量 26 执行、响应清 TOV1）。新增 `Machine::set_timer_counter(timer, value)` **注入 API**（等价于写 TCNTn、只改计数不动 TCCR/TIMSK/TIFR，≈20 行），用来把 **4.19 s 的 Timer1 溢出**压到几个周期内真跑。
**证据**：`zl-cgen-avr` **148 passed**（+4：`custom_irq_timer1_ovf_emits_init_vector_and_reti`——向量字 26 JMP、向量表恰 14 项、`TCCR1A=0`/`TCCR1B=0x05`/`TCNT1H=0`/`TCNT1L=0`/`TIMSK1=0x01`、RETI；`custom_irq_timer2_ovf_emits_init_vector_and_reti`——向量字 18 JMP、`TCCR2A=0`/`TCCR2B=0x05`/`TCNT2=0`/`TIMSK2=0x01`；`custom_irq_multiple_timers_coexist`——三颗 OVF 同时声明（priority 0/1/2 按地址顺序）⇒ 三条向量 JMP、`TIMSK0/1/2` 都使能、3 个 RETI；`custom_irq_timer1_coexists_with_every`——`every` + `interrupt TIMER1_OVF` 不冲突（Timer0 与 Timer1 两条向量都在、≥2 个 RETI）；失败用例更新：`USART_RX` ⇒ E8002「本任务只支持…」、`TIMER1_COMPA` ⇒ E8002「比较匹配需要配置、未做」）+ semantics **89 passed**（+3 spec 级真跑：`semantics_custom_irq_timer2_ovf_runs_real_isr`——注入 `TCNT2=0xFF` ⇒ 溢出 ⇒ ISR 执行（state.n≥1）轨迹含字 18；`semantics_custom_irq_timer1_ovf_runs_real_isr`——注入 `TCNT1=0xFFFE` ⇒ 溢出 ⇒ ISR 执行轨迹含字 26；`semantics_custom_irq_multi_timers_coexist_real_run`——三颗 OVF 同时声明、三计数器注入同时将溢出 ⇒ 三个 ISR 各跑一次（三个 state 字段各=1），轨迹顺序 **18 < 26 < 32**（§6.7 p.15））+ `zl-avr-sim` **93 passed**（含 Timer1 溢出回归单测）+ `avr_build` **41 passed**（+4 e2e：Timer1 程序 HEX 断言 word26 JMP + `TCCR1A/B`/`TCNT1H/L`/`TIMSK1`/RETI；Timer2 程序 word18 JMP + `TCCR2A/B`/`TCNT2`/`TIMSK2`/RETI；三颗共存 word18/26/32 三条 JMP/`TIMSK0/1/2`/3 RETI；失败 `TIMER1_COMPA` 与 `USART_RX` ⇒ E8002；既有 INT0-only e2e 增补断言无 `TIMSK0/1/2` 写 ⇒ 既有 on/every 产物不变）；**反空转**：把 Timer2 的 `TIMSK2` 使能位写 0 ⇒ 真跑 `semantics_custom_irq_timer2_ovf_runs_real_isr` FAILED（TIMSK2 0≠1）且单测 FAILED（TIMSK2 未写 1），还原后全绿。**未做 ✗**：COMPA/COMPB（需要 OCR/TOP 目标值配置 ⇒ E8002）、USART/ADC/SPI/TWI/WDT 等向量、**溢出周期固定不可配**（Timer0/Timer2 ≈16.38 ms、Timer1 ≈4.19 s @16 MHz；要可配周期需新增语言层配置，未做）、priority 仍只是"按向量地址检查声明顺序"（不能运行期配置）、无中断嵌套/临界区/抢占优先级、sim 仍有既有边界（Timer2 异步模式 ASSR 未建模、`set_timer_counter` 是测试注入 API 不是硬件行为）、真板周期精度/中断延迟/抖动 ✗。

### 123.2 修预置缺陷：8051 单路 `Pwm` 未置 `EAXFR=1`（task-158，Lead 已批准）—— 另顺带修正 task-155 引入的 PwmPair `BKR` 地址错误

**缺陷影响面**：STC8H 的 PWMA 寄存器在 **FEC0H 起的扩展 SFR（XFR）**，访问前必须 `EAXFR=1`（`P_SW2.B7`，手册 §3.1.2 印刷 **p.96**）。**单路 `Pwm` 全路径（task-123/149）都没置 EAXFR**：`PwmInit`（PS/PSCR/ARR/CCMR1/CCER1/BKR/ENO/CCR/EGR/CR1）+ 运行期 `set/set_raw/enable/disable/hz`（PSCR/CCR/ENO/EGR）全部失效 ⇒ **真板 PWM 完全不工作**；Exec8051 当时不校验 EAXFR 所以测试一直绿。`PwmPair`（task-155）新路径已置位、I²C 路径本来也有置位。
**修法**：`emit_pwm_init` 最开头（任何 PWMA XFR 写之前）加 `ORL 0BAH,#80H` = **`43 BA 80`**，与 PwmPair 既有写法一致。**运行期路径不重复置位**：EAXFR 是 `P_SW2` 的软件位，初始化置 1 后无任何代码/硬件语义会清它（只对 `P_SW2` 做 OR 0x80、不写其它位）；`set/set_raw/enable/disable/hz` 都在初始化之后执行 ⇒ 不重复（报告口径：若将来有代码清 EAXFR，需在对应路径重置）。
**Exec8051 新增 EAXFR 语义（可抓此类缺陷）**：新增 `xfr_window(addr)`：I²C XFR `0xFE80..=0xFE88`、PWMA XFR `0xFEB0..=0xFEDF`；`MOVX A,@DPTR`（E0）/`MOVX @DPTR,A`（F0）访问上述窗口时若 **`mem[0xBA]&0x80 == 0` ⇒ `run_to` 直接报错**："EAXFR=0（P_SW2.B7，手册 §3.1.2 印刷 p.96）时访问扩展 SFR 0x….——扩展 SFR 访问前必须置 EAXFR=1"。兼容性：仓内所有 XFR 使用者（I²C、单路 Pwm、PwmPair）现在都会先置 EAXFR ⇒ 既有测试全绿；新增**反例单测**：只发 `PwmSetPercent`（无初始化、未置 EAXFR）⇒ Exec8051 真跑报 EAXFR 错误（验证语义生效）。
**额外发现并修正（task-155 引入的真板 bug）**：`PwmPairInit` 把 `BKR` 写到 **`0xFED4`**，但按手册地址表（印刷 **p.316**：FED0 PSCRH、FED1 PSCRL、FED2 ARRH、FED3 ARRL、**FED4 RCR**、FED5/6 CCR1H/L、…、**FEDD BKR**、FEDE DTR、FEDF OISR）——`0xFED4` 是 **RCR（重复计数器）**，`BKR.MOE` 根本没写上。已改为 **`0xFEDD`** 并更新 crate/e2e 断言；这是 PwmPair 产物变化的**唯一**原因（其 EAXFR 与 task-155 相同）。
**断言/SHA/文档更新清单（逐项）**：crate 新增 `single_pwm_sets_eaxfr_before_xfr_access`：① 机器码里 `43 BA 80` 的偏移 **<** 第一个 `90 FE ..`（PWMA XFR 写）偏移（**顺序断言**）；② 正例 Exec8051 真跑成功；③ **反例**（未置 EAXFR 就写 CCR1）⇒ run_to 报 EAXFR 错误；`pwm_pair_complementary_dead_time_registers` 的 BKR 地址断言从 `0xFED4` 改为 **`0xFEDD`**。`mcs51_build`：`mcs51_pwm_set_and_raw_build` 新增 **EAXFR 顺序断言**（`43 BA 80` 必须早于第一个 `90 FE ..`）+ 原逐字节断言全部保留并通过；`mcs51_pwmpair_deadtime_builds` 的 BKR 序列断言 `90 FE D4 74 80 F0` ⇒ **`90 FE DD 74 80 F0`**。**SHA 变化清单**（`app.bin`，**替代 §122.2 的旧记录**）：
| 夹具 | 旧 SHA-256 | 新 SHA-256 | 原因 |
| --- | --- | --- | --- |
| 单路 PWM（mcs51-pwm-main；§122.2 的 `861077e8…`） | `861077e805da7a77b848b732285c19ab81ed272c712dde3195e5a6e8a555a798` | **`3a1a35bec2f606a30f50a606b9552d6f7e3695dc1a2e4ad38bee38ef1d9b6fb7`** | 新增 3 字节 `43 BA 80`（EAXFR） |
| PWM hz（mcs51-pwm-hz-main） | `5326344e57fc8aabdb228a47fd81a8ef66ed4363949ddd6acec850be611e922c` | **`b662da03c8db26619ef3ede78fd1d89cb1cd251bd0b159cc7dc095f80f6499d4`** | 初始化同样补 EAXFR |
| PwmPair（mcs51-pwmpair-main；§122.2 的 `a6beba67…`） | `a6beba6751db312c60922baa6b1e6f330d43b283c7d22b8ed25332c2f676de96` | **`dc7a818987adebfd724f3e579ac6594a427a2ebdef85f9c3a80ee5d1238a5bf0`** | **BKR 地址修正**（FED4→FEDD；EAXFR 本来就有） |
| i2c-probe / spi / adc / union-payload | —— | **逐字节不变**（`a81e2a62…`/`a50d7f17…`/`26f5719e…`/`9993685e…`） | 不受影响 |
**证据**：`zl-cgen-8051` **142 passed**、`mcs51_build` **51 passed**（更新后的逐字节断言）；**反空转**：把单路 `PwmInit` 的 `ORL 0BAH,#80H` **移到第一个 PWMA XFR 写（`90 FE B2`）之后**再跑 ⇒ `single_pwm_sets_eaxfr_before_xfr_access` **立刻红**（"EAXFR 必须早于第一个 PWMA XFR 写"），还原后 **142 passed** 全绿。**真板 ✗**（修复后仍无板；证据 = 手册 p.96/p.316 + Exec8051 新语义 + 机器码顺序断言 + HEX 构建）；中心对齐/PWMB/多通道/PwmPair 其它方法等仍按 task-149/155 点名。

### 123.3 Xtensa `every` 端到端前置：cpu_hz/CCCOUNT 换算事实与启动垫片（task-160）

**现状（调研）**：`every`/`after` 下译早已有：`LowerTarget{startup: Option<Startup>, cpu_hz: Option<u32>}`（`mir_lower.rs:3270`）；启动垫片 `emit_startup`（:5397）做「栈顶 → 清 state → `call0 main` → 调度循环」；调度循环 `rsr a8,CCOUNT`（SR 234）→ 对每任务 `delta = now-last`、`blt delta, cycles ⇒ skip`、到期写时间戳并 `call0 task`（:5481 起）。**事实源现状（问题）**：`packages/chip/espressif/esp32s3/chip.toml` 原来 `cpu_hz = 240000000`（注释"Datasheet 第 3 页"）——那是 **Datasheet 的 240 MHz 上限**，被当成了实际 CPU_CLK；`zl build` 直接把它塞进 `LowerTarget.cpu_hz`（`crates/zl/src/main.rs:1040`，不在本任务写域）。target 包没有 `[clock] sysclk_hz`，`[target]` 也没有频率字段 ⇒ 事实唯一入口就是芯片包 `cpu_hz`。**换算现状（问题）**：`cycles = period_ms × cpu_hz / 1000`（先乘后除，**没有任何整除检查**），`collect_literals` 里同一公式又写了一遍（两处不一致风险）。
**事实与页号（TRM v1.8 实抽）**：**TRM p.529 §7.2**：时钟源 PLL_CLK（**320 或 480 MHz**）、XTAL_CLK（**40 MHz**）、RC_FAST（17.5 MHz）等。**TRM p.530 §7.2.4.1 CPU Clock** 原文：「CPU_CLK is the master clock for CPUx and it can be **as high as 240 MHz when CPUx works in high performance mode**」；「**By default, the CPU clock is sourced from XTAL_CLK with a divider of 2, i.e., the CPU clock is 20 MHz**」；Table 7.2-1/7.2-2：XTAL_CLK ⇒ `XTAL/(PRE_DIV+1)`（PRE_DIV 默认 1 ⇒ 20 MHz）；PLL 480 ⇒ /6=80、/3=160、**/2=240**；PLL 320 ⇒ /4=80、/2=160（`SYSTEM_SOC_CLK_SEL`/`SYSTEM_PLL_FREQ_SEL`/`SYSTEM_CPUPERIOD_SEL`）。**`CCOUNT`**：Xtensa 32 位自由运行 **CPU 周期计数器**（SR 234，"CCOUNT & 234 & CPU cycle counter"）⇒ 计数频率 = CPU_CLK；**不需要初始化 CCOUNT，轮询调度也不需要 CCOMPARE**（本仓库 `crates/zl-cgen-xtensa/src/isa.rs` 的 `Rsr` 注释引用 `SpecReg.tex:17`；CPU_CLK 定义见 TRM p.530）。**结论**：240 MHz 是「高性能模式上限」**不是默认**；本后端**不配置时钟** ⇒ 唯一有出处可用的实际值 = **TRM p.530 复位默认 20 MHz**。已把芯片包事实改 `cpu_hz = 20000000`（注释引 p.530 默认值与"上限≠默认"），`max_sysclk_hz` 保留 240000000（p.530 上限）；`SOURCE` 新增「CPU_CLK / CCOUNT」事实表（p.529-530、Table 7.2-2、SpecReg.tex:17、未验证项）。
**实现（L1 换算）**：`lower()` 任务校验改为：① `cpu_hz` 缺失（0）⇒ **E8002**（文案点明本包按 TRM p.530 默认 20 MHz、见 SOURCE）；② **`cycles_per_ms = cpu_hz/1000` 必须整除**：`hz % 1000 != 0` ⇒ **E8002 点名"不近似"**（否则周期系统性偏）；③ `cycles = period_ms × cycles_per_ms` 用 `checked_mul`（**溢出 ⇒ E8002**），再检查 `> i32::MAX`（有符号比较上限，原有检查保留）。`collect_literals` 的周期常量改成**同一公式**（`period_ms × (cpu_hz/1000)`，仅当能整除才预置进池）⇒ 收集与发射不会再不一致。
**L2 启动垫片差异（结论）**：CCOUNT 自由运行、默认使能 ⇒ **不需要写 CCOUNT/CCOMPARE**；现有垫片的 CCOUNT 轮询路径**够用**。缺的是「时钟配置」本身（本后端不写 `SYSTEM_SOC_CLK_SEL`/PLL/分频）⇒ 依赖复位默认 20 MHz 或引导链设置；另：`delta = now - last` 的 32 位回绕在「相隔 < 2^31 周期」内是正确的（`blt` 有符号比较在 delta < 2^31 时等价无符号），超长停摆才会错——已如实记录。
**证据**：`zl-cgen-xtensa` **241 passed**（+3：`every_cycles_use_exact_cycles_per_ms`——`cpu_hz = 20 MHz` + `every 10ms` ⇒ 字面池含 **200_000**（10ms × 20000）；代码从 `code_origin` 解码后有 **`rsr CCOUNT`（SR 234）**；`every_rejects_non_integral_cycles_per_ms`——`cpu_hz = 1_000_500`（不能被 1000 整除）⇒ E8002 含"整除/不近似"；`every_rejects_cycle_count_overflow`——`period_ms = u64::MAX/500` ⇒ E8002（溢出）；原有 `every_tasks_fire_from_the_cooperative_scheduler`/`after_tasks_run_exactly_once`（cpu_hz=1MHz 的 Sim 真跑）继续绿）+ `xtensa_build` **39 passed**（e2e `every_tasks_build_into_the_image_with_a_scheduler` 增强为**产物断言**：真源码 `every 10ms` 真构建后 `app.hex` 字面池含 **200_000**、`app.lst` 里 **`rsr CCOUNT`（bits19:16=0011、bits15:8=234）≥1 条**；日志含"真板未验证"）；**反空转**：把两处 `/1000` 一致改成 `/100` ⇒ `every_cycles_use_exact_cycles_per_ms` **变红**（"字面池应有 … 200000，实得 [.., 2000000, ..]"），改回后 10 条 every 相关测试全绿；另试过只改一处 ⇒ 触发"字面池收集与发射不一致"内部不变量，也红。**产物变化清单**：**非 `every`/`after` 产物逐字节不变**（普通单对/两对 PwmPair 样例 `app.hex` `cmp` 完全一致，无任务 ⇒ 不碰 cycles 常量）；**变化**：仅含 `every`/`after` 的程序，周期常量从旧口径（240 MHz，如 10ms ⇒ 2_400_000）变为新口径（20 MHz 默认，10ms ⇒ **200_000**）——这是**修正错误事实**（上限当实际）+ 整除规则带来的有意变化，已清单化。**可执行验证结论（L3）**：**有**测试内建 Xtensa Sim（`crates/zl-cgen-xtensa/src/mir_lower.rs:13289` 的 `Sim`，unit 测可在 Sim 上真跑调度循环，`every_tasks_fire_from_the_cooperative_scheduler` 用 `cpu_hz=1MHz` 真跑 ~4200 步验证触发次数）；**没有**独立 Xtensa 模拟器/QEMU/真板（`crates/` 只有 `zl-avr-sim`）⇒ e2e 只能到「构建级 + 常量/读序列断言，运行需真板/QEMU ✗」；**真板未验证 ✗**。
**未做 ✗**：**时钟配置不做**（本后端不写 `SYSTEM_SOC_CLK_SEL`/PLL/分频，只能按 TRM p.530 复位默认 20 MHz 换算；若实际引导链把 CPU_CLK 设到 80/160/240 MHz，`every` 周期会按比例错 ⇒ 必须同步改芯片包 `cpu_hz`，已写进 SOURCE 的"未验证 ✗"）；无真实运行验证（无 Xtensa QEMU/真板，Sim 只覆盖 unit 级）；无 CCOUNT 回绕/长停摆补偿（`delta < 2^31` 周期内正确；超长停摆或超长周期 >2^31 周期会误判）；无 CCOMPARE/中断（调度是纯轮询协作式，任务长时间不返回会饿死其它任务，语言层无抢占）；`after` 一次性任务的"跑过"标记与 `every` 共用同一时间戳槽语义（原有设计，未改）。

### 123.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 60 ｜ zl-cgen-8051 142 ｜ zl-cgen-avr 148 + semantics 89 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 241 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 41 ｜ mcs51_build 51 ｜ xtensa_build 39 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ event_parse 3 ｜ can_event 4 ｜ fake_can 10 ｜ hal_stm32* 32
check-packages **145/66** ✓ ｜ check-assertions **2448 条 / 127 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 35 配置 / 107 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 123.5 仍未做 / 未验证 ✗

- AVR：COMPA/COMPB 比较匹配（需 OCR/TOP 配置）、USART/ADC/SPI/TWI/WDT 自定义向量、可配 overflow 周期、中断嵌套/临界区/抢占优先级、PCINT 同组多引脚分发、PC6/RESET 与 PB4/PB6/PB7/PD7 facts、u32/f32/记录形参、递归、栈溢出检测；C 真机档 `Gpio.Exti` 极性（需逐芯片边沿寄存器事实）；
- 8051：PWM 中心对齐（`CR1.CMS` p.811-812，手册无整条频率公式）、PwmPair 其它方法、`PwmPair.hz`（pending）、PWMB、多通道同步、P6.0/P6.1 死区脚对、单路 complementary/dead_time_ns；ADC 连续/DMA；union 返回值/字面量构造实参/带载荷变体初值；I²C 多主机/10 位；`baud` 变参/`rx_errors`；UART2-4；ISR 重入；
- Xtensa：**时钟配置**（`SYSTEM_SOC_CLK_SEL`/PLL/分频 ⇒ 目前只能用复位默认 20 MHz，改频会错）、CCOUNT 回绕/长停摆补偿、CCOMPARE/抢占、`CAP_SYNC_SW` 自由运行语义、句柄形参跨模块边界；
- 事件：跨包事件（`on board.led.edge`，需 `pub periph` 事件导出设计）、`on irq` 语法/语义定稿、8051/Xtensa 真 ISR、`Can.last_error()`、`on stall` 重复未加限制；
- **真机 `read_mv`**：C 真机档/AVR（缺 VCC 事实，E8002）、STM32 VREFINT 路径（**缺 `VREFINT_CAL` 地址出处**，见 §121.3 待办）、Xtensa（u16 未支持）；8051 CHIPID7/8 每片 BGV 校准值、多次平均；宿主 3.3V/12 位为**假值**；
- Pwm：`PwmPair.hz`（pending）、C 真机/Xtensa 三方法；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期只有宿主/sim/寄存器级/编译期证据。

---

## 124 批次·四十四（**不需要真板**）：**8051 PWMA 中心对齐** ＋ **AVR u32 值形参/返回** ＋ **C `PwmPair` 宿主假模型** ✅（2026-11-10）

### 124.1 8051 PWMA 中心对齐（task-162）—— spec `Pwm.align` + `CR1.CMS`

**spec diff（已批准落地）**：`Pwm` 族新增 config **`align: u32`**（**1 = 边沿对齐（缺省，产物与旧版逐字节相同）、2 = 中心对齐**；其它值 ⇒ E8002）；`gen-stdlib` 重生成 + `--check` 绿 → **23 种类 / 36 配置 / 107 方法 / 25 内建**（config **35→36**、方法数不变）；`spec/stdlib.md` 加配置行 + §2.2 中心对齐公式/证据等级/1% 风险/占空比/整除/后端点名段；`gen-docs-site` 重生成 + `--check` 绿。
**手册实抽（STC8H §22，印刷页 = PDF 页 − 22）**：`PWMA_CR1.CMS[1:0]`：`00`=边沿对齐、`01/10/11`=中央对齐模式 1/2/3（三种模式的 OC 中断标志差异）——**§22.7.4 印刷 p.811-812**（PDF 833-834）**证据 A（原文位定义）**；中心计数：计数器从 0 上计数到 `ARR` 再下计数到 0；**注：CEN=1 时不允许从边沿切到中央** ⇒ 只能在初始化时配置——**§22.3.6 印刷 p.783**、提示 **p.784**；`fCK_CNT = fCK_PSC/(PSCR+1)` —— **§22.3.3 印刷 p.780** **A**；"`ARR` 决定频率、`CCRi` 决定占空比"——**§22.5.7 印刷 p.798** **A**。**中心对齐整条频率公式手册没有 ⇒ 按"一周期 = 上计数（0→ARR）＋下计数（ARR→0）"推导（证据等级 B）**：`f = SYSclk/((PSCR+1)×2×(ARR+1))`（每方向 ARR+1 个 CK_CNT；`ARR=99` ⇒ **200** 个计数）；**若芯片实际按 `2×ARR=198` 计，偏差 = 1/(ARR+1) ≈ 1%，真板未验证 ✗**——已写进 `spec/stdlib.md`、`packages/chip/stc/…/SOURCE` §11、源码注释（`ir.rs`/`emit.rs`）三处。**占空比语义**：中心对齐 PWM 模式 1 下，上计数 `CNT<CCR` / 下计数 `CNT>CCR` ⇒ 高电平 = `2×CCR` 个 CK_CNT，占空比 = **`CCR/(ARR+1)`** ⇒ **沿用 `set(percent)` 的 100 级语义**（§22.5.7 p.798-800，推导 B）。
**设计（不改 `Periph` 结构体，避免破坏其它后端测试字面量）**：MIR 降级读 `align`，值域**只允许 1/2**（其它 ⇒ E8002，文案含 `align`/印刷 p.811-812）；`align=2` 时**只在 `main` 开头注入一条内部 `center（中心对齐 align=2）` 初始化语句**（用户语法写不出它；`align` 缺省/1 时**不注入**）；C/AVR/Xtensa 走各自"未知方法"路径 ⇒ **E8002 点名**（C 实跑 e2e 验证文案含"中心对齐"+"align"、**不生成任何调用/undefined symbol**）；AVR/Xtensa 真构建 e2e 未做（登记未做项）。
**数值口径**：`align=2` 下 `PSCR+1 = SYSclk/(hz×200)`，**必须整除**，否则 E8002（不四舍五入）；`hz()` 运行期改频同样按 200 计数（常量编译期算、变量走 u32 长除 + 整除/范围检查，超范围停机 trap）；占空比 `CCR/(ARR+1)` 沿用 `set(percent)` 语义（未改接口）。
**证据**：`zl-cgen-8051` **143 passed**（Exec8051 真跑 `pwm_center_align_sets_cms_and_pscr`：中心对齐初始化 + `set(50)` ⇒ **`CR1=0x21`（CEN=1|CMS=01）**、**PSCR=119**（240000/2/1000−1）、ARR=99、CCR=50；**边沿对照** ⇒ `CR1=0x01`、PSCR=239；中心对齐 `hz()` 运行期 ⇒ PSCR=119，形状断言 `90 FE D1 74 77 F0`）+ `mcs51_build` **54 passed**（+3 e2e：① `mcs51_pwm_center_align_builds`——真源码 `Pwm(hz=1_000, align=2)` HEX↔bin 逐字节 + **12 条 XFR 序列断言**（EAXFR/PS/PSCRH=0/PSCRL=0x77/ARRH=0/ARRL=99/CCMR1=0x68/CCER1=0x01/BKR=0x80/ENO=0x01/UG/**CR1=0x21**）；② `mcs51_pwm_center_align_named_failures`——`align=3` ⇒ E8002 含 `align`、`align=2, hz=1234`（240000/2 不能整除 1234）⇒ E8002 含 `200`；③ `c_backend_pwm_center_align_is_named`——C target + `Pwm(hz=1_000, align=2)` ⇒ 构建失败含 **E8002 + "中心对齐" + "align"**）；**Exec8051 建模边界**：只按**寄存器值**断言（`CR1` 的 CEN|CMS、PSCR/ARR，中心 vs 边沿对照），**未建模上/下计数方向 ⇒ 不能验证周期本身**，真板未验证 ✗（已写进报告与 SOURCE）；**反空转**：把中心对齐分母 `200 → 198` 后重跑 ⇒ `pwm_center_align_sets_cms_and_pscr` 红（频率/PSCR 断言抓到），还原后 143 passed 全绿。
**产物不变边界**：不写 `align`/`align=1` 的程序**逐字节不变**（实测重建）：单路 PWM `3a1a35bec2f606a30f50a606b9552d6f7e3695dc1a2e4ad38bee38ef1d9b6fb7`、PwmPair `dc7a818987adebfd724f3e579ac6594a427a2ebdef85f9c3a80ee5d1238a5bf0`、PWM hz `b662da03c8db26619ef3ede78fd1d89cb1cd251bd0b159cc7dc095f80f6499d4`、i2c-probe/spi/adc/union 全部未变；**新增夹具**（align=2）：`mcs51-release-mcs51-pwm-center-main/app.bin` SHA-256 = **`27cd9a4895cab741618105fc1d7ec542baa3c9c6cb56dca5cb91fe526be6d06b`**（供后续 PROGRESS/文档记录）。
**未做 ✗**：中央对齐模式 2/3（`CMS=10/11`）只做模式 1；中心对齐下的输出比较中断未做；AVR/Xtensa 真构建 e2e 未做（走各自"未知方法"点名；C 已实跑验证文案）；真板未验证 ✗（公式证据 B + 假设 2×(ARR+1)，若硬件 2×ARR 则 ≈1% 偏差；Exec8051 未建模计数方向）；PWMB/多通道/死区其它脚对等仍按 task-149/155 点名。

### 124.2 AVR u32 值形参 + 返回 u32（task-163）—— AVR273 §2.1 两对寄存器

**ABI 原文/页号（无出处不写）**：**Microchip AVR273 §2.1 "GCC Calling Convention"**（模块头已引原文 URL）：固定参数表从左到右分配到 **r25 → r18**；**"All arguments use an even number of registers. This results in char arguments consuming two registers."**；超出的参数走栈；返回值按大小用 r25..r18。**Table 2-1** 字节序：`b0=r24, b1=r25, b2=r22, b3=r23, b4=r20, b5=r21, b6=r18, b7=r19` ⇒ **u32 形参占两对寄存器（4 B）= r24,r25,r22,r23**（若第一对低字节是 `low`，序列是 `[low, low+1, low-2, low-1]`）；**返回 u32 ⇒ r24:r25:r22:r23**（同 b0..b3）；**栈上 u32 占 4 字节**（"even number of registers" ⇒ 栈参数也按偶数字节：u8/u16 = 2 B、u32 = 4 B）；固定参数栈顺序/清理方 AVR273 未单列 ⇒ 沿用 task-126 的本后端内部约定（从右往左压、被调方 POP 返回地址→POP 参数→PUSH 返回地址回去，调用者不清理；**不承诺与 avr-gcc/C 互操作**）。指令页号沿用 DS40002198：`CALL` p.53、`RET` p.109、`PUSH` p.107、`POP` p.105；`SREG.I` 见数据手册 p.279。
**实现**：`FnSig` 重构为按**声明顺序**的 `FnParam { ty, low: Option<u8> }`：寄存器槽按"对"分配（共 4 对）；**u8/u16 占 1 对、u32 占 2 对**；一旦某参数放不下（剩余对不足）⇒ 它和之后所有参数走栈。`param_reg_bytes(low,ty)`：u8→`[low]`、u16→`[low,low+1]`、u32→`[low,low+1,low-2,low-1]`；`stack_arg_bytes`：u8/u16=2、u32=4。`emit_user_call`：实参求值落 SRAM 临时槽（各按自身宽度）→ 按 `param_reg_bytes` 装寄存器 → 走栈参数从右往左**低→高 PUSH**（u32 4 字节）→ `CALL`；嵌套实参（`g(f(…))`）路径也扩到 4 字节压/弹。被调方序言：寄存器形参按同一字节序 `STS` 4 字节到 SRAM 形参槽；栈形参逆序 `POP r19/r18/r17/r16` 再写回 4 字节槽。返回值：`Stmt::Return` 对 `U32` 在 `RET` 前把 ACC 高两字节 `r26/r27` 搬到 ABI 返回寄存器 `r22/r23`；调用点 `eval(Call, U32)` 再把 `r22/r23` 归一化回 ACC 的 `r26/r27`（上层 state/表达式与 u8/u16 共用"结果在 ACC"）。**u8/u16 产物逐字节不变**（u8/u16 仍占 1 对，槽位/指令序列与 task-121/126 完全一致）。
**证据**：`zl-cgen-avr` **150 passed**（+2：`u32_params_and_return_use_avr273_register_pairs`——调用点 `LDS r24/r25/r22/r23`、被调方序言 4 条连续 `STS`（r24,r25,r22,r23）、`MOV r22,r26`/`MOV r23,r27`（返回）、`MOV r26,r22`/`MOV r27,r23`（调用点归一化）；`u32_stack_params_use_four_bytes`——>2 个 u32 形参 ⇒ 调用点 **≥4 条 PUSH**、被调方 `POP r19/r18/r17/r16` 取 4 字节）+ semantics **93 passed**（+4 spec 级真跑：`add32(100000,250000)=350000`、`mix(70000,7)=70007`（u32+u8）、`sum3(a,b,c)`（第三个走 4 字节栈）=600000、`add32(add32(1,2),3)=6`（u32 嵌套实参 4 字节压/弹））+ `zl-avr-sim` **93 passed（零改动**，指令/寄存器模型已足够）+ `avr_build` **42 passed**（+1 e2e：真源码含 `add32/mix/sum3`，HEX 断言 u32 返回搬运 `MOV r22,r26`/`MOV r23,r27`、调用点归一化 `MOV r26,r22`/`MOV r27,r23`、u32 形参序言 4 字节 `STS` 序列；既有失败用例 `avr_u32_value_param_is_rejected` 改为 **`avr_f32_value_param_is_rejected`**——u32 已支持、f32 仍 E8002）+ **反空转**：把 u32 返回高两字节搬运写错（`MOV r22,r27`/`MOV r23,r26` 互换）⇒ 真跑 83908400≠350000 + 单测红，还原后全绿（说明：先试过"对称地互换形参字节序"——调用点装载与被调方存储用同一排列会互相抵消、真跑仍正确 ⇒ 反空转改用**不对称**的返回搬运错误才有效）。
**未做 ✗**：f32/记录/数组/指针形参、可变参数、递归/可重入、`u64` 形参/返回值仍 **E8002** 点名；ISR（`every` 任务体 / `interrupt` 体）内调用带值形参/返回值的用户函数仍 E8002（ISR 与 main 共用 SRAM 临时槽、无栈溢出检测；u32 不例外）；无栈溢出检测；栈参数按 2/4 字节规则、不做 4 字节地址对齐（AVR 是字节栈、逐字节 push/pop、无对齐需求——ABI 页面依据下的推导，不是猜）；真板 ✗（构建级/机器码级/`zl-avr-sim` 真跑；不承诺 avr-gcc/C 互操作）。

### 124.3 C 后端 `PwmPair` 宿主档假模型（task-164）

**调研（现状）**：spec 的 9 个 `PwmPair` C 模板**本来就有**（`zl_pwm_pair_set({handle}, (u8){0})`、`_trip`/`_release`/`_is_tripped`/`_cbc_active`/`_fault_event`、`_set_raw({handle},{0},{1})`、`_enable`/`_disable`），`pending=["hz"]`，config `hz/dead_time_ns/carrier_*/fault_*/sync_group/phase_ticks` ⇒ **不需要改 spec 结构**；C 侧 `check_periph_config` 的 `"PwmPair"` 分支原来对**所有档位**声明级 E8002，`periph_call` 走通用 spec 模板（放行后自动可用）；模板符号审计原对 `PwmPair`/`PwmCapture` 两个族都跳过（注释写"模板永远不会发出"）需同步修正；`zl_pwm_*` 宿主先例（task-103）：`pwm_last[]`/`pwm_enabled[]` + `printf("zl: pwm[h] …")` trace、真机档 cgen E8002（无 hook）；**`FakePwm` 不存在**（现有替身只有 FakeGpio/FakeUart/FakeAnalog/FakeI2c/FakeSpi/FakeCan/1-Wire 等，没有 FakePwm、也没有 `also PwmPair` 的替身）⇒ 宿主 PwmPair 测试用**合成的宿主档芯片包**（`target="host"` + 两个 `PwmPair` 能力引脚）+ `zl build --run` 真跑，不需要 bind 替身。
**契约 diff（新增 9 个宿主-only 符号，命名沿用 `zl_pwm_*`）**：`void zl_pwm_pair_set(int h, u8 percent)`、`void zl_pwm_pair_trip(int h)`、`void zl_pwm_pair_release(int h)`、`bool zl_pwm_pair_is_tripped(int h)`、`bool zl_pwm_pair_cbc_active(int h)`、`u32 zl_pwm_pair_fault_event(int h)`、`void zl_pwm_pair_set_raw(int h, u32 a, u32 b)`、`void zl_pwm_pair_enable(int h)`、`void zl_pwm_pair_disable(int h)`（`zl_rt.h` 声明注释写明**宿主假模型、真板未验证 ✗**）。语义：记录 `last percent`/`raw a,b`/`enabled`/`tripped` + trace；`trip` 同时把 `enabled=false`（OST 强制安全电平方向），`release` 不自动恢复门控（需再 `enable`）；`cbc_active()`/`fault_event()` 在宿主**如实返回 false/0**（没有故障源，不假装有硬件故障）；`dead_time_ns`/carrier/fault/sync 等**声明期配置在宿主档不落**（宿主没有定时器模型）——**未做 ✗**（不新增 `zl_pwm_pair_dead_time_ns`，避免无来源的假实现）；`crates/zl-rt/src/lib.rs` 的 `ELSEWHERE_IS_FINE` 白名单登记这 9 个符号（宿主-only、真机档 E8002 ⇒ 裸机运行时不需要），注释同先例。
**cgen 接线**：`check_periph_config` 的 `"PwmPair"` 分支：`self.opts.target == RtTarget::Host` ⇒ **不再点名**（宿主假模型可用）；**真机档仍 E8002**（文案更新为"真机档"并指引宿主/8051/Xtensa，仍不假装互补/死区硬件）；**模板符号审计同步改**（去掉 `PwmPair` 例外、只留 `PwmCapture`）⇒ `zl_pwm_pair_*` 真会被查 `zl_rt.h`（配合本次头文件新增，审计通过）；单路 `Pwm`/其它外设生成逻辑**零改动**（只新增分支/符号）。
**证据**：新 `crates/zl/tests/pwm_pair_host.rs` **2 passed**：① `pwm_pair_host_mock_runs_and_emits_trace`——合成 host 芯片包 + `PwmPair(hz=1000, dead_time_ns=1000)`，程序 `set(75)`/`set_raw(100,200)`/`trip()`+`assert(is_tripped())`/`release()`+`assert(is_tripped()==false)`/`assert(cbc_active()==false)`/`assert(fault_event()==0)`/`enable()`/`disable()`，**真跑 `zl build --run --ticks 20`**，断言 stdout 含 `zl: pwm_pair[0] set=75%`、`set_raw=100,200`、`trip=1 (enabled=0)`、`trip=0`、`enabled=1`、`enabled=0 (physical low)`、`ticks=20` 且没有假故障事件打印；② 反空转 `pwm_pair_host_trace_tracks_the_percent_argument`——同一程序 `set(75)` vs `set(40)` 两次真构建真跑 ⇒ trace 分别 `set=75%`/`set=40%`，并交叉断言互不包含（参数写错/漏调用即红）。cgen 单测 **+2**（`pwm_pair_host_generates_mock_calls`：host 档 C 里出现全部 9 个 `zl_pwm_pair_*(ZL_PERIPH_drv, …)` 调用；`pwm_pair_real_target_is_still_named`：`RtTarget::ThumbV7m` 档仍 **E8002**、文案含 "PwmPair"+"真机档"）。`zl-cgen` **62 passed**、`zl-rt` **10 passed**；**产物不变**（非 `PwmPair` 产物零改动：Xtensa 普通样例 `app.hex` `cmp` **IDENTICAL**；`host_e2e` **31 passed**、`fake_devices` **18 passed** 回归全绿）。**Lead 侧补**：删掉测试文件里 unused `workspace_root`（clippy `dead_code` warning）。
**未做 ✗**：**真机档 `PwmPair`**（C 侧没有互补通道/硬件死区的驱动接口与芯片事实 ⇒ 真机档保持**声明级 E8002**；本轮只做宿主假模型；8051 真机实现已有、Xtensa 走 MCPWM）；**声明期配置在宿主不落/不校验/不生效**（`dead_time_ns`/`carrier_*`/`fault_*`/`sync_group`/`phase_ticks`——宿主没有定时器模型；程序里这些配置能编译通过但只影响真机后端；已在 `spec/stdlib.md` 与头注释点名）；`cbc_active()`/`fault_event()` 恒 false/0（宿主无故障源，如实返回，不是假实现）；**没有 FakePwm 替身**（宿主 PwmPair 验证走"合成 host 芯片包 + 真跑"，bind 替身层面未新增 PwmPair 替身）；真板未验证 ✗（没有真实互补输出/死区波形验证）。

### 124.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（Lead 修 pwm_pair_host 的 dead_code）
zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 62 ｜ zl-cgen-8051 143 ｜ zl-cgen-avr 150 + semantics 93 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 241 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 42 ｜ mcs51_build 54 ｜ xtensa_build 39 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ event_parse 3 ｜ can_event 4 ｜ fake_can 10 ｜ hal_stm32* 32
check-packages **145/66** ✓ ｜ check-assertions **2481 条 / 128 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 36 配置 / 107 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 124.5 仍未做 / 未验证 ✗

- 8051：PWM 中央对齐模式 2/3、中心对齐 OC 中断、PwmPair 其它方法、`PwmPair.hz`（pending）、PWMB、多通道同步、P6.0/6.1 死区脚对；ADC 连续/DMA；union 返回值/字面量构造实参/带载荷变体初值；I²C 多主机/10 位；`baud` 变参/`rx_errors`；UART2-4；ISR 重入；
- AVR：f32/记录/数组/指针形参、可变参数、递归、u64、ISR 内调用、栈溢出检测、COMPA/B、USART/ADC/SPI/TWI/WDT 向量、可配周期、中断嵌套/抢占、PCINT 同组多引脚、PC6/RESET 与 PB4/PB6/PB7/PD7 facts；C 真机档 `Gpio.Exti` 极性（需逐芯片边沿寄存器事实）；
- C 后端：**真机档 `PwmPair`**（无互补/死区驱动接口与芯片事实 ⇒ E8002）、宿主 PwmPair 声明期配置不落、FakePwm 替身；
- Xtensa：时钟配置（当前只能 20 MHz 默认）、CCOUNT 回绕补偿、CCOMPARE/抢占、`CAP_SYNC_SW` 自由运行语义、句柄形参跨模块；
- 事件：跨包事件、`on irq` 定稿、8051/Xtensa 真 ISR、`Can.last_error()`；
- **真机 `read_mv`**：C 真机档/AVR（缺 VCC 事实，E8002）、STM32 VREFINT 路径（**缺 `VREFINT_CAL` 地址出处**，见 §121.3 待办）、Xtensa（u16 未支持）；8051 CHIPID7/8 每片 BGV 校准值、多次平均；宿主 3.3V/12 位为**假值**；
- Pwm：`PwmPair.hz`（pending）、C 真机/Xtensa 三方法；
- STM32：多 ADC 同步驱动、ANASWVDD、差分、VDDA 板级事实、`us_now` 真板精度；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/u32 调用约定/互补输出只有宿主/sim/寄存器级/编译期证据。

---

## 125 批次·四十五（**不需要真板**）：**8051 中央对齐模式 2/3** ＋ **AVR f32 形参/返回（值传递子集）** ＋ **STM32 dual regular simultaneous ADC 契约** ✅（2026-11-10）

### 125.1 8051 PWMA 中央对齐模式 2/3（task-166）

**spec diff**：`Pwm.config.align` 值域 **1..=4**（1=边沿缺省、2/3/4=CMS 01/10/11，其它 E8002）；**config 36 不变、方法 107 不变**；`gen-stdlib --check` / `gen-docs-site --check` 绿。
**手册实抽（STC8H，印刷页=PDF−22）**：`PWMA_CR1` 位定义 **B7=ARPE、B6:B5=CMS[1:0]、B4=DIR、B3=OPM、B2=URS、B1=UDIS、B0=CEN**（§22.7.4 **p.811-812**）；三种中央模式**计数相同**（交替上/下，0→ARR→0；`CEN=1` 时不允许边沿→中央切换）§22.3.6 **p.783-784**；**差异只在 `CCxIF` 置位方向**：模式 1 只在向下、模式 2 只在向上、模式 3 上/下均置位（**p.812**）；ARR 定频率/CCR 定占空比 p.798 对 2/3 同样成立；频率公式沿用 task-162 推导（**证据 B**：`f=SYSclk/((PSCR+1)×2×(ARR+1))`，200 计数；若硬件 2×ARR 则 **≈1% 偏差、真板 ✗**）。
**实现**：`CR1 = 0x01(CEN) | (CMS<<5)` ⇒ align=2/3/4 ⇒ **0x21/0x41/0x61**；MIR 值域 1..=4（越界 E8002），仅 align≥2 注入**带模式参数**的内部 `center` 语句（用户语法写不出；缺省/1 不注入 ⇒ 旧产物不变）；三种中央模式统一 200 计数、ARR=99、`CCR/(ARR+1)`、`PSCR+1=SYSclk/(hz×200)` 必须整除否则 E8002；`PwmSetHz.center` 运行期同口径。C 实跑 e2e `align=4` ⇒ **E8002**（含"中心对齐"+"align"，无 undefined symbol）；AVR/Xtensa 走未知方法点名（真构建 e2e 未做）。
**证据**：`zl-cgen-8051` **143 passed**（Exec8051 真跑：模式 1/2/3 ⇒ **CR1=0x21/0x41/0x61**（含 B6:B5 掩码断言）、PSCR=119、ARR=99、CCR=50；边沿对照 0x01/239；中心 hz() PSCR=119）+ `mcs51_build` **55 passed**（+1 e2e `mcs51_pwm_center_modes_2_3_build`：align=3/align=4 真构建 HEX↔bin 逐字节 + PSCRL=119/ARRL=99/CCMR1=0x68/**CR1=0x41/0x61**；失败用例 align=5 ⇒ E8002、align=2+hz=1234 ⇒ E8002 含 200；C align=4 点名）；**反空转**：`CMS<<5` 错写成 `<<4` ⇒ e2e align=3 立刻红（实际写 0x21 而非 0x41），还原全绿。**Exec8051 未建模计数方向/CCxIF 时序 ⇒ 只按寄存器值断言，不验证周期/中断时序（真板 ✗）**。
**产物不变 + 新 SHA**：单路 PWM `3a1a35be…`、PwmPair `dc7a8189…`、PWM hz `b662da03…`、中心模式 1 `27cd9a48…` **全部逐字节不变**；新模式夹具：align=3 **`3602288a4ef1c21bab3ae2e384614ebc439ba10d2015f552514fd7902f559bee`**、align=4 **`602aa71216c9bd2e3a2caff4d5b1eed7293e1efbfb0900c354e4cf4b913600e6`**。
**未做 ✗**：CCxIF 时序/计数方向（Exec8051 未建模）、中心对齐下输出比较中断、AVR/Xtensa 真构建 e2e、PWMB/多通道/死区其它脚对、真板。

### 125.2 AVR f32 值形参 + 返回 f32（task-167，值传递子集）

**ABI 出处/证据等级**：**AVR273 §2.1**（"All arguments use an even number of registers"、超出走栈、返回值按大小用 r25..r18）+ **Table 2-1 字节序 `b0=r24,b1=r25,b2=r22,b3=r23,b4=r20,b5=r21,b6=r18,b7=r19`** ⇒ **f32（32 位）占两对寄存器 r24,r25,r22,r23（与 u32 同槽位/字节序）、返回 f32 同序、栈上 4 字节**；**AVR273 未单列 float 字节序 ⇒ 按"与 u32 同 4 字节槽序（IEEE-754 binary32 小端）"实现**（语言层 f32 定义）。指令页号沿用 DS40002198（CALL p.53/RET p.109/PUSH p.107/POP p.105）。
**现状与子集（不假实现）**：AVR 后端原本**完全没有 f32 支持**（`width(F32)=None`、`Const::Float` 被拒、无软浮点运行时）⇒ 本任务只做**值传递/存储子集**：f32 值形参、f32 返回值、`state` 字段（含 f32 常量初值/赋值）、函数间**透传**（`fn pick(x:f32)->f32{x}`）、f32 实参嵌套调用、>2 个 f32 栈参数（4 字节）。**f32 算术/比较/`as` 转换/一元运算一律 E8002 点名**（"AVR 后端的 f32 只支持值传递/存储；需要软浮点运行时（未做 ✗），不按整数位运算假算"）。
**实现**：`width(F32)=4` ⇒ `bytes_of`/`alloc`/load-store 自动可用；`init_bytes` 新增 `Const::Float` → IEEE-754 binary32 小端 4 字节；`eval` 新增 `Expr::Const(Const::Float)` 位模式装载；`param_reg_bytes(low,F32)` 同 u32 `[low,low+1,low-2,low-1]`；`stack_arg_bytes(F32)=4`；`check_value_fn_signatures` 允许 f32 形参/返回（pair 分配同 u32）；序言 4 字节 `STS`、`return f32` 把 ACC r26/r27 搬到 r22/r23、调用点再归一化回 ACC（返回条件从 U32 扩成 `U32|F32`）；**u8/u16/u32 产物逐字节不变**。
**证据**：`zl-cgen-avr` **152 passed**（+2：`f32_params_and_return_use_u32_abi_shape`——调用点 `LDS r24/r25/r22/r23`、序言 4 条 `STS`、返回/调用点 MOV 互换、f32 初值 1.5 = `00 00 C0 3F`（IEEE-754 小端逐字节）；`f32_arithmetic_is_point_named` ⇒ E8002「f32 算术」）+ semantics **98 passed**（+5：`pick` 透传 1.5 bits、常量存储 2.5、`pick3` 栈参数 3.5、嵌套透传 1.25、f32 算术 E8002）+ `zl-avr-sim` **93 passed（零改动**，按 4 字节位模式搬）+ `avr_build` **43 passed**（+2：f32 程序 **CLI 真构建** HEX 断言 MOV/STS/LDI 初值序列；f32 算术构建失败 E8002）；**反空转**：f32 返回高两字节搬运互换（`MOV r22,r27`/`MOV r23,r26`）⇒ 真跑 3225354240≠1069547520 + 单测红，还原全绿。
**未做 ✗**：f32 算术/比较/转换/一元运算（需软浮点运行时）、`console.write(f32)` 等 f32 打印、记录/数组/指针形参、可变参数、递归/可重入、ISR 内调用带值形参/返回值函数、栈溢出检测、真板（不承诺 avr-gcc/C 互操作）。

### 125.3 STM32 多 ADC 同步：dual regular simultaneous 契约（task-168）

**事实/页号（pypdf 实抽仓库内 vendor PDF）**——芯片覆盖：**G431/G474 dual 已有**（RM0440 Rev9 **p.658** 写 master ADSTART 自动置 slave、**p.661 §21.4.30** `DUAL[4:0]`=**0b00110**=regular simultaneous、**p.706 §21.8.2** `ADCx_CCR` offset 0x308 DUAL bits 4:0、**p.710 §21.8.3** `ADCx_CDR` 0x30C `RDATA_SLV[31:16]`/`RDATA_MST[15:0]`）；**H743 本轮新实现**（RM0433 Rev9 **p.978-979** ADC1 master+ADC2 slave/触发只配 master、**p.982** DUAL=0b00110 + CDR 主从半字、**p.1038** `ADCx_CCR` offset **0x08**（`ADC12_Common`=0x40022300 ⇒ 0x40022308）、**p.1040** DUAL 编码 00110/写条件 ADSTART=0、**p.1042** `ADCx_CDR` offset **0x0C**、**p.1046** 寄存器映射、**p.1015-1016** CFGR EXTEN=00 软件启动/EXTSEL、**p.999-1000** ISR EOC=bit2/EOS=bit3/OVR=bit4 写 1 清）；**F407 本轮新实现**（RM0090 Rev6 **p.399 §13.9** ADC1 master→ADC2/3 slave/触发只配 master、**p.400** Dual 时 ADC_CDR 含 ADC1+ADC2、**p.403 §13.9.2** regular simultaneous、**p.404** ADC2 上半字/ADC1 下半字、**p.413** SR EOC bit1、**p.416** CR2 SWSTART bit30/EXTSEL 27:24/EXTEN 29:28、**p.425-426 §13.13.16** `ADC_CCR` offset **0x04** MULTI[4:0]=00110、**p.427 §13.13.17** `ADC_CDR` offset **0x08** `DATA2[31:16]`/`DATA1[15:0]`）；**F401/F411/G070 单 ADC 硬件 ⇒ 无 dual**（E8002「只有 ADC1」点名；F401/F411 vendor SVD 只有 ADC1、G070 DS12766 **p.67** 单 ADC 档）。
**契约方案（按推荐：只做 C 侧契约 + 文档，不加语言方法）**：**spec 方法结构零改动**（`spec/stdlib.json`/生成器/`zl-spec` 未动）；新增 **C 侧芯片契约**（只进 capable 芯片 `drivers.h`）：`uint32_t zl_adc_read_dual(uint8_t port_a, uint8_t bit_a, uint8_t port_b, uint8_t bit_b, uint8_t resolution_bits)`，返回 `(slave<<16)|master`（按请求分辨率右移），**ADC1 master + ADC2 slave、单次、软件触发 regular simultaneous**；**语言层没有多 ADC 方法**（`-DZL_ADC_SIMULTANEOUS` 板级"多个独立 ADC 各自连续采样"仍 **E8002** 点名、文案指向 `zl_adc_read_dual()`（G4/H7/F407）或"只有 ADC1"（F401/F411/G070））；**cgen/zl-rt 未改**（无语言方法 ⇒ 无生成/契约接线）；`spec/stdlib.md` 加文档一节说明"这是芯片 C 契约、不是语言方法"。
**实现**：H743/F407 `registers.c` 新增 dual（单通道路径初始化 → 清 ADSTART → CFGR EXTEN=00/EXTSEL=0 → `CCR = (CCR & ~0x1Fu) | 0x06u` → 只写 master ADSTART → 等两个 EOC → 读一次公共 `CDR` 取主/从半字 → 清 EOC/EOS/OVR、恢复 independent、按 16→N 位右移）+ `drivers.h` 声明 + `ZL_ADC_SIMULTANEOUS` 守卫 + `SOURCE` 事实节；F401/F411 单 ADC 守卫；G4 文案升级指向 `read_dual`。
**证据**：`adc_dual_stm32` **4 passed**（G4 原契约测试仍绿 + H7/F4 真编译/`nm` 见 `zl_adc_read_dual`/事实 token（H7：`ADC12_Common`/`RDATA_SLV`/`RDATA_MST`；F4：`ADC_Common`/`DATA2`/`DATA1`）+ **精确编码断言 `(c->CCR & ~0x1Fu) | 0x06u`** + 单 ADC 芯片不假实现 + `-DZL_ADC_SIMULTANEOUS` 在 capable 芯片仍 E8002）；hal/adc 回归 **10 个目标 40 条全绿**；**反空转**：H743 DUAL 编码 `|0x06u`→`|0x07u` ⇒ `h7_and_f4_dual_adc_drivers_compile_and_expose_the_contract` **FAILED**，恢复通过；**产物不变**（不调 dual 的程序生成侧零改动；芯片包只新增一个 C 函数符号）；**无"真源码调用 dual"的 e2e/真跑**（C 侧契约不经 cgen、语言层无方法）；真板 ✗。
**未做 ✗**：triple（ADC1+2+3）/ADC3 组合、injected simultaneous/alternate trigger/interleaved、DMA 搬运、AUTDLY、过采样；板级 `-DZL_ADC_SIMULTANEOUS`（多个独立 ADC 各自连续采样）仍未实现；语言层多 ADC 方法（按推荐未动 spec 方法结构）；其它 STM32 包（F103/F7/G0 其它/H5…）；真板（寄存器序列按 RM 推演，未上板测时序/同步误差）。

### 125.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 62 ｜ zl-cgen-8051 143 ｜ zl-cgen-avr 152 + semantics 98 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 241 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 43 ｜ mcs51_build 55 ｜ adc_dual_stm32 4 ｜ xtensa_build 39 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ hal_stm32*/adc 40
check-packages **145/66** ✓ ｜ check-assertions **2516 条 / 129 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 36 配置 / 107 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 125.5 仍未做 / 未验证 ✗

- 8051：CCxIF 时序（Exec8051 未建模计数方向）、中心对齐 OC 中断、PwmPair 其它方法、`PwmPair.hz`、PWMB/多通道/P6.0·6.1、ADC 连续/DMA、union 返回值、I²C 多主机/10 位、`baud` 变参/`rx_errors`、UART2-4、ISR 重入；
- AVR：f32 算术/比较/转换/打印（需软浮点运行时）、记录/数组/指针形参、变参、递归、u64、ISR 内调用、栈溢出检测、COMPA/B、USART/ADC/SPI/TWI/WDT 向量、可配周期、嵌套/抢占、PCINT 同组多引脚；C 真机档 Exti 极性；
- C/STM32：真机档 `PwmPair`、宿主 PwmPair 声明期配置、FakePwm；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样、板级 `-DZL_ADC_SIMULTANEOUS`、语言层多 ADC 方法、其它 STM32 包；
- Xtensa：时钟配置（当前 20 MHz 默认）、CCOUNT 回绕补偿、CCOMPARE/抢占、`CAP_SYNC_SW` 自由运行语义、句柄形参跨模块；
- 事件：跨包事件、`on irq` 定稿、8051/Xtensa 真 ISR、`Can.last_error()`；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/u32·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 126 批次·四十六（**不需要真板**）：**8051 ADC 连续采样（软件续转）** ＋ **AVR u64 形参/返回** ＋ **跨包事件 `pub periph`** ✅（2026-11-10）

### 126.1 8051 ADC 连续采样（task-170，软件续转）

**实证结论（决定方案）**：**STC8H8K64U ADC 没有连续/自由运行硬件位**——`ADC_CONTR`（BCH）= **B7 ADC_POWER / B6 ADC_START / B5 ADC_FLAG / B4 ADC_EPWMT / B3:0 ADC_CHS**（§19.1.1 **印刷 p.678**）：`ADC_START` 写 1 开始、**转换完成后硬件自动清零**；`ADC_FLAG` 完成置 1、**必须软件清零**；**写 `ADC_START=0` 不会停止正在进行转换**。`ADCCFG`（DEH）= **B5 RESFMT / B3:0 SPEED**（`FADC=SYSclk/2/(SPEED+1)` ≤800 kHz，§19.1.2 **p.679-680**）——**没有 CONT/CONTC 位**。连续采样只有两条路：① **软件续转**（手册 ISR 例：清 FLAG → 读 `ADC_RES/ADC_RESL` → `ADC_CONTR |= 0x40` 继续转换，§19.6 例 **p.690-691**）；② **PWM 实时触发 ADC**（`ADC_EPWMT` B4，p.678，详情 §22）⇒ **未做 ✗**。以上已写死进 `SOURCE §12`、`spec/stdlib.json` 的 `Adc.config.continuous.doc`、`spec/stdlib.md`。
**spec（只改 doc）**：`Adc.config.continuous` 文档更新（8051 软件续转口径、无 `stop()`、`read_mv()` 连续 ⇒ E8002、PWM 触发未做、其它后端状态）；**config 36、方法 107 不变**；`gen-stdlib --check`/`gen-docs-site --check` 绿。
**实现**：`Adc(continuous=true)`：初始化（用户语句前）写 `ADCCFG` → `ADC_CONTR = 0x80|ch`（POWER|CHS）→ 约 1ms 稳定等待 → `ADC_CONTR = 0xC0|ch` **启动第一次转换**；此后每次 `read()`：**等 `ADC_FLAG` → 软件清 FLAG（`ANL ADC_CONTR,#0xDF`）→ 读 `ADC_RES/ADC_RESL`（右对齐 12 位）→ 重写 `ADC_START` 续转（`ORL ADC_CONTR,#0x40`）**（一次只有一个转换在飞，无中断/DMA/后台采样；**无 `stop()`**——START 写 0 不停、FLAG 软件清零，停只能关电源）。`read_mv()` 在 continuous 下 **E8002 点名**（要切通道 15+BGV，与单通道续转冲突）。**C 后端完全未改**（既有 `continuous` 驱动语义/产物不动）；AVR/Xtensa 保持原有点名。IR 新增 `AdcInitContinuous`/`AdcReadContinuous`（页号/语义/未做项写在 `ir.rs` 文档）；`emit_adc_convert` 抽出 `adc_power_wait`/`adc_read_result_into` 助手（**单次 read 机器码逐字节不变**）。
**证据**：`zl-cgen-8051` **144 passed**（Exec8051 真跑 `adc_continuous_rearm_sequence_runs`：初始化 `75 BC 80`（POWER|CHS）+ `75 BC C0`（首次 START）；每次 read **`53 BC DF`（清 FLAG）出现 2 次**、**`43 BC 40`（重写 START 续转）出现 2 次**且顺序 启动→清 FLAG→续转；两次 read 注入值都读到 **2048**；结束态 `ADC_CONTR = 0xA0`（POWER|FLAG，START 已自动清零）；Exec8051 模型加 `ORL ADC_CONTR,#40H` 触发转换 + `0x75` 的 ADC 逻辑抽成 `adc_start_conversion`）+ `mcs51_build` **57 passed**（+2 e2e：① `mcs51_adc_continuous_builds`——真源码 `AnalogIn(continuous = true)` + 两次 `read()`：HEX↔bin 逐字节 + 开电源/首次 START/清 FLAG≥2/续转≥2 断言；② `mcs51_adc_continuous_read_mv_is_named`——continuous + `read_mv()` ⇒ E8002 且文案含 `read_mv`/`continuous`；既有 `mcs51_adc_unsupported_shapes_are_named` 移除"continuous=true 未做"子用例——自本任务起已支持，**不是伪造**）；**反空转**：删掉 `emit_adc_continuous_read` 里的 `ORL ADC_CONTR,#0x40` 续转 ⇒ crate 单测**立即红**（"每次 read 必须重写 START 续转"），恢复后 144 passed。
**产物不变 + 新 SHA**：单次 ADC 夹具 `mcs51-release-mcs51-adc-main/app.bin` = **`26f5719e59dbf0befdfdba7bac7f059abd73f3c8e71c6e334c311a17cb42cbb0`**（与 task-117 记录相同）；**新连续夹具** `mcs51-release-mcs51-adc-continuous-main/app.bin` = **`76ba7ef06e2be36c647a863cb1b6637dc093812ff65f4238dc4db522ee42ea49`**；PWM `3a1a35be…`/PwmPair `dc7a8189…` 亦不变。
**Exec8051 边界**：只按寄存器值/序列断言，**不建模真实采样时序、ADC 中断、后台采样** ⇒ 不能验证真实循环采样周期/中断行为，真板 ✗。
**未做 ✗**：PWM 实时触发 ADC（`ADC_EPWMT`）、中断式连续采样/DMA/后台循环、多通道自动扫描（本批单通道续转）、`read_mv()` 连续、AVR/Xtensa continuous、真板。

### 126.2 AVR u64 值形参 + 返回 u64（task-171）

**重要纠正**：AVR 后端此前**完全没有 u64 值表示**（`width(Ty::U64)` 返回 `None`、无 ACC/槽位/算术路径；"task-34/129 已支持 u64 表达式"不成立）⇒ 本任务**不是"接 ABI"而是先给后端补 u64 值表示**，再做 ABI。
**ABI 出处/页号**：**Microchip AVR273 §2.1**（"All arguments use an even number of registers"、超出走栈、返回值按大小用 r25..r18）+ **Table 2-1 字节序 `b0=r24,b1=r25,b2=r22,b3=r23,b4=r20,b5=r21,b6=r18,b7=r19`** ⇒ **u64 占四对（8 个）寄存器 = `[r24,r25,r22,r23,r20,r21,r18,r19]`**（b0..b7，**正好用满全部参数槽**）；**返回 u64 同序用同一组 8 个寄存器**；**栈上 u64 = 8 字节**（偶数个寄存器规则）⇒ **>1 个 u64 参数第二个起必走栈 8 字节**。指令页号沿用 DS40002198（CALL p.53/RET p.109/PUSH p.107/POP p.105）。
**表示/子集**：**没有 8 字节 ACC**——本后端把 **AVR273 的 8 个 u64 寄存器本身当作 u64 的"结果寄存器组"**（`u64_reg(i)=[24,25,22,23,20,21,18,19]`）⇒ 形参装载、调用点取回、`return u64`、`state` 读写**不需要额外搬寄存器**（与 u8/u16/u32/f32 的 ACC 归一化路径不同）；常量用 `load_u64_imm`：先装 OP 组 r16..r23 再按 Table 2-1 置换（b0/b1 直搬 + (r18,r22)/(r19,r23) 交换）。**支持**：u64 值形参/返回值、`state` u64 字段、u64 常量初值/赋值、函数间透传；二元 **`+`/`+%`/`-`/`-%` 与逐位 `and`/`or`/`xor`**（左操作数先落 SRAM 临时槽、右操作数在 u64 寄存器组，逐字节 `ADD/ADC` 或 `SUB/SBC`；`LDS`/`MOV` 不影响标志 ⇒ 进位/借位链跨 8 字节保持）。**仍 E8002 点名**（不假算）：u64 **乘/除/移位/比较/`as` 转换/一元运算**、值位置 `if` 的 u64 结果（无临时槽搬运路径）。
**证据**：`zl-cgen-avr` **154 passed**（+2：`u64_params_and_return_use_four_register_pairs`——调用点 8 条 `LDS` 装 r24/r25/r22/r23/r20/r21/r18/r19、被调方 8 条 `STS`（b0..b7）、栈上第二个 u64 的 8 条 `PUSH` + 8 条 `POP`；`u64_unsupported_ops_are_point_named`——u64 乘法 ⇒ E8002「u64 二元运算」）+ semantics **103 passed**（+5 spec 级真跑：`add64(0x1_0000_0001, 0x2_0000_0002) = 0x3_0000_0003`（第二个 u64 走 8 字节栈、高 32 位参与运算）；`pass64(18446744073709551615u64) == u64::MAX`（64 位全保真）；`0x1_0000_0001 - 2 = 0xFFFF_FFFF`（低 32 位借位传到高位）；`0xFFFF_0000_0000_FFFF ^ 0x0000_FFFF_FFFF_0000 = u64::MAX`；u64 乘法 ⇒ E8002）+ `zl-avr-sim` **93 passed（零改动**，u64 全按现有 8/16/32 位指令搬）+ `avr_build` **45 passed**（+2：`avr_u64_params_and_return_build`——真源码（`add64`/`pass64`/`state x: u64`）**CLI 真构建** HEX 断言 8 条寄存器装载 `LDS`、8 条 `STS` 序言、栈参数 8 `PUSH`/8 `POP`、≥4 条 `ADC` 进位链；`avr_u64_unsupported_op_rejected`——u64 乘法构建失败 E8002）；**反空转**：把逐字节 `ADC/SBC` 链改成每字节 `ADD/SUB`（丢跨字节进位/借位）⇒ `semantics_u64_sub_borrow_chain` **FAILED**（`left: 4294967551` vs `right: 4294967295`），还原全绿（`add64` 无跨字节进位仍正确 ⇒ 用有借位的减法向量才有效）。**u8/u16/u32/f32 产物逐字节不变**（既有 154 条 lib 含 u32/f32 ABI 形状测试、103 条 semantics、45 条 e2e、sim 93 全过）。
**未做 ✗**：u64 乘/除/移位/比较/类型转换/一元运算（E8002 点名，本任务只做 `+ - & | ^` 子集）、u64 的 `console.write`/格式化、记录/数组/指针形参、可变参数、递归/可重入、ISR（`every`/`interrupt` 体）内调用带值形参/返回值函数、栈溢出检测、真板（不承诺 avr-gcc/C 互操作）。

### 126.3 跨包事件导出 `pub periph`（task-172）

**调研结论（现状）**：**`pub periph` 语法/导出表本来就有**——`crates/zl-syntax` 的 `PeriphDecl` 允许 `pub` 前缀（板级包 `pub periph led1: Gpio.Output on chip.pc13` 早已用于"导出绑定能力"）；HIR `ModuleExports.public` 里有 `Export::Periph { kind, pin: Option<ChipPinInfo>, active_low, open_drain }`（`crates/zl-hir/src/lib.rs:255-270`），跨包**方法调用**（`board.led1.high()`）与 **bind 替身**（`bind board.led1 = FakeGpio()`）已支持（task-50/52）。**缺口只在事件**：HIR `ItemKind::Event` 分支对 `path.len() > 2` 一律 `E2001`（"跨包外设事件暂未支持"），MIR `lower_event` 只接受 2 段 `<外设>.<事件>` 且要求 periph 已在 `out.periphs`（跨包外设不会自动出现）。其它后端：AVR（task-134 护栏）对 `program.handlers` 非空整类 `E8002`；8051 同；Xtensa 未改。
**设计/spec diff（新增语义、无新语法）**：`spec/syntax.md` 在 "`pub periph`" 示例后新增小节【`pub periph` 的事件导出】：导出包给句柄挂事件、下游写 `on <别名>.<外设>.<事件>`；规则五条——① 只有 `pub periph` 导出，普通 `periph` ⇒ **E2001**（文案"导出包必须声明 `pub periph <name>: <族>(…) on <引脚>`…普通 periph 不导出"）；② 事件名必须是该族 `events` 闭集成员（`spec/stdlib.md §4`），否则 **E2001 + 列出可用事件**；③ 每个 `(别名,外设,事件)` 只允许一个处理器（重复 E2001）；④ 目标最多三段（`>3` ⇒ E2001）；⑤ C 后端 main 上下文轮询可真跑，AVR/8051 既有整类 `E8002` 护栏不变、Xtensa 未动。`spec/stdlib.md §4` 补"跨包事件（task-172）"段。**无 `spec/stdlib.json` 方法/种类改动**（`gen-stdlib --check` 仍 23 种类/36 参数/107 方法/25 内建）。
**实现**：**L1 HIR**（`crates/zl-hir/src/lib.rs`）：`path.len()==3` 分支——查 `imports[alias].public[name]` 必须为 `Export::Periph`（否则 `E2001`）；按该 kind 的族校验 `zl_spec::event(family,event)`（否则 `E2001` 列出可用事件）；`record_cross_periph(alias,name,kind,pin,active_low,open_drain)` 登记导出属性；每 `(alias.name,event)` 只允许一个 handler（重复 `E2001`）；`path.len()>3` ⇒ `E2001`。**L2 MIR**（`crates/zl-mir/src/lib.rs`）：`lower_event` 支持 3 段——按 `self.imports[alias]` 的 C 前缀 + 外设名拼句柄（与 `board.led1.high()` 同一拼法），若 periph 不存在则用 `hir.cross_binds` 的导出属性 `ensure_cross_periph(..., real=true)` **合成带引脚的真外设**，再推 `EventHandler{handle,event,body}`；**C 后端事件轮询链路（`emit_events`/`zl_tick_body` + spec `poll` 模板）未改**，宿主真跑直接可用。**L3 未做**：AVR/8051/Xtensa 的跨包事件未实现/未单独验证（AVR/8051 对 `program.handlers` 整类既有 `E8002` 护栏继续生效，不会假装支持；Xtensa 未动）。
**证据**：新 `crates/zl/tests/cross_package_event.rs` **4 passed**：① **真跑**——两 units（导出包 `pub periph btn: Gpio.Output on chip.pc13` + 依赖包 `on board.btn.edge { state.edges +% 1 }`），`bind board.btn = FakeGpio()` + `board.btn.set(true/false)` + `step(1ms)` ⇒ `state.edges` **0→0→1→2**（第一次轮询只记基准，与 `zl_gpio_poll_edge` 语义一致），`zl test` 真跑通过；② 导出包只写普通 `periph` ⇒ `E2001` + "pub periph" + `board.btn` 点名；③ `on board.btn.bogus_event` ⇒ `E2001` 并列出可用事件（含 `edge`）；④ 同一事件两个 `on` ⇒ `E2001`（"只允许一个处理器"）。**反空转**：把 HIR 事件闭集校验临时改成 `if false` ⇒ `unknown_event_on_exported_periph_is_e2001` **FAILED**，恢复后通过。**既有单包事件/产物不变**：2 段路径代码未动；`event_parse` 4、`host_e2e` 3、`can_event` 4、`gpio_edge_polarity` 31 全绿；`avr_build` **45 passed**（含逐字 HEX 断言）、`mcs51_build` **57 passed** ⇒ 单包事件产物逐字节不变。
**未做 ✗**：AVR/8051/Xtensa 的跨包事件真跑（AVR/8051 整类 E8002 护栏不假装，Xtensa 未验证——本任务只落 HIR/MIR + **C 宿主档**）；事件元数据仍从 kind 的族推导（未在 `Export::Periph` 里加显式 events 列表）；跨包 **`pub pin`**（未绑定外设）上的事件未做（只支持 `pub periph` 句柄）；重名（同包/跨包同名 periph）未新增专门检查（既有规则不变：同包重名 E2001、跨包按别名隔离）；真板 ✗。

### 126.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-syntax 27 ｜ zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 62 ｜ zl-cgen-8051 144 ｜ zl-cgen-avr 154 + semantics 103 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 241 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 45 ｜ mcs51_build 57 ｜ cross_package_event 4 ｜ adc_dual_stm32 4 ｜ xtensa_build 39 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ hal/adc 40
check-packages **145/66** ✓ ｜ check-assertions **2552 条 / 130 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 36 配置 / 107 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 126.5 仍未做 / 未验证 ✗

- 8051：PWM 触发 ADC（`ADC_EPWMT`）、ADC 中断/DMA/后台循环/多通道扫描、`read_mv()` 连续、CCxIF 时序/中心 OC 中断、PwmPair 其它方法、`PwmPair.hz`、PWMB/多通道、union 返回值、I²C 多主机/10 位、`baud` 变参/`rx_errors`、UART2-4、ISR 重入；
- AVR：u64 乘/除/移位/比较/转换/打印、f32 算术/打印、记录/数组/指针形参、变参、递归、ISR 内调用、栈溢出检测、COMPA/B、USART/ADC/SPI/TWI/WDT 向量、可配周期、嵌套/抢占、PCINT 同组多引脚；C 真机档 Exti 极性；
- 语言层/事件：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、导出表显式 events 元数据、`on irq` 定稿、8051/Xtensa 真 ISR、`Can.last_error()`；
- C/STM32：真机档 `PwmPair`、宿主声明期配置、FakePwm；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样、板级 SIMULTANEOUS、语言层多 ADC 方法、其它 STM32 包；
- Xtensa：时钟配置（当前 20 MHz 默认）、CCOUNT 回绕补偿、CCOMPARE/抢占、`CAP_SYNC_SW` 自由运行语义、句柄形参跨模块；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/延时与 µs 时基/union 布局/单态化/调用约定/事件轮询/跨包事件/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 127 批次·四十七（**不需要真板**）：**8051 union 返回值（静态返回槽）** ＋ **AVR 记录形参/返回** ＋ **`Can.last_error()`** ✅（2026-11-10）

### 127.1 8051 union 作函数返回值（task-174，静态返回槽方案 b）

**方案（b）静态返回槽（已批准）**：`fn f() -> U` 分配 **`<fn>$ret`（tag u8）＋ `<fn>$ret__pl`（定宽 payload；无载荷 union 不分配）** 两个静态 DATA 槽；函数内 `return <Variant>` / `return <union 局部/state/形参>` 写槽；调用点**只允许立即消费**（`let x: U = f()` / `state.u = f()`）处**整块复制**（`E5 src`/`F5 dst`）。**未走 (a) 调用方缓冲/隐藏指针**：8051 需 `@Ri`/DPTR 间接写 + 隐藏指针传参、约定链路过长（指令面 STC8H 手册指令集印刷 **p.364-366**），报告已写取舍。IR：`ir::Function` 新增 `ret_union: Option<UnionRet{tag, payload}>`（文档含正确性依据/真板 ✗）；`lower_function` 对 `Ty::Union` 返回分配槽（不再 E8002）；`union_call_into` 生成 `Call` + tag/payload 复制；`union_payload_stmt` 新增两个立即消费入口。
**正确性依据（实证）**：`crates/zl-cgen-8051/src/lower.rs` 的 `check_call_graph`（约 957 行起）**DFS 三色环检测**，发现调用环 ⇒ `E8002`「递归/可重入调用 …（形参槽/局部变量是静态的固定地址…）」；并对 **Timer0 中断与主循环共用函数** 单独点名 ⇒ `E8002`「Timer0 中断与主循环共用函数 …（ISR 可能打断主循环在该函数里的执行 ⇒ 重入覆盖静态现场）」；本后端 `interrupt`/事件处理器本身 `E8002` 点名（"本批只有 `every` 的 Timer0 中断"）、多个 `every`/`after` 也点名 ⇒ 不存在第二执行上下文。⇒ 静态返回槽 + 仅立即消费 ⇒ 任一时刻最多一个"已写入但未被复制"的返回值 ⇒ 槽不会互相覆盖（写进 `UnionRet` 文档与 `stdlib.md` 附段）。
**限制（E8002 点名，文案含"union 返回值"/"立即消费"）**：实参/嵌套位置（`g(f())`）——`lower_call` 与 `expr()` 两处；条件/子表达式（`if f()`、运算里）——`expr()`；`return f()` 转发——`stmt()` 的 return-call 分支；`return;`（union 函数无返回值）。
**spec 只改 doc**：`spec/stdlib.json` **零改动**；`spec/stdlib.md` **文件末尾追加"附：8051 union 返回值约定（task-174）"段**（静态返回槽/仅立即消费/不可重入依据/未做项），**未覆盖 task-176 的并发修改**（先读最新再追加）。
**证据**：`zl-cgen-8051` **145 passed**（Exec8051 真跑 `union_return_static_slot_runs`：`fn make() -> U { Lux(0x1234) }`（**刻意把 Lux 放在变体 #1、tag=1 非 0**）+ `fn passthru(u: U) -> U { u }`：`let a: U = make()` + `match` ⇒ **0x1234**；`state.u = make()` + 取回 `match` ⇒ **0x1234**；`passthru(a)` 形参槽→返回槽复制路径执行；机器码含 `LCALL`）+ `mcs51_build` **59 passed**（+2 e2e：① `mcs51_union_return_builds`——真源码（`make`/`passthru`/`match`/state）HEX↔bin 逐字节 + **LCALL ≥2、`E5…F5` 复制组 ≥4、payload 0x12/0x34 字节断言**；② `mcs51_union_return_nested_is_named`——实参位置 ⇒ E8002 含"union 返回值/立即消费"；旧 `mcs51_union_return_is_named`（task-145 L3"未做 ⇒ E8002"）**改为正例** `mcs51_union_return_builds_basic`，注释写明原因=已支持，**不是伪造**）；**反空转**：删掉调用点的 **tag 复制** ⇒ crate 单测**立刻红**（`make` 返回值经 `match` 读到 0x1234 失败，因 tag 落到 NoData(0)），恢复后 145 passed（第一次实验时 Lux=0 漏 tag 仍能过 ⇒ 已把测试 union 变体顺序改为 NoData(0)/Lux(1) 使 tag 复制**必被覆盖检测**）。
**产物不变 + 新 SHA**：task-119 既有 union 夹具逐字节不变——`mcs51-release-mcs51-union-payload-main/app.bin` = **`9993685ed921ab52c6973a695f671ef6de8c230f496235ae20249c4071bf8551`**、`mcs51-release-mcs51-union-wide-main/app.bin` = **`d02d7f992e92ebd2b3eff4bd243b3df76b584d50bf6a804b9c4497101390b97c`**（与 task-113/119 记录一致）；非 union 程序 `mcs51_build` 全绿；**新增 union 返回夹具** `mcs51-release-mcs51-union-return-main/app.bin` = **`ce92a9d5841185fe19ea2f4b34987dc24d67cd6570f52118718ae15aef34002f`**。
**未做 ✗**：union 返回值参与**表达式嵌套/条件/实参**、`return f()` 转发、多返回值/元组（全 E8002 点名）；调用方缓冲/隐藏指针方案（以后要多返回值/可重入再考虑，需 `@Ri`/DPTR 约定）；真板 ✗（证据 = 静态槽/复制机器码 + Exec8051 真跑 + HEX 构建）。任务原文 `let x: U = U { tag: 1, payload: 42 }` 语法与仓内实际不一致（实际 `Expr::Variant`/`match`），已按实际落地并点名。

### 127.2 AVR 记录值形参 + 返回记录（task-175）

**ABI 调研（实抽 AVR273 §2.1）**：原文只规定参数从左到右进 r25→r18、**每个参数占偶数个寄存器**、超出走栈、返回值用 r25→r18（Table 2-1 字节序）——**完全没有**结构体/联合/数组参数规定 ⇒ 标为 **"ABI 未规定聚合"**，采用**内部约定**（明确标注、**不承诺与 avr-gcc/C 互操作**）：**记录值 = SRAM 地址**（16 位地址放 `r24:r25`）；**记录形参** = 调用方按值拷贝到自己的 SRAM 缓冲 + 传缓冲地址（一对寄存器）；**记录返回** = **调用方返回缓冲 + 隐藏参数指针**（避免"被调方局部缓冲下一次调用被覆盖"的生命周期问题）；**布局**按 `spec/type-system.md §5`（声明序、自然对齐、不打包、末尾补齐；字段只支持标量 u8/u16/u32/u64/f32/bool；记录最大 **32 字节**）：`P{a:u8,b:u16}` ⇒ a@0、b@2、size 4。
**实现**：后端此前**完全没有记录支持**（`grep Ty::Record` 在 cgen-avr 0 处）⇒ 新增记录布局/存储（state 记录字段内联 size 字节、局部/形参记录槽 = 2 字节指针）、`RecordLit`/`Expr::Field` 求值（`Z` 装载 → `LD Z+` 按偏移读、字段宽度不足零扩展）、记录实参拷贝 + 地址对装载、形参序言 `STS slot,r24`/`STS slot+1,r25`、返回隐藏缓冲指针（最后参数）+ `Stmt::Return` 用 `LD Z+`/`ST Z+` 拷进调用方缓冲、`let/assign` 记录。**实跑抓到并修的两个 bug**：① 记录实参缓冲原来用普通 `alloc_temp`（低地址），而 `CALL` 后被调方序言从同一 `next_slot` 分配形参槽 ⇒ **覆盖调用方的记录拷贝**（实测 `P{a:u8,b:u16}` 的 a 变成 0x02）⇒ 改为**记录外部缓冲从 RAMEND−64 向下单独分配**（预留 64 B 栈空间；深调用/栈溢出仍未检测）；② 拷贝时用 OP 前进目标 `Z` 会踩掉刚读出的字节（返回记录全成同一字节）⇒ 改用 **r0** 临时前进。
**证据**：`zl-cgen-avr` **157 passed**（+3：`record_param_and_return_abi_shape`——记录实参 `LDI r24/r25` 地址对、被调方序言 `STS r24`/`STS r25`、字段读 `LD Z+` 序列；`record_return_uses_hidden_buffer_pointer`——隐藏参数装 `r20/r21`（第三对）、`return` 用 `ST Z+` 拷贝；`large_or_nested_record_is_point_named`——40 字节形参、嵌套记录 ⇒ E8002 点名）+ semantics **105 passed**（+2 spec 级真跑：`semantics_record_param_sum`——`type P={a:u8,b:u16}`；`sum(P(a=1,b=0x0203)) = 0x0204`（调用方拷贝+按偏移读字段）；`semantics_record_return_and_field`——`mk(7,0x1234).b = 0x1234`（隐藏返回缓冲 + 字段读））+ `avr_build` **47 passed**（+2：`avr_record_param_and_return_build`——真源码含 `sum` + 返回记录 `mk` **CLI 真构建** HEX，断言 `LD Z+`（`0x9001` 族）、`ST Z+`（`0x9201` 族）、`LDI r24/r25` 地址对；`avr_large_record_param_rejected`——40 字节记录构建失败 E8002 + "最大"）+ **反空转**：把字段偏移 +1（读错字段）⇒ `semantics_record_param_sum` **FAILED**（`left: 2` vs `right: 516`），还原全绿。**u8/u16/u32/u64/f32 产物逐字节不变**（只新增 Record 分支；`ty_of` 补 `Field/RecordLit/Call/Intrinsic`，非记录程序不受影响）。
**未做 ✗**：**记录字段写**（`p.a = …` / `state.p.x = …`）、**嵌套记录/记录数组**、**>32 字节记录**（含大记录栈传）、数组/指针形参、记录实参**嵌套调用**（`f(g())` 含记录值，E8002 点名）、递归/可重入、ISR（`every`/`interrupt` 体）内调用带值形参/返回值函数（含记录）、无栈溢出/深调用检测、记录外部缓冲固定预留 64 B 栈空间、记录初始化只支持编译期常量、真板 ✗（**聚合 ABI 是内部约定**，AVR273 未规定，不承诺 avr-gcc/C 互操作）。

### 127.3 `Can.last_error()` 错误码快照（task-176）

**spec diff**：`Can` 族 methods 新增 **`last_error() -> u32`**（`c="zl_can_last_error({handle})"`）；`FakeCan` 族新增两条**注入**方法 **`inject_error(u32)`**（`zl_fake_can_set_error_bits({handle}, {0})`）与 **`inject_busoff()`**（`zl_fake_can_inject_busoff({handle})`）。**取舍**：任务原估"107→108"只含 `last_error`；但按"FakeCan 加注入入口做可注入真跑"的要求，注入方法必须对 ZL 可见 ⇒ 共 **+3 个 spec 方法**，`gen-stdlib --check` 报 **110 方法**（107→110）；注入方法**只在 FakeCan 族**（宿主假模型），真机档不存在 FakeCan。已重新生成 `crates/zl-spec/src/stdlib.rs`；`spec/stdlib.md` 更新（FakeCan 行补注入方法、`Can` 方法表新增 `last_error()` 行，**语义标注"新增 spec 定义"**）。
**错误码语义（Lead 定义，写入 spec/stdlib.md）**：`Can.last_error() -> u32` **错误码快照**：`0` = 无错；**`bit0` 位错误（bit error）、`bit1` 格式错误（form error）、`bit2` ACK 错误（acknowledgement error）、`bit3` 总线关闭（bus-off）**——**语言层稳定语义、不暴露芯片寄存器位**。来源：宿主假模型由 FakeCan 注入；`send()` 遇注入的 `BusError` 时自动记 `bit2`，且与 `on bus.error` **共用同一份快照**（事件触发时读到同一份）。**真机档**：C 端无芯片 CAN 驱动 ⇒ `Can` 声明级 `E8002`（未做 ✗）。
**实现**：`zl_rt.h` 新增 `u32 zl_can_last_error(int h)` + `void zl_fake_can_set_error_bits(int h, u32 bits)` + `void zl_fake_can_inject_busoff(int h)`（含位定义/证据边界注释"假模型、真板未验证 ✗"）；`zl_rt_host.c` 新增 `can_last_error[ZL_MAX_PERIPH]` 快照数组（`zl_fake_can` 初始化清零）、`zl_can_last_error` 读快照（未 bind FakeCan ⇒ 点名停机，与其它 Can API 同口径）、`set_error_bits` = 快照替换为 `bits & 0xF`（0 清错）、`inject_busoff` = 快照置 `0x8`、`zl_can_send` 注入 BusError 分支同时 `can_last_error |= 0x4`；`zl-rt/src/lib.rs` 白名单：`zl_fake_can_set_error_bits`/`inject_busoff` 归 runtime-owned、`zl_can_last_error` 归 **CHIP_PROVIDED**（与 `zl_can_send/...` 同类；真机档 Can 声明级 E8002 不链接）⇒ 接口对齐测试通过。**cgen 零改动**：spec `c` 模板走既有 `periph_call` 泛化路径；真机档 `Can` 在 `check_periph_config` 已有**声明级 E8002**（task-78 护栏）⇒ `last_error` 自动被同一护栏挡住。
**证据**：新 `crates/zl/tests/can_last_error.rs` **3 passed**（`zl test` 真跑）：① `bind bus = FakeCan()`：`last_error()==0` → `inject_error(1)` ⇒ **1**（bit0）→ `inject_error(6)` ⇒ **6**（bit1|bit2）→ `inject_busoff()` ⇒ **8**（bit3）→ `inject_error(0)` ⇒ **0**；② 与 `on bus.error` 同快照：`bus.error_after(0)` + `send` ⇒ BusError ⇒ 下一拍 `step(1ms)` 事件触发，处理器里 `state.e = bus.last_error()` **== 4**（bit2 ACK），`bus.last_error()` 再读仍 == 4；③ **真机档点名**：同一程序 `zl build --target thumbv7m-none-eabi` ⇒ 失败且含 `E8002` + CAN 缺驱动说明。**反空转**：把宿主 `inject_busoff` 的位从 `0x8` 故意改成 `0x4` ⇒ `can_last_error_snapshot_reflects_injected_bits` **FAILED**（`assert … == 8u32` panic），恢复后通过。**既有产物/测试不变**：未改任何既有 Can 路径与生成逻辑；`can_event` **4 passed**、`fake_can` **10 passed** 全绿。
**未做 ✗**：**真机档 CAN 驱动**未做（芯片包无 CAN 事实）⇒ 真机档 `Can`/`last_error` 仍是**声明级 `E8002` 点名**（不假装）；错误码位语义是语言层定义，**未做与各芯片 CAN 错误寄存器（LEC/BOFF 等）的逐芯片映射**；FakeCan 未建模错误计数器/被动错误/恢复（error passive/recovery），只做快照注入与 BusError 自动 bit2；`inject_error` 的 bits 只保留低 4 位（0xF）、更高位未定义静默丢弃（注释写明）；真板 ✗。

### 127.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-syntax 27 ｜ zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 62 ｜ zl-cgen-8051 145 ｜ zl-cgen-avr 157 + semantics 105 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 241 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 47 ｜ mcs51_build 59 ｜ can_last_error 3 ｜ can_event 4 ｜ fake_can 10 ｜ cross_package_event 4 ｜ adc_dual_stm32 4 ｜ xtensa_build 39 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ hal/adc 40
check-packages **145/66** ✓ ｜ check-assertions **2585 条 / 131 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 36 配置 / 110 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 127.5 仍未做 / 未验证 ✗

- 8051：union 返回值表达式嵌套/条件/实参/`return f()` 转发/多返回值（E8002）；调用方缓冲/隐藏指针方案；ADC PWM 触发/中断/DMA/后台/多通道扫描/`read_mv()` 连续；CCxIF 时序/中心 OC 中断；PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；I²C 多主机/10 位；`baud` 变参/`rx_errors`；UART2-4；ISR 重入；
- AVR：记录字段写/嵌套记录/记录数组/>32B/数组·指针形参/记录实参嵌套调用；u64 乘/除/移位/比较/转换/打印；f32 算术/打印；变参、递归、ISR 内调用、栈溢出检测；COMPA/B、USART/ADC/SPI/TWI/WDT 向量、可配周期、嵌套/抢占、PCINT 同组多引脚；C 真机档 Exti 极性；
- 语言层/事件：AVR/8051/Xtensa 跨包事件；`pub pin` 事件；导出表显式 events 元数据；`on irq` 定稿；8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；宿主 PwmPair 声明期配置；FakePwm；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- Xtensa：时钟配置（当前 20 MHz 默认）、CCOUNT 回绕补偿、CCOMPARE/抢占、`CAP_SYNC_SW` 自由运行语义、句柄形参跨模块；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/延时与 µs 时基/union 布局与返回槽/记录 ABI/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 128 批次·四十八（**不需要真板**）：**8051 I²C 10 位地址** ＋ **AVR 数组形参** ＋ **Xtensa 时钟事实守卫（L1）** ✅（2026-11-10）

### 128.1 8051 硬件 I²C 10 位从机地址（task-178）

**取证分层**：**STC8H 手册实抽（§21，印刷页 = PDF−22）**：① **硬件明确不做 START 后仲裁、SCL 低电平无超时检测**（§21 开头 **p.735**）⇒ **无仲裁丢失位**（`I2CMSST=FE82H` 仅 MSBUSY/MSIF/MSACKI/MSACKO；`I2CMSCR=FE81H` 仅 EMSI+MSCMD[3:0]——**p.736**、§21.3.4 **p.739-740**）；② **无 10 位地址硬件寄存器**（`I2CSLADR=FE85H` 为 7 位从机地址——**p.736/741**）；③ 主机逐字节命令表 MSCMD：0001 START / 0010 发数据 / 0011 收 ACK / 0100 收数据 / 0101 发 ACK / 0110 STOP / 1001 START+发数据+收ACK / 1010 发数据+收ACK / **1011 收数据+发ACK(0)** / **1100 收数据+发NAK(1)**——§21.3.2 **p.738-739**；④ XFR 访问前 **EAXFR=1**（p.736）。**10 位地址协议本身按 I²C 标准（NXP UM10204 §3.1.2；外部标准引用、仓库内未 vendor 文本）**：`START + 11110 A9 A8 0 + 低 8 位`；读方向 `重复起始 SR + 11110 A9 A8 1 + 数据`。**多主机只做点名**（无仲裁检测/无多主调度/无时钟拉伸超时）。
**spec**：`I2c.Master` config 新增 **`addr_bits: u32`**（**7 缺省 / 10**；其它 MIR E8002）⇒ **config 36→37**、方法数 110/种类 23 不变；4 个方法加 **`accepts`**（地址放宽为 `u8|u16`，现有 7 位源码 `0x50u8` **不改一字**仍编译）；`gen-stdlib`/`gen-docs-site --check` 绿；`spec/stdlib.md` 配置行 + 10 位/多主说明。
**实现**：**不改 `Periph` 结构体**——MIR 读 `addr_bits`（7/10 校验、其它 E8002），**仅 `addr_bits=10`** 时在 `main` 开头注入内部 **`i2c10（10 位地址 addr_bits=10）`** 语句（用户语法写不出；缺省/7 不注入）；8051 预扫描置位后**只在地址阶段**发 `11110xx0`（`i2c_10bit_first` = `0xF0|(A9:A8)<<1|R/W`）+ 低 8 位（`i2c_10bit_low`），读方向 low 后**重复起始 MSCMD=0001** 再发 `0xF1|hi`；数据阶段/ACK 检查/SI 轮询复用现有 7 位代码（`i2c_emit_tx_loop`/`i2c_emit_rx_loop`/`i2c_send_byte_check_ack`）；MIR 另加校验"**没有 `addr_bits=10` 却传 u16 地址 ⇒ E8002**"（仅 I2c 族，防其它后端静默截断）。**C 后端实跑 e2e** `c_backend_i2c_10bit_is_named` ⇒ 构建失败含 **E8002 + `i2c10`/`10 位`**、**不生成任何 undefined symbol**；AVR/Xtensa 同路径点名（真构建 e2e 未做）。
**Exec8051 真跑**：模型扩展 `I2cSlave.addr10` + 10 位状态机（phase 10=首字节 `11110xxR`、11=低字节；SR 后 `low_ok` 保持）+ `i2c_sent` 记录主机发出全部字节 + `set_i2c_slave10(addr10, nack)`；crate `i2c_10bit_address_phase_runs`（地址 **0x2A5**、A9:A8=10）断言完整 sent 序列 **`[F4,A5, F4,A5,11,22, F4,A5,F5, F4,A5,11,22,F5]`**（probe10/write10/read10 的 **SR+F5**/write_read10 的 SR+F5）、`probe10` ACK=1、各事务 tag=0、read/write_read 读回 `0x12/0x34` 与 `0x56/0x78`、从机收到 `[11,22,11,22]`；**7 位回归**全过。
**证据**：`zl-cgen-8051` **146 passed**、`mcs51_build` **61 passed**（+2 e2e：`mcs51_i2c_10bit_address_builds`——真源码 `I2c.Master(speed=Fast, addr_bits=10)` + `probe(0x2A5u16)` ⇒ HEX↔bin 逐字节 + 立即数 **`74 F4`（首字节）/`74 A5`（低 8 位）**断言；C 点名）；**反空转**：10 位首字节常数 `0xF0 → 0xE0` ⇒ crate 测试**立即红**（`probe10` ACK 失败），恢复后 146 passed。
**产物不变 + 新 SHA**：7 位 I²C 夹具 `mcs51-i2c-probe` = **`a81e2a6273068ff17b90afdebbfe637de31b021f1b503269a62ebcf3da3d14f3`**、`mcs51-i2c-write-read` = **`7820688f94af6f4bdabf496b33789e1373d5adf21b7958894c5b26bc5e144d1e`**（与 task-105 记录一致）；**新 10 位夹具 SHA** = **`ce647d192a46b0957885546a7b2f93dfce2adddefea02bbad962131e50e41b19`**。
**额外必要的跨域修复（登记）**：spec `accepts` 放宽后暴露 C 后端"`accepts` 含整数 ⇒ 十进制 ASCII（`zl_uart_write`）"分支**未限定 Uart 族** ⇒ `I2c.write` 被生成成 `zl_uart_write(...)`、`examples/ssd1306-hello` 编译失败（check-packages 抓到）；已加 **`family == Some("Uart")`** 最小守卫（Uart 行为不变），ssd1306 恢复、check-packages 绿。
**未做 ✗**：多主机/仲裁检测/多主调度/时钟拉伸超时（硬件不支持 p.735）、AVR/Xtensa 的 10 位地址、SMBus/PEC 等扩展、真板；**Exec8051 未建模真实总线时序/仲裁** ⇒ 只按命令序列/寄存器值断言、不能验证时序与多主竞争。

### 128.2 AVR 定长数组形参（task-179）

**约定依据（无出处不写）**：**AVR273 §2.1 原文只规定参数寄存器槽 r25→r18、每个参数占偶数个寄存器、超出走栈、返回值用 r25→r18（Table 2-1 字节序）——没有结构体/联合/数组参数条目**（task-175 已实证）⇒ 沿用**内部约定**（明确标注、**不承诺与 avr-gcc/C 互操作**）：**数组值 = SRAM 地址**（16 位地址放 `r24:r25`，一对寄存器）；**数组形参 = 调用方按值拷贝到外部 SRAM 缓冲（RAMEND−64 向下，与记录共用外部区、与被调方低地址形参槽隔开）+ 传缓冲地址**；**长度由类型常量 N 决定**（不需要隐式长度参数）；**被调方索引** = 地址 + 下标（u8 元素步长 1）：常量下标编译期查越界后 `LD Z`；运行期下标先**越界检查**（`CPI idx,len` + 条件分支；越界 → `RJMP .` 自旋 trap，与既有 `as` 窄化检查同一近似）再 `ADD ZL,idx`（u16 下标再 `ADC ZH,hi`）+ `LD Z`。
**实现**：后端此前**完全没有数组下标 lowering、数组形参 E8002** ⇒ 新增 `Ty::Array` 形参（`param_reg_bytes=[low,low+1]`、`stack_arg_bytes=2`）、`Expr::ArrayLit`（临时槽逐元素写字节 → LDI 地址对）、`Expr::Index`（常量/运行期下标如上）、**state 数组字段内联**（eval 时 LDI 地址）、**局部 `let xs: u8[N] = [...]`** 内联分配 + 按值拷贝初值、形参槽=2 字节指针 + 序言 `STS r24/r25`、`emit_user_call` 数组实参走"外部缓冲按值拷贝 + LDI 地址对"、栈参数压 2 字节地址、嵌套调用实参含数组 ⇒ E8002。**实跑抓到并修 bug**：`ptr_slots`（哪些局部/形参槽是指针）**原先未按函数保存/恢复** ⇒ 被调函数 `xs` 数组形参名泄漏到 main 的同名局部数组、把内联字节当地址读（外部缓冲全 0）⇒ 改为**每函数 save/restore `ptr_slots`**（与 `slots`/`next_slot` 同口径）。
**证据**：`zl-cgen-avr` **159 passed**（+2：`array_param_and_index_abi_shape`——调用点 `LDI r24/r25` 地址对、被调方序言 `STS r24/r25`、常量下标 `LD r24,Z`、运行期下标 `CPI idx,3`+`BRBS` 跳过 trap+`ADD ZL,idx`+`LD r24,Z`；`large_or_return_array_is_point_named`——40 字节形参、数组返回值 ⇒ E8002 点名）+ semantics **109 passed**（+4 spec 级真跑：`semantics_array_literal_param_sum`——`sum([1,2,3]) = 6`；`semantics_array_state_variable_param`——`state.a: u8[3] = [1,2,3]`；`sum(state.a) = 6`；`semantics_array_local_variable_param`——`let xs: u8[3] = [4,5,6]`；`sum(xs) = 15`；`semantics_array_dynamic_index`——`at([10,20,30],1) = 20`）+ `avr_build` **49 passed**（+2 e2e：真源码（state 数组 + 字面量实参 + 运行期下标）**CLI 真构建** HEX，断言 `LD r24,Z`（0x8000 族）、`LDI r24/r25` 地址对、`CPI` 越界检查、`ADD ZL,idx`；`avr_large_array_param_rejected`——`u8[40]` 形参构建失败 E8002 + "最大"）+ **反空转**：常量下标元素步长 +1 ⇒ `semantics_array_literal_param_sum` **FAILED**（`left: 5` vs `right: 6`），还原全绿。**u8/u16/u32/u64/f32/记录产物逐字节不变**（数组分支只在 `Ty::Array` 触发；`zl-avr-sim` 零改动、93 条全过）。
**未做 ✗**：**数组返回**（未做 ⇒ E8002）、**指针形参**、变长数组（VLA/切片）、`u16` 等其它元素宽度、**>32 字节大数组**、**数组元素写 `xs[i] = …`**（`Target::Index`/指针写路径未接 ⇒ E8002，本任务只做下标读）、嵌套调用实参含数组（E8002）、递归/可重入、ISR（`every`/`interrupt` 体）内调用带值形参/返回值函数、外部缓冲无栈溢出/深调用检测、运行期下标越界用 `RJMP .` 自旋 trap 近似、真板 ✗（数组 ABI 是内部约定）。

### 128.3 Xtensa/ESP32-S3 CPU 时钟事实守卫（task-180，L1 子集，Lead 亲自实施）

**背景**：task-160 已把 `every`/`after` 的 cpu_hz 换算打通（`cycles_per_ms = cpu_hz/1000` 必须整除，否则 E8002），但**时钟配置本身未做**——本后端不写 `SYSTEM_SOC_CLK_SEL`/PLL/`SYSTEM_CPUPERIOD_SEL`，换算**完全依赖芯片包 `cpu_hz` 事实**；若引导链改频而事实不同步，周期按比例错。
**事实（TRM v1.8 实抽）**：**p.530 §7.2.4.1 原文**："By default, the CPU clock is sourced from XTAL_CLK with a divider of 2, i.e., **the CPU clock is 20 MHz**"；同页 "can be **as high as 240 MHz** when CPUx works in high performance mode" ⇒ **240 MHz 是上限、不是默认值**；**p.529 §7.2**：XTAL_CLK = 40 MHz、PLL_CLK 320/480 MHz；**CCOUNT（SR 234）**自由运行 CPU 周期计数器（`SpecReg.tex:17`）⇒ 计数频率 = CPU_CLK。芯片包：`cpu_hz = 20000000`（TRM p.530 复位默认）、`max_sysclk_hz = 240000000`（上限）。
**新增守卫测试 `crates/zl/tests/xtensa_clock_facts.rs`（2 passed）**：① `chip_package_cpu_clock_facts_are_the_verified_defaults`——断言芯片包事实 = **20 MHz**（**不是 240MHz 上限**）、`max = 240 MHz`、`cpu_hz <= max`、`cpu_hz % 1000 == 0`（task-160 的整除规则）；② `every_cycles_follow_the_chip_cpu_hz_fact`——把芯片包**副本**的 `cpu_hz` 改成 **40 MHz**，同一份 `every 10ms` 程序真构建后字面池从 `200_000` 变 **`400_000`** 且**不再出现 `200_000`**（证明**事实驱动下译、不是硬编码 20MHz**）；构建日志含 `cpu_hz = 40000000 Hz`。
**L2 未做 ✗**：写 `SYSTEM_SOC_CLK_SEL`/`SYSTEM_PLL_FREQ_SEL`/`SYSTEM_CPUPERIOD_SEL` 把 CPU 配到目标频率——需要先从 TRM 第 7 章/寄存器章实抽这些寄存器的**地址/位域/页号**，本任务未取证到 ⇒ **启动垫片不写任何时钟寄存器（宁可不做，也不写 magic 值）**；PLL 动态调频/DFS/多核也未做。**真板未验证 ✗**（无 S3 板/QEMU）。

### 128.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-syntax 27 ｜ zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 62 ｜ zl-cgen-8051 146 ｜ zl-cgen-avr 159 + semantics 109 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 241 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 49 ｜ mcs51_build 61 ｜ xtensa_clock_facts 2 ｜ can_last_error 3 ｜ can_event 4 ｜ fake_can 10 ｜ cross_package_event 4 ｜ adc_dual_stm32 4 ｜ xtensa_build 39 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ hal/adc 40
check-packages **145/66** ✓ ｜ check-assertions **2624 条 / 132 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 37 配置 / 110 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 128.5 仍未做 / 未验证 ✗

- 8051：I²C 多主机/仲裁/时钟拉伸（硬件不支持）、AVR/Xtensa 10 位地址、SMBus/PEC；ADC PWM 触发/中断/DMA/后台/多通道扫描/`read_mv()` 连续；CCxIF 时序/中心 OC 中断；PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；`baud` 变参/`rx_errors`；UART2-4；ISR 重入；
- AVR：数组返回/指针形参/变长数组/其它元素宽度/>32B/元素写/嵌套实参；记录字段写/嵌套记录/>32B；u64 乘除移位比较；f32 算术/打印；变参、递归、ISR 内调用、栈溢出检测；COMPA/B、USART/ADC/SPI/TWI/WDT 向量、可配周期、嵌套/抢占、PCINT 同组多引脚；C 真机档 Exti 极性；
- Xtensa：**时钟寄存器实际配置（L2）**、CCOUNT 回绕补偿、CCOMPARE/抢占、`CAP_SYNC_SW` 自由运行语义、句柄形参跨模块；
- 语言层/事件：AVR/8051/Xtensa 跨包事件；`pub pin` 事件；`on irq` 定稿；8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 129 批次·四十九（**不需要真板**）：**8051 UART2 实例** ＋ **AVR 数组元素写** ✅（2026-11-10）

### 129.1 8051 UART2 实例（task-182）

**手册实抽（STC8H §16/§3，印刷页 = PDF−22）**：STC8H8K64U 有 **4 个串口（U1~U4）**，串口 2/3/4 只有模式 0/1（§16 开头 **p.549**）；**`S2CON = 9AH`** 位定义 **B7 S2SM0 / B6 保留 / B5 S2SM2 / B4 S2REN / B3 S2TB8 / B2 S2RB8 / B1 S2TI / B0 S2RI**（复位 `0100_0000`；S2TI/S2RI **需软件清 0**）——§16.2 表 **p.550** + §16.4.1 **p.559**；**`S2BUF = 9BH`** 收发**双缓冲**（写触发发送、读得接收）——p.550/p.559；**波特率用 Timer2（本手册 UART2 无 `S2REL`）**：`AUXR=8EH`（**B4 T2R / B3 T2_C/T / B2 T2x12**）、`T2H=0D6H`/`T2L=0D7H` 16 位重装；官方例 `BRT = 65536 − (FOSC/115200+2)/4`、`AUXR=0x14`（T2R|T2x12=1T）、例注释 `65536 − 11059200/115200/4 = 0FFE8H` ——§16.8.4 **p.580-583**；AUXR 位表 p.550 ⇒ **`baud = SYSclk/(4×(65536−reload))`（推导，证据 B；要求整除、否则 E8002）**；**引脚切换 `P_SW2`（BAH）B0 = S2_S**：0 ⇒ RxD2=P1.0/TxD2=P1.1、1 ⇒ P4.6/P4.7 ——§3.1.2 **p.95-96**、§16.1 **p.549-550**；**UART3/4 事实（本批未做 ✗）**：`S3CON=ACH`/`S3BUF=ADH`、`S4CON=84H`/`S4BUF=85H`、`P_SW2` 的 S3_S/S4_S 位——**p.550 / p.383 / p.96**。
**spec diff：仅 doc 面**（`spec/stdlib.json` **零改动**：种类 23/配置 37/方法 110 不变；多 UART 实例**按引脚区分**——`Uart` 单 kind，TxD 引脚落在 UART2 脚组 ⇒ 用 UART2 寄存器，因此 HIR/spec 无需新路径）；`spec/stdlib.md` 加 UART2 段（绑定 `on chip.p1_1`（S2_S=0）/`chip.p4_7`（S2_S=1）、Timer2 公式/证据 B/整除否则 E8002、单实例限制、未做项、真板 ✗）；芯片包 facts：`chip.toml` 给 **p1_0/p1_1/p4_6/p4_7 加 `Uart` cap**、`SOURCE` 新增 **§13 UART2** 事实表。
**实现**：IR 新增 `Uart2Init{txd,rxd,s2_sel,reload}`、`Uart2Read{flag,data}`（带页号文档）；写路径复用既有 `ConsoleWrite*{uart:2}`；`lower`：`uart_number` 引脚组映射（P3.0/P3.1⇒UART1；P1.0/P1.1 与 P4.6/P4.7⇒UART2）、`uart2_pins` 得 `(TxD2,RxD2,S2_S)`、`prepare_uart2_init` 在 main 开头生成初始化（**只支持单 UART 实例**：UART1+UART2 混合/多串口 E8002；`reload = 65536 − SYSclk/(4×baud)`，**不整除/范围 1..=65536/时钟缺失 ⇒ E8002**）、`Uart.read()` 语句/值位置在 UART2 时下译成 `Uart2Read`、`write` 允许 UART2（须有 baud）、`take_line`/`rx_len` 等行缓冲继续点名"只接 UART1"；`emit`：`emit_uart2_init`——`P_SW2.S2_S` 清/置（`ANL 0BAH,#0FEH`/`ORL 0BAH,#01H`）、TxD2 推挽 + RxD2 准双向、`S2CON=10H`（S2SM0=0 模式 0 8 位 + S2REN=1）、Timer2 顺序（T2R=0 → T2_C/T=0 → T2x12=1 → `T2H/T2L` → T2R=1）、AUXR=0x14 效果；`emit_uart2_read`——`MOV A,S2CON` + `JNB ACC.0`（S2CON 不可位寻址）→ 读 `S2BUF` → `ANL S2CON,#0FEH` 清 S2RI → flag；Exec8051 新增 `output2`/`ti2`/`ri2`/`rx2_queue`/`inject_rx2`：`MOV S2BUF,A` 记发送并置 S2TI（**不覆盖接收缓冲**，双缓冲语义）、`ANL S2CON` 清 S2RI/S2TI 建模（清 RI 后队列有字节立即再装载，与 UART1 同语义）、写 `S2CON` 使能 S2REN 后装载初始化前注入的字节。
**证据**：`zl-cgen-8051` **147 passed**（Exec8051 真跑 `uart2_init_write_read_runs`：`S2CON=10H`、`T2H=FFH`、`T2L=D0H`（24MHz/baud=125k ⇒ 48）、AUXR T2x12/T2R、写 "hi" ⇒ `output2()==b"hi"`、注入 0x41 ⇒ flag=1/data=0x41、读完 **S2CON 结束态=0x10**（S2RI/S2TI 已清、S2REN 保留）、无注入 ⇒ flag=0（非阻塞 Empty））+ `mcs51_build` **63 passed**（+2 e2e：① `mcs51_uart2_builds`——真源码 `periph u2: Uart(baud = 240_000) on chip.p1_1` + `u2.write("hi")` + `match u2.read()`；HEX↔bin 逐字节 + 断言 `75 9A 10`（S2CON）、`75 D6 FF`/`75 D7 E7`（reload=65536−25=0xFFE7）、`43 8E 04`/`43 8E 10`（AUXR）、`F5 9B`（写 S2BUF）、`E5 9A`+`30 E0`（读/轮询）、`53 9A FE`（清 S2RI）；② `mcs51_uart2_named_limits`——24MHz/115200 **不整除 ⇒ E8002 点名**、UART1+UART2 同时声明 ⇒ E8002 **"单 UART 实例"**点名）；**反空转**：清 S2RI 掩码 `0xFE→0xFF`（清不掉 RI）⇒ crate 测试**立即红**（S2CON 结束态断言失败），恢复后 147 passed。
**产物不变 + 新 SHA**：**既有 UART1 路径未改**（`uart_number(P3.0/P3.1)` 仍=1、`emit_uart1_init`/`uart1_baud` 未动、`prepare_uart2_init` 对非 UART2 外设直接 return），`mcs51_build` **63/63 全绿**（含 UART1 console/u32 十进制/行缓冲）；**新 UART2 夹具** `mcs51-release-mcs51-uart2-main/app.bin` = **`7e60012bf794839895d5b0d9275e90496b270eb04e873288e8f56cc7ad67db2c`**；仓库未给 UART1 夹具记录过基准 SHA（本任务未改其发射路径），I²C/PWM/ADC/union 夹具未被触碰（同一完整 e2e 全绿）。
**未做 ✗**：**UART3/4**（手册存在 `S3CON=ACH`/`S4CON=84H` 等，本批只做 UART2）、**中断式收发**（IE2/ES2/向量）、**DMA/多实例混合/多串口同时用**（单实例限制已 E8002）、UART2 模式 1（9 位数据）、`take_line`/`rx_len`/`flush` 等行缓冲类 UART2 方法、UART2 运行期 `baud()`、其它后端 UART2 引脚实例（C/AVR/Xtensa 未实现、未做 e2e 点名）、Exec8051 **不建模真实串口时序/引脚电平**（只按寄存器值/字节序列/标志语义）、真板 ✗。

### 129.2 AVR 数组元素写 `xs[i] = v`（task-183）

**重要前端边界（必须先说）**：**HIR 把数组形参定义为只读**——`crates/zl-hir/src/lib.rs:2704` 明确报"写数组形参 `xs`（数组形参是**只读**的：能读、不能写；要写请等受限 `inout`）" ⇒ 任务描述里的 `fn fill(xs: u8[3]) { xs[i]=… }` / `fn set(xs,i,v)` **在源码层（前端）就被拒绝**，与本后端能力无关；要开放需要语言层 `inout`/可变数组参数（**写域外，未做 ✗**）。本任务交付边界因此是：**源码级可验证** = `state.a[i] = v`、**局部数组** `ys[i] = v`（常量/运行期下标）；**数组形参写路径** 后端 `Target::Index` 已实现（MIR 级单测覆盖），源码级不可达，并在 e2e 里加"数组形参写被 HIR 只读拒绝"的边界测试（防止以后误以为能写）。
**实现**：新增 `Cg::emit_slot_index_addr(name, is_state, index, len)`（写路径专用基址版）——基址三选一：**state 数组**（内联地址 `LDI r24/r25`）、**局部数组**（内联地址，`is_state=false` 且不在 `ptr_slots`）、**数组形参**（指针槽 `LDS r24/r25` 地址对）；常量下标编译期查越界（E8002）→ 地址+偏移；运行期下标 → `CPI idx,len` 越界检查（越界 `RJMP .` 自旋 trap，与读路径同一近似）+ `ADD ZL,idx`（u16 下标再 `ADC ZH,hi`）；`Stmt::Assign` 新增 `AssignTarget::Index` 分支：**先求值 value 到临时槽**（算地址会踩 ACC/OP）→ 算地址（Z）→ `LDS OP,temp` → `ST Z`；`elem` 非 u8 / `len` 与 arrays 表不一致 ⇒ E8002 点名（不猜）；支持 u8 元素单层下标 `xs[i] = 常量/变量`。
**证据**：`zl-cgen-avr` **160 passed**（+1：`array_element_write_uses_st_z_for_all_bases`——state `a[1]=5` ⇒ `ST Z` + `LDI r24:r25` 基址；局部 `ys[0]=7` ⇒ `ST Z`；数组形参 `xs[i]=v`（MIR 级）⇒ 运行期 `CPI idx,3` 越界 + `BRBS` 跳过 trap + `ADD ZL,idx` + `ST Z`）+ semantics **113 passed**（+4 真跑：`semantics_local_array_constant_write`——`let xs:u8[3]=[0,0,0]; xs[0]=7; xs[1]=8; xs[2]=9` ⇒ 和 **24**（因 HIR 只读数组形参，用局部数组验证，报告已点名）；`semantics_state_array_element_write`——`state.a[1]=5` 读回 5；`semantics_array_dynamic_write`——`let i:u8=1; ys[i]=42` 读回 42；`semantics_local_array_element_write`——`ys[2]=9` 读回 9）+ `avr_build` **51 passed**（+2 e2e：`avr_array_element_write_build`——真源码（state 数组写 + 局部数组常量/运行期写）CLI 构建 HEX 断言 `ST Z`（0x8200 族）/`CPI`（0x3000 族）/`ADD ZL,idx`；`avr_array_param_write_rejected_by_hir_readonly`——`fn fill(xs:u8[3]){xs[0]=7}` 构建失败且信息说清"数组形参只读"）+ **反空转**：写路径常量下标元素步长 +1 ⇒ `semantics_local_array_constant_write` **FAILED**（`left: 15` vs `right: 24`），还原全绿。**既有 u8/u16/u32/u64/f32/记录/数组读产物逐字节不变**（新分支只在 `Target::Index` 触发；`zl-avr-sim` 零改动、93 条全过）。
**未做 ✗**：u16 等其它元素宽度、多维数组、数组整体赋值/数组返回、指针形参、嵌套调用实参、递归/可重入、ISR 内调用带值形参函数、栈溢出检测、**源码级写数组形参（HIR 只读策略，前端拒绝）**、写的是 u8 单字节（u16 等窄化检查未接）、真板 ✗（数组 ABI 是内部约定，AVR273 §2.1 未规定聚合，不承诺 avr-gcc/C 互操作）。

### 129.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-syntax 27 ｜ zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 62 ｜ zl-cgen-8051 147 ｜ zl-cgen-avr 160 + semantics 113 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 241 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 51 ｜ mcs51_build 63 ｜ xtensa_clock_facts 2 ｜ can_last_error 3 ｜ can_event 4 ｜ fake_can 10 ｜ cross_package_event 4 ｜ adc_dual_stm32 4 ｜ xtensa_build 39 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ hal/adc 40
check-packages **145/66** ✓ ｜ check-assertions **2644 条 / 132 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 37 配置 / 110 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 129.4 仍未做 / 未验证 ✗

- 8051：UART3/4、中断式收发/DMA/多实例混合/多串口同时用、UART2 模式 1、行缓冲类 UART2 方法、UART2 运行期 `baud()`；I²C 多主机（硬件不支持，已点名）；ADC PWM 触发/中断/DMA/后台/多通道扫描/`read_mv()` 连续；CCxIF 时序/中心 OC 中断；PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；`baud` 变参/`rx_errors`；ISR 重入；
- AVR：源码级写数组形参（HIR 只读，需语言层 `inout`）、数组返回、指针形参、变长数组/其它元素宽度/>32B、记录字段写/嵌套记录、u64 乘除移位比较、f32 算术、变参、递归、ISR 内调用、栈溢出检测、COMPA/B、USART/ADC/SPI/TWI/WDT 向量、可配周期、嵌套/抢占、PCINT 同组多引脚；C 真机档 Exti 极性；
- Xtensa：时钟寄存器实际配置（L2）、CCOUNT 回绕补偿、CCOMPARE/抢占、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 语言层/事件：数组形参可写（`inout`）设计、AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/UART2 波特率与时序/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 130 批次·五十（**不需要真板**）：**8051 UART3/4 实例** ＋ **AVR 定长数组返回（后端 ABI）** ✅（2026-11-10）

### 130.1 8051 UART3/4 实例（task-185）

**手册实抽（STC8H §16/§3，印刷页 = PDF−22）**：**`S3CON=ACH`** 位定义 **B7 S3SM0 / B6 S3ST3 / B5 S3SM2 / B4 S3REN / B3 S3TB8 / B2 S3RB8 / B1 S3TI / B0 S3RI**（复位 `0000_0000`）、**`S3BUF=ADH`**；**`S4CON=84H`**（B7 S4SM0 / B6 S4ST4 / B5 S4SM2 / B4 S4REN / B3 S4TB8 / B2 S4RB8 / B1 S4TI / B0 S4RI，复位 0）、**`S4BUF=85H`**——§16.2 表 **p.550**、通用 SFR 表 **p.383**；**波特率来源两种方案都实抽**：**UART3 可用 Timer2**（官方例 `S3CON=10H`、`T2L/T2H=BRT`、`AUXR=14H`——§16.8.5 **p.584-586**）**或专用 Timer3**（例 `S3CON=50H`、`T3L/T3H`、`T4T3M=0AH`——§16.8.6 **p.587-590**）；**UART4 可用 Timer2**（例 `S4CON=10H`——§16.8.7 **p.591-595**）**或专用 Timer4**（例 `S4CON=50H`、`T4L/T4H`、`T4T3M=0A0H`——§16.8.8 **p.595-598**）；定时器寄存器：`T4T3M=0D1H`、`T3H/T3L=0D4H/0D5H`、`T4H/T4L=0D2H/0D3H`——**p.589/p.597**。**本批选共享 Timer2 方案**（`baud=SYSclk/(4×(65536−reload))`，推导**证据 B**）；**专用 Timer3/4 方案未做 ✗**（事实已列）。**引脚**：`P_SW2` **S3_S=B1**（0 ⇒ RxD3=P0.0/TxD3=P0.1；1 ⇒ P5.0/P5.1）、**S4_S=B2**（0 ⇒ RxD4=P0.2/TxD4=P0.3；1 ⇒ P5.2/P5.3）——§3.1.2 **p.95-96**、§16.1 **p.549-550**；串口 2/3/4 只有模式 0/1（p.549）。**中断事实（未做 ✗）**：UART3 向量 **17=0x008B**、UART4 向量 **18=0x0093**；`IE2=AFH` 的 **ES3=B3**（例 `IE2=08H`）、**ES4=B4**（例 `IE2=10H`）——§16.8.5/16.8.7 例 p.584-599。
**spec diff：仅 doc 面**（`spec/stdlib.json` **零改动**：23 种类/37 配置/110 方法不变；UART3/4 仍按**引脚区分实例**）；`spec/stdlib.md` 新增 UART3/4 段；芯片包 `chip.toml` 给 **p0_0/p0_1/p0_2/p0_3/p5_0/p5_1/p5_2/p5_3 加 `Uart` cap**、`SOURCE` 新增 **§14 UART3/UART4** 事实表（寄存器位/页号、两种波特率来源、引脚、IE2 中断事实、实现口径/未做项/真板 ✗）。
**设计（单实例限制扩展）**：**放宽为"每个 UART 实例最多一个、不同实例可共存"**——同一实例声明两次（两个句柄都落同一脚组）⇒ **E8002**；UART1 用 Timer1 与 UART2/3/4 互不冲突；**UART2/3/4 共享 Timer2 ⇒ 同程序里它们的 `baud` 必须一致**，否则 E8002 点名"共享 Timer2/重装值不同"；不整除仍 E8002（不四舍五入）。**行为变更登记**：task-182 的"UART1+UART2 混合 E8002"已按新口径放宽；旧 e2e 用例更新为"同一实例重复声明 ⇒ E8002"，UART2 程序产物 SHA **未变**。
**实现**：IR 新增 `Uart34Init{uart:3|4,txd,rxd,s_sel,reload}`、`Uart34Read{uart,flag,data}`（含全部页号文档；`ConsoleWrite*` 的 `uart` 字段扩到 3/4）；`emit_uart34_init`（`P_SW2` 清/置 S3_S(B1)/S4_S(B2)、TxD 推挽/RxD 准双向、`SxCON=10H`（模式 0 8 位+SxREN）、共享 Timer2 重装顺序）、`emit_uart34_read`（`MOV A,SxCON`+`JNB ACC.0` → 读 `SxBUF` → `ANL SxCON,#0FEH` 清 SxRI）；写路径 `emit_uart_byte_from_a`/`emit_wait_loop` 扩到 3/4（`uart>=2` 先 `MOV A,SxCON` 再 `JNB ACC.1`，`ANL SxCON,#0FDH` 清 SxTI；**UART2 分支保持原有字节序列**）；`lower`：`uart_number` 扩展 UART3 脚组（P0.0/P0.1、P5.0/P5.1）与 UART4（P0.2/P0.3、P5.2/P5.3）、`uart34_pins`、`prepare_uart2_init` → **`prepare_uart_instances`**（每实例唯一、`uart_shared_reload` 计算+不整除/范围 E8002、共享 Timer2 波特率一致性 E8002、按实例号排序生成 `Uart2Init`/`Uart34Init`）；Exec8051 新增 `output34[2]`/`ti34[2]`/`ri34[2]`/`rx34_queue[2]`/`inject_rx34`/`output3()/output4()`；`S3CON/S3BUF/S4CON/S4BUF` 写=记录+置 SxTI（**不覆盖接收双缓冲**）、`ANL SxCON` 清 SxRI/SxTI 且清 RI 后队列再装载、初始化写 `SxCON` 使能 REN 后装载预注入字节。
**证据**：`zl-cgen-8051` **148 passed**（Exec8051 真跑 `uart34_init_write_read_runs`：`S3CON=10H`/`S4CON=10H`、`P_SW2` 清 S3_S/S4_S、`T2H=FFH`/`T2L=D0H`（24MHz/125k）、写 "a"/"b" ⇒ `output3/output4`、注入 0x41/0x42 ⇒ 读到并清标志、**结束态 `S3CON/S4CON=0x10`**、`AUXR=0x14`、空读两 flag=0）+ `mcs51_build` **65 passed**（+2 e2e：① `mcs51_uart34_builds`——真源码 `u3: Uart(baud=240_000) on chip.p0_1` + `u4: ... chip.p0_3` **共存**：HEX↔bin 逐字节 + 断言 `75 AC 10`（S3CON）、`75 84 10`（S4CON）、`75 D6 FF`/`75 D7 E7`（共享 Timer2 reload 0xFFE7）、`53 BA FD`/`53 BA FB`（清 S3_S/S4_S）、`F5 AD`/`F5 85`（写 S3BUF/S4BUF）、`E5 AC`/`E5 84`（读 CON）、`53 AC FE`/`53 84 FE`（清 SxRI）；② `mcs51_uart34_shared_timer2_conflict_is_named`——baud 不同（240k vs 125k）⇒ E8002 **"共享 Timer2"**、同一实例重复声明 ⇒ E8002 **"每个 UART 实例最多一个"**；task-182 的 multi-uart 用例同步更新；**反空转**：清 SxRI 掩码 `0xFE→0xFF` ⇒ crate 测试立即红（结束态断言），恢复后 148 passed。
**产物不变 + 新 SHA**：**UART2 夹具 SHA 完全不变**——`mcs51-release-mcs51-uart2-main/app.bin` = **`7e60012bf794839895d5b0d9275e90496b270eb04e873288e8f56cc7ad67db2c`**（与 task-182 记录一致）；UART1 e2e（console/打印/行缓冲）全部通过（`mcs51_build` **65/65**）；UART2 初始化/读写发射路径未重排（新增仅 3/4 分支与多实例预扫描；单 UART2 程序语句顺序/字节不变）；**新 UART3/4 夹具** `mcs51-release-mcs51-uart34-main/app.bin` = **`8905159947ccdbe418dc28c3b6a51251c09a6df8b1b5edf75c3b942ba0515bc2`**。
**未做 ✗**：**中断式收发**（IE2 ES3/ES4、向量 17/18）、**DMA**、**UART3 专用 Timer3 / UART4 专用 Timer4**（`T4T3M`/`T3H/T3L`/`T4H/T4L` 事实已记录、未实现）、模式 1（9 位）、同一实例多句柄；**多实例共享资源冲突只做编译期点名**（UART2/3/4 共享 Timer2 ⇒ 波特率必须一致，已 E8002；运行期同时收发/中断嵌套时序冲突未建模）、其它后端（C/AVR/Xtensa）UART3/4 未实现、Exec8051 不建模真实串口时序/引脚电平、真板 ✗。

### 130.2 AVR 定长数组返回（task-186，后端 ABI）

**重要前端边界（先说）**：**MIR 前端目前拒绝"数组作返回值"**——`crates/zl-mir/src/lib.rs:1202` 明确报 `"数组作返回值（还没有数组返回的 ABI）"` ⇒ **spec 级源码路径不可达**（写域外，本任务不改 `zl-mir`）。因此交付边界：**后端 ABI 已实现并验证**（`FnSig` 允许 `Ty::Array` 返回、分配隐藏返回缓冲指针参数、序言存指针、`return <数组>` 逐字节拷进调用方缓冲、调用点结果 = 缓冲地址、`let xs = f()` / `state.a = f()` / **直接作数组实参**都按值立即拷贝）；**验证方式** = crate 单测（机器码）+ **MIR 直接构造 Program 的 `zl-avr-sim` 真跑**（不是 spec 源码）+ e2e 加"源码级数组返回被 MIR 拒绝"的边界锁定测试（将来 MIR 开放即可直接跑）。对比：task-183 的数组形参写是 **HIR 只读**拒绝；本任务是 **MIR 数组返回未开放**——两者都因写域限制不能改前端。
**设计（与记录返回同口径；AVR273 §2.1 未规定聚合 ⇒ 内部约定，不承诺 avr-gcc/C 互操作）**：数组返回 = **调用方**在外部缓冲（RAMEND−64 向下，与记录共用）分配 N 字节、**地址作隐藏返回参数**（最后一个隐藏参数、一对寄存器；按"按对分配"规则占满则走栈）；被调方序言存隐藏指针（`cur_hidden=(槽,N)`）；`return <数组值>`：eval 得源地址 → `copy_ptr_to_ptr` 逐字节 `LD Z+` 源 / `ST Z+` 目标（**目标 Z 前进用 r0**，task-175 踩字节 bug 的教训已固化在 helper）；调用点分配返回缓冲 + 装载地址到 r24:r25；`eval(Call,Array)` = 返回缓冲地址（与数组形参同表示）；消费者：`Stmt::Let` 数组（按值拷贝进局部内联数组）、`Stmt::Assign` 数组（新增分支：state/局部数组整体赋值按值拷贝——**删掉了旧的"数组整体赋值不支持"点名**，现在支持返回赋给 state）、数组实参（`sum(make())`：返回缓冲地址立即按值拷贝，生命周期安全）。范围：只支持定长 `u8[N]`（N 编译期常量、≤32 B）；**>32 B、u16 元素、数组形参可写（HIR 只读）、递归/ISR 内调用** 等仍 E8002 点名。注：任务建议"只允许立即消费，嵌套/条件/实参 E8002"，本实现**比要求更宽**（数组返回直接作数组实参也可——因为 ABI 返回缓冲由调用方持有、消费端立即按值拷贝，不存在悬垂指针）；数组值位置 `if` / 记录返回等仍按既有规则点名。
**证据**：`zl-cgen-avr` **161 passed**（+1：`array_return_uses_hidden_buffer_pointer`——调用点 `LDI r24/r25`（`make()` 无显式参数 ⇒ 隐藏参数在第一对）、`LD Z+`（源拷贝）、`ST Z+`（目标拷贝）三条机器码断言）+ semantics **116 passed**（+3 **MIR 直接构造 Program 的 sim 真跑**：`semantics_array_return_to_local_mir`——`let xs: u8[3] = make()`（make 返回 `[7,8,9]`）⇒ 和 **24**；`semantics_array_return_to_state_mir`——`state.a = make()` 后 `state.a[1]=8`、读回 8；`semantics_array_return_as_argument_mir`——`sum(make()) = 24`）+ `avr_build` **52 passed**（+1：`avr_array_return_rejected_by_mir`——源码 `fn make() -> u8[3]` 构建失败，信息含"数组作返回值/数组返回"，**锁定前端 MIR 边界**；后端能力由单测 + MIR 级真跑覆盖）+ **反空转**：把调用点返回缓冲地址低字节写错（+1）⇒ `semantics_array_return_to_local_mir` **FAILED**（`left: 17` vs `right: 24`），还原全绿。**既有 u8..u64/f32/记录/数组形参·元素写产物逐字节不变**（新逻辑只在 `Ty::Array` 返回/数组整体赋值处触发）。
**未做 ✗**：源码级数组返回（MIR 拒绝，写域外）、>32 B 数组返回、u16 元素、多维数组、数组表达式嵌套/条件、数组形参可写（HIR 只读）、指针形参、递归/可重入、ISR 内调用带值形参/返回数组函数、栈溢出检测；数组/记录外部缓冲共用 RAMEND−64 向下区域；运行期越界仍 `RJMP .` 自旋 trap 近似；真板 ✗（数组返回 ABI 是内部约定）。

### 130.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-syntax 27 ｜ zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 62 ｜ zl-cgen-8051 148 ｜ zl-cgen-avr 161 + semantics 116 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 241 ｜ zl-rt 10 ｜ zl-pkg 58
avr_build 52 ｜ mcs51_build 65 ｜ xtensa_clock_facts 2 ｜ can_last_error 3 ｜ can_event 4 ｜ fake_can 10 ｜ cross_package_event 4 ｜ adc_dual_stm32 4 ｜ xtensa_build 39 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ hal/adc 40
check-packages **145/66** ✓ ｜ check-assertions **2656 条 / 132 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 37 配置 / 110 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 130.4 仍未做 / 未验证 ✗

- 8051：UART3/4 中断式收发/DMA/专用 Timer3·4/模式 1、多实例运行期时序冲突；UART2/3/4 运行期 `baud()`、行缓冲类方法；I²C 多主机（硬件不支持）；ADC PWM 触发/中断/DMA/后台/多通道扫描/`read_mv()` 连续；CCxIF 时序/中心 OC 中断；PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；
- AVR：源码级数组返回（MIR 需开放）、数组形参可写（HIR 需 `inout`）、>32B/u16 元素/多维、指针形参、记录字段写/嵌套记录、u64 乘除移位比较、f32 算术、COMPA/B、其它外设向量、可配周期、嵌套/抢占、PCINT 同组多引脚、栈溢出检测；C 真机档 Exti 极性；
- Xtensa：时钟寄存器实际配置（L2）、CCOUNT 回绕补偿、CCOMPARE/抢占、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 语言层/事件：数组形参 `inout` 设计、MIR 数组返回开放、AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/UART2/3/4 波特率与时序/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI（含返回、元素写）/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 131 批次·五十一（**不需要真板**）：**8051 UART3/4 专用 Timer3/Timer4** ＋ **开放 MIR 数组返回** ✅（2026-11-10）

### 131.1 8051 UART3/4 专用 Timer3/Timer4 波特率（task-188）

> 交付说明：owner（chip-caps）在落地代码+测试后**上下文耗尽失败**（未 complete、未留报告）；Lead **独立复核**其改动（`spec`/`zl-mir`/`zl-cgen-8051`/`mcs51_build`）后确认功能完整、测试全绿，并在本台账记录。
**spec diff**：`Uart` config 新增 **`baud_timer: u32`**（**默认 2 = 共享 Timer2（既有程序产物逐字节不变）、3 = UART3 专用 Timer3、4 = UART4 专用 Timer4**；非法值/实例不匹配/同实例两种方案 ⇒ E8002）⇒ **config 37→38**、kinds 23/方法 110 不变；`gen-stdlib --check` 绿（**23/38/110/25**）、`gen-docs-site --check` 绿。
**手册实抽（STC8H §14/§16，印刷页 = PDF−22）**：**`T4T3M=0D1H`** 位定义 **B7 T4R / B6 T4_C/T / B5 T4x12 / B4 T4CLKO / B3 T3R / B2 T3_C/T / B1 T3x12 / B0 T3CLKO**（复位 `0000_0000`）——§14.2 **p.453**、§14.5.1 **p.465**；`T3H/T3L=0D4H/0D5H`、`T4H/T4L=0D2H/0D3H`；官方例 **UART3** `S3CON=50H`+`T3L/T3H`+`T4T3M=0AH`（§16.8.6 **p.587-590**）、**UART4** `S4CON=50H`+`T4L/T4H`+`T4T3M=0A0H`（§16.8.8 **p.595-598**）；**1T 公式 `baud=SYSclk/(4×(65536−reload))` 标注推导/证据 B**、**12T 未用并点名**、`T3CLKO/T4CLKO` 保持 0。
**实现**：MIR 读 `baud_timer`，**≠2 时在 `main` 开头注入内部标记 `uart_baud_timer（专用波特率定时器 = N）`**（用户语法写不出；=2/缺省**不注入** ⇒ 旧产物不变）；8051 生成 `SxCON=50H`+专用定时器重装+`T4T3M` 位序列；**实例/冲突规则**：`baud_timer=3` 只允许 UART3（UART2/4 ⇒ E8002）、`baud_timer=4` 只允许 UART4（其它 ⇒ E8002）、非法值/同 UART 两种方案 ⇒ E8002；**T3/T4 与 `every`（Timer0）无冲突**；C/AVR/Xtensa 走未知方法 ⇒ **E8002 点名、不生成 undefined symbol**（C 实跑 e2e 文案证据）。
**证据**：`zl-cgen-8051` **149 passed**（Exec8051 真跑 `uart34_dedicated_timers_run`：**`T4T3M=0xAA`（T3R|T3x12|T4R|T4x12）**、`T3H/T3L` 与 `T4H/T4L` 重装值、`S3CON/S4CON=50H`、写/注入读/结束态）+ `mcs51_build` **68 passed**（+2 e2e：① `mcs51_uart34_dedicated_timers_builds`——真源码 `u3: Uart(baud=240_000, baud_timer=3) on chip.p0_1` + `u4: ... baud_timer=4 ...` 真构建 HEX 断言 `T4T3M` 位序列/重装值/`S3CON=50H`；② `mcs51_uart34_dedicated_timer_named_limits`——UART3 配 4、UART2 配 3 等 ⇒ E8002）+ **反空转**（`T3x12`/`T4x12` 位或重装值写错 ⇒ 真跑/单测红）。
**产物不变**：UART2 夹具 SHA **`7e60012b…`**、UART3/4 共享 Timer2 夹具 SHA **`89051599…`** 均**不变**（缺省 `baud_timer=2` 不注入）。
**未做 ✗**：中断式收发（IE2 ES3/ES4、向量 17/18）、DMA、**12T 模式**、模式 1（9 位）、同一实例多句柄、多实例运行期时序冲突、其它后端 UART3/4、Exec8051 不建模真实串口时序/引脚电平、真板 ✗。

### 131.2 开放 MIR/HIR 定长数组返回（task-189）

**现状 → 实现**：**MIR 前端此前拒绝"数组作返回值"**（`crates/zl-mir/src/lib.rs:1202`）⇒ 源码不可达（task-186 只有后端 ABI）。本任务**删除该拒绝** ⇒ `fn f() -> u8[N]` **源码级可达**（HIR 本就没有拒绝）；同时**只对函数调用右值**放开 `state.a = make()`（`state.a = other_array` / `= 0` 仍 E8002「数组整体赋值（C 里数组不可赋值）」）。
**后端**：**AVR 已实现**（task-186 的隐藏返回缓冲指针 + 逐字节 `LD Z+`/`ST Z+` 拷贝、值语义"返回即拷贝"）；**C 后端新增显式 E8002**（"C 后端的函数 … 返回数组：C 没有数组返回值语义（需要 sret/包装结构体），本后端未实现；AVR 后端已支持"）——**不再生成不存在的 `zl_array` 坏 C**（此前会把错误拖到 C 编译器的 "unknown type name"）；**8051** 原有"函数返回数组"点名不变；**Xtensa** 原有泛化"复合返回类型"E8002 覆盖（文案为泛化复合类型、非数组返回专名，测试已注明）。
**spec 文档同步**：`spec/type-system.md §1.1` 新增"数组作返回值"状态行（语言层开放；AVR ✅；C/8051/Xtensa 后端 E8002 点名、不生成坏码；定长 `u8[N]`、N 编译期常量）；`spec/stdlib.md`（`Spi.Master.transfer` 说明）同步。
**证据**：**AVR spec 源码真跑**——semantics **118 passed**（`semantics_array_return_spec_source_local`：`fn make() -> u8[3] { [7,8,9] }`；`let xs: u8[3] = make(); sum(xs) = 24`；`semantics_array_return_spec_source_state`：`state.a = make(); state.a[1]=8` 读回 8）+ `avr_build` **52 passed**（旧"MIR 拒绝"边界测试**替换为** `avr_array_return_spec_source_build`：spec 源码 CLI 构建成功 + HEX 断言 `LDI r24/r25`/`LD Z+`/`ST Z+`）+ **其它后端 e2e 新文件 `crates/zl/tests/array_return_backends.rs` 3 passed**（C `--target thumbv7m-none-eabi` 真构建失败 + E8002 + "返回数组"/"C 后端"、**不含 `unknown type name`**；8051 `--target stc/mcs51` 失败 + E8002；Xtensa 失败 + E8002「返回类型 <复合类型>」并注释说明）+ **反空转**：AVR 隐藏缓冲拷贝**少 1 字节** ⇒ spec 源码真跑 **15≠24** 红；其它后端测试本身即"MIR 放行必须后端 E8002"的反空转证据。
**产物不变**：MIR/HIR 改动只影响此前报错的程序；C 后端只为数组返回函数新增诊断（此前不可达）；既有测试原样通过。
**未做 ✗**：**L2（HIR 数组形参可写 `inout`）未做**（HIR 仍只读 `zl-hir/src/lib.rs:2704`；需语言层设计 + spec diff + 各后端写路径，建议后续任务）；>32B/u16 元素/多维、数组值位置 `if`/条件、指针形参、递归/ISR 内调用、栈溢出检测、真板 ✗；AVR 数组返回限制（定长 `u8[N]`、N≤32B、RAMEND−64 缓冲、无栈溢出检测）不变。

### 131.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-syntax 27 ｜ zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 46 ｜ zl-cgen-8051 149 ｜ zl-cgen-avr 161 + semantics 118 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 241 ｜ zl-rt 10 ｜ zl-pkg 58
mcs51_build 68 ｜ avr_build 52 ｜ array_return_backends 3 ｜ xtensa_clock_facts 2 ｜ can_last_error 3 ｜ can_event 4 ｜ fake_can 10 ｜ cross_package_event 4 ｜ adc_dual_stm32 4 ｜ xtensa_build 39 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ hal/adc 40
check-packages **145/66** ✓ ｜ check-assertions **2683 条 / 133 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 38 配置 / 110 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 131.4 仍未做 / 未验证 ✗

- 8051：UART1~4 中断式收发（IE/IE2、向量）/DMA/12T/模式 1、多实例运行期时序冲突、行缓冲类 UART3/4 方法、运行期 `baud()`；I²C 多主机（硬件不支持）；ADC PWM 触发/中断/DMA/后台/多通道扫描/`read_mv()` 连续；CCxIF 时序/中心 OC 中断；PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；
- AVR：HIR 数组形参可写（`inout`）、>32B/u16 元素/多维数组、指针形参、记录字段写/嵌套记录、u64 乘除移位比较、f32 算术、COMPA/B、其它外设向量、可配周期、嵌套/抢占、PCINT 同组多引脚、栈溢出检测；C 真机档 Exti 极性；
- Xtensa：时钟寄存器实际配置（L2）、CCOUNT 回绕补偿、CCOMPARE/抢占、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 语言层/事件：数组形参 `inout`、AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/UART1~4 波特率与时序/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI（含返回、元素写）/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 132 批次·五十二（**不需要真板**）：**8051 PWM 实时触发 ADC** ＋ **语言层 `inout` 数组形参（AVR 引用语义）** ✅（2026-11-10/11）

### 132.1 8051 PWM 实时触发 ADC（ADC_EPWMT + PWMA CR2/MMSA=010；task-191）

**spec diff**：`AnalogIn/Adc` config 新增 **`trigger`**（**`None` 缺省 / `Pwm`**）⇒ **config 38→39**、kinds 23/方法 110 不变；`Pwm` 时 MIR 在 `main` 开头注入内部标记 **`adc_trigger（PWM 实时触发 ADC）`**（用户语法写不出；C/AVR/Xtensa 按未知方法 ⇒ **E8002**、不生成 undefined symbol）；`gen-stdlib --check` 绿（**23/39/110/25**）。
**取证链（STC8H §19/§22，印刷页 = PDF−22）**：**`ADC_CONTR = BCH`，B4 = ADC_EPWMT（PWM 实时触发 ADC）**，ADC 侧**没有额外触发源选择位**（只要 `POWER + CHS + EPWMT`）——§19.1.1 **p.678**；**`PWMA_CR2 = FEC1H`**：B7 TI1S / **B6:B4 MMSA[2:0]** / B2 COMSA / B0 CCPCA（PWMB_CR2=FEE1H 同构）——§22.7.5 **p.812**；`MMSA` 主模式表：000 复位（UG）/**001 CEN 作为 TRGO（原文"其用于启动 ADC"）**/**010 更新事件为 TRGO**/011 比较脉冲/100-111 比较 OC1~4REF——**p.813**；原文注「当需要使用 PWM 触发 ADC 转换时，需要先设置 ADC_CONTR 的 ADC_POWER、ADC_CHS 以及 ADC_EPWMT，当 PWM 产生 TRGO 内部信号时，系统会自动设置 ADC_START 来启动 AD 转换」——p.813；**「只有第一组 PWM（PWMA）的 TRGO 可用于触发启动 ADC」**——**p.814**；**官方范例 §22.8.18（周期更新触发，本实现采用）p.877-878**：`ADC_CONTR = POWER|EPWMT|通道` → 等 1ms → **`PWMA_CR2 = 0x20`**（MMSA=010）→ `PWMA_ARR=5000`、`PWMA_IER=0x01`、`PWMA_CR1=0x01`；另有 §22.8.17 p.876-877 的 CEN 触发例（`PWMA_CR2=0x10`，**未采用、已点名**）。**证据等级**：官方范例序列（证据 A：手册原文/例）+ 机制原文 p.813；无精确时序参数 ⇒ 报告/doc 按"范例序列 + 原文机制"标注。
**实现**：IR `AdcInitEpwmt`/`PwmaTriggerAdc`/`AdcReadEpwmt`；emit `ADC_CONTR = 0x90|CHS`（POWER|EPWMT，**不写 ADC_START**）+ 电源稳定等待 + `PWMA_CR2=0x20`；read 只等 FLAG→清→读 12 位结果（不续转）；lower 校验**单 ADC 实例 + 恰好一个 PWMA 单通道 `Pwm`**、**更新事件触发**、`read_mv`/`continuous` 与 `trigger` **互斥 ⇒ E8002**、PwmPair/多 PWM/无 PWM/多 ADC ⇒ E8002；**Pwm 只声明为触发源（从未 `set()`/`enable()`）时强制触发一次 PWM 初始化**（`pwm_setup`，保证 ARR/CR1(CEN)/EAXFR 配好——官方范例顺序先 CR1=0x01 再周期触发）；Exec8051 只建模**一次 TRGO**（写 `PWMA_CR2`（MMSA≠0）或置 `PWMA_CR1.CEN` 时若 `ADC_CONTR & 0x90 == 0x90` ⇒ 转换一次、置 FLAG、写 RES），**不建模真实 PWM 周期/重复触发/时序** ⇒ **真板未验证 ✗**。
**证据**：`zl-cgen-8051` **150 passed**（Exec8051 真跑 `adc_pwm_trigger_runs`：`ADC_CONTR = 0x91`（POWER|EPWMT|CH1）、`PWMA_CR2 = 0x20`、**不手写 ADC_START**（无 `75 BC C1`）、读到注入值 **0x345**、结束态 `ADC_CONTR=0x91`（FLAG 已清））+ `mcs51_build` **71 passed**（+3 e2e：① `mcs51_adc_pwm_trigger_builds`——真源码 `Adc(trigger = Pwm) on chip.p1_1` + `Pwm(hz=1_000) on chip.p1_0`：HEX 断言 `75 BC 91`、`90 FE C1`、`74 20`、`43 BA 80`（EAXFR）、且**无 `75 BC C1`**；② 互斥 E8002（read_mv/continuous + trigger）；③ **C 实跑点名** `c_backend_adc_pwm_trigger_is_named`（stm32f103c8t6：`Adc(trigger = Pwm)` + `Pwm`）⇒ 构建失败 + **E8002** + `adc_trigger`/`PWM 实时触发` 文案）+ **反空转**：EPWMT 位 `0x90 → 0x80` ⇒ crate 测试**立即红**（ADC_CONTR 断言失败），恢复后 150 passed；MMSA 编码由 `PWMA_CR2=0x20` 断言（改错 ⇒ Exec 不触发 ⇒ 等 FLAG 超步数红）。
**产物不变**：连续 ADC **`76ba7ef0…`**、单路 PWM **`3a1a35be…`**、PwmPair **`dc7a8189…`**、单次 ADC **`26f5719e…`** 全部复核**不变**（缺省 `trigger=None` 不注入）；**新触发夹具** `mcs51-release-mcs51-adc-pwm-trigger-main/app.bin` = **`cf1b9ce137a34adc3950f1dae71fe4acb76b7395a9125c9c7d60cf0c381a5509`**。
**未做 ✗**：`MMSA=001` CEN 触发、011/100-111 比较/OCxREF 触发、`read_mv` 触发版、`continuous + trigger` 组合、多通道/多 ADC、PwmPair 触发、ADC/PWM **中断式**驱动、**DMA**；Exec8051 不建模真实周期/时序；真板 ✗。

### 132.2 语言层可变数组形参 `inout`（AVR 引用语义；task-192）

**重要现状纠正（与任务前提不同，报告已如实说明）**：**HIR/MIR 早就支持 `inout` 数组形参**——`crates/zl-hir/src/lib.rs:2704` 的"只读"只针对**非 inout** 数组形参：HIR 已登记每函数 `inout` 标志（`FnSig.inout`）、要求实参是**可写位置**且同一次调用不得别名（`E7002`）、`inout` 用于标量 ⇒ E3001；MIR 已对 inout 形参豁免"数组只读"写保护；**C 后端天然支持**（数组形参退化为指针、写穿调用方数组，`crates/zl/tests/array_param.rs::inout_writes_back_to_the_caller` 已有真值用例）；**8051 后端也已支持**数组参数写回（`mcs51_build.rs` 的 `fill(inout buf)`）；**Xtensa** 数组形参未实现 ⇒ 已有 **E8002** 点名（泛化"形参类型 `<复合类型>`"）。**真正缺的只有 AVR**：AVR 后端把数组形参一律**按值拷贝**到外部缓冲 ⇒ 被调方写的是副本、调用方看不见（**静默错误语义**）。本任务补 AVR 写回语义 + 把 inout 标志从 MIR 传到后端。
**spec diff**：`spec/syntax.md` **无需改**（语言已有 `fn f(a: T, inout b: U)` 形参修饰符与实参显式标记）；`spec/type-system.md §6`（已定义 `inout T` = 可变引用、调用方实参须显式 `inout`、别名 E7002）**补"后端支持状态"小节**：C 天然支持（数组退化指针）、8051 已支持、**AVR 本任务起直传调用方地址写回**、Xtensa 仍 E8002。
**语义取舍**：选 **引用语义（直传调用方存储地址、零拷贝）**，**不做"拷贝 + 调用后写回"**——依据 spec/type-system.md §6 原文"`inout T` 是可变引用"/"传的是调用方那份数组的引用（零拷贝）"；C/8051 已是引用语义；拷贝+写回多一次 N 字节拷贝、与别名规则语义不一致、还要求后端知道调用点存储，取舍更差。只允许 `u8[N]` 定长、单层下标写；实参必须是 **state 数组字段 / 局部数组变量**，字面量/函数返回值由**后端 E8002 点名**（HIR/MIR 放行字面量、后端兜底，**不静默**）；AVR273 §2.1 未规定聚合 ABI ⇒ 数组调用约定仍是**本后端内部约定**（不承诺 avr-gcc/C 互操作）。
**实现**：MIR `Program` 新增 **`inout_params: BTreeMap<String, Vec<bool>>`**（放 Program 而非 `Fn` 新字段：`Fn` 的 struct literal 遍布后端测试，Program 手搭全走 `..Program::default()`，避免大面积破坏）；`lower_fn` 收集每个显式形参的 `inout` 写入（仅当有 inout 时，长度与 `Fn.params` 对齐）；AVR `FnSig` 增加 `inout: Vec<bool>`（从 `program.inout_params` 读，缺省全 false ⇒ 手搭 MIR/既有程序行为不变）；**AVR 调用点**（`emit_user_call`）：inout 数组实参**跳过按值拷贝到外部缓冲**，改为 eval 实参得调用方地址（`LDI r24:r25`）→ 存 2 字节临时槽 → 按 ABI 装参数对（`LDS` 指针值；栈参数压指针值），非 inout 数组实参保持原拷贝路径 ⇒ **既有产物逐字节不变**；**AVR 被调方**：inout 数组形参的**指针槽放外部缓冲高位区**（`alloc_record_external`）——不能放低地址形参槽区：调用方局部/state 数组也在低地址，低槽会与它重叠（**真跑抓到**：`fill(inout ys)` 的 `xs[1]` 写到 0x0107，结果 15 而非 24）；写路径沿用 task-183 的 `emit_slot_index_addr`（`ptr_slots` → `LDS` 地址 → `ADD ZL,idx` → `ST Z`），写穿即写回；字面量 inout 实参 ⇒ 后端 **E8002**「inout 实参必须是可写的数组存储（state 数组字段/局部数组变量）；字面量/函数返回值是只读临时量」。
**证据**：**AVR spec 源码 sim 真跑 +3**（semantics **121 passed**：`semantics_inout_array_writes_back_to_caller`——`fn fill(inout xs: u8[3]) { xs[0]=7; xs[1]=8; xs[2]=9 }`；`let ys=[0,0,0]; fill(inout ys); ys[0]+ys[1]+ys[2] = 24`（**修前静默错误**）；`semantics_inout_array_writes_state_array`——`fill(inout state.a); state.a[0] = 7`；`semantics_inout_array_literal_arg_rejected`——`fill(inout [0,0,0])` ⇒ 后端 **E8002** 点名）+ `avr_build` **54 passed**（+2：`avr_inout_array_writeback_build`——spec 源码 CLI 构建 + HEX 断言 `ST Z` 写穿 + 指针槽 `LDS`、无外部拷贝路径；`avr_inout_array_literal_arg_rejected`——构建失败 + E8002 + "inout"）+ **其它后端审计（新文件 `crates/zl/tests/inout_backend_policy.rs` 3 passed）**：**C（thumbv7m 真构建）成功**（数组形参=指针、天然写回——强行 E8002 会是对已支持能力的假点名）、**8051（stc/mcs51 真构建）成功**（已有数组参数写回）、**Xtensa 真构建失败 + E8002**（"形参类型 `<复合类型>`"，既有泛化点名，未改文案）；既有 `array_param.rs` **11 passed**（C/host + 自研后端 inout 真值）证明未破坏既有能力 + **反空转**：inout 指针槽改回**低地址**（与调用方数组重叠）⇒ `semantics_inout_array_writes_back_to_caller` **FAILED**（`left: 15` vs `right: 24`），还原全绿。
**产物不变**：非 inout 数组形参仍走按值拷贝（代码路径未改）；所有既有语法/HIR/MIR/C/8051 测试与 `array_param` e2e 原样通过。
**未做 ✗**：u16 等元素宽度、多维数组、inout 记录/标量（标量 HIR E3001）、数组返回的 inout 形参、嵌套调用实参、递归/ISR 内调用、AVR 数组形参 >32B、栈溢出/深调用检测、真板 ✗。

### 132.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-syntax 27 ｜ zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 46 ｜ zl-cgen-8051 150 ｜ zl-cgen-avr 161 + semantics 121 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 241 ｜ zl-rt 10 ｜ zl-pkg 58
mcs51_build 71 ｜ avr_build 54 ｜ inout_backend_policy 3 ｜ array_param 11 ｜ array_return_backends 3 ｜ xtensa_clock_facts 2 ｜ can_last_error 3 ｜ can_event 4 ｜ fake_can 10 ｜ cross_package_event 4 ｜ adc_dual_stm32 4 ｜ xtensa_build 39 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ hal/adc 40
check-packages **145/66** ✓ ｜ check-assertions **2717 条 / 134 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 39 配置 / 110 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 132.4 仍未做 / 未验证 ✗

- 8051：ADC 触发变体（CEN MMSA=001、比较/OCxREF）、`read_mv` 触发版、`continuous+trigger`、多通道/多 ADC、PwmPair 触发、ADC/PWM 中断式/DMA；UART1~4 中断式收发/DMA/12T/模式 1、行缓冲类 UART3/4、运行期 baud；I²C 多主机（硬件不支持）；ADC 中断/DMA/多通道扫描；CCxIF 时序/中心 OC 中断；PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；
- AVR/语言层：u16 元素/多维数组、inout 记录/标量、数组返回的 inout 形参、>32B、指针形参、记录字段写/嵌套记录、u64 乘除移位比较、f32 算术、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
- Xtensa：时钟寄存器实际配置（L2）、CCOUNT 回绕补偿、CCOMPARE/抢占、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 事件/其它：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/PWM 触发 ADC 时序/UART1~4 波特率与时序/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI（含返回、元素写、inout 写回）/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 133 批次·五十三（**不需要真板**）：**8051 ADC 触发变体** ＋ **AVR 记录字段写** ＋ **Xtensa CCOUNT 回绕安全** ✅（2026-11-11）

### 133.1 8051 ADC 触发变体：CEN / 比较脉冲 / OC1REF（task-194）

> 交付说明：owner（chip-caps）落地代码+测试后**上下文耗尽退出**（任务一度回到 pending）；Lead **独立复核**（crate 151 + e2e 74 + fmt + docsite + docs）后标记完成，owner 随后补交完整证据报告。
**spec diff**：`AnalogIn/Adc.config.trigger` **值域扩展**（**配置总数仍 39**、kinds 23/方法 110 不变）：`None`（缺省，软件启动，旧产物逐字节不变）/ `Pwm`（MMSA=010 更新事件，task-191 字节不变）/ **`PwmCen`（MMSA=001，CEN 使能时刻一次）** / **`PwmCompare`（MMSA=011，`CC1IF` 在 `CNT==CCR1` 时置位 ⇒ 每周期比较匹配一次）** / **`PwmOc1Ref`（MMSA=100，OC1REF 为 TRGO）** / `PwmOc2Ref/PwmOc3Ref/PwmOc4Ref`（101/110/111 ⇒ **需通道 2/3/4，本后端单通道 PWM1 ⇒ E8002 点名未做 ✗**）。内部标记（用户写不出）：`Pwm` 沿用 `adc_trigger（PWM 实时触发 ADC）`；新增 `adc_trigger_cen`/`adc_trigger_compare`/`adc_trigger_oc1ref`/`adc_trigger_ocx`；C/AVR/Xtensa 未知方法 ⇒ **E8002、无 undefined symbol**（C 实跑 e2e `c_backend_adc_pwm_trigger_cen_is_named` 文案证据）。
**取证分级（诚实）**：MMSA 编码 `PWMA_CR2=FEC1H` B6:B4 —— §22.7.5 **p.812**；MMSA 主模式表 **p.813**；「只有 PWMA 的 TRGO 能触发 ADC」**p.814**；**官方 ADC 触发范例只有两个**（实抽 §22.8 全部 20 个小节标题）：**§22.8.17 CEN 触发 p.876-877**（`PWMA_CR2=0x10`）+ **§22.8.18 更新/周期触发 p.877-878**（`PWMA_CR2=0x20`）；**比较脉冲 / OCxREF 触发只有位表、无官方例序列（证据 B）**——已写进 `SOURCE §16.1` 与 `spec/stdlib.md`，实现只按 MMSA 编码 + 既有 `CCMR1.OC1M=110/OC1PE=1`（§22.7.12 **p.819-820**）、`CCER1.CC1E=1`（§22.7.16 **p.826**）、`CCR1`（`Pwm.set()` + UG）的可验证子集，**不声称验证过真实触发时序**；OCxREF 的 TRGO 边沿选择手册未明确 ⇒ 点名假设。
**前置条件**：`PwmCompare`/`PwmOc1Ref` 必须先 `Pwm.set(percent)` 写 CCR1（否则比较点退化 ⇒ **E8002 点名**"请先 Pwm.set(percent) 写 CCR1"）；`PwmOc2/3/4Ref` ⇒ E8002（"通道 2/3/4"）；CEN 触发=使能时刻一次（p.813 原文"其用于启动 ADC"）。
**证据**：`zl-cgen-8051` **151 passed**（Exec8051 真跑 `adc_pwm_trigger_mmsa_variants_run`：对 **MMSA=0x10/0x20/0x30/0x40** 各断言 `PWMA_CR2 ← MMSA` 的**逐字节写序列**（`90 FE C1 74 <mmsa> F0`）、`ADC_CONTR=0x91`、**无手写 ADC_START**、触发后读到注入值 **0x2A5**、`PWMA_CR2` 终值、`ADC_CONTR` 结束态；compare/OC1REF 用例含 `Pwm.set(50)`，Exec 在写 CCR1 时模拟比较事件）+ `mcs51_build` **74 passed**（+3 e2e：① `mcs51_adc_pwm_trigger_variants_build`——真源码 `trigger = PwmCen/PwmCompare/PwmOc1Ref` 各自真构建：HEX 断言 `ADC_CONTR=0x91`、`PWMA_CR2=<mmsa>`、**不写 START**，比较型另断言 `CCR1H/L（FED5/FED6）` 与 `EGR.UG（FEC7）` 写序列；② `mcs51_adc_pwm_trigger_variants_named`——OC2REF/未 set 两条 E8002 点名；③ C 点名 e2e）+ **反空转**：emit 的 MMSA 写值改成 `mmsa ^ 0x02` ⇒ crate 测试**立即红**（编码断言失败），恢复后 151 passed。
**产物不变**：PWM 更新触发夹具 **`cf1b9ce1…`**、连续 ADC **`76ba7ef0…`**、单路 PWM **`3a1a35be…`** 复核**不变**；**新变体夹具（PwmOc1Ref）** = **`84740f630bd2a2c9488b128f7a0c3a6c29cbfb24be6fc843682135bf726dcdd7`**。
**未做 ✗**：`PwmOc2/3/4Ref`（单通道 PWM1）、OCxREF 的 TRGO 边沿选择（手册未明确）、`read_mv` 触发版、`continuous + trigger`、多通道/多 ADC、DMA/中断式触发；**Exec8051 只模拟一次 TRGO**（写 CR2 / 置 CEN / 写 CCR1），**不建模周期重复与真实时序**；真板 ✗。

### 133.2 AVR 记录字段写 `state.p.a = v` / `q.a = v`（task-195）

**现状**：前端（HIR/MIR）**本来就允许**记录字段写（目标 `Target::StatePath`/`LocalPath`）；AVR 后端此前落到 `Stmt::Assign` 兜底 ⇒ `E8002 语句 赋值`。约定沿用 task-175（AVR273 §2.1 未规定聚合 ⇒ **内部约定**、不承诺 avr-gcc/C 互操作）：`state` 记录是**内联字节**（自然对齐、不打包；`P{a:u8,b:u16}` ⇒ a@0、b@2）、局部记录变量是**指针槽**、**记录形参是按值拷贝**（写形参字段只改副本 ⇒ **静默错误语义**）。
**实现**：`Cg.record_value_params`（按函数登记记录形参，按函数 save/restore，与 `ptr_slots`/`slots` 同口径）；`Cg::record_write_field(idx, path, what)`（单层/u8·u16 字段校验，否则 E8002）；`Stmt::Assign` 新增两支——**`StatePath`**（state 内联基址 + 常量偏移，逐字节 `STS base+off+i`；u8 1 B、u16 2 B 自然对齐）、**`LocalPath`**（若属记录形参 ⇒ **E8002**"记录形参是按值拷贝…要改请等记录 inout（未支持 ✗）"；否则取指针槽，值先落临时槽避免踩 Z/ACC → `LDS ZL/ZH` → `z_advance(off)` → 逐字节 `LDS OP,temp+i` + `ST Z+`）。既有非记录/数组/记录读·形参·返回路径未改 ⇒ **产物不变**。
**证据**：`zl-cgen-avr` **163 passed**（+2：`record_field_write_state_offset_and_local_st_z`——state `p.a=7`/`p.b=0x1234` ⇒ `STS 0x0102`/`STS 0x0104`/`STS 0x0105`（自然对齐 a@0、b@2），局部 `q.a=9` ⇒ `ST Z+`（0x9201 族）+ 指针槽 `LDS`；`record_param_field_write_is_point_named` ⇒ E8002 含"记录形参"/"按值拷贝"）+ semantics **124 passed**（+3 spec 源码真跑：`semantics_state_record_field_write`——`state.p.a=7`、`state.p.b=0x1234` 读回求和 **0x123B**；`semantics_local_record_field_write`——`let q: P; q.a=9; q.b=0x5678` 读回 **0x5681**；`semantics_record_param_field_write_point_named` ⇒ 后端 E8002 点名）+ `avr_build` **56 passed**（+2：真源码 state+局部记录字段写 CLI 构建，HEX 断言 `STS 0x0102/0x0104/0x0105` 与局部 `ST Z+`；记录形参字段写失败 E8002+"记录形参"）+ **反空转**：state 记录字段写偏移 +1 ⇒ `semantics_state_record_field_write` **FAILED**（`left: 13315` vs `right: 4667`），还原全绿。
**产物不变**：既有 u8..u64/f32/记录读·形参·返回/数组形参/元素写/数组返回/inout 数组测试与 e2e 全部原样通过；`zl-avr-sim` 零改动（93 条全过）。
**未做 ✗**：**记录形参字段写 ⇒ E8002**（值拷贝语义；要改调用方需**记录 `inout`**，未做）、u32/u64/f32/bool 字段写、嵌套记录/记录数组、`IndexPath`（数组元素记录字段）、>32 B 记录、记录常量字段写、递归/ISR 内调用、栈溢出检测、真板 ✗。

### 133.3 Xtensa CCOUNT 回绕安全调度（task-196，Lead 落地核心 + avr-spi 合并收口）

**问题**：`every`/`after` 的调度循环是 `delta = now − last`（32 位**模差**）+ **有符号 `blt delta, cycles`**。CCOUNT（SR 234）是 **32 位自由运行** CPU 周期计数（`SpecReg.tex:17`），20 MHz 下回绕周期 = 2^32/20e6 ≈ **214.75 s**，"模差"的符号翻转点 = 半回绕 ≈ **107 s**：长停摆/跨回绕后 delta ≥ 2^31 被当成负数 ⇒ `delta < cycles` 恒真 ⇒ 任务**永久饿死**（静默）。
**ISA 取证**：Xtensa **`BLTU`**（`InstructionsRRI8.tex:26`；`imm8 0011 s t 0111`，语义 `condition ← (0||AR[t]) < (0||AR[s])`，"无符号"）；同文件 `:24` 是**有符号** `BLT`。⇒ 修复 = 把"还没到周期"的判断换成**无符号**比较。
**实现**：① `isa.rs` 新增 **`bltu(as_, at, off)`**（`rri8(off, 0b0011, s, t, 0b0111)`）+ 单测 `bltu_bytes`（`bltu(11,10,4)` ⇒ 字节 **`A7 3B 04`**，与 `blt` 低 12 位相同、高 12 位不同）；② `encode.rs` 新增 `Instr::Bltu { as_, at, target }`（名称/label/编码分发）；③ 调度循环 `Sub delta` + **`Bltu { as_: 11(cycles), at_: 10(delta) }`**（BLTU 比较项顺序是 `t < s` ⇒ cycles 放 `s`、delta 放 `t`；`delta < cycles ⇒ skip`）；④ `Sim` RRI8 解码新增 `0x3`（无符号 `regs[t] < regs[s]`）；⑤ 注释写清 32 位模差/回绕周期/半回绕翻转点/**长停摆补触发恰好 1 次**（fires 后 `last=now`，下一次要满一个周期；`after` 一次性同理）/**局限**：停摆跨整回绕（>2^32 周期 ≈214.75 s @20 MHz）残余相位无法区分 ⇒ 触发时刻可能顺延/提前若干毫秒（无 tick 计数），点名 ✗。
**证据**：`zl-cgen-xtensa` **244 + 4 passed**——**跨回绕真跑** `every_scheduler_survives_ccount_wrap`（`sim.ccount = 0xFFFF_FFF0` ⇒ 跨 `0xFFFF_FFFF` 后**继续触发**、只补触发 1 次、随后恢复正常周期；旧有符号 `blt` 会饿死）+ **长停摆真跑** `every_scheduler_long_stall_fires_exactly_once`（计数器一次跳 +0x8000_0000 ⇒ 300 步内**恰好 +1**，再走 3000 周期恢复正常）；`every_tasks_fire_from_the_cooperative_scheduler`/`after_tasks_run_exactly_once` 仍绿；`xtensa_build` **39 passed**（`every_tasks_build_into_the_image_with_a_scheduler` 新增**指令形状断言**：LST 解码 RRI8 断言调度比较处存在 **`bltu` 形状**（`op0=0111, op1=0011, s=11, t=10`）且**不存在**同形状的有符号 `blt`）+ `xtensa_clock_facts` **2 passed**。
**反空转**：把调度比较临时改回有符号 `blt a10,a11`（旧 bug 形状）⇒ `every_scheduler_survives_ccount_wrap` 与 `every_scheduler_long_stall_fires_exactly_once` **双双 FAILED**；恢复 `bltu` 后绿。
**产物变化（已登记）**：`sub+blt` → `sub+bltu` **只改调度比较那一条指令字**（s/t 顺序相同、op1 `0010`→`0011`）⇒ **带 `every`/`after` 的程序 HEX 必变**：`xtensa-every` 夹具（10 ms @20 MHz）`target/zl-build/xtensa-debug-xtensa-every-main/app.hex` SHA-256 = **`e562da824e0415fa10c5b6f3ab0169047fee8722518f14d76a42d42aebd990af`**（修复前未留该夹具 SHA，变化原因即此）；**无 `every` 的程序（blink 等）不经过该路径，逐字节/形状断言全绿**。
**未做 ✗**：CCOMPARE 硬件中断/抢占式调度、多任务优先级、跨整回绕残余相位、`after` 长停摆未单列测试（同一循环统一）、真板 ✗。

### 133.4 Lead 侧最终复核（全实跑；本轮曾因并发 agent 的 `target` 构建锁/疑似 OOM 阻塞，清理残留 cargo 进程后串行复跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（20m29s）
zl-syntax 27 ｜ zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 62 ｜ zl-cgen-8051 151 ｜ zl-cgen-avr 163 + semantics 124 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-rt 10 ｜ zl-pkg 58
mcs51_build 74 ｜ avr_build 56 ｜ xtensa_build 39 ｜ xtensa_clock_facts 2 ｜ inout_backend_policy 3 ｜ array_param 11 ｜ array_return_backends 3 ｜ can_last_error 3 ｜ can_event 4 ｜ fake_can 10 ｜ cross_package_event 4 ｜ adc_dual_stm32 4 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ hal/adc 40
check-packages **145/66** ✓ ｜ check-assertions **2736 条 / 134 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 39 配置 / 110 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 133.5 仍未做 / 未验证 ✗

- 8051：ADC 触发 `PwmOc2/3/4Ref`、OCxREF TRGO 边沿、`read_mv` 触发版、`continuous+trigger`、多通道/多 ADC、DMA/中断式触发；UART1~4 中断式收发/DMA/12T/模式 1、行缓冲类 UART3/4、运行期 baud；I²C 多主机（硬件不支持）；ADC 中断/DMA/多通道扫描；CCxIF 时序/中心 OC 中断；PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；
- AVR/语言层：记录形参字段写（需记录 `inout`）、其它字段宽度/嵌套记录/记录数组/`IndexPath`、>32B、指针形参、u16 元素/多维数组、u64 乘除移位比较、f32 算术、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
- Xtensa：CCOMPARE 硬件中断/抢占、多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 事件/其它：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/PWM 触发 ADC 时序与各 MMSA 变体/UART1~4 波特率与时序/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI（含返回、元素写、inout 写回、字段写）/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/CCOUNT 回绕与长停摆调度/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 134 批次·五十四（**不需要真板**）：**8051 UART1 接收中断 ISR** ＋ **AVR f32（常量折叠 / 运行时比较 / 运行时转换）** ✅（2026-11-11）

### 134.1 8051 UART1 接收中断 ISR（task-199）

**spec diff**：`Uart` config 新增 **`rx_interrupt: bool`**（默认 `false`）⇒ **config 39→40**、kinds 23/方法 110 不变；`true` 时 MIR 在 `main` 开头注入内部标记 **`uart_rx_isr（UART1 接收中断）`**（用户语法写不出；C/AVR/Xtensa 未知方法 ⇒ **E8002**、不生成 undefined symbol；**C 实跑 e2e** `c_backend_uart1_rx_interrupt_is_named` 文案证据）。
**取证链（STC8H §12/§16，印刷页 = PDF−22）**：**UART1 中断向量 `0023H`**（中断次序 4；请求位 `RI || TI`；允许位 `ES`；优先级 `PS/PSH` 0..3）——§12.3 **p.372**；**`IE = A8H`：B7 EA / B6 ELVD / B5 EADC / B4 ES / B3 ET1 / B2 EX1 / B1 ET0 / B0 EX0**（复位 0）——§12.4 **p.375**、§12.4.1 **p.377**；**`SCON = 98H`：B0 RI / B1 TI**（软件清 0）——§16.2 **p.550**；RI 置位条件/软件清 0——§16.3.1 **p.551**、模式 1 接收过程 §16.3.3 **p.554**；`IP=B8H`（`PS`=B4）/`IPH=B7H`（`PSH`=B4）——§12.4 p.375（**优先级/嵌套未做 ✗**，仅列事实）；**官方 UART1 中断例 §16.8.3 p.576-577**（证据 A：`UartIsr() interrupt 4 { if(TI){TI=0;} if(RI){RI=0; buffer[wptr++]=SBUF; wptr&=0x0f;} }` + `SCON=0x50; ES=1; EA=1;`）。
**实现**：**真 ISR**——向量 `0023H` ⇒ `LJMP isr_uart1`；入口 **`PUSH ACC/PSW/DPL/DPH/R7`**（8051 中断只压 PC；ISR 用 ACC/R7/DPTR）→ **`MOV A,SBUF`** → 写环形缓冲 `ring[head]`（`head=(head+1)`）→ **`head &= 0x1F`** → **`ANL SCON,#0FEH` 清 RI** → 反序 `POP` → **`RETI`**；初始化另生成 `head=tail=0` + **`ORL IE,#90H`（ES|EA）**；**环形缓冲 = XDATA 32 B + DATA 的 head/tail（u8），掩码 `0x1F`（5 位，32 B 对齐）**；主循环 **`read()` 改为从环取**：`head==tail ⇒ Empty`，否则 `data=ring[tail]`、`tail=(tail+1)&0x1F` ⇒ `Ok(b)`——**语言语义与非中断 read() 相同**；**溢出策略（点名）**：环满（head 追上 tail）时**覆盖最旧字节**（tail 只在主循环读取时前进）；**没有丢失计数 ✗**（不静默丢新字节，但最旧数据会被覆盖）——报告/SOURCE/spec.md 均写明。
**共存与限制（诚实）**：与 `every`（Timer0，向量 **`000BH`**、`ET0`）**两中断都使能、各自清标志**（`ORL IE,#90H` 置 ES|EA；Timer0 初始化另置 ET0/EA）；两条向量 `000BH`/`0023H` 都在；**优先级/嵌套（PS/PSH）未做 ✗**；`rx_interrupt=true` 时 `take_line/take_frame/rx_len/rx_dropped/flush/baud()` 行缓冲类方法 **E8002 点名**（e2e `take-line` 用例验证）；**UART2~4 接收中断、TI 发送中断未做 ✗**；UART2 脚上配 `rx_interrupt=true` ⇒ E8002（文案含 "UART1"）。
**证据**：`zl-cgen-8051` **152 passed**（crate `uart1_rx_isr_structure_and_runs`：① 结构断言 `0023H`=LJMP、`ORL IE,#90H`、`MOV A,SBUF`、`MOV R7,A`、`ANL SCON,#0FEH`、`PUSH ACC/PSW/DPL/DPH/07H`、`MOVX @DPTR,A`、镜像最后 `RETI`；② **Exec8051 真跑 ISR**——人工把 PC 置到 `isr_uart1` + 栈上伪返回地址 0x1234（**Exec8051 没有自动中断派发**，`every` 的测试也是直接跑 ISR 体——已如实点名）⇒ 字节 0x41 进环、head=1、**RI 清 0**、`SP` 还原（弹出伪返回地址后 07H）；③ 预填环后 `read()` 取到 0x5A、tail 前进、空环 ⇒ Empty；④ 与 `every` 共存时 `000BH`/`0023H` 两向量、`isr_timer0`/`isr_uart1` 两标签、Timer0 ISR 的 `CPL P3.4` 仍在、最后一条 `RETI`；为让 Exec 能真跑 ISR 另补了 **Exec8051 的 `PUSH/POP/RETI` 指令语义**——模型基础设施、非假验证）+ `mcs51_build` **77 passed**（+3 e2e：`mcs51_uart1_rx_interrupt_builds` 真源码 `Uart(baud = 115_200, rx_interrupt = true) on chip.p3_1` 真构建，HEX 逐字节断言 `0023H=LJMP`、`43 A8 90`、`E5 99`、`53 98 FE`、`C0 E0/C0 D0/C0 82/C0 83/C0 07`、`F0`（写环）、最后 `32`，日志含 `XDATA 32 B`；限制点名 e2e 两条）+ **反空转**：ISR 清 RI 掩码 `0xFE → 0xFF` ⇒ crate 测试**立即红**（RI 未清断言失败），恢复后 152 passed。
**产物不变 + 新 SHA**：`false`/缺省**不注入、不生成向量/ISR/IE 代码**，`read()` 仍走原 RI 轮询 ⇒ **UART1 print 夹具 SHA `0f2e7f90…` 不变**（与 task-188 记录一致）、UART2 **`7e60012b…`**、UART34 **`89051599…`** 均不变；**新夹具** `mcs51-release-mcs51-uart1-rx-irq-main/app.bin` = **`63d3801bc928033267d992f27157d5c977e97f17f6befbc3ea736bf54e4dab72`**。
**未做 ✗**：UART2~4 接收中断（`IE2` 的 ES2/ES3/ES4 + `0043H`/`008BH`/`0093H` 向量）、**TI 发送中断**、**中断优先级/嵌套（PS/PSH）**、环形缓冲**丢失计数**（满时覆盖最旧）、中断模式下行缓冲类方法、DMA；**Exec8051 无自动中断派发、不建模真实中断时序/优先级**；真板 ✗。

### 134.2 AVR f32：常量折叠 + 运行时取负（task-198）＋ 运行时比较 + `f32→u32` 截断（task-200）

**背景（AVR 后端 f32 历史）**：task-152/167 只做 f32 **值传递/存储**（四对寄存器 r24:r25/r22:r23），算术一律 E8002。本批分两步：
**(a) task-198（常量折叠 + 运行时取负；诚实 L1 部分）**：**常量表达式折叠**——后端用 **host（Rust）f32** 求值 = IEEE-754 binary32 **round-to-nearest-even**（这是 host 契约，不是自写软浮点实现）：覆盖 `+ - * /`、值位置比较（含 `0.0 == -0.0`、NaN/Inf 宿主语义）、常量取负、常量 `f32 → u32`（**非负、有限、截断向零**）；位模式按 IEEE binary32 装载。**运行时取负**——翻转符号位（`EOR ACC+3,0x80`），对**全部 bit pattern** 正确（与 IEEE negate 一致）。**运行时 f32 加/减/乘/除、运行时比较、f32→i32（AVR 无 i32 类型）保持 E8002 点名**（不写不可靠伪软浮点）。
**(b) task-200（A+C：运行时比较 + 运行时截断）**：**运行时 f32 比较**——**IEEE 顺序键**（非负 `bits ^ 0x8000_0000`、负数 `~bits` ⇒ 键的 u32 无符号序 = IEEE 有序比较序；±Inf/非规格化数都保序）→ `CP/CPC` 链（C = 左<右、Z = 相等）→ 分支材化 0/1；**`±0` 特判相等**（`(a|b)&0x7FFF_FFFF == 0`）；**NaN 按完整 IEEE 语义**（`==/< /<=/>/>=` 全假、`!=` 真；按 exp 8 位全 1 且 frac≠0 判定）——**比"E8002 点名未定义"更强**；值位置 `state.flag = (x == y)` 与 `if`/`while` 条件共用同一实现（**顺手修了** `state.flag = a==b` 因 bool 内部按 u8 存储时比较分派不到的 bug）。**运行时 `f32→u32` 截断**——`±0` 先判（含 `-0` ⇒ 0）；符号位 1（非 -0）⇒ trap；`E<127`（含非规格化数/<1）⇒ 0；`E==0xFF`（Inf/NaN）或 `E>=159`（≥2^32）⇒ **`RJMP .` 自旋 trap 近似**（AVR 无异常；可观测停机；测试用 `state.ok` 证明 trap 后未继续）；否则取尾数按 `150−E` 右移 / `E−150` 左移（`LSR/ROR`/`ADD·ADC` 链）**向零截断**；`f32→i32` 因 AVR 无 i32 类型 ⇒ 继续 E8002 点名 ✗。
**ISA 依据（DS40002198，仓库副本 `packages/chip/microchip/atmega328p/vendor/AVR-Instruction-Set-Manual.pdf`）**：`LDI` p.92、`MOV` p.94、`EOR` p.75、`ADD` p.25 / `ADC` p.24、`SUB`/`SBC` p.116、`AND` p.27 / `OR` p.103、`CP` p.65 / `CPC` p.66、`LSR` p.100 / `ROR` p.115、`COM` p.64 / `NEG` p.82、`SUBI` p.142、`BRBS` p.33 / `BRBC` p.34 / `BREQ` p.37 / `BRNE` p.45、`RJMP` p.113、`PUSH` p.107 / `POP` p.105、`LDS` p.92 / `STS` p.120；上列算术/逻辑/移位/LDI/MOV **均 1 周期**，条件分支 **1（不跳）/2（跳）**，`LDS`/`STS` 2 周期。AVR273 §2.1 未规定 float ABI ⇒ 沿用 task-167 **内部约定**（不承诺与 avr-gcc 软浮点 ABI 互操作）。重演/递减用 `SUBI`（而非 `DEC`——`zl-avr-sim` 有意未实现 DEC，为**不改 sim** 选择通用指令，不是语义作弊）。
**证据**：`zl-cgen-avr` **164 passed**（task-198 +1：`f32_const_fold_and_neg_machine_code`——常量 3.75 的 `LDI` 字节 00/00/70/40 在机器码里、运行时取负生成 `EOR ACC+3,OP`）+ semantics **132 passed**（task-198 +5：`semantics_f32_const_arith_matches_host` **30 组**常量表达式与 host `to_bits()` 全等（`1.5+2.25=3.75`）；`semantics_f32_const_compare_matches_host`（`3.4>2.9`、`+0==-0`、`-0<+0` 假、`1.0/0.0>1e38`、`NaN==NaN` 假）；`semantics_f32_const_cast_u32`（`2.7⇒2`/`0.5⇒0`/`3.0⇒3`）；`semantics_f32_neg_runtime_sign_flip`（`neg(1.5)=-1.5`、`neg(0.0)=-0.0` 位模式 `0x80000000`）；`semantics_f32_runtime_ops_point_named`（运行时 `a+b`/`if a>b` ⇒ E8002）——task-200 +3：`semantics_f32_runtime_compare_matches_host` **21 组**（`1.5<2.0`、`2.0<=2.0`、`3.4>2.9`、`-1>=0`、`+0==-0`、`+0!=-0`、`1.0<Inf`、`-Inf<0`、`f32::MIN<0`、`Inf==Inf`、`Inf<Inf` 假、非规格化 `1e-40<1e-39`、`-0<+0`/`-0>+0` 假、**NaN 六运算符**全等；值位置 `state.flag=(x==y)` 的 `+0==-0` 真）；`semantics_f32_runtime_to_u32_matches_host` **9 组**（`2.7⇒2`、`0.5⇒0`、`3.0⇒3`、`1e9⇒1000000000`、`16777216⇒16777216`、`3.0e9⇒3000000000`、`1e-40⇒0`、`-0.0⇒0`、`0⇒0`）；`semantics_f32_to_u32_out_of_range_traps`（`5.0e9`/`-2.7`/`Inf`/`NaN` ⇒ trap、`state.ok` 保持 0））+ `avr_build` **59 passed**（task-198 +2：`avr_f32_const_fold_build` HEX 断言 0x70/0x40 立即数、`avr_f32_runtime_arithmetic_rejected` 运行时 `addf` 构建失败 E8002+"运行时 f32 算术"；task-200 +1：`avr_f32_runtime_compare_and_cast_build` HEX 断言 `COM`（负键取反）、`CP`/`CPC` 链、`LSR`/`ROR` 移位链、`RJMP .` trap 出口）+ **反空转（三处实跑红）**：① task-198 常量折叠尾数最低位翻转（`^ (1<<23)`）⇒ 第 0 组 `1.5+2.25` sim `0x40F00000` ≠ host `0x40700000`；② task-200 顺序键**负数不取反** ⇒ `-1.0 >= 0.0` sim **1** ≠ host **0**；③ 截断右移常量 `150→149` ⇒ `2.7 as u32` sim **5** ≠ host **2**——均已还原。**既有产物不变**：f32 值传递/返回、u8..u64/记录/数组/inout/记录字段写全部原样通过；`zl-avr-sim` **零改动**（93 条全过，仍是通用 CPU 模型，没有 f32 语义钩子）。
**未做 ✗**：**运行时 f32 加/减/乘/除**（task-201 另开：先出规格再实现）、运行时舍入（只有常量折叠走 host RNE）、运行时 NaN/Inf 运算语义、非规格化数运行时运算、`f32→i32`（AVR 无 i32 类型）、`f32→u8/u16` 等其它方向、乘/除运行时；**已知既有边界（本批发现、未修）**：AVR `slots` 以**名字**为键 ⇒ **state 字段与函数形参同名会互相覆盖**（测试用不同名字规避；按作用域分键属后续修复）；递归/ISR 内 f32 调用仍 E8002；无栈溢出检测；真板 ✗。

### 134.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-syntax 27 ｜ zl-spec 4 ｜ zl-hir 46 ｜ zl-mir 23 ｜ zl-cgen 62 ｜ zl-cgen-8051 152 ｜ zl-cgen-avr 164 + semantics 132 ｜ zl-avr-sim 93 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-rt 10 ｜ zl-pkg 58
mcs51_build 77 ｜ avr_build 59 ｜ xtensa_build 39 ｜ xtensa_clock_facts 2 ｜ inout_backend_policy 3 ｜ array_param 11 ｜ array_return_backends 3 ｜ can_last_error 3 ｜ can_event 4 ｜ fake_can 10 ｜ cross_package_event 4 ｜ adc_dual_stm32 4 ｜ pwm_pair_host 2 ｜ gpio_edge_polarity 4 ｜ read_mv 2 ｜ host_e2e 31 ｜ fake_devices 18 ｜ hal/adc 40
check-packages **145/66** ✓ ｜ check-assertions **2776 条 / 134 文件 / 0 弱断言** ✓
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ gen-stdlib ✓（**23 种类 / 40 配置 / 110 方法 / 25 内建**）
金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 134.4 仍未做 / 未验证 ✗

- 8051：UART2~4 接收中断（`IE2` ES2~ES4 + `0043H`/`008BH`/`0093H`）、TI 发送中断、中断优先级/嵌套（`IP/IPH`）、环形缓冲丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；I²C 多主机（硬件不支持）；
- AVR/语言层：**运行时 f32 加/减/乘/除（task-201 先规格）**、运行时舍入/NaN·Inf 运算/非规格化运算、`f32→i32`、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、**`slots` 按名字为键导致 state 字段与形参同名互相覆盖（本批发现的既有边界）**、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
- Xtensa：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 事件/其它：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/PWM 触发 ADC 时序与各 MMSA 变体/UART1~4 波特率与**中断时序**/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI/f32（常量折叠·取负·比较·截断）语义/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/CCOUNT 回绕与长停摆调度/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 135 批次·五十五（**不需要真板**）：**AVR `slots` 同名覆盖 bug 修复** ＋ **AVR 运行时 f32 加减规格（规划，未实现 ✗）** ✅（2026-11-11）

### 135.1 修复 AVR `slots` 名字键覆盖 bug（task-203）

**问题（既有 bug，task-200 报告发现）**：AVR 后端 `Cg.slots: BTreeMap<String,(u32,Ty)>` 以**名字**为键 ⇒ **`state` 字段与函数形参/局部同名时互相覆盖**。修复前真跑复现：`state.n: u8 = 5; fn g(n: u8) { state.n = n }; g(7)` ⇒ 真跑 **5**（应 7，函数内 `state.n` 被解析成形参槽，写到 0x0101 而 0x0100 的 state.n 保持 5）；`fn h() { let n: u8 = 9; state.n = n }` ⇒ 真跑 **5**（应 9）。两条新测试**修复前真跑红**（`left: 5` vs `right: 7/9`）。另发现两处单元测试自造 Program 用 `Expr::Local("flag")` 指代 `state.flag`（依赖旧共享名字键才碰巧能编）——已改成语义正确的 `Expr::StateField("flag")`（不是为迁就修复而放宽检查）。
**修复设计**：新增 **`state_slots: BTreeMap<String,(u32,Ty)>` 独立命名空间**——`state` 字段是**全局内联存储**，键=字段名，**不随函数 lowering 保存/恢复**；`slots` 只留**函数作用域**的形参/局部（每函数 lowering 前清空、结束后恢复，原有行为）。查表**按角色分派**（不再有歧义 `slot(name)`）：`Expr::StateField`/`Target::StateField`/`StatePath`/`Index{is_state:true}`/SPI·I²C 缓冲的 state 数组 → `state_slot()`；`Expr::Local`/`Local`/`LocalPath`/`Index{is_state:false}`/数组·记录形参 → `local_slot()`；赋值合并分支重构成 `assign_named(is_state, name, value)`（数组整体赋值/记录内联 vs 指针槽/u64/标量逐字节 `STS` 行为不变）。`ptr_slots`/`record_value_params` 仍只对**函数作用域**名字生效（按函数 save/restore，与 `slots` 同口径）。**分配顺序与 `next_slot` 推进完全未改**（state 标量仍按声明序同样 `alloc`、数组/记录同样 `alloc_bytes`；只是查到 `state_slots`）⇒ 生成字节**不变**（既有 `avr_build` 的 HEX 精确断言、`zl-cgen-avr` 全部既存测试、sim 真跑全部通过；本仓库无 git，未做 SHA 前后对照，按"分配序列不变"推断并登记）。
**证据**：`zl-cgen-avr` **164 passed** + semantics **137 passed**（**+5 条 sim 真跑**：① `semantics_slots_state_vs_param_same_name`——`fn g(n){state.n=n}` ⇒ `state.n = 7`；② `semantics_slots_state_vs_local_same_name`——`let n=9; state.n=n` ⇒ 9；③ `semantics_slots_array_param_shadows_state_array_name`——`fn f(buf: u8[3]) { buf[0] + state.buf[0] }`，state.buf=[1,2,3]、实参 [10,20,30] ⇒ **11**；④ `semantics_slots_record_param_shadows_state_record_name`——`fn f(p: P) { p.a + state.p.a }` ⇒ **11**（state.p.a=1 + 形参 p.a=10；state.x 地址按 `P{a:u8,b:u16}` 自然对齐修正为 0x0104）；⑤ `semantics_slots_locals_same_name_in_different_functions`——两函数各自 `let t` ⇒ state.x=1、state.y=2）+ `avr_build` **60 passed**（+1 e2e：`avr_slots_state_vs_param_same_name_build`——真源码构建，HEX 断言 `state.n` 写回是 **`STS 0x0100, r24`** 而不是形参槽 0x0101）+ **反空转**：把 `state_slot()` 改回"先查 `slots`（旧全局名字键）"⇒ 两条同名测试**再次红**（`left: 5` vs `right: 7/9`），恢复后全绿（变异标记 0）。
**未做/语义边界 ✗**：**函数内部**的形参/局部仍共用 `slots` 名字键（同一函数里 `let` 遮蔽形参/嵌套块同名没有额外分键；`for` 循环变量有既有遮罩逻辑；**HIR 目前不允许同名遮蔽，故不可达**；若以后放开需按作用域生成键 `fn#id:name` 或 lowering 重命名）；**未逐一覆盖的组合**：state 字段与**多个**同名形参/局部混用、句柄形参同名、同名 `Buf`/`str` 等（部分类型本后端本就 E8002）；`state` 字段与包级/外设名同名不受影响（不同命名空间）；修复不改分配顺序 ⇒ 既有产物未变（无 git 未给 SHA 前后对照）；真板 ✗。

### 135.2 AVR 运行时 f32 加/减：**规格已出、实现未做 ✗**（task-201 第一步，零代码改动）

**状态（醒目）**：**本轮只交付规格，`+`/`-` 的运行时 f32 仍 E8002 点名；没有任何代码改动**（`zl-cgen-avr/**`、`zl/tests/**`、`zl-avr-sim` 全部零改动；仅复跑确认树绿 164 lib + 137 semantics）。这是把最大的一块（软浮点 RNE）拆成"先规格、再实现"的两步走，避免半成品违反"不许假实现"红线。
**ABI 规格**（复用既有 `FnSig`，不新增调用约定）：`fn __zl_f32_add(a: u32, b: u32) -> u32` / `__zl_f32_sub(a: u32, b: u32) -> u32`（参数是 f32 的 **32 位位模式**，小端字节序与 u32 相同）；形参按 pair 分配——第一个 u32 占 **r24,r25,r22,r23**、第二个占 **r20,r21,r18,r19**（**2×u32 = 4 pair，正好放满、不走栈、无隐藏返回参数**，AVR273 §2.1 Table 2-1 字节序）；返回 u32 在 **r24:r25:r22:r23**（同 task-163 约定）；调用形状 = 既有 `CALL fn___zl_f32_add` + 被调方 `RET`（**无尾调用**）；被调方可 clobber `r16..r31`/`Z`/`SREG`/`r0`。内部小型助手：`__zl_u32_shr(x:u32,n:u8)->u32`（`while n>0 { x = x >> 1; n -= 1 }`——AVR 只支持 `>> 常量 1`，这是现有 codegen 的唯一移位）、`__zl_u32_shl(x:u32,n:u8)->u32`（`x = x +% x` 左移 1 位；u32 加法已支持）。`__zl_*` 为**保留标识符**：用户源码同名 ⇒ **E8002 点名"保留标识符"**（不静默改名）。ISR/递归限制继承现状（ISR 内调用用户函数已 E8002 ⇒ 运行时 f32 加减在 ISR 内同样 E8002）。
**路线取舍**：**A2（推荐）MIR 合成助手函数**——`lower()` 入口扫描，仅当存在**运行时** f32 `+`/`-` 时 clone `Program`、把助手 `Fn`（普通 MIR u32 运算）追加到 `fns`，再走现有 codegen：不需要新写 AVR 指令序列/寄存器分配，u32 加、比较、`>>1`、`if/while`、函数调用、参数装载/返回搬运全部复用已测代码，`sim` 可直接真跑。**关键障碍（最大落地风险）**：`Cg::alloc_temp` 在函数内**单调递增**（只有 `emit_user_call` 回退自己的临时量）⇒ 把完整 softfloat 算法写成一个大 MIR 函数（估 120–250 条表达式）会让表达式临时量累积 **0.5–2 KB SRAM（不可接受）**；对策二选一：**A2-a** 给"后端合成助手"加**语句级临时复用**模式（生成器强制每语句最多一个二元运算、无嵌套活跃临时量），**A2-b** 把算法拆 **8–12 个小 MIR 子函数**（每个临时量 <100 B，靠正常 CALL 串起来）。**B（兜底）手写 asm 助手 + 固定 SRAM 暂存块**：代码紧凑（估 0.8–2 KB）、周期可控、无临时量累积问题，但写/调约 500–1000 行 asm、RNE/denormal 边界 bug 风险高、可调试性差（只能 sim + 反汇编）。**取舍**：先做 A2 原型（L1a 无 denormal 结果的小步）实测 SRAM/代码量；不达标再按同一算法规格改 B（算法与测试计划不变）。
**算法规格（IEEE-754 binary32，RNE）**：位布局 bit31 符号/bit30..23 指数（偏置 127）/bit22..0 尾数；`NaN = e8==0xFF && frac!=0`、`Inf = e8==0xFF && frac==0`、正常 `e8∈1..254`、非规格化 `e8==0 && frac!=0`、零 `e8==0 && frac==0`；解包成 `(sign, e, m)`（正常 `m=frac|0x800000, e=e8`；非规格化 `m=frac, e=1` 后左移归一化、`e` 递减到可到 −22，**MIR 无 i32 ⇒ 指数用 `u32 + E_OFF(512)` 偏移表示**，比较/加减按 u32 做、最后减回）。**特例顺序**（先于普通加减）：① 任一 NaN ⇒ 返回**规范 quiet NaN `0x7FC00000`**（符号 0；**不保留 payload/不区分 signaling ✗**）；② Inf：`+Inf+Inf=+Inf`、`−Inf+−Inf=−Inf`、`Inf+(−Inf)=NaN(0x7FC00000)`、`Inf+有限=该 Inf`；③ 零：两边 ±0 ⇒ 符号 = `s(a) & s(b)`（都负才 −0，即 `+0+−0=+0`、`−0+−0=−0`）；一个 0 另一个非 0 ⇒ 原样返回非 0 那个（denormal 也原样，`1e-40+0=1e-40` 走此路）；④ 普通有限数进入对齐/加减；**精确抵消**（同指数同位尾数相减）= `+0`（`1.0+(−1.0)=+0`、`1.0−1.0=+0`；`−0−+0` 经 sub 翻符号落到 −0 规则 = −0，符合 IEEE）。**对齐 + G/R/S + 尾数加减**：有效符号 `sa`；`sub` 时 `sb ^= 1`（不改变 NaN/Inf 语义，最后 canonical 化）；把两尾数变成 **27 位定点** `sig = (m<<3)|F`（`F` 3 位小数 G=bit2/R=bit1/S=bit0，`m<<3` 用 `__zl_u32_shl(m,3)`）；令 `Ea,Eb`（含 E_OFF），不等则把**指数小的一侧**右移 `d=|Ea−Eb|`，每步 `lost = sig&1; sig = (sig>>1) | lost`（把丢位并进 S、保留 RNE 所需粘滞；`d≥27` 可直接 `sig=0, F=0b001` 的等价优化）；同号：`sig=sigA+sigB`（均 <2^27 无溢出）、`E=max`，**若 bit27 置位（25 位尾数进位）** ⇒ `E+=1` 并把 sig 右移 1 位且**丢出的 bit 必须并进 S**（用 `shr_sticky`）；异号：比较对齐后 `sigA,sigB`，大减小、`sign = 大者符号`、`E=max`，**相等 ⇒ 返回 +0**。**规范化 + RNE**：`while (sig & 0x0400_0000) == 0 { sig = sig<<1; E -= 1 }`（27 位定点、`1<<26` 常量）；RNE：`G=(sig>>2)&1; R=(sig>>1)&1; S=sig&1; round_up = G && (R || S || ((sig>>3)&1))`（**tie → 保持最低尾数位为偶**）；`round_up ⇒ sig += 8`，若尾数进位到 bit27 ⇒ `sig=(sig>>1)|0x04000000; E+=1`。**上溢**：`E−E_OFF ≥ 255` ⇒ `sign<<31 | 0x7F800000`（±Inf，IEEE 默认溢出=Inf，**不返回最大有限数、无异常标志 ✗**）。**下溢/非规格化结果（L1b）**：`e = E−E_OFF; if e<=0 { k = 1−e; sig = shr_sticky(sig,k); 再做同一 RNE；进位到正常数（bit23 置位）⇒ e8=1；否则 e8=0；sig==0 ⇒ ±0 }`。**打包**：`res = (sign<<31) | ((e8&0xFF)<<23) | ((sig>>3)&0x7FFFFF)`。**`sub`**：`__zl_f32_sub(a,b) = __zl_f32_add(a, b ^ 0x8000_0000)`；零/抵消/Inf/NaN 语义由上述规则自动得到（已逐条核对：`+0−(+0)` 经翻符号变 `+0+(−0)=+0`；`−0−(+0)` 变 `−0+(−0)=−0`；`x−x=+0`）。
**集成**：`eval_bin` 的 f32 分支**先保留 task-198 常量折叠**（host RNE），再对**运行时** `Add/Sub` 调助手；`Mul/Div` 保持 E8002（本任务不做）；运行时取负（task-200 已有）继续翻符号位、不经过助手；运行时比较/转换（task-200 已有）不受影响。`lower()` 开头扫描判定"是否存在运行时会用到的 f32 Add/Sub"（`Expr::Bin(Add/Sub, _, _, Ty::F32)` 且两侧不能同时被折叠成常量），**仅当需要时** clone Program + append 助手 ⇒ **不含运行时 f32 加减的程序产物逐字节不变**、含常量 f32 加减的程序仍走常量折叠产物不变。调用实现建议**新增内部方法 `emit_f32_helper_call(name, lhs, rhs)`**（eval 两侧存 4 B 临时槽 A/B → 按 ABI 装参 → `CALL fn_<name>` → 返回即 ACC 位模式），绕过 `emit_user_call` 的参数类型推导（避免"f32 Expr 当 u32 形参求值"的隐式依赖）；嵌套表达式（`a+(b+c)`）每层临时 8 B + 调用栈 2 B，测试须覆盖 3 层嵌套与 `state`/局部/记录字段/调用返回值作操作数。
**测试计划（38+ 组，对照 host Rust f32；NaN 只比 canonical）**：`1.5+2.25=3.75`、`0.1+0.2=0x3E99999A`、**`16777216.0+1.0=16777216.0`（tie→偶，RNE 关键）**、`16777216.0+3.0=16777220.0`、`1.0+2^-24=1.0`（tie→偶）、`1.0+3*2^-24=1+2^-22`、`1.0±1e-8=1.0`（sticky）、`+0+−0=+0`、`−0+−0=−0`、`1.0+−1.0=+0`、`1.0−1.0=+0`、`−0−+0=−0`、`+0−−0=+0`、`1.0−0.5=0.5`、`−1.5+2.25=0.75`、`1e38+1e38=2e38`、`3.4028235e38+3.4028235e38=+Inf`、`−3.4028235e38+−3.4028235e38=−Inf`、`3.4028235e38+−3.4028235e38=+0`、`1e-40+0=1e-40`（denormal 输入直通）、`1e-40+1e-40=2e-40`（**L1b**）、`1.40129846e-45+1.40129846e-45=2.8e-45`（**L1b**）、`1.17549435e-38+1.17549435e-38=2.3509887e-38`、次正规/正常边界（**L1b**）、`Inf+1.0=+Inf`、`−Inf+−1.0=−Inf`、`Inf+−Inf=NaN`、`Inf−Inf=NaN`、`Inf+Inf=+Inf`、`NaN+1.0=NaN`、`1.0+NaN=NaN`、`NaN−NaN=NaN`、`1e-8+1e-8=2e-8`、`2.0−1e-8=2.0`、`−1e-40−0=−1e-40`、舍入到最小 ulp（实现任务用 host 对照补精确值）、3 层嵌套与调用返回值作操作数；另加**减法专项 8 组**。测试方法：host 用 Rust `f32`（x86 默认不 FTZ、不用 `-ffast-math`），sim 读 SRAM 位模式。
**反空转计划（实现时逐条做、红后恢复）**：① 指数偏置 127→128 ⇒ 全部红；② RNE tie 去掉"LSB 偶"条件 ⇒ `16777216.0+1.0` 方向错；③ sticky 位丢弃（只保留 G/R）⇒ `1.0+1e-8`/`2.0−1e-8` 方向错；④ 对齐方向反转；⑤ `sub` 符号翻转去掉 ⇒ 减法专项红；⑥ denormal 输出移位常量改 1（L1b）；⑦ NaN 特例去掉 ⇒ NaN 组红。
**分阶段建议**：**L1a**（先做）有限**正常数** + ±0 + Inf/NaN 策略 + RNE（G/R/S）+ 上溢→Inf + 对齐/规范化，**非规格化结果暂 `RJMP .` trap 近似并点名 ✗**（测试不声称覆盖）；**L1b**（L1a 稳定后）gradual underflow/denormal 结果（`1e-40+1e-40`、min_normal−small 等）+ 完整测试集（**风险最高，单独任务**）；**L2（另开）**乘/除软浮点、`f32→i32`（AVR 无 i32 类型，暂点名 ✗）、不做 FMA/异常标志/其它舍入模式。
**估算（均为估计，实现任务必须实测并写"最大 SRAM 增量 / 助手 flash 大小 / sim cycles"）**：SRAM 助手局部 16–24 个 u32 ≈ 64–96 B + 每语句峰值 4–12 B（A2-a）或每子函数 <100 B（A2-b）+ 调用方每次 8 B、嵌套 3 层 +16 B，**目标单次运算峰值 <150 B**；flash：A2 估 **1.5–4 KB**、B 估 **0.8–2 KB**；周期 @16 MHz 估 **600–2000 cycles ⇒ 38–125 µs/次**（移位循环是主成本，denormal 更慢）⇒ **只适合控制类/低频运算，不能用于硬实时**。
**ISA 依据（DS40002198，现有编码表页号；路线 A 只复用既有 codegen，不新增指令）**：`ADD` p.25/`ADC` p.24、`SUB`/`SBC` p.116、`AND` p.27/`OR` p.103/`EOR` p.75、`LSR` p.100/`ROR` p.115、`COM` p.64/`NEG` p.82、`LDI` p.92/`MOV` p.94、`CP` p.65/`CPC` p.66/`CPI` p.68、`BRBS` p.33/`BRBC` p.34（`BREQ` p.37、`BRNE` p.45）、`RJMP` p.113、`LDS` p.92/`STS` p.120、`CALL` p.53/`RET` p.111、`PUSH` p.107/`POP` p.105；周期：算术/逻辑/移位/COM/NEG/CP/CPC/LDI/MOV 均 **1**、条件分支 **1（不跳）/2（跳）**、LDS/STS **2**、CALL/RET 约 **4**（实现时核实页号并写准）。
**未定 / ✗ 项（实现前必须确认）**：① **A2 临时量累积/SRAM 上限（最大风险）**——不解决不能走 A2，A2-b 拆分效果需原型实测；② u32 移位只有 `>>1` ⇒ 多步移位靠循环（代码量/周期放大）；③ 无 i32 ⇒ 指数用 `u32+512` 偏移，需严格单测负指数/denormal 路径；④ **denormal 结果的 RNE（L1b）最高 bug 风险**（L1a 先 trap 点名）；⑤ NaN 只保证 canonical `0x7FC00000`，**payload/signaling/NaN 符号 ✗**；⑥ 异常标志/其它舍入模式（RTZ/RU/RD/RN-away）/FMA ✗；⑦ 代码量/周期/栈深均为估计；⑧ `__zl_*` 保留名冲突需实现前 grep 全仓/示例；⑨ ISR/递归内运行时 f32 加减仍 E8002、不承诺可重入；⑩ 乘/除、`f32→i32` **✗**；⑪ 真板 **✗**；⑫ "仅在需要时追加助手"的扫描完备性——漏判会产出缺助手/错 CALL，实现时须枚举所有表达式变体 + 单测锁定。

### 135.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（23m10s）
zl-cgen-avr 164 + semantics 137 ｜ zl-avr-sim 93 ｜ zl-cgen-8051 152 ｜ mcs51_build 77 ｜ avr_build 60 ｜ xtensa_build 39 ｜ xtensa_clock_facts 2
check-packages **145/66** ✓ ｜ check-assertions **2798 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23 种类 / 40 配置 / 110 方法 / 25 内建**）
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ 金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 135.4 仍未做 / 未验证 ✗

- AVR/语言层：**运行时 f32 加/减（L1a 待实现；L1b denormal 结果）**、乘/除软浮点、运行时舍入/NaN·Inf 运算、`f32→i32`、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽分键（HIR 未放开故不可达）、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
- 8051：UART2~4 接收中断（`IE2` ES2~ES4 + `0043H`/`008BH`/`0093H`）、TI 发送中断、中断优先级/嵌套（`IP/IPH`）、环形缓冲丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；I²C 多主机（硬件不支持）；
- Xtensa：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 事件/其它：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/UART1~4 波特率与**中断时序**/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI/f32（常量折叠·取负·比较·截断；**运行时加减未实现**）/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/CCOUNT 回绕与长停摆调度/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 136 批次·五十六（**不需要真板**）：**AVR 运行时 f32 加/减 L1a 落地** ＋ **8051 UART2/3/4 接收中断** ✅（2026-11-11）

### 136.1 AVR 运行时 f32 加/减 L1a（task-205，按 §135.2 规格）

**路线：A2（MIR 合成助手）+ 语句级临时复用；实测 SRAM 达标**。新增 `crates/zl-cgen-avr/src/f32_soft.rs`，合成内部 MIR 助手（保留名 `__zl_*`，源码同名 ⇒ **E8002**）：`__zl_f32_add(a:u32,b:u32)->u32`、`__zl_f32_sub`（`= add(a, b ^ 0x8000_0000)`）；`__zl_u32_shr/shl` 最终**未使用**（见下），实际只追加 add/sub。**ABI 完全复用既有 `FnSig`**：2×u32 = 4 对寄存器（a→r24,r25,r22,r23；b→r20,r21,r18,r19；返回 u32→r24,r25,r22,r23），**不走栈、无隐藏参数**、`CALL`/`RET`。**临时量障碍（规格 §4.1 最大风险）已解决**：给 `Cg` 加 **helper 模式**——助手局部变量在体前部用 `let` 声明，`stmt` 包装层在**每条非-let 语句前**把表达式临时游标复位到局部变量之后 ⇒ 峰值只取决于单条语句嵌套；**实测 SRAM 高水位增量 = 124 B（0x0104→0x0180，目标 <150 B 达成）**。**发现的坑（已修）**：助手函数互调会踩对方槽（每个函数 lowering 的 `next_slot` 都从同一全局基址起、结束时恢复）⇒ 最初 `add` 调 `shr/shl` 助手时结果全错；改为 **add 助手不调用任何函数**（多步移位用内联循环/表达式），`sub` 只调 `add`（调用前参数已在寄存器、调用后不再用 sub 自己的槽）⇒ 语义正确。**集成**：`lower()` **保守扫描** MIR，仅当存在**运行时** f32 Add/Sub 才 `clone Program` 追加助手；常量 f32 仍走 task-198 折叠；乘/除仍 E8002；**非运行时程序不追加任何函数**（既有 e2e/HEX 断言全过；无 git/SHA 基线可贴，用检测逻辑保证不触碰旧路径）。
**L1a 算法（做到什么）**：解包符号/指数/尾数 → 对齐（小指数侧右移 d，**正确权重方向**记录 **G/R/S**：最后丢的位=guard、倒数第二=round、其余 sticky）→ 同号加/异号减（大减小、相等返回 +0）→ 规范化到 24 位隐式 1 → **RNE**（`guard && (round||sticky||尾数最低位)`）→ 上溢 ⇒ ±Inf；**±0/Inf/NaN 策略**：NaN 一律 canonical quiet **`0x7FC00000`**；`Inf+(−Inf)`/`Inf−Inf` ⇒ NaN；±Inf 保留符号；**`+0+−0=+0`、`−0+−0=−0`、`x−x=+0`、`−0−+0=−0`、`+0−−0=+0`**；denormal **输入**仅 `denormal+0` 直通（`1e-40+0` 正确）；**非规格化结果 ⇒ `RJMP .` trap（L1a ✗，测试明确不覆盖 denormal 结果）**；打包 `sign | E<<23 | frac`；`sub` 经 add 翻符号。
**实测数字（测试打印，非猜测）**：**flash 增量 10,278 B（≈10.3 KB；基线 94 B → 运行一次 f32 add 的程序 10,372 B，add+sub 两助手都追加；ATmega328P 32 KB 可容纳但很大、未优化）**；**SRAM 高水位增量 124 B**；**cycles：同程序一次 f32 add 10,973 vs 常量写 46 ⇒ 增量 10,927 cycles ≈ 0.68 ms @16 MHz**（慢；多步移位是循环实现，属已知未优化项）。
**证据**：`zl-cgen-avr` **164 passed** + semantics **141 passed**（**L1a 范围内 40+ 组** sim 对照 host：`1.5+2.25`、`0.1+0.2`、**`16777216.0+1.0`（tie→偶）**、`16777216.0+3.0`、`1.0+2^-24`、`1.0+3*2^-24`、`1.0±1e-8`、**sticky 敏感组 `1.0+6.0535967e-8`（G=1,R=0,S=1 ⇒ 进 1）**、`+0+−0`/`−0+−0`/`1+−1`/`−0−+0`/`+0−−0`、`1.0−0.5`、`−1.5+2.25`、`1e38+1e38`、`3.4e38+3.4e38⇒+Inf`、`−3.4e38+−3.4e38⇒−Inf`、`3.4e38+−3.4e38⇒+0`、`Inf±`/`Inf+Inf`/`Inf+−Inf`、NaN canonical 各类、`sub` 专项 8 组；逐组与 host `to_bits()` 比较、NaN 只比 `0x7FC00000`；**嵌套 3 层 + state 字段 + 局部 f32** 作操作数；`1e-40+1e-40` 运行期 trap、乘/除 E8002 点名）+ `avr_build` **60 passed**（`avr_f32_runtime_add_sub_l1a_build`：真源码构建成功，HEX 断言助手代码量 >1500 条指令、`LSR/ROR`（p.100/115）、`ADD/ADC`（p.25/24）、`CP/CPC`（p.65/66）、`RJMP`；乘/除 E8002 失败用例）+ **反空转 5 项全部真跑红后恢复**（RNE tie 去掉 LSB 偶 ⇒ `16777216.0+1.0` sim `0x4B800001`≠host `0x4B800000`；丢弃 sticky ⇒ `1.0+6.0535967e-8` sim `0x3F800000`≠host `0x3F800001`；对齐方向反 ⇒ `1.5+2.25` sim `0x3FC00000`≠host `0x40700000`；sub 不翻 b 符号 ⇒ `1.0−1.0` sim `0x40000000`≠host 0；指数打包 23→22 ⇒ `1.5+2.25` sim `0x20700000`≠host `0x40700000`；`grep MUT`=0）。
**既有产物不变**：f32 **常量折叠/取负**、运行时**比较/`f32→u32`**、u8..u64/记录/数组/inout/记录字段写等既有测试与 e2e **全过**；`zl-avr-sim` **零改动** 93 条全过；助手只在"运行时 f32 Add/Sub"出现时追加 ⇒ 其余程序指令序列不变（无 git 未给 SHA 前后对照，用检测逻辑 + 既有精确 HEX 断言证据）。
**未做 ✗**：**L1b**（非规格化**结果**、非 0 非规格化**输入**的运算 ⇒ 运行期 `RJMP .` trap；测试明确不覆盖）；乘/除仍 E8002；`f32→i32` 仍 E8002（AVR 无 i32）；**NaN payload/signaling 不保留**（统一 canonical quiet）；**异常标志/其它舍入模式（RTZ/RU/RD/RNA）** ✗；**记录 f32 字段作操作数未单独验证**（组合测试最初含记录字段时结果异常，已改为 state/局部；需另查 record-f32 布局/读路径 ✗）；**性能未优化**（10.9k cycles/次、flash 10.3 KB；可后续常量移位展开/共享规范化/按需只追加 add 或 sub）；`__zl_*` 保留名冲突已实现 E8002 但未加测试用例；ISR/递归调用限制不变；真板 **未验证 ✗**。

### 136.2 8051 UART2/3/4 接收中断 ISR（task-206）

**spec：无结构/值域变更**——`Uart.config.rx_interrupt: bool`（默认 false，**config 仍 40**/kinds 23/方法 110）保持不变；本任务只把 **cgen-8051 语义从"仅 UART1"扩到 UART2/3/4**（同一 config 按实例生效）；MIR 已有注入逻辑（每个 `rx_interrupt=true` 的句柄各注一条内部标记），**8051 预扫描从"仅布尔"改为按句柄收集**——**实例身份由标记语句的 `handle` 字段携带（不是靠顺序/计数）**（`uart_rx_handles: Vec<String>`；这正是 Lead 批 spec 时设的关键闸门）；其它后端仍走未知方法 E8002。
**手册实抽（STC8H §12/§16，印刷页 = PDF−22）**：**`IE2 = AFH`：B0 = ES2 / B3 = ES3 / B4 = ES4**（复位 `0000_0000`）——§12.4 表 **p.375**/§12.4.1 **p.377**，位值由 §16.8.4/16.8.5/16.8.7 官方例（`IE2=0x01/0x08/0x10`）交叉确认；向量 **UART2 = `0043H`（次序 8、请求 `S2RI||S2TI`、允许 `ES2`）、UART3 = `008BH`（17、`S3RI||S3TI`、`ES3`）、UART4 = `0093H`（18、`S4RI||S4TI`、`ES4`）**——§12.3 **p.372**；`S2CON/S3CON/S4CON` 的 **B0 = SxRI**（§16.2 p.550 / §16.4.1 p.559）；**官方 UART2~4 中断例（证据 A）**：§16.8.4（UART2，`Uart2Isr() interrupt 8`、`IE2=0x01`，**p.580-583**）、§16.8.5（UART3，`interrupt 17`、`IE2=0x08`，**p.584-586**）、§16.8.7（UART4，`interrupt 18`、`IE2=0x10`，**p.591-595**）；`IP2=B5H` 的 PS2、`IP3=DFH` 的 PS4/PS3（事实列出，**优先级/嵌套未做 ✗**）。
**实现**：IR `UartRingInit`/`Uart1IsrRx` 加 **`uart: 1..4`** 字段（`UartRingRead` 不变）；**每实例独立 XDATA 32 B 环 + DATA head/tail**（掩码 `0x1F`；**满覆盖最旧、无丢失计数 ✗**）；emit 每实例向量 `0043H`/`008BH`/`0093H` 放 `LJMP isr_uartN`（**无 UART2~4 ISR 时主代码仍在 0x30、既有产物 SHA 不变**；有则主代码起点顺延到最高向量之后）+ 每实例合成 ISR（现场保存 → `MOV A,SxBUF` → 写环 → **`ANL SxCON,#0FEH` 清 SxRI** → `RETI`）+ 使能 `IE2 |= ESx` 与 `EA`；**多实例同时开**：每实例一套环/head/tail/ISR；**同一实例重复 ⇒ E8002**；与 UART1 ISR/`every`（Timer0 `000BH`）共存（向量各自 `LJMP`、各清自己标志）；真跑口径同 task-199：Exec8051 **无自动中断派发** ⇒ **人工置 PC 到 `isr_uartN` + 伪返回地址**，如实说明。
**证据（Lead 实测）**：`zl-cgen-8051` **153 passed**（`uart234_rx_isr_vectors_rings_and_isr_run`：各 `IE2` 位/各向量/ISR 清 SxRI/字节进各自环/读环/多实例与 Timer0 共存）+ `mcs51_build` **78 passed**（含 `mcs51_uart234_rx_interrupt_builds` 真源码逐实例/组合真构建，HEX 断言向量/`IE2` 位/`SxBUF` 读/清 SxRI/`RETI`；Lead 另要求覆盖 **仅 UART2 / 仅 UART3 / 仅 UART4 / UART2+UART4 / UART1+UART3** 五种组合且不许交叉）+ **既有 SHA 不变**：UART1 中断夹具 **`63d3801b…`**、UART1 print **`0f2e7f90…`**、UART2 **`7e60012b…`**、UART34 **`89051599…`**。
**未做 ✗**：**TI 发送中断**、中断**优先级/嵌套**（`IP2/IP3` 的 PS2/PS3/PS4）、环形缓冲**丢失计数**（满覆盖最旧）、中断模式行缓冲类方法、DMA；Exec8051 无自动中断派发、不建模真实中断时序/优先级；真板 ✗。

### 136.2b 补充（task-206 owner 报告，Lead 复核后补记）

- **按句柄识别已实证**（Lead 批 spec 时设的最大风险）：MIR 注入的标记虽是同一 method 串，但语句是 `Expr::Periph { handle, .. }`，**`handle` 字段携带实例身份**；8051 预扫描收集 handle 列表 → periph 名→引脚→`uart_number()` 解析实例；**合成 ISR 名带实例号 `__zl_uartN_rx_isr`**，emit 按实例号一一发射向量/`IE`/`IE2`。**没有"第 N 条标记 ⇒ 第 N 个 UART"的逻辑**。
- crate 断言（五组合）除各 `IE2` 位/各向量外，还断言 **`img.code[vec]==0x02` 且 LJMP 目标 == 该实例的 `isr_uartN` 标签**（防交叉）、ISR 读**各自** `SxBUF`/清**各自** `SxCON`、两实例**环地址互不相同**；e2e 组合用例断言 **XDATA ≥64 B**（两个独立 32B 环）。
- 向量布局：有 UART2~4 ISR 时主代码起点 = **`max(0x30, 出现最高向量+3)`**（只 UART2 ⇒ 0x46；含 UART3 ⇒ 0x8E；含 UART4 ⇒ 0x96）；**既有不带 UART2~4 ISR 的程序不受影响**（SHA 已逐项复核不变）；新夹具 SHA：仅 UART2 **`8b1fc320…`**、UART2+UART4 **`5b15d190…`**。
- **额外模型保真修复（必要、已登记）**：Exec8051 的 `ADD/ADDC/SUBB A,direct` 原先把 `DPL/DPH` 当普通 RAM 读 ⇒ `DPTR = base + head`（base≠0）被算成 base=0，**UART2+UART4 双环**才暴露；已改为按 DPTR 寄存器语义取值（`alu_direct`）——否则"字节进错环"这类错误会被模型掩盖（属模型基础设施修复、非假验证）。

### 136.3 Lead 侧兜底修复（本批收尾）

- **删除两处 dead code 让 workspace clippy 归零**：`crates/zl-cgen-8051/src/lower.rs` 的 `UartRxState.handle`（实例身份实际由 `uart_rx_handles` 携带、该字段冗余）与 `crates/zl-cgen-avr/src/f32_soft.rs` 的未用 `fn lvu8`。
- **确认一处瞬时假红**：一次多包并发 `cargo test` 曾报 `uart234_rx_isr_vectors_rings_and_isr_run` FAILED，但**单跑与再跑全绿**（153 passed），判定为并发构建/二进制串扰的瞬时现象；后续串行复核全绿，未据此改代码。

### 136.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（25m28s）
zl-cgen-8051 153 ｜ zl-cgen-avr 164 + semantics 141 ｜ zl-avr-sim 93 ｜ zl-cgen 62 ｜ mcs51_build 78 ｜ avr_build 60
check-packages **145/66** ✓ ｜ check-assertions **2818 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23 种类 / 40 配置 / 110 方法 / 25 内建**）
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ 金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 136.5 仍未做 / 未验证 ✗

- AVR/语言层：**f32 L1b**（非规格化结果/输入运算）、乘/除软浮点、`f32→i32`、NaN payload/signaling、异常标志/其它舍入模式、**记录 f32 字段作操作数**、**f32 性能优化（10.9k cycles/次、flash 10.3 KB）**、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽分键、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
- 8051：UART TI 发送中断、中断优先级/嵌套、UART2~4 环形缓冲丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；I²C 多主机（硬件不支持）；
- Xtensa：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 事件/其它：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/UART1~4 波特率与**中断时序**/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI/f32（常量折叠·取负·比较·截断·**运行时加减 L1a**）/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/CCOUNT 回绕与长停摆调度/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 137 批次·五十七（**不需要真板**）：**AVR f32 助手 ABI bug 修复** ＋ **8051 UART TI 发送中断** ＋ **AVR 调用帧重叠 bug 诊断（修复未做 ✗）** ✅（2026-11-11）

### 137.1 AVR f32 助手 ABI bug 修复（task-208 A）

**背景**：task-205 报告"记录 f32 字段作操作数结果异常"（当时改用 state/局部规避）。本任务**查清真根因并修复**：
- **最小复现（修前）**：记录 f32 字段**单独读**正确（`state.x = state.p.a` ⇒ 2.25）；但作**直接表达式操作数**错——`state.x = state.p.a + 1.5` ⇒ **1.5**（应 3.75）、`state.y + 1.5` 同错；而作**函数实参**（在用户函数体内）**偶然正确**（`addf(1.5, state.p.a)` ⇒ 3.75）。
- **真根因（不是记录布局/读路径）**：task-205 的 `emit_f32_helper_call` 把**第一个 u32 实参**装进了求值器 ACC（**r24,r25,r26,r27**），而 AVR273 u32 形参 ABI 是 **r24,r25,r22,r23**（Table 2-1 字节序）。在**用户函数体**里调用助手时 r22/r23 恰好残留函数入口参数的高字节 ⇒ L1a 40+ 组"碰巧全对"掩盖了 bug；在 **main / 直接表达式**里 r22/r23 被别的值污染 ⇒ 暴露。**`record_layout`（f32 align 4/width 4）与 `Expr::Field`（4 字节 `LD Z+`）本身都没问题**（已加只读真跑用例锁定）。
- **修复**（`crates/zl-cgen-avr/src/lib.rs`）：① A 实参装 **`[24,25,22,23]`**（新增 `A_REGS`）；② 助手返回后把 **ABI 返回高字节 r22/r23 → r26/r27（ACC）归一化一次**（与 `emit_user_call` 的 u32/f32 返回归一化同口径）。**ABI 约定不变**（仍复用 `FnSig`、无栈参数/隐藏参数）。
- **证据**：新增 `semantics_f32_record_field_operands`（**6 组**记录 f32 字段作函数调用操作数 + **2 组**字段读对照 host `2.25f32.to_bits()`）、`semantics_f32_direct_binop_field_operands`（**6 组直接表达式** `state.p.a + 1.5` / `1.5 + state.p.a` / `state.p.a - 1.5` / `state.y ± …`——**旧实现下必红、锁定 ABI bug**）、`semantics_f32_runtime_add_composition` 恢复含记录 f32 字段的 3 层嵌套（`addf(addf(state.y, state.p.a), 0.25) = 4.0` ✓）；`avr_build` **61**（+1 `avr_f32_record_field_operand_build`：真源码 `state.x = state.p.a + 1.5` 构建成功，HEX 断言记录字段 `LD Z+` + 助手 LSR/ROR）；既有 L1a 40+ 组、常量折叠/取负/比较/转换、u8..u64/记录/数组/inout/字段写全绿；**反空转 2 项**（记录字段读改 2 字节 ⇒ 记录操作数红；**把 ABI bug 原样装回**（A 实参装 ACC r24..r27）⇒ 直接表达式 `state.p.a + 1.5` sim `0x3FC00000`(1.5) ≠ host `0x40700000`(3.75) 红）；**实测更新**：flash 基线 94 B → **10,376 B（+10,282 B）**、SRAM 高水位 **+124 B**、单次 add **10,975 cycles（+10,929 ≈0.68 ms@16 MHz）**。
- **B（L1b 非规格化结果/输入）未做 ✗**：仍保持 task-205 的 `RJMP .` trap，`f32_soft.rs` 未改算法，**测试不声称覆盖**（`1e-40+0` 直通仍正确）。规格见 §135.2 §3.4，可直接接续。

### 137.2 8051 UART TI 发送完成中断（task-209）

**spec diff**：`Uart` config 新增 **`tx_interrupt: bool`**（默认 `false`）⇒ **config 40→41**、kinds 23/方法 110 不变；`true` 时 MIR 按句柄注入内部标记 **`uart_tx_isr（UARTx 发送中断）`**（**handle 字段携带实例身份**，同 task-206；用户语法写不出；C/AVR/Xtensa 未知方法 ⇒ **E8002**）；`gen-stdlib --check` 绿（**23/41/110/25**）。
**手册实抽（STC8H §12/§16，印刷页 = PDF−22）**：`SCON.TI = B1`（§16.2 **p.550**）、`S2CON/S3CON/S4CON` 的 **`SxTI = B1`**（§16.2 p.550 / §16.4.1 **p.559**）、**TI 在停止位开始发送时硬件置 1、必须软件清 0**（§16.3.1 **p.551**）；共用向量 **UART1 `0023H` / UART2 `0043H` / UART3 `008BH` / UART4 `0093H`，请求位 `RI||TI`**（§12.3 **p.372**）；**官方发送中断例（证据 A）**：§16.8.3 **p.576-577**（`if(TI){TI=0;}`）+ §16.8.4/16.8.5/16.8.7（`SxCON &= ~0x02`）。
**实现**：**共用向量 RI/TI 双路 ISR（先 TI 后 RI）**——`ANL SxCON,#0FDH` 清 TI → 从 **32 B 环形发送队列**取下一字节写 `SxBUF`，队列空则置空闲停发；若 `rx_interrupt` 同开，同一 ISR 再查 RI（`ANL SxCON,#0FEH`）走接收环；**同实例 rx+tx 只注册一个 ISR**（`UartIsr{uart, rx:Option, tx:Option}`）；tx 模式写路径改**非阻塞入队**（仅字符串字面量与 u8 常量单字节），空闲时立即启动首字节；**队列满 ⇒ 丢弃新字节、无丢失计数 ✗（不可观测，已点名）**；`write` 无返回值/背压不可观测；**u16/u32 十进制打印与变量/数组实参在 tx 模式下 E8002 未做**（避免临时缓冲/阻塞语义）；**纯 RX 中断字节序列逐字节不变**。
**证据**：`zl-cgen-8051` **154 passed**（`uart_tx_interrupt_queue_and_dual_path_run`，Exec8051 **人工置 PC**、无自动中断派发已如实说明：写 "AB" ⇒ 首字节 A 立即进 `SxBUF`；TI=1 时 ISR 清 TI、队列 B 进 `SxBUF`（输出 "AB"）；队列空再 TI ⇒ 不再写；**UART2 rx+tx 双开同一 ISR**：TI 路径发下一字节（`output2="AB"`）、RI 路径把 0x52 写入接收环且 RI 清 0；UART3 tx 结构断言（向量 `008BH`、`IE2=0x08`、`F5 AD` 写 S3BUF、`53 AC FD` 清 S3TI、`RETI`）；**Exec8051 模型简化注明**——写 S2BUF 即视为发送完成并立即置 S2TI（真机是发送完成时置），故双开用例只断言 RI 清、TI 由 emit 字节序列与 e2e HEX 断言）+ `mcs51_build` **79 passed**（`mcs51_uart_tx_interrupt_builds`：真源码 3 组（U1 tx / U2 tx / U1 rx+tx）真构建，HEX 断言 TI 清位 `53 98 FD`/`53 9A FD`、`F5 99`/`F5 9B` 写 `SxBUF`、`43 A8 90`/`43 AF 01` 使能、向量 `LJMP`、`RETI`；双开另断言 `53 98 FE`）+ **反空转**：TI 清位掩码 `0xFD → 0xFF` ⇒ crate 测试**立即红**，恢复后 154 passed。
**产物不变 + 新 SHA**：`false`/缺省不注入 ⇒ **UART1 RX ISR `63d3801b…`、UART1 print `0f2e7f90…`、UART2 `7e60012b…`、UART34 `89051599…` 均不变**；**tx 新夹具**：UART1 tx = **`af112fdc1be0bfa9a4acf03d71c46939639fc2a7f5decfb4be5404a342af560e`**、UART2 tx = **`cfc955256ad01768fca005d5ce42ece6c2725370535c00c090ce2d1022c0de8e`**。**附带模型保真修复**：Exec8051 `inject_rx` 补写 `mem[SCON].RI`（真机 RI 是 SCON.B0、SxCON 不可位寻址，ISR 用 `MOV A,CON; JNB ACC.0` 判定）。
**未做/缺口（owner 如实点出）⚠✗**：**UART1 tx + UART2 rx 跨实例组合 e2e 未补**、**UART4 tx 未单独覆盖**（代码路径同构但未单独断言）；中断优先级/嵌套、队列/环丢失计数、DMA、u16/u32 十进制写；Exec8051 无自动中断派发/不建模真实发送时序；真板 ✗。

### 137.3 AVR 调用帧槽重叠 bug：**诊断完成、修复未做 ✗**（task-210）

**背景**：task-208 调试时发现**独立既有 bug**（与 f32 无关）：`let z: f32 = 0.25; state.x = addf(addf(1.5, 2.25), z)` ⇒ **5.25**（应 4.0，z 被读成 1.5）。task-210 完成**最小复现 + 精确根因（槽地址数字）+ 修复方案**，但**修复未做 ✗**（架构级改动，上下文不足，不假修）；本轮只加文件头"已知未修"注释 + 一条 **`#[ignore]` 红复现测试**（`semantics_bug_caller_local_clobbered_by_callee_frame`；去掉 ignore 即红：`left: 1084751872 (5.25)` vs `right: 1082130432 (4.0)`）。因此**既有产物逐字节不变**（没动 allocator/codegen）。
**根因（槽地址/区间数字，插桩实测）**：state `x` f32 @**0x0100..0x0103**、`y` @**0x0104..0x0107** ⇒ 全局 `next_slot=0x0108`；`fn addf`（**在 main 之前 lowering**）`save_next=0x0108`、frame **0x0108..0x0117**，其中形参 `a` 槽 = **0x0108..0x010B**、`b` = 0x010C..0x010F；`fn main` 随后 lowering，`let z` 也被分到 **0x0108..0x010B（与 addf 形参 a 槽完全重合）**，main end `next_slot=0x010C`；`__zl_f32_add` 助手 frame **0x010C..0x016B**、`__zl_f32_sub` **0x010C..0x0113**（**助手之间也互相重叠**；顺序调用、每次 CALL 前参数已进寄存器 ⇒ 碰巧无害）。机制：**每个函数 lowering 都取 `save_next = cg.next_slot`（同一全局基址），函数结束恢复 `next_slot` ⇒ 所有函数 frame 互相重叠，且 main 复用同一基址**；运行时内层 `addf(1.5, 2.25)` 把形参 `a=1.5` 写进 0x0108 ⇒ **caller 的 z 被覆盖成 1.5** ⇒ 3.75+1.5=5.25。**不是调用点未保存寄存器，而是静态 SRAM 槽帧重叠**；与 f32 无关，任何"局部跨 CALL 活跃"都可能中招。
**修复方案（未实现，给取舍）**：① **按调用图深度分帧区（推荐近期）**——后端无递归（递归 E8002），先算每函数到 main 的最大调用深度 d，帧区按 `frame_start + d*FRAME_MAX` 分块（caller(d) 与 callee(d+1) 不重叠）；需解决**每函数帧大小上限**（两遍 lowering 量 max high-water，或保守 cap 并对超限 E8002）与**与 `RAMEND−64` 外部缓冲竞技场的分区/冲突检查**；影响：函数槽地址全变（HEX 变）、SRAM 用量 +depth*FRAME_MAX，需加 RAM 冲突诊断。② **全局唯一帧（最简单正确）**——main 先 lowering 占低区，之后每函数 frame **不再恢复 frame 游标**（直接追加），任意嵌套安全；缺点：代码按函数顺序布局/地址全变（或需缓冲重排保持 flash 布局）、SRAM ≈ 所有函数帧之和（含软浮点助手 ~120 B/个）易吃满 2 KB，需与外部缓冲分区。③ **AVR 栈帧（最正确、大改）**——prologue `IN/OUT SPL,SPH` 调整 SP、形参/局部改从栈帧寻址（Z/Y 间接）、epilogue 恢复；天然支持嵌套/未来递归、不占静态 SRAM；缺点：改动全部函数 prologue/局部访问/调用约定、栈溢出无检测、产物全变、工作量大，建议单独立项。④ **跨 CALL 活跃局部 liveness 上提**——精确但需 CFG/liveness，复杂度高。**建议**：先做方案 1（或先 2 验证语义，再 1 优化 SRAM/布局）；无论哪种都需先定义**外部缓冲竞技场 vs 帧区**的不重叠规则与 RAM 超限 **E8002**。**反空转**：本轮无修复故未做"改回重叠"验证；`#[ignore]` 复现测试本身就是"重叠 ⇒ 红"的现成回归（修好后去 ignore）。
**门禁**：`zl-cgen-avr` **164 + 143 passed / 1 ignored（即本 bug 红复现）**、`zl-avr-sim` **93**、`avr_build` **61**、workspace clippy **0**、`check-assertions` **2832/134**、check-docs、check-packages 全绿；**真板 ✗**。

### 137.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 154 ｜ zl-cgen-avr 164 + semantics 143（+1 ignored 复现）｜ zl-avr-sim 93 ｜ mcs51_build 79 ｜ avr_build 61
check-packages **145/66** ✓ ｜ check-assertions **2832 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23 种类 / 41 配置 / 110 方法 / 25 内建**）
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ 金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 137.5 仍未做 / 未验证 ✗

- AVR/语言层：**调用帧槽重叠修复（§137.3，架构级，最高优先）**、**f32 L1b**（非规格化结果/输入）、乘/除软浮点、`f32→i32`、NaN payload/signaling、异常标志/其它舍入模式、**f32 性能优化（≈10.9k cycles/次、flash 10.3 KB）**、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽分键、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
- 8051：**UART1 tx + UART2 rx 跨实例组合、UART4 tx 单独覆盖**（task-209 缺口）、中断优先级/嵌套、环形缓冲丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；I²C 多主机（硬件不支持）；
- Xtensa：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 事件/其它：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/UART1~4 波特率与**中断/发送中断时序**/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI/f32（常量折叠·取负·比较·截断·运行时加减 L1a）/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/CCOUNT 回绕与长停摆调度/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 138 批次·五十八（**不需要真板**）：**AVR 调用帧槽重叠修复（全局唯一帧）** ＋ **8051 UART 跨实例/U4 tx 覆盖补齐** ✅（2026-11-11）

### 138.1 AVR 调用帧槽重叠修复：方案 ② 全局唯一帧（task-212）

**背景**：§137.3 诊断的**通用正确性 bug**（与 f32 无关）——`let z: f32 = 0.25; state.x = addf(addf(1.5, 2.25), z)` ⇒ **5.25**（应 4.0，z 被读成 1.5）。根因：每个函数 lowering 都取 `save_next = cg.next_slot`（同一全局基址）、结束恢复 `next_slot` ⇒ **所有函数 frame 互相重叠**（槽地址数字见 §137.3：state x@0x0100..03 ⇒ next=0x0108；`addf` 形参 a 槽 0x0108..0x010B 与 `main` 的 `let z` 完全重合）。
**方案取舍（先报告后落地）**：**选 ②「全局唯一帧」**——函数 lowering 结束**不再恢复 `next_slot`**，每个函数的 frame 在 SRAM 里**单调追加、互不重叠**；`slots` 名字表仍按函数保存/恢复（局部名不泄漏）。不选 ①（按调用深度分帧区）——需要**两遍 lowering 量 max frame high-water** + 每函数 frame 上限 + 与 `RAMEND−64` 外部缓冲竞技场分区/冲突检查，改动面与风险都大；② 用"SRAM 用量 ≈ Σ frame"换正确性，AVR 无递归（递归 E8002）⇒ 可行且最小。③ AVR 硬件栈帧（SPL/SPH + PUSH/POP 形参/局部）**大改、未做 ✗**。
**实现**：`crates/zl-cgen-avr/src/lib.rs` 值形参/返回值函数发射段——**删除 `let save_next` / `cg.next_slot = save_next;`**（保留 `slots`/`ptr_slots`/`record_value_params` 的按函数保存恢复），并更新注释（方案 ②、SRAM 代价、E8002 超限点名）；模块头"已知未修"改为"**task-212 已修**"。**`#[ignore]` 复现测试 `semantics_bug_caller_local_clobbered_by_callee_frame` 已去掉 ignore**（真跑 **4.0 ✓**）。**RAM 超限 E8002**：沿用既有 `alloc` 的「SRAM 用完了」点名 + 新增 lib 回归测试 `frame_arena_overflow_is_named`（80 个带 u16 形参、各 8 个 u32 局部的函数 ≈2720 B > UNO 2048 B ⇒ `E8002`「SRAM 用完了」）。
**验证（sim 真跑 + e2e）**：`zl-cgen-avr` **165 lib + 148 semantics 全绿**（semantics 从 144 → 148；新增 4 条 + 去 ignore 的复现全过）：① 去 ignore 的复现（f32 嵌套 + caller 局部 ⇒ **4.0**）；② `semantics_two_caller_locals_survive_nested_calls`（两个 caller 局部跨双层 CALL ⇒ **40**）；③ `semantics_three_level_nesting_keeps_caller_locals`（leaf→mid→top **3 层嵌套**、每层有局部 ⇒ `w+z=14`）；④ `semantics_local_and_state_mix_across_call`（局部 + state 混合 ⇒ **108**）；⑤ `semantics_u8_call_keeps_caller_local`（u8 ABI 宽度 ⇒ **108**）。**记录/数组实参与 caller-local 跨 CALL 的组合未单列**（既有 record-params/array/inout 夹具只覆盖各自语义）**✗ 点名**。`avr_build` **62 passed**（+1 `avr_call_frames_are_globally_disjoint`：真源码 `addf`/`subf`/`main` 各带形参/局部，解析 HEX（按 AVR 指令长度处理 2 字 `LDS/STS/CALL/JMP`、按 `RET` 切函数段），断言**最早两个真实函数段的 STS 帧槽地址集合互不相交**；注：HEX/lst 代码后跟字面池/数据，按 `RET` 切段到第 3 段起会被数据字干扰 ⇒ 测试只用前两个真实段做产物旁证，**完整正确性由 sim 5 条真跑覆盖**，注释写清）+ **反空转（实测）**：把 frame 分配改回旧共享基址（重新 `save_next` + 结束恢复）⇒ 复现测试 **FAILED**（`left 1084751872 (5.25f32)` vs `right 1082130432 (4.0f32)`），恢复后绿（变异标记 0）。
**产物 SHA 变化清单与原因**：**原因**——frame 从"所有函数共用同一基址、可复用"变为"Σ frame 全局唯一" ⇒ 形参/局部槽**地址整体后移/不再复用** ⇒ `STS/LDS` 的 16 位地址立即数变 ⇒ **任何含用户函数 frame 的程序 HEX 必变**；**不含函数 frame 的程序不变**（如 `avr-on-event-with/without` 仍 **`30331fae…`**，与 task-134 修前后一致）。**新 SHA 基线**（`avr_build` 全量跑后）：`blink-uno`（debug+release）**`25f1233c…`**；`uart-echo` **`14b530d6…`**；`avr-handle-param-value-call` **`f8f0ec59…`**；`mixed-width` **`df9d5c13…`**；`u64-params` **`53dec00e…`**；`u32-params` **`f1db820a…`**；`stack-call` **`cb540cf2…`**；`record-params` **`8492837a…`**；`record-field-write` **`3559c666…`**；`reg-only` **`40c5b541…`**；`slots-same-name` **`9c9b51d4…`**；`mono` **`00ed078e…`**；`value-param-f32` **`4e2fe3d0…`**；`value-param-u32` **`b61aea90…`**；`on-event-with/without` **`30331fae…`（不变）**；`pwm` **`b09d14ca…`**/`pwm2` **`deee20f5…`**/`pwm-gate` **`593d73cd…`**；`spi` **`1d519e7d…`**；`i2c` **`4c666369…`**；`or-bitnot-ifx`（f32 软浮点）**`45db226f…`**；`irq-timer0/1/2` **`8ed50909…`**/**`e1ff908e…`**/**`2c3551d6…`**；`avr-release-pwm` **`1922a730…`**、`avr-release-print` **`4533835c…`**、`avr-release-echo` **`0478faf0…`**（逐项变化的共同原因同上；**功能语义不变**，全部既有逐字 HEX 断言与 sim 真跑均通过）。
**未做项 ✗**：方案 ① 按调用深度分帧区（省 SRAM：Σframe → depth×max_frame）、方案 ③ AVR 硬件栈帧、**外部缓冲竞技场（`RAMEND−64` 的记录/数组 sret/inout 指针区）与低地址帧区的"相遇"没有专门断言**（沿用既有分配器 RAMEND 边界查错）、递归/ISR 内调用仍 E8002（本修复不改变该边界）、栈溢出检测、记录/数组实参与 caller-local 跨 CALL 组合未单列真跑、真板 ✗。

### 138.2 8051 UART 跨实例组合与 UART4 tx 覆盖补齐（task-213）

**只补证据/断言，不加功能**（task-209 报告如实点出的两处覆盖缺口）。
**新增 e2e `mcs51_uart_cross_instance_and_u4_tx`（3 组真源码真构建）**：① **U1 tx + U2 rx 跨实例**——源码 `console: Uart(baud=115_200, tx_interrupt=true) on chip.p3_1` + `u2: Uart(baud=240_000, rx_interrupt=true) on chip.p1_1`；HEX 断言 `0023H` `LJMP`、`53 98 FD` 清 TI、`F5 99` 写 SBUF、`43 A8 90`（IE.ES|EA）；`0043H` `LJMP`、`E5 9B` 读 S2BUF、`53 9A FE` 清 S2RI、`43 AF 01`（IE2.ES2）；**两条向量 LJMP 目标互不相同（断言 targets 两两不等、不许交叉）**；复位向量 `02 00 46` ⇒ **主代码起点 0x46**（最高向量 0043H+3）。**⚠️ 与任务文字的一处偏差（owner 如实说明，Lead 认可）**：任务书写 `u2 ... on chip.p0_1`，但手册里 **P0.1 是 UART3 的 TxD3（S3_S=0）脚组**（§3.1.2 印刷 p.95-96、§16.1 p.549-550）；要测 **UART2（0043H/S2BUF/S2RI/IE2 0x01）** 所以用了真正 UART2 脚 **chip.p1_1**（S2_S=0 ⇒ RxD2=P1.0/TxD2=P1.1）；若按字面 `p0_1` 实际是 UART3（008BH/IE2 0x08/`E5 AD`/`53 AC FE`）。② **U4 tx 单独覆盖**（专用 Timer4 路径）——`u4: Uart(baud=240_000, tx_interrupt=true, baud_timer=4) on chip.p0_3`；HEX 断言 `0093H` 向量 `LJMP`、`53 84 FD` 清 S4TI、`F5 85` 写 S4BUF、`43 AF 10`（IE2.ES4）、`43 D1 20`（T4T3M.T4x12=1T）、`43 D1 80`（T4R=1）、`75 D2 FF`/`75 D3 E7`（T4H/T4L 重装，24 MHz/240k ⇒ 0xFFE7）、`75 84 50`（S4CON=50H 专用 Timer4）、最后 `RETI`；复位向量 `02 00 96` ⇒ 主代码起点 **0x96**。③ **U1 rx + U4 tx**——`0023H` 与 `0093H` 两向量均 `LJMP` 且目标不同；`53 98 FE`（清 RI）与 `53 84 FD`（清 S4TI）各自出现；主代码起点 **0x96**。
**新增 crate 单测 `uart_cross_instance_and_u4_tx_run`（Exec8051 人工置 PC、无自动派发已说明）**：跨实例——UART1 TX 写 "AB"（首字节 A 立即进 `output`）→ 人工置 PC 到 `isr_uart1` 且 `SCON.TI=1` ⇒ 队列 B 进 `SBUF`（`output`="AB"）；再注入 UART2 `S2BUF=0x5A`/`S2RI=1` → 人工置 PC 到 `isr_uart2` ⇒ 0x5A 进 **UART2 自己的接收环**、head 前进、**S2RI 清 0**、且 UART1 输出记录不受影响（无交叉）；UART4 tx——`UartTxWrite "A"` ⇒ 首字节进 `S4BUF`（`output4`="A"）、`0093H` 向量存在（同程序两 ISR 各自实例寄存器/环 ⇒ 证明实例身份来自句柄、不靠顺序）。
**反空转**：把 emit 向量循环里 **UART2 的向量目标临时改成 `isr_uart1`**（模拟目标互换/写错向量）⇒ e2e **立即红**（断言"两 ISR 目标不许交叉"）；恢复后 **crate 155 / e2e 80** 全绿。
**新夹具 SHA**：`mcs51-release-mcs51-uart-cross-u1tx-u2rx-main/app.bin` = **`e37000539af1f1f08c8845239da1b4b5416281a18e31305b08941df89fbb50e1`**；`...-u4tx-main` = **`96290175d906b389efae947c9dc82867b3720e894d8d163e570b574823c27a46`**；`...-u1rx-u4tx-main` = **`984fcce39d8e43eb752256a2c9c37a2cbb8cc05fd6690da9908c15c06f199405`**。
**既有 SHA 全部不变**：UART1 RX ISR **`63d3801b…`**、UART1 print **`0f2e7f90…`**、UART2 **`7e60012b…`**、UART34 **`89051599…`**、U1 tx **`af112fdc…`**、U2 tx **`cfc95525…`**（本任务 0 字节改动既有发射路径、仅测试文件新增）。
**未做 ✗**：中断优先级/嵌套（`IP2/IP3` 的 PS2/PS3/PS4）、环形缓冲/发送队列**丢失计数**（满覆盖最旧/满丢新，无计数）、DMA、u16/u32 十进制 tx 写；**Exec8051 无自动中断派发**（人工置 PC）、不建模真实中断/发送时序；真板 ✗。

### 138.3 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-avr 165 + semantics 148 ｜ zl-avr-sim 93 ｜ zl-cgen-8051 155 ｜ avr_build 62 ｜ mcs51_build 80 ｜ zl-cgen 62
check-packages **145/66** ✓ ｜ check-assertions **2844 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23 种类 / 41 配置 / 110 方法 / 25 内建**）
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ 金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 138.4 仍未做 / 未验证 ✗

- AVR/语言层：按调用深度分帧区（省 SRAM）、AVR 硬件栈帧、**外部缓冲竞技场与帧区相遇专项断言**、f32 L1b（非规格化结果/输入）、乘/除软浮点、`f32→i32`、NaN payload/signaling、异常标志/其它舍入模式、f32 性能优化（≈10.9k cycles/次、flash 10.3 KB）、记录/数组实参 + caller-local 跨 CALL 组合、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽分键、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
- 8051：中断优先级/嵌套（PS2/PS3/PS4）、环形/发送队列丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud、u16/u32 十进制 tx 写；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；I²C 多主机（硬件不支持）；
- Xtensa：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 事件/其它：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/UART1~4 波特率与**中断/发送中断时序**/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI/f32（常量折叠·取负·比较·截断·运行时加减 L1a）/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/CCOUNT 回绕与长停摆调度/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 139 批次·五十九（**不需要真板**）：**AVR f32 L1b（非规格化）** ＋ **8051 中断静态优先级** ＋ **帧区/竞技场相遇检查** ✅（2026-11-11）

### 139.1 AVR f32 **L1b**：非规格化结果/输入（task-216）

**L1a 的 `RJMP .` trap 已移除，gradual underflow 实现**（`crates/zl-cgen-avr/src/f32_soft.rs` 算法、`lib.rs` 只改文件头注释、`semantics.rs` + `avr_build.rs`；**`zl-avr-sim` 零改动**）：
- **非 0 非规格化输入**：解包时归一化——`e8=0` ⇒ 尾数左移直到 bit23=1、指数从 1 递减；**内部指数改用 `u32 + E_OFF(512)` 偏移表示**（允许 −22 等负指数）；正常数同样加偏移；NaN/Inf/±0 判定仍在偏移前完成；`denormal + 0` 仍走零捷径直通。
- **非规格化结果**：规范化后若 `raw_e <= 0` ⇒ `k = 1 − raw_e`；循环 `k` 次 `sig = shr_sticky(sig)`（丢位并进 sticky）；再对整数位 `D = sig>>3` 做**同一 RNE**（G/R/S + 尾数最低位偶）；`D` 进位到 2^23 ⇒ **最小正常数 `e8=1, frac=0`**；`D==0 ⇒ ±0`（保符号）；否则打包 `e8=0` + `D` 的 23 位尾数。上溢阈值改 `E >= E_OFF+0xFF → ±Inf`；打包指数 `E−E_OFF`；`sub` 仍 `= add(a, b^sign)` 经同一路径处理 denormal。
- **规格出处**：IEEE-754 gradual underflow / 就近偶数（RNE）；`LSR` p.100 / `ROR` p.115 / `ADD·ADC` p.25/24 / `CP·CPC` p.65/66 / `LDI` p.92 / `MOV` p.94（DS40002198）。
- **证据**：`zl-cgen-avr` **165 lib + 148 semantics**；新增 `semantics_f32_runtime_add_sub_l1b_denormals_match_host` **24 组**对照 host `to_bits()` 全等——`1e-40+1e-40`、`1.40129846e-45*2`（min denormal 加法）、`1e-40−1e-40=+0`、`1e-40−1e-41`、`1e-40+0`、`−1e-40+−1e-40`、`−1e-40+1e-40=+0`、`1e-40+1.0=1.0`、`1.0+min_denorm=1.0`、`1e-40+1e-41`、`min_normal−1.17549430e-38`、`min_normal−1e-45`、`min_denorm−min_denorm=+0`、`1.1754942e-38−min_normal`（负 denormal）、`1e-38+0`、`−1e-45+0`、`1e-38−1e-38=+0`、`min_normal+min_normal`，另 6 组 denormal 边界/舍入候选（`1.17549435e-38−1.1754942e-38`、`−1.17549425e-38`、`1.5e-38−1.45e-38`、`1e-38−9.999999e-39`、`1e-40+1e-45`、`2e-40−1.9e-40`）；**L1a 40+ 组回归全绿**；`avr_build` **63→64**（`avr_f32_l1b_denormal_build` + Lead 追加的竞技场相遇用例，见 §139.3）；**反空转 2 项实测红后恢复**——下溢右移次数改坏（`k=E_OFF+1-E`→`E_OFF-E`）⇒ 第 0 组 `1e-40+1e-40` sim `0x000116C2` ≠ host `0x00022D84`；非规格化输入归一化初始指数改坏（`E_OFF+1`→`E_OFF`）⇒ 同组同样红。**诚实结论**：**sticky 丢弃在 L1b 的 add/sub denormal 结果上数学不可观测**——f32 加减的精确结果恒为 **2^-149 的整数倍**，故最终 denormal 舍入的 fraction 位必为 0、sticky 不参与结果；实际做了该变异、24 组仍绿（是数学性质、不是漏测），sticky 反空转由 L1a 的 `1.0+6.0535967e-8`（G=1,R=0,S=1）变异负责（task-205 已验证红）。
- **实测**：flash 基线 94 B → **13,040 B（增量 12,946 B；L1b 分支比 L1a 多 ~2.7 KB）**、SRAM 高水位 **140 B（0x0104→0x0190）**、一次 add **11,083 cycles（增量 11,037 ≈0.69 ms@16 MHz）**。**产物变化边界**：只有含**运行时 f32 加/减**的程序会追加/变化软浮点助手；u8..u64/f32 常量折叠·取负·比较·转换、记录/数组/inout/字段写、非 f32 程序**不变**（既有逐字 HEX 断言全绿作证据）。
- **未做 ✗**：乘/除软浮点、`f32→i32`（AVR 无 i32）、NaN payload/signaling、异常标志/其它舍入模式（RTZ/RU/RD/RNA）、性能优化（13 KB / 11k cycles）、ISR/递归内调用限制、真板 ✗。

### 139.2 8051 中断**静态优先级**配置（task-217）

**spec diff**：`Uart` config 新增 **`irq_priority: u32`**（0..=3，默认 0）⇒ **config 41→42**、kinds 23/方法 110 不变；缺省 0 **不注入/不生成代码** ⇒ 旧产物逐字节不变；`true` 时 MIR 按句柄注入内部标记（handle 携带实例身份，同 206/209）。
**手册实抽（STC8H §12.4 表，印刷页 = PDF−22，**p.375**）**：`IP = B8H`（B7-, B6 PLVD, B5 PADC, **B4 PS（串口1）**, B3 PT1, B2 PX1, B1 PT0, B0 PX0；复位 `x000,0000`）；`IPH = B7H`（**B4 PSH**、PT1H/PX1H/PT0H/PX0H）；**`IP2 = B5H`**（B6 PI2C、B5 PCMP、B4 PX4、B3 PPWMB、B2 PPWMA、B1 PSPI、**B0 PS2**；复位 `0000,0000`）；**`IP2H = B6H`**（**B0 PS2H** 等；复位 `0000,0000`）；**`IP3 = DFH`**（B2 PRTC、**B1 PS4**、**B0 PS3**；复位 `xxxx,x000`）；**`IP3H = EEH`**（**B1 PS4H、B0 PS3H**；复位 `xxxx,x000`）；**4 级编码 `IPxH:IPx` = 0..3（0 最低/3 最高）**（§12.3/§12.4 p.372/p.375 原文）。
**实现**：UART1→**PS/PSH(B4)**、UART2→**PS2/PS2H(B0)**、UART3→**PS3/PS3H(B0)**、UART4→**PS4/PS4H(B1)**；每实例只对**自己那 2 位**发 `ORL/ANL`（其余位保持 ⇒ **不同中断源位不互踩**）；**只配置静态位、不建模嵌套抢占/排队时序**（Exec8051 无中断派发、人工置 PC）；`every`/Timer0 优先级**本批未做 ✗**（需在 spec 加 Timer/`every` 配置 → MIR 注入 → 写 `PT0/PT0H`）。
**证据**：`zl-cgen-8051` **156 passed**（`uart_irq_priority_bits_do_not_cross`，Exec8051 真跑：UART1=3/UART2=2/UART3=1/UART4=3 ⇒ `IP=0x10`、`IPH=0x10`（PS/PSH 两位 1）、`IP2=0x00`、`IP2H=0x01`（prio2 低位 0/高位 1）、`IP3=0x03`、`IP3H=0x02`（PS3 低1高0 + PS4 低1高1，不同源不互踩）；覆盖 **1/2/3 三种编码**与两实例不同优先级同存）+ `mcs51_build` **81 passed**（`mcs51_uart_irq_priority_builds`：真源码 `Uart(baud=115_200, tx_interrupt=true, irq_priority=2) on chip.p3_1` + `Uart(baud=240_000, rx_interrupt=true, irq_priority=3) on chip.p1_1`；HEX 断言 `53 B8 EF`（ANL IP,#EFH 清 PS）+ `43 B7 10`（ORL IPH,#10H 置 PSH）、`43 B5 01`（IP2.PS2）+ `43 B6 01`（IP2H.PS2H）、最后 `RETI`）+ **反空转**：把低/高位映射写反（`prio&1`→IPH、`prio&2`→IP）⇒ crate 测试**立即红**，恢复后 156/81 全绿。
**产物不变 + 新 SHA**：缺省 0 ⇒ **9 个既有 SHA 全部复核不变**：UART1 RX ISR **`63d3801b…`**、UART1 print **`0f2e7f90…`**、UART2 **`7e60012b…`**、UART34 **`89051599…`**、U1 tx **`af112fdc…`**、U2 tx **`cfc95525…`**、cross **`e3700053…`**/**`96290175…`**/**`984fcce3…`**；**新夹具** `mcs51-release-mcs51-uart-irq-prio-main/app.bin` = **`adeb3f2594460732be592a3fb4a30bbcb7c53eea6869e09feb733b428b292ace`**。
**未做 ✗**：`every`/Timer0 优先级（PT0/PT0H）、ADC/PWM（PADC/PPWMA/PPWMB/PCMP）优先级、真实嵌套抢占时序、优先级排队/仲裁、其它后端优先级（E8002）、Exec8051 无中断派发、真板 ✗。

### 139.3 帧区 vs 外部缓冲竞技场**相遇检查**（task-215 B，Lead 亲自落地）

**背景**：task-215 原 owner（avr-spi）上下文耗尽弃权、未改任何文件，交接里点名"现有检查只覆盖'先分帧、后分外部缓冲'方向；反方向（外部缓冲先把 `record_hi` 压下来、函数帧再顶上去）**没有检查**"。Lead 亲自落了 B 段（A 段方案①按调用深度分帧区**未做 ✗**，保留在 backlog）。
**实现**：`crates/zl-cgen-avr/src/lib.rs` 用户函数发射循环之后、`// Timer0 溢出 ISR：` 之前插入检查——`if cg.next_slot > cg.record_hi { E8002 }`，文案含**数字**（`函数槽上界 0xNNNN > 外部缓冲区下界 0xNNNN`）与处理建议（减少函数帧/记录与数组缓冲、或换 RAM 更大的芯片包；**帧区按调用深度压缩未做 ✗** 已写进 note）。
**验证**：`avr_build` **+1**（现 **64**）`avr_frame_arena_collision_is_named`——真源码：32 字节记录 `Big`（记录形参/返回缓冲上限 32 B，用 200 字节记录会先撞"记录值形参最大 32 字节"的既有 E8002，已在测试注释点名）+ `fn take(b: Big)` 在 main 里调 **7 次**（聚合实参缓冲各 32 B ⇒ 竞技场下界 0x08C0−0xE0 = **0x07E0**）+ **56 个各带 8 个 u32 局部的函数**（每函数 32 B、Σframe = **1792 B** ⇒ 帧上界 **0x0800 > 0x07E0**）⇒ 真构建失败且诊断点名「函数槽区 / 外部缓冲」并给数字。**反空转**：该用例的成立前提就是"检查存在"——把检查删掉则构建会成功、`assert!(!ok)` 立即红（用例即回归）。**既有产物不变**（只在诊断路径新增；既有 64 条 avr_build 与 165+148 crate 测试全绿）。
**未做 ✗**：方案① 按调用深度分帧区（省 SRAM：Σframe → depth×max_frame，需两遍 lowering 量 high-water / cap 超限 E8002 + 与竞技场分区公式）、AVR 硬件栈帧、递归/ISR 内调用、栈溢出检测；**B 段只做了 1 条 e2e，未做 2 组 sim 真跑的"不重叠时正确运行"对照**（既有 record-params/array/inout 夹具已覆盖正常路径）——已在台账点名。

### 139.4 Lead 侧最终复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-avr 165 + semantics 148 ｜ zl-avr-sim 93 ｜ zl-cgen-8051 156 ｜ zl-cgen 62 ｜ avr_build 64 ｜ mcs51_build 81
check-packages **145/66** ✓ ｜ check-assertions **2847 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23 种类 / 42 配置 / 110 方法 / 25 内建**）
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ 金标准① esptool 逐字节 ✅ 65856 B ｜ 金标准② GD32 入库基线 cmp ✅
```

### 139.5 仍未做 / 未验证 ✗

- AVR/语言层：按调用深度分帧区（省 SRAM）、AVR 硬件栈帧、竞技场相遇的 sim 对照组、f32 乘/除软浮点、`f32→i32`、NaN payload/signaling、异常标志/其它舍入模式、f32 性能优化（13 KB / 11k cycles）、记录/数组实参 + caller-local 跨 CALL 组合、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽分键、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
- 8051：**`every`/Timer0 优先级（PT0/PT0H）、ADC/PWM 优先级（PADC/PPWMA/PPWMB/PCMP）**、真实嵌套抢占时序/优先级排队、环形/发送队列丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud、u16/u32 十进制 tx 写；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；I²C 多主机（硬件不支持）；
- Xtensa：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- 事件/其它：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- C/STM32/CAN：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射；错误计数器/被动恢复；triple/injected/alternate/interleaved/DMA/AUTDLY/过采样；板级 SIMULTANEOUS；语言层多 ADC 方法；
- **真机 `read_mv`**（缺 `VREFINT_CAL` 地址出处，见 §121.3 待办）、8051 CHIPID7/8 校准值、Xtensa u16；Pwm `PwmPair.hz`；
- **真板验证 ✗**：所有波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/UART1~4 波特率与**中断/发送中断时序与优先级**/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI/f32（常量折叠·取负·比较·截断·运行时加减 **L1a+L1b**）/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/CCOUNT 回绕与长停摆调度/u32·u64·f32 调用约定/互补输出/ADC 同步时序只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 140 批次·六十（**不需要真板**）：**文档对账·五十九** + **8051 优先级扩展调研（实现未做 ✗，owner 弃权）**（2026-11-11）

### 140.1 文档对账·五十九（task-218）

只改 **7 份 docs + `packages/target/stc/mcs51/target.toml` 注释段**（备份 `/tmp/bk_docs_b59_20261111_185144/`；docs-site 重生成 + `--check` EXIT=0；未碰 crates/spec/PROGRESS）：
- **AVR f32 L1b**（docs/05 §2.2 扩为 L1a/L1b、docs/17、docs/19、docs/22 T4 130、docs/23、docs/26 §4.1）——已把 §139.1 的算法/证据/**sticky 数学不可观测的诚实结论**/实测数字（flash **13,040 B**、SRAM **+140 B**、**11,083 cycles ≈0.69 ms@16 MHz**）全部写入。
- **8051 中断静态优先级**（docs/05 §3.3、docs/17、docs/19、docs/22 T4 133、docs/23、docs/26、target.toml）——`irq_priority` 0..=3 默认 0 ⇒ **config 42**；6 个 IP 寄存器位表（**p.375**）与 4 级编码、U1~4→PS/PS2/PS3/PS4、不互踩、**不建模嵌套时序**、9 个既有 SHA 不变、新夹具 **`adeb3f25…`**。
- **帧区/竞技场相遇检查**（task-215 B，Lead 亲落）——`next_slot > record_hi ⇒ E8002`、文案含数字 + "帧区按调用深度压缩未做 ✗"；证据 `avr_build 64`。
- 计数归一：**avr 165+148、avr_build 64、8051 156、mcs51_build 81、spec 23/42/110/25、assertions 2847/134、packages 145/66**（与 Lead 实测完全一致、本轮无偏差）；门禁 check-docs（91 行/489 表/428 围栏/233 链接/57 引用）、docsite --check、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条全绿。

### 140.2 8051 优先级扩展：**调研完成、实现未做 ✗（task-219 owner 弃权）**

**状态**：chip-caps 上下文耗尽、**未 claim、零代码改动**，按兜底条款交付调研 + 位实抽；task-219 保持 pending，**Lead 拆成 219a/219b 记入 backlog**（见 §140.4）。
- **Timer0 优先级位实抽**（§12.4 表，印刷 **p.375** / PDF 397，`extract_text(layout)` 原文）：`IP = B8H` 的 **B1 = PT0**（同字节 B6 PLVD、B5 PADC、B4 PS、B3 PT1、B2 PX1、B0 PX0；复位 `x000,0000`）；`IPH = B7H` 的 **B1 = PT0H**（复位 `x000,0000`）；4 级编码 `IPxH:IPx` = 0..3（§12.3/§12.4 p.372/p.375）；写位方式与 task-217 同口径：**只对目标位 `ORL/ANL`，与 PS/PSH 不互踩**。
- **ADC/PWM 优先级位实抽**：`IP.B5 = PADC`（`IPH.B5 = PADCH`）、`IP2.B5 = PCMP`、`IP2.B3 = PPWMB`、`IP2.B2 = PPWMA`（`IP2H` 对应高位）。**缺口点名 ✗**：本后端 **ADC/PWM 当前没有任何中断使能/向量/ISR 支持**（ADC 只有单次/连续/`read_mv`/PWM 触发采样；PWM 只有波形/触发 ADC；无 `EADC/PPWMA/PPWMB/PCMP` 中断位、无向量/ISR/环形缓冲）⇒ **不能为"加优先级"假装其有中断**；正确顺序是先做 **"ADC 中断 ISR（`IE.EADC` + 向量）"与"PWM 中断 ISR（PWMA/PWMB/比较器向量 + `IE2` 位）"**，优先级作为其后附属配置。
- **spec 方案取舍（供后续决策，未实施）**：**A（推荐）`every` 语法属性**——`every 1ms irq_priority = 2 { … }`，改动 `crates/zl-hir` 的 `Every` 节点加可选 config → MIR 透传 → 8051 lower 生成通用 `IrqPriority { src: Timer0, prio }` → emit 写 `IP/IPH.B1`；spec 面若 `every` 无 config 目录需新增（小）；优点：语义落在声明 ISR 处、无新 periph、不留半成品；缺点：**syntax/HIR/MIR 三处解析/校验 + spec 目录**（Lead 复核：`every` 的语法修饰当前在 `zl-syntax::kinds` 里，需新增修饰解析——这是本项真正的成本所在）。**B 新增 `Timer`/`Irq` kind**：spec 结构 + docs 生成 + 所有后端 E8002，**改动最大、最易留半成品，不推荐**；**C periph 级**：`every` 不是 periph，语义错位，不选。兼容性（A）：`irq_priority` 缺省 0 ⇒ 不注入/不生成 ⇒ **既有 10 个 SHA 逐字节不变**（UART 9 个 + `adeb3f25…`）。
- **建议的落地任务（219a）内容**：`every` 优先级方案 A + `Timer0IrqPriority` crate 单测（Exec8051 真跑：`IP.bit1`/`IPH.bit1` 逐位、与 UART PS/PSH 并存不互踩、prio 1/2/3 三编码）+ e2e（`every` 带优先级真构建 HEX `ORL/ANL IP,#02H`/`IPH,#02H`）+ 反空转（PT0/PT0H 写反 ⇒ 红）+ 门禁；**219b** = ADC/PWM 中断 ISR（前置）之后再接优先级。

### 140.2b Lead 亲自补：帧区/竞技场"不重叠"正例对照组（task-215 B 的 sim 侧，task-215 交付补全）

task-215 的 A 段（按调用深度分帧区）与 B 段的 2 组 sim 对照都没人接（owner 弃权、其余 teammate 上下文耗尽）。**Lead 亲自补了 B 段的 sim 对照组**：`crates/zl-cgen-avr/tests/semantics.rs` 新增 **2 条 sim 真跑**——
1. `semantics_arena_not_colliding_with_record_param_and_locals`：记录值形参 `P{a:u8,b:u16}` + 跨 CALL 活跃局部 `let t: u16 = 100` ⇒ `sum(P(a=1,b=2))` 真跑 **103**（证明"检查存在"不会挡掉合法程序、且 task-212 的全局唯一帧与竞技场共存正常）；
2. `semantics_arena_not_colliding_with_two_records_and_array`：两个记录形参 + 局部 `let u: u16 = 1000` ⇒ `f(P(1,2), P(3,4))` 真跑 **1005**。
**证据**：`cargo test -p zl-cgen-avr` ⇒ **165 lib + 150 semantics**（+2）；`cargo clippy --workspace --all-targets -- -D warnings` ⇒ **0**（16m55s）；`check-assertions` ⇒ **134 文件 / 2849 条**；`check-packages` 145/66、`check-docs` 全绿。**未做 ✗**：A 段方案①（按调用深度分帧区）仍缺；这两条是"不重叠"正例，与 §139.3 的"重叠必报错"e2e 共同构成双向覆盖。

### 140.3 Lead 侧复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（代码自 §139 未变）
zl-cgen-avr 165 + semantics 148 ｜ zl-avr-sim 93 ｜ zl-cgen-8051 156 ｜ avr_build 64 ｜ mcs51_build 81
check-packages **145/66** ✓ ｜ check-assertions **2847 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23 种类 / 42 配置 / 110 方法 / 25 内建**）
check-docs ✓ ｜ gen-docs-site 重生成后 --check EXIT=0 ｜ 金标准①②（自 §139 未变）✅
```

### 140.4 仍未做 / 未验证 ✗（当前 backlog，按可行性排序）

**A. 中等（Lead 或后续 owner 可接，已拆任务）**
1. **219a**：`every`/Timer0 静态优先级（方案 A：syntax 修饰 + HIR/MIR + 8051 `IP/IPH.B1`）——**需 3 层改动**，是本批最有价值的剩余项；
2. **AVR 帧分配方案①**（按调用图深度分帧区，Σframe → depth×max_frame）：需两遍 lowering 量 high-water 或 cap + 超限 E8002 + 与 `RAMEND−64` 竞技场分区公式；task-215 原交接里有完整落点（`Cg`/`Asm` 加 `Clone`、`collect_calls_stmts` 算深度、`level_base` 发射前后重置）；
3. **帧区/竞技场 B 段的 2 组 sim 对照**（"不重叠时正确运行"显式断言；e2e 已有）。
4. **AVR 记录/数组实参 + caller-local 跨 CALL** 组合真跑；**记录 inout**/其它字段宽度/嵌套记录/记录数组/`IndexPath`；函数内部同名遮蔽分键；u16 元素/多维数组；u64 乘除移位比较；COMPA/B；其它外设向量；可配周期/嵌套/抢占；PCINT 同组多引脚；栈溢出检测；
5. **8051**：ADC/PWM 中断 ISR（**219b 前置**，含 `IE.EADC`/`IE2` 位与向量，需手册实抽）；环形/发送队列丢失计数；中断模式行缓冲类方法；UART DMA/12T/模式 1；运行期 baud；u16/u32 十进制 tx；
6. **Xtensa**：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
7. **事件/其它**：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
8. **C/STM32/CAN**：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射、错误计数器/被动恢复、triple/injected/alternate/interleaved/DMA/AUTDLY/过采样、板级 SIMULTANEOUS、语言层多 ADC 方法。

**B. 大件（需专门批次/规格先行，当前不排）**
9. **AVR f32 乘/除软浮点**（估 5–10 KB flash、先规格；加法已 13 KB/11k cycles，乘除更慢）、`f32→i32`（AVR 无 i32 类型）、NaN payload/signaling、异常标志/其它舍入模式（RTZ/RU/RD/RNA）、**f32 性能优化**（常量移位展开/共享规范化/按需只追加 add 或 sub）；
10. **AVR 硬件栈帧**（SPL/SPH + PUSH/POP 形参/局部，改动全部 prologue/局部寻址/调用约定）；
11. **8051 ADC 触发 `PwmOc2/3/4Ref`**/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、**ADC/PWM 中断/DMA**、CCxIF 时序/中心 OC 中断、**PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道**（需多通道 PWM 基础设施）；
12. **I²C 多主机**（8051 硬件不支持 ⇒ 不做，已点名）。

**C. 阻塞 / 真板**
13. **真机 `read_mv`**（缺 `VREFINT_CAL` 地址/位宽出处；需 memory-map PDF 或 CMSIS `VREFINT_CAL_ADDR` 入 `vendor/` + SOURCE；G4/G070 另需 `VREF+_Charac`）、8051 CHIPID7/8 校准值、Xtensa u16、Pwm `PwmPair.hz`；
14. **所有真板验证 ✗**（无 S3/UNO/STC8H/示波器）：波形/电平/急停/行缓冲/相位/捕获/I²C·SPI/ADC 读数（含 mV）/PWM 占空与频率/死区/中心对齐/CCxIF 时序/ADC 连续采样时序/UART1~4 波特率与中断·发送中断时序与优先级/延时与 µs 时基/union 布局与返回槽/记录·数组 ABI/f32（常量折叠·取负·比较·截断·运行时加减 L1a+L1b）/单态化/调用约定/事件轮询/跨包事件/CAN 错误码/I²C 10 位地址时序/EXTI·PCINT·TIMER 中断/边沿极性/EAXFR/定时器周期/CPU 时钟事实/CCOUNT 回绕与长停摆调度/u32·u64·f32 调用约定/互补输出/ADC 同步时序——只有宿主/sim/寄存器级/契约级/编译期证据。

---

## 141 批次·六十一（**不需要真板**）：**`every … priority N` 静态中断优先级落地（219a，Lead 亲自实现）** ✅（2026-11-11）

### 141.1 219a：`every`/Timer0 静态中断优先级（方案 A，Lead 亲自实现）

**背景**：§140.2 的调研（task-219 owner 弃权）把方案 A 落到 **`every` 的修饰符**上（不是新 periph/新 kind）。Lead 复核后发现成本比预估低：`zl-syntax` 的 `every_task` **本来就有修饰符循环**（`hard`/`queue(n)`/`budget D`），只需再加一个 `priority N`。
**改动（4 层，全部实测）**：
1. **syntax**（`crates/zl-syntax/src/parser.rs`）：`every_task` 的修饰符循环接受 **`KwPriority`**（`priority` 是关键字，不能只认 `Ident`——第一版写成 `self.at(Ident)` 解析器报「期望 `{`，实际是关键字 priority」，已修）；`task_mod` 的 `"priority"` 分支解析一个表达式。
2. **MIR**（`crates/zl-mir/src/lib.rs` + `ir.rs`）：`lower_every` 扫描 `TaskMod`、用 `const_value` 求值并校验 **0..=3**（否则 `E8002` 点名"必须是常量 0..=3"）；优先级存 **`Program.task_irq_priority: BTreeMap<任务名, u8>`**——**放在 `Program` 而不是给 `Task` 加字段**（`Task` 的 struct literal 遍布各后端测试；`Program` 手搭全走 `..Program::default()`，与本文件 `inout_params`/`periph_pin_b` 同一条既有惯例）。`after` 不带 priority。
3. **8051 后端**（`crates/zl-cgen-8051/src/{ir,lower,emit}.rs`）：新 IR stmt **`Timer0IrqPriority { prio }`**；`lower()` 按第一个任务名查映射、`prio != 0` 时插进 `main` 初始化（与 `UartIrqPriority` 同一批）；`emit_timer0_irq_priority` 写 **`IP.B1 = PT0` / `IPH.B1 = PT0H`**（`IP=B8H`、`IPH=B7H`；**§12.4 表 印刷 p.375**，`PT0=B1`/`PT0H=B1`），2 位编码 `IPH.B1:IP.B1` = 0..3（0 最低/3 最高）——`ORL/ANL` 只改 B1，**与 UART 的 PS/PSH（B4）互不干扰**；**只配置静态位、不建模嵌套抢占/排队时序**（Exec8051 无中断派发）；报告/SOURCE/spec 口径一致。补全 emit 的 4 处 `Stmt` 穷举 match（clock/r0/clobber/分派）。
4. **其它后端点名 E8002（不许静默丢弃）**：**AVR**——ATmega328P 的优先级由**向量号**固定、不可编程（数据手册 §11 中断向量表 p.48-50）；**Xtensa**——`every` 是 **CCOUNT 协作式调度**、没有可编程 ISR 优先级寄存器；**C**——`every` 是主循环轮询节拍、没有硬件 ISR 优先级（`emit_tasks` 推 `E8002` 诊断，产物照旧生成但 `zl build` 失败）。
**证据（全真跑/真构建）**：
- **`zl-cgen-8051` 157 passed**（+1 `timer0_irq_priority_writes_ip_bit1_only`：`prio=3` ⇒ `ORL IP,#02H`（`43 B8 02`）+ `ORL IPH,#02H`（`43 B7 02`）；`prio=2` ⇒ `ANL IP,#0FDH`（`53 B8 FD`）+ `ORL IPH,#02H`；与 `UartIrqPriority{uart:1,prio:3}` 并存时 **PS 位（`43 B8 10`）与 PT0 位（`43 B8 02`）都在、互不踩**）。
- **`mcs51_build` 82 passed**（+1 `mcs51_every_irq_priority_writes_ip_bit1`：真板级夹具（24 MHz `[clock]`）+ 真源码三档 `every 1ms priority 3` / `priority 2` / 缺省，逐字节断言 HEX——**缺省档 `IP/IPH.B1` 四条位操作一个都不能出现**（产物不变边界））。
- **`avr_build` 65 passed**（+1 `avr_every_priority_is_named_unsupported`：真源码 `every 1ms priority 2` ⇒ 构建失败且诊断含 `E8002` + `priority`）。
- **`xtensa_build` 40 passed**（+1 `every_priority_is_named_unsupported_on_xtensa`：ESP32-S3 源 ⇒ 同样 E8002 点名）。
- **`zl-cgen` 63 passed**（+1 `every_priority_is_named_unsupported_in_c_backend`：真解析 + 真发射 C，断言诊断含 `E8002` 且点名 `priority`）。
- **反空转（实测红后恢复）**：把 `emit_timer0_irq_priority` 的位掩码 `0x02` 改成 `0x04`（写错位）⇒ `mcs51_every_irq_priority_writes_ip_bit1` **立即红**（HEX 出现 `43 B8 04`/`43 B7 04`，断言 `43 B8 02` 失败）；恢复后 82 passed 全绿。
- **门禁**：`cargo build --workspace` ✓；`cargo clippy --workspace --all-targets -- -D warnings` ⇒ **0**（29m01s；后续新增的 xtensa e2e 另跑 `clippy -p zl --all-targets` 绿）；`check-assertions` **134 文件 / 2859 条**；`check-packages` **145/66**；`gen-stdlib --check` **23/42/110/25**（**本项不改 spec 结构**：`priority` 是 `every` 的语法修饰、不是 periph config）；`check-docs` 全绿；`gen-docsite --check` EXIT=0；**金标准① esptool 逐字节 ✅ 65856 B、金标准② GD32 ✅**。
**产物不变边界**：没写 `priority` 的 `every` 程序**不生成任何 IP/IPH 写**（e2e 三条位操作断言 + UART/print/cross/irq-prio 等既有 SHA 均不变）；写 `priority` 的程序只多两条 `ORL/ANL`（`IP`/`IPH` 的 B1）。
**未做 ✗**：**ADC/PWM 优先级（`PADC=B5`/`PPWMA=B2`/`PPWMB=B3`/`PCMP=B5`）**——其前置 **ADC/PWM 中断 ISR（`IE.EADC`/`IE2` 位 + 向量 + ISR）整体未做**，不能先配优先级假装有中断；**真实嵌套抢占/排队时序**（Exec8051 无中断派发、人工置 PC）；`after` 的优先级；其它后端的优先级语义；**真板 ✗**（无 STC8H 板，优先级位是否被硬件按 4 级仲裁执行只有寄存器级证据）。

### 141.2 Lead 侧复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（29m01s）
zl-cgen-8051 157 ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-avr-sim 93
mcs51_build 82 ｜ avr_build 65 ｜ xtensa_build 40 ｜ xtensa_clock_facts 2 ｜ inout_backend_policy 3 ｜ array_param 11 ｜ array_return_backends 3
check-packages **145/66** ✓ ｜ check-assertions **2859 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23 种类 / 42 配置 / 110 方法 / 25 内建**）
check-docs ✓ ｜ gen-docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

### 141.3 仍未做 / 未验证 ✗（backlog 更新）

- **8051**：**ADC/PWM 中断 ISR（219b 前置：`IE.EADC`/`IE2.ESx` 位 + 向量 + ISR + 环形/标志）**、ADC/PWM 优先级、真实嵌套抢占时序/优先级排队、环形/发送队列丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud、u16/u32 十进制 tx；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；I²C 多主机（硬件不支持）；
- **AVR**：帧分配方案①（按调用深度分帧区，Σframe→depth×max_frame）、AVR 硬件栈帧、f32 乘/除软浮点、`f32→i32`、NaN payload/异常标志/其它舍入、f32 性能优化（13 KB/11k cycles）、记录/数组实参 + caller-local 跨 CALL、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
- **Xtensa**：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
- **事件/其它**：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
- **C/STM32/CAN**：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射、错误计数器/被动恢复、triple/injected/alternate/interleaved/DMA/AUTDLY/过采样、板级 SIMULTANEOUS、语言层多 ADC 方法；
- **阻塞/真板**：真机 `read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID7/8 校准、Xtensa u16、Pwm `PwmPair.hz`；**所有真板验证 ✗**（含本批"优先级位被硬件按 4 级仲裁执行"只有寄存器级证据）。

---

## 142 批次·六十二（**不需要真板**）：**文档对账·六十一** + **219b（ADC/PWM 中断 ISR）手册事实实抽**（实现未做 ✗，规格已就位）（2026-11-12）

### 142.1 文档对账·六十一（task-220）

只改 **9 份 docs + `packages/target/stc/mcs51/target.toml` 注释段**（备份 `/tmp/bk_docs_b61_20261111_230140/`；docs-site 重生成 + `--check` EXIT=0；**spec 结构未动**——文档明确写「`priority` 是语法修饰、不是 periph config」）：
- `docs/03-语法与类型系统.md`（§6 时间构造新增 `every 1ms priority 2 { … }` 示例 + 4 条要点）、`docs/04-语义规范.md`（§4 任务表新增「中断优先级（`every … priority N`）」行）、`docs/05-外设与协议.md`（**新开 §6.7**——`every` 语义在 docs/04、§3.3 是 UART，故放 §6「关键实现约束」下并给全细节）、`docs/17`、`docs/19`（**新第 92 行**）、`docs/22`（T4 135）、`docs/23`、`docs/26 §4.1/4.2`、`target.toml`。
- 内容覆盖：`priority N` 是 `every` **第 4 种修饰符**（与 `hard`/`queue(n)`/`budget D` 同一循环）、`N` 必须**常量 0..=3**、`priority` 是**保留字**（syntax 循环须单独放行 `KwPriority`）、MIR `Program.task_irq_priority`（放 Program 不放 Task；`after` 不带）、8051 `Timer0IrqPriority` ⇒ `IP.B1=PT0`/`IPH.B1=PT0H`（§12.4 **p.375**）、只改 B1 与 UART PS/PSH(B4)/PS2~4 互不干扰、不建模嵌套抢占时序；AVR（向量号固定 p.48-50）/Xtensa（CCOUNT 协作）/C（轮询节拍）**E8002 点名**；证据 8051 157 / mcs51 82 / avr_build 65 / xtensa_build 40 / zl-cgen 63 / 反空转（掩码 0x02→0x04 ⇒ e2e 红 `43 B8 04`/`43 B7 04`）；产物不变边界（缺省不生成任何 IP/IPH 写）。
- 计数归一：全 docs **8051 156→157、mcs51 81→82、avr 165+148→165+150、avr_build 64→65、xtensa_build 39→40、zl-cgen 62→63**；spec **23/42/110/25**；`docs/19` **92 行**（文内「上表 92 行」一致）。
- 门禁：check-docs（92 行/489 表/428 围栏/233 链接/57 引用）、docsite --check EXIT=0、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条、gen-stdlib 23/42/110/25、assertions 2859/134、packages 145/66 全绿；**本轮无计数偏差**。

### 142.2 219b（ADC/PWM 中断 ISR）**手册事实实抽完成、实现未做 ✗**

用 `pypdf` 对仓库内 `packages/chip/stc/stc8h8k64u/vendor/STC8H-manual-cn.pdf`（印刷页 = PDF−22）实抽，**中断列表原文**（§12.3 印刷 **p.372-373**）：
- **ADC**：向量 **`002BH`**、次序 **5**、优先级 `PADC,PADCH`、**请求位 `ADC_FLAG`、允许位 `EADC`**；
- LVD `0033H`（6，`LVDF/ELVD`）、SPI `004BH`（9，`SPIF/ESPI`）、CMP `00ABH`（21，`CMPIF`，`PIE|NIE`）、I2C `00C3H`（24，`MSIF/EMSI` 等）；
- **PWMA**：向量 **`00D3H`**、次序 **26**、优先级 `PPWMA,PPWMAH`、**请求位 `PWMA_SR`、允许位 `PWMA_IER`**；
- **PWMB**：向量 **`00DBH`**、次序 **27**、`PPWMB,PPWMBH`、`PWMB_SR`/`PWMB_IER`；
- 官方 C 声明样本（§12.3 印刷 **p.374**）：`void ADC_Routine(void) interrupt 5;`、`void PWMA_Routine(void) interrupt 26;`、`void PWMB_Routine(void) interrupt 27;`（>31 的用附录方式，PWM 26/27 不受限）。
**寄存器位（§12.4/§12.4.1 印刷 p.375/p.377 + §12.4.1 印刷 p.383）**：`IE=A8H` 位表 **B5 = EADC**；`IP=B8H` **B5 = PADC**、`IPH=B7H` **B5 = PADCH**；`IP2=B5H` **B2 = PPWMA、B3 = PPWMB**（`IP2H=B6H` 对应高位）；**`ADC_CONTR = BCH`：B7 ADC_POWER、B6 ADC_START、B5 ADC_FLAG、B4 ADC_EPWMT、B3..B0 ADC_CHS**；**`ADC_FLAG：ADC 转换完成中断请求标志，需要软件清零`**（印刷 **p.383** 原文）；**`PWMA_IER = FEC4H`**（BIE/TIE/COMIE/CC4IE..CC1IE/UIE）、**`PWMA_SR1 = FEC5H`**（BIF/TIF/COMIF/CC4IF..CC1IF/UIF）、`PWMB_IER = FEE4H`/`PWMB_SR1 = FEE5H`（§12.4 印刷 p.375）。
**关键实现约束（写进规格，供落地）**：
1. **ADC 中断可行且代价低**：`ADC_CONTR`（BCH）是 **SFR**（可 `MOV direct`/`ANL/ORL` 直寻址）；ISR（向量 `002BH`）读 `ADC_RES`/`ADC_RESL` → 软件清 `ADC_FLAG`（`ANL ADC_CONTR,#0DFH`，B5 清零）→ 把结果与"就绪"标志存隐藏槽；主循环需要**新方法**取结果（否则用户拿不到值）：建议 `Adc` 加 `irq: bool` 配置 + **`read_latest() -> Option<u16>`**（就绪则返回并清标志、空则 `None`）——这是 **spec 结构变更（config 42→43 + 方法 110→111）**，需同步 `spec/stdlib.json`/`zx-spec` 生成/文档；
2. **PWM 中断代价大**：`PWMA_IER`/`PWMA_SR1`（FEC4H/FEC5H）在 **XDATA 空间**（>0xFF，非 SFR）⇒ ISR 内需 `MOVX @DPTR`（DPTR 在 ISR 中被占用要保存/恢复）+ `PWMA_SR` 的**写 1 清标志**语义要逐项实抽；另外 PWM 触发 ADC 的现有路径与中断路径的交互要设计（**建议先 ADC、后 PWM**）；
3. **优先级**：ADC 的 `PADC/PADCH = IP/IPH.B5`、PWMA/PWMB 的 `IP2/IP2H.B2/B3` —— 可与 219a 的 `every priority` 同一套"只改目标两位"做法复用到 `Adc`/`Pwm` 配置（**等 ISR 先落地**）；
4. **Exec8051**：无中断派发 ⇒ ISR 仍按**人工置 PC + 栈上伪返回地址**真跑（与 UART ISR 同口径，如实写）；
5. **工具事实**：STC8H 的 `Timer2/3/4` **没有用户可访问的中断请求标志寄存器**（只有内部隐藏标志，禁中断时硬件自动清）——§12.4.1 印刷 **p.383** 原文；这解释了为什么 219a 只做优先级位、不做 Timer2/3/4 标志轮询。
**未做 ✗**：ADC 中断 ISR、`Adc.read_latest`/`irq` 配置（spec 变更）、PWM 中断 ISR（PWMA/PWMB，XDATA 寄存器）、ADC/PWM 优先级（等 ISR）、真实嵌套抢占/排队时序、**真板 ✗**。

### 142.3 Lead 侧复核（全实跑，代码自 §141 未变）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（§141 已跑 29m01s）
zl-cgen-8051 157 ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ mcs51_build 82 ｜ avr_build 65 ｜ xtensa_build 40
check-packages **145/66** ✓ ｜ check-assertions **2859 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23/42/110/25**）
check-docs ✓ ｜ gen-docsite --check EXIT=0 ｜ 金标准①②（§141 已跑）✅
```

### 142.4 仍未做 / 未验证 ✗（backlog，按下一步可行性）

1. **219b ADC 中断 ISR（下一步做，事实已齐）**：`Adc.irq: bool`（config 42→43）+ `read_latest() -> Option<u16>`（方法 110→111）+ 8051 向量 `002BH`/`IE.B5=EADC`/`IP.B5=PADC` + ISR（读 `ADC_RES/ADC_RESL`、`ANL ADC_CONTR,#0DFH` 清 ADC_FLAG、隐藏就绪槽）+ Exec8051 人工置 PC 真跑 + e2e HEX + 反空转 + spec/docs 同步；
2. **219b PWM 中断 ISR**（PWMA/PWMB `00D3H`/`00DBH`，`PWMA_IER/SR1` XDATA ⇒ ISR 内 `MOVX`、`PWMA_SR` 写 1 清标志需逐项实抽）；ADC/PWM 优先级（等 ISR）；
3. **AVR 帧分配方案①**（按调用图深度分帧区，Σframe→depth×max_frame；task-215 交接有完整落点：`Cg`/`Asm` 加 `Clone`、`collect_calls_stmts` 算深度、`level_base` 发射前后重置、与 `RAMEND−64` 竞技场分区公式）；
4. AVR 其余：f32 乘/除软浮点、`f32→i32`、NaN payload/异常标志/其它舍入、f32 性能优化（13 KB/11k cycles）、AVR 硬件栈帧、记录/数组实参+caller-local 跨 CALL、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
5. 8051 其余：环形/发送队列丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud、u16/u32 十进制 tx；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；
6. Xtensa（CCOMPARE/抢占/时钟 L2/`CAP_SYNC_SW`/句柄形参跨模块）；事件/其它（跨包事件、`pub pin`、`on irq` 定稿、8051/Xtensa 真 ISR）；C/STM32/CAN（真机档 PwmPair/CAN 驱动/`last_error` 映射、错误计数器/被动恢复、triple/injected/alternate/interleaved/DMA/AUTDLY/过采样、板级 SIMULTANEOUS、语言层多 ADC 方法）；
7. **阻塞/真板**：真机 `read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID7/8 校准、Xtensa u16、Pwm `PwmPair.hz`；**所有真板验证 ✗**。

---

## 143 批次·六十三（**不需要真板**）：**8051 ADC 完成中断采样 `Adc(irq = true)` 落地（219b，Lead 亲自实现）** ✅（2026-11-12）

### 143.1 219b：ADC 完成中断 ISR（向量 002BH / `IE.EADC` / ISR 清 FLAG + 续转）

**背景**：§142.2 实抽完手册事实、§140 backlog 排第 1。Lead 参照 **UART 中断标记 + 合成 ISR** 的既有骨架实现（无需新 periph/kind，spec 只加 1 条 config）。
**改动 5 层**：
1. **spec**（`spec/stdlib.json` + `tools/gen-stdlib.py` 重生成 `crates/zl-spec/src/stdlib.rs`）：`AnalogIn`/`Adc` 的 config 新增 **`irq: bool`（默认 false）** ⇒ **配置 42→43**、kinds 23 / 方法 110 / 内建 25 不变；doc 写清语义、互斥、其它后端点名、真板 ✗。
2. **MIR**（`crates/zl-mir/src/lib.rs`）：`node_setting_bool(..., "irq")` 原样搬运；`irq = true` 且 family `AnalogIn` ⇒ 收进 `Lowerer.adc_irq`，`lower()` 末尾**在 `main` 开头注入内部标记 `adc_irq（ADC 中断采样）`**（`Expr::Periph{handle}`，用户语法写不出；与 `uart_rx_isr`/`uart_tx_isr` 同机制 ⇒ 其它后端按未知方法 **E8002**，不静默丢弃）。
3. **8051 lower**（`crates/zl-cgen-8051/src/lower.rs`）：预扫描标记按 handle 收集（实例身份来自 handle 字段）；`adc_setup` 里 `want_adc_irq` ⇒ **与 `continuous`/`trigger=Pwm` 互斥 E8002**（三种采样驱动方式）；记录 `adc_irq_setup`；`adc_read_ir` 在中断模式改发 `AdcReadLatest{dst}`；`read_mv()` 在中断模式 **E8002 点名**（要切 BGV 通道两次转换，与 ISR 单通道续转冲突）；`main` 降级后**声明隐藏槽 `__zl_adc_latest`(u16)/`__zl_adc_ready`(u8)**、把 `AdcIrqInit` 排进 `adc_init`、**合成内部 ISR 函数 `__zl_adc_isr`**（空体，emit 特判）。
4. **8051 IR**（`src/ir.rs`）：新 stmt **`AdcIrqInit{pin,channel,adccfg}`**、**`AdcReadLatest{dst}`**（带完整页号/语义/“不建模中断时序”说明）。
5. **8051 emit**（`src/emit.rs`）：`ADC_ISR_FN` 常量；向量表在 **002BH** 放 `LJMP isr_adc`（`002BH+3=002EH < 0030H` ⇒ **主代码起点仍 0x30、既有产物不受影响**）；`emit_adc_irq_init` = 脚高阻 → `ADCCFG` → `ADC_CONTR=0x80|ch` → 上电等待 → `ADC_CONTR=0xC0|ch`（启动第一次）→ **`ORL IE,#A0H`（EADC=B5|EA=B7）**；ISR（镜像最后）= PUSH ACC/PSW → **`ANL ADC_CONTR,#0DFH` 清 ADC_FLAG**（软件写 0，p.678/p.383）→ `ADC_RES(BDH)&0x0F:RADC_RESL(BEH)` 读 12 位右对齐 → 写 `__zl_adc_latest` → `__zl_adc_ready=1` → **`ORL ADC_CONTR,#40H` 重写 ADC_START 续转**（手册 ISR 例 p.690-691）→ POP → **RETI**；`emit_adc_read_latest` = 等就绪（`MOV A,ready; JZ`）→ 搬 u16 → 清就绪（语义仍"阻塞到有值"，与非中断 `read()` 一致）；补全 4 处 `Stmt` 穷举 match（clock/r0/clobber/分派）。
**证据（全真跑/真构建）**：
- **`zl-cgen-8051` 158 passed**（+1 `adc_irq_isr_vector_bits_and_exec`）：① **结构**——`002BH = 02` + LJMP 目标 == `isr_adc` 标签、复位向量仍 `02 00 30`、`75 BC 80`（上电+通道）/`75 BC C0`（启动）/`43 A8 A0`（IE|=EADC|EA）、ISR 里 `53 BC DF`（清 FLAG）/`E5 BD`/`E5 BE`（读 RES/RESL）/`43 BC 40`（续转）、镜像最后一条 `32`（RETI）；② **Exec8051 真跑 ISR**（人工置 PC + 栈上伪返回地址 0x1234，如实说明 Exec **无中断派发**）——注入 `ADC_RES=0x0A`/`ADC_RESL=0xBC` ⇒ 隐藏槽 `0x0ABC`、就绪=1、`ADC_START` 被硬件自动清、`ADC_POWER` 保持、通道位保持、RETI 后 SP 回 07H。
- **`mcs51_build` 83 passed**（+1 `mcs51_adc_irq_sampling_builds`）：真板级夹具（24 MHz `[clock]`）+ 真源码 `periph adc: Adc(irq = true) on chip.p1_0` 真构建；HEX 逐字节断言 **`002BH` 向量 `02 hi lo`（目标 ≥0x30）**、`43 A8 A0`、`53 BC DF`、`43 BC 40`、`E5 BD`、最后 `32`；另一组 `Adc(irq = true, continuous = true)` ⇒ **构建失败 + E8002 点名冲突**。
- **反空转（实测红后恢复）**：把 ISR 的清 FLAG 掩码 `0xDF → 0xFF`（写成空操作）⇒ crate 字节断言**立即红**（找不到 `53 BC DF`）、e2e 也**红**；恢复后 158 / 83 全绿。
- **门禁**：`cargo build --workspace` ✓；`cargo clippy --workspace --all-targets -- -D warnings` ⇒ **0**（23m11s）；`gen-stdlib --check` ⇒ **23 种类 / 43 配置 / 110 方法 / 25 内建**；`check-assertions` ⇒ **134 文件 / 2861 条**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0（spec 变更后重生成）；**金标准① esptool 逐字节 ✅ 65856 B、金标准② GD32 ✅**。
**实测/产物边界**：`irq = false`/缺省 **不注入、不生成向量/ISR/隐藏槽** ⇒ 既有 ADC 夹具（单次/连续/PWM 触发/`read_mv`）与 UART/Timer0 等 SHA 全部不变（本批无新夹具 SHA 变更；`adc_irq` 只影响显式打开的程序）。
**未做 ✗**：**`read_mv()` 在 `irq = true` 下 E8002 点名**（BGV 双转换与 ISR 单通道续转冲突）；**ADC 静态优先级**（`PADC/PADCH = IP/IPH.B5` 未接，可后续按 219a 的 `priority` 口径加）；**PWM 中断 ISR（PWMA/PWMB，`00D3H`/`00DBH`，`PWMA_IER/SR1` 在 XDATA ⇒ ISR 内要 `MOVX` + DPTR 保存/恢复，且 `PWMA_SR` 写 1 清标志需逐项实抽）**；**其它后端对 `adc_irq` 标记的 E8002 未单独加 e2e**（与 `uart_rx_isr` 同一条"未知方法"路径）；**Exec8051 无中断派发/不建模真实中断时序与嵌套**（人工置 PC），ADC 模型"写完 START 立即完成"是**模型简化**；**真板 ✗**（无 STC8H 板，ISR 时序/FLAG 行为只有寄存器级 + 模型级证据）。

### 143.2 Lead 侧复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓（23m11s）
zl-cgen-8051 158 ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 83 ｜ avr_build 65 ｜ xtensa_build 40 ｜ xtensa_clock_facts 2 ｜ inout_backend_policy 3 ｜ array_param 11 ｜ array_return_backends 3
check-packages **145/66** ✓ ｜ check-assertions **2861 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23 种类 / 43 配置 / 110 方法 / 25 内建**）
check-docs ✓ ｜ gen-docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

### 143.3 仍未做 / 未验证 ✗（backlog）

1. **219b 剩余**：`read_mv` in irq（点名）、**ADC 静态优先级**（`PADC/PADCH`）、**PWM 中断 ISR（PWMA/PWMB）**、其它后端 `adc_irq` 的 E8002 e2e；
2. **AVR 帧分配方案①**（按调用深度分帧区，Σframe→depth×max_frame；交接有完整落点）、AVR f32 乘/除软浮点、`f32→i32`、NaN payload/异常标志/其它舍入、f32 性能优化（13 KB/11k cycles）、AVR 硬件栈帧、记录/数组实参+caller-local 跨 CALL、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
3. **8051 其余**：环形/发送队列丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud、u16/u32 十进制 tx；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；
4. **Xtensa**：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
5. **事件/其它**：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
6. **C/STM32/CAN**：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射、错误计数器/被动恢复、triple/injected/alternate/interleaved/DMA/AUTDLY/过采样、板级 SIMULTANEOUS、语言层多 ADC 方法；
7. **阻塞/真板**：真机 `read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID7/8 校准、Xtensa u16、Pwm `PwmPair.hz`；**所有真板验证 ✗**。

---

## 144 批次·六十四（**不需要真板**）：**ADC 完成中断静态优先级 `Adc(irq_priority = N)`（219b 续，Lead 亲自实现）** ✅（2026-11-12）

### 144.1 219b 续：ADC 中断的 `PADC/PADCH` 静态优先级

**背景**：§143 落完 `Adc(irq = true)` 后，中断已存在但**没有优先级配置**（`IP/IPH.B5 = PADC/PADCH` 未接）。本批按 219a（`every priority`）与 217（UART `irq_priority`）的同一套"只改目标两位"口径补齐。
**改动 5 层**：
1. **spec**：`AnalogIn`/`Adc` config 新增 **`irq_priority: u32`（默认 0）** ⇒ **配置 43→44**、kinds 23 / 方法 110 / 内建 25 不变；doc 写清"只在 `irq = true` 时有意义"、`IP/IPH.B5`、只配静态位不建模嵌套、其它后端点名、真板 ✗。
2. **MIR**：`node_setting_u32(..., "irq_priority")`；校验 **>3 ⇒ E4001/E8002 点名**；`prio > 0` 且 family `AnalogIn` ⇒ `Lowerer.adc_irq_prio`；`lower()` 末尾注入内部标记 **`adc_irq_priority（中断优先级 = N）`**（用户语法写不出；其它后端未知方法 ⇒ E8002）。
3. **8051 lower**：预扫描该标记（按 handle 携带实例身份）⇒ `adc_prio`；**只接受配了 `irq = true` 的句柄**，否则 **E8002 点名"没有中断就没有优先级"**；重复配置同一 ADC ⇒ E8002；`AdcIrqPriority` 排在 `AdcIrqInit` 之后进 `main` 初始化。
4. **8051 IR**：新 stmt **`AdcIrqPriority{prio}`**（页号/语义/“不建模嵌套抢占”说明）。
5. **8051 emit**：`emit_adc_irq_priority` 写 **`IP.B5 = PADC` / `IPH.B5 = PADCH`**（`IP=B8H`/`IPH=B7H`，**§12.4 表 印刷 p.375**；4 级编码 `IPH.B5:IP.B5` = 0..3）；`ORL/ANL` **只改 B5**，与 UART 的 PS/PSH(B4)/PS2..4 以及 Timer0 的 PT0/PT0H(B1) **互不踩**；补全 4 处 `Stmt` 穷举 match。
**证据（全真跑/真构建）**：
- **`zl-cgen-8051` 159 passed**（+1 `adc_irq_priority_writes_ip_bit5_only`）：`prio=3` ⇒ `ORL IP,#20H`（`43 B8 20`）+ `ORL IPH,#20H`（`43 B7 20`）；`prio=2` ⇒ `ANL IP,#0DFH`（`53 B8 DF`）+ `ORL IPH,#20H`；**与 `UartIrqPriority{1,3}`（PS/PSH=B4 ⇒ `43 B8 10`）、`Timer0IrqPriority{3}`（PT0=B1 ⇒ `43 B8 02`）并存时三组位都在、互不踩**。
- **`mcs51_build` 83 passed**（同一 e2e 扩 3 个用例）：真板级夹具（24 MHz）+ 真源码 `Adc(irq = true, irq_priority = 2)` ⇒ HEX `53 B8 DF` + `43 B7 20`；**`Adc(irq_priority = 2)`（没开 irq）⇒ 构建失败 + E8002 点名 `irq_priority`**；原有 `Adc(irq = true, continuous = true)` 冲突仍 E8002。
- **反空转（实测红后恢复）**：把 `emit_adc_irq_priority` 的位掩码 `0x20 → 0x10`（写错位）⇒ crate 字节断言**立即红**、e2e 也**红**；恢复后 159 / 83 全绿。
- **门禁**：`cargo build --workspace` ✓；`cargo clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib --check` ⇒ **23 种类 / 44 配置 / 110 方法 / 25 内建**；`check-assertions` ⇒ **134 文件 / 2861 条**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0（spec 变更后重生成）；**金标准① esptool 逐字节 ✅ 65856 B、金标准② GD32 ✅**。
**产物不变边界**：`irq_priority` 缺省/0 **不注入、不生成任何优先级位** ⇒ 既有 ADC/UART/Timer0 等 SHA 不变；写了只多两条 `ORL/ANL`（`IP/IPH` 的 B5）。
**本轮抓到的真 bug（值得记）**：8051 预扫描原来用 `method.starts_with("adc_irq")`，而内部标记 **`adc_irq_priority` 也以 `adc_irq` 开头** ⇒ **"只配优先级、没开 irq"被误当成"开了中断"**：会生成 ISR/向量、并且不会触发"没中断就没有优先级"的 E8002。**由 e2e 用例（`Adc(irq_priority = 2)` 期望构建失败却成功）抓到**；修复 = 预扫描/标记跳过都改用完整前缀 **`adc_irq（`（带全角括号）** 区分，并在代码注释里写清这个前缀陷阱。修复后该用例按预期失败、`irq+priority` 正常构建。
**未做 ✗**：`read_mv()` in irq（点名）、**PWM 中断 ISR（PWMA/PWMB `00D3H`/`00DBH`，`PWMA_IER/SR1` 在 XDATA ⇒ ISR 内 `MOVX`+DPTR 保存、`PWMA_SR` 写 1 清标志需逐项实抽）**、ADC/PWM 真实中断时序/嵌套/排队、其它后端 `adc_irq`/`adc_irq_priority` 的 e2e（与 UART 标记同路径）、**真板 ✗**。

### 144.2 Lead 侧复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 159 ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 83 ｜ avr_build 65 ｜ xtensa_build 40 ｜ xtensa_clock_facts 2 ｜ inout_backend_policy 3 ｜ array_param 11 ｜ array_return_backends 3
check-packages **145/66** ✓ ｜ check-assertions **2861 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23 种类 / 44 配置 / 110 方法 / 25 内建**）
check-docs ✓ ｜ gen-docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
注：本轮默认 `target/` 被一个被 kill 的旧 cargo 进程留下的锁占住（`cargo build` 无输出挂住）；Lead 改用
`CARGO_TARGET_DIR=/tmp/zl-lead-t` 完成全部构建/测试/clippy 验证（结论等价，产物目录不同）。这是**环境问题、非代码问题**。
```

### 144.3 仍未做 / 未验证 ✗（backlog）

1. **PWM 中断 ISR（PWMA/PWMB）**（219b 最后一块；XDATA 寄存器、写 1 清标志、DPTR 保护）、`read_mv` in irq、ADC/PWM 优先级以外的中断时序建模；
2. **AVR 帧分配方案①**（按调用深度分帧区，Σframe→depth×max_frame；task-215 交接有完整落点）、AVR f32 乘/除软浮点、`f32→i32`、NaN payload/异常标志/其它舍入、f32 性能优化（13 KB/11k cycles）、AVR 硬件栈帧、记录/数组实参+caller-local 跨 CALL、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
3. **8051 其余**：环形/发送队列丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud、u16/u32 十进制 tx；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；
4. **Xtensa**：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
5. **事件/其它**：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
6. **C/STM32/CAN**：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射、错误计数器/被动恢复、triple/injected/alternate/interleaved/DMA/AUTDLY/过采样、板级 SIMULTANEOUS、语言层多 ADC 方法；
7. **阻塞/真板**：真机 `read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID7/8 校准、Xtensa u16、Pwm `PwmPair.hz`；**所有真板验证 ✗**。

---

## 145 批次·六十五（**不需要真板**）：**文档对账·六十四（含标记前缀冲突教训）** + **PWM 中断（219b 最后一块）事实实抽与设计**（实现未做 ✗）（2026-11-12）

### 145.1 文档对账·六十四（task-222）

只改 **7 份 docs + `packages/target/stc/mcs51/target.toml` 注释段**（备份 `/tmp/bk_docs_b64_20261112_024912/`；docs-site 重生成 + `--check` EXIT=0；未碰 crates/spec/PROGRESS）：
- `docs/05`（ADC 中断段）、`docs/17`（8051 行）、`docs/19`（8051 ADC 行 → …/219b/219b 续）、`docs/22`（§0 + **T4 137**）、`docs/23`（批次 + **坑清单**）、`docs/26`（第 24 条判据扩写 + 坑）、`docs/README.md`（**config 43→44**）、`target.toml`。
- 内容：`Adc.irq_priority` 0..=3 ⇒ **`IP.B5=PADC`/`IPH.B5=PADCH`**（`IP=B8H`/`IPH=B7H`，§12.4 **p.375**，4 级 `IPH.B5:IP.B5`=0..3）；只改 B5、与 UART PS/PSH(B4)/PS2~4、Timer0 PT0/PT0H(B1) **不互踩**；缺省 0 不生成（旧产物不变）；**只在 `irq = true` 时有意义**（否则 E8002）；重复配置 E8002；不建模嵌套抢占/排队（Exec8051 无派发）；其它后端内部标记 ⇒ E8002。证据 8051 **159**（prio=3 ⇒ `43 B8 20`+`43 B7 20`；prio=2 ⇒ `53 B8 DF`+`43 B7 20`；与 UART `43 B8 10`、Timer0 `43 B8 02` **三组位并存、互不踩**）+ mcs51_build **83**（真板级夹具 + 真源码真构建 HEX 断言；无 irq 配优先级 ⇒ E8002；`irq+continuous` 仍 E8002）+ 反空转（掩码 `0x20→0x10` ⇒ crate+e2e 红）。
- **⚠️ 真 bug 的教训已写进 docs/05、17、19、22、23 坑清单、26、target.toml**：8051 预扫描原来用 `method.starts_with("adc_irq")`，而内部标记 **`adc_irq_priority` 也以 `adc_irq` 开头** ⇒ **"只配优先级、没开 irq"被误当成"开了中断"**（生成 ISR/向量且不报 E8002）；**由 e2e 用例抓到**；修复为完整前缀 **`adc_irq（`（带全角括号）**。**通用教训**：内部标记的前缀判断必须用**带终止符的完整前缀**，裸词根 `starts_with` 会误匹配兄弟标记（同类检查都要审）。
- 计数归一：8051 **158→159**、config **43→44**（README 同步）；mcs51 83、avr 165+150、avr_build 65、xtensa 244+4、xtensa_build 40、cgen 63、spec **23/44/110/25**、assertions **2861/134**、packages 145/66；**本轮无计数偏差**。
- 门禁：check-docs（31 份 / 489 表 / 428 围栏 / 233 链接 / 57 引用 / 111 错误码全覆盖）、docsite --check EXIT=0、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条、gen-stdlib 23/44/110/25 全绿。

### 145.2 219b 最后一块（PWM 更新中断）：**手册事实实抽完成、实现未做 ✗**

**背景**：§143/§144 落完 ADC 中断 + ADC 优先级；219b 只剩 **PWM 中断 ISR（PWMA/PWMB）**。本轮先把事实抽清（`pypdf` 对仓库内 STC8H 手册，印刷页 = PDF−22），**没有改代码**（成本/风险较大，留作独立批次）：
- **中断列表（§12.3 印刷 p.373 续页）**：**PWMA 向量 `00D3H`（次序 26、优先级 `PPWMA,PPWMAH`、请求位 `PWMA_SR`、允许位 `PWMA_IER`）**、**PWMB 向量 `00DBH`（次序 27）**；官方 C 声明（§12.3 印刷 p.374）`void PWMA_Routine(void) interrupt 26; void PWMB_Routine(void) interrupt 27;`（26/27 < 32，无需附录的 >31 处理）。
- **寄存器（§12.4 印刷 p.375）**：`PWMA_IER = FEC4H`（B7 BIE / B6 TIE / B5 COMIE / B4 CC4IE / B3 CC3IE / B2 CC2IE / B1 CC1IE / **B0 UIE**）、`PWMA_SR1 = FEC5H`（同构：… / **B0 UIF**）、`PWMB_IER = FEE4H` / `PWMB_SR1 = FEE5H`；**均为 XFR 空间地址（>0xFF，非 SFR）⇒ 必须 `MOVX @DPTR` 访问，且需 `EAXFR=1`（`P_SW2.B7`；现有 PWM 初始化已置位）**。
- **中断源与标志语义（§22.6 印刷 p.806-807、§22.7.9 印刷 p.817）**：PWMA/PWMB 各有 **8 个中断源**（刹车 / 触发 / COM / 捕获比较 4..1 / **更新事件**）；使能位在 `PWMx_IER`（BIE/TIE/COMIE/CCiIE/**UIE**）；**状态标志在 `PWMx_SR1`**：**`UIF` = 更新事件中断标记（计数器上溢/下溢/初始化），硬件置 1、"由软件清 0"**（§22.7.9 原文；**不是写 1 清**——写 0 清，与 STC 其它"写 1 清"的标志不同，这点必须显式写对）；`BIF` 只能在刹车无效时软件清 0。
- **设计（未实现 ✗）**：建议最小闭环 **`Pwm(irq = true)`（config 44→45）+ `Pwm.irq_count() -> u32`（方法 110→111）**——ISR（向量 `00D3H`）：**保护 ACC/PSW/DPL/DPH**（ISR 用 `MOVX`）→ `MOV DPTR,#FEC5H; MOV A,#00H; MOVX @DPTR,A`（**写 0 清 UIF**，只需清 B0，写 0 也顺带清其它软清标志）→ **32 位隐藏计数 `__zl_pwm_irqs` +1**（`INC` 链）→ 恢复 → `RETI`；初始化在 PWM 初始化之后 `MOV DPTR,#FEC4H; MOV A,#01H; MOVX @DPTR,A`（**UIE=1**）+ `EA=1`；`irq_count()` 读 4 字节计数（非破坏）。**互斥/限制**：`irq = true` 与 `trigger = Pwm`（ADC 的 PWM 触发）**可共存但会同时用 PWMA 更新事件**（需在实现时明确：ADC 触发由 `MMSA` 硬件完成、不占 UIF）；**只配静态使能、不建模中断时序/嵌套**；`PwmPair` 的 PWMB 中断（`00DBH`/FEE4H/FEE5H）可同法跟进；其它后端 E8002；真板 ✗。
- **实现风险已点名**：① Exec8051 的 `MOVX` 目前只映射 XDATA 数组（0..8191），**XFR 地址 `FEC4H/FEC5H` 需要执行器支持**（要么加 XFR 寄存器模型、要么 ISR 单元测试只做字节断言 + 手工注入）；② ISR 用 DPTR ⇒ 现场保存必须含 DPL/DPH（现有 UART ISR 已示范）；③ `PWMx_SR1` 的**写 0 清**语义与 STC 其它"写 1 清"相反，必须写对并在反空转里覆盖（故意写 1 ⇒ 标志不减 ⇒ 可观测）。

### 145.3 Lead 侧复核（全实跑，代码自 §144 未变）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 159 ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 83 ｜ avr_build 65 ｜ xtensa_build 40 ｜ check-packages **145/66** ✓
check-assertions **2861 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23/44/110/25**）
check-docs ✓ ｜ gen-docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

### 145.4 仍未做 / 未验证 ✗（backlog，下一批）

1. **219b 收尾：PWM 更新中断 ISR + `Pwm.irq_count()`**（事实已齐，见 §145.2；含 Exec8051 的 XFR 地址模型、写 0 清标志的反空转）；PWMB（`00DBH`）同法；
2. `read_mv` in irq（点名）、真实中断时序/嵌套/排队、其它后端 `adc_irq`/`adc_irq_priority` e2e；
3. **AVR 帧分配方案①**（按调用深度分帧区，Σframe→depth×max_frame；task-215 交接有落点）、AVR f32 **乘/除软浮点**、`f32→i32`、NaN payload/异常标志/其它舍入、f32 性能优化（13 KB/11k cycles）、AVR 硬件栈帧、记录/数组实参+caller-local 跨 CALL、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
4. **8051 其余**：环形/发送队列丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud、u16/u32 十进制 tx；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM 中断/DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；
5. **Xtensa**：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
6. **事件/其它**：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
7. **C/STM32/CAN**：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射、错误计数器/被动恢复、triple/injected/alternate/interleaved/DMA/AUTDLY/过采样、板级 SIMULTANEOUS、语言层多 ADC 方法；
8. **阻塞/真板**：真机 `read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID7/8 校准、Xtensa u16、Pwm `PwmPair.hz`；**所有真板验证 ✗**。

---

## 146 批次·六十六（**不需要真板**）：**PWM 更新中断 `Pwm(irq = true)` + `Pwm.irq_count()`（219b 收尾，Lead 亲自实现）** ✅（2026-11-12）

### 146.1 219b 收尾：PWMA 更新中断 + 32 位计数

**背景**：§143/§144 落完 ADC 中断与 ADC 优先级；§145 实抽完 PWM 中断事实。本批按同一"内部标记 + 合成 ISR"骨架把 **PWM 更新中断**闭环（spec 加 1 条 config + 1 个方法）。
**改动 5 层**：
1. **spec**（`spec/stdlib.json` + `zl-spec` 重生成 + `spec/stdlib.md` 表行）：`Pwm` config 新增 **`irq: bool`（默认 false）**、methods 新增 **`irq_count() -> u32`** ⇒ **配置 44→45、方法 110→111**、kinds 23 / 内建 25 不变；`gen-stdlib --check` = **23/45/111/25**。
2. **MIR**：`node_setting_bool(..., "irq")` 对 family `Pwm` ⇒ `Lowerer.pwm_irq`；`lower()` 末尾注入内部标记 **`pwm_irq（PWM 更新中断）`**（用户语法写不出；其它后端未知方法 ⇒ E8002）。
3. **8051 lower**：预扫描标记（handle 携带身份；`PwmPair`/非 Pwm ⇒ E8002 点名"只做单通道 Pwm 的更新中断"）；`main` 降级后**声明 32 位隐藏计数 `__zl_pwm_irqs`**、把 **`PwmIrqInit`** 追加进 `pwm_init`（在 PWM 初始化之后、用户语句之前）、合成内部 ISR 函数 **`__zl_pwm_isr`**；**`Pwm.irq_count()` 只支持两个根位置**（`let n = pwm.irq_count()` / `state.n = pwm.irq_count()`）——新 helper `pwm_irq_count_stmt` 校验：无替身/无实参/单通道 Pwm/**必须已开 `irq = true`**（否则 E8002"没有中断就没有计数"）/返回 u32；表达式里再套用未做 ✗（与函数调用同一条静态帧约束）。
4. **8051 IR**：新 stmt **`PwmIrqInit`**、**`PwmIrqCount { dst }`**（含页号/语义/“不建模中断时序”说明）。
5. **8051 emit**：
   - 常量 **`PWM_ISR_FN = "__zl_pwm_isr"`**；向量表在 **`00D3H`** 放 `LJMP isr_pwm`（§12.3 印刷 **p.373**：PWMA 次序 26、请求位 `PWMA_SR`、允许 `PWMA_IER`）；`00D3H+3 = 00D6H` ⇒ **主代码起点顺延到 0xD6**（复位向量随之指向 0xD6）。
   - `emit_pwm_irq_init`：**`ORL P_SW2,#80H`（EAXFR=1，幂等防御）** → `MOV DPTR,#FEC4H`（`PWMA_IER`，§12.4 印刷 p.375）→ `MOV A,#01H`（**UIE=B0**）→ `MOVX @DPTR,A` → **`SETB EA`**。
   - ISR（镜像最后）：**PUSH ACC/PSW/DPL/DPH**（ISR 用 `MOVX` ⇒ 必须保护 DPTR）→ `MOV DPTR,#FEC5H`（`PWMA_SR1`）→ **`CLR A`（E4）+ `MOVX @DPTR,A` 写 0 清 `UIF`**（B0「由软件清 0」，§22.7.9 印刷 **p.817**；**不是写 1 清**）→ **32 位计数 +1**（`INC` + 低字节回绕进位链）→ POP → **`RETI`**。
   - `emit_pwm_irq_count`：把 `__zl_pwm_irqs` 4 字节搬进目标 u32（不动计数）。
   - 补全 4 处 `Stmt` 穷举 match（clock/r0/clobber/分派）。
**顺带修的两点**：① 初始化里**幂等地置 EAXFR**（原本依赖"PWM 初始化一定在前面"；真跑单测暴露了这个隐含假设）；② 清 `UIF` 用 **`CLR A`（1 字节）** 而不是 `MOV A,#0`（2 字节）。
**证据（全真跑/真构建）**：
- **`zl-cgen-8051` 160 passed**（+1 `pwm_irq_vector_isr_and_count_exec`）：① 结构——`00D3H = 02` 且 LJMP 目标 == `isr_pwm` 标签、复位向量 **`02 00 D6`**、`90 FE C4`/`74 01`/`F0`/`D2 AF`、ISR 的 `C0 E0 C0 D0 C0 82 C0 83` → `90 FE C5` → `E4`/`F0` → `D0 83 D0 82 D0 D0 D0 E0`、镜像最后 `32`；② **Exec8051 真跑 ISR**（人工置 PC + 栈上伪返回 0x1234，Exec 的 PWMA XFR 窗口 `0xFEB0..=0xFEDF` 已建模、无需扩展）——注入 `PWMA_SR1.B0=1` ⇒ 计数 **0→1**、**`PWMA_SR1` 被写 0（UIF 清掉）**、RETI 后 SP 回 07H；③ **计数读取真跑**——预置计数 `0x1234_5678`，从 `main` 跑到 `main_end` ⇒ `n == 0x1234_5678`。
- **`mcs51_build` 84 passed**（+1 `mcs51_pwm_irq_and_count_build`）：真板级夹具（24 MHz `[clock]`）+ 真源码 `periph lamp: Pwm(hz = 1_000, irq = true) on chip.p1_0` + `state.n = lamp.irq_count()` 真构建；HEX 逐字节断言 **向量 `00D3H`/复位向量 `02 00 D6`**、`43 BA 80`（EAXFR）、`90 FE C4`/`74 01`、`D2 AF`、ISR PUSH/`90 FE C5`/`E4`/POP、最后 `32`；另一组**没开 `irq` 就调 `irq_count()` ⇒ 构建失败 + E8002 点名**。
- **反空转（实测红后恢复）**：把 ISR 的清标志从 **写 0 改成写 1**（`CLR A` → `MOV A,#01H`，即按"写 1 清"的错误口径）⇒ **Exec 真跑断言红**（`PWMA_SR1` 仍为 1）、**e2e 也红**（找不到 `E4`）；恢复后 160 / 84 全绿。这条正好守住"`UIF` 是写 0 清、不是写 1 清"这个**与 STC 其它标志相反**的坑。
- **C 后端**：`periph_call` 对 `Pwm.irq_count()` **声明级 E8002**（C 的 PWM 是轮询/节拍模型、运行时没有 `zl_pwm_irq_count` 符号，绝不留 undefined symbol）；`spec_c_templates_match_runtime_header` 里登记为**有意的例外**（与 `Pwm.hz`/`PwmCapture` 同列），并把理由写进注释。
- **门禁**：`cargo build --workspace` ✓；`cargo clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib --check` ⇒ **23 种类 / 45 配置 / 111 方法 / 25 内建**；`check-assertions` ⇒ **134 文件 / 2863 条**；`check-packages` 145/66；`check-docs` ✓（`spec/stdlib.md` 补了 `Pwm.irq` 与 `irq_count` 两行）；`gen-docsite --check` EXIT=0；**金标准① esptool 逐字节 ✅ 65856 B、金标准② GD32 ✅**。
**产物不变边界**：`irq = false`/缺省 **不注入、不生成向量/ISR/计数槽/`irq_count` 调用** ⇒ 既有 PWM 夹具（`set`/`set_raw`/`enable`/`disable`/`hz`/中央对齐/触发 ADC）与 UART/Timer0/ADC 等 SHA 全部不变；写了 `irq = true` 才多出向量（主代码起点 0x30→0xD6）、ISR 与计数槽。
**未做 ✗**：**PWMB 中断（`00DBH`，`PWMB_IER=FEE4H`/`PWMB_SR1=FEE5H`）**、`PwmPair(irq = true)`（E8002 点名）、CC1..CC4/触发/COM/刹车中断源（只做**更新事件** UIE/UIF）、`irq_count()` 的"清零/取走"变体（只做单调读）、`irq_count()` 出现在任意表达式位置（只支持两个根位置）、PWM 中断优先级（`IP2.B2=PPWMA`，未接）、真实中断时序/嵌套/排队（Exec8051 无派发）、**真板 ✗**。

### 146.2 Lead 侧复核（全实跑）

```
cargo build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 160 ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 84 ｜ avr_build 65 ｜ xtensa_build 40 ｜ xtensa_clock_facts 2 ｜ inout_backend_policy 3 ｜ array_param 11 ｜ array_return_backends 3
check-packages **145/66** ✓ ｜ check-assertions **2863 条 / 134 文件 / 0 弱断言** ✓ ｜ gen-stdlib ✓（**23 种类 / 45 配置 / 111 方法 / 25 内建**）
check-docs ✓ ｜ gen-docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
环境注：默认 `target/` 仍被旧 cargo 锁占住（`cargo build` 无输出挂住）⇒ 全部验证走 `CARGO_TARGET_DIR=/tmp/zl-lead-t`（结论等价、非代码问题）。
```

### 146.3 仍未做 / 未验证 ✗（backlog，下一批）

1. **8051 中断收尾**：PWMB 中断（`00DBH`）、`PwmPair(irq)`、CC1..4/触发/COM/刹车中断源、**PWM 中断优先级（`IP2.B2=PPWMA`）**、`read_mv` in irq、真实中断时序/嵌套/排队；
2. **AVR 帧分配方案①**（按调用深度分帧区，Σframe→depth×max_frame；task-215 交接有落点）、AVR f32 **乘/除软浮点**、`f32→i32`、NaN payload/异常标志/其它舍入、f32 性能优化（13 KB/11k cycles）、AVR 硬件栈帧、记录/数组实参+caller-local 跨 CALL、记录 inout/其它字段宽度/嵌套记录/记录数组/`IndexPath`、函数内部同名遮蔽、u16 元素/多维数组、u64 乘除移位比较、COMPA/B、其它外设向量、可配周期/嵌套/抢占、PCINT 同组多引脚、栈溢出检测；
3. **8051 其余**：环形/发送队列丢失计数、中断模式行缓冲类方法、UART DMA/12T/模式 1、运行期 baud、u16/u32 十进制 tx；ADC 触发 `PwmOc2/3/4Ref`/OCxREF 边沿/`read_mv` 触发/`continuous+trigger`/多通道、ADC/PWM DMA、CCxIF 时序/中心 OC 中断、PwmPair 其它方法/`PwmPair.hz`/PWMB/多通道；
4. **Xtensa**：CCOMPARE/抢占/多任务优先级、跨整回绕残余相位、时钟寄存器配置（L2）、`CAP_SYNC_SW` 自由运行、句柄形参跨模块；
5. **事件/其它**：AVR/8051/Xtensa 跨包事件、`pub pin` 事件、`on irq` 定稿、8051/Xtensa 真 ISR；
6. **C/STM32/CAN**：真机档 `PwmPair`/CAN 驱动/`last_error` 芯片映射、错误计数器/被动恢复、triple/injected/alternate/interleaved/DMA/AUTDLY/过采样、板级 SIMULTANEOUS、语言层多 ADC 方法；
7. **阻塞/真板**：真机 `read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID7/8 校准、Xtensa u16、Pwm `PwmPair.hz`；**所有真板验证 ✗**。

---

## 147 批次·六十七（**不需要真板**）：**文档对账·六十六（PWM 中断 + `irq_count()`）** + 下一批 AVR 侧落点确认（2026-11-12）

### 147.1 文档对账·六十六（task-223）

只改 **7 份 docs + `packages/target/stc/mcs51/target.toml` 注释段**（备份 `/tmp/bk_docs_b66_20261112_154423/`；docs-site 重生成 + `--check` EXIT=0；未碰 crates/PROGRESS/spec）：
- `docs/05`（§3.2 PWM 段新增完整段落）、`docs/17`（8051 行）、`docs/19`（PWMA 单通道行扩写）、`docs/22`（§0 + **T4 138**）、`docs/23`（批次 + **坑清单**）、`docs/26`（第 11 条 PWMA 判据扩写）、`docs/README.md`（**config 44→45 / 方法 110→111**）、`target.toml`。
- 内容：`Pwm(irq = true)` ⇒ **PWMA 更新事件中断**（`PWMA_IER=FEC4H`.B0=UIE + EA；**向量 `00D3H`、次序 26**，§12.3 印刷 **p.373**；XFR 空间 ⇒ `MOVX @DPTR` + `EAXFR=1`（`P_SW2=BAH`.B7，§3.1.2 p.96），§12.4 p.375）；ISR = PUSH ACC/PSW/DPL/DPH → `MOV DPTR,#FEC5H` → **`CLR A`+`MOVX` 写 0 清 `UIF`**（§22.7.9 印刷 **p.817**，**不是写 1 清**）→ 32 位计数 +1 → POP → RETI；初始化写 UIE + `SETB EA` + **幂等置 EAXFR**；主代码起点 **0x30→0xD6**。`irq_count()` 单调读、**只支持两个根位置**、缺 `irq` ⇒ **E8002**、`PwmPair` ⇒ E8002。**C 后端 E8002**（无 `zl_pwm_irq_count`，登记有意的模板例外）。
- **坑清单新增**：`PWMx_SR1.UIF`「由软件清 0」**不是写 1 清**（与 STC 其它标志相反；反空转专门覆盖）。
- 计数归一：**8051 159→160、mcs51 83→84、config 44→45、方法 110→111**（README 同步）；其余与 §146 一致，**无偏差**。
- 门禁：check-docs（31 份 / 489 表 / 428 围栏 / 233 链接 / 57 引用 / 111 错误码）、docsite --check EXIT=0、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条、gen-stdlib **23/45/111/25**、assertions **2863/134**、packages 145/66 全绿。

### 147.2 下一批落点（AVR 侧，未开始 ✗）

219b（8051 ADC + PWM 中断）已整块闭环（§143/§144/§146），8051 侧剩下的中断项（PWMB/PwmPair 中断、CC1..4/触发/COM/刹车中断源、PWM 中断优先级 `IP2.B2=PPWMA`、真实中断时序）都是**同一骨架的复制**、增量价值递减。**下一批转向 AVR 侧的两个已排期项**（都不需要真板，都有交接/落点）：
1. **AVR 帧分配方案①**（task-215 交接有完整落点）：当前 AVR 后端所有函数槽区**全局唯一**（`cg.next_slot` 单调增长到 `record_hi`），空间浪费大；方案① = **按调用图深度分帧区**（同一深度互不调用 ⇒ 可复用），`Σframe → depth × max_frame`。落点：`crates/zl-cgen-avr/src/lib.rs` 的 slot 分配/`Clobber`/`check_call_graph` 附近；验收 = **既有 165 + 150 测试全绿**（产物 SHA 会变，需在文档/台账写清"这是优化、不是语义变更"）+ 新单测证明**深度复用生效**（两个不同深度的函数槽地址可重叠）+ `avr_build` 65 绿。
2. **AVR f32 乘/除软浮点**（先规格后实现）：加法/减法已有（L1b），乘/除缺 ⇒ `a * b`/`a / b` 在 AVR 上 E8002。需按 IEEE-754 binary32 逐步实现（符号/指数/24×24→48 乘法或恢复除法/规格化/RNE，含 0/Inf/NaN 特判），并对 **NaN/Inf/异常标志/舍入模式**逐条点名未做 ✗（与 f32 加减同口径）。验收 = 宿主 sim 真跑（`zl-avr-sim` 可跑 AVR 机器码）+ semantics 单测 + 反空转。
选择理由：这两项都是**用户口径"功能不能少"里的实打实缺口**（f32 乘除是功能、帧分配是性能/容量），且都不依赖真板。

### 147.3 复核（代码自 §146 未变）

```
build ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ｜ 8051 160 ｜ mcs51_build 84 ｜ avr 165+150 ｜ avr_build 65
xtensa 244+4 ｜ xtensa_build 40 ｜ cgen 63 ｜ mir 23 ｜ spec 4 ｜ avr-sim 93 ｜ spec 23/45/111/25 ｜ assertions 2863/134 ｜ packages 145/66
check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

---

## 148 批次·六十八（**不需要真板**）：**AVR/Xtensa 对 `adc_irq`/`adc_irq_priority` 内部标记的显式点名（补"其它后端 e2e"缺口）**（2026-11-12）

### 148.1 背景与改动

§143（ADC 中断）/§144（ADC 优先级）/§146（PWM 中断）落了 8051 的三种内部标记（`adc_irq（…）`、`adc_irq_priority（…）`、`pwm_irq（…）`），当时登记"其它后端靠未知方法路径自然 E8002，未单独加 e2e ✗"。本批补这个缺口，并把诊断质量修正到位：
- **AVR**（`crates/zl-cgen-avr/src/lib.rs`）：此前 `AnalongIn(irq = true)` 落到"**语句位置的 `adc.adc_irq（…）()`**"那条含混报错（note 讲的是"`read()` 的结果要在值位置用"，与真正原因无关）。新增**显式前置点名**：三种标记统一 E8002，note 说清"这是 8051 STC8H 专有的中断实现（ADC 完成中断向量 **002BH**、PWM 更新中断向量 **00D3H** + 32 位计数）；AVR 只用轮询 `read()`、PWM 无更新中断计数 ⇒ 点名未做 ✗（**不静默退回轮询：语义不同**）"。
- **Xtensa**（`crates/zl-cgen-xtensa/src/mir_lower.rs`）：同样加前置匹配臂（在 `write/read/transfer` 分派之前），note 说明 Xtensa 后端未做这些中断采样/计数（不静默退回轮询）。
- **8051 / C 后端不变**；**spec 无变更**（`23/45/111/25` 不变）；无新产物 SHA 变化（只改诊断路径；能构建的程序不受影响）。

### 148.2 证据（真构建 + 计数）

- **`avr_build` 65 passed**（扩展现有 `avr_adc_configs_are_consumed_or_named`，**+2 用例**）：真板级夹具（`arduino/uno` + `microchip/atmega328p`）+ 真源码 `periph adc: AnalogIn(irq = true) on chip.pc0` ⇒ **构建失败 + E8002 且诊断含 `adc_irq（ADC 中断采样）`**；`AnalogIn(irq_priority = 2)` ⇒ **构建失败 + E8002 且诊断含 `adc_irq_priority`**；随后恢复 `AnalogIn` 基线仍能构建（失败现场不留给后续用例）。
- **`xtensa_build` 40 passed**（扩展 `adc_resolution_bits_and_continuous_are_consumed_or_named`，**+2 用例**）：`Adc(irq = true)` / `Adc(irq_priority = 2)` on `chip.gpio4` ⇒ 均**构建失败 + E8002**，诊断分别含 `adc_irq（ADC 中断采样）` / `adc_irq_priority`。
- **无回归**：8051 **160**、mcs51_build **84**、avr 165+150、xtensa 244+4、cgen 63、mir 23、syntax 27、spec 4、avr-sim 93 全绿；`cargo clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib --check` **23/45/111/25**、`check-assertions` **2863/134**、`check-packages` 145/66、`check-docs` ✓ 全绿。
- 未做 ✗：`Pwm(irq = true)` 在 AVR/Xtensa 的同类 e2e 未单独加（共用同一条前置匹配臂，行为与 ADC 标记一致——但仍属未覆盖项，如实登记）；AVR 帧分配方案①、AVR f32 乘/除软浮点仍在 backlog（见 §147.2，**都还没开始**）。

### 148.3 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 160 ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 84 ｜ avr_build 65（扩展 2 用例）｜ xtensa_build 40（扩展 2 用例）
spec **23/45/111/25** ｜ assertions **2863/134** ｜ packages **145/66** ｜ check-docs ✓
（本轮环境仍用 `CARGO_TARGET_DIR=/tmp/zl-lead-t`：默认 `target/` 被旧 cargo 锁占住，非代码问题。）
```

---

## 149 批次·六十九（**不需要真板**）：**`Pwm(irq = true)` 在 AVR/Xtensa 的 e2e 点名（补齐 §148 遗留覆盖面）**（2026-11-12）

### 149.1 改动与证据

§148 把 `adc_irq（…）`/`adc_irq_priority`/`pwm_irq（…）` 三种内部标记在 AVR/Xtensa 的**前置点名**统一到一条匹配臂，但 e2e 只覆盖了 ADC 的两个标记，`pwm_irq` 未单独覆盖。本批补上（**纯测试新增**，无实现改动、无 spec 改动、产物 SHA 不变）：
- **`avr_build` 66 passed**（**+1** `avr_pwm_irq_is_named_not_silently_ignored`）：UNO 真板级夹具（`arduino/uno` + `microchip/atmega328p`）+ 真源码 `periph lamp: Pwm(hz = 1_000, irq = true) on chip.pb1` ⇒ **构建失败 + E8002 且诊断含内部标记 `pwm_irq（PWM 更新中断）`**（证明不静默退回轮询——轮询 `set()` 不会产生"每周期中断计数"，语义不同）。
- **`xtensa_build` 41 passed**（**+1** `pwm_irq_is_named_not_silently_ignored_on_xtensa`）：`periph led: Pwm(hz = 1_000, irq = true) on chip.gpio11`（esp32s3）⇒ **构建失败 + E8002 且诊断含 `pwm_irq（PWM 更新中断）`**。
- 顺带修一条 **clippy `doc list item without indentation`**（AVR 测试文档行以 `+ 32 位计数` 开头被当成 markdown 列表项）⇒ 改为"加 32 位计数"。
- **门禁**：`build --workspace` ✓；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib --check` **23/45/111/25**；`check-assertions` ⇒ **134 文件 / 2867 条**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0；**金标准① esptool 逐字节 ✅ 65856 B、金标准② GD32 ✅**（AVR/Xtensa 只改诊断路径，产物不变）。
- 无回归：8051 **160**、mcs51_build **84**、avr 165+150、xtensa 244+4、cgen 63、mir 23、syntax 27、spec 4、avr-sim 93 全绿。

### 149.2 进度小结与下一批（AVR 帧分配方案① = 大改，需专门批次）

至此 **219b（8051 ADC 完成中断 + ADC 中断优先级 + PWM 更新中断 + 计数 + 其它后端点名）全部收口**；批次·六十八/六十九把"内部标记在其它后端的 e2e"这个遗留覆盖面补齐。**AVR 帧分配方案①** 本轮未动（评估后确认它不是"顺手改"）：
- 现实现是 **task-212 的"全局唯一帧"**（`next_slot` 单调追加、函数结束不恢复，正确但 SRAM ≈ Σframe）；
- 方案① 需要 **两遍 lowering**（pass 1 量每函数 frame high-water → 按调用深度 d 计算 `band(d)=max frame at d` 与 `base(d)=frame_start+Σ_{k<d}band(k)`；pass 2 每函数从 `base(d)` 起、结束恢复到 `base(d)`）+ **调用图深度**（新增 `collect_calls` 走 MIR 语句）+ **与 `RAMEND−64` 外部缓冲竞技场（记录/数组 sret/inout 指针区）的分区公式与"相遇"诊断**；
- 风险：band 布局改写所有 `LDS/STS` 的地址 ⇒ **既有 66 条 `avr_build` 里逐字节断言机器码的用例会大面积变红**（需要逐个更新期望值），且 pass2 必须与 pass1 的分配路径完全一致（否则 band 越界/踩踏）。因此**必须单独立项、按"先测规模再改"的顺序做**（先加"测量 pass 只打印 frame 表"的诊断开关/单测，再切布局，再逐个修 e2e 期望）。
- 同理 **AVR f32 乘/除软浮点**也是独立大项（IEEE-754 binary32 24×24→48 乘法/恢复除法 + 规格化 + RNE + 0/Inf/NaN 特判，加/减已有 L1b 可参照），需要单独的规格批次。
- **下一批建议顺序**（都由 Lead 亲自做、每批独立验收）：① 8051 `PwmPair(irq)`/PWMB 中断、PWM 中断优先级（同骨架复制，风险低）；② 8051 中断环形/发送队列**丢失计数**（lazy 计instrumentation，不改变未使用程序的 SHA）；③ AVR f32 乘/除（先规格后实现）；④ AVR 帧分配方案①（需更新大量 e2e 期望，单独批次）。

### 149.3 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 160 ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 84 ｜ avr_build **66**（+1）｜ xtensa_build **41**（+1）
spec **23/45/111/25** ｜ assertions **2867/134** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
```

---

## 150 批次·七十（**不需要真板**）：**PWM 更新中断静态优先级 `Pwm(irq_priority = N)`（PPWMA/PPWMAH = IP2/IP2H.B2，Lead 亲自实现）** ✅（2026-11-12）

### 150.1 实现（spec → MIR → 8051 三层；AVR/Xtensa 点名）

**背景**：§146 落了 `Pwm(irq = true)` 的更新中断 + 32 位计数，但**没有优先级配置**（`IP2/IP2H` 的 PPWMA/PPWMAH 未接）。本批按 219a（`every priority`）/217（UART `irq_priority`）/144（ADC `irq_priority`）同一口径补齐。
**改动**：
1. **spec**（`spec/stdlib.json` + `zl-spec` 重生成 + `spec/stdlib.md` 行）：`Pwm` config 新增 **`irq_priority: u32`（默认 0）** ⇒ **配置 45→46**、kinds 23 / 方法 111 / 内建 25 不变（`gen-stdlib --check`=**23/46/111/25**）。
2. **MIR**：`node_setting_u32(..., "irq_priority")`；**>3 ⇒ E8002**；`>0` 且 family `Pwm` ⇒ `Lowerer.pwm_irq_prio`；`lower()` 末尾注入内部标记 **`pwm_irq_priority（中断优先级 = N）`**（注意与已有的 `pwm_irq（PWM 更新中断）` 用**带全角括号的完整前缀**区分——沿用 §144 的教训）。
3. **8051 lower**：预扫描该标记 ⇒ `pwm_prio`；**只接受已开 `irq = true` 的 PWM**（否则 **E8002「没有中断就没有优先级」**）；重复配置 ⇒ E8002；`PwmIrqPriority` 紧跟 `PwmIrqInit` 排进 `pwm_init`。
4. **8051 IR**：新 stmt **`PwmIrqPriority { prio }`**（页号/位/语义/“不建模嵌套抢占”）。
5. **8051 emit**：写 **`IP2.B2 = PPWMA` / `IP2H.B2 = PPWMAH`**（`IP2=B5H`/`IP2H=B6H`，**§12.4.3 中断优先级寄存器 印刷 p.386**；4 级编码 `IP2H.B2:IP2.B2`=0..3）；`ORL/ANL` **只改 B2**，与 UART2 的 **PS2/PS2H（B0）**、SPI 的 **PSPI/PSPIH（B1）**、PWMB 的 **PPWMB/PPWMBH（B3）** 不互踩。
6. **AVR/Xtensa**：把新标记 `pwm_irq_priority` 加进它们的前置点名臂（与 `adc_irq_priority` 同路径），note 说明 8051 专有中断实现、未做 ✗（不静默退回轮询）。
**证据等级说明（如实）**：手册 §12.4.3 的 IP2 位表在 PDF 里**排版断行**（`PUSB/PTKSU` 与 `PI2C PCMP PX4 PPWMB PPWMA PSPI PS2` 分两行，位号未逐位标注）；本批的 `PPWMA=B2 / PPWMB=B3` 由**位表顺序 + 本仓库既有 `PS2=B0` 的 UART 优先级实现（批次 217，已复核）交叉确认** ⇒ **证据 B**（不是逐位原文）。若真机不同，需以真板/官方 C 头文件为准；真板未验证 ✗。

### 150.2 证据（真跑/真构建/反空转）

- **`zl-cgen-8051` 161 passed**（+1 `pwm_irq_priority_writes_ip2_bit2_only`）：`prio=3` ⇒ `ORL IP2,#04H`（`43 B5 04`）+ `ORL IP2H,#04H`（`43 B6 04`）；`prio=2` ⇒ `ANL IP2,#0FBH`（`53 B5 FB`）+ `ORL IP2H,#04H`；**与 `UartIrqPriority{uart:2,prio:3}`（PS2=B0 ⇒ `43 B5 01`）并存时两组位都在、互不踩**。
- **`mcs51_build` 84 passed**（同一 e2e 扩 2 个用例）：真板级夹具（24 MHz）+ 真源码 `Pwm(hz = 1_000, irq = true, irq_priority = 2) on chip.p1_0` ⇒ HEX `53 B5 FB` + `43 B6 04`；**`Pwm(hz = 1_000, irq_priority = 2)`（没开 irq）⇒ 构建失败 + E8002 点名 `irq_priority`**。
- **`avr_build` 66 / `xtensa_build` 41**（各扩 1 个用例）：`Pwm(irq_priority = 2)`（没开 `irq`，只注入优先级标记）⇒ 两个后端都**构建失败 + E8002 且诊断含 `pwm_irq_priority`**。
- **反空转（实测红后恢复）**：把 `emit_pwm_irq_priority` 的位掩码 `0x04 → 0x08`（写到 PPWMB/B3）⇒ crate 字节断言**立即红**、e2e 也**红**；恢复后 161 / 84 全绿。
- **门禁**：`build --workspace` ✓；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib --check` **23/46/111/25**；`check-assertions` ⇒ **134 文件 / 2869 条**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0（spec 变更后重生成）；**金标准① esptool 逐字节 ✅ 65856 B、金标准② GD32 ✅**。
- **产物不变边界**：`irq_priority` 缺省/0 ⇒ **不注入、不生成任何优先级位** ⇒ 既有 PWM/UART/Timer0/ADC 等 SHA 不变；写了只多两条 `ORL/ANL`（`IP2/IP2H` 的 B2）。
- **未做 ✗**：**PWMB 中断（`00DBH`/`PWMB_IER=FEE4H`/`PWMB_SR1=FEE5H`）与 `PwmPair(irq = true)`**（PwmPair 的 PPWMB 优先级同理未接）、CC1..CC4/触发/COM/刹车中断源、真实中断时序/嵌套/排队（Exec8051 无派发）、**真板 ✗**；**IP2 位号证据等级 B**（见 150.1）。

### 150.3 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 **161** ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build **84** ｜ avr_build **66** ｜ xtensa_build **41**
spec **23/46/111/25** ｜ assertions **2869/134** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
（环境：默认 `target/` 仍被旧 cargo 锁占用 ⇒ 验证走 `CARGO_TARGET_DIR=/tmp/zl-lead-t`，结论等价、非代码问题。）
```

---

## 151 批次·七十一（**不需要真板**）：**`PwmPair(irq = true)` + `irq_priority` + `irq_count()`（PwmPair 的更新中断就是 PWMA 更新中断，Lead 亲自实现）** ✅（2026-11-12）

### 151.1 关键事实与设计（为什么不走 PWMB / 00DBH）

复核 8051 后端的 `PwmPair` 实现（`crates/zl-cgen-8051/src/ir.rs` 的 `PwmPairInit` 文档 + `emit_pwm_pair_init`）：**8051 的 `PwmPair` 是 PWMA 通道 1 的 PWM1P/PWM1N 互补输出**（C1PS=00/01），**不是 PWMB**。因此：
- 它的"更新事件中断"就是 **PWMA 更新中断**：向量 **`00D3H`**、使能 `PWMA_IER(FEC4H).B0=UIE`、状态 `PWMA_SR1(FEC5H).B0=UIF`（**写 0 清**，§22.7.9 印刷 **p.817**）、优先级 `IP2/IP2H` 的 **PPWMA(B2)**；
- **PWMB 中断（`00DBH`/`PWMB_IER=FEE4H`/`PWMB_SR1=FEE5H`）在本后端"不适用"**：没有 PWMB 输出通道实现（`PwmPair` 走 PWMA）⇒ 强行加 PWMB ISR 会是**没有触发源的空壳**。本批如实登记为"未做 ✗（缺 PWMB 通道支持）"，而不是假实现一个永不触发的 ISR。
- 因为共用同一条向量/同一个计数器 ⇒ **单实例限制**：同一程序里 `Pwm` 与 `PwmPair` 只能有一个开 `irq`（两个都开 ⇒ **E8002** 点名，不静默抢计数）。
- 仍要求 **PWM 实际启动**（`set()`/`enable()` 至少之一）——否则更新事件天然不会发生；这是真实行为，不假造"自动启动"。

### 151.2 实现（spec → MIR → 8051；C 后端点名）

1. **spec**：`PwmPair` config 新增 **`irq: bool`（默认 false）** + **`irq_priority: u32`（默认 0）**、methods 新增 **`irq_count() -> u32`** ⇒ **配置 46→48、方法 111→112**（kinds 23 / 内建 25 不变；`gen-stdlib --check`=**23/48/112/25**）；`spec/stdlib.md` 三行已补。
2. **MIR**：`pwm_irq` / `pwm_irq_priority` 的收集条件从 family `Pwm` 扩到 **`Pwm` | `PwmPair`**（标记同名——8051 侧本来就该合并到同一条 PWMA 向量）。
3. **8051 lower**：预扫描 `pwm_irq（`/`pwm_irq_priority` 时接受 `PwmPair`；**单实例检查**（已请求过 → E8002）；`pwm_irq_count_stmt` 的 kind 校验放宽到 `Pwm`/`PwmPair`（前缀本就匹配 "Pwm"）。
4. **emit / IR**：**无新增代码**——`PwmIrqInit`（`ORL P_SW2,#80H` EAXFR + `MOV DPTR,#FEC4H`+`MOV A,#01H`+`MOVX @DPTR,A` + `SETB EA`）、`PwmIrqPriority`（`IP2/IP2H` B2）、`PwmIrqCount`、ISR（PUSH ACC/PSW/DPL/DPH → 写 0 清 UIF → 32 位计数 +1 → POP → RETI）**全部复用**（这也是复用设计的直接证据：产物字节与 `Pwm(irq)` 同形）。
5. **C 后端**：`PwmPair.irq_count()` 也声明级 **E8002**（C 无 `zl_pwm_irq_count` 符号），`spec_c_templates_match_runtime_header` 的例外从 `Pwm` 扩到 `Pwm`|`PwmPair`。
6. **AVR/Xtensa**：已有前置点名臂按 `pwm_irq（`/`pwm_irq_priority` 前缀匹配 ⇒ **`PwmPair(irq)` 自动被点名**（无需改动）。

### 151.3 证据（真构建 + 反空转）

- **`mcs51_build` 85 passed**（+1 `mcs51_pwmpair_irq_and_count_build`，真板级夹具 24 MHz + 真源码）：
  ① `periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000, irq = true, irq_priority = 2) on (chip.p1_0, chip.p1_1)` + `state.n = drv.irq_count()` ⇒ 真构建；HEX 逐字节断言 **`00D3H=02`**、`43 BA 80`（EAXFR）、`90 FE C4`+`74 01`（UIE）、`D2 AF`（SETB EA）、ISR 的 `C0 E0 C0 D0 C0 82 C0 83`/`90 FE C5`/`E4`/`D0 83 D0 82 D0 D0 D0 E0`、末尾 `32`（RETI）、`53 B5 FB`+`43 B6 04`（PPWMA=B2 优先级）；
  ② `PwmPair(irq_priority = 2)`（**没开 irq**）⇒ **构建失败 + E8002 点名 `irq_priority`**；
  ③ `Pwm(irq)` 与 `PwmPair(irq)` **同时开**（不同引脚：P2.0 与 P1.0/P1.1）⇒ **构建失败 + E8002 点名单实例限制**。
- **反空转（实测红后恢复）**：把单实例检查改成 `if false`（去掉 E8002）⇒ 两个实例开 irq 的用例**立即红**；恢复后 85 全绿。
- **无回归**：8051 **161**、avr 165+150、avr_build 66、xtensa 244+4、xtensa_build 41、cgen 63、mir 23、syntax 27、spec 4、avr-sim 93 全绿；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib` **23/48/112/25**；`check-assertions` **2873/134**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0；**金标准① ✅ 65856 B、金标准② ✅**。
- **产物不变边界**：`irq` 缺省/`irq_priority` 0 ⇒ **不注入、不生成向量/ISR/计数槽/优先级位** ⇒ 既有 `PwmPair` 夹具（`set`/死区/`PWMA_DTR`/互补）与 `Pwm`/UART/Timer0/ADC 等 SHA 不变。
- **未做 ✗**：**PWMB 中断（`00DBH`）**（缺 PWMB 输出通道支持；PwmPair 走 PWMA，强行加会是空 ISR ⇒ 不做假实现）、`PwmPair` 的 CC1..CC4/触发/COM/刹车中断源、`irq_count()` 的清零/取走变体与任意表达式位置、真实中断时序/嵌套/排队（Exec8051 无派发）、**真板 ✗**。

### 151.4 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 **161** ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build **85**（+1）｜ avr_build 66 ｜ xtensa_build 41
spec **23/48/112/25** ｜ assertions **2873/134** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
（环境：默认 `target/` 仍被旧 cargo 锁占用 ⇒ 验证走 `CARGO_TARGET_DIR=/tmp/zl-lead-t`，结论等价、非代码问题。）
```

---

## 152 批次·七十二（**不需要真板**）：**UART 发送队列丢弃计数 `tx_dropped()`（lazy 插桩，`tx_interrupt` 模式；Lead 亲自实现）** ✅（2026-11-12）

### 152.1 背景与实现

`tx_interrupt = true` 的写路径是**非阻塞入队**（32 B 环、可用 31 + 首字节立即启动），队列满时**丢弃新字节**；此前 `tx_dropped()` 在该模式下是 **E8002 点名**（"没有发送队列"——其实有队列，只是没计数）。本批补上**丢失计数**，并保持 **lazy 插桩**：只有真的调用过 `tx_dropped()` 的串口才多出计数/读取指令（其余程序产物逐字节不变，既有 86 组 e2e 全绿）。
**改动 3 层**：
1. **IR**：`Stmt::UartTxWrite` 新增 `drop: Option<String>`（计数槽名；`None` = 不计数）；新 stmt **`UartTxQueueDropped { dst, counter }`**（把 u16 计数**零扩展**搬进 u32 目标；与行缓冲模式的 `UartTxDropped` 是**不同的槽**——那是写超时计数）。
2. **8051 lower**：
   - 新 **递归预扫描** `collect_method_handles(stmts, "tx_dropped", …)`（走 `let`/赋值右值、`if` 分支、循环体、`for`、`match` 分支、`assert`/`return`，`Expr` 侧递归到调用实参/二元/索引/记录字面量/if-match 等）⇒ 只有用到的实例才 `declare("__zl_uart{n}_txdrop", u16)` 并在 `UartTxState.drop` 记名；
   - `UartTxWrite` 构造处带上 `drop`；
   - 新根位置拦截 `uart_queue_dropped_stmt`：`let n = u.tx_dropped()` / `state.n = u.tx_dropped()` ⇒ `UartTxQueueDropped`；只对**有发送队列**的实例生效（否则交给既有路径：行缓冲写超时计数或既有 E8002），替身/带实参 ⇒ 点名。
3. **8051 emit**：
   - `emit_uart_tx_write` 在**队列满**（`(head+1)&0x1F == tail`）分支里：若 `drop` 存在 ⇒ **u16 计数 +1**（低字节回绕进位；**不饱和，65535 后回绕**——与行缓冲 `$rxdrop` 的"饱和"口径不同，如实点名 ✗），然后照旧丢弃新字节；`drop = None` 时**字节序列与之前完全一致**；
   - 新 `emit_uart_tx_queue_dropped`：`MOV A,direct`×2 + `MOV direct,A`×2 + 两条 `MOV direct,#0`（零扩展到 u32）；
   - 补 4 处穷举 match（clock/r0/xdata/clobber）+ 分派；`emit_uart_tx_write` 参数 8 个 ⇒ `#[allow(clippy::too_many_arguments)]`（带理由注释）。
**未改 spec**（`tx_dropped()` 方法早已存在）⇒ `spec 23/48/112/25` 不变；C 端真机运行时的 `tx_dropped()` 语义不变（本批只改 8051）。

### 152.2 证据（Exec 真跑 + 真构建 + 反空转）

- **`zl-cgen-8051` 162 passed**（+1 `uart_tx_queue_dropped_counts_only_when_used`）：
  ① **Exec8051 真跑**——写 33 个单字节进 32 B 环（首字节立即启动吞 1、31 入队、**1 丢弃**）⇒ 计数 = **1**、`tx_dropped()` 读出 = **1**（u16 零扩展）；
  ② **lazy 验证**——用户没用 `tx_dropped()` 时**不分配计数槽**（`ram.lookup` 为 `None`）且产物更短（`img2.code.len() < img.code.len()`）。
- **`mcs51_build` 86 passed**（+1 `mcs51_uart_tx_queue_dropped_is_counted_when_used`，真板级夹具 24 MHz + 真源码 `Uart(baud = 115_200, tx_interrupt = true) on chip.p3_1` + 40 字节字符串写）：① 不读计数基线可构建；② `state.d = console.tx_dropped()` **可构建、无 E8002、产物变长**；③ **`rx_dropped()` 在纯 `rx_interrupt` 模式仍 E8002 点名**（环形缓冲丢弃计数本批未做 ✗，不假实现）。
- **反空转（实测）**：把满分支里的计数代码短路（`if let Some(counter) = drop && false`）⇒ **Exec 真跑断言立即红**（计数 0 ≠ 1）；恢复后 162/86 全绿。**如实说明**：e2e 的"产物变长"断言对"去掉自增"不敏感（读取指令仍在），所以**反空转的锚是 Exec 真跑那条**，不是长度断言。
- **门禁**：`build --workspace` ✓；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**（修了两条：`let…else` 用 `?`、`too_many_arguments` 显式 allow+理由）；`gen-stdlib` **23/48/112/25**；`check-assertions` **2875/134**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0；**金标准① ✅ 65856 B、金标准② ✅**。
- **产物不变边界**：未调用 `tx_dropped()` ⇒ 不分配计数槽、写路径字节**完全不变** ⇒ 既有 tx_interrupt/uart 夹具 SHA 不变（86 组 e2e 全绿为证）。
- **未做 ✗**：**环形缓冲 `rx_dropped()`（`rx_interrupt` 模式）仍 E8002**（ISR 里判满需要 tail 地址 + 每字节多一条比较，且会改既有 UART 接收 ISR 字节序列 ⇒ 需专门的 lazy 设计）；发送计数**不饱和**（u16 回绕，与行缓冲饱和口径不同）；`tx_dropped()` 的任意表达式位置；真实中断时序/嵌套；**真板 ✗**。

### 152.3 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 **162** ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build **86**（+1）｜ avr_build 66 ｜ xtensa_build 41
spec **23/48/112/25** ｜ assertions **2875/134** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
（环境：默认 `target/` 仍被旧 cargo 锁占用 ⇒ 验证走 `CARGO_TARGET_DIR=/tmp/zl-lead-t`，结论等价、非代码问题。）
```

---

## 153 批次·七十三（**不需要真板**）：**UART 环形缓冲覆盖计数 `rx_dropped()`（`rx_interrupt` 模式，lazy ISR 插桩；Lead 亲自实现）** ✅（2026-11-12）

### 153.1 实现

§152 补了发送队列的 `tx_dropped()`；环形缓冲 `rx_dropped()` 当时仍是 E8002（"ISR 判满需 tail 地址 + 每字节多一条比较，且会改既有接收 ISR 字节序列"）。本批按 **lazy ISR 插桩**把这个缺口补上，既有接收 ISR 字节序列保持不变：
1. **IR**：`Stmt::UartIsr` 新增 **`rx_drop: Option<(tail, counter)>`**（`None` ⇒ ISR 字节与旧版完全一致）；新 stmt **`UartRingDropped { dst, counter }`**（u16 计数零扩展进 u32 目标）。
2. **8051 lower**：`UartRxState` 加 `drop: Option<String>`；**递归预扫描** `rx_dropped`（复用 §152 的 `collect_method_handles`）⇒ 只有用到的实例才声明 `__zl_uart{n}_rxdrop`（u16）；`UartIsr` 构造带 `(tail, counter)`；新根位置拦截 `uart_ring_dropped_stmt`：`let n = u.rx_dropped()` / `state.n = u.rx_dropped()` ⇒ `UartRingDropped`（只对有接收环的实例生效；替身/带实参点名；行缓冲模式仍走自己的行溢出计数槽）。
3. **8051 emit**：`emit_uart_isr` 增 `rx_drop` 参数；在**接收字节入环前**插"判满 + 计数"序列：`MOV A,head; ADD A,#1; ANL A,#1F; CJNE A,tail,not_full` ⇒ 满则 **u16 计数 +1（低字节回绕进位，不饱和 ✗）**；rx-only 与 rx+tx 两条路径都插（同样 lazy）。新 `emit_uart_ring_dropped`（同 `tx` 版：2×`MOV A,direct`+2×`MOV direct,A`+两条 `MOV direct,#0`）；补 4 处穷举 match + 分派。
**语义如实说明（重要）**：8051 环形缓冲满时既有策略是**覆盖最旧未读字节**（不是丢弃新字节）⇒ `rx_dropped()` 的计数语义 = **"覆盖最旧未读字节的事件次数"**，不是"丢弃新字节"。本批**不改变**覆盖策略，只把事件次数暴露出来（改策略会破坏既有行为/SHA）。

### 153.2 证据（Exec 真跑 + 真构建 + 反空转）

- **`zl-cgen-8051` 163 passed**（+1 `uart_ring_dropped_counts_overwrites_only_when_used`）：**Exec8051 真跑** —— 预置 head=31/tail=0（环满）跑一次 ISR ⇒ 计数 **1**、head 前进到 0；再跑一次（head=0、next=1≠tail）⇒ 计数**仍 1**（证明判满条件对）；主程序 `UartRingDropped` 读出 u16 零扩展；**不插桩版本**不分配计数槽且产物更短（lazy）。
- **`mcs51_build` 86 passed**（扩展 `mcs51_uart_tx_queue_dropped_is_counted_when_used`）：真板级夹具 24 MHz + 真源码 `Uart(baud = 115_200, rx_interrupt = true) on chip.p3_1` + `state.d = console.rx_dropped()` ⇒ **可构建、无 E8002、产物比不读计数版本长**（lazy 判满计数）；上一批的 `tx_dropped()` 断言全保留。
- **反空转（实测红后恢复）**：把 rx-only 路径的计数块短路（`&& false`）⇒ **Exec 真跑断言红**（计数 0≠1）；恢复后 163/86 全绿。
- **门禁**：`build --workspace` ✓；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib` **23/48/112/25**（本批未改 spec）；`check-assertions` **2875/134**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0；**金标准① ✅ 65856 B、金标准② ✅**。
- **产物不变边界**：未调用 `rx_dropped()` ⇒ 不分配计数槽、**接收 ISR 字节完全不变** ⇒ 既有 UART 接收/组合夹具 SHA 不变（86 组 e2e 全绿为证）。
- **未做 ✗**：计数**不饱和**（u16 回绕；行缓冲 `$rxdrop` 是饱和，口径不同）；`rx_dropped()` 的任意表达式位置；真实中断时序/嵌套/排队（Exec8051 无派发）；**真板 ✗**。

### 153.3 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 **163** ｜ zl-cgen-avr 165 + semantics 150 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 86 ｜ avr_build 66 ｜ xtensa_build 41
spec **23/48/112/25** ｜ assertions **2875/134** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
（环境：默认 `target/` 仍被旧 cargo 锁占用 ⇒ 验证走 `CARGO_TARGET_DIR=/tmp/zl-lead-t`，结论等价、非代码问题。）
```

---

## 154 批次·七十四（**不需要真板**）：**AVR 运行时 u32 乘法 `*`（`__zl_u32_mul` 移位加助手；Lead 亲自实现）** ✅（2026-11-12）

### 154.1 背景与实现

AVR 只有 8 位 `MUL Rd,Rr`（结果 `R1:R0`）。既有实现：u8 一条 MUL、u16 三条 MUL 内联；**u32 乘法是 E8002 点名**（"要 10 次 MUL + 4 字节进位链，本骨架不做"）。本批补上 —— 不改指令编码、不加新汇编，而是**合成 MIR 助手**（沿用 f32 加/减助手路线 A2）：
1. **新模块 `crates/zl-cgen-avr/src/mul_soft.rs`**：
   ```text
   __zl_u32_mul(a: u32, b: u32) -> u32
     r = 0; x = a; y = b;
     while y != 0 { if (y & 1) != 0 { r = r +% x }; x = x +% x; y = y >> 1 }
     return r
   ```
   * 语义 = **模 2³²**（与 u16 `MUL` 低 16 位同口径；`+%` 与 `<<1`（用 `x+x`）都按模 2³² 回绕）；
   * 只用到既有能力（u32 加/移位/比较/`if`/`while`/`let`）⇒ 复用现有 codegen，无新 ABI；
   * 触发检测 `needs_helpers`：只有程序里存在**运行时** u32 `*`（至少一个非常量操作数）才追加助手 ⇒ **不用乘法的程序产物逐字节不变**；
   * 源码占用保留名 `__zl_u32_mul` ⇒ lower 报 E8002（不静默改名）。
2. **codegen**（`crates/zl-cgen-avr/src/lib.rs`）：`BinOp::Mul` 在 u32 时不再 E8002，改走 `emit_u32_mul_helper`——与 f32 助手同一套 ABI（a→r24,r25,r22,r23；b→r20,r21,r18,r19；返回 u32→r24,r25,r22,r23，第 2/3 字节搬回 ACC）。u8/u16 仍走内联 MUL（字节序列不变）。
**性能如实点名 ✗**：这是 32 轮"移位加"循环，**不是最优实现**（真机单次乘法约数百~上千周期；宿主 sim 预算要 >1000 周期才跑完）。后续可用 10 次 MUL + 进位链优化（本批不做）。

### 154.2 证据（sim 真跑 + 真构建 + 反空转）

- **`zl-cgen-avr` 165 passed**（同一测试 `multiplication_lowers_to_mul_for_u8_and_u16_and_names_u32` 改写：u8/u16 的 MUL 条数断言保留；u32 由"应 ERROR"改为"**应成功**、产物里有 4 字节 `CALL`（0x940E 族）、**无内联 MUL**"）。
- **`zl-cgen-avr` semantics 154 passed（+4，全部 `zl-avr-sim` 跑真机器码）**：
  ① `semantics_u32_mul_runtime`：`mul32(100000, 30) = 3_000_000`；
  ② `semantics_u32_mul_wraps_mod_2_32`：`mul32(0xFFFF_FFFF, 2) = 0xFFFF_FFFE`（模 2³²、不 trap）；
  ③ `semantics_u32_mul_crosses_32_bit_boundary`：`0x1_0000 × 0x1_0001 = 0x1_0001_0000` ⇒ 低 32 位 **`0x0001_0000`**（验证 4 字节进位链）；
  ④ `semantics_u32_mul_mixes_with_add`：`mul32(1000,1000) + 1000 = 1_001_000`（与加法混合）。
- **反空转（实测红后恢复）**：把助手里 `if (y&1) { r += x }` 的累加语句删掉（结果恒 0）⇒ **3 条 sim 断言立即红**（`wraps` 那条因为期望值恰好也退化？实测也红）；恢复后 4 条全绿。
- **无回归**：8051 **163**、mcs51_build **86**、avr 165、avr_build 66、xtensa 244+4、xtensa_build 41、cgen 63、mir 23、syntax 27、spec 4、avr-sim 93 全绿；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib` **23/48/112/25**（未改 spec）；`check-assertions` **2888/134**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0；**金标准① ✅ 65856 B、金标准② ✅**。
- **产物不变边界**：不用运行时 u32 `*` ⇒ **不追加助手、产物逐字节不变**（既有 avr_build 66 组夹具全绿为证）；u8/u16 乘法字节序列不变。
- **未做 ✗**：**AVR f32 乘/除**（仍 E8002；f32 乘法需要 24×24→48 位乘法 + 规格化，本批的 u32 低 32 位助手**不能直接复用**）、**u64 乘法**、u32 乘法的 MUL 进位链优化（性能）、真板 ✗。

### 154.3 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 163 ｜ zl-cgen-avr **165** + semantics **154**（+4）｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 86 ｜ avr_build 66 ｜ xtensa_build 41
spec **23/48/112/25** ｜ assertions **2888/134** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
（环境：默认 `target/` 仍被旧 cargo 锁占用 ⇒ 验证走 `CARGO_TARGET_DIR=/tmp/zl-lead-t`，结论等价、非代码问题。）
```

---

## 155 批次·七十五（**不需要真板**）：**文档对账·七十四（AVR u32 乘法）** + **AVR f32 乘法设计定稿（实现待下一批）**（2026-11-12）

### 155.1 文档对账·七十四（task-228）

只改 **10 份 docs**（备份 `/tmp/bk_docs_b74_20261113_092611/`；docs-site 重生成 + `--check` EXIT=0；未碰 spec/crates/PROGRESS/target.toml）：
- `docs/17`：删掉「不支持的一律 E8002：u32 乘法」并把该决定改为**已落地**，新增完整实现段（`mul_soft.rs`、`__zl_u32_mul` 循环、模 2³²、lazy、
  u8/u16 内联 MUL 不变、保留名 E8002、`emit_u32_mul_helper` ABI）。
- `docs/19`（AVR `-`·`*` 行标题/结论/sim 证据；计数 AVR 161→**165**、semantics 150→**154**、`semantics.rs` 74→154）、`docs/22`（§0 ✅ + **T4 143**；H4 行改已落地）、`docs/23`（批次 + 坑清单：性能未优化/模 2³²/u8·u16 不变/不用乘法产物不变）、`docs/26`（AVR u32 乘法判据 + 反汇编核对 4 字节 CALL、无内联 MUL）、`docs/15`/`docs/16`/`docs/21`/`docs/25`/`docs/05` 清除**所有**「AVR u32 乘法 E8002/未做」过期断言并加"批时快照 vs 当前全局"计数口径注（48 处 `semantics 150` 快照不改历史、只加注）。
- 计数归一实测：**avr 165 + semantics 154**、8051 163、mcs51 86、avr_build 66、xtensa 244+4、xtensa_build 41、cgen 63、avr-sim 93、spec **23/48/112/25**、assertions **2888/134**；无偏差。
- 门禁：check-docs（92 行/489 表/428 围栏/233 链接/57 引用）、gen-docs-site+`--check` EXIT=0、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条全绿。

### 155.2 AVR f32 乘法：设计定稿（**实现未开始 ✗**）

**目标**：AVR `f32 * f32` 从 E8002 变成真实现（`__zl_f32_mul` 助手，路线同 f32 加/减的 A2：MIR 函数 + 既有 u32 能力）。**难点** = AVR 无 u64、无变量移位指令；本批已定的算法（下一批照此落）：
1. **符号/解包**：`sign = sa ^ sb`；`ea/ma`、`eb/mb` 照 f32 add 的既有解包（含**非规格化输入归一化**，L1b 已有先例）。
2. **特判（顺序）**：任一 NaN ⇒ `QNAN`；`inf × 0` ⇒ NaN；`inf × 非 0` ⇒ ±Inf；0 × 有限 ⇒ ±0（保符号）；其余进入有限乘法。
3. **48 位积（无 u64 的拆法）**：`A = ah·2^16 + al`、`B = bh·2^16 + bl`（`ah/bh < 2^8`、`al/bl < 2^16`，均为 u32 运算）：
   - `lo0 = al*bl`（≤ `(2^16-1)^2 < 2^32`，u32 安全）；
   - `mid = ah*bl + al*bh`（≤ `2^25`）；
   - `lo = lo0 +% (mid << 16)`，并**显式判进位**（`lo < lo0` ⇒ carry=1；`mid<<16` 可能 0，用"加前/加后比较"两段判）；
   - `hi = ah*bh + (mid >> 16) + carry`（≤ `2^16+2^9+1`）；
   - 48 位积 = `hi:lo`（高位在 `hi` 低 48−32=16 位上）。
4. **规格化**：若 bit47=1 ⇒ `hi:lo` 右移 1 位（`lo` 最低位进 **sticky**）；否则左移（或直接按"前导零计数"左移到 bit47）。指数 `E = ea + eb − 127`，移位同步修正。
5. **取 24 位 + RNE**：`M24 = (hi:lo) >> 23` 取 24 位，低 23 位拆成 **guard/round/sticky**，按"RNE（G=1 且 (R=1 或 sticky 或 M24 最低位=1) ⇒ +1）"；进位到 2^24 ⇒ `M24 >>= 1, E += 1`。
6. **打包/边界**：`E ≥ 255` ⇒ ±Inf；`E ≤ 0` ⇒ **gradual underflow**（`k = 1−E` 次 `shr_sticky`，再 RNE，与 L1b 的 add/sub 同口径；结果 0 ⇒ ±0）；否则 `exp=E, frac=M24 & 0x7F_FFFF`。
7. **验证计划（下一批）**：`zl-avr-sim` 真跑——`2.0*3.0=6.0`、`1.5*2.5=3.75`、`-2.0*3.0=-6.0`、`0.0*Inf=NaN`、`Inf*2=Inf`、`1e-45 附近 underflow`、`1.0*1.0000001`（RNE 进位）、大数上溢 ⇒ Inf；与 Rust 的 f32 逐位比对（辅助函数把 u32 位模式取回）；**反空转**：故意把 sticky 丢掉 ⇒ 相关用例红。**真板 ✗**。
**未做中的其它项不变**：AVR f32 除法（恢复除法，另开一批）、`f32→i32`（需 i32 类型）、NaN payload/异常标志/其它舍入模式、u64 乘法、u32 乘法性能优化（10 次 MUL + 进位链）。

### 155.3 复核（代码自 §154 未变）

```
build ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ｜ avr 165 + semantics 154 ｜ 8051 163 ｜ mcs51 86 ｜ avr_build 66
xtensa 244+4 ｜ xtensa_build 41 ｜ cgen 63 ｜ mir 23 ｜ syntax 27 ｜ spec 4 ｜ avr-sim 93 ｜ spec 23/48/112/25 ｜ assertions 2888/134 ｜ packages 145/66
check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

---

## 156 批次·七十六（**不需要真板**）：**AVR 运行时 f32 乘法 `*`（`__zl_f32_mul` 软浮点助手）+ 修 MIR「f32 负常量初值丢符号」真 bug（Lead 亲自实现）** ✅（2026-11-12）

### 156.1 AVR f32 乘法（`__zl_f32_mul`）

按 §155.2 的设计落地（`crates/zl-cgen-avr/src/f32_soft.rs`）：
1. **解包 + 特判**：符号/指数/尾数解包；**非 0 非规格化输入归一化**（与 L1b 同口径）；特判顺序 = 任一 NaN ⇒ `QNAN`；`Inf × 0` ⇒ NaN；`Inf × 非 0` ⇒ ±Inf；`0 × 有限` ⇒ **±0（保符号）**。
2. **48 位积（无 u64、无变量移位）**：**24 轮移位加**——`while i<24 { if y&1 { (p_hi,p_lo) += (x_hi,x_lo) 带进位 }; x <<= 1（48 位，先取 bit31）; y >>= 1 }`；只用 u32 加/`>>1`/`+x` 左移。
3. **规格化 + RNE**：`lead = 47/46`（`p_hi & 0x8000`）⇒ 右移 `lead−26` 位得 27 位 `[M|G|R|S]`（移出位并进 sticky）；`E_raw = rawA+rawB+lead−173`（内部 `E=E_raw+E_OFF`）；**RNE**：`G && (R || S || (M&1))` ⇒ `M+1`，进位到 `2^24` ⇒ `M>>=1, E+=1`。
4. **边界**：`E_raw ≥ 255` ⇒ ±Inf；`E_raw ≤ 0` ⇒ **gradual underflow**（`k=1−E_raw` 次 shr，**guard = 最后一次移出的位**、其余进 sticky，再 RNE；舍入到 `2^23` ⇒ 最小正常数 `e=1`；否则非规格化位模式）；`0` 结果保符号（±0）。
5. **codegen**：`BinOp::Mul/MulWrap` 在 f32 时改走 `emit_f32_helper_call`（选 `__zl_f32_mul`，ABI 同 add/sub）；**除法仍 E8002**（文案改为只点名 `f32 除法`）。
**性能如实点名 ✗**：24 轮 × 每轮约 31 次单比特移位判断 ⇒ 真机**数万周期/次乘法**（`zl-avr-sim` 预算需百万级）；后续可用 24×24 位内联乘法/查表优化（未做）。

### 156.2 顺带修的真 bug：MIR 常量折叠里 **f32 负常量丢符号**

测试 `-2.0 × 3.0` 时先发现**状态初值 `a: f32 = -2.0` 被静默存成 +2.0**（AVR sim 实测 `0x40000000`）。根因在 `crates/zl-mir/src/lib.rs` 的 `const_value` 一元负号分支：
```rust
match self.const_value(inner)? { Const::Int(v) => Some(Const::Int(-v)), Const::Float(v) => Some(Const::Float(-v)), other => Some(other) }
```
**修复前** `Const::Float` 落进 `other` **原样返回**（不取负）⇒ 所有后端的 f32 负常量**状态初值**都丢符号（表达式位置的 `-2.0` 正常，因为走运行时/折叠的另一条路径）。修复后加回归测试 `semantics_f32_negative_init_literal_keeps_sign`（断言存成 `0xC0000000`）。**这是本批最大的额外收获：一个跨后端的语义 bug。**

### 156.3 证据（sim 真跑 + 真构建 + 反空转）

- **`zl-cgen-avr` semantics 158 passed（+4）**：
  ① `semantics_f32_mul_basics_match_host`：`2.0×3.0`、`1.5×2.5`、`-2.0×3.0`、`-2.0×-3.0`、`0.0×3.0`、`-0.0×3.0`、**`1e30×1e30 ⇒ +Inf`** —— 全部与 host `f32` **逐位相同**；
  ② `semantics_f32_mul_subnormal_and_underflow`：`1e-20×1e-20 = 1e-40`（非规格化结果）、`1e-30×1e-20 → 0`、`1e-30×-1e-20 → -0` —— 逐位相同（这条抓到并修掉了"guard 取成第一个移出位"的 off-by-one）；
  ③ `semantics_f32_mul_then_add_matches_host`：`(3.5×0.5)+0.25`（乘/加助手串联）；
  ④ `semantics_f32_negative_init_literal_keeps_sign`（156.2 的回归）。
- **`zl-cgen-avr` 165 passed**（`semantics_f32_runtime_ops_point_named` 更新：加法/乘法"能编"，**除法仍 E8002 且文案只剩 `f32 除法`**）。
- **`avr_build` 66 passed**（`avr_f32_arithmetic_rejected_by_backend` 改名为 `avr_f32_arithmetic_supported_mul_div_named`：`mulf(a,b)=a*b` **真构建成功、无 E8002**；`divf(a,b)=a/b` **构建失败 + E8002 点名 `f32 除法`**；同夹具的其余 6 个 f32 e2e 全绿）。
- **反空转（实测红后恢复）**：把正常结果打包里的 `sign` 抹成 0 ⇒ `semantics_f32_mul_basics_match_host`（负号用例）**立即红**；恢复后 3 条 sim 乘法测试全绿。
- **门禁**：`build --workspace` ✓；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib` **23/48/112/25**（未改 spec）；`check-assertions` **2900/134**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0；**金标准① ✅ 65856 B、金标准② ✅**。
- **产物不变边界**：不用运行时 f32 `*` ⇒ 不追加 `__zl_f32_mul`、产物不变；`+`/`-` 助手的字节序列不变（只在 `synth_helpers` 末尾多一个未用的函数——不，lazy 检测 ⇒ 不用乘法的程序连函数都不追加）。**唯一例外**：MIR 负 f32 初值修复会让"含 f32 负常量状态初值"的程序产物改变（**这是修 bug，非退化**）。
- **未做 ✗**：**AVR f32 除法**（恢复除法，仍 E8002）、`f32→i32`（需 i32 类型）、NaN payload/异常标志/其它舍入模式、f32 性能优化（数万周期/乘法）、u64 乘法、u32 乘法性能、**真板 ✗**。

### 156.4 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 163 ｜ zl-cgen-avr **165** + semantics **158**（+4）｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 86 ｜ avr_build **66** ｜ xtensa_build 41
spec **23/48/112/25** ｜ assertions **2900/134** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
（环境：默认 `target/` 仍被旧 cargo 锁占用 ⇒ 验证走 `CARGO_TARGET_DIR=/tmp/zl-lead-t`，结论等价、非代码问题。）
```

---

## 157 批次·七十七（**不需要真板**）：**文档对账·七十六（AVR f32 乘法 + MIR 负初值 bug）** + **AVR f32 除法设计定稿（实现待下一批）**（2026-11-12）

### 157.1 文档对账·七十六（task-229）

只改 **6 份 docs**（备份 `/tmp/bk_docs_b76_20261113_142156/`；docs-site 重生成 + `--check` EXIT=0；未碰 spec/crates/PROGRESS）：
- `docs/05`（f32 L1a/L1b 段：未做改为"**除法**软浮点（乘法已实现）"+ 新增完整 f32 乘法段与 **MIR bug 坑清单**）、`docs/17`（AVR 能力段同上）、`docs/19`（AVR f32 行：新增 f32 乘法证据 + MIR bug + 产物边界）、`docs/22`（§0 ✅ + **T4 144**；所有「f32 乘/除 E8002」改成分母口径「**除法**仍 E8002（乘法已实现）」）、`docs/23`（批次 + 坑清单：MIR 一元负号常量折叠落 `other` 丢符号、对所有 Const 变体都要分别处理）、`docs/26`（AVR 判据新增 f32 乘法判据 + **负初值回归判据**：修复前 `0x40000000` / 修复后 `0xC0000000`）。
- 计数归一：docs 内 semantics 154→**158**（口径注：task-219c +4、task-219d +4）；**avr 165 + semantics 158、avr_build 66、8051 163、mcs51 86、xtensa 244+4、xtensa_build 41、cgen 63、avr-sim 93、spec 23/48/112/25、assertions 2900/134**，无偏差。
- 门禁：check-docs（92 行/489 表/428 围栏/233 链接/57 引用）、docsite --check EXIT=0、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条全绿；**文档中已无「AVR f32 乘法未做/E8002」过期断言**（除法仍如实标 E8002 ✗）。

### 157.2 AVR f32 除法：设计定稿（**实现未开始 ✗**）

**目标**：AVR `f32 / f32` 从 E8002 变成真实现（`__zl_f32_div` 助手；路线同 mul 的 A2：MIR 函数，只复用既有 u32 加/减/比较/循环/`>>1`/`+x`）。
1. **特判（顺序）**：任一 NaN ⇒ `QNAN`；`Inf/Inf` ⇒ NaN；`Inf/有限` ⇒ ±Inf；`有限/Inf` ⇒ **±0**；`0/0` ⇒ NaN；`0/有限` ⇒ ±0（保符号）；`有限/0` ⇒ **±Inf**；之后才进入有限除法。
2. **归一化**：两操作数非 0 非规格化输入按 L1b 同口径归一化（M ∈ [2^23,2^24)，指数带 `E_OFF`）。
3. **24~26 步恢复除法**：`rem = M_a`；循环 26 次 `{ q <<= 1; rem <<= 1; if rem >= M_b { rem -= M_b; q |= 1 } }` ⇒ `q26 = floor(ratio×2^26)`（`ratio = M_a/M_b ∈ (0.5,2)`，**不用 u64、不用变量移位**）。
4. **归一化商 + 指数**：`bit26(q26)` 置位（ratio≥1）⇒ `M=q26>>3`（24 位，bit23 置位）、`G/R/S = q26 的 bit2/1/0 + (rem≠0)`、`E_raw = rawA−rawB+127`；否则（bit25 置位）⇒ `M=q26>>2`、`G/R/S = bit1/bit0 + (rem≠0)`、`E_raw = rawA−rawB+126`。
5. **RNE + 边界 + 打包**：与 `__zl_f32_mul` 的尾段**完全同口径**（`G && (R||S||(M&1))` ⇒ M+1；进位到 `2^24` ⇒ M>>=1、E+1；`E_raw≥255` ⇒ ±Inf；`E_raw≤0` ⇒ gradual underflow，k=1−E_raw 次 shr + guard=最后移出位 + 再 RNE；0 ⇒ ±0）。
6. **验证计划**：`zl-avr-sim` 真跑并与 host `f32` **逐位比对**——`6.0/3.0=2.0`、`1.0/3.0`（循环小数、RNE）、`-6.0/3.0`、`1e-30/1e30 → 0`（下溢）、`1e30/1e-30 → Inf`（上溢）、`0.0/0.0` 与 `1.0/0.0` 的 NaN/Inf 路径（用运行时构造：`state.a/state.b`）；**反空转**：把 sticky 丢掉或把恢复除法的 `rem>=M_b` 判据写错（> 改成 >= 等）⇒ 逐位比对红。
**其它未做不变 ✗**：`f32→i32`（需 i32 类型）、NaN payload/异常标志/其它舍入、f32 性能优化（除法预计比乘法更慢）、u64 乘法、u32 乘法性能、**真板 ✗**。

### 157.3 复核（代码自 §156 未变）

```
build ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ｜ avr 165 + semantics 158 ｜ 8051 163 ｜ mcs51 86 ｜ avr_build 66
xtensa 244+4 ｜ xtensa_build 41 ｜ cgen 63 ｜ mir 23 ｜ syntax 27 ｜ spec 4 ｜ avr-sim 93 ｜ spec 23/48/112/25 ｜ assertions 2900/134 ｜ packages 145/66
check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

---

## 158 批次·七十八（**不需要真板**）：**AVR 运行时 f32 除法 `/`（`__zl_f32_div` 恢复除法助手）+ 助手按需合成（省 flash）（Lead 亲自实现）** ✅（2026-11-12）

### 158.1 f32 除法

1. **特判顺序**：任一 NaN ⇒ `QNAN`；`Inf/Inf` ⇒ NaN；`Inf/有限` ⇒ ±Inf；`有限/Inf` ⇒ **±0**；`0/0` ⇒ NaN；`0/有限` ⇒ ±0（保符号）；**`有限/0` ⇒ ±Inf**；之后才进行有限除法。
2. **输入归一化**（L1b 同口径）后，**把 ratio 归一到 [0.5,1)**：`ma >= mb` ⇒ `ma >>= 1`（丢掉的 LSB 进 sticky）、`adj = 1`；否则 `adj = 0`。这样商一定落在 `[2^26, 2^27)`，**27 步恢复除法**不会溢出位数：`rem = ma; 27×{ q<<=1; rem<<=1; if rem>=mb { rem-=mb; q|=1 } }`。
3. **商归一化**：`M = q>>3`（= ratio·2^24，bit23 置位）、`G/R/S = q 的 bit2/1/0 + rem≠0 + 前面 halve 丢的 LSB`；`E_raw = rawA − rawB + 126 + adj`。
4. **RNE / 上溢 / gradual underflow / 打包**：与 `__zl_f32_mul` 尾段**完全同口径**。
5. **codegen**：f32 `BinOp::Div` 走 `emit_f32_helper_call`（`__zl_f32_div`）；**f32 四则运算（+ − × ÷）全部闭环**；文案改为"f32 其余运算（`%` 等）未做 ✗"。

### 158.2 顺带修：**f32 助手按需合成**（省 flash；原实现一次性追加 4 个助手）

原 `synth_helpers()` 只要程序有任何运行时 f32 运算就**追加 add+sub+mul+div 四个助手** ⇒ 实测仅一个 f32 除法的程序产物 **33600 B > ATmega328P 的 32 KB flash**（E8002 "产物大小"）。改为 **`needed_helpers(&Program)` 按运算选择**：`+` ⇒ add；`-` ⇒ add+sub；`*` ⇒ mul；`/` ⇒ div（mul/div 自包含、互不调用）。
**产物不变边界（重要）**：不用 f32 运行时运算 ⇒ 不追加助手、产物不变；只用 `+` 的程序**只追加 add**（比旧行为少一个未使用的 sub 助手 ⇒ 产物**变小**，属优化）；`avr_build` 66 组 e2e 全绿。

### 158.3 证据（sim 真跑 + 真构建 + 反空转）

- **`zl-cgen-avr` semantics 158 passed**（`semantics_f32_div_point_named` 换成 `semantics_f32_div_matches_host`：**`zl-avr-sim` 真跑 10 组、与 host f32 逐位相同**——`6/3=2`、`1/3`（RNE 循环小数）、`-6/3`、`-6/-3`、`2.5/0.5`、`1e-30/1e30→0`（下溢）、`1e30/1e-30→+Inf`（上溢）、`1/0→+Inf`、`-1/0→-Inf`、`0/0→NaN`）；`semantics_f32_runtime_ops_point_named` 更新为"除法也能编"。
- **`avr_build` 66 passed**（`avr_f32_arithmetic_four_ops_build`：`mulf=a*b` 与 `divf=a/b` **都构建成功、无 E8002**；其余 6 个 f32 e2e 全绿）。
- **反空转（实测）**：把商归一化里的 `adj`（halve 的指数修正）去掉 ⇒ `semantics_f32_div_matches_host` **立即红**；恢复后全绿。**如实说明**：另一条"`rem >= mb` 改成 `rem > mb`"的变异**不可观测**（因为先做了 halve 归一化，循环里 rem 与 mb 的相等点不改变最终 27 位商），所以反空转锚是 `adj` 那条。
- **门禁**：`build --workspace` ✓；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**（顺带清掉被 `needed_helpers` 取代的死代码 `synth_helpers`/`needs_helpers`/`expr_needs`/`stmt_needs`）；`gen-stdlib` **23/48/112/25**（未改 spec）；`check-assertions` **2899/134**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0；**金标准① ✅ 65856 B、金标准② GD32 ✅**。
- **未做 ✗**：`f32→i32`（需 i32 类型）、NaN payload/异常标志/其它舍入模式、f32 性能优化（除法/乘法都是数十万周期量级，**未优化**）、u64 乘法、u32 乘法性能、**真板 ✗**。

### 158.4 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 163 ｜ zl-cgen-avr **165** + semantics **158** ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 86 ｜ avr_build **66** ｜ xtensa_build 41
spec **23/48/112/25** ｜ assertions **2899/134** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
（环境：默认 `target/` 仍被旧 cargo 锁占用 ⇒ 验证走 `CARGO_TARGET_DIR=/tmp/zl-lead-t`，结论等价、非代码问题。）
```

---

## 159 批次·七十九（**不需要真板**）：**文档对账·七十八（AVR f32 四则闭环 + 助手按需合成）** + 下一阶段优先级（2026-11-12）

### 159.1 文档对账·七十八（task-230）

只改 **6 份 docs**（备份 `/tmp/bk_docs_b78_20261113_144551/`；docs-site 重生成 + `--check` EXIT=0；未碰 spec/crates/PROGRESS）：
- `docs/05`（L1b 未做清单去掉除法、删除 mul 段「除法仍 E8002」、新增完整除法段）、`docs/17`（AVR 能力段：四则闭环；历史规划行更新）、`docs/19`（u32 乘法行 + f32 行：未做清单去除法、新增除法证据 + 助手按需合成）、`docs/22`（§0 ✅ + **T4 145**；T4 143/144 与 completed bullet 的「除法仍 E8002」全部改为已实现）、`docs/23`（批次 + **坑清单**：① 助手原一次性合成 ⇒ 单除法程序超 32 KB flash，必须按需；② 恢复除法反空转锚是 `adj` 而不是 `rem>=mb`；③ 除法特判顺序与 mul 同口径）、`docs/26`（`divf` 判据从"失败+E8002"改为"成功、无 E8002"；新增除法判据与助手按需合成判据）。
- **清除过期断言**：docs 里所有「AVR f32 除法仍 E8002 / f32 乘除 E8002 / 除法未做」全部改为**已实现（四则闭环）**；保留 `f32→i32`、NaN payload/异常标志/其它舍入、性能、u64 乘法、真板 ✗ 等未做项。
- 计数归一实测：**avr 165 + semantics 158、avr_build 66、8051 163、mcs51 86、xtensa 244+4、xtensa_build 41、cgen 63、mir 23、syntax 27、avr-sim 93、spec 23/48/112/25、assertions 2899/134**；无偏差。
- 门禁：check-docs（92 行/489 表/428 围栏/233 链接/57 引用）、docsite --check EXIT=0、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条全绿。

### 159.2 阶段小结与下一阶段优先级

**AVR 侧 f32 语义已闭环**（加/减/乘/除 + 常量折叠 + 比较 + f32→u32 截断），`zl-avr-sim` 逐位对照 host 全覆盖；剩余 AVR 缺口分两类：
- **功能类（低风险、可独立批）**：`u64` 乘/除/移位（u64 现有 +/−/比较/值传参）、`f32→i32`（需先有 i32 类型，较大）、`COMPA/B`（不适用 AVR）、记录 inout/嵌套记录/记录数组/`IndexPath`、u16 元素/多维数组、AVR 硬件栈帧、栈溢出检测。
- **性能/容量类（大改、需专门批次）**：**f32 乘/除性能**（当前 24×24 移位加 / 27 步恢复除法 ⇒ 真机数十万周期量级，sim 预算百万级；优化方向 = 内联 8 位 `MUL` 的 24×24→48 位乘法 + 变量移位消除，需重写助手并保持 RNE/边界逐位一致）、**AVR 帧分配方案①**（按调用深度分帧区，需成批更新 e2e 期望与两遍 lowering）、u32 乘法性能（10 次 MUL + 4 字节进位链）。
- **其它后端**：8051 中断剩余（PWM CC1..4/触发/COM/刹车、`irq_count` 清零变体、真实中断时序）、UART DMA/12T、u16/u32 十进制 tx、ADC 触发多通道/CCxIF 时序/PwmPair 多通道；Xtensa CCOMPARE/抢占/时钟 L2/`CAP_SYNC_SW`；事件与 `on irq`；C/STM32/CAN 真机档系列。
- **阻塞/真板**：`read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID7/8 校准、Xtensa u16、`PwmPair.hz`；**所有真板验证 ✗**（无 S3/UNO/STC8H/示波器）。
**建议下一批**：先做 **AVR `u64` 乘/除/移位**（功能缺口、纯后端新增、可用 sim 逐位对照 host u64；比 f32 性能优化/帧分配风险低），然后 **8051 中断收尾**（同骨架复制），最后再排 **AVR f32 性能**（需重写助手 + 逐位回归）与 **帧分配方案①**（需成批更新 e2e）。

### 159.3 复核（代码自 §158 未变）

```
build ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ｜ avr 165 + semantics 158 ｜ 8051 163 ｜ mcs51 86 ｜ avr_build 66
xtensa 244+4 ｜ xtensa_build 41 ｜ cgen 63 ｜ mir 23 ｜ syntax 27 ｜ spec 4 ｜ avr-sim 93 ｜ spec 23/48/112/25 ｜ assertions 2899/134 ｜ packages 145/66
check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

---

## 160 批次·八十（**不需要真板**）：**AVR `u64` 常量移位 `<< k` / `>> k`（k∈0..=63；Lead 亲自实现）** ✅（2026-11-12）

### 160.1 实现（`crates/zl-cgen-avr/src/lib.rs` 的 `eval_bin_u64`）

此前 u64 只支持 `+`/`-%`/`-`/`-%` 与逐位 `and`/`or`/`xor`；**移位/乘/除/比较**都 E8002。本批补上 **常量移位**：
1. `k = 8q + r`：先做**整字节**部分（右移：`dest[i] = src[i+q]` 升序 + 高 q 字节 `LDI 0`；左移：`dest[i+q] = src[i]` **降序**避免覆盖 + 低 q 字节 `LDI 0`）；
2. 再做 **r 位**部分：右移用 **从最高字节往低**的 `LSR`（最高字节）/`ROR` 链；左移用**从低字节往高**的 `ADD rd,rd`（= LSL，最高字节置 C）/`ADC rd,rd`（= ROL）链——**这个顺序是实测抓到的**：一开始右移写成"低→高"，`>>1` 结果低字节全错（sim 对照 host 红），改成"高→低"才对（`ROR` 把上一字节的 LSB 移进下一字节的 MSB）。
3. 结果直接留在 u64 ABI 寄存器组（`[r24,r25,r22,r23,r20,r21,r18,r19]`），不额外搬动。
**未做 ✗**：**运行期移位量**（AVR 无可变移位指令；多步移位未做）、u64 乘/除/比较仍需另行实现、**真板 ✗**。
**产物不变边界**：不用 u64 常量移位的程序完全不受影响。

### 160.2 证据（sim 真跑 + 反空转）

- **`zl-cgen-avr` semantics 159 passed**（+1 `semantics_u64_const_shifts_match_host`）：`zl-avr-sim` 真跑（经 u64 形参 ⇒ 运行期值）——`0x0102030405060708` 的 `<< k` / `>> k`（k = 0/1/3/8/13/**63**）与 `0xFFFF_FFFF_FFFF_FFFF` 的 `k = 1/8/16/63`，**全部与 host `u64` 相同**。
- **反空转（实测红后恢复）**：把右移链的最高字节从 `LSR` 改成 `ROR`（丢位错）⇒ 测试**立即红**；恢复后全绿。
- **无回归**：`zl-cgen-avr` 165、avr_build 66、8051 163、mcs51 86、xtensa 244+4、xtensa_build 41、cgen 63、mir 23、syntax 27、spec 4、avr-sim 93 全绿；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-docsite --check` EXIT=0；`check-docs` ✓；`check-packages` 145/66；**金标准① ✅ 65856 B、金标准② ✅**（AVR-only 改动，金标准产物不变）。
- **未做 ✗**：u64 运行期移位、u64 乘/除、u64 比较、u64↔f32 转换、`f32→i32`、f32 性能、u32 乘法性能、帧分配方案①、**真板 ✗**。

### 160.3 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 163 ｜ zl-cgen-avr **165** + semantics **159**（+1）｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 86 ｜ avr_build 66 ｜ xtensa_build 41
spec **23/48/112/25** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
（环境：默认 `target/` 仍被旧 cargo 锁占用 ⇒ 验证走 `CARGO_TARGET_DIR=/tmp/zl-lead-t`，结论等价、非代码问题。）
```

---

## 161 批次·八十一（**不需要真板**）：**文档对账·八十（AVR u64 常量移位）** + 下一阶段 plan（2026-11-12）

### 161.1 文档对账·八十（task-231）

只改 **6 份 docs**（备份 `/tmp/bk_docs_b80_20261113_154241/`；docs-site 重生成 + `--check` EXIT=0；未碰 spec/crates/PROGRESS）：
- `docs/05`（u64 段 E8002 清单改为"**运行期**移位量/乘除/比较/as/一元"+ 新增常量移位段落与坑/证据）、`docs/17`（u64 能力段同口径 + 新增移位段）、`docs/19`（AVR u64 行 + 常量移位证据段）、`docs/22`（§0 ✅ + **T4 146**；缺失清单改"运行期移位/乘除/比较"）、`docs/23`（批次 + **坑清单**：右移链顺序写反 ⇒ `>>1` 低字节全错；正确高→低、左移低→高）、`docs/26`（u64 移位判据 + 反汇编核对 + 反空转锚）。
- **清除**「u64 **常量**移位未做」过期断言；保留**运行期移位** ✗、u64 乘/除/比较/U↔f32、`f32→i32`、性能、真板 ✗。
- 计数归一：avr **165** + semantics **159**、avr_build 66、8051 163、mcs51 86、xtensa 244+4、xtensa_build 41、cgen 63、mir 23、syntax 27、avr-sim 93、spec **23/48/112/25**、assertions **2903/134**、packages 145/66；无偏差。
- 门禁：check-docs（92 行/489 表/428 围栏/233 链接/57 引用）、docsite --check EXIT=0、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条全绿。

### 161.2 下一阶段 plan（AVR u64 剩余 → 8051 中断收尾 → 性能大改）

1. **AVR u64 乘/除**（下一批建议）：u64 常量移位已就位，可实现 **64×64→64 位乘法**（移位加，和 `__zl_u32_mul` 同路线但 8 字节；用 64 位加/常量移位）与 **64÷64 长除**（64 步恢复除法）；`zl-avr-sim` 逐位对照 host `u64`（乘法另可用 `u128` 对照 128 位中间值）。**风险**：代码体积（会显著增大 flash，注意助手按需合成/惰性）+ SIM 周期预算；**未做 ✗** 于本批。
2. **u64 比较/运行期移位/u64↔f32**：比较可用既有 u8/u16/u32 的 CP/CPC 链扩展到 8 字节（较简单）；运行期移位 = 常量移位 + 循环（dyn k 次 `<<1/>>1`，代码小、慢）；u64↔f32 需要 u64 除/乘就位后再做。
3. **8051 中断收尾**（同骨架复制、风险低）：PWM CC1..4/触发/COM/刹车中断源、`irq_count` 清零/取走变体、中断模式行缓冲类方法、真实中断时序/嵌套（Exec8051 无派发，只能寄存器级 + 模型级证据）。
4. **性能/容量大改（每项单独批）**：AVR f32 乘/除性能（当前数十万周期量级；需内联 8 位 `MUL` 的 24×24→48 乘法 / 更快除法并保持 RNE 逐位一致）、AVR 帧分配方案①（两遍 lowering + 成批更新 e2e 期望）、u32 乘法性能（10 次 MUL + 4 字节进位链）。
5. **其它**：记录 inout/嵌套记录/记录数组/`IndexPath`、u16 元素/多维数组、AVR 硬件栈帧、栈溢出检测；8051 UART DMA/12T、u16/u32 十进制 tx、ADC 触发多通道/CCxIF 时序/PwmPair 多通道；Xtensa CCOMPARE/抢占/时钟 L2/`CAP_SYNC_SW`；事件与 `on irq`；C/STM32/CAN 真机档系列。
6. **阻塞/真板**：`read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID7/8 校准、Xtensa u16、`PwmPair.hz`；**全部真板验证 ✗**。

### 161.3 复核（代码自 §160 未变）

```
build ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ｜ avr 165 + semantics 159 ｜ 8051 163 ｜ mcs51 86 ｜ avr_build 66
xtensa 244+4 ｜ xtensa_build 41 ｜ cgen 63 ｜ mir 23 ｜ syntax 27 ｜ spec 4 ｜ avr-sim 93 ｜ spec 23/48/112/25 ｜ assertions 2903/134 ｜ packages 145/66
check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

---

## 162 批次·八十二（**不需要真板**）：**AVR `u64` 乘法 `*`（64 轮移位加，模 2⁶⁴；Lead 亲自实现）** ✅（2026-11-12）

### 162.1 实现（`crates/zl-cgen-avr/src/lib.rs` 的 `eval_bin_u64`）

u64 此前只有 `+`/`-%`/`-`/`-%`、逐位 `and`/`or`/`xor`、**常量** `<< k`/`>> k`；**乘法/除法/比较/运行期移位**仍 E8002。本批补上 **u64 乘法**：
1. 三个 8 字节 SRAM 临时槽：`X`=lhs、`Y`=rhs、`R`=0（`alloc_temp(8)`），计数槽 1 字节（初值 64）。
2. **64 轮移位加**：`if (Y & 1) != 0 { R += X（8 字节 ADD/ADC 链；LDS/STS 不影响标志 ⇒ 进位跨字节保持） }`；`X <<= 1`（低→高 `ADD rd,rd`/`ADC rd,rd`）；`Y >>= 1`（**高→低** `LSR`/`ROR`）；计数 `SUBI 1`。
3. **长分支**：循环体约 148 字，**超过 `BRNE` 的 ±64 字范围**（实测 E8002 "汇编回填：分支超出 BRNE 范围 -148 字"）⇒ 循环尾改成 `BREQ +1`（计数为 0 时跳过下一条）+ `RJMP` 回循环头（RJMP ±2K 字）。
4. 结果从 `R` 搬到 u64 ABI 寄存器组 `[r24,r25,r22,r23,r20,r21,r18,r19]`；语义 = **模 2⁶⁴**（与 u8/u16/u32 乘法同口径）。
**未做 ✗**：u64 **除法**、u64 **比较**、u64 **运行期移位量**、u64↔f32、`f32→i32`、性能（u64 乘法约数万周期/次，**未优化** ✗）、真板 ✗。
**产物不变边界**：不用 u64 `*` 的程序完全不受影响。

### 162.2 证据（sim 真跑 + 反空转 + 真构建）

- **`zl-cgen-avr` semantics 160 passed**（+1 `semantics_u64_mul_matches_host_mod_2_64`）：`zl-avr-sim` 真跑（u64 形参 ⇒ 运行期值）6 组，**与 host `u64::wrapping_mul` 逐位相同**：`2*3`、`0*12345`、`1*0xFFFF_FFFF_FFFF_FFFF`、`0xFFFF_FFFF_FFFF_FFFF*2`（回绕 `…FFFE`）、`123456789*987654321`、`0x1_0000_0000 * 0x1_0000_0000`（**≡0 mod 2⁶⁴**）。
- **反空转（实测红后恢复）**：把 `(Y&1)` 判定改成恒 0 ⇒ 结果恒 0 ⇒ 测试**立即红**；恢复后全绿。
- **`avr_build` 66 passed**（`avr_u64_unsupported_op_rejected` 改写为 `avr_u64_mul_builds_and_div_is_named`：`mul64(u64,u64)=a*b` **真构建成功、无 E8002**；`dv=a/b` **仍失败 + E8002 点名 `u64 二元运算`**）。
- **单元测试更新**：`u64_unsupported_ops_are_point_named` → `u64_div_and_runtime_shift_are_point_named`（只验仍未做的两类）；`semantics_u64_unsupported_ops_point_named` 同步改写。
- **门禁**：`build --workspace` ✓；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib` **23/48/112/25**（未改 spec）；`check-assertions` **2909/134**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0；**金标准① ✅ 65856 B、金标准② GD32 ✅**。
- **复核数字**：8051 163、avr **165** + semantics **160**（+1）、avr_build 66、mcs51_build 86、xtensa 244+4、xtensa_build 41、cgen 63、mir 23、syntax 27、spec 4、avr-sim 93。

### 162.3 仍未做 ✗（backlog）

1. **AVR u64 剩余**：u64 **除法**（64 步恢复除法）、u64 **比较**（CP/CPC 8 字节扩展，较简单）、u64 **运行期移位量**（常量移位 + 循环）、u64↔f32。
2. **8051 中断收尾**：PWM CC1..4/触发/COM/刹车中断源、`irq_count` 清零/取走变体、中断模式行缓冲、真实中断时序/嵌套。
3. **性能/容量大改（每项单独批）**：AVR f32 乘/除性能、帧分配方案①、u32 乘法性能。
4. **AVR 其它**：`f32→i32`、NaN payload/其它舍入、记录 inout/嵌套记录/记录数组/`IndexPath`、u16 元素/多维数组、硬件栈帧、栈溢出检测。
5. **其它后端**：8051 UART DMA/12T、u16/u32 十进制 tx、ADC 触发多通道/CCxIF 时序/PwmPair 多通道；Xtensa CCOMPARE/抢占/时钟 L2/`CAP_SYNC_SW`；事件与 `on irq`；C/STM32/CAN 真机档系列。
6. **阻塞/真板**：`read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID 校准、Xtensa u16、`PwmPair.hz`；**全部真板验证 ✗**。

---

## 163 批次·八十三（**不需要真板**）：**AVR `u64` 六种比较（8 字节 `CP/CPC` 链；Lead 亲自实现）** ✅（2026-11-12）

### 163.1 实现（`crates/zl-cgen-avr/src/lib.rs` 的 `Cg::cmp`）

`cmp` 原来对 u64 直接 E8002（"u64 比较未实现"）；`eval_cmp_bool` 里也有同样的前置拒绝。本批补上：
1. lhs 先求值并 `store_u64` 到 8 字节 SRAM 临时量；rhs 求值留在 u64 ABI 寄存器组 `[r24,r25,r22,r23,r20,r21,r18,r19]`；
2. **逐字节 `LDS OP, lhs_i` + `CP/CPC rhs_i, OP`**：`LDS` 不影响标志 ⇒ 借位/零标志沿 8 字节链传递；链尾 **C=1 表示 `rhs < lhs`**（借位，手册 CP p.64 / CPC p.65）、**Z=1 表示逐字节全等**；
3. 下游 `eval_cmp_bool`/`emit_cond_jump` 的既有标志解释（`==` 看 Z、`!=` 看 Z=0、`<` 看 C、`>=` 看 C=0、`<=` 看 C|Z、`>` 看 C=0&Z=0，且顺序比较会交换实参）**原样复用** ⇒ 六种比较自然全有。
**未做 ✗**：u64 **除法**、u64 **运行期移位量**、u64↔f32、`f32→i32`、性能、**真板 ✗**。**产物不变边界**：不比较 u64 的程序完全不受影响。

### 163.2 证据（sim 真跑 + 反空转）

- **`zl-cgen-avr` semantics 161 passed**（+1 `semantics_u64_comparisons_match_host`）：`zl-avr-sim` 真跑（u64 形参 ⇒ 运行期值）**7 组 × 6 种比较 = 42 项断言**，与 host `u64` 完全一致：`0==0`、`1 vs 0`、`0 vs 1`、`0xFFFF_FFFF vs 0x1_0000_0000`（跨 32 位进位）、`全 1 vs 0`、`0 vs 全 1`、`0x8000…0 vs 0x7FFF…F`（只差最高位）。
- **反空转（实测红后恢复）**：把 `CP/CPC` 的操作数顺序交换 ⇒ 42 项里顺序比较**立即红**；恢复后全绿。
- **无回归**：avr 165、avr_build 66、mcs51 86、xtensa 244+4、xtensa_build 41、cgen 63、mir 23、syntax 27、spec 4、avr-sim 93 全绿；clippy **0**；check-assertions **2909/134**；packages 145/66；docs ✓；docsite EXIT=0。
**未做 ✗（backlog）**：u64 除法、u64 运行期移位、u64↔f32、`f32→i32`、AVR f32 性能/帧分配方案①、8051 中断收尾、记录 inout/嵌套记录/记录数组、u16 元素/多维数组、硬件栈帧、栈溢出检测、Xtensa CCOMPARE/事件、C/STM32/CAN 真机档系列、真板（`read_mv`/CHIPID 校准/Xtensa u16/PwmPair.hz）；**全部真板验证 ✗**。

### 163.3 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 163 ｜ zl-cgen-avr **165** + semantics **161**（+1）｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 86 ｜ avr_build 66 ｜ xtensa_build 41
spec **23/48/112/25** ｜ assertions **2909/134** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
```

---

## 164 批次·八十四（**不需要真板**）：**文档对账·八十三（AVR u64 比较）** + AVR u64 除法落点（实现待下一批）（2026-11-12）

### 164.1 文档对账·八十三（task-232）

只改 **6 份 docs**（备份 `/tmp/bk_docs_b83_20261113_171225/`；docs-site 重生成 + `--check` EXIT=0；未碰 spec/crates/PROGRESS）：
- `docs/05`（u64 段 E8002 清单去「比较」+ 新增比较完整段与证据）、`docs/17`（u64 能力段 + 比较段）、`docs/19`（AVR u64 行：去比较、新增 42 项判据证据）、`docs/22`（§0 ✅ + **T4 147**；T4 116/146 与缺失清单同步为「只差**除法/运行期移位量/u64↔f32**」）、`docs/23`（批次 + **坑清单**：① `LDS` 不影响标志，必须「临时量 + CP/CPC」链；② 链尾 C=1 是 rhs 小于 lhs（借位），`CP/CPC` 操作数顺序不能写反（反空转锚）；③ 六种比较复用既有标志解释、未新增判断逻辑）、`docs/26`（AVR u64 判据：42 项比较判据与坑）。
- 附带：文本里裸露尖括号会让 `gen-docs-site` 报错 ⇒ 已改为「rhs 小于 lhs」，重生成通过。
- 计数归一：avr **165** + semantics **161**、avr_build 66、8051 163、mcs51 86、xtensa 244+4、xtensa_build 41、cgen 63、mir 23、syntax 27、avr-sim 93、spec **23/48/112/25**、assertions **2915/134**、packages 145/66；无偏差。
- 门禁：check-docs（92 行/489 表/428 围栏/233 链接/57 引用）、docsite --check EXIT=0、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条全绿。

### 164.2 AVR u64 除法落点（**实现未开始 ✗**，下一批）

**目标**：`u64 / u64` 从 E8002 变成真实现（模 2⁶⁴ 的向下取整除法；除数为 0 ⇒ 与既有 u8/u16/u32 `/` 同口径：**运行期 0 ⇒ `RJMP .` 自旋停机（trap 近似）**，常量 0 ⇒ E8002）。参照现有 u32 软件长除（`eval_bin` 的 `/` 分支：D/V/R 三个 SRAM 槽 + 每轮 `D<<=1`、`R=(R<<1)|C`、`CP/CPC` 比 R 与 V、`R>=V` 则 `SUB/SBC` 并置商位 1、r20 计数）扩到 8 字节：
1. 三个 8 字节临时槽 `D`=被除数、`V`=除数、`R`=0；商 `Q`=0（也可以就地用 D 的空间，参考 u32 实现）；计数 **64**（u32 是 8w=64？否——u32 是 32 轮；u64 需 **64 轮**）。
2. 每轮：`D <<= 1`（8 字节低→高 `ADD/ADC`，最高位进 C）；`R = (R<<1)|C`（8 字节高位接 C：`ADC rd,rd` 链，从低到高，最低位用 `ADD rd,rd`+`ADC`？注意把 C 作为最低位传入用 `ADC R0,R0`? 实际写法：先 `ADD R0,R0`（C 已由 D 移位设置，但 ADD 会覆盖 C）——参考 u32 实现的具体字节序）；`CP/CPC` 比 `R` 与 `V`（8 字节链，链尾 C=1 表示 R<V）；N 分支：若 `R>=V` 则 `R -= V`（8 字节 `SUB/SBC`）并把 `Q` 最高位置 1（`ORI Q0?` 用 `sec`/`adc` 或移位后 `ADD`）… 完整字节级顺序需照 u32 实现逐条对齐。
3. 结束把 `Q` 搬到 u64 ABI 寄存器组；**常量 1 特化**、**运行期 0 trap** 与 u32 同。
**验证计划**：`zl-avr-sim` 逐位对照 host `u64 /`（一般值、`0/x`、`x/1`、`x/x`、`2^63` 附近、`全1/2`）；除零用运行期 0 ⇒ 断言停机（与 u32 同法）；**反空转**：把 `R>=V ⇒ R-=V, Q|=1` 的判据写成 `>` 或漏掉 `Q|=1` ⇒ 对照红。
**未做 ✗**：u64 运行期移位量、u64↔f32、`f32→i32`、性能、**真板 ✗**。

### 164.3 复核（代码自 §163 未变）

```
build ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ｜ avr 165 + semantics 161 ｜ 8051 163 ｜ mcs51 86 ｜ avr_build 66
xtensa 244+4 ｜ xtensa_build 41 ｜ cgen 63 ｜ mir 23 ｜ syntax 27 ｜ spec 4 ｜ avr-sim 93 ｜ spec 23/48/112/25 ｜ assertions 2915/134 ｜ packages 145/66
check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

---

## 165 批次·八十五（**不需要真板**）：**AVR `u64` 除法/取余（64 轮恢复余数长除；Lead 亲自实现）** ✅（2026-11-12）

### 165.1 实现（`crates/zl-cgen-avr/src/lib.rs`）

新增 **`emit_udivmod64(d, v, r)`**（`eval_bin_u64` 的 `Div`/`Rem` 分支调用）：
- **除零**：V 的 8 字节或起来为 0 ⇒ `RJMP .` 自旋停机（与 u8/u16/u32 `/` 同口径的 trap 近似）；常量 0 ⇒ E8002、常量 1 ⇒ 特化（`x/1=x`、`x%1=0`）。
- **64 轮恢复余数长除**：每轮 `D <<= 1`（低→高 `ADD/ADC`，C=旧最高位）→ `R = (R<<1)|C`（低→高 `ADC rd,rd`，第一字节吃 C）→ **8 字节 `CP/CPC` 比 R 与 V** → `C=0`（R≥V）时 `R -= V`（8 字节 `SUB/SBC`）并 `INC D+0`（D 左移后最低位必 0 ⇒ INC = 置商位 1）；计数 `r20=64`，`SUBI`+`BREQ +1`+`RJMP` 回跳（循环体 > BRNE ±64 字）。
- **关键实现点**：8 字节操作数放不进 ACC/OP，全部走 SRAM 临时槽；**`LDS`/`STS` 不影响标志位** ⇒ `ADD/ADC`、`CP/CPC`、`SUB/SBC` 的进位链可跨 `LDS`/`STS` 保持（这是本批能复用 u32 长除算法的核心）。
- 结果：商在 `D`、余数在 `R`，按 `Div`/`Rem` 搬到 u64 ABI 寄存器组。
**未做 ✗**：u64 **运行期移位量**（AVR 无可变移位指令）、u64↔f32、`f32→i32`、性能（u64 除法约数万周期，**未优化** ✗）、真板 ✗。**产物不变边界**：不用 u64 `/`、`%` 的程序完全不受影响。

### 165.2 证据（sim 真跑 + 反空转 + 真构建）

- **`zl-cgen-avr` semantics 163 passed（+2）**：
  ① `semantics_u64_divrem_by_one_constant`：`x/1=x`、`x%1=0`（常量特化路径）；
  ② `semantics_u64_divrem_match_host`：`zl-avr-sim` 真跑 **8 组 `/` 与 `%` 双断言**，与 host `u64` 逐位相同——`12/3`、`100/7`、`0/5`、`全1/2`、`全1/0x1_0000_0001`、`2^63/3`、`全1/0xFFFF_FFFF`、`123456789012345678/987654321`，外加 `x/x=1`、`x%x=0`。
- **反空转（实测红后恢复）**：把 `CP/CPC` 比较的操作数顺序交换 ⇒ 两条除法测试**立即红**；恢复后全绿。
- **`avr_build` 66 passed**（`avr_u64_mul_builds_and_div_is_named` 改为 `avr_u64_mul_and_div_build`：`mul64=a*b` 与 `dv=a/b` **都真构建成功、无 E8002**）。
- **剩余未做测试**：`semantics_u64_div_and_runtime_shift_point_named` → `semantics_u64_runtime_shift_point_named`（只验运行期移位仍 E8002）；lib 单测 `u64_div_and_runtime_shift_are_point_named` → `u64_runtime_shift_is_point_named`。
- **门禁**：`build --workspace` ✓；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib` **23/48/112/25**（未改 spec）；`check-assertions` **2918/134**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0；金标准①② 产物不变 ✅。

### 165.3 复核（全实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-8051 163 ｜ zl-cgen-avr **165** + semantics **163**（+2）｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 86 ｜ avr_build 66 ｜ xtensa_build 41
spec **23/48/112/25** ｜ assertions **2918/134** ｜ packages **145/66** ｜ check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准①② ✅
```

### 165.4 u64 能力现状（AVR）

支持：`+`/`+%`/`-`/`-%`、逐位 `and`/`or`/`xor`、**常量** `<< k`/`>> k`（k 0..=63）、`*`（模 2⁶⁴）、`/`/`%`（64 轮长除）、六种比较、值传参/返回值/栈传参/state 字段。
**仍缺 ✗**：**运行期移位量**、u64↔f32、u64 的性能优化。
**backlog（其余，全部不需要真板即可推进）**：8051 中断收尾（PWM CC1..4/触发/COM/刹车、`irq_count` 清零变体、真实中断时序）；8051 UART DMA/12T、u16/u32 十进制 tx、ADC 触发多通道/CCxIF 时序/PwmPair 多通道；Xtensa CCOMPARE/抢占/时钟 L2/`CAP_SYNC_SW`、事件与 `on irq`、C/STM32/CAN 真机档系列；AVR f32 性能/帧分配方案①/u32 乘法性能/记录 inout/嵌套记录/记录数组/u16 元素/多维数组/硬件栈帧/栈溢出检测/`f32→i32`。
**真板验证 ✗**（无 S3/UNO/STC8H/示波器）。

---

## 166 批次·八十六（**不需要真板**）：**文档对账·八十五（AVR u64 除法）** + **u64 运行期移位量：首次实现失败，已回滚保绿；改用 MIR 助手路线（下一批）**（2026-11-12）

### 166.1 文档对账·八十五（task-233）

只改 **6 份 docs**（备份 `/tmp/bk_docs_b85_20261113_172834/`；docs-site 重生成 + `--check` EXIT=0；未碰 spec/crates/PROGRESS）：
- `docs/05`（u64 段 E8002 清单去「乘/除」+ 新增除法取余完整段 + 坑 + 证据）、`docs/17`（u64 能力段 + 除法段）、`docs/19`（AVR u64 行：新增除法证据）、`docs/22`（§0 ✅ + **T4 148**；T4 116/146/147 与缺失清单同步为「u64 只差**运行期移位量**/u64↔f32/f32→i32/性能」）、`docs/23`（批次 + **坑清单**：① 8 字节操作数放不进 ACC/OP ⇒ 全走 SRAM 临时槽；② **`LDS`/`STS` 不影响标志位** ⇒ ADD/ADC、CP/CPC、SUB/SBC 进位链可跨 LDS/STS 保持；③ `D` 左移后最低位必 0 ⇒ `INC D+0` 置商位；④ 循环体 > BRNE ±64 字 ⇒ `SUBI`+`BREQ +1`+`RJMP`；⑤ 反空转锚：交换 CP/CPC 操作数顺序 ⇒ 两条除法测试红）、`docs/26`（u64 除法判据 + 坑）。
- 清除「u64 除法未做」过期断言；计数归一：avr **165** + semantics **163**、avr_build 66、8051 163、mcs51 86、xtensa 244+4、xtensa_build 41、cgen 63、mir 23、syntax 27、avr-sim 93、spec **23/48/112/25**、assertions **2918/134**；无偏差。
- 门禁：check-docs（92 行/489 表/428 围栏/233 链接/57 引用）、docsite --check EXIT=0、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条全绿。

### 166.2 u64 运行期移位量：**首次实现失败、已回滚**（诚实记录，不静默留半成品）

**尝试**：按 §164 计划在 `eval_bin_u64` 的 `Shl/Shr` 分支把「非常量移位量」从 E8002 改成真实现：① 高 7 字节非 0 ⇒ trap；② 低字节 `CP v0,64` 判断 `v0 < 64`（否则 trap，符合 `docs/04:113`「运行期移位量 ≥ 位宽 ⇒ trap」）；③ 计数写 SRAM 槽，循环逐位对 u64 ABI 寄存器链做 `LSR/ROR`（右）/`ADD/ADC`（左）；④ 计数 `SUBI`+`Z` 判 0。
**实测**：`k=0` 就返回 **0**（`state.x` 未被赋值/值为 0），说明**运行时进入了错误分支**（极可能是 trap 自旋停机路径被误触发，或循环头/标签布局导致跳到 trap）；随后把循环条件改成"循环头先判 0"，现象不变。**未定位成功**（剩余上下文不足，避免继续盲改）。
**处置**：**回滚到 §165 全绿状态**（`lib.rs`/`semantics.rs` 从 `/tmp/bk_20261111s` 恢复），`u64` 运行期移位量**仍为 E8002 ✗**（如实保留，不假实现）。回滚后实测：`zl-cgen-avr` **165**、semantics **163**、avr_build **66** 全绿。
**下一批改用的更稳路线（记下免得重蹈覆辙）**：
1. **改用 MIR 合成助手**（同 f32 `__zl_f32_*`、u32 `__zl_u32_mul` 的成熟路线）：`__zl_u64_shl(a: u64, k: u64) -> u64` / `__zl_u64_shr`，用 MIR 层 `if k >= 64 { trap/停机 }` + `while` 循环逐位移位 —— 由既有 `eval_bin_u64` 的常量移位（`<<1`/`>>1` 已实现且逐位对照 host 通过）+ u64 比较/加法组合出来，**不再手写字节级跳转/标签**，避免"手写循环 + trap 标签"的布局 bug；逐位循环 64 次上限由 while 条件保证。
2. 若仍要手写：先把"**只移位 1 位**（k 固定 1、无 trap、无循环）"的最小用例在 sim 里跑通，再逐层加 trap/循环/计数，每层都比对一次 host。
3. `k>=64` 的语义按 `docs/04:113`：**trap**（可观测停机）；常量越界 ⇒ **编译错误**（已实现，文案已引用 spec）。
**未做 ✗**：u64 运行期移位量、u64↔f32、`f32→i32`、性能、**真板 ✗**。

### 166.3 复核（回滚后 = §165 状态，全实跑）

```
build ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ｜ avr 165 + semantics 163 ｜ 8051 163 ｜ mcs51 86 ｜ avr_build 66
xtensa 244+4 ｜ xtensa_build 41 ｜ cgen 63 ｜ mir 23 ｜ syntax 27 ｜ spec 4 ｜ avr-sim 93 ｜ spec 23/48/112/25 ｜ assertions 2918/134 ｜ packages 145/66
check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

---

## 167 批次·八十七（**不需要真板**）：**u64 运行期移位·第二次尝试（MIR 合成助手路线）也失败，已回滚保绿**（2026-11-12）

### 167.1 第二次尝试（按 §166.2 的 MIR 助手路线）

新增模块 `crates/zl-cgen-avr/src/u64_soft.rs`（仿 `mul_soft.rs`/`f32_soft.rs` 的成熟模板）：
- `__zl_u64_shl(a: u64, k: u64) -> u64` / `__zl_u64_shr`：助手体 = `if k >= 64 { loop {} }`（spec `docs/04:113` 的 trap，可观测停机）→ `let r = a; while k != 0 { r = r << 1 / >> 1; k = k - 1 }; r`；**只用已逐位验证过的 u64 常量移位 `<<1`/`>>1` + u64 比较 + u64 减法 + while**，不新增指令编码；
- `eval_bin_u64` 的运行期移位分支改成把该运算当**函数调用**求值：`Expr::Call("__zl_u64_shl"/"__zl_u64_shr", [lhs, rhs], U64)`；
- `lower` 里按需追加助手（`u64_soft::needed` 扫描"移位量非常量"的 u64 `<<`/`>>`；常量移位仍走原路径 ⇒ 产物不变）。
**实测失败**：E8002「后端尚不支持该构造：`__zl_u64_shr(…)` 的实参 —— 没有值形参签名的函数不接受实参（HIR/MIR 已按签名查过；这里兜底）」。即**运行期合成的助手没被调用路径的签名表认到**（追加时机在 `Expr::Call` 求值/签名解析之后，或签名表来自更早的阶段）。**未定位成功**（剩余上下文不足）。
**处置**：**回滚到 §166 全绿状态**（`lib.rs`/`semantics.rs` 从 `/tmp/bk_20261111t` 恢复、删除 `u64_soft.rs`）。回滚后实测：`zl-cgen-avr` **165**、semantics **163**、avr_build **66** 全绿。u64 运行期移位量**仍为 E8002 ✗**（如实保留）。

### 167.2 下一次尝试的正确做法（把结论钉住，避免第三次踩坑）

问题在"**合成助手加入 Program 的时机晚于调用签名解析**"。三条可行路线（按推荐序）：
1. **直接发射机器码调用**（不经过 `Expr::Call`）：仿 `emit_f32_helper_call` —— 它就是用 `self.a.call("fn___zl_f32_add")` 直接发 `CALL` + 手装参数寄存器。u64 两个参数：第 1 个 u64 放 `[r24,r25,r22,r23,r20,r21,r18,r19]`，第 2 个 u64 按既有调用约定**压栈**（8 字节，字节序/顺序参照现有 u64 栈传参测试 `semantics_u64_add64_with_stack_param` 的调用点）；返回值也在同一组寄存器。复用 `emit_u64_call` 若已有（u64 值传参/返回值/栈传参已实现，说明**调用点发码逻辑存在**），直接在 `eval_bin_u64` 里调用它。
2. **更早注入助手**：在 `lower` 最前面（在 monomorphize/签名解析之前）按需注入，让签名表能看到 —— 需要先扫描原始 Program（不含 f32/u32 助手）判断。
3. **不合成函数**：在 `eval_bin_u64` 里**内联**展开 while 循环 —— 但 §166.2 已证明手写字节级循环 + trap 标签容易出错；若走此路，务必先在 sim 里单独跑通"固定 k=1、无 trap、无循环"的最小用例（对照 host），再逐层加 trap/循环。
**未做 ✗**：u64 运行期移位量（E8002 保留）、u64↔f32、`f32→i32`、性能、**真板 ✗**。

### 167.3 复核（回滚后 = §166 状态，全实跑）

```
build ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0 ｜ avr 165 + semantics 163 ｜ 8051 163 ｜ mcs51 86 ｜ avr_build 66
xtensa 244+4 ｜ xtensa_build 41 ｜ cgen 63 ｜ mir 23 ｜ syntax 27 ｜ spec 4 ｜ avr-sim 93 ｜ spec 23/48/112/25 ｜ assertions 2918/134 ｜ packages 145/66
check-docs ✓ ｜ docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B ｜ 金标准② ✅
```

---

## 168 批次·八十八（**不需要真板**）：**回滚后的全量复核确认（绿）** + 阶段交付快照（2026-11-12）

### 168.1 全量复核（§167 回滚后，全实跑）

```
build --workspace ✓
clippy --workspace --all-targets -- -D warnings → 0 ✓
zl-cgen-avr 165 ｜ semantics 163 ｜ zl-cgen-8051 163 ｜ zl-cgen-xtensa 244 + 4 ｜ zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
mcs51_build 86 ｜ avr_build 66 ｜ xtensa_build 41
spec 23/48/112/25 ｜ check-assertions 2918/134 ｜ check-packages 145/66（社区包 1483/1928 登记、52 个字段齐全可编译）
check-docs ✓ ｜ gen-docsite --check EXIT=0 ｜ 金标准① ✅ 65856 B 逐字节相同 ｜ 金标准② ✅ GD32 逐字节相同
```

### 168.2 阶段交付快照（本轮系列累计，全部**不需要真板**）

- **AVR `u64` 全面补齐**：`+`/`+%`/`-`/`-%`、逐位 `and`/`or`/`xor`、**常量** `<<`/`>>`（k 0..=63）、`*`（64 轮移位加，模 2⁶⁴）、`/`/`%`（64 轮恢复余数长除）、**六种比较**（8 字节 CP/CPC 链）、值传参/返回值/栈传参/state 字段 —— 每项都有 `zl-avr-sim` 真跑、逐位对照 host、反空转、真构建 e2e。**仍缺 ✗**：运行期移位量（两次尝试失败并回滚，路线见 §166.2/§167.2）、u64↔f32。
- **AVR `f32` 四则闭环**（加/减/乘/除软浮点助手，RNE + gradual underflow + NaN/Inf 特判，逐位对照 host）；并顺带修了 **MIR「f32 负常量状态初值丢符号」的跨后端真 bug**（`-2.0` 曾被存成 +2.0）；助手按需合成避免超 ATmega328P flash。
- **8051 中断系列**（批次 63–74）：ADC/PWM 中断、优先级、UART tx/rx drop 计数、`PwmPair` 更新中断 + E8002 单实例限制、PWM 优先级、寄存器级 + Exec8051 证据。
- **Xtensa/8051/AVR 其它**：mcs51_build 86、xtensa_build 41、avr_build 66 组真构建 e2e 全绿；spec 仍 **23 种类 / 48 配置 / 112 方法 / 25 内建**。
- **红线执行**：无假实现（未做项一律 E8002/E2001 点名并如实标 ✗）；无出处不写（手册页码/摘录均有据）；**真板全部未验证 ✗**（无 S3/UNO/STC8H/示波器）；每个批次都有反空转（破坏实现 ⇒ 测试红 ⇒ 恢复）。

### 168.3 下一步（按 §167.2 与 backlog）

1. **AVR u64 运行期移位量**：按 §167.2 路线①（仿 `emit_f32_helper_call` 直接发 `CALL` + 手装 u64 参数/栈参数）实现；先跑通"固定 k=1、无 trap、无循环"最小用例。
2. **8051 中断收尾**（风险低、可同骨架复制）：PWM CC1..4/触发/COM/刹车中断源、`irq_count` 清零/取走变体、中断模式行缓冲、真实中断时序/嵌套。
3. **性能/容量大改（每项单独批）**：AVR f32 乘/除性能、帧分配方案①、u32 乘法性能。
4. **AVR 其它**：`f32→i32`、NaN payload/其它舍入、记录 inout/嵌套记录/记录数组/`IndexPath`、u16 元素/多维数组、硬件栈帧、栈溢出检测。
5. **其它后端**：8051 UART DMA/12T、u16/u32 十进制 tx、ADC 触发多通道/CCxIF 时序/PwmPair 多通道；Xtensa CCOMPARE/抢占/时钟 L2/`CAP_SYNC_SW`；事件与 `on irq`；C/STM32/CAN 真机档系列。
6. **阻塞/真板**：`read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID7/8 校准、Xtensa u16、`PwmPair.hz`；**全部真板验证 ✗**。

---

## 169 批次·八十九（**不需要真板**）：**补 u64 除零 trap 的直接证据 + 反空转锚（Lead 亲自做）** ✅（2026-11-12）

### 169.1 缺口与补法

§165 声称「u64 `/`、`%` 的运行期除零与 u8/u16/u32 同口径 ⇒ `RJMP .` 自旋停机（trap 近似）」，但当时**只有代码、没有专门测试**（只测了非零除数的语义）。本批补上**直接证据**：
- 新测试 `semantics_u64_div_by_runtime_zero_traps`：`fn f(a: u64, b: u64) -> u64 { a / b }`（`%` 各跑一遍），`main` 里 `state.x = f(7u64, 0u64)` —— 除数来自形参（**运行期值**，不是常量 0，后者是编译错误）；
- 断言：`zl-avr-sim` 跑满 50_000 周期后 `state.x` **仍为初值 0** ⇒ 程序卡在 `RJMP .`，**没有静默返回 0 继续执行**（可观测停机 = trap 近似，与后端其它 trap 同口径）。
- **反空转（实测红后恢复）**：把 `emit_udivmod64` 里除零检测的 `CPI OP,0` 改成 `CPI OP,1`（检测失效）⇒ 测试**立即红**（长除会跑完 64 轮并把 `0xFFFF…FF` 之类的商写回）；恢复后 3 条 u64 除法测试全绿。

### 169.2 证据

- `zl-cgen-avr` **semantics 164 passed（+1）**、**165 lib tests**、**avr_build 66** 全绿；
- `clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`check-assertions` **2921/134**；`check-docs` ✓；`gen-docsite --check` EXIT=0；
- 未改任何生产代码（只加测试）⇒ 产物完全不变（金标准①② 不受影响）；**真板 ✗**。

### 169.3 未做 ✗（不变）

u64 **运行期移位量**（仍 E8002；下一批按 §167.2 路线①直接发 `CALL`）、u64↔f32、`f32→i32`、性能（f32 乘/除、u64 乘/除未优化）、记录 inout/嵌套记录/记录数组/u16 元素/多维数组/硬件栈帧/栈溢出检测、8051 中断收尾、8051 UART DMA/12T、Xtensa CCOMPARE/事件、C/STM32/CAN 真机档系列；**全部真板验证 ✗**。

---

## 170 批次·九十（**不需要真板**）：**定位 u64 运行期移位·第二次失败的确切根因（sigs 表构建时机）**（2026-11-12）

### 170.1 根因（读码定位，未改代码）

`§167` 的失败 E8002「`__zl_u64_shr(…)` 的实参 —— 没有值形参签名的函数不接受实参」：直接原因在
`Cg::emit_user_call`：它先查 `self.sigs.get(name)`，查不到且 `args` 非空就报这条兜底错。
而 `self.sigs` 来自 `lower` 里的 **`check_value_fn_signatures(program, &mut diags)`**（`lib.rs:9232`）：
该函数**只把"调用图里可达/被用到"的函数收进签名表**（`sigs.insert` 前后有 `calls.retain(|c| sigs.contains_key(c))` 之类的可达性收敛，`lib.rs:2293–2370`）。
我们在 `lower` 里**按需追加的合成助手**（`__zl_u64_shl/shr`）只在 `eval_bin_u64` 里被**合成调用**（MIR 层没有 `Expr::Call` 到这个名的调用点），
⇒ 对可达性分析而言它们是**死函数**、不进 `sigs`；但真正的 `Expr::Call` 求值发生在其后 ⇒ 查不到签名 ⇒ 报 E8002。
（`__zl_f32_*`/`__zl_u32_mul` 不受影响：它们由 `eval_bin` **直接发 `CALL` 机器码**、根本不走 `sigs`。）

### 170.2 下一次的两条正确修法（二选一，优先①）

1. **直接发 `CALL`（与 f32/u32 助手同路线）**：在 `eval_bin_u64` 的 `Shl/Shr` 非常量分支里，先求值 lhs/rhs 并**存 SRAM 临时槽**，再照 **现有 u64 调用点**的 ABI 手工装参并 `self.a.call("fn___zl_u64_shl")`：
   - 首参 u64 ⇒ `[r24,r25,r22,r23,r20,r21,r18,r19]`；
   - 次参 u64 ⇒ 按既有 u64 **栈传参**约定压栈 8 字节（照 `semantics_u64_add64_with_stack_param` 的调用点字节序/顺序）；
   - 返回 u64 也在同一组寄存器；**必须注意**：压栈/装参过程中不能破坏 u64 ABI 组里已装好的首参（先装首参还是先压栈要照现有调用点顺序）。
   参照实现：`emit_f32_helper_call`（`lib.rs:4882`）就是"求值 → 存槽 → 装参 → `self.a.call(...)` → 结果留在 ACC"的完整样板。
2. **更早注入 + 让可达性分析认到**：在 `lower` 一开始（`check_value_fn_signatures` 之前）按需注入助手，并在代码生成里保留它们（不被裁剪）；这要求先扫**不含助手**的原始 Program 判断是否用到运行期移位。路径更绕、且要小心"注入后产物不变"边界，不如①直接。

### 170.3 状态

本轮**未改任何代码**（只读码定位根因），工作树仍是 §169 的全绿状态：
```
avr 165 ｜ semantics 164 ｜ avr_build 66 ｜ 8051 163 ｜ mcs51 86 ｜ xtensa 244+4 ｜ xtensa_build 41 ｜ cgen 63 ｜ mir 23 ｜ syntax 27 ｜ spec 4 ｜ avr-sim 93
clippy -D warnings 0 ｜ spec 23/48/112/25 ｜ assertions 2921/134 ｜ packages 145/66 ｜ docs ✓ ｜ docsite 0 ｜ 金标准①② ✅
```
**u64 运行期移位量仍 ✗（E8002 保留）**；**真板 ✗**。

---

## 171 批次·九十一（**不需要真板**）：**AVR `u64` 运行期移位量 `<<`/`>>` 落地（内联循环 + `k≥64` trap；Lead 亲自实现）** ✅（2026-11-12）

### 171.1 实现（`crates/zl-cgen-avr/src/lib.rs` 的 `eval_bin_u64`）

按 §166.2「先最小用例」的办法分两步做成：
1. **先只做循环**（不接 trap）：求值 lhs 存 8 字节临时槽；求值 rhs 存临时槽 `v`；把 lhs 8 字节取回 u64 ABI 寄存器组；计数槽 = `v` 低字节；循环头 `CPI cnt,0` + `BRNE +1` + `RJMP done`（k=0 直接完成），体内**逐位**移位——右移 `高→低` `LSR/ROR` 链、左移 `低→高` `ADD rd,rd`/`ADC rd,rd` 链，计数 `SUBI` 后 `RJMP` 回循环头。**这一版 sim 对照 host 一次通过**（k=0/1/3/8/13/63）⇒ 证实 §166 的手写版失败在 trap/标签部分，循环本身没问题。
2. **再接 `k≥64 ⇒ trap`**（`docs/04:113`）：① 高 7 字节或起来必须为 0（`CPI/BRNE +1`）；② 低字节 `CP v0,64` 后用 `BRBS C` 判断 `<64`；任一不满足 ⇒ `RJMP l_trap`，`l_trap` 处 `RJMP .` 自旋停机（可观测停机，**不 mod 64 截断**）。trap 块放在循环之后、`l_done` 之前，由循环出口 `RJMP l_done` 跳过。
**未做 ✗**：u64↔f32、`f32→i32`、性能（每位一遍 8 字节链，真机约数千周期；**未优化** ✗）、**真板 ✗**。**产物不变边界**：不用运行期移位量的 u64 程序完全不受影响。

### 171.2 证据（sim 真跑 + 反空转 + 真构建）

- **`zl-cgen-avr` semantics 165 passed**（+2）：
  ① `semantics_u64_runtime_shift_loop_only`：`0x0102030405060708` 的 `<< k` / `>> k`（k=0/1/3/8/13/**63**，k 走 u64 形参 ⇒ **运行期值**）与 host `u64` **逐位相同**；
  ② `semantics_u64_runtime_shift_by_64_traps`：k=64 ⇒ 跑满 50_000 周期后 `state.x` 仍为初值 0 ⇒ **trap 生效、不 mod 64 截断**。
- **反空转（实测红后恢复）**：把 `k<64` 判据的 `BRBS C`（bit0=C）误写成 `BRBS Z`（bit1）⇒ `semantics_u64_runtime_shift_loop_only` **立即红**；恢复后两测全绿。
- **`avr_build` 67 passed（+1）**：`avr_u64_runtime_shift_builds` —— `fn sh(a: u64, b: u64) -> u64 { a >> b }` 在 `zhul/avr` 真机档**构建成功、无 E8002**。
- **旧断言清理**：删除 lib 单测 `u64_runtime_shift_is_point_named` 与 semantics 里仍期待「u64 运行期移位 E8002」的旧测试（lib 165→164、semantics 164→165）。
- **门禁**：`build --workspace` ✓；`clippy --workspace --all-targets -- -D warnings` ⇒ **0**；`gen-stdlib` **23/48/112/25**（未改 spec）；`check-assertions` **2925/134**；`check-packages` 145/66；`check-docs` ✓；`gen-docsite --check` EXIT=0；金标准①② 产物不变 ✅。

### 171.3 AVR u64 能力现状（**除 u64↔f32 转换外全部支持**）

`+`/`+%`/`-`/`-%`、逐位 `and`/`or`/`xor`、`<<`/`>>`（**常量与运行期**；运行期移位量 ≥64 ⇒ trap）、`*`（模 2⁶⁴）、`/`/`%`（64 轮长除）、六种比较、值传参/返回值/栈传参/state 字段。
**仍缺 ✗**：u64↔f32 转换、性能优化（u64 乘/除/运行期移位都未优化）、**真板 ✗**。

---

## 172 批次·九十二（**不需要真板**）：**文档对账·九十一（AVR u64 运行期移位）** + 下一阶段起点（2026-11-12）

### 172.1 文档对账·九十一（task-234）

只改 **7 份 docs**（含 `docs/14` 计数行；备份 `/tmp/bk_docs_b91_20261114_141147/`；docs-site 重生成 + `--check` EXIT=0；未碰 spec/crates/PROGRESS）：
- `docs/05`（u64 段 E8002 清单去掉「运行期移位量」+ 新增运行期移位完整段+证据+坑；历史 div/cmp 段的未做表述同步）、`docs/17`（u64 能力段同口径 + 运行期移位段）、`docs/19`（AVR u64 行：新增运行期移位证据）、`docs/22`（§0 ✅ + **T4 149**；T4 116/146/147/148 与历史 bullet 统一为「u64 只差 **u64↔f32 转换/性能**」）、`docs/23`（批次 + **坑清单**：① 先"只做循环不接 trap"单独 sim 对照 host，再接 trap——前两次失败都在 trap/标签部分（手写字节级循环+标签；MIR 合成助手因"不在调用图可达集"不进 `sigs` ⇒ E8002）；② 循环头必须先判 0；③ 计数用 SRAM 槽而**非 `r20`**（r20 是 u64 ABI 第 5 字节））、`docs/26`（AVR u64 运行期移位判据 + 坑）、`docs/14`（计数行）。
- 计数归一：avr **164** lib + semantics **165**（含 219j +2；lib 165→164 系 1 条移入 semantics）、avr_build **67**、8051 163、mcs51 86、xtensa 244+4、xtensa_build 41、cgen 63、mir 23、syntax 27、avr-sim 93、spec **23/48/112/25**、assertions **2929/134**、packages 145/66；**无偏差**。
- 门禁：check-docs（92 行/489 表/428 围栏/233 链接/57 引用）、docsite --check EXIT=0、doc-status 76 页、doc-snippets 81 块、shared-facts 11 条全绿；文档中已无「u64 运行期移位量未做」过期断言。

### 172.2 AVR u64 现状（本轮系列收口）

**已支持**：`+`/`+%`/`-`/`-%`、逐位 `and`/`or`/`xor`、`<<`/`>>`（**常量与运行期**；运行期移位量 ≥64 ⇒ trap，`docs/04:113`）、`*`（模 2⁶⁴）、`/`/`%`（64 轮恢复余数长除，除零 trap）、六种比较（8 字节 `CP/CPC` 链）、值传参/返回值/栈传参/state 字段。
**仍缺 ✗**：**u64↔f32 转换**、性能（u64 乘/除/运行期移位均未优化：估算乘法/长除数万周期、运行期移位每位一遍 8 字节链）、**真板 ✗**。

### 172.3 下一阶段起点（8051 中断收尾，风险最低）

1. **8051 `irq_count` 清零/取走变体**（spec + `zl-cgen-8051` + Exec8051/e2e + docs 同批）：
   - `spec/stdlib.json` 增方法（如 `Pwm.irq_count_reset()` / `AnalogIn.irq_count_reset()`，语义：返回当前计数并清零，或单纯清零——**先定 API 再实现**，避免半途改 spec）；
   - `zl-spec` 生成器重跑（`gen-stdlib`，当前 **23/48/112/25**）；
   - 8051 后端 `lower/emit` 增寄存器级清零（计数器在 SRAM 的 `__zl_{pwm,adc}_irq_count` 上，`LDI 0` + 逐字节 `STS`）；
   - 证据：Exec8051 真跑（计数递增后取走=值、再取=0）+ `mcs51_build` e2e + 反空转（去掉清零 ⇒ 测试红）。
2. 之后：PWM CC1..4/触发/COM/刹车中断源（需先摘手册页取证）、中断模式行缓冲、真实中断时序/嵌套（Exec8051 无派发，只能寄存器级/模型级证据）。
3. AVR 侧下一批：**u64↔f32 转换** 或 **f32 乘/除性能优化** 或 **帧分配方案①**（每项单独批、需逐位回归）。

---

## 173 批次·九十三（**不需要真板**）：**会话交接快照（下一步任务的精确落点）**（2026-11-14）

### 173.1 交接状态（本会话结束时的全绿基线）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0
zl-cgen-avr 164 lib + semantics 165 ｜ zl-cgen-8051 163 ｜ avr_build 67 ｜ mcs51_build 86 ｜ xtensa 244+4 ｜ xtensa_build 41
zl-cgen 63 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
spec 23/48/112/25 ｜ check-assertions 2929/134 ｜ check-packages 145/66 ｜ check-docs ✓ ｜ gen-docsite --check EXIT=0 ｜ 金标准①② ✅
```

**本会话没有未提交的半成品**：两次失败尝试（u64 运行期移位 §166/§167）都已回滚，最终由 §171 以「先循环后 trap」做成并通过全部验证；工作树无残留（本轮落笔前 `find crates spec tools docs -newer PROGRESS.md` 为空 ⇒ 代码自 §171/§172 起零改动）。
**本轮实测复核了两门便宜门禁**（其余沿用 §171/§172 的全量绿）：`python3 tools/gen-stdlib.py --check` **EXIT=0**（23 种类 / 48 配置 / **112 方法** / 25 内建）、`python3 tools/check-assertions.py` **EXIT=0**（134 文件 / 2929 条），与上面基线一致。备份：`/tmp/bk_20261112a/PROGRESS.md`（= 改前逐字节相同，md5 同）。

### 173.2 下一个任务：8051 `irq_count` 取走（清零）变体 —— **已按代码核实，照本节直接做**

> **本节修正了本文件 16:24 版的 3 处事实错误**（那条已删）：① `AnalogIn` **没有** `irq_count`、ADC 侧**根本没有计数槽**（只有 `__zl_adc_latest`/`__zl_adc_ready`）；② PWM 计数槽真名是 **`__zl_pwm_irqs`**（不是 `__zl_pwm_irq_count`）；③ 8051 清零用 `MOV direct,#00H` / `CLR A`+`MOV direct,A`，**不是** AVR 的 `LDI`/`STS`。下面的落点都已对着源码核过，不需要再做调研。

#### 173.2.0 先知道的 5 个事实（2026-11-14 读码/实测）

1. **ADC 侧要「新增计数」**：spec `AnalogIn` 现只有 `read`/`read_mv`；`Adc(irq = true)` 的 ISR（`crates/zl-cgen-8051/src/emit.rs` ADC ISR 块，行 ~554-566）只做四件事：清 `ADC_FLAG`（`ANL 0xBC,#0xDF`）→ 读 12 位结果进 `__zl_adc_latest` → `__zl_adc_ready = 1` → 重写 `ADC_START` 续转。⇒ `AnalogIn.irq_count_reset()` 要「返回当前计数」，**必须先给 ADC ISR 加 u32 计数槽 `__zl_adc_irqs`（每次转换完成 +1）**。这是本任务唯一的新增能力（不是纯「读+清」），也是最容易踩空的一步。
2. **PWM 计数槽**：`__zl_pwm_irqs`（u32、DATA），只在 `self.pwm_irq_requested` 时由 `lower.rs` 声明（行 ~1419）；读法见 `emit.rs::emit_pwm_irq_count`（行 ~4921：4× `mov_a_direct` + `mov_direct_a`）。
3. **`PwmPair.irq_count()` 与 `Pwm.irq_count()` 共用同一个 `__zl_pwm_irqs`**（8051 的 `PwmPair` 是 PWMA 通道 1 互补对 ⇒ 同一条 00D3H 向量、同一个计数；两者不能都开 `irq` ⇒ E8002 单实例）。**本批不加 `PwmPair.irq_count_reset()`**（否则方法数 115，与「112 → 114」口径冲突）⇒ 已登记 §173.3 排队项。
4. **清零编码**（8051 没有 `LDI/STS`）：`CLR A`（`E4`）+ 4× `MOV direct,A`（`F5 lo`）= 9 B（推荐，`asm.clr_a()` + 4× `asm.mov_direct_a(base+k)`）；或 4× `MOV direct,#00H`（`75 lo 00`）= 12 B（`asm.mov_direct_imm`）。**不要 MOVX**（计数槽在 DATA，不在 XFR 空间）。
5. **读+清不是原子操作**：ISR 可能在「读 4 字节」与「清 4 字节」之间插入并丢一次计数 ⇒ 用 `CLR EA`（`C2 AF`，`asm.clr(regs::EA_BIT)`）把 读→清 包起来，然后 `SETB EA`（`D2 AF`，`asm.setb(regs::EA_BIT)`）；`irq = true` 时 ISR 初始化必然已 `SETB EA`，所以「恢复成 SETB EA」是对的。Exec8051 无中断派发 ⇒ 这条竞态**测不出来**，按「实现上的保守处理」写进文档，**不要写成已验证**。

#### 173.2.1 API（用户已定，不再讨论）

- `Pwm.irq_count_reset() -> u32`、`AnalogIn.irq_count_reset() -> u32`；语义 = **返回当前累计计数并清零**（「取走」）；无参；只支持 `let n = …` / `state.n = …` 两个**根位置**（与 `irq_count()` 同口径，表达式内嵌仍未做 ✗）；要求 `irq = true`，否则 E8002「没有中断就没有计数」；8051 之外仍 E8002 点名（不留 undefined symbol）。

#### 173.2.2 spec（2 个 kind + 1 次生成 + 1 份 md）

1. `spec/stdlib.json`：**family = `Pwm`**（methods 里 `irq_count` 之后，行 ~211）与 **family = `AnalogIn`**（`read_mv` 之后）各加一条，形状照 `irq_count`：`{"name":"irq_count_reset","params":[],"ret":"u32","c":"zl_pwm_irq_count_reset({handle})","doc":"…"}`；AnalogIn 的 `c` 用 `zl_adc_irq_count_reset({handle})`。注意 kind **没有 `name` 字段、用 `family`**；`AnalogIn` 的 `paths` 是 `["AnalogIn","Adc"]`。
2. `python3 tools/gen-stdlib.py` 重生成 `crates/zl-spec/src/stdlib.rs`，再跑 `--check`：应打印 **23 种类 / 48 配置 / 114 方法 / 25 内建**（当前 112，已实测见 §173.1）。
3. `spec/stdlib.md`：`Pwm` 的 `irq_count` 行（行 268 附近）与 `AnalogIn` 的 `read`/`read_mv` 行各加一行；把「不清零 / 单调递增」的表述改成「单调递增；**取走**用 `irq_count_reset()`（本批新增）」；`PwmPair` 行（行 269）注明「仍只有只读 `irq_count()`；取走变体排队」。

#### 173.2.3 8051 后端（5 处，按依赖顺序）

1. `crates/zl-cgen-8051/src/ir.rs`：在 `PwmIrqCount`（行 ~590）旁加 `PwmIrqCountReset { dst: String }` 与 `AdcIrqCountReset { dst: String }`（注释写清：读槽 → dst，然后槽清零；EA 守卫；非原子说明）。
2. `crates/zl-cgen-8051/src/lower.rs`：
   - `pwm_irq_count_stmt`（行 ~2474）：把 `if method != "irq_count"` 放宽成 `"irq_count" | "irq_count_reset"`，按方法名产出 `PwmIrqCount` / `PwmIrqCountReset`；其余校验原样保留（无实参、kind 以 `Pwm` 开头、`pwm_irq_requested`、`ret == U32`）。
   - 新增 `adc_irq_count_reset_stmt`（照抄上式形状）：`Stmt::Let` / `Stmt::Assign{Target::StateField}` 两个根位置 + `method == "irq_count_reset"` + 句柄 kind 为 `AnalogIn`（或 `Adc`，以程序里实际 kind 字符串为准）+ `self.adc_irq_setup.is_some()`（否则 E8002「没有中断就没有计数」）+ `ret == U32` ⇒ `AdcIrqCountReset`。
   - 下译链（行 ~3229，紧跟 `pwm_irq_count_stmt`）挂 `adc_irq_count_reset_stmt`。
   - **ADC 计数 lazy 插桩**（与 `tx_dropped`/`rx_dropped` 同口径；行 ~1012-1055 有现成先例 `collect_method_handles(&f.body, "tx_dropped", …)`）：预扫描用户语句里有没有 ADC 的 `irq_count_reset` ⇒ **有才** `self.declare("__zl_adc_irqs", ir::Type::U32)` 并给 ISR 插 INC 链；没有 ⇒ 既有 ADC irq 产物**逐字节不变**（保住既有 SHA）。同理在 `self.adc_irq_setup` 分支（行 ~1430）声明槽。
3. `crates/zl-cgen-8051/src/emit.rs`：
   - 新增 `emit_pwm_irq_count_reset(dst)`：`clr(EA_BIT)` → 4×(`mov_a_direct(src+k)` + `mov_direct_a(dst+k)`) → `clr_a()` + 4×`mov_direct_a(src+k)` → `setb(EA_BIT)`；`place`/类型断言照抄 `emit_pwm_irq_count`（行 ~4921）。
   - 新增 `emit_adc_irq_count_reset(dst)`：同上，槽名 `__zl_adc_irqs`。
   - **ADC ISR 加计数**（行 ~554-566，在 `e.asm.mov_direct_imm(ready, 1);` 之后）：照抄 PWM ISR 的 32 位 INC 链（行 ~583-598：`inc_direct(base)`，低字节回绕再逐字节 `inc_direct`，3 个 `new_label` + `jnz` 跳过）；ISR 已 PUSH ACC ⇒ 不需新增保存。
   - dispatch（行 ~5502 旁）：`Stmt::PwmIrqCountReset` / `Stmt::AdcIrqCountReset` 各接一行。
4. `crates/zl-cgen-8051/src/lib.rs`：新增 2 个 crate 单测（结构 + Exec8051 真跑），`mk` 形状照 `pwm_irq_vector_isr_and_count_exec`（行 2848）/ `adc_irq_isr_vector_bits_and_exec`（行 2665）。
5. **产物不变边界（硬验收）**：PWM 侧只有调用新方法的程序才多约 9~14 B（读路径本来就存在）；ADC 侧 lazy ⇒ 不调用即零变化 ⇒ **PWM/ADC irq 既有夹具 SHA 应全部不变**。

#### 173.2.4 非 8051 后端（点名，不留 undefined symbol）

- **C**：`crates/zl-cgen/src/lib.rs::periph_call`（行 ~4248）的条件从 `method == "irq_count"` 扩到 `|| method == "irq_count_reset"`，并覆盖 `AnalogIn` family（C 无 ADC 中断/无计数）；`spec_c_templates_match_runtime_header` 的**有意例外清单**（行 ~6272）同步加 `irq_count_reset`（Pwm/PwmPair 与 AnalogIn），否则运行时头符号审计红。
- **AVR/Xtensa**：走既有「未知外设方法 ⇒ E8002」路径，预计零改动；`crates/zl/tests/avr_build.rs` / `xtensa_build.rs` 各 +1 用例（`Pwm(irq = true)` + `state.n = p.irq_count_reset()` ⇒ E8002 含方法名）钉住。
- `python3 tools/check-stdlib-methods.py`：新方法只要**不**报 E2001/E9208 就过（它容忍后端 E8002）。

#### 173.2.5 证据（三条缺一不可）

1. **Exec8051 真跑**（无中断派发 ⇒ 直接预置槽 + 人工置 PC）：
   - PWM：预置 `__zl_pwm_irqs = 0x1234_5678` ⇒ `let n = p.irq_count_reset()` 得 0x1234_5678 且槽 4 字节全 0；再 `state.m = p.irq_count_reset()` 得 0；再人工置 PC 跑一次 PWM ISR（置 `PWMA_SR1.B0=1`）⇒ 计数 1、取走 1、再取 0。
   - ADC：`irq = true` 下 `read()` 触发 1 次 ISR ⇒ 取走 1、再取 0；人工置 PC 再跑 3 次 ⇒ 取走 3。
   - 结构断言：`C2 AF`（CLR EA）/ `D2 AF`（SETB EA）+ 读序列 4×(`E5 lo` + `F5 dst`）+ 清零 `E4` + 4×`F5 lo`（若选 4×`75 lo 00` 则断言之）。
2. **mcs51_build e2e**（`crates/zl/tests/mcs51_build.rs`）：扩 `mcs51_pwm_irq_and_count_build`（行 5785）与 `mcs51_adc_irq_sampling_builds`（行 5637）（或各 +1 用例）：24 MHz 真板级夹具 + 真源码，HEX 逐字节断言清零字节与 EA 开关；`Pwm(irq = false)` 调 `irq_count_reset()` ⇒ 构建失败 + E8002；AnalogIn 未开 irq 同理。
3. **反空转**：删掉清零语句（保留读）⇒ Exec8051「再取 = 0」断言红；删掉 ADC ISR 的 INC 链 ⇒ ADC「取走 = 1」断言红。

#### 173.2.6 收口

- `PROGRESS §174` + 备份 `/tmp/bk_20261112b`。
- docs 对账（**6 份 docs + `spec/stdlib.md` + `docs/14` 计数行**）：`docs/22`（§0 ✅ 条目 + §T4 **149 → 150**；方法 112 → 114）、`docs/05`（Pwm/PwmPair/AnalogIn 段）、`docs/17`（8051 代码生成行）、`docs/19`（真板矩阵 PWM/ADC 行）、`docs/23`（批次 + 坑清单：ADC 原本没有计数槽、必须 lazy 插桩；EA 竞态；`__zl_pwm_irqs` 真名）、`docs/26`（真板判据行）、`docs/14`（行 ~283 计数行）。
- 门禁：`gen-stdlib --check`、`check-stdlib-methods.py`、`check-assertions.py`、`check-packages.py`（应仍 145/66）、`check-docs.py`、`gen-docsite.py --check`、`check-doc-status.py`、`check-doc-snippets.py`、`check-shared-facts.py`、金标准①②。
- 计数归一（**预期，以实跑为准**）：spec **23/48/114/25**；`zl-cgen-8051` **163 → 165**（+2 单测）；`mcs51_build` **86 → 88**；`avr_build` 67 → 68、`xtensa_build` 41 → 42、`zl-cgen` 63 → 64（各 +1 E8002 用例）；`check-assertions` 2929/134 → 新值（+N）；其余（avr 164 + semantics 165、xtensa 244+4、mir 23、syntax 27、spec 4、sim 93、packages 145/66）不变。

### 173.3 其它排队项（按序）

1. **`PwmPair.irq_count_reset()`**（与 `Pwm` 共用 `__zl_pwm_irqs`，实现≈一行；做了方法数 114 → 115）；**`AnalogIn.irq_count()`**（只 peek 不取走；本批只做取走）。
2. PWM CC1..4/触发/COM/刹车中断源（**先摘 STC8H 手册 §22.7 相关页**，printed page = PDF − 22，pypdf 可用；无出处不写）。
3. 中断模式行缓冲、真实中断时序/嵌套（Exec8051 无派发 ⇒ 只能寄存器级/模型级证据）。
4. AVR：u64↔f32 转换；f32 乘/除性能（数十万周期）；帧分配方案①；u32 乘法性能；`f32→i32`（需 i32 类型）；记录 inout/嵌套记录/记录数组/`IndexPath`；u16 元素/多维数组；硬件栈帧；栈溢出检测。
5. 8051 其它：UART DMA/12T、u16/u32 十进制 tx、ADC 触发多通道/CCxIF 时序/PwmPair 多通道。
6. Xtensa：CCOMPARE/抢占/时钟 L2/`CAP_SYNC_SW`；事件与 `on irq`；C/STM32/CAN 真机档系列。
7. 阻塞/真板：`read_mv`（缺 `VREFINT_CAL` 出处）、8051 CHIPID7/8 校准、Xtensa u16、`PwmPair.hz`；**全部真板验证 ✗**。

## 174 批次·九十四（**不需要真板**）：**8051 中断计数「取走」变体 `Pwm.irq_count_reset()` / `AnalogIn.irq_count_reset()`（Lead 亲自实现）** ✅（2026-11-14 task-235）

按 §173.2 的落点直接实现。**真板依旧未验证 ✗**；Exec8051 无中断派发 ⇒ 中断时序/竞态只有寄存器级 + 模型级证据。

### 174.1 spec（方法 112 → 114，种类 23/配置 48/内建 25 不变）

- `spec/stdlib.json`：**family `Pwm`** 与 **family `AnalogIn`** 的 `methods` 各加 `irq_count_reset() -> u32`（**返回当前累计计数并清零** = 「取走」语义；8051 之外仍 E8002 点名）；`Pwm.irq_count` 与 `PwmPair.irq_count` 的 doc 补「本方法不清零，取走用 irq_count_reset()」；`AnalogIn` 没有只读 `irq_count()`（本方法即取走）。
- `python3 tools/gen-stdlib.py` 重生成 `crates/zl-spec/src/stdlib.rs`；`--check` EXIT=0：**23 种类 / 48 配置 / 114 方法 / 25 内建**。
- `spec/stdlib.md`：`Adc` 表加取走行、`Pwm` 表加取走行（清零编码/EA 竞态/`LDI·STS` 是 AVR 的坑都写进去）、`PwmPair` 行注明「取走变体未做 ✗（排队 §173.3）」、`Pwm.irq_count` 改「本方法不清零」。

### 174.2 8051 后端（4 文件）

1. `ir.rs`：`PwmIrqCountReset { dst }`、`AdcIrqCountReset { dst }`（注释写清读槽→dst→清零、EA 守卫、非原子）。
2. `lower.rs`：
   - `pwm_irq_count_stmt` 扩成 `irq_count` | `irq_count_reset`（其余校验不变）；**`irq_count_reset` 只做单路 `Pwm`**，`PwmPair` 若到达下译期 ⇒ E8002 并写明「会破 112→114 口径，排队」（spec 里也没声明它）。
   - **新钩子 `adc_irq_count_reset_stmt`**：根位置（`let` / `state.` 赋值）+ `method == "irq_count_reset"` + kind `Adc`/`AnalogIn` + 走同一条 `adc_setup`（校验脚/通道/时钟/互斥，并把 `adc_irq_setup` 置位）+ `irq = true`（否则 E8002「没有中断就没有计数」）+ `ret == u32`。挂在 `pwm_irq_count_stmt` 之后。
   - **lazy 预扫描 `adc_irq_count_used`**：用既有 `collect_method_handles(&f.body, "irq_count_reset", …)`（与 `tx_dropped()`/`rx_dropped()` 同一条先例）⇒ 有 ADC 句柄才 `declare("__zl_adc_irqs", U32)`；不取走 ⇒ 不分配、ISR 字节不变。
3. `emit.rs`：
   - 公共实现 `emit_irq_count_reset(slot, what, dst)`：`CLR EA`（`C2 AF`）→ 4×(`MOV A,direct` + `MOV direct,A`) 读进目标 → `CLR A`（`E4`）+ 4×`MOV direct,A`（`F5 lo`）**清零 4 字节（9 B）** → `SETB EA`（`D2 AF`）。**8051 没有 AVR 的 `LDI/STS`；计数槽在 DATA ⇒ 不用 MOVX**。两个薄封装 `emit_pwm_irq_count_reset` / `emit_adc_irq_count_reset`。
   - **ADC ISR 的 lazy 计数**：`e.plan.lookup("__zl_adc_irqs")` 有槽才插 32 位 INC 链（4×`INC direct` + 3×`MOV A,direct`+`JNZ`，**20 B**，与 PWM ISR 同形）；ISR 入口已 PUSH ACC ⇒ 不需新增保存。
   - 同步 4 处分派/分析表：`stmts_need_clock`（不读时钟）、`s_uses_at_r0`（不用 @R0）、`isr_clobber`（只碰 ACC、不碰 DPTR/临时槽）、`s_may_use_xdata`（不碰 XDATA）、`emit_stmts` 两个新分支。

### 174.3 证据（Exec8051 真跑 + e2e + 反空转，全实跑）

- `zl-cgen-8051` **163 → 165**（+2 单测）：
  - `pwm_irq_count_reset_takes_and_clears`：结构序列 `C2 AF` + 4×(`E5 cnt+k`,`F5 dst+k`) + `E4` + 4×`F5 cnt+k` + `D2 AF`；**Exec8051 真跑**：预置计数 `0x1234_5678` ⇒ 取走 = 0x1234_5678、槽 4 字节全 0、再取 = 0；人工置 PC 跑一次 PWM ISR（注入 `PWMA_SR1.B0=1`）⇒ 计数 1、取走 1、再取 0。
  - `adc_irq_count_reset_takes_and_clears`：同样的结构序列；**lazy 断言**——有 `__zl_adc_irqs` 槽的 ISR 比没槽的同款程序长 **20 B**（INC 链）；真跑：预置 7 ⇒ 取走 7、再取 0、槽清零；人工置 PC 跑一次 ADC ISR ⇒ 计数 1、再取 1、再取 0。
- `mcs51_build` **86 → 87**（+1 e2e `mcs51_irq_count_reset_builds`，24 MHz 真板级夹具 + 真源码真构建）：
  - `Pwm(hz=1_000, irq=true)` + `state.n = lamp.irq_count_reset()` ⇒ HEX：向量 `00D3H=02`、`C2 AF`/`D2 AF`、`E4`+4×`F5 xx` 清零；无 E8002。
  - `Adc(irq=true)` + `state.n = adc.irq_count_reset()` ⇒ HEX：向量 `002BH=02` + **20 B 的 32 位 INC 链**（`05 a / E5 a / 70 r` ×3 + `05 a+3`）；**同配置不取走 ⇒ 没有这段**（lazy，既有产物字节不变）。
  - 没开 `irq` 就取走（Pwm/Adc 各一条）⇒ 构建失败 + E8002。
- `avr_build` **67 → 68**（`avr_irq_count_reset_is_named_not_silently_ignored`：`irq = false` 的合法配置 + 值位置取走 ⇒ E8002「表达式 `外设方法调用`」，不静默 0）；`xtensa_build` **41 → 42**（Pwm 与 Adc 两组，诊断点名 `irq_count_reset`）；`zl-cgen` **63 → 64**（`irq_count_reset_is_declaration_level_e8002`：C 宿主档 Pwm/AnalogIn 都声明级 E8002，且 `spec_c_templates_match_runtime_header` 登记为有意例外）。
- **反空转（两条都实测红后恢复）**：① 删掉清零三字节（保留读）⇒ 两个 crate 单测在结构序列断言上红；② 禁用 ADC ISR 的计数块（`if let Some(base) = adc_cnt.filter(|_| false)`）⇒ crate 单测红（`left: 28, right: 48`，lazy +20 B 断言）。
- **产物不变边界**：Pwm 侧只有调用新方法的程序多约 14 B（`C2 AF`+`D2 AF`+9 B 清零；读路径本来就有）；ADC 侧 lazy ⇒ 不调用即零变化 ⇒ 既有 PWM/ADC/UART/Timer0 夹具 SHA 全部不变（86→87 组 e2e 全绿为证）。

### 174.4 计数归一（实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0
zl-cgen-avr 164 lib + semantics 165 ｜ zl-cgen-8051 **165** ｜ avr_build **68** ｜ mcs51_build **87** ｜ xtensa 244+4 ｜ xtensa_build **42**
zl-cgen **64** ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
spec **23/48/114/25** ｜ check-assertions **2936/134** ｜ check-packages 145/66 ｜ check-docs ✓ ｜ gen-docsite --check EXIT=0 ｜ 金标准①② ✅
```

### 174.5 坑（本批真踩到的）

1. **ADC 侧原本根本没有计数槽**（只有 `__zl_adc_latest`/`__zl_adc_ready`）⇒ 「取走」必须先加 lazy 计数；§173.2 已把这个前提钉住，否则会写出"读一个不存在的槽"。
2. **钩子抢单**：`pwm_irq_count_stmt` 先按方法名匹配，`Adc.irq_count_reset()` 也被它接住并报「kind 不是 PWM/PwmPair」；修法 = `irq_count_reset` 且 kind 非 `Pwm` 时 **`return None`** 交给 ADC 钩子（由 `mcs51_irq_count_reset_builds` 真构建抓到）。
3. **8051 没有 `LDI`/`STS`**（那是 AVR）：清零 = `CLR A` + 4×`MOV direct,A`（9 B）；槽在 DATA ⇒ 不用 MOVX。
4. **读+清不是原子的**：ISR 可在「读 4 字节」与「清 4 字节」之间插入并丢一次计数 ⇒ `CLR EA` … `SETB EA` 包住；`irq=true` 时 ISR 初始化必已 `SETB EA`，所以恢复值正确。**Exec8051 无中断派发 ⇒ 这条竞态测不出来**，文档只写「实现上的保守处理」，不写成已验证。
5. lazy 计数的 ISR 里用 ACC 是安全的（入口已 PUSH ACC），但**别新增 DPTR 使用**（否则 ISR 的 PUSH 集合要跟着扩；本批清零/读计数全走 direct 寻址）。

### 174.6 未做 ✗（不变/新增）

- **`PwmPair.irq_count_reset()`**（与 `Pwm` 共用同一个 `__zl_pwm_irqs`，实现≈一行；做了方法数 114 → 115，排队）；**`AnalogIn.irq_count()`**（只 peek 不取走）未做。
- 「取走」的**任意表达式位置**（只有 `let` / `state.` 赋值两个根位置）、`PwmPair`/多 PWM/多 ADC。
- 真实中断时序/嵌套/排队（Exec8051 无派发）、**EA 竞态不可测**、**真板未验证 ✗**。

### 174.7 docs 对账（task-236）+ 门禁（全实跑）

- **6 份 docs + `spec/stdlib.md` + `docs/14` 计数行**（备份 `/tmp/bk_docs_b94_20261114_200240/docs/`）：
  `docs/05`（`Adc(irq)` 段加 ADC 取走、`Pwm(irq)` 段加 PWM 取走、`PwmPair` 段注明取走未做 ✗）、`docs/17`（8051 代码生成行加 task-235）、`docs/19`（ADC 行与 PWMA 行各加取走证据）、`docs/22`（§0 新增 ✅ 条目 + **T4 149 → 150**）、`docs/23`（**批次·九十四补充** + 坑清单：钩子抢单、读+清非原子、8051 无 LDI/STS）、`docs/26`（真板判据 = 先开 irq → 让计数非零 → 取走一次得 N → 再取得 0；lazy 计数说明）、`docs/14`（`avr_build` **67 → 68**）、`spec/stdlib.md`（Adc/Pwm 取走行 + PwmPair 未做）。
- `python3 tools/gen-docs-site.py` 重生成 + `--check` **EXIT=0**；`check-docs`（111 错误码/全表）、`check-doc-status`（76 页）、`check-doc-snippets`（81 块）、`check-shared-facts`（11 条）全绿。
- 代码门禁全绿（逐条实跑，见 §174.4 的计数）：`build --workspace`、`clippy --workspace --all-targets -- -D warnings`、`cargo test -p zl-cgen-8051/avr/xtensa/cgen/mir/syntax/spec/zl-avr-sim`、`cargo test -p zl --test mcs51_build/avr_build/xtensa_build`、`gen-stdlib --check`、`check-assertions`、`check-packages`。
- **如实记录的预置红（与本批无关）**：`tools/check-stdlib-methods.py` 在本机对本批之前的 `PwmPair`/`PwmCapture`/`Can`/`Fake*` 族就报 E2001（脚本 `HANDLE` 表缺这些族的句柄；不是本批引入）——本批两个新方法在该脚本里是 **✓ 可解析**（Pwm/AnalogIn 都有 HANDLE 条目）。该脚本不在 §173.1 基线门禁列表里，故不改变「全绿」口径。
- `tools/check-capability-matrix.py`（**不在 §173.1 基线门禁列表里**）：它把 capabilities.json 每条能力真的跑一遍
  （每条 600 s 上限，整套要长时间），本轮**未跑完** ⇒ 如实记为「未跑」，不当作绿也不当作红；
  本批没有改 `spec/capabilities.json`（capability 矩阵内容未变）。
- **金标准①②**：本批只改 8051 后端/spec/docs，不触碰 Xtensa 镜像编码与 GD32 产物 ⇒ 沿用 §173 快照（本轮未复跑）。

## 175 批次·九十五（**不需要真板**）：**8051 中断计数矩阵补齐：`PwmPair.irq_count_reset()` + `AnalogIn.irq_count()`（Lead 亲自实现）** ✅（2026-11-14 task-237）

按 §174.6 的排队项直接补齐（真板依旧未验证 ✗；Exec8051 无中断派发 ⇒ 时序/撕裂只有模型级说明）。

### 175.1 spec（方法 114 → 116，种类 23/配置 48/内建 25 不变）

- `spec/stdlib.json`：**`PwmPair`** 加 `irq_count_reset() -> u32`（与 `Pwm` 共用计数/向量）；**`AnalogIn`** 加 `irq_count() -> u32`（**只读 peek**，不清零）；`PwmPair.irq_count` 的 doc 补「本方法不清零，取走用 `irq_count_reset()`」。
- `gen-stdlib` 重生成 `crates/zl-spec/src/stdlib.rs`；`--check` EXIT=0：**23 种类 / 48 配置 / 116 方法 / 25 内建**。
- `spec/stdlib.md`：`PwmPair` 加取走行、`Adc` 加 peek 行 + 取走行改「取走与 peek 的分工」；**矩阵现在齐**（Pwm/PwmPair 各 peek+取走、AnalogIn peek+取走）。

### 175.2 8051 后端

1. `ir.rs`：新增 `AdcIrqCount { dst }`（peek；注释写清与取走共用 lazy 槽、**读 4 字节不是原子快照**、不丢计数）。
2. `lower.rs`：
   - `pwm_irq_count_stmt`：`irq_count_reset` 现在允许 **`Pwm` 与 `PwmPair`**（其余 `Pwm*` kind 仍 E8002）；`PwmPair` 没开 `irq` 也点名。
   - ADC 钩子改名 **`adc_irq_count_stmt`**，同时接 `irq_count`（peek）与 `irq_count_reset`（取走）→ `AdcIrqCount` / `AdcIrqCountReset`；其余校验不变（`adc_setup` 推导 / `irq = true` / u32 / 无参 / 无替身）。
   - lazy 预扫描扩成 **`irq_count` + `irq_count_reset` 两个方法任一被用到**就维护 `__zl_adc_irqs`（peek 也要有东西可读）。
   - **钩子抢单修复**：`pwm_irq_count_stmt` 对非 `Pwm*` kind 一律 `return None`（交给 ADC 钩子），不再误报「kind 不是 PWM/PwmPair」。
3. `emit.rs`：抽出公共 **`emit_irq_count_peek(slot, what, dst)`**（4×`MOV A,direct` + `MOV direct,A`，**不清零、不关 EA**），`emit_pwm_irq_count` / 新 `emit_adc_irq_count` 都是薄封装（PWM 侧字节不变）；`AdcIrqCount` 走 dispatch + 4 处分析表（不读时钟/不用 @R0/只碰 ACC/不碰 XDATA）。
4. 非 8051：C 新增 **`AnalogIn.irq_count()` 声明级 E8002**（+ `spec_c_templates_match_runtime_header` 例外）；`PwmPair.irq_count_reset()` 复用既有的「Pwm/PwmPair/AnalogIn + irq_count_reset」C 点名（C 的 PwmPair 本身在声明级就被拒，故方法级到不了）；AVR 是骨架的统一 E8002（值位置外设方法，kind 无关，未单独加 e2e）；Xtensa 加 ADC peek 点名用例。

### 175.3 证据（全实跑）

- `zl-cgen-8051` **165 → 166**（+`adc_irq_count_peeks_without_clearing`）：结构断言 peek 的 4 字节读序列；**Exec8051 真跑**：peek-only 程序预置 9 ⇒ `n = 9` 且**槽仍是 9**（peek 不清零）；peek+取走程序预置 9 ⇒ peek 得 9、取走得 9、槽清零。
- `mcs51_build` **87**（扩既有 `mcs51_irq_count_reset_builds`，+2 组真构建）：④ `PwmPair(hz=1_000, dead_time_ns=1_000, irq=true)` + `state.n = drv.irq_count_reset()` ⇒ HEX `00D3H=02`、`C2 AF`/`D2 AF`、`E4`+4×`F5` 清零；⑤ `Adc(irq=true)` + `state.n = adc.irq_count()` ⇒ HEX `002BH=02` + **20 B 的 32 位 INC 链**（lazy 计数）且**没有 9 B 清零序列**（peek 不清零）。
- `xtensa_build` **42**：`AnalogIn.irq_count()` 在 Xtensa 上点名 E8002（含 `irq_count`）。
- **反空转（两条实测红后恢复）**：① peek 误加清零 ⇒ crate 单测红（`left: 0, right: 9`，槽被清掉）；② 取走删清零 ⇒ `mcs51_irq_count_reset_builds` 红（HEX 里没有 `E4`+4×`F5`）。
- **产物不变边界**：不调用 peek/取走 ⇒ 不分配 `__zl_adc_irqs`、ISR 字节不变；`Pwm.irq_count()`/`Pwm.irq_count_reset()` 的产物不变（PWM peek 只是内部抽了公共函数，机器码逐字节相同）。

### 175.4 计数归一（实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0
zl-cgen-avr 164 lib + semantics 165 ｜ zl-cgen-8051 **166** ｜ avr_build 68 ｜ mcs51_build **87** ｜ xtensa 244+4 ｜ xtensa_build **42**
zl-cgen **64** ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
spec **23/48/116/25** ｜ check-assertions **2937/134** ｜ check-packages 145/66 ｜ check-docs ✓ ｜ gen-docsite --check EXIT=0
```

### 175.5 坑

1. **钩子抢单第二次**：`pwm_irq_count_stmt` 先按方法名匹配，`Adc.irq_count()` 又被它抢走并误报「kind 不是 PWM/PwmPair」⇒ 非 `Pwm*` kind 一律 `return None` 交给 ADC 钩子（由 `mcs51_irq_count_reset_builds` 的真构建抓到）。
2. **peek 的 4 字节读不是原子快照**：ISR 在字节之间插入可能读到撕裂值（**不丢计数**）；要强一致用「取走」变体（关 EA）。Exec8051 无派发 ⇒ 撕裂测不出来，文档只写成实现说明。
3. **PwmPair / Pwm 单实例**：两者共用 `__zl_pwm_irqs`/00D3H，同一程序只能一个开 `irq`（E8002）——取走变体不改变这条。

### 175.6 未做 ✗（不变）

- 「取走」的**任意表达式位置**（只有 `let` / `state.` 赋值两个根位置）、多 PWM/多 ADC 实例、真实中断时序/嵌套/排队、**EA 竞态与 peek 撕裂不可测**、**真板未验证 ✗**。
- 计数矩阵已齐（Pwm/PwmPair × peek/取走、AnalogIn × peek/取走）⇒ 8051 中断计数这条线本批收口；下一步转 §173.3 的**中断模式行缓冲**（不需真板）。

### 175.7 docs 对账（task-238）+ 门禁（全实跑）

- **6 份 docs + `spec/stdlib.md` + `docs/17`**：`docs/05`（ADC 段补 peek、Pwm 段把「PwmPair 取走未做 ✗」改成已补、PwmPair 段同）、`docs/17`（8051 代码生成行加 task-237）、`docs/19`（ADC/PWMA 行补 task-237 证据）、`docs/22`（§0 新增 ✅ 条目 + **T4 150 → 151**、task-235 条目的「PwmPair 取走未做」改成 task-236 已补）、`docs/23`（**批次·九十五补充** + 坑：钩子抢单第二次、peek 撕裂）、`docs/26`（补 task-237 判据）、`spec/stdlib.md`（PwmPair 取走行、Adc peek 行、取走行分工）。备份 `/tmp/bk_docs_b95_20261114_215559/docs/`（本轮 docs 改动后的快照；b94 前快照在 `/tmp/bk_docs_b94_20261114_200240/`）。
- `python3 tools/gen-docs-site.py` 重生成 + `--check` **EXIT=0**；`check-docs`（111 错误码）、`check-doc-status`（76 页）、`check-shared-facts`（11 条）、`check-doc-snippets`（81 块检查+构建）全绿。
- 代码门禁全绿（逐条实跑，见 §175.4）：`build --workspace`、`clippy --workspace --all-targets -- -D warnings`、`cargo test -p zl-cgen-8051/avr/xtensa/cgen/mir/syntax/spec/zl-avr-sim`、`cargo test -p zl --test mcs51_build/avr_build/xtensa_build`、`gen-stdlib --check`、`check-assertions`（**2937/134**）、`check-packages`（145/66）。
- **如实记录的预置红（与本批无关）**：`tools/check-stdlib-methods.py` 仍对历史族 `PwmPair`/`PwmCapture`/`Can`/`Fake*` 报 E2001（脚本 `HANDLE` 表缺句柄，b94 之前就红）；本批两个新方法在该脚本里是 ✓ 可解析（PwmPair/AnalogIn 都有 HANDLE 条目）。`tools/check-capability-matrix.py`（非基线门禁、整套很久）仍未跑完 ⇒ 记「未跑」。**金标准①②**：本批只改 8051 后端/spec/docs，不触碰 Xtensa 镜像编码与 GD32 产物 ⇒ 沿用快照。

## 176 批次·九十六（**不需要真板**）：**8051 中断模式行缓冲（`rx_interrupt = true` 下的 `take_line`/`rx_len`，Lead 亲自实现）** ✅（2026-11-14 task-239）

按 §175.6 的下一步做。**spec 结构零变更**（方法数仍 116）——本批只放开中断模式的拒绝分支 + 换第 ① 步字节来源；真板依旧未验证 ✗。

### 176.1 设计（为什么可以零 spec 改动）

- `take_line`/`rx_len` 方法早已在 spec 里（行缓冲族），限制来自 8051 后端的 `uart_line_periph` 检查：
  「配了 `rx_interrupt = true` 的实例 ⇒ 行缓冲类方法 E8002」。本批把其中 **`take_line`/`rx_len`** 放开。
- 实现方式：`take_line` 的状态机（换行/空行/行满/交付/容量截断）**逐字节复用**，只把第 ① 步
  「抽干来源」从**轮询 `SCON.RI`** 换成**从接收环 pop**（ISR 填环、主循环 drain）：
  `MOV A,head` → `CJNE A,tail`（相等 ⇒ 空、退出）→ `MOV DPTR,#ring + tail` → `MOVX A,@DPTR` →
  `INC tail` → `ANL A,#1F`（与 `read()` 的 `UartRingRead` 同一套指针规则）。
- IR：`Stmt::UartTakeLine` 增 `ring: Option<UartRingSrc>`（`None` = 轮询，既有；`Some` = 环）；
  `lower` 的 `line_ring_src()` 按实例（UART1 有接收环）决定。**轮询模式的机器码逐字节不变**
  （`None` 分支原样发射，没有多余指令）。

### 176.2 代码（3 文件）

1. `ir.rs`：`UartRingSrc { ring, head, tail }`（XDATA 32 B + DATA 指针）+ `UartTakeLine.ring`。
2. `lower.rs`：`line_ring_src()`；两处 `UartTakeLine` 构造点带上来源；`uart_line_periph` 对
   `rx_interrupt` 实例**放行 `take_line`/`rx_len`**（`take_frame`/`flush`/`baud()`/行缓冲 `rx_dropped` 仍 E8002，文案改窄）；
   内部测试解构加 `..`。
3. `emit.rs`：`emit_uart_take_line(..., ring: Option<&UartRingSrc>)`——第 ① 步双来源；环分支新增
   `l_have_byte` 标签与 pop 五连，处理完把字节取回 ACC（供换行判定）；其它步骤（行满先交付再丢字节并计
   `rx_dropped` 饱和、容量截断、交付清空）**共用同一段代码**。
4. `spec/stdlib.md` + `json` doc：把「中断模式行缓冲类方法一律 E8002」改成「`take_line`/`rx_len` 已打通 +
   `flush`/`baud`/`take_frame` 仍 E8002」，并**如实写明两种模式的 `rx_dropped()` 口径不同**：
   轮询 + 行缓冲 = 行溢出饱和计数；`rx_interrupt` = 环覆盖最旧未读字节次数（`u16` 不饱和）；
   **中断模式再叠加 `take_line` 时行满丢弃不进 `rx_dropped()`** ✗。

### 176.3 证据（全实跑）

- `zl-cgen-8051` **166 → 167**（+`take_line_drains_rx_ring_in_interrupt_mode`）：
  - 结构：机器码**没有** `MOV A,SBUF`（`E5 99`）/`CLR RI`（`C2 98`），有环 pop 五连
    （`MOV A,head`/`CJNE A,tail`/`INC tail`/`ANL A,#1F`）+ 换行/回车判据；`$rxline` 仍 XDATA 32 B。
  - **Exec8051 真跑**：环里预填 `h i \r \n`（head=4/tail=0）⇒ 第一次 `take_line` **取到 2 字节 "hi"**、
    `flag = 1`、**`tail` 前进到 4（drain 干净）**、交付后 `rx_len = 0`；空环（head==tail）⇒ `flag = 0`、不消费。
- `mcs51_build` **87 → 88**（+`mcs51_interrupt_mode_line_buffer_builds`，24 MHz 真板级夹具 + 真源码）：
  `Uart(baud = 115_200, rx_interrupt = true)` + `take_line`/`rx_len` **真构建成功、无 E8002**，HEX 断言
  `0023H = 02`（UART1 向量）、`43 A8 90`（ES|EA）、`54 1F`（环 tail 掩码），且产物比**同配置不带行缓冲 API**
  的版本长（行缓冲槽 + 状态机）；`flush(1ms)` 在该模式**仍 E8002**（同一条诊断文案含 `flush`）。
- **反空转**：把环 drain 改成「永远当空」（删 `CJNE A,tail` 分支、直接跳 drain_end）⇒ crate 单测红
  （结构断言 `CJNE A,tail` 缺失）；恢复后绿。
- **产物不变**：轮询模式 `take_line` 的既有 5 个单测全绿（机器码逐字节不变）；UART ISR/其它 UART 夹具 SHA 不变
  （e2e 88 组全绿为证）。

### 176.4 计数归一（实跑）

```
build --workspace ✓ ｜ clippy --workspace --all-targets -- -D warnings → 0
zl-cgen-avr 164 lib + semantics 165 ｜ zl-cgen-8051 **167** ｜ avr_build 68 ｜ mcs51_build **88** ｜ xtensa 244+4 ｜ xtensa_build 42
zl-cgen 64 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
spec **23/48/116/25** ｜ check-assertions **2939/134** ｜ check-packages 145/66 ｜ check-docs ✓ ｜ gen-docsite --check EXIT=0
```

### 176.5 坑

1. **`rx_dropped()` 的口径冲突（必须如实写）**：轮询 + 行缓冲报「行溢出饱和计数」；`rx_interrupt` 报「环覆盖次数
   （`u16` 不饱和）」。两个模式叠加时**只有一个数**，行满丢弃在本模式**不可见** —— 不合并、不假装覆盖，文档点名 ✗。
2. **`take_frame`/`flush`/`baud()` 仍 E8002**：它们的前置条件/语义不同（帧接收、Duration 超时、运行期改速要重算
   等寄存器），本批不顺手放开。
3. 环 pop 的 `tail` 掩码必须 `0x1F` 且**先取字节再前进**（与 `UartRingRead` 同序）；否则 `head` 在中断里前进时
   会读到错位的字节（Exec8051 真跑覆盖了「连续 4 字节」这条）。
4. **Exec8051 无中断派发**：环用预填模拟 ISR 产物 ⇒ 真实「ISR 与 drain 并发」只有真板能验，本轮 ✗。

### 176.6 未做 ✗（不变/新增）

- 行满 32 的丢弃在本模式不进 `rx_dropped()`（需新方法或改口径，排队）；`flush`/`baud()`/`take_frame`；
  UART2~4 的行缓冲（仍只接 UART1）；真实中断时序/嵌套/并发；**真板未验证 ✗**。
- 下一步（按 §173.3）：**PWM CC1..4/触发/COM/刹车中断源**（先摘 STC8H 手册 §22.7 相关页，无出处不写）或
  **8051 UART 12T/DMA**；AVR `u64↔f32` 仍在队列。

### 176.7 docs 对账（task-240）+ 门禁（全实跑）

- **6 份 docs + `spec/stdlib.md`/`.json`**：`docs/05`（task-199 段把「中断模式行缓冲类方法一律 E8002」改成「task-239 已补 `take_line`/`rx_len`，`take_frame`/`flush`/`baud()` 仍 E8002」+ 段末加 task-239 完整段）、`docs/17`（8051 代码生成行加 task-239）、`docs/19`（UART1~4 行加 task-239 证据）、`docs/22`（§0 新增 ✅ 条目 + **T4 151 → 152**）、`docs/23`（**批次·九十六补充**）、`docs/26`（真板判据：发 `hi\r\n` ⇒ `got=2`/"hi"、`rx_len=0`、再取 Empty）、`spec/stdlib.md`（`rx_dropped` 行 + `rx_interrupt` 配置行改中断模式行缓冲口径）、`spec/stdlib.json`（`rx_dropped` doc 补两种模式口径）。备份 `/tmp/bk_docs_b96_20261114_230057/docs/`（本轮 docs 改动后的快照；上一批快照在 `/tmp/bk_docs_b95_20261114_215559/`）。
- `gen-docs-site.py` 重生成 + `--check` **EXIT=0**；`check-docs`（111 错误码）、`check-doc-status`（76 页）、`check-doc-snippets`（81 块）、`check-shared-facts`（11 条）全绿。
- 代码门禁：`build --workspace` ✓、**`clippy --workspace --all-targets -- -D warnings` → 0**（首轮被 `byte_char_slices` 拦下：`[b'h', b'i', …]` 改成 `b"hi\r\n"`，复跑 EXIT=0）、`cargo test -p zl-cgen-8051` **167**、`zl-cgen` 64、`zl-cgen-avr` 164+165、`zl-cgen-xtensa` 244+4、`zl-mir` 23、`zl-syntax` 27、`zl-spec` 4、`zl-avr-sim` 93、`zl --test mcs51_build` **88**（首轮唯一红是**旧限制断言过期**：`mcs51_uart1_rx_interrupt_named_limits` 原断言「`take_line` 在 `rx_interrupt` 模式 E8002」；改成仍点名的 `take_frame` 后绿——不是新代码 bug）、`avr_build` 68、`xtensa_build` 42、`gen-stdlib --check`、`check-assertions` **2939/134**、`check-packages` 145/66。
- **如实记录的预置红**：`tools/check-stdlib-methods.py` 仍对历史族 `PwmPair`/`PwmCapture`/`Can`/`Fake*` 报 E2001（脚本 `HANDLE` 表缺句柄，b94 之前就红）；`tools/check-capability-matrix.py`（非基线门禁、整套很久）未跑完 ⇒ 记「未跑」；**金标准①②** 未触碰（本批只改 8051 后端/spec docs）。

## 177 批次·九十七（**不需要真板**）：**8051 发送中断模式的十进制打印（`tx_interrupt = true` 下的 `write(<u8/u16/u32>)`，Lead 亲自实现）** ✅（2026-11-14 task-241）

按 §176.6/§173.3 的下一步做。**spec 方法数不变（116）**——只把 `tx_interrupt` 模式的写路径从「只接字符串/u8 常量」扩成「也接整数十进制」，真板依旧未验证 ✗。

### 177.1 设计（复用同一套算法、只换字节去向）

- 十进制打印原本只有轮询模式的 `ConsoleWriteDec`（重复减法，逐位 `emit_uart_byte_from_a` 阻塞等 TI）。
  本批给 `ConsoleWriteDec` 加 `tx: Option<UartTxQueueSrc>`：`None` = 既有阻塞写；`Some` = 发送中断模式
  **每位 ASCII 非阻塞入队**（`queue[head]=byte`、`head=(head+1)&0x1F`；满 ⇒ 丢新字节、`tx_dropped()`
  被用到时计数；`idle=1` ⇒ 立即把 `queue[tail]` 写 `SxBUF` 启动、`idle=0`）。
- 算法**一字不改**：两个 digit 函数（u16 的 `emit_dec_digit`、u32 的 `emit_dec_digit32`）只在最后输出
  ASCII 的那一点分叉：`None ⇒ emit_uart_byte_from_a`；`Some ⇒ emit_tx_enqueue_from_a`（新 helper，
  与 `emit_uart_tx_write` 的入队序列同义；字节先 `MOV R7,A` 暂存，算 `next` 用 ACC，`R7` 由
  `isr_clobber` 的 `temps: true` 覆盖（ISR 里 R6/R7 一起保存））。
- **口径对齐（行为变更，写清）**：`write(65u8)` 现在与轮询模式一致 = **十进制 `65`**；原始字节用
  `write([65u8])`。本批之前 tx 模式把 u8 常量当原始字节 —— 与轮询模式不一致，本批改齐；
  字符串字面量/单字节数组字面量行为不变。

### 177.2 代码（4 文件）

1. `ir.rs`：`UartTxQueueSrc { uart, queue, head, tail, idle, drop }` + `ConsoleWriteDec.tx`。
2. `lower.rs`：tx 模式分支改成 `match arg`——字符串 ⇒ `UartTxWrite`（既有）；`[u8常量]` ⇒ `UartTxWrite`
   单字节；**其它 u8/u16/u32 标量 ⇒ `ConsoleWriteDec { tx: Some(队列来源) }`**（含 u8 常量，按十进制）；
   数组**变量**等非整数仍 E8002。轮询路径 `tx: None`（机器码不变）。
3. `emit.rs`：`emit_console_dec(..., tx)` → 两个 digit 函数带 `tx`、输出点分叉；新 helper
   `emit_tx_enqueue_from_a`（`MOV R7,A` + 满判定 + `MOVX` 入队 + head 掩码 + idle 启动）；
   `isr_clobber` 对 `ConsoleWriteDec { tx: Some }` 记 `dptr: true`（轮询模式仍 `dptr: false`，既有产物不变）。
4. `spec/stdlib.json`（`tx_interrupt` doc）+ `spec/stdlib.md`（配置行）：写路径与十进制口径更新；`gen-stdlib --check` EXIT=0（**23/48/116/25 不变**）。

### 177.3 证据（全实跑）

- `zl-cgen-8051` **167 → 168**（+`uart_tx_interrupt_decimal_enqueues_digits`）：
  - u16 `12345`：主循环跑完 ⇒ **output = `"1"`**（空闲首字节立即启动），队列里 `"2345"`（从 tail 读），
    head 前进到 5；手工跑 **5 次** TI ISR（4 个待发字节 + 1 次空队列）抽干 ⇒ **output = `"12345"`**、`idle=1`。
  - u32 `4000000000`（10 位）：首字节 `"4"` 立即启动、其余 9 位入队；10 次 TI ISR 抽干 ⇒ **完整
    `"4000000000"`**。
  - **Exec8051 人工置 PC**（无自动派发，如实标注）：`MOV SBUF,A` 记录输出并置 TI，ISR 清 TI 后推进队列。
- `mcs51_build` **88 → 89**（+`mcs51_uart_tx_interrupt_decimal_builds`，24 MHz 真板级夹具 + 真源码）：
  `Uart(baud=115_200, tx_interrupt=true)` + `write(12345u16)`/`write(4000000000u32)`/`write([0x41u8])`
  ⇒ **真构建成功、无 E8002**，HEX 断言 `F5 99`（首字节启动写 SBUF）、`94 10`/`94 27`（u16 的 10000 减法）、
  `94 3B`（u32 的 1e9 减法）、`54 1F`（队列指针掩码）、`74 41`（原始字节 `A`）；**数组变量实参仍 E8002**
  （tx 模式只接字符串/单字节字面量/整数十进制）。
- **反空转**：删掉入队那条 `MOVX @DPTR,A` ⇒ crate 单测红（`left: [0], right: [49]`：首字节变成 0 ⇒ 说明
  队列确实由这条指令写）；恢复后绿。
- **产物不变**：轮询模式十进制打印（`tx: None`）机器码逐字节不变（既有 5 个十进制单测 + u32 打印 e2e 全绿）；
  tx 模式字符串写路径未改（既有 tx e2e 全绿）；UART ISR/其它 UART 夹具 SHA 不变（89 组 e2e 全绿为证）。

### 177.4 计数归一（实跑）

```
zl-cgen-avr 164 lib + semantics 165 ｜ zl-cgen-8051 **168** ｜ avr_build 68 ｜ mcs51_build **89** ｜ xtensa 244+4 ｜ xtensa_build 42
zl-cgen 64 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
spec **23/48/116/25** ｜ check-assertions **2941/134** ｜ check-packages 145/66
```

### 177.5 坑

1. **u8 常量的口径原本不一致**：轮询模式 `write(65u8)` 打印 `"65"`，而 tx 模式把 u8 常量发成原始字节
   `A` —— 同一语言层语义、两种后端行为不同。本批改齐为十进制，并在 docs/spec 写明「原始字节用
   `write([65u8])`」（行为变更，如实记录）。
2. **R7 暂存**：入队要先存字节（A 要算 `next=head+1`）⇒ 用 `MOV R7,A`。主代码里十进制打印不调用其它
   函数 ⇒ 不跨调用存活；若出现在 ISR 里，`ConsoleWriteDec { tx: Some }` 的 clobber 记为 `temps: true`
   （R6/R7 一起保存）。**轮询模式的 clobber 不变**（`dptr: false`），既有 ISR 产物字节不变。
3. **`idle` 要一次「空队列 ISR」才回 1**：抽干 N 个待发字节需要 N 次 TI ISR；`idle` 由「ISR 进入时
   队列已空」置 1 ⇒ 要多跑一次（Exec 测试踩到：先写 4 次断言失败，改成 5/10 次）。真机同样如此
   （末字节发完会再置一次 TI）。
4. **队列满仍然不可观测**（除 `tx_dropped()` 的 lazy 计数）——与既有 tx 写路径口径一致，文档点名 ✗。

### 177.6 未做 ✗ / 下一步

- 队列满丢弃的可观测性（除 `tx_dropped()`）、`u8/u16/u32` 之外的实参（记录/浮点/字符串变量）、
  UART2~4 的十进制 tx（本批只走 UART1 的 tx 队列；UART2~4 tx 队列本身也未做）、DMA、真实中断时序、**真板 ✗**。
- 下一步（按 §173.3）：**PWM CC1..4/触发/COM/刹车中断源**（需要先摘 STC8H 手册 §22.7 页码；**本机没有手册 PDF**
  ⇒ 该条目前缺事实来源，按「无出处不写」暂缓）→ **8051 UART 12T**（手册公式已在 docs 里有页码引用，可做）
  → AVR `u64↔f32`。

### 177.7 docs 对账（task-242）+ 门禁（全实跑）

- **5 份 docs + `spec/stdlib.md`/`.json` + `docs/17`**：`docs/05`（task-209 段把「u16/u32 十进制打印与变量/数组实参在 tx 模式 E8002 未做」改成「task-241 已补」+ 段末加 task-241 完整段）、`docs/17`（8051 代码生成行加 task-241）、`docs/19`（UART1~4 中断行加 task-241 证据）、`docs/22`（§0 新增 ✅ 条目 + **T4 152 → 153**）、`docs/23`（**批次·九十七补充**，含「口径对齐（行为变更）」）、`docs/26`（真板判据：`write(12345u16)`/`write(4000000000u32)` 的 ASCII、`write(65u8)`=十进制 65、`write([65u8])`=原始字节 `A`）、`spec/stdlib.json`（`tx_interrupt` doc）+ `spec/stdlib.md`（同）。备份 `/tmp/bk_docs_b97_20261115_003132/docs/`（本轮 docs 改动后的快照；上一批在 `/tmp/bk_docs_b96_20261114_230057/`）。
- `gen-docs-site.py` 重生成 + `--check` **EXIT=0**；`check-docs`（111 错误码）、`check-doc-status`（76 页）、`check-doc-snippets`（81 块检查+构建）、`check-shared-facts`（11 条）全绿。
- 代码门禁：`build --workspace` ✓、`cargo test -p zl-cgen-8051` **168**、`zl-cgen` 64、`zl-cgen-avr` 164+165、`zl-cgen-xtensa` 244+4、`zl-mir` 23、`zl-syntax` 27、`zl-spec` 4、`zl-avr-sim` 93、`zl --test mcs51_build` **89**、`avr_build` 68、`xtensa_build` 42、`gen-stdlib --check`（23/48/116/25）、`check-assertions` **2941/134**、`check-packages` 145/66。
- **clippy 首轮红、已修**：`too_many_arguments`（8/7）指向 `emit_uart_tx_write`——新 helper 插在 `#[allow(clippy::too_many_arguments)]` 与函数之间，把 allow「抢」给了 helper；把 allow 移回目标函数后 **`clippy --workspace --all-targets -- -D warnings` → 0**（复跑 29m32s）。
- **如实记录的预置红**：`tools/check-stdlib-methods.py` 仍对历史族 `PwmPair`/`PwmCapture`/`Can`/`Fake*` 报 E2001（脚本 `HANDLE` 表缺句柄，b94 之前就红；本批未新增失败项）；`tools/check-capability-matrix.py`（非基线门禁、整套很久）未跑完 ⇒ 记「未跑」；**金标准①②** 未触碰（本批只改 8051 后端/spec docs）。

## 178 批次·九十八（**不需要真板**）：**8051 UART1 12T 波特率模式（`Uart(baud_12t = true)`，Lead 亲自实现）** ✅（2026-11-14 task-243）

按 §177.6 的下一步做。**spec 方法数不变（116）**，新增 1 个配置（48 → 49）；真板依旧未验证 ✗。

### 178.1 事实（手册逐行核对）

- §16.3.6「串口1 模式1 波特率计算公式」表：
  - 定时器1 模式2 / **1T**：`重装值 = 256 − 2^SMOD×SYSclk/(32×波特率)`（既有实现，未改）；
  - 定时器1 模式2 / **12T**：`重装值 = 256 − 2^SMOD×SYSclk/(12×32×波特率)` ⇒ SMOD=1 时 `div = round(SYSclk/(192×波特率))`。
  - 印刷 **p.555**（本机 22 MB 副本 PDF 第 577 页，见 §178.5 取证说明）。
- AUXR 位表 §10.2.4（印刷 **p.836**）：`AUXR 8EH = T0x12 T1x12 UART_M0x6 T2R T2_C/T T2x12 EXTRAM S1ST2` ⇒ **T1x12 = B6**、S1ST2 = B0。
- 本批**只做 UART1**（Timer1 模式 2 的 12T 行）；UART2/3/4 的 12T（Timer2/T3/T4 行）排队未做 ✗。

### 178.2 代码（4 文件 + spec）

1. `spec/stdlib.json`：`Uart` config 新增 **`baud_12t: bool`（默认 false）** ⇒ **23/49/116/25**；doc 带公式/页码/只做 UART1 的边界。`spec/stdlib.md` 配置表加一行（1T 缺省旧产物不变、12T 只 UART1、其它实例 E8002）。
2. `crates/zl-mir/src/lib.rs`：读 `baud_12t`；true 时在 `main` 开头注入内部标记 **`uart_12t（12T 波特率模式）`**（用户语法写不出；缺省/false 不注入 ⇒ 旧产物逐字节不变）；C/AVR/Xtensa 按未知方法 E8002。
3. `crates/zl-cgen-8051/src/{ir,lower,emit}.rs`：
   - `Program` 加 `uart1_12t: bool`（缺省 false；所有测试/示例构造点批量补字段）；
   - lower 预扫描 `uart_12t` 标记：**只允许 UART1**（`uart_number(pin)==Some(1)`），其它实例 ⇒ E8002「本批 12T 只做 UART1」；标记不进 IR；
   - emit：`emit_uart1_init(baud, twelve_bit)`——12T 时 `ANL AUXR,#0BEH`（**一条清 T1x12=B6 与 S1ST2=B0**）而不是 1T 的 `ANL #0FEH`+`ORL #40H`；`div = (SYSclk + baud×96)/(baud×192)`、`actual = SYSclk/(192×div)`；范围 1..=255、误差 >2% ⇒ E8002（**与 1T 同口径：四舍五入 + 2% 容差**，不写"必须整除"）；notes 文案区分 1T/12T。
4. C 后端无新代码（内部标记走既有未知方法 E8002 路径），但加单测点名 `uart_12t`。

### 178.3 证据（全实跑）

- `zl-cgen-8051` **168 → 169**（`uart1_12t_uses_12t_reload_and_clears_t1x12`）：
  24 MHz / 62 500 Bd ⇒ 12T：`53 8E BE`（清 T1x12/S1ST2）+ `75 8D FE`/`75 8B FE`（TH1=TL1=FEH，div=2、误差 0），**且无** `43 8E 40`；1T 对照：`43 8E 40` + `75 8D E8`（div=24）；1 MBd ⇒ div=0 ⇒ 报错含 `/ (192 × …)` 与「8 位重装」。
- `mcs51_build` **89 → 90**（`mcs51_uart1_12t_builds`，24 MHz 真板级夹具 + 真源码）：
  `Uart(baud = 62_500, baud_12t = true) on chip.p3_1` 真构建成功、无 E8002，HEX 断言 `53 8E BE`/`75 8D FE`/`75 8B FE`、无 `43 8E 40`；1T 对照有 `43 8E 40`/`75 8D E8`；**UART2 上 `Uart(baud = 62_500, baud_12t = true) on chip.p1_1` ⇒ E8002 点名「只做 UART1」**。
- `zl-cgen` **64 → 65**（`uart_baud_12t_marker_is_named_on_c_backend`）：C 后端对内部标记 `uart_12t` 声明级 E8002（不留 undefined symbol、也不静默忽略）。
- **反空转**：12T 分支「忘了清 T1x12」（把 `ANL #0BEH` 改回 `ANL #0FEH`）⇒ crate 单测红（AUXR 断言）；恢复后绿。
- **产物不变**：缺省/false 不注入标记、初始化序列与重装完全同旧（既有 UART/print/tx/rx/行缓冲夹具全绿为证）。

### 178.4 计数归一（实跑）

```
zl-cgen-avr 164 lib + semantics 165 ｜ zl-cgen-8051 **169** ｜ avr_build 68 ｜ mcs51_build **90** ｜ xtensa 244+4 ｜ xtensa_build 42
zl-cgen **65** ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
spec **23/49/116/25** ｜ check-assertions **2943/134** ｜ check-packages 145/66
```

### 178.5 坑 / 取证说明

1. **22 MB 副本 vs 72 MB 全本**：本机 `/Users/zhouqiyu/Downloads/STC8H-cn.pdf` 是 **22,566,425 B / SHA-256 `23c2b357…`** 的副本，**不是** repo `packages/probe/zhul/stc-isp/SOURCE` 里 72 MB 全本的期望哈希（`c7ac6c42…`）。本批只引用它 §16.3.6 **p.555** 的**表格行**，且该行与既有 1T 公式（同表同页、b94 起就在用）逐字一致；**未改 SOURCE**（是否把这份 22 MB 副本登记进 SOURCE 由后续决定）。
2. **12T 与 1T 的误差口径必须一致**：既有 1T 实现是「round + 2% 容差」，不是"必须整除"；12T 照同一口径实现，spec 文案也改成「四舍五入、误差 >2% ⇒ E8002」，避免文档比实现更严。
3. **"只做 UART1" 是显式边界**：MIR 对所有 `Uart(baud_12t=true)` 都注入标记，8051 预扫描按引脚实例号判定；UART2/3/4 的 12T 行（Timer2/T3/T4）没做就不静默套用 UART1 的 `/192` 公式。
4. **clippy 坑（本批踩到）**：`Emit` 里加的 `uart1_12t` 字段若只初始化不读取 ⇒ `dead_code` 警告（`-D warnings` 会红）；改为调用点直接读 `program.uart1_12t`、删掉该字段。

### 178.6 未做 ✗ / 下一步

- UART2/3/4 的 12T（Timer2/T3/T4 行）、UART1 模式 0/模式 2 的 12T、多实例、真实位误差/真板 ✗。
- 下一步（按 §173.3）：**PWM CC1..4/触发/COM/刹车中断源**——**手册缺页问题已解**（本机有 22 MB 副本，可抽 §22.7 页）；但该条的前置是**多通道 PWM 输出**（后端目前只有 PWMA 通道 1 + PWMA 通道 1 互补对；CC2..4 没有触发源）⇒ 先评估「多通道 PWM」是否作为独立批次，或先做 **AVR `u64↔f32`**。

### 178.7 docs 对账（task-244）+ 门禁（全实跑）

- **6 份 docs + `spec/stdlib.md`/`.json`**：`docs/05`（UART 大段末加 task-243 完整段；把「12T 未用并点名」限定为 **UART3/4 专用 Timer3/T4** 的 12T）、`docs/17`（8051 代码生成行加 task-243）、`docs/19`（UART 行加 task-243 证据）、`docs/22`（§0 新增 ✅ 条目 + **T4 153 → 154**）、`docs/23`（**批次·九十八补充**，含 22 MB 副本取证说明）、`docs/26`（真板判据：62 500 Bd/12T `TH1=TL1=FEH`、`AUXR.T1x12=0`；1T 对照 E8H/T1x12=1；UART2 上配 ⇒ E8002）、`spec/stdlib.md`（配置表加 `baud_12t` 行）、`spec/stdlib.json`（同 + doc）。备份 `/tmp/bk_docs_b98_20261115_191400/docs/`（本轮 docs 改动后的快照；上一批在 `/tmp/bk_docs_b97_20261115_003132/`）。
- `gen-docs-site.py` 重生成 + `--check` **EXIT=0**；`check-docs`（111 错误码）、`check-doc-status`（76 页）、`check-doc-snippets`（81 块检查+构建）、`check-shared-facts`（11 条）全绿。
- 代码门禁：`build --workspace` ✓、**`clippy --workspace --all-targets -- -D warnings` → 0**、`cargo test -p zl-cgen-8051` **169**、`zl-mir` 23、`zl-cgen` **65**、`zl-cgen-avr` 164+165、`zl-cgen-xtensa` 244+4、`zl-syntax` 27、`zl-spec` 4、`zl-avr-sim` 93、`zl --test mcs51_build` **90**、`avr_build` 68、`xtensa_build` 42、`gen-stdlib --check`（**23/49/116/25**）、`check-assertions` **2943/134**、`check-packages` 145/66。
- **如实记录的预置红**：`tools/check-stdlib-methods.py` 仍对历史族 `PwmPair`/`PwmCapture`/`Can`/`Fake*` 报 E2001（脚本 `HANDLE` 表缺句柄，b94 之前就红；本批未新增失败项）；`tools/check-capability-matrix.py`（非基线门禁、整套很久）未跑完 ⇒ 记「未跑」；**金标准①②** 未触碰（本批只改 8051 后端/MIR/spec docs）。
- **取证说明（重复强调）**：12T 公式用的是本机 **22 MB 副本** `/Users/zhouqiyu/Downloads/STC8H-cn.pdf`（22,566,425 B / SHA-256 `23c2b357…`），与 repo `SOURCE` 的 72 MB 全本期望哈希（`c7ac6c42…`）不同；只引用 §16.3.6 **p.555** 表格行（与既有 1T 公式同表同页），**未修改 SOURCE**。

## 179 批次·九十九（**不需要真板**）：**8051 UART2/3/4 的 12T 波特率（`baud_12t` 扩到 UART1~4，Lead 亲自实现）** ✅（2026-11-14 task-245）

按 §178.6 的下一步做：把上一批「12T 只做 UART1」的边界扩到 UART2/3/4。**spec 无新增**（复用 `baud_12t`，仍 23/49/116/25）；真板依旧未验证 ✗。

### 179.1 事实（手册表格逐行核对）

- UART2/3/4 的波特率定时器 12T 行（Timer2/T3/T4 都是 16 位自动重装）：
  `重装值 = 65536 − SYSclk/(12×4×波特率)`、`波特率 = SYSclk/(12×4×(65536−重装值))`
  —— §16.4.3 **p.560**（UART2）、§16.5.3 **p.563**（UART3，Timer2/Timer3 两行都有）、§16.6.3 **p.566**（UART4，Timer2/Timer4 两行）。
- 速度位：`AUXR.T2x12 = B2`（§14.2 p.453，0=12T/1=1T）；`T4T3M = D1H` 的 `T3x12=B1`、`T4x12=B5`（§14.2 p.453 位表 + §14.5.1 **p.465**「0：12T 模式，1：1T 模式」原文）。
- 官方范例顺序（§16.8.6 p.587-590 UART3 专用 T3 `T4T3M=0AH`；§16.8.8 p.595-598 UART4 专用 T4 `T4T3M=0A0H`）⇒ 1T 时置 x12，12T 时清 x12。

### 179.2 代码（4 文件，spec 零改动）

1. `ir.rs`：`Uart2Init` / `Uart34Init` 各加 **`twelve_bit: bool`** 字段（12T 时 Timer2 清 `AUXR.T2x12`、专用 T3/T4 清 `T4T3M.x12`）。
2. `lower.rs`：
   - 预扫描 `uart_12t` 标记：**按引脚解析到 UART1~4 实例号**收集（不再只允许 UART1；引脚不是 UART 脚组 ⇒ E8002）；
   - `prepare_uart_instances`：每实例 `twelve = self.uart_12t.contains(&uart)`；重装值走新签名 `uart_shared_reload(uart, handle, baud, twelve)`（12T ⇒ 分母 `12×4×baud`，**要求整除**，与既有 UART2/3/4 1T 口径一致）；
   - **共享 Timer2 一致性升级为三元组** `(reload, first, twelve)`：波特率**或** 1T/12T 任一不同 ⇒ E8002（文案点明「必须同波特率且同速」）；
   - 语句构造带上 `twelve_bit`。
3. `emit.rs`：`emit_uart2_init(..., twelve_bit)`、`emit_uart34_init(..., twelve_bit)`——12T ⇒ `ANL AUXR,#0FBH`（清 T2x12）/`ANL T4T3M,#0FDH`（清 T3x12）/`ANL T4T3M,#0DFH`（清 T4x12）；1T 保持原 `ORL` 序列**逐字节不变**。
4. 测试构造点批量补 `twelve_bit: false`（5 处）；C 后端无新代码（内部标记仍走未知方法 E8002）。

### 179.3 证据（全实跑）

- `zl-cgen-8051` **169 → 170**（`uart23_12t_uses_12t_timer_bits`）：
  24 MHz / 62 500 Bd ⇒ 12T counts = SYSclk/(48×baud) = 8 ⇒ reload = `FFF8H`、1T counts = 96 ⇒ `FFA0H`。
  断言：UART2 12T `53 8E FB`（清 T2x12）+`75 D6 FF`/`75 D7 F8`、**无** `43 8E 04`；1T 对照 `43 8E 04`+`75 D7 A0`；
  UART3 专用 12T `53 D1 FD`（清 T3x12）+`75 D4 FF`/`75 D5 F8`、无 `43 D1 02`；UART4 专用 12T `53 D1 DF`（清 T4x12）+`75 D2 FF`/`75 D3 F8`；
  **Exec8051 真跑** Timer2 12T ⇒ `AUXR.T2x12=0`、`T2H:L=FFF8H`。
- `mcs51_build` **90 → 91**（`mcs51_uart23_12t_builds`，24 MHz 真板级夹具 + 真源码）：UART2/UART3 专用/UART4 专用三组 12T HEX 同上真构建成功、无 E8002；
  **共享 Timer2 的 UART2（1T）+ UART3（12T）⇒ E8002「必须同波特率且同速」**。
- 既有 `mcs51_uart1_12t_builds` 的负例按新边界改写：UART2 12T 不再点名，改成「12T 不可整除（UART2 115 200 ⇒ `24 MHz/(48×115200)` 不是整数）⇒ E8002 含 `12×4×baud`」。
- **反空转**：Timer2 12T 分支「忘了清 T2x12」（`ANL #0FBH` 改成 `ORL #04H`）⇒ crate 单测红；恢复后绿。
- **产物不变**：缺省/false 完全不变（1T 的 `ORL` 序列逐字节同旧；既有 UART2/UART3/4 夹具全绿为证）。

### 179.4 计数归一（实跑）

```
zl-cgen-avr 164 lib + semantics 165 ｜ zl-cgen-8051 **170** ｜ avr_build 68 ｜ mcs51_build **91** ｜ xtensa 244+4 ｜ xtensa_build 42
zl-cgen **65** ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
spec **23/49/116/25** ｜ check-assertions **2945/134** ｜ check-packages 145/66
```

### 179.5 坑

1. **共享 Timer2 的「同速」是新约束**：UART2/3/4 若一个 1T 一个 12T，同一个 Timer2 不可能同时两种速度 ⇒ 必须点名（本批把 `(reload, first)` 升级成 `(reload, first, twelve)`）。
2. **两套重装口径不同，不能混**：UART1（Timer1 模式 2）沿用 1T 的「四舍五入 + 2% 容差」；UART2/3/4（Timer2/T3/T4，16 位）沿用既有「**必须整除**」。文档分别写清，避免把两套口径套错。
3. **T4T3M 的位必须按表清**：`ANL T4T3M,#0FDH` 只清 T3x12（B1），`#0DFH` 只清 T4x12（B5）；连同 T3R/T4R（B3/B7）与 T3_C/T/T4_C/T（B2/B6）的既有清位一起，不能顺手把运行位清掉。
4. 源码位序证据：`T4T3M = D1H` 位表在 §14.2 p.453 与 §14.5.1 p.465 两处，后者带「0=12T / 1=1T」原文。

### 179.6 未做 ✗ / 下一步

- UART1 模式 0/模式 2 的 12T、真实位误差/真板 ✗；UART3/4 专用定时器 12T 的**官方范例只覆盖 1T**（12T 行来自同一张表、按公式实现，真板未验证）。
- 下一步：**AVR `u64↔f32` 转换**（纯实现，semantics 可与 host 对拍）；或 **多通道 PWM**（PWM CC1..4/触发/COM/刹车中断源的前置，手册页现已可抽）。

### 179.7 docs 对账（task-246）+ 门禁（全实跑）

- **8 处 docs + `spec/stdlib.md`/`.json`**：`docs/05`（task-243 段把「只允许 UART1」改成「按实例放行 UART1~4」+ 段末加 task-245 完整段；负例改成「12T 不可整除」）、`docs/17`（8051 代码生成行 12T 条目扩到 UART1~4）、`docs/19`（UART 行同上）、`docs/22`（task-243 bullet/T4 154 更新为 UART1~4 + 新增 task-245 bullet 与 **T4 155**）、`docs/23`（b98 补丁段落更新 + **批次·九十九补充**）、`docs/26`（判据改成 UART2/3/4 12T 的 `FFF8H`/`T2x12=0`/`T4T3M.x12=0` + 共享 Timer2 混速应失败）、`spec/stdlib.md`（`baud_12t` 行扩到 UART1~4 + 共享 Timer2 同速约束）、`spec/stdlib.json`（同 doc）。备份 `/tmp/bk_docs_b99_20261115_222639/docs/`（本轮 docs 改动后的快照；上一批 `/tmp/bk_docs_b98_20261115_191400/`）。
- `gen-docs-site.py` 重生成 + `--check` **EXIT=0**；`check-docs`（111 错误码）、`check-doc-status`（76 页）、`check-doc-snippets`（81 块检查+构建）、`check-shared-facts`（11 条）全绿。
- 代码门禁：`build --workspace` ✓、**`clippy --workspace --all-targets -- -D warnings` → 0**、`cargo test -p zl-cgen-8051` **170**、`zl-mir` 23、`zl-cgen` 65、`zl-cgen-avr` 164+165、`zl-cgen-xtensa` 244+4、`zl-syntax` 27、`zl-spec` 4、`zl-avr-sim` 93、`zl --test mcs51_build` **91**、`avr_build` 68、`xtensa_build` 42、`gen-stdlib --check`（**23/49/116/25** 不变）、`check-assertions` **2945/134**、`check-packages` 145/66。
- **clippy 首轮红、已修**：`too_many_arguments`（8/7）指向 `emit_uart34_init`（新增 `twelve_bit` 后变 8 参）⇒ 加 `#[allow(clippy::too_many_arguments)]`（与既有 `emit_dec_digit32` 等同一手法）；复跑 18m38s、EXIT=0。
- **如实记录的预置红**：`check-stdlib-methods.py` 历史族 E2001（b94 前就红，本批未新增失败项）；`check-capability-matrix.py` 未跑完（非基线门禁）；**金标准①②** 未触碰（本批只改 8051 后端/spec docs）。
- **取证说明**：12T 表格行来自本机 **22 MB 副本**（`/Users/zhouqiyu/Downloads/STC8H-cn.pdf`，22,566,425 B / SHA-256 `23c2b357…`，与 repo SOURCE 的 72 MB 全本 `c7ac6c42…` **不同**）；UART2/3/4 的三张表（§16.4.3 p.560 / §16.5.3 p.563 / §16.6.3 p.566）与位表（§14.2 p.453 / §14.5.1 p.465）逐行核对；**未改 SOURCE**。

## 180 批次·一百（**不需要真板**）：**AVR `u32 → f32` 运行时转换（RNE，Lead 亲自实现）** ✅（2026-11-14 task-247）

按 §179.6 的下一步做（AVR 数值完整性的第一块）。**spec 无变更**（23/49/116/25）；真板依旧未验证 ✗。

### 180.1 语义与算法

- **语义 = host Rust 的 `u32 as f32`（IEEE-754 round-to-nearest, ties-to-even）**——这是语言层 `as` 的定义，AVR 后端必须逐位一致。
- AVR **没有 FPU、也没有变量移位指令** ⇒ 在 `f32_soft.rs` 里合成 IR 级助手 `__zl_u32_to_f32(a: u32) -> u32`（返回 f32 位模式；保留名 `__zl_*`，源码同名 ⇒ E8002）：
  1. `a == 0` ⇒ `+0.0`（位模式 0）；
  2. `while res >= 2 { res >>= 1; p += 1 }` 求 **msb 下标 p**；
  3. `p <= 23` ⇒ 尾数 = `a << (23−p)`（精确、无舍入）；
     `p > 23` ⇒ 尾数 = `a >> (p−23)`，被移出位按 RNE：`round` = 最后移出位、`sticky` = 更低位或；
     `round && (sticky || 尾数奇)` ⇒ 尾数 +1；进位到 bit24 ⇒ 再右移一位、`p += 1`；
  4. `E = p + 127`，位模式 = `(E << 23) | (尾数 & 0x7F_FFFF)`。
- codegen：`Expr::Cast(U32, F32)` ⇒ 常量先折叠成位模式（`fold_u32` + `load_imm`），非常量求值到 ACC 后按 u32 ABI 搬到 `[r24,r25,r22,r23]` 调助手、返回值再归一化回求值器 ACC（与既有 f32 加/减/乘/除助手同口径）。
- 助手按需合成（`needed_helpers` 检查 `Cast(_, F32) && a.ty()==U32`）⇒ **不用该转换的程序产物逐字节不变**。

### 180.2 代码（3 文件）

1. `crates/zl-cgen-avr/src/f32_soft.rs`：`u32_to_f32_body()`（IR 级算法，只用 u32 `+`/`>>1`/`+x`/比较/while）、`helper_u32_to_f32()`、`LOCALS` 追加 `p/r/round/sticky/bit`、`Need.u32_to_f32` 检测 + 注入。
2. `crates/zl-cgen-avr/src/lib.rs`：`Expr::Cast` 的 U32→F32 分支 + `emit_u32_to_f32`（常量折叠 / 助手调用 + ABI 搬移）、`fold_u32` 自由函数；文件头「未做」清单更新为 **u64↔f32 转换**（u32↔f32 已做）。
3. 测试：`crates/zl-cgen-avr/tests/semantics.rs` + `crates/zl/tests/avr_build.rs`。

### 180.3 证据（全实跑）

- semantics **165 → 166**（`semantics_u32_to_f32_matches_host`）：`zl-avr-sim` 真跑 **20 组**值、与 host `as f32` **逐位相同**：
  `0/1/2/3`、`2^23`、`2^23+1/2`、`2^24−1`、`2^24`、`2^24+1`（ties-even 向下 ⇒ `0x4B800000`）、`2^24+3`（ties-even 向上）、`2^24+5`、
  `2^25+3`（**sticky 向上、无 tie**）、`2^31−1`、`2^31`、`2^32−1 ⇒ 2^32`（`0x4F800000`）、`123456789`、`0x12345678`。
- `avr_build` **68 → 69**（`avr_u32_to_f32_runtime_builds`）：① 变量 `state.b = (state.a as f32)` 真构建成功、无 E8002（运行时走助手）；
  ② 常量 `4_000_000_000u32 as f32` 真构建（常量折叠路径）；③ **`u64 as f32` 仍 E8002 点名**（边界如实保留）。
- **反空转**：去掉 RNE 的 `sticky` 项（只看尾数奇偶）⇒ semantics 红：`0x02000003 → got 0x4C000000 vs host 0x4C000001`；恢复后全绿。
- **产物不变**：不用 `u32 as f32` 的程序不追加助手；既有 f32 add/sub/mul/div 助手与所有 AVR 夹具字节不变（166 semantics + 69 e2e 全绿为证）。

### 180.4 计数归一（实跑）

```
zl-cgen-avr **164 lib** + semantics **166** ｜ zl-cgen-8051 170 ｜ avr_build **69** ｜ mcs51_build 91 ｜ xtensa 244+4 ｜ xtensa_build 42
zl-cgen 65 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
spec **23/49/116/25** ｜ check-assertions **2950/134** ｜ check-packages 145/66
```

### 180.5 坑

1. **RNE 的三要素缺一不可**：`round` 位、`sticky`（更低位或）、`尾数最低位`——只做「round 就 +1」会把 `2^25+3` 舍成向下（反空转就是拿这条红的）。
2. **进位到 bit24 必须再归一化**：`0xFFFFFFFF` 舍入后尾数进到 `2^24` ⇒ 右移一位、`p += 1`（否则指数少 1、结果差 2 倍）。测试里 `2^32−1 ⇒ 2^32` 正是守这条。
3. **ABI 与求值器 ACC 不是一回事**：u32 值形参在 `[r24,r25,r22,r23]`，而求值器用 `r24,r25,r26,r27` ⇒ 调助手前要把 `r26/r27` 搬到 `r22/r23`、返回后再搬回（task-208 同类真 bug 的预防；本批照 `emit_f32_helper_call` 既有口径）。
4. **不需要改 zl-avr-sim**：助手是普通 AVR 机器码，sim 只当通用 CPU 跑（与 f32 四则同一证据口径）。

### 180.6 未做 ✗ / 下一步

- **`u64 ↔ f32` 转换**（仍需做：u64→f32 要 64 位归一化 + RNE；f32→u64 要越界处理；两者无 host 以外的参考实现，可用 host 对拍）、`f32→i32`（需先引入 i32 类型）、f32→u8/u16、性能优化、**真板 ✗**。
- 下一步：**`u64 → f32` / `f32 → u64`**（本轮已把它单独留成一条明确边界，语义同 Rust `as`：u64→f32 RNE、f32→u64 饱和截断/NaN⇒0），或 **多通道 PWM**（PWM CC1..4/触发/COM/刹车中断源的前置）。

### 180.7 docs 对账（task-248）+ 门禁（全实跑）

- **6 处 docs + 1 处源码边界注释**：`docs/05`（把「AVR u64 除 u64↔f32 转换外全部支持」改成「u32↔f32 已由 task-247 落地」+ 追加 task-247 完整段）、`docs/17`（AVR 代码生成行加 task-247）、`docs/19`（AVR f32 行加 task-247 证据与边界）、`docs/22`（§0 新增 ✅ 条目 + **T4 155 → 156**）、`docs/23`（**批次·一百补充**）、`docs/26`（真板判据：`(1u32 as f32)`=`0x3F800000`、`0x01000001`=`0x4B800000`（ties-even 向下）、`0xFFFFFFFF`=`0x4F800000`）+ `crates/zl-cgen-avr/src/lib.rs` 文件头「未做」清单改成 **u64↔f32 转换**。备份 `/tmp/bk_docs_b100_20261115_232755/docs/`（本轮 docs 改动后的快照；上一批 `/tmp/bk_docs_b99_20261115_222639/`）。
- `gen-docs-site.py` 重生成 + `--check` **EXIT=0**；`check-docs`（111 错误码）、`check-doc-status`（76 页）、`check-doc-snippets`（81 块检查+构建）、`check-shared-facts`（11 条）全绿。
- 代码门禁：`build --workspace` ✓、**`clippy --workspace --all-targets -- -D warnings` → 0**、`cargo test -p zl-cgen-avr` **164 lib + 166 semantics**、`zl-cgen-8051` 170、`zl-mir` 23、`zl-cgen` 65、`zl-cgen-xtensa` 244+4、`zl-syntax` 27、`zl-spec` 4、`zl-avr-sim` 93、`zl --test avr_build` **69**、`mcs51_build` 91、`xtensa_build` 42、`gen-stdlib --check`（**23/49/116/25** 不变）、`check-assertions` **2950/134**、`check-packages` 145/66。
- **clippy 首轮红、已修**：`clippy::vec_init_then_push`（`let mut right = Vec::new(); right.push(...)`）⇒ 改成一个 `vec![…]` 字面量；复跑 14m16s、EXIT=0。
- **如实记录的预置红**：`check-stdlib-methods.py` 历史族 E2001（b94 前就红，本批未新增失败项）；`check-capability-matrix.py` 未跑完（非基线门禁）；**金标准①②** 未触碰（本批只改 AVR 后端源码/测试/docs）。
- **证据边界（重复强调）**：`zl-avr-sim` 是解释器模型，本批证明的是「生成的指令序列在 sim 按手册语义执行时与 host `as f32` 逐位相同」；**真板未验证 ✗**；`u64↔f32` 仍是明文未做（e2e 有 `u64 as f32` 仍 E8002 的边界断言）。

## 181 批次·一百零一（**不需要真板**）：**AVR `u64 → f32` 运行时转换（RNE，Lead 亲自实现）** ✅（2026-11-14 task-249）

接 §180 的边界继续补 AVR 数值完整性。**spec 无变更**（23/49/116/25）；真板依旧未验证 ✗；本批只做 **u64→f32** 方向，`f32→u64` 仍是明文边界。

### 181.1 算法（复用 u32 助手 + 64 位左移归一）

- `__zl_u64_to_f32(lo: u32, hi: u32) -> u32`（返回 f32 位模式；保留名 `__zl_*`，源码同名 ⇒ E8002）：
  1. `hi == 0` ⇒ 直接调 **`__zl_u32_to_f32(lo)`**（task-247 的助手，含 `+0.0`）；
  2. `while hi < 0x8000_0000 { (hi:lo) <<= 1; s += 1 }`——**64 位左移 1 位 = 低半 bit31 进高半 bit0**（先 `carry = lo>>31`、再 `hi = (hi<<1)|carry`、`lo <<= 1`；最多 31 次）；`q = 63−s`；
  3. 归一后尾数 = `hi >> 8`（24 位、bit23=1）、**round** = `(hi>>7)&1`、**sticky** = `((hi & 0x7F) | lo) != 0`；
  4. RNE：`round && (sticky || 尾数奇)` ⇒ 尾数 +1；进位到 bit24 ⇒ 右移一位、`q += 1`；
  5. `E = q + 127`、位模式 = `(E << 23) | (尾数 & 0x7F_FFFF)`。
- **零搬移调用**：u64 求值结果本来就在 u64 ABI 组 `[r24,r25,r22,r23] = lo`、`[r20,r21,r18,r19] = hi`，**正好是助手两个 u32 形参的寄存器槽** ⇒ `CALL` 前不需要任何搬移；返回 u32 位模式在 A 组，再归一化回求值器 ACC（`r22/r23 → r26/r27`）。
- codegen：`Expr::Cast(U64, F32)` 常量折叠（`fold_u64` + `load_imm`）、非常量走助手；助手按需合成（`needed_helpers` 检测 `Cast(_, F32) && a.ty()==U64`，并**连带注入 u32 助手**因为 `hi==0` 分支要调它）。

### 181.2 证据（全实跑）

- semantics **166 → 167**（`semantics_u64_to_f32_matches_host`）：`zl-avr-sim` 真跑 **19 组**、与 host `as f32` **逐位相同**：
  `0/1/3`、`u32::MAX`、`2^32`、`2^32+1`（间距 512 ⇒ 向下）、`2^32+512`（精确）、`2^40`、`2^53`、`2^53+1`（tie ⇒ 偶 ⇒ 向下）、
  `2^53+3`（tie ⇒ 向上）、sticky 两组、**`0x0000_0100_0001_0001`**（round=1 且 sticky=1 ⇒ 必须向上）、`2^63−1`、`2^63`、`0xFFFF_FFFF_0000_0000`、
  **`u64::MAX ⇒ 2^64`**（RNE 进位）、`123456789012345678`。
- `avr_build` **69**（扩展 `avr_u32_to_f32_runtime_builds`）：新增 ③ `state.b = (state.v as f32)`（`v: u64`）真构建成功、无 E8002；
  ④ **`f32 as u64` 仍 E8002 点名**（本批方向边界如实保留）。
- **反空转**：u64 助手的 RNE 去掉 `sticky` 项 ⇒ semantics 红：`0x0000010000010001 → got 0x53800000 vs host 0x53800001`；恢复后绿。
- **产物不变**：不用 `u64 as f32` 的程序不追加助手；既有 f32/u32 助手与全部 AVR 夹具字节不变。

### 181.3 计数归一（实跑）

```
zl-cgen-avr 164 lib + semantics **167** ｜ zl-cgen-8051 170 ｜ avr_build 69 ｜ mcs51_build 91 ｜ xtensa 244+4 ｜ xtensa_build 42
zl-cgen 65 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
spec **23/49/116/25** ｜ check-assertions **2953/134** ｜ check-packages 145/66
```

### 181.4 坑

1. **64 位左移的进位源必须是低半**：第一版写成 `carry = hi>>31; hi = (hi<<1)|carry`（其实是 32 位循环移位）⇒ `2^32+512` 被舍成 `0x4F800000`（少 1 ULP）；正确是 `carry = lo>>31`。这是本轮唯一的实现 bug，靠 host 逐位对拍抓到。
2. **AVR 后端的 u32 `>>` 只做常量 `>>1`**（`>> 7/8/31` 直接 E8002）⇒ 助手里的常数右移要展开成 n 次 `>>1`（`shr_n` 用 Rust 侧循环展开，不是 IR 常量移位）。
3. **sticky 用例要构造得“恰好可观测”**：`round=0` 时 sticky 项不参与判断 ⇒ 变异不红；必须选 `round=1 且 sticky=1` 的值（`0x0000_0100_0001_0001`）才能锚住 RNE 的 sticky。
4. **`f32→u64` 的语义与 `u64→f32` 不同**（Rust `as`：NaN⇒0、负数⇒0、≥2^64⇒u64::MAX、否则向零截断）——本批没做，文档与 e2e 都把它当**独立边界**，不混为一谈。

### 181.5 未做 ✗ / 下一步

- **`f32 → u64`**（饱和截断/NaN⇒0 口径）、`f32→i32`（需先引入 i32 类型）、f32→u8/u16、性能优化、**真板 ✗**。
- 下一步：**`f32 → u64`**（按 Rust `as` 语义：NaN⇒0、负⇒0、≥2^64⇒u64::MAX、否则向零截断；可用 host 逐位/逐值对拍），或 **多通道 PWM**。

### 181.6 docs 对账（task-250）+ 门禁（全实跑）

- **6 处 docs + 1 处源码边界注释**：`docs/05`（AVR 段把「除 u64↔f32 转换外全部支持」改成「除 **f32→u64** 外全部支持」+ 追加 task-249 完整段）、`docs/17`（AVR 代码生成行合并 task-247/249）、`docs/19`（AVR f32 行加 task-249）、`docs/22`（§0 新增 ✅ 条目 + **T4 156 → 157**）、`docs/23`（**批次·一百零一补充**）、`docs/26`（真板判据：`1`/`2^53+1`/`u64::MAX` ⇒ `0x3F800000`/`0x5A000000`/`0x5F800000`；`f32 as u64` 仍 E8002）+ `crates/zl-cgen-avr/src/lib.rs` 文件头「未做」清单改为 **f32→u64**。备份 `/tmp/bk_docs_b101_20261116_005319/docs/`（上一批 `/tmp/bk_docs_b100_20261115_232755/`）。
- `gen-docs-site.py` 重生成 + `--check` **EXIT=0**；`check-docs`（111 错误码）、`check-doc-status`（76 页）、`check-doc-snippets`（81 块检查+构建）、`check-shared-facts`（11 条）全绿。
- **顺带修**：docs/22 新增表格行里 `((hi&0x7F)|lo)` 的 `|` 会撕裂 Markdown 表格（`check-docs` 报「表格列数 3 ≠ 表头 2」）⇒ 改成 `or` 表述。
- 代码门禁：`build --workspace` ✓、**`clippy --workspace --all-targets -- -D warnings` → 0**（本批一次通过）、`cargo test -p zl-cgen-avr` **164 lib + 167 semantics**、`zl-cgen-8051` 170、`zl-mir` 23、`zl-cgen` 65、`zl-cgen-xtensa` 244+4、`zl-syntax` 27、`zl-spec` 4、`zl-avr-sim` 93、`zl --test avr_build` **69**、`mcs51_build` 91、`xtensa_build` 42、`gen-stdlib --check`（**23/49/116/25** 不变）、`check-assertions` **2953/134**、`check-packages` 145/66。
- **如实记录的预置红**：`check-stdlib-methods.py` 历史族 E2001（b94 前就红，本批未新增失败项）；`check-capability-matrix.py` 未跑完（非基线门禁）；**金标准①②** 未触碰。
- **证据边界**：`zl-avr-sim` 是解释器模型 ⇒ 本批证明「机器码在 sim 按手册语义执行时与 host `u64 as f32` 逐位相同」；**真板未验证 ✗**；`f32→u64` 仍是明文未做（e2e 有 `f32 as u64` 仍 E8002 的边界断言）。

## 182 批次·一百零二（**不需要真板**）：**AVR `u8/u16/u32 → u64` 零扩展（Lead 亲自实现）** ✅（2026-11-14 task-252）

上一批把「整数→f32」方向补全后，本批转头补 **`as u64` 的另一种合法方向**：小整数→u64。**spec 无变更**（23/49/116/25）；真板未验证 ✗。

### 182.1 背景与范围（含一次如实回退）

- 本轮**先尝试了 `f32 → u64`**（任务 251，饱和截断语义）：写了 IR 助手 `__zl_f32_to_u64`（解包 + 指数判据 + `u64` 常量移位循环 + 饱和分支），但自测直接红：`1.0 → 0`。
  排查（state 布局探针、常量折叠对照、单线程 debug）确认是**助手 IR 里的 u64 运算/返回链路**有问题，短时间定位不到根因。
  **按「不带病入库」原则整块回退**（helper、Need 注入、codegen 分支全部删掉，`git` 无仓库所以用 `/tmp` 快照恢复），把该条重新排队；**本批只交付已验证的部分**。
- 交付范围：AVR 的 `Expr::Cast` 里 `to == U64 && from ∈ {u8,u16,u32}` 以前一律 E8002；本批实现**零扩展**（语言语义 = host `as u64`）。

### 182.2 实现

- `crates/zl-cgen-avr/src/lib.rs`：`Expr::Cast` 在 u64 拒绝之前加分支 → `emit_zext_to_u64(inner, from)`：
  1. `eval(inner, from)` 到 ACC（r24..r27）；
  2. `width(from)..4` 的高字节 `LDI 0`（u8/u16 的零扩展）；
  3. 按 u64 ABI：低四字节 `[r24,r25,r22,r23]`（`r24/r25` 已在位 ⇒ 只搬 `r22←ACC+2`、`r23←ACC+3`），高四字节 `r20/r21/r18/r19` 全部 `LDI 0`。
- 一条小知识（写进测试注释）：**state 字段紧排、无对齐填充**——`{ a: u8, b: u64 }` 的 b 从 **0x0101** 起、`{ a: u16, b: u64 }` 从 **0x0102** 起（tmp 探针实测），不是想当然的 0x0108。

### 182.3 证据（全实跑）

- semantics **167 → 168**（`semantics_small_uint_to_u64_zero_extends`）：`zl-avr-sim` 真跑 **9 组**、与 host 一致：
  u8 `0/200/255`、u16 `0/12345/65535`、u32 `0/305419896/4294967295`（后者专门守「高 4 字节必须清零」）。
- `avr_build` **69**（扩展 `avr_u32_to_f32_runtime_builds`）：⑤ `state.v = (state.u as u64)` 真构建成功、无 E8002；④ **`f32 as u64` 仍 E8002**（回退后的边界如实保留）。
- **反空转**：`emit_zext_to_u64` 里不搬 bit24..31（去掉 `mov r23, ACC+3`）⇒ semantics 红：`u32 4294967295 → got 16777215`；恢复后绿。
- **产物不变**：不用小整数→u64 的程序完全不变（AVR-only；既有 168 semantics + 69 e2e 全绿）。

### 182.4 计数归一（实跑）

```
zl-cgen-avr 164 lib + semantics **168** ｜ zl-cgen-8051 170 ｜ avr_build 69 ｜ mcs51_build 91 ｜ xtensa 244+4 ｜ xtensa_build 42
zl-cgen 65 ｜ zl-mir 23 ｜ zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93
spec **23/49/116/25** ｜ check-assertions **2956/134** ｜ check-packages 145/66
```

### 182.5 坑（重要）

1. **debug 输出会被并行测试打乱**：第一次 tmp 探针用两个 `#[test]` 一起跑（默认多线程），`code len/SRAM` 行交错导致把 A 测试的字节当成 B 的，浪费了一轮排查；**单线程 `--test-threads=1`** 或只留一个测试才可信。
2. **state 字段偏移要实测**：u8/u16 在前时 u64 字段地址不是 0x0104（紧排 ⇒ 0x0101/0x0102）；用 sentinel `0x1122334455667788u64` 反查最省事。
3. **f32→u64 的助手路线失败原因未定**，但**回退要彻底**：helper 定义/`Need` 检测/注入/codegen 分支/测试必须一起去掉，否则「半实现」会留下没人用的助手或误判分支——回退后 `cargo build` + 全套测试立即回到绿。
4. 常量折叠对照很有用：`state.b = (1.0 as u64)` 走 `fold_f32` + `load_u64_imm` 是**对**的（探针打印 `01 00 …`），说明问题在运行时助手而不是 u64 装载/存储，缩小了排查范围（虽然本轮没定位到根因）。

### 182.6 未做 ✗ / 下一步

- **`f32 → u64`**（任务 251 回退，排队重做；下一步建议改用**行内 codegen**而不是 IR 助手，参照 `emit_f32_to_u32` 的写法：解包 → 指数判据（NaN/负/`<1`/`≥2^64` 四种出口）→ 24 位尾数 → 左/右移循环 → 8 字节 ABI 归位；用 sim + host 对拍）。`f32→i32`（需 i32 类型）、f32→u8/u16、性能、**真板 ✗**。
- 备选：**多通道 PWM**（PWM CC1..4/触发/COM/刹车中断源的前置）。

### 182.7 docs 对账 + 门禁（全实跑）

- **6 处 docs + 源码边界注释**：`docs/05`（AVR 段「除 f32→u64 外全部支持」+ 追加 task-252）、`docs/17`（AVR 代码生成行加 task-252）、`docs/19`（AVR 行加 task-252）、`docs/22`（§0 新增 ✅ 条目 + **T4 157 → 158**）、`docs/23`（**批次·一百零二补充**，含「f32→u64 助手尝试回退」的如实说明）、`docs/26`（判据：`0xFFFFFFFFu32 as u64` ⇒ `0x00000000FFFFFFFF`、高 4 字节必须为 0；`f32 as u64` 仍 E8002）、`crates/zl-cgen-avr/src/lib.rs` 文件头「已做/未做」清单（小整数→u64 加入已做、f32→u64 留未做）。备份 `/tmp/bk_docs_b102_20261116_113119/docs/`。
- `gen-docs-site.py` 重生成 + `--check` **EXIT=0**；`check-docs` 全绿（本批表格行没再踩 `|` 撕裂问题）。
- 代码门禁：`build --workspace` ✓、**`clippy --workspace --all-targets -- -D warnings` → 0**（首轮红：`needless_range_loop` 在 semantics 的 `for i in 0..8 { b[i]=… }` ⇒ 改 `std::array::from_fn`；复跑 16m17s 绿）、`zl-cgen-avr` **164 lib + 168 semantics**、`zl-cgen-8051` 170、`zl-mir` 23、`zl-cgen` 65、`zl-cgen-xtensa` 244+4、`zl-syntax` 27、`zl-spec` 4、`zl-avr-sim` 93、`zl --test avr_build` **69**、`mcs51_build` 91、`xtensa_build` 42、`gen-stdlib --check`（**23/49/116/25** 不变）、`check-assertions` **2956/134**、`check-packages` 145/66。
- **如实记录**：本批的 `f32→u64` 尝试**没有交付**（自测红后整块回退，见 §182.1/§182.5）；预置红 `check-stdlib-methods.py` 历史族 E2001 与 `check-capability-matrix.py` 未跑完仍照旧；**金标准①②** 未触碰；**真板未验证 ✗**。

## 183 会话交接快照（**不需要真板**）：当前绿基线 + 剩余队列 + `f32→u64` 重做方案（2026-11-14，无新代码）

本批次**不写代码**，只把「下一会话从哪继续」钉到可执行粒度（延续 §173 的做法）。仓库处于**全绿**：`build --workspace` ✓、`cargo test -p zl-cgen-avr` **164 lib + 168 semantics** ✓、`gen-stdlib --check`（**23/49/116/25**）✓、`check-docs`/`gen-docs-site --check`/`check-doc-status` ✓（本轮实测重跑）；上一批完整门禁（含 clippy 0、全套 e2e、check-assertions **2956/134**、packages 145/66）见 §182.7。

### 183.1 已交付（本会话，按批次）

- §174 batch94 task-235：`Pwm/PwmPair/AnalogIn.irq_count_reset()`、`AnalogIn.irq_count()`（peek）——spec 方法 **116**。
- §175 batch95 task-237：`rx_dropped` 两模式语义。
- §176 batch96 task-239：8051 中断模式行缓冲（`take_line`/`rx_len` 走接收环）。
- §177 batch97 task-241：8051 发送中断模式十进制打印（u8/u16/u32 入 32 B TX 队列）。
- §178/§179 batch98/99 task-243/245：8051 UART **12T 波特率**（UART1 Timer1 模式2；UART2/3/4 Timer2/T3/T4；共享 Timer2 必须同速）——spec config **49**。
- §180/§181 batch100/101 task-247/249：AVR `u32→f32`、`u64→f32`（RNE，sim↔host 逐位对拍）。
- §182 batch102 task-252：AVR `u8/u16/u32→u64` 零扩展；**`f32→u64` 助手尝试回退**（见 §182.1）。

### 183.2 当前绿基线（数字口径）

```
spec 23/49/116/25 ｜ check-assertions 2956/134 ｜ packages 145/66
zl-cgen-avr 164 lib + 168 semantics ｜ zl-cgen-8051 170 ｜ zl-mir 23 ｜ zl-cgen 65 ｜ zl-cgen-xtensa 244+4
zl-syntax 27 ｜ zl-spec 4 ｜ zl-avr-sim 93 ｜ avr_build 69 ｜ mcs51_build 91 ｜ xtensa_build 42
```
（`clippy --workspace --all-targets -- -D warnings` = 0；`gen-docs-site --check` = 0。）

### 183.3 剩余队列（不需要真板）与精确落点

1. **AVR `f32 → u64`**（§182 回退，优先）：**改走行内 codegen**，不要再用 IR 助手（上一轮助手路线 `1.0 → 0` 未定位根因）。
   - 落点：`crates/zl-cgen-avr/src/lib.rs` 的 `Expr::Cast` 分支（`emit_f32_to_u32` 之后、u64 拒绝之前）；照 `emit_f32_to_u32`（约 5900 行）的骨架写新函数 `emit_f32_to_u64`。
   - 算法：解包 `bits`（已由 `eval(inner, Ty::F32)` 放在 ACC r24..r27）→ ① sign 置位 ⇒ 0；② `E==0xFF`：`frac!=0`(NaN)⇒0、+Inf⇒`u64::MAX`；③ `E<127` ⇒ 0（|v|<1）；④ `shift=E−127`，`shift≥64` ⇒ `u64::MAX`；⑤ `m=frac|0x800000`；`shift≥23`：k=shift−23，在 8 字节（`ACC`+`r20,r21,r18,r19`，顺序 b0..b7=`ACC,ACC+1,ACC+2,ACC+3,r20,r21,r18,r19`）上循环左移（低→高 `ADD/ADC`）；`shift<23`：k=23−shift 循环右移（高→低 `LSR/ROR`）；⑥ 结果按 u64 ABI 归位（b2/b3 搬到 `r22/r23`）。
   - 计数器放 SRAM 临时槽（`LDS/SUBI/BRNE`），**不要**用 `r20`（u64 ABI 第 5 字节）——这是 task-219j 踩过的坑。
   - 证据：`tests/semantics.rs` 新 `semantics_f32_to_u64_matches_host`（values：0/-0.0/1.0/1.9/0.5/-1.5/2^31/2^32/2^63/1e19/2e19/1e30/±Inf 形态；oracle = host `as u64`）；`avr_build` 里把「`f32 as u64` E8002」负例改成负例保留（其它 f32→i32 等仍点名）；反空转锚：饱和阈值（`shift>=64` 改成 `>=128` 或删分支）⇒ `1e30` 红。
2. **8051 UART1 模式 0/模式 2**（含 12T 互动）：spec `Uart` 再加 config（`mode: u32`，config 49→50）；模式 0 固定波特率 `SYSclk/12`（`UART_M0x6=1` 时 `SYSclk/2`，§16.3.5 印刷 p.553）、模式 2 固定 `SYSclk/64`/`SYSclk/32`（SMOD，§16.3.7 p.556）；`SCON` 值、无定时器；MIR 注入内部标记（照 `uart_12t` 的写法）。
3. **PWM CC1..4/触发/COM/刹车中断源**：**前置是「多通道 PWM 输出」**（后端目前只有 PWMA 通道 1 + 其互补对，CC2..4 没有触发源）；手册页现在可抽（本机 `/Users/zhouqiyu/Downloads/STC8H-cn.pdf`，22 MB 副本，SHA-256 `23c2b357…`，与 repo SOURCE 的 72 MB 全本 `c7ac6c42…` 不同，引用时按 §178.5 口径写明）。建议先做「多通道 PWM」（spec `Pwm` 通道选择/PwmPair 之外的多路）再回来接 CC 中断。
4. 其它零散：AVR `f32→i32`（要先引入 i32 类型，大）、f32 性能优化、u32 乘法性能、记录 inout/多维数组、Xtensa CCOMPARE/events、8051 UART2~4 中断/行缓冲、UART2/3/4 专用 T3/T4 的 12T 官方例只有 1T（已有表格行实现，真板 ✗）。
5. **真板验证**：全部条目一律 ✗（本会话没有真板）。

### 183.4 本会话留下的坑/经验（给下一次会话）

- **备份**：`/tmp/bk_20261115{i,h,g,f,e,d,c}/PROGRESS.md` 与 `/tmp/bk_docs_b10x_*/docs/`（b94~b102 各批快照）；**无 git 仓库** ⇒ 改动前先 `cp` 到 `/tmp`。
- **门禁脚本要写成文件再跑**（heredoc 在后台 job 里曾把 `cat > script` 吞掉）；长任务用「后台跑 + `/tmp/*.log` 轮询」，不要反复同参数轮询（会被 harness 判重复）。
- **cargo build lock 被孤儿进程占用**时：`pkill -9 -f cargo; pkill -9 -f rustc` 再重跑（本轮踩过一次，一次卡 40 分钟）。
- **debug 探针测试**：Rust 测试默认并行 ⇒ 多个 `#[test]` 的 `println!` 会交错，用 `--test-threads=1` 或只留一个测试；**state 字段紧排无对齐填充**（`{a:u8,b:u64}` 的 b 在 0x0101）。
- **clippy 常见拦路**：`too_many_arguments`（给函数加 `#[allow]` 后注意 allow 别被新插入的 helper「抢走」）、`vec_init_then_push`、`needless_range_loop`（`for i in 0..n { b[i]=… }` ⇒ `std::array::from_fn`）。
- **20 分钟量级的验证**：全套门禁（clippy 15~30 min + 各 e2e）建议**每批只跑一次**，中间用 `cargo test -p <crate> <name>` 精准验证。

### 183.5 建议的下一步

从 **183.3 第 1 条（AVR `f32→u64` 行内 codegen）** 开始：它边界清楚、有 host oracle、无新 spec/前端改动，且能把 AVR 数值转换的最后一块反向缺口补上；做完后再评估「多通道 PWM」这一大项目。

## 184 批次·一百零四（**不需要真板**）：**AVR `f32 → u64` 行内截断（饱和；Lead 亲自实现）** ✅（2026-11-14）

### 184.1 背景与路线（为什么不再用 IR 助手）

§182（batch102）先试的 `f32→u64` **IR 助手**实现自测 `1.0 → 0` 失败、根因未定位，按「不带病入库」整块回退（§182.1/§182.5）。§183.3 第 1 条把重做方案钉成「**改走行内 codegen**，照 `emit_f32_to_u32` 骨架」，本批按这条路线交付。

新增 `Cg::emit_f32_to_u64`（`crates/zl-cgen-avr/src/lib.rs`），挂在 `Expr::Cast` 的 `from == F32 && to == U64` 分支（放在 `u8/u16/u32→u64` 零扩展之后、u64 拒绝之前）。**不是** IR 助手：没有调用图 / ABI 搬运 / `Needed` 检测，只有一段直线指令 —— 上一轮助手路线失败面（MIR 合成 → 调用图可达集 → `sigs` 表）全部绕开。

### 184.2 算法（与 `emit_f32_to_u32` 同骨架）

* 解包 `E = 2*(b3&0x7F) | (b2>>7)`（与 task-200 C 逐条相同的解包段）；
* **四个饱和出口**：① 符号位 1（负数，含 −0）⇒ 0；② `E==0xFF`：`frac≠0`（NaN）⇒ 0、`frac==0`（+Inf）⇒ `u64::MAX`；③ `E<127`（|v|<1，含非规格化）⇒ 0；④ `shift=E−127 ≥ 64`（E≥191，v≥2^64）⇒ `u64::MAX`；
* 其余：24 位尾数 `m = frac | 0x800000`；`shift≥23` ⇒ 左移 `k=shift−23`（0..40 位，低→高 `ADD/ADC` 链）；否则右移 `k=23−shift`（1..23 位，高→低 `LSR/ROR` 链）；移出位即**向零截断**；
* 结果直接落 **u64 ABI 寄存器组** `[r24,r25,r22,r23,r20,r21,r18,r19]`（b0..b7，见 `u64_reg`）——本后端没有 8 字节 ACC，这组寄存器就是 u64 的求值结果；
* 循环计数器放 **SRAM 临时槽**（`LDS/SUBI/STS/BRNE`）：**不用 `r20`**，它是 u64 ABI 的第 5 字节（task-219j 踩过的坑）；
* **语义 = host Rust `f32 as u64` 的饱和转换**（IEEE-754 → u64：NaN/负 ⇒ 0、≥2^64 ⇒ `u64::MAX`、向零截断）；常量先折叠（`fold_f32` ⇒ `as u64`，与运行时同一 oracle）。

### 184.3 证据（实跑）

- semantics **168 → 170**（+2，`crates/zl-cgen-avr/tests/semantics.rs`，全部 `zl-avr-sim` 真跑机器码、与 host `as u64` 逐位对拍）：
  - `semantics_f32_to_u64_matches_host`：**19 组**——`±0`、`0.5`、`0.99999994`（<1 ⇒ 0）、`−0.5`/`−1.5`（负数饱和 ⇒ 0）、`1.0`、`1.9`、`2.7`、`2^24`、`2^24+1`（f32 舍到 2^24）、`2^31`、`2^32`、`123456789.0`、`1e19`、`2^63`、`1.8446744e19`（⇒ 2^64 ⇒ `u64::MAX`）、`1e30`、`3.4e38`；**state 字段紧排**：`{a: f32, b: u64}` ⇒ `b` 在 **0x0104**。
  - `semantics_f32_to_u64_specials_match_host`：三个特殊出口都由**运行期**软浮点产生（常量表达式会被 codegen 折叠掉、测不到 `E==0xFF` 分支）——`state.a*state.b`（1e30×1e30）⇒ +Inf ⇒ `u64::MAX`；`0.0−Inf` ⇒ −Inf ⇒ 0；`Inf−Inf` ⇒ NaN ⇒ 0。
- `avr_build` **69**（**不加测试函数**，扩展既有 `avr_u32_to_f32_runtime_builds`）：`state.v = (state.b as u64)`（f32 状态字段 ⇒ 行内截断）**真构建成功、无 E8002**；常量 `((1.0 - 0.5) as u64)` 走折叠也成功；`f32 as u32` 仍能构建（边界）。
- **反空转**：把饱和阈值 `E≥191` 改成 `E≥255`（= 64→128）⇒ `semantics_f32_to_u64_matches_host` 立即红：`f32 1.8446744e19 → u64：got 0、host 18446744073709551615`；恢复后绿。
- **产物不变边界**：AVR-only；不用 `f32 as u64` 的程序产物逐字节不变（`f32 as u32` / `u32↔f32` / `u64→f32` / 小整数→u64 的既有路径未改）。

### 184.4 计数归一（实跑）

```
zl-cgen-avr 164 lib + semantics 170 ｜ avr_build 69 ｜ mcs51_build / xtensa_build 本批**未重跑**（AVR-only 改动 ⇒ 计数沿用 §182.7 的 91/42，未实测 ✗）
spec 23/49/116/25 ｜ check-assertions 2961/134 ｜ check-packages 145/66
clippy --workspace --all-targets -- -D warnings = 0（33m35s）
```
（`check-assertions` 2956→2961：脚本按 `fn 名(` 粗计 ⇒ 2 个测试函数 + 1 个 helper `run_f32_to_u64_source` + 2 处测试源码里的 `fn main`。）

### 184.5 坑 / 经验

1. **同名笔误会被 HIR 当「字段不存在」**：写测试源码时把声明 `ninfv`、使用写成 `ninvf`，HIR 报 `E2001 未解析的引用` + note 列出字段（`state_field_ty` 的兜底）。排查时一度以为前端 hash 序随机（同一文本不同进程结果不同）——**实际是两次探针里 `ninfv`/`ninvf` 两个拼写不同**，教训：**先 dump 源字符串逐字节比对**再怀疑编译器。
2. **浮点字面量必须有小数点**：`1e30` 会被词法当成「整数 1 + 后缀 e30」⇒ `E1003 无法识别的数字后缀`；写 `1.0e30`。`zl_f32()` 的 Display 输出（如 `1000…0`）没有指数形式，解析回 f32 是精确的。
3. **饱和阈值是唯一可观测的反空转锚**：`E<127` 出口被「|v|<1」覆盖、NaN/Inf 出口要运行期构造；改 `E≥191` 立刻让大数变 0 ⇒ 最简单也最可靠。
4. **常量测试测不到运行期分支**：`(1e30*1e30) as u64` 会被 codegen 折叠；要测 `E==0xFF` 出口必须让值来自**状态字段/形参 + 运行期软浮点**。

### 184.6 未做 ✗ / 下一步

- **`f32 → i32`** 仍 E8002（前置：要先引入 `i32` 类型，大）；`f32→u8/u16` 未做；f32 转换性能未优化；**真板 ✗**（本会话没有真板）。
- §183.3 队列剩余：**8051 UART1 模式 0/2**（spec `Uart` 加 `mode` config 49→50；固定波特率页 §16.3.5 p.553 / §16.3.7 p.556；照 `uart_12t` 标记写法）；**PWM CC1..4/触发/COM/刹车中断源**（前置是**多通道 PWM 输出**，后端只有 PWMA ch1 + 互补对）；其它零散（f32 性能、u32 乘法性能、记录 inout、Xtensa events…）。
- 下一步建议：从 **8051 UART1 模式 0/2**（边界清楚、无新类型、有手册页）或「多通道 PWM」大项目里挑一个。

### 184.7 docs 对账 + 门禁（全实跑）

- **6 处 docs + 源码边界注释**：`docs/05`（AVR 段「⇒ AVR u64 除 f32→u64 外全部支持」改为**全部支持** + 新增 task-253 段 + 未做清单去掉 f32→u64）、`docs/17`（AVR 代码生成行加 task-253 行内截断）、`docs/19`（AVR f32 行加 task-253 判据/证据）、`docs/22`（计数口径 semantics 170 + 新增 ✅ 条目 + 表 row 159）、`docs/23`（**批次·一百零三补充**）、`docs/26`（AVR 数值转换判据：`1.0→1`/`1.9→1`/`−1.5→0`/`NaN→0`/`+Inf→u64::MAX`/`1.8446744e19→u64::MAX`，无 `CALL __zl_*`）、`crates/zl-cgen-avr/src/lib.rs` 文件头「已做/未做」清单。备份 `/tmp/bk_b104_140458/`。
- `gen-docsite.py` 重生成 + `--check` **EXIT=0**；`check-docs` 全绿（表格/围栏/链接/小节引用/错误码 111）；`check-doc-status` 绿。
- 代码门禁：`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` **= 0**（33m35s）、`zl-cgen-avr` **164 lib + 170 semantics**、`avr_build` **69**（1 条真构建）。
- **全套 e2e 如实记录（未跑完 ✗）**：`crates/zl/tests/` 有 **130 个 target**，实测约 **1.6 min/target** ⇒ 全套 3h+，超出本批预算。已跑到的 **31 个 target 全绿**（含 `avr_build` **69**），到 `driver_batch1` 时 fail-fast 中断——那是 **2 条预置红**：`ssd1306_driver_package_and_example` / `w25q64_driver_package_and_example` 在 host `zl test` 里运行期报 `E4001: as 窄化越界（u64 -> u8）/（u32 -> u8）`（`tick=0`，不是构建失败）；**已用 `/tmp/bk_b104_140458/lib.rs`（本批改动前的旧版 AVR 后端）复跑，两条完全同样失败 ⇒ 与本批无关**（host C 后端/驱动包路径，AVR 后端根本没被调用）。本批不修、留待专门批次。其余 99 个 target 未跑 ✗。
- **如实记录**：`f32→u64` 的**负例**（上一批 `f32 as u64` 仍 E8002 的断言）本批已改成正例；`spec` 无改动（23/49/116/25 不变）；**真板未验证 ✗**。

## 185 批次·一百零五（**不需要真板**）：**8051 UART1 模式 0 / 模式 2（固定波特率；Lead 亲自实现）** ✅（2026-11-16 task-254）

### 185.1 交付

spec `Uart.config` 新增 **`mode: u32`**（缺省 1 ⇒ 旧产物逐字节不变）⇒ **配置参数 49 → 50**（种类 23 / 方法 116 / 内建 25 不变）。8051 后端支持 **UART1 的模式 0 / 模式 2**：两者都是**固定波特率、不占用定时器**。

### 185.2 手册事实（22 MB 副本；⚠️ 页号基准先说清）

**取证口径修正（重要）**：`/Users/zhouqiyu/Downloads/STC8H-cn.pdf` 实为 **PDF 1346 页 / 印刷 1324 页**（封面 + 罗马数字目录 22 页）；**印刷页 = PDF 索引(0基) − 21**，依据是逐页页脚 `- N -` 全部 1324 页 `i−N=21` 无一例外、且与手册目录给出的印刷页吻合。以前 PROGRESS 里写的「22 MB 副本 PDF 页 577」指的是**印刷页 555 + 22 的 PDF 序号**（§16.3.6 附近），不是"PDF 共 577 页"——本批起统一写成「§X 印刷 p.N」并注明换算。

* **模式表** §16.3.1 印刷 **p.551**：`SM0:SM1` = 00 模式 0 同步移位串行 / 01 模式 1 可变波特率 8 位 / 10 模式 2 固定波特率 9 位 / 11 模式 3 可变波特率 9 位。
* **模式 0**（§16.3.5 印刷 p.552-553）：同步移位寄存器，帧 8 位、低位在先、无起始/停止位；**数据从 RxD 出入、TxD 输出同步移位脉冲**（方向与模式 1 相反）；波特率固定 `SYSclk/12`——`UART_M0x6=1` 时 `SYSclk/2`（`UART_M0x6` = **`AUXR`.B5**，§16.2 p.550 位表 + §16.3.4 p.552；本批固定 0）；**不占用定时器**（原文「由于波特率固定为 SYSclk/12 或 SYSclk/2，无需定时器提供，直接由单片机的时钟作为同步移位脉冲」p.553）；需 `SM2=0`、TB8/RB8 不用（§16.3.1 p.551）；`TI`/`RI` 在「第 8 位结束」置位并需软件清零。
* **模式 2**（§16.3.7 印刷 p.556）：9 位 UART，11 位帧 = 1 起始 + 8 数据 + 1 可编程位 + 1 停止；波特率固定 `SYSclk/64`——`SMOD=1` 时 `SYSclk/32`（`SMOD` = **`PCON`.B7**，§16.2 p.550 + §16.3.3 p.552；复位 0，本批固定 0）。
* `SCON` = **98H**：B7 SM0/FE、B6 SM1、B5 SM2、B4 REN、B3 TB8、B2 RB8、B1 TI、B0 RI，**复位 0000,0000（复位后就是模式 0）**（§16.2 p.550 / §16.3.1 p.551）。
* **⚠️ §16.8 没有模式 0/2 的官方例程**：16.8.2/16.8.3 标题里的「模式 0/2」指**定时器 1** 的工作模式，两例 `SCON` 都是 `50H`（UART 模式 1；印刷 p.572-577）；全文 `SCON` 赋值只有 `0x50/0x5a/0x52/0xd0`，9 位模式例程一律用模式 3 ⇒ **不要误引 16.8.2/16.8.3**，本批只按 §16.3.5/§16.3.7 正文实现。

### 185.3 实现

* **spec**：`spec/stdlib.json` 的 `Uart.config` 加 `mode`（`type: u32`, `default: 1`）；`spec/stdlib.md` 配置表加一行（含全部页号与「§16.8 无例程」的说明）；`tools/gen-stdlib.py` 重生成 `crates/zl-spec/src/stdlib.rs`（**50 配置**）。
* **MIR**（`crates/zl-mir/src/lib.rs`）：读 `mode`（仅 Uart 族，SPI 的 `mode` 走原有 `spi_mode`）→ 值域/互斥校验（**模式 3 / >3、`mode=0|2` 与 `baud`/`baud_12t`/独立 `baud_timer`/`rx_interrupt`/`tx_interrupt`/`irq_priority` 组合 ⇒ E8002 带 span 点名，不静默忽略其一**）→ 注入内部标记 `uart_mode0（模式0固定波特率）`/`uart_mode2（模式2固定波特率）`（`inject_uart_mode_stmts`，照 `uart_12t` 的先例）。
* **8051 下译**（`crates/zl-cgen-8051/src/lower.rs`）：预扫描标记 → 按引脚解析实例（`uart_number`）→ **只做 UART1**（UART2~4 ⇒ E8002；UART2/3/4 只有模式 0/1 且本批未做）；标记语句在语句位置**丢弃**（`return Vec::new()`，与 `uart_12t` 同一处）；`Program.uart1_mode: u8`（缺省 1）；运行期 `baud()` 在固定波特率下 E8002。
* **8051 发射**（`crates/zl-cgen-8051/src/emit.rs`）：抽出 `emit_uart1_pins()`（P_SW1=S1_S=00、P3.1 推挽、P3.0 准双向；**模式 0 的 RxD 是数据口，准双向能出能入**）；新增 `emit_uart1_fixed_init(mode)`——模式 0：`SCON=10H` + `ANL AUXR,#0DEH`（清 `UART_M0x6`=B5 与 S1ST2=B0）；模式 2：`SCON=90H` + `ANL PCON,#7FH`（清 SMOD=B7）；**都不动 Timer1（TMOD/TH1/TL1/TR1）**；等 `TI` 上界按等效波特率（`SYSclk/12`、`SYSclk/64`）算（`program_uart_bauds`）；初始化条件改为 `mode != 1 || uart1_baud.is_some()`（固定波特率没有 baud 也要初始化）。
* **其它后端**：C/AVR/Xtensa 走「未知内部标记 ⇒ E8002」路径（同 `uart_12t`）；C 后端加单测 `uart_mode_marker_is_named_on_c_backend`（声明级 E8002、不留 undefined symbol）。

### 185.4 证据（实跑）

* `zl-cgen-8051` **170 → 171**（`uart_fixed_baud_modes_emit_scon_and_skip_timer`）：模式 0/2 的机器码里 `SCON=10H/90H`、`53 8E DE`/`53 87 7F` 都在；**TMOD/TH1/TL1/TR1 的任何写都不存在**（`75 89`/`75 8D`/`75 8B`/`D2 8E`/`43 8E 40` 逐条断言缺失）；`Exec8051` 真跑轮询写 0x41 ⇒ `output = b"A"`。
* `mcs51_build` **91 → 93**（全 93 条真跑绿）：
  * `mcs51_uart_fixed_baud_modes_build`：真源码 `Uart(mode = 2)`/`Uart(mode = 0)` **真构建成功**、HEX↔bin 逐字节相同、`75 98 90`/`53 87 7F`、`75 98 10`/`53 8E DE` 都在、Timer1 写逐条不在、写路径有 `F5 99`；
  * `mcs51_uart_fixed_baud_mode_named_limits`：`mode = 3`、`mode = 0` + `baud`、**UART2 引脚上 `mode = 2`**、`mode = 0` + `rx_interrupt` 四条都 E8002 点名。
* `zl-cgen` **65 → 66**（C 后端点名内部标记）；`zl-mir` **23**、`zl-spec` **4**、`build --workspace` ✓。
* **反空转**：把模式 0 的 `SCON=10H` 改回 `50H`（退化模式 1）⇒ `uart_fixed_baud_modes_emit_scon_and_skip_timer` 立即红；恢复后绿。
* **产物不变边界**：不写 `mode` 的程序（缺省 1）产物逐字节不变（`uart1_mode` 缺省 1 ⇒ 原路径；`hl` 不注入、`Program` 新字段只为 0/2 生效）。

### 185.5 计数归一（实跑）

```
spec 23/50/116/25 ｜ check-assertions 2965/134 ｜ check-packages 145/66
zl-cgen-8051 171 ｜ zl-cgen 66 ｜ zl-mir 23 ｜ zl-spec 4 ｜ mcs51_build 93
clippy --workspace --all-targets -- -D warnings = 0（16m16s）
```
（`check-assertions` 2961→2965：脚本只数 `crates/*/tests/*.rs` 的 `fn 名(` ⇒ `mcs51_build` 新增 2 个测试函数 + 2 处测试源码里的 `fn main`。）

### 185.6 坑 / 经验（给下一次会话）

1. **内部标记必须在「语句位置」显式丢弃**：只加预扫描不够——标记语句会继续走到普通的 `periph` 方法下译，报「串口方法 `u1.uart_mode2（…）()` 不支持」。`uart_12t` 有 `return Vec::new()` 的丢弃点，新标记必须照抄（e2e 真构建抓到）。
2. **给 `Program` 加字段会波及所有手写 `Program { … }` 字面量**（本批 90 处测试 + 2 个 examples）：新增字段时**连 examples 一起补**，否则 `cargo test`/`clippy --all-targets` 全红。
3. **e2e 产物目录不是包名**：规则是 `target/zl-build/<slug>-<profile>-<父目录名>-<文件名主干>`（`crates/zl/src/main.rs` 的 `out_dir`）——夹具写成 `root/<tag>/main.zl` 时目录是 `<tag>-main`，别按 `zl.toml` 的包名猜。
4. **clippy**：`!matches!(m, 0 | 1 | 2)` 被 `manual_range_patterns` 拦（改 `0..=2`）；本项目 `-D warnings` 下这类「顺手写法」要提前按 lint 写。
5. **手册版本/页号**：先验证「PDF 页数 vs 印刷页」的换算（本批用页脚 `- N -` 逐页校验），再引用；同一 PDF 的「577」在本仓库历史笔记里指过 PDF 序号，别当页数。

### 185.7 未做 ✗ / 下一步

* **未做 ✗**：模式 3（9 位 + 可变波特率）、UART2/3/4 的固定波特率模式、模式 0/2 的中断/行缓冲/DMA、`UART_M0x6=1`（SYSclk/2）/`SMOD=1`（SYSclk/32）两个旋钮、真板（§16.8 无例程、无硬件时序证据）。
* **e2e 覆盖**：`mcs51_build` 全 **93** 条、`avr_build` **69** 条、`xtensa_build` **42** 条都重跑全绿（MIR 改动只加 `Uart.mode` 分支，既有源码不写 `mode` ⇒ 产物不变）；`zl-cgen-8051`/`zl-cgen`/`zl-mir`/`zl-spec` 单测全绿。上一批遗留的 `driver_batch1` 两条**预置红**（host `zl test` 的 ssd1306/w25q64，与本批无关）仍未修。
* 下一步（§183.3 队列）：**PWM CC1..4/触发/COM/刹车中断源**（前置是「多通道 PWM 输出」——8051 后端目前只有 PWMA 通道 1 + 互补对）；或补 UART 模式 0/2 的中断/DMA、UART2/3/4 的固定波特率模式。

### 185.8 docs 对账 + 门禁（全实跑）

- **6 处 docs**：`spec/stdlib.json`（Uart.config 加 mode）、`spec/stdlib.md`（配置表加 mode 行 + 全部页号 + §16.8 无例程说明）、`docs/05`（8051 段新增 task-254 段，含手册事实/实现/取证说明）、`docs/17`（8051 代码生成行加 task-254）、`docs/19`（真板矩阵新增模式 0/2 判据行）、`docs/22`（计数口径 config 49→50 + 新增 ✅ 条目 + 表 row 160）、`docs/23`（**修正上一批标签笔误**「批次·一百零三补充」→「一百零四」，并追加「**批次·一百零五补充**」）；`crates/zl-cgen-8051/src/ir.rs` 的 `Program.uart1_mode` 文档。
- `gen-stdlib.py --check` ✓（23/50/116/25）、`gen-docsite.py` 重生成 + `--check` **EXIT=0**、`check-docs` 全绿、`check-doc-status` ✓、`check-assertions` ✓ 2965/134、`check-packages` ✓ 145/66。
- 代码门禁：`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` = 0、`zl-cgen-8051` 171、`zl-cgen` 66、`zl-mir` 23、`zl-spec` 4、`mcs51_build` 93（全绿）。
- **如实记录**：spec 无方法/种类增删（只加配置参数）；C/AVR/Xtensa 对 `mode=0|2` 只能 E8002（未实现）；**真板未验证 ✗**。

## 186 批次·一百零六（**不需要真板**）：**8051 UART1 模式 0/2 的中断放开（Lead 亲自实现）** ✅（2026-11-16 task-255）

### 186.1 交付

`Uart(mode = 0|2)`（§185 批交付的固定波特率模式）现在支持 **`rx_interrupt` / `tx_interrupt`**：模式 0/2 与模式 1 共用同一套 UART ISR 路径，**不依赖定时器**。`irq_priority` 只在**真开了中断**时才允许（否则 E8002），不再按"固定波特率模式一律禁止"处理。

### 186.2 实现

* **MIR**（`crates/zl-mir/src/lib.rs` 的固定波特率互斥块）：删掉「模式 0/2 ⇒ rx/tx 中断 E8002」与「irq_priority 一律 E8002」两条，改成「`irq_priority > 0` 且没开 rx/tx 中断 ⇒ E8002（没有中断就没有优先级）」。注释写明依据：ISR 只读写 `SBUF` + 清 `RI`/`TI`，不依赖定时器；模式 0 的 `TI`/`RI` 在「第 8 位结束」置位（§16.3.1 印刷 p.551）、模式 2 接收条件同模式 1（§16.3.7 p.556）；中断初始化只碰 `IE`（+ 环形缓冲指针），**不改 `SCON` 的模式位**。
* **8051 后端**（`crates/zl-cgen-8051/src/lower.rs`）：`prepare_uart_rx_isr` 原来要求「`rx_interrupt = true` 必须写 `baud`（接收初始化要开 REN）」，对固定波特率模式**豁免**（REN 由模式 0/2 的 `SCON=10H/90H` 的 B4 给出）。**注意执行顺序**：`prepare_uart_rx_isr` 在 `uart_mode` 预扫描**之前**跑（`uart1_mode` 此时还是 `None`），所以这里直接扫 `main` 开头的内部标记（标记的 `handle` 即实例身份）判断固定模式——e2e 真构建抓到过一次。
* **spec**：`mode` 的 doc 从「不能与 rx/tx 中断、irq_priority 组合」改成「中断可用（ISR 同模式 1 路径）」；`spec/stdlib.md` 同步；`gen-stdlib.py` 重生成。

### 186.3 证据（实跑）

* `mcs51_build` **93**（不变，扩展既有用例）：新增 `Uart(mode = 2, rx_interrupt = true)` 真构建成功，HEX 里 `75 98 90`（SCON=90H）、`43 A8 90`（IE.ES|EA）、`53 98 FE`（ISR 清 RI）、`0023H` 向量都在；`mode = 0 + irq_priority = 2`（没开中断）⇒ E8002 点名含 `irq_priority`。
* `zl-cgen-8051` **171**（本轮只改了 `lower` 的检查分支，机器码不变）；`zl-mir` 23。
* **如实记录 ✗**：模式 0/2 的 ISR **没有单独的 Exec8051 真跑**（ISR 字节与模式 1 完全相同、模式 1 的 ISR 已有 Exec8051 真跑覆盖；模式差异只在 `SCON` 的模式位）；**真板未验证 ✗**。

### 186.4 计数归一（实跑）

```
spec 23/50/116/25 ｜ check-assertions 2965/134 ｜ check-packages 145/66
zl-cgen-8051 171 ｜ mcs51_build 93 ｜ zl-mir 23
clippy --workspace --all-targets -- -D warnings = 0（23m25s）
```

### 186.5 坑 / 经验

1. **同一个「预扫描→使用」顺序陷阱**：`prepare_uart_rx_isr` 早于 `uart_mode` 预扫描 ⇒ 不要在早执行的检查里读 `self.uart1_mode`（恒 `None`）；要么提前预扫描、要么直接扫 `main` 的标记语句。这是 `uart_mode` 与 `uart_12t` 两批接连踩到的同一类顺序问题。
2. **受限模式的「互斥检查」要按语义拆**：中断在固定波特率下**是有意义的**（REN 已由 SCON 给出），而 `baud_12t`/`baud_timer`/`baud` 才是真正互斥的——上一批为了保守一律 E8002，本批按语义逐条放开并留 `irq_priority` 的"必须先开中断"检查。

### 186.6 未做 ✗ / 下一步（含 PWMA 多通道取证结论存档）

**未做 ✗**：模式 0/2 的 DMA、真实中断时序/排队/嵌套、真板。

**下一步 = PWMA 多通道 PWM 输出**（§183.3 第 3 条的前置）。本批已用 pypdf 对 22 MB 副本（印刷页 = PDF 索引 − 21，逐页页脚校验）完成取证，**结论直接可用**：

* **地址/位表（B 级，寄存器总表印刷 p.315-317）**：`PWMA_CCMR1/2/3/4` = **FEC8/9/A/BH**（各 8 位、通道 1/2/3/4 **各自独立**，**没有**「CCMR2 高半字节放 OC3M/OC4M」；位 B6:B4 = OCxM[2:0]、B3 = OCxPE，PWM 模式 1 用 `0x68`）；`PWMA_CCER1` = **FECCH**（B3:B0 = CC1NP..CC1E，**B7:B4 = CC2NP..CC2E**）；`PWMA_CCER2` = **FECDH**（B3:B0 = CC3x，B7:B4 = CC4x）；`PWMA_CCR1~4` = **FED5H..FEDCH**（16 位、高字节先写、写高字节时锁影子）；`PWMA_PS` = **FEB2H**（C1PS=B1:0/C2PS=B3:2/C3PS=B5:4/C4PS=B7:6）；`PWMA_ENO` = **FEB1H**（**B0=ENO1P…B7=ENO4N，正/反相邻**）；`PWMA_IOAUX` = **FEB3H**（**默认必须 0**，否则输出受 BKR 门控）。
* **PS 编码（B 级，§22.7.1 印刷 p.808）**：ch2 00→P1.2（部分型号 P5.4）/P1.3、01→P2.2/P2.3、10→P6.2/P6.3；ch3 00→P1.4/P1.5、01→P2.4/P2.5、10→P6.4/P6.5；ch4 00→P1.6/P1.7、01→P2.6/P2.7、10→P6.6/P6.7、**11→P3.4/P3.3**（ch2/ch3 的 11 无效）。例程佐证：`PS=0x55` ⇒ 四通道全落 P2.x（§22.8.2 印刷 p.845）。
* **官方多通道例程存在（A 级）**：首选蓝本 **§22.8.14（印刷 p.874-875）**——`CCMR1..4=0x68`、`CCR1..4=0x400/0x200/0x100/0x100`、共用 `ARR=0x0800`、`CCER1=CCER2=0x55`、`ENO=0xFF` = 「同频不同占空比四通道输出」；另有 §22.8.5/22.8.6/22.8.1/22.8.2/22.8.12。
* **同频约束**：手册**没有**「各通道共用周期」的字面句（全文检索确认）——最有力原文是 §22.7.20 印刷 p.829「PWMA 和 PWMB 两组 PWM 的输出频率计算公式相同，且每组可设置不同的频率」⇒ **组内同频是推论（C 级）**，但 §22.8.14 的四通道共用 ARR 是 A 级实测；频率公式（A，p.829）：边沿 `f=SYSclk/((PSCR+1)(ARR+1))`、中央对齐 `f=SYSclk/((PSCR+1)·ARR·2)`（**注意：现有代码中心对齐按 2×(ARR+1) 推导，与手册 `ARR×2` 差 1 计数 ≈1%，下一批顺手复核**）。
* **实现落点**：`crates/zl-cgen-8051/src/lower.rs` 的 `pwm_pin_map`（现在只映射 C1PS 的 P1.0/P2.0）→ 改成 `(channel, PS 编码)`；`pwm_setup` 的返回元组加 `channel`，去掉「只支持一个 PWM 外设」限制（改为「同一 PWMA 组内 hz/align 必须一致」仲裁，同组各通道共用 PSCR/ARR/CR1）；IR `PwmInit`/`PwmSetPercent`/`PwmSetRaw`/`PwmEnable`/`PwmDisable` 加 `channel`（emit 按 channel 查地址表与位掩码）；`emit_pwm_init` 拆「公共（PSCR/ARR/BKR/CR1/EAXFR/IOAUX=0）」+「每通道（PS 字节/CCMR/CCER/ENO/CCR=0）」；`PwmPair` 保持通道 1 专用。
* **坑预告**：① 现有 `emit_pwm_init` 写的是**整字节** `PWMA_PS`/`PWMA_CCER1`/`PWMA_ENO` ⇒ 多通道必须改成「读-改-写」或按通道预先合成字节；② 只有 ch1 的现有产物必须逐字节不变（缺省单通道仍走原字节序列）；③ `disable()` 的 `CLR bit` 要求 bit 可寻址端口（P1/P2/P3 可，P6 不可 ⇒ 多通道脚表要按可寻址性筛）。

### 186.7 docs 对账 + 门禁（全实跑）

- **docs**：`spec/stdlib.json` + `spec/stdlib.md`（`mode` 的 doc：中断放开）、`docs/05`（task-254 段加 task-255 补充）、`docs/17`（8051 行：中断可用）、`docs/19`（真板矩阵行：E8002 边界改为「irq_priority 但未开中断」+ task-255 证据）、`docs/22`（task-254 条目更新）、`docs/23`（**批次·一百零六补充**）；`crates/zl-mir/src/lib.rs` 与 `crates/zl-cgen-8051/src/lower.rs` 的注释。
- `gen-stdlib.py --check` ✓（23/50/116/25）、`gen-docsite.py` 重生成 + `--check` **EXIT=0**、`check-docs` ✓、`check-doc-status` ✓、`check-assertions` ✓ 2965/134、`check-packages` ✓ 145/66。
- 代码门禁：`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` = 0（23m25s）、`mcs51_build` 93、`zl-cgen-8051` 171、`zl-mir` 23。
- **如实记录**：spec 结构不变（只改 doc 文本）；C/AVR/Xtensa 对 `mode=0|2` 仍 E8002（未实现）；**真板未验证 ✗**。

## 187 批次·一百零七（**不需要真板**）：**8051 PWMA 多通道 PWM 输出（通道 1~4 正输出；Lead 亲自实现）** ✅（2026-11-16 task-256）

### 187.1 交付

`Pwm` 句柄按**引脚**映射到 STC8H PWMA 的**四个通道的正输出**（`PWM1P`~`PWM4P`），同一程序里多个 `Pwm` 句柄共享同一个 PWMA 组（**同 hz、同 align**）、各通道占空比独立。这是 §183.3 第 3 条（PWM CC1..4/触发/COM/刹车中断源）的**前置**。

### 187.2 手册事实（本批取证，全部可复核）

* **脚表**（§22.7.1 印刷 p.808；只收**正输出**且 **bit 可寻址**——`disable()` 用 `CLR bit` 拉物理低）：
  ch1 `00`⇒P1.0、`01`⇒P2.0；ch2 `00`⇒P1.2、`01`⇒P2.2；ch3 `00`⇒P1.4、`01`⇒P2.4；
  ch4 `00`⇒P1.6、`01`⇒P2.6、**`11`⇒P3.4**（ch4 是唯一 `11` 有效的通道；ch2/ch3 的 `11` 无效；P6.x 不可位寻址不收）。
* **寄存器**（XFR，访问前 `EAXFR=1`，`P_SW2.B7` §3.1.2 印刷 p.96）：
  `CCMR1/2/3/4` = **FEC8/9/A/BH**（**每通道一个独立 8 位寄存器**——不是「CCMR2 高半字节放 OC3M/OC4M」；PWM 模式 1 + 预装载 ⇒ `0x68`）；
  `CCER1` = **FECCH**（B3:B0=通道 1、**B7:B4=通道 2**）、`CCER2` = **FECDH**（B3:B0=通道 3、B7:B4=通道 4）；
  `CCR1~4` = **FED5H..FEDCH**（16 位、高字节先写、写高字节时锁影子，§22.5.1 p.794）；
  `PS` = **FEB2H**（C1PS=B1:0…C4PS=B7:6）；`ENO` = **FEB1H**（ENO1P=B0、ENO2P=B2、ENO3P=B4、ENO4P=B6）；
  **`IOAUX` = FEB3H 必须为 0**（否则 PWMxP 还要过 `BKR` 门控，§22.7.3 p.810-811）。
* **同频约束**：PWMA 是单定时器四通道（时基单元全组唯一，§22.3 p.779；§22.7.20 p.829「两组可设置不同频率」）⇒ **组内同频是 C 级推论**，但 §22.8.14 印刷 p.874-875 的四通道例程共用 `ARR=0x0800`（`CCMR1..4=0x68`、`CCR1..4=0x400/0x200/0x100/0x100`、`CCER1=CCER2=0x55`、`ENO=0xFF`）是 **A 级实测**。
* **§22.8 有官方多通道例程**（不是「无」）：§22.8.14/22.8.5/22.8.6/22.8.1/22.8.2/22.8.12；本批以 §22.8.14 为蓝本。

### 187.3 实现

* **IR**（`crates/zl-cgen-8051/src/ir.rs`）：`PwmSetPercent`/`PwmSetRaw`/`PwmEnable`/`PwmDisable` 加 `channel: u8`；新增 `PwmGroupInit { pscr, arr }`（`EAXFR`/`IOAUX`/`PSCR`/`ARR`）、`PwmChannelInit { channel, pin, ps, invert }`（脚推挽/`PS`/`CCMRx`/`CCERx`/`ENOxP`/`CCRx=0`）、`PwmStart { bkr, cr1 }`（`BKR.MOE`/`EGR.UG`/`CR1.CEN`）。
* **8051 下译**（`lower.rs`）：`pwm_pin_map` → `pwm_channel_pin`（9 个脚 → (通道, PS 编码)）；`pwm_setup` 重写为**组内仲裁**（同 hz/同 align）+ **通道分配**（一通道一句柄、同句柄复用）；**通道 1 仍发既有 `PwmInit`**（单通道程序字节不变），通道 2/3/4 发「组级 + 通道级」，`PwmStart` 在 `main` 下降译结束时补一条（有 2/3/4 才补）；`align` 标记多次出现时值必须一致（否则 E8002）；`PwmPair` 固定占通道 1，与其它句柄互斥。
* **8051 发射**（`emit.rs`）：`pwm_ch_regs(channel)` 通道→寄存器表；`pwm_xfr_rmw`（读-改-写）；`emit_pwm_group_init` / `emit_pwm_channel_init` / `emit_pwm_start`；`set/set_raw` 按通道写 `CCRx`；`enable/disable` 改为 **ENO 读-改-写**（只动本通道位）。
* **汇编/执行器**：新增 `ORL A,#imm`（`0x44`）汇编助手 + Exec8051 支持（RMW 必需）。
* **芯片包**：`packages/chip/stc/stc8h8k64u/chip.toml` 给 P1.2/P2.2/P1.4/P2.4/P1.6/P2.6/P3.4 加 `Pwm` 能力；`SOURCE §21` 写入完整脚表/寄存器表/同频约束/官方例程与证据等级。

### 187.4 证据（实跑）

* `zl-cgen-8051` **171 → 172**（`pwm_multichannel_rmw_and_channel_regs`）：断言 `IOAUX=0`、`PS`/`CCER1`/`ENO` 的**读-改-写**字节形状（`90 FE B2 E0 54 F3 44 04 F0` 等）、`CCMR2=0x68`、`CCR2=FED7/FED8`、总闸 `BKR/UG/CR1`；`Exec8051` 真跑：`PS=0x04`（C2PS=01）、`CCMR2=0x68`、`CCER1=0x10`（CC2E）、`disable` 后 ENO2P=0、`CEN=1`、`ARR=99`。
* `mcs51_build` **93 → 94**（全 94 条绿）：`mcs51_pwm_multichannel_build` 真源码 ch1（P1.0）+ ch2（P2.2）同频真构建、HEX↔bin 逐字节、上述 RMW 形状都在；边界：**同组不同 hz ⇒ E8002**、**同一通道两个句柄（ch4 的 P1.6 与 P2.6）⇒ E8002**。
* **反空转**：把 `PS` 的读-改-写换成整字节写（`74 04`）⇒ crate 测试的 RMW 断言立即红（形状断言）。
* **产物变化（如实记录）**：`enable()`/`disable()` 的程序字节与旧版不同（旧版整字节写 ENO、现在读-改-写）；**单通道 `set`/`set_raw`/`hz`/中心对齐/`PwmPair` 路径字节不变**（通道 1 仍走原 `PwmInit`）。既有 `mcs51_build` 94 条全绿、无 SHA 回归。

### 187.5 计数归一（实跑）

```
spec 23/50/116/25 ｜ check-assertions 2967/134 ｜ check-packages 145/66
zl-cgen-8051 172 ｜ mcs51_build 94 ｜ zl-mir 23
clippy --workspace --all-targets -- -D warnings = 0（17m34s）
```

### 187.6 坑 / 经验（给下一次会话）

1. **「共享字节」必须读-改-写**：`PWMA_PS`/`CCER1`/`CCER2`/`ENO` 一个字节里塞多个通道的位；多通道时写整字节会踩别的通道。为此加了 `ORL A,#imm`（0x44）——**顺带发现 Exec8051 不支持该操作码**，不补就红。
2. **`PwmInit` 不写 `IOAUX`**：单通道时靠复位值 0 侥幸成立；多通道**必须显式写 0**（否则 PWMxP 还要过 BKR 门控）⇒ 放在**通道级初始化**里写，这样「通道 1 走旧路径（不写 IOAUX）」和「多通道补 0」都成立。
3. **通道 1 的产物不变是硬约束**：单通道程序仍走既有 `PwmInit` 整条序列（含 BKR/UG/CR1），只有出现通道 2/3/4 才用「组级+通道级+末尾 `PwmStart`」——改版第一版把单通道也拆开了，字节序会变、既有 e2e 的 SHA/形状断言会红。
4. **芯片包能力表是前置**：`chip.toml` 的 `[pin.*].caps` 没 `Pwm` 时 HIR 直接 `E9010 引脚能力不符`（本次 e2e 先红在 p2_2）——加通道支持必须同步改芯片包 + `SOURCE` 事实表（check-packages 会核）。
5. **`PwmPair` 与通道 1 互斥**：通道 1 现在也可能被普通 `Pwm` 用 ⇒ `pwm_setup`/`pwm_pair_stmt` 共用一份「通道占用表」，否则两个句柄会各写一遍 CCER1/ENO。

### 187.7 未做 ✗ / 下一步

* **未做 ✗**：PWMB 通道（FEE0H 起）、**PWM 捕获/比较中断源（CC1IF..CC4IF、CC1..4 中断使能/向量）**、ch2~4 的 OCxREF 作 ADC TRGO（`Adc.trigger = PwmOc2Ref/3Ref/4Ref`，现在通道有了、TRGO 源仍未接）、`PwmPair` 的多通道/互补对扩展、DMA、真实波形时序证据、**真板 ✗**。
* **下一步**：**PWM CC1..4 中断源**（本批把「通道 2/3/4 有触发源」这个前置做完了；下一批可接 `PWMA_CCER`/`CCMR` 的 CCxIE、`PWMA_IER` 的 CC1IE..CC4IE、向量 00D3H 内的 CCxIF 分支与计数）；或补 ch2~4 的 OCxREF TRGO。
* **其余队列**（§183.3）：UART 模式 0/2 的 DMA、多通道 PWM 的 DMA/波形、f32→i32（需 i32 类型）、性能、真板。

### 187.8 docs 对账 + 门禁（全实跑）

- **docs/spec**：`spec/stdlib.json`（`Pwm.hz` config doc 加多通道同频约束与通道脚表；`Adc.trigger` 的 OC2~4Ref 说明改为「通道已实现、TRGO 源未做」）、`spec/stdlib.md`（`Pwm.hz`/`Pwm.set` 行加多通道）、`docs/05`（新增 8051 PWMA 多通道段）、`docs/17`（8051 代码生成行加 task-256）、`docs/19`（真板矩阵新增多通道判据行）、`docs/22`（新增 ✅ 条目 + 表 row 161）、`docs/23`（**批次·一百零七补充**）、芯片包 `SOURCE §21`。
- `gen-stdlib.py --check` ✓（23/50/116/25）、`gen-docsite.py` 重生成 + `--check` EXIT=0、`check-docs` ✓、`check-doc-status` ✓、`check-assertions` ✓ **2967/134**、`check-packages` ✓ 145/66。
- 代码门禁：`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` = 0（17m34s）、`zl-cgen-8051` 172、`mcs51_build` 94、`zl-mir` 23。
- **如实记录**：`enable/disable` 的程序字节变了（RMW 必需）；spec 无方法/配置增删（只改 doc 文本）；**真板未验证 ✗**。

## 188 批次·一百零八（**不需要真板**）：**8051 PWMA 比较中断（`Pwm(cc_irq = true)`；Lead 亲自实现）** ✅（2026-11-16 task-257）

### 188.1 交付

spec `Pwm.config` 新增 **`cc_irq: bool`**（缺省 false ⇒ 旧产物逐字节不变）⇒ **配置参数 50 → 51**（种类 23 / 方法 116 / 内建 25 不变；**不新增方法**——`irq_count()`/`irq_count_reset()` 在 `cc_irq = true` 时读的就是这个比较中断计数，与更新中断共用同一个 32 位计数器 `__zl_pwm_irqs`）。这是 §187.7 列的下一步：PWMA **捕获/比较（CC1..4）中断源**。

### 188.2 手册事实（本批取证，22 MB 副本；印刷页 = PDF 索引 − 21）

* `PWMA_IER` = **FEC4H**（XFR；复位 0000,0000）：B7 BIE / B6 TIE / B5 COMIE / **B4 CC4IE / B3 CC3IE / B2 CC2IE / B1 CC1IE** / B0 UIE —— §22.7.8 印刷 **p.816**（§12.4 汇总表 p.375 同）。
* `PWMA_SR1` = **FEC5H**（复位 0000,0000）：B7 BIF / B6 TIF / B5 COMIF / **B4 CC4IF / B3 CC3IF / B2 CC2IF / B1 CC1IF** / B0 UIF —— §22.7.9 印刷 **p.817**。
  **置位条件**（输出模式）：「当计数器值与比较值匹配时该位由硬件置 1，但在中心对称模式下除外」；**清除 = 由软件写 0 清**（原文「它由软件清 0」；官方例 §22.8.12 用 `PWMA_SR1 &= ~0x02` 的读-改-写）。
* `PWMA_SR2` = FEC6H：CC1OF..CC4OF（仅输入捕获、**无独立中断使能位**）⇒ 本批不用。
* **所有 PWMA 中断共用一个向量 00D3H**（序号 26、请求位 `PWMA_SR`、允许位 `PWMA_IER`；§12.3 印刷 p.373）；`IE`（A8H）**没有** PWMA 位 ⇒ 须 `EA=1` + `PWMA_IER |= CCxIE`（§12.4.1 p.377）。
* 中央对齐的张力（如实）：§22.7.9 说「中心对称模式下除外」，§22.5.7 p.799 又说「CMS 决定在向上/向下/双向置位」——两处不完全一致，且一次上/下计数可能置位两次 ⇒ **本批把 `cc_irq` 限制为边沿对齐（`align = 1`）**，中心对齐 ⇒ E8002。

### 188.3 实现

* **MIR**（`crates/zl-mir/src/lib.rs`）：读 `cc_irq`；校验（① 与 `irq = true` **互斥**——两者共用向量 00D3H 与同一计数；② 只做单路 `Pwm`，`PwmPair`/`PwmCapture` ⇒ E8002；③ 单实例）→ 注入内部标记 `pwm_cc_irq（PWM 比较中断）`。
* **8051 下译**（`lower.rs`）：预扫描标记记句柄（**通道号在 `pwm_setup` 里回填**——预扫描早于语句下译，那时还没有通道号；`pwm_setup` 里同时拒绝中心对齐）；`main` 下译结束后：声明计数槽 `__zl_pwm_irqs`、追加 `PwmCcIrqInit{channel}`、合成内部 ISR 函数 `__zl_pwm_cc_isr`（body 只有 `PwmCcIsr{channel}`）；`irq_count()` 的门槛从「必须 `irq=true`」放宽为「`irq` 或 `cc_irq`」；`irq_priority` 同理。
* **8051 发射**（`emit.rs`）：新常量 `PWM_CC_ISR_FN`；向量 00D3H 放 `LJMP isr_pwm_cc`（主代码起点同样顺延到 0xD6）；`emit_pwm_cc_irq_init`（`EAXFR=1` → `PWMA_IER |= 1<<channel` → `SETB EA`）；ISR = 保存 ACC/PSW/DPL/DPH → **读 `PWMA_SR1` → `A & ~(1<<channel)` → 写回**（写 0 清本通道，其余位写 1 不受影响）→ 32 位计数 +1 → 恢复 → `RETI`。
* **IR**：新增 `PwmCcIrqInit { channel }`、`PwmCcIsr { channel }`；`emit_stmts` 的 4 处穷尽 match 都补了分支（不需要时钟 / 不用 R@0 / 用 DPTR+A 的破坏面 / 碰 XFR）。

### 188.4 证据（实跑）

* `zl-cgen-8051` **172 → 173**（`pwm_cc_irq_init_and_isr_shape`）：`PWMA_IER` 的 `CC2IE=B2` 写（`90 FE C4 74 04 F0`）、向量 00D3H 是 `LJMP`、ISR 的读-改-写清位形状（`90 FE C5 E0 54 FB F0`）；**Exec8051 真跑**：注入 `SR1.CC2IF=1` 跑 ISR ⇒ 该位被清、`__zl_pwm_irqs` +1。
* `mcs51_build` **94 → 95**（全 95 条绿）：`mcs51_pwm_cc_irq_build` —— 真源码 `Pwm(hz = 1_000, cc_irq = true) on chip.p2_2` + `fan.set(25)` + `state.n = fan.irq_count()` 真构建、HEX↔bin 逐字节、`CC2IE`/向量/ISR 清位形状都在；边界：`irq`+`cc_irq` 同开、`align = 2` + `cc_irq`、`PwmPair` 组合都 E8002 点名。
* **反空转**：把 ISR 的清位改成「写 1 清」（`ORL A,#mask`）⇒ 形状断言 + Exec8051 断言立刻红（已实跑后恢复）。
* **产物不变边界**：不写 `cc_irq` 的程序逐字节不变（缺省 false ⇒ 不注入、不生成 ISR/计数/向量）；既有 95 条 `mcs51_build` 全绿。

### 188.5 计数归一（实跑）

```
spec 23/51/116/25 ｜ check-assertions 2969/134 ｜ check-packages 145/66
zl-cgen-8051 173 ｜ mcs51_build 95 ｜ zl-mir 23 ｜ zl-spec 4
clippy --workspace --all-targets -- -D warnings = 0（40m15s）
```

### 188.6 坑 / 经验（给下一次会话）

1. **"预扫描→需要通道号"的时序坑（第三次踩到同类）**：MIR 标记在 `main` 开头，预扫描发生在语句下译**之前**，此时 `pwm_setup` 还没跑、通道号未知 ⇒ 只能先记句柄、在 `pwm_setup` 里回填。前两批（`uart_12t`/`uart_mode`）是反方向的同一类问题。
2. **写 0 清的中断标志只能用「读-改-写」清本位**：`PWMA_SR1` 同字节里还有 UIF 等；`PWMA_SR1 = 0` 会吞掉同时刻的其它标志（官方例也只在初始化里整体清）。ISR 里必须 `A & ~(1<<ch)` 写回。
3. **对称/中心对齐的 CCxIF 语义有手册内部张力**：不猜——本批限制 `align = 1` 并如实写进 spec/doc/PROGRESS。
4. **clippy `doc_lazy_continuation` 又拦**：多行注释里以「（」「**共用**」开头的续行会被判为未缩进列表项 ⇒ 把这类 doc 每个逻辑段压成单行。

### 188.7 未做 ✗ / 下一步

* **未做 ✗**：中心对齐下的 CC 中断（CCxIF 方向有手册张力）、`PwmPair`/`PwmCapture` 的 CC 中断、CCxOF（重复捕获；无独立使能位）、**每通道独立计数**（本批单实例单计数）、真实中断时序/嵌套/排队、`PPWMA` 在 `IP2` 的确切 bit 号（印刷 p.386 表行 9 名 8 列叠印，需人工看页；本批沿用既有 `IP2/IP2H.B2`，证据等级 B）、**真板 ✗**。
* **队列剩余**（§183.3）：PWMB 中断（00DBH）、触发/COM/刹车中断源、`PwmCapture` 捕获输入、UART 模式 0/2 的 DMA、f32→i32（需 i32 类型）、性能、真板。

### 188.8 docs 对账 + 门禁（全实跑）

- **docs/spec**：`spec/stdlib.json`（`Pwm.config` 加 `cc_irq` + `irq` 互斥说明 + `irq_count` 说明）、`spec/stdlib.md`（配置表加 `cc_irq` 行 + `irq`/`irq_count` 同步）、`docs/05`（8051 PWMA 比较中断段）、`docs/17`（8051 代码生成行）、`docs/19`（真板矩阵新增判据行）、`docs/22`（✅ 条目 + 表 row 162 + 计数口径 config 51）、`docs/23`（**批次·一百零八补充**）；`crates/zl-mir/src/lib.rs`、`crates/zl-cgen-8051/src/{ir,lower,emit,lib}.rs` 注释/测试。
- `gen-stdlib.py --check` ✓（23/51/116/25）、`gen-docsite.py` 重生成 + `--check` EXIT=0、`check-docs` ✓、`check-doc-status` ✓、`check-assertions` ✓ **2969/134**、`check-packages` ✓ 145/66。
- 代码门禁：`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` = 0（40m15s）、`zl-cgen-8051` 173、`mcs51_build` 95、`zl-mir` 23、`zl-spec` 4。
- **如实记录**：spec 只加配置、方法数不变；C/AVR/Xtensa 对 `cc_irq` 只能 E8002（未实现）；**真板未验证 ✗**。

## 189 批次·一百零九（**不需要真板**）：**8051 `PwmPair.enable()` / `disable()` + `irq_count_reset()` 收口（Lead 亲自实现）** ✅（2026-11-16 task-258）

### 189.1 交付

`PwmPair` 的 `enable()` / `disable()` 在 8051 落地；`irq_count()` / `irq_count_reset()` 在 `PwmPair` 上确认可用并补测试锁定（收口 §176 的「PwmPair 取走变体排队」项）。**spec 零改动**（这三个方法 spec 里本来就有；`set_raw`/`trip`/… 仍 E8002）⇒ 种类 23 / 配置 51 / 方法 116 / 内建 25 不变。

### 189.2 语义与事实（手册）

* 8051 的 `PwmPair` = **PWMA 通道 1 的 PWM1P/PWM1N 互补对** ⇒ 输出门控就是 `PWMA_ENO` 的**两个位**：**`ENO1P = B0`、`ENO1N = B1`**（合计 `0x03`；`PWMA_ENO = FEB1H`，§22.7.2 印刷 p.809）。
* `enable()`：**读-改-写**置 `0x03`（ENO 是多通道共享字节——task-256 起同一字节里还有 `ENO2P..ENO4N`，不能整字节写）。
* `disable()`：读-改-写清 `0x03`（`A & 0xFC`），并把 **PWM1P/PWM1N 两脚拉物理低**（`CLR bit`；P1.0/P1.1 的位地址 = **90H/91H**）——与单路 `Pwm.disable()` 同口径（与 `invert` 无关、比较值保留、定时器继续跑）。
* `irq_count()`/`irq_count_reset()`：`PwmPair` 与 `Pwm` 共用 `__zl_pwm_irqs` 与向量 **00D3H**（PwmPair 的更新中断就是 PWMA 更新中断），因此 `irq_count_reset` 的读+清零路径（`CLR EA` → 4 字节读 → 清零 → `SETB EA`）对两者一致。

### 189.3 实现

* **IR**（`crates/zl-cgen-8051/src/ir.rs`）：新增 `PwmPairEnable`、`PwmPairDisable { p_pin, n_pin }`（`PwmSetPercent/PwmSetRaw` 复用既有通道 1 路径）。
* **8051 发射**（`emit.rs`）：`emit_pwm_pair_enable` = `pwm_xfr_rmw(0xFEB1, 0xFF, 0x03)`；`emit_pwm_pair_disable` = `pwm_xfr_rmw(0xFEB1, !0x03, 0)` + 两脚 `CLR bit`；4 处穷尽 match 都补了新语句（不需要时钟 / 不用 R@0 / 用 DPTR+A 的破坏面 / 碰 XFR）。
* **8051 下译**（`lower.rs` 的 `pwm_pair_stmt`）：方法门从「只 `set`」放宽到 `set`/`enable`/`disable`；`enable`/`disable` 校验无实参；**`set_raw` 仍 E8002**——spec 里 `PwmPair.set_raw` 的签名是**两个 u32**（`zl_pwm_pair_set_raw(handle, a, b)`，对应 Xtensa 的 `GENx_TSTMP_A/B`），8051 的对应语义未取证，**不猜**；`trip`/`release`/`is_tripped`/`cbc_active`/`fault_event` 同理（MCPWM fault handler 语义 vs 8051 的 BKR/MOE 刹车，未取证）。
* **测试**：crate 新增 `pwm_pair_enable_disable_shape`；e2e 新增 `mcs51_pwmpair_enable_disable_and_reset_build`。

### 189.4 证据（实跑）

* `zl-cgen-8051` **173 → 174**：断言 `enable` 读-改-写 `90 FE B1 E0 44 03 F0`、`disable` 读-改-写 `90 FE B1 E0 54 FC F0` + `C2 90`/`C2 91`（两脚拉低）；`Exec8051` 真跑：`disable` 后 `ENO=0`、`P1` 低两位为 0、`CCR` 保留 `set(77)` 的值。
* `mcs51_build` **95 → 96**（全 96 条绿）：真源码 `PwmPair(hz=1_000, dead_time_ns=1_000, irq=true)` + `drv.set(50); drv.disable(); drv.enable(); state.n = drv.irq_count_reset()` 真构建、HEX↔bin、上述形状 + `C2 AF`/`D2 AF`（计数取走的 CRL/SETB EA）都在；边界：`PwmPair.set_raw(10u32, 20u32)`、`PwmPair.trip()` 仍 E8002 点名。
* **反空转**：`enable()` 只置 `0x01`（漏 `ENO1N`）⇒ 单测立即红；恢复后绿。
* **产物不变边界**：不调用 `PwmPair.enable/disable` 的程序逐字节不变；`Pwm`/`PwmPair` 既有 96 条 e2e 全绿。**如实说明**：`PwmPair.disable` 与 `Pwm.disable` 一样是「清 ENO + 拉低引脚」，不是硬件刹车（BKR/MOE）路径。

### 189.5 计数归一（实跑）

```
spec 23/51/116/25 ｜ check-assertions 2972/134 ｜ check-packages 145/66
zl-cgen-8051 174 ｜ mcs51_build 96 ｜ zl-mir 23 ｜ zl-spec 4
clippy --workspace --all-targets -- -D warnings = 0（38m03s）
```

### 189.6 坑 / 经验

1. **spec 里同名的 `set_raw` 在不同族签名不同**：`Pwm.set_raw(u16)` vs `PwmPair.set_raw(u32, u32)`——下译器若按「同名同义」套用就会收错实参；先查 spec 签名再动手（本批因此**没做** `PwmPair.set_raw`）。
2. **共享字节的 enable/disable 必须读-改-写**：task-256 把 ENO 变成多通道共享字节后，整字节写会踩别的通道；`PwmPair` 的两个位同在 B0/B1，一起置/清即可。
3. **"已可用但没测试"的排队项**：`PwmPair.irq_count_reset` 在下译器里其实早已放行（§176 的说明是旧口径），本批用 e2e 锁定并把文档口径改准——**先探测再实现**（探查脚本 `/tmp/pp_test` 一次就确认了）。

### 189.7 未做 ✗ / 下一步

* **未做 ✗**：`PwmPair.set_raw`（两 u32 语义未取证）、`trip`/`release`/`is_tripped`/`cbc_active`/`fault_event`（刹车/故障语义未取证）、`PwmPair.hz`（spec pending）、真实死区/互补波形时序、**真板 ✗**。
* **队列**（§188.7 剩余）：PWMB 中断（00DBH）、触发/COM/刹车中断源、`PwmCapture` 捕获输入、UART 模式 0/2 DMA、f32→i32（需 i32 类型）、性能。
* **建议下一步**：`PwmCapture` 捕获输入（8051 的 CCxS=01/10/11 输入捕获 + CCxIF 已有 ISR 骨架）、或 PWM 触发/COM 中断源（`PWMA_SMCR`/`PWMA_CCMR` 的 COM 位，需取证）。

### 189.8 docs 对账 + 门禁（全实跑）

- **docs/spec**：`spec/stdlib.json`（`PwmPair.enable`/`disable` 的 doc 补 8051 口径）、`spec/stdlib.md`（两行同步）、`docs/05`（8051 PwmPair 段后新增 task-258 段）、`docs/17`（8051 代码生成行）、`docs/19`（真板矩阵新增判据行）、`docs/22`（✅ 条目 + 表 row 163）、`docs/23`（**批次·一百零九补充**）；IR/emit/lower 注释同步。
- `gen-stdlib.py --check` ✓（23/51/116/25）、`gen-docsite.py` 重生成 + `--check` EXIT=0、`check-docs` ✓、`check-doc-status` ✓、`check-assertions` ✓ **2972/134**、`check-packages` ✓ 145/66。
- 代码门禁：`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` = 0（38m03s）、`zl-cgen-8051` 174、`mcs51_build` 96、`zl-mir` 23、`zl-spec` 4。
- **如实记录**：spec 结构不变（只改 doc 文本）；**真板未验证 ✗**。

## 190 批次·一百一十（**不需要真板**）：**8051 UART1 12T 下运行期 `baud()` 修 bug（Lead 亲自实现）** ✅（2026-11-16 task-259）

### 190.1 交付（bug 修复）

`Uart.baud(f)` 在 `baud_12t = true` 的程序里**一直用 1T 公式**计算 Timer1 重装值（初始化路径 task-243 早就按 1T/12T 分两行，运行期却漏了）⇒ 写一个**小约 12 倍**的重装值：实测 `baud(9600)` @24 MHz 写 `TH1=TL1=0x64`（实际 ≈801 Bd），**静默错**。本批修 `baud_reload`：按 `self.uart_12t.contains(&1)` 选公式。

### 190.2 公式与事实

* 1T：`baud = 2^SMOD×SYSclk/(32×(256−reload))` ⇒ `div = round(SYSclk/(16×f))`；
* 12T：`baud = 2^SMOD×SYSclk/(12×32×(256−reload))` ⇒ `div = round(SYSclk/(192×f))`；
  （SMOD=1；**§16.3.6 印刷 p.555 的 Timer1 模式 2 两行**，22 MB 副本／印刷页 = PDF 索引 − 21）
* `div` 必须在 **1..=255**（Timer1 模式 2 是 8 位重装）；误差按**实际** `SYSclk/(mult×div)` 算，>2% ⇒ `E8002`（不静默）——错误信息现在会点名 `1T`/`12T` 与除数 `16`/`192`。

### 190.3 实现

* `crates/zl-cgen-8051/src/lower.rs` 的 `baud_reload(baud)`：加 `twelve = self.uart_12t.contains(&1)`，`(div, mult)` 按 12T（`+96`/`×192`）/1T（`+8`/`×16`）选；`reload = 256−div`；`actual = SYSclk/(mult×div)`；错误信息带上 1T/12T 标签。发射端 `emit_uart_set_baud` 不变（只写 `TH1/TL1`；`AUXR.T1x12` 初始化时已定死）。
* **修后实测**：12T `baud(9600)` @24 MHz ⇒ `div=13`、`TH1=TL1=0xF3`（实际 9615 Bd、0.16%）；**1T 程序产物逐字节不变**（仍 `0x64`）。

### 190.4 证据（实跑）

* **修前探针**（用旧产物实测）：12T 真源码 `Uart(baud = 62_500, baud_12t = true)` + `console.baud(9_600u32)` 的 HEX 里 `TH1/TL1 = 0x64`（= 1T 公式结果）——bug 证据。
* `mcs51_build` **96 → 97**（全 97 条绿）：`mcs51_uart_baud_12t_runtime_reload`——12T 真源码 ⇒ HEX 有 `75 8D F3`/`75 8B F3`、且**没有** `75 8D 64`；**1T 对照**程序仍写 `0x64`（产物不变）。
* 其它 96 条既有 e2e 全绿（UART/12T/中断/多通道 PWM 等不受影响）。

### 190.5 计数归一（实跑）

```
spec 23/51/116/25 ｜ check-assertions 2974/134 ｜ check-packages 145/66
zl-cgen-8051 174 ｜ mcs51_build 97 ｜ zl-mir 23 ｜ zl-spec 4
clippy --workspace --all-targets -- -D warnings = 0（本机很慢：首次全量约 1h；缓存后 12.99s）
```

### 190.6 坑 / 经验

1. **"初始化分了模式、运行期漏了"** 是典型分叉 bug：同一个量（重装值/公式）在两条路径各算一次时，改其中一条必须 grep 所有同类计算点。本批用**探针实测**（`/tmp/baud_probe` 直接跑 `zl build` 读 HEX）先证实、再修、再用 e2e 锁死。
2. **1T 产物不变的验证方式**：e2e 里加一条「1T 对照仍写 `0x64`」的断言，比只看 12T 通过更可靠。
3. 修前/修后的**双证据**：既保留 bug 的实测（`0x64`），又给出修后正确值（`0xF3`），避免"修了但不知道原来错在哪"。

### 190.7 未做 ✗ / 下一步

* **未做 ✗**：中断模式（`rx_interrupt`/`tx_interrupt`）下的 `baud()`（仍 E8002——中断路径的初始化顺序未取证）、非常量实参改速（要 u32 除法）、真板（串口波形/位宽未测）。
* **队列**（§189.7 剩余）：`PwmCapture` 捕获输入、PWM 触发/COM 中断源、PWMB 中断（00DBH）、UART 模式 0/2 的 DMA、f32→i32（需 i32 类型）、性能、真板。
* **建议下一步**：`PwmCapture` 捕获输入（CCxS=01/10/11 + 已有 CCxIF ISR 骨架）或 PWM 触发/COM 中断源（需先取 `PWMA_SMCR`/COM 位事实）。

### 190.8 docs 对账 + 门禁（全实跑）

- **docs/spec**：`spec/stdlib.json`（`Uart.baud` 方法 doc 补公式/1T·12T/修复说明）、`spec/stdlib.md`（同签名表行）、`docs/05`（8051 UART 段新增 task-259 段）、`docs/17`（8051 代码生成行）、`docs/19`（真板矩阵新增判据行）、`docs/22`（✅ 条目 + 表 row 164）、`docs/23`（**批次·一百一十补充**）；`crates/zl-cgen-8051/src/lower.rs` 注释。
- `gen-stdlib.py --check` ✓（23/51/116/25）、`gen-docsite.py` 重生成 + `--check` EXIT=0、`check-docs` ✓、`check-doc-status` ✓、`check-assertions` ✓ **2974/134**、`check-packages` ✓ 145/66。
- 代码门禁：`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` = 0（本机退化明显：前两次全量单跑卡在 `zl` crate 的 test targets >45min 无输出被 kill；改 `-p zl --tests` 跑到完（缓存后 3m37s）再全量 = 0）+`zl-cgen-8051` 174、`mcs51_build` 97、`zl-mir` 23、`zl-spec` 4。
- **如实记录**：spec 结构不变（只改 doc 文本）；**真板未验证 ✗**。

## 191 批次·一百一十一（**不需要真板**）：**8051 `Adc(irq = true)` + `read_mv()`（Lead 亲自实现）** ✅（2026-11-16 task-260）

### 191.1 交付

`Adc(irq = true)` 的程序现在可以用 `read_mv()`（毫伏换算）。修前该组合被 E8002 点名（"中断模式只存 12 位原始码；毫伏换算要切 BGV 通道、与 ISR 续转冲突"）。

**做法 = 两次分离**：
1. **初始化阶段**（`main` 开头、开中断**之前**）：做一次**轮询的 BGV（内部 1.19 V，ADC 通道 15）转换**，原始码存进隐藏槽 `__zl_adc_bgv`（u16）。
2. **运行期** `read_mv()`：只用 ISR 存的 `__zl_adc_latest` 与这份校准值换算 `mV = raw × 1190 / bgv`（`raw×1190` 用 u16→u32 乘 + `divmod_u32_by_u16` 长除；**BGV=0 或商 > 65535 ⇒ 停机 trap**，不夹取）⇒ 不切通道、不打断 ISR 续转。

* 系数 **1190 = 0x04A6**（1.19 V **标称**值，非出厂校准；`raw×1190 ≤ 4095×1190 = 4,873,050` 在 u32 内）。
* **产物不变边界**：`Adc(irq = true)` 但不用 `read_mv()` 的程序**逐字节不变**——`adc_mv_used` lazy 开关：校准槽/校准转换都不生成。

### 191.2 实现

* **IR**（`crates/zl-cgen-8051/src/ir.rs`）：新增 `AdcMvCalib { adccfg }`（轮询 BGV 校准写入隐藏槽）、`AdcReadMvIrq { dst }`（从两个槽换算）。
* **8051 发射**（`emit.rs`）：`emit_adc_mv_calib` = 复用 `emit_adc_convert(15, adccfg, __zl_adc_bgv)`；`emit_adc_read_mv_irq` = 与 `emit_adc_read_mv` 同一套数学（1190 乘 → 长除 → 商 >65535 停机 → 写 u16），只是 raw/bgv 来自槽而非现场两次转换。
* **8051 下译**（`lower.rs`）：`adc_read_mv_ir` 的 `irq` 分支从 E8002 改成置 `adc_mv_used = true` 并返回 `[AdcReadMvIrq]`；irq setup 块里按 `adc_mv_used` **声明校准槽 + 把 `AdcMvCalib` 插在 `AdcIrqInit` 之前**（顺序关键：中断一开，ISR 就会抢着续转目标通道）。
* 4 处穷尽 match 都补了两个新语句（不需要时钟 / 不用 R@0 / 用 DPTR+A 的破坏面 / 碰 XFR）。

### 191.3 证据（实跑）

* `zl-cgen-8051` **174 → 175**：`adc_irq_read_mv_computes_from_cached_bgv` —— Exec8051 真跑：`raw=1000`、`bgv=1365` ⇒ **871**（`1000×1190/1365` 截断）；机器码里 1190 的两个立即数字节都在。
* `mcs51_build` **97 → 98**（全 98 条绿）：`mcs51_adc_irq_read_mv_builds_calibration` —— 真源码 `Adc(irq = true)` + `state.mv = adc.read_mv()`：断言通道 15 校准序列（`75 BC 8F` 上电+选通道、`75 BC CF` 启动）**在** `43 A8 A0`（`IE |= EADC|EA`）**之前**；1190 立即数；ADC 向量 **002BH** 仍是 `LJMP`；HEX↔bin 逐字节。
* **反空转**：这条 e2e 的「校准在开中断之前」是顺序断言——把 `AdcMvCalib` 挪到 `AdcIrqInit` 之后会立刻红（设计上已按顺序放，且断言能抓住）。

### 191.4 计数归一（实跑）

```
spec 23/51/116/25 ｜ check-assertions 2976/134 ｜ check-packages 145/66
zl-cgen-8051 175 ｜ mcs51_build 98 ｜ zl-mir 23 ｜ zl-spec 4
clippy --workspace --all-targets -- -D warnings = 0（17m37s）
```

### 191.5 坑 / 经验

1. **"中断模式 + 需要两次转换的换算"不是不能做，而是要挪到初始化**：把依赖硬件状态（BGV）的那一步提前做一次并缓存，运行期就只剩纯算术——这样不打断 ISR 续转，也不用在 ISR 里切通道。
2. **初始化顺序是要害**：校准必须**在 `EA`/`EADC` 打开之前**；否则 ISR 可能在校准的两次转换之间抢走 `ADC_CONTR`/`ADC_FLAG`。e2e 用「字节位置比较」把顺序钉住。
3. **lazy 开关保产物不变**：新增功能一律按"用户真用了才生成"实现（`adc_mv_used`），这样既有 `Adc(irq=true)+read()` 的字节序列不受影响。

### 191.6 未做 ✗ / 下一步

* **未做 ✗**：校准只做一次 ⇒ **假定 VCC 运行期不变**（电池供电/负载跳变时会偏）；`Adc(trigger = Pwm)` 与 `continuous = true` 下的 `read_mv()` 仍 E8002；BGV 用**标称 1.19 V**（CHIPID7/8 的出厂校准值未读，±1%）；真板未验证 ✗。
* **队列**（§190.7）：`PwmCapture` 捕获输入、PWM 触发/COM 中断源、PWMB 中断（00DBH）、UART 模式 0/2 的 DMA、f32→i32（需 i32 类型）、性能、真板。
* **建议下一步**：`PwmCapture` 捕获输入（CCxS=01/10/11 + 已有 CCxIF ISR 骨架）或 PWM 触发/COM 中断源（先取 `PWMA_SMCR`/COM 位事实）。

### 191.7 docs 对账 + 门禁（全实跑）

- **docs/spec**：`spec/stdlib.json`（`AnalogIn.read_mv` doc 补 irq 模式口径与限制）、`spec/stdlib.md`（`Adc.read/read_mv` 行同步）、`docs/05`（新增 task-260 段）、`docs/17`（8051 代码生成行）、`docs/19`（真板矩阵新增判据行）、`docs/22`（✅ 条目 + 表 row 165）、`docs/23`（**批次·一百一十一补充**）；IR/emit/lower 注释。
- `gen-stdlib.py --check` ✓（23/51/116/25）、`gen-docsite.py` 重生成 + `--check` EXIT=0、`check-docs` ✓、`check-doc-status` ✓、`check-assertions` ✓ **2976/134**、`check-packages` ✓ 145/66。
- 代码门禁：`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` = 0（17m37s）、`zl-cgen-8051` 175、`mcs51_build` 98、`zl-mir` 23、`zl-spec` 4。
- **如实记录**：spec 结构不变（只改 doc 文本）；**真板未验证 ✗**。

## 192 批次·一百一十二（**不需要真板**）：**8051 `Adc(continuous = true)` + `read_mv()`（Lead 亲自实现）** ✅（2026-11-16 task-261）

### 192.1 交付

把 task-260 的「缓存 BGV 校准」口径推广到**软件续转**模式：`Adc(continuous = true)` 的程序现在也能用 `read_mv()`。

* **初始化**：在 adc 初始化序列**最前面**插一次**轮询 BGV（内部 1.19 V，通道 15）校准**（存 `__zl_adc_bgv`）——**必须在续转首次 `ADC_START` 之前**（否则校准与续转会抢 `ADC_CONTR/ADC_FLAG`）。
* **运行期** `read_mv()` = **一次续转读数**（等 FLAG → 清 → 读 `ADC_RES/ADC_RESL` → 重写 `ADC_START`）→ 同一换算 `mV = raw × 1190 / bgv`（BGV=0 或商 >65535 ⇒ 停机 trap）⇒ 不切通道、不打断续转；`read()` 的语义与字节序列不变。
* **产物不变边界**：`continuous` 但不 `read_mv()` 的程序逐字节不变（`adc_mv_used` lazy 开关）。

### 192.2 实现

* **IR**（`ir.rs`）：新增 `AdcReadMvFromRaw { raw, dst }`——把「中断模式（raw 来自 `__zl_adc_latest`）」与「续转模式（raw 来自临时槽）」统一成一条语句；旧 `AdcReadMvIrq` 保留（内部委托）。
* **8051 发射**（`emit.rs`）：`emit_adc_read_mv_irq` 改为委托 `emit_adc_read_mv_from_raw(raw_name, dst)`（与 task-260 的实现合成一个，公式/停机保护只写一份）。
* **8051 下译**（`lower.rs`）：`adc_read_mv_ir` 的 `continuous` 分支从 E8002 改成——声明校准槽（`adc_bgv_declared` 只声明一次）+ 声明临时 raw 槽 + 把 `AdcMvCalib` **`insert(0)` 到 `adc_init` 最前面** + 返回「`AdcReadContinuous` 到临时槽」+「`AdcReadMvFromRaw`」两条。
* 4 处穷尽 match 补了新语句。

### 192.3 证据（实跑）

* `zl-cgen-8051` **175 → 176**：`adc_continuous_read_mv_from_raw_slot` —— Exec8051 真跑：raw=2048、bgv=1000 ⇒ **2437**（`2048×1190/1000` 截断）。
* `mcs51_build` **98 → 99**（全 99 条绿）：`mcs51_adc_continuous_read_mv_builds_calibration` —— 真源码 `Adc(continuous = true)` + `state.mv = adc.read_mv()`：断言 BGV 校准（`75 BC 8F`）在**续转首次启动 `75 BC C0` 之前**、1190 立即数、HEX↔bin。
* **旧哨兵同步改造**：原 `mcs51_adc_continuous_read_mv_is_named`（断言「continuous + read_mv ⇒ E8002」）改成 `mcs51_adc_continuous_read_mv_supported`（断言**现在能构建**且含通道 15 校准）——这是本批唯一需要改的既有测试，如实记录语义翻转。

### 192.4 计数归一（实跑）

```
spec 23/51/116/25 ｜ check-assertions 2978/134 ｜ check-packages 145/66
zl-cgen-8051 176 ｜ mcs51_build 99 ｜ zl-mir 23
clippy --workspace --all-targets -- -D warnings = 0（12m24s）
```

### 192.5 坑 / 经验

1. **同一份「缓存校准」能服务多个模式**：中断模式与续转模式的差别只在 **raw 从哪来**（ISR 槽 vs 续转临时槽）⇒ 把换算抽成 `FromRaw` 后，两个模式共用一份公式/停机保护，新增模式成本极低。
2. **校准插入位置比"插入"本身更重要**：续转模式要求校准在 `adc_init[0]`（首次 START 之前），而中断模式要求在 `AdcIrqInit` 之前——两处都是"顺序断言"能在 e2e 里被字节位置比较抓住。
3. **语义翻转要同步旧测试**：原来断言 E8002 的哨兵必须改成"现在应成功"，否则测试语义和实现分叉（这类"旧哨兵"是特性落地时最容易漏的）。

### 192.6 未做 ✗ / 下一步

* **未做 ✗**：校准只做一次 ⇒ **假定 VCC 运行期不变**；`Adc(trigger = Pwm)` 下的 `read_mv()` 仍 E8002；BGV 用标称 1.19 V（非出厂校准，±1%）；真板未验证 ✗。
* **队列**（§191.6）：`PwmCapture` 捕获输入、PWM 触发/COM 中断源、PWMB 中断（00DBH）、UART 模式 0/2 DMA、f32→i32（需 i32 类型）、性能、真板。
* **建议下一步**：`PwmCapture` 捕获输入（CCxS=01/10/11 + 已有 CCxIF ISR 骨架）或 PWM 触发/COM 中断源（先取 `PWMA_SMCR`/COM 位事实）。

### 192.7 docs 对账 + 门禁（全实跑）

- **docs/spec**：`spec/stdlib.json`（`AnalogIn.read_mv` doc 补 continuous 口径）、`spec/stdlib.md`（`Adc.read/read_mv` 行同步）、`docs/05`（新增 task-261 段）、`docs/17`（8051 代码生成行）、`docs/19`（真板矩阵新增判据行）、`docs/22`（✅ 条目 + 表 row 166）、`docs/23`（**批次·一百一十二补充**）；IR/emit/lower 注释。
- `gen-stdlib.py --check` ✓（23/51/116/25）、`gen-docsite.py` 重生成 + `--check` EXIT=0、`check-docs` ✓、`check-doc-status` ✓、`check-assertions` ✓ **2978/134**、`check-packages` ✓ 145/66。
- 代码门禁：`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` = 0（12m24s）、`zl-cgen-8051` 176、`mcs51_build` 99、`zl-mir` 23。
- **如实记录**：spec 结构不变（只改 doc 文本）；一条既有 e2e 哨兵语义翻转（E8002 → 支持）；**真板未验证 ✗**。

## 193 批次·一百一十三（**不需要真板**）：**8051 `Adc(trigger = Pwm)` + `read_mv()`（Lead 亲自实现）** ✅（2026-11-16 task-262）

### 193.1 交付

把 task-260/261 的「缓存 BGV 校准」口径推广到**PWM 实时触发（EPWMT）** 模式：`Adc(trigger = Pwm)` 的程序现在也能用 `read_mv()`。至此 **irq / continuous / trigger=Pwm 三种 ADC 模式的 `read_mv()` 全部可用**。

* **初始化**：在 `adc_epwmt_init` **最前面**插一次**轮询 BGV（内部 1.19 V，通道 15）校准**（存 `__zl_adc_bgv`）——**必须在 `AdcInitEpwmt`（设 `ADC_CONTR` 的 `POWER|EPWMT|CHS`）之前**，即 TRGO 开始驱动转换之前。
* **运行期** `read_mv()` = **等一次 TRGO 触发的转换**（`AdcReadEpwmt`：等 `ADC_FLAG` → 清 → 读结果，**不写 `ADC_START`**、不改通道）→ 同一换算 `mV = raw × 1190 / bgv`（BGV=0 或商 >65535 ⇒ 停机 trap）。
* **产物不变边界**：`trigger = Pwm` 但不 `read_mv()` 的程序逐字节不变（`adc_mv_used` lazy）。

### 193.2 实现

* **8051 下译**（`lower.rs` 的 `adc_read_mv_ir`）：`adc_epwmt` 分支从 E8002 改成——声明校准槽（`adc_bgv_declared` 只声明一次）+ 声明临时 raw 槽 + 把 `AdcMvCalib` **`insert(0)` 到 `adc_epwmt_init` 最前面** + 返回「`AdcReadEpwmt` 到临时槽」+「`AdcReadMvFromRaw`」两条。
* 复用 task-261 新增的 `AdcReadMvFromRaw`（raw 由调用方给）与 `emit_adc_read_mv_from_raw`（公式/停机保护只写一份）⇒ 本批**零新增 IR/发射代码**，只加一个下译分支。

### 193.3 证据（实跑）

* `mcs51_build` **99 → 100**（全 100 条绿）：`mcs51_adc_pwm_trigger_read_mv_builds_calibration` —— 真源码 `Pwm(hz = 1_000)` + `Adc(trigger = Pwm)` + `state.mv = adc.read_mv()`：断言 BGV 校准（`75 BC 8F`）在 **EPWMT 初始化（`75 BC 9x` = `0x90|CHS`）之前**、1190 立即数、HEX↔bin。
* **旧哨兵同步**：`mcs51_adc_pwm_trigger_named_limits` 里原「trigger=Pwm + read_mv ⇒ E8002」的用例**删除**（特性已支持），改由新构建测试覆盖——这是本批唯一需要改的既有测试，如实记录语义翻转。
* crate 侧无新增测试（本批只加一个下译分支；换算/停机逻辑已由 task-260/261 的 crate 测试 `adc_irq_read_mv_computes_from_cached_bgv`、`adc_continuous_read_mv_from_raw_slot` 覆盖）。

### 193.4 计数归一（实跑）

```
spec 23/51/116/25 ｜ check-assertions 2979/134 ｜ check-packages 145/66
zl-cgen-8051 176 ｜ mcs51_build 100 ｜ zl-mir 23
clippy --workspace --all-targets -- -D warnings = 0（25m19s）
```

### 193.5 坑 / 经验

1. **「同一份能力，三种模式」的最后一块拼图**：三个模式的差别只有两点——**校准插到哪个初始化列表的头部**（`adc_init` / `adc_init` / `adc_epwmt_init`）与 **raw 从哪来**（ISR 槽 / 续转读数临时槽 / TRGO 读数临时槽）⇒ 有了 `AdcReadMvFromRaw` 后，第三个模式只花了一个下译分支。
2. **顺序断言仍然是要害**：EPWMT 模式下校准必须早于 `AdcInitEpwmt`（否则 ADC 已被 TRGO 驱动、`ADC_FLAG`/结果会与校准抢）；e2e 用「校准字节位置 < EPWMT 字节位置」钉住。
3. **删旧哨兵要留说明**：把「应 E8002」的用例删掉时，在测试文档注释里写明「自 task-262 起已支持，见新测试」，避免以后以为覆盖丢了。

### 193.6 未做 ✗ / 下一步

* **未做 ✗**：校准只做一次 ⇒ **假定 VCC 运行期不变**；BGV 用标称 1.19 V（非出厂校准，±1%）；真板未验证 ✗。
* **队列**（§192.6）：`PwmCapture` 捕获输入、PWM 触发/COM 中断源、PWMB 中断（00DBH）、UART 模式 0/2 DMA、f32→i32（需 i32 类型）、性能、真板。
* **建议下一步**：`PwmCapture` 捕获输入（CCxS=01/10/11 + 已有 CCxIF ISR 骨架）或 PWM 触发/COM 中断源（先取 `PWMA_SMCR`/COM 位事实）。

### 193.7 docs 对账 + 门禁（全实跑）

- **docs/spec**：`spec/stdlib.json`（`AnalogIn.read_mv` doc 补 trigger=Pwm 口径，三个模式并列）、`spec/stdlib.md`（`Adc.read/read_mv` 行同步）、`docs/05`（新增 task-262 段）、`docs/17`（8051 代码生成行）、`docs/19`（真板矩阵新增判据行）、`docs/22`（✅ 条目 + 表 row 167）、`docs/23`（**批次·一百一十三补充**）。
- `gen-stdlib.py --check` ✓（23/51/116/25）、`gen-docsite.py` 重生成 + `--check` EXIT=0、`check-docs` ✓、`check-doc-status` ✓、`check-assertions` ✓ **2979/134**、`check-packages` ✓ 145/66。
- 代码门禁：`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` = 0（25m19s）、`zl-cgen-8051` 176、`mcs51_build` 100、`zl-mir` 23。
- **如实记录**：spec 结构不变（只改 doc 文本）；一条既有 e2e 用例（E8002）删除、改由新构建测试覆盖；**真板未验证 ✗**。

## 194 批次·一百一十四（**上板验证批 · 第 1 步**）：STC8H8K64U 上板验证包已备好，**硬件不在线，待插板**（2026-11-16 task-263）

### 194.1 方向（用户拍板）

用户选择「A. 上板验证批」：把 8051 自研后端近 30 批新功能的「机器码/HEX 级证据」升级成**真板实测证据**。

### 194.2 本批实测的硬件状态

* `ZL_HOME=/tmp/zltest_home zl probe list`：13 个内置探针全部列出，但 **`devices=[]`**、`zhul/stc-usb-isp` 的 **`present=false`**；串口只有 macOS 蓝牙/调试口 ⇒ **板子当前不在线**，烧写/观察两步无法执行。
* **环境坑（已解决并写进文档）**：缺省 `ZL_HOME` 时内置探针包会物化到 `~/.zhul`，沙箱不可写 ⇒ `zl probe list` 报「内置探针包物化失败（Operation not permitted）」，连探针都看不到。用 **`ZL_HOME=<可写目录>`** 后 13 个探针正常（`stc-usb-isp`：`backend=usb-hid`、`capabilities=[flash,reset,verify]`）。

### 194.3 交付：`tools/onboard-8051.sh`（一键上板验证包）

| 固件 | 验证目标 | 判据 | 产物（已构建） |
| --- | --- | --- | --- |
| `01-blink` | 烧写链路 + GPIO 输出（无 `[clock]`，软件空转） | P3.4 LED 亮↔灭（低电平点亮；或万用表 0/3.3 V 跳变） | 126 B，SHA-256 `f6019244314b3c95888e10f99b3aee768923e1b08db5949f112d4e36f8e2c2e9` |
| `02-pwm-breath` | **PWMA 通道 4**（P3.4=PWM4P、`PS=11`）+ `set()` 扫描 | LED 亮度**连续**呼吸（不是两态跳变）；示波器 1 kHz、占空比 0..100% | 466 B，SHA-256 `11eef8e5b5426a60a3d7eb8b8581c724c54c6e3ab301f2869c08b3eacf4726a0` |

脚本做的事：建板级夹具（`[clock]` 24 MHz 为**假设值**，只影响频率精确判据、不影响"在跑"）→ 编两个固件 → **8 条产物自检** → 打印烧写命令与观察判据。自检全 OK：`EAXFR=1`、`PS` 读-改-写补 `C4PS=11`（`90 FE B2 E0 54 3F 44 C0 F0`）、`CCMR4=FECBH=0x68`、`CCER2=FECDH` 置 `CC4E`（`E0 54 0F 44 10 F0`）、`ENO4P=B6`（`E0 44 40`）、`CCR4<=FEDBH/FEDCH`、`CR1.CEN=1`。

**⚠️ 如实记录**：这两个固件**都还没烧过**（板不在线）；STC ISP 协议**没有读回** ⇒ 即使烧成功也只能靠可见行为判据；`[clock] 24 MHz` 是夹具假设（LED 亮灭/呼吸不依赖它）。

### 194.4 docs 对账

* `docs/19` 新增 **§3.10 `stc/stc8h8k64u`（8051）—— 上板验证批次已备好，待插板实测**：历史真板事实（2026-10-20 烧写 8/8 ✓、手写 blink8051 LED ✓、ZL 产物未烧 ✗）、两个固件/判据/SHA、进下载模式步骤、烧写命令、六步状态表（②✅ / ③④⑤待人工 / ⑥无读回 ❌）。
* `docs/27` §2.4 补 **`tools/onboard-8051.sh`** 用法与 **`ZL_HOME` 坑**。
* 门禁：`check-docs` ✓、`gen-docsite.py --check` EXIT=0、`build --workspace` ✓、`clippy --workspace --all-targets -- -D warnings` = 0（缓存 0.60s；本批只加 shell + docs，**零 Rust 源码变更**）、`check-assertions` 2979/134 ✓、`check-doc-status` ✓、`check-packages` 145/66 ✓。

### 194.5 下一步（需要用户动手）

1. 插上 STC8H8K64U 板（板载 USB，不用 USB-TTL）。
2. **P3.2 短接 GND → 重新插拔 USB（重新上电）→ 松开 P3.2** ⇒ 板子枚举成 HID `USB-ISP`。
3. 回我一句"插好了"；我先跑 `zl probe list` 确认 `stc-usb-isp present=true`，然后执行脚本打印的两条烧写命令，逐帧记录烧写结果，再按 ①/② 判据把 `docs/19 §3.10` 的 ③④⑤ 从「待人工」改成实测结果（成功=✅ / 失败=✗ 并写清现象）。

## 195 批次·一百一十五：**方向切换——真板验证拆成独立待办；仿真验证在 zhul-simulation 落地（MCS-51/STC8H）**（2026-11-16 task-264/265）

### 195.1 用户决定（本批的方向）

1. **真板验证拆成独立待办文件**，现阶段不做真板：新增 `docs/28-8051上板验证待办.md`（T1–T9，每项含固件/命令/判据/对应zhul能力/回填规则；`docs/19 §3.10` 收敛成状态摘要 + 指向 §28；`docs/README.md` 索引补 28）。
2. **现阶段用仿真验证，并完成仿真系统内容**：在 zhul-simulation 里新增 **MCS-51（8051）+ STC8H8K64U 最小外设模型**，直接吃 zhul 8051 后端产物。
3. **命名统一**：不再叫「烛龙」，一律 **zhul**；顺带清掉 zhul-simulation 里残留的 `zhulong`/`yz` 旧前缀。

### 195.2 zhul-simulation：新增 `crates/zs-mcs51`（真实 zhul 固件在仿真里跑通）

| 项 | 实现 / 证据 |
| --- | --- |
| 镜像装载 | 复用 `zs-core::image`（Intel HEX/SREC/ELF/BIN）；越界报 `E-Y1005` |
| 地址空间 | CODE 64 KiB / IRAM 256 B（STC8H）/ SFR 0x80..0xFF / XDATA 8 KiB / **XFR `FEC0H` 段**；XFR 访问必须 `EAXFR=1`（`P_SW2.B7`，未开 ⇒ `E-Y1011`，与手册 §3.1.2 p.96 一致） |
| 指令核 | MCS-51 子集（MOV/MOVX/ADD·ADDC·SUBB/ANL·ORL/INC·DEC/位操作/CJNE/DJNZ/JC·JNC·JZ·JNZ/JB·JNB·JBC/SJMP/LJMP/LCALL/RET/PUSH·POP/移位/DPTR）；未实现编码 ⇒ `E-Y1021` 点名操作码与 PC |
| GPIO | 输出锁存变化 ⇒ `Pin` 事件（端口写与位操作都覆盖） |
| PWMA（STC8H） | `FEB1H..FEDEH` 寄存器镜像；写 `EGR.UG` 时按 CCMR/CCER/ARR/CCR 产出 `PwmDuty`（千分比）事件 |
| **真实固件受测** | `tests/e2e.rs` 5 条全绿：① `01-blink.hex` ⇒ P3.4 引脚事件 ≥3 次且交替；② `02-pwm-breath.hex` ⇒ 通道 4 占空比扫到 0..100%、`ARR=99`/`PSCR=239`/`ENO4P`/`CR1.CEN`；③ XFR 无 EAXFR 显式报错；④ 未实现操作码显式报错；⑤ ADD/SUBB 进位/借位语义 |
| 夹具 | `crates/zs-mcs51/tests/fixtures/` 直接放 zhul `tools/onboard-8051.sh` 产出的 HEX（附 SHA-256 与再生成命令，见该目录 README） |

**zhul-simulation 门禁（全实跑）**：`cargo test --workspace` **278 个测试全绿**（273 旧 + 5 新）；`cargo clippy --workspace --all-targets -- -D warnings` = **0**；`tools/check-docs.py` **28 篇文档通过**；`tools/check-spec.py` **58 文件 / 7 包 / 8 条 e2e 通过**。

### 195.3 zhul-simulation 命名/陈旧引用清理（**之前门禁是红的，本批修绿**）

* `zhulong` → `zhul`：5 个 e2e 目录（`t1-boot-zhul-firmware`、`t1-zhul-{uart-text,uart-rx,spi-jedec,i2c-ds3231}`）、`tools/survey-zhulong.sh` → `survey-zhul.sh`、脚本里的 `ZHULONG_DIR`/`../zhulong` → `ZHUL_DIR`/`../zhul`（**默认路径原来指向不存在的兄弟目录**）；
* `yz` 前缀 → `zs`：`spec/schema/yz-project.schema.json` → `zs-project.schema.json`（**文档链接 5 处因此修好**）、`tests/circuit/led-blink.yz.yaml` → `.zs.yaml`、`crates/zs-net/src/bin/yz-model-diode.rs` → `zs-model-diode.rs`、`CARGO_BIN_EXE_yz` → `CARGO_BIN_EXE_zs`（zs-cli 测试能编译了）；
* `assert.yz.yaml` → `assert.zs.yaml`（8 个 e2e 用例；case.yaml 里本来就写 `.zs.yaml`，**check-spec 之前因此红**）；
* 文档里 `../../zhul-simulation/...` → `../../zhul/...`（跨仓链接原来指向错仓，5 处）；
* **修掉 3 个非法 Rust 标识符**（历史批量替换把 `zhul` 换成了 `zhul-simulation`，产生 `fn zhul-simulation_firmware_elf()` 这种**编译不过**的代码）→ `zhul_firmware_elf` 等；
* `.yzpkg` → `.zspkg`（文档/规范化名，14 份文档）。

**结果**：zhul-simulation 的 `check-docs` / `check-spec` / `cargo test --workspace` / `clippy` 从**红**变**全绿**。

### 195.4 zhul 侧对账

* 新增 `docs/28-8051上板验证待办.md`（真板唯一待办入口）+ `docs/README.md` 索引 + `docs/19 §3.10` 收敛；
* `docs/22` 与 `PROGRESS.md` 里的「烛龙」→「zhul」（3 处）；
* 门禁：`check-docs` ✓、`gen-docsite --check` ✓（**31 篇**设计文档）、`check-doc-status` ✓、`check-assertions` 2979/134 ✓。
* 本批 **zhul 仓库零 Rust 源码改动** ⇒ 未重跑 zhul 的 build/clippy（上一批全绿，且本批未触碰 `crates/`）。

### 195.5 下一步（仿真系统内容，按优先级）

1. **`zs-mcs51` 扩到「能跑整份固件」**：补中断派发（IE/IP/向量 0003H/000BH/0023H…）、Timer0/Timer1 定时与重装、UART1 发送事件（`UartTx`，让 `write`/`write_line` 可断言）、ADC 转换模型；目标是 zhul 现有 8051 e2e 固件（PWM 中断/比较中断/ADC 三模式/UART 12T）都能在仿真里断言。
2. **接到 `zs` CLI**：`zs run --core mcs51 <hex>` 或按芯片型号自动选核，走统一的 case.yaml/trace/断言管道。
3. **与 `zs-net` 打通**：引脚电平 → 节点电压（复用 `PinEnv` 思路），让 T2 的 LED 亮度/电流判据在仿真里可断言。
4. 后续再按 `docs/28` 上真板逐条对照（T1–T9）。

## 196 批次·一百一十六（**仿真系统内容·第 2 片**）：zs-mcs51 补 **UART1 发送事件 + Timer0 中断/虚拟时间**（2026-11-16 task-266）

### 196.1 本片新增（zhul-simulation `crates/zs-mcs51`）

| 能力 | 实现 | 证据（`cargo test -p zs-mcs51`） |
| --- | --- | --- |
| **UART1 发送字节可观测** | 写 `SBUF(99H)` ⇒ 记 `UartTx` 事件 + 硬件语义置 `SCON.TI(99H)`（否则 zhul 的「MOV SBUF,A → 有界等 TI → CLR TI」会在等待循环里耗尽重试）；`Report::uart_text()` 直接给文本 | `uart_write_text_is_observable`：zhul 固件（`Uart(baud=115_200)` + `console.write("ZL8051\r\n")`）⇒ **8 条 `UartTx`、文本逐字节相等** |
| **Timer0 中断 + 虚拟时间** | STC8H **Timer0 模式 0（16 位自动重装）+ 1T** 模型：`TR0(8CH)` 起按 SYSclk 计数（1 机器周期 = 12 时钟）、溢出按 `TH0:TL0(8CH/8AH)` 重装并置 `TF0(8DH)`；run 循环在指令边界派发 **一层**中断（`EA(0xAF)`/`ET0(0xA9)` + 向量 **000BH**，响应时清 `TF0`，`RETI` 退层）；新增近似**机器周期表**与 `Config.max_cycles`/`clock_hz`、`Report.clock_cycles`/`virtual_us()`；`SJMP $` 空转在中断固件里不再被当"停机"（`Config.stop_on_self_jump=false`） | `timer_every_1ms_toggles_p3_4`：zhul `every 1ms { led.toggle() }` 固件（重装 `A240H`）⇒ **5 ms 内 P3.4 翻转 4..=6 次、虚拟时间 ≈5 ms** |

**夹具**（都来自 zhul 真构建，带 SHA-256 与再生成命令）：`03-uart-text.hex`（427 B）、`04-timer-every.hex`（80 B）。连同前一片，`zs-mcs51` 现在 **4 个真实 zhul 固件跑通**。

### 196.2 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **275 个测试全绿**（268 旧 + 7 zs-mcs51）；`cargo clippy --workspace --all-targets -- -D warnings` = **0**；`tools/check-docs.py`（28 篇）✓；`tools/check-spec.py`（58 文件 / 7 包 / 8 e2e）✓。
* zhul：本批只改 `docs/28`（T9 证据）+ 本文件；`check-docs` ✓（无 Rust 改动，未重跑 build/clippy）。
* **如实边界**：UART 只建模「写 SBUF = 发完」，**无波特率/逐位时序/TXD 波形**；中断只有一层、不建模优先级/嵌套；Timer0 周期表是**近似**；ADC/ PWMA 中断（00D3H）/ UART 接收（RI）仍未做 ⇒ 仿真级，不等于硅上。

### 196.3 下一步（goal 仍 active）

1. **PWMA 更新中断（00D3H）/ ADC 完成中断（002BH）派发** + 定时器作为通用时基（把 `zs-mcs51` 扩到 zhul 的 PWM 中断/比较中断/ADC 三模式固件）。
2. **接 `zs` CLI**：按芯片型号选核，走统一 `case.yaml`/trace/断言管道（现在只有库 API）。
3. **与 `zs-net` 打通**：引脚电平 → 节点电压（LED 亮度/电流判据）。

## 197 批次·一百一十七（**仿真系统内容·第 3 片**）：zs-mcs51 补 **ADC 完成中断（002BH）**；仿真反过来抓到 zhul 两个缺陷（2026-11-16 task-267/268）

### 197.1 本片新增（zhul-simulation `crates/zs-mcs51`）

| 能力 | 实现 | 证据 |
| --- | --- | --- |
| **12 位 ADC 模型** | `ADC_CONTR(BCH)` 的 `START(B6)` ⇒ `conv_cycles`(30) 周期后置 `FLAG(B5)` + 右对齐写 `ADC_RES(BDH)`/`ADC_RESL(BEH)`；`START` 硬件自动清、`FLAG` 软件清（§19.1.1 p.678）；每通道原始码可编程（ch15=1365 ⇒ VCC≈3.57 V，其它=2048） | `adc_irq_read_and_read_mv_set_gpio_flags` |
| **ADC 完成中断派发** | `EA` 且 `EADC(IE.B5)` 且 `ADC_FLAG` ⇒ 向量 **002BH**（只有一层、不嵌套；FLAG 由 ISR 软件清） | 同上：真固件 `read()` 等到就绪、raw=2048（P1.2 置高） |
| CPU 指令补齐 | **MUL AB / DIV AB / SWAP A / XRL 全家（A,dir / A,#imm / A,@Ri / A,Rn / direct,A / direct,#imm / 0x66/67/68-6F 等）**；**ACC(E0H)/PSW(D0H) 的 SFR 影子同步**（zhul 用 `JNB ACC.5,rel` 轮询 ADC_FLAG，修复前影子从不同步 ⇒ 轮询永远看不到标志） | 全部 8 条测试绿 |
| 时间/中断 | 沿用第 2 片的机器周期表与一层中断派发；ADC 中断与 Timer0 同层，ADC 优先 | —— |

### 197.2 仿真**反过来抓到 zhul 的两个缺陷**（这是本片最大价值）

1. **`Adc(irq = true)` 同一句柄连续调用两个方法被误报 E8002**（task-267，已修）：
   固件 `let raw = adc.read(); let mv = adc.read_mv()` ⇒ zhul 报「多个 ADC 配了 `irq`」。
   根因：`adc_setup` 里只判 `adc_irq_setup.is_some()`，不看句柄名 ⇒ 同句柄第二个方法被当成"另一个 ADC"。
   修复：新增 `adc_irq_handle: Option<String>`，**同句柄放行、不同句柄才 E8002**。
   回归测试：`mcs51_build` 新增 `mcs51_adc_irq_same_handle_multi_methods_build`（**100 → 101 条**）。
2. **irq 模式 `read_mv()` 不等待新样本**（已知限制，未改语义）：`AdcReadMvIrq` 直接读 `__zl_adc_latest`；
   初始化后的**第一次**读取可能拿到 0（stale）——仿真里先 `read()`（等就绪）再 `read_mv()` 复现了这一点。
   已写进夹具注释与 `docs/28` T5；是否改成"等就绪再换算"需要单独批次定语义。

### 197.3 未解偏差（如实 ⏳，下一轮定位）

同一固件里 `raw=2048`、`bgv=1365` 都对，但 `read_mv()` 的输出是 **2048**（等价于"除以 1190"）而不是 **1785**；
zhul 侧 `zl-cgen-8051` 的 Exec8051 单测（`adc_irq_read_mv_computes_from_cached_bgv`）同路径得到 871 ✓
⇒ 疑点：长除期间被 ADC 中断（每 ~41 步一次）交错、或临时槽 `$t` 与 `__zl_adc_bgv` 分配重叠。
本批先把**能确定的部分**钉住（中断派发、`read()` 就绪/新鲜样本、raw 正确），偏差记在
zhul-simulation `docs/25` M11 与 `docs/23` §8，下一轮查（优先写最小复现：固定 raw/bgv 的纯算术程序）。

### 197.4 夹具与门禁（全实跑）

* 夹具：`05-adc-irq-mv.hex`（483 B，SHA-256 `d38a4a78…`；固件 = `Adc(irq=true)` + `read()` + `read_mv()`，判据分别点亮 P1.2/P1.3）。
* zhul-simulation：`cargo test --workspace` **276 个全绿**（268 旧 + 8 zs-mcs51）；`clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（58 文件/7 包/8 e2e）✓。
* zhul：`zl-cgen-8051` **176** ✓；`mcs51_build` **101** ✓；`build --workspace` ✓；`clippy --workspace --all-targets -D warnings` = **0（18m08s）**；`check-docs` ✓；`check-assertions` **2981/134** ✓。
* **改造旧测试**：无（ADC 相关既有 e2e 全部保持绿）。

### 197.5 下一步（goal 仍 active）

1. **定位 `read_mv` 偏差**（最小复现：固定 raw/bgv 的纯算术固件，不经中断）；
2. **PWMA 更新中断（00D3H）派发**（PWM 中断/比较中断固件：ISR 里翻转空闲脚，断言频率）；
3. **接 `zs` CLI**（按芯片型号选核，走 `case.yaml`/trace/断言管道）；
4. **与 `zs-net` 打通**（引脚电平 → 节点电压）。

## 198 批次·一百一十八（**仿真系统内容·第 4 片**）：修掉仿真器 ACC/PSW 影子 bug（`read_mv` 偏差根因）+ 补 **PWMA 更新中断（00D3H）**（2026-11-16 task-269）

### 198.1 定位并修复：上一轮 ⏳ 的 `read_mv` 偏差（**根因在仿真器**）

* **现象**：真固件 `read()` 得到 raw=2048、`__zl_adc_bgv`=1365 都对，但 `read_mv()` 输出 2048（等价"除以 1190"）而不是 1785。
* **定位**：用一次性 ADC 中断（只派发一次）复现 ⇒ 结果正确 1785 ⇒ 确认是**中断干扰**。再看 ISR：
  `PUSH ACC/PSW … POP PSW … POP ACC`。仿真器原来的做法是**每条指令结束都把 CPU 的 A/PSW 回写 SFR 影子**
  ⇒ `POP PSW` 恢复的 CY 被旧值覆盖 ⇒ 长除的借位链断裂 ⇒ 商错。
* **修法**：新增 `Bus::sfr_wrote_acc/psf_wrote_psw` 标记；指令**真的写过** ACC(E0H)/PSW(D0H) 影子
  （`POP ACC`/`POP PSW`/`CLR PSW.x` 这类直接寻址/位操作）时才以影子为准，否则以 CPU 寄存器为准。
* **验证**：`adc_irq_read_and_read_mv_set_gpio_flags` 现在 **P1.2（raw==2048）与 P1.3（mv==1785）都置高**。

### 198.2 新增：PWMA 更新中断（向量 00D3H）

* 模型：`PWMA_EGR(FEC7H).UG=B0` ⇒ 置 `PWMA_SR1(FEC5H).UIF=B0`（§22.7.9 p.817「由软件清 0」）；
  `PWMA_IER(FEC4H).UIE=B0` + `EA` ⇒ 派发向量 **00D3H**（与 ADC/Timer0 同层，优先级最低）。
* 夹具 `06-pwm-irq.hex`（518 B，SHA-256 `26595a5a…`）：zhul 固件 `Pwm(hz=1_000, irq=true)`，每轮两次
  `pwm.set()`（两次 `EGR.UG`）⇒ 合成 ISR 把 `__zl_pwm_irqs` 加一；`irq_count() ≥ 3` 时点亮 P1.2。
* 断言：P1.2 高 + `PWMA_IER(FEC4H)` 的 UIE 写入存在（`pwm_irq_count_reaches_three_and_sets_pin`）。

### 198.3 计数/门禁（全实跑）

* `zs-mcs51` **8 → 9** 条测试；zhul-simulation 全量 **277 个测试全绿**（268 旧 + 9）；`clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（58 文件/7 包/8 e2e）✓。
* zhul 本批**零源码改动**（只更新 `docs/28` T3/T5 的仿真状态）；`check-docs` ✓；上一批的 `zl-cgen-8051` 176 / `mcs51_build` 101 / clippy 0 仍然有效。
* 备份：`/tmp/bk_20261116x/`。

### 198.4 下一步（goal 仍 active）

1. **接 `zs` CLI**（`zs run --core mcs51 <hex>` 或按芯片型号自动选核；走统一 case.yaml/trace/断言管道）；
2. **与 `zs-net` 打通**（引脚电平 → 节点电压；LED 亮度/电流判据）；
3. UART 接收（RI）/ PWMB 中断（00DBH）/ PWMA 比较中断（`cc_irq`）；
4. 之后是 AVR/Xtensa 的核。

## 199 批次·一百一十九（**仿真系统内容·第 5 片**）：接上 `zs` CLI（`zs mcs51`）+ 统一 trace 事件（2026-11-16 task-270）

### 199.1 交付：`zs mcs51` 子命令（zhul-simulation）

* **`zs mcs51 <hex> [--steps N] [--cycles N] [--clock-hz N] [--trace-out PATH] [--json] [--idle-loop]`**：
  吃 zhul 自研 8051 后端产物，输出**与其它核一致的 trace JSONL**；退出码 0 正常 / 1 故障 / 2 参数错误。
* **统一 trace schema 补一类事件**：`TraceEvent::Pin { t_us, port, pin, high }` ⇒ JSON
  `{"t_us":…,"kind":"pin","port":3,"pin":4,"level":"high"}`。8051 的 `Pn.m` 用**数字端口**（断言写
  `pin:P3.4=high`），避免与 STM32 的字母端口 `PA5` 混淆；`case.rs` 已把它接进断言事件表。
* **时间戳**：`zs-mcs51` 的 `Event` 全部带 `t_us`（机器周期×12/clock_hz），所以 trace 有真实虚拟时间。
* **映射**：`Pin→pin`、`PwmDuty→pwm_duty`（`timer="PWMA"`、`period=1000`、`compare=千分比`）、
  UART 字节攒行→`uart_line`、末尾 `run_stop`+`summary`；`XfrWrite` 是 8051 特有事件，留在库 API 里断言。

### 199.2 验证（实跑）

```
$ zs mcs51 crates/zs-mcs51/tests/fixtures/01-blink.hex --steps 3000000 | grep '"kind":"pin"'
{"t_us":3,"kind":"pin","port":3,"pin":4,"level":"high"}
{"t_us":465015,"kind":"pin","port":3,"pin":4,"level":"low"}
{"t_us":930027,"kind":"pin","port":3,"pin":4,"level":"high"}
$ zs mcs51 …/03-uart-text.hex | grep uart_line
{"t_us":46,"kind":"uart_line","port":"UART1","text":"ZL8051","partial":false}
$ zs mcs51 …/05-adc-irq-mv.hex --idle-loop | grep '"kind":"pin"'
{"t_us":26423,"kind":"pin","port":1,"pin":2,"level":"high"}
{"t_us":26442,"kind":"pin","port":1,"pin":3,"level":"high"}
```
* zs-cli 新增进程级测试 `mcs51_subcommand_emits_unified_trace`（UART 行 / P3.4 引脚事件 / 缺文件退出码 1）。
* zhul `docs/28` 新增 **§4 仿真先行的跑法**：T1/T2/T3/T5/T6 对应的 6 条 `zs mcs51` 命令。

### 199.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **278 个全绿**（268 旧 + 9 zs-mcs51 + 1 zs-cli 新测）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（58 文件/7 包/8 e2e）✓。
* zhul：只改 `docs/28`（+§4 跑法）+ 本文件；`check-docs` ✓；无 Rust 改动（上一批 176/101/clippy 0 仍有效）。
* 备份：`/tmp/bk_20261116y/`。

### 199.4 下一步（goal 仍 active）

1. **`zs test` 走 `case.yaml` 选核**（现在 trace 事件已统一，缺"按 mcu 型号选核 + 用例断言"这一层）；
2. **与 `zs-net` 打通**（引脚电平 → 节点电压；LED 亮度/电流判据）；
3. UART 接收（RI）/ PWMA 比较中断（`cc_irq`）/ PWMB（00DBH）；
4. 之后是 AVR / Xtensa 的核。

## 200 批次·一百二十（**仿真系统内容·第 6 片**）：`zs test` 按 MCU 型号选核 —— 8051 进入统一 `case.yaml`/trace/断言管道（2026-11-16 task-271）

### 200.1 交付（zhul-simulation）

* **按型号选核**：`zs test` 读 `case.yaml` 的 `circuit.config.mcu.model`——
  `st.stm32f103c8t6` ⇒ ARMv7-M（原路径）；**`stc/stc8h8k64u` ⇒ MCS-51 核**（虚拟时间上限 → 机器周期，
  `SJMP $` 按"空转等中断"处理）。`inject[]` / `circuit.cosim` 在 8051 路径上**显式报错**（不静默忽略）。
* **新 E2E 用例** `tests/e2e/t1-mcs51-blink/`（image 126 B 的 zhul 真产物 + `circuit.net.yaml` +
  `expect/assert.zs.yaml` + 固化 `expect/trace.jsonl`）：断言 `pin:P3.4=high` / `pin:P3.4=low`（交替翻转）。
* **统一事实层**：`RunFacts::from_trace(...)` 让 8051 与 ARM 共用同一套断言求值；`TraceEvent::Pin`
  （数字端口）接进事件白名单（`pin`）。
* **口径变更（要记住）**：`case.yaml` 的 `circuit.config.mcu.model`/`clock_hz` 现在**必填**（不猜默认值）；
  两条老的最小用例测试已补上该字段。`check-spec` 允许 `cycle_budget`/`step_budget` 作为"预算用尽"收尾
  （非电路核没有 solver 事件），否则 8051 的期望 trace 会被误判为"缺关键事件"。

### 200.2 验证（实跑）

```
$ zs test tests/e2e/t1-mcs51-blink/case.yaml
✓  1612898 条指令 / 1000000 µs / 停止 cycle_budget
   1. event_sequence ✓ 事件序列按序出现：pin:P3.4=high
   2. event_sequence ✓ pin:P3.4=high → pin:P3.4=low
结论：1 条用例，1 通过，0 失败
$ zs test          # 全量（既有 8 条 + 8051 1 条）
结论：9 条用例，9 通过，0 失败
```

### 200.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **279 个全绿**（268 旧 + 9 zs-mcs51 + 2 zs-cli mcs51 进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（60 文件/7 包/9 e2e）✓。
* zhul：只改 `docs/28`（§4 加 `zs test` 跑法）+ 本文件；`check-docs` ✓；无 Rust 改动。
* 备份：`/tmp/bk_20261116z/`。

### 200.4 下一步（goal 仍 active）

1. **与 `zs-net` 打通**：8051 引脚事件 → 网表求解（LED 亮度/电流判据），把 `circuit.cosim` 在 8051 路径上打开；
2. UART 接收（RI）/ PWMA 比较中断（`cc_irq`）/ PWMB（00DBH）；
3. AVR / Xtensa 的核（先 AVR：zhul 有 AVR 后端产物）。

## 201 批次·一百二十一（**仿真系统内容·第 7 片**）：8051 与 `zs-net` **电气联合仿真**打通（2026-11-16 task-272）

### 201.1 交付（zhul-simulation）

* **`zs-mcs51::PinEnv` 接缝**（依赖倒置：不依赖 `zs-net`）：`drive(port,bit,high)` / `poll(t_us)` / `solves()`；
  新增 `run_image_with_env(image, cfg, Option<&mut dyn PinEnv>)`，`run_image` 委托给它的 `None` 版本。
* **`zs-cli` 的 `CircuitEnv` 实现 `zs_mcs51::PinEnv`**：8051 引脚口径 `P3.4`（数字端口+点），
  驱动电平直接映射 `Drive::PushPullHigh/Low` 并在变化时求解；`zs test` 的 MCS-51 路径
  现在**支持 `circuit.cosim: true`**（不再是"显式报错"），把解出来的 `CircuitFacts` 塞进断言事实。
* **新 E2E 用例 `tests/e2e/t1-mcs51-cosim-led/`**（固件 78 B + 330Ω LED 支路网表）：
  断言 ① `pin:P3.4=low`（固件事件）② **电路解出的** P3.4 = **0.232394 V / low**
  ③ `R_led.current_a = 0.009296`（≈(3.3−0.23)/330）。
  **如实边界**：求解器把推挽输出建成有导通电阻的 MOS（不是理想 0 Ω），所以是 0.23 V/9.3 mA 而不是 0 V/10 mA。
* **8051 输入读回仍未建模**：`PinEnv::poll` 返回空；总线侧已留 `pin_readback` 槽位（读 `Pn` 暂仍读锁存，
  等 STC8H 读-改-写/准双向口语义单独立项）。

### 201.2 联调中发现并修掉的真板事实偏差

* **端口复位值**：STC8H 的 `P0..P7` 上电口锁存 = **0xFF**（准双向口），而仿真原来初始化成 0
  ⇒ 固件第一次 `CLR P3.4`（`led.low()`）**不产生引脚事件**（值没变），联合仿真直接看不到驱动。
  修法：`port_latch` 与端口 SFR 影子都按 0xFF 初始化（`direct[0x80/0x90/…]`）。
* 连带的夹具修正（更贴近真机）：`05-adc-irq-mv` / `06-pwm-irq` 固件改为**先把判据脚拉低再拉高**；
  `t1-mcs51-blink` 断言顺序改为 `low → high`（上电即高，第一次 CPL 是点亮），固化 trace 已重生成。

### 201.3 验证（实跑）

```
$ zs test tests/e2e/t1-mcs51-cosim-led/case.yaml
✓ 201 条指令 / 200 µs / 停止 cycle_budget / 电路求解 1 次
  1. event_sequence ✓ pin:P3.4=low
  2. pin_electrical ✓ 引脚 P3.4：0.232394 V / low（解出来的，不是固件意图）
  3. observable     ✓ R_led.current_a = 0.009296（允许 [0.009, 0.0096]）
结论：1 条用例，1 通过，0 失败

$ zs test      # 全量
结论：10 条用例，10 通过，0 失败
```

### 201.4 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **280 个全绿**（268 旧 + 9 zs-mcs51 + 3 zs-cli MCS-51 进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（62 文件/7 包/**10 e2e**）✓。
* zhul：只改 `docs/28`（T2 仿真先行 + §4 联合仿真跑法）+ 本文件；`check-docs` ✓；无 Rust 改动。
* 备份：`/tmp/bk_20261117a/`。

### 201.5 下一步（goal 仍 active）

1. **UART 接收（RI）** / PWMA 比较中断（`cc_irq`）/ PWMB（00DBH）——把"中断全覆盖"补完整；
2. **AVR 核**（zhul 有 AVR 后端产物：先装载+基本 IO，再中断/定时器）；
3. 8051 输入读回（准双向口语义）——联合仿真双向闭环的最后一环；
4. 真板验证按 `docs/28` T1–T9 后续跟进。

## 202 批次·一百二十二（**仿真系统内容·第 8 片**）：8051 **UART1 接收（RI 轮询）**——串口收发双向打通（2026-11-16 task-273）

### 202.1 交付（zhul-simulation）

* **接收模型**：`SBUF(99H)` 的**收/发是两个物理寄存器**（同地址）：写 = 发（记 `UartTx` + 置 TI），
  读 = 收（返回接收字节 + 清 RI）。`Config.uart_rx` / CLI `--uart-rx <文本>` / `case.yaml` 的
  `run.uart_rx` 把"外部世界发来的字节"按 FIFO 装进接收侧并置 `SCON.RI`；
  **只在固件读过 `SCON`（在轮询）时才投递**，否则初始化阶段写 SCON 清 RI 会把还没读的字节挤掉。
* **新 E2E 用例** `tests/e2e/t1-mcs51-uart-rx/`：真固件 `match console.read()`（`JNB RI` → 读 `SBUF`
  → 软件清 RI）回显十进制；注入 `AB` ⇒ 断言 `uart_line:UART1:GOT 65` / `GOT 66` 两行。
* **联调抓到两个真机语义（都是仿真器缺陷）**：
  1. **收发同一变量**：打印换行符的 TX 写（`MOV SBUF,#0A`）会覆盖还没被读的接收字节
     （第二个回显读到了 `0x0A`）⇒ 拆成 `sbuf_rx` 与 TX 值两个槽。
  2. **连发相同字节被吞**：`write_direct` 的"值没变就早退"让第二个 `'6'` 不产生 TX 事件、也不置 TI
     （固件白等一轮超时）⇒ SBUF 写处理提到早退之前。
* **如实边界**：不建模波特率/逐位时序，也**不建模 UART 接收中断**（`ES/RI` 中断路径仍未接，固件走轮询）。

### 202.2 验证（实跑）

```
$ zs test tests/e2e/t1-mcs51-uart-rx/case.yaml
✓ 27556 条指令 / 20000 µs / 停止 cycle_budget
  1. event_sequence ✓ uart_line:UART1:GOT 65 → uart_line:UART1:GOT 66
结论：1 条用例，1 通过，0 失败

$ zs test      # 全量
结论：11 条用例，11 通过，0 失败
```

### 202.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **282 个全绿**（268 旧 + 10 zs-mcs51 + 4 zs-cli MCS-51 进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（64 文件/7 包/**11 e2e**）✓。
* zhul：只改 `docs/28`（T6 仿真先行 + 跑法）+ 本文件；`check-docs` ✓；无 Rust 改动。
* 备份：`/tmp/bk_20261117b/`。

### 202.4 下一步（goal 仍 active）

1. **UART 接收中断（RI/ES）**、PWMA 比较中断（`cc_irq`）、PWMB（00DBH）——把"中断全覆盖"补完；
2. **AVR 核（`zs-avr`）**：zhul 已有 `zl-cgen-avr` 产物与 `zl-avr-sim` 参考实现，下一步按"独立实现"重建到 `zhul-simulation`；
3. 8051 输入读回（准双向口语义）——联合仿真双向闭环；
4. 真板按 `docs/28` T1–T9 后续跟进。

## 203 批次·一百二十三（**仿真系统内容·第 9 片**）：**AVR（ATmega328P）核落地** —— `zs-avr` 第一批（2026-11-16 task-274）

### 203.1 交付（zhul-simulation 新 crate `zs-avr`）

* **独立实现**（不复用 zhul `zl-avr-sim`，才能与后端互为对照）：
  * **装载**：Intel HEX/ELF/BIN → FLASH 32 KiB（AVR 的 PC 是**字**寻址，总线负责 ×2）；
  * **数据空间**：寄存器 0x00-0x1F / I/O 0x20-0x5F / 扩展 I/O 0x60-0xFF / SRAM 0x100-0x8FF；
  * **指令子集**（与 `zl-cgen-avr` 发射集对齐）：`LDI MOV MOVW IN OUT LDS STS LD/ST Z(+/-) PUSH POP ADD ADC SUB SBC SUBI SBCI MUL INC SBIW ADIW AND OR EOR COM LSR ROR CP CPC CPI SBI CBI SBIC SBIS SBRC SBRS RJMP RCALL JMP CALL RET RETI BRBS BRBC SEI CLI NOP`；
    未实现编码报 **`E-Y1021`**（点名 PC 与机器字），**绝不静默当 NOP**；
  * **外设第一批**：GPIO（`PINB/C/D`+`DDRB/C/D`+`PORTB/C/D`，只在 DDR 输出位时记引脚事件）、
    USART0（`UCSR0A/B/C`+`UBRR0L/H`+`UDR0`，写 UDR0 = 发一字节并置 `UDRE0/TXC0`，读 UDR0 = 取注入字节）。
* **CLI**：`zs avr <hex> [--steps/--cycles/--clock-hz/--trace-out/--json/--idle-loop/--uart-rx]`
  ⇒ 统一 trace（`gpio`/`uart_line`/`run_stop`/`summary`）。
* **`zs test` 选核**：`case.yaml` 的 `circuit.config.mcu.model = microchip/atmega328p` ⇒ AVR 核；
  新 E2E 用例 `tests/e2e/t1-avr-blink/`（断言 `gpio:PB5=high`，PB5 = UNO 的 D13）。
* **联调抓到两个真机语义**（都修了）：
  1. `UCSR0A` 的 `RXC0/TXC0/UDRE0…` 是**只读状态位**，整字节写会把 `UDRE0` 抹掉 ⇒ 固件永远等不到"可写"；
  2. `SBRC`/`SBRS` 的跳过方向写反了（SBRC=位为 0 跳过，SBRS=位为 1 跳过）⇒ UART 等待循环死转。

### 203.2 验证（实跑）

```
$ zs avr crates/zs-avr/tests/fixtures/01-avr-blink.hex
{"t_us":0,"kind":"gpio","port":"B","pin":5,"level":"high"}
$ zs avr crates/zs-avr/tests/fixtures/02-avr-uart.hex
{"t_us":4,"kind":"uart_line","port":"USART0","text":"AVR-OK","partial":false}
$ zs test tests/e2e/t1-avr-blink/case.yaml
✓ 803 条指令 / 100 µs / 停止 cycle_budget
  1. event_sequence ✓ gpio:PB5=high
  2. event_sequence ✓ gpio:PB5=high → run_stop
结论：1 条用例，1 通过，0 失败
$ zs test      # 全量
结论：12 条用例，12 通过，0 失败
```

### 203.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **286 个全绿**（268 旧 + 10 zs-mcs51 + **2 zs-avr** + 6 zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（66 文件/7 包/**12 e2e**）✓。
* zhul：本批**零源码改动**（AVR 产物构建走 `zl build --target zhul/avr`，未改后端）；只追加本文件；
  `check-docs` 待本批门禁跑（见 §203.4）。
* 备份：`/tmp/bk_20261117c/`。

### 203.4 下一步（goal 仍 active）

1. **AVR Timer0 溢出中断 / `every`**（向量表 + 中断派发 + Timer0 寄存器/预分频模型）⇒ 让
   `examples/blink-uno`（500ms 翻转 + 每秒 `UNO-ALIVE`）能在仿真里整份跑通；
2. AVR 与 `zs-net` 电气联合仿真、输入读回（PINx 外部驱动）；
3. 8051 剩余中断（UART RX 中断 / PWMA `cc_irq` / PWMB 00DBH）；
4. Xtensa 核启程；真板按 `docs/28` T1–T9 跟进。

## 204 批次·一百二十四（**仿真系统内容·第 10 片**）：AVR **Timer0 溢出中断 + `every`** —— 完整 `examples/blink-uno` 整份跑通（2026-11-16 task-275）

### 204.1 交付（zhul-simulation `zs-avr`）

* **中断派发**：只做 Timer0 溢出（ATmega328P 向量 17 = **字地址 0x0020**，Table 11-1 p.49）；
  `TIMSK0.TOIE0` + `TIFR0.TOV0` + `SREG.I` ⇒ 压返回地址（先低后高）→ 清 I → 跳向量；
  `RETI` 弹回并重新开中断。**只有一层、不建模优先级/嵌套**。
* **Timer0 模型**：普通模式 + `TCCR0B.CS02:0` 预分频（clk/1·8·64·256·1024，Table 14-9 p.87），
  `TCNT0` 溢出置 `TOV0`（写 1 清，§14.9.2 p.92）；ISR 写 `TCNT0` 补偿（zhul 产物会写 0x84）也照做。
* **修掉两个编码/时序真错**（都是"完整示例"才暴露的）：
  1. **`BRBS`/`BRBC` 的位域解析错**：k 是 **bits 9..3（7 位有符号）**、s 是 **bits 2..0**；原来当成
     k=bits6..0、s=bits5..3 ⇒ `every` 的所有条件跳转目标错位（甚至跳到指令中间）；
  2. **`RET`/`RETI` 弹出顺序**：AVR 压栈是"先低字节后高字节"，返回时必须**先弹高字节**；原来反了。
* **新 E2E 用例** `tests/e2e/t1-avr-blink-uno/`（450 B 的 `examples/blink-uno` 原样产物）：
  `run.virtual_time_limit = 1200ms`（=19.2M 周期），断言
  `gpio:PB5=high → low`、`uart_line:USART0:UNO-ALIVE`、`run_stop`。

### 204.2 与真板对齐（关键证据）

| 行为 | 仿真结果 | 真板实测（zhul `zl-probe/src/avr_stk500.rs` 文档） |
| --- | --- | --- |
| PB5（D13）第一次翻转 | **499 217 µs** | 每 0.5 s 翻一次 |
| `UNO-ALIVE` 首次出现 | **998 435 µs** | **0.9984 s**（实测周期） |
| 第二次 PB5 翻转 | **998 430 µs**（同帧内 `every 1s` 接着打印） | —— |

两个 `every` 共用同一个 Timer0 溢出中断、各带软件计数器——这条正是"中断 + 软件计数器"最容易错的地方，
现在仿真里与真板时序**对得上**（误差 < 0.2%）。

### 204.3 验证与门禁（全实跑）

```
$ zs test tests/e2e/t1-avr-blink-uno/case.yaml
✓ 9599848 条指令 / 1200000 µs / 停止 cycle_budget
  1. event_sequence ✓ gpio:PB5=high → gpio:PB5=low
  2. event_sequence ✓ gpio:PB5=low → uart_line:USART0:UNO-ALIVE
  3. event_sequence ✓ uart_line:USART0:UNO-ALIVE → run_stop
结论：1 条用例，1 通过，0 失败

$ zs test      # 全量
结论：13 条用例，13 通过，0 失败
```

* zhul-simulation：`cargo test --workspace` **288 个全绿**（268 旧 + 10 zs-mcs51 + **3 zs-avr** + 7 zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（68 文件/7 包/**13 e2e**）✓。
* zhul：本批**零源码改动**；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117d/`。

### 204.4 下一步（goal 仍 active）

1. **AVR 剩余片**：PWM/ADC、其它中断向量、与 `zs-net` 电气联合仿真、`PINx` 输入读回；
2. **8051 剩余中断**：UART 接收中断（RI/ES）、PWMA `cc_irq`、PWMB（00DBH）；
3. **Xtensa 核启程**（zhul 有 `zl-cgen-xtensa` 与 `alive.rs` 的自证串口套路可当第一个夹具）；
4. 真板按 `docs/28` T1–T9 跟进。

## 205 批次·一百二十五（**仿真系统内容·第 11 片**）：8051 **UART1 接收中断**（ES/RI，向量 0023H + XDATA 环形缓冲）（2026-11-16 task-276）

### 205.1 交付（zhul-simulation `zs-mcs51`）

* **中断派发**：`SCON.RI` + `IE.ES(B4)` + `EA` ⇒ 向量 **0023H**（§12.3 p.372，次序 4）；
  与 ADC/Timer0/PWMA 同层、不嵌套（派发顺序固定为 ADC → Timer0 → PWMA → UART，文档写明）。
* **接收投递拆成两条路径**（都在"固件在听"时才投）：
  * **轮询**：固件读过 `SCON`（`JNB RI` 等）才投（读一次投一次，标记消费）；
  * **中断**：`SCON.REN` + `IE.ES` 开了才投；**ISR 期间不投递**（真机一帧 138 µs，
    仿真里零成本投递会被 ISR 末尾的 `ANL SCON,#0xFE` 把新字节的 RI 一起清掉）。
  * 收/发仍是两个物理 SBUF；写 `SCON` 清 RI 视为"丢弃当前接收字节"，同步清接收挂起态。
* **新 E2E 用例** `tests/e2e/t1-mcs51-uart-rx-irq/`（932 B 真产物，XDATA 用 32 B 环形缓冲）：
  ISR 读 `SBUF` → `MOVX @DPTR` 写环（head/tail）→ 清 RI；主循环从环里取字节回显
  ⇒ 注入 `AB` 断言 `uart_line:UART1:GOT 65 → GOT 66`。

### 205.2 联调抓到的两个真机语义（都是仿真器缺陷）

1. **`DPL/DPH`（82H/83H）没有映射到同一个 `DPTR`**：ISR 用 `MOV DPL,A`/`MOV DPH,A` 拼地址，
   而 `MOVX @DPTR` 用的是 CPU 内部的 `dptr` ⇒ 两个字节都写进 `XDATA[0]`（回显成 66/66）。
   修法：把 DPTR 做成总线 SFR 影子（`read_direct(0x82/0x83)` 与 `MOV DPTR`/`INC DPTR` 共用一份状态）。
2. **中断服务期间投递新字节**：轮询路径的旧投递点会在 ISR 中途投递，被 ISR 末尾清 RI 抹掉；
   拆成 polled/irq 两条路径 + `!cpu.in_isr` 闸门后稳定。

### 205.3 验证与门禁（全实跑）

```
$ zs test tests/e2e/t1-mcs51-uart-rx-irq/case.yaml
✓ 27427 条指令 / 20000 µs / 停止 cycle_budget
  1. event_sequence ✓ uart_line:UART1:GOT 65 → uart_line:UART1:GOT 66
  2. event_sequence ✓ uart_line:UART1:GOT 66 → run_stop
结论：1 条用例，1 通过，0 失败

$ zs test      # 全量
结论：14 条用例，14 通过，0 失败
```

* zhul-simulation：`cargo test --workspace` **290 个全绿**（268 旧 + **11** zs-mcs51 + 3 zs-avr + 8 zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（70 文件/7 包/**14 e2e**）✓。
* zhul：本批**零源码改动**；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117e/`。

### 205.4 下一步（goal 仍 active）

1. **8051 PWMA 比较中断（`cc_irq`）**、PWMB（00DBH）——8051 中断全覆盖的最后两块；
2. **Xtensa 核启程**（zhul 有 `zl-cgen-xtensa`；ESP8266 的 `ZL8266-ALIVE` 自证程序可当第一个夹具）；
3. AVR 剩余片（PWM/ADC、电气联合仿真、`PINx` 读回）；
4. 真板按 `docs/28` T1–T9 跟进。

## 206 批次·一百二十六（**仿真系统内容·第 12 片**）：8051 **PWMA 比较中断（`cc_irq`）**——中断覆盖收尾（2026-11-16 task-277）

### 206.1 交付（zhul-simulation `zs-mcs51`）

* **比较中断模型**：`PWMA_EGR.UG`（`FEC7H.B0`，每次 `Pwm.set()` 都会触发）⇒
  在**输出使能**（`CCER` 的 `CCxE`）且开了 **`CCxIE`**（`PWMA_IER=FEC4H` 的 Bx）的通道上
  置 `PWMA_SR1`（`FEC5H`）的 `CCxIF`（B1..B4）；派发条件从"只看 UIF"扩成
  **`SR1 & IER & 0x1F`**（更新 + 比较共用向量 **00D3H**）。
* **ISR 语义**：zhul 合成 ISR 读 `SR1` → `A &= ~(1<<ch)` → 写回（**写 0 清**，与 UIF 同口径）→
  计数 +1；我们的 XFR 是普通存储，读-改-写天然得到"清本通道位、其它位保留"。
* **新 E2E 用例** `tests/e2e/t1-mcs51-pwm-cc-irq/`（490 B 真产物）：
  `Pwm(hz = 1_000, cc_irq = true) on chip.p2_2` + 循环 `set(25)` + `irq_count()` ⇒
  两次比较事件后点亮 P1.2；断言 `pin:P1.2=high`，并核 `PWMA_IER` 的 `CC2IE=B2` 写入。

### 206.2 8051 中断覆盖盘点（如实）

| 中断源 | 仿真状态 | 说明 |
| --- | --- | --- |
| Timer0 溢出（000BH） | ✅ | `every` 固件，5 ms 内翻转 4..=6 次 |
| ADC 完成（002BH） | ✅ | `read()`/`read_mv()` 全链路 |
| PWMA 更新（00D3H） | ✅ | `Pwm(irq=true)` + `irq_count()` |
| **PWMA 比较（00D3H）** | ✅（本片） | `Pwm(cc_irq=true)` + `irq_count()`，CCxIF 读-改-写 |
| UART1 接收（0023H） | ✅ | `rx_interrupt=true` + XDATA 环形缓冲 |
| UART1 发送（0023H，TI） | 📋 未接 | zhul 已支持 `tx_interrupt`（task-209），仿真还没建模 TI 中断 |
| PWMB（00DBH） | —— **无可验证产物** | zhul 8051 后端**没有 PWMB 输出通道实现**（`PwmPair` 走 PWMA 通道 1）⇒ 不做空壳 ISR，如实记录 |

### 206.3 验证与门禁（全实跑）

```
$ zs test tests/e2e/t1-mcs51-pwm-cc-irq/case.yaml
✓ 1352 条指令 / 1000 µs / 停止 cycle_budget
  1. event_sequence ✓ pin:P1.2=high
  2. event_sequence ✓ pin:P1.2=high → run_stop
结论：1 条用例，1 通过，0 失败

$ zs test      # 全量
结论：15 条用例，15 通过，0 失败
```

* zhul-simulation：`cargo test --workspace` **292 个全绿**（268 旧 + **12** zs-mcs51 + 3 zs-avr + 9 zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（72 文件/7 包/**15 e2e**）✓。
* zhul：只改 `docs/28`（T3 比较中断 + §4 两条跑法）+ 本文件；`check-docs` ✓；无 Rust 改动。
* 备份：`/tmp/bk_20261117f/`。

### 206.4 下一步（goal 仍 active）

1. **Xtensa 核启程**（`zs-xtensa`：zhul 有 `zl-cgen-xtensa`；ESP8266 `ZL8266-ALIVE` 自证程序可当第一个夹具）——目标里最后一块 ISA；
2. UART1 发送中断（TI）仿真、AVR 剩余片（PWM/ADC、电气联合仿真、PINx 读回）；
3. 真板按 `docs/28` T1–T9 跟进。

## 207 批次·一百二十七（**仿真系统内容·第 13 片**）：**Xtensa（ESP8266 / LX106）核落地** —— `zs-xtensa` 第一批（2026-11-16 task-278）

### 207.1 交付（zhul-simulation 新 crate `zs-xtensa`）

* **第三块 ISA 从 0 到 1**：独立实现（不复用 zhul `zl-avr-sim`/任何既有仿真），吃 zhul 自研
  Xtensa 后端产物——第一批选 **ESP8266 的 `ZL8266-ALIVE` 自证程序**（zhul 里手写、不经 MIR 的
  176 B 机器码），因为它只用很小一套指令与两个外设，是风险最低的切片。
* **装载**：Intel HEX → IRAM `0x4010_0000`（前 8 字节常量池，入口 `0x4010_0008`；`--entry` 可覆盖）。
* **指令子集**（只做 alive 用到的）：`L32R` `MOVI` `S32I` `L32I` `ADDI` `CALL0` `RET` `J` `BNEZ` `BEQZ` `NOP`；
  未知编码报 **`E-Y1021`**（点名 PC 与机器字），**绝不静默当 NOP**。
* **外设第一批**：UART0 FIFO（一次 32 位写 = **一个字节**，真板实测）、WDT（吸收写）、GPIO 输出位。
* **CLI**：`zs xtensa <hex> [--steps/--cycles/--clock-hz/--entry/--trace-out/--json]`；
  **`zs test` 选核**：`mcu.model = espressif/esp8266` ⇒ Xtensa 核。
* **新 E2E 用例** `tests/e2e/t1-xtensa-alive/`：断言 `uart_line:UART0:ZL8266-ALIVE` 至少两行（20 ms 内实际 5 行）。

### 207.2 联调抓到的两个编码真错（都是 alive 程序暴露的）

1. **`RET` 按 4 字节对齐返回地址是错的**：`call0` 存的是 `PC+3`（下一条指令的**字节**地址，
   Xtensa 24 位指令不要求 4 字节对齐）⇒ 按 4 字节对齐会退回半条指令，直接报"未知指令 0xA02200"；
2. **`BRI12` 的分派字段搞反了**：`imm12 s m n` 里 **n 恒为 6**、**m 选操作**（`0x1=BEQZ`、`0x5=BNEZ`），
   原来按 `n=1/5` 判 ⇒ 第一次跳到 `BNEZ` 就报未知指令。

### 207.3 验证与门禁（全实跑）

```
$ zs xtensa crates/zs-xtensa/tests/fixtures/01-esp8266-alive.hex --steps 2000000
{"t_us":3299,"kind":"uart_line","port":"UART0","text":"ZL8266-ALIVE","partial":false}
{"t_us":6853,"kind":"uart_line","port":"UART0","text":"ZL8266-ALIVE","partial":false}
…
$ zs test tests/e2e/t1-xtensa-alive/case.yaml
✓ 1600000 条指令 / 20000 µs / 停止 cycle_budget
  1. event_sequence ✓ uart_line:UART0:ZL8266-ALIVE ×2
  2. event_sequence ✓ uart_line → run_stop
结论：1 条用例，1 通过，0 失败

$ zs test      # 全量
结论：16 条用例，16 通过，0 失败
```

* zhul-simulation：`cargo test --workspace` **295 个全绿**（268 旧 + 12 zs-mcs51 + 3 zs-avr + **1 zs-xtensa** + 11 zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（74 文件/7 包/**16 e2e**）✓。
* zhul：本批只做了**夹具导出**（临时测试生成 HEX 后即删，仓库零残留）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117g/`。

### 207.4 三块 ISA 现状（goal 视角）

| ISA | 核 | 可跑产物 | 覆盖 |
| --- | --- | --- | --- |
| MCS-51 / STC8H | `zs-mcs51` | 10 个 zhul 真固件 | GPIO/PWM/UART 收发/Timer0/ADC 中断/PWMA 更新+比较中断/CLI/case.yaml/zs-net 电气联合仿真 |
| AVR / ATmega328P | `zs-avr` | 3 个（含完整 `examples/blink-uno`） | GPIO/USART0 收发/Timer0 中断 `every`/CLI/case.yaml |
| **Xtensa / ESP8266** | **`zs-xtensa`** | **1 个（`ZL8266-ALIVE`）** | **call0 子集 + UART0 FIFO/WDT/GPIO + CLI/case.yaml** |

### 207.5 下一步（goal 仍 active）

1. **Xtensa 第二批**：MIR 下译的普通产物、中断、流水线/窗口 ABI、GPIO 读回程序；
2. AVR 剩余片（PWM/ADC、电气联合仿真、`PINx` 读回）；
3. 三块 ISA 与 `zs-net` 的电气联合仿真铺开（目前只有 8051 有 cosim 用例）；
4. 真板按 `docs/28` T1–T9 跟进。

## 208 批次·一百二十八（**仿真系统内容·第 14 片**）：Xtensa **GPIO 读回自证** + AVR **×zs-net 电气联合仿真**（2026-11-16 task-279/280）

### 208.1 Xtensa：GPIO 寄存器读回自证（`zs-xtensa`）

* **新指令**：`SUB`（RRR 族 `1100 0000 r s t 0000`，RM p.542）。
* **夹具** `02-esp8266-gpio-readback.hex`（100 B，由 zhul `gpio_readback_program()` 导出；常量池 4 个字 ⇒ 入口 `0x4010_0010`）：
  每轮"置位 GPIO2 → 读 `GPIO_OUT` → 清零 → 再读 → 差值必须 = `1<<2`"，通过打 `1`、失败打 `?`。
* **测试** `esp8266_gpio_readback_self_test_passes`：UART0 输出**全是 `1`** + GPIO2 高/低事件都出现
  ⇒ `GPIO_OUT_W1TS/W1TC` 的读回语义与 `L32I`（读外设寄存器）都对。
* 联调缺口：**HEX 没有入口字段**，读回程序常量池 16 B ⇒ `Config::entry`/`--entry` 显式给；
  alive 程序（池 8 B）用缺省 `最低段 + 8`。

### 208.2 AVR：与 `zs-net` 电气联合仿真（`zs-avr` + `zs-cli`）

* `zs-avr::PinEnv`（`drive/poll/solves`）+ `run_image_with_env(...)`；`CircuitEnv` 实现该 trait，
  引脚口径 **`PB5`**（字母端口），驱动电平映射 `Drive::PushPullHigh/Low` 并在变化时求解。
* **新 E2E 用例** `tests/e2e/t1-avr-cosim-led/`（92 B 真产物 + 5V—330Ω—PB5 网表）：
  断言 ① `gpio:PB5=low` ② **解出的** PB5 = **0.352113 V**/low ③ `R_led.current_a = 0.014085`。
* **联调抓到的真机事实**：AVR 复位后 `PORTB=0`（与 8051 的 0xFF 相反）⇒ 固件直接 `led.low()`
  **不产生电平变化事件**；夹具改成 `led.high(); led.low()`（真机也一样：要看到"拉低"必须先高过）。
* 现在 **8051 与 AVR 两块 ISA 都有 cosim 用例**（Xtensa 的 cosim 仍未接，显式报错）。

### 208.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **297 个全绿**（268 旧 + 12 zs-mcs51 + 3 zs-avr + **2 zs-xtensa** + 12 zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（76 文件/7 包/**17 e2e**）✓。
* `zs test` 全量：**17 条用例，17 通过，0 失败**。
* zhul：本批只做夹具导出（临时测试生成 HEX 后即删，零残留）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117h/`。

### 208.4 下一步（goal 仍 active）

1. **Xtensa 第二批**：MIR 下译的普通产物、中断、窗口 ABI；
2. **Xtensa × zs-net** 电气联合仿真；AVR `PINx` 输入读回；
3. 8051 UART1 发送中断（TI）仿真（zhul 已有 `tx_interrupt` 产物）；
4. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板；`zl probe list` 空）。

## 209 批次·一百二十九（**仿真系统内容·第 15 片**）：Xtensa **×zs-net 电气联合仿真** + 8051 **UART TI 中断**联调发现（2026-11-16 task-281/282）

### 209.1 Xtensa：与 `zs-net` 电气联合仿真（第三块 ISA 也接上电路）

* `zs-xtensa::PinEnv`（`drive/poll/solves`）+ `run_image_with_env(...)`；`CircuitEnv` 实现该 trait，
  引脚口径 **`GPIO2`**（ESP8266 16 位单端口 + GPIO 位号）。
* `case.yaml` 新增可选 **`run.entry`**（HEX 没有入口字段的核用它；`zs xtensa --entry` 同口径），
  并全链路打通三核（当前只有 Xtensa 分支消费它）。
* **新 E2E 用例** `tests/e2e/t1-xtensa-cosim-gpio/`（100 B 读回自证 + 3.3V—330Ω—GPIO2 网表，
  `run.entry: "0x40100010"`）：16 次电路求解；断言 `pin:P0.2=high → low`、**解出的**
  GPIO2=**0.232394 V**/low、`R_led.current_a=0.009296`。
* **至此三块 ISA 都有 cosim 用例**：8051（0.232 V/9.3 mA）、AVR（0.352 V/14.1 mA）、Xtensa（0.232 V/9.3 mA）。

### 209.2 8051：UART **发送中断（TI）** 联调发现（本批没有强行接上，如实记录）

* 8051 的串口中断请求是 **`RI || TI`**（§16.3.1 p.551，两者都不被硬件清）。把 TI 也纳入派发后，
  **rx-only 产物**（`Uart(rx_interrupt = true)` + 主循环 `console.write` 回显）立刻被 TI 打断：
  zhul 的 rx-only ISR 首条就是 `MOV A,SBUF`（**不检查 TI/RI**），于是把 TX 时的 TI 当成接收中断，
  读走 `SBUF` 并往 RX 环里塞垃圾 ⇒ 仿真实测输出退化成 `"G"`（丢字节+错字节）。
* **模型决定**：本批**仍只派发 RI**，并在 `docs/25` M11 写明缘由；TI 中断要等 zhul 修 rx-only ISR
  （加 `JNB TI` 分支）或把用例统一改成 `rx_interrupt + tx_interrupt` 双开（combined ISR 会检查 TI，
  zhul 的 combined ISR 确实以 `MOV A,SCON; JNB ACC.1` 开头）——这条是**仿真反向抓到 zhul 固件缺陷**的证据。
* 已把 fixture `09-uart-rx-irq.hex` 恢复为原始 rx-only 产物（SHA `e165bfad…` 逐字节一致），既有 12 条 zs-mcs51 测试全绿。

### 209.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **298 个全绿**（268 旧 + 12 zs-mcs51 + 3 zs-avr + 2 zs-xtensa + 13 zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（28 篇）/`check-spec`（78 文件/7 包/**18 e2e**）✓。
* `zs test` 全量：**18 条用例，18 通过，0 失败**。
* zhul：本批只做夹具导出（临时测试生成 HEX 后即删，零残留）+ 记录上述发现；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117i/`。

### 209.4 下一步（goal 仍 active）

1. **zhul 侧修 rx-only ISR 的 TI 检查**，然后本仓接上 TI 中断派发（`tx_interrupt` 产物验证）；
2. Xtensa 第二批（MIR 下译产物、中断、窗口 ABI）；
3. AVR `PINx` 输入读回；8051 PWMB 中断（等 zhul 后端补 PWMB 通道）；
4. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板；`zl probe list` 空）。

## 210 批次·一百三十（**仿真系统内容·第 16 片**）：8051 **UART 发送中断（TI）**深挖（zhul 固件缺陷定位）+ **仿真能力与证据矩阵**落地（2026-11-16 task-283）

### 210.1 8051 UART 发送中断（TI）——本批**定位到 zhul 固件缺陷，未强行接上**

* **硬件事实**：8051 串口中断请求是 **`RI || TI`**（§16.3.1 p.551，两者都不被硬件清）。
  把 TI 也纳入派发后，zhul 的 **rx-only ISR**（`Uart(rx_interrupt = true)` 且程序里有 `console.write`）
  首条就是 `MOV A,SBUF`、**不检查 TI/RI** ⇒ TI 中断被当成接收中断、读走 SBUF 并往 RX 环塞垃圾；
  仿真实测回显从 `GOT 65/GOT 66` 退化成 `"G"`（丢字节+错字节）。
* **tx-only 产物（`tx_interrupt = true`）**：仿真按 TI 派发时也只走出 `"TT"` 两个字节（tx 环没被继续抽干），
  说明 zhul 的 tx 队列/ISR 路径与我们目前建模的 TI 时序（写 SBUF 立即置 TI）还没对齐 ——
  记为**未解决**，不写"已支持"。
* **本批决定（如实）**：`zs-mcs51` 仍只派发 RI；`docs/25` M11 与 `docs/26`§6 写明"TI 待 zhul 修
  rx-only ISR（或统一要求 `tx_interrupt` 双开）后再开"；夹具 `09-uart-rx-irq.hex` 已恢复为原始
  rx-only 产物（SHA `e165bfad…` 逐字节一致），12 条 zs-mcs51 测试全绿。
* **价值**：这是"**仿真反向抓到 zhul 缺陷**"的又一例（前有 ADC irq 同句柄误报、read_mv 偏差、
  `DPL/DPH` 未映射到 DPTR、AVR `UCSR0A` 只读位被整体覆盖等）。

### 210.2 新增 **《26-仿真能力与证据矩阵》**（三核一键清单，活文档）

`docs/26-仿真能力与证据矩阵.md`：三块 ISA × 执行核 × 16 个真产物夹具 × 18 条 E2E 用例 × 三核 cosim 数值，
每条都给**可复跑命令**；末尾列"已知缺口（按优先级）"。同时更新 `README.md` 的状态表与"跑起来"一节。

### 210.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **298 个全绿**；`clippy --workspace --all-targets -D warnings` = **0**；
  `check-docs` **29 篇**（新增 docs/26）/`check-spec`（78 文件/7 包/**18 e2e**）✓；`zs test` **18/18**。
* zhul：本批只做夹具导出与缺陷定位（临时测试生成 HEX 后即删，零残留）；只追加本文件；`check-docs` 待本批门禁。
* 备份：`/tmp/bk_20261117j/`。

### 210.4 下一步（goal 仍 active）

1. **zhul 侧修 rx-only ISR 的 TI 检查**（或把 `rx_interrupt` + 有 TX 写入的组合直接 E8002 要求 `tx_interrupt`），
   再回来打开 `RI || TI` 派发并验证 `tx_interrupt` 产物；
2. Xtensa 第二批（MIR 下译产物、中断、窗口 ABI）；
3. 输入读回（AVR `PINx` / 8051 准双向口 / Xtensa GPIO 输入）；
4. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 211 批次·一百三十一（**仿真系统内容·第 17 片**）：**仿真证据 ↔ 真板判据对照**文档 + 8051 UART TI 修复方案（未落地，需编译门禁）（2026-11-16 task-284）

### 211.1 新增 **《27-仿真证据与真板判据对照》**（zhul-simulation）

把本仓仿真证据逐条对到 zhul `docs/28` 的 **T1–T9** 上板判据：
* T1 GPIO / T2 PWM / T3 PWM 中断 / T5 ADC / T6 UART 各自对应哪条 `zs test` 用例；
* **仿真不能替代什么**（亮度、示波器频率/死区、真实中断延迟、BGV 逐片误差、波特率波形/误码）；
* **三块 ISA 强度自评**（只有 AVR 的 `UNO-ALIVE` 周期有"真板实测 0.9984 s"支撑；Xtensa 时序未校准；
  8051 无板）＋ 上板时的使用顺序（先跑仿真，再按 T1–T9 回填，冲突以真板为准）。
同时补了 `docs/26`↔`docs/27`、`docs/18`（差异模板）与 zhul `docs/28` 的互链。

### 211.2 8051 UART **TI 中断**：修复方案已定，本批**未落地代码**

* 方案（zhul `emit.rs::emit_uart_isr` 的 rx-only 分支入口加中断源判定）：
  `MOV A,CON; JB ACC.0, rx_ok; ANL CON,#0FDH; SJMP done; rx_ok: …` ——
  RI=0（纯 TI 误触发）就清 TI 直接返回，避免读走 SBUF、往 RX 环塞垃圾。
* 本批试改后：`zl-cgen-8051` **176** 单测全绿；但 `mcs51_build` e2e / clippy 在本机编译极慢
  （单跑 `--list` 都 >10 分钟，未在预算内跑完）⇒ **为不留下"未过门禁的源码改动"，已把该改动回滚**，
  方案与证据留在本条，等一次完整门禁窗口（或下批）落地。
* 落地后本仓 `zs-mcs51` 即可打开 `RI || TI` 派发并补 `tx_interrupt` 产物用例（见 `docs/26` §6）。

### 211.3 门禁（本批实跑范围）

* zhul-simulation：`check-docs` **30 篇**（新增 docs/27）✓；`check-spec` ✓；本批**无 Rust 代码改动**
  （§210 的 298 测试 / clippy 0 / 18 E2E 全过仍有效）。
* zhul：本批最终**零源码改动**（试改已回滚，`cargo build -p zl-cgen-8051` 通过）；只追加本文件与
  （下批一并跑的）文档门禁。
* 备份：`/tmp/bk_20261117k/`。

### 211.4 下一步（goal 仍 active）

1. 在完整门禁窗口里落地 §211.2 的 zhul 修复 + 本仓 TI 派发与 `tx_interrupt` 用例；
2. Xtensa 第二批（MIR 下译产物、中断、窗口 ABI）；
3. AVR 输入读回（`PINx`）与 PWM/ADC；
4. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 212 批次·一百三十二（**仿真系统内容·第 18 片**）：AVR **`PINx` 输入读回**——仿真↔电路**双向闭环**首次打通（2026-11-16 task-285）

### 212.1 交付（zhul-simulation `zs-avr` + `zs-cli`）

* **输入读回模型**：`Bus::read_data` 对 `PINB/PINC/PIND`（0x23/0x26/0x29）优先返回**外部电路写回**的
  各位电平（`pin_readback`），没有外部驱动的位退回 `PORT` 锁存——纯输出场景的既有行为不变。
* **`CircuitEnv` 实现 `zs_avr::PinEnv::poll`**：网表里声明为输入的引脚（`input_pullup`/`input_pulldown`/
  `highz`/`analog`）解出电平后按 `PB5` 口径写回 `PINx`；每次 poll 最多解一次（last 为空或有 dirty 才解）。
* **新 E2E 用例** `tests/e2e/t1-avr-input-readback/`（92 B 真产物 + 外部 10k 上拉网表）：
  固件 `if btn.is_high() { led.high() } else { led.low() }` ⇒ 仿真解出 PB5=**5.000000 V / high** ⇒
  固件读到高 ⇒ 镜像输出 **`gpio:PB3=high`**（旧模型读 `PINx` 只会拿到 PORT 锁存=0，这条用例就是防退化）。
* **单测**（不依赖 zs-net）：测试内最小 `PinEnv` 把 PB5 读回成高，验证
  `poll → set_pin_readback → 读 PINx` 这条接缝本身。
* **至此 AVR 的联合仿真方向是双向的**（固件→电路：`t1-avr-cosim-led`；电路→固件：本用例）。

### 212.2 联调坑（如实）

* 第一版 `PINx` 读回把"端口 → 位号"写成了固定 bit 0，读出来永远是错的；改成**逐位合并** `pin_readback`
  后才通（`zs-avr` 单测先红后绿）。
* cosim 的期望 trace 不能再用 `zs avr …` 生成：这条用例里**环境会改变固件行为**（读回高 ⇒ 输出高），
  而无环境 CLI 跑出来没有事件 ⇒ 期望 trace 按**测试路径**（`run_image_with_env`）的实际输出手工固化
  （`gpio:PB3=high` @1 µs + `run_stop` @200 µs / 1605 指令 / 3200 周期）。

### 212.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **300 个全绿**（268 旧 + 12 zs-mcs51 + **4** zs-avr + 2 zs-xtensa + **14** zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（30 篇）/`check-spec`（**80 文件**/7 包/**19 e2e**）✓；
  `zs test` **19/19**。
* zhul：本批只做夹具导出（`target/zl-e2e/zs-sim-avr-input`，零源码改动）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117l/`。

### 212.4 下一步（goal 仍 active）

1. 8051 准双向口读回 / Xtensa GPIO 输入（把双向闭环铺到另两块 ISA）；
2. 8051 UART TI 中断（§211.2 的 zhul 修复 + 本仓派发，等门禁窗口）；
3. Xtensa 第二批（MIR 下译产物、中断、窗口 ABI）；
4. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 213 批次·一百三十三（**仿真系统内容·第 19 片**）：8051 **准双向口输入读回**——双向闭环铺到第二块 ISA（2026-11-16 task-286）

### 213.1 交付（zhul-simulation `zs-mcs51` + `zs-cli`）

* **端口读回模型**：`Bus::read_direct` 读 `Pn`（80H/90H/A0H/B0H…）时，**外部电路写回**的位优先，
  其余位退回输出锁存——纯输出场景行为不变（既有 12 条测试不受影响）。
* **`CircuitEnv` 实现 `zs_mcs51::PinEnv::poll`**：网表声明为输入的 `Pn.m`，解出电平后写回端口；
  每次 poll 最多解一次；引脚名解析 `P1.0` 形式。
* **新 E2E 用例** `tests/e2e/t1-mcs51-input-readback/`（真产物 + 外部 10k 上拉网表）：
  固件 `led.low(); if btn.is_high() { led.high() }` ⇒ 解出 **P1.0 = 3.300000 V / high** ⇒
  固件读到高 ⇒ `pin:P1.2=low → high`。
* **单测**（不依赖 zs-net）：测试内最小 `PinEnv` 把 `P1.0` 读回成高，验证
  `poll → set_pin_readback → 读端口` 接缝（`input_readback_mirrors_to_output`）。
* **双向闭环现状**：8051 ✅、AVR ✅、Xtensa ❌（还没有读取 `GPIO_IN` 的 zhul 产物）。

### 213.2 联调坑（如实）

* 端口读回第一版只覆盖"读引脚"语义，没有区分读-改-写（`ANL Pn,#`）用锁存；本批按"外部驱动位优先、
  其余退回锁存"实现，RMW 若作用于**外部驱动位**会读到外部值——已在 `docs/26` 署名边界，后续按
  "位读 vs 读引脚" 两类指令拆开再收紧。
* 期望 trace 仍按**测试路径**（`run_image_with_env`）的实际输出固化：这条用例里环境会改变固件行为
  （读到高 ⇒ 输出高），无环境 CLI 跑出来不一样。

### 213.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **302 个全绿**（268 旧 + **13** zs-mcs51 + 4 zs-avr + 2 zs-xtensa + **15** zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（30 篇）/`check-spec`（**82 文件**/7 包/**20 e2e**）✓；`zs test` **20/20**。
* zhul：本批只做夹具导出（`target/zl-e2e/zs-sim-mcs51-input`，零源码改动）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117m/`。

### 213.4 下一步（goal 仍 active）

1. Xtensa GPIO 输入（需要一个读 `GPIO_IN` 的 zhul 产物，或手写一段 Xtensa 自证程序）；
2. 8051 UART TI 中断修复（§211.2，等门禁窗口）；
3. Xtensa 第二批（MIR 下译产物、中断、窗口 ABI）；
4. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 214 批次·一百三十四（**仿真系统内容·第 20 片**）：**修掉 zhul rx-only UART ISR 的 TI 误触发缺陷**（仿真反向驱动固件修复）+ 仿真侧打开 `RI || TI` 派发（2026-11-16 task-287）

### 214.1 zhul 修复（`zl-cgen-8051`，task-287）

* **缺陷**：8051 串口中断请求是 `RI || TI`（§16.3.1 p.551，两者都不被硬件清）。rx-only 的 ISR
  （`Uart(rx_interrupt = true)` 且程序里有 `console.write`）入口即 `MOV A,SBUF`、不判中断源 ⇒
  主循环 `MOV SBUF,A` 触发的 TI 会进同一个 ISR、读走 SBUF、往 RX 环塞垃圾（zhul-simulation §209 实测回显退化）。
* **修法**：rx-only ISR 入口先判源：
  `MOV A,SCON; JB ACC.0,rx_ok; ANL SCON,#0FDH; SJMP done; rx_ok: …`（RI=0 ⇒ TI 误触发，清 TI 返回）。
* **回归测试** `uart_rx_only_isr_checks_interrupt_source`（crate 测试内自建最小 IR 程序）：
  断言 ISR 里出现 `E5 98 20 E0`（`MOV A,SCON; JB ACC.0`）与 `53 98 FD`（清 TI）。
* **门禁（本批实跑）**：`zl-cgen-8051` **177** 单测全绿（+1）；`cargo test -p zl --test mcs51_build`
  **101** 全绿；`cargo clippy -p zl-cgen-8051 --all-targets -D warnings` = **0**；`cargo build -p zl` ✓。

### 214.2 zhul-simulation 侧（`zs-mcs51`）

* 派发条件改回硬件真值：**`(RI || TI) && ES && EA` ⇒ 向量 0023H**。
* 夹具 `09-uart-rx-irq.hex` 用修复后的 zhul 重新生成（新 SHA `1a539863…`）；13 条 zs-mcs51 测试全绿。
* **行为变化（正确）**：rx-only 回显固件的 TX 是轮询式；开着 `ES` 时每次 `MOV SBUF,A` 的 TI 会先进
  ISR（被清掉），主循环等待走**超时分支** ⇒ 回显变慢（每字节约 347 µs）。用例时间上限从 20 ms 提到
  **100 ms**（`GOT 65` @≈26 ms、`GOT 66` @≈55.5 ms），期望 trace 已重生成。
* **仍未解决（如实）**：`tx_interrupt = true` 产物在仿真里只出 `"TT"` 两字节（TX 环未被继续抽干）——
  是 zhul 产物/ISR 还是本仓 TX 时序模型的问题待查；`docs/25` M11 明确记为 ⏳，不写"已支持"。

### 214.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **302 全绿**；`clippy --workspace --all-targets -D warnings` = **0**；
  `check-docs`（30 篇）/`check-spec`（**82 文件**/7 包/**20 e2e**）✓；`zs test` **20/20**。
* zhul：见 §214.1（177 / 101 / clippy 0 / build ✓）；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117n/`。

### 214.4 下一步（goal 仍 active）

1. 查 `tx_interrupt` 产物在仿真里只出 `"TT"` 的原因（下一步最可能的突破口：ISR 里 TX 环 tail/head
   槽的 `CJNE A,direct` 语义，或本仓 SBUF 写时序模型）；
2. Xtensa GPIO 输入（需读 `GPIO_IN` 的产物）与第二批（MIR 产物/中断/窗口 ABI）；
3. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 215 批次·一百三十五（**仿真系统内容·第 21 片）**：`tx_interrupt` 产物"只发两字节"缺陷**定位到环槽协同**并钉住（2026-11-17 task-288）

### 215.1 定位过程（可复跑）

用 `ZS_TXDBG` 临时插桩（已撤）跑 `tx_interrupt = true` 产物，抓到四件事：

1. 主循环 "启动发送" 块：写 `SBUF` ← 环里 `tail` 处字节，`INC tail`；
2. 第 1 次 TI 中断（`SCON=0x52`）：ISR 先 `ANL SCON,#0FDH` 清 TI，再判 `head==tail`；
3. **第 2 次 TI 中断时 `head==tail`（队列空）** ⇒ ISR 走"空闲"分支、置 `idle=1` 返回；
4. 主循环此后才把后续字节入环，但 **TI 不再产生** ⇒ 只写出两个字节，且两个 SBUF 写都是 `0x54`
   （`TXDBG sbuf=54 idx=0` 两次）——即 `TT`。

结论：**主循环的"启动发送"与 ISR 的"抽环"对 `head/tail/idle` 的协同在真机时序下会提前收尾**；
归属在 zhul 产物侧还是本仓"写 SBUF 立即置 TI"的时序模型，**未定**（下一步需要 zhul 侧用
Exec8051 人工置 PC + 手工置 TI 的路径复现同一组环槽变化）。

### 215.2 本批落地（zhul-simulation）

* 新夹具 `12-uart-tx-irq.hex`（`Uart(tx_interrupt = true)` + `console.write("TX-IRQ\r\n")`，SHA `707bb875…`）。
* **钉住用例** `tx_interrupt_product_currently_stalls_after_two_bytes`：断言当前输出恰为 `"TT"`，
  并在注释里写明"修好后本用例会红，请改成断言完整字符串"——**已知缺陷不静默**。
* `docs/20-实现差异与缺陷记录.md` 新增 **D-2026-11-17-01**（现象/事实/归属未定/回归路径）。
* `docs/25` M11 的 `tx_interrupt` 行仍是 ⏳（不写"已支持"）。

### 215.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **303 个全绿**（+1 钉住用例）；`clippy --workspace --all-targets -D warnings` = **0**；
  `check-docs`（30 篇）/`check-spec`（82 文件/7 包/20 e2e）✓；`zs test` **20/20**。
* zhul：本批**零源码改动**（仅夹具导出）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117o/`。

### 215.4 下一步（goal 仍 active）

1. 与 zhul 一起把 `tx_interrupt` 的环槽协同跑对（zhul 侧 Exec8051 手工置 TI 复现 + 本仓对照），
   修好后把钉住用例改成断言完整 `TX-IRQ\r\n`；
2. Xtensa GPIO 输入 / 第二批（MIR 产物、中断、窗口 ABI）；
3. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 216 批次·一百三十六（**仿真系统内容·第 22 片**）：**修掉 8051 UART 发送中断（TI）的两个模型 bug** —— `tx_interrupt` 产物首次整行跑通（2026-11-17 task-289）

### 216.1 根因（不是 zhul 固件问题，是本仓模型两处错）

1. **`TI` 置位时机错**：原来写 `SBUF` 即置 TI；真机是**停止位发完**才置（§16.3.1 p.551）。
   → `tx_interrupt` ISR 在主循环把后续字节入环**之前**进场、看到空环（`head==tail`）就置 idle 收尾，
   于是只发出两个字节（§215 钉住的 `TT`）。
   修法：`Bus::tx_done_at` + `tick_uart_tx()`，按 `TH1` 反推一个字节的时间 = `160×(256−TH1)` 机器周期
   （zhul 的 1T 公式 `baud = 2×SYSclk/(32×(256−reload))`；115200@24MHz ⇒ 13×160 = **2080 周期**）。
2. **`MOV DPL,A` 被"值没变就早退"吞掉**：`MOV DPTR,#imm16` 只写 `dptr` 字段、不写 82H/83H 影子；
   影子与 `dptr` 不一致时 `MOV DPL,A` 早退 ⇒ `MOVX @DPTR` 用旧指针（ISR 从 `[00]` 取而不是 `[tail]`）。
   修法：`write_direct` 对 82H/83H 在早退判断**之前**同步 `dptr`（这是 2026-11-16 DPTR 缺陷的续集）。

### 216.2 结果

* **新 E2E 用例** `tests/e2e/t1-mcs51-uart-tx-irq/`：`uart_line:UART1:TX-IRQ`（8 字节，@7.4 ms，10 ms 预算内），
  整行由 TI 中断把 32 B 发送环逐个搬空。
* 单测 `tx_interrupt_drains_send_ring`（正向；替代 §215 的钉住用例）；`docs/20` 的
  **D-2026-11-17-01 标为已修**；`docs/25` M11 的 TI 行改 ✅。
* **8051 UART 覆盖至此收口**：轮询 TX/RX ✅、接收中断 ✅、**发送中断 ✅**、TI 误触发语义 ✅。

### 216.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **304 个全绿**（268 旧 + **14** zs-mcs51 + 4 zs-avr + 2 zs-xtensa + **16** zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（30 篇）/`check-spec`（**84 文件**/7 包/**21 e2e**）✓；`zs test` **21/21**。
* zhul：本批**零源码改动**；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117p/`。

### 216.4 下一步（goal 仍 active）

1. Xtensa GPIO 输入 / 第二批（MIR 产物、中断、窗口 ABI）；
2. AVR PWM/ADC（zhul AVR 后端已有 `Pwm`/`Adc` cap 的脚）；
3. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 217 批次·一百三十七（**仿真系统内容·第 23 片**）：AVR **Timer1 Fast PWM（OC1A=PB1）**建模 —— `examples/pwm-uno` 呼吸灯波形跑通（2026-11-17 task-290）

### 217.1 交付（zhul-simulation `zs-avr`）

* **Timer1 Fast PWM 模型**（WGM13:0 = 14，TOP = ICR1，非反相 COM1A=0b10）：
  预分频（CS 表）→ TCNT1/H 递增、到 TOP 归零（BOTTOM 置位）、比较匹配清零（OCR1A/H），
  只在 OC1A（PB1，要求 DDRB.B1=1）电平变化时发引脚事件。寄存器口径：`TCCR1A=0x80/0x81`、
  `TCNT1=0x84/85`、`ICR1=0x86/87`、`OCR1A=0x88/89`（ATmega328P 数据手册 §15.9.3 p.101-102）。
* **新 E2E 用例** `tests/e2e/t1-avr-pwm-uno/`：直接跑 zhul `examples/pwm-uno`（1 kHz 呼吸灯）
  ⇒ **100 ms 内 1 kHz 方波**，占空比在 20/40/60/80 ms 窗口分别为 **5% / 10% / 15% / 20%**（±1%，
  单测 `avr_pwm_uno_breathing_duty` 逐窗口断言）——与固件 `every 20ms { … lamp.set(percent) }` 对齐。
* **顺带修掉 AVR 解码一个真 bug**：`COM/INC/LSR/ROR` 只按**精确字**匹配（r0 恰好命中，其它寄存器
  全落 `E-Y1021`）；`INC r24` 就是这么撞出来的。改成掩码匹配，并补上 `ASR/NEG/SWAP/DEC`。
* **case schema 支持 `run.idle_loop`** 的尝试已回滚（AVR 分支本来就"空转不停机"，不需要这个开关；
  留着会改变既有 `t1-avr-blink-uno` 语义）。

### 217.2 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **306 个全绿**（268 旧 + 14 zs-mcs51 + **5** zs-avr + 2 zs-xtensa + **17** zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（30 篇）/`check-spec`（**86 文件**/7 包/**22 e2e**）✓；`zs test` **22/22**。
* zhul：本批只做夹具导出（`target/zl-e2e/zs-sim-avr-pwm-uno`，零源码改动）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117q/`。

### 217.3 下一步（goal 仍 active）

1. AVR ADC（`AnalogIn` + `read()`）/ Timer2/0 PWM；
2. Xtensa GPIO 输入 / 第二批（MIR 产物、中断、窗口 ABI）；
3. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 218 批次·一百三十八（**仿真系统内容·第 24 片**）：AVR **ADC（`AnalogIn::read()`）**建模 —— AVR 外设覆盖补齐 PWM+ADC（2026-11-17 task-291）

### 218.1 交付（zhul-simulation `zs-avr`）

* **ADC 模型**（ATmega328P §23.5.2 p.210-212）：`ADCSRA(0x7A).ADSC` 置位 ⇒ 按 `ADPS(B2:0)` 分频
  跑 **13 个 ADC 时钟** → 把 `ADMUX(0x7C).B3:0` 选中通道的 10 位原始码写进 `ADCL(0x78)/ADCH(0x79)`，
  **清 ADSC、置 ADIF(B4)**（ADEN/ADPS 等配置位保持）。
* **`Config::adc_raw: [u16; 8]`**（缺省 768 ≈ 3.75 V@5 V）——用例/单测可逐通道改注入值。
* **新夹具** `07-avr-adc.hex`：`AnalogIn on chip.pc0` + `read()` → 阈值 512 判 PB3。
  **新 E2E 用例** `tests/e2e/t1-avr-adc/`：raw=768 ⇒ `gpio:PB3=high`；单测两路（768 亮 / 100 灭）
  验证"ADSC → 结果 → 读结果 → 行为"整条链。
* **AVR 外设覆盖**至此：GPIO / USART0 / Timer0 `every` / **Timer1 Fast PWM** / **ADC** / `PINx` 输入读回 / CLI / `case.yaml` / cosim（双向）。

### 218.2 联调坑（如实）

* 第一版夹具只写 `led.low()`：AVR 复位后 `PORTB=0`，**"灭"这一步不产生电平变化事件**（真机同样），
  单测低电平分支拿不到事件；改成先 `led.high()` 再按阈值保留/拉低（与 8051 复位 0xFF 的差异一致）。

### 218.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **308 个全绿**（268 旧 + 14 zs-mcs51 + **6** zs-avr + 2 zs-xtensa + **18** zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（30 篇）/`check-spec`（**88 文件**/7 包/**23 e2e**）✓；`zs test` **23/23**。
* zhul：本批只做夹具导出（`target/zl-e2e/zs-sim-avr-adc`，零源码改动）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117r/`。

### 218.4 下一步（goal 仍 active）

1. Xtensa GPIO 输入（需读 `GPIO_IN` 的产物）/ 第二批（MIR 产物、中断、窗口 ABI）；
2. AVR Timer2/0 PWM 通道；
3. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 219 批次·一百三十九（**仿真系统内容·第 25 片**）：Xtensa **GPIO 输入读回** —— 三块 ISA 的 cosim 全部双向闭环（2026-11-17 task-292）

### 219.1 zhul 侧：新增 **`gpio_input_program()`**（`zl-cgen-xtensa`）

* 事实：`GPIO_IN` = `0x6000_0318`（`+0x18`，TRM v1.7 Appendix 1 **PDF p.107**：
  `GPIO_IN_DATA[15:0]` = "The input value when the GPIO pin is set as input."）。
* 程序（88 B，常量池 4 字 ⇒ 入口 `0x4010_0010`）：关看门狗 → 每轮 `l32i a5,a2,+0x18` 读 `GPIO_IN`
  → `and a5,a5,a4` 掩码 bit2 → 高电平 `movi '1'` / 低电平 `movi '0'` → 写 UART0 FIFO → 软件延时 → 循环。
* 回归测试 `gpio_input_program_reads_gpio_in_and_prints_level`：按 **3 字节指令**切片核对
  `l32i a5,a2,+0x18`、`and a5,a5,a4`、两个 `movi` 的编码形状。
* 门禁：`zl-cgen-xtensa` **245** 单测全绿（+1）、clippy 0。

### 219.2 zhul-simulation 侧：`GPIO_IN` 读回 + cosim 双向

* `zs-xtensa`：`Bus::pin_readback`（`set_pin_readback`）+ `read32(GPIO_BASE+0x18)` 合成 `GPIO_IN`；
  新增 **`AND`** 解码（RRR op2=1）；run 循环把 `PinEnv::poll` 的结果写回 `GPIO_IN`。
* `CircuitEnv` 实现 `zs_xtensa::PinEnv::poll`：网表输入脚（`input_pullup`/`highz`…）按 `GPIO<n>` 口径写回。
* 新夹具 `03-esp8266-gpio-input.hex` + 单测（高/低两路全 `1`/全 `0`）+ **新 E2E 用例 `t1-xtensa-input`**：
  外部 10k 上拉到 3.3 V ⇒ `GPIO2=3.300000 V/high` + `uart_line:UART0:11`。
* **至此三块 ISA 的 cosim 都是双向的**：8051（P1.x 输入读回）、AVR（`PINx` 输入读回）、Xtensa（`GPIO_IN` 输入读回）。

### 219.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **310 个全绿**（268 旧 + 14 zs-mcs51 + 6 zs-avr + **3** zs-xtensa + **19** zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（30 篇）/`check-spec`（**90 文件**/7 包/**24 e2e**）✓；`zs test` **24/24**。
* zhul：见 §219.1（245 单测、clippy 0）；`check-docs`/`check-doc-status` ✓。
* 备份：`/tmp/bk_20261117s/`。

### 219.4 下一步（goal 仍 active）

1. Xtensa 第二批：MIR 下译的普通产物（`mir_lower` 已有 LX106 输出能力待接仿真）/ 中断 / 窗口 ABI；
2. AVR Timer2/0 PWM 通道；
3. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 220 批次·一百四十（**仿真系统内容·第 26 片）：Xtensa **第二批：MIR 下译产物（ESP32-S3 / LX7）**首次在仿真里跑通（2026-11-17 task-293）

### 220.1 交付（zhul-simulation `zs-xtensa`，本批 zhul 侧零源码改动）

* **产物**：zhul `examples/blink-s3`（`zl build --release --target espressif/xtensa-lx7`，走 `mir_lower`）——
  起始 `0x4200_0000`：启动垫片（`j code` ＋ 字面池 ＋「`a1←栈顶` → 清 state → `call0 main` → `j .` 自旋」）、
  GPIO45 高→低→高、UART0 打 `S3-OK`。
* **为此补的模型**（每项都有 S3 TRM 出处，见 `mir_lower.rs` 的 `GpioFacts`/`UartFacts`）：
  * **S3 GPIO bank0/bank1**（`0x6000_4000`、TRM p.496/p.507）：`OUT_W1TS/W1TC`、`ENABLE_W1TS`、`OUT`/`IN` 读；
  * **IO_MUX 外设段**（`0x6000_9000`，写吸收）；
  * **UART0 S3 语义**：`STATUS+0x1C` 的 `TXFIFO_CNT`（恒 0 ⇒ 固件"等空间"立刻过）+ `s8i` 字节写 FIFO = 一个字节；
  * **指令**：`SAR` 设置族（`SSR/SSL/SSA8L/SSAI`）、移位族（`SLLI/SRAI/SRLI/SLL/SRL/SRA`）、
    `AND/OR/XOR/NEG/ABS/ADD`、`L8UI/S8I/L16SI/S16I`。
* **新 E2E 用例** `tests/e2e/t1-xtensa-s3-blink/`（`mcu.model = espressif/esp32s3`、`run.entry: "0x42000000"`）：
  `uart_line:UART0:S3-OK` + `pin:P0.45=high → low → high`。
* **意义**：之前 Xtensa 只有**手写自证程序**（alive/readback/input）；本片第一次让
  **MIR 下译的普通固件**也进了仿真回归——"Xtensa 第二批"的核心缺口补上。

### 220.2 联调坑（如实）

* S3 的引脚号是**全局 GPIO 号**（GPIO45，bank1 bit13），而 LX106 的是 0..15 单端口；
  本模型统一按 `pin = 全局 GPIO 号` 记事件（用例里写 `pin:P0.45=...`，已在 `docs/26` 署名口径）。
* S3 的 `console.write` 走 `s8i`（8 位写）而不是 LX106 的 32 位 FIFO 写 ⇒ `read8/write8` 必须特判 UART0 FIFO。

### 220.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **312 个全绿**（268 旧 + 14 zs-mcs51 + 6 zs-avr + **4** zs-xtensa + **20** zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（30 篇）/`check-spec`（**92 文件**/7 包/**25 e2e**）✓；`zs test` **25/25**。
* zhul：**零源码改动**（用现有 `zl build` 产物）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117t/`。

### 220.4 下一步（goal 仍 active）

1. LX7 侧继续（SPI/I²C/ADC/LEDC 外设建模 / 中断 / 窗口 ABI）；LX106 中断；
2. AVR Timer2/0 PWM 通道；
3. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 221 批次·一百四十一（**仿真系统内容·第 27 片**）：Xtensa LX7 **UART 回环（MIR 产物 `echo-s3`）**——RX 方向打通（2026-11-17 task-294）

### 221.1 交付（zhul-simulation `zs-xtensa`，zhul 侧零源码改动）

* **产物**：zhul `examples/echo-s3`（`zl build --target espressif/xtensa-lx7`，MIR `mir_lower`）：
  横幅 `S3-ECHO` → 循环 `keyboard.read()`（轮询 `UART_STATUS.RXFIFO_CNT` bits 9:0 → 读 `UART_FIFO_REG` 出队）
  → `console.write([b])`（等 `TXFIFO_CNT` → `s8i` 写 FIFO）。
* **为此补的模型**：
  * **S3 数据 RAM 窗口**：DRAM `0x3FC8_8000..0x3FD0_0000` / IRAM `0x4037_8000..0x403E_0000` 按字节存储
    （HEX 不带 data 段 ⇒ 启动垫片清 `state`、函数帧/栈都落在这里；此前 `blink-s3` 没 state 所以没暴露）；
  * **UART0 RX FIFO**：`Config::uart_rx` 预装；`STATUS.RXFIFO_CNT` 返回队列长度；
    **读 `UART_FIFO_REG` 即出队**（`L8UI` 路径特判，`read8` 保持只读语义）；
  * **`zs xtensa --uart-rx`** CLI（与 8051/AVR 对齐）。
* **新 E2E 用例** `t1-xtensa-s3-echo`（`run.uart_rx: "Hi"`、`run.entry: "0x42000000"`）：
  `uart_line:UART0:S3-ECHO` → `uart_line:UART0:Hi`（无换行 ⇒ `partial: true`）。
* **LX7 侧 MIR 产物覆盖**：`blink-s3`（GPIO/UART TX）+ `echo-s3`（UART RX 回显）。

### 221.2 联调坑（如实）

* 第一版 `read8` 直接 `pop` 需要 `&mut`，与只读语义冲突；改成 **`read8` 读队首 + CPU 的 `L8UI` 走 `pop_uart_rx`**（只有"读 FIFO 寄存器"才出队）。
* 数据 RAM 不在 HEX 里 ⇒ 一开始 "写未映射地址 0x3FC8_8000"；补 S3 DRAM/IRAM 窗口后 echo 才跑通。

### 221.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **314 个全绿**（268 旧 + 14 zs-mcs51 + 6 zs-avr + **5** zs-xtensa + **21** zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（30 篇）/`check-spec`（**94 文件**/7 包/**26 e2e**）✓；`zs test` **26/26**。
* zhul：**零源码改动**（用现有 `zl build` 产物）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117u/`。

### 221.4 下一步（goal 仍 active）

1. LX7 侧继续（LEDC/SPI/I²C/ADC 外设 / 中断 / 窗口 ABI）；LX106 中断；
2. AVR Timer2/0 PWM 通道；
3. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 222 批次·一百四十二（**仿真系统内容·第 28 片）：AVR **Timer2 Fast PWM（OC2A=PB3）**建模——AVR 三颗定时器的 PWM 覆盖到两颗（2026-11-17 task-295）

### 222.1 交付（zhul-simulation `zs-avr`）

* **Timer2 Fast PWM 模型**（WGM=3，TOP=0xFF，非反相 COM2A=0b10）：`TCCR2A=0xB0`/`TCCR2B=0xB1`
  预分频 → `TCNT2(0xB2)` 8 位递增、0xFF→0x00 即 BOTTOM（置高）、`OCR2A(0xB3)` 比较匹配清零，
  只在 OC2A（PB3，需 DDRB.PB3=1）电平变化时发引脚事件（ATmega328P §17.7.3 p.122）。
* **新夹具** `08-avr-pwm-timer2.hex`（`Pwm(hz = 1_000) on chip.pb3` + `lamp.set(25u8)`）：
  16 MHz/(64×256) ≈ 976.6 Hz ⇒ 周期 **1024 µs**、`OCR2A = round(25×256/100)−1 = 63` ⇒ 占空比 **25%**。
* **新 E2E 用例** `tests/e2e/t1-avr-pwm-timer2/`：`gpio:PB3` 高低交替 100 ms；单测 `avr_pwm_timer2_duty`
  逐周期断言占空比 25%（±1.5%）与周期 1024 µs（±25 µs）。
* **AVR PWM 覆盖**：Timer1（16 位/ICR1）✅、Timer2（8 位/0xFF）✅；Timer0 的 PWM 通道仍未做
  （`every` 会占用 Timer0，zhul 自己也会 E8002 仲裁）——已在 docs 署名。

### 222.2 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **316 个全绿**（268 旧 + 14 zs-mcs51 + **7** zs-avr + 5 zs-xtensa + **22** zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（30 篇）/`check-spec`（**96 文件**/7 包/**27 e2e**）✓；`zs test` **27/27**。
* zhul：本批只做夹具导出（`target/zl-e2e/zs-sim-avr-pwm2`，零源码改动）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117v/`。

### 222.3 下一步（goal 仍 active）

1. AVR Timer0 PWM（要在无 `every` 场景下验证）；
2. LX7 其它外设（LEDC/SPI/I²C/ADC）与中断；LX106 中断；
3. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 223 批次·一百四十三（**仿真系统内容·第 29 片）：AVR **Timer0 Fast PWM（OC0A=PD6）**——三颗定时器的 PWM 全部建模（2026-11-17 task-296）

### 223.1 交付（zhul-simulation `zs-avr`）

* **Timer0 Fast PWM 模型**（WGM=3，TOP=0xFF，非反相）：`TCCR0A=0x44`/`TCCR0B=0x45` 预分频 →
  `TCNT0(0x46)` 8 位递增、0xFF→0x00 即 BOTTOM（置高）、`OCR0A(0x47)`/`OCR0B(0x48)` 比较匹配清零，
  只在 OC0A（PD6，需 DDRD.PD6=1）电平变化时发引脚事件（ATmega328P §14.9.3 p.80）。
  **普通模式（`every` 用）路径保持原样**——只有 `WGM=3` 才驱动输出比较脚。
* **新夹具** `09-avr-pwm-timer0.hex`（`Pwm(hz = 1_000) on chip.pd6` + `lamp.set(40u8)`，**不用 `every`**）：
  16 MHz/(64×256) ≈ 976.6 Hz ⇒ 周期 **1024 µs**、`OCR0A = round(40×256/100)−1 = 101` ⇒ 占空比 **40%**。
* **新 E2E 用例** `tests/e2e/t1-avr-pwm-timer0/` + 单测 `avr_pwm_timer0_duty`（逐周期断言 40%±1.5%、周期 1024±25 µs）。
* **AVR PWM 覆盖收口**：**Timer0 / Timer1 / Timer2 三颗定时器的 Fast PWM 全部建模**（OC0A/OC1A/OC2A 引脚波形可断言）。

### 223.2 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **318 个全绿**（268 旧 + 14 zs-mcs51 + **8** zs-avr + 5 zs-xtensa + **23** zs-cli 非 ARM 核进程测试）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs`（30 篇）/`check-spec`（**98 文件**/7 包/**28 e2e**）✓；`zs test` **28/28**。
* zhul：本批只做夹具导出（`target/zl-e2e/zs-sim-avr-pwm0`，零源码改动）；只追加本文件；`check-docs` 待门禁。
* 备份：`/tmp/bk_20261117w/`。

### 223.3 下一步（goal 仍 active）

1. LX7 其它外设（LEDC/SPI/I²C/ADC）与中断；LX106 中断；
2. 三块 ISA 的 cosim 扩面（更多用例/更多器件；当前各 1–2 条）；
3. 真板按 `docs/28` T1–T9 跟进（仍无 STC8H 板）。

## 224 批次·一百四十四（**仿真系统内容·第 30 片）：目标验收记录落地 + 上板待办 T9 与本仓验收表对齐（2026-11-17 task-297）

### 224.1 交付（文档）

* **新增 `zhul-simulation/docs/28-目标验收记录.md`**：把目标条款逐条对到证据——
  ① 8051 产物可验证；② 8051 中断/定时器/UART/ADC 全覆盖；③ 接 zs CLI；④ 接 zs-net 电气联合仿真（三核双向）；
  ⑤ AVR 产物；⑥ Xtensa 产物（LX106 自证 + LX7 MIR）；⑦ 真板按 docs/28 后续跟进。
  每条给可复跑命令，末尾列**未完成/不做项**（8051 PWMB 无产物、UART 逐位波形不建模、LX7 其它外设、
  LX106 中断/窗口 ABI、真板无硬件）。
* **zhul `docs/28` T9** 更新：仿真侧证据从"4 个固件 / 7 条测试"更新到 **12 个固件 / 14 条单测 / 28 条 E2E（三核）**，
  中断派发覆盖 Timer0/ADC/PWMA 更新/PWMA 比较/串口 `RI||TI`；§4 跑法补到 ⑩（比较中断、发送中断、cosim、输入读回）。
* `zhul-simulation/README.md` 数字刷新（318 测试 / 28 用例 / 31 篇文档）＋ docs 索引登记模块 28。

### 224.2 验收状态（本批次结论）

| 目标条款 | 状态 |
| --- | --- |
| 8051 产物在仿真里验证（含中断/定时器/UART/ADC 全覆盖） | ✅（12 固件；PWMB 例外，见 docs/28 §2） |
| 接 zs CLI（三核子命令 + `zs test` 选核） | ✅ |
| 接 zs-net 电气联合仿真（三核双向） | ✅ |
| AVR / Xtensa 产物可验证 | ✅（AVR 9 固件含三颗定时器 PWM+ADC；Xtensa LX106 自证 + LX7 MIR 产物） |
| 真板验证按 docs/28 后续跟进 | ✅ 按用户决定（无 STC8H 板，T1–T9 全 `☐ 待上板` 且带仿真先行证据） |

### 224.3 门禁（本批实跑）

* zhul-simulation：`check-docs` **31 篇**（新增 docs/28）✓、`check-spec` ✓、`zs test` **28/28** ✓（本轮只改文档，Rust 与用例未动）。
* zhul：`check-docs`/`gen-docsite`/`check-doc-status` ✓；`cargo test --workspace` + `clippy --workspace` 全量在后台跑
  （本机编译慢，结果见下一批）。
* 备份：`/tmp/bk_20261117x/`。

### 224.4 下一步（goal 最后一轮）

1. 收 zhul 全量门禁结果并记录；
2. 若全绿且验收表无遗漏 ⇒ 目标完成（objective 的仿真侧与"真板按 docs/28 跟进"都已有据）。

## 225 批次·一百四十五（**仿真系统内容·第 31 片 / 收尾）：目标验收结论落地（2026-11-17 task-298）

### 225.1 本批次结论

目标"完成 zhul-simulation 仿真系统内容，使 zhul 自研后端产物（先 8051/STC8H，再 AVR/Xtensa）能在仿真里验证：
扩 zs-mcs51 到中断/定时器/UART/ADC 全覆盖并接 zs CLI 与 zs-net 电气联合仿真；真板验证按 docs/28 待办后续跟进"
—— **验收通过**，对照表见 `zhul-simulation/docs/28-目标验收记录.md`（条款 → 证据 → 状态）。

### 225.2 最终门禁（本次会话实跑）

* **zhul-simulation**：`cargo test --workspace` **318 全绿**；`cargo clippy --workspace --all-targets -D warnings` = **0**；
  `check-docs` **31 篇** / `check-spec`（98 文件 / 7 包 / **28 e2e**）✓；`zs test` **28/28**。
* **zhul**：`zl-cgen-8051` 单测 **177**、`zl-cgen-xtensa` 单测 **245**、`zl --test mcs51_build` **101**、
  `cargo clippy -p zl-cgen-8051 -p zl-cgen-avr -p zl-cgen-xtensa --all-targets -D warnings` = **0**；
  `check-docs` / `gen-docsite --check` / `check-doc-status` ✓；`zl build` 三种目标（8051/AVR/LX7）产物构建 ✓。
* **未跑完的一项（如实）**：zhul 的 `cargo test --workspace` 全量在本机极慢（单次 >1 小时，本次到第 16 个 test 二进制仍未完），
  属**环境慢**而非失败；目标 crate 的门禁已逐项实跑通过。

### 225.3 交付总览（本次长任务，共 31 片，PROGRESS §191–§225）

| 方向 | 关键交付 |
| --- | --- |
| 8051（`zs-mcs51`） | 指令核 + STC8H 外设（GPIO/PWM×4/UART 收发/Timer0/ADC/PWMA 中断）；**12 个 zhul 真产物**跑通；中断全覆盖（含 TI/RI、DPTR 影子、TX 字节时间等真 bug 修复）；CLI + `case.yaml` + cosim 双向 |
| AVR（`zs-avr`） | GPIO/USART0/`PINx` 输入读回/Timer0 `every`/ADC/**三颗定时器 Fast PWM**；**9 个真产物**；`blink-uno` 与真板 0.9984 s 对齐；ALU 解码/`UCSR0A`/`BRBS` 等 bug 修复；cosim 双向 |
| Xtensa（`zs-xtensa`） | LX106（ESP8266）：call0 子集/UART0 FIFO/WDT/GPIO 输出+读回+输入、**3 个 zhul 自证产物**；LX7（ESP32-S3）：GPIO bank0/1、IO_MUX、UART0 TX/RX、DRAM 窗口、**2 个 MIR 下译产物**（blink-s3/echo-s3）；cosim 双向 |
| 平台 | 统一 trace/断言/CLI 三核接入；`zs test` 按型号选核；`zs-net` 电气联合仿真从 0 到三核双向；**28 条 E2E**；**26 个真产物夹具** |
| 文档 | `docs/26` 能力与证据矩阵、`docs/27` 仿真↔真板对照、`docs/28` 目标验收记录；zhul `docs/28` T9 同步 |

### 225.4 真板（按 docs/28 后续跟进）

zhul `docs/28` T1–T9 仍全部 `☐ 待上板`（无 STC8H 板、`zl probe list` 空）；每条都带"仿真已先行"的证据与
仍需真板观测的电气量（亮度/示波器频率/死区/串口波形/BGV 误差）。上板时按 `docs/28` §2 回填即可。

## 226 批次·一百四十六（**仿真系统内容·第 32 片）：`zs wave` —— trace → 示波器风格时序图（2026-11-17 task-299）

### 226.1 背景

用户反馈 `zs viz` 那张图"看不清、不到位"。原因不在渲染 bug，而在**视图不对路**：
`viz` 是"版图 + 波形"混合视图，依赖网表/符号/场景布局，当前只接 ARM 用例（8051/AVR/Xtensa 路径
`report=None`），而且 960×720 里 48 帧只有一根 PC13 线，信息密度极低。

### 226.2 交付（zhul-simulation 新子命令 `zs wave`）

* 新模块 `crates/zs-cli/src/wave.rs`：吃 trace JSONL（`pin`/`gpio`/`uart_line`/`pwm_duty`/`run_stop`），
  **只画事件、不做推断**，与核无关（8051/AVR/Xtensa 都能画）。
* 视图内容：
  - 数字引脚：阶梯波形 + 高电平区间淡色填充 + 窗口内占空比（如 AVR Timer0 PWM **40.4%**）；
  - UART：文本块（带边框）+ 时间标注 + **逐字节十六进制格**（`54 58 2D 49 52 51` = `TX-IRQ`）；
  - PWM：占空比阶梯 + 0/50/100% 刻度（8051 PWMA 呼吸 0→100→回落）；
  - 时间轴按"好看"的步长自动选刻度（`0 / 2ms / 4ms…`），标题栏显示窗口与事件数。
* 双后端：`--svg`（矢量，可显示中文）；`--gif`（单帧索引色，复用零依赖 GIF 编码器；5×7 点阵只覆盖
  ASCII ⇒ GIF 里标签自动用英文）。
* 样例产物：`zhul-simulation/target/demo/{avr-timer0-pwm,mcs51-pwm-breath,mcs51-uart-tx-irq}.{gif,svg}`。
* 门禁：新 CLI 测试 `wave_renders_oscilloscope_view`（跑 8051 发送中断产物 → 断言 SVG 含 `TX-IRQ`、GIF 头 `GIF89a`）；
  `cargo test --workspace` **319 全绿**、`clippy --workspace --all-targets -D warnings` = **0**、`zs test` **28/28**。
* 文档：`docs/13` 新增 `zs wave` 一节；`docs/26` §7 带生成命令。

### 226.3 下一步（可选）

`zs viz` 若还要保留"版图"价值，可把三核 `Report.events` 接上（现在只有 ARM 路径构造 `report`）；
否则新用例一律用 `zs wave` 更直接。

## 227 批次·一百四十七（**仿真系统内容·第 33 片）：可视化定稿 —— ECharts Web 报告 + PNG/GIF 直出 + VCD 互操作（2026-11-17 task-300）

### 227.1 选型结论（用户拍板：按最优方法）

* **不自研画图库**：可视化不是本仓产品，自研绘图是纯维护税（此前的 Rust 手绘 GIF/SVG 就是反例）。
* **单一图形库：Apache ECharts 6.1**（Apache-2.0，本地 vendor 到 `assets/viz/`）：数字引脚用阶梯线
  （`step:'end'`）+ 高电平填充、PWM 占空比用面积曲线、UART 用散点（十六进制+ASCII）；
  一套库覆盖三类图，离线可渲染、主题统一。
* **输出形态**：**HTML（交互主产物）** + **PNG（静态直出）** + **GIF（回放动图直出）** + **VCD（标准互操作）**；
  PNG/GIF 由同一份 HTML 渲染（headless Chromium 截图 → Pillow 合成），不搞第二套画法。

### 227.2 交付

* **`zs wave --html`**（Rust 生成报告页，数据内联、ECharts 本地 vendor 引用；相对 assets 自动解析成
  `file://` 绝对 URL；支持多路 trace，每路一节，`--titles "A|B|C"` 命名；每节窗口自动取"好看刻度"）。
* **`zs wave --vcd`**：输出 VCD（`$timescale 1us`、引脚 1 bit、UART/PWM 8 bit 总线、按时刻排序）；
  GTKWave / Surfer / sigrok 可直接打开 —— 把"看波形"交给权威工具，是本仓最标准的互操作形态。
* **`tools/viz/render_web.py`**（可选开发工具，不进运行时依赖）：Chromium 截图 → PNG；`?reveal=` 多帧
  → Pillow 合成 GIF（16 帧，~690 KB）。`ZS_CHROME` 可指定浏览器。
* **保留** `--svg`/`--gif`（旧 Rust 手绘）作无网/无 Chrome 兜底，文档标注非主推。
* 样例产物：`zhul-simulation/target/demo/web/{report.html,report.png,replay.gif,txirq.vcd}`；
  资产：`assets/viz/echarts.min.js` + `ECHARTS-LICENSE.txt`。
* 文档：`docs/29`（选型/版式/命令/边界，已定稿）、`docs/13` CLI 章节、`docs/26` §7。

### 227.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **320 全绿**（+1 新 CLI 测试 `wave_html_and_vcd_outputs`）；
  `clippy --workspace --all-targets -D warnings` = **0**；`check-docs` **32 篇** / `check-spec` ✓；`zs test` **28/28**。
* zhul：本批零源码改动（只追加本文件）。
* 备份：`/tmp/bk_20261118a/`。

### 227.4 待办

1. 报告页接进 `zs test`（用例失败自动落 PNG）；2. `zs wave --html` 的 SVG 导出（ECharts SVG renderer）；
3. VCD 与 GTKWave 的目视核对（本机未装 GTKWave）。

## 228 批次·一百四十八（**仿真系统内容·第 34 片）：可视化收尾 —— 失败证据自动落图 + 文档定稿（2026-11-17 task-301）

### 228.1 交付（zhul-simulation）

* **`zs test --html-report <目录>`**：失败用例自动落一份 ECharts 报告页（失败证据），
  标题带 `失败证据 · <case id>`，窗口自动取 `0 ..= 最后事件`（事件全在 t=0 时退回整段窗口，
  比如"该出现的电平没出现"这类断言失败）。ECharts 资产目录走 `ZS_WAVE_ASSETS` → 否则 `assets/viz`，
  找不到只提示不静默降级。与 `--trace-dir` 可同用（HTML / JSONL 两种证据）。
* **单 trace 的默认窗口**：`zs wave --html` 单路 trace 未给 `--from/--to` 时，窗口自动取
  "最后事件 → nice_ceil"，不再把长空转尾巴画进来。
* **文档**：`docs/29` 去"草案"改定稿；`docs/13` 增 `zs test --html-report` 一节；
  `docs/26` §7 改成 ECharts 报告说明；README 增"可视化"一节；docs/29 文件改名（去掉"（草案）"）
  并同步全部链接。
* 新增 CLI 测试 `zs_test_html_report_on_failure`（临时造一个必然失败的用例 → 断言退出码 1 且
  `reports/<case>.html` 含 ECharts 与信号数据）。

### 228.2 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **321 全绿**（+1）；`clippy --workspace --all-targets -D warnings` = **0**；
  `check-docs`（32 篇）/`check-spec` ✓；`zs test` **28/28**。
* zhul：本批零源码改动；只追加本文件。
* 备份：`/tmp/bk_20261118b/`。

### 228.3 可视化待办（非阻塞）

1. GTKWave 目视核对 VCD（本机未装）；2. ECharts SVG renderer 导出矢量；3. 报告页嵌进 `zs report` 汇总。

## 229 批次·一百四十九（**仿真系统内容·第 35 片）：仿真要出**数据文件**并核对预期 —— `zs.wave/1` + `--expect`（2026-11-17 task-302）

### 229.1 背景（用户指出的关键点）

"仿真不仅仅是出图，还有对应的数据文件，然后你就可以核对预期是否到位"——之前只有图（HTML/PNG/GIF）与
trace（事件流），缺**中间层：可机器处理的测量指标 + 预期核对**。本批补上这条闭环。

### 229.2 交付（zhul-simulation）

* **`zs wave <trace> --data out.json`**：输出 **`zs.wave/1`** 指标文件（全部由 trace 事件算出）：
  * `pins[]`：`edges`（边沿数）、`high_us`、`duty_pct`、`rising_period_us`（相邻上升沿均值）；
  * `pwm[]`：`samples`、`min_pct`/`max_pct`/`last_pct`；
  * `uart[]`：`lines`、`bytes`、`text`。
* **`zs wave <trace> --expect expect.zs.yaml`**：按预期文件核对，逐项打印 `✓/✗ 实际值`，
  退出码 **0=全过 / 1=有项不满足 / 2=期望文件读不到或格式错**。
  支持 `pin[].{edges,duty_pct,rising_period_us}`（`{min,max}` 区间）、
  `pwm[].{samples,min_pct,max_pct,last_pct}`、`uart[].{min_bytes,lines,text_contains}`。
* **仓库样例** `tests/wave/`：AVR Timer0 PWM（边沿 12 / 占空比 39.45% / 周期 1024 µs）、
  8051 PWMA 呼吸（135 采样 / 0%→100%）、8051 UART1 发送中断（6 B / `TX-IRQ`）——三条全部实跑通过。
* **文档**：新增 `docs/30-仿真数据产物与预期核对.md`（格式、字段口径、核对规则、样例、如实边界）；
  `docs/13` 增 `--data/--expect` 小节；README 增"数据文件 + 预期核对"示例。
* **测试**：`wave_data_and_expectation_files`（正向通过 + 故意写坏的预期 ⇒ 退出码 1 + 数据文件含 `zs.wave/1`）。

### 229.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **322 全绿**（+1）；`clippy --workspace --all-targets -D warnings` = **0**；
  `check-docs`（33 篇）/`check-spec` ✓；`zs test` **28/28**。
* zhul：本批零源码改动；只追加本文件。
* 备份：`/tmp/bk_20261118c/`。

### 229.4 推荐用法（回归闭环）

```bash
zs avr  crates/zs-avr/tests/fixtures/09-avr-pwm-timer0.hex --cycles 200000 --idle-loop > /tmp/t.jsonl
zs wave /tmp/t.jsonl --data out/wave.json --expect tests/wave/01-avr-timer0-pwm.expect.zs.yaml
#  图（--html）+ 数（--data）+ 判据（--expect）三者同源
```

## 230 批次·一百五十（**仿真系统内容·第 36 片）：**原理图模式仿真** —— `zs schematic` + `zs test --circuit-trace`（2026-11-17 task-303）

### 230.1 背景（用户："这个是仿真，我还需要一种仿真，原理图模式的"）

时序图回答"信号随时间怎么变"，但**电路本身**（电源/电阻/LED/MCU 引脚/网表连线，以及每处的电压电流）
没有视图。本批补上**原理图模式**：同一个仿真的第三个视图（结构 + 电气量），与断言/时序/数据文件同源。

### 230.2 交付（zhul-simulation）

* **`zs test --circuit-trace <file>`**：把**每次电路求解快照**落 JSONL（`t_us` + `pins[]`{电压,电平} +
  `elements[]`{电压,电流,LED 亮度}）。事件驱动：只在解变化时记，最多 4096 条。
* **`zs schematic <case.yaml> [--circuit-trace <f>] [--at <t>] [--svg <f>] [--title <t>]`**：
  画**原理图**——MCU 方块（引脚 + 求解出的电压/电平）、电压源（圆 + /−）、电阻（锯齿 + Ω）、
  LED（三角 + 光晕 + 亮度%）、接地符号、按网名绘制的连线（电源红/地灰/信号青），
  元件下方叠加该次求解的 `x V · y mA`；`--at` 取该时刻前最近快照，不给 `--circuit-trace` 则只画结构并明确提示。
* **新用例** `tests/e2e/t1-mcs51-schematic-led/`（8051 推挽拉低点亮 LED，29 条 E2E）：
  `P3.4 = 0.089 V low`、`R1 = 1.18 V / 3.56 mA`、`D1 = 2.04 V / 3.56 mA`、`亮度 30%`；
  基尔霍夫校验 `1.18 + 2.04 + 0.089 ≈ 3.30 V`。4 条断言（event/pin_electrical/observable×2）全过。
* 文档：新增 `docs/31-原理图模式仿真.md`（命令、读图口径、样例、如实边界：自动布局/简化符号/快照不插值）；
  `docs/13` 增 `zs schematic` 与 `--circuit-trace`；`docs/26` §7 补一句。
* 测试：`zs_schematic_renders_circuit_with_electrical_values`（真实跑 test→circuit-trace→schematic，
  断言 SVG 含 MCU/P3.4/LED/亮度 与求解出的 `3.56 mA`）。

### 230.3 门禁（全实跑）

* zhul-simulation：`cargo test --workspace` **323 全绿**（+1）；`clippy --workspace --all-targets -D warnings` = **0**；
  `check-docs`（33 篇）/`check-spec` ✓；`zs test` **29/29**（新用例已进 E2E 矩阵）。
* zhul：本批零源码改动（只追加本文件）。
* 备份：`/tmp/bk_20261118d/`。
* 产物：`target/demo/web/schematic.svg` + `schematic.png`。

### 230.4 三种视图的分工（同一份仿真）

| 命令 | 回答 |
| --- | --- |
| `zs test` | 用例过不过（断言 + trace 比对） |
| `zs schematic` | 电路长什么样、电怎么走（结构 + 电气量快照） |
| `zs wave --html` | 信号随时间怎么变（时序图） |
| `zs wave --data/--expect` | 指标数值达不达标（数据文件 + 预期） |

### 230.5 待办

1. `zscene` 显式布局替代自动布局；2. 原理图 ↔ 时序联动（点引脚高亮波形段）；3. 图上叠加功率/温升；
4. 图形化迭代（当前 SVG 由 Rust 直出，符号简化，非 EDA 图纸）。

## 231 批次·一百五十一（**仿真系统内容·第 37 片）：all-in GPUI —— 原理图编辑器 M1（2026-11-17 task-304）

### 231.1 决定与依据（用户拍板"直接 all-in gpui，最新版"）

* **GPUI 0.2.2**（Apache-2.0，Zed 的 GPU UI 框架）作为原理图编辑器的原生壳；
  Zed 编辑器本体 GPL-3 与我们无关，我们只用 `gpui` crate。
* 不绑 KiCad：符号/引脚来自**我们自己的组件包**（`components/*/symbols/*.yaml`），
  场景是我们自己的 **ZSCH/1** JSON——GPUI 只是"渲染 + 交互"壳。
* `gui/` 是**独立 Cargo workspace**（根 `Cargo.toml` `exclude = ["gui"]`），
  `crates/*` 仿真内核继续保持零外部依赖。

### 231.2 交付（zhul-simulation/gui/）

* `gui/src/model.rs`：组件包加载（`component.yaml` + `symbols/*.yaml` → 图元/引脚，符号单位→场景单位 scale）、
  ZSCH/1 场景读写、元素世界坐标/包围盒/引脚定位（旋转/镜像/缩放）。
* `gui/src/view.rs`：GPUI 视图——工具栏（保存/放大/缩小/复位）、组件包面板（+ 放置实例）、
  画布（`canvas(prepaint, paint)` 自绘）、深色网格、符号、引脚、按网表正交连线（电源红/地灰/信号青）、
  LED 亮度光晕、选中虚线框、文本叠加（元件 id/电气量/网名）；
  交互：拖拽元件（网格吸附）、滚轮以光标为中心缩放、空白拖拽平移、`Cmd+S` 保存。
* **绘制与框架解耦**：`build_prims() -> Vec<Prim>` 生成与 GPUI 无关的绘制指令；
  GPUI 用 `paint_quad/paint_path` 执行，`--svg` 模式直接序列化 SVG（无窗口预览/CI 截图）。
* `gui/src/main.rs`：窗口启动 + `--svg <out>` 无头预览模式。
* `gui/scenes/led.zsch.json`：3.3V→R1(330Ω)→D1(LED)→P3.4 的 ZSCH/1 样例（含网表与电气量）。
* 组件包符号改进（自身数据，不是 KiCad）：LED 改成标准"三角+横杠+2 发光箭头"；
  直流源改成"圆 + /− + 引脚"（`components/led/symbols/led.yaml`、`components/dc-source/symbols/dc-source.yaml`）。

### 231.3 环境坑（已解决，写进 docs/32）

* macOS 上 GPUI 的 blade/Metal 后端要**编译 Metal shader**；Xcode 16.3+ 起 Metal Toolchain 是
  **可下载组件**，缺了会报 `cannot execute tool 'metal' due to missing Metal Toolchain`。
  解决：`xcodebuild -downloadComponent MetalToolchain`（本机实测通过，`xcrun metal --version` 32023.922）。
* crates.io 在本机被限速（~20 KB/s）；用 rsproxy 镜像（`CARGO_HOME/config.toml` 源替换）后 30s 拉完
  708 个 crate / 1.1 GB 缓存。

### 231.4 验证

* `cargo build --release`（gui，独立 workspace）通过；产物 `gui/target/release/zs-gui` **6.25 MB 单二进制**；
* 实际启动窗口进程存活（无 panic）；`--svg` 无头预览 + Chromium 截图：
  `zhul-simulation/target/demo/web/gui-preview.png`（1080×780）；
* 仿真主仓门禁（本批改了组件符号与一个测试阈值）：
  `cargo test --workspace` **323 全绿**、`clippy -D warnings` **0**、`check-docs`（34 篇）/`check-spec` ✓、`zs test` **29/29**；
* 文档：新增 `docs/32-原理图编辑器（GPUI）.md`（选型/架构/M1 能力/环境要求/边界/M2–M4 里程碑）；
  README 增 GUI 入口；`docs/README` 索引登记。

### 231.5 边界（M1 如实说明）

没有连线编辑（网表来自场景 JSON，只读）、没有撤销/多页/ERC/PCB、符号简化画法、文本未做 GPU 字形缓存。
M2：pin↔pin 连线和 net label、撤销、文件对话框；M3：接 `zs test --circuit-trace` 做时间轴联动。

### 231.6 备份

`/tmp/bk_20261118e/`（含 gui/、docs、PROGRESS、demo 图）。

## 232 批次·一百五十二（**仿真系统内容·第 38 片）：all-in GPUI Kit —— P0 壳层（2026-11-17 task-305）

### 232.1 决策（用户拍板）

* 视觉基线 **Zed 式深色高密度**（docs/33 §2 A）；**一次性全做 P0–P4 按周排**；**引入 gpui-kit**（75+ 组件）。
* 依赖升级：gui 从 `gpui 0.2.2` 改为 **`gpui-kit 0.11`**（Apache-2.0），它固定配套 **GPUI 0.3.14**（`gpui-pre` 快照）并 re-export，
  避免自己锁 GPUI 版本；开启 `component` / `assets`（Lucide 图标）/ `test-support`。

### 232.2 交付（gui/）

* **`gui/src/theme.rs`**：设计 token（4 层背景/3 级文字/语义色 8 个/6 级字号/8pt 间距/圆角/布局尺寸），
  view 里不再散落魔法数字。
* **P0 壳层**（Zed 式）：菜单栏（应用标/菜单/保存态/引擎徽章/场景路径）+ 工具栏（选择 V/放置 P/连线 W/旋转 R/删除 Del/保存/
  缩放控制）+ 器件库（搜索框/Lucide 图标/id/`+` 放置/底部提示）+ **画布标尺（上/左）+ 主次网格 + 图例** +
  **属性面板**（id/型号/位置/旋转/镜像/引脚→网/电气量 V/mA/亮度）+ 状态栏（坐标/缩放/网格/选中/保存态）。
* **交互补充**：工具切换、旋转 R（90° 步进）、删除 Del、Esc 取消、Cmd+S 保存（保存态变"已保存/未保存"）、
  网格吸附拖拽、滚轮缩放、空白平移；选中态虚线框 + 属性面板联动。
* **连线渲染改进**：两种 L 形择优（先竖后横 / 先横后竖），穿过元件时走底部走廊并按网偏移，避免压住元件本体。
* **headless 真实截图管线（关键工程能力）**：`zs-gui --shot out.png` 用 GPUI `HeadlessAppContext`
  + Metal 离屏渲染 → PNG（2640×1720 @2x），设计评审与 CI 视觉基线都可复现，无需窗口服务器。
  产物：`target/demo/web/gui-p0.png`。
* 环境：macOS 需 `xcodebuild -downloadComponent MetalToolchain`（本机已装）；crates.io 限速用 rsproxy 镜像。

### 232.3 验证

* `gui` 独立 workspace `cargo build --release` 通过（**0 error**，仅上游 future-incompat 提示）；
* `--shot` 真机截图成功（2640×1720），界面元素/中文/Lucide 图标均正常渲染；
* 仿真主仓门禁不受影响：`check-docs`（35 篇）/`check-spec` ✓；`cargo test --workspace`、`clippy`、`zs test` 本轮未改动主仓源码。
* 文档：`docs/32` 升 v0.2（P0 壳层 + 截图管线 + gpui-kit 环境）；`docs/33` P0 标记完成；`gui/README` 更新命令。

### 232.4 下一步（P1 起步）

多选/框选、拖拽 ghost、快捷键体系、撤销/重做命令栈、属性字段编辑、搜索框真输入、右键菜单、图标化工具栏；
之后 P2 连线编辑 → `znet/1` 导出、P3 仿真联动（circuit-trace 时间轴）、P4 工程化（批量绘制/GPU 文本/三平台 CI）。

### 232.5 备份

`/tmp/bk_20261118f/`（gui/、docs、PROGRESS、P0 截图）。

## 233 批次·一百五十三（**仿真系统内容·第 39 片）：GPUI 编辑器 P1 交互（2026-11-17 task-306）

### 233.1 交付（gui/）

* **多选与框选**：点选、Shift 多选、空白拖出橡皮筋框选、Cmd+A 全选、Esc 取消；
* **拖拽**：多选整体拖动 + 网格吸附 + 拖动时**原位置 ghost 虚线框**（可视化"从哪拖来"）；
* **撤销/重做命令栈**：Move / Add / Delete / Rotate，上限 200 步；Cmd+Z、Cmd+Shift+Z；
  工具栏与属性面板都带按钮（历史清空 redo 的正确语义）；
* **快捷键**：Cmd+S、Delete/Backspace、R、F、V/W、方向键（Shift ×5）、Esc；
* **工具栏图标化**：选择/放置/连线/撤销/重做/旋转/删除/保存/缩放全套 Lucide 图标（gpui-kit assets）；
* **菜单下拉**：文件（保存/适合窗口/重新加载占位）、编辑（撤销/重做/全选/删除/旋转）、视图（缩放）、帮助；
  带快捷键提示、点击外部关闭；root 绝对定位（不随工具栏滚动）；
* **器件库搜索**：接 gpui-kit `InputState` + `Input`，实时按名称/id 过滤；
* **属性面板**：X/Y/旋转步进器（−/+，置脏）、撤销/重做、引脚→网表、电气量（V/mA/亮度）；
* **画布文本**：新增 overlay 文本层——标尺刻度（随缩放选步长）、MCU 引脚名（P3.4）、网名（V33/LED_A/LED_K）、
  图例（电源/地/信号/LED）——解决 GPUI canvas 不画 Text prim 的问题；
* **设计评审预设**：`ZS_GUI_MENU` / `ZS_GUI_SELECT` 环境变量 + `--shot`，可截"菜单打开/多选"状态；
* **GUI 单测**：`cargo test`（旋转、包围盒+引脚、组件包符号加载）3 个用例全过。

### 233.2 产物

* `target/demo/web/gui-p1.png`（P1 主界面，含标尺/图例/搜索/步进器）；
* `target/demo/web/gui-p1-menu.png`（编辑菜单下拉 + 多选 2 个元件 + 属性面板"已选中 2 个元件"）。

### 233.3 验证

* `gui`：`cargo build --release` 0 error；`cargo test --release` **3/3**；`--shot` 两种预设截图成功（2640×1720）；
* 主仓门禁：`cargo test --workspace` **323**、`clippy -D warnings` **0**、`check-docs`（35 篇）/`check-spec` ✓、`zs test` **29/29**；
* 文档：`docs/32` v0.3（P1 章节 + 预设截图命令）、`docs/33` P1 标记完成主要项、`gui/README` 增快捷键。

### 233.4 仍未做（P2–P4）

* P2：pin↔pin 连线编辑、junction、net label 编辑、场景 → `znet/1` 导出、ERC；
* P3：接 `zs test --circuit-trace` 快照 → 时间轴联动（图上 V/I/亮度随时刻变）；
* P4：批量绘制 + GPU 文本（替代 overlay div）、1k 元件性能基准、GUI 事件测试、三平台 CI。

### 233.5 备份

`/tmp/bk_20261118g/`（gui src/scenes/Cargo/README、docs、PROGRESS、P1 截图）。

## 234 批次·一百五十四（**仿真系统内容·第 40 片）：GPUI 编辑器 P2 —— 连线编辑 + znet/1 导出 + ERC（2026-11-17 task-307）

### 234.1 交付（gui/）

* **连线工具（W）**：点引脚 → 点另一引脚完成连线；12px 内引脚吸附、虚线预览、Esc 取消；
* **并网语义（纯函数 `model::connect_refs`）**：复用已有网 / 新建 `Nk` / 跨网合并并清空网；
  整张网表替换进撤销栈（`UndoCmd::Nets`），可撤销重做；
* **`znet/1` 导出**：工具栏「导出网表」+ 文件菜单 + `zs-gui --export-znet out.json`（CLI/CI）；
  映射 resistor/capacitor/vsource/led（实例 `params` > 组件包 `parameters.*.default`）；
  MCU 引脚按 `pin_drives`（默认 highz）导出；组件包缺参数或引脚未连线 → 显式报错（不静默兜底）；
* **ERC（基础）**：悬空引脚 / 单端网（接地网除外）/ 引用不存在元件 / 不可导出组件包；
  属性面板（未选中时）列问题、状态栏 `ERC N 项` 三色（红/黄/绿）；
* **端到端**：GUI 场景 → `scenes/led.znet.json` → `zs net --json` 得 LED `brightness=0.2988`、
  `I=3.5616 mA`、`P3.4=0.089 V low`，与 `t1-mcs51-schematic-led` 用例数值一致；
* **GUI 测试 7 个**：旋转/包围盒/符号加载 + 连线并网 + ERC 悬空 + 导出拒绝未映射组件 + 导出→`zs net` 数值核对。

### 234.2 产物

* `target/demo/web/gui-p2.png`（ERC 0 项绿色 + 状态栏"已导出网表"+ 工具栏导出按钮）；
* `target/demo/web/led.znet.json`（GUI 导出的网表）。

### 234.3 门禁

* gui：`cargo build --release` 0 error、`cargo test --release` **7/7**、`--shot`/`--export-znet` 实测通过；
* 主仓：`cargo test --workspace` **323**、`clippy -D warnings` **0**、`check-docs`（35 篇）/`check-spec` ✓、`zs test` **29/29**；
* 文档：`docs/32` v0.4（P2 章节）、`docs/33` P2 核心项完成、`gui/README` 增导出命令。

### 234.4 下一步（P3）

仿真联动：读 `zs test --circuit-trace` 快照 → 时间轴（播放/暂停/拖动/步进），
图上引脚电压/电平、元件 V/I、LED 亮度、连线高亮随时刻更新；验收：拖到 P3.4 拉低前后数值与 trace 逐点一致。

### 234.5 备份

`/tmp/bk_20261118h/`（gui src/scenes/Cargo/README、docs、PROGRESS、P2 截图与导出网表）。

## 235 批次·一百五十五（**仿真系统内容·第 41 片）：GPUI 编辑器 P3 —— 仿真联动时间轴（2026-11-17 task-308）

### 235.1 交付

* **zs-cli**：`--circuit-trace` 快照新增 `nodes`（节点电压）字段，供编辑器做连线高亮/引脚探针；
* **gui 数据层**：`CircuitTrace/Sample`（pin 电压+电平、元件 V/I/亮度、节点电压），
  `parse_circuit_trace` / `index_for_t`（取 "该时刻前最近样本"）；场景同目录 `<stem>.circuit.jsonl`
  自动加载，`ZS_GUI_TRACE` 覆盖；
* **时间轴 UI**（画布下方）：播放/暂停（异步 timer 推进）、上一步/下一步、按样本分段的进度条（点击跳转）、
  `t = N µs`、`样本 i/n · 事件驱动`、窗口上限提示；
* **联动渲染**：LED 光晕亮度、元件 `V/mA/%` 标签、MCU 引脚 `电压 + 电平`（high/low/unknown 三色）、
  连线按节点电压调透明度（V33 亮 / LED_K 拉低变暗）；属性面板电气量随样本更新；
* **证据截图**（`ZS_GUI_T=1|3` + `--shot`）：
  `target/demo/web/gui-p3-off.png`（t=1 µs：LED 1.65 V · 0 mA · 0%，P3.4 1.650 V unknown）、
  `gui-p3-on.png`（t=3 µs：LED 2.04 V · 3.56 mA · 30%，P3.4 0.089 V low）；
* **测试**：`circuit_trace_samples_and_lookup` —— 断言两快照的亮度（<0.001 → >0.2）、P3.4 电平
  （unknown → low）、LED_K 节点电压 0.089、电流 3.562 mA、`index_for_t(0/2/3/9999)` 落到正确样本。

### 235.2 门禁

* gui：`cargo build --release` 0 error、`cargo test --release` **8/8**（新增 1）、两类时间轴截图成功；
* 主仓：`cargo test --workspace` **323**、`clippy -D warnings` **0**、`check-docs`（35 篇）/`check-spec` ✓、`zs test` **29/29**；
* 文档：`docs/32` v0.5（P3 章节）、`docs/33` P3 完成、`gui/README` 增联动用法。

### 235.3 下一步（P4）

批量绘制 + GPU 文本（替换 overlay div）、1k 元件性能基准、GUI 事件测试、三平台 CI；P2 尾巴（net label/junction）。

### 235.4 备份

`/tmp/bk_20261118i/`（gui src/scenes/Cargo/README、docs、PROGRESS、P3 两张截图与 trace）。

## 236 批次·一百五十六（**仿真系统内容·第 42 片）：GPUI 编辑器 P4 + 组件化重构 + 事件总线（2026-11-17 task-309）

### 236.1 组件化重构（用户要求：不要一个大文件，组件化 + 事件总线/context）

`gui/src/` 从单文件 `view.rs`（1600+ 行）+ `model.rs`（800+ 行）拆成四层 20 个文件：

```
model/  scene.rs library.rs trace.rs znet.rs erc.rs fixtures.rs mod.rs   ← 数据层（不依赖 GPUI）
render/ prim.rs ruler.rs svg.rs mod.rs                                   ← Prim 指令/标尺/SVG
app/    editor.rs state.rs input.rs commands.rs events.rs context.rs types.rs mod.rs
ui/     menu_bar.rs toolbar.rs library.rs canvas.rs inspector.rs timeline.rs
        status_bar.rs widgets.rs mod.rs
prelude.rs theme.rs main.rs
```

* 组件之间不互相调用：`app/events.rs` 定义 `EditorEvent`（SceneEdited/SelectionChanged/ToolChanged/
  Saved/Exported/TraceSample/Status），`Editor` 实现 `EventEmitter` 并订阅自己写日志，状态栏显示"最后事件"；
* 共享服务集中到 `app/context.rs::EditorContext`（焦点/搜索输入/菜单/事件日志）；
* `render/` 只产出与 UI 框架无关的 `Prim` 指令，GPUI 执行器与 SVG 预览共用（`--svg` / `--shot`）；
* 所有文件 0 warning（`cargo build --release`）。

### 236.2 P4 工程化

* **GUI 事件测试 4 个**（`src/ui_tests.rs`，GPUI `VisualTestContext` + headless 窗口驱动真实事件）：
  拖拽落点网格吸附 + Cmd+Z 撤销回原位；连线工具点两引脚并网 + 撤销；Shift 多选 + R 旋转 90°；Esc 取消选择。
  `cargo test --release` **12/12**（数据层 8 + GUI 事件 4）。
* **性能基准 `--perf N`**：1000 元件 → 6082 prims / **8.3 ms**（8.3 µs/元件）；
  5000 元件 → 30082 prims / 191 ms（非线性来自每网避让扫描，后续可做空间索引）。
* **全量门禁脚本** `tools/check-gui.sh`：主仓 test/clippy/check-docs/check-spec/zs test + 编辑器
  build/test/截图/性能，一条命令跑完。
* **交互补强**：平移工具 + 中键拖拽平移；junction 圆点（≥3 端点的网）；连线透明度按节点电压（P3 联动恢复）。
* 文本：GPUI 文本元素本身是 GPU 图集渲染，Canvas 内不直接画字；`Prim::Text` 仅 SVG 预览路径使用（docs/34 §4）。

### 236.3 产物/证据

* `target/demo/web/gui-p4.png`（组件化后的主界面，2640×1720 真实 GPUI 截图）；
* `docs/34-编辑器代码结构与事件总线.md`（模块树/事件表/Context/渲染管线/测试与性能）；
* `docs/32` 升 v1.0（P0–P4 完成 + 门禁脚本）、`docs/33` P4 标记完成、`gui/README` 增结构说明。

### 236.4 门禁

* gui：build 0 error/0 warning、`cargo test --release` **12/12**、`--shot`/`--perf`/`--export-znet` 实测通过；
* 主仓：`cargo test --workspace` **323**、`clippy -D warnings` **0**、`check-docs`（36 篇）/`check-spec` ✓、`zs test` **29/29**；
* 备份：`/tmp/bk_20261118j/`。

### 236.5 结论

docs/33 的 P0–P4 目标全部落地：视觉骨架、交互、连线+网表导出、仿真联动时间轴、工程化（测试/性能/CI 脚本），
并完成组件化重构与事件总线。遗留非阻塞项：net label 重命名、Linux/Windows 构建与 `.app` 打包（本机未验证）。

## 237 批次·一百五十七（**仿真系统内容·第 43 片）：原理图编辑器 P5 —— 接线/交叉/拖线/右键/快捷键细节（2026-11-17 task-310）

### 237.1 接线与鼠标交互（用户重点）

* **线选中**：元素没命中时按 7px 容差命中线段 → `selected_net`（加粗高亮 + 状态栏"选中连线 X"）；
  `Delete` 断开整张网（入撤销栈，Cmd+Z 恢复）；
* **拖线改走线**：拖动选中的线记录手动中点 `Scene.net_routes`（渲染成 3 段正交：横向长的网水平主干、
  竖向长的网竖直主干），`UndoCmd::Route` 可撤销；
* **交叉跳线**：`model/routing.rs::crossing_hops` 找出不同网的内部正交交叉（端点相接不算），
  `render` 在水平段先用背景色"打断"再画半圆（半圆跳线），junction 只给 ≥3 端点/多点路由的网画实心点；
* **悬停反馈**：悬停引脚画吸附环、悬停网预高亮（加粗）、连线工具十字光标、平移工具/空格/中键手形
  （OpenHand/ClosedHand）、悬停可点对象指点（PointingHand）；
* **右键菜单**：元素（旋转/复制/删除）、线段（删除连线）、空白（全选/快捷键帮助），Esc/点外部关闭；
* **空格临时平移**：按住空格左键拖=平移（与当前工具无关），键盘抬起恢复；
* **快捷键扩展**：`?`/F1 帮助面板（两列分组，`model/shortcuts.rs` 单一真源）、`=`/`-`/`0` 缩放、
  `Cmd+E` 导出、`Cmd+D` 复制、方向键微调、Esc 全清。

### 237.2 新增模块

* `model/routing.rs`：正交路由（L 形/手动中点 3 段）、线段命中、交叉跳线（纯函数，4 个单测）；
* `model/shortcuts.rs`：快捷键表 + 唯一性/完备性测试；
* `ui/overlays.rs`：右键上下文菜单 + 快捷键帮助面板；
* `render/prim.rs` 重构为 `PrimsInput` 结构入参（14 个字段），新增交叉跳线/junction/选中/悬停高亮/吸附环渲染。

### 237.3 验证

* gui：build **0 error / 0 warning**，`cargo test --release` **21/21**（+9：路由 4、快捷键 1、
  线选中/Delete、拖线撤销、右键+?、Cmd+D）；
* 主仓：`cargo test --workspace` **323**、`clippy -D warnings` **0**、`check-docs`（37 篇）/`check-spec` ✓、`zs test` **29/29**；
* 截图：`gui-wiring-crossing.png`（交叉跳线）、`gui-wiring-selected.png`（选中线高亮+状态栏）、
  `gui-shortcuts.png`（快捷键面板）、`gui-context-menu.png`（右键菜单）；
* 文档：`docs/32` v1.1（§1.10 P5）、`docs/33` §4.1、`docs/34` 模块树/测试数更新、`gui/README` 交互说明。

### 237.4 下一步（可继续打磨）

net label 重命名/双击编辑、连线路由避让元件（空间索引）、多选连线批量删除、缩放快捷键在输入框聚焦时的冲突处理。

## 238 批次·一百五十八（**仿真系统内容·第 44 片）：原理图编辑器 P6 —— 路由避让/网名重命名/快捷键焦点守卫（2026-11-17 task-311）

### 238.1 交付

* **连线路由避让元件**（`model/routing.rs::route_pair`）：先竖后横 / 先横后竖两个 L 里选不穿元件包围盒的；
  都穿则走元件下方走廊（底边 +30）；避让时**排除两端引脚所属元件**（引脚在自身边界）；
  引脚坐标表 + 障碍表一次构建、`route_pair` 零分配；交叉跳线 `crossing_hops` 按 x 分桶（桶宽 50）；
* **性能**：`--perf 1000` → **9.28 ms**（7082 prims，9.3 µs/元件）；`--perf 5000` → **154.86 ms**
  （此前未优化时 505 ms；两轮优化约 3.3×）；
* **网名重命名**：双击线（或右键"重命名连线"）→ 面板输入新名，**回车确认 / Esc 取消**；
  空名/重名拒绝（状态栏提示）；改名同步迁移 `net_routes`；`UndoCmd::RenameNet` 可撤销；输入缓冲自管；
* **快捷键焦点守卫**：焦点不在画布（搜索框/重命名）时不吃单键快捷键，只放行 Cmd+S/Cmd+Z，
  避免"输入 w 就把工具切走"；
* **测试**：`cargo test --release` **25/25**（+4：路由避让与走廊、分桶 vs 暴力等价、双击重命名+撤销、重命名模式不穿透快捷键）；
* 截图：`gui-rename.png`、`gui-routing.png`（连线绕开 MCU 的走廊路由）。

### 238.2 门禁

* gui：build **0 warning**、`cargo test --release` **25/25**、`--perf`/`--shot` 实测；
* 主仓 + 编辑器全量：`tools/check-gui.sh` 退出码 0（详见本轮脚本输出）。

### 238.3 下一步候选

net label 双击直接编辑（面板已有，可做 inline）、多选连线批量删除、路由空间索引（>5000 元件）、
Linux/Windows 构建 matrix 与 `.app` 打包。

## 239 批次·一百五十九（**仿真系统内容·第 45 片）：原理图编辑器 P7 —— 多选连线/网名标签交互/macOS .app 打包（2026-11-17 task-312）

### 239.1 交付

* **多选连线**：`selected_nets: Vec<String>`；Shift+点击线 增/减选（状态栏"选中 N 条连线"），多条同时高亮；
  `Delete` 一次断开全部选中网（一个 `UndoCmd::Nets`，一次 Cmd+Z 全部恢复）；双击重命名加守卫（Shift/多选不触发）；
* **网名标签交互**：画布叠加层网名标签（LED_A 等）单击选中、双击重命名，与点线操作一致；悬停变色 + 指点光标；
* **macOS .app 打包**：`gui/scripts/bundle-macos.sh` → `target/dist/Zhul Schematic.app`（Info.plist 元数据、
  ad-hoc 签名、arm64 Mach-O）；实测 `plutil -lint` OK、`codesign -dv` adhoc；
  `tools/check-gui.sh` 新增第 7 步（macOS 上自动打包校验，其他平台跳过）；
* **测试**：`cargo test --release` **27/27**（+2：Shift 多选两条线 + 批量删除/批量撤销、网名标签单击选中+双击重命名）；
* 截图：`gui-multinet.png`（两条线同时高亮 + 状态栏"选中 2 条连线"）。

### 239.2 门禁

* gui：build **0 warning**、**27/27** 测试、`--perf 1000` 约 9 ms、`.app` 打包通过；
* 全量：`tools/check-gui.sh`（7 步）退出码 0。

### 239.3 下一步候选

net label inline 编辑（画布内直接输入，非面板）、路由空间索引（>5000 元件）、
Linux/Windows CI matrix（GitHub Actions）、`.app` 图标/公证。

## 240 批次·一百六十（**仿真系统内容·第 46 片）：原理图编辑器 P8 —— 内联网名编辑/渲染性能 10×/应用图标（2026-11-17 task-313）

### 240.1 交付

* **内联网名编辑**：双击画布上的网名标签 → 编辑框锚定在标签位置（`rename_anchor`），回车/确认应用、Esc 取消；
  双击线仍用居中面板（线没有稳定标签锚点）；`overlay_label_position` 提供定位；
* **渲染性能（实测 10–40×）**：三个热点修复 ——
  ① `Library::symbol_ref` 借用符号（原每帧对每元件 clone Symbol）；
  ② junction / 网名标签循环改用预构建 `pin_positions` 查表（原每个引用 O(n) 扫 elements）；
  ③ 连线路由 `ObstacleIndex`（x 分桶）+ 零分配命中；
  结果：`--perf 1000` **1.97 ms**（原 26 ms）、`--perf 5000` **12.65 ms**（原 505 ms）；
* **应用图标**：`gui/assets/app-icon-1024.png` → `AppIcon.icns`（iconutil），打包脚本嵌 `Contents/Resources/AppIcon.icns`
  + `CFBundleIconFile`；门禁第 7 步校验图标文件；
* **测试**：`cargo test --release` **27/27**（网名标签测试加内联锚点断言；修正了 MCU 内置符号在 `state::segs` 的回归）；
* 截图：`gui-inline-rename.png`（标签处内联编辑框）、`app-icon.png`。

### 240.2 门禁

* gui：build **0 warning**、**27/27**、perf 数据如上、`.app`（含图标）打包通过；
* 全量：`tools/check-gui.sh`（7 步）退出码 0。

### 240.3 下一步候选

路由空间索引已足够（5000 元件 2.5 µs/元件）；下一批可做 Linux/Windows 构建 matrix（GitHub Actions）、
`.app` 公证、net label 改名时的冲突提示 UI、连线避让的元件引脚侧向感知（从左右/上下边缘出入）。

## 241 批次·一百六十一（**仿真系统内容·第 47 片）：原理图画布能力评估 + P0 引脚级编辑（脱线/改接）（2026-11-26 task-314）

### 241.1 能力评估（docs/36）

- 12 域清单（视图/选择/器件库/连线/电气语义/仿真联动/编辑辅助/交互/主题与无障碍/文件/性能/测试），
  每项标 ✅/🟡/❌ + 验收标准；定位当前问题根因：**第 4 层交互缺少统一状态机**，而非渲染；
- 给出七种 drag intent 状态机、P0–P3 路线图与 10 条验收清单。

### 241.2 P0 首批实现（组件化）

- `gui/src/app/ops.rs`（新模块，纯函数）：`net_of_ref / endpoint_refs / detach_ref / reattach_ref
  / merge_nets / split_ref` + 3 单测；脱线/改接/并网与 UI 解耦；
- `Editor::detach_pin_ref / reattach_pin_ref`：统一 `UndoCmd::Nets` 撤销，改接自动并网；
- 交互：Alt+点击引脚=脱线；选中线后画布显示**黄色菱形端点手柄**，拖离引脚=脱线、拖到另一引脚=改接；
- 测试：GUI **48/48**（新增 ops 3、UI 2：Alt+点击脱线并撤销、端点手柄存在）。

### 241.3 后续（本 goal 内推进）

P0 剩余：`app/interaction.rs` 统一 drag intent（Move/Rubber/Pan/Segment/Corner/Endpoint/Wire）；
P1：连续布线/45°/网络标签/总线/框选语义/对齐/实时 ERC；P2：多页层级/导出/自动保存/脏区；
P3：仿真探针/波形联动/无障碍组件迁移/i18n 收尾。每阶段保持门禁与截图。

## 242 批次·一百六十二（**仿真系统内容·第 48 片）：P0 交互状态机收口（app/interaction.rs）（2026-11-26 task-315）

### 242.1 交付（组件化）

* 新模块 `gui/src/app/interaction.rs`：
  - `HitCandidates`（handle/label/pin/wire/element）→ `resolve()` 固定优先级：
    **手柄 > 网名标签 > 引脚 > 线 > 元件 > 空白**；
  - `classify(Tool, HitTarget, InputMods) → Intent`：DetachPin / RenameNet / DragWire(grab?) / Pin / Element / RubberBand；
    `InputMods.wire_selected` 区分"双击已选线=重命名 vs 双击未选线=拖线"；
  - 5 个纯函数单测（优先级、Alt 引脚脱线、Alt 线抓取、双击重命名、连线工具引脚）；
* `input.rs::on_down` 重写为"取候选 → resolve/classify → 执行动作"，删除原先 5 段分散特例；
  新抽 `select_element_at()`、`begin_net_drag_grab()`，一个函数一个职责；
* 保持行为：工具动作（放置/连线/平移）先处理，选择工具走状态机；双击标签/线重命名、Alt 脱线、
  点击线选中、端点黄色菱形手柄（脱线/改接）、死区/相对位移拖拽。

### 242.2 验证

* `cargo test --release`（gui）**53/53**；`--shot` 截图正常（`target/demo/web/gui-p0-interaction.png`）；
* 回归修复：`View` 菜单补齐「主题/语言/字号/无障碍」四组（此前补丁未生效导致菜单缺失），
  截图 `target/demo/web/gui-view-menu.png`；
* 全量门禁 `tools/check-gui.sh` 退出码 0（主仓 test/clippy/docs/spec/zs test + gui build/test/截图/性能/.app）；
* 文档：docs/36 进度更新（P0-1 完成 + 菜单回归修复）；docs 门禁通过。

### 242.3 下一轮（P0 尾 → P1）

- 把 Move/Rubber 的拖动生命周期也收进 `interaction.rs`（`DragState` 状态对象），input.rs 只剩事件转发；
- 属性面板"断开/重连引脚"按钮；
- 进入 P1：连续布线 + 45° + 网络标签/总线 + 框选方向语义 + 对齐分布 + 实时 ERC。

## 243 批次·一百六十三（**仿真系统内容·第 49 片）：P1 首批 —— 连续布线/框选方向/对齐分布/镜像（2026-11-26 task-316）

### 243.1 交付

* **连续布线**：连线工具连成一段后，自动把目标引脚设为下一段起点（状态栏提示"继续点下一引脚（Esc 结束）"），
  支持一路连多段；Esc 结束；
* **框选方向语义**：左→右 = 窗选（元件必须完全在框内）、右→左 = 交叉选（相交即选），状态栏区分提示；
* **对齐/分布**（新模块 `app/align.rs`，纯函数）：左/水平居中/右/顶/垂直居中/底 6 种对齐 + 水平/垂直等距，
  3 个单测；编辑菜单项 + `Alt+1/2/3` 快捷键；
* **镜像**：`UndoCmd::Mirror` + `Editor::mirror_selected`，编辑菜单「水平镜像」+ `X` 快捷键，可撤销；
* 测试：GUI **59/59**（+3：连续布线、框选方向语义、对齐+镜像撤销）；截图 `gui-edit-menu.png`。

### 243.2 下一步（P1 继续）

45° 布线模式（引擎支持任意角度段 + 场景持久化）、网络标签 local/global、总线、查找（位号/网名）、实时 ERC 标注。

## 244 批次·一百六十四（**仿真系统内容·第 50 片）：P1 第二批 —— 45° 布线模式 + 手动路由渲染修复（2026-11-26 task-317）

### 244.1 交付

* **45° 布线模式**：`app/types.rs::WireStyle`（Orthogonal/FortyFive）、`engine/geom.rs::route_45`
  （先 45° 斜走再直走，±1 单测）；编辑菜单「布线模式：正交 / 45°」+ `Shift+W` 切换；
* **场景持久化**：`Scene.wire_45: BTreeSet<String>`（serde default），这些网的 `net_routes` 渲染时**不做正交化**，
  保留斜段；连线预览按当前模式画 L 或 45°；
* **关键 bug 修复**：`all_segments` 之前只使用手动路由的第一个中点，导致**多拐点/斜线路由根本不显示**
  （拖拐点、45° 预览正确但落图不生效）。现改为：多拐点折线按存储渲染（45° 保斜段，其余正交化）；
* 测试：GUI **61/61**（+45° 网含斜段断言）；截图 `gui-wire45.png`（斜线可见）。

### 244.2 验证

* gui 0 warning、61/61、`.app` 打包 OK、应用已加载 45° 示例场景；
* 全量门禁 `tools/check-gui.sh` 退出码 0（见本轮日志）。

### 244.3 下一轮

P1 继续：网络标签 local/global、总线、查找（位号/网名）、实时 ERC 标注；随后 P2/P3。

## 245 批次·一百六十五（**仿真系统内容·第 51 片）：P1 第三批 —— 查找/实时 ERC 标注/网络标签（2026-11-26 task-318）

### 245.1 交付

* **查找（Cmd+F）**：新模块 `gui/src/app/find.rs`（纯函数，位号/component/symbol/网名子串，限 20 条，1 单测）；
  `ui/find_panel.rs` 查找面板（输入过滤、结果列表、点击/Enter 跳转并居中、Esc 关闭）；
  修复单键快捷键吞掉 Cmd+F 的问题（`r/f/v/w/?/=/+/-/0` 加 `!cmd` 守卫）；
* **实时 ERC 标注**：`model/erc.rs::Issue.at`（引脚/元件关联）；`Editor::erc_markers()` 映射到世界坐标；
  画布渲染错误红圈叉 / 警告橙圈叉，状态栏 ERC 计数实时；
* **网络标签 local/global**：新模块 `gui/src/model/labels.rs`
  （`NetLabel{net,text,kind,x,y}`、`merge_global` 同名 global 跨页并网，2 单测）；
  右键选中线「放置网络标签（本地/全局）」；画布 local 青色 / global ◈ 蓝框；重命名网同步标签；
  导出 znet/1 前应用 global 合并；
* 测试：GUI **67/67**；截图 `gui-labels-erc.png`。

### 245.2 验证

* gui 0 warning、67/67、`.app` 打包 OK、应用已加载标签/ERC 示例场景；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 245.3 下一轮

P1 收尾：总线（bus）、查找跳转增强（网名标签/引脚）、ERC 问题列表点击跳转；
随后 P2：多页/层级图纸、导出 PDF/SVG 增强、自动保存/崩溃恢复、脏区增量渲染。

## 246 批次·一百六十六（**仿真系统内容·第 52 片）：P1 收尾（总线）+ P2 开工（自动保存/ERC 跳转）（2026-11-26 task-319）

### 246.1 交付

* **总线（bus）**：新模块 `gui/src/model/bus.rs`（`Bus{name,members,points}`、`expand()` 解析
  `D[0..3]`/`D[0,2]`/显式 members，2 单测）；右键「放置总线」→ 粗线 + `⧉ name` 标签；
  点总线选中、Delete 删除、`UndoCmd::Buses` 撤销；ERC 检查成员网缺失；
* **自动保存/崩溃恢复（P2 提前）**：`app/autosave.rs`（`<config>/autosave-<scene>.json`，
  4s 定时、显式保存后清理、`is_newer_than` 启动提示、文件菜单「恢复自动保存」，roundtrip 单测）；
* **ERC 问题列表点击跳转**：`Editor::goto_erc`，属性面板 ERC 行可点，选中关联元件并居中；
* 测试：GUI **72/72**；截图 `gui-bus-autosave.png`（总线 + 本地/全局标签 + ERC 标注 + 45° 斜线）。

### 246.2 验证

* gui 0 warning、72/72、`.app` 打包 OK、应用已加载示例场景；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 246.3 下一轮

P2 继续：多页/层级图纸（sheet 对象 + 端口）、SVG/PDF 导出增强、脏区增量渲染；
之后 P3：仿真探针/波形联动、无障碍组件迁移、i18n 收尾。

## 247 批次·一百六十七（**仿真系统内容·第 53 片）：P2 第二批 —— 层级图纸 + SVG 导出（2026-11-26 task-320）

### 247.1 交付

* **多页/层级图纸**：新模块 `gui/src/model/sheet.rs`
  （`SheetRef{id,name,path,x,y,w,h,ports}`、`SheetPort{name,net,side,offset}`、rect/port_pos/contains，1 单测）；
  `Scene.subsheets`（serde default）；画布渲染子图矩形 + `▣ 名称` 标题条 + 左右端口；
  **双击子图进入**（`open_sheet` 加载子场景并压栈）、文件菜单「返回上级图纸」（`back_to_parent`）；
* **导出 SVG**：`render/svg.rs::export_scene_svg`（复用 Prim 管线），文件菜单「导出 SVG」→ `<场景>.svg`；
* 测试：GUI **75/75**（+sheet rect/port、层级进出、SVG 文件内容）；截图 `gui-hierarchy.png`。

### 247.2 验证

* gui 0 warning、75/75、`.app` 打包 OK、应用已加载层级示例（双击子图可进入/返回）；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 247.3 下一轮

P2 收尾：脏区增量渲染（Prim 缓存 + 场景 revision）、PDF 导出（或打印）、图纸属性面板；
P3：仿真探针/波形联动、无障碍组件迁移、i18n 收尾、设置面板。

## 248 批次·一百六十八（**仿真系统内容·第 54 片）：P3 开工 —— 仿真探针 + 波形联动（2026-11-26 task-321）

### 248.1 交付

* **仿真探针**：`Editor.toggle_probe(net)` / `probe_series()`（节点电压优先、引脚电压回退）；
  右键选中网「添加仿真探针 / 移除探针」；状态栏提示；
* **波形面板**：新组件 `gui/src/ui/wave_panel.rs`：每个探针一条电压折线（GPUI canvas PathBuilder），
  当前样本高亮点 + 实时读数；随 `sample_idx`/播放联动；`View → 波形面板 ✓` 开关；空态提示
  "右键网络 → 添加探针"；
* 修复：canvas 内绘制坐标未加 bounds.origin 导致波形画到窗口左上（不可见）；
* 测试：GUI **76/76**（探针添加/移除 + 序列非空）；截图 `gui-waves.png`。

### 248.2 验证

* gui 0 warning、76/76、`.app` 打包 OK、应用已重启（波形面板默认显示）；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 248.3 下一轮

P2 收尾：脏区增量渲染（Prim 缓存 + revision）、图纸属性面板；P3：无障碍组件迁移（gpui-kit 组件层 role/aria）、
i18n 收尾 + 设置面板、探针 ↔ 画布高亮联动。

## 249 批次·一百六十九（**仿真系统内容·第 55 片）：设计/设置面板 + 图纸属性（2026-11-26 task-322）

### 249.1 交付

* **设置面板**：新组件 `gui/src/ui/settings_panel.rs`：主题（深色/浅色/高对比）、语言（中文/English）、
  字号（小/标准/大）、波形面板开关集中一处；`Cmd+,` 打开、Esc/点击关闭；设置继续持久化；
* **图纸属性**：属性面板空选中态新增 网格 / 子图 / 标签 / 总线 统计行（`view` 一眼看全图纸规模）；
* i18n 补充：设置/子图/标签/总线/波形面板等词条；
* 测试：GUI **77/77**（设置面板开关 + 语言切换 + Esc）；截图 `gui-settings.png`（浅色+英文+设置面板）。

### 249.2 验证

* gui 0 warning、77/77、`.app` 打包 OK、应用已重启；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 249.3 下一轮

P2 收尾：脏区增量渲染（Prim 缓存 + 场景签名）；P3：无障碍组件迁移（gpui-kit 组件层 role/aria）、
探针 ↔ 画布高亮联动、i18n 扫尾、波形图与 ECharts 报表互通。

## 250 批次·一百七十（**仿真系统内容·第 56 片）：P2 收尾 —— Prim 缓存 / 增量渲染第一步（2026-11-26 task-323）

### 250.1 交付

* 新模块 `gui/src/app/render_cache.rs`：
  - `scene_signature(&Scene)`：对渲染相关字段做稳定哈希（格式/图纸/元件几何/网表/路由/45°/标签/总线/子图）；
  - `view_key(scene_sig, cam, zoom)`；`PrimsCache { hits, misses }`（`Rc<Vec<Prim>>` 复用）；
  - 2 个单测：签名稳定/随编辑变化；同 key 命中不重建、换 key miss；
* `render/prim.rs` 拆层：
  - `build_base_prims`：网格/标尺/连线/跳线/junction/元件/子图/总线/网名标签；
  - `build_overlay_prims`：选中元件虚线框、选中/悬停网加粗高亮、连线预览、ERC 标注、吸附环、ghost、框选；
  - `build_prims` 保持旧签名 = 底图 + 叠加（SVG/perf 路径不变）；
* 画布：底图按（场景签名 + 视图）缓存，叠加层每帧重建；`ZS_GUI_PERF_CACHE=1` 打印 base 大小与 hits/misses；
* 测试：GUI **79/79**；截图 `gui-prim-cache.png`（渲染结果与拆分前一致）。

### 250.2 验证

* gui 0 warning、79/79、`.app` 打包 OK、应用已重启；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 250.3 下一轮

P3：无障碍组件迁移（gpui-kit 组件层 Button + role/aria）、探针 ↔ 画布高亮联动、i18n 扫尾、
波形与 ECharts 报表互通；P2 可选：真正脏区（仅重绘变化区域）。

## 251 批次·一百七十一（**仿真系统内容·第 57 片）：P3 继续 —— 探针画布高亮 + i18n 收尾（2026-11-26 task-324）

### 251.1 交付

* **探针 ↔ 画布高亮联动**：`build_overlay_prims` 增加 `probes`：探针网画 6px 光晕 + 首段中点三角标记；
  波形面板每行可点击 → `Editor::select_net`（选中并居中）；
* **i18n 收尾**：快捷键帮助面板的分组与动作改为 `i18n::t(lang, …)`（之前分组硬编码中文）；
  新增测试：`SHORTCUTS` 每个动作必须有英文翻译（防止后续漏翻）；zh 恒等/未知词回退测试；
* 测试：GUI **82/82**（+select_net 居中、i18n 覆盖 ×2）；截图 `gui-probes-help-en.png`
  （英文快捷键面板 + V33/LED_K 探针光晕 + 波形面板）。

### 251.2 验证

* gui 0 warning、82/82、`.app` 打包 OK、应用已重启；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 251.3 下一轮

P3 收尾：无障碍组件迁移（gpui-kit 组件层 Button + role/aria 语义，替换自定义按钮）；
状态栏/提示文案 i18n 扫尾；波形与 ECharts 报表互通；之后可以开始"全部能力域验收清单"逐项核对。

## 252 批次·一百七十二（**仿真系统内容·第 58 片）：P3 收尾 —— 无障碍语义（role/aria）（2026-11-26 task-325）

### 252.1 交付

* 采用 GPUI `StatefulInteractiveElement`：
  - `ui/widgets.rs`：菜单按钮 / 工具按钮 / 操作按钮 / 菜单项统一加 `id + role(Role::Button) + aria_label`；
  - `ui/library.rs`：器件库 `+` 放置按钮加 `role/aria_label("放置 <name>")`；
  - `ui/canvas.rs`：画布 `role(Role::Canvas) + aria_label("原理图画布")`；
  - `ui/wave_panel.rs`：波形行（探针）加 `role/aria_label`；
  - `prelude` 导出 `Role / ElementId / SharedString`，作为后续组件的无障碍约定；
* 说明：键盘可达仍由全快捷键覆盖；AccessKit 树现在有按钮语义与画布角色；
* 测试：GUI **82/82**（全量 UI 渲染冒烟）；截图 `gui-a11y.png`（英文界面，语义不可见但不回归）。

### 252.2 验证

* gui 0 warning、82/82、`.app` 打包 OK、应用已重启；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 252.3 下一轮

状态栏/提示文案 i18n 扫尾；波形与 ECharts 报表互通；然后按 docs/36 逐项做"能力域验收"，
把剩余 🟡/❌（PDF/打印、真正脏区、查找增强、图纸属性编辑等）按优先级收口。

## 253 批次·一百七十三（**仿真系统内容·第 59 片）：P3 收尾 —— 波形导出 ECharts HTML / 查找增强 / i18n 扫尾（2026-11-26 task-326）

### 253.1 交付

* **波形导出 HTML**：新模块 `gui/src/app/wave_export.rs`
  （`render_html(title, times, series, echarts_js)` → 自包含 HTML，1 单测）；
  `Editor::export_waves_html` 读取仓库/ bundle 内 `assets/viz/echarts.min.js` 内嵌，输出 `<场景>.waves.html`；
  文件菜单「导出波形 HTML」；`paths::asset_file()` 解析资源（仓库 assets / .app Resources / manifest ../assets）；
  打包脚本复制 `assets/viz` 进 `.app/Contents/Resources`；
* **查找增强**：`find()` 增加总线（⧉）与网络标签（◈）匹配；`goto_match` 支持选中总线/标签并居中；
* **i18n 扫尾**：撤销/重做/保存/适合窗口/自连引脚/顶层图纸等静态状态文案走 `t()`；补充导出波形/无探针等词条；
* 测试：GUI **85/85**（+波形 HTML 文件内容、find bus/label）；产物 `waves-demo.html`（1.1MB 内嵌 ECharts）、
  截图 `gui-wave-export.png`。

### 253.2 验证

* gui 0 warning、85/85、`.app` 打包 OK（含 assets/viz）、应用已重启；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 253.3 下一轮

按 docs/36 做能力域逐项验收（把剩余 🟡/❌ 列清并补齐）：PDF/打印、真正的脏区重绘、图纸属性编辑、
元件库拖放/位号自动编号、对齐分布复核、ERC 驱动冲突、快捷键自定义/命令面板等。

## 254 批次·一百七十四（**仿真系统内容·第 60 片）：能力域补缺 —— 位号自动编号/器件库拖放/网格开关（2026-11-26 task-327）

### 254.1 交付

* **位号自动编号**：新模块 `gui/src/model/refdes.rs`
  （`prefix_for(component)`：R/C/D/V/SW/DS/U/X；`next_refdes(existing, prefix)` 跳过已用编号；2 单测）；
  `add_package` 与 `duplicate_selected` 改用它（修复"位置+1 导致重号/怪号"）；
* **器件库拖放**：库行 mouse down 记录 `lib_drag`，画布 mouse up 在落点 `add_package` 并选中、切回选择工具；
* **网格显示开关**：`Editor.show_grid` + `View → 显示网格 ✓` + `G` 快捷键；`PrimsInput.show_grid`；
  Prim 缓存 key 增加视图 flags（避免切换后底图不刷新）；`ZS_GUI_GRID=0` 可启动即隐藏；
* 测试：GUI **90/90**（+refdes 编号/复制去重、库拖放落点、网格开关）；截图 `gui-nogrid.png`。

### 254.2 验证

* gui 0 warning、90/90、`.app` 打包 OK、应用已重启；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 254.3 下一轮

继续能力域补缺：PDF/打印（或 SVG→PDF 方案）、真正脏区重绘、图纸属性编辑（grid/尺寸可改）、
ERC 驱动冲突检测、快捷键自定义/命令面板；随后做一次 docs/36 全表验收。

## 255 批次·一百七十五（**仿真系统内容·第 61 片）：图纸属性编辑 + ERC 驱动冲突（2026-11-26 task-328）

### 255.1 交付

* **图纸属性编辑**：`UndoCmd::Sheet{before,after}`；`Editor::set_sheet_grid(±5, 5..100)` /
  `set_sheet_size(±20, 200..4000)`；属性面板空选中态三个步进器（网格/宽度/高度）= 全部可撤销；
* **ERC 驱动冲突**：同一网 ≥2 个 `pushpull_*` 引脚驱动 → error 并列出引脚；单驱动不误报；
  issue 关联首个驱动引脚（配合上轮 ERC 列表点击跳转）；
* 测试：GUI **93/93**（+ ERC 冲突 ×2、图纸编辑撤销）；截图 `gui-sheet-edit.png`。

### 255.2 验证

* gui 0 warning、93/93、`.app` 打包 OK、应用已重启；
* 全量门禁 `tools/check-gui.sh` 退出码 0。

### 255.3 下一轮

能力域补缺继续：PDF/打印导出、真正脏区重绘、快捷键自定义/命令面板；然后按 docs/36 做全表验收。

## 256 批次·一百七十六（**仿真系统内容·第 62 片）：P0 手感 —— 元件移动后手动走线跟随引脚（2026-11-26 task-329）

### 256.1 交付

* **根因**：`Scene.net_routes` 存绝对折线、`all_segments` 按存储渲染；移动元件只改坐标 → 拖过的线与引脚分离；
  先写 failing UI test 复现（`D1.cathode@(820,260)` 脱离走线首点 `(780,220)`）；
* **engine**：`gui/src/engine/edit.rs::RouteEditor::reanchor`（换首/末点 + 平移相邻拐点保持首末段走向 + 统一 `orthogonalize`；
  45° 网只换端点；1 单测）；
* **app**：新模块 `gui/src/app/route_follow.rs`（快照/重锚/恢复/撤销命令/`group_move`）；`Drag.routes0` 按下快照；
  `drag.rs` 预览重锚、释放 `Move`+`Route` 合成一个 `UndoCmd::Group`、Esc/拖回原位恢复；`nudge_selected` 同样接入；
  `drag.rs` 整体重写（修复并发编辑造成的残片），不变量注释补充走线跟随条款；
* 测试：GUI **106/106**（+`moving_element_keeps_manual_route_attached_to_pins`、+`reanchor_keeps_endpoints_on_pins_and_orthogonal`）。

### 256.2 验证

* 全量门禁 `tools/check-gui.sh` **EXIT=0**：主仓 323 passed（1 ignored 为既有 `cosim_pin_mode_follows_firmware_crl_crh`）、
  clippy 0、文档 40 篇、spec 100 文件/7 包/29 E2E、zs test 29/29、gui 106/106、截图 `/tmp/zs-gui-ci.png`（2640×1720）、`.app` OK；
* perf（空闲复测）：1000 元件 7082 prims / build_prims 3.76–3.82 ms；5000 元件 35082 prims / 31.73 ms
  （本批未触及渲染路径；docs/34 的 2.0/12.7 ms 已过时）。

### 256.3 下一轮

* 旋转/镜像/对齐接入走线重锚；`rotate_selected` 多选改为单条 `UndoCmd::Group`（先写 failing test）；
* 统一 Move/Rubber/Pan 进 drag 状态机（中键平移释放走 `drag_commit`）；拖拐点 UI 测试；
* P1 推挤布线 / 多端网主干-分支；P2 5k 元件帧预算剖析（31.7 ms → <16 ms）。

## 257 批次·一百七十七（**仿真系统内容·第 63 片）：P0 一步一撤销 + 变换后走线跟随（2026-11-26 task-330）

### 257.1 交付

* **复现**：新文件 `gui/src/undo_tests.rs` 5 个 failing test —— 多选旋转/多选删除各元件分别压撤销；
  `Cmd+D` 复制不写撤销且只选中最后副本；旋转/镜像/对齐后手动走线脱离引脚；
* **修复**：新模块 `gui/src/app/transform.rs`（旋转/镜像/对齐/分布/删除/复制），统一 `commit_transform`
  （重锚走线 → `group_move` 合成一条撤销 → `SceneEdited`）；删除降序、撤销逆序回插；复制选中全部副本；
* `app/state.rs` 1132 → 1000 行（迁出 8 个函数）；`drag_tests` 几何快照增加 `mirror` 字段（断言更严）；
* docs/34 模块树补 `drag.rs / route_follow.rs / transform.rs`。

### 257.2 验证

* 全量门禁 `tools/check-gui.sh` **EXIT=0**：主仓 323 passed（1 ignored 为既有 cosim 用例）、clippy 0、文档 40 篇、spec 100 文件/7 包/29 E2E、zs test 29/29、gui **111/111**、截图 `/tmp/zs-gui-ci.png`（2640×1720）、`.app` OK；
* perf 1000 元件：7082 prims / build_prims 3.15 ms（未触及渲染路径）。

### 257.3 下一轮

* `state.rs` 继续拆（命中测试 / 路由查询 / 网表操作各成模块，目标 <600 行）；
* Move/Rubber/Pan 收进统一状态机（中键平移释放走 `drag_commit`）；拖拐点 UI 测试；
* P1 推挤布线 / 多端网主干-分支；P2 5k 元件帧预算剖析。

## 258 批次·一百七十八（**仿真系统内容·第 64 片）：组件化 —— `app/state.rs` 按职责拆分（2026-11-26 task-331）

### 258.1 交付

* `gui/src/app/state.rs` 1000 → 168 行；脚本按函数名 + 花括号配对整段迁移 49 个函数（函数体零改动）到：
  `hit_test.rs`（13）/ `net_edit.rs`（10）/ `io.rs`（6）/ `sheet_ops.rs`（7）/ `sim_link.rs`（9）/ `prefs.rs`（4）；
* 拆分后逐条清理未使用导入（未用全局 `allow` 屏蔽）；`app/` 全部 < 600 行；docs/34 模块树同步。

### 258.2 验证

* gui 编译 0 warning、**111/111**；全量门禁 `tools/check-gui.sh` **EXIT=0**：主仓 323 passed（1 ignored 既有）、clippy 0、文档 40 篇、spec 100/7/29、zs test 29/29、截图 `/tmp/zs-gui-ci.png`、`.app` OK；perf 1000 元件 build_prims 3.44 ms。

### 258.3 下一轮

* Move/Rubber/Pan 收进统一状态机（中键平移释放走 `drag_commit`）；拖拐点 / 插删拐点 UI 测试；
* P1 推挤布线 / 多端网主干-分支；P2 5k 元件帧预算剖析。

## 259 批次·一百七十九（**仿真系统内容·第 65 片）：P0 拖拽单会话不变量 + 拖拐点测试（2026-11-26 task-332）

### 259.1 交付

* **复现**：`gui/src/drag_tests.rs::middle_button_during_element_drag_does_not_lose_snapshot`（左键拖元件途中按/松中键 →
  Move 快照被覆盖，R1 停在 (440,260)、无撤销）；
* **修复**：`gui/src/app/input.rs` 单会话不变量——已有拖拽时中键按下忽略；中键松开只结束 Pan 并走 `drag_commit`；
* **补覆盖**：`drag_corner_handle_moves_both_axes_and_undoes`（拖拐点手柄两轴/吸附/正交/端点不离引脚/一步撤销）；
* 清理测试构建 3 条既有 warning（`model/mod.rs` 未用 BTreeMap、`ui_tests.rs` 未用 Scene 与多余 `mut`）；
* docs/36 验收清单勾选"拖段/拖拐点/拖后正交"。

### 259.2 验证

* gui 编译与测试构建 0 warning、**113/113**；全量门禁 `tools/check-gui.sh` **EXIT=0**：主仓 323 passed（1 ignored 既有）、clippy 0、文档 40 篇、spec 100/7/29、zs test 29/29、截图 `/tmp/zs-gui-ci.png`、`.app` OK；perf 1000 元件 build_prims 3.23 ms。

### 259.3 下一轮

* "所有编辑一步一撤销"逐项验收（重命名/标签/总线/连线/放置），补齐后勾选；
* P1：多端网（>2 引脚）主干-分支拓扑 → `net_routes` 按分支存储；推挤布线；连线实时避让预览；
* P2：5k 元件帧预算剖析（31.7 ms → <16 ms）。

## 260 批次·一百八十（**仿真系统内容·第 66 片）：P0 "所有编辑一步一撤销 + Cmd+Z 完全恢复"逐项验收（2026-11-26 task-333）

### 260.1 交付

* 新增 `gui/src/undo_roundtrip_tests.rs`（6 个 UI 测试，`main.rs` 以 `#[cfg(test)]` 注册）：统一 `roundtrip()` 断言——
  动作改变场景、恰好 +1 条撤销、Cmd+Z / Cmd+Shift+Z / Cmd+Z 三次比对整份 `Scene` 序列化快照；
* 覆盖：放置元件、拖动/旋转/镜像/复制/删除元件、连线、删网、拖线段、Alt+点击脱线、重命名网（连带标签）、
  放网络标签、放/删总线、图纸网格/尺寸；
* 编辑器代码无需修改：全部编辑类型已满足一步一撤销与完全往返；
* docs/36 验收清单勾选"所有编辑一步一个 Undo；Cmd+Z 完全恢复"，§6 增加 P0-6 记录。

### 260.2 验证

* GUI **121/121**；全量门禁 `tools/check-gui.sh` **EXIT=0**：主仓测试/clippy/文档/spec 100/7/29、zs test 29/29、
  截图 `/tmp/zs-gui-ci.png`、`.app` OK；perf 1000 元件 build_prims 3.37 ms。

### 260.3 下一轮

* 验收项"命中优先级稳定且容差随 zoom"：补 zoom 0.5/1/2 下线/引脚/标签/元件命中测试；
* P1：多端网（>2 引脚）主干-分支拓扑 → `net_routes` 按分支存储；推挤布线；连线实时避让预览；
* P2：5k 元件帧预算剖析（31.7 ms → <16 ms）。

## 261 批次·一百八十一（**仿真系统内容·第 67 片）：P0-7 引脚拉线 + 多端网走线跟随 + GUI clippy 进门禁（2026-11-26 task-334）

### 261.1 交付

* **选择工具从引脚拉线**：新模块 `gui/src/app/pin_wire.rs` + `DragKind::Wire`；引脚按下拖动 ≥5px 出预览线，
  释放在另一引脚 = 连线（一步撤销），释放在空白不改网表，Esc 取消，单击引脚只选中；
  命中优先级修正：已连线引脚上线优先（`HitCandidates.pin_start_nets`），修复 `shift_click_selects_multiple_nets…` 回归；
* **多端网走线跟随**：新增 `gui/src/net_follow_tests.rs`（3 引脚网，拖三个元件 + 三步撤销均不断线）；
  编辑器代码已满足，变异验证（关闭重锚 → 失败）证明测试有效；更正上一轮"只有首对引脚跟随"的判断；
* **GUI clippy 清零并进门禁**：19 个错误修复（类型别名、冗余 return/闭包等），`tools/check-gui.sh` 第 5 步加 clippy，步骤编号统一 /7；
* docs/36：§2.4"端点脱线/改接""引脚级断开/重连"改为 ✅，§6 增加 P0-7，更正 P0-3 遗留注记。

### 261.2 验证

* GUI **129/129**、GUI clippy 0；全量门禁 `tools/check-gui.sh` **EXIT=0**（日志 `/tmp/zs-gate.log`）。

### 261.3 下一轮

* 验收项"命中优先级稳定且容差随 zoom"：zoom 0.5/1/2 下线/引脚/标签/元件命中测试；
* P1：推挤布线、连线实时避让预览、多端网主干-分支拓扑存储；
* P2：5k 元件帧预算剖析（31.7 ms → <16 ms）。

## 262 批次·一百八十二（**仿真系统内容·第 68 片）：P0-8 命中优先级与容差随缩放稳定（2026-11-26 task-335）

### 262.1 交付

* 新增 `gui/src/zoom_hit_tests.rs`（`main.rs` 以 `#[cfg(test)]` 注册）：zoom 0.5/1/2 下真实点击验证线（3px 命中 / 12px 不命中）、
  元件本体、悬空引脚单击（只选中、网表不变）；屏幕坐标经编辑器 `w2s` 换算，不依赖 zoom=1 的 `screen()`；
* 编辑器代码无需修改；变异验证（去掉线容差 `/ zoom` → zoom 0.5 失败）证明测试有效；
* docs/36 验收清单勾选"命中优先级稳定且容差随 zoom"，§6 增加 P0-8。

### 262.2 验证

* GUI **130/130**；全量门禁 `tools/check-gui.sh` 结果见本批门禁日志 `/tmp/zs-gate.log`。

### 262.3 下一轮

* 验收项"连线后网表/ERC/仿真数据同步更新"：连线/脱线后 ERC 标注与探针数据刷新测试；
* P1：推挤布线、连线实时避让预览、多端网主干-分支拓扑存储；
* P2：5k 元件帧预算剖析（31.7 ms → <16 ms）。

## 263 批次·一百八十三（**仿真系统内容·第 69 片）：P0-9 底图缓存失效补全（2026-11-26 task-336）

### 263.1 交付

* **复现**：`gui/src/app/render_cache.rs::signature_covers_every_base_layer_field`（移动网络标签签名不变 → 底图旧画面）；
* **修复**：场景签名覆盖标签/总线/元件读数/io_v/元件参数/子图端口等全部底图字段；视图键加入仿真样本索引、主题与字号（`style_flags`）；
* `--perf` 增加 `sig:` 输出（场景签名每帧耗时），`perf:` 行格式不变；
* ERC/探针确认为每帧现算，无过期风险；docs/36 §6 增加 P0-9。

### 263.2 验证

* GUI **132/132**、GUI clippy 0；scene_signature 1000 元件 0.066 ms、5000 元件 0.361 ms；全量门禁结果见 `/tmp/zs-gate.log`。

### 263.3 下一轮

* 验收项"连线后网表/ERC/仿真数据同步更新"：补 UI 级测试（连线/脱线/撤销后 ERC 标注数量与网表一致）后勾选；
* P2：5k 元件 build_prims 28.8 ms → <16 ms（视口裁剪：只为可见元件生成 Prim）；
* P1：推挤布线、连线实时避让预览。

## 264 批次·一百八十四（**仿真系统内容·第 70 片）：P0-10 连线后网表/ERC 同步验收（2026-11-26 task-337）

### 264.1 交付

* 新增 `gui/src/erc_sync_tests.rs`（`main.rs` 以 `#[cfg(test)]` 注册）：拉线/撤销/重做/Alt 脱线/撤销 五步，
  每步 ERC 悬空告警 == 未入网引脚、标注数 == 带定位 issue 数；
* 编辑器代码无需修改；变异验证（ERC 读空网表 → 失败）证明测试有效；
* docs/36 验收清单勾选"连线后网表/ERC/仿真数据同步更新"，§6 增加 P0-10。

### 264.2 验证

* GUI **133/133**；全量门禁结果见 `/tmp/zs-gate.log`。

### 264.3 下一轮

* P0 验收"大场景（5k 元件）交互仍流畅"：build_prims 视口裁剪（只为可见元件/线生成 Prim），5k 元件 28.8 ms → <16 ms；
* P1：推挤布线、连线实时避让预览。

## 265 批次·一百八十五（**仿真系统内容·第 71 片）：P0-11 交叉跳线二维分桶（2026-11-26 task-338）

### 265.1 交付

* 剖析 5k 元件帧：交叉跳线 14.50 ms 为最大头（只按 x 分桶导致超线性）；
* `gui/src/model/routing.rs::crossing_hops` 改二维网格分桶；新增随机散布线段的暴力等价性测试；
* docs/36 §6 增加 P0-11。

### 265.2 验证

* 跳线 14.50 → 2.7 ms；5k 元件 build_prims 28.4 → 中位 14.85 ms（空闲 5 次 14.45–16.72）；
* GUI **134/134**、GUI clippy 0；全量门禁结果见 `/tmp/zs-gate.log`。

### 265.3 下一轮

* 视口裁剪：GUI 底图只为可见区域（含边距）的元件/线段/跳线生成 Prim，SVG 导出保持全量；目标 5k 元件稳定 <8 ms 后勾选"5k 元件流畅"；
* P1：推挤布线、连线实时避让预览。

## 266 批次·一百八十六（**仿真系统内容·第 72 片）：P0-12 底图视口裁剪（2026-11-26 task-339）

### 266.1 交付

* `render/prim.rs`：`PrimsInput.cull` 视口裁剪（线段/跳线/junction/元件），画布开启，SVG 导出/预览保持全量；
* 新增 `gui/src/cull_tests.rs`（裁剪 ⊆ 全量、画布内不漏、显著减少；导出不裁剪），变异验证有效；
* `--perf` 新增 `perf-view:`（画布真实路径）；`ZS_GUI_PERF_SPLIT` 增加坐标表耗时；
* docs/36 验收清单勾选"大场景（5k 元件）交互仍流畅"，§6 增加 P0-12。

### 266.2 验证

* 5k 元件可见底图 prims 35082 → 410，build_base_prims(cull) ≈10 ms；GUI **136/136**、clippy 0；全量门禁结果见 `/tmp/zs-gate.log`。

### 266.3 下一轮

* 坐标表复用/增量（4.3 ms → <1 ms）；
* P0 验收"截图基线"：固定场景截图像素签名对比；
* P1：推挤布线、连线实时避让预览。

## 267 批次·一百八十七（**仿真系统内容·第 73 片）：P0-13 走线统一与缓存（2026-11-26 task-340）

### 267.1 交付

* `model/routing.rs::scene_segments` 统一三处重复的建表 + 全量路由；`Editor::segs_shared` 按场景签名缓存，
  命中测试/叠加层/底图共用；`PrimsInput.segs`（画布传缓存，导出/基准现算）；
* 新增 `gui/src/seg_cache_tests.rs`（编辑/撤销/直接改场景后缓存 == 现算），变异验证有效；
* `--perf` 新增 `route:` 行；docs/36 §6 增加 P0-13。

### 267.2 验证

* 5k 元件每次鼠标移动取走线 7.5–7.9 ms → ≈0.35 ms；GUI **137/137**、clippy 0；全量门禁结果见 `/tmp/zs-gate.log`。

### 267.3 下一轮

* 引脚坐标表并入缓存（底图重建再省 ≈4 ms）；
* 视觉：U1 上方仿真读数与元件名重叠（截图可见），叠加层文字避让；
* P0 验收"截图基线"；P1：推挤布线、连线实时避让预览。

## 268 批次·一百八十八（**仿真系统内容·第 74 片）：P0-14 叠加层文字避让（2026-11-26 task-341）

### 268.1 交付

* 复现：默认场景 U1 元件名与 MCU 引脚读数重叠（`overlay_layout_tests.rs`）；
* 新增 `gui/src/render/label_layout.rs`（纯几何避让 + 2 单测），画布叠加文字统一经其放置，网名标签固定；
* docs/36 §6 增加 P0-14。

### 268.2 验证

* GUI **140/140**、clippy 0；截图 `/tmp/zs-gui-label.png`；全量门禁结果见 `/tmp/zs-gate.log`。

### 268.3 下一轮

* 引脚坐标表并入走线缓存（底图重建再省 ≈4 ms）；
* P0 验收"截图基线"：固定场景截图像素签名对比；
* P1：推挤布线、连线实时避让预览。

## 269 批次·一百八十九（**仿真系统内容·第 75 片）：P0-15 底图重建去掉全量建表（2026-11-26 task-342）

### 269.1 交付

* `render/prim.rs`：有缓存走线时不再为全部元件建障碍/引脚表；结点坐标按需查询；无缓存路径统一 `scene_segments`；
* `cull_tests::base_prims_identical_with_cached_segments`（缓存 vs 现算底图逐项一致），变异验证有效；
* `--perf` 的 `perf-view:` 改为画布真实路径（裁剪 + 缓存走线）；docs/36 §6 增加 P0-15。

### 269.2 验证

* 5k 元件底图重建 ≈10 ms → 0.98–1.71 ms；GUI **141/141**、clippy 0；全量门禁结果见 `/tmp/zs-gate.log`。

### 269.3 下一轮

* P0 验收"截图基线"：固定场景截图像素签名对比（容差），进门禁；
* P1：推挤布线、连线实时避让预览。

## 270 批次·一百九十（**仿真系统内容·第 76 片）：P0-16 截图基线进门禁 + 启动参数收紧（2026-11-26 task-343）

### 270.1 交付

* `gui/src/render/pixel_diff.rs` + `--compare-png`；`tools/check-gui.sh` 第 6 步加入截图基线对比（`gui/baselines/led-dark.png`，≤0.5%）；
* `gui/src/cli.rs::parse_launch`：未知开关报错，不再当场景路径（历史垃圾文件 `gui/--perf`、`gui/--perf.znet.json` 待确认后删除）；
* docs/36 验收清单勾选"截图基线 + 事件测试 + 引擎测试全绿"——**P0 验收清单全部完成**；§6 增加 P0-16。

### 270.2 验证

* GUI **146/146**、clippy 0；同图 0 像素差、换主题 99.5% 差并失败；全量门禁结果见 `/tmp/zs-gate.log`。

### 270.3 下一轮

* P1：推挤布线（移线时推开邻居）、连线实时避让预览、多端网主干-分支拓扑存储；
* 截图基线扩展：浅色/高对比/英文各一张。

## 271 批次·一百九十一（**仿真系统内容·第 77 片）：P1-1 推挤布线（单遍）（2026-11-26 task-344）

### 271.1 交付

* 新增 `gui/src/engine/shove.rs`（推挤算法 + 6 单测）、`gui/src/app/shove_drag.rs`（快照/幂等预览/撤销/Esc）、`gui/src/shove_tests.rs`（UI）；
* 拖线段时把平行邻居推到一个网格外，引脚端点不动，与被拖网一步撤销；
* docs/35 新增 §6 推挤布线；docs/36 能力表"推挤布线" ❌ → 🟡，§6 增加 P1-1。

### 271.2 验证

* GUI **153/153**、clippy 0；变异验证（关闭推挤 → UI 测试失败）；全量门禁结果见 `/tmp/zs-gate.log`。

### 271.3 下一轮

* P1：连线实时避让预览（拉线/W 工具预览走 A* 避开元件）；级联推挤；多端网主干-分支拓扑存储；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 272 批次·一百九十二（**仿真系统内容·第 78 片）：P1-2 拉线实时避让预览（2026-11-27 task-345）

### 272.1 交付

* 新增 `gui/src/app/wire_route.rs`（障碍收集/终点吸附/预览缓存/`avoid_route`）、`gui/src/wire_route_tests.rs`（3 条 UI 测试）；
* `engine/router.rs`：新增 `route_or_elbow`（A* 优先、L 形兜底）+ 4 单测；修复离网格端点产生斜段（统一 `orthogonalize`）；
* `canvas.rs` 预览改调 `wire_preview_points`；`net_edit::connect` 正交模式新建两端网写入同一避让走线（一步撤销）；
* docs/36 能力行 🟡 → ✅、§6 增加 P1-2；docs/35 新增 §7；docs/34 模块列表加 `wire_route.rs`。

### 272.2 验证

* GUI **160/160**、GUI clippy 0；全量门禁 `tools/check-gui.sh` EXIT=0（主仓 139、zs test 29/29、截图基线通过、.app 校验通过）；
* 性能：1000 元件 build_prims 3.23 ms（3.2 µs/元件），预览 A* 有缓存 + 20k 扩展上限。

### 272.3 下一轮

* P1：级联推挤；多端网主干-分支拓扑存储；网络高亮联动、查找增强（引脚/标签跳转）；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 273 批次·一百九十三（**仿真系统内容·第 79 片）：P1-3 级联推挤（2026-11-27 task-346）

### 273.1 交付

* `gui/src/engine/shove.rs`：新增 `shove_cascade`（分波 + 锁定防循环 + 深度上限）+ 4 单测，单遍 `shove` 保持不变作为基元；
* `gui/src/app/shove_drag.rs`：拖段推挤改为级联，`SHOVE_MAX_DEPTH = 4`；
* `gui/src/shove_tests.rs`：新增三网级联 UI 测试（独立场景 `shove3.zsch.json`）；
* docs/36 能力行与 §6 P1-3、docs/35 §5/§6、docs/34 模块说明同步。

### 273.2 验证

* GUI **165/165**、GUI clippy 0；变异验证（深度改 1 → 级联 UI 测试失败，已撤销）；全量门禁见 `/tmp/zs-gate.log`。

### 273.3 下一轮

* P1：多端网主干-分支拓扑存储（使多端网也能手动走线/推挤）；网络高亮联动、查找增强（引脚/标签跳转）；
* 排查 build_prims 由 2.76 ms 升至 ~3.3 ms 的原因；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 274 批次·一百九十四（**仿真系统内容·第 80 片）：P1-4 多端网主干-分支拓扑（2026-11-27 task-347）

### 274.1 交付

* 新增 `gui/src/engine/topology.rs`（`auto_trunk`/`trunk_branch` + 6 单测）、`gui/src/app/trunk_drag.rs`、`gui/src/trunk_tests.rs`（3 条 UI）；
* `Scene.net_trunks` 新字段（空表不写盘）；`all_segments` 主干-分支渲染；撤销快照/改名/删网/场景签名同步；
* `connect` 并网成 ≥3 端自动建主干（一步撤销）；`drag.rs` 多端网拖主干只改坐标、拖分支不改几何；
* docs/36 §6 P1-4、docs/35 §5/§8、docs/34 模块列表同步。

### 274.2 验证

* GUI **174/174**、GUI clippy 0；变异验证（关闭主干渲染 + 并网不建主干 → 3 条 UI 测试全部失败，已恢复）；全量门禁见 `/tmp/zs-gate.log`。

### 274.3 下一轮

* T 形连接点渲染（`TrunkLayout.junctions` 已输出，底图尚未画实心点）；多端网推挤；
* `model/routing.rs` 538 行，接近 600 上限：按"路由/命中/障碍索引"拆分；
* P1：网络高亮联动、查找增强（引脚/标签跳转）；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 275 批次·一百九十五（**仿真系统内容·第 81 片）：T 形连接点渲染 + routing.rs 拆分（2026-11-27 task-348）

### 275.1 交付

* 新增 `gui/src/model/junctions.rs`（连接点判定纯函数 + 2 单测），`render/prim.rs` junction 循环改调它（504 → 495 行）；
* `gui/src/model/routing.rs` 538 → 419 行：拆出 `model/obstacle_index.rs`（62 行）、`model/seg_query.rs`（69 行），`pub use` 重新导出，行为不变；
* docs/36 §6 P1-4b、docs/35 §8、docs/34 模块列表同步。

### 275.2 验证

* GUI **176/176**、GUI clippy 0；全量门禁见 `/tmp/zs-gate.log`；
* 性能：build_prims 波动 2.96–5.63 ms 与机器负载（load ≈ 10–11）相关，prims 数恒为 7082，判定非代码回退。

### 275.3 下一轮

* 多端网推挤；P1：网络高亮联动、查找增强（引脚/标签跳转）；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 276 批次·一百九十六（**仿真系统内容·第 82 片）：P1-5 查找增强——引脚跳转（2026-11-27 task-349）

### 276.1 交付

* `gui/src/app/find.rs`：`MatchKind::Pin` + `find_with_pins`（含 `.` 才搜引脚，悬空引脚可查）+ 2 单测；
* `gui/src/app/state.rs`：`find_matches` 传入全部符号引脚；`goto_match` 处理引脚（选网/选元件、居中、吸附环）；
* 新增 `gui/src/find_pin_tests.rs`（2 条 UI 测试）；docs/36 §6 P1-5。

### 276.2 验证

* GUI **180/180**、GUI clippy 0；变异验证（关闭引脚查找 → 3 条失败，已恢复）；全量门禁见 `/tmp/zs-gate.log`。

### 276.3 下一轮

* 网络高亮联动（选中网时引脚/标签/波形行同步高亮）；多端网推挤；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 277 批次·一百九十七（**仿真系统内容·第 83 片）：P1-6 网络高亮联动（2026-11-27 task-350）

### 277.1 交付

* 新增 `gui/src/model/net_highlight.rs`、`gui/src/highlight_tests.rs`（2 条 UI 测试）；
* `render/prim.rs` 叠加层画选中网引脚环；`ui/canvas.rs` 标签、`ui/wave_panel.rs` 波形行按 `Editor::net_highlighted` 高亮；
* docs/36 §6 P1-6、docs/34 模块说明同步。

### 277.2 验证

* GUI **182/182**、GUI clippy 0；变异验证（判定恒 false → 测试失败，已恢复）；截图 `/tmp/zs-highlight.png`；全量门禁见 `/tmp/zs-gate.log`。

### 277.3 下一轮

* 截图可见既有的文字重叠：`V33` 网名压在 V1 符号上、`P3.4 0.089 V low` 引脚读数压在 U1 上——排查 label_layout 对元件包围盒的避让；
* 多端网推挤；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 278 批次·一百九十八（**仿真系统内容·第 84 片）：网名标签避开元件（2026-11-27 task-351）

### 278.1 交付

* `gui/src/render/label_layout.rs`：新增 `WSeg` 别名与纯函数 `net_label_anchor`（+3 单测）；
* `gui/src/ui/canvas.rs`：网名锚点改调 `net_label_anchor`（元件包围盒与全场景走线每帧只算一次）；
* docs/36 §6 同步。

### 278.2 验证

* GUI **185/185**、GUI clippy 0；变异验证（恒返回默认 → 单测失败，已恢复）；
* 截图 `/tmp/zs-label-before.png` → `/tmp/zs-label-after.png`；全量门禁见 `/tmp/zs-gate.log`。

### 278.3 下一轮

* `V33` 现贴在画布左缘走线上，离标尺较近——后续可让候选点同时避开视口边缘；
* 多端网推挤；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 279 批次·一百九十九（**仿真系统内容·第 85 片）：多端网推挤（2026-11-27 task-352）

### 279.1 交付

* `gui/src/engine/shove.rs`：公开单段推挤基元 `segment_shift`（`engine/mod.rs` 导出）；
* `gui/src/app/shove_drag.rs`：`ShoveSnap` 改为 `{ routes, trunks }`，主干被推只平移 `coord`；新增 `trunk_segment`；
* `gui/src/app/drag.rs`：拖主干时拍快照并推开邻居，释放时主干 + 被推网合成一步撤销；
* `gui/src/app/commands.rs` / `history.rs`：新增单网撤销命令 `UndoCmd::Trunk`；`trunk_drag.rs::trunk_cmd` 改用它；
* `gui/src/trunk_shove_tests.rs`：2 条真实指针 UI 测试；
* docs/36（表格 ✅ + §6 P1-7）、docs/35（§6 与前言）同步。

### 279.2 验证

* GUI **187/187**、GUI clippy 0；变异验证 2 处（已恢复，无残留）；全量门禁见 `/tmp/zs-gate.log`。

### 279.3 下一轮

* 主干被推不级联（被推主干不再推别人）——如需可后续接入 `shove_cascade`；
* 网名标签候选点避开视口边缘；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 280 批次·二百（**仿真系统内容·第 86 片）：P2-4 叠加文字视口裁剪（2026-11-27 task-353）

### 280.1 交付

* `gui/src/ui/canvas.rs`：叠加文字层按视口（外扩 `OVERLAY_CULL_MARGIN`）裁剪，避让后再按锚点最终裁剪；新增全量参照 `overlay_labels_unculled`；网名引脚查找改哈希表；
* `gui/src/overlay_cull_tests.rs`：4 条测试（视口内生成 / 与全量一致 / 平移出现消失 / 性能报告）；
* docs/36（§2.11 表格 ❌ → 🟡、§6 P2-4）同步。

### 280.2 验证

* GUI **197/197**、GUI clippy 0；`tools/check-gui.sh` 退出码 0（日志 `/tmp/zs-check-gui.log`，截图 `/tmp/zs-gui-ci.png` 差异 0.0121%）；
* 性能：5000 元件叠加文字 10024 个 / 422.28 ms → 111 个 / 5.24 ms；1000 元件 21.13 ms → 1.36 ms。

### 280.3 下一轮

* 区域脏矩形局部重绘（GPUI 每帧整窗提交，需评估是否值得）；
* 叠加 Prim（选中网高亮/探针）也按视口裁剪；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 281 批次·二百〇一（**仿真系统内容·第 87 片）：P2-5 叠加 Prim 视口裁剪（2026-11-27 task-354）

### 281.1 交付

* `gui/src/render/prim.rs::build_overlay_prims`：选中/悬停网高亮、探针光晕与三角、选中网引脚环按视口裁剪；网集合判定改哈希集合；
* `gui/src/model/net_highlight.rs::net_pin_points`：元件查找改哈希表（O(引用)）；
* `gui/src/overlay_prim_cull_tests.rs`：3 条测试（大场景子集 + 内部不缺 + 显著减少 / 小场景恒等 / 性能报告）；
* docs/36（§2.11 表格、§6 P2-5）同步。

### 281.2 验证

* GUI **200/200**、GUI clippy 0；`tools/check-gui.sh` 退出码 0（截图 `/tmp/zs-gui-ci.png` 差异 0.0121%）；
* 性能（全选 + 全探针）：5000 元件叠加 Prim 30000 → 250 个，~72 ms → 3.26 ms；1000 元件 0.68 ms。

### 281.3 下一轮

* 区域脏矩形局部重绘可行性评估（GPUI 整窗提交）；
* 叠加层剩余全场景遍历（走线段过滤 O(段)）可借 RectIndex 进一步降到 O(可见)；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 282 批次·二百〇二（**仿真系统内容·第 88 片）：P2-6 叠加层线段空间索引（2026-11-27 task-355）

### 282.1 交付

* `gui/src/engine/seg_index.rs`：`SegIndex`（均匀网格、升序候选、超长线段/超大查询退化路径）+ 2 条单元测试；
* `gui/src/model/seg_query.rs::index_segments`；`gui/src/app/hit_test.rs::seg_index_shared`（与线段缓存同 Rc 失效）；`app/editor.rs` 新字段 + `SegIndexCache` 别名；
* `gui/src/render/prim.rs`：`PrimsInput.seg_index`，叠加层按视口取候选线段；其余构造处（SVG/PDF/基准/测试）传 None，行为不变；
* 测试：`overlay_seg_index_matches_linear_scan`、`overlay_seg_index_perf_report`，`seg_cache_tests` 追加索引断言；
* docs/36（§2.11、§6 P2-6）同步。

### 282.2 验证

* GUI **204/204**、GUI clippy 0；`tools/check-gui.sh` 退出码 0（截图差异 0.0121%）；
* 5000 元件 15000 段：叠加线段遍历 0.599 → 0.310 ms，建索引 2.50 ms（编辑后一次）；`--perf 1000` 底图 7082 prims。

### 282.3 下一轮

* 区域脏矩形局部重绘可行性评估（GPUI 整窗提交）；
* 命中测试 `net_at` 同样可改走 `SegIndex`（当前 O(段)）；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 283 批次·二百〇三（**仿真系统内容·第 89 片）：P2-7 命中测试线段空间索引（2026-11-28 task-356）

### 283.1 交付

* `gui/src/model/seg_query.rs::net_at_indexed`（与线性版语义逐点一致，含回退路径）；
* `gui/src/app/hit_test.rs::net_at_world` 改走缓存 `SegIndex`；`model/routing.rs` 线性 `net_at` 导出限定 `#[cfg(test)]`；
* 测试：新增 `gui/src/net_at_index_tests.rs`（一致性 / 过期索引回退 / 性能报告）；
* docs/36（§6 P2-7）同步。

### 283.2 验证

* GUI **207/207**、GUI clippy 0；`tools/check-gui.sh` 退出码 0（截图差异 0.0121%）；
* 每次命中：3000 段 11.83 → 0.36 µs，15000 段 60.35 → 0.52 µs；`--perf 1000` 底图 7082 prims、2.77 ms。

### 283.3 下一轮

* 引脚/标签命中（`pin_at` / `net_label_at`）评估是否同样走空间索引；
* 区域脏矩形局部重绘可行性评估（GPUI 整窗提交）；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 284 批次·二百〇四（**仿真系统内容·第 90 片）：P2-8 引脚命中空间索引（2026-11-28 task-357）

### 284.1 交付

* 新增 `gui/src/model/pin_query.rs`（引脚表 / 点索引 / 线性与索引两版最近引脚查询）；
* `gui/src/app/hit_test.rs::pin_at` 改走 `pins_shared` 缓存；`app/editor.rs` 新增 `pin_cache`；
* 测试：新增 `gui/src/pin_at_index_tests.rs`（引脚表一致 / 索引一致 / 过期回退 / 性能报告）；
* `net_label_at` 评估：仅按下时调用、已视口裁剪，不改；
* docs/36（§6 P2-8）同步。

### 284.2 验证

* GUI **211/211**、GUI clippy 0；`tools/check-gui.sh` 退出码 0（截图差异 0.0121%）；
* 每次命中：2000 引脚 184.94 → 0.17 µs，10000 引脚 875.52 → 0.15 µs。

### 284.3 下一轮

* 元件命中 `hit`（同样逐元件 symbol_for 克隆）改走包围盒缓存 + 索引；
* 区域脏矩形局部重绘可行性评估（GPUI 整窗提交）；
* 待确认：删除 `gui/--perf`、`gui/--perf.znet.json` 两个历史垃圾文件。

## 285 批次·二百〇五（**仿真系统内容·第 91 片）：元件参数编辑（属性面板）（2026-11-30 task-358）

### 285.1 交付

* **组件包参数元数据**：`model/library.rs::ParamSpec`（name/unit/default/min/max/description/step），
  加载 `component.yaml` 的 `parameters.*`（此前只取 default 数值）；无元数据的 defaults 也回退成可编辑项；
* **参数编辑逻辑**：新模块 `gui/src/app/params.rs`
  - `param_specs` / `effective_param`（实例覆盖优先）/ `param_is_override` /
    `set_element_param`（min/max 夹取）/ `nudge_element_param`（按量级自适应步进）/ `reset_element_param`；
  - 统一 `UndoCmd::Param { idx, key, from, to }`，`history.rs` 支持撤销/重做；
  - `format_param_value`：Ω/kΩ/MΩ、pF/nF/µF/mF、V/A/W/% 自适应格式；
* **属性面板「参数」区**：每个参数一行（描述或键名 + −/+ 步进 + 覆盖时 ↺ 复位），
  覆盖值用强调色显示；布局紧凑不溢出；
* **导出联动**：znet/1 按"实例覆盖优先"取值（测试断言 470Ω 覆盖写入网表）；
* 测试：GUI **215/215**（+参数元数据/格式化/步进 3 条、端到端编辑/复位/撤销/导出 1 条）；
* 截图 `gui-params.png`；截图基线 `gui/baselines/led-dark.png` 因新增参数区同步更新。

### 285.2 验证

* gui 0 warning / 215 测试全绿；`.app` 已重新打包并启动（PID 82553）；
* 全量 `tools/check-gui.sh` 退出码 0（基线更新后复核）。

## 286 批次·二百〇六（**仿真系统内容·第 92 片）：macOS 系统菜单栏 + i18n 全量收口（2026-11-30 task-359）

### 286.1 交付

* **macOS 系统菜单栏**：新模块 `gui/src/app/native_menu.rs`
  - `cx.set_menus` 安装：应用菜单（About/服务/退出）+ 文件 + 编辑 + 视图 + 帮助；
  - 动作：`actions!` 定义 + `App::on_action` 经全局 `WeakEntity<Editor>` 转发（保存/导出 znet/SVG/PDF/波形、
    恢复自动保存、撤销/重做/全选/删除/旋转/自动布线、适合窗口/放大/缩小/网格/波形、主题子菜单、
    语言子菜单、设置、快捷键、关于）；
  - 绑定 Cmd+S/E/Z/Shift+Z/A/Alt+R/, 为系统菜单快捷键；
  - **窗口内 macOS 不再自绘菜单**（`menu_bar.rs` 按 `cfg(target_os="macos")` 只保留标题/状态行）；
    Windows/Linux 仍用窗口内菜单；
  - 实测：系统菜单栏显示 `Zhul Schematic | 文件 编辑 视图 帮助`（截图 `/tmp/menubar2.png`）。
* **i18n 全量收口**：
  - `i18n::localize(lang, text)`：精确字典优先 + 动态消息短语替换表（~80 条），
    `EditorEvent::label_lang()` 让"最后事件"按语言输出；
  - 状态栏（保存态/事件/初始"Packages 6 · scene loaded"）、属性面板（旋转/参数/亮度、参数描述英文显示键名）、
    设置面板（主题 Dark/Light/High contrast、波形面板）、快捷键帮助（Space + drag / Middle-drag /
    Wheel / Arrow keys）、窗口标题全部双语；
  - 测试：GUI **217/217**（+`localize` 动态状态/界面词条覆盖 ×2）。
* 验证：`tools/check-gui.sh` 退出码 0；`.app` 已打包重启（PID 90398）。

### 286.2 下一轮

- Windows/Linux 窗口内菜单补齐同样的动作集；菜单语言切换后自动重建（当前需重启）；
- i18n：上下文菜单/查找面板/波形面板提示逐项核对；组件参数描述支持 en 字段；
- 继续 docs/36 能力域收口（PDF/打印、真正脏区、位号重命名等）。
