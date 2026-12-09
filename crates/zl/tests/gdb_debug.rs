//! **R6：`zl probe debug` 的 GDB 联动**（`spec/probes.md` §6.6）—— 不依赖真板的断言面。
//!
//! R6 的判据是「**解释器与 mock ＋ ST-Link 真板**」（`docs/15` §6.6 第 740 行）。本文件把
//! 不需要真板的那一半钉死（实现**一行没改**，只补断言）：
//!
//! 1. `--dry-run --format json` 与 `--format text` **逐项同源**（成功与失败两条路径都对一次账）；
//! 2. 拿 `zl build` 出来的**真机档 ELF** 干跑：计划里必须出现**我们的 ELF 路径**、
//!    `target extended-remote 127.0.0.1:<端口>` 与 GDB server 的参数（`{gdb_port}` 已按包里的
//!    `gdb_port` 换成实际端口，且 `--gdb-port` 能改它 —— 不是写死 4242）；`--dry-run` **不起进程**；
//! 3. 四种**点名报错**各一条：缺 GDB 客户端 ⇒ `E9301`／缺产物 ⇒ `E9303`／探针不在、GDB server
//!    起不来 ⇒ `E9321`／端口被占用 ⇒ `E9309`（实现口径，见下）。四条都断言 `error.code` +
//!    `detail.kind` + 退出码，并断言**不是 panic**；
//! 4. 宿主有 `gdb` 时真连一次（`connected` / `symbolsLoaded` 为真）；**没有就如实跳过并打印原因**。
//!
//! **端口被占用的口径**：`spec/probes.md` §5 的 `detail.kind` 表里**没有**单列"端口被占用" ——
//! 实现走的是 `E9309` + `kind = "usage"` + 退出码 2（"这个端口被别的东西占着"是**用法/环境**问题，
//! 而**不是**"探针不在"）。本文件按**已有点名口径**断言，并把这一条补进 `spec/probes.md` §6.6。
//!
//! **未验证（如实标注）**：
//! * **真板**（ST-Link 在 USB 上）跑一轮 `halt` / `step` / `regs` / `bp` —— 本机
//!   `st-info --probe` = `Found 0 stlink programmers`、`zl probe list --format json` 的
//!   `result.devices = []` ⇒ **未验证：无硬件**（`zl probe list` 里 `zhul/stlink` 的
//!   `present=true` 是**工具在 PATH 里**，不是探针插在 USB 上）。
//! * **真连读符号**：宿主**没有** `gdb` / `arm-none-eabi-gdb` / `gdb-multiarch`（三者都查过）
//!   ⇒ 第 4 条走"跳过 + 打印原因"，**不假装连过**；缺工具时的点名断言另有 `E9301` 那条。
//!
//! 桩探针（`stub_debug_probe`）是**测试夹具**：它只声明 `debug` 能力，命令模板与仓库里三个
//! 内置包同一形状（`[<server>, …, "{gdb_port}"]`），所以能确定性地验"server 起不来 ⇒ `E9321`"
//! 与"端口被占用 ⇒ `E9309`"，**不需要任何硬件**。

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use zl_json::Json;

mod common;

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

/// 仓库里 `zhul/stlink` 探针包（**按路径**用：验的就是仓库里这一份）。
fn stlink_probe_dir() -> PathBuf {
    workspace_root().join("packages/probe/zhul/stlink")
}

/// 每个测试一个隔离目录（不碰用户 `~/.zhul`）。
fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/gdb-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 跑一次 `zl`，返回（退出码, stdout, stdout+stderr）。
fn run_parts(dir: &Path, home: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(zl())
        .args(args)
        .env("ZL_HOME", home)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let combined = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap_or(-1), stdout, combined)
}

/// 跑一次并加 `--format json`（**只解析 stdout**：提示走 stderr，管道给 agent 才干净）。
fn run_json(dir: &Path, home: &Path, args: &[&str]) -> (i32, Json, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("json");
    let (code, stdout, combined) = run_parts(dir, home, &a);
    let v = zl_json::parse(&stdout).unwrap_or_else(|e| {
        panic!(
            "`zl {}` 的 stdout 不是合法 JSON（{e}）：\n{stdout}",
            args.join(" ")
        );
    });
    (code, v, combined)
}

