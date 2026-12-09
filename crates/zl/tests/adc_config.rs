//! **ADC 配置的 C 后端端到端**（task-49）：`Adc(resolution_bits = …)` /
//! `Adc(continuous = true)` 写完要**真的生效**，不写要**产物逐字节不变**。
//!
//! 背景：task-47 在 `zl-rt` 加了 `zl_adc_init_pin_ex`/`zl_adc_read_pin_ex`，并在 5 颗芯片
//! （STM32F103 c8t6/cbt6、RP2040、RP2350、CH32V003）的 `registers.c` 里真实现了可配分辨率与
//! 连续转换；ESP32-C3 只实现了分辨率（连续点名）。本任务把它们接到 C 后端：
//!
//! * **不写配置** ⇒ 仍用老接口 `zl_adc_init_pin`/`zl_adc_read_pin`（默认 = 硬件满分辨率 + 单次），
//!   生成 C/产物与改动前**逐字节相同**（改动前后的 `main.c`/`app.elf`/`app.bin` 哈希见任务报告）；
//! * **写配置且芯片包驱动已实现** ⇒ 生成 `zl_adc_init_pin_ex(port, bit, N, continuous)` +
//!   `zl_adc_read_pin_ex(port, bit, N)`，每句柄的 N/连续标志进 `zl_adc_res[]`/`zl_adc_cont[]`
//!   两张**句柄序**表（`zl_adc_hook(h)` 的 h 是运行期句柄，只能查表）；并**真编译链接出 ELF**；
//! * **驱动没实现** ⇒ `E8002` 点名（"驱动没有实现可配分辨率"/"驱动没有实现连续模式"），
//!   绝不静默忽略；`resolution_bits` 硬件事实缺键（STM32F103）时按 Lead 决定放行，
//!   运行期由驱动 `N > 硬件位数 ⇒ zl_panic` 兜底。
//!
//! **真板未验证 ✗**：本文件只证明"生成什么调用、能不能编链"，不证明真机上 ADC 读数对。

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
///
/// 每个测试用自己的 `target/zl-e2e/<tag>/` 作 cwd ⇒ 构建目录天然隔离
/// （`zl build` 的产物落在 `<cwd>/target/zl-build/<slug>`，见 `common::e2e_dir` 的注释）。
fn fixture(tag: &str, deps: &str, main_src: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/adc-config-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/adc-config-{tag}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"ADC 配置 C 后端 e2e\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n{deps}"
        ),
    )
    .expect("写夹具清单");
    std::fs::write(dir.join("src").join("main.zl"), main_src).expect("写夹具源文件");
    dir
}

/// 跑一次真机构建 + `--emit-c`。返回 `(ok, 日志, 生成的 C 路径, ELF 路径)`。
///
/// `cc = Some(path)` 时传 `--cc <path>`：非 Arm 目标（RISC-V/CH32V003）要用带 riscv32 后端的
/// clang（与 `hal_ch32v003.rs` / `hal_esp32c3.rs` 同一策略）。
fn build_with_cc(dir: &Path, target: &str, cc: Option<&str>) -> (bool, String, PathBuf, PathBuf) {
    let c = dir.join("gen.c");
    let elf = dir.join("app.elf");
    let mut args: Vec<String> = vec![
        "build".to_string(),
        "--rebuild".to_string(),
        "--release".to_string(),
        "--target".to_string(),
        target.to_string(),
        "--emit-c".to_string(),
        c.to_str().expect("路径").to_string(),
        "-o".to_string(),
        elf.to_str().expect("路径").to_string(),
    ];
    if let Some(cc) = cc {
        args.push("--cc".to_string());
        args.push(cc.to_string());
    }
    args.push("src/main.zl".to_string());
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let (ok, log) = run(dir, &arg_refs);
    (ok, log, c, elf)
}

fn build(dir: &Path, target: &str) -> (bool, String, PathBuf, PathBuf) {
    build_with_cc(dir, target, None)
}

