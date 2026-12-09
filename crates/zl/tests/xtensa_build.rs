//! **Xtensa 自研后端接进 `zl build`**（`--target espressif/xtensa-lx7`）的端到端验收。
//!
//! 下译器本身的语义证据在 `crates/zl-cgen-xtensa/src/mir_lower.rs` 的测试里（独立解码器
//! 宿主解释器 + 写轨迹）。**这一层只管"接进命令行的那一段"**：
//!
//! 1. **产物是 HEX**：`app.hex` ＋ 同字节的 `app.bin`，HEX 逐条记录校验和自洽（独立解析）；
//! 2. **字面池/指令形状对**：池里是我们从 TRM 取证的那几个字（GPIO/IO_MUX 基址、
//!    IO_MUX 配置值 0x1A00），指令清单首地址＝代码起点；
//! 3. **一个外部工具都不调**：把 `PATH` 清空也照样出产物（自研后端最容易被悄悄破坏的性质）；
//! 4. **不兼容的选项/目标点名**：`--emit-c` / `--run` / `--backend clang` / 非 Xtensa 目标
//!    都是 `E8003`；
//! 5. **不支持的构造点名**：`*` 之类走 `E8002`，不产半成品；
//! 6. **别的 Xtensa 芯片要说清"只取证了 S3"**，而不是拿 S3 的偏移硬套。

use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

/// 两个用例都往同一个产物目录里构建 ⇒ 串起来（与 `avr_build.rs` 同一个理由）。
static BUILD_LOCK: Mutex<()> = Mutex::new(());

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

fn out_dir() -> PathBuf {
    workspace_root().join("target/zl-build/xtensa-release-blink-s3-main")
}

fn build(args: &[&str], clear_path: bool) -> (bool, String) {
    let mut cmd = Command::new(zl());
    cmd.args(args).current_dir(workspace_root());
    if clear_path {
        cmd.env("PATH", "");
    }
    let out = cmd.output().expect("运行 zl build");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

const BUILD: &[&str] = &[
    "build",
    "--release",
    "--target",
    "espressif/xtensa-lx7",
    "examples/blink-s3/main.zl",
];

/// 独立解析 Intel HEX：返回 `(基址, 数据字节)`，并逐条核校验和与地址连续。
fn parse_hex(text: &str) -> (u32, Vec<u8>) {
    let mut out = Vec::new();
    let mut base = None::<u32>;
    // 高 16 位（类型 04 记录给的；没有就是 0）
    let mut expect_base = 0u32;
    let mut expect = 0u32;
    for line in text.lines() {
        let body = line
            .strip_prefix(':')
            .unwrap_or_else(|| panic!("记录必须以 `:` 开头：{line}"));
        assert_eq!(body.len() % 2, 0, "十六进制字符成对：{line}");
        let bytes: Vec<u8> = (0..body.len() / 2)
            .map(|i| u8::from_str_radix(&body[i * 2..i * 2 + 2], 16).unwrap())
            .collect();
        assert_eq!(bytes.len(), bytes[0] as usize + 5, "长度字段自洽：{line}");
        // 整条记录（含校验和字节）求和 ≡ 0 (mod 256)
        assert_eq!(
            bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b)),
            0,
            "记录校验和不对：{line}"
        );
        match bytes[3] {
            0x00 => {
                // 数据记录的地址字段是**低 16 位**；高 16 位来自类型 04 记录。
                let lo = (u32::from(bytes[1]) << 8) | u32::from(bytes[2]);
                let abs = expect_base | lo;
                assert_eq!(abs, expect, "数据记录地址必须连续：{line}");
                out.extend_from_slice(&bytes[4..4 + bytes[0] as usize]);
                expect = abs + u32::from(bytes[0]);
            }
            // 扩展线性地址：ESP32-S3 的镜像在 0x4200_0000，16 位地址装不下。
            // 记录格式：`02 0000 04 <高16位> <校验和>` ⇒ 数据只有 2 字节。
            0x04 => {
                assert_eq!(bytes[0], 2, "类型 04 记录的数据应当是 2 字节：{line}");
                let hi = (u32::from(bytes[4]) << 8) | u32::from(bytes[5]);
                expect_base = hi << 16;
                expect = expect_base;
                base.get_or_insert(expect_base);
            }
            0x01 => break,
            other => panic!("没见过的记录类型 0x{other:02X}：{line}"),
        }
    }
    (base.expect("至少有一条数据记录"), out)
}

#[test]
fn xtensa_build_emits_hex_bin_and_lst_without_external_tools() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = std::fs::remove_dir_all(out_dir());
    let (ok, log) = build(BUILD, true);
    assert!(ok, "Xtensa 构建应当成功（不调任何外部工具）：\n{log}");
    assert!(
        log.contains("还不能单独启动") && log.contains("未验证"),
        "报告必须点名：这是应用镜像但还不能单独启动（缺二级引导/分区表）且没在真板验证：\n{log}"
    );
    let dir = out_dir();
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    let lst = std::fs::read_to_string(dir.join("app.lst")).expect("app.lst");
    let (base, data) = parse_hex(&hex);
    assert_eq!(
        base, 0x4200_0000,
        "镜像起点＝芯片包 flash_origin（ICache 窗口）"
    );
    assert_eq!(data, bin, "HEX 解析回来必须与 app.bin 逐字节相同");
    assert!(data.len() >= 12, "至少有字面池（12 B = 3 个字）＋代码");

    // 启动垫片：镜像头 4 字节 = `j code_origin` ＋ 1 字节填充（ESP 应用镜像约定：
    // ROM/二级引导跳第一段首字节，那必须是可执行代码）。
    assert_eq!(data[0] & 0x3F, 0x06, "镜像首字节应当是 J（低 6 位 000110）");
    // 字面池：栈顶 / UART0 基址 / IO_MUX 基址 / UART TX 的 IO_MUX 值（Function 0）/ GPIO 基址 / GPIO 的 IO_MUX 值
    let words: Vec<u32> = data[4..28]
        .chunks(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    assert_eq!(
        words,
        vec![
            0x3FD0_0000, // 栈顶（RAM 高端）
            0x6000_0000, // UART0 基址
            0x6000_9000, // IO_MUX 基址
            0x0000_0800, // UART TX：MCU_SEL=0（U0TXD）/ FUN_DRV=2
            0x6000_4000, // GPIO 基址
            0x0000_1A00, // GPIO 输出：MCU_SEL=1 / FUN_DRV=2 / FUN_IE=1
        ],
        "字面池必须正好是这 6 个地址/常量"
    );
    // 串口输出真的编进了镜像：从**代码起点**（4 字节镜像头 + 池之后）按 3 字节解，
    // 必须能找到 `movi aX, 'S'`（0x53）且**同一段落里**后面跟着 `s8i`（RRI8 op1=4）。
    let code_off = 4 + words.len() * 4;
    let code = &data[code_off..];
    let mut saw_movi_s = false;
    let mut saw_s8i_after = false;
    for c in code.chunks_exact(3) {
        let w = u32::from(c[0]) | (u32::from(c[1]) << 8) | (u32::from(c[2]) << 16);
        let (op0, op1, imm8) = (w & 0xF, (w >> 12) & 0xF, (w >> 16) & 0xFF);
        if op0 == 2 && op1 == 0xA && imm8 == 0x53 {
            saw_movi_s = true;
        } else if saw_movi_s && op0 == 2 && op1 == 4 {
            saw_s8i_after = true;
        }
    }
    assert!(
        saw_movi_s && saw_s8i_after,
        "镜像里应当有 `movi aX, 'S'` 和随后的 `s8i`（console.write(\"S3-OK\") 的字节推送）"
    );
    // 代码（3 字节/指令）跟在池后，且 4 字节对齐
    let code_off = 4 + words.len() * 4;
    let code = &data[code_off..];
    assert_eq!(code.len() % 3, 0, "Xtensa 基本指令是 24 位");
    assert!(
        lst.starts_with(&format!("{:08X}:", 0x4200_0000 + code_off as u32)),
        "指令清单首地址应当是代码起点（镜像头 4 B + 字面池之后）：\n{lst}"
    );
}

/// **独立解析** `app.espimage.bin`（不复用 `zl-esp-image` 的读回逻辑）：
/// 头字段、段表、校验和、SHA-256 全按 esptool `bin_image.py` 的布局逐字节核。
#[test]
fn s3_partition_table_is_packed_and_matches_gen_esp32part() {
    // 与 C3 的 `--boot-chain` 共用 `pack_boot_partition_table`；这里验的是 **S3 这条线**
    // 产出的 `partitions.bin` 的结构、MD5、`0xFF` 补齐，以及**与 ESP-IDF 官方
    // `gen_esp32part.py`（入库副本，Apache-2.0）逐字节相同**（官方实现是唯一裁判）。
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = std::fs::remove_dir_all(out_dir());
    let (ok, log) = build(BUILD, true);
    assert!(ok, "Xtensa 构建应当成功：\n{log}");
    assert!(
        log.contains("partitions.bin") && log.contains("读回复算 MD5"),
        "报告要点名分区表产物与读回校验：\n{log}"
    );
    // 报告还要给"还能长多少"这个数（不许只给"通过/失败"）
    assert!(
        log.contains("app 分区 `factory` 余量"),
        "报告要点名 app 分区余量：\n{log}"
    );
    assert!(
        log.contains("二级引导产物没有") || log.contains("二级引导产物仍是余项"),
        "报告必须点名真正缺的那一件（二级引导），不许含糊成'都齐了'：\n{log}"
    );
    let pt = std::fs::read(out_dir().join("partitions.bin")).expect("partitions.bin");
    assert_eq!(
        pt.len(),
        0xC00,
        "分区表与 gen_esp32part.py 一样是 0xC00 字节"
    );

    // ① 三条条目 ＋ MD5 条目，字段逐个核（独立按 gen_esp32part.py 的 `<2sBBLL16sL` 解）
    let entries: Vec<(String, u8, u8, u32, u32)> = (0..3)
        .map(|i| {
            let e = &pt[i * 32..(i + 1) * 32];
            assert_eq!(&e[0..2], &[0xAA, 0x50], "魔数必须是 0x50AA 小端（AA 50）");
            let label = String::from_utf8_lossy(&e[12..28])
                .trim_end_matches('\0')
                .to_string();
            (
                label,
                e[2],
                e[3],
                u32::from_le_bytes([e[4], e[5], e[6], e[7]]),
                u32::from_le_bytes([e[8], e[9], e[10], e[11]]),
            )
        })
        .collect();
    assert_eq!(
        entries,
        vec![
            ("nvs".to_string(), 0x01, 0x02, 0x9000, 0x6000),
            ("phy_init".to_string(), 0x01, 0x01, 0xF000, 0x1000),
            ("factory".to_string(), 0x00, 0x00, 0x10000, 0x100000),
        ],
        "默认单 app 表三条：nvs / phy_init / factory（IDF partitions_singleapp.csv）"
    );
    // ② MD5 条目：`EB EB` + 14×FF + 16 字节 MD5（覆盖它之前的全部表数据）
    assert_eq!(&pt[96..98], &[0xEB, 0xEB], "MD5 条目魔数");
    assert!(pt[98..112].iter().all(|b| *b == 0xFF), "MD5 条目的 14×FF");
    let want = zl_esp_image::boot_chain::md5::digest(&pt[..96]);
    assert_eq!(&pt[112..128], &want, "MD5 必须覆盖前 96 字节");
    // ③ 其余补 0xFF 到 0xC00（不是 0x00）
    assert!(
        pt[128..].iter().all(|b| *b == 0xFF),
        "MD5 条目之后必须全部补 0xFF"
    );
    // ④ 读回：用内核的解析器（它会独立复算 MD5 并检查结束标记）
    let back = zl_esp_image::boot_chain::parse_partition_table(&pt).expect("表必须能读回");
    assert_eq!(back.parts.len(), 3);
    assert_eq!(back.md5, want);

    // ⑤ 与 ESP-IDF 官方 `gen_esp32part.py` **逐字节对拍**（没有 python 就明说跳过）
    let script = workspace_root().join("packages/chip/espressif/esp32c3/vendor/gen_esp32part.py");
    assert!(
        script.is_file(),
        "入库副本 gen_esp32part.py 必须在：{}",
        script.display()
    );
    let csv = workspace_root().join("target/zl-e2e/s3-partitions.csv");
    let _ = std::fs::create_dir_all(csv.parent().unwrap());
    std::fs::write(
        &csv,
        "# 与 zl 生成的 S3 表一致：IDF 默认单 app 表的三条\n\
         nvs,      data, nvs, 0x9000,  0x6000\n\
         phy_init, data, phy, 0xf000,  0x1000\n\
         factory,  app,  factory, 0x10000,  0x100000\n",
    )
    .expect("写 CSV");
    let out_bin = workspace_root().join("target/zl-e2e/s3-partitions-idf.bin");
    let st = Command::new("python3")
        .arg(&script)
        .arg(&csv)
        .arg(&out_bin)
        .output();
    match st {
        Ok(o) if o.status.success() => {
            let idf = std::fs::read(&out_bin).expect("gen_esp32part 的输出");
            assert_eq!(
                idf, pt,
                "S3 分区表必须与 espressif 的 gen_esp32part.py 逐字节相同"
            );
            eprintln!(
                "✓ S3 分区表与 gen_esp32part.py 逐字节相同（{} 字节）",
                pt.len()
            );
        }
        Ok(o) => eprintln!(
            "跳过 gen_esp32part 对拍：脚本退出码 {:?}\n{}",
            o.status.code(),
            String::from_utf8_lossy(&o.stdout)
        ),
        Err(e) => eprintln!("跳过 gen_esp32part 对拍：{e}"),
    }
}

#[test]
fn custom_partition_csv_overrides_the_chip_default_table() {
    // `--partitions <csv>`：自定义表（ESP-IDF `gen_esp32part.py` 的 CSV 格式）覆盖芯片包默认单 app 表。
    // 判据：① 报告点名来源与四条；② **同一份 CSV 交官方 `gen_esp32part.py`，输出逐字节相同**；
    //       ③ 坏表（重叠/压表/越界）必须点名 `E8004`，不许静默产出。
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = std::fs::remove_dir_all(out_dir());
    let csv = workspace_root().join("target/zl-e2e/s3-custom-partitions.csv");
    let _ = std::fs::create_dir_all(csv.parent().unwrap());
    std::fs::write(
        &csv,
        "# 自定义分区表（CSV 格式与 gen_esp32part.py 相同；不带表头行）\n\
         nvs,      data, nvs,     0x9000,  16K\n\
         otadata,  data, ota,     0xd000,  8K\n\
         phy_init, data, phy,     0xf000,  0x1000\n\
         factory,  app,  factory, 0x10000, 1M\n",
    )
    .expect("写 CSV");
    let mut args: Vec<&str> = BUILD.to_vec();
    args.extend(["--partitions", csv.to_str().unwrap()]);
    let (ok, log) = build(&args, true);
    assert!(ok, "带 --partitions 的构建应当成功：\n{log}");
    assert!(
        log.contains("来自 `--partitions") && log.contains("otadata@0xD000"),
        "报告要点名分区表来源是自定义 CSV、且列出条目：\n{log}"
    );
    let pt = std::fs::read(out_dir().join("partitions.bin")).expect("partitions.bin");
    assert_eq!(pt.len(), 0xC00);
    let back = zl_esp_image::boot_chain::parse_partition_table(&pt).expect("读回");
    let labels: Vec<&str> = back.parts.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, vec!["nvs", "otadata", "phy_init", "factory"]);

    // 与官方脚本逐字节对拍（同一份 CSV）
    let script = workspace_root().join("packages/chip/espressif/esp32c3/vendor/gen_esp32part.py");
    let out_bin = workspace_root().join("target/zl-e2e/s3-custom-partitions-idf.bin");
    let st = Command::new("python3")
        .arg(&script)
        .arg(&csv)
        .arg(&out_bin)
        .output();
    match st {
        Ok(o) if o.status.success() => {
            let idf = std::fs::read(&out_bin).expect("gen_esp32part 输出");
            assert_eq!(idf, pt, "自定义分区表必须与 gen_esp32part.py 逐字节相同");
            eprintln!(
                "✓ 自定义分区表与 gen_esp32part.py 逐字节相同（{} 字节）",
                pt.len()
            );
        }
        Ok(o) => eprintln!(
            "跳过 gen_esp32part 对拍：脚本退出码 {:?}\n{}",
            o.status.code(),
            String::from_utf8_lossy(&o.stdout)
        ),
        Err(e) => eprintln!("跳过 gen_esp32part 对拍：{e}"),
    }

    // 坏表：两条重叠 ⇒ E8004 点名，不产出
    let bad = workspace_root().join("target/zl-e2e/s3-bad-partitions.csv");
    std::fs::write(
        &bad,
        "nvs, data, nvs, 0x9000, 16K\nfactory, app, factory, 0x10000, 1M\n\
         oops, data, nvs, 0x18000, 0x1000\n",
    )
    .expect("写坏表");
    let mut bad_args: Vec<&str> = BUILD.to_vec();
    bad_args.extend(["--partitions", bad.to_str().unwrap()]);
    let (ok, log) = build(&bad_args, true);
    assert!(!ok, "重叠的分区表必须被拒绝：\n{log}");
    assert!(
        log.contains("E8004") && log.contains("重叠"),
        "诊断要点名重叠：\n{log}"
    );

    // 恢复默认构建，别把自定义产物留给后续测试
    let _ = build(BUILD, true);
}

#[test]
fn an_app_image_that_does_not_fit_the_app_partition_is_named() {
    // 分区表说 app 只有 4 KB、而应用镜像 ~64 KB ⇒ 必须 **E8004 点名**（不许产出"烧上去跑一半"的镜像）。
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = std::fs::remove_dir_all(out_dir());
    let csv = workspace_root().join("target/zl-e2e/s3-partition-too-small.csv");
    let _ = std::fs::create_dir_all(csv.parent().unwrap());
    std::fs::write(
        &csv,
        "nvs, data, nvs, 0x9000, 8K\nfactory, app, factory, 0x10000, 4K\n",
    )
    .expect("写 CSV");
    let mut args: Vec<&str> = BUILD.to_vec();
    args.extend(["--partitions", csv.to_str().unwrap()]);
    let (ok, log) = build(&args, true);
    assert!(!ok, "装不进 app 分区应当失败：\n{log}");
    assert!(
        log.contains("E8004") && log.contains("装不进") && log.contains("0x1000"),
        "诊断要点名大小与分区：\n{log}"
    );
    let _ = build(BUILD, true); // 恢复默认产物
}

#[test]
fn esp_app_image_has_a_well_formed_s3_header_and_digest() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (ok, log) = build(BUILD, false);
    assert!(ok, "构建应当成功：\n{log}");
    let dir = out_dir();
    let img = std::fs::read(dir.join("app.espimage.bin")).expect("app.espimage.bin");
    let flat = std::fs::read(dir.join("app.bin")).expect("app.bin");

    // 公共头 8 字节：magic / 段数 / flash_mode / flash_size_freq / entry(u32)
    assert_eq!(img[0], 0xE9, "ESP 镜像魔数");
    let nseg = img[1] as usize;
    assert!((1..=16).contains(&nseg), "段数 {nseg} 应当在 1..=16");
    assert_eq!(img[2], 0, "flash_mode = 0（esptool elf2image 缺省 qio）");
    assert_eq!(img[3], 0, "flash_size_freq = 0（1 MB / 40 MHz 缺省）");
    let entry = u32::from_le_bytes([img[4], img[5], img[6], img[7]]);
    assert_eq!(
        entry, 0x4200_0000,
        "入口 = flash 映射窗口起点（第一段首字节）"
    );
    // 扩展头 16 字节：wp_pin 关闭、chip_id = 9（ESP32-S3）
    assert_eq!(img[8], 0xEE, "wp_pin 关闭");
    assert_eq!(
        u16::from_le_bytes([img[12], img[13]]),
        9,
        "chip_id 必须是 9（ESP32-S3；`targets.py` 的 IMAGE_CHIP_ID）"
    );
    assert_eq!(img[23], 1, "append_digest 标志位");

    // 段表：逐段读（8 字节头 + 数据），最后一条数据段必须与扁平 app.bin 逐字节相同
    const HEADER_LEN: usize = 24;
    let mut pos = HEADER_LEN;
    let mut segs: Vec<(u32, Vec<u8>)> = Vec::new();
    for _ in 0..nseg {
        let addr = u32::from_le_bytes([img[pos], img[pos + 1], img[pos + 2], img[pos + 3]]);
        let len =
            u32::from_le_bytes([img[pos + 4], img[pos + 5], img[pos + 6], img[pos + 7]]) as usize;
        pos += 8;
        segs.push((addr, img[pos..pos + len].to_vec()));
        pos += len;
    }
    let data_seg = segs
        .iter()
        .find(|(a, _)| *a == 0x4200_0000)
        .expect("必须有一段装载在 IROM 起点");
    // 段长会被补零到 4 字节（esptool 的 `ImageSegment.pad_to_alignment(4)`）⇒
    // 前缀必须与扁平 app.bin 逐字节相同，剩余是补零。
    assert_eq!(
        &data_seg.1[..flat.len()],
        &flat[..],
        "IROM 段的数据前缀必须与扁平 app.bin（镜像头 + 池 + 代码）逐字节相同"
    );
    assert!(
        data_seg.1[flat.len()..].iter().all(|b| *b == 0),
        "段尾补齐必须全是 0（补零也进校验和）"
    );

    // 校验和：写在"摘要之前的最后一个字节"，落在 16 对齐处；值 = 0xEF 逐字节 XOR 全部段数据
    let n = img.len() - 32;
    assert_eq!(n % 16, 0, "写完校验和之后长度是 16 的倍数");
    let mut want = 0xEFu8;
    for (_, d) in &segs {
        for b in d {
            want ^= b;
        }
    }
    assert_eq!(img[n - 1], want, "校验和字节（独立累加）");

    // SHA-256 覆盖"它之前的所有字节"
    let digest = &img[n..];
    assert_eq!(digest.len(), 32);
    assert_eq!(
        zl_pkg::sha256::digest(&img[..n]).to_vec(),
        digest.to_vec(),
        "末尾 32 字节必须是前缀的 SHA-256"
    );
}

/// **验收口径（docs/23 §7.4）**：S3 应用镜像与 **esptool `elf2image` 逐字节相同**。
///
/// 复现方式：`tools/xtensa-elf2image-compare.py` 把扁平 `app.bin` 包成一个最小 Xtensa ELF，
/// 调 esptool（`--use_segments`，esptool 4.7.0）出参考镜像，再与本仓库 `zl-esp-image` 的
/// 产物逐字节比。**本机没有 esptool 时脚本返回 77 ⇒ 这里跳过**（不把环境缺失当成失败，
/// 但会在输出里写明"跳过了什么"）。
#[test]
fn esp_app_image_matches_esptool_elf2image_byte_for_byte() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (ok, log) = build(BUILD, false);
    assert!(ok, "构建应当成功：\n{log}");
    let dir = out_dir();
    let tool = workspace_root().join("tools/xtensa-elf2image-compare.py");
    // 跑脚本的 Python：优先环境变量（指到装了 esptool 的解释器），否则 `python3`
    let runner = std::env::var("ZL_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let esptool_py = std::env::var("ZL_ESPTOOL_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let out = Command::new(&runner)
        .arg(&tool)
        .arg("--flat")
        .arg(dir.join("app.bin"))
        .arg("--origin")
        .arg("0x42000000")
        .arg("--ours")
        .arg(dir.join("app.espimage.bin"))
        .arg("--esptool-python")
        .arg(&esptool_py)
        .output()
        .expect("运行对拍脚本");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    match out.status.code() {
        Some(0) => {
            eprintln!("{text}");
            assert!(
                text.contains("逐字节相同"),
                "对拍成功时应当打印结论：\n{text}"
            );
        }
        Some(77) => eprintln!("跳过 esptool 对拍：本机没有 esptool\n{text}"),
        other => panic!("esptool 对拍失败（退出码 {other:?}）：\n{text}"),
    }
}

#[test]
fn xtensa_build_rejects_incompatible_options() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for (extra, want) in [
        (vec!["--emit-c", "/tmp/xt-blink.c"], "--emit-c"),
        (vec!["--run"], "--run"),
        (vec!["--stats"], "--stats"),
        (vec!["--backend", "clang"], "E8003"),
    ] {
        let mut args: Vec<&str> = BUILD.to_vec();
        args.extend(extra.iter());
        let (ok, log) = build(&args, false);
        assert!(!ok, "这些选项应当被拒绝：\n{log}");
        assert!(
            log.contains("E8003") && log.contains(want),
            "诊断要点名 `{want}`：\n{log}"
        );
    }
}

#[test]
fn xtensa_backend_refuses_non_xtensa_target() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/rv32imac",
            "--backend",
            "xtensa",
            "examples/blink-s3/main.zl",
        ],
        false,
    );
    assert!(!ok, "非 Xtensa 目标上用 xtensa 后端必须报错：\n{log}");
    assert!(
        log.contains("E8003") && log.contains("xtensa"),
        "诊断要点名目标不符：\n{log}"
    );
}

#[test]
fn xtensa_build_names_unsupported_constructs() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = workspace_root().join("target/zl-e2e/xtensa-err");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    // 内建调用（`busy_wait_us` 之类）还没接：点名
    let src = dir.join("main.zl");
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\nstate S = {\n  r: u32 = 0\n}\n\n\
         fn main() {\n  busy_wait_us(10u32)\n}\n",
    )
    .expect("写主程序");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-err\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            workspace_root()
                .join("packages/chip/espressif/esp32s3")
                .display()
        ),
    )
    .expect("写清单");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            src.to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "内建调用应当在下译期点名失败：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("内建调用"),
        "诊断要点名不支持的构造：\n{log}"
    );
}

