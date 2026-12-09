//! **UF2 后端**（`backend = "uf2"`，RP2040 / RP2350 拖盘）的命令面与**文件格式**断言。
//!
//! 与 `crates/zl-probe/src/uf2.rs` 的分工：那边断言编码器；**这里断言"命令面产出的那份文件
//! 在字节上真的合规"**，所以本文件自带一个**独立实现**的 UF2 读回器（[`Uf2`] / [`Blk`]）：
//! 它**不调用** `zl_probe::uf2::parse`，而是把固定偏移（0 / 4 / 8 / 12 / 16 / 20 / 24 / 28 /
//! 32 / 508）一个一个读出来。两条独立路径都对上，才算"编码器没把字段写错位"。
//!
//! 覆盖（对应 R5 的四项要求）：
//!
//! 1. **多块 + 非 256 对齐尾块**的 `.bin` → `zl flash` 产 `.uf2`；
//! 2. **独立解析器**读回来：文件大小 = `numBlocks × 512`、三个魔数、`familyID` 与显式传入的
//!    一致、`blockNo` 连续且 `numBlocks` 一致、`payloadSize` 合法、按 `targetAddr` 把 payload
//!    拼回去与输入 `.bin` **逐字节相同**；
//! 3. **边界**：空 bin（点名，不产出骗人的块）/ 恰好 476 B / 477 B（跨块）；
//! 4. **familyID 必须显式给**：不给 `--chip <RP 型号>` 就点名 `E9320`（**不是 panic**；
//!    `uf2::family_of("")` 返回 `None` 这条本身也是一条断言）。
//!
//! 家族号数值的出处：`raspberrypi/pico-sdk@master` 的
//! `src/common/boot_uf2_headers/include/boot/uf2.h`（实测 HTTP 200、2673 B、
//! SHA-256 `51843536e7ae3f0577b7c78150d30c33a478b52082a8858b119d54acfe4ccd` 前缀
//! `51843536e7ae3f0…`）里的 `#define RP2040_FAMILY_ID 0xe48bff56u`。本文件把它写成字面值
//! （**故意不引用实现里的常量**）：实现若把数值改错，这里会红。
//!
//! **"拖进 BOOTSEL 盘真的能烧"未验证：没有 Pico / Pico 2 硬件** —— 这里只断言文件本身。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_json::Json;

/// RP2040 的家族号（出处见文件头；**字面值**，不引用实现常量）。
const RP2040_FAMILY_ID: u32 = 0xe48b_ff56;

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

/// 每个用例一个干净目录（**绝不共用**：UF2 输出与 `.bin` 同目录，共用会互相盖）。
fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/uf2-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 跑一次 `zl`，返回（退出码, JSON, stdout+stderr）。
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

/// 造一个最小工程（**不依赖任何芯片包** ⇒ 地址来源只能是 pico-sdk 的 XIP 基址）并写一个 bin。
///
/// 返回（工程目录, ZL_HOME, bin 路径）。
fn project(tag: &str, bin: &[u8]) -> (PathBuf, PathBuf, PathBuf) {
    let root = fresh(tag);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"acme/uf2\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"UF2 后端断言\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(root.join("src/main.zl"), "state S = { n: u16 = 0 }\n").unwrap();
    let path = root.join("app.bin");
    std::fs::write(&path, bin).unwrap();
    let home = root.join("home");
    (root, home, path)
}

/// 点名一个确定存在的探针包目录（`packages/probe/zhul/uf2`）—— 不依赖 `ZL_HOME` 物化。
fn uf2_pkg() -> PathBuf {
    workspace_root().join("packages/probe/zhul/uf2")
}

// ───────────────── 独立实现的 UF2 读回器（只按固定偏移读） ─────────────────

/// 独立解析出来的一块。
#[derive(Debug, Clone, PartialEq, Eq)]
struct Blk {
    addr: u32,
    payload_size: u32,
    block_no: u32,
    num_blocks: u32,
    flags: u32,
    family_or_size: u32,
    data: Vec<u8>,
}

