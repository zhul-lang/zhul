// ESP32-C6 的 **IEEE 802.15.4 发送落地**（调用 esp-idf 的 `esp_ieee802154` 驱动；本文件是本仓库自写）。
//
// 分工与 `wifi.c` / `bt.c` 相同：语言层（`spec/stdlib.json` 的 `Ieee802154` 种类）只描述
// 能力与签名；**真正的调用序列**在这一文件里。声明在 `drivers.h` 的「IEEE 802.15.4」一节。
//
// ## 这是什么（以及它**不是**什么）
//
// 802.15.4 是 Zigbee 与 Thread 共同的**无线电底座**（PHY + MAC）。本文件只做最底下的那层：
// **把一帧 802.15.4 数据帧交给硬件发出去，并等 TX 完成中断**。它**不是** Zigbee/Thread
// 协议栈 —— 网络形成/路由/CSL/安全这些都在上层（见 `vendor/idf/SOURCE` §2.3 的可行性结论）。
//
// ## 凭什么这颗芯片能发 802.15.4：`vendor/idf/` 里的两份预编译库
//
// `vendor/idf/idf.toml` 在程序**声明了 `Ieee802154` 外设**时把这两份归档加进链接
// （出处 / commit / 每份 SHA-256 见 `vendor/idf/SOURCE` §2.1）：
//
// | 归档 | 提供 | 为什么必须 |
// | --- | --- | --- |
// | `libieee802154.a` | `esp_ieee802154_*`（PHY/MAC 驱动、帧过滤、ACK、PIB） | 就是这颗芯片的 802.15.4 驱动本体 |
// | `libbtbb.a` | BT 基带（`bt_bb_*`） | `esp_ieee802154_dev.c.obj` 的未定义符号里有 `bt_bb_set_zb_tx_on_delay`（`esp_ieee802154_enable()` 里按 80/50 调），它只在 `esp32c6/ld/libbtbb.a` 里 |
//
// 另需 `libesp_phy.a`（`esp_btbb_enable` / `esp_phy_enable`）与 `libcoexist.a`
// （`esp_coex_ieee802154_*`）—— 这两份 WiFi 那条链本来就 vendor 了（同一个 commit）。
//
// ## 调用序列（每一步都有出处；头文件是本包 vendor 的）
//
// | 步骤 | 调用 | 出处 |
// | --- | --- | --- |
// | 1 | `nvs_flash_init()` | PHY 的校准数据存 NVS（与 `wifi.c` 同一条理由） |
// | 2 | `esp_ieee802154_enable()` | `ieee802154/include/esp_ieee802154.h:27` |
// | 3 | `esp_ieee802154_set_channel(15)` | 同文件 `:55`（信道 11..26；15 与 sdkconfig 的 `CONFIG_OPENTHREAD_NETWORK_CHANNEL` 一致） |
// | 4 | `esp_ieee802154_set_panid(0x1234)` | 同文件 `:179`（与 sdkconfig 的 `CONFIG_OPENTHREAD_NETWORK_PANID` 一致） |
// | 5 | `esp_ieee802154_set_short_address(0x1234)` | 同文件 `:198` |
// | 6 | `esp_ieee802154_transmit(frame, false)` | 同文件 `:148`；**FCS 由硬件算**，只需给长度/MHR/载荷 |
// | 7 | `esp_ieee802154_transmit_done()`（**中断上下文**的回调） | 同文件 `:508`；"TX 完成"的唯一证据 |
//
// ## 发的是什么帧（逐字节可复核）
//
// 一帧 **2006 版数据帧、PAN ID 压缩、短地址**，目标 = `0xFFFF` **广播**：
//
// | 偏移 | 值 | 含义 |
// | --- | --- | --- |
// | 0 | `9 + payload` | PSDU 长度（MHR 9 + 载荷；**FCS 不算**，硬件加） |
// | 1..2 | `41 88` | FCF = `0x8841`：数据帧 + PAN 压缩 + 短目标地址 + 短源地址 + 2006 版 + 不请求 ACK |
// | 3 | 序号 | 每发一帧 +1 |
// | 4..5 | `34 12` | 目标 PAN ID = `0x1234`（小端） |
// | 6..7 | `FF FF` | 目标短地址 = `0xFFFF`（**广播**） |
// | 8..9 | `34 12` | 源短地址 = `0x1234`（小端；PAN 压缩 ⇒ 源 PAN 省略） |
// | 10.. | 载荷 | 调用方给的字节 |
//
// ## 如实标注的两条边界
//
// 1. **没有接收端**：本机只有一块 C6，所以"发出去"只能由 `tx_done` 中断证明，**不能**
//    互收。`tx_done` 是"帧被射频发完"的证据（不是"对方收到了"）；
// 2. 同一芯片**不支持** 802.15.4 自发自收（收发共用一条射频链，没有 loopback 模式）⇒
//    验证停在"发送成功"。要互收需要第二块板或一个 802.15.4 sniffer。

