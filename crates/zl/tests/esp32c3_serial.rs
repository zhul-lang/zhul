//! **ESP32-C3 ROM 串口引导后端**（`backend = "serial-bootloader"` + `protocol = "esp-rom"`）的命令面断言。
//!
//! 逐帧字节的断言在 `crates/zl-probe/src/esp_rom.rs`（假传输注入 + 固定向量，协议层脱离硬件）；
//! 这里验的是 **CLI 这一层**：能力矩阵、`--dry-run` 真的没开串口、**动手之前的顺序**
//! （`--port` → 芯片事实 → 板级 Flash 容量 → 波特率 → 产物 → 范围）、四种点名报错与退出码、
//! json/text 同源，以及**真端口上的只读验证**（不写 Flash）。
//!
//! 真机实测（本机插着一块合宙 CORE ESP32-C3，`/dev/tty.usbmodem3101`）：
//! 「进下载模式 ✓ 只读识别 ✓（魔数 `0x1B31506F`、`chip_id = 5`、`UARTDEV_BUF_NO = 3`）
//! 真烧一次 ✓ 读回逐字节对账 ✓（`mismatches = 0`）」。真烧的原始输出记在 `docs/15` §6.8 的 R15 行。
//! **"烧完复位真的跑起我们的 app" 未验证** —— 我们的应用镜像缺引导链（`spec/packages.md` §4.5）。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_json::Json;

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

/// 探针包目录（走 `--probe <目录>`，不依赖 `$ZL_HOME`）。
fn probe_dir() -> PathBuf {
    workspace_root().join("packages/probe/zhul/esp32c3-serial")
}

/// 真实的 `espressif/esp32c3` 芯片包（带 `[boot.esp-rom]`）。
fn c3_chip() -> PathBuf {
    workspace_root().join("packages/chip/espressif/esp32c3")
}

/// 真实的 `air2m/core_esp32c3` 板级包（带 `[flash] len = 0x400000`）。
fn air2m_board() -> PathBuf {
    workspace_root().join("packages/board/air2m/core_esp32c3")
}

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/esp32c3-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    root
}

/// 探针目录的字符串形式（先绑到变量再进 `args`，避免临时值被丢）。
fn probe_str() -> String {
    probe_dir().to_str().unwrap().to_string()
}

/// 这个路径上的串口设备**不可能存在**（测试要在任何机器上稳定复现"打不开"）。
const NO_PORT: &str = "/dev/cu.zl-no-such-port";

/// 本机那块板子的端口（用户实测的枚举名；用 `ZL_ESP32C3_PORT` 可以换）。
fn real_port() -> String {
    std::env::var("ZL_ESP32C3_PORT").unwrap_or_else(|_| "/dev/tty.usbmodem3101".to_string())
}

/// 真板用例的**显式开关**：只有 `ZL_REAL_BOARD=1` 才跑。
///
/// 为什么不再"端口在跑、端口不在就跳过"：板子插着但**进不了下载模式**时（本机这块板
/// 的 EN 没被 DTR/RTS 拉动，要人手动按住 BOOT 再点 RST），端口是存在的 ⇒ 旧判据会
/// 真的去连、然后在 `进下载模式` 处 panic —— 硬件状态污染了全量门禁（`cargo test
/// --workspace` 红一条，而那不是代码坏了）。现在改成**显式开关**：
///   · `ZL_REAL_BOARD=1` ⇒ 真跑（缺了硬件就 FAIL，这时候"红"是有意义的）；
///   · 没设 ⇒ **跳过并打印原因**（`未设置 ZL_REAL_BOARD，跳过真板用例`），
///     绝不悄悄通过 —— 打印就是"这条没跑"的证据。
fn real_board_enabled() -> bool {
    match std::env::var("ZL_REAL_BOARD") {
        Ok(v) if v == "1" => true,
        Ok(v) => {
            eprintln!("未设置 ZL_REAL_BOARD=1（现在是 \"{v}\"），跳过真板用例");
            false
        }
        Err(_) => {
            eprintln!(
                "未设置 ZL_REAL_BOARD，跳过真板用例（真板用例要显式开关：\
                 `ZL_REAL_BOARD=1 cargo test -p zl --test esp32c3_serial`；\
                 原因见 docs/15 §S48：这块板子要人手动按住 BOOT 再点 RST 才进下载模式）"
            );
            false
        }
    }
}

