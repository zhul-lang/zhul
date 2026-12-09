//! **固件签名（R11）** 的命令面断言：`zl build --sign` + `zl flash --verify-sig`。
//!
//! 这一层是什么（先说清楚，免得断言被读成别的东西）：
//!
//! * **是**：完整性（**改一个字节必须被拒**）+ 版本防回退（清单版本不许比记录版本旧）。
//! * **不是**："不可伪造的发布者身份" —— 本层是对称密钥摘要（`hmac-sha256`），验证方必须
//!   持有**同一把密钥**；非对称签名（Ed25519 / 国密 SM2）与目标侧验签是**产品决策**，
//!   见 `spec/probes.md` §6.7。本测试文件里没有任何密码学依赖，也没有自编的哈希/摘要实现：
//!   清单里的摘要一律与 `zl_pkg::sha256`（本仓库唯一的 SHA-256）**交叉对账**。
//!
//! 覆盖（对应 R11 的可执行验收）：
//!
//! 1. **改一字节被拒**：对同一产物改 1 字节 ⇒ `zl flash --verify-sig` 报 `E9333`（点名
//!    artifact + want/got + 字节数）、退出码 1、**而且连后端都没碰**（`steps[]` 为空、
//!    `.uf2` 没产出）；读回文件被改 ⇒ `E9333` + `reason=readback-digest-mismatch`；
//! 2. **正确产物通过**：退出码 0、`sigVerified/readbackChecked` 等字段如实；
//! 3. **三种点名报错、非 panic**：缺清单 ⇒ `E9330`；缺签名块 ⇒ `E9332` +
//!    `signature-missing`；清单缺字段 ⇒ `E9331` + 点名那个字段；版本回退 ⇒ `E9334`；
//! 4. **交叉一致**：清单的 `imageSha256` / 签名块的 `manifestSha256` 与
//!    `zl_pkg::sha256::digest_hex` 对同一份输入的结果相同；`keyId` = 密钥摘要的前 16 位十六进制
//!    （测试自己从密钥文件算，不复用实现）；
//! 5. **`--format json` 与 `text` 逐项同源**（成功与失败两条路径都验，退出码也一样）；
//! 6. **私钥不在仓库**（扫描断言）：仓库里没有 `.zlkey` 文件、也没有"密钥头 + secret 行"的文件；
//!    测试自己用的一次性密钥写在系统临时目录（**仓库外**）。
//!
//! **未验证（如实标注）**：经探针把真机 Flash **读回来**再验签这条路径**没有实现**（真板也
//! 没有）⇒ 本文件只验"读回字节从文件来"（`--readback`）这条诚实替身；`zl build --sign` 在
//! 真机上产出的固件被 R12 的 bootloader 验签同样**未验证**（R12 还没做）。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_json::Json;

/// 仓库根（`crates/zl` 的上两级）。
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

/// 仓库里的 UF2 探针包：**唯一一个不需要硬件的后端**（它只产 `.uf2` 文件），
/// 所以"烧完"这一步在本机是**真跑**的（写文件 + 读回对账），不依赖任何板子。
fn probe_dir() -> PathBuf {
    workspace_root().join("packages/probe/zhul/uf2")
}

/// 每个用例一个干净目录（产物、清单、签名块、`ZL_HOME` 都在里面）。
fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/fwsign-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 跑一次 `zl`（`--format json` 追加在末尾），返回（退出码, JSON, stdout+stderr）。
fn run_json(dir: &Path, home: &Path, args: &[String]) -> (i32, Json, String) {
    let mut a = args.to_vec();
    a.push("--format".to_string());
    a.push("json".to_string());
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
            a.join(" ")
        )
    });
    (out.status.code().unwrap_or(-1), v, combined)
}

