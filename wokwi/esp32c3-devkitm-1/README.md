# ESP32-C3-DevKitM-1 —— 应用镜像**已经能做出来**了；Wokwi 里跑不跑得起来**未验证**

**先说结论（2026-10-17 更新，不绕弯）**：

| 层 | 状态 |
| --- | --- |
| ① 镜像格式 | ✅ **已实现**：`zl build` 对声明了 `[chip] image = "esp-app"` 的芯片多产 `app.espimage.bin`（魔数 `0xE9`、扩展头、段表、XOR 校验和、附加 SHA-256）。官方 `esptool image_info` 判 **Checksum valid + Validation Hash valid**；与 `esptool elf2image --use_segments` 的输出**逐字节相同**（证据见 §1.1） |
| ② 烧到哪 | ✅ **有来源**：应用镜像放 `0x10000` —— 那个偏移由**分区表**的 `factory` app 条目决定（`gen_esp32part.py` 的 `ALIGNMENT[APP_TYPE]`，见 §1.2）；"把裸应用镜像放 `0x0` 让 ROM 直接跳"是**错的**（ROM 在偏移 0 处要的是二级引导，见 `spec/packages.md` §4.5.1）|
| ③ 板上真的启动 | ⚠️ **host 侧已成链，真板未验证**：`zl build --boot-chain` 产出 `flash.espimage.bin`（二级引导 @0 + 分区表 @0x8000 + 应用 @0x10000，每条事实有出处、每个字节有断言，与 `esptool elf2image`/`merge_bin`/`gen_esp32part.py` **逐字节相同**）；**真板"复位后跑起来"仍未验证**（`spec/packages.md` §4.5.1 与 `docs/15` §6.8 的 R15 行）|
| ④ Wokwi 里能不能跑 | ❌ **未验证**（本机没有 `WOKWI_CLI_TOKEN`，一次仿真都没跑过）—— 见 §5 |

**分工（2026-10-17 更新：这条链现在由 zl 合成了）**：ESP32 的启动链是 ROM → 二级引导 →
应用分区；我们的应用镜像要**跑起来**，必须有人先把 Flash 映射进 IROM 窗口（`0x42000000`）、
初始化 DRAM 与时钟树 —— 那些是**引导程序**的活，由官方 IDF 的二级引导干。
已经落地的分工是：**`zl build --boot-chain` 自己拼这条链**（引导 + 我们生成的分区表 + 应用，
`spec/packages.md` §4.5.1），引导产物由使用者提供（`--bootloader <路径>` / `.zl/boot/` /
`ZL_ESP_BOOTLOADER`；**外部二进制不入库**，只 pin URL + ref + SHA-256 + 许可证）；
拿不到引导就点名 `E8004`，**不再静默产出一个"能烧但跑不起来"的裸应用镜像**。

- 固件源码：[`examples/blink-c3/main.zl`](../../examples/blink-c3/main.zl)（板级包 `espressif/esp32c3_devkitm_1`）
- 本目录固件（生成物，`./build.sh` 产出）：`fw/app.bin`、`fw/app.elf`、`fw/app.espimage.bin`
- 电路：[`diagram.json`](diagram.json)（板子 + 串口；`wokwi-cli 0.28.1 lint` 通过）

---

## 1. 我们产出的镜像到底长什么样（实测）

| 项 | 实测值 | 说明 |
| --- | --- | --- |
| `app.espimage.bin` 字节数 | **131120 B**（blink-c3 release） | 应用镜像（含 64 KB 页对齐填充）|
| 首字节 | **`0xE9`** | ESP 应用镜像魔数（`ESP_IMAGE_MAGIC`）|
| 段 | 4 段：填充段 + `.text`@`0x42000000` + 填充段 + `.data` 初值@`0x42010000` | `.data` 的装载镜像单独占一页（见 §1.1）|
| `app.bin`（平镜像） | **65540 B** | 按 LMA 打包；`.data` 的 LMA 被放到页边界 ⇒ 尺寸随页对齐变大 |
| ELF `e_machine` / `e_entry` | **243（RISC-V）/ `0x42000000`** | 一致（入口 = IROM 窗口起始）|

### 1.1 证据：官方 esptool 判 valid + 逐字节相同

```text
$ PYTHONPATH=.tooling/esptool python3 -m esptool image_info \
    target/zl-build/rv32imc-release-blink-c3-main/app.espimage.bin
File size: 131120 (bytes)
Detected image type: ESP32-C3
Image version: 1
Entry point: 42000000
4 segments

Segment 1: len 0x0ffd8 load 0x00000000 file_offs 0x00000018 [PADDING]
Segment 2: len 0x00560 load 0x42000000 file_offs 0x0000fff8 [IROM]
Segment 3: len 0x0fa90 load 0x00000000 file_offs 0x00010560 [PADDING]
Segment 4: len 0x000004 load 0x42010000 file_offs 0x0001fff8 [IROM]
Checksum: 2f (valid)
Validation Hash: dd6782cad63e9c4b8edd857fa61cb1ab31ea4d03bb36b69629d067c8b4457450 (valid)
```

