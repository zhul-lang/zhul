//! `zl pkg update`：重新解析依赖并重写锁（全程离线，用本地索引 + 本地 git 仓库）。
//!
//! 与 `install` 的分工是这份测试的重点：
//! - `install` 尊重锁，**保留**上一次解析的结果；
//! - `update` 刻意不看旧的解析结果 —— 注册表依赖重读索引取最高版本，
//!   git 依赖按分支/标签重新解析；
//! - **清单（意图）一律不改**：它是人写的，锁才是机器写的。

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

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/update-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("app/src")).unwrap();
    root
}

fn git(args: &[&str], dir: &Path) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?} 失败");
}

/// 写包清单 + 源码并提交（版本变了就再提交一次）。
fn write_lib(repo: &Path, name: &str, version: &str, tag: &str, with_helper: bool) {
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(
        repo.join("zl.toml"),
        format!(
            "[package]\nname        = \"{name}\"\nversion     = \"{version}\"\nkind        = \"lib\"\ndescription = \"更新测试包\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n"
        ),
    )
    .unwrap();
    let body = if with_helper {
        "pub fn triple(v: u16) -> u16 { v *% 3u16 }\npub fn quad(v: u16) -> u16 { v *% 4u16 }\n"
    } else {
        "pub fn triple(v: u16) -> u16 { v *% 3u16 }\n"
    };
    std::fs::write(repo.join("src/lib.zl"), body).unwrap();
    if tag == "v0.1.0" {
        git(&["init", "-q", "."], repo);
    }
    git(&["add", "-A"], repo);
    git(
        &[
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-qm",
            tag,
        ],
        repo,
    );
    git(&["tag", "-f", tag], repo);
}

fn make_index(dir: &Path, repo: &Path, versions: &[(&str, &str)]) {
    std::fs::create_dir_all(dir).unwrap();
    let vs: Vec<String> = versions
        .iter()
        .map(|(v, tag)| format!("\"{v}\": \"{tag}\""))
        .collect();
    std::fs::write(
        dir.join("index.json"),
        format!(
            "{{\n  \"registryVersion\": 1,\n  \"packages\": {{\n    \"acme/lib\": {{ \"git\": \"{}\", \"versions\": {{ {} }} }}\n  }}\n}}\n",
            repo.display(),
            vs.join(", ")
        ),
    )
    .unwrap();
}

fn make_app(dir: &Path) {
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname        = \"acme/app\"\nversion     = \"0.1.0\"\nkind        = \"app\"\ndescription = \"更新测试应用\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.zl"),
        "import \"acme/lib\" as lib\n\nstate S = { n: u16 = 0 }\nevery 100ms {\n  state.n = lib.triple(state.n)\n}\n",
    )
    .unwrap();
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

fn lock_version(app: &Path) -> String {
    let text = std::fs::read_to_string(app.join("zl.lock")).unwrap();
    text.lines()
        .find(|l| l.contains("\"version\""))
        .map(|l| l.trim().to_string())
        .unwrap_or_default()
}

#[test]
fn update_moves_to_the_newest_registry_version_without_touching_the_manifest() {
    if !git_available() {
        eprintln!("跳过：本机没有 git");
        return;
    }
    let root = fresh("registry");
    let repo = root.join("repo");
    let reg = root.join("reg");
    let app = root.join("app");
    write_lib(&repo, "acme/lib", "0.1.0", "v0.1.0", false);
    make_index(&reg, &repo, &[("0.1.0", "v0.1.0")]);
    make_app(&app);
    let registry = format!("file://{}", reg.display());

    let (ok, out) = run(
        &app,
        &["pkg", "install", "acme/lib", "--registry", &registry],
    );
    assert!(ok, "{out}");
    assert!(lock_version(&app).contains("0.1.0"), "{out}");
    let manifest_before = std::fs::read_to_string(app.join("zl.toml")).unwrap();

    // 上游发了 0.2.0，索引里加上它
    write_lib(&repo, "acme/lib", "0.2.0", "v0.2.0", true);
    make_index(&reg, &repo, &[("0.1.0", "v0.1.0"), ("0.2.0", "v0.2.0")]);

    let (ok, out) = run(&app, &["pkg", "update", "--registry", &registry]);
    assert!(ok, "{out}");
    assert!(out.contains("已更新 acme/lib"), "应报告更新：{out}");
    assert!(out.contains("0.2.0"), "应升到 0.2.0：{out}");
    assert!(lock_version(&app).contains("0.2.0"), "锁应记 0.2.0：{out}");

    // 清单是**意图**：update 不该动它
    let manifest_after = std::fs::read_to_string(app.join("zl.toml")).unwrap();
    assert_eq!(
        manifest_before, manifest_after,
        "update 不应修改清单（意图）"
    );

    // 物化的源码也确实换成了新版本
    let lib = std::fs::read_to_string(app.join("zl_deps/acme/lib/src/lib.zl")).unwrap();
    assert!(lib.contains("quad"), "物化内容应来自 0.2.0：{lib}");
}

