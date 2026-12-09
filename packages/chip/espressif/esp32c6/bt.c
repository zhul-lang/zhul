// ESP32-C6 的 **BLE 广播（advertising）落地**（调用 esp-idf 的 Bluedroid 主机栈；本文件是本仓库自写）。
//
// 分工与 `wifi.c` 相同：语言层（`spec/stdlib.json` 的 `Bluetooth` 种类）只描述能力与签名；
// **真正的调用序列**在这一文件里。方法模板直接调这里的入口，因此**签名就是语言层的契约**，
// 声明在 `drivers.h` 的「Bluetooth」一节（具名状态码也在那里）。
//
// ## 凭什么这颗芯片能广播：`vendor/idf/` 里的三份预编译库
//
// `vendor/idf/idf.toml` 在程序**声明了 `Bluetooth` 外设**时把这三份归档加进链接
// （出处 / commit / 每份 SHA-256 见 `vendor/idf/SOURCE` §2.1）：
//
// | 归档 | 提供 | 为什么必须 |
// | --- | --- | --- |
// | `libbt.a` | **Bluedroid** 主机栈（`btc_*` / `btu_*` / `osi_*`）＋ `esp_bt_controller_*` | 公开 API（`esp_ble_gap_*` / `esp_bluedroid_*`）全在这里 |
// | `libble_app.a` | C6 的 **BLE 控制器**（`r_ble_controller_init` / `r_ble_hci_trans_*`） | `libbt.a` 里那批 `r_ble_*` 未定义符号由它补 |
// | `libbtbb.a` | BT 基带（`bt_bb_*`） | 控制器要 `bt_bb_set_le_tx_on_delay` 等；这份在 `esp32c6/ld/` 里，不在 `lib/` |
//
// **为什么用 Bluedroid 而不是 NimBLE**：这不是偏好，是**取证结论** —— 同一 commit 的
// `esp32c6/lib/` 里只有 `libbt.a`（Bluedroid）；`llvm-nm` 逐对象核过：`esp_bluedroid_init`
// / `esp_ble_gap_start_advertising` / `esp_bt_controller_init` **在**，而 `nimble_port_init`
// / `ble_gap_adv_start` / `esp_nimble_hci_init` **一个都没有**（`libble_app.a` 有 `ble_ll*`
// 对象，但那是控制器的链路层，不是 NimBLE 主机）。sdkconfig 里也是
// `# CONFIG_BT_NIMBLE_ENABLED is not set` —— 两处证据同向，所以选 Bluedroid。
//
// ## 调用序列（每一步都有出处；行号指本包 vendor 的头文件）
//
// | 步骤 | 调用 | 出处 |
// | --- | --- | --- |
// | 1 | `nvs_flash_init()` | Bluedroid 的配对/绑定信息走 NVS（`libbt.a` 的未定义符号里有 `nvs_open`/`nvs_set_blob`）；`nvs_flash/include/nvs_flash.h:65` |
// | 2 | `esp_bt_controller_init(&cfg)` | `bt/include/esp32c6/include/esp_bt.h`；`BT_CONTROLLER_INIT_CONFIG_DEFAULT()` 同文件 |
// | 3 | `esp_bt_controller_enable(ESP_BT_MODE_BLE)` | `esp_bt.h` 的 `esp_bt_mode_t` |
// | 4 | `esp_bluedroid_init()` / `esp_bluedroid_enable()` | `bt/host/bluedroid/api/include/api/esp_bt_main.h` |
// | 5 | `esp_ble_gap_register_callback(cb)` | `esp_gap_ble_api.h:1594` |
// | 6 | `esp_ble_gap_set_device_name(name)` | `esp_gap_ble_api.h:1867` |
// | 7 | `esp_ble_gap_config_adv_data(&adv)` | `esp_gap_ble_api.h:1618`；`esp_ble_adv_data_t` 见同文件 421-446 |
// | 8 | 等 `ESP_GAP_BLE_ADV_DATA_SET_COMPLETE_EVT`（回调里置标志） | 事件枚举 `esp_gap_ble_api.h:144` |
// | 9 | `esp_ble_gap_start_advertising(&params)` | `esp_gap_ble_api.h:1668`；`esp_ble_adv_params_t` 见同文件 403-416 |
//
// 广播参数：`ADV_TYPE_IND`（**可连接的非定向广播**）+ 三个信道全开 + 公共地址 —— 手机
// 「蓝牙」列表里看到的那一行，就是这条 IND 广播里的 **Complete Local Name**
// （`include_name = true`，见 `esp_ble_adv_data_t.include_name`）。
//
// ## 可验证目标与**边界**（如实标注）
//
// 目标：串口打印 `BLE advertising as ZL-C6-BLE`，且手机蓝牙列表里出现 **ZL-C6-BLE**。
// 串口那一行只证明"我们把 start_advertising 调下去了、返回 0"；**真的在空口上发射**
// 的唯一证据是第二件（手机扫到）。验证状态写在 `examples/ble-advertise-c6/README.md`，
// 本文不宣称"已验证"。
//
// **没有实现**（故意不声明符号，用了就在链接期点名）：
//   · GATT 服务/特征值（`esp_ble_gatts_*`）：广播里没有服务，手机只能看到名字；
//   · 连接/配对/绑定；
//   · 主动扫描（`esp_ble_gap_start_scanning`）—— 这颗芯片当前只做"发广播"这一面。

