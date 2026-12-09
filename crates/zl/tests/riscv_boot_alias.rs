//! **RISC-V 冷启动的起始 PC**：`Go` 与「按复位」不是同一个入口。
//!
//! 真板现象（GD32VF103CBT6，2026-10-20 用户实测两次）：烧写 + 校验全过
//! （`written=4156` / `mismatches=0`），`zl probe reset`（= 引导器 `Go 0x08000000`）
//! 之后串口 `TICK:4,V:4 … TICK:15,V:15` 逐秒递增；**按板载 RESET（BOOT0=0，从 Flash
//! 冷启动）后一个字节都没有**。⇒ 不是驱动/时钟/调度器的问题，是**入口 PC 不同**。
//!
//! 事实（逐条可复核）：
//!   - GD32VF103 是 Nuclei Bumblebee 核，**直接冷启动时复位 PC = `0x00000000`**；
//!     `0x0000 0000 - 0x002F FFFF` 整段是 Main Flash / Boot loader 的**别名区**
//!     （GD32VF103 User Manual Rev1.5 §1.2 Table 1-2 印刷 p.28：该栏原文
//!     `Aliased to Main Flash or Boot loader`；BOOT0=0 ⇒ 别名到 Main Flash，
//!     §1.4 Table 1-3 p.29）。由引导器 `Go 0x08000000` 进来时 PC 才是 `0x08000000`。
//!   - 独立佐证：libopencm3 的 gd32v 移植 `lib/gd32v/vector.c`
//!     （`reset_handler` 用 `lui a0, %hi(start); jr %lo(start)(a0)`，注释
//!     "Position independent jump to start()"）与 `rust-embedded/riscv-rt` issue #44
//!     （"with GD32VF103 … default value of PC after reset is 0x0000_0000 …
//!     SP will get initialized with wrong value"）。
//!
//! 后果（修前的机器码，`llvm-objdump -d app.elf` 实测）：
//! `08000000: auipc sp, 0x18008` + `mv sp, sp` —— `auipc` 是 PC 相对的，
//! 在 `0x0` 上算出 `0x18008000`（RAM 之外 384 MB），`zl_start_c` 的第一条
//! `sw ra, 0xc(sp)` 就非法访存 ⇒ trap ⇒ `mtvec` 还是复位值 0 ⇒ 回到 `0x0` 死循环
//! ⇒ **串口一个字节都没有**。在 `0x08000000` 上同一条指令算出 `0x20008000`（对）
//! ⇒ `Go` 那条路一切正常。**同一份镜像，两种起始 PC，一个能跑一个静默。**
//!
//! 修法：芯片包声明 `ZL_CHIP_BOOT_ALIAS`，启动文件的第一条指令做一次**绝对**跳转
//! （`lui` + `addi` + `jr`，结果与 PC 无关）落到链接地址上的 `.Lzl_rebased`，
//! 之后所有 `auipc`/`la`/`call` 才与链接时算的一致；`Go` 进来时这条跳转是恒等的。
//!
//! 本文件钉两件事（都不需要硬件）：
//!   1. `gd32vf103_reset_handler_rebases_cold_boot_to_flash`：**真产物**（`zl build`
//!      出的 `app.bin`）的前几条指令必须是「绝对跳转 → 再 `auipc sp`」，且
//!      ①跳转目标 = Flash 起始 + 12；②重定基之前**没有** `auipc`；
//!      ③重定基之后 `auipc sp` + `addi sp` 合起来正好是 `_estack = 0x20008000`，
//!      而在 `0x0` 上执行同一对指令会落到 RAM 之外。
//!   2. `boot_alias_rebase_is_opt_in_so_other_riscv_chips_are_untouched`：同一个启动
//!      文件**不声明**这个宏时，第一条指令仍是老的 `auipc sp`（CH32V003 / ESP32-C3
//!      的产物因此**一个字节都没有变**）；声明时才换成绝对跳转。
//!
//! **未验证** ✗：真板「按 RESET 之后串口出 TICK」—— 本机没有串口设备
//! （`ls /dev/cu.*` 只有蓝牙/调试控制台），那一步要用户按一次板载 RESET。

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

fn example_dir() -> PathBuf {
    workspace_root().join("examples/gd32vf103-hello")
}

fn runtime_dir() -> PathBuf {
    workspace_root().join("crates/zl-rt/runtime")
}

fn chip_dir() -> PathBuf {
    workspace_root().join("packages/chip/gigadevice/gd32vf103cbt6")
}

/// 找一个**带 riscv32 后端**的 clang；找不到返回 None（跳过并打印原因，不假装通过）。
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

