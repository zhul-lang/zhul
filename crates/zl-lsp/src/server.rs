//! LSP 服务器：状态、消息分发与 stdio 主循环。
//!
//! 设计要点：
//! - **纯函数式分发**：`Server::handle` 收一条消息、返回要发的消息列表，
//!   不碰 IO —— 这样测试可以直接驱动协议，不需要起进程；
//! - **按需重算**：文档变更只置脏标记，下一次请求才重跑项目级分析；
//! - **诊断落在正确的文件上**：跨模块诊断按 `FileId` 映射回各自 URI。

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::features;
use crate::json::Json;
use crate::project::{self, Project};
use crate::transport::{Position, read_message, write_message};

/// 服务器状态。
pub struct Server {
    /// 已打开的文档：URI → 文本。
    docs: BTreeMap<String, String>,
    /// 工作区根（`initialize` 的 rootUri 或从文档路径推断）。
    root: Option<PathBuf>,
    /// 最近一次分析。
    analysis: Option<Project>,
    /// 文档自上次分析后是否变过。
    dirty: bool,
    /// 是否收到过 `shutdown`。
    shutdown: bool,
    /// 是否退出主循环（`exit` 通知）。
    pub exited: bool,
    /// 客户端支持的能力（暂不细分，保留字段）。
    client_name: String,
}

impl Default for Server {
    fn default() -> Self {
        Self::new()
    }
}

impl Server {
    /// 新建服务器。
    pub fn new() -> Self {
        Self {
            docs: BTreeMap::new(),
            root: None,
            analysis: None,
            dirty: true,
            shutdown: false,
            exited: false,
            client_name: String::new(),
        }
    }

    /// 已打开文档数（测试用）。
    pub fn open_docs(&self) -> usize {
        self.docs.len()
    }

