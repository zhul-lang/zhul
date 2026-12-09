---
title: 社区包标准（原文）
description: 包种类、必备文件、清单字段、命名与命名空间政策、版本与校验规则。
---

<!-- 本页由 spec/packages.md 同步复制，请改原文件 -->

本文件是**社区包的唯一权威标准**：一个包要叫什么、放在哪、必须有哪些文件、
清单里写什么、怎么被校验、怎么被他人依赖。工具链的 `zl pkg check` 实现的就是本文规则
（每个规则对应一个错误码，见 §7）。

> 目标：任何人写完一个芯片/板卡/驱动包，**不需要问任何人**就能知道它合不合规，
> 并且 `zl pkg check` 能给出确定答案。

## 1 包的种类（kind）

| kind | 是什么 | 典型内容 | 依赖谁 |
| --- | --- | --- | --- |
| `chip` | **芯片 / SoC**：寄存器映射、中断号、引脚能力、内存与时序事实 | `chip.toml`、`registers.h`、`interrupts.h`、`drivers.h`、`registers.c`、`vendor/*.svd`、`SOURCE` | 不依赖硬件包（可依赖 `lib`） |
| `board` | **板卡**：把芯片引脚命名成人看得懂的名字，并给出板载时钟事实 | `zl.toml`（含 `[clock]`）、`src/lib.zl`（`pub periph` / `pub pin`） | 一个 `chip` 包 |
| `platform` | **平台**：某系列芯片的公共抽象/公共驱动（如 STM32F1 系列） | `src/lib.zl` 或 `src/*.zl` | `lib`，可被 `chip`/`board` 依赖 |
| `driver` | **器件驱动**：某个外设器件的协议侧（命令表、寄存器序列、显存/数据布局） | `src/lib.zl`、`README.md` | `lib`；**只收值、返回数据**（硬件访问受 §1.1 限制） |
| `lib` | **库**：纯算法/协议，不碰硬件 | `src/lib.zl` | 只依赖 `lib` |
| `protocol` | **协议库**：某个**通信协议标准**的编解码与帧状态机（NMEA 0183、LoRa 包格式、MIFARE 帧），不碰硬件、不认器件 | `src/lib.zl`、`README.md` | 只依赖 `lib`；可被 `driver`/`board`/`app` 依赖 |
| `sim` | **仿真设备模型**：宿主/仿真档下替代真实器件的模型 | `src/lib.zl` | （**规范已定，实现未接通**，见 §8） |
| `probe` | **烧写探针**：把产物写进芯片的下载器/调试器（ST-Link、J-Link、自定义） | `probe.toml`、`README.md`（无 `src/`） | **不依赖任何包**（它既不认识芯片也不认识板卡） |
| `target` | **指令集 / 目标**：一个 CPU 核心的编译事实（三元组、`-mcpu`、FPU、浮点 ABI、有无 Thumb-2/硬件除法） | `target.toml`、`README.md`（无 `src/`） | **不依赖任何包** |
| `app` | **应用**：可构建的终端产品（根包）。入口由命令行给出，按约定放 `src/main.zl` | `zl.toml`（+ `src/main.zl` 约定） | 任意 |

一条硬规则：**只能向下依赖**。`board → chip` ✓；`chip → board` ✗（芯片包不许知道板子）；
`driver → board` ✗（驱动只认句柄与引脚能力，板卡负责把句柄接上）。

### 1.1 硬件访问目前能写在哪（重要）

"驱动通过句柄访问硬件"目前**做不到**——这不是标准的选择，而是工具链的现状。
写包之前先看清这张表，否则会写出"校验通过、构建失败"的包：

| 写法 | 现状 | 错误码 |
| --- | --- | --- |
| 根模块里直接 `led.set(true)` | ✅ 可用 | — |
| 根模块里 `fn f(v: bool) { led.set(v) }`（句柄在函数体里被捕获） | ✅ 可用 | — |
| 句柄作函数参数 `fn f(dev: Gpio.Output)` | ✅ 可用（**含跨包**：驱动包可封装硬件） | 句柄不能当普通值用 → `E8002` |
| 依赖模块（板卡包、驱动包）里调用外设方法 | ✅ 可用（句柄经形参传入即可） | — |
| 引用板级包导出的句柄 `board.led1.set(true)` | ⛔ 不支持（需把句柄当**值**传递） | `E8002` |
| 数组作函数参数 `fn f(buf: u8[16])` | ✅ 可用（**只读**；要写用 `inout`，调用点会查别名） | 写只读形参 → `E8002` |

因此当前的**分工**是：

- **芯片包**：C 层驱动（`drivers.h` + `registers.c`）——寄存器与时序事实的来源；
- **驱动包**：**可以封装硬件**（收句柄作形参、在里面操作它），也可以只做协议与数据；
  例子见 `packages/driver/zhul/ssd1306`（协议侧）与句柄参数用例（`crates/zl/tests/handle_param.rs`）；
- **板卡包**：引脚命名 + 时钟事实 + 板载器件清单（`pub periph` / `pub pin`）；
- **应用（根模块）**：声明 `periph` 并把句柄交给包。


这些限制都在[能力矩阵](/reference/capabilities)里有对应的编译断言，不会悄悄变。

## 2 目录与命名

```
<仓库>/<kind>/<namespace>/<name>/
├── zl.toml              清单（所有包必备）
├── chip.toml            仅 chip 包
├── SOURCE               仅 chip 包：来源 / 许可证 / 生成方式
├── README.md            建议
└── src/
    ├── lib.zl           可复用包的 `import` 入口（chip 包可没有）
    └── main.zl          app 的**约定**入口（见下）
```

`app` 的入口由命令行给出（`zl build src/main.zl`），**清单里不写入口**——
所以 `zl pkg check` 不强制 app 有 `src/main.zl`（多个示例共用一个清单是合理写法）。
可复用包（`chip` 除外）必须有 `src/lib.zl`：那是别人 `import` 你的入口。
`chip` 包没有 ZL 侧入口也能成立——它的价值是硬件事实与 C 层驱动（`drivers.h` + `registers.c`）。

- 包名是 `命名空间/名字`。**名字**匹配 `^[a-z][a-z0-9_-]{1,63}$`；
   **命名空间**额外允许 `.`（反向域名写法，如 `dev.example.mysensor`）——`zhul` 是官方保留。
- **例外（仅 `kind = "app"`）**：终端产品不必被别的包依赖，允许**裸名**（`multi-file`）。
   一旦你想让别人依赖它，就得补命名空间——可复用包（`chip`/`board`/`platform`/`driver`/`lib`/`protocol`/`sim`）
   一律必须带命名空间，避免将来注册表里出现全局重名。
- **目录段就是清单的 `kind`**：`packages/protocol/zhul/nmea/` 的 `kind` 必须是 `protocol`
  而不是 `lib`（`tools/check-packages.py` 的 F 层按 §1 的表校验这两者一致；`lib` 与 `protocol`
  的区别是**语义**：前者是通用算法，后者是某个通信协议标准的编解码，见 §1）。
- 目录名必须与**名字**一致（`zhul/bluepill` → `.../zhul/bluepill/`）。
  这条只在**标准布局**下强制（父目录正好是命名空间时）；包放在 monorepo 的任意子目录
  或 CI 临时目录里不会因为路径而失败。
- **命名空间政策**：
  - `zhul/` 保留给官方包，社区**不得**使用；
  - 社区请用你控制的名字：反向域名（`dev.example.mysensor`）或代码托管组织名（`github-acme`）；
  - 包名不得与关键字、内建函数名、标准库类型名冲突（`state`、`clamp`、`Gpio`…）。
- 包内模块用扩展名 `.zl`；导入身份是**包根相对路径**（`"driver/scale.zl"`）。

## 3 清单 `zl.toml`

```toml
[package]
name        = "zhul/bluepill"          # 必填：命名空间/名字
version     = "0.1.0"                     # 必填：语义化版本
kind        = "board"                     # 必填：见 §1
description = "STM32F103C8T6 蓝色药丸开发板"  # 必填：一句话
license     = "MIT OR Apache-2.0"         # 必填：SPDX 表达式
zl          = ">=0.3.0"                   # 必填：所需工具链版本
authors     = ["…"]                       # 建议
keywords    = ["stm32", "bluepill"]       # 建议，≤ 5 个，小写
repository  = "https://…"                 # 建议
target      = "thumbv7m-none-eabi"        # chip 包必填；board 可写（转发给工具链）

[clock]                                   # 仅 board：板载时钟事实
hse_hz      = 8_000_000
sysclk_hz   = 72_000_000

[flash]                                   # 仅 board：板载 Flash **器件**容量
len         = 0x400000                    # 字节（认 0x 前缀）；拿不到就不写
source      = "厂商 wiki《…》二、硬件资源：板载 4MB（入库副本 vendor/…）"

[build]                                   # 可选：本包建议的后端
backend     = "clang"                     # clang | zl

[dependencies]
"st/stm32f103c8t6" = { path = "../../../chip/st/stm32f103c8t6" }
```

**为什么 `kind` 与 `zl` 是必填**：前者决定校验规则（必备文件不同），
后者让"这个包需要哪个工具链"变成机器可判定的——否则用户只会在构建时才撞上。

#### `[flash]`：板载 Flash **器件**容量（只有板级包能写）

**为什么是板级事实**：有些芯片**裸片里没有 Flash**（ESP32-C3 就是：Flash 在模组/板子上，
容量随料号变 —— 合宙 CORE ESP32-C3 的 wiki 写"板载 4MB，支持最高 16MB"）。
芯片包里的 `flash_origin` / `flash_len` 是**地址映射窗口**（ESP32-C3 的 IROM
`0x42000000..0x42800000`），把它当器件容量去放行写入范围就是**编造事实**。
所以"板子焊了多大的 Flash"写在板级包里，`zl probe flash` 的范围检查读它。

| 字段 | 必填 | 含义 |
| --- | --- | --- |
| `len` | 有 `[flash]` 就必填 | 器件容量（字节），十进制或 `0x` 前缀 |
| `source` | 有 `[flash]` 就必填 | 出处（厂商 wiki / 数据手册 + 章节，或入库副本路径） |

规则：①**只有 `kind = "board"` 能写**（写别的种类报 `E9140`）；②`len = 0` 或缺 `source`
报 `E9140`（没出处的容量后面会被当真事实用上）；③**串口引导的范围检查不跳过** ——
探针找不到 `[flash] len` 时报 `E9304`，**不猜容量、不退回芯片包的映射窗口**。


### 依赖

| 形态 | 现状 | 写法 |
| --- | --- | --- |
| 路径依赖 | ✅ 已实现 | `{ path = "…" }` |
| 版本依赖 | ✅ 已实现（索引 v1） | `"命名空间/名字" = { version = "1.2.0" }`，来源由 `--registry` / `ZL_REGISTRY` 指定 |
| git 依赖 | ❌ 未实现 | `{ git = "…", rev = "…" }` |
| `zl.lock` 版本求解 | ❌ 未实现 | — |

依赖图会做**环检测**（报 `E9133`）；传递依赖已实现（板卡依赖芯片，应用只写板卡即可）。

## 3.1 依赖安装：`zl_deps/`、全局目录与 `zl.lock`

分工照搬 npm，但每个文件只有一个职责：

| 文件 / 目录 | 谁写 | 存什么 |
| --- | --- | --- |
| `zl.toml` 的 `[dependencies]` | **人写** | **意图**：要哪个包、什么版本要求、从哪来（路径 / git / 注册表） |
| `zl.lock` | `zl install` 写 | **解析结果**：精确来源（含 commit）、版本、sha256 校验和、依赖图 |
| `zl_deps/<命名空间>/<名字>/` | `zl install` 写 | **物化**的依赖包（项目级） |
| `$ZL_HOME/packages/<命名空间>/<名字>/` | `zl install -g` 写 | **全局**安装的包（`$ZL_HOME` 默认 `~/.zhul`） |

