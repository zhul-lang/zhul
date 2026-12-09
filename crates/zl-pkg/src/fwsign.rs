//! **固件签名（R11）**：清单 + 签名块 + 校验的**唯一实现**。
//!
//! 三条硬规矩：
//!
//! 1. **签与验同一份代码**：[`sign`] 产出的东西立刻被 [`verify`] 读回来
//!    （`zl build --sign` 自己就这么自检）；两处各写一遍必然漂移。
//! 2. **哈希只有一个来源**：全部走 [`crate::sha256`]（本仓库自己的 FIPS 180-4 实现，
//!    `zl.lock` 与 `zl-link` 的镜像摘要也用它）。这里**不另写一份 SHA-256**。
//! 3. **做不到的点名报错**：拿不准的字段/算法/密钥一律 [`SignFailure`]（带诊断码），
//!    绝不当成"通过"。
//!
//! ## 这一层是什么、不是什么（**必须如实说明**）
//!
//! * **是**：完整性（改一个字节就必须被拒）+ 版本防回退（`version` 不许倒退）。
//! * **不是**："不可伪造的发布者身份"。本层用 `hmac-sha256`（RFC 2104）的**密钥摘要**：
//!   验证方必须**持有同一把密钥**才能验，因此它**不是**非对称签名、**不能**只凭公钥验证、
//!   也**不提供**不可抵赖性。真正的 Ed25519 / 国密 SM2 非对称签名与**目标侧验签**
//!   （R12 的 bootloader）要不要做、要不要为此引入密码学依赖，是**产品决策** ——
//!   见 `spec/probes.md` §6.7「待决策」。算法名写在清单与签名块里（`algorithm`），
//!   换算法只换这一处取值；不认识的算法**点名报错**，绝不静默退化。
//!
//! ## 文件形状（都写在产物**旁边**，见 [`manifest_path_for`] / [`sig_path_for`]）
//!
//! `<产物>.manifest.json`（JSON，一行）：
//!
//! ```text
//! {"artifact":"app.bin","imageBytes":1234,"imageSha256":"sha256-…","schemaVersion":1,
//!  "sigAlgorithm":"hmac-sha256","signer":"…","target":"…","timestamp":1760000000,"version":3}
//! ```
//!
//! `<产物>.sig`（文本，`key=value` 逐行，字段名按字典序）：
//!
//! ```text
//! ZL-SIG/1
//! algorithm=hmac-sha256
//! keyId=0123456789abcdef
//! mac=<64 位十六进制，HMAC-SHA-256(key, 清单原文)>
//! manifestSha256=sha256-<64 位十六进制，清单原文的摘要>
//! signer=…
//! ```
//!
//! 密钥文件（`.zlkey`，**永不进仓库/CI/产线**）：
//!
//! ```text
//! ZL-KEY/1
//! algorithm=hmac-sha256
//! signer=<签名者标识>
//! secret=<64 位十六进制，32 字节；至少 32 字节>
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use zl_json::Json;

use crate::sha256;
use zl_diag::Diagnostic;

/// 清单的 `schemaVersion`（加字段时 +1；去掉/改语义才算破坏性变更）。
pub const MANIFEST_SCHEMA_VERSION: u64 = 1;
/// 签名块的头一行。
pub const SIG_HEADER: &str = "ZL-SIG/1";
/// 密钥文件的头一行。
pub const KEY_HEADER: &str = "ZL-KEY/1";
/// 本层唯一实现的算法名（**非对称签名是待决策项**，见模块头与 `spec/probes.md` §6.7）。
pub const ALGORITHM_HMAC_SHA256: &str = "hmac-sha256";
/// 清单文件的后缀（**追加**在产物名之后，不改扩展名）。
pub const MANIFEST_SUFFIX: &str = ".manifest.json";
/// 签名块的后缀。
pub const SIG_SUFFIX: &str = ".sig";

/// 产物的清单路径（`app.bin` ⇒ `app.bin.manifest.json`）。
pub fn manifest_path_for(image: &Path) -> PathBuf {
    append_suffix(image, MANIFEST_SUFFIX)
}

/// 产物的签名块路径（`app.bin` ⇒ `app.bin.sig`）。
pub fn sig_path_for(image: &Path) -> PathBuf {
    append_suffix(image, SIG_SUFFIX)
}

fn append_suffix(image: &Path, suffix: &str) -> PathBuf {
    let mut s = image.as_os_str().to_os_string();
    s.push(suffix);
    PathBuf::from(s)
}

// ─────────────────────────── 失败（点名）───────────────────────────

/// 签名层的点名失败：**诊断码 + 模板占位符 + 稳定的机器判据**。
///
/// 两个 CLI 面（`zl build --sign` 与 `zl flash --verify-sig`）各自用自己的渲染器
/// 把它变成给人看的一句话，但**码与原因只有这一处定义**。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignFailure {
    /// 诊断码（`spec/diagnostics.json`，E9330..E9335）。
    pub code: &'static str,
    /// 诊断模板的占位符（点名的那些值）。不在模板里的会进报告的 `detail`。
    pub args: Vec<(String, String)>,
    /// 稳定的机器判据（进 `detail.reason`）。
    pub reason: Option<String>,
    /// 补给人看的说明（进 `detail.notes`）。
    pub note: Option<String>,
}

