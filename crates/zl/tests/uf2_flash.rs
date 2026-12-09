//! **UF2 拖入后端**（`backend = "uf2"`，R5）的命令面断言（`spec/probes.md`）。
//!
//! 三段，全部**可执行**：
//!
//! 1. 用 `zl build` 出来的**真实产物**（`examples/blink` 的真机档 `app.bin`）跑
//!    `zl probe flash … --family 0x… --probe packages/probe/zhul/uf2`，断言 `.uf2`
//!    **与输入同目录**、存在、大小是 **512 的整数倍**；
//! 2. **按 `packages/probe/zhul/uf2/SOURCE` 的规范另写一个解析器**读回（不复用
//!    `zl_probe::uf2` 的编码/解析代码，连常量都照规范的字面值写死，见本文件顶部那几个
//!    `const`）：三个魔数、`familyID` 与 `--family` 一致、`blockNo` 连续且 `numBlocks`
//!    一致、`payloadSize` 合法、**按 `targetAddr` 拼回的镜像与输入 `.bin` 逐字节相同**；
//! 3. 缺 familyID（既没 `--family`、也没 `--chip`/芯片包）⇒ **点名报错**（`E9320` +
//!    `detail.missing = familyID`，退出码 5，**不是 panic**，也不留下产物）；以及
//!    **json 与 text 同源**（同一事实两边对得上）。
//!
//! **未验证（如实标注）**：把 `.uf2` 拖进真的 BOOTSEL 大容量盘能不能烧 —— **未验证：无硬件**
//! （见 `packages/probe/zhul/uf2/README.md` 与 `spec/probes.md` §10）。
//! 本文件验的是"产出的字节合规范、且与我们自己的输入逐字节一致"，不是"板子真的写进去了"。
//!
//! `--family` 的两个取值（`0xE48BFF56` / `0xE48BFF59`）是**调用方显式输入**，不是实现里的
//! 默认值：断言的命题是"**显式给什么，偏移 28 就是什么**"（换一个值就跟着换 ⇒ 排除"写死
//! rp2040"这种假实现）；这两个数在族表里的**出处**由 `zl-probe` 的族表测试与包 `SOURCE` 负责，
//! 不在这里替它背书。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_json::Json;

mod common;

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

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/uf2-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 仓库里那个真正的 UF2 探针包（`artifact = "bin"`，只声明 `flash`）。
fn uf2_probe() -> PathBuf {
    workspace_root().join("packages/probe/zhul/uf2")
}

/// 跑一次 `zl`，返回（退出码, stdout, stdout+stderr）。
fn run_parts(dir: &Path, home: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(zl())
        .args(args)
        .env("ZL_HOME", home)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let combined = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap_or(-1), stdout, combined)
}

/// 跑一次 `--format json`：**只解析 stdout**（JSON 是 stdout 上那一个对象，提示走 stderr）。
fn run_json(dir: &Path, home: &Path, args: &[&str]) -> (i32, Json, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("json");
    let (code, stdout, combined) = run_parts(dir, home, &a);
    let v = zl_json::parse(&stdout).unwrap_or_else(|e| {
        panic!(
            "`zl {}` 的 stdout 不是合法 JSON（{e}）：\n{stdout}",
            args.join(" ")
        );
    });
    (code, v, combined)
}

/// 跑一次 `--format text`，返回（退出码, stdout+stderr）。
fn run_text(dir: &Path, home: &Path, args: &[&str]) -> (i32, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("text");
    let (code, _stdout, combined) = run_parts(dir, home, &a);
    (code, combined)
}

