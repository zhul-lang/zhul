//! `zl.lock`：依赖解析结果（机器生成，别手改）。
//!
//! 分工（见 `spec/packages.md` §3.1）：
//! - `zl.toml` 写**意图**（要什么、什么版本要求、从哪来）——人写；
//! - `zl.lock` 写**解析结果**（精确来源含 commit、版本、sha256 校验和、依赖图）——`zl install` 写；
//! - `zl_deps/` 放**物化**的包。
//!
//! 格式用 JSON（而不是 TOML）的原因：它是机器生成的、要能被 CI 与别的工具直接读，
//! 而且需要嵌套结构（每个包一个对象、带依赖数组）；人类手写的清单继续用 TOML。
//!
//! **确定性**是硬要求：包按名字排序、依赖列表排序、固定缩进 —— 同样的输入必须产出
//! 逐字节相同的文件，否则每次 `zl install` 都在 diff 里制造噪声。

use std::path::{Path, PathBuf};

use zl_json::{Json, parse};

/// 锁文件版本（格式变了就 +1，便于工具判断）。
pub const LOCKFILE_VERSION: i64 = 1;

/// 一个包的来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// 本地路径（相对于**声明它的清单**所在目录）。
    Path {
        /// 原始写法（保留 `../x` 这种可读形式）。
        path: String,
    },
    /// git 仓库（`rev` 一定是解析后的精确 commit）。
    Git {
        /// 仓库地址（保留用户写的形式，便于再次拉取）。
        url: String,
        /// 精确 commit（`git rev-parse HEAD` 的结果）。
        rev: String,
        /// 标签（如果用户指定了）。
        tag: Option<String>,
        /// 分支（如果用户指定了）。
        branch: Option<String>,
    },
    /// 注册表（尚未实现；结构先占位，见 `spec/packages.md` §8）。
    Registry {
        /// 注册表地址。
        registry: String,
        /// 解析出的精确版本。
        version: String,
    },
}

impl Source {
    /// 一句话描述（给人看，也用于 `zl list`）。
    pub fn describe(&self) -> String {
        match self {
            Source::Path { path } => format!("path:{path}"),
            Source::Git { url, rev, tag, .. } => match tag {
                Some(t) => format!("git:{url}#{t} ({})", &rev[..rev.len().min(8)]),
                None => format!("git:{url}#{}", &rev[..rev.len().min(8)]),
            },
            Source::Registry { registry, version } => format!("registry:{registry}@{version}"),
        }
    }

    fn from_json(v: &Json) -> Result<Source, String> {
        let kind = v.str_at("kind").ok_or("来源缺少 kind")?;
        match kind {
            "path" => Ok(Source::Path {
                path: v.str_at("path").unwrap_or_default().to_string(),
            }),
            "git" => Ok(Source::Git {
                url: v.str_at("url").unwrap_or_default().to_string(),
                rev: v.str_at("rev").unwrap_or_default().to_string(),
                tag: v.str_at("tag").map(str::to_string),
                branch: v.str_at("branch").map(str::to_string),
            }),
            "registry" => Ok(Source::Registry {
                registry: v.str_at("registry").unwrap_or_default().to_string(),
                version: v.str_at("version").unwrap_or_default().to_string(),
            }),
            other => Err(format!("未知的来源种类：{other}")),
        }
    }
}

/// 锁文件里的一个包。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedPackage {
    /// 包名（`命名空间/名字`）。
    pub name: String,
    /// 包自己清单里声明的版本。
    pub version: String,
    /// 来源。
    pub source: Source,
    /// 内容校验和（`sha256-…`）。
    pub checksum: String,
    /// 直接依赖（包名，已排序）。
    pub dependencies: Vec<String>,
}

/// `zl.lock`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lock {
    /// 生成这个锁文件的工具链版本（只作参考，不参与判断）。
    pub toolchain: String,
    /// 包列表（按名字排序）。
    pub packages: Vec<LockedPackage>,
}

impl Default for Lock {
    fn default() -> Self {
        Lock {
            toolchain: env!("CARGO_PKG_VERSION").to_string(),
            packages: Vec::new(),
        }
    }
}

impl Lock {
    /// 按名字取包。
    pub fn get(&self, name: &str) -> Option<&LockedPackage> {
        self.packages.iter().find(|p| p.name == name)
    }