impl SignFailure {
    fn new(code: &'static str) -> SignFailure {
        SignFailure {
            code,
            args: Vec::new(),
            reason: None,
            note: None,
        }
    }

    fn arg(mut self, k: &str, v: impl Into<String>) -> SignFailure {
        self.args.push((k.to_string(), v.into()));
        self
    }

    fn reason(mut self, r: &str) -> SignFailure {
        self.reason = Some(r.to_string());
        self
    }

    fn note(mut self, n: impl Into<String>) -> SignFailure {
        self.note = Some(n.into());
        self
    }

    /// 取某个占位符的值（诊断模板用）。
    pub fn value(&self, key: &str) -> String {
        self.args
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }

    /// 不在诊断模板里的占位符（`detail` 用）。
    pub fn extra<'a>(&'a self, template_keys: &[&str]) -> Vec<(&'a str, &'a str)> {
        self.args
            .iter()
            .filter(|(k, _)| !template_keys.contains(&k.as_str()))
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect()
    }

    /// 变成诊断（**字面码 + 字面占位符名**）。
    ///
    /// 为什么写成字面量：`tools/check-diagnostic-args.py` 按 `Diagnostic::new("E…").arg("k", v)`
    /// 这两种写法取键 —— 写成变量它就看不到，于是"模板里的 {path} 有没有人提供"就查不出来。
    /// 其余占位符（`want` / `got` / `bytes` …）走动态 `arg`：它们不在模板里，
    /// 会被 [`zl_diag::Diagnostic::unused_args`] 原样带进报告的 `detail`。
    pub fn to_diagnostic(&self) -> Diagnostic {
        let d = match self.code {
            "E9330" => Diagnostic::new("E9330").arg("path", self.value("path")),
            "E9331" => Diagnostic::new("E9331").arg("field", self.value("field")),
            "E9332" => Diagnostic::new("E9332").arg("path", self.value("path")),
            "E9333" => Diagnostic::new("E9333").arg("artifact", self.value("artifact")),
            "E9334" => Diagnostic::new("E9334").arg("version", self.value("version")),
            _ => Diagnostic::new("E9335").arg("what", self.value("what")),
        };
        let mut d = d;
        for (k, v) in &self.args {
            d = d.arg(k.as_str(), v.clone());
        }
        if let Some(n) = &self.note {
            d = d.note(n.clone());
        }
        d
    }
}

// ─────────────────────────── 密钥 ───────────────────────────

/// 一把签名密钥（本层是对称密钥摘要用的密钥；**私钥不进仓库**）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignKey {
    /// 算法名（目前只有 `hmac-sha256`）。
    pub algorithm: String,
    /// 签名者标识（写进清单与签名块，供人核对）。
    pub signer: String,
    /// 密钥字节。
    pub secret: Vec<u8>,
    /// 密钥文件路径（错误信息里点名用的）。
    pub path: PathBuf,
}

impl SignKey {
    /// 密钥指纹：密钥摘要摘出的前 16 位十六进制（写进签名块，**不泄露密钥**）。
    pub fn id(&self) -> String {
        let d = sha256::digest(&self.secret);
        let mut s = String::with_capacity(16);
        for b in &d[..8] {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }
}

/// 解析密钥文件（失败点名 `E9335`）。
pub fn parse_key(text: &str, path: &Path) -> Result<SignKey, SignFailure> {
    let mut lines = text.lines();
    let header = lines.next().unwrap_or("").trim();
    if header != KEY_HEADER {
        return Err(SignFailure::new("E9335")
            .arg(
                "what",
                format!("密钥文件 {} 头一行不是 {KEY_HEADER}", path.display()),
            )
            .reason("key-header")
            .note("密钥文件的头一行必须是 `ZL-KEY/1`；这是为了让人一眼看出这是私钥文件"));
    }
    let mut kv: BTreeMap<String, String> = BTreeMap::new();
    for (i, raw) in lines.enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(SignFailure::new("E9335")
                .arg(
                    "what",
                    format!("密钥文件 {} 第 {} 行不是 key=value", path.display(), i + 2),
                )
                .reason("key-syntax"));
        };
        kv.insert(k.trim().to_string(), v.trim().to_string());
    }
    let algorithm = kv.get("algorithm").cloned().ok_or_else(|| {
        SignFailure::new("E9335")
            .arg("what", "密钥文件缺 `algorithm`".to_string())
            .reason("key-field-missing")
    })?;
    if algorithm != ALGORITHM_HMAC_SHA256 {
        // **不静默换算法**：本层只实现了这一种
        return Err(SignFailure::new("E9335")
            .arg(
                "what",
                format!("签名算法 `{algorithm}` 尚未实现（本层只有 {ALGORITHM_HMAC_SHA256}）"),
            )
            .reason("algorithm-unsupported")
            .note(
                "非对称签名（Ed25519 / 国密 SM2）是待决策项：要不要做、要不要为此引入密码学\
                 依赖属于产品决策，本层不擅自引入新依赖",
            ));
    }
    let signer = kv
        .get("signer")
        .filter(|s| !s.is_empty())
        .cloned()
        .ok_or_else(|| {
            SignFailure::new("E9335")
                .arg("what", "密钥文件缺 `signer`（签名者标识）".to_string())
                .reason("key-field-missing")
        })?;
    let secret_hex = kv.get("secret").cloned().ok_or_else(|| {
        SignFailure::new("E9335")
            .arg("what", "密钥文件缺 `secret`".to_string())
            .reason("key-field-missing")
    })?;
    let secret = decode_hex(&secret_hex).ok_or_else(|| {
        SignFailure::new("E9335")
            .arg(
                "what",
                format!("`secret` 不是十六进制（长度 {}）", secret_hex.len()),
            )
            .reason("key-hex")
    })?;
    if secret.len() < 32 {
        return Err(SignFailure::new("E9335")
            .arg(
                "what",
                format!("`secret` 只有 {} 字节，至少要 32 字节", secret.len()),
            )
            .reason("key-too-short")
            .note("短密钥在 HMAC 里虽然可用，但本层宁可点名拒绝，也不要一把弱密钥悄悄签出固件"));
    }
    Ok(SignKey {
        algorithm,
        signer,
        secret,
        path: path.to_path_buf(),
    })
}