/// 跑一次 `zl`（text），返回（退出码, stdout+stderr）。
fn run_text(dir: &Path, home: &Path, args: &[String]) -> (i32, String) {
    let mut a = args.to_vec();
    a.push("--format".to_string());
    a.push("text".to_string());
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

/// 跑一次 `zl build`：**它没有 `--format`**（那是探针命令面的选项），所以单独一个入口。
fn run_build(dir: &Path, home: &Path, args: &[String]) -> (i32, String) {
    let out = Command::new(zl())
        .args(args)
        .env("ZL_HOME", home)
        .current_dir(dir)
        .output()
        .expect("运行 zl build");
    (
        out.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 写一个一次性密钥到**系统临时目录**（仓库外；扫描断言见 `private_keys_never_enter_the_repository`）。
///
/// 密钥字节由"时间 + 进程 + 序号"经 `zl_pkg::sha256` 摘要得到 —— 不引随机数依赖，
/// 但每次运行都不一样，且**绝不是**任何真实私钥。
fn write_ephemeral_key(tag: &str, signer: &str) -> PathBuf {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seed = format!("zl-r11-{tag}-{nanos}-{}", std::process::id());
    let d = zl_pkg::sha256::digest(seed.as_bytes());
    let mut hex = String::with_capacity(64);
    for b in d {
        hex.push_str(&format!("{b:02x}"));
    }
    let path = std::env::temp_dir().join(format!("zl-r11-{tag}-{nanos}.zlkey"));
    std::fs::write(
        &path,
        format!("ZL-KEY/1\nalgorithm=hmac-sha256\nsigner={signer}\nsecret={hex}\n"),
    )
    .unwrap();
    path
}

/// 一个能构建到真机档、并**真签过名**的工程。
struct Fixture {
    dir: PathBuf,
    home: PathBuf,
    key: PathBuf,
    /// `target/zl-build/thumbv7m-release-src-main/`
    out: PathBuf,
}

impl Fixture {
    fn bin(&self) -> PathBuf {
        self.out.join("app.bin")
    }

    fn manifest(&self) -> PathBuf {
        self.out.join("app.bin.manifest.json")
    }

    fn sig(&self) -> PathBuf {
        self.out.join("app.bin.sig")
    }

    /// `zl flash <产物> --probe zhul/uf2 --family 0xE48BFF56 --addr 0x10000000 …`
    ///
    /// 用 `--family`/`--addr` 显式给 UF2 的族号与装载地址：这条路径**不需要芯片包**，
    /// 也就不依赖任何板级/芯片事实（测试只关心签名这一层）。
    fn flash_args(&self, artifact: &Path) -> Vec<String> {
        vec![
            "flash".to_string(),
            artifact.display().to_string(),
            "--probe".to_string(),
            probe_dir().display().to_string(),
            "--family".to_string(),
            "0xE48BFF56".to_string(),
            "--addr".to_string(),
            "0x10000000".to_string(),
        ]
    }

    /// 跑一次 `zl flash`（json），带上验签参数。
    fn verify_sig(&self, artifact: &Path, extra: &[String]) -> (i32, Json, String) {
        let mut args = self.flash_args(artifact);
        args.push("--verify-sig".to_string());
        args.push("--sig-key".to_string());
        args.push(self.key.display().to_string());
        args.extend(extra.iter().cloned());
        run_json(&self.dir, &self.home, &args)
    }
}

/// 真编一次真机档并签名（`--sign` 是**被测入口**，所以这里必须走 CLI，不用库函数）。
fn fixture(tag: &str, version: Option<u64>) -> Fixture {
    let root = fresh(tag);
    let home = root.join("home");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"acme/fwsign\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"固件签名断言\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/main.zl"),
        "state S = { n: u16 = 0 }\n\nevery 500ms {\n  state.n = state.n +% 1\n}\n",
    )
    .unwrap();
    let key = write_ephemeral_key(tag, "zhul-r11-test");
    let mut args: Vec<String> = vec![
        "build".to_string(),
        "--release".to_string(),
        "--target".to_string(),
        "thumbv7m-none-eabi".to_string(),
        "src/main.zl".to_string(),
        "--sign".to_string(),
        key.display().to_string(),
    ];
    if let Some(v) = version {
        args.push("--version".to_string());
        args.push(v.to_string());
    }
    let (code, out) = run_build(&root, &home, &args);
    assert_eq!(code, 0, "`zl build --sign` 应成功：\n{out}");
    assert!(
        out.contains("自检"),
        "签完必须用同一个 verify_image 自检：\n{out}"
    );
    let out_dir = root.join("target/zl-build/thumbv7m-release-src-main");
    let f = Fixture {
        dir: root,
        home,
        key,
        out: out_dir,
    };
    // 读回来核对（**不是只看文件在不在**）：产物非空、清单是 JSON、签名块有头
    let image = std::fs::read(f.bin()).unwrap_or_else(|e| panic!("读产物：{e}"));
    assert!(!image.is_empty(), "产物不该是空的：{}", f.bin().display());
    let manifest_text = std::fs::read_to_string(f.manifest()).unwrap_or_else(|e| {
        panic!("读清单 {}：{e}", f.manifest().display());
    });
    let manifest = zl_json::parse(&manifest_text).expect("清单必须是合法 JSON");
    assert_eq!(
        manifest.str_at("imageSha256"),
        Some(zl_pkg::sha256::digest_hex(&image).as_str()),
        "清单里的摘要要就是这份产物的摘要"
    );
    let sig_text = std::fs::read_to_string(f.sig())
        .unwrap_or_else(|e| panic!("读签名块 {}：{e}", f.sig().display()));
    assert!(
        sig_text.starts_with("ZL-SIG/1\n"),
        "签名块的头一行是 ZL-SIG/1：{sig_text}"
    );
    f
}

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("读 {}：{e}", path.display()))
}

