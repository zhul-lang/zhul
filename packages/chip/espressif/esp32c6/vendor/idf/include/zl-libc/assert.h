/* 见 stdio.h 的说明（本仓库自写的 freestanding 声明头）。
 * `assert` 走 `__assert_func`（IDF 的 `libnewlib.a` 里有它；这里只声明）。 */
#pragma once

void __assert_func(const char *file, int line, const char *func, const char *expr) __attribute__((noreturn));

/* C11 起 `<assert.h>` 还要提供 `static_assert` 这个名字（esp-idf 的
 * `esp_common/include/esp_macros.h` 的 `ESP_STATIC_ASSERT` 就用它）。 */
#define static_assert _Static_assert

#ifndef NDEBUG
#define assert(x) ((x) ? (void)0 : __assert_func(__FILE__, __LINE__, __func__, #x))
#else
#define assert(x) ((void)0)
#endif
