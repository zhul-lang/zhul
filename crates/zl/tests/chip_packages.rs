//! **一型号一包**的 9 颗芯片包：每个包都要能被 `zl build` 真的用来出产物。
//!
//! 为什么单独一条：`python3 tools/check-packages.py` 只**结构校验**芯片包（`zl pkg check`），
//! 它不会去编一个产物 —— 于是"芯片包里 `[pin.*]` 少一个、`drivers.h` 缺一段、
//! 内存事实写错"这三类问题在门禁里**全是绿的**（本轮实测：`zl svd` 生成完，
//! `zl build` 直接报 `drivers.h file not found`）。所以这里端到端跑一遍：
//!
//! 1. `zl build --target <指令集> examples/blink-<型号>/main.zl -o <临时目录>/app.elf`
//! 2. 断言产物 `app.bin` 非空（RISC-V 档另外断言 elf/bin/hex/sym/map 五件齐）；
//! 3. 断言产物里的落点 **等于该包 `chip.toml` 里的 flash_origin / (ram_origin + ram_len)**
//!    —— 这条把"内存事实"与"链接脚本真的按它布置"钉在一起（SP 不是随便一个数：它是 RAM 的顶端）：
//!      * Arm：读向量表头两字（基址 = `flash_origin`、首字 = 初始 SP）；
//!      * RISC-V：没有内存向量表 ⇒ 入口必须是 `flash_origin`（`.text.init` 在最前），
//!        初始 SP 查 ELF 里的 `_estack`（链接脚本写 `ORIGIN(RAM) + LENGTH(RAM)`）。
//!
//! 工具链：Arm 档用本机 `cc`（Apple clang 自带 Arm 后端）；RISC-V 档需要带 riscv32 后端的
//! clang，本机没有就**跳过并打印原因**（与 `riscv_bare.rs` 同一策略，不假装通过）。

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

/// (包, `--target`, 示例目录, 是否需要 RISC-V 版 clang)
const CHIPS: &[(&str, &str, &str, bool)] = &[
    (
        "st/stm32f401ccu6",
        "zhul/cortex-m4f",
        "blink-stm32f401ccu6",
        false,
    ),
    (
        "st/stm32f407vgt6",
        "zhul/cortex-m4f",
        "blink-stm32f407vgt6",
        false,
    ),
    (
        "st/stm32f411ceu6",
        "zhul/cortex-m4f",
        "blink-stm32f411ceu6",
        false,
    ),
    (
        "st/stm32g070rbt6",
        "zhul/cortex-m0plus",
        "blink-stm32g070rbt6",
        false,
    ),
    (
        "st/stm32g431cbt6",
        "zhul/cortex-m4f",
        "blink-stm32g431cbt6",
        false,
    ),
    (
        "st/stm32g474ret6",
        "zhul/cortex-m4f",
        "blink-stm32g474ret6",
        false,
    ),
    (
        "st/stm32h743vit6",
        "zhul/cortex-m7",
        "blink-stm32h743vit6",
        false,
    ),
    (
        "gigadevice/gd32f103c8t6",
        "zhul/cortex-m3",
        "blink-gd32f103c8t6",
        false,
    ),
    // RISC-V：芯片侧的挂钩（`zl_chip_trap_handler` / ECLIC 分发、SysTimer 节拍、临界区、复位、
    // 时钟）**已实现**，所以这条与 Arm 那几颗一样要求**真出产物**；额外的断言在下面的
    // RISC-V 分支里（入口 = flash_origin、`_estack` = ram_origin+ram_len、挂钩符号都在）。
    (
        "gigadevice/gd32vf103cbt6",
        "zhul/rv32imac",
        "blink-gd32vf103cbt6",
        true,
    ),
];

/// 找一个**带 riscv32 后端**的 clang；找不到返回 None（跳过而不是假装通过）。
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

/// 从 `chip.toml` 读 `flash_origin` / `ram_origin` / `ram_len`（**被测对象自己的声明**）。
fn memory_facts(root: &Path, pkg: &str) -> (u64, u64, u64) {
    let text = std::fs::read_to_string(root.join("packages/chip").join(pkg).join("chip.toml"))
        .unwrap_or_else(|e| panic!("读 {pkg}/chip.toml 失败：{e}"));
    let get = |key: &str| -> u64 {
        let line = text
            .lines()
            .find(|l| l.trim_start().starts_with(&format!("{key} =")))
            .unwrap_or_else(|| panic!("{pkg}/chip.toml 里没有 {key}"));
        let v = line.split('=').nth(1).unwrap().trim();
        let v = v.trim_start_matches("0x").trim_start_matches("0X");
        if line.contains("0x") || line.contains("0X") {
            u64::from_str_radix(v, 16).unwrap()
        } else {
            v.parse().unwrap()
        }
    };
    (get("flash_origin"), get("ram_origin"), get("ram_len"))
}

