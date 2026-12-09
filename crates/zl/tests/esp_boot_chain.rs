//! **ESP32-C3 启动链的可执行断言**（`zl build --boot-chain`；`spec/packages.md` §4.5）。
//!
//! 修前的事实：`zl build` 只产 `app.espimage.bin`（**应用镜像**），而 ROM 上电去的是
//! **Flash 偏移 0** 的**二级引导** —— 把应用镜像单独烧到 `0x10000`，板子复位后不会跑
//! 我们的代码（本仓库真板实测：`Illegal instruction` + `PC = 0`）。本文件验的是修后契约：
//!
//! 1. **每个组成部分的偏移与长度逐项断言**：引导 @0、分区表 @0x8000、应用 @0x10000，
//!    各自**逐字节**等于构建目录里对应的中间产物；空隙按 esptool `merge_bin` 的口径补 `0xFF`；
//! 2. **分区表逐字节**：魔数 `0x50AA`、**IDF 默认单 app 表的三条**（`nvs` / `phy_init` /
//!    `factory`）的字段与首尾相接、MD5 条目与补齐
//!    —— 并与官方 `gen_esp32part.py`（入库副本，Apache-2.0）**逐字节对拍**；
//! 3. **应用镜像头**：魔数 `0xE9`、`chip_id = 5`、入口 == ELF 的 `e_entry`、段表可解析；
//! 4. **编不进引导链时点名 `E8004`**：拿不到二级引导 / 缓存里那一份 SHA-256 不符 /
//!    chip_id 不对 / 段没落在 SRAM —— 四条各一条断言（**不许静默产出"能烧但跑不了"的镜像**）。
//!
//! 用的是仓库里**真实的**芯片包（`packages/chip/espressif/esp32c3`）与板级包
//! （`packages/board/air2m/core_esp32c3`），所以验的是"芯片包事实 → 产物"这条真链路。
//! 二级引导用的是**测试自造的**最小合法镜像（真产物是外部 ELF，见 §4.5 的许可证说明）。

use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// 这些用例共用同一份 fixture 与 `target/zl-build` 产物目录 ⇒ **串行**跑。
///
/// 并行跑时 `remove_dir_all` 与别人的构建互相踩，实测出现过"构建没打印引导链"这种假失败
/// （单跑一定过、全量偶发红）。这一条是**测试基建**的真 bug，不是业务逻辑问题。
static BUILD_LOCK: Mutex<()> = Mutex::new(());
use std::process::Command;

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

/// 找一个带 riscv32 后端的 clang（与 `esp_image.rs` / `riscv_bare.rs` 同一策略）。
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

/// 一个"夹具应用"目录：**只依赖仓库里真实的**板级包（因此也间接依赖真实芯片包）。
///
/// 每个测试自己一份目录：产物落在应用目录的 `target/zl-build/<slug>/` 下，
/// 几个测试共用同一个应用就会互相删/写同一批产物。
fn fixture_app(name: &str) -> PathBuf {
    let dir = root().join("target/zl-e2e").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname        = \"zhul/boot-chain-fixture\"\nversion     = \"0.1.0\"\n\
         kind        = \"app\"\ndescription = \"启动链回归夹具\"\nlicense     = \"MIT OR Apache-2.0\"\n\
         zl          = \">=0.3.0\"\nauthors     = [\"Zhul\"]\n\n[dependencies]\n\
         \"air2m/core_esp32c3\" = { path = \"../../../packages/board/air2m/core_esp32c3\" }\n",
    )
    .unwrap();
    // 源码直接复用示例（只把板级包换成用户手上那块 air2m core）——示例的内容不是本测试的变量
    let src = std::fs::read_to_string(root().join("examples/blink-c3/main.zl")).unwrap();
    let src = src.replace(
        "import \"espressif/esp32c3_devkitm_1\" as board",
        "import \"air2m/core_esp32c3\" as board",
    );
    // **每个夹具用不同的源文件名** ⇒ 不同的产物目录（`target/zl-build/rv32imc-release-src-<tag>`）。
    // 共用一个 `src/main.zl` 会让并行跑的测试互相删/写同一批产物（本仓库真踩过）。
    std::fs::write(dir.join(format!("src/{name}.zl")), src).unwrap();
    dir
}

