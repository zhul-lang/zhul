/* 本仓库自写的 freestanding 声明头（见 stdio.h 的说明）。
 * esp-idf 的 `esp_netif/include/esp_netif_ip_addr.h:11` 会 `#include <machine/endian.h>`
 * （newlib 的那个头）。这里给出它实际用到的那几个宏/值：**ESP32-C3 是小端**（RISC-V
 * little-endian，芯片事实见芯片包 SOURCE 的「地址映射」一节），所以按小端定义。 */
#pragma once

#define __LITTLE_ENDIAN 1234
#define __BIG_ENDIAN 4321
#define __BYTE_ORDER __LITTLE_ENDIAN
#define BYTE_ORDER __BYTE_ORDER
#define LITTLE_ENDIAN __LITTLE_ENDIAN
#define BIG_ENDIAN __BIG_ENDIAN

/* newlib 的 `endian.h` 会按 `__BYTE_ORDER` 给出这一对 */
#ifndef __bswap16
#define __bswap16(x) ((unsigned short)((((x) & 0xff) << 8) | (((x) >> 8) & 0xff)))
#endif