### 解析优先级（`zl build` 找包时）

1. 清单里写了 `path` → 用那个路径（本地开发用，最优先）；
2. 否则 `<项目>/zl_deps/<命名空间>/<名字>/`；
3. 否则 `$ZL_HOME/packages/<命名空间>/<名字>/`（全局安装）；
4. 都没有 → `E2001`，并在提示里直接给出该敲的命令：`zl install <名字>`。

### 来源写法

```toml
[dependencies]
"zhul/bluepill"   = { version = "0.1.0" }                       # 注册表（未实现，见 §8）
"acme/sensor"        = { path = "../acme-sensor" }                 # 路径（本地开发）
"acme/lcd"           = { git = "https://github.com/acme/lcd" }     # git 默认分支
"acme/lcd"           = { git = "…", tag = "v0.2.0" }               # git 标签
"acme/lcd"           = { git = "…", rev = "0f1e2d3" }              # 精确 commit（锁文件里存的就是它）
```

`zl install` 也接受命令行来源，装完会自动写清单与锁文件：

```console
$ zl install --path ../acme-sensor      # 本地路径
$ zl install gh:acme/lcd --tag v0.2.0   # GitHub 简写
$ zl install git+https://host/x.git     # 任意 git
$ zl install                            # 按清单装齐（含传递依赖）
$ zl install -g gh:acme/lcd             # 装到全局目录
$ zl install --frozen                   # CI：只校验，不写任何文件
```

### `zl.lock` 的规则

- **确定性**：包按名字排序、依赖列表排序、固定缩进 —— 同样的输入产出逐字节相同的锁文件（diff 里不会出现噪声）。
- **校验和**：`sha256-…` 是对**包目录内容**（排序后的相对路径 + 内容，排除 `.git` / `target` / `zl_deps`）算出来的；`--frozen` 会重算并比对。
- **`--frozen` 的失败条件**：
  - 清单里有锁文件没记的依赖 → `E9131`（锁文件与清单不一致）；
  - 同一个包被要求两个不兼容版本 → `E9130`（一个包只能有一个版本）；
  - 校验和对不上（有人手改了 `zl_deps/` 里的文件）→ `E9131`。
- 锁文件是**机器生成**的：不要手改（真需要改就改清单再 `zl install`）。格式是 JSON —— 和人类手写的 TOML 清单分工明确。

### 物化方式

`zl install` 把包**复制**进 `zl_deps/`（不做符号链接）：这样校验和有意义、CI 与本地一致、删掉目录就能重来。
需要"改一处立即生效"的本地开发，用清单里的 `path` 依赖，而不是往 `zl_deps/` 里塞链接。

## 4 `chip.toml`（仅芯片包）

```toml
[chip]
name           = "st/stm32f103c8t6"
target         = "thumbv7m-none-eabi"     # 必填：目标三元组
cpu            = "cortex-m3"              # 必填
flash_origin   = 0x08000000               # 必填（flash_origin + flash_len）
flash_len      = 65536
ram_origin     = 0x20000000               # 必填（ram_origin + ram_len）
ram_len        = 20480
has_thumb2     = true
has_hw_divide  = true
has_fpu        = false
has_bitband    = true
cpu_hz         = 72000000                 # 典型主频
max_sysclk_hz  = 72000000                 # 上限：板卡请求超过要报 E9104

[peripheral.GPIOA]                        # 外设基址（由 zl svd 生成）
base = 0x40010800

[pin.pa0]                                 # 引脚能力：编译期做能力检查
port = "A"
bit  = 0
caps = ["Gpio.Input", "Gpio.InputPullUp", "Adc", "Gpio.Exti"]
```

`caps` 的取值来自标准库的外设种类路径（`spec/stdlib.md`）。写错会导致用户绑定被误判。

**至少要有一个 `[pin.*]`**：芯片包的价值之一就是让板卡包在编译期做引脚能力检查，
一个引脚都没有的芯片包校验会失败（`E9145`）。`zl svd` 只生成寄存器/中断数据，
引脚能力必须人工核对手册后补上。

### 4.5 `[chip] image`：芯片额外要产出的**镜像种类**

有些芯片的引导程序**不认平镜像**（`app.bin`，即 `objcopy -O binary` 的语义）。
这时芯片包用一行声明它要什么：

```toml
[chip]
image = "esp-app"      # 多产出 app.espimage.bin（ESP 应用镜像）
```

| 取值 | 多产出的文件 | 格式依据 |
| --- | --- | --- |
| `"esp-app"` | `app.espimage.bin` | espressif/esptool 的 `esptool/bin_image.py`（`ESP32C3FirmwareImage`，与本仓库实测版本 4.7.0 逐字段对照；字段表见 `crates/zl-link/src/image.rs` 的模块注释）|

规则（这三条都是可执行断言，见 `crates/zl/tests/esp_image.rs`）：

1. **显式声明才产出**：没写 `image` 的芯片，产物与以前**逐字节相同**（不许多文件、
   不许改地址）。声明了却不认识的取值 → 构建期 `E8001` 点名（不静默忽略）；
   **声明了 `"esp-app"` 却没有 `[image.esp_app]` 段**（或段里缺字段）同样 `E8001` 点名，
   并把缺的字段列出来 —— 段表打包规则（`chip_id` / 窗口 / 对齐）是**每颗芯片**的事实，
   内核不为它编默认值（见 §4.8）。
2. **失败即报错**：镜像打不出来（段落在同一个 MMU 页、段长不是 4 的倍数、段数超上限、
   `[image.esp_app]` 缺字段）时**报错退出**，不许少一个产物或产出一个引导会拒绝的镜像。
   `[chip] image = "esp-app"` 还会让链接脚本给 `.data` 的装载镜像**单独占一页**
   （格式要求"两个 flash 段不能同页"，页大小 = `[image.esp_app] mmu_page_align`；
   代价是镜像里出现一段最多 64 KB 的零填充）。
3. **只描述格式，不描述烧到哪里**：镜像放 `0x10000` 还是 `0x0`、ROM 会不会直接跳，
   **不在芯片包里写**（那取决于引导链与分区表）。见下。

**镜像 ≠ 能启动**（三件事必须分开写）：

| 层 | 本仓库的状态 |
| --- | --- |
| ①**镜像格式**合规 | ✅ 已实现并有断言：魔数/段表/校验和/SHA-256 由 `esptool image_info` 判 **valid**，且与 `esptool elf2image --use_segments` 的输出**逐字节相同** |
| ②**烧写偏移** | ✅ 应用镜像放 `0x10000` —— 那个偏移**由分区表的 `factory` app 条目决定**（`gen_esp32part.py` 的 `ALIGNMENT[APP_TYPE] = 0x10000`、`partitions_singleapp.csv`），不是猜的：芯片包 `[boot.idf.partition.factory] offset` 与 `[boot.esp-rom] app_offset` 各记一次，构建侧**交叉核对**（不一致就 `E8004`）。**"把裸应用镜像放 0x0 让 ROM 直接跳"是错的**：ROM 在偏移 0 处要的是**二级引导**（见下）|
| ③**板上真的启动** | ✅**host 侧已产出能启动的链**（`zl build --boot-chain`：二级引导 @0 + 分区表 @0x8000 + 应用 @0x10000 → `flash.espimage.bin`），三个组成部分的偏移/长度/字节都有可执行断言，且与官方 `esptool elf2image`/`merge_bin`/`gen_esp32part.py` **逐字节相同**（见下）。**真板"复位后真的跑起来"仍未验证** ✗：本轮 `/dev/tty.usbmodem3101` 不在线（如实记在 `docs/15` §6.8 的 R15 行）|

**修前为什么跑不起来**：`zl build` 只产**应用镜像**，而 ROM 上电去的是 **Flash 偏移 0**
的**二级引导** —— 把应用镜像单独烧到 `0x10000`，板子复位后不会跑我们的代码
（本仓库真板实测：`Illegal instruction` + 寄存器转储 `PC = 0`）。所以"能启动"必须把
**引导 + 分区表 + 应用**按各自的 Flash 偏移拼成**一条待烧镜像**，而且**每一步都要有断言**。

#### 4.5.1 `zl build --boot-chain`：合成一条能启动的镜像

```text
zl build --release --target zhul/rv32imc --cc <clang> --boot-chain \
  [--bootloader <二级引导.elf 或 .bin>] examples/blink-c3/main.zl
```

产出四样：`bootloader.espimage.bin`（引导镜像）、`partition-table.bin`（`0xC00`）、
`app.espimage.bin`（应用镜像，与不带 `--boot-chain` 时**逐字节相同**）、
以及**拿去烧的** `flash.espimage.bin`（从偏移 0 烧）。

**分区表的内容是 IDF 默认单 app 表的三条**（不是只有 app 一跳）：

| # | label | type | subtype | offset | size | 为什么要有 |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | `nvs` | `data` = 1 | `nvs` = 2 | `0x9000` | `0x6000` | `nvs_flash_init()` 找的就是 **data/nvs**；ESP32-C3 的 **PHY 校准数据**也存在 NVS 里（`vendor/idf/sdkconfig` 的 `CONFIG_ESP_PHY_CALIBRATION_AND_DATA_STORAGE=y`）⇒ 缺它每次上电做全量校准 |
| 1 | `phy_init` | `data` = 1 | `phy` = 1 | `0xF000` | `0x1000` | IDF 默认表的一格（`esp_phy` 的 init data 分区；本构建 `CONFIG_ESP_PHY_INIT_DATA_IN_PARTITION` **未设** ⇒ init data 编进固件，这一格今天只为"与官方表一致 + 留给将来"）。标签 `phy_init` 在入库的 `vendor/idf/lib/libesp_phy.a` 里能搜到 |
| 2 | `factory` | `app` = 0 | `factory` = 0 | `0x10000` | 板载 Flash 剩余（4 MB − `0x10000`） | 二级引导去这条找应用 |

三条**首尾相接**：分区表 @`0x8000` 占一个 4 KB 扇区 ⇒ `0x9000 + 0x6000 = 0xF000` ⇒
`0xF000 + 0x1000 = 0x10000` = app 偏移（64 KB 对齐）。**这三条现在写在芯片包里**
（`[boot.idf.partition.*]`，见 §4.8），内核只负责断言"首尾相接、不许重叠/留洞"与
"`type = "app"` 的偏移 = app 偏移"：芯片包把偏移写成别的值时构建**点名拒绝**
（不静默产出一张重叠的表）。子类型号来自入库副本
`vendor/gen_esp32part.py`（`DATA_TYPE: {ota: 0x00, phy: 0x01, nvs: 0x02, …}`）。
**未核实**：`nvs` = 0x6000 / `phy_init` = 0x1000 这两个**尺寸**取自 esp-idf v5.1.4
`components/partition_table/partitions_singleapp.csv` 的默认值，本轮离线（网络不可用）**没能
重新抓取 CSV 原文** —— 仓库内可核的是子类型号、对齐（`[boot.idf] data_align`）与"表占一个
扇区"这两个约束，以及产物与 `gen_esp32part.py` 的**逐字节相同**。

**启动链的事实（逐条有出处；不许猜）**：