/// RISC-V 的**绝对**跳转（`lui`+`addi`+`jr`）要能在这块板上从 `0x0` 落到 Flash 里。
const GD32_FLASH_ORIGIN: u32 = 0x0800_0000;
/// `_estack = ORIGIN(RAM) + LENGTH(RAM)`，写死一遍是为了让断言不依赖被测对象自己
/// （芯片包 `chip.toml`：`ram_origin = 0x20000000`、`ram_len = 32768`）。
const GD32_ESTACK: u32 = 0x2000_8000;

fn u32_le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn opcode(w: u32) -> u32 {
    w & 0x7f
}

fn rd(w: u32) -> u32 {
    (w >> 7) & 0x1f
}

fn rs1(w: u32) -> u32 {
    (w >> 15) & 0x1f
}

/// I 型立即数（`addi`/`jalr`）：低 12 位符号扩展。
fn imm_i(w: u32) -> i32 {
    (w as i32) >> 20
}

/// U 型立即数（`lui`/`auipc`）：高 20 位，低 12 位为 0。
fn imm_u(w: u32) -> u32 {
    w & 0xffff_f000
}

/// 汇编文本里 `Reset_Handler:` 之后的**第一条真指令**的助记符。
///
/// 跳过汇编伪指令（`.` 开头的 `.option`/`.section`/标签…）、空行与注释行。
/// 只要助记符就够判断"入口第一条是什么"，不依赖 llvm-objdump。
fn first_instruction(asm: &str) -> Option<String> {
    let mut inside = false;
    for raw in asm.lines() {
        let line = raw.trim();
        if !inside {
            // clang 的标签行后面会带注释：`Reset_Handler:   # @Reset_Handler`
            if line.split_whitespace().next() == Some("Reset_Handler:") {
                inside = true;
            }
            continue;
        }
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        if line.starts_with('.') || line.ends_with(':') {
            continue; // 伪指令 / 标签
        }
        return line.split_whitespace().next().map(str::to_string);
    }
    None
}

/// 汇编一个启动文件（`-S`），返回整份汇编文本。
fn assemble_startup(cc: &str, defines: &[&str], out: &Path) -> String {
    let src = runtime_dir().join("startup_riscv.c");
    let mut cmd = Command::new(cc);
    cmd.args([
        "--target=riscv32-unknown-none-elf",
        "-march=rv32imac",
        "-mabi=ilp32",
        "-std=gnu11",
        "-ffreestanding",
        "-O2",
    ]);
    for d in defines {
        cmd.arg(format!("-D{d}"));
    }
    cmd.arg("-S").arg(&src).arg("-o").arg(out);
    let o = cmd.output().expect("运行 clang -S");
    assert!(
        o.status.success(),
        "startup_riscv.c 用 {defines:?} 汇编失败：\n{}",
        String::from_utf8_lossy(&o.stderr)
    );
    std::fs::read_to_string(out).expect("读汇编输出")
}

