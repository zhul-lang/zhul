// ESP32-C3 的 **WiFi HAL 落地**（调用 esp-idf 的 WiFi 栈；本文件是本仓库自写）。
//
// 分工：语言层（`spec/stdlib.json` 的 `Wifi` 种类）只描述能力与签名；**真正的实现**在这一
// 文件里 —— 与 UART/I²C/SPI/PWM 落在 `registers.c`/`drivers.h` 是同一个规矩：芯片相关
// 的调用序列属于芯片包。方法模板（`spec/stdlib.json` 的 `c`）直接调这里的五个入口
// （`zl_wifi_scan/join/ip/rssi/disconnect`），因此**签名就是语言层的契约**，声明在
// `drivers.h` 的「WiFi STA」一节（具名状态码也在那里）。
//
// 为什么入口**不带句柄**：ESP32-C3 只有一个 WiFi 硬件，`esp_wifi` 是全局单例 ⇒ 没有
// "第二个实例"可区分（与 `zl_i2c_*` 的"引脚即总线"不同，别照抄）。
//
// ## 初始化序列（每一步都有出处）
//
// | 步骤 | 调用 | 出处 |
// | --- | --- | --- |
// | 1 | `nvs_flash_init()` | `esp_wifi` 的配置与 PHY 校准数据都存在 NVS（`esp_wifi/src/*.c` 引用 `nvs_open`，见 vendor/idf/SOURCE 的符号表）；**需要分区表里有 data/nvs 分区**（见 `crates/zl-link/src/boot_chain.rs` 的 IDF 默认单 app 表） |
// | 2 | `esp_netif_init()` | `esp_netif` 的协议栈初始化（`esp_netif.h`；lwIP 的 netif 由它创建） |
// | 3 | `esp_event_loop_create_default()` | `esp_wifi_init` 的事件走默认事件循环（`esp_event.h`） |
// | 4 | `esp_wifi_init(&cfg)` | `WIFI_INIT_CONFIG_DEFAULT()`（`esp_wifi.h`） |
// | 5 | `esp_wifi_set_mode(WIFI_MODE_STA)` | 任务要求 STA（`esp_wifi.h` 的 `wifi_mode_t`） |
// | 6 | `esp_wifi_start()` | 同上 |
// | 7 | `esp_wifi_scan_start(&cfg, true)` | **阻塞式**扫描（`block=true`），`wifi_scan_config_t` 全 0 = 全信道全 SSID |
// | 8 | `esp_wifi_scan_get_ap_num` / `esp_wifi_scan_get_ap_records` | 取结果（`wifi_ap_record_t` 有 `ssid`/`rssi`/`primary`） |
//
// ## 凭据（**不进仓库**）
//
// `zl_wifi_join()` 的 SSID/密码**只有两处来源**，按优先级：
//   ① **构建期注入**：宏 `ZL_WIFI_SSID` / `ZL_WIFI_PASS`（`zl build` 读同名环境变量，
//      见 `crates/zl/src/main.rs` 的 `wifi_credential_defines()` 与
//      `examples/wifi-scan/README.md`）；
//   ② 实参（`join(ssid, pass)` 的字节；首字节 0 = 空）。
// 注入存在时**实参被忽略** —— 写进源码的凭据不该盖掉环境变量。两处都没有 ⇒
// `ZL_WIFI_ERR_NO_CRED` 并打印「未注入凭据」，**绝不内置任何默认凭据**（连空串默认值都
// 不编进来：没注入就是"没有这个宏"）。
//
// ## 如实标注
//
// * 整条路（`scan` / `join` / `ip` / `rssi` / `disconnect`）**没在硅上验证过**：这一轮
//   真板停在「进不了下载模式」（见 `examples/wifi-scan/README.md` 的「卡点」）。
// * `zl_wifi_ip()` 取 `esp_netif_get_ip_info()` 的 IPv4 地址，按**字节**打包成
//   `(a<<24)|(b<<16)|(c<<8)|d`。**为什么不直接返回 `ip.addr`**：lwIP 的 `ip4_addr_t.addr`
//   是**网络字节序**（`esp_ip4_addr_t` 与它同布局），在小端机上直接读到的 u32 是
//   `d<<24|…` —— 那与 `spec/stdlib.md` §2.6 写的四字节打包**不一致**。按字节读与端序无关。
// * `zl_wifi_rssi()` 取已连接 AP 的信号强度（`esp_wifi_sta_get_ap_info()`）；
//   未连接返回 0（而不是编一个数）。
// * `join()` 等两段时间：关联最多 20 s（100 × 200 ms）、拿到 DHCP 地址最多 10 s
//   （50 × 200 ms）。两段都由 `vTaskDelay` 让出 CPU 给 wifi 任务；超时返回具名码。

