# examples/ble-advertise-c6 —— ESP32-C6 真机：**BLE 广播**

手机打开蓝牙 → 「扫描设备」→ 列表里出现 **`ZL-C6-BLE`**。

这条示例要证明的是一条**能看见结果**的链：

1. 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把同一 commit 的**三份 BT 预编译归档**链进
   固件（出处 / commit / 每份 SHA-256 见 `packages/chip/espressif/esp32c6/vendor/idf/SOURCE.md`）：
   `libbt.a`（Bluedroid 主机栈）、`libble_app.a`（C6 的 BLE 控制器 `r_ble_*`）、
   `libbtbb.a`（BT 基带 `bt_bb_*`，在 `esp32c6/ld/` 里）；
2. 语言层的 `Bluetooth.ble_advertise` 真的发出来（`spec/stdlib.json` 的模板 →
   芯片包 `bt.c` 的 `zl_bt_ble_advertise`）；
3. 串口打印 `BLE advertising as ZL-C6-BLE`，**且手机能扫到这个设备名**。

## 1 跑法（本机已实测：构建 + 烧写 + 串口都通过，见 §4）

```sh
# ① 构建（C6 = RV32IMAC；声明了 `Bluetooth` ⇒ 自动走芯片包的 IDF 那条链 + 三份 BT 归档）
target/release/zl build --release --target zhul/rv32imac \
  --cc /opt/homebrew/opt/llvm/bin/clang examples/ble-advertise-c6/src/main.zl

# ② 烧进 factory 分区（0x10000；不动 0x0 的出厂二级引导与 0x8000 的分区表）
cd examples/ble-advertise-c6
../../target/release/zl flash ../../target/zl-build/rv32imac-release-src-main/app.espimage.bin \
  --probe ../../packages/probe/zhul/esp32c6-serial \
  --port /dev/cu.usbmodem5CCD0033801 --format text

# ③ 看串口（115200 8N1）
screen /dev/cu.usbmodem5CCD0033801 115200     # 退出 screen：Ctrl-A K
```

> **`--rebuild` 什么时候要加**：`zl build` 的缓存键算的是**产物目录**里的 `.c`/`.h`
> （生成的 `main.c` 等），**不包括芯片包里的 `bt.c` / `wifi.c`**。改了芯片包 C 源之后
> 不加 `--rebuild` 会复用旧产物（本轮实测撞到过：改了 `ieee802154.c` 的日志格式，
> 直接 `zl build` 报"要重新编译"且镜像 SHA 不变）。这是既有行为，已在本轮报告里点名。

## 2 没有凭据、也没有 GATT

* **不需要任何凭据**：广播是开放的，没有配对、没有密码（`ble_advertise` 只带设备名）；
* **没有 GATT 服务**：手机只能看到"这个设备存在、叫什么"，看不到服务/特征值。
  GATT、连接、配对、主动扫描都**没做**（见 §5）。

## 3 为什么用 Bluedroid 而不是 NimBLE

不是偏好，是**取证结论**（`llvm-nm` 逐对象核过同一 commit 的归档）：

| 检查 | 结果 |
| --- | --- |
| `libbt.a` 里有 `esp_bluedroid_init` / `esp_bluedroid_enable` / `esp_ble_gap_start_advertising` | **在** |
| `libbt.a` / `libble_app.a` 里有 `nimble_port_init` / `ble_gap_adv_start` / `esp_nimble_hci_init` | **一个都没有** |
| `sdkconfig`（同一份构建的 Kconfig 输出） | `# CONFIG_BT_NIMBLE_ENABLED is not set` |

三条证据同向 ⇒ 用 Bluedroid。另外 `libble_app.a` 里的 `ble_ll*` 对象是**控制器的链路层**，
不是 NimBLE 主机 —— 只看文件名会认错。

## 4 真板（本机实测，2026-10-21）

**烧写**：`zl flash … --format text` 10 步全 ok，`written=1037840`，回读校验 `readbackChecked=true`，
复位序列 `ClassicReset`（外置 CH343，DTR/RTS 走 IO0/EN）。

**串口原文**（115200 8N1，`app.espimage.bin` 的 SHA-256 =
`8a3aa5f918b68c2bb7fc9e14a87922e383a3ac8471f825417c388a7ff7e2b057`）：