fn error_of(json: &Json) -> &Json {
    json.get("error")
        .filter(|e| !matches!(e, Json::Null))
        .unwrap_or_else(|| panic!("期望点名错误，实际：{}", json.to_text()))
}

/// ① **改一字节必须被拒**（本项的核心验收）：`E9333` + 点名 + 退出码 1 + **没碰后端**。
///
/// 另外半条：产物本身没改，但**读回来的**字节被改 ⇒ `E9333` + `reason=readback-digest-mismatch`
/// （这条对应"烧完读回"，读回字节由 `--readback <文件>` 提供 —— 真机读回未实现，见文件头）。
#[test]
fn a_single_changed_byte_is_rejected_and_nothing_is_flashed() {
    let f = fixture("one-byte", None);
    let image = std::fs::read(f.bin()).unwrap_or_else(|e| panic!("读产物：{e}"));
    // 先证明没改之前是通的（否则"被拒"可能只是别的原因）
    let (ok_code, ok_json, ok_out) = f.verify_sig(&f.bin(), &[]);
    assert_eq!(ok_code, 0, "原样应通过：\n{ok_out}");
    assert_eq!(ok_json.bool_at("ok"), Some(true), "{ok_out}");

    // 改动**任意 1 个字节**（取中间那个；产物因此与清单摘要不符）
    let at = image.len() / 2;
    let mut tampered = image.clone();
    tampered[at] ^= 0x01;
    std::fs::write(f.bin(), &tampered).unwrap();
    let uf2 = f.out.join("app.uf2");
    let _ = std::fs::remove_file(&uf2);
    let (code, json, out) = f.verify_sig(&f.bin(), &[]);
    assert_eq!(code, 1, "改一字节必须退出码 1：\n{out}");
    assert_eq!(json.bool_at("ok"), Some(false), "{out}");
    let e = error_of(&json);
    assert_eq!(e.str_at("code"), Some("E9333"), "{out}");
    let msg = e.str_at("message").unwrap_or("");
    assert!(
        msg.contains("app.bin"),
        "错误消息必须**点名**是哪个产物：{out}"
    );
    let detail = e.get("detail").expect("detail");
    assert_eq!(
        detail.str_at("reason"),
        Some("image-digest-mismatch"),
        "{out}"
    );
    assert_eq!(
        detail.str_at("want"),
        Some(zl_pkg::sha256::digest_hex(&image).as_str()),
        "期望摘要必须是**原产物**的摘要：{out}"
    );
    assert_eq!(
        detail.str_at("got"),
        Some(zl_pkg::sha256::digest_hex(&tampered).as_str()),
        "实际摘要必须是**改过之后**的摘要：{out}"
    );
    assert!(
        !uf2.exists(),
        "动手之前就该被拒 ⇒ 后端一步都不许跑（不许产出 {}）",
        uf2.display()
    );
    let steps = json.get("steps").and_then(|s| s.arr_at("steps"));
    let _ = steps;
    let steps_empty = matches!(json.get("steps"), Some(Json::Arr(v)) if v.is_empty());
    assert!(steps_empty, "被拒时不该有任何后端步骤：{out}");

    // ── 读回被改：产物恢复原样，但读回来的字节是改过的 ──
    std::fs::write(f.bin(), &image).unwrap();
    let rb = f.out.join("readback.bin");
    std::fs::write(&rb, &tampered).unwrap();
    let (code, json, out) = f.verify_sig(
        &f.bin(),
        &["--readback".to_string(), rb.display().to_string()],
    );
    assert_eq!(code, 1, "读回不符必须退出码 1：\n{out}");
    let e = error_of(&json);
    assert_eq!(e.str_at("code"), Some("E9333"), "{out}");
    assert_eq!(
        e.get("detail").unwrap().str_at("reason"),
        Some("readback-digest-mismatch"),
        "读回这条要有自己的稳定判据：{out}"
    );
    assert_eq!(
        json.get("result").unwrap().str_at("readbackSha256"),
        Some(zl_pkg::sha256::digest_hex(&tampered).as_str()),
        "报告里的读回摘要要是**实测**值：{out}"
    );
}