/// 真端口**只有一个**：两条真机测试必须串行（否则一条会把另一条挡在 `Device or resource busy`）。
static REAL_PORT_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 打开真端口；打不开（例如被别的程序占着）就**如实跳过并打印原因**，不假装跑过。
fn open_real(
    port: &str,
) -> Option<zl_probe::esp_rom::Rom<zl_probe::serial_bootloader::SerialTransport>> {
    match zl_probe::esp_rom::open_port(port, zl_probe::esp_rom::ROM_BAUD) {
        Ok(l) => Some(zl_probe::esp_rom::Rom::new(l)),
        Err(e) => {
            eprintln!("未验证：打开 {port} 失败 —— {e:?}（谁在占着它？）");
            None
        }
    }
}

fn run_json(dir: &Path, home: &Path, args: &[&str]) -> (i32, Json, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("json");
    let out = Command::new(zl())
        .args(&a)
        .env("ZL_HOME", home)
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

fn run_text(dir: &Path, home: &Path, args: &[&str]) -> (i32, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("text");
    let out = Command::new(zl())
        .args(&a)
        .env("ZL_HOME", home)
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

/// 造一个工程：`[dependencies]` 指向给定的包目录，并放一个 `app.espimage.bin`。
fn project_with(tag: &str, deps: &[PathBuf], image: &[u8]) -> (PathBuf, PathBuf, PathBuf) {
    let root = fresh(tag);
    let mut deps_toml = String::new();
    for (i, d) in deps.iter().enumerate() {
        let name = package_name(d).unwrap_or_else(|| format!("acme/dep{i}"));
        deps_toml.push_str(&format!("\"{name}\" = {{ path = \"{}\" }}\n", d.display()));
    }
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/esp32c3-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"ESP32-C3 ROM 串口引导断言\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n{deps_toml}"
        ),
    )
    .unwrap();
    std::fs::write(root.join("src/main.zl"), "state S = { n: u16 = 0 }\n").unwrap();
    let bin = root.join("app.espimage.bin");
    std::fs::write(&bin, image).unwrap();
    let home = root.join("home");
    (root, home, bin)
}

/// 包目录里的 `[package] name`。
fn package_name(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("zl.toml")).ok()?;
    for line in text.lines() {
        let t = line.trim();
        if let Some(v) = t.strip_prefix("name") {
            let v = v.trim_start_matches([' ', '=']).trim();
            if let Some(v) = v.strip_prefix('"') {
                return v.split('"').next().map(str::to_string);
            }
        }
    }
    None
}

/// 一个**合规的 ESP 应用镜像**（首字节 `0xE9`、偏移 12 的 `chip_id`；其余字节随便）。
/// 判"产物是不是给这颗芯片的"就是看这两个字段（`esp_rom::image_chip_id`）。
fn esp_image(chip_id: u16, len: usize) -> Vec<u8> {
    let mut v = vec![0u8; len.max(24)];
    v[0] = 0xE9;
    v[1] = 1; // 段数
    v[12..14].copy_from_slice(&chip_id.to_le_bytes());
    v
}

