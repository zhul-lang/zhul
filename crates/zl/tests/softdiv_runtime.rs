//! **软除法运行时**（S19 ②③ + S19b）：正确性 + 端到端可用 + 缺能力时编译期点名。
//!
//! 为什么要有这组断言（这几轮踩过的失败模式都由它挡住）：
//!
//! 1. **只断言"链接通过"是不够的**。`crates/zl-rt/runtime/zl_rt_softdiv.c` 里那个
//!    "移位-减法"长除法一旦写错（例如除数 1、最大 u32、除零边界），产物照样能链接、
//!    照样能烧进 Flash —— 上板才算错。所以这里把**同一份 C 源码**用宿主的 `cc`
//!    编成一个可执行文件**真跑一遍**，对上万组输入逐值比对宿主的 `/`、`%`
//!    （含边界：0、1、最大 u32、除数为 1、整除、负数、INT32_MIN、除零）。
//!    `-fno-builtin` 是**必须**的：少了它，clang 会把这段长除法**识别成除法**
//!    再降级成对 `__udivsi3` 的调用 —— 在宿主上它悄悄链到 libSystem 的真实现，
//!    于是"被测对象"根本不是我们的代码（实测：本机 libSystem 导出 `__udivsi3`，
//!    撞名后我们那份弱符号被顶掉，而断言全绿）。现在符号用 `-D` 全部改名成
//!    `zl_test_*`，链接产物里那些名字就是**我们这份源码**。
//! 2. **只断言"编译通过"也是不够的**：`-nostdlib` 下漏掉软除法时，
//!    产物里会留 `undefined symbol`（而且是**弱**符号，某些链接器不报）。所以
//!    rv32ec 与 Arm 的那几条读回 ELF 的符号表，断言 `undefined` 为空。
//! 3. **Arm 的 `__aeabi_*` 有它自己的返回约定**（商与余数走寄存器，不是 C 的
//!    结构体返回），C 里写不出、宿主上也没法用 `-D` 测到那一层。所以这里把
//!    **clang 为 Cortex-M0 生成的机器码**（`zl_rt_softdiv.c` 的汇编入口 + 一个
//!    真的用 `/`、`%` 的 C 夹具）链成 ELF，交给仓库自带的 Thumb 解释器
//!    （`zl_arm::sim`）**逐条执行**，再对已知输入比对商与余数 —— ABI 对不对是
//!    跑出来的，不是看出来的。
//!
//! Arm 的 M0/M0+（`hw_divide = false`）在 S19b 之前**行为是坏的**：运行时自己的
//! 节拍重装值（`ZL_CLOCK_SYSCLK_HZ / hz`）就要软除法，而那一档没接它 ⇒ 链接期
//! `undefined symbol: __aeabi_uidiv`。现在两种架构都接上了同一份软除法源码；
//! 而"既没有硬件除法、架构又没有软除法运行时"的组合仍然是 `E9313`（判定函数
//! `SoftDivPlan::of` 的两种取值在下面与 `zl-rt` 的单测里都钉住）。

use std::path::PathBuf;
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn zl() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

/// 找一个**带 riscv32 后端**的 clang（与 `riscv_bare.rs` 同一策略：没有就跳过并说明原因）。
fn riscv_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang",
        "clang",
        "cc",
        "/usr/bin/clang",
    ] {
        let ok = Command::new(cand)
            .arg("--print-targets")
            .output()
            .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("riscv32"))
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

