// ESP32-C6 的 **Zigbee（ZBOSS）协调器起栈落地**（调用 Espressif 的 esp-zigbee-lib；
// 本文件是本仓库自写）。
//
// 分工与 `wifi.c` / `bt.c` / `ieee802154.c` 相同：语言层（`spec/stdlib.json` 的 `Zigbee`
// 种类）只描述能力与签名；**真正的调用序列**在这一文件里。声明在 `drivers.h` 的
// 「Zigbee」一节。
//
// ## 这是什么
//
// 让这颗芯片**自己建一个 Zigbee 网络并当协调器（Coordinator / ZC）**：初始化协议栈 →
// 注册一个端点（Basic + Identify 两个簇）→ 起栈 → 发 BDB 建网请求 → 报 PAN ID / 信道 /
// 角色。单节点自成一网：真实上电后 BDB 的 network formation 会挑一个空闲信道、
// 给自己分配 0x0000 的短地址，PAN ID 由协议栈随机取。
//
// ## 凭什么这颗芯片能做：`vendor/idf/` 里的三份预编译归档 + 两棵头文件树
//
// `vendor/idf/idf.toml` 在程序**声明了 `Zigbee` 外设**时把这三份归档加进链接
// （出处 / commit / 每份 SHA-256 见 `vendor/idf/SOURCE.md` §2.3 与文末附录）：
//
// | 归档 | 提供 | 为什么必须 |
// | --- | --- | --- |
// | `libesp_zb_api_zczr.a` | `esp_zb_*` 公开 API（`esp_zb_init` / `esp_zb_start` / `esp_zb_get_pan_id` …） | 就是这一层的 API 实现（ZC/ZR 档） |
// | `libzboss_stack.zczr.a` | ZBOSS 协议栈本体（`zb_*`，NWK/APS/ZDO/BDB/ZCL） | 建网、路由、安全都在这里 |
// | `libzboss_port.a` | ESP 平台移植层（`esp_zb_platform_config` / `zb_osif_*` / NVRAM 适配） | 协议栈与 ESP32-C6 的 802.15.4 射频、NVS、FreeRTOS 之间的桥 |
//
// 头文件：`include/espressif__esp-zigbee-lib/include/`（公开 API）＋
// `include/espressif__esp-zboss-lib/include/`（ZBOSS 的配置/类型头，`esp_zigbee_core.h`
// 第 13 行 include 的 `zb_config_platform.h` 就在这一棵里）。
//
// ## 调用序列（每一步都有出处；头文件是本包 vendor 的）
//
// | 步骤 | 调用 | 出处 |
// | --- | --- | --- |
// | 1 | `nvs_flash_init()` | ZBOSS 的网络参数（PAN/信道/密钥/帧计数器）存 NVS，否则每次上电都是新设备 |
// | 2 | `esp_zb_platform_config(&cfg)`（`ZB_RADIO_MODE_NATIVE` + `ZB_HOST_CONNECTION_MODE_NONE`） | `zb_config_platform.h:133`；**必须显式给**：不调用时那份配置是全零，等于"没配平台"，不靠默认值蒙 |
// | 3 | `esp_zb_init(&nwk_cfg)`（`ESP_ZB_DEVICE_TYPE_COORDINATOR`、`max_children = 10`） | `esp_zigbee_core.h:429`；`esp_zb_cfg_t` 见同文件 `:180-187` |
// | 4 | `esp_zb_ep_list_create()` / `esp_zb_zcl_cluster_list_create()` / `esp_zb_basic_cluster_create()` / `esp_zb_identify_cluster_create()` / `esp_zb_cluster_list_add_basic_cluster()` / `esp_zb_cluster_list_add_identify_cluster()` / `esp_zb_ep_list_add_ep()` / `esp_zb_device_register()` | `esp_zigbee_endpoint.h:20/34`、`esp_zigbee_cluster.h:21/48/70/470/498`、`esp_zigbee_core.h:?`（`esp_zb_device_register`）—— 协议栈要求**至少一个端点**（否则 `esp_zb_start` 里没有 device context） |
// | 5 | `esp_zb_set_primary_network_channel_set(ESP_ZB_TRANSCEIVER_ALL_CHANNELS_MASK)` | `esp_zigbee_core.h:442`；掩码 `0x07FFF800` = 信道 11..26（同文件 `:32`） |
// | 6 | `esp_zb_start(false)` | `esp_zigbee_core.h:648`；`false` = no-autostart（**立刻返回**，不自己建网），我们要在建网前打印一行日志 |
// | 7 | `esp_zb_main_loop_iteration()`（任务里**无限循环**） | 同文件 `:673`："Must be called after esp_zb_init() and esp_zb_start()"，栈不在 `esp_zb_start` 里跑 |
// | 8 | `esp_zb_bdb_start_top_level_commissioning(ESP_ZB_BDB_MODE_NETWORK_FORMATION)` | 同文件 `:564`；在 `ESP_ZB_ZDO_SIGNAL_SKIP_STARTUP` 信号来了之后调（那是"栈已起、可以做业务"的时刻） |
// | 9 | `esp_zb_app_signal_handler()`（**协议栈回调，由应用实现**） | 同文件 `:701`；缺了就是链接期缺符号。信号类型见 `zdo/esp_zigbee_zdo_common.h:47-139` |
// | 10 | `esp_zb_get_pan_id()` / `esp_zb_get_current_channel()` / `esp_zb_get_short_address()` / `esp_zb_get_network_device_role()` | `nwk/esp_zigbee_nwk.h:220/226/186/265` |
//
// ## 线程模型（为什么 `start` 是"立刻返回"）
//
// `esp_zb_start()` 自己**不阻塞**（见上面第 6 步的原文），但 `esp_zb_main_loop_iteration()`
// 的调用方必须一直转 —— 那是协议栈的"心跳"。所以：
//   · `zl_zigbee_start_coordinator()` 内部 `xTaskCreate` 起一个任务，任务里做
//     步骤 2..7，然后无限循环第 7 步；**本函数只等一个"栈起来了"的标志（有界 3 s）**
//     就返回，把主循环还给 ZL 的 `main`；
//   · 建网是**异步**的：`zl_zigbee_pan_id()` / `channel()` / `role()` 在形成网络之前
//     返回 0（"还没有网"），不是编一个数。
//
// ## 如实标注的三条边界
//
// 1. **没有组网对端**：本机只有一块 C6 ⇒ 验证停在"协调器自己形成了网络"（PAN/信道/
//    短地址都是从协议栈读回来的），"另一个节点加入"没有验证；
// 2. **没有 ZCL 业务面**：只注册 Basic + Identify 两个簇（协议栈的最低要求），
//    开关/传感器这些簇与属性读写都没有做；
// 3. **NVS 里的网络参数会留到下次上电**：同一个二进制第二次启动会**认**上次的网络
//    （BDB 的 `DEVICE_REBOOT` 分支），这是我们想要的语义（协调器重启不掉网），
//    但想"每次都新建"要先擦 NVS —— 日志里的 `signal` 会如实区分这两种情况。
//
// ## 构建门禁（**裸机档不参与编译**）—— 与 `wifi.c` / `bt.c` / `ieee802154.c` 同一条
//
// 裸机 C6 示例（`examples/blink-c6`）没有 IDF 的头文件搜索路径 ⇒ 不加这个门会在
// `#include <esp_zigbee_core.h>` 处报 "file not found"。
// `CONFIG_IDF_TARGET_ESP32C6` 由 `vendor/idf/sdkconfig.h` 经 `-include` 带进来，
// 只有 IDF 构建才有 ⇒ 裸机档是空翻译单元（产物逐字节不变）。
#if defined(CONFIG_IDF_TARGET_ESP32C6)

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