/// 一份**独立**的 MD5（RFC 1321，只为造夹具分区表用）。
///
/// 分区表的完整性校验是 **MD5**（不是 CRC32）：`gen_esp32part.py` 的
/// `MD5_PARTITION_BEGIN = b'\xEB\xEB' + b'\xFF' * 14`，MD5 覆盖它之前的全部表数据。
/// **这份实现不是"验实现"**：`zl-link` 的 MD5 由 RFC 1321 七个向量 + `esp_boot_chain.rs`
/// 里与官方 `gen_esp32part.py` 的**逐字节对拍**负责。
fn md5(data: &[u8]) -> [u8; 16] {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) =
        (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in msg.chunks_exact(64) {
        let mut m = [0u32; 16];
        for (i, w) in m.iter_mut().enumerate() {
            *w = u32::from_le_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let tmp = d;
            d = c;
            c = b;
            b = b.wrapping_add(
                a.wrapping_add(f)
                    .wrapping_add(K[i])
                    .wrapping_add(m[g])
                    .rotate_left(S[i]),
            );
            a = tmp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = [0u8; 16];
    for (i, v) in [a0, b0, c0, d0].iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
    out
}

/// 一张只有 `factory` app 分区的分区表（**0xC00 字节**，与官方 `gen_esp32part.py`
/// 的 `MAX_PARTITION_LENGTH` 同口径：条目 → `EB EB`+14×`FF`+16 字节 MD5 → `0xFF` 补齐）。
fn partition_table(app_offset: u32, app_size: u32) -> Vec<u8> {
    let mut e = [0u8; 32];
    e[0..2].copy_from_slice(&0x50AAu16.to_le_bytes());
    e[2] = 0x00; // PART_TYPE_APP
    e[3] = 0x00; // PART_SUBTYPE_FACTORY
    e[4..8].copy_from_slice(&app_offset.to_le_bytes());
    e[8..12].copy_from_slice(&app_size.to_le_bytes());
    e[12..19].copy_from_slice(b"factory");
    let mut v = e.to_vec();
    let digest = md5(&v);
    v.extend_from_slice(&[0xEB, 0xEB]);
    v.extend_from_slice(&[0xFF; 14]);
    v.extend_from_slice(&digest);
    v.resize(0xC00, 0xFF);
    v
}

/// **一条能启动的合并镜像**（二级引导 @0 + 分区表 @0x8000 + 应用 @0x10000）。
///
/// 布局与 `zl build --boot-chain` 的产物一致；偏移/长度的逐项断言在
/// `crates/zl/tests/esp_boot_chain.rs`（那边用的是**真**产物）。这里的引导只要
/// 够过**烧写侧**的检查（首字节 `0xE9` + 偏移 12 的 `chip_id`）—— 引导本身是否合格
/// 由构建侧的 `E8004` 断言负责，不在这条测试的目标里。
fn boot_chain_image(chip_id: u16, app_len: usize) -> Vec<u8> {
    let mut v = esp_image(chip_id, 24);
    v.resize(0x8000, 0xFF);
    v.extend_from_slice(&partition_table(0x10000, 0x300000));
    v.resize(0x10000, 0xFF);
    v.extend_from_slice(&esp_image(chip_id, app_len));
    v
}

/// 造一个**临时芯片包**（可以故意缺 `[boot.esp-rom]` 或写坏它）。
fn temp_chip(tag: &str, boot_esp: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/esp32c3-chip-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("chip.toml"),
        format!(
            "[chip]\nname = \"acme/{tag}\"\ntarget = \"zhul/rv32imc\"\ncpu = \"rv32imc\"\n\
             flash_origin = 0x42000000\nflash_len = 0x800000\n\
             ram_origin = 0x3FC80000\nram_len = 0x60000\n\n\
             [pin.gpio0]\nport = \"A\"\nbit = 0\ncaps = [\"Gpio.Output\"]\n\n{boot_esp}"
        ),
    )
    .unwrap();
    dir
}

/// 造一个**临时板级包**（`[flash] len` 可指定；`0` = 不写 `[flash]`）。
fn temp_board(tag: &str, chip: &Path, flash_len: Option<u32>) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/esp32c3-board-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let flash = match flash_len {
        Some(n) => format!("[flash]\nlen = 0x{n:X}\nsource = \"夹具：只为断言用\"\n\n"),
        None => String::new(),
    };
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/board-{tag}\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"夹具板\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             target = \"zhul/rv32imc\"\n\n{flash}[dependencies]\n\"{}\" = {{ path = \"{}\" }}\n",
            package_name(chip).unwrap_or_else(|| "acme/chip".to_string()),
            chip.display()
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/lib.zl"), "// 夹具板\n").unwrap();
    dir
}

/// 断言一条点名错误：码 + `detail.kind` + 退出码 + **不是 panic**。
fn assert_named(json: &Json, code: &str, kind: &str, what: &str) {
    let got = json
        .get("error")
        .and_then(|e| e.get("code"))
        .and_then(Json::as_str)
        .unwrap_or("(没有 error)");
    assert_eq!(got, code, "{what}：应报 {code}，实际 {got}");
    let k = json
        .get("error")
        .and_then(|e| e.get("detail"))
        .and_then(|d| d.get("kind"))
        .and_then(Json::as_str)
        .unwrap_or("(没有 kind)");
    assert_eq!(k, kind, "{what}：detail.kind 应为 {kind}，实际 {k}");
    assert_eq!(json.get("ok").and_then(json_bool), Some(false));
}

/// `Json` 里把值取出来的三个小助手（`zl_json` 只给了 `*_at` 形式）。
fn json_bool(v: &Json) -> Option<bool> {
    match v {
        Json::Bool(b) => Some(*b),
        _ => None,
    }
}

fn json_int(v: &Json) -> Option<i64> {
    match v {
        Json::Num(n) => Some(*n as i64),
        _ => None,
    }
}

fn json_arr(v: &Json) -> Option<&Vec<Json>> {
    match v {
        Json::Arr(a) => Some(a),
        _ => None,
    }
}

fn code_of(json: &Json) -> &str {
    json.get("error")
        .and_then(|e| e.get("code"))
        .and_then(Json::as_str)
        .unwrap_or("")
}

fn reason_of(json: &Json) -> &str {
    json.get("error")
        .and_then(|e| e.get("detail"))
        .and_then(|d| d.get("reason"))
        .and_then(Json::as_str)
        .unwrap_or("")
}

// ───────────────────────── ① 动手之前的顺序与 dry-run ─────────────────────────

