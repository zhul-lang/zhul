//! **UF2 后端在真实 RP2040 / RP2350 目标上**的端到端断言（R5）。
//!
//! 与另外两个测试文件的分工（同一个后端，三个角度，**都不重复**）：
//!
//! * `crates/zl/tests/probe_uf2.rs`：按规范**字面偏移**手写一个独立读回器（不复用实现里的
//!   常量），钉 476/477 边界、空产物、越界 payloadSize、dry-run、官方 `uf2conv.py` 交叉验证；
//! * `crates/zl/tests/uf2_flash.rs`：`--family 0x…` 这条显式输入（换号跟着换）、json/text 同源；
//! * **本文件**：拿 `zl build` 出来的**真实 RP 目标产物**（RP2040 = Cortex-M0+ / `thumbv6m`、
//!   RP2350 = Cortex-M33 / `thumbv8m.main`，Flash 基址 = pico-sdk 的 `XIP_BASE`）走一遍，
//!   并用 `zl_probe::uf2::parse`（与编码器**不同的代码路径**）逐项核规范 + 逐字节对账；
//!   外加探针包在 `zl probe list` / `probe info` / `pkg install --builtin` 里的形状。
//!
//! **未验证（如实标注）**：真板「按住 BOOTSEL 插 USB，把 `app.uf2` 拖进去真的能烧」——
//! **本机没有 Pico / Pico 2**，因此只验到文件层面。操作步骤见包 README 与 `spec/probes.md` §6.5。
//!
//! 夹具说明：RP 的**正式芯片包**排在 `docs/15` §6.8 的 **R14**（要厂商 SVD 与数据手册）。
//! 这里的芯片包是**测试夹具**：ISA/内核按真型号、Flash 基址取 pico-sdk 的 `XIP_BASE`
//! （`0x10000000`），**容量与时钟是夹具值**，不是数据手册事实。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_json::Json;

/// 一块 UF2 的字节数（规范 §File format）。
const BLOCK: usize = 512;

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

/// 仓库里的 UF2 探针包（**按路径**用：验的就是仓库里这一份）。
fn probe_dir() -> PathBuf {
    workspace_root().join("packages/probe/zhul/uf2")
}

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/uf2rp-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 跑一次 `zl`（`--format json` 追加在末尾），返回（退出码, JSON, stdout+stderr）。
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

/// 读文件（读不到就 panic 带路径）。
fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("读 {}：{e}", path.display()))
}

