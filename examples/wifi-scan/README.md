# examples/wifi-scan —— ESP32-C3 真机：ZL 程序**真的调 WiFi**（扫 SSID → join → IP）

本示例用**语言层的 `Wifi` 种类**做里程碑 0：`wifi.scan(...)` 扫一遍 AP，串口打出
**SSID / RSSI / 信道**；构建期注入了凭据就顺带 `join` → 报 `ip()` / `rssi()` → `disconnect()`。
**这一轮在硅上仍未验证**（卡点见 §5：板子要人手动进下载模式）。

它依赖板级包 `air2m/core_esp32c3`（合宙 AirM2M CORE ESP32-C3）→ 芯片包
`espressif/esp32c3`。**芯片包目录里有 `vendor/idf/idf.toml`** ⇒ `zl build` 自动把
esp-idf 的 WiFi 栈（FreeRTOS / lwIP / esp_wifi / wpa_supplicant / mbedTLS + **闭源射频
blob**）链进固件。构建链仍是我们的：`clang` 编、`rust-lld` 链、链接脚本由
`tools/gen-idf-app-ld.py` 从 esp-idf 的片段拼出来 —— **不换成 IDF 的 CMake**。

出处 / 版本 / 逐个文件的 SHA-256 / 许可证：`packages/chip/espressif/esp32c3/vendor/idf/SOURCE`。

## 1 语言层接了什么（`spec/stdlib.md` §2.6）

| 方法 | 状态 | 说明 |
| --- | --- | --- |
| `scan(inout out_ssids, inout out_rssis, inout out_n, limit) -> u32` | **已实现** | 阻塞扫描；`out_ssids` 每格 33 字节（32 字节 SSID + NUL）、`out_rssis` 每格一个 dBm、`out_n[0]` = AP 数。返回具名状态码（0 = 成功）|
| `join(in ssid, in pass) -> u32` | **已实现** | 关联 + 等 DHCP；凭据走**构建期注入**（见 §4），注入存在时实参被忽略；没注入 ⇒ `ZL_WIFI_ERR_NO_CRED(1)` 并点名「未注入凭据」|
| `ip() -> u32` | **已实现** | IPv4 四字节打包（`a.b.c.d` = `(a<<24)｜(b<<16)｜(c<<8)｜d`），未拿到 ⇒ 0 |
| `rssi() -> i32` | **已实现** | 已连接 AP 的 dBm；未连接 ⇒ 0（不编一个数）|
| `disconnect() -> u32` | **已实现** | 0 = 已断开；没初始化过 ⇒ `ZL_WIFI_ERR_NOT_INIT` |
| `Net.ping` / `tcp_*` / `dns_resolve` | **未实现**（`pending`）| 用时报 `E2001` 并**逐方法**说明缺什么（lwIP 的 ICMP / socket / DNS 接线）|

接线路径（三段都有可执行断言，见 §7）：

```text
examples/wifi-scan/src/main.zl  →  spec/stdlib.json 的 Wifi 方法 + c 模板
  →  cgen 发 zl_wifi_scan(...) 等（生成的 C 里能逐条搜到）
  →  packages/chip/espressif/esp32c3/wifi.c（esp_wifi + NVS + lwIP）
```

## 2 构建

```sh
# 非 Arm 目标要用带 riscv32 后端的 clang（LLVM 官方版）
CC=/opt/homebrew/opt/llvm/bin/clang

# ① 只出应用镜像（app.elf / app.espimage.bin）
zl build --release --target zhul/rv32imc --cc "$CC" examples/wifi-scan/src/main.zl

# ② 出**能启动的**合并镜像（二级引导 + 分区表 + 应用）
#    二级引导来自芯片包 pin 的产物，缓存目录：examples/wifi-scan/.zl/boot/
zl build --release --target zhul/rv32imc --cc "$CC" --boot-chain examples/wifi-scan/src/main.zl
#   ⇒ target/zl-build/rv32imc-release-src-main/flash.espimage.bin

# 看一眼**语言层真的调了 WiFi**（生成的 C；不需要板子）
zl build --release --target zhul/rv32imc --cc "$CC" \
  --emit-c /tmp/wifi_main.c examples/wifi-scan/src/main.zl
grep -n 'zl_wifi_' /tmp/wifi_main.c
```

实测产物（本机，2026-10-19）：