/// **`--dry-run` 只打印计划，连串口都不打开**：故意给一个**不存在**的端口，仍然成功，
/// 而且计划里把要发的帧逐条写出来（SLIP/SYNC/SPI_ATTACH/FLASH_BEGIN/FLASH_DATA/…）。
#[test]
fn dry_run_plans_every_frame_and_never_opens_the_port() {
    let (root, home, bin) = project_with("dry", &[air2m_board()], &boot_chain_image(5, 4096));
    let probe = probe_str();
    let (rc, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(rc, 0, "dry-run 不该因为端口不在而失败");
    assert_eq!(json.get("ok").and_then(json_bool), Some(true));
    let plan = json
        .get("result")
        .and_then(|r| r.get("plan"))
        .and_then(Json::as_str)
        .unwrap_or("");
    for want in [
        "reset.py:110-131",
        "SYNC 08",
        "READ_REG 0A @0x40001000",
        "GET_SECURITY_INFO 14",
        "SPI_ATTACH 0D",
        "FLASH_BEGIN 02",
        "FLASH_DATA 03",
        "FLASH_END 04",
        "READ_FLASH_SLOW 0E",
    ] {
        assert!(plan.contains(want), "计划里少了 `{want}`：{plan}");
    }
    // 合并镜像 = 0x10000（引导+分区表区）+ 4096 B 应用 = 69632 B ⇒ 68 个 0x400 的块
    assert!(plan.contains("×68"), "块数应写出来：{plan}");
    // 报告里给了偏移与来源：**合并镜像从偏移 0 烧**（ROM 在那里取二级引导）
    let r = json.get("result").unwrap();
    assert_eq!(
        r.get("imageShape").and_then(Json::as_str),
        Some("boot-chain")
    );
    assert_eq!(r.get("bootloaderOffset").and_then(json_int), Some(0));
    assert_eq!(
        r.get("appOffset").and_then(Json::as_str),
        Some("0x00000000")
    );
    assert_eq!(r.get("protocol").and_then(Json::as_str), Some("esp-rom"));
    assert_eq!(r.get("flashLen").and_then(json_int), Some(4_194_304));
    let steps: Vec<&str> = json
        .get("steps")
        .and_then(json_arr)
        .unwrap()
        .iter()
        .filter_map(|s| s.get("step").and_then(Json::as_str))
        .collect();
    assert!(steps.contains(&"dry-run"));
    assert!(
        !steps.contains(&"open-port"),
        "dry-run 不许开串口：{steps:?}"
    );
}

/// **json 与 text 同源**（`spec/probes.md` §3.1）：JSON 里的机器可读事实逐项在 text 里找得到。
/// 成功（dry-run）与失败（缺 `--port`）两条路径都验。
#[test]
fn json_and_text_come_from_the_same_report() {
    let (root, home, bin) = project_with("same", &[air2m_board()], &boot_chain_image(5, 4096));
    let probe = probe_str();
    let args = [
        "probe",
        "flash",
        bin.to_str().unwrap(),
        "--probe",
        probe.as_str(),
        "--port",
        NO_PORT,
        "--dry-run",
    ];
    let (rc, json, _) = run_json(&root, &home, &args);
    assert_eq!(rc, 0);
    let (rc2, text) = run_text(&root, &home, &args);
    assert_eq!(rc2, rc, "两种格式的退出码必须一样");
    for line in [
        "probe=zhul/esp32c3-serial",
        "backend=serial-bootloader",
        "present=false",
        "capability=flash",
        "ok=true",
        "target chip=espressif/esp32c3",
        "protocol=esp-rom",
        "port=/dev/cu.zl-no-such-port",
    ] {
        assert!(text.contains(line), "text 里少了 `{line}`：\n{text}");
    }
    assert_eq!(
        json.get("probe")
            .and_then(|p| p.get("backend"))
            .and_then(Json::as_str),
        Some("serial-bootloader")
    );

    // 失败路径（缺 --port ⇒ 用法错 E9309）：两边都要有 error 的机器可读形式
    let bad = [
        "probe",
        "flash",
        bin.to_str().unwrap(),
        "--probe",
        probe.as_str(),
    ];
    let (rc, json, _) = run_json(&root, &home, &bad);
    assert_eq!(rc, 2);
    let (rc2, text) = run_text(&root, &home, &bad);
    assert_eq!(rc2, 2);
    assert_eq!(code_of(&json), "E9309");
    assert!(text.contains("error[E9309]"), "{text}");
    assert!(text.contains("kind=usage"), "{text}");
    assert_eq!(reason_of(&json), "");
}

// ───────────────────────── ② 四种点名报错 ─────────────────────────

/// **缺 `--port` ⇒ 用法错 `E9309`**（退出码 2）——动手之前就拒。
#[test]
fn missing_port_is_a_usage_error_and_never_touches_hardware() {
    let (root, home, bin) = project_with("noport", &[air2m_board()], &esp_image(5, 4096));
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
        ],
    );
    assert_eq!(rc, 2);
    assert_named(&json, "E9309", "usage", "缺 --port");
    assert!(out.contains("--port"), "{out}");
    assert_eq!(json.get("steps").and_then(json_arr).unwrap().len(), 0);
}