/// 造一份**最小合法**的二级引导镜像（测试自己的实现，**不用**被测代码的打包器）。
///
/// 结构照 ESP 镜像格式：公共头 24 字节（魔数/段数/`flash_mode`/`flash_size|freq`/入口 +
/// 扩展头里的 `chip_id`）、一条 IRAM 段（地址 + 长度 + 数据）、16 对齐处的 XOR 校验和。
/// 参数可指定 `chip_id` 与段地址，用来造"点名报错"那几条用例。
fn bootloader_image(chip_id: u16, seg_addr: u32, entry: u32) -> Vec<u8> {
    let mut v = vec![0u8; 24];
    v[0] = 0xE9; // ESP_IMAGE_MAGIC
    v[1] = 1; // 段数
    v[2] = 2; // flash_mode = dio
    v[3] = 0x20; // flash_size|freq = 4MB|40m
    v[4..8].copy_from_slice(&entry.to_le_bytes());
    v[8] = 0xEE; // wp_pin = WP_PIN_DISABLED
    v[12..14].copy_from_slice(&chip_id.to_le_bytes());
    v[23] = 0; // 不附 SHA-256（测试要自己手算校验和）
    let data = [0x01u8, 0x02, 0x03, 0x04];
    v.extend_from_slice(&seg_addr.to_le_bytes());
    v.extend_from_slice(&(data.len() as u32).to_le_bytes());
    v.extend_from_slice(&data);
    let mut checksum = 0xEFu8;
    for b in data {
        checksum ^= b;
    }
    let pos = v.len();
    let pad = (16 - 1) - (pos % 16);
    v.resize(pos + pad, 0);
    v.push(checksum);
    v
}

/// 芯片包里 pin 的二级引导文件名（**从 `chip.toml` 里读**，测试不写死）。
fn pinned_bootloader_file() -> String {
    let text = std::fs::read_to_string(root().join("packages/chip/espressif/esp32c3/chip.toml"))
        .expect("读芯片包");
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("bootloader_file") {
            let v = rest.trim_start_matches([' ', '=']).trim();
            if let Some(v) = v.strip_prefix('"') {
                return v.split('"').next().unwrap().to_string();
            }
        }
    }
    panic!("芯片包里没有 bootloader_file");
}

struct Built {
    dir: PathBuf,
    stdout: String,
    stderr: String,
}

fn build_with_chain(fixture: &str, bootloader: Option<&Path>, extra: &[&str]) -> Option<Built> {
    let clang = riscv_clang()?;
    let app = fixture_app(fixture);
    let dir = root()
        .join("target/zl-build")
        .join(format!("rv32imc-release-src-{fixture}"));
    // 每个夹具一份产物目录，但同一个夹具可能在两次运行之间留下旧产物 —— 先清掉
    let _ = std::fs::remove_dir_all(&dir);
    let mut args: Vec<String> = vec![
        "build".into(),
        "--release".into(),
        "--target".into(),
        "zhul/rv32imc".into(),
        "--cc".into(),
        clang,
        "--boot-chain".into(),
    ];
    if let Some(b) = bootloader {
        args.push("--bootloader".into());
        args.push(b.display().to_string());
    }
    args.extend(extra.iter().map(|s| s.to_string()));
    args.push(app.join(format!("src/{fixture}.zl")).display().to_string());
    let out = Command::new(zl())
        .args(&args)
        .current_dir(root())
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    Some(Built {
        dir,
        stdout,
        stderr,
    })
}

/// 从镜像里按段表读出 `(地址, 长度, 数据偏移)`（与 `esp_image.rs` 同一读法）。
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

