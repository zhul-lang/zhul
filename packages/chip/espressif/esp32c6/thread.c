// ESP32-C6 的 **Thread（OpenThread）起栈落地**（调用 Espressif 打包的 OpenThread；
// 本文件是本仓库自写）。
//
// 分工与 `wifi.c` / `bt.c` / `ieee802154.c` / `zigbee.c` 相同：语言层
// （`spec/stdlib.json` 的 `Thread` 种类）只描述能力与签名；**真正的调用序列**在这一文件里。
// 声明在 `drivers.h` 的「Thread」一节。
//
// ## 这是什么
//
// 让这颗芯片**自己起一个 Thread 网络并当 leader**：初始化 OpenThread（NVS / eventfd VFS /
// 平台层）→ 由协议栈生成一份数据集（随机 PAN ID / 信道 / master key）→
// `otIp6SetEnabled(true)` + `otThreadSetEnabled(true)` → 一个 FreeRTOS 任务里跑
// `esp_openthread_launch_mainloop()`（那是"进去不回来"的那个）。**单节点自成一网**：
// 一个 FTD 在没有更好分区的邻居时会自己当选 leader —— 这是 Thread 规范的行为，
// 不需要第二块板（判据就是串口上的 `role=leader`）。
//
// ## 凭什么这颗芯片能做：`vendor/idf/lib/libopenthread.a`（7342364 B，`8b97b414…`）
//
// **关键**：这份归档里不只有 OpenThread 协议栈本体，**ESP port 层也一起编进去了**
// （`esp_openthread_init` / `esp_openthread_launch_mainloop` /
// `esp_openthread_platform_init` / `esp_openthread_lock_*` 与 91 个 `otPlat*` 钩子），
// 逐份 `llvm-nm` 核过（出处 / commit / SHA-256 见 `vendor/idf/SOURCE.md` §2.3）。
// 所以这里**不用**自己编 `components/openthread/src/*.c`。
//
// `vendor/idf/idf.toml` 在程序**声明了 `Thread` 外设**时把 `libs_openthread` 加进链接
// （`libopenthread.a` + `libieee802154.a` + `libbtbb.a` —— 后两份是 802.15.4 射频底座，
// OpenThread 的 `esp_openthread_radio.c` 直接调 `esp_ieee802154_*`、而
// `esp_ieee802154_enable()` 又要 `bt_bb_set_zb_tx_on_delay`）。
//
// ## 调用序列（每一步都有出处）
//
// | 步骤 | 调用 | 出处 / 为什么 |
// | --- | --- | --- |
// | 1 | `nvs_flash_init()` | OpenThread 的 settings（数据集 / 帧计数器 / 网络参数）存 NVS；`esp_openthread_settings.c` 里全是 `nvs_*` |
// | 2 | `esp_vfs_eventfd_register()` ＋ 一个占位 `eventfd()` | OpenThread 的 task queue 与射频用 eventfd 做唤醒（`esp_openthread_task_queue.c` 里 `eventfd` / `read` / `write`）；不注册 VFS 时 `eventfd()` 直接失败 |
// | 3 | `esp_openthread_init(&config)` | `esp_openthread.h:35`；`config.radio_config.radio_mode = RADIO_MODE_NATIVE`（用片内 15.4 射频）、`host_config.host_connection_mode = HOST_CONNECTION_MODE_NONE`（不接 RCP/CLI 主机）、`port_config.storage_partition_name = "nvs"` |
// | 4 | `esp_openthread_get_instance()` | 同文件；拿到 `otInstance`（单实例，`otInstanceInitSingle` 在 init 里调） |
// | 5 | `esp_openthread_auto_start(NULL)` | 同文件；`NULL` = 让协议栈**自己生成**数据集（`otDatasetCreateNewNetwork`），然后 `otIp6SetEnabled(true)` + `otThreadSetEnabled(true)` |
// | 6 | `esp_openthread_launch_mainloop()`（任务里**不返回**） | 同文件原文：*This function will not return unless error happens* |
// | 7 | `otThreadGetDeviceRole()` / `otThreadGetRloc16()` / `otLinkGetChannel()` | `openthread/thread.h` / `openthread/link.h`；**查值都在 API 锁里**（`esp_openthread_lock.h` 原文：除回调外都要锁） |
//
// ## ABI：那 5 个（＋本轮补的 6 个）头文件来自 esp-idf **v5.1.4 tag**，与归档的 ref 差 674 提交
//
// `esp_openthread_platform_config_t` 是唯一入口的实参，它的布局**必须**与归档一致。
// 本轮的核对方式（不是"看着像"）：
//   · 归档里 `esp_openthread_platform_init` 对配置结构体做 `memcpy(&s_platform_config, cfg, 0xd0)`
//     ⇒ **208 字节**；本包头文件算出来 `sizeof(esp_openthread_platform_config_t) == 208`；
//   · 同一函数按偏移 `0x0` 读 `radio_mode`、`0x70` 读 `host_config.host_connection_mode`、
//     `0xc8` 读 `port_config.storage_partition_name`；本包头文件算出来的三个偏移
//     **逐个相等**（0 / 112 / 200）。
// 取证明细（`llvm-objdump -d -r` 的那几条指令）见 `vendor/idf/SOURCE.md` §2.3 ④。
//
// ## 打印（**为什么在 C 侧**）
//
// `zl build --release` 会把语言层的 `dbg.*` 整段剔除（`spec/stdlib.md` 的编译期开关）⇒
// release 档的 ZL 程序**没有**打印能力。这与 `zigbee.c` 的 `role=coordinator` 是同一条先例：
// 状态行由芯片包打印。**打印的每个数都是从语言层同一个入口读回来的**
// （`zl_thread_role()` / `zl_thread_rloc()` / `zl_thread_channel()`），所以串口上的
// `role=…` 就是 `Thread.role()` 的返回值，不是另算一份。
//
// ## 构建门禁（**裸机档不参与编译**）—— 与 `wifi.c` / `bt.c` / `zigbee.c` 同一条
//
// 裸机 C6 示例（`examples/blink-c6`）没有 IDF 的头文件搜索路径 ⇒ 不加这个门会在
// `#include <esp_openthread.h>` 处报 "file not found"。
// `CONFIG_IDF_TARGET_ESP32C6` 由 `vendor/idf/sdkconfig.h` 经 `-include` 带进来，
// 只有 IDF 构建才有 ⇒ 裸机档是空翻译单元（产物逐字节不变）。
#if defined(CONFIG_IDF_TARGET_ESP32C6)

