//! **外设句柄作函数形参/返回值**（task-71）：驱动封装的语言层缺口。
//!
//! 背景：`periph` 句柄以前只能在顶层/模块级用；写驱动库时没法把句柄传给
//! `fn blink(led: Gpio.Output)`。本文件把三件事钉进门禁：
//!
//! * **L1 形参**（MIR 早先就支持，本任务补验收）：`fn blink(led: Gpio.Output)` + `blink(led)`；
//!   C 后端生成 `static void zl_fn_blink(u8 v_led)`、实参是 `ZL_PERIPH_led`；真编链出 ELF。
//!   宿主档 `zl test` 里 `bind led = FakeGpio()` 后把替身传给函数、断言 `writes()`。
//! * **L2 返回值**（本任务实现）：`fn pick() -> Gpio.Output { led }`、`blink(pick())`、
//!   `let x = pick(); x.high()`；C 侧 `static u8 zl_fn_pick(void)`（句柄 = `u8` 标签）。
//! * **边界**：句柄族校验（`Gpio.Output` 传给 `Timer` 形参 ⇒ `E3001`）；
//!   `state` 存句柄 ⇒ `E3001` 点名（句柄没有值语义，应作形参）；
//!   跨包句柄作实参（`blink(board.led1)`，与 task-52 的合成句柄同一套）；
//!   同一句柄传两次。
//!
//! **L3（AVR/Xtensa/8051 自研后端）未做 ✗**：这三个后端各自还卡在更前面的骨架限制
//! （AVR：用户函数连参数都不支持，`E8002`「本骨架的用户函数不带参数（AVR 的调用约定还没实现）」；
//! Xtensa：形参类型只做 `u32/i32/bool/u8`；8051：表达式语句还不支持）。MIR 里句柄就是
//! `Ty::Handle`（C 侧 `u8` 标签），后端骨架补齐后可直接复用，无需语言层改动。
//!
//! **真板未验证 ✗**：本文件只证明"生成什么 C / 能不能编链 / 宿主真跑"，不证明硅上时序。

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

/// 建一个夹具工程（`deps` 是 `[dependencies]` 正文；入口在 `src/main.zl`）。
fn fixture(tag: &str, deps: &str, main_src: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/periph-param-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/periph-param-{tag}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"外设句柄作形参/返回值 e2e\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n{deps}"
        ),
    )
    .expect("写夹具清单");
    std::fs::write(dir.join("src").join("main.zl"), main_src).expect("写夹具源文件");
    dir
}

/// 跑一次真机构建 + `--emit-c`。返回 `(ok, 日志, 生成的 C 路径, ELF 路径)`。
fn build(dir: &Path, target: &str) -> (bool, String, PathBuf, PathBuf) {
    let c = dir.join("gen.c");
    let elf = dir.join("app.elf");
    let args = [
        "build",
        "--rebuild",
        "--release",
        "--target",
        target,
        "--emit-c",
        c.to_str().expect("路径"),
        "-o",
        elf.to_str().expect("路径"),
        "src/main.zl",
    ];
    let (ok, log) = run(dir, &args);
    (ok, log, c, elf)
}

fn chip_deps(chip: &str) -> String {
    format!(
        "\"{chip}\" = {{ path = \"{}\" }}\n",
        workspace_root().join("packages/chip").join(chip).display()
    )
}

fn bluepill_deps() -> String {
    let dir = workspace_root().join("packages/board/zhul/bluepill");
    let manifest = dir.join("zl.toml");
    // 读回来核对（不是只查存在性）：包名必须是 `zhul/bluepill`，否则依赖名/路径会对不上
    let text = std::fs::read_to_string(&manifest)
        .unwrap_or_else(|e| panic!("读不到板级包清单 {}：{e}", manifest.display()));
    assert!(
        text.contains("name = \"zhul/bluepill\"")
            || text.contains("name        = \"zhul/bluepill\""),
        "板级包清单里的包名不是 zhul/bluepill：\n{text}"
    );
    format!("\"zhul/bluepill\" = {{ path = \"{}\" }}\n", dir.display())
}

