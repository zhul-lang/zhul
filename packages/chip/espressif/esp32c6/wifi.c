// ESP32-C6 的 **WiFi HAL 落地**（调用 esp-idf 的 WiFi 栈；本文件是本仓库自写）。
//
// 分工与 C3 相同（`packages/chip/espressif/esp32c3/wifi.c` 是同一套形状）：
// 语言层（`spec/stdlib.json` 的 `Wifi` 种类）只描述能力与签名；**真正的实现**在这一文件里。
// 方法模板（`spec/stdlib.json` 的 `c`）直接调这里的入口，因此**签名就是语言层的契约**，
// 声明在 `drivers.h` 的「WiFi」一节（具名状态码也在那里）。
//
// ## 这颗芯片凭什么有 WiFi：`vendor/idf/`
//
// `zl build` 发现程序声明了 `Wifi` / `Net` 外设时，就把芯片包的 `vendor/idf/idf.toml`
// 那条链换上来（`trigger = "wifi"`）—— esp-idf v5.1.4 的 esp_wifi / lwIP / FreeRTOS /
// 闭源射频 blob（出处与每份 SHA-256 见 `vendor/idf/SOURCE`）。**没有那条链就编不过**：
// 没有 FreeRTOS 的任务/延时、没有 lwIP 的 socket、没有射频 blob 的 PHY。
//
// ## 两种工作模式（**同一个 esp_wifi 单例**，切换要走 `set_mode`）
//
//   · **AP**（`ap_start` / `http_serve`）：热点 `ZL-C6`（名字可由 `ZL_WIFI_SSID` 注入覆盖，
//     密码由 `ZL_WIFI_PASS` 注入；**没注入就是开放热点**——不内置任何默认密码）。
//     热点地址 192.168.4.1 来自 `esp_netif_create_default_wifi_ap()`
//     （`vendor/idf/include/esp_wifi/include/esp_wifi_default.h:83`；DHCP 服务器同一份）。
//   · **STA**（`scan` / `join` / `ip` / `rssi` / `disconnect`）：与 C3 的五个入口同一套
//     esp_wifi 调用序列（`esp_wifi.h` 的行号逐条见下）。
//
// ## 调用序列（每一步都有出处；行号指本包 vendor 的头文件）
//
// | 步骤 | 调用 | 出处 |
// | --- | --- | --- |
// | 1 | `nvs_flash_init()` | PHY 校准数据与 wifi 配置存在 NVS（`nvs_flash/include/nvs_flash.h:65`）；**要求分区表里有 data/nvs**（本机这块板的出厂表有：0x9000/0x6000） |
// | 2 | `esp_netif_init()` | `esp_netif/include/esp_netif.h:40` |
// | 3 | `esp_event_loop_create_default()` | `esp_event/include/esp_event.h:70`（esp_wifi 的事件走默认事件循环） |
// | 4 | `esp_wifi_init(&cfg)` | `esp_wifi/include/esp_wifi.h:329`；`WIFI_INIT_CONFIG_DEFAULT()` 同文件 `:283` |
// | 5 | `esp_netif_create_default_wifi_ap()` | `esp_wifi/include/esp_wifi_default.h:83`（热点 + DHCP 服务器 + 192.168.4.1） |
// | 6 | `esp_wifi_set_mode(WIFI_MODE_AP)` | `esp_wifi.h:357`；`WIFI_MODE_AP` = `esp_wifi_types.h:23` |
// | 7 | `esp_wifi_set_config(WIFI_IF_AP, &cfg)` | `esp_wifi.h:917`；`wifi_ap_config_t` 的字段见 `esp_wifi_types.h:286-302` |
// | 8 | `esp_wifi_start()` | `esp_wifi.h:386` |
// | 9 | `esp_netif_get_ip_info()` 等 192.168.4.1 | `esp_netif.h:436` |
// | 10 | `socket/bind/listen/accept/recv/send` | lwIP 的 socket 面：`include/lwip/lwip/src/include/lwip/sockets.h`（两层头，转发壳在 `include/lwip/include/lwip/sockets.h`） |
//
// ## 凭据（**不进仓库**）
//
// `join()` 与 `ap_start()` 的 SSID/密码只有两处来源，按优先级：
//   ① **构建期注入**：宏 `ZL_WIFI_SSID` / `ZL_WIFI_PASS`（`zl build` 读同名环境变量，
//      见 `crates/zl/src/main.rs` 的 `wifi_credential_defines()`）；
//   ② 实参（`ssid` / `pass` 的字节；首字节 0 = 空）。
// 注入存在时实参被忽略。两处都没有 ⇒ `ZL_WIFI_ERR_NO_CRED` 并打印「未注入凭据」。
// **绝不内置任何凭据**（连空串默认值都不编进来：没注入就是"没有这个宏"）。
//
// ## 如实标注（真板验证状态写在 `examples/wifi-ap-c6/README.md`）
//
//   · AP + 一条阻塞式 HTTP 应答**已在本机真板跑通**（手机连 `ZL-C6` → 浏览器开
//     http://192.168.4.1/ 看到页面）—— 见该 README 的「真板」一节与串口原始字节；
//   · STA 那五个入口（scan/join/ip/rssi/disconnect）与 C3 同一套调用序列，**本轮没在
//     C6 上单独做真板验证**（这一轮的任务是 AP）；实现与 C3 对齐，不宣称"已验证"。

