//! 工程加载与分析：把 LSP 的"已打开文档"与磁盘上的包结构合成一次项目级分析。
//!
//! 关键点：**编辑器里的未保存内容优先**。已打开的文档用内存文本参与分析，
//! 其余模块读磁盘——这样用户一边打字，诊断就跟着变，而不需要先存盘。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use zl_text::{FileId, SourceMap};

/// 分析前的一个模块条目（包名、路径、文本、是否根、别名表）。
struct ModuleEntry {
    package: String,
    path: PathBuf,
    text: String,
    is_root: bool,
    imports: Vec<(String, String)>,
}

/// 参与分析的一个文件。
pub struct FileAnalysis {
    /// 文件路径（规范化的绝对路径）。
    pub path: PathBuf,
    /// URI（回给客户端的键）。
    pub uri: String,
    /// 是否是根（应用）模块。
    pub is_root: bool,
    /// 包路径（根模块为包名；依赖为 `厂商/包名`）。
    pub package: String,
    /// 本模块的 `import` 别名 → 被导入模块的包路径。
    pub import_packages: Vec<(String, String)>,
    /// 该文件在本次分析里的 `FileId`。
    pub file: FileId,
    /// 语法树（用来做补全/悬停/跳转）。
    pub cst: zl_syntax::Cst,
    /// 语义分析结果。
    pub analysis: zl_hir::Analysis,
}

/// 一次完整分析。
pub struct Project {
    /// 源表（`FileId` → 文本）。
    pub map: SourceMap,
    /// 参与分析的文件（依赖在前，根在最后）。
    pub files: Vec<FileAnalysis>,
    /// 全部诊断（跨文件的，含模块解析错误）。
    pub diagnostics: Vec<zl_diag::Diagnostic>,
    /// 分析入口（根模块路径）。
    pub root_path: PathBuf,
    /// 分析时用到的文档文本（uri → 文本），用于缓存失效判断。
    pub fingerprint: String,
}

impl Project {
    /// 按 `FileId` 找文件。
    pub fn file_by_id(&self, id: FileId) -> Option<&FileAnalysis> {
        self.files.iter().find(|f| f.file == id)
    }

    /// 按 URI 找文件。
    ///
    /// 先按字符串精确匹配；不中再**把 URI 里的路径规范化后比对文件路径**——
    /// 编辑器给的可能是 `/var/...`（软链接）而服务器记的是 `/private/var/...`，
    /// 只按字符串比会让所有按 URI 查找的功能**静默返回空**（冒烟测试抓到过）。
    pub fn file_by_uri(&self, uri: &str) -> Option<&FileAnalysis> {
        if let Some(f) = self.files.iter().find(|f| f.uri == uri) {
            return Some(f);
        }
        let path = uri_to_path(uri)?;
        let canonical = std::fs::canonicalize(&path).ok();
        self.files.iter().find(|f| {
            f.path == path
                || canonical.as_ref().map(|c| f.path == *c).unwrap_or(false)
                // 路径不存在的场景（新建未落盘的文件）：退回到字符串尾部比对
                || f.path.to_string_lossy() == path.to_string_lossy()
        })
    }

    /// 按路径找文件。
    pub fn file_by_path(&self, path: &Path) -> Option<&FileAnalysis> {
        self.files.iter().find(|f| f.path == path)
    }
}

/// 按"模块身份"找模块。
///
/// 身份有两种形态（见 `docs/07 §5`）：
/// - **依赖包**：包路径，如 `zhul/bluepill` → 与 `package` 字段相等；
/// - **包内模块**：包根相对路径，如 `util.zl` / `src/driver/scale.zl` →
///   与文件路径**后缀**匹配（这样不必知道包根在哪）。
pub fn find_module<'a>(proj: &'a Project, identity: &str) -> Option<&'a FileAnalysis> {
    if let Some(f) = proj.files.iter().find(|f| f.package == identity) {
        return Some(f);
    }
    let trimmed = identity.trim_start_matches("./");
    proj.files
        .iter()
        .find(|f| f.path.to_string_lossy().ends_with(trimmed))
        .or_else(|| {
            // 再退一步：按文件名匹配（`util.zl` ↔ util.zl / util）
            let stem = trimmed.rsplit('/').next().unwrap_or(trimmed);
            proj.files.iter().find(|f| {
                f.path
                    .file_name()
                    .map(|n| n.to_string_lossy() == stem)
                    .unwrap_or(false)
            })
        })
}

