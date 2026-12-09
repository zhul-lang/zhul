/* 本仓库自写的**freestanding 声明头**（只声明，不实现）。
 *
 * 为什么需要：这条链没有 newlib 的头文件（不引入 esp-idf 的 riscv32-esp-elf 工具链，
 * 见 vendor/idf/SOURCE），而 esp-idf 的公开头文件（例：`esp_common/include/esp_err.h:10`）
 * 会 `#include <stdio.h>`。这里给出**IDF 用到的那些声明**；实现在 `src/zl_esp_libc.c`
 * （`printf` 家族写 UART0，`fopen` 返回 NULL —— 没有文件系统）。
 * 声明与 C 标准一致；改这里等于改"我们能提供哪些标准 C 接口"，改之前先看 SOURCE 的
 * 「未提供」一节。 */
#pragma once
#include <stddef.h>
#include <stdarg.h>

typedef struct _zl_FILE FILE;

extern FILE *stdin;
extern FILE *stdout;
extern FILE *stderr;

int printf(const char *fmt, ...);
int fprintf(FILE *f, const char *fmt, ...);
int sprintf(char *buf, const char *fmt, ...);
int snprintf(char *buf, size_t n, const char *fmt, ...);
int vprintf(const char *fmt, va_list ap);
int vsprintf(char *buf, const char *fmt, va_list ap);
int vsnprintf(char *buf, size_t n, const char *fmt, va_list ap);
int puts(const char *s);
int fputs(const char *s, FILE *f);
int putchar(int c);
int fputc(int c, FILE *f);
int fflush(FILE *f);
FILE *fopen(const char *path, const char *mode);
int fclose(FILE *f);

#define EOF (-1)
