//! **GD32VF103 的 HSI(IRC8M) 回退**：`zl_chip_clock_init` 从"HXTAL 直连，失败就停机"
//! 改成"先试 HXTAL（超时值不变）→ 失败回退 IRC8M(HSI, 8 MHz) → 两路都失败才点名停机"。
//!
//! 为什么要有这一条：用户手上的 GD32VF103CBT6 真板**没有原理图**，"板上到底有没有
//! 8 MHz 晶振"未验证；旧实现一旦 `HXTALSTB` 不置位就 `zl_panic` 停机 ⇒ **一个灯都不亮**
//! （这是上一轮"烧进去但不闪"的头号嫌疑）。回退路径必须有断言，不能只靠读代码相信。
//!
//! 四条断言（前三条是宿主档**真跑**芯片包的 `registers.c` 真源码）：
//!
//! 1. `hxtal_normal_...`：HXTAL 稳定 ⇒ `SCS = HXTAL`、`zl_chip_clock_source() == HXTAL`、不 panic。
//! 2. `hxtal_timeout_...`：假 RCU 不让 `HXTALSTB` 置位 ⇒ **回退 IRC8M**、`SCS = IRC8M`、
//!    `zl_chip_clock_source() == IRC8M`、不 panic、`HXTALEN` 被清掉。
//! 3. `both_clock_sources_failing_...`：`HXTALSTB` 与 `IRC8MSTB` 都不置位 ⇒ 点名停机，
//!    消息里 **HXTAL 与 IRC8M 都在**，且来源记录保持 UNKNOWN（不静默成功）。
//! 4. `manual_citations_...`：`registers.c` / `drivers.h` / `SOURCE` / `chip.toml` 里落盘的
//!    页码出处必须在（UM Rev1.5 §5.2.3 p.65-66、§5.3.1 p.68/70、§5.3.2 p.73），
//!    且 PDF SHA-256 与入库记录一致 —— 防止"代码改了、出处丢了"。
//!
//! 另有两条加强项：
//! * `fallback_frequency_mismatch_...`：回退后核心时钟固定 8 MHz，板级 `sysclk_hz` 不是 8 MHz
//!   时**点名停机**（节拍会算错；宁可停，不静默跑错）。
//! * `riscv_object_...`：同一份 `registers.c` 用 `clang --target=riscv32-unknown-none-elf
//!   -march=rv32imac` 编得过，且 `zl_chip_clock_init` / `zl_chip_clock_source` /
//!   `zl_gd32_clock_source` 三个符号都在（不是被优化成空壳）。
//!
//! 夹具：`crates/zl/tests/fixtures/gd32vf103_clock_fake.c` —— 把 `ZL_RCU` 重定向到假内存，
//! 逐位断言 `CTL`/`CFG0`。**不是**复制品：`registers.c` 是 `#include` 进来的真源码。
//!
//! **未验证** ✗：真板上的晶振/IRC8M 是否真的按这个序列切换 —— 宿主夹具证明的是"寄存器序列
//! 与状态记录正确"，硅上结论要看 `zl probe flash/verify/reset` 之后的灯（本文件不写
//! "应该是 XXX"）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn chip_dir() -> PathBuf {
    workspace_root().join("packages/chip/gigadevice/gd32vf103cbt6")
}

fn sh(cmd: &mut Command) -> (bool, String) {
    let out = cmd.output().expect("运行命令");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 宿主 C 编译器（三个候选都试一遍；都没有就跳过并打印原因 —— 不假装通过）。
fn host_cc() -> Option<String> {
    for cand in ["cc", "clang", "/usr/bin/cc"] {
        if Command::new(cand)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(cand.to_string());
        }
    }
    None
}

