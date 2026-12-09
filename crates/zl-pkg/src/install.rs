//! `zl install`：把依赖**物化**到 `zl_deps/`（或全局目录）并写 `zl.lock`。
//!
//! 分工（`spec/packages.md` §3.1）：
//! - 清单 `zl.toml` 记**意图**（人写）：要什么、什么版本要求、从哪来；
//! - `zl.lock` 记**解析结果**（本模块写）：精确来源（含 commit）、版本、sha256、依赖图；
//! - `zl_deps/<命名空间>/<名字>/` 放**物化**的包。
//!
//! 支持三种来源：`path`（本地目录，复制进来）、`git`（clone + 解析到精确 commit）、
//! `registry`（**未实现**，明确报 `E9146` 并提示改用 path/git）。
//!
//! `--frozen` 只校验不写：锁文件缺项、版本冲突、校验和对不上都报错（CI 用）。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use zl_diag::Diagnostic;

use crate::lock::{Lock, LockedPackage, Source, checksum_of, write_lock};
use crate::{Manifest, parse_manifest};

/// 安装来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallSource {
    /// 本地目录。
    Path(PathBuf),
    /// 索引注册表：给个包名（可带版本要求），由索引解析出 git 地址与 ref。
    Registry {
        /// 包名（`命名空间/名字`）。
        name: String,
        /// 版本要求（空表示取最高版本）。
        requirement: Option<String>,
        /// 注册表来源。
        source: crate::registry::RegistrySource,
    },
    /// git 仓库。
    Git {
        /// 仓库地址（`gh:` 简写已展开）。
        url: String,
        /// 标签。
        tag: Option<String>,
        /// 分支。
        branch: Option<String>,
        /// 精确 commit。
        rev: Option<String>,
    },
}

/// 安装选项。
#[derive(Debug, Clone, Default)]
pub struct InstallOptions {
    /// 装到全局目录（`$ZL_HOME`）而不是项目。
    pub global: bool,
    /// 只校验不写（CI）。
    pub frozen: bool,
    /// 刷新模式（`zl pkg update`）：**不改清单**，只重新解析来源、重新物化、重写锁文件。
    ///
    /// 普通 `install` 只在包不在本地时才去取；刷新模式要的正是"再取一次"，
    /// 所以它必须跳过"清单已经声明过了，不用动"的那条快路径。
    pub refresh: bool,
}

/// 安装结果（给 CLI 打印）。
#[derive(Debug, Default)]
pub struct InstallReport {
    /// 每个已装包：(包名, 版本, 来源描述)。
    pub installed: Vec<(String, String, String)>,
    /// 是否写了清单。
    pub wrote_manifest: bool,
    /// 是否写了锁文件。
    pub wrote_lock: bool,
    /// 是否处于 `--frozen` 校验模式。
    pub frozen: bool,
}

fn err(code: &'static str, detail: &str) -> Diagnostic {
    let mut d = Diagnostic::new(code).arg("detail", detail);
    d = d.arg("name", detail);
    // 有些码（例如 `E2001`）的模板里没有占位符，光塞 arg 会让详情**看不见**；
    // 顺手加一条 note，保证命令行上总能读到"到底哪一步、哪个包出的问题"。
    d = d.note(detail.to_string());
    d
}

/// 安装目录：项目用 `<项目>/zl_deps`，全局用 `$ZL_HOME/packages`。
pub fn target_dir(project_root: &Path, global: bool) -> PathBuf {
    if global {
        crate::zl_home().join("packages")
    } else {
        project_root.join("zl_deps")
    }
}

/// 清单所在目录：全局安装时全局目录自己也有一份清单。
pub fn manifest_root(project_root: &Path, global: bool) -> PathBuf {
    if global {
        crate::zl_home()
    } else {
        project_root.to_path_buf()
    }
}

