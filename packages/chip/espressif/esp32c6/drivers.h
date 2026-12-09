/* esp32c6 驱动行为（**手写**；芯片事实见 registers.h）
 *
 * 分工（与 st/stm32f103c8t6、espressif/esp32c3 一致）：
 *   registers.h —— 芯片级事实（ROM 函数地址 / 位号 / 看门狗寄存器 / 引脚反解）
 *   drivers.h   —— 运行时挂钩与驱动原型（手写）
 *   registers.c —— 实现（手写：节拍挂钩、临界区、trap 分发、数字 GPIO、UART0 控制台）
 *
 * ## 这颗芯片的实现路线：**走 ROM，不碰外设寄存器**
 *
 * 为什么：C6 的 GPIO/IO_MUX/UART 寄存器都是 `DR_REG_xxx_BASE + 偏移`，而基址在
 * `soc/soc.h`、`soc/io_mux_reg.h`、`soc/uart_reg.h` —— **本机一份都没有**（没有 C6 的 SVD、
 * IDF 的 sparse checkout 里也没有这些头）。所以本包**一个外设基址都不写**，而是调用芯片
 * ROM 里现成的函数（地址来自 esp-idf 官方 `esp_rom/esp32c6/ld/esp32c6.rom.ld`，
 * 逐条文件:行见 `registers.h`）。代价与边界都写清楚：
 *
 *   · `gpio_pad_select_gpio`（rom.ld:272）+ `gpio_matrix_out(pin, 128, …)`（rom.ld:263）
 *     ⇒ 引脚选成 GPIO 功能、输出旁路指回 `GPIO_OUT`（128 = C6 `FUNC0_OUT_SEL` 的复位值，
 *     见 `soc/gpio_reg.h:4993`）；
 *   · `gpio_output_set(set, clr, en, dis)`（rom.ld:266）⇒ 置位/清位 + 使能输出；
 *   · `gpio_input_get()`（rom.ld:261）+ `gpio_pad_input_enable`（rom.ld:269）⇒ 输入；
 *   · `uart_tx_one_char2(c)`（rom.ld:38；官方 api.ld:27 把它别名成
 *     `esp_rom_uart_tx_one_char`）⇒ 控制台**沿用二级引导已经配好的 UART0**
 *     （本机实测：115200 8N1，出厂 IDF v5.2 引导日志与我们自己的输出都在这条线上）。
 *
 * ## 已实现 / 未实现（都点名，不静默）
 *
 * 已实现：数字 GPIO（输出/输入/上下拉）、UART0 发送与接收、`zl_delay_us`（ROM 的
 *   `ets_delay_us`）、临界区（`mstatus.MIE`）、trap 分发、RTC 看门狗关闭、
 *   **WiFi AP + 一条阻塞式 HTTP 应答 + STA 五个入口**（只在 IDF 构建里：走芯片包
 *   `wifi.c` 与 `vendor/idf/` 的 esp-idf WiFi 栈）、
 *   **BLE 广播**（`bt.c` + 三份 BT 归档：Bluedroid 主机栈 / BLE 控制器 / BT 基带）、
 *   **IEEE 802.15.4 发送**（`ieee802154.c` + `libieee802154.a`；这是 Zigbee/Thread 的
 *   无线电底座，**不是**协议栈）、
 *   **Zigbee 协调器（接线完成，真板未通过）**：`zigbee.c` + 三份 ZBOSS 归档；真板上
 *   协议栈起来之前就撞到 `zb_osif_nvram_init` 的 NVRAM 分区断言（串口原文与排查见
 *   `examples/zigbee-c6/README.md` §4）—— **不要**把它算成"已实现"。
 *   **Thread（OpenThread）**：`thread.c` + `lib/libopenthread.a`（协议栈 + ESP port 层）
 *   ⇒ 单节点自成一网（判据：真板串口打出 `role=leader`）。这一族的 5 个依赖头
 *   （`driver/gpio.h` / `spi_master.h` / `spi_slave.h` / `usb_serial_jtag.h` /
 *   `hal/gpio_types.h`）与它们**自己的**依赖头（`esp_rom_gpio.h` / `driver/spi_common.h` /
 *   `driver/gpio_etm.h` / `hal/spi_types.h` / `esp_ipc.h` / `intr_types.h`）来自
 *   esp-idf **v5.1.4 tag**（与归档的 ref 差 674 提交）—— **ABI 已逐条核过**：
 *   归档里 `esp_openthread_platform_init` 对配置结构体做 `memcpy(…, 0xd0)`、并按
 *   偏移 `0x0`（radio_mode）/ `0x70`（host_connection_mode）/ `0xc8`
 *   （storage_partition_name）取值，与本包头文件算出来的 `sizeof`=208 与这三个偏移
 *   **逐个相等**（取证方法见 `vendor/idf/SOURCE.md` §2.3 ④）。
 * 未实现（**故意不声明符号**，用了就在链接期点名）：
 *   · **节拍中断（裸机构建）**（`zl_chip_tick_init` 里**不**开任何定时器）⇒ 语言层的
 *     `every` / `after` 在**裸机** C6 上**没有时基**：`zl_tick_ms` 不会自己走。原因见下。
 *     **例外：IDF 构建**（程序声明了 `Wifi`）用 IDF 的 `esp_timer` 周期定时器驱动节拍
 *     （`registers.c` 的 `CONFIG_IDF_TARGET_ESP32C6` 分支）—— 那时节拍是真的。
 *   · PWM（LEDC）、I2C、SPI、ADC：都要外设基址与字段位号，本机没有 C6 的寄存器头 ⇒ 不做。
 *   · `zl_chip_reset` / `zl_chip_irq_route_enable`：需要复位源与中断矩阵的寄存器事实，
 *     同样没有 ⇒ 不声明（`interrupt`/复位类程序在链接期就停）。
 *
 * **节拍为什么没有**（这是本轮最重要的一条边界）：C6 上唯一能给 1 kHz 周期中断的外设是
 * SYSTIMER（IDF 的 `esp_timer` 用它）与 TIMG，两者的基址/中断矩阵映射都在本机缺的
 * `soc/systimer_reg.h`、`soc/interrupt_matrix_reg.h` 里。C3 的 `registers.c` 靠 SVD 拿到了
 * 那些号；C6 拿不到 ⇒ **不猜、不照抄 C3 的偏移**（C3 的 SYSTIMER 在 `0x60023000`，
 * 而 C6 的外设基址分布与 C3 不同：例如 C6 的 LP_WDT 在 `0x600B1C00` 而 C3 在 `0x60008000`）。
 * 所以 C6 v1 的示例用**阻塞延时**（`busy_wait_us`）而不是 `every` —— 见 `examples/blink-c6`。
 */