#include <stdint.h>
#include <stdbool.h>
#include <string.h>

#include <esp_err.h>
#include <esp_wifi.h>
#include <esp_event.h>
#include <esp_netif.h>
#include <nvs_flash.h>
#include <freertos/FreeRTOS.h>
#include <freertos/task.h>

// 打印：用本仓库的 freestanding `printf`（`vendor/idf/src/zl_esp_libc.c`，写 UART0）。
// 不引入 IDF 的 log 宏（那套要走 esp_log 的等级过滤与 vprintf，见 SOURCE 的说明）。
int printf(const char *fmt, ...);

// 具名状态码与缓冲契约来自 `drivers.h`（**唯一来源**；cgen 也按它判断这个芯片包有没有
// WiFi HAL）。这里 include 它而不是重抄一遍数字 —— 两处各写一套迟早对不上。
#include "drivers.h"

/// 一次扫描最多返回/打印多少个 AP（`esp_wifi_scan_get_ap_records` 的缓冲大小）。
/// 20 是**本实现的选择**（不是硬件限制：C3 的扫描结果上限由 `esp_wifi` 决定，见
/// `esp_wifi.h` 的 `esp_wifi_scan_get_ap_num` 注释）。超出的会如实打印"还有 N 个未列出"。
#define ZL_WIFI_MAX_AP 20

/// 关联的最长等待：100 × 200 ms = 20 s（`vTaskDelay` 让出 CPU 给 wifi 任务）。
#define ZL_WIFI_JOIN_POLLS 100
/// 拿到 DHCP 地址的最长等待：50 × 200 ms = 10 s（关联成功之后才算）。
#define ZL_WIFI_DHCP_POLLS 50
/// 两次轮询之间的间隔（毫秒）。
#define ZL_WIFI_POLL_MS 200

static bool s_inited;
static esp_netif_t *s_netif;

// 构建期注入的凭据。**没有** `-D` 时不是"空字符串默认值"，而是**空指针语义的空串**：
// 下面用 `[0] != 0` 判断"有没有注入"，所以两种情况（未定义 / 定义成空）等价。
#ifdef ZL_WIFI_SSID
static const char *const s_injected_ssid = ZL_WIFI_SSID;
#else
static const char *const s_injected_ssid = "";
#endif
#ifdef ZL_WIFI_PASS
static const char *const s_injected_pass = ZL_WIFI_PASS;
#else
static const char *const s_injected_pass = "";
#endif

/// 幂等初始化：重复调用只做一次（ZL 的 `periph` 可以在多处被用到）。
static bool wifi_init_once(void)
{
    if (s_inited) {
        return true;
    }
    esp_err_t e = nvs_flash_init();
    if (e != ESP_OK) {
        // NVS 起不来不影响扫描（PHY 校准数据存不进去 ⇒ 每次上电做全量校准），
        // 但要说出来：这是**降级**，不是正常路径。分区表缺 `nvs` 时就是这条。
        printf("[wifi] nvs_flash_init 失败: 0x%x（继续：校准数据不会持久化；"
               "分区表是否缺 data/nvs？）\r\n",
               (unsigned)e);
    }
    e = esp_netif_init();
    if (e != ESP_OK && e != ESP_ERR_INVALID_STATE) {
        printf("[wifi] esp_netif_init 失败: 0x%x\r\n", (unsigned)e);
        return false;
    }
    e = esp_event_loop_create_default();
    if (e != ESP_OK && e != ESP_ERR_INVALID_STATE) {
        printf("[wifi] esp_event_loop_create_default 失败: 0x%x\r\n", (unsigned)e);
        return false;
    }
    s_netif = esp_netif_create_default_wifi_sta();
    wifi_init_config_t cfg = WIFI_INIT_CONFIG_DEFAULT();
    e = esp_wifi_init(&cfg);
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_init 失败: 0x%x\r\n", (unsigned)e);
        return false;
    }
    e = esp_wifi_set_mode(WIFI_MODE_STA);
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_set_mode(STA) 失败: 0x%x\r\n", (unsigned)e);
        return false;
    }
    e = esp_wifi_start();
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_start 失败: 0x%x\r\n", (unsigned)e);
        return false;
    }
    s_inited = true;
    return true;
}