/// 执行安装（或 `--frozen` 校验）。
pub fn install(
    project_root: &Path,
    source: Option<InstallSource>,
    opts: &InstallOptions,
) -> Result<InstallReport, Vec<Diagnostic>> {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let manifest_root = manifest_root(project_root, opts.global);
    let manifest_path = manifest_root.join("zl.toml");
    let target = target_dir(project_root, opts.global);

    let mut manifest_text = std::fs::read_to_string(&manifest_path).unwrap_or_default();
    let mut manifest: Manifest = if manifest_text.trim().is_empty() {
        if opts.frozen {
            diags.push(err(
                "E9131",
                &format!(
                    "{} 不存在；--frozen 需要已提交的清单与锁文件",
                    manifest_path.display()
                ),
            ));
            return Err(diags);
        }
        let name = if opts.global {
            "zl-global".to_string()
        } else {
            project_root
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("app")
                .to_string()
        };
        manifest_text = format!(
            "[package]\nname        = \"{name}\"\nversion     = \"0.0.0\"\nkind        = \"app\"\ndescription = \"依赖清单（由 zl install 维护）\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n"
        );
        parse_manifest(&manifest_text).unwrap_or_default()
    } else {
        match parse_manifest(&manifest_text) {
            Ok(m) => m,
            Err(e) => {
                diags.push(err("E9140", &format!("{}：{e}", manifest_path.display())));
                return Err(diags);
            }
        }
    };

    let mut report = InstallReport {
        frozen: opts.frozen,
        ..InstallReport::default()
    };
    // git 来源解析到的精确 commit（写进锁文件——这正是锁文件存在的理由）
    let mut resolved_git_rev: Option<String> = None;
    // 注册表装来的包：包名 → (git 地址, 精确 commit)。锁文件要记**来源**，
    // 不能只记「它在 zl_deps 里」——否则换台机器就不知道去哪取、取哪个 commit。
    let mut registry_origin: BTreeMap<String, (String, String)> = BTreeMap::new();

    // ── 1) 显式来源：取回包、读它的清单、物化、更新清单条目 ──
    if let Some(src) = &source {
        if opts.frozen {
            diags.push(err("E9146", "--frozen 不能与来源参数一起用（它只校验）"));
            return Err(diags);
        }
        let (staged, resolved_rev) = match fetch(project_root, src, &mut diags) {
            Some(x) => x,
            None => return Err(diags),
        };
        resolved_git_rev = resolved_rev.clone();
        let pkg_manifest = match load_manifest(&staged) {
            Ok(m) => m,
            Err(e) => {
                diags.push(err("E9140", &e));
                return Err(diags);
            }
        };
        if pkg_manifest.name.split_once('/').is_none() {
            diags.push(err(
                "E9141",
                &format!(
                    "包 `{}` 的名字不是 `命名空间/名字`；无法安装（见 spec/packages.md §2）",
                    pkg_manifest.name
                ),
            ));
            return Err(diags);
        }
        if let InstallSource::Registry { .. } = src {
            let git_url = match src {
                InstallSource::Registry {
                    source,
                    name,
                    requirement,
                } => crate::registry::resolve_from(source, name, requirement.as_deref())
                    .map(|r| r.git)
                    .unwrap_or_default(),
                _ => String::new(),
            };
            registry_origin.insert(
                pkg_manifest.name.clone(),
                (git_url, resolved_rev.clone().unwrap_or_default()),
            );
        }
        materialize(&staged, &target, &pkg_manifest.name, &mut diags)?;
        if !opts.refresh {
            // 清单是**意图**（人写的），锁是**结果**（机器写的）。
            // 刷新只改结果，不动意图 —— 否则会把 `ns/name = "0.1"` 改写成解析出来的版本。
            let entry = manifest_entry(src, &pkg_manifest);
            manifest_text = upsert_dependency(&manifest_text, &pkg_manifest.name, &entry);
            manifest = parse_manifest(&manifest_text).unwrap_or(manifest);
        }
    }

    // ── 2) 解析：按清单把依赖图走完（含传递依赖） ──
    // 先读锁文件：依赖不在 zl_deps/ 时（例如新克隆的机器）可以照锁里的 git 来源取回。
    let lock_for_walk = crate::lock::read_lock(&manifest_root).ok().flatten();
    let mut resolved: BTreeMap<String, (PathBuf, String, Vec<String>)> = BTreeMap::new();
    let mut visiting: Vec<String> = Vec::new();
    walk(
        &manifest,
        &manifest_root,
        &target,
        lock_for_walk.as_ref(),
        &mut resolved,
        &mut visiting,
        &mut diags,
        opts,
    );
    if diags
        .iter()
        .any(|d| d.severity() == zl_diag::Severity::Error)
    {
        return Err(diags);
    }

    // ── 3) 锁文件：写（或 `--frozen` 校验） ──
    let lock_path = manifest_root.join("zl.lock");
    if opts.frozen {
        let Some(lock) =
            crate::lock::read_lock(&manifest_root).map_err(|e| vec![err("E9131", &e)])?
        else {
            diags.push(err(
                "E9131",
                &format!("{} 不存在；先跑 `zl install` 生成它", lock_path.display()),
            ));
            return Err(diags);
        };
        for (name, (dir, version, _)) in &resolved {
            let Some(entry) = lock.get(name) else {
                diags.push(err(
                    "E9131",
                    &format!("锁文件里没有 `{name}`（清单里有）——重跑 `zl install`"),
                ));
                continue;
            };
            if &entry.version != version {
                diags.push(err(
                    "E9130",
                    &format!(
                        "`{name}` 版本冲突：清单/物化的是 {version}，锁文件记的是 {}",
                        entry.version
                    ),
                ));
            }
            match checksum_of(dir) {
                Ok(sum) if sum != entry.checksum => diags.push(err(
                    "E9131",
                    &format!(
                        "`{name}` 的校验和对不上（有人改了 {} 里的内容）",
                        dir.display()
                    ),
                )),
                Err(e) => diags.push(err("E9131", &e)),
                _ => {}
            }
        }
        if !diags.is_empty() {
            return Err(diags);
        }
        report.installed = resolved
            .iter()
            .map(|(n, (_, v, _))| (n.clone(), v.clone(), "已按锁文件校验".to_string()))
            .collect();
        return Ok(report);
    }

    // 先用旧锁里的 git 来源打底（重装不丢来源），再用本次注册表解析结果覆盖
    {
        let mut map: BTreeMap<String, (String, String)> = BTreeMap::new();
        if let Some(prev) = &lock_for_walk {
            for p in &prev.packages {
                if let Source::Git { url, rev, .. } = &p.source {
                    if !url.is_empty() && !rev.is_empty() {
                        map.insert(p.name.clone(), (url.clone(), rev.clone()));
                    }
                }
            }
        }
        for (k, v) in registry_origin.clone() {
            map.insert(k, v);
        }
        SOURCE_OVERRIDE.with(|m| *m.borrow_mut() = map);
    }
    let lock = Lock {
        toolchain: env!("CARGO_PKG_VERSION").to_string(),
        packages: resolved
            .iter()
            .map(|(name, (dir, version, deps))| LockedPackage {
                name: name.clone(),
                version: version.clone(),
                source: source_of(
                    name,
                    &manifest,
                    &manifest_root,
                    &target,
                    resolved_git_rev.clone(),
                ),
                checksum: checksum_of(dir).unwrap_or_default(),
                dependencies: deps.clone(),
            })
            .collect(),
    };
    match write_lock(&manifest_root, &lock) {
        Ok(changed) => report.wrote_lock = changed,
        Err(e) => {
            diags.push(err("E8001", &e));
            return Err(diags);
        }
    }

    // ── 4) 清单（只有显式来源时才需要改） ──
    if source.is_some() {
        if let Err(e) = std::fs::write(&manifest_path, &manifest_text) {
            diags.push(err("E8001", &format!("{}：{e}", manifest_path.display())));
            return Err(diags);
        }
        report.wrote_manifest = true;
    }

    report.installed = resolved
        .iter()
        .map(|(n, (_, v, _))| (n.clone(), v.clone(), String::new()))
        .collect();
    Ok(report)
}