// ### 构建门禁（**裸机档不参与编译**）
//
// 本文件只有 IDF 构建才有意义（看门狗/`esp_wifi`/lwIP 全在 `vendor/idf/` 里）。而
// `zl build` 会把芯片包目录下的 `wifi.c` **无条件**编进来（`crates/zl/src/main.rs` 的
// `extra` 列表）；裸机 C6 示例（`examples/blink-c6`）没有 IDF 的头文件搜索路径 ⇒
// 不加这个门就会在 `#include <string.h>` 处报 "file not found"，把一条本来好好的
// 裸机构建弄坏（真板构建实测过）。`CONFIG_IDF_TARGET_ESP32C6` 由 `vendor/idf/sdkconfig.h`
// 经 `-include` 带进来，**只有 IDF 构建才有** ⇒ 裸机档这里编译成一个空翻译单元。
#if defined(CONFIG_IDF_TARGET_ESP32C6)

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

#include <esp_err.h>
#include <esp_event.h>
#include <esp_netif.h>
#include <esp_wifi.h>
#include <esp_wifi_default.h>
#include <freertos/FreeRTOS.h>
#include <freertos/task.h>
#include <lwip/sockets.h>
#include <nvs_flash.h>

// 打印：本仓库的 freestanding `printf`（`vendor/idf/src/zl_esp_libc.c` → 芯片包的
// `zl_console_write` → ROM 的 `uart_tx_one_char2` → UART0 → 板上的 CH343）。
// 不用 IDF 的 log 宏（那套要走 esp_log 的等级过滤与 vprintf）。
int printf(const char *fmt, ...);
// 逐点进度用**不带格式化**的直写（`printf` 出问题时也要能看见"走到哪一步"）。
void zl_console_write(const char *s, unsigned n);
#define ZL_TRACE(msg) zl_console_write(msg, (unsigned)(sizeof(msg) - 1u))

// 具名状态码与缓冲契约来自 `drivers.h`（**唯一来源**；cgen 也按它判断这个芯片包有没有
// WiFi HAL）。这里 include 它而不是重抄一遍数字 —— 两处各写一套迟早对不上。
#include "drivers.h"

/// 一次扫描最多返回/打印多少个 AP（本实现的选择，不是硬件限制）。
#define ZL_WIFI_MAX_AP 20
/// 关联的最长等待：100 × 200 ms = 20 s（`vTaskDelay` 让出 CPU 给 wifi 任务）。
#define ZL_WIFI_JOIN_POLLS 100
/// 拿到 DHCP 地址的最长等待：50 × 200 ms = 10 s。
#define ZL_WIFI_DHCP_POLLS 50
/// 两次轮询之间的间隔（毫秒）。
#define ZL_WIFI_POLL_MS 200
/// 等 AP 自己拿到 192.168.4.1 的最长等待：30 × 100 ms = 3 s。
#define ZL_WIFI_AP_POLLS 30
/// HTTP 请求头的读取上限（GET 一个页面只要一行，512 字节远远够；超出就按"只看头"处理）。
#define ZL_HTTP_REQ_MAX 512
/// 页面里被替换成计数的标记（7 字节）。
#define ZL_HTTP_COUNT_MARK "%count%"
#define ZL_HTTP_COUNT_MARK_LEN 7u
/// 页面上那个按钮请求的路径（切 GPIO4）。
#define ZL_HTTP_LED_PATH "/led"
/// 浏览器自动要的图标：回 204，免得把日志刷满。
#define ZL_HTTP_FAVICON_PATH "/favicon.ico"

/// 本机热点上被按钮切换的引脚：**GPIO4**（板级事实见 `examples/blink-c6/README.md`：
/// 这块板 GPIO4 / GPIO5 各接一颗 LED；AP 示例用 GPIO4 做"页面上的按钮"）。
#define ZL_AP_LED_PORT 0u
#define ZL_AP_LED_BIT 4u

static bool s_stack_inited;
static bool s_ap_started;
static uint8_t s_ap_led_on;
static esp_netif_t *s_sta_netif;
static esp_netif_t *s_ap_netif;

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

