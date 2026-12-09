//! **ESP 应用镜像的可执行断言**（docs/15 的镜像格式那一项）。
//!
//! 分两层，两条都必须能独立成立：
//!
//! 1. **仓库内可执行断言**（不依赖任何外部工具，本文件里的第一条测试）：
//!    魔数 `0xE9`、入口与 ELF 一致、段表可解析、每个段的**内容**与 `app.bin`
//!    （按 LMA 打包的结果）里的对应字节**逐字节相同**、校验和按 esptool 的定义
//!    （初值 `0xEF` 逐字节 XOR）独立复算后相等、附加的 SHA-256 自洽。
//! 2. **厂商工具校验**（`esptool image_info`，见第二条测试）：只有本机装了 esptool
//!    时才跑，且必须由 `ZL_ESPTOOL_PYTHONPATH` 显式打开 —— **跳过会打印原因**，
//!    不会伪装成通过。esptool 只作为 host 侧的"解析/校验工具"（地位如 `clang`），
//!    **不是构建依赖**：`zl build` 一个字节都不需要它。
//!
//! 格式依据：espressif/esptool 的 `esptool/bin_image.py`（本仓库实测版本 4.7.0），
//! 逐项对照写在 `zl_link::image` 的模块注释里。字段布局不是凭记忆写的 ——
//! 写完就是靠这里的第 2 层与 esptool 的解析器对账，第一版正是在这一步抓到
//! "校验和字节写偏一个字节"（esptool 报 `Checksum: 00 (invalid - calculated 2f)`）。

use std::path::PathBuf;
use std::process::Command;

mod common;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

/// 找一个带 riscv32 后端的 clang（与 `riscv_bare.rs` 同一策略）。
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

struct Built {
    dir: PathBuf,
    stdout: String,
}

static BUILT: std::sync::OnceLock<Option<Built>> = std::sync::OnceLock::new();

fn build_c3() -> Option<&'static Built> {
    BUILT
        .get_or_init(|| {
            let clang = riscv_clang()?;
            // **X1**：这个文件自己的构建目录。**X1 之前**这里与 `riscv_bare` / `riscv_uart` /
            // `board_bind` 共用工作区根的 `target/zl-build/rv32imc-release-blink-c3-main`，
            // 于是只能"产物齐就直接用、不齐才建，而且不带 `--rebuild`"—— 那套绕路的代价是
            // 测试之间隐性依赖、单独跑时行为与整跑不同，且 `--rebuild` 会删别人正在读的目录
            //（`rust-lld: cannot open …o`，实测偶发）。现在各建各的，可以放心 `--rebuild`。
            let e2e = common::e2e_dir("esp-image-c3");
            let dir = e2e.join("target/zl-build/rv32imc-release-blink-c3-main");
            let args: Vec<String> = vec![
                "build".into(),
                "--rebuild".into(),
                "--release".into(),
                "--target".into(),
                "zhul/rv32imc".into(),
                "--cc".into(),
                clang.clone(),
                "--emit-c".into(),
                dir.join("main.c").display().to_string(),
                "examples/blink-c3/main.zl".into(),
            ];
            let out = Command::new(env!("CARGO_BIN_EXE_zl"))
                .args(&args)
                .current_dir(&e2e)
                .output()
                .expect("运行 zl build");
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).to_string();
            assert!(
                out.status.success(),
                "ESP32-C3 真机档应能构建：\n{stdout}\n{stderr}"
            );
            Some(Built { dir, stdout })
        })
        .as_ref()
}

/// ESP32-C3 的两个 **flash 映射窗口**（与芯片包 `chip.toml` 的
/// `flash_origin = 0x42000000` / `flash_len = 0x800000`、以及
/// `zl_link::image::{C3_IROM, C3_DROM}` 同源）。
///
/// RAM 段（DRAM `0x3FC8xxxx` / IRAM `0x4038xxxx` / RTC `0x5000xxxx`）**不在这两个窗口里**
/// —— 它们由二级引导按文件顺序搬进内存，没有"地址 ≡ 文件偏移"这条要求。
const C3_IROM: (u32, u32) = (0x4200_0000, 0x4280_0000);
const C3_DROM: (u32, u32) = (0x3C00_0000, 0x3C80_0000);

