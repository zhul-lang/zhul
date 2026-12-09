//! **GD32VF103 逐字节回显（`docs/22` H9）的离线验收**。
//!
//! H9 的验收原文是「用 `tools/uart-selftest.py --echo` 在真板上跑 100 轮 × 64 B 的逐字节
//! ＋ CRC 校验」——**真板那半没有**（本机没有第二块 GD32VF103，`/dev/cu.usbserial-1110`
//! 上接的是 UNO）⇒ **未验证 ✗**。这里把能做的那半做到位：
//!
//! 1. **运行时语义**（本文件的重头）：把**真** `zl_rt_bare.c` 用 `-DZL_HAS_UART_RX_RING=1`
//!    编进宿主夹具（`tests/fixtures/uart_rx_ring_host.c`），用假 `zl_uart_hooks` 模拟
//!    USART 硬件，逐条断言：「中断 → 128 B 环 → `read()`」的**顺序**、一次中断的上界、
//!    环满丢新字节并计数、环空回落轮询、以及**每拍的行缓冲不再抢走字节**（H9 的要害）。
//! 2. **端到端产物**：`examples/uart-echo/gd32` 真的出 GD32VF103 的 ELF，
//!    **未定义符号 0 个**，镜像里有 `zl_uart_rx_isr` / `zl_uart_rx_init_pin`
//!    （= `-DZL_HAS_UART_RX_RING` 与芯片包的 RX 钩子都真的接上了），
//!    生成的 C 调的是 `zl_uart_rx_init_pin`（RX 中断版）。
//! 3. **零行为变化（反向断言）**：不逐字节读串口的程序（`examples/gd32vf103-hello`）
//!    生成的 C 仍然调 `zl_uart_init_pin`、**不**调 RX 版 ⇒ 不用 `read()` 的固件一个字节
//!    都不变（本机另用逐字节 `cmp` 对过 `app.bin`，见 `PROGRESS.md` §26）。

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

fn runtime_dir() -> PathBuf {
    workspace_root().join("crates/zl-rt/runtime")
}

fn fixtures_dir() -> PathBuf {
    workspace_root().join("crates/zl/tests/fixtures")
}

fn example_dir() -> PathBuf {
    workspace_root().join("examples/uart-echo/gd32")
}

fn out_root() -> PathBuf {
    workspace_root().join("target/zl-e2e/gd32-uart-echo")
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

fn host_cc() -> Option<String> {
    for cand in ["cc", "clang", "/usr/bin/cc"] {
        if Command::new(cand)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            return Some(cand.to_string());
        }
    }
    None
}

fn riscv_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang".to_string(),
        "clang".to_string(),
    ] {
        let ok = Command::new(&cand)
            .args([
                "--target=riscv32-unknown-none-elf",
                "-march=rv32imac",
                "-x",
                "c",
                "-c",
                "-",
                "-o",
                "/dev/null",
            ])
            .stdin(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .and_then(|mut c| {
                use std::io::Write;
                if let Some(si) = c.stdin.as_mut() {
                    let _ = si.write_all(b"int x;");
                }
                c.wait()
            })
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Some(cand);
        }
    }
    None
}

fn llvm_tool(name: &str) -> Option<String> {
    if let Some(cc) = riscv_clang() {
        if let Some(p) = Path::new(&cc).parent().map(|d| d.join(name)) {
            if std::fs::metadata(&p).is_ok() {
                return Some(p.to_string_lossy().to_string());
            }
        }
    }
    Command::new(name)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
        .then(|| name.to_string())
}

fn field(out: &str, key: &str) -> String {
    out.lines()
        .find(|l| l.starts_with(key))
        .map(|l| l[key.len() + 1..].to_string())
        .unwrap_or_default()
}

/// **运行时语义**：真 `zl_rt_bare.c`（`-DZL_HAS_UART_RX_RING=1`）＋ 假 USART 硬件。
#[test]
fn rx_ring_semantics_hold_on_the_host() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器");
        return;
    };
    let dir = out_root().join("runtime");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建产物目录");
    let exe = dir.join("run");
    let (ok, log) = sh(Command::new(&cc).args([
        "-std=gnu11",
        "-O1",
        "-Wall",
        "-I",
        runtime_dir().to_str().unwrap(),
        "-I",
        fixtures_dir().to_str().unwrap(),
        "-DZL_HAS_UART_RX_RING=1",
        "-DZL_HAS_UART_DROPPED=1",
        fixtures_dir().join("uart_rx_ring_host.c").to_str().unwrap(),
        runtime_dir().join("zl_rt_bare.c").to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]));
    assert!(ok, "RX 环宿主夹具应当能编过：\n{log}");

    let (ok, out) = sh(&mut Command::new(&exe));
    println!("{out}");
    assert!(ok, "RX 环宿主夹具的断言有失败：\n{out}");
    assert!(field(&out, "SUMMARY").contains("fail=0"), "{out}");
    let pass: u32 = out
        .lines()
        .find(|l| l.starts_with("SUMMARY "))
        .and_then(|l| l.split("pass=").nth(1))
        .and_then(|s| s.split(' ').next())
        .and_then(|s| s.parse().ok())
        .expect("SUMMARY 行里有 pass=N");
    assert_eq!(pass, 8, "夹具应有 8 条断言全过：\n{out}");
    for want in [
        "PASS isr/5 个字节经环后按顺序读出",
        "PASS tick/每拍的行缓冲不再抢走 read() 的字节",
        "PASS isr/一次中断最多搬 64 B",
        "PASS ring/环满计数增量 = 送进来的 - 可用容量",
        "PASS ring/环里的字节仍是**最早**的那批（不覆盖、按序）",
        "PASS fallback/环空时回落直接读硬件（不丢字节）",
    ] {
        assert!(
            out.lines().any(|l| l.starts_with(want)),
            "缺条断言 `{want}`（夹具被改弱了）：\n{out}"
        );
    }
}

