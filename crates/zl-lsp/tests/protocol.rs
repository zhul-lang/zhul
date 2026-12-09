//! LSP 服务器的**端到端协议测试**：直接喂真实 LSP 消息，断言响应内容。
//!
//! 用临时工程（带真实的 `zl.toml` 与两个文件）驱动，覆盖：
//! 初始化能力、打开文件后的诊断、补全、悬停、跳转、文档符号、格式化，
//! 以及"未实现的方法要回 MethodNotFound"这条协议要求。

use std::path::PathBuf;

use zl_lsp::json::{Json, parse};
use zl_lsp::server::Server;

/// 造一个临时工程目录（不依赖任何外部包，纯自包含）。
fn temp_project(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("zl-lsp-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname = \"lsp-demo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/util.zl"),
        "pub fn dark(lux: u16) -> bool {\n  lux < 100u16\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.zl"),
        r#"import "util" as util

state S = {
  lux: u16 = 0
  lit: bool = false
}

fn bright(lux: u16) -> u8 {
  if util.dark(lux) {
    0u8
  } else {
    100u8
  }
}

every 100ms {
  state.lit = util.dark(state.lux)
}
"#,
    )
    .unwrap();
    dir
}

fn uri(path: &std::path::Path) -> String {
    zl_lsp::project::path_to_uri(path)
}

fn msg(method: &str, id: Option<i64>, params: Json) -> Json {
    let mut o = vec![("jsonrpc", Json::str("2.0")), ("method", Json::str(method))];
    if let Some(i) = id {
        o.push(("id", Json::int(i)));
    }
    o.push(("params", params));
    Json::obj(o)
}

fn text_document(uri: &str) -> Json {
    Json::obj([
        ("uri", Json::str(uri)),
        ("languageId", Json::str("zl")),
        ("version", Json::int(1)),
    ])
}

fn position(line: i64, character: i64) -> Json {
    Json::obj([
        ("line", Json::int(line)),
        ("character", Json::int(character)),
    ])
}

fn open(server: &mut Server, file: &std::path::Path, text: &str) -> Vec<Json> {
    let mut doc = text_document(&uri(file));
    if let Json::Obj(m) = &mut doc {
        m.insert("text".to_string(), Json::str(text));
    }
    server.handle(&msg(
        "textDocument/didOpen",
        None,
        Json::obj([("textDocument", doc)]),
    ))
}