/// 真实产物：`zl build` 出来的 `examples/blink` 真机档 `app.bin`（**不是**手写字节数组）。
///
/// 同一个测试二进制里几个用例并行跑，构建只做**一次**（`OnceLock`）—— 否则它们会同时写
/// 同一个 `target/zl-build/…` 目录。
fn real_app_bin() -> PathBuf {
    static BIN: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    BIN.get_or_init(|| {
        // **X1**：自己的构建目录（`examples/blink` release 产物以前与
        // `artifact_contract` / `gdb_debug` / `wokwi_handoff` 共用同一个 slug）。
        let e2e = common::e2e_dir("uf2-flash-blink");
        let out = Command::new(zl())
            .args([
                "build",
                "--release",
                "--target",
                "thumbv7m-none-eabi",
                "examples/blink/main.zl",
            ])
            .current_dir(&e2e)
            .output()
            .expect("运行 zl build");
        assert!(
            out.status.success(),
            "真机档应能构建：{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let bin = e2e.join("target/zl-build/thumbv7m-release-blink-main/app.bin");
        assert!(bin.is_file(), "应有真实产物：{}", bin.display());
        bin
    })
    .clone()
}

/// 把真实产物拷进本次测试自己的目录（避免并行测试互相覆盖 `app.uf2`）。
fn local_real_bin(dir: &Path) -> PathBuf {
    let bin = dir.join("app.bin");
    std::fs::copy(real_app_bin(), &bin).expect("拷真实产物");
    bin
}

// ─────────────── 独立解析器：按 SOURCE 的规范，字面值写死 ───────────────

/// 一块 UF2 的字节数（`SOURCE`：`microsoft/uf2` 的 `README.md` §Overview / §File format）。
const BLOCK: usize = 512;
/// 首魔数 `0x0A324655`（规范 §File format 表，偏移 0）。
const MAGIC_START0: u32 = 0x0A32_4655;
/// 次魔数 `0x9E5D5157`（偏移 4）。
const MAGIC_START1: u32 = 0x9E5D_5157;
/// 尾魔数 `0x0AB16F30`（偏移 508）。
const MAGIC_END: u32 = 0x0AB1_6F30;
/// `flags` 的 familyID present 位（规范 §Flags：`0x00002000`）。
const FLAG_FAMILY_ID_PRESENT: u32 = 0x0000_2000;
/// payload 上限（偏移 32 起 476 字节；规范 §Overview "up to 476 bytes of data"）。
const PAYLOAD_MAX: u32 = 476;
/// 数据起点（偏移 32）。
const DATA_OFF: usize = 32;

fn le32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

/// 独立解析出来的事实（测试逐项断言它）。
struct Uf2 {
    /// 文件里的块数。
    blocks: usize,
    /// 每块都写的 `numBlocks`。
    num_blocks: u32,
    /// 偏移 28 的族号（所有块一致）。
    family: u32,
    /// 各块 `targetAddr`（文件顺序）。
    addrs: Vec<u32>,
    /// 各块 `payloadSize`（文件顺序）。
    payload_sizes: Vec<u32>,
    /// 拼回镜像的起始地址。
    image_addr: u32,
    /// 按 `targetAddr` 拼回的镜像（块间空隙补零）。
    image: Vec<u8>,
}

/// **按 `SOURCE` 的规范独立实现**的读回器（与 `zl_probe::uf2::parse` 是两条代码路径）。
///
/// 每条不合法都**直接指出是哪一块的哪一项**（不是"解不开"了事）。
fn parse_uf2(bytes: &[u8]) -> Uf2 {
    assert!(!bytes.is_empty(), "UF2 不该是空的");
    assert_eq!(
        bytes.len() % BLOCK,
        0,
        "UF2 由 512 字节块构成，长度 {} B 不是整数倍",
        bytes.len()
    );
    let n = bytes.len() / BLOCK;
    let mut num_blocks: Option<u32> = None;
    let mut family: Option<u32> = None;
    // (targetAddr, payloadSize, payload)
    let mut blocks: Vec<(u32, u32, Vec<u8>)> = Vec::with_capacity(n);
    for i in 0..n {
        let b = &bytes[i * BLOCK..(i + 1) * BLOCK];
        assert_eq!(
            le32(b, 0),
            MAGIC_START0,
            "第 {i} 块的 magicStart0（偏移 0）"
        );
        assert_eq!(
            le32(b, 4),
            MAGIC_START1,
            "第 {i} 块的 magicStart1（偏移 4）"
        );
        assert_eq!(
            le32(b, BLOCK - 4),
            MAGIC_END,
            "第 {i} 块的 magicEnd（偏移 508）"
        );
        let flags = le32(b, 8);
        assert_ne!(
            flags & FLAG_FAMILY_ID_PRESENT,
            0,
            "第 {i} 块应置 familyID present（否则偏移 28 不是族号）"
        );
        let addr = le32(b, 12);
        let payload = le32(b, 16);
        assert!(
            payload <= PAYLOAD_MAX,
            "第 {i} 块的 payloadSize = {payload} 超过 {PAYLOAD_MAX}（规范 §File format）"
        );
        assert_eq!(
            le32(b, 20),
            i as u32,
            "第 {i} 块的 blockNo 应从 0 起连续（规范 §File format）"
        );
        let declared = le32(b, 24);
        match num_blocks {
            None => num_blocks = Some(declared),
            Some(want) => assert_eq!(
                declared, want,
                "第 {i} 块的 numBlocks = {declared}，与第一块的 {want} 不一致（规范：整个文件的块数）"
            ),
        }
        let fam = le32(b, 28);
        match family {
            None => family = Some(fam),
            Some(want) => assert_eq!(
                fam, want,
                "第 {i} 块的 familyID = 0x{fam:08X}，与第一块的 0x{want:08X} 不一致"
            ),
        }
        blocks.push((
            addr,
            payload,
            b[DATA_OFF..DATA_OFF + payload as usize].to_vec(),
        ));
    }
    let num_blocks = num_blocks.expect("至少应有一块");
    assert_eq!(
        num_blocks as usize, n,
        "文件里有 {n} 块，而 numBlocks 写的是 {num_blocks}"
    );

    // 按 targetAddr 拼回镜像：块与块之间补零（与官方 uf2conv.py 的 convert_from_uf2 同口径）
    let image_addr = blocks.iter().map(|(a, _, _)| *a).min().unwrap();
    let end = blocks
        .iter()
        .map(|(a, p, _)| a + p)
        .max()
        .unwrap_or(image_addr);
    let mut ordered = blocks.clone();
    ordered.sort_by_key(|(a, _, _)| *a);
    let mut image = vec![0u8; (end - image_addr) as usize];
    let mut prev_end = image_addr;
    for (i, (addr, payload, data)) in ordered.iter().enumerate() {
        assert!(
            *addr >= prev_end,
            "第 {i} 块的 targetAddr 0x{addr:08X} 落在上一块结束地址 0x{prev_end:08X} 之前（拼不回镜像）"
        );
        let off = (addr - image_addr) as usize;
        image[off..off + data.len()].copy_from_slice(data);
        prev_end = addr + payload;
    }
    Uf2 {
        blocks: n,
        num_blocks,
        family: family.expect("至少应有一块声明 familyID"),
        addrs: blocks.iter().map(|(a, _, _)| *a).collect(),
        payload_sizes: blocks.iter().map(|(_, p, _)| *p).collect(),
        image_addr,
        image,
    }
}

/// JSON 里的值按 `Report::to_text()` 的同一条规矩写成 `key=value`（空/含空白加引号）。
fn kv_json(key: &str, v: &Json) -> String {
    let s = match v {
        Json::Str(s) => {
            if s.is_empty() || s.chars().any(char::is_whitespace) {
                format!("\"{s}\"")
            } else {
                s.clone()
            }
        }
        Json::Num(n) => format!("{}", *n as i64),
        Json::Bool(b) => b.to_string(),
        Json::Null => "-".to_string(),
        other => other.to_text(),
    };
    format!("{key}={s}")
}

// ─────────────────────────── 断言 ───────────────────────────

/// ①②真实 `.bin` → `.uf2`（同目录、512 整数倍），独立解析器**逐字节**对账。
#[test]
fn flash_packs_a_real_binary_and_reads_back_byte_for_byte() {
    let dir = fresh("cli-pack");
    let home = dir.join("home");
    let bin = local_real_bin(&dir);
    let input = std::fs::read(&bin).unwrap();
    assert!(!input.is_empty(), "真实产物不该是空的");
    let probe = uf2_probe();

    let (code, json, out) = run_json(
        &dir,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.to_str().unwrap(),
            "--family",
            "0xE48BFF56",
        ],
    );
    assert_eq!(code, 0, "UF2 打包应成功：{out}");
    assert_eq!(json.bool_at("ok"), Some(true), "{out}");
    let r = json.get("result").expect("result");

    // ① 产物：存在、与输入**同目录**、大小是 512 的整数倍
    let uf2_path = PathBuf::from(
        r.str_at("uf2")
            .unwrap_or_else(|| panic!("result.uf2：{out}")),
    );
    assert_eq!(
        uf2_path.parent(),
        bin.parent(),
        "`.uf2` 应与输入 `.bin` **同目录**：{out}"
    );
    assert_eq!(
        uf2_path.file_name().and_then(|s| s.to_str()),
        Some("app.uf2"),
        "命名按既有风格（与 `.bin` 同基名）：{out}"
    );
    assert!(uf2_path.is_file(), "产物应存在：{}", uf2_path.display());
    let bytes = std::fs::read(&uf2_path).unwrap();
    assert_eq!(
        bytes.len() % BLOCK,
        0,
        "`.uf2` 大小应是 {BLOCK} 的整数倍，实际 {} B",
        bytes.len()
    );
    // 输入**没被改**（这个后端只产文件）
    assert_eq!(
        std::fs::read(&bin).unwrap(),
        input,
        "打包不该动输入的 `.bin`"
    );

    // ② 独立解析器逐项读回
    let p = parse_uf2(&bytes);
    assert_eq!(
        p.family, 0xE48BFF56,
        "偏移 28 应是 `--family` 给的那个数（显式输入被如实采纳）"
    );
    assert_eq!(p.blocks, bytes.len() / BLOCK, "块数 = 文件大小 / 512");
    assert_eq!(p.num_blocks as usize, p.blocks, "numBlocks 与文件块数一致");
    assert!(
        p.payload_sizes.iter().all(|s| *s > 0 && *s <= PAYLOAD_MAX),
        "每块 payloadSize 应在 1..={PAYLOAD_MAX}：{:?}",
        p.payload_sizes
    );
    let total: u32 = p.payload_sizes.iter().sum();
    assert_eq!(
        total as usize,
        input.len(),
        "各块 payloadSize 之和应等于输入字节数"
    );
    assert_eq!(p.addrs[0], p.image_addr, "第一块的 targetAddr 就是镜像起点");
    assert!(
        p.addrs.windows(2).all(|w| w[0] < w[1]),
        "targetAddr 应严格递增（否则拼不回镜像）：{:?}",
        p.addrs
    );
    // **逐字节对账**：拼回的镜像 == 输入 app.bin
    assert_eq!(
        p.image_addr, 0x1000_0000,
        "没给 `--addr`、也没有芯片包 ⇒ 用 pico-sdk 的 XIP 基址（`result.addrSource` 写明来源）"
    );
    assert_eq!(
        p.image, input,
        "按 targetAddr 拼回的镜像必须与输入逐字节相同"
    );

    // 报告与文件对得上（不是各说一套）
    assert_eq!(r.int_at("blocks"), Some(p.blocks as i64), "{out}");
    assert_eq!(r.int_at("numBlocks"), Some(p.num_blocks as i64), "{out}");
    assert_eq!(
        r.int_at("mismatches"),
        Some(0),
        "读回对账必须 0 不一致：{out}"
    );
    assert_eq!(r.int_at("bytes"), Some(input.len() as i64), "{out}");
    assert_eq!(
        r.int_at("uf2Bytes"),
        Some(bytes.len() as i64),
        "报告里的文件字节数应与磁盘上的一致：{out}"
    );
    assert_eq!(r.int_at("blockSize"), Some(512), "块大小是 512 B：{out}");
    assert_eq!(
        r.int_at("payloadSize"),
        Some(256),
        "每块 payload 取规范里最常见的 256 B（≤476）：{out}"
    );
}

