IDF 组件 vendor：esp-idf 的 **WiFi / BLE / IEEE 802.15.4 栈**（**进构建链**，见 `idf.toml`）

> 这份文件是**生成物**（表格部分逐份算 SHA-256）。改了 `vendor/idf/` 里任何文件都要
> 重新算一遍表；`sdkconfig.h` 与 `ld/zl-esp32c6-app.ld` 是生成物，分别由
> `tools/gen-idf-sdkconfig.py --chip esp32c6` 与 `tools/gen-idf-app-ld.py --chip esp32c6` 产出。

## 1 这是什么

`zl build` 在芯片包目录下发现 `vendor/idf/idf.toml`、且**触发条件命中**时，就用这套东西把
esp-idf 的射频栈链进固件（判定见 `crates/zl/src/main.rs` 的 `read_idf_vendor()`）：

| 目录 | 内容 | 谁产出的 |
| --- | --- | --- |
| `lib/` | esp-idf 各组件的**预编译归档** + 闭源射频 blob（46 份） | 见 §2（一个 commit，两种来源） |
| `ld/` | esp-idf 的链接脚本片段（原样，17 份）+ `libphy.a` / `libbtbb.a` + 生成的 `zl-esp32c6-app.ld` | 同一个 commit 的 `esp32c6/ld/` |
| `include/` | 头文件（**300 个文件**：esp-idf 的 include 闭包 + lwIP 整棵 + 本仓库自写的 `zl-libc/`） | 同一个 commit 的 `esp32c6/include/`；`zl-libc/` 是本仓库的 |
| `src/` | **由我们的 clang 编**的源文件（6 个，见 §5） | 本仓库 + esp-idf 的 `vectors.S` |
| `idf.toml` | 构建清单（脚本 / 源文件 / 归档 / 头文件搜索顺序 / 触发条件） | 本仓库手写 |
| `sdkconfig` / `sdkconfig.h` | 与归档**同一份构建**的配置 | 同一个 commit；`sdkconfig.h` 由 `sdkconfig` 机械生成（`tools/gen-idf-sdkconfig.py`），**零覆盖**（这颗芯片的控制台就是上游的 UART0） |

**这份 vendor 现在承载三族射频**（同一个 commit、同一份 sdkconfig）：

| 族 | 芯片包实现 | 额外归档（见 §6.1） |
| --- | --- | --- |
| `Wifi` | `wifi.c` | `libesp_wifi.a` / `libnet80211.a` / `libpp.a` / `libcoexist.a` / `libesp_coex.a` / `libwpa_supplicant.a` / `libesp_phy.a` / `libphy.a` / … |
| `Bluetooth` | `bt.c` | `libbt.a`（Bluedroid）+ `libble_app.a`（BLE 控制器）+ `libbtbb.a`（基带，在 `ld/` 里）|
| `Ieee802154` | `ieee802154.c` | `libieee802154.a` + `libbtbb.a` |
| `Zigbee` | `zigbee.c` | `libesp_zb_api_zczr.a` + `libzboss_stack.zczr.a` + `libzboss_port.a` + `libieee802154.a` + `libbtbb.a` |

**触发条件**（`idf.toml` 的 `trigger`）：程序声明了 `Wifi` / `Net` / `Bluetooth` / `Ieee802154` /
`Zigbee` 里的任一族，才接管（缺省空 = `always`，C3 的老语义）。旧的单值写法 `trigger = "wifi"` 仍然认
（等价于 `["Wifi", "Net"]`）。

## 2 出处（一个 commit，两种来源）

**ref**：`espressif/esp32-arduino-libs`，分支 `idf-release/v5.1`，commit
**`1a029d52a9cbc5863b00d0316124d79be1de2922`**（与 **C3 芯片包用的是同一个 commit**，
这是"两颗芯片同一份 IDF 版本"最省事的对齐方式）。提交信息 `IDF release/v5.1 d38afc77db`
⇒ 这套归档是用 **esp-idf release/v5.1 @ d38afc77db** 编出来的（比 v5.1.4 tag 多 674 个提交）。

取法（逐文件）：`https://raw.githubusercontent.com/espressif/esp32-arduino-libs/<ref>/esp32c6/<路径>`
（`esp32c6/include` 这一层用 raw 而不是 jsdelivr：jsdelivr 对这批文件回 403；两者是同一个
commit 的同一份字节，sha 由 git tree 固定）。

**版本对齐的三条证据**（为什么 `lib/` 与 `include/` 必须同一个 commit）：

1. 归档里的结构体布局是**按那份 sdkconfig 编的**（`wifi_config_t` / `esp_netif_ip_info_t` /
   `esp_ble_adv_params_t` 的成员受 `CONFIG_*` 影响）⇒ 头文件、`sdkconfig.h`、归档必须同源；
2. `sdkconfig`（本目录）就是那次构建的 Kconfig 输出（94909 字节）；
3. `ld/` 下的片段与 `libphy.a` / `libbtbb.a` 是那次构建的链接输入（它们在 Arduino 的 `ld/`
   目录里而不在 `lib/` 里 —— `platformio-build.py` 把 `ld/` 也放进了库搜索路径）。

**关于用户提供的 `espressif/esp32-wifi-lib`（本地 `/tmp/esp32-wifi-lib`）**：那份仓库是
esp-idf 的 submodule，**master 分支是 2026 年的新提交**，与本次构建用的 v5.1 不是同一版
（逐份对比：`libnet80211.a` / `libpp.a` / `libcore.a` / `libespnow.a` / `libsmartconfig.a` /
`libwapi.a` 六份的 SHA-256 **全部不同**）。所以本包**没有**用那六份，而用 arduino-libs 里
与头文件/sdkconfig 同源的那六份 —— 混用两个版本的闭源 blob 与头文件是"ABI 对不上"的
经典来源。`esp32-wifi-lib/esp32c6/` 里也**没有** `libesp_wifi.a` / `libcoexist.a` /
`libwpa_supplicant.a` / `libphy.a` / `libesp_phy.a`（这五份只在 IDF 组件树/Arduino 产物里），
所以它单独也凑不齐这条链。

**关于用户先放进来的两份 BT / 802.15.4 归档（`bt/` 与 `ieee802154/`）**：它们**没有**
参与链接，原样保留在这里。原因与上面 wifi-lib 那一段是同一条规则（**头文件与归档必须同源**）：

| 位置 | 字节 | SHA-256 | 来源 | commit |
| --- | --- | --- | --- | --- |
| `bt/libble_app.a` | 1826326 | `531af028deed2131a53be5127f3d77efa4d95c8c44641694cc18d8cc730b32df` | https://github.com/espressif/esp32c6-bt-lib（`esp32c6/`） | `dbbe6a3d367e392c20b60220ae85e2f7f2ab8375`（2026-10-13） |
| `ieee802154/lib802154.a` | 589954 | `def92ec6115051f9ae7572abb39265b68fbd0ecdef07c0d889131e292797f8bf` | https://github.com/espressif/esp-ieee802154-lib（`esp32c6/`） | `102b03c8095de8a337c293f79dce189be63186f3` |

这两份是**专用 lib 仓库的 master 分支**产物（`esp32c6-bt-lib` 那一份的提交日期是
**2026-10-13**），而本包的头文件 / `sdkconfig.h` / 其余归档全部来自
`esp32-arduino-libs@1a029d52`（**IDF release/v5.1**）。控制器库与 `libbt.a` 之间要传
`esp_bt_controller_config_t`（结构体布局与 `config_version` / `config_magic` 都编在归档里）
⇒ 混版本就是上面说的"ABI 对不上"。所以链接用的是**同一 commit 的那一对**：
`lib/libble_app.a`（3114788 B，`0307d965…`，见 §6.1）与
`lib/libieee802154.a`（533112 B，`e0466876…`，见 §6.1）。两份体积本就不同
（1826326 vs 3114788、589954 vs 533112），说明不是同一次构建的产物。
**它们的兼容性没有验证过**（本包没有把它们链进来试）；将来若整体升到 IDF master，
这两份就是候选 —— 到那时头文件、`sdkconfig`、`libbt.a` 必须一起换。

**许可证（逐类）**：

| 内容 | 许可证 | 说明 |
| --- | --- | --- |
| esp-idf 组件的**编译产物**（`libesp_*.a` / `libfreertos.a` / `liblwip.a` / `libbt.a` / `libwpa_supplicant.a` / `libmbed*.a` / …） | **Apache-2.0**（源码许可） | FreeRTOS 内核 MIT、lwIP BSD、Bluedroid Apache-2.0，都被 Apache-2.0 的 IDF 组件树一起编 |
| 闭源射频 blob（`libnet80211.a` / `libpp.a` / `libcoexist.a` / `libcore.a` / `libespnow.a` / `libwapi.a` / `libsmartconfig.a` / `libphy.a` / `libble_app.a` / `libieee802154.a` / `libbtbb.a`） | **Espressif 专有（仅可链接到 ESP 芯片）** | 不逆向、不修改 |
| `ld/*.ld` | **Apache-2.0** | 文件头 `SPDX-License-Identifier: Apache-2.0` |
| `include/**`（esp-idf / lwIP / BT 头文件） | **Apache-2.0** | 逐份文件头声明 |
| `include/zl-libc/**` | **MIT OR Apache-2.0**（本仓库） | 本仓库自写的 freestanding 声明头 |
| `sdkconfig` | Apache-2.0（IDF 的 Kconfig 输出） | 构建配置，不是代码 |
| `src/zl_esp_*.c` | **MIT OR Apache-2.0**（本仓库） | 见 §5 |
| `src/vectors.S` | **Apache-2.0**（esp-idf 的 `components/riscv/vectors.S`） | 见 §5 的**一行**改动 |

### 2.3 Thread（OpenThread）/ Zigbee：取证 → **Zigbee 已入库并真板验证；Thread 缺头阻塞**

用户要求里这两族是"**只做可行性，不保证能编**"。下面是取证结果 —— 结论是
**能做（预编译库齐全）**，但有**两个前置条件**（体积、运行时模型）本轮没做。

**① OpenThread：有预编译库，而且**连 ESP port 层一起**编进去了**

| 文件 | 字节 | SHA-256 |
| --- | --- | --- |
| `esp32c6/lib/libopenthread.a` | 7342364 | `8b97b414cc547abdf999095a1fc26c053c6ce5c272703f338b5ae1ae64e80a2a` |

`llvm-nm` 逐对象核过（289 个成员）：

* **协议栈本体在**：`otInstanceInitSingle` / `otIp6SetEnabled` / `otLinkSetEnabled` /
  `otThreadSetEnabled` / `otPlatRadioEnable`；
* **ESP 移植层也在**（这是关键 —— 否则就要自己编 IDF 的 `components/openthread/src/*.c`）：
  `esp_openthread_init` / `esp_openthread_launch_mainloop` / `esp_openthread_lock_acquire` /
  `esp_openthread_netif_glue_init`；
* **头文件**：同一 commit 的 `openthread/include` 与 `openthread/openthread/include`
  （97 个文件）**已经在 `incdirs.txt` 的搜索顺序里**，本轮另外把它们的 `#include` 闭包
  也走了一遍（`tools/fetch-idf-includes.py`），缺的头已补齐。

**② Zigbee（esp-zigbee-sdk / ZBOSS）：也有预编译库**

| 文件 | 字节 | SHA-256 |
| --- | --- | --- |
| `esp32c6/lib/libesp_zb_api_zczr.a` | 1011256 | `9f9489b1e2e11a37581eb5ecb1b71cf3b2a376d1983acb13f7ed7faafa4ad03c` |
| `esp32c6/lib/libzboss_stack.zczr.a` | 5885102 | `9b262f288642d67fb2ae1ee6e19c8eb436e14ed39394208645d448a41432aeb2` |
| `esp32c6/lib/libzboss_port.a` | 108106 | `5095b5bbd9d1f5708b9e8d98c8adaea2522698e97f2c1734507ccda3a6b27e45` |

（同一套还有 `libesp_zb_api_ed.a` 980298 / `libesp_zb_api_gpd.a` 13408 /
`libesp_zb_cli_command.a` 463978 / `libzboss_stack.ed.a` 4357466 /
`libzboss_stack.gpd.a` 668728 —— 按设备角色分档，本轮只核了 zczr 这一档的符号。）

* **API 在**：`esp_zb_init` / `esp_zb_start` / `esp_zb_zcl_attr_list_create` /
  `esp_zb_zcl_cluster_list_create`；平台层 `esp_zb_platform_config`;
* **协议栈在**：`libzboss_stack.zczr.a` 里有 **1713 个** `zb_*` 符号；
* **头文件**：`espressif__esp-zigbee-lib/include`（`esp_zigbee_core.h` /
  `esp_zigbee_endpoint.h` / `esp_zigbee_attribute.h` / `esp_zigbee_cluster.h` / `aps/` /
  `bdb/` / `cli/`）也在同一 commit 的 include 树里。

**两个前置条件现在是这个状态**（2026-10-21 更新）：

1. **体积：已解决。** `[boot.idf.partition.factory]` 从出厂的 1 MiB 扩到
   **0x1D0000（1900544 B）**，后面接 `zb_fct`（0x1E0000/0x10000）与 `zb_storage`
   （0x1F0000/0x10000），随 `zl flash --partition-table auto` 一起烧（真板验证过，
   与 `gen_esp32part.py` 逐字节相同）。Zigbee 的镜像真板实测 **542656 B**（含三份 ZBOSS
   归档 + 802.15.4 驱动），离分区上限还有 1.3 MB 余量。
2. **运行时模型：已定。** 两个协议栈的 `start` 都不自己转：`esp_zb_start(false)` 是
   "编好了就返回"（`esp_zigbee_core.h:648` 的原文），`esp_openthread_launch_mainloop()` 才是
   "进去不回来"。形状统一成：**芯片包内部 `xTaskCreate` 一个任务**跑协议栈心跳，
   `zl_zigbee_start_coordinator()` / `zl_thread_start()` **有界等待后返回**，把主循环还给 ZL 的 `main`。

**③ Zigbee（ZBOSS）：已入库、已接线；真板 `role=coordinator` 通过（2026-10-21）**

三份归档（`libesp_zb_api_zczr.a` / `libzboss_stack.zczr.a` / `libzboss_port.a`）+ 两棵头文件树
（`include/espressif__esp-zigbee-lib/include/` 与 `include/espressif__esp-zboss-lib/include/`）
都在同一个 pinned ref 下；`idf.toml` 的 `libs_zigbee` 还带上了 `libieee802154.a` + `libbtbb.a`
（ZBOSS 的 MAC 传输层直接调 `esp_ieee802154_*`，逐份 `llvm-nm` 核过 `zb_esp_mac.c.obj` 的未定义符号）。
实现落在芯片包 `zigbee.c`。**真板状态（2026-10-21，已通过）**：镜像 542656 B
（`readbackChecked=true`），分区表 5 条，串口原文（115200 8N1）：

```text
I (73) boot:  2 factory          factory app      00 00 00010000 001d0000
I (81) boot:  3 zb_fct           Unknown data     01 81 001e0000 00010000
I (88) boot:  4 zb_storage       Unknown data     01 81 001f0000 00010000
...
[zb] 占位 fd=0（ZBOSS 的事件 fd 会是下一个）
[zb] esp_zb_platform_config 返回 0
[zb] esp_zb_init 返回（协议栈初始化完成）
[zb] 栈已起（esp_zb_start 返回 0，main loop 在这个任务里跑）
[zb] 协议栈已起（ZDO_SIGNAL_SKIP_STARTUP）⇒ 发起 BDB 建网
[zb] role=coordinator pan=0x10dc channel=25 short=0x0000
```