#ifndef ZL_ESP32C6_DRIVERS_H
#define ZL_ESP32C6_DRIVERS_H

#include "registers.h"
#include "zl_rt.h" /* 芯片层是运行时支撑代码：用 zl_panic 做不静默失败 */

/* ── 运行时挂钩的**接管声明**（spec/packages.md §4.3）──
 * RISC-V 没有 Arm 的 SysTick/NVIC：临界区走 `mstatus.MIE`。节拍**接管但它没有源**
 * （见上面的说明）：`zl_chip_tick_init` 只关看门狗、不启动定时器，`zl_chip_tick_ms`
 * 返回运行时的 `zl_tick_ms`（在没有 ISR 的情况下它一直是 0）。 */
#define ZL_CHIP_OWNS_TICK 1
#define ZL_CHIP_OWNS_IRQ 1

/* RISC-V trap 入口（启动文件 `startup_riscv.c` 的通用入口）会把 mcause/mepc 交给它。
 * 芯片包提供、启动文件只声明 —— 缺了就是链接期缺符号。 */
void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc);

/* ── 数字 GPIO（真机档：cgen 在引脚描述符上调用这些）──
 *
 * `port` 是编译器的端口号（字母序：A=0）；C6 只有一个 GPIO 外设，`chip.toml` 把
 * GPIO0..30 全记在端口 A、`bit` = GPIO 号。 */
void zl_gpio_init_pin(uint8_t port, uint8_t bit);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
/* 输入引脚：`pull` 取 `ZL_PULL_NONE/UP/DOWN`（zl_rt.h）；读的是 `gpio_input_get()` */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);

/* ── UART0（控制台）：沿用二级引导配好的 UART0，发送走 ROM 的 `uart_tx_one_char2` ──
 *
 * `port`/`bit` 只用来做"这颗芯片上有没有这个脚"的校验；**不重配引脚**（引脚已经在
 * UART0 功能上，由出厂引导器设好 —— 本机实测有字）。
 *
 * 波特率：**只支持 115200**（引导器留下的档）。`zl_uart_set_baud_pin` 对其它值
 * **不写分频器**（`uart_div_modify` 的 `DivLatchValue = (clock<<4)/baud` 需要 UART0 的
 * 时钟源事实，本机只有 `ESP_ROM_UART_CLK_IS_XTAL` 一条间接证据，未经硅上核对）——
 * 传别的波特率，输出仍是 115200，这一点写在 SOURCE 的「未取到」里。 */
