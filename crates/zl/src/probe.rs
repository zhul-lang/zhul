//! `zl flash` / `zl probe …`：**统一探针命令面**（规范：[`spec/probes.md`](../../../spec/probes.md)）。
//!
//! 三条硬规矩在这里落地：
//!
//! 1. **命令面与后端无关**：`external-tool`（厂商命令行）、`probe-rs`（本机 USB 原生）与
//!    `serial-bootloader`（串口引导，AN3155）走同一批命令、同一份报告结构；换后端只换
//!    `probe.toml` 的一行；
//! 2. **JSON 权威、text 同源**：两种格式都由 [`zl_probe::report::Report`] 渲染；
//! 3. **不支持就点名**：能力缺失 `E9308`、后端不做 `E9320`、设备不在 `E9321`、工具缺失 `E9301`
//!    —— 每条都带 `detail.kind`（脚本按它分支），**绝不静默退化**。
//!
//! 另一条硬规矩沿用原来那条：**动手之前把前置校验全做完**（模板合不合法、产物格式对不对、
//! 地址在不在 Flash 内、工具在不在）。任何一条不满足都**不执行**外部命令。
//! `--dry-run` 只打印计划（原生后端连设备都不打开）。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use zl_diag::Diagnostic;
use zl_pkg::probe::{Artifact, Backend, Probe};
use zl_probe::backend::Implementation;
use zl_probe::native::{self, Action, Params};
use zl_probe::report::{ErrInfo, ErrKind, ProbeRef, Report, Value};
use zl_probe::serial_bootloader::{self, Bootloader};
use zl_probe::uf2;

use crate::ExitCode;

/// 输出格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    /// 权威形式：一行 JSON。
    Json,
    /// 人读形式（与 JSON 同源）。
    Text,
}

impl Format {
    /// 解析 `--format` 的取值。
    fn parse(s: &str) -> Option<Format> {
        match s {
            "json" => Some(Format::Json),
            "text" => Some(Format::Text),
            _ => None,
        }
    }
}

/// 解析后的参数（所有探针命令共用一套）。
#[derive(Debug, Default)]
struct Args {
    positionals: Vec<String>,
    probe: Option<String>,
    chip: Option<String>,
    port: Option<String>,
    serial: Option<String>,
    /// `--family <0x…>`：**显式**给 UF2 的家族号（`spec/probes.md` §6.5）。
    family: Option<u32>,
    addr: Option<u32>,
    len: Option<u32>,
    baud: Option<u32>,
    file: Option<PathBuf>,
    core: Option<usize>,
    /// `--gdb <命令>`：**GDB 客户端**命令（`debug` 能能力用，见 `spec/probes.md` §6.6）。
    ///
    /// 缺省取探针包的 `gdb`，再缺省 `arm-none-eabi-gdb`。给了但不在 `PATH` 里 ⇒ `E9301`。
    gdb: Option<String>,
    /// `--gdb-port <整数>`：GDB server 的**监听端口**（`debug` 能力用）。
    gdb_port: Option<u16>,
    /// `--verify-sig`：**动手之前**验清单/签名块/镜像摘要，**动手之后**验读回（R11）。
    verify_sig: bool,
    /// `--sig-key <密钥文件>`：验签用的密钥（也可用环境变量 `ZL_SIGN_KEY`）。
    sig_key: Option<PathBuf>,
    /// `--min-version <N>`：设备/记录里已有的版本（清单比它旧 ⇒ 点名拒绝）。
    min_version: Option<u64>,
    /// `--readback <文件>`：读回的字节从哪来（**模拟「烧完读回」**；真机读回未实现）。
    readback: Option<PathBuf>,
    /// `--partition-table <bin|auto>`：**连分区表一起烧**（ESP ROM 引导，见 `spec/probes.md` §6.8）。
    ///
    /// `auto` = 按芯片包 `[boot.idf.partition.*]` 打包（`pack_partition_table`，与
    /// `gen_esp32part.py` 逐字节同口径）；其它值 = 一个 `partition-table.bin` 的路径。
    /// 缺省 = **不碰分区表**（出厂表原样保留，现有流程逐字节不变）。
    partition_table: Option<String>,
    /// `--partitions <csv>`：`--partition-table auto` 时换一份自定义表（见 `session::Request`）。
    partitions: Option<String>,
    dry_run: bool,
    help: bool,
}

fn parse_args(args: &[String], fmt: &mut Format) -> Result<Args, String> {
    let mut out = Args::default();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].clone();
        let take = |name: &str, i: &mut usize| -> Result<String, String> {
            *i += 1;
            args.get(*i)
                .cloned()
                .ok_or_else(|| format!("{name} 后面缺少取值"))
        };
        match a.as_str() {
            "--format" => {
                let v = take("--format", &mut i)?;
                *fmt = Format::parse(&v)
                    .ok_or_else(|| format!("--format 只认 json / text，收到 `{v}`"))?;
            }
            "--probe" => out.probe = Some(take("--probe", &mut i)?),
            "--chip" => out.chip = Some(take("--chip", &mut i)?),
            "--port" => out.port = Some(take("--port", &mut i)?),
            "--serial" => out.serial = Some(take("--serial", &mut i)?),
            "--family" => {
                let v = take("--family", &mut i)?;
                out.family = Some(parse_u32_hex("--family", &v)?);
            }
            "--addr" => {
                let v = take("--addr", &mut i)?;
                out.addr = Some(parse_u32_hex("--addr", &v)?);
            }
            "--len" => {
                let v = take("--len", &mut i)?;
                out.len = Some(parse_u32_hex("--len", &v)?);
            }
            "--baud" => {
                let v = take("--baud", &mut i)?;
                out.baud = Some(
                    v.parse::<u32>()
                        .map_err(|_| format!("--baud 需要十进制整数，收到 `{v}`"))?,
                );
            }
            "--file" => out.file = Some(PathBuf::from(take("--file", &mut i)?)),
            "--gdb" => out.gdb = Some(take("--gdb", &mut i)?),
            "--gdb-port" => {
                let v = take("--gdb-port", &mut i)?;
                let n = v
                    .parse::<u16>()
                    .map_err(|_| format!("--gdb-port 需要 1..65535 的十进制整数，收到 `{v}`"))?;
                if n == 0 {
                    return Err("--gdb-port 需要 1..65535 的十进制整数，收到 `0`".to_string());
                }
                out.gdb_port = Some(n);
            }
            "--core" => {
                let v = take("--core", &mut i)?;
                out.core = Some(
                    v.parse::<usize>()
                        .map_err(|_| format!("--core 需要整数，收到 `{v}`"))?,
                );
            }
            "--dry-run" => out.dry_run = true,
            "--verify-sig" => out.verify_sig = true,
            "--sig-key" => out.sig_key = Some(PathBuf::from(take("--sig-key", &mut i)?)),
            "--min-version" => {
                let v = take("--min-version", &mut i)?;
                out.min_version = Some(
                    v.parse::<u64>()
                        .map_err(|_| format!("--min-version 需要非负整数，收到 `{v}`"))?,
                );
            }
            "--readback" => out.readback = Some(PathBuf::from(take("--readback", &mut i)?)),
            "--partition-table" => out.partition_table = Some(take("--partition-table", &mut i)?),
            "--partitions" => out.partitions = Some(take("--partitions", &mut i)?),
            "--help" | "-h" => out.help = true,
            other if other.starts_with("--") => return Err(format!("未知选项 `{other}`")),
            other => out.positionals.push(other.to_string()),
        }
        i += 1;
    }
    Ok(out)
}

// `err` / `diag_usage` / `out_of_flash` / `read_artifact` / `hex_upper` / `parse_u32_hex`
// 的**唯一实现**在 `zl_probe::session`（搬到独立 crate 的协议实现也用同一份）。
use zl_probe::session::{diag_usage, err, hex_upper, parse_u32_hex, read_artifact};

/// 签名层的点名失败 ⇒ 报告里的点名错误。
///
/// **判定与码都不在这里**：全部来自 `zl_pkg::fwsign`（与 `zl build --sign` 同一份实现）；
/// 这里只把 `detail.kind` 与退出码映射上（`spec/probes.md` §7）。
fn sig_err(f: &zl_pkg::fwsign::SignFailure) -> ErrInfo {
    let kind = match f.code {
        // 用法/输入类（退出码 2）
        "E9335" => ErrKind::Usage,
        // 动手之后失败（退出码 1）
        "E9333" | "E9334" => ErrKind::OperationFailed,
        // 清单/签名块/产物类（退出码 1）
        _ => ErrKind::ArtifactMissing,
    };
    let mut e = ErrInfo::from_diagnostic(kind, f.to_diagnostic());
    if let Some(r) = &f.reason {
        e = e.with_detail("reason", Value::str(r.clone()));
    }
    e
}

/// 签名层自己的用法错误（`E9335`，退出码 2）：**点名**，绝不静默忽略选项。
fn sig_usage(what: &str) -> ErrInfo {
    let mut d = Diagnostic::new("E9335").arg("what", what);
    d = d.note(
        "固件签名（R11）的命令面见 spec/probes.md §6.7：`zl build --sign <密钥文件>` 产\
         `<产物>.manifest.json` + `<产物>.sig`；`zl flash <产物> --verify-sig [--sig-key <密钥文件>]\
         [--min-version N] [--readback <文件>]` 校验",
    );
    ErrInfo::from_diagnostic(ErrKind::Usage, d)
}

/// **动手之前**的签名校验（`spec/probes.md` §6.7）：
/// 清单 + 签名块 + 镜像摘要 + 版本，全部走 `zl_pkg::fwsign`（**与 `zl build --sign` 同一份代码**）。
fn signature_precheck(
    cap: &str,
    a: &Args,
    report: &mut Report,
) -> Result<zl_pkg::fwsign::Verified, ErrInfo> {
    if cap != "flash" {
        return Err(sig_usage(&format!(
            "`--verify-sig` 只在 flash 能力上有意义（本次能力是 `{cap}`）"
        )));
    }
    let Some(path) = a.positionals.first().map(PathBuf::from) else {
        return Err(err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some(
                "`--verify-sig` 需要产物：清单与签名块就在产物旁\
                 （`<产物>.manifest.json` / `<产物>.sig`）"
                    .to_string(),
            ),
        ));
    };
    if !path.is_file() {
        return Err(err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some(format!("产物不存在：{}", path.display())),
        ));
    }
    let key_path = a
        .sig_key
        .clone()
        .or_else(|| std::env::var_os("ZL_SIGN_KEY").map(PathBuf::from))
        .ok_or_else(|| {
            // 缺密钥是**稳定的**机器判据（`reason=key-missing`）：脚本按它分支
            sig_usage(
                "`--verify-sig` 需要密钥：给 `--sig-key <密钥文件>`，或设环境变量 `ZL_SIGN_KEY`",
            )
            .with_detail("reason", Value::str("key-missing"))
        })?;
    let key = zl_pkg::fwsign::load_key(&key_path).map_err(|f| sig_err(&f))?;
    let v = zl_pkg::fwsign::verify_image(&path, &key).map_err(|f| sig_err(&f))?;
    // 防回退：设备/记录里的版本（`--min-version`）比清单版本高 ⇒ 点名拒绝
    if let Some(min) = a.min_version {
        zl_pkg::fwsign::check_no_downgrade(v.manifest.version, min).map_err(|f| sig_err(&f))?;
    }
    // 报告里写清**这次真验了什么**（`json` 与 `text` 同源）
    report.set("sigVerified", Value::bool(true));
    report.set("sigAlgorithm", Value::str(v.manifest.sig_algorithm.clone()));
    report.set("signer", Value::str(v.manifest.signer.clone()));
    report.set("keyId", Value::str(v.key_id.clone()));
    report.set("version", Value::int(v.manifest.version as i64));
    report.set("imageSha256", Value::str(v.image_sha256.clone()));
    report.set("imageBytes", Value::int(v.image_bytes as i64));
    report.set("manifestSha256", Value::str(v.manifest_sha256.clone()));
    report.set(
        "manifestPath",
        Value::str(
            zl_pkg::fwsign::manifest_path_for(&path)
                .display()
                .to_string(),
        ),
    );
    report.set(
        "sigPath",
        Value::str(zl_pkg::fwsign::sig_path_for(&path).display().to_string()),
    );
    report.set(
        "minVersion",
        match a.min_version {
            Some(n) => Value::int(n as i64),
            None => Value::Null,
        },
    );
    report.set("downgradeChecked", Value::bool(a.min_version.is_some()));
    // 诚实边界：**必须写在报告里**，不能只在文档里
    report.set(
        "sigNote",
        Value::str(
            "本层是完整性（改一个字节必被拒）+ 版本防回退；**不是**不可伪造的发布者身份 —— \
             它是对称密钥摘要（hmac-sha256），验证方必须持有同一把密钥；非对称签名\
             （Ed25519 / SM2）与目标侧验签是待决策项，见 spec/probes.md §6.7",
        ),
    );
    report.step("verify-signature", true, 0);
    Ok(v)
}

/// **烧完读回**校验（`spec/probes.md` §6.7）。
///
/// 读回的字节从 `--readback <文件>` 来 —— 这是把「经探针把 Flash 读回来」这一步
/// **用文件替换**掉的诚实做法：真机读回**未实现**，所以没给 `--readback` 时报告如实写
/// `readbackChecked=false` + 原因，**绝不假装读过**。
fn signature_readback(a: &Args, v: &zl_pkg::fwsign::Verified, report: &mut Report) {
    if a.dry_run {
        report.set("readbackChecked", Value::bool(false));
        report.set(
            "readbackNote",
            Value::str("`--dry-run`：没有烧，也没有读回 ⇒ 读回校验未做"),
        );
        return;
    }
    let Some(path) = &a.readback else {
        report.set("readbackChecked", Value::bool(false));
        report.set(
            "readbackNote",
            Value::str(
                "没做烧完读回校验：要给读回字节就加 `--readback <文件>`；\
                 经探针读回真机 Flash 的路径**尚未实现**（真机读回也未验证）",
            ),
        );
        return;
    };
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            report.fail(err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[],
                Some(format!("读回文件 {} 读不到：{e}", path.display())),
            ));
            return;
        }
    };
    report.set("readbackPath", Value::str(path.display().to_string()));
    report.set("readbackBytes", Value::int(data.len() as i64));
    report.set(
        "readbackSha256",
        Value::str(zl_pkg::sha256::digest_hex(&data)),
    );
    // 摘要与判据都在 `zl_pkg::fwsign`（**一处**），这里不重算一遍
    if let Err(f) = zl_pkg::fwsign::verify_readback(v, &data) {
        report.fail(sig_err(&f));
        return;
    }
    report.set("readbackChecked", Value::bool(true));
    report.set("readbackMatches", Value::bool(true));
    report.step("verify-readback", true, 0);
}

/// 渲染并给出退出码（**两种格式只有这一处出口**）。
fn emit(report: &Report, fmt: Format) -> ExitCode {
    match fmt {
        Format::Json => print!("{}", report.to_json_text()),
        Format::Text => print!("{}", report.to_text()),
    }
    ExitCode::from(report.exit_code())
}

/// 已经解析出探针时的用法错误（`E9309`）：把点名错误写进报告（**不是** panic，也不另开一条出口）。
fn fail_usage(report: &mut Report, what: &str, fmt: Format) -> ExitCode {
    let e = diag_usage(what, None);
    report.fail(e);
    emit(report, fmt)
}

/// 用法错误（`E9309`，退出码 2）。用法提示走 stderr，不污染 stdout 的 JSON。
fn usage_fail(msg: &str, fmt: Format) -> ExitCode {
    let mut r = Report::new("usage", ProbeRef::none());
    r.fail(diag_usage(msg, None));
    eprintln!("{msg}\n\n{}", crate::USAGE);
    emit(&r, fmt)
}