/// 找一个**带 riscv32 后端**的 clang；找不到返回 `None`（跳过而不是假装通过）。
fn riscv_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang",
        "clang",
        "cc",
        "/usr/bin/clang",
    ] {
        let ok = Command::new(cand)
            .args([
                "-target",
                "riscv32-unknown-none-elf",
                "-march=rv32imac",
                "-mabi=ilp32",
            ])
            .arg("--version")
            .output()
            .map(|o| {
                o.status.success()
                    && !String::from_utf8_lossy(&o.stderr).contains("No available targets")
            })
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

fn llvm_tool(name: &str) -> Option<String> {
    let mut cands: Vec<String> = Vec::new();
    if let Some(cc) = riscv_clang() {
        if let Some(p) = Path::new(&cc).parent().map(|d| d.join(name)) {
            cands.push(p.display().to_string());
        }
    }
    cands.push(name.to_string());
    cands.push(format!("/opt/homebrew/opt/llvm/bin/{name}"));
    cands.into_iter().find(|cand| {
        Command::new(cand)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

/// 编并用给定的 `sysclk/hse` 跑夹具；返回 (退出码, 输出)。
fn run_fixture(tag: &str, hz: u32) -> Option<(i32, String)> {
    let cc = host_cc()?;
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/gd32vf103-clock-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/gd32vf103_clock_fake.c");
    let exe = dir.join("clock_fake");
    let (ok, log) = sh(Command::new(&cc).args([
        "-std=gnu11",
        "-Wall",
        "-Wextra",
        "-O1",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        "-D",
        &format!("ZL_CLOCK_SYSCLK_HZ={hz}u"),
        "-D",
        &format!("ZL_CLOCK_HSE_HZ={hz}u"),
        fixture.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]));
    assert!(ok, "时钟夹具应能编过（真 registers.c + 假 RCU）：\n{log}");
    let (ok, out) = sh(&mut Command::new(&exe));
    Some((if ok { 0 } else { 1 }, out))
}

fn summary_pass(out: &str) -> u32 {
    let summary = out
        .lines()
        .find(|l| l.starts_with("SUMMARY "))
        .unwrap_or_else(|| panic!("夹具没有打印 SUMMARY：{out}"));
    summary
        .split_whitespace()
        .find_map(|f| f.strip_prefix("pass="))
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| panic!("SUMMARY 里没有 pass=：{summary}"))
}

/// ══ ①+②+③ HXTAL 正常 / HXTAL 超时回退 / 两路都失败 ═════════════════════════
#[test]
fn hxtal_normal_and_irc8m_fallback_and_double_failure_run_on_a_fake_rcu() {
    let Some((code, out)) = run_fixture("8mhz", 8_000_000) else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    println!("{out}");
    assert_eq!(code, 0, "夹具的断言有失败：\n{out}");
    // 期望 14 条：HXTAL 5 + 回退 6 + 两路都失败 3。
    assert_eq!(summary_pass(&out), 14, "通过数不符（期望 14）：\n{out}");
    for want in [
        "PASS hxtal_normal/scs_is_hxtal",
        "PASS hxtal_normal/state_is_hxtal",
        "PASS fallback/state_is_irc8m",
        "PASS fallback/scs_is_irc8m",
        "PASS fallback/hxtalen_cleared",
        "PASS both_fail/named_panic",
        "PASS both_fail/state_stays_unknown",
    ] {
        assert!(out.contains(want), "缺少断言 `{want}`：\n{out}");
    }
    // 两路都失败那一条的 panic 文案要**同时**点名 HXTAL 与 IRC8M（不是笼统停机）。
    let panic_line = out
        .lines()
        .find(|l| l.trim_start().starts_with("panic:"))
        .unwrap_or_else(|| panic!("没有捕获到 panic 文案：\n{out}"));
    assert!(
        panic_line.contains("HXTAL") && panic_line.contains("IRC8M"),
        "两路都失败的停机文案没有同时点名两路：{panic_line}"
    );
}

/// ══ 回退后频率不符（12 MHz）：点名停机，不跑错节拍 ═════════════════════════
#[test]
fn fallback_to_fixed_8mhz_stops_when_board_declares_another_sysclk() {
    let Some((code, out)) = run_fixture("12mhz", 12_000_000) else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    println!("{out}");
    assert_eq!(code, 0, "夹具的断言有失败：\n{out}");
    assert_eq!(summary_pass(&out), 10, "通过数不符（期望 10）：\n{out}");
    assert!(
        out.contains("PASS mismatch/named_panic"),
        "缺少「回退后频率不符 ⇒ 点名停机」的断言：\n{out}"
    );
    let panic_line = out
        .lines()
        .find(|l| l.contains("8 MHz") && l.contains("sysclk"))
        .unwrap_or_else(|| panic!("没有找到频率不符的 panic 文案：\n{out}"));
    assert!(
        panic_line.contains("IRC8M"),
        "停机文案没有点名回退源 IRC8M：{panic_line}"
    );
}

/// ══ ④ 落盘出处：页码与 SHA-256 必须还在 ═══════════════════════════════════════
#[test]
fn manual_citations_are_recorded_in_the_chip_package() {
    let root = workspace_root();
    let regs = std::fs::read_to_string(chip_dir().join("registers.c")).expect("读 registers.c");
    let drivers = std::fs::read_to_string(chip_dir().join("drivers.h")).expect("读 drivers.h");
    let source = std::fs::read_to_string(chip_dir().join("SOURCE")).expect("读 SOURCE");
    let toml = std::fs::read_to_string(chip_dir().join("chip.toml")).expect("读 chip.toml");
    let um = std::fs::read_to_string(
        root.join("packages/probe/zhul/gd32vf103-usart/vendor/gd32vf103-um-rev1.5.md"),
    )
    .expect("读 UM 摘录");

    // UM 摘录入库时记的 PDF SHA-256（本轮重新下载同一份 PDF 核对过）。
    assert!(
        um.contains("7605cbe335812d8310bd146da220ce2d57ca67fe4db5d6e3ed3590e3ca98f4f5"),
        "UM 摘录里的 PDF SHA-256 不见了（出处链断了）"
    );

    for (what, text, needles) in [
        (
            "registers.c",
            &regs,
            vec![
                "UM Rev1.5",
                "§5.2.3 p.65",
                "p.66",
                "§5.3.1 p.68",
                "p.70",
                "§5.3.2 p.73",
                "IRC8MEN",
                "IRC8MSTB",
                "SCS",
                "SCSS",
            ],
        ),
        (
            "drivers.h",
            &drivers,
            vec![
                "GD32VF103 User Manual Rev1.5",
                "p.65",
                "p.66",
                "p.68",
                "p.70",
                "p.73",
                "zl_chip_clock_source",
                "ZL_CHIP_CLOCK_IRC8M",
            ],
        ),
        (
            "SOURCE",
            &source,
            vec!["失败回退 IRC8M", "p.65", "p.66", "p.68", "p.70", "p.73"],
        ),
        ("chip.toml", &toml, vec!["失败回退 IRC8M", "p.65", "p.73"]),
    ] {
        for needle in needles {
            assert!(
                text.contains(needle),
                "{what} 里缺少出处 `{needle}`（不许把页码/位号弄丢）"
            );
        }
    }
}

/// ══ 加强：同一份 registers.c 为 rv32imac 编得过，且回退相关符号都在 ════════
#[test]
fn riscv_object_has_clock_source_symbols() {
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/gd32vf103-clock-rv32");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let obj = dir.join("registers.o");
    let (ok, log) = sh(Command::new(&clang).args([
        "--target=riscv32-unknown-none-elf",
        "-march=rv32imac",
        "-mabi=ilp32",
        "-mcmodel=medlow",
        "-ffreestanding",
        "-nostdlib",
        "-Os",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        "-D",
        "ZL_CLOCK_SYSCLK_HZ=8000000u",
        "-D",
        "ZL_CLOCK_HSE_HZ=8000000u",
        "-c",
        chip_dir().join("registers.c").to_str().unwrap(),
        "-o",
        obj.to_str().unwrap(),
    ]));
    assert!(ok, "registers.c 应能为 rv32imac 编过：\n{log}");

    let Some(nm) = llvm_tool("llvm-nm") else {
        eprintln!("跳过符号检查：本机没有 llvm-nm");
        return;
    };
    let (ok, syms) = sh(Command::new(nm).arg(&obj));
    assert!(ok, "llvm-nm 读不了产物：\n{syms}");
    for want in [
        "zl_chip_clock_init",
        "zl_chip_clock_source",
        "zl_gd32_clock_source",
    ] {
        assert!(
            syms.contains(want),
            "产物符号表里没有 `{want}`（回退状态被优化掉了？）：\n{syms}"
        );
    }
}