#include <stdint.h>      // uintptr_t（诊断打印用）
#include <errno.h>       // __errno()：本仓库 libc 的 errno 槽（VFS 转接要把它当第一个实参）
#include <sys/types.h> // ssize_t（下面那组 VFS 转接要用；`zl-libc/sys/types.h`）

#include <esp_zigbee_core.h>
#include <freertos/FreeRTOS.h>
#include <freertos/task.h>
#include <nvs_flash.h>

// 具名状态码（`ZL_ZIGBEE_OK` / `ZL_ZIGBEE_ERR_*` / `ZL_ZIGBEE_ROLE_*`）来自
// `drivers.h` —— **唯一来源**（cgen 也按它判断这个芯片包有没有 Zigbee HAL）。
#include "drivers.h"

// 打印：本仓库的 freestanding `printf`（`vendor/idf/src/zl_esp_libc.c`）。
int printf(const char *fmt, ...);

// `esp_vfs_dev_uart_register()`：注册 UART 控制台的 VFS（fds 0/1/2）。
// 原型出自 esp-idf 的 `components/vfs/include/esp_vfs_dev.h`（本包没有 vendor 那个头，
// 函数体在 `libvfs.a` 的 `vfs_uart.c.obj` 里）。为什么需要它见任务里的 ②。
void esp_vfs_dev_uart_register(void);

// 协议栈任务的栈深（字节；ESP-IDF 的 `xTaskCreate` 在 ESP 上按字节算）。
// ZBOSS 的 main loop 会调 NVRAM / MAC / APS 的一串回调，4 KiB 在 IDF 例程里常见，
// 这里给 8 KiB：**这块板子有 512 KiB SRAM，没必要在栈上省**（不够时的表现是
// `***ERROR*** A stack overflow in task`，一眼能看出来）。
#define ZL_ZIGBEE_TASK_STACK 8192u
// 任务优先级：与 IDF 例程同一个数（5）。ZL 的 `main` 在 `app_main` 那个任务里，
// 优先级 1 ⇒ 协议栈任务能抢占它，`esp_zb_main_loop_iteration` 不会被饿死。
#define ZL_ZIGBEE_TASK_PRIO 5
// 等"栈已起 / 建网完成"的两段有界时间
#define ZL_ZIGBEE_START_TIMEOUT_MS 3000u
#define ZL_ZIGBEE_FORM_TIMEOUT_MS 10000u
// 每次 main loop 之间的让出（1 tick = 10 ms）：`esp_zb_main_loop_iteration()` 自己会
// 在内部阻塞（select/task notification），这里的延时只保证**空转时不吃满 CPU**。
#define ZL_ZIGBEE_LOOP_DELAY_MS 10u

// 单实例状态（一颗芯片只有一个 Zigbee 栈；`esp_zb_*` 是全局单例）。
static volatile bool s_task_started;  // `esp_zb_start(false)` 返回过 0
static volatile bool s_task_failed;   // 任务里任一步失败（已打印原因）
static volatile bool s_net_formed;    // BDB 建网成功（PAN/信道/短地址有效）
static volatile uint16_t s_pan_id;    // 形成网络时从协议栈读回的 PAN ID
static volatile uint8_t s_channel;    // 同上：信道（11..26）
static volatile uint16_t s_short;     // 同上：本机短地址（协调器 = 0x0000）

// 建网失败后的重试回调（定义在信号回调后面；这里先声明，因为信号回调里要引用它）。
static void zl_zigbee_retry_formation_cb(uint8_t param);