/// 在 `PATH` 里找一个可执行文件。
fn which(tool: &str) -> Option<PathBuf> {
    if tool.contains('/') {
        let p = PathBuf::from(tool);
        return p.is_file().then_some(p);
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(tool);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

/// 读清单里的 `[flash] probe`（默认探针的**唯一来源**）。
fn manifest_flash_probe(manifest: &Path) -> Option<String> {
    let text = std::fs::read_to_string(manifest).ok()?;
    let toml = zl_pkg::parse_toml(&text).ok()?;
    toml.get("flash")?
        .get("probe")?
        .as_str()
        .map(|s| s.to_string())
}

/// 解析探针包目录。顺序（与依赖解析的优先级一致，见 spec/packages.md §3.1）：
///
/// 1. **当路径**：存在 `probe.toml` 就用它（本地开发/自带包的临时用法）；
/// 2. **当项目依赖**：清单里声明过 → 用与构建相同的解析规则；
/// 3. **当全局包**：`$ZL_HOME/packages/<命名空间>/<名字>/`；内置索引里的包就地物化过去。
fn resolve_probe_dir(manifest: Option<&Path>, value: &str) -> Result<PathBuf, String> {
    let as_path = PathBuf::from(value);
    if as_path.join("probe.toml").is_file() {
        return Ok(as_path);
    }
    if let Some(manifest) = manifest {
        let root = manifest.parent().unwrap_or(Path::new("."));
        let text = std::fs::read_to_string(manifest).map_err(|e| e.to_string())?;
        let m = zl_pkg::parse_manifest(&text).map_err(|e| e.to_string())?;
        if let Some(dep) = m.dep(value)
            && let Some(dir) = zl_pkg::resolve_dep_dir(dep, root, root)
        {
            return Ok(dir);
        }
    }
    if let Some((ns, name)) = value.split_once('/') {
        let home = zl_pkg::zl_home();
        let dir = home.join("packages").join(ns).join(name);
        if dir.join("probe.toml").is_file() {
            return Ok(dir);
        }
        if zl_pkg::builtin::has_builtin(value) {
            zl_pkg::builtin::install_builtin_probes(&home).map_err(|e| e.to_string())?;
            if dir.join("probe.toml").is_file() {
                return Ok(dir);
            }
        }
    }
    Err(format!(
        "找不到探针包 `{value}`（既不是含 probe.toml 的目录，也不在依赖或全局包里）"
    ))
}

pub(crate) use zl_probe::facts::board_flash_of;
use zl_probe::facts::{ChipInfo, chip_of};

// ─────────────────────────── 能力解析 ───────────────────────────

/// 一次动作需要的产物（`None` 表示这个能力不吃产物）。
///
/// `debug` **不在这里**：它吃的是**带符号的 `app.elf`**，提示语与格式判据都不一样
/// （见 [`debug_elf`]）—— 用同一条"先构建真机档再指过来"的话会指向错误的产物。
fn artifact_of(cap: &str, args: &Args) -> Result<Option<PathBuf>, ErrInfo> {
    // **唯一实现**在 `zl_probe::session`（搬到独立 crate 的协议实现也走同一份）。
    zl_probe::session::artifact_path_of(cap, &args.positionals)
}

// ─────────────────────────── 入口 ───────────────────────────

/// `zl flash <产物>`：烧写（顶层 `command` 就是 `flash` 能力的简写）。
pub fn cmd_flash(args: &[String]) -> ExitCode {
    let mut fmt = Format::Text;
    let a = match parse_args(args, &mut fmt) {
        Ok(a) => a,
        Err(e) => return usage_fail(&e, fmt),
    };
    if a.help {
        print!("{}", crate::USAGE);
        return ExitCode::SUCCESS;
    }
    if a.positionals.len() > 1 {
        return usage_fail(&format!("多给了产物路径 `{}`", a.positionals[1]), fmt);
    }
    run_capability("flash", a, fmt)
}

/// `zl probe <能力>`：探针的其它动作（`list` / `info` 是特殊命令）。
pub fn cmd_probe(args: &[String]) -> ExitCode {
    let mut fmt = Format::Text;
    let a = match parse_args(args, &mut fmt) {
        Ok(a) => a,
        Err(e) => return usage_fail(&e, fmt),
    };
    if a.help {
        print!("{}", crate::USAGE);
        return ExitCode::SUCCESS;
    }
    let Some(cap) = a.positionals.first().cloned() else {
        return usage_fail(
            &format!(
                "需要给出能力名（{} / list / info），例如 `zl probe list --format json`",
                zl_pkg::probe::KNOWN_CAPABILITIES.join(" / ")
            ),
            fmt,
        );
    };
    match cap.as_str() {
        "list" => cmd_list(&a, fmt),
        "info" => cmd_info(&a, fmt),
        _ => {
            // `zl probe flash <产物>` / `zl probe verify <产物>`：产物写在**能力名之后**
            // （`spec/probes.md` §2 的命令面就是这两种写法）。这里把能力名从位置参数里摘掉，
            // 让 `run_capability` 只认一种形状（产物在位置 0）—— 否则 `artifact_of` 会把
            // 能力名当成产物路径，报成 `E9303 产物不存在：flash`（实测过的旧行为）。
            let mut a = a;
            if matches!(cap.as_str(), "flash" | "verify" | "debug") {
                // `debug` 的位置参数就是**我们的 ELF**（`zl probe debug app.elf`）：
                // `spec/probes.md` §2 的产物写在能力名之后，这里一并摘掉能力名。
                a.positionals.remove(0);
            }
            run_capability(&cap, a, fmt)
        }
    }
}

/// `zl probe list`：探针包 + 能力矩阵 + `present`（agent 先查这个）。
fn cmd_list(a: &Args, fmt: Format) -> ExitCode {
    let mut r = Report::new("list", ProbeRef::none());
    let home = zl_pkg::zl_home();

    // 内置包先物化（与 `--probe <名字>` 解析走**同一条**机制，不另写一份）
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Err(e) = zl_pkg::builtin::install_builtin_probes(&home) {
        eprintln!("提示：内置探针包物化失败（{e}），下面只列已装好的包");
    }
    for b in zl_pkg::builtin::BUILTIN_PROBES {
        if let Some((ns, name)) = b.name.split_once('/') {
            let d = home.join("packages").join(ns).join(name);
            if d.join("probe.toml").is_file() {
                dirs.push(d);
            }
        }
    }
    // 全局目录里用户自己装的探针包
    let pkgs = home.join("packages");
    if let Ok(nss) = std::fs::read_dir(&pkgs) {
        for ns in nss.flatten() {
            if let Ok(names) = std::fs::read_dir(ns.path()) {
                for n in names.flatten() {
                    let d = n.path();
                    if d.join("probe.toml").is_file() && !dirs.contains(&d) {
                        dirs.push(d);
                    }
                }
            }
        }
    }
    dirs.sort();
    dirs.dedup();

    let mut probes: Vec<Value> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for dir in &dirs {
        match zl_pkg::probe::load_probe(dir) {
            Ok(p) => {
                let (present, serial) = match p.backend {
                    Backend::ExternalTool => (
                        p.tool
                            .as_deref()
                            .map(|t| which(t).is_some())
                            .unwrap_or(false),
                        None,
                    ),
                    Backend::ProbeRs => native::present(&p, a.serial.as_deref()),
                    // 串口引导：**`--port` 给的设备打得开**才算在（spec/probes.md §6.3）；
                    // 串口设备没有序列号可读 ⇒ serial 一律 null（拿不到就是不知道）
                    Backend::SerialBootloader => serial_bootloader::present(a.port.as_deref()),
                    // UF2：产 `.uf2` 不依赖设备与工具 ⇒ 恒为 true；板子在不在看 result.volumes
                    Backend::Uf2 => (true, None),
                    Backend::WchLink => native::present(&p, a.serial.as_deref()),
                    // USB HID（STC8H 板载 USB-ISP）：枚举到 `34BF:1001` 才算在
                    Backend::UsbHid => (zl_probe::stc_usb::present(), None),
                };
                let caps: Vec<Value> = p.capability_names().into_iter().map(Value::str).collect();
                let mut m = BTreeMap::new();
                m.insert("name".to_string(), Value::str(p.name.clone()));
                m.insert("backend".to_string(), Value::str(p.backend.as_str()));
                m.insert("present".to_string(), Value::bool(present));
                m.insert(
                    "serial".to_string(),
                    match &serial {
                        Some(s) => Value::str(s.clone()),
                        None => Value::Null,
                    },
                );
                m.insert("capabilities".to_string(), Value::List(caps));
                if !p.families.is_empty() {
                    m.insert(
                        "families".to_string(),
                        Value::List(p.families.iter().cloned().map(Value::str).collect()),
                    );
                }
                if p.template_ignored {
                    m.insert("ignoredTemplate".to_string(), Value::bool(true));
                }
                m.insert("dir".to_string(), Value::str(dir.display().to_string()));
                names.push(p.name.clone());
                probes.push(Value::Map(m));
            }
            Err(ds) => {
                // 坏包不许静默跳过（否则"列出来的能力"会撒谎）
                let mut m = BTreeMap::new();
                let mut text = String::new();
                for d in &ds {
                    text.push_str(&zl_diag::render_text(
                        std::slice::from_ref(d),
                        &zl_text::SourceMap::new(),
                    ));
                }
                m.insert("dir".to_string(), Value::str(dir.display().to_string()));
                m.insert("error".to_string(), Value::str(text.trim().to_string()));
                probes.push(Value::Map(m));
            }
        }
    }
    r.set("probes", Value::List(probes));
    r.set(
        "devices",
        Value::List(
            native::list_devices()
                .iter()
                .map(|d| Value::str(d.summary()))
                .collect(),
        ),
    );
    r.set("count", Value::int(names.len() as i64));
    // 串口引导的候选口（`--port` 要指一个）——拿不到就是空表，不猜
    r.set(
        "serialPorts",
        Value::List(
            serial_bootloader::ports()
                .into_iter()
                .map(Value::str)
                .collect(),
        ),
    );
    // UF2 的候选盘：按规范的 `INFO_UF2.TXT` 文件认（**不按盘符名字猜**）——没有就是空表
    let volumes = uf2::bootsel_volumes();
    r.set(
        "volumes",
        Value::List(volumes.iter().cloned().map(Value::str).collect()),
    );
    if volumes.is_empty() {
        r.set(
            "volumesNote",
            Value::str(
                "没看到 BOOTSEL 大容量盘（按规范：盘根有 INFO_UF2.TXT 才算 UF2 板子）；\
                 按住 BOOTSEL 插 USB 后重跑本命令",
            ),
        );
    }
    if fmt == Format::Text && names.iter().any(|n| n == "zhul/probe-rs") {
        eprintln!(
            "提示：`zhul/probe-rs` 是本机 USB 原生后端（ST-Link / J-Link / CMSIS-DAP / Black Magic）。"
        );
    }
    emit(&r, fmt)
}

/// `zl probe info <探针>`：一个探针的详情。
fn cmd_info(a: &Args, fmt: Format) -> ExitCode {
    let Some(value) = a.positionals.get(1).cloned() else {
        return usage_fail(
            "`zl probe info` 需要给出探针（包名或含 probe.toml 的目录）",
            fmt,
        );
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let manifest = zl_pkg::find_manifest(&cwd);
    let mut r = Report::new("info", ProbeRef::none());
    let dir = match resolve_probe_dir(manifest.as_deref(), &value) {
        Ok(d) => d,
        Err(e) => {
            r.fail(err(
                ErrKind::ProbePackageNotFound,
                "E9305",
                &[("probe", &value)],
                Some(e),
            ));
            return emit(&r, fmt);
        }
    };
    let p = match zl_pkg::probe::load_probe(&dir) {
        Ok(p) => p,
        Err(ds) => {
            let text: String = ds
                .iter()
                .map(|d| zl_diag::render_text(std::slice::from_ref(d), &zl_text::SourceMap::new()))
                .collect();
            r.fail(err(
                ErrKind::ProbePackageInvalid,
                "E9307",
                &[("probe", &value)],
                Some(text.trim().to_string()),
            ));
            return emit(&r, fmt);
        }
    };
    let (present, serial) = match p.backend {
        Backend::ExternalTool => (
            p.tool
                .as_deref()
                .map(|t| which(t).is_some())
                .unwrap_or(false),
            None,
        ),
        Backend::ProbeRs => native::present(&p, a.serial.as_deref()),
        Backend::SerialBootloader => serial_bootloader::present(a.port.as_deref()),
        // UF2：后端自己永远可用（产文件）；**板子在不在**用 `result.volumes` 单列
        Backend::Uf2 => (true, None),
        Backend::WchLink => native::present(&p, a.serial.as_deref()),
        Backend::UsbHid => (zl_probe::stc_usb::present(), None),
    };
    r.probe = ProbeRef {
        name: p.name.clone(),
        backend: p.backend.as_str().to_string(),
        serial: serial.clone(),
        present,
    };
    r.set(
        "capabilities",
        Value::List(p.capability_names().into_iter().map(Value::str).collect()),
    );
    r.set("artifact", Value::str(p.artifact.as_str()));
    if let Some(t) = &p.tool {
        r.set("tool", Value::str(t.clone()));
        r.set(
            "tool_path",
            match which(t) {
                Some(path) => Value::str(path.display().to_string()),
                None => Value::Null,
            },
        );
    }
    if let Some(i) = &p.interface {
        r.set("interface", Value::str(i.clone()));
    }
    if !p.families.is_empty() {
        r.set(
            "families",
            Value::List(p.families.iter().cloned().map(Value::str).collect()),
        );
    }
    r.set("dir", Value::str(dir.display().to_string()));
    if let Some(n) = &p.notes {
        r.set("notes", Value::str(n.clone()));
    }
    if p.template_ignored {
        // 不静默：包里写了 command，但这个后端不执行它
        r.set("ignoredTemplate", Value::bool(true));
        r.set(
            "ignoredTemplateNote",
            Value::str("该包写了 command/script，但 backend 是原生的：动作由 zl 实现，模板不执行"),
        );
    }
    emit(&r, fmt)
}

// ─────────────────────────── 共用实现 ───────────────────────────

/// 命令面的事实 → [`zl_probe::session::Request`]（搬到独立 crate 的后端读它）。
///
/// 这里**只抄字段、不做判断**：任何一条"这个参数在这个协议下合不合法"的规则都不在
/// `zl` 里（A27 的护栏）。
fn request_of<'a>(cap: &'a str, a: &'a Args, fmt: Format) -> zl_probe::session::Request<'a> {
    zl_probe::session::Request {
        cap,
        positionals: &a.positionals,
        chip: a.chip.as_deref(),
        port: a.port.as_deref(),
        serial: a.serial.as_deref(),
        baud: a.baud,
        addr: a.addr,
        len: a.len,
        partition_table: a.partition_table.as_deref(),
        partitions: a.partitions.as_deref(),
        dry_run: a.dry_run,
        text: fmt == Format::Text,
    }
}

/// 共用实现：`zl flash` 与 `zl probe <能力>` 走同一条路。
///
/// 差别只有"能力名从哪来"与"位置参数怎么解释"；探针解析、能力检查、前置校验、
/// dry-run、执行、渲染**全部共用**（两处实现必然漂移 —— S1 的教训）。
fn run_capability(cap: &str, a: Args, fmt: Format) -> ExitCode {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let manifest = zl_pkg::find_manifest(&cwd);

    // 探针：命令行 > 清单 [flash] probe
    let from_manifest = manifest.as_deref().and_then(manifest_flash_probe);
    let probe_ref = match a.probe.clone().or(from_manifest) {
        Some(v) => v,
        None => {
            let mut r = Report::new(cap, ProbeRef::none());
            r.fail(err(
                ErrKind::ProbePackageNotFound,
                "E9305",
                &[],
                Some(match &manifest {
                    Some(m) => format!("{} 里没有 [flash] probe，也没有给 --probe", m.display()),
                    None => {
                        "当前目录没有 zl.toml，请用 --probe 指明探针（包名或含 probe.toml 的目录）"
                            .to_string()
                    }
                }),
            ));
            return emit(&r, fmt);
        }
    };
    let probe_dir = match resolve_probe_dir(manifest.as_deref(), &probe_ref) {
        Ok(d) => d,
        Err(e) => {
            let mut r = Report::new(cap, ProbeRef::none());
            r.fail(err(
                ErrKind::ProbePackageNotFound,
                "E9305",
                &[("probe", &probe_ref)],
                Some(format!("找不到探针包 `{probe_ref}`：{e}")),
            ));
            return emit(&r, fmt);
        }
    };
    let probe = match zl_pkg::probe::load_probe(&probe_dir) {
        Ok(p) => p,
        Err(ds) => {
            let text: String = ds
                .iter()
                .map(|d| zl_diag::render_text(std::slice::from_ref(d), &zl_text::SourceMap::new()))
                .collect();
            let mut r = Report::new(cap, ProbeRef::none());
            r.fail(err(
                ErrKind::ProbePackageInvalid,
                "E9307",
                &[("probe", &probe_ref)],
                Some(text.trim().to_string()),
            ));
            return emit(&r, fmt);
        }
    };

    let mut report = Report::new(
        cap,
        ProbeRef::new(probe.name.clone(), probe.backend.as_str()),
    );
    if probe.template_ignored {
        // 包的模板被忽略：**不静默**（原生后端的动作由 zl 实现，与包里的 command 无关）
        eprintln!(
            "提示：探针包 `{}` 写了 command/script，但 backend = \"{}\" 的动作由 zl 实现，\
             **模板不执行**（见 spec/probes.md §6.1）。",
            probe.name,
            probe.backend.as_str()
        );
    }

    // 能力：**不存在就点名**（列出它有什么），绝不静默换动作
    let capability = match zl_pkg::probe::capability(&probe, cap) {
        Ok(c) => c.clone(),
        Err(e) => {
            report.fail(
                err(
                    ErrKind::CapabilityNotSupported,
                    "E9308",
                    &[("capability", cap), ("probe", &probe.name)],
                    Some(e),
                )
                .with_detail("want", Value::str(cap))
                .with_detail(
                    "have",
                    Value::List(
                        probe
                            .capability_names()
                            .into_iter()
                            .map(Value::str)
                            .collect(),
                    ),
                ),
            );
            return emit(&report, fmt);
        }
    };

    // `--gdb` / `--gdb-port` 只有 `debug` 用得上（其余能力的工具是包里的 `tool`）：
    // 给别的能力用**点名**（用法错），不静默忽略一个用户明明写了的选项。
    if cap != "debug" {
        if a.gdb.is_some() {
            return fail_usage(
                &mut report,
                &format!(
                    "`--gdb` 只对 `zl probe debug` 有意义（能力 `{cap}` 的工具来自探针包的 `tool`）"
                ),
                fmt,
            );
        }
        if a.gdb_port.is_some() {
            return fail_usage(
                &mut report,
                &format!(
                    "`--gdb-port` 只对 `zl probe debug` 有意义（能力 `{cap}` 不连 GDB server）"
                ),
                fmt,
            );
        }
    }

    // ── 固件签名（R11，`spec/probes.md` §6.7）──
    //
    // **动手之前**：清单 + 签名块 + 镜像摘要 + 版本（防回退）全部验掉；任何一条不满足都
    // **不碰硬件**（与"四条前置校验"同一条规矩）。**动手之后**：如果给了 `--readback`，
    // 再验读回来的字节。判定全部来自 `zl_pkg::fwsign`（与 `zl build --sign` 同一份代码）。
    let mut sig_verified: Option<zl_pkg::fwsign::Verified> = None;
    if a.verify_sig {
        match signature_precheck(cap, &a, &mut report) {
            Ok(v) => sig_verified = Some(v),
            Err(e) => {
                report.fail(e);
                return emit(&report, fmt);
            }
        }
    } else if a.sig_key.is_some() || a.min_version.is_some() || a.readback.is_some() {
        // 离开 `--verify-sig` 这几个选项没有意义：**点名**（用法错），不静默忽略
        return fail_usage(
            &mut report,
            "`--sig-key` / `--min-version` / `--readback` 只在 `--verify-sig` 时才有意义",
            fmt,
        );
    }

    // 后端：`external-tool` 拼命令；其余取值走**后端注册表**（`zl-probe` 的 `backend::builtin()`）：
    // 注册表的键就是 `probe.toml` 的 `backend` / `protocol`，值是实现标签（本机 USB / AN3155 /
    // UF2 / ESP ROM / WCH ISP）。`zl` 这里不再写死"哪个 backend 对应哪段代码"——
    // 加一个后端只需在注册表里加一行，命令面、报告、错误码都不动。
    //
    // 例外只有一条：`debug`（**GDB 联动**，R6）—— 它不是"跑一条命令就完事"，而是
    // 「起后端的长驻 GDB server → 等端口 → 用 gdb 连上去读我们 `app.elf` 的符号」这条流程，
    // 所以它有自己的一条实现（`run_debug`），**但仍然共用同一份 `Report` 与同一套错误码**。
    //
    // 表里没有的组合：**点名** `E9320`（`missing = backend-registry`），绝不回退缺省协议。
    let handler = zl_probe::backend::builtin()
        .resolve(probe.backend.as_str(), probe.protocol.as_str())
        .map(|entry| entry.handler);
    match (probe.backend, handler) {
        (Backend::ExternalTool, _) => {
            let chip = manifest.as_deref().and_then(chip_of);
            if cap == "debug" {
                if let Err(e) = run_debug(
                    &probe,
                    &capability,
                    &a,
                    chip.as_ref(),
                    manifest.as_deref(),
                    &mut report,
                    fmt,
                ) {
                    report.fail(e);
                }
            } else if let Err(e) = run_external(
                &probe,
                &capability,
                cap,
                &a,
                chip.as_ref(),
                &mut report,
                fmt,
            ) {
                report.fail(e);
            }
        }
        (_, Some(Implementation::Native)) => {
            let chip = manifest.as_deref().and_then(chip_of);
            if let Err(e) = run_native(&probe, cap, &a, chip.as_ref(), &mut report, fmt) {
                report.fail(e);
            }
        }
        (_, Some(Implementation::An3155)) => {
            let chip = manifest.as_deref().and_then(chip_of);
            if let Err(e) = run_serial(&probe, cap, &a, chip.as_ref(), &mut report, fmt) {
                report.fail(e);
            }
        }
        (_, Some(Implementation::EspRom)) => {
            // **协议特定的一切都在 `zl-esp-rom` 里**：每型号校验、波特率范围、镜像形状、
            // 会话与逐帧字节账。`zl` 只把命令面的事实（[`req`]）与芯片/板级事实递进去。
            let chip = manifest.as_deref().and_then(chip_of);
            let req = request_of(cap, &a, fmt);
            if let Err(e) =
                zl_probe::esp_rom::run(&req, chip.as_ref(), manifest.as_deref(), &mut report)
            {
                report.fail(e);
            }
        }
        (_, Some(Implementation::WchIsp)) => {
            // 同上：WCH 的每型号校验与会话都在 `zl-wch-isp` 里。
            let chip = manifest.as_deref().and_then(chip_of);
            let req = request_of(cap, &a, fmt);
            if let Err(e) = zl_probe::wch_isp::run(&req, chip.as_ref(), &mut report) {
                report.fail(e);
            }
        }
        (_, Some(Implementation::AvrStk500)) => {
            // AVR 那条线：STK500(v1) 的帧、页计划、范围检查与逐帧字节账都在
            // `zl-probe` 的 `avr_stk500` 里；`zl` 只递命令面与芯片事实。
            let chip = manifest.as_deref().and_then(chip_of);
            let req = request_of(cap, &a, fmt);
            if let Err(e) = zl_probe::avr_stk500::run(&req, chip.as_ref(), &mut report) {
                report.fail(e);
            }
        }
        (_, Some(Implementation::StcIsp)) => {
            // STC 那条线：46 B9 包络、7F 握手、01/05/03/22/02 与逐帧字节账都在 `zl-stc-isp` 里；
            // `zl` 只递命令面与芯片事实（`[boot.stc-isp]`）。
            let chip = manifest.as_deref().and_then(chip_of);
            let req = request_of(cap, &a, fmt);
            if let Err(e) = zl_probe::stc_isp::run(&req, chip.as_ref(), &mut report) {
                report.fail(e);
            }
        }
        (_, Some(Implementation::StcUsb)) => {
            // STC8H 板载 USB-ISP：HID 64 B 报告、`46 B9` 帧、`00/03/32/02/FF` 与逐帧字节账
            // 都在 `zl-stc-usb` 里；`zl` 只递命令面与芯片事实（Flash 范围，可缺省）。
            let chip = manifest.as_deref().and_then(chip_of);
            let req = request_of(cap, &a, fmt);
            if let Err(e) = zl_probe::stc_usb::run(&req, chip.as_ref(), &mut report) {
                report.fail(e);
            }
        }
        (_, Some(Implementation::Uf2)) => {
            let chip = manifest.as_deref().and_then(chip_of);
            if let Err(e) = run_uf2(cap, &a, chip.as_ref(), &mut report, fmt) {
                report.fail(e);
            }
        }
        _ => {
            let d = Diagnostic::new("E9320")
                .arg(
                    "what",
                    format!("{}/{}", probe.backend.as_str(), probe.protocol.as_str()),
                )
                .note(
                    "这个 backend / protocol 组合没有在 `zl-probe` 的后端注册表里登记；\
                     加后端 = 加一个独立 crate + 在 `zl_probe::backend::builtin()` 里登记一行",
                );
            report.fail(
                ErrInfo::from_diagnostic(ErrKind::BackendUnsupported, d)
                    .with_detail("backend", Value::str(probe.backend.as_str()))
                    .with_detail("protocol", Value::str(probe.protocol.as_str()))
                    .with_detail("missing", Value::str("backend-registry")),
            );
        }
    }
    // **动手之后**：烧成功了才验读回（失败的报告不覆盖成"读回通过"）
    if let Some(v) = &sig_verified
        && report.ok()
    {
        signature_readback(&a, v, &mut report);
    }
    emit(&report, fmt)
}

// ─────────────────────── debug：GDB 联动（R6） ───────────────────────

/// GDB server 的监听端口：`--gdb-port` > 包的 `gdb_port` > **按工具名的具名规则**。
///
/// 返回 `(端口, 来源说明)`；来源说明进报告的 `result.gdbPortSource`（**不静默**：
/// 用户要能一眼看出这个端口是命令行给的、包声明的，还是按工具名缺省取的）。
fn gdb_port_of(probe: &Probe, capability: &zl_pkg::probe::Capability, a: &Args) -> (u16, String) {
    if let Some(p) = a.gdb_port {
        return (p, "--gdb-port（命令行给出）".to_string());
    }
    if let Some(p) = probe.gdb_port {
        return (p, format!("探针包 `{}` 的 gdb_port", probe.name));
    }
    let tool = capability
        .tool
        .clone()
        .or_else(|| probe.tool.clone())
        .unwrap_or_default();
    match zl_pkg::probe::gdb_server_default_port(&tool) {
        Some(p) => (
            p,
            format!("按工具名 `{tool}` 取缺省端口（spec/probes.md §6.6）"),
        ),
        None => (
            3333,
            format!("工具名 `{tool}` 没有具名缺省端口 ⇒ 按 GDB 惯例取 3333"),
        ),
    }
}

/// GDB 客户端的候选命令（缺省第一个）。按顺序找一个在 `PATH` 里的 —— 找到就报哪个。
fn which_gdb(want: &str) -> Option<PathBuf> {
    if which(want).is_some() {
        return Some(PathBuf::from(want));
    }
    if want == zl_pkg::probe::DEFAULT_GDB {
        for alt in ["gdb-multiarch", "gdb"] {
            if which(alt).is_some() {
                return Some(PathBuf::from(alt));
            }
        }
    }
    None
}

/// `E9301`：工具不在 `PATH` 里（**点名**，不静默退回"你自己去连"）。
fn tool_missing(tool: &str, who: &str, hint: &str) -> ErrInfo {
    err(
        ErrKind::ToolMissing,
        "E9301",
        &[("tool", tool), ("probe", who)],
        Some(format!("{who}：{hint}")),
    )
    .with_detail("tool", Value::str(tool))
}

/// `E9321`：探针不在（GDB server 起不来 / 端口一直没起来）。
fn hardware_absent(who: &str, note: String, detail: Vec<(&str, Value)>) -> ErrInfo {
    let mut e = err(ErrKind::HardwareAbsent, "E9321", &[], Some(note))
        .with_detail("backend", Value::str("external-tool"))
        .with_detail("probe", Value::str(who));
    for (k, v) in detail {
        e = e.with_detail(k, v);
    }
    e
}

/// 把 `cmd` + `args` 拼成一行可复制的命令行（argv 里带空白就加引号，**不丢字段**）。
fn cmdline(cmd: &str, args: &[String]) -> String {
    let mut out = cmd.to_string();
    for a in args {
        out.push(' ');
        if a.is_empty() || a.chars().any(char::is_whitespace) {
            out.push('"');
            out.push_str(a);
            out.push('"');
        } else {
            out.push_str(a);
        }
    }
    out
}

/// `127.0.0.1:<port>` 上有没有人在听 —— 用来**点名**"端口被占用"。
///
/// 判据是"连得上"（而不是"绑得上"）：GDB server 已经在跑的时候，我们再 bind 会失败，
/// 但那是**正常**的（我们要连它）；真正要挡的是"这个端口被**别的**东西占着"。
fn port_in_use(port: u16) -> bool {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    if std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(200)).is_ok() {
        return true;
    }
    matches!(
        std::net::TcpListener::bind(addr),
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse
    )
}

/// 等 GDB server 把端口监听起来（**只认端口**：server 说"等连接"但没监听不算数）。
///
/// 返回 `Ok(())` 或 `Err(为什么)`；`alive` 用来判断子进程是不是已经退了（退了就是没设备）。
fn wait_for_port(
    port: u16,
    timeout: std::time::Duration,
    alive: &mut dyn FnMut() -> bool,
) -> Result<(), String> {
    let step = std::time::Duration::from_millis(50);
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        if port_in_use(port) {
            return Ok(());
        }
        if !alive() {
            return Err("GDB server 进程已经退出（没有可用的探针/设备）".to_string());
        }
        std::thread::sleep(step);
    }
    Err(format!(
        "等了 {} ms，127.0.0.1:{port} 一直没有被监听",
        timeout.as_millis()
    ))
}

/// 读一小段文本的尾部（行数上限），用来把 GDB server 的原话贴进报告。
fn tail_lines(text: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join(" | ")
}

/// 写 GDB 命令文件（**我们的 ELF 与 `target extended-remote` 都在里面**）。
///
/// 为什么用命令文件而不是 `-ex`：这几行是**契约的一部分**（`result.gdbCommands` 里逐行给出，
/// 断言直接查它们），落成文件也便于用户原样复制到自己的 gdb 会话里。
fn gdb_command_file(host: &str, port: u16, elf: &Path) -> String {
    format!(
        "# 由 `zl probe debug` 生成（spec/probes.md §6.6）：连后端起的 GDB server + 读我们的符号\n\
         set confirm off\n\
         set pagination off\n\
         set print pretty on\n\
         file {elf}\n\
         target extended-remote {host}:{port}\n\
         echo ZL_GDB_CONNECTED\\n\n\
         info files\n\
         info address main\n\
         echo ZL_GDB_SYMBOLS_OK\\n\n\
         -detach\n\
         quit\n",
        elf = elf.display()
    )
}

/// `debug`：把**我们的 `app.elf`（带符号）**与探针后端接起来（R6）。
///
/// 一条硬规矩（`docs/15` §6.8 R6）：**不许只打印一段"你自己去连"**。所以这条路径真的做三件事：
///
/// 1. **起**后端的长驻 GDB server（命令模板来自探针包的 `[probe.capability.debug]`，
///    由 `zl` 拼出来并执行；`{gdb_port}` 换成实际监听端口）；
/// 2. **等**端口真的被监听（只认端口，不认日志里那句"waiting for connection"）；
/// 3. 用 **GDB 客户端**（`--gdb` > 包里的 `gdb` > `arm-none-eabi-gdb`）跑一份命令文件：
///    `file <我们的 ELF>` + `target extended-remote 127.0.0.1:<端口>`，并打印符号标记。
///
/// 动手之前的顺序（一条都不能少，**四种点名报错都在动手之前**）：
/// ① 产物（缺 ⇒ `E9303`，这是 ELF 符号的来源）→ ② GDB server 工具在不在（缺 ⇒ `E9301`）
/// → ③ GDB 客户端在不在（缺 ⇒ `E9301`）→ ④ GDB server 模板能不能渲染（`{port}` 之类 ⇒ `E9302`）
/// → ⑤ 端口被占用 ⇒ `E9309`（**不许悄悄换端口**）→ ⑥ `--dry-run` 到此为止（**不起任何进程**）
/// → ⑦ 起 server（起不来 ⇒ `E9321`）→ ⑧ 等端口 → ⑨ 跑 gdb 读符号。
fn run_debug(
    probe: &Probe,
    capability: &zl_pkg::probe::Capability,
    a: &Args,
    chip: Option<&ChipInfo>,
    manifest: Option<&Path>,
    report: &mut Report,
    fmt: Format,
) -> Result<(), ErrInfo> {
    // ① 产物：**符号的来源**就是我们的 `app.elf`（`zl build` 产出，`.sym` 与它同源）。
    let elf = match a.positionals.first() {
        Some(p) => PathBuf::from(p),
        None => {
            return Err(err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[],
                Some(
                    "`zl probe debug` 需要我们的真机档 ELF（GDB 用它读符号），但没给产物。先构建：\n    \
                     zl build --release --target thumbv7m-none-eabi src/main.zl\n    \
                     zl probe debug target/zl-build/thumbv7m-release-<名字>-main/app.elf --probe <探针>"
                        .to_string(),
                ),
            ));
        }
    };
    if !elf.is_file() {
        return Err(err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some(format!(
                "产物不存在：{}（`zl probe debug` 拿它当符号文件）",
                elf.display()
            )),
        ));
    }
    let ext = elf
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext != "elf" {
        // `debug` 要的是**带符号的 ELF**：给 .bin 就点名（不静默拿它当符号文件）
        return Err(err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[("want", "elf"), ("got", &ext)],
            Some(format!(
                "`debug` 的产物是**带符号的 ELF**（GDB 从它读符号），收到 `.{ext}`（{}）。\
                 用 `zl build … --target <真机档>` 产出的 app.elf",
                elf.display()
            )),
        ));
    }
    report.set("artifact", Value::str(elf.display().to_string()));
    report.set("symbols", Value::str(elf.display().to_string()));
    report.step("check-artifact", true, 0);

    // ② GDB server 工具（**capability 的 tool**，如 st-util / JLinkGDBServer / pyocd）
    let server_tool = capability
        .tool
        .clone()
        .or_else(|| probe.tool.clone())
        .ok_or_else(|| {
            err(
                ErrKind::ProbePackageInvalid,
                "E9307",
                &[("probe", &probe.name)],
                Some("`debug` 能力必须有 tool（GDB server 的可执行名）".to_string()),
            )
        })?;

    // ③ GDB 客户端：`--gdb` > 包里的 `gdb` > `arm-none-eabi-gdb`
    let (gdb_want, gdb_source) = match &a.gdb {
        Some(g) => (g.clone(), "--gdb（命令行给出）".to_string()),
        None => match probe.gdb.first() {
            Some(g) => (g.clone(), format!("探针包 `{}` 的 gdb", probe.name)),
            None => (
                zl_pkg::probe::DEFAULT_GDB.to_string(),
                "缺省（spec/probes.md §6.6）".to_string(),
            ),
        },
    };

    // ④ 端口与地址：`{gdb_port}` = GDB server 的**监听端口**（与 `{port}` 的串口设备不是一回事）
    let (port, port_source) = gdb_port_of(probe, capability, a);
    let host = "127.0.0.1".to_string();
    let (addr, chip_name) = match chip {
        Some(c) => (
            a.addr.unwrap_or(c.origin),
            a.chip.clone().unwrap_or_else(|| c.name.clone()),
        ),
        None => (
            a.addr.unwrap_or(0x0800_0000),
            a.chip.clone().unwrap_or_else(|| "unknown".to_string()),
        ),
    };
    report.target.chip = Some(chip_name.clone());
    report.target.core = chip.and_then(|c| c.cpu.clone());
    report.target.addr = Some(addr);
    report.set("gdbPort", Value::int(port as i64));
    report.set("gdbPortSource", Value::str(port_source.clone()));
    report.set("gdbHost", Value::str(host.clone()));
    report.set("gdb", Value::str(gdb_want.clone()));
    report.set("gdbSource", Value::str(gdb_source));
    report.set("gdbserver", Value::str(server_tool.clone()));

    // 渲染 GDB server 的命令行（**与其它能力同一条模板机制**，不另造一套）
    let mut values: BTreeMap<&str, String> = BTreeMap::new();
    values.insert("artifact", elf.display().to_string());
    values.insert("addr", format!("0x{addr:08X}"));
    values.insert("chip", chip_name.clone());
    values.insert("gdb_port", port.to_string());
    if let Some(p) = &a.port {
        values.insert("port", p.clone());
    }
    let used = {
        let mut u = zl_pkg::probe::placeholders(&capability.command);
        if let Some(s) = &capability.script {
            u.extend(zl_pkg::probe::placeholders(s));
        }
        u
    };
    if used.contains("port") && a.port.is_none() {
        return Err(err(
            ErrKind::TemplateInvalid,
            "E9302",
            &[("probe", &probe.name)],
            Some(format!(
                "探针 `{}` 的 `debug` 模板用了 {{port}}，但没有给 --port",
                probe.name
            )),
        ));
    }
    let rendered = zl_pkg::probe::render(&capability.command, &values)
        .map_err(|e| err(ErrKind::TemplateInvalid, "E9302", &[], Some(e)))?;
    let (server_cmd, server_args) = match rendered.split_first() {
        Some((c, rest)) => (c.clone(), rest.to_vec()),
        None => {
            return Err(err(
                ErrKind::TemplateInvalid,
                "E9302",
                &[("probe", &probe.name)],
                Some(format!(
                    "探针 `{}` 的 `debug` 能力没有 command 模板（GDB server 起不来）",
                    probe.name
                )),
            ));
        }
    };
    if !capability.script.is_none() {
        // 包里给 `debug` 写了 script：**不静默忽略**（现在的联动不需要它）
        eprintln!(
            "提示：`{}` 的 `debug` 能力声明了 script（命令文件），本轮 GDB 联动不执行它 —— \
             server 用 command 起、客户端命令文件由 zl 生成。",
            probe.name
        );
    }

    // 工具在位？两条都**动手之前**查完（缺谁点谁的名）。
    let server_path = match which(&server_cmd) {
        Some(p) => p,
        None if a.dry_run => {
            eprintln!(
                "提示（dry-run）：GDB server `{server_cmd}` 不在 PATH 里；真跑前需要装好它{}",
                probe
                    .notes
                    .as_deref()
                    .map(|n| format!("（{n}）"))
                    .unwrap_or_default()
            );
            PathBuf::from(&server_cmd)
        }
        None => {
            return Err(tool_missing(
                &server_cmd,
                &probe.name,
                &format!(
                    "`debug` 的 GDB server `{server_cmd}` 不在 PATH 里{}",
                    probe
                        .notes
                        .as_deref()
                        .map(|n| format!("；{n}"))
                        .unwrap_or_default()
                ),
            ));
        }
    };
    report.probe.present = server_path.is_file();
    let gdb_path = match which_gdb(&gdb_want) {
        Some(p) => p,
        None if a.dry_run => {
            eprintln!(
                "提示（dry-run）：GDB 客户端 `{gdb_want}` 不在 PATH 里；真跑前需要装好它\
                 （不然拿不到符号，只会打一段「你自己去连」—— 那不是 `zl probe debug` 该做的事）"
            );
            PathBuf::from(&gdb_want)
        }
        None => {
            return Err(tool_missing(
                &gdb_want,
                &probe.name,
                &format!(
                    "`debug` 的 GDB 客户端 `{gdb_want}` 不在 PATH 里（装了它才能读符号；\
                     也可以 --gdb <命令> 换一个，例如 arm-none-eabi-gdb / gdb-multiarch）"
                ),
            ));
        }
    };
    report.set("gdbPath", Value::str(gdb_path.display().to_string()));
    report.step("check-tool", true, 0);

    // ⑤ 端口占用：**点名**（不悄悄换端口、不假装连上了）
    if port_in_use(port) {
        let mut e = diag_usage(
            &format!("127.0.0.1:{port} 已被占用（GDB server 起不来）"),
            Some(
                "要么关掉占着它的进程（可能是上一次没退的 GDB server），\
                 要么换一个：--gdb-port <另一个端口>"
                    .to_string(),
            ),
        );
        e = e.with_detail("port", Value::int(port as i64));
        e = e.with_detail("host", Value::str(host.clone()));
        e = e.with_detail("gdbserver", Value::str(server_tool.clone()));
        return Err(e);
    }
    report.step("check-port", true, 0);

    // 计划（`--dry-run` 与真跑**共用一份**，不许两处各写一套）
    let server_line = cmdline(&server_cmd, &server_args);
    let client_line = cmdline(
        &gdb_path.display().to_string(),
        &["-q".to_string(), "-nx".to_string(), "-batch".to_string()],
    );
    report.set("serverCommand", Value::str(server_line.clone()));
    report.set("plan", Value::str(server_line.clone()));
    report.set(
        "connectCommand",
        Value::str(format!(
            "{}（命令文件：target extended-remote {host}:{port} + file {}）",
            client_line,
            elf.display()
        )),
    );

    // ⑥ `--dry-run`：只打印计划，**不起 GDB server、不跑 gdb**（所以没有硬件也能成功）
    let commands = vec![
        "set confirm off".to_string(),
        "set pagination off".to_string(),
        format!("file {}", elf.display()),
        format!("target extended-remote {host}:{port}"),
        "info files".to_string(),
        "info address main".to_string(),
    ];
    report.set(
        "gdbCommands",
        Value::List(commands.iter().cloned().map(Value::str).collect()),
    );
    if a.dry_run {
        report.set("dryRun", Value::bool(true));
        report.set("backend", Value::str("external-tool"));
        report.step("dry-run", true, 0);
        if fmt == Format::Text {
            println!("将起：{server_line}");
            println!("将连：{client_line} -x <命令文件>");
            for c in &commands {
                println!("  {c}");
            }
        }
        return Ok(());
    }
    let _ = manifest; // 端口/工具都在上面按需解析过了（这条路径不读芯片包的 Flash 范围）

    // ⑦ 起 GDB server（长驻：**不等它退出**，等的是端口）
    let log_path = std::env::temp_dir().join(format!(
        "zl-debug-{}-{}.log",
        std::process::id(),
        probe.name.replace('/', "_")
    ));
    let log = std::fs::File::create(&log_path).map_err(|e| {
        err(
            ErrKind::OperationFailed,
            "E9322",
            &[],
            Some(format!("建日志失败：{e}")),
        )
    })?;
    let log2 = log.try_clone().map_err(|e| {
        err(
            ErrKind::OperationFailed,
            "E9322",
            &[],
            Some(format!("复制日志句柄失败：{e}")),
        )
    })?;
    let t0 = std::time::Instant::now();
    // 用**解析出来的绝对路径**起进程（`server_path`），argv[0] 保留用户看到的命令名 ——
    // 于是报告里的命令行与进程实际拿到的 argv[0] 一致（脚本探针也照常走 shebang）。
    let mut spawn = std::process::Command::new(&server_path);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        spawn.arg0(&server_cmd);
    }
    let mut child = spawn
        .args(&server_args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::from(log2))
        .spawn()
        .map_err(|e| {
            err(
                ErrKind::OperationFailed,
                "E9322",
                &[("what", "debug")],
                Some(format!("无法启动 GDB server `{server_line}`：{e}")),
            )
        })?;
    let pid = child.id();
    // 输出持续往日志里倒（管道写满会**卡住** GDB server，所以必须有人读）
    if let Some(out) = child.stdout.take() {
        let mut sink = log;
        std::thread::spawn(move || {
            use std::io::Read as _;
            let mut buf = [0u8; 4096];
            let mut src = out;
            loop {
                match src.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        use std::io::Write as _;
                        let _ = sink.write_all(&buf[..n]);
                        let _ = sink.flush();
                    }
                }
            }
        });
    }
    report.set("serverPid", Value::int(pid as i64));
    report.set("log", Value::str(log_path.display().to_string()));

    let alive = |c: &mut std::process::Child| -> bool { !matches!(c.try_wait(), Ok(Some(_))) };
    match wait_for_port(port, std::time::Duration::from_millis(12_000), &mut || {
        alive(&mut child)
    }) {
        Ok(()) => {
            report.step("server-listen", true, t0.elapsed().as_millis() as u64);
        }
        Err(why) => {
            report.step("server-listen", false, t0.elapsed().as_millis() as u64);
            let _ = child.kill();
            let _ = child.wait();
            let text = std::fs::read_to_string(&log_path).unwrap_or_default();
            let tail = tail_lines(&text, 3);
            return Err(hardware_absent(
                &probe.name,
                format!(
                    "GDB server 没起来：{why}。命令：{server_line}；日志：{}{}",
                    log_path.display(),
                    if tail.is_empty() {
                        String::new()
                    } else {
                        format!("；它的原话：{tail}")
                    }
                ),
                vec![
                    ("gdbserver", Value::str(server_cmd.clone())),
                    ("serverCommand", Value::str(server_line.clone())),
                    ("log", Value::str(log_path.display().to_string())),
                    ("serverTail", Value::str(tail)),
                ],
            ));
        }
    }

    // ⑧ 客户端的命令文件：**我们的 ELF 与 `target extended-remote` 都在里面**
    let cmd_file = std::env::temp_dir().join(format!(
        "zl-debug-{}-{}.gdb",
        std::process::id(),
        probe.name.replace('/', "_")
    ));
    let script = gdb_command_file(&host, port, &elf);
    std::fs::write(&cmd_file, &script).map_err(|e| {
        err(
            ErrKind::OperationFailed,
            "E9322",
            &[("what", "debug")],
            Some(format!("写 GDB 命令文件 {} 失败：{e}", cmd_file.display())),
        )
    })?;
    report.set("commandFile", Value::str(cmd_file.display().to_string()));
    report.set("gdbScript", Value::str(script.clone()));

    // ⑨ 跑 GDB：连上去 + 读符号（这就是"联动"落到实处的**可执行**那一步）
    let mut client_args: Vec<String> = vec!["-q".into(), "-nx".into(), "-batch".into()];
    client_args.push("-x".into());
    client_args.push(cmd_file.display().to_string());
    let full_client = cmdline(&gdb_path.display().to_string(), &client_args);
    report.set("clientCommand", Value::str(full_client.clone()));
    let t1 = std::time::Instant::now();
    let out = std::process::Command::new(&gdb_path)
        .args(&client_args)
        .output()
        .map_err(|e| {
            err(
                ErrKind::OperationFailed,
                "E9322",
                &[("what", "debug")],
                Some(format!("无法运行 GDB `{full_client}`：{e}")),
            )
        })?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    let combined = format!("{stdout}\n{stderr}");
    report.set(
        "connected",
        Value::bool(combined.contains("ZL_GDB_CONNECTED")),
    );
    report.set(
        "symbolsLoaded",
        Value::bool(combined.contains("ZL_GDB_SYMBOLS_OK")),
    );
    report.set("gdbOutput", Value::str(tail_lines(&combined, 6)));
    report.set(
        "reconnect",
        Value::str(format!(
            "{} {client_line} 再连一次即可（server 仍在 pid {pid} 上监听 {host}:{port}）",
            gdb_path.display()
        )),
    );
    report.set(
        "note",
        Value::str(format!(
            "GDB server 留在后台（pid {pid}，127.0.0.1:{port}，日志 {}）；\
             不需要了就 `kill {pid}`。断点/单步/寄存器也能走统一命令面：\
             `zl probe bp add <地址>` / `zl probe step` / `zl probe regs`（同一份 Report）",
            log_path.display()
        )),
    );

    if !out.status.success() {
        report.step("gdb-client", false, t1.elapsed().as_millis() as u64);
        let _ = child.kill();
        let _ = child.wait();
        return Err(err(
            ErrKind::OperationFailed,
            "E9322",
            &[("what", "debug")],
            Some(format!(
                "GDB 客户端退出码 {}：{}（日志：{}）",
                out.status.code().unwrap_or(-1),
                tail_lines(&combined, 3),
                log_path.display()
            )),
        ));
    }
    report.step("gdb-client", true, t1.elapsed().as_millis() as u64);
    if !combined.contains("ZL_GDB_SYMBOLS_OK") {
        // 连上了但没读到符号：**如实点名**（不假装"完成了联动"）
        report.step("gdb-symbols", false, 0);
        let _ = child.kill();
        let _ = child.wait();
        return Err(err(
            ErrKind::OperationFailed,
            "E9322",
            &[("what", "debug")],
            Some(format!(
                "gdb 连上了 GDB server，但没有读到符号（命令文件：{}）。gdb 原话：{}",
                cmd_file.display(),
                tail_lines(&combined, 3)
            )),
        ));
    }
    report.step("gdb-symbols", true, 0);

    // ⑩ 报告成功：server 留在后台（**明说 pid 与端口**，也明说怎么再来一次）
    report.set("symbolsFile", Value::str(elf.display().to_string()));
    if fmt == Format::Text {
        println!(
            "GDB server 仍在 127.0.0.1:{port} 监听（pid {pid}，日志 {}）；\
             要停它就 `kill {pid}`",
            log_path.display()
        );
        println!(
            "再来一次：{} {client_line} -x {}",
            gdb_path.display(),
            cmd_file.display()
        );
    }
    Ok(())
}