| 事实 | 值 | 出处（本仓库实测的版本/ref） |
| --- | --- | --- |
| ROM 从 Flash **偏移 0** 取二级引导，加载到 **IRAM & DRAM**，然后跳**镜像头里的入口** | `0x0` | ESP-IDF v5.1.4 `api-guides/startup.html`（ESP32-C3）原文三句：`First stage bootloader in ROM loads second-stage bootloader image to RAM (IRAM & DRAM) from flash offset 0x0.` / `Second stage bootloader binary image is loaded from the start of flash at offset 0x0.` / `… jumps to the second stage bootloader entry point found in the binary image header.`（同页还有 `configure SPI flash based on EFUSE values` 与"段怎么处理"的原文）|
| 分区表（二级引导读它找 app 分区）默认在 `0x8000` | `0x8000` | esp-idf `components/partition_table/Kconfig.projbuild` 的 `config PARTITION_TABLE_OFFSET`（`default 0x8000`，help 原文 `by default 0x8000`）；`api-guides/bootloader.html` §Bootloader Size |
| **二级引导必须短于分区表偏移**（缺省 `0x8000`） | `< 0x8000` | 同上 `bootloader.html` §Bootloader Size 原文：`When using the default CONFIG_PARTITION_TABLE_OFFSET value 0x8000, the size limit is 0x8000 bytes.`（超了会盖掉分区表 ⇒ `invalid partition table` / `invalid bootloader checksum`）|
| 分区表条目 **32 字节** `&lt;2sBBLL16sL&gt;`、魔数 `0x50AA`、`factory` app 子类型 `0` | — | `components/partition_table/gen_esp32part.py` 的 `STRUCT_FORMAT = b'&lt;2sBBLL16sL'`、`MAGIC_BYTES = b'\xAA\x50'`；结构体与 `ESP_PARTITION_MAGIC 0x50AA` 见 `bootloader_support/include/esp_flash_partitions.h` |
| 分区表的完整性校验是 **MD5 不是 CRC32**：`EB EB` + 14×`FF` + 16 字节 MD5（覆盖它之前的全部表数据），表最大 `0xC00`，之后补 `0xFF` | MD5 | `gen_esp32part.py` 的 `MD5_PARTITION_BEGIN` / `MAX_PARTITION_LENGTH` / `to_binary()`；校验方 `bootloader_support/src/flash_partitions.c` 的 `esp_partition_table_verify()`（`ESP_PARTITION_MD5_OFFSET 16`、结束标记 = `0xFFFF` + type `0xFF` + subtype `0xFF`）|
| app 分区偏移 `0x10000`、**64 KB 对齐** | `0x10000` | `components/partition_table/partitions_singleapp.csv`（`factory, app, factory, 0x10000, 1M`）与 `gen_esp32part.py` 的 `ALIGNMENT = {APP_TYPE: 0x10000, …}` |
| 二级引导的段**全在 SRAM**（IRAM/DRAM），可用上界 `0x3fcdc710`；IRAM 与 DRAM 相差 `0x700000` | — | esp-idf 的 C3 二级引导链接脚本 `components/bootloader/subproject/main/ld/esp32c3/bootloader.ld`（`iram_dram_offset = 0x700000`、`bootloader_usable_dram_end = 0x3fcdc710`、三段 0x2000+0x7000+0x5000）|
| 应用镜像**不需要** `esp_app_desc_t` | — | `bootloader_support/src/bootloader_utility.c` 里 `bootloader_common_get_partition_description()` 只被 `check_anti_rollback()` / `update_anti_rollback()` 调用，而那两个函数体整体包在 `#ifdef CONFIG_BOOTLOADER_APP_ANTI_ROLLBACK` 里（缺省关闭）⇒ 缺 `esp_app_desc_t` 不影响启动（只影响防回滚与 `esp_app_get_description()`）|

**二级引导从哪来（外部产物，本仓库不收录二进制）**：芯片包 `[boot.idf]` 用
`bootloader_file` / `bootloader_url` / `bootloader_ref` / `bootloader_sha256` /
`bootloader_license` 记**来路**，产物本身要你自己放一份（`--bootloader <路径>` >
环境变量 `ZL_ESP_BOOTLOADER` > `<工程>/.zl/boot/<bootloader_file>`）；
**缓存目录那一份必须命中 pin 的 SHA-256**。ESP32-C3 上能拿到的两份：

| 路子 | 是什么 | 许可证 |
| --- | --- | --- |
| ① 官方预编译 | `espressif/esp32-arduino-libs` 的 `esp32c3/bin/bootloader_dio_40m.elf`（URL/ref/SHA-256 见芯片包）| **未提供：那个仓库没有 LICENSE 文件**（GitHub API `license = null`）⇒ 本仓库**不收录**这份二进制，只记来路 + 核 SHA-256 |
| ② 自己构建 | 用 ESP-IDF 构建任意 C3 工程，取 `build/bootloader/bootloader.bin` | Apache-2.0（esp-idf 的许可证，最干净）|

**拿不到 / 不合格 ⇒ 点名 `E8004`**（报错里带 URL、期望的 SHA-256、放哪、许可证），
**绝不静默退回一个"能烧但跑不起来"的裸应用镜像**。`E8004` 覆盖的拒绝理由：
芯片包没写引导链事实、产物拿不到、缓存里的 SHA-256 不符、不是给这颗芯片的 `chip_id`、
段没落在 SRAM、入口不在 IRAM、比分区表偏移还长、`.bin` 的校验和/摘要对不上、
以及**缓存目录里（pin 过的）那一份**声明的 Flash 容量与板级包 `[flash] len` 不一致
（用 `--bootloader` 显式指定的那份只打印警告，因为容量由使用者负责）。

**烧写侧同样不许静默**：`zl probe flash app.espimage.bin`（裸应用镜像）对有引导链的芯片
会被 **`E9303` 点名拒绝**（`detail.want = "boot-chain"`），并在 note 里写清"ROM 去的是
偏移 0"与修法；合并镜像则按 **偏移 0** 烧（`result.imageShape = "boot-chain"`）。
分区表存在但 MD5 不符也拒 —— 引导的 `esp_partition_table_verify()` 会拒它，那也是"能烧但跑不了"。

**对拍（全部逐字节，不是"看着对"；可执行断言见下表）**：

| 我们的产物 | 官方实现 | 结果 |
| --- | --- | --- |
| `bootloader.espimage.bin` | `esptool elf2image`（**节口径**；IDF 自己也是这个口径：`esptool_py/project_include.cmake:32-36` 只传 `--flash_mode/--flash_freq/--flash_size`，没有 `--use_segments`）| **逐字节相同**（17824 B，SHA-256 `d9498406…`）|
| `partition-table.bin` | `gen_esp32part.py`（入库副本 `packages/chip/espressif/esp32c3/vendor/`，Apache-2.0）| **逐字节相同**（3072 B）|
| `flash.espimage.bin` | `esptool merge_bin`（`0x0` + `0x8000` + `0x10000`，空隙按它的口径补 `0xFF`）| **逐字节相同**（196656 B）|
| 每一部分 | `esptool image_info`（`Checksum: … (valid)` / `Validation Hash: … (valid)`）| 见 `docs/15` §6.8 的原始输出 |

| 可执行断言 | 在哪 |
| --- | --- |
| 分区表逐字节（含 `nvs` / `phy_init` / `factory` 三条的 type·subtype·offset·size·首尾相接）/ MD5 / 结束标记 / 合并偏移与长度 / 形状判定 / 引导镜像校验（SRAM·IRAM·校验和·SHA-256·长度上限）| `crates/zl-link/src/boot_chain.rs` 的单测（**8 条**）|
| 真链路的偏移/长度/逐字节（分区表三条逐字节）+ 与 `gen_esp32part.py` 对拍 + `E8004` 四条拒绝理由 | `crates/zl/tests/esp_boot_chain.rs`（**4 条**）|
| 烧写侧：裸应用镜像点名拒绝、分区表坏掉拒绝、合并镜像按 0 烧 | `crates/zl/tests/esp32c3_serial.rs`（**16 条**，含新增 2 条）|

### 4.6 `[boot.uart]`：系统存储器（ROM）串口引导条件（**每型号**硬件事实）

走芯片自带的 ROM 串口引导烧写时（探针包 `backend = "serial-bootloader"`，协议 ST **AN3155**），
"哪条 USART、哪两个引脚、BOOT 怎么拉、帧格式、PID 是多少"**每个型号都不一样** ——
这些是**芯片事实**，来源 ST **AN2606**，所以写在芯片包 `chip.toml` 里：

```toml
[boot.uart]
peripheral = "USART1"           # AN2606 §21 Table 45（p.116）
rx_pin     = "PA10"             # 设备侧 RX（主机 TX 接它）
tx_pin     = "PA9"              # 设备侧 TX（主机 RX 接它）
activation = "BOOT0=1, BOOT1=0" # AN2606 Table 2 Pattern 1（p.34）
frame      = "8E1"              # 8 位、偶校验、1 停止位
id         = 0x410              # `Get ID` 期望的 PID（AN2606 Table 226 p.518）；不写就不校验
bl_version = "V2.2"             # 引导程序版本（参考信息）
baud_min   = 1200               # AN3155 §2.1（p.6）
baud_max   = 115200             # AN3155 §2.2（p.6）
source     = "ST AN2606 … 章节与页码"
```

规则（都有可执行断言）：

1. **`source` 必写**，且要细到页码/表号 —— 没有来源的引脚与波特率就是猜的。
2. **可选段**，与 `[pin.*]` / `[clock]` 同一规矩：`zl svd` 重新生成 `chip.toml` 时**原样保留**。
3. **缺字段不补默认值**：解析器（`zl_pkg::ChipBoot`）把没写的字段留空，由后端决定"够不够用"；
   串口引导拿不到就**点名** `E9320`（`detail.missing = "boot.uart"`），**绝不套用别的型号**。
4. 机器可读 schema：[`json-schema/chip-toml.schema.json`](json-schema/chip-toml.schema.json) 的 `boot`。
5. 用法与协议细节见 [`probes.md`](/packages/probes) §6.4（帧表、逐帧页码、`--port` / `--baud`）。

### 4.7 `[boot.esp-rom]`：ESP ROM 下载协议的**每型号**事实

走 ESP32-C3 芯片自带 ROM 的下载协议烧写时（探针包 `backend = "serial-bootloader"` +
`protocol = "esp-rom"`，[`probes.md`](/packages/probes) §6.8），下面这些**每个型号都不一样** ——
它们是**芯片事实**，来源 `espressif/esptool` 的 `targets/esp32c3.py` 与 `loader.py`，
所以写在芯片包 `chip.toml` 里：

```toml
[boot.esp-rom]
app_offset      = 0x10000                                   # 应用镜像的烧写偏移（esp-idf 默认分区表）
magic_reg       = 0x40001000                                # loader.py:275（芯片识别魔数寄存器）
magic           = [0x6921506F, 0x1B31506F, 0x4881606F, 0x4361606F]  # targets/esp32c3.py
chip_id         = 5                                         # targets/esp32c3.py 的 IMAGE_CHIP_ID
usb_serial_jtag = true                                      # 走内置 USB Serial/JTAG
activation      = "DTR/RTS 序列（reset.py:110-131）；手动兜底 = 按住 BOOT → 点一下 RST → 松开 BOOT"
source          = "espressif/esptool v4.8.1（commit 8567885f…）：targets/esp32c3.py + loader.py:275/993-1004 + reset.py:110-131；入库副本 …"
```

**这一段只说「怎么把镜像灌进芯片」**。`bootloader_*` 那几行（二级引导偏移 / 分区表偏移 /
外部引导产物的来路）说的是「**Flash 上怎么摆才能启动**」，已经搬到 `[boot.idf]`（见 §4.8）——
两件事的读者不同（前者 `zl probe flash`、后者 `zl build --boot-chain`）。

规则（都有可执行断言）：

1. **`source` 必写**，且要细到"文件 + 行号"（或入库副本路径）—— 没有来源的偏移与魔数就是猜的。
2. **可选段**，与 `[boot.uart]` / `[pin.*]` / `[clock]` 同一规矩：`zl svd` 重新生成
   `chip.toml` 时**原样保留**。
3. **缺字段不补默认值**：解析器（`zl_pkg::ChipBootEsp`）把没写的字段留空/0；后端发现
   `is_complete()` 为假就**点名** `E9320`（`detail.missing = "boot.esp-rom"`），
   **绝不套用别的型号**的偏移或魔数。
4. 芯片报的魔数 / `chip_id` 与这里声明的不一致 ⇒ 点名 `E9322` + `detail.reason = "chip-id"`，
   **不继续烧**。
