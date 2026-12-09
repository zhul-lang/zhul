/* 本仓库自写的 freestanding 声明头（见 stdio.h 的说明）。
 *
 * 为什么需要：lwIP 的 `lwip/port/include/lwipopts.h:14` 无条件 `#include <unistd.h>`、
 * `lwip/lwip/src/include/lwip/arch.h:199` 在需要 `ssize_t` 时也 include 它。本构建没有
 * newlib 的头（不引入 esp-idf 的 riscv32-esp-elf 工具链，见 vendor/idf/SOURCE）。
 *
 * 这里只给**声明**；实现要么在 ROM（`esp32c6.rom.newlib.ld`），要么在 lwIP/IDF 的归档里
 * （`read`/`write`/`close` 由 lwIP 的 socket 层提供）。**没有文件系统的 open()**。
 */
#pragma once

#include <stddef.h>
#include <sys/types.h>

int close(int fd);
ssize_t read(int fd, void *buf, size_t n);
ssize_t write(int fd, const void *buf, size_t n);
off_t lseek(int fd, off_t offset, int whence);
int fcntl(int fd, int cmd, ...);
/* `ioctl()` 的声明只在 <sys/ioctl.h> 里（同一个原型写两遍会被判成重复声明）。 */

unsigned sleep(unsigned seconds);
int usleep(unsigned int usec);