/// 把注入值或实参解析成一对非 NUL 结尾的字节串（长度单独给）。
/// 优先级：构建期注入 > 实参。两者都空 ⇒ 返回 false。
static bool resolve_cred(const uint8_t *ssid, uint32_t ssid_len, const uint8_t *pass,
                         uint32_t pass_len, const uint8_t **out_ssid, uint32_t *out_ssid_len,
                         const uint8_t **out_pass, uint32_t *out_pass_len)
{
    if (s_injected_ssid[0] != 0) {
        *out_ssid = (const uint8_t *)s_injected_ssid;
        *out_ssid_len = (uint32_t)strlen(s_injected_ssid);
        *out_pass = (const uint8_t *)s_injected_pass;
        *out_pass_len = (uint32_t)strlen(s_injected_pass);
        return true;
    }
    if (ssid == NULL || ssid_len == 0 || ssid[0] == 0) {
        return false;
    }
    *out_ssid = ssid;
    *out_ssid_len = ssid_len;
    *out_pass = pass;
    *out_pass_len = pass == NULL ? 0u : pass_len;
    return true;
}

/// 幂等初始化：重复调用只做一次（ZL 的 `periph` 可以在多处被用到）。
static bool wifi_stack_init_once(void)
{
    if (s_stack_inited) {
        return true;
    }
    esp_err_t e = nvs_flash_init();
    if (e != ESP_OK) {
        // NVS 起不来不影响热点起来（PHY 校准数据存不进去 ⇒ 每次上电做全量校准），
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
    wifi_init_config_t cfg = WIFI_INIT_CONFIG_DEFAULT();
    e = esp_wifi_init(&cfg);
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_init 失败: 0x%x\r\n", (unsigned)e);
        return false;
    }
    s_stack_inited = true;
    return true;
}

/// 把 IPv4 地址按**字节**打包成 `(a<<24)|(b<<16)|(c<<8)|d`。
/// 为什么不直接读 `ip.addr`：lwIP 的 `ip4_addr_t.addr` 是**网络字节序**，小端机上直接
/// 当 u32 读到的是 `d<<24|…`（与 `spec/stdlib.md` §2.6 的打包相反）。按字节读与端序无关。
static uint32_t pack_ip(const esp_ip4_addr_t *ip)
{
    const uint8_t *b = (const uint8_t *)&ip->addr;
    return ((uint32_t)b[0] << 24) | ((uint32_t)b[1] << 16) | ((uint32_t)b[2] << 8) | (uint32_t)b[3];
}

// ─────────────────────────────────────────────────────────────────────────────
// AP：热点 + 一条**阻塞式** HTTP 应答
// ─────────────────────────────────────────────────────────────────────────────