#[test]
fn full_protocol_flow() {
    let dir = temp_project("flow");
    let main = dir.join("src/main.zl");
    let util = dir.join("src/util.zl");
    let main_text = std::fs::read_to_string(&main).unwrap();

    let mut server = Server::new();

    // ① initialize：必须声明我们实现的能力
    let init = server.handle(&msg(
        "initialize",
        Some(1),
        Json::obj([("rootUri", Json::str(uri(&dir)))]),
    ));
    assert_eq!(init.len(), 1, "initialize 应有一条响应");
    let caps = init[0].get("result").unwrap().get("capabilities").unwrap();
    assert!(caps.get("completionProvider").is_some(), "应声明补全");
    assert_eq!(caps.bool_at("hoverProvider"), Some(true));
    assert_eq!(caps.bool_at("definitionProvider"), Some(true));
    assert_eq!(caps.bool_at("referencesProvider"), Some(true));
    assert!(
        caps.get("renameProvider").is_some(),
        "应声明 renameProvider"
    );
    assert!(
        caps.get("semanticTokensProvider").is_some(),
        "应声明 semanticTokensProvider"
    );
    assert_eq!(caps.bool_at("documentSymbolProvider"), Some(true));
    assert_eq!(caps.bool_at("documentFormattingProvider"), Some(true));
    assert_eq!(init[0].int_at("id"), Some(1));

    // ② didOpen：应发布诊断（这份代码是干净的 → 空诊断，但必须有通知）
    let notes = open(&mut server, &main, &main_text);
    let diag_notes: Vec<&Json> = notes
        .iter()
        .filter(|n| n.str_at("method") == Some("textDocument/publishDiagnostics"))
        .collect();
    assert!(!diag_notes.is_empty(), "打开文件后应发布诊断");
    let clean = diag_notes.iter().all(|n| {
        n.get("params")
            .and_then(|p| p.arr_at("diagnostics"))
            .map(|d| d.is_empty())
            .unwrap_or(true)
    });
    assert!(clean, "示例代码不应有诊断：{diag_notes:?}");

    // ③ 制造一个错误：把 util.dark 写成不存在的名字 → 应有 E2001
    let broken = main_text.replace("util.dark(state.lux)", "util.nope(state.lux)");
    let notes = open(&mut server, &main, &broken);
    let diags: Vec<Json> = notes
        .iter()
        .filter(|n| n.str_at("method") == Some("textDocument/publishDiagnostics"))
        .filter(|n| n.get("params").and_then(|p| p.str_at("uri")) == Some(uri(&main).as_str()))
        .flat_map(|n| {
            n.get("params")
                .and_then(|p| p.arr_at("diagnostics"))
                .cloned()
                .unwrap_or_default()
        })
        .collect();
    assert!(
        diags.iter().any(|d| d.str_at("code") == Some("E2001")),
        "应报未解析的引用：{diags:?}"
    );
    // 诊断要带 range 与 message
    let d0 = &diags[0];
    assert!(d0.get("range").is_some(), "诊断必须有 range");
    assert!(d0.str_at("message").is_some_and(|m| !m.is_empty()));

    // 恢复成正确的代码
    open(&mut server, &main, &main_text);

    // ④ 补全：全局补全应包含关键字、内建函数、本文件的符号
    let comp = server.handle(&msg(
        "textDocument/completion",
        Some(2),
        Json::obj([
            ("textDocument", text_document(&uri(&main))),
            ("position", position(6, 0)),
        ]),
    ));
    let items = comp[0]
        .get("result")
        .and_then(|r| r.arr_at("items"))
        .expect("补全应有 items");
    let labels: Vec<&str> = items.iter().filter_map(|i| i.str_at("label")).collect();
    for want in [
        "fn",
        "state",
        "every",
        "match",
        "clamp",
        "bright",
        "lux",
        "util",
        "Gpio.Output",
    ] {
        assert!(labels.contains(&want), "补全缺少 `{want}`：{labels:?}");
    }

    // ⑤ 成员补全：`util.` 应给出 util 模块导出的 dark
    let member_text = main_text.replace("util.dark(state.lux)", "util.");
    open(&mut server, &main, &member_text);
    // 找**以 `util.` 结尾**的那一行（`bright` 里还有一处 `util.dark(lux)`）
    let line = member_text
        .lines()
        .position(|l| l.trim_end().ends_with("util."))
        .expect("应有以 util. 结尾的行") as i64;
    let comp = server.handle(&msg(
        "textDocument/completion",
        Some(3),
        Json::obj([
            ("textDocument", text_document(&uri(&main))),
            (
                "position",
                position(
                    line,
                    (member_text.lines().nth(line as usize).unwrap().len()) as i64,
                ),
            ),
        ]),
    ));
    let labels: Vec<&str> = comp[0]
        .get("result")
        .and_then(|r| r.arr_at("items"))
        .map(|items| items.iter().filter_map(|i| i.str_at("label")).collect())
        .unwrap_or_default();
    assert!(labels.contains(&"dark"), "成员补全应给出 dark：{labels:?}");
    // 成员补全不该混入关键字
    assert!(!labels.contains(&"fn"), "成员补全不该给关键字：{labels:?}");
    open(&mut server, &main, &main_text);

    // ⑥ 悬停：在关键字 `state` 上应有关键字说明；在类型上应有类型
    let hover = server.handle(&msg(
        "textDocument/hover",
        Some(4),
        Json::obj([
            ("textDocument", text_document(&uri(&main))),
            ("position", position(2, 1)),
        ]),
    ));
    let contents = hover[0]
        .get("result")
        .and_then(|r| r.get("contents"))
        .and_then(|c| c.str_at("value"))
        .unwrap_or_default()
        .to_string();
    assert!(contents.contains("state"), "悬停应说明 state：{contents}");

    // state 字段 `lux`（第 3 行 `  lux: u16 = 0`）应给出类型
    let hover = server.handle(&msg(
        "textDocument/hover",
        Some(5),
        Json::obj([
            ("textDocument", text_document(&uri(&main))),
            ("position", position(3, 3)),
        ]),
    ));
    let contents = hover[0]
        .get("result")
        .and_then(|r| r.get("contents"))
        .and_then(|c| c.str_at("value"))
        .unwrap_or_default()
        .to_string();
    assert!(
        contents.contains("u16") && contents.contains("state 字段"),
        "state 字段悬停应给出类型：{contents:?}"
    );

    // ⑦ 跳转：`util.dark` 里 dark 的定义应在 util.zl
    let def = server.handle(&msg(
        "textDocument/definition",
        Some(6),
        Json::obj([
            ("textDocument", text_document(&uri(&main))),
            ("position", position(8, 11)), // `  if util.dark(lux) {` 里的 dark
        ]),
    ));
    let target = def[0]
        .get("result")
        .and_then(|r| r.str_at("uri"))
        .unwrap_or_default()
        .to_string();
    assert!(!target.is_empty(), "应跳到定义：{:?}", def[0]);

    // ⑧ 文档符号：顶层声明要出现在大纲里
    let syms = server.handle(&msg(
        "textDocument/documentSymbol",
        Some(7),
        Json::obj([("textDocument", text_document(&uri(&main)))]),
    ));
    let names: Vec<&str> = syms[0]
        .get("result")
        .and_then(|r| match r {
            Json::Arr(a) => Some(a),
            _ => None,
        })
        .map(|a| a.iter().filter_map(|s| s.str_at("name")).collect())
        .unwrap_or_default();
    for want in ["S", "bright"] {
        assert!(names.contains(&want), "大纲缺少 {want}：{names:?}");
    }

    // ⑨ 格式化：缩进乱的代码应被修正，且只返回编辑（不直接改文件）
    let messy = "fn f() -> u8 {\n        if true {\n  1u8\n} else {\n  2u8\n}\n}\n";
    open(&mut server, &main, messy);
    let fmt = server.handle(&msg(
        "textDocument/formatting",
        Some(8),
        Json::obj([
            ("textDocument", text_document(&uri(&main))),
            (
                "options",
                Json::obj([
                    ("tabSize", Json::int(2)),
                    ("insertSpaces", Json::Bool(true)),
                ]),
            ),
        ]),
    ));
    let edits = fmt[0].get("result").and_then(|r| match r {
        Json::Arr(a) => Some(a.clone()),
        _ => None,
    });
    let edits = edits.unwrap_or_default();
    assert_eq!(edits.len(), 1, "应有一条格式化编辑：{:?}", fmt[0]);
    let new_text = edits[0].str_at("newText").unwrap_or_default();
    // 深度 2（fn 体 → if 体）→ 4 空格
    assert!(
        new_text.contains("\n    1u8\n"),
        "缩进应被规整为每层 2 空格：{new_text:?}"
    );
    assert_eq!(
        new_text, "fn f() -> u8 {\n  if true {\n    1u8\n  } else {\n    2u8\n  }\n}\n",
        "格式化结果应与预期一致"
    );

    // ⑩ 引用查找：跨文件查找 `util.dark`（util.zl 定义 + main.zl 两处调用 = 3 处）
    open(&mut server, &main, &main_text);
    let refs = server.handle(&msg(
        "textDocument/references",
        Some(90),
        Json::obj([
            ("textDocument", text_document(&uri(&main))),
            ("position", position(8, 11)), // `  if util.dark(lux) {` 里的 dark
            (
                "context",
                Json::obj([("includeDeclaration", Json::Bool(true))]),
            ),
        ]),
    ));
    let ref_list = refs[0]
        .get("result")
        .and_then(|r| match r {
            Json::Arr(a) => Some(a.clone()),
            _ => None,
        })
        .unwrap_or_default();
    assert_eq!(
        ref_list.len(),
        3,
        "util.dark 应有 3 处位置（1 定义 + 2 调用）：{ref_list:?}"
    );
    assert!(
        ref_list
            .iter()
            .any(|l| l.str_at("uri") == Some(uri(&util).as_str())),
        "引用列表应包含 util.zl 里的定义：{ref_list:?}"
    );

    // ⑩-b prepareRename + rename（跨文件重命名 + 拒绝关键字）
    let prep = server.handle(&msg(
        "textDocument/prepareRename",
        Some(91),
        Json::obj([
            ("textDocument", text_document(&uri(&main))),
            ("position", position(8, 11)),
        ]),
    ));
    assert_eq!(
        prep[0].get("result").and_then(|r| r.str_at("placeholder")),
        Some("dark"),
        "prepareRename 应返回占位名 dark：{:?}",
        prep[0]
    );

    let ren = server.handle(&msg(
        "textDocument/rename",
        Some(92),
        Json::obj([
            ("textDocument", text_document(&uri(&main))),
            ("position", position(8, 11)),
            ("newName", Json::str("is_dark")),
        ]),
    ));
    let changes = ren[0]
        .get("result")
        .and_then(|r| r.get("changes"))
        .expect("rename 应返回 WorkspaceEdit.changes");
    assert!(
        changes.arr_at(&uri(&util)).map(|a| a.len()) == Some(1),
        "util.zl 应有 1 处重命名编辑：{changes:?}"
    );
    assert!(
        changes.arr_at(&uri(&main)).map(|a| a.len()) == Some(2),
        "main.zl 应有 2 处重命名编辑：{changes:?}"
    );

    // 拒绝重命名为关键字
    let bad_ren = server.handle(&msg(
        "textDocument/rename",
        Some(93),
        Json::obj([
            ("textDocument", text_document(&uri(&main))),
            ("position", position(8, 11)),
            ("newName", Json::str("if")),
        ]),
    ));
    assert!(
        bad_ren[0].get("error").is_some(),
        "重命名为关键字必须被拒绝：{:?}",
        bad_ren[0]
    );

    // ⑩-c 语义高亮（semanticTokens/full）
    let sem = server.handle(&msg(
        "textDocument/semanticTokens/full",
        Some(94),
        Json::obj([("textDocument", text_document(&uri(&main)))]),
    ));
    let sem_data = sem[0]
        .get("result")
        .and_then(|r| r.arr_at("data"))
        .expect("semanticTokens/full 应返回 data 数组");
    assert!(!sem_data.is_empty(), "semanticTokens data 不应为空");
    assert_eq!(
        sem_data.len() % 5,
        0,
        "LSP 语义高亮数据长度必须是 5 的倍数：{}",
        sem_data.len()
    );

    // ⑩-d 未实现的方法：仍必须回 MethodNotFound，而不是静默
    let unknown = server.handle(&msg(
        "textDocument/codeLens",
        Some(9),
        Json::obj([("textDocument", text_document(&uri(&main)))]),
    ));
    assert_eq!(unknown.len(), 1, "未实现的方法也要有响应");
    assert_eq!(
        unknown[0].get("error").and_then(|e| e.int_at("code")),
        Some(-32601),
        "应回 MethodNotFound：{:?}",
        unknown[0]
    );

    // ⑪ shutdown / exit 协议
    let bye = server.handle(&msg("shutdown", Some(10), Json::Null));
    assert_eq!(bye.len(), 1);
    assert!(bye[0].get("result").is_some());
    server.handle(&msg("exit", None, Json::Null));
    assert!(server.exited, "exit 后应标记退出");

    let _ = util;
    let _ = std::fs::remove_dir_all(&dir);
}

