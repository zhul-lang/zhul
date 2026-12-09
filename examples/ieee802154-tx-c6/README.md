# examples/ieee802154-tx-c6 —— ESP32-C6 真机：**IEEE 802.15.4 发送**

每秒发一帧 **802.15.4 广播数据帧**，每帧等 **TX 完成中断**，串口打印那一帧的 9 字节 MHR。

这是 **Zigbee / Thread 的无线电底座**（PHY + MAC 最底层）—— **不是**协议栈：网络形成、
路由、CSL、安全、IPv6/6LoWPAN 全都不在这一层。

## 1 跑法（本机已实测：构建 + 烧写 + 串口都通过，见 §4）

```sh
target/release/zl build --release --target zhul/rv32imac \
  --cc /opt/homebrew/opt/llvm/bin/clang examples/ieee802154-tx-c6/src/main.zl

cd examples/ieee802154-tx-c6
../../target/release/zl flash ../../target/zl-build/rv32imac-release-src-main/app.espimage.bin \
  --probe ../../packages/probe/zhul/esp32c6-serial \
  --port /dev/cu.usbmodem5CCD0033801 --format text

screen /dev/cu.usbmodem5CCD0033801 115200     # 退出：Ctrl-A K
```

## 2 底座是哪几份预编译库

同一 commit（`esp32-arduino-libs@1a029d5`）的两份归档，出处与 SHA-256 见
`packages/chip/espressif/esp32c6/vendor/idf/SOURCE.md`：

| 归档 | 提供 | 为什么必须 |
| --- | --- | --- |
| `libieee802154.a` | `esp_ieee802154_*`（PHY/MAC 驱动、帧过滤、ACK、PIB） | 驱动本体 |
| `libbtbb.a` | BT 基带 `bt_bb_*` | `esp_ieee802154_enable()` 里要 `bt_bb_set_zb_tx_on_delay`（IDF `esp_ieee802154_dev.c:747/749`）；它只在 `esp32c6/ld/libbtbb.a` 里 |

## 3 发的是什么帧（逐字节）

一帧 **2006 版数据帧、PAN ID 压缩、短地址**，目标 = `0xFFFF` 广播：

| 偏移 | 值 | 含义 |
| --- | --- | --- |
| 0 | `0x15` = 21 | PSDU 长度（9 MHR + 12 载荷；**FCS 不算**，硬件加） |
| 1..2 | `41 88` | FCF = `0x8841`：数据帧 + PAN 压缩 + 短目标地址 + 短源地址 + 2006 版 + 不请求 ACK |
| 3 | 序号 | 每发一帧 +1 |
| 4..5 | `34 12` | 目标 PAN ID = `0x1234`（小端） |
| 6..7 | `FF FF` | 目标短地址 = `0xFFFF`（广播） |
| 8..9 | `34 12` | 源短地址 = `0x1234`（小端；PAN 压缩 ⇒ 源 PAN 省略） |
| 10..21 | `ZL-C6-802154` | MAC 载荷（12 字节 ASCII） |

信道 15、PAN `0x1234` 与 vendor `sdkconfig` 里 OpenThread 的那组值一致
（`CONFIG_OPENTHREAD_NETWORK_CHANNEL=15` / `..._PANID=0x1234`）。

## 4 真板（本机实测，2026-10-21）

**烧写**：10 步全 ok，`written=172016`，回读校验 `readbackChecked=true`。

**串口原文**（`app.espimage.bin` 的 SHA-256 =
`5ef64de70842c1a6a9a521cc898cd19bd4323a3133df07008c5b99a8867cbd44`）：