5. **Flash 器件容量不在这里**（那是板级事实，见 §3 的 `[flash]`）：芯片包的
   `flash_origin` / `flash_len` 是**地址映射窗口**。
6. **`app_offset` 与分区表里那条 app 条目的偏移必须是同一个数**：两处都写
   （`[boot.esp-rom] app_offset` 给烧写用、`[boot.idf.partition.factory] offset` 给建链用），
   构建侧**交叉核对**，不一致就 `E8004` 点名（烧写偏移与分区表对不上正是"能烧但跑不了"）。

### 4.8 `[image.esp_app]` / `[entry]` / `[boot.idf]` / `[boot.rp]`：**数值进包，算法留核**

**为什么有这一节**（用户批评，2026-10-19）：「为什么zhul的代码里面有 esp 相关的说明，
内核又不是给 esp 做的……该使用配置文件就使用配置文件」。分层判据见 `docs/14` 的
「架构决策：内核 = 厂商无关的机制，包 = 厂商差异」：

- **内核**（`crates/**`）只认**数值**与**算法**，不认识芯片名；
- **数值**（`chip_id` / 窗口 / 对齐 / 偏移 / 分区条目 / `IMAGE_DEF` 字节）全部写在芯片包里；
- 不认识的值一律 `E8001` / `E8004` **点名**，绝不回退成默认值。

```toml
# 应用镜像的段表打包规则（`zl build` 产 `app.espimage.bin` 时读它）
[image.esp_app]
artifact        = "app.espimage.bin"
chip_id         = 5           # 扩展头的 IMAGE_CHIP_ID（esptool targets/*.py）
flash_mode      = 0           # 公共头的 flash_mode（应用镜像的头不被 ROM 使用）
flash_size_freq = 0           # flash_size|flash_freq 一个字节（同上）
append_digest   = true        # 末尾附 SHA-256（esptool append_digest）
mmu_page_align  = 0x10000     # flash 段的 MMU 页对齐（esptool IROM_ALIGN）
irom_origin     = 0x42000000  # IROM 映射窗口
irom_len        = 0x800000
drom_origin     = 0x3C000000  # DROM 映射窗口
drom_len        = 0x800000
source          = "espressif/esptool 4.7.0：bin_image.py:722/725 + targets/*.py"

# 入口契约：有外部二级引导时入口落在 SRAM/IRAM（不在 Flash）
[entry]
boot_symbol = "call_start_cpu0"   # IDF 的 ENTRY(...)（带 IRAM_ATTR）
iram_origin = 0x40380000          # DRAM 0x3FC80000 + 0x700000
iram_len    = 0x60000
source      = "esp-idf v5.1.4：esp_system/port/cpu_start.c:298 + bootloader.ld:19"

# 引导链装配（`zl build --boot-chain`）
[boot.idf]
bootloader_offset          = 0x0      # ROM 从哪个 Flash 偏移取二级引导
partition_table_offset     = 0x8000   # 分区表偏移（也是二级引导的大小上限）
partition_table_flash_size = 0x1000   # 分区表占的 Flash 空间（一个扇区）
app_align                  = 0x10000  # gen_esp32part.py 的 ALIGNMENT[APP_TYPE]
data_align                 = 0x1000   # ALIGNMENT[DATA_TYPE]
bootloader_file            = "bootloader_dio_40m.elf"   # 外部引导产物的来路（+ url/ref/sha256/license）
bootloader_flash_mode      = 2        # 打引导 ELF 时写的 SPI 字节
bootloader_flash_size_freq = 0x20
source                     = "ESP-IDF v5.1.4：startup.html + Kconfig.projbuild + gen_esp32part.py"

[boot.idf.partition.nvs]        # 键是标签；按 offset 升序、必须首尾相接
type    = "data"
subtype = 0x02
offset  = 0x9000
size    = 0x6000

[boot.idf.partition.factory]
type    = "app"
subtype = 0x00
offset  = 0x10000
# 省略 size = 吃剩余全部（板载 Flash 容量 − offset）。**恰好一条**这样写、且必须是 app 分区。

# RP 系列引导 ROM 的数值契约（RP2040 例；RP2350 是 boot2_len = 0 + image_def 字节 + checksum = "none"）
[boot.rp]
boot2_offset     = 0x0
boot2_len        = 0x100          # 引导 ROM 只读偏移 0 的这 256 字节
vector_offset    = 0x100          # 引导 ROM 把 VTOR 指到这里
checksum         = "rp2040-pad-checksum"   # 算法名：不认识的值在包解析时报错
image_def_window = 0x0            # RP2350 才用（前 4 KiB 内要有 IMAGE_DEF）
source           = "pico-sdk @079c6f39：boot_stage2/boot2_w25q080.S + pad_checksum"
```

规则：

1. **段可选、字段不补**：没写段 = 这颗芯片不产这种镜像 / 不建引导链；写了段却缺字段
   ⇒ `E8001`（镜像）或 `E8004`（引导链）点名，并把缺的字段列出来。
2. **两处交叉核对**：`[boot.esp-rom] app_offset` 与 app 条目的 `offset` 必须一致；
   `[entry] iram_origin` 必须与 `[chip] ram_origin` 是同一块 SRAM 的两个别名
   （由 `zl build` 的入口校验兜住）。
3. **校验算法是名字**：`[boot.rp] checksum` 只认 `none` / `rp2040-pad-checksum`
   （后者会由构建期按算法**复核 blob 末 4 字节**；算法实现在 `zl_rt::bootrom_checksum`）。
4. **`zl svd` 重新生成 `chip.toml` 时原样保留**这四段（它们不是 SVD 数据）。
5. 机器可读 schema：[`json-schema/chip-toml.schema.json`](json-schema/chip-toml.schema.json)
   的 `image.esp_app` / `entry` / `boot.idf` / `boot.rp`。
6. **`[boot.idf]` 可以只写分区表那一半**（2026-10-21 补，`espressif/esp32c6` 就是这么写的）：
   `partition_table_offset` / `partition_table_flash_size` / `app_align` / `data_align` +
   `[boot.idf.partition.*]` 足以让 **`zl flash --partition-table`** 把表写到 Flash
   （`probes.md` §6.8）；`bootloader_offset` / `bootloader_*` 只在「要拼一条能启动的合并镜像」
   （`zl build --boot-chain`）时才需要 —— 缺它们时那条命令**照旧点名 `E8004`**，
   而 `zl flash` 的裸应用镜像路径行为不变（形状判定要 `bootloader_offset` 在场才生效）。
   典型场景：板上已经有出厂二级引导、我们只想扩容 app 分区（C6 的 `factory` 1 MiB →
   `0x1D0000`，再加 `zb_fct` 0x1E0000/0x10000 与 `zb_storage` 0x1F0000/0x10000 两条 ——
   Zigbee 的 ZBOSS 两个都要，见该芯片包 `chip.toml` 的注释与 `SOURCE` §6.1），上限由出厂
   引导自报的 2 MB 决定）。
7. **`size` 可以显式写**（不省略）：C6 的 `factory` 就是 `size = 0x1D0000`。省略 `size`
   （= 吃剩余全部）仍然只允许一条、且必须是 app 分区 —— 两种写法都进 `gen_esp32part.py`
   的同一份字节格式。

## 4.1 `probe.toml`（仅探针包）：把产物写进芯片

**为什么烧写是包，而不是内建功能**：烧写要碰 USB 与厂商协议，而"主流接口"是一个**开放集合**
（ST-Link、J-Link、DAPLink、CMSIS-DAP、自制串口 bootloader……）。把它做成包，扩展成本就是
"写一个包"；把它做进编译器，就得每来一种探针改一次编译器。

**分工**：探针包只描述"怎么调用一个烧写工具"；它**不认识**芯片与板卡。谁写哪一段：

| 事实 | 谁提供 |
| --- | --- |
| 产物路径、格式（`bin`/`elf`/`hex`）、写入地址、Flash 范围 | 芯片包 + 构建产物 |
| 默认用哪个探针 | **应用清单** `[flash] probe = "zhul/stlink"`；命令行 `--probe` 覆盖 |
| 怎么把字节写进去（命令模板、版本检查） | **探针包**（本节的 `probe.toml`） |

> 为什么默认探针由**应用**声明、而不是板级包：同一块板既能用 ST-Link 也能用 J-Link，
> 这是**使用者手上有什么工具**的选择，不是板子的事实。板级包只描述硬件，不描述工装。

### 字段

| 字段 | 必填 | 含义 |
| --- | --- | --- |
| `name` | 是 | 包名（`命名空间/名字`） |
| `backend` | 否 | 实现后端（见下）：`external-tool`（缺省）/ `probe-rs` / `serial-bootloader` / `uf2`。未知取值报 `E9307`（**不静默当缺省**）|
| `protocol` | 否 | **线上协议**：`an3155`（ST 系统存储器引导，**缺省**，向后兼容）/ `esp-rom`（ESP32-C3 的 ROM 下载协议，`probes.md` §6.8）。**只对 `backend = "serial-bootloader"` 有意义**：别的后端写了它报 `E9307`（那是空的声明）；取值不认识也报 `E9307`。**为什么要有这一层**：同一个后端取值下有两套完全不同的帧（AN3155 是"命令码＋反码 / 8E1"，ESP 是"SLIP / 8N1"）——不显式声明就得让 `zl` 猜协议，而猜协议是明令禁止的 |
| `tool` | `external-tool` 必填 | 默认工具的可执行名（如 `st-flash`、`JLinkExe`、`pyocd`）。各能力可用 `tool` 覆盖；原生后端不写 |
| `artifact` | 是 | 默认吃什么产物：`bin` / `elf` / `hex` / `uf2`。与构建产物不符报 `E9303`（`uf2` 只对 `backend = "uf2"` 有意义 —— 那是"拖进 BOOTSEL 盘的那份文件"，别的后端收到 `.uf2` 会**点名**拒收） |
| `command` | `external-tool` 必填 | **`flash` 能力的简写**（等价于 `[probe.capability.flash]` 的 `command`）。原生后端的命令面由 `zl` 实现：包里若仍写了它，**不会被执行**（`probe list`/`info` 给 `ignoredTemplate = true` 并在动作前提示，不静默），见 [`probes.md`](/packages/probes) §6.1 |
| `capabilities` | 否（原生后端用）| 支持的能力名数组，是 `[probe.capability.<名字>]` 段的简写（两者等价）。名字必须在 `spec/probes.md` §2 的表里，否则报 `E9307` |
| `tool`（原生后端的）| 否 | 原生后端不读它（动作由 `zl` 实现）；写了只是文档，`probe info` 里照原样给出 |
| `families` | 否（原生后端用）| 覆盖的探针族（`stlink` / `jlink` / `cmsisdap` / `blackmagic`），`zl probe list` 据此说明覆盖范围、`present` 据此判定 |
| `gdb` | 否 | **GDB 客户端**命令（`debug` 能力用，缺省 `arm-none-eabi-gdb`）：`zl probe debug` 真的拉起它去连后端起的 server 并读符号；它不在 `PATH` 里报 `E9301`。见 [`probes.md`](/packages/probes) §6.6 |
| `gdb_port` | 否 | GDB server 的**监听端口**（`debug` 能力用，1..65535）。缺省按工具名的具名规则取（`st-util` 4242 / `JLinkGDBServer` 2331 / `pyocd`·`openocd` 3333），报告里用 `result.gdbPortSource` 写清来源 |
| `script` | 否 | 默认命令文件内容（`{script}` 指向它写出的临时文件） |
| `version_args` | 否 | 取版本的参数（如 `["--version"]`） |
| `version_expect` | 否 | 版本输出里必须命中的**候选**；不满足报 `E9301`（见下） |
| `version_expect_any` | 否 | 版本判据的**多候选**（任意一条命中即通过） |
| `interface` | 否 | `swd` / `jtag`，信息性 |
| `notes` | 否 | 给人看的提示（例如"需要 udev 规则"） |

