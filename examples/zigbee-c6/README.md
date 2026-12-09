# examples/zigbee-c6 —— ESP32-C6 真机：**Zigbee 协调器自建网络（ZBOSS）**

**目标**：单板上电 → 初始化 ZBOSS → 注册端点（Basic + Identify）→ 起栈 → 发 BDB 建网
请求 → 自己形成一个 Zigbee 网络，串口打印从协议栈**读回来**的 PAN ID / 信道 / 短地址。

> ## ✅ 当前状态（2026-10-21 真板实测）：**`role=coordinator` 已经打出来了**
>
> 串口原文（115200 8N1，`/dev/cu.usbmodem5CCD0033801`，逐字节）：
>
> ```text
> [zb] esp_zb_init 返回（协议栈初始化完成）
> [zb] 栈已起（esp_zb_start 返回 0，main loop 在这个任务里跑）
> [zb] 协议栈已起（ZDO_SIGNAL_SKIP_STARTUP）⇒ 发起 BDB 建网
> [zb] role=coordinator pan=0x10dc channel=25 short=0x0000
> ```
>
> `pan` / `channel` / `short` 三个值都是 `esp_zb_get_*()` **从协议栈读回来**的；
> `short=0x0000` 是 Zigbee 规范里协调器的固定短地址。**擦净 `zb_storage` 后真新建**（运行 C）
> 与**沿用 NVRAM**（运行 D）拿到的是同一个 `pan=0x10dc channel=25`；更早一次新建是
> `pan=0x7ead`（运行 A，见 §4.1 的四次对照）。**没验的是**"第二个节点加入"和
> ZCL 业务面（边界见 §5）。这一轮定位/修掉的四个真问题与原始证据全在 **§4**。

这是**协议栈**，不是无线电底座：`examples/ieee802154-tx-c6` 只管"一帧发得出去"，
这里管"网络形成"。两者在芯片包里是**两个外设族、两份 HAL、两个 cgen 开关**。

## 1 跑法

```sh
# 构建（仓库根目录；用带 riscv32 后端的 clang）
target/release/zl build --release --target zhul/rv32imac \
  --cc /opt/homebrew/opt/llvm/bin/clang examples/zigbee-c6/src/main.zl

# 烧写（**在示例目录里跑**；分区表与应用分两次会话，见 spec/probes.md §6.8）
cd examples/zigbee-c6
../../target/release/zl flash ../../target/zl-build/rv32imac-release-src-main/app.espimage.bin \
  --probe ../../packages/probe/zhul/esp32c6-serial \
  --port /dev/cu.usbmodem5CCD0033801 --format text --partition-table auto

screen /dev/cu.usbmodem5CCD0033801 115200     # 退出：Ctrl-A K
```

## 2 底座是哪几份预编译库

同一个 pinned ref（`esp32-arduino-libs@1a029d5`），出处 / commit / 逐份 SHA-256 见
`packages/chip/espressif/esp32c6/vendor/idf/SOURCE.md` §2.3 与文末附录：

| 归档 | 提供 | 为什么必须 |
| --- | --- | --- |
| `libesp_zb_api_zczr.a` | `esp_zb_*` 公开 API（`esp_zb_init` / `esp_zb_start` / `esp_zb_get_pan_id` …） | 这一层的 API 实现（ZC/ZR 档） |
| `libzboss_stack.zczr.a` | ZBOSS 协议栈本体（NWK/APS/ZDO/BDB/ZCL） | 建网、路由、安全都在这里 |
| `libzboss_port.a` | ESP 平台移植层（`esp_zb_platform_config` / `zb_osif_*` / NVRAM 适配） | 协议栈与 C6 的 802.15.4 射频、NVS、FreeRTOS 之间的桥 |
| `libieee802154.a` + `libbtbb.a` | 802.15.4 PHY/MAC 驱动 + BT 基带 | ZBOSS 的 MAC 传输层**直接调** `esp_ieee802154_*`（`zb_esp_mac.c.obj` 的未定义符号，逐份 `llvm-nm` 核过） |

