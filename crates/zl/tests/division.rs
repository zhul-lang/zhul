//! 整除与取余：两个后端**语义一致**，且**除零/模零按规范 trap**。
//!
//! 规范 `spec/language-semantics.md` 写的是「`/` `%`：除零 / 模零：常量 → 编译错误；
//! 运行期 → trap。除法向零截断」。
//! 之前 C 后端直接生成 `a / b` —— 除零在 C 里是未定义行为，实测宿主档静默算成 0，
//! 与规范不符；自研后端则整个不支持除法。这份测试把两边一起钉住。

use std::path::{Path, PathBuf};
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

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/division-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 宿主档跑一 tick：返回（是否成功，输出）。
fn host(dir: &Path, src: &str) -> (bool, String) {
    std::fs::write(dir.join("main.zl"), src).unwrap();
    let out = Command::new(zl())
        .args(["build", "--run", "--ticks", "1", "main.zl"])
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 自研后端：用解释器执行 `bench()`，返回（是否成功，输出）。
fn native(dir: &Path, src: &str) -> (bool, String) {
    std::fs::write(dir.join("main.zl"), src).unwrap();
    let out = Command::new(zl())
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--backend",
            "zl",
            "--stats",
            "main.zl",
        ])
        .current_dir(dir)
        .output()
        .expect("运行 zl build");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

fn host_value(src: &str, tag: &str) -> String {
    let (ok, out) = host(&fresh(tag), src);
    assert!(ok, "{out}");
    out
}

#[test]
fn truncates_toward_zero_on_both_backends() {
    // 无符号：7/2 = 3、7%2 = 1
    let out = host_value(
        "state S = { n: u16 = 0 }\nfn f() -> u16 { 7u16 / 2u16 }\nevery 1ms { state.n = f() }\n",
        "u16-div",
    );
    assert!(out.contains("n=3"), "宿主 7/2 应为 3：{out}");

    let out = host_value(
        "state S = { n: u16 = 0 }\nfn f() -> u16 { 7u16 % 2u16 }\nevery 1ms { state.n = f() }\n",
        "u16-rem",
    );
    assert!(out.contains("n=1"), "宿主 7%2 应为 1：{out}");

    // 有符号：向零截断（-7/2 = -3；i16 的 -3 在 32 位视图里是 0xFFFFFFFD）
    let out = host_value(
        "state S = { n: i16 = 0 }\nfn f() -> i16 { -7i16 / 2i16 }\nevery 1ms { state.n = f() }\n",
        "i16-div",
    );
    assert!(out.contains("n=4294967293"), "宿主 -7/2 应为 -3：{out}");

    // 自研后端：同样的值（两个后端一致）
    let dir = fresh("native-parity");
    let (ok, out) = native(
        &dir,
        "state S = { n: i16 = 0 }\nfn bench() -> i16 { state.n = -7i16 / 2i16\n  state.n }\n",
    );
    assert!(ok, "{out}");
    assert!(
        out.contains("r0=4294967293"),
        "自研后端 -7/2 应与宿主一致：{out}"
    );

    let (ok, out) = native(
        &dir,
        "state S = { n: u16 = 0 }\nfn bench() -> u16 { state.n = 200u16 % 7u16\n  state.n }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=4"), "200 % 7 应为 4：{out}");
}

/// 除零：宿主档 panic（非零退出），自研后端 trap（解释器步数超限）。
#[test]
fn divide_by_zero_traps_on_both_backends() {
    let dir = fresh("host-zero");
    let (ok, out) = host(
        &dir,
        "state S = { n: u16 = 0 }\nfn f(a: u16, b: u16) -> u16 { a / b }\nevery 1ms { state.n = f(7u16, 0u16) }\n",
    );
    assert!(!ok, "除零应让进程非零退出：{out}");
    assert!(out.contains("除零"), "应有可读的 panic：{out}");

    let dir = fresh("native-zero");
    let (ok, out) = native(
        &dir,
        "state S = { n: u16 = 0 }\nfn bench() -> u16 { state.n = 7u16 / 0u16\n  state.n }\n",
    );
    assert!(ok, "构建本身应成功（trap 发生在运行期）");
    assert!(
        out.contains("超过") || out.contains("trap"),
        "自研后端应落进 trap（解释器报步数超限）：{out}"
    );
}

/// `INT_MIN / -1` 在 ARM 的 SDIV 上是**回绕**（不是异常）；C 侧显式算出同一结果，避免 C 的 UB。
///
/// 这里只在自研后端验证：`INT_MIN` 没法写成字面量（`E4001` 字面量范围检查），
/// 所以用 `0 - 2147483647 - 1` 构造；宿主档的 dev 档检查型减法会拦住这种构造，那是另一条策略。
#[test]
fn signed_overflow_wraps_on_the_native_backend() {
    let dir = fresh("wrap-native");
    let (ok, out) = native(
        &dir,
        "state S = { n: i32 = 0 }\n\
         fn bench() -> i32 {\n  let min: i32 = 0i32 - 2147483647i32 - 1i32\n\
         state.n = min / -1i32\n  state.n\n}\n",
    );
    assert!(ok, "{out}");
    assert!(
        out.contains("r0=2147483648"),
        "自研后端应回绕成 0x80000000：{out}"
    );
}