/// 找一个**带 Thumb 后端**的 clang（Arm 目标用系统 clang 就够）。
fn arm_clang() -> Option<String> {
    for cand in ["clang", "cc", "/usr/bin/clang"] {
        let ok = Command::new(cand)
            .arg("--print-targets")
            .output()
            .map(|o| {
                o.status.success()
                    && String::from_utf8_lossy(&o.stdout)
                        .lines()
                        .any(|l| l.trim_start().starts_with("thumb "))
            })
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

/// 软除法正确性的宿主测试台（C）。
///
/// 为什么用 **volatile 除数**：`udiv(7, 0)` 这种全常量会被 clang 在前端折成常量 0/1，
/// 于是"我们那份实现到底返回什么"根本没被测到（第一版就是这么漏过 `__divsi3` 的
/// 除零分支的）。把它读进 `volatile`，除法就只能在**运行期**发生。
///
/// 四个"核心"（`zl_sd_*divmod`）也要测：Arm 的 `__aeabi_*` 入口只是它们的汇编包装
/// （见下一条测试），算法本身在这里逐值对账。
const HARNESS: &str = r#"
#include <stdio.h>
#include <stdint.h>
typedef uint32_t u32;
typedef int32_t i32;
typedef uint64_t u64;
typedef int64_t i64;
/* `zl_rt_softdiv.c` 里那四个 64 位入口（`zl_*64_chk`）在**除零**时调 `zl_panic`。
 * 本测试台不会走到那条路（除零另有断言，走的是 libcall 名），但符号要在，
 * 否则这块目标文件根本链不上来 —— 我们是故意把整份源码编进来的（要测的就是它的字节）。 */
void zl_panic(const char *msg) { printf("PANIC %s\n", msg); }
extern u32 zl_test_udivsi3(u32, u32);
extern u32 zl_test_umodsi3(u32, u32);
extern i32 zl_test_divsi3(i32, i32);
extern i32 zl_test_modsi3(i32, i32);
extern u32 zl_test_core_udivmod(u32, u32, u32 *);
extern i32 zl_test_core_idivmod(i32, i32, i32 *);
extern u64 zl_test_core_uldivmod(u64, u64, u64 *);
extern i64 zl_test_core_ldivmod(i64, i64, i64 *);
static int checks = 0;
static int bad = 0;
static void chk(int ok, const char *what, long long a, long long b, long long got, long long want) {
  checks++;
  if (!ok) { bad++; printf("BAD %s a=%lld b=%lld got=%lld want=%lld\n", what, a, b, got, want); }
}
static void u(u32 a, u32 b) {
  chk(zl_test_udivsi3(a, b) == a / b, "udiv", a, b, zl_test_udivsi3(a, b), a / b);
  chk(zl_test_umodsi3(a, b) == a % b, "umod", a, b, zl_test_umodsi3(a, b), a % b);
  /* 恒等式：商 × 除数 + 余数 == 被除数；且余数 < 除数 */
  u32 q = zl_test_udivsi3(a, b), r = zl_test_umodsi3(a, b);
  chk(q * b + r == a, "identity", a, b, (long long)(q * b + r), a);
  chk(r < b, "rem_lt_den", a, b, r, b);
  /* 核心（Arm 那几个 `__aeabi_*` 包装的就是它）也必须逐值一致：
   * 返回值是**商**，第三个参数（`rem_out`）收到的是**余数** */
  u32 cr = 0;
  u32 cq = zl_test_core_udivmod(a, b, &cr);
  chk(cq == a / b, "core_udiv_q", a, b, cq, a / b);
  chk(cr == a % b, "core_udiv_r", a, b, cr, a % b);
  chk(cq * b + cr == a && cr < b, "core_udiv_identity", a, b, (long long)(cq * b + cr), a);
}
static void s(i32 a, i32 b) {
  i32 q = zl_test_divsi3(a, b), r = zl_test_modsi3(a, b);
  chk(q == a / b, "sdiv", a, b, q, a / b);
  chk(r == a % b, "smod", a, b, r, a % b);
  /* 有符号恒等式允许 |q*b| 触及 INT32_MIN 时溢出，跳过那一格 */
  if (!(a == INT32_MIN && b == -1)) {
    chk((int64_t)q * b + r == a, "sidentity", a, b, (long long)q * (long long)b + r, a);
  }
  /* 余数符号跟随被除数，且 |余数| < |除数| */
  if (r != 0) { chk((r < 0) == (a < 0), "srem_sign", a, b, r, a); }
  i32 cr = 0;
  i32 cq = zl_test_core_idivmod(a, b, &cr);
  chk(cq == a / b, "core_idiv_q", a, b, cq, a / b);
  chk(cr == a % b, "core_idiv_r", a, b, cr, a % b);
}
/* 64 位：Arm 的 `__aeabi_uldivmod`/`__aeabi_ldivmod` 就是这两个核心 + 一层汇编 */
static void u64c(u64 a, u64 b) {
  u64 r = 0;
  u64 q = zl_test_core_uldivmod(a, b, &r);
  chk(q == a / b, "core_u64div_q", (long long)a, (long long)b, (long long)q, (long long)(a / b));
  chk(r == a % b, "core_u64mod_r", (long long)a, (long long)b, (long long)r, (long long)(a % b));
  chk(q * b + r == a, "core_u64_identity", (long long)a, (long long)b, (long long)(q * b + r), (long long)a);
  chk(r < b, "core_u64_rem_lt_den", (long long)a, (long long)b, (long long)r, (long long)b);
}
static void i64c(i64 a, i64 b) {
  i64 r = 0;
  i64 q = zl_test_core_ldivmod(a, b, &r);
  chk(q == a / b, "core_i64div_q", (long long)a, (long long)b, (long long)q, (long long)(a / b));
  chk(r == a % b, "core_i64mod_r", (long long)a, (long long)b, (long long)r, (long long)(a % b));
  if (r != 0) {
    chk((r < 0) == (a < 0), "core_i64_rem_sign", (long long)a, (long long)b, (long long)r, (long long)a);
    /* |余数| < |除数|：用无符号比较，避免 |INT64_MIN| 取负的 UB */
    u64 ur = (r < 0) ? (~(u64)r + 1u) : (u64)r;
    u64 ub = (b < 0) ? (~(u64)b + 1u) : (u64)b;
    chk(ur < ub, "core_i64_rem_abs", (long long)a, (long long)b, (long long)ur, (long long)ub);
  }
}
int main(void) {
  u32 vals[] = {0u, 1u, 2u, 3u, 7u, 10u, 255u, 256u, 999u, 1000u, 1001u, 65535u, 65536u,
                123456789u, 305419896u, 2147483647u, 2147483648u, 4294967294u, 4294967295u};
  const int n = (int)(sizeof(vals) / sizeof(vals[0]));
  for (int i = 0; i < n; i++)
    for (int j = 0; j < n; j++)
      if (vals[j] != 0u) u(vals[i], vals[j]);
  /* 伪随机遍历（LCG，确定性）：2 万组，覆盖"长除法需要走满 32 位"的输入 */
  u32 x = 12345u;
  for (int k = 0; k < 20000; k++) {
    x = x * 1103515245u + 12345u;
    u32 a = x;
    x = x * 1103515245u + 12345u;
    volatile u32 b = x | 1u;
    u(a, b);
  }
  /* 除数为 1 / 被除数为 0 / 整除 */
  chk(zl_test_udivsi3(4294967295u, 1u) == 4294967295u, "udiv_by_1", 4294967295u, 1, zl_test_udivsi3(4294967295u, 1u), 4294967295u);
  chk(zl_test_umodsi3(4294967295u, 1u) == 0u, "umod_by_1", 4294967295u, 1, zl_test_umodsi3(4294967295u, 1u), 0);
  chk(zl_test_udivsi3(0u, 4294967295u) == 0u, "zero_div", 0, 4294967295u, zl_test_udivsi3(0u, 4294967295u), 0);
  chk(zl_test_umodsi3(305419896u, 8u) == 0u, "exact_rem", 305419896u, 8, zl_test_umodsi3(305419896u, 8u), 0);
  chk(zl_test_udivsi3(305419896u, 1000u) == 305419u, "known_quot", 305419896u, 1000, zl_test_udivsi3(305419896u, 1000u), 305419);
  chk(zl_test_umodsi3(305419896u, 1000u) == 896u, "known_rem", 305419896u, 1000, zl_test_umodsi3(305419896u, 1000u), 896);

  i32 svals[] = {0, 1, -1, 2, -2, 3, -3, 7, -7, 10, -10, 999, -999, 1000, -1000,
                 2147483647, -2147483647, -2147483648};
  const int m = (int)(sizeof(svals) / sizeof(svals[0]));
  for (int i = 0; i < m; i++)
    for (int j = 0; j < m; j++) {
      if (svals[j] == 0) continue;
      if (svals[i] == INT32_MIN && svals[j] == -1) continue; /* C 里也是 UB，跳过 */
      s(svals[i], svals[j]);
    }
  x = 999u;
  for (int k = 0; k < 20000; k++) {
    x = x * 1103515245u + 12345u;
    i32 a = (i32)x;
    x = x * 1103515245u + 12345u;
    volatile i32 b = (i32)(x | 1u);
    s(a, b);
  }

  /* 有符号边界与"余数符号跟随被除数"的定点值 */
  chk(zl_test_divsi3(-7, 3) == -2, "sdiv_neg_trunc", -7, 3, zl_test_divsi3(-7, 3), -2);
  chk(zl_test_modsi3(-7, 3) == -1, "smod_neg_sign", -7, 3, zl_test_modsi3(-7, 3), -1);
  chk(zl_test_modsi3(7, -3) == 1, "smod_pos_sign", 7, -3, zl_test_modsi3(7, -3), 1);
  chk(zl_test_divsi3(INT32_MIN, 1) == INT32_MIN, "sdiv_int_min", INT32_MIN, 1, zl_test_divsi3(INT32_MIN, 1), INT32_MIN);
  chk(zl_test_divsi3(INT32_MIN, -1) == INT32_MIN, "sdiv_int_min_wrap", INT32_MIN, -1, zl_test_divsi3(INT32_MIN, -1), INT32_MIN);
  chk(zl_test_modsi3(INT32_MIN, -1) == 0, "smod_int_min_wrap", INT32_MIN, -1, zl_test_modsi3(INT32_MIN, -1), 0);

  /* 64 位：边界 + 已知值 + 逐值对账 */
  u64 uvals[] = {0ull, 1ull, 3ull, 7ull, 1000ull, 1001ull, 4294967295ull, 4294967296ull,
                 1234567890123ull, 18446744073709551614ull, 18446744073709551615ull};
  const int un = (int)(sizeof(uvals) / sizeof(uvals[0]));
  for (int i = 0; i < un; i++)
    for (int j = 0; j < un; j++)
      if (uvals[j] != 0ull) u64c(uvals[i], uvals[j]);
  chk(zl_test_core_uldivmod(18446744073709551615ull, 1ull, 0) == 18446744073709551615ull,
      "u64_by_1", -1, 1, (long long)zl_test_core_uldivmod(18446744073709551615ull, 1ull, 0), -1);
  chk(zl_test_core_uldivmod(1234567890123ull, 1000ull, 0) == 1234567890ull,
      "u64_known", 1234567890123ll, 1000, (long long)zl_test_core_uldivmod(1234567890123ull, 1000ull, 0), 1234567890);
  i64 ivals[] = {0, 1, -1, 3, -3, 7, -7, 1000, -1000, 1234567890123ll, -1234567890123ll,
                 9223372036854775807ll, -9223372036854775807ll, -9223372036854775807ll - 1};
  const int in = (int)(sizeof(ivals) / sizeof(ivals[0]));
  for (int i = 0; i < in; i++)
    for (int j = 0; j < in; j++) {
      if (ivals[j] == 0) continue;
      if (ivals[i] == INT64_MIN && ivals[j] == -1) continue;
      i64c(ivals[i], ivals[j]);
    }

  /* 除数为 0：**按仓库现状**处理（`zl_udiv_chk` 在调用本函数之前就 panic 了），
   * 本函数只保证"确定值、不崩"。这里把确定值钉住（volatile ⇒ 运行期才发生，不崩才算过）。 */
  volatile u32 z = 0u;
  chk(zl_test_udivsi3(7u, z) == 4294967295u, "udiv_by_0", 7, 0, zl_test_udivsi3(7u, z), 4294967295u);
  chk(zl_test_umodsi3(7u, z) == 7u, "umod_by_0", 7, 0, zl_test_umodsi3(7u, z), 7);
  volatile i32 zs = 0;
  chk(zl_test_divsi3(7, zs) == 1, "sdiv_by_0", 7, 0, zl_test_divsi3(7, zs), 1);
  chk(zl_test_modsi3(-7, zs) == -7, "smod_by_0", -7, 0, zl_test_modsi3(-7, zs), -7);
  volatile u64 z64 = 0ull;
  chk(zl_test_core_uldivmod(7ull, z64, 0) == 18446744073709551615ull,
      "u64_by_0", 7, 0, (long long)zl_test_core_uldivmod(7ull, z64, 0), -1);
  chk(zl_test_core_ldivmod(-7ll, (i64)z64, 0) == 1, "i64_by_0", -7, 0,
      (long long)zl_test_core_ldivmod(-7ll, (i64)z64, 0), 1);

  printf("checks=%d bad=%d\n", checks, bad);
  return bad == 0 ? 0 : 1;
}
"#;

/// **在宿主上把软除法例程真跑一遍**（上位断言是"算法正确"，不是"能编过"）。
#[test]
fn soft_div_runtime_is_correct_on_the_host() {
    let root = workspace_root();
    let src = root.join("crates/zl-rt/runtime/zl_rt_softdiv.c");
    assert!(src.is_file(), "软除法源码不在：{}", src.display());
    let out = std::env::temp_dir().join("zl-softdiv-host");
    std::fs::create_dir_all(&out).expect("建临时目录");
    let harness = out.join("harness.c");
    std::fs::write(&harness, HARNESS).expect("写测试台");

    // 把约定符号**全部改名**：否则宿主上的 libSystem/libgcc 也导出 `__udivsi3`
    //（强符号），链接器会把我们的弱符号顶掉 —— 实测过，那样断言全绿而根本没测到本实现。
    // 四个核心也改名：改名生效本身有断言（下面 nm 那一段）。
    let obj = out.join("softdiv.o");
    let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let p = Command::new(&cc)
        .args([
            "-O2",
            "-fno-builtin", // 少了它，clang 会把长除法识别成除法再降级成 __udivsi3（自递归）
            "-std=gnu11",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-D__udivsi3=zl_test_udivsi3",
            "-D__umodsi3=zl_test_umodsi3",
            "-D__divsi3=zl_test_divsi3",
            "-D__modsi3=zl_test_modsi3",
            "-Dzl_sd_udivmod=zl_test_core_udivmod",
            "-Dzl_sd_idivmod=zl_test_core_idivmod",
            "-Dzl_sd_uldivmod=zl_test_core_uldivmod",
            "-Dzl_sd_ldivmod=zl_test_core_ldivmod",
            "-c",
        ])
        .arg(&src)
        .arg("-o")
        .arg(&obj)
        .output()
        .expect("运行 cc");
    assert!(
        p.status.success(),
        "软除法源码在 {cc} 下编不过：\n{}",
        String::from_utf8_lossy(&p.stderr)
    );
    // 名字真的改了（否则后面测的是别人家的实现）。
    // 这里**不能用 `zl_link::parse_elf`**：宿主目标文件是 Mach-O/COFF，不是 ELF
    //（真机档那几条断言才用 ELF 解析器）。问编译器自己的 `nm` 最实在。
    let nm = std::env::var("NM").unwrap_or_else(|_| "nm".to_string());
    let syms = Command::new(&nm)
        .arg(&obj)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    for want in [
        "__udivsi3",
        "__umodsi3",
        "__divsi3",
        "__modsi3",
        "zl_sd_udivmod",
        "zl_sd_idivmod",
        "zl_sd_uldivmod",
        "zl_sd_ldivmod",
    ] {
        assert!(
            !syms.contains(want),
            "改名没生效：目标文件里还有 `{want}`（检测到的是宿主自己的实现，不是我们的）：\n{syms}"
        );
    }
    for want in [
        "zl_test_udivsi3",
        "zl_test_umodsi3",
        "zl_test_divsi3",
        "zl_test_modsi3",
        "zl_test_core_udivmod",
        "zl_test_core_idivmod",
        "zl_test_core_uldivmod",
        "zl_test_core_ldivmod",
    ] {
        assert!(
            syms.contains(want),
            "改名后的符号缺少 {want}（`{nm}` 的输出）：\n{syms}"
        );
    }

    let exe = out.join("harness");
    let p = Command::new(&cc)
        .args(["-O2", "-fno-builtin", "-std=gnu11"])
        .arg(&harness)
        .arg(&obj)
        .arg("-o")
        .arg(&exe)
        .output()
        .expect("链接测试台");
    assert!(
        p.status.success(),
        "测试台链接失败：\n{}",
        String::from_utf8_lossy(&p.stderr)
    );
    let run = Command::new(&exe).output().expect("运行测试台");
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success(),
        "软除法**真跑**结果不对：\n{stdout}{}",
        String::from_utf8_lossy(&run.stderr)
    );
    // 逐值对账的条数也要钉住：这一行是"断言真的执行了那么多次"的证据
    let line = stdout
        .lines()
        .find(|l| l.starts_with("checks="))
        .unwrap_or("");
    assert!(line.contains("bad=0"), "软除法真跑应零失败，实际：{stdout}");
    let n: u32 = line
        .trim_start_matches("checks=")
        .split_whitespace()
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    // 实测 265177 条（下面这句是"断言真的执行了那么多次"的下限，不是装饰）
    assert!(
        n >= 250_000,
        "逐值比对的条数太少（{n}）—— 断言强度不够，检查测试台是不是被优化掉了"
    );
}

/// Arm 那边的 C 夹具：**故意用 `/` 与 `%`**，让 clang 生成真正的 `__aeabi_*` 调用。
///
/// 每个函数都单独一个（`_div` 只除、`_rem` 只取余），因为 `-O2` 下 clang 会把
/// `a / b` 与 `a % b` 合成一次 `__aeabi_uidivmod` —— 那样 `__aeabi_uidiv`
/// 那一条（单寄存器返回）就没被走到。分开写，六个入口才会全部出现在未定义符号里。
///
/// 64 位走**指针参数**：`u64` 形参会吃掉 r0–r3，第三个参数就落到栈上 ——
/// 解释器直接设寄存器起调用，用指针可以把"调用约定"这一层也保持在 clang 自己手里。
const ARM_HARNESS: &str = r#"
typedef unsigned int u32;
typedef int i32;
typedef unsigned long long u64;
typedef long long i64;

u32 zl_h_u32_div(u32 a, u32 b) { return a / b; }
u32 zl_h_u32_rem(u32 a, u32 b) { return a % b; }
void zl_h_u32_both(u32 a, u32 b, u32 *out) { out[0] = a / b; out[1] = a % b; }
i32 zl_h_i32_div(i32 a, i32 b) { return a / b; }
i32 zl_h_i32_rem(i32 a, i32 b) { return a % b; }
void zl_h_i32_both(i32 a, i32 b, i32 *out) { out[0] = a / b; out[1] = a % b; }
void zl_h_u64_both(const u64 *a, const u64 *b, u64 *out) { out[0] = a[0] / b[0]; out[1] = a[0] % b[0]; }
void zl_h_i64_both(const i64 *a, const i64 *b, i64 *out) { out[0] = a[0] / b[0]; out[1] = a[0] % b[0]; }
"#;

/// Arm 那边的夹具（**64 位那一组**）：直接调 `zl_*64_chk` —— 这四个是 cgen 对
/// `u64`/`i64` 的 `/`、`%` 真正发出的入口，也是真机档里"64 位除法算对"的唯一通路。
///
/// 为什么不让夹具自己写 `a / b`：那样测到的是 clang 的 `__aeabi_uldivmod`（另一条路），
/// 而我们要钉的是**cgen 生成的那条路**。所以这里按 cgen 的调用形状写，并另外断言
/// "生成的 C 里用的就是这四个名字"（见 `host_runs_64_bit_division_with_exact_values`）。
const ARM_HARNESS64: &str = r#"
typedef unsigned long long u64;
typedef long long i64;

/* 四个入口的声明按 `zl_rt.h` 抄（这里只编这一份夹具，没有头文件路径） */
u64 zl_udiv64_chk(u64 a, u64 b);
u64 zl_urem64_chk(u64 a, u64 b);
i64 zl_sdiv64_chk(i64 a, i64 b);
i64 zl_srem64_chk(i64 a, i64 b);

/* 单入口（商在 r0:r1，没有余数） */
u64 zl_h_u64_chk_div(const u64 *a, const u64 *b) { return zl_udiv64_chk(a[0], b[0]); }
/* 商与余数都写回内存，方便解释器逐值比对 */
void zl_h_u64_chk_both(const u64 *a, const u64 *b, u64 *out) {
  out[0] = zl_udiv64_chk(a[0], b[0]);
  out[1] = zl_urem64_chk(a[0], b[0]);
}
void zl_h_i64_chk_both(const i64 *a, const i64 *b, i64 *out) {
  out[0] = zl_sdiv64_chk(a[0], b[0]);
  out[1] = zl_srem64_chk(a[0], b[0]);
}
"#;

/// 解释器里的输入/输出区（模拟器内存是稀疏表，写哪都行，只要不与代码重叠）。
const ARM_IN: u32 = 0x2000_1000;
const ARM_OUT: u32 = 0x2000_2000;
/// 函数返回的哨兵地址（`run` 以"PC 落到这里"当返回）。
const ARM_SENTINEL: u32 = 0x2000_9000;

fn le64(v: u64) -> [u8; 8] {
    v.to_le_bytes()
}

/// 编译 `zl_rt_softdiv.c` + 上面那份夹具，链成 **Cortex-M0 的 ELF**（这一步是本测试的
/// 核心：它走的就是真机档那条 clang 路径，不是宿主路径）。
fn build_arm_sim_elf() -> (Vec<u8>, zl_link::ObjectFile) {
    build_arm_sim_elf_with(ARM_HARNESS, "arm_harness", "zl-abi-sim", &[])
}

/// 同上，夹具换成 **64 位**那一组，并按真机档的策略宏编软除法源码。
///
/// `ZL_SOFTDIV_PLAN=1` 对应"这条判定要带 `zl_rt_softdiv.c`"
///（`SoftDivPlan::{Bundle,HwDivide}` 两种取值都带）—— 也就是 M0 与 M3 上真实发生的事。
fn build_arm_sim_elf_with_softdiv_plan() -> (Vec<u8>, zl_link::ObjectFile) {
    build_arm_sim_elf_with(
        ARM_HARNESS64,
        "arm_harness64",
        "zl-abi-sim64",
        &["-DZL_SOFTDIV_PLAN=1"],
    )
}

fn build_arm_sim_elf_with(
    harness_src: &str,
    harness_stem: &str,
    out_dir: &str,
    softdiv_flags: &[&str],
) -> (Vec<u8>, zl_link::ObjectFile) {
    let root = workspace_root();
    let cc = arm_clang().expect("本机应有带 Thumb 后端的 clang");
    let dir = root.join("target").join(out_dir);
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let harness = dir.join(format!("{harness_stem}.c"));
    std::fs::write(&harness, harness_src).expect("写 Arm 夹具");
    let src = root.join("crates/zl-rt/runtime/zl_rt_softdiv.c");

    // 与真机档同一套 flags（`-fno-builtin` 对软除法是必须的，见 zl build 里的注释）
    let mut objs = Vec::new();
    for (path, extra) in [(&src, true), (&harness, false)] {
        let obj = dir.join(format!(
            "{harness_stem}-{}.o",
            if extra { "softdiv" } else { "fix" }
        ));
        let mut c = Command::new(&cc);
        c.args([
            "--target=thumbv6m-none-eabi",
            "-mcpu=cortex-m0",
            "-mthumb",
            "-std=gnu11",
            "-ffreestanding",
            "-fwrapv",
            "-ffunction-sections",
            "-fdata-sections",
            "-O2",
            "-Wall",
        ]);
        if extra {
            // 少了它，clang 会把长除法识别成除法、再降级成对 `__udivsi3` 的调用（自递归）
            c.arg("-fno-builtin");
            for f in softdiv_flags {
                c.arg(f);
            }
        }
        c.arg("-c").arg(path).arg("-o").arg(&obj);
        let out = c.output().expect("运行 clang");
        assert!(
            out.status.success(),
            "编译 {} 失败：\n{}",
            path.display(),
            String::from_utf8_lossy(&out.stderr)
        );
        objs.push(obj);
    }

    // 夹具的未定义符号必须真的覆盖六个 AEABI 入口 —— 否则"跑过了"只是错觉
    //（clang 可能把某个运算符折成别的东西）。64 位那一组没有 `__aeabi_*` 依赖
    //（它直接调我们的 `zl_*64_chk`），所以只对 32 位那组查。
    let harness_obj = std::fs::read(&objs[1]).expect("读夹具目标文件");
    let ho = zl_link::parse_elf(&harness_obj).expect("解析夹具目标文件");
    if harness_stem == "arm_harness" {
        for want in [
            "__aeabi_uidiv",
            "__aeabi_uidivmod",
            "__aeabi_idiv",
            "__aeabi_idivmod",
            "__aeabi_uldivmod",
            "__aeabi_ldivmod",
        ] {
            assert!(
                ho.undefined.iter().any(|s| s == want),
                "夹具应引用 `{want}`（否则这个入口根本没被测到）；实际未定义：{:?}",
                ho.undefined
            );
        }
    } else {
        // 64 位夹具必须真的引用那四个检查版入口（否则跑的还是别的东西）
        for want in [
            "zl_udiv64_chk",
            "zl_urem64_chk",
            "zl_sdiv64_chk",
            "zl_srem64_chk",
        ] {
            assert!(
                ho.undefined.iter().any(|s| s == want),
                "64 位夹具应引用 `{want}`；实际未定义：{:?}",
                ho.undefined
            );
        }
    }

    // 链接：**故意不带 `--gc-sections`** —— 这一条要按名字调用每一个入口，
    // 被 gc 掉的函数就跑不到了（`zl_link::link` 固定带 gc-sections，所以这里直接
    // 用 zl-link 找到的链接器 + 自己写的最小脚本）。
    let linker = zl_link::find_linker_for(zl_rt::BareArch::Arm).expect("本机应有 ELF 链接器");
    let ld = dir.join(format!("{harness_stem}.ld"));
    std::fs::write(
        &ld,
        "ENTRY(zl_h_u32_both)\nSECTIONS {\n  . = 0x08000000;\n  .text : { *(.text*) *(.rodata*) }\n\
         \x20 . = 0x20000000;\n  .data : { *(.data*) }\n  .bss : { *(.bss*) *(COMMON) }\n\
         \x20 /DISCARD/ : { *(.ARM.exidx*) *(.comment) *(.note*) }\n}\n",
    )
    .expect("写链接脚本");
    let exe = dir.join(format!("{harness_stem}.elf"));
    let mut c = Command::new(&linker.program);
    for (k, v) in &linker.env {
        c.env(k, v);
    }
    match linker.kind {
        zl_link::LinkerKind::Lld => {
            c.args(["-flavor", "gnu", "-m", "armelf"]);
        }
        zl_link::LinkerKind::ArmGcc => {
            c.args(["-mcpu=cortex-m0", "-mthumb", "-nostdlib"]);
        }
    }
    c.arg("-T")
        .arg(&ld)
        .arg(&objs[0])
        .arg(&objs[1])
        .arg("-o")
        .arg(&exe);
    let out = c.output().expect("运行链接器");
    assert!(
        out.status.success(),
        "Arm 夹具链接失败：\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let elf = std::fs::read(&exe).expect("读 sim.elf");
    let o = zl_link::parse_elf(&elf).expect("解析 sim.elf");
    assert!(
        o.undefined.is_empty(),
        "sim.elf 不该有未定义符号：{:?}",
        o.undefined
    );
    (elf, o)
}

/// 把 ELF 里所有**占地址空间**的段装进解释器（代码 + 只读数据 + 初值）。
fn arm_segments<'a>(elf: &'a [u8], o: &zl_link::ObjectFile) -> Vec<(u32, &'a [u8])> {
    let mut segs: Vec<(u32, &[u8])> = Vec::new();
    for s in &o.sections {
        if !s.is_alloc() || s.size == 0 || s.name == ".bss" {
            continue;
        }
        if let Some((addr, bytes)) = zl_link::section_of(elf, &s.name) {
            segs.push((addr, bytes));
        }
    }
    segs
}

/// **Arm 的 `__aeabi_*` 例程在 Thumb 解释器里真跑**（S19b 的正确性断言）。
///
/// 这是"不许只验证能链接"在 Arm 这一侧的那条：被测的字节是 clang 为
/// `cortex-m0` 编出来的、链接进 ELF 的**真机器码**；调用它的是 clang 自己生成的
/// `a / b`、`a % b`（AEABI 调用约定）；输入与结果逐值对账宿主的 `/`、`%`。
#[test]
fn arm_aeabi_routines_run_on_the_thumb_simulator() {
    let (elf, o) = build_arm_sim_elf();
    let sym = |name: &str| -> u32 {
        *o.symbols
            .get(name)
            .unwrap_or_else(|| panic!("sim.elf 里缺少符号 {name}"))
    };
    let segs = arm_segments(&elf, &o);

    // ── u32：商与余数都从内存读回来 ──
    let mut u32_cases = vec![
        (0u32, 1u32),
        (1, 1),
        (u32::MAX, 1),
        (u32::MAX, 2),
        (305_419_896, 1000),
        (1000, 7),
        (0xDEAD_BEEF, 0x1_2345),
        (u32::MAX, u32::MAX),
        (7, 10),
    ];
    let mut seed = 0x1234_5678u32;
    for _ in 0..200 {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let a = seed;
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        u32_cases.push((a, seed | 1));
    }
    let entry_both = sym("zl_h_u32_both");
    for &(a, b) in &u32_cases {
        let mut m = zl_arm::sim::Machine::new(&segs);
        m.max_steps = 100_000;
        m.run(entry_both, &[a, b, ARM_OUT], ARM_SENTINEL)
            .unwrap_or_else(|e| panic!("u32 {a}/{b} 执行失败：{e}"));
        let out = m.ram_snapshot(ARM_OUT, 8);
        let q = u32::from_le_bytes([out[0], out[1], out[2], out[3]]);
        let r = u32::from_le_bytes([out[4], out[5], out[6], out[7]]);
        assert_eq!(q, a / b, "u32 {a} / {b} 的商不对");
        assert_eq!(r, a % b, "u32 {a} % {b} 的余数不对");
        assert_eq!(q.wrapping_mul(b).wrapping_add(r), a, "u32 恒等式 {a}/{b}");
        assert!(r < b, "u32 余数必须小于除数：{a}%{b}={r}");
    }
    // 单运算符入口（`__aeabi_uidiv` 的返回值在 r0、`__aeabi_uidivmod` 在 r0/r1）：
    // 直接看 run 返回的 r0 与寄存器快照，证明**两条入口的约定分别对**
    let mut m = zl_arm::sim::Machine::new(&segs);
    m.max_steps = 100_000;
    let r = m
        .run(sym("zl_h_u32_div"), &[305_419_896, 1000], ARM_SENTINEL)
        .unwrap();
    assert_eq!(r.r0, 305_419, "`a / b` 走 __aeabi_uidiv 应把商放在 r0");
    let mut m = zl_arm::sim::Machine::new(&segs);
    m.max_steps = 100_000;
    let r = m
        .run(sym("zl_h_u32_rem"), &[305_419_896, 1000], ARM_SENTINEL)
        .unwrap();
    assert_eq!(
        r.r0, 896,
        "`a % b` 走 __aeabi_uidivmod 应把余数放在 r0（调用点只取余数）"
    );

    // ── i32：向零截断、余数符号跟随被除数 ──
    let i32_cases: Vec<(i32, i32)> = vec![
        (0, 1),
        (7, 2),
        (-7, 2),
        (7, -2),
        (-7, -2),
        (i32::MIN, 1),
        (i32::MIN, -3),
        (i32::MAX, -7),
        (1_000_000_007, 3),
    ];
    let entry_i32 = sym("zl_h_i32_both");
    for &(a, b) in &i32_cases {
        let mut m = zl_arm::sim::Machine::new(&segs);
        m.max_steps = 100_000;
        m.run(entry_i32, &[a as u32, b as u32, ARM_OUT], ARM_SENTINEL)
            .unwrap_or_else(|e| panic!("i32 {a}/{b} 执行失败：{e}"));
        let out = m.ram_snapshot(ARM_OUT, 8);
        let q = i32::from_le_bytes([out[0], out[1], out[2], out[3]]);
        let r = i32::from_le_bytes([out[4], out[5], out[6], out[7]]);
        assert_eq!(q, a / b, "i32 {a} / {b} 的商不对");
        assert_eq!(r, a % b, "i32 {a} % {b} 的余数不对");
        if r != 0 {
            assert_eq!(r < 0, a < 0, "i32 余数符号要跟随被除数：{a}%{b}={r}");
        }
        assert_eq!(
            (q as i64) * (b as i64) + (r as i64),
            a as i64,
            "i32 恒等式 {a}/{b}"
        );
    }
    // INT32_MIN / -1：C 里是 UB，但真机档必须是**确定值**（ARM SDIV 的回绕）
    let mut m = zl_arm::sim::Machine::new(&segs);
    m.max_steps = 100_000;
    m.run(
        entry_i32,
        &[i32::MIN as u32, (-1i32) as u32, ARM_OUT],
        ARM_SENTINEL,
    )
    .expect("INT32_MIN / -1 要能跑（不能崩）");
    let out = m.ram_snapshot(ARM_OUT, 8);
    assert_eq!(
        i32::from_le_bytes([out[0], out[1], out[2], out[3]]),
        i32::MIN,
        "INT32_MIN / -1 应按 ARM SDIV 回绕成 INT32_MIN"
    );
    assert_eq!(i32::from_le_bytes([out[4], out[5], out[6], out[7]]), 0);

    // ── u64 / i64：商在 r0:r1、余数在 r2:r3（AEABI 的 `*ldivmod` 约定）──
    let u64_cases: Vec<(u64, u64)> = vec![
        (0, 1),
        (u64::MAX, 1),
        (u64::MAX, 3),
        (1_234_567_890_123, 1000),
        (1u64 << 63, 7),
        (u64::MAX, u32::MAX as u64),
        (100, 100),
        (7, 10),
    ];
    let entry_u64 = sym("zl_h_u64_both");
    for &(a, b) in &u64_cases {
        let mut seg = le64(a).to_vec();
        seg.extend_from_slice(&le64(b));
        let mut all: Vec<(u32, &[u8])> = segs.clone();
        all.push((ARM_IN, &seg));
        let mut m = zl_arm::sim::Machine::new(&all);
        m.max_steps = 400_000;
        m.run(entry_u64, &[ARM_IN, ARM_IN + 8, ARM_OUT], ARM_SENTINEL)
            .unwrap_or_else(|e| panic!("u64 {a}/{b} 执行失败：{e}"));
        let out = m.ram_snapshot(ARM_OUT, 16);
        let q = u64::from_le_bytes(out[0..8].try_into().unwrap());
        let r = u64::from_le_bytes(out[8..16].try_into().unwrap());
        assert_eq!(q, a / b, "u64 {a} / {b} 的商不对");
        assert_eq!(r, a % b, "u64 {a} % {b} 的余数不对");
        assert_eq!(q.wrapping_mul(b).wrapping_add(r), a, "u64 恒等式 {a}/{b}");
        assert!(r < b, "u64 余数必须小于除数：{a}%{b}={r}");
    }
    let i64_cases: Vec<(i64, i64)> = vec![
        (0, 1),
        (-1, 1),
        (-7, 2),
        (7, -2),
        (i64::MIN, 1),
        (i64::MIN, -2),
        (1_234_567_890_123, -1000),
        (1i64 << 62, 3),
        (i64::MAX, -7),
    ];
    let entry_i64 = sym("zl_h_i64_both");
    for &(a, b) in &i64_cases {
        let mut seg = le64(a as u64).to_vec();
        seg.extend_from_slice(&le64(b as u64));
        let mut all: Vec<(u32, &[u8])> = segs.clone();
        all.push((ARM_IN, &seg));
        let mut m = zl_arm::sim::Machine::new(&all);
        m.max_steps = 400_000;
        m.run(entry_i64, &[ARM_IN, ARM_IN + 8, ARM_OUT], ARM_SENTINEL)
            .unwrap_or_else(|e| panic!("i64 {a}/{b} 执行失败：{e}"));
        let out = m.ram_snapshot(ARM_OUT, 16);
        let mut qb = [0u8; 8];
        qb.copy_from_slice(&out[0..8]);
        let mut rb = [0u8; 8];
        rb.copy_from_slice(&out[8..16]);
        let q = i64::from_le_bytes(qb);
        let r = i64::from_le_bytes(rb);
        assert_eq!(q, a / b, "i64 {a} / {b} 的商不对");
        assert_eq!(r, a % b, "i64 {a} % {b} 的余数不对");
        if r != 0 {
            assert_eq!(r < 0, a < 0, "i64 余数符号要跟随被除数：{a}%{b}={r}");
        }
        assert_eq!(
            (q as i128) * (b as i128) + (r as i128),
            a as i128,
            "i64 恒等式 {a}/{b}"
        );
    }

    // 产物里六个入口真的都定义了（不只是"没报未定义"）
    for want in [
        "__aeabi_uidiv",
        "__aeabi_uidivmod",
        "__aeabi_idiv",
        "__aeabi_idivmod",
        "__aeabi_uldivmod",
        "__aeabi_ldivmod",
        "zl_sd_udivmod",
        "zl_sd_idivmod",
        "zl_sd_uldivmod",
        "zl_sd_ldivmod",
    ] {
        assert!(o.symbols.contains_key(want), "sim.elf 里缺少 {want}");
    }
}

/// **S19b / 64 位那条的策略**（`SoftDivPlan::of`）：四档都要成立，且
/// "既没有硬件除法、架构又没有软除法运行时"那一档仍然是 `E9313`
///（不能因为这次改动被删掉/翻掉）。
///
/// 这条与 `crates/zl-rt/src/lib.rs` 里的同名单测互为呼应：那边是单元测试，
/// 这边是**能力矩阵能跑到的**集成断言（矩阵的 verifier 指的就是本文件）。
#[test]
fn soft_div_plan_covers_both_values() {
    use zl_rt::{BareArch, RuntimeFiles, SoftDivPlan, UsesDiv};
    // 两种架构现在都有软除法实现（Arm 那份提供 `__aeabi_*`，RISC-V 那份提供 `__udivsi3` 族）
    assert!(RuntimeFiles::soft_div_available(BareArch::Arm));
    assert!(RuntimeFiles::soft_div_available(BareArch::RiscV));
    // 有硬件除法：32 位走指令，但**软除法文件照样要带**（64 位只有它提供）
    for uses in [
        UsesDiv::None,
        UsesDiv::Only32,
        UsesDiv::Only64,
        UsesDiv::Both,
    ] {
        assert_eq!(
            SoftDivPlan::of(true, uses, true),
            SoftDivPlan::HwDivide,
            "{uses:?}"
        );
        assert_eq!(
            SoftDivPlan::of(true, uses, true).runtime_files(),
            RuntimeFiles::WithSoftDiv,
            "HwDivide 也要带软除法（64 位 `/`、`%` 只有它提供）：{uses:?}"
        );
    }
    assert_eq!(
        RuntimeFiles::of(true, UsesDiv::Only32, true),
        RuntimeFiles::WithSoftDiv,
        "`RuntimeFiles::of` 是上面那条判定的薄包装"
    );
    // 没有硬件除法 + 架构有软除法：带 `zl_rt_softdiv.c`（**程序用不用除法都带**，
    // 因为运行时的 C 自己可能用 —— 这正是 S19b 的教训）
    for uses in [
        UsesDiv::None,
        UsesDiv::Only32,
        UsesDiv::Only64,
        UsesDiv::Both,
    ] {
        assert_eq!(
            SoftDivPlan::of(false, uses, true),
            SoftDivPlan::Bundle,
            "{uses:?}"
        );
        assert_eq!(
            RuntimeFiles::of(false, uses, true),
            RuntimeFiles::WithSoftDiv,
            "策略说要带，文件表就得真带"
        );
    }
    // 没有硬件除法 + 架构没有软除法 + 程序用除法 ⇒ E9313（`zhul/rv32i` 走的正是这一档，
    // 端到端断言见 `rv32i_reports_e9313_instead_of_undefined_symbol`）
    let plan = SoftDivPlan::of(false, UsesDiv::Only32, false);
    assert_eq!(plan, SoftDivPlan::Unavailable);
    assert!(plan.is_unavailable());
    assert_eq!(plan.runtime_files(), RuntimeFiles::Base);
    // 64 位那条**不看** `hw_divide`：`UDIV`/`SDIV` 只做 32 位，所以有硬件除法也救不了它
    assert_eq!(SoftDivPlan::of(false, UsesDiv::Only64, false), plan);
    assert_eq!(SoftDivPlan::of(true, UsesDiv::Only64, false), plan);
    assert!(SoftDivPlan::of(true, UsesDiv::Both, false).is_unavailable());
    // 同一档但程序没用除法 ⇒ 不报错（也没有可给的软除法）
    assert_eq!(
        SoftDivPlan::of(false, UsesDiv::None, false),
        SoftDivPlan::NotNeeded
    );
    assert!(!SoftDivPlan::of(false, UsesDiv::None, false).is_unavailable());
    // 有硬件除法 + 只用了 32 位 ⇒ 那条是能算对的，不该拦（否则会在能编的目标上误报）
    assert_eq!(
        SoftDivPlan::of(true, UsesDiv::Only32, false),
        SoftDivPlan::HwDivide
    );
}

/// 夹具：一个**真的用 `/` 与 `%`** 的程序（除数 1000 与 7 都不是 2 的幂，
/// 否则 clang 会把除法折成乘法/移位，软除法这条路就没被走到）。
///
/// `board` 是板级包名（`None` = 不依赖任何包）。
fn write_div_fixture(name: &str, board: Option<&str>) -> PathBuf {
    let root = workspace_root();
    let proj = root.join("target/zl-e2e").join(name);
    std::fs::create_dir_all(&proj).expect("建夹具目录");
    let (deps, import, periph) = match board {
        None => (String::new(), String::new(), String::new()),
        Some("wch/ch32v003f4p6_evt") | Some("zhul/bluepill") => {
            let rel = if board == Some("zhul/bluepill") {
                "packages/board/zhul/bluepill"
            } else {
                "packages/board/wch/ch32v003f4p6_evt"
            };
            (
                format!(
                    "\n[dependencies]\n\"{}\" = {{ path = \"{}\" }}\n",
                    board.unwrap(),
                    root.join(rel).display()
                ),
                format!("import \"{}\" as board\n\n", board.unwrap()),
                "periph led: Gpio.Output on board.led1\n\n".to_string(),
            )
        }
        Some(other) => panic!("夹具不认识板级包 `{other}`"),
    };
    std::fs::write(
        proj.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/{name}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"S19 软除法夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n{deps}"
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        proj.join("main.zl"),
        format!(
            "{import}{periph}state Soft = {{\n  n: u32 = 305419896\n  quot: u32 = 3\n  \
             rem: u32 = 5\n}}\n\n\
             every 10ms {{\n  state.quot = state.n / 1000u32\n  state.rem = state.n % 1000u32\n  \
             state.n = state.rem\n  state.n = state.n % 7u32\n}}\n"
        ),
    )
    .expect("写夹具源文件");
    proj
}

/// 夹具：**程序里一个 `/`、`%` 都没有**（S19b 的原始复现形状：除法只在运行时的 C 里）。
fn write_nodiv_fixture(name: &str) -> PathBuf {
    let root = workspace_root();
    let proj = root.join("target/zl-e2e").join(name);
    std::fs::create_dir_all(&proj).expect("建夹具目录");
    std::fs::write(
        proj.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/{name}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"S19 反例夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"zhul/bluepill\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/zhul/bluepill").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        proj.join("main.zl"),
        "import \"zhul/bluepill\" as board\n\nperiph led: Gpio.Output on board.led1\n\n\
         state S = {\n  n: u32 = 1\n  lit: bool = false\n}\n\n\
         every 500ms {\n  state.n = state.n +% 1u32\n  state.lit = not state.lit\n  \
         led.set(state.lit)\n}\n",
    )
    .expect("写夹具源文件");
    proj
}

/// 构建 rv32ec 夹具，返回（工程目录, 构建目录, 构建输出）。
fn build_rv32ec_fixture(with_board: bool) -> (PathBuf, PathBuf, String) {
    let name = if with_board {
        "rv32-softdiv"
    } else {
        "rv32-softdiv-noboard"
    };
    let proj = write_div_fixture(name, with_board.then_some("wch/ch32v003f4p6_evt"));
    let clang = riscv_clang().expect("调用方应先确认有 riscv clang");
    let out = Command::new(zl())
        .args([
            "build",
            "--rebuild",
            "--target",
            "zhul/rv32ec",
            "--cc",
            &clang,
            proj.join("main.zl").to_str().expect("路径"),
        ])
        // **X1**：cwd 是夹具自己的目录（产物落进 `proj/target/zl-build/…`）。
        .current_dir(&proj)
        .output()
        .expect("运行 zl build");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let dir = proj
        .join("target/zl-build")
        .join(format!("rv32ec-debug-{name}-main"));
    (proj, dir, text)
}

/// 五种产物齐且非空 + `.data` 初值按 LMA 进 bin + HEX 与 BIN 一致（产物契约）。
///
/// 抽成公共夹具：rv32ec 与 Arm 三条端到端断言用的是**同一套**检查，
/// 免得"哪一边少查了一条"。
fn assert_artifact_contract(
    dir: &std::path::Path,
    elf: &[u8],
    arch: &str,
) -> Vec<(&'static str, u64)> {
    let mut sizes = Vec::new();
    for name in ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"] {
        let p = dir.join(name);
        let len = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        assert!(
            len > 0,
            "{arch}：缺少产物 {name}（或为空）：{}",
            p.display()
        );
        sizes.push((name, len));
    }
    let (vma, init) = zl_link::section_of(elf, ".data").expect("夹具应有 .data 段");
    assert!(
        !init.is_empty() && init.iter().any(|b| *b != 0),
        "{arch}：.data 必须非空且有非零初值（`state.n = 305419896`）：{init:?}"
    );
    assert!(vma >= 0x2000_0000, "{arch}：.data 的运行地址应在 RAM");
    let o = zl_link::parse_elf(elf).expect("解析 ELF");
    let sidata = *o.symbols.get("_sidata").expect("应有 _sidata");
    let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
    let off = (sidata - 0x0800_0000) as usize;
    assert!(
        off + init.len() <= bin.len(),
        "{arch}：app.bin 装不下 _sidata=0x{sidata:08X} 起的 {} B 初值",
        init.len()
    );
    assert_eq!(
        &bin[off..off + init.len()],
        init,
        "{arch}：app.bin 在 _sidata 处应与 ELF 的 .data 初值逐字节相同"
    );
    let hex_text = std::fs::read_to_string(dir.join("app.hex")).expect("读 app.hex");
    let (base, back) = zl_link::artifacts::hex_to_bin(&hex_text).expect("app.hex 应能解析");
    assert_eq!(base, 0x0800_0000);
    assert_eq!(back, bin, "{arch}：HEX 读回来应与 BIN 逐字节相同");
    sizes
}