/// ② 正确产物 ⇒ 通过；报告如实（验了什么、没验什么、这一层不是身份认证）。
#[test]
fn a_correct_artifact_passes_and_the_report_is_honest() {
    let f = fixture("pass", None);
    let image = read(&f.bin());
    let rb = f.out.join("readback.bin");
    std::fs::write(&rb, &image).unwrap();
    let (code, json, out) = f.verify_sig(
        &f.bin(),
        &[
            "--readback".to_string(),
            rb.display().to_string(),
            "--min-version".to_string(),
            "1".to_string(),
        ],
    );
    assert_eq!(code, 0, "正确产物应通过：\n{out}");
    assert_eq!(json.bool_at("ok"), Some(true), "{out}");
    let r = json.get("result").expect("result");
    for (k, v) in [
        ("sigVerified", Some(true)),
        ("readbackChecked", Some(true)),
        ("readbackMatches", Some(true)),
        ("downgradeChecked", Some(true)),
    ] {
        assert_eq!(r.bool_at(k), v, "`{k}` 应为 {v:?}：{out}");
    }
    assert_eq!(r.int_at("version"), Some(1), "{out}");
    assert_eq!(r.int_at("minVersion"), Some(1), "{out}");
    assert_eq!(r.str_at("signer"), Some("zhul-r11-test"), "{out}");
    assert_eq!(
        r.str_at("sigAlgorithm"),
        Some("hmac-sha256"),
        "算法名要写进报告（换算法只换这一处取值）：{out}"
    );
    assert_eq!(
        r.str_at("imageSha256"),
        Some(zl_pkg::sha256::digest_hex(&image).as_str()),
        "{out}"
    );
    assert_eq!(r.int_at("imageBytes"), Some(image.len() as i64), "{out}");
    assert_eq!(
        r.str_at("manifestPath"),
        Some(f.manifest().to_str().unwrap()),
        "报告要点名清单与签名块的路径：{out}"
    );
    assert_eq!(
        r.str_at("sigPath"),
        Some(f.sig().to_str().unwrap()),
        "{out}"
    );
    // 诚实边界必须出现在**报告**里（不能只写在文档里）
    let note = r.str_at("sigNote").unwrap_or("");
    assert!(
        note.contains("不是") && note.contains("待决策"),
        "报告必须写明这一层不是不可伪造的发布者身份：{out}"
    );

    // **没给 `--readback` 时不许假装读过**：如实写 readbackChecked=false + 原因
    let (code, json, out) = f.verify_sig(&f.bin(), &[]);
    assert_eq!(code, 0, "{out}");
    let r = json.get("result").expect("result");
    assert_eq!(r.bool_at("readbackChecked"), Some(false), "{out}");
    assert!(
        r.str_at("readbackNote").unwrap_or("").contains("未实现"),
        "没读回就要说清为什么：{out}"
    );
    assert_eq!(
        r.bool_at("readbackMatches"),
        None,
        "没读回就别报匹配：{out}"
    );
    assert_eq!(r.bool_at("downgradeChecked"), Some(false), "{out}");
    assert!(matches!(r.get("minVersion"), Some(Json::Null)), "{out}");
}