头文件两棵：`include/espressif__esp-zigbee-lib/include/`（公开 API）与
`include/espressif__esp-zboss-lib/include/`（ZBOSS 配置/类型头，`esp_zigbee_core.h:13`
include 的 `zb_config_platform.h` 在这一棵里）。

## 3 建网的调用序列（每一步都有出处）

| 步骤 | 调用 | 出处 |
| --- | --- | --- |
| 1 | `nvs_flash_init()` | ZBOSS 的网络参数（PAN/信道/密钥/帧计数器）存 NVS |
| 2 | `esp_zb_platform_config(&cfg)`（`ZB_RADIO_MODE_NATIVE` + `ZB_HOST_CONNECTION_MODE_NONE`） | `zb_config_platform.h:133` |
| 3 | `esp_zb_init(&cfg)`（`ESP_ZB_DEVICE_TYPE_COORDINATOR`、`max_children = 10`） | `esp_zigbee_core.h:429` |
| 4 | `esp_zb_ep_list_create` → Basic + Identify 簇 → `esp_zb_ep_list_add_ep` → `esp_zb_device_register` | `esp_zigbee_endpoint.h:20/34`、`esp_zigbee_cluster.h:21/48/70/470/498` |
| 5 | `esp_zb_set_primary_network_channel_set(ESP_ZB_TRANSCEIVER_ALL_CHANNELS_MASK)`（11..26） | `esp_zigbee_core.h:442/32` |
| 6 | `esp_zb_start(false)`（**立刻返回**） | 同文件 `:648` |
| 7 | 任务里无限循环 `esp_zb_main_loop_iteration()` | 同文件 `:673` |
| 8 | `ESP_ZB_ZDO_SIGNAL_SKIP_STARTUP` 信号里发 `esp_zb_bdb_start_top_level_commissioning(ESP_ZB_BDB_MODE_NETWORK_FORMATION)` | 同文件 `:564`、信号表 `zdo/esp_zigbee_zdo_common.h:49/59/130` |
| 9 | 应用实现 `esp_zb_app_signal_handler()` | 同文件 `:701` |
| 10 | `esp_zb_get_pan_id()` / `esp_zb_get_current_channel()` / `esp_zb_get_short_address()` / `esp_zb_get_network_device_role()` | `nwk/esp_zigbee_nwk.h:220/226/186/265` |

**线程模型**：`esp_zb_start()` 不阻塞，但 `esp_zb_main_loop_iteration()` 的调用方必须一直转
（协议栈心跳）⇒ 芯片包内部 `xTaskCreate` 一个任务跑它，`zl_zigbee_start_coordinator()`
只等"栈起来了"这个有界标志（3 s）就返回，把主循环还给 ZL 的 `main`。

## 4 真板（2026-10-21，本机实测）—— **`role=coordinator` 打出来了**

### 4.1 实际发生的事（原始串口）

**构建**（在示例目录里、`--rebuild`）：镜像 `app.espimage.bin` = **542656 B**（4 段），
SHA-256 `ab8596f1eb6acbc5b175f4d3bec42010ed10fdf0ee1274e26f69325479c217c3` ——
装得进 `factory`（0x1D0000 = 1900544 B）。

**烧写**：`--partition-table auto`，14 步全 ok，`written=542656`、**`readbackChecked=true`**、
`partitionTableWritten`、`partitionTableReadbackChecked=true`（分区表与应用分两次会话，各自读回对账）。

**串口原文**（115200 8N1；`\r` 保留为换行；这里只截启动链的关键行与全部应用行。
这是**最终镜像 + 最终 5 条分区表**（`zb_fct` 64 KiB）的一次启动；`zb_storage` 里留着上一次
新建的网络，所以 PAN 仍是 `0x10dc` —— **真新建**（先擦净 `zb_storage`）的那一次也是同一个值，
四次运行的对照见下面那张表）：