/// **端口不存在 / 打不开 ⇒ `E9321` + `hardware-absent`**（退出码 3），
/// 且 `steps[]` 里留下 `open-port` 失败那一步（不假装什么都没发生）。
#[test]
fn a_port_that_cannot_be_opened_is_named_hardware_absent() {
    let (root, home, bin) = project_with("nop", &[air2m_board()], &boot_chain_image(5, 4096));
    let probe = probe_str();
    let (rc, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 3);
    assert_named(&json, "E9321", "hardware-absent", "端口打不开");
    let steps: Vec<(&str, bool)> = json
        .get("steps")
        .and_then(json_arr)
        .unwrap()
        .iter()
        .map(|s| {
            (
                s.get("step").and_then(Json::as_str).unwrap_or(""),
                s.get("ok").and_then(json_bool).unwrap_or(true),
            )
        })
        .collect();
    assert!(
        steps.contains(&("open-port", false)),
        "open-port 那一步要留下失败记录：{steps:?}"
    );
    // 提示里给的是**可操作**的三条（候选口 / 被占用 / 经典款驱动）
    let notes = json
        .get("error")
        .and_then(|e| e.get("detail"))
        .and_then(|d| d.get("notes"))
        .and_then(json_arr)
        .map(|a| {
            a.iter()
                .filter_map(Json::as_str)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    assert!(notes.contains("serialPorts"), "{notes}");
    assert!(notes.contains("CH343"), "{notes}");
}

/// **缺芯片包 ⇒ `E9320` + `missing = chip-package`**；**芯片包缺 `[boot.esp-rom]` ⇒
/// `E9320` + `missing = boot.esp-rom`**（退出码都是 5）。绝不套用别的型号。
#[test]
fn missing_chip_facts_are_named() {
    // ① 清单里没有任何芯片包（只依赖探针自己的包没意义 ⇒ 依赖一个纯夹具板，它不依赖芯片）
    let no_chip = temp_chip("lonely", "");
    std::fs::remove_file(no_chip.join("chip.toml")).unwrap();
    let (root, home, bin) = project_with("nochip", &[], &esp_image(5, 4096));
    let probe = probe_str();
    let (rc, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 5);
    assert_named(&json, "E9320", "backend-unsupported", "没有芯片包");
    assert_eq!(
        json.get("error")
            .and_then(|e| e.get("detail"))
            .and_then(|d| d.get("missing"))
            .and_then(Json::as_str),
        Some("chip-package")
    );

    // ② 芯片包没有 [boot.esp-rom]
    let chip = temp_chip("noesp", "");
    let (root, home, bin) = project_with("noesp", &[chip], &esp_image(5, 4096));
    let (rc, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 5);
    assert_named(&json, "E9320", "backend-unsupported", "缺 [boot.esp-rom]");
    assert_eq!(
        json.get("error")
            .and_then(|e| e.get("detail"))
            .and_then(|d| d.get("missing"))
            .and_then(Json::as_str),
        Some("boot.esp-rom")
    );
}

/// **缺板级 `[flash] len` ⇒ `E9304`**（范围检查**不跳过**）：芯片包的 `flash_len` 是**映射窗口**，
/// 不是器件容量，拿它放行就是编造事实。
#[test]
fn without_a_board_flash_fact_the_range_check_is_not_skipped() {
    let (root, home, bin) = project_with("noflash", &[c3_chip()], &boot_chain_image(5, 4096));
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 1);
    assert_named(&json, "E9304", "artifact-outside-flash", "缺 [flash]");
    assert!(out.contains("[flash]"), "{out}");
    // 这里连端口都没开（③ 在 ⑧ 之前）
    assert!(
        !json
            .get("steps")
            .and_then(json_arr)
            .unwrap()
            .iter()
            .any(|s| s.get("step").and_then(Json::as_str) == Some("open-port"))
    );
}

/// **越界 ⇒ `E9304`**（对齐后的写入区间必须整个落在板载 Flash 里）。
#[test]
fn an_image_outside_the_board_flash_is_named() {
    let chip = c3_chip();
    // 板子只有 64 KiB，却要从 0x10000 写 4 KiB → 0x11000 < 0x10000? 用 32 KiB 才越界
    let board = temp_board("tiny", &chip, Some(0x8000));
    let (root, home, bin) = project_with("tiny", &[board], &boot_chain_image(5, 4096));
    let probe = probe_str();
    let (rc, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 1);
    assert_named(&json, "E9304", "artifact-outside-flash", "越界");
}

/// **产物不对 ⇒ `E9303`**：后缀不是 `.bin`、不是 ESP 应用镜像、镜像的 `chip_id` 不是这颗芯片的
/// —— 三条各一条断言（**写 Flash 之前**就拒，"别拿别的板子的产物乱烧"）。
#[test]
fn the_artifact_must_be_an_esp_image_for_this_chip() {
    let (root, home, _bin) = project_with("art", &[air2m_board()], &esp_image(5, 4096));
    let probe = probe_str();

    // ① 后缀不是 .bin
    let elf = root.join("app.elf");
    std::fs::write(&elf, esp_image(5, 4096)).unwrap();
    let (rc, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            elf.to_str().unwrap(),
            "--probe",
            &probe,
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 1);
    assert_named(&json, "E9303", "artifact-missing", "后缀不是 bin");

    // ② 首字节不是 0xE9（裸 app.bin 就是这样）
    let raw = root.join("app.raw.bin");
    std::fs::write(&raw, vec![0xAAu8; 4096]).unwrap();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            raw.to_str().unwrap(),
            "--probe",
            &probe,
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 1);
    assert_named(&json, "E9303", "artifact-missing", "不是 ESP 应用镜像");
    assert!(out.contains("app.espimage.bin"), "{out}");

    // ③ chip_id 不是 5
    let other = root.join("other.bin");
    std::fs::write(&other, esp_image(9, 4096)).unwrap();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            other.to_str().unwrap(),
            "--probe",
            &probe,
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 1);
    assert_named(&json, "E9303", "artifact-missing", "chip_id 不对");
    assert!(out.contains("chip_id = 9"), "{out}");
}

