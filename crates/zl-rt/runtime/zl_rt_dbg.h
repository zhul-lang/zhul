/* zl_rt_dbg.h —— 调试打印（`dbg.println` / `dbg.print_hex` / `dbg.dropped`）的**唯一实现**。
 *
 * 为什么是一个被两档运行时 `#include` 的头文件、而不是两份实现：
 * 拼接、定宽十六进制、行缓冲、有界超时与丢弃计数**在两档里必须逐字同义** ——
 * 写成两份就是「同一逻辑写两处」（docs/15 S1 的教训：改一处漏一处只是时间问题）。
 * 每档只提供两个**档位原语**（声明见 `zl_rt.h`）：
 *
 *   bool zl_dbg_sink_ready(int h);                    // 现在能不能交出去
 *   void zl_dbg_sink_write(int h, const u8 *p, u32 n); // 真交出去
 *
 * 宿主档与真机档的 `zl_rt_host.c` / `zl_rt_bare.c` 各自实现这两个原语，然后在文件末尾
 * `#include "zl_rt_dbg.h"` —— 于是**每档恰好定义一份**这些符号（生成代码按名字调用它们）。
 *
 * 语义（spec/stdlib.md §2.5）：
 *  · 行结束符 `\r\n`；
 *  · 写路径**有界超时**：最多 `ZL_DBG_TX_TRIES` 轮，到点丢**整行** + 计数（绝不阻塞主循环）；
 *  · 行缓冲溢出（> `ZL_DBG_LINE_MAX`）同样丢整行 + 计数（**不静默截断**）；
 *  · 空行（一个实参都没有）不发 —— `zl_dbg_end` 在没有内容时直接返回。
 */
#ifndef ZL_DBG_IMPL_INCLUDED
#define ZL_DBG_IMPL_INCLUDED

/* **只有用到 `dbg.*` 的程序才编这段**（`zl build` 按 MIR 事实发 `-DZL_HAS_DBG=1`，
 * 见 `zl_mir::Program::uses_dbg`）。理由：下面这些是**静态 RAM**，而 release 档
 * `dbg.*` 已被整段剔除 —— 那种产物里连这几个字节都不该有（CH32V003 只有 2 KB RAM）。
 * 没打开却调用了这里的东西 ⇒ C 侧"未声明的函数"，**链接期/编译期就报**，不静默。 */
#ifdef ZL_HAS_DBG

/* 丢弃计数按句柄记（`dbg.dropped()` 按句柄取值）。上限与其余外设表一致：32。
 * 计数用 **u16 且饱和**（65535 行足够定位问题，省一半 RAM）。 */
#define ZL_DBG_MAX_HANDLE 32

static u8 zl_dbg_buf[ZL_DBG_LINE_MAX];
static u32 zl_dbg_len;
static int zl_dbg_line_handle = -1;
static bool zl_dbg_overflow;
static u16 zl_dbg_dropped_count[ZL_DBG_MAX_HANDLE];

/* 开始一行（句柄变了就把上一行的残留丢掉 —— 上一行没 `end` 说明程序写错了，
 * 这里不许把它悄悄并到下一行里）。 */
static void zl_dbg_begin(int h) {
  if (zl_dbg_line_handle != h) {
    zl_dbg_line_handle = h;
    zl_dbg_len = 0;
    zl_dbg_overflow = false;
  }
}

/* 追加一个字节；溢出只**标记**（整行最终丢弃），返回是否还装得下。 */
static bool zl_dbg_put(u8 b) {
  if (zl_dbg_len >= ZL_DBG_LINE_MAX) {
    zl_dbg_overflow = true;
    return false;
  }
  zl_dbg_buf[zl_dbg_len++] = b;
  return true;
}

static void zl_dbg_drop(int h) {
  if (h >= 0 && h < ZL_DBG_MAX_HANDLE) {
    if (zl_dbg_dropped_count[h] != 0xFFFFu) {
      zl_dbg_dropped_count[h]++; /* 饱和（不静默回绕） */
    }
  }
  zl_dbg_len = 0;
  zl_dbg_overflow = false;
  zl_dbg_line_handle = -1;
}

/* 写路径：**有界**等待发送方就绪；到点丢整行 + 计数，绝不无限等。
 * 这里就是"没有接收方时主循环不卡"的全部实现。 */
