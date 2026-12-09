/* zl_rt_softdiv.c —— **软件整数除法/取余**（S19 ② + S19b）。
 *
 * 只在「目标没有硬件除法」时编进真机档（判据是指令集包的 `hw_divide` 事实，
 * 见 spec/packages.md §4.2 与 crates/zl-rt/src/lib.rs 的 `RuntimeFiles`）。
 *
 * ## 两套符号名（两个架构的 ABI 不一样）
 *
 * - **通用名**（RISC-V，以及 LLVM 后端的默认 libcall 名）：
 *   `__udivsi3` / `__umodsi3` / `__divsi3` / `__modsi3`（都是 32 位）。
 * - **Arm EABI（AEABI）**：`__aeabi_uidiv` / `__aeabi_uidivmod` /
 *   `__aeabi_idiv` / `__aeabi_idivmod` / `__aeabi_uldivmod` / `__aeabi_ldivmod`。
 *   哪些真的会被拉出来是**实测**的（clang --target=thumbv6m-none-eabi -mcpu=cortex-m0）：
 *   `-O0` 下 `a / b`、`a % b` 是 `__aeabi_uidiv` + `__aeabi_uidivmod`（有符号同理），
 *   64 位是 `__aeabi_uldivmod` / `__aeabi_ldivmod`；`-O2` 下只剩 `*divmod` 四个。
 *
 * 其中四个 `*divmod` 的返回约定**不是** C 的结构体返回：AAPCS 会把 8 字节的结构体
 * 放在内存里、用 r0 传隐藏指针（实测：clang 给 `struct {u32,u32} f(u32,u32)`
 * 生成的正是 sret）。AEABI 规定它们把**商与余数放在寄存器里**：
 *   `__aeabi_uidivmod` / `__aeabi_idivmod`：商 → r0，余数 → r1；
 *   `__aeabi_uldivmod` / `__aeabi_ldivmod`：商 → r0:r1，余数 → r2:r3。
 * C 里写不出这个约定，所以这四个入口用**内联汇编**包一层，算法仍然调用下面那些
 * 可移植的 C 核心（同一份算法在宿主上被真跑，见 crates/zl/tests/softdiv_runtime.rs）。
 *
 * ## 规则
 *
 * - **不许依赖 libgcc / compiler-rt / libc**：本文件自己实现算法（移位-减法），
 *   且**不出现** `/`、`%` 运算符（那会递归拉自己）。
 * - 符号是 **weak**：目标有硬件除法时本文件根本不会被编译；万一被编进来而链接里
 *   另有一份软除法实现（例如用户自己链 compiler-rt），以**强符号**为准，不冲突。
 * - 除数为 0 的语义**按仓库现状**：`zl_udiv_chk` 等运行时辅助在调用本函数**之前**
 *   就已经 `zl_panic`（除零/模零 → 停机）。本文件不做除零检查、不引入除零崩溃
 *   （裸机没有信号/异常，返回确定值即可）—— 直接调用本函数时除零返回
 *   `0xFFFFFFFF`（无符号，32/64 位同理）、有符号则商 `1` 且余数为被除数本身，
 *   与 ARM `SDIV`/`UDIV` 的除零行为同一套可断言的确定值。
 *
 * 算法是**长除法**（逐位试减），与 gcc/libgcc 的 `udivmodsi4` 同一思路；
 * 这里按本仓库的风格重写，并用**宿主真跑**的断言逐值核对
 * （`crates/zl/tests/softdiv_runtime.rs`：已知输入/输出对 + 边界值，以及
 * 「Arm 那几个 `__aeabi_*` 的机器码在仓库自带的 Thumb 解释器里真跑一遍」）。
 */

typedef unsigned int u32;
typedef int i32;
typedef unsigned long long u64;
typedef long long i64;

/* `__used`/`noinline`：这些函数不会被本文件调用（Arm 那几个是被汇编调用，
 * 编译器看不见），绝不能被优化掉或内联掉（真机档 `-O2` 下，未被引用的函数会被
 * 整个删掉）。这也是它们**不能是 static** 的原因：汇编里按名字引用。
 */
#if defined(__GNUC__) || defined(__clang__)
#define ZL_SD_USED __attribute__((used, noinline))
#define ZL_SD_WEAK __attribute__((weak))
#else
#define ZL_SD_USED
#define ZL_SD_WEAK
#endif