```text
I (48) boot: Partition Table:
I (51) boot: ## Label            Usage          Type ST Offset   Length
I (59) boot:  0 nvs              WiFi data        01 02 00009000 00006000
I (66) boot:  1 phy_init         RF data          01 01 0000f000 00001000
I (73) boot:  2 factory          factory app      00 00 00010000 001d0000
I (81) boot:  3 zb_fct           Unknown data     01 81 001e0000 00010000
I (88) boot:  4 zb_storage       Unknown data     01 81 001f0000 00010000
I (96) boot: End of partition table
I (227) boot: Loaded app from partition at offset 0x10000
ZL: boot ok (app_main reached; console = UART0/CH343)
ZL: boot ok (esp_rom_printf, ROM console)
[zb] 占位 fd=0（ZBOSS 的事件 fd 会是下一个）
[zb] esp_zb_platform_config 返回 0
[probe:pre-init] heap_free=441976 m20=0x4087f524 by_name=0x4087cf5c by_type=0x4087cf18 by_fct=0x4087cf18
[probe:pre-init] entry type=1 sub=0x81 addr=0x1e0000 size=0x10000 label='zb_fct'
[zb] esp_zb_init 返回（协议栈初始化完成）
[probe:post-init] heap_free=418100 m20=0x40819dcc by_name=0x4087cf5c by_type=0x4087cf18 by_fct=0x4087cf18
[probe:post-init] entry type=1 sub=0x81 addr=0x1e0000 size=0x10000 label='zb_fct'
[zb] 栈已起（esp_zb_start 返回 0，main loop 在这个任务里跑）
[zb] 协议栈已起（ZDO_SIGNAL_SKIP_STARTUP）⇒ 发起 BDB 建网
[zb] role=coordinator pan=0x10dc channel=25 short=0x0000
```

> **2026-10-21 复核（同一份镜像，重新烧写一次）**：`--rebuild` 后的产物与上表用的
> `ab8596f1…`（542656 B、4 段、入口 `0x40803EA8`）**逐字节相同**；重新 `zl flash`（14 步全 ok，
> `written=542656`、`readbackChecked=true`、分区表与应用分两次会话各自读回对账），
> 再按 §4.4 的"先按 EN 再抬"复位后 30 s 的串口原文与上面这段**逐行一致**
> （含 `role=coordinator pan=0x10dc channel=25 short=0x0000`）。

**四次运行的对照**（应用镜像都是同一个 `ab8596f1…`，只改分区表里 `zb_fct` 的大小与
`zb_storage` 的内容）：

| 运行 | 分区表 | `zb_storage` | 串口最后一行 | 说明 |
| --- | --- | --- | --- | --- |
| A | 5 条，`zb_fct` 4 KiB | 空白 | `role=coordinator pan=0x7ead channel=25 short=0x0000` | 新建网络，参数写进 NVRAM |
| B | 同上 | 保留 A 写的网络参数 | `role=coordinator pan=0x7ead channel=25 short=0x0000` | **参数被沿用**（PAN/信道与 A 完全相同） |
| C | 同上 | `esptool erase_region 0x1F0000 0x10000` 擦净 | `role=coordinator pan=0x10dc channel=25 short=0x0000` | **真新建**，PAN 换了一个 |
| D | 5 条，`zb_fct` 64 KiB（最终） | 保留 C 写的网络参数 | `role=coordinator pan=0x10dc channel=25 short=0x0000` | 最终镜像 + 最终表，参数沿用 |

> A/B 说明 NVRAM 里的网络参数确实被读回来了（否则两次随机出同一个 PAN 的概率约 1/16383）；
> C 说明擦掉之后能真的重新建网（PAN 换了）；D 是**最终产物**的验收。但 B/D 的串口走的是
> `ZDO_SIGNAL_SKIP_STARTUP` → FORMATION 那条分支，**没有**打出 `ESP_ZB_BDB_SIGNAL_DEVICE_REBOOT`
> 那行 —— 所以"重启不掉网"的语义按**观测到的参数相同**记录，不按信号名推断。
>
> 为什么 `zb_fct` 从 4 KiB 变成 64 KiB：`zl build --boot-chain` 与
> `crates/zl/tests/esp_partition_table.rs` 都要求分区条目**首尾相接**，4 KiB 会在
> 0x1E1000 与 0x1F0000 之间留一个洞；64 KiB 正好接上（应用镜像不受影响，SHA-256 不变）。