/// **裸应用镜像 ⇒ 点名拒绝**（这就是本轮要消灭的"能烧但跑不了"）。
///
/// 芯片包声明了引导链（`bootloader_offset = 0` / `partition_table_offset = 0x8000`）时，
/// 只有**合并镜像**（引导 + 分区表 + 应用）才允许烧；`app.espimage.bin` 单独烧到 0x10000
/// 时 ROM 根本不看它 —— 本仓库真板实测就是 `Illegal instruction` + `PC = 0`。
#[test]
fn a_bare_app_image_is_refused_for_a_chip_with_a_boot_chain() {
    let (root, home, bin) = project_with("bare", &[air2m_board()], &esp_image(5, 4096));
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(rc, 1, "裸应用镜像必须拒绝：{out}");
    assert_named(&json, "E9303", "artifact-missing", "裸应用镜像");
    let detail = json
        .get("error")
        .and_then(|e| e.get("detail"))
        .cloned()
        .unwrap_or(zl_json::Json::Null);
    assert_eq!(
        detail.get("want").and_then(Json::as_str),
        Some("boot-chain"),
        "{json:?}"
    );
    for want in [
        "裸应用镜像",
        "Flash 偏移 0x0",
        "--boot-chain",
        "spec/packages.md",
    ] {
        assert!(out.contains(want), "拒绝理由里少了 `{want}`：\n{out}");
    }
}

/// **分区表坏掉（MD5 不符）的合并镜像也要拒绝**：形状对、但引导的
/// `esp_partition_table_verify()` 会拒它 —— 那也是"能烧但跑不了"。
#[test]
fn a_merged_image_with_a_broken_partition_table_is_refused() {
    let mut img = boot_chain_image(5, 4096);
    img[0x8000 + 32 + 16] ^= 0xFF; // 改坏 MD5 的一个字节
    let (root, home, _bin) = project_with("badpt", &[air2m_board()], &img);
    let bin = root.join("app.espimage.bin");
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(rc, 1, "分区表 MD5 不符必须拒绝：{out}");
    assert_named(&json, "E9303", "artifact-missing", "分区表 MD5 不符");
    assert!(out.contains("MD5"), "{out}");
}