// `esp_zb_app_signal_handler()`：**协议栈回调**（由应用实现，缺了就是链接期缺符号）。
// 它跑在协议栈任务上下文 ⇒ **可以直接调 `esp_zb_*` API**（头文件明说：回调里不用加锁）。
//
// 只处理三个信号，其余原样忽略（不打印 —— 那会把串口刷满）：
//   · `ESP_ZB_ZDO_SIGNAL_SKIP_STARTUP`：栈已起（`esp_zb_start(false)` 的回执）⇒ **发起建网**；
//   · `ESP_ZB_BDB_SIGNAL_FORMATION`：建网的结果（`esp_err_status` 说成败）；
//   · `ESP_ZB_BDB_SIGNAL_DEVICE_REBOOT`：从 NVS 认回了上次的网络（同一份固件第二次上电）。
void esp_zb_app_signal_handler(esp_zb_app_signal_t *signal_s) {
  if (signal_s == NULL || signal_s->p_app_signal == NULL) {
    return;
  }
  const uint32_t sig = *signal_s->p_app_signal;
  const esp_err_t err = signal_s->esp_err_status;
  switch (sig) {
  case ESP_ZB_ZDO_SIGNAL_SKIP_STARTUP:
    printf("[zb] 协议栈已起（ZDO_SIGNAL_SKIP_STARTUP）⇒ 发起 BDB 建网\r\n");
    // 建网请求本身也是异步的：结果从下面的 FORMATION 信号回来。
    esp_zb_bdb_start_top_level_commissioning(ESP_ZB_BDB_MODE_NETWORK_FORMATION);
    break;
  case ESP_ZB_BDB_SIGNAL_FORMATION:
    if (err == ESP_OK) {
      s_pan_id = esp_zb_get_pan_id();
      s_channel = esp_zb_get_current_channel();
      s_short = esp_zb_get_short_address();
      s_net_formed = true;
      // **`role=coordinator` 这一行是"网络真的起来了"的证据**：PAN/信道/短地址三个值
      // 都是从协议栈**读回来**的（不是我们打印的实参），且短地址 0x0000 是 Zigbee 规范
      // 里协调器的固定地址。
      printf("[zb] role=coordinator pan=0x%04x channel=%u short=0x%04x\r\n", (unsigned)s_pan_id,
             (unsigned)s_channel, (unsigned)s_short);
    } else {
      printf("[zb] 建网失败（BDB_SIGNAL_FORMATION err=0x%x）；5 s 后重试\r\n", (unsigned)err);
      // 重试用协议栈自己的调度器（回调里不能 `vTaskDelay`：会挡住 main loop）。
      esp_zb_scheduler_alarm((esp_zb_callback_t)zl_zigbee_retry_formation_cb, 0, 5000);
    }
    break;
  case ESP_ZB_ZDO_SIGNAL_DEVICE_ANNCE: {
    // 有子设备加入/通告（本机单板测不到；留给"第二块板"那一步的观测点）。
    // `esp_zb_app_signal_get_params()` 的参数结构与信号一一对应（`esp_zigbee_core.h:709`，
    // 结构体见 `zdo/esp_zigbee_zdo_common.h` 的 `esp_zb_zdo_signal_device_annce_params_s`）。
    esp_zb_zdo_signal_device_annce_params_t *p =
        (esp_zb_zdo_signal_device_annce_params_t *)esp_zb_app_signal_get_params(
            signal_s->p_app_signal);
    if (p != NULL) {
      printf("[zb] 子设备入网：short=0x%04x\r\n", (unsigned)p->device_short_addr);
    }
    break;
  }
  case ESP_ZB_BDB_SIGNAL_DEVICE_REBOOT:
    s_pan_id = esp_zb_get_pan_id();
    s_channel = esp_zb_get_current_channel();
    s_short = esp_zb_get_short_address();
    s_net_formed = (err == ESP_OK);
    printf("[zb] 从 NVS 认回上次的网络：role=coordinator pan=0x%04x channel=%u short=0x%04x\r\n",
           (unsigned)s_pan_id, (unsigned)s_channel, (unsigned)s_short);
    break;
  default:
    break;
  }
}

// 建网失败后的重试（协议栈调度器回调；`param` 没用）。
static void zl_zigbee_retry_formation_cb(uint8_t param) {
  (void)param;
  printf("[zb] 重试 BDB 建网\r\n");
  esp_zb_bdb_start_top_level_commissioning(ESP_ZB_BDB_MODE_NETWORK_FORMATION);
}

// 占位 fd（`eventfd` 的 0 号），我们从不读写它 —— 见任务里 ② 的说明。
static int s_evfd_pad = -1;

// `eventfd` 的 VFS 注册与创建（原型见任务里 ②）。
typedef struct {
  uint32_t max_fds; // `esp_vfs_eventfd_config_t.max_fds`（单字段，同形）
} zl_eventfd_cfg_t;
esp_err_t esp_vfs_eventfd_register(const zl_eventfd_cfg_t *config);
int eventfd(unsigned int initval, int flags);

// 占住 VFS 的 0 号 fd：注册 eventfd 的 VFS（max_fds = 3）→ 建一个 eventfd（拿到 0）。
static void zl_zigbee_reserve_fd0(void) {
  if (s_evfd_pad >= 0) {
    return;
  }
  zl_eventfd_cfg_t cfg = {0};
  cfg.max_fds = 3;
  const esp_err_t e = esp_vfs_eventfd_register(&cfg);
  if (e != ESP_OK) {
    // 已经注册过（`ESP_ERR_INVALID_STATE`）也能继续：下面的 eventfd() 照样能拿到 fd。
    printf("[zb] esp_vfs_eventfd_register: 0x%x（继续）\r\n", (unsigned)e);
  }
  s_evfd_pad = eventfd(0u, 0);
  printf("[zb] 占位 fd=%d（ZBOSS 的事件 fd 会是下一个）\r\n", s_evfd_pad);
}

