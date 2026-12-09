//! **PWM `invert` 的 C 后端端到端**（task-53）：写了 `Pwm(invert = true)` 要**真的生效**，
//! 不写要**产物逐字节不变**。
//!
//! 背景：C 后端以前对 `invert`/`complementary`/`dead_time_ns` 全部发 `E8002` 声明级点名。
//! task-53 在 `zl-rt` 加了 `zl_pwm_init_pin_ex(port, bit, hz, invert)`，并在 4 颗有 PWM 驱动的
//! 芯片包里真实现（STM32F103 c8t6/cbt6 = `CCER.CCxP`、CH32V003 = `CCER.CCxP`、
//! ESP32-C3 = GPIO 矩阵 `INV_SEL`）；本任务把它们接到 cgen：
//!
//! * **不写 `invert`**（或显式 `false`）⇒ 仍用老接口 `zl_pwm_init_pin(port, bit, hz)`，
//!   生成 C/产物与改动前**逐字节相同**（改动前后 `main.c`/`app.elf`/`app.bin` 哈希见任务报告）；
//! * **写 `invert = true` 且芯片包 `[pwm].invert_driver = true`** ⇒ 生成
//!   `zl_pwm_init_pin_ex(port, bit, hz, zl_pwm_inv[i])`（极性进**句柄序**表），并真编链出 ELF；
//! * **驱动没实现** ⇒ `E8002` 点名（"没有 `[pwm]` 段"/"驱动没有实现输出极性"）；
//! * `complementary` / `dead_time_ns` **仍点名**（需两路 + 死区，另立项）。
//!
//! **真板未验证 ✗**：本文件只证明"生成什么调用、能不能编链"，不证明真机上反相波形对。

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
    let dir = workspace_root().join(format!("target/zl-e2e/pwm-invert-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/pwm-invert-{tag}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"PWM invert C 后端 e2e\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n{deps}"
        ),
    )
    .expect("写夹具清单");
    std::fs::write(dir.join("src").join("main.zl"), main_src).expect("写夹具源文件");
    dir
}

/// 跑一次真机构建 + `--emit-c`。返回 `(ok, 日志, 生成的 C 路径, ELF 路径)`。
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

fn board_deps(board: &str) -> String {
    // 包名 `zhul/<板>` 与物理目录 `packages/board/zhul/<板>` 同名同形（命名迁移收口后）。
    format!(
        "\"{board}\" = {{ path = \"{}\" }}\n",
        workspace_root()
            .join("packages/board")
            .join(board)
            .display()
    )
}

fn chip_deps(chip: &str) -> String {
    format!(
        "\"{chip}\" = {{ path = \"{}\" }}\n",
        workspace_root().join("packages/chip").join(chip).display()
    )
}

fn bluepill_src(cfg: &str) -> String {
    format!(
        "import \"zhul/bluepill\" as board\n\n\
         periph lamp: Pwm(hz = 1_000{cfg}) on board.pwm1\n\n\
         fn main() {{\n  lamp.set(50u8)\n}}\n"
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

/// ① **不写 invert**：仍走老接口 `zl_pwm_init_pin`，不生成 `_ex`/`zl_pwm_inv[]`；真编链出 ELF。
///
/// 这是"默认路径逐字节不变"的结构证据（改动前后产物哈希全 SAME 记在任务报告里）。
#[test]
fn pwm_default_program_keeps_old_interface_and_links() {
    let dir = fixture("default", &board_deps("zhul/bluepill"), &bluepill_src(""));
    let (ok, log, c, elf) = build(&dir, "thumbv7m-none-eabi");
    let ctext = assert_built(ok, &log, &c, &elf, "不写 invert 的 PWM 程序");
    assert!(
        ctext.contains("zl_pwm_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_pwm_hz[i]);"),
        "不写 invert 必须仍用老初始化接口：\n{ctext}"
    );
    for want_absent in ["zl_pwm_init_pin_ex", "zl_pwm_inv[]"] {
        assert!(
            !ctext.contains(want_absent),
            "不写 invert 的生成 C 里不该出现 `{want_absent}`（默认路径逐字节不变）：\n{ctext}"
        );
    }
    assert!(
        ctext.contains("zl_pwm_write_pin(zl_pins[h].port, zl_pins[h].bit, zl_pwm_hz[h], percent);"),
        "写钩子不该变：\n{ctext}"
    );
}

/// ② STM32F103（bluepill）`Pwm(invert = true)`：生成 `_ex` + 句柄序极性表，并真编链出 ELF。
#[test]
fn pwm_invert_on_f103_generates_ex_calls_and_links() {
    let dir = fixture(
        "f103",
        &board_deps("zhul/bluepill"),
        &bluepill_src(", invert = true"),
    );
    let (ok, log, c, elf) = build(&dir, "thumbv7m-none-eabi");
    let ctext = assert_built(ok, &log, &c, &elf, "F103 Pwm(invert = true)");
    assert!(
        ctext.contains(
            "zl_pwm_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_pwm_hz[i], zl_pwm_inv[i])"
        ),
        "写了 invert 应生成 init_ex：\n{ctext}"
    );
    assert!(
        ctext.contains("static const u8 zl_pwm_inv[] = {") && ctext.contains("1u, /* lamp */"),
        "极性标志要进句柄序表：\n{ctext}"
    );
}

/// ③ CH32V003（官方评估板）`Pwm(invert = true)`：生成 `_ex` 并真编链出 ELF。
#[test]
fn pwm_invert_on_ch32v003_generates_ex_calls_and_links() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang（CH32V003 的 PWM invert e2e 需要它）");
        return;
    };
    let src = "import \"wch/ch32v003f4p6_evt\" as board\n\n\
               periph lamp: Pwm(hz = 1_000, invert = true) on board.pwm1\n\n\
               fn main() {\n  lamp.set(50u8)\n}\n";
    let dir = fixture("ch32v003", &board_deps("wch/ch32v003f4p6_evt"), src);
    let (ok, log, c, elf) = build_with_cc(&dir, "zhul/rv32ec", Some(&cc));
    let ctext = assert_built(ok, &log, &c, &elf, "CH32V003 Pwm(invert = true)");
    assert!(
        ctext.contains("zl_pwm_init_pin_ex("),
        "CH32V003 写了 invert 应生成 _ex：\n{ctext}"
    );
    assert!(
        ctext.contains("zl_pwm_inv[]") && ctext.contains("1u, /* lamp */"),
        "极性标志表里该句柄应是 1：\n{ctext}"
    );
}