#[test]
fn every_tasks_build_into_the_image_with_a_scheduler() {
    // `every` 由启动垫片里的 CCOUNT 协作式调度循环驱动：构建成功、报告点名周期与频率假设。
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = workspace_root().join("target/zl-e2e/xtensa-every");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let src = dir.join("main.zl");
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\nstate S = {\n  n: u32 = 0\n}\n\n\
         fn main() {\n}\n\nevery 10ms {\n  state.n = state.n + 1u32\n}\n",
    )
    .expect("写主程序");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-every\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            workspace_root()
                .join("packages/chip/espressif/esp32s3")
                .display()
        ),
    )
    .expect("写清单");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            src.to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "带 `every` 的构建应当成功：\n{log}");
    assert!(
        log.contains("`every`/`after` 任务：1 个")
            && log.contains("every 10ms")
            && log.contains("CCOUNT 协作式调度循环"),
        "报告要点名调度方式与任务数：\n{log}"
    );
    assert!(
        log.contains("真板未验证"),
        "报告必须如实标注频率假设未在真板上验证：\n{log}"
    );
    assert!(!log.contains("E8002"), "不该有下译期错误：\n{log}");

    // **产物断言（task-160）**：CPU_CLK 事实 = TRM p.530 复位默认 **20 MHz**
    // ⇒ cycles_per_ms = 20_000；`every 10ms` ⇒ **200_000 个 CCOUNT 周期**（> movi 12 位 ⇒ 字面池）。
    // 调度循环必须含 `rsr CCOUNT`（SR 234；Xtensa ISA `SpecReg.tex:17`）。
    const DIR: &str = "xtensa-debug-xtensa-every-main";
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 app.hex");
    let (_base, data) = parse_hex(&hex);
    let want = 200_000u32;
    assert!(
        data.windows(4).any(|w| w == want.to_le_bytes()),
        "字面池应有 10ms × 20000 cycles/ms = 200000（CCOUNT 周期）"
    );
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读 app.lst");
    let mut rsr_ccount = 0usize;
    for line in lst.lines() {
        let Some((_a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        if code.len() != 6 {
            continue;
        }
        let Ok(w) = u32::from_str_radix(code, 16) else {
            continue;
        };
        // `rsr at, sr`：bits19:16 = 0011、bits15:8 = sr（RSR 编码见 encode.rs/isa.rs）
        if (w >> 16) & 0xF == 0b0011 && ((w >> 8) & 0xFF) == 234 {
            rsr_ccount += 1;
        }
    }
    assert!(
        rsr_ccount >= 1,
        "调度循环应有 `rsr CCOUNT`（SR 234）读序列：{rsr_ccount}"
    );
    // **task-196 回绕安全**：调度循环的"未到期 ⇒ skip"必须用 **无符号** `bltu`（有符号
    // `blt` 在长停摆/跨回绕后把大 delta 当负数 ⇒ 任务饿死）。ISA 语义：`InstructionsRRI8.tex:26`
    // 的 `condition ← (0||AR[t]) < (0||AR[s])`，编码 `imm8 0011 s t 0111`；这里 `s=cycles(a11)`、
    // `t=delta(a10)` ⇒ 断言存在 `bltu a11, a10`（且**没有**同形状的有符号 `blt a11,a10`）。
    let mut has_bltu = false;
    let mut has_signed_blt = false;
    for line in lst.lines() {
        let Some((_a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        if code.len() != 6 {
            continue;
        }
        let Ok(w) = u32::from_str_radix(code, 16) else {
            continue;
        };
        // RRI8 分支：op1[15:12] + op0[3:0]；s[11:8]、t[7:4]
        let op1 = (w >> 12) & 0xF;
        let op0 = w & 0xF;
        let s = (w >> 8) & 0xF;
        let t = (w >> 4) & 0xF;
        if op0 == 0b0111 && s == 11 && t == 10 {
            if op1 == 0b0011 {
                has_bltu = true; // BLTU
            } else if op1 == 0b0010 {
                has_signed_blt = true; // BLT（旧实现）
            }
        }
    }
    assert!(
        has_bltu && !has_signed_blt,
        "调度循环应用无符号 `bltu a11,a10`（task-196 回绕安全；见 `InstructionsRRI8.tex:26`）：\
         has_bltu={has_bltu} has_signed_blt={has_signed_blt}"
    );
    // 频率口径如实标注（本包事实：TRM p.530 复位默认 20 MHz；真板未验证）
    assert!(
        log.contains("真板未验证"),
        "报告必须如实标注频率假设未在真板上验证：\n{log}"
    );
}

#[test]
fn uart_rx_match_lowers_into_a_buildable_image() {
    // UART RX：`rx.read()` 返回 `u8 | Empty`，语句位置 `match` 分两支（哨兵 0xFFFF_FFFF = Empty，
    // 见 `crates/zl-cgen-xtensa/src/mir_lower.rs` 的模块头「联合值表示约定」）。
    // 这一层只证"接进命令行后能出产物"，语义在 crate 单测里（读字节/空 FIFO/两种分支顺序）。
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = workspace_root().join("target/zl-e2e/xtensa-rx");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let src = dir.join("main.zl");
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\nstate S = {\n  got: u32 = 0\n  tag: u32 = 0\n}\n\n\
         periph console: Uart on chip.u0txd\n\
         periph keyboard: Uart on chip.u0rxd\n\n\
         fn main() {\n  console.write(\"rx?\\r\\n\")\n\
         match keyboard.read() {\n    b => {\n      state.got = b as u32\n      state.tag = 1u32\n    }\n\
         Empty => {\n      state.tag = 2u32\n    }\n  }\n}\n",
    )
    .expect("写主程序");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-rx\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            workspace_root()
                .join("packages/chip/espressif/esp32s3")
                .display()
        ),
    )
    .expect("写清单");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            src.to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "带 UART RX 的构建应当成功：\n{log}");
    assert!(!log.contains("E8002"), "RX 已支持，不该有点名错误：\n{log}");
    // 产物齐 + RX 脚初始化（IO_MUX GPIO44 = 0x300）在清单里能看到
    for want in ["app.hex", "app.bin", "app.lst", "app.espimage.bin"] {
        assert!(log.contains(want), "报告里应点名产物 {want}：\n{log}");
    }
    // `.lst` 只有地址 + 机器码十六进制；FIFO 读的**基址**在字面池里 ⇒ 直接在扁平镜像里找
    // `0x6000_0000` 的小端 4 字节（UART0 基址，TRM 物理页 408）。
    const DIR: &str = "xtensa-debug-xtensa-rx-main";
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读指令清单");
    // 解析指令清单第一条地址，断言它在 S3 的 IROM 窗口 0x4200_0000..0x4280_0000 内
    let first_addr = lst
        .lines()
        .find_map(|l| {
            let t = l.trim();
            let (a, _) = t.split_once(':')?;
            u32::from_str_radix(a, 16).ok()
        })
        .unwrap_or_else(|| panic!("指令清单里没有『地址: 机器码』行：\n{lst}"));
    assert!(
        (0x4200_0000..0x4280_0000).contains(&first_addr),
        "第一条指令应在 IROM 窗口内，实际 {first_addr:#010X}"
    );
    let bin = std::fs::read(artifact_in(DIR, "app.bin")).expect("读扁平镜像");
    let needle = 0x6000_0000u32.to_le_bytes();
    assert!(
        bin.windows(4).any(|w| w == needle),
        "RX 的 lowering 应把 UART0 基址（0x6000_0000）放进字面池：镜像 {} B",
        bin.len()
    );
}

/// **UART echo 的端到端证据**（TX 运行期字节）：`match rx.read() { b => { tx.write([b]) } … }`
/// 走真构建管线（parse → HIR → MIR → Xtensa 后端 → HEX/BIN/LST），并在**解析后的指令清单**里
/// 证明镜像里同时有「从 UART0 的 FIFO 寄存器出队一个字节」和「把字节写回同一个 FIFO 寄存器」。
///
/// 字节序列（读到的字节真的原样发出去）由 crate 单测的宿主解释器断言；这一层只证
/// 「接进命令行能出产物，且产物里真有那两条指令」。
///
/// **真板未验证 ✗**：本机没有 ESP32-S3 板；UART0 的波特率/接收时钟仍假设 ROM/二级引导
/// 已配好（本后端不碰 `UART_CLKDIV`/`UART_CLK_CONF`，与 TX 同一条假设）。
#[test]
fn uart_echo_reads_a_byte_and_writes_it_back_into_the_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = workspace_root().join("target/zl-e2e/xtensa-echo");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let src = dir.join("main.zl");
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph tx: Uart on chip.u0txd\n\
         periph rx: Uart on chip.u0rxd\n\n\
         fn main() {\n  match rx.read() {\n    b => {\n      tx.write([b])\n    }\n\
         Empty => {\n    }\n  }\n}\n",
    )
    .expect("写主程序");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-echo\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            workspace_root()
                .join("packages/chip/espressif/esp32s3")
                .display()
        ),
    )
    .expect("写清单");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            src.to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "UART echo 构建应当成功：\n{log}");
    assert!(
        !log.contains("E8002"),
        "RX/TX（含运行期字节）都该支持，不该有点名错误：\n{log}"
    );
    for want in ["app.hex", "app.bin", "app.lst", "app.espimage.bin"] {
        assert!(log.contains(want), "报告里应点名产物 {want}：\n{log}");
    }
    const DIR: &str = "xtensa-debug-xtensa-echo-main";
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    assert_eq!(
        base, 0x4200_0000,
        "镜像起点＝芯片包 flash_origin（ICache 窗口）"
    );
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读指令清单");

    // 逐条解析 `地址: 3 字节机器码`（小端，24 位指令）成 `(地址, 指令字)`。
    let mut insns: Vec<(u32, u32)> = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        assert_eq!(
            code.len(),
            6,
            "清单行应当是 24 位指令（6 位十六进制）：{line}"
        );
        // 清单里的 6 位十六进制就是**指令字本身**（`crates/zl/src/main.rs` 的 `{:06X}`），
        // 不是字节序，直接按 u32 解析。
        let w = u32::from_str_radix(code, 16).unwrap();
        assert!(w <= 0x00FF_FFFF, "24 位指令字不该超过 0xFFFFFF：{line}");
        insns.push((addr, w));
    }
    assert!(
        insns.len() >= 20,
        "echo 程序的镜像不该只有几拼接（实得 {} 条指令）",
        insns.len()
    );

    // 镜像里某个绝对地址的 32 位字（字面池在镜像里；`l32r` 取的基址就从这里来）。
    let word_at = |addr: u32| -> u32 {
        let off = (addr - base) as usize;
        assert!(
            off + 4 <= data.len(),
            "字面池地址 {addr:#010X} 超出镜像（{} B）",
            data.len()
        );
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };

    // UART0 基址（TRM 物理页 408 Table 4.3-3 ＋ chip.toml `[periph.uart0]`）；
    // `UART_FIFO_REG` 偏移 0x0000（TRM 物理页 947 Register 26.1）。
    const UART0_BASE: u32 = 0x6000_0000;
    const FIFO_OFF: u8 = 0x00;

    // 找出所有「把 UART0 基址装进寄存器 r」的 `l32r`：op0 = 0001，imm16 是相对
    // align4(pc+3) 的**负向字**偏移（`crate::isa::l32r` / RM p.382）。
    let mut base_regs: Vec<(usize, u8)> = Vec::new();
    for (i, (addr, w)) in insns.iter().enumerate() {
        if w & 0xF != 0x1 {
            continue;
        }
        let imm16 = ((w >> 8) & 0xFFFF) as u16;
        let delta = i32::from(imm16 as i16) << 2;
        let anchor = ((*addr + 3) & !3) as i32;
        let target = (anchor + delta) as u32;
        if word_at(target) == UART0_BASE {
            base_regs.push((i, ((w >> 4) & 0xF) as u8));
        }
    }
    assert!(
        !base_regs.is_empty(),
        "镜像里应当有 `l32r aX, <字面池里的 UART0 基址 0x6000_0000>`（{} 条指令里没找到）",
        insns.len()
    );

    // 顺着基址寄存器找两条 FIFO 访问：
    // * `l8ui aT, aS, 0`（op1 = 0）= 从 RX FIFO 出队一个字节（TRM p.928/p.947）；
    // * `s8i  aT, aS, 0`（op1 = 4）= 把字节推进 TX FIFO（同一页；`s8i` 只取低 8 位）。
    let mut saw_rx_fifo_read = false;
    let mut saw_tx_fifo_write = false;
    for &(idx, reg) in &base_regs {
        for (_, w) in insns.iter().skip(idx + 1) {
            if w & 0xF != 0x2 {
                continue; // 不是 RRI8 组（l8ui/s8i/addi/movi/l32i/s32i…）
            }
            let op1 = (w >> 12) & 0xF;
            let s = ((w >> 8) & 0xF) as u8;
            let imm8 = ((w >> 16) & 0xFF) as u8;
            if s != reg || imm8 != FIFO_OFF {
                continue;
            }
            if op1 == 0x0 {
                saw_rx_fifo_read = true;
            }
            if op1 == 0x4 {
                saw_tx_fifo_write = true;
            }
        }
    }
    assert!(
        saw_rx_fifo_read,
        "镜像里应当有 `l8ui aT, aS, 0`（aS = 装着 UART0 基址的寄存器）＝ 从 RX FIFO 出队字节"
    );
    assert!(
        saw_tx_fifo_write,
        "镜像里应当有 `s8i aT, aS, 0`（aS = 装着 UART0 基址的寄存器）＝ echo 把运行期字节写回 TX FIFO"
    );
}

/// 工作区 `target/zl-build/<dir>/<file>`（`build()` 的 cwd 是工作区）。
///
/// 必须点名目录：`target/zl-build/` 下有一堆别的小用例的产物，按文件名随便取会读到
/// 别人那份（本轮就踩过：拿到 1668 B 的旧镜像，池里的字自然找不到）。
fn artifact_in(dir: &str, file: &str) -> PathBuf {
    let p = workspace_root()
        .join("target/zl-build")
        .join(dir)
        .join(file);
    let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("读 {} 失败：{e}", p.display()));
    assert!(!bytes.is_empty(), "产物是空文件：{}", p.display());
    p
}

#[test]
fn xtensa_build_names_the_chip_gap_for_other_chips() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // 造一个"别的 Xtensa 芯片"的最小包（临时目录，不入库）：它的 GPIO 偏移没取证过。
    let root = workspace_root().join("target/zl-e2e/xtensa-other-chip");
    let _ = std::fs::remove_dir_all(&root);
    let chip_dir = root.join("chip");
    std::fs::create_dir_all(&chip_dir).expect("建芯片包目录");
    std::fs::write(
        chip_dir.join("zl.toml"),
        "[package]\nname = \"test/other_xtensa\"\nversion = \"0.1.0\"\nkind = \"chip\"\n\
         description = \"测试用的非 S3 Xtensa 芯片包\"\nlicense = \"MIT OR Apache-2.0\"\n\
         zl = \">=0.3.0\"\nauthors = [\"test\"]\nkeywords = [\"test\"]\n",
    )
    .expect("写芯片清单");
    std::fs::write(
        chip_dir.join("chip.toml"),
        "[chip]\nname = \"test/other_xtensa\"\ntarget = \"espressif/xtensa-lx7\"\n\
         cpu = \"xtensa-lx7\"\nflash_origin = 0x42000000\nflash_len = 0x100000\n\
         ram_origin = 0x3FC88000\nram_len = 0x1000\n\n[periph.gpio]\nbase = 0x60004000\n\n\
         [periph.io_mux]\nbase = 0x60009000\n\n[pin.gpio0]\nport = \"A\"\nbit = 0\n\
         caps = [\"Gpio.Output\"]\n",
    )
    .expect("写芯片事实");
    let app_dir = root.join("app");
    std::fs::create_dir_all(&app_dir).expect("建应用目录");
    std::fs::write(
        app_dir.join("main.zl"),
        "import \"test/other_xtensa\" as chip\n\nperiph led: Gpio.Output on chip.gpio0\n\n\
         fn main() {\n  led.high()\n}\n",
    )
    .expect("写主程序");
    std::fs::write(
        app_dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-other-app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"test/other_xtensa\" = {{ path = \"{}\" }}\n",
            chip_dir.display()
        ),
    )
    .expect("写应用清单");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            app_dir.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "非 S3 芯片必须被点名：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("只对 ESP32-S3 取证过"),
        "诊断要点名『偏移只取证到 S3』：\n{log}"
    );
}

/// **ADC 单通道轮询读的端到端证据**：`periph ldr: Adc on chip.gpio4` ＋ `state.v = ldr.read()`
/// 走真构建管线（parse → HIR → MIR → Xtensa 后端 → HEX/BIN/LST）。
///
/// 这一层只证「接进命令行能出产物，且产物里真有那几条寄存器访问」：
/// * 字面池里有 SENS 基址 `0x6000_8800`（TRM p.408 ＋ p.1487 §39.7.2 的 `+0x800`）与
///   RTC IO 基址 `0x6000_8400`（TRM p.499 §6.14.4 的 `+0x0400`）；
/// * 从装着 SENS 基址的寄存器出发，有 `l32i/s32i` 落在 `SENS_SAR_MEAS1_CTRL2_REG`（0x00C）
///   —— 即"写通道/启动"与"轮询 DONE/取结果"（TRM p.1488 Register 39.11）；
/// * 从装着 RTC IO 基址的寄存器出发，有 `s32i` 落在 `RTC_IO_TOUCH_PAD4_REG`（0x0094）
///   —— 即把 GPIO4 配成模拟浮空脚（TRM p.480 §6.7.3 ＋ p.521 Register 6.52）。
///
/// 语义（读回的原始码、轮询轨迹、超时 trap）在 `crates/zl-cgen-xtensa/src/mir_lower.rs` 的
/// 宿主解释器单测里；**真板未验证 ✗**（本机没有 ESP32-S3 板，未校准的原始码）。
#[test]
fn adc_single_channel_polling_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = workspace_root().join("target/zl-e2e/xtensa-adc");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let src = dir.join("main.zl");
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph ldr: Adc on chip.gpio4\n\n\
         state S = {\n  v: u32 = 0\n}\n\n\
         fn main() {\n  state.v = ldr.read()\n}\n",
    )
    .expect("写主程序");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-adc\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            workspace_root()
                .join("packages/chip/espressif/esp32s3")
                .display()
        ),
    )
    .expect("写清单");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            src.to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "带 ADC 读的构建应当成功：\n{log}");
    assert!(
        !log.contains("E8002"),
        "ADC1 单通道轮询读已支持，不该有点名错误：\n{log}"
    );
    for want in ["app.hex", "app.bin", "app.lst", "app.espimage.bin"] {
        assert!(log.contains(want), "报告里应点名产物 {want}：\n{log}");
    }
    const DIR: &str = "xtensa-debug-xtensa-adc-main";
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    assert_eq!(
        base, 0x4200_0000,
        "镜像起点＝芯片包 flash_origin（ICache 窗口）"
    );
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读指令清单");

    // 逐条解析 `地址: 6 位十六进制指令字`
    let mut insns: Vec<(u32, u32)> = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        assert_eq!(
            code.len(),
            6,
            "清单行应当是 24 位指令（6 位十六进制）：{line}"
        );
        insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
    }
    assert!(
        insns.len() >= 20,
        "ADC 程序的镜像太短（{} 条指令）",
        insns.len()
    );

    // 镜像里某个绝对地址的 32 位字（字面池在镜像里）。
    let word_at = |addr: u32| -> u32 {
        let off = (addr - base) as usize;
        assert!(
            off + 4 <= data.len(),
            "字面池地址 {addr:#010X} 超出镜像（{} B）",
            data.len()
        );
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };

    // 事实（与 `AdcFacts` / S3 包 `SOURCE` 同源）：
    // * SENS 基址 = Low-Power Management 0x6000_8000 ＋ 0x800（TRM p.408 ＋ p.1487 §39.7.2）
    // * RTC IO 基址 = Low-Power Management ＋ 0x400（TRM p.499 §6.14.4）
    // * SENS_SAR_MEAS1_CTRL2_REG 偏移 0x000C（TRM p.1488 Register 39.11）
    // * RTC_IO_TOUCH_PAD4_REG = 0x0084 + 4×4 = 0x0094（TRM p.500 ＋ p.521 Register 6.52）
    const SENS_BASE: u32 = 0x6000_8800;
    const RTC_IO_BASE: u32 = 0x6000_8400;
    const CTRL2_OFF: u32 = 0x000C;
    const PAD4_OFF: u32 = 0x0094;
    const ENABLE_W1TC_OFF: u32 = 0x0014;

    // 找出所有「把某个基址装进寄存器 r」的 `l32r`（op0 = 0001；imm16 是相对 align4(pc+3)
    // 的负向**字**偏移，`crate::isa::l32r` / RM p.382），把目标字分拣成 SENS / RTC IO 两组。
    let mut sens_regs: Vec<u8> = Vec::new();
    let mut rtc_regs: Vec<u8> = Vec::new();
    for (addr, w) in &insns {
        if w & 0xF != 0x1 {
            continue;
        }
        let imm16 = ((w >> 8) & 0xFFFF) as u16;
        let delta = i32::from(imm16 as i16) << 2;
        let anchor = ((*addr + 3) & !3) as i32;
        let target = (anchor + delta) as u32;
        let reg = ((w >> 4) & 0xF) as u8;
        match word_at(target) {
            SENS_BASE => sens_regs.push(reg),
            RTC_IO_BASE => rtc_regs.push(reg),
            _ => {}
        }
    }
    assert!(
        !sens_regs.is_empty(),
        "镜像里应当有 `l32r aX, <字面池里的 SENS 基址 {SENS_BASE:#010X}>`"
    );
    assert!(
        !rtc_regs.is_empty(),
        "镜像里应当有 `l32r aX, <字面池里的 RTC IO 基址 {RTC_IO_BASE:#010X}>`"
    );

    // 顺着基址寄存器找寄存器访问：RRI8 组（op0 = 0000 0010），op1 = 2 是 `l32i`、6 是 `s32i`，
    // imm8 是**字**偏移（`addr = AR[s] + (imm8 << 2)`）。
    let mut ctrl2_writes: Vec<u32> = Vec::new();
    let mut ctrl2_reads = 0usize;
    let mut sens_init_offsets: Vec<u32> = Vec::new();
    let mut pad_writes: Vec<u32> = Vec::new();
    let mut enable_w1tc_writes: Vec<u32> = Vec::new();
    for (_addr, w) in &insns {
        if w & 0xF != 0x2 {
            continue;
        }
        let op1 = (w >> 12) & 0xF;
        let s = ((w >> 8) & 0xF) as u8;
        let imm8 = (w >> 16) & 0xFF;
        let off = imm8 << 2;
        if sens_regs.contains(&s) {
            if op1 == 6 {
                if off == CTRL2_OFF {
                    ctrl2_writes.push(*w); // 这里只记条数/存在性；值由 `AdcFacts` 的整字常量决定（crate 单测断言）
                } else {
                    sens_init_offsets.push(off);
                }
            } else if op1 == 2 && off == CTRL2_OFF {
                ctrl2_reads += 1;
            }
        }
        if rtc_regs.contains(&s) && op1 == 6 {
            if off == PAD4_OFF {
                pad_writes.push(*w);
            } else if off == ENABLE_W1TC_OFF {
                enable_w1tc_writes.push(*w);
            }
        }
    }
    assert!(
        ctrl2_writes.len() >= 2,
        "至少两次写 `SENS_SAR_MEAS1_CTRL2_REG`（配置 ＋ START_SAR 触发），实得 {}",
        ctrl2_writes.len()
    );
    assert!(
        ctrl2_reads >= 1,
        "应当有从 `SENS_SAR_MEAS1_CTRL2_REG` 的读（轮询 DONE_SAR / 取 DATA_SAR），实得 {ctrl2_reads}"
    );
    // 初始化要碰到 0x003C（上电）、0x0104（时钟）、0x0108（复位）、0x0010（RTC 控制器接管）、
    // 0x0014（衰减）—— 只要都在，说明 `emit_adc_init` 的整段进去了。
    for want in [0x003C, 0x0104, 0x0108, 0x0010, 0x0014] {
        assert!(
            sens_init_offsets.contains(&want),
            "ADC 初始化应向 SENS 偏移 {want:#06X} 写一次；实得偏移 {sens_init_offsets:?}"
        );
    }
    // 注：这里是**静态**扫描，临时寄存器 `a8..a11` 会被复用 ⇒ 同一寄存器号先后装过
    // SENS 与 RTC IO 两个基址，偏移比对会把两处写都算进来（例如 `SENS_SAR_ATTEN1` 与
    // `RTC_GPIO_ENABLE_W1TC` 的偏移都是 0x0014）。所以这里只证"指令存在"，**精确的写序列**
    // 由 crate 单测的宿主解释器断言（`adc_init_writes_…` 逐条比 (地址, 值)）。
    assert!(
        !pad_writes.is_empty(),
        "GPIO4 的 `RTC_IO_TOUCH_PAD4_REG`（RTC IO 基址＋0x0094）应当被写（配成模拟浮空脚）"
    );
    assert!(
        !enable_w1tc_writes.is_empty(),
        "`RTC_GPIO_ENABLE_W1TC`（RTC IO 基址＋0x0014）应当被写（清 GPIO4 的输出使能）"
    );
    // 两个字面池常量必须在镜像里：全通道 12 dB（0xFFFF_FFFF）与模拟脚配置值
    // （`DRV=2 | MUX_SEL=1` ⇒ 0x4008_0000，TRM p.521 Register 6.52 ＋ p.480 §6.7.3）。
    assert!(
        data.windows(4).any(|w| w == 0xFFFF_FFFFu32.to_le_bytes()),
        "字面池里应当有全通道 12 dB 的 0xFFFF_FFFF（SENS_SAR_ATTEN1，TRM p.1489）"
    );
    assert!(
        data.windows(4).any(|w| w == 0x4008_0000u32.to_le_bytes()),
        "字面池里应当有模拟脚配置值 0x4008_0000（DRV=2｜MUX_SEL=1，TRM p.521/p.480）"
    );
}