路上修掉的四个真问题（都有证据）：
   ① **eventfd 必须是 >0 的 fd**：ZBOSS 的 `zb_esp_init()` 断言 `eventfd() > 0`，而我们的
      构建没有 IDF 的启动序列（控制台不走 VFS）⇒ eventfd 拿到 0 ⇒ 断言；`zigbee.c` 先
      注册 eventfd 的 VFS 并**占住 fd 0**（`zl_zigbee_reserve_fd0`）解决；
   ② **断言消息本身打不出来**：`libnewlib.a` 的 `__assert_func` 走 `fprintf(stderr, …)`，
      而本构建没有 stderr 的 VFS ⇒ 它在打印时自己 `Load access fault`；`zigbee.c` 自己
      实现 `__assert_func`（用自己的 printf 打 `file:line expr` ＋ 返回地址，再 `abort()`）；
   ③ **rust-lld 的 `--gc-sections` 会吃掉只被 section symbol 引用的只读段**：同一个
      `zb_storage` 标签，`--gc-sections` 时指针被解析成 `0x42072F0C`（路径串中间），
      KEEP 之后是 `0x42072F60`（正确）。修法 = `tools/gen-idf-app-ld.py` 的
      `KEEP_SECTIONS`（只对 C6、只匹配那一个段；四个既有镜像逐字节不变，已复核）；
   ④ **分区表缺 `zb_fct`**（上一轮"查不完"的那一条，本轮定位）：`zb_osif_nvram_init()`
      做**两次** `find_first(1, 0x81, …)` —— 先 `zb_storage`（`0x42072FB4`）、后 `zb_fct`
      （`0x42076C14`），**两次失败共用一个 `.L13` 断言块**（`0x42069670`）⇒ 返回地址都是
      `0x42069680`，靠 RA 反查区分不了。真板打点（`zigbee.c` 的 `zl_zb_probe`，在
      `__assert_func` 里失败那一刻打）显示 `heap_free=418508`、`malloc(0x14)` 成功、
      `by_name=0x4087cf18`（`zb_storage` **非 NULL**）⇒ 失败的只能是第二次。补上
      `zb_fct`（data/0x81，0x1E0000/0x10000）后 `esp_zb_init()` 直接返回。
      另外 `zigbee.c` 的 `esp_vfs_read/write` 按归档真实 ABI 改成
      `(int *errno_slot, int fd, …)` + `__errno()`（与 `thread.c` 同一形态）。

完整串口、三次运行（新建 / 沿用 NVRAM）的对照与反汇编证据见
`examples/zigbee-c6/README.md` §4。

**ZBOSS 的串口控制台没有接**（如实登记）：`zb_esp_osif_serial.c.obj` 的 `zb_osif_serial_init`
会调 `open` / `setvbuf` / `zb_esp_uart_init`，而 `zb_esp_uart_init` 又要 ESP 的 `driver` 组件
（`uart_driver_install` / `uart_param_config` / `uart_set_pin` / `uart_read_bytes` /
`uart_write_bytes`）—— **那份 `libdriver.a` 不在 Arduino 发布的归档里**（逐份核过 `lib/`）。
`zigbee.c` 对这组符号给了**点名停机**的替身（真走到 ZBOSS CLI 就停在 `zl_panic` 上），
建网本身不经过它。同文件里 `read` / `write` 是**真实现**（转 `esp_vfs_read` / `esp_vfs_write`，
ZBOSS 的 eventfd 靠它们），`setvbuf` 是无操作（本仓库 stdio 无缓冲）。

**④ Thread（OpenThread）：已接线、真板 `role=leader` 通过（串口原文见 `examples/thread-c6/README.md` §4）**

`lib/libopenthread.a`（7342364 B，`8b97b414…`）里协议栈 + ESP port 层都齐
（`esp_openthread_init` / `esp_openthread_launch_mainloop` / `esp_openthread_platform_init` /
`otPlat*` 91 个平台钩子全在，逐份 `llvm-nm` 核过）。`esp_openthread.h:9` →
`esp_openthread_types.h:13-20` 无条件 include 五个头，**上一轮已入库**：

**2026-10-21 复核（本轮的硬结论）：这 5 个头现在与归档同 ref、逐字节相同。**
上一轮它们是从 esp-idf **v5.1.4 tag**（`d7b0a45`）借的；本轮改成从归档自己的
`esp32-arduino-libs@1a029d5` 的 `esp32c6/include/` 取同名文件（该目录就是这套归档的
include 树），逐份 SHA-256 对账：

| 本包路径 | 归档 ref 里的路径 | 字节 | SHA-256 |
| --- | --- | --- | --- |
| `include/driver/gpio.h` | `driver/gpio/include/driver/gpio.h` | 20276 | `081e67c08b77b1df99210d7dede1f2fd287c2ab08ef914aa54acdb29a037c2fd` |
| `include/driver/spi_master.h` | `driver/spi/include/driver/spi_master.h` | 23299 | `50123e2757ba697d6008ef897f0456640daedb793a9349d521c5f09c9ab5a84e` |
| `include/driver/spi_slave.h` | `driver/spi/include/driver/spi_slave.h` | 9714 | `d891ae52f548e8df6960ad1d0031714868473450738920c744f47cdbc137d266` |
| `include/driver/usb_serial_jtag.h` | `driver/usb_serial_jtag/include/driver/usb_serial_jtag.h` | 3460 | `b984a0f1a20d37c9cf92dd5deb43d5e6b3aa1b0314e33cd280b436addaf3d382` |
| `include/hal/include/hal/gpio_types.h` | `hal/include/hal/gpio_types.h` | 20304 | `deebc9615c8253a97be6b7d6f73faffce292a5ef0137a9d20fd23ef3c7e5de4a` |

取法（逐文件）：
`https://raw.githubusercontent.com/espressif/esp32-arduino-libs/1a029d52a9cbc5863b00d0316124d79be1de2922/esp32c6/include/<左列路径>`。
这 5 个头各自服务于：`esp_openthread_types.h:14`（`gpio.h`）、`:16`（`spi_master.h`：
`esp_openthread_spi_host_config_t` 里的 `spi_bus_config_t` / `spi_device_interface_config_t`）、
`:17`（`spi_slave.h`：`spi_slave_interface_config_t`）、`:19`（`usb_serial_jtag.h`：
`usb_serial_jtag_driver_config_t`）、`:18`（`gpio_types.h`：`gpio_num_t`，它也是
`esp_zb_uart_config_t` 的字段类型，Zigbee 侧同一份）。

> **只有 `driver/gpio.h` 之前不同**（v5.1.4 的 19752 B / `194db4a3…`）：把两份做 `diff -u`，
> 变化行**全部是注释与 SPDX 年份**（去掉注释行后其余 `+`/`-` 行 **0 条**）⇒
> 结构体 / 枚举 / 函数原型**逐字相同**，对 ABI 零影响。本轮已把这份换成归档字节，
> `zl build --rebuild` 后 Thread 镜像 SHA-256 **仍然是** `56c35b34…`（逐字节不变）。

**但"5 个头"并不够** —— 它们各自还有 include 闭包，本轮把缺的 **6 个**补齐了
（逐份字节数 / SHA-256 见本文件末尾那张表）：`esp_rom_gpio.h`（`driver/gpio.h:16`，
它再要 `soc/gpio_pins.h` —— 那一个仓库里原本就有）、`driver/gpio_etm.h`（`driver/gpio.h:17`）、
`driver/spi_common.h`（`driver/spi_master.h:13` / `driver/spi_slave.h:14`，它再要
`esp_ipc.h` 与 `intr_types.h`）、`hal/spi_types.h`（`driver/spi_master.h:11`）。
补齐之后 `esp_openthread.h` + `esp_openthread_lock.h` 才能编过一个翻译单元
（复现方式：`clang --target=riscv32-unknown-none-elf -fsyntax-only` + `incdirs.txt` 的 `-I`
顺序 + `-include sdkconfig.h`）。

**ABI 取证（逐字段对，两边都是指令原文）**：做法是①用本包的头文件把
`sizeof` / `offsetof` 编成 `.rodata` 常量、`llvm-objdump -s` 读出；②把归档里的
`esp_openthread_platform_init` / `esp_openthread_task_queue_init` /
`esp_openthread_netif_glue_init` 反汇编，看它**实际读的偏移**。六个字段全对上：

| 结构体字段 | 本包头文件算出的偏移 | 归档里的取值指令（原文） |
| --- | --- | --- |
| `sizeof(esp_openthread_platform_config_t)` | `0xd0` | `esp_openthread_platform_init`：`li a2, 0xd0` 后 `call memcpy` |
| `radio_config.radio_mode` | `0x0` | `lw a4, 0x0(a0)`（随后与 `2` 比较） |
| `host_config.host_connection_mode` | `0x70` | `lw a5, 0x70(a0)`（随后按 0..4 分派） |
| `port_config.storage_partition_name` | `0xc8` | `lw a0, 0xc8(s1)` 后 `call esp_openthread_set_storage_name` |
| `port_config.netif_queue_size` | `0xcc` | `esp_openthread_netif_glue.c.obj`：`lbu a0, 0xcc(s3)` |
| `port_config.task_queue_size` | `0xcd` | `esp_openthread_task_queue.c.obj`：`lbu a0, 0xcd(s0)` |

另有子结构尺寸可交叉验证：`sizeof(esp_openthread_radio_config_t) = 0x70`（正是
`host_config` 的偏移）、`sizeof(esp_openthread_host_connection_config_t) = 0x58`
（`0x70 + 0x58 = 0xc8` = `port_config` 的偏移）、`sizeof(esp_openthread_port_config_t) = 8`。

> **结论：传这个结构体进去不是赌博，这 5 个头也不是这次崩机的原因**（真板两次崩溃的
> 反查分别是 `esp_vfs_write` 与 `vsnprintf`，见 `examples/thread-c6/README.md` §4.1）。
> **若以后换归档**：重跑这两步（`thread.c` 的注释里留了同样的对照表），对不上就别硬上。

**运行期取证（真板，2026-10-21）**：`role=leader` 达成了，但路上两个崩溃都提供了
关于**这个构建的 libc / VFS ABI** 的硬事实，记在这里（都会影响别的链）：

1. **`esp_vfs_write` / `esp_vfs_read` / `esp_vfs_close` 的第一个实参是 errno 槽指针**
   （newlib retarget 形态 `(struct _reent *, int fd, …)`，`_reent` 的第 0 个字段就是
   `int _errno`），**不是** `int fd`。证据：`libvfs.a` 的 `vfs.c.obj` 里
   `esp_vfs_write` 的序言是 `mv s2, a0; mv a0, a1`，错误分支 `sw a5, 0x0(s2)` 把 errno
   写到 **a0 指向的 int**；`esp_vfs_read` / `esp_vfs_close` 同形。真板症状：按 3 实参
   传 `fd=1` ⇒ Store access fault，`MCAUSE=7`、`MTVAL=1`、`MEPC=esp_vfs_write+0x3e`、
   `RA=otTaskletsSignalPending+0x20`。`thread.c` 已按真实 ABI 声明并传 `__errno()`。
   ⚠ `zigbee.c` 的那对 `read`/`write` 还是 3 实参（本轮不动 Zigbee）⇒ 它一旦走到 eventfd
   就会以同样方式崩。
2. **本仓库的 printf 引擎原来不支持 `*` 宽度/精度**，而 OpenThread 的日志前缀是
   「%.*s%s: 」⇒ 精度实参被当成 `%s` 的字符串指针（`MTVAL=0xE` 的 Load access fault，
   `MEPC=vsnprintf+0x14c`）。修在 `src/zl_esp_libc.c`，但**用宏门 `ZL_LIBC_STAR_FORMAT`
   只编进声明了 `Thread` 的构建**（`crates/zl/src/main.rs` 加 `-D`）：这个文件是所有 IDF
   构建共用的，无条件改会让 WiFi / BLE / 802.15.4 / Zigbee 四个镜像变字节 —— 门控之后
   四个镜像逐字节不变（SHA-256 复核过）。

**运行时的类型边界（如实，不猜）**：`thread.c` 里的 `fd_set` 按 newlib 的形状给
（`long fds_bits[2]`，32 位下 8 字节）—— 它只被 `esp_openthread_mainloop_context_t` 用到，
而那个结构体**只在库内部**当局部变量，我们的代码不构造它 ⇒ 这个定义只要求"类型存在且与
newlib 同形"。真要用那个结构体，得按上面同样的方法核偏移。

**许可证（ZBOSS）**：`libzboss_*.a` / `libesp_zb_*.a` 与 `espressif__esp-zboss-lib/include/` 是
Espressif 随 `esp-zigbee-sdk` 发布的**预编译 ZBOSS 栈（专有许可：仅可链接到 ESP 芯片，
不得逆向/修改）** —— 与 .text 里那批闭源射频 blob 同一条限制，见 §2 的许可证表。
`libopenthread.a` 是 OpenThread（Apache-2.0）的编译产物。

## 3 为什么接管是"按程序事实"触发的

ESP32-C6 的芯片包有两条构建路：**裸机**（`examples/blink-c6`，入口是我们的 `Reset_Handler`，
外设全走 ROM）与 **esp-idf**（本目录，入口 `call_start_cpu0`，FreeRTOS/lwIP/esp_wifi/BT 全链
进来）。`trigger` 的含义：**程序声明了那几族外设**才接管。理由是一条硬约束：若"存在即接管"，
`blink-c6` 会因为链接脚本/入口换人而**逐字节改变**。写死这条规则之后，
`examples/blink-c6` 的 `app.espimage.bin` 与改动前**逐字节相同**（SHA-256
`8f0bd15428296e68f0d2f5d73e7d6a2c0b8efb1282c783b5a26957e7e5581830`，本机复核过）。

## 4 与 esp-idf 官方构建的**差异**（逐条，全部有真板/链接期证据）

1. **链接器**：`rust-lld`（`-flavor gnu -m elf32lriscv`），不是 GNU ld；`--no-relax`
   （向量表是 `j` 指令表，relaxation 会改写它）。
2. **`memory.ld` 的一行前置声明**：`_data_seg_org = ORIGIN(rtc_data_seg);` 挪到
   `REGION_ALIAS` 之后（rust-lld 逐份处理 `-T`，语义不变；C3 同一处理）。
3. **两个 `(NOLOAD)` dummy 段改成"显式起始地址"**：C6 的 irom/drom、iram/dram **同址**
   （0x42000020 / 0x40800000），rust-lld 判 NOLOAD 段与 `.flash.text`/`.iram0.text`
   "虚拟地址区间重叠"并报错。改法与逐字表达式见 `tools/gen-idf-app-ld.py` 的
   `DUMMY_REWRITES`（语义等价；C3 不重叠，**不改**）。
4. **不链 `esp32c6.rom.newlib-normal.ld`**（Arduino 列表里有）：它把 `printf` / `vprintf` /
   `vsnprintf` / `sprintf` / `snprintf` 钉到 ROM 的 newlib 实现上，**盖掉**本仓库自己的
   `src/zl_esp_libc.c`。真板实测：ROM 那份第一条格式化日志就 `Load access fault`
   （`lw a5, 100(s3)`，s3 = 0，MTVAL = 0x64）→ 复位。C3 的 `-T` 列表里本来就没有这一份。
5. **不链 `esp32c6.rom.spiflash.ld`**（Arduino 列表里也没有）：它把 `spi_flash_mmap` 钉到
   ROM 的旧实现，那套要求一组 IDF 的 `spi_flash` 组件才注册的内部回调
   （`spi_flash_mmap.c:197` 的 assert）。真板实测：`nvs_flash_init()` → 读分区表 → mmap →
   assert → 复位。所以 `src/zl_esp_flash.c` 提供**替身**（读进堆的快照），并从同一片段里
   **只**取三个符号（`spi_flash_disable_cache` / `restore_cache` / `cache_enabled`，
   见生成器的 `EXTRA_SYMBOLS`），因为写 flash 时必须关 cache、panic 路径要查 cache 状态。
6. **没有 `libspi_flash.a`**：这套归档里没有 spi_flash 的 API 层（逐份核过所有归档：
   只有 `libhal.a` 的 `spi_flash_hal*.c.obj`、`libesp_rom.a` 的 `esp_rom_spiflash.c.obj`、
   `libbootloader_support.a` 的 `bootloader_flash.c.obj`）。`src/zl_esp_flash.c` 补的正是
   这层（读/写/擦/`esp_flash_init_default_chip`/mmap 替身/panic 路径的 cache 查询）。
   **写路径跑在 IRAM 里**（关 cache 期间不能执行 flash 里的代码）。
7. **没有 newlib / libstdc++ / libgcc 归档**：`src/zl_esp_libc.c`（printf 家族 / errno /
   FILE 面 / `floor`）、`src/zl_esp_cxx.c`（异常人格 / `operator new,delete`）、
   `src/zl_esp_ctype.c`（`_ctype_` 表）补的是**链接期真正缺的符号**（判据：未定义符号 == 0）。
   内存原语与 64 位算术由 `esp32c6.rom.newlib.ld` / `esp32c6.rom.libgcc.ld` 指到 ROM。
8. **入口**：`ENTRY(call_start_cpu0)`（IDF 的启动函数，`IRAM_ATTR`），ZL 的 `main` 由
   `src/zl_esp_app.c` 的 `app_main()` 调用。
9. **镜像打包**：按**节**（`pack_esp_image_from_sections`，= esptool `elf2image` 缺省行为），
   不是按程序头 —— IDF 在 DROM 起始处有空洞，按程序头打会把空洞写进镜像。
10. **`trigger`**（见 §3）。

## 5 `src/` 里我们自己写的东西（与"编出来的"分开记）