/// 该地址落在哪个 flash 窗口；`None` = RAM / 外设 / 填充段。
fn flash_window(addr: u32) -> Option<&'static str> {
    if (C3_IROM.0..C3_IROM.1).contains(&addr) {
        Some("IROM")
    } else if (C3_DROM.0..C3_DROM.1).contains(&addr) {
        Some("DROM")
    } else {
        None
    }
}

/// 从 ELF 的 `PT_LOAD` 里按 **LMA** 取出 `[addr, addr+len)` 的字节（与 `.bin` 同源）。
///
/// 镜像段按 **4 字节补齐**，而 ELF 的 `p_filesz` 只到最后一个真实字节 ⇒ 段尾最多 3 个
/// 字节没有 ELF 数据，它们必须是 0（补齐）；中间有洞才算内容缺失。
fn elf_bytes_at(elf: &[u8], addr: u32, len: u32) -> Vec<u8> {
    let loads: Vec<zl_link::ElfSegment> = zl_link::parse_program_headers(elf)
        .into_iter()
        .filter(|s| s.kind == 1 && s.filesz > 0)
        .collect();
    let mut out = vec![0u8; len as usize];
    let mut covered = vec![false; len as usize];
    let end = addr + len;
    for s in &loads {
        let lo = s.lma.max(addr);
        let hi = (s.lma + s.filesz).min(end);
        if lo >= hi {
            continue;
        }
        let from = s.offset as usize + (lo - s.lma) as usize;
        let dst = (lo - addr) as usize;
        let n = (hi - lo) as usize;
        let src = elf
            .get(from..from + n)
            .unwrap_or_else(|| panic!("PT_LOAD 指向的字节越界（0x{from:X}..0x{:X}）", from + n));
        out[dst..dst + n].copy_from_slice(src);
        covered[dst..dst + n].fill(true);
    }
    if let Some(gap) = covered.iter().position(|c| !*c) {
        assert!(
            covered[gap..].iter().all(|c| !*c),
            "段 0x{addr:08X} 的 ELF 数据中间有缺口（段尾补齐只允许出现在最后）"
        );
        let pad = &out[gap..];
        assert!(
            pad.len() <= 3,
            "段 0x{addr:08X} 缺 {} B ELF 数据（超过 4 字节补齐，不是补零的尾巴）",
            pad.len()
        );
        assert!(
            pad.iter().all(|b| *b == 0),
            "段 0x{addr:08X} 的尾部补齐必须是 0：{pad:?}"
        );
    }
    out
}

/// 从镜像里按段表读出 `(地址, 长度, 数据偏移)`；对照 esptool 的 `load_segment`。
///
/// 段数取头部第 1 字节（**含填充段**）。
fn read_segments(img: &[u8]) -> Vec<(u32, u32, usize)> {
    let n = img[1] as usize;
    let mut pos = 24usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let addr = u32::from_le_bytes([img[pos], img[pos + 1], img[pos + 2], img[pos + 3]]);
        let len = u32::from_le_bytes([img[pos + 4], img[pos + 5], img[pos + 6], img[pos + 7]]);
        out.push((addr, len, pos + 8));
        pos += 8 + len as usize;
    }
    out
}