void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud);
void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte);
/* 无数据返回 -1（ROM 的 `uart_rx_one_char` 的返回语义见 `rom/uart.h`） */
int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit);
/* ROM 控制台不暴露错误位 ⇒ 恒 0（不用它做流控判断） */
int zl_uart_error_bits_pin(uint8_t port, uint8_t bit);
void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud);

/* ── 微秒延时（语言层 `busy_wait_us` 的下层；`zl_chip_us_now` **不声明**）──
 *
 * `busy_wait_us` 只看这一条声明是否存在（`zl build` 的 `chip_delay_us` 判据），所以
 * 声明了就需要真的实现：这里落到 ROM 的 `ets_delay_us`（rom.ld:31）。
 * **没有** `zl_chip_us_now`：C6 的微秒时基同样要 SYSTIMER 的基址（本机缺）⇒
 * 语言层的 `us_now()` / `us_since()` 在 C6 上会在**构建期**点名（cgen 的 `#error`），
 * 不会静默返回 0。 */
void zl_delay_us(uint32_t us);

/* ── 控制台**镜像写**钩子（`vendor/idf/src/zl_esp_libc.c` 的 `printf` 走它）──
 *
 * 与上面 UART0 那组是**同一个通道**（ROM 的 `uart_tx_one_char2` → UART0 → 板上的 CH343），
 * 只是入口形状不同：`zl_esp_libc.c` 是跨芯片复用的 libc 子集，不 include 任何芯片头，
 * 只声明这一条 `extern`。**没有它 = 链接期缺符号**（点名，不静默）。
 * 裸机构建里没有人调它 ⇒ 零开销（不进镜像）。 */
void zl_console_write(const char *s, unsigned n);

/* ── 看门狗（IDF 构建的启动链会留下 RTC/LP WDT）──
 *
 * `vendor/idf/src/zl_esp_app.c` 的 `app_main()` 第一件事就是调它：这颗板子上的二级引导
 * （IDF v5.2）开着 RWDT 装应用，跳进我们的代码后没人喂 ⇒ 约 9 s 后复位。
 * 实现 = `zl_c6_disable_rwdt()`（esptool v4.8.1 `targets/esp32c6.py:89-93` 的序列）。 */
void zl_chip_disable_watchdogs(void);

/* ── WiFi（AP 热点 ＋ 一条**阻塞式** HTTP 应答）＋ STA 的五个入口 ──────────────
 *
 * **为什么这颗芯片能声明它们**：芯片包的 `vendor/idf/` 里 vendor 了 esp-idf v5.1.4 的
 * WiFi 栈（esp_wifi / lwIP / FreeRTOS / 闭源射频 blob，见 `vendor/idf/SOURCE`），
 * `zl build` 发现程序声明了 `Wifi` / `Net` 外设时就把那条链接链换上来
 * （`vendor/idf/idf.toml` 的 `trigger = "wifi"`）。真正的调用序列在 `wifi.c`。
 *
 * **单实例**：一颗芯片只有一个 WiFi 硬件（esp_wifi 是全局单例）⇒ 入口**不带句柄**。
 *
 * **错误一律具名状态码**（0 = `ZL_WIFI_OK`，非 0 具名）：语言层返回 `u32`，函数同时把
 * 失败原因打到串口 —— 既不静默，也不编一个"看起来成功"的 0。
 *
 * **凭据不进仓库**：
 *   · STA（`join`）：SSID/密码来自**构建期**注入的宏 `ZL_WIFI_SSID` / `ZL_WIFI_PASS`
 *     （`zl build` 读同名环境变量），注入优先于实参；两者都没有 ⇒ `ZL_WIFI_ERR_NO_CRED`。
 *   · AP（`ap_start`）：同一组注入宏；**注入优先**，没注入才用实参（实参给的是热点名，
 *     不是密码 —— 示例里 SSID 写 `"ZL-C6"`、密码写 `""`＝开放热点）。**绝不内置默认密码**。
 */