/// `zl pkg update` 的结果。
#[derive(Debug, Default)]
pub struct UpdateReport {
    /// 发生了变化：(包名, 旧版本@旧 commit, 新版本@新 commit)。
    pub changed: Vec<(String, String, String)>,
    /// 已经是最新：(包名, 版本)。
    pub unchanged: Vec<(String, String)>,
}

/// 重新解析并物化依赖（`zl pkg update`）。
///
/// 与 `install` 的分工：
/// - `install` 尊重锁（照锁冷装、不重复取），**保留**上一次解析的结果；
/// - `update` 刻意**不看旧的解析结果**：注册表依赖重新读索引取最高版本，
///   git 依赖按**分支/标签**重新解析（不是钉死的 commit），然后重写锁。
///
/// 清单（意图）一律不改。只更新 `only` 指定的那一个包，或全部。
pub fn update(
    project_root: &Path,
    only: Option<&str>,
    registry: Option<&str>,
    opts: &InstallOptions,
) -> Result<UpdateReport, Vec<Diagnostic>> {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let manifest_root = manifest_root(project_root, opts.global);
    let manifest_path = manifest_root.join("zl.toml");
    let Some(manifest_text) = std::fs::read_to_string(&manifest_path).ok() else {
        diags.push(err(
            "E9140",
            &format!("{} 不存在；先跑 `zl pkg install`", manifest_path.display()),
        ));
        return Err(diags);
    };
    let manifest = match parse_manifest(&manifest_text) {
        Ok(m) => m,
        Err(e) => {
            diags.push(err("E9140", &format!("{}：{e}", manifest_path.display())));
            return Err(diags);
        }
    };
    if let Some(name) = only {
        if !manifest.deps.iter().any(|d| d.name == name) {
            diags.push(err(
                "E2001",
                &format!("清单里没有依赖 `{name}`（先 `zl pkg install` 加上它）"),
            ));
            return Err(diags);
        }
    }

    let old = crate::lock::read_lock(&manifest_root).ok().flatten();
    let refresh = InstallOptions {
        global: opts.global,
        frozen: false,
        refresh: true,
    };

    for decl in &manifest.deps {
        if let Some(name) = only {
            if decl.name != name {
                continue;
            }
        }
        let src = update_source(decl, old.as_ref(), registry)?;
        install(project_root, Some(src), &refresh)?;
    }

    // 对比新旧锁，讲清"改了什么"
    let new = crate::lock::read_lock(&manifest_root).ok().flatten();
    let mut report = UpdateReport::default();
    for decl in &manifest.deps {
        if let Some(name) = only {
            if decl.name != name {
                continue;
            }
        }
        let before = old.as_ref().and_then(|l| l.get(&decl.name)).cloned();
        let after = new.as_ref().and_then(|l| l.get(&decl.name)).cloned();
        let Some(after) = after else { continue };
        let rev_of = |p: &crate::lock::LockedPackage| match &p.source {
            crate::lock::Source::Git { rev, .. } => short_rev(rev),
            _ => "-".to_string(),
        };
        match before {
            Some(b) if b.version == after.version && rev_of(&b) == rev_of(&after) => {
                report.unchanged.push((decl.name.clone(), after.version));
            }
            Some(b) => report.changed.push((
                decl.name.clone(),
                format!("{}@{}", b.version, rev_of(&b)),
                format!("{}@{}", after.version, rev_of(&after)),
            )),
            None => report.changed.push((
                decl.name.clone(),
                "（未装）".to_string(),
                format!("{}@{}", after.version, rev_of(&after)),
            )),
        }
    }
    Ok(report)
}

