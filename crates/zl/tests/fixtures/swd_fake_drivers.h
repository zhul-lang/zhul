/* 生成 C 的 `<drivers.h>` 替身（宿主对拍用）：只声明 `zl_pins_init` / `zl_uart_pins_init`
 * 会调到的芯片钩子，实现全在 `swd_gd32vf103_host_fake.c`。
 *
 * 为什么不直接用芯片包真的 `drivers.h`：那是给 RISC-V 编的（寄存器地址、`csrci` 之类的
 * 内联汇编、`ZL_CLOCK_SYSCLK_HZ` 的编译期断言），宿主上编不了也不该编 —— 我们要对拍的是
 * **语言层生成的那段位时序逻辑**，芯片寄存器层已经由 `hal_gd32vf103.rs` 的假外设夹具
 * （真源码 + 假寄存器）单独钉过了。两层各测各的，合起来才是完整证据链。
 *
 * 少了任何一个声明，`main.c` 会在编译期就报"隐式声明"——所以这张表本身也是一条断言：
 * 生成 C 调到的芯片钩子必须**全在这里**（= 与真实芯片包的契约同名同参）。 */
#ifndef ZL_SWD_FAKE_DRIVERS_H
#define ZL_SWD_FAKE_DRIVERS_H

#include <stdint.h>

/* 微秒忙等（`busy_wait_us` → 芯片包 `zl_delay_us`）。 */
void zl_delay_us(uint32_t us);

/* 数字 GPIO（推挽 / **开漏** / 输入 / 读回）。开漏那一条是 `Gpio.OpenDrain` 的前提。 */
void zl_gpio_init_pin(uint8_t port, uint8_t bit);
void zl_gpio_init_pin_od(uint8_t port, uint8_t bit);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);

/* USART0（本示例只发不收）。 */
void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud);
void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte);
int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit);
int zl_uart_tx_ready_pin(uint8_t port, uint8_t bit);
int zl_uart_rx_ready_pin(uint8_t port, uint8_t bit);
void zl_uart_tx_flush_pin(uint8_t port, uint8_t bit);
int zl_uart_error_bits_pin(uint8_t port, uint8_t bit);
void zl_uart_clear_errors_pin(uint8_t port, uint8_t bit);
void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud);

#endif /* ZL_SWD_FAKE_DRIVERS_H */