/// 用真实的 `Content-Length` 分帧跑一遍主循环（覆盖传输层与协议层的组合）。
#[test]
fn stdio_framing_drives_the_server() {
    let dir = temp_project("stdio");
    let main = dir.join("src/main.zl");
    let text = std::fs::read_to_string(&main).unwrap();

    let mut input: Vec<u8> = Vec::new();
    let push = |msg: Json, input: &mut Vec<u8>| {
        let body = msg.to_text();
        input.extend_from_slice(format!("Content-Length: {}\r\n\r\n", body.len()).as_bytes());
        input.extend_from_slice(body.as_bytes());
    };
    push(
        msg(
            "initialize",
            Some(1),
            Json::obj([("rootUri", Json::str(uri(&dir)))]),
        ),
        &mut input,
    );
    let mut doc = text_document(&uri(&main));
    if let Json::Obj(m) = &mut doc {
        m.insert("text".to_string(), Json::str(text.clone()));
    }
    push(
        msg(
            "textDocument/didOpen",
            None,
            Json::obj([("textDocument", doc)]),
        ),
        &mut input,
    );
    push(
        msg(
            "textDocument/references",
            Some(10),
            Json::obj([
                ("textDocument", text_document(&uri(&main))),
                ("position", position(8, 11)),
                (
                    "context",
                    Json::obj([("includeDeclaration", Json::Bool(true))]),
                ),
            ]),
        ),
        &mut input,
    );
    push(
        msg(
            "textDocument/rename",
            Some(11),
            Json::obj([
                ("textDocument", text_document(&uri(&main))),
                ("position", position(8, 11)),
                ("newName", Json::str("is_dark")),
            ]),
        ),
        &mut input,
    );
    push(
        msg(
            "textDocument/semanticTokens/full",
            Some(12),
            Json::obj([("textDocument", text_document(&uri(&main)))]),
        ),
        &mut input,
    );
    push(msg("shutdown", Some(2), Json::Null), &mut input);
    push(msg("exit", None, Json::Null), &mut input);

    let mut output: Vec<u8> = Vec::new();
    zl_lsp::server::run(&input[..], &mut output).expect("主循环应正常结束");

    // 输出是若干条带 header 的消息：逐条解析
    let out_text = String::from_utf8(output).expect("UTF-8");
    let mut cursor = std::io::BufReader::new(out_text.as_bytes());
    let mut seen_methods = Vec::new();
    let mut seen_ids = Vec::new();
    while let Some(m) = zl_lsp::transport::read_message(&mut cursor).expect("分帧可解析") {
        if let Some(method) = m.str_at("method") {
            seen_methods.push(method.to_string());
        }
        if let Some(id) = m.int_at("id") {
            seen_ids.push(id);
        }
    }
    assert!(seen_ids.contains(&1), "initialize 的响应应在：{seen_ids:?}");
    assert!(
        seen_ids.contains(&10),
        "references 的响应应在：{seen_ids:?}"
    );
    assert!(seen_ids.contains(&11), "rename 的响应应在：{seen_ids:?}");
    assert!(
        seen_ids.contains(&12),
        "semanticTokens/full 的响应应在：{seen_ids:?}"
    );
    assert!(
        seen_methods
            .iter()
            .any(|m| m == "textDocument/publishDiagnostics"),
        "应发布诊断：{seen_methods:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// JSON 解析器要吃下真实 LSP 消息（含中文与转义）。
#[test]
fn parses_real_lsp_shapes() {
    let raw = r#"{"jsonrpc":"2.0","id":1,"method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///tmp/%E7%83%9B%E9%BE%99/src/main.zl","languageId":"zl","version":1,"text":"state S = {\n  lux: u16 = 0\n}\n"}}}"#;
    let v = parse(raw).unwrap();
    let td = v.get("params").unwrap().get("textDocument").unwrap();
    assert_eq!(td.str_at("languageId"), Some("zl"));
    assert!(td.str_at("text").unwrap().contains("lux"));
    assert!(td.str_at("uri").unwrap().contains("%E7%83%9B"));
}
