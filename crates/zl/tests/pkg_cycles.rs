//! 依赖图成环（`E9133`）与**误报防线**（菱形依赖）。
//!
//! 规范里写着 `E9133 依赖图存在环`，`zl install` 的路径也会报，但 `zl check` / `build`
//! 走的那条路上它是个**死码**：加载循环里的 `in_progress` 只包住"当前这个包"
//! （压栈后立刻出栈，深度恒为 1），于是 `a → b → a` 从来不会被看见 ——
//! 用户拿到的是一句「未解析的引用」，只能去怀疑名字拼写。
//!
//! 现在加载完成后对 import 图做一次**真正的 DFS**（带在途栈）。
//! 这份测试钉两头：**成环必须报**，**菱形依赖不许报**（A→C、B→C 是极常见的合法结构，
//! 一个"见过的节点就算环"的写法会把它们全误报）。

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

fn manifest(name: &str, kind: &str, deps: &[(&str, &str)]) -> String {
    let mut s = format!(
        "[package]\nname = \"acme/{name}\"\nversion = \"0.1.0\"\nkind = \"{kind}\"\n\
         description = \"{name}\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n"
    );
    if !deps.is_empty() {
        s.push_str("\n[dependencies]\n");
        for (n, p) in deps {
            s.push_str(&format!("\"acme/{n}\" = {{ path = \"{p}\" }}\n"));
        }
    }
    s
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

/// 顶层工程：`app` 依赖 `left`/`right`，两者都依赖 `shared`（**菱形**）。
///
/// 这是合法且常见的结构 —— 环检测不许把它当环。
fn diamond(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/cycle-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    write(
        &root,
        "app/zl.toml",
        &manifest("app", "app", &[("left", "../left"), ("right", "../right")]),
    );
    write(
        &root,
        "left/zl.toml",
        &manifest("left", "lib", &[("shared", "../shared")]),
    );
    write(
        &root,
        "right/zl.toml",
        &manifest("right", "lib", &[("shared", "../shared")]),
    );
    write(&root, "shared/zl.toml", &manifest("shared", "lib", &[]));
    write(
        &root,
        "shared/src/lib.zl",
        "pub fn base() -> u16 { 1u16 }\n",
    );
    write(
        &root,
        "left/src/lib.zl",
        "import \"acme/shared\" as s\n\npub fn l() -> u16 { s.base() }\n",
    );
    write(
        &root,
        "right/src/lib.zl",
        "import \"acme/shared\" as s\n\npub fn r() -> u16 { s.base() }\n",
    );
    write(
        &root,
        "app/src/main.zl",
        "import \"acme/left\" as l\nimport \"acme/right\" as r\n\nstate S = { n: u16 = 0 }\n\nevery 1ms { state.n = l.l() +% r.r() }\n",
    );
    root
}

/// 菱形依赖（A→C、B→C）：**不许**报 E9133。
#[test]
fn a_diamond_dependency_is_not_a_cycle() {
    let root = diamond("diamond");
    let (ok, out) = check(&root);
    assert!(ok, "菱形依赖应能通过检查：{out}");
    assert!(
        !out.contains("E9133"),
        "菱形依赖被误报成环了（环检测必须区分「在途」与「已访问完」）：{out}"
    );
}

/// 真成环（a → b → a，清单与 import 都有）：必须报 `E9133` 并**点名环上的包**。
#[test]
fn a_real_cycle_is_reported_with_the_chain() {
    let root = diamond("cycle");
    // 把 right→shared 换成 right→left，并让 left→right（清单与 import 都成环）
    write(
        &root,
        "left/zl.toml",
        &manifest("left", "lib", &[("right", "../right")]),
    );
    write(
        &root,
        "right/zl.toml",
        &manifest("right", "lib", &[("left", "../left")]),
    );
    write(
        &root,
        "left/src/lib.zl",
        "import \"acme/right\" as r\n\npub fn l() -> u16 { r.r() }\n",
    );
    write(
        &root,
        "right/src/lib.zl",
        "import \"acme/left\" as l\n\npub fn r() -> u16 { l.l() }\n",
    );

    let (ok, out) = check(&root);
    assert!(!ok, "成环应报错：{out}");
    assert!(out.contains("error[E9133]"), "应报 E9133：{out}");
    // 报错要点名环上的包 —— 只说"未解析的引用"会让人去怀疑名字拼写
    assert!(
        out.contains("acme/left") && out.contains("acme/right") && out.contains("→"),
        "应给出环上的链条：{out}"
    );
}
