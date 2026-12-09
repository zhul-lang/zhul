//! 索引注册表：把「包名 + 版本」解析成「git 地址 + git ref」。
//!
//! 设计（`spec/packages.md` §3.2）：
//! - 注册表就是一个**索引文件** `index.json`，把包名映射到 git 源与版本→ref 表；
//! - 来源可以是**本地目录**（离线可测，测试用它）、`file://` URL，或 `https://`（走 `curl`）；
//! - 索引只说「到哪取、取哪个 ref」—— 包本身的传输仍然走 git，
//!   校验和与精确 commit 由 `zl.lock` 负责（和 path/git 来源一致）。
//!
//! 为什么不把包内容放进注册表：那样要自己定托管与完整性协议；
//! 复用 git 就自动拿到"按 commit 定位 + 内容寻址"这两件事，注册表只做名字解析。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use zl_json::Json;

/// 索引里一个包的条目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// git 仓库地址（本地路径或 URL）。
    pub git: String,
    /// 版本 → git ref（tag 名、分支名或 commit）。
    pub versions: BTreeMap<String, String>,
    /// 版本 → **精确 commit**（可选）。有了它就直接按 commit 取 —— 比 tag 强：
    /// tag 可以被移动，commit 不会。官方镜像应当为每个版本提供这一项。
    pub commits: BTreeMap<String, String>,
    /// **已下架**的版本（可选）。
    ///
    /// 语义取自 npm：下架是"不再推荐给新的解析"，**不是删除** ——
    /// 已经写进 `zl.lock` 的机器照旧能冷装（锁文件根本不查注册表）。
    pub yanked: std::collections::BTreeSet<String>,
}

/// 注册表索引。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Index {
    /// 包名 → 条目。
    pub packages: BTreeMap<String, Entry>,
}

/// 解析结果：从哪取、取哪个 ref、这个版本号是什么。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// 包名。
    pub name: String,
    /// 版本号。
    pub version: String,
    /// git 地址。
    pub git: String,
    /// git ref。
    pub git_ref: String,
    /// 索引钉定的精确 commit（有就优先按它取）。
    pub commit: Option<String>,
    /// 这个版本是否已下架。
    pub yanked: bool,
}

/// 注册表来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistrySource {
    /// 本地目录（或指向 `index.json` 的文件路径）。
    Local(PathBuf),
    /// `https://` 地址（需要 `curl`）。
    Http(String),
}

impl RegistrySource {
    /// 解析来源字符串：空 → `None`；`file://` 前缀 → 本地路径；`http(s)://` → 远程。
    pub fn parse(spec: &str) -> Option<Self> {
        let s = spec.trim();
        if s.is_empty() {
            return None;
        }
        if let Some(rest) = s.strip_prefix("file://") {
            return Some(Self::Local(PathBuf::from(rest)));
        }
        if s.starts_with("http://") || s.starts_with("https://") {
            return Some(Self::Http(s.to_string()));
        }
        Some(Self::Local(PathBuf::from(s)))
    }

    /// 取索引文本。本地来源完全离线；远程来源用 `curl`。
    pub fn read_index_text(&self) -> Result<String, String> {
        match self {
            Self::Local(path) => {
                // 目录 → 里面的 index.json；文件 → 直接当索引
                let file = if path.is_dir() || path.extension().is_none() {
                    let candidate = path.join("index.json");
                    if candidate.is_file() {
                        candidate
                    } else {
                        path.clone()
                    }
                } else {
                    path.clone()
                };
                std::fs::read_to_string(&file)
                    .map_err(|e| format!("读不到注册表索引 {}：{e}", file.display()))
            }
            Self::Http(url) => {
                let out = std::process::Command::new("curl")
                    .args(["-fsSL", url])
                    .output()
                    .map_err(|e| {
                        format!("远程注册表需要 `curl`（{e}）；也可以指向本地目录离线使用")
                    })?;
                if !out.status.success() {
                    return Err(format!(
                        "curl 取索引失败：{}",
                        String::from_utf8_lossy(&out.stderr).trim()
                    ));
                }
                Ok(String::from_utf8_lossy(&out.stdout).to_string())
            }
        }
    }
}