/// 跑一次并显式加 `--format text`（默认就是 text，这里写死免得将来默认值一改断言变形）。
fn run_text(dir: &Path, home: &Path, args: &[&str]) -> (i32, String, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("text");
    run_parts(dir, home, &a)
}

/// 真机档 ELF：`zl build --release --target thumbv7m-none-eabi` 的**真实产物**（R6 要的是带符号的 ELF）。
///
/// 整个测试进程只构建一次（`OnceLock`）—— 多个测试共用同一份产物，不重复编。
fn real_elf() -> &'static Path {
    static ELF: OnceLock<PathBuf> = OnceLock::new();
    ELF.get_or_init(|| {
        // **X1**：自己的构建目录（不与其他测试共用 `target/zl-build/thumbv7m-release-blink-main`）。
        let e2e = common::e2e_dir("gdb-debug-blink");
        let out = Command::new(zl())
            .args([
                "build",
                "--release",
                "--target",
                "thumbv7m-none-eabi",
                "examples/blink/main.zl",
            ])
            .current_dir(&e2e)
            .output()
            .expect("运行 zl build");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "真机档应能构建：\n{text}");
        let elf = e2e.join("target/zl-build/thumbv7m-release-blink-main/app.elf");
        assert!(elf.is_file(), "应产出带符号的 app.elf：{}", elf.display());
        let head = std::fs::read(&elf).expect("读 app.elf");
        assert_eq!(&head[..4], b"\x7fELF", "产物不是 ELF：{}", elf.display());
        elf
    })
}

/// `PATH` 里找可执行文件（与 `crates/zl/src/probe.rs` 的 `which` 同口径：带 `/` 就当路径）。
///
/// 这里只判"装没装"：它是**工具探测**，候选最终由调用方真运行并核对输出（§④ 的真连测试）。
fn which(tool: &str) -> Option<PathBuf> {
    if tool.contains('/') {
        let p = PathBuf::from(tool);
        return p.is_file().then_some(p); // 弱断言-可接受：探测外部工具是否存在，调用方真运行并核对输出
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(tool);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

/// 没人监听的一个本机端口（绑上拿到号再放掉）。
fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("绑临时端口");
    let p = l.local_addr().expect("读端口").port();
    drop(l);
    p
}

#[cfg(unix)]
fn chmod_x(p: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let mut perm = std::fs::metadata(p).unwrap().permissions();
    perm.set_mode(0o755);
    std::fs::set_permissions(p, perm).unwrap();
}

#[cfg(not(unix))]
fn chmod_x(_p: &Path) {}

/// 造一个只声明 `debug` 能力的**桩探针包**（测试夹具）。
///
/// 返回（包目录, server 脚本的标记文件）。`body` 是 server 脚本 `#!/bin/sh` 之后的正文：
///
/// * `"exit 0\n"` ⇒ 立刻退出 ⇒ 复现"探针不在／server 起不来"（`E9321`）。
///
/// 命令模板与仓库里三个内置包**同一形状**（`[<server>, …, "{gdb_port}"]`），
/// 所以走的是 `run_debug` 的同一条渲染与执行路径。
fn stub_debug_probe(root: &Path, tag: &str, body: &str) -> (PathBuf, PathBuf) {
    let dir = root.join(format!("stub-{tag}"));
    std::fs::create_dir_all(&dir).unwrap();
    let marker = dir.join("ran.txt");
    let server = dir.join("fake-gdbserver.sh");
    std::fs::write(
        &server,
        format!(
            "#!/bin/sh\nprintf 'server\\n' >> {}\n{body}",
            marker.display()
        ),
    )
    .unwrap();
    let client = dir.join("fake-gdb.sh");
    std::fs::write(
        &client,
        "#!/bin/sh\necho ZL_GDB_CONNECTED\necho ZL_GDB_SYMBOLS_OK\nexit 0\n",
    )
    .unwrap();
    chmod_x(&server);
    chmod_x(&client);
    std::fs::write(
        dir.join("probe.toml"),
        format!(
            "[probe]\nname = \"acme/gdb-stub\"\ntool = \"{tool}\"\nartifact = \"bin\"\ninterface = \"swd\"\n\
             gdb = [\"{gdb}\"]\nnotes = \"测试夹具（不是真实探针）\"\n\
             command = [\"{tool}\", \"write\", \"{{artifact}}\", \"{{addr}}\"]\n\n\
             [probe.capability.debug]\ntool = \"{tool}\"\n\
             command = [\"{tool}\", \"-m\", \"-p\", \"{{gdb_port}}\"]\n",
            tool = server.display(),
            gdb = client.display()
        ),
    )
    .unwrap();
    std::fs::write(dir.join("README.md"), "桩探针（测试夹具）\n").unwrap();
    (dir, marker)
}

/// 断言这是一条**点名错误**（码 + 稳定的 `detail.kind`），而不是 panic、不是静默。
fn assert_named_error(json: &Json, want_code: &str, want_kind: &str, label: &str) {
    assert_eq!(json.bool_at("ok"), Some(false), "{label}：ok 应为 false");
    let e = json
        .get("error")
        .unwrap_or_else(|| panic!("{label}：应有 error 字段"));
    assert_eq!(e.str_at("code"), Some(want_code), "{label}：error.code");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("kind")),
        Some(want_kind),
        "{label}：detail.kind"
    );
}