/// `external-tool`：四条前置校验 + 拼命令 + （dry-run / 执行）。
fn run_external(
    probe: &Probe,
    capability: &zl_pkg::probe::Capability,
    cap_name: &str,
    a: &Args,
    chip: Option<&ChipInfo>,
    report: &mut Report,
    fmt: Format,
) -> Result<(), ErrInfo> {
    let cap_tool = capability
        .tool
        .clone()
        .or_else(|| probe.tool.clone())
        .ok_or_else(|| {
            err(
                ErrKind::ProbePackageInvalid,
                "E9307",
                &[("probe", &probe.name)],
                Some("external-tool 后端必须有 tool".to_string()),
            )
        })?;
    let cap_artifact = capability.artifact.unwrap_or(probe.artifact);

    // 模板用到 `{artifact}` 才需要产物（reset / erase / debug 不需要）。
    // **命令与命令文件都要看**：J-Link 的 `{artifact}` 在 script 里，不在 command 里。
    let mut cap_placeholders = zl_pkg::probe::placeholders(&capability.command);
    if let Some(lines) = &capability.script {
        cap_placeholders.extend(zl_pkg::probe::placeholders(lines));
    }
    let uses_artifact = cap_placeholders.contains("artifact");

    // ① 模板占位符：用到 `{port}` 就必须给（**不静默传空**）
    if cap_placeholders.contains("port") && a.port.is_none() {
        return Err(err(
            ErrKind::TemplateInvalid,
            "E9302",
            &[("probe", &probe.name)],
            Some(format!(
                "探针 `{}` 的命令模板用了 {{port}}，但没有给 --port",
                probe.name
            )),
        ));
    }

    // ② 产物：存在 + 格式与探针要求一致
    let artifact = artifact_of(cap_name, a)?.unwrap_or_default();
    if uses_artifact {
        if !artifact.is_file() {
            return Err(err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[],
                Some(format!("产物不存在：{}", artifact.display())),
            ));
        }
        let ext = artifact
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_string();
        if ext != cap_artifact.as_str() {
            return Err(err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[("want", cap_artifact.as_str()), ("got", &ext)],
                Some(format!(
                    "探针 `{}` 的 `{cap_name}` 能力吃 {}，给的是 .{ext}",
                    probe.name,
                    cap_artifact.as_str()
                )),
            ));
        }
    }
    report.step("check-artifact", true, 0);

    // ③ 芯片事实：Flash 范围与型号名（`--chip` 覆盖型号名，范围仍按芯片包）
    let (addr, flash_origin, flash_len, chip_name) = match chip {
        Some(c) => (
            a.addr.unwrap_or(c.origin),
            c.origin,
            c.len,
            a.chip.clone().unwrap_or_else(|| c.name.clone()),
        ),
        None => (
            a.addr.unwrap_or(0x0800_0000),
            0x0800_0000,
            0,
            a.chip.clone().unwrap_or_else(|| "unknown".to_string()),
        ),
    };
    report.target.chip = Some(chip_name.clone());
    report.target.core = chip.and_then(|c| c.cpu.clone());
    report.target.addr = Some(addr);
    if flash_len == 0 {
        // 不静默跳过：把"这条检查没做"说清楚
        eprintln!(
            "提示：没有找到芯片包（清单缺失或依赖里没有 chip.toml），**Flash 范围检查已跳过**；\
             地址按 0x{addr:08X} 处理，需要时用 --addr 指定。"
        );
    }

    // ④ 地址与长度必须落在 Flash 内（bin 才谈得上地址；elf/hex 由工具自己读地址）
    if uses_artifact && cap_artifact == Artifact::Bin && flash_len > 0 {
        let len = std::fs::metadata(&artifact).map(|m| m.len()).unwrap_or(0) as u32;
        report.target.size = Some(len);
        let end = addr.saturating_add(len);
        let flash_end = flash_origin.saturating_add(flash_len);
        if addr < flash_origin || end > flash_end {
            return Err(err(
                ErrKind::ArtifactOutsideFlash,
                "E9304",
                &[
                    ("addr", &format!("0x{addr:08X}")),
                    ("len", &format!("{len} B")),
                    ("origin", &format!("0x{flash_origin:08X}")),
                    ("end", &format!("0x{flash_end:08X}")),
                ],
                Some(format!(
                    "产物 {len} B，从 0x{addr:08X} 起到 0x{end:08X}；芯片 Flash 是 0x{flash_origin:08X}..0x{flash_end:08X}"
                )),
            ));
        }
    }
    report.step("check-range", true, 0);

    // 占位符取值
    let mut values: BTreeMap<&str, String> = BTreeMap::new();
    if uses_artifact {
        values.insert("artifact", artifact.display().to_string());
    }
    values.insert("addr", format!("0x{addr:08X}"));
    values.insert("chip", chip_name.clone());
    if let Some(p) = &a.port {
        values.insert("port", p.clone());
    }
    // `{gdb_port}`：GDB server 的监听端口（**只有 `debug` 会用到**，见 `run_debug` ——
    // 这条路径不渲染 `debug` 模板，插进去只是为了让"模板里有 `{gdb_port}`"不会变成洞）。
    let (gdb_port, _) = gdb_port_of(probe, capability, a);
    values.insert("gdb_port", gdb_port.to_string());

    // ⑤ 工具必须在 PATH 里，且版本满足
    let tool_path = match which(&cap_tool) {
        Some(p) => p,
        // `--dry-run` 的用途正是"在没有工具/没有硬件的机器上验证接线"，
        // 所以它**不因为工具缺失而失败**，只如实说一句。真烧写仍然要求工具在位。
        None if a.dry_run => {
            eprintln!(
                "提示（dry-run）：`{}` 不在 PATH 里；真烧写前需要装好它{}",
                cap_tool,
                probe
                    .notes
                    .as_deref()
                    .map(|n| format!("（{n}）"))
                    .unwrap_or_default()
            );
            PathBuf::from(&cap_tool)
        }
        None => {
            return Err(err(
                ErrKind::ToolMissing,
                "E9301",
                &[("tool", &cap_tool), ("probe", &probe.name)],
                Some(match &probe.notes {
                    Some(n) => format!("装好它再试；探针包备注：{n}"),
                    None => "装好它再试".to_string(),
                }),
            ));
        }
    };
    report.probe.present = which(&cap_tool).is_some();
    if !probe.version_args.is_empty() && !a.dry_run {
        let out = std::process::Command::new(&tool_path)
            .args(&probe.version_args)
            .output();
        let text = out
            .map(|o| {
                format!(
                    "{}{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                )
            })
            .unwrap_or_default();
        // 判据**只有一处**（`zl_pkg::probe::version_ok`）
        if !zl_pkg::probe::version_ok(
            probe.version_expect.as_deref(),
            &probe.version_expect_any,
            &text,
        ) {
            let mut want: Vec<String> = Vec::new();
            if let Some(s) = &probe.version_expect {
                want.push(s.clone());
            }
            want.extend(probe.version_expect_any.iter().cloned());
            let shown = text.trim();
            return Err(err(
                ErrKind::ToolMissing,
                "E9301",
                &[("tool", &cap_tool), ("probe", &probe.name)],
                Some(format!(
                    "`{} {}` 的输出没有命中版本判据（期望出现：{}）；实际输出：`{}`。\
                     工具能用就把 `probe.toml` 的 `version_expect_any` 改成它真正打印的形状\
                     （例如 `v*`），或删掉 `version_args` 不校验版本",
                    cap_tool,
                    probe.version_args.join(" "),
                    want.join(" / "),
                    shown.lines().next().unwrap_or("")
                )),
            ));
        }
    }
    report.step("check-tool", true, 0);

    // 命令文件（能力自己声明了才要）
    let script_path = std::env::temp_dir().join(format!(
        "zl-flash-{}-{}.script",
        std::process::id(),
        probe.name.replace('/', "_")
    ));
    let mut script_text = String::new();
    if let Some(lines) = &capability.script {
        values.insert("script", script_path.display().to_string());
        match zl_pkg::probe::render(lines, &values) {
            Ok(lines) => {
                script_text = lines.join("\n") + "\n";
                if !a.dry_run
                    && let Err(e) = std::fs::write(&script_path, &script_text)
                {
                    return Err(err(
                        ErrKind::TemplateInvalid,
                        "E9302",
                        &[],
                        Some(format!("写命令文件失败：{e}")),
                    ));
                }
            }
            Err(e) => {
                return Err(err(ErrKind::TemplateInvalid, "E9302", &[], Some(e)));
            }
        }
    }

    let rendered = match zl_pkg::probe::render(&capability.command, &values) {
        Ok(v) => v,
        Err(e) => return Err(err(ErrKind::TemplateInvalid, "E9302", &[], Some(e))),
    };
    report.set(
        "command",
        Value::List(rendered.iter().cloned().map(Value::str).collect()),
    );
    if !script_text.is_empty() {
        report.set(
            "script",
            Value::List(script_text.lines().map(Value::str).collect()),
        );
    }

    if a.dry_run {
        report.set("dryRun", Value::bool(true));
        report.step("dry-run", true, 0);
        if fmt == Format::Text {
            let plan = rendered.join(" ");
            println!("将执行：{plan}");
            if !script_text.is_empty() {
                println!("命令文件 {}：", script_path.display());
                for l in script_text.lines() {
                    println!("  {l}");
                }
            }
        }
        return Ok(());
    }

    let t = std::time::Instant::now();
    let status = std::process::Command::new(&rendered[0])
        .args(&rendered[1..])
        .status();
    let _ = std::fs::remove_file(&script_path);
    match status {
        Ok(s) if s.success() => {
            report.step("run-tool", true, t.elapsed().as_millis() as u64);
            if uses_artifact {
                report.set("artifact", Value::str(artifact.display().to_string()));
                report.set(
                    "bytes",
                    Value::int(
                        std::fs::metadata(&artifact)
                            .map(|m| m.len() as i64)
                            .unwrap_or(0),
                    ),
                );
            }
            Ok(())
        }
        Ok(s) => Err(err(
            ErrKind::OperationFailed,
            "E9306",
            &[
                ("tool", &cap_tool),
                ("code", &s.code().unwrap_or(-1).to_string()),
            ],
            None,
        )),
        Err(e) => Err(err(
            ErrKind::OperationFailed,
            "E9306",
            &[("tool", &cap_tool), ("code", "?")],
            Some(format!("无法执行：{e}")),
        )),
    }
}

