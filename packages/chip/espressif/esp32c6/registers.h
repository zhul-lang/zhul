/* esp32c6 的**芯片级事实**（手写 —— 本机没有 ESP32-C6 的厂商 SVD）
 *
 * 为什么这个文件不是 `zl svd` 生成物：`zl svd` 的输入是厂商 SVD，而本机**没有任何**
 * ESP32-C6 的 SVD（仓库里只有 `esp32c3.svd`；`/tmp/esp-idf` 的 sparse checkout 里
 * `components/soc/esp32c6/include/soc/*_reg.h` 基本都不在，只有 `gpio_reg.h`）。
 * 所以本包**不自己碰外设寄存器**，而是**调用芯片 ROM 里已经有的函数**：ROM 函数的
 * 绝对地址是 esp-idf 官方 `esp_rom/esp32c6/ld/esp32c6.rom.ld` 里的原文（Apache-2.0），
 * 每一条都带文件:行（下方）。这样"GPIO 寄存器基址/IO_MUX 基址/UART 基址"这些
 * **本机取不到**的数字根本不需要出现 —— 也就没有任何猜的空间。
 *
 * 引用来源（本机文件，ref = esp-idf **v5.1.4**，commit `d7b0a45ddbddbac53afb4fc28168f9f9259dbb79`，
 * tag 对象 `f8345d88258ff767942b89e93821f977ef2da268`）：
 *   `components/esp_rom/esp32c6/ld/esp32c6.rom.ld`            —— ROM 函数**绝对地址**
 *   `components/esp_rom/esp32c6/ld/esp32c6.rom.api.ld`        —— ROM API 的别名与语义
 *   `components/esp_rom/include/esp32c6/rom/gpio.h`           —— 函数**原型**（参数含义/bit 顺序）
 *   `components/esp_rom/include/esp32c6/rom/uart.h`           —— 同上（含 `DivLatchValue` 公式）
 *   `components/soc/esp32c6/include/soc/gpio_reg.h`           —— GPIO 位号/复位值（**本机唯一**一份 C6 reg 头）
 *   `components/hal/esp32c6/include/hal/gpio_ll.h`            —— GPIO_OUT 旁路信号索引的使用点
 * 每个地址/常量后面都写了 `文件:行`。取不到的**不写**（见 SOURCE 的「未取到」一节）。
 */
#ifndef ZL_ESP32C6_REGISTERS_H
#define ZL_ESP32C6_REGISTERS_H

#include <stdint.h>

/* ── GPIO 的 ROM 函数（esp32c6.rom.ld:261-272）────────────────────────────────
 *
 * 为什么不直接写寄存器：C6 的 GPIO 寄存器是 `DR_REG_GPIO_BASE + 偏移`，而
 * `DR_REG_GPIO_BASE` 定义在 `soc/soc.h` —— **本机没有那个文件**（ESP32-C3 的是
 * `0x60004000`，但 C6 的基址不许照抄）。ROM 的这 14 个函数做的事与 IDF 的
 * `gpio_ll_*` 一致，且**地址是官方 ld 文件里的原文**。
 */
#define ZL_C6_ROM_GPIO_INPUT_GET        0x400006d4u /* rom.ld:261 */
#define ZL_C6_ROM_GPIO_MATRIX_IN        0x400006d8u /* rom.ld:262 */
#define ZL_C6_ROM_GPIO_MATRIX_OUT       0x400006dcu /* rom.ld:263 */
#define ZL_C6_ROM_GPIO_OUTPUT_DISABLE   0x400006e0u /* rom.ld:264 */
#define ZL_C6_ROM_GPIO_OUTPUT_ENABLE    0x400006e4u /* rom.ld:265 */
#define ZL_C6_ROM_GPIO_OUTPUT_SET       0x400006e8u /* rom.ld:266 */
#define ZL_C6_ROM_GPIO_PAD_INPUT_DIS    0x400006f0u /* rom.ld:268 */
#define ZL_C6_ROM_GPIO_PAD_INPUT_EN     0x400006f4u /* rom.ld:269 */
#define ZL_C6_ROM_GPIO_PAD_PULLDOWN     0x400006f8u /* rom.ld:270 */
#define ZL_C6_ROM_GPIO_PAD_PULLUP       0x400006fcu /* rom.ld:271 */
#define ZL_C6_ROM_GPIO_PAD_SELECT_GPIO  0x40000700u /* rom.ld:272 */

/* GPIO 输出旁路（`gpio_matrix_out(pin, SIG_GPIO_OUT_IDX, 0, 0)`）的信号索引 **128**。
 *
 * 出处（两处，互相印证）：
 *   ① `components/soc/esp32c6/include/soc/gpio_reg.h:4993` —— `GPIO_FUNC0_OUT_SEL`
 *      的寄存器说明原文 `default: 128`（每一位号都是这个复位值，见同文件 5029/5065/…），
 *      而 C3 那一轮已经确认：`OUT_SEL` 写 **128** 就是"输出 = GPIO_OUT_REG[n]"
 *      （`esp-idf hal/esp32c3/gpio_ll.h` 的 `SIG_GPIO_OUT_IDX`；C6 的同一个常量在
 *      `components/hal/esp32c6/include/hal/gpio_ll.h:275` 被 `gpio_ll_output_enable()` 使用）。
 *   ② 所以这个数**不是猜的**：它是 C6 自己的寄存器复位值，且 C6 的 HAL 用它做旁路。
 * 写它的意义：万一二级引导动过某个脚的 OUT_SEL，我们显式写回 128 才保证输出到焊盘。 */