/// 小端 u32（对 `.uf2` 原始字节做**偏移级**断言）。
fn u32_at(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

/// 一个 RP 型号的夹具事实。
struct Rp {
    /// 短名（`--chip` 认的）。
    name: &'static str,
    /// 夹具芯片包的包名（末段就是家族名）。
    chip_pkg: &'static str,
    /// 目标三元组。
    triple: &'static str,
    /// 内核名。
    cpu: &'static str,
    /// 指令集包（`--target`）。
    target_pkg: &'static str,
    /// pico-sdk `boot/uf2.h` 里的家族号。
    family_id: u32,
}

const RP2040: Rp = Rp {
    name: "rp2040",
    chip_pkg: "acme/rp2040",
    triple: "thumbv6m-none-eabi",
    cpu: "cortex-m0plus",
    target_pkg: "zhul/cortex-m0plus",
    family_id: 0xe48b_ff56,
};

const RP2350: Rp = Rp {
    name: "rp2350",
    chip_pkg: "acme/rp2350",
    triple: "thumbv8m.main-none-eabihf",
    cpu: "cortex-m33",
    target_pkg: "zhul/cortex-m33",
    family_id: 0xe48b_ff59,
};

/// 一个能真构建的工程：芯片包 → 板级包（绑一个引脚）→ 应用。
///
/// 应用清单**直接**依赖芯片包：`zl flash` 的芯片事实（Flash 范围、型号名）从清单的**直接**
/// 依赖里读（`chip_of`）；板级包保证芯片包在依赖链里（否则构建会提示"没被 import"）。
struct Fixture {
    /// `ZL_HOME`（隔离用户的全局包）。
    home: PathBuf,
    /// 应用目录（`zl` 的 cwd）。
    app: PathBuf,
    /// 构建产物目录。
    out: PathBuf,
}

fn fixture(tag: &str, rp: &Rp) -> Fixture {
    let root = fresh(tag);
    let home = root.join("home");
    let chip = root.join("chip");
    std::fs::create_dir_all(&chip).unwrap();
    std::fs::write(
        chip.join("chip.toml"),
        format!(
            "[chip]\nname = \"{pkg}\"\ntarget = \"{triple}\"\ncpu = \"{cpu}\"\n\
             flash_origin = 0x10000000\nflash_len = 0x200000\n\
             ram_origin = 0x20000000\nram_len = 0x42000\n\n\
             [pin.gpio5]\nport = \"GPIO\"\nbit = 5\ncaps = [\"Gpio.Output\"]\n",
            pkg = rp.chip_pkg,
            triple = rp.triple,
            cpu = rp.cpu
        ),
    )
    .unwrap();
    let board = root.join("board");
    std::fs::create_dir_all(board.join("src")).unwrap();
    std::fs::write(
        board.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/{name}-board\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"{name} 夹具板\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             target = \"{triple}\"\n\n[clock]\nhse_hz = 12_000_000\nsysclk_hz = 120_000_000\n\n\
             [dependencies]\n\"{pkg}\" = {{ path = \"../chip\" }}\n",
            name = rp.name,
            triple = rp.triple,
            pkg = rp.chip_pkg
        ),
    )
    .unwrap();
    std::fs::write(
        board.join("src/lib.zl"),
        format!(
            "import \"{pkg}\" as chip\n\npub periph led: Gpio.Output on chip.gpio5\n",
            pkg = rp.chip_pkg
        ),
    )
    .unwrap();
    let app = root.join("app");
    std::fs::create_dir_all(app.join("src")).unwrap();
    std::fs::write(
        app.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/uf2-app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"UF2 夹具应用\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"acme/{name}-board\" = {{ path = \"../board\" }}\n\
             \"{pkg}\" = {{ path = \"../chip\" }}\n",
            name = rp.name,
            pkg = rp.chip_pkg
        ),
    )
    .unwrap();
    std::fs::write(
        app.join("src/main.zl"),
        format!(
            "import \"acme/{name}-board\" as board\n\nstate S = {{ n: u16 = 0 }}\n\n\
             every 500ms {{\n  state.n = state.n +% 1\n}}\n",
            name = rp.name
        ),
    )
    .unwrap();
    let out = app.join(format!(
        "target/zl-build/{}-release-src-main",
        rp.target_pkg.rsplit('/').next().unwrap()
    ));
    Fixture { home, app, out }
}

/// 构建真机档（release）：失败就 panic 带输出（**必须真编出产物**）。
fn build(app: &Path, rp: &Rp) -> String {
    let out = Command::new(zl())
        .args([
            "build",
            "--release",
            "--target",
            rp.target_pkg,
            "src/main.zl",
        ])
        .current_dir(app)
        .output()
        .expect("运行 zl build");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{} 真机档应能构建：\n{text}", rp.name);
    text
}

/// `zl flash <产物> --probe <包> --chip <型号>`：打包并返回（JSON, 输出）。
fn pack(f: &Fixture, rp: &Rp, artifact: &Path) -> (Json, String) {
    let (code, json, out) = run_json(
        &f.app,
        &f.home,
        &[
            "flash",
            artifact.to_str().unwrap(),
            "--probe",
            probe_dir().to_str().unwrap(),
            "--chip",
            rp.name,
        ],
    );
    assert_eq!(code, 0, "打包 {} 应成功：{out}", artifact.display());
    (json, out)
}

