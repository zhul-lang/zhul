//! **自定义分区表 + `zl flash --partition-table`**（2026-10-21）的可执行断言。
//!
//! 这一条要钉的是三件**互相独立、坏起来症状却很像**的事：
//!
//! 1. **芯片包里的表**（`[boot.idf]`）：偏移/扇区大小/对齐/三条条目必须自洽
//!    （首尾相接、不越界、app 偏移与 `[boot.esp-rom] app_offset` 同一个数），而且
//!    `factory` 的结束地址不许越过**出厂二级引导自报的 2 MB**（真板日志原文见芯片包 `SOURCE`）；
//! 2. **打包字节**：`--partition-table auto` 打出来的就是官方 `gen_esp32part.py` 的字节
//!    （SHA-256 是那份工具跑出来的固定值；打包器在 `zl_esp_image::boot_chain`，
//!    仓库里已有"与 gen_esp32part 逐字节相同"的单元测试，这里钉**这条链路上的调用**）；
//! 3. **动手之前就拒绝**：表里的 app 分区装不下这次的产物 ⇒ `E9304`，不许先烧再发现。
//!
//! 全部走 `--dry-run`（**连串口都不打开**，所以用一个不可能存在的端口名），
//! 在任何机器上都能复现 —— 真板那一次（14 步全 ok + 复位后串口日志）记在
//! `examples/ble-advertise-c6/README.md` §4.1。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_json::Json;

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

const CHIP: &str = "packages/chip/espressif/esp32c6";
const BOARD: &str = "packages/board/zhul/esp32c6_ch343_16mb";
const PROBE: &str = "packages/probe/zhul/esp32c6-serial";

/// 这个路径上的串口设备**不可能存在**：dry-run 一旦去开端口就会失败，于是"没开串口"被这条测试钉住。
const NO_PORT: &str = "/dev/cu.zl-no-such-port-c6";