/// `probe-rs`：本机 USB 原生后端。`--dry-run` **连设备都不打开**。
fn run_native(
    probe: &Probe,
    cap_name: &str,
    a: &Args,
    chip: Option<&ChipInfo>,
    report: &mut Report,
    fmt: Format,
) -> Result<(), ErrInfo> {
    let (present, serial) = native::present(probe, a.serial.as_deref());
    report.probe.present = present;
    report.probe.serial = serial;
    report.target.chip = a.chip.clone().or_else(|| chip.map(|c| c.name.clone()));
    report.target.core = chip.and_then(|c| c.cpu.clone());

    // 没有芯片包时"Flash 范围检查"没做 —— **说清楚**，不静默跳过（与厂商工具后端同一条规矩）
    if chip.is_none() && matches!(cap_name, "flash" | "verify") {
        eprintln!(
            "提示：没有找到芯片包（清单缺失或依赖里没有 chip.toml），**Flash 范围检查已跳过**；\
             地址按 {} 处理，需要时用 --addr 指定。",
            a.addr
                .map(|x| format!("0x{x:08X}"))
                .unwrap_or_else(|| "产物自带的地址".to_string())
        );
    }

    let action = native_action(cap_name, a, chip, report)?;

    if a.dry_run {
        report.set("dryRun", Value::bool(true));
        report.set("backend", Value::str(probe.backend.as_str()));
        report.set(
            "plan",
            Value::str(format!(
                "probe-rs {}（本机 USB 原生后端，不经厂商命令行工具）",
                native_plan(cap_name, a)
            )),
        );
        // **烧完默认 reset+run**（R4 的 UX 收口）：dry-run 也要如实说清"将会把内核放开"，
        // 否则"计划"与"真干的事"又是一处漂移。字段名与真跑的报告一致。
        if cap_name == "flash" {
            report.set("afterFlash", Value::str("reset-run"));
            report.set("leftHalted", Value::bool(false));
        }
        report.step("dry-run", true, 0);
        if fmt == Format::Text {
            println!(
                "将执行：probe-rs {}（本机 USB 原生后端，不经厂商命令行工具）",
                native_plan(cap_name, a)
            );
            if cap_name == "flash" {
                println!(
                    "烧完会自动复位并运行（reset-run）；JSON 里是 result.afterFlash=reset-run / leftHalted=false"
                );
            }
        }
        return Ok(());
    }

    // `--chip` 对 `probe-rs` 是**目标名**（如 `STM32F103C8`），不是包名：包名（含 `/`）
    // 一律不往里传，交给 `probe-rs` 自动识别 —— 把 `st/stm32f103c8t6` 当目标名只会得到
    // 一句莫名其妙的连接失败。
    let target = a.chip.clone().filter(|c| !c.contains('/'));
    let params = Params {
        probe,
        target,
        serial: a.serial.clone(),
        core: a.core.unwrap_or(0),
    };
    native::run(report, &params, &action)
}