/// ① 真实 RP2040（Cortex-M0+ / `thumbv6m`）产物 → `.uf2`；② 独立读回器逐项核规范 + 逐字节对账。
#[test]
fn a_real_rp2040_build_packs_into_a_spec_correct_uf2() {
    let f = fixture("rp2040-pack", &RP2040);
    let built = build(&f.app, &RP2040);
    assert!(built.contains("app.elf"), "构建应报出产物：\n{built}");
    let bin = read(&f.out.join("app.bin"));
    assert!(bin.len() > BLOCK, "夹具产物应不止一块：{} B", bin.len());

    let (json, out) = pack(&f, &RP2040, &f.out.join("app.bin"));
    let r = json.get("result").expect("result");
    assert_eq!(r.str_at("family"), Some("rp2040"), "{out}");
    assert_eq!(r.str_at("familyID"), Some("0xE48BFF56"), "{out}");
    assert!(
        r.str_at("familySource").unwrap_or("").contains("pico-sdk"),
        "familyID 必须给出出处：{out}"
    );
    assert_eq!(
        r.bool_at("rangeChecked"),
        Some(true),
        "有芯片包就该查 Flash 范围：{out}"
    );
    assert_eq!(
        r.str_at("flashRange"),
        Some("0x10000000..0x10200000"),
        "{out}"
    );
    assert_eq!(r.int_at("mismatches"), Some(0), "写完读回不许有差异：{out}");

    // ── 文件层面：用**独立于编码器**的解析器读回来 ─────────────────────────
    let uf2_path = f.out.join("app.uf2");
    assert_eq!(
        r.str_at("uf2").unwrap_or(""),
        uf2_path.to_str().unwrap(),
        "{out}"
    );
    let uf2 = read(&uf2_path);
    let parsed = zl_probe::uf2::parse(&uf2).unwrap_or_else(|e| panic!("读回自己的 .uf2 失败：{e}"));
    let want_blocks = bin.len().div_ceil(zl_probe::uf2::PAYLOAD_SIZE);
    assert_eq!(
        uf2.len(),
        parsed.num_blocks as usize * BLOCK,
        "文件大小 = numBlocks × 512"
    );
    assert_eq!(parsed.num_blocks as usize, want_blocks, "块数 = ⌈字节/256⌉");
    assert_eq!(parsed.family, Some(RP2040.family_id), "familyID 与出处一致");
    assert_eq!(
        parsed.image, bin,
        "按 targetAddr 拼回来必须与输入逐字节相同"
    );
    assert_eq!(
        parsed.image_addr, 0x1000_0000,
        "起始地址 = XIP 基址（pico-sdk）"
    );

    for (i, b) in parsed.blocks.iter().enumerate() {
        let raw = &uf2[i * BLOCK..(i + 1) * BLOCK];
        assert_eq!(u32_at(raw, 0), 0x0A32_4655, "第 {i} 块 start0");
        assert_eq!(u32_at(raw, 4), 0x9E5D_5157, "第 {i} 块 start1");
        assert_eq!(u32_at(raw, 508), 0x0AB1_6F30, "第 {i} 块 end");
        assert_eq!(b.flags & 0x2000, 0x2000, "第 {i} 块要置 familyID present");
        assert_eq!(b.block_no as usize, i, "blockNo 从 0 连续");
        assert_eq!(b.family_or_size, RP2040.family_id, "第 {i} 块偏移 28");
        assert!(
            b.payload_size as usize <= zl_probe::uf2::PAYLOAD_MAX,
            "payloadSize ≤ 476"
        );
        assert_eq!(
            b.data.len(),
            b.payload_size as usize,
            "payload 长度与 payloadSize 一致"
        );
    }
    // 第一块的**偏移级字面值**（规范 §File format 的字段表）
    let first = &uf2[..BLOCK];
    assert_eq!(u32_at(first, 8), 0x2000, "flags = familyID present");
    assert_eq!(u32_at(first, 12), 0x1000_0000, "targetAddr");
    assert_eq!(
        u32_at(first, 16),
        256,
        "payloadSize（取规格里最常见的 256）"
    );
    assert_eq!(u32_at(first, 20), 0, "blockNo");
    assert_eq!(
        u32_at(first, 24) as usize,
        want_blocks,
        "numBlocks = 整个文件的块数"
    );
    assert_eq!(u32_at(first, 28), RP2040.family_id, "familyID 在偏移 28");
}

/// `.elf`（按程序头 **LMA**）与 `.bin` 打出的 `.uf2` **逐字节相同**。
#[test]
fn elf_and_bin_pack_the_same_bytes() {
    let f = fixture("elf-eq-bin", &RP2040);
    build(&f.app, &RP2040);
    let bin = read(&f.out.join("app.bin"));
    let (json_bin, out) = pack(&f, &RP2040, &f.out.join("app.bin"));
    assert!(
        json_bin
            .get("result")
            .and_then(|r| r.str_at("addrSource"))
            .unwrap_or("")
            .contains("flash_origin"),
        "清单里有芯片包时，bin 的地址来源要说清是芯片包的 flash_origin：{out}"
    );
    let from_bin = read(&f.out.join("app.uf2"));
    let (json_elf, out) = pack(&f, &RP2040, &f.out.join("app.elf"));
    assert!(
        json_elf
            .get("result")
            .and_then(|r| r.str_at("addrSource"))
            .unwrap_or("")
            .contains("LMA"),
        "elf 的地址来源要说清（程序头的 LMA）：{out}"
    );
    let from_elf = read(&f.out.join("app.uf2"));
    assert_eq!(
        from_elf, from_bin,
        "同一份固件：`.elf`（LMA + 连续段合并）与 `.bin` 打出的 `.uf2` 应逐字节相同"
    );
    let parsed = zl_probe::uf2::parse(&from_elf).expect("读回");
    assert_eq!(parsed.image, bin, "拼回来的镜像与 app.bin 逐字节相同");
}