/// ③ 缺清单 / 缺签名块 / 清单缺字段 / 版本回退：**逐条点名、非 panic**（都是合法的 JSON 报告）。
#[test]
fn missing_pieces_and_rollback_are_named_errors() {
    let f = fixture("named", None);
    let image = read(&f.bin());

    // (a) 缺清单 ⇒ E9330，消息里点名清单路径
    let manifest_text = std::fs::read_to_string(f.manifest()).unwrap();
    let sig_text = std::fs::read_to_string(f.sig()).unwrap();
    std::fs::remove_file(f.manifest()).unwrap();
    let (code, json, out) = f.verify_sig(&f.bin(), &[]);
    assert_eq!(code, 1, "缺清单应是退出码 1：\n{out}");
    let e = error_of(&json);
    assert_eq!(e.str_at("code"), Some("E9330"), "{out}");
    assert!(
        e.str_at("message").unwrap_or("").contains("manifest.json"),
        "要点名缺的是哪个文件：{out}"
    );
    assert_eq!(
        e.get("detail").unwrap().str_at("reason"),
        Some("manifest-missing"),
        "{out}"
    );

    // (b) 缺签名块 ⇒ E9332 + signature-missing
    std::fs::write(f.manifest(), &manifest_text).unwrap();
    std::fs::remove_file(f.sig()).unwrap();
    let (code, json, out) = f.verify_sig(&f.bin(), &[]);
    assert_eq!(code, 1, "{out}");
    let e = error_of(&json);
    assert_eq!(e.str_at("code"), Some("E9332"), "{out}");
    assert_eq!(
        e.get("detail").unwrap().str_at("reason"),
        Some("signature-missing"),
        "{out}"
    );
    assert!(
        e.str_at("message").unwrap_or("").contains(".sig"),
        "要点名缺的是签名块：{out}"
    );

    // (c) 清单缺字段（imageSha256）⇒ E9331 + 点名那个字段
    std::fs::write(f.sig(), &sig_text).unwrap();
    let mangled = manifest_text.replace("\"imageSha256\":\"sha256-", "\"imageSha256X\":\"sha256-");
    assert_ne!(mangled, manifest_text, "测试自己得真的改掉字段名");
    std::fs::write(f.manifest(), &mangled).unwrap();
    let (code, json, out) = f.verify_sig(&f.bin(), &[]);
    assert_eq!(code, 1, "{out}");
    let e = error_of(&json);
    assert_eq!(e.str_at("code"), Some("E9331"), "{out}");
    assert_eq!(
        e.get("detail").unwrap().str_at("field"),
        Some("imageSha256"),
        "要点名缺的是哪个字段：{out}"
    );

    // (d) 版本回退 ⇒ E9334（清单版本 1 < 记录版本 2）
    std::fs::write(f.manifest(), &manifest_text).unwrap();
    let (code, json, out) = f.verify_sig(&f.bin(), &["--min-version".to_string(), "2".to_string()]);
    assert_eq!(code, 1, "回退必须被拒：\n{out}");
    let e = error_of(&json);
    assert_eq!(e.str_at("code"), Some("E9334"), "{out}");
    assert_eq!(
        e.get("detail").unwrap().str_at("reason"),
        Some("version-downgrade"),
        "{out}"
    );
    assert!(
        e.str_at("message").unwrap_or("").contains('1'),
        "要点名版本号：{out}"
    );
    // 相同版本是允许的（重烧同一版），不能把"重烧"也拒了
    let (code, _, out) = f.verify_sig(&f.bin(), &["--min-version".to_string(), "1".to_string()]);
    assert_eq!(code, 0, "同版本重烧应允许：\n{out}");
    assert_eq!(read(&f.bin()), image, "整个用例里产物不该被改动");
}

