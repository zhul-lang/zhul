/* 本仓库自写的 freestanding 声明头（见 stdio.h 的说明）。
 * esp-idf 的 `riscv/include/riscv/csr.h:37` 会 `#include <sys/param.h>`。
 * 只给标准的那几个宏（BSD `sys/param.h` 的常见子集）。 */
#pragma once

#include <stdint.h>

#ifndef MIN
#define MIN(a, b) ((a) < (b) ? (a) : (b))
#endif
#ifndef MAX
#define MAX(a, b) ((a) > (b) ? (a) : (b))
#endif
#define howmany(x, y) (((x) + ((y) - 1)) / (y))
#define roundup(x, y) ((((x) + ((y) - 1)) / (y)) * (y))
#define rounddown(x, y) (((x) / (y)) * (y))
#define powerof2(x) ((((x) - 1) & (x)) == 0)

#define NBBY 8
#define DEV_BSIZE 512