#define ZL_WIFI_OK 0u
/* 没有凭据：既没注入（`ZL_WIFI_SSID`/`ZL_WIFI_PASS`），实参也是空（首字节 0） */
#define ZL_WIFI_ERR_NO_CRED 1u
/* 初始化序列失败（nvs_flash_init / esp_netif_init / 事件循环 / esp_wifi_init / start） */
#define ZL_WIFI_ERR_INIT 2u
/* 实参不合法（缓冲太小 / `limit` = 0 / SSID 或密码超长 / page 为空）—— 拒绝而不是截断 */
#define ZL_WIFI_ERR_ARG 3u
/* 扫描失败（esp_wifi_scan_start / get_ap_num / get_ap_records 报错） */
#define ZL_WIFI_ERR_SCAN 4u
/* 关联失败（set_config / connect 报错，或 20 s 内没连上，或 10 s 内没拿到 DHCP 地址） */
#define ZL_WIFI_ERR_JOIN 5u
/* 断开失败（esp_wifi_disconnect 报错） */
#define ZL_WIFI_ERR_DISCONNECT 6u
/* 还没初始化就调了需要已初始化的入口（disconnect / ap_stop） */
#define ZL_WIFI_ERR_NOT_INIT 7u
/* AP 起不来（set_mode(AP) / set_config / start 报错，或 3 s 内没拿到 192.168.4.1） */
#define ZL_WIFI_ERR_AP 8u
/* HTTP 服务端失败（socket / bind / listen / accept / recv / send 报错） */
#define ZL_WIFI_ERR_HTTP 9u
/* 客户端在发出请求前就断开（如实报，不当成"成功服务了一次"） */
#define ZL_WIFI_ERR_PEER 10u

/* `Wifi.scan` 的 `out_ssids` 缓冲**每格多少字节**：32 字节 SSID + 1 个 NUL。
 * 这是**语言层的契约**（与 C3 同一个数；ZL 没有字符串类型 ⇒ 调用方按 `u8[limit * 33]` 开缓冲、
 * 自己按这个步长取第 i 个 SSID）。改这个数就是改契约。 */
#define ZL_WIFI_SSID_STRIDE 33u
/* SSID / 密码的长度上限（802.11 的 SSID 是 32 字节；WPA2 口令 8..63 字节，
 * 而 `wifi_config_t.*.password` 是 `uint8_t[64]`，见 esp_wifi 的类型定义）。 */
#define ZL_WIFI_SSID_MAX 32u
#define ZL_WIFI_PASS_MAX 63u

/* `Wifi.scan(out_ssids, out_rssis, out_n, limit) -> u32`（阻塞扫描；0 = 成功）。 */
uint32_t zl_wifi_scan(uint8_t *out_ssids, uint32_t out_ssids_cap, int16_t *out_rssis,
                      uint32_t out_rssis_cap, uint32_t *out_n, uint32_t out_n_cap, uint32_t limit);
/* `Wifi.join(ssid, pass) -> u32`：凭据优先级 = 构建期注入 > 实参。 */
uint32_t zl_wifi_join(const uint8_t *ssid, uint32_t ssid_len, const uint8_t *pass,
                      uint32_t pass_len);
/* `Wifi.ip() -> u32`：STA 的 IPv4 **四字节打包**（`a.b.c.d` = `(a<<24)|(b<<16)|(c<<8)|d`）；
 * 未拿到地址 ⇒ 0。 */
uint32_t zl_wifi_ip(void);
/* `Wifi.rssi() -> i32`：已连接 AP 的 RSSI（dBm，负值）；未连接 ⇒ 0（不编一个数）。 */
int32_t zl_wifi_rssi(void);
/* `Wifi.disconnect() -> u32`：断开当前关联（0 = 已断开；本就没连着也算 0）。 */
uint32_t zl_wifi_disconnect(void);

/* `Wifi.ap_start(ssid, pass) -> u32`：**幂等**启动 AP 热点（WIFI_MODE_AP，DHCP 服务器由
 * esp_netif 的默认 AP 配置提供 ⇒ 热点地址 192.168.4.1）。凭据优先级同 `join()`：
 * 构建期注入 > 实参。密码为空 = 开放热点（`WIFI_AUTH_OPEN`），这不是"降级失败"，
 * 是**明确选择**（示例的默认路径就是它，密码要靠 `ZL_WIFI_PASS` 注入）。
 * 返回 0 表示热点已经起来（重复调用也返回 0，不会重启射频）。 */
uint32_t zl_wifi_ap_start(const uint8_t *ssid, uint32_t ssid_len, const uint8_t *pass,
                          uint32_t pass_len);
/* `Wifi.ap_stop() -> u32`：关掉热点（0 = 已关；没起来过 ⇒ `ZL_WIFI_ERR_NOT_INIT`）。 */
uint32_t zl_wifi_ap_stop(void);
/* `Wifi.ap_ip() -> u32`：AP 自己的 IPv4（`192.168.4.1` = `0xC0A80401`）；没起来 ⇒ 0。 */
uint32_t zl_wifi_ap_ip(void);