/// 取锁里记的精确 commit 的短形式（只用于显示）。
fn short_rev(rev: &str) -> String {
    if rev.is_empty() {
        "-".to_string()
    } else {
        rev.chars().take(7).collect()
    }
}

/// 由清单声明 + 旧锁，推出「刷新这个依赖」该从哪重新取。
///
/// 顺序：路径依赖 → 旧锁里记的 git（用**分支/标签**而不是 commit）→ 清单里的 git → 注册表。
fn update_source(
    decl: &crate::Dependency,
    old: Option<&crate::lock::Lock>,
    registry: Option<&str>,
) -> Result<InstallSource, Vec<Diagnostic>> {
    if !decl.path.as_os_str().is_empty() {
        return Ok(InstallSource::Path(decl.path.clone()));
    }
    if let Some(lock) = old {
        if let Some(p) = lock.packages.iter().find(|p| p.name == decl.name) {
            if let crate::lock::Source::Git {
                url, tag, branch, ..
            } = &p.source
            {
                if !url.is_empty() {
                    // 关键：**不带 rev** —— 让 git 重新解析分支/标签，这正是 update 的意义
                    return Ok(InstallSource::Git {
                        url: url.clone(),
                        tag: tag.clone(),
                        branch: branch.clone(),
                        rev: None,
                    });
                }
            }
        }
    }
    if let Some(url) = &decl.git {
        return Ok(InstallSource::Git {
            url: url.clone(),
            tag: None,
            branch: None,
            rev: None,
        });
    }
    let Some(source) = crate::registry::find_registry(registry) else {
        return Err(vec![err(
            "E9146",
            &format!(
                "依赖 `{}` 来自索引注册表，但没有指定注册表：加 `--registry <目录|file://…|https://…>`                  或设置 `ZL_REGISTRY`",
                decl.name
            ),
        )]);
    };
    Ok(InstallSource::Registry {
        name: decl.name.clone(),
        requirement: decl.version.clone(),
        source,
    })
}