/// 独立解析出来的整份文件。
#[derive(Debug, Clone)]
struct Uf2 {
    blocks: Vec<Blk>,
    /// 偏移 32 起、到偏移 508 前的全部 476 字节（含补齐的零），用来验"补齐"。
    raw_data: Vec<Vec<u8>>,
    image_addr: u32,
    image: Vec<u8>,
}

impl Uf2 {
    fn num_blocks(&self) -> u32 {
        self.blocks.first().map(|b| b.num_blocks).unwrap_or(0)
    }
    fn family(&self) -> u32 {
        self.blocks.first().map(|b| b.family_or_size).unwrap_or(0)
    }
}

fn rd32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

/// 按规范读一份 `.uf2`（**不复用被测实现**）。
///
/// 逐项断言：512 整除、三个魔数、`flags` 置了 0x2000、`payloadSize ≤ 476`、
/// `blockNo` 顺序连续、各块 `numBlocks`/`familyID` 一致，最后按 `targetAddr` 拼回镜像。
fn parse_uf2(bytes: &[u8]) -> Uf2 {
    assert_eq!(
        bytes.len() % 512,
        0,
        "UF2 文件大小必须是 512 的整数倍，实得 {} B",
        bytes.len()
    );
    let n = bytes.len() / 512;
    assert!(n > 0, "空文件不是 UF2");
    let mut blocks: Vec<Blk> = Vec::with_capacity(n);
    let mut raw_data: Vec<Vec<u8>> = Vec::with_capacity(n);
    for i in 0..n {
        let b = &bytes[i * 512..(i + 1) * 512];
        assert_eq!(rd32(b, 0), 0x0A32_4655, "第 {i} 块的 magicStart0");
        assert_eq!(rd32(b, 4), 0x9E5D_5157, "第 {i} 块的 magicStart1");
        assert_eq!(rd32(b, 508), 0x0AB1_6F30, "第 {i} 块的 magicEnd");
        let flags = rd32(b, 8);
        assert_ne!(
            flags & 0x2000,
            0,
            "第 {i} 块的 flags 没置 familyID present（0x2000）：0x{flags:08X}"
        );
        let payload_size = rd32(b, 16);
        assert!(
            payload_size <= 476,
            "第 {i} 块的 payloadSize = {payload_size} 超过 476"
        );
        assert_eq!(rd32(b, 20), i as u32, "第 {i} 块的 blockNo 必须从 0 连续");
        assert_eq!(
            rd32(b, 24),
            n as u32,
            "第 {i} 块的 numBlocks 必须是整个文件的块数 {n}"
        );
        let data = b[32..32 + payload_size as usize].to_vec();
        raw_data.push(b[32..508].to_vec());
        blocks.push(Blk {
            addr: rd32(b, 12),
            payload_size,
            block_no: rd32(b, 20),
            num_blocks: rd32(b, 24),
            flags,
            family_or_size: rd32(b, 28),
            data,
        });
    }
    let fam = blocks[0].family_or_size;
    for (i, b) in blocks.iter().enumerate() {
        assert_eq!(
            b.family_or_size, fam,
            "第 {i} 块的 familyID 与第一块不一致（偏移 28）"
        );
        assert_eq!(b.flags, blocks[0].flags, "第 {i} 块的 flags 不一致");
    }
    let image_addr = blocks.iter().map(|b| b.addr).min().unwrap();
    let end = blocks
        .iter()
        .map(|b| b.addr + b.payload_size)
        .max()
        .unwrap();
    let mut image = vec![0u8; (end - image_addr) as usize];
    let mut ordered: Vec<&Blk> = blocks.iter().collect();
    ordered.sort_by_key(|b| b.addr);
    let mut prev_end = image_addr;
    for b in ordered {
        assert!(
            b.addr >= prev_end,
            "块地址 0x{:08X} 在上一块结束 0x{prev_end:08X} 之前",
            b.addr
        );
        let off = (b.addr - image_addr) as usize;
        image[off..off + b.data.len()].copy_from_slice(&b.data);
        prev_end = b.addr + b.payload_size;
    }
    Uf2 {
        blocks,
        raw_data,
        image_addr,
        image,
    }
}