/// **端到端**：rv32ec（没有 M 扩展）上真的用 `/` 与 `%` ⇒ 五种产物齐、`e_machine = 243`、
/// **没有未定义符号**，且软除法实现真的被编进产物（符号在，不是"碰巧没用到"）。
#[test]
fn rv32ec_div_and_rem_link_end_to_end_with_bundled_soft_div() {
    if riscv_clang().is_none() {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang（装 LLVM 官方版，或用 --cc 指定）");
        return;
    }
    let (_proj, dir, out) = build_rv32ec_fixture(true);
    assert!(
        out.contains("riscv32-unknown-none-elf"),
        "应报实际目标：\n{out}"
    );

    // ① 五种产物齐且非空 + `.data` 初值按 LMA 进 bin（沿用已有断言方式）
    let sizes =
        assert_artifact_contract(&dir, &std::fs::read(dir.join("app.elf")).unwrap(), "rv32ec");

    // ② 生成代码里**真的**调用了除法/取余辅助（不是被常量折掉了）
    let main_c = std::fs::read_to_string(dir.join("main.c")).expect("读生成的 main.c");
    for want in ["zl_udiv_chk", "zl_urem_chk"] {
        assert!(
            main_c.contains(want),
            "生成的 C 里应有 `{want}`（`/`、`%` 没被走到，这条断言会变成空断言）：\n{main_c}"
        );
    }

    // ③ ELF 是 RISC-V，且**没有未定义符号**（软除法真的把符号定义下来了）
    let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    assert_eq!(
        u16::from_le_bytes([elf[18], elf[19]]),
        243,
        "e_machine 应为 RISC-V(243)"
    );
    let o = zl_link::parse_elf(&elf).expect("解析 ELF");
    assert!(
        o.undefined.is_empty(),
        "`-nostdlib` 下不该有未定义符号（软除法没接上？）：{:?}",
        o.undefined
    );
    for want in ["__udivsi3", "__umodsi3", "zl_sd_udivmod"] {
        assert!(
            o.symbols.contains_key(want),
            "产物里缺少 `{want}`：运行时自带的软除法没被编进来（现有 {} 个符号）",
            o.symbols.len()
        );
    }
    // 产物目录里真的有那份源码（策略说"要带"，就得真带）
    assert!(
        dir.join("zl_rt_softdiv.c").is_file(),
        "产物目录里应有 zl_rt_softdiv.c"
    );

    eprintln!(
        "rv32ec 软除法产物：{sizes:?}，未定义符号 {} 个",
        o.undefined.len()
    );
}