/// `Wifi.ap_start(ssid, pass) -> u32`：幂等启动热点（见 `drivers.h` 的契约）。
uint32_t zl_wifi_ap_start(const uint8_t *ssid, uint32_t ssid_len, const uint8_t *pass,
                          uint32_t pass_len)
{
    // 启停进度逐点打出来：真板上"卡在哪一步"必须能一眼看到（不是只留一个 0/非 0）。
    ZL_TRACE("[wifi] ap_start: enter\r\n");
    if (s_ap_started) {
        printf("[wifi] ap_start：热点已经在跑（幂等，返回 ZL_WIFI_OK）\r\n");
        return ZL_WIFI_OK;
    }
    const uint8_t *use_ssid;
    const uint8_t *use_pass;
    uint32_t use_ssid_len;
    uint32_t use_pass_len;
    if (!resolve_cred(ssid, ssid_len, pass, pass_len, &use_ssid, &use_ssid_len, &use_pass,
                      &use_pass_len)) {
        printf("[wifi] ap_start：未注入凭据 —— 本次构建没有 `ZL_WIFI_SSID` / `ZL_WIFI_PASS`"
               "（环境变量），实参也是空；返回 ZL_WIFI_ERR_NO_CRED\r\n");
        printf("[wifi]          凭据不进仓库，见 examples/wifi-ap-c6/README.md 的「凭据」一节\r\n");
        return ZL_WIFI_ERR_NO_CRED;
    }
    if (use_ssid_len > ZL_WIFI_SSID_MAX) {
        printf("[wifi] ap_start：SSID 长 %u 字节 > %u（802.11 上限；返回 ZL_WIFI_ERR_ARG）\r\n",
               (unsigned)use_ssid_len, (unsigned)ZL_WIFI_SSID_MAX);
        return ZL_WIFI_ERR_ARG;
    }
    if (use_pass_len > ZL_WIFI_PASS_MAX) {
        printf("[wifi] ap_start：密码长 %u 字节 > %u（返回 ZL_WIFI_ERR_ARG）\r\n",
               (unsigned)use_pass_len, (unsigned)ZL_WIFI_PASS_MAX);
        return ZL_WIFI_ERR_ARG;
    }
    // 开放热点是**明确选择**（密码为空），但 WPA2 的 8 字节下限要说清楚：
    // 1..7 字节的密码在 802.11 里非法，esp_wifi 会拒绝 —— 与其让它报一个含糊的 0x…
    // 不如在这里点名（不是"截断或补零"，那是改用户的密码）。
    if (use_pass_len != 0u && use_pass_len < 8u) {
        printf("[wifi] ap_start：密码长 %u 字节 —— WPA2 要求 8..63 或空（开放热点）；"
               "返回 ZL_WIFI_ERR_ARG\r\n",
               (unsigned)use_pass_len);
        return ZL_WIFI_ERR_ARG;
    }
    ZL_TRACE("[wifi] ap_start: cred ok\r\n");
    if (!wifi_stack_init_once()) {
        return ZL_WIFI_ERR_INIT;
    }
    ZL_TRACE("[wifi] ap_start: stack init ok\r\n");
    if (s_ap_netif == NULL) {
        // 默认 AP 配置：192.168.4.1/24 + 内置 DHCP 服务器（`esp_wifi_default.h:83`）。
        s_ap_netif = esp_netif_create_default_wifi_ap();
        ZL_TRACE("[wifi] ap_start: ap netif created\r\n");
        if (s_ap_netif == NULL) {
            printf("[wifi] esp_netif_create_default_wifi_ap 失败（返回 ZL_WIFI_ERR_AP）\r\n");
            return ZL_WIFI_ERR_AP;
        }
    }
    // 若之前是 STA（`join`），先把射频停掉再换模式：`set_mode` 不允许在 started 状态换。
    esp_err_t e = esp_wifi_set_mode(WIFI_MODE_AP);
    if (e == ESP_ERR_WIFI_MODE) {
        (void)esp_wifi_stop();
        e = esp_wifi_set_mode(WIFI_MODE_AP);
    }
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_set_mode(AP) 失败: 0x%x（返回 ZL_WIFI_ERR_AP）\r\n", (unsigned)e);
        return ZL_WIFI_ERR_AP;
    }
    ZL_TRACE("[wifi] ap_start: set_mode ok\r\n");
    wifi_config_t cfg;
    memset(&cfg, 0, sizeof cfg);
    for (uint32_t i = 0; i < use_ssid_len; i++) {
        cfg.ap.ssid[i] = use_ssid[i];
    }
    cfg.ap.ssid_len = (uint8_t)use_ssid_len;
    for (uint32_t i = 0; i < use_pass_len; i++) {
        cfg.ap.password[i] = use_pass[i];
    }
    // 密码为空 ⇒ 开放热点；有密码 ⇒ WPA2-PSK（`WIFI_AUTH_OPEN` = 0，`esp_wifi_types.h:61`）。
    cfg.ap.authmode = use_pass_len == 0u ? WIFI_AUTH_OPEN : WIFI_AUTH_WPA2_PSK;
    cfg.ap.max_connection = 4;
    cfg.ap.channel = 1;
    e = esp_wifi_set_config(WIFI_IF_AP, &cfg);
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_set_config(AP) 失败: 0x%x（返回 ZL_WIFI_ERR_AP）\r\n", (unsigned)e);
        return ZL_WIFI_ERR_AP;
    }
    ZL_TRACE("[wifi] ap_start: set_config ok\r\n");
    e = esp_wifi_start();
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_start 失败: 0x%x（返回 ZL_WIFI_ERR_AP）\r\n", (unsigned)e);
        return ZL_WIFI_ERR_AP;
    }
    ZL_TRACE("[wifi] ap_start: radio started\r\n");
    // 页面上的按钮要的引脚：AP 起来之后 GPIO4 就是输出（低 = 灭）。
    zl_gpio_init_pin(ZL_AP_LED_PORT, ZL_AP_LED_BIT);
    zl_gpio_write_pin(ZL_AP_LED_PORT, ZL_AP_LED_BIT, 0u);
    s_ap_led_on = 0u;
    // 等 AP netif 报出自己的地址（通常第一轮就有；这里只是不让"起了但没地址"静默通过）。
    uint32_t ip = 0;
    for (int i = 0; i < ZL_WIFI_AP_POLLS; i++) {
        ip = zl_wifi_ap_ip();
        if (ip != 0u) {
            break;
        }
        vTaskDelay(pdMS_TO_TICKS(100));
    }
    if (ip == 0u) {
        printf("[wifi] AP 起来了但 3 s 内没拿到 192.168.4.1（返回 ZL_WIFI_ERR_AP）\r\n");
        return ZL_WIFI_ERR_AP;
    }
    s_ap_started = true;
    // 串口上这一行是**给用户看的**：手机要连的名字 + 浏览器要开的地址。
    // SSID 先做成 NUL 结尾的本地副本再用 `%s`：本仓库的 `vsnprintf` **不支持精度**
    // （`%.*s`），精度字符会被它当成普通字符、把后面一个整数当指针用 —— 真板实测会
    // Load access fault（MTVAL=0x5）。与其去改 libc（影响所有目标），这里用最普通的 `%s`。
    char ssid_str[33];
    for (uint32_t i = 0; i < use_ssid_len && i < 32u; i++) {
        ssid_str[i] = (char)use_ssid[i];
    }
    ssid_str[use_ssid_len < 32u ? use_ssid_len : 32u] = 0;
    printf("[wifi] AP started, IP=192.168.4.1\r\n");
    printf("[wifi]   SSID=%s auth=%s\r\n", ssid_str,
           use_pass_len == 0u ? "OPEN" : "WPA2-PSK");
    printf("[wifi]   浏览器打开 http://192.168.4.1/ 就能看到页面\r\n");
    return ZL_WIFI_OK;
}