/// ②（续）`--family` 是**输入**不是装饰：换一个族号，偏移 28 跟着换（排除"写死一个数"）。
#[test]
fn family_id_in_the_file_follows_the_family_flag() {
    let dir = fresh("cli-family");
    let home = dir.join("home");
    let bin = local_real_bin(&dir);
    let input_len = std::fs::read(&bin).unwrap().len();
    let probe = uf2_probe();
    let base = [
        "probe",
        "flash",
        bin.to_str().unwrap(),
        "--probe",
        probe.to_str().unwrap(),
        "--family",
    ];

    for want in [0xE48B_FF56u32, 0xE48B_FF59] {
        let family = format!("0x{want:08X}");
        let mut args = base.to_vec();
        args.push(family.as_str());
        let (code, json, out) = run_json(&dir, &home, &args);
        assert_eq!(code, 0, "familyID {family} 应能打包：{out}");
        let r = json.get("result").expect("result");
        assert_eq!(
            r.str_at("familyID"),
            Some(family.as_str()),
            "报告里的 familyID 应回显显式输入：{out}"
        );
        assert_eq!(r.int_at("bytes"), Some(input_len as i64), "{out}");
        let uf2_path = PathBuf::from(r.str_at("uf2").expect("result.uf2"));
        let bytes = std::fs::read(&uf2_path).unwrap();
        let p = parse_uf2(&bytes);
        assert_eq!(
            p.family, want,
            "文件偏移 28 应是 `--family {family}` 给的那个数"
        );
        assert_eq!(p.image.len(), input_len, "拼回的镜像长度应与输入一致");
    }
}

