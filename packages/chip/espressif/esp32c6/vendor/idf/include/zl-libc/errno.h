/* 见 stdio.h 的说明（本仓库自写的 freestanding 声明头）。 */
#pragma once

int *__errno(void);
int *__errno_location(void);
#define errno (*__errno())

#define EIO 5
#define EINVAL 22
#define ENOMEM 12
#define ENOSYS 38
#define ENODEV 19