/// RP2350（Cortex-M33）：Arm 安全镜像的家族号；RISC-V / 非安全档各有一个**有出处**的号。
#[test]
fn rp2350_uses_the_arm_s_family_id() {
    let f = fixture("rp2350-pack", &RP2350);
    build(&f.app, &RP2350);
    let bin = f.out.join("app.bin");
    let input = read(&bin);
    for (chip, want) in [
        ("rp2350", "0xE48BFF59"),
        ("rp2350-riscv", "0xE48BFF5A"),
        ("rp2350-arm-ns", "0xE48BFF5B"),
    ] {
        let (code, json, out) = run_json(
            &f.app,
            &f.home,
            &[
                "flash",
                bin.to_str().unwrap(),
                "--probe",
                probe_dir().to_str().unwrap(),
                "--chip",
                chip,
            ],
        );
        assert_eq!(code, 0, "--chip {chip} 应能打包：{out}");
        assert_eq!(
            json.get("result").unwrap().str_at("familyID"),
            Some(want),
            "--chip {chip} 的家族号"
        );
        let parsed = zl_probe::uf2::parse(&read(&f.out.join("app.uf2"))).expect("读回");
        assert_eq!(
            parsed.family,
            Some(u32::from_str_radix(&want[2..], 16).unwrap()),
            "--chip {chip}：文件偏移 28"
        );
        assert_eq!(parsed.image, input, "--chip {chip}：拼回来与输入逐字节相同");
    }
    assert_eq!(RP2350.family_id, 0xe48b_ff59, "夹具与 pico-sdk 原文对齐");
}

/// 点名错误 + `zl probe flash` 的位置参数（`spec/probes.md` §2 的两种写法都要能用）。
#[test]
fn point_name_errors_and_the_two_command_spellings() {
    let f = fixture("errors", &RP2040);
    build(&f.app, &RP2040);
    let pkg = probe_dir();
    let pkg_s = pkg.to_str().unwrap();
    let bin = f.out.join("app.bin");

    // ① `familyID` 没有来源：没有 `--chip`/`--family`，也没有**直接依赖**的芯片包 ⇒ E9320（退出码 5）
    let bare = fresh("errors-bare");
    let bare_bin = bare.join("app.bin");
    std::fs::write(&bare_bin, read(&bin)).unwrap();
    let (code, json, out) = run_json(
        &bare,
        &bare.join("home"),
        &["flash", bare_bin.to_str().unwrap(), "--probe", pkg_s],
    );
    assert_eq!(code, 5, "缺 familyID 是退出码 5：{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9320"), "{out}");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("kind")),
        Some("backend-unsupported"),
        "{out}"
    );
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("missing")),
        Some("familyID"),
        "{out}"
    );
    assert!(
        out.contains("pico-sdk"),
        "提示要给出 familyID 的出处：{out}"
    );
    assert!(
        std::fs::read(bare_bin.with_extension("uf2")).is_err(),
        "缺 familyID 时什么都不该写出来（读不回来 = 没落盘）"
    );

    // ② 型号不认识 ⇒ E9320，且列出认识的型号（**不套用别的型号**）
    let (code, json, out) = run_json(
        &f.app,
        &f.home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg_s,
            "--chip",
            "stm32f103c8t6",
        ],
    );
    assert_eq!(code, 5, "{out}");
    assert_eq!(json.get("error").unwrap().str_at("code"), Some("E9320"));
    assert!(
        out.contains("rp2040 = 0xE48BFF56"),
        "要列出认识的型号：{out}"
    );

    // ③ 越界（`--addr` 指到 RAM）⇒ E9304（**不跳过**范围检查）
    let (code, json, out) = run_json(
        &f.app,
        &f.home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg_s,
            "--chip",
            "rp2040",
            "--addr",
            "0x20000000",
        ],
    );
    assert_eq!(code, 1, "越界属操作类错误（退出码 1）：{out}");
    let e = json.get("error").unwrap();
    assert_eq!(e.str_at("code"), Some("E9304"), "{out}");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("kind")),
        Some("artifact-outside-flash"),
        "{out}"
    );

    // ③b 没有芯片包时，`.bin` 的地址来源要说清是 pico-sdk 的 XIP 基址（**有出处**，不是猜的）
    let (code, json, out) = run_json(
        &bare,
        &bare.join("home"),
        &[
            "flash",
            bare_bin.to_str().unwrap(),
            "--probe",
            pkg_s,
            "--chip",
            "rp2040",
        ],
    );
    assert_eq!(code, 0, "{out}");
    let r = json.get("result").expect("result");
    assert!(
        r.str_at("addrSource").unwrap_or("").contains("XIP_BASE"),
        "没有芯片包时要说清地址来自 pico-sdk 的 XIP_BASE：{out}"
    );
    assert_eq!(
        r.bool_at("rangeChecked"),
        Some(false),
        "没有芯片事实就**如实说没查**，不假装查过：{out}"
    );

    // ④ `zl probe flash <产物>`：产物在能力名**之后**，不许被当成路径（旧行为报 E9303「产物不存在：flash」）
    let (code, json, out) = run_json(
        &f.app,
        &f.home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            pkg_s,
            "--chip",
            "rp2040",
        ],
    );
    assert_eq!(
        code, 0,
        "`zl probe flash <产物>` 应能用（§2 的命令面）：{out}"
    );
    assert_eq!(
        json.get("result").unwrap().str_at("familyID"),
        Some("0xE48BFF56"),
        "{out}"
    );
    // 同一条规矩另一头：`zl probe verify <产物>` 若被当成路径，会报 E9303 而不是"拿不到引导条件"
    let (code, json, out) = run_json(
        &f.app,
        &f.home,
        &[
            "probe",
            "verify",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            "/dev/cu.zl-no-such-port",
        ],
    );
    assert_eq!(code, 5, "串口引导缺芯片包 ⇒ E9320（退出码 5）：{out}");
    assert_eq!(
        json.get("error").unwrap().str_at("code"),
        Some("E9320"),
        "不许把 `verify` 当成产物路径（那会报 E9303）：{out}"
    );
}