/// 一次构建，验东西最多的那条：偏移/长度 + 逐字节 + 分区表 + 镜像头 + 与官方工具对拍。
#[test]
fn boot_chain_puts_every_part_at_its_offset_byte_for_byte() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let bl = bootloader_image(5, 0x4038_0000, 0x4038_0000);
    let bl_path = root().join("target/zl-e2e/bl-fixture.bin");
    std::fs::create_dir_all(bl_path.parent().unwrap()).unwrap();
    std::fs::write(&bl_path, &bl).unwrap();
    let Some(b) = build_with_chain("chain-ok", Some(&bl_path), &[]) else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    assert!(
        b.stdout.contains("引导链："),
        "构建应打印引导链的组成部分：\n{}\n{}",
        b.stdout,
        b.stderr
    );
    // 与 S3 那条线一致的报告口径：给出"app 分区还能长多少"
    assert!(
        b.stdout.contains("app 分区余量"),
        "引导链报告要点名 app 分区余量：\n{}\n{}",
        b.stdout,
        b.stderr
    );
    let merged = std::fs::read(b.dir.join("flash.espimage.bin")).expect("合并镜像");
    let pt = std::fs::read(b.dir.join("partition-table.bin")).expect("分区表");
    let bl_out = std::fs::read(b.dir.join("bootloader.espimage.bin")).expect("引导镜像");
    let app = std::fs::read(b.dir.join("app.espimage.bin")).expect("应用镜像");

    // ① 每个组成部分的偏移与长度（逐项断言）
    assert_eq!(bl_out, bl, "给的 .bin 应原样作为引导部分");
    assert_eq!(pt.len(), 0xC00, "分区表与 gen_esp32part.py 一样是 0xC00");
    assert_eq!(
        merged.len(),
        0x10000 + app.len(),
        "合并镜像 = 引导/分区表区(0x10000) + 应用({})",
        app.len()
    );
    assert_eq!(&merged[0..bl.len()], &bl[..], "引导必须在偏移 0");
    assert_eq!(
        &merged[0x8000..0x8000 + pt.len()],
        &pt[..],
        "分区表必须在 0x8000"
    );
    assert_eq!(&merged[0x10000..], &app[..], "应用必须在 0x10000");
    // 空隙按 esptool merge_bin 的口径补 0xFF（不是 0x00）
    assert!(
        merged[bl.len()..0x8000].iter().all(|&x| x == 0xFF),
        "引导与分区表之间的空隙应为 0xFF"
    );
    assert!(
        merged[0x8000 + pt.len()..0x10000]
            .iter()
            .all(|&x| x == 0xFF),
        "分区表与应用之间的空隙应为 0xFF"
    );
    // 打印出来的偏移/长度也要在
    for want in [
        "bootloader @ 0x000000",
        "partition-table @ 0x008000",
        "app @ 0x010000",
    ] {
        assert!(
            b.stdout.contains(want),
            "组成清单里少了 `{want}`：\n{}",
            b.stdout
        );
    }

    // ② 分区表逐字节：**IDF 默认单 app 表的三条**（nvs / phy_init / factory）+ MD5 + 补齐
    //
    // 修前这张表只有 `factory` 一条 ⇒ `nvs_flash_init()` 找不到 data/nvs 分区、PHY 校准
    // 数据不持久化（`wifi.c` 会打印这条降级）。现在三条都在，且**首尾相接**：
    // 分区表 @0x8000（一个扇区）⇒ nvs @0x9000（0x6000）⇒ phy_init @0xF000（0x1000）
    // ⇒ app @0x10000（64 KB 对齐）。来源：esp-idf v5.1.4 `partitions_singleapp.csv`。
    assert_eq!(&pt[0..2], &[0xAA, 0x50], "条目魔数 0x50AA（小端）");
    assert_eq!(pt[2], 0x01, "nvs 是 data 分区（type = 1）");
    assert_eq!(
        pt[3], 0x02,
        "nvs 的 subtype = 2（gen_esp32part.py 的 SUBTYPES）"
    );
    assert_eq!(
        u32::from_le_bytes([pt[4], pt[5], pt[6], pt[7]]),
        0x9000,
        "nvs 偏移（分区表 0x8000 之后一个 4 KB 扇区）"
    );
    assert_eq!(
        u32::from_le_bytes([pt[8], pt[9], pt[10], pt[11]]),
        0x6000,
        "nvs 大小（IDF 默认表的 24 KB）"
    );
    assert_eq!(&pt[12..16], b"nvs\0");
    assert!(pt[16..28].iter().all(|&x| x == 0));
    // 条目 1：phy_init（data/phy = 0x01），0xF000 + 0x1000
    assert_eq!(&pt[32..34], &[0xAA, 0x50], "条目 1 魔数");
    assert_eq!(pt[34], 0x01, "phy_init 是 data 分区");
    assert_eq!(pt[35], 0x01, "phy_init 的 subtype = 1（phy）");
    assert_eq!(
        u32::from_le_bytes([pt[36], pt[37], pt[38], pt[39]]),
        0xF000,
        "phy_init 偏移（nvs 0x9000 + 0x6000）"
    );
    assert_eq!(
        u32::from_le_bytes([pt[40], pt[41], pt[42], pt[43]]),
        0x1000,
        "phy_init 大小（一个 4 KB 扇区）"
    );
    assert_eq!(&pt[44..53], b"phy_init\0");
    // 条目 2：factory app（type 0/subtype 0），0x10000 + （板载 4 MB − 0x10000）
    assert_eq!(&pt[64..66], &[0xAA, 0x50], "条目 2 魔数");
    assert_eq!(pt[66], 0x00, "type = app");
    assert_eq!(pt[67], 0x00, "subtype = factory");
    assert_eq!(
        u32::from_le_bytes([pt[68], pt[69], pt[70], pt[71]]),
        0x10000,
        "factory app 偏移"
    );
    assert_eq!(
        u32::from_le_bytes([pt[72], pt[73], pt[74], pt[75]]),
        0x40_0000 - 0x10000,
        "app 分区大小 = 板载 4 MB − 0x10000（板级包 [flash] len）"
    );
    assert_eq!(&pt[76..83], b"factory");
    assert!(pt[83..92].iter().all(|&x| x == 0));
    // 三条首尾相接（重叠是"烧上去不启动"的那类错）
    assert_eq!(
        0x8000 + 0x1000 + 0x6000 + 0x1000,
        0x10000,
        "分区表扇区 + nvs + phy_init 必须正好接到 app 偏移"
    );
    // MD5 条目在三条之后（96 字节处）：EB EB + 14×FF + 16 字节 MD5
    assert_eq!(&pt[96..98], &[0xEB, 0xEB], "MD5 条目魔数");
    assert!(
        pt[98..112].iter().all(|&x| x == 0xFF),
        "MD5 条目的 14 个 0xFF"
    );
    assert!(
        pt[128..].iter().all(|&x| x == 0xFF),
        "MD5 之后的表尾（到 0xC00）补齐 0xFF"
    );

    // ③ 应用镜像头逐字节：魔数 / chip_id / 入口 == ELF 的 e_entry / 段表可走完
    assert_eq!(app[0], 0xE9);
    assert_eq!(
        u16::from_le_bytes([app[12], app[13]]),
        5,
        "chip_id = ESP32-C3"
    );
    let elf = std::fs::read(b.dir.join("app.elf")).expect("ELF");
    let e_entry = u32::from_le_bytes([elf[24], elf[25], elf[26], elf[27]]);
    assert_eq!(
        u32::from_le_bytes([app[4], app[5], app[6], app[7]]),
        e_entry,
        "镜像头里的入口必须等于 ELF 的 e_entry"
    );
    let segs = read_segments(&app);
    assert!(!segs.is_empty());
    for (addr, len, off) in &segs {
        assert!(off + *len as usize <= app.len(), "段表越界");
        // **只有 flash 段**要求"数据起点与地址同余（mod 64 KB）"：这条是 ESP 镜像格式对
        // MMU 映射段的要求（`IROM_ALIGN`），esptool 的对齐填充也只作用在 flash 段上；
        // RAM 段（0x4038xxxx / 0x3FC8xxxx）是按文件顺序接着写的、**没有**这条要求。
        // 以前这里对所有非 0 地址都断言，只是碰巧成立（RAM 段恰好同余）；DRAM 里多几个
        // 字节（本轮 `wifi.c` 的 keep 表多了一项）就会红 —— 那是**断言写宽了**，不是产物错。
        let is_flash =
            (0x3C00_0000..0x3C80_0000).contains(addr) || (0x4200_0000..0x4280_0000).contains(addr);
        if is_flash {
            assert_eq!(
                (*off as u32) % 65536,
                addr % 65536,
                "flash 段 0x{addr:08X} 的数据起点与地址不同余（mod 64 KB）"
            );
        }
    }
    // flash 段确实在（否则上面那条断言会退化成"什么都不查"）
    assert!(
        segs.iter()
            .any(|(a, _, _)| (0x4200_0000..0x4280_0000).contains(a)),
        "应用镜像里应当有 IROM 段（0x42xxxxxx）：{segs:?}"
    );

    // ③′ **`.dram0.data` 必须落在段表里它自己的地址上**（这是"应用跑不起来"的根因）。
    //
    // 修前这张段表（`examples/wifi-scan`，release）：
    // `[1] load_addr=0x00000000 data_len=18368` —— `.dram0.data` 的 9080 字节初值
    // 被**整个搬进一个 `addr = 0`** 的对齐填充段，段表里**再也没有** `0x3FC89400`。
    // 而二级引导对 `load_addr < 0x10000000` 的段一律当填充**跳过**
    //（esp-idf v5.1.4 `components/bootloader_support/src/esp_image_format.c:782-788`：
    // `if (load_addr < 0x10000000) return false;  // 0x0 (padding block)`）
    // ⇒ DRAM 初值永不加载 ⇒ 应用跑不起来。esptool v4.8.1 `split_image()`
    //（`esptool/bin_image.py:134-144`）是**保留 RAM 段原地址**的。
    //
    // 地址**从 ELF 的 `.dram0.data` 节取**（`sh_addr`），**不写死 `0x3FC89400`**：
    // 硬编码会把"链接脚本换了地址"这种真变化变成静默通过。
    let sections = zl_esp_image::image::parse_sections(&elf);
    let dram = sections
        .iter()
        .find(|s| s.name == b".dram0.data")
        .expect("夹具的 ELF 里应有 `.dram0.data`（PROGBITS、addr != 0、size > 0）");
    let dram_lo = dram.addr;
    let dram_hi = dram.addr + dram.size;
    assert!(
        segs.iter().any(|(addr, _, _)| *addr == dram_lo),
        "段表里必须有一段 load_addr == `.dram0.data` 的 vaddr（0x{dram_lo:08X}）——\
         修前它被搬进一个 addr = 0 的填充段，二级引导会把它当填充跳过：{segs:?}"
    );
    // 覆盖**整个** `[vaddr, vaddr + size)`：被 `split_image()` 切开时是若干**地址连续**的段
    let mut run: Vec<(u32, u32, usize)> = segs
        .iter()
        .filter(|(addr, len, _)| *addr >= dram_lo && addr + len <= dram_hi)
        .copied()
        .collect();
    run.sort_by_key(|(addr, _, _)| *addr);
    assert_eq!(run[0].0, dram_lo, "覆盖 DRAM 的第一段必须从 vaddr 开始");
    let mut expect = dram_lo;
    for (addr, len, _) in &run {
        assert_eq!(*addr, expect, "DRAM 的各段必须首尾相接（中间不许有洞）");
        expect = addr + len;
    }
    assert_eq!(
        expect, dram_hi,
        "DRAM 段必须一直覆盖到 vaddr + size（0x{dram_hi:08X}）"
    );
    // 并且这些字节**逐一等于** ELF 里 `.dram0.data` 的原字节（"初值真的进了镜像"）
    let want = elf
        .get(dram.offset as usize..(dram.offset + dram.size) as usize)
        .expect("`.dram0.data` 的数据必须在 ELF 里");
    let mut got: Vec<u8> = Vec::new();
    for (_, len, off) in &run {
        got.extend_from_slice(&app[*off..*off + *len as usize]);
    }
    assert_eq!(
        &got[..dram.size as usize],
        want,
        "镜像里 0x{dram_lo:08X} 处的字节必须与 ELF 的 `.dram0.data` 逐字节相同"
    );

    // ④ 与官方 `gen_esp32part.py`（入库副本，Apache-2.0）**逐字节对拍**
    let script = root().join("packages/chip/espressif/esp32c3/vendor/gen_esp32part.py");
    let csv = root().join("target/zl-e2e/boot-chain-pt.csv");
    std::fs::write(
        &csv,
        "# 与 zl 生成的表一致：IDF 默认单 app 表的三条（nvs / phy_init / factory）\n\
         nvs,      data, nvs, 0x9000,  0x6000\n\
         phy_init, data, phy, 0xf000,  0x1000\n\
         factory,  app,  factory, 0x10000,  0x3F0000\n",
    )
    .unwrap();
    let out_bin = root().join("target/zl-e2e/boot-chain-pt-idf.bin");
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
                "分区表必须与 espressif 的 gen_esp32part.py 逐字节相同（官方实现是唯一裁判）"
            );
            eprintln!(
                "✓ 分区表与 gen_esp32part.py 逐字节相同（{} 字节）",
                pt.len()
            );
        }
        Ok(o) => eprintln!(
            "跳过 gen_esp32part 对拍：脚本退出码 {:?}\n{}",
            o.status.code(),
            String::from_utf8_lossy(&o.stderr)
        ),
        Err(e) => eprintln!("跳过 gen_esp32part 对拍：跑不起 python3（{e}）"),
    }
}

