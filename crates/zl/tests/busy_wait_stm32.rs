//! **`busy_wait_us` 在 STM32 真机档可用**（task-106）：语言层 `busy_wait_us` 由 cgen 转发生成
//! `void zl_busy_wait_us(u32 us) { zl_delay_us(us); }`，而 `zl_delay_us` 是**芯片包**提供的真实
//! µs 延时（G070 = Cortex-M0+ 用 SysTick 的 VAL 递减计数；M4/M7 用 DWT 的 CYCCNT）。
//!
//! 这里**真构建**（`zl build --target zhul/cortex-m4f | cortex-m0plus | cortex-m7`）并断言：
//! 生成的 C 里出现转发 glue（而不是 `#error "芯片包没有微秒延时"`）、能链接出 ELF。
//! **真板未验证 ✗**：只证明生成/链接与符号可用，没有上板测量延时精度。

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
    let dir = workspace_root().join(format!("target/zl-e2e/busy-wait-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建夹具目录");
    let chip_path = workspace_root().join("packages/chip").join(chip);
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhulong-test/busy-wait-{tag}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"busy_wait_us → zl_delay_us e2e\"\n\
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

/// 逐芯片断言：构建成功、生成的 C 里有转发 glue、`zl_delay_us` 没被 cgen 的 `#error` 挡住、
/// ELF 真的链出来了（符号存在 ⇒ 链接成功）。
fn check(tag: &str, chip: &str, target: &str, main_src: &str) {
    let dir = fixture(tag, chip, main_src);
    let (ok, log, c, elf) = build(&dir, target);
    assert!(ok, "busy_wait_us 在 {tag}（{chip}）上应能构建：\n{log}");
    let ctext = std::fs::read_to_string(&c).expect("读生成的 C");
    assert!(
        ctext.contains("void zl_busy_wait_us(u32 us) { zl_delay_us(us); }"),
        "{tag}：生成的 C 里应有语言层 → 芯片包 zl_delay_us 的转发 glue：\n{ctext}"
    );
    assert!(
        !ctext.contains("#error \"芯片包") || !ctext.contains("没有微秒延时"),
        "{tag}：不应再出现「芯片包没有微秒延时」的编译期点名：\n{ctext}"
    );
    let elf_len = std::fs::metadata(&elf).map(|m| m.len()).unwrap_or(0);
    assert!(
        elf_len > 0,
        "{tag}：应真的链接出 ELF（{}）：\n{log}",
        elf.display()
    );
}

const APP_M4: &str = "import \"st/stm32f401ccu6\" as chip\n\n\
                      periph led: Gpio.Output on chip.pa0\n\n\
                      fn main() {\n  led.set(true)\n  busy_wait_us(20u32)\n}\n";

const APP_M0: &str = "import \"st/stm32g070rbt6\" as chip\n\n\
                      periph led: Gpio.Output on chip.pa0\n\n\
                      fn main() {\n  led.set(true)\n  busy_wait_us(20u32)\n}\n";

const APP_M7: &str = "import \"st/stm32h743vit6\" as chip\n\n\
                      periph led: Gpio.Output on chip.pa0\n\n\
                      fn main() {\n  led.set(true)\n  busy_wait_us(20u32)\n}\n";

/// M4（DWT CYCCNT）：F401CCU6。
#[test]
fn f401_busy_wait_forwards_to_dwt_delay() {
    check("f401", "st/stm32f401ccu6", "zhul/cortex-m4f", APP_M4);
}

/// M0+（SysTick VAL）：G070RBT6 —— 这颗没有 DWT，必须靠 SysTick 的递减计数。
#[test]
fn g070_busy_wait_forwards_to_systick_delay() {
    check("g070", "st/stm32g070rbt6", "zhul/cortex-m0plus", APP_M0);
}

/// M7（DWT CYCCNT）：H743VIT6。
#[test]
fn h743_busy_wait_forwards_to_dwt_delay() {
    check("h743", "st/stm32h743vit6", "zhul/cortex-m7", APP_M7);
}