/* ── 32 位无符号核心：无符号长除法，同时给出商与余数 ──
 *
 * 逐位长除法：把被除数按位从高到低推进余数，每次「余数 >= 除数」就减一次并置商位。
 * 没有乘除法、没有查表、没有额外内存（ISR 安全、可重入）。
 */
ZL_SD_USED u32 zl_sd_udivmod(u32 num, u32 den, u32 *rem_out) {
  u32 quot = 0u;
  u32 rem = 0u;
  int bit = 32;
  while (bit-- > 0) {
    /* 余数左移一位，并把被除数的当前最高位补进来 */
    rem = (rem << 1) | (num >> 31);
    num <<= 1;
    quot <<= 1;
    if (rem >= den) {
      rem -= den;
      quot |= 1u;
    }
  }
  if (rem_out) {
    *rem_out = rem;
  }
  return quot;
}

/* ── 32 位有符号核心：C 的语义是**向零截断**，余数符号跟随被除数（与 ARM SDIV 一致）── */
ZL_SD_USED i32 zl_sd_idivmod(i32 num, i32 den, i32 *rem_out) {
  /* 取绝对值走无符号：`-INT32_MIN` 在有符号里是溢出（UB），按位取反加一才对 */
  u32 ua = (num < 0) ? (~(u32)num + 1u) : (u32)num;
  u32 ub = (den < 0) ? (~(u32)den + 1u) : (u32)den;
  /* 除数为 0：**不走符号逻辑**（否则 `-(udiv(|a|,0))` 会把 -1 翻成正数）。
   * 返回 1 = `udiv(|a|, 0)` 的确定值，与 `__udivsi3` 那条约定同一套。 */
  if (den == 0) {
    if (rem_out) {
      *rem_out = num;
    }
    return 1;
  }
  u32 rem = 0u;
  u32 quot = zl_sd_udivmod(ua, ub, &rem);
  /* 被除数与除数异号则商取负（用符号位比较，避免 a*b 溢出） */
  if ((num < 0) != (den < 0)) {
    quot = ~quot + 1u;
  }
  if (rem_out) {
    /* 余数符号跟随**被除数** */
    *rem_out = (num < 0) ? (i32)(~rem + 1u) : (i32)rem;
  }
  return (i32)quot;
}

/* ── 64 位核心（`__aeabi_uldivmod` / `__aeabi_ldivmod` 用；只做 32 位运算，不拉别的符号）── */
ZL_SD_USED u64 zl_sd_uldivmod(u64 num, u64 den, u64 *rem_out) {
  u64 quot = 0u;
  u64 rem = 0u;
  int bit = 64;
  while (bit-- > 0) {
    rem = (rem << 1) | (num >> 63);
    num <<= 1;
    quot <<= 1;
    if (rem >= den) {
      rem -= den;
      quot |= 1u;
    }
  }
  if (rem_out) {
    *rem_out = rem;
  }
  return quot;
}

ZL_SD_USED i64 zl_sd_ldivmod(i64 num, i64 den, i64 *rem_out) {
  u64 ua = (num < 0) ? (~(u64)num + 1u) : (u64)num;
  u64 ub = (den < 0) ? (~(u64)den + 1u) : (u64)den;
  if (den == 0) {
    if (rem_out) {
      *rem_out = num;
    }
    return 1;
  }
  u64 rem = 0u;
  u64 quot = zl_sd_uldivmod(ua, ub, &rem);
  if ((num < 0) != (den < 0)) {
    quot = ~quot + 1u;
  }
  if (rem_out) {
    *rem_out = (num < 0) ? (i64)(~rem + 1u) : (i64)rem;
  }
  return (i64)quot;
}

/* ── 通用名（RISC-V 的 libcall 名；Arm 上也留着，虽不被引用但 weak 且体积很小）── */
ZL_SD_USED u32 __udivsi3(u32 a, u32 b) ZL_SD_WEAK;
ZL_SD_USED u32 __udivsi3(u32 a, u32 b) {
  /* 除以 0：不在这里报错（`zl_udiv_chk` 已经拦下了），给确定值而不是未定义行为 */
  if (b == 0u) {
    return 0xFFFFFFFFu;
  }
  return zl_sd_udivmod(a, b, 0);
}

