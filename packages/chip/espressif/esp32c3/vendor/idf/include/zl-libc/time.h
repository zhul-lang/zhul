/* 见 stdio.h 的说明（本仓库自写的 freestanding 声明头）。
 * **时间是零值**：`gettimeofday` / `localtime_r` 在 `src/zl_esp_libc.c` 里返回零时间
 * （时间同步未接入，见 SOURCE）。 */
#pragma once

typedef long time_t;

struct tm {
    int tm_sec;
    int tm_min;
    int tm_hour;
    int tm_mday;
    int tm_mon;
    int tm_year;
    int tm_wday;
    int tm_yday;
    int tm_isdst;
};

struct timeval {
    long tv_sec;
    long tv_usec;
};

struct timezone {
    int tz_minuteswest;
    int tz_dsttime;
};

int gettimeofday(struct timeval *tv, struct timezone *tz);
struct tm *localtime_r(const time_t *t, struct tm *out);
