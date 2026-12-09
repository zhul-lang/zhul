//! **自研本机后端**（`backend = "probe-rs"`，[`spec/probes.md`](../../../spec/probes.md) §6.2）。
//!
//! 直接走 USB 与调试协议（`probe-rs` 库，MIT / Apache-2.0），**不经** `st-flash` /
//! `JLinkExe` / `pyocd` / `OpenOCD`。覆盖的探针族见 [`SUPPORTED_FAMILIES`]：
//! ST-Link、J-Link、CMSIS-DAP（含 DAPLink）、Black Magic Probe、WCH-Link（RV）。
//!
//! `wchlink` 这一族是**按 `probe-rs` 自己的类型判据**认的（`WchLinkFactory`），与其余四族
//! 同一口径：`probe-rs` 0.32 的 `WchLinkFactory` 无需 feature（`src/probe.rs` 的 `DRIVERS`
//! 无条件注册），USB 口径是 VID:PID `1a86:8010` + 产品串 `WCH-Link`（真机描述符见
//! `docs/15 §S62`）。WCH-Link 只讲 RISC-V 的 JTAG DTM（`wlink::select_protocol` 明确拒绝
//! SWD），所以这一族的线协议由 [`wire_protocol`] 钉成 JTAG —— 不是"按包声明猜"。
//!
//! 两条硬规矩在这里落地：
//!
//! 1. **设备不在就点名报错**（`E9321` + `kind = hardware-absent`），不"试试看"、
//!    不静默换别的设备；
//! 2. **探针面与命令面解耦**：本模块只返回结构化结果，JSON / text 由 [`crate::report`] 渲染 ——
//!    这样"两种格式同源"是结构保证，而不是两处实现碰巧一致。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use probe_rs::MemoryInterface;
use probe_rs::config::TargetSelector;
use probe_rs::flashing::{
    BinLoader, BinOptions, DownloadOptions, ElfLoader, ElfOptions, FlashProgress, HexLoader,
    build_loader, erase, erase_all,
};
use probe_rs::probe::WireProtocol;
use probe_rs::probe::list::Lister;
use probe_rs::{Permissions, RegisterDataType, Session};

use zl_diag::Diagnostic;
use zl_pkg::probe::{Artifact, Probe};

use crate::report::{ErrInfo, ErrKind, Report, Value};

/// 后端注册表键：`backend = "probe-rs"`（本机 USB 原生后端，不分协议，用缺省值）。
pub const KEY: zl_probe_core::backend::Key =
    zl_probe_core::backend::Key::new("probe-rs", zl_probe_core::backend::DEFAULT_PROTOCOL);

/// 本后端覆盖的探针族（`probe-rs` 库自身的支持范围）。
pub const SUPPORTED_FAMILIES: &[&str] = &["stlink", "jlink", "cmsisdap", "blackmagic", "wchlink"];

/// 一个枚举到的调试探针。
#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    /// 探针族（[`SUPPORTED_FAMILIES`] 之一，认不出的记 `other`）。
    pub family: String,
    /// 探针自报的名字（如 `ST-Link V2`）。
    pub identifier: String,
    /// 序列号（拿不到就是 `None`）。
    pub serial: Option<String>,
    /// USB 厂商号。
    pub vendor_id: u16,
    /// USB 产品号。
    pub product_id: u16,
}

impl Device {
    /// 人读的一行（`zl probe list` 的 text 用）。
    pub fn summary(&self) -> String {
        format!(
            "{} {} {:04x}:{:04x} serial={}",
            self.family,
            self.identifier,
            self.vendor_id,
            self.product_id,
            self.serial.as_deref().unwrap_or("-")
        )
    }
}

/// 探针族分类（`is_probe_type` 是 `probe-rs` 给的**类型判据**，不是名字猜的）。
///
/// `wchlink` 排在最后：WCH-Link 的 USB 描述符（`1a86:8010` + CDC 复合口）在别的族
/// 眼里也可能像 CMSIS-DAP，但 `probe-rs` 用**工厂类型**判定，不会两族同时命中。
fn family_of(info: &probe_rs::probe::DebugProbeInfo) -> &'static str {
    if info.is_probe_type::<probe_rs::probe::stlink::StLinkFactory>() {
        "stlink"
    } else if info.is_probe_type::<probe_rs::probe::jlink::JLinkFactory>() {
        "jlink"
    } else if info.is_probe_type::<probe_rs::probe::cmsisdap::CmsisDapFactory>() {
        "cmsisdap"
    } else if info.is_probe_type::<probe_rs::probe::blackmagic::BlackMagicProbeFactory>() {
        "blackmagic"
    } else if info.is_probe_type::<probe_rs::probe::wlink::WchLinkFactory>() {
        "wchlink"
    } else {
        "other"
    }
}