#### 版本判据：宁可宽松，也不许挡住用户

`version_args` 声明了就取一次版本（`tool version_args`），判据如下（实现只有一处：
`zl_pkg::probe::version_ok`）：

| 声明 | 通过的条件 |
| --- | --- |
| `version_expect` / `version_expect_any` 有候选 | 输出命中**任意一条**候选即通过；候选里 `*` 是通配（`v*` 命中 `v1.9.0`、`v2.0.1`……），不含 `*` 按子串比 |
| 一条候选都没有 | 只要工具**真的应答了**（输出非空）即通过 |

为什么要有"通配/多候选/可留空"三档：真实工具常常只打印版本号、连自己的名字都不打 ——
实测 `st-flash --version` 就是一行 `v1.9.0`。官方 ST-Link 包原先写死
`version_expect = "st-flash"`（工具的名字），于是**每一次烧写**都停在 `E9301`，
提示还是"版本不符或工具不对"，而工具明明是对的：**判据比事实更严就会挡住用户**。
不命中时报的 `E9301` 会把工具的实际输出原样打出来，改判据是一行的事。

### 能力（`[probe.capability.<名字>]`）：探针不止会烧写

主流探针还能复位、读寄存器、读写内存、下断点、起 GDB server（`debug`）。这些按**能力**声明，
每个能力一套模板；**完整的能力表与命令面在 [`probes.md`](/packages/probes) §2**（这里是包层的字段说明）：

| 能力 | 是什么 | 必须 |
| --- | --- | --- |
| `flash` | 把产物写进芯片 | **是**（探针的最低要求） |
| `verify` | 读回逐字节比对（不写） | 否 |
| `reset` / `halt` / `run` / `step` | 复位并运行 / 停住 / 放开 / 单步 | 否 |
| `regs` | 读内核寄存器 | 否 |
| `read` / `write` | 读 / 写内存 | 否 |
| `erase` | 擦除 | 否 |
| `bp` | 硬件断点（`bp add\|del\|list`）| 否 |
| `debug` | 起 GDB server（命令本身长驻） | 否 |

能力表的字段与顶层同名（`tool` / `command` / `script` / `artifact` / `notes`），缺省时继承顶层。
命令行：`zl flash` 走 `flash`；其余用 `zl probe <能力>`（两者**共用同一条实现**，
命令拼装、工具检查、dry-run 行为完全一致）。探针没有该能力时报 `E9308` 并**列出它有什么**。

### 占位符（**加载时校验**，未知占位符报 `E9302`）

| 占位符 | 值 |
| --- | --- |
| `{artifact}` | 产物**绝对路径** |
| `{addr}` | 写入地址（`0x` 前缀的十六进制，来自芯片包 `flash_origin`，可用 `--addr` 覆盖） |
| `{chip}` | 芯片型号（芯片包 `[chip] name`） |
| `{port}` | `--port` 传入的值；模板用到但没传 → `E9302`（**不静默传空**） |
| `{script}` | 临时命令文件路径（仅当声明了 `script` 时可用） |
| `{gdb_port}` | GDB server 的监听端口（`debug` 能力用；取值来自 `gdb_port` 或 `--gdb-port`，缺省按工具名的具名规则取） |

### 校验（都在**动手之前**做完）

1. 模板里的占位符全部认识，且用到的参数都齐（`E9302`）；
2. `tool` 在 `PATH` 里，且版本满足（`E9301`）；
3. 产物存在、格式与 `artifact` 一致（`E9303`）；
4. 产物落在芯片 Flash 范围内（`flash_origin` / `flash_len`，`E9304`）—— **不许把固件写到 RAM 或越界**。

以上任何一条不满足都**不执行**外部命令。`--dry-run` 只打印将要执行的命令（含临时脚本内容）而不执行。

### 例：`zhul/stlink`（官方包，用 `st-flash`）

```toml
[probe]
name        = "zhul/stlink"
tool        = "st-flash"
artifact    = "bin"
interface   = "swd"
command     = ["st-flash", "--reset", "write", "{artifact}", "{addr}"]
# `st-flash --version` 只打印版本号（不打印工具名）⇒ 判据写成形状：`v*`
version_args       = ["--version"]
version_expect_any = ["v*", "stlink", "st-flash", "ST-LINK"]
notes       = "需要 stlink 工具（brew install stlink / apt install stlink-tools）"
```

### 例：`zhul/jlink`（官方包，用 `JLinkExe` + 命令文件）

```toml
[probe]
name      = "zhul/jlink"
tool      = "JLinkExe"
artifact  = "bin"
interface = "swd"
command   = ["JLinkExe", "-device", "{chip}", "-if", "SWD", "-speed", "4000",
             "-autoconnect", "1", "-CommanderScript", "{script}"]
script    = ["loadbin {artifact}, {addr}", "r", "g", "qc"]
```

**自定义接口**：照抄上面任一形状写一个 `kind = "probe"` 的包即可（例如串口 bootloader、
厂内测试工装、某个只在内部用的调试器）。**原生 USB 协议**（不经厂商工具）已经落地：
`backend = "probe-rs"` 的包由 `zl` 自己用 `probe-rs` 库走 USB，命令面与输出和厂商工具后端
**完全一致**（见 [`probes.md`](/packages/probes) §6.2 与包 `packages/probe/zhul/probe-rs`）；
串口引导（`serial-bootloader`，STM32 AN3155）与 **UF2 拖入**（`uf2`，RP2040 / RP2350）也**都已实现**
（见 [`probes.md`](/packages/probes) §6.4 / §6.5 与包 `zhul/stm32-an3155` / `zhul/uf2`）。

### 主流探针随 `zl` 自带（像 npm 的全局包）

"第一次上板"就要用到烧写，所以主流探针**不该要求用户先写包、再声明依赖**：

| 包 | 后端 / 工具 | 能力 |
| --- | --- | --- |
| `zhul/stlink` | `external-tool` / `st-flash`、`st-util` | flash / reset / debug |
| `zhul/jlink` | `external-tool` / `JLinkExe`、`JLinkGDBServer` | flash / reset / erase / debug |
| `zhul/dap` | `external-tool` / `pyocd` | flash / reset / erase / debug（CMSIS-DAP / DAPLink）|
| `zhul/probe-rs` | **`probe-rs`（自研本机后端）** | flash / verify / reset / halt / run / step / regs / read / write / erase / bp（ST-Link / J-Link / CMSIS-DAP / Black Magic）|
| `zhul/stm32-an3155` | **`serial-bootloader`（自研串口引导）** | flash / verify / reset / erase / read / write（USB-TTL + BOOT0=1，ST AN3155）|
| `zhul/uf2` | **`uf2`（自研拖盘后端）** | flash（把 `.bin`/`.elf` 打成 `.uf2`；RP2040 / RP2350 拖进 BOOTSEL 盘即烧）|

机制（与 `zl-rt` 嵌入运行时源码同一套做法）：

1. 这些包的内容 `include_str!` **编进 `zl` 二进制**，因此"自带"不依赖发行包是否拷了目录；
2. `zl pkg install --builtin` 把它们物化到 `$ZL_HOME/packages/<命名空间>/<名字>/`；
3. `zl flash --probe zhul/dap` **按包名**即可用 —— **不需要在清单里声明依赖**
   （解析顺序：路径 → 项目依赖 → 全局包，见 §3.1）。

**换探针 = 换包**，`zl` 本身不认识任何具体探针；芯片/板卡的事实仍来自芯片包与板级包。

## 4.2 `target.toml`（仅指令集包）：CPU 核心的编译事实

**为什么指令集是包**：主流工业芯片的**核心**就那么几类（Cortex-M0/M0+/M3/M4/M4F、以及将来的
RISC-V 等），而具体型号成百上千。把"核心的编译事实"从编译器里搬出来做成包，
新增一类核心的代价就是**写一个包**；芯片包只声明它用的是哪个核心（`[chip] target` 写三元组）。

### 字段

| 字段 | 必填 | 含义 |
| --- | --- | --- |
| `name` | 是 | 包名（`命名空间/名字`）|
| `triple` | 是 | 目标三元组（如 `thumbv7em-none-eabihf`）|
| `cpu` | 是 | `-mcpu` 取值（如 `cortex-m4`）|
| `float_abi` | 是 | `soft` / `softfp` / `hard` |
| `fpu` | 否 | `-mfpu` 取值（如 `fpv4-sp-d16`）。**有它才允许用浮点**（见下）|
| `thumb2` | 否 | 是否有 Thumb-2（默认 true；M0/M0+ 为 false）|
| `hw_divide` | 否 | 是否有**硬件**除法（**32 位**；默认 true，M0/M0+ 为 false）。注意 `u64`/`i64` 在任何 Cortex-M / RV32 上都没有硬件指令 —— 64 位那条**不看**这个字段（见下）|
| `soft_div` | 否 | 这个核**有没有自带的软除法实现**（默认 true）。`false` 表示这个架构没有可用的软除法 ⇒ 程序里出现 `/`、`%`（64 位，或 32 位而目标又没有硬件除法）就在**编译期**报 `E9313`。内置的 12 个指令集包都是 `true`（写出来只是为了明确）|
| `notes` | 否 | 给人看的说明 |

**这些字段是编译事实，不是注释。** 写错了不会立刻红 —— 它会一路传到芯片包的
`has_*` 与"要不要带软除法"的判定里，到上板才算错。所以每一个内置包都有一条**实测**断言
（`crates/zl/tests/targets.rs` 的 `disassembly_facts_match_every_builtin_target`）：
用包自己的 `cc_flags()` 编一小段"变量除数"的 C，再看汇编 —— `hw_divide = true` 必须出现
`udiv`/`sdiv`，`false` 必须出现 `__aeabi_uidiv*` 库调用；`fpu` 非空必须有 VFP 指令
（`vmul`/`vldr` 这类）、为空则一条都不许有。这条断言当场抓到一个真错：
`zhul/cortex-m23` 曾写 `hw_divide = false`，而 clang 对 `-mcpu=cortex-m23` **真发 `udiv`**
（Armv8-M Baseline 的 DIV 扩展是必备项；Armv6-M 的 M0/M0+ 才是可选的）。

### 浮点规则（重要）

**只有 `fpu` 非空（即硬浮点目标）才允许程序里出现浮点。**
理由：无 FPU 的核心要跑浮点，必须链接一层软浮点运行时（`__aeabi_f*`），
那是"运行时自己写"之外的第三种依赖，且体积与性能代价都不小。与其偷偷链一个、
或让它到链接期报 `undefined symbol: __aeabi_fcmpgt`，不如**在编译前就说清**：

- 目标是硬浮点 → 浮点走 FPU 指令，正常编译；
- 目标没有 FPU → 程序里出现 `f32` 就报错，并写明"该目标无 FPU；换硬浮点目标，或改用整数/定点"。

### 整数除法规则（重要）

`/` 与 `%` 在 C 里就是除法指令。目标**没有硬件除法**（`hw_divide = false`，如 Cortex-M0/M0+、
RV32EC）时，编译器会把它降级成对软除法例程的调用（Arm 是 `__aeabi_uidiv`/`__aeabi_uidivmod`，
RISC-V 是 `__udivsi3`/`__umodsi3`）。真机档是 `-nostdlib`，这些例程**不在**
链接输入里。判定写在一个函数里（`crates/zl-rt/src/lib.rs` 的 `SoftDivPlan::of`，
`RuntimeFiles::of` 是它的薄包装）：