/// 读并解析密钥文件（失败点名 `E9335`）。
pub fn load_key(path: &Path) -> Result<SignKey, SignFailure> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        SignFailure::new("E9335")
            .arg(
                "what",
                format!("读密钥文件 {} 失败：{e}", path.display()),
            )
            .reason("key-unreadable")
            .note("私钥文件（`.zlkey`）不该进仓库；用 `--sig-key` 或环境变量 ZL_SIGN_KEY 指一个仓库外的路径")
    })?;
    parse_key(&text, path)
}

// ─────────────────────────── HMAC-SHA-256（RFC 2104）───────────────────────────

/// HMAC-SHA-256：**只用** [`crate::sha256`]（本仓库自己的 SHA-256），不引新依赖。
///
/// 跨实现核对在下面的单测里：RFC 4231 的 Test Case 1 / 2 是**公开标准向量**，
/// 不是"自己跟自己对"。
pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut k = [0u8; BLOCK];
    if key.len() > BLOCK {
        // 超长密钥先摘要（RFC 2104 §2）
        k[..32].copy_from_slice(&sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; BLOCK];
    let mut opad = [0x5cu8; BLOCK];
    for i in 0..BLOCK {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut inner = Vec::with_capacity(BLOCK + msg.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(msg);
    let ih = sha256::digest(&inner);
    let mut outer = Vec::with_capacity(BLOCK + 32);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&ih);
    sha256::digest(&outer)
}

// ─────────────────────────── 清单 ───────────────────────────

/// 固件清单（`<产物>.manifest.json` 的内容）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// 清单 schema 版本。
    pub schema_version: u64,
    /// 产物文件名（人核对用；校验**不**依赖它）。
    pub artifact: String,
    /// 镜像字节数。
    pub image_bytes: u64,
    /// 镜像摘要（`sha256-<64 位十六进制>`；算法来自 [`crate::sha256`]）。
    pub image_sha256: String,
    /// 签名算法（换算法只换这一处取值）。
    pub sig_algorithm: String,
    /// 签名者标识。
    pub signer: String,
    /// 目标档（`host` / 指令集包名）。
    pub target: String,
    /// 时间戳（Unix 秒，UTC）。
    pub timestamp: u64,
    /// 版本号（**默认单调递增**：不写 `--version` 就是上一次清单 +1）。
    pub version: u64,
}

impl Manifest {
    /// 唯一允许的序列化（JSON 一行；字段顺序由 `BTreeMap` 保证稳定 ⇒ 摘要可复现）。
    pub fn to_json_text(&self) -> String {
        let mut out = self.to_json().to_text();
        out.push('\n');
        out
    }

    /// JSON 值。
    pub fn to_json(&self) -> Json {
        Json::obj([
            ("artifact", Json::Str(self.artifact.clone())),
            ("imageBytes", Json::int(self.image_bytes as i64)),
            ("imageSha256", Json::Str(self.image_sha256.clone())),
            ("schemaVersion", Json::int(self.schema_version as i64)),
            ("sigAlgorithm", Json::Str(self.sig_algorithm.clone())),
            ("signer", Json::Str(self.signer.clone())),
            ("target", Json::Str(self.target.clone())),
            ("timestamp", Json::int(self.timestamp as i64)),
            ("version", Json::int(self.version as i64)),
        ])
    }
}