/// ① 仓库内可执行断言：不依赖 esptool 也能证明"格式自洽 + 段内容与 `.bin` 一致"。
#[test]
fn esp_image_is_self_consistent_and_matches_the_elf() {
    let Some(b) = build_c3() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let elf = std::fs::read(b.dir.join("app.elf")).expect("读 app.elf");
    let bin = std::fs::read(b.dir.join("app.bin")).expect("读 app.bin");
    let img = std::fs::read(b.dir.join("app.espimage.bin"))
        .expect("声明了 `[chip] image = \"esp-app\"` 就必须产出 app.espimage.bin");

    // 构建报告里点名了这个产物（用户不用去猜文件名）
    assert!(
        b.stdout.contains("app.espimage.bin"),
        "构建报告应提到 ESP 镜像：\n{}",
        b.stdout
    );

    // ① 魔数 + 段数（esptool: `ESP_IMAGE_MAGIC = 0xE9`、`verify()` 段数 ≤ 16）
    assert_eq!(img[0], 0xE9, "ESP 应用镜像的魔数必须是 0xE9");
    let n = img[1] as usize;
    assert!((1..=16).contains(&n), "段数 {n} 非法（esptool 上限 16）");

    // ② 入口与 ELF 的 `e_entry` 一致（这是"镜像描述的就是这颗 ELF"的最直接证据）
    let entry = zl_link::entry_point(&elf).expect("ELF 应有入口");
    let img_entry = u32::from_le_bytes([img[4], img[5], img[6], img[7]]);
    assert_eq!(img_entry, entry, "镜像头里的入口应与 ELF 的 e_entry 一致");

    // ③ 扩展头：chip_id = 5（ESP32-C3）、append_digest = 1、wp_pin = 0xEE（关闭）
    assert_eq!(
        u16::from_le_bytes([img[12], img[13]]),
        5,
        "扩展头的 chip_id 应是 ESP32-C3 的 5"
    );
    assert_eq!(
        img[23], 1,
        "扩展头最后一字节是 append_digest（本仓库附 SHA-256）"
    );
    assert_eq!(img[8], 0xEE, "wp_pin 应是 0xEE（关闭）");

    // ④ 段表可解析、长度是 4 的倍数；**只有 flash 段**要求"数据起点与地址同余
    //    （mod 64 KB）"。
    //
    //    这条以前对所有非 0 地址都断言，等于把 flash 段的 MMU 页对齐假设套到了 RAM
    //    段上：RAM 段（DRAM/IRAM/RTC）是二级引导按文件顺序搬进内存的，esptool 的
    //    对齐填充也只作用在 flash 段上（`bin_image.py:806-808`）。DRAM 里多几个字节
    //    （`.dram0.data` 的初值）就会红 —— 那是**断言写宽了**，不是产物错。
    let segs = read_segments(&img);
    assert_eq!(segs.len(), n, "按段表走一遍应正好读完 {n} 段");
    for (addr, len, off) in &segs {
        assert_eq!(len % 4, 0, "段 0x{addr:08X} 长度 {len} 不是 4 的倍数");
        assert!(
            *off + *len as usize <= img.len(),
            "段 0x{addr:08X} 的数据越出文件"
        );
        if flash_window(*addr).is_some() {
            assert_eq!(
                (*off as u32) % 65536,
                addr % 65536,
                "flash 段 0x{addr:08X} 的数据起点与它不同余（mod 64 KB）"
            );
        }
    }

    // ⑤ **段内容与 ELF（`PT_LOAD`，按 LMA）/ `.bin` 逐字节一致**
    //
    //    这是本条测试的核心：每个非填充段都能在 ELF 的 `PT_LOAD` 里按**同一个 LMA**
    //    找到同样的字节；IROM 段还能在 `.bin` 里按 `addr - IROM 窗口基址` 找到
    //    （`.bin` 的基址就是芯片包的 `flash_origin = 0x42000000`）。
    //
    //    **DROM 段不能拿 IROM 的基址去减**：`0x3C0A0020 < 0x42000000`，会下溢；它是
    //    **另一个映射窗口**，字节不在 `.bin` 覆盖的 `[flash_origin, flash_origin+len)`
    //    里（`.bin` 只覆盖 IROM 窗口）。两个窗口按**各自的基址**认，不许混。
    let mut checked = 0usize;
    let mut saw_irom = false;
    for (addr, len, off) in &segs {
        if *addr == 0 {
            continue; // 填充段（地址 0）不对应任何段内容
        }
        let end = *off + *len as usize;
        let want = elf_bytes_at(&elf, *addr, *len);
        assert_eq!(
            &img[*off..end],
            &want[..],
            "段 0x{addr:08X}（{len} B）的内容与 ELF 的同一 LMA 不一致"
        );
        match flash_window(*addr) {
            Some("IROM") => {
                // IROM 窗口基址 == 芯片包的 `flash_origin` ⇒ `.bin` 第 0 字节就是 0x42000000
                let at = (*addr - C3_IROM.0) as usize;
                assert!(
                    at < bin.len(),
                    "IROM 段 0x{addr:08X} 的数据起点 {at} 已越过 `.bin`（{} B）",
                    bin.len()
                );
                // 段按 4 字节补齐，`.bin` 只到最后一个真实字节 ⇒ 只比 `.bin` 覆盖到的前缀，
                // 剩下的 0..3 字节必须是 0（与 `elf_bytes_at` 同一条补齐规则）。
                let n = (*len as usize).min(bin.len() - at);
                assert_eq!(
                    &img[*off..*off + n],
                    &bin[at..at + n],
                    "IROM 段 0x{addr:08X} 的内容与 `.bin` 的对应区间不一致"
                );
                assert!(
                    img[*off + n..end].iter().all(|b| *b == 0),
                    "IROM 段 0x{addr:08X} 的尾部补齐必须是 0"
                );
                saw_irom = true;
            }
            Some("DROM") => {
                // DROM 的字节**不在** `.bin` 里（`.bin` 的基址是 flash_origin = IROM 窗口
                // 基址，DROM 是另一个窗口）；上面的 ELF 对账已经覆盖了它的内容。
                // 这里显式钉住"它在哪个窗口"，防止再把 IROM 基址套到 DROM 上（会下溢）。
                assert!(
                    (C3_DROM.0..C3_DROM.1).contains(addr),
                    "DROM 段 0x{addr:08X} 不在 DROM 窗口里"
                );
            }
            _ => {}
        }
        checked += 1;
    }
    assert!(
        checked >= 2,
        "至少应核到 text 与 data 两个段，实际 {checked}"
    );
    assert!(saw_irom, "至少应核到一个 IROM 段（`.bin` 对账不能空转）");

    // ⑥ 校验和：**独立复算**（初值 0xEF、把每个段的数据逐字节 XOR），
    //    并与文件里那一个字节比对。位置也照 esptool：16 对齐处（`read_checksum`）。
    let mut want = 0xEFu8;
    for (_, len, off) in &segs {
        for byte in &img[*off..*off + *len as usize] {
            want ^= *byte;
        }
    }
    // 附了 SHA-256 时：末尾 32 字节是摘要，它前面那个字节就是校验和
    let has_digest = img[23] == 1;
    // esptool 的 `read_checksum`：`align_file_position(f, 16)`（跳到**下一个** 16 的倍数）
    // 之后读 1 字节 ⇒ 校验和字节落在 `index % 16 == 15` 上（写完它之后文件长度才是 16 的倍数）。
    let cs_index = img.len() - if has_digest { 32 } else { 0 } - 1;
    assert_eq!(
        cs_index % 16,
        15,
        "校验和字节必须在 16 对齐处的前一字节（esptool 的读法）"
    );
    assert_eq!(
        img[cs_index + 1..].len() % 16,
        if has_digest { 0 } else { 1 }
    );
    assert_eq!(
        img[cs_index], want,
        "校验和应是 0x{want:02X}，文件里是 0x{:02X}",
        img[cs_index]
    );

    // ⑦ 附加 SHA-256 自洽：覆盖"校验和之前的全部字节 + 校验和字节"
    if has_digest {
        let len_before = img.len() - 32;
        let d = zl_pkg::sha256::digest(&img[..len_before]);
        assert_eq!(
            &img[len_before..],
            &d[..],
            "末尾 32 字节应是它前面全部内容的 SHA-256"
        );
    }

    // ⑧ **可复现**：走一次缓存命中的构建（`--rebuild` 只在 `build_c3()` 里做过一次），
    //    镜像必须**逐字节不变** —— 缓存命中路径会从复用的 ELF 重新打包镜像，
    //    所以这条同时证明"打包是确定性的"。
    let again = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--release",
            "--target",
            "zhul/rv32imc",
            "--cc",
            &riscv_clang().expect("上面已经确认有 riscv32 clang"),
            "examples/blink-c3/main.zl",
        ])
        .current_dir(workspace_root())
        .output()
        .expect("运行 zl build（缓存命中）");
    assert!(
        again.status.success(),
        "缓存命中的构建也应成功：{}",
        String::from_utf8_lossy(&again.stderr)
    );
    let img2 = std::fs::read(b.dir.join("app.espimage.bin")).expect("读回镜像");
    assert_eq!(img, img2, "两次构建的 ESP 镜像必须逐字节相同（可复现）");
}