/// 解析索引 JSON。
pub fn parse_index(text: &str) -> Result<Index, String> {
    let root = zl_json::parse(text).map_err(|e| format!("索引 JSON 解析失败：{e}"))?;
    let mut index = Index::default();
    let packages = root
        .get("packages")
        .ok_or_else(|| "索引里缺少 `packages` 字段".to_string())?;
    let Json::Obj(map) = packages else {
        return Err("索引的 `packages` 必须是对象".to_string());
    };
    for (name, entry) in map {
        let git = entry
            .get("git")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("索引条目 `{name}` 缺少 `git`"))?
            .to_string();
        let mut versions = BTreeMap::new();
        if let Some(Json::Obj(vs)) = entry.get("versions") {
            for (ver, r) in vs {
                versions.insert(ver.clone(), r.as_str().unwrap_or_default().to_string());
            }
        }
        let mut commits = BTreeMap::new();
        if let Some(Json::Obj(cs)) = entry.get("commit") {
            for (ver, c) in cs {
                if let Some(sha) = c.as_str() {
                    commits.insert(ver.clone(), sha.to_string());
                }
            }
        }
        let mut yanked = std::collections::BTreeSet::new();
        if let Some(Json::Arr(ys)) = entry.get("yanked") {
            for y in ys {
                if let Some(v) = y.as_str() {
                    yanked.insert(v.to_string());
                }
            }
        }
        index.packages.insert(
            name.clone(),
            Entry {
                git,
                versions,
                commits,
                yanked,
            },
        );
    }
    Ok(index)
}

/// 版本号排序：按数字段比较（`0.10.0` > `0.9.0`）。解析不了就退化成字符串比较。
pub fn version_key(v: &str) -> Vec<u64> {
    let core = v.trim_start_matches('v');
    let mut out: Vec<u64> = core
        .split(['.', '-', '+'])
        .take(3)
        .map(|p| p.parse::<u64>().unwrap_or(0))
        .collect();
    while out.len() < 3 {
        out.push(0);
    }
    out
}

impl Index {
    /// 解析一个包：`requirement` 为空时取**最高版本**，否则取满足要求的最高版本。
    pub fn resolve(&self, name: &str, requirement: Option<&str>) -> Result<Resolved, String> {
        let entry = self
            .packages
            .get(name)
            .ok_or_else(|| format!("注册表里没有 `{name}`"))?;
        if entry.versions.is_empty() {
            return Err(format!("注册表里 `{name}` 没有可用版本"));
        }
        // 要求是不是**精确**指向某个版本（`0.2.0` / `=0.2.0` / `v0.2.0`）——
        // 决定了"下架版本"能不能被装：精确指定的可以，靠"取最高"选中的不行。
        let exact = |ver: &str| -> bool {
            let Some(req) = requirement else { return false };
            let r = req.trim();
            !r.is_empty()
                && (r == ver
                    || r == format!("={ver}")
                    || r == format!("v{ver}")
                    || r.trim_start_matches('=') == ver)
        };
        let mut candidates: Vec<(&String, &String)> = entry
            .versions
            .iter()
            .filter(|(ver, _)| {
                let matches = match requirement {
                    Some(req) if !req.trim().is_empty() => {
                        crate::standard::version_satisfies(req, ver)
                    }
                    _ => true,
                };
                // 下架版本：只在**精确**指定时才给（npm 语义）
                matches && (!entry.yanked.contains(*ver) || exact(ver))
            })
            .collect();
        if candidates.is_empty() {
            let have: Vec<&str> = entry.versions.keys().map(String::as_str).collect();
            let yanked_note = if entry.yanked.is_empty() {
                String::new()
            } else {
                format!(
                    "；已下架的版本：{}（要装就写**精确**版本号）",
                    entry.yanked.iter().cloned().collect::<Vec<_>>().join(", ")
                )
            };
            return Err(format!(
                "没有满足 `{}` 的版本（注册表里有：{}）{yanked_note}",
                requirement.unwrap_or(""),
                have.join(", ")
            ));
        }
        candidates.sort_by_key(|(ver, _)| version_key(ver));
        let (version, git_ref) = candidates.last().expect("非空");
        Ok(Resolved {
            name: name.to_string(),
            version: (*version).clone(),
            git: entry.git.clone(),
            git_ref: (*git_ref).clone(),
            // 索引钉了 commit 就用它：tag 可以被移动，commit 不会
            commit: entry.commits.get(*version).cloned(),
            yanked: entry.yanked.contains(*version),
        })
    }
}

/// 找到注册表来源：显式参数优先，其次 `$ZL_REGISTRY`。
pub fn find_registry(explicit: Option<&str>) -> Option<RegistrySource> {
    if let Some(src) = explicit {
        return RegistrySource::parse(src);
    }
    std::env::var("ZL_REGISTRY")
        .ok()
        .and_then(|v| RegistrySource::parse(&v))
}

/// 便捷入口：取索引 → 解析。
pub fn resolve_from(
    source: &RegistrySource,
    name: &str,
    requirement: Option<&str>,
) -> Result<Resolved, String> {
    let text = source.read_index_text()?;
    let index = parse_index(&text)?;
    index.resolve(name, requirement)
}