#define ZL_C6_SIG_GPIO_OUT_IDX 128u

/* ── UART 的 ROM 函数（esp32c6.rom.ld:25-74、rom/uart.h）────────────────────── */
#define ZL_C6_ROM_ETS_PRINTF        0x40000028u /* rom.ld:25 */
#define ZL_C6_ROM_ETS_DELAY_US      0x40000040u /* rom.ld:31 */
#define ZL_C6_ROM_UART_TX_ONE_CHAR  0x40000058u /* rom.ld:37 */
#define ZL_C6_ROM_UART_TX_ONE_CHAR2 0x4000005cu /* rom.ld:38；api.ld:27 把它别名成 esp_rom_uart_tx_one_char */
#define ZL_C6_ROM_UART_RX_ONE_CHAR  0x40000060u /* rom.ld:39 */
#define ZL_C6_ROM_UART_TX_FLUSH     0x40000074u /* rom.ld:44 */
#define ZL_C6_ROM_UART_DIV_MODIFY   0x4000007cu /* rom.ld:46 */

/* UART0 的时钟 = XTAL 40 MHz（**不是** APB）：
 *   `rom/uart.h:185-186` 的 `DivLatchValue` 注释原文 `(clock << 4)/baudrate`，其中 clock
 *   是"uart module 用的时钟"；C6 的 ROM 控制台时钟源由
 *   `components/esp_rom/esp32c6/Kconfig.soc_caps.in` 的 `ESP_ROM_UART_CLK_IS_XTAL` 决定
 *   （这一项就是"引导器用 XTAL 驱动 UART"的官方声明），XTAL = 40 MHz（esptool v4.8.1
 *   `targets/esp32c6.py:132-134` 的 `get_crystal_freq()` 固定 40，注释原文
 *   "ESP32C6 XTAL is fixed to 40MHz"；本机真板引导日志亦打印 `Crystal is 40MHz`）。
 * **未在硅上核对**：改波特率这条路径（见 SOURCE），缺省 115200 不写分频器。 */
#define ZL_C6_XTAL_HZ 40000000u

/* ── 看门狗（RTC/LP watchdog）：esptool v4.8.1 `targets/esp32c6.py:89-91` ──────
 *
 * 二级引导（IDF）会把 RTC WDT 打开并在装应用的过程中喂它；应用如果既不关也不喂，
 * 上电约 9 s 后会被它复位。esptool 在 USB-JTAG 下载路径上就是按下面三个数关的：
 *   `DR_REG_LP_WDT_BASE = 0x600B1C00`（LP_WDT 外设基址）
 *   `RWDT_CONFIG0 = base + 0x0`、`RWDT_WPROTECT = base + 0x18`
 *   `WKEY = 0x50D83AA1`（"same as WDT key in this case"）
 * **不是**照抄 C3：C3 的 RTC_CNTL 基址是 `0x60008000`、偏移是 `0xA8/0x090`。
 */
#define ZL_C6_LP_WDT_BASE        0x600B1C00u /* esp32c6.py:89 */
#define ZL_C6_RWDT_CONFIG0       (ZL_C6_LP_WDT_BASE + 0x0u)
#define ZL_C6_RWDT_WPROTECT      (ZL_C6_LP_WDT_BASE + 0x18u)
#define ZL_C6_WDT_WKEY           0x50D83AA1u /* esp32c6.py:93 */
/* SWD（超级看门狗）：同一份目标文件 `esp32c6.py:95-97` */
#define ZL_C6_SWD_CONF           (ZL_C6_LP_WDT_BASE + 0x1Cu)
#define ZL_C6_SWD_WPROTECT       (ZL_C6_LP_WDT_BASE + 0x20u)
#define ZL_C6_SWD_AUTO_FEED_EN   (1u << 18)

/* ── 引脚编号 → 端口编号 ─────────────────────────────────────────────────────
 *
 * C6 只有**一个** GPIO 外设（引脚 0..30，见 chip.toml 的 `[pin.gpio0..gpio30]`），
 * 所以 `chip.toml` 把它们全记在端口 `A`、`bit` = GPIO 号；这里把 (port, bit) 反解回
 * ROM 函数要的 GPIO 号。**没有第二个端口** —— 其它 port 一律返回 -1（点名停机）。 */
static inline int zl_c6_gpio_of(uint8_t port, uint8_t bit) {
  if (port != 0u) { /* 0 = 'A'（编译器的端口号字母序） */
    return -1;
  }
  if (bit > 30u) { /* C6 的 HP GPIO 是 0..30（LP GPIO 另有编号，本包不支持） */
    return -1;
  }
  return (int)bit;
}

#endif /* ZL_ESP32C6_REGISTERS_H */