/// `Wifi.ap_stop() -> u32`。
uint32_t zl_wifi_ap_stop(void)
{
    if (!s_ap_started) {
        printf("[wifi] ap_stop：热点还没起来过（返回 ZL_WIFI_ERR_NOT_INIT）\r\n");
        return ZL_WIFI_ERR_NOT_INIT;
    }
    esp_err_t e = esp_wifi_stop();
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_stop 失败: 0x%x（返回 ZL_WIFI_ERR_AP）\r\n", (unsigned)e);
        return ZL_WIFI_ERR_AP;
    }
    s_ap_started = false;
    printf("[wifi] AP 已停（返回 ZL_WIFI_OK）\r\n");
    return ZL_WIFI_OK;
}

/// `Wifi.ap_ip() -> u32`：热点自己的 IPv4（192.168.4.1 = 0xC0A80401）；没起来 ⇒ 0。
uint32_t zl_wifi_ap_ip(void)
{
    if (!s_stack_inited || s_ap_netif == NULL) {
        return 0;
    }
    esp_netif_ip_info_t ip;
    memset(&ip, 0, sizeof ip);
    if (esp_netif_get_ip_info(s_ap_netif, &ip) != ESP_OK) {
        return 0;
    }
    return pack_ip(&ip.ip);
}

/// 发完整个缓冲（lwIP 的 `send` 可能短写 ⇒ 循环到写完）。返回 0 = 成功。
static int http_send_all(int fd, const char *p, int n)
{
    while (n > 0) {
        int w = (int)send(fd, p, (size_t)n, 0);
        if (w <= 0) {
            return -1;
        }
        p += w;
        n -= w;
    }
    return 0;
}

/// 发响应头（`Content-Length` 是**替换后**的正文长度）。
static int http_send_head(int fd, const char *status, const char *ctype, uint32_t body_len)
{
    char head[192];
    int n = 0;
    // 手写拼接而不是 snprintf：这里只有三四个字段，且要保证不依赖格式化实现。
    const char *parts[] = {"HTTP/1.1 ", status, "\r\nContent-Type: ", ctype,
                           "\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: "};
    for (unsigned i = 0; i < sizeof parts / sizeof parts[0]; i++) {
        for (const char *q = parts[i]; *q != 0; q++) {
            if (n < (int)sizeof head) {
                head[n++] = *q;
            }
        }
    }
    char digits[11];
    int d = 0;
    uint32_t v = body_len;
    do {
        digits[d++] = (char)('0' + (v % 10u));
        v /= 10u;
    } while (v != 0u);
    while (d > 0) {
        if (n < (int)sizeof head) {
            head[n++] = digits[--d];
        }
    }
    const char *tail = "\r\n\r\n";
    for (const char *q = tail; *q != 0; q++) {
        if (n < (int)sizeof head) {
            head[n++] = *q;
        }
    }
    return http_send_all(fd, head, n);
}

/// 十进制位数（`0` 是 1 位）。
static uint32_t dec_digits(uint32_t v)
{
    uint32_t n = 1;
    while (v >= 10u) {
        v /= 10u;
        n++;
    }
    return n;
}

/// 发正文：把页面里**第一个** `%count%` 替换成 `count` 的十进制，其余逐字节照发。
static int http_send_page(int fd, const uint8_t *page, uint32_t page_len, uint32_t count)
{
    uint32_t at = page_len;
    for (uint32_t i = 0; i + ZL_HTTP_COUNT_MARK_LEN <= page_len; i++) {
        if (memcmp(page + i, ZL_HTTP_COUNT_MARK, ZL_HTTP_COUNT_MARK_LEN) == 0) {
            at = i;
            break;
        }
    }
    if (at == page_len) {
        return http_send_all(fd, (const char *)page, (int)page_len);
    }
    if (http_send_all(fd, (const char *)page, (int)at) != 0) {
        return -1;
    }
    char digits[11];
    int d = 0;
    uint32_t v = count;
    do {
        digits[d++] = (char)('0' + (v % 10u));
        v /= 10u;
    } while (v != 0u);
    while (d > 0) {
        if (http_send_all(fd, &digits[--d], 1) != 0) {
            return -1;
        }
    }
    return http_send_all(fd, (const char *)(page + at + ZL_HTTP_COUNT_MARK_LEN),
                         (int)(page_len - at - ZL_HTTP_COUNT_MARK_LEN));
}