// ### 构建门禁（**裸机档不参与编译**）
//
// 与 `wifi.c` 同一条：`zl build` 会把芯片包目录下的 `bt.c` **无条件**编进来，而裸机 C6
// 示例（`examples/blink-c6`）没有 IDF 的头文件搜索路径 ⇒ 不加这个门就会在
// `#include <esp_bt.h>` 处报 "file not found"，把一条本来好好的裸机构建弄坏。
// `CONFIG_IDF_TARGET_ESP32C6` 由 `vendor/idf/sdkconfig.h` 经 `-include` 带进来，
// **只有 IDF 构建才有** ⇒ 裸机档这里编译成一个空翻译单元（产物逐字节不变）。
#if defined(CONFIG_IDF_TARGET_ESP32C6)

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

#include <esp_bt.h>
#include <esp_bt_main.h>
#include <esp_gap_ble_api.h>
#include <freertos/FreeRTOS.h>
#include <freertos/task.h>
#include <nvs_flash.h>

// 具名状态码（`ZL_BT_OK` / `ZL_BT_ERR_*`）与姓名长度契约（`ZL_BT_NAME_MAX`）来自
// `drivers.h` —— **唯一来源**（cgen 也按它判断这个芯片包有没有 BLE HAL）。
// 这里 include 它而不是重抄一遍数字：两处各写一套迟早对不上（`wifi.c` 同一条做法）。
#include "drivers.h"

// 打印：本仓库的 freestanding `printf`（`vendor/idf/src/zl_esp_libc.c` →
// 芯片包的 `zl_console_write` → ROM 的 `uart_tx_one_char2` → UART0 → 板上的 CH343）。
// 不用 IDF 的 log 宏（那套要走 esp_log 的等级过滤与 vprintf）。
int printf(const char *fmt, ...);

// ## 状态（单实例：一颗芯片只有一个 BT 控制器，`esp_bt_controller_*` 是全局单例）
static bool s_bt_inited;                 // 初始化序列跑完过
static volatile bool s_adv_cfg_done;     // `ESP_GAP_BLE_ADV_DATA_SET_COMPLETE_EVT` 到了
static volatile uint8_t s_adv_cfg_status;// 那次事件的 `esp_bt_status_t`
static volatile bool s_adv_on;           // `esp_ble_gap_start_advertising` 返回过 0

// GAP 事件回调。**在 BTC 任务的上下文里跑**（不是中断），所以下面的标志用 volatile
// 就够：主循环轮询它，不用跨任务同步原语（也没有第二个写者）。
static void zl_bt_gap_cb(esp_gap_ble_cb_event_t event, esp_ble_gap_cb_param_t *param) {
  switch (event) {
  case ESP_GAP_BLE_ADV_DATA_SET_COMPLETE_EVT:
    s_adv_cfg_status = param->adv_data_cmpl.status;
    s_adv_cfg_done = true;
    break;
  case ESP_GAP_BLE_ADV_START_COMPLETE_EVT:
    // 启动结果也记在 `s_adv_on` 上：0 = 真的开起来了。失败就把标志清掉，不假装。
    s_adv_on = (param->adv_start_cmpl.status == ESP_BT_STATUS_SUCCESS);
    break;
  default:
    break;
  }
}