/* `Wifi.http_serve(page, count) -> u32`：**阻塞**接一个 HTTP 客户端，回一页 HTML，返回。
 *
 * 契约（语言层只传字节，格式化只能在 C 侧做 —— ZL 没有字符串类型）：
 *   · `page` 是**完整 HTML 文档**（`<!DOCTYPE html>…</html>`），长度由 `{0:len}` 给；
 *   · `page` 里的标记 **`%count%`**（7 字节）会被替换成 `count` 的十进制 —— 这一处是
 *     "页面里唯一的动态内容"；没有这个标记就原样发；
 *   · 请求行是 `GET /` 或 `GET /led` 时：**先**切换 GPIO4（就是页面上的按钮），**再**回页面；
 *     `GET /favicon.ico` 回 204（避免浏览器反复要图标把日志刷满）；
 *     其它路径回 404（页面里的按钮只走 `/led`）；
 *   · 一次只服务一个客户端（`listen(backlog=1)`），读完请求头就关连接
 *     （`Connection: close`）—— 手机浏览器对这种响应最省事。
 * 返回：这次请求让 `count` 生效后的状态码（`ZL_WIFI_OK` / `ZL_WIFI_ERR_HTTP` /
 * `ZL_WIFI_ERR_PEER`）；**不是** HTTP 状态码。 */
uint32_t zl_wifi_http_serve(const uint8_t *page, uint32_t page_len, uint32_t count);

/* ── Bluetooth（BLE 广播）────────────────────────────────────────────────────
 *
 * **为什么这颗芯片能声明它们**：芯片包的 `vendor/idf/` 里 vendor 了同一 commit 的三份
 * 预编译归档 —— `libbt.a`（Bluedroid 主机栈）、`libble_app.a`（C6 的 BLE 控制器
 * `r_ble_*`）、`libbtbb.a`（BT 基带 `bt_bb_*`，在 `esp32c6/ld/` 里）。`zl build` 发现程序
 * 声明了 `Bluetooth` 外设时才把这三份加进链接（`vendor/idf/idf.toml` 的 `libs_bt`）。
 * 出处 / commit / 每份 SHA-256 见 `vendor/idf/SOURCE`；真正的调用序列在 `bt.c`。
 *
 * **为什么是 Bluedroid 不是 NimBLE**：取证结论 —— 那份 `libbt.a` 里
 * `esp_bluedroid_init` / `esp_ble_gap_start_advertising` 在，`nimble_port_init` /
 * `ble_gap_adv_start` **一个都没有**（`llvm-nm` 逐对象核过），sdkconfig 也是
 * `CONFIG_BT_NIMBLE_ENABLED is not set`。
 *
 * **单实例**：一颗芯片只有一个 BT 控制器（`esp_bt_controller_*` 是全局单例）⇒ 不带句柄。
 * 错误一律具名状态码（0 = `ZL_BT_OK`），函数同时把失败原因打到串口。 */
#define ZL_BT_OK 0u
/* 初始化序列失败（nvs_flash_init 之外的五步：controller init/enable、bluedroid init/enable、注册回调） */
#define ZL_BT_ERR_INIT 1u
/* 广播本身失败（set_device_name / config_adv_data / start_advertising / stop 报错） */
#define ZL_BT_ERR_ADV 2u
/* 实参不合法（名字空 / 超 `ZL_BT_NAME_MAX` 字节）—— 拒绝而不是截断 */
#define ZL_BT_ERR_ARG 3u
/* 等 `ESP_GAP_BLE_ADV_DATA_SET_COMPLETE_EVT` 超时（2 s） */
#define ZL_BT_ERR_TIMEOUT 4u
/* 还没初始化就调了需要已初始化的入口（stop） */
#define ZL_BT_ERR_NOT_INIT 5u

/* 设备名的长度上限：BLE 广播包 31 字节 − Flags AD（3）− 名字 AD 头（2）= 26。
 * **这是语言层的契约**（超了返回 `ZL_BT_ERR_ARG`，不截断）。 */
#define ZL_BT_NAME_MAX 26u

/* `Bluetooth.ble_advertise(name) -> u32`：开一条**可连接的非定向广播**（`ADV_TYPE_IND`，
 * 三信道全开、公共地址），广播数据里带 **Complete Local Name** = `name`。
 * **幂等**：已经在广播就返回 0，不重启射频。手机「蓝牙」列表里看到的就是这个名字。 */
uint32_t zl_bt_ble_advertise(const uint8_t *name, uint32_t len);
/* `Bluetooth.advertising() -> u32`：1 = 广播开着（start 返回过 0），0 = 没有。
 * 注意这是**状态查询**，不是"空口上真在发"的证据（那只有手机扫到才算）。 */
