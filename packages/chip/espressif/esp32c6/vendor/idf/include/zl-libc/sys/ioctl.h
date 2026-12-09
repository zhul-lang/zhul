/* 本仓库自写的 freestanding 声明头（见 zl-libc/stdio.h 的说明）。
 *
 * 为什么需要：`lwipopts.h:16` 无条件 `#include <sys/ioctl.h>`；lwIP 的
 * `lwip/sockets.h:402-421` 用 `_IOW(...)` 与 `FIONBIO`/`FIONREAD` 的**数值**。
 *
 * 数值照 newlib 的 `_IOC` 编码（2 = 写、1 = 读、组 0x66 = 'f'）：
 *   FIONBIO  = 0x8004667E（`_IOW('f', 126, unsigned long)`）
 *   FIONREAD = 0x4004667F（`_IOR('f', 127, unsigned long)`）
 * **必须与 newlib 一致**：预编译的 `liblwip.a` 是对着 newlib 的头编出来的。
 * 这里**不实现** ioctl（本构建不用它；真要用时链接期会点名）。
 */
#pragma once

#define _IOC(inout, group, num, len) \
  ((inout) | (((group) & 0xff) << 8) | ((num) & 0xff) | (((len) & 0xffff) << 16))
#define _IO(g, n) _IOC(0, g, n, 0)
#define _IOR(g, n, t) _IOC(1, g, n, sizeof(t))
#define _IOW(g, n, t) _IOC(2, g, n, sizeof(t))
#define _IOWR(g, n, t) _IOC(3, g, n, sizeof(t))

#define FIONBIO 0x8004667E
#define FIONREAD 0x4004667F

int ioctl(int fd, unsigned long request, ...);