/// **端到端（S19b 的主体）**：Cortex-M0 / M0+（`hw_divide = false`）上
/// `/`、`%` 与**运行时自己的节拍除法**都要能真的产出固件。
///
/// 这是那条"主流平台 M0/M0+ 默认可用"的可执行断言：五种产物齐、
/// `e_machine = EM_ARM(40)`、未定义符号 0 个、`__aeabi_*` 入口真的在产物里、
/// `.data` 初值按 LMA 进 bin。
#[test]
fn arm_m0_and_m0plus_link_end_to_end_with_bundled_soft_div() {
    for target in ["zhul/cortex-m0", "zhul/cortex-m0plus"] {
        let short = target.rsplit('/').next().unwrap().to_string();
        let proj = write_div_fixture(&format!("arm-softdiv-{short}"), Some("zhul/bluepill"));
        for release in [false, true] {
            let profile = if release { "release" } else { "debug" };
            let mut args = vec!["build", "--rebuild", "--target", target];
            if release {
                args.push("--release");
            }
            let out = Command::new(zl())
                .args(&args)
                .arg(proj.join("main.zl").to_str().expect("路径"))
                .current_dir(&proj)
                .output()
                .expect("运行 zl build");
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            assert!(
                out.status.success(),
                "{target}（{profile}）应能产出固件（S19b 之前这里是 `undefined symbol: __aeabi_uidiv`）：\n{text}"
            );
            assert!(
                !text.contains("undefined symbol"),
                "{target}（{profile}）不该有未定义符号：\n{text}"
            );
            let dir = proj
                .join("target/zl-build")
                .join(format!("{short}-{profile}-arm-softdiv-{short}-main"));
            let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
            let sizes = assert_artifact_contract(&dir, &elf, &format!("{target}/{profile}"));
            // ELF 的机器类型必须是 ARM(40)：Arm 目标产出 RISC-V 产物是最坏的一种假绿
            assert_eq!(
                u16::from_le_bytes([elf[18], elf[19]]),
                40,
                "{target}（{profile}）的 e_machine 应为 ARM(40)"
            );
            let o = zl_link::parse_elf(&elf).expect("解析 ELF");
            assert!(
                o.undefined.is_empty(),
                "{target}（{profile}）不该有未定义符号：{:?}",
                o.undefined
            );
            // 生成的 C 真的走了除法辅助（不是被折掉了）
            let main_c = std::fs::read_to_string(dir.join("main.c")).expect("读 main.c");
            for want in ["zl_udiv_chk", "zl_urem_chk"] {
                assert!(main_c.contains(want), "{target}：生成的 C 里应有 `{want}`");
            }
            // AEABI 入口：debug（-O0）会同时用 uidiv 与 uidivmod，release（-O2）用 divmod。
            // 两条都断言"用到的那几个在产物里"，而不是只看"没报未定义"。
            assert!(
                o.symbols.contains_key("__aeabi_uidiv"),
                "{target}（{profile}）产物里应有 `__aeabi_uidiv`：{:?}",
                o.symbols.keys().collect::<Vec<_>>()
            );
            assert!(
                o.symbols.contains_key("__aeabi_uidivmod"),
                "{target}（{profile}）产物里应有 `__aeabi_uidivmod`"
            );
            assert!(
                o.symbols.contains_key("zl_sd_udivmod"),
                "{target}（{profile}）产物里应有软除法核心 `zl_sd_udivmod`"
            );
            assert!(
                dir.join("zl_rt_softdiv.c").is_file(),
                "{target}：产物目录里应有 zl_rt_softdiv.c"
            );
            eprintln!("{target}/{profile} 产物：{sizes:?}，未定义符号 0 个");
        }
    }
}

