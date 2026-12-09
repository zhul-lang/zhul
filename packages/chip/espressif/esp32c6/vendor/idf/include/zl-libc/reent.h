/* 顶层 `<reent.h>` —— newlib 里它与 `<sys/reent.h>` 是同一份实现的两个入口。
 * 这里只做转发（避免两处各写一份定义）。 */
#pragma once
#include <sys/reent.h>