/// 递归走依赖图：找目录、读清单、登记；环与冲突在这里报。
#[allow(clippy::too_many_arguments)]
fn walk(
    manifest: &Manifest,
    requester_root: &Path,
    target: &Path,
    lock: Option<&Lock>,
    out: &mut BTreeMap<String, (PathBuf, String, Vec<String>)>,
    visiting: &mut Vec<String>,
    diags: &mut Vec<Diagnostic>,
    opts: &InstallOptions,
) {
    for decl in &manifest.deps {
        let dir = if !decl.path.as_os_str().is_empty() {
            requester_root.join(&decl.path)
        } else {
            let Some((ns, name)) = decl.name.split_once('/') else {
                diags.push(err(
                    "E9141",
                    &format!("依赖名 `{}` 不是 `命名空间/名字`", decl.name),
                ));
                continue;
            };
            let local = target.join(ns).join(name);
            if local.join("zl.toml").is_file() {
                local
            } else {
                let global = crate::zl_home().join("packages").join(ns).join(name);
                if global.join("zl.toml").is_file() {
                    global
                } else if let Some(dir) = install_from_lock(&decl.name, lock, target, opts, diags) {
                    // 照锁冷装：新克隆的机器上依赖不在 zl_deps/，但锁里记了 git 地址与精确 commit
                    dir
                } else {
                    if !opts.frozen && !diags.iter().any(|d| d.code() == "E9131") {
                        diags.push(err(
                            "E2001",
                            &format!(
                                "依赖 `{}` 还没装：跑 `zl pkg install <命名空间/名字>`（注册表）\
                                 或 `--path <目录>` / `--git <仓库>`",
                                decl.name
                            ),
                        ));
                    }
                    continue;
                }
            }
        };
        let Ok(pkg) = load_manifest(&dir) else {
            diags.push(err(
                "E9140",
                &format!("{}：缺少或无法解析 zl.toml", dir.display()),
            ));
            continue;
        };
        if pkg.name != decl.name {
            diags.push(err(
                "E9146",
                &format!(
                    "依赖名 `{}` 与目标包清单里的名字 `{}` 不一致",
                    decl.name, pkg.name
                ),
            ));
            continue;
        }
        if visiting.contains(&pkg.name) {
            let mut chain = visiting.clone();
            chain.push(pkg.name.clone());
            diags.push(err(
                "E9133",
                &format!("依赖图存在环：{}", chain.join(" → ")),
            ));
            continue;
        }
        if let Some((_, prev, _)) = out.get(&pkg.name) {
            if *prev != pkg.version {
                diags.push(err(
                    "E9130",
                    &format!(
                        "`{}` 被要求两个版本（{prev} 与 {}）；一个包只能有一个版本",
                        pkg.name, pkg.version
                    ),
                ));
            }
            continue;
        }
        let deps: Vec<String> = pkg.deps.iter().map(|d| d.name.clone()).collect();
        out.insert(pkg.name.clone(), (dir.clone(), pkg.version.clone(), deps));
        visiting.push(pkg.name.clone());
        walk(&pkg, &dir, target, lock, out, visiting, diags, opts);
        visiting.pop();
    }
}

/// 照 `zl.lock` 取回一个包：按锁里的 git 地址 + **精确 commit** 克隆并物化。
///
/// 这是 CI 的关键一环：新克隆的机器上 `zl_deps/` 是空的，
/// 但锁文件记了「去哪取、取哪个 commit」，于是 `zl pkg install`（不带参数）就能装齐。
///
/// 返回 `None` 表示"锁里没有可用来源"（调用方会给出可操作的错误提示）：
/// - 没有这个包的锁条目 —— 从没装过；
/// - 锁条目是 `path` 来源 —— 本地路径依赖没法凭空取回，只能提示重装；
/// - `--frozen` 模式 —— 只校验，不下载、不写盘。
fn install_from_lock(
    name: &str,
    lock: Option<&Lock>,
    target: &Path,
    opts: &InstallOptions,
    diags: &mut Vec<Diagnostic>,
) -> Option<PathBuf> {
    if opts.frozen {
        return None; // --frozen 只校验
    }
    let entry = lock?.get(name)?;
    let Source::Git { url, rev, .. } = &entry.source else {
        diags.push(err(
            "E2001",
            &format!(
                "依赖 `{name}` 在锁文件里是路径来源（{}），没法凭空取回；\
                 请重新 `zl pkg install --path <目录>`",
                entry.source.describe()
            ),
        ));
        return None;
    };
    if url.is_empty() || rev.is_empty() {
        diags.push(err(
            "E2001",
            &format!("依赖 `{name}` 的锁条目缺少 git 地址或 commit，无法照锁取回"),
        ));
        return None;
    }
    // 按锁里的精确 commit 取（不用 tag：tag 是可变的，commit 不是）
    let src = InstallSource::Git {
        url: url.clone(),
        tag: None,
        branch: None,
        rev: Some(rev.clone()),
    };
    let (staged, _) = fetch(target, &src, diags)?;
    let pkg = load_manifest(&staged).ok()?;
    if materialize(&staged, target, &pkg.name, diags).is_err() {
        return None;
    }
    let (ns, short) = name.split_once('/').unwrap_or(("", name));
    Some(target.join(ns).join(short))
}

