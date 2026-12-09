//! **事件解析 bug 回归（task-136）**：`on <本地 periph>.<事件>` 在
//! ① `state` 声明**先于** `periph`、② 同时 `import` 板级包 + 芯片包的**真实工程形状**下，
//! 必须能解析/构建/运行（以前顶层 `on` 会被上一个 `periph` 声明贪婪吞掉，
//! 报"绑两根引脚"或跨包别名 `E2001`）。
//!
//! 另验证 ② 每外设每事件唯一处理器（重复 ⇒ `E2001`）。
//! 证据边界：C 宿主档构建/运行；**真板未验证 ✗**（`on` 事件是 main 上下文轮询）。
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

/// 定位板级包 `bluepill`（命名迁移期间可能 `zhul/` 或 `zhulong/`）：动态查，不写死。
fn board_pkg() -> (String, PathBuf) {
    let root = workspace_root();
    for ns in ["zhul", "zhulong"] {
        let dir = root.join(format!("packages/board/{ns}/bluepill"));
        if dir.join("zl.toml").is_file() {
            let text = std::fs::read_to_string(dir.join("zl.toml")).unwrap_or_default();
            let name = text
                .lines()
                .find_map(|l| {
                    let l = l.trim();
                    let rest = l.strip_prefix("name")?.trim_start();
                    let rest = rest.strip_prefix('=')?.trim();
                    Some(rest.trim_matches('"').to_string())
                })
                .unwrap_or_else(|| format!("{ns}/bluepill"));
            return (name, dir);
        }
    }
    panic!("找不到板级包 bluepill（packages/board/{{zhul,zhulong}}/bluepill）");
}

fn fixture(tag: &str, with_board: bool) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/event-parse-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let chip = workspace_root().join("packages/chip/st/stm32f103c8t6");
    // 板级包自身依赖芯片包（构建规则：一次构建至多一个 chip 包 + 一个 board 包）
    // ⇒ 板级形状**不再显式**加 chip 依赖（会 E9132 两个 chip 包）；芯片形状只加 chip。
    let dep = if with_board {
        let (board_dep, board_dir) = board_pkg();
        format!(
            "\"{board_dep}\" = {{ path = \"{}\" }}\n",
            board_dir.display()
        )
    } else {
        String::new()
    };
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/event-parse-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             {dep}\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写 zl.toml");
    dir
}

fn write(dir: &Path, name: &str, src: &str) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, src).expect("写源文件");
    p
}

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// **真实工程形状（板级）**：`state` 在 `periph` 之前 + `import` 板级包（板级再带芯片包）
/// 同时顶层 `on btn.edge` ⇒ C 宿主档构建/运行成功，且生成物里确有事件处理器与轮询
/// （task-136 ①；构建规则一次至多一个 chip 包 ⇒ 板级形状不再显式加 chip 依赖）。
#[test]
fn on_local_periph_event_after_state_with_board_import() {
    let dir = fixture("board", true);
    write(
        &dir,
        "main.zl",
        &format!(
            "import \"{}\" as board\n\n\
             state R = {{\n  edges: u16 = 0\n}}\n\n\
             periph btn: Gpio.Input on board.btn1\n\n\
             on btn.edge {{\n\
             \x20 state.edges = state.edges +% 1u16\n\
             }}\n\n\
             fn main() {{}}\n",
            board_pkg().0
        ),
    );
    let (ok, out) = run(&dir, &["build", "--run", "main.zl"]);
    assert!(
        ok,
        "state 先于 periph + 板级 import 的 `on btn.edge` 应能构建并运行：{out}"
    );
    assert_c_has_handler(&dir);
}

/// **真实工程形状（芯片包）**：`state` 在 `periph` 之前 + `import` 芯片包 +
/// 顶层 `on btn.edge` ⇒ 构建/运行成功。
#[test]
fn on_local_periph_event_after_state_with_chip_import() {
    let dir = fixture("chip", false);
    write(
        &dir,
        "main.zl",
        "import \"st/stm32f103c8t6\" as chip\n\n\
         state R = {\n  edges: u16 = 0\n}\n\n\
         periph btn: Gpio.Input on chip.pa0\n\n\
         on btn.edge {\n\
         \x20 state.edges = state.edges +% 1u16\n\
         }\n\n\
         fn main() {}\n",
    );
    let (ok, out) = run(&dir, &["build", "--run", "main.zl"]);
    assert!(
        ok,
        "state 先于 periph + 芯片包 import 的 `on btn.edge` 应能构建并运行：{out}"
    );
    assert_c_has_handler(&dir);
}

/// 生成的 C 里应有事件处理器与轮询（防"解析过了但处理器被静默丢弃"）。
fn assert_c_has_handler(dir: &Path) {
    let build_dir = dir.join("target/zl-build");
    let mut c = String::new();
    if let Ok(entries) = std::fs::read_dir(&build_dir) {
        for e in entries.flatten() {
            let p = e.path().join("main.c");
            if p.is_file() {
                c = std::fs::read_to_string(p).expect("读 main.c");
                break;
            }
        }
    }
    assert!(!c.is_empty(), "应生成 main.c");
    assert!(
        c.contains("on btn.edge") && c.contains("zl_gpio_poll_edge"),
        "生成的 C 应有 `on btn.edge` 处理器与 `zl_gpio_poll_edge` 轮询：{c}"
    );
}

/// **重复处理器护栏**（task-136 ②）：同一 periph+event 两个 `on` ⇒ `E2001`（点名 handle.event）。
#[test]
fn duplicate_on_handlers_are_named_e2001() {
    let dir = fixture("dup", false);
    write(
        &dir,
        "main.zl",
        "import \"st/stm32f103c8t6\" as chip\n\n\
         state R = { edges: u16 = 0 }\n\n\
         periph btn: Gpio.Input on chip.pa0\n\n\
         on btn.edge {\n  state.edges = state.edges +% 1u16\n}\n\n\
         on btn.edge {\n  state.edges = state.edges +% 1u16\n}\n\n\
         fn main() {}\n",
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "重复事件处理器应编译失败：{out}");
    assert!(out.contains("E2001"), "应报 E2001：{out}");
    assert!(
        out.contains("btn.edge") && (out.contains("只允许") || out.contains("重复")),
        "诊断应点名 btn.edge 与唯一性规则：{out}"
    );
}