/// ④ **交叉一致**：清单/签名块里的摘要与 `zl_pkg::sha256` 对同一输入的结果相同；
/// `keyId` 与"测试自己从密钥文件算出来的"一致（实现若另写一份哈希，这里会红）。
#[test]
fn manifest_digests_cross_check_with_the_workspace_sha256() {
    let f = fixture("cross", None);
    let image = read(&f.bin());
    let manifest_text = std::fs::read_to_string(f.manifest()).unwrap();
    let sig_text = std::fs::read_to_string(f.sig()).unwrap();
    let manifest: Json = zl_json::parse(&manifest_text).expect("清单是 JSON");

    let got_image = manifest.str_at("imageSha256").expect("imageSha256");
    assert_eq!(
        got_image,
        zl_pkg::sha256::digest_hex(&image),
        "清单里的镜像摘要必须与 zl-pkg 的 SHA-256 对同一份字节的结果一致"
    );
    assert_eq!(manifest.int_at("schemaVersion"), Some(1), "{manifest_text}");
    assert_eq!(manifest.int_at("version"), Some(1), "{manifest_text}");
    assert_eq!(manifest.int_at("imageBytes"), Some(image.len() as i64));
    assert_eq!(manifest.str_at("signer"), Some("zhul-r11-test"));
    assert_eq!(manifest.str_at("sigAlgorithm"), Some("hmac-sha256"));
    assert_eq!(manifest.str_at("artifact"), Some("app.bin"));
    assert!(
        manifest.int_at("timestamp").unwrap_or(0) > 1_600_000_000,
        "时间戳要像 Unix 秒：{manifest_text}"
    );

    // 签名块：manifestSha256 = 清单**原文**的摘要（同一份 SHA-256）
    let mut kv: Vec<(&str, &str)> = Vec::new();
    for line in sig_text.lines().skip(1) {
        if let Some((k, v)) = line.split_once('=') {
            kv.push((k, v));
        }
    }
    let get = |k: &str| kv.iter().find(|(a, _)| *a == k).map(|(_, v)| *v);
    assert_eq!(
        get("manifestSha256"),
        Some(zl_pkg::sha256::digest_hex(manifest_text.as_bytes()).as_str()),
        "签名块里的清单摘要必须对得上清单原文"
    );
    assert_eq!(get("algorithm"), Some("hmac-sha256"));
    assert_eq!(get("signer"), Some("zhul-r11-test"));
    assert_eq!(get("mac").map(str::len), Some(64), "mac 是 32 字节十六进制");

    // keyId：测试自己从密钥文件算（**不复用实现**）
    let key_text = std::fs::read_to_string(&f.key).unwrap();
    let secret_hex = key_text
        .lines()
        .find_map(|l| l.strip_prefix("secret="))
        .expect("密钥文件里有 secret");
    let secret = decode_hex(secret_hex);
    let d = zl_pkg::sha256::digest(&secret);
    let want_id: String = d[..8].iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        get("keyId"),
        Some(want_id.as_str()),
        "keyId 必须是密钥摘要的前 16 位十六进制"
    );
    // 改了密钥 ⇒ 校验必须失败（同一份清单 + 另一把密钥）
    let other = write_ephemeral_key("cross-other", "zhul-r11-test");
    let args = {
        let mut a = f.flash_args(&f.bin());
        a.push("--verify-sig".to_string());
        a.push("--sig-key".to_string());
        a.push(other.display().to_string());
        a
    };
    let (code, json, out) = run_json(&f.dir, &f.home, &args);
    assert_eq!(code, 1, "换密钥必须被拒：\n{out}");
    let e = error_of(&json);
    assert_eq!(e.str_at("code"), Some("E9332"), "{out}");
    assert!(
        matches!(
            e.get("detail").unwrap().str_at("reason"),
            Some("mac-mismatch") | Some("key-id-mismatch")
        ),
        "要点明「密钥摘要对不上」：{out}"
    );
    let _ = std::fs::remove_file(&other);
    let _ = std::fs::remove_file(&f.key);
}