// ══ 诊断（问题 2：为什么 `esp_zb_init()` 里的 `esp_partition_find_first` 拿到 NULL）══
//
// 先把**失败面**从归档里读清楚：`libesp_partition.a` 的 `partition.c.obj`
// （本机 `llvm-objdump -d` 的 `esp_partition_find`）——
//
//   42008f6a  lw   a5, 0x8(s3)        ; s3 = 分区表链表头（BSS 全局）
//   42008f80  beqz a5, ensure_partitions_loaded
//   42008f8a  li   a0, 0x14           ; 迭代器 = 20 字节
//   42008f8e  call malloc
//   42008f94  beqz a0, .L68           ; ← malloc 失败 ⇒ 返回 NULL
//   ...
//   42008fd6  beq  s1, s0, ...        ; 还要比 type/subtype/标签，不命中 ⇒ 返回 NULL
//
// ⇒ `find_first()` 返回 NULL 只有两条路：**① `malloc(0x14)` 失败（堆空了）；
// ② 表里没有匹配的条目（type / subtype / 标签）**。两条路的修法完全不同，
// 所以下面一次打印**四条独立事实**，在同一个上下文里对拍：
//
//   · `heap_free`：`heap_caps_get_free_size(MALLOC_CAP_8BIT)`（`libheap.a`）；
//   · `by_name`  ：`find_first(1, 0x81, "zb_storage")`（ZBOSS 那次调用的同一组实参）；
//   · `by_type`  ：`find_first(1, 0x81, NULL)`（**不比较标签**，只按 type/subtype 找）；
//   · `m20`      ：单独 `malloc(0x14)`（迭代器的大小）——看堆还能不能给 20 字节。
//
// 判读：`m20 == NULL` ⇒ 堆空了；`m20 != NULL && by_type == NULL` ⇒ 表里没有条目；
//       `by_type != NULL && by_name == NULL` ⇒ 标签比较失败（表在、名字对不上）。
//
// **2026-10-21 真板实测（本节的结论）**：这个函数在 `__assert_func()` 里打出的原文是
//
//   [probe:at-assert] heap_free=418508 m20=0x40819c4c by_name=0x4087cf18 by_type=0x4087cf18
//   [probe:at-assert] entry type=1 sub=0x81 addr=0x1f0000 size=0x10000 label='zb_storage'
//
// —— 堆 418 KB 空、`malloc(0x14)` 成功、`zb_storage` 那次 `find_first` **在同一时刻返回
// 非 NULL**。⇒ `zb_osif_nvram_init()` 里失败的不是它，而是**同一函数里的第二次查找**：
//
//   4206965e  call esp_partition_find_first(1, 0x81, "zb_storage")   ; .L13：NULL ⇒ assert
//   4206966e  bnez a0, .LVL15
//   4206968e  call esp_partition_find_first(1, 0x81, "zb_fct")       ; ← 这一次是 NULL
//   4206969e  beqz a0, .L13                                          ; ← 同一个 assert 块
//
// 两次失败**返回地址完全相同**（都从 `.L13` 的 `jalr` 返回 0x42069680）⇒ 上一轮"按 RA 反查
// 出来是 zb_storage"的结论是**不可判定的**，真正缺的是 `zb_fct`（分区表里没有这一条，
// 见 `chip.toml` 的 `[boot.idf.partition.zb_fct]`）。这里把 `by_fct` 也打出来 —— 补上
// 那一条之后它从 NULL 变成非 NULL（真板原文 `by_fct=0x4087cf18`，见 README §4.1）。
//
// 位置：`esp_zb_init()` **之前**一次（`pre-init`）、**之后**一次（`post-init`，
// 能走到才打）、以及 `__assert_func()` 里一次（`at-assert` —— 那是失败发生的**那一刻**、
// 同一个任务/同一份堆状态，最有价值的一枪）。
typedef struct {          // `esp_partition_t` 的前缀（`esp_partition.h:127-137` 的同形拷贝）
  void *flash_chip;       //  0
  int type;               //  4
  int subtype;            //  8
  uint32_t address;       // 12
  uint32_t size;          // 16
  uint32_t erase_size;    // 20
  char label[17];         // 24
} zl_part_prefix_t;

// 只声明本文件额外用到的外部符号（`esp_partition_find_first` 的原型已经在
// `<esp_partition.h>` 里 —— 它经 `drivers.h` / `esp_zigbee_core.h` 被带进来，直接用）。
size_t heap_caps_get_free_size(uint32_t caps);
void *malloc(size_t n);
void free(void *p);

// 起栈前拿到的那一次（用来和 assert 时刻的返回值对比：同一个指针 ⇒ 条目没被挪/没被改）。
static const void *s_probe_pre_name;
static const void *s_probe_pre_type;

static void zl_zb_probe(const char *tag) {
  const size_t heap_free = heap_caps_get_free_size(4u /* MALLOC_CAP_8BIT = 1<<2 */);
  // 注意顺序：先测 malloc（不受 find 影响），再测两次 find（它们自己会 malloc/free 迭代器）。
  void *m20 = malloc(0x14);
  if (m20 != NULL) {
    free(m20);
  }
  const void *by_name = esp_partition_find_first(1 /* data */, 0x81 /* fat */, "zb_storage");
  const void *by_type = esp_partition_find_first(1, 0x81, NULL);
  const void *by_fct = esp_partition_find_first(1, 0x81, "zb_fct");
  printf("[probe:%s] heap_free=%u m20=%p by_name=%p by_type=%p by_fct=%p\r\n", tag,
         (unsigned)heap_free, m20, by_name, by_type, by_fct);
  if (by_type != NULL) {
    const zl_part_prefix_t *p = (const zl_part_prefix_t *)by_type;
    printf("[probe:%s] entry type=%d sub=0x%02x addr=0x%x size=0x%x label='%s'\r\n", tag, p->type,
           (unsigned)p->subtype, (unsigned)p->address, (unsigned)p->size, p->label);
  }
  // 只认 "pre-init"（`p` `r`）：`post-init` 也以 `p` 开头，别把"之后的"当成"之前的"。
  if (tag != NULL && tag[0] == 'p' && tag[1] == 'r') {
    s_probe_pre_name = by_name;
    s_probe_pre_type = by_type;
  }
}