    /// 序列化（确定性）。
    pub fn to_text(&self) -> String {
        let mut pkgs = self.packages.clone();
        pkgs.sort_by(|a, b| a.name.cmp(&b.name));
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str(&format!("  \"lockfileVersion\": {LOCKFILE_VERSION},\n"));
        out.push_str(&format!(
            "  \"toolchain\": {},\n",
            zl_json::json_string(&self.toolchain)
        ));
        out.push_str("  \"packages\": [");
        for (i, p) in pkgs.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("\n    {\n");
            out.push_str(&format!(
                "      \"name\": {},\n",
                zl_json::json_string(&p.name)
            ));
            out.push_str(&format!(
                "      \"version\": {},\n",
                zl_json::json_string(&p.version)
            ));
            out.push_str(&format!(
                "      \"checksum\": {},\n",
                zl_json::json_string(&p.checksum)
            ));
            let src = match &p.source {
                Source::Path { path } => format!(
                    "{{ \"kind\": \"path\", \"path\": {} }}",
                    zl_json::json_string(path)
                ),
                Source::Git {
                    url,
                    rev,
                    tag,
                    branch,
                } => {
                    let mut s = format!(
                        "{{ \"kind\": \"git\", \"url\": {}, \"rev\": {}",
                        zl_json::json_string(url),
                        zl_json::json_string(rev)
                    );
                    if let Some(t) = tag {
                        s.push_str(&format!(", \"tag\": {}", zl_json::json_string(t)));
                    }
                    if let Some(b) = branch {
                        s.push_str(&format!(", \"branch\": {}", zl_json::json_string(b)));
                    }
                    s.push_str(" }");
                    s
                }
                Source::Registry { registry, version } => format!(
                    "{{ \"kind\": \"registry\", \"registry\": {}, \"version\": {} }}",
                    zl_json::json_string(registry),
                    zl_json::json_string(version)
                ),
            };
            out.push_str(&format!("      \"source\": {src},\n"));
            let mut deps = p.dependencies.clone();
            deps.sort();
            let dep_list: Vec<String> = deps.iter().map(|d| zl_json::json_string(d)).collect();
            out.push_str(&format!(
                "      \"dependencies\": [{}]\n",
                dep_list.join(", ")
            ));
            out.push_str("    }");
        }
        if !pkgs.is_empty() {
            out.push('\n');
            out.push_str("  ");
        }
        out.push_str("]\n}\n");
        out
    }

    /// 解析。
    pub fn parse(text: &str) -> Result<Lock, String> {
        let v = parse(text).map_err(|e| e.to_string())?;
        let version = v.int_at("lockfileVersion").unwrap_or(LOCKFILE_VERSION);
        if version != LOCKFILE_VERSION {
            return Err(format!(
                "锁文件版本 {version} 与当前工具链支持的 {LOCKFILE_VERSION} 不一致（重新跑 zl install）"
            ));
        }
        let toolchain = v.str_at("toolchain").unwrap_or("").to_string();
        let mut packages = Vec::new();
        for item in v.arr_at("packages").cloned().unwrap_or_default() {
            let name = item
                .str_at("name")
                .ok_or("锁文件里的包缺少 name")?
                .to_string();
            let version = item.str_at("version").unwrap_or("0.0.0").to_string();
            let checksum = item.str_at("checksum").unwrap_or("").to_string();
            let source_json = item.get("source").ok_or("锁文件里的包缺少 source")?;
            let source = Source::from_json(source_json)?;
            let mut dependencies: Vec<String> = item
                .arr_at("dependencies")
                .map(|v| v.as_slice())
                .unwrap_or(&[])
                .iter()
                .filter_map(|d| d.as_str().map(str::to_string))
                .collect();
            dependencies.sort();
            packages.push(LockedPackage {
                name,
                version,
                source,
                checksum,
                dependencies,
            });
        }
        packages.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(Lock {
            toolchain,
            packages,
        })
    }
}

/// 读取锁文件（不存在返回 `None`）。
pub fn read_lock(dir: &Path) -> Result<Option<Lock>, String> {
    let path = dir.join("zl.lock");
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}：{e}", path.display()))?;
    Lock::parse(&text).map(Some)
}