/// **不是 panic**：进程没有崩（退出码由调用方另外断言），输出里没有 panic 的痕迹。
fn assert_not_panic(combined: &str, label: &str) {
    for bad in ["panicked at", "RUST_BACKTRACE", "core dumped"] {
        assert!(
            !combined.contains(bad),
            "{label}：点名报错不许变成 panic，但输出里有 `{bad}`：\n{combined}"
        );
    }
}

/// **同源对账**：JSON 里每个机器可读字段，text 里都能按 `key=value` 找到。
///
/// 这是"不许各写一套"的可执行判据：谁把 text 改成另一份数据，这条立刻红。
fn assert_same_source(json: &Json, text: &str, label: &str) {
    let probe = json.get("probe").expect("probe 字段");
    let target = json.get("target").expect("target 字段");
    let present = match probe.get("present") {
        Some(Json::Bool(b)) => *b,
        other => panic!("{label}：present 应是布尔：{other:?}"),
    };
    let ok = json.bool_at("ok").expect("ok 字段");
    let mut want: Vec<String> = vec![
        format!("probe={}", probe.str_at("name").unwrap_or("-")),
        format!("backend={}", probe.str_at("backend").unwrap_or("-")),
        format!("present={present}"),
        format!("capability={}", json.str_at("capability").unwrap_or("-")),
        format!("ok={ok}"),
        format!("chip={}", target.str_at("chip").unwrap_or("-")),
    ];
    if let Some(Json::Obj(result)) = json.get("result") {
        for k in result.keys() {
            want.push(format!("{k}="));
        }
    }
    if let Some(Json::Obj(_)) = json.get("error") {
        let e = json.get("error").expect("error");
        want.push(format!("error[{}]", e.str_at("code").unwrap_or("?")));
        want.push(format!(
            "kind={}",
            e.get("detail")
                .and_then(|d| d.str_at("kind"))
                .unwrap_or("?")
        ));
    }
    for w in want {
        assert!(
            text.contains(&w),
            "{label}：text 里应有 `{w}`（JSON 有、text 没有就是两套实现）\n--- text ---\n{text}"
        );
    }
}

// ───────────────────────── ① json 与 text 同源 ─────────────────────────

