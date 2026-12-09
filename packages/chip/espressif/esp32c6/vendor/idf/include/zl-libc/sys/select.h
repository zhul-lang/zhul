/* 本仓库自写的 freestanding 声明头（见 zl-libc/stdio.h 的说明）。
 *
 * 为什么需要：`lwipopts.h:18` 无条件 `#include <sys/select.h>`，而 `lwipopts.h:1011`
 * 又把 `LWIP_TIMEVAL_PRIVATE` 定为 0（`struct timeval` 由"系统"提供，lwip 自己不再定义）
 * ⇒ 本构建必须有人给出 `struct timeval`。**这里就是那个"系统"**：
 *   · `fd_set` / `lwip_select` 由 lwIP 自己定义（`lwip/sockets.h:481-486/600`），不重复；
 *   · `struct timeval` 的布局照 newlib（`long tv_sec; long tv_usec;`）—— 预编译的
 *     `liblwip.a` 是按 newlib 的头编的，布局必须一致；
 *   · 本构建没有 `sys/time.h` 的实现（IDF 那份 `newlib/platform_include/sys/time.h`
 *     要 newlib 的 `_ansi.h`，本构建没有），所以 timeval 就放在这个头里。
 */
#pragma once

#include <sys/types.h>

/* newlib 的 sys/time.h 与这里同一个布局；用同一个宏防重复定义。 */
#ifndef ZL_TIMEVAL_DEFINED
#define ZL_TIMEVAL_DEFINED 1
struct timeval {
  long tv_sec;
  long tv_usec;
};
#endif

#ifndef FD_SETSIZE
#define FD_SETSIZE 64
#endif
#ifndef NBBY
#define NBBY 8
#endif
#ifndef NFDBITS
#define NFDBITS (sizeof(long) * NBBY)
#endif

int select(int nfds, void *readfds, void *writefds, void *exceptfds, struct timeval *timeout);