/// 写入锁文件（内容不变则不写，避免无意义的 mtime 变化）。
pub fn write_lock(dir: &Path, lock: &Lock) -> Result<bool, String> {
    let path = dir.join("zl.lock");
    let text = lock.to_text();
    if path.is_file() && std::fs::read_to_string(&path).unwrap_or_default() == text {
        return Ok(false);
    }
    std::fs::write(&path, text).map_err(|e| format!("{}：{e}", path.display()))?;
    Ok(true)
}

/// 算出包目录的**内容校验和**。
///
/// 规则：把目录下所有文件的**相对路径 + 内容**按路径排序后喂给 sha256；
/// 跳过 `.git` / `target` / `zl_deps`（构建产物与仓库元数据不属于包内容）。
/// 这样校验和只反映"包是什么"，不受克隆方式与构建影响。
pub fn checksum_of(dir: &Path) -> Result<String, String> {
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    collect_files(dir, dir, &mut files)?;
    files.sort();
    let mut buf: Vec<u8> = Vec::new();
    for (rel, path) in &files {
        buf.extend_from_slice(rel.as_bytes());
        buf.push(0);
        let data = std::fs::read(path).map_err(|e| format!("{}：{e}", path.display()))?;
        buf.extend_from_slice(&(data.len() as u64).to_le_bytes());
        buf.extend_from_slice(&data);
    }
    Ok(crate::sha256::digest_hex(&buf))
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}：{e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" || name == "target" || name == "zl_deps" {
            continue;
        }
        if path.is_dir() {
            collect_files(root, &path, out)?;
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, path));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Lock {
        Lock {
            toolchain: "0.3.0".to_string(),
            packages: vec![
                LockedPackage {
                    name: "zhul/bluepill".to_string(),
                    version: "0.1.0".to_string(),
                    source: Source::Path {
                        path: "../../../chip/st".to_string(),
                    },
                    checksum: "sha256-abc".to_string(),
                    dependencies: vec!["st/stm32f103c8t6".to_string()],
                },
                LockedPackage {
                    name: "acme/lcd".to_string(),
                    version: "0.2.0".to_string(),
                    source: Source::Git {
                        url: "https://github.com/acme/lcd".to_string(),
                        rev: "0f1e2d3a4b5c6d7e8f90".to_string(),
                        tag: Some("v0.2.0".to_string()),
                        branch: None,
                    },
                    checksum: "sha256-def".to_string(),
                    dependencies: vec![],
                },
            ],
        }
    }

    #[test]
    fn round_trip_is_stable_and_sorted() {
        // `parse` 会按名字排序，所以先把样本排好再比（锁文件的顺序不是语义）
        let mut lock = sample();
        lock.packages.sort_by(|a, b| a.name.cmp(&b.name));
        let text = lock.to_text();
        // 包按名字排序：acme/lcd 在前
        let acme = text.find("acme/lcd").expect("应有 acme/lcd");
        let blu = text.find("zhul/bluepill").expect("应有 zhul/bluepill");
        assert!(acme < blu, "锁文件必须按名字排序");
        // 解析回来完全相等
        let back = Lock::parse(&text).expect("应能解析");
        assert_eq!(back, lock);
        // 再序列化逐字节相同（确定性）
        assert_eq!(back.to_text(), text);
    }

    #[test]
    fn wrong_lockfile_version_is_rejected() {
        let text = "{\"lockfileVersion\": 99, \"packages\": []}";
        let err = Lock::parse(text).unwrap_err();
        assert!(err.contains("锁文件版本"), "{err}");
    }

    #[test]
    fn checksum_tracks_content_and_ignores_build_dirs() {
        let dir = std::env::temp_dir().join(format!("zl-lock-cksum-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("target")).unwrap();
        std::fs::write(dir.join("zl.toml"), "name = \"a\"\n").unwrap();
        std::fs::write(dir.join("src/lib.zl"), "pub fn f() -> u16 { 1u16 }\n").unwrap();
        let a = checksum_of(&dir).unwrap();

        // 构建产物不影响校验和
        std::fs::write(dir.join("target/junk"), "x").unwrap();
        assert_eq!(checksum_of(&dir).unwrap(), a);

        // 包内容变了，校验和必须变
        std::fs::write(dir.join("src/lib.zl"), "pub fn f() -> u16 { 2u16 }\n").unwrap();
        assert_ne!(checksum_of(&dir).unwrap(), a);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