```text
$ ZL_ESPTOOL_PYTHONPATH=.tooling/esptool \
    cargo run -p zl-link --example compare_with_esptool -- <app.elf>
我们的镜像：131120 字节（4 段）
esptool    ：131120 字节
✓ 逐字节相同（131120 字节）
```

**为什么会有"填充段"**：ESP 的 flash 段必须落在**各自的 64 KB MMU 页**上，而镜像头占
24 字节 ⇒ 第一个 flash 段的文件位置要"右对齐"到 `addr % 64KB`，前面就出现一段填充
（esptool 报成 `[PADDING]`）。这是格式本身的性质，不是我们多写了东西。
**`.data` 的装载镜像要单独占一页**：esptool 直接拒绝"两个 flash 段落在同一个 64 KB 页"
（`bin_image.py` 里那句 FatalError），而 `.data` 的 LMA 默认紧跟 `.text` 之后 ⇒
链接脚本必须给 `.data` 一个自己的页（`zl_rt::linker_script_page_aligned`，
代价是镜像里最多 64 KB 的零填充 —— MMU 页的粒度，不是我们的选择）。

### 1.2 烧写偏移（**应用镜像放 `0x10000`**，有来源）

| 事实 | 值 | 来源 |
| --- | --- | --- |
| 分区表偏移 | `0x8000` | esp-idf `components/partition_table/Kconfig.projbuild` 的 `PARTITION_TABLE_OFFSET`（default `0x8000`，原文 "The address of partition table (by default 0x8000)"）|
| app 分区对齐 | `0x10000`（64 KB）| esp-idf `components/partition_table/gen_esp32part.py` 的 `ALIGNMENT = {APP_TYPE: 0x10000, …}` |
| 默认单 app 分区表 | `factory, app, factory, <空>, 1M`（Offset 列留空 ⇒ 由生成器按对齐放到 `0x10000`）| esp-idf `components/partition_table/partitions_singleapp.csv` |

⇒ **二级引导会去 `0x10000` 找应用**，所以我们的应用镜像通常烧在那里。
**"裸镜像放 `0x0` 让 ROM 直接跳"没有来源**：ESP32-C3 的 ROM 在 flash 偏移 `0` 处期待的是
一个**二级引导镜像**（也有 `0xE9` 头，但要多带 `esp_bootloader_desc_t`、SPI 参数与
"ROM 只加载 RAM 段"的语义），不是应用镜像。**未验证**：任何"放 `0x0` 直接跑"的说法
都要先有 ROM 的行为来源或用户的实测。

---

## 2. **怎么烧进真板子（ESP32-C3 SuperMini，用户手上那块）**

这一节只写**有来源**的引脚号与命令；查不到的写"缺哪份来源"。

### 2.1 产物

```text
target/zl-build/rv32imc-release-blink-supermini-main/app.espimage.bin   ← 要烧的就是它
target/zl-build/rv32imc-release-blink-supermini-main/app.elf            ← 调试/符号用
```

源码是 [`examples/blink-supermini/main.zl`](../../examples/blink-supermini/main.zl)
（板级包 `espressif/esp32c3_supermini`：GPIO8 板载 LED、GPIO9 BOOT、GPIO21/20 = UART0）。

### 2.2 进下载模式（**按住 BOOT → 点 RESET → 松 BOOT**）

| 事实 | 值 | 来源 |
| --- | --- | --- |
| BOOT 按键接在 **GPIO9** | GPIO9 是 ESP32-C3 的 strapping 脚之一 | ESP32-C3 数据手册的 *Strapping Pins* 章节；**用户实测**（他的板子就是这块）|
| 操作序列 | 按住 BOOT → 点一下 RESET → 松开 BOOT | ESP32-C3 的 strapping 约定（GPIO9 拉低进下载模式）；**用户的板子实测过这个操作** |
| SuperMini 的 RESET 按键 | 板上另一颗按键（丝印 RST/EN）| 社区原理图；**官方原理图未取得**（SuperMini 是第三方板，Espressif 文档里没有这个型号）|

> **为什么是"按住 BOOT 再点 RESET"**：GPIO9 只在**上电/复位那一刻**被采样决定启动模式；
> 先按住它再复位，芯片才会进 ROM 下载模式。松手之后再复位就又回到正常启动。