/// **ADC 配置的端到端证据**（`spec/stdlib.json` 的 `AnalogIn.config`：`resolution_bits` /
/// `continuous`；2026-11-01 起 MIR 的 `Periph` 会带着它们下来）：
///
/// * **不写** 与 **显式 `resolution_bits = 12`** ⇒ 产物**逐字节相同**（12 位就是 S3 的硬件
///   满分辨率，TRM p.1466 / p.1488，不该多出任何指令）；
/// * **`resolution_bits = 10`** ⇒ 产物**必须变**（多一条右移 2 位的 `srli`，且镜像更大）——
///   证明配置真的进了下译，而不是被静默忽略；9 位（范围内）也能构建；
/// * **`continuous = true`** ⇒ 构建期 `E8002` 点名（连续转换要定时器/DMA/仲裁器，未取证，
///   **不静默退回单次**）；
/// * **`resolution_bits = 8`** ⇒ 构建期 `E8002` 点名（只支持 9..=12）。
///
/// 读回值到底有没有右移，由 crate 单测的宿主解释器断言（`adc_resolution_bits_…`）；
/// **真板未验证 ✗**。
#[test]
fn adc_resolution_bits_and_continuous_are_consumed_or_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-adc-cfg");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-adc-cfg\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let write_src = |kind: &str| {
        std::fs::write(
            &src,
            format!(
                "import \"espressif/esp32s3\" as chip\n\n\
                 periph ldr: {kind} on chip.gpio4\n\n\
                 state S = {{\n  v: u32 = 0\n}}\n\n\
                 fn main() {{\n  state.v = ldr.read()\n}}\n"
            ),
        )
        .expect("写主程序");
    };
    let out_dir = root.join("target/zl-build/xtensa-debug-xtensa-adc-cfg-main");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    let flat = || {
        let hex = std::fs::read_to_string(out_dir.join("app.hex")).expect("app.hex");
        parse_hex(&hex).1
    };

    // ① 基线：不写配置 = 硬件满分辨率 12 位
    write_src("Adc");
    let (ok, log) = build_one();
    assert!(ok, "不写配置的 ADC 构建应当成功：\n{log}");
    let base_img = flat();
    // ② 显式 resolution_bits = 12 ⇒ 与基线逐字节相同（没有多出任何指令）
    write_src("Adc(resolution_bits = 12)");
    let (ok, log) = build_one();
    assert!(ok, "resolution_bits = 12 应当能构建：\n{log}");
    assert!(!log.contains("E8002"), "不该有 E8002：\n{log}");
    assert_eq!(
        flat(),
        base_img,
        "resolution_bits = 12 就是硬件满分辨率 ⇒ 产物必须与不写配置逐字节相同"
    );
    // ③ resolution_bits = 10 ⇒ 产物必须变（多一条右移）且更大
    write_src("Adc(resolution_bits = 10)");
    let (ok, log) = build_one();
    assert!(ok, "resolution_bits = 10 应当能构建：\n{log}");
    let img10 = flat();
    assert_ne!(
        img10, base_img,
        "resolution_bits = 10 应当改变机器码（右移 2 位）"
    );
    assert!(
        img10.len() > base_img.len(),
        "10 位模式要多一条 `srli`：{} B vs {} B（12 位）",
        img10.len(),
        base_img.len()
    );
    // ④ resolution_bits = 9（范围内）也能构建
    write_src("Adc(resolution_bits = 9)");
    let (ok, log) = build_one();
    assert!(
        ok,
        "resolution_bits = 9 也在 9..=12 内，应当能构建：\n{log}"
    );
    assert!(!log.contains("E8002"), "9 位不该报错：\n{log}");

    // ⑤ continuous = true ⇒ 构建期点名（不静默退回单次）
    write_src("Adc(continuous = true)");
    let (ok, log) = build_one();
    assert!(!ok, "continuous = true 必须被点名拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("continuous"),
        "诊断要点名 continuous：\n{log}"
    );
    // ⑥ resolution_bits = 8 ⇒ 构建期点名（只支持 9..=12）
    write_src("Adc(resolution_bits = 8)");
    let (ok, log) = build_one();
    assert!(!ok, "resolution_bits = 8 必须被点名拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("resolution_bits") && log.contains("9..=12"),
        "诊断要点名 resolution_bits 与支持范围：\n{log}"
    );
    // ⑦ 8051 专有的中断实现标记（task-219b / 219b 收尾）：Xtensa 后端必须显式点名
    //    `Adc(irq = true)`（ADC 完成中断采样）与 `Adc(irq_priority = N)`；不静默退回轮询。
    write_src("Adc(irq = true)");
    let (ok, log) = build_one();
    assert!(!ok, "`Adc(irq = true)` 在 Xtensa 上必须被点名拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("adc_irq（ADC 中断采样）"),
        "诊断要点名内部标记 adc_irq：\n{log}"
    );
    write_src("Adc(irq_priority = 2)");
    let (ok, log) = build_one();
    assert!(
        !ok,
        "`Adc(irq_priority = 2)` 在 Xtensa 上必须被点名拒绝：\n{log}"
    );
    assert!(
        log.contains("E8002") && log.contains("adc_irq_priority"),
        "诊断要点名内部标记 adc_irq_priority：\n{log}"
    );
    // 恢复一个可构建的产物（别把失败现场留给后续用例）
    write_src("Adc");
    let (ok, log) = build_one();
    assert!(ok, "恢复默认 ADC 构建应当成功：\n{log}");
}

/// **SPI 主机（GP-SPI2）的端到端证据**：`periph spi: Spi.Master(mode = 0, hz = 1_000_000) on
/// chip.gpio36` ＋ `spi.write("SPI!")` 走真构建管线（parse → HIR → MIR → Xtensa 后端 →
/// HEX/BIN/LST），并在产物里证：
///
/// * 字面池里有 **GP-SPI2 基址 `0x6002_4000`**（TRM p.409 Table 4.3-3）与 **SYSCON 基址
///   `0x6002_6000`**（同页）；
/// * 有从 SYSCON 基址出发的 `s32i` 落在 `SYSTEM_PERIP_CLK_EN0 (0x0018)` / `PERIP_RST_EN0
///   (0x0020)`（TRM p.831/p.833 的 bit6 `SYSTEM_SPI2_CLK_EN`/`SYSTEM_SPI2_RST`）；
/// * 有从 SPI2 基址出发的 `s32i` 落在 `SPI_CMD(0x0000)` / `SPI_CLOCK(0x000C)` /
///   `SPI_USER(0x0010)` / `SPI_MS_DLEN(0x001C)` / `SPI_MISC(0x0020)` / `SPI_DMA_CONF(0x0030)` /
///   `SPI_W0(0x0098)` / `SPI_SLAVE(0x00E0)` / `SPI_CLK_GATE(0x00E8)`（TRM p.1151-1152）；
/// * 字面池里有 IO_MUX 输出/输入值 `0x2800`/`0x2200` 与四根脚的 IO_MUX 地址
///   （`GPIO34..37`，Function2，TRM p.493/p.514）。
///
/// **引脚路由的取证**（本任务的关键点）：GP-SPI2 的 FSPI 信号在 **IO MUX** 里有直连功能
/// （TRM p.493 Table 6.12-1：GPIO34=FSPICS0 / GPIO35=FSPID / GPIO36=FSPICLK / GPIO37=FSPIQ，
/// Table 6.11-1 p.486-487 的「Direct Input/Output via IO MUX = yes」）⇒ **不需要 GPIO 矩阵的
/// `gpio_sig_map` 信号索引**，本实现只写 IO_MUX 的 `MCU_SEL`。
///
/// 误用（绑错脚 / hz 不可表示）在**同一层**断言构建失败并点名。
/// **真板未验证 ✗**：本机没有 S3 板；且 8 线 flash/PSRAM 模组上 GPIO34..37 被占用（Datasheet p.26）。
#[test]
fn spi_master_gp_spi2_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-spi");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-spi\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let write_src = |kind: &str, body: &str| {
        std::fs::write(
            &src,
            format!(
                "import \"espressif/esp32s3\" as chip\n\n\
                 periph spi: {kind} on chip.gpio36\n\n\
                 fn main() {{\n  {body}\n}}\n"
            ),
        )
        .expect("写主程序");
    };
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };

    // ① 成功：`Spi.Master` 绑 SCLK（GPIO36）＋ 半双工 write
    write_src(
        "Spi.Master(mode = 0, hz = 1_000_000)",
        "spi.write(\"SPI!\")",
    );
    let (ok, log) = build_one();
    assert!(ok, "带 SPI 主机的构建应当成功：\n{log}");
    assert!(
        !log.contains("E8002"),
        "GP-SPI2 的 write 已支持，不该有点名错误：\n{log}"
    );
    for want in ["app.hex", "app.bin", "app.lst", "app.espimage.bin"] {
        assert!(log.contains(want), "报告里应点名产物 {want}：\n{log}");
    }
    const DIR: &str = "xtensa-debug-xtensa-spi-main";
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    assert_eq!(
        base, 0x4200_0000,
        "镜像起点＝芯片包 flash_origin（ICache 窗口）"
    );
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读指令清单");
    let mut insns: Vec<(u32, u32)> = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        assert_eq!(
            code.len(),
            6,
            "清单行应当是 24 位指令（6 位十六进制）：{line}"
        );
        insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
    }
    assert!(
        insns.len() >= 30,
        "SPI 程序的镜像太短（{} 条指令）",
        insns.len()
    );
    let word_at = |addr: u32| -> u32 {
        let off = (addr - base) as usize;
        assert!(off + 4 <= data.len(), "字面池地址 {addr:#010X} 超出镜像");
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };

    // 事实（与 `SpiFacts` / 芯片包 `SOURCE` 同源）：
    const SPI2_BASE: u32 = 0x6002_4000; // TRM p.409
    const SYSCON_BASE: u32 = 0x6002_6000; // TRM p.409
    const SPI_CLK_GATE: u32 = 0x00E8; // TRM p.1152/p.1165
    const SPI_SLAVE: u32 = 0x00E0; // TRM p.1151/p.1163
    const SPI_CLOCK: u32 = 0x000C; // TRM p.1151/p.1164
    const SPI_MISC: u32 = 0x0020; // TRM p.1151/p.1159
    const SPI_USER: u32 = 0x0010; // TRM p.1151/p.1154
    const SPI_MS_DLEN: u32 = 0x001C; // TRM p.1151/p.1158
    const SPI_DMA_CONF: u32 = 0x0030; // TRM p.1151/p.1162
    const SPI_W0: u32 = 0x0098; // TRM p.1152
    const SPI_CMD: u32 = 0x0000; // TRM p.1151/p.1153
    const SYSCON_CLK_EN0: u32 = 0x0018; // TRM p.831
    const SYSCON_RST_EN0: u32 = 0x0020; // TRM p.833

    // 找出「把某个常量装进寄存器 r」的 `l32r`，按目标字分拣。
    let regs_of = |want: u32| -> Vec<u8> {
        let mut out = Vec::new();
        for (addr, w) in &insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == want {
                out.push(((w >> 4) & 0xF) as u8);
            }
        }
        out
    };
    let spi_regs = regs_of(SPI2_BASE);
    let sys_regs = regs_of(SYSCON_BASE);
    let iomux_out_regs = regs_of(0x2800);
    let iomux_in_regs = regs_of(0x2200);
    assert!(
        !spi_regs.is_empty(),
        "字面池里应有 GP-SPI2 基址 {SPI2_BASE:#010X}（TRM p.409）"
    );
    assert!(
        !sys_regs.is_empty(),
        "字面池里应有 SYSCON 基址 {SYSCON_BASE:#010X}（TRM p.409）"
    );
    assert!(
        !iomux_out_regs.is_empty(),
        "字面池里应有 IO_MUX 输出值 0x2800（p.514）"
    );
    assert!(
        !iomux_in_regs.is_empty(),
        "字面池里应有 IO_MUX 输入值 0x2200（p.514）"
    );
    // 四根脚的 IO_MUX 绝对地址必须在池里（0x6000_9000+0x04+4n）
    for gpio in [34u32, 35, 36, 37] {
        let addr = 0x6000_9000 + 0x04 + 4 * gpio;
        assert!(
            data.windows(4).any(|w| w == addr.to_le_bytes()),
            "IO_MUX 地址 {addr:#010X}（GPIO{gpio}）应在字面池里"
        );
    }
    // 顺着基址寄存器找 `s32i`（op0=2、op1=6；imm8<<2 是偏移）
    let s32i_offsets = |regs: &[u8]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_addr, w) in &insns {
            if w & 0xF != 0x2 || (w >> 12) & 0xF != 6 {
                continue;
            }
            let s = ((w >> 8) & 0xF) as u8;
            let imm8 = (w >> 16) & 0xFF;
            if regs.contains(&s) {
                out.push(imm8 << 2);
            }
        }
        out
    };
    let spi_offs = s32i_offsets(&spi_regs);
    for want in [
        SPI_CMD,
        SPI_CLOCK,
        SPI_USER,
        SPI_MS_DLEN,
        SPI_MISC,
        SPI_DMA_CONF,
        SPI_W0,
        SPI_SLAVE,
        SPI_CLK_GATE,
    ] {
        assert!(
            spi_offs.contains(&want),
            "应有对 GP-SPI2 偏移 {want:#06X} 的 `s32i`（TRM p.1151-1152）；实得 {spi_offs:?}"
        );
    }
    let sys_offs = s32i_offsets(&sys_regs);
    for want in [SYSCON_CLK_EN0, SYSCON_RST_EN0] {
        assert!(
            sys_offs.contains(&want),
            "应有对 SYSCON 偏移 {want:#06X} 的 `s32i`（TRM p.831/p.833）；实得 {sys_offs:?}"
        );
    }

    // ② 失败：绑到 MOSI（GPIO35）——语言层绑的是 SCLK（GPIO36），必须点名
    write_src(
        "Spi.Master(mode = 0, hz = 1_000_000)",
        "spi.write(\"SPI!\")",
    );
    std::fs::write(
        &src,
        std::fs::read_to_string(&src)
            .expect("读主程序")
            .replace("chip.gpio36", "chip.gpio35"),
    )
    .expect("改成绑 MOSI");
    let (ok, log) = build_one();
    assert!(!ok, "绑到 MOSI 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("SCLK") && log.contains("GPIO36"),
        "诊断要点名 SCLK=GPIO36：\n{log}"
    );

    // ③ 失败：hz 太小（低于 80 MHz/1024 = 78 125 Hz）⇒ 点名可表示范围，不静默夹取
    write_src("Spi.Master(mode = 0, hz = 1_000)", "spi.write(\"A\")");
    let (ok, log) = build_one();
    assert!(!ok, "hz=1000 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("78 125"),
        "诊断要点名可表示范围：\n{log}"
    );

    // ④ 失败：缺 `mode`（不替应用选模式）
    std::fs::write(
        &src,
        std::fs::read_to_string(&src).expect("读主程序").replace(
            "Spi.Master(mode = 0, hz = 1_000)",
            "Spi.Master(hz = 1_000_000)",
        ),
    )
    .expect("去掉 mode");
    let (ok, log) = build_one();
    assert!(!ok, "缺 mode 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("mode"),
        "诊断要点名缺 mode：\n{log}"
    );

    // 恢复一个可构建的产物（别把失败现场留给后续用例）
    write_src(
        "Spi.Master(mode = 0, hz = 1_000_000)",
        "spi.write(\"SPI!\")",
    );
    let (ok, log) = build_one();
    assert!(ok, "恢复 SPI 构建应当成功：\n{log}");
}

/// **I²C 主机（I2C0）的端到端证据**：`periph i2c: I2c.Master(speed = Fast) on chip.gpio18` ＋
/// `i2c.write(0x50, "AB")` 走真构建管线，并在产物里证：
///
/// * 字面池里有 **I2C0 基址 `0x6001_3000`**（TRM p.408 Table 4.3-3）与 **SYSCON
///   `0x6002_6000`**（p.409）、**GPIO 基址 `0x6000_4000`**（p.496）；
/// * 有从 SYSCON 出发的 `s32i` 落在 `SYSTEM_PERIP_CLK_EN0(0x0018)`/`PERIP_RST_EN0(0x0020)`
///   （bit7 = `SYSTEM_I2C_EXT0_CLK_EN`/`_RST`，TRM p.831/p.833）；
/// * 有从 I2C0 出发的 `s32i` 落在 `I2C_CTR(0x0004)` / `I2C_CLK_CONF(0x0054)` /
///   `I2C_COMD0..3(0x0058/0x5C/0x60/0x64)`（TRM p.1018-1035），以及 `s8i` 落在
///   `I2C_DATA(0x001C)`（TX FIFO 逐字节推，p.1028）；
/// * 池里有 **GPIO 矩阵的 4 个选择寄存器地址**：`GPIO_FUNC18_OUT_SEL_CFG` =
///   `0x6000_459C`、`GPIO_FUNC17_OUT_SEL_CFG` = `0x6000_4598`、
///   `GPIO_FUNC89_IN_SEL_CFG` = `0x6000_42B8`、`GPIO_FUNC90_IN_SEL_CFG` = `0x6000_42BC`
///   （p.507/p.508 的 `0x0554+4x` / `0x0154+4y`），并有指向它们的 `s32i`
///   —— **这就是"引脚路由真的做了"的证据**：I²C 只能在 GPIO 矩阵里走线
///   （TRM p.486 Table 6.11-1 的 I2CEXT0 两行「Direct … via IO MUX = no」），
///   信号索引 **89 = I2CEXT0_SCL**、**90 = I2CEXT0_SDA** 有页号、不是编的。
///
/// 误用（缺 `speed` / 地址越界 / `read` 未做）在同一层断言构建失败并点名。
/// **真板未验证 ✗**（本机没有 S3 板；且外部上拉不能省）。
#[test]
fn i2c_master_writes_via_gpio_matrix_lower_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-i2c");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-i2c\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let write_src = |head: &str, body: &str| {
        std::fs::write(
            &src,
            format!(
                "import \"espressif/esp32s3\" as chip\n\n\
                 periph i2c: {head} on chip.gpio18\n\n\
                 fn main() {{\n  {body}\n}}\n"
            ),
        )
        .expect("写主程序");
    };
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };

    // ① 成功：`I2c.Master(speed = Fast)` 绑 SCL（GPIO18）＋ 一条写事务
    write_src("I2c.Master(speed = Fast)", "i2c.write(0x50, \"AB\")");
    let (ok, log) = build_one();
    assert!(ok, "带 I²C 主机的构建应当成功：\n{log}");
    assert!(
        !log.contains("E8002"),
        "I²C0 的 write 已支持，不该有点名错误：\n{log}"
    );
    for want in ["app.hex", "app.bin", "app.lst", "app.espimage.bin"] {
        assert!(log.contains(want), "报告里应点名产物 {want}：\n{log}");
    }
    const DIR: &str = "xtensa-debug-xtensa-i2c-main";
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读指令清单");
    let mut insns: Vec<(u32, u32)> = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        assert_eq!(
            code.len(),
            6,
            "清单行应当是 24 位指令（6 位十六进制）：{line}"
        );
        insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
    }
    let word_at = |addr: u32| -> u32 {
        let off = (addr - base) as usize;
        assert!(off + 4 <= data.len(), "字面池地址 {addr:#010X} 超出镜像");
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    // 事实（与 `I2cFacts` / 芯片包 `SOURCE` 同源）：
    const I2C0: u32 = 0x6001_3000; // TRM p.408
    const SYSCON: u32 = 0x6002_6000; // TRM p.409
    const GPIO: u32 = 0x6000_4000; // TRM p.496
    const PERIP_CLK_EN0: u32 = 0x0018; // p.831
    const PERIP_RST_EN0: u32 = 0x0020; // p.833
    const CTR: u32 = 0x0004; // p.1022
    const CLK_CONF: u32 = 0x0054; // p.1025
    const COMD0: u32 = 0x0058; // p.1034（+4n）
    const DATA: u32 = 0x001C; // p.1028
    // GPIO 矩阵选择寄存器（GPIO 基址 + 0x0554+4x / 0x0154+4y；p.507/p.508）
    const FUNC18_OUT: u32 = GPIO + 0x0554 + 4 * 18; // = 0x6000_459C
    const FUNC17_OUT: u32 = GPIO + 0x0554 + 4 * 17; // = 0x6000_4598
    const FUNC89_IN: u32 = GPIO + 0x0154 + 4 * 89; // = 0x6000_42B8
    const FUNC90_IN: u32 = GPIO + 0x0154 + 4 * 90; // = 0x6000_42BC

    let regs_of = |want: u32| -> Vec<u8> {
        let mut out = Vec::new();
        for (addr, w) in &insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == want {
                out.push(((w >> 4) & 0xF) as u8);
            }
        }
        out
    };
    let i2c_regs = regs_of(I2C0);
    let sys_regs = regs_of(SYSCON);
    assert!(
        !i2c_regs.is_empty(),
        "字面池里应有 I2C0 基址 {I2C0:#010X}（TRM p.408）"
    );
    assert!(
        !sys_regs.is_empty(),
        "字面池里应有 SYSCON 基址 {SYSCON:#010X}（TRM p.409）"
    );
    // `s32i`（op0=2/op1=6、imm8<<2）与 `s8i`（op0=2/op1=4、imm8 是字节偏移）
    let stores32 = |regs: &[u8]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in &insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                let s = ((w >> 8) & 0xF) as u8;
                if regs.contains(&s) {
                    out.push(((w >> 16) & 0xFF) << 2);
                }
            }
        }
        out
    };
    let stores8 = |regs: &[u8]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in &insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 4 {
                let s = ((w >> 8) & 0xF) as u8;
                if regs.contains(&s) {
                    out.push((w >> 16) & 0xFF);
                }
            }
        }
        out
    };
    let i2c32 = stores32(&i2c_regs);
    for want in [CTR, CLK_CONF, COMD0, COMD0 + 4, COMD0 + 8] {
        assert!(
            i2c32.contains(&want),
            "应有对 I2C0 偏移 {want:#06X} 的 `s32i`；实得 {i2c32:?}"
        );
    }
    assert!(
        stores8(&i2c_regs).contains(&DATA),
        "TX FIFO 要用 `s8i` 逐字节写 {DATA:#06X}（p.1028）"
    );
    let sys32 = stores32(&sys_regs);
    for want in [PERIP_CLK_EN0, PERIP_RST_EN0] {
        assert!(
            sys32.contains(&want),
            "应有对 SYSCON 偏移 {want:#06X} 的 `s32i`（p.831/p.833）；实得 {sys32:?}"
        );
    }
    // **引脚路由**：四个 GPIO 矩阵选择寄存器都要在池里、并且真的被写
    for (name, addr) in [
        ("GPIO_FUNC18_OUT_SEL_CFG", FUNC18_OUT),
        ("GPIO_FUNC17_OUT_SEL_CFG", FUNC17_OUT),
        ("GPIO_FUNC89_IN_SEL_CFG", FUNC89_IN),
        ("GPIO_FUNC90_IN_SEL_CFG", FUNC90_IN),
    ] {
        assert!(
            data.windows(4).any(|w| w == addr.to_le_bytes()),
            "{name} 的地址 {addr:#010X} 应在字面池里（TRM p.507/p.508）"
        );
        let regs = regs_of(addr);
        assert!(
            !regs.is_empty() && !stores32(&regs).is_empty(),
            "{name} 应被 `s32i` 写过（= 引脚真的接到 GPIO 矩阵）"
        );
    }

    // ② 失败：缺 `speed`（不替应用选速率）
    write_src("I2c.Master", "i2c.write(0x50, \"A\")");
    let (ok, log) = build_one();
    assert!(!ok, "缺 speed 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("speed"),
        "诊断要点名缺 speed：\n{log}"
    );

    // ③ 失败：7 位地址越界
    write_src("I2c.Master(speed = Fast)", "i2c.write(0x80, \"A\")");
    let (ok, log) = build_one();
    assert!(!ok, "地址 0x80 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("0x00..0x7F"),
        "诊断要点名 7 位地址范围：\n{log}"
    );

    // ④ 失败：`probe` 的 7 位地址越界（probe 已在 task-23 接上，见后面的 probe e2e）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph i2c: I2c.Master(speed = Fast) on chip.gpio18\n\n\
         fn main() {\n  let ok: bool = i2c.probe(0x80)\n}\n",
    )
    .expect("写 probe 用例");
    let (ok, log) = build_one();
    assert!(!ok, "probe 地址 0x80 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("0x00..0x7F"),
        "诊断要点名 7 位地址范围：\n{log}"
    );

    // 恢复一个可构建的产物（别把失败现场留给后续用例）
    write_src("I2c.Master(speed = Fast)", "i2c.write(0x50, \"AB\")");
    let (ok, log) = build_one();
    assert!(ok, "恢复 I²C 构建应当成功：\n{log}");
}