/// 取回来源到一个临时目录（git 用 `git clone`；path 直接用原目录）。
fn fetch(
    project_root: &Path,
    src: &InstallSource,
    diags: &mut Vec<Diagnostic>,
) -> Option<(PathBuf, Option<String>)> {
    match src {
        InstallSource::Path(p) => {
            let dir = if p.is_absolute() {
                p.clone()
            } else {
                project_root.join(p)
            };
            if !dir.join("zl.toml").is_file() {
                diags.push(err(
                    "E9146",
                    &format!("路径 `{}` 里没有 zl.toml（不是包目录）", dir.display()),
                ));
                return None;
            }
            Some((dir, None))
        }
        InstallSource::Registry {
            name,
            requirement,
            source,
        } => {
            // 索引只负责「名字 + 版本 → git 地址 + ref」；拿到之后与 `--git` 走同一条路
            let resolved = match crate::registry::resolve_from(source, name, requirement.as_deref())
            {
                Ok(r) => r,
                Err(e) => {
                    diags.push(err("E9146", &e));
                    return None;
                }
            };
            // 索引钉了精确 commit 就按 commit 取（比 tag 强：tag 可以被移动）。
            // 没钉才退回按 ref（tag/分支）。
            let as_git = InstallSource::Git {
                url: resolved.git.clone(),
                tag: resolved.commit.is_none().then(|| resolved.git_ref.clone()),
                branch: None,
                rev: resolved.commit.clone(),
            };
            fetch(project_root, &as_git, diags)
        }
        InstallSource::Git {
            url,
            tag,
            branch,
            rev,
        } => {
            let stage = std::env::temp_dir().join(format!(
                "zl-install-{}-{}",
                std::process::id(),
                url.rsplit('/').next().unwrap_or("pkg")
            ));
            let _ = std::fs::remove_dir_all(&stage);
            if let Some(parent) = stage.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let out = Command::new("git")
                .args(["clone", "--quiet", url])
                .arg(&stage)
                .output();
            let out = match out {
                Ok(o) => o,
                Err(e) => {
                    diags.push(err(
                        "E8001",
                        &format!("git 不可用（{e}）；`git` 来源需要本机安装 git"),
                    ));
                    return None;
                }
            };
            if !out.status.success() {
                diags.push(err(
                    "E8001",
                    &format!(
                        "git clone 失败：{}",
                        String::from_utf8_lossy(&out.stderr).trim()
                    ),
                ));
                return None;
            }
            // 指定 ref 时切过去
            let target_ref = rev
                .clone()
                .or_else(|| tag.clone())
                .or_else(|| branch.clone());
            if let Some(r) = target_ref {
                let out = Command::new("git")
                    .args(["checkout", "--quiet", &r])
                    .current_dir(&stage)
                    .output();
                match out {
                    Ok(o) if o.status.success() => {}
                    Ok(o) => {
                        diags.push(err(
                            "E8001",
                            &format!(
                                "git checkout {r} 失败：{}",
                                String::from_utf8_lossy(&o.stderr).trim()
                            ),
                        ));
                        return None;
                    }
                    Err(e) => {
                        diags.push(err("E8001", &format!("git checkout 失败：{e}")));
                        return None;
                    }
                }
            }
            // 记下**精确 commit**：锁文件靠它保证"装的是同一个东西"
            let rev = Command::new("git")
                .args(["rev-parse", "HEAD"])
                .current_dir(&stage)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
            Some((stage, rev))
        }
    }
}

/// 读一个包目录的清单（`install` 与包校验器共用）。
pub fn load_manifest(dir: &Path) -> Result<Manifest, String> {
    let path = dir.join("zl.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}：{e}", path.display()))?;
    parse_manifest(&text).map_err(|e| format!("{}：{e}", path.display()))
}