| 目标事实 | 架构有软除法运行时？ | 程序里的 `/`、`%` | 结果 |
| --- | --- | --- | --- |
| `hw_divide = true`（M3/M4/M7/M33/M55、M23、RV32IMC） | 有 | 任意（含没有） | 32 位走除法指令；**软除法实现照样编进构建** —— 64 位 `/`、`%` 只有它提供（`--gc-sections` 决定进不进镜像） |
| `hw_divide = false` | **有**（Arm 与 RISC-V 都有，见下） | 任意（含没有） | 把运行时自带的软除法实现（`zl_rt_softdiv.c`）编进**构建**；进不进**镜像**由链接器的 `--gc-sections` 按引用决定（实测：RV32EC 的 nodiv 程序带与不带，`app.bin` 与符号表逐字节相同）|
| 任意 | **没有**（`soft_div = false`） | 有 **64 位** | **编译期点名** `E9313`：64 位除法没有硬件指令，只有库调用，而库被这个包排除了 |
| `hw_divide = false` | 没有 | 有 **32 位** | **编译期点名** `E9313`（换有硬件除法的目标 / 改用不带 `/`、`%` 的写法 / 给这个架构接上自带软除法）—— 不许把它拖到链接期只报 `undefined symbol` |
| 任意 | 没有 | 没有 | 正常编译；产物里若仍有除法（来自运行时/芯片包的 C），由链接期报错兜底 |

**为什么宽度也进判定**：`u64 / u64` 在**任何** Cortex-M / RV32 上都没有硬件指令
（`UDIV`/`SDIV` 都只做 32 位），clang 一律降级成 `__aeabi_uldivmod`（Arm）/
`__udivdi3`（RISC-V）。所以"目标有硬件除法"**不等于**"64 位除法可用" ——
64 位那条只取决于软除法在不在。cgen 对 64 位生成四个**专用入口**
（`zl_udiv64_chk`/`zl_urem64_chk`/`zl_sdiv64_chk`/`zl_srem64_chk`），
真机档的实现在 `zl_rt_softdiv.c`（`zl_sd_uldivmod`/`zl_sd_ldivmod` 的除零包装），
宿主档用宿主 C 的 64 位运算。**以前这里是静默错的**：cgen 把 64 位操作数截断成
`(u32)` 再调 32 位辅助，`(1<<40)/1000` 算出来是错的却不报任何错。

**为什么"程序里没有 `/`、`%`"也要带软除法**（这条踩过真坑，S19b）：除法还会藏在**运行时与
芯片包的 C** 里，编译期看不见 —— `zl_rt_bare.c` 的节拍重装值（`ZL_CLOCK_SYSCLK_HZ / hz`、
除数是**函数参数**、折不掉）就是一处。曾经按"程序用不用除法"省掉这份文件，于是
Cortex-M0/M0+ 上"程序里一个 `/` 都没有、却报链接期 `undefined symbol: __aeabi_uidiv`"：
**M0/M0+ 产不出任何固件**（M3/M4 有硬件除法，从没暴露）。

**软除法是运行时自己写的**（`crates/zl-rt/runtime/zl_rt_softdiv.c`：移位-减法长除法，
不 include 任何头、不依赖 libgcc / compiler-rt、不出现 `/`、`%` 运算符）。因此它属于
"自带运行时"这一档，而不是第三种依赖 —— 这与浮点那条规则（必须链外来的 `__aeabi_f*`，
所以不做）不同。

同一份源码给**两套符号名**，都定义成 `weak`（用户自己链 compiler-rt 时以强符号为准）：

| 架构 | 符号 | 返回约定 |
| --- | --- | --- |
| RISC-V（及其它 LLVM 默认 libcall 名） | `__udivsi3` / `__umodsi3` / `__divsi3` / `__modsi3` | 普通单寄存器返回 |
| RISC-V（64 位 libcall 名） | `__udivdi3` / `__umoddi3` / `__divdi3` / `__moddi3` | 64 位形参吃满 a0–a3，普通返回 |
| Arm EABI | `__aeabi_uidiv` / `__aeabi_idiv` | 商在 r0 |
| Arm EABI | `__aeabi_uidivmod` / `__aeabi_idivmod` | 商 → r0、余数 → r1（**不是** C 的结构体返回：AAPCS 会改用 r0 传隐藏指针，所以这四个入口用内联汇编包一层）|
| Arm EABI | `__aeabi_uldivmod` / `__aeabi_ldivmod` | 商 → r0:r1、余数 → r2:r3（64 位；`u64` 形参吃满 r0–r3，指针参数在栈上）|

**cgen 直接发的四个 64 位入口**（不是 libcall 名，所以在 `zl_rt.h` 里声明、
在 `zl_rt_softdiv.c`（真机档）/ `zl_rt_host.c`（宿主档）里定义）：

| 入口 | 语义 |
| --- | --- |
| `zl_udiv64_chk` / `zl_urem64_chk` | `u64` 的 `/`、`%`；除零/模零 → `zl_panic`，真机档走 `zl_sd_uldivmod` |
| `zl_sdiv64_chk` / `zl_srem64_chk` | `i64` 的 `/`、`%`；向零截断、余数符号随被除数；`INT64_MIN / -1` 显式回绕（C 里是 UB，实测宿主上直接 `SIGFPE`）；真机档走 `zl_sd_ldivmod` |

编译这份源码时**必须加 `-fno-builtin`**：否则 clang 会把那段长除法识别成除法、再降级成
对 `__udivsi3` 的调用而**自递归**（宿主上它还会撞 libSystem 的同名强符号，把被测对象顶掉）。

**正确性怎么保证**（不止"能链接"）：同一份源码在**宿主上真跑**逐值对账（32 位与 64 位都跑，
64 位那组含 `2^40/1000`、`2^40%7`、`2^40/2^33`、`u64::MAX/1`、`u64::MAX%1000` 这类
**超过 32 位**的取值），Arm 那几个 `__aeabi_*` 与四个 `zl_*64_chk` 的**机器码**
（clang 为 `cortex-m0` 编出来的字节）在仓库自带的 Thumb 解释器（`zl_arm::sim`）里
**真执行**并对已知输入比对商与余数 —— 见 `crates/zl/tests/softdiv_runtime.rs`；
端到端产物断言覆盖 RV32EC、Cortex-M0 与 M0+，另有一条端到端断言证明
"没有软除法的目标"上确实在**编译期**报 `E9313`。

### 内置指令集包（随 `zl` 自带）

| 包 | 三元组 | 核心 | 浮点 | 硬件除法 |
| --- | --- | --- | --- | --- |
| `zhul/cortex-m0` | `thumbv6m-none-eabi` | `cortex-m0` | 无 | 无 |
| `zhul/cortex-m0plus` | `thumbv6m-none-eabi` | `cortex-m0plus` | 无 | 无 |
| `zhul/cortex-m3` | `thumbv7m-none-eabi` | `cortex-m3` | 无 | 有 |
| `zhul/cortex-m4` | `thumbv7em-none-eabi` | `cortex-m4` | 无 | 有 |
| `zhul/cortex-m4f` | `thumbv7em-none-eabihf` | `cortex-m4` | **`fpv4-sp-d16`（硬浮点）** | 有 |
| `zhul/cortex-m7` | `thumbv7em-none-eabihf` | `cortex-m7` | **`fpv5-d16`（双精度 FPU，硬浮点）** | 有 |
| `zhul/cortex-m33` | `thumbv8m.main-none-eabihf` | `cortex-m33` | **`fpv5-sp-d16`（硬浮点）** | 有 |
| `zhul/cortex-m23` | `thumbv8m.base-none-eabi` | `cortex-m23` | 无 | **有**（Armv8-M Baseline 的 DIV 是必备项；实测 clang 直接发 `udiv`）|
| `zhul/cortex-m55` | `thumbv8m.main-none-eabihf` | `cortex-m55` | **`fpv5-d16`（双精度，硬浮点）**；M55 的 Helium/MVE 本包**未启用**（只用标量指令集，不做「看起来支持」的声明）| 有 |
| `zhul/rv32imc` | `riscv32-unknown-none-elf` | `-march=rv32imc -mabi=ilp32` | 无（非 Arm 核：用 `arch`/`mabi`，不用 `cpu`/`fpu`）| 有（M 扩展）|
| `zhul/rv32ec` | `riscv32-unknown-none-elf` | `-march=rv32ec -mabi=ilp32e` | 无；**E** = 只有 16 个通用寄存器、**没有 M 扩展**（WCH CH32V003 的青稞 V2A）| 无 |

**"有硬件除法"只覆盖 32 位**（见上面的整数除法规则）：表里这 12 个包在任何情况下
`u64 / u64` 都走软除法实现，所以它们都带 `soft_div = true`。

**非 Arm 核（RISC-V）的额外要求**：`-march` 要与核**真的支持的扩展**一致 ——
把 CH32V003（RV32**E**C）写成 `rv32imc` 会编出它执行不了的 M 扩展指令，
"能构建、上板即 illegal instruction"比构建失败更难查。同理 `mabi` 要用 `ilp32e`。

**无 FPU 的写法**：不写 `fpu` 项；写 `fpu = "none"`（或 `no` / `-` / `false`）等价于没有 FPU ——
它**不会**被当成一个 FPU 名字（曾有过这个陷阱：`has_fpu()` 返回 true，还把 `-mfpu=none` 传给编译器，
而包作者很自然会写 `none`）。

与探针包同一套机制（`include_str!` 进二进制 + `zl pkg install --builtin` 物化到 `$ZL_HOME`）。
**社区扩展**：写一个 `kind = "target"` 的包描述新核心（例如 RISC-V 的某个扩展），
芯片包把 `[chip] target` 指向它即可。

### 4.3 芯片包提供的运行时挂钩（按芯片，而不是按架构）

真机档的运行时（`zl_rt_bare.c`）**不认识任何具体定时器**：节拍与临界区按**芯片**差异很大
（Cortex-M 用 SysTick；ESP32-C3 用 `SYSTIMER`；CH32V003 用厂商定时器）。所以挂钩由**芯片包**实现，
运行时只调用 —— 与外设实现写在芯片包是同一条设计（§4.1）。

| 挂钩 | 签名（在 `drivers.h` 里声明） | 语义 |
| --- | --- | --- |
| `zl_chip_tick_init` | `void zl_chip_tick_init(uint32_t hz)` | 以 `hz` 启动周期性节拍；中断里必须调用运行时提供的 `zl_tick_isr()`（**一拍的定义在运行时**，芯片包不自己写 `zl_tick_ms++`）|
| `zl_chip_tick_ms` | `uint32_t zl_chip_tick_ms(void)` | 单调毫秒计数（`now()` / `since()` 的底层）|
| `zl_chip_irq_enable` / `zl_chip_irq_disable` | `void …(void)` | 临界区（Cortex-M 是 `cpsie`/`cpsid`；RISC-V 是 `mstatus.MIE`）|
| `zl_chip_irq_route_enable` | `void zl_chip_irq_route_enable(int idx)` | **让第 `idx` 号外设中断在中断控制器侧可达**（运行时的 `zl_rt_register_irq` 登记 ISR 时调用）。Arm 的默认实现写 `NVIC_ISERn`（PM0214 §4.4.5）；非 Arm（PFIC / 中断矩阵）没有通用写法，**芯片包必须自己实现** —— 缺了就是链接期点名缺符号。**为什么单列一条**：向量表里有槽位、处理函数也登记了，但控制器没使能的后果是"中断永远不来"，而编译/链接/门禁全绿 |
| `zl_chip_reset` | `void zl_chip_reset(void)` | 软复位（`panic` 停机后的可选恢复）|
| `zl_chip_clock_init` | `void zl_chip_clock_init(void)` | **非 Arm 目标必需**：板级包声明了 `[clock]` 时，运行时的 `zl_clock_init()` 转发给它（运行时只认识 STM32F1 的 RCC，照搬会把别的芯片的寄存器写坏）。Arm 的默认实现是 `zl_rt_bare.c` 里的 HSE×PLL 序列，可由 `ZL_CHIP_OWNS_CLOCK` 接管 |
| `zl_chip_trap_handler` | `void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc)` | **非 Arm 目标必需**：RISC-V 的 trap/中断分发（各芯片的中断控制器不同：ESP32-C3 是中断矩阵 + SYSTIMER，CH32V003 是 WCH 的 PFIC）。启动文件（`startup_riscv.c`）的通用 trap 入口把 `mcause`/`mepc` 交给它；**异常不能原样 `mret`**，所以未实现的分支必须停机/复位而不是返回 |

