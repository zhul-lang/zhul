//! 引脚**存在性**校验（⑦ 的回归）：`on chip.<脚>` 的脚必须在芯片包的 `[pin.*]` 里。
//!
//! 修前有两条路都不报错：
//!
//! 1. **脚名写错但形状对**（`on chip.pa4`，而 F103C8T6 的包只有 17 个脚、没有 PA4）——
//!    以前这条**根本走不到**：别名丢失的静默 bug 让它变成 `{0xFF, 0xFF}` 占位
//!    （`examples/w25q64-jedec` 的片选就是这样蒙过去的，见 `chip_alias.rs`）；
//!    别名修好之后它会报 `E2001`，但 note 只有一句"芯片包没有该引脚" —— 不说**有哪些脚**，
//!    也不说 `[pin.*]` 在哪，用户只能去翻包。
//! 2. **`on chip.gpio.pa4`（三段）** —— `resolve_binding` 开头 `path.len() != 2` 直接
//!    `return Binding::default()`：**不报错、不绑定**，cgen 发 `{0xFFu, 0xFFu}` 占位
//!    ⇒ 编得过、上板才炸（就是"假引脚号"那类最坏的情况）。修前实测 `zl check` 说"无问题"。
//!
//! 三条断言：
//!  1. 脚不存在 ⇒ `E2001` + **列出该芯片包有哪些脚** + 指出 `[pin.*]`（报错原文逐字断言）；
//!  2. 三段写法 ⇒ 也报 `E2001`（不许静默），note 说明 `on` 只收两段并给出脚表；
//!  3. 脚存在 ⇒ 仍然编得过（不许把正常写法一起打死）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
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

/// 夹具：依赖指向仓库里**真的**芯片包（这样脚表就是那个包的真实事实）。
fn fixture(tag: &str, source: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/pin-exists-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/pin-exists-{tag}\"\n\
             version     = \"0.1.0\"\nkind        = \"app\"\n\
             description = \"引脚存在性校验\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(dir.join("src").join(format!("{tag}.zl")), source).expect("写夹具源文件");
    dir
}

/// `zl check` 一个夹具，返回（成功与否，输出）。
fn check(dir: &Path, entry: &str) -> (bool, String) {
    run(dir, &["check", entry])
}

/// ① 脚不存在：`E2001` + 脚表 + `[pin.*]` 指引（原文断言）。
#[test]
fn a_missing_chip_pin_is_named_with_the_pin_table() {
    // F103C8T6 的芯片包声明了 17 个脚，**没有 PA4**（见 chip.toml 的 [pin.*]）。
    let src = "import \"st/stm32f103c8t6\" as chip\n\n\
               periph ghost: Gpio.Output on chip.pa4\n\n\
               every 1s {\n  ghost.set(false)\n}\n";
    let dir = fixture("missing", src);
    let (ok, log) = check(&dir, "src/missing.zl");
    assert!(
        !ok,
        "脚不存在必须编不过（否则会生成 {{0xFF,0xFF}} 的假引脚）：\n{log}"
    );

    // 报错原文：码 + 脚名 + 该包声明的脚表 + [pin.*]
    for needle in [
        "error[E2001]",
        "芯片包 `st/stm32f103c8t6` 的 `[pin.*]` 里没有 `pa4`",
        "pa0、pa1、pa10、pa5", // 脚表按字典序（芯片包里有 17 个脚）
        "pc13",
        "（共 17 个）",
        "`[pin.pa4]`",
    ] {
        assert!(log.contains(needle), "报错里应有 `{needle}`：\n{log}");
    }
    // 不许再是修前那句只说"没有"的话（不说有哪些脚）
    assert!(
        !log.contains("= note: 芯片包没有该引脚"),
        "note 必须列出脚表，而不是只写一句「芯片包没有该引脚」：\n{log}"
    );
}

/// ② 三段写法：修前**静默**（`zl check` 说"无问题"、生成 `{0xFF,0xFF}`），现在必须报错。
#[test]
fn a_multi_segment_pin_path_is_not_silent() {
    let src = "import \"st/stm32f103c8t6\" as chip\n\n\
               periph ghost: Gpio.Output on chip.gpio.pa4\n\n\
               every 1s {\n  ghost.set(false)\n}\n";
    let dir = fixture("segments", src);
    let (ok, log) = check(&dir, "src/segments.zl");
    assert!(
        !ok,
        "`on chip.gpio.pa4` 必须报错（修前这里是静默的 —— 生成 {{0xFF,0xFF}} 假引脚）：\n{log}"
    );
    for needle in [
        "error[E2001]",
        "`on` 只收两段",
        "`chip.gpio.pa4` 有 3 段",
        "芯片包 `st/stm32f103c8t6` 声明的脚是",
        "[pin.*]",
    ] {
        assert!(log.contains(needle), "报错里应有 `{needle}`：\n{log}");
    }
}

/// ③ 正例：脚表里有的脚照样能用（这条防止"把正常写法一起打死"）。
#[test]
fn an_existing_chip_pin_still_compiles() {
    let src = "import \"st/stm32f103c8t6\" as chip\n\n\
               periph led: Gpio.Output on chip.pc13\n\n\
               every 1s {\n  led.set(true)\n}\n";
    let dir = fixture("present", src);
    let (ok, log) = check(&dir, "src/present.zl");
    assert!(ok, "`on chip.pc13`（脚表里有）应编得过：\n{log}");
}