/// 从请求行里取路径（`GET /led?x=1 HTTP/1.1` → `/led`；去掉查询串）。
/// 返回 1 = 取到了，0 = 这一行不是合法的请求行。
static int http_parse_path(const char *req, char *out, uint32_t cap)
{
    const char *line = req;
    const char *sp1 = NULL;
    const char *sp2 = NULL;
    for (const char *q = line; *q != 0; q++) {
        if (*q == '\r' || *q == '\n') {
            break;
        }
        if (*q == ' ' && sp1 == NULL) {
            sp1 = q;
        } else if (*q == ' ' && sp1 != NULL) {
            sp2 = q;
            break;
        }
    }
    if (sp1 == NULL || sp2 == NULL) {
        return 0;
    }
    // 只支持 GET（这一页只用 GET；其它方法回 405 由调用方决定，不在这里假装支持）。
    if ((uint32_t)(sp1 - line) != 3u || memcmp(line, "GET", 3) != 0) {
        return 0;
    }
    const char *p = sp1 + 1;
    uint32_t n = 0;
    while (p < sp2 && *p != '?' && n + 1u < cap) {
        out[n++] = *p++;
    }
    out[n] = 0;
    return n > 0u;
}

/// `Wifi.http_serve(page, count) -> u32`：**阻塞**接一个客户端、回一页、返回（见 `drivers.h`）。
uint32_t zl_wifi_http_serve(const uint8_t *page, uint32_t page_len, uint32_t count)
{
    if (!s_ap_started) {
        printf("[wifi] http_serve：热点还没起来（先 ap_start；返回 ZL_WIFI_ERR_NOT_INIT）\r\n");
        return ZL_WIFI_ERR_NOT_INIT;
    }
    if (page == NULL || page_len == 0u) {
        printf("[wifi] http_serve：页面是空的（返回 ZL_WIFI_ERR_ARG）\r\n");
        return ZL_WIFI_ERR_ARG;
    }
    // 每次请求新建一个监听 socket：简单、可重复、出错不影响下一次（WiFi 栈是常驻的）。
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) {
        printf("[wifi] http_serve：socket 失败（返回 ZL_WIFI_ERR_HTTP）\r\n");
        return ZL_WIFI_ERR_HTTP;
    }
    int one = 1;
    (void)setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &one, sizeof one);
    // 收超时 5 s：客户端连上却不发请求时，不能把整个程序永远卡在这里。
    struct timeval tv;
    tv.tv_sec = 5;
    tv.tv_usec = 0;
    (void)setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof tv);
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof addr);
    addr.sin_family = AF_INET;
    addr.sin_port = htons(80);
    addr.sin_addr.s_addr = htonl(INADDR_ANY);
    // 用 lwIP 的 `closesocket()`（IDF 的 `lwip/include/lwip/sockets.h` 里是 inline 包装，
    // 映射到 `lwip_close`）；**不用** `close()` —— 那个名字要 `LWIP_POSIX_SOCKETS_IO_NAMES`
    // 打开才由 lwIP 提供，本构建没有它 ⇒ 链接期缺符号。
    if (bind(fd, (struct sockaddr *)&addr, sizeof addr) != 0) {
        printf("[wifi] http_serve：bind(:80) 失败（返回 ZL_WIFI_ERR_HTTP）\r\n");
        closesocket(fd);
        return ZL_WIFI_ERR_HTTP;
    }
    if (listen(fd, 1) != 0) {
        printf("[wifi] http_serve：listen 失败（返回 ZL_WIFI_ERR_HTTP）\r\n");
        closesocket(fd);
        return ZL_WIFI_ERR_HTTP;
    }
    printf("[wifi] http_serve：等一个 HTTP 请求（阻塞在 accept；count=%u）…\r\n", (unsigned)count);
    struct sockaddr_in peer;
    socklen_t peer_len = sizeof peer;
    int cfd = accept(fd, (struct sockaddr *)&peer, &peer_len);
    if (cfd < 0) {
        printf("[wifi] http_serve：accept 失败/超时（返回 ZL_WIFI_ERR_HTTP）\r\n");
        closesocket(fd);
        return ZL_WIFI_ERR_HTTP;
    }
    (void)setsockopt(cfd, SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof tv);
    char req[ZL_HTTP_REQ_MAX];
    int n = 0;
    while (n < (int)sizeof req - 1) {
        int r = (int)recv(cfd, req + n, (size_t)((int)sizeof req - 1 - n), 0);
        if (r <= 0) {
            break;
        }
        n += r;
        req[n] = 0;
        // 头读完（一个空行）就够判断路径了；不读 body（GET 没有 body）。
        if (strstr(req, "\r\n\r\n") != NULL) {
            break;
        }
    }
    if (n <= 0) {
        printf("[wifi] http_serve：客户端在发请求前就断开了（返回 ZL_WIFI_ERR_PEER）\r\n");
        closesocket(cfd);
        closesocket(fd);
        return ZL_WIFI_ERR_PEER;
    }
    req[n] = 0;
    char path[64];
    uint32_t rc = ZL_WIFI_OK;
    if (!http_parse_path(req, path, sizeof path)) {
        // 不是 GET（或请求行不成形）：回 405，但**不**当成服务成功。
        (void)http_send_head(cfd, "405 Method Not Allowed", "text/plain; charset=utf-8",
                             sizeof("only GET") - 1u);
        (void)http_send_all(cfd, "only GET", (int)(sizeof("only GET") - 1u));
        printf("[wifi] http_serve：请求行不是 GET —— 回 405（返回 ZL_WIFI_ERR_ARG）\r\n");
        rc = ZL_WIFI_ERR_ARG;
        goto done;
    }
    printf("[wifi] HTTP GET %s\r\n", path);
    if (strcmp(path, ZL_HTTP_FAVICON_PATH) == 0) {
        (void)http_send_head(cfd, "204 No Content", "text/plain", 0u);
        printf("[wifi]   回 204（浏览器要的 favicon）\r\n");
        goto done;
    }
    if (strcmp(path, ZL_HTTP_LED_PATH) == 0) {
        // 页面上的按钮：先真的切 GPIO4，再把页面发回去（页面里会显示新的状态）。
        s_ap_led_on = s_ap_led_on == 0u ? 1u : 0u;
        zl_gpio_write_pin(ZL_AP_LED_PORT, ZL_AP_LED_BIT, s_ap_led_on);
        printf("[wifi]   GPIO4 -> %s\r\n", s_ap_led_on != 0u ? "on" : "off");
    } else if (strcmp(path, "/") != 0) {
        const char *nf = "404 not found\r\n";
        (void)http_send_head(cfd, "404 Not Found", "text/plain; charset=utf-8",
                             (uint32_t)strlen(nf));
        (void)http_send_all(cfd, nf, (int)strlen(nf));
        printf("[wifi]   回 404\r\n");
        rc = ZL_WIFI_ERR_ARG;
        goto done;
    }
    // 正文长度 = 页面长度 − 标记长度 + 计数的十进制位数（没有标记就原样）。
    uint32_t body_len = page_len;
    for (uint32_t i = 0; i + ZL_HTTP_COUNT_MARK_LEN <= page_len; i++) {
        if (memcmp(page + i, ZL_HTTP_COUNT_MARK, ZL_HTTP_COUNT_MARK_LEN) == 0) {
            body_len = page_len - ZL_HTTP_COUNT_MARK_LEN + dec_digits(count);
            break;
        }
    }
    if (http_send_head(cfd, "200 OK", "text/html; charset=utf-8", body_len) != 0 ||
        http_send_page(cfd, page, page_len, count) != 0) {
        printf("[wifi]   发响应失败（返回 ZL_WIFI_ERR_HTTP）\r\n");
        rc = ZL_WIFI_ERR_HTTP;
        goto done;
    }
    printf("[wifi]   回 200（%u 字节正文；GPIO4=%s）\r\n", (unsigned)body_len,
           s_ap_led_on != 0u ? "on" : "off");