/// 按 `targetAddr` 把各区间的 payload 拼回来（与输入的 `.bin` 对账用）。
fn reassemble(u: &Uf2, base: u32, len: usize) -> Vec<u8> {
    u.image[(base - u.image_addr) as usize..(base - u.image_addr) as usize + len].to_vec()
}

// ───────────────────────────── 用例 ─────────────────────────────

/// ① 多块 + 非 256 对齐尾块：`1000 = 256×3 + 232` ⇒ 4 块；逐字节拼回与输入相同。
#[test]
fn flash_bin_to_uf2_is_byte_exact_with_an_independent_parser() {
    let data: Vec<u8> = (0..1000u32).map(|i| ((i * 7 + 13) % 251) as u8).collect();
    let (root, home, bin) = project("multi-block", &data);
    let pkg = uf2_pkg();
    let out = bin.with_extension("uf2");

    let (code, json, text) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg.to_str().unwrap(),
            "--chip",
            "rp2040",
        ],
    );
    assert_eq!(code, 0, "产出 UF2 应当成功：{text}");
    assert_eq!(
        json.get("error"),
        Some(&Json::Null),
        "成功时 error 必须是 null：{text}"
    );

    // ② 报告里的数（命令面）
    assert_eq!(json.str_at("capability"), Some("flash"), "{text}");
    assert_eq!(json.bool_at("ok"), Some(true), "成功时 ok = true：{text}");
    let probe = json.get("probe").expect("probe");
    assert_eq!(probe.str_at("backend"), Some("uf2"), "{text}");
    assert_eq!(
        probe.bool_at("present"),
        Some(true),
        "产文件的后端恒 present"
    );
    assert_eq!(
        probe.get("serial"),
        Some(&Json::Null),
        "serial 拿不到就是 null"
    );
    let result = json.get("result").expect("result");
    assert_eq!(
        result.str_at("familyID"),
        Some("0xE48BFF56"),
        "报告要给出家族号：{text}"
    );
    assert!(
        result
            .str_at("familySource")
            .is_some_and(|s| s.contains("pico-sdk")),
        "家族号必须给出处：{text}"
    );
    assert_eq!(result.int_at("numBlocks"), Some(4), "1000 B / 256 = 4 块");
    assert_eq!(result.int_at("blockSize"), Some(512));
    assert_eq!(result.int_at("payloadSize"), Some(256));

    // ② 文件与独立解析
    assert!(
        out.is_file(),
        "产出的 UF2 应落在与 .bin 同目录：{}",
        out.display()
    );
    assert_eq!(out.parent(), bin.parent(), "输出目录 = 产物目录");
    assert_eq!(
        out.file_stem(),
        bin.file_stem(),
        "输出基名 = 产物基名（app.bin ⇒ app.uf2）"
    );
    let bytes = std::fs::read(&out).unwrap();
    let u = parse_uf2(&bytes);
    assert_eq!(
        bytes.len(),
        u.num_blocks() as usize * 512,
        "文件大小 = numBlocks × 512"
    );
    assert_eq!(u.num_blocks(), 4);
    assert_eq!(u.blocks.len(), 4, "文件里的块数");
    assert_eq!(u.family(), RP2040_FAMILY_ID, "familyID 与显式传入的一致");
    assert_eq!(
        u.image_addr, 0x1000_0000,
        "没给 --addr ⇒ XIP 基址（pico-sdk）"
    );
    assert_eq!(
        result.str_at("addrSource"),
        Some("pico-sdk addressmap.h 的 XIP_BASE（rp2040）")
    );
    // 每块的 payloadSize：前三块满 256，末块 232（**非 256 对齐**）
    assert_eq!(
        u.blocks.iter().map(|b| b.payload_size).collect::<Vec<_>>(),
        vec![256, 256, 256, 232],
        "末块必须如实写实际字节数"
    );
    for (i, b) in u.blocks.iter().enumerate() {
        assert_eq!(b.block_no, i as u32);
        assert_eq!(
            b.addr,
            0x1000_0000 + (i as u32) * 256,
            "第 {i} 块的 targetAddr"
        );
        assert_eq!(b.data.len(), b.payload_size as usize);
    }
    // 尾块 data 剩余部分按规范补零（偏移 32+232 .. 508）
    assert!(
        u.raw_data[3][232..].iter().all(|x| *x == 0),
        "末块 data 剩余必须补零"
    );
    assert_eq!(u.raw_data[0][..256], data[..256], "第一块的 data 逐字节");
    // **拼回去与输入逐字节相同**
    assert_eq!(
        reassemble(&u, 0x1000_0000, data.len()),
        data,
        "按 targetAddr 拼回的镜像必须与输入 .bin 逐字节相同"
    );
}