> `[probe:*]` 这几行是**诊断打点**（芯片包 `zigbee.c` 的 `zl_zb_probe`），不是"结果"：
> 它们把"堆还剩多少 / `malloc(0x14)` 成不成 / 三个分区名各自找不找得到"和结论打在
> 同一行上，留着是为了下次换芯片/换表时一眼看出是哪一条变了。判据只看最后一行。

### 4.2 修掉的四个真问题（每个都有证据）

| # | 现象 | 根因 | 修法 / 证据 |
| --- | --- | --- | --- |
| 1 | `zb_esp_init()` 里 `abort()`，消息 `Zigbee stack assertion failed …zb_esp_osif.c:160` | ZBOSS 断言 `eventfd() > 0`；我们的构建没有 IDF 的启动序列（控制台走 ROM 的 `uart_tx_one_char2`、**不经 VFS**）⇒ `eventfd()` 拿到 fd **0** | `zigbee.c` 的 `zl_zigbee_reserve_fd0()`：先注册 eventfd 的 VFS（`max_fds=3`）并**占住 fd 0**。修好之后串口出现 `[zb] 占位 fd=0`，断言 160 不再出现 |
| 2 | `[assert] ?:0 (?) 断言失败：?` —— **断言消息本身是空的** | `libnewlib.a` 的 `__assert_func` 走 `fprintf(stderr, …)`，而 `stderr` 在这个构建里没有 VFS ⇒ 它在打印消息时自己 `Load access fault` | `zigbee.c` 自己实现 `__assert_func`（newlib 的标准钩子），用自己的 printf 打出 `file:line expr` ＋ 返回地址，再 `abort()` |
| 3 | ZBOSS 那次 `find` 拿到的标签指针是**乱指针** | `"zb_storage"` 是**section symbol**（`.LC2`）。rust-lld 在 `--gc-sections` 下把"只被 section symbol 引用"的只读段丢掉，并把符号解析到别的地址 | `tools/gen-idf-app-ld.py` 的 `KEEP_SECTIONS`（只 C6、只这 19 字节段）。修完标签指针回到 `"zb_storage"`（`0x42072FB4`，见 §4.3 的反汇编），既有镜像逐字节不变（已复核） |
| 4 | **`esp_zb_init()` 里 `zb_osif_nvram_init()` 的断言**：`__assert_func(0,0,0,0)` → `abort()`，`MCAUSE=7 MTVAL=0` | **分区表里缺 `zb_fct`**。`zb_osif_nvram_init()` 做**两次**查找，第二次找 `zb_fct`（出厂配置区），NULL ⇒ 与第一次**共用一个断言块** ⇒ 返回地址相同，上一轮把它误判成了 `zb_storage` | 芯片包 `chip.toml` 加 `[boot.idf.partition.zb_fct]`（data/0x81，0x1E0000/0x10000），`factory` 相应从 0x1E0000 收到 0x1D0000。根因与真板打点见 **§4.3** |

### 4.2.1 `zigbee.c` 的 VFS 转接（问题 1）与 **为什么没加 `-DZL_LIBC_STAR_FORMAT`**

`zigbee.c` 的 `read` / `write` 原来按 **3 实参**声明 `esp_vfs_read(int fd, …)`，与
`thread.c` 当初踩的是同一颗雷。本轮按归档里的**真实 ABI** 改成：

```c
ssize_t esp_vfs_read(int *errno_slot, int fd, void *dst, size_t size);
ssize_t esp_vfs_write(int *errno_slot, int fd, const void *src, size_t size);
ssize_t read(int fd, void *buf, size_t n) { return esp_vfs_read(__errno(), fd, buf, n); }
ssize_t write(int fd, const void *buf, size_t n) { return esp_vfs_write(__errno(), fd, buf, n); }
```

证据（本机 `llvm-objdump -d libvfs.a` 的 `vfs.c.obj`，与 `thread.c` 那次独立复核过）：