/// ⑤ `--format json` 与 `--format text` **逐项同源**（成功与失败两条路径都验，退出码一致）。
#[test]
fn json_and_text_render_the_same_fields() {
    let f = fixture("same-source", None);
    let image = read(&f.bin());
    let rb = f.out.join("readback.bin");
    std::fs::write(&rb, &image).unwrap();

    let args_extra = vec![
        "--readback".to_string(),
        rb.display().to_string(),
        "--min-version".to_string(),
        "1".to_string(),
    ];
    let (jc, json, jout) = f.verify_sig(&f.bin(), &args_extra);
    let mut targs = f.flash_args(&f.bin());
    targs.push("--verify-sig".to_string());
    targs.push("--sig-key".to_string());
    targs.push(f.key.display().to_string());
    targs.extend(args_extra.iter().cloned());
    let (tc, text) = run_text(&f.dir, &f.home, &targs);
    assert_eq!(jc, 0, "{jout}");
    assert_eq!(jc, tc, "两种格式的退出码必须一样");
    let r = json.get("result").expect("result");
    // JSON 里每个机器可读事实，text 里都要按 `key=value` 出现（同源）
    for k in [
        "sigVerified",
        "sigAlgorithm",
        "signer",
        "keyId",
        "version",
        "imageSha256",
        "imageBytes",
        "manifestPath",
        "sigPath",
        "minVersion",
        "downgradeChecked",
        "readbackChecked",
        "readbackMatches",
        "readbackSha256",
    ] {
        let v = r
            .get(k)
            .unwrap_or_else(|| panic!("JSON 结果里应有 `{k}`：{jout}"));
        let rendered = match v {
            Json::Str(s) => s.clone(),
            Json::Bool(b) => b.to_string(),
            Json::Num(n) => format!("{}", *n as i64),
            Json::Null => "-".to_string(),
            other => other.to_text(),
        };
        assert!(
            text.contains(&format!("{k}={rendered}")),
            "text 里找不到 `{k}={rendered}`（与 JSON 不同源）：\n{text}"
        );
    }
    assert!(text.contains("capability=flash"), "{text}");
    assert!(text.contains("ok=true"), "{text}");

    // 失败路径同样同源：改一字节 ⇒ 两种格式都给 E9333，且退出码都是 1
    let mut tampered = image.clone();
    tampered[0] ^= 0xff;
    std::fs::write(f.bin(), &tampered).unwrap();
    let (jc, json, jout) = f.verify_sig(&f.bin(), &[]);
    let (tc, text) = run_text(&f.dir, &f.home, &f.flash_args(&f.bin()).tap_sig(&f.key));
    assert_eq!(jc, 1, "{jout}");
    assert_eq!(tc, 1, "失败路径的退出码也要一样：\n{text}");
    let e = error_of(&json);
    assert_eq!(e.str_at("code"), Some("E9333"), "{jout}");
    assert!(text.contains("E9333"), "text 里要能看见码与消息：\n{text}");
    assert!(
        text.contains("reason=image-digest-mismatch"),
        "text 里要能看见机器判据：\n{text}"
    );
    // 错误码在 text 里的写法与 `spec/probes.md` §3 的渲染规则一致（`错误：error[码] 消息`）
    assert!(text.contains("error[E9333]"), "{text}");
}

/// 小工具：给一条 `zl flash` 参数补上验签开关（只给上面那条同源用例用）。
trait TapSig {
    fn tap_sig(self, key: &Path) -> Vec<String>;
}

impl TapSig for Vec<String> {
    fn tap_sig(mut self, key: &Path) -> Vec<String> {
        self.push("--verify-sig".to_string());
        self.push("--sig-key".to_string());
        self.push(key.display().to_string());
        self
    }
}

/// ⑥ **私钥不在仓库**（扫描断言）：仓库里没有 `.zlkey`，也没有"密钥头 + secret 行"的文件；
/// 测试自己用的一次性密钥都在系统临时目录（仓库外）。
#[test]
fn private_keys_never_enter_the_repository() {
    let root = workspace_root();
    let key = write_ephemeral_key("scan", "zhul-r11-test");
    assert!(
        key.starts_with(std::env::temp_dir()),
        "测试密钥必须写在系统临时目录：{}",
        key.display()
    );
    assert!(
        !key.starts_with(&root),
        "测试密钥不许落在仓库里：{}",
        key.display()
    );

    // 扫**源码树**（构建产物 `target/`、发布件 `dist/`、生成页 `docs-site/` 不算源码面；
    // 这里如实说明：本断言覆盖的是会被提交的那部分）
    let skip = ["target", "dist", "docs-site", ".git"];
    let mut scanned = 0usize;
    let mut hits: Vec<String> = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                if skip.contains(&name.as_str()) {
                    continue;
                }
                stack.push(p);
                continue;
            }
            scanned += 1;
            if name.ends_with(".zlkey") {
                hits.push(format!("{}（密钥文件后缀）", p.display()));
                continue;
            }
            // 只读小的文本类文件：大二进制跳过（源码树里没有大文件，但别去读 vendor 里的大块）
            let size = e.metadata().map(|m| m.len()).unwrap_or(u64::MAX);
            if size > 512 * 1024 {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&p) else {
                continue;
            };
            if text.contains("ZL-KEY/1")
                && text
                    .lines()
                    .any(|l| is_secret_line(l.trim_start_matches('#').trim()))
            {
                hits.push(format!("{}（含密钥头 + secret 行）", p.display()));
            }
        }
    }
    assert!(
        scanned > 200,
        "扫描面太小了（{scanned} 个文件），断言等于没查"
    );
    assert!(
        hits.is_empty(),
        "仓库里出现了私钥文件（**绝不进仓库/CI/产线**）：\n  {}",
        hits.join("\n  ")
    );
    let _ = std::fs::remove_file(&key);
}