uint32_t zl_bt_advertising(void);
/* `Bluetooth.stop() -> u32`：停广播（0 = 已停或本来就没开）。没初始化过 ⇒ `ZL_BT_ERR_NOT_INIT`。 */
uint32_t zl_bt_stop(void);

/* ── IEEE 802.15.4（Zigbee / Thread 的**无线电底座**）────────────────────────────
 *
 * **这是什么**：802.15.4 的 PHY + MAC 最底层 —— 把一帧数据帧交给硬件发出去、等 TX 完成
 * 中断。它**不是** Zigbee/Thread 协议栈（见 `vendor/idf/SOURCE` §2.3 的可行性结论）。
 *
 * **凭什么**：`libieee802154.a`（驱动本体）+ `libbtbb.a`（`bt_bb_set_zb_tx_on_delay`，
 * `esp_ieee802154_enable()` 里要调）。`zl build` 发现程序声明了 `Ieee802154` 外设时
 * 把这两份加进链接（`idf.toml` 的 `libs_ieee802154`）。调用序列在 `ieee802154.c`。
 *
 * **本机只有一块 C6** ⇒ 没有接收端、也不支持自发自收：验证停在"发送成功（TX 完成中断）"。 */
#define ZL_IEEE802154_OK 0u
/* 射频初始化失败（nvs_flash_init 之外的 enable / set_channel / set_panid / set_short_address） */
#define ZL_IEEE802154_ERR_INIT 1u
/* 实参不合法（载荷空 / 超长 —— 上限 = 125 − 9 = 116 字节）—— 拒绝而不是截断 */
#define ZL_IEEE802154_ERR_ARG 2u
/* 发送失败（`esp_ieee802154_transmit` 返回错误，或 TX failed 中断报了原因） */
#define ZL_IEEE802154_ERR_TX 3u
/* 等 TX 完成中断超时（1 s）—— 中断没来就如实报，不假装发成功 */
#define ZL_IEEE802154_ERR_TIMEOUT 4u

/* `Ieee802154.tx_broadcast(payload) -> u32`：发一帧 **2006 版数据帧、PAN ID 压缩、
 * 短地址**，目标 = `0xFFFF` **广播**（PAN 0x1234 / 源短地址 0x1234 / 信道 15，与 vendor
 * sdkconfig 里的 OpenThread 那组值一致）。**FCS 由硬件算**，实参只给 MAC 载荷。
 * 组帧的逐字节表见 `ieee802154.c` 文件头。 */
uint32_t zl_ieee802154_tx_broadcast(const uint8_t *payload, uint32_t len);
/* `Ieee802154.channel() -> u32`：当前信道（11..26）；射频还没开 ⇒ 0（不编一个数）。 */
uint32_t zl_ieee802154_channel(void);

/* ── Zigbee（ZBOSS 协议栈 + 协调器建网）────────────────────────────────────────
 *
 * **为什么这颗芯片能声明它们**：芯片包的 `vendor/idf/` 里 vendor 了同一个 commit 的
 * 三份预编译归档 —— `libesp_zb_api_zczr.a`（`esp_zb_*` 公开 API）、
 * `libzboss_stack.zczr.a`（ZBOSS 协议栈本体）、`libzboss_port.a`（ESP 平台移植层），
 * 外加两棵头文件树（`include/espressif__esp-zigbee-lib/` 与
 * `include/espressif__esp-zboss-lib/`）。`zl build` 发现程序声明了 `Zigbee` 外设时
 * 才把这三份加进链接（`vendor/idf/idf.toml` 的 `libs_zigbee`）。
 * 出处 / commit / 每份 SHA-256 见 `vendor/idf/SOURCE.md` §2.3 与文末附录。
 * 真正的调用序列在 `zigbee.c`。
 *
 * **真板状态（2026-10-21，如实）**：构建 + 烧写 + 引导都通（镜像 541888 B，回读校验
 * `readbackChecked=true`），协议栈初始化走到 `zb_osif_nvram_init()` 就 `abort()` ——
 * 它要的 `zb_storage` 分区在表里（引导日志第 3 条），我们自己的同参调用也能拿到指针，
 * 但 ZBOSS 那一次拿到的是 NULL。**没有 `role=coordinator` 可报**。排查记录与串口原文
 * 见 `examples/zigbee-c6/README.md` §4。
 *
 * **单实例**：一颗芯片只有一个 Zigbee 栈（`esp_zb_*` 是全局单例）⇒ 入口不带句柄。
 * **`start_coordinator` 立刻返回**（协议栈的心跳在自己的 FreeRTOS 任务里跑）：
 * 建网是**异步**的，形成网络之前 `pan_id()` / `channel()` 返回 0、`role()` 返回
 * `ZL_ZIGBEE_ROLE_NOT_STARTED`（**不编一个数**）。
 * 错误一律具名状态码（0 = `ZL_ZIGBEE_OK`），函数同时把失败原因打到串口。 */