/// ③ 缺 familyID ⇒ **点名报错**（`E9320` + `detail.missing=familyID`，退出码 5），不是 panic。
#[test]
fn missing_family_is_pointed_out_not_guessed() {
    let dir = fresh("cli-no-family");
    let home = dir.join("home");
    let bin = local_real_bin(&dir);
    let probe = uf2_probe();

    // 既没 `--family`、也没 `--chip`，当前目录也没有芯片包 ⇒ 没有任何来源
    let (code, json, out) = run_json(
        &dir,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.to_str().unwrap(),
        ],
    );
    assert_eq!(code, 5, "「该后端拿不到这个事实」是退出码 5：{out}");
    assert_eq!(json.bool_at("ok"), Some(false), "{out}");
    let e = json
        .get("error")
        .unwrap_or_else(|| panic!("失败必须有点名错误（不是空 error）：{out}"));
    assert_eq!(e.str_at("code"), Some("E9320"), "应点名 E9320：{out}");
    let d = e.get("detail").expect("detail");
    assert_eq!(
        d.str_at("kind"),
        Some("backend-unsupported"),
        "detail.kind 是脚本的机器判据：{out}"
    );
    assert_eq!(
        d.str_at("missing"),
        Some("familyID"),
        "要点名缺的是 familyID（不许猜默认值）：{out}"
    );
    // 是**报错**不是 panic，也没留下"半成品"
    assert!(!out.contains("panicked"), "不许 panic：{out}");
    assert!(out.contains("familyID"), "消息里要说清缺什么：{out}");
    assert!(
        out.contains("--family") || out.contains("--chip"),
        "要说清怎么显式给（`--family 0x…` / `--chip <型号>`）：{out}"
    );
    assert!(
        std::fs::read(bin.with_extension("uf2")).is_err(),
        "缺 familyID 时什么都不该写出来（读不回来 = 没落盘）"
    );
}