| 文件 | 是什么 | 出处 |
| --- | --- | --- |
| `src/vectors.S` | esp-idf 的异常向量表 + trap 入口 | `espressif/esp-idf` **v5.1.4** 的 `components/riscv/vectors.S`（Apache-2.0），**唯一改动**是 `.section .exception_vectors.text, "ax"`（rust-lld 需要段标志；与 C3 那份逐字相同） |
| `src/zl_esp_libc.c` | freestanding libc 子集（printf 家族 / errno / FILE 面 / `localtime_r` / **`floor`** / 两个 lwIP+mesh 符号） | 本仓库自写；控制台只调芯片包的 `zl_console_write`（C6 的 UART 寄存器位域没有入库，不在这里直写） |
| `src/zl_esp_flash.c` | spi_flash 薄层 + `spi_flash_mmap` 替身 + cache 查询（IRAM 写路径） | 本仓库自写（ROM 原语之上） |
| `src/zl_esp_app.c` | `app_main` → ZL 的 `zl_main`，vfs console / coredump 空壳，启动横幅走 `zl_console_write` | 本仓库自写 |
| `src/zl_esp_cxx.c` | C++ 运行时最小入口（异常人格函数 / `operator new,delete` / `std::nothrow`） | 本仓库自写 |
| `src/zl_esp_ctype.c` | newlib 的 `_ctype_` 表（ASCII / C locale） | 本仓库自写（预编译的 `liblwip.a` 引用 `_ctype_`，逐份 `llvm-nm` 核过） |
| `include/zl-libc/**` | freestanding 声明头（`stdio.h` / `stdlib.h` / `string.h` / `errno.h` / `ctype.h` / `unistd.h` / `time.h` / `assert.h` / `inttypes.h` / `sys/` 下 9 个 / `machine/endian.h` / `reent.h`） | 本仓库自写；`sys/queue.h` 是 BSD 那几组宏的标准实现；`unistd.h`/`sys/fcntl.h`/`sys/ioctl.h`/`sys/select.h`/`sys/poll.h`/`ctype.h` 是 C6 新增（lwIP 的 `lwipopts.h` 要它们；数值照 newlib，**必须与预编译 `liblwip.a` 一致**） |

## 6 逐文件 SHA-256（复核：`shasum -a 256 <文件>`）

> 生成方式：`python3` 逐个文件 `sha256`（本表是**生成物**）。`include/` 部分是全部文件
> （本仓库自写的那批也逐份列出，便于区分"哪些是我们的"）。

### 6.1 `lib/`（46 份）

| 文件 | 字节 | SHA-256 |
| --- | --- | --- |
| `lib/libble_app.a` | 3114788 | `0307d96595a1ce9fd4102742d21e07961cfd1c589db2d8b9e759fc94b90232e8` |
| `lib/libbootloader_support.a` | 760902 | `b339c5e7463cfb51b85f19c5618b5523631e1eb6ed0f1efaa7f000c67aa678a3` |
| `lib/libbt.a` | 7310124 | `f81120de6b3cc8bc83a82b1d4cc4b45b442472a9bb0a57283e896b9afbd4389e` |
| `lib/libbtbb.a` | 17064 | `575038f1b9c2764d34f91335ec5fe9e94e0744e10598874b5f3f62805c22ead3` |
| `lib/libcoexist.a` | 88566 | `e002578dba8c609b98679bb9ba4b4b576736c7ce10df3b649bcb08531ea452bf` |
| `lib/libcore.a` | 3972 | `3433079a5fb36ef580e1777309a125d78b53f713b96015edf241d5d03ee83271` |
| `lib/libcxx.a` | 61762 | `da8138a1bf00059c81f5acb65ccb597eaa8421e6dcdd99121f12b1f939f08f3f` |
| `lib/libefuse.a` | 459638 | `7924d9adcf7b387173a63918ecfdc62887319baaec5b6e7d51d40f5581251e90` |
| `lib/libesp_app_format.a` | 14628 | `cc2753770f89948e7fd7dcfcd8da6caa27b3ead24f62371351e0573431afcbb8` |
| `lib/libesp_coex.a` | 40706 | `d005f65b6742f95a2280a89a7724836463ac63fc314e73a3370599a8039a80d9` |
| `lib/libesp_common.a` | 29150 | `21bd4db1f71839fe5b290dc3c88b3fc1bc8dfd72e421650dd341e2360ca0dd31` |
| `lib/libesp_event.a` | 198780 | `1f8477842c1704c884e3f69fee34fb2bc5d3f7541c0e60a2a5f5b613dce476ce` |
| `lib/libesp_hw_support.a` | 3290384 | `6bc8e5d2fa1dc908c3e0dfa34c0c0c919e8b4b7fe2dc6784a784dd112672f72f` |
| `lib/libesp_mm.a` | 169548 | `32a536c1ea48e73fe8dbf314701c9abea759ad86596b241a33c5d49edc82b984` |
| `lib/libesp_netif.a` | 697720 | `af6489662bcfba203a6b4faa58910f4ab7c601bf53a6d837e0f27f39e3b62a10` |
| `lib/libesp_partition.a` | 136812 | `62a29cdeb9c8f7d38ee6ec92a0e33fb214491bfc9f309e8892d409aae48f2fd9` |
| `lib/libesp_phy.a` | 151156 | `6b1587bee5981f367657b156fb1714ff34a94fac7f4741db41674cb9da08d352` |
| `lib/libesp_pm.a` | 142562 | `630c2ea7641f344b1d661ec7701643fb5c8356286320f3841870e3ef432db846` |
| `lib/libesp_ringbuf.a` | 216946 | `9cc5ac70007fb5bc9f5ba9e8d21b6b635021a75fc7310008a2d861a229207808` |
| `lib/libesp_rom.a` | 232986 | `a7dc123040934231d8fb5f9bc7cdeb7ca08ed97fbeb360296a988946678ec649` |
| `lib/libesp_system.a` | 882628 | `565e128abf59646c6fa281bc867a5394dfd80ed71d86e43cda7ad73200b429f7` |
| `lib/libesp_timer.a` | 223986 | `89b4c158f95fc660d43cc547f911f4d610cbb1cceb611bdc0406e449812b4d20` |
| `lib/libesp_wifi.a` | 404102 | `2b0d11ea784fa93a287263a9b5231ee9983bc1cc4adaa83284e3d13f022705bd` |
| `lib/libespnow.a` | 58986 | `700a2f8b159904e930a01c6a54e6e99bf40a6a9f0ac710920b78344308fa7f44` |
| `lib/libfreertos.a` | 1082428 | `c31a766e700e3d35f8ebc0d1f20fa05dadfd4480160bea9be4068ecc0fa32a92` |
| `lib/libhal.a` | 3361668 | `ebaa6389e4a1543cabaa0516e0df455e2d1df95d75227247e8c88809326b5646` |
| `lib/libheap.a` | 267416 | `2b95909fdcfba17e0f28968a8be428516eaa1189f0856620ae59e88bc574091c` |
| `lib/libieee802154.a` | 533112 | `e04668761cef5d0631b8554ea17c0b903cae9d07d317a7c458cb4685b38b534a` |
| `lib/liblog.a` | 105560 | `b2171b6b169975106404495b0e7ddc651d21f8716426310b41853b9deb9c603f` |
| `lib/liblwip.a` | 5800526 | `9831229f0639fd79843726d58c9e39342417675262d56e27ef81ec3535ac432f` |
| `lib/libmbedcrypto.a` | 7191636 | `515ce5ee541a5b2da025e0ccfda902053b2992702991f23097134a093b0dcd42` |
| `lib/libmbedtls.a` | 132234 | `8b0a1328b4c43f338cba6e9d59c2108f194782f68b1cdfd07011480215091ca3` |
| `lib/libmbedtls_2.a` | 2036266 | `827fdc074dc4e65b22732fe02510e660c38613cef093b656823f8d5ebd71c31e` |
| `lib/libmbedx509.a` | 1003250 | `5fa32df3f984f7824dc8b157f6bb2fea79ac70f01479676df6dba169b526c091` |
| `lib/libnet80211.a` | 1248810 | `b06054e8510e16b2a86cb96ba385bab681e1dc8c8873d71c2f3828e012118d2a` |
| `lib/libnewlib.a` | 471738 | `4cf06b36b675067ad8c0b118b843a1ab182eb8c0721b48d42526abfa068d3dec` |
| `lib/libnvs_flash.a` | 1831700 | `28d37efa921cffbca3eb173b378f6a269e7dba3ad5843c39c2431b714b64f9f8` |
| `lib/libphy.a` | 164608 | `057f877aa851bf5996966734b7947d3da9bfef3db3ad33f0fd07e050e65e5849` |
| `lib/libpp.a` | 813128 | `31cc31102a30672ad9b0fdbed4d7723856b176d43c14916e638f96de1aafe6f2` |
| `lib/libpthread.a` | 271482 | `a5dfaf74d05136d6a2dbb240faecb551d11263fb3d9850c897476b5a5fe40d26` |
| `lib/libriscv.a` | 29964 | `05cb7ba073ca774f942f99163883e097cd5b6eaf9a34edfd838cc6421681013a` |
| `lib/libsmartconfig.a` | 193392 | `4c0c31ed1680dc784fb43698ccb06fc80cf16ee26a9f47586a9db011d9babb77` |
| `lib/libsoc.a` | 223752 | `a33e8ac3e86dca688775176c6c385035fb53a0b6143c6e4a1f7b4c1cd1c76262` |
| `lib/libvfs.a` | 860934 | `f4cce72fc6e5d874e7271ef5c5e57c3812b2cfd6dd47047454280a18a9a86b9d` |
| `lib/libwapi.a` | 46634 | `5dabf2a75de4c48bf034d7c638006dd9cd20b029e1842a391af8e07731524252` |
| `lib/libwpa_supplicant.a` | 6709770 | `bd8ef5e45b1df3edd9660ad5e6e75d9adb461c993854b6bc162017d46faac5b5` |

### 6.2 `ld/`（17 份原件 + 1 份生成）

| 文件 | 字节 | SHA-256 |
| --- | --- | --- |
| `ld/esp32c6.peripherals.ld` | 2753 | `339918ffd8e5001b230e66d9f3077bfbcaf8bf7caf566808fc311fa8e447c164` |
| `ld/esp32c6.rom.api.ld` | 2476 | `e3a4c3e2acdf9fd4bddd403241b3ac8c11cf1e51b8402fe53ba24b4804cfb972` |
| `ld/esp32c6.rom.coexist.ld` | 1455 | `946755aa6c84eba9273ec4c62232270ad4daa82ed0aa456f52001d55fdcae6a5` |
| `ld/esp32c6.rom.heap.ld` | 2971 | `95954a0d0074c31c8c6692468594092dcc70034bcf3c9a742497e42a3031c856` |
| `ld/esp32c6.rom.ld` | 14464 | `b736715a3821d164b56c223106390277d641282fa364bf3d16e2c70d669f6306` |
| `ld/esp32c6.rom.libgcc.ld` | 2755 | `6f601e0d26b1c9e46160edab23fad21d73fe3a1a6e0deb616906604609a0c680` |
| `ld/esp32c6.rom.net80211.ld` | 2121 | `aab1470fc0e4f8b38640b11d164fa9069cebc5907fbe2db11f24872b62f2efd0` |
| `ld/esp32c6.rom.newlib-normal.ld` | 1039 | `95c7808be76b14fc1ac413c7e7ab28fa94a87bd0d15292dac756df3e04f992f4` |
| `ld/esp32c6.rom.newlib.ld` | 2300 | `e5dc1374b7e600e22483f01035c10db4b35e6c431e31f930bc98ce905d4bd126` |
| `ld/esp32c6.rom.phy.ld` | 7435 | `7332fd77b2aeb34d5d9881e86e26a7521f2b315b3ad4116082f92eb1b6a19f35` |
| `ld/esp32c6.rom.pp.ld` | 17552 | `e72b1ff2ef83cf5c40240221faccdfcb832e51dae7ddd59eb7c0d8c34ac59c38` |
| `ld/esp32c6.rom.rvfp.ld` | 2868 | `7c5b48ef3262078a12c742a2aaaa8a91468dd9345f88b2ee4cd16986a97c4264` |
| `ld/esp32c6.rom.spiflash.ld` | 5864 | `acceaf8c4fa4ea1cdb4e3fcfeee3576809546a0740fdc2e5a5270e10ad9014e2` |
| `ld/esp32c6.rom.version.ld` | 353 | `a1e3fff425d56236a07546a2fac04974b59ebedc93c399b58bf1936ff5f12bb0` |
| `ld/esp32c6.rom.wdt.ld` | 655 | `cabb2be9b5c1d52eaea83434a326976cd04f52e81946e88742bb843f9028360d` |
| `ld/memory.ld` | 4515 | `3340b5e272665bb7c28b139449a7907c5d29fde9df34efeb523983df4f5f78ee` |
| `ld/sections.ld` | 50876 | `68dcf270dc7905bd21d09051c98a916f853a6d62003c0ce536d84316e93a8da4` |
| `ld/zl-esp32c6-app.ld`（**生成物**，`tools/gen-idf-app-ld.py --chip esp32c6`） | 115090 | `3b4ee540ab2b877acfe4bfd4d1ab5602160958ca3554d8095e57b315576e41e3` |

### 6.3 `sdkconfig` 与生成物

| 文件 | 字节 | SHA-256 |
| --- | --- | --- |
| `sdkconfig` | 94909 | `97a8cb7e1aaf1a64bc65e1ddf6350a4ca31c036d556211297413e86a0df58dbe` |
| `sdkconfig.h`（**生成物**，`tools/gen-idf-sdkconfig.py --chip esp32c6`） | 56438 | `d53d8c6d68709d18cca4b0ff3cdb50e16518045c2751f869b55ced9b0a5454e3` |
| `incdirs.txt`（由同 commit 的 `esp32c6/flags/includes` 逐条转行） | 6432 | `c3439d6c9de47cfbf6a957b6955ef58fe1e110ba771415d2da641513ffb45f33` |

### 6.4 `src/`

| 文件 | 字节 | SHA-256 |
| --- | --- | --- |
| `src/vectors.S` | 10136 | `798c9fc58440893fa43e15bccb5ea22d1a2efc5708d8048343d34c2680035301` |
| `src/zl_esp_app.c` | 4314 | `710a6cc487967747614f03c5f966830d35d66525e8ab9a82b918bd5712ee9e40` |
| `src/zl_esp_ctype.c` | 2394 | `e0f78c1208cd3fb228c97f4bb67a64705b9ea48ad40f963530a1a80b52e2ef82` |
| `src/zl_esp_cxx.c` | 5346 | `dc3fa72eac7e1afecd2dde90a6dd4fd2f886d66c8f34991fe5b0de757264ab09` |
| `src/zl_esp_flash.c` | 16355 | `c16ff9439d34122bd5968cad3a93123906b7c567c58598af2d1a11e49a1377ed` |
| `src/zl_esp_libc.c` | 18123 | `cd710f975f84796bfe6a8cb2edd0b711c6d537c1f71a7bd34611df11f0097d61` |

### 6.5 `include/`（300 个文件，共 2900867 字节）