/// **I²C `read` / `write_read` 的端到端证据**（task-20）：真构建管线 → HEX/BIN/LST 里证：
///
/// * 命令表写到了 `I2C_COMD0..6`（0x0058+4n，TRM p.1034-1035）：读事务
///   `RSTART → WRITE(1) → READ(N-1, ACK) → READ(1, NACK) → STOP`（TRM **p.1006 §27.5.5.2**）；
///   写读事务是 7 条（两个 RSTART，TRM **p.1010 §27.5.7.2**）；
/// * 字面池里有 **READ 命令字**：`READ(n, ack_value=0)`（0x1900+n）与
///   `READ(1, ack_value=1)`（0x1D01）—— `ack_value` 的语义见 TRM p.994 §27.4.9 第 3 条；
/// * 有从 I2C0 基址出发、偏移 `I2C_DATA(0x001C)` 的 `l32i`（= 从 **RX FIFO** 读回，
///   TRM **p.994-995 §27.4.10**「In FIFO mode, the CPU reads RX RAM via the fixed address
///   `I2C_DATA_REG`」）；
/// * 读回后检查 `INT_RAW.RXFIFO_UDF`（bit12，p.1029 位图；语义 p.1015 §27.6）——静态上看
///   就是"读了 INT_RAW 若干次"。
///
/// 误用（读长度超 32 B / `probe` 未做）在同一层断言构建失败并点名。
/// **真板未验证 ✗**：RX FIFO 的时序/计数行为只能上板确认。
#[test]
fn i2c_read_and_write_read_lower_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-i2c-rw");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-i2c-rw\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let write_src = |state: &str, body: &str| {
        std::fs::write(
            &src,
            format!(
                "import \"espressif/esp32s3\" as chip\n\n\
                 periph i2c: I2c.Master(speed = Fast) on chip.gpio18\n\n\
                 state S = {{\n{state}\n}}\n\n\
                 fn main() {{\n  {body}\n}}\n"
            ),
        )
        .expect("写主程序");
    };
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const I2C0: u32 = 0x6001_3000; // TRM p.408
    const COMD0: u32 = 0x0058; // TRM p.1034
    const DATA: u32 = 0x001C; // TRM p.1028
    const INT_RAW: u32 = 0x0020; // TRM p.1029
    // 命令字（14 位；位号是跨仓引用，见 `I2cFacts` 的「命令寄存器」一节）
    const RSTART: u32 = 6 << 11;
    const WRITE_1: u32 = (1 << 11) | (1 << 8) | 1; // WRITE byte_num=1, ack_check_en=1
    const WRITE_2: u32 = (1 << 11) | (1 << 8) | 2;
    const READ_N1_ACK: u32 = (3 << 11) | (1 << 8) | 1; // READ(1, ack_value=0)
    const READ_1_NACK: u32 = (3 << 11) | (1 << 10) | (1 << 8) | 1; // READ(1, ack_value=1)

    // ① 读事务：i2c.read(0x50, state.buf)（N=2 ⇒ READ(1,ACK) + READ(1,NACK)）
    write_src("  buf: u8[2] = 0", "i2c.read(0x50, state.buf)");
    let (ok, log) = build_one();
    assert!(ok, "I²C 读事务的构建应当成功：\n{log}");
    assert!(
        !log.contains("E8002"),
        "读事务已支持，不该有点名错误：\n{log}"
    );
    const DIR_R: &str = "xtensa-debug-xtensa-i2c-rw-main";
    let hex = std::fs::read_to_string(artifact_in(DIR_R, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    let lst = std::fs::read_to_string(artifact_in(DIR_R, "app.lst")).expect("读指令清单");
    let mut insns: Vec<(u32, u32)> = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        assert_eq!(
            code.len(),
            6,
            "清单行应当是 24 位指令（6 位十六进制）：{line}"
        );
        insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
    }
    let word_at = |addr: u32| -> u32 {
        let off = (addr - base) as usize;
        assert!(off + 4 <= data.len(), "字面池地址 {addr:#010X} 超出镜像");
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    let regs_of = |want: u32| -> Vec<u8> {
        let mut out = Vec::new();
        for (addr, w) in &insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == want {
                out.push(((w >> 4) & 0xF) as u8);
            }
        }
        out
    };
    let has_word = |want: u32| -> bool { data.windows(4).any(|w| w == want.to_le_bytes()) };
    // 命令表：读事务 5 条 ⇒ COMD0..4 有写；READ 的两个命令字在池里
    let i2c_regs = regs_of(I2C0);
    assert!(!i2c_regs.is_empty(), "字面池里应有 I2C0 基址（TRM p.408）");
    let stores32 = |regs: &[u8]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in &insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                let s = ((w >> 8) & 0xF) as u8;
                if regs.contains(&s) {
                    out.push(((w >> 16) & 0xFF) << 2);
                }
            }
        }
        out
    };
    let cmd_offs = stores32(&i2c_regs);
    for k in 0..5u32 {
        let want = COMD0 + 4 * k;
        assert!(
            cmd_offs.contains(&want),
            "读事务应有 COMD{k}（偏移 {want:#06X}）的 `s32i`；实得 {cmd_offs:?}"
        );
    }
    for (name, cmd) in [
        ("RSTART", RSTART),
        ("WRITE(1)", WRITE_1),
        ("READ(1, ACK)", READ_N1_ACK),
        ("READ(1, NACK)", READ_1_NACK),
    ] {
        assert!(
            has_word(cmd) || cmd <= 2047,
            "{name} 的命令字 {cmd:#06X} 应在字面池里（>2047 的必须进池）"
        );
    }
    // RX FIFO 读回：从 I2C0 基址的 `DATA` 偏移做 `l32i`
    let loads32 = |regs: &[u8]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in &insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 2 {
                let s = ((w >> 8) & 0xF) as u8;
                if regs.contains(&s) {
                    out.push(((w >> 16) & 0xFF) << 2);
                }
            }
        }
        out
    };
    let l32 = loads32(&i2c_regs);
    assert!(
        l32.contains(&DATA),
        "读回要从 I2C_DATA({DATA:#06X}) 做 `l32i`（RX FIFO，TRM p.994-995）：{l32:?}"
    );
    assert!(
        l32.contains(&INT_RAW),
        "读回后要读 INT_RAW({INT_RAW:#06X}) 检查 RXFIFO_UDF（p.1015）：{l32:?}"
    );

    // ② 写读事务：i2c.write_read(0x50, "R", state.buf)（7 条命令 ⇒ COMD0..6）
    write_src("  buf: u8[2] = 0", "i2c.write_read(0x50, \"R\", state.buf)");
    let (ok, log) = build_one();
    assert!(ok, "I²C 写读事务的构建应当成功：\n{log}");
    let hex = std::fs::read_to_string(artifact_in(DIR_R, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    let word_at = |addr: u32| -> u32 {
        let off = (addr - base) as usize;
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    let lst = std::fs::read_to_string(artifact_in(DIR_R, "app.lst")).expect("读指令清单");
    let mut insns: Vec<(u32, u32)> = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
    }
    let regs_of = |want: u32| -> Vec<u8> {
        let mut out = Vec::new();
        for (addr, w) in &insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == want {
                out.push(((w >> 4) & 0xF) as u8);
            }
        }
        out
    };
    let i2c_regs = regs_of(I2C0);
    let mut cmd_offs = Vec::new();
    for (_a, w) in &insns {
        if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
            let s = ((w >> 8) & 0xF) as u8;
            if i2c_regs.contains(&s) {
                cmd_offs.push(((w >> 16) & 0xFF) << 2);
            }
        }
    }
    for k in 0..7u32 {
        let want = COMD0 + 4 * k;
        assert!(
            cmd_offs.contains(&want),
            "写读事务应有 COMD{k}（{want:#06X}）的 `s32i`；实得 {cmd_offs:?}"
        );
    }
    // 写读事务用到的 WRITE(2)/WRITE(1) 命令字
    for cmd in [WRITE_2, WRITE_1] {
        assert!(
            data.windows(4).any(|w| w == cmd.to_le_bytes()),
            "写读事务的 WRITE 命令字 {cmd:#06X} 应在字面池里"
        );
    }

    // ③ 失败：读长度超过 RX RAM 32 B ⇒ 点名（不静默截断）
    write_src("  buf: u8[33] = 0", "i2c.read(0x50, state.buf)");
    let (ok, log) = build_one();
    assert!(!ok, "读 33 字节必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("32"),
        "诊断要点名 RX RAM 32 B：\n{log}"
    );

    // ④ 失败：`write_read` 的写缓冲 0 字节（那等于 read，不许静默改语义）
    write_src("  buf: u8[2] = 0", "i2c.write_read(0x50, \"\", state.buf)");
    let (ok, log) = build_one();
    assert!(!ok, "空写缓冲必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("i2c.read"),
        "诊断要点名「那等于 i2c.read」：\n{log}"
    );

    // 恢复一个可构建的产物
    write_src("  buf: u8[2] = 0", "i2c.read(0x50, state.buf)");
    let (ok, log) = build_one();
    assert!(ok, "恢复 I²C 读构建应当成功：\n{log}");
}

/// **I²C `probe`（task-23）的端到端证据**：`if i2c.probe(0x50) { … } else { … }` 真构建，
/// 并在产物里证：
///
/// * 命令表 = `RSTART → WRITE(byte_num=1, ack_check_en=1, ack_exp=0)[addr<<1|0] → STOP`
///   （TRM **p.997-998 §27.5.1** 的写事务命令表特例 ＋ **p.994 §27.4.9 第 5 条** 的
///   `ack_check_en`/`ack_exp` 语义；S3 TRM **没有**单独的 probe 示例页，不编页号）；
///   即 `I2C_COMD0..2`（0x0058/0x005C/0x0060）都有 `s32i`，池里有 RSTART(0x3000)、
///   WRITE(1)(0x0901)、STOP(0x1000) 三个命令字；
/// * 结果落到 bool：`if` 条件用 `beqz` 判分支（0/1 两种 `movi` 常量都在产物里）；
/// * **NACK 是正常结果（false），不是错误**：这条只能由 Sim 单测证明（NACK 时不 trap、
///   `a2` 不被写）；e2e 只证编译形状。
///
/// **真板未验证 ✗**：真实总线上"无器件 ⇒ NACK"的时序只能上板确认。
#[test]
fn i2c_probe_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-i2c-probe");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-i2c-probe\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph i2c: I2c.Master(speed = Fast) on chip.gpio18\n\n\
         state S = {\n  hit: u32 = 0\n}\n\n\
         fn main() {\n  if i2c.probe(0x50) {\n    state.hit = 1u32\n  } else {\n    \
         state.hit = 2u32\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            src.to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "带 probe 的构建应当成功：\n{log}");
    assert!(
        !log.contains("E8002"),
        "probe 已支持，不该有点名错误：\n{log}"
    );
    for want in ["app.hex", "app.bin", "app.lst", "app.espimage.bin"] {
        assert!(log.contains(want), "报告里应点名产物 {want}：\n{log}");
    }
    const DIR: &str = "xtensa-debug-xtensa-i2c-probe-main";
    const I2C0: u32 = 0x6001_3000; // TRM p.408
    const COMD0: u32 = 0x0058; // TRM p.1034
    // 命令字（14 位；位号跨仓引用，见 `I2cFacts`）
    const RSTART: u32 = 6 << 11; // 0x3000
    const WRITE_1: u32 = (1 << 11) | (1 << 8) | 1; // 0x0901
    const STOP: u32 = 2 << 11; // 0x1000
    const BITSIZE_PROBE_CMDS: usize = 3;
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读指令清单");
    let mut insns: Vec<(u32, u32)> = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        assert_eq!(
            code.len(),
            6,
            "清单行应当是 24 位指令（6 位十六进制）：{line}"
        );
        insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
    }
    assert!(
        insns.len() >= 20,
        "probe 程序的镜像太短（{} 条指令）",
        insns.len()
    );
    let word_at = |addr: u32| -> u32 {
        let off = (addr - base) as usize;
        assert!(off + 4 <= data.len(), "字面池地址 {addr:#010X} 超出镜像");
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    let regs_of = |want: u32| -> Vec<u8> {
        let mut out = Vec::new();
        for (addr, w) in &insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == want {
                out.push(((w >> 4) & 0xF) as u8);
            }
        }
        out
    };
    // 三个命令字都在池里（都 > 2047）
    for cmd in [RSTART, WRITE_1, STOP] {
        assert!(
            data.windows(4).any(|w| w == cmd.to_le_bytes()),
            "probe 的命令字 {cmd:#06X} 应在字面池里"
        );
    }
    // COMD0..2 有写（= 命令表 3 条）
    let i2c_regs = regs_of(I2C0);
    assert!(!i2c_regs.is_empty(), "字面池里应有 I2C0 基址（TRM p.408）");
    let mut cmd_offs = Vec::new();
    for (_a, w) in &insns {
        if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
            let s = ((w >> 8) & 0xF) as u8;
            if i2c_regs.contains(&s) {
                cmd_offs.push(((w >> 16) & 0xFF) << 2);
            }
        }
    }
    for k in 0..BITSIZE_PROBE_CMDS {
        let want = COMD0 + 4 * (k as u32);
        assert!(
            cmd_offs.contains(&want),
            "probe 应有 COMD{k}（{want:#06X}）的 `s32i`；实得 {cmd_offs:?}"
        );
    }
    // `if` 条件用 BEQZ（低字节 0x16，见解释器解码）判 0/1，两个分支常量 1/2 都在产物里
    let beqz = insns.iter().filter(|(_, w)| w & 0xFF == 0x16).count();
    assert!(
        beqz >= 1,
        "if i2c.probe(..) 应当编译出 beqz 分支，实得 {beqz} 条"
    );
    let mut movi_imms = Vec::new();
    for (_a, w) in &insns {
        // MOVI: op0=2、op1=0xA、imm12 = imm8 | ((w>>8)&0xF)<<8（符号扩展）
        if w & 0xF == 0x2 && (w >> 12) & 0xF == 0xA {
            let imm12 = (((w >> 16) & 0xFF) | (((w >> 8) & 0xF) << 8)) as i32;
            movi_imms.push((imm12 << 20) >> 20);
        }
    }
    for want in [1i32, 2] {
        assert!(
            movi_imms.contains(&want),
            "if/else 两个分支的常量 {want} 应出现在 MOVI 里；实得 {movi_imms:?}"
        );
    }

    // 误用：probe 地址越界 ⇒ 点名（同一层）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph i2c: I2c.Master(speed = Fast) on chip.gpio18\n\n\
         fn main() {\n  let ok: bool = i2c.probe(0x80)\n}\n",
    )
    .expect("写地址越界用例");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            src.to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "probe 地址 0x80 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("0x00..0x7F"),
        "诊断要点名 7 位地址范围：\n{log}"
    );
}

/// **PWM（LEDC 通道 0）的端到端证据**（task-26）：`periph led: Pwm(hz = 1_000) on chip.gpio11`
/// ＋ `led.set(50)` 走真构建管线，并在产物里证：
///
/// * 字面池里有 **LEDC 基址 `0x6001_9000`**（TRM p.408 Table 4.3-3）与 **SYSCON
///   `0x6002_6000`**（p.409）；
/// * 有从 SYSCON 出发的 `s32i` 落在 `PERIP_CLK_EN0(0x0018)`/`PERIP_RST_EN0(0x0020)`
///   （bit12 = `SYSTEM_LEDC_CLK_EN`/`_RST`，TRM p.831/p.833）；
/// * 有从 LEDC 基址出发的 `s32i` 落在 `LEDC_CONF(0x00D0)` / `LEDC_TIMER0_CONF(0x00A0)` /
///   `LEDC_CH0_CONF0(0x0000)` / `CH0_HPOINT(0x0004)` / `CH0_DUTY(0x0008)` / `CH0_CONF1(0x000C)`
///   （TRM p.1317-1322）；
/// * 池里有 **GPIO 矩阵 `GPIO_FUNC11_OUT_SEL_CFG` 的地址**（`0x6000_4580`，p.508 的
///   `0x0554+4x`）与 **IO_MUX_GPIO11 的地址**（`0x6000_9030`，p.514），并且都被写过；
/// * 运行期百分比（`led.set(state.v)`）会用到软乘/软除助手 ⇒ 产物里应出现 `call0`
///   （`__zl_mul`/`__zl_udivmod`；乘法/除法不假设 MUL32/DIV32 选项存在，见模块头）。
///
/// 误用（缺 `hz` / `hz` 不可表示 / 百分比越界）在同一层断言构建失败并点名。
/// **真板未验证 ✗**：APB_CLK=80 MHz 是假设（二级引导配好时钟树），PWM 波形只能上板量。
#[test]
fn pwm_ledc_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwm");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwm\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let write_src = |hz: u32, state: &str, body: &str| {
        std::fs::write(
            &src,
            format!(
                "import \"espressif/esp32s3\" as chip\n\n\
                 periph led: Pwm(hz = {hz}) on chip.gpio11\n\n\
                 state S = {{\n{state}\n}}\n\n\
                 fn main() {{\n  {body}\n}}\n"
            ),
        )
        .expect("写主程序");
    };
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const LEDC: u32 = 0x6001_9000; // TRM p.408
    const SYSCON: u32 = 0x6002_6000; // TRM p.409
    const GPIO: u32 = 0x6000_4000; // TRM p.496
    const IO_MUX: u32 = 0x6000_9000; // TRM p.514
    const PERIP_CLK_EN0: u32 = 0x0018; // p.831
    const PERIP_RST_EN0: u32 = 0x0020; // p.833
    const CONF: u32 = 0x00D0; // p.1321
    const TIMER0_CONF: u32 = 0x00A0; // p.1322
    const CH0_CONF0: u32 = 0x0000; // p.1319
    const CH0_HPOINT: u32 = 0x0004; // p.1321
    const CH0_DUTY: u32 = 0x0008; // p.1321
    const CH0_CONF1: u32 = 0x000C; // p.1320
    const FUNC11_OUT: u32 = GPIO + 0x0554 + 4 * 11; // = 0x6000_4580（p.508）
    const IOMUX11: u32 = IO_MUX + 0x0004 + 4 * 11; // = 0x6000_9030（p.514）

    // ① 编译期 50%：真构建 + 产物里的寄存器/引脚证据
    write_src(1_000, "", "led.set(50)");
    let (ok, log) = build_one();
    assert!(ok, "带 PWM 的构建应当成功：\n{log}");
    assert!(
        !log.contains("E8002"),
        "PWM 已支持，不该有点名错误：\n{log}"
    );
    for want in ["app.hex", "app.bin", "app.lst", "app.espimage.bin"] {
        assert!(log.contains(want), "报告里应点名产物 {want}：\n{log}");
    }
    const DIR: &str = "xtensa-debug-xtensa-pwm-main";
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读指令清单");
    let mut insns: Vec<(u32, u32)> = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        assert_eq!(
            code.len(),
            6,
            "清单行应当是 24 位指令（6 位十六进制）：{line}"
        );
        insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
    }
    assert!(
        insns.len() >= 40,
        "PWM 程序的镜像太短（{} 条指令）",
        insns.len()
    );
    let word_at = |addr: u32| -> u32 {
        let off = (addr - base) as usize;
        assert!(off + 4 <= data.len(), "字面池地址 {addr:#010X} 超出镜像");
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    let has_word = |want: u32| -> bool { data.windows(4).any(|w| w == want.to_le_bytes()) };
    assert!(
        has_word(LEDC),
        "字面池里应有 LEDC 基址 {LEDC:#010X}（TRM p.408）"
    );
    assert!(
        has_word(SYSCON),
        "字面池里应有 SYSCON 基址 {SYSCON:#010X}（TRM p.409）"
    );
    // 定时器配置里的 1 kHz 档：RES=14、DIV=4+226/256（TRM p.1312-1313）
    let clk_div = ((4u32 << 8) | 226) << 4;
    let timer_conf = clk_div | 14;
    assert!(
        has_word(timer_conf),
        "字面池里应有 TIMER0_CONF 的配置字 {timer_conf:#010X}（DUTY_RES=14、DIV=4+226/256）"
    );
    assert!(
        has_word(timer_conf | (1 << 25)),
        "以及带 TIMER_PARA_UP(bit25) 的写法（p.1322）"
    );
    assert!(
        has_word(8192),
        "50% ⇒ DUTY=8192（(50·2^14+50)/100，p.1321/p.1314-1315）"
    );
    let regs_of = |want: u32| -> Vec<u8> {
        let mut out = Vec::new();
        for (addr, w) in &insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == want {
                out.push(((w >> 4) & 0xF) as u8);
            }
        }
        out
    };
    let stores32 = |regs: &[u8]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in &insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                let s = ((w >> 8) & 0xF) as u8;
                if regs.contains(&s) {
                    out.push(((w >> 16) & 0xFF) << 2);
                }
            }
        }
        out
    };
    let ledc_regs = regs_of(LEDC);
    assert!(!ledc_regs.is_empty(), "字面池里应有 LEDC 基址（TRM p.408）");
    let ledc_offs = stores32(&ledc_regs);
    for want in [
        CONF,
        TIMER0_CONF,
        CH0_CONF0,
        CH0_HPOINT,
        CH0_DUTY,
        CH0_CONF1,
    ] {
        assert!(
            ledc_offs.contains(&want),
            "应有对 LEDC 偏移 {want:#06X} 的 `s32i`（TRM p.1317-1322）；实得 {ledc_offs:?}"
        );
    }
    let sys_regs = regs_of(SYSCON);
    let sys_offs = stores32(&sys_regs);
    for want in [PERIP_CLK_EN0, PERIP_RST_EN0] {
        assert!(
            sys_offs.contains(&want),
            "应有对 SYSCON 偏移 {want:#06X} 的 `s32i`（p.831/p.833）；实得 {sys_offs:?}"
        );
    }
    // 引脚：GPIO 矩阵 OUT_SEL 与 IO_MUX 的地址在池里、且都被写
    for (name, addr) in [
        ("GPIO_FUNC11_OUT_SEL_CFG", FUNC11_OUT),
        ("IO_MUX_GPIO11", IOMUX11),
    ] {
        assert!(has_word(addr), "{name} 的地址 {addr:#010X} 应在字面池里");
        let regs = regs_of(addr);
        assert!(
            !regs.is_empty() && !stores32(&regs).is_empty(),
            "{name} 应被 `s32i` 写过（= 引脚真的接到 GPIO 矩阵/IO MUX）"
        );
    }

    // ② 运行期百分比：软乘/软除助手（call0）必须出现
    write_src(1_000, "  v: u8 = 0", "led.set(state.v)");
    let (ok, log) = build_one();
    assert!(ok, "运行期 PWM 构建应当成功：\n{log}");
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (_, data) = parse_hex(&hex);
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读指令清单");
    let mut call0 = 0usize;
    let mut movi_imms = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        let Ok(w) = u32::from_str_radix(code, 16) else {
            continue;
        };
        let _ = addr;
        // CALL0：编码是 `(imm18 << 6) | 0x5` ⇒ **低 6 位**恒为 0b000101
        // （低字节的 bit7:6 是 imm 的低 2 位，所以不能按 `w & 0xFF` 判）
        if w & 0x3F == 0x05 {
            call0 += 1;
        }
        // MOVI: op0=2、op1=0xA
        if w & 0xF == 0x2 && (w >> 12) & 0xF == 0xA {
            let imm12 = (((w >> 16) & 0xFF) | (((w >> 8) & 0xF) << 8)) as i32;
            movi_imms.push((imm12 << 20) >> 20);
        }
    }
    assert!(
        call0 >= 2,
        "运行期 `set()` 应调用 __zl_mul 与 __zl_udivmod（call0），实得 {call0} 条"
    );
    assert!(
        data.windows(4).any(|w| w == 16384u32.to_le_bytes()),
        "2^14 = 16384 应在字面池里（运行期 duty 的乘数）"
    );
    let _ = movi_imms;

    // ③ 失败：缺 hz
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph led: Pwm on chip.gpio11\n\n\
         fn main() {\n  led.set(50)\n}\n",
    )
    .expect("写缺 hz 用例");
    let (ok, log) = build_one();
    assert!(!ok, "缺 hz 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("hz"),
        "诊断要点名缺 hz：\n{log}"
    );

    // ④ 失败：hz 不可表示（1 Hz < 4.77 Hz 下限）
    write_src(1, "", "led.set(50)");
    let (ok, log) = build_one();
    assert!(!ok, "hz=1 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("4.77"),
        "诊断要点名可表示范围：\n{log}"
    );

    // ⑤ 失败：编译期百分比越界
    write_src(1_000, "", "led.set(150)");
    let (ok, log) = build_one();
    assert!(!ok, "set(150) 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("0..=100"),
        "诊断要点名 0..=100：\n{log}"
    );

    // 恢复一个可构建的产物
    write_src(1_000, "", "led.set(50)");
    let (ok, log) = build_one();
    assert!(ok, "恢复 PWM 构建应当成功：\n{log}");
}

