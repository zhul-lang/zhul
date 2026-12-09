//! 增量构建缓存：命中、失效、强制重建。
//!
//! 缓存键是「生成的 C/H 内容 + 编译器及版本 + zl 自身二进制指纹」，
//! 所以：改注释不改生成代码 → 命中（对的行为）；改语义 → 失效；`--rebuild` → 强制重建。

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

const SRC: &str = "state S = { n: u16 = 0 }\n\nevery 100ms {\n  state.n = state.n +% 1\n}\n";

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/build-cache-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/main.zl"), SRC).unwrap();
    root
}

fn build(dir: &Path, extra: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
        .args(["build", "--target", "thumbv7m-none-eabi"])
        .args(extra)
        .arg("src/main.zl")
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

#[test]
fn second_build_hits_the_cache() {
    let dir = fresh("hit");
    let (ok, out) = build(&dir, &[]);
    assert!(ok, "首次构建应成功：{out}");
    assert!(!out.contains("缓存命中"), "首次构建不该报缓存命中：{out}");

    let (ok, out) = build(&dir, &[]);
    assert!(ok, "第二次构建应成功：{out}");
    assert!(out.contains("缓存命中"), "第二次应命中缓存：{out}");
    assert!(out.contains("app.bin"), "应复用产物：{out}");
    // 资源报告不能因为走了缓存就消失（用户与既有测试都依赖它）
    assert!(out.contains("Flash "), "命中时仍要给出资源报告：{out}");
    assert!(out.contains("栈上界"), "命中时仍要给出栈上界：{out}");
}

#[test]
fn comment_only_change_still_hits_and_semantics_change_invalidates() {
    let dir = fresh("invalidate");
    let (ok, _) = build(&dir, &[]);
    assert!(ok);

    // 只加注释：生成的 C 不变 → 仍然命中（这是**正确**行为）
    let src = dir.join("src/main.zl");
    let text = std::fs::read_to_string(&src).unwrap();
    std::fs::write(&src, format!("// 只是注释\n{text}")).unwrap();
    let (ok, out) = build(&dir, &[]);
    assert!(ok, "{out}");
    assert!(out.contains("缓存命中"), "只改注释不该重编：{out}");

    // 改语义（延时 100ms → 999ms）：生成的 C 变了 → 必须重编
    std::fs::write(&src, text.replace("100ms", "999ms")).unwrap();
    let (ok, out) = build(&dir, &[]);
    assert!(ok, "{out}");
    assert!(!out.contains("缓存命中"), "改了语义必须重编：{out}");
}

#[test]
fn rebuild_flag_forces_recompilation() {
    let dir = fresh("rebuild");
    let (ok, _) = build(&dir, &[]);
    assert!(ok);
    let (_, out) = build(&dir, &[]);
    assert!(out.contains("缓存命中"), "{out}");

    let (ok, out) = build(&dir, &["--rebuild"]);
    assert!(ok, "{out}");
    assert!(!out.contains("缓存命中"), "--rebuild 必须忽略缓存：{out}");

    // 重建之后缓存键仍然有效 → 下一次又命中
    let (ok, out) = build(&dir, &[]);
    assert!(ok, "{out}");
    assert!(out.contains("缓存命中"), "{out}");
}

/// 缓存不能改变可观察行为：命中时 `--run` 仍要真的跑起来。
#[test]
fn run_still_works_on_cache_hit() {
    let dir = fresh("run");
    let (ok, out) = build(&dir, &["--run"]);
    assert!(ok, "宿主档才能跑；这里用真机档只验证构建：{out}");

    let out = Command::new(zl())
        .args(["build", "--run", "--ticks", "10", "src/main.zl"])
        .current_dir(&dir)
        .output()
        .expect("运行 zl build --run");
    assert!(out.status.success(), "宿主档应能运行");
    let first = String::from_utf8_lossy(&out.stdout).to_string();

    let out = Command::new(zl())
        .args(["build", "--run", "--ticks", "10", "src/main.zl"])
        .current_dir(&dir)
        .output()
        .expect("运行 zl build --run");
    let second = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(second.contains("缓存命中"), "宿主档也要吃缓存：{second}");
    // 去掉缓存提示后，运行输出必须与首次一致
    let strip = |s: &str| {
        s.lines()
            .filter(|l| !l.contains("缓存命中") && !l.contains("复用") && !l.contains("--rebuild"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(strip(&first), strip(&second), "缓存命中不该改变运行输出");
}

/// 后端必须进缓存键：同一个 C 在 clang 与 zl 后端下产物不同，而两者**共用产物目录**。
///
/// 真 bug：先跑 zl 后端（不产生 `.o`），再跑 clang 后端时会因为"生成的 C 相同"而误命中，
/// 于是资源报告去解析一堆不存在的 `.o`，报「没有目标文件」。
#[test]
fn switching_backend_does_not_false_hit() {
    let dir = fresh("backend-key");
    // 自研后端支持的是「纯计算 + 状态」：这里刻意不用任务（它只覆盖到整数与状态）
    let src =
        "state S = { n: u16 = 0 }\nfn bump() -> u16 {\n  state.n = state.n +% 1\n  state.n\n}\n";
    std::fs::write(dir.join("src/main.zl"), src).unwrap();
    let (ok, _) = build(&dir, &[]);
    assert!(ok);

    // 先跑自研后端（它与 clang 后端共用 target/zl-build 下的同一个目录）
    let out = Command::new(zl())
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--backend",
            "zl",
            "src/main.zl",
        ])
        .current_dir(&dir)
        .output()
        .expect("运行 zl build");
    assert!(out.status.success(), "自研后端应当能构建");

    // 再跑 clang 后端：必须**真的重建**（不能命中 zl 后端写下的键）
    let (ok, out) = build(&dir, &[]);
    assert!(ok, "换回 clang 后端应成功：{out}");
    assert!(!out.contains("缓存命中"), "后端不同不该命中缓存：{out}");
    assert!(out.contains("Flash "), "应给出资源报告：{out}");
}