    /// 处理一条消息，返回要发送的消息。
    pub fn handle(&mut self, msg: &Json) -> Vec<Json> {
        let method = msg.str_at("method").unwrap_or_default().to_string();
        let id = msg.get("id").cloned();
        match method.as_str() {
            "initialize" => {
                self.client_name = msg
                    .get("params")
                    .and_then(|p| p.get("clientInfo"))
                    .and_then(|c| c.str_at("name"))
                    .unwrap_or("")
                    .to_string();
                self.root = msg
                    .get("params")
                    .and_then(|p| p.str_at("rootUri"))
                    .and_then(project::uri_to_path)
                    .or_else(|| {
                        msg.get("params")
                            .and_then(|p| p.arr_at("workspaceFolders"))
                            .and_then(|f| f.first())
                            .and_then(|f| f.str_at("uri"))
                            .and_then(project::uri_to_path)
                    });
                vec![self.respond(id, initialize_result())]
            }
            "initialized" => Vec::new(),
            "shutdown" => {
                self.shutdown = true;
                vec![self.respond(id, Json::Null)]
            }
            "exit" => {
                self.exited = true;
                Vec::new()
            }
            "textDocument/didOpen" => {
                if let Some(doc) = msg.get("params").and_then(|p| p.get("textDocument")) {
                    if let (Some(uri), Some(text)) = (doc.str_at("uri"), doc.str_at("text")) {
                        self.docs.insert(uri.to_string(), text.to_string());
                        self.dirty = true;
                    }
                }
                self.diagnostics()
            }
            "textDocument/didChange" => {
                if let Some(params) = msg.get("params") {
                    if let Some(doc) = params.get("textDocument") {
                        if let Some(uri) = doc.str_at("uri") {
                            // 全量同步（capabilities 里声明 sync = Full）
                            let text = params
                                .arr_at("contentChanges")
                                .and_then(|c| c.last())
                                .and_then(|c| c.str_at("text"))
                                .unwrap_or_default()
                                .to_string();
                            // **只有内容真的变了才算脏**。
                            //
                            // 编辑器会发"内容没变"的同步：撤销回原文、保存、格式化往返……
                            // 以前无条件置脏 → 这些事件每次都触发一次全工程重新分析（实测
                            // 13 模块工程里每次 25 ms，且与真改动一样贵）。现在同样的内容直接短掉。
                            let changed =
                                self.docs.get(uri).map(|old| old != &text).unwrap_or(true);
                            if changed {
                                self.docs.insert(uri.to_string(), text);
                                self.dirty = true;
                            }
                        }
                    }
                }
                self.diagnostics()
            }
            "textDocument/didClose" => {
                if let Some(doc) = msg.get("params").and_then(|p| p.get("textDocument")) {
                    if let Some(uri) = doc.str_at("uri") {
                        self.docs.remove(uri);
                        self.dirty = true;
                    }
                }
                self.diagnostics()
            }
            "textDocument/completion" => {
                self.ensure_analysis();
                let Some(proj) = self.proj() else {
                    return vec![self.respond(id, Json::Arr(Vec::new()))];
                };
                let Some((file, text, pos)) = locate(proj, msg) else {
                    return vec![self.respond(id, Json::Arr(Vec::new()))];
                };
                let items = features::completion(proj, file, text, pos);
                vec![self.respond(
                    id,
                    Json::obj([
                        ("isIncomplete", Json::Bool(false)),
                        ("items", Json::Arr(items)),
                    ]),
                )]
            }
            "textDocument/hover" => {
                self.ensure_analysis();
                let Some(proj) = self.proj() else {
                    return vec![self.respond(id, Json::Null)];
                };
                let Some((file, text, pos)) = locate(proj, msg) else {
                    return vec![self.respond(id, Json::Null)];
                };
                let hover = features::hover(proj, file, text, pos);
                vec![self.respond(id, hover.unwrap_or(Json::Null))]
            }
            "textDocument/definition" => {
                self.ensure_analysis();
                let Some(proj) = self.proj() else {
                    return vec![self.respond(id, Json::Null)];
                };
                let Some((file, text, pos)) = locate(proj, msg) else {
                    return vec![self.respond(id, Json::Null)];
                };
                let def = features::definition(proj, file, text, pos);
                vec![self.respond(id, def.unwrap_or(Json::Null))]
            }
            "textDocument/references" => {
                self.ensure_analysis();
                let Some(proj) = self.proj() else {
                    return vec![self.respond(id, Json::Arr(Vec::new()))];
                };
                let Some((file, text, pos)) = locate(proj, msg) else {
                    return vec![self.respond(id, Json::Arr(Vec::new()))];
                };
                let include_decl = msg
                    .get("params")
                    .and_then(|p| p.get("context"))
                    .and_then(|c| c.bool_at("includeDeclaration"))
                    .unwrap_or(true);
                let refs = features::references(proj, file, text, pos, include_decl);
                vec![self.respond(id, Json::Arr(refs))]
            }
            "textDocument/prepareRename" => {
                self.ensure_analysis();
                let Some(proj) = self.proj() else {
                    return vec![self.respond(id, Json::Null)];
                };
                let Some((file, text, pos)) = locate(proj, msg) else {
                    return vec![self.respond(id, Json::Null)];
                };
                let prep = features::prepare_rename(proj, file, text, pos);
                vec![self.respond(id, prep.unwrap_or(Json::Null))]
            }
            "textDocument/rename" => {
                self.ensure_analysis();
                let Some(proj) = self.proj() else {
                    return vec![self.error(id, -32602, "工程未就绪，无法重命名")];
                };
                let Some((file, text, pos)) = locate(proj, msg) else {
                    return vec![self.error(id, -32602, "缺少有效的文档或位置参数")];
                };
                let new_name = msg
                    .get("params")
                    .and_then(|p| p.str_at("newName"))
                    .unwrap_or_default();
                match features::rename(proj, file, text, pos, new_name) {
                    Ok(edit) => vec![self.respond(id, edit)],
                    Err(reason) => vec![self.error(id, -32602, &reason)],
                }
            }
            "textDocument/semanticTokens/full" => {
                self.ensure_analysis();
                let Some(proj) = self.proj() else {
                    return vec![self.respond(id, Json::obj([("data", Json::Arr(Vec::new()))]))];
                };
                let Some((file, text)) = file_of(proj, msg) else {
                    return vec![self.respond(id, Json::obj([("data", Json::Arr(Vec::new()))]))];
                };
                vec![self.respond(id, features::semantic_tokens_full(file, text))]
            }
            "textDocument/documentSymbol" => {
                self.ensure_analysis();
                let Some(proj) = self.proj() else {
                    return vec![self.respond(id, Json::Arr(Vec::new()))];
                };
                // 整文件请求没有 `position`，只按 URI 定位
                let Some((file, text)) = file_of(proj, msg) else {
                    return vec![self.respond(id, Json::Arr(Vec::new()))];
                };
                vec![self.respond(id, Json::Arr(features::document_symbols(file, text)))]
            }
            "textDocument/formatting" => {
                let uri = doc_uri(msg).unwrap_or_default();
                let Some(text) = self.docs.get(uri).cloned() else {
                    return vec![self.respond(id, Json::Arr(Vec::new()))];
                };
                match features::format(&text) {
                    Some(formatted) => {
                        let idx = crate::transport::LineIndex::new(&text);
                        let end_line = idx.line_count().saturating_sub(1) as u32;
                        let end_char = text
                            .lines()
                            .last()
                            .map(|l| l.encode_utf16().count() as u32)
                            .unwrap_or(0);
                        vec![self.respond(
                            id,
                            Json::Arr(vec![Json::obj([
                                (
                                    "range",
                                    Json::obj([
                                        (
                                            "start",
                                            Json::obj([
                                                ("line", Json::int(0)),
                                                ("character", Json::int(0)),
                                            ]),
                                        ),
                                        (
                                            "end",
                                            Json::obj([
                                                ("line", Json::int(end_line)),
                                                ("character", Json::int(end_char)),
                                            ]),
                                        ),
                                    ]),
                                ),
                                ("newText", Json::str(formatted)),
                            ])]),
                        )]
                    }
                    None => vec![self.respond(id, Json::Arr(Vec::new()))],
                }
            }
            // 未实现的请求：按规范回 `MethodNotFound`，而不是静默不回
            other if id.is_some() && !other.is_empty() => {
                vec![self.error(id, -32601, &format!("未实现的方法：{other}"))]
            }
            _ => Vec::new(),
        }
    }