/// 把 `ssid`（最多 32 字节）按 **NUL 补满**写进 `out_ssids + i * ZL_WIFI_SSID_STRIDE`。
/// 补满（而不是只写有效字节）是为了**不把上一轮的旧 SSID 尾巴漏给调用方**。
static void put_ssid(uint8_t *out_ssids, uint16_t i, const uint8_t *ssid)
{
    uint8_t *dst = out_ssids + (uint32_t)i * ZL_WIFI_SSID_STRIDE;
    uint32_t n = 0;
    while (n < ZL_WIFI_SSID_MAX && ssid[n]) {
        dst[n] = ssid[n];
        n++;
    }
    for (; n < ZL_WIFI_SSID_STRIDE; n++) {
        dst[n] = 0;
    }
}

/// 结构化参数校验：**先校验、后初始化**（一次坏调用不该把射频点起来）。
/// 返回 `ZL_WIFI_OK` 表示参数可用；否则返回具名码并已打印原因。
static uint32_t scan_check_args(uint32_t ssids_cap, uint32_t rssis_cap, uint32_t n_cap,
                                uint32_t limit)
{
    if (limit == 0) {
        printf("[wifi] scan：limit = 0，没有可返回的格子（返回 ZL_WIFI_ERR_ARG）\r\n");
        return ZL_WIFI_ERR_ARG;
    }
    if (n_cap < 1) {
        printf("[wifi] scan：out_n 至少要 1 个 u32（返回 ZL_WIFI_ERR_ARG）\r\n");
        return ZL_WIFI_ERR_ARG;
    }
    // 容量的算法与头文件的契约一致：SSID 每格 33 字节。用除法而不是乘法判，
    // 避免 `limit * STRIDE` 在 32 位下溢出（limit 是外部来的）。
    if (ssids_cap / ZL_WIFI_SSID_STRIDE < limit) {
        printf("[wifi] scan：out_ssids 容量 %u 字节 < limit(%u) × %u 字节（返回 ZL_WIFI_ERR_ARG）\r\n",
               (unsigned)ssids_cap, (unsigned)limit, (unsigned)ZL_WIFI_SSID_STRIDE);
        return ZL_WIFI_ERR_ARG;
    }
    if (rssis_cap < limit) {
        printf("[wifi] scan：out_rssis 容量 %u < limit(%u)（返回 ZL_WIFI_ERR_ARG）\r\n",
               (unsigned)rssis_cap, (unsigned)limit);
        return ZL_WIFI_ERR_ARG;
    }
    return ZL_WIFI_OK;
}

