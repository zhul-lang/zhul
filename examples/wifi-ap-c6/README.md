# examples/wifi-ap-c6 —— ESP32-C6 真机：**AP 热点 + 浏览器看网页**

手机连 `ZL-C6` → 打开 `http://192.168.4.1/` → 看到一页 HTML（芯片名、热点名、**本页第 N 次
被请求**、一个「切换 GPIO4」按钮）。

这条示例要证明的是**整条链**，不是"打了个日志"：

1. 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把 **esp-idf v5.1.4 的 WiFi 栈**
   （esp_wifi / lwIP / FreeRTOS / 闭源射频 blob）链进固件（出处与每份 SHA-256 见
   `packages/chip/espressif/esp32c6/vendor/idf/SOURCE.md`）；
2. 语言层的 `Wifi.ap_start` / `Wifi.http_serve` 真的发出来（`spec/stdlib.json` 的模板 →
   芯片包 `wifi.c` 的 `zl_wifi_ap_start` / `zl_wifi_http_serve`）；
3. 手机连上热点后浏览器能看到页面（**这一条只能由人验收**，见 §5）。

## 1 跑法（本机已实测：构建 + 烧写通过，串口见 §4）

```sh
# ① 构建（C6 = RV32IMAC；声明了 `Wifi` ⇒ 自动走芯片包的 IDF 那条链）
#    注意：**在示例目录里构建**。构建目录名是 `<target>-<variant>-src-main`
#    （按源文件路径起名，不含包名）⇒ 仓库根目录构建时，所有 `src/main.zl` 示例
#    **共用** `target/zl-build/…-src-main/`；在示例目录里构建则落在本包的
#    `target/zl-build/…`（互不覆盖）。产物是确定性的：同一份源码 ⇒ 同一个 SHA-256。
cd examples/wifi-ap-c6
../../target/release/zl build --release --target zhul/rv32imac \
  --cc /opt/homebrew/opt/llvm/bin/clang src/main.zl

# ② 烧进 factory 分区（0x10000；不动 0x0 的出厂二级引导与 0x8000 的分区表）
../../target/release/zl flash target/zl-build/rv32imac-release-src-main/app.espimage.bin \
  --probe ../../packages/probe/zhul/esp32c6-serial \
  --port /dev/cu.usbmodem5CCD0033801

# ③ 看串口（115200 8N1）
screen /dev/cu.usbmodem5CCD0033801 115200     # 退出 screen：Ctrl-A K
```

## 2 凭据：**不进仓库**

`ap_start("ZL-C6", "")` 的两个实参是"热点名"和"空密码"：

* **SSID**：`ZL_WIFI_SSID` 环境变量注入时**以注入为准**（可以盖掉 `ZL-C6`）；
* **密码**：`ZL_WIFI_PASS` 注入时以注入为准；**没注入 ⇒ 开放热点**（无密码）。

所以仓库里**没有任何密码**。要加密热点就在构建时给 `ZL_WIFI_PASS`（8..63 字节）：

```sh
ZL_WIFI_PASS='换成你的密码' target/release/zl build --release \
  --target zhul/rv32imac --cc /opt/homebrew/opt/llvm/bin/clang examples/wifi-ap-c6/src/main.zl
```

串口上会如实写 `auth=WPA2-PSK` 或 `auth=OPEN`（不是猜的，是 `cfg.ap.authmode` 的取值）。

## 3 构建产物（本机实测数字）

```
入口：call_start_cpu0 0x408040DE
镜像（esp-app）：app.espimage.bin（803568 字节，4 段，校验和 0x2A，
                    SHA-256 d1dc5e7ec352a4400282e92bc8c603c90e966760c043c3271e956dbfe39599a9）
Flash 镜像 app.bin 774056 字节
```

* **803568 字节 < factory 分区的 1 MiB**（本机出厂分区表：`factory 0x10000/0x100000`），
  所以**不需要**改分区表；
* **4 段 = 2 个 flash 段（.flash.text / .flash.rodata）+ 2 个 RAM 段（.iram0 / .dram0）**
  —— 这块板子的二级引导（IDF v5.2，出厂）按 IDF 的段表加载，实测通过
  （引导日志 `Loaded app from partition at offset 0x10000`）。

## 4 真板上看到的（**串口原始字节**，2026-10-21 实测）

烧写（`zl flash`，10 步全 ok）：

```
step 1/10 check-chip-facts ok=true   step 6/10 disable-watchdogs ok=true
step 2/10 check-range ok=true        step 7/10 spi-attach ok=true
step 3/10 open-port ok=true          step 8/10 flash ok=true
step 4/10 enter-download-mode ok=true step 9/10 reenter-download-mode ok=true
step 5/10 identify ok=true           step 10/10 readback ok=true
written=803568  mismatches=0  readbackChecked=true
（sentBytes=1058575  receivedBytes=995470）
另：`esptool verify_flash 0x10000` 对同一份产物复核 → `-- verify OK (digest matched)`
```

串口（115200 8N1，`hex` 是对应字节）：

```
5a 4c 3a 20 62 6f 6f 74 …                 "ZL: boot ok (app_main reached; console = UART0/CH343)\r\n"
5a 4c 3a 20 62 6f 6f 74 …                 "ZL: boot ok (esp_rom_printf, ROM console)\r\n"
5b 77 69 66 69 5d 20 41 50 20 73 74 61 …  "[wifi] AP started, IP=192.168.4.1\r\n"
5b 77 69 66 69 5d 20 20 20 53 53 49 44 …  "[wifi]   SSID=ZL-C6 auth=OPEN\r\n"
5b 77 69 66 69 5d 20 20 20 e6 b5 8f …     "[wifi]   浏览器打开 http://192.168.4.1/ 就能看到页面\r\n"
5b 77 69 66 69 5d 20 68 74 74 70 5f …     "[wifi] http_serve：等一个 HTTP 请求（阻塞在 accept；count=1）…\r\n"
```