/// `secret=<≥32 字节十六进制>`：真密钥都会长这样；文档里的占位写法（`secret=<64 位十六进制>`）不会命中。
fn is_secret_line(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("secret=") else {
        return false;
    };
    let t = rest.trim();
    t.len() >= 64 && t.len() % 2 == 0 && t.chars().all(|c| c.is_ascii_hexdigit())
}

/// 十六进制解码（**测试自己写**的，故意不复用实现里的 `decode_hex`）。
fn decode_hex(text: &str) -> Vec<u8> {
    assert!(text.len() % 2 == 0, "十六进制长度必须是偶数：{text}");
    (0..text.len() / 2)
        .map(|i| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).expect("十六进制"))
        .collect()
}

/// ⑦ **版本单调**：不写 `--version` 就是"上一次清单 +1"；写一个**更低**的版本 ⇒ 点名拒绝，
/// 而且**不许动**已有的清单/签名块（拒了就不能留下半成品）。
#[test]
fn signing_is_monotonic_and_rollback_is_refused() {
    let f = fixture("monotonic", None);
    let v1_manifest = std::fs::read_to_string(f.manifest()).unwrap();
    let v1_sig = std::fs::read_to_string(f.sig()).unwrap();

    // 第二次签名（不写 --version）⇒ 版本 = 2
    let args: Vec<String> = vec![
        "build".to_string(),
        "--release".to_string(),
        "--target".to_string(),
        "thumbv7m-none-eabi".to_string(),
        "src/main.zl".to_string(),
        "--sign".to_string(),
        f.key.display().to_string(),
    ];
    let (code, out) = run_build(&f.dir, &f.home, &args);
    assert_eq!(code, 0, "{out}");
    let m2: Json = zl_json::parse(&std::fs::read_to_string(f.manifest()).unwrap()).unwrap();
    assert_eq!(m2.int_at("version"), Some(2), "默认要 +1：\n{out}");

    // 第三次：显式写一个更低的版本 ⇒ E9334（点名），且清单/签名块**原样不动**
    let mut bad = args.clone();
    bad.push("--version".to_string());
    bad.push("1".to_string());
    let (code, out) = run_build(&f.dir, &f.home, &bad);
    assert_eq!(code, 1, "回退必须被拒：\n{out}");
    assert!(out.contains("E9334"), "要见到 E9334：\n{out}");
    assert!(out.contains("version-downgrade"), "要见到机器判据：\n{out}");
    assert_ne!(
        std::fs::read_to_string(f.manifest()).unwrap(),
        v1_manifest,
        "前提：第二次签名确实换了清单"
    );
    let after: Json = zl_json::parse(&std::fs::read_to_string(f.manifest()).unwrap()).unwrap();
    assert_eq!(
        after.int_at("version"),
        Some(2),
        "被拒之后清单必须还是上一次的版本 2：\n{out}"
    );
    assert_ne!(
        std::fs::read_to_string(f.sig()).unwrap(),
        v1_sig,
        "第二次签名应换过签名块（版本进了清单，签名块跟着变）"
    );

    // 相同版本允许（重签同一版），不能把重签也拒了
    let mut same = args.clone();
    same.push("--version".to_string());
    same.push("2".to_string());
    let (code, out) = run_build(&f.dir, &f.home, &same);
    assert_eq!(code, 0, "同版本重签应允许：\n{out}");
    // 密钥文件是这次临时生成的：用完删掉（它本来就在仓库外）
    let _ = std::fs::remove_file(&f.key);
}