/// ③ 边界：空 bin **点名**（不产出"0 块"或骗人的一块）。
#[test]
fn empty_bin_is_pointed_out() {
    let (root, home, bin) = project("empty", &[]);
    let pkg = uf2_pkg();
    let (code, json, text) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg.to_str().unwrap(),
            "--chip",
            "rp2040",
        ],
    );
    assert_eq!(code, 1, "空产物是产物类错误：{text}");
    let err = json.get("error").expect("error");
    assert_eq!(err.str_at("code"), Some("E9303"), "{text}");
    assert!(
        err.get("detail").and_then(|d| d.str_at("kind")) == Some("artifact-missing"),
        "{text}"
    );
    // 用"读不回来"而不是"不在"：既钉住没落盘，也顺带证明这个路径不是可读产物
    assert!(
        std::fs::read(bin.with_extension("uf2")).is_err(),
        "报错时不许留下半个 .uf2"
    );
}

/// ③ 边界：payload 上限的两侧 —— **恰好 476 B**（合法上界，`payloadSize` 不许超过 476）
/// 与 **477 B**（跨成 2 块：256 + 221）。
///
/// 这里**不断言"476 B 必须装成 1 块"**：规范允许每块 payload ≤ 476，而本实现取
/// `PAYLOAD_SIZE = 256`（模块头写了依据：官方 `uf2conv.py` 也按 256 切），
/// 476 = 256 + 220 两块同样合法。边界要钉的是：**`payloadSize` 绝不超过 476**、
/// **末块如实写实际字节数**、**拼回来逐字节相同**。
#[test]
fn payload_limit_476_and_477_stay_within_the_spec_and_round_trip() {
    let pkg = uf2_pkg();

    // 恰好 476 B：合法上界（上限两侧，说明"最大 476"不是摆设）
    let exact: Vec<u8> = (0..476u32).map(|i| (i % 256) as u8).collect();
    let (root, home, bin) = project("exact-476", &exact);
    let (code, _json, text) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg.to_str().unwrap(),
            "--chip",
            "rp2040",
        ],
    );
    assert_eq!(code, 0, "476 B 应当成功：{text}");
    let u = parse_uf2(&std::fs::read(bin.with_extension("uf2")).unwrap());
    assert_eq!(
        u.blocks.iter().map(|b| b.payload_size).sum::<u32>(),
        476,
        "各块 payloadSize 之和 = 输入字节数"
    );
    assert_eq!(
        u.blocks.iter().map(|b| b.payload_size).collect::<Vec<_>>(),
        vec![256, 220],
        "476 B = 256 + 220（每块都不超过 476）"
    );
    assert!(
        u.blocks.iter().all(|b| b.payload_size <= 476),
        "payloadSize 绝不许超过 476"
    );
    assert_eq!(reassemble(&u, u.image_addr, 476), exact, "476 B 逐字节拼回");

    // 477 B：第 1 块 256、第 2 块 221（跨块，末块不补成 256）
    let over: Vec<u8> = (0..477u32).map(|i| (i % 256) as u8).collect();
    let (root, home, bin) = project("over-477", &over);
    let (code, json, text) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg.to_str().unwrap(),
            "--chip",
            "rp2040",
        ],
    );
    assert_eq!(code, 0, "477 B 应当成功：{text}");
    assert_eq!(
        json.get("result").unwrap().int_at("numBlocks"),
        Some(2),
        "477 B 跨成 2 块：{text}"
    );
    let bytes = std::fs::read(bin.with_extension("uf2")).unwrap();
    assert_eq!(bytes.len(), 2 * 512, "2 块 = 1024 B");
    let u = parse_uf2(&bytes);
    assert_eq!(
        u.blocks.iter().map(|b| b.payload_size).collect::<Vec<_>>(),
        vec![256, 221]
    );
    assert_eq!(u.blocks[1].addr, 0x1000_0000 + 256, "第二块紧接第一块");
    assert_eq!(u.raw_data[1][221..].iter().filter(|x| **x != 0).count(), 0);
    assert_eq!(reassemble(&u, 0x1000_0000, 477), over, "477 B 逐字节拼回");
}

