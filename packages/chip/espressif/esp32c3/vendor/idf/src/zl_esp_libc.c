// 最小 C 运行库子集（**本仓库自写**，不是 IDF 的代码，也不是 newlib 的拷贝）。
//
// 为什么需要它：这条链路把 esp-idf 的**预编译组件归档**（Apache-2.0 构建产物）
// 与**闭源射频 blob** 链在一起，而 IDF 的那些组件缺了 newlib（`libc.a` / `libm.a`）
// 与 libgcc 的算术运行时 —— 这两样在官方 esp-idf 构建里由 `riscv32-esp-elf` 工具链提供，
// 本仓库不引入那个工具链（见同目录 SOURCE 的「未接入 / 为什么不接入」一节）。
//
// 所以这里**自己实现**链接期真正缺的那一小撮符号（判据：`crates/zl/tests/idf_wifi_link.rs`
// 的「未定义符号 == 0」断言，而不是凭印象列一张表）。**只用 ROM 里已有的东西**：
//   * `memcpy/memset/memmove/memcmp/str*` 由 IDF 的 `esp32c3.rom.newlib.ld` 指到 ROM 地址；
//   * `__udivdi3/__divdi3/...` 由 `esp32c3.rom.libgcc.ld` 指到 ROM 地址；
//   * 本文件只补 ROM 里**没有**的那些：`printf` 家族、`errno`、`FILE` 面、`localtime_r` 等。
//
// **不做的事（如实登记，不假装做到）**：
//   * 没有真正的文件系统：`fopen` 返回 NULL（IDF 的 newlib 适配层只在 `esp_vfs` 注册
//     `/dev/console` 时用到它，本构建不注册）；
//   * `gettimeofday` / `localtime_r` 返回**零时间**（不是真实时间；时间同步未接入）；
//   * 浮点格式化（`%f`）**未实现**（IDF 组件的日志不用它；用了会打出 `%f` 原文）。
//
// 输出通道：UART0 的数据寄存器（0x60000000），与芯片包 `registers.h` 里 UART0 的那套
// 是同一组寄存器（`UART_FIFO` 偏移 0、`UART_STATUS` 偏移 0x1C、`TXFIFO_CNT` 位 25:16，
// 见 `packages/chip/espressif/esp32c3/SOURCE` 的 UART0 一节）；**另有一份镜像**写往
// USB-C 口的内置 USB Serial/JTAG（`uart_raw()` 里那段），因为这一板 USB 不走 UART0。

#include <stdint.h>
#include <stddef.h>
#include <stdarg.h>

#define ZL_ESP_UART0_BASE 0x60000000u
static volatile uint32_t *const ZL_UART = (volatile uint32_t *)ZL_ESP_UART0_BASE;

// UART_STATUS 的 TXFIFO_CNT（位 25:16）小于 128 时还能写；FIFO 深度 128。
//
// **同时镜像到 USB-C 口的内置 USB Serial/JTAG**（这块板的 USB 不走 UART0，只写 UART0
// 的数据寄存器 ⇒ USB 口上 0 字节）。镜像的实现与逐条出处见芯片包 `registers.c` 的
// 「内置 USB Serial/JTAG（USB-C 口）」一节；这里只调它 —— 规则（按行/满 64 字节 flush、
// 没有主机就丢弃、不阻塞）全在那一边。开关是 `sdkconfig.h` 的
// `CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED`（`idf.toml` 的 `-include` 让每个编译
// 单元都看得到）；没有这个宏时，这段输出路径**逐字不变**。
#if defined(CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED)
void zl_usb_console_write(const char *s, unsigned n);
#endif

static void uart_raw(const char *s, int n)
{
#if defined(CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED)
    if (n > 0) {
        zl_usb_console_write(s, (unsigned)n);
    }
#endif
    for (int i = 0; i < n; i++) {
        while (((ZL_UART[0x1c / 4] >> 16) & 0xff) >= 120) {
        }
        ZL_UART[0] = (uint32_t)(unsigned char)s[i];
    }
}