/// **探针没声明的能力 ⇒ `E9308`**（`erase` / `read` / `regs`… 一律点名，不静默换动作）。
#[test]
fn capabilities_the_probe_does_not_declare_are_named() {
    let (root, home, _bin) = project_with("cap", &[air2m_board()], &esp_image(5, 4096));
    let probe = probe_str();
    for cap in ["erase", "read", "regs", "halt"] {
        let args: Vec<&str> = match cap {
            "read" => vec!["probe", "read", "0x10000", "16"],
            _ => vec!["probe", cap],
        };
        let mut a = args.clone();
        a.extend_from_slice(&["--probe", probe.as_str(), "--port", NO_PORT]);
        let (rc, json, _) = run_json(&root, &home, &a);
        assert_eq!(rc, 5, "`{cap}` 应报能力不支持：{json:?}");
        assert_named(&json, "E9308", "capability-not-supported", cap);
        let have = json
            .get("error")
            .and_then(|e| e.get("detail"))
            .and_then(|d| d.get("have"))
            .and_then(json_arr)
            .map(|a| a.iter().filter_map(Json::as_str).collect::<Vec<_>>())
            .unwrap_or_default();
        assert_eq!(have, vec!["flash", "reset", "verify"], "cap={cap}");
    }
}

/// **`--baud` 超范围 ⇒ 用法错 `E9309`**（不静默钳制）。
#[test]
fn an_out_of_range_baud_is_a_usage_error() {
    let (root, home, bin) = project_with("baud", &[air2m_board()], &esp_image(5, 4096));
    let probe = probe_str();
    let (rc, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
            "--baud",
            "4000000",
            "--dry-run",
        ],
    );
    assert_eq!(rc, 2);
    assert_named(&json, "E9309", "usage", "--baud 超范围");
}

/// **本后端零 host 工具依赖**：把 `PATH` 清空也得照跑（`E9301` 在这条路径上**不存在**）。
///
/// 如实记一笔：`spec/probes.md` §5 的 `E9301`（工具缺失）是给 **`external-tool`** 后端与
/// `debug` 的 GDB 客户端用的；自研的 ESP ROM 后端**一个外部命令都不发**（协议、复位序列、
/// 读回对账全在 `zl` 里），所以这里没有"工具缺失"可点名 —— 与其编一个假依赖，不如把
/// "不发外部命令"钉成断言（离线用 dry-run 证明；真机上另用 `env -i PATH=` 跑过一次完整的
/// 烧写 + 读回对账，输出记在 `docs/15` §6.8 的 R15 行）。
#[test]
fn the_backend_needs_no_host_tool_at_all() {
    let (root, home, bin) = project_with("notool", &[air2m_board()], &boot_chain_image(5, 4096));
    let probe = probe_str();
    let out = Command::new(zl())
        .args([
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            &probe,
            "--port",
            NO_PORT,
            "--dry-run",
            "--format",
            "json",
        ])
        .env("ZL_HOME", &home)
        .env("PATH", "")
        .current_dir(&root)
        .output()
        .expect("运行 zl");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert_eq!(
        out.status.code(),
        Some(0),
        "PATH 清空后 dry-run 仍必须成功（没有外部工具可依赖）：{stdout}"
    );
    let v = zl_json::parse(&stdout).expect("合法 JSON");
    assert_eq!(v.bool_at("ok"), Some(true));
}

/// **`zl probe list` 里看得到这个探针**（内置包真的物化出来了），能力矩阵也对得上。
#[test]
fn the_probe_is_listed_with_its_protocol_and_capabilities() {
    let (root, home, _bin) = project_with("list", &[air2m_board()], &esp_image(5, 4096));
    let (rc, json, _) = run_json(&root, &home, &["probe", "list"]);
    assert_eq!(rc, 0);
    let probes = json
        .get("result")
        .and_then(|r| r.get("probes"))
        .and_then(json_arr)
        .expect("result.probes");
    let me = probes
        .iter()
        .find(|p| p.get("name").and_then(Json::as_str) == Some("zhul/esp32c3-serial"))
        .unwrap_or_else(|| panic!("probe list 里没有 zhul/esp32c3-serial：{probes:?}"));
    assert_eq!(
        me.get("backend").and_then(Json::as_str),
        Some("serial-bootloader")
    );
    let caps: Vec<&str> = me
        .get("capabilities")
        .and_then(json_arr)
        .unwrap()
        .iter()
        .filter_map(Json::as_str)
        .collect();
    assert_eq!(caps, vec!["flash", "reset", "verify"]);
}

// ───────────────────────── ③ 真端口只读验证（不写 Flash）─────────────────────────