/// **S19b 的原始复现形状**：程序里**一个 `/`、`%` 都没有**，但运行时自己的 C 有除法
///（`ZL_CLOCK_SYSCLK_HZ / hz`）—— 所以 M0/M0+ 也必须带软除法，否则链接期
/// `undefined symbol: __aeabi_uidiv`（这正是本轮要修的那条）。
#[test]
fn arm_m0_without_division_in_the_program_still_links() {
    let proj = write_nodiv_fixture("arm-nodiv");
    for target in ["zhul/cortex-m0", "zhul/cortex-m0plus"] {
        let short = target.rsplit('/').next().unwrap().to_string();
        let out = Command::new(zl())
            .args(["build", "--rebuild", "--target", target])
            .arg(proj.join("main.zl").to_str().expect("路径"))
            .current_dir(&proj)
            .output()
            .expect("运行 zl build");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            out.status.success(),
            "{target}：程序里没有除法，但运行时要用（节拍重装值），必须能链接：\n{text}"
        );
        let dir = proj
            .join("target/zl-build")
            .join(format!("{short}-debug-arm-nodiv-main"));
        let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
        let o = zl_link::parse_elf(&elf).expect("解析 ELF");
        assert!(
            o.undefined.is_empty(),
            "{target}：不该有未定义符号：{:?}",
            o.undefined
        );
        // 运行时的那一处除法把 `__aeabi_uidiv` 拉进产物（这就是 S19b 的根因所在）
        assert!(
            o.symbols.contains_key("__aeabi_uidiv"),
            "{target}：节拍重装值的除法应把 `__aeabi_uidiv` 编进产物"
        );
        // 程序里没有除法 ⇒ `zl_udiv_chk` 这类只在程序用除法时才留下的辅助**不进镜像**
        assert!(
            !o.symbols.contains_key("zl_udiv_chk") && !o.symbols.contains_key("zl_urem_chk"),
            "{target}：程序没用除法，`zl_udiv_chk`/`zl_urem_chk` 不该进镜像"
        );
        assert_artifact_contract(&dir, &elf, &format!("{target}/nodiv"));
    }
}