#include <stdbool.h>
#include <stdint.h>
#include <string.h>
#include <sys/types.h>
#include <errno.h>  /* __errno()：本仓库 libc 的 errno 槽（VFS 转接要把它当第一个实参） */
#include <unistd.h> /* read / write / close 的声明（zl-libc 的那份；签名要在这里对上） */

// `fd_set`：`esp_openthread_types.h` 的 `esp_openthread_mainloop_context_t` 用它，
// 而本构建的 `<sys/select.h>`（`zl-libc/sys/select.h`）只给 `struct timeval` ——
// `fd_set` 在 IDF 里由 newlib 的 `sys/types.h` 提供，本构建没有那份。
//
// **布局照 newlib**（预编译的 `libopenthread.a` 就是按 newlib 编的）：
// `fd_mask = long`（32 位 4 字节）、`NFDBITS = 32`、`FD_SETSIZE` 缺省 64 ⇒
// `fds_bits[64 / 32] = [2]`，整个 `fd_set` 8 字节。
//
// **风险边界（如实写）**：本文件的代码**不构造** `esp_openthread_mainloop_context_t`
// （它只在库内部的 `esp_openthread_launch_mainloop` 里当局部变量）⇒ 这个定义只需
// "让类型存在且与 newlib 同形"。若以后有代码要用那个结构体，必须先用
// `llvm-objdump` 核一遍归档里的取值偏移（方法同上）。
typedef struct fd_set {
  long fds_bits[2];
} fd_set;

#include <driver/gpio.h>
#include <driver/spi_slave.h>
#include <driver/uart.h>
#include <esp_openthread.h>
#include <esp_openthread_lock.h>
#include <freertos/FreeRTOS.h>
#include <freertos/task.h>
#include <nvs_flash.h>
#include <openthread/link.h>
#include <openthread/thread.h>

// 具名状态码（`ZL_THREAD_OK` / `ZL_THREAD_ERR_*` / `ZL_THREAD_ROLE_*`）来自
// `drivers.h` —— **唯一来源**（cgen 也按它判断这个芯片包有没有 Thread HAL）。
#include "drivers.h"

// 打印：本仓库的 freestanding `printf`（`vendor/idf/src/zl_esp_libc.c`）。
int printf(const char *fmt, ...);

// 协议栈任务的栈深（字节；ESP-IDF 的 `xTaskCreate` 在 ESP 上按字节算）。OpenThread 的
// main loop 会调 radio / settings / MLE 的一串回调，IDF 例程里给 8 KiB；这块板子有 512 KiB
// SRAM，不在栈上省（不够时的表现是 `***ERROR*** A stack overflow in task …`，一眼能看出来）。
#define ZL_THREAD_TASK_STACK 8192u
// 主循环任务优先级：与 IDF 例程同一个数（5）。ZL 的 `main` 在 `app_main` 那个任务里
// （优先级 1）⇒ 协议栈任务能抢占它，`esp_openthread_launch_mainloop` 不会被饿死。
#define ZL_THREAD_TASK_PRIO 5
// 状态行任务（只读 + 打印，优先级低一档就够）
#define ZL_THREAD_REPORT_TASK_STACK 4096u
#define ZL_THREAD_REPORT_TASK_PRIO 4
#define ZL_THREAD_REPORT_MS 2000u
// 等"栈已起"的有界时间（init + auto_start 都是同步的，5 s 很宽）
#define ZL_THREAD_START_TIMEOUT_MS 5000u