/// 带 riscv32 后端的 clang（本机没有就**跳过并打印原因**，与其它 RISC-V 测试同一策略）。
fn riscv_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang",
        "clang",
        "cc",
        "/usr/bin/clang",
    ] {
        let ok = Command::new(cand)
            .arg("--print-targets")
            .output()
            .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("riscv32"))
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

fn bluepill_deps() -> String {
    format!(
        "\"zhul/bluepill\" = {{ path = \"{}\" }}\n",
        workspace_root()
            .join("packages/board/zhul/bluepill")
            .display()
    )
}

fn chip_deps(chip: &str) -> String {
    format!(
        "\"{chip}\" = {{ path = \"{}\" }}\n",
        workspace_root().join("packages/chip").join(chip).display()
    )
}

/// 蓝 pill 上声明 ADC（`board.ldr1` = PA6 / ADC1_IN6）。
fn bluepill_src(cfg: &str) -> String {
    format!(
        "import \"zhul/bluepill\" as board\n\n\
         periph pot: Adc{cfg} on board.ldr1\n\n\
         state S = {{\n  lux: u16 = 0\n}}\n\n\
         fn main() {{\n  state.lux = pot.read()\n}}\n"
    )
}

fn assert_built(ok: bool, log: &str, c: &Path, elf: &Path, what: &str) {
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
}

/// ① **不写配置**：仍走老接口（`zl_adc_init_pin` / `zl_adc_read_pin`），
/// 不生成 `_ex` 调用、不生成每句柄表；且真编链出 ELF。
///
/// 这是"默认路径逐字节不变"的结构证据：改动前后的产物哈希（main.c/elf/bin/hex/sym 全相同）
/// 记在任务报告里；本测试把"生成的是老接口"钉在测试里，防止以后误改默认路径。
#[test]
fn adc_default_program_keeps_old_interface_and_links() {
    let dir = fixture("default", &bluepill_deps(), &bluepill_src(""));
    let (ok, log, c, elf) = build(&dir, "thumbv7m-none-eabi");
    assert_built(ok, &log, &c, &elf, "不写配置的 ADC 程序");
    let ctext = std::fs::read_to_string(&c).expect("读生成的 C");
    assert!(
        ctext.contains("zl_adc_init_pin(zl_pins[i].port, zl_pins[i].bit);"),
        "不写配置必须仍用老初始化接口：\n{ctext}"
    );
    assert!(
        ctext.contains("return zl_adc_read_pin(zl_pins[h].port, zl_pins[h].bit);"),
        "不写配置必须仍用老读接口：\n{ctext}"
    );
    for want_absent in [
        "zl_adc_init_pin_ex",
        "zl_adc_read_pin_ex",
        "zl_adc_res[]",
        "zl_adc_cont[]",
    ] {
        assert!(
            !ctext.contains(want_absent),
            "不写配置的生成 C 里不该出现 `{want_absent}`（默认路径逐字节不变）：\n{ctext}"
        );
    }
}

/// ② STM32F103 `Adc(resolution_bits = 10)`（N < 硬件 12 位，驱动取高位）：
/// 生成 `_ex` 调用 + 每句柄 N 表，并真编链出 ELF。
///
/// 注意 F103 的 `[adc].resolution_bits` **硬件事实缺键**（vendor 只有 SVD、无数据手册页号）：
/// 按 Lead 决定，只要 `resolution_driver = true` 就允许写，运行期由驱动 `N > 12 ⇒ zl_panic` 兜底。
#[test]
fn adc_f103_resolution_bits_generates_ex_calls_and_links() {
    let dir = fixture(
        "f103-res",
        &bluepill_deps(),
        &bluepill_src("(resolution_bits = 10)"),
    );
    let (ok, log, c, elf) = build(&dir, "thumbv7m-none-eabi");
    assert_built(ok, &log, &c, &elf, "F103 resolution_bits = 10");
    let ctext = std::fs::read_to_string(&c).expect("读生成的 C");
    assert!(
        ctext.contains("zl_adc_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_adc_res[i],"),
        "写了分辨率应生成 init_ex：\n{ctext}"
    );
    assert!(
        ctext
            .contains("return zl_adc_read_pin_ex(zl_pins[h].port, zl_pins[h].bit, zl_adc_res[h]);"),
        "写了分辨率应生成 read_ex（每次传 N）：\n{ctext}"
    );
    assert!(
        ctext.contains("static const u8 zl_adc_res[] = {") && ctext.contains("10u, /* pot */"),
        "每句柄 N 表里该句柄应是 10：\n{ctext}"
    );
}

