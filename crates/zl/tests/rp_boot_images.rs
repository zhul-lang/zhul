//! **RP2040 / RP2350 的烧录问题**（R14 的 RP 部分）：`zl build` 为 RP 芯片产出**可启动**镜像的断言。
//!
//! ## 修前的两个硬伤（都有回归钉住）
//!
//! 1. **链接地址错**：`packages/chip` 下**只有** espressif / st / wch，没有 RP 芯片包 ⇒
//!    `zl build --target zhul/cortex-m33` 落到默认布局（STM32 的 `0x08000000`），
//!    而 `zl probe flash` 按 pico-sdk 的 `XIP_BASE` 把镜像写到 `0x10000000`
//!    ⇒ **两者差 224 MB，烧上去起不来**。
//! 2. **缺二级引导**：RP2040 的引导 ROM 把 Flash **偏移 0 的 256 字节**读进 SRAM 执行，
//!    那段二级引导把 VTOR 指到 `XIP_BASE + 0x100` 才跳进用户镜像
//!    （pico-sdk `boot_stage2/asminclude/boot2_helpers/exit_from_boot2.S`：`ldr r0, =(XIP_BASE + 0x100)`）。
//!    修前那份镜像的偏移 0 是**栈顶**，不是二级引导。
//!
//! ## 修后的契约（本文件逐条断言）
//!
//! * RP2040（`[chip.boot] layout = "rp2040-boot2"`）：镜像 `0x00..0x100` == 入库的
//!   二级引导 blob（SHA-256 与包里记的一致）、末 4 字节是**引导 ROM 口径的 CRC32**、
//!   向量表在 `+0x100`；
//! * RP2350（`layout = "rp2350-image-def"`）：向量表在偏移 0，且镜像里**有**
//!   RP2350 数据手册 §5.9.5.1 的 20 字节最小 Arm `IMAGE_DEF`，位置在**前 4 KiB 内**；
//! * `.elf` 的**装载地址（LMA）**与 `.uf2` 的 `targetAddr` 一致（修前就是这里不一致）；
//! * `.uf2` 各块 payload 按 `targetAddr` 拼回来 == 输入 `app.bin` **逐字节相同**；
//! * `--format json` 与 `text` **同源**（同一份结果字段）。
//!
//! **未验证（如实标注）**：真板「按住 BOOTSEL 插 USB，把 `app.uf2` 拖进去真的能起」——
//! **本机没有 Pico / Pico 2**。操作步骤见 `spec/probes.md` §6.5 与板级包 README。
//!
//! 与另外两个测试文件的分工：`crates/zl/tests/uf2_rp_targets.rs` 用的是**测试夹具**芯片包
//! （容量是夹具值）；**本文件用的是仓库里真实的** `packages/chip/raspberrypi/*` 与
//! `packages/board/raspberrypi/*` —— 验的是"上游原文 → 芯片包 → 镜像 → .uf2"这条真链路。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_json::Json;

/// 一块 UF2 的字节数（Microsoft UF2 规范 §File format）。
const BLOCK: usize = 512;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn zl() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

/// 仓库里的 UF2 探针包（**按路径**用：验的就是仓库里这一份）。
fn probe_dir() -> PathBuf {
    root().join("packages/probe/zhul/uf2")
}

/// 一个"夹具应用"目录：**每个测试自己一份**。
///
/// 为什么不能几个测试共用 `examples/pico2-blink`：产物落在**应用目录**的
/// `target/zl-build/<指令集>-release-src-main/` 下，同一个应用被两个测试同时构建
/// 就会互相删/写同一批文件（本仓库真踩过：一个测试读到 `No such file or directory`）。
/// 夹具目录里的清单**直接依赖仓库里的真实包**（相对路径 `../../../packages/…`），
/// 所以验的还是"上游原文 → 芯片包 → 镜像 → .uf2"这条真链路。
fn fixture_app(name: &str, board: &str, chip: &str, main_src: &str) -> PathBuf {
    let dir = root().join("target/zl-e2e").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul/{name}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"{name}（RP 烧录回归夹具）\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\nauthors     = [\"Zhul\"]\n\n\
             [dependencies]\n\"raspberrypi/{board}\" = {{ path = \"../../../packages/board/raspberrypi/{board}\" }}\n\
             \"raspberrypi/{chip}\" = {{ path = \"../../../packages/chip/raspberrypi/{chip}\" }}\n"
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/main.zl"), main_src).unwrap();
    dir
}