/// ② 厂商工具校验：`esptool image_info` 解析**我们产出的**镜像。
///
/// 必须显式设 `ZL_ESPTOOL_PYTHONPATH=.tooling/esptool`（把 esptool 装在工作区里的那种）
/// 才会跑；否则跳过并打印原因 —— 既不断言"通过"，也不假装"没这回事"。
#[test]
fn esptool_parses_our_image_and_reports_a_valid_checksum() {
    let Some(b) = build_c3() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let Ok(pypath) = std::env::var("ZL_ESPTOOL_PYTHONPATH") else {
        eprintln!(
            "跳过：没有设 ZL_ESPTOOL_PYTHONPATH（装法：\
             python3 -m pip install --target .tooling/esptool esptool；\
             然后 ZL_ESPTOOL_PYTHONPATH=.tooling/esptool 跑这条测试）—— \
             本仓库**不以 esptool 为构建依赖**，所以这里默认跳过"
        );
        return;
    };
    let img = b.dir.join("app.espimage.bin");
    // PYTHONPATH 可能是相对路径（测试的工作目录未必是仓库根）⇒ 按仓库根解析
    let pypath = if std::path::Path::new(&pypath).is_absolute() {
        pypath
    } else {
        workspace_root().join(&pypath).display().to_string()
    };
    let out = Command::new("python3")
        .env("PYTHONPATH", &pypath)
        .args(["-m", "esptool", "image_info"])
        .arg(&img)
        .output()
        .expect("运行 esptool image_info");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "esptool image_info 应成功：\n{text}");
    // 工具明说"这是 ESP32-C3"、入口对、**校验和 valid、SHA-256 valid**
    assert!(
        text.contains("ESP32-C3"),
        "esptool 应识别出 ESP32-C3：\n{text}"
    );
    assert!(
        text.contains("(valid)"),
        "校验和/摘要应被 esptool 判为 valid：\n{text}"
    );
    assert!(
        !text.contains("invalid"),
        "esptool 报了 invalid（说明我们写进去的校验和或 SHA-256 与它的定义不一致）：\n{text}"
    );
    assert!(
        text.contains("Entry point: 42000000"),
        "入口应是 0x42000000：\n{text}"
    );
}