### 2.3 连接方式（两种，SuperMini 用第一种就够）

| 方式 | 硬件 | 命令里的差别 |
| --- | --- | --- |
| **USB Serial/JTAG（内置，一根线）** | USB-C 直连芯片的 USB Serial/JTAG（D+/D- 接芯片 GPIO18/GPIO19 —— 这是 ESP32-C3 的内置 USB 控制器，不是 UART0）| `esptool.py --chip esp32c3 write_flash …`（默认走 `/dev/tty.usbmodem*`）；看串口用 `esptool.py --chip esp32c3 -p <port> monitor`（USB Serial/JTAG 模式）|
| **外部 JTAG（OpenOCD）** | 一块 USB-JTAG 探针，TDI/TDO/TCK/TMS 接芯片的 JTAG 脚（**哪几个脚 = 缺来源**：要看 ESP32-C3 数据手册的 JTAG 章节与这块板的排针表；本仓库**没有**这块板的原理图）| `openocd -f board/esp32c3-builtin.cfg`（内置 USB-JTAG）或 `-f interface/<探针>.cfg -f target/esp32c3.cfg` 之后用 `esptool` 走 GDB stub / 或直接 `program` |

**本仓库不实现烧写协议**：`esptool` 在这里是 **host 侧工具**（地位与 `clang` 相同），
不是构建依赖 —— `zl build` 一个字节都不需要它。装法（只装到工作区内）：

```bash
python3 -m pip install --target .tooling/esptool esptool
```

### 2.4 烧写命令

**A. 只烧应用镜像（我们这份）到 `0x10000`** —— 需要板上**已有**能用的二级引导与分区表
（出厂模组通常有一份 Arduino/AT 固件，但它的分区表不一定留出应用区 ⇒ 见 §2.5）：

```bash
PYTHONPATH=.tooling/esptool python3 -m esptool --chip esp32c3 \
  -p /dev/tty.usbmodem* --before default_reset --after hard_reset \
  write_flash 0x10000 \
  target/zl-build/rv32imc-release-blink-supermini-main/app.espimage.bin
```

**B. 看串口**（115200；**注意 UART0 的脚是 GPIO21/GPIO20**，SuperMini 的 USB-C 直连的是
**USB Serial/JTAG**，两者是**不同的外设** —— 用内置 USB 看输出要芯片的 USB Serial/JTAG
被固件使能，而我们的运行时**没有**使能它 ⇒ 现在的固件在 USB 上看不到输出；
接 USB-TTL 到 GPIO21/GPIO20 才能看到 UART0）：

```bash
PYTHONPATH=.tooling/esptool python3 -m esptool --chip esp32c3 -p /dev/tty.usbmodem* \
  --before default_reset --after hard_reset monitor
```

### 2.5 **风险与"未验证"（先说清楚）**

| 项 | 状态 |
| --- | --- |
| 应用镜像格式合规 | ✅ 已由官方 `esptool image_info` 判 valid（§1.1）|
| 烧到 `0x10000` | ✅ **偏移有来源**（§1.2：分区表 `0x8000` + app 分区 64 KB 对齐 ⇒ 应用在 `0x10000`）；整条链与官方工具**逐字节相同**（引导 == `esptool elf2image`、分区表 == `gen_esp32part.py`、合并镜像 == `esptool merge_bin`）|
| **ROM 会不会直接跳我们的镜像** | ❌ **不会**（有来源）：ROM 在 flash 偏移 `0` 处期待的是**二级引导**，不是应用镜像 —— 所以裸应用镜像现在会被 `zl probe flash` 直接拒（`E9303`，`spec/packages.md` §4.5.1）|
| **板上是否真的启动** | ⚠️ **host 侧已成链、真板未验证**：`zl build --boot-chain` 产出 `flash.espimage.bin`（引导 + 分区表 + 应用），二级引导由 IDF 打（我们只核 SHA-256 并拼装）；**真板实测未做**（本轮板子不在线）|
| 二级引导 + 分区表 + 应用**合成一份**再烧 | ✅ **本仓库自己做**：`zl build --boot-chain --bootloader <引导.elf\|.bin>` ⇒ `flash.espimage.bin`（空隙补 `0xFF`，与 `esptool merge_bin` **逐字节相同**），再 `zl probe flash flash.espimage.bin --probe zhul/esp32c3-serial --port <端口>`。**真板复验未做** |
| CPU 时钟树 | ⚠️ 未配：芯片包**不实现** `zl_chip_clock_init`（缺 TRM 的 SYSTEM/RTC_CNTL 章节），板级包也不声明 `[clock]`。复位默认时钟够节拍用（SYSTIMER 走 XTAL÷2.5）|
| WS2812 / 彩色 LED | ❌ 未实现（DevKitM-1 的板载 RGB LED 是 WS2812）。SuperMini 多数版本是**普通 LED**，所以那边可以用 `Gpio.Output` 点 |