/// `--dry-run` 的 json 与 text **逐项同源**（成功路径 + 缺产物失败路径各对一次账）。
#[test]
fn dry_run_json_and_text_are_the_same_source() {
    let dir = fresh("same-source");
    let home = dir.join("home");
    let elf = real_elf();
    let probe = stlink_probe_dir();
    let elf_s = elf.to_str().unwrap();
    let probe_s = probe.to_str().unwrap();

    // 成功路径：真机档 ELF + 仓库里的 stlink 包 + --dry-run
    let args = ["probe", "debug", elf_s, "--probe", probe_s, "--dry-run"];
    let (jc, json, jout) = run_json(&dir, &home, &args);
    let (tc, text, tout) = run_text(&dir, &home, &args);
    assert_eq!(jc, 0, "dry-run 应成功：{jout}");
    assert_eq!(jc, tc, "--format 只改输出、不改退出码");
    assert_same_source(&json, &text, "debug dry-run");
    // text 的前两行就是计划本身（人读的那份）
    assert!(text.contains("将起：st-util -m -p 4242"), "{text}");
    assert!(
        text.contains("target extended-remote 127.0.0.1:4242"),
        "{text}"
    );
    assert!(tout.contains(elf_s), "text 里应有我们的 ELF 路径：{tout}");

    // 失败路径（缺产物 ⇒ E9303）：两种格式一样要点名、要同源
    let absent = dir.join("nope.elf");
    let bad = [
        "probe",
        "debug",
        absent.to_str().unwrap(),
        "--probe",
        probe_s,
    ];
    let (jc, json, jout) = run_json(&dir, &home, &bad);
    let (tc, text, tout) = run_text(&dir, &home, &bad);
    assert_eq!(jc, 1, "缺产物应退出码 1：{jout}");
    assert_eq!(jc, tc, "失败路径的退出码也要与 --format 无关");
    assert_not_panic(&jout, "缺产物");
    assert_not_panic(&tout, "缺产物");
    assert_named_error(&json, "E9303", "artifact-missing", "缺产物");
    assert_same_source(&json, &text, "debug 缺产物");
}

// ───────────────── ② 计划里的 ELF 路径 / server 参数 / 端口 ─────────────────

/// 干跑打印的计划里：**我们的 ELF 路径**、`target extended-remote …:<端口>`、GDB server 参数，
/// 一个都不能少；端口来自包的 `gdb_port`，且 `--gdb-port` 能改它（不是写死 4242）。
#[test]
fn dry_run_plan_names_our_elf_the_server_and_the_port() {
    let dir = fresh("plan");
    let home = dir.join("home");
    let elf = real_elf();
    let probe = stlink_probe_dir();
    let elf_s = elf.to_str().unwrap();
    let probe_s = probe.to_str().unwrap();

    let (code, json, out) = run_json(
        &dir,
        &home,
        &["probe", "debug", elf_s, "--probe", probe_s, "--dry-run"],
    );
    assert_eq!(code, 0, "dry-run 应成功：{out}");
    assert_eq!(json.bool_at("ok"), Some(true), "{out}");
    let r = json.get("result").expect("result");
    assert_eq!(r.bool_at("dryRun"), Some(true), "{out}");

    // 符号文件就是我们的真机档 ELF（不是随便一个文件）
    assert_eq!(r.str_at("artifact"), Some(elf_s), "{out}");
    assert_eq!(r.str_at("symbols"), Some(elf_s), "{out}");

    // 客户端命令文件里：`file <我们的 ELF>` + `target extended-remote <host>:<端口>`
    let cmds: Vec<&str> = r
        .arr_at("gdbCommands")
        .expect("gdbCommands")
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    let file_line = format!("file {elf_s}");
    assert!(
        cmds.contains(&file_line.as_str()),
        "命令文件里应有 `{file_line}`：{cmds:?}"
    );
    assert!(
        cmds.contains(&"target extended-remote 127.0.0.1:4242"),
        "命令文件里应有 `target extended-remote 127.0.0.1:4242`：{cmds:?}"
    );
    let connect = r.str_at("connectCommand").expect("connectCommand");
    assert!(
        connect.contains("target extended-remote 127.0.0.1:4242"),
        "connectCommand 应给出 extended-remote：{connect}"
    );
    assert!(
        connect.contains(elf_s),
        "connectCommand 应含 ELF：{connect}"
    );

    // GDB server 的参数（st-util 的 -m / -p）与端口 —— 端口来自探针包的 gdb_port
    assert_eq!(r.str_at("gdbserver"), Some("st-util"), "{out}");
    assert_eq!(
        r.int_at("gdbPort"),
        Some(4242),
        "端口应取包里的 gdb_port：{out}"
    );
    assert_eq!(
        r.str_at("serverCommand"),
        Some("st-util -m -p 4242"),
        "{out}"
    );
    assert!(
        r.str_at("gdbPortSource")
            .is_some_and(|s| s.contains("gdb_port")),
        "端口来源要点名（不许静默）：{out}"
    );

    // `--dry-run` **不起任何进程**：没有 pid、没有命令文件、也没有日志
    for k in ["serverPid", "commandFile", "log"] {
        assert!(r.get(k).is_none(), "dry-run 不该有 {k}：{out}");
    }

    // 端口可以被 --gdb-port 改（排除"写死 4242"）
    let (code2, json2, out2) = run_json(
        &dir,
        &home,
        &[
            "probe",
            "debug",
            elf_s,
            "--probe",
            probe_s,
            "--dry-run",
            "--gdb-port",
            "4567",
        ],
    );
    assert_eq!(code2, 0, "{out2}");
    let r2 = json2.get("result").expect("result");
    assert_eq!(r2.int_at("gdbPort"), Some(4567), "{out2}");
    assert_eq!(
        r2.str_at("serverCommand"),
        Some("st-util -m -p 4567"),
        "--gdb-port 应换掉 server 的 -p：{out2}"
    );
    let cmds2: Vec<&str> = r2
        .arr_at("gdbCommands")
        .expect("gdbCommands")
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    assert!(
        cmds2.contains(&"target extended-remote 127.0.0.1:4567"),
        "命令文件里的端口也要跟着换：{cmds2:?}"
    );
    assert!(
        r2.str_at("gdbPortSource")
            .is_some_and(|s| s.contains("--gdb-port")),
        "端口来源应如实写「命令行给出」：{out2}"
    );
}