/// **端到端**：示例真的出 GD32VF103 的 ELF，RX 中断/环真的进了镜像与生成 C。
#[test]
fn echo_example_builds_with_rx_interrupt() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let dir = out_root().join("example");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建产物目录");
    let c_path = dir.join("main.c");
    let (ok, log) = sh(Command::new(zl()).current_dir(workspace_root()).args([
        "build",
        "--rebuild",
        "--release",
        "--target",
        "zhul/rv32imac",
        "--cc",
        &cc,
        "--emit-c",
        c_path.to_str().unwrap(),
        example_dir().join("main.zl").to_str().unwrap(),
    ]));
    assert!(ok, "逐字节回显示例应当能构建：\n{log}");

    // 生成 C：调 **RX 中断版** 初始化（而不是轮询版）
    let text = std::fs::read_to_string(&c_path).expect("读 main.c");
    assert!(
        text.contains("zl_uart_rx_init_pin(zl_pins[i].port"),
        "程序用 read() 时必须走 RX 中断初始化：\n{text}"
    );

    // 产物：零未定义符号 + 环与 RX 钩子的符号都在
    let elf = workspace_root().join("target/zl-build/rv32imac-release-gd32-main/app.elf");
    let elf_bytes = std::fs::read(&elf).unwrap_or_else(|e| panic!("应产出 {}：{e}", elf.display()));
    assert_eq!(&elf_bytes[..4], b"\x7fELF", "产物不是 ELF");
    let Some(nm) = llvm_tool("llvm-nm") else {
        eprintln!("跳过：没有 llvm-nm");
        return;
    };
    let (ok, undef) = sh(Command::new(&nm).arg("-u").arg(&elf));
    assert!(ok, "{undef}");
    assert!(undef.trim().is_empty(), "不该有未定义符号：\n{undef}");
    let (_, syms) = sh(Command::new(&nm).arg(&elf));
    for want in ["zl_uart_rx_isr", "zl_uart_rx_init_pin", "zl_uart_read"] {
        assert!(
            syms.lines().any(|l| l.contains(want)),
            "镜像里缺 `{want}`（RX 环/中断没真的接上）：\n{syms}"
        );
    }
}

/// **零行为变化（反向断言）**：不用 `read()` 的程序仍走轮询初始化，命令行/产物不该出现
/// RX 中断那套东西。
#[test]
fn programs_without_byte_read_keep_the_polling_path() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let dir = out_root().join("hello");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建产物目录");
    let c_path = dir.join("main.c");
    let (ok, log) = sh(Command::new(zl()).current_dir(workspace_root()).args([
        "build",
        "--rebuild",
        "--release",
        "--target",
        "zhul/rv32imac",
        "--cc",
        &cc,
        "--emit-c",
        c_path.to_str().unwrap(),
        workspace_root()
            .join("examples/gd32vf103-hello/main.zl")
            .to_str()
            .unwrap(),
    ]));
    assert!(ok, "gd32vf103-hello 应当能构建：\n{log}");
    let text = std::fs::read_to_string(&c_path).expect("读 main.c");
    assert!(
        text.contains("zl_uart_init_pin(zl_pins[i].port"),
        "不读串口的程序必须保持轮询初始化：\n{text}"
    );
    assert!(
        !text.contains("zl_uart_rx_init_pin(zl_pins"),
        "不读串口的程序不该开 RX 中断：\n{text}"
    );
    assert!(
        !text.contains("`read()` 走轮询"),
        "不读串口的程序连注释都不该多（产物逐字节不变）：\n{text}"
    );
}

/// `--partitions` 只有产出分区表的构建才有意义：C 目标单独给它（不带 `--boot-chain`）必须
/// **E8003 点名**，不许静默忽略（用户以为改了分区表、产物里却没有）。
#[test]
fn partitions_without_boot_chain_is_named_on_c_targets() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let (ok, log) = sh(Command::new(zl()).current_dir(workspace_root()).args([
        "build",
        "--rebuild",
        "--release",
        "--target",
        "zhul/rv32imac",
        "--cc",
        &cc,
        "--partitions",
        "target/zl-e2e/nope.csv",
        workspace_root()
            .join("examples/gd32vf103-hello/main.zl")
            .to_str()
            .unwrap(),
    ]));
    assert!(!ok, "C 目标单独给 --partitions 应当被拒绝：\n{log}");
    assert!(
        log.contains("E8003") && log.contains("--partitions") && log.contains("--boot-chain"),
        "诊断要点名两者关系：\n{log}"
    );
}
