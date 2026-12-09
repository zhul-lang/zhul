/* 本仓库自写的 freestanding 声明头（见 zl-libc/stdio.h 的说明）。
 *
 * 为什么需要：lwIP 的 `lwip/arch.h:228` 无条件 `#include <ctype.h>`。本构建没有 newlib
 * 的头；字符分类的**数据**在 `src/zl_esp_ctype.c` 的 `_ctype_` 表里（预编译的
 * `liblwip.a` 也引用 `_ctype_` —— 逐条用 `llvm-nm` 核过：dns.c / ip4_addr.c / ip6_addr.c
 * / utils.c / netbiosns.c 的 `U _ctype_`），所以这里把标准的**函数**声明出来；
 * 需要的实现由 `zl_esp_ctype.c`（表）与 newlib 的语义对齐。
 *
 * 只声明、不做宏：lwIP 的头不会调用它们；真调用时链接期点名缺符号（不静默）。
 */
#pragma once

int isalnum(int c);
int isalpha(int c);
int isblank(int c);
int iscntrl(int c);
int isdigit(int c);
int isgraph(int c);
int islower(int c);
int isprint(int c);
int ispunct(int c);
int isspace(int c);
int isupper(int c);
int isxdigit(int c);
int tolower(int c);
int toupper(int c);