/// ③ STM32F103 `Adc(continuous = true)`：驱动已实现连续转换（`CR2.CONT`）⇒
/// 生成 init_ex(..., 1) + 连续标志表，并真编链出 ELF。
#[test]
fn adc_f103_continuous_generates_ex_calls_and_links() {
    let dir = fixture(
        "f103-cont",
        &bluepill_deps(),
        &bluepill_src("(continuous = true)"),
    );
    let (ok, log, c, elf) = build(&dir, "thumbv7m-none-eabi");
    assert_built(ok, &log, &c, &elf, "F103 continuous = true");
    let ctext = std::fs::read_to_string(&c).expect("读生成的 C");
    assert!(
        ctext.contains("zl_adc_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_adc_res[i],"),
        "连续转换也要走 init_ex（第四个参数是连续标志）：\n{ctext}"
    );
    assert!(
        ctext.contains("static const u8 zl_adc_cont[] = {") && ctext.contains("1u, /* pot */"),
        "连续标志表里该句柄应是 1：\n{ctext}"
    );
}

/// ④ RP2040 `Adc(resolution_bits = 10, continuous = true)`（Cortex-M0+）：
/// 两颗键都实现（`read_ex` 右移取高位 / `CS.START_MANY`）⇒ 生成 + 编链出 ELF。
#[test]
fn adc_rp2040_resolution_and_continuous_builds() {
    let src = "import \"raspberrypi/rp2040\" as chip\n\n\
               periph pot: Adc(resolution_bits = 10, continuous = true) on chip.gpio26\n\n\
               state S = {\n  lux: u16 = 0\n}\n\n\
               fn main() {\n  state.lux = pot.read()\n}\n";
    let dir = fixture("rp2040-both", &chip_deps("raspberrypi/rp2040"), src);
    let (ok, log, c, elf) = build(&dir, "zhul/cortex-m0plus");
    assert_built(ok, &log, &c, &elf, "RP2040 resolution+continuous");
    let ctext = std::fs::read_to_string(&c).expect("读生成的 C");
    assert!(
        ctext.contains("10u, /* pot */") && ctext.contains("1u, /* pot */"),
        "RP2040 的 N/连续两个表都该有该句柄：\n{ctext}"
    );
    assert!(
        ctext.contains("zl_adc_read_pin_ex(zl_pins[h].port, zl_pins[h].bit, zl_adc_res[h])"),
        "RP2040 也应生成 read_ex：\n{ctext}"
    );
}

/// ⑤ CH32V003 `Adc(continuous = true)`（RISC-V，驱动 `CTLR2.CONT` 已实现）：
/// 生成 init_ex(..., 1) + 连续标志表，并真编链出 ELF。
#[test]
fn adc_ch32v003_continuous_generates_ex_calls_and_links() {
    // CH32V003 的节拍要靠板级 `[clock]` 算重装值（芯片包 `[clock]` 缺失会 E9104）⇒ 用官方评估板包，
    // `board.adc1` 就是 PC4 = ADC1_IN2（板级包 `src/lib.zl` 里已声明）。
    let src = "import \"wch/ch32v003f4p6_evt\" as board\n\n\
               periph pot: Adc(continuous = true) on board.adc1\n\n\
               state S = {\n  lux: u16 = 0\n}\n\n\
               fn main() {\n  state.lux = pot.read()\n}\n";
    let deps = format!(
        "\"wch/ch32v003f4p6_evt\" = {{ path = \"{}\" }}\n",
        workspace_root()
            .join("packages/board/wch/ch32v003f4p6_evt")
            .display()
    );
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang（CH32V003 的 ADC 配置 e2e 需要它）");
        return;
    };
    let dir = fixture("v003-cont", &deps, src);
    let (ok, log, c, elf) = build_with_cc(&dir, "zhul/rv32ec", Some(&cc));
    assert_built(ok, &log, &c, &elf, "CH32V003 continuous = true");
    let ctext = std::fs::read_to_string(&c).expect("读生成的 C");
    assert!(
        ctext.contains("static const u8 zl_adc_cont[] = {") && ctext.contains("1u, /* pot */"),
        "CH32V003 连续标志表里该句柄应是 1：\n{ctext}"
    );
    assert!(
        ctext.contains("zl_adc_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_adc_res[i],"),
        "CH32V003 也应生成 init_ex：\n{ctext}"
    );
}