```
I (131) esp_image: segment 3: paddr=00039590 vaddr=40809868 size=00a30h (  2608) load
I (135) boot: Loaded app from partition at offset 0x10000
I (135) boot: Disabling RNG early entropy source...
ZL: boot ok (app_main reached; console = UART0/CH343)
ZL: boot ok (esp_rom_printf, ROM console)
[802154] 射频已开：channel=15 panid=0x1234 short=0x1234 txpower=20 dBm
[802154] TX done：PSDU 21 字节，MHR 41 88 00 34 12 ff ff 34 12
[802154] TX done：PSDU 21 字节，MHR 41 88 01 34 12 ff ff 34 12
[802154] TX done：PSDU 21 字节，MHR 41 88 02 34 12 ff ff 34 12
[802154] TX done：PSDU 21 字节，MHR 41 88 03 34 12 ff ff 34 12
[802154] TX done：PSDU 21 字节，MHR 41 88 04 34 12 ff ff 34 12
...（每秒一行，序号严格 +1）
```

三点证据：

1. **`射频已开`** 那行里的 `channel=15 panid=0x1234 short=0x1234 txpower=20 dBm` 是从驱动
   **读回来**的（`esp_ieee802154_get_channel` / `get_txpower`），不是我们打印的实参 ——
   说明配置真的进了 PIB；
2. **`TX done`** 只在我们提供的 `esp_ieee802154_transmit_done()` 回调里才可能被打出来
   （那是**中断上下文**的回调，驱动在帧发完之后调），所以每一行都是一次真实的
   **TX 完成中断**；超时路径打的是另一句（`等 TX 完成中断超时`），两者不会混；
3. **序号 `00 01 02 …` 严格 +1** ⇒ 不是"某一次偶发成功"，是每秒一帧稳定在发。

> **踩过的坑（值得记）**：这条日志最初写成 10 个 `%02x` 却只传了 9 个实参（MHR 只有 9 字节），
> 真板上表现为行尾多出 `4115225e` 这种垃圾 —— 第 10 个 `%02x` 读了一个不存在的实参。
> 修好之后是本页上面的样子。日志里的固定宽度字节数也要跟着结构走。

## 5 验证到哪一步（**边界**）

| 证明了 | 没证明 |
| --- | --- |
| 射频起来了、信道/PAN/短地址按实参进了驱动 | **没有人收到**：本机只有一块 C6，没有第二个 802.15.4 节点 |
| 帧被完整发完（TX 完成中断来了），且连续多帧稳定 | 同芯片**不支持**自发自收（收发共用一条射频链，没有 loopback 模式）⇒ 不能靠"自己收自己"补这一步 |
| 组帧的 9 字节 MHR 与设计表逐字节一致（串口原样打出） | Zigbee/Thread 协议栈行为（网络形成/路由/安全）—— 那是上层，不在本示例 |

要证明"真的能被别人收到"，需要**第二块 C6**（或一个 802.15.4 sniffer 抓 channel 15）。

## 6 协议栈那条线（本轮的下文）

底座之上那一层已经接了两条里的**一条**：

| 族 | 状态 | 在哪 |
| --- | --- | --- |
| **Zigbee（ZBOSS）** | ✅ **真板通过**（2026-10-21：`role=coordinator pan=0x7ead channel=25 short=0x0000`，网络形成完成） | `examples/zigbee-c6/` ＋ 芯片包 `zigbee.c`（串口原文与四个已修问题见该 README §4） |
| **Thread（OpenThread）** | ✅ **真板通过**（2026-10-21：`role=leader rloc=0x7000`） | `examples/thread-c6/`（串口原文见该 README §4；`vendor/idf/SOURCE.md` §2.3 ④ 是补头文件的过程） |

**注意 Zigbee 与 802.15.4 是两层**：本示例用的 `Ieee802154` 只保证"一帧发得出去"；
`Zigbee` 是它上面的协议栈（网络形成/路由/安全），两者在芯片包里是**两个外设族、两份 HAL、
两个 cgen 开关**，程序里不会同时声明（`libieee802154.a` 的收发回调由 ZBOSS 的 port 层接管，
同时声明会撞符号）。库的出处 / SHA-256 见 `vendor/idf/SOURCE.md` §2.3 与文末附录。