// ───────────────────────── ③ 四种点名报错 ─────────────────────────

/// 缺 **GDB 客户端** ⇒ `E9301`（工具缺失，退出码 3），而且**动手之前**就拒 ——
/// 一次都不该把 GDB server 拉起来。
#[test]
fn missing_gdb_client_is_named_e9301() {
    let dir = fresh("err-gdb");
    let home = dir.join("home");
    let elf = real_elf();
    let (probe, marker) = stub_debug_probe(&dir, "gdb", "exit 0\n");
    let bogus = dir.join("no-such-gdb-binary");
    let elf_s = elf.to_str().unwrap();
    let probe_s = probe.to_str().unwrap();
    let bogus_s = bogus.to_str().unwrap();

    let (code, json, out) = run_json(
        &dir,
        &home,
        &[
            "probe", "debug", elf_s, "--probe", probe_s, "--gdb", bogus_s,
        ],
    );
    assert_eq!(code, 3, "工具缺失应退出码 3：{out}");
    assert_not_panic(&out, "缺 gdb 客户端");
    assert_named_error(&json, "E9301", "tool-missing", "缺 gdb 客户端");
    let e = json.get("error").expect("error");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("tool")),
        Some(bogus_s),
        "点名的应是这个不存在的工具：{out}"
    );
    assert!(
        !marker.exists(), // 弱断言-可接受：这里要的是"不存在"的证据（桩 server 若被拉起就会写 ran.txt）
        "缺 GDB 客户端时**不许**先把 server 拉起来（动手之前的检查）"
    );
}

/// 缺**产物**（没给位置参数 / 路径不存在 / 给了 `.bin`）⇒ `E9303`（退出码 1），三种都给名。
#[test]
fn missing_artifact_is_named_e9303() {
    let dir = fresh("err-artifact");
    let home = dir.join("home");
    let probe = stlink_probe_dir();
    let probe_s = probe.to_str().unwrap();

    // ① 位置参数都没给
    let (code, json, out) = run_json(&dir, &home, &["probe", "debug", "--probe", probe_s]);
    assert_eq!(code, 1, "{out}");
    assert_not_panic(&out, "debug 缺产物（没给位置参数）");
    assert_named_error(&json, "E9303", "artifact-missing", "debug 缺产物");
    assert!(
        out.contains("zl build"),
        "要点名先怎么构建（可复制的命令）：{out}"
    );

    // ② 给了但文件不存在
    let missing = dir.join("nope.elf");
    let (code, json, out) = run_json(
        &dir,
        &home,
        &[
            "probe",
            "debug",
            missing.to_str().unwrap(),
            "--probe",
            probe_s,
        ],
    );
    assert_eq!(code, 1, "{out}");
    assert_not_panic(&out, "debug 产物不存在");
    assert_named_error(&json, "E9303", "artifact-missing", "debug 产物不存在");
    assert!(out.contains("nope.elf"), "点名的应是那条路径：{out}");

    // ③ 给了但不是 ELF（`.bin` 不能当符号文件 —— 不静默拿它顶替）
    let bin = dir.join("app.bin");
    std::fs::write(&bin, [0u8; 16]).unwrap();
    let (code, json, out) = run_json(
        &dir,
        &home,
        &["probe", "debug", bin.to_str().unwrap(), "--probe", probe_s],
    );
    assert_eq!(code, 1, "{out}");
    assert_not_panic(&out, "debug 收到 .bin");
    assert_named_error(&json, "E9303", "artifact-missing", "debug 收到 .bin");
    let e = json.get("error").expect("error");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("want")),
        Some("elf"),
        "{out}"
    );
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("got")),
        Some("bin"),
        "{out}"
    );
}

