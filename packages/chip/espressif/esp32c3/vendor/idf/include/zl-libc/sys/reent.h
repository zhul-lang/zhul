/* 本仓库自写的 freestanding 声明头（见 stdio.h 的说明）。
 *
 * esp-idf 的 `newlib/platform_include/sys/reent.h` 用 `#include_next <sys/reent.h>` 去取
 * **newlib 的**那份（它自己只加一条 `_cleanup_r` 声明）。本链没有 newlib 的头，所以这里给
 * 一个**最小**的定义：IDF 的头文件只把 `struct _reent *` 当指针用（`_GLOBAL_REENT`、
 * `__getreent()`），没有任何跨 ABI 的结构体布局依赖 —— 因此这里**故意**只有一个字段
 * （`_errno`），并在 SOURCE 的「未验证」里记着：如果哪天有代码真的按 newlib 的
 * `struct _reent` 布局访问字段，这里必须换成真正的定义。 */
#pragma once

struct _reent {
    int _errno;
};

extern struct _reent *_impure_ptr;
extern struct _reent *_global_impure_ptr;

#define _GLOBAL_REENT _global_impure_ptr
#define _REENT _impure_ptr

struct _reent *__getreent(void);