fn assert_built(ok: bool, log: &str, c: &Path, elf: &Path, what: &str) -> String {
    assert!(ok, "{what} 应能构建：\n{log}");
    let ctext = match std::fs::read_to_string(c) {
        Ok(s) => s,
        Err(e) => panic!("{what} 应生成 C：{e}\n{log}"),
    };
    assert!(ctext.len() > 100, "{what} 生成的 C 太短：\n{ctext}");
    assert!(elf.is_file(), "{what} 应链接出 ELF：{}", elf.display());
    ctext
}

// ── L1：形参 ──────────────────────────────────────────────────────────

/// L1：`fn blink(led: Gpio.Output)` + `blink(led)` ⇒ C 侧句柄形参是 `u8` 局部变量，
/// 实参是全局句柄标签 `ZL_PERIPH_led`；真编链出 ELF。
#[test]
fn l1_handle_param_builds_c_and_links() {
    let src = r#"import "st/stm32f103c8t6" as chip

periph led: Gpio.Output on chip.pc13

fn blink(led: Gpio.Output) {
  led.high()
}

fn main() {
  blink(led)
}
"#;
    let dir = fixture("l1", &chip_deps("st/stm32f103c8t6"), src);
    let (ok, log, c, elf) = build(&dir, "zhul/cortex-m3");
    let ctext = assert_built(ok, &log, &c, &elf, "L1 句柄形参");
    assert!(
        ctext.contains("static void zl_fn_blink(u8 v_led)"),
        "句柄形参在 C 侧应是 u8 局部变量：\n{ctext}"
    );
    assert!(
        ctext.contains("zl_fn_blink(ZL_PERIPH_led)"),
        "实参应是全局句柄标签：\n{ctext}"
    );
}

/// L1 宿主真跑：`bind led = FakeGpio()` 之后把替身传给函数，函数里的 `led.high()`
/// 记到**调用方绑定的那个替身**上 ⇒ `led.writes() == 1`。
#[test]
fn l1_handle_param_receives_fake_and_counts_writes() {
    let src = r#"import "st/stm32f103c8t6" as chip

periph led: Gpio.Output on chip.pc13

fn blink(led: Gpio.Output) {
  led.high()
}

fn twice(led: Gpio.Output) {
  blink(led)
}

test "替身句柄传给函数" {
  bind led = FakeGpio()
  blink(led)
  assert led.writes() == 1
}

test "形参再转发给下一层" {
  bind led = FakeGpio()
  twice(led)
  assert led.writes() == 1
}

test "同一句柄传两次" {
  bind led = FakeGpio()
  blink(led)
  blink(led)
  assert led.writes() == 2
}
"#;
    let dir = fixture("l1-host", &chip_deps("st/stm32f103c8t6"), src);
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(ok, "宿主档应真跑通过：\n{out}");
    assert!(
        out.contains("全部 3 个测试通过"),
        "应有 3 个测试通过：\n{out}"
    );
    for name in ["替身句柄传给函数", "形参再转发给下一层", "同一句柄传两次"]
    {
        assert!(out.contains(name), "应出现断言「{name}」：\n{out}");
    }
}

// ── L2：返回值 ────────────────────────────────────────────────────────

/// L2：`fn pick() -> Gpio.Output { led }` ⇒ C 侧 `static u8 zl_fn_pick(void)`；
/// `blink(pick())` 把返回的句柄标签直接当实参。
#[test]
fn l2_handle_return_builds_c_and_links() {
    let src = r#"import "st/stm32f103c8t6" as chip

periph led: Gpio.Output on chip.pc13

fn pick() -> Gpio.Output {
  led
}

fn blink(led: Gpio.Output) {
  led.high()
}

fn main() {
  blink(pick())
}
"#;
    let dir = fixture("l2", &chip_deps("st/stm32f103c8t6"), src);
    let (ok, log, c, elf) = build(&dir, "zhul/cortex-m3");
    let ctext = assert_built(ok, &log, &c, &elf, "L2 句柄返回值");
    assert!(
        ctext.contains("static u8 zl_fn_pick(void)"),
        "返回值在 C 侧应是 u8（句柄标签）：\n{ctext}"
    );
    assert!(
        ctext.contains("zl_fn_blink(zl_fn_pick())"),
        "返回的句柄应能直接作实参：\n{ctext}"
    );
}