// 单实例状态（一颗芯片只有一个 OpenThread instance）。
static volatile bool s_ready;    // init + auto_start 都返回过 0
static volatile bool s_failed;   // 任务里任一步失败（已打印原因）
static volatile bool s_reporter; // 状态行任务已经起来了（只起一次）
static otInstance *s_instance;

// 占位 fd（eventfd 的 0 号）：OpenThread 自己的 eventfd 会是它后面那个号。
static int s_evfd_pad = -1;

// `esp_vfs_eventfd_register` / `eventfd` 的原型：本包**没有** vendor
// `esp_vfs_eventfd.h`，这两个符号在 `libvfs.a`（`vfs_eventfd.c.obj`）里。
// `esp_vfs_eventfd_config_t` 只有一个 `uint32_t max_fds` 字段 —— 按同形声明
// （`zigbee.c` 的 `zl_zigbee_reserve_fd0` 用的是同一份形状，真板上跑通过）。
typedef struct {
  uint32_t max_fds;
} zl_eventfd_cfg_t;
esp_err_t esp_vfs_eventfd_register(const zl_eventfd_cfg_t *config);
int eventfd(unsigned int initval, int flags);

// 占住 VFS 的 0 号 fd。**为什么**：我们的构建没有 IDF 的启动序列（控制台走 ROM 的
// `uart_tx_one_char2`、**不经过 VFS**）⇒ VFS 表是空的；OpenThread 的 task queue 在
// `eventfd(0, 0)` 之后还要读写它（`esp_openthread_task_queue.c` 的 `write/read` 各 8 字节），
// 所以先注册 eventfd 的 VFS 并拿一个 fd 占住 0，让后面的分配落在有意义的号上。
// 这个 fd 我们不读不写，只是一块"门牌"。
static void zl_thread_reserve_fd0(void) {
  if (s_evfd_pad >= 0) {
    return;
  }
  zl_eventfd_cfg_t cfg = {0};
  cfg.max_fds = 4;
  const esp_err_t e = esp_vfs_eventfd_register(&cfg);
  if (e != ESP_OK) {
    // `ESP_ERR_INVALID_STATE` = 已经注册过（同一个构建里 Zigbee 或别的组件先注册了）——
    // 那种情况照样能拿 fd，继续。
    printf("[ot] esp_vfs_eventfd_register: 0x%x（继续）\r\n", (unsigned)e);
  }
  s_evfd_pad = eventfd(0u, 0);
  printf("[ot] 占位 fd=%d（OpenThread 的 eventfd 会是下一个）\r\n", s_evfd_pad);
}

// 语言层的角色码 → 串口上的字。**只映射 `ZL_THREAD_ROLE_*`**（不另立一套数字），
// 所以串口打印的 `role=` 与 `Thread.role()` 返回的是同一个值。
static const char *zl_thread_role_name(uint32_t role) {
  switch (role) {
  case ZL_THREAD_ROLE_LEADER:
    return "leader";
  case ZL_THREAD_ROLE_ROUTER:
    return "router";
  case ZL_THREAD_ROLE_CHILD:
    return "child";
  case ZL_THREAD_ROLE_DETACHED:
    return "detached";
  default:
    return "not-started";
  }
}

// 状态行任务：每 2 s 把三个值取一遍打一行。取的是**语言层的入口**（见文件头「打印」）。
static void zl_thread_report_task(void *arg) {
  (void)arg;
  for (;;) {
    if (s_ready) {
      const uint32_t role = zl_thread_role();
      const uint32_t rloc = zl_thread_rloc();
      const uint32_t ch = zl_thread_channel();
      printf("[ot] role=%s rloc=0x%04x channel=%u\r\n", zl_thread_role_name(role), (unsigned)rloc,
             (unsigned)ch);
    } else {
      printf("[ot] 栈还没起来（等 esp_openthread_auto_start）\r\n");
    }
    vTaskDelay(pdMS_TO_TICKS(ZL_THREAD_REPORT_MS));
  }
}