**启动文件与链接脚本按架构选**（不是按"是不是真机档"）：
Arm 用 `startup_stm32f103.c` + 内存向量表（`.isr_vector` 首字 = 栈顶；
**所有外设中断槽位共用一个入口**，它读 `ICSR.VECTACTIVE` 再按**芯片中断号**分发 ——
槽位数按芯片包 `interrupts.h` 的 `ZL_IRQ_MAX` 开，所以任何 `interrupt X` 都有槽位）；
RISC-V 用 `startup_riscv.c`（自己设 `sp`、装 `mtvec`）+ 不含向量表的链接脚本。
`zl build` 按指令集包的 `arch` 字段选，`--target` 与芯片包 `[chip] target` 都算数。

**「厂商自己的中断入口机制」可以接管 `mtvec`**：芯片包在 `drivers.h` 里
`#define ZL_CHIP_OWNS_MTVEC 1` 并提供 `extern const uint32_t zl_chip_vector_table[]`
时，`startup_riscv.c` 不再装"通用 trap 入口"，而是按该厂商的启动序列装 ——
WCH 的青稞 V2A（CH32V003）就是这条：`mstatus = 0x1880`（MPP=11|MPIE=1）、
`csrw 0x804, 3`（INTSYSCR：中断嵌套 + 硬件压栈）、`mtvec = 向量表|3`
（表项是入口地址、槽位号 = 中断号，来源见厂商 `startup_ch32v00x.S`）。

**「CLIC 模式」是另一条接管形状**：Nuclei 核（GD32VF103 的 Bumblebee）的 ECLIC
**必须**在 `mtvec.MODE = 3` 下才按 CLIC 交付中断（厂商 `n200_func.c` 的
`eclic_mode_enable()`：`mtvec = (mtvec & 0xFFFFFFC0) | 3`），且入口要 **64 字节对齐**。
芯片包声明 `#define ZL_CHIP_MTVEC_CLIC 1` 时，`startup_riscv.c` 装
`mtvec = zl_trap_entry|3` 并把 `mtvt2` 指向同一个入口（厂商 `start.S` 的形状；`mtvt2`
让**非向量**中断也从这里进 —— 芯片包的 `zl_chip_irq_route_enable` 一律清 `SHV`）。
走这条的芯片包的 trap 分发按 **CLIC 规范**读 `mcause`（bit31 = 1 = 中断、bit[11:0] = 中断号），
**不要**去扫 `CLICINTIP`：边沿触发的中断在取 trap 时挂起位已被硬件清掉，扫描法会漏掉它。

**「冷启动的 PC 不在链接地址」要由芯片包声明**：`#define ZL_CHIP_BOOT_ALIAS 1`。
RISC-V 的启动文件用 `la sp, _estack` 设栈，而 `la` 展开成 `auipc` + `addi`（**PC 相对**）——
如果芯片**直接从 Flash 冷启动**时复位 PC 不是链接地址（GD32VF103 就是：复位 PC 落在
Main Flash 的别名区 `0x00000000`，而镜像链接在 `0x08000000`），`sp` 会整体偏 `0x08000000`，
`zl_start_c` 的第一条 `sw` 就非法访存（症状：引导器 `Go` 进去能跑，按 RESET 一个字节都没有）。
声明这个宏之后，`startup_riscv.c` 在**第一条**指令做一次**绝对**跳转（`lui` + `addi` + `jr`）
落到链接地址，再设栈；`Go` 进来时该跳转恒等，两条入口因此走同一条正确路径。
**只有确有这条硬件事实的芯片才声明** —— 无条件加会改掉其它芯片的产物字节
（`crates/zl/tests/riscv_boot_alias.rs` 把"声明"与"不声明"两侧都钉住）。

**Arm 专属的默认实现不许漏给非 Arm**：`zl_rt_bare.c` 里 SysTick 节拍（`0xE000E010`）、
`cpsid i` 临界区、AIRCR 复位（`0xE000ED0C`）这三处默认实现都带 `#if defined(__arm__)` 门禁。
非 Arm 芯片包不接管就是**构建期点名缺符号**（`E8001`：缺 `zl_chip_tick_init` /
`zl_chip_irq_enable` / `zl_chip_reset`），不会静默产出一份"往 Arm 的地址写、上板不滴答"的固件。

**中断号只有一个来源**：`interrupts.h`（由 `zl svd` 生成）——生成代码的 `ZL_IRQ_*`、
运行时的登记表、向量表/陷阱入口的分发**用的是同一个号**；
`zl build` 解析一次、传给两个后端。

**「节拍要不要板级 `[clock]`」由芯片包声明**：在 `drivers.h` 里 `#define ZL_CHIP_REQUIRES_BOARD_CLOCK 1`
（例：CH32V003 的系统时基以 HCLK 计数）。带这个声明的芯片包，构建期发现工程里没有任何
`[clock]` 就报 `E9104` —— 缺事实要在**构建期点名**，不能拖到运行期停机。

**`zl_chip_clock_init` 的归属**：非 Arm 目标由芯片包实现它（运行时的 `zl_clock_init` 只转发），
**不要**顺手声明 `ZL_CHIP_OWNS_CLOCK`（那个宏是"连 `zl_clock_init` 一起接管"，Arm 芯片包提供
整套时钟树时才用）—— 声明了它，运行时就不再转发，挂钩会因无人引用而被 `--gc-sections` 回收，
构建期那条「时钟真的编进去了吗」的校验会红。

**「最大支持度、配置灵活」的落点**：新增一颗芯片＝实现上面这组挂钩（＋现有的寄存器与引脚声明），
**不必改运行时、不必改编译器**。运行时发现某个挂钩缺失时必须**点名报错**（缺哪个符号、哪个芯片包），
不许静默退化成空实现 —— 那会得到「能编译但不会滴答」的固件，比编译失败更难查。

### 4.4 型号级容量与存储器布局（不许按家族名推断）

**同一家族的不同型号容量可以不同**（`GD32VF103C4T6` 16 KB Flash、`C8T6` 64 KB、`CBT6` 128 KB，
而 SRAM 都是 32 KB；`ESP32-C3` 裸片**没有**内置 Flash，`ESP32-C3FH4` 才有 4 MB）。所以：

| 层 | 记什么 | 谁负责 |
| --- | --- | --- |
| `family` | `GD32VF103` / `ESP32-C3` | 参考信息，**不能**用它推导容量 |
| `exact_part` | 订货型号或丝印：`GD32VF103C8T6`、`CH32V003F4U6`、`ESP32-C3FH4` | **容量事实挂在这一层** |
| `memory_regions` | 每个存储区的 `origin` / `size` / 别名 / 访问属性（Flash、SRAM、ROM）| 芯片包 |
| `board` / `module` overrides | 模组自带外置 Flash、开发板分区表 | 板级包（可覆盖，但**必须显式**）|

**三种容量必须分开**（混用是嵌入式里最常见的静默错误）：①**物理容量**（芯片实际有多少）；
②**地址映射容量**（CPU 能从哪些地址访问到）；③**固件可用容量**（扣掉启动程序、缓存、保留区之后的净空间）。
例如 `ESP32-C3` 的 400 KB 片上 SRAM 是**总规格**：缓存与系统保留区会吃掉一部分，
`ROM` 也必须作为**独立存储区**建模，而不是并进 SRAM。

**型号未确认时不许静默套用家族默认值** —— 要么要求用户选定具体型号，要么把该包明确标成
「估算配置」（`source.verified = false`），构建报告里也要照实说出来。

## 5 `SOURCE`（仅芯片包，必填）

纯文本，至少包含三行信息：

```
芯片：STM32F103C8（CPU CM3，优先级位宽 4）
来源：packages/chip/st/stm32f103c8t6/vendor/STM32F103xx.svd
许可证：ST SLA0044
生成：zl svd（寄存器映射为生成物；引脚能力表与驱动实现为手写）
```

**生成与手写的分工**：`zl svd` 生成**前四行**（芯片 / 来源 / 许可证 / 生成），
之后的正文**原样保留**（与 `chip.toml` 的 `[pin.*]` 同一个规矩）。正文正是写「哪些事实
**没有**来源（未核实）、卡在哪一章手册」的地方 —— 这类内容人写、且要能长期维护，
所以 `zl svd --check` 只校验那四行。

**为什么要强制**：芯片数据有版权与准确性双重风险。没有来源，用户无法核对你写的基址；
没有许可证，下游不敢用。`zl svd --check` 保证"生成物没被手改"，`SOURCE` 保证"人知道它从哪来"。

## 6 版本与兼容

- 版本必须是**语义化版本**（`MAJOR.MINOR.PATCH`，可带 `-pre`/`+build`）。
- 破坏性变更 → 提升 `MAJOR`；新增能力 → 提升 `MINOR`；修错（含寄存器修正）→ `PATCH`。
- **寄存器/引脚能力的修正也算破坏性**：用户代码可能因此编不过。
- `zl` 字段写工具链版本要求（`>=0.3.0`、`^0.3`、`0.3.*`…）。校验器会拿当前工具链版本比对，
  不满足报 `E9147`。

## 7 校验规则与错误码

`zl pkg check <目录>` 逐条检查（`--json` 供 CI 用）：

| 码 | 规则 |
| --- | --- |
| `E9140` | 清单缺必填字段（`name`/`version`/`kind`/`description`/`license`/`zl`） |
| `E9141` | 包名或命名空间不符合命名规则，或目录名与包名不一致 |
| `E9142` | `version` 不是合法语义化版本 |
| `E9143` | `kind` 不是 §1 里的种类 |
| `E9144` | 该 kind 的必备文件缺失（`chip`→`chip.toml`+`SOURCE`；其余可复用包→`src/lib.zl`；`app` 不强制入口文件） |
| `E9145` | `chip.toml` 缺关键字段（`target`/`cpu`/`flash_*`/`ram_*`） |
| `E9146` | 依赖声明非法（既无 `path` 也无 `version`/`git`），或依赖名与目标包清单不一致 |
| `E9147` | `zl` 版本要求与当前工具链不兼容 |
| `E9148` | `SOURCE` 缺少"来源/许可证"信息 |
| `E9149` | 使用了保留命名空间（`zhul/`）或与关键字/内建名冲突的包名 |

## 3.2 索引注册表（v1）

注册表就是一个**索引文件** `index.json`：把「包名 + 版本」映射到「git 地址 + git ref」。

```json
{
  "registryVersion": 1,
  "packages": {
    "acme/mathx": {
      "git": "https://github.com/acme/mathx.git",
      "versions": { "0.1.0": "v0.1.0", "0.2.0": "v0.2.0" }
    }
  }
}
```

来源（`--registry <来源>` 或环境变量 `ZL_REGISTRY`）：

| 来源 | 说明 |
| --- | --- |
| 本地目录 | 目录里放 `index.json`；测试与内网镜像都用它，**完全离线** |
| `file://` | 同上，显式写法 |
| `https://` | 用 `curl` 取索引（与 git 一样属于"本机外部工具"） |

```console
$ zl pkg install acme/mathx --registry ./registry          # 取最高版本
$ zl pkg install acme/mathx --version 0.1.0 --registry ./registry
$ ZL_REGISTRY=./registry zl pkg install acme/mathx          # 环境变量方式
```

规则：

1. **索引只做名字解析** —— 包内容的传输仍然走 git。于是自动获得"按 commit 定位"与
   "内容寻址"，注册表自己不必发明托管与完整性协议。
2. **没写版本要求就取最高版本**（按数字段比较，`0.10.0` > `0.9.0`）；写了的按版本要求筛，
   一个都不满足时**在错误里列出可用版本**。