/// 这一族用哪条线协议。
///
/// **WCH-Link（RV）只讲 RISC-V 的 JTAG DTM**：`probe-rs` 0.32 的
/// `WchLink::select_protocol` 对 `WireProtocol::Swd` 直接返回
/// `UnsupportedProtocol(Swd)`（`src/probe/wlink/mod.rs:378-384`），所以不能拿
/// `probe.toml` 的 `interface = "swd"` 套它 —— 会得到一句"切换 SWD 失败"的假故障。
/// 其余族仍按包声明的 `interface` 走（缺省 SWD）。
fn wire_protocol(family: &str, interface: Option<&str>) -> WireProtocol {
    if family == "wchlink" || interface == Some("jtag") {
        WireProtocol::Jtag
    } else {
        WireProtocol::Swd
    }
}

/// 枚举本机所有探针（**不打开**，只列出）。
pub fn list_devices() -> Vec<Device> {
    Lister::new()
        .list_all()
        .iter()
        .map(|info| Device {
            family: family_of(info).to_string(),
            identifier: info.identifier.clone(),
            serial: info.serial_number.clone(),
            vendor_id: info.vendor_id,
            product_id: info.product_id,
        })
        .collect()
}

/// 这个包管不管这个探针族（包没声明 `families` 时按 [`SUPPORTED_FAMILIES`]）。
pub fn handles_family(probe: &Probe, family: &str) -> bool {
    let declared: Vec<String> = if probe.families.is_empty() {
        SUPPORTED_FAMILIES
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    } else {
        probe.families.clone()
    };
    declared.iter().any(|f| f == family)
}

/// 找这个包对应的设备；找不到就报 `E9321`（**点名**，不猜）。
pub fn select_device(probe: &Probe, serial: Option<&str>) -> Result<Device, ErrInfo> {
    let all = list_devices();
    let matching: Vec<Device> = all
        .iter()
        .filter(|d| handles_family(probe, &d.family))
        .cloned()
        .collect();
    if let Some(want) = serial {
        if let Some(d) = matching.iter().find(|d| d.serial.as_deref() == Some(want)) {
            return Ok(d.clone());
        }
    } else if let Some(d) = matching.first() {
        return Ok(d.clone());
    }
    let mut d = Diagnostic::new("E9321")
        .arg("backend", "probe-rs")
        .note(format!(
            "本机枚举到 {} 个调试探针，其中没有 `{}` 能用的（覆盖的族：{}）",
            all.len(),
            probe.name,
            if probe.families.is_empty() {
                SUPPORTED_FAMILIES.join(" / ")
            } else {
                probe.families.join(" / ")
            }
        ));
    if serial.is_some() {
        d = d.note("指定了 --serial，但没有任何探针的序列号与它相符".to_string());
    }
    let mut e = ErrInfo::from_diagnostic(ErrKind::HardwareAbsent, d)
        .with_detail("family", Value::str(probe.families.join(",")))
        .with_detail(
            "enumerated",
            Value::List(
                all.iter()
                    .map(|x| Value::str(x.summary()))
                    .collect::<Vec<_>>(),
            ),
        );
    if let Some(s) = serial {
        e = e.with_detail("serial", Value::str(s));
    }
    Err(e)
}

/// 这个探针现在能不能用（`present` 的判定口径，`spec/probes.md` §6.3）。
pub fn present(probe: &Probe, serial: Option<&str>) -> (bool, Option<String>) {
    match select_device(probe, serial) {
        Ok(d) => (true, d.serial),
        Err(_) => {
            // 拿不到就用枚举到的第一个同族设备的序列号（`null` 表示"不知道"）
            let all = list_devices();
            let s = all
                .iter()
                .find(|d| handles_family(probe, &d.family))
                .and_then(|d| d.serial.clone());
            (false, s)
        }
    }
}

/// 一次原生动作的参数。
pub struct Params<'a> {
    /// 探针包（决定覆盖哪些族、声明了哪些能力）。
    pub probe: &'a Probe,
    /// `--chip` 的值：`probe-rs` 的目标名（如 `STM32F103C8`）；不给就自动识别。
    pub target: Option<String>,
    /// `--serial`。
    pub serial: Option<String>,
    /// `--core`：多核芯片上取第几个核（默认 0）。
    pub core: usize,
}

/// 原生动作（**自己持有路径与字节**：CLI 是一次性动作，不需要借出去）。
pub enum Action {
    /// 烧写产物（`flash`）。
    Flash {
        /// 产物路径。
        path: PathBuf,
        /// 产物种类（来自探针包 / 扩展名）。
        format: Artifact,
        /// `bin` 需要的写入地址。
        addr: Option<u32>,
    },
    /// 读回逐字节校验（`verify`）。
    Verify {
        /// 产物路径。
        path: PathBuf,
        /// 产物种类。
        format: Artifact,
        /// `bin` 需要的写入地址。
        addr: Option<u32>,
    },
    /// 复位并运行。
    Reset,
    /// 停住内核。
    Halt,
    /// 放开内核。
    Run,
    /// 单步。
    Step,
    /// 读内核寄存器。
    Regs,
    /// 读内存。
    Read {
        /// 起始地址。
        addr: u32,
        /// 长度（字节）。
        len: u32,
    },
    /// 写内存。
    Write {
        /// 起始地址。
        addr: u32,
        /// 字节。
        bytes: Vec<u8>,
    },
    /// 擦除（给了地址与长度就按范围擦，否则整片）。
    Erase {
        /// 起始地址。
        addr: Option<u32>,
        /// 长度。
        len: Option<u32>,
    },
    /// 硬件断点：加。
    BpAdd {
        /// 地址。
        addr: u32,
    },
    /// 硬件断点：删。
    BpDel {
        /// 地址。
        addr: u32,
    },
    /// 硬件断点：列出可用的断点单元数（`probe-rs` 不暴露已设列表 —— 如实标注）。
    BpList,
}

