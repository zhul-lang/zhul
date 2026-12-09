//! 包管理器端到端：`zl pkg install` / `--frozen` / `zl pkg list`。
//!
//! 全部**离线**：路径来源直接用本地目录；git 来源用本地 `git init` 出来的仓库
//! （不需要网络，也不需要账号）。这层测的是"装完 `zl build` 真的能找到包"。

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

fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// 造一个"库包"目录（合规的最小包）。
fn make_lib(dir: &Path, name: &str, version: &str, body: &str) {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"{name}\"\nversion     = \"{version}\"\nkind        = \"lib\"\ndescription = \"测试用包\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n"
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/lib.zl"), body).unwrap();
}

/// 造一个 app 目录（依赖 `acme/mathx`）。
fn make_app(dir: &Path, main: &str) {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname        = \"acme/app\"\nversion     = \"0.1.0\"\nkind        = \"app\"\ndescription = \"测试应用\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("src/main.zl"), main).unwrap();
}

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/pkgmgr-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
        .args(args)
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

const MAIN: &str = "import \"acme/mathx\" as mathx\n\nstate S = { n: u16 = 3 }\nevery 100ms {\n  state.n = mathx.double(state.n)\n}\n";

#[test]
fn install_from_path_materializes_and_builds() {
    let root = fresh("path");
    make_lib(
        &root.join("lib"),
        "acme/mathx",
        "0.1.0",
        "pub fn double(v: u16) -> u16 {\n  v *% 2u16\n}\n",
    );
    let app = root.join("app");
    make_app(&app, MAIN);

    // 装之前：构建必须失败，并提示该敲什么命令
    let (ok, out) = run(&app, &["check", "src/main.zl"]);
    assert!(!ok, "没装依赖时应失败");
    assert!(
        out.contains("zl install") || out.contains("zl pkg install"),
        "错误提示应告诉用户怎么装：{out}"
    );

    // 装着
    let (ok, out) = run(&app, &["pkg", "install", "--path", "../lib"]);
    assert!(ok, "路径安装应成功：{out}");
    assert!(
        app.join("zl_deps/acme/mathx/zl.toml").is_file(),
        "应物化到 zl_deps"
    );
    assert!(app.join("zl.lock").is_file(), "应写锁文件");
    let manifest = std::fs::read_to_string(app.join("zl.toml")).unwrap();
    assert!(
        manifest.contains("\"acme/mathx\""),
        "清单里应登记依赖：{manifest}"
    );

    // 装之后：构建通过，并且真的算对了（3 → 3*2^10）
    let (ok, out) = run(&app, &["build", "--run", "src/main.zl"]);
    assert!(ok, "装完应能构建：{out}");
    assert!(out.contains("n=3072"), "运行结果应对：{out}");
}

#[test]
fn install_from_local_git_records_exact_commit() {
    if !git_available() {
        eprintln!("跳过：本机没有 git");
        return;
    }
    let root = fresh("git");
    let lib = root.join("gitlib");
    make_lib(
        &lib,
        "acme/mathx",
        "0.1.0",
        "pub fn double(v: u16) -> u16 {\n  v *% 2u16\n}\n",
    );
    let init = Command::new("git")
        .args(["init", "-q", "."])
        .current_dir(&lib)
        .output()
        .unwrap();
    assert!(init.status.success());
    for args in [
        vec!["add", "-A"],
        vec![
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-qm",
            "init",
        ],
        vec!["tag", "v0.1.0"],
    ] {
        let out = Command::new("git")
            .args(&args)
            .current_dir(&lib)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?} 失败");
    }
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(&lib)
        .output()
        .unwrap();
    let head = String::from_utf8_lossy(&head.stdout).trim().to_string();

    let app = root.join("app");
    make_app(&app, MAIN);
    let (ok, out) = run(
        &app,
        &[
            "pkg",
            "install",
            "--git",
            lib.to_str().unwrap(),
            "--tag",
            "v0.1.0",
        ],
    );
    assert!(ok, "git 安装应成功：{out}");

    let lock = std::fs::read_to_string(app.join("zl.lock")).unwrap();
    assert!(
        lock.contains(&head),
        "锁文件必须记下精确 commit（{head}）：{lock}"
    );
    let (ok, out) = run(&app, &["build", "--run", "src/main.zl"]);
    assert!(ok, "从 git 装完应能构建：{out}");
}