/// L2 宿主真跑：返回值绑到局部变量后调方法（`let x = pick(); x.high()`），
/// 以及再当实参传给别的函数。
#[test]
fn l2_handle_return_host_test_with_fake() {
    let src = r#"import "st/stm32f103c8t6" as chip

periph led: Gpio.Output on chip.pc13

fn pick() -> Gpio.Output {
  led
}

fn blink(led: Gpio.Output) {
  led.high()
}

test "返回值局部变量再调方法" {
  bind led = FakeGpio()
  let x = pick()
  x.high()
  assert led.writes() == 1
}

test "返回值局部变量再当实参" {
  bind led = FakeGpio()
  let x = pick()
  blink(x)
  assert led.writes() == 1
}
"#;
    let dir = fixture("l2-host", &chip_deps("st/stm32f103c8t6"), src);
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(ok, "宿主档应真跑通过：\n{out}");
    assert!(
        out.contains("全部 2 个测试通过"),
        "应有 2 个测试通过：\n{out}"
    );
}

// ── 边界：族校验 / state / 跨包 ────────────────────────────────────────

/// 句柄族校验：`Gpio.Output` 传给 `Timer` 形参 ⇒ `E3001`（点名 expected/actual），
/// 不生成半成品 C。
#[test]
fn handle_family_mismatch_is_named() {
    let src = r#"import "st/stm32f103c8t6" as chip

periph led: Gpio.Output on chip.pc13

fn stop(t: Timer) {
  t.stop()
}

fn main() {
  stop(led)
}
"#;
    let dir = fixture("family", &chip_deps("st/stm32f103c8t6"), src);
    let (ok, log, c, _) = build(&dir, "zhul/cortex-m3");
    assert!(!ok, "族不符应构建失败：\n{log}");
    assert!(log.contains("E3001"), "诊断码应是 E3001：\n{log}");
    assert!(
        log.contains("Timer") && log.contains("Gpio.Output"),
        "诊断要点名 expected/actual：\n{log}"
    );
    assert!(
        std::fs::read(&c).is_err(),
        "被点名时不该留下生成的 C（半成品）"
    );
}

/// `state` 里存句柄 ⇒ `E3001` 点名（句柄没有值语义；应作函数形参）。
#[test]
fn state_cannot_store_handle() {
    let src = r#"import "st/stm32f103c8t6" as chip

periph led: Gpio.Output on chip.pc13

state S = {
  h: Gpio.Output = led
}

fn main() {}
"#;
    let dir = fixture("state", &chip_deps("st/stm32f103c8t6"), src);
    let (ok, log, c, _) = build(&dir, "zhul/cortex-m3");
    assert!(!ok, "state 存句柄应构建失败：\n{log}");
    assert!(log.contains("E3001"), "诊断码应是 E3001：\n{log}");
    assert!(
        log.contains("句柄不能作") && log.contains("形参"),
        "诊断要说清「作形参」的改法：\n{log}"
    );
    assert!(
        std::fs::read(&c).is_err(),
        "被点名时不该留下生成的 C（半成品）"
    );
}

/// 跨包句柄作实参（`blink(board.led1)`）：合成句柄名与 task-52 的
/// `board.led1.high()` 同一套（`ZL_PERIPH_<包前缀>led1`），真编链出 ELF。
#[test]
fn cross_package_handle_argument_builds() {
    let src = r#"import "zhul/bluepill" as board

fn blink(led: Gpio.Output) {
  led.high()
}

fn main() {
  blink(board.led1)
}
"#;
    let dir = fixture("cross", &bluepill_deps(), src);
    let (ok, log, c, elf) = build(&dir, "zhul/cortex-m3");
    let ctext = assert_built(ok, &log, &c, &elf, "跨包句柄作实参");
    assert!(
        ctext.contains("ZL_PERIPH_zhul_bluepill__led1"),
        "跨包句柄应合成同一套名字：\n{ctext}"
    );
    assert!(
        ctext.contains("zl_fn_blink(ZL_PERIPH_zhul_bluepill__led1)"),
        "跨包句柄应能直接作实参：\n{ctext}"
    );
}