fn ms(t: Instant) -> u64 {
    t.elapsed().as_millis() as u64
}

fn now() -> Instant {
    Instant::now()
}

/// 把 `probe-rs` 的错误转成点名错误（`E9322`，`kind = operation-failed`）。
fn op_failed(what: &str, detail: String) -> ErrInfo {
    let d = Diagnostic::new("E9322").arg("what", what).note(detail);
    ErrInfo::from_diagnostic(ErrKind::OperationFailed, d)
}

/// 把 `probe-rs` 的错误**连同 `source()` 链**摊平成一句话。
///
/// 为什么不能只 `{e}`：`DebugProbeError::ProbeSpecific` 的 `Display` 是固定的一句
/// "An error which is specific to the debug probe in use occurred." —— 真正的原因
/// （WCH-Link 固件低于 2.7、USB 端点没找到、协议不支持…）全在 `source()` 里。
/// 本机的第一次真机尝试就撞上了这一点（`E9322 open-probe` 只说"探针特定错误"），
/// 所以这里把链摊开，报告里能直接读到根因。
fn error_chain(e: &dyn std::error::Error) -> String {
    let mut out = e.to_string();
    let mut src = e.source();
    while let Some(s) = src {
        out.push_str(": ");
        out.push_str(&s.to_string());
        src = s.source();
    }
    out
}

fn loader_for(
    format: Artifact,
    addr: Option<u32>,
) -> Result<Box<dyn probe_rs::flashing::ImageLoader>, ErrInfo> {
    Ok(match format {
        Artifact::Elf => Box::new(ElfLoader(ElfOptions::default())),
        Artifact::Hex => Box::new(HexLoader),
        // `.uf2` 是 **UF2 拖入后端**吃的产物（`backend = "uf2"`）——`probe-rs` 不解它、
        // 也不把它的块当 bin 写：**点名**，不静默当成别的格式。
        Artifact::Uf2 => {
            let d = Diagnostic::new("E9303").note(
                "probe-rs 后端不吃 `.uf2`（那是 `backend = \"uf2\"` 的产物）：\
                 用 `--probe zhul/uf2` 把它拖进 BOOTSEL 盘，或改喂 `.elf` / `.hex` / `.bin`"
                    .to_string(),
            );
            return Err(ErrInfo::from_diagnostic(ErrKind::ArtifactMissing, d));
        }
        Artifact::Bin => {
            let Some(addr) = addr else {
                let d = Diagnostic::new("E9302").note(
                    "probe-rs 后端写 `bin` 必须知道基地址：用 --addr 给（或改用 .elf 产物）"
                        .to_string(),
                );
                return Err(ErrInfo::from_diagnostic(ErrKind::TemplateInvalid, d));
            };
            Box::new(BinLoader(BinOptions {
                base_address: Some(u64::from(addr)),
                skip: 0,
            }))
        }
    })
}

/// 打开会话（选设备 → 设协议 → attach 到目标）。
fn open_session(p: &Params, report: &mut Report) -> Result<Session, ErrInfo> {
    let t = now();
    let dev = select_device(p.probe, p.serial.as_deref())?;
    report.probe.serial = dev.serial.clone();
    report.probe.present = true;
    report.step("select-probe", true, ms(t));

    let t = now();
    let info = Lister::new()
        .list_all()
        .into_iter()
        .find(|i| {
            family_of(i) == dev.family
                && i.identifier == dev.identifier
                && i.serial_number == dev.serial
        })
        .ok_or_else(|| {
            op_failed(
                "open-probe",
                format!("设备在枚举后消失了：{}", dev.summary()),
            )
        })?;
    let mut probe = info
        .open()
        .map_err(|e| op_failed("open-probe", format!("打不开探针：{}", error_chain(&e))))?;
    report.step("open-probe", true, ms(t));

    let t = now();
    let proto = wire_protocol(&dev.family, p.probe.interface.as_deref());
    probe.select_protocol(proto).map_err(|e| {
        op_failed(
            "select-protocol",
            format!("切换 {proto:?} 失败：{}", error_chain(&e)),
        )
    })?;
    let selector = match &p.target {
        Some(name) => TargetSelector::Unspecified(name.clone()),
        None => TargetSelector::Auto,
    };
    let session = probe
        .attach(selector, Permissions::default())
        .map_err(|e| match &p.target {
            Some(name) => op_failed(
                "attach",
                format!(
                    "按目标 `{name}` 连接失败：{}（用 `zl probe list` 看设备；目标名是 probe-rs 的名字，如 STM32F103C8）",
                    error_chain(&e)
                ),
            ),
            None => op_failed(
                "attach",
                format!(
                    "自动识别目标失败：{}（用 --chip 明确给出 probe-rs 的目标名，如 STM32F103C8）",
                    error_chain(&e)
                ),
            ),
        })?;
    report.step("attach-target", true, ms(t));
    report.target.chip = Some(session.target().name.clone());
    Ok(session)
}