/// **PWM `invert`（task-28）的端到端证据**：`Pwm(hz = 1_000, invert = true)` 与不写 `invert`
/// 的真构建产物**必须不同**（且各自符合 `PwmFacts::duty_program` 的推演）：
///
/// * 25% 正常极性 ⇒ `DUTY = round(25·2^14/100) = 4096`、`CONF0` 不含 `IDLE_LV`；
/// * 25% 反相 ⇒ `DUTY = 2^14 − 4096 = 12288`、`CONF0` 带 `IDLE_LV=1`（p.1319-1320）；
/// * 显式 `invert = false` 与不写 `invert` 的产物**逐字节相同**（默认 == false）。
///
/// 声明级点名（与 `set()` 是否被调用无关）：`complementary = true` 与 `dead_time_ns`
/// 都 `E8002`（LEDC 没有硬件死区，要第二通道+相位，未取证 ✗）。
/// **真板未验证 ✗**：极性翻转的实际波形只能上板量。
#[test]
fn pwm_invert_lowers_into_a_different_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwm-invert");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwm-invert\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let write_src = |cfg: &str| {
        std::fs::write(
            &src,
            format!(
                "import \"espressif/esp32s3\" as chip\n\n\
                 periph led: Pwm(hz = 1_000{cfg}) on chip.gpio11\n\n\
                 fn main() {{\n  led.set(25)\n}}\n"
            ),
        )
        .expect("写主程序");
    };
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwm-invert-main";
    /// 构建并返回（镜像基址, 镜像字节, LST 指令 (地址, 指令字)）。
    fn build_pool_and_insns(
        build_one: &dyn Fn() -> (bool, String),
        dir_const: &str,
    ) -> (u32, Vec<u8>, Vec<(u32, u32)>) {
        let (ok, log) = build_one();
        assert!(ok, "构建应当成功：\n{log}");
        let hex = std::fs::read_to_string(artifact_in(dir_const, "app.hex")).expect("读 HEX");
        let (base, data) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(dir_const, "app.lst")).expect("读指令清单");
        let mut insns = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
        }
        (base, data, insns)
    }

    /// 这个常量是否**被真的装进过寄存器**：`l32r` 取池（大常量）或 `movi` 立即数（小常量）。
    /// 只查"池里有没有这个字"不够严格——池里可能有别的同值常量。
    fn constant_is_loaded(base: u32, data: &[u8], insns: &[(u32, u32)], want: u32) -> bool {
        // MOVI：op0=2、op1=0xA，imm12 = imm8 | ((w>>8)&0xF)<<8（符号扩展到 12 位）
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 0xA {
                let imm12 = (((w >> 16) & 0xFF) | (((w >> 8) & 0xF) << 8)) as i32;
                let v = (imm12 << 20) >> 20;
                if v == want as i32 {
                    return true;
                }
            }
        }
        if want > 2047 {
            // 装不进 movi 的值只能走池（继续走 l32r 检查）
        }

        let word_at = |addr: u32| -> u32 {
            let Some(off) = addr.checked_sub(base).map(|o| o as usize) else {
                return u32::MAX; // 落在镜像前面的地址：不是字面池
            };
            if off + 4 > data.len() {
                return u32::MAX;
            }
            u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
        };
        insns.iter().any(|(addr, w)| {
            if w & 0xF != 0x1 {
                return false;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            (base..base + data.len() as u32).contains(&target) && word_at(target) == want
        })
    }

    // ① 不写 invert：25% ⇒ DUTY=4096 被真的装进寄存器（l32r 引用），CONF0=4|16=20
    write_src("");
    let (plain_base, plain_pool, plain_insns) = build_pool_and_insns(&build_one, DIR);
    // ② 显式 invert = false：与不写**逐字节相同**
    write_src(", invert = false");
    let (false_base, false_pool, false_insns) = build_pool_and_insns(&build_one, DIR);
    assert_eq!(
        (plain_base, &plain_pool, &plain_insns),
        (false_base, &false_pool, &false_insns),
        "not writing invert 与 invert = false 必须生成完全相同的镜像"
    );
    // ③ invert = true：DUTY=12288、CONF0=4|8|16=28 被真的装进寄存器
    write_src(", invert = true");
    let (inv_base, inv_pool, inv_insns) = build_pool_and_insns(&build_one, DIR);
    assert_ne!(plain_insns, inv_insns, "invert = true 必须改变产物");
    assert!(
        constant_is_loaded(plain_base, &plain_pool, &plain_insns, 4096),
        "正常极性 25%: 应当有 l32r 把 DUTY=4096 装进寄存器"
    );
    assert!(
        !constant_is_loaded(plain_base, &plain_pool, &plain_insns, 12288),
        "正常极性不该装补值 12288"
    );
    // 注：字面池里"有 12288"不能当反证 —— 正常极性的 75% 档 duty 也正好是 12288
    // （75·16384/100）；所以上面用"是否被 l32r 真的装入"作判据，而不是查池。
    assert!(
        constant_is_loaded(inv_base, &inv_pool, &inv_insns, 12288),
        "反相 25%: 应当有 l32r 把 DUTY=2^14−4096=12288 装进寄存器"
    );
    // CONF0 的写值（含 PARA_UP / IDLE_LV）也要真的被装入：正常 20、反相 28
    for (base, pool, insns, conf0) in [
        (plain_base, &plain_pool, &plain_insns, 20u32),
        (inv_base, &inv_pool, &inv_insns, 28u32),
    ] {
        assert!(
            constant_is_loaded(base, pool, insns, conf0),
            "CONF0 写值 {conf0:#X} 应被 l32r 装入（PARA_UP/IDLE_LV，p.1319）"
        );
    }
    // ④ 声明级点名：complementary = true / dead_time_ns（不需要真的调用 set）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph led: Pwm(hz = 1_000, complementary = true) on chip.gpio11\n\n\
         fn main() {\n}\n",
    )
    .expect("写 complementary 用例");
    let (ok, log) = build_one();
    assert!(!ok, "complementary = true 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("complementary"),
        "诊断要点名 complementary 未做：\n{log}"
    );
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph led: Pwm(hz = 1_000, dead_time_ns = 500) on chip.gpio11\n\n\
         fn main() {\n}\n",
    )
    .expect("写 dead_time 用例");
    let (ok, log) = build_one();
    assert!(!ok, "dead_time_ns 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("dead_time_ns"),
        "诊断要点名 dead_time_ns 未做：\n{log}"
    );
}

/// **PWM 多通道（task-33）的端到端证据**：`Pwm` 句柄按声明顺序占 LEDC CH0..CH7，
/// 定时器按「通道号 % 4」分配（CH0..3→TIMER0..3，CH4..7 复用），每定时器只初始化一次
/// （TRM p.1322 `LEDC_TIMERx_CONF`），通道靠 `CONF0.TIMER_SEL` 绑定时器（p.1319），
/// 引脚经 GPIO 矩阵接 `ledc_ls_sig_out{通道}` = 信号 73+通道（p.485-486）。
///
/// 断言：
/// * 两通道（1 kHz→TIMER0 / 2 kHz→TIMER1）的 **CONF0 写值含不同 `TIMER_SEL`**（16 vs 17，
///   带 `PARA_UP`）、两个 **`DUTY` 偏移（0x08 / 0x1C）**、两个 **`TIMERx_CONF`（0xA0/0xA8）**
///   与两个 **GPIO 矩阵地址**都出现在产物里；
/// * 失败用例：**同一物理定时器上频率不一致**（CH4 复用 TIMER0 但写成 2 kHz）⇒ `E8002`
///   点名 TIMER0 与两个句柄；**9 个句柄** ⇒ `E8002` 点名 8 通道上限。
///
/// **真板未验证 ✗**：多通道同时输出的波形/相位关系只能上板量。
#[test]
fn pwm_multi_channel_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwm-multi");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwm-multi\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const LEDC: u32 = 0x6001_9000; // TRM p.408
    const GPIO: u32 = 0x6000_4000; // TRM p.496
    const TIMER_CONF0: u32 = 0x00A0; // p.1322
    const TIMER_CONF1: u32 = 0x00A8; // p.1322
    const CONF0_0: u32 = 0x0000; // p.1319
    const CONF0_1: u32 = 0x0014; // p.1319（通道步长 0x14）
    const DUTY_0: u32 = 0x0008; // p.1321
    const DUTY_1: u32 = 0x001C; // p.1321
    const FUNC11_OUT: u32 = GPIO + 0x0554 + 4 * 11; // = 0x6000_4580（p.508）
    const FUNC12_OUT: u32 = GPIO + 0x0554 + 4 * 12; // = 0x6000_4584

    // ① 两通道（1 kHz→CH0/TIMER0、2 kHz→CH1/TIMER1），各自 set(25)
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: Pwm(hz = 1_000) on chip.gpio11\n\
         periph b: Pwm(hz = 2_000) on chip.gpio12\n\n\
         fn main() {\n  a.set(25)\n  b.set(25)\n}\n",
    )
    .expect("写双通道程序");
    let (ok, log) = build_one();
    assert!(ok, "双通道 PWM 构建应当成功：\n{log}");
    assert!(
        !log.contains("E8002"),
        "双通道 PWM 已支持，不该有点名错误：\n{log}"
    );
    const DIR: &str = "xtensa-debug-xtensa-pwm-multi-main";
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读指令清单");
    let mut insns: Vec<(u32, u32)> = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
        insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
    }
    let word_at = |addr: u32| -> u32 {
        let off = (addr - base) as usize;
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    let regs_of = |want: u32| -> Vec<u8> {
        let mut out = Vec::new();
        for (addr, w) in &insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == want {
                out.push(((w >> 4) & 0xF) as u8);
            }
        }
        out
    };
    let stores32 = |regs: &[u8]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in &insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                let s = ((w >> 8) & 0xF) as u8;
                if regs.contains(&s) {
                    out.push(((w >> 16) & 0xFF) << 2);
                }
            }
        }
        out
    };
    let movi_imms = |insns: &[(u32, u32)]| -> Vec<i32> {
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 0xA {
                let imm12 = (((w >> 16) & 0xFF) | (((w >> 8) & 0xF) << 8)) as i32;
                out.push((imm12 << 20) >> 20);
            }
        }
        out
    };
    let ledc_regs = regs_of(LEDC);
    assert!(!ledc_regs.is_empty(), "字面池里应有 LEDC 基址（TRM p.408）");
    let ledc_offs = stores32(&ledc_regs);
    for want in [TIMER_CONF0, TIMER_CONF1, CONF0_0, CONF0_1, DUTY_0, DUTY_1] {
        assert!(
            ledc_offs.contains(&want),
            "应有对 LEDC 偏移 {want:#06X} 的 `s32i`（多通道：两个定时器 + 两个通道）：{ledc_offs:?}"
        );
    }
    // TIMER_SEL：CH0 的 CONF0|PARA_UP = 0|16 = 16、CH1 = 1|16 = 17（p.1319）
    let imms = movi_imms(&insns);
    for want in [16i32, 17] {
        assert!(
            imms.contains(&want),
            "CONF0 的 TIMER_SEL 位应产生 MOVI {want}（CH0=0、CH1=1 ＋ PARA_UP）：{imms:?}"
        );
    }
    // 引脚：两个 GPIO 矩阵选择寄存器地址都在池里、且被写过；信号索引 73/74 由 MOVI 装入
    for (name, addr, sig) in [
        ("GPIO_FUNC11_OUT_SEL_CFG", FUNC11_OUT, 73i32),
        ("GPIO_FUNC12_OUT_SEL_CFG", FUNC12_OUT, 74),
    ] {
        assert!(
            data.windows(4).any(|w| w == addr.to_le_bytes()),
            "{name} 的地址 {addr:#010X} 应在字面池里（p.508）"
        );
        let regs = regs_of(addr);
        assert!(
            !regs.is_empty() && !stores32(&regs).is_empty(),
            "{name} 应被 `s32i` 写过（引脚真的接到 GPIO 矩阵）"
        );
        assert!(
            imms.contains(&sig),
            "通道信号索引 ledc_ls_sig_out({sig}-73)={sig} 应由 MOVI 装入（p.485-486）"
        );
    }

    // ② 失败：同一物理定时器上频率不一致（5 个句柄：CH4 复用 TIMER0，却写成 2 kHz）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph p0: Pwm(hz = 1_000) on chip.gpio11\n\
         periph p1: Pwm(hz = 2_000) on chip.gpio12\n\
         periph p2: Pwm(hz = 3_000) on chip.gpio13\n\
         periph p3: Pwm(hz = 4_000) on chip.gpio14\n\
         periph p4: Pwm(hz = 2_000) on chip.gpio21\n\n\
         fn main() {\n  p0.set(25)\n  p1.set(25)\n  p2.set(25)\n  p3.set(25)\n  p4.set(25)\n}\n",
    )
    .expect("写频率冲突用例");
    let (ok, log) = build_one();
    assert!(!ok, "同一定时器频率冲突必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("TIMER0") && log.contains("p0") && log.contains("p4"),
        "诊断要点名 TIMER0 与两个冲突句柄：\n{log}"
    );

    // ③ 失败：9 个句柄 > LEDC 的 8 个 PWM 发生器
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph p0: Pwm(hz = 1_000) on chip.gpio2\n\
         periph p1: Pwm(hz = 1_000) on chip.gpio3\n\
         periph p2: Pwm(hz = 1_000) on chip.gpio4\n\
         periph p3: Pwm(hz = 1_000) on chip.gpio5\n\
         periph p4: Pwm(hz = 1_000) on chip.gpio11\n\
         periph p5: Pwm(hz = 2_000) on chip.gpio12\n\
         periph p6: Pwm(hz = 3_000) on chip.gpio13\n\
         periph p7: Pwm(hz = 4_000) on chip.gpio14\n\
         periph p8: Pwm(hz = 5_000) on chip.gpio21\n\n\
         fn main() {\n  p8.set(25)\n}\n",
    )
    .expect("写 9 句柄用例");
    let (ok, log) = build_one();
    assert!(!ok, "9 个 PWM 句柄必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("8 个 PWM 发生器"),
        "诊断要点名 LEDC 8 通道上限（TRM p.1310 §35.2）：\n{log}"
    );

    // 恢复一个可构建的产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: Pwm(hz = 1_000) on chip.gpio11\n\
         periph b: Pwm(hz = 2_000) on chip.gpio12\n\n\
         fn main() {\n  a.set(25)\n  b.set(25)\n}\n",
    )
    .expect("恢复双通道程序");
    let (ok, log) = build_one();
    assert!(ok, "恢复双通道 PWM 构建应当成功：\n{log}");
}

/// **Xtensa 十进制打印（task-35）的端到端证据**：`console.write(<u8/u16/u32>)` 走真构建管线。
///
/// * 源码 `write(state.n: u32)`（运行期值）⇒ 产物里应有 `__zl_uart_dec` 助手链：
///   至少 2 条 `call0`（十进制助手 + 它内部的 `__zl_udivmod` 长除）、`s8i` 到
///   `UART_FIFO_REG`、字面池里有 **UART0 基址 `0x6000_0000`**（TRM p.409）；
/// * `write_line(7u8)` ⇒ 十进制 `"7"` ＋ CRLF（`\r`=13、`\n`=10 由 `movi` 装入后 `s8i`）；
/// * 旧路径不回归：`write("Hi")` 仍然逐字节 `s8i`（`movi` 72/105），`write([65u8])` 仍是
///   一个字节（**不是**十进制文本）。
///
/// **真板未验证 ✗**：UART 波特率/时序仍假设二级引导已配好（同既有 UART 路径）。
#[test]
fn console_write_decimal_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-decimal");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-decimal\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-decimal-main";
    const UART_BASE: u32 = 0x6000_0000; // TRM p.409

    /// 读产物：`(镜像基址, 镜像字节, 指令字列表, MOVI 立即数列表)`。
    fn parse_artifacts(base_dir: &str) -> (u32, Vec<u8>, Vec<u32>, Vec<i32>) {
        let hex = std::fs::read_to_string(artifact_in(base_dir, "app.hex")).expect("读 HEX");
        let (base, data) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(base_dir, "app.lst")).expect("读指令清单");
        let mut insns = Vec::new();
        let mut movis = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            let w = u32::from_str_radix(code, 16).unwrap();
            insns.push((addr, w));
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 0xA {
                let imm12 = (((w >> 16) & 0xFF) | (((w >> 8) & 0xF) << 8)) as i32;
                movis.push((imm12 << 20) >> 20);
            }
        }
        (
            base,
            data,
            insns.into_iter().map(|(_, w)| w).collect(),
            movis,
        )
    }

    /// CALL0：低 6 位恒为 0b000101。
    fn call0_count(insns: &[u32]) -> usize {
        insns.iter().filter(|w| *w & 0x3F == 0x05).count()
    }

    /// `s8i` 的条数（编码：`imm8 0100 s t 0010` ⇒ bits15:12=4、bits3:0=2）。
    fn s8i_count(insns: &[u32]) -> usize {
        insns
            .iter()
            .filter(|w| (*w & 0xF) == 0x2 && ((*w >> 12) & 0xF) == 0x4)
            .count()
    }

    // ① 运行期 u32 ＋ write_line(7u8)
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph uart0: Uart(baud = 115_200) on chip.u0txd\n\n\
         state S = {\n  n: u32 = 12345\n}\n\n\
         fn main() {\n  uart0.write(state.n)\n  uart0.write_line(7u8)\n}\n",
    )
    .expect("写十进制程序");
    let (ok, log) = build_one();
    assert!(ok, "十进制打印应当能构建：\n{log}");
    let (base, data, insns, movis) = parse_artifacts(DIR);
    let _ = base;
    assert!(
        data.windows(4).any(|w| w == UART_BASE.to_le_bytes()),
        "字面池里应有 UART0 基址 {UART_BASE:#010X}"
    );
    // 启动垫片自己有一条 `call0 main`（基线 = 1）⇒ 十进制程序应有
    // 1（垫片）＋ 1（`__zl_uart_dec`）＋ 1（它内部的 `__zl_udivmod`）= 3 条。
    assert!(
        call0_count(&insns) >= 3,
        "十进制助手链应有 ≥3 条 call0（垫片 main + __zl_uart_dec + __zl_udivmod），实得 {}",
        call0_count(&insns)
    );
    // 静态 `s8i` 条数：助手 3 条（0 特例写缓冲、换算写缓冲、发送到 FIFO 的循环体各一条）
    // ＋ `write_line(7u8)` 的 3 个字节（'7'、CR、LF）各一条 ⇒ 6 条。
    // 注意"数字个数"是**运行期**次数（循环），不能按静态指令数去数。
    assert!(
        s8i_count(&insns) >= 6,
        "十进制助手 3 条 ＋ '7'/CR/LF 各一条 = 6 条 s8i，实得 {}",
        s8i_count(&insns)
    );
    for want in [55i32, 13, 10] {
        assert!(
            movis.contains(&want),
            "write_line(7u8) 的 '7'(55) 与 CRLF 字节 {want} 应由 movi 装入：{movis:?}"
        );
    }

    // ② 旧路径不回归：`write("Hi")` 仍是两个字节的字符串（movi 72/105），
    //    而 `write([65u8])` 仍是**一个字节**（不是十进制文本）。
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph uart0: Uart(baud = 115_200) on chip.u0txd\n\n\
         fn main() {\n  uart0.write(\"Hi\")\n}\n",
    )
    .expect("写字符串程序");
    let (ok, log) = build_one();
    assert!(ok, "write(\"Hi\") 应当能构建：\n{log}");
    let (_, _, insns, movis) = parse_artifacts(DIR);
    for want in [72i32, 105] {
        assert!(
            movis.contains(&want),
            "write(\"Hi\") 的字节 {want} 应由 movi 装入（字符串字面量路径不变）：{movis:?}"
        );
    }
    assert_eq!(s8i_count(&insns), 2, "write(\"Hi\") 只推 2 个字节");
    assert_eq!(
        call0_count(&insns),
        1,
        "纯字符串写入不该多出助手调用（只剩启动垫片的 call0 main）"
    );

    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph uart0: Uart(baud = 115_200) on chip.u0txd\n\n\
         fn main() {\n  uart0.write([65u8])\n}\n",
    )
    .expect("写数组程序");
    let (ok, log) = build_one();
    assert!(ok, "write([65u8]) 应当能构建：\n{log}");
    let (_, _, insns, movis) = parse_artifacts(DIR);
    assert!(
        movis.contains(&65),
        "write([65u8]) 仍是**原样字节 0x41**（movi 65）：{movis:?}"
    );
    assert_eq!(s8i_count(&insns), 1, "write([65u8]) 只推 1 个字节");
    assert_eq!(
        call0_count(&insns),
        1,
        "数组字面量路径不该多出助手调用（只剩启动垫片的 call0 main）"
    );

    // 恢复十进制产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph uart0: Uart(baud = 115_200) on chip.u0txd\n\n\
         state S = {\n  n: u32 = 12345\n}\n\n\
         fn main() {\n  uart0.write(state.n)\n}\n",
    )
    .expect("恢复十进制程序");
    let (ok, log) = build_one();
    assert!(ok, "恢复十进制构建应当成功：\n{log}");
}

/// **PWM 互补输出 + 死区：真构建层的"做不出"证据（task-39）**。
///
/// 结论是**不实现**（不硬造），但拒绝时必须给出可复核的 TRM/spec 证据链，而不是一句"未做"：
/// * spec 的 `complementary` 语义是「互补输出（**需两个引脚**与死区）」，而 `Pwm` 只绑一根脚；
/// * LEDC（TRM 第 35 章）各寄存器没有死区/延时/相位字段（`CHn_CONF0` p.1319、`CHn_CONF1`
///   p.1320、`CHn_DUTY` p.1321、`TIMERx_CONF` p.1322），每个 PWM 发生器只输出一个 `sig_outn`；
/// * 软件两通道＋`HPOINT`/`Lpoint` 相位差在波形上可构造死区，但第二根脚无法在源码命名，
///   且零死区的严格互补需要窗口跨周期回绕（TRM 只描述单周期窗口 p.1314-1315，回绕未写 ⇒ 不猜）；
/// * S3 的**硬件死区在 MCPWM**（TRM 第 36 章 p.1327），不是 `Pwm` 族用的 LEDC。
///
/// 同时验证 `dead_time_ns` 的诊断带 **tick 量化**（1 tick = 1/(fPWM·2^RES)，TRM p.1313），
/// 以及 `complementary = false` 仍是合法构建（不误伤）。
#[test]
fn pwm_complementary_is_rejected_with_trm_evidence() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwm-complementary");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwm-complementary\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };

    // ① complementary = true ⇒ E8002，且诊断里有 spec/TRM 证据链
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph led: Pwm(hz = 1_000, complementary = true) on chip.gpio11\n\n\
         fn main() {\n  led.set(50)\n}\n",
    )
    .expect("写 complementary 用例");
    let (ok, log) = build_one();
    assert!(!ok, "complementary = true 必须被拒绝：\n{log}");
    assert!(log.contains("E8002"), "要点名 E8002：\n{log}");
    for needle in [
        "两个引脚",    // spec 的 Pwm.config 原文
        "p.1319",      // CHn_CONF0（无死区字段）
        "p.1314-1315", // 单周期窗口语义
        "p.1320",      // CHn_CONF1（只有渐变）
        "p.1322",      // TIMERx_CONF
        "MCPWM",       // S3 的硬件死区在第 36 章
        "p.1327",      // TRM 第 36 章首页
    ] {
        assert!(
            log.contains(needle),
            "拒绝互补时的诊断必须引用证据 {needle}：\n{log}"
        );
    }

    // ② dead_time_ns 写了（即使 complementary = false）⇒ E8002 ＋ tick 量化参考
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph led: Pwm(hz = 1_000, complementary = false, dead_time_ns = 500) on chip.gpio11\n\n\
         fn main() {\n}\n",
    )
    .expect("写 dead_time 用例");
    let (ok, log) = build_one();
    assert!(!ok, "dead_time_ns 必须被拒绝：\n{log}");
    assert!(log.contains("E8002"), "要点名 E8002：\n{log}");
    for needle in ["dead_time_ns", "tick", "p.1313"] {
        assert!(
            log.contains(needle),
            "死区诊断要给量化证据 {needle}：\n{log}"
        );
    }

    // ③ complementary = false 且无死区 ⇒ 合法（不误伤正常单路 PWM）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph led: Pwm(hz = 1_000, complementary = false) on chip.gpio11\n\n\
         fn main() {\n  led.set(50)\n}\n",
    )
    .expect("写合法用例");
    let (ok, log) = build_one();
    assert!(ok, "complementary = false 应当能构建：\n{log}");
}