ZL_SD_USED u32 __umodsi3(u32 a, u32 b) ZL_SD_WEAK;
ZL_SD_USED u32 __umodsi3(u32 a, u32 b) {
  u32 rem = 0u;
  if (b == 0u) {
    return a; /* x % 0：确定值（余数就是被除数本身），见文件头 */
  }
  (void)zl_sd_udivmod(a, b, &rem);
  return rem;
}

ZL_SD_USED i32 __divsi3(i32 a, i32 b) ZL_SD_WEAK;
ZL_SD_USED i32 __divsi3(i32 a, i32 b) { return zl_sd_idivmod(a, b, 0); }

ZL_SD_USED i32 __modsi3(i32 a, i32 b) ZL_SD_WEAK;
ZL_SD_USED i32 __modsi3(i32 a, i32 b) {
  i32 rem = 0;
  (void)zl_sd_idivmod(a, b, &rem);
  return rem;
}

/* ── 64 位除法/取余的**检查版**入口（cgen 对 `u64`/`i64` 的 `/`、`%` 就发这四个）──
 *
 * 为什么在软除法文件里：`u64 / u64` 在**任何** Cortex-M / RV32 上都没有硬件指令
 *（M3/M4/M33/M55 的 `UDIV`/`SDIV` 都只做 32 位），clang 只会降级成
 * `__aeabi_uldivmod` / `__aeabi_ldivmod`（Arm）或 `__udivdi3` / `__divdi3`（RISC-V）。
 * 那两个入口本来就是本文件提供的，所以"64 位除法可用"与"本文件被编进构建"是同一件事
 * —— 也就是说：**这一档不看 `hw_divide`**（见 `zl_rt::SoftDivPlan::of` 的文档）。
 *
 * 除零/模零与 `INT64_MIN / -1` 由**这四个入口**自己判（它们是 cgen 直接发的调用点，
 * 不是 libcall 名，所以没有别人替它们拦）；除零调 `zl_panic`。上面那四个 libcall 名
 *（`__udivsi3` 等）则保持"给确定值、不报错"的既有约定。
 */

/* 除零/模零时**只停机不打印**：本文件不 include 任何头（见文件头），所以 `zl_panic`
 * 在这里是一个 **weak 的兜底实现** —— 真机档链接时，运行时那份**强**符号会顶掉它，
 * 行为与 32 位那四个入口完全一致（`zl_rt_bare.c` 的 `zl_panic` 是 `for(;;) nop`）。
 * 之所以要有这个兜底：把本文件单独编出来做断言（宿主测试台 / Thumb 解释器）时，
 * 我们不希望为了一个"根本不会走到"的分支去凑一个 `zl_panic` 桩 —— 那会让
 * "被测对象就是真机档编的那份源码"这件事变得含糊。 */
#if defined(__GNUC__) || defined(__clang__)
__attribute__((weak)) void zl_panic(const char *msg);
__attribute__((weak)) void zl_panic(const char *msg) {
  (void)msg;
  for (;;) {
    __asm__ volatile("nop");
  }
}
#else
void zl_panic(const char *msg);
void zl_panic(const char *msg) {
  (void)msg;
  for (;;) {
  }
}
#endif

ZL_SD_USED u64 zl_udiv64_chk(u64 a, u64 b) {
  if (b == 0ull) {
    zl_panic("除零");
  }
  return zl_sd_uldivmod(a, b, 0);
}

ZL_SD_USED u64 zl_urem64_chk(u64 a, u64 b) {
  u64 rem = 0ull;
  if (b == 0ull) {
    zl_panic("模零");
  }
  (void)zl_sd_uldivmod(a, b, &rem);
  return rem;
}

/* `INT64_MIN` 宏来自 <stdint.h>，而本文件**不许** include 任何头（见文件头），
 * 所以按位写出它：`0x8000000000000000`（2 的补码里唯一那个"绝对值溢出"的值）。 */
#define ZL_SD_I64_MIN ((i64)0x8000000000000000ll)

ZL_SD_USED i64 zl_sdiv64_chk(i64 a, i64 b) {
  if (b == 0ll) {
    zl_panic("除零");
  }
  if (b == -1ll && a == ZL_SD_I64_MIN) {
    return ZL_SD_I64_MIN; /* ARM SDIV 的回绕结果，与宿主档一致 */
  }
  return zl_sd_ldivmod(a, b, 0);
}