static void zl_dbg_flush(int h) {
  u32 tries = ZL_DBG_TX_TRIES;
  while (!zl_dbg_sink_ready(h)) {
    if (tries == 0u) {
      zl_dbg_drop(h);
      return;
    }
    tries--;
  }
  zl_dbg_sink_write(h, zl_dbg_buf, zl_dbg_len);
  zl_dbg_len = 0;
  zl_dbg_overflow = false;
  zl_dbg_line_handle = -1;
}

void zl_dbg_str(int h, const char *s) {
  zl_dbg_begin(h);
  if (s == 0) {
    return;
  }
  for (const char *p = s; *p != '\0'; p++) {
    zl_dbg_put((u8)*p);
  }
}

/* **带长度**的逐字节输出：生成代码里的字符串字面量走这条（转义已在编译期解码，cgen 把
 * 每个字节重新编码成三位八进制）。为什么不复用 `zl_dbg_str`：C 字符串以 `\0` 终止，
 * 标签里出现 `"\0"` 就会**静默截断**（后面的内容少输出），与本运行时"不静默截断"的
 * 承诺冲突；长度由 cgen 从解码后的字节数直接给出。 */
void zl_dbg_bytes(int h, const u8 *p, u32 n) {
  zl_dbg_begin(h);
  if (p == 0) {
    return;
  }
  for (u32 i = 0; i < n; i++) {
    zl_dbg_put(p[i]);
  }
}

void zl_dbg_u64(int h, u64 v) {
  zl_dbg_begin(h);
  u8 tmp[20];
  int n = 0;
  do {
    tmp[n++] = (u8)('0' + (u8)(v % 10u));
    v /= 10u;
  } while (v != 0u);
  for (int i = n - 1; i >= 0; i--) {
    zl_dbg_put(tmp[i]);
  }
}

void zl_dbg_i64(int h, i64 v) {
  zl_dbg_begin(h);
  u64 mag;
  if (v < 0) {
    zl_dbg_put((u8)'-');
    /* 取绝对值：先取无符号再取反，`i64::MIN` 也不会溢出（同 C 的 `-(u64)v`） */
    mag = (u64)0 - (u64)v;
  } else {
    mag = (u64)v;
  }
  u8 tmp[20];
  int n = 0;
  do {
    tmp[n++] = (u8)('0' + (u8)(mag % 10u));
    mag /= 10u;
  } while (mag != 0u);
  for (int i = n - 1; i >= 0; i--) {
    zl_dbg_put(tmp[i]);
  }
}

void zl_dbg_bool(int h, int v) {
  zl_dbg_begin(h);
  zl_dbg_str(h, v ? "true" : "false");
}

void zl_dbg_hex(int h, u64 v, int digits) {
  zl_dbg_begin(h);
  if (digits <= 0) {
    digits = 8;
  }
  if (digits > 16) {
    digits = 16;
  }
  zl_dbg_put((u8)'0');
  zl_dbg_put((u8)'x');
  for (int i = digits - 1; i >= 0; i--) {
    u8 nib = (u8)((v >> (u32)(i * 4)) & 0xFu);
    zl_dbg_put((u8)(nib < 10u ? ('0' + nib) : ('a' + (nib - 10u))));
  }
}

void zl_dbg_end(int h) {
  if (h < 0 || h >= ZL_DBG_MAX_HANDLE) {
    zl_panic("dbg 句柄越界");
  }
  if (zl_dbg_line_handle != h || (zl_dbg_len == 0u && !zl_dbg_overflow)) {
    /* 这一行什么都没写：**不凭空发一个空行**（只补一次 `end` 不算输出） */
    if (zl_dbg_overflow) {
      zl_dbg_drop(h);
    }
    return;
  }
  if (zl_dbg_overflow || !zl_dbg_put((u8)'\r') || !zl_dbg_put((u8)'\n')) {
    zl_dbg_drop(h);
    return;
  }
  zl_dbg_flush(h);
}

u32 zl_dbg_dropped(int h) {
  return (h >= 0 && h < ZL_DBG_MAX_HANDLE) ? (u32)zl_dbg_dropped_count[h] : 0u;
}

#endif /* ZL_HAS_DBG */

#endif /* ZL_DBG_IMPL_INCLUDED */