```text
<esp_vfs_read>:   addi sp,sp,-0x20 ; sw s2,0x10(sp) ; mv s2,a0 ; mv a0,a1 …
<esp_vfs_write>:  mv s2,a0 ; mv a0,a1 ; … ; sw a5,0x0(s2)      ← errno 写进 a0 指向的 int
```

⇒ 第一个实参是 **errno 槽指针**（newlib retarget 的 `(struct _reent *r, int fd, …)`，
`_reent` 第 0 个字段就是 `int _errno`）。按 3 实参传 `fd=1` 时 a0 = 1，errno 被写到地址
**0x1**（Thread 第一次烧写的 `MCAUSE=7 / MTVAL=1` 就是这么来的）。改完这一处，ZBOSS 的
eventfd 读写（`zb_esp_set_event` / `zb_esp_clr_event` 各断言 8 字节）走的是真 VFS。

**`ZL_LIBC_STAR_FORMAT` 没有加，这是查过的结论**：本仓库的 printf 引擎默认不支持 `*`
宽度/精度（Thread 就是被 `%.*s` 坑的），所以先扫了三份 Zigbee 归档里的**全部**格式串
（`libzboss_stack.zczr.a` / `libzboss_port.a` / `libesp_zb_api_zczr.a`，
`strings -a` 后按 `%[-+ #0]*[0-9*]*\.?[0-9*]*(hh|h|ll|l|z|j|t)?[A-Za-z%]` 匹配）：
**含 `*` 的格式串 0 条**。同时 `libesp_partition.a` / `libnewlib.a` 也是 0 条
⇒ 这条链不存在那类调用，加 `-D` 只会白白改动 Zigbee 镜像（别的构建更不许加，
`crates/zl/src/main.rs:2602` 的 Thread 门也没动）。

### 4.3 第 4 条：怎么把"`zb_storage` 返回 NULL"这个错判推倒的

**上一轮的结论**是：`zb_osif_nvram_init()` 里 `find_first(1, 0x81, "zb_storage")` 返回 NULL。
看上去有三条"证据"：分区在表里、标签指针正确、我们自己在 `esp_zb_init()` 之前连调 6 次都成功。
但**最后一条恰恰说明这个结论不对**：同一个函数、同一组实参、同一个进程，不可能"我们调就成功、
它调就失败"。

把归档和链接产物重新拆开（本机 `llvm-objdump -d`，`libzboss_port.a` 的 `zb_esp_nvram.c.obj`
与链接后的 `app.elf` 两边对读）—— `zb_osif_nvram_init()` 是**两次**查找：

```text
4206964c <zb_osif_nvram_init>:
4206964c:  lui   a2, 0x42073
42069652:  addi  a2, a2, -0x4c        ; a2 = 0x42072FB4  → "zb_storage"（从 .flash.rodata 逐字节读出）
42069656:  li    a1, 0x81             ; subtype = data/fat
4206965a:  li    a0, 0x1              ; type = data
4206965e:  call  esp_partition_find_first
4206966a:  sw    a0, 0xc4(a5)         ; zb_partition = 结果
4206966e:  bnez  a0, .LVL15           ; 非 NULL ⇒ 跳到 0x42069680
42069670: <.L13>:                     ; ← 断言块（两次失败共用）
42069678:  call  __assert_func        ; RA = 0x42069680
42069680: <.LVL15>:
42069680:  lui   a2, 0x42077
42069684:  addi  a2, a2, -0x3ec        ; a2 = 0x42076C14 → "zb_fct"
42069688:  li    a1, 0x81
4206968c:  li    a0, 0x1
4206968e:  call  esp_partition_find_first
4206969a:  sw    a0, 0xc0(a5)         ; zb_partition_product_config = 结果
4206969e:  beqz  a0, .L13             ; **NULL ⇒ 跳回同一个断言块**
```

两次失败的 `__assert_func` 返回地址**完全相同**（都是 `0x42069680`）⇒ 靠 RA 反查**不可判定**；
上一轮把它当成了第一次。

