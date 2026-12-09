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
// 输出通道：**芯片包提供的 `zl_console_write()`**（`packages/chip/espressif/esp32c6/
// registers.c`）。C6 这里**不直接写 UART 寄存器**：C6 的 `uart_reg.h` 没有入库，位域
// 未经核对；芯片包那条走的是 ROM 的 `uart_tx_one_char2`（地址见 `registers.h` 的出处表），
// 与 `dbg.println` 是同一条输出路径 —— 两处行为一致才谈得上"控制台"。

#include <stdint.h>
#include <stddef.h>
#include <stdarg.h>

// 芯片包的控制台钩子（`registers.c`：ROM 的 `uart_tx_one_char2`，逐字节阻塞到 TX FIFO）。
// 声明成 `extern` 而不是 include 芯片头：本文件是**跨芯片复用**的 libc 子集，不依赖
// 任何芯片头；钩子缺失就是链接期缺符号（点名，不静默）。
void zl_console_write(const char *s, unsigned n);

static void uart_raw(const char *s, int n)
{
    if (n > 0) {
        zl_console_write(s, (unsigned)n);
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
#ifdef ZL_LIBC_STAR_FORMAT
        /* `*` 宽度/精度（**只有定义了 `ZL_LIBC_STAR_FORMAT` 的构建**才编进来）。
         *
         * 为什么加：OpenThread 的日志前缀是 `"%.*s%s: "`（`ot::StringWriter::Append`，
         * 见 `libopenthread.a` 的 `string.cpp.obj`），而本引擎原来只认字面宽度 ⇒
         * `%.*s` 的精度实参被当成 `%s` 的指针（真板原文：`MTVAL=0x0000000e` 的
         * Load access fault，反查见 `examples/thread-c6/README.md` §4.1）。
         *
         * 为什么用宏门而不是无条件加：本文件是**所有** IDF 构建共用的，无条件改会让
         * WiFi / BLE / 802.15.4 / Zigbee 四个镜像的 `.text` 变化（本轮硬约束是它们
         * **逐字节不变**）。`zl build` 只在程序声明了 `Thread` 时给这个宏
         * （`crates/zl/src/main.rs`），所以别的构建预处理结果与改动前完全相同。 */
        int prec = -1;
        if (*p == '*') {
            width = va_arg(ap, int);
            if (width < 0) {
                width = -width;
            }
            p++;
        } else
#endif
        if (*p == '0') {
            pad0 = 1;
            p++;
        }
        while (*p >= '0' && *p <= '9') {
            width = width * 10 + (*p - '0');
            p++;
        }
#ifdef ZL_LIBC_STAR_FORMAT
        if (*p == '.') {
            p++;
            if (*p == '*') {
                prec = va_arg(ap, int);
                p++;
            } else {
                prec = 0;
                while (*p >= '0' && *p <= '9') {
                    prec = prec * 10 + (*p - '0');
                    p++;
                }
            }
        }
#endif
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
#ifdef ZL_LIBC_STAR_FORMAT
            /* `%.*s` 的精度：最多输出 prec 个字符（prec < 0 = 不限长，与 glibc 同义）。
             * 只有定义了 `ZL_LIBC_STAR_FORMAT` 的构建才走这里（见上面那段说明）。 */
            int k = 0;
            while (*s) {
                if (prec >= 0 && k >= prec) {
                    break;
                }
                k++;
                if (pos < cap - 1) {
                    buf[pos] = *s;
                }
                pos++;
                s++;
            }
#else
            while (*s) {
                if (pos < cap - 1) {
                    buf[pos] = *s;
                }
                pos++;
                s++;
            }
#endif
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

// ── sscanf：Bluedroid 需要的那一小撮（`%02x` / `%02x:%02x:…`）＋ 常用的整数与字符串转换 ──
//
// **为什么需要它**：`libbt.a` 里的 `bdaddr.c.obj`（把 NVS 里的 `"aa:bb:cc:dd:ee:ff"`
// 解析成 `esp_bd_addr_t`）与 `btc_config.c.obj`（用 `"%02x"` 读配置）引用了 `sscanf`；
// ROM 的 newlib 片段与这套预编译归档**都不提供**它 —— 判据是本轮 BLE 固件链接期
// 唯一的未定义符号就是它（`rust-lld: undefined symbol: sscanf`），不是凭印象加的。
//
// **实现了什么**：`%%`；`%d` `%i` `%u` `%x` `%X` `%o`（含 `h`/`hh`/`l`/`ll`/`z` 长度修饰
// 与**字段宽度** —— `%02x` 就是宽度 2）；`%s` / `%c`；格式串里的字面字符（如 `:`）逐个匹配；
// 空白按"跳过多余空白"处理。
//
// **没实现**（用了就停在那一项，返回已赋值的个数 —— **不假装解析成功**）：浮点
// （`%f`/`%e`/`%g`）、扫描集（`%[...]`）、`%p`、`%n`。本构建的调用方都不用它们。
static int zl_isspace_(char c)
{
    return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\f' || c == '\v';
}

static const char *zl_skip_ws_(const char *s)
{
    while (*s && zl_isspace_(*s)) {
        s++;
    }
    return s;
}

// 解析一个整数字段（可带符号）。返回**吃掉的字节数**（0 = 没解析到，调用方据此失败）。
static int zl_scan_uint_(const char *s0, unsigned base, int width, unsigned long long *out)
{
    const char *s = s0;
    int neg = 0;
    if (*s == '+' || *s == '-') {
        neg = (*s == '-');
        s++;
    }
    if (base == 0) {
        // `%i` 的口径：0x 前缀 ⇒ 十六进制，0 前缀 ⇒ 八进制，否则十进制
        if (s[0] == '0' && (s[1] == 'x' || s[1] == 'X')) {
            base = 16;
            s += 2;
        } else if (s[0] == '0') {
            base = 8;
        } else {
            base = 10;
        }
    } else if (base == 16 && s[0] == '0' && (s[1] == 'x' || s[1] == 'X')) {
        s += 2;
    }
    unsigned long long v = 0;
    int n = 0;
    while (*s && (width == 0 || n < width)) {
        char c = *s;
        unsigned d;
        if (c >= '0' && c <= '9') {
            d = (unsigned)(c - '0');
        } else if (c >= 'a' && c <= 'f') {
            d = (unsigned)(c - 'a' + 10);
        } else if (c >= 'A' && c <= 'F') {
            d = (unsigned)(c - 'A' + 10);
        } else {
            break;
        }
        if (d >= base) {
            break;
        }
        v = v * base + d;
        s++;
        n++;
    }
    if (n == 0) {
        return 0;
    }
    *out = neg ? (unsigned long long)(0ULL - v) : v;
    return (int)(s - s0);
}

int vsscanf(const char *s, const char *fmt, va_list ap)
{
    int assigned = 0;
    while (*fmt) {
        if (zl_isspace_(*fmt)) {
            s = zl_skip_ws_(s);
            fmt++;
            continue;
        }
        if (*fmt != '%') {
            if (*s != *fmt) {
                break;
            }
            s++;
            fmt++;
            continue;
        }
        fmt++; // 吃掉 '%'
        if (*fmt == '%') {
            if (*s != '%') {
                break;
            }
            s++;
            fmt++;
            continue;
        }
        int width = 0;
        while (*fmt >= '0' && *fmt <= '9') {
            width = width * 10 + (*fmt - '0');
            fmt++;
        }
        // 长度修饰：0 = int，1 = long，2 = long long，3 = short，4 = char，5 = size_t
        int len = 0;
        if (*fmt == 'h') {
            len = 3;
            fmt++;
            if (*fmt == 'h') {
                len = 4;
                fmt++;
            }
        } else if (*fmt == 'l') {
            len = 1;
            fmt++;
            if (*fmt == 'l') {
                len = 2;
                fmt++;
            }
        } else if (*fmt == 'z') {
            len = 5;
            fmt++;
        }
        char conv = *fmt;
        if (conv == 0) {
            break;
        }
        fmt++;
        if (conv == 'd' || conv == 'i' || conv == 'u' || conv == 'x' || conv == 'X' || conv == 'o') {
            s = zl_skip_ws_(s);
            unsigned base = (conv == 'x' || conv == 'X') ? 16u : (conv == 'o' ? 8u : (conv == 'i' ? 0u : 10u));
            unsigned long long v = 0;
            int used = zl_scan_uint_(s, base, width, &v);
            if (used == 0) {
                break;
            }
            s += used;
            if (conv == 'd' || conv == 'i') {
                switch (len) {
                case 4: *(signed char *)va_arg(ap, int *) = (signed char)v; break;
                case 3: *(short *)va_arg(ap, int *) = (short)v; break;
                case 2: *(long long *)va_arg(ap, long long *) = (long long)v; break;
                case 1: *(long *)va_arg(ap, long *) = (long)v; break;
                case 5: *(long *)va_arg(ap, long *) = (long)v; break; // riscv32：size_t 与 long 同宽
                default: *(int *)va_arg(ap, int *) = (int)v; break;
                }
            } else {
                switch (len) {
                case 4: *(unsigned char *)va_arg(ap, unsigned *) = (unsigned char)v; break;
                case 3: *(unsigned short *)va_arg(ap, unsigned *) = (unsigned short)v; break;
                case 2: *(unsigned long long *)va_arg(ap, unsigned long long *) = v; break;
                case 1: *(unsigned long *)va_arg(ap, unsigned long *) = (unsigned long)v; break;
                case 5: *(unsigned long *)va_arg(ap, unsigned long *) = (unsigned long)v; break;
                default: *(unsigned *)va_arg(ap, unsigned *) = (unsigned)v; break;
                }
            }
            assigned++;
        } else if (conv == 's') {
            s = zl_skip_ws_(s);
            char *dst = va_arg(ap, char *);
            int n = 0;
            while (*s && !zl_isspace_(*s) && (width == 0 || n < width)) {
                dst[n++] = *s++;
            }
            if (n == 0) {
                break;
            }
            dst[n] = '\0';
            assigned++;
        } else if (conv == 'c') {
            char *dst = va_arg(ap, char *);
            int n = (width > 0) ? width : 1;
            int i = 0;
            for (; i < n && *s; i++) {
                dst[i] = *s++;
            }
            if (i == 0) {
                break;
            }
            assigned++;
        } else {
            // 没实现的转换（`%f` / `%[` / `%p` / …）：**停在这里**，返回已经赋值的个数。
            break;
        }
    }
    return assigned;
}

int sscanf(const char *s, const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int r = vsscanf(s, fmt, ap);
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

// ── libm 的**一个**符号：`floor` ───────────────────────────────────────────────
//
// 谁引用它：`libpp.a` 的 `if_hwctrl.o`（`ic_set_he_rts_threshold_bytes_tab`）——
// 预编译的射频协议栈用了 `floor()`。C3 的那套归档里没有这条引用，C6 有（同一份
// esp-idf 版本、不同的射频代码）。
// 为什么由这里补：本构建**没有 newlib / libm**（见 SOURCE 的「未接入」），而 ROM 的
// libgcc 片段（`esp32c6.rom.libgcc.ld:50/59`）有 `__fixdfdi` / `__floatdidf`，
// 足够实现 floor 的语义（向负无穷取整）。
// **只实现 floor**：真要用别的 libm 函数，链接期会点名缺符号（不静默返回 0）。
double floor(double x)
{
    long long i = (long long)x;
    double d = (double)i;
    return (d == x || x >= 0.0) ? d : d - 1.0;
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