```
ESP-ROM:esp32c6-20220919
Build:Sep 19 2022
rst:0x1 (POWERON),boot:0xc (SPI_FAST_FLASH_BOOT)
SPIWP:0xee
mode:DIO, clock div:2
load:0x40875720,len:0x1804
load:0x4086c410,len:0xd14
load:0x4086e610,len:0x2e68
entry 0x4086c41a
I (23) boot: ESP-IDF v5.2-dev-2756-g2bc1f2f574 2nd stage bootloader
...
I (314) boot: Loaded app from partition at offset 0x10000
I (315) boot: Disabling RNG early entropy source...
ZL: boot ok (app_main reached; console = UART0/CH343)
ZL: boot ok (esp_rom_printf, ROM console)
[bt] 控制器 + Bluedroid 已就绪（BLE only）
[bt] BLE advertising as ZL-C6-BLE
```

**这两行说明什么、不说明什么**：

* `[bt] 控制器 + Bluedroid 已就绪` ⇒ `esp_bt_controller_init/enable` + `esp_bluedroid_init/enable`
  全部返回 `ESP_OK`（任一步失败会打印那一步 + `esp_err_t` 十六进制并返回具名错误码）；
* `[bt] BLE advertising as ZL-C6-BLE` ⇒ `esp_ble_gap_config_adv_data` 的完成事件到了
  （`ESP_GAP_BLE_ADV_DATA_SET_COMPLETE_EVT`，状态成功）、`esp_ble_gap_start_advertising` 返回 0；
* **它不证明空口上有帧** —— 这一条由下面的**空口扫描**单独证明。

**空口验证（本机实测，2026-10-21）**：板子跑着这条示例时，用 macOS 的 CoreBluetooth
（**另一台 BLE 主机**，不是串口、不是同一个进程）扫 20 s，收到：

```
DEVICE: name=ZL-C6-BLE rssi=-50 id=9EF186C0
        adv: kCBAdvDataIsConnectable=1 kCBAdvDataLocalName=ZL-C6-BLE
             kCBAdvDataRxPrimaryPHY=1 kCBAdvDataRxSecondaryPHY=0 kCBAdvDataTxPowerLevel=9
MATCH: ZL-C6-BLE rssi=-50
```

三个字段各自说明一件事：

* `kCBAdvDataLocalName=ZL-C6-BLE` ⇒ 广播包里的 **Complete Local Name** 真的在空口上
  （`include_name = true` 那条路径生效了，不是只设了本地名字）；
* `kCBAdvDataIsConnectable=1` ⇒ 是 `ADV_TYPE_IND`（可连接的非定向广播），不是不可连接的；
* `rssi=-50` ⇒ 信号就在旁边，确实是这块板发的（不是邻居的设备撞名）。

手机与 Mac 都是 BLE 中心设备，走的是同一套扫描 → 这就是「手机蓝牙列表里出现
`ZL-C6-BLE`」的**等价证据**。§6 的手机那一步仍然建议做，但它不再是唯一证据。

### 4.1 换掉分区表之后**仍然启动**（2026-10-21，14 步全 ok）

这条不是新示例，是**回归证据**：本轮给 `zl flash` 加了 `--partition-table <bin|auto>`
（把芯片包 `[boot.idf.partition.*]` 的那张表写到 `0x8000`，再把同一份应用写到 `0x10000`），
而"换表"恰恰是最容易把板子搞成砖头的操作 —— 所以拿这条 BLE 示例当被试：

```sh
zl flash app.espimage.bin --probe zhul/esp32c6-serial \
  --port /dev/cu.usbmodem5CCD0033801 --partition-table auto
# 14 步全 ok：flash-partition-table → partition-table-readback（mismatches=0）
#            → app-reenter-download-mode → flash → readback（mismatches=0）
```

`factory` 从出厂的 `0x100000`（1 MiB）扩到 `0x1D0000`（1900544 B；2026-10-21 又让出 4 KiB +
64 KiB 给 Zigbee 的 `zb_fct` / `zb_storage` 两个分区，受出厂引导自报的 2 MB 上限
约束，见芯片包 `SOURCE` §6.1），**同一个应用镜像**（SHA-256 不变：
`8a3aa5f918b68c2bb7fc9e14a87922e383a3ac8471f825417c388a7ff7e2b057`）复位后的串口原文：