/// ⑤ ESP32-C3 `Adc(continuous = true)`：硬件支持（`[adc].continuous = true`）但**驱动未实现**
/// （`[adc].continuous_driver = false`）⇒ `E8002` 点名，不生成任何 C。
#[test]
fn adc_esp32c3_continuous_is_named() {
    let src = "import \"espressif/esp32c3\" as chip\n\n\
               periph pot: Adc(continuous = true) on chip.gpio0\n\n\
               fn main() {\n  let x = pot.read()\n}\n";
    let dir = fixture("c3-cont", &chip_deps("espressif/esp32c3"), src);
    let (ok, log, c, _) = build(&dir, "zhul/rv32imc");
    assert!(
        !ok,
        "C3 的 continuous = true 必须被点名（不能静默忽略）：\n{log}"
    );
    assert!(log.contains("E8002"), "诊断码应是 E8002：\n{log}");
    assert!(log.contains("continuous"), "诊断要点名 continuous：\n{log}");
    assert!(
        log.contains("驱动**没有实现**连续模式"),
        "诊断要说清是驱动没实现（不是硬件不支持）：\n{log}"
    );
    // 被点名 = 构建失败：不应留下半成品文件（读回来核对，不是只查存在性）
    let half = std::fs::read(&c);
    assert!(
        half.is_err(),
        "被点名时不该留下生成的 C（半成品）：读取返回 {} 字节",
        half.map(|b| b.len()).unwrap_or(0)
    );
}

/// ⑥ **没有 `[adc]` 事实**的芯片（GD32F103C8T6：有 `Adc` 引脚能力但没有 `[adc]` 段）
/// 写 `resolution_bits` ⇒ `E8002` 点名"没有 `[adc]` 段"，不生成任何 C。
///
/// 注：task-57 已给 7 颗 STM32（F401 等）补了 ADC 驱动 ⇒ 那边现在**合法生成 `_ex`**，
/// 不再走这条点名路径（见 `crates/zl/tests/adc_stm32_drivers.rs`）。
#[test]
fn adc_resolution_without_chip_facts_is_named() {
    let src = "import \"gigadevice/gd32f103c8t6\" as chip\n\n\
               periph pot: Adc(resolution_bits = 10) on chip.pa0\n\n\
               fn main() {\n  let x = pot.read()\n}\n";
    let dir = fixture("gd32-no-facts", &chip_deps("gigadevice/gd32f103c8t6"), src);
    let (ok, log, c, _) = build(&dir, "zhul/cortex-m3");
    assert!(!ok, "该芯片没有 [adc] 事实，写分辨率必须被点名：\n{log}");
    assert!(log.contains("E8002"), "诊断码应是 E8002：\n{log}");
    assert!(
        log.contains("没有 `[adc]` 段"),
        "诊断要说清是该芯片没有 ADC 事实：\n{log}"
    );
    // 被点名 = 构建失败：不应留下半成品文件（读回来核对，不是只查存在性）
    let half = std::fs::read(&c);
    assert!(
        half.is_err(),
        "被点名时不该留下生成的 C（半成品）：读取返回 {} 字节",
        half.map(|b| b.len()).unwrap_or(0)
    );
}
