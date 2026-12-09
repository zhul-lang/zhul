//! 索引注册表与 `zl pkg remove` 的端到端测试（全程离线）。
//!
//! 注册表就是一个 `index.json`：把「包名 + 版本」映射到「git 地址 + git ref」。
//! 测试里用本地目录当索引、本地 `git init` 出来的仓库当包源 —— 不需要网络也不需要账号。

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
    let root = workspace_root().join(format!("target/zl-e2e/registry-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("app/src")).unwrap();
    root
}

/// 造一个库包并做成 git 仓库，打上 tag；返回（包目录, commit）。
fn make_lib_repo(dir: &Path, name: &str, version: &str, tag: &str, body: &str) -> String {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"{name}\"\nversion     = \"{version}\"\nkind        = \"lib\"\ndescription = \"注册表测试包\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n"
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/lib.zl"), body).unwrap();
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
        vec!["tag", tag],
    ] {
        let out = Command::new("git")
            .args(&args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?} 失败");
    }
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(dir)
        .output()
        .unwrap();
    String::from_utf8_lossy(&head.stdout).trim().to_string()
}

fn make_index(dir: &Path, entries: &[(&str, &Path, &str, &str)]) {
    std::fs::create_dir_all(dir).unwrap();
    let packages: Vec<String> = entries
        .iter()
        .map(|(name, repo, version, tag)| {
            format!(
                "    \"{name}\": {{ \"git\": \"{}\", \"versions\": {{ \"{version}\": \"{tag}\" }} }}",
                repo.display()
            )
        })
        .collect();
    std::fs::write(
        dir.join("index.json"),
        format!(
            "{{\n  \"registryVersion\": 1,\n  \"packages\": {{\n{}\n  }}\n}}\n",
            packages.join(",\n")
        ),
    )
    .unwrap();
}

fn make_app(dir: &Path, import: &str) {
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname        = \"acme/app\"\nversion     = \"0.1.0\"\nkind        = \"app\"\ndescription = \"注册表测试应用\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.zl"),
        format!("import \"{import}\" as lib\n\nstate S = {{ n: u16 = 0 }}\nevery 100ms {{\n  state.n = lib.triple(state.n)\n}}\n"),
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

#[test]
fn installs_from_a_local_registry_and_records_the_commit() {
    if !git_available() {
        eprintln!("跳过：本机没有 git");
        return;
    }
    let root = fresh("install");
    let commit = make_lib_repo(
        &root.join("repo"),
        "acme/mathx",
        "0.2.0",
        "v0.2.0",
        "pub fn triple(v: u16) -> u16 {\n  v *% 3u16\n}\n",
    );
    let index = root.join("registry");
    make_index(
        &index,
        &[("acme/mathx", &root.join("repo"), "0.2.0", "v0.2.0")],
    );
    let app = root.join("app");
    make_app(&app, "acme/mathx");

    // 没配注册表 → 明确告诉用户怎么配（而不是含糊地失败）
    let (ok, out) = run(&app, &["pkg", "install", "acme/mathx"]);
    assert!(!ok, "没注册表应失败：{out}");
    assert!(
        out.contains("ZL_REGISTRY"),
        "错误里应提示怎么配注册表：{out}"
    );

    // 指定本地索引 → 装上
    let (ok, out) = run(
        &app,
        &[
            "pkg",
            "install",
            "acme/mathx",
            "--registry",
            index.to_str().unwrap(),
        ],
    );
    assert!(ok, "注册表安装应成功：{out}");
    assert!(app.join("zl_deps/acme/mathx/zl.toml").is_file(), "应物化");

    let manifest = std::fs::read_to_string(app.join("zl.toml")).unwrap();
    assert!(
        manifest.contains("version = \"0.2.0\""),
        "清单里应记版本要求：{manifest}"
    );

    // 锁文件必须记**来源**（git 地址 + 精确 commit），否则换台机器不知道去哪取
    let lock = std::fs::read_to_string(app.join("zl.lock")).unwrap();
    assert!(lock.contains("\"kind\": \"git\""), "来源应是 git：{lock}");
    assert!(lock.contains(&commit), "锁文件必须记下精确 commit：{lock}");

    // 装完能构建
    let (ok, out) = run(&app, &["build", "--run", "--ticks", "5", "src/main.zl"]);
    assert!(ok, "装完应能构建：{out}");
}