// ─────────────────────── 串口引导后端（AN3155，R4） ───────────────────────

/// 串口引导的动作。
///
/// 与 [`Action`]（USB/SWD 原生后端）分开是因为**参数集不同**：串口引导没有调试动作
/// （halt/step/regs/bp 在包的能力表里就没有），但有它自己的 `--port` / `--baud`。
enum SerialAction {
    /// 烧写产物（擦 + 写，**不跳转**）。
    Flash {
        /// 产物路径。
        path: PathBuf,
        /// 写到哪里。
        addr: u32,
        /// 产物字节数。
        size: u32,
    },
    /// 读回逐字节比对。
    Verify {
        /// 产物路径。
        path: PathBuf,
        /// 从哪里读。
        addr: u32,
        /// 产物字节数。
        size: u32,
    },
    /// `Go`：跳到应用基址（对应 `reset` 能力）。
    Reset {
        /// 跳转地址。
        addr: u32,
    },
    /// 整片擦除（**按范围擦未实现**：给 `--addr/--len` 会在 `serial_action` 里点名 `E9320`，
    /// 因为按页擦要页大小这个数据手册事实，芯片包没有、也不猜）。
    Erase,
    /// 读内存。
    Read {
        /// 起始地址。
        addr: u32,
        /// 长度。
        len: u32,
    },
    /// 写内存。
    Write {
        /// 起始地址。
        addr: u32,
        /// 字节。
        bytes: Vec<u8>,
    },
}