/// ══ 1. GD32VF103 的真产物：复位入口先把 PC 重定基到 Flash，再设 sp ══════════
#[test]
fn gd32vf103_reset_handler_rebases_cold_boot_to_flash() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang（真机档产物无法验证）");
        return;
    };
    // `zl build` 会写示例目录下的 `target/zl-build/`：串行（同 hal_gd32vf103.rs 的做法）
    static BUILD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let dir = workspace_root().join("target/zl-e2e/gd32vf103-boot-alias");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let elf = dir.join("app.elf");
    let out = Command::new(zl())
        .current_dir(example_dir())
        .args([
            "build",
            "--release",
            "--rebuild",
            "--target",
            "zhul/rv32imac",
            "--cc",
            &cc,
            "-o",
            elf.to_str().expect("utf-8 路径"),
            "main.zl",
        ])
        .output()
        .expect("运行 zl build");
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success(),
        "examples/gd32vf103-hello 应能出真机档产物：\n{log}"
    );

    let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
    assert!(
        bin.len() > 64,
        "app.bin 只有 {} 字节，读不出入口序列",
        bin.len()
    );

    // ── ① 前三条必须是**与 PC 无关**的绝对跳转：lui t0 / addi t0,t0,off / jr t0 ──
    let w0 = u32_le(&bin, 0);
    let w1 = u32_le(&bin, 4);
    let w2 = u32_le(&bin, 8);
    assert_eq!(
        opcode(w0),
        0x37,
        "复位后的第一条指令必须是 `lui`（绝对立即数，与 PC 无关）；\
         修前是 `auipc sp`（PC 相对）⇒ 从 0x0 冷启动会算出 0x18008000。\
         实际首字 = 0x{w0:08x}"
    );
    assert_eq!(rd(w0), 5, "`lui` 应写 t0（x5）：首字 = 0x{w0:08x}");
    assert_eq!(
        opcode(w1),
        0x13,
        "第二条应是 `addi t0, t0, %lo(目标)`：0x{w1:08x}"
    );
    assert_eq!(rd(w1), 5, "`addi` 的目标应是 t0：0x{w1:08x}");
    assert_eq!(rs1(w1), 5, "`addi` 的源应是 t0：0x{w1:08x}");
    // 第三条 `jr t0` 可能是 2 字节的 RVC（`c.jr t0` = 0x8282），也可能是 4 字节 `jalr`
    // —— 按**编码**判长度，再决定"重定基落点"是 +10 还是 +12（不写死编译器的选择）。
    let hw2 = u16::from_le_bytes([bin[8], bin[9]]);
    let cjr_t0 = (hw2 & 0xe003) == 0x8002 && ((hw2 >> 7) & 0x1f) == 5;
    let jr_len = if cjr_t0 {
        2
    } else {
        assert_eq!(opcode(w2), 0x67, "第三条应是 `jr t0`：0x{w2:08x}");
        assert_eq!(rd(w2), 0, "`jr` 不写回（rd = x0）：0x{w2:08x}");
        assert_eq!(rs1(w2), 5, "`jr` 的寄存器应是 t0：0x{w2:08x}");
        assert_eq!(
            imm_i(w2),
            0,
            "`jr` 的偏移必须是 0（地址全在 t0 里）：0x{w2:08x}"
        );
        4
    };

    // ── ② 绝对跳转的目标 = Flash 起始 + 前三条指令的长度（重定基落点） ──
    let target = imm_u(w0).wrapping_add(imm_i(w1) as u32);
    assert_eq!(
        target,
        GD32_FLASH_ORIGIN + 8 + jr_len,
        "绝对跳转应落到 Flash 起始 + {}（本镜像的 `.Lzl_rebased`）；实际 0x{target:08x}",
        8 + jr_len
    );

    // ── ③ 重定基**之前**不许出现任何 auipc（PC 相对） ──
    for (i, w) in [w0, w1, w2].iter().enumerate() {
        assert_ne!(
            opcode(*w),
            0x17,
            "重定基之前的第 {i} 条是 `auipc`（PC 相对）—— 从 0x0 冷启动会整体偏 0x08000000"
        );
    }

    // ── ④ 落到链接地址之后：`auipc sp` + `addi sp, sp` 合起来必须正好是 _estack ──
    let off = (target - GD32_FLASH_ORIGIN) as usize;
    let w3 = u32_le(&bin, off);
    let w4 = u32_le(&bin, off + 4);
    assert_eq!(
        opcode(w3),
        0x17,
        "重定基之后的第一条应是 `auipc sp, %pcrel_hi(_estack)`：0x{w3:08x}"
    );
    assert_eq!(rd(w3), 2, "`auipc` 的目标应是 sp（x2）：0x{w3:08x}");
    assert_eq!(
        opcode(w4),
        0x13,
        "下一条应是 `addi sp, sp, %pcrel_lo`：0x{w4:08x}"
    );
    assert_eq!(rd(w4), 2, "`addi` 的目标应是 sp：0x{w4:08x}");
    assert_eq!(rs1(w4), 2, "`addi` 的源应是 sp：0x{w4:08x}");

    // 这两条指令在**它们的链接地址**上执行（重定基之后 PC 就在这里）
    let pc = target;
    let sp = pc.wrapping_add(imm_u(w3)).wrapping_add(imm_i(w4) as u32);
    assert_eq!(
        sp, GD32_ESTACK,
        "重定基之后 sp 必须等于 _estack = 0x{GD32_ESTACK:08X}（RAM 末尾）；实际 0x{sp:08x}"
    );

    // 同一对指令若在 `0x0` 上执行（= 修前的老路径），sp 落在 RAM 之外 —— 记下那个值，
    // 它就是"冷启动静默"的机器级原因：`zl_start_c` 的第一条 `sw ra, 0xc(sp)` 非法访存。
    // 推导：sp(PC=0) = 0 + lui_imm + addi_imm = sp(PC=target) - target = _estack - target。
    let bad = 0u32.wrapping_add(imm_u(w3)).wrapping_add(imm_i(w4) as u32);
    assert!(
        !(0x2000_0000..=0x2000_7fff).contains(&bad),
        "在 0x0 上执行这对外加指令应落在 RAM（0x20000000-0x20007FFF）之外；实际 0x{bad:08x}"
    );
    assert_eq!(
        bad,
        GD32_ESTACK.wrapping_sub(target),
        "老路径（PC=0）算出的 sp 应恰好比 _estack 少一个 Flash 基址；实际 0x{bad:08x}"
    );
}