// 协议栈任务：init → auto_start → **无限**跑 main loop。
static void zl_thread_task(void *arg) {
  (void)arg;

  // ② eventfd 的 VFS（必须在 `esp_openthread_init` 之前：task queue 在 init 里就建）。
  zl_thread_reserve_fd0();

  // ③ 平台配置。**显式给每一项**：`host_connection_mode` 不写就是 0（NONE，正好），
  //    但"正好"不是理由 —— 写出来才有人能看出我们**不接** RCP/CLI 主机。
  esp_openthread_platform_config_t config = {0};
  config.radio_config.radio_mode = RADIO_MODE_NATIVE;              // 片内 15.4 射频
  config.host_config.host_connection_mode = HOST_CONNECTION_MODE_NONE; // 不接主机
  config.port_config.storage_partition_name = "nvs";               // 数据集存 NVS
  config.port_config.netif_queue_size = 16;                        // 与 IDF 例程同一个量级
  config.port_config.task_queue_size = 8;

  esp_err_t e = esp_openthread_init(&config);
  if (e != ESP_OK) {
    printf("[ot] esp_openthread_init 失败: 0x%x\r\n", (unsigned)e);
    s_failed = true;
    vTaskDelete(NULL);
    return;
  }
  printf("[ot] esp_openthread_init 返回 0（协议栈 + ESP port 层初始化完成）\r\n");

  // ④ instance：`esp_openthread_init` 里 `otInstanceInitSingle()` 已经建好，这里只是取。
  s_instance = esp_openthread_get_instance();
  if (s_instance == NULL) {
    printf("[ot] esp_openthread_get_instance 返回 NULL（协议栈没建起来）\r\n");
    s_failed = true;
    vTaskDelete(NULL);
    return;
  }

  // ⑤ 起 Thread：`NULL` = 让协议栈**自己生成**数据集（随机 PAN ID / 信道 / master key），
  //    然后 `otIp6SetEnabled(true)` + `otThreadSetEnabled(true)`。
  e = esp_openthread_auto_start(NULL);
  if (e != ESP_OK) {
    printf("[ot] esp_openthread_auto_start 失败: 0x%x\r\n", (unsigned)e);
    s_failed = true;
    vTaskDelete(NULL);
    return;
  }
  printf("[ot] esp_openthread_auto_start 返回 0（Thread 已使能；选主是异步的）\r\n");

  // ⑥ 状态行任务（只起一次；主循环进去就不回来了，所以必须另起一个任务）。
  if (!s_reporter) {
    s_reporter = true;
    if (xTaskCreate(zl_thread_report_task, "zl_ot_report", ZL_THREAD_REPORT_TASK_STACK, NULL,
                    ZL_THREAD_REPORT_TASK_PRIO, NULL) != pdPASS) {
      printf("[ot] xTaskCreate(report) 失败（栈 %u 字节）\r\n",
             (unsigned)ZL_THREAD_REPORT_TASK_STACK);
      // 状态行起不来不影响协议栈本身 ⇒ 不置 s_failed，只如实报。
    }
  }
  s_ready = true;

  // ⑦ 心跳：**无限**（头文件原文：只有出错才返回）。
  e = esp_openthread_launch_mainloop();
  printf("[ot] esp_openthread_launch_mainloop 返回 0x%x —— 不该发生（协议栈心跳停了）\r\n",
         (unsigned)e);
  s_failed = true;
  s_ready = false;
  vTaskDelete(NULL);
}

// `Thread.start() -> u32`：**幂等**起 OpenThread；等"栈已起"有界（5 s）即返回，
// 不阻塞 ZL 的 `main`（协议栈心跳在它自己的任务里）。
uint32_t zl_thread_start(void) {
  if (s_ready) {
    return ZL_THREAD_OK; // 已经在跑：不重启射频、不重复起栈
  }
  if (s_failed) {
    // 上一轮已经失败过：不偷偷重试（每次失败都打印过原因），把同一个结论报回去。
    return ZL_THREAD_ERR_START;
  }
  // ① NVS：OpenThread 的 settings 存这里。照 IDF 例程的做法处理两个"要擦一次"的错误码。
  esp_err_t e = nvs_flash_init();
  if (e == ESP_ERR_NVS_NO_FREE_PAGES || e == ESP_ERR_NVS_NEW_VERSION_FOUND) {
    printf("[ot] nvs_flash_init: 0x%x ⇒ 擦掉 NVS 重来\r\n", (unsigned)e);
    (void)nvs_flash_erase();
    e = nvs_flash_init();
  }
  if (e != ESP_OK) {
    printf("[ot] nvs_flash_init 失败: 0x%x\r\n", (unsigned)e);
    return ZL_THREAD_ERR_INIT;
  }
  if (xTaskCreate(zl_thread_task, "zl_openthread", ZL_THREAD_TASK_STACK, NULL,
                  ZL_THREAD_TASK_PRIO, NULL) != pdPASS) {
    printf("[ot] xTaskCreate 失败（栈 %u 字节）\r\n", (unsigned)ZL_THREAD_TASK_STACK);
    return ZL_THREAD_ERR_INIT;
  }
  // 有界等待：`esp_openthread_init` / `esp_openthread_auto_start` 都是"编好了就返回"的，
  // 5 s 足够（失败也会立刻置标志）。
  for (uint32_t waited = 0; waited < ZL_THREAD_START_TIMEOUT_MS; waited += 10u) {
    if (s_ready) {
      return ZL_THREAD_OK;
    }
    if (s_failed) {
      return ZL_THREAD_ERR_START;
    }
    vTaskDelay(pdMS_TO_TICKS(10));
  }
  printf("[ot] 等 esp_openthread_auto_start 超时（%u ms）\r\n", (unsigned)ZL_THREAD_START_TIMEOUT_MS);
  return ZL_THREAD_ERR_TIMEOUT;
}