/// 把包复制到 `<target>/<命名空间>/<名字>/`（复制而不是链接：校验和才有意义）。
fn materialize(
    from: &Path,
    target: &Path,
    name: &str,
    diags: &mut Vec<Diagnostic>,
) -> Result<(), Vec<Diagnostic>> {
    let Some((ns, short)) = name.split_once('/') else {
        diags.push(err("E9141", &format!("包名 `{name}` 不是 `命名空间/名字`")));
        return Err(std::mem::take(diags));
    };
    let dest = target.join(ns).join(short);
    if dest == from {
        return Ok(()); // 原地（路径依赖且已就位）
    }
    let _ = std::fs::remove_dir_all(&dest);
    if let Err(e) = copy_tree(from, &dest) {
        diags.push(err(
            "E8001",
            &format!("复制到 {} 失败：{e}", dest.display()),
        ));
        return Err(std::mem::take(diags));
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" || name == "target" || name == "zl_deps" || name == "zl.lock" {
            continue;
        }
        let src = entry.path();
        let dst = to.join(&name);
        if src.is_dir() {
            copy_tree(&src, &dst)?;
        } else {
            std::fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}

/// 生成清单里的依赖条目（意图，不是解析结果）。
fn manifest_entry(src: &InstallSource, pkg: &Manifest) -> String {
    match src {
        InstallSource::Path(p) => {
            let shown = p.to_string_lossy().replace('\\', "/");
            format!("{{ path = \"{shown}\" }}")
        }
        InstallSource::Git {
            url,
            tag,
            branch,
            rev,
        } => {
            let mut s = format!("{{ git = \"{url}\"");
            if let Some(t) = tag {
                s.push_str(&format!(", tag = \"{t}\""));
            }
            if let Some(b) = branch {
                s.push_str(&format!(", branch = \"{b}\""));
            }
            if let Some(r) = rev {
                s.push_str(&format!(", rev = \"{r}\""));
            }
            s.push_str(" }");
            let _ = pkg;
            s
        }
        // 注册表来源在清单里只记**版本要求**：精确来源与 commit 归 `zl.lock` 管
        InstallSource::Registry { .. } => format!("{{ version = \"{}\" }}", pkg.version),
    }
}

/// 在清单文本里插入/替换一条依赖（保持文件其余部分不动）。
pub fn upsert_dependency(text: &str, name: &str, entry: &str) -> String {
    let line = format!("\"{name}\" = {entry}");
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let mut dep_start: Option<usize> = None;
    let mut insert_at: Option<usize> = None;
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t == "[dependencies]" {
            dep_start = Some(i);
            insert_at = Some(i + 1);
            continue;
        }
        if dep_start.is_some() && t.starts_with('[') {
            insert_at = Some(i);
        }
        if t.starts_with(&format!("\"{name}\"")) {
            lines[i] = line.clone();
            return lines.join("\n") + "\n";
        }
    }
    match insert_at {
        Some(i) => lines.insert(i, line),
        None => {
            lines.push(String::new());
            lines.push("[dependencies]".to_string());
            lines.push(line);
        }
    }
    lines.join("\n") + "\n"
}

thread_local! {
    /// 「来源覆盖」：包名 → (git 地址, 精确 commit)。
    ///
    /// 两个来源喂它：
    /// 1. 本次由**注册表**解析出来的（索引说去哪取、取哪个 ref）；
    /// 2. **上一个 `zl.lock`** 里记的 git 来源 —— 这样重装（例如照锁冷装）不会把
    ///    来源信息丢掉。锁文件不能因为"重装一次"就漂移：CI 正是拿 `--frozen` 盯这个。
    static SOURCE_OVERRIDE: std::cell::RefCell<BTreeMap<String, (String, String)>> =
        const { std::cell::RefCell::new(BTreeMap::new()) };
}

/// 查来源覆盖。
fn source_override_for(name: &str) -> Option<(String, String)> {
    SOURCE_OVERRIDE.with(|m| m.borrow().get(name).cloned())
}

/// 已装包的来源描述（`zl list` 与锁文件共用）。
fn source_of(
    name: &str,
    manifest: &Manifest,
    manifest_root: &Path,
    target: &Path,
    git_rev: Option<String>,
) -> Source {
    if let Some((url, rev)) = source_override_for(name) {
        return Source::Git {
            url,
            rev,
            tag: None,
            branch: None,
        };
    }
    if let Some(d) = manifest.dep(name) {
        if !d.path.as_os_str().is_empty() {
            return Source::Path {
                path: d.path.to_string_lossy().replace('\\', "/"),
            };
        }
        if let Some(url) = &d.git {
            // 已经切到某个 ref 并物化过 → 用解析出来的精确 commit
            if let Some(rev) = git_rev.clone() {
                return Source::Git {
                    url: url.clone(),
                    rev,
                    tag: None,
                    branch: None,
                };
            }
            // 没走安装流程（比如只是重新生成锁文件）：退回读 zl_deps 里那份的 HEAD
            let (ns, short) = name.split_once('/').unwrap_or(("", name));
            let dir = target.join(ns).join(short);
            let rev = Command::new("git")
                .args(["rev-parse", "HEAD"])
                .current_dir(&dir)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_default();
            return Source::Git {
                url: url.clone(),
                rev,
                tag: None,
                branch: None,
            };
        }
    }
    // 没有显式声明（或来自锁文件/传递依赖）：按实际目录判断
    let (ns, short) = name.split_once('/').unwrap_or(("", name));
    let local = target.join(ns).join(short);
    let global = crate::zl_home().join("packages").join(ns).join(short);
    if local.is_dir() {
        Source::Path {
            path: local
                .strip_prefix(manifest_root)
                .unwrap_or(&local)
                .to_string_lossy()
                .replace('\\', "/"),
        }
    } else if global.is_dir() {
        Source::Path {
            path: global.to_string_lossy().replace('\\', "/"),
        }
    } else {
        Source::Path {
            path: String::new(),
        }
    }
}