/// 解析清单（缺字段/类型不对/取值不对都点名 `E9331`）。
pub fn parse_manifest(text: &str, path: &Path) -> Result<Manifest, SignFailure> {
    let j = zl_json::parse(text).map_err(|e| {
        SignFailure::new("E9331")
            .arg("field", format!("{}（JSON 解析失败：{e}）", path.display()))
            .reason("manifest-json")
    })?;
    // JSON 根必须是对象（数组/字符串/数字都不认）
    if !matches!(j, Json::Obj(_)) {
        return Err(SignFailure::new("E9331")
            .arg("field", "根（不是 JSON 对象）".to_string())
            .reason("manifest-shape")
            .note(format!("清单 {} 的根必须是 JSON 对象", path.display())));
    }
    let str_field = |name: &str| -> Result<String, SignFailure> {
        j.str_at(name)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .ok_or_else(|| {
                SignFailure::new("E9331")
                    .arg("field", name.to_string())
                    .reason("manifest-field")
                    .note(format!(
                        "清单 {} 里 `{name}` 缺失或不是非空字符串",
                        path.display()
                    ))
            })
    };
    let int_field = |name: &str| -> Result<u64, SignFailure> {
        j.int_at(name)
            .filter(|n| *n >= 0)
            .map(|n| n as u64)
            .ok_or_else(|| {
                SignFailure::new("E9331")
                    .arg("field", name.to_string())
                    .reason("manifest-field")
                    .note(format!(
                        "清单 {} 里 `{name}` 缺失或不是非负整数",
                        path.display()
                    ))
            })
    };
    let schema_version = int_field("schemaVersion")?;
    if schema_version != MANIFEST_SCHEMA_VERSION {
        return Err(SignFailure::new("E9331")
            .arg(
                "field",
                format!("schemaVersion={schema_version}（本实现认 {MANIFEST_SCHEMA_VERSION}）"),
            )
            .reason("manifest-schema-version")
            .note("清单 schemaVersion 不认识就点名拒绝：绝不按老/新版本的猜法读字段"));
    }
    Ok(Manifest {
        schema_version,
        artifact: str_field("artifact")?,
        image_bytes: int_field("imageBytes")?,
        image_sha256: str_field("imageSha256")?,
        sig_algorithm: str_field("sigAlgorithm")?,
        signer: str_field("signer")?,
        target: str_field("target")?,
        timestamp: int_field("timestamp")?,
        version: int_field("version")?,
    })
}

/// 读清单文件（缺文件点名 `E9330`）。
pub fn load_manifest(path: &Path) -> Result<(Manifest, String), SignFailure> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        SignFailure::new("E9330")
            .arg("path", path.display().to_string())
            .reason("manifest-missing")
            .note(format!("读固件清单失败：{e}"))
    })?;
    let m = parse_manifest(&text, path)?;
    Ok((m, text))
}

// ─────────────────────────── 签名块 ───────────────────────────

/// 签名块的字段（`key=value` 逐行，头一行是 [`SIG_HEADER`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SigBlock {
    /// 算法名。
    pub algorithm: String,
    /// 密钥指纹。
    pub key_id: String,
    /// `HMAC-SHA-256(key, 清单原文)` 的十六进制。
    pub mac: String,
    /// 清单原文的摘要（`sha256-<hex>`）。
    pub manifest_sha256: String,
    /// 签名者标识（必须与清单里的一致）。
    pub signer: String,
}

impl SigBlock {
    /// 渲染（字段按名字典序 ⇒ 同一份内容只有一个写法）。
    pub fn to_text(&self) -> String {
        let kv: BTreeMap<&str, &str> = BTreeMap::from([
            ("algorithm", self.algorithm.as_str()),
            ("keyId", self.key_id.as_str()),
            ("mac", self.mac.as_str()),
            ("manifestSha256", self.manifest_sha256.as_str()),
            ("signer", self.signer.as_str()),
        ]);
        let mut out = String::new();
        out.push_str(SIG_HEADER);
        out.push('\n');
        for (k, v) in kv {
            out.push_str(k);
            out.push('=');
            out.push_str(v);
            out.push('\n');
        }
        out
    }
}

/// 解析签名块（失败点名 `E9332` + 稳定的 `reason`）。
pub fn parse_sig(text: &str, path: &Path) -> Result<SigBlock, SignFailure> {
    let bad = |reason: &str, note: String| {
        SignFailure::new("E9332")
            .arg("path", path.display().to_string())
            .reason(reason)
            .note(note)
    };
    let mut lines = text.lines();
    let header = lines.next().unwrap_or("").trim();
    if header != SIG_HEADER {
        return Err(bad(
            "signature-header",
            format!("签名块的头一行必须是 `{SIG_HEADER}`，实际是 `{header}`"),
        ));
    }
    let mut kv: BTreeMap<String, String> = BTreeMap::new();
    for raw in lines {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(bad(
                "signature-syntax",
                format!("签名块里有不是 key=value 的行：`{line}`"),
            ));
        };
        kv.insert(k.trim().to_string(), v.trim().to_string());
    }
    let get = |name: &str| -> Result<String, SignFailure> {
        kv.get(name)
            .filter(|s| !s.is_empty())
            .cloned()
            .ok_or_else(|| bad("signature-field", format!("签名块缺 `{name}`（或用空值）")))
    };
    let algorithm = get("algorithm")?;
    let key_id = get("keyId")?;
    let mac = get("mac")?;
    if decode_hex(&mac).map(|b| b.len()) != Some(32) {
        return Err(bad(
            "signature-mac",
            format!("`mac` 必须是 32 字节（64 位十六进制），实际 `{mac}`"),
        ));
    }
    Ok(SigBlock {
        algorithm,
        key_id,
        mac,
        manifest_sha256: get("manifestSha256")?,
        signer: get("signer")?,
    })
}