#[test]
fn every_chip_package_builds_a_real_artifact() {
    let root = workspace_root();
    let e2e = common::e2e_dir("chip-packages");
    let mut skipped = Vec::new();
    let mut done = 0usize;
    for (pkg, target, example, needs_riscv) in CHIPS {
        let riscv = if *needs_riscv {
            match riscv_clang() {
                Some(c) => Some(c),
                None => {
                    skipped.push(*pkg);
                    continue;
                }
            }
        } else {
            None
        };
        let dir = root.join("target/zl-e2e/chip-packages").join(example);
        std::fs::create_dir_all(&dir).expect("建临时目录");
        let elf = dir.join("app.elf");
        let src = root.join("examples").join(example).join("main.zl");
        assert!(src.is_file(), "示例不存在：{}", src.display());
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_zl"));
        // **X1**：cwd 是这个测试文件自己的构建目录（`-o` 给的是绝对路径 ⇒ elf 仍在 `dir` 里）。
        cmd.current_dir(&e2e)
            .arg("build")
            .arg("--target")
            .arg(target)
            .arg("--rebuild")
            .arg("-o")
            .arg(&elf);
        if let Some(cc) = &riscv {
            cmd.arg("--cc").arg(cc);
        }
        cmd.arg(&src);
        let out = cmd.output().expect("运行 zl build");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let log = format!("{stdout}{stderr}");

        // **RISC-V 的产物断言**（与 Arm 那几颗同一件事，但落点问法不同）：
        //   • 没有内存向量表 ⇒ 入口就是 Flash 起始（`.text.init` 在最前）；
        //   • SP 由启动代码 `la sp, _estack` 设 ⇒ 查 ELF 里 `_estack` 的值
        //     （链接脚本的 `_estack = ORIGIN(RAM) + LENGTH(RAM)`）。
        // 这两条把「芯片包声明的内存事实」与「链接脚本真的按它布置」钉在一起。
        if *needs_riscv {
            assert!(
                out.status.success(),
                "{pkg} 构建失败（示例 {} —— 需要板级 [clock] + 芯片包的 RISC-V 挂钩）：\n{log}",
                src.display()
            );
            let (flash_origin, ram_origin, ram_len) = memory_facts(&root, pkg);
            let want_sp = ram_origin + ram_len;
            let bin = elf.with_extension("bin");
            let len = std::fs::metadata(&bin)
                .unwrap_or_else(|e| panic!("{pkg} 没有产出 {}：{e}", bin.display()))
                .len();
            assert!(len > 256, "{pkg} 的镜像只有 {len} 字节，太小了");
            for name in ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"] {
                let p = dir.join(name);
                let n = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                assert!(n > 0, "{pkg} 缺少产物 {name}（或为空）：{}", p.display());
            }
            let elf_bytes = std::fs::read(&elf).expect("读 app.elf");
            assert_eq!(
                u16::from_le_bytes([elf_bytes[18], elf_bytes[19]]),
                243,
                "{pkg} 的产物应是 RISC-V（e_machine = 243）"
            );
            let entry = zl_link::entry_point(&elf_bytes).expect("ELF 入口");
            assert_eq!(
                entry as u64, flash_origin,
                "{pkg} 的入口不是 flash_origin=0x{flash_origin:08X}，而是 0x{entry:08X}"
            );
            let parsed = zl_link::parse_elf(&elf_bytes).expect("解析 ELF");
            let sp = parsed
                .symbols
                .get("_estack")
                .copied()
                .unwrap_or_else(|| panic!("{pkg} 的产物里没有 `_estack` 符号（SP 的来源）"));
            assert_eq!(
                sp as u64, want_sp,
                "{pkg} 的初始 SP（`_estack`）不是 ram_origin+ram_len=0x{want_sp:08X}，而是 0x{sp:08X}"
            );
            // 芯片包的挂钩必须**真的链进来**（缺了就是链接期缺符号；有一个空壳也在这里红）。
            // `zl_chip_tick_ms` 不在列表里：运行时没有直接调用它（`zl_now()` 直接读 `zl_tick_ms`），
            // `--gc-sections` 会把它丢掉 —— 它不是"这条链上"的符号。
            for want in [
                "zl_trap_entry",
                "zl_chip_trap_handler",
                "zl_chip_tick_init",
                "zl_chip_irq_route_enable",
                "zl_chip_clock_init",
            ] {
                assert!(
                    parsed.symbols.contains_key(want),
                    "{pkg} 的产物里缺少 `{want}`（RISC-V 侧挂钩没接上）：现有 {} 个符号",
                    parsed.symbols.len()
                );
            }
            assert!(
                !parsed.sections.iter().any(|s| s.name == ".isr_vector"),
                "{pkg} 的 RISC-V 产物不该有 Arm 的内存向量表"
            );
            // CLIC 模式（`mtvec.MODE = 3`）要求 trap 入口 **64 字节对齐** —— 厂商
            // `eclic_mode_enable()` 会把 `mtvec` 低 6 位清掉，入口没对齐就跳到错的地址。
            let trap_entry = parsed.symbols["zl_trap_entry"];
            assert_eq!(
                trap_entry % 64,
                0,
                "{pkg} 的 `zl_trap_entry`（0x{trap_entry:08X}）不是 64 字节对齐 —— \
                 CLIC 模式会清掉 mtvec 低 6 位"
            );
            // 挂钩不许是空壳：按符号大小查（只看"符号存在"的话，一个空函数也会过 —— S18 的教训）
            for (sym, min) in [
                ("zl_chip_trap_handler", 32u32),
                ("zl_chip_tick_init", 32),
                ("zl_chip_clock_init", 16),
            ] {
                let n = parsed.symbol_sizes.get(sym).copied().unwrap_or(0);
                assert!(
                    n > min,
                    "{pkg} 的 `{sym}` 只有 {n} 字节（应 > {min}）—— 挂钩是空壳，上板不会真跑"
                );
            }
            println!(
                "{pkg}: app.bin {len} 字节，入口 @0x{entry:08X}（= flash_origin），\
                 SP(_estack) 0x{sp:08X}（{}）",
                target
            );
            done += 1;
            continue;
        }

        assert!(
            out.status.success(),
            "{pkg} 构建失败（示例 {}）：\n{log}",
            src.display()
        );
        let bin = elf.with_extension("bin");
        let len = std::fs::metadata(&bin)
            .unwrap_or_else(|e| panic!("{pkg} 没有产出 {}：{e}", bin.display()))
            .len();
        assert!(len > 256, "{pkg} 的镜像只有 {len} 字节，太小了");

        // **产物落点 = 芯片包声明的内存事实**（flash_origin / ram_origin + ram_len）
        let (flash_origin, ram_origin, ram_len) = memory_facts(&root, pkg);
        let want_sp = ram_origin + ram_len;
        let re = regex_lite(&log);
        let (got_base, got_sp) = re.unwrap_or_else(|| {
            panic!("{pkg} 的输出里没有向量表一行（拿不到落点）：\n{log}");
        });
        assert_eq!(
            got_base, flash_origin,
            "{pkg} 的向量表基址不是 flash_origin=0x{flash_origin:08X}，而是 0x{got_base:08X}"
        );
        assert_eq!(
            got_sp, want_sp,
            "{pkg} 的初始 SP 不是 ram_origin+ram_len=0x{want_sp:08X}，而是 0x{got_sp:08X}"
        );
        println!(
            "{pkg}: app.bin {len} 字节，向量表 @0x{got_base:08X}，SP 0x{got_sp:08X}（{}）",
            target
        );
        done += 1;
    }
    assert!(
        done >= 9,
        "9 颗（8 颗 Arm + 1 颗 RISC-V）芯片包都要真出产物，实际只有 {done} 颗"
    );
    if !skipped.is_empty() {
        eprintln!("跳过（工具链缺失）：{}", skipped.join("、"));
    }
}

