//! **跨包事件导出：`pub periph` + `on <别名>.<外设>.<事件>`（task-172）**。
//!
//! 机制：导出包把外设声明成 **`pub periph <名>: <族>(…) on <引脚>`**；依赖包 `import` 它后
//! 可以写 `on <别名>.<外设>.<事件> { … }`。HIR 校验「`pub` 才能导出 / 事件名必须在
//! spec 的族 events 闭集里」并登记跨包外设引用；MIR 按导入包 C 前缀合成**带引脚的真外设**；
//! C 后端的事件处理器仍是 **main 上下文轮询**，宿主档可用 `bind … = FakeGpio()` + `step(1ms)`
//! **真触发**（与单包事件同一条路径，不是假触发）。
//!
//! **真板未验证 ✗**：这里只证明宿主真跑（C 后端）与 HIR/MIR 解析；AVR/8051/Xtensa 的
//! 跨包事件不在本任务范围（各自后端的既有事件护栏不变）。
//!
//! 反空转：把 HIR 的"必须 `pub`"检查放宽成"未导出也放行"，`unexported_periph_event_is_e2001`
//! 会立刻变红；把事件名闭集检查去掉，`unknown_event_on_exported_periph_is_e2001` 会变红。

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

/// 两 units：`deps/periph-lib`（导出 `pub periph`）+ 根 app（依赖它、写跨包事件）。
fn project(tag: &str, lib_src: &str, app_src: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/cross-pkg-event-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建 app src");
    let lib = dir.join("deps/periph-lib");
    std::fs::create_dir_all(lib.join("src")).expect("建 lib src");
    let chip = root.join("packages/chip/st/stm32f103c8t6");
    std::fs::write(
        lib.join("zl.toml"),
        format!(
            "[package]\nname        = \"test/periph-lib\"\nversion     = \"0.1.0\"\n\
             kind        = \"driver\"\ndescription = \"跨包事件导出夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写 lib 清单");
    std::fs::write(lib.join("src/lib.zl"), lib_src).expect("写 lib 源");
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname        = \"test/cross-pkg-event-app\"\nversion     = \"0.1.0\"\n\
         kind        = \"app\"\ndescription = \"跨包事件 e2e\"\nlicense     = \"MIT OR Apache-2.0\"\n\
         zl          = \">=0.3.0\"\n\n[dependencies]\n\
         \"test/periph-lib\" = { path = \"deps/periph-lib\" }\n",
    )
    .expect("写 app 清单");
    std::fs::write(dir.join("src/main.zl"), app_src).expect("写 app 源");
    dir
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

const LIB_PUB: &str = "import \"st/stm32f103c8t6\" as chip\n\n\
                       pub periph btn: Gpio.Output on chip.pc13\n";

const APP_EDGE: &str = "import \"test/periph-lib\" as board\n\n\
                        state S = {\n  edges: u16 = 0\n}\n\n\
                        on board.btn.edge {\n  state.edges = state.edges +% 1u16\n}\n\n\
                        fn main() {}\n\n\
                        test \"跨包 on board.btn.edge 真触发\" {\n\
                        \x20 bind board.btn = FakeGpio()\n\
                        \x20 assert state.edges == 0u16\n\
                        \x20 board.btn.set(true)\n\
                        \x20 step(1ms)\n\
                        \x20 assert state.edges == 0u16\n\
                        \x20 board.btn.set(false)\n\
                        \x20 step(1ms)\n\
                        \x20 assert state.edges == 1u16\n\
                        \x20 board.btn.set(true)\n\
                        \x20 step(1ms)\n\
                        \x20 assert state.edges == 2u16\n\
                        }\n";

/// **L2 真跑**：导出包 `pub periph btn` + 依赖包 `on board.btn.edge`，
/// 宿主档 `bind … = FakeGpio()` 注入电平、`step(1ms)` 走 tick 轮询 ⇒ 处理器真的执行
/// （state.edges 逐拍断言；第一次轮询只记基准不触发，与 `zl_gpio_poll_edge` 语义一致）。
#[test]
fn cross_package_edge_event_really_fires_in_host_run() {
    let dir = project("run", LIB_PUB, APP_EDGE);
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(ok, "跨包事件应在 C 宿主档真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "应有测试通过汇总：{out}");
}

/// **HIR 可见性**：导出包只写普通 `periph`（没有 `pub`）⇒ 下游 `on board.btn.edge` 必须
/// `E2001` 点名「导出包必须声明 `pub periph`」，**不许静默忽略**。
#[test]
fn unexported_periph_event_is_e2001() {
    let lib = "import \"st/stm32f103c8t6\" as chip\n\nperiph btn: Gpio.Output on chip.pc13\n";
    let dir = project("unexported", lib, APP_EDGE);
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(!ok, "未导出的 periph 不应允许跨包事件：{out}");
    assert!(out.contains("E2001"), "应点名 E2001：{out}");
    assert!(
        out.contains("pub periph") && out.contains("board.btn"),
        "诊断应说清需要 `pub periph` 并指出 board.btn：{out}"
    );
}

/// **事件闭集**：导出句柄存在但事件名不在该族 `events` 里 ⇒ `E2001` 并列出可用事件。
#[test]
fn unknown_event_on_exported_periph_is_e2001() {
    let app = APP_EDGE.replace("on board.btn.edge", "on board.btn.bogus_event");
    let dir = project("unknown-event", LIB_PUB, &app);
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(!ok, "未知事件名不应通过：{out}");
    assert!(out.contains("E2001"), "应点名 E2001：{out}");
    assert!(
        out.contains("edge"),
        "诊断应列出该族可用事件（至少含 `edge`）：{out}"
    );
}

/// **重复处理器**：同一个跨包句柄的同一个事件只允许一个 `on`（与单包规则一致）⇒ `E2001`。
#[test]
fn duplicate_cross_package_handler_is_e2001() {
    let app = APP_EDGE.replace(
        "on board.btn.edge {",
        "on board.btn.edge {\n  state.edges = state.edges +% 0u16\n}\n\non board.btn.edge {",
    );
    let dir = project("duplicate", LIB_PUB, &app);
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(!ok, "重复的跨包事件处理器不应通过：{out}");
    assert!(out.contains("E2001"), "应点名 E2001：{out}");
    assert!(
        out.contains("只允许") && out.contains("board.btn.edge"),
        "诊断应说清每个事件只允许一个处理器：{out}"
    );
}