    /// 确保分析结果是最新的（文档变过才重算）。
    fn ensure_analysis(&mut self) {
        if self.analysis.is_none() || self.dirty {
            let overrides: BTreeMap<PathBuf, String> = self
                .docs
                .iter()
                .filter_map(|(uri, text)| {
                    project::uri_to_path(uri).map(|p| (canonical(&p), text.clone()))
                })
                .collect();
            let entry = self
                .docs
                .keys()
                .filter_map(|u| project::uri_to_path(u))
                .map(|p| project::entry_for(&p))
                .next()
                .or_else(|| self.root.clone().map(|r| r.join("src/main.zl")))
                .unwrap_or_else(|| PathBuf::from("src/main.zl"));
            self.analysis = Some(project::analyze(&entry, &overrides));
            self.dirty = false;
        }
    }

    /// 只读访问当前分析结果。
    fn proj(&self) -> Option<&Project> {
        self.analysis.as_ref()
    }

    /// 生成全部诊断通知（按文件分组）。
    fn diagnostics(&mut self) -> Vec<Json> {
        self.ensure_analysis();
        let Some(proj) = self.proj() else {
            return Vec::new();
        };
        let mut by_file: BTreeMap<String, Vec<Json>> = BTreeMap::new();
        for file in &proj.files {
            by_file.entry(file.uri.clone()).or_default();
        }
        for d in &proj.diagnostics {
            let (uri, range) = match d.spans().first() {
                Some(span) => match proj.file_by_id(span.file) {
                    Some(file) => {
                        let text = proj
                            .map
                            .get(file.file)
                            .map(|f| f.text())
                            .unwrap_or_default();
                        let idx = crate::transport::LineIndex::new(text);
                        let start = idx.position(text, span.start);
                        let end = idx.position(text, span.end.max(span.start));
                        (file.uri.clone(), range_json(start, end))
                    }
                    None => continue,
                },
                None => {
                    // 没有位置的（包解析等）：落到根文件开头
                    let root = proj.files.last().map(|f| f.uri.clone()).unwrap_or_default();
                    (root, range_json(Position::new(0, 0), Position::new(0, 1)))
                }
            };
            let severity = match d.severity() {
                zl_diag::Severity::Error => 1,
                zl_diag::Severity::Warning => 2,
            };
            let mut o = vec![
                ("range", range),
                ("severity", Json::int(severity)),
                ("code", Json::str(d.code())),
                ("source", Json::str("zl")),
                ("message", Json::str(d.message())),
            ];
            if !d.notes().is_empty() {
                o.push((
                    "relatedInformation",
                    Json::Arr(
                        d.notes()
                            .iter()
                            .map(|n| {
                                Json::obj([
                                    (
                                        "location",
                                        Json::obj([
                                            ("uri", Json::str("")),
                                            (
                                                "range",
                                                range_json(
                                                    Position::new(0, 0),
                                                    Position::new(0, 1),
                                                ),
                                            ),
                                        ]),
                                    ),
                                    ("message", Json::str(n.clone())),
                                ])
                            })
                            .collect(),
                    ),
                ));
            }
            by_file.entry(uri).or_default().push(Json::obj(o));
        }
        by_file
            .into_iter()
            .map(|(uri, items)| {
                notification(
                    "textDocument/publishDiagnostics",
                    Json::obj([("uri", Json::str(uri)), ("diagnostics", Json::Arr(items))]),
                )
            })
            .collect()
    }