#[test]
fn update_is_idempotent_and_reports_nothing_to_do() {
    if !git_available() {
        eprintln!("跳过：本机没有 git");
        return;
    }
    let root = fresh("idempotent");
    let repo = root.join("repo");
    let reg = root.join("reg");
    let app = root.join("app");
    write_lib(&repo, "acme/lib", "0.1.0", "v0.1.0", false);
    make_index(&reg, &repo, &[("0.1.0", "v0.1.0")]);
    make_app(&app);
    let registry = format!("file://{}", reg.display());

    let (ok, out) = run(
        &app,
        &["pkg", "install", "acme/lib", "--registry", &registry],
    );
    assert!(ok, "{out}");

    let (ok, out) = run(&app, &["pkg", "update", "--registry", &registry]);
    assert!(ok, "{out}");
    assert!(out.contains("已是最新"), "应报告已是最新：{out}");
    let lock_first = std::fs::read_to_string(app.join("zl.lock")).unwrap();

    let (ok, out) = run(&app, &["pkg", "update", "--registry", &registry]);
    assert!(ok, "{out}");
    let lock_second = std::fs::read_to_string(app.join("zl.lock")).unwrap();
    assert_eq!(
        lock_first, lock_second,
        "重复 update 应逐字节相同（确定性）"
    );
}

#[test]
fn update_rejects_a_name_that_is_not_declared() {
    if !git_available() {
        eprintln!("跳过：本机没有 git");
        return;
    }
    let root = fresh("unknown");
    let repo = root.join("repo");
    let reg = root.join("reg");
    let app = root.join("app");
    write_lib(&repo, "acme/lib", "0.1.0", "v0.1.0", false);
    make_index(&reg, &repo, &[("0.1.0", "v0.1.0")]);
    make_app(&app);
    let registry = format!("file://{}", reg.display());

    let (ok, out) = run(
        &app,
        &["pkg", "update", "acme/nope", "--registry", &registry],
    );
    assert!(!ok, "没声明过的包应报错：{out}");
    assert!(out.contains("E2001"), "{out}");
    // 详情必须在命令行上看得见（有些错误码的模板没有占位符）
    assert!(out.contains("acme/nope"), "应指出是哪个包：{out}");
}

/// git 依赖按**分支**重新解析：上游推了新 commit，update 应跟过去。
#[test]
fn update_follows_a_git_branch() {
    if !git_available() {
        eprintln!("跳过：本机没有 git");
        return;
    }
    let root = fresh("branch");
    let repo = root.join("repo");
    let app = root.join("app");
    write_lib(&repo, "acme/lib", "0.1.0", "v0.1.0", false);
    std::fs::create_dir_all(app.join("src")).unwrap();
    std::fs::write(
        app.join("zl.toml"),
        "[package]\nname        = \"acme/app\"\nversion     = \"0.1.0\"\nkind        = \"app\"\ndescription = \"更新测试应用\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(app.join("src/main.zl"), "state S = { n: u16 = 0 }\n").unwrap();

    // 用 master/main 当前分支装一次
    let (ok, out) = run(
        &app,
        &[
            "pkg",
            "install",
            "acme/lib",
            "--git",
            repo.to_str().unwrap(),
        ],
    );
    assert!(ok, "{out}");
    let rev_before = lock_version(&app);

    // 上游再推一个 commit
    write_lib(&repo, "acme/lib", "0.2.0", "v0.2.0", true);
    let (ok, out) = run(&app, &["pkg", "update"]);
    assert!(ok, "{out}");
    assert!(out.contains("已更新"), "分支上新 commit 应被跟上：{out}");
    assert_ne!(rev_before, lock_version(&app), "锁里的 commit 应更新");
}