// ### 构建门禁（**裸机档不参与编译**）—— 与 `wifi.c` / `bt.c` 同一条
//
// 裸机 C6 示例（`examples/blink-c6`）没有 IDF 的头文件搜索路径 ⇒ 不加这个门会在
// `#include <esp_ieee802154.h>` 处报 "file not found"。
// `CONFIG_IDF_TARGET_ESP32C6` 由 `vendor/idf/sdkconfig.h` 经 `-include` 带进来，
// 只有 IDF 构建才有 ⇒ 裸机档是空翻译单元（产物逐字节不变）。
#if defined(CONFIG_IDF_TARGET_ESP32C6)

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

#include <esp_ieee802154.h>
#include <freertos/FreeRTOS.h>
#include <freertos/task.h>
#include <nvs_flash.h>

// 具名状态码（`ZL_IEEE802154_OK` / `ZL_IEEE802154_ERR_*`）来自 `drivers.h` ——
// **唯一来源**（cgen 也按它判断这个芯片包有没有 802.15.4 HAL）。与 `wifi.c` / `bt.c`
// 同一条做法：不重抄数字。
#include "drivers.h"

// 打印：本仓库的 freestanding `printf`（`vendor/idf/src/zl_esp_libc.c`）。
int printf(const char *fmt, ...);

// MHR 长度（FCF 2 + 序号 1 + 目标 PAN 2 + 目标短地址 2 + 源短地址 2）
#define ZL_IEEE802154_MHR_LEN 9u
// 载荷上限：802.15.4 的 PSDU 上限 127 字节（含 FCS 2）⇒ MHR + 载荷 ≤ 125
#define ZL_IEEE802154_PAYLOAD_MAX (125u - ZL_IEEE802154_MHR_LEN)
// 一帧放得下的整帧缓冲（长度字节 + PSDU）
#define ZL_IEEE802154_FRAME_MAX (1u + 125u)

// 单实例状态：一颗芯片只有一个 802.15.4 射频（`esp_ieee802154_*` 是全局单例）。
static bool s_radio_on;       // `esp_ieee802154_enable()` 成功过
static uint8_t s_seq;         // 帧序号（每发一帧 +1）
static volatile bool s_tx_done;   // TX 完成中断到了
static volatile bool s_tx_fail;   // 发送失败中断到了
static volatile uint8_t s_tx_err; // 失败原因（`esp_ieee802154_tx_error_t`）

// ## 驱动要求我们必须提供的回调（都是**中断上下文**）
//
// 头文件里是 `extern void ...`（`esp_ieee802154.h:489-531`），驱动内部引用它们 ⇒
// 不定义就是链接期缺符号。中断里**只置标志、不打印**（printf 会走 UART 轮询，
// 在 ISR 里做重活是错的）；真正的日志在任务上下文（`zl_ieee802154_tx_broadcast`）里打。
void esp_ieee802154_transmit_done(const uint8_t *frame, const uint8_t *ack,
                                  esp_ieee802154_frame_info_t *ack_frame_info) {
  (void)frame;
  (void)ack;
  (void)ack_frame_info;
  s_tx_done = true;
}

void esp_ieee802154_transmit_failed(const uint8_t *frame, esp_ieee802154_tx_error_t error) {
  (void)frame;
  s_tx_err = (uint8_t)error;
  s_tx_fail = true;
}

void esp_ieee802154_transmit_sfd_done(uint8_t *frame) { (void)frame; }

// 接收侧：本文件不做接收（没有接收端，也还没做 MAC 收包过滤）。
// 回调仍然要定义（缺了就是链接期缺符号）；收到了就**立刻把缓冲交还驱动**，
// 不然驱动不会再上报下一帧。
void esp_ieee802154_receive_done(uint8_t *frame, esp_ieee802154_frame_info_t *frame_info) {
  (void)frame_info;
  if (frame != NULL) {
    (void)esp_ieee802154_receive_handle_done(frame);
  }
}

void esp_ieee802154_receive_sfd_done(void) {}

void esp_ieee802154_energy_detect_done(int8_t power) { (void)power; }

// 初始化（**幂等**）：开射频 + 定信道/PAN/短地址。任一步失败返回具名错误码并打印。
static uint32_t zl_ieee802154_init(void) {
  if (s_radio_on) {
    return ZL_IEEE802154_OK;
  }
  esp_err_t e = nvs_flash_init();
  if (e != ESP_OK) {
    printf("[802154] nvs_flash_init: 0x%x（继续：校准数据不会持久化）\r\n", (unsigned)e);
  }
  e = esp_ieee802154_enable();
  if (e != ESP_OK) {
    printf("[802154] esp_ieee802154_enable 失败: 0x%x\r\n", (unsigned)e);
    return ZL_IEEE802154_ERR_INIT;
  }
  // 信道 / PAN / 短地址：与 vendor sdkconfig 里 OpenThread 的那组值一致
  // （channel 15、PANID 0x1234），这样"底座"与将来的协议栈是同一个网。
  e = esp_ieee802154_set_channel(15);
  if (e != ESP_OK) {
    printf("[802154] set_channel(15) 失败: 0x%x\r\n", (unsigned)e);
    return ZL_IEEE802154_ERR_INIT;
  }
  e = esp_ieee802154_set_panid(0x1234);
  if (e != ESP_OK) {
    printf("[802154] set_panid(0x1234) 失败: 0x%x\r\n", (unsigned)e);
    return ZL_IEEE802154_ERR_INIT;
  }
  e = esp_ieee802154_set_short_address(0x1234);
  if (e != ESP_OK) {
    printf("[802154] set_short_address(0x1234) 失败: 0x%x\r\n", (unsigned)e);
    return ZL_IEEE802154_ERR_INIT;
  }
  s_radio_on = true;
  printf("[802154] 射频已开：channel=%u panid=0x%04x short=0x%04x txpower=%d dBm\r\n",
         (unsigned)esp_ieee802154_get_channel(), 0x1234u, 0x1234u,
         (int)esp_ieee802154_get_txpower());
  return ZL_IEEE802154_OK;
}