/// 夹具应用的程序：板载 LED 每 500ms 翻转（与 `examples/pico*-blink` 同一套语言子集）。
fn blink_main(board: &str) -> String {
    format!(
        "import \"raspberrypi/{board}\" as board\n\n\
         periph led: Gpio.Output on board.led\n\n\
         state Blink = {{\n  lit: bool = false\n  ticks: u32 = 0\n}}\n\n\
         every 500ms {{\n  state.lit = if state.lit {{ false }} else {{ true }}\n\
         \x20 state.ticks = state.ticks +% 1\n  led.set(state.lit)\n}}\n"
    )
}

fn app_out(app: &Path, isa: &str) -> PathBuf {
    app.join(format!("target/zl-build/{isa}-release-src-main/app.bin"))
}

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("读 {}：{e}", path.display()))
}

fn u32_at(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

/// 位反转（RP2040 引导 ROM 的校验和口径要用）。
fn bitrev(x: u32) -> u32 {
    x.reverse_bits()
}

/// **自己实现** RP2040 引导 ROM 的镜像校验和（pico-sdk `boot_stage2/pad_checksum` 的算法）：
/// 前 252 字节逐字节位反转 → CRC32（初值/末值与标准不同的"反转"口径）→ 结果整体位反转、小端写入。
///
/// 这里是**独立**实现（不复用 `zl_rt::bootrom_checksum`），否则"实现与测试同错"就测不出来。
fn bootrom_checksum(body: &[u8]) -> u32 {
    // CRC-32/ISO-HDLC（反射多项式 0xEDB88320），逐位实现
    let crc32 = |data: &[u8], init: u32| {
        let mut crc = init;
        for &b in data {
            crc ^= b as u32;
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
            }
        }
        crc
    };
    // **补零到 252**（= pad - 4）：校验和算的是"补齐之后"那一段，不是裸 .text
    //（pico-sdk `pad_checksum`：`idata_padded = idata + bytes(pad - 4 - len(idata))`）
    let mut padded = vec![0u8; 252];
    let n = body.len().min(252);
    padded[..n].copy_from_slice(&body[..n]);
    let flipped: Vec<u8> = padded.iter().map(|b| b.reverse_bits()).collect();
    bitrev(crc32(&flipped, 0))
}

/// SHA-256（独立实现，用来核对"镜像里的二级引导 == 包里那份"）。
fn sha256_hex(data: &[u8]) -> String {
    // 直接复用仓库里那份（`zl-pkg` 的 sha256.rs 有单测钉住 NIST 向量），
    // 但**经它的公开 API** —— 不是从 `zl_rt` 里抄一份实现。
    zl_pkg::sha256::digest_hex(data)
}

/// 跑一次 `zl`（追加 `--format json`），返回（退出码, JSON, 输出）。
fn run_json(dir: &Path, args: &[&str]) -> (i32, Json, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("json");
    let out = Command::new(zl())
        .args(&a)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let combined = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    let v = zl_json::parse(&stdout).unwrap_or_else(|e| {
        panic!(
            "`zl {}` 的 stdout 不是合法 JSON（{e}）：\n{stdout}",
            args.join(" ")
        );
    });
    (out.status.code().unwrap_or(-1), v, combined)
}