#define ZL_ZIGBEE_OK 0u
/* 初始化失败（nvs_flash_init / xTaskCreate） */
#define ZL_ZIGBEE_ERR_INIT 1u
/* 起栈失败（`esp_zb_platform_config` / `esp_zb_ep_list_add_ep` / `esp_zb_device_register` /
 * `esp_zb_set_primary_network_channel_set` / `esp_zb_start` 之一返回了非 0） */
#define ZL_ZIGBEE_ERR_START 2u
/* 等 `esp_zb_start` 有界超时（3 s）—— 协议栈没在预期时间内起栈就如实报 */
#define ZL_ZIGBEE_ERR_TIMEOUT 3u

/* 角色（`role()` 的返回值）。**0 是"没开始"**，不是协调器 —— 协调器是 1。
 * 这样"没起栈"与"起了栈且是协调器"不会被同一个 0 混淆（ESP 的
 * `esp_zb_nwk_device_type_t` 里 0 就是 COORDINATOR；映射写在 `zigbee.c` 的 `role()` 里）。 */
#define ZL_ZIGBEE_ROLE_NOT_STARTED 0u
#define ZL_ZIGBEE_ROLE_COORDINATOR 1u
#define ZL_ZIGBEE_ROLE_ROUTER 2u
#define ZL_ZIGBEE_ROLE_ED 3u
#define ZL_ZIGBEE_ROLE_NONE 4u

/* `Zigbee.start_coordinator() -> u32`：**幂等**起协调器（`ESP_ZB_DEVICE_TYPE_COORDINATOR`，
 * 信道掩码 = 11..26 全开 ⇒ BDB 自己挑空闲信道建网，PAN ID 由协议栈随机取）。
 * 返回 0 = 栈已起（**建网结果**另看 `role()` / `pan_id()`：FORMATION 信号回来之前
 * 它们仍是"还没有网"）。 */
uint32_t zl_zigbee_start_coordinator(void);
/* `Zigbee.role() -> u32`：`ZL_ZIGBEE_ROLE_*` 之一；栈没起 ⇒ `ZL_ZIGBEE_ROLE_NOT_STARTED`。 */
uint32_t zl_zigbee_role(void);
/* `Zigbee.pan_id() -> u32`：形成网络后的 PAN ID（16 位）；还没形成 ⇒ 0（0 不是合法 PAN ID）。 */
uint32_t zl_zigbee_pan_id(void);
/* `Zigbee.channel() -> u32`：形成网络后的信道（11..26）；还没形成 ⇒ 0。 */
uint32_t zl_zigbee_channel(void);

/* ── Thread（OpenThread 协议栈 + 单节点自成一网）────────────────────────────────
 *
 * **为什么这颗芯片能声明它们**：芯片包的 `vendor/idf/` 里 vendor 了**同一 commit** 的
 * `lib/libopenthread.a`（7342364 B，`8b97b414…`；OpenThread 协议栈本体 **＋ ESP port 层**
 * —— `esp_openthread_init` / `esp_openthread_launch_mainloop` /
 * `esp_openthread_platform_init` 与 91 个 `otPlat*` 平台钩子都在里面，逐份 `llvm-nm` 核过），
 * 出处 / commit / SHA-256 见 `vendor/idf/SOURCE.md` §2.3 与文末附录。
 * `zl build` 发现程序声明了 `Thread` 外设时才把 `libs_openthread` 加进链接
 * （`vendor/idf/idf.toml`）—— 与 Zigbee 同一条"按程序事实追加归档"的规矩。
 * 真正的调用序列在 `thread.c`。
 *
 * **它跑在什么上面**：802.15.4 射频（`libieee802154.a` + `libbtbb.a`，与 `Ieee802154` /
 * `Zigbee` 同一份底座）。`libs_openthread` 因此也带这两份 —— OpenThread 的
 * `esp_openthread_radio.c` 直接调 `esp_ieee802154_*`（逐份 `llvm-nm` 核过）。
 *
 * **单实例**：一颗芯片只有一个 OpenThread instance（`otInstanceInitSingle`）⇒ 入口不带句柄。
 * **`start` 立刻返回**：`esp_openthread_launch_mainloop()` 是"进去不回来"的那个
 * （头文件原文：*This function will not return unless error happens*），所以它在一个
 * `xTaskCreate` 出来的任务里跑；`zl_thread_start()` 只等一个"栈已起"的有界标志（5 s）。
 * 错误一律具名状态码（0 = `ZL_THREAD_OK`），函数同时把失败原因打到串口。
 *
 * **建网是异步的**：`role()` 在选主完成之前返回 `ZL_THREAD_ROLE_DETACHED`，
 * `rloc()` 在 RLOC16 分配之前返回 0。单节点（没有第二块板）最终会成为 **leader**
 * —— 那是 Thread 规范里"唯一的 FTD 自成一个分区"的行为，不需要对端。
 *
 * **真板状态（2026-10-21，通过）**：串口原文
 * `[ot] role=detached rloc=0xfffe channel=15` → `[ot] role=leader rloc=0x7000 channel=15`
 * （连续 16 行稳定）。路上修掉的两个真实崩溃（都在 `thread.c` 的注释里留了证据）：
 *   ① `esp_vfs_write/read/close` 在本构建的 `libvfs.a` 里是 newlib retarget 形态
 *      （第一个实参是 errno 槽指针）—— 按 3 实参调用会把 errno 写到地址 0x1
 *      （Store access fault，`MCAUSE=7` / `MTVAL=1` / `MEPC=esp_vfs_write+0x3e`）；
 *   ② 本仓库的 printf 引擎不支持 `*` 精度，而 OpenThread 的日志前缀是
 *      「%.*s%s: 」—— 精度实参被当成字符串指针（Load access fault，`MTVAL=0xE`）。
 *      修法是给它加 `*` 支持，**用宏门只编进声明了 `Thread` 的构建**
 *      （四个既有镜像逐字节不变）。
 * 串口原文 / 反查过程见 `examples/thread-c6/README.md` §4.1 / §4.2。 */