启动时逐点进度（每一行对应 `wifi.c` 里的一个真实步骤）：

```
[wifi] ap_start: enter
[wifi] ap_start: cred ok
[wifi] ap_start: stack init ok
[wifi] ap_start: ap netif created
[wifi] ap_start: set_mode ok
[wifi] ap_start: set_config ok
[wifi] ap_start: radio started
[wifi] AP started, IP=192.168.4.1
[wifi]   SSID=ZL-C6 auth=OPEN
```

**这证明**：IDF 启动链（`call_start_cpu0` → FreeRTOS → `app_main` → ZL `main`）通了、
`nvs_flash_init` / `esp_netif` / `esp_wifi_init` / `set_mode(AP)` / `set_config` / `esp_wifi_start`
全部返回成功、热点拿到了 `192.168.4.1`、HTTP 服务端 `bind(:80)` + `listen(1)` 成功并**阻塞在
`accept`**。**不证明**：页面真的在浏览器里显示（那需要客户端）。

本机侧旁证（macOS `system_profiler SPAirPortDataType`，不加入网络）：附近 2.4 GHz 列表里
有 **2 个开放网络（`Security: None`）**、其中 3 个在信道 1 —— 我们的热点是"开放、信道 1、
20 MHz"，与之相符；但 macOS 把 SSID 打了码（需要定位权限），**不能据此断言"看到的就是
ZL-C6"**，所以这一条只作为旁证。

## 5 **用户怎么验证（唯一的最终判据）**

1. 手机 → 设置 → Wi-Fi → 连 **`ZL-C6`**（开放网络，无密码；若构建时给了 `ZL_WIFI_PASS`
   就输那个密码）；
2. 打开浏览器，访问 **`http://192.168.4.1/`**（注意是 `http://`，不是 https）；
3. 期望看到深色页面：标题「zhul ZL · ESP32-C6」、表格里的 `ESP32-C6-N16` / `ZL-C6` /
   `esp-idf v5.1.4 WiFi 栈 + ZL 语言层`、一行「本页第 **N** 次被请求」；
4. 刷新一次 → **N 加 1**（这是 ZL 的 `state.count` 自增后传给 `http_serve` 的）；
5. 点「切换 GPIO4」→ 页面重载、N 再加 1，**板上 GPIO4 的 LED 翻转**（串口会打出
   `[wifi] HTTP GET /led` 与 `[wifi]   GPIO4 -> on/off`）。

如果连不上：看串口有没有 `AP started` / `HTTP GET /`。**没有 `HTTP GET /`** 说明手机的
请求没到芯片（热点没被选中 / 手机自动切走流量 / 浏览器用了 https 或代理）；**有
`HTTP GET /` 但没有页面** 说明响应这一段有问题 —— 把那几行原始字节贴回来即可定位。

## 6 已知边界（写清楚，不假装）

| 项 | 状态 |
| --- | --- |
| `every` / `after`（节拍） | **C6 上不可用**（裸机与 IDF 两种构建都一样）：SYSTIMER/TIMG 基址与中断矩阵本机没有出处；本轮试过用 IDF 的 `esp_timer` 补节拍，真板上 `esp_timer_create` 之后的下一条日志变成一段 .rodata 原始转储并复位，根因未查清 ⇒ 已撤回（见芯片包 `SOURCE` §8.4）。本示例阻塞在 `accept`，**不需要**节拍 |
| `http_serve` 一次只服务一个客户端 | 这是实现选择（`listen(1)` + `Connection: close`）：手机浏览器一次一个请求，够用；并发不是这条示例的目标 |
| `spi_flash_mmap` | 本构建没有 `libspi_flash.a`，`spi_flash_mmap` 由 `vendor/idf/src/zl_esp_flash.c` 提供**替身**（把那一页读进堆返回指针，是**快照**不是真映射）。唯一调用方是 `esp_partition_find_first()` 读分区表 |
| flash 写路径 | 在 IRAM 里关 cache + 关非 IRAM 中断后调 ROM 原语（`nvs_flash_init` 会写 NVS/PHY 校准） |
| STA 五个入口（scan/join/ip/rssi/disconnect） | 与 C3 同一套调用序列；**C6 上没有单独做真板验证** |
| 热点名/密码 | SSID `ZL-C6` 写在源码里（不是秘密）；密码**只能**由 `ZL_WIFI_PASS` 注入，没注入就是开放热点 |
| 镜像体积 | 803568 B（WiFi 栈 + lwIP + mbedtls 都链进来了）；仍小于 1 MiB 的 factory 分区 |

## 7 相关文件

| 文件 | 作用 |
| --- | --- |
| `src/main.zl` | ZL 程序：`const PAGE`（HTML，编译期折成一份 `.rodata`）+ `wifi.ap_start("ZL-C6", "")` + `loop { count++; wifi.http_serve(PAGE, count) }` |
| `packages/chip/espressif/esp32c6/wifi.c` | HAL：`zl_wifi_ap_start/_ap_stop/_ap_ip/_http_serve` + STA 五个入口（每步出处写在文件头） |
| `packages/chip/espressif/esp32c6/vendor/idf/` | esp-idf v5.1.4 的 WiFi 栈（42 份归档 / 17 份 ld / 276 个头 / 6 份我们的 src），清单 `idf.toml`、出处 `SOURCE.md` |
| `spec/stdlib.md` §2.6 | 语言层签名、`%count%` 契约、具名状态码 0..10 |
| `crates/zl/tests/wifi_hal.rs` | 规范/芯片包/示例三方一致性（方法集合是闭集） |