/// ③ 边界（分界线的另一侧）：`payloadSize = 477` 这种**超规范**的文件必须被独立读回器
/// 判死 —— 证明上面那条"≤ 476"的断言不是空话（把第一块的 476+ 改成 477 就会被抓住）。
#[test]
fn an_oversized_payload_size_is_caught() {
    let (root, home, bin) = project("oversized", &[0x11u8; 512]);
    let pkg = uf2_pkg();
    let (code, _, text) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg.to_str().unwrap(),
            "--chip",
            "rp2040",
        ],
    );
    assert_eq!(code, 0, "{text}");
    let mut bytes = std::fs::read(bin.with_extension("uf2")).unwrap();
    parse_uf2(&bytes); // 原样能过
    bytes[16..20].copy_from_slice(&477u32.to_le_bytes());
    let bad = std::panic::catch_unwind(|| parse_uf2(&bytes));
    assert!(bad.is_err(), "payloadSize = 477 必须被判死（规范上限 476）");
}

/// ④ **familyID 必须显式给**：没有 `--chip <RP 型号>` ⇒ 点名 `E9320`（**不是 panic**）。
///
/// 依赖方没有任何芯片包、`--chip` 也没给 ⇒ 家族号**拿不到**。这里钉住三件事：
/// ① 报的是 `E9320` + `detail.kind = backend-unsupported` + `detail.missing = familyID`；
/// ② 退出码 5；③ 提示里点名"缺 familyID"、给出拿到它的办法（`--chip`）、列出现在认识的家族号
/// （**不猜**、不默认 rp2040）。
#[test]
fn missing_family_id_is_a_named_error_not_a_panic() {
    // 先钉住"空串不是家族号"这条底层判据（`family_of` 对空串返回 None，不 panic）
    assert!(
        zl_probe::uf2::family_of("").is_none(),
        "空型号不许解析出家族号"
    );
    assert!(
        zl_probe::uf2::family_of("stm32f103c8t6").is_none(),
        "非 RP 型号不许解析出家族号"
    );

    let (root, home, bin) = project("no-family", &[0xAAu8; 600]);
    let pkg = uf2_pkg();
    let out = bin.with_extension("uf2");
    let (code, json, text) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg.to_str().unwrap(),
        ],
    );
    assert_eq!(code, 5, "缺 familyID 是「后端不支持这个动作」：{text}");
    let err = json.get("error").expect("error");
    assert_eq!(err.str_at("code"), Some("E9320"), "{text}");
    let detail = err.get("detail").expect("detail");
    assert_eq!(detail.str_at("kind"), Some("backend-unsupported"), "{text}");
    assert_eq!(detail.str_at("missing"), Some("familyID"), "{text}");
    assert!(
        err.str_at("message").is_some_and(|m| m.contains("不支持")),
        "消息来自码表模板：{text}"
    );
    let notes = text.clone();
    assert!(
        notes.contains("familyID") && notes.contains("--chip"),
        "要点名「缺 familyID」并给出拿到它的办法（--chip）：{text}"
    );
    assert!(notes.contains("不猜"), "要明说不猜默认值这条纪律：{text}");
    assert!(
        notes.contains("0xE48BFF56") || notes.contains("0xe48bff56"),
        "要点明现在认识的家族号（含 RP2040 的 0xE48BFF56）：{text}"
    );
    assert_eq!(
        json.get("probe").unwrap().str_at("backend"),
        Some("uf2"),
        "{text}"
    );
    assert!(
        std::fs::read(&out).is_err(),
        "点名错误时不许产出 .uf2：{}",
        out.display()
    );
}