// `Thread.role() -> u32`：`ZL_THREAD_ROLE_*` 之一；栈没起 ⇒ `ZL_THREAD_ROLE_NOT_STARTED`。
// 读协议栈要拿 API 锁（`esp_openthread_lock.h` 原文）。拿不到锁就报"没起来"而不是编一个角色
// —— 与 `zigbee.c` 的 `role()` 同一条规矩。
uint32_t zl_thread_role(void) {
  if (!s_ready || s_instance == NULL) {
    return ZL_THREAD_ROLE_NOT_STARTED;
  }
  if (!esp_openthread_lock_acquire(pdMS_TO_TICKS(20))) {
    return ZL_THREAD_ROLE_NOT_STARTED;
  }
  const otDeviceRole role = otThreadGetDeviceRole(s_instance);
  esp_openthread_lock_release();
  switch (role) {
  case OT_DEVICE_ROLE_LEADER:
    return ZL_THREAD_ROLE_LEADER;
  case OT_DEVICE_ROLE_ROUTER:
    return ZL_THREAD_ROLE_ROUTER;
  case OT_DEVICE_ROLE_CHILD:
    return ZL_THREAD_ROLE_CHILD;
  case OT_DEVICE_ROLE_DETACHED:
    return ZL_THREAD_ROLE_DETACHED;
  default:
    // `OT_DEVICE_ROLE_DISABLED`（Thread 没使能）与"未知"都归到"没起来"：
    // 0 在这里是"没开始"，不是 detached（detached = 1）。
    return ZL_THREAD_ROLE_NOT_STARTED;
  }
}

// `Thread.rloc() -> u32`：RLOC16（`otThreadGetRloc16`）；栈没起 ⇒ 0。
// **0 也可能是一个合法的 RLOC16**（leader 的 router id 可以是 0）⇒ 判断"入网没有"看 `role()`。
uint32_t zl_thread_rloc(void) {
  if (!s_ready || s_instance == NULL) {
    return 0u;
  }
  if (!esp_openthread_lock_acquire(pdMS_TO_TICKS(20))) {
    return 0u;
  }
  const uint16_t rloc = otThreadGetRloc16(s_instance);
  esp_openthread_lock_release();
  return (uint32_t)rloc;
}

// `Thread.channel() -> u32`：当前 802.15.4 信道（11..26）；栈没起 ⇒ 0（0 不是合法信道）。
uint32_t zl_thread_channel(void) {
  if (!s_ready || s_instance == NULL) {
    return 0u;
  }
  if (!esp_openthread_lock_acquire(pdMS_TO_TICKS(20))) {
    return 0u;
  }
  const uint8_t channel = otLinkGetChannel(s_instance);
  esp_openthread_lock_release();
  return (uint32_t)channel;
}