/// 目录形式的注册表（测试与本地托管用）：把条目写进 `<dir>/index.json`。
pub fn write_index(dir: &Path, index: &Index) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("建目录失败：{e}"))?;
    let mut packages = String::new();
    for (i, (name, entry)) in index.packages.iter().enumerate() {
        if i > 0 {
            packages.push_str(",\n");
        }
        let versions: Vec<String> = entry
            .versions
            .iter()
            .map(|(v, r)| {
                format!(
                    "      {}: {}",
                    zl_json::json_string(v),
                    zl_json::json_string(r)
                )
            })
            .collect();
        // `commit` / `yanked` 是**可选**字段，但一旦有就必须写出去 ——
        // 少写就是"写回索引时静默丢数据"（往返测试当场抓到过）。
        let mut extra = String::new();
        if !entry.commits.is_empty() {
            let cs: Vec<String> = entry
                .commits
                .iter()
                .map(|(v, c)| {
                    format!(
                        "        {}: {}",
                        zl_json::json_string(v),
                        zl_json::json_string(c)
                    )
                })
                .collect();
            extra.push_str(&format!(
                ",\n      \"commit\": {{\n{}\n      }}",
                cs.join(",\n")
            ));
        }
        if !entry.yanked.is_empty() {
            let ys: Vec<String> = entry
                .yanked
                .iter()
                .map(|v| zl_json::json_string(v))
                .collect();
            extra.push_str(&format!(",\n      \"yanked\": [{}]", ys.join(", ")));
        }
        packages.push_str(&format!(
            "    {}: {{\n      \"git\": {},\n      \"versions\": {{\n{}\n      }}{}\n    }}",
            zl_json::json_string(name),
            zl_json::json_string(&entry.git),
            versions.join(",\n"),
            extra
        ));
    }
    let text = format!("{{\n  \"registryVersion\": 1,\n  \"packages\": {{\n{packages}\n  }}\n}}\n");
    std::fs::write(dir.join("index.json"), text).map_err(|e| format!("写索引失败：{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Index {
        let mut index = Index::default();
        let mut versions = BTreeMap::new();
        versions.insert("0.9.0".to_string(), "v0.9.0".to_string());
        versions.insert("0.10.0".to_string(), "v0.10.0".to_string());
        versions.insert("1.0.0-rc1".to_string(), "rc1".to_string());
        index.packages.insert(
            "acme/mathx".to_string(),
            Entry {
                git: "/tmp/mathx".to_string(),
                versions,
                // 1.0.0-rc1 下架（验"取最高"会跳过它、精确指定才给）
                commits: BTreeMap::from([(
                    "0.10.0".to_string(),
                    "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef".to_string(),
                )]),
                yanked: std::collections::BTreeSet::from(["1.0.0-rc1".to_string()]),
            },
        );
        index
    }

    #[test]
    fn parses_index_json() {
        let text = r#"{
          "registryVersion": 1,
          "packages": {
            "acme/mathx": { "git": "/tmp/mathx", "versions": { "0.1.0": "v0.1.0" } }
          }
        }"#;
        let index = parse_index(text).expect("解析成功");
        let entry = index.packages.get("acme/mathx").expect("有条目");
        assert_eq!(entry.git, "/tmp/mathx");
        assert_eq!(
            entry.versions.get("0.1.0").map(String::as_str),
            Some("v0.1.0")
        );
    }

    #[test]
    fn missing_fields_are_reported() {
        assert!(parse_index("{}").is_err(), "缺 packages 应报错");
        let bad = r#"{ "packages": { "a/b": { "versions": {} } } }"#;
        assert!(parse_index(bad).is_err(), "缺 git 应报错");
    }

    /// 版本排序必须按数字段：`0.10.0` 要大于 `0.9.0`（字符串比较会错）。
    #[test]
    fn version_order_is_numeric() {
        assert!(version_key("0.10.0") > version_key("0.9.0"));
        assert!(version_key("v1.2.3") > version_key("1.2.2"));
        assert_eq!(version_key("1.2.3-alpha"), vec![1, 2, 3]);
    }

    #[test]
    fn resolves_highest_and_respects_requirement() {
        let index = sample();
        // `1.0.0-rc1` 在夹具里是**已下架**的 → "取最高"跳过它，得到 0.10.0。
        // （下架语义见 yanked_versions_are_skipped_unless_asked_exactly）
        let top = index.resolve("acme/mathx", None).expect("取最高版本");
        assert_eq!(top.version, "0.10.0", "无要求时取最高（跳过已下架）");
        assert_eq!(top.git_ref, "v0.10.0");

        let any = index
            .resolve("acme/mathx", Some(">=0.9.0"))
            .expect("满足要求");
        assert_eq!(any.version, "0.10.0", "范围要求同样跳过已下架版本");

        let pinned = index
            .resolve("acme/mathx", Some("=0.9.0"))
            .expect("精确版本");
        assert_eq!(pinned.version, "0.9.0");
        assert_eq!(pinned.git_ref, "v0.9.0");

        let none = index.resolve("acme/mathx", Some(">=9.0.0"));
        assert!(none.is_err(), "没有满足的版本应报错");
        assert!(none.unwrap_err().contains("0.10.0"), "错误里应列出可用版本");
    }

    #[test]
    fn unknown_package_is_reported() {
        let err = sample().resolve("nobody/nothing", None).unwrap_err();
        assert!(err.contains("nobody/nothing"), "{err}");
    }

    #[test]
    fn source_parsing() {
        assert_eq!(RegistrySource::parse(""), None);
        assert_eq!(
            RegistrySource::parse("file:///tmp/reg"),
            Some(RegistrySource::Local(pathlib_path("/tmp/reg")))
        );
        assert_eq!(
            RegistrySource::parse("https://example.com/index.json"),
            Some(RegistrySource::Http(
                "https://example.com/index.json".to_string()
            ))
        );
        assert_eq!(
            RegistrySource::parse("/tmp/reg"),
            Some(RegistrySource::Local(pathlib_path("/tmp/reg")))
        );
    }

    fn pathlib_path(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    /// 目录形式的索引：写出去再读回来必须一致（本地托管/测试都靠它）。
    #[test]
    fn write_then_read_round_trips() {
        let dir = std::env::temp_dir().join(format!("zl-reg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let index = sample();
        write_index(&dir, &index).expect("写索引");
        let text = std::fs::read_to_string(dir.join("index.json")).expect("读索引");
        let back = parse_index(&text).expect("解析回来");
        assert_eq!(back, index, "索引往返应一致");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **下架（yank）语义**（取自 npm）：下架 = 不再推荐给新的解析，**不是删除**。
    #[test]
    fn yanked_versions_are_skipped_unless_asked_exactly() {
        let index = sample();
        // 取最高：跳过已下架的 1.0.0-rc1 → 得到 0.10.0
        let top = index.resolve("acme/mathx", None).expect("取最高版本");
        assert_eq!(top.version, "0.10.0");
        assert!(!top.yanked);
        // 精确指定已下架的版本：允许（写进锁文件的机器要能照旧冷装）
        let exact = index
            .resolve("acme/mathx", Some("=1.0.0-rc1"))
            .expect("精确指定应允许");
        assert_eq!(exact.version, "1.0.0-rc1");
        assert!(exact.yanked);
        // 范围要求把它跳过，且错误里要点名"已下架的版本"，让人知道为什么没有
        let err = index
            .resolve("acme/mathx", Some(">=1.0.0"))
            .expect_err("范围要求不该选中下架版本");
        assert!(err.contains("已下架"), "{err}");
    }

    /// 索引钉定的精确 commit 要**带到解析结果里**（安装时直接按它取，tag 移动也伤不到）。
    #[test]
    fn pinned_commit_is_carried_through() {
        let index = sample();
        let r = index.resolve("acme/mathx", Some("=0.10.0")).expect("解析");
        assert_eq!(
            r.commit.as_deref(),
            Some("deadbeefdeadbeefdeadbeefdeadbeefdeadbeef")
        );
        // 没钉 commit 的版本 → None（退回按 ref 取）
        let r2 = index.resolve("acme/mathx", Some("=0.9.0")).expect("解析");
        assert!(r2.commit.is_none());
    }

    /// 索引 JSON 里的 `commit` / `yanked` 要能读进来。
    #[test]
    fn parses_commit_and_yanked_fields() {
        let text = r#"{
          "registryVersion": 1,
          "packages": {
            "acme/mathx": {
              "git": "/tmp/mathx",
              "versions": { "0.1.0": "v0.1.0", "0.2.0": "v0.2.0" },
              "commit": { "0.1.0": "abc123" },
              "yanked": ["0.2.0"]
            }
          }
        }"#;
        let index = parse_index(text).expect("应能解析");
        let e = &index.packages["acme/mathx"];
        assert_eq!(e.commits.get("0.1.0").map(String::as_str), Some("abc123"));
        assert!(e.yanked.contains("0.2.0"));
        // 新解析不该选中下架的 0.2.0
        assert_eq!(index.resolve("acme/mathx", None).unwrap().version, "0.1.0");
    }
}