/// `Wifi.scan()`：阻塞扫描一次，把每个 AP 的 SSID/RSSI **写进调用方的缓冲**，
/// 并把 **SSID / RSSI / 信道** 打到串口；返回具名状态码（0 = 成功）。
///
/// 为什么串口那份也打：ZL 没有字符串类型（`spec/stdlib.json` 的 `typeNames` 里只有
/// 数值/bool/Duration/ctx），SSID 是字节串 ⇒ 格式化只能在 C 侧做。语言层拿到的是
/// 缓冲区里的字节（`u8[limit * ZL_WIFI_SSID_STRIDE]`）与 dBm（`i16[limit]`）。
uint32_t zl_wifi_scan(uint8_t *out_ssids, uint32_t out_ssids_cap, int16_t *out_rssis,
                      uint32_t out_rssis_cap, uint32_t *out_n, uint32_t out_n_cap, uint32_t limit)
{
    uint32_t arg = scan_check_args(out_ssids_cap, out_rssis_cap, out_n_cap, limit);
    if (arg != ZL_WIFI_OK) {
        return arg;
    }
    if (!wifi_init_once()) {
        return ZL_WIFI_ERR_INIT;
    }
    wifi_scan_config_t sc = {0};  // 全信道、全 SSID、主动扫描（缺省值，见 esp_wifi.h）
    esp_err_t e = esp_wifi_scan_start(&sc, true);
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_scan_start 失败: 0x%x（返回 ZL_WIFI_ERR_SCAN）\r\n", (unsigned)e);
        return ZL_WIFI_ERR_SCAN;
    }
    uint16_t num = 0;
    e = esp_wifi_scan_get_ap_num(&num);
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_scan_get_ap_num 失败: 0x%x（返回 ZL_WIFI_ERR_SCAN）\r\n",
               (unsigned)e);
        return ZL_WIFI_ERR_SCAN;
    }
    uint16_t want = num > ZL_WIFI_MAX_AP ? (uint16_t)ZL_WIFI_MAX_AP : num;
    if ((uint32_t)want > limit) {
        want = (uint16_t)limit;  // 调用方的缓冲只有这么多格
    }
    static wifi_ap_record_t recs[ZL_WIFI_MAX_AP];
    memset(recs, 0, sizeof recs);
    uint16_t got = want;
    if (want > 0) {
        e = esp_wifi_scan_get_ap_records(&got, recs);
        if (e != ESP_OK) {
            printf("[wifi] esp_wifi_scan_get_ap_records 失败: 0x%x（返回 ZL_WIFI_ERR_SCAN）\r\n",
                   (unsigned)e);
            return ZL_WIFI_ERR_SCAN;
        }
    }
    printf("[wifi] scan 完成：共 %u 个 AP（列出 %u 个）\r\n", (unsigned)num, (unsigned)got);
    for (uint16_t i = 0; i < got; i++) {
        // SSID 是 33 字节定长、可能不带结束符 ⇒ 手动按长度截断后打印
        char ssid[33];
        int n = 0;
        while (n < 32 && recs[i].ssid[n]) {
            ssid[n] = (char)recs[i].ssid[n];
            n++;
        }
        ssid[n] = 0;
        printf("  [%u] ssid=\"%s\" rssi=%d ch=%u\r\n", (unsigned)i, ssid, (int)recs[i].rssi,
               (unsigned)recs[i].primary);
        // 同一份结果同时写进调用方的缓冲（语言层能读到的就是这一份）
        put_ssid(out_ssids, i, recs[i].ssid);
        out_rssis[i] = (int16_t)recs[i].rssi;
    }
    if (num > got) {
        printf("  …还有 %u 个未列出（上限 %u）\r\n", (unsigned)(num - got), (unsigned)ZL_WIFI_MAX_AP);
    }
    out_n[0] = (uint32_t)got;
    return ZL_WIFI_OK;
}