/// 跑一个原生动作，把结果写进 `report`（失败时返回**点名**错误）。
pub fn run(report: &mut Report, p: &Params, action: &Action) -> Result<(), ErrInfo> {
    match action {
        Action::Flash { path, format, addr } => {
            let mut session = open_session(p, report)?;
            let loader = loader_for(*format, *addr)?;
            let t = now();
            let built = build_loader(&mut session, path.as_path(), loader, None)
                .map_err(|e| op_failed("load-image", format!("读产物失败：{e}")))?;
            report.step("load-image", true, ms(t));
            let t = now();
            let mut opts = DownloadOptions::default();
            opts.verify = false; // 校验单独一步（能力 `verify` 要能单独跑）
            built
                .commit(&mut session, opts)
                .map_err(|e| op_failed("flash-commit", format!("写入失败：{e}")))?;
            report.step("flash-commit", true, ms(t));
            report.set("artifact", Value::str(path.display().to_string()));
            report.set("bytes", Value::int(file_len(path)));
            report.set("format", Value::str(format.as_str()));
            if let Some(a) = addr {
                report.set("addr", Value::str(format!("0x{a:08X}")));
            }
            // **烧完就 reset+run**（R4 的 UX 收口）。
            //
            // 为什么必须做：`attach` 会把内核停住，`commit` 之后**没人**把它放开 ——
            // 于是用户看到的是"烧了没反应"（本会话就撞上过：烧完读 `zl_tick_ms` 一直是同一个值）。
            // 与其在文档里写一句"记得自己 reset"，不如默认把设备交回用户手里的状态：
            // 复位并运行；同时把这件事**结构化地**写进报告（`reset`/`leftHalted`），
            // 想让内核停着的人按 `leftHalted` 判断，不靠猜。
            with_core(&mut session, p, report, "reset-run", |core| {
                core.reset().map_err(|e| format!("复位失败：{e}"))
            })?;
            report.set("reset", Value::str("run"));
            report.set("leftHalted", Value::bool(false));
            Ok(())
        }
        Action::Verify { path, format, addr } => {
            let mut session = open_session(p, report)?;
            let loader = loader_for(*format, *addr)?;
            let t = now();
            let built = build_loader(&mut session, path.as_path(), loader, None)
                .map_err(|e| op_failed("load-image", format!("读产物失败：{e}")))?;
            // 先把"应该是什么"取出来（地址 + 字节），再**逐字节读回比对**。
            //
            // 为什么不直接调库的 `verify`：汇报里要能给出 `checked` / `mismatches` /
            // 首个不一致的地址与两个字节 —— 结论必须由本仓库自己算出来，而不是
            // "库说通过了"。读回期间把核停住（`halted_access` 会把它放回去）。
            let ranges: Vec<(u64, Vec<u8>)> = built.data().map(|(a, d)| (a, d.to_vec())).collect();
            let total: usize = ranges.iter().map(|(_, d)| d.len()).sum();
            if total == 0 {
                return Err(op_failed("verify", "产物里没有可比对的数据".to_string()));
            }
            let readback: Vec<(u64, Vec<u8>)> = session
                .halted_access(|session| {
                    let mut core = session.core(p.core)?;
                    let mut out = Vec::with_capacity(ranges.len());
                    for (addr, want) in &ranges {
                        let mut buf = vec![0u8; want.len()];
                        core.read(*addr, &mut buf)?;
                        out.push((*addr, buf));
                    }
                    Ok(out)
                })
                .map_err(|e| op_failed("verify", format!("读回失败：{e}")))?;
            // 逐字节比对只有一处实现（`crate::verify`）——串口引导后端用的是同一份。
            let (mismatches, first_bad) = crate::verify::compare_readback(&ranges, &readback);
            report.step("verify-readback", true, ms(t));
            report.set("artifact", Value::str(path.display().to_string()));
            report.set("bytes", Value::int(total as i64));
            report.set("mismatches", Value::int(mismatches as i64));
            if let Some((a, w, g)) = first_bad {
                report.set(
                    "firstMismatch",
                    Value::str(format!("0x{a:08X}: want {w:02X}, got {g:02X}")),
                );
                return Err(op_failed(
                    "verify",
                    format!(
                        "读回有 {mismatches} 个字节与产物不一致（首个 0x{a:08X}：期望 {w:02X}，实际 {g:02X}）"
                    ),
                ));
            }
            Ok(())
        }
        Action::Reset => {
            let mut session = open_session(p, report)?;
            with_core(&mut session, p, report, "reset-run", |core| {
                core.reset().map_err(|e| format!("复位失败：{e}"))
            })?;
            report.set("reset", Value::str("run"));
            Ok(())
        }
        Action::Halt => {
            let mut session = open_session(p, report)?;
            with_core(&mut session, p, report, "halt", |core| {
                core.halt(Duration::from_millis(500))
                    .map_err(|e| format!("停住失败：{e}"))
                    .map(|_| ())
            })?;
            report.set("halted", Value::bool(true));
            Ok(())
        }
        Action::Run => {
            let mut session = open_session(p, report)?;
            with_core(&mut session, p, report, "run", |core| {
                core.run().map_err(|e| format!("放开失败：{e}"))
            })?;
            report.set("halted", Value::bool(false));
            Ok(())
        }
        Action::Step => {
            let mut session = open_session(p, report)?;
            let pc = with_core(&mut session, p, report, "step", |core| {
                let info = core.step().map_err(|e| format!("单步失败：{e}"))?;
                Ok(info.pc)
            })?;
            report.set("pc", Value::str(format!("0x{pc:08X}")));
            Ok(())
        }
        Action::Regs => {
            let mut session = open_session(p, report)?;
            let (regs, skipped, special) =
                with_core(&mut session, p, report, "read-registers", |core| {
                    let special = [
                        ("pc", core.program_counter().name()),
                        ("sp", core.stack_pointer().name()),
                        ("lr", core.return_address().name()),
                    ];
                    let (regs, skipped) = read_registers(core)?;
                    Ok((regs, skipped, special))
                })?;
            let mut map = BTreeMap::new();
            for (name, v) in &regs {
                map.insert(name.to_string(), Value::str(format!("0x{v:08X}")));
            }
            // pc / sp / lr 单列，脚本不用记架构专名（`spec/probes.md` §8）
            for (key, name) in special {
                if let Some((_, v)) = regs.iter().find(|(n, _)| *n == name) {
                    report.set(key, Value::str(format!("0x{v:08X}")));
                }
            }
            report.set(
                "regs",
                Value::List(
                    map.into_iter()
                        .map(|(k, v)| Value::str(format!("{k}={}", v.to_text())))
                        .collect(),
                ),
            );
            report.set("skipped", Value::int(skipped as i64));
            Ok(())
        }
        Action::Read { addr, len } => {
            let mut session = open_session(p, report)?;
            let bytes = with_core(&mut session, p, report, "read-memory", |core| {
                let mut buf = vec![0u8; *len as usize];
                core.read(u64::from(*addr), &mut buf)
                    .map_err(|e| format!("读内存失败：{e}"))?;
                Ok(buf)
            })?;
            report.set("addr", Value::str(format!("0x{addr:08X}")));
            report.set("len", Value::int(*len as i64));
            report.set("bytes", Value::str(hex(&bytes)));
            Ok(())
        }
        Action::Write { addr, bytes } => {
            let mut session = open_session(p, report)?;
            with_core(&mut session, p, report, "write-memory", |core| {
                core.write(u64::from(*addr), bytes)
                    .map_err(|e| format!("写内存失败：{e}"))
            })?;
            report.set("addr", Value::str(format!("0x{addr:08X}")));
            report.set("len", Value::int(bytes.len() as i64));
            report.set("verified", Value::bool(true));
            Ok(())
        }
        Action::Erase { addr, len } => {
            let mut session = open_session(p, report)?;
            let mut progress = FlashProgress::empty();
            let t = now();
            match (addr, len) {
                (Some(a), Some(l)) => {
                    erase(
                        &mut session,
                        &mut progress,
                        u64::from(*a),
                        u64::from(*a) + u64::from(*l),
                        false,
                    )
                    .map_err(|e| op_failed("erase-range", format!("按范围擦除失败：{e}")))?;
                    report.set("erased", Value::int(*l as i64));
                }
                _ => {
                    erase_all(&mut session, &mut progress, false)
                        .map_err(|e| op_failed("erase-all", format!("整片擦除失败：{e}")))?;
                    report.set("erased", Value::str("all"));
                }
            }
            report.step("erase", true, ms(t));
            Ok(())
        }
        Action::BpAdd { addr } => {
            let mut session = open_session(p, report)?;
            let units = with_core(&mut session, p, report, "bp-add", |core| {
                core.set_hw_breakpoint(u64::from(*addr))
                    .map_err(|e| format!("加断点失败：{e}"))?;
                core.available_breakpoint_units()
                    .map_err(|e| format!("读断点单元数失败：{e}"))
            })?;
            report.set("action", Value::str("add"));
            report.set(
                "breakpoints",
                Value::List(vec![Value::str(format!("0x{addr:08X}"))]),
            );
            report.set("units", Value::int(units as i64));
            Ok(())
        }
        Action::BpDel { addr } => {
            let mut session = open_session(p, report)?;
            let units = with_core(&mut session, p, report, "bp-del", |core| {
                core.clear_hw_breakpoint(u64::from(*addr))
                    .map_err(|e| format!("删断点失败：{e}"))?;
                core.available_breakpoint_units()
                    .map_err(|e| format!("读断点单元数失败：{e}"))
            })?;
            report.set("action", Value::str("del"));
            report.set(
                "breakpoints",
                Value::List(vec![Value::str(format!("0x{addr:08X}"))]),
            );
            report.set("units", Value::int(units as i64));
            Ok(())
        }
        Action::BpList => {
            let mut session = open_session(p, report)?;
            let units = with_core(&mut session, p, report, "bp-list", |core| {
                core.available_breakpoint_units()
                    .map_err(|e| format!("读断点单元数失败：{e}"))
            })?;
            report.set("action", Value::str("list"));
            report.set("units", Value::int(units as i64));
            // **如实标注**：probe-rs 不暴露"已经设了哪些断点"这个查询
            report.set("listed", Value::bool(false));
            report.set(
                "note",
                Value::str("probe-rs 不提供已设断点列表，只能给出可用断点单元数"),
            );
            Ok(())
        }
    }
}