/// `E9304`：产物（或范围）与芯片 Flash 对不上 —— 串口引导**不做静默跳过**。
///
/// 判定与措辞的唯一实现在 `zl_probe::session::outside_flash`（与 ESP / WCH 两个
/// 独立 crate 共用一份）。
fn serial_outside_flash(note: String) -> ErrInfo {
    zl_probe::session::outside_flash(note)
}

/// `backend = "serial-bootloader"`：AN3155 串口引导。
///
/// 动手之前的顺序（一条都不能少，也不能调换）：
/// ① `--port` 给了没有（用法错 `E9309`）→ ② 芯片包的引导条件（缺就 `E9320`）
/// → ③ `--baud` 在 AN3155 §2（p.6）的范围内 → ④ Flash 范围（**拿不到就 `E9304`，不跳过**）
/// → ⑤ 动作参数（产物 / 地址 / 长度）→ ⑥ `--dry-run` 到此为止 → ⑦ 才开串口。
fn run_serial(
    _probe: &Probe,
    cap_name: &str,
    a: &Args,
    chip: Option<&ChipInfo>,
    report: &mut Report,
    fmt: Format,
) -> Result<(), ErrInfo> {
    // 串口设备没有序列号可读：`serial` 一律 null（**拿不到就是不知道**，不编）
    report.probe.serial = None;
    report.probe.present = serial_bootloader::present(a.port.as_deref()).0;

    // ① 端口
    let Some(port) = a.port.clone() else {
        return Err(diag_usage(
            "串口引导需要 --port <串口设备>",
            Some(
                "USB-TTL 的设备路径，例如 --port /dev/cu.usbserial-XXXX；\
                 `zl probe list --format json` 的 result.serialPorts 是候选口。\
                 接线与 BOOT 条件见芯片包的 [boot.uart]（AN2606）"
                    .to_string(),
            ),
        ));
    };
    if a.serial.is_some() {
        // 不静默：`--serial` 对串口设备没有意义（选口靠 `--port`）
        eprintln!(
            "提示：串口引导用 `--port` 选串口设备，`--serial` 不适用（串口设备没有序列号）—— 已忽略。"
        );
    }

    // ② 芯片事实：引导条件（**每型号**，AN2606）——拿不到就点名，不套用别的型号
    let Some(chip) = chip else {
        return Err(serial_bootloader::backend_unsupported(
            "没有找到芯片包（当前目录的清单里没有 chip.toml 依赖）：串口引导的**引导条件**\
             （哪条 USART、哪两个引脚、帧格式、BOOT 怎么拉）按 AN2606 是**每型号**事实 —— \
             拿不到就不猜、不套用别的型号；Flash 范围检查也不跳过。先在清单里依赖这颗芯片的包。"
                .to_string(),
            "chip-package",
            "(未知)",
        ));
    };
    report.target.chip = Some(chip.name.clone());
    report.target.core = chip.cpu.clone();
    let Some(boot) = chip.boot.clone().filter(|b| b.is_complete()) else {
        let have = match &chip.boot {
            Some(b) => format!(
                "现有字段：peripheral={:?} rx_pin={:?} tx_pin={:?} activation={:?} frame={:?} source={:?}",
                b.peripheral, b.rx_pin, b.tx_pin, b.activation, b.frame, b.source
            ),
            None => "芯片包里没有 [boot.uart] 段".to_string(),
        };
        return Err(serial_bootloader::backend_unsupported(
            format!(
                "芯片包 `{}` 没有可用的 `[boot.uart]`（ROM 串口引导条件）：{have} —— \
                 ST AN2606 的引导条件是**每型号**事实（USART/引脚/BOOT/帧格式），\
                 本后端拿不到就不猜、不套用别的型号。补齐后再跑。",
                chip.name
            ),
            "boot.uart",
            &chip.name,
        ));
    };
    report.set("chipFactsSource", Value::str(boot.source.clone()));
    if let Some(over) = &a.chip {
        // `--chip` 只是显示名：引导条件来自芯片包，绝不用它去换一套引脚
        report.set("chipOverride", Value::str(over.clone()));
        eprintln!(
            "提示：`--chip {over}` 只作显示；串口引导条件来自芯片包 `{}` 的 [boot.uart]（不套用别的型号）。",
            chip.name
        );
    }
    report.step("check-chip-facts", true, 0);

    // ③ 波特率（AN3155 §2.1/§2.2 p.6：实测 1200…115200；芯片包声明了范围就以它为准）
    let baud = a.baud.unwrap_or(serial_bootloader::DEFAULT_BAUD);
    if !(1200..=115_200).contains(&baud) {
        return Err(diag_usage(
            &format!("--baud {baud} 超出 AN3155 §2（p.6）的实测范围 1200..115200"),
            Some("串口引导的自动波特率检测上下限就是这么宽；USART 引导不认更快的档".to_string()),
        ));
    }
    if boot.baud_min > 0 && boot.baud_max > 0 && !(boot.baud_min..=boot.baud_max).contains(&baud) {
        return Err(diag_usage(
            &format!("--baud {baud} 不在该型号声明的范围内"),
            Some(format!(
                "芯片包 `{}` 的 [boot.uart] 声明 baud_min={} / baud_max={}（来源：{}）",
                chip.name, boot.baud_min, boot.baud_max, boot.source
            )),
        ));
    }

    // ④ Flash 范围：串口引导**不静默跳过**这条检查 —— 拿不到范围就报 E9304
    if chip.len == 0 {
        return Err(serial_outside_flash(format!(
            "芯片包 `{}` 没有 Flash 范围（flash_origin/flash_len）：串口引导**不跳过**范围检查 —— \
             没有范围就无法证明产物落在 Flash 里（不猜容量、不默认 0x08000000..）",
            chip.name
        )));
    }

    // ⑤ 动作与参数校验（产物 / 地址 / 长度）
    let action = serial_action(cap_name, a, chip, report)?;
    report.step("check-range", true, 0);

    // ⑥ `--dry-run`：只打印计划，**连串口都不打开**（与原生后端同一条规矩）
    if a.dry_run {
        let plan = serial_plan(cap_name, &action, &boot, &port, baud);
        report.set("dryRun", Value::bool(true));
        report.set("backend", Value::str("serial-bootloader"));
        report.set("port", Value::str(port.clone()));
        report.set("baud", Value::int(baud as i64));
        report.set("protocol", Value::str("AN3155"));
        report.set("peripheral", Value::str(boot.peripheral.clone()));
        report.set("txPin", Value::str(boot.tx_pin.clone()));
        report.set("rxPin", Value::str(boot.rx_pin.clone()));
        report.set("frame", Value::str(boot.frame.clone()));
        report.set("plan", Value::str(plan.clone()));
        report.step("dry-run", true, 0);
        if fmt == Format::Text {
            println!("将执行：{plan}");
        }
        return Ok(());
    }

    // ⑦ 开串口：打不开就是"探针不在"（`E9321` / `hardware-absent`，退出码 3）
    let t = std::time::Instant::now();
    let link = match serial_bootloader::open_port(&port, baud) {
        Ok(l) => l,
        Err(e) => {
            // 断了的那一步要留在流水里（`spec/probes.md` §8：不假装什么都没发生）
            report.step("open-port", false, t.elapsed().as_millis() as u64);
            return Err(e);
        }
    };
    report.step("open-port", true, t.elapsed().as_millis() as u64);
    report.probe.present = true;
    let mut bl = Bootloader::new(link);
    let expect_id = boot.id;

    // ⑧ 跑动作（协议层每个失败都带 `detail.reason`）
    match action {
        SerialAction::Flash { path, addr, .. } => {
            let data = read_artifact(&path)?;
            let t = std::time::Instant::now();
            let erased = bl.flash_image(addr, &data, expect_id)?;
            report.step("flash", true, t.elapsed().as_millis() as u64);
            report.set("artifact", Value::str(path.display().to_string()));
            report.set("bytes", Value::int(data.len() as i64));
            report.set("addr", Value::str(format!("0x{addr:08X}")));
            report.set("eraseCommand", Value::str(erased));
            report.set(
                "written",
                Value::int(
                    serial_bootloader::write_plan(&data)
                        .iter()
                        .map(|c| c.len() as i64)
                        .sum::<i64>(),
                ),
            );
            // **如实说清**：flash 不跳转（跳转是 `reset`），BOOT0 还拉着的时候板子不会跑 app
            report.set(
                "note",
                Value::str(
                    "flash 只擦写、不跳转：想让板子跑起来就接着 `zl probe reset`（它是 Go）",
                ),
            );
        }
        SerialAction::Verify { path, addr, .. } => {
            let data = read_artifact(&path)?;
            let t = std::time::Instant::now();
            let (mismatches, first) = bl.verify_image(addr, &data, expect_id)?;
            report.step("verify-readback", true, t.elapsed().as_millis() as u64);
            report.set("artifact", Value::str(path.display().to_string()));
            report.set("bytes", Value::int(data.len() as i64));
            report.set("mismatches", Value::int(mismatches as i64));
            if let Some((bad, want, got)) = first {
                report.set(
                    "firstMismatch",
                    Value::str(format!("0x{bad:08X}: want {want:02X}, got {got:02X}")),
                );
                return Err(err(
                    ErrKind::OperationFailed,
                    "E9322",
                    &[("what", "verify")],
                    Some(format!(
                        "读回有 {mismatches} 个字节与产物不一致（首个 0x{bad:08X}：期望 {want:02X}，实际 {got:02X}）"
                    )),
                ));
            }
        }
        SerialAction::Reset { addr } => {
            let t = std::time::Instant::now();
            bl.go(addr)?;
            report.step("go", true, t.elapsed().as_millis() as u64);
            report.set("reset", Value::str("run"));
            report.set("addr", Value::str(format!("0x{addr:08X}")));
        }
        SerialAction::Erase => {
            let t = std::time::Instant::now();
            let which = bl.erase_all()?;
            report.step("erase", true, t.elapsed().as_millis() as u64);
            report.set("erased", Value::str("all"));
            report.set("eraseCommand", Value::str(which));
        }
        SerialAction::Read { addr, len } => {
            let bytes = bl.read_image(addr, len, expect_id)?;
            report.set("addr", Value::str(format!("0x{addr:08X}")));
            report.set("len", Value::int(len as i64));
            report.set("bytes", Value::str(hex_upper(&bytes)));
        }
        SerialAction::Write { addr, bytes } => {
            bl.write_image(addr, &bytes, expect_id)?;
            report.set("addr", Value::str(format!("0x{addr:08X}")));
            report.set("len", Value::int(bytes.len() as i64));
            report.set("verified", Value::bool(true));
        }
    }

    // ⑨ 逐帧字节账（发出去了什么，报告里看得见）
    serial_frames(report, &bl, &port, baud, &boot, expect_id);
    Ok(())
}

// ─────────────────────────── uf2 后端（R5）───────────────────────────