/// ④ ESP32-C3（官方开发板）`Pwm(invert = true)`：生成 `_ex` 并真编链出 ELF。
#[test]
fn pwm_invert_on_esp32c3_generates_ex_calls_and_links() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang（ESP32-C3 的 PWM invert e2e 需要它）");
        return;
    };
    let src = "import \"espressif/esp32c3_devkitm_1\" as board\n\n\
               periph lamp: Pwm(hz = 1_000, invert = true) on board.pwm1\n\n\
               fn main() {\n  lamp.set(50u8)\n}\n";
    let dir = fixture("esp32c3", &board_deps("espressif/esp32c3_devkitm_1"), src);
    let (ok, log, c, elf) = build_with_cc(&dir, "zhul/rv32imc", Some(&cc));
    let ctext = assert_built(ok, &log, &c, &elf, "ESP32-C3 Pwm(invert = true)");
    assert!(
        ctext.contains("zl_pwm_init_pin_ex("),
        "C3 写了 invert 应生成 _ex（GPIO 矩阵 INV_SEL）：\n{ctext}"
    );
}

/// ⑤ **没有 PWM 驱动/`[pwm]` 事实**的芯片（RP2040）写 `invert = true` ⇒ `E8002` 点名，不生成 C。
#[test]
fn pwm_invert_without_driver_is_named() {
    let src = "import \"raspberrypi/rp2040\" as chip\n\n\
               periph lamp: Pwm(hz = 1_000, invert = true) on chip.gpio6\n\n\
               fn main() {\n  lamp.set(50u8)\n}\n";
    let dir = fixture("rp2040-named", &chip_deps("raspberrypi/rp2040"), src);
    let (ok, log, c, _) = build(&dir, "zhul/cortex-m0plus");
    assert!(
        !ok,
        "RP2040 没有 PWM 驱动事实，写 invert 必须被点名：\n{log}"
    );
    assert!(log.contains("E8002"), "诊断码应是 E8002：\n{log}");
    assert!(
        log.contains("没有 `[pwm]` 段"),
        "诊断要说清是驱动事实缺失（不是硬件不支持）：\n{log}"
    );
    let half = std::fs::read(&c);
    assert!(
        half.is_err(),
        "被点名时不该留下生成的 C（半成品）：读取返回 {} 字节",
        half.map(|b| b.len()).unwrap_or(0)
    );
}

/// ⑥ `complementary` / `dead_time_ns` **仍点名**（需两路 + 死区，另立项）——不许因为
/// invert 做完了就让这两条静默通过。
#[test]
fn pwm_complementary_and_dead_time_are_still_named() {
    let dir = fixture(
        "complementary",
        &board_deps("zhul/bluepill"),
        &bluepill_src(", complementary = true, dead_time_ns = 500"),
    );
    let (ok, log, _c, _) = build(&dir, "thumbv7m-none-eabi");
    assert!(!ok, "complementary/dead_time 仍未实现，必须点名：\n{log}");
    assert!(log.contains("E8002"), "诊断码应是 E8002：\n{log}");
    assert!(
        log.contains("complementary"),
        "要点名 complementary：\n{log}"
    );
    assert!(log.contains("dead_time_ns"), "要点名 dead_time_ns：\n{log}");
    assert!(
        log.contains("未实现") || log.contains("另立项"),
        "要说清未实现/另立项：\n{log}"
    );
}