/// `--dry-run`：**不写文件**，但把要产的块数与家族号说清（与另两个后端同一条规矩）。
#[test]
fn dry_run_reports_the_plan_without_writing_the_file() {
    let (root, home, bin) = project("dry-run", &[0x5Au8; 300]);
    let pkg = uf2_pkg();
    let out = bin.with_extension("uf2");
    let (code, json, text) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg.to_str().unwrap(),
            "--chip",
            "rp2040",
            "--dry-run",
        ],
    );
    assert_eq!(code, 0, "dry-run 应当成功：{text}");
    let result = json.get("result").expect("result");
    assert_eq!(result.bool_at("dryRun"), Some(true));
    assert_eq!(result.int_at("numBlocks"), Some(2), "300 B = 2 块：{text}");
    assert_eq!(result.str_at("familyID"), Some("0xE48BFF56"));
    assert!(
        result.str_at("plan").is_some_and(|p| p.contains("2 块")),
        "计划里要写清块数：{text}"
    );
    assert!(
        std::fs::read(&out).is_err(),
        "dry-run 绝不写文件：{}",
        out.display()
    );
}

/// ④ 家族号的**另一种显式给法**：`--family 0xe48bff56`（数值，`SOURCE` 第 34 轮定的口径：
/// "命令行可给 …… 不给则点名报错"）。这里钉住数值路径也走得通、且写进偏移 28 的就是它。
#[test]
fn explicit_numeric_family_option_writes_that_id() {
    let data: Vec<u8> = (0..600u32).map(|i| (i % 97) as u8).collect();
    let (root, home, bin) = project("family-number", &data);
    let pkg = uf2_pkg();
    let (code, json, text) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg.to_str().unwrap(),
            "--family",
            "0xe48bff56",
        ],
    );
    assert_eq!(code, 0, "显式数值家族号应当成功：{text}");
    let result = json.get("result").expect("result");
    assert_eq!("0xE48BFF56", result.str_at("familyID").unwrap_or("-"));
    assert_eq!("rp2040", result.str_at("family").unwrap_or("-"));
    let u = parse_uf2(&std::fs::read(bin.with_extension("uf2")).unwrap());
    assert_eq!(u.family(), RP2040_FAMILY_ID, "偏移 28 = 传进来的数值");
    assert_eq!(reassemble(&u, u.image_addr, data.len()), data);

    // 数值不在族表里 ⇒ 点名（**不猜**、不当成"能用"）
    let (code, json, text) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg.to_str().unwrap(),
            "--family",
            "0x12345678",
        ],
    );
    assert_eq!(code, 5, "不认识的家族号必须点名：{text}");
    assert_eq!(
        json.get("error").unwrap().str_at("code"),
        Some("E9320"),
        "{text}"
    );
}