/// 已安装的包（`zl list`）：读 `zl.lock`，没有就读 `zl_deps/`。
pub fn list(project_root: &Path, global: bool) -> Result<Vec<(String, String, String)>, String> {
    let root = manifest_root(project_root, global);
    if let Some(lock) = crate::lock::read_lock(&root)? {
        return Ok(lock
            .packages
            .iter()
            .map(|p| (p.name.clone(), p.version.clone(), p.source.describe()))
            .collect());
    }
    let mut out = Vec::new();
    let dir = target_dir(project_root, global);
    let mut stack = vec![dir.clone()];
    let mut seen = BTreeSet::new();
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.join("zl.toml").is_file() {
                    if let Ok(m) = load_manifest(&p) {
                        if seen.insert(m.name.clone()) {
                            out.push((m.name.clone(), m.version.clone(), "已安装".to_string()));
                        }
                    }
                } else {
                    stack.push(p);
                }
            }
        }
    }
    out.sort();
    Ok(out)
}

/// 从清单文本里删掉一条依赖（保持其余部分不动）。
pub fn remove_dependency(text: &str, name: &str) -> String {
    let needle = format!("\"{name}\"");
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with(&needle) {
            continue; // 丢掉这一条
        }
        lines.push(line.to_string());
    }
    let mut out = lines.join("\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// `zl pkg remove`：删掉物化的包 + 清单条目，并重算 `zl.lock`。
///
/// 只删指定的包：它带来的**传递依赖**如果没人再用，会在报告里列出来（让人自己决定），
/// 不自动递归删除 —— 静默删掉别人还在用的东西，比多留一份更糟。
pub fn remove(
    project_root: &Path,
    global: bool,
    name: &str,
) -> Result<(Vec<String>, Vec<String>), String> {
    let root = manifest_root(project_root, global);
    let manifest_path = root.join("zl.toml");
    let text = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("读不到 {}：{e}", manifest_path.display()))?;
    let manifest =
        parse_manifest(&text).map_err(|e| format!("{}：{e}", manifest_path.display()))?;
    if manifest.dep(name).is_none() {
        return Err(format!("清单里没有依赖 `{name}`"));
    }

    // ① 删物化的目录
    let target = target_dir(project_root, global);
    let (ns, short) = name.split_once('/').unwrap_or(("", name));
    let dir = target.join(ns).join(short);
    if dir.is_dir() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("删不掉 {}：{e}", dir.display()))?;
    }
    // 命名空间目录空了就一起收掉（`zl_deps/acme/` 留个空壳只会让人困惑）
    if !ns.is_empty() {
        let ns_dir = target.join(ns);
        if ns_dir.is_dir()
            && std::fs::read_dir(&ns_dir)
                .map(|d| d.count() == 0)
                .unwrap_or(false)
        {
            let _ = std::fs::remove_dir(&ns_dir);
        }
    }

    // ② 改清单
    let updated = remove_dependency(&text, name);
    std::fs::write(&manifest_path, &updated)
        .map_err(|e| format!("写 {} 失败：{e}", manifest_path.display()))?;

    // ③ 重算锁文件（`install` 只解析、不重新下载已就位的包）
    let opts = InstallOptions {
        global,
        frozen: false,
        refresh: false,
    };
    install(project_root, None, &opts).map_err(|ds| {
        ds.iter()
            .map(|d| format!("{}: {}", d.code(), d.message()))
            .collect::<Vec<_>>()
            .join("；")
    })?;

    // ④ 报告：还有哪些包没人再依赖了（不自动删）
    let mut orphans = Vec::new();
    if let Ok(Some(lock)) = crate::lock::read_lock(&root) {
        let needed: std::collections::BTreeSet<&str> = lock
            .packages
            .iter()
            .flat_map(|p| p.dependencies.iter().map(String::as_str))
            .collect();
        for p in &lock.packages {
            if !needed.contains(p.name.as_str()) && p.name != name {
                orphans.push(p.name.clone());
            }
        }
    }
    Ok((vec![name.to_string()], orphans))
}