/// **拿不到二级引导 ⇒ `E8004`**，而且要把"去哪拿、期望的 SHA-256、放哪、许可证"写清楚
/// —— 不许静默退回一个"能烧但跑不起来"的裸应用镜像。
#[test]
fn custom_partition_csv_applies_to_the_c3_boot_chain() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // `--partitions <csv>` 也接到 C3 的 `--boot-chain`：合并镜像 0x8000 处必须是自定义表，
    // 且与官方 `gen_esp32part.py` 用同一份 CSV 的输出**逐字节相同**。
    let bl = bootloader_image(5, 0x4038_0000, 0x4038_0000);
    let bl_path = root().join("target/zl-e2e/bl-fixture-custom.bin");
    std::fs::create_dir_all(bl_path.parent().unwrap()).unwrap();
    std::fs::write(&bl_path, &bl).unwrap();
    // 注意 factory 用 **0x20000**（芯片包默认是 0x10000）：这样才覆盖"合并镜像里的应用偏移
    // 必须跟着自定义表走"——以前这里取的是芯片包默认表，会写出"分区表@0x20000、应用却在
    // 0x10000"的自相矛盾产物（真 bug，本轮修）。
    let csv = root().join("target/zl-e2e/c3-custom-partitions.csv");
    std::fs::write(
        &csv,
        "nvs,      data, nvs,     0x9000,  16K\n\
         otadata,  data, ota,     0xd000,  8K\n\
         phy_init, data, phy,     0xf000,  0x1000\n\
         factory,  app,  factory, 0x20000, 1M\n",
    )
    .unwrap();
    let csv_s = csv.display().to_string();
    let Some(b) = build_with_chain("chain-ok", Some(&bl_path), &["--partitions", &csv_s]) else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let merged = std::fs::read(b.dir.join("flash.espimage.bin")).expect("合并镜像");
    let pt = std::fs::read(b.dir.join("partition-table.bin")).expect("分区表");
    assert_eq!(pt.len(), 0xC00);
    let back = zl_esp_image::boot_chain::parse_partition_table(&pt).expect("读回");
    let labels: Vec<&str> = back.parts.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(
        labels,
        vec!["nvs", "otadata", "phy_init", "factory"],
        "自定义表必须被用上（而不是芯片包默认三条）"
    );
    assert_eq!(
        &merged[0x8000..0x8000 + pt.len()],
        &pt[..],
        "合并镜像 0x8000 处是自定义表"
    );
    // 应用必须落在**自定义表说的** 0x20000（不是芯片包默认的 0x10000）
    let app = std::fs::read(b.dir.join("app.espimage.bin")).expect("应用镜像");
    assert_eq!(
        &merged[0x20000..0x20000 + app.len()],
        &app[..],
        "应用必须在自定义 app 偏移 0x20000"
    );
    assert!(
        merged[0x10000..0x20000].iter().all(|b| *b == 0xFF),
        "默认 app 偏移到自定义 app 偏移之间的空隙按 esptool 口径补 0xFF"
    );
    // 与官方脚本对拍
    let script = root().join("packages/chip/espressif/esp32c3/vendor/gen_esp32part.py");
    let out_bin = root().join("target/zl-e2e/c3-custom-partitions-idf.bin");
    let st = Command::new("python3")
        .arg(&script)
        .arg(&csv)
        .arg(&out_bin)
        .output();
    match st {
        Ok(o) if o.status.success() => {
            let idf = std::fs::read(&out_bin).expect("gen_esp32part 输出");
            assert_eq!(idf, pt, "C3 自定义分区表必须与 gen_esp32part.py 逐字节相同");
            eprintln!("✓ C3 引导链的自定义分区表与 gen_esp32part.py 逐字节相同");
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
fn an_app_image_that_does_not_fit_the_c3_app_partition_is_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // C3 引导链同一条判据：app 分区 4 KB、应用镜像几十 KB ⇒ E8004 点名（不留"烧上去跑一半"）。
    let bl = bootloader_image(5, 0x4038_0000, 0x4038_0000);
    let bl_path = root().join("target/zl-e2e/bl-fixture-tiny.bin");
    std::fs::create_dir_all(bl_path.parent().unwrap()).unwrap();
    std::fs::write(&bl_path, &bl).unwrap();
    let csv = root().join("target/zl-e2e/c3-partition-too-small.csv");
    std::fs::write(
        &csv,
        "nvs, data, nvs, 0x9000, 8K\nfactory, app, factory, 0x10000, 4K\n",
    )
    .unwrap();
    let csv_s = csv.display().to_string();
    let clang = match riscv_clang() {
        Some(c) => c,
        None => {
            eprintln!("跳过：本机没有带 riscv32 后端的 clang");
            return;
        }
    };
    let app = fixture_app("chain-ok");
    let out = Command::new(zl())
        .args([
            "build",
            "--release",
            "--target",
            "zhul/rv32imc",
            "--cc",
            &clang,
            "--boot-chain",
            "--bootloader",
            &bl_path.display().to_string(),
            "--partitions",
            &csv_s,
            &app.join("src/chain-ok.zl").display().to_string(),
        ])
        .current_dir(root())
        .output()
        .expect("运行 zl build");
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.status.success(), "装不进 app 分区应当失败：\n{log}");
    assert!(
        log.contains("E8004") && log.contains("装不进"),
        "诊断要点名装不进：\n{log}"
    );
}