// 初始化序列（**幂等**：重复调用直接返回 0）。
// 任一步失败都返回具名错误码并打印那一步 + `esp_err_t` 的十六进制 —— 不静默继续。
static uint32_t zl_bt_init(void) {
  if (s_bt_inited) {
    return ZL_BT_OK;
  }
  // ① NVS：Bluedroid 的绑定信息要存在这里。读不到/擦不干净**不致命**（广播不需要它），
  //    但要如实打印 —— 不把失败当成功。
  esp_err_t e = nvs_flash_init();
  if (e != ESP_OK) {
    printf("[bt] nvs_flash_init: 0x%x（继续：广播不需要 NVS，绑定信息不会持久化）\r\n",
           (unsigned)e);
  }
  // ② 控制器：`BT_CONTROLLER_INIT_CONFIG_DEFAULT()` 是 esp_bt.h 给的缺省配置
  //    （任务栈/优先级/HCI 缓冲全按 vendor 的 sdkconfig 编进去的那份来）。
  esp_bt_controller_config_t cfg = BT_CONTROLLER_INIT_CONFIG_DEFAULT();
  e = esp_bt_controller_init(&cfg);
  if (e != ESP_OK) {
    printf("[bt] esp_bt_controller_init 失败: 0x%x\r\n", (unsigned)e);
    return ZL_BT_ERR_INIT;
  }
  // ③ 只开 BLE（`ESP_BT_MODE_CLASSIC_BT` 没开：sdkconfig 里 classic 是关的，
  //    所以这里也不需要 `esp_bt_controller_mem_release(ESP_BT_MODE_CLASSIC_BT)`）。
  e = esp_bt_controller_enable(ESP_BT_MODE_BLE);
  if (e != ESP_OK) {
    printf("[bt] esp_bt_controller_enable(BLE) 失败: 0x%x\r\n", (unsigned)e);
    return ZL_BT_ERR_INIT;
  }
  // ④ Bluedroid 主机栈。
  e = esp_bluedroid_init();
  if (e != ESP_OK) {
    printf("[bt] esp_bluedroid_init 失败: 0x%x\r\n", (unsigned)e);
    return ZL_BT_ERR_INIT;
  }
  e = esp_bluedroid_enable();
  if (e != ESP_OK) {
    printf("[bt] esp_bluedroid_enable 失败: 0x%x\r\n", (unsigned)e);
    return ZL_BT_ERR_INIT;
  }
  // ⑤ GAP 回调：广播数据配置完成的事件从这条回调回来。
  e = esp_ble_gap_register_callback(zl_bt_gap_cb);
  if (e != ESP_OK) {
    printf("[bt] esp_ble_gap_register_callback 失败: 0x%x\r\n", (unsigned)e);
    return ZL_BT_ERR_INIT;
  }
  s_bt_inited = true;
  printf("[bt] 控制器 + Bluedroid 已就绪（BLE only）\r\n");
  return ZL_BT_OK;
}

