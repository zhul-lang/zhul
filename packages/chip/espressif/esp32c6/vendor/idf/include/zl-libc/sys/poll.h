/* 本仓库自写的 freestanding 声明头（见 zl-libc/stdio.h 的说明）。
 *
 * 为什么需要：`lwipopts.h:19` 无条件 `#include <sys/poll.h>`。lwIP 在
 * `lwip/sockets.h:494-507` 自己定义了 `POLLIN/POLLOUT/POLLERR/POLLNVAL` 与
 * `struct pollfd`，所以本头**只给** `nfds_t` 与 `poll()` 的声明。
 */
#pragma once

typedef unsigned int nfds_t;

struct pollfd;
int poll(struct pollfd *fds, nfds_t nfds, int timeout);