/// `Wifi.join()`：用**构建期注入的**（优先）或实参给的 SSID/密码加入 AP，
/// 等到 DHCP 拿到地址才算成功。返回具名状态码（0 = 成功）。
uint32_t zl_wifi_join(const uint8_t *ssid, uint32_t ssid_len, const uint8_t *pass,
                      uint32_t pass_len)
{
    const uint8_t *use_ssid;
    uint32_t use_ssid_len;
    const uint8_t *use_pass;
    uint32_t use_pass_len;
    if (s_injected_ssid[0] != 0) {
        // ① 构建期注入优先：实参被忽略（写进源码的凭据不该盖掉环境变量）
        use_ssid = (const uint8_t *)s_injected_ssid;
        use_ssid_len = (uint32_t)strlen(s_injected_ssid);
        use_pass = (const uint8_t *)s_injected_pass;
        use_pass_len = (uint32_t)strlen(s_injected_pass);
    } else if (ssid == NULL || ssid_len == 0 || ssid[0] == 0) {
        // ② 未注入、实参也是空 ⇒ 没有凭据可用。**绝不编默认值**。
        printf("[wifi] join：未注入凭据 —— 本次构建没有 `ZL_WIFI_SSID` / `ZL_WIFI_PASS`"
               "（环境变量），实参也是空；返回 ZL_WIFI_ERR_NO_CRED\r\n");
        printf("[wifi]       凭据不进仓库，见 examples/wifi-scan/README.md 的「凭据」一节\r\n");
        return ZL_WIFI_ERR_NO_CRED;
    } else {
        use_ssid = ssid;
        use_ssid_len = ssid_len;
        use_pass = pass;
        use_pass_len = pass_len;
    }
    if (use_ssid_len > ZL_WIFI_SSID_MAX) {
        printf("[wifi] join：SSID 长 %u 字节 > %u（802.11 上限；返回 ZL_WIFI_ERR_ARG）\r\n",
               (unsigned)use_ssid_len, (unsigned)ZL_WIFI_SSID_MAX);
        return ZL_WIFI_ERR_ARG;
    }
    if (use_pass_len > ZL_WIFI_PASS_MAX) {
        // 不静默截断密码（截断之后就变成"密码错"，那种错极难查）
        printf("[wifi] join：密码长 %u 字节 > %u（返回 ZL_WIFI_ERR_ARG）\r\n",
               (unsigned)use_pass_len, (unsigned)ZL_WIFI_PASS_MAX);
        return ZL_WIFI_ERR_ARG;
    }
    if (!wifi_init_once()) {
        return ZL_WIFI_ERR_INIT;
    }
    wifi_config_t cfg;
    memset(&cfg, 0, sizeof cfg);
    for (uint32_t i = 0; i < use_ssid_len; i++) {
        cfg.sta.ssid[i] = use_ssid[i];
    }
    for (uint32_t i = 0; i < use_pass_len; i++) {
        cfg.sta.password[i] = use_pass[i];
    }
    cfg.sta.threshold.authmode = WIFI_AUTH_OPEN;  // 由 AP 决定；加密方式握手时再定
    esp_err_t e = esp_wifi_set_config(WIFI_IF_STA, &cfg);
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_set_config 失败: 0x%x（返回 ZL_WIFI_ERR_JOIN）\r\n", (unsigned)e);
        return ZL_WIFI_ERR_JOIN;
    }
    e = esp_wifi_connect();
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_connect 失败: 0x%x（返回 ZL_WIFI_ERR_JOIN）\r\n", (unsigned)e);
        return ZL_WIFI_ERR_JOIN;
    }
    printf("[wifi] 正在连接 \"%s\"（最多等 20 s）…\r\n", (const char *)use_ssid);
    // 轮询而不是事件回调：本 HAL 没有任务上下文，事件回调需要 semaphore；
    // `vTaskDelay` 让出 CPU 给 wifi 任务。
    bool associated = false;
    for (int i = 0; i < ZL_WIFI_JOIN_POLLS; i++) {
        wifi_ap_record_t ap;
        if (esp_wifi_sta_get_ap_info(&ap) == ESP_OK) {
            associated = true;
            printf("[wifi] 已关联，RSSI=%d ch=%u\r\n", (int)ap.rssi, (unsigned)ap.primary);
            break;
        }
        vTaskDelay(pdMS_TO_TICKS(ZL_WIFI_POLL_MS));
    }
    if (!associated) {
        printf("[wifi] 关联超时（%d s；返回 ZL_WIFI_ERR_JOIN）\r\n",
               ZL_WIFI_JOIN_POLLS * ZL_WIFI_POLL_MS / 1000);
        return ZL_WIFI_ERR_JOIN;
    }
    // 再等 DHCP：`ip()` 与随后的 socket 调用都要一个真正的地址。等不到就说清楚，
    // 不把"关联上了"当成"能通信"（那是两种不同的失败）。
    for (int i = 0; i < ZL_WIFI_DHCP_POLLS; i++) {
        if (zl_wifi_ip() != 0) {
            printf("[wifi] 已拿到 IPv4 地址（返回 ZL_WIFI_OK）\r\n");
            return ZL_WIFI_OK;
        }
        vTaskDelay(pdMS_TO_TICKS(ZL_WIFI_POLL_MS));
    }
    printf("[wifi] 已关联但 %d s 内没拿到 DHCP 地址（返回 ZL_WIFI_ERR_JOIN）\r\n",
           ZL_WIFI_DHCP_POLLS * ZL_WIFI_POLL_MS / 1000);
    return ZL_WIFI_ERR_JOIN;
}