// 协议栈任务：初始化 → 注册端点 → 起栈 → **无限转 main loop**。
static void zl_zigbee_task(void *arg) {
  (void)arg;

  // ② 先给 VFS 表占一个 fd（**必须的一步**，真板踩过）。
  //
  // ZBOSS 的 `zb_esp_init()` 在 `eventfd(0, EFD_NONBLOCK)` 之后断言拿到的 **fd > 0**
  // （`zb_esp_osif.c:160` 那条 `zb_assert`）。而 `eventfd()` 拿的是 VFS 全局表里
  // **第一个空闲号**：在 IDF 的正常启动序列里，`esp_vfs_dev_uart_register()` 先把
  // 控制台的 fds 0/1/2 占掉，事件 fd 才会是 3；我们的构建没有 IDF 的启动序列
  // （入口是 `call_start_cpu0` + 自己的 `app_main`，控制台走 ROM 的
  // `uart_tx_one_char2`、**不经过 VFS**）⇒ 不占位时 eventfd 拿到 **0** ⇒ 断言 ⇒ abort()。
  // 第一次真板跑出来的原文就是这条断言（见 `examples/zigbee-c6/README.md` §4.1）。
  //
  // 做法：自己先注册 eventfd 的 VFS 并**占住 fd 0**（这个 fd 我们不读不写，只是一块
  // "门牌"）。ZBOSS 随后的 `eventfd()` 就落在 1（> 0）。
  // 原型的出处：`esp_vfs_eventfd_register()` / `eventfd()` 都在 `libvfs.a`
  // （`vfs_eventfd.c.obj`）；`esp_vfs_eventfd_config_t` 在 esp-idf 的
  // `components/esp_vfs_eventfd/include/esp_vfs_eventfd.h`（**本包没有 vendor 那个头**），
  // 它只有一个 `uint32_t max_fds` 字段 —— 这里按同形声明（vendor 的 `zb_esp_init`
  // 也是"在栈上放一个 3、把指针传进去"，逐字节对得上）。
  zl_zigbee_reserve_fd0();

  // ③ 平台配置：native 15.4 射频 + 不接 host（没有 RCP/CLI 串口那条路）。
  esp_zb_platform_config_t platform = {0};
  platform.radio_config.radio_mode = ZB_RADIO_MODE_NATIVE;
  platform.host_config.host_connection_mode = ZB_HOST_CONNECTION_MODE_NONE;
  esp_err_t e = esp_zb_platform_config(&platform);
  if (e != ESP_OK) {
    printf("[zb] esp_zb_platform_config 失败: 0x%x\r\n", (unsigned)e);
    s_task_failed = true;
    vTaskDelete(NULL);
    return;
  }
  // 这一行把"abort 发生在 platform_config 里还是 esp_zb_init 里"钉死（此前只能靠猜）。
  printf("[zb] esp_zb_platform_config 返回 0\r\n");

  // ④ 网络配置：协调器 + 最多 10 个子设备 + 不用 install code。
  esp_zb_cfg_t nwk_cfg = {0};
  nwk_cfg.esp_zb_role = ESP_ZB_DEVICE_TYPE_COORDINATOR;
  nwk_cfg.install_code_policy = false;
  nwk_cfg.nwk_cfg.zczr_cfg.max_children = 10;
  zl_zb_probe("pre-init");
  esp_zb_init(&nwk_cfg);
  printf("[zb] esp_zb_init 返回（协议栈初始化完成）\r\n");
  zl_zb_probe("post-init");

  // ⑤ 端点 1：Basic（必选，ZCL 版本 3 / 市电供电）+ Identify（必选）两个簇。
  //
  // 为什么至少要有端点：`esp_zb_start()` 之前必须 `esp_zb_device_register()` 过 ——
  // 协议栈的 device context（简单描述符、簇表）就是它建的；没有它，栈起来也没有
  // 可被发现的端点。设备类型用 HA 的 **Configuration Tool**（Zigbee 里协调器/组网工具
  // 的常规档，`zcl/esp_zigbee_zcl_common.h:82`）。
  esp_zb_ep_list_t *ep_list = esp_zb_ep_list_create();
  esp_zb_cluster_list_t *clusters = esp_zb_zcl_cluster_list_create();
  esp_zb_basic_cluster_cfg_t basic_cfg = {0};
  basic_cfg.zcl_version = 3;  // ZCL 版本（ZCL 规范第 3 版）
  basic_cfg.power_source = 3; // 3 = 市电（Basic 簇的 PowerSource 枚举）
  esp_zb_cluster_list_add_basic_cluster(
      clusters, esp_zb_basic_cluster_create(&basic_cfg), ESP_ZB_ZCL_CLUSTER_SERVER_ROLE);
  esp_zb_identify_cluster_cfg_t identify_cfg = {0};
  identify_cfg.identify_time = 0;
  esp_zb_cluster_list_add_identify_cluster(
      clusters, esp_zb_identify_cluster_create(&identify_cfg), ESP_ZB_ZCL_CLUSTER_SERVER_ROLE);

  esp_zb_endpoint_config_t ep_cfg = {0};
  ep_cfg.endpoint = 1;
  ep_cfg.app_profile_id = ESP_ZB_AF_HA_PROFILE_ID;          // 0x0104（HA）
  ep_cfg.app_device_id = ESP_ZB_HA_CONFIGURATION_TOOL_DEVICE_ID;  // 0x0005
  ep_cfg.app_device_version = 0;
  e = esp_zb_ep_list_add_ep(ep_list, clusters, ep_cfg);
  if (e != ESP_OK) {
    printf("[zb] esp_zb_ep_list_add_ep 失败: 0x%x\r\n", (unsigned)e);
    s_task_failed = true;
    vTaskDelete(NULL);
    return;
  }
  e = esp_zb_device_register(ep_list);
  if (e != ESP_OK) {
    printf("[zb] esp_zb_device_register 失败: 0x%x\r\n", (unsigned)e);
    s_task_failed = true;
    vTaskDelete(NULL);
    return;
  }

  // ⑥ 信道：11..26 全开（`ESP_ZB_TRANSCEIVER_ALL_CHANNELS_MASK = 0x07FFF800`）。
  // 建网时 BDB 会在这组信道里挑一个空闲的 —— **不写死信道**，让协议栈按能量扫描选。
  e = esp_zb_set_primary_network_channel_set(ESP_ZB_TRANSCEIVER_ALL_CHANNELS_MASK);
  if (e != ESP_OK) {
    printf("[zb] esp_zb_set_primary_network_channel_set 失败: 0x%x\r\n", (unsigned)e);
    s_task_failed = true;
    vTaskDelete(NULL);
    return;
  }

  // ⑦ 起栈：`autostart = false` ⇒ 立刻返回，不自己建网（建网在信号回调里发起）。
  e = esp_zb_start(false);
  if (e != ESP_OK) {
    printf("[zb] esp_zb_start 失败: 0x%x\r\n", (unsigned)e);
    s_task_failed = true;
    vTaskDelete(NULL);
    return;
  }
  s_task_started = true;
  printf("[zb] 栈已起（esp_zb_start 返回 0，main loop 在这个任务里跑）\r\n");

  // ⑧ 协议栈的心跳：**无限循环**（`esp_zb_start` 不会自己转）。
  for (;;) {
    esp_zb_main_loop_iteration();
    vTaskDelay(pdMS_TO_TICKS(ZL_ZIGBEE_LOOP_DELAY_MS));
  }
}