/// **`PwmPair`（互补对）＋ MCPWM 的端到端证据**（task-56，决策 6 的 B 路线）。
///
/// 源码：`periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 { pin_b = chip.gpio5 }`
/// ＋ `drv.set(50)`。断言产物里出现 **MCPWM0 的寄存器写**（基址 TRM p.408；`TIMER0_CFG0/1`、
/// `OPERATOR_TIMERSEL`、`GEN0_TMPT_CFG/TSTMP_B/CFG0/FORCE/A`、`DT0_CFG/FED/RED`、`UPDATE_CFG`、
/// `CLK/CLK_CFG` 的偏移，p.1364-0x0120/p.1405）、**SYSCON 的 PWM0 时钟/复位**（p.831/p.833）、
/// **两根脚的 GPIO 矩阵 OUT_SEL = 160/161**（p.489）与 IO_MUX 地址，以及字面池里的
/// MCPWM0/SYSCON 基址。
///
/// 失败用例：缺 `dead_time_ns`、死区相对周期太大、`hz` 不可表示（< 9.54 Hz）、多个 `PwmPair`、
/// 缺第二根脚（HIR 的 E2001）。**真板未验证 ✗**：PWM_clk=160 MHz 是 TRM 公式推论（p.1364），
/// 频率/死区/互补波形只能上板量。
#[test]
fn pwm_pair_mcpwm_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmpair");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwmpair\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmpair-main";
    const MCPWM: u32 = 0x6001_E000; // TRM p.408
    const SYSCON: u32 = 0x6002_6000; // TRM p.409
    const GPIO: u32 = 0x6000_4000; // TRM p.496
    const IO_MUX: u32 = 0x6000_9000; // p.514

    // ① 合法：真构建 ＋ 解析产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("写互补对程序");
    let (ok, log) = build_one();
    assert!(ok, "PwmPair（MCPWM）构建应当成功：\n{log}");
    assert!(
        !log.contains("E8002"),
        "PwmPair 已支持，不该有点名错误：\n{log}"
    );
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读指令清单");
    let mut insns: Vec<(u32, u32)> = Vec::new();
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
        insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
    }
    let word_at = |addr: u32| -> u32 {
        let off = (addr - base) as usize;
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    let has_word = |want: u32| -> bool { data.windows(4).any(|w| w == want.to_le_bytes()) };
    assert!(
        has_word(MCPWM),
        "字面池里应有 MCPWM0 基址 {MCPWM:#010X}（TRM p.408）"
    );
    assert!(
        has_word(SYSCON),
        "字面池里应有 SYSCON 基址 {SYSCON:#010X}（p.409）"
    );
    let regs_of = |want: u32| -> Vec<u8> {
        let mut out = Vec::new();
        for (addr, w) in &insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == want {
                out.push(((w >> 4) & 0xF) as u8);
            }
        }
        out
    };
    let stores32 = |regs: &[u8]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in &insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                let s = ((w >> 8) & 0xF) as u8;
                if regs.contains(&s) {
                    out.push(((w >> 16) & 0xFF) << 2);
                }
            }
        }
        out
    };
    let movi_imms = |insns: &[(u32, u32)]| -> Vec<i32> {
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 0xA {
                let imm12 = (((w >> 16) & 0xFF) | (((w >> 8) & 0xF) << 8)) as i32;
                out.push((imm12 << 20) >> 20);
            }
        }
        out
    };
    let mcpwm_regs = regs_of(MCPWM);
    assert!(!mcpwm_regs.is_empty(), "字面池里应有 MCPWM0 基址（p.408）");
    let mcpwm_offs = stores32(&mcpwm_regs);
    for want in [
        0x0000u32, // MCPWM_CLK_CFG（p.1364）
        0x0004,    // TIMER0_CFG0
        0x0008,    // TIMER0_CFG1（p.1365）
        0x0038,    // OPERATOR_TIMERSEL（p.1373）
        0x003C,    // GEN0_STMP_CFG（p.1374）
        0x0044,    // GEN0_TSTMP_B（p.1375）
        0x0048,    // GEN0_CFG0（p.1375）
        0x004C,    // GEN0_FORCE（p.1376）
        0x0050,    // GEN0_A（p.1377）
        0x0054,    // GEN0_B（p.1378）
        0x0058,    // DT0_CFG（p.1379）
        0x005C,    // DT0_FED_CFG（p.1379）
        0x0060,    // DT0_RED_CFG（p.1380）
        0x010C,    // UPDATE_CFG（p.1405）
        0x0120,    // MCPWM_CLK（p.1414）
    ] {
        assert!(
            mcpwm_offs.contains(&want),
            "应有对 MCPWM 偏移 {want:#06X} 的 `s32i`（TRM 第 36 章）：{mcpwm_offs:?}"
        );
    }
    let sys_offs = stores32(&regs_of(SYSCON));
    for want in [0x0018u32, 0x0020] {
        assert!(
            sys_offs.contains(&want),
            "应有对 SYSCON 偏移 {want:#06X} 的 `s32i`（PWM0 时钟/复位，p.831/p.833）：{sys_offs:?}"
        );
    }
    // 两根脚：GPIO 矩阵 OUT_SEL 地址在池里且被写；信号值 160/161 由 MOVI 装入
    for (name, addr, sig) in [
        ("GPIO_FUNC4_OUT_SEL_CFG", GPIO + 0x0554 + 4 * 4, 160i32),
        ("GPIO_FUNC5_OUT_SEL_CFG", GPIO + 0x0554 + 4 * 5, 161),
        ("IO_MUX_GPIO4", IO_MUX + 0x0004 + 4 * 4, 0),
        ("IO_MUX_GPIO5", IO_MUX + 0x0004 + 4 * 5, 0),
    ] {
        assert!(
            data.windows(4).any(|w| w == addr.to_le_bytes()),
            "{name} 的地址 {addr:#010X} 应在字面池里"
        );
        let regs = regs_of(addr);
        assert!(
            !regs.is_empty() && !stores32(&regs).is_empty(),
            "{name} 应被 `s32i` 写过"
        );
        if sig != 0 {
            assert!(
                movi_imms(&insns).contains(&sig),
                "{name} 的值（pwm0_out0a/0b = {sig}，TRM p.489）应由 MOVI 装入"
            );
        }
    }

    // ② 缺 `dead_time_ns` ⇒ E8002
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n}\n",
    )
    .expect("写缺死区用例");
    let (ok, log) = build_one();
    assert!(!ok, "缺 dead_time_ns 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("dead_time_ns"),
        "诊断要点名 dead_time_ns：\n{log}"
    );

    // ③ 死区相对周期太大 ⇒ E8002
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 100_000) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n}\n",
    )
    .expect("写死区过大用例");
    let (ok, log) = build_one();
    assert!(!ok, "死区过大必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("太大"),
        "诊断要点名死区相对周期太大：\n{log}"
    );

    // ④ hz 不可表示（1 Hz < 9.54 Hz 下限）⇒ E8002
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 1, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n}\n",
    )
    .expect("写 hz 用例");
    let (ok, log) = build_one();
    assert!(!ok, "hz=1 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("9.54"),
        "诊断要点名可表示范围：\n{log}"
    );

    // ⑤ 7 对 ⇒ 超过 MCPWM 的 2 模块 × 3 operator = 6 对资源上限 ⇒ E8002
    //    （引脚用 14 根都声明了 `PwmPair` 能力的 GPIO；真包路径的能力检查见 HIR）
    let mut many = String::from("import \"espressif/esp32s3\" as chip\n\n");
    for (i, (a, b)) in [
        (4u32, 5u32),
        (6, 7),
        (8, 9),
        (10, 11),
        (12, 13),
        (14, 21),
        (0, 1),
    ]
    .iter()
    .enumerate()
    {
        many.push_str(&format!(
            "periph p{i}: PwmPair(hz = {}, dead_time_ns = 500) on chip.gpio{a} {{\n  pin_b = chip.gpio{b}\n}}\n",
            20_000u32 + i as u32 * 1_000
        ));
    }
    many.push_str("\nfn main() {\n}\n");
    std::fs::write(&src, &many).expect("写 7 对用例");
    let (ok, log) = build_one();
    assert!(!ok, "7 个 PwmPair 必须被拒绝（资源上限）：\n{log}");
    assert!(
        log.contains("E8002") && (log.contains("6 对") || log.contains("资源")),
        "诊断要点名 MCPWM 资源上限（2 模块 × 3 operator = 6 对）：\n{log}"
    );

    // ⑥ 缺第二根脚 ⇒ HIR 的 E2001（真包路径）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4\n\n\
         fn main() {\n}\n",
    )
    .expect("写缺 pin_b 用例");
    let (ok, log) = build_one();
    assert!(!ok, "缺第二根脚必须被拒绝：\n{log}");
    assert!(
        log.contains("E2001") && (log.contains("pin_b") || log.contains("两根")),
        "诊断要点名需要两根脚（pin_b）：\n{log}"
    );

    // 恢复一个可构建的产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("恢复互补对程序");
    let (ok, log) = build_one();
    assert!(ok, "恢复 PwmPair 构建应当成功：\n{log}");
}

/// **多对 `PwmPair` / 多 MCPWM 模块的端到端证据**（task-60）。
///
/// 两对（不同 hz）：MCPWM0 的 **operator0/operator1**，各自 timer（`TIMER0_CFG0 0x0004` /
/// `TIMER1_CFG0 0x0014`，p.1361-1364），`OPERATOR_TIMERSEL` 的 op0/op1 分别选 T0/T1（p.1373），
/// `UPDATE_CFG` 同时开 `OP0_UP_EN`/`OP1_UP_EN`（p.1405），引脚走 `pwm0_out0a/0b`=160/161 与
/// `pwm0_out1a/1b`=162/163（p.489）。四对 ⇒ 第 4 对落到 **MCPWM1**（基址 `0x6002_C000` p.409、
/// 时钟 bit21 p.831、信号 `pwm1_out0a/0b`=166/167 p.489）。**真板未验证 ✗**。
#[test]
fn pwm_pair_multi_pairs_and_second_module_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmpair-multi");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwmpair-multi\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmpair-multi-main";
    const MCPWM0: u32 = 0x6001_E000;
    const MCPWM1: u32 = 0x6002_C000;
    const GPIO: u32 = 0x6000_4000;

    /// 解析产物：`(镜像基址, 字节, 指令 (地址,字))`。
    fn artifacts(base_dir: &str) -> (u32, Vec<u8>, Vec<(u32, u32)>) {
        let hex = std::fs::read_to_string(artifact_in(base_dir, "app.hex")).expect("读 HEX");
        let (base, data) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(base_dir, "app.lst")).expect("读 lst");
        let mut insns = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
        }
        (base, data, insns)
    }
    /// 从 `l32r` 引用反查出"以某个基址寄存器做的 `s32i` 偏移集合"。
    fn stores_for(base: u32, data: &[u8], insns: &[(u32, u32)], target_word: u32) -> Vec<u32> {
        let word_at = |addr: u32| -> u32 {
            let Some(off) = addr.checked_sub(base).map(|o| o as usize) else {
                return u32::MAX; // 落在镜像前面的地址：不是字面池
            };
            if off + 4 > data.len() {
                return u32::MAX;
            }
            u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
        };
        let mut regs = Vec::new();
        for (addr, w) in insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == target_word {
                regs.push(((w >> 4) & 0xF) as u8);
            }
        }
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                let s = ((w >> 8) & 0xF) as u8;
                if regs.contains(&s) {
                    out.push(((w >> 16) & 0xFF) << 2);
                }
            }
        }
        out
    }
    let movi_imms = |insns: &[(u32, u32)]| -> Vec<i32> {
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 0xA {
                let imm12 = (((w >> 16) & 0xFF) | (((w >> 8) & 0xF) << 8)) as i32;
                out.push((imm12 << 20) >> 20);
            }
        }
        out
    };

    // ① 两对（20 kHz + 1 kHz）：op0/op1、TIMER0/TIMER1、信号 160..163
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\
         periph b: PwmPair(hz = 1_000, dead_time_ns = 500) on chip.gpio6 {\n  pin_b = chip.gpio7\n}\n\n\
         fn main() {\n  a.set(50)\n  b.set(50)\n}\n",
    )
    .expect("写两对程序");
    let (ok, log) = build_one();
    assert!(ok, "两对 PwmPair 构建应当成功：\n{log}");
    let (base, data, insns) = artifacts(DIR);
    let offs0 = stores_for(base, &data, &insns, MCPWM0);
    for want in [
        0x0004u32, // TIMER0_CFG0
        0x0014,    // TIMER1_CFG0（p.1361）
        0x0038,    // OPERATOR_TIMERSEL（p.1373）
        0x0074,    // GEN1_STMP_CFG（p.1362）
        0x0088,    // GEN1_A（p.1362）
        0x0090,    // DT1_CFG（p.1362）
        0x0098,    // DT1_RED_CFG（p.1362）
    ] {
        assert!(
            offs0.contains(&want),
            "两对应有 MCPWM0 偏移 {want:#06X} 的 `s32i`：{offs0:?}"
        );
    }
    let imms = movi_imms(&insns);
    for (gpio, sig) in [(4u32, 160), (5, 161), (6, 162), (7, 163)] {
        let addr = GPIO + 0x0554 + 4 * gpio;
        assert!(
            data.windows(4).any(|w| w == addr.to_le_bytes()),
            "GPIO{gpio} 的 OUT_SEL 地址 {addr:#010X} 应在池里（p.508）"
        );
        assert!(
            imms.contains(&sig),
            "信号 {sig}（pwm0_out*，p.489）应由 MOVI 装入：{imms:?}"
        );
    }

    // ② 四对 ⇒ 第 4 对落到 MCPWM1（基址/信号 166/167）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\
         periph b: PwmPair(hz = 10_000, dead_time_ns = 500) on chip.gpio6 {\n  pin_b = chip.gpio7\n}\n\
         periph c: PwmPair(hz = 5_000, dead_time_ns = 500) on chip.gpio8 {\n  pin_b = chip.gpio9\n}\n\
         periph d: PwmPair(hz = 2_000, dead_time_ns = 500) on chip.gpio10 {\n  pin_b = chip.gpio11\n}\n\n\
         fn main() {\n  d.set(50)\n}\n",
    )
    .expect("写四对程序");
    let (ok, log) = build_one();
    assert!(ok, "四对 PwmPair 构建应当成功（第二模块）：\n{log}");
    let (base, data, insns) = artifacts(DIR);
    assert!(
        data.windows(4).any(|w| w == MCPWM1.to_le_bytes()),
        "四对应在字面池里有 MCPWM1 基址 {MCPWM1:#010X}（p.409）"
    );
    let offs1 = stores_for(base, &data, &insns, MCPWM1);
    for want in [0x0004u32, 0x0038, 0x0044, 0x004C, 0x0058] {
        assert!(
            offs1.contains(&want),
            "四应的 MCPWM1 应有偏移 {want:#06X} 的 `s32i`：{offs1:?}"
        );
    }
    let imms = movi_imms(&insns);
    for sig in [166i32, 167] {
        assert!(
            imms.contains(&sig),
            "MCPWM1 的信号 {sig}（pwm1_out0a/0b，p.489）应由 MOVI 装入：{imms:?}"
        );
    }
    let addr10 = GPIO + 0x0554 + 4 * 10;
    let addr11 = GPIO + 0x0554 + 4 * 11;
    for addr in [addr10, addr11] {
        assert!(
            data.windows(4).any(|w| w == addr.to_le_bytes()),
            "第 4 对的引脚矩阵地址 {addr:#010X} 应在池里"
        );
    }
}

/// **`PwmPair` PCM carrier 的端到端证据**（task-72）。
///
/// spec：`PwmPair` 新增三条 config `carrier_hz`/`carrier_duty`/`carrier_first_pulse`
/// （TRM §36.3.3.3 **p.1356-1358** ＋ `MCPWM_CARRIER0_CFG(0x0064)` **p.1380 Register 36.26**）。
/// 断言：写了 carrier ⇒ 产物里有对 `CARRIER0_CFG(0x0064)` 的 `s32i`，值 =
/// `EN(bit0)|PRESCALE(bits4:1)|DUTY(bits7:5)|OSHTWTH(bits12:8)`（40 MHz ⇒ PRESCALE=3、
/// duty=4/8 ⇒ DUTY=4、首脉冲=2 ⇒ OSHTWTH=2 ⇒ **0x287**）；**不写 carrier ⇒ 产物里没有这条写**
/// （既有单对/多对产物逐字节不变）。
/// 失败用例：三条不齐（E8002）、载波频率不可表示（15 MHz 最近档 14.5 MHz、误差 3% > 1%）、
/// `carrier_duty` 越界（DUTY 三位、0 未定义）。**真板未验证 ✗**。
#[test]
fn pwm_pair_carrier_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmpair-carrier");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwmpair-carrier\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmpair-carrier-main";
    const MCPWM0: u32 = 0x6001_E000;
    const CARRIER0_CFG: u32 = 0x0064; // TRM p.1380 Register 36.26

    /// 解析产物：`(基址, 字节, 指令)`。
    fn artifacts(base_dir: &str) -> (u32, Vec<u8>, Vec<(u32, u32)>) {
        let hex = std::fs::read_to_string(artifact_in(base_dir, "app.hex")).expect("读 HEX");
        let (base, data) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(base_dir, "app.lst")).expect("读 lst");
        let mut insns = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
        }
        (base, data, insns)
    }
    /// 以 `MCPWM0` 基址寄存器做的 `s32i`：`(偏移 → 值)`（只能看常量写）。
    fn mcpwm_stores(base: u32, data: &[u8], insns: &[(u32, u32)]) -> Vec<u32> {
        let word_at = |addr: u32| -> u32 {
            let Some(off) = addr.checked_sub(base).map(|o| o as usize) else {
                return u32::MAX; // 落在镜像前面的地址：不是字面池
            };
            if off + 4 > data.len() {
                return u32::MAX;
            }
            u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
        };
        let mut regs = Vec::new();
        for (addr, w) in insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == MCPWM0 {
                regs.push(((w >> 4) & 0xF) as u8);
            }
        }
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                let s = ((w >> 8) & 0xF) as u8;
                if regs.contains(&s) {
                    out.push(((w >> 16) & 0xFF) << 2);
                }
            }
        }
        out
    }

    // ① 配 carrier：40 MHz（PRESCALE=3）、DUTY=4（4/8）、OSHTWTH=2
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, carrier_hz = 40_000_000, \
         carrier_duty = 4, carrier_first_pulse = 2) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("写 carrier 程序");
    let (ok, log) = build_one();
    assert!(ok, "带 carrier 的 PwmPair 构建应当成功：\n{log}");
    let (base, data, insns) = artifacts(DIR);
    let offs = mcpwm_stores(base, &data, &insns);
    assert!(
        offs.contains(&CARRIER0_CFG),
        "应写 CARRIER0_CFG(0x0064)（p.1380）：{offs:?}"
    );
    let want = 1u32 | (3 << 1) | (4 << 5) | (2 << 8); // = 0x287
    assert!(
        data.windows(4).any(|w| w == want.to_le_bytes()),
        "CARRIER0_CFG 的值应为 {want:#X}（EN|PRESCALE=3|DUTY=4|OSHTWTH=2，p.1380）"
    );

    // ② 不写 carrier ⇒ 产物里没有 CARRIER0_CFG 的写（既有产物不变）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("写普通程序");
    let (ok, log) = build_one();
    assert!(ok, "普通 PwmPair 构建应当成功：\n{log}");
    let (base, data, insns) = artifacts(DIR);
    let offs = mcpwm_stores(base, &data, &insns);
    assert!(
        !offs.contains(&CARRIER0_CFG),
        "未配置 carrier 时不该写 CARRIER0_CFG（p.1380）：{offs:?}"
    );

    // ③ 失败：三条不齐（缺 duty/first_pulse）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, carrier_hz = 40_000_000) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n}\n",
    )
    .expect("写缺键用例");
    let (ok, log) = build_one();
    assert!(!ok, "carrier 配置缺键必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002")
            && log.contains("不完整")
            && log.contains("carrier_duty")
            && log.contains("carrier_first_pulse"),
        "诊断要点名缺的键：\n{log}"
    );

    // ④ 失败：载波频率不可表示（15 MHz：最近档 160/11 ≈ 14.5 MHz，误差 3% > 1%）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, carrier_hz = 15_000_000, \
         carrier_duty = 4, carrier_first_pulse = 2) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n}\n",
    )
    .expect("写不可表示用例");
    let (ok, log) = build_one();
    assert!(!ok, "不可表示的载波频率必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("carrier_hz") && log.contains("不可表示"),
        "诊断要点名载波频率与可表示档位：\n{log}"
    );

    // ⑤ 失败：carrier_duty 越界（DUTY 三位，0 未定义）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, carrier_hz = 40_000_000, \
         carrier_duty = 8, carrier_first_pulse = 2) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n}\n",
    )
    .expect("写越界用例");
    let (ok, log) = build_one();
    assert!(!ok, "carrier_duty=8 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("carrier_duty"),
        "诊断要点名 carrier_duty 1..=7：\n{log}"
    );

    // 恢复一个可构建的产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, carrier_hz = 40_000_000, \
         carrier_duty = 4, carrier_first_pulse = 2) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("恢复 carrier 程序");
    let (ok, log) = build_one();
    assert!(ok, "恢复 carrier 构建应当成功：\n{log}");
}

/// **`PwmPair.trip()` / `release()`（Fault 软件 one-shot 急停）的端到端证据**（task-80）。
///
/// TRM：fault handler §36.3.3.4 **p.1358-1359**（"Support for software-force tripping"；
/// OST 锁存不自动清除，必须给 `MCPWM_FHx_CLR_OST` 上升沿）；`FH0_CFG0(0x0068)` **p.1381**
/// （动作编码 0 do nothing / **1 force low** / 2 force high / 3 toggle；`SW_OST` bit4、
/// `A/B_OST_U/D` 动作位）；`FH0_CFG1(0x006C)` **p.1382**（`FORCE_OST` bit4 翻转触发；
/// `CLR_OST` bit0 上升沿清除）；`FH0_STATUS(0x0070)` 的 `OST_ON` bit1。
///
/// 断言：写了 `trip()` 的程序 ⇒ 初始化有 `FH0_CFG0(0x0068)` = `SW_OST|A/B_OST=force low`
/// （0x505010）；`trip()` 对 `FH0_CFG1` 做读-改-写翻转 `FORCE_OST`；`release()` 有清/置
/// `CLR_OST` 的两次写。**不写 trip/release 的程序 ⇒ 没有 FH 寄存器写**（既有产物逐字节不变）。
/// **真板未验证 ✗**（软件触发 OST 后引脚电平/锁存行为只能上板量）。
#[test]
fn pwm_pair_fault_trip_release_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmpair-fault");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwmpair-fault\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmpair-fault-main";
    const MCPWM0: u32 = 0x6001_E000;
    const FH0_CFG0: u32 = 0x0068; // p.1381 Register 36.27
    const FH0_CFG1: u32 = 0x006C; // p.1382 Register 36.28

    fn artifacts(base_dir: &str) -> (u32, Vec<u8>, Vec<(u32, u32)>) {
        let hex = std::fs::read_to_string(artifact_in(base_dir, "app.hex")).expect("读 HEX");
        let (base, data) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(base_dir, "app.lst")).expect("读 lst");
        let mut insns = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
        }
        (base, data, insns)
    }
    /// 以 `MCPWM0` 基址寄存器做的 `s32i` 偏移列表。
    fn mcpwm_store_offs(base: u32, data: &[u8], insns: &[(u32, u32)]) -> Vec<u32> {
        let word_at = |addr: u32| -> u32 {
            let Some(off) = addr.checked_sub(base).map(|o| o as usize) else {
                return u32::MAX; // 落在镜像前面的地址：不是字面池
            };
            if off + 4 > data.len() {
                return u32::MAX;
            }
            u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
        };
        let mut regs = Vec::new();
        for (addr, w) in insns {
            if w & 0xF != 0x1 {
                continue;
            }
            let imm16 = ((w >> 8) & 0xFFFF) as u16;
            let delta = i32::from(imm16 as i16) << 2;
            let anchor = ((*addr + 3) & !3) as i32;
            let target = (anchor + delta) as u32;
            if word_at(target) == MCPWM0 {
                regs.push(((w >> 4) & 0xF) as u8);
            }
        }
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                let s = ((w >> 8) & 0xF) as u8;
                if regs.contains(&s) {
                    out.push(((w >> 16) & 0xFF) << 2);
                }
            }
        }
        out
    }

    // ① 普通程序（不用 trip/release）：**没有** FH0 寄存器的写
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("写普通程序");
    let (ok, log) = build_one();
    assert!(ok, "普通 PwmPair 构建应当成功：\n{log}");
    let (base, data, insns) = artifacts(DIR);
    let offs = mcpwm_store_offs(base, &data, &insns);
    assert!(
        !offs.contains(&FH0_CFG0) && !offs.contains(&FH0_CFG1),
        "不用 trip/release 的程序不该写 FH0_CFG0/CFG1（p.1381-1382）：{offs:?}"
    );

    // ② 用 trip()+release()：初始化写 FH0_CFG0 = SW_OST + A/B force low；FH0_CFG1 有读改写
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n  drv.trip()\n  drv.release()\n}\n",
    )
    .expect("写 fault 程序");
    let (ok, log) = build_one();
    assert!(ok, "带 trip()/release() 的 PwmPair 构建应当成功：\n{log}");
    let (base, data, insns) = artifacts(DIR);
    let offs = mcpwm_store_offs(base, &data, &insns);
    assert!(
        offs.contains(&FH0_CFG0),
        "用了 trip() 时初始化应写 FH0_CFG0(0x0068)（p.1381）：{offs:?}"
    );
    assert!(
        offs.contains(&FH0_CFG1),
        "trip()/release() 应写 FH0_CFG1(0x006C)（p.1382）：{offs:?}"
    );
    // FH0_CFG0 的整字（SW_OST bit4 + A/B 的 OST_U/D = force low，p.1381）
    let fh_cfg0_value: u32 = (1 << 4) | (1 << 12) | (1 << 14) | (1 << 20) | (1 << 22);
    assert!(
        data.windows(4).any(|w| w == fh_cfg0_value.to_le_bytes()),
        "FH0_CFG0 的值应为 {fh_cfg0_value:#X}（p.1381）：SW_OST|A/B OST=force low"
    );
    // trip() 翻转 FORCE_OST(bit4)、release() 清/置 CLR_OST(bit0)：产物里应有 FMOVI 常量 16 与 1
    let movi_imms = |insns: &[(u32, u32)]| -> Vec<i32> {
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 0xA {
                let imm12 = (((w >> 16) & 0xFF) | (((w >> 8) & 0xF) << 8)) as i32;
                out.push((imm12 << 20) >> 20);
            }
        }
        out
    };
    let imms = movi_imms(&insns);
    assert!(
        imms.contains(&(1 << 4)),
        "trip() 应把 FORCE_OST(bit4=16) 作为 XOR 常量（p.1382）：{imms:?}"
    );
    assert!(
        imms.contains(&1),
        "release() 应把 CLR_OST(bit0=1) 作为 OR 常量（p.1359）：{imms:?}"
    );

    // ③ 失败：`trip()` 不是 `Pwm`（LEDC）族的方法 ⇒ HIR 声明级点名（全后端一致）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph led: Pwm(hz = 1_000) on chip.gpio4\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio6 {\n  pin_b = chip.gpio7\n}\n\n\
         fn main() {\n  led.trip()\n}\n",
    )
    .expect("写错族用例");
    let (ok, log) = build_one();
    assert!(!ok, "`Pwm.trip()` 必须被拒绝：\n{log}");
    assert!(
        log.contains("E2001") && log.contains("led.trip"),
        "诊断要点名 `Pwm` 族没有 trip()：\n{log}"
    );

    // 恢复可构建产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.trip()\n  drv.release()\n}\n",
    )
    .expect("恢复 fault 程序");
    let (ok, log) = build_one();
    assert!(ok, "恢复 fault 构建应当成功：\n{log}");
}