| 文件 | 字节 | SHA-256 |
| --- | --- | --- |
| `include/bt/controller/esp32c6/esp_bt_cfg.h` | 7711 | `08aa102ff6d4f402be9cfc5cfeed031dcc632d6a40f3e32f5a0b2870a4ea287f` |
| `include/bt/host/bluedroid/api/include/api/esp_bt_defs.h` | 9991 | `50102c0000a60d1907069f270edcdf115d3bb5ca5ec1408791e55998c5f4d0d4` |
| `include/bt/host/bluedroid/api/include/api/esp_bt_main.h` | 1873 | `cdaf6edd3efb99af2cb034d9e06ae1a7a0086f0755273a3ce838558d845c9f53` |
| `include/bt/host/bluedroid/api/include/api/esp_gap_ble_api.h` | 148605 | `8b7e72596ad8671326fd8eac69c5bc13b4b6de93459ca14310cf35c68f948fbb` |
| `include/bt/include/esp32c6/include/esp_bt.h` | 22872 | `85a891a97aa3cb279a2cb254dbcc40a9651d4e304b2041b89bf5d990bab0a1f4` |
| `include/bt/porting/npl/freertos/include/nimble/nimble_npl.h` | 4061 | `df5339222bdc8acf7e100a0bfdd43c08eb1030d54d8d87a1117b3a31fffbebe3` |
| `include/bt/porting/npl/freertos/include/nimble/nimble_npl_os.h` | 11403 | `4e5b833690f7361b4f1dd85f35bb0107523199fadd2d2b14d677d7b1e049ebe8` |
| `include/bt/porting/npl/freertos/include/nimble/npl_freertos.h` | 3664 | `bebe994cb019323321014a8d00177fec00754efa5118b6c401142807cc225ecb` |
| `include/driver/uart/include/driver/uart.h` | 31304 | `900ddaaa49aede0915c87f938d5ef4835be91705bb941f3a8d72c68771a0d122` |
| `include/esp_common/include/esp_assert.h` | 1599 | `9865cbe68baa22c458d3b1fa1ad34d12686d6b1e58f61b6cc10a5cb25e3c941b` |
| `include/esp_common/include/esp_attr.h` | 7572 | `3614d96c598b6c466ff2fd985a311ff67dea6af046df41c9166cd7149dec1b44` |
| `include/esp_common/include/esp_bit_defs.h` | 2515 | `7623c540e2b27a93f199869c948aad00db51e2015bd77f3ba2ae83520d5075a9` |
| `include/esp_common/include/esp_compiler.h` | 1822 | `23b2b2714dbc87aa22fe413bb1d4903697c1b1839707fe106196a943cc47ec4d` |
| `include/esp_common/include/esp_err.h` | 6733 | `c0a5e64703805b631d0eb15f402a2ee1e29a4ceca399178a0dcee4b5392aa92f` |
| `include/esp_common/include/esp_idf_version.h` | 1520 | `7292379c910b9220f72541a671fcb8a0e74ac3df8c63174c5b584805efe58d45` |
| `include/esp_common/include/esp_macros.h` | 4222 | `12a08d99349f31f21c89a28adb905140f6431e814cca7def193abecd0d2d09f2` |
| `include/esp_event/include/esp_event.h` | 24533 | `65a1951e5a683a33001a284bd36290099537605cb29f1ce7a1af9b53d5e16ad6` |
| `include/esp_event/include/esp_event_base.h` | 1378 | `c0a687d335c37b0605b94681859c3873395948642be4bcbdaf12682674cff88f` |
| `include/esp_hw_support/include/esp_cpu.h` | 17397 | `db18524940798e9b64296e85270528f453464c08b9c94c70b237b499884e67b5` |
| `include/esp_hw_support/include/esp_etm.h` | 5266 | `8a9b3d97e49e3e3469dc639d7cb8131f8548b873c5f4482ff364b7f157d0d4be` |
| `include/esp_hw_support/include/esp_interface.h` | 578 | `0d982214d16c8c1fd6ebc06a546c6c62fea02a8ff106f0be0131f1047e9aaf3e` |
| `include/esp_hw_support/include/esp_intr_alloc.h` | 13387 | `ae580510856ff94317271d0f6449c19e5169bb0cf2a5e95594b0b77d43431317` |
| `include/esp_hw_support/include/esp_random.h` | 1264 | `a3470536fdd67d540de5442bd91e12eb59093ecb8c75549a84f86426b537dd92` |
| `include/esp_hw_support/include/spinlock.h` | 5821 | `e6f2b76fcb8a913ab7b88d9263a64521a797322d242486c6fb720d29aa567693` |
| `include/esp_netif/include/esp_netif.h` | 35001 | `dd9afc0a9db37c8bed9e47f2ca0c4f3103f67f2c9256fcb49ccfccd16230d086` |
| `include/esp_netif/include/esp_netif_defaults.h` | 9125 | `b478b796c258188ea33b7fa93f1297469907bc5af5610a5334025a9aafc4da88` |
| `include/esp_netif/include/esp_netif_ip_addr.h` | 6154 | `864b8f37c8b7c8d9a602a96f1e02ad4d2c9c410ce7b5067654628d1e11bdb706` |
| `include/esp_netif/include/esp_netif_types.h` | 10314 | `db7811cf7540507fce1df726aeb1d70d45d4719ed2d7f171fc8557040fac0f35` |
| `include/esp_partition/include/esp_partition.h` | 22698 | `a215cf9ffb0a4a158f5ab7a57fd0ebc00c60e4171c04eaf1acd7d61e442ca182` |
| `include/esp_ringbuf/include/freertos/ringbuf.h` | 22993 | `24a09c4750745ca8fde220acb45ca3cebb0ed1876e2e657bfc5d8320eef79b27` |
| `include/esp_rom/include/esp32c6/rom/efuse.h` | 9138 | `3835fd99f97f0babbbb68a2756ffd9bf20b02747a1a687e99c2357700750a9ff` |
| `include/esp_rom/include/esp_rom_sys.h` | 3030 | `fdd5638d07eb3e157741cb1e9116cd7b6d2423c5a56d7db7643030ddc91c7d0d` |
| `include/esp_system/include/esp_system.h` | 3816 | `14f3a693da228c652d51d4e0018ab0b040c6b1d51fb19f7540497ad158d37898` |
| `include/esp_system/include/esp_task.h` | 2321 | `bbd10e6f0f92893d52218149f45fc2dedfd3ed1bcd80b91d54bf1a04ce4b4229` |
| `include/esp_timer/include/esp_timer.h` | 11959 | `8fbe9a2854699ccdbe4828267d350429c4f25e74445cdc4f48e14dda000b90db` |
| `include/esp_wifi/include/esp_private/esp_wifi_private.h` | 519 | `7f229f11a2440f03c4a1d82306680b0ae933753230c179573731c08ea2a7273c` |
| `include/esp_wifi/include/esp_private/esp_wifi_types_private.h` | 829 | `8b8e30038743328fd07c1763420e348e0ab0e2d6e69a13d8318d9ce84724c1c1` |
| `include/esp_wifi/include/esp_private/wifi_os_adapter.h` | 7819 | `5ce888a8d031d97446eb643c5bb77346453a30726c22060196784ed662671181` |
| `include/esp_wifi/include/esp_wifi.h` | 62445 | `f4458bb393ee9f48dc0080c51319eed89d4ad01495b7c4c1c7649233b81f3765` |
| `include/esp_wifi/include/esp_wifi_crypto_types.h` | 19071 | `9df00aafd381dcb3ea0254fbe5fd67c8c7058204bfa3d39b726a8a66555f28f0` |
| `include/esp_wifi/include/esp_wifi_default.h` | 4918 | `91b4d5168f0c027d78bfa969069bfadca1c1fcb9cba738146c9f1dd3f7e12cfb` |
| `include/esp_wifi/include/esp_wifi_he_types.h` | 15586 | `49ebdbad4f1244511956e4f514542a60e8d8c2808bb8c096f1c850d32ca3737a` |
| `include/esp_wifi/include/esp_wifi_types.h` | 61912 | `93d316d8cf39afe6ec4748f1aa0760c66e04955766d267cd4a771306283107c0` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/FreeRTOS.h` | 48287 | `23f2e6cfe55ab05c28fd73e0c065d51e2a5de56f18a3442bc19d4351d9b5802e` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/deprecated_definitions.h` | 7668 | `80616f89431b0dde70b88b68e86cf810253f1e17ca64d334572493972ce8e949` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/event_groups.h` | 34220 | `4f459f8aa39b39c9364b57fbbd4145fcd8809d9221a5cfd640e5456edea5084e` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/list.h` | 19483 | `4a556bfdc92e0950e684fefef983d139658e19229e70f8c947afa5cc10677661` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/mpu_wrappers.h` | 11279 | `e389678d4d7ca9ac2ef36b7739ac5a79bb93d972fc6a22af711a5cb83d225936` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/portable.h` | 9170 | `43da2bd0b06aada8b173dbe05d833db72fd78375cecd7cfef2361e46900bad94` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/projdefs.h` | 6570 | `412e0339f0de7ebe2f8a34fa07881580dc6803cb31bad3890a688740821ef1fc` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/queue.h` | 69307 | `0382923f7018ca7810fec4480c3694752c15ea00135533cf4702b95d855e37b3` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/semphr.h` | 51168 | `13cbe468d7f0effb3558adb40a4c5e5f29d3748b9994de2d6753c76329f62978` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/task.h` | 159157 | `a4b2b599340eaf7bf99602eb95e032d9dfbe78401e5ce9882ce7d7225c98d75c` |
| `include/freertos/FreeRTOS-Kernel/include/freertos/timers.h` | 63840 | `5a3f211d5c915134c6044e89b1ab9e2e0115c585cde8e915f6fe2f144d327b29` |
| `include/freertos/FreeRTOS-Kernel/portable/riscv/include/freertos/portmacro.h` | 18742 | `a42237351f2cb9dbd7232b2f27462f6a9afee7c7a1852d9529b3fb460decff9c` |
| `include/freertos/esp_additions/arch/riscv/include/freertos/FreeRTOSConfig_arch.h` | 2352 | `7422b6070fc6a6b52e420234cad163a0856551b6fbd7272c424a4124575ce0c0` |
| `include/freertos/esp_additions/include/freertos/FreeRTOSConfig.h` | 12443 | `096cd0943ee2129a386dee0935cae2af4bc60ba2d76f427b7bf55799b94f3f15` |
| `include/hal/esp32c6/include/hal/efuse_hal.h` | 1370 | `62538e1ea71a0c45d14ff7f32a411a422bf591dec956013f56b772b2b6179830` |
| `include/hal/esp32c6/include/hal/efuse_ll.h` | 5745 | `f969d244cfe79871d8a1a631dfdde7291a1d8c00eef95823d063764e52b054db` |
| `include/hal/include/hal/efuse_hal.h` | 1421 | `5db3080b25f943f7845b974ff1c353d420b0e93eb8bf408b36e36baae6bdde6b` |
| `include/hal/include/hal/uart_types.h` | 4977 | `444826852df19c1e5054c1415433f7a617a367b47651900f51f39d25cd0bd9e3` |
| `include/hal/platform_port/include/hal/assert.h` | 1305 | `f73649ccbbfbe21bac263d0229210c5af1cfe9fa650e4fd8ccc46d1acc65f236` |
| `include/hal/platform_port/include/hal/misc.h` | 3230 | `b7d8605dec920c4680dd79f3c80277ad7f13bd303f081e40935e97e670146a91` |
| `include/heap/include/esp_heap_caps.h` | 17567 | `f61d2ebff42665566e8999016c5d58b16b20556d2f38000ba2945f423cf6361f` |
| `include/heap/include/multi_heap.h` | 7203 | `b8c42c67baa3de64cd4c6646a87f7a657b4f6db8b12e62e925362247860cbcdb` |
| `include/ieee802154/include/esp_ieee802154.h` | 17468 | `7492ba2929a8b83347673736358b89b55cb1fc1d70d342d1fb8e1dbadc0b0f71` |
| `include/ieee802154/include/esp_ieee802154_types.h` | 3060 | `872d2be8d813fe840e5be66390075ba72939676a494b039de412cb2be70ddd24` |
| `include/log/include/esp_log.h` | 25197 | `1b947bc9d31d83284fe97f4da38bac980937bb8ed538f7297abb3e58523fe943` |
| `include/log/include/esp_log_internal.h` | 637 | `1fdb0cc2991233bc615d0ab352ce4e124bb6a1486bcd57bf4213c6e362d28357` |
| `include/lwip/include/apps/dhcpserver/dhcpserver.h` | 5598 | `3a9b01e5e1a8f8c65e011729ebcc29514c911b256f219f0c47e1d0f21c2fc3ae` |
| `include/lwip/include/apps/dhcpserver/dhcpserver_options.h` | 3747 | `3c7d119b12c093194f7d4a650508c4042856830084ebd338a5cf7d8b6a990c71` |
| `include/lwip/include/apps/esp_ping.h` | 3680 | `f7a4d0afe2f54a248ddecdcbbb13f965d4f341b77e9c0950be94f527d099a93f` |
| `include/lwip/include/apps/esp_sntp.h` | 9199 | `7bacd17b16eae914628d2a29a712ec9ecc3b6e9c165fe02290ff46eb116883a7` |
| `include/lwip/include/apps/ping/ping.h` | 2054 | `d0e83cdd8082e4ab52e54e5ede4042b25bb51b14e987c105c24d4cbe8bfbfc66` |
| `include/lwip/include/apps/ping/ping_sock.h` | 5284 | `00d2fe99a9d47c063764dad2a45e6df34370d0bebc7f73b7529eb986bdf04ffe` |
| `include/lwip/include/apps/sntp/sntp.h` | 503 | `6333e8654eeb62e970419701f6349733a59d766499a51ba659ecb71c5f5aa4a9` |
| `include/lwip/include/lwip/netdb.h` | 854 | `c7510a2d6b9bd68e25daf6171bbf7b8628837a2f9107c25c8ad95d265263c222` |
| `include/lwip/include/lwip/sockets.h` | 2510 | `23b635bda0556b42b65e866a4bd05b8c47e6680be3997bb0af674a4e0a22a186` |
| `include/lwip/lwip/src/include/compat/posix/arpa/inet.h` | 1556 | `8b3edc25121de40cd1c3338d5d68be93091f0713ee8a23eba9789f14d41e0f6d` |
| `include/lwip/lwip/src/include/compat/posix/net/if.h` | 1687 | `959824b6148b88cd19334b2e9a55b0ce3a5e27633e4ef23014d576ece1afbe82` |
| `include/lwip/lwip/src/include/compat/posix/netdb.h` | 1552 | `ec3cb99596ef6bf11b39870541bf6607a7cff6011cfef99bf5d53f2abed05948` |
| `include/lwip/lwip/src/include/compat/posix/sys/socket.h` | 1556 | `8b3edc25121de40cd1c3338d5d68be93091f0713ee8a23eba9789f14d41e0f6d` |
| `include/lwip/lwip/src/include/compat/stdc/errno.h` | 1557 | `9fdac7c52c9fe0cfdf50f96eae29c5f341a9afde5a56166d21500c656a8a0728` |
| `include/lwip/lwip/src/include/lwip/altcp.h` | 7333 | `6086d952391823fb22cbda72734383adceeb3717d0eb328056cd02d3c3bd784d` |
| `include/lwip/lwip/src/include/lwip/altcp_tcp.h` | 2649 | `6f9dc7980ddae21919af20ace2a55bb6031f8e50bd025c45abc14082c099aabd` |
| `include/lwip/lwip/src/include/lwip/altcp_tls.h` | 5395 | `78a12d5453b71ed0373c360d32db2f73f66841a5632daf42964634f56cd7f903` |
| `include/lwip/lwip/src/include/lwip/api.h` | 18077 | `d99a79864aad8bb9315552a29afd2f4ca54fc9fc6806cedfa5e80ad0a5c223f6` |
| `include/lwip/lwip/src/include/lwip/apps/altcp_proxyconnect.h` | 2764 | `c4b47d012ce46a6aa25d4038ecfe0844b0f3cdfe40e6234d622de298aa48ab13` |
| `include/lwip/lwip/src/include/lwip/apps/altcp_tls_mbedtls_opts.h` | 3903 | `13e6bb261635895c2c6b300fead1313bda9c84c9328d2df00050d99f3b458713` |
| `include/lwip/lwip/src/include/lwip/apps/fs.h` | 4327 | `78affa57845b484a28a6a42b1165e1ed2d6a0aac6a2ddfcc61aa8b3fdea2a9fd` |
| `include/lwip/lwip/src/include/lwip/apps/http_client.h` | 5945 | `5e8ed15fbb99f6924cffcc82784bcdeb15a7bea19cdd436f588f59be9ed57570` |
| `include/lwip/lwip/src/include/lwip/apps/httpd.h` | 10631 | `4a5c1213fe0fd2082a8aed3084f4d282b8c51c3c464d140306cdce0f21c30b9e` |
| `include/lwip/lwip/src/include/lwip/apps/httpd_opts.h` | 15659 | `d48790f7ea3e034f3726ba88d1b0729c195b7f3de98876426c7a7f9d099946b1` |
| `include/lwip/lwip/src/include/lwip/apps/lwiperf.h` | 3687 | `ac35572131e102c96feffba4bf2788b841f0d162cde1af3d9b7914e11540b9b9` |
| `include/lwip/lwip/src/include/lwip/apps/mdns.h` | 3914 | `b6da4c7c19cb41c992cef008fcb18172013e3c48cc9626d1935f30ce4c3670e6` |
| `include/lwip/lwip/src/include/lwip/apps/mdns_opts.h` | 2607 | `fce75c794c78180f5569140a177c450b685662d8e9c8486e6f1cdda9faaeac20` |
| `include/lwip/lwip/src/include/lwip/apps/mdns_priv.h` | 2589 | `57f3e8cbca3d403e47121621d74f6933ad8e9778d9df7d0a9ea1ee95bddf67fb` |
| `include/lwip/lwip/src/include/lwip/apps/mqtt.h` | 7317 | `b8082ebcd0583c7744772f088a8c676d70802da603c436c6e77d032cf5cee9e5` |
| `include/lwip/lwip/src/include/lwip/apps/mqtt_opts.h` | 2942 | `b8bb920a04472488f3fa1371cbb9c934bfead7cc8ba7f06316da4bdb2e354feb` |
| `include/lwip/lwip/src/include/lwip/apps/mqtt_priv.h` | 3233 | `e4903b34c12c941650045977e2629d41b1ca8407e48dc28d9ba36382825bb2d9` |
| `include/lwip/lwip/src/include/lwip/apps/netbiosns.h` | 1856 | `438a8e5cb80794959e0ebb0989a8d0615dc8d2d737fa97c231b10d4040e8f715` |
| `include/lwip/lwip/src/include/lwip/apps/netbiosns_opts.h` | 2447 | `c4dcff3906dc65cbe88d4fd6488f24a4eb1659d11fc7ec8cf7eef7eb3599b82c` |
| `include/lwip/lwip/src/include/lwip/apps/smtp.h` | 4537 | `61d670c0c914cc4d39f6c9e4661a1ac5e2b3cdfc45bb972b35cbf7ad3ea3d569` |
| `include/lwip/lwip/src/include/lwip/apps/smtp_opts.h` | 1796 | `fea7b6a8acfbd22add46be89bbad1e42ea4c41b255b21c576c7e519642b02275` |
| `include/lwip/lwip/src/include/lwip/apps/snmp.h` | 4693 | `dfe74dba15aee1f70c9268e981b901ba9985b56104c4d4af778771d7bfaae8c5` |
| `include/lwip/lwip/src/include/lwip/apps/snmp_core.h` | 14806 | `5f2f6c31d324406c2e3cc69a5d8262cb578065e70320f6dbb4046a9c34dcd8e7` |
| `include/lwip/lwip/src/include/lwip/apps/snmp_mib2.h` | 2930 | `dbc21ede7c6c4ac282b845aaf40961993a94b3ddb80a85e8aea66c9f6c5cae03` |
| `include/lwip/lwip/src/include/lwip/apps/snmp_opts.h` | 9613 | `fcd7d37a9418f6b25fc367ad1252c193a62915099b5bbc9f6693f0526d915bd4` |
| `include/lwip/lwip/src/include/lwip/apps/snmp_scalar.h` | 4516 | `f88ed96f2010bb383af723c50f8e0b93a9a5d566599ef0f35c11102124805c09` |
| `include/lwip/lwip/src/include/lwip/apps/snmp_snmpv2_framework.h` | 749 | `8397074e6d74aceb6430e077537eff4330f6c712d00647a13f2832093a7f9eeb` |
| `include/lwip/lwip/src/include/lwip/apps/snmp_snmpv2_usm.h` | 435 | `ddd777bac19a3f0c6823854f121e52e1c16a9f788540e1f172920b45a01713bc` |
| `include/lwip/lwip/src/include/lwip/apps/snmp_table.h` | 5510 | `1d0ef0508b2a00f55e6a90c27d484e526a2db5cde41c13b2aafcc6f2c8d7e25b` |
| `include/lwip/lwip/src/include/lwip/apps/snmp_threadsync.h` | 3799 | `cca3712f8a796bc481ca8be54c61407f5be5661acc10c95234ba4c31ef6a4996` |
| `include/lwip/lwip/src/include/lwip/apps/snmpv3.h` | 3902 | `7d1be4c7469ae8108d3657433f965c8884e66475178fee2a474fbbf01aee3fe0` |
| `include/lwip/lwip/src/include/lwip/apps/sntp.h` | 2865 | `6061cc0bc00e976d55d5bde9b098105ff2984e1fa3355cc622f807e5e6e1e1ea` |
| `include/lwip/lwip/src/include/lwip/apps/sntp_opts.h` | 8343 | `e19e34bbe7f97d3f626b5975d1182771683cec15957b3415d4d674ef9489ada8` |
| `include/lwip/lwip/src/include/lwip/apps/tftp_opts.h` | 2919 | `bc24f308f5d9b28afdfdcf1bc0e5d3f35a43029adf10325e866f6465b3bcfd10` |
| `include/lwip/lwip/src/include/lwip/apps/tftp_server.h` | 3211 | `9c3a52627aa8ef6980d244017c41d3a2d81ffafbba3cd3c71dfe649ccd953d31` |
| `include/lwip/lwip/src/include/lwip/arch.h` | 14035 | `38399a8b01aea37e087b73cc34d14199de6e50a62db45aa4e7172b6cc814f165` |
| `include/lwip/lwip/src/include/lwip/autoip.h` | 3484 | `92960cb246d41791ac2e9fee69055b406b9dae0c011614ab001ddf49466190db` |
| `include/lwip/lwip/src/include/lwip/debug.h` | 5087 | `23a140dd9efdf8ddb8fa3e97697f09670d8d23ea2f1b58f1b45ca639e0f6f515` |
| `include/lwip/lwip/src/include/lwip/def.h` | 5330 | `45174abaf6f7af5417185dee90954f1954c80278c2bb240b513d25cebf064826` |
| `include/lwip/lwip/src/include/lwip/dhcp.h` | 5671 | `352dfabf446bd2556b97bd48b7ea24689fa19cbfb180860c804877c8f2b896e3` |
| `include/lwip/lwip/src/include/lwip/dhcp6.h` | 3753 | `dbac3f610e3e76547691af73a667bd5fd6564a7fbfa5ac382ef77604938d4afa` |
| `include/lwip/lwip/src/include/lwip/dns.h` | 4912 | `82bcb81b09a71c1bfea621ff5b64c6748436d7fd66eed964c62cae3c0f19a9bc` |
| `include/lwip/lwip/src/include/lwip/err.h` | 3337 | `af26b573fc5c6a31877fdcde35e15382ac0c8b01f35af3f5a4429f9cf5dd323d` |
| `include/lwip/lwip/src/include/lwip/errno.h` | 9515 | `79dc6e03887ccf301e01a5129d1a732e21fb05308a8e38f04ada44e0928c075a` |
| `include/lwip/lwip/src/include/lwip/etharp.h` | 4034 | `c51191f03bc0229e1450a2d8c5f4f5faca27e55b5b1bea5bfa844f0af7e729b7` |
| `include/lwip/lwip/src/include/lwip/ethip6.h` | 2258 | `7a7e744ae373a720261be3651adaa0f35ff00ebb1bcf38e5330e371ddfd162b7` |
| `include/lwip/lwip/src/include/lwip/icmp.h` | 3793 | `84f63c9fbc6f6d66ef437f834279c25c20bfa78834eb0ee347c70377f7f8d8c8` |
| `include/lwip/lwip/src/include/lwip/icmp6.h` | 2596 | `f790cd444ecbe2e605b2f1a1deab3e6e9662ba6e87fd47b401912c5a118ee836` |
| `include/lwip/lwip/src/include/lwip/if_api.h` | 2494 | `6f6945cccbf0721180ddc7ff589d9f7b47f825ce62ae8b3cf6c186f5d2750822` |
| `include/lwip/lwip/src/include/lwip/igmp.h` | 4355 | `de409719975a9e81349d90ed6e09a8d832f12c216d6b9e42de580be9ff546daa` |
| `include/lwip/lwip/src/include/lwip/inet.h` | 6650 | `8504b019db37c6767f443b3e13006792129b8ac6dcce93658d439c8155369a6c` |
| `include/lwip/lwip/src/include/lwip/inet_chksum.h` | 3919 | `4f99b8325be79c66937a496576ee3ede1f67a44132be35b33582bf15dbb91207` |
| `include/lwip/lwip/src/include/lwip/init.h` | 3648 | `e02bebd88e7ea29f76256816822d3a272b6831a367a2f2efd4d1156b3fe3a49c` |
| `include/lwip/lwip/src/include/lwip/ip.h` | 14109 | `9589862a8cd3d22ad06ac291231d4b0335cb15e2d0e5bcbd1f870808d9f85828` |
| `include/lwip/lwip/src/include/lwip/ip4.h` | 4000 | `d15ed11a5551d6968d536f5bba63d53c95214668002b12342e6bcf3b840e612e` |
| `include/lwip/lwip/src/include/lwip/ip4_addr.h` | 9419 | `373faa87a644cedd25874acfbaeea0349b34448fc2dafa5d0853d945e46a6fe8` |
| `include/lwip/lwip/src/include/lwip/ip4_frag.h` | 3090 | `8b0bb67655cba6da8cddc360e655c711553ad35e6306dbae618637e80be9911c` |
| `include/lwip/lwip/src/include/lwip/ip4_napt.h` | 3153 | `7a3744222aebfd18b36e9bceb0bdf49a5280ae782dc2641fbff4a5e90dc86ea6` |
| `include/lwip/lwip/src/include/lwip/ip6.h` | 3433 | `7681c2948f700aa565c387ca20654f7322991ca15de7fd4e8f342a8ce44abe57` |
| `include/lwip/lwip/src/include/lwip/ip6_addr.h` | 18592 | `1dbc5e8ddd4c379303d4a3416f628063f0814814d365cc20dad5d89e0baa4070` |
| `include/lwip/lwip/src/include/lwip/ip6_frag.h` | 5637 | `3ab1bdb9220a3c87c8187fb26b1150cd03c4401b0a0c6db2ea4a22674141dd3b` |
| `include/lwip/lwip/src/include/lwip/ip6_zone.h` | 13802 | `951a5aeae08562dfc4a3bcc72de9952ac0045126a1cef9eedf9c6881ecb91a03` |
| `include/lwip/lwip/src/include/lwip/ip_addr.h` | 20354 | `ab93fddec9de74b9da21a90a787041cda89ce4ae77b4b0d9a3ef29bf7823efcc` |
| `include/lwip/lwip/src/include/lwip/lwip_napt.h` | 4488 | `88fce9396d90bdad776cfc0ebbe9b10ff3b721f8f850109bee60a7f72fe3cbbf` |
| `include/lwip/lwip/src/include/lwip/mem.h` | 2436 | `416f961f338a0cba460494ebfe2527b7cc1fc5c18f489711e66af7dd76b7a223` |
| `include/lwip/lwip/src/include/lwip/memp.h` | 5166 | `79dfd019219330cf08deb1360483eb7d1da7a1a7a304034ef65ad52feefba1ef` |
| `include/lwip/lwip/src/include/lwip/mld6.h` | 3547 | `00c0404c74f162df93ceadc13a49897bc6124f4ae6a9fe251969b45df7f8fe23` |
| `include/lwip/lwip/src/include/lwip/nd6.h` | 3170 | `79fa57b4bded6763d38f5e4fa56aa2fac8117bf76ffc69869e05357af88951d6` |
| `include/lwip/lwip/src/include/lwip/netbuf.h` | 4546 | `1aa92014d8919c5073b5123c92881e00b0c507ca485667ccdebbf31afa214ff3` |
| `include/lwip/lwip/src/include/lwip/netdb.h` | 5314 | `582518497fefd57cd1d227947965c71b1dc16846add471af0fddfbb461c7aca0` |
| `include/lwip/lwip/src/include/lwip/netif.h` | 26168 | `0ece9c9bc47919cf16cfdc02192f43d39524cc9ec4af5fcadd2ef3f2e7e06df7` |
| `include/lwip/lwip/src/include/lwip/netifapi.h` | 5602 | `2c087eac81246ac74e3ba2c3922de0612890587f0cca7c1360f379a57ab45518` |
| `include/lwip/lwip/src/include/lwip/opt.h` | 114302 | `a6c20e12b1ce399506dafc98910f0fe4a5626fca33d45e45145d0b189aeda112` |
| `include/lwip/lwip/src/include/lwip/pbuf.h` | 14494 | `c2397739f8ce7619cdb655b789c49b5be537b78787666508daabfd50bcb28475` |
| `include/lwip/lwip/src/include/lwip/priv/altcp_priv.h` | 6794 | `6ce0af146e7e6777f6cac44c7a90f84a5d8d3b864e1189f6fcffa03302b059e1` |
| `include/lwip/lwip/src/include/lwip/priv/api_msg.h` | 8950 | `e2458063868f0813bc26f41709bbf78d994760e72667b646b88f15e16e235f48` |
| `include/lwip/lwip/src/include/lwip/priv/mem_priv.h` | 3279 | `c90c9b64c8ea95c05d5b8b10d706acb53b6cc124166e8dd85b397698679f7920` |
| `include/lwip/lwip/src/include/lwip/priv/memp_priv.h` | 5339 | `37aff2894bbe25f1888e43b96be80f4c1a43a24867c0fc9aceb4093328682937` |
| `include/lwip/lwip/src/include/lwip/priv/memp_std.h` | 6772 | `86cdf1d80f2716a07011dc763e5fa614cd2b555382cb7d6750176116def67a0f` |
| `include/lwip/lwip/src/include/lwip/priv/nd6_priv.h` | 4238 | `0cd4756c17109d6d01c07ef35cbc527954a1cd926065432a715578590b8dfddb` |
| `include/lwip/lwip/src/include/lwip/priv/raw_priv.h` | 2495 | `0b2b019a55fab8eed89d668f13402778835117fe472464046472cd04b93c2bb2` |
| `include/lwip/lwip/src/include/lwip/priv/sockets_priv.h` | 5743 | `bd45590358b1a07481b7ddae7845e0d1c59bcf482ea48d9093638e0d11aafcc3` |
| `include/lwip/lwip/src/include/lwip/priv/tcp_priv.h` | 22541 | `880bed9da0bb6eedc3d7c32307b99eedc78c06259274588c0292bf593661fc20` |
| `include/lwip/lwip/src/include/lwip/priv/tcpip_priv.h` | 5827 | `aeb6e4ed4cb0833ca8007ef35c2dbfa75969bfbb6042df50ad698a7a56b12a16` |
| `include/lwip/lwip/src/include/lwip/prot/autoip.h` | 3447 | `d723fc0fe92ebb63ed6964c8ac47c8b14ffe2344e48013213b31117e6fa81d2f` |
| `include/lwip/lwip/src/include/lwip/prot/dhcp.h` | 6383 | `bc74edb6abff7b5182e04e2e588292401ecba3875bb6673156b026a5c391dbc4` |
| `include/lwip/lwip/src/include/lwip/prot/dhcp6.h` | 5361 | `72c645a6153694229ca535f044af2d1520ebc7860baa98121747218a08c2b74b` |
| `include/lwip/lwip/src/include/lwip/prot/dns.h` | 5367 | `34049c0f7f489aaec12d0589dc51ecfb24408dba422f605d8deb207c44d02b8f` |
| `include/lwip/lwip/src/include/lwip/prot/etharp.h` | 3878 | `55164c0d047f1279982fef9681491c8811f8482976aff7fab9b63a9a589ded76` |
| `include/lwip/lwip/src/include/lwip/prot/ethernet.h` | 3836 | `42fbc05a563d3ad242663b7d82601bbae6c6d9c16a6da5b35b51a02799206303` |
| `include/lwip/lwip/src/include/lwip/prot/iana.h` | 2894 | `745c2d70a5d4839e3df5a34f7e37b83bcc7fe58f39eba1d2f5e238242d74c878` |
| `include/lwip/lwip/src/include/lwip/prot/icmp.h` | 3249 | `931d46a3e775efcd6076263e23eb564b612913b7c11f7b5d009e94fefeb20f28` |
| `include/lwip/lwip/src/include/lwip/prot/icmp6.h` | 4982 | `a3fdc254460b9e2c45cbfb1ad2402c055b34b907a09fb5337a0f26e068302074` |
| `include/lwip/lwip/src/include/lwip/prot/ieee.h` | 3007 | `3cabc795b2c2e02b4ff44e130497f19b372348598f9ac6d5127ab1888370e187` |
| `include/lwip/lwip/src/include/lwip/prot/igmp.h` | 3003 | `9adb3a0b03feff302b057020aa860fd958f6ef4528225014c104bd4175ebdff7` |
| `include/lwip/lwip/src/include/lwip/prot/ip.h` | 2074 | `eb5371e5ac58467253d813bc58726e317f91abadb10336497de0d64645ec01cd` |
| `include/lwip/lwip/src/include/lwip/prot/ip4.h` | 4470 | `033570c0b7657f5475959f7b74d9e23c6f8e81498495d5b23d8c2eeb0640d7a7` |
| `include/lwip/lwip/src/include/lwip/prot/ip6.h` | 7160 | `c0514e97f153f2e5cf514e6f1f4350fd2cbcb7073ebc05495b436c638bd32109` |
| `include/lwip/lwip/src/include/lwip/prot/mld6.h` | 2407 | `9601cee67b48c4b7cadb75caf3d83c05f5409d367341af70af7e7e4f46f173f8` |
| `include/lwip/lwip/src/include/lwip/prot/nd6.h` | 8034 | `50cff239fdb433defe12f7e35c4f2964e42ad7bfeab15d3b274a59142c4d558e` |
| `include/lwip/lwip/src/include/lwip/prot/tcp.h` | 3639 | `db67bb5ea0517a8cd9e30ebf655743f69ce05e77ca6e4a113e8c60e69bd7c48a` |
| `include/lwip/lwip/src/include/lwip/prot/udp.h` | 2263 | `b56daa8ff1e8e52cdd4f720297f07af2a96feea254db86768e20e157d7ce2784` |
| `include/lwip/lwip/src/include/lwip/raw.h` | 5381 | `4485e6dddc930401193e380852ea7af121339fcc340114ba11b18b1e51c3440b` |
| `include/lwip/lwip/src/include/lwip/sio.h` | 4218 | `b6555ae90164d0b66e2772ec3444ebba0133927e4f47b512b570819b66912ce3` |
| `include/lwip/lwip/src/include/lwip/snmp.h` | 7579 | `1f90da65829c29545e9562ce5355d1799ea36cd901ed8ea9faa8e1ef3d7c2ece` |
| `include/lwip/lwip/src/include/lwip/sockets.h` | 25543 | `9f797297950f1d475a5a12b468621aac5894fb1e27439d1aeda4d5e810396ce8` |
| `include/lwip/lwip/src/include/lwip/stats.h` | 15542 | `4ed225b9c0b020f702dff8e6c1fbeaaa4e83f1c7f9b87b86d2a21871c2f587db` |
| `include/lwip/lwip/src/include/lwip/sys.h` | 20358 | `0c76dd816d1f256f3ee1e2f9d48ae22e62dba3de178e2f8ba73df7efce2b4302` |
| `include/lwip/lwip/src/include/lwip/tcp.h` | 19075 | `69b63770568ca06621c21813fc0f890914236b7509113121addac4e401ff3ea1` |
| `include/lwip/lwip/src/include/lwip/tcpbase.h` | 2654 | `cc99fcf9a85b548157dc0631922edf5ebac82c431d463683d10bfc584971a42e` |
| `include/lwip/lwip/src/include/lwip/tcpip.h` | 4188 | `0106c89a8ba1f1cb56019e395d5681bf5a37121885a1b3218e3bf547a1266aa4` |
| `include/lwip/lwip/src/include/lwip/timeouts.h` | 4146 | `f8db5c160d8587a39b9bb8a44603e20e6452f1b6926f65ff2eff1e4d25ba21af` |
| `include/lwip/lwip/src/include/lwip/udp.h` | 7859 | `843a5f8a6c1831396400f71d34089f3a85e8d9791a7fb7b52ac63f070f465c82` |
| `include/lwip/lwip/src/include/netif/bridgeif.h` | 5159 | `39d409d880187e2a7b372ddae2b1cfc004b88a0dd786dbe9070945420b8e42c8` |
| `include/lwip/lwip/src/include/netif/bridgeif_opts.h` | 3456 | `bc6e5f0677c621a5a8adb315e1cdb06210e1391efea6d308684103fd38edfe66` |
| `include/lwip/lwip/src/include/netif/etharp.h` | 137 | `2e1ab81eced65420cdee5940d2e547cae7b0fa70088f452692363676ecfc66dc` |
| `include/lwip/lwip/src/include/netif/ethernet.h` | 2889 | `1dd88263e583593e47f7c891680d67838287160551b8c06562c9feca1ddee443` |
| `include/lwip/lwip/src/include/netif/ieee802154.h` | 5338 | `02f21d8b3e143fa77d8fa3f0d3db9ac1683507436ab441a61d5012ddb6037699` |
| `include/lwip/lwip/src/include/netif/lowpan6.h` | 2921 | `538ac2429cedf9193b6538998f3ba5bdd003fbf0840fd03b46d4ad5bcfaa4c20` |
| `include/lwip/lwip/src/include/netif/lowpan6_ble.h` | 3114 | `fdc9f64632ec32ee2a577048d1ae5f64b1ffcb705e8ee505aefdb9232d8af4c9` |
| `include/lwip/lwip/src/include/netif/lowpan6_common.h` | 3112 | `eed0a8f45ea6e62ba4238d6bc139a1bef5fe625ec7527b52856fbf885c12f8ba` |
| `include/lwip/lwip/src/include/netif/lowpan6_opts.h` | 4267 | `8dc0426b3e382cc2d64cd7cb325c77180b9dd5c90508894674a4c6cb25614198` |
| `include/lwip/lwip/src/include/netif/ppp/ccp.h` | 4962 | `b6e681ffe6855a6772c6d0a9077f144676c30db0c9ec0ea461e816f7647d6d43` |
| `include/lwip/lwip/src/include/netif/ppp/chap-md5.h` | 1472 | `f67cd93664262575ded862c17bac7c1003e2eb690224b89ba2b0cdd221c2f725` |
| `include/lwip/lwip/src/include/netif/ppp/chap-new.h` | 6186 | `f7bfb4e194fedcd1e6d499320826ecca7f14add5170c8fb7d4832b8e831bc2ac` |
| `include/lwip/lwip/src/include/netif/ppp/chap_ms.h` | 1738 | `77316bd6366248a0d0715e19e231667c1564f3ef081dc3ba839cd673a5d4984e` |
| `include/lwip/lwip/src/include/netif/ppp/eap.h` | 5572 | `42589e98b4ff8470c0e9a1cecc45fa30e79e2c1c3452fc46e2a88b6ac617dfe8` |
| `include/lwip/lwip/src/include/netif/ppp/ecp.h` | 1998 | `4936fccc29a900ced5b67906f97f192ea634642b6a003605dc1cb40d65d011f6` |
| `include/lwip/lwip/src/include/netif/ppp/eui64.h` | 3052 | `fc79081c31fd7333b0e2b3cf61c870727a3b066d82482c894b02c81cdbf464c7` |
| `include/lwip/lwip/src/include/netif/ppp/fsm.h` | 6385 | `8751104f5cdeb3ace720744016431ee2d704983e8a94de7add0830e63dfdef0e` |
| `include/lwip/lwip/src/include/netif/ppp/ipcp.h` | 5082 | `60bb47d15951954c865393be49b64f6daecc966f7146aeee187530a111d9008a` |
| `include/lwip/lwip/src/include/netif/ppp/ipv6cp.h` | 7649 | `69de1cc233f9ec05312a6cd4d5b558d91d04e39626ad6f9e0fbc4ee61a5709d0` |
| `include/lwip/lwip/src/include/netif/ppp/lcp.h` | 6810 | `0278457347c50aeaa4636124d0265fb8064511f461de2b3ff7fa51e3dacb0345` |
| `include/lwip/lwip/src/include/netif/ppp/magic.h` | 4859 | `b19a254f135449982830685df31b948e0d5c7e44ac5875efc8d1a3ef20a3aff7` |
| `include/lwip/lwip/src/include/netif/ppp/mppe.h` | 6258 | `8dd28c994f67ca45b11586ecc195fabedd5d51efa0bd99872336d82886477c9f` |
| `include/lwip/lwip/src/include/netif/ppp/polarssl/arc4.h` | 2776 | `970bc9075bf7aef36f4a225ba8a3dcb89c16a1948016f3521ca4a7609b7ba284` |
| `include/lwip/lwip/src/include/netif/ppp/polarssl/des.h` | 3034 | `f0a3ea812ead16f7d8fba08115429b5bd7deed1d9ffc6dddf66ec44b1d95ef0a` |
| `include/lwip/lwip/src/include/netif/ppp/polarssl/md4.h` | 3132 | `d1982ff627c1176d03c60fa8ae307af09626a2655e08525a146019276edb9058` |
| `include/lwip/lwip/src/include/netif/ppp/polarssl/md5.h` | 3131 | `1962ff0d88f8a7efbb6c8592eb13154129cfc7012c8cc22be7981df35e3c8ba4` |
| `include/lwip/lwip/src/include/netif/ppp/polarssl/sha1.h` | 3163 | `2951ad6ae5b5797112ae1899cd814536c445334bf59cbd91bf5414db0613980d` |
| `include/lwip/lwip/src/include/netif/ppp/ppp.h` | 24950 | `58175d5f9fda4d88bdaab4f1da12da692dd9e732ee0c51d94319b3461edd01c2` |
| `include/lwip/lwip/src/include/netif/ppp/ppp_impl.h` | 24893 | `9a216f46049edfb333551cb4e7213ad537b0570c3211f0029b32bcd0c39cf62e` |
| `include/lwip/lwip/src/include/netif/ppp/ppp_opts.h` | 15533 | `ea99faa10a07d3e414696465ca06ba420c585cb9a683e20e8f3f24f80e03fe5c` |
| `include/lwip/lwip/src/include/netif/ppp/pppapi.h` | 4447 | `f1520293792605ad0f0c78c93a5907d478affbebea8d6be1b0f8a8bdc9c4b427` |
| `include/lwip/lwip/src/include/netif/ppp/pppcrypt.h` | 4637 | `954943c6c1286c707c0f1182428eb514dc8cf87a704a4e8f26a926553f260d58` |
| `include/lwip/lwip/src/include/netif/ppp/pppdebug.h` | 3229 | `fab025981023c13721fac50978c5416ce2c9a0f40db200ef78ce4cd36d3b9b63` |
| `include/lwip/lwip/src/include/netif/ppp/pppoe.h` | 7425 | `fb57591c5679950f4af58b17427271aa3554b9f8e49cc59d913f79de0bf07363` |
| `include/lwip/lwip/src/include/netif/ppp/pppol2tp.h` | 8864 | `ae9a819aaf816ae4ff25c35bddaf7c10654a54b95451b247fd5d2824229d3cf7` |
| `include/lwip/lwip/src/include/netif/ppp/pppos.h` | 4569 | `c225fffa8f85bc170992cef05d8d7350c86d2b3ae3d55951d71e35c9fcc2390d` |
| `include/lwip/lwip/src/include/netif/ppp/upap.h` | 4139 | `7cf555545ed20e7d7897ed935c6333e77d629b1862e4e2136df87ebebfcb3907` |
| `include/lwip/lwip/src/include/netif/ppp/vj.h` | 6358 | `d6c9da89224974d8486dfa0082ecca0d487715df65a37088db55e7e51c745a14` |
| `include/lwip/lwip/src/include/netif/slipif.h` | 3093 | `abd68f98455683a96feeb1d7b2f83aa62acbba23b63d7974bef26382342909e3` |
| `include/lwip/lwip/src/include/netif/zepif.h` | 2859 | `7b3a4c9094483c14eb3c4da651874aca325e3927fde02eb28e226040deef4714` |
| `include/lwip/port/esp32xx/include/arch/cc.h` | 2551 | `40cfc9fea3bf5e8fc355d3aeb962aefc4df25cca2820f3f089950823f73a2797` |
| `include/lwip/port/esp32xx/include/arch/perf.h` | 273 | `9da95162af48e78bf5b123348518808c29bac8bfa4a572c9b8defda2ebe70a77` |
| `include/lwip/port/esp32xx/include/arch/vfs_lwip.h` | 234 | `338908c1bce02ee22fe7b52cec9f950a9201bf98808ffc8173af18f8d3c61b30` |
| `include/lwip/port/esp32xx/include/sys/socket.h` | 521 | `b4404a178b7410df1ddc70ee77f653b6edf05e6adbc6c2a9a6e0682133585d06` |
| `include/lwip/port/freertos/include/arch/sys_arch.h` | 2806 | `54c5959b834c61b9b2b62af8ceeb9726ea0f4a9ad9c1a9662cf25cd37a9a28b2` |
| `include/lwip/port/include/arpa/inet.h` | 201 | `af87d0ef74334f2699265adae6da9a5004c5033927d5ad760ac3ad6dc447b619` |
| `include/lwip/port/include/debug/lwip_debug.h` | 435 | `66f2e4939db8a227b785a9fbcb4b12d4558637078a05e372096b7cf7438db17b` |
| `include/lwip/port/include/lwip_default_hooks.h` | 3047 | `b783cd3a6bbde4941a14ff53b42dd80c34b9a3d19282874be77856924e784957` |
| `include/lwip/port/include/lwipopts.h` | 49830 | `5b730b8cd69d6d534d376e86217cc8887c3c2743229048f977cc7f8f747003be` |
| `include/lwip/port/include/netdb.h` | 561 | `cb6a2dbc9e57269e5fdd13218b32fd8a568b4670c26915dc61a4550fc66312a0` |
| `include/lwip/port/include/netif/dhcp_state.h` | 478 | `0dbbedf0761f8ec5feec693d9daabb89175bfdeb13aff6c30ea36c77e98b4e41` |
| `include/lwip/port/include/netinet/in.h` | 248 | `4d848b3b6a8c15b8a85149c2f8a247d568f9c3cafb021182387757d95b6f6bb1` |
| `include/lwip/port/include/netinet/tcp.h` | 308 | `6d683f851f91014380352468bd8f3059c0471b9e5757f6a37939316a4829913e` |
| `include/lwip/port/include/sntp/sntp_get_set_time.h` | 1018 | `e9b3a852790d0b2bcbdd748ce4e3be6d8a23272132e3ae05502e2e987877eec1` |
| `include/lwip/port/include/sockets_ext.h` | 617 | `e6e36e1e1df942c652a828f96bf369d6a8c9e67329b388b299b6ef0e4f9c0c96` |
| `include/newlib/platform_include/assert.h` | 1367 | `c0579173e9274566b2c0aaecaa33230f4e8d6147eac224035d83a3dcb9b46309` |
| `include/newlib/platform_include/errno.h` | 663 | `5f5df04eb73edaeeec282b46c365ef0e73646cbcd61e7059c710c011360b6093` |
| `include/newlib/platform_include/esp_newlib.h` | 1382 | `d910275e4c1ccb4d85c5cb848586be7b9c756081d02a8590a5bdc85d75d598e9` |
| `include/newlib/platform_include/net/if.h` | 934 | `beaf66b541fc6ec09ad18535bd7f90fe7e080f8887ce6c466b55bac95196bf32` |
| `include/newlib/platform_include/sys/ioctl.h` | 243 | `e1af218b14d484c6a53a118d078211bca510162ea5d480884054cdb520e65522` |
| `include/newlib/platform_include/sys/poll.h` | 1466 | `ef3949eb6a7d7bf9fdbf8b078fd5f6419d5457e15e2e94b736e03178765b77ef` |
| `include/newlib/platform_include/sys/reent.h` | 485 | `d8164754801f93cffd381fc8d7b5cca2881f96728d6f44efc02056ca29a1904a` |
| `include/newlib/platform_include/sys/select.h` | 1213 | `d4a7d6c2c5ee030ea853dd0dd4a20aa3e5ce40df24e0a1a58c5ed6f81eebc34e` |
| `include/newlib/platform_include/sys/time.h` | 844 | `39b2e863df993cc241e2834b438208542d7c3e0b26a6cd235bb9462035d5b655` |
| `include/nvs_flash/include/nvs.h` | 34135 | `56cbbea9a4bf1e812a8ae93b6ca2e842fb5b8a9249e14bc0bd3f499adcac48f0` |
| `include/nvs_flash/include/nvs_flash.h` | 10286 | `8035ade893c584923415a825ca72cd36031b57cac1247d85251d5916fa73135a` |
| `include/riscv/include/riscv/csr.h` | 8382 | `dc9cecb40c0e3a2c063d59ad2c9a8dfc0723ed560a2d339c149d1ad83fdb6f4d` |
| `include/riscv/include/riscv/encoding.h` | 7554 | `9b6b7e35f76ef7cda7b1de6541995b6d477cb275b40d90e4b1ac89065f9f67d2` |
| `include/riscv/include/riscv/interrupt.h` | 3625 | `c17e27a088bfd67b1c798cec9301295bdad0fb339925ab2af2611b6efe5a0263` |
| `include/riscv/include/riscv/rv_utils.h` | 7998 | `0aea139bbb63fda20ccad3644ef24dfde8bc03c52671465b845531daf5cb3c01` |
| `include/riscv/include/riscv/rvruntime-frames.h` | 4321 | `7e9025f98e7f59ffcae77283f3a8839b7838e9f062ebafc1a9e0b6b38c0a2575` |
| `include/soc/esp32c6/include/soc/assist_debug_reg.h` | 43167 | `3793b354ce2bda33159deb768a6cd7938f2185dc2a92763bc426ea78d3dd49d2` |
| `include/soc/esp32c6/include/soc/clk_tree_defs.h` | 21336 | `f462bcbd4cf48b6a12ae2085d4dd25bbe3629cc41354352931e3aadc9dcb7dab` |
| `include/soc/esp32c6/include/soc/efuse_defs.h` | 271 | `845665f77bc84b6a663b6711c43333b9b8d9f0c302dc6bd0ced431811bfacc02` |
| `include/soc/esp32c6/include/soc/efuse_reg.h` | 113758 | `10468104e9320f062bbc910d13a4da1380a5e1e0ce704c142c768df2f4230a24` |
| `include/soc/esp32c6/include/soc/efuse_struct.h` | 77216 | `5b87fa06c5aad630fc6dd528c21c3089fbf718d17e44bca0599f90c7e8050463` |
| `include/soc/esp32c6/include/soc/interrupt_matrix_reg.h` | 42788 | `163d89399c11be5963aef66563f0f3f434348d0d8a2046d3a4926204fa85bd03` |
| `include/soc/esp32c6/include/soc/interrupt_reg.h` | 742 | `a8307546da062fd57012ef9a428eedd2e5a3f21ddcf257a6c3856fded9788a46` |
| `include/soc/esp32c6/include/soc/intpri_reg.h` | 22152 | `c731b8f86d165986b44dafd58b8ce71e87af04a4474b2f8eb3804155adddd4dd` |
| `include/soc/esp32c6/include/soc/plic_reg.h` | 26978 | `ef55f5d4475f6b6015642c7a5f52d361463a0508f94d7d50579ff68fc51a15bf` |
| `include/soc/esp32c6/include/soc/reg_base.h` | 4332 | `66d8fd4956664338aea81be14def9508b9fb4ee0ef33f5a85685934ddbe2f3fb` |
| `include/soc/esp32c6/include/soc/reset_reasons.h` | 3223 | `07cc19e3840896c92ab3756167cbbf15248a237be180209c81dda0e8c8a9cdfd` |
| `include/soc/esp32c6/include/soc/soc.h` | 11842 | `fe12ab87ef1ffdf2f6f8adf6be474bee02a0dfd53cd83735f55a259b9c2b28c1` |
| `include/soc/esp32c6/include/soc/soc_caps.h` | 27507 | `a95f04d040f989f392513a3bd7aa02fed9d51a63039f6727ac65e771d078079c` |
| `include/soc/include/soc/efuse_periph.h` | 215 | `e35d06c5a73252173150bcc11a5d1bda67a2f5b7339a38d22f02076f52070363` |
| `include/zl-libc/assert.h` | 631 | `0310cdf64f34eb5843e959917f63d55c7d226efedd0d9dd993e82f19ff842e68` |
| `include/zl-libc/ctype.h` | 982 | `0c866d103499e5bcf9879bc9b2c3154d2bb0d8743e8a4f67ca84a836a5d0714e` |
| `include/zl-libc/errno.h` | 255 | `deb1eb414a15999724c29c7b91c069029f466eda8340273ed0b303184be63a15` |
| `include/zl-libc/inttypes.h` | 251 | `95a80c57ccea422b3dc5a9c4ed1eba884e039a84f8e47eb346f9dc16f3f28741` |
| `include/zl-libc/machine/endian.h` | 774 | `3c30eb1ca9ae0dc17c99cb4635317db79a2f2d89f357c9169b41ed5a1e2f786a` |
| `include/zl-libc/reent.h` | 199 | `0dc7bb4e189bac2ac932b01dda53a9c94557949122fd8b029f0d78d4810c8924` |
| `include/zl-libc/stdio.h` | 1339 | `14ef9c8c21b491e4ef9e533e69bf5b81abd721ea0cc97656a4c0b9a77cf13dcb` |
| `include/zl-libc/stdlib.h` | 516 | `595b0348e8e88bb6c613467663ac598657f7eb7ebccd82a1c1a7b77781a206a5` |
| `include/zl-libc/string.h` | 1101 | `ff4c8c34e06dbbc7b86fc790051c5673dd5e1af46905c7f1df6564874717a9ce` |
| `include/zl-libc/sys/fcntl.h` | 1126 | `d1fd63339d92bb2d4c670424863e1c5c8c4310d8ef4125edfbd66dc6480a6abe` |
| `include/zl-libc/sys/ioctl.h` | 1073 | `1e988b4802432b0cf917df5f116b5aba969aa13d394b7da88234d39a3f3cef5b` |
| `include/zl-libc/sys/param.h` | 617 | `909ff77dbc4ed990bc8bf46a7f5e6a394904e151b01e214a59eaf09758253787` |
| `include/zl-libc/sys/poll.h` | 448 | `77449f5a2c3324ada6792796f0599314bc88fcde321b88a3dc89aa6ae9059bed` |
| `include/zl-libc/sys/queue.h` | 10417 | `608df4d5a429673802c71be2449c74e0b10b5feb07fd01622c247cb7b4a6cb92` |
| `include/zl-libc/sys/reent.h` | 928 | `6aefbb2ffabe235eeac25a1fe5ff492c691ecc1ba7a2105e950b2dbabed65f67` |
| `include/zl-libc/sys/select.h` | 1329 | `b1d338808d45f82301533fff956a0c773bbd1de0ecda8ec9b9902e2854115ab7` |
| `include/zl-libc/sys/types.h` | 491 | `a1c8b91601ae95acf75af6b94041229f5b889a5614c0ab4997dd2aeb575a80c1` |
| `include/zl-libc/time.h` | 665 | `c51ab51a8af4a7324058a4ff054910fc6faf8658efe1b0708bafe19ec41da22e` |
| `include/zl-libc/unistd.h` | 1015 | `066ab084c49debad5708b6dc075ca8b336ff9b80aa1e7ca3939d147e21d3c3ff` |