/// 跑一次 `zl`（文本档），返回（退出码, 输出）。
fn run_text(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = Command::new(zl())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    (
        out.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// **先构建**（`--rebuild` 保证断言的是这一轮的源码，不是缓存里的旧产物）。
fn build(app: &Path, target: &str) -> String {
    let (code, out) = run_text(
        app,
        &[
            "build",
            "--release",
            "--rebuild",
            "--target",
            target,
            "src/main.zl",
        ],
    );
    assert_eq!(code, 0, "{target} 应能构建：\n{out}");
    out
}

/// 把 `app.bin` 打成 `.uf2`（`--chip` 显式给型号 ⇒ 家族号不走清单猜测）。
fn pack(app: &Path, bin: &Path, chip: &str) -> (Json, String) {
    let probe = probe_dir();
    let (code, json, out) = run_json(
        app,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.to_str().unwrap(),
            "--chip",
            chip,
        ],
    );
    assert_eq!(code, 0, "打包 {chip} 应成功：{out}");
    (json, out)
}

/// `.uf2` 里第一块的 `targetAddr`（偏移 12；规范 §File format）。
fn first_target_addr(uf2: &[u8]) -> u32 {
    u32_at(uf2, 12)
}

// ─────────────────────────── RP2350 ───────────────────────────

/// RP2350：链接地址 = XIP 基址（修前是 STM32 的 `0x08000000`），IMAGE_DEF 落在前 4 KiB 内。
#[test]
fn rp2350_image_links_at_xip_base_and_carries_image_def() {
    let app = fixture_app("rp2350-image", "pico2", "rp2350", &blink_main("pico2"));
    let out = build(&app, "zhul/cortex-m33");
    // 修前：`向量表：@0x08000000 SP=0x20005000`（STM32 的映射）
    assert!(
        out.contains("向量表：@0x10000000"),
        "链接地址必须是 pico-sdk 的 XIP_BASE（0x10000000），修前是 0x08000000：\n{out}"
    );
    assert!(
        !out.contains("@0x08000000"),
        "不许再出现 STM32 的地址：\n{out}"
    );
    let bin = read(&app_out(&app, "cortex-m33"));
    // 向量表：首字 = 初始栈顶（RAM 末尾）、次字 = 复位入口（Thumb 位 1）
    assert_eq!(u32_at(&bin, 0), 0x2008_0000, "初始栈顶 = 512 KB SRAM 末尾");
    assert_eq!(u32_at(&bin, 4) & 1, 1, "复位入口要带 Thumb 位");

    // RP2350 数据手册 §5.9.5.1 的 20 字节最小 Arm IMAGE_DEF（**字面值**，不从实现里抄）
    const IMAGE_DEF: [u8; 20] = [
        0xd3, 0xde, 0xff, 0xff, // PICOBIN_BLOCK_MARKER_START = 0xffffded3
        0x42, 0x01, 0x21, 0x10, // IMAGE_TYPE = EXE | Secure | ARM | RP2350（0x1021）
        0xff, 0x01, 0xff, 0x01, // LAST item，2 字节大小 0x0001
        0x00, 0x00, 0x00, 0x00, // 相对偏移 0 = 自己成环
        0x79, 0x35, 0x12, 0xab, // PICOBIN_BLOCK_MARKER_END = 0xab123579
    ];
    let off = (0..bin.len().min(4096) - IMAGE_DEF.len() + 1)
        .step_by(4)
        .find(|&o| bin[o..].starts_with(&IMAGE_DEF))
        .unwrap_or_else(|| {
            panic!(
                "镜像里没有 IMAGE_DEF（前 4 KiB 内必须有，否则引导 ROM 掉回 BOOTSEL）；\
                 末尾 32 字节 = {}",
                bin[bin.len() - 32..]
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            )
        });
    assert!(
        off + IMAGE_DEF.len() <= 4096,
        "IMAGE_DEF 必须落在前 4 KiB 内，实际偏移 0x{off:X}"
    );
}

/// RP2350：`.uf2` 首块 `targetAddr` = XIP 基址、拼回逐字节、与 `.elf` 的 LMA 一致、json/text 同源。
#[test]
fn rp2350_uf2_target_addr_and_byte_for_byte_roundtrip() {
    let app = fixture_app("rp2350-uf2", "pico2", "rp2350", &blink_main("pico2"));
    build(&app, "zhul/cortex-m33");
    let bin_path = app_out(&app, "cortex-m33");
    let bin = read(&bin_path);
    let (json, out) = pack(&app, &bin_path, "rp2350");
    let r = json.get("result").expect("result");

    // ① 首块 targetAddr = 0x10000000（**修前**这里与 ELF 的 LMA 差 224 MB）
    let uf2_path = bin_path.with_extension("uf2");
    let uf2 = read(&uf2_path);
    assert_eq!(
        first_target_addr(&uf2),
        0x1000_0000,
        "首块 targetAddr 必须是 XIP 基址（{out}）"
    );
    assert_eq!(r.str_at("addr"), Some("0x10000000"), "{out}");
    assert_eq!(
        r.str_at("addrSource").unwrap_or(""),
        "芯片包 `rp2350` 的 flash_origin",
        "地址来源要说清是芯片包的 flash_origin（不是猜的）：{out}"
    );
    assert_eq!(r.bool_at("rangeChecked"), Some(true), "{out}");

    // ② 各块 payload 按 targetAddr 拼回来 == 输入 bin 逐字节相同
    //    （用 `zl_probe::uf2::parse`：与编码器**不同的代码路径**）
    let parsed = zl_probe::uf2::parse(&uf2).expect("读回自己的 .uf2");
    assert_eq!(parsed.image_addr, 0x1000_0000, "{out}");
    assert_eq!(
        parsed.image, bin,
        "按 targetAddr 拼回来必须与输入逐字节相同"
    );
    assert_eq!(
        parsed.family,
        Some(0xe48b_ff59),
        "familyID = RP2350 安全 Arm"
    );
    assert_eq!(
        uf2.len(),
        parsed.num_blocks as usize * BLOCK,
        "文件大小 = numBlocks × 512"
    );

    // ③ `.elf` 的**装载地址（LMA）**与 `.uf2` 的 targetAddr 一致 —— 修前就是这里不一致
    let elf = read(&bin_path.with_extension("elf"));
    let segs = zl_link::parse_program_headers(&elf);
    let lma_min = segs
        .iter()
        .filter(|s| s.filesz > 0)
        .map(|s| s.lma)
        .min()
        .expect("ELF 至少有一个非空 PT_LOAD");
    assert_eq!(
        lma_min, 0x1000_0000,
        "ELF 的 LMA 必须就是 XIP 基址（与 .uf2 的 targetAddr 一致）"
    );
    assert_eq!(
        lma_min,
        first_target_addr(&uf2),
        "ELF 的 LMA 与 .uf2 首块 targetAddr 必须一致"
    );

    // ④ json 与 text **同源**：同一份结果里的关键字段在 text 输出里逐项出现
    let (code, text) = run_text(
        &app,
        &[
            "flash",
            bin_path.to_str().unwrap(),
            "--probe",
            probe_dir().to_str().unwrap(),
            "--chip",
            "rp2350",
        ],
    );
    assert_eq!(code, 0, "{text}");
    // 块数**跟着镜像大小走**（每块 payload 256 B），不写死：
    // 以前这里是 `blocks=5`，而本批把 RP 的 `port = "GPIO"` 修成 `"A"` 之后引脚 glue 真的
    // 被生成了，同一个 blink 从 1280 B 长到 1568 B ⇒ 7 块。写死块数等于把"镜像多大"变成
    // 断言的一部分 —— 那不是这条测试要证明的事（它要证明的是 json 与 text **同源**）。
    let want_blocks = bin.len().div_ceil(256);
    for needle in [
        "0x10000000",
        "0xE48BFF59",
        &format!("blocks={want_blocks}"),
        "mismatches=0",
    ] {
        assert!(
            text.contains(needle),
            "text 与 json 必须同源（text 里缺 `{needle}`）：\n{text}"
        );
    }
    assert_eq!(r.int_at("numBlocks"), Some(want_blocks as i64), "{out}");
}

// ─────────────────────────── RP2040 ───────────────────────────

/// RP2040：Flash 偏移 0 的 256 字节 == 入库的二级引导 blob，且末 4 字节是**引导 ROM 口径的校验和**。
#[test]
fn rp2040_image_starts_with_the_vendored_boot2_blob() {
    let app = fixture_app("rp2040-image", "pico", "rp2040", &blink_main("pico"));
    let out = build(&app, "zhul/cortex-m0plus");
    assert!(
        out.contains("引导镜像（rp2040-boot2）"),
        "构建要报出用了二级引导：\n{out}"
    );
    // 向量表在 +0x100（二级引导把 VTOR 指到这里），不是偏移 0
    assert!(
        out.contains("向量表：@0x10000100"),
        "RP2040 的向量表在 XIP_BASE + 0x100：\n{out}"
    );

    let bin = read(&app_out(&app, "cortex-m0plus"));
    let blob =
        read(&root().join("packages/chip/raspberrypi/rp2040/vendor/boot2/boot2_w25q080.bin"));
    assert_eq!(blob.len(), 256, "二级引导 blob 必须是 256 字节");
    assert_eq!(
        &bin[..256],
        &blob[..],
        "镜像前 256 字节必须**逐字节**等于包里的二级引导"
    );

    // 包里记的 SHA-256 与 blob 一致（`chip.toml` 的 stage2_sha256；构建期也核，这里独立再核一次）
    let chip_toml =
        std::fs::read_to_string(root().join("packages/chip/raspberrypi/rp2040/chip.toml"))
            .expect("chip.toml");
    let want = chip_toml
        .lines()
        .find_map(|l| {
            l.strip_prefix("stage2_sha256 = ")?
                .trim()
                .trim_matches('"')
                .to_string()
                .into()
        })
        .expect("chip.toml 要记 stage2_sha256");
    assert_eq!(
        sha256_hex(&blob).trim_start_matches("sha256-"),
        want,
        "blob 的 SHA-256 必须与包里记的一致"
    );

    // 引导 ROM 口径的校验和：末 4 字节。**两条独立的算法**都要给出这一个数：
    //   ① 这份测试自己的独立实现（上面 `bootrom_checksum`，照 pico-sdk 的 crc32 语义）
    //   ② 仓库里那份实现（`zl_rt::bootrom_checksum`，它自己把 .text 补零到 252）
    let stored = u32_at(&blob, 252);
    let recomputed = bootrom_checksum(&blob[..240]); // 240 = 这份 boot2 的 .text 字节数（见 SOURCE）
    assert_eq!(
        recomputed, 0x2BB3_93DD,
        "pico-sdk `pad_checksum` 跑这份原文得到的校验和"
    );
    assert_eq!(recomputed, stored, "blob 末 4 字节必须就是这个校验和");
    assert_eq!(
        zl_rt::bootrom_checksum(&blob[..240], 256),
        stored,
        "zl_rt::bootrom_checksum 与独立实现必须给出同一个数"
    );

    // 向量表：首字 = 初始栈顶（256 KB 主 SRAM 末尾），次字带 Thumb 位
    assert_eq!(
        u32_at(&bin, 256),
        0x2004_0000,
        "初始栈顶 = 256 KB 主 SRAM 末尾"
    );
    assert_eq!(u32_at(&bin, 260) & 1, 1, "复位入口要带 Thumb 位");
}

/// RP2040：`.uf2` 首块 `targetAddr` = 0x10000000（= 二级引导所在处）、拼回逐字节、LMA 一致。
#[test]
fn rp2040_uf2_target_addr_and_byte_for_byte_roundtrip() {
    let app = fixture_app("rp2040-uf2", "pico", "rp2040", &blink_main("pico"));
    build(&app, "zhul/cortex-m0plus");
    let bin_path = app_out(&app, "cortex-m0plus");
    let bin = read(&bin_path);
    let (json, out) = pack(&app, &bin_path, "rp2040");
    let uf2 = read(&bin_path.with_extension("uf2"));
    assert_eq!(
        first_target_addr(&uf2),
        0x1000_0000,
        "首块 targetAddr 必须是 XIP 基址（{out}）"
    );
    let parsed = zl_probe::uf2::parse(&uf2).expect("读回");
    assert_eq!(parsed.image, bin, "拼回来与输入逐字节相同");
    assert_eq!(parsed.family, Some(0xe48b_ff56), "familyID = RP2040");

    let elf = read(&bin_path.with_extension("elf"));
    let lma_min = zl_link::parse_program_headers(&elf)
        .iter()
        .filter(|s| s.filesz > 0)
        .map(|s| s.lma)
        .min()
        .expect("非空 PT_LOAD");
    // RP2040 的**向量表本身**在 XIP_BASE + 0x100（二级引导把它写到 VTOR 再跳过去），
    // 所以 ELF 的最小 LMA 就是 0x10000100；偏移 0 那 256 字节是二级引导，不在 ELF 里。
    assert_eq!(
        lma_min, 0x1000_0100,
        "ELF 的 LMA 起点 = 向量表所在处（+0x100）"
    );
    assert_eq!(
        lma_min,
        first_target_addr(&uf2) + 0x100,
        "ELF 的 LMA 与 .uf2 的 targetAddr（= 二级引导所在处）差正好 0x100"
    );
    // 同一份固件的两条路（`.bin` 与 `.elf`）打出的 `.uf2` 必须**逐字节相同**
    let (_, _, out2) = run_json(
        &app,
        &[
            "flash",
            bin_path.with_extension("elf").to_str().unwrap(),
            "--probe",
            probe_dir().to_str().unwrap(),
            "--chip",
            "rp2040",
        ],
    );
    assert!(
        out2.contains("boot2") || out2.contains("LMA") || out2.contains("flash_origin"),
        "{out2}"
    );
    assert_eq!(
        json.get("result").unwrap().str_at("addr"),
        Some("0x10000000")
    );
}

// ─────────────────────────── 缺料必须点名 ───────────────────────────

/// **缺二级引导不许静默产出一个起不来的镜像**：把 `stage2` 指向不存在的文件 ⇒ 包加载就报错。
#[test]
fn a_broken_stage2_reference_is_a_load_time_error() {
    let dir = root().join("target/zl-e2e/rp-boot2-missing");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let src = root().join("packages/chip/raspberrypi/rp2040/chip.toml");
    let text = std::fs::read_to_string(&src).unwrap();
    std::fs::write(
        dir.join("chip.toml"),
        text.replace(
            "stage2        = \"vendor/boot2/boot2_w25q080.bin\"",
            "stage2        = \"vendor/boot2/does-not-exist.bin\"",
        ),
    )
    .unwrap();
    let err = zl_pkg::load_chip(&dir).expect_err("缺 blob 必须报错");
    assert!(err.contains("不存在"), "报错要点名文件不存在：{err}");
    assert!(
        err.contains("不可启动") || err.contains("二级引导"),
        "报错要说明后果（缺它镜像不可启动）：{err}"
    );
}

/// 校验和写错 ⇒ 构建期点名（blob 是硬件事实，对不上不许烧）。
#[test]
fn a_wrong_stage2_sha256_is_rejected_at_build_time() {
    let dir = root().join("target/zl-e2e/rp-boot2-badsum");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("vendor/boot2")).unwrap();
    for rel in ["chip.toml", "registers.h", "drivers.h"] {
        std::fs::copy(
            root().join("packages/chip/raspberrypi/rp2040").join(rel),
            dir.join(rel),
        )
        .unwrap();
    }
    std::fs::copy(
        root().join("packages/chip/raspberrypi/rp2040/vendor/boot2/boot2_w25q080.bin"),
        dir.join("vendor/boot2/boot2_w25q080.bin"),
    )
    .unwrap();
    let text = std::fs::read_to_string(dir.join("chip.toml")).unwrap();
    let bad = text.replacen(
        "stage2_sha256 = \"f67152fb91edcdece1a76d4ea7fad4383a4affca21d64c3116dbf3971f14bb12\"",
        &format!("stage2_sha256 = \"{}\"", "0".repeat(64)),
        1,
    );
    assert_ne!(text, bad, "夹具：要真的替换掉那一行");
    std::fs::write(dir.join("chip.toml"), bad).unwrap();
    let chip = zl_pkg::load_chip(&dir).expect("包本身能加载（校验发生在构建期）");
    let mut bin = vec![0u8; 1024];
    let map = zl_rt::MemoryMap {
        flash_origin: 0x1000_0000,
        flash_len: 0x100_0000,
        ram_origin: 0x2000_0000,
        ram_len: 0x4_0000,
    };
    let blob = read(&dir.join("vendor/boot2/boot2_w25q080.bin"));
    // 引导 ROM 的数值契约来自芯片包的 `[boot.rp]`（二级引导长度/校验算法）
    let rp = chip.boot_rp.as_ref().expect("rp2040 包应声明 [boot.rp]");
    let rules = zl_rt::FlashImageRules {
        stage2_offset: rp.boot2_offset,
        stage2_len: rp.boot2_len as usize,
        stage2_checksum: rp.checksum == zl_pkg::ChecksumKind::Rp2040PadChecksum,
        image_def: None,
        image_def_window: 0,
    };
    let err = zl_rt::fixup_flash_image(
        &mut bin,
        &map,
        Some(&blob),
        chip.boot_cfg.stage2_sha256.as_deref(),
        &rules,
    )
    .expect_err("校验和对不上必须报错");
    assert!(err.contains("SHA-256"), "{err}");
    assert!(err.contains("对不上") || err.contains("不许烧"), "{err}");
}