/// 读签名块（缺文件点名 `E9332` + `reason=signature-missing`）。
pub fn load_sig(path: &Path) -> Result<SigBlock, SignFailure> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        SignFailure::new("E9332")
            .arg("path", path.display().to_string())
            .reason("signature-missing")
            .note(format!(
                "读签名块失败：{e}；`zl build --sign <私钥>` 会在产物旁同时写清单与签名块"
            ))
    })?;
    parse_sig(&text, path)
}

// ─────────────────────────── 签 ───────────────────────────

/// 签名结果：清单 + 两份文件的原文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    /// 清单（结构化）。
    pub manifest: Manifest,
    /// 清单文件原文（**签的就是这些字节**）。
    pub manifest_text: String,
    /// 签名块原文。
    pub sig_text: String,
}

/// 给镜像签名：产（清单原文, 签名块原文）。
///
/// 输入是**镜像字节**（不是路径）：调用方读进来是什么就签什么，签完立刻用
/// [`verify`] 自检（同一份代码）。
pub fn sign(
    image: &[u8],
    artifact: &str,
    target: &str,
    version: u64,
    timestamp: u64,
    key: &SignKey,
) -> Signature {
    let manifest = Manifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        artifact: artifact.to_string(),
        image_bytes: image.len() as u64,
        image_sha256: sha256::digest_hex(image),
        sig_algorithm: key.algorithm.clone(),
        signer: key.signer.clone(),
        target: target.to_string(),
        timestamp,
        version,
    };
    let manifest_text = manifest.to_json_text();
    let block = SigBlock {
        algorithm: key.algorithm.clone(),
        key_id: key.id(),
        mac: hex_lower(&hmac_sha256(&key.secret, manifest_text.as_bytes())),
        manifest_sha256: sha256::digest_hex(manifest_text.as_bytes()),
        signer: key.signer.clone(),
    };
    Signature {
        manifest,
        manifest_text,
        sig_text: block.to_text(),
    }
}

// ─────────────────────────── 验（**唯一实现**）───────────────────────────

/// 校验通过后的实测事实（全部来自这一次读进来的字节）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    /// 清单。
    pub manifest: Manifest,
    /// 签名块里的密钥指纹。
    pub key_id: String,
    /// 清单原文摘要（实测）。
    pub manifest_sha256: String,
    /// 镜像摘要（实测；下面是 `image` 参数算出来的）。
    pub image_sha256: String,
    /// 镜像字节数（实测）。
    pub image_bytes: u64,
}