## Thread / Zigbee 归档与头文件（2026-10-21 授权联网取，pinned ref）

| 文件 | 大小 | SHA-256 | 来源 |
| --- | --- | --- | --- |
| `libopenthread.a` | 7342364 | `8b97b414cc547abdf999095a1fc26c053c6ce5c272703f338b5ae1ae64e80a2a` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libesp_zb_api_ed.a` | 980298 | `a79591c2f6906f2e98f5b7adaa21da206dca915d65e5c935137a1bc47f034a1d` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libesp_zb_api_ed.debug.a` | 1200382 | `259cc6d41456bc6dd33e2a92b288b6b4bdc3e79fcba4c6765784f6cf5d20c542` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libesp_zb_api_gpd.a` | 13408 | `7a986eb0e6c09d083d45ce342ebab07b5fa0aa7278cc4567687fa7e749f79ffb` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libesp_zb_api_zczr.a` | 1011256 | `9f9489b1e2e11a37581eb5ecb1b71cf3b2a376d1983acb13f7ed7faafa4ad03c` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libesp_zb_api_zczr.debug.a` | 1238540 | `a09b5837decea0bf391e54b74b39673cfb1cbbaab1c16eaa90679f01aab4a83c` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libesp_zb_cli_command.a` | 463978 | `2eb3e5f798f2f4582925a0a4a13e396ba78314e9f802264e2707a02571551d95` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libzboss_port.a` | 108106 | `5095b5bbd9d1f5708b9e8d98c8adaea2522698e97f2c1734507ccda3a6b27e45` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libzboss_port.debug.a` | 121482 | `af5366396d3fb3d536911676df490b3cb7dae2361e2fed99f7ff85d64ee5bb1f` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libzboss_stack.ed.a` | 4357466 | `82763b1f8d8dbbd3b57a82b5c027cd9b50ddac18b713fe3a3645c1b384289a25` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libzboss_stack.ed.debug.a` | 7404390 | `6b03113aea7017182a5ced34f0001e5bed52193ed40039e4ceee0f83298e5777` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libzboss_stack.gpd.a` | 668728 | `3a80603c10bb61df834ff6133713b4c6d97c817188eb70996d25b082d9187435` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libzboss_stack.zczr.a` | 5885102 | `9b262f288642d67fb2ae1ee6e19c8eb436e14ed39394208645d448a41432aeb2` | esp32-arduino-libs@（`esp32c6/lib/`）|
| `libzboss_stack.zczr.debug.a` | 10106854 | `38261141578d9bb27beecd2e75397e225f515ac289d7358980022a9a1f39e176` | esp32-arduino-libs@（`esp32c6/lib/`）|