/// 探针包在命令面上的形状：`probe list` 能看到、能力只有 `flash`、`present` 恒真、
/// 内置副本与仓库同一份（`zl pkg install --builtin`）。
#[test]
fn the_uf2_probe_is_listed_builtin_and_flash_only() {
    let dir = fresh("listed");
    let home = dir.join("home");
    let (code, json, out) = run_json(&dir, &home, &["probe", "list"]);
    assert_eq!(code, 0, "{out}");
    let entry = json
        .get("result")
        .and_then(|r| r.arr_at("probes"))
        .expect("result.probes")
        .iter()
        .find(|p| p.str_at("name") == Some("zhul/uf2"))
        .cloned()
        .unwrap_or_else(|| panic!("`zl probe list` 应看得到 zhul/uf2：{out}"));
    assert_eq!(entry.str_at("backend"), Some("uf2"), "{out}");
    assert_eq!(
        entry.bool_at("present"),
        Some(true),
        "产文件的后端恒可用（板子在不在看 result.volumes）：{out}"
    );
    assert_eq!(
        entry.arr_at("capabilities"),
        Some(&vec![Json::Str("flash".to_string())]),
        "只声明 flash（别的动作点名 E9308）：{out}"
    );
    assert!(
        json.get("result")
            .and_then(|r| r.arr_at("volumes"))
            .is_some(),
        "list 要给出挂着的 BOOTSEL 盘（按规范认 INFO_UF2.TXT；没有就是空表）：{out}"
    );

    // 内置副本与仓库里的**同一份**
    let (code, out) = {
        let o = Command::new(zl())
            .args(["pkg", "install", "--builtin"])
            .env("ZL_HOME", &home)
            .current_dir(&dir)
            .output()
            .expect("运行 zl pkg install");
        (
            o.status.code().unwrap_or(-1),
            format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            ),
        )
    };
    assert_eq!(code, 0, "{out}");
    let repo = read(&probe_dir().join("probe.toml"));
    let installed = read(&home.join("packages/zhul/uf2/probe.toml"));
    assert_eq!(
        installed, repo,
        "物化出来的 probe.toml 应与仓库里那份逐字节相同"
    );
    let text = String::from_utf8(repo).expect("probe.toml 是 UTF-8");
    assert!(text.contains("backend    = \"uf2\""), "{text}");
    assert!(
        text.contains("artifact   = \"uf2\""),
        "产物形态是 .uf2：{text}"
    );
    assert!(
        !text.contains("command ="),
        "原生后端不写 command 模板（命令面由 zl 实现）：{text}"
    );

    // `probe info`：走同一份包，字段一致
    let (code, json, out) = run_json(&dir, &home, &["probe", "info", "zhul/uf2"]);
    assert_eq!(code, 0, "{out}");
    let r = json.get("result").expect("result");
    assert_eq!(r.str_at("artifact"), Some("uf2"), "{out}");
    assert_eq!(r.str_at("interface"), Some("msc"), "{out}");
    assert_eq!(
        r.arr_at("capabilities"),
        Some(&vec![Json::Str("flash".to_string())]),
        "{out}"
    );
}