/// **真端口上的只读验证**：`SYNC` + `READ_REG(0x40001000)` + `GET_SECURITY_INFO` + `READ_REG(UARTDEV_BUF_NO)`，
/// 断言拿到的是 **ESP32-C3**（魔数在出处表里、`chip_id == 5`、`UARTDEV_BUF_NO == 3` = 内置 USB Serial/JTAG）
/// —— 而且**一个字节都不写 Flash**（只发 0x08 / 0x0A / 0x14）。
///
/// 端口不在时**如实跳过并打印原因**（不假装跑过）。
#[test]
fn real_port_read_only_identifies_an_esp32c3() {
    use zl_probe::esp_rom;

    if !real_board_enabled() {
        return;
    }
    let port = real_port();
    // 端口是外部设备节点（tty）：只能判断"在不在"，没有可读回的内容 —— 它只是跳过闸门。
    // 真断言在下面（只读帧名白名单、魔数/chip_id/UARTDEV_BUF_NO、Flash 头逐字节）。
    let port_present = Path::new(&port).exists(); // 弱断言-可接受：外部端口在不在（跳过闸门）
    if !port_present {
        eprintln!("未验证：端口 {port} 不在（插上板子或设 ZL_ESP32C3_PORT 再跑）");
        return;
    }
    let _guard = REAL_PORT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(mut rom) = open_real(&port) else {
        return;
    };
    let steps = rom.connect().expect("进下载模式");
    let id = rom.identify(5).expect("识别芯片");
    assert!(
        esp_rom::ESP32C3_MAGICS.contains(&id.magic),
        "魔数 0x{:08X} 不在 ESP32-C3 的表里（targets/esp32c3.py）",
        id.magic
    );
    assert_eq!(id.chip_id, 5, "GET_SECURITY_INFO 的 chip_id 应为 5");
    assert_eq!(
        id.uart_no,
        esp_rom::UARTDEV_BUF_NO_USB_JTAG_SERIAL,
        "本机这块板走的是内置 USB Serial/JTAG（UARTDEV_BUF_NO == 3）"
    );
    // **只读**：到目前为止发出的帧只可能是 sync / sync-tail / read-reg / get-security-info
    let names: Vec<&str> = rom.frames().iter().map(|f| f.name.as_str()).collect();
    for n in &names {
        assert!(
            *n == "sync"
                || n.starts_with("sync-tail")
                || n.starts_with("read-reg")
                || *n == "get-security-info",
            "只读验证里出现了别的动作：{names:?}"
        );
    }
    // 原始响应字节：贴出来供离线复核（这也是"协议真的通了"的证据）
    eprintln!("端口：{port}");
    eprintln!("复位步骤：{steps:?}");
    eprintln!(
        "识别：magic=0x{:08X} chip_id={} api_version={} uart_no={} usb_jtag_serial={}",
        id.magic, id.chip_id, id.api_version, id.uart_no, id.usb_jtag_serial
    );
    eprintln!("发出字节（SLIP 之后）：{}", rom.sent_hex());
    eprintln!("原始响应字节：{}", rom.received_hex());
    // 读一次 Flash（只读）：偏移 0 是出厂二级引导，头必然是 ESP 镜像魔数 0xE9
    rom.spi_attach(0).expect("SPI_ATTACH");
    let head = rom.read_flash(0, 64).expect("读 Flash 头");
    assert_eq!(
        head[0],
        zl_esp_image::image::ESP_IMAGE_MAGIC,
        "偏移 0 应是 ESP 镜像"
    );
    eprintln!(
        "Flash @0 前 16 字节：{}",
        zl_probe::esp_rom::hex_for_tests(&head[..16])
    );
}

/// **`reset` 真的把芯片带出下载模式**（真端口；**不写 Flash**）：发完之后再 `SYNC` 应该不通。
/// 端口不在时如实跳过。
#[test]
fn real_port_reset_leaves_download_mode() {
    use zl_probe::esp_rom;

    if !real_board_enabled() {
        return;
    }
    let port = real_port();
    // 端口是外部设备节点（tty）：跳过闸门，同 `real_port_read_only_identifies_an_esp32c3`。
    let port_present = Path::new(&port).exists(); // 弱断言-可接受：外部端口在不在（跳过闸门）
    if !port_present {
        eprintln!("未验证：端口 {port} 不在");
        return;
    }
    let _guard = REAL_PORT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(mut rom) = open_real(&port) else {
        return;
    };
    rom.connect().expect("进下载模式");
    rom.identify(5).expect("识别芯片");
    rom.spi_attach(0).expect("SPI_ATTACH");
    let arg = rom.run_user_code().expect("让 ROM 跑用户代码");
    assert_eq!(arg, 1, "FLASH_END 的参数 1 = 跑用户代码（实测）");
    esp_rom::hard_reset(rom.transport()).expect("RTS 硬复位");
    // 再 SYNC：不通过 = 芯片已经离开下载模式 ✓
    let lost = rom.sync().is_err();
    eprintln!(
        "reset 之后再 SYNC：{}",
        if lost {
            "不通（已离开下载模式）"
        } else {
            "仍然通"
        }
    );
    assert!(lost, "reset 之后芯片不该还在下载模式里");
}