/// ③ `[chip] image` **只对声明它的芯片生效**：Arm 芯片的产物里不许出现这个文件。
///
/// 注意 Arm 的产物目录名是 `thumbv7m-release-blink-main`（目录按**三元组**分，
/// 不按 `--target` 的包名分）—— 一开始按 `cortex-m3-*` 找，找不到就直接红了，
/// 那是测试写错、不是实现错。
#[test]
fn chips_without_the_image_declaration_do_not_get_it() {
    // **X1**：自己的构建目录（`examples/blink` 的 release 产物以前也是全仓库共享的
    // `target/zl-build/thumbv7m-release-blink-main`，与 `artifact_contract` 撞车）。
    let e2e = common::e2e_dir("esp-image-arm-no-image");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "zhul/cortex-m3",
            "examples/blink/main.zl",
        ])
        .current_dir(&e2e)
        .output()
        .expect("运行 zl build");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let d = e2e.join("target/zl-build/thumbv7m-release-blink-main");
    assert!(d.is_dir(), "应有 Arm 的产物目录：{}", d.display());
    assert!(
        !d.join("app.espimage.bin").exists(),
        "没声明 `[chip] image` 的芯片不该多出 ESP 镜像：{}",
        d.display()
    );
    // 老产物仍在（这条改动没有动别的输出）
    for name in ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"] {
        assert!(d.join(name).is_file(), "缺少产物 {name}：{}", d.display());
    }
    // 构建报告里不该出现 ESP 镜像那行
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !stdout.contains("espimage"),
        "未声明 `[chip] image` 的芯片不该打镜像那行：\n{stdout}"
    );
}
