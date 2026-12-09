//! **`us_now()` / `us_since()` 在 STM32 真机档可用**（task-110）：cgen 在程序真的用时基时生成
//! `u32 zl_us_now(void) { return zl_chip_us_now(); }`，而 `zl_chip_us_now` 是芯片包提供的
//! **真计数器**读取（M4/M7 = DWT CYCCNT 累计；G070/M0+ = SysTick 节拍×1000 + VAL 细分）。
//!
//! 这里**真构建**（`zl build --target zhul/cortex-m4f | cortex-m0plus | cortex-m7`）并断言：
//! ① 生成的 C 里有转发 glue、没有被 `#error "芯片包 … 没有微秒时基"` 挡住；
//! ② ELF 里**真的有** `zl_chip_us_now` 符号（`nm` 查；语言层 `zl_us_now` 可能被内联/GC，证据看生成的 C）；
//! ③ **未使用 `us_now` 的程序不生成**这段 glue（产物边界）。
//! **真板未验证 ✗**：只证明生成/链接与符号可用，没上板测时基精度/回绕。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn fixture(tag: &str, chip: &str, main_src: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/us-now-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建夹具目录");
    let chip_path = workspace_root().join("packages/chip").join(chip);
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhulong-test/us-now-{tag}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"us_now → zl_chip_us_now e2e\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"{chip}\" = {{ path = \"{}\" }}\n",
            chip_path.display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(dir.join("src").join("main.zl"), main_src).expect("写夹具源文件");
    dir
}

fn build(dir: &Path, target: &str) -> (bool, String, PathBuf, PathBuf) {
    let c = dir.join("gen.c");
    let elf = dir.join("app.elf");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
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
        ])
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
        c,
        elf,
    )
}

/// 用 `nm` 查 ELF 符号表（macOS 的 nm 也能读 ELF；与 `zl build` 产物格式无关）。
fn elf_symbols(elf: &Path) -> String {
    let out = Command::new("nm")
        .arg(elf)
        .output()
        .expect("运行 nm（macOS 自带）");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !text.trim().is_empty(),
        "nm 读不出 ELF 符号表（{}）",
        elf.display()
    );
    text
}

const APP_WITH_US: &str = "import \"st/__CHIP__\" as chip\n\n\
                           periph led: Gpio.Output on chip.pa0\n\n\
                           state S = {\n  t: u32 = 0\n}\n\n\
                           fn main() {\n  led.set(true)\n  state.t = us_now()\n\
                           led.set(us_since(state.t) > 100u32)\n}\n";

const APP_NO_US: &str = "import \"st/__CHIP__\" as chip\n\n\
                         periph led: Gpio.Output on chip.pa0\n\n\
                         fn main() {\n  led.set(true)\n}\n";

fn check_with_us(tag: &str, chip: &str, target: &str) {
    let src = APP_WITH_US.replace("__CHIP__", chip);
    let dir = fixture(tag, &format!("st/{chip}"), &src);
    let (ok, log, c, elf) = build(&dir, target);
    assert!(ok, "{tag}：用 us_now() 的程序应能构建：\n{log}");
    let ctext = std::fs::read_to_string(&c).expect("读生成的 C");
    assert!(
        ctext.contains("u32 zl_us_now(void) { return zl_chip_us_now(); }"),
        "{tag}：生成的 C 里应有 us_now → zl_chip_us_now 的转发 glue：\n{ctext}"
    );
    assert!(
        !ctext.contains("没有微秒时基"),
        "{tag}：不应再出现「芯片包没有微秒时基」的编译期点名：\n{ctext}"
    );
    let elf_len = std::fs::metadata(&elf).map(|m| m.len()).unwrap_or(0);
    assert!(
        elf_len > 0,
        "{tag}：应真的链接出 ELF（{}）：\n{log}",
        elf.display()
    );
    let syms = elf_symbols(&elf);
    // ELF 里必须有芯片钩子符号（`zl_chip_us_now` 在芯片包对象里，跨编译单元 ⇒ 不会被内联）。
    // 语言层转发 `zl_us_now` 可能被内联进 main 后由链接器 GC 回收（`--gc-sections`），
    // 所以它的证据看**生成的 C**（上面已断言 glue 文本），不强制留在 ELF 符号表。
    assert!(
        syms.contains("zl_chip_us_now"),
        "{tag}：ELF 里应有 zl_chip_us_now 符号：\n{syms}"
    );
}

/// M4（DWT CYCCNT）：F401CCU6。
#[test]
fn f401_us_now_links_with_dwt_timebase() {
    check_with_us("f401", "stm32f401ccu6", "zhul/cortex-m4f");
}

/// M0+（SysTick 节拍 ×1000 + VAL）：G070RBT6。
#[test]
fn g070_us_now_links_with_systick_timebase() {
    check_with_us("g070", "stm32g070rbt6", "zhul/cortex-m0plus");
}

/// M7（DWT CYCCNT）：H743VIT6。
#[test]
fn h743_us_now_links_with_dwt_timebase() {
    check_with_us("h743", "stm32h743vit6", "zhul/cortex-m7");
}

/// **产物边界**：不使用 `us_now` 的程序**不生成**这段 glue（cgen 的生成条件只看"程序用没用时基"）。
#[test]
fn program_without_us_now_gets_no_us_glue() {
    let src = APP_NO_US.replace("__CHIP__", "stm32f401ccu6");
    let dir = fixture("no-us", "st/stm32f401ccu6", &src);
    let (ok, log, c, _elf) = build(&dir, "zhul/cortex-m4f");
    assert!(ok, "不用 us_now 的程序应能构建：\n{log}");
    let ctext = std::fs::read_to_string(&c).expect("读生成的 C");
    assert!(
        !ctext.contains("zl_chip_us_now") && !ctext.contains("zl_us_now"),
        "不用 us_now 的程序不应生成 µs 时基 glue：\n{ctext}"
    );
}