/// **探针不在 / GDB server 起不来** ⇒ `E9321`（`hardware-absent`，退出码 3）。
///
/// 夹具：桩探针的 server 脚本**立刻退出**（真探针不在时 `st-util` 就是这个形状）——
/// 断言 `E9321` 且标记文件**在**（证明 server 真的被拉起过，不是"门口就返回了"）。
#[test]
fn probe_absent_server_exits_is_named_e9321() {
    let dir = fresh("err-hw");
    let home = dir.join("home");
    let elf = real_elf();
    let (probe, marker) = stub_debug_probe(&dir, "hw", "exit 0\n");
    let port = free_port().to_string();
    let elf_s = elf.to_str().unwrap();
    let probe_s = probe.to_str().unwrap();

    let (code, json, out) = run_json(
        &dir,
        &home,
        &[
            "probe",
            "debug",
            elf_s,
            "--probe",
            probe_s,
            "--gdb-port",
            &port,
        ],
    );
    assert_eq!(code, 3, "探针不在应退出码 3：{out}");
    assert_not_panic(&out, "探针不在");
    assert_named_error(&json, "E9321", "hardware-absent", "探针不在");
    let e = json.get("error").expect("error");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("backend")),
        Some("external-tool"),
        "{out}"
    );
    // 桩 server 被拉起时会往 ran.txt 写一行 `server`：**读回来核对内容**，而不是只看文件
    // 在不在（别的东西建个同名空文件也能骗过 `exists()`）。
    let ran = std::fs::read_to_string(&marker)
        .unwrap_or_else(|e| panic!("GDB server 应真的被拉起过（读 {marker:?} 失败：{e}）：{out}"));
    assert_eq!(
        ran, "server\n",
        "ran.txt 应恰好是桩 server 写的那一行（证明跑起来的是**这个** server）：{out}"
    );
    // 失败也要留下复现所需的事实（server 命令行 + 日志路径）
    let d = e.get("detail").expect("detail");
    assert!(d.str_at("serverCommand").is_some(), "{out}");
    assert!(d.str_at("log").is_some(), "{out}");
}

/// **端口被占用** ⇒ `E9309` + `kind = "usage"`（退出码 2）。
///
/// `spec/probes.md` §5 的表里没有单列"端口被占用"，实现按**用法错误**点名（不悄悄换端口、
/// 不假装连上了）；本节已把这条口径补进 §6.6。断言：动手之前拒（标记文件不存在）。
#[test]
fn occupied_port_is_named_e9309() {
    let dir = fresh("err-port");
    let home = dir.join("home");
    let elf = real_elf();
    let (probe, marker) = stub_debug_probe(&dir, "port", "exit 0\n");
    // 占住一个端口（listener 活到本次断言结束）
    let listener = TcpListener::bind("127.0.0.1:0").expect("占端口");
    let port = listener.local_addr().expect("读端口").port();
    let port_s = port.to_string();
    let elf_s = elf.to_str().unwrap();
    let probe_s = probe.to_str().unwrap();

    let (code, json, out) = run_json(
        &dir,
        &home,
        &[
            "probe",
            "debug",
            elf_s,
            "--probe",
            probe_s,
            "--gdb-port",
            &port_s,
        ],
    );
    assert_eq!(code, 2, "端口被占用应退出码 2（用法/环境）：{out}");
    assert_not_panic(&out, "端口被占用");
    assert_named_error(&json, "E9309", "usage", "端口被占用");
    let e = json.get("error").expect("error");
    assert_eq!(
        e.get("detail").and_then(|d| d.int_at("port")),
        Some(port as i64),
        "detail.port 应是那个端口：{out}"
    );
    assert!(
        !marker.exists(), // 弱断言-可接受：这里要的是"不存在"的证据（桩 server 若被拉起就会写 ran.txt）
        "端口被占用时**不许**先把 server 拉起来：{out}"
    );
    drop(listener);
}