| 产物 | 字节 | 说明 |
| --- | --- | --- |
| `app.elf` | — | 入口 `call_start_cpu0`（IRAM `0x4038344C`）；`zl_wifi_scan/join/ip/rssi/disconnect`、`esp_wifi_init`、`esp_wifi_scan_start`、`nvs_flash_init` 都在符号表里；**未定义符号只有 3 个 `weak`** |
| `app.espimage.bin` | 767312 | ESP 应用镜像（5 段，校验和 `0x0F`，附 SHA-256）|
| `partition-table.bin` | 3072 | IDF 默认单 app 表三条（`nvs` / `phy_init` / `factory`），MD5 `56fdfae3…`，与 `gen_esp32part.py` **逐字节相同** |
| `flash.espimage.bin` | 832848 | 引导 `@0`（17824 B）+ 分区表 `@0x8000`（3072 B）+ 应用 `@0x10000`（767312 B）|
| 静态占用 | — | IROM（`.flash.text`）598308 B、`.iram0.text` 37826 B、DRAM data 9080 + bss 21424 = **30504 B** |

## 3 烧写与看输出

```sh
cd examples/wifi-scan   # `zl flash` 从**当前目录的清单**读芯片包（ROM 下载协议的每型号事实）
zl flash ../../target/zl-build/rv32imc-release-src-main/flash.espimage.bin \
  --probe zhul/esp32c3-serial --port /dev/tty.usbmodem3101
# 复位后从同一个串口读（USB Serial/JTAG，8N1 115200）
```

串口上应当看到（**未验证** —— 见 §5）：

```text
[ZL] app_main reached: idf startup + clang + rust-lld OK
[ZL] Wifi.scan：扫一遍（串口上的 ssid/rssi/ch 由芯片 HAL 打）
[wifi] scan 完成：共 N 个 AP（列出 N 个）
  [0] ssid="…" rssi=-42 ch=6          ← 这三列由 HAL 打（ZL 没有字符串类型）
[ZL] scan 状态码 = 0 （0 = 成功）      ← 下面这些是 ZL 自己打的
[ZL] AP 数 = N
[ZL]   #0 rssi(dBm) = -42             ← 真的从 out_rssis 读回来的
…（没注入凭据时）
[wifi] join：未注入凭据 …… 返回 ZL_WIFI_ERR_NO_CRED
[ZL] join 状态码 = 1
```

## 4 凭据（**不进仓库**）

`Wifi.join(ssid, pass)` 的 SSID/密码**不写进任何源码或清单**。做法是**构建期注入**：

```sh
export ZL_WIFI_SSID='<你的 SSID>'
export ZL_WIFI_PASS='<你的密码>'
zl build --release --target zhul/rv32imc --cc "$CC" --boot-chain examples/wifi-scan/src/main.zl
```

机制：`zl build` 把这两个环境变量变成 `-DZL_WIFI_SSID="…"` / `-DZL_WIFI_PASS="…"`
（实现：`crates/zl/src/main.rs` 的 `wifi_credential_defines()`）。要点：

* 宏**只出现在编译命令行**上，**不进生成的 C**（凭据不落进源码/产物文本）；
* 变量**进了构建缓存键** —— 换了 SSID 再构建一定重编（否则会复用连旧 AP 的旧固件）；
* 没设（或设成空）⇒ 宏**不存在** ⇒ `wifi.c` 的 `zl_wifi_join()` 打一行说明并返回
  `ZL_WIFI_ERR_NO_CRED(1)`，**不内置任何默认凭据**；
* 示例源码里 `join(state.ssid, state.pass)` 传的是两个 `u8[1] = 0`（首字节 0 = 空）
  ⇒ 凭据走注入；注入存在时**实参被忽略**（写进源码的凭据不该盖掉环境变量）。

证据（假值演示，`crates/zl/tests/wifi_hal.rs` 有一条自动断言）：

```text
$ ZL_WIFI_SSID=fake-ssid-for-test ZL_WIFI_PASS=fake-pass-for-test zl build … --cc <记录 argv 的包装>
$ grep -c 'fake-ssid' /tmp/wifi_main.c        # 0 —— 生成的 C 里没有凭据
$ grep -c 'DZL_WIFI_SSID="fake-ssid-for-test"' cc-argv.log   # 1 —— 命令行上有
```

## 5 卡点（这一轮停在这）

**真板进不了下载模式**，所以烧写没执行、串口输出没有 —— **`Wifi` 的整条路都未验证**。

现场：

* `/dev/tty.usbmodem3101` 在，USB 设备也枚举成 `USB JTAG_serial debug unit`（C3 内置
  USB Serial/JTAG）；端口能 `open`、能 `write`。
* `zl flash` / `zl probe reset` 报 `E9322 download-mode`：7 轮 `USBJTAGSerialReset`
  （`reset.py:110-131`：RTS→EN、DTR→IO0）之后仍收不到 ROM 的 `SYNC` 应答。
* 独立复现（raw `ioctl(TIOCMBIS/TIOCMBIC)`）：**置 `RTS=1` 时 `/dev/cu.usbmodem*` 不消失**
  ⇒ 这块板子的 EN 没有被 DTR/RTS 拉动（自动复位对这块板子无效），
  需要**手动**：按住 BOOT → 点一下 RST → 松开 BOOT，然后立刻重跑 `zl flash`。
  （同一个动作在本仓库更早的一次真板会话里是**成功过**的：`crates/zl/tests/esp32c3_serial.rs`
  的真板测试当时全绿 —— 所以这是"这一次进不去"，不是"永远进不去"。）