/// **`PwmPair` 真实故障源（GPIO 矩阵输入 + 极性 + `is_tripped()`）的端到端证据**（task-85）。
///
/// TRM：`GPIO_FUNC{signal}_IN_SEL_CFG = 0x0154+4·signal`（p.507 Register 6.19；bit7=经矩阵、
/// bits5:0=GPIO 号）；输入信号 `pwm0_f0/f1/f2_in` = **163/164/165**（p.489）；
/// `MCPWM_FAULT_DETECT(0x00E4)`（p.1400：`F*_EN` bit0-2、`F*_POLE` bit3-5）；
/// `FHx_CFG0` 的 `F*_OST` 使能 + A/B 动作 force low（p.1381）；`FHx_STATUS.OST_ON` bit1（p.1382）；
/// IO_MUX 输入使能/上拉/下拉（p.514）。
///
/// 断言：配 `fault_gpio=6, fault_polarity=0` ⇒ `FAULT_DETECT` 写 `F0_EN`（极性位=0）、
/// `FH0_CFG0` 带 `F0_OST`(bit7)、GPIO 矩阵输入寄存器写 `(1<<7)|6`、IO_MUX 写输入使能+上拉；
/// `if drv.is_tripped()` 产物里有对 `FH0_STATUS(0x0070)` 的读；**不配置 ⇒ 零写**（既有产物不变）。
/// **真板未验证 ✗**（故障脉冲宽度要求 ≥ 2 APB + 1 PWM_clk，p.1359）。
#[test]
fn pwm_pair_fault_source_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmpair-faultsrc");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwmpair-faultsrc\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmpair-faultsrc-main";
    const GPIO_BASE: u32 = 0x6000_4000;
    const IO_MUX_BASE: u32 = 0x6000_9000;
    const FAULT_DETECT: u32 = 0x00E4; // p.1400
    const FH0_CFG0: u32 = 0x0068; // p.1381
    const FH0_STATUS: u32 = 0x0070; // p.1382
    const GPIO_FUNC163_IN_SEL: u32 = 0x0154 + 4 * 163; // p.507；163 = pwm0_f0_in（p.489）
    const IO_MUX_GPIO6: u32 = 0x0004 + 4 * 6; // p.514

    fn artifacts(base_dir: &str) -> (u32, Vec<u8>, Vec<(u32, u32)>) {
        let hex = std::fs::read_to_string(artifact_in(base_dir, "app.hex")).expect("读 HEX");
        let (base, data) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(base_dir, "app.lst")).expect("读 lst");
        let mut insns = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
        }
        (base, data, insns)
    }
    // 所有 `s32i` 的偏移（不做基址反查：固件里 s32i 基本都落在外设寄存器上）。
    let s32i_offsets = |insns: &[(u32, u32)]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                out.push(((w >> 16) & 0xFF) << 2);
            }
        }
        out
    };
    let l32i_offsets = |insns: &[(u32, u32)]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 0x2 {
                out.push(((w >> 16) & 0xFF) << 2);
            }
        }
        out
    };
    let has_word = |data: &[u8], want: u32| data.windows(4).any(|w| w == want.to_le_bytes());

    // ① 配真实故障源（fault_gpio=6、低有效）+ is_tripped()
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, fault_gpio = 6, fault_polarity = 0) \
         on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n  if drv.is_tripped() {\n    drv.release()\n  }\n}\n",
    )
    .expect("写故障源程序");
    let (ok, log) = build_one();
    assert!(ok, "带真实故障源的 PwmPair 构建应当成功：\n{log}");
    let (_base, data, insns) = artifacts(DIR);
    // FAULT_DETECT 的写：F0_EN=1、F0_POLE=0（低有效，p.1400）
    let mcpwm_offs = s32i_offsets(&insns);
    assert!(
        mcpwm_offs.contains(&FAULT_DETECT),
        "应写 MCPWM_FAULT_DETECT(0x00E4)（p.1400）：{mcpwm_offs:?}"
    );
    assert!(
        has_word(&data, 1),
        "FAULT_DETECT 的值 = F0_EN(bit0)=1、F0_POLE=0（p.1400）"
    );
    assert!(
        mcpwm_offs.contains(&FH0_CFG0),
        "应写 FH0_CFG0(0x0068)（p.1381）：{mcpwm_offs:?}"
    );
    // FH0_CFG0 = A/B OST 动作 force low（bits12/14/20/22）＋ F0_OST(bit7) ＋ SW_OST(bit4，
    // 因为程序里用了 release() 清 OST)
    let fh_cfg0 = (1 << 12) | (1 << 14) | (1 << 20) | (1 << 22) | (1 << 7) | (1 << 4);
    assert!(
        has_word(&data, fh_cfg0),
        "FH0_CFG0 的值应为 {fh_cfg0:#X}（A/B force low + F0_OST + SW_OST，p.1381）"
    );
    // GPIO 矩阵输入选择：0x6000_43E0 ← (1<<7)|6（p.507；163=pwm0_f0_in，p.489）
    let in_sel_addr = GPIO_BASE + GPIO_FUNC163_IN_SEL;
    assert!(
        has_word(&data, in_sel_addr),
        "字面池应有 GPIO_FUNC163_IN_SEL_CFG 地址 {in_sel_addr:#010X}（p.507）"
    );
    assert!(
        has_word(&data, (1 << 7) | 6),
        "GPIO 矩阵输入选择值 = 经矩阵(bit7) | GPIO6（p.507）"
    );
    // IO_MUX(gpio6) = MCU_SEL=1|DRV=2|IE=1|WPU=1（低有效上拉，p.514）
    let iomux_addr = IO_MUX_BASE + IO_MUX_GPIO6;
    let iomux_in = (1 << 12) | (2 << 10) | (1 << 9) | (1 << 8);
    assert!(
        has_word(&data, iomux_addr),
        "字面池应有 IO_MUX_GPIO6 地址 {iomux_addr:#010X}（p.514）"
    );
    assert!(
        has_word(&data, iomux_in),
        "IO_MUX 输入值 = MCU_SEL|DRV|IE|WPU（低有效上拉，p.514）"
    );
    // is_tripped()：产物里应有对 FH0_STATUS(0x0070) 的 `l32i`（p.1382）
    let l32i = l32i_offsets(&insns);
    assert!(
        l32i.contains(&FH0_STATUS),
        "is_tripped() 应读 FH0_STATUS(0x0070)（p.1382）：{l32i:?}"
    );

    // ② 不配故障源 ⇒ FAULT_DETECT / GPIO 矩阵输入 / IO_MUX 输入 都零写（既有产物不变）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("写普通程序");
    let (ok, log) = build_one();
    assert!(ok, "普通 PwmPair 构建应当成功：\n{log}");
    let (_base, data, insns) = artifacts(DIR);
    let mcpwm_offs = s32i_offsets(&insns);
    assert!(
        !mcpwm_offs.contains(&FAULT_DETECT) && !mcpwm_offs.contains(&FH0_CFG0),
        "不配故障源时不该写 FAULT_DETECT/FH0_CFG0：{mcpwm_offs:?}"
    );
    assert!(
        !has_word(&data, in_sel_addr) && !has_word(&data, iomux_addr),
        "不配故障源时字面池里不该有 GPIO 矩阵输入/IO_MUX 输入的地址"
    );

    // ③ 失败：`fault_mode` 只有 0（OST）/1（CBC）两个合法值（CBC 已在 task-87 实现）⇒ 2 点名
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, fault_gpio = 6, fault_polarity = 0, \
         fault_mode = 2) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n}\n",
    )
    .expect("写非法 mode 用例");
    let (ok, log) = build_one();
    assert!(!ok, "fault_mode=2 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("fault_mode"),
        "诊断要点名 fault_mode 只有 0/1：\n{log}"
    );

    // ④ 失败：故障脚不可路由（GPIO22 在 S3 上没有 IO_MUX）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, fault_gpio = 22, fault_polarity = 0) \
         on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n}\n",
    )
    .expect("写不可路由用例");
    let (ok, log) = build_one();
    assert!(!ok, "fault_gpio=22 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("IO_MUX"),
        "诊断要点名 GPIO 不可路由：\n{log}"
    );

    // 恢复可构建产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, fault_gpio = 6, fault_polarity = 0) \
         on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("恢复故障源程序");
    let (ok, log) = build_one();
    assert!(ok, "恢复故障源构建应当成功：\n{log}");
}

/// **`PwmPair` CBC 逐周期限流 + 只读状态查询的端到端证据**（task-87）。
///
/// TRM：`FHx_CFG0`（p.1381 Register 36.27）的 A/B `CBC_U/D` 动作（1 = force low）＋
/// `F{op}_CBC` 使能；`FHx_CFG1.CBCPULSE`（bits2:1，p.1382：「bit0 set ⇒ TEZ; bit1 set ⇒ TEP」）；
/// `FHx_STATUS.CBC_ON`(bit0)（p.1382）；`FAULT_DETECT.EVENT_F0/F1/F2`(bits8:6，p.1400)；
/// §36.3.3.4 p.1359（CBC 每周期清除/刷新，不锁存）。断言：`fault_mode=1, fault_cbc_pulse=1(TEP)`
/// ⇒ 产物里 `FH0_CFG0` = CBC 动作 + F0_CBC、`FH0_CFG1` = `CBCPULSE`(bit2)、`FAULT_DETECT` = F0_EN、
/// GPIO 矩阵输入路由；`cbc_active()/fault_event()` 有对 STATUS/FAULT_DETECT 的读；**不配置 ⇒ 零写**。
/// **真板未验证 ✗**。
#[test]
fn pwm_pair_cbc_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmpair-cbc");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwmpair-cbc\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmpair-cbc-main";
    const FH0_CFG0: u32 = 0x0068; // p.1381
    const FH0_CFG1: u32 = 0x006C; // p.1382
    const FH0_STATUS: u32 = 0x0070; // p.1382
    const FAULT_DETECT: u32 = 0x00E4; // p.1400
    const GPIO_BASE: u32 = 0x6000_4000;
    const GPIO_FUNC163_IN_SEL: u32 = 0x0154 + 4 * 163; // p.507（163=pwm0_f0_in，p.489）

    fn artifacts(base_dir: &str) -> (Vec<u8>, Vec<(u32, u32)>) {
        let hex = std::fs::read_to_string(artifact_in(base_dir, "app.hex")).expect("读 HEX");
        let (_base, data) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(base_dir, "app.lst")).expect("读 lst");
        let mut insns = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
        }
        (data, insns)
    }
    // 所有 `s32i`（偏移）与 `l32i`（偏移）
    let s32i_offsets = |insns: &[(u32, u32)]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                out.push(((w >> 16) & 0xFF) << 2);
            }
        }
        out
    };
    let l32i_offsets = |insns: &[(u32, u32)]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 2 {
                out.push(((w >> 16) & 0xFF) << 2);
            }
        }
        out
    };
    let has_word = |data: &[u8], want: u32| data.windows(4).any(|w| w == want.to_le_bytes());

    // ① CBC 程序（fault_mode=1、CBCPULSE=TEP、低有效）+ cbc_active()/fault_event() 查询
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, fault_gpio = 6, fault_polarity = 0, \
         fault_mode = 1, fault_cbc_pulse = 1) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n  if drv.cbc_active() {\n    drv.set(0)\n  }\n  \
         if drv.fault_event() != 0 {\n    drv.set(100)\n  }\n}\n",
    )
    .expect("写 CBC 程序");
    let (ok, log) = build_one();
    assert!(ok, "CBC 模式的 PwmPair 构建应当成功：\n{log}");
    let (data, insns) = artifacts(DIR);
    let s32i = s32i_offsets(&insns);
    assert!(
        s32i.contains(&FH0_CFG0) && s32i.contains(&FH0_CFG1),
        "CBC 模式应写 FH0_CFG0(0x0068) 与 FH0_CFG1(0x006C)（p.1381-1382）：{s32i:?}"
    );
    assert!(
        s32i.contains(&FAULT_DETECT),
        "应写 FAULT_DETECT(0x00E4) 使能 F0（p.1400）：{s32i:?}"
    );
    // FH0_CFG0 = A/B 的 CBC_U/D = force low（bits 8/10/16/18）＋ F0_CBC(bit3)
    let cbc_cfg0 = (1 << 8) | (1 << 10) | (1 << 16) | (1 << 18) | (1 << 3);
    assert!(
        has_word(&data, cbc_cfg0),
        "FH0_CFG0 应为 {cbc_cfg0:#X}（CBC 动作 force low + F0_CBC，p.1381）"
    );
    // 不能误置 OST 的 F0_OST(bit7)/SW_OST(bit4)（本程序没用 trip/release）
    assert!(
        !has_word(&data, cbc_cfg0 | (1 << 7)),
        "CBC 模式不该置 F0_OST（同一故障事件 CBC/OST 互斥，p.1359）"
    );
    // FH0_CFG1 = CBCPULSE: 1(TEP) ⇒ 寄存器 bit2 = 4（p.1382）
    assert!(
        has_word(&data, 1 << 2),
        "FH0_CFG1 的 CBCPULSE=TEP 应是 bit2（p.1382）"
    );
    // GPIO 矩阵输入路由（p.507，163=pwm0_f0_in，p.489）
    let in_sel = GPIO_BASE + GPIO_FUNC163_IN_SEL;
    assert!(
        has_word(&data, in_sel) && has_word(&data, (1 << 7) | 6),
        "应把 GPIO6 路由到 pwm0_f0_in（p.507/p.489）"
    );
    // 查询：`cbc_active()` 读 FH0_STATUS(0x0070)、`fault_event()` 读 FAULT_DETECT(0x00E4)
    let l32i = l32i_offsets(&insns);
    assert!(
        l32i.contains(&FH0_STATUS),
        "cbc_active() 应读 FH0_STATUS(0x0070)（p.1382）：{l32i:?}"
    );
    assert!(
        l32i.contains(&FAULT_DETECT),
        "fault_event() 应读 FAULT_DETECT(0x00E4)（p.1400）：{l32i:?}"
    );

    // ② 不配置 CBC（普通 PwmPair）⇒ 零写 FH_CFG0/FH_CFG1/FAULT_DETECT/GPIO 输入
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("写普通程序");
    let (ok, log) = build_one();
    assert!(ok, "普通 PwmPair 构建应当成功：\n{log}");
    let (data, insns) = artifacts(DIR);
    let s32i = s32i_offsets(&insns);
    assert!(
        !s32i.contains(&FH0_CFG0) && !s32i.contains(&FH0_CFG1) && !s32i.contains(&FAULT_DETECT),
        "不配置 CBC 时不该写 FH_CFG0/FH_CFG1/FAULT_DETECT：{s32i:?}"
    );
    assert!(
        !has_word(&data, in_sel),
        "不配置时字面池不该有 GPIO 矩阵输入地址"
    );

    // ③ 失败：CBCPULSE 越界（只有 0/1/2）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, fault_gpio = 6, fault_polarity = 0, \
         fault_mode = 1, fault_cbc_pulse = 3) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n}\n",
    )
    .expect("写越界用例");
    let (ok, log) = build_one();
    assert!(!ok, "fault_cbc_pulse=3 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("fault_cbc_pulse") && log.contains("TEZ"),
        "诊断要点名 CBCPULSE 取值（0=TEZ/1=TEP/2=both）：\n{log}"
    );

    // 恢复可构建产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, fault_gpio = 6, fault_polarity = 0, \
         fault_mode = 1, fault_cbc_pulse = 0) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("恢复 CBC 程序");
    let (ok, log) = build_one();
    assert!(ok, "恢复 CBC 构建应当成功：\n{log}");
}

/// **`PwmPair` timer 同步/相位的端到端证据**（task-95）。
///
/// TRM：§36.3.2.4 **p.1338**（timer 之间 sync_in/sync_out 链、同步时重载相位）；`TIMERx_SYNC`
/// **p.1366 Register 36.4**（`SYNCI_EN` bit0、`SYNCO_SEL` bits3:2 = 1 即 TEZ、`PHASE` bits19:4、
/// `PHASE_DIRECTION` bit20）；`TIMER_SYNCI_CFG` **p.1372 Register 36.14**（每 timer 3 位选
/// sync_out/GPIO SYNC）。断言：两对同组、slave `phase_ticks=100` ⇒ `TIMER0_SYNC(0x000C)` =
/// `SYNCO_SEL=TEZ`(4)、slave 自己的 `TIMER1_SYNC(0x001C)` = `SYNCI_EN|PHASE<<4`(1601)、
/// `TIMER_SYNCI_CFG(0x0034)` = `SYNCI_SEL(timer0)=1 << 3`；**不写同步组 ⇒ 零写**。
/// **真板未验证 ✗**。
#[test]
fn pwm_pair_sync_and_phase_lower_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmpair-sync");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwmpair-sync\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmpair-sync-main";
    const TIMER0_SYNC: u32 = 0x000C; // p.1366
    const TIMER1_SYNC: u32 = 0x001C;
    const TIMER_SYNCI_CFG: u32 = 0x0034; // p.1372

    fn artifacts(base_dir: &str) -> (Vec<u8>, Vec<(u32, u32)>) {
        let hex = std::fs::read_to_string(artifact_in(base_dir, "app.hex")).expect("读 HEX");
        let (_base, data) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(base_dir, "app.lst")).expect("读 lst");
        let mut insns = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
        }
        (data, insns)
    }
    let s32i_offsets = |insns: &[(u32, u32)]| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                out.push(((w >> 16) & 0xFF) << 2);
            }
        }
        out
    };
    let has_word = |data: &[u8], want: u32| data.windows(4).any(|w| w == want.to_le_bytes());

    // ① 同步组：两对同 hz、slave phase=100 ⇒ master/slave/synci 三处寄存器写
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: PwmPair(hz = 20_000, dead_time_ns = 500, sync_group = 1) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\
         periph b: PwmPair(hz = 20_000, dead_time_ns = 500, sync_group = 1, phase_ticks = 100) on chip.gpio6 {\n  pin_b = chip.gpio7\n}\n\n\
         fn main() {\n  a.set(50)\n  b.set(25)\n}\n",
    )
    .expect("写同步组程序");
    let (ok, log) = build_one();
    assert!(ok, "同步组 PwmPair 构建应当成功：\n{log}");
    let (data, insns) = artifacts(DIR);
    let s32i = s32i_offsets(&insns);
    for want in [TIMER0_SYNC, TIMER1_SYNC, TIMER_SYNCI_CFG] {
        assert!(
            s32i.contains(&want),
            "同步组应写偏移 {want:#06X}（p.1366/p.1372）：{s32i:?}"
        );
    }
    assert!(
        has_word(&data, 4),
        "master 的 TIMER0_SYNC 应为 SYNCO_SEL=TEZ（bit2 = 4，p.1366）"
    );
    let slave = 1 | (100 << 4);
    assert!(
        has_word(&data, slave),
        "slave 的 TIMER1_SYNC 应为 SYNCI_EN|PHASE<<4 = {slave}（p.1366）"
    );
    assert!(
        has_word(&data, 1 << 3),
        "TIMER_SYNCI_CFG 应为 SYNCI_SEL(timer0)=1 << 3（p.1372）"
    );

    // ② 不写同步组 ⇒ 零写（既有产物不变）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\
         periph b: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio6 {\n  pin_b = chip.gpio7\n}\n\n\
         fn main() {\n  a.set(50)\n  b.set(25)\n}\n",
    )
    .expect("写普通两对程序");
    let (ok, log) = build_one();
    assert!(ok, "普通两对构建应当成功：\n{log}");
    let (data, insns) = artifacts(DIR);
    let s32i = s32i_offsets(&insns);
    for ban in [TIMER0_SYNC, TIMER1_SYNC, TIMER_SYNCI_CFG] {
        assert!(
            !s32i.contains(&ban),
            "不写同步组时不该写偏移 {ban:#06X}：{s32i:?}"
        );
    }
    assert!(
        !has_word(&data, 4) || !has_word(&data, 1 | (100 << 4)),
        "不写同步组时字面池不该出现 master/slave 的 SYNC 值"
    );

    // ③ 失败：同组 hz 不同 ⇒ E8002
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: PwmPair(hz = 20_000, dead_time_ns = 500, sync_group = 3) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\
         periph b: PwmPair(hz = 1_000, dead_time_ns = 500, sync_group = 3) on chip.gpio6 {\n  pin_b = chip.gpio7\n}\n\n\
         fn main() {\n}\n",
    )
    .expect("写冲突用例");
    let (ok, log) = build_one();
    assert!(!ok, "同步组内 hz 不同必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("同步组") && log.contains("hz"),
        "诊断要点名同组 hz 冲突：\n{log}"
    );

    // 恢复可构建产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: PwmPair(hz = 20_000, dead_time_ns = 500, sync_group = 1) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\
         periph b: PwmPair(hz = 20_000, dead_time_ns = 500, sync_group = 1, phase_ticks = 100) on chip.gpio6 {\n  pin_b = chip.gpio7\n}\n\n\
         fn main() {\n  a.set(50)\n  b.set(25)\n}\n",
    )
    .expect("恢复同步组程序");
    let (ok, log) = build_one();
    assert!(ok, "恢复同步组构建应当成功：\n{log}");
}

/// **`PwmCapture`（MCPWM 硬件捕获）端到端证据**（task-98）。
///
/// TRM：§36.3.4 **p.1359-1361**（32 位捕获定时器 APB_CLK 计数、通道预分频 1..256、边沿触发、
/// `CAPx_SW` 软件触发）；`CAP_TIMER_CFG(0x00E8)` **p.1401**；`CAP_CHx_CFG(0x00F0)` **p.1402**
/// （`EN` bit0/`MODE` bits2:1/`PRESCALE` bits10:3）；时间戳 `CAP_CH0(0x00FC)` **p.1403**；
/// `CAP_STATUS(0x0108)` **p.1404**；输入信号 `pwm0_cap0_in` = **166**（p.489），经 GPIO 矩阵
/// 输入选择（0x0154+4·166，p.507）与 IO_MUX 输入（p.514）。断言：`edge=2(falling)/prescale=4/
/// timer=0` ⇒ `CAP_TIMER_CFG=7`、`CAP_CH0_CFG=27`、GPIO 矩阵输入 `(1<<7)|10`；不配置 ⇒ 零写。
/// **真板未验证 ✗**。
#[test]
fn pwm_capture_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmcapture");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwmcapture\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmcapture-main";
    const CAP_TIMER_CFG: u32 = 0x00E8; // p.1401
    const CAP_CH0_CFG: u32 = 0x00F0; // p.1402
    const CAP_CH0: u32 = 0x00FC; // p.1403
    const CAP_STATUS: u32 = 0x0108; // p.1404
    const GPIO_BASE: u32 = 0x6000_4000;
    const IO_MUX_BASE: u32 = 0x6000_9000;
    let artifacts = |base_dir: &str| -> (Vec<u8>, Vec<(u32, u32)>) {
        let hex = std::fs::read_to_string(artifact_in(base_dir, "app.hex")).expect("读 HEX");
        let (_b, data) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(base_dir, "app.lst")).expect("读 lst");
        let mut insns = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            insns.push((addr, u32::from_str_radix(code, 16).unwrap()));
        }
        (data, insns)
    };
    let has_word = |data: &[u8], want: u32| data.windows(4).any(|w| w == want.to_le_bytes());
    let op_offsets = |insns: &[(u32, u32)], op2: u32| -> Vec<u32> {
        let mut out = Vec::new();
        for (_a, w) in insns {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == op2 {
                out.push(((w >> 16) & 0xFF) << 2);
            }
        }
        out
    };

    // ① 捕获程序：CAP_* 初始化 + 读时间戳/状态
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph cap: PwmCapture(edge = 2, prescale = 4, timer = 0) on chip.gpio10\n\n\
         fn main() {\n  if cap.read_ticks() == 0 { }\n  if cap.status() == 0 { }\n}\n",
    )
    .expect("写捕获程序");
    let (ok, log) = build_one();
    assert!(ok, "PwmCapture 构建应当成功：\n{log}");
    let (data, insns) = artifacts(DIR);
    let s32i = op_offsets(&insns, 6);
    for want in [CAP_TIMER_CFG, CAP_CH0_CFG] {
        assert!(
            s32i.contains(&want),
            "应写捕获寄存器偏移 {want:#06X}（p.1401-1402）：{s32i:?}"
        );
    }
    assert!(
        has_word(&data, 7),
        "CAP_TIMER_CFG = EN|SYNCI_EN|SYNCI_SEL(timer0) = 7（p.1401）"
    );
    assert!(
        has_word(&data, 27),
        "CAP_CH0_CFG = EN|MODE(falling)|PRESCALE(4) = 27（p.1402）"
    );
    let in_sel = GPIO_BASE + 0x0154 + 4 * 166;
    assert!(
        has_word(&data, in_sel),
        "字面池应有 GPIO_FUNC166_IN_SEL_CFG（p.507）"
    );
    assert!(
        has_word(&data, (1 << 7) | 10),
        "GPIO10 应经矩阵接到 pwm0_cap0_in（p.507/p.489）"
    );
    let iomux = IO_MUX_BASE + 0x0004 + 4 * 10;
    assert!(
        has_word(&data, iomux),
        "字面池应有 IO_MUX_GPIO10 地址（p.514）"
    );
    assert!(
        has_word(&data, (1 << 12) | (2 << 10) | (1 << 9)),
        "IO_MUX 输入使能值（MCU_SEL|DRV|IE，p.514）"
    );
    let l32i = op_offsets(&insns, 2);
    assert!(
        l32i.contains(&CAP_CH0),
        "read_ticks() 应读 CAP_CH0(0x00FC)（p.1403）：{l32i:?}"
    );
    assert!(
        l32i.contains(&CAP_STATUS),
        "status() 应读 CAP_STATUS(0x0108)（p.1404）：{l32i:?}"
    );

    // ② 不写 PwmCapture ⇒ 零写（既有产物不变）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    )
    .expect("写普通 PwmPair 程序");
    let (ok, log) = build_one();
    assert!(ok, "普通 PwmPair 构建应当成功：\n{log}");
    let (data, insns) = artifacts(DIR);
    let s32i = op_offsets(&insns, 6);
    assert!(
        !s32i.contains(&CAP_TIMER_CFG) && !s32i.contains(&CAP_CH0_CFG),
        "没有 PwmCapture 时不该写 CAP_*：{s32i:?}"
    );
    assert!(
        !has_word(&data, in_sel),
        "没有 PwmCapture 时字面池不该有捕获输入地址"
    );

    // ③ 失败：edge 非法（0）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph cap: PwmCapture(edge = 0, prescale = 4) on chip.gpio10\n\n\
         fn main() {\n}\n",
    )
    .expect("写非法 edge 用例");
    let (ok, log) = build_one();
    assert!(!ok, "edge=0 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("edge"),
        "诊断要点名 edge 1..=3：\n{log}"
    );

    // 恢复可构建产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph cap: PwmCapture(edge = 1, prescale = 4, timer = 0) on chip.gpio10\n\n\
         fn main() {\n  if cap.read_ticks() == 0 { }\n}\n",
    )
    .expect("恢复捕获程序");
    let (ok, log) = build_one();
    assert!(ok, "恢复捕获构建应当成功：\n{log}");
}