/// **没用到除法就不该把软除法带进镜像**（策略的另一个取值）：
/// 同一目标上把 `/`、`%` 去掉 ⇒ ELF 符号表里没有软除法符号
/// （源码会被编进构建目录，但 `--gc-sections` 按引用保留，镜像逐字节不变 ——
/// 上一轮实测：RV32EC 带与不带 `app.bin` 与符号表完全相同）。
#[test]
fn a_program_without_division_carries_no_soft_div_in_the_image() {
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let root = workspace_root();
    let proj = root.join("target/zl-e2e/rv32-nodiv");
    std::fs::create_dir_all(&proj).expect("建夹具目录");
    std::fs::write(
        proj.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/rv32-nodiv\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"S19 反例夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"wch/ch32v003f4p6_evt\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/wch/ch32v003f4p6_evt").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        proj.join("main.zl"),
        "import \"wch/ch32v003f4p6_evt\" as board\n\nperiph led: Gpio.Output on board.led1\n\n\
         state S = {\n  n: u32 = 1\n  lit: bool = false\n}\n\n\
         every 500ms {\n  state.n = state.n +% 1u32\n  state.lit = not state.lit\n  \
         led.set(state.lit)\n}\n",
    )
    .expect("写夹具源文件");
    let out = Command::new(zl())
        .args([
            "build",
            "--rebuild",
            "--target",
            "zhul/rv32ec",
            "--cc",
            &clang,
            proj.join("main.zl").to_str().expect("路径"),
        ])
        // **X1**：cwd 是夹具自己的目录（产物落进 `proj/target/zl-build/…`）。
        .current_dir(&proj)
        .output()
        .expect("运行 zl build");
    assert!(
        out.status.success(),
        "不带除法的 rv32ec 程序应能构建：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let dir = proj.join("target/zl-build/rv32ec-debug-rv32-nodiv-main");
    let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    let o = zl_link::parse_elf(&elf).expect("解析 ELF");
    assert!(
        !o.symbols.contains_key("__udivsi3") && !o.symbols.contains_key("__umodsi3"),
        "没用除法却把软除法编进了镜像：{:?}",
        o.symbols
            .keys()
            .filter(|k| k.contains("divsi") || k.contains("modsi") || k.contains("sd_"))
            .collect::<Vec<_>>()
    );
    assert!(
        !o.symbols.contains_key("zl_sd_udivmod"),
        "软除法核心不该进镜像（`--gc-sections` 应按引用丢掉它）"
    );
    assert!(
        o.undefined.is_empty(),
        "仍不该有未定义符号：{:?}",
        o.undefined
    );
    // 这个程序也没用除法辅助 ⇒ 它们不该进镜像（与上一条互补）
    assert!(!o.symbols.contains_key("zl_udiv_chk"));
    assert!(!o.symbols.contains_key("zl_urem_chk"));
}

/// **release 档（`-O2`）也要走软除法**：`-O2` 会把生成 C 里对 `zl_udiv_chk` 的调用
/// 内联回除法指令 —— 那在 RV32EC 上又变成对 `__udivsi3` 的调用。这条把 release 档
/// 也钉住（debug 通过不代表 release 通过，`c_opt_flags` 两档不同）。
#[test]
fn rv32ec_release_build_also_uses_the_bundled_soft_div() {
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let proj = write_div_fixture("rv32-softdiv", Some("wch/ch32v003f4p6_evt"));
    let out = Command::new(zl())
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "zhul/rv32ec",
            "--cc",
            &clang,
            proj.join("main.zl").to_str().expect("路径"),
        ])
        // **X1**：cwd 是夹具自己的目录（产物落进 `proj/target/zl-build/…`）。
        .current_dir(&proj)
        .output()
        .expect("运行 zl build");
    assert!(
        out.status.success(),
        "release 档也应能构建：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let dir = proj.join("target/zl-build/rv32ec-release-rv32-softdiv-main");
    let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    assert_eq!(
        u16::from_le_bytes([elf[18], elf[19]]),
        243,
        "release 产物也应是 RISC-V"
    );
    let o = zl_link::parse_elf(&elf).expect("解析 ELF");
    assert!(
        o.undefined.is_empty(),
        "release 档不该有未定义符号（`-O2` 把除法内联回指令了？）：{:?}",
        o.undefined
    );
    // release 档的除法辅助也要真的在（`-O2` 可能把整个 `zl_udiv_chk` 内联掉，所以只要求
    // 软除法的两个约定符号在，以及"有没有用它"这条由未定义符号为空来兜底）
    for want in ["zl_udiv_chk", "__udivsi3", "__umodsi3"] {
        assert!(
            o.symbols.contains_key(want),
            "release 产物里缺少 `{want}`：{:?}",
            o.symbols.keys().collect::<Vec<_>>()
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 64 位除法（`u64`/`i64` 的 `/`、`%`）：**真值对账**，不是"能链接"
// ─────────────────────────────────────────────────────────────────────────────

/// **宿主档上真跑 64 位除法**：给已知输入断言**真值**，取值**全部超过 32 位**。
///
/// 这条挡的是那个真 bug：cgen 曾经把 `u64` 的 `/`、`%` 生成成
/// `zl_udiv_chk((u32)a, (u32)b)` —— **静默截断成 32 位**，编译通过、链接通过、
/// 门禁全绿，算出来是错的却不报任何错。所以这里的期望值必须是**手算/独立算出**的
/// 64 位真值，而不是"跑一遍看它输出什么"。
///
/// 覆盖的形状（每一种都能单独抓住截断）：
/// - 被除数 > 32 位（`1<<40`、`u64::MAX`）；
/// - **除数** > 32 位（`(1<<40) / (1<<33)`，截断后除数会变 0 或高位丢失）；
/// - 商 > 32 位（`u64::MAX / 1`、`(1<<40) / 1`）—— 截断后商必然错；
/// - `(1<<32)/2`：商的**第 32 位**被置起来（`1<<31`），在 32 位视图里正是符号位。
#[test]
fn host_runs_64_bit_division_with_exact_values() {
    let root = workspace_root();
    let proj = root.join("target/zl-e2e/div64-host");
    let _ = std::fs::remove_dir_all(&proj);
    std::fs::create_dir_all(&proj).expect("建目录");
    // 除数来自 state（**变量**，不是字面量）：否则 clang 会在前端把除法折成乘法/移位，
    // 我们要测的那条 64 位除法路径就根本没被走到。
    // `state` 字段名必须唯一（E2002），所以每个用例一个字段。
    std::fs::write(
        proj.join("main.zl"),
        "state S = {\n  \
           big: u64 = 1099511627776\n  \
           d1000: u64 = 1000\n  \
           d7: u64 = 7\n  \
           d1: u64 = 1\n  \
           d2: u64 = 2\n  \
           db33: u64 = 8589934592\n  \
           fbig: u64 = 18446744073709551615\n  \
           q: u64 = 0\n  \
           r: u64 = 0\n  \
           q2: u64 = 0\n  \
           r2: u64 = 0\n  \
           q3: u64 = 0\n  \
           r3: u64 = 0\n  \
           q4: u64 = 0\n  \
           q5: u64 = 0\n  \
           r5: u64 = 0\n  \
           fq: i64 = 0\n  \
           fr: i64 = 0\n  \
           fneg: i64 = -1000000000000\n}\n\n\
         fn tick() {\n  \
           state.q = state.big / state.d1000\n  \
           state.r = state.big % state.d7\n  \
           state.q2 = state.big / state.db33\n  \
           state.r2 = state.big % state.db33\n  \
           state.q3 = state.big / state.d1\n  \
           state.q4 = state.big / state.d2\n  \
           state.q5 = state.fbig / state.d1\n  \
           state.r5 = state.fbig % state.d1000\n  \
           state.fq = state.fneg / 7i64\n  \
           state.fr = state.fneg % 7i64\n}\n\n\
         every 1ms { tick() }\n",
    )
    .expect("写 main.zl");
    let out = Command::new(zl())
        .args(["build", "--run", "--ticks", "1", "--rebuild", "main.zl"])
        .current_dir(&proj)
        .output()
        .expect("运行 zl build --run");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "宿主档应能真跑：{text}");
    // 生成的 C 里真的走了 64 位入口（否则下面这些断言是"另一条路算对的"）
    let main_c = std::fs::read_to_string(proj.join("target/zl-build/host-debug-main/main.c"))
        .expect("读生成的 main.c");
    for want in [
        "zl_udiv64_chk",
        "zl_urem64_chk",
        "zl_sdiv64_chk",
        "zl_srem64_chk",
    ] {
        assert!(
            main_c.contains(want),
            "生成的 C 里应有 64 位辅助 `{want}`：\n{main_c}"
        );
    }
    assert!(
        !main_c.contains("zl_udiv_chk((u32)"),
        "64 位除法**不许**被截断成 32 位（这正是被修掉的那个 bug）：\n{main_c}"
    );
    // 真值（全部独立手算，覆盖"被除数/除数/商 超过 32 位"三种形状）：
    //   2^40 / 1000 = 1099511627 余 776
    //   2^40 % 7 = 2（2^3 ≡ 1 mod 7，40 ≡ 1 ⇒ 2^40 ≡ 2）
    //   2^40 / 2^33 = 128，2^40 % 2^33 = 0        ← **除数 > 32 位**
    //   2^40 / 1 = 1099511627776                  ← 商 > 32 位
    //   2^40 / 2 = 549755813888                   ← 商 > 32 位
    //   u64::MAX / 1 = 18446744073709551615       ← 商 = 64 位全 1
    //   u64::MAX % 1000 = 615
    //   -10^12 / 7 = -142857142857（向零截断）；-10^12 % 7 = -1（余数符号随被除数）
    for want in [
        "q=1099511627",
        "r=2",
        "q2=128",
        "r2=0",
        "q3=1099511627776",
        "q4=549755813888",
        "q5=18446744073709551615",
        "r5=615",
        "fq=-142857142857",
        "fr=-1",
    ] {
        assert!(
            text.contains(want),
            "64 位除法的真值不对：输出里应有 `{want}`。实际输出：\n{text}"
        );
    }
}

/// 独立算一遍上面那些期望值（**不由被测对象自己产生**），并钉住它们确实超过 32 位。
///
/// 为什么单独一条：真值如果写错，上面那条断言就会变成"错的值对了错的实现"。
/// 这里用 Rust 自己的 `u64`/`i64` 算术算出来，再断言"至少有几个数 > u32::MAX"——
/// 免得哪天有人把输入改小了，64 位这条路径就没被覆盖。
#[test]
#[allow(clippy::identity_op)] // `x / 1` 正是被测的形状（除数为 1 的边界），不能简化掉
fn the_64_bit_expectations_are_really_wider_than_32_bits() {
    let big: u64 = 1 << 40;
    assert_eq!(big / 1000, 1_099_511_627);
    assert_eq!(big % 1000, 776);
    assert_eq!(big % 7, 2);
    let db33: u64 = 1 << 33;
    assert_eq!(big / db33, 128);
    assert_eq!(big % db33, 0);
    assert_eq!(big / 1, 1_099_511_627_776);
    assert_eq!(big / 2, 549_755_813_888);
    assert_eq!(u64::MAX / 1, 18_446_744_073_709_551_615);
    assert_eq!(u64::MAX % 1000, 615);
    assert_eq!((-1_000_000_000_000i64) / 7, -142_857_142_857);
    assert_eq!((-1_000_000_000_000i64) % 7, -1);
    // 被除数、除数、商三种"超过 32 位"的形状都要真的在
    assert!(big > u32::MAX as u64, "被除数要超过 32 位");
    assert!(db33 > u32::MAX as u64, "除数要超过 32 位");
    assert!(u64::MAX / 1 > u32::MAX as u64, "商要超过 32 位");
    assert!(big / 2 > u32::MAX as u64, "商要超过 32 位");
    // 这一条专门挡"截断成 32 位"：2^32/2 = 2^31，在 32 位视图里正好是符号位
    assert_eq!((1u64 << 32) / 2, 1u64 << 31);
    assert_eq!((1u64 << 32) / 2, 2_147_483_648);
}

/// **Arm 侧**：`zl_udiv64_chk` 的机器码在 Thumb 解释器里真跑，输入输出逐值对账。
///
/// 这是"64 位除法的正确性"在**目标这一侧**的证据：被测字节是 clang 为
/// `cortex-m0` 编出来的（`zl_rt_softdiv.c` 里那份 64 位长除法 + 四个检查版入口），
/// 调用它的是 clang 自己生成的 `u64 / u64`（AEABI 的 `__aeabi_uldivmod` 约定）。
///
/// 为什么值得再跑一遍（宿主那条已经证明算法对了）：**调用约定**是宿主上测不到的 ——
/// 64 位形参吃满 r0–r3、返回值商在 r0:r1 余在 r2:r3，这些只有在真机器码上跑才看得见。
#[test]
fn arm_64_bit_division_runs_on_the_thumb_simulator() {
    let (elf, o) = build_arm_sim_elf_with_softdiv_plan();
    let sym = |name: &str| -> u32 {
        *o.symbols
            .get(name)
            .unwrap_or_else(|| panic!("sim.elf 里缺少符号 {name}"))
    };
    let segs = arm_segments(&elf, &o);

    // **被测对象真的在里面**：没有这两个，"跑过了"就只是跑到别处去了
    for want in ["zl_udiv64_chk", "zl_urem64_chk", "zl_sd_uldivmod"] {
        assert!(
            o.symbols.contains_key(want),
            "sim.elf 里应有 `{want}`（64 位软除法没被编进来）：{:?}",
            o.symbols.keys().collect::<Vec<_>>()
        );
    }

    // `(u64 a, u64 b, u64 *out)`：out[0] = 商、out[1] = 余数
    let u64_cases: Vec<(u64, u64)> = vec![
        (1u64 << 40, 1000),
        (1u64 << 40, 7),
        (1u64 << 40, 1u64 << 33),
        (1u64 << 40, 1),
        (1u64 << 40, 2),
        (1u64 << 32, 2),
        (u64::MAX, 1),
        (u64::MAX, 1000),
        (u64::MAX, u32::MAX as u64),
        (1u64 << 63, 7),
        (123_456_789_012_345, 97),
        (7, 10),
    ];
    let entry_u64 = sym("zl_h_u64_chk_both");
    for &(a, b) in &u64_cases {
        let mut seg = a.to_le_bytes().to_vec();
        seg.extend_from_slice(&b.to_le_bytes());
        let mut all: Vec<(u32, &[u8])> = segs.clone();
        all.push((ARM_IN, &seg));
        let mut m = zl_arm::sim::Machine::new(&all);
        m.max_steps = 400_000;
        m.run(entry_u64, &[ARM_IN, ARM_IN + 8, ARM_OUT], ARM_SENTINEL)
            .unwrap_or_else(|e| panic!("u64 {a}/{b} 执行失败：{e}"));
        let out = m.ram_snapshot(ARM_OUT, 16);
        let q = u64::from_le_bytes(out[0..8].try_into().unwrap());
        let r = u64::from_le_bytes(out[8..16].try_into().unwrap());
        assert_eq!(q, a / b, "u64 {a} / {b} 的商不对（截断成 32 位会在这里响）");
        assert_eq!(r, a % b, "u64 {a} % {b} 的余数不对");
        assert_eq!(q.wrapping_mul(b).wrapping_add(r), a, "u64 恒等式 {a}/{b}");
        assert!(r < b, "u64 余数必须小于除数：{a}%{b}={r}");
    }

    // 单入口：商在 r0:r1（`__aeabi_uldivmod` 的约定），所以直接看寄存器快照
    let a: u64 = 1u64 << 40;
    let b: u64 = 1000;
    let mut seg = a.to_le_bytes().to_vec();
    seg.extend_from_slice(&b.to_le_bytes());
    let mut all: Vec<(u32, &[u8])> = segs.clone();
    all.push((ARM_IN, &seg));
    let mut m = zl_arm::sim::Machine::new(&all);
    m.max_steps = 400_000;
    m.run(sym("zl_h_u64_chk_div"), &[ARM_IN, ARM_IN + 8], ARM_SENTINEL)
        .expect("u64 除法单入口要能跑");
    // 返回的 u64 在 r0:r1（小端：r0 = 低 32 位）
    let got = ((m.reg_raw(1) as u64) << 32) | m.reg_raw(0) as u64;
    assert_eq!(
        got,
        1_099_511_627,
        "`(1<<40)/1000` 的商应放在 r0:r1（r0=0x{low:08X}, r1=0x{high:08X}）",
        low = m.reg_raw(0),
        high = m.reg_raw(1)
    );

    // i64：向零截断、余数符号跟随被除数
    let i64_cases: Vec<(i64, i64)> = vec![
        (-1_000_000_000_000, 7),
        (-1_000_000_000_000, -7),
        (1_000_000_000_000, 7),
        (i64::MIN, 3),
        (i64::MAX, 7),
        (-7, 2),
        (7, -2),
    ];
    let entry_i64 = sym("zl_h_i64_chk_both");
    for &(a, b) in &i64_cases {
        let mut seg = (a as u64).to_le_bytes().to_vec();
        seg.extend_from_slice(&(b as u64).to_le_bytes());
        let mut all: Vec<(u32, &[u8])> = segs.clone();
        all.push((ARM_IN, &seg));
        let mut m = zl_arm::sim::Machine::new(&all);
        m.max_steps = 400_000;
        m.run(entry_i64, &[ARM_IN, ARM_IN + 8, ARM_OUT], ARM_SENTINEL)
            .unwrap_or_else(|e| panic!("i64 {a}/{b} 执行失败：{e}"));
        let out = m.ram_snapshot(ARM_OUT, 16);
        let q = i64::from_le_bytes(out[0..8].try_into().unwrap());
        let r = i64::from_le_bytes(out[8..16].try_into().unwrap());
        assert_eq!(q, a / b, "i64 {a} / {b} 的商不对");
        assert_eq!(r, a % b, "i64 {a} % {b} 的余数不对");
        if r != 0 {
            assert_eq!(r < 0, a < 0, "i64 余数符号要跟随被除数：{a}%{b}={r}");
        }
    }
}

/// **端到端**：一个"没有硬件除法、也没有自带软除法"的目标（`hw_divide = false`
/// **且** `soft_div = false`）上出现 `/` ⇒ **编译期**点名 `E9313`，
/// 且输出里**不含** `undefined symbol`。
///
/// 这是 `E9313` 那一支**今天唯一能被真实触发**的路径（两个内置架构的 12 个指令集包都接了
/// 软除法）：判定收在 `SoftDivPlan::of` 上（宽度边界有单测），而这条断言证明
/// "从 CLI 一路走下来，那一支真的会响、而且响在编译期而不是链接期"。
///
/// **不造假的地方**（为什么用测试内合成包，而不是发一个官方 `zhul/rv32i`）：
/// 一个包写着 `soft_div = false` 等于宣称"这个核的运行时里没有软除法"，
/// 而 `zl_rt_softdiv.c` 的 `__udivsi3` 族对**任何** RV32I 核都成立 —— 发成官方包
/// 就是一条**假事实**（RISC-V 这一档不该说"没有软除法"，除非真的没接）。仓库规则
/// "不许假实现、没做完的能力点名报错，宁可标未实现"在这里的落法是：
/// 判定与 `soft_div` 字段**都做真**（字段在 `target.toml` 里、判定在 `SoftDivPlan` 里），
/// 而触发它的目标包**只存在于这条测试的临时目录**（`kind = "target"`，
/// 内容与真包的字段完全一样，走的是同一条解析路径 `zl_pkg::target::resolve_target`）。
/// 将来真要发官方 `zhul/rv32i`，本测试断言的那个行为**已经**是被证明可用的。
#[test]
fn rv32i_reports_e9313_instead_of_undefined_symbol() {
    let root = workspace_root();
    let proj = root.join("target/zl-e2e/e9313-rv32i");
    let _ = std::fs::remove_dir_all(&proj);
    // 指令集包（测试内）：**不带 M 扩展、明确不接软除法**的 RV32I 基线。
    // 字段与 `packages/target/zhul/rv32ec/target.toml` 同形，只多一行 `soft_div = false`。
    //
    // 放在 `$ZL_HOME/packages/`：指令集包的解析路径就是这里
    //（`zl_pkg::target::resolve_target` = 已安装包 → 内置包；项目的 `[dependencies]`
    //  只管 ZL 源码，不解析指令集包），所以用 `ZL_HOME=<本工程>` 把测试环境与
    // 用户真实的 `~/.zhul` **隔开**（测试不许碰用户的家目录）。
    let isa = proj.join("deps/isa");
    std::fs::create_dir_all(&isa).expect("建指令集包目录");
    std::fs::write(
        isa.join("target.toml"),
        "# 指令集包（**测试用**）：RV32I 基线 —— 没有 M 扩展，也不接自带软除法\n\
         [target]\n\
         name        = \"acme/rv32i\"\n\
         triple      = \"riscv32-unknown-none-elf\"\n\
         arch        = \"rv32i\"\n\
         mabi        = \"ilp32\"\n\
         hw_divide   = false\n\
         soft_div    = false\n\
         notes       = \"E9313 端到端断言用：一条也不假的能力声明（见测试文档）\"\n",
    )
    .expect("写 target.toml");
    // 把同一份字节物化到 `$ZL_HOME/packages/acme/rv32i/target.toml`（CLI 只从这里找指令集包）
    let isa_toml = std::fs::read_to_string(isa.join("target.toml")).expect("读回 target.toml");
    let zl_home = proj.join("zhul_home");
    let isa_installed = zl_home.join("packages/acme/rv32i");
    std::fs::create_dir_all(&isa_installed).expect("建 ZL_HOME 指令集包目录");
    std::fs::write(isa_installed.join("target.toml"), isa_toml).expect("物化指令集包");
    let chip = proj.join("deps/chip");
    std::fs::create_dir_all(&chip).expect("建芯片包目录");
    // 测试芯片包：只要 `[chip] target` 指向那个指令集包就能走到那条判定
    //（E9313 发生在编译芯片的 C **之前**，所以这里不需要 registers.c）
    std::fs::write(
        chip.join("chip.toml"),
        "[chip]\nname = \"acme/rv32iboard\"\ntarget = \"acme/rv32i\"\ncpu = \"rv32i\"\n\
         has_thumb2 = false\nhas_hw_divide = false\nhas_fpu = false\nhas_bitband = false\n\
         flash_origin = 0x08000000\nflash_len = 65536\nram_origin = 0x20000000\nram_len = 16384\n\
         cpu_hz = 0\nmax_sysclk_hz = 0\n\n\
         # 芯片包至少要有引脚能力（清单解析器的要求）；这条断言不碰外设，占位即可\n\
         [pin.pa0]\nport = \"A\"\nbit = 0\ncaps = [\"Gpio.Output\"]\n",
    )
    .expect("写 chip.toml");
    std::fs::write(
        chip.join("zl.toml"),
        "[package]\nname = \"acme/rv32iboard\"\nversion = \"0.1.0\"\nkind = \"chip\"\n\
         description = \"E9313 断言用的最小 RV32I 芯片（内存事实）\"\n\
         license = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .expect("写芯片包清单");
    // 板级包（芯片包没有 ZL 源码，按仓库的绑定链要通过板级包 import）
    let board = proj.join("deps/board");
    std::fs::create_dir_all(board.join("src")).expect("建板级包目录");
    std::fs::write(
        board.join("zl.toml"),
        "[package]\nname = \"acme/rv32iboard_bsp\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
         description = \"E9313 断言用的最小板级包\"\nlicense = \"MIT OR Apache-2.0\"\n\
         zl = \">=0.3.0\"\n\n[dependencies]\n\"acme/rv32iboard\" = { path = \"../chip\" }\n",
    )
    .expect("写板级包清单");
    std::fs::write(
        board.join("src/lib.zl"),
        "import \"acme/rv32iboard\" as chip\n\npub const NOTHING: u32 = 0\n",
    )
    .expect("写板级包源码");
    std::fs::create_dir_all(proj.join("src")).expect("建应用目录");
    std::fs::write(
        proj.join("zl.toml"),
        "[package]\nname = \"acme/e9313app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"E9313 断言\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"acme/rv32iboard_bsp\" = { path = \"deps/board\" }\n",
    )
    .expect("写应用清单");
    // 除数取自 state ⇒ 变量除法，不能被常量折掉
    std::fs::write(
        proj.join("src/main.zl"),
        "import \"acme/rv32iboard_bsp\" as board\n\n\
         state S = { n: u32 = 305419896, d: u32 = 1000, q: u32 = 0 }\n\n\
         fn tick() { state.q = state.n / state.d }\n\n\
         every 10ms { tick() }\n",
    )
    .expect("写 main.zl");

    let out = Command::new(zl())
        .env("ZL_HOME", &zl_home)
        .args([
            "build",
            "--rebuild",
            "--target",
            "acme/rv32i",
            "src/main.zl",
        ])
        .current_dir(&proj)
        .output()
        .expect("运行 zl build");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !out.status.success(),
        "rv32i（soft_div = false）上出现 `/` 必须**编译期报错**，而不是产出固件：\n{text}"
    );
    assert!(
        text.contains("E9313"),
        "应点名 `E9313`（不能只报一个含糊的失败）：\n{text}"
    );
    assert!(
        !text.contains("undefined symbol"),
        "**不许**拖到链接期只报 `undefined symbol`：\n{text}"
    );
    // 提示要给出可走的路（否则用户只能猜）
    assert!(
        text.contains("rv32imc") && text.contains("soft_div"),
        "提示里应给出替代目标与 `soft_div` 这条原因：\n{text}"
    );
    // 判定在**写产物之前**（这就是"编译期点名"的意思）
    assert!(
        !proj
            .join("target/zl-build/rv32i-debug-main/app.elf")
            .exists(),
        "报 E9313 时不该留下产物"
    );

    // 同一份源码换成**有**自带软除法的 rv32ec（同一个架构、同一个芯片包形状）⇒ 能编
    // —— 这一条证明"上面失败不是因为环境坏了"，是那条判定真的在起作用。
    // （只是走到编译 C 那一步之后才可能因工具链缺 RISC-V 后端而失败，所以只断言
    //  它**没有**在 E9313 那一关被拦下。）
    let out = Command::new(zl())
        .env("ZL_HOME", &zl_home)
        .args([
            "build",
            "--rebuild",
            "--target",
            "zhul/rv32ec",
            "src/main.zl",
        ])
        .current_dir(&proj)
        .output()
        .expect("运行 zl build");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !text.contains("E9313"),
        "rv32ec 有自带软除法，不该被 E9313 拦下：\n{text}"
    );
}
