//! e2e 测试共用的 **X1 构建目录隔离**（`docs/22` §5 X1）。
//!
//! 背景：`zl build` 把产物写进 **cwd 相对**的 `target/zl-build/<slug>`（见
//! `crates/zl/src/main.rs` 的 `build_dir_of`）。以前一批 e2e 测试都用
//! `current_dir(<工作区根>)` ＋ `examples/…` 的相对路径，于是**全仓库共用**同一个
//! `target/zl-build/<slug>`：两个测试（更糟：两个并发的 `cargo test`）构建同一个 slug
//! 时会互相 `rm -rf` / 覆盖产物，表现为偶发的 `No such file` 与读到别人产物的假绿。
//!
//! 现在每个测试用自己的目录 `<工作区根>/target/zl-e2e/<tag>/`：
//! * cwd 换成它 ⇒ 产物落进 `<它>/target/zl-build/…`，与别的测试**不共享任何文件**；
//! * 目录里给 `<工作区根>/examples` 建一个同名**符号链接**，所以测试里照样能写
//!   `examples/blink/main.zl` 这种相对路径（清单搜索从源码文件往上找，与 cwd 无关，
//!   见 `zl-pkg` 的 `load_project` / `find_manifest`）；
//! * 产物与改动前**逐字节相同**（同一份源码、同一套参数，只有 cwd 不同）。
//!
//! 非 Unix 平台没有符号链接这条路（本仓库 CI 是 ubuntu-latest，见
//! `.github/workflows/ci.yml`）；真要在 Windows 上跑，改法是复制 `examples` 而不是链接。

#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// 工作区根（`crates/zl` 的上两级）。
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("工作区根")
        .to_path_buf()
}

/// 本测试自己的 e2e 构建目录（`target/zl-e2e/<tag>`），并保证 `examples` 可用。
///
/// `tag` 要**每个测试唯一**（同一文件的多个测试不要共用一个 tag）。
pub fn e2e_dir(tag: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e").join(tag);
    std::fs::create_dir_all(&dir).expect("建 e2e 构建目录");
    #[cfg(unix)]
    {
        use std::io::ErrorKind;
        let link = dir.join("examples");
        // 用 `symlink_metadata` 判**链接本身**在不在：`Path::exists()` 跟随符号链接，
        // 目标不存在时会把已建好的链接误判成"没有"；两个测试并发进来还会撞
        // `AlreadyExists`（这里显式吞掉，不是静默失败）。
        if std::fs::symlink_metadata(&link).is_err() {
            match std::os::unix::fs::symlink(root.join("examples"), &link) {
                Ok(()) => {}
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                Err(e) => panic!("给 {} 建 examples 符号链接失败：{e}", dir.display()),
            }
        }
    }
    dir
}