/// ④ json 与 text **同源**：成功与失败两条路径，JSON 里的事实 text 里都按 `key=value` 找得到。
#[test]
fn json_and_text_report_the_same_uf2_facts() {
    let dir = fresh("cli-same-source");
    let home = dir.join("home");
    let bin = local_real_bin(&dir);
    let probe = uf2_probe();
    let ok_args = [
        "probe",
        "flash",
        bin.to_str().unwrap(),
        "--probe",
        probe.to_str().unwrap(),
        "--family",
        "0xE48BFF56",
    ];

    // 成功路径：两种格式的退出码一样，字段逐项对得上
    let (jc, json, _) = run_json(&dir, &home, &ok_args);
    let (tc, text) = run_text(&dir, &home, &ok_args);
    assert_eq!(tc, jc, "`--format` 只改输出，不改退出码");
    assert_eq!(tc, 0, "{text}");
    let probe_ref = json.get("probe").expect("probe");
    let target = json.get("target").expect("target");
    let result = json.get("result").expect("result");
    let mut want: Vec<String> = vec![
        kv_json("probe", probe_ref.get("name").unwrap()),
        kv_json("backend", probe_ref.get("backend").unwrap()),
        kv_json("present", probe_ref.get("present").unwrap()),
        kv_json("capability", json.get("capability").unwrap()),
        kv_json("ok", json.get("ok").unwrap()),
        kv_json("chip", target.get("chip").unwrap()),
    ];
    for key in [
        "family",
        "familyID",
        "blocks",
        "numBlocks",
        "uf2",
        "bytes",
        "mismatches",
    ] {
        let v = result
            .get(key)
            .unwrap_or_else(|| panic!("成功报告里应有 result.{key}：{json:?}"));
        want.push(kv_json(key, v));
    }
    for w in &want {
        assert!(
            text.contains(w.as_str()),
            "text 里应有 `{w}`（JSON 有、text 没有就是两套实现）\n--- text ---\n{text}"
        );
    }

    // 失败路径：`error[码]` 与 `kind=` 也要两边对得上
    let fail_args = [
        "probe",
        "flash",
        bin.to_str().unwrap(),
        "--probe",
        probe.to_str().unwrap(),
    ];
    let (jc2, json2, _) = run_json(&dir, &home, &fail_args);
    let (tc2, text2) = run_text(&dir, &home, &fail_args);
    assert_eq!(tc2, jc2, "失败路径的退出码也要一致");
    let e2 = json2.get("error").expect("error");
    let code2 = e2.str_at("code").expect("error.code");
    assert!(text2.contains(&format!("error[{code2}]")), "{text2}");
    let kind2 = e2
        .get("detail")
        .and_then(|d| d.str_at("kind"))
        .expect("error.detail.kind");
    assert!(text2.contains(&format!("kind={kind2}")), "{text2}");
    assert!(
        text2.contains("familyID"),
        "失败消息在 text 里也要点名 familyID：{text2}"
    );
}