#[test]
fn resolves_highest_version_and_reports_missing_versions() {
    if !git_available() {
        eprintln!("跳过：本机没有 git");
        return;
    }
    let root = fresh("version");
    let old = root.join("repo-old");
    make_lib_repo(
        &old,
        "acme/mathx",
        "0.1.0",
        "v0.1.0",
        "pub fn triple(v: u16) -> u16 {\n  v\n}\n",
    );
    let new = root.join("repo-new");
    make_lib_repo(
        &new,
        "acme/mathx",
        "0.2.0",
        "v0.2.0",
        "pub fn triple(v: u16) -> u16 {\n  v *% 3u16\n}\n",
    );
    // 一个索引里两个版本：0.1.0 指旧仓库、0.2.0 指新仓库（目录名不影响解析）
    let index = root.join("registry");
    std::fs::create_dir_all(&index).unwrap();
    std::fs::write(
        index.join("index.json"),
        format!(
            "{{\n  \"registryVersion\": 1,\n  \"packages\": {{\n    \"acme/mathx\": {{\n      \"git\": \"{}\",\n      \"versions\": {{ \"0.1.0\": \"v0.1.0\" }}\n    }},\n    \"acme/newer\": {{\n      \"git\": \"{}\",\n      \"versions\": {{ \"0.1.0\": \"v0.1.0\", \"0.2.0\": \"v0.2.0\" }}\n    }}\n  }}\n}}\n",
            old.display(),
            new.display()
        ),
    )
    .unwrap();
    let app = root.join("app");
    make_app(&app, "acme/newer");

    // 不指定版本 → 取最高的 0.2.0
    let (ok, out) = run(
        &app,
        &[
            "pkg",
            "install",
            "acme/newer",
            "--registry",
            index.to_str().unwrap(),
        ],
    );
    assert!(ok, "{out}");
    let manifest = std::fs::read_to_string(app.join("zl.toml")).unwrap();
    assert!(manifest.contains("0.2.0"), "默认应取最高版本：{manifest}");

    // 指定不存在的版本 → 报错里列出可用版本
    let (ok, out) = run(
        &app,
        &[
            "pkg",
            "install",
            "acme/newer",
            "--version",
            ">=9.0.0",
            "--registry",
            index.to_str().unwrap(),
        ],
    );
    assert!(!ok, "不存在的版本应失败：{out}");
    assert!(out.contains("0.2.0"), "错误里应列出可用版本：{out}");
}

#[test]
fn remove_updates_manifest_lock_and_dir() {
    if !git_available() {
        eprintln!("跳过：本机没有 git");
        return;
    }
    let root = fresh("remove");
    make_lib_repo(
        &root.join("repo"),
        "acme/mathx",
        "0.2.0",
        "v0.2.0",
        "pub fn triple(v: u16) -> u16 {\n  v *% 3u16\n}\n",
    );
    let index = root.join("registry");
    make_index(
        &index,
        &[("acme/mathx", &root.join("repo"), "0.2.0", "v0.2.0")],
    );
    let app = root.join("app");
    make_app(&app, "acme/mathx");
    let (ok, out) = run(
        &app,
        &[
            "pkg",
            "install",
            "acme/mathx",
            "--registry",
            index.to_str().unwrap(),
        ],
    );
    assert!(ok, "{out}");

    let (ok, out) = run(&app, &["pkg", "remove", "acme/mathx"]);
    assert!(ok, "remove 应成功：{out}");
    assert!(!app.join("zl_deps/acme/mathx").exists(), "物化目录应删除");
    let manifest = std::fs::read_to_string(app.join("zl.toml")).unwrap();
    assert!(
        !manifest.contains("acme/mathx"),
        "清单里不该再有它：{manifest}"
    );
    let lock = std::fs::read_to_string(app.join("zl.lock")).unwrap();
    assert!(!lock.contains("acme/mathx"), "锁文件里不该再有它：{lock}");

    // 删不存在的依赖 → 明确报错
    let (ok, out) = run(&app, &["pkg", "remove", "nobody/nothing"]);
    assert!(!ok, "{out}");
    assert!(out.contains("没有依赖"), "{out}");
}

/// 照 `zl.lock` 冷装：模拟"新克隆的机器"（有清单与锁、没有 `zl_deps/`）。
///
/// 这是 CI 的关键一环，也是锁文件存在的理由：锁里记了 git 地址与**精确 commit**，
/// 于是不带参数的一条命令就能把依赖装齐，而且装回来的就是当初那一份。
#[test]
fn installs_from_the_lock_on_a_fresh_clone() {
    if !git_available() {
        eprintln!("跳过：本机没有 git");
        return;
    }
    let root = fresh("from-lock");
    let commit = make_lib_repo(
        &root.join("repo"),
        "acme/mathx",
        "0.2.0",
        "v0.2.0",
        "pub fn triple(v: u16) -> u16 {\n  v *% 3u16\n}\n",
    );
    let index = root.join("registry");
    make_index(
        &index,
        &[("acme/mathx", &root.join("repo"), "0.2.0", "v0.2.0")],
    );
    let app = root.join("app");
    make_app(&app, "acme/mathx");

    let (ok, out) = run(
        &app,
        &[
            "pkg",
            "install",
            "acme/mathx",
            "--registry",
            index.to_str().unwrap(),
        ],
    );
    assert!(ok, "{out}");
    let lock_before = std::fs::read_to_string(app.join("zl.lock")).unwrap();
    assert!(lock_before.contains(&commit), "锁里应有精确 commit");

    // 模拟新克隆：删掉物化目录，只留清单与锁
    std::fs::remove_dir_all(app.join("zl_deps")).unwrap();

    // 不带参数：照锁取回（这条路径以前只会报"依赖还没装"）
    let (ok, out) = run(&app, &["pkg", "install"]);
    assert!(ok, "照锁冷装应成功：{out}");
    assert!(
        app.join("zl_deps/acme/mathx/zl.toml").is_file(),
        "应重新物化：{out}"
    );
    let lock_after = std::fs::read_to_string(app.join("zl.lock")).unwrap();
    assert!(
        lock_after.contains(&commit),
        "冷装后 commit 必须不变（照锁取的就是当初那一份）：{lock_after}"
    );

    // 冷装之后 `--frozen` 应当直接通过
    let (ok, out) = run(&app, &["pkg", "install", "--frozen"]);
    assert!(ok, "冷装后 --frozen 应通过：{out}");
    assert!(out.contains("已按 zl.lock 校验"), "{out}");
}