/// **校验的唯一实现**：清单 + 签名块 + 镜像字节 + 密钥 ⇒ 通过/点名失败。
///
/// 顺序（每一步失败都点名，第一个失败就返回）：
///
/// 1. 清单解析（`E9331`，缺文件 `E9330`）；
/// 2. 签名块解析（`E9332`，缺文件 `E9332` + `signature-missing`）；
/// 3. 算法一致性（`E9332` + `algorithm-unsupported` / `algorithm-mismatch`）；
/// 4. 清单原文摘要（`E9332` + `manifest-digest-mismatch`）；
/// 5. `mac`（`E9332` + `mac-mismatch`）与密钥指纹（`key-id-mismatch`）、签名者（`signer-mismatch`）；
/// 6. 镜像摘要（`E9333` + `image-digest-mismatch`）—— **改一个字节就死在这里**。
pub fn verify(
    manifest: &Manifest,
    sig_text: &str,
    sig_path: &Path,
    manifest_text: &str,
    image: &[u8],
    key: &SignKey,
) -> Result<Verified, SignFailure> {
    let block = parse_sig(sig_text, sig_path)?;
    if block.algorithm != key.algorithm {
        return Err(SignFailure::new("E9332")
            .arg("path", sig_path.display().to_string())
            .reason("algorithm-mismatch")
            .note(format!(
                "签名块说算法是 `{}`，密钥文件说的是 `{}`",
                block.algorithm, key.algorithm
            )));
    }
    if key.algorithm != ALGORITHM_HMAC_SHA256 {
        return Err(SignFailure::new("E9332")
            .arg("path", sig_path.display().to_string())
            .reason("algorithm-unsupported")
            .note(format!("本层只实现了 `{ALGORITHM_HMAC_SHA256}`")));
    }
    if manifest.sig_algorithm != block.algorithm {
        return Err(SignFailure::new("E9332")
            .arg("path", sig_path.display().to_string())
            .reason("algorithm-mismatch")
            .note(format!(
                "清单说 `{}`，签名块说 `{}`",
                manifest.sig_algorithm, block.algorithm
            )));
    }
    let want_manifest = sha256::digest_hex(manifest_text.as_bytes());
    if block.manifest_sha256 != want_manifest {
        return Err(SignFailure::new("E9332")
            .arg("path", sig_path.display().to_string())
            .reason("manifest-digest-mismatch")
            .arg("want", want_manifest)
            .arg("got", block.manifest_sha256.clone())
            .note("签名块与清单对不上：清单被改过，或者这两份文件不是一次 `--sign` 产出的"));
    }
    let want_mac = hex_lower(&hmac_sha256(&key.secret, manifest_text.as_bytes()));
    if block.mac != want_mac {
        return Err(SignFailure::new("E9332")
            .arg("path", sig_path.display().to_string())
            .reason("mac-mismatch")
            .arg("want", want_mac)
            .arg("got", block.mac.clone())
            .note("密钥摘要对不上：密钥不是签这份清单的那把（或清单被改过）"));
    }
    if block.key_id != key.id() {
        return Err(SignFailure::new("E9332")
            .arg("path", sig_path.display().to_string())
            .reason("key-id-mismatch")
            .arg("want", key.id())
            .arg("got", block.key_id.clone())
            .note("签名块里的密钥指纹与密钥文件对不上"));
    }
    if block.signer != manifest.signer {
        return Err(SignFailure::new("E9332")
            .arg("path", sig_path.display().to_string())
            .reason("signer-mismatch")
            .arg("want", manifest.signer.clone())
            .arg("got", block.signer.clone())
            .note("签名者标识在清单与签名块里不一致"));
    }
    let got_image = sha256::digest_hex(image);
    if got_image != manifest.image_sha256 || manifest.image_bytes != image.len() as u64 {
        return Err(SignFailure::new("E9333")
            .arg("artifact", manifest.artifact.clone())
            .reason("image-digest-mismatch")
            .arg("want", manifest.image_sha256.clone())
            .arg("got", got_image)
            .arg("bytes", image.len().to_string())
            .arg("recordedBytes", manifest.image_bytes.to_string())
            .note("产物与清单里的摘要不符 —— 改一个字节就会走到这里"));
    }
    Ok(Verified {
        manifest: manifest.clone(),
        key_id: block.key_id,
        manifest_sha256: want_manifest,
        image_sha256: got_image,
        image_bytes: image.len() as u64,
    })
}

/// 端到端：读清单 + 签名块 + 产物，然后 [`verify`]。
///
/// 这是两个 CLI 面（`zl build --sign` 自检 / `zl flash --verify-sig`）**共用**的入口。
pub fn verify_image(image_path: &Path, key: &SignKey) -> Result<Verified, SignFailure> {
    let manifest_path = manifest_path_for(image_path);
    let (manifest, manifest_text) = load_manifest(&manifest_path)?;
    let sig_path = sig_path_for(image_path);
    let sig_text = std::fs::read_to_string(&sig_path).map_err(|e| {
        SignFailure::new("E9332")
            .arg("path", sig_path.display().to_string())
            .reason("signature-missing")
            .note(format!("读签名块失败：{e}"))
    })?;
    let image = std::fs::read(image_path).map_err(|e| {
        // 产物读不到是**产物**的问题，不是清单的问题：交给调用方（flash 面报 E9303）
        SignFailure::new("E9333")
            .arg("artifact", image_path.display().to_string())
            .reason("artifact-unreadable")
            .note(format!("读产物失败：{e}"))
    })?;
    verify(&manifest, &sig_text, &sig_path, &manifest_text, &image, key)
}

/// **烧完读回**校验：读回来的字节与清单里的摘要比（与 [`verify`] 同一个判据、同一个码）。
///
/// 单独一个入口是为了让「经探针读回」那条路径**不必重算一遍摘要**：判据只在本文件里。
pub fn verify_readback(verified: &Verified, bytes: &[u8]) -> Result<(), SignFailure> {
    let got = sha256::digest_hex(bytes);
    if got != verified.manifest.image_sha256 || bytes.len() as u64 != verified.manifest.image_bytes
    {
        return Err(SignFailure::new("E9333")
            .arg("artifact", verified.manifest.artifact.clone())
            .arg("source", "readback")
            .arg("want", verified.manifest.image_sha256.clone())
            .arg("got", got)
            .arg("bytes", bytes.len().to_string())
            .arg("recordedBytes", verified.manifest.image_bytes.to_string())
            .reason("readback-digest-mismatch")
            .note(
                "读回来的字节与清单里的摘要不符：烧写没成功、读回地址不对、或产物被改动\
                 —— 三种都拒绝",
            ));
    }
    Ok(())
}

/// 读已有清单的版本号（没有清单 ⇒ `Ok(None)`；坏清单 ⇒ 点名 `E9331`）。
pub fn previous_version(image_path: &Path) -> Result<Option<u64>, SignFailure> {
    let path = manifest_path_for(image_path);
    if !path.exists() {
        return Ok(None);
    }
    let (m, _) = load_manifest(&path)?;
    Ok(Some(m.version))
}