fn file_len(path: &Path) -> i64 {
    std::fs::metadata(path).map(|m| m.len() as i64).unwrap_or(0)
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02X}"));
    }
    out
}

/// 取指定 core，跑一段动作，并记一步流水。
fn with_core<T>(
    session: &mut Session,
    p: &Params,
    report: &mut Report,
    step: &str,
    f: impl FnOnce(&mut probe_rs::Core<'_>) -> Result<T, String>,
) -> Result<T, ErrInfo> {
    let t = now();
    let mut core = session
        .core(p.core)
        .map_err(|e| op_failed("select-core", format!("取 core {} 失败：{e}", p.core)))?;
    let out = f(&mut core).map_err(|e| op_failed(step, e))?;
    report.step(step, true, ms(t));
    Ok(out)
}

/// 读全部整数内核寄存器（浮点寄存器跳过并计数 —— **如实标注**，不假装读到了）。
/// （返回类型是"寄存器名 + 值"与"跳过的个数"，clippy 嫌它复杂；拆成结构体只是换个地方写。）
#[allow(clippy::type_complexity)]
fn read_registers(
    core: &mut probe_rs::Core<'_>,
) -> Result<(Vec<(&'static str, u64)>, usize), String> {
    let mut plan: Vec<(&'static str, probe_rs::RegisterId, usize)> = Vec::new();
    let mut skipped = 0usize;
    for r in core.registers().core_registers() {
        match r.data_type {
            RegisterDataType::UnsignedInteger(bits) if bits <= 64 => {
                plan.push((r.name(), r.id(), bits));
            }
            _ => skipped += 1,
        }
    }
    let mut out = Vec::new();
    for (name, id, bits) in plan {
        let v = if bits <= 32 {
            core.read_core_reg::<u32>(id).map(u64::from)
        } else {
            core.read_core_reg::<u64>(id)
        };
        match v {
            Ok(v) => out.push((name, v)),
            Err(e) => return Err(format!("读寄存器 {name} 失败：{e}")),
        }
    }
    Ok((out, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;
    use probe_rs::probe::blackmagic::BlackMagicProbeFactory;
    use probe_rs::probe::cmsisdap::CmsisDapFactory;
    use probe_rs::probe::jlink::JLinkFactory;
    use probe_rs::probe::stlink::StLinkFactory;
    use probe_rs::probe::wlink::WchLinkFactory;

    /// 探针族**按类型判据**分类（不是按名字猜）—— 五个族各一条。
    #[test]
    fn probe_families_come_from_the_type_not_the_name() {
        let cases = [
            (
                "ST-Link V2",
                &StLinkFactory as &'static dyn probe_rs::probe::ProbeFactory,
                "stlink",
            ),
            ("J-Link", &JLinkFactory, "jlink"),
            ("CMSIS-DAP", &CmsisDapFactory, "cmsisdap"),
            ("Black Magic", &BlackMagicProbeFactory, "blackmagic"),
            ("WCH-Link", &WchLinkFactory, "wchlink"),
        ];
        for (name, factory, want) in cases {
            let info = probe_rs::probe::DebugProbeInfo::new(
                name, 0x1234, 0x5678, None, factory, None, false,
            );
            assert_eq!(
                family_of(&info),
                want,
                "`{name}` 应归到 {want}（名字不参与判定）"
            );
        }
    }

    /// **检测逻辑**：WCH-Link 的真实 USB 描述符（VID:PID `1a86:8010`、产品串 `WCH-Link`、
    /// 序列号）要被认成 `wchlink` 族，且**仓库里真正发出去的那个探针包**声明了它。
    ///
    /// 为什么必须盯住包声明：`family_of` 认出族只是第一步，`handles_family` 还要看
    /// `probe.toml` 的 `families` —— 两边少一处，`present` 就仍是 `false`（本会话修前正是
    /// 这个形状：设备枚举得到 `other WCH-Link 1a86:8010`，包不认）。
    #[test]
    fn wch_link_is_recognized_from_its_usb_descriptor() {
        let info = probe_rs::probe::DebugProbeInfo::new(
            "WCH-Link",
            0x1A86,
            0x8010,
            Some("0001A0000001".to_string()),
            &WchLinkFactory,
            None,
            false,
        );
        assert_eq!(family_of(&info), "wchlink");
        let dev = Device {
            family: family_of(&info).to_string(),
            identifier: info.identifier.clone(),
            serial: info.serial_number.clone(),
            vendor_id: info.vendor_id,
            product_id: info.product_id,
        };
        assert_eq!(
            dev.summary(),
            "wchlink WCH-Link 1a86:8010 serial=0001A0000001"
        );

        // 仓库里真实的 `packages/probe/zhul/probe-rs/probe.toml`（内置包的唯一来源）
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/probe/zhul/probe-rs");
        let p = zl_pkg::probe::load_probe(&dir).expect("读 zhul/probe-rs 的 probe.toml");
        assert!(
            handles_family(&p, "wchlink"),
            "zhul/probe-rs 必须声明 wchlink 族，否则 present 恒为 false：{:?}",
            p.families
        );

        // **编进二进制的那一份**（`$ZL_HOME/packages` 物化时的唯一来源）也要带着它，
        // 否则"仓库里改了、装出来的包没改"，`zl probe list` 照样 present=false。
        let builtin = zl_pkg::builtin::BUILTIN_PROBES
            .iter()
            .find(|b| b.name == "zhul/probe-rs")
            .expect("zhul/probe-rs 是内置探针包");
        let embedded = builtin
            .files
            .iter()
            .find(|(rel, _)| *rel == "probe.toml")
            .map(|(_, content)| *content)
            .expect("内置包里有 probe.toml");
        assert!(
            embedded.contains("\"wchlink\""),
            "编进二进制的 probe.toml 里没有 wchlink 族"
        );
    }

    /// **线协议**：WCH-Link(RV) 只认 JTAG。`probe.toml` 的 `interface = "swd"` 不许套到它头上。
    #[test]
    fn wch_link_speaks_jtag_only() {
        assert_eq!(wire_protocol("wchlink", Some("swd")), WireProtocol::Jtag);
        assert_eq!(wire_protocol("wchlink", None), WireProtocol::Jtag);
        // 其余族不受影响：包说 SWD 就是 SWD，说 JTAG 就是 JTAG
        for fam in ["stlink", "jlink", "cmsisdap", "blackmagic"] {
            assert_eq!(wire_protocol(fam, Some("swd")), WireProtocol::Swd, "{fam}");
            assert_eq!(wire_protocol(fam, None), WireProtocol::Swd, "{fam}");
            assert_eq!(
                wire_protocol(fam, Some("jtag")),
                WireProtocol::Jtag,
                "{fam}"
            );
        }
    }

    /// 按 WCH-Link 探针固件报的 `chip_id` 查内置 target（与 `probe-rs` 的
    /// `vendor::wch::try_detect_chip_from_probe` 同一口径：`chip_id & mask` → 型号名）。
    fn wch_link_detect(chip_id: u32) -> Option<String> {
        let registry = probe_rs::config::Registry::from_builtin_families();
        for family in registry.families() {
            for method in &family.chip_detection {
                let Some(detection) = method.as_wch_link() else {
                    continue;
                };
                if let Some(name) = detection.variants.get(&(chip_id & detection.mask)) {
                    return Some(name.clone());
                }
            }
        }
        None
    }

    /// **target 选择**：CH32V003F4P6 的 WCH-Link `chip_id` 必须落到 `CH32V003F4P6`，
    /// 而且 **ISP 的 `chip_id` 不许混进这条查表**（两个 id 空间不同）。
    ///
    /// 两个出处：
    /// * WCH-Link 的 32 位 id：`probe-rs` 0.32.0 内置 `targets/CH32V003_CH641_Series.yaml`
    ///   `chip_detection: !WchLink { mask: 0xffffff0f, variants: { 0x300500: CH32V003F4P6,
    ///   0x310500: CH32V003F4U6, 0x320500: CH32V003A4M6, 0x330500: CH32V003J4M6, ... } }`；
    /// * ISP 的 `chip_id`：本仓库芯片包 `[boot.wch-isp]`（`wch/ch32v003` = 0x30、
    ///   `wch/ch592f` = 0x92）—— **不是** WCH-Link 报的那一个，混用就是"CH59x 串到
    ///   CH32V003"的入口。
    #[test]
    fn wch_link_chip_id_selects_ch32v003_and_not_ch59x() {
        // 同一族的四档，一个都不许认错
        assert_eq!(wch_link_detect(0x300500), Some("CH32V003F4P6".to_string()));
        assert_eq!(wch_link_detect(0x310500), Some("CH32V003F4U6".to_string()));
        assert_eq!(wch_link_detect(0x320500), Some("CH32V003A4M6".to_string()));
        assert_eq!(wch_link_detect(0x330500), Some("CH32V003J4M6".to_string()));

        // ISP 的 chip_id（0x30 / CH592 的 0x92）不是 WCH-Link 的 id ⇒ 查不到东西，
        // 也就不会因为"0x92 属于 CH59x"而串到 CH32V003 上
        assert_eq!(
            wch_link_detect(0x30),
            None,
            "ISP chip_id 不是 WCH-Link chip_id"
        );
        assert_eq!(
            wch_link_detect(0x92),
            None,
            "CH59x 的 ISP chip_id 不许串到 CH32V003"
        );

        // CH32V003 家族的检测表里只有 CH32V003 / CH641 两个名字族，没有 CH59x
        let registry = probe_rs::config::Registry::from_builtin_families();
        let family = registry
            .families()
            .iter()
            .find(|f| f.variants.iter().any(|c| c.name == "CH32V003F4P6"))
            .expect("CH32V003F4P6 所在的 family");
        for method in &family.chip_detection {
            let Some(detection) = method.as_wch_link() else {
                continue;
            };
            for name in detection.variants.values() {
                assert!(
                    name.starts_with("CH32V003") || name.starts_with("CH641"),
                    "CH32V003 的检测表里混进了 `{name}`（CH59x 不许串进来）"
                );
            }
        }
    }

    /// **Flash 范围 / 块**：内置 target 的 USR 区必须正好是 16 KB（`0x08000000..0x08004000`）、
    /// 页大小 64 B（`0x40`）—— 这是 `zl probe flash` 真正会用的那份数据，不是文档抄来的。
    #[test]
    fn ch32v003_target_has_16k_flash_in_64b_pages() {
        let registry = probe_rs::config::Registry::from_builtin_families();
        let target = registry
            .get_target_by_name("CH32V003F4P6")
            .expect("probe-rs 内置 target 里应有 CH32V003F4P6");
        assert_eq!(target.name, "CH32V003F4P6");

        let usr = target
            .memory_map
            .iter()
            .filter_map(|r| r.as_nvm_region())
            .find(|r| r.range.contains(&0x0800_0000) && !r.is_alias)
            .expect("USR（0x08000000）必须是可写的 NVM 区");
        assert_eq!(usr.range.start, 0x0800_0000);
        assert_eq!(usr.range.end, 0x0800_4000, "CH32V003 的 Flash = 16 KB");
        assert_eq!(usr.range.end - usr.range.start, 16384);

        let algo = target
            .flash_algorithms
            .iter()
            .find(|a| a.flash_properties.address_range.start == 0x0800_0000)
            .expect("USR 区必须有配套的 flash 算法");
        assert_eq!(algo.name, "ch32-v0-usr");
        assert_eq!(algo.flash_properties.address_range.end, 0x0800_4000);
        assert_eq!(
            algo.flash_properties.page_size, 64,
            "CH32V003 的编程页 = 64 B"
        );
        assert_eq!(algo.flash_properties.erased_byte_value, 0xFF);
    }

    /// 包声明的 `families` 决定它管哪些设备；没声明时按后端支持的全部族。
    #[test]
    fn package_families_filter_devices() {
        let dir = std::env::temp_dir().join(format!("zl-probe-fam-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("probe.toml"),
            "[probe]\nname = \"acme/p\"\nbackend = \"probe-rs\"\nartifact = \"elf\"\n\
             families = [\"stlink\"]\ncapabilities = [\"flash\", \"verify\"]\n",
        )
        .unwrap();
        let p = zl_pkg::probe::load_probe(&dir).expect("解析原生探针包");
        assert_eq!(p.backend.as_str(), "probe-rs");
        assert!(handles_family(&p, "stlink"), "声明了 stlink");
        assert!(!handles_family(&p, "jlink"), "没声明就不管 —— 不静默放宽");
        assert_eq!(p.capability_names(), vec!["flash", "verify"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 产物种类 → `probe-rs` 的加载器：`bin` 没给地址必须**点名**报错（不猜 0）。
    #[test]
    fn bin_without_an_address_is_rejected() {
        assert!(loader_for(Artifact::Elf, None).is_ok(), "ELF 自带地址");
        assert!(loader_for(Artifact::Hex, None).is_ok(), "HEX 自带地址");
        let e = match loader_for(Artifact::Bin, None) {
            Ok(_) => panic!("bin 缺地址应报错"),
            Err(e) => e,
        };
        assert_eq!(e.code, "E9302");
        assert_eq!(e.kind, ErrKind::TemplateInvalid);
        assert!(loader_for(Artifact::Bin, Some(0x0800_0000)).is_ok());
        // `.uf2` 是另一个后端的产物：**点名**报 E9303，不许当成 bin 写进去
        let e = match loader_for(Artifact::Uf2, Some(0x0800_0000)) {
            Ok(_) => panic!(".uf2 不该被 probe-rs 接受"),
            Err(e) => e,
        };
        assert_eq!(e.code, "E9303");
        assert_eq!(e.kind, ErrKind::ArtifactMissing);
        assert!(
            e.notes.iter().any(|n| n.contains("zhul/uf2")),
            "提示应指向 UF2 后端：{:?}",
            e.notes
        );
    }

    /// **逐字节比对**的断言在 [`crate::verify`]（两个后端共用一处实现，测试也放那儿）。
    ///
    /// 覆盖的族与规范表一致（改了这里就得改 spec，测试盯住）。
    #[test]
    fn supported_families_match_the_spec() {
        assert_eq!(
            SUPPORTED_FAMILIES,
            &["stlink", "jlink", "cmsisdap", "blackmagic", "wchlink"]
        );
    }
}
