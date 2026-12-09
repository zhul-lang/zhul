/* 本仓库自写的 freestanding 声明头（见 zl-libc/stdio.h 的说明）。
 *
 * 为什么需要：`lwipopts.h:15` 无条件 `#include <sys/fcntl.h>`，而 lwIP 的 socket 层按
 * `O_NONBLOCK` / `F_GETFL` / `F_SETFL` 实现 `lwip_fcntl`。**数值必须与 newlib 一致**：
 * 预编译的 `liblwip.a` 是对着 newlib 的头编出来的（本构建用同一组数字，否则
 * `fcntl(fd, F_SETFL, O_NONBLOCK)` 在两边是不同含义）。
 * 出处（newlib 的 sys/fcntl.h，标准值，不是我们发明的）：
 *   O_RDONLY=0 / O_WRONLY=1 / O_RDWR=2 / O_APPEND=8 / O_CREAT=0x200 / O_TRUNC=0x400 /
 *   O_EXCL=0x800 / O_NONBLOCK=0x4000 / F_GETFL=3 / F_SETFL=4。
 */
#pragma once

#define O_RDONLY 0x0000
#define O_WRONLY 0x0001
#define O_RDWR 0x0002
#define O_ACCMODE 0x0003
#define O_APPEND 0x0008
#define O_CREAT 0x0200
#define O_TRUNC 0x0400
#define O_EXCL 0x0800
#define O_SYNC 0x2000
#define O_NONBLOCK 0x4000
#define O_NOCTTY 0x8000
#define O_NDELAY O_NONBLOCK

#define F_DUPFD 0
#define F_GETFD 1
#define F_SETFD 2
#define F_GETFL 3
#define F_SETFL 4

int open(const char *path, int flags, ...);