// `Zigbee.start_coordinator() -> u32`：**幂等**起协调器；等"栈起来"有界（3 s）即返回，
// 不阻塞 ZL 的 `main`（协议栈的心跳在它自己的任务里）。
uint32_t zl_zigbee_start_coordinator(void) {
  if (s_task_started) {
    return ZL_ZIGBEE_OK;  // 已经在跑：不重启射频、不重复建网
  }
  // ① NVS：ZBOSS 把网络参数存这里。`ESP_ERR_NVS_NO_FREE_PAGES` 表示分区里没有空页
  // （第一次用不会遇到；遇到了要擦），照 IDF 例程的做法擦一次再 init。
  esp_err_t e = nvs_flash_init();
  if (e == ESP_ERR_NVS_NO_FREE_PAGES || e == ESP_ERR_NVS_NEW_VERSION_FOUND) {
    printf("[zb] nvs_flash_init: 0x%x ⇒ 擦掉 NVS 重来\r\n", (unsigned)e);
    (void)nvs_flash_erase();
    e = nvs_flash_init();
  }
  if (e != ESP_OK) {
    printf("[zb] nvs_flash_init 失败: 0x%x\r\n", (unsigned)e);
    return ZL_ZIGBEE_ERR_INIT;
  }
  if (xTaskCreate(zl_zigbee_task, "zl_zigbee", ZL_ZIGBEE_TASK_STACK, NULL, ZL_ZIGBEE_TASK_PRIO,
                  NULL) != pdPASS) {
    printf("[zb] xTaskCreate 失败（栈 %u 字节）\r\n", (unsigned)ZL_ZIGBEE_TASK_STACK);
    return ZL_ZIGBEE_ERR_INIT;
  }
  // 有界等待：`esp_zb_start()` 是"编好了就返回"的，3 s 足够（失败也会立刻置标志）。
  for (uint32_t waited = 0; waited < ZL_ZIGBEE_START_TIMEOUT_MS; waited += 10u) {
    if (s_task_started) {
      return ZL_ZIGBEE_OK;
    }
    if (s_task_failed) {
      return ZL_ZIGBEE_ERR_START;
    }
    vTaskDelay(pdMS_TO_TICKS(10));
  }
  printf("[zb] 等 esp_zb_start 超时（%u ms）\r\n", (unsigned)ZL_ZIGBEE_START_TIMEOUT_MS);
  return ZL_ZIGBEE_ERR_TIMEOUT;
}

// `Zigbee.role() -> u32`：具名角色（`ZL_ZIGBEE_ROLE_*`，见 drivers.h）。
// 栈还没起来 ⇒ `ZL_ZIGBEE_ROLE_NOT_STARTED`（**不**把 0 当协调器：0 在这里是"没开始"）。
uint32_t zl_zigbee_role(void) {
  if (!s_task_started) {
    return ZL_ZIGBEE_ROLE_NOT_STARTED;
  }
  // 协议栈的 API 要在锁里调（头文件原文：除回调外都必须先拿锁）。有界等待，拿不到就
  // 报"还没形成网络"而不是编一个角色。
  if (!esp_zb_lock_acquire(pdMS_TO_TICKS(20))) {
    return ZL_ZIGBEE_ROLE_NOT_STARTED;
  }
  const esp_zb_nwk_device_type_t role = esp_zb_get_network_device_role();
  esp_zb_lock_release();
  switch (role) {
  case ESP_ZB_DEVICE_TYPE_COORDINATOR:
    return ZL_ZIGBEE_ROLE_COORDINATOR;
  case ESP_ZB_DEVICE_TYPE_ROUTER:
    return ZL_ZIGBEE_ROLE_ROUTER;
  case ESP_ZB_DEVICE_TYPE_ED:
    return ZL_ZIGBEE_ROLE_ED;
  default:
    return ZL_ZIGBEE_ROLE_NONE;
  }
}