#[test]
fn frozen_verifies_and_detects_tampering() {
    let root = fresh("frozen");
    make_lib(
        &root.join("lib"),
        "acme/mathx",
        "0.1.0",
        "pub fn double(v: u16) -> u16 {\n  v *% 2u16\n}\n",
    );
    let app = root.join("app");
    make_app(&app, MAIN);

    // 没有锁文件时 --frozen 必须失败
    let (ok, out) = run(&app, &["pkg", "install", "--frozen"]);
    assert!(!ok, "--frozen 在没有锁文件时应失败：{out}");
    assert!(out.contains("E9131"), "应报 E9131：{out}");

    // 正常安装 → --frozen 通过
    let (ok, out) = run(&app, &["pkg", "install", "--path", "../lib"]);
    assert!(ok, "安装应成功：{out}");
    let (ok, out) = run(&app, &["pkg", "install", "--frozen"]);
    assert!(ok, "--frozen 应通过：{out}");

    // 篡改检测要在 **git 安装**上验：git 依赖没有 path，构建走的就是 zl_deps 里那份。
    // （path 依赖优先用源目录，改 zl_deps 不影响构建——这是设计使然，见 spec/packages.md §3.1）
    if !git_available() {
        eprintln!("跳过篡改检测：本机没有 git");
        return;
    }
    let root2 = fresh("frozen-git");
    let lib = root2.join("gitlib");
    make_lib(
        &lib,
        "acme/mathx",
        "0.1.0",
        "pub fn double(v: u16) -> u16 {\n  v *% 2u16\n}\n",
    );
    for args in [
        vec!["init", "-q", "."],
        vec!["add", "-A"],
        vec![
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-qm",
            "init",
        ],
    ] {
        let out = Command::new("git")
            .args(&args)
            .current_dir(&lib)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?} 失败");
    }
    let app2 = root2.join("app");
    make_app(&app2, MAIN);
    let (ok, out) = run(&app2, &["pkg", "install", "--git", lib.to_str().unwrap()]);
    assert!(ok, "git 安装应成功：{out}");
    let (ok, out) = run(&app2, &["pkg", "install", "--frozen"]);
    assert!(ok, "未篡改时 --frozen 应通过：{out}");

    let victim = app2.join("zl_deps/acme/mathx/src/lib.zl");
    let text = std::fs::read_to_string(&victim).unwrap();
    std::fs::write(&victim, format!("{text}// 手改\n")).unwrap();
    let (ok, out) = run(&app2, &["pkg", "install", "--frozen"]);
    assert!(!ok, "篡改后 --frozen 应失败：{out}");
    assert!(out.contains("E9131"), "应报 E9131：{out}");
}

#[test]
fn list_shows_installed_packages() {
    let root = fresh("list");
    make_lib(
        &root.join("lib"),
        "acme/mathx",
        "0.1.0",
        "pub fn double(v: u16) -> u16 {\n  v *% 2u16\n}\n",
    );
    let app = root.join("app");
    make_app(&app, MAIN);
    let (ok, _) = run(&app, &["pkg", "install", "--path", "../lib"]);
    assert!(ok);

    let (ok, out) = run(&app, &["pkg", "list"]);
    assert!(ok, "{out}");
    assert!(out.contains("acme/mathx") && out.contains("0.1.0"), "{out}");

    let (ok, out) = run(&app, &["pkg", "list", "--json"]);
    assert!(ok, "{out}");
    assert!(out.contains("\"name\": \"acme/mathx\""), "{out}");
}

/// 没配注册表时：明确报 `E9146` 并**告诉用户怎么配**（不是含糊地失败）。
///
/// 注册表本身已经实现（见 `pkg_registry.rs`）—— 这里覆盖的是「用户没告诉我去哪查」这一情形。
#[test]
fn registry_install_without_a_registry_says_how_to_configure_one() {
    let root = fresh("registry");
    let app = root.join("app");
    make_app(&app, MAIN);
    let (ok, out) = run(&app, &["pkg", "install", "someone/somepkg"]);
    assert!(!ok, "没有注册表来源时应失败：{out}");
    assert!(out.contains("E9146"), "应报 E9146：{out}");
    assert!(
        out.contains("--registry") && out.contains("ZL_REGISTRY"),
        "应提示怎么配注册表：{out}"
    );
}