// `Ieee802154.tx_broadcast(payload) -> u32` 的实现。
// `payload` 是**字节**（ZL 没有字符串类型），`len` 由模板的 `{0:len}` 给。
uint32_t zl_ieee802154_tx_broadcast(const uint8_t *payload, uint32_t len) {
  if (payload == NULL || len == 0u || len > ZL_IEEE802154_PAYLOAD_MAX) {
    printf("[802154] tx_broadcast：载荷长度非法 len=%u（允许 1..%u 字节）\r\n", (unsigned)len,
           (unsigned)ZL_IEEE802154_PAYLOAD_MAX);
    return ZL_IEEE802154_ERR_ARG;
  }
  uint32_t rc = zl_ieee802154_init();
  if (rc != ZL_IEEE802154_OK) {
    return rc;
  }
  // 组帧（逐字节见文件头那张表）。
  uint8_t frame[ZL_IEEE802154_FRAME_MAX];
  frame[0] = (uint8_t)(ZL_IEEE802154_MHR_LEN + len); // PSDU 长度（FCS 由硬件加）
  frame[1] = 0x41;                                  // FCF 低字节
  frame[2] = 0x88;                                  // FCF 高字节（0x8841）
  frame[3] = s_seq++;                               // 序号
  frame[4] = 0x34;                                  // 目标 PAN 0x1234（LE）
  frame[5] = 0x12;
  frame[6] = 0xFF; // 目标短地址 0xFFFF = 广播
  frame[7] = 0xFF;
  frame[8] = 0x34; // 源短地址 0x1234（LE）
  frame[9] = 0x12;
  memcpy(&frame[10], payload, len);

  // 发出去：`cca = false`（广播帧不先做信道评估 —— 这里要的是"发"，不是"抢信道"）。
  s_tx_done = false;
  s_tx_fail = false;
  s_tx_err = 0xFF;
  esp_err_t e = esp_ieee802154_transmit(frame, false);
  if (e != ESP_OK) {
    printf("[802154] esp_ieee802154_transmit 失败: 0x%x\r\n", (unsigned)e);
    return ZL_IEEE802154_ERR_TX;
  }
  // 等 TX 完成 / 失败中断：**有界**（200 × 5 ms = 1 s）。一帧的空口时间只有几毫秒，
  // 1 s 没等到的意思就是"中断没来"，那要如实报超时，不能假装发成功。
  for (int i = 0; i < 200 && !s_tx_done && !s_tx_fail; i++) {
    vTaskDelay(pdMS_TO_TICKS(5));
  }
  if (s_tx_fail) {
    printf("[802154] TX failed（error=%u）\r\n", (unsigned)s_tx_err);
    return ZL_IEEE802154_ERR_TX;
  }
  if (!s_tx_done) {
    printf("[802154] 等 TX 完成中断超时（1 s）\r\n");
    return ZL_IEEE802154_ERR_TIMEOUT;
  }
  // TX 完成：把"发了什么"原样打出来（**长度 + 9 字节 MHR**），便于逐字节核对。
  //
  // 格式串与实参**必须逐个对上**：MHR 是 9 字节（`frame[1..9]`），`frame[0]` 是长度 ——
  // 所以是 1 个 `%u` + **9 个** `%02x`。这里曾经多写了一个 `%02x`（10 个说明符、9 个实参），
  // 真板上表现为行尾多出 `4115225e` 这种垃圾：第 10 个 `%02x` 读了一个不存在的寄存器实参
  // （未定义行为）。教训是"日志里的固定宽度字节数"也要跟着结构走，不能凭印象。
  printf("[802154] TX done：PSDU %u 字节，MHR %02x %02x %02x %02x %02x %02x %02x %02x %02x\r\n",
         (unsigned)frame[0], frame[1], frame[2], frame[3], frame[4], frame[5], frame[6],
         frame[7], frame[8], frame[9]);
  return ZL_IEEE802154_OK;
}

// `Ieee802154.channel() -> u32`：当前信道（11..26）；射频还没开 ⇒ 0（不编一个数）。
uint32_t zl_ieee802154_channel(void) {
  if (!s_radio_on) {
    return 0u;
  }
  return (uint32_t)esp_ieee802154_get_channel();
}

#endif // CONFIG_IDF_TARGET_ESP32C6