// ══ 这条链需要的 libc / ESP driver 面 ═══════════════════════════════════════════
//
// 为什么需要这些（每一个都有一处**真实的引用方**，不是"顺手补"的）：
//
// | 符号 | 谁引用它（`llvm-nm -u` 的原话） | 本文件怎么办 |
// | --- | --- | --- |
// | `write` / `read` | `esp_openthread_task_queue.c.obj`、`esp_openthread_radio.c.obj`、`esp_openthread_netif_glue.c.obj`（eventfd 唤醒：写 8 字节 + 读 8 字节，`ret == sizeof(val)` 有断言） | **真实现**：转 `esp_vfs_write` / `esp_vfs_read`（与 `zigbee.c` 同一对） |
// | `close` | `esp_openthread_radio.c.obj` / `esp_openthread_task_queue.c.obj`（deinit 关 eventfd） | **真实现**：转 `esp_vfs_close` |
// | `open` | `esp_openthread_uart.c.obj`（**只有** host CLI UART 那条路会走到） | **点名停机**：`HOST_CONNECTION_MODE_NONE` ⇒ 这条路没接 |
// | `gpio_config` / `gpio_get_level` / `gpio_set_level` / `gpio_set_pull_mode` | `esp_openthread_spi_slave.c.obj`（SPI slave 的握手脚） | **点名停机**：ESP 的 `driver` 组件（`libdriver.a`）**没有** vendor 进本包 |
// | `spi_slave_initialize` / `spi_slave_free` / `spi_slave_queue_trans` | 同上 | 同上（原型在本包 vendor 的 `driver/spi_slave.h` 里，编译器会检查） |
// | `spi_slave_queue_reset` / `spi_slave_queue_reset_isr` / `spi_slave_queue_trans_isr` | 同上 | 同上（**原型不在本包**：它们在 IDF 的 `spi_slave.c` 内部；签名按归档里的调用点取 —— 见下面各自的注释） |
// | `uart_driver_install` / `_delete` / `uart_param_config` / `uart_set_pin` | `esp_openthread_uart.c.obj`（host CLI UART） | **点名停机**（与 `zigbee.c` 同一组替身，理由相同：没有 `libdriver.a`） |
//
// **为什么这些替身放在 `thread.c` 而不是 `vendor/idf/src/`**：`vendor/idf/src` 下的源文件
// 是所有 IDF 构建共用的 —— 往里加一个 `read`/`write`/`open` 的定义会改掉 WiFi / BLE /
// 802.15.4 / Zigbee 四条链的链接输入（本轮硬约束是那四个镜像**逐字节不变**）。
// `thread.c` 只在程序声明了 `Thread` 时才被编进构建（`crates/zl/src/main.rs` 的
// `uses_head("Thread")`）。
//
// **这条边界的如实写法**：OpenThread 的 host 连接（CLI over UART / RCP over UART 或 SPI）
// 在本包里是**没有实现的** —— 我们用的是 `HOST_CONNECTION_MODE_NONE`（单芯片自己当节点，
// 不接主机）。这些符号被链接进来，是因为归档里那些 port 对象与
// `esp_openthread_platform.cpp.obj` 同属一个 `--start-group` 的解析闭包，不是因为有人会调它们。
// 真调到就是一条说得清的 `zl_panic`，不会静默返回 0 让上层以为成功了。

#include <driver/uart.h>

// `esp_vfs_read` / `esp_vfs_write` / `esp_vfs_close` 的原型：本包**没有** vendor
// `esp_vfs.h`（`libvfs.a` 只发布了归档），所以在这里给原型。
//
// ⚠ **这三个函数的第一个实参是 `int *`（errno 槽），不是 `int fd`** —— 真板上踩出来的
// （2026-10-21 的第一次烧写，串口原文与反查见 `examples/thread-c6/README.md` §4.1）：
//
//   MCAUSE = 0x7（Store/AMO access fault）  MTVAL = 0x00000001
//   MEPC   = 0x4200d7aa（`esp_vfs_write+0x3e`）  RA = 0x4203c40e（`otTaskletsSignalPending+0x20`）
//
// 把 `libvfs.a` 的 `vfs.c.obj` 拆开看，`esp_vfs_write` 的序言是
// `mv s2, a0; mv a0, a1`，错误分支是 `sw a5, 0x0(s2)`（把 errno 写到 **a0 指向的 int**）——
// 也就是 newlib retarget 的形态 `(struct _reent *r, int fd, const void *data, size_t size)`
// （`_reent` 的第 0 个字段就是 `int _errno`）。我们按 3 实参传 `fd=1` 时，a0 = 1 ⇒
// 它把 errno 写到了地址 **0x1** ⇒ Store access fault。`esp_vfs_read` / `esp_vfs_close`
// 的序言一模一样（`mv s2, a0; mv a0, a1`）⇒ 三个都是这个形状。
//
// 所以这里按**归档里的真实 ABI** 声明，并把我们自己 libc 的 errno 槽（`__errno()`，
// 见 `vendor/idf/src/zl_esp_libc.c`）当第一个实参传进去 —— 两侧的 errno 是同一个。
ssize_t esp_vfs_read(int *errno_slot, int fd, void *dst, size_t size);
ssize_t esp_vfs_write(int *errno_slot, int fd, const void *src, size_t size);
int esp_vfs_close(int *errno_slot, int fd);

ssize_t read(int fd, void *buf, size_t n) { return esp_vfs_read(__errno(), fd, buf, n); }
ssize_t write(int fd, const void *buf, size_t n) { return esp_vfs_write(__errno(), fd, buf, n); }
int close(int fd) { return esp_vfs_close(__errno(), fd); }

