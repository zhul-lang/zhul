/* 见 stdio.h 的说明（本仓库自写的 freestanding 声明头）。 */
#pragma once
#include <stddef.h>

/* `ssize_t` = `int`（不是 `long`）：lwIP 的 `lwip/arch.h:202` 在 `SSIZE_MAX` 未定义时
 * `typedef int ssize_t;`，两处类型名不同（哪怕 32 位下宽度一样）就会被 clang 判成
 * "typedef redefinition with different types"。newlib 在 32 位目标上的 `_ssize_t`
 * 同样是 `int`。 */
typedef int ssize_t;
typedef long off_t;
typedef int pid_t;