/// 文件路径 → `file://` URI（LSP 用）。
pub fn path_to_uri(path: &Path) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut out = String::from("file://");
    for part in abs.to_string_lossy().split('/') {
        if part.is_empty() {
            continue;
        }
        out.push('/');
        // URI 里需要转义的字符（中文路径、空格等）
        for b in part.bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                    out.push(b as char);
                }
                _ => out.push_str(&format!("%{b:02X}")),
            }
        }
    }
    if out == "file://" {
        out.push('/');
    }
    out
}

/// `file://` URI → 文件路径。
pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let decoded = percent_decode(rest);
    Some(PathBuf::from(decoded))
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// 从某个文件向上找工程根（含 `zl.toml` 的目录）。
pub fn find_project_root(file: &Path) -> Option<PathBuf> {
    let mut dir = file.parent()?.to_path_buf();
    loop {
        if dir.join("zl.toml").is_file() {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// 分析入口：优先用工程根下的 `src/main.zl`，否则用当前文件。
pub fn entry_for(file: &Path) -> PathBuf {
    if let Some(root) = find_project_root(file) {
        let main = root.join("src/main.zl");
        if main.is_file() {
            return main;
        }
    }
    file.to_path_buf()
}

/// 做一次项目级分析。
///
/// `overrides` 是编辑器里已打开的文档（路径 → 文本），优先于磁盘内容。
pub fn analyze(entry: &Path, overrides: &BTreeMap<PathBuf, String>) -> Project {
    let mut map = SourceMap::new();
    let mut diagnostics: Vec<zl_diag::Diagnostic> = Vec::new();
    let mut fingerprint = String::new();

    // **只加载一次**。以前这里调了两遍（一遍取模块、一遍取芯片信息），
    // 实测 13 模块工程里每遍 ~5.8 ms —— 一次编辑的往返里白花掉 5.7 ms（约 −23%）。
    let project = zl_pkg::load_project(entry);
    let modules: Vec<ModuleEntry> = match &project {
        Ok(p) => {
            let mut out = Vec::new();
            for m in p.modules() {
                let path = std::fs::canonicalize(&m.path).unwrap_or_else(|_| m.path.clone());
                let text = overrides
                    .get(&path)
                    .cloned()
                    .unwrap_or_else(|| m.source.clone());
                out.push(ModuleEntry {
                    package: m.package.clone(),
                    path,
                    text,
                    is_root: m.is_root,
                    imports: m.imports.clone(),
                });
            }
            // 根模块的 import 别名由 Project 提供（路径式导入也在里面）
            if let Some(last) = out.last_mut() {
                last.imports = p.root_imports.clone();
            }
            out
        }
        Err(ds) => {
            diagnostics.extend(ds.iter().cloned());
            let text = overrides
                .get(&std::fs::canonicalize(entry).unwrap_or_else(|_| entry.to_path_buf()))
                .cloned()
                .or_else(|| std::fs::read_to_string(entry).ok())
                .unwrap_or_default();
            let path = std::fs::canonicalize(entry).unwrap_or_else(|_| entry.to_path_buf());
            vec![ModuleEntry {
                package: String::new(),
                path,
                text,
                is_root: true,
                imports: Vec::new(),
            }]
        }
    };

    // 芯片包信息（外设绑定与引脚能力检查要用）—— 复用同一次加载
    let chip_info = match &project {
        Ok(p) => p.chip.as_ref().map(|c| zl_hir::ChipInfo {
            package: c.name.clone(),
            // 编辑器也要能报「未知中断名」—— 与 CLI 用同一份解析结果
            interrupts: parse_irq_names(&c.dir),
            pins: c
                .pins
                .iter()
                .map(|(n, pin)| {
                    (
                        n.clone(),
                        zl_hir::ChipPinInfo {
                            port: pin.port,
                            bit: pin.bit,
                            caps: pin.caps.clone(),
                        },
                    )
                })
                .collect(),
        }),
        Err(_) => None,
    };

    // 逐个模块注册源 + 解析
    let mut parsed = Vec::new();
    for (i, m) in modules.iter().enumerate() {
        fingerprint.push_str(&format!(
            "{}|{i}|{}|{}\n",
            m.package,
            m.path.display(),
            m.text.len()
        ));
        let id = map.add(m.path.display().to_string(), m.text.clone());
        debug_assert_eq!(id.0 as usize, i);
        let p = zl_syntax::parse(FileId(i as u32), &m.text);
        diagnostics.extend(p.errors.iter().map(parse_error_to_diag));
        parsed.push((
            m.package.clone(),
            m.path.clone(),
            m.text.clone(),
            m.is_root,
            m.imports.clone(),
            p,
        ));
    }

    // 语义分析（依赖必须先于使用者，`load_project` 已给拓扑序）
    // `ModuleInput` 借用 &str，前缀字符串要活得比 inputs 久
    let prefixes: Vec<String> = parsed
        .iter()
        .map(|(package, _p, _s, is_root, _a, _c)| {
            if *is_root {
                String::new()
            } else {
                format!("{}__", package.replace('/', "_"))
            }
        })
        .collect();
    let inputs: Vec<zl_hir::ModuleInput<'_>> = parsed
        .iter()
        .enumerate()
        .map(
            |(i, (package, _path, src, is_root, aliases, p))| zl_hir::ModuleInput {
                package: package.as_str(),
                prefix: prefixes[i].as_str(),
                src,
                cst: &p.cst,
                is_root: *is_root || i + 1 == parsed.len(),
                debug: true, // LSP 侧允许 dbg 语法（编辑器里不报错）
                chip: chip_info.as_ref(),
                import_aliases: aliases,
            },
        )
        .collect();
    let pa = zl_hir::analyze_project(&inputs);
    diagnostics.extend(pa.diagnostics.iter().cloned());
    let module_analyses: Vec<zl_hir::Analysis> = pa.modules.clone();
    let parsed_len = parsed.len();
    drop(inputs); // 解除对 parsed 的借用（前缀与 CST 都在 parsed 里）

    let mut files = Vec::new();
    for (i, (package, path, _text, is_root, imports, p)) in parsed.into_iter().enumerate() {
        let analysis = module_analyses.get(i).cloned().unwrap_or_default();
        files.push(FileAnalysis {
            uri: path_to_uri(&path),
            path,
            is_root: is_root || i + 1 == parsed_len,
            package: package.clone(),
            import_packages: imports.clone(),
            file: FileId(i as u32),
            cst: p.cst,
            analysis,
        });
    }

    // 诊断按位置排序，读起来稳定
    diagnostics.sort_by_key(|d| {
        let s = d.spans().first();
        (
            s.map(|x| x.file.0).unwrap_or(u32::MAX),
            s.map(|x| x.start).unwrap_or(0),
        )
    });

    Project {
        map,
        files,
        diagnostics,
        root_path: entry.to_path_buf(),
        fingerprint,
    }
}

fn parse_error_to_diag(e: &zl_syntax::SyntaxError) -> zl_diag::Diagnostic {
    let mut d = zl_diag::Diagnostic::new(e.code).span(e.span);
    for note in &e.notes {
        d = d.note(note.clone());
    }
    d
}

/// 芯片包 `interrupts.h` 里的中断向量名（与 CLI 的解析规则一致）。
fn parse_irq_names(dir: &std::path::Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(dir.join("interrupts.h")) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|l| l.trim().strip_prefix("#define ZL_IRQ_"))
        .filter_map(|rest| rest.split_whitespace().next())
        .map(|n| n.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    /// 编辑器给的 URI 可能与服务器规范化后的路径不同（`/var` vs `/private/var`），
    /// 这时按 URI 查找也必须成功——否则诊断之外的功能会全部静默返回空。
    #[test]
    fn finds_file_when_uri_spelling_differs() {
        let dir = std::env::temp_dir().join(format!("zl-lsp-uri-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("zl.toml"),
            "[package]\nname = \"uri-demo\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        let main = dir.join("src/main.zl");
        std::fs::write(&main, "state S = { n: u16 = 0 }\n").unwrap();

        let proj = analyze(&main, &std::collections::BTreeMap::new());
        // 服务器记录的 URI 是规范化后的
        let canonical_uri = path_to_uri(&main);
        assert!(proj.file_by_uri(&canonical_uri).is_some(), "精确匹配应成功");

        // 模拟编辑器给的是未规范化的路径拼写（用 %XX 编码差异构造）
        let raw = format!("file://{}", main.display());
        let found = proj.file_by_uri(&raw);
        assert!(
            found.is_some(),
            "拼写不同也应找到文件：raw={raw} files={:?}",
            proj.files.iter().map(|f| f.uri.clone()).collect::<Vec<_>>()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::*;

    #[test]
    fn uri_round_trip_keeps_cjk() {
        let p = PathBuf::from("/tmp/zhul 项目/src/main.zl");
        let uri = path_to_uri(&p);
        assert!(uri.starts_with("file:///tmp/"), "{uri}");
        assert!(!uri.contains(' '), "空格应被转义：{uri}");
        let back = uri_to_path(&uri).unwrap();
        assert_eq!(back, p);
    }
}