    fn respond(&self, id: Option<Json>, result: Json) -> Json {
        Json::obj([
            ("jsonrpc", Json::str("2.0")),
            ("id", id.unwrap_or(Json::Null)),
            ("result", result),
        ])
    }

    fn error(&self, id: Option<Json>, code: i64, message: &str) -> Json {
        Json::obj([
            ("jsonrpc", Json::str("2.0")),
            ("id", id.unwrap_or(Json::Null)),
            (
                "error",
                Json::obj([("code", Json::int(code)), ("message", Json::str(message))]),
            ),
        ])
    }
}

/// 从消息里取（文件、文本）——整文件请求用（无 `position`）。
fn file_of<'a>(
    proj: &'a Project,
    msg: &Json,
) -> Option<(&'a crate::project::FileAnalysis, &'a str)> {
    let uri = doc_uri(msg)?;
    let file = proj.file_by_uri(uri)?;
    let text = proj.map.get(file.file)?.text();
    Some((file, text))
}

/// 从消息里取（文件、文本、位置）。
fn locate<'a>(
    proj: &'a Project,
    msg: &Json,
) -> Option<(&'a crate::project::FileAnalysis, &'a str, Position)> {
    let uri = doc_uri(msg)?;
    let pos = msg.get("params")?.get("position")?;
    let position = Position::new(pos.int_at("line")? as u32, pos.int_at("character")? as u32);
    let file = proj.file_by_uri(uri)?;
    let text = proj.map.get(file.file)?.text();
    Some((file, text, position))
}

fn canonical(p: &std::path::Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

fn doc_uri(msg: &Json) -> Option<&str> {
    msg.get("params")?.get("textDocument")?.str_at("uri")
}

fn range_json(start: Position, end: Position) -> Json {
    Json::obj([
        (
            "start",
            Json::obj([
                ("line", Json::int(start.line)),
                ("character", Json::int(start.character)),
            ]),
        ),
        (
            "end",
            Json::obj([
                ("line", Json::int(end.line)),
                ("character", Json::int(end.character)),
            ]),
        ),
    ])
}

fn notification(method: &str, params: Json) -> Json {
    Json::obj([
        ("jsonrpc", Json::str("2.0")),
        ("method", Json::str(method)),
        ("params", params),
    ])
}

/// `initialize` 的返回值（能力声明）。
fn initialize_result() -> Json {
    Json::obj([
        (
            "capabilities",
            Json::obj([
                ("textDocumentSync", Json::int(1)), // Full
                (
                    "completionProvider",
                    Json::obj([
                        ("resolveProvider", Json::Bool(false)),
                        (
                            "triggerCharacters",
                            Json::Arr(vec![Json::str("."), Json::str(":")]),
                        ),
                    ]),
                ),
                ("hoverProvider", Json::Bool(true)),
                ("definitionProvider", Json::Bool(true)),
                ("referencesProvider", Json::Bool(true)),
                (
                    "renameProvider",
                    Json::obj([("prepareProvider", Json::Bool(true))]),
                ),
                (
                    "semanticTokensProvider",
                    Json::obj([
                        (
                            "legend",
                            Json::obj([
                                (
                                    "tokenTypes",
                                    Json::Arr(
                                        features::SEMANTIC_TOKEN_TYPES
                                            .iter()
                                            .map(|s| Json::str(*s))
                                            .collect(),
                                    ),
                                ),
                                (
                                    "tokenModifiers",
                                    Json::Arr(
                                        features::SEMANTIC_TOKEN_MODIFIERS
                                            .iter()
                                            .map(|s| Json::str(*s))
                                            .collect(),
                                    ),
                                ),
                            ]),
                        ),
                        ("full", Json::Bool(true)),
                    ]),
                ),
                ("documentSymbolProvider", Json::Bool(true)),
                ("documentFormattingProvider", Json::Bool(true)),
                (
                    "serverInfo",
                    Json::obj([
                        ("name", Json::str("zl-lsp")),
                        ("version", Json::str(env!("CARGO_PKG_VERSION"))),
                    ]),
                ),
            ]),
        ),
        (
            "serverInfo",
            Json::obj([
                ("name", Json::str("zl-lsp")),
                ("version", Json::str(env!("CARGO_PKG_VERSION"))),
            ]),
        ),
    ])
}

/// 跑 stdio 主循环（`zl lsp` 用）。
pub fn run_stdio() -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    run(stdin.lock(), stdout.lock())
}

