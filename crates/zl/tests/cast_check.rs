//! **`as` 宽→窄的运行期检查**（task-65）：`spec/type-system.md §3` 承诺
//! 「宽 → 窄：运行期检查，越界 → trap（`E4001` 覆盖常量情形）」——本文件在 **C 后端宿主档**
//! 把这条**真跑**一遍（不是"生成的 C 里看起来有个 if"）。
//!
//! 语义（规范原文）：
//! * **窄 → 宽**：无损数值扩展 ⇒ 不检查；
//! * **等宽**（含跨符号性）：**位模式重解释** ⇒ 不检查（`-1i8 as u8` = 255）；
//! * **宽 → 窄**：数值语义、可能越界 ⇒ 运行期检查，越界 trap。
//!
//! 真跑方式：`zl build --run` 编宿主档并执行 `main`。越界用例断言**非零退出**且输出里带
//! `E4001` + 源/目标类型名（宿主档 `zl_panic` 的出口）；合法用例断言**成功退出**且断言通过。
//! 编译期能定值的情形（字面量/`const` 名）由 HIR 直接 `E4001`，另见 `zl-hir` 单测。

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

/// 每个用例一个独立工程（宿主档不需要板级包；`periph` 也不必需）。
fn fixture(tag: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/cast-check-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/cast-check-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n"
        ),
    )
    .expect("写 zl.toml");
    dir
}

fn write(dir: &Path, src: &str) -> PathBuf {
    let p = dir.join("main.zl");
    std::fs::write(&p, src).expect("写源文件");
    p
}

/// 运行：`zl build --run <file>`，返回（成功与否, stdout+stderr）。
fn build_run(dir: &Path, file: &Path) -> (bool, String) {
    let out = Command::new(zl())
        .args(["build", "--run", file.to_str().unwrap()])
        .current_dir(dir)
        .output()
        .expect("运行 zl build --run");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// **越界 ⇒ 运行期 trap**：四组（u16→u8、i16→u8、u32→u16、i32→i8）都要非零退出、
/// 输出带 `E4001` 与源/目标类型名（不是静默截断成 44）。
#[test]
fn narrowing_out_of_range_traps_at_runtime() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "u16-u8",
            "state S = {\n  n: u16 = 300\n}\n\nfn main() {\n  let b: u8 = state.n as u8\n  assert b == 44u8\n}\n",
            "u16 -> u8",
        ),
        (
            "i16-u8",
            "state S = {\n  n: i16 = -200\n}\n\nfn main() {\n  let b: u8 = state.n as u8\n  assert b == 56u8\n}\n",
            "i16 -> u8",
        ),
        (
            "u32-u16",
            "state S = {\n  n: u32 = 70_000\n}\n\nfn main() {\n  let b: u16 = state.n as u16\n  assert b == 4_464u16\n}\n",
            "u32 -> u16",
        ),
        (
            "i32-i8",
            "state S = {\n  n: i32 = 200\n}\n\nfn main() {\n  let b: i8 = state.n as i8\n  assert b == -56i8\n}\n",
            "i32 -> i8",
        ),
    ];
    for (tag, src, types) in cases {
        let dir = fixture(tag);
        let file = write(&dir, src);
        let (ok, out) = build_run(&dir, &file);
        assert!(!ok, "`{tag}` 越界窄化应当运行期 trap（非零退出）：\n{out}");
        assert!(
            out.contains("E4001"),
            "`{tag}` trap 文案应带 E4001：\n{out}"
        );
        assert!(
            out.contains(types),
            "`{tag}` trap 文案应带源/目标类型名 `{types}`：\n{out}"
        );
    }
}

/// **合法值 ⇒ 不 trap，结果与截断/数值语义一致**：
/// `200u16 as u8` = 200；`-1i8 as u8` = 255（**等宽位重解释，即使值"看起来越界"也不查**）；
/// `5u8 as u16` = 5（扩展不查）；`(-1i32) as i8` = −1（等宽）。
#[test]
fn in_range_and_non_narrowing_casts_run_without_trap() {
    let cases: &[(&str, &str)] = &[
        (
            "u16-u8-200",
            "state S = {\n  n: u16 = 200\n}\n\nfn main() {\n  let b: u8 = state.n as u8\n  assert b == 200u8\n}\n",
        ),
        (
            "i8-u8-minus1",
            "state S = {\n  n: i8 = -1\n}\n\nfn main() {\n  let b: u8 = state.n as u8\n  assert b == 255u8\n}\n",
        ),
        (
            "u8-u16",
            "state S = {\n  n: u8 = 5\n}\n\nfn main() {\n  let b: u16 = state.n as u16\n  assert b == 5u16\n}\n",
        ),
        (
            "i32-i8-minus1",
            "state S = {\n  n: i32 = -1\n}\n\nfn main() {\n  let b: i8 = state.n as i8\n  assert b == -1i8\n}\n",
        ),
        (
            "i16-u8-200",
            "state S = {\n  n: i16 = 200\n}\n\nfn main() {\n  let b: u8 = state.n as u8\n  assert b == 200u8\n}\n",
        ),
    ];
    for (tag, src) in cases {
        let dir = fixture(tag);
        let file = write(&dir, src);
        let (ok, out) = build_run(&dir, &file);
        assert!(
            ok,
            "`{tag}` 合法窄化/等宽/扩展不该 trap（应正常跑完）：\n{out}"
        );
        assert!(
            !out.contains("E4001"),
            "`{tag}` 不该出现 E4001 trap：\n{out}"
        );
    }
}

/// **编译期常量越界 ⇒ HIR `E4001`**（不进入代码生成；不是运行期才炸）：
/// 字面量与 `const` 名两种。
#[test]
fn constant_out_of_range_is_compile_error() {
    let dir = fixture("const");
    for (tag, src) in [
        ("lit", "fn main() {\n  let b: u8 = 300u16 as u8\n}\n"),
        (
            "const",
            "const N: u16 = 300\n\nfn main() {\n  let b: u8 = N as u8\n}\n",
        ),
    ] {
        let p = dir.join(format!("{tag}.zl"));
        std::fs::write(&p, src).expect("写源文件");
        let out = Command::new(zl())
            .args(["build", p.to_str().unwrap()])
            .current_dir(workspace_root())
            .output()
            .expect("运行 zl build");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            !out.status.success(),
            "`{tag}` 常量越界应在编译期报错：\n{text}"
        );
        assert!(text.contains("E4001"), "`{tag}` 应报 E4001：\n{text}");
    }
}