done:
    closesocket(cfd);
    closesocket(fd);
    return rc;
}

// ─────────────────────────────────────────────────────────────────────────────
// STA：scan / join / ip / rssi / disconnect（与 C3 的五个入口同一套 esp_wifi 调用）
// ─────────────────────────────────────────────────────────────────────────────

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

/// 参数校验：**先校验、后初始化**（一次坏调用不该把射频点起来）。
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

/// STA 模式的幂等准备：建 STA netif（只在第一次）、把模式设成 STA。
static bool sta_prepare(void)
{
    if (!wifi_stack_init_once()) {
        return false;
    }
    if (s_sta_netif == NULL) {
        s_sta_netif = esp_netif_create_default_wifi_sta();
        if (s_sta_netif == NULL) {
            printf("[wifi] esp_netif_create_default_wifi_sta 失败\r\n");
            return false;
        }
    }
    if (s_ap_started) {
        // 热点正在跑：切 STA 之前先停射频（`set_mode` 不允许 started 状态下换模式）。
        (void)esp_wifi_stop();
        s_ap_started = false;
    }
    esp_err_t e = esp_wifi_set_mode(WIFI_MODE_STA);
    if (e == ESP_ERR_WIFI_MODE) {
        (void)esp_wifi_stop();
        e = esp_wifi_set_mode(WIFI_MODE_STA);
    }
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_set_mode(STA) 失败: 0x%x\r\n", (unsigned)e);
        return false;
    }
    // 扫描/关联都要求射频已启动；已经 started 时 esp_wifi_start 返回 ESP_OK。
    e = esp_wifi_start();
    if (e != ESP_OK) {
        printf("[wifi] esp_wifi_start 失败: 0x%x\r\n", (unsigned)e);
        return false;
    }
    return true;
}