/// `backend = "uf2"`：把固件**打包成 `.uf2`**，交给 RP2040 / RP2350 的 BOOTSEL 大容量盘。
///
/// 这个后端**不与设备通信**（也不开任何外部工具）：跑完拿到一个 `.uf2`，
/// "拖进去"由用户与 ROM 引导完成（见包 README）。因此：
///
/// * `present` **恒为 true**（产文件这件事现在就能做）；**板子在不在**看 `result.volumes`
///   （按规范的 `INFO_UF2.TXT` 认盘，`spec/probes.md` §6.5）；
/// * **familyID 不许猜**（`spec/probes.md` §6.5）：`--chip <型号>` 或清单里的芯片包名
///   必须命中 `zl_probe::uf2::FAMILIES`（每一项都带 pico-sdk 的出处），否则点名 `E9320`；
/// * 输入吃 `.bin` / `.elf`（我们自己的产物）与现成的 `.uf2`（读回来校验）；
///   输出 `app.uf2` 落在**与产物同目录**（与 `.bin` 的基名一致）。
///
/// 动手之前的顺序：① 家族号（缺 ⇒ `E9320`）→ ② 产物存在且非空（`E9303`）
/// → ③ 地址（ELF 用 LMA；bin 用 `--addr` / 芯片包 / pico-sdk 的 XIP 基址，**写清来源**）
/// → ④ Flash 范围（有芯片事实就查，`E9304`；没有就**如实说"没查"**，不静默装作查过）
/// → ⑤ `--dry-run` 到此为止 → ⑥ 才写文件 → ⑦ **读回来逐字节对账**。
fn run_uf2(
    cap_name: &str,
    a: &Args,
    chip: Option<&ChipInfo>,
    report: &mut Report,
    fmt: Format,
) -> Result<(), ErrInfo> {
    // 串口设备/序列号对 UF2 没有意义：`serial` 一律 null（拿不到就是不知道，不编）
    report.probe.serial = None;
    report.probe.present = true;

    // ① 家族号：**显式**的最优先（`--family` > `--chip`），其次是清单里芯片包的名字 ——
    //    **都不认识就点名**（`E9320` + `missing=familyID`），绝不默认 rp2040，也绝不
    //    "显式给了个不认识的型号就悄悄退回芯片包"（那是静默）。
    //    两个**显式**来源对不上 ⇒ 用法错误（不静默二选一）；与清单里的芯片包不一致只是提示
    //    （芯片包是环境事实，`--family` / `--chip` 是本次动作的显式选择）。
    let ambient = chip.map(|c| c.name.clone());
    let by_id = a
        .family
        .and_then(|id| uf2::FAMILIES.iter().find(|f| f.id == id));
    let by_name = a.chip.as_deref().and_then(uf2::family_of);
    if let (Some(id), Some(named)) = (a.family, by_name)
        && named.id != id
    {
        return Err(diag_usage(
            &format!(
                "`--family 0x{id:08X}` 与 `--chip {}`（= 0x{:08X}，{}）对不上",
                a.chip.clone().unwrap_or_default(),
                named.id,
                named.name
            ),
            Some(
                "两个显式来源必须是同一个家族号；只给一个也行（见 spec/probes.md §6.5）"
                    .to_string(),
            ),
        ));
    }
    let family = if let Some(id) = a.family {
        // 显式给的家族号：**必须在有出处的族表里** —— 否则点名（不拿一个来路不明的号打包）
        match by_id {
            Some(f) => f,
            None => return Err(uf2::unknown_family(&format!("--family 0x{id:08X}"))),
        }
    } else if let Some(model) = a.chip.as_deref() {
        // **显式给了 `--chip` 就必须认识它**：不认识的型号一律点名，不退回芯片包（那是静默）
        match by_name {
            Some(f) => f,
            None => return Err(uf2::unknown_family(model)),
        }
    } else {
        // 没给显式来源：用清单里**直接依赖**的芯片包名（拿不到就点名）
        match ambient.as_deref().and_then(uf2::family_of) {
            Some(f) => f,
            None => {
                return Err(uf2::unknown_family(ambient.as_deref().unwrap_or(
                    "(未给 --chip / --family，清单里也没有**直接依赖**的芯片包)",
                )));
            }
        }
    };
    let model = a
        .chip
        .clone()
        .or_else(|| ambient.clone())
        .unwrap_or_else(|| family.name.to_string());
    if let (Some(a_id), Some(amb)) = (a.family, ambient.as_deref())
        && uf2::family_of(amb).is_some_and(|f| f.id != a_id)
    {
        // 不静默：显式给的和清单里的芯片包不是一家
        eprintln!(
            "提示：`--family` 指的家族与清单里的芯片包 `{amb}` 不是一家 —— 本次按 `--family` 走。"
        );
    }
    report.target.chip = Some(model.clone());
    report.set("family", Value::str(family.name));
    report.set("familyID", Value::str(format!("0x{:08X}", family.id)));
    report.set("familySource", Value::str(family.source));
    report.set(
        "flashBase",
        Value::str(format!("0x{:08X}", family.flash_base)),
    );
    if a.family.is_some() {
        report.set("familyFrom", Value::str("--family（显式给出）"));
    }
    report.step("check-family", true, 0);

    // ② 产物：存在、非空、后缀认识
    if cap_name != "flash" {
        // 包里只声明了 `flash`（能力检查在调用方已做），这条只是兜底：**点名**不静默换动作
        return Err(err(
            ErrKind::CapabilityNotSupported,
            "E9308",
            &[("capability", cap_name)],
            Some(format!("UF2 后端没有 `{cap_name}` 这个动作")),
        ));
    }
    let path = artifact_of(cap_name, a)?.ok_or_else(|| {
        err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some("缺产物".to_string()),
        )
    })?;
    if !path.is_file() {
        return Err(err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some(format!("产物不存在：{}", path.display())),
        ));
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let data = read_artifact(&path)?;
    if data.is_empty() {
        return Err(err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some(format!("产物是空的：{}", path.display())),
        ));
    }

    // ③ 地址与区间（每个分支都要给出**地址的来源**，报告里逐字可见）
    let addr_source: String;
    let ranges: Vec<uf2::Range> = match ext.as_str() {
        // 现成的 `.uf2`：读回来**按规范逐项校验**（不重写；要重打包就喂 .bin/.elf）
        "uf2" => {
            let parsed = uf2::parse(&data).map_err(|e| {
                uf2::operation_failed(
                    "uf2-parse",
                    "bad-uf2",
                    format!("{} 不是合规的 UF2：{e}", path.display()),
                )
            })?;
            if let Some(found) = parsed.family
                && found != family.id
            {
                return Err(uf2::operation_failed(
                    "uf2-family",
                    "family-mismatch",
                    format!(
                        "{} 里的 familyID = 0x{found:08X}，而按 `{}` 算出来的是 0x{:08X}（{}）\
                         —— 拖给别的板子不会被写入（规范 §Family ID），这里点名不放行",
                        path.display(),
                        model,
                        family.id,
                        family.name
                    ),
                ));
            }
            addr_source = "文件里的 targetAddr".to_string();
            report.set("parsedBlocks", Value::int(parsed.blocks.len() as i64));
            report.set(
                "parsedFamilyID",
                match parsed.family {
                    Some(f) => Value::str(format!("0x{f:08X}")),
                    None => Value::Null,
                },
            );
            parsed
                .blocks
                .iter()
                .map(|b| uf2::Range {
                    addr: b.addr,
                    data: b.data.clone(),
                })
                .collect()
        }
        "elf" => {
            if a.addr.is_some() {
                // 不静默：ELF 自带地址，`--addr` 对它没有意义
                eprintln!("提示：`.elf` 自带装载地址（LMA），`--addr` 不适用 —— 已忽略。");
            }
            addr_source = "ELF 程序头的装载地址（LMA，zl-link）".to_string();
            uf2::ranges_from_elf(&data).map_err(|e| {
                err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some(format!("读 {} 的段失败：{e}", path.display())),
                )
            })?
        }
        "bin" => {
            let (addr, source) = match (a.addr, chip.and_then(|c| (c.len > 0).then_some(c.origin)))
            {
                (Some(addr), _) => (addr, "--addr 给的".to_string()),
                (None, Some(origin)) => (
                    origin,
                    format!("芯片包 `{}` 的 flash_origin", model.as_str()),
                ),
                // 没有芯片包（R14 才会补 RP 的芯片包）⇒ 用 pico-sdk 的 XIP 基址，**写清来源**
                (None, None) => (
                    family.flash_base,
                    format!("pico-sdk addressmap.h 的 XIP_BASE（{}）", family.name),
                ),
            };
            addr_source = source;
            vec![uf2::Range { addr, data }]
        }
        other => {
            return Err(err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[("got", other)],
                Some(format!(
                    "UF2 后端吃 `.bin` / `.elf`（打成 .uf2）或现成的 `.uf2`（读回来校验），\
                     收到 `.{other}`（{}）",
                    path.display()
                )),
            ));
        }
    };
    report.set("addrSource", Value::str(addr_source));
    report.target.addr = ranges.iter().map(|r| r.addr).min();
    report.target.size = Some(ranges.iter().map(|r| r.data.len() as u32).sum());

    // ④ Flash 范围：有芯片事实就查（**不许把固件写到 RAM 或越界**）；
    //    没有芯片包时**如实说"没查"**，不静默装作查过（R14 会补 RP 的芯片包）
    match chip {
        Some(c) if c.len > 0 => {
            let flash_end = c.origin.saturating_add(c.len);
            for r in &ranges {
                let end = r.addr.saturating_add(r.data.len() as u32);
                if r.addr < c.origin || end > flash_end {
                    return Err(err(
                        ErrKind::ArtifactOutsideFlash,
                        "E9304",
                        &[
                            ("addr", &format!("0x{:08X}", r.addr)),
                            ("len", &format!("{} B", r.data.len())),
                            ("origin", &format!("0x{:08X}", c.origin)),
                            ("end", &format!("0x{flash_end:08X}")),
                        ],
                        Some(format!(
                            "产物区间 0x{:08X}..0x{end:08X} 落在芯片包 `{}` 的 Flash \
                             0x{:08X}..0x{flash_end:08X} 之外",
                            r.addr, c.name, c.origin
                        )),
                    ));
                }
            }
            report.set("rangeChecked", Value::bool(true));
            report.set(
                "flashRange",
                Value::str(format!("0x{:08X}..0x{flash_end:08X}", c.origin)),
            );
        }
        _ => {
            report.set("rangeChecked", Value::bool(false));
            report.set(
                "flashRangeNote",
                Value::str(
                    "清单里没有带 flash_origin/flash_len 的芯片包 ⇒ **范围没查**（不假装查过）——\
                     RP2040/RP2350 的芯片包排在 R14；给了芯片包就会查，越界报 E9304",
                ),
            );
            if fmt == Format::Text {
                eprintln!(
                    "提示：没有芯片包 ⇒ 产物是否落在 Flash 内**未检查**（R14 会补 RP 的芯片包）。"
                );
            }
        }
    }
    report.step("check-range", true, 0);

    // ⑤ `--dry-run`：只报计划，**不写文件**（与另两个后端同一条规矩）
    let out = path.with_extension("uf2");
    let enc = uf2::encode(&ranges, family);
    let volumes = uf2::bootsel_volumes();
    let plan = uf2_plan(&path, &out, &enc, family, &volumes);
    if a.dry_run {
        report.set("dryRun", Value::bool(true));
        report.set("backend", Value::str("uf2"));
        report.set("plan", Value::str(plan.clone()));
        report.set("uf2", Value::str(out.display().to_string()));
        report.set("blocks", Value::int(enc.blocks as i64));
        report.set("numBlocks", Value::int(enc.blocks as i64));
        report.set("blockSize", Value::int(uf2::BLOCK_SIZE as i64));
        report.set("payloadSize", Value::int(uf2::PAYLOAD_SIZE as i64));
        report.step("dry-run", true, 0);
        if fmt == Format::Text {
            println!("将执行：{plan}");
        }
        return Ok(());
    }

    // ⑥ 写文件（`.bin` / `.elf` 才打包；`.uf2` 原样保留，只读过）
    let (uf2_path, blocks) = if ext == "uf2" {
        (path.clone(), enc.blocks)
    } else {
        report.step("pack-uf2", true, 0);
        std::fs::write(&out, &enc.bytes).map_err(|e| {
            err(
                ErrKind::OperationFailed,
                "E9322",
                &[("what", "write-uf2")],
                Some(format!("写 {} 失败：{e}", out.display())),
            )
        })?;
        report.step("write-uf2", true, 0);
        (out.clone(), enc.blocks)
    };

    // ⑦ 读回来**逐字节对账**：用我们那个按规范独立实现的解析器
    let back = read_artifact(&uf2_path)?;
    let parsed = uf2::parse(&back).map_err(|e| {
        uf2::operation_failed(
            "uf2-verify",
            "bad-uf2",
            format!("刚写出的 {} 自己都解不开：{e}", uf2_path.display()),
        )
    })?;
    for r in &ranges {
        let off = (r.addr - parsed.image_addr) as usize;
        let got = parsed.image.get(off..off + r.data.len()).ok_or_else(|| {
            uf2::operation_failed(
                "uf2-verify",
                "length",
                format!(
                    "读回来 0x{:08X} 的 {} 字节落在镜像之外（{}..{}）",
                    r.addr,
                    r.data.len(),
                    parsed.image_addr,
                    parsed.image_addr + parsed.image.len() as u32
                ),
            )
        })?;
        if got != r.data.as_slice() {
            let first = got
                .iter()
                .zip(r.data.iter())
                .position(|(a, b)| a != b)
                .unwrap_or(0);
            return Err(uf2::operation_failed(
                "uf2-verify",
                "mismatch",
                format!(
                    "读回来与输入不一致：首个不同在 0x{:08X}（期望 {:02X}，实际 {:02X}）",
                    r.addr + first as u32,
                    r.data[first],
                    got[first]
                ),
            ));
        }
    }
    report.step("verify-uf2", true, 0);
    report.set("mismatches", Value::int(0));

    report.set("artifact", Value::str(path.display().to_string()));
    report.set("uf2", Value::str(uf2_path.display().to_string()));
    report.set("blocks", Value::int(blocks as i64));
    report.set("numBlocks", Value::int(parsed.num_blocks as i64));
    report.set("blockSize", Value::int(uf2::BLOCK_SIZE as i64));
    report.set("payloadSize", Value::int(uf2::PAYLOAD_SIZE as i64));
    report.set("bytes", Value::int(report.target.size.unwrap_or(0) as i64));
    report.set(
        "addr",
        Value::str(format!(
            "0x{:08X}",
            report.target.addr.unwrap_or(family.flash_base)
        )),
    );
    report.set(
        "end",
        Value::str(format!(
            "0x{:08X}",
            parsed.image_addr + parsed.image.len() as u32
        )),
    );
    report.set("uf2Bytes", Value::int(back.len() as i64));
    report.set(
        "bootselVolume",
        match volumes.first() {
            Some(v) => Value::str(v.clone()),
            None => Value::Null,
        },
    );
    report.set("copyCommand", Value::str(copy_command(&uf2_path, &volumes)));
    // **如实说清**：这个后端只产文件，不碰 BOOTSEL 流程
    report.set(
        "note",
        Value::str(
            "只产 `.uf2`：不复制、不复位、不进 BOOTSEL（那一步由你与 ROM 引导完成）；\
             拖进去之后要重新插拔/复位才跑",
        ),
    );
    Ok(())
}

/// `cp app.uf2 <盘>/` 那条命令（有盘就用真盘符，没有就给**占位**并说清怎么得到盘符）。
fn copy_command(uf2_path: &Path, volumes: &[String]) -> String {
    match volumes.first() {
        Some(v) => format!("cp {} {v}/", uf2_path.display()),
        None => format!(
            "cp {} /Volumes/<BOOTSEL 盘>/   # 盘符：按住 BOOTSEL 插 USB 后看 \
             `zl probe list --format json` 的 result.volumes",
            uf2_path.display()
        ),
    }
}

/// `--dry-run` 的计划措辞（**明说产什么、多少块、拖到哪**，因为它不经命令行）。
fn uf2_plan(
    artifact: &Path,
    out: &Path,
    enc: &uf2::Encoded,
    family: &uf2::Family,
    volumes: &[String],
) -> String {
    format!(
        "UF2（{}，familyID 0x{:08X}，Flash 基址 0x{:08X}，来源：{}）把 {} 打成 {}：\
         {} 块 × 512 B（每块 payload 256 B，targetAddr 0x{:08X}..0x{:08X}）；\
         本后端只产文件，不碰 BOOTSEL 流程 —— {}",
        family.name,
        family.id,
        family.flash_base,
        family.source,
        artifact.display(),
        out.display(),
        enc.blocks,
        enc.min_addr,
        enc.end_addr,
        copy_command(out, volumes)
    )
}

/// 把逐帧字节账写进报告（**每一个字节都看得见**：长帧截断但写清总长）。
fn serial_frames(
    report: &mut Report,
    bl: &Bootloader<serial_bootloader::SerialTransport>,
    port: &str,
    baud: u32,
    boot: &zl_pkg::ChipBoot,
    expect_id: Option<u16>,
) {
    report.set("protocol", Value::str("AN3155"));
    report.set("port", Value::str(port));
    report.set("baud", Value::int(baud as i64));
    report.set("peripheral", Value::str(boot.peripheral.clone()));
    report.set("txPin", Value::str(boot.tx_pin.clone()));
    report.set("rxPin", Value::str(boot.rx_pin.clone()));
    report.set("frame", Value::str(boot.frame.clone()));
    report.set(
        "frames",
        Value::List(bl.frame_summaries().into_iter().map(Value::str).collect()),
    );
    report.set("sentBytes", Value::int(bl.sent().len() as i64));
    report.set("receivedBytes", Value::int(bl.received().len() as i64));
    if let Some(v) = bl.version() {
        report.set("protocolVersion", Value::str(format!("0x{v:02X}")));
    }
    if let Some(id) = bl.chip_id() {
        report.set("chipId", Value::str(format!("0x{id:04X}")));
    }
    if let Some(exp) = expect_id {
        report.set("expectedChipId", Value::str(format!("0x{exp:04X}")));
    }
    for f in bl.frames() {
        report.step(format!("frame {}", f.name), true, 0);
    }
}