/// 从输出里取 `向量表：@0x08000000 SP=0x20010000` 两个数（不引第三方 crate）。
fn regex_lite(log: &str) -> Option<(u64, u64)> {
    let idx = log.find("向量表：@0x")?;
    let rest = &log[idx + "向量表：@0x".len()..];
    let mut it = rest.split_whitespace();
    let base = u64::from_str_radix(it.next()?.trim_end_matches('：'), 16).ok()?;
    let sp_tok = it.next()?; // SP=0x20010000
    let sp = u64::from_str_radix(sp_tok.strip_prefix("SP=0x")?, 16).ok()?;
    Some((base, sp))
}

/// 引脚能力表的**跨包不变量**：上下拉档不许"只标一半"。
///
/// 硬件上"输入"与"上拉/下拉"是同一组寄存器字段（S3/C3 的 IO_MUX `FUN_IE/FUN_WPU/FUN_WPD`、
/// STM32/GD32 的 CTL=10 + ODR/OCTL、RP2040 的 PADS `IE/PUE/PDE`、CH32V003 的 CFGLR + BSHR/BCR），
/// 所以能力表里出现 `Gpio.InputPullDown` 的脚必须同时有 `Gpio.InputPullUp` 与 `Gpio.Input`；
/// 反之有 `Gpio.InputPullUp` 的脚也必须有 `Gpio.Input`。**没有任何芯片只支持其中一半**。
///
/// 2026-10-30 起 `Gpio.InputPullDown` 才进 `spec/stdlib.json`；这条测试防的是"补数据时漏标"。
#[test]
fn pin_caps_never_mark_half_a_pull_role() {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().and_then(|n| n.to_str()) == Some("target") {
                    continue;
                }
                walk(&p, out);
            } else if p.file_name().and_then(|n| n.to_str()) == Some("chip.toml") {
                out.push(p);
            }
        }
    }
    let root = workspace_root().join("packages/chip");
    let mut files = Vec::new();
    walk(&root, &mut files);
    assert!(
        files.len() >= 20,
        "官方芯片包应有 20+ 个，实际 {}",
        files.len()
    );
    let mut bad: Vec<String> = Vec::new();
    let mut with_down: Vec<String> = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).expect("读 chip.toml");
        let pkg = f
            .strip_prefix(&root)
            .ok()
            .and_then(|p| p.parent())
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let mut pin = String::new();
        for line in text.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("[pin.") {
                pin = rest.trim_end_matches(']').to_string();
            } else if let Some(rest) = t.strip_prefix("caps = [") {
                let caps: Vec<&str> = rest
                    .trim_end_matches(']')
                    .split(',')
                    .map(|c| c.trim().trim_matches('"'))
                    .filter(|c| !c.is_empty())
                    .collect();
                let has = |c: &str| caps.contains(&c);
                if has("Gpio.InputPullDown") && !has("Gpio.InputPullUp") {
                    bad.push(format!("{pkg} {pin}: 标了下拉但没标上拉 {caps:?}"));
                }
                if has("Gpio.InputPullDown") && !has("Gpio.Input") {
                    bad.push(format!("{pkg} {pin}: 标了下拉但不是输入脚 {caps:?}"));
                }
                if has("Gpio.InputPullUp") && !has("Gpio.Input") {
                    bad.push(format!("{pkg} {pin}: 标了上拉但不是输入脚 {caps:?}"));
                }
                if has("Gpio.InputPullDown") {
                    with_down.push(pkg.clone());
                }
            }
        }
    }
    assert!(bad.is_empty(), "能力表有半标：\n{}", bad.join("\n"));
    // 已经标了下拉的包（2026-10-30 这一批）；少一个都是回退
    for want in [
        "espressif/esp32s3",
        "espressif/esp32c3",
        "st/stm32f103c8t6",
        // F103 的另一个封装（cbt6）：驱动同一套 CRL/CRH + ODR 选上下拉，
        // 2026-10-30 语言层补了 `Gpio.InputPullDown` 之后它的 PC13/PA0 也要成对标。
        "st/stm32f103cbt6",
        "gigadevice/gd32f103c8t6",
        "gigadevice/gd32vf103cbt6",
        "raspberrypi/rp2040",
        "raspberrypi/rp2350",
        "wch/ch32v003",
        "espressif/esp32c6",
        // 2026-10-31 这一批：驱动里早有 `ZL_PULL_DOWN` 分支、出处是厂商 SVD 的 PUPDR 枚举
        // （Floating=0 / PullUp=1 / PullDown=2），原来能力表一只脚都没标上下拉。
        "st/stm32f401ccu6",
        "st/stm32f407vgt6",
        "st/stm32f411ceu6",
        "st/stm32g070rbt6",
        "st/stm32g431cbt6",
        "st/stm32g474ret6",
        "st/stm32h743vit6",
    ] {
        assert!(
            with_down.iter().any(|p| p == want),
            "`{want}` 的引脚能力表里没有 `Gpio.InputPullDown`（这一批已补过，回退了吗）"
        );
    }
}