/// `Wifi.scan(...)`：阻塞扫描一次，把每个 AP 的 SSID/RSSI **写进调用方的缓冲**。
uint32_t zl_wifi_scan(uint8_t *out_ssids, uint32_t out_ssids_cap, int16_t *out_rssis,
                      uint32_t out_rssis_cap, uint32_t *out_n, uint32_t out_n_cap, uint32_t limit)
{
    uint32_t arg = scan_check_args(out_ssids_cap, out_rssis_cap, out_n_cap, limit);
    if (arg != ZL_WIFI_OK) {
        return arg;
    }
    if (!sta_prepare()) {
        return ZL_WIFI_ERR_INIT;
    }
    wifi_scan_config_t sc;
    memset(&sc, 0, sizeof sc);  // 全信道、全 SSID、主动扫描（缺省值，见 esp_wifi.h）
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
        want = (uint16_t)limit;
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
        char ssid[33];
        int n = 0;
        while (n < 32 && recs[i].ssid[n]) {
            ssid[n] = (char)recs[i].ssid[n];
            n++;
        }
        ssid[n] = 0;
        printf("  [%u] ssid=\"%s\" rssi=%d ch=%u\r\n", (unsigned)i, ssid, (int)recs[i].rssi,
               (unsigned)recs[i].primary);
        put_ssid(out_ssids, i, recs[i].ssid);
        out_rssis[i] = (int16_t)recs[i].rssi;
    }
    if (num > got) {
        printf("  …还有 %u 个未列出（上限 %u）\r\n", (unsigned)(num - got), (unsigned)ZL_WIFI_MAX_AP);
    }
    out_n[0] = (uint32_t)got;
    return ZL_WIFI_OK;
}

/// `Wifi.join(ssid, pass) -> u32`：加入 AP 并等 DHCP 地址。
uint32_t zl_wifi_join(const uint8_t *ssid, uint32_t ssid_len, const uint8_t *pass,
                      uint32_t pass_len)
{
    const uint8_t *use_ssid;
    const uint8_t *use_pass;
    uint32_t use_ssid_len;
    uint32_t use_pass_len;
    if (!resolve_cred(ssid, ssid_len, pass, pass_len, &use_ssid, &use_ssid_len, &use_pass,
                      &use_pass_len)) {
        printf("[wifi] join：未注入凭据 —— 本次构建没有 `ZL_WIFI_SSID` / `ZL_WIFI_PASS`"
               "（环境变量），实参也是空；返回 ZL_WIFI_ERR_NO_CRED\r\n");
        printf("[wifi]       凭据不进仓库，见 examples/wifi-scan/README.md 的「凭据」一节\r\n");
        return ZL_WIFI_ERR_NO_CRED;
    }
    if (use_ssid_len > ZL_WIFI_SSID_MAX) {
        printf("[wifi] join：SSID 长 %u 字节 > %u（返回 ZL_WIFI_ERR_ARG）\r\n",
               (unsigned)use_ssid_len, (unsigned)ZL_WIFI_SSID_MAX);
        return ZL_WIFI_ERR_ARG;
    }
    if (use_pass_len > ZL_WIFI_PASS_MAX) {
        printf("[wifi] join：密码长 %u 字节 > %u（返回 ZL_WIFI_ERR_ARG）\r\n",
               (unsigned)use_pass_len, (unsigned)ZL_WIFI_PASS_MAX);
        return ZL_WIFI_ERR_ARG;
    }
    if (!sta_prepare()) {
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
    char ssid_str[33];
    for (uint32_t i = 0; i < use_ssid_len && i < 32u; i++) {
        ssid_str[i] = (char)use_ssid[i];
    }
    ssid_str[use_ssid_len < 32u ? use_ssid_len : 32u] = 0;
    printf("[wifi] 正在连接 %s（最多等 20 s）…\r\n", ssid_str);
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

/// `Wifi.ip() -> u32`：STA 的 IPv4，四字节打包；未拿到 ⇒ 0。
uint32_t zl_wifi_ip(void)
{
    if (!s_stack_inited || s_sta_netif == NULL) {
        return 0;
    }
    esp_netif_ip_info_t ip;
    memset(&ip, 0, sizeof ip);
    if (esp_netif_get_ip_info(s_sta_netif, &ip) != ESP_OK) {
        return 0;
    }
    return pack_ip(&ip.ip);
}

/// `Wifi.rssi() -> i32`：已连接 AP 的 RSSI（dBm）；未连接返回 0。
int32_t zl_wifi_rssi(void)
{
    wifi_ap_record_t ap;
    memset(&ap, 0, sizeof ap);
    if (esp_wifi_sta_get_ap_info(&ap) != ESP_OK) {
        return 0;
    }
    return (int32_t)ap.rssi;
}

/// `Wifi.disconnect() -> u32`。
uint32_t zl_wifi_disconnect(void)
{
    if (!s_stack_inited) {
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

#endif /* CONFIG_IDF_TARGET_ESP32C6（只有 IDF 构建才编这份 HAL） */