// ───────────────── ④ 宿主有 gdb ⇒ 真连；没有 ⇒ 如实跳过 ─────────────────

/// 真连一次并读符号；**宿主没有 gdb 就跳过并打印原因**（不许假装连过）。
///
/// 真连需要三件事同时在：① `gdb` / `arm-none-eabi-gdb` / `gdb-multiarch` ② `st-util`
/// ③ ST-Link 硬件在 USB 上。缺哪个就如实说缺哪个 —— 本机三者里只有 ②，所以走跳过分支。
#[test]
fn real_gdb_connects_and_reads_symbols_or_is_honestly_skipped() {
    let dir = fresh("real");
    let home = dir.join("home");
    let elf = real_elf();
    let probe = stlink_probe_dir();
    let elf_s = elf.to_str().unwrap();
    let probe_s = probe.to_str().unwrap();

    let gdb = ["arm-none-eabi-gdb", "gdb-multiarch", "gdb"]
        .into_iter()
        .find(|t| which(t).is_some());
    let Some(gdb) = gdb else {
        // 跳过不是静默：先断言实现**确实**如实说了"gdb 不在 PATH 里"
        let (code, _stdout, out) = run_text(
            &dir,
            &home,
            &["probe", "debug", elf_s, "--probe", probe_s, "--dry-run"],
        );
        assert_eq!(code, 0, "干跑不因缺 gdb 而失败：{out}");
        assert!(
            out.contains("不在 PATH 里"),
            "缺 gdb 时应如实提示（不许假装能连）：{out}"
        );
        println!(
            "跳过（未验证）：宿主没有 gdb（arm-none-eabi-gdb / gdb-multiarch / gdb 都查过）\
             ⇒ 「真连 + 读符号」未执行；这条只在装了调试器的机器上才有意义。\
             缺 gdb 时的点名断言见 `missing_gdb_client_is_named_e9301`。"
        );
        return;
    };

    let Some(server) = which("st-util") else {
        println!(
            "跳过（未验证）：宿主有 {gdb}，但没有 GDB server `st-util`\
             ⇒ 真连未执行（缺 server 时的点名断言见 `missing_gdb_client_is_named_e9301` 的同源路径）。"
        );
        return;
    };
    let _ = server;

    // 真连：起 server → 等端口 → 用真 gdb 跑命令文件读符号
    let (code, json, out) = run_json(
        &dir,
        &home,
        &["probe", "debug", elf_s, "--probe", probe_s, "--gdb", gdb],
    );
    if code == 3
        && json
            .get("error")
            .and_then(|e| e.str_at("code"))
            .is_some_and(|c| c == "E9321")
    {
        println!(
            "未验证：宿主有 {gdb}，但 GDB server 起不来（探针不在 USB 上）⇒ E9321 已点名，\
             真连读符号未执行。"
        );
        return;
    }
    assert_eq!(code, 0, "真连应成功：{out}");
    assert_not_panic(&out, "真连");
    let r = json.get("result").expect("result");
    assert_eq!(r.bool_at("connected"), Some(true), "应连上：{out}");
    assert_eq!(r.bool_at("symbolsLoaded"), Some(true), "应读到符号：{out}");

    // server 是长驻的：这条路径跑完必须自己收尾（不留给下一条测试）
    #[cfg(unix)]
    if let Some(pid) = r.int_at("serverPid") {
        let _ = Command::new("kill").arg(pid.to_string()).status();
    }
}