ZL_SD_USED i64 zl_srem64_chk(i64 a, i64 b) {
  i64 rem = 0ll;
  if (b == 0ll) {
    zl_panic("模零");
  }
  if (b == -1ll && a == ZL_SD_I64_MIN) {
    return 0ll; /* 与 sdiv 的回绕配套：a - (a/b)*b = 0 */
  }
  (void)zl_sd_ldivmod(a, b, &rem);
  return rem;
}

/* ── Arm EABI 入口（只在 Arm 上定义：别的架构没有这套名字，定义它们只是噪音）──
 *
 * 单寄存器返回的两个（`uidiv`/`idiv`）普通 C 就能对上 ABI（结果在 r0）。
 */
#if defined(__arm__)

ZL_SD_USED u32 __aeabi_uidiv(u32 a, u32 b) ZL_SD_WEAK;
ZL_SD_USED u32 __aeabi_uidiv(u32 a, u32 b) { return __udivsi3(a, b); }

ZL_SD_USED i32 __aeabi_idiv(i32 a, i32 b) ZL_SD_WEAK;
ZL_SD_USED i32 __aeabi_idiv(i32 a, i32 b) { return __divsi3(a, b); }

/* 四个 `*divmod`：商与余数走寄存器（见文件头），C 写不出来，只能包一层汇编。
 * 算法全部在 C 核心里（上面那些），这里只做「把返回值摆到 AEABI 规定的寄存器」
 * 这一件事 —— 汇编里没有任何算术。
 *
 * 目标一律是 Thumb（本仓库的 Arm 全是 Cortex-M），所以这两段汇编按 Thumb 写；
 * 万一哪天要 ARM 状态，这两条宏要各写一份（现在没有这个目标，不预先声明支持）。
 */
#if defined(__thumb__)

/* 32 位：`core(u32 num, u32 den, u32 *rem)` → r0 = 商，*rem = 余数。
 * 进：r0 = 被除数，r1 = 除数；出：r0 = 商，r1 = 余数。 */
#define ZL_SD_AEABI_DIVMOD32(name, core) \
  __asm__(".syntax unified\n\t"          \
          ".section .text." #name ",\"ax\",%progbits\n\t" \
          ".align 2\n\t"                 \
          ".weak " #name "\n\t"          \
          ".type " #name ", %function\n\t" \
          ".thumb_func\n\t"              \
          #name ":\n\t"                  \
          "push {r4, lr}\n\t"            \
          "sub sp, #8\n\t"               \
          "mov r2, sp\n\t"               \
          "bl " #core "\n\t"             \
          "ldr r1, [sp]\n\t"             \
          "add sp, #8\n\t"               \
          "pop {r4, pc}\n\t"             \
          ".size " #name ", .-" #name "\n\t");

/* 64 位：`core(u64 num, u64 den, u64 *rem)` —— 前两个参数吃满 r0–r3，
 * 第三个参数（指针）按 AAPCS 落在**栈上** [sp]，所以要先给它腾出槽位。
 * 进：r0:r1 = 被除数，r2:r3 = 除数；出：r0:r1 = 商，r2:r3 = 余数。 */
#define ZL_SD_AEABI_DIVMOD64(name, core) \
  __asm__(".syntax unified\n\t"          \
          ".section .text." #name ",\"ax\",%progbits\n\t" \
          ".align 2\n\t"                 \
          ".weak " #name "\n\t"          \
          ".type " #name ", %function\n\t" \
          ".thumb_func\n\t"              \
          #name ":\n\t"                  \
          "push {r4, lr}\n\t"            \
          "sub sp, #16\n\t"              \
          "add r4, sp, #8\n\t"           \
          "str r4, [sp]\n\t"             \
          "bl " #core "\n\t"             \
          "ldr r2, [sp, #8]\n\t"         \
          "ldr r3, [sp, #12]\n\t"        \
          "add sp, #16\n\t"              \
          "pop {r4, pc}\n\t"             \
          ".size " #name ", .-" #name "\n\t");

ZL_SD_AEABI_DIVMOD32(__aeabi_uidivmod, zl_sd_udivmod)
ZL_SD_AEABI_DIVMOD32(__aeabi_idivmod, zl_sd_idivmod)
ZL_SD_AEABI_DIVMOD64(__aeabi_uldivmod, zl_sd_uldivmod)
ZL_SD_AEABI_DIVMOD64(__aeabi_ldivmod, zl_sd_ldivmod)

#endif /* __thumb__ */
#endif /* __arm__ */