fn fresh(tag: &str) -> PathBuf {
    let dir = root().join(format!("target/zl-e2e/c6-pt-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    dir
}

/// 一个**最小但合法形状**的 ESP 应用镜像：首字节 `0xE9`、扩展头偏移 12 处 `chip_id = 13`。
///
/// `--dry-run` 只做"是不是给这颗芯片的镜像"的字节判据（`zl_esp_rom::image_chip_id`），
/// 不解析段表，所以夹具不必是一份真能启动的镜像 —— 它的作用是让 dry-run 走到分区表那一步。
fn app_image(chip_id: u16, len: usize) -> Vec<u8> {
    let mut b = vec![0u8; len.max(64)];
    b[0] = 0xE9;
    b[12..14].copy_from_slice(&chip_id.to_le_bytes());
    b
}

fn write_project(dir: &Path, source: &str) {
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"e2e-c6-pt\"\nversion = \"0.0.0\"\nkind = \"app\"\n\
             description = \"e2e\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\
             \"espressif/esp32c6\" = {{ path = \"{}\" }}\n\
             \"zhul/esp32c6_ch343_16mb\" = {{ path = \"{}\" }}\n",
            root().join(CHIP).display(),
            root().join(BOARD).display()
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/main.zl"), source).unwrap();
}

fn run_json(cwd: &Path, args: &[&str]) -> (i32, Json) {
    let out = Command::new(zl())
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("跑 zl 失败");
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let json = zl_json::parse(&text).unwrap_or_else(|e| {
        panic!(
            "stdout 不是 JSON（{e}）：\n{text}\n--- stderr ---\n{}",
            String::from_utf8_lossy(&out.stderr)
        )
    });
    (out.status.code().unwrap_or(-1), json)
}

// ───────────────────────── ① 芯片包里的表 ─────────────────────────

/// `[boot.idf]` 必须自洽：偏移/扇区、五条条目首尾相接、app 偏移与 `[boot.esp-rom]` 同一个数、
/// 结束地址不超过出厂引导自报的 2 MB。
#[test]
fn c6_chip_package_declares_a_consistent_partition_table() {
    let text = std::fs::read_to_string(root().join(CHIP).join("chip.toml")).expect("读 chip.toml");
    for key in [
        "partition_table_offset     = 0x8000",
        "partition_table_flash_size = 0x1000",
        "app_align                  = 0x10000",
        "data_align                 = 0x1000",
    ] {
        assert!(text.contains(key), "chip.toml 缺 `{key}`");
    }
    // 五条条目：标签/类型/子类/偏移/大小（顺序与 CSV 一致）。
    // `zb_fct` / `zb_storage` 是 Zigbee（ZBOSS 的出厂配置 + NVRAM）要的那两条 ——
    // 见 chip.toml 里各自的注释（`zb_osif_nvram_init()` 做两次查找，缺一条就 abort）。
    for (label, ty, sub, off, size) in [
        ("nvs", "data", "0x02", "0x9000", "0x6000"),
        ("phy_init", "data", "0x01", "0xF000", "0x1000"),
        ("factory", "app", "0x00", "0x10000", "0x1D0000"),
        ("zb_fct", "data", "0x81", "0x1E0000", "0x10000"),
        ("zb_storage", "data", "0x81", "0x1F0000", "0x10000"),
    ] {
        let block = text
            .split(&format!("[boot.idf.partition.{label}]"))
            .nth(1)
            .unwrap_or_else(|| panic!("chip.toml 缺 [boot.idf.partition.{label}]"));
        let head = &block[..block.find('[').unwrap_or(block.len())];
        for want in [
            format!("type    = \"{ty}\""),
            format!("subtype = {sub}"),
            format!("offset  = {off}"),
            format!("size    = {size}"),
        ] {
            assert!(head.contains(&want), "{label} 条目缺 `{want}`");
        }
    }
    // 首尾相接 + 不越过出厂引导自报的 2 MB（0x200000）
    // 表自己占 0x8000..0x9000 一个扇区，所以第一条从 0x9000 开始接。
    let mut off = 0x8000u32 + 0x1000;
    for (label, next, size) in [
        ("nvs", 0x9000u32, 0x6000u32),
        ("phy_init", 0xF000, 0x1000),
        ("factory", 0x10000, 0x1D0000),
        ("zb_fct", 0x1E0000, 0x10000),
        ("zb_storage", 0x1F0000, 0x10000),
    ] {
        assert_eq!(
            off, next,
            "分区 {label} 的偏移与上一条的结尾不一致（有洞或重叠）"
        );
        off = next + size;
    }
    // 最后一条（`zb_storage`）的结束地址 = 2 MiB 边界
    let factory_end = off;
    assert_eq!(factory_end, 0x200_000, "最后一条分区应恰好顶到 0x200000");
    assert!(
        factory_end <= 0x200_000,
        "分区结束地址 0x{factory_end:X} 越过出厂二级引导自报的 2 MB —— 真板实测那种表会让引导停在 \
         `esp_partition_table_verify()` 里（芯片包 SOURCE §6.1）"
    );
    // `[boot.esp-rom] app_offset` 必须与 factory 的偏移是同一个数
    assert!(
        text.contains("app_offset      = 0x10000"),
        "`[boot.esp-rom] app_offset` 必须与 factory 的 offset 一致"
    );

    // 事实要留证据：**出厂引导自报 2 MB 的那行原始日志**必须写在 SOURCE 里
    let source = std::fs::read_to_string(root().join(CHIP).join("SOURCE")).expect("读 SOURCE");
    assert!(
        source.contains("SPI Flash Size : 2MB"),
        "SOURCE 缺出厂引导自报 2 MB 的原始日志（那是 factory 上限的唯一来源）"
    );
    assert!(
        source.contains("001e0000"),
        "SOURCE 缺真板引导日志里 `2 factory … 001e0000` 那一行"
    );
    // `zb_storage` 那一条：真板引导日志逐字（`3 zb_storage … 01 81 001f0000 00010000`）
    assert!(
        source.contains("001f0000"),
        "SOURCE 缺真板引导日志里 `zb_storage … 001f0000` 那一行"
    );
    // `zb_fct` 那一条：真板引导日志逐字（`3 zb_fct … 01 81 001e0000 00010000`）
    assert!(
        source.contains("3 zb_fct") && source.contains("001e0000 00010000"),
        "SOURCE 缺真板引导日志里 `3 zb_fct … 01 81 001e0000 00010000` 那一行"
    );
}

// ───────────────────────── ② auto 打包的字节 ─────────────────────────

/// `--dry-run --partition-table auto`：计划里写清两步、报告里的字节摘要 == 官方工具的字节。
///
/// `520c18ca…` 是入库的官方 `gen_esp32part.py`（Apache-2.0）对同一份 CSV 的输出，
/// 复现命令见 `spec/probes.md` §6.8 与 `crates/zl-esp-rom` 的同名单元测试。
#[test]
fn dry_run_packs_the_table_from_the_chip_package() {
    let dir = fresh("auto");
    write_project(&dir, "fn main() {\n}\n");
    let app = dir.join("app.bin");
    std::fs::write(&app, app_image(13, 1024)).unwrap();

    let (code, j) = run_json(
        &dir,
        &[
            "flash",
            app.to_str().unwrap(),
            "--probe",
            root().join(PROBE).to_str().unwrap(),
            "--port",
            NO_PORT,
            "--partition-table",
            "auto",
            "--dry-run",
            "--format",
            "json",
        ],
    );
    assert_eq!(code, 0, "dry-run 应当成功：{j:?}");
    let r = j.get("result").expect("result");
    assert_eq!(r.bool_at("dryRun"), Some(true));
    assert_eq!(r.str_at("partitionTableOffset"), Some("0x00008000"));
    assert_eq!(r.int_at("partitionTableBytes"), Some(3072));
    assert_eq!(
        r.str_at("partitionTableSha256"),
        Some("sha256-a5fa25612a65ce758b425ed82e102662fc806af6164a4ac7fd2c71048479d23b")
    );
    assert_eq!(
        r.str_at("partitionTableMd5"),
        Some("7c1a66a82bef3904c7f0187f9e6b3905")
    );
    let entries: Vec<&str> = r
        .arr_at("partitionTableEntries")
        .expect("partitionTableEntries")
        .iter()
        .filter_map(|v| v.as_str())
        .collect();
    assert_eq!(
        entries,
        vec![
            "nvs data@0x00009000+0x6000",
            "phy_init data@0x0000F000+0x1000",
            "factory app@0x00010000+0x1D0000",
            "zb_fct data@0x001E0000+0x10000",
            "zb_storage data@0x001F0000+0x10000",
        ]
    );
    // 计划（text 与 json 同源）里必须写清"分区表先写、写完也读回"
    let plan = r.str_at("plan").unwrap_or("");
    assert!(
        plan.contains("分区表先写"),
        "dry-run 计划缺分区表那一步：{plan}"
    );
}

/// `--dry-run --partition-table auto --partitions <csv>`：**自定义 CSV** 也能走烧写计划
/// （与 `zl build --partitions` 同一个解析器；app 偏移仍必须等于芯片包的 `app_offset`）。
#[test]
fn dry_run_packs_the_table_from_a_custom_csv() {
    let dir = fresh("custom-csv");
    write_project(&dir, "fn main() {\n}\n");
    let app = dir.join("app.bin");
    std::fs::write(&app, app_image(13, 1024)).unwrap();
    let csv = dir.join("my-partitions.csv");
    std::fs::write(
        &csv,
        "nvs_custom, data, nvs, 0x9000, 0x6000\n\
         phy_init,   data, phy, 0xF000, 0x1000\n\
         factory,    app,  factory, 0x10000, 0x1D0000\n",
    )
    .unwrap();

    let (code, j) = run_json(
        &dir,
        &[
            "flash",
            app.to_str().unwrap(),
            "--probe",
            root().join(PROBE).to_str().unwrap(),
            "--port",
            NO_PORT,
            "--partition-table",
            "auto",
            "--partitions",
            csv.to_str().unwrap(),
            "--dry-run",
            "--format",
            "json",
        ],
    );
    assert_eq!(code, 0, "dry-run 应当成功：{j:?}");
    let r = j.get("result").expect("result");
    assert_eq!(r.bool_at("dryRun"), Some(true));
    assert_eq!(r.int_at("partitionTableBytes"), Some(3072));
    let src = r.str_at("partitionTableSource").unwrap_or("");
    assert!(
        src.contains("--partitions") && src.contains("my-partitions.csv"),
        "来源要点名自定义 CSV：{src}"
    );
    let entries: Vec<&str> = r
        .arr_at("partitionTableEntries")
        .expect("partitionTableEntries")
        .iter()
        .filter_map(|v| v.as_str())
        .collect();
    assert_eq!(entries[0], "nvs_custom data@0x00009000+0x6000");
    assert_eq!(entries[2], "factory app@0x00010000+0x1D0000");
}

/// app 偏移不在芯片包的 `app_offset` 上 ⇒ **动手之前** `E9303`（烧写偏移不跟着自定义表走）。
#[test]
fn a_custom_csv_with_a_different_app_offset_is_refused() {
    let dir = fresh("custom-csv-bad-offset");
    write_project(&dir, "fn main() {\n}\n");
    let app = dir.join("app.bin");
    std::fs::write(&app, app_image(13, 1024)).unwrap();
    let csv = dir.join("my-partitions.csv");
    std::fs::write(
        &csv,
        "nvs, data, nvs, 0x9000, 0x6000\nfactory, app, factory, 0x20000, 0x1D0000\n",
    )
    .unwrap();

    let (code, j) = run_json(
        &dir,
        &[
            "flash",
            app.to_str().unwrap(),
            "--probe",
            root().join(PROBE).to_str().unwrap(),
            "--port",
            NO_PORT,
            "--partition-table",
            "auto",
            "--partitions",
            csv.to_str().unwrap(),
            "--dry-run",
            "--format",
            "json",
        ],
    );
    assert_ne!(code, 0, "app 偏移不符必须拒绝：{j:?}");
    let log = format!("{j:?}");
    assert!(
        log.contains("E9303") && log.contains("app_offset"),
        "诊断要点名 app_offset：{log}"
    );
}

/// `zl probe flash --dry-run --partition-table auto --partitions <csv>`：**另一条入口**
/// （`zl probe <能力>`）也吃同一个 `--partitions` —— 两条入口共用 `session::Request`。
#[test]
fn probe_flash_dry_run_also_accepts_a_custom_csv() {
    let dir = fresh("custom-csv-probe-path");
    write_project(&dir, "fn main() {\n}\n");
    let app = dir.join("app.bin");
    std::fs::write(&app, app_image(13, 1024)).unwrap();
    let csv = dir.join("my-partitions.csv");
    std::fs::write(
        &csv,
        "nvs_custom, data, nvs, 0x9000, 0x6000\n\
         phy_init,   data, phy, 0xF000, 0x1000\n\
         factory,    app,  factory, 0x10000, 0x1D0000\n",
    )
    .unwrap();

    let (code, j) = run_json(
        &dir,
        &[
            "probe",
            "flash",
            app.to_str().unwrap(),
            "--probe",
            root().join(PROBE).to_str().unwrap(),
            "--port",
            NO_PORT,
            "--partition-table",
            "auto",
            "--partitions",
            csv.to_str().unwrap(),
            "--dry-run",
            "--format",
            "json",
        ],
    );
    assert_eq!(code, 0, "`zl probe flash --dry-run` 应当成功：{j:?}");
    let r = j.get("result").expect("result");
    let src = r.str_at("partitionTableSource").unwrap_or("");
    assert!(
        src.contains("my-partitions.csv"),
        "`zl probe flash` 这条入口也要用上自定义 CSV：{src}"
    );
    let entries: Vec<&str> = r
        .arr_at("partitionTableEntries")
        .expect("partitionTableEntries")
        .iter()
        .filter_map(|v| v.as_str())
        .collect();
    assert_eq!(entries[0], "nvs_custom data@0x00009000+0x6000");
}

/// `--partitions` 单给（没有 `--partition-table auto`）⇒ **用法错点名**，不许静默忽略。
#[test]
fn partitions_without_an_auto_table_is_a_usage_error() {
    let dir = fresh("partitions-without-auto");
    write_project(&dir, "fn main() {\n}\n");
    let app = dir.join("app.bin");
    std::fs::write(&app, app_image(13, 1024)).unwrap();
    let csv = dir.join("my-partitions.csv");
    std::fs::write(
        &csv,
        "nvs, data, nvs, 0x9000, 0x6000\nfactory, app, factory, 0x10000, 0x1D0000\n",
    )
    .unwrap();

    let (code, j) = run_json(
        &dir,
        &[
            "flash",
            app.to_str().unwrap(),
            "--probe",
            root().join(PROBE).to_str().unwrap(),
            "--port",
            NO_PORT,
            "--partitions",
            csv.to_str().unwrap(),
            "--dry-run",
            "--format",
            "json",
        ],
    );
    assert_ne!(code, 0, "单给 --partitions 必须拒绝：{j:?}");
    let log = format!("{j:?}");
    assert!(
        log.contains("--partition-table auto") && log.contains("--partitions"),
        "诊断要点名两者关系：{log}"
    );
}

// ───────────────────────── ③ 装不下就当场拒绝 ─────────────────────────

/// 表里的 app 分区装不下这次的产物 ⇒ **动手之前** `E9304`（不打开串口、不擦不写）。
///
/// 这条正是本轮那个坑的护栏：出厂 `factory` 只有 1 MiB，而带蓝牙的镜像 1037840 B ——
/// 先烧一半再发现装不下，板子就停在"表指着 3 MiB、应用还是旧的"那一半里。
#[test]
fn a_table_that_cannot_hold_the_artifact_is_refused_before_touching_the_board() {
    use zl_esp_image::boot_chain::{Partition, PartitionRules, pack_partition_table};

    let dir = fresh("too-small");
    write_project(&dir, "fn main() {\n}\n");

    // 一张 app 只有 0x20000（128 KiB）的表 —— 与真板无关，纯粹是"装不下"的夹具
    let table = pack_partition_table(
        &[
            Partition::new("nvs", "data", 0x02, 0x9000, 0x6000),
            Partition::new("phy_init", "data", 0x01, 0xF000, 0x1000),
            Partition::new("factory", "app", 0x00, 0x10000, 0x2_0000),
        ],
        &PartitionRules {
            app_align: 0x10000,
            data_align: 0x1000,
        },
    )
    .expect("打包夹具表");
    let table_path = dir.join("pt-small.bin");
    std::fs::write(&table_path, &table).unwrap();

    let app = dir.join("app.bin");
    std::fs::write(&app, app_image(13, 200 * 1024)).unwrap();

    let (code, j) = run_json(
        &dir,
        &[
            "flash",
            app.to_str().unwrap(),
            "--probe",
            root().join(PROBE).to_str().unwrap(),
            "--port",
            NO_PORT,
            "--partition-table",
            table_path.to_str().unwrap(),
            "--dry-run",
            "--format",
            "json",
        ],
    );
    assert_eq!(code, 1, "装不下应当是失败退出码 1：{j:?}");
    assert_eq!(
        j.get("error")
            .and_then(|e| e.get("code"))
            .and_then(Json::as_str),
        Some("E9304")
    );
    assert!(
        j.get("error")
            .and_then(|e| e.get("detail"))
            .and_then(|d| d.get("partitionSize"))
            .and_then(Json::as_str)
            == Some("0x00020000"),
        "detail 里要写清 app 分区有多大：{j:?}"
    );
}