// `Bluetooth.ble_advertise(name) -> u32` 的实现。
// `name` 是**字节**（ZL 没有字符串类型），`len` 由模板的 `{0:len}` 给。
uint32_t zl_bt_ble_advertise(const uint8_t *name, uint32_t len) {
  // 实参校验：空名字 / 超长都**拒绝**，不截断（截断会让"我设的名字"和"空口上的名字"
  // 悄悄不一样）。上限 26 由 BLE 的广播包容量算出来：31 字节 - Flags AD(3) - 名字 AD 头(2)。
  if (name == NULL || len == 0u || len > ZL_BT_NAME_MAX) {
    printf("[bt] ble_advertise：名字长度非法 len=%u（允许 1..%u 字节）\r\n", (unsigned)len,
           (unsigned)ZL_BT_NAME_MAX);
    return ZL_BT_ERR_ARG;
  }
  if (s_adv_on) {
    // 幂等：已经在广播就直接返回 0（不重启射频、不重复打日志）。
    return ZL_BT_OK;
  }
  uint32_t rc = zl_bt_init();
  if (rc != ZL_BT_OK) {
    s_adv_cfg_done = false;
    return rc;
  }
  // 设备名：NUL 结尾的一份本地副本（`esp_ble_gap_set_device_name` 要 `const char *`）。
  char dev_name[ZL_BT_NAME_MAX + 1];
  memcpy(dev_name, name, len);
  dev_name[len] = '\0';
  esp_err_t e = esp_ble_gap_set_device_name(dev_name);
  if (e != ESP_OK) {
    printf("[bt] esp_ble_gap_set_device_name 失败: 0x%x\r\n", (unsigned)e);
    return ZL_BT_ERR_ADV;
  }
  // 广播数据：**包含设备名**（`include_name`）与 TX power，flags 用「通用可发现 +
  // 不支持 BR/EDR」—— 手机在「蓝牙」列表里看到的就是 `include_name` 展开成的
  // Complete Local Name。
  esp_ble_adv_data_t adv;
  memset(&adv, 0, sizeof(adv));
  adv.set_scan_rsp = false;
  adv.include_name = true;
  adv.include_txpower = true;
  adv.min_interval = 0x0006; // 7.5 ms（单位 1.25 ms）
  adv.max_interval = 0x0010; // 20 ms
  adv.appearance = 0;
  adv.manufacturer_len = 0;
  adv.p_manufacturer_data = NULL;
  adv.service_data_len = 0;
  adv.p_service_data = NULL;
  adv.service_uuid_len = 0;
  adv.p_service_uuid = NULL;
  adv.flag = (ESP_BLE_ADV_FLAG_GEN_DISC | ESP_BLE_ADV_FLAG_BREDR_NOT_SPT);
  s_adv_cfg_done = false;
  s_adv_cfg_status = 0xFF;
  e = esp_ble_gap_config_adv_data(&adv);
  if (e != ESP_OK) {
    printf("[bt] esp_ble_gap_config_adv_data 失败: 0x%x\r\n", (unsigned)e);
    return ZL_BT_ERR_ADV;
  }
  // 等「广播数据配置完成」事件：**有界**（200 × 10 ms = 2 s）。
  // 这是回调路径，不 sleep 死等；超时就如实返回超时码，不硬着头皮 start。
  for (int i = 0; i < 200 && !s_adv_cfg_done; i++) {
    vTaskDelay(pdMS_TO_TICKS(10));
  }
  if (!s_adv_cfg_done) {
    printf("[bt] 等 ESP_GAP_BLE_ADV_DATA_SET_COMPLETE_EVT 超时（2 s）\r\n");
    return ZL_BT_ERR_TIMEOUT;
  }
  if (s_adv_cfg_status != ESP_BT_STATUS_SUCCESS) {
    printf("[bt] 广播数据配置失败 status=%u\r\n", (unsigned)s_adv_cfg_status);
    return ZL_BT_ERR_ADV;
  }
  // 开广播：可连接的非定向广播、三个信道全开、公共地址、不做白名单过滤。
  esp_ble_adv_params_t params;
  memset(&params, 0, sizeof(params));
  params.adv_int_min = 0x20; // 20 ms（单位 0.625 ms）—— 手机扫到得快一些
  params.adv_int_max = 0x40; // 40 ms
  params.adv_type = ADV_TYPE_IND;
  params.own_addr_type = BLE_ADDR_TYPE_PUBLIC;
  params.channel_map = ADV_CHNL_ALL;
  params.adv_filter_policy = ADV_FILTER_ALLOW_SCAN_ANY_CON_ANY;
  e = esp_ble_gap_start_advertising(&params);
  if (e != ESP_OK) {
    printf("[bt] esp_ble_gap_start_advertising 失败: 0x%x\r\n", (unsigned)e);
    return ZL_BT_ERR_ADV;
  }
  // 启动事件是异步的（`ADV_START_COMPLETE`），但 `esp_ble_gap_start_advertising` 返回
  // 0 已经是"请求被接受"；空口上真的在发要等下一次广播被发出去（手机扫到才算证据）。
  s_adv_on = true;
  printf("[bt] BLE advertising as %s\r\n", dev_name);
  return ZL_BT_OK;
}

// `Bluetooth.advertising() -> u32`：1 = 正在广播（start 返回过 0），0 = 没有。
// 这是一个**状态查询**，不是"发射证据"（发射证据只有手机扫到）。
uint32_t zl_bt_advertising(void) { return s_adv_on ? 1u : 0u; }

// `Bluetooth.stop() -> u32`：停广播（0 = 已停或本来就没在广播）。
uint32_t zl_bt_stop(void) {
  if (!s_bt_inited) {
    return ZL_BT_ERR_NOT_INIT;
  }
  if (!s_adv_on) {
    return ZL_BT_OK;
  }
  esp_err_t e = esp_ble_gap_stop_advertising();
  if (e != ESP_OK) {
    printf("[bt] esp_ble_gap_stop_advertising 失败: 0x%x\r\n", (unsigned)e);
    return ZL_BT_ERR_ADV;
  }
  s_adv_on = false;
  printf("[bt] 广播已停\r\n");
  return ZL_BT_OK;
}

#endif // CONFIG_IDF_TARGET_ESP32C6