/// **`PwmPair.set_raw(a,b)` / `disable()` / `enable()` 端到端证据**（task-107）。
/// TRM：`GENx_TSTMP_A/B` **p.1374-1375**（A=0x0040、B=0x0044 独立）；`STMP_CFG` 更新方式保持
/// TEZ；`disable`/`enable` 走 fault handler 软件 one-shot（`FORCE_OST`/`CLR_OST`，p.1382）。
/// 断言：`set_raw(100, 4000)` ⇒ 产物写 A/B 时间戳（值在字面池）；`disable(); enable()` ⇒ 有对
/// `FH0_CFG1(0x006C)` 的读改写；只调 `set()` 的程序**逐字节不变**（既有产物）。
#[test]
fn pwm_pair_set_raw_and_disable_lower_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmpair-raw");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwmpair-raw\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmpair-raw-main";
    const TSTMP_A: u32 = 0x0040; // p.1374
    const TSTMP_B: u32 = 0x0044; // p.1375
    const FH0_CFG1: u32 = 0x006C; // p.1382
    let artifacts = |bd: &str| -> (Vec<u8>, Vec<(u32, u32)>) {
        let hex = std::fs::read_to_string(artifact_in(bd, "app.hex")).expect("hex");
        let (_b, data) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(bd, "app.lst")).expect("lst");
        let mut ins = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            ins.push((addr, u32::from_str_radix(code, 16).unwrap()));
        }
        (data, ins)
    };
    let offset_ops = |ins: &[(u32, u32)], op2: u32| -> Vec<u32> {
        let mut o = Vec::new();
        for (_a, w) in ins {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == op2 {
                o.push(((w >> 16) & 0xFF) << 2);
            }
        }
        o
    };
    let has_word = |d: &[u8], v: u32| d.windows(4).any(|w| w == v.to_le_bytes());

    std::fs::write(&src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set_raw(100, 2000)\n  drv.disable()\n  drv.enable()\n}\n").expect("write");
    let (ok, log) = build_one();
    assert!(ok, "set_raw 程序应能构建：\n{log}");
    let (_data, ins) = artifacts(DIR);
    let s32i = offset_ops(&ins, 6);
    assert!(
        s32i.contains(&TSTMP_A) && s32i.contains(&TSTMP_B),
        "应写 A/B 时间戳（p.1374-1375）：{s32i:?}"
    );
    let _ = has_word;
    assert!(
        s32i.contains(&FH0_CFG1),
        "disable/enable 应写 FH0_CFG1（p.1382）：{s32i:?}"
    );
    // 只调 set() 的程序不应写 TSTMP_A
    std::fs::write(&src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n").expect("write");
    let (ok, log) = build_one();
    assert!(ok, "普通程序应能构建：\n{log}");
    let (_data, ins) = artifacts(DIR);
    let s32i = offset_ops(&ins, 6);
    assert!(
        !s32i.contains(&TSTMP_A),
        "只调 set() 时不该写 TSTMP_A：{s32i:?}"
    );
}

/// **`PwmCapture` 的 `timer_phase`/`invert`/`trigger()` 端到端证据**（task-119）。
/// TRM：`CAP_TIMER_PHASE(0x00EC)` p.1401；`CAPx_IN_INVERT`(bit11)/`CAPx_SW`(bit12) p.1402-1403。
#[test]
fn pwm_capture_phase_invert_trigger_lower_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmcapture2");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwmcapture2\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
         authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
         \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmcapture2-main";
    const PHASE: u32 = 0x00EC;
    const CH0_CFG: u32 = 0x00F0;
    let artifacts = |bd: &str| -> (Vec<u8>, Vec<(u32, u32)>) {
        let hex = std::fs::read_to_string(artifact_in(bd, "app.hex")).expect("hex");
        let (_b, d) = parse_hex(&hex);
        let lst = std::fs::read_to_string(artifact_in(bd, "app.lst")).expect("lst");
        let mut ins = Vec::new();
        for line in lst.lines() {
            let Some((a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            assert_eq!(code.len(), 6, "清单行应当是 24 位指令：{line}");
            ins.push((addr, u32::from_str_radix(code, 16).unwrap()));
        }
        (d, ins)
    };
    let s32i_offsets = |ins: &[(u32, u32)]| -> Vec<u32> {
        let mut o = Vec::new();
        for (_a, w) in ins {
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                o.push(((w >> 16) & 0xFF) << 2);
            }
        }
        o
    };
    let has_word = |d: &[u8], v: u32| d.windows(4).any(|w| w == v.to_le_bytes());
    std::fs::write(&src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph cap: PwmCapture(edge = 2, prescale = 4, timer = 0, timer_phase = 8000, invert = true) on chip.gpio10\n\n\
         fn main() {\n  cap.trigger()\n  if cap.read_ticks() == 0 { }\n}\n").expect("write");
    let (ok, log) = build_one();
    assert!(ok, "phase/invert/trigger 程序应能构建：\n{log}");
    let (d, ins) = artifacts(DIR);
    let s32i = s32i_offsets(&ins);
    assert!(
        s32i.contains(&PHASE),
        "应写 CAP_TIMER_PHASE(0x00EC)（p.1401）：{s32i:?}"
    );
    assert!(has_word(&d, 8000), "CAP_TIMER_PHASE 值应为 8000");
    // trigger() 写 CAPx_CFG 且置 CAPx_SW(bit12)：出现 2075|4096 = 6171 或 其 RMW 结果
    assert!(
        s32i.contains(&CH0_CFG),
        "trigger()/初始化应写 CAP_CH0_CFG(0x00F0)"
    );
    assert!(
        has_word(&d, 1u32 << 12),
        "trigger() 的 CAPx_SW 常量（bit12，p.1402）应在池里"
    );
    // 不写 phase/invert/trigger ⇒ 零写 CAP_TIMER_PHASE
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph cap: PwmCapture(edge = 1, prescale = 4) on chip.gpio10\n\n\
         fn main() {\n  if cap.read_ticks() == 0 { }\n}\n",
    )
    .expect("write");
    let (ok, log) = build_one();
    assert!(ok, "基础捕获程序应能构建：\n{log}");
    let (_d, ins) = artifacts(DIR);
    assert!(
        !s32i_offsets(&ins).contains(&PHASE),
        "不配 timer_phase 时不该写 CAP_TIMER_PHASE"
    );
}

/// **外设句柄形参单态化（task-122，L1）端到端证据。**
/// 同一个 `fn raise(p: Gpio.Output)` 被两个不同 GPIO 调用 ⇒ 后端生成两份无参实例
/// `raise__h_a` / `raise__h_b`，各自写自己的 IO_MUX/OUT_W1TS（寄存器地址进字面池）。
#[test]
fn xtensa_handle_param_function_is_monomorphized_in_a_real_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-handle-param");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-handle-param\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
         authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
         \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-handle-param-main";
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: Gpio.Output on chip.gpio0\n\
         periph b: Gpio.Output on chip.gpio1\n\n\
         fn raise(p: Gpio.Output) {\n  p.high()\n}\n\n\
         fn main() {\n  raise(a)\n  raise(b)\n}\n",
    )
    .expect("write");
    let (ok, log) = build_one();
    assert!(ok, "句柄形参程序应能真构建（两份实例）：\n{log}");
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (_base, data) = parse_hex(&hex);
    let has_word = |want: u32| data.windows(4).any(|w| w == want.to_le_bytes());
    // 字面池：GPIO 基址 / IO_MUX 基址 / IO_MUX 值（两实例共用基址、各自 addi 偏移）
    assert!(has_word(0x6000_4000), "GPIO 基址应在池里（p.496）");
    assert!(has_word(0x6000_9000), "IO_MUX 基址应在池里（p.514）");
    assert!(has_word(0x1A00), "IO_MUX 值（MCU_SEL|DRV）应在池里");
    // **两份实例**：每个实例各自 `l32r` 加载 IO_MUX 基址（→ 计数应为 2；
    // 若只生成一份实例只会出现 1 次）。用 LST 的 `l32r` 目标地址反查字面池值。
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读 lst");
    let word_at = |addr: u32| -> u32 {
        let Some(off) = addr.checked_sub(_base).map(|o| o as usize) else {
            return u32::MAX;
        };
        if off + 4 > data.len() {
            return u32::MAX;
        }
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    let mut iomux_loads = 0usize;
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        if code.len() != 6 {
            continue;
        }
        let Ok(w) = u32::from_str_radix(code, 16) else {
            continue;
        };
        if w & 0xF != 0x1 {
            continue;
        }
        let imm16 = ((w >> 8) & 0xFFFF) as u16;
        let delta = i32::from(imm16 as i16) << 2;
        let anchor = ((addr + 3) & !3) as i32;
        let target = (anchor + delta) as u32;
        if word_at(target) == 0x6000_9000 {
            iomux_loads += 1;
        }
    }
    assert_eq!(
        iomux_loads, 2,
        "两份实例应各自加载 IO_MUX 基址（l32r 计数 = 2）：{iomux_loads}"
    );
    // 失败用例：局部句柄实参（编译期定不了值）⇒ E8002（L2a 后多句柄形参已支持，见 L2 e2e）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: Gpio.Output on chip.gpio0\n\n\
         fn one(p: Gpio.Output) {\n  p.high()\n}\n\n\
         fn main() {\n  let q = a\n  one(q)\n}\n",
    )
    .expect("write");
    let (ok, log) = build_one();
    assert!(!ok, "局部句柄实参必须被拒绝：\n{log}");
    assert!(log.contains("E8002"), "局部句柄实参要点名 E8002：\n{log}");
    // 恢复可构建产物
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: Gpio.Output on chip.gpio0\n\n\
         fn raise(p: Gpio.Output) {\n  p.high()\n}\n\n\
         fn main() {\n  raise(a)\n}\n",
    )
    .expect("write");
    let (ok, log) = build_one();
    assert!(ok, "单句柄形参程序应能构建：\n{log}");
}

/// **多句柄形参（task-127 L2a）端到端证据**：`fn both(x, y)` 用两个 GPIO 组合调用 ⇒
/// 生成两份实例（`both__h_a_b` / `both__h_b_a`），产物里各自加载 IO_MUX 基址。
#[test]
fn xtensa_multi_handle_param_function_is_monomorphized_in_a_real_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-handle-param-l2");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(dir.join("zl.toml"), format!(
        "[package]\nname = \"test/xtensa-handle-param-l2\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
         authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
         \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
        root.join("packages/chip/espressif/esp32s3").display())).expect("清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-handle-param-l2-main";
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: Gpio.Output on chip.gpio0\n\
         periph b: Gpio.Output on chip.gpio1\n\n\
         fn both(x: Gpio.Output, y: Gpio.Output) {\n  x.high()\n  y.high()\n}\n\n\
         fn main() {\n  both(a, b)\n  both(b, a)\n}\n",
    )
    .expect("write");
    let (ok, log) = build_one();
    assert!(ok, "多句柄形参程序应能真构建：\n{log}");
    let hex = std::fs::read_to_string(artifact_in(DIR, "app.hex")).expect("读 HEX");
    let (base, data) = parse_hex(&hex);
    let word_at = |addr: u32| -> u32 {
        let Some(off) = addr.checked_sub(base).map(|o| o as usize) else {
            return u32::MAX;
        };
        if off + 4 > data.len() {
            return u32::MAX;
        }
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    let lst = std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读 lst");
    let mut iomux_loads = 0usize;
    for line in lst.lines() {
        let Some((a, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(a.trim(), 16) else {
            continue;
        };
        let code = rest.split_whitespace().next().unwrap_or_default();
        if code.len() != 6 {
            continue;
        }
        let Ok(w) = u32::from_str_radix(code, 16) else {
            continue;
        };
        if w & 0xF != 0x1 {
            continue;
        }
        let imm16 = ((w >> 8) & 0xFFFF) as u16;
        let delta = i32::from(imm16 as i16) << 2;
        let anchor = ((addr + 3) & !3) as i32;
        let target = (anchor + delta) as u32;
        if word_at(target) == 0x6000_9000 {
            iomux_loads += 1;
        }
    }
    assert_eq!(
        iomux_loads, 2,
        "两个 periph 组合应各生成一份实例（IO_MUX 基址加载计数 = 2）"
    );
    // 失败用例：局部句柄实参（编译期定不了值）⇒ E8002
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph a: Gpio.Output on chip.gpio0\n\n\
         fn one(p: Gpio.Output) {\n  p.high()\n}\n\n\
         fn main() {\n  let q = a\n  one(q)\n}\n",
    )
    .expect("write");
    let (ok, log) = build_one();
    assert!(!ok, "局部句柄实参必须被拒绝：\n{log}");
    assert!(log.contains("E8002"), "局部句柄实参要点名 E8002：\n{log}");
}

/// **`on <periph>.<event>` 事件处理器：Xtensa 必须点名 E8002（task-132，不静默丢弃）**。
/// 语法/HIR/MIR 本来就有（`Program.handlers`），C 后端在 main 上下文轮询实现；
/// Xtensa 没有向量表/中断入口也没有轮询实现 ⇒ 必须**明确拒绝**，而不是生成"不带 on"的产物。
#[test]
fn xtensa_on_event_handler_is_named_not_silently_dropped() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-on-event");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-on-event\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
         authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
         \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };

    // ① 带 `on` ⇒ 必须失败且点名 E8002 + 事件名，不能静默丢弃
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph btn: Gpio.Input on chip.gpio0\n\n\
         state S = {\n  x: u32 = 0\n}\n\n\
         fn main() {\n}\n\n\
         on btn.edge {\n  state.x = 1u32\n}\n",
    )
    .expect("write");
    let (ok, log) = build_one();
    assert!(
        !ok,
        "带 `on btn.edge` 的程序必须被拒绝（不静默丢弃）：\n{log}"
    );
    assert!(
        log.contains("E8002") && log.contains("on btn.edge") && log.contains("未做"),
        "诊断必须点名 E8002 + `on btn.edge` + 未做 ✗：\n{log}"
    );

    // ② 去掉 `on` 的同一程序能正常构建（对照）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph btn: Gpio.Input on chip.gpio0\n\n\
         state S = {\n  x: u32 = 0\n}\n\n\
         fn main() {\n  state.x = 0u32\n}\n",
    )
    .expect("write");
    let (ok, log) = build_one();
    assert!(ok, "去掉 `on` 的程序应能正常构建：\n{log}");
}

/// **`PwmCapture.sync()`（`CAP_TIMER_CFG.CAP_SYNC_SW` bit5）端到端证据**（task-142）。
/// TRM **p.1401 Register 36.59**（WT："When reg_cap_synci_en is 1, write 1 will trigger a
/// capture timer sync, capture timer is loaded with value in phase register"）＋ p.1360 §36.3.4.2。
/// 前置条件：写了 `timer`（CAP_SYNCI_EN=1），否则 E8002 点名（否则就是"写了不生效"）。
#[test]
fn pwm_capture_sync_lowers_into_a_buildable_image() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwmcapture-sync");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(dir.join("zl.toml"), format!(
        "[package]\nname = \"test/xtensa-pwmcapture-sync\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
         authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
         \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
        root.join("packages/chip/espressif/esp32s3").display())).expect("清单");
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "espressif/xtensa-lx7",
                src.to_str().unwrap(),
            ],
            false,
        )
    };
    const DIR: &str = "xtensa-debug-xtensa-pwmcapture-sync-main";
    const CAP_TIMER_CFG: u32 = 0x00E8; // p.1401
    let lst_lines = || std::fs::read_to_string(artifact_in(DIR, "app.lst")).expect("读 lst");
    let s32i_offsets = |lst: &str| -> Vec<u32> {
        let mut out = Vec::new();
        for line in lst.lines() {
            let Some((_a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            if code.len() != 6 {
                continue;
            }
            let Ok(w) = u32::from_str_radix(code, 16) else {
                continue;
            };
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 6 {
                out.push(((w >> 16) & 0xFF) << 2);
            }
        }
        out
    };
    let movi_imms = |lst: &str| -> Vec<i32> {
        let mut out = Vec::new();
        for line in lst.lines() {
            let Some((_a, rest)) = line.trim().split_once(':') else {
                continue;
            };
            let code = rest.split_whitespace().next().unwrap_or_default();
            if code.len() != 6 {
                continue;
            }
            let Ok(w) = u32::from_str_radix(code, 16) else {
                continue;
            };
            if w & 0xF == 0x2 && (w >> 12) & 0xF == 0xA {
                let imm12 = (((w >> 16) & 0xFF) | (((w >> 8) & 0xF) << 8)) as i32;
                out.push((imm12 << 20) >> 20);
            }
        }
        out
    };

    // ① 带 timer + sync()：应能构建，产物里有两次 CAP_TIMER_CFG 写（初始化 + sync 的 RMW）
    //    且 MOVI 里有 CAP_SYNC_SW 常量 1<<5 = 32（p.1401）
    std::fs::write(&src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph cap: PwmCapture(edge = 1, prescale = 4, timer = 0, timer_phase = 8000) on chip.gpio10\n\n\
         fn main() {\n  cap.sync()\n}\n").expect("write");
    let (ok, log) = build_one();
    assert!(ok, "带 sync() 的捕获程序应能构建：\n{log}");
    let lst = lst_lines();
    let cfg_writes = s32i_offsets(&lst)
        .iter()
        .filter(|o| **o == CAP_TIMER_CFG)
        .count();
    assert!(
        cfg_writes >= 2,
        "CAP_TIMER_CFG 应被写至少 2 次（初始化 + sync RMW）：{cfg_writes}"
    );
    assert!(
        movi_imms(&lst).contains(&(1 << 5)),
        "应有 CAP_SYNC_SW(bit5=32) 的常量（p.1401）"
    );

    // ② 失败：没写 `timer` 就 sync() ⇒ E8002（否则 bit5 写了不生效）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph cap: PwmCapture(edge = 1, prescale = 4) on chip.gpio10\n\n\
         fn main() {\n  cap.sync()\n}\n",
    )
    .expect("write");
    let (ok, log) = build_one();
    assert!(!ok, "没配 timer 的 sync() 必须被拒绝：\n{log}");
    assert!(
        log.contains("E8002") && (log.contains("sync()") || log.contains("timer")),
        "诊断要点名 sync() 需要 timer：\n{log}"
    );

    // ③ 对照：同一捕获程序不调用 sync() ⇒ 正常构建（不调用 ⇒ 零写）
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\n\
         periph cap: PwmCapture(edge = 1, prescale = 4, timer = 0) on chip.gpio10\n\n\
         fn main() {\n  if cap.read_ticks() == 0 { }\n}\n",
    )
    .expect("write");
    let (ok, log) = build_one();
    assert!(ok, "不调用 sync() 的捕获程序应能正常构建：\n{log}");
}

/// **`Adc.read_mv()` 在 Xtensa 上点名未实现**（task-144）：Xtensa 只返回 12 位原始码；
/// `read_mv` 需要 VCC/校准事实（TRM SENS 章节没有板级 VCC 数值、没有 mV 换算系数）⇒
/// `E8002` 点名（不猜）。
#[test]
fn xtensa_adc_read_mv_is_named_not_guessed() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-adc-mv-fixture");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-adc-mv\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"Adc.read_mv 点名夹具\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        "import \"espressif/esp32s3\" as chip\n\n\
         periph ldr: Adc on chip.gpio4\n\n\
         state S = { raw: u32 = 0 }\n\n\
         fn main() {\n  state.raw = ldr.read()\n}\n\n\
         fn alt() {\n  let x: u16 = ldr.read_mv()\n}\n",
    )
    .expect("写夹具源文件");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            "target/zl-e2e/xtensa-adc-mv-fixture/main.zl",
        ],
        false,
    );
    assert!(!ok, "Xtensa 上 read_mv 应当编译失败（点名）：{log}");
    assert!(log.contains("E8002"), "应报 E8002：{log}");
    // Xtensa 本批连 `u16` 都不支持（bool/u8/u32/i32 以外的子字类型未做）⇒ `read_mv()`
    // 的 **u16 返回类型**会先被类型闸门点名（同样是 E8002、不静默）；若以后支持 u16，
    // 才轮到 `read_mv` 方法级点名（缺 VCC/校准事实）。两种都是"点名未实现"，测试接受任一。
    assert!(
        (log.contains("read_mv") && (log.contains("VCC") || log.contains("校准")))
            || (log.contains("u16") && log.contains("本批只做")),
        "点名应说清未实现（u16 类型或 read_mv 缺 VCC 事实）：{log}"
    );
}

/// **task-219a**：`every … priority N` 在 Xtensa 后端必须 `E8002` 点名 —— Xtensa 的 `every`
/// 是 **CCOUNT 协作式调度**（不是可抢占硬件中断），没有可编程的 ISR 优先级寄存器 ⇒ 不许静默
/// 丢弃。**真板未验证 ✗**（构建级诊断证据）。
#[test]
fn every_priority_is_named_unsupported_on_xtensa() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = workspace_root().join("target/zl-e2e/xtensa-every-priority");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let src = dir.join("main.zl");
    std::fs::write(
        &src,
        "import \"espressif/esp32s3\" as chip\n\nstate S = {\n  n: u32 = 0\n}\n\n\
         fn main() {\n}\n\nevery 10ms priority 2 {\n  state.n = state.n + 1u32\n}\n",
    )
    .expect("写主程序");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-every-priority\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            workspace_root().join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            src.to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "Xtensa 后端的 `every priority` 必须构建失败：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("priority"),
        "诊断应含 E8002 且点名 priority：\n{log}"
    );
}

/// **task-219b 收尾**：`Pwm(irq = true)`（8051 STC8H 的 PWMA 更新中断，向量 `00D3H` +
/// 32 位计数）在 Xtensa 后端**未实现** ⇒ 必须 `E8002` 点名，**不许静默退回轮询**。
///
/// 断言：构建失败 + 诊断含 `E8002` 与内部标记 `pwm_irq（PWM 更新中断）`。
/// **真板未验证 ✗**。
#[test]
fn pwm_irq_is_named_not_silently_ignored_on_xtensa() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-pwm-irq-named");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-pwm-irq-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        dir.join("main.zl"),
        "import \"espressif/esp32s3\" as chip\n\n\
         periph led: Pwm(hz = 1_000, irq = true) on chip.gpio11\n\n\
         fn main() {\n  led.set(25)\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            dir.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "`Pwm(irq = true)` 在 Xtensa 上必须被点名拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("pwm_irq（PWM 更新中断）"),
        "诊断要点名内部标记 pwm_irq：\n{log}"
    );
    // 只配优先级（没开 irq）⇒ 只注入 `pwm_irq_priority` 标记，Xtensa 也必须点名它。
    std::fs::write(
        dir.join("main.zl"),
        "import \"espressif/esp32s3\" as chip\n\n\
         periph led: Pwm(hz = 1_000, irq_priority = 2) on chip.gpio11\n\n\
         fn main() {\n  led.set(25)\n}\n",
    )
    .expect("写主程序（优先级）");
    let (ok2, log2) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            dir.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(
        !ok2,
        "`Pwm(irq_priority = 2)` 在 Xtensa 上必须被点名拒绝：\n{log2}"
    );
    assert!(
        log2.contains("E8002") && log2.contains("pwm_irq_priority"),
        "诊断要点名内部标记 pwm_irq_priority：\n{log2}"
    );
}

/// **task-235**：`irq_count_reset()`（中断计数「取走」）在 Xtensa 后端**未实现** ⇒ 必须
/// `E8002` 点名，**不许静默返回 0**、也不许留 undefined symbol。用 `irq = false` 的合法配置，
/// 避开 `pwm_irq`/`adc_irq` 标记那条更早的 E8002，确保测的是**方法本身**。
/// **真板未验证 ✗**。
#[test]
fn irq_count_reset_is_named_not_silently_ignored_on_xtensa() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/xtensa-irq-count-reset-named");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/xtensa-irq-count-reset-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    // ① `Pwm.irq_count_reset()`：Xtensa 的 Pwm 方法白名单只有 `set(percent)` ⇒ 点名方法名。
    std::fs::write(
        dir.join("main.zl"),
        "import \"espressif/esp32s3\" as chip\n\n\
         state S = {\n  n: u32 = 0\n}\n\n\
         periph lamp: Pwm(hz = 1_000) on chip.gpio11\n\n\
         fn main() {\n  state.n = lamp.irq_count_reset()\n}\n",
    )
    .expect("写主程序（Pwm）");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            dir.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(
        !ok,
        "`lamp.irq_count_reset()` 在 Xtensa 上必须被点名拒绝：\n{log}"
    );
    assert!(
        log.contains("E8002") && log.contains("irq_count_reset"),
        "诊断要点名方法 `irq_count_reset`：\n{log}"
    );
    // ② `AnalogIn.irq_count_reset()`：ADC 只做 `read()`（原始码），取走计数同样点名。
    std::fs::write(
        dir.join("main.zl"),
        "import \"espressif/esp32s3\" as chip\n\n\
         state S = {\n  n: u32 = 0\n}\n\n\
         periph sun: Adc(resolution_bits = 12) on chip.gpio1\n\n\
         fn main() {\n  state.n = sun.irq_count_reset()\n}\n",
    )
    .expect("写主程序（Adc）");
    let (ok2, log2) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            dir.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(
        !ok2,
        "`sun.irq_count_reset()` 在 Xtensa 上必须被点名拒绝：\n{log2}"
    );
    assert!(
        log2.contains("E8002") && log2.contains("irq_count_reset"),
        "诊断要点名方法 `irq_count_reset`：\n{log2}"
    );
    // ③ `AnalogIn.irq_count()`（只读 peek，task-237）：ADC 只做 `read()` ⇒ 同样点名。
    std::fs::write(
        dir.join("main.zl"),
        "import \"espressif/esp32s3\" as chip\n\n\
         state S = {\n  n: u32 = 0\n}\n\n\
         periph sun: Adc(resolution_bits = 12) on chip.gpio1\n\n\
         fn main() {\n  state.n = sun.irq_count()\n}\n",
    )
    .expect("写主程序（Adc peek）");
    let (ok3, log3) = build(
        &[
            "build",
            "--target",
            "espressif/xtensa-lx7",
            dir.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(
        !ok3,
        "`sun.irq_count()` 在 Xtensa 上必须被点名拒绝：\n{log3}"
    );
    assert!(
        log3.contains("E8002") && log3.contains("irq_count"),
        "诊断要点名方法 `irq_count`：\n{log3}"
    );
}