/// 把命令行参数翻成串口引导动作；**动手之前**把地址/长度/产物都校验完。
fn serial_action(
    cap_name: &str,
    a: &Args,
    chip: &ChipInfo,
    report: &mut Report,
) -> Result<SerialAction, ErrInfo> {
    let flash_end = chip.origin.saturating_add(chip.len);
    match cap_name {
        "flash" | "verify" => {
            let path = artifact_of(cap_name, a)?.ok_or_else(|| {
                err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some("缺产物".to_string()),
                )
            })?;
            if !path.is_file() {
                return Err(err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some(format!("产物不存在：{}", path.display())),
                ));
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_string();
            if ext != "bin" {
                return Err(err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[("want", "bin"), ("got", &ext)],
                    Some(format!(
                        "串口引导是 ROM 按字节写：只吃 `.bin`（收到 .{ext}）—— 先用 `zl build` 产出 app.bin"
                    )),
                ));
            }
            let size = std::fs::metadata(&path)
                .map(|m| m.len() as u32)
                .unwrap_or(0);
            let addr = a.addr.unwrap_or(chip.origin);
            report.target.addr = Some(addr);
            report.target.size = Some(size);
            let end = addr.saturating_add(size);
            if addr < chip.origin || end > flash_end {
                return Err(err(
                    ErrKind::ArtifactOutsideFlash,
                    "E9304",
                    &[
                        ("addr", &format!("0x{addr:08X}")),
                        ("len", &format!("{size} B")),
                        ("origin", &format!("0x{:08X}", chip.origin)),
                        ("end", &format!("0x{flash_end:08X}")),
                    ],
                    Some(format!(
                        "产物 {size} B，从 0x{addr:08X} 起到 0x{end:08X}；芯片 Flash 是 0x{:08X}..0x{flash_end:08X}\
                         （串口引导**不跳过**范围检查）",
                        chip.origin
                    )),
                ));
            }
            if size == 0 {
                return Err(err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some(format!("产物是空的：{}", path.display())),
                ));
            }
            Ok(if cap_name == "flash" {
                SerialAction::Flash { path, addr, size }
            } else {
                SerialAction::Verify { path, addr, size }
            })
        }
        "reset" => {
            let addr = a.addr.unwrap_or(chip.origin);
            report.target.addr = Some(addr);
            Ok(SerialAction::Reset { addr })
        }
        "erase" => {
            // 按范围擦要**页号**（AN3155 §3.7 p.23 / §3.8 p.26），而页号要页大小 ——
            // 那是数据手册事实，芯片包没有这个字段 ⇒ 点名，不猜 1 KB
            if a.addr.is_some() || a.len.is_some() {
                return Err(serial_bootloader::backend_unsupported(
                    format!(
                        "串口引导的**按范围擦除**要页号（AN3155 §3.7 p.23 的 page numbers / §3.8 p.26 的\
                         两字节页号），而页大小是数据手册事实、芯片包 `{}` 没有声明它 —— \
                         本后端不猜 1 KB、也不把范围偷偷换成整片擦除；\
                         要整片擦除就不给 --addr/--len",
                        chip.name
                    ),
                    "flash_page_len",
                    &chip.name,
                ));
            }
            Ok(SerialAction::Erase)
        }
        "read" => {
            let (addr, len) = match (a.addr, a.len, a.positionals.get(1), a.positionals.get(2)) {
                (Some(addr), Some(len), _, _) => (addr, len),
                (_, _, Some(a1), Some(a2)) => (
                    parse_u32_hex("read 的地址", a1).map_err(|m| diag_usage(&m, None))?,
                    parse_u32_hex("read 的长度", a2).map_err(|m| diag_usage(&m, None))?,
                ),
                _ => {
                    return Err(diag_usage(
                        "read 需要 <地址> <长度>",
                        Some("例如：zl probe read 0x08000000 16 --probe zhul/stm32-an3155 --port <串口>".to_string()),
                    ));
                }
            };
            report.target.addr = Some(addr);
            report.target.size = Some(len);
            Ok(SerialAction::Read { addr, len })
        }
        "write" => {
            let mut rest = a.positionals.iter().skip(1);
            let addr = match a.addr {
                Some(addr) => addr,
                None => match rest.next() {
                    Some(a1) => {
                        parse_u32_hex("write 的地址", a1).map_err(|m| diag_usage(&m, None))?
                    }
                    None => return Err(diag_usage("write 需要 <地址> <十六进制>", None)),
                },
            };
            let bytes = match &a.file {
                Some(f) => std::fs::read(f).map_err(|e| {
                    err(
                        ErrKind::ArtifactMissing,
                        "E9303",
                        &[],
                        Some(format!("读 {} 失败：{e}", f.display())),
                    )
                })?,
                None => {
                    let hex = rest.next().cloned().unwrap_or_default();
                    parse_hex_bytes(&hex).map_err(|m| diag_usage(&m, None))?
                }
            };
            report.target.addr = Some(addr);
            report.target.size = Some(bytes.len() as u32);
            Ok(SerialAction::Write { addr, bytes })
        }
        other => Err(err(
            ErrKind::CapabilityNotSupported,
            "E9308",
            &[("capability", other)],
            Some(format!("串口引导后端没有 `{other}` 这个动作")),
        )),
    }
}

/// `--dry-run` 的计划措辞（**明说会发哪些帧**，因为它不经命令行）。
fn serial_plan(
    cap_name: &str,
    action: &SerialAction,
    boot: &zl_pkg::ChipBoot,
    port: &str,
    baud: u32,
) -> String {
    let head = format!(
        "serial-bootloader（AN3155，{}，设备 TX={} / 设备 RX={}，{} {}）在 {port}",
        boot.peripheral, boot.tx_pin, boot.rx_pin, baud, boot.frame
    );
    let enter = "同步 7F → Get 00 FF → Get ID 02 FD → Get Version 01 FE";
    match (cap_name, action) {
        ("flash", SerialAction::Flash { path, addr, size }) => format!(
            "{head}：{enter} → 整片擦除（按 Get 报的命令表选 Erase 0x43 / Extended Erase 0x44）\
             → Write Memory 31 CE 分块写 {size} B @ 0x{addr:08X}（{}；末尾按 4 的倍数补 0xFF）= {}",
            path.display(),
            serial_bootloader::write_plan(&vec![0u8; *size as usize]).len()
        ),
        ("verify", SerialAction::Verify { path, addr, size }) => format!(
            "{head}：{enter} → Read Memory 11 EE 分块读回 {size} B @ 0x{addr:08X} 逐字节比对 = {}",
            path.display()
        ),
        ("reset", SerialAction::Reset { addr }) => {
            format!("{head}：{enter} → Go 21 DE 跳到 0x{addr:08X}（复位并运行）")
        }
        ("erase", SerialAction::Erase) => {
            format!("{head}：{enter} → 整片擦除（Erase 0x43 或 Extended Erase 0x44）")
        }
        ("read", SerialAction::Read { addr, len }) => {
            format!("{head}：{enter} → Read Memory 11 EE 读 {len} B @ 0x{addr:08X}")
        }
        ("write", SerialAction::Write { addr, bytes }) => format!(
            "{head}：{enter} → Write Memory 31 CE 写 {} B @ 0x{addr:08X}",
            bytes.len()
        ),
        _ => format!("{head}：{cap_name}"),
    }
}

/// 原生动作的名字（dry-run 计划与 `result.plan` 用同一份措辞）。
fn native_plan(cap: &str, a: &Args) -> String {
    match cap {
        // 烧写**末尾多一步**：复位并运行（`reset-run`）—— 说出来，别让用户猜。
        "flash" => format!(
            "flash {}；烧完自动 reset-run（复位并运行，把内核放开）",
            a.positionals.first().cloned().unwrap_or_default()
        ),
        "verify" => format!(
            "{cap} {}",
            a.positionals.first().cloned().unwrap_or_default()
        ),
        "read" => format!("read 0x{:08X} {}", a.addr.unwrap_or(0), a.len.unwrap_or(0)),
        "write" => format!("write {} 字节", a.len.unwrap_or(0)),
        "erase" => "erase".to_string(),
        "bp" => format!("bp {}", a.positionals.get(1).cloned().unwrap_or_default()),
        other => other.to_string(),
    }
}

/// 把命令行参数翻成原生动作（参数不合法就**点名**报错，不猜）。
fn native_action(
    cap_name: &str,
    a: &Args,
    chip: Option<&ChipInfo>,
    report: &mut Report,
) -> Result<Action, ErrInfo> {
    match cap_name {
        "flash" | "verify" => {
            let path = artifact_of(cap_name, a)?.ok_or_else(|| {
                err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some("缺产物".to_string()),
                )
            })?;
            if !path.is_file() {
                return Err(err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some(format!("产物不存在：{}", path.display())),
                ));
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_string();
            let format = Artifact::parse(&ext).ok_or_else(|| {
                err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[("got", &ext)],
                    Some(format!(
                        "probe-rs 后端吃 elf / hex / bin，收到 .{ext}（{}）",
                        path.display()
                    )),
                )
            })?;
            let size = std::fs::metadata(&path)
                .map(|m| m.len() as u32)
                .unwrap_or(0);
            report.target.size = Some(size);
            if format == Artifact::Bin {
                let addr = a.addr.unwrap_or(0x0800_0000);
                report.target.addr = Some(addr);
                // 地址与长度必须落在 Flash 内（与 external-tool 同一条规矩）
                if let Some(c) = chip
                    && c.len > 0
                {
                    let end = addr.saturating_add(size);
                    let flash_end = c.origin.saturating_add(c.len);
                    if addr < c.origin || end > flash_end {
                        return Err(err(
                            ErrKind::ArtifactOutsideFlash,
                            "E9304",
                            &[
                                ("addr", &format!("0x{addr:08X}")),
                                ("len", &format!("{size} B")),
                                ("origin", &format!("0x{:08X}", c.origin)),
                                ("end", &format!("0x{flash_end:08X}")),
                            ],
                            Some(format!(
                                "产物 {size} B，从 0x{addr:08X} 起到 0x{end:08X}；芯片 Flash 是 0x{:08X}..0x{flash_end:08X}",
                                c.origin
                            )),
                        ));
                    }
                }
            }
            Ok(if cap_name == "flash" {
                Action::Flash {
                    path,
                    format,
                    addr: a.addr,
                }
            } else {
                Action::Verify {
                    path,
                    format,
                    addr: a.addr,
                }
            })
        }
        "reset" => Ok(Action::Reset),
        "halt" => Ok(Action::Halt),
        "run" => Ok(Action::Run),
        "step" => Ok(Action::Step),
        "regs" => Ok(Action::Regs),
        "read" => {
            let (addr, len) = match (a.addr, a.len, a.positionals.get(1), a.positionals.get(2)) {
                (Some(addr), Some(len), _, _) => (addr, len),
                (_, _, Some(a1), Some(a2)) => (
                    parse_u32_hex("read 的地址", a1).map_err(|m| diag_usage(&m, None))?,
                    parse_u32_hex("read 的长度", a2).map_err(|m| diag_usage(&m, None))?,
                ),
                _ => {
                    return Err(diag_usage(
                        "read 需要 <地址> <长度>",
                        Some("例如：zl probe read 0xE000E010 8 --format json".to_string()),
                    ));
                }
            };
            report.target.addr = Some(addr);
            report.target.size = Some(len);
            Ok(Action::Read { addr, len })
        }
        "write" => {
            let mut rest = a.positionals.iter().skip(1);
            let addr = match a.addr {
                Some(addr) => addr,
                None => match rest.next() {
                    Some(a1) => {
                        parse_u32_hex("write 的地址", a1).map_err(|m| diag_usage(&m, None))?
                    }
                    None => {
                        return Err(diag_usage("write 需要 <地址> <十六进制>", None));
                    }
                },
            };
            let bytes = match &a.file {
                Some(f) => std::fs::read(f).map_err(|e| {
                    err(
                        ErrKind::ArtifactMissing,
                        "E9303",
                        &[],
                        Some(format!("读 {} 失败：{e}", f.display())),
                    )
                })?,
                None => {
                    let hex = rest.next().cloned().unwrap_or_default();
                    parse_hex_bytes(&hex).map_err(|m| diag_usage(&m, None))?
                }
            };
            report.target.addr = Some(addr);
            report.target.size = Some(bytes.len() as u32);
            Ok(Action::Write { addr, bytes })
        }
        "erase" => {
            report.target.addr = a.addr;
            report.target.size = a.len;
            Ok(Action::Erase {
                addr: a.addr,
                len: a.len,
            })
        }
        "bp" => {
            let sub = a.positionals.get(1).map(String::as_str).unwrap_or("");
            match sub {
                "add" | "del" => {
                    let addr = match (a.addr, a.positionals.get(2)) {
                        (Some(addr), _) => addr,
                        (None, Some(a2)) => {
                            parse_u32_hex("bp 的地址", a2).map_err(|m| diag_usage(&m, None))?
                        }
                        _ => {
                            return Err(diag_usage("bp add / bp del 需要 <地址>", None));
                        }
                    };
                    report.target.addr = Some(addr);
                    Ok(if sub == "add" {
                        Action::BpAdd { addr }
                    } else {
                        Action::BpDel { addr }
                    })
                }
                "list" => Ok(Action::BpList),
                other => Err(diag_usage(
                    &format!("bp 的子命令不认识：`{other}`"),
                    Some("可用：bp add <地址> / bp del <地址> / bp list".to_string()),
                )),
            }
        }
        other => Err(err(
            ErrKind::CapabilityNotSupported,
            "E9308",
            &[("capability", other)],
            Some(format!("probe-rs 后端没有 `{other}` 这个动作")),
        )),
    }
}

/// 解析十六进制字节串（允许空白与下划线分隔，可选 `0x` 前缀）。
fn parse_hex_bytes(s: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = s
        .trim()
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_')
        .collect();
    if cleaned.is_empty() {
        return Err("十六进制字节串是空的".to_string());
    }
    if cleaned.len() % 2 != 0 {
        return Err(format!("十六进制字节串长度必须是偶数：`{s}`"));
    }
    let mut out = Vec::with_capacity(cleaned.len() / 2);
    let b = cleaned.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let hi = (b[i] as char)
            .to_digit(16)
            .ok_or_else(|| format!("不是十六进制字符：`{}`", b[i] as char))?;
        let lo = (b[i + 1] as char)
            .to_digit(16)
            .ok_or_else(|| format!("不是十六进制字符：`{}`", b[i + 1] as char))?;
        out.push((hi * 16 + lo) as u8);
        i += 2;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 十六进制字节串：允许 `0x` / 空白 / 下划线，奇数长度与非法字符**点名**报错。
    #[test]
    fn hex_bytes_are_parsed_strictly() {
        assert_eq!(parse_hex_bytes("0xA5 5A").unwrap(), vec![0xA5, 0x5A]);
        assert_eq!(parse_hex_bytes("a5_5a").unwrap(), vec![0xA5, 0x5A]);
        assert!(parse_hex_bytes("A55").is_err(), "奇数长度要报错");
        assert!(parse_hex_bytes("zz").is_err(), "非法字符要报错");
        assert!(parse_hex_bytes("  ").is_err(), "空串要报错");
    }

    /// `--format` 只认 json / text（别的取值是用法错误，退出码 2）。
    #[test]
    fn format_flag_is_strict() {
        let mut fmt = Format::Text;
        let ok = parse_args(&["--format".to_string(), "json".to_string()], &mut fmt).unwrap();
        assert_eq!(fmt, Format::Json);
        assert!(ok.positionals.is_empty());
        let mut fmt2 = Format::Text;
        let e = parse_args(&["--format".to_string(), "yaml".to_string()], &mut fmt2).unwrap_err();
        assert!(e.contains("json"), "{e}");
    }
}