/// 在任意读写流上跑主循环（测试用）。
pub fn run<R: std::io::Read, W: std::io::Write>(input: R, mut output: W) -> std::io::Result<()> {
    let mut reader = std::io::BufReader::new(input);
    let mut server = Server::new();
    while let Some(msg) = read_message(&mut reader)? {
        let responses = server.handle(&msg);
        for r in responses {
            write_message(&mut output, &r)?;
        }
        if server.exited {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_project(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("zl-lsp-cache-{tag}"));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("zl.toml"),
            "[package]\nname = \"t/app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"t\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
        )
        .unwrap();
        std::fs::write(
            root.join("src/main.zl"),
            "state S = { acc: u16 = 1 }\nfn accumulate() { state.acc = state.acc +% 1u16 }\nevery 1ms { accumulate() }\n",
        )
        .unwrap();
        root
    }

    fn did_open(uri: &str, text: &str) -> Json {
        Json::obj(vec![
            ("jsonrpc", Json::str("2.0")),
            ("method", Json::str("textDocument/didOpen")),
            (
                "params",
                Json::obj(vec![(
                    "textDocument",
                    Json::obj(vec![
                        ("uri", Json::str(uri)),
                        ("languageId", Json::str("zl")),
                        ("version", Json::int(1i64)),
                        ("text", Json::str(text)),
                    ]),
                )]),
            ),
        ])
    }

    fn did_change(uri: &str, version: u32, text: &str) -> Json {
        Json::obj(vec![
            ("jsonrpc", Json::str("2.0")),
            ("method", Json::str("textDocument/didChange")),
            (
                "params",
                Json::obj(vec![
                    (
                        "textDocument",
                        Json::obj(vec![
                            ("uri", Json::str(uri)),
                            ("version", Json::int(i64::from(version))),
                        ]),
                    ),
                    (
                        "contentChanges",
                        Json::Arr(vec![Json::obj(vec![("text", Json::str(text))])]),
                    ),
                ]),
            ),
        ])
    }

    /// **内容没变的同步不该触发重新分析**。
    ///
    /// 编辑器会发这种事件（撤销回原文、保存、格式化往返……）。以前无条件置脏，
    /// 于是每次都要把整个工程重新分析一遍 —— 实测 13 模块工程里每次 25 ms，
    /// 与真改动一样贵。现在同样的内容直接短路。
    #[test]
    fn identical_content_does_not_mark_dirty() {
        let root = tmp_project("same");
        let main = root.join("src/main.zl");
        let uri = crate::project::path_to_uri(&main);
        let text = std::fs::read_to_string(&main).unwrap();

        let mut srv = Server::new();
        srv.handle(&did_open(&uri, &text));
        let fp0 = srv
            .analysis
            .as_ref()
            .expect("打开后应有分析结果")
            .fingerprint
            .clone();

        // 同样的内容再同步一次：不该重新分析（指纹不变）
        srv.handle(&did_change(&uri, 2, &text));
        let fp1 = srv
            .analysis
            .as_ref()
            .expect("分析结果应仍然可用")
            .fingerprint
            .clone();
        assert_eq!(fp0, fp1, "内容没变，不该重新分析");

        // 真改一处（长度也变）：必须重新分析（指纹必须变）
        let edited = text.replace("acc: u16 = 1", "acc: u16 = 100");
        srv.handle(&did_change(&uri, 3, &edited));
        let fp2 = srv
            .analysis
            .as_ref()
            .expect("分析结果应仍在")
            .fingerprint
            .clone();
        assert_ne!(fp1, fp2, "内容变了必须重新分析");
    }
}