#[test]
fn a_missing_bootloader_is_named_e8004_with_the_way_out() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(b) = build_with_chain("chain-missing", None, &[]) else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let all = format!("{}{}", b.stdout, b.stderr);
    assert!(all.contains("error[E8004]"), "应点名 E8004：\n{all}");
    for want in [
        "flash.espimage.bin",
        "raw.githubusercontent.com/espressif/esp32-arduino-libs",
        "9496d1c982802f637d42deec411d0126deaac62753a3674d092ae1d34bdb301f",
        ".zl/boot/",
        "bootloader.bin",
        "没有 LICENSE 文件",
    ] {
        assert!(all.contains(want), "报错里少了 `{want}`：\n{all}");
    }
    // **不许**留下一个"看起来能烧"的合并产物（要断的就是"不存在"，没有字节可核对；
    // 同一用例上面已逐条核对了报错文本里的 URL / SHA-256 / 放置路径 / 许可证）
    assert!(
        !b.dir.join("flash.espimage.bin").exists(), // 弱断言-可接受：存在≠正确，这里要的是"不存在"
        "编不出引导链时不许产出 flash.espimage.bin"
    );
}

/// **缓存目录里那一份 SHA-256 不符 ⇒ `E8004`**（pin 过的产物要对得上才用）。
#[test]
fn a_pinned_bootloader_with_a_wrong_hash_is_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let app = fixture_app("chain-hash");
    let name = pinned_bootloader_file();
    let boot_dir = app.join(".zl/boot");
    std::fs::create_dir_all(&boot_dir).unwrap();
    std::fs::write(
        boot_dir.join(&name),
        bootloader_image(5, 0x4038_0000, 0x4038_0000),
    )
    .unwrap();
    let out = Command::new(zl())
        .args([
            "build",
            "--release",
            "--target",
            "zhul/rv32imc",
            "--cc",
            &riscv_clang().unwrap_or_else(|| "clang".to_string()),
            "--boot-chain",
            app.join("src/chain-hash.zl").to_str().unwrap(),
        ])
        .current_dir(root())
        .output()
        .expect("运行 zl build");
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if riscv_clang().is_none() {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    }
    assert!(all.contains("error[E8004]"), "应点名 E8004：\n{all}");
    assert!(
        all.contains("SHA-256")
            && all.contains("9496d1c982802f637d42deec411d0126deaac62753a3674d092ae1d34bdb301f"),
        "应指出 pin 的 SHA-256：\n{all}"
    );
}