/// ══ 2. 这条能力是**按芯片声明**的：别的 RISC-V 芯片一个字节都不变 ══════════
#[test]
fn boot_alias_rebase_is_opt_in_so_other_riscv_chips_are_untouched() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let dir = workspace_root().join("target/zl-e2e/boot-alias-opt-in");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");

    // ① **不声明** `ZL_CHIP_BOOT_ALIAS`（= CH32V003 / ESP32-C3 的情形）：
    //    第一条仍是老的 `auipc sp` —— 这两个包的启动目标文件逐字节未变。
    let plain = assemble_startup(&cc, &[], &dir.join("plain.s"));
    let plain_first = first_instruction(&plain);
    assert_eq!(
        plain_first.as_deref(),
        Some("auipc"),
        "不声明 `ZL_CHIP_BOOT_ALIAS` 时第一条指令必须还是 `auipc sp`（老行为、逐字节不变）：{plain_first:?}"
    );
    assert!(
        !plain.contains(".Lzl_rebased"),
        "不声明 `ZL_CHIP_BOOT_ALIAS` 时不该出现重定基标签 —— 否则其它 RISC-V 芯片的产物会变"
    );

    // ② **声明**之后：lui/addi/jr 在前，`auipc sp` 在重定基标签之后。
    let aliased = assemble_startup(&cc, &["ZL_CHIP_BOOT_ALIAS"], &dir.join("aliased.s"));
    let first = first_instruction(&aliased);
    assert_eq!(
        first.as_deref(),
        Some("lui"),
        "声明 `ZL_CHIP_BOOT_ALIAS` 后第一条必须是 `lui`（绝对立即数）：{first:?}"
    );
    let rebased_at = aliased
        .find(".Lzl_rebased:")
        .expect("声明后应有 `.Lzl_rebased` 标签");
    let first_auipc = aliased
        .find("auipc")
        .expect("重定基之后应当还有 `auipc sp, %pcrel_hi(_estack)`");
    assert!(
        rebased_at < first_auipc,
        "`auipc`（PC 相对）必须排在重定基标签**之后**，否则从 0x0 进来仍会算错"
    );
    // 重定基之前的三条：lui / addi / jr，且都不依赖 PC
    let pre: Vec<&str> = aliased[..rebased_at]
        .lines()
        .map(str::trim)
        .filter(|l| {
            // 跳过：伪指令（`.` 开头）、标签（第一个词以 `:` 结尾，clang 的标签行后面
            // 还可能带 `# @Reset_Handler` 注释）、注释/空行。
            let first = l.split_whitespace().next().unwrap_or("");
            !l.is_empty()
                && !l.starts_with('.')
                && !l.starts_with('#')
                && !first.ends_with(':')
                && !first.starts_with('#')
        })
        .collect();
    assert_eq!(
        pre.len(),
        3,
        "重定基之前应恰好三条指令（lui/addi/jr）：{pre:?}"
    );
    assert!(pre[0].starts_with("lui"), "第一条应是 lui：{pre:?}");
    assert!(pre[1].starts_with("addi"), "第二条应是 addi：{pre:?}");
    assert!(pre[2].starts_with("jr"), "第三条应是 jr：{pre:?}");

    // ③ 芯片包一侧：只有 gd32vf103cbt6 声明它（其余 RISC-V 芯片包的 `drivers.h`
    //    里没有这一行 ⇒ 上面 ① 那条路径就是它们的产物）。
    let gd32 = std::fs::read_to_string(chip_dir().join("drivers.h")).expect("读 gd32 drivers.h");
    assert!(
        gd32.contains("#define ZL_CHIP_BOOT_ALIAS 1"),
        "gd32vf103cbt6 的 drivers.h 必须声明 `ZL_CHIP_BOOT_ALIAS`（否则冷启动仍会静默）"
    );
    for other in ["wch/ch32v003", "espressif/esp32c3"] {
        let p = workspace_root()
            .join("packages/chip")
            .join(other)
            .join("drivers.h");
        let text = std::fs::read_to_string(&p).expect("读其它芯片包的 drivers.h");
        assert!(
            !text.contains("ZL_CHIP_BOOT_ALIAS"),
            "{other} 不该声明 `ZL_CHIP_BOOT_ALIAS`（它的复位 PC 不是 Flash 的别名区）；\
             声明了会改掉它的产物字节"
        );
    }
}