> 头文件树 `include/openthread/` 与 `include/espressif__esp-zigbee-lib/` 同 ref。
> 许可证：OpenThread = Apache-2.0；**ZBOSS 专有（仅可链接 ESP 芯片）**。

### 头文件树 `include/espressif__esp-zboss-lib/include/`（107 份，共 4283678 字节）

> 与归档同 ref（`esp32-arduino-libs@1a029d5` 的 `esp32c6/include/espressif__esp-zboss-lib/include/`）。
> **许可证**：ZBOSS（Espressif 发布）**专有，仅可链接到 ESP 芯片**。

| 文件 | 字节 | SHA-256 |
| --- | --- | --- |
| `include/espressif__esp-zboss-lib/include/ha/zb_ha_config.h` | 2655 | `6f8f2a02339650d7904b9d131cf62d2268ce7e8beb7da65a5bb32f1fa49c72cf` |
| `include/espressif__esp-zboss-lib/include/ha/zb_ha_device_config.h` | 23267 | `a0df3a7ea5e95660a5dfd8dbe35410cb7e90e2f51ace2037236d918471d504a7` |
| `include/espressif__esp-zboss-lib/include/zb_address.h` | 20860 | `cca1d571ca6fa328daea39ded445ba4eec0800d378a9eb823ac750170ccc444c` |
| `include/espressif__esp-zboss-lib/include/zb_channel_page.h` | 20586 | `398643107976cf9ab6ecbf67186f0cd4dae808bb910f3faf2bf34221dcfb4979` |
| `include/espressif__esp-zboss-lib/include/zb_config.h` | 70144 | `d070ce0394a79d087b9cdeea5340bffb360057d1743dff12ebd2ee7a339d2f1c` |
| `include/espressif__esp-zboss-lib/include/zb_config_common.h` | 60628 | `b7c986a81fca58ee6a5c2331643acadb7d57f8180ef3ad5dfdc2bcb75886210b` |
| `include/espressif__esp-zboss-lib/include/zb_config_platform.h` | 6849 | `4f5be3b75213dc584ff343962f61aeab705a17c150eca0ec38ffddf9f2851b8e` |
| `include/espressif__esp-zboss-lib/include/zb_debug.h` | 8949 | `6e49e9fb993c7391bea3eba8d3af73a2875aaefe14c326388c8c48daa4b36ba8` |
| `include/espressif__esp-zboss-lib/include/zb_errors.h` | 7740 | `e0729ff435be86fee0c1eda3c2e4e36538c0730e407516333b4bf1c64d0e8ef9` |
| `include/espressif__esp-zboss-lib/include/zb_esp_sleep.h` | 1312 | `2d24bd0dfb8b5d5bc92d00ca0233fc19ff5f2396eae3cc31d8029c2811fda584` |
| `include/espressif__esp-zboss-lib/include/zb_ha.h` | 2097 | `a00ef17fc3382ff7c7077484e379522d020eaa43ba84131559cfebe212564a0e` |
| `include/espressif__esp-zboss-lib/include/zb_osif.h` | 29495 | `c7ae5f2f73742ad3009b9d2f677073eb30e7173f23bc2e4d90a99ed27e915ea6` |
| `include/espressif__esp-zboss-lib/include/zb_osif_platform.h` | 5681 | `50e815b8d31bec346bab96e049fb1b75fd0e585b8ca5789dbb06bf059ec51768` |
| `include/espressif__esp-zboss-lib/include/zb_pooled_list.h` | 33433 | `aef546b0b4526be06144dc46bfb2fb146a51d31fc65d0c4a14a7ddbc321b0a00` |
| `include/espressif__esp-zboss-lib/include/zb_ringbuffer.h` | 19737 | `e2d03e5d186938ecc65bb9d7c60088cf2c080339be5b9d5ddd78f9b222d0a75a` |
| `include/espressif__esp-zboss-lib/include/zb_scheduler.h` | 16642 | `09915214b532cf353cd781ec63ec52ac428a6adec3c3b53c29330a8a7db53e18` |
| `include/espressif__esp-zboss-lib/include/zb_time.h` | 5261 | `9dc92fb78e97a30bdb885a515a29044627693faf3a6ff270b4ef736674cbe58b` |
| `include/espressif__esp-zboss-lib/include/zb_trace.h` | 63714 | `e8290073d13cf27f0ddac4f07e754a4ced25344da25197336ba987d60d39ff8f` |
| `include/espressif__esp-zboss-lib/include/zb_types.h` | 51894 | `7edcced776e15a545fee9f4744e569571b20889ce4c5ea39625cb87706bb12cc` |
| `include/espressif__esp-zboss-lib/include/zb_vendor.h` | 3428 | `401db13b342d573c6c44b67c8b63fcbf388bd1b8f0eb98893bc9513d51b5a23b` |
| `include/espressif__esp-zboss-lib/include/zb_vendor_default.h` | 4384 | `c297610d60235924fa8bc00522a8d1d0ddc4e859e6fa6860f833fe3dde3b2323` |
| `include/espressif__esp-zboss-lib/include/zb_vendor_zgpd.h` | 3144 | `2caa50b3b1533586dce933e9953891f0eb07d68b73c042aa03506dbda81852d4` |
| `include/espressif__esp-zboss-lib/include/zb_version.h` | 2319 | `a97c48f9b55e2aab3b893172d4dfec3986588059bdc4275809a9612f5b9f8d59` |
| `include/espressif__esp-zboss-lib/include/zboss_api.h` | 63609 | `b22e411918e9d50980069cefc86d6c612ab9199efca1db3ecf87434ba334ac84` |
| `include/espressif__esp-zboss-lib/include/zboss_api_af.h` | 31930 | `1140e9da48bed6a7d8e81115451885465631f5d72b426fe65de5578e5f25bf08` |
| `include/espressif__esp-zboss-lib/include/zboss_api_aps.h` | 25900 | `43141316490bbac3336eb462c87b57c7fa46604fd6db73db035fee4ce218ff1c` |
| `include/espressif__esp-zboss-lib/include/zboss_api_aps_interpan.h` | 9204 | `2f0335ec2e33531a0689537baa9cd9efc086d865c1588cf86657c70134c55389` |
| `include/espressif__esp-zboss-lib/include/zboss_api_buf.h` | 23767 | `62ed9301b5aa11b0fce1c039aaa2f629bf81a76a9cb87fab86c232d075e95b34` |
| `include/espressif__esp-zboss-lib/include/zboss_api_core.h` | 17788 | `49adced4602885a6c71b05d6ac144ab0eec95030bf8dc8459c412e486c014c3d` |
| `include/espressif__esp-zboss-lib/include/zboss_api_internal.h` | 31268 | `c9ea06cf591a986ea7a72349ee601f8ddf5c9458493a2759bee69a695b6839e5` |
| `include/espressif__esp-zboss-lib/include/zboss_api_mm.h` | 5022 | `26dfb80d57940093523a5305ccf7621dc8a387d3a27187a465c56f03700d0b6c` |
| `include/espressif__esp-zboss-lib/include/zboss_api_nwk.h` | 35043 | `b40598d566f2f0126309206a268505bc44991e6208d134eef1eea5da49f2feee` |
| `include/espressif__esp-zboss-lib/include/zboss_api_tl.h` | 10841 | `db1338b25f4516f68fa79e955173c1df2ea33802597d80d09b899420f931d830` |
| `include/espressif__esp-zboss-lib/include/zboss_api_zcl.h` | 116869 | `6b2a9ce5c58ae24ce0a0f7690e5e5133faeb1a2cf6c036e59a7aa7ead46f75a6` |
| `include/espressif__esp-zboss-lib/include/zboss_api_zdo.h` | 122373 | `2a1686679467897324074f1d26d5d070a38723b57b262ca6fc268d8824df7389` |
| `include/espressif__esp-zboss-lib/include/zboss_api_zgp.h` | 91765 | `f610af6e5f5e3233c5c01c09a330963ae10b2eb8259f16bf1e7f64c0b1048351` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_alarms.h` | 18963 | `5b35e2ef78fd748cdddfe6d2f09efad1d8ef063aaac8379516ec67409f797d05` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_analog_input.h` | 37160 | `e9aba1d513a53c73dd545cbee434eccb6c1d852491720cb106a707895e0f587b` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_analog_value.h` | 28311 | `bd0bc327f2b7c5bc49d04a3369412f14eda9b98141572876dc9d95cab48153ba` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_basic.h` | 30724 | `eeed3d8af802c702446283c1360c724834551429f782cc414fd107a034afb691` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_binary_input.h` | 15017 | `ef834e1c6d1792edecde94df1ebc90992768c967ddbae7fa63385c78741dff26` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_calendar.h` | 59922 | `c778e9fbb2b113b057b2dd706b78438bf0a852754cf080e2aba9151f50dd7c72` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_carbon_dioxide_measurement.h` | 11156 | `156973dfd032bc2abb1c1519e9411b62606eb3063b6c504fb211328b79348fe2` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_color_control.h` | 209313 | `5156da7c2dbef4eac35482aac425174abef5763ae63beb12a5dbe031ddba4769` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_commands.h` | 138703 | `e3db0a989113abc956f5d93840b5b54aa6a7dfa8d0896af07721009ef1d2a7f0` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_common.h` | 118208 | `96cf4c558516c42dd810a250f13114c842dd48aa62d9f96e7b9987e04deda27a` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_config.h` | 4423 | `77f98e9318f170c76c561af8561674e85f94ef2a3c16cae446ed1fd621978f2e` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_control4_networking.h` | 27852 | `0c2d7f16265e8c2515df649c5687a7d8cc12c92a8f0d2ccde022a1a102ae66db` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_custom_cluster.h` | 26870 | `eb43f85032775106dd4a1a04025323977d0b7934680e1615254aa8dd80c5cb4b` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_cvc_commands.h` | 7357 | `25131a85bcdd282513090084069aca3aff6df6456879081d3afc3c13f29891bf` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_daily_schedule.h` | 34088 | `9bed147dc00aa3abc72ee7273d716ed5649d27f076d5e5c71ccbf8ac499fedd3` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_dehumidification_control.h` | 11565 | `32a73c63e02e4dd74d34d58b536772fe1c801523a527cd2c05480a76f515ca58` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_device_management.h` | 102070 | `81a71d8f5753e417bb3a4900d1b327e4e0e42abfaa35512e03a793827ef5406a` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_device_temp_config.h` | 19699 | `303c8a3039dc082e714ba98c8a4d299d06f7b9228ba0647fc9af4d5fa115c6d2` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_diagnostics.h` | 38508 | `66ef06f6349f7907c0682c3c8aa67ec6e558b7d1094fbdd36f977994ca10a524` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_door_lock.h` | 40795 | `5073b86d61a67263793370d479da78438023dcdf3ae87bec9b75be4db1cee6ea` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_drlc.h` | 38871 | `f2c2aa2e2d6ff70636d613642d39554ee148a5a72832c494d3d6bb9b20789e0a` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_el_measurement.h` | 61897 | `e6750fc5a47de16a0c14094aae3440791dd0045d6f9426b273eb3d3de1a1d7d4` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_en50523_appliance_events_and_alerts.h` | 23959 | `8bef7ebcc69ca48cc651f0aeb1f27c4fd386f00970d5ee9017eaf05e9ea5eaab` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_energy_mgmt.h` | 32825 | `484176f3cf51eb121a3b8d15edd088d2111434aa483466f230aeb72a1b514f3e` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_events.h` | 24037 | `34627d5be5dfbba27e1fea09bb853abd7bb280158ca5535af8af531e9c90993b` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_fan_control.h` | 7056 | `492196089c2ec40e803c67fcc56a739ac822b66b9ef942fe98298313f637fd47` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_groups.h` | 37681 | `546a12b1cf56487185e0ab6be1ddcd5b05535dc8270af3bff08c879dc7e2a92a` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_grpw_bed_sensor.h` | 3187 | `37b8ee09155a4cbeee87845c351de06df8a45f68e053f336d196ca63620f0b83` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_grpw_freq_agility.h` | 2516 | `6baa4140f5b25a0e48fe044190e4b819dc2e5b542663172cc174f3ff9ec39b70` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_ias_ace.h` | 82212 | `e351b185a3114cdee6ca6ce4da98e5010bfce390fce801adbdd032a7ae077866` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_ias_wd.h` | 20976 | `3e0fed5fed197e508d785cf27ff5d0c8a6e3a1fd780bff4919300fb03dce0e00` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_ias_zone.h` | 46206 | `dd109aa9d84d7b98586b3a17379df2ad34115ac39bb184ba39b21bab9905aa5a` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_identify.h` | 22140 | `5e5ef140ae7bde2a0f6982840806072720d4436a629a85013d6a0a1579c31b77` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_illuminance_measurement.h` | 8985 | `8d69d0177f3219f53b16da0be42672446b27c6c270e6e4322c471ef0958278bf` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_ir_blaster.h` | 17215 | `46fd44cc2792cfaa6b58d3f3aa41632d8b342bd59b4ca6a48d744b21fd45e154` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_keep_alive.h` | 6737 | `24e010044007017ef4b7d6e560e282dff22f4e8b4d2f8e434c866c93326a9b13` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_level_control.h` | 77177 | `bc1da85fff6e24ad9827493e4cbcc08163a7f0d168a9482a494682fe5bc0a303` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_mdu_pairing.h` | 14437 | `e0b3060ad6f2501c4bb1a490662c3ba3f1d9dcd09dfd5ebdd6f83c7851211f16` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_messaging.h` | 28830 | `f447a3460dc62f2be30afe24821f2cad10a4afce266f03b8f014409dbe2526d7` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_meter_identification.h` | 18554 | `fd797c304e96f6d5a6c1cf6ae4c23f07a8c55a2b7652a53f471cd0accd2873e0` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_metering.h` | 203545 | `87ea15058261744e4451063b876e63a1d0b164ed6e0a65150a3b93c2b5521230` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_multistate_input.h` | 22566 | `0d6ce975fd19cc76b53cefd65915ff32eb8a4c5465ba9b21a97bfde03c6c661f` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_multistate_value.h` | 24520 | `f0d8cf0c82276ddfd960ab75c19f3b20ec4c4e967dd32f8be43af071ec459b53` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_occupancy_sensing.h` | 19127 | `b24853403f841705cf72a25d6c4ce883c184a77278934c0b9b26e5743aff1717` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_on_off.h` | 25758 | `0cef361429dbbbc3e596b7655c2005cd57a7f505b6cdc1b3c19825038f414e3c` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_on_off_switch_conf.h` | 8033 | `06263290d6a7ce6f59f4be2ceb4d16012fd06da191c6075a2324d85d1838dfb2` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_ota_upgrade.h` | 119083 | `d0f647f5f957cb211c1e6fb9ba4bfef8dac7bb5dcc1e367ad9a57e5caf29620a` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_pm2_5_measurement.h` | 10542 | `551f2953111dbcd2878601d80d27096974a7e6ee9c64f9ddc5abc5e3f442ba1f` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_poll_control.h` | 34537 | `f9615e489e436a0832df38838e3f58574ce3f6798fb71e46a3c8d21e33a1fbe2` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_power_config.h` | 41614 | `0e0f5a60eebde8cff4487068e7f17c4de5896577d0193e15512c3153c850319d` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_prepayment.h` | 67196 | `b0ed5394ead367da79a266d93cf0ccacce0abbb80cb4b47e35f1a93f9c3a4e24` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_pressure_measurement.h` | 14735 | `51d8841d3857e259e6c92ee85b7aec4f6418b278ee4b6bd78e663834855bacb1` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_price.h` | 211065 | `c04e3861792fac98e827b6909008602db15fe0b3c6fdf438b2153858409d9186` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_rel_humidity_measurement.h` | 8285 | `49e0ba2e821c9681df78daf54c6efece197bc5d1a5ef072989d5135f8f08360d` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_reporting.h` | 15227 | `4925e97ac8fca8ca438b9382f60c54b36390a1dd3ec3e00b8c62ff8beb1cd3a9` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_scenes.h` | 117236 | `413eb604d169a0226785a0e5e39c9ad7f003c4e06b323a0fecd0cfccda0bda77` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_shade_config.h` | 11388 | `8681cd546737847617dc54a0f5c3d32b915d054077a7a911d6786d1d1707c4fd` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_subghz.h` | 20840 | `dfeac197c1b909c399db9246ab52690f7132408f783d200df31f7768a9b409a2` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_temp_measurement.h` | 9126 | `475b46e0dabbe671f2333f807a372e3ac184b936f699927b3d0ee7d260245fd4` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_thermostat.h` | 115462 | `0b784c535de53ad8e4c082572fbc0f1d77d142dc5cc4c3c08437704196ceb59b` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_thermostat_ui_config.h` | 8271 | `4e1d07fc761d312885c5ad34d621e88494aa88bbf1fc81e5ef41bcc53bb40a3c` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_time.h` | 22157 | `e5c0aef42b16487c865f94ece31a75e8541ec2d633542868a562a5bae278d54f` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_touchlink_commissioning.h` | 124804 | `02744edc00b12ec79d83d09c70ab2b779b81f538974b780f48f319a0c3770417` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_tunnel.h` | 16744 | `6fa070a3e1030fe4a27b2b1709e2e4649c2ebe734065b175263044f8a87024b7` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_tunneling.h` | 55373 | `b0c69240384add1c95e4686db7a6739120d380ed03006c4d8e7ae87500bb9edc` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_window_covering.h` | 44343 | `bf2ca00cc8347941e6d3795d6043173ab59c497147660ef39ecde8f2e0a2bf65` |
| `include/espressif__esp-zboss-lib/include/zcl/zb_zcl_wwah.h` | 158533 | `eb99fb41d0b4b09c1ab00e6929f4a1548bcafb89b82b950f24f68b4dc94eb52a` |
| `include/espressif__esp-zboss-lib/include/zcl/zcl_ota_upgrade_commands.h` | 2130 | `fecc80733844c9b90889b8931920334b1e4429a32ff893011e9d26a133c117eb` |
| `include/espressif__esp-zboss-lib/include/zcl/zcl_shade_config_commands.h` | 2293 | `e5e257d184d27025eaf3de4c6ecae136a0554c4460b93a0974e1ef44d21e91ae` |
| `include/espressif__esp-zboss-lib/include/zgp/zgp_internal.h` | 122313 | `4bccd933331bd52ebfe96438425132059470bbbac501c40780616147087f54f4` |
| `include/espressif__esp-zboss-lib/include/zgpd/zb_zgpd.h` | 21032 | `383aae15a3e9eb38739b22b81bb9d51e88f5607b97e70e76c4e9188c773bfec5` |

