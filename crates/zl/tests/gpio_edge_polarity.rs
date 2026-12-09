//! **`Gpio.Exti(edge = 1|2|3)` 的 C 宿主档边沿极性真跑**（task-156）。
//!
//! 机制：C 后端事件是 main 上下文轮询（`zl_tick_body`）；`zl test` 里用 `step(1ms)` 驱动
//! （与 `can_event.rs` 同一条真实路径）。宿主是**假 GPIO**：电平 = 最近一次 `zl_gpio_set`
//! 的逻辑值，`bind btn = FakeGpio()` 后测试用 `btn.high()/low()` 注入序列；
//! `zl_gpio_poll_edge_polarity(h, edge)` 记录"上一拍电平"：edge=1 仅上升、2 仅下降、
//! 3 任意变化（旧函数 `zl_gpio_poll_edge(h)` 不动 = 任意变化，产物逐字节不变）。
//! **不是硬件边沿检测；真机档无极性事实 ⇒ E8002 点名；真板未验证 ✗。**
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

fn fixture(tag: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/gpio-edge-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let chip = workspace_root().join("packages/chip/st/stm32f103c8t6");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/gpio-edge-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写 zl.toml");
    dir
}

fn run_test(dir: &Path) -> (bool, String) {
    let out = Command::new(zl())
        .args(["test", "main.zl"])
        .current_dir(dir)
        .output()
        .expect("运行 zl test");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 生成一个边沿极性用例：低→高→低→高→低 共 4 条边沿（上升 2、下降 2），
/// 处理器只做 `state.n +% 1`；断言触发次数 = 该极性的边沿数。
fn run_case(tag: &str, edge: u32, want: u16) {
    let dir = fixture(tag);
    std::fs::write(
        dir.join("main.zl"),
        format!(
            "import \"st/stm32f103c8t6\" as chip\n\n\
             periph btn: Gpio.Exti(edge = {edge}) on chip.pa0\n\n\
             state S = {{\n  n: u16 = 0\n}}\n\n\
             on btn.edge {{\n  state.n = state.n +% 1u16\n}}\n\n\
             fn main() {{}}\n\n\
             test \"edge = {edge}：只有对应极性的边沿触发\" {{\n\
             \x20 bind btn = FakeGpio()\n\
             \x20 step(1ms)\n\
             \x20 btn.high()\n\
             \x20 step(1ms)\n\
             \x20 btn.low()\n\
             \x20 step(1ms)\n\
             \x20 btn.high()\n\
             \x20 step(1ms)\n\
             \x20 assert state.n == {want}u16\n\
             }}\n"
        ),
    )
    .expect("写源文件");
    let (ok, out) = run_test(&dir);
    assert!(ok, "`Gpio.Exti(edge = {edge})` 应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// `edge = 1`（上升沿）：序列 低→高→低→高→低 中只有 **2** 次上升沿触发。
#[test]
fn edge_rising_only() {
    run_case("rising", 1, 2);
}

/// `edge = 2`（下降沿）：**1** 次下降沿触发。
#[test]
fn edge_falling_only() {
    run_case("falling", 2, 1);
}

/// `edge = 3`（任意变化，缺省）：**3** 条边沿都触发（旧函数口径）。
#[test]
fn edge_any_change() {
    run_case("any", 3, 3);
}

/// **C 真机档仍点名**：芯片契约的边沿轮询没有极性参数 ⇒ `edge = 1` 在真机档 E8002。
#[test]
fn c_real_target_exti_polarity_is_named() {
    let dir = fixture("real");
    std::fs::write(
        dir.join("main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph btn: Gpio.Exti(edge = 1) on chip.pa0\n\n\
         on btn.edge { }\n\n\
         fn main() {}\n",
    )
    .expect("写源文件");
    let out = Command::new(zl())
        .args(["build", "--target", "thumbv7m-none-eabi", "main.zl"])
        .current_dir(&dir)
        .output()
        .expect("运行 zl build");
    assert!(!out.status.success(), "真机档 edge=1 应编译失败");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("E8002"), "应报 E8002：{text}");
    assert!(
        text.contains("edge") && (text.contains("极性") || text.contains("真机档")),
        "点名应说清真机档缺边沿极性事实：{text}"
    );
}