/// **防回退**：新版本低于记录版本 ⇒ 点名拒绝（`E9334`）。
///
/// 用于两处（同一条规矩）：`zl build --sign` 不许签出比上一版更低的版本；
/// `zl flash --verify-sig --min-version R` 不许往记录版本为 `R` 的设备上灌更低的版本。
/// 相同版本**允许**（重签/重烧同一版），只有"更旧"才拒。
pub fn check_no_downgrade(version: u64, recorded: u64) -> Result<(), SignFailure> {
    if version < recorded {
        return Err(SignFailure::new("E9334")
            .arg("version", version.to_string())
            .arg("recorded", recorded.to_string())
            .reason("version-downgrade")
            .note(format!(
                "记录版本：{recorded}（设备侧记录或上一版清单）—— 版本必须单调不退：改不动版本号\
                 就不要签；设备侧的记录由 R12 的 bootloader 负责，本层用 `--min-version` 把记录\
                 版本喂进来"
            )));
    }
    Ok(())
}

// ─────────────────────────── 小工具 ───────────────────────────

/// 字节 → 小写十六进制（本模块内部用；摘要那一律走 `sha256::digest_hex`）。
fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 十六进制 → 字节（**严格**：长度必须是偶数、字符必须是 `0-9a-fA-F`）。
fn decode_hex(text: &str) -> Option<Vec<u8>> {
    let t = text.trim();
    if t.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(t.len() / 2);
    let bytes = t.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let hi = (bytes[i] as char).to_digit(16)?;
        let lo = (bytes[i + 1] as char).to_digit(16)?;
        out.push((hi * 16 + lo) as u8);
        i += 2;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> SignKey {
        SignKey {
            algorithm: ALGORITHM_HMAC_SHA256.to_string(),
            signer: "zhul-test".to_string(),
            secret: decode_hex(&"0b".repeat(32)).unwrap(),
            path: PathBuf::from("<test>"),
        }
    }

    /// **公开标准向量**（RFC 4231 §4，Test Case 1 / 2）：不是"自己跟自己对"。
    #[test]
    fn hmac_matches_rfc4231_vectors() {
        let tc1_key = vec![0x0b_u8; 20];
        assert_eq!(
            hex_lower(&hmac_sha256(&tc1_key, b"Hi There")),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
        assert_eq!(
            hex_lower(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        // 超长密钥（> 64 字节）走先摘要那条分支：RFC 4231 Test Case 6 的 131 个 0xaa
        assert_eq!(
            hex_lower(&hmac_sha256(
                &[0xaa_u8; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            )),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    /// 签名者标识为空/密钥太短：点名 `E9335`，不是 panic。
    #[test]
    fn bad_key_files_are_named_errors() {
        let p = PathBuf::from("k.zlkey");
        let e = parse_key("ZL-KEY/2\n", &p).unwrap_err();
        assert_eq!(e.code, "E9335");
        assert_eq!(e.reason.as_deref(), Some("key-header"));
        let e = parse_key("ZL-KEY/1\nalgorithm=ed25519\nsigner=a\nsecret=00\n", &p).unwrap_err();
        assert_eq!(e.reason.as_deref(), Some("algorithm-unsupported"));
        let e = parse_key(
            &format!(
                "ZL-KEY/1\nalgorithm=hmac-sha256\nsigner=a\nsecret={}\n",
                "0b".repeat(8)
            ),
            &p,
        )
        .unwrap_err();
        assert_eq!(e.reason.as_deref(), Some("key-too-short"));
        let e = parse_key("ZL-KEY/1\nalgorithm=hmac-sha256\nsecret=zz\n", &p).unwrap_err();
        assert_eq!(e.reason.as_deref(), Some("key-field-missing"));
    }

    /// 签 → 验闭环；**改一个字节**必须死在 `E9333`，且报出两个摘要。
    #[test]
    fn one_changed_byte_is_rejected() {
        let k = key();
        let image = b"\x00\x01\x02\x03firmware".to_vec();
        let sig = sign(&image, "app.bin", "host", 3, 1_760_000_000, &k);
        let sp = PathBuf::from("app.bin.sig");
        let ok = verify(
            &sig.manifest,
            &sig.sig_text,
            &sp,
            &sig.manifest_text,
            &image,
            &k,
        )
        .expect("正确产物必须通过");
        assert_eq!(ok.manifest.version, 3);
        assert_eq!(ok.image_sha256, sha256::digest_hex(&image));

        for i in 0..image.len() {
            let mut bad = image.clone();
            bad[i] ^= 0x01;
            let e = verify(
                &sig.manifest,
                &sig.sig_text,
                &sp,
                &sig.manifest_text,
                &bad,
                &k,
            )
            .expect_err("改了字节必须被拒");
            assert_eq!(e.code, "E9333", "第 {i} 个字节");
            assert_eq!(e.reason.as_deref(), Some("image-digest-mismatch"));
            assert_eq!(e.value("got"), sha256::digest_hex(&bad));
        }
    }

    /// 清单被改、签名块被改、换一把密钥：都点名 `E9332`（不 panic、不静默通过）。
    #[test]
    fn tampering_with_manifest_or_sig_is_named() {
        let k = key();
        let image = b"abc".to_vec();
        let sig = sign(&image, "app.bin", "host", 1, 1, &k);
        let sp = PathBuf::from("app.bin.sig");
        // 清单改一个字节
        let mut text = sig.manifest_text.clone();
        let idx = text.find("\"version\":1").unwrap();
        text.replace_range(idx..idx + 11, "\"version\":2");
        let e = verify(&sig.manifest, &sig.sig_text, &sp, &text, &image, &k).unwrap_err();
        assert_eq!(e.code, "E9332");
        assert_eq!(e.reason.as_deref(), Some("manifest-digest-mismatch"));
        // 签名块 mac 改一个字符
        let bad_sig = sig.sig_text.replacen("mac=", "mac=0", 1);
        let e = verify(&sig.manifest, &bad_sig, &sp, &sig.manifest_text, &image, &k).unwrap_err();
        assert!(matches!(
            e.reason.as_deref(),
            Some("signature-mac") | Some("mac-mismatch")
        ));
        // 换一把密钥
        let other = SignKey {
            secret: decode_hex(&"0c".repeat(32)).unwrap(),
            ..key()
        };
        let e = verify(
            &sig.manifest,
            &sig.sig_text,
            &sp,
            &sig.manifest_text,
            &image,
            &other,
        )
        .unwrap_err();
        assert_eq!(e.reason.as_deref(), Some("mac-mismatch"));
    }

    /// 清单字段缺失/非法：逐条 `E9331` + 点名字段（不是 panic）。
    #[test]
    fn missing_manifest_fields_are_named() {
        let p = PathBuf::from("app.bin.manifest.json");
        let e = parse_manifest("{", &p).unwrap_err();
        assert_eq!(e.code, "E9331");
        for field in [
            "schemaVersion",
            "artifact",
            "imageBytes",
            "imageSha256",
            "sigAlgorithm",
            "signer",
            "target",
            "timestamp",
            "version",
        ] {
            // 逐条**摘掉一个字段**，其余原样（不用字符串手术，免得造出非法 JSON）
            let all: [(&str, &str); 9] = [
                ("schemaVersion", "1"),
                ("artifact", "\"a\""),
                ("imageBytes", "1"),
                ("imageSha256", "\"x\""),
                ("sigAlgorithm", "\"hmac-sha256\""),
                ("signer", "\"s\""),
                ("target", "\"t\""),
                ("timestamp", "0"),
                ("version", "1"),
            ];
            let body: Vec<String> = all
                .iter()
                .filter(|(k, _)| *k != field)
                .map(|(k, v)| format!("\"{k}\":{v}"))
                .collect();
            let text = format!("{{{}}}", body.join(","));
            let e = parse_manifest(&text, &p).unwrap_err();
            assert_eq!(e.code, "E9331", "缺 {field} 时报：{e:?}");
            assert_eq!(e.value("field"), field, "字段名要点出来：{e:?}");
        }
        // schemaVersion 不认识
        let e = parse_manifest(
            r#"{"schemaVersion":9,"artifact":"a","imageBytes":1,"imageSha256":"x","sigAlgorithm":"hmac-sha256","signer":"s","target":"t","timestamp":0,"version":1}"#,
            &p,
        )
        .unwrap_err();
        assert_eq!(e.reason.as_deref(), Some("manifest-schema-version"));
    }

    /// 版本回退：点名 `E9334`（相同版本允许，重签同一版）。
    #[test]
    fn downgrade_is_rejected() {
        assert!(check_no_downgrade(3, 3).is_ok());
        assert!(check_no_downgrade(4, 3).is_ok());
        let e = check_no_downgrade(2, 3).unwrap_err();
        assert_eq!(e.code, "E9334");
        assert_eq!(e.value("version"), "2");
        assert_eq!(e.value("recorded"), "3");
    }

    /// 签名块字段缺失：`E9332`（点名 `path` + 稳定 `reason`）。
    #[test]
    fn broken_sig_block_is_named() {
        let p = PathBuf::from("app.bin.sig");
        for text in [
            "ZL-SIG/9\n",
            "ZL-SIG/1\nalgorithm=hmac-sha256\n",
            "ZL-SIG/1\nalgorithm=hmac-sha256\nkeyId=a\nmac=zz\nmanifestSha256=x\nsigner=s\n",
        ] {
            let e = parse_sig(text, &p).unwrap_err();
            assert_eq!(e.code, "E9332", "{text}");
            assert_eq!(e.value("path"), "app.bin.sig");
        }
    }

    /// 路径约定：清单与签名块是**追加**后缀（不改扩展名）。
    #[test]
    fn artifact_sidecar_paths() {
        assert_eq!(
            manifest_path_for(Path::new("target/app.bin")),
            PathBuf::from("target/app.bin.manifest.json")
        );
        assert_eq!(
            sig_path_for(Path::new("target/app.bin")),
            PathBuf::from("target/app.bin.sig")
        );
    }
}