真板打点（`zigbee.c` 的 `zl_zb_probe`，在 `__assert_func()` 里、失败**那一刻**、同一个任务、
同一份堆状态）把这条判死：

```text
[assert] ?:0 (?) 断言失败：?（返回地址 0x42069680）
[probe:at-assert] heap_free=418508 m20=0x40819c4c by_name=0x4087cf18 by_type=0x4087cf18
[probe:at-assert] entry type=1 sub=0x81 addr=0x1f0000 size=0x10000 label='zb_storage'
```

* `heap_free=418508` ⇒ 堆没空；
* `m20` 非 NULL ⇒ `malloc(0x14)`（`esp_partition_find` 里给迭代器的那一次分配）成功；
* **`by_name` 非 NULL** ⇒ `find_first(1, 0x81, "zb_storage")` **在同一时刻成功**。

⇒ 断言不可能来自第一次查找。剩下的只有第二次：`zb_fct`——而分区表里**没有这一条**
（旧表的 4 条：nvs / phy_init / factory / zb_storage）。加上 `zb_fct` 之后，同一份打点变成
`by_fct=0x4087cf18`（非 NULL），`esp_zb_init()` 直接返回，串口打出 §4.1 的协调器行。

补充事实（用于定 `zb_fct` 的形状）：

* `esp_zigbee_core.h:437` 原文："…or read from `zb_fct` NVRAM zone if available. Please refer
  to tools/mfg_tool" ⇒ 它是 ZBOSS 的**出厂配置**区；
* `zb_osif_prod_cfg_check_presence()` 只从偏移 0 读 4 字节魔数、偏移 4 再读 4 字节
  （反汇编：`li a2, 0x4` 两次 `call zb_osif_addr_read`）⇒ **空白（0xFF）区 = "没写过出厂配置"**，
  ZBOSS 走"没有出厂配置"的分支；所以一块空白（0xFF）区就能满足它，不需要真写内容（分区取 64 KiB 是为了与 `zb_storage` 首尾相接）。

### 4.4 取串口的方法（板子插好之后）

```sh
cd examples/zigbee-c6
../../target/release/zl flash target/zl-build/rv32imac-release-src-main/app.espimage.bin \
  --probe ../../packages/probe/zhul/esp32c6-serial \
  --port /dev/cu.usbmodem5CCD0033801 --format text --partition-table auto
```

串口读取有三条**环境事实**（都不是代码问题）：

* 这台 CH343 上 `stty` **不生效** —— 必须用 `termios` 显式 `tcsetattr(TCSANOW, B115200, CS8|CREAD|CLOCAL, VMIN=0/VTIME=0)`；
* 复位要**自己脉 RTS**（=EN），并让 DTR 保持 0（=IO0 HIGH，正常启动）。只按一下 RST 键也行；
  用 `TIOCMBIS/TIOCMBIC` 脉 RTS 即可（行为与 `zl probe reset` 的 ClassicReset 相反：
  **不进下载模式**）；
* **顺序必须是"先按 EN，再抬"**：`RTS=1`（EN=LOW，芯片在复位）→ `DTR=0`（IO0=HIGH）→ 200 ms
  → `RTS=0`（EN=HIGH，出复位）→ 开始读。**先把 DTR/RTS 都清掉、再脉 RTS 是错的**：清掉的那
  一瞬间芯片就会启动一次，随后被 `RTS=1` 打断 —— 日志里会出现**两次 `ESP-ROM` 横幅**，
  第一次停在 `esp_zb_init()` 之前（看起来像"崩在 `esp_zb_init` 里"，其实是自己把它掐掉的）。