**结论（一句话）**：**镜像格式这一层已经做完并被厂商工具验证；"上板能不能跑"这一层仍未验证**，
而且**大概率**需要先解决引导链（用官方 bootloader 合成整份镜像再烧）—— 这一步要你实测。

---

## 3. Wokwi 那一边（**未验证**；现在镜像格式对上了，值得再试一次）

Wokwi 的 ESP32 家族**按 ESP-IDF 启动链跑**，不是"上电直接跳到固件"：

| 官方事实（原文要点） | 来源 |
| --- | --- |
| 自定义固件最推荐的做法是**合成一个含 bootloader + 分区表 + application 的单个 bin**（`esptool merge_bin`） | <https://docs.wokwi.com/guides/esp32>（*Custom Application Firmware*） |
| ESP32 家族给一个**纯 `.bin` 时，Wokwi 会自己补一个引导程序和一张默认分区表**，并模拟 4 MB Flash | <https://docs.wokwi.com/vscode/project-config>（*ESP32: application image vs. full image*） |
| ESP-IDF 工程是把 `flasher_args.json` 交给 Wokwi，它按里面的 `flash_files` **逐项装到各自的偏移** | <https://docs.wokwi.com/vscode/esp-idf> |
| 识别不出偏移时，"Wokwi 会当成**应用镜像**装在偏移 `0x10000`"；可用 `firmwareOffset` 手动指定 | <https://docs.wokwi.com/guides/esp32>（*Custom firmware offset*） |
| 排错条目：**application-only image 跑在 Wokwi 的默认引导与分区表上**；"程序不启动或打印 `invalid header`"时要检查 firmware 指向的是不是 `flasher_args.json` | <https://docs.wokwi.com/vscode/esp-idf>（*Troubleshooting*） |
| ESP32-C3 芯片本身**被支持**（RISC-V、GPIO、UART、Timers、Interrupts 都 ✔） | <https://docs.wokwi.com/guides/esp32>（*Simulation Features*） |

**现在**我们的 `app.espimage.bin` 是合规的应用镜像，所以 Wokwi 的"自带引导 + 默认分区表"
**在原理上**能喂它 —— 但**从没跑过**（本机没有 `WOKWI_CLI_TOKEN`）。
`build.sh` 会把 `app.espimage.bin` 也拷进 `fw/`；`wokwi.toml` 的 `firmware` 仍指向
`fw/app.bin`（**旧行为**：那个会报 `invalid header`）—— 想试的话把它改成
`firmware = "fw/app.espimage.bin"`（这一步**未验证**）。

---

## 4. 仍然缺的东西（按"谁能解锁"分）

| 缺什么 | 影响 | 谁能解锁 |
| --- | --- | --- |
| **官方 bootloader 二进制 + 分区表**（或允许我们链 ESP-IDF 的 bootloader）| 真机上"能启动" | 你的拍板（要不要引入 IDF 的 bootloader 作为**二进制依赖**）+ 一次实测 |
| **ESP32-C3 TRM 的 SYSTEM / RTC_CNTL 章节** | CPU 跑到 160 MHz（`zl_chip_clock_init`）；PWM 的 APB 频率确认 | 你（或厂商文档站）|
| **SuperMini 的官方原理图 / 丝印** | 完整排针表、LED 极性、按键丝印确认 | 你（第三方板，厂商文档未覆盖）|
| `WOKWI_CLI_TOKEN` | 一次 Wokwi 仿真 | 你 |
| **一块板子（你手上的那块）** | 把"烧写偏移、ROM 是否接受、板上是否真启动"三条从未验证变成实测 | 你 |

---

## 5. 已经能准备、并且已经准备好的部分

| 项 | 状态 |
| --- | --- |
| 应用镜像（`app.espimage.bin`，格式合规） | ✔ 已产出并有断言（`crates/zl/tests/esp_image.rs`，3 条；其中一条真跑 `esptool image_info`）|
| 与 `esptool elf2image --use_segments` **逐字节相同** | ✔ 实测（`cargo run -p zl-link --example compare_with_esptool`）|
| 烧写偏移的事实来源 | ✔ 分区表 `0x8000` / app 分区 64 KB 对齐（§1.2）|
| SuperMini 板级包 | ✔ `espressif/esp32c3_supermini`（GPIO8 LED / GPIO9 BOOT / UART0），示例 `examples/blink-supermini`|
| `diagram.json` | ✔ `wokwi-cli lint` 通过（`board-esp32-c3-devkitm-1` 被标为 "undocumented type"，仅提示级）|