/// **引导不合规的四条各点名一次**：chip_id 不对 / 段不在 SRAM / 入口不在 IRAM / 比分区表还长。
#[test]
fn an_unfit_bootloader_is_named_for_every_reason() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if riscv_clang().is_none() {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    }
    let cases: [(&str, Vec<u8>, &str); 4] = [
        (
            "chip_id",
            bootloader_image(9, 0x4038_0000, 0x4038_0000),
            "chip_id",
        ),
        (
            "seg-flash",
            bootloader_image(5, 0x4200_0000, 0x4038_0000),
            "SRAM",
        ),
        (
            "entry-dram",
            bootloader_image(5, 0x4038_0000, 0x3FC8_0000),
            "IRAM",
        ),
        (
            "too-long",
            {
                let mut v = bootloader_image(5, 0x4038_0000, 0x4038_0000);
                v.resize(0x9000, 0xFF); // 真的超过分区表偏移 0x8000
                v
            },
            "0x8000",
        ),
    ];
    for (tag, bytes, want) in cases {
        let path = root().join(format!("target/zl-e2e/bl-bad-{tag}.bin"));
        std::fs::write(&path, &bytes).unwrap();
        let Some(b) = build_with_chain(&format!("chain-bad-{tag}"), Some(&path), &[]) else {
            eprintln!("跳过：本机没有带 riscv32 后端的 clang");
            return;
        };
        let all = format!("{}{}", b.stdout, b.stderr);
        assert!(
            all.contains("error[E8004]"),
            "`{tag}` 应点名 E8004：\n{all}"
        );
        assert!(all.contains(want), "`{tag}` 的报错里少了 `{want}`：\n{all}");
    }
}