/// `Wifi.ip()`：当前 STA 的 IPv4 地址，**四字节打包**成 `(a<<24)|(b<<16)|(c<<8)|d`
/// （`a.b.c.d` 的意义）；未拿到地址返回 0。
///
/// 按**字节**读而不是直接返回 `ip.ip.addr`：lwIP 的 `ip4_addr_t.addr` 是网络字节序，
/// 在小端机上直接当 u32 读会得到 `d<<24|c<<16|b<<8|a`（与规范的打包相反）。
uint32_t zl_wifi_ip(void)
{
    if (!s_inited || !s_netif) {
        return 0;
    }
    esp_netif_ip_info_t ip;
    memset(&ip, 0, sizeof ip);
    if (esp_netif_get_ip_info(s_netif, &ip) != ESP_OK) {
        return 0;
    }
    // 网络字节序的 u32 在内存里就是 [a][b][c][d] ⇒ 按字节取与主机端序无关。
    const uint8_t *b = (const uint8_t *)&ip.ip.addr;
    return ((uint32_t)b[0] << 24) | ((uint32_t)b[1] << 16) | ((uint32_t)b[2] << 8) | (uint32_t)b[3];
}

/// `Wifi.rssi()`：已连接 AP 的 RSSI（dBm）；未连接返回 0。
int32_t zl_wifi_rssi(void)
{
    wifi_ap_record_t ap;
    memset(&ap, 0, sizeof ap);
    if (esp_wifi_sta_get_ap_info(&ap) != ESP_OK) {
        return 0;
    }
    return (int32_t)ap.rssi;
}

/// `Wifi.disconnect()`：断开当前关联；返回具名状态码（0 = 已断开）。
///
/// 本就没连着（`ESP_ERR_WIFI_NOT_CONNECT`）也算成功 —— "断开"这个动作的终态已经成立；
/// 但**没初始化过**是另一回事：那是调用顺序错了，点名报 `ZL_WIFI_ERR_NOT_INIT`。
uint32_t zl_wifi_disconnect(void)
{
    if (!s_inited) {
        printf("[wifi] disconnect：WiFi 还没初始化过（返回 ZL_WIFI_ERR_NOT_INIT）\r\n");
        return ZL_WIFI_ERR_NOT_INIT;
    }
    esp_err_t e = esp_wifi_disconnect();
    if (e == ESP_ERR_WIFI_NOT_CONNECT) {
        printf("[wifi] disconnect：本来就没连着（返回 ZL_WIFI_OK）\r\n");
        return ZL_WIFI_OK;
    }
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_disconnect 失败: 0x%x（返回 ZL_WIFI_ERR_DISCONNECT）\r\n",
               (unsigned)e);
        return ZL_WIFI_ERR_DISCONNECT;
    }
    printf("[wifi] 已断开（返回 ZL_WIFI_OK）\r\n");
    return ZL_WIFI_OK;
}

// ── 把五个入口**钉进镜像**（`used` + 取地址的常量表）
//
// 为什么不让 `--gc-sections` 把它们回收：这五个函数是"这条 vendor 链到底能不能用"的
// 判据 —— 它们背后是 nvs_flash（C++）/ esp_wifi / lwip / 闭源 blob 的整条依赖。
// 只有真的被引用，链接器才会把那些归档拉进来、缺符号才会**在构建期**炸。
// 留给运行时再由 ZL 程序按需调用（该不该调是程序的事），但"能不能链上"必须是每次构建的硬门禁。
// 代价：实测镜像 +约 20 KB（见 examples/wifi-scan/README.md 的「体积」一节）。
// 注意 `retain` 与 `used` 都要：`used` 只挡住**编译器**，`--gc-sections` 是**链接器**在做，
// 只有 `retain`（`SHF_GNU_RETAIN`）才让链接器也保留（clang 13+ 支持）。
void *const zl_wifi_hal_keep[] __attribute__((used, retain)) = {
    (void *)zl_wifi_scan,
    (void *)zl_wifi_join,
    (void *)zl_wifi_ip,
    (void *)zl_wifi_rssi,
    (void *)zl_wifi_disconnect,
};