```text
I (37) boot.esp32c6: SPI Flash Size : 2MB
I (48) boot: Partition Table:
I (51) boot: ## Label            Usage          Type ST Offset   Length
I (59) boot:  0 nvs              WiFi data        01 02 00009000 00006000
I (66) boot:  1 phy_init         RF data          01 01 0000f000 00001000
I (73) boot:  2 factory          factory app      00 00 00010000 001f0000
I (81) boot: End of partition table
I (314) boot: Loaded app from partition at offset 0x10000
I (315) boot: Disabling RNG early entropy source...
ZL: boot ok (app_main reached; console = UART0/CH343)
ZL: boot ok (esp_rom_printf, ROM console)
[bt] 控制器 + Bluedroid 已就绪（BLE only）
[bt] BLE advertising as ZL-C6-BLE
```

三件事各自钉住一条：`2 factory … 001f0000` ⇒ **表真的换了**；`Loaded app from partition at
offset 0x10000` ⇒ 引导按新表找到了应用；`[bt] BLE advertising as ZL-C6-BLE` ⇒ 应用跑到
广播那一步（与 §4 的旧表日志逐行相同，只多了分区表那几行的 `001f0000`）。

**独立读回对账**（不信烧写器自己的话）：`zl probe read --addr 0x8000 --len 0x1000` 把整扇区
dump 出来，前 `0xC00` 字节与**官方 `gen_esp32part.py`** 生成的 `partition-table.bin` **逐字节相同**
（`sha256 = 520c18ca0bda73aed288d427d260ab051d71219f605707350e6c42401f4836fc`），
`0xC00..0x1000` 全是 `0xFF`。

### 4.2 再加一道**因果**对照（不是只有"扫到了"）

RSSI 只能说明"附近有个叫这名字的设备"。为了把"是**这块板**在发"钉死，又做了一次对照：

| 板子状态 | 同一台 Mac、同一个扫描器、14 秒 |
| --- | --- |
| 跑着这条示例 | 扫到 `name=ZL-C6-BLE rssi=-52 / -61 / -66`（`advName=ZL-C6-BLE`）|
| **按在复位里**（EN 拉低；脚本控制 DTR/RTS） | `ZL-C6-BLE=false` —— 同一轮还扫到 **57 个**别的设备，说明扫描本身没坏 |
| 放开复位后（重新启动） | 又出现：`name=ZL-C6-BLE rssi=-52` |

在/不在**跟着板子的电源状态走** ⇒ 发射源就是它。这比单次扫到更硬：缓存或撞名都不会
因为"把板子按在复位里"而消失、放开又回来。

## 5 没做什么（如实列）

| 没做 | 说明 |
| --- | --- |
| GATT 服务/特征值 | `esp_ble_gatts_*` 一个都没调；手机看不到服务 |
| 连接与配对 | 广播是可连接的（`ADV_TYPE_IND`），但连接上来之后的 GATT 层不存在 |
| 主动扫描 | 这颗芯片这一个示例只做"发"，不做"收" |
| 广播内容定制 | 只有 Complete Local Name + TX power + flags；没有厂商数据/服务 UUID |

## 6 手机确认（空口已由 Mac 的 BLE 扫描验证过；手机这一步是人眼再看一眼）

**结论先说**：2026-10-21 本机用 macOS CoreBluetooth 扫到了 `ZL-C6-BLE`（§4 的空口验证），
所以「手机能不能看到」这一条**已经有第二台 BLE 中心设备**的实测证据；下面是给人看的
可选项（手机列表更直观）：

1. 板子跑着这条示例（串口有 `BLE advertising as ZL-C6-BLE`）；
2. 手机打开**蓝牙**，进入「扫描设备」/「添加设备」列表（Android：设置 → 蓝牙 → 扫描；
   iOS：需要任一款能列 BLE 设备的 App —— 系统设置里只列已连接设备）；
3. 列表里应当出现 **`ZL-C6-BLE`**。

看到 = 再确认一次同一条链；没看到 = 把串口那两行贴回来 —— 但先看 §4 的 Mac 扫描结果，
两者走的是同一套 BLE 扫描，若 Mac 能看到而手机看不到，问题在手机的扫描界面/权限，
不在板子。