3. **清单只记版本要求**（`{ version = "0.2.0" }`）；**精确来源与 commit 记在 `zl.lock`** ——
   这正是锁文件存在的理由：换台机器照着锁文件就能取到同一份东西。
4. 没配注册表就报 `E9146`，并明确告诉你用 `--registry` 或 `ZL_REGISTRY` 怎么配。

5. **照锁冷装**：新克隆的机器上 `zl pkg install`（不带参数）会按 `zl.lock` 里的 git 地址与
   **精确 commit** 取回依赖（不用可变的 tag）；而且**重装不会让锁文件漂移** ——
   旧锁里的来源会被沿用，`--frozen` 因此在 CI 里始终可比对。

### 3.3 官方镜像源的服务契约（标准已定，**服务端不在本仓库**）

`zl` **不认识任何具体服务**：它只按 §3.2 的 `index.json` 解析名字与版本。
官方镜像（后续单独开发的"类 npm 网站与服务"）因此只需满足下面这份契约，客户端无须改动。

#### 索引条目里两个**可选**字段（已实现）

```json
{
  "registryVersion": 1,
  "packages": {
    "acme/mathx": {
      "git": "https://github.com/acme/mathx.git",
      "versions": { "0.1.0": "v0.1.0", "0.2.0": "v0.2.0" },
      "commit": { "0.1.0": "3f2a…", "0.2.0": "9c1b…" },
      "yanked": ["0.1.0"]
    }
  }
}
```

| 字段 | 语义 | 客户端行为（**已实现**）|
| --- | --- | --- |
| `commit` | 版本 → **精确 commit**（可选）| 有它就直接按 commit 取，**忽略 tag** —— tag 可以被移动，commit 不会 |
| `yanked` | **已下架**的版本列表（可选）| 取最高/范围要求时**跳过**；只有**精确指定**该版本时才给（npm 语义：下架 = 不再推荐，**不是删除**）。已经写进 `zl.lock` 的机器照旧冷装 —— 锁文件根本不查注册表 |

#### 服务端必须做到（发布流程的依据）

1. **不可变**：一个 `(包名, 版本)` 发布后，其 `git` / `commit` 不得改变。撤回只能走 `yanked`（保留条目）。
2. **发布前必须跑等价于 `zl pkg check` 的校验**（`spec/packages.md` §2 的结构与命名规则、
   `zl.toml` 必填字段、保留命名空间 `zhul/` 只给官方）。校验器已经存在，服务端复用同一套规则，
   避免"网站说合规、本地构建却不认"。
3. **只做名字解析，不托管内容**：内容仍走 git（§3.2 的规则 1）。于是自动获得按 commit 定位与内容寻址，
   服务端不必发明托管与完整性协议。**必须为每个版本提供 `commit`** —— 这是把"tag 可被移动"这件事关掉的手段。
4. **缓存协商**：索引响应带 `ETag`，支持 `If-None-Match`（客户端后续可加本地索引缓存；**当前客户端不缓存**，如实登记）。
5. **公开只读**：读索引不需要鉴权；写入（发布/下架）走服务端自己的鉴权，**不属于本规范**。
6. **分片自由**：服务端可以按命名空间分片、加 CDN，但**客户端可见的 schema 不得变**（见 §3.2 的 `index.json` 形状）。

#### 发布流程（**规范已定，命令未实现**）

```console
$ zl pkg publish                    # ❌ 未实现：会把当前包按下面的规则提交给镜像
```

规则（服务端照此实现即可，与 CLI 无关）：
`zl.toml` 的 `version` 必须与 git tag 一致（tag 名 `v<version>`）；名称/版本满足 §2 的规则；
同一版本不可重发（要改就发新版本）；`yanked` 只能由包所有者发起；保留命名空间由镜像方管理。

`zl pkg remove <命名空间/名字> [-g]` 会删掉物化目录、清单条目，并重算 `zl.lock`；
它**只删指定的包**：如果某个包因此没人再依赖，会在输出里列出来让人自己决定，
不自动递归删除 —— 静默删掉别人还在用的东西，比多留一份更糟。

## 7.5 `zl pkg update`：重新解析

`install` 与 `update` 的分工写在这里，避免两者混淆：

| | `zl pkg install` | `zl pkg update` |
| --- | --- | --- |
| 旧的解析结果（`zl.lock`） | **尊重**：依赖已在 `zl_deps/` 就不重复取 | **不看**：重新解析一遍 |
| 注册表依赖 | 按清单里的版本要求解析 | 重读索引，取**最高**的匹配版本 |
| git 依赖 | 用锁里钉死的 commit | 按**分支/标签**重新解析（commit 会变） |
| 清单 `zl.toml`（意图） | 会写入/更新依赖条目 | **一字不改** |
| `zl.lock`（结果） | 写入 | 重写 |
| 幂等 | — | 重复执行逐字节相同 |

只更新指定包：`zl pkg update <命名空间/名字>`；未在清单里声明的名字报 `E2001`。

清单里的 `version` 是**范围**而不是钉死的版本，update 因此在范围内升到最高（验收测试就覆盖了「清单写 0.1.0 → update 升到 0.2.0」）；要钉死就用锁文件，不要靠清单。

## 7.6 板级包的 `[clock]` 与自研后端的节拍

板级包在 `zl.toml` 里声明板子的时钟事实：

```toml
[clock]
hse_hz     = 8_000_000
sysclk_hz  = 72_000_000
```

- clang 后端用它生成时钟初始化（HSE × PLL → 主频）；
- **自研后端用它算 SysTick 的 1ms 重装值**（`sysclk/1000 - 1`）。因此程序里用了
  `every` / `after` 却拿不到时钟时，自研后端会**明确报错**，而不是按错的频率跑；
- 注意：`[clock]` 只有在**板级包被 import 进源码**时才会被登记 —— 写了依赖但没 import 视为没用它。

**倍频系数可以是 1（不过 PLL）**：`sysclk_hz == hse_hz` 表示 HSE 直连当主频
（CH32V003F4P6-EVT-R0 就是 24MHz 晶振直跑；Arm 运行时的 `zl_clock_init` 也有这条分支）。
合法范围是 ×1…×16，不是整除或超范围报 `E9104`。

**先分频再倍频、以及带分母的倍频都表达得出来**（`crates/zl-pkg::BoardClock`）：
`[clock]` 除了 `hse_hz` / `sysclk_hz`，还可以写 **`pll_input_div`**（`PREDV0`：`1` 或 `2`，
缺省 `1`）。`BoardClock::pll_ratio()` 用同一个算式
`sysclk = (hse / pll_input_div) × 分子 / 分母` 覆盖三种形态，**不猜**：

| 形态 | 例子 | 约束 |
| --- | --- | --- |
| 整数倍频（分母 1）| STM32F1 的 ×9、GD32F103 的 `PREDV0=/2` ×27 | `pll_input_div = 1` ⇒ 倍频 1…16；`= 2` ⇒ 倍频 2…32（GD 的 PLLMF 是 5 位）|
| HSE 直连（1/1）| CH32V003 评估板的 24 MHz 直跑 | 同上，`×1` 合法（不过 PLL）|
| 半整数倍频（分母 2）| RP2350 的 `12 MHz × 12.5 = 150 MHz` | 分母 ≤ 8、比值 1…64 |

`pll_mul()` **只给整数倍频**（分数返回 `None`，不偷偷截断），完整的比值看 `pll_ratio()`。

**放行条件（不猜）**：非 1 的 `pll_input_div` 或分母 ≠ 1，只在**芯片包自己接管时钟**
（`registers.c` 里定义 `zl_clock_init`，即 `ZL_CHIP_OWNS_CLOCK`）时才被接受；否则构建期报
`E9104` 并说明"运行时只认整数 `ZL_CLOCK_PLL_MUL`、不认识 PREDV0" —— 挡住"清单写得出、
上板配错"的静默错误。先例与取舍见 `docs/17` §35.4：`gigadevice/gd32f103c8t6_core` 已经写
`sysclk_hz = 108_000_000` + `pll_input_div = 2`（`(8 MHz / 2) × 27`，芯片包一行没改）；
RP2350 的 150 MHz **能表达**，但 RP 的时钟树（XOSC/PLL_SYS/CLOCKS）还没实现，所以
`raspberrypi/pico2` 仍写 144 MHz（缺口见 `docs/22` 的 H6/T1）。

**有的芯片包把 `[clock]` 当硬前提**（例：CH32V003 的系统时基以 HCLK 计数，重装值只能由它算出来）。
这种芯片包在 `drivers.h` 里声明 `ZL_CHIP_REQUIRES_BOARD_CLOCK`，`zl build` 会在**构建期**
点名报 `E9104`（缺 `[clock]`），而不是编出一个猜的重装值、上板跑出错节拍。
反过来，非 Arm 目标声明了 `[clock]` 却没有任何芯片包实现 `zl_chip_clock_init` 时，
构建期报 `E8001` 并点名缺的是哪个挂钩与哪个芯片包（以前这里报的是「检查 ZL_CLOCK_* 宏」，
对非 Arm 目标完全是误导）。

## 7.7 包的「构建事实」：`[clock]` 与 `interrupts.h`

板级包 / 芯片包不只是源码，它们还给构建提供**事实**：

| 事实 | 来自 | 谁用 |
| --- | --- | --- |
| 板子的时钟（HSE / 主频） | 板级包 `zl.toml` 的 `[clock]` | clang 后端生成时钟初始化；自研后端算 SysTick 的 1ms 重装值 |
| 中断名 → 向量号 | 芯片包 `interrupts.h`（`zl svd` 从 SVD 生成） | 两个后端装向量表；自研后端还用它使能 NVIC |

::: warning 一个容易踩的点
这些事实**只有在包被 `import` 进源码时才会被登记** ——
只在 `zl.toml` 里写了依赖、源码里没 import，等于没用它（于是「有任务却没时钟」「中断名查不到」这类报错会找上门）。
:::

## 8 未实现的部分（如实标注）

| 能力 | 现状 |
| --- | --- |
| 注册表（按名字从远端解析版本） | ◐ **索引 v1 已实现**（§3.2）：本地目录 / `file://` 已离线验证；`https://` 走 `curl`，未在本环境验证 |
| `sim` 设备模型的接通 | ❌ 规范已定，替身目前只在表达式位置可解析 |
| 句柄作函数参数 / 跨模块外设方法调用 | ❌ 需要指针与别名分析（`E8002`）；打通后驱动包才能封装硬件 |
| 数组形参 | ❌ `E8002`（同上） |
| 包签名 | ❌ 未设计（目前只有 sha256 校验和，防手改不防篡改） |
| **照 `zl.lock` 冷装**（新克隆的机器上 `zl pkg install` 直接从锁里的 git 源 + 精确 commit 取） | ✅ 已实现：依赖不在 `zl_deps/` 时按锁取回；锁里是路径来源则明确提示重装（路径没法凭空取回）
| 官方注册表托管 / 发布流程 | ❌ **服务端与 `zl pkg publish` 未实现**；但**标准已定**：索引形状 §3.2、服务契约（不可变 / 下架不删除 / 发布前等价校验 / 必须给 `commit` / 缓存协商 / 分片自由）§3.3。自建索引今天就能用本地目录或任意静态站点 |
| 索引里的 `commit` / `yanked` | ✅ **已实现**（§3.3）：钉 commit 时直接按 commit 取；下架版本在取最高/范围时跳过、精确指定才给；索引写回不丢这两个字段 |

## 9 脚手架

```console
$ zl pkg init github-acme/ssd1306 --kind driver    # 生成合规骨架
$ zl pkg check packages/driver/zhul/ssd1306     # 校验
$ zl pkg check . --json                            # CI 用
```

`zl pkg init` 生成的就是本文的模板：清单填好必填字段、目录按 §2、入口按 kind 给对
（`src/main.zl` 或 `src/lib.zl`），并在 `SOURCE`（`chip`）里留好待填的来源与许可证。