**真板测试现在是显式开关**：依赖硬件的两条用例只在 `ZL_REAL_BOARD=1` 时才跑，否则
**跳过并打印原因**（`未设置 ZL_REAL_BOARD，跳过真板用例`）—— 硬件状态不再污染
`cargo test --workspace`，而"没跑"这件事也不会被藏起来：

```sh
# 只跑非硬件门禁（默认）
cargo test -p zl --test esp32c3_serial
# 板子进了下载模式之后，显式打开真板用例
ZL_REAL_BOARD=1 cargo test -p zl --test esp32c3_serial
```

## 6 分区表（这一轮补的 `nvs` / `phy_init`）

`zl build --boot-chain` 现在产的是 **IDF 默认单 app 表的三条**：

| label | type/subtype | offset | size | 为什么 |
| --- | --- | --- | --- | --- |
| `nvs` | data/nvs (1/2) | `0x9000` | `0x6000` | `nvs_flash_init()` 找的就是 data/nvs；**PHY 校准数据**也存在 NVS 里 |
| `phy_init` | data/phy (1/1) | `0xF000` | `0x1000` | IDF 默认表的一格（init data 分区；本构建的 init data 编进固件，这一格为与官方表一致 + 留给将来）|
| `factory` | app/factory (0/0) | `0x10000` | 板载 4 MB − 0x10000 | 二级引导去这条找应用 |

三条**首尾相接**（`0x9000 + 0x6000 = 0xF000`、`+0x1000 = 0x10000`），产物与入库的
`vendor/gen_esp32part.py` **逐字节相同**。细节与「未核实」登记见 `spec/packages.md` §4.5.1。

## 7 可执行断言（不用板子）

| 断言 | 在哪 |
| --- | --- |
| 语言层：示例的五个方法都 `zl check` 通过、源码里真的调了它们；`Net.ping` 报 `E2001` 且 note 点名缺 lwIP 接线；生成的 C 里五个入口逐个被调用；`-D` 凭据在命令行上、不在 C 里 | `crates/zl/tests/wifi_hal.rs`（**5 条**）|
| 分区表三条逐字节 + 与官方 `gen_esp32part.py` 逐字节对拍 | `crates/zl/tests/esp_boot_chain.rs`、`crates/zl-link/src/boot_chain.rs` |
| 规范 ↔ 实现不漂移（每个已实现方法可解析、每个 pending 报 `E2001` 且带说明）| `python3 tools/check-stdlib-methods.py`（`Wifi` 5 条 + `Net` 6 条）|
| **宿主档**（`zl build src/main.zl` 不带 `--target`）：能编过，WiFi 入口是**点名停机**的桩（宿主没有硬件，返回 0 会被当成"成功"）| `tools/check-packages.py` 的编译层（每个 `src/main.zl` 都用宿主档编一遍）|

## 8 未验证（一条都不含糊）

* **整条 WiFi 路径未在硅上跑过**：扫到「琦喻」、`join`、`ip`、`rssi`、`disconnect`、
  **PHY 校准数据的持久化**（`nvs` 分区真的被写回）—— 全都没有真板数据。
* **`nvs` / `phy_init` 的尺寸**（0x6000 / 0x1000）取自 esp-idf v5.1.4
  `partitions_singleapp.csv` 的默认值；本轮离线（网络不可用）**没能重新抓取 CSV 原文**。
  仓库内可核的是子类型号（`vendor/gen_esp32part.py`）、对齐与"表占一个扇区"这条约束。
* **`join` 的两段超时**（关联 20 s / DHCP 10 s）是**本实现的选择**，没有实测依据。
* `ip()` 的四字节打包按 lwIP 的**网络字节序**语义按字节取（不读 u32）—— 逻辑上没有端序
  假设，但**没有在硅上核对过**。

## 9 下一步（按顺序）

1. **进下载模式**：手动 BOOT+RST（或换一条能传数据的 USB 线/口）后跑 §3 的两条命令，
   把原始串口输出贴回来（这样 §8 第一条才能划掉）。
2. **`Net`**：把 `ping` / `tcp_connect` / `tcp_send` / `tcp_recv` / `tcp_close` /
   `dns_resolve` 从 `pending` 挪进 `methods`（lwIP 的 ICMP/socket/DNS 接线 + 各自的具名码）。
3. **HTTP / BLE / W5500 以太网**：BLE 的归档（`libbtdm_app.a` / `libbtbb.a` / `libbt.a`）
   已在同一个 IDF 目录里，按本示例的办法接；W5500 走 SPI（`Spi.Master` 已有）。