// `open`：只有 OpenThread 的 host CLI UART 会调 ⇒ 点名停机（见上表）。
// 签名照 `zl-libc/sys/fcntl.h`（`int open(const char *path, int flags, ...)`）——
// 第三种实参是本构建**不支持**的文件模式；这条路本来就走不到，形状对上就行。
int open(const char *path, int flags, ...) {
  (void)path;
  (void)flags;
  zl_panic("Thread：OpenThread 的 host CLI UART 没有接（open() 是它打开串口设备节点的入口）；"
           "本构建用 HOST_CONNECTION_MODE_NONE —— 节点自己跑，不接主机");
  return -1;
}

// ESP 的 `driver` 组件（GPIO / SPI slave / UART）**没有** vendor 进本包（Arduino 发布的那套
// 只有组件归档，`driver` 不在其中，逐份核过 `lib/`）。下面 11 个符号的唯一引用方是
// `esp_openthread_uart.c.obj` / `esp_openthread_spi_slave.c.obj` —— 都在"host 连接"那条
// 我们不用的路上 ⇒ 全部**点名停机**。

esp_err_t gpio_config(const gpio_config_t *pGPIOConfig) {
  (void)pGPIOConfig;
  zl_panic("Thread：ESP 的 GPIO 驱动（driver 组件）没有 vendor 进本包（gpio_config）；"
           "唯一引用方是 OpenThread 的 SPI slave host 连接，本构建不接主机");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t gpio_set_level(gpio_num_t gpio_num, uint32_t level) {
  (void)gpio_num;
  (void)level;
  zl_panic("Thread：ESP 的 GPIO 驱动没有 vendor 进本包（gpio_set_level）");
  return ESP_ERR_NOT_SUPPORTED;
}

int gpio_get_level(gpio_num_t gpio_num) {
  (void)gpio_num;
  zl_panic("Thread：ESP 的 GPIO 驱动没有 vendor 进本包（gpio_get_level）");
  return 0;
}

esp_err_t gpio_set_pull_mode(gpio_num_t gpio_num, gpio_pull_mode_t pull) {
  (void)gpio_num;
  (void)pull;
  zl_panic("Thread：ESP 的 GPIO 驱动没有 vendor 进本包（gpio_set_pull_mode）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t spi_slave_initialize(spi_host_device_t host, const spi_bus_config_t *bus_config,
                               const spi_slave_interface_config_t *slave_config,
                               spi_dma_chan_t dma_chan) {
  (void)host;
  (void)bus_config;
  (void)slave_config;
  (void)dma_chan;
  zl_panic("Thread：ESP 的 SPI slave 驱动没有 vendor 进本包（spi_slave_initialize）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t spi_slave_free(spi_host_device_t host) {
  (void)host;
  zl_panic("Thread：ESP 的 SPI slave 驱动没有 vendor 进本包（spi_slave_free）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t spi_slave_queue_trans(spi_host_device_t host, const spi_slave_transaction_t *trans_desc,
                                TickType_t ticks_to_wait) {
  (void)host;
  (void)trans_desc;
  (void)ticks_to_wait;
  zl_panic("Thread：ESP 的 SPI slave 驱动没有 vendor 进本包（spi_slave_queue_trans）");
  return ESP_ERR_NOT_SUPPORTED;
}

// 下面三个**原型不在本包 vendor 的头里**（它们在 IDF 的 `components/driver/spi/spi_slave.c`
// 内部；`driver/spi_slave_hd.h` 那棵树没进本包）。签名按**归档里的调用点**取 ——
// `llvm-objdump -dr esp_openthread_spi_slave.c.obj` 的三处：
//   · `spi_slave_queue_reset`      ：0xea `lw a0, 0x0(a5)`（= host_device）后直接 call ⇒ 1 个实参
//   · `spi_slave_queue_reset_isr`  ：0x114 处 a0 仍是 host_device ⇒ 1 个实参
//   · `spi_slave_queue_trans_isr`  ：0x124 `lw a0, 0x0(a5)`（host）、0x120 `lw a1, 0x0(s2)`
//                                    （= `&s_spi_transaction`）⇒ 2 个实参
// 它们**永远不会被调到**（host 连接没接），签名只影响链接能否通过；写成这样就够了。
esp_err_t spi_slave_queue_reset(spi_host_device_t host) {
  (void)host;
  zl_panic("Thread：ESP 的 SPI slave 驱动没有 vendor 进本包（spi_slave_queue_reset）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t spi_slave_queue_reset_isr(spi_host_device_t host) {
  (void)host;
  zl_panic("Thread：ESP 的 SPI slave 驱动没有 vendor 进本包（spi_slave_queue_reset_isr）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t spi_slave_queue_trans_isr(spi_host_device_t host,
                                    const spi_slave_transaction_t *trans_desc) {
  (void)host;
  (void)trans_desc;
  zl_panic("Thread：ESP 的 SPI slave 驱动没有 vendor 进本包（spi_slave_queue_trans_isr）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t uart_driver_install(uart_port_t uart_num, int rx_buffer_size, int tx_buffer_size,
                              int queue_size, QueueHandle_t *uart_queue, int intr_alloc_flags) {
  (void)uart_num;
  (void)rx_buffer_size;
  (void)tx_buffer_size;
  (void)queue_size;
  (void)uart_queue;
  (void)intr_alloc_flags;
  zl_panic("Thread：ESP 的 UART 驱动组件没有 vendor 进本包（uart_driver_install）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t uart_driver_delete(uart_port_t uart_num) {
  (void)uart_num;
  zl_panic("Thread：ESP 的 UART 驱动组件没有 vendor 进本包（uart_driver_delete）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t uart_param_config(uart_port_t uart_num, const uart_config_t *uart_config) {
  (void)uart_num;
  (void)uart_config;
  zl_panic("Thread：ESP 的 UART 驱动组件没有 vendor 进本包（uart_param_config）");
  return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t uart_set_pin(uart_port_t uart_num, int tx_io_num, int rx_io_num, int rts_io_num,
                       int cts_io_num) {
  (void)uart_num;
  (void)tx_io_num;
  (void)rx_io_num;
  (void)rts_io_num;
  (void)cts_io_num;
  zl_panic("Thread：ESP 的 UART 驱动组件没有 vendor 进本包（uart_set_pin）");
  return ESP_ERR_NOT_SUPPORTED;
}

// 这两个是 `libvfs.a` 的 `vfs_uart.c` 引用的（它的 `uart_tx_char_via_driver` /
// `uart_rx_char_via_driver` 就是"把 VFS 的读写转到 UART 驱动上"）。**同一个理由**：
// 本包没有 ESP 的 UART 驱动组件 ⇒ 点名停机。它们只有在有人真的对 UART 的 VFS 设备节点
// 读写时才会被调到，而我们的控制台走 ROM（不经过 VFS）。
int uart_read_bytes(uart_port_t uart_num, void *buf, uint32_t length, TickType_t ticks_to_wait) {
  (void)uart_num;
  (void)buf;
  (void)length;
  (void)ticks_to_wait;
  zl_panic("Thread：ESP 的 UART 驱动组件没有 vendor 进本包（uart_read_bytes）");
  return -1;
}

int uart_write_bytes(uart_port_t uart_num, const void *src, size_t size) {
  (void)uart_num;
  (void)src;
  (void)size;
  zl_panic("Thread：ESP 的 UART 驱动组件没有 vendor 进本包（uart_write_bytes）");
  return -1;
}

// `time()`：**本构建没有 wall clock**（没有 RTC 校准、也没有 NTP），返回 epoch 0。
//
// 这不是"顺手补的假实现"，而是本仓库的既有口径：`vendor/idf/src/zl_esp_libc.c` 的
// `gettimeofday` / `localtime_r` 就是"时间是零值"（`include/zl-libc/time.h` 的注释原文），
// 这里与它们保持同一个答案。
//
// **谁引用它**：`libmbedtls_2.a` 的 `ssl_client.c:772`（`mbedtls_ssl_write_client_hello` 的
// 证书时间检查）与 `esp_platform_time.c:14`（`mbedtls_ms_time`）。OpenThread 确实用 mbedtls，
// 但只用**对称加密 + ECDSA**（`mbedtls_aes_*` / `mbedtls_sha256_*` / `mbedtls_ecdsa_*`），
// 而 DTLS（`ot::MeshCoP::SecureTransport`）只在"加入一个已有网络"的 commissioning 里跑 ——
// 本示例是单节点自建网，不走那条路。**如实标注**：真要做 commissioning 时，这个 0 会让
// 依赖时间的判断（证书有效期 / 握手超时）没有意义 ⇒ 那时必须先把 wall clock 接上。
//
// **签名为什么不 include `<time.h>`**：本仓库的 `zl-libc/time.h` 与 `zl-libc/sys/select.h`
// 各自定义了一份 `struct timeval`（两处都没有共享的防重复宏，而 `esp_openthread_types.h`
// 一定会带进后者）⇒ 同时 include 就是 "redefinition of 'timeval'"。
// `time_t` 在这个目标是 `long`（`zl-libc/time.h:6` 的 `typedef long time_t;`），
// 所以这里用 `long` 定义，**与 mbedtls 期望的 `time_t time(time_t *)` 同一个 ABI**
// （RISC-V ILP32：返回值一个整数寄存器、实参一个指针）。
long time(long *t) {
  if (t != NULL) {
    *t = 0;
  }
  return 0;
}

#endif // CONFIG_IDF_TARGET_ESP32C6