### 另外补进来的两个头（来源不同，逐条点名）

| 文件 | 字节 | SHA-256 | 出处 |
| --- | --- | --- | --- |
| `include/hal/include/hal/gpio_types.h` | 20304 | `deebc9615c8253a97be6b7d6f73faffce292a5ef0137a9d20fd23ef3c7e5de4a` | **espressif/esp-idf v5.1.4（commit d7b0a45）**的 `components/hal/include/hal/gpio_types.h` —— **跨 commit 借用**，理由与待办见 §2.3 末段 |
| `include/zl-libc/math.h` | 1662 | `514d6938b7e56cceb2c4018b437e4730663d4a48b154c2ad9f8976a4da9c7f45` | **本仓库自写**（freestanding 声明子集：`float_t`/`double_t`/`floor`）。`esp_zigbee_type.h:12` 无条件 `#include <math.h>`，而 clang 的 freestanding 头里没有它 |

## Thread 的 5 个依赖头（2026-10-21：现为归档 ref 的原字节）

| 文件 | 大小 | SHA-256 | 归档 ref 里的路径 |
| --- | --- | --- | --- |
| `include/driver/gpio.h` | 20276 | `081e67c08b77b1df99210d7dede1f2fd287c2ab08ef914aa54acdb29a037c2fd` | `esp32c6/include/driver/gpio/include/driver/gpio.h` |
| `include/driver/spi_master.h` | 23299 | `50123e2757ba697d6008ef897f0456640daedb793a9349d521c5f09c9ab5a84e` | `esp32c6/include/driver/spi/include/driver/spi_master.h` |
| `include/driver/spi_slave.h` | 9714 | `d891ae52f548e8df6960ad1d0031714868473450738920c744f47cdbc137d266` | `esp32c6/include/driver/spi/include/driver/spi_slave.h` |
| `include/driver/usb_serial_jtag.h` | 3460 | `b984a0f1a20d37c9cf92dd5deb43d5e6b3aa1b0314e33cd280b436addaf3d382` | `esp32c6/include/driver/usb_serial_jtag/include/driver/usb_serial_jtag.h` |
| `include/hal/include/hal/gpio_types.h` | 20304 | `deebc9615c8253a97be6b7d6f73faffce292a5ef0137a9d20fd23ef3c7e5de4a` | `esp32c6/include/hal/include/hal/gpio_types.h` |

