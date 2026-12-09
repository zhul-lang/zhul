//! **C 后端消费 7 颗 STM32 的 ADC 驱动**（task-57）的端到端：
//! 写 `Adc(resolution_bits = …)` / `Adc(continuous = true)` 时，cgen 应生成
//! `zl_adc_init_pin_ex` / `zl_adc_read_pin_ex` 并**真编链出 ELF**；不写配置时仍走老接口
//! `zl_adc_init_pin` / `zl_adc_read_pin`（本任务给这 7 颗补了老接口包装，所以默认路径也能链接）。
//!
//! 覆盖：F401CCU6（`zhul/cortex-m4f`，12 位档）、G431CBT6（`zhul/cortex-m4f`，N<12 右移档）、
//! 以及 F401 不写配置的默认路径。
//!
//! **真板未验证 ✗**：本文件只证明"生成什么调用、能不能编链"；寄存器级行为在
//! `hal_stm32f4xx/g0/g4/h7` 的宿主夹具里逐条断言（真编 `registers.c`）。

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
    let dir = workspace_root().join(format!("target/zl-e2e/adc-stm32-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建夹具目录");
    let chip_path = workspace_root().join("packages/chip").join(chip);
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhulong-test/adc-stm32-{tag}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"STM32 ADC 驱动 e2e\"\n\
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

fn assert_built(ok: bool, log: &str, c: &Path, elf: &Path, what: &str) -> String {
    assert!(ok, "{what} 应能构建：\n{log}");
    assert!(c.is_file(), "{what} 应产出生成的 C：{}\n{log}", c.display());
    let ctext = std::fs::read_to_string(c).expect("读生成的 C");
    assert!(!ctext.trim().is_empty(), "{what} 生成的 C 不能是空文件");
    let elf_len = std::fs::metadata(elf).map(|m| m.len()).unwrap_or(0);
    assert!(
        elf_len > 0,
        "{what} 应真的链接出 ELF（{}）：\n{log}",
        elf.display()
    );
    ctext
}

/// ① F401CCU6 `Adc(resolution_bits = 12, continuous = true)` ⇒ 生成 `_ex` + 两张句柄表，
/// 真编链出 ELF。
#[test]
fn f401_adc_config_generates_ex_calls_and_links() {
    let src = "import \"st/stm32f401ccu6\" as chip\n\n\
               periph pot: Adc(resolution_bits = 12, continuous = true) on chip.pa0\n\n\
               state S = {\n  x: u16 = 0\n}\n\n\
               fn main() {\n  state.x = pot.read()\n}\n";
    let dir = fixture("f401", "st/stm32f401ccu6", src);
    let (ok, log, c, elf) = build(&dir, "zhul/cortex-m4f");
    let ctext = assert_built(ok, &log, &c, &elf, "F401 Adc(12, continuous)");
    assert!(
        ctext.contains(
            "zl_adc_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_adc_res[i], zl_adc_cont[i])"
        ),
        "写了分辨率/连续应生成 init_ex：\n{ctext}"
    );
    assert!(
        ctext.contains("zl_adc_read_pin_ex(zl_pins[h].port, zl_pins[h].bit, zl_adc_res[h])"),
        "应生成 read_ex（每次传 N）：\n{ctext}"
    );
    assert!(
        ctext.contains("static const u8 zl_adc_res[] = {") && ctext.contains("12u, /* pot */"),
        "N 表里该句柄应是 12：\n{ctext}"
    );
    assert!(
        ctext.contains("static const u8 zl_adc_cont[] = {") && ctext.contains("1u, /* pot */"),
        "连续标志表里该句柄应是 1：\n{ctext}"
    );
}

/// ② G431CBT6 `Adc(resolution_bits = 10)`（N<12 ⇒ 驱动右移取高位）⇒ 生成 `_ex` 并出 ELF。
#[test]
fn g431_adc_resolution_below_hw_generates_ex_calls_and_links() {
    let src = "import \"st/stm32g431cbt6\" as chip\n\n\
               periph pot: Adc(resolution_bits = 10) on chip.pa0\n\n\
               state S = {\n  x: u16 = 0\n}\n\n\
               fn main() {\n  state.x = pot.read()\n}\n";
    let dir = fixture("g431", "st/stm32g431cbt6", src);
    let (ok, log, c, elf) = build(&dir, "zhul/cortex-m4f");
    let ctext = assert_built(ok, &log, &c, &elf, "G431 Adc(10)");
    assert!(
        ctext.contains("zl_adc_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_adc_res[i],"),
        "写了 resolution_bits 应生成 init_ex：\n{ctext}"
    );
    assert!(
        ctext.contains("10u, /* pot */"),
        "N 表里该句柄应是 10（驱动按 12→10 右移 2）：\n{ctext}"
    );
}

/// ②b H743VIT6 `Adc(resolution_bits = 14, continuous = true)`（16 位硬件的 14 位档 ⇒ 右移 2）
/// ⇒ 生成 `_ex`、N 表里是 14，并真编链出 ELF（`zhul/cortex-m7`）。
#[test]
fn h743_adc_config_generates_ex_calls_and_links() {
    let src = "import \"st/stm32h743vit6\" as chip\n\n\
               periph pot: Adc(resolution_bits = 14, continuous = true) on chip.pa0\n\n\
               state S = {\n  x: u16 = 0\n}\n\n\
               fn main() {\n  state.x = pot.read()\n}\n";
    let dir = fixture("h743", "st/stm32h743vit6", src);
    let (ok, log, c, elf) = build(&dir, "zhul/cortex-m7");
    let ctext = assert_built(ok, &log, &c, &elf, "H743 Adc(14, continuous)");
    assert!(
        ctext.contains("zl_adc_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_adc_res[i],"),
        "写了分辨率/连续应生成 init_ex：\n{ctext}"
    );
    assert!(
        ctext.contains("14u, /* pot */") && ctext.contains("1u, /* pot */"),
        "N/连续表里该句柄应是 14 / 1：\n{ctext}"
    );
}

/// ②c **只接 ADC2 的脚**（G431CBT6 的 PA4 = ADC2_IN17；task-57 时会点名"没有 ADC1 通道"）
/// ⇒ 现在按引脚自动选 ADC2，生成 `_ex` 并真编链出 ELF。
#[test]
fn g431_adc2_only_pin_builds_and_uses_ex() {
    let src = "import \"st/stm32g431cbt6\" as chip\n\n\
               periph pot: Adc(resolution_bits = 10) on chip.pa4\n\n\
               state S = {\n  x: u16 = 0\n}\n\n\
               fn main() {\n  state.x = pot.read()\n}\n";
    let dir = fixture("g431-pa4-adc2", "st/stm32g431cbt6", src);
    let (ok, log, c, elf) = build(&dir, "zhul/cortex-m4f");
    let ctext = assert_built(ok, &log, &c, &elf, "G431 PA4（只接 ADC2）");
    assert!(
        ctext.contains("zl_adc_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_adc_res[i],"),
        "只有 ADC2 的脚也应生成 init_ex（驱动内部自动选实例）：\n{ctext}"
    );
    assert!(
        ctext.contains("10u, /* pot */"),
        "N 表里该句柄应是 10：\n{ctext}"
    );
}

/// ②d G474RET6 的**只接 ADC3 的脚** PB13 = ADC3_IN5、**只接 ADC5 的脚** PA8 = ADC5_IN1
/// ⇒ 都能构建（驱动按引脚自动选 ADC3/ADC5）。
#[test]
fn g474_adc3_and_adc5_only_pins_build() {
    for (tag, pin) in [("pb13", "pb13"), ("pa8", "pa8")] {
        let src = format!(
            "import \"st/stm32g474ret6\" as chip\n\n\
             periph pot: Adc(resolution_bits = 12, continuous = true) on chip.{pin}\n\n\
             state S = {{\n  x: u16 = 0\n}}\n\n\
             fn main() {{\n  state.x = pot.read()\n}}\n"
        );
        let dir = fixture(format!("g474-{tag}").as_str(), "st/stm32g474ret6", &src);
        let (ok, log, c, elf) = build(&dir, "zhul/cortex-m4f");
        let ctext = assert_built(ok, &log, &c, &elf, &format!("G474 {pin}（只接 ADC3/5）"));
        assert!(
            ctext.contains("zl_adc_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_adc_res[i],"),
            "G474 {pin} 应生成 init_ex：\n{ctext}"
        );
    }
}

/// ②e H743VIT6 的**只接 ADC3 的脚** PC2 = ADC3_IN0（task-57 时这个脚连 `Adc` 能力都没有）
/// ⇒ 本次补 caps + 驱动自动选 ADC3，构建并出 ELF（`zhul/cortex-m7`）。
#[test]
fn h743_adc3_only_pin_builds() {
    let src = "import \"st/stm32h743vit6\" as chip\n\n\
               periph pot: Adc(resolution_bits = 14, continuous = true) on chip.pc2\n\n\
               state S = {\n  x: u16 = 0\n}\n\n\
               fn main() {\n  state.x = pot.read()\n}\n";
    let dir = fixture("h743-pc2-adc3", "st/stm32h743vit6", src);
    let (ok, log, c, elf) = build(&dir, "zhul/cortex-m7");
    let ctext = assert_built(ok, &log, &c, &elf, "H743 PC2（只接 ADC3）");
    assert!(
        ctext.contains("14u, /* pot */") && ctext.contains("1u, /* pot */"),
        "N/连续表里该句柄应是 14 / 1：\n{ctext}"
    );
}

/// ③ 不写配置 ⇒ 老接口（`zl_adc_init_pin`/`zl_adc_read_pin`），且**不生成** `_ex`/配置表；
/// 这 7 颗本任务补了老接口包装，所以默认路径也能真编链出 ELF（以前 ADC 驱动缺失时链接不上）。
#[test]
fn f401_adc_default_path_keeps_old_interface_and_links() {
    let src = "import \"st/stm32f401ccu6\" as chip\n\n\
               periph pot: Adc on chip.pa0\n\n\
               state S = {\n  x: u16 = 0\n}\n\n\
               fn main() {\n  state.x = pot.read()\n}\n";
    let dir = fixture("f401-default", "st/stm32f401ccu6", src);
    let (ok, log, c, elf) = build(&dir, "zhul/cortex-m4f");
    let ctext = assert_built(ok, &log, &c, &elf, "F401 默认 ADC 路径");
    assert!(
        ctext.contains("zl_adc_init_pin(zl_pins[i].port, zl_pins[i].bit);"),
        "不写配置必须仍用老初始化接口：\n{ctext}"
    );
    assert!(
        ctext.contains("return zl_adc_read_pin(zl_pins[h].port, zl_pins[h].bit);"),
        "不写配置必须仍用老读接口：\n{ctext}"
    );
    for want_absent in ["zl_adc_init_pin_ex", "zl_adc_read_pin_ex", "zl_adc_res[]"] {
        assert!(
            !ctext.contains(want_absent),
            "不写配置的生成 C 里不该出现 `{want_absent}`：\n{ctext}"
        );
    }
}
