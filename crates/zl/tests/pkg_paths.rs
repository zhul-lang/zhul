//! 包内相对导入与**包边界**（`E9134`）。
//!
//! 实测踩到：依赖包里写 `import "./util" as u` 会被判成「越出包边界」——
//! 因为包根没归一化，比较的是 `lib` 与 `app/../lib` 两个**字符串**（报错信息里
//! 就露着「（包根 app/../lib）」）。多文件的库/驱动包全都会踩这一条。
//!
//! 这份测试钉两头：
//! ① 包内相对导入（`./util`）**必须能用**；
//! ② 真正越出包边界的相对导入（`../../outside`）**仍必须报 E9134** ——
//!    修 ① 时最容易顺手把 ② 关掉，所以两条一起钉。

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

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// 造一个 `app` + `acme/lib` 的工程，`lib` 的源码由调用方给。
fn project(tag: &str, lib_src: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/pkg-paths-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    write(
        &root,
        "app/zl.toml",
        "[package]\nname = \"acme/app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"app\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"acme/lib\" = { path = \"../lib\" }\n",
    );
    write(
        &root,
        "lib/zl.toml",
        "[package]\nname = \"acme/lib\"\nversion = \"0.1.0\"\nkind = \"lib\"\n\
         description = \"lib\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    );
    write(
        &root,
        "lib/src/util.zl",
        "pub fn add1(v: u16) -> u16 { v +% 1u16 }\n",
    );
    write(&root, "lib/src/lib.zl", lib_src);
    write(
        &root,
        "app/src/main.zl",
        "import \"acme/lib\" as l\n\nstate S = { n: u16 = 0 }\n\nevery 1ms { state.n = l.twice(1u16) }\n",
    );
    root
}

fn check(root: &Path) -> (bool, String) {
    let out = Command::new(zl())
        .args(["check", "app/src/main.zl"])
        .current_dir(root)
        .output()
        .expect("运行 zl check");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// ① 依赖包内的相对导入必须能用（以前误报 E9134）。
#[test]
fn a_relative_import_inside_a_dependency_package_works() {
    let root = project(
        "inside",
        "import \"./util\" as u\n\npub fn twice(v: u16) -> u16 { u.add1(u.add1(v)) }\n",
    );
    let (ok, out) = check(&root);
    assert!(ok, "包内相对导入应能通过：{out}");
    assert!(!out.contains("E9134"), "不该报越界：{out}");
    // 与"裸名"写法一致（同一模块身份）
    let root2 = project(
        "bare",
        "import \"util\" as u\n\npub fn twice(v: u16) -> u16 { u.add1(u.add1(v)) }\n",
    );
    let (ok2, out2) = check(&root2);
    assert!(ok2, "裸名导入也应能通过：{out2}");
}

/// ② 真正越出包边界的相对导入仍必须报 `E9134`（且边界可读）。
#[test]
fn an_import_escaping_the_package_is_still_rejected() {
    let root = project(
        "escape",
        "import \"../../outside\" as o\n\npub fn twice(v: u16) -> u16 { v }\n",
    );
    write(&root, "app/outside.zl", "pub fn x() -> u16 { 1u16 }\n");
    let (ok, out) = check(&root);
    assert!(!ok, "越界导入应报错：{out}");
    assert!(out.contains("error[E9134]"), "应报 E9134：{out}");
    // 边界要可读：以前打印的是没归一化的 `app/../lib`
    assert!(
        !out.contains("app/../lib"),
        "包根应当已归一化，不该出现 `app/../lib`：{out}"
    );
}