// ── vsnprintf：支持 %d %i %u %x %X %p %c %s %% 与「0 填充 + 宽度」、`l`/`ll`/`z`/`h` 长度修饰
static int fmt_u(char *out, int cap, int pos, unsigned long long v, unsigned base, int width,
                 int pad0, int upper)
{
    char tmp[24];
    int n = 0;
    const char *dig = upper ? "0123456789ABCDEF" : "0123456789abcdef";
    if (v == 0) {
        tmp[n++] = '0';
    }
    while (v) {
        tmp[n++] = dig[v % base];
        v /= base;
    }
    while (n < width) {
        tmp[n++] = pad0 ? '0' : ' ';
    }
    for (int i = n - 1; i >= 0; i--) {
        if (pos < cap - 1) {
            out[pos] = tmp[i];
        }
        pos++;
    }
    return pos;
}

int vsnprintf(char *buf, size_t n, const char *fmt, va_list ap)
{
    int cap = (int)n;
    int pos = 0;
    for (const char *p = fmt; *p; p++) {
        if (*p != '%') {
            if (pos < cap - 1) {
                buf[pos] = *p;
            }
            pos++;
            continue;
        }
        p++;
        int pad0 = 0, width = 0, lng = 0;
        if (*p == '0') {
            pad0 = 1;
            p++;
        }
        while (*p >= '0' && *p <= '9') {
            width = width * 10 + (*p - '0');
            p++;
        }
        while (*p == 'l' || *p == 'z' || *p == 'h') {
            lng++;
            p++;
        }
        switch (*p) {
        case 'd':
        case 'i': {
            long long v = lng >= 2 ? va_arg(ap, long long) : (long long)va_arg(ap, int);
            if (v < 0) {
                if (pos < cap - 1) {
                    buf[pos] = '-';
                }
                pos++;
                v = -v;
            }
            pos = fmt_u(buf, cap, pos, (unsigned long long)v, 10, width, pad0, 0);
            break;
        }
        case 'u': {
            unsigned long long v = lng >= 2 ? va_arg(ap, unsigned long long)
                                            : (unsigned long long)va_arg(ap, unsigned int);
            pos = fmt_u(buf, cap, pos, v, 10, width, pad0, 0);
            break;
        }
        case 'x':
        case 'X': {
            unsigned long long v = lng >= 2 ? va_arg(ap, unsigned long long)
                                            : (unsigned long long)va_arg(ap, unsigned int);
            pos = fmt_u(buf, cap, pos, v, 16, width, pad0, *p == 'X');
            break;
        }
        case 'p': {
            unsigned long v = (unsigned long)va_arg(ap, void *);
            if (pos < cap - 1) {
                buf[pos] = '0';
            }
            pos++;
            if (pos < cap - 1) {
                buf[pos] = 'x';
            }
            pos++;
            pos = fmt_u(buf, cap, pos, v, 16, 8, 1, 0);
            break;
        }
        case 'c': {
            char c = (char)va_arg(ap, int);
            if (pos < cap - 1) {
                buf[pos] = c;
            }
            pos++;
            break;
        }
        case 's': {
            const char *s = va_arg(ap, const char *);
            if (!s) {
                s = "(null)";
            }
            while (*s) {
                if (pos < cap - 1) {
                    buf[pos] = *s;
                }
                pos++;
                s++;
            }
            break;
        }
        case '%': {
            if (pos < cap - 1) {
                buf[pos] = '%';
            }
            pos++;
            break;
        }
        case 0:
            p--;
            break;
        default: {
            if (pos < cap - 1) {
                buf[pos] = '%';
            }
            pos++;
            if (pos < cap - 1) {
                buf[pos] = *p;
            }
            pos++;
            break;
        }
        }
    }
    if (cap > 0) {
        buf[pos < cap - 1 ? pos : cap - 1] = 0;
    }
    return pos;
}

int snprintf(char *buf, size_t n, const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int r = vsnprintf(buf, n, fmt, ap);
    va_end(ap);
    return r;
}

int vsprintf(char *buf, const char *fmt, va_list ap) { return vsnprintf(buf, 4096, fmt, ap); }

int sprintf(char *buf, const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int r = vsnprintf(buf, 4096, fmt, ap);
    va_end(ap);
    return r;
}

int vprintf(const char *fmt, va_list ap)
{
    char buf[512];
    int n = vsnprintf(buf, sizeof buf, fmt, ap);
    uart_raw(buf, n < (int)sizeof buf ? n : (int)sizeof buf - 1);
    return n;
}