// `Zigbee.pan_id() -> u32`：形成网络后的 PAN ID；还没形成 ⇒ 0（0 不是合法 PAN ID，
// 可以当"没有"）。值在 FORMATION 信号里读好放进 `s_pan_id`，这里不起锁 ——
// 读的是一个 16 位快照，比"每次进锁再问协议栈"更稳（信号回调里写、这里读）。
uint32_t zl_zigbee_pan_id(void) {
  return s_net_formed ? (uint32_t)s_pan_id : 0u;
}

// `Zigbee.channel() -> u32`：形成网络后的信道（11..26）；还没形成 ⇒ 0。
uint32_t zl_zigbee_channel(void) {
  return s_net_formed ? (uint32_t)s_channel : 0u;
}


// ══ 这条链需要的 libc / ESP driver 面：一份**真**的 VFS 转接 + 一份**点名停机**的替身 ══
//
// 为什么 Zigbee 这条链会需要这些符号（每一个都有一处**真实的引用方**，不是"顺手补"的）：
//
// | 符号 | 谁引用它（链接期原话） | 本文件怎么办 |
// | --- | --- | --- |
// | `write` | `libzboss_port.a` 的 `zb_esp_osif.c.obj:(zb_esp_set_event)` —— 往 eventfd 写 8 字节并断言返回值 == 8 | **真实现**：转 `esp_vfs_write`（IDF 自己的 newlib 适配层也是这么做的） |
// | `read` | 同文件 `zb_esp_clr_event`（从 eventfd 读 8 字节）；`zb_esp_console_process`（`s_uart_fd < 0` 时**直接返回**，不读） | **真实现**：转 `esp_vfs_read` |
// | `setvbuf` | `zb_esp_osif_serial.c.obj:(zb_osif_serial_init)` | **空操作返回 0**：本仓库的 stdio **没有缓冲**（`zl_esp_libc.c` 的 printf 直接写 UART），"给流设缓冲"对它是无操作 —— 不是"假装设好了" |
// | `open` | 同上（打开 ZBOSS 串口控制台的设备节点） | **点名停机**：ZBOSS 的串口控制台本包**没有接**（我们不调 `zb_osif_serial_init`）⇒ 真有人走到这里，应该停在一条说得清的错误上，而不是静默返回 -1 |
// | `uart_driver_install` / `uart_driver_delete` / `uart_param_config` / `uart_set_pin` / `uart_read_bytes` / `uart_write_bytes` | `zb_esp_uart.c.obj:(zb_esp_uart_init)`（被 `zb_osif_serial_init` 调）＋ `libvfs.a` 的 `vfs_uart.c` | **点名停机**：ESP 的 UART 驱动组件（`driver`）**没有** vendor 进本包（Arduino 发布的那套只有组件归档，`driver` 不在其中，逐份核过 `lib/`），而它唯一的用户就是上面那条**没接**的串口控制台 |
//
// **为什么这些替身放在 `zigbee.c` 而不是 `vendor/idf/src/`**：`vendor/idf/src` 下的源文件
// 是**所有** IDF 构建共用的 —— 往里加一个 `read`/`write` 定义会改掉 WiFi / BLE / 802.15.4
// 三条链的链接输入（本轮的硬约束是那四个镜像**逐字节不变**）。`zigbee.c` 只在程序声明了
// `Zigbee` 时才被编进构建（`crates/zl/src/main.rs` 的 `uses_head("Zigbee")`）。
//
// **这条边界的如实写法**：ZBOSS 的串口控制台（`zb_osif_serial_init` → `zb_esp_uart_init` →
// ESP 的 UART 驱动）在本包里是**没有实现的**。它不影响建网（那条路径走的是 802.15.4 射频，
// 不是控制台），但"想在串口上跑 ZBOSS CLI"这件事本包做不到 —— 那需要 vendor `driver` 组件。

// `esp_vfs_read` / `esp_vfs_write` 的原型：本包**没有** vendor `esp_vfs.h`（`libvfs.a`
// 只发布了归档），所以在这里给原型。
//
// ⚠ **第一个实参是 `int *`（errno 槽），不是 `int fd`** —— 与 `thread.c` 同一个真板踩出来的
// 结论（Thread 的原始串口与反查见 `examples/thread-c6/README.md` §4.1；这里**自己又拆了
// 一遍**归档，见下）。原来写成 3 实参（`fd` 打头）是**错的**：
//
//   `libvfs.a` 的 `vfs.c.obj` 里 `esp_vfs_read` / `esp_vfs_write` 的序言都是
//   `mv s2, a0; mv a0, a1`（a0 = 要保存的那个指针，a1 = fd 挪进 a0 给内部调用），
//   错误分支是 `sw a5, 0x0(s2)`（把 errno 写到 **a0 指向的 int**）。
//   ⇒ 真实形态是 newlib retarget 的 `(struct _reent *r, int fd, …)`，`_reent` 第 0 个
//     字段就是 `int _errno`。按 3 实参传 `fd=1` 时 a0 = 1 ⇒ 它把 errno 写到地址 **0x1**
//     ⇒ 真板上 `MCAUSE=7 / MTVAL=1` 的 Store access fault（Thread 第一次烧写就是这么崩的；
//     Zigbee 这条链的 `write` 由 `zb_esp_set_event` 调，是同一对函数，同一个错）。
//
// 所以按**归档里的真实 ABI** 声明，并把本仓库 libc 的 errno 槽（`__errno()`，见
// `vendor/idf/src/zl_esp_libc.c`）当第一个实参传进去 —— 两侧的 errno 是同一个。
ssize_t esp_vfs_read(int *errno_slot, int fd, void *dst, size_t size);
ssize_t esp_vfs_write(int *errno_slot, int fd, const void *src, size_t size);