/// ④ **官方工具交叉验证**（`microsoft/uf2` 的 `utils/uf2conv.py`）：让它读我们产出的 `.uf2`，
/// 再把它的 `-f <familyID>` 输出转回的 `.bin` 与输入逐字节比。
///
/// **不是**"自己验自己"：这个脚本与本仓库没有任何共享代码（本仓库只是把它的原文落盘，见
/// `packages/probe/zhul/uf2/SOURCE`：12665 B、SHA-256 前缀 `ad36ba2d61fb2ea3…`）。
/// 它必须显式传 `-f 0xe48bff56`（脚本**不内置**家族号表 ⇒ 与"家族号显式给"这条规则同源）。
///
/// 取不到脚本时**如实打印"未验证"并跳过**（不改结论、不假装跑过）：
/// 脚本路径可以是 `ZL_UF2CONV=<路径>`，或随包落盘的
/// `packages/probe/zhul/uf2/vendor/uf2conv.py`（也在包根找一次）。
/// 随包那份若带着 `SOURCE` 记的 SHA-256 前后缀，这里**顺手核对**：对不上就红（落盘的可能被改过）。
#[test]
fn official_uf2conv_agrees_byte_for_byte_if_available() {
    let pkg_dir = uf2_pkg();
    let script = match std::env::var_os("ZL_UF2CONV")
        .map(PathBuf::from)
        .or_else(|| {
            [
                pkg_dir.join("vendor/uf2conv.py"),
                pkg_dir.join("uf2conv.py"),
            ]
            .into_iter()
            .find(|p| p.is_file())
        }) {
        Some(p) => p,
        None => {
            eprintln!(
                "未验证：官方 uf2conv.py 不在本机（设 ZL_UF2CONV=<路径>，或把它放到 \
                 packages/probe/zhul/uf2/vendor/uf2conv.py 即可启用这条交叉验证）"
            );
            return;
        }
    };

    // 落盘原文的自洽性：`SOURCE` 记的 SHA-256（`ad36ba2d61fb2ea3…` / `…ea3c20f26`）与大小。
    let raw = std::fs::read(&script).expect("读随包的 uf2conv.py");
    if script.starts_with(&pkg_dir) {
        assert_eq!(
            raw.len(),
            12665,
            "随包 uf2conv.py 的大小应与 SOURCE 记的一致（12665 B）：{}",
            script.display()
        );
        let hex = sha256_hex(&raw);
        assert!(
            hex.starts_with("ad36ba2d61fb2ea3") && hex.ends_with("ea3c20f26"),
            "随包 uf2conv.py 的 SHA-256 与 SOURCE 记的不一致：{hex}\n{}",
            script.display()
        );
    }

    let data: Vec<u8> = (0..1000u32).map(|i| ((i * 7 + 13) % 251) as u8).collect();
    let (root, home, bin) = project("uf2conv", &data);
    let pkg = uf2_pkg();
    let uf2 = bin.with_extension("uf2");
    let (code, _json, text) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg.to_str().unwrap(),
            "--chip",
            "rp2040",
        ],
    );
    assert_eq!(code, 0, "{text}");

    let conv = root.join("conv");
    std::fs::create_dir_all(&conv).unwrap();
    let out = Command::new("python3")
        .arg(&script)
        .args(["-f", "0xe48bff56"])
        .arg(&uf2)
        .current_dir(&conv)
        .output()
        .expect("运行官方 uf2conv.py");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let combined = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(
        out.status.success(),
        "官方 uf2conv.py 退出码非 0：\n{combined}"
    );
    // 官方输出的**关键行**（原始输出原样存在于 combined 里）
    assert!(
        combined.contains("Family ID is RP2040"),
        "官方工具应认出 RP2040：\n{combined}"
    );
    assert!(
        combined.contains("0xe48bff56"),
        "官方工具应报出家族号 0xe48bff56：\n{combined}"
    );
    assert!(
        combined.contains("Target Address is 0x10000000"),
        "官方工具应读对 targetAddr：\n{combined}"
    );
    assert!(
        combined.contains("All block flag values consistent"),
        "官方工具应确认各块 flags 一致：\n{combined}"
    );
    // **逐字节**：官方工具转回的 bin 与我们的输入相同
    let round = std::fs::read(conv.join("flash.bin")).expect("官方工具应写出 flash.bin");
    assert_eq!(round.len(), data.len(), "官方工具转回的长度应等于输入长度");
    assert_eq!(
        round, data,
        "官方工具转回的字节必须与输入 .bin 逐字节相同\n官方原始输出：\n{combined}"
    );
}

// ─────────────── 最小的 SHA-256（只为核对随包原文的 SHA-256） ───────────────

/// SHA-256（FIPS 180-4）的最小实现：测试要核对 `uf2conv.py` 的原文摘要，而本仓库不引第三方
/// 哈希库（`zl` 的 dev-dependencies 只有 `zl-json`）。实现用标准常量，并有自测用例。
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d) = (h[0], h[1], h[2], h[3]);
        let (mut e, mut f, mut g, mut hh) = (h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, hh].into_iter().enumerate() {
            h[i] = h[i].wrapping_add(v);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// 上面的 SHA-256 自测（标准向量）：空串、`"abc"` 与 1 字节 0x00。
#[test]
fn sha256_helper_matches_standard_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(&[0u8]),
        "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d"
    );
}