> **"0 字节"这个症状的根因（2026-10-21 复核，同一份 `ab8596f1…` 镜像）**：三条独立事实，
> 都不是应用崩了 ——
>
> 1. **macOS 一打开这个口就把芯片按在复位里**：`open()` 之后立刻 `ioctl(TIOCMGET)` 读回来是
>    `0x6` ⇒ `DTR=1`（IO0=LOW，下载模式）＋ `RTS=1`（EN=LOW，芯片在复位）。也就是说
>    "只开串口、不动 DTR/RTS"的读法读的是**一个被按住的芯片** ⇒ 0 字节（实测 8 s 零字节）；
> 2. `zl flash` 的最后一步是 `reenter-download-mode`（把芯片**留在下载模式**，见烧写步骤
>    12→13→14 的输出）⇒ 即使不按住，它也不会跑应用；
> 3. 应用只在启动那 ~1 s 内打印（之后主循环不再打）⇒ 任何时候"开个口等一会儿"都不会有输出。
>
> **判据是"按上面'先按 EN 再抬'的次序复位后能读到什么"**：同一镜像 30 s 读到 2603 字节，
> 完整启动链 + `role=coordinator` 全在（§4.1）。`DTR=0/RTS=0` 之后芯片才出复位、IO0 才是
> HIGH（正常启动）。

> 顺带一条**环境事实**：这块板子的 CH343 在两次烧写之间从 macOS 的 USB 总线上消失过两次
> （`/dev/cu.usbmodem*` 整条不见），重新插拔后恢复。烧写时若报"进不了下载模式"，
> 让用户 **BOOT+RST** 一次即可。

## 5 验证到哪一步（边界）

| 已做到 | 没做到 |
| --- | --- |
| 三份 ZBOSS 归档 + 802.15.4 驱动**链进固件**（未定义符号 = 0；`uart_*` / `open` 那组是**点名停机**的替身，建网不经过它们） | **没有第二个节点加入过**：本机只有一块 C6，没有第二块板/Zigbee 网关 |
| **`role=coordinator pan=0x10dc channel=25 short=0x0000`**：BDB 建网完成，三个值都是从协议栈读回来的 | **ZCL 业务面**：只注册 Basic + Identify 两个必选簇，开关/传感器簇与属性读写没做 |
| 分区表 5 条（含 `zb_fct` / `zb_storage`）被引导器认下（§4.1 的 boot 日志），写入 + 读回对账成功 | **ZBOSS 串口控制台（CLI）**：要 ESP 的 `driver` 组件，本包没有 vendor（见 `SOURCE.md` §2.3） |
| eventfd 读写走**真** VFS（`esp_vfs_read/write` 的 **4 实参 ABI**：第一个是 `__errno()` 槽）；`zb_storage` 的 NVRAM 读写落到真实 `esp_partition_*` | **`ESP_ZB_BDB_SIGNAL_DEVICE_REBOOT` 这条分支没被触发过**：不擦 NVRAM 重跑拿到的是同一个 PAN（参数确实回来了，§4.1 的运行 B/D 对照），但串口走的是 FORMATION 分支 |
| **NVRAM 的"保留 / 新建"两种情形都观测过**：新建一次得 0x7ead，擦掉后新建得 0x10dc；两次不擦重跑都沿用了各自上次的 PAN | **掉电**：本轮用的是 `zl probe reset`/`esptool` 的硬复位，没有真的断电再上电（NVRAM 在 Flash 里，语义相同，但没做这一步） |
| 语言层 → cgen → 芯片包 HAL 的接线（四个方法在生成的 C 里调 `zl_zigbee_*`；没 HAL 的芯片包是**编译期 `#error` 点名**） | **ZBOSS 专有许可**：三份归档是 Espressif 的预编译产物（仅可与 ESP 芯片一起链接），本仓库只链接、不改写（见 `vendor/idf/SOURCE.md` §2.3） |

## 6 下一步

- **第二个节点**：再一块 C6 烧 `ESP_ZB_DEVICE_TYPE_ED`/`ROUTER`（或一个 Zigbee 网关）加进来，
  串口应出现 `[zb] 子设备入网：short=0x…`（`ESP_ZB_ZDO_SIGNAL_DEVICE_ANNCE` 的处理分支已经在了）。
- **ZCL 业务面**：在端点 1 上加 On/Off 或温度簇，协调器侧做一次属性读。
- **Thread**：已单独跑通（`examples/thread-c6`，`role=leader`），两者的 VFS 转接是同一套 ABI
  （见 `thread.c` §4.1）。