// `read` / `write`：按 `include/zl-libc/unistd.h` 的声明实现（那个头里原本写着"由 lwIP 的
// socket 层提供"，实测**没有**：lwIP 只给 `lwip_read`，所以 `read`/`write` 在链接期是缺的 ——
// 上面那张表里的引用方就是证据）。
ssize_t read(int fd, void *buf, size_t n) {
  const ssize_t r = esp_vfs_read(__errno(), fd, buf, n);
  if (n == 8u && r != 8) {
    printf("[dbg] read(fd=%d, n=%u) -> %d\r\n", fd, (unsigned)n, (int)r);
  }
  return r;
}
ssize_t write(int fd, const void *buf, size_t n) {
  const ssize_t r = esp_vfs_write(__errno(), fd, buf, n);
  if (n == 8u && r != 8) {
    printf("[dbg] write(fd=%d, n=%u) -> %d\r\n", fd, (unsigned)n, (int)r);
  }
  return r;
}

// `__assert_func`：newlib 的 `assert()` 钩子（原型是 newlib 的标准声明
// `void __assert_func(const char *file, int line, const char *func, const char *expr)`）。
//
// 为什么这里要自己定义（真板踩过）：`libnewlib.a` 里那份实现走 `fprintf(stderr, …)`，
// 而 `stderr` 在这个构建里没有注册 VFS ⇒ 它在**打印断言消息**的时候自己 `Load access fault`
// 了（真板原文：`Guru Meditation … MEPC 0x40031c8a`，RA 落在 `__assert_func`），
// 于是"哪条断言失败"这条最有用的信息丢了。这里用**自己的 printf**（ROM 的
// `uart_tx_one_char2`，这一条链在本项目里一直是通的）把 file:line/expr 打出来，再 `abort()`。
// 语义上仍是"断言失败 ⇒ 停机"，只是不再把诊断信息一起丢掉。
void __assert_func(const char *file, int line, const char *func, const char *expr) {
  printf("\r\n[assert] %s:%d (%s) 断言失败：%s（返回地址 0x%08x）\r\n", file ? file : "?", line,
         func ? func : "?", expr ? expr : "?",
         (unsigned)(uintptr_t)__builtin_return_address(0));
  // **失败发生的那一刻**把四条事实打出来（同一个任务、同一份堆状态）—— 见 `zl_zb_probe`
  // 上面那段判读表。只打一次：那里面会 malloc/free，二次进入没有意义。
  static bool probed;
  if (!probed) {
    probed = true;
    zl_zb_probe("at-assert");
    printf("[probe:at-assert] pre-init 时的指针：by_name=%p by_type=%p\r\n", s_probe_pre_name,
           s_probe_pre_type);
  }
  abort();
}

// `setvbuf`：本仓库的 stdio 无缓冲 ⇒ 无操作、返回 0（`_IONBF` 的语义）。
// 原型照 newlib：`int setvbuf(FILE *stream, char *buf, int mode, size_t size)`（`FILE` 用
// `void*`：本仓库的 `stdio.h` 里 `FILE` 就是不透明指针，见 `zl_esp_libc.c` 的 `fopen`）。
int setvbuf(void *stream, char *buf, int mode, size_t size) {
  (void)stream;
  (void)buf;
  (void)mode;
  (void)size;
  return 0;
}

// `open`：只有 ZBOSS 的串口控制台会调 ⇒ 点名停机（见上表）。
int open(const char *path, int flags, int mode) {
  (void)path;
  (void)flags;
  (void)mode;
  zl_panic("Zigbee：ZBOSS 的串口控制台没有接（open() 是它打开串口设备节点的入口）；"
           "本包没有 vendor ESP 的 driver 组件 —— 建网不需要它，但想跑 ZBOSS CLI 需要");
  return -1;
}

// ESP UART 驱动组件的 6 个符号：全部**点名停机**（同上，唯一用户是没有接的串口控制台）。
// 原型来自本包 vendor 的 `driver/uart.h`（逐条对上，编译器会检查）。
#include <driver/uart.h>

esp_err_t uart_driver_install(uart_port_t uart_num, int rx_buffer_size, int tx_buffer_size,
                             int queue_size, QueueHandle_t *uart_queue, int intr_alloc_flags) {
  (void)uart_num;
  (void)rx_buffer_size;
  (void)tx_buffer_size;
  (void)queue_size;
  (void)uart_queue;
  (void)intr_alloc_flags;
  zl_panic("Zigbee：ESP 的 UART 驱动组件没有 vendor 进本包（ZBOSS 串口控制台才会用到它）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t uart_driver_delete(uart_port_t uart_num) {
  (void)uart_num;
  zl_panic("Zigbee：ESP 的 UART 驱动组件没有 vendor 进本包（uart_driver_delete）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t uart_param_config(uart_port_t uart_num, const uart_config_t *uart_config) {
  (void)uart_num;
  (void)uart_config;
  zl_panic("Zigbee：ESP 的 UART 驱动组件没有 vendor 进本包（uart_param_config）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t uart_set_pin(uart_port_t uart_num, int tx_io_num, int rx_io_num, int rts_io_num,
                       int cts_io_num) {
  (void)uart_num;
  (void)tx_io_num;
  (void)rx_io_num;
  (void)rts_io_num;
  (void)cts_io_num;
  zl_panic("Zigbee：ESP 的 UART 驱动组件没有 vendor 进本包（uart_set_pin）");
  return ESP_ERR_NOT_SUPPORTED;
}

int uart_read_bytes(uart_port_t uart_num, void *buf, uint32_t length, TickType_t ticks_to_wait) {
  (void)uart_num;
  (void)buf;
  (void)length;
  (void)ticks_to_wait;
  zl_panic("Zigbee：ESP 的 UART 驱动组件没有 vendor 进本包（uart_read_bytes）");
  return -1;
}

int uart_write_bytes(uart_port_t uart_num, const void *src, size_t size) {
  (void)uart_num;
  (void)src;
  (void)size;
  zl_panic("Zigbee：ESP 的 UART 驱动组件没有 vendor 进本包（uart_write_bytes）");
  return -1;
}

#endif // CONFIG_IDF_TARGET_ESP32C6