int printf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int r = vprintf(fmt, ap);
    va_end(ap);
    return r;
}

int puts(const char *s)
{
    int n = 0;
    while (s[n]) {
        n++;
    }
    uart_raw(s, n);
    uart_raw("\n", 1);
    return n;
}

int fputs(const char *s, void *f)
{
    (void)f;
    return puts(s);
}

int putchar(int c)
{
    char ch = (char)c;
    uart_raw(&ch, 1);
    return c;
}

int fputc(int c, void *f)
{
    (void)f;
    return putchar(c);
}

int fflush(void *f)
{
    (void)f;
    return 0;
}

int fprintf(void *f, const char *fmt, ...)
{
    (void)f;
    char buf[512];
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    uart_raw(buf, n < (int)sizeof buf ? n : (int)sizeof buf - 1);
    return n;
}

// ── <stdio.h> 的 FILE 面：IDF 的 newlib 适配层只需要一个非空指针
struct zl_fake_file {
    int unused;
};
static struct zl_fake_file s_stdin, s_stdout, s_stderr;
void *const stdin = &s_stdin;
void *const stdout = &s_stdout;
void *const stderr = &s_stderr;

void *fopen(const char *path, const char *mode)
{
    (void)path;
    (void)mode;
    return 0;
}

int fclose(void *f)
{
    (void)f;
    return 0;
}

int __swsetup_r(void *r, void *f)
{
    (void)r;
    (void)f;
    return 0;
}

void _cleanup_r(void *r) { (void)r; }

void _reclaim_reent(void *r) { (void)r; }

char **environ = 0;

int *__errno(void)
{
    static int e;
    return &e;
}

int *__errno_location(void) { return __errno(); }

char *strerror_r(int err, char *buf, unsigned long n)
{
    (void)err;
    (void)n;
    const char *s = "err";
    char *d = buf;
    while (*s) {
        *d++ = *s++;
    }
    *d = 0;
    return buf;
}

// ── 时间：**未接真实时间**（零时间；时间同步不在本轮范围）
int gettimeofday(void *tv, void *tz)
{
    (void)tv;
    (void)tz;
    return 0;
}

struct zl_tm {
    int tm_sec, tm_min, tm_hour, tm_mday, tm_mon, tm_year, tm_wday, tm_yday, tm_isdst;
};

void *localtime_r(const long long *t, struct zl_tm *out)
{
    (void)t;
    out->tm_sec = out->tm_min = out->tm_hour = 0;
    out->tm_mday = 0;
    out->tm_mon = out->tm_year = out->tm_wday = out->tm_yday = out->tm_isdst = 0;
    return out;
}

// ── libgcc_eh / unwind：`-fno-exceptions` 下没有 C++ 异常要展开，这两个入口是空壳
void __register_frame_info(void *a, void *b)
{
    (void)a;
    (void)b;
}

void _Unwind_SetEnableExceptionFdeSorting(int v) { (void)v; }

// ── 两个"钩子/全局变量"形状的缺符号（判据仍是链接期的"未定义符号 == 0"）
//
// 1) `lwip_hook_ip6_input(pbuf*, netif*)`：lwIP 的**应用钩子**（`lwip/ip6.c` 会调用它，
//    官方 IDF 里由 `esp_wifi`/`esp_netif` 的某个编译单元提供）。本构建不用 IPv6 的
//    自定义处理 ⇒ 返回 `ERR_OK`(0) = "我不处理，交给默认路径"。
//    出处：lwip 的 `ip6_input` 对 `lwip_hook_ip6_input` 的调用与 `ERR_OK` 的取值（`err.h`）。
// 2) `mesh_sta_auth_expire_time`：`libmesh.a` 里的全局变量（ESP-MESH 的 STA 认证过期时间）。
//    本构建**不用 mesh**，它只是 `libesp_wifi.a` 的某个对象引用了它 —— 给一个 0 值，
//    行为 = "不过期"（mesh 未启动时该值无关）。这一点在 SOURCE 的「未验证」里记着。

int lwip_hook_ip6_input(void *pbuf, void *netif)
{
    (void)pbuf;
    (void)netif;
    return 0;  // ERR_OK
}

unsigned int mesh_sta_auth_expire_time = 0;