#define ZL_THREAD_OK 0u
/* 初始化失败（nvs_flash_init / eventfd VFS / xTaskCreate 之一） */
#define ZL_THREAD_ERR_INIT 1u
/* 起栈失败（`esp_openthread_init` / `esp_openthread_auto_start` 返回了非 0） */
#define ZL_THREAD_ERR_START 2u
/* 等"栈已起"有界超时（5 s）—— 协议栈没在预期时间内起来就如实报 */
#define ZL_THREAD_ERR_TIMEOUT 3u

/* 角色（`role()` 的返回值）。**0 是"没开始"**，不是 detached —— detached 是 1。
 *
 * 映射（`otDeviceRole`，见 `openthread/thread.h`）：`OT_DEVICE_ROLE_DISABLED` → 0
 * （栈在、Thread 没使能 = 没开始），`DETACHED` → 1、`CHILD` → 2、`ROUTER` → 3、
 * `LEADER` → 4。**0 不是 leader**：单节点自成网时它必须是 4，这样"没起来"与
 * "起来并且当上 leader"不会被同一个 0 混起来。 */
#define ZL_THREAD_ROLE_NOT_STARTED 0u
#define ZL_THREAD_ROLE_DETACHED 1u
#define ZL_THREAD_ROLE_CHILD 2u
#define ZL_THREAD_ROLE_ROUTER 3u
#define ZL_THREAD_ROLE_LEADER 4u

/* `Thread.start() -> u32`：**幂等**起 OpenThread（NVS → eventfd VFS → `esp_openthread_init`
 * → `esp_openthread_auto_start`（数据集由 OpenThread 自己生成：随机 PAN ID / 信道 /
 * master key）→ 起任务跑 `esp_openthread_launch_mainloop`）。
 * 返回 0 = 栈已起；**选主结果**另看 `role()`（leader 要等 MLE 的选主窗口）。 */
uint32_t zl_thread_start(void);
/* `Thread.role() -> u32`：`ZL_THREAD_ROLE_*` 之一；栈没起 ⇒ `ZL_THREAD_ROLE_NOT_STARTED`。 */
uint32_t zl_thread_role(void);
/* `Thread.rloc() -> u32`：本机的 **RLOC16**（16 位，`otThreadGetRloc16`）；栈没起 ⇒ 0。
 * **注意**：0 也是合法的 RLOC16 低半部（leader 的 router id 可能是 0）⇒ 判断"入网没有"
 * 看 `role()`，不要用这个 0 当"没有"。 */
uint32_t zl_thread_rloc(void);
/* `Thread.channel() -> u32`：当前 802.15.4 信道（11..26，`otLinkGetChannel`）；
 * 栈没起 ⇒ 0（0 不是合法信道，可以当"没有"）。 */
uint32_t zl_thread_channel(void);

#endif /* ZL_ESP32C6_DRIVERS_H */