> 来源：`https://raw.githubusercontent.com/espressif/esp32-arduino-libs/1a029d52a9cbc5863b00d0316124d79be1de2922/<右列路径>`。
> **版本说明（2026-10-21 已收口）**：这 5 份最早是从 esp-idf **v5.1.4 tag**（`d7b0a45`）借的，
> 与归档的 ref 不是同一个 commit。本轮逐一与归档 ref 的同名文件比 SHA-256：**4 份逐字节相同**，
> 只有 `driver/gpio.h` 不同（19752 B / `194db4a3…`）—— 而两份的 `diff -u` 里**变化行全是注释**，
> 非注释行 **0 条**。现已换成归档字节，Thread 镜像重建后 SHA-256 不变。
> 结构体布局的逐字段对账见 §2.3 ④（`0xd0` / `0x0` / `0x70` / `0xc8` / `0xcc` / `0xcd` 全对上归档指令）。
> 真板两次崩溃都不是 ABI 布局问题（`esp_vfs_write` 的 `_reent*` 与 `vsnprintf` 的 `%.*s`），
> 串口原文与反查见 `examples/thread-c6/README.md` §4.1。

### Thread 依赖头的**再下一层**：本轮补的 6 个头（2026-10-21）

上一轮那 5 个头只是"第一层"，它们自己的 `#include` 闭包还缺下面 6 个。
**来源全部是本机 `/tmp/esp-idf`（恰好是 v5.1.4 tag，commit `d7b0a45ddbddbac53afb4fc28168f9f9259dbb79`）
的 git 对象库**，用 `GIT_NO_LAZY_FETCH=1 git cat-file -p d7b0a45:<esp-idf 路径>` 取出
（这个 checkout 是 partial clone `blob:none`，**先确认对象在本地**再落盘；**全程未联网**）。

| 文件 | 大小 | SHA-256 | esp-idf 路径 |
| --- | --- | --- | --- |
| `include/esp_rom/include/esp_rom_gpio.h` | 2938 | `34ce1fd409d3f8da3093801382b7ddd9ffa77e79bc14a406b01ddf6fe1c98fac` | `components/esp_rom/include/esp_rom_gpio.h` |
| `include/hal/include/hal/spi_types.h` | 2970 | `12ef03244d41fc4e316cbc42f1675ef30d391b9cd388e211b830686cf86547a3` | `components/hal/include/hal/spi_types.h` |
| `include/driver/spi_common.h` | 8483 | `8194dbe415ec617a4f2e9ff52bfca15b7a4f2c0faa4c9300206f3edd943418f7` | `components/driver/spi/include/driver/spi_common.h` |
| `include/driver/gpio_etm.h` | 5562 | `d3f49ce830be09bed1605c7d02096012b7701c83036a9b31271b2bdc0739f3cb` | `components/driver/gpio/include/driver/gpio_etm.h` |
| `include/esp_system/include/esp_ipc.h` | 2805 | `cec55ecf9b6f70c0dfd3e6cf88e749d35a48c072d2b7c3578d61475c0422d623` | `components/esp_system/include/esp_ipc.h` |
| `include/esp_hw_support/include/intr_types.h` | 646 | `e2efa6fe36c660aac5d42d436a4d8214565ccb5ceb21203c1a6f518833e92014` | `components/esp_hw_support/include/intr_types.h` |

> 为什么放在这些路径：`vendor/idf/include/<组件>/include/<子路径>` 与 `incdirs.txt` 一一对应
> （`esp_rom/include`、`hal/include`、`esp_system/include`、`esp_hw_support/include` 都是搜索路径里
> 已有的条目）；`driver/spi_common.h` 与 `driver/gpio_etm.h` 跟上一轮那 5 个一样平铺在
> `include/driver/` 下（`-I include` 能搜到）。

### ⚠️ 已知破损：`include/soc/esp32c6/include/soc/gpio_pins.h`（本轮误截断，待取回）

本轮补上面那 6 个头时，脚本对**已经在仓库里**的这一份也执行了
`git cat-file -p … > <本路径>`，而 `soc/esp32c6` 那一棵的 blob 不在本机对象库里
（partial clone）：**git 在重定向之后才失败** ⇒ 文件被清成 0 字节，原字节没有副本
（本机 `/tmp`、`dist/`、Time Machine 快照都没有第二份）。

- **它是什么**：esp-idf 的 `components/soc/esp32c6/include/soc/gpio_pins.h`，只有两个宏
  （`GPIO_MATRIX_CONST_ONE_INPUT` / `GPIO_MATRIX_CONST_ZERO_INPUT`）。
- **影响面（已核）**：本仓库**没有任何代码使用这两个宏**；唯一提到它们的
  `esp_rom/include/esp_rom_gpio.h` 只在**注释**里说（第 23 / 66 / 67 行），不在任何函数体里用
  ⇒ 对四个既有镜像、以及本轮 Thread 的构建**零影响**（四个镜像逐字节复核过）。
- **现在的占位**：文件里写的是两个**毒化宏**（`ZL_C6_GPIO_PINS_HEADER_LOST_REBUILD_NEEDED`）
  + 一段说明 —— 谁真用了就在编译期报错点名，而不是拿到一个静默的错误常量。
- **怎么修**：从 `esp32-arduino-libs@1a029d52a9cbc5863b00d0316124d79be1de2922` 的
  `esp32c6/include/soc/gpio_pins.h`（或同 commit 的 esp-idf
  `components/soc/esp32c6/include/soc/gpio_pins.h`）取回原文件覆盖，并删掉文件里那段说明。
