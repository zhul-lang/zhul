//! `zl probe flash / verify / reset` 的 **STC USB-ISP 会话**（命令面在 `zl`，协议在 `crate`）。
//!
//! 动手之前的顺序（一条都不能少，也不能调换）：
//! ① 产物（`.hex` 走 Intel HEX 解析，`.bin` 直接读）→ ② 地址与 Flash 范围
//! → ③ `--dry-run` 到此为止（**连 USB 都不打开**）→ ④ 枚举并打开 HID
//! （`34BF:1001`，有界轮询等用户进下载模式）→ ⑤ `INIT` 校验芯片 ID = `0xF784`
//! → ⑥ `BAUD_SET` + `BAUD_CHECK`（参考实现的握手；真机上省掉它 `ERASE` 没应答）
//! → ⑦ `ERASE` → ⑧ 逐块 `WRITE` → ⑨ `EXIT`。
//!
//! **失败不发 `EXIT`**：中途任何一步失败，芯片留在 ISP 里，`P3.2` 接地 + 重新上电即可重来
//! （Bootloader 在系统 ROM 里，不会变砖）。
//!
//! **不写选项字节**：`OPTIONS 0x04` 一个字节都不发，报告里固定 `optionsTouched = false`。
//!
//! ## 关于 `verify`（如实写，别读成"读回一致"）
//!
//! 这套协议**没有读 Flash 的命令**（`stc8usb.py` v0.2 的 8 条命令里没有，第二实现 stcgal 也没有）
//! ⇒ `verify` 能做的只有两件事：**复核芯片身份**（再发一次 `INIT`，看 ID/型号）
//! 与**复核写应答**（每块 `data[0] == 02`）。报告里 `readbackChecked = false`、
//! `mismatches` 的语义写清是"应答不符的块数"。**绝不**把"写命令返回 02"说成"读回一致"。

use std::path::PathBuf;
use std::time::Instant;

use zl_probe_core::facts::ChipInfo;
use zl_probe_core::report::{ErrInfo, ErrKind, Report, Value};
use zl_probe_core::session::{Request, diag_usage, err, outside_flash, read_artifact};

use crate::{
    DEFAULT_POLL, DeviceInfo, HidTransport, Isp, PAGE_SIZE, PID, SessionPlan, TARGET, VID, hex,
    report_frames, session_plan, unsupported,
};

/// 本次动作要做的事。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// `flash`：`INIT` → `ERASE` → 逐块 `WRITE` → `EXIT`。
    Flash,
    /// `verify`：只做 `INIT` 身份复核 + 重算帧计划（**协议没有读回**）。
    Verify,
}

/// 跑一次 `flash` / `verify` / `reset`（`zl` 只递命令面与芯片事实）。
pub fn run(req: &Request<'_>, chip: Option<&ChipInfo>, report: &mut Report) -> Result<(), ErrInfo> {
    fill_protocol(report);
    match req.cap {
        "flash" => flash(req, chip, report, Mode::Flash),
        "verify" => flash(req, chip, report, Mode::Verify),
        "reset" => reset(req, report),
        other => Err(unsupported(
            format!(
                "STC USB-ISP 只做 `flash` / `verify` / `reset`；`{other}` 需要读 Flash 或调试通道 —— \
                 这套协议没有读 Flash 的命令（参考实现 stc8usb.py v0.2 的 8 条命令里没有），\
                 也没有调试通道"
            ),
            "stc-usb-readback",
        )),
    }
}

/// 与具体动作无关的协议事实（dry-run 与真跑**同一份**）。
fn fill_protocol(report: &mut Report) {
    report.set("protocol", Value::str("stc-usb"));
    report.set("backend", Value::str("usb-hid"));
    report.set("vid", Value::str(format!("0x{VID:04X}")));
    report.set("pid", Value::str(format!("0x{PID:04X}")));
    report.set("hidReportSize", Value::int(64));
    report.set("frameFormat", Value::str(FRAME_FORMAT));
    report.set("pageSize", Value::int(PAGE_SIZE as i64));
    report.set("writeChunk", Value::int(PAGE_SIZE as i64));
    report.set("optionsTouched", Value::bool(false));
    report.set("readbackChecked", Value::bool(false));
    report.set("verifiedOnHardware", Value::bool(false));
    report.set(
        "framesSource",
        Value::str(
            "stc8usb.py v0.2（Stefan Wagner/wagiminator，MIT，commit f72f516，SHA-256 3490bc64…）\
             的 transmit/receive/connect/erase/writeflash/disconnect；真机 INIT 请求与应答逐字节交叉验证（docs/15 §S69）",
        ),
    );
}

/// 帧格式的一句话（报告与 help 同源）。
const FRAME_FORMAT: &str = "46 B9 | code(6A 主机 / 68 芯片) | size(2 大端 = data 长度 + 6) | data | parity(2 大端) | 16；\
     一个 HID 报告 64 B，帧尾补 00";

// ───────────────────────────── flash / verify ─────────────────────────────

fn flash(
    req: &Request<'_>,
    chip: Option<&ChipInfo>,
    report: &mut Report,
    mode: Mode,
) -> Result<(), ErrInfo> {
    // ① 产物：`.hex` 走 Intel HEX 解析（带校验和），`.bin` 直接读。
    let t = Instant::now();
    let (path, image, origin) = load_image(req)?;
    report.target.chip = Some(TARGET.name.to_string());
    report.set("artifact", Value::str(path.display().to_string()));
    report.set("imageBytes", Value::int(image.len() as i64));
    report.step("load-artifact", true, t.elapsed().as_millis() as u64);

    // ② 地址与 Flash 范围：**不跳过**（拿不到范围就按参考实现的 65024 B，但芯片包给了就取小的）
    let t = Instant::now();
    let addr = u16::try_from(origin).map_err(|_| {
        diag_usage(
            &format!("起始地址 0x{origin:08X} 超过 8051 的 16 位程序空间"),
            Some("STC8H8K64U 的程序空间是 0000H..FFFFH（64 KB）".to_string()),
        )
    })?;
    let plan = session_plan(addr, &image, PAGE_SIZE);
    let limit = flash_limit(chip);
    let end = u32::from(addr) + plan.padded_bytes as u32;
    if end > limit {
        return Err(outside_flash(format!(
            "镜像 {} B（补 FF 到 {} B）从 0x{addr:04X} 起会写到 0x{:04X}，越过 STC8H8K64U 的 \
             用户 Flash 末尾 0x{limit:04X}（参考实现 stc8usb.py 的 `flash_size = 65024`；\
             芯片包给的 Flash 范围也要对得上）",
            image.len(),
            plan.padded_bytes,
            end
        )));
    }
    report.set("flashLimit", Value::int(i64::from(limit)));
    report.set("addr", Value::str(format!("0x{addr:04X}")));
    report.set(
        "addrSource",
        Value::str(if req.addr.is_some() {
            "--addr（命令行覆盖）"
        } else if path.extension().and_then(|e| e.to_str()) == Some("hex") {
            "Intel HEX 里最低的数据记录地址"
        } else {
            "缺省 0x0000（.bin 没有地址信息）"
        }),
    );
    report.set("bytes", Value::int(plan.padded_bytes as i64));
    report.set("chunks", Value::int(plan.blocks() as i64));
    // 计划在 dry-run 与真跑里**同一份**（`SessionPlan::text()`），不两处各写一套
    report.set("plan", Value::str(plan.text()));
    report.step("check-range", true, t.elapsed().as_millis() as u64);

    // ③ `--dry-run`：只打印计划，**不开 USB**
    if req.dry_run {
        report.set("dryRun", Value::bool(true));
        report.set(
            "framePlan",
            Value::List(plan.frames.iter().map(|f| Value::str(f.line())).collect()),
        );
        report.set(
            "frameHex",
            Value::List(
                plan.frames
                    .iter()
                    .map(|f| Value::str(format!("{} = [{}]", f.name, hex(&f.frame))))
                    .collect(),
            ),
        );
        report.step("dry-run", true, 0);
        if req.text {
            println!("将执行：{}", plan.text());
            for f in &plan.frames {
                println!("  {}", f.line());
            }
        }
        return Ok(());
    }

    // ④～⑧ 真跑
    real_session(req, &plan, &image, mode, report)
}

/// 读产物：返回（路径、字节、起始地址）。
fn load_image(req: &Request<'_>) -> Result<(PathBuf, Vec<u8>, u32), ErrInfo> {
    let path = req.artifact_path()?.ok_or_else(|| {
        err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some("能力 `flash` / `verify` 需要产物，但没给".to_string()),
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
        .to_ascii_lowercase();
    match ext.as_str() {
        "hex" => {
            let text = std::fs::read_to_string(&path).map_err(|e| {
                err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some(format!("读产物 {} 失败：{e}", path.display())),
                )
            })?;
            let image = crate::hex::parse(&text).map_err(|e| {
                err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[("want", "hex")],
                    Some(format!(
                        "{} 不是合法的 Intel HEX：{e}（每条记录都核校验和；\
                         有洞的镜像本后端不替你补，先 gap-fill）",
                        path.display()
                    )),
                )
            })?;
            // `.hex` 自带地址；`--addr` 给了就**覆盖**（并在报告里写出来），否则用文件里的起点。
            Ok((path, image.bytes, req.addr.unwrap_or(image.origin)))
        }
        "bin" => {
            let bytes = read_artifact(&path)?;
            if bytes.is_empty() {
                return Err(err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some(format!("产物是空的：{}", path.display())),
                ));
            }
            // `.bin` 没有地址信息：起始地址由 `--addr` 给（缺省 0）。
            Ok((path, bytes, req.addr.unwrap_or(0)))
        }
        other => Err(err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[("want", "hex"), ("got", other)],
            Some(format!(
                "STC USB-ISP 吃 `.hex`（Intel HEX，带地址与校验和）或 `.bin`（配 `--addr`）；\
                 收到 .{other}"
            )),
        )),
    }
}

/// 用户 Flash 的可写上限：芯片包给了范围就取 `min(芯片包, 参考实现 65024)`，否则取 65024。
fn flash_limit(chip: Option<&ChipInfo>) -> u32 {
    match chip {
        Some(c) if c.len != 0 => (c.origin + c.len).min(TARGET.flash_size),
        _ => TARGET.flash_size,
    }
}

// ───────────────────────────── 真跑 ─────────────────────────────

#[cfg(target_os = "macos")]
fn real_session(
    _req: &Request<'_>,
    plan: &SessionPlan,
    image: &[u8],
    mode: Mode,
    report: &mut Report,
) -> Result<(), ErrInfo> {
    use crate::{TransportError, hardware_absent};

    let t = Instant::now();
    let link = match crate::iohid::Transport::open(VID, PID, DEFAULT_POLL) {
        Ok(l) => l,
        Err(e) => {
            report.step("open-usb", false, t.elapsed().as_millis() as u64);
            let (reason, note) = match e {
                TransportError::Absent(m) => ("no-device", m),
                TransportError::Timeout { ms } => (
                    "no-device",
                    format!("{ms} ms 内没有找到 USB-ISP 设备（34BF:1001）"),
                ),
                TransportError::Io(m) => ("io", m),
            };
            return Err(hardware_absent(
                reason,
                format!(
                    "{note}\n进下载模式：拔掉 USB（和所有供电）→ **P3.2 接地** → 重新上电 → \
                     松开 P3.2。STC8H 手册 §5.1.2（PDF p.150 / 印刷 p.128）说这就是硬件 USB-ISP \
                     的进入方式；进了以后设备名是 `USB-ISP`（HID）"
                ),
                &[("pid", Value::str(format!("0x{PID:04X}")))],
            ));
        }
    };
    report.step("open-usb", true, t.elapsed().as_millis() as u64);
    report.probe.present = true;
    report.set("usbProduct", Value::str(link.product().to_string()));
    report.set(
        "usbManufacturer",
        Value::str(link.manufacturer().to_string()),
    );

    let mut isp = Isp::new(link);
    let res = session(&mut isp, plan, image, mode, report);
    // **无论成败都把每帧字节账写进报告**（不假装什么都没发生）
    report_frames(report, &isp);
    if let Some(info) = isp.info() {
        fill_device(report, info);
    }
    match &res {
        Ok(()) => report.set("verifiedOnHardware", Value::bool(true)),
        Err(_) => report.set("lastCommand", Value::str(last_name(&isp))),
    }
    res
}

#[cfg(not(target_os = "macos"))]
fn real_session(
    _req: &Request<'_>,
    _plan: &SessionPlan,
    _image: &[u8],
    _mode: Mode,
    _report: &mut Report,
) -> Result<(), ErrInfo> {
    Err(unsupported(
        "STC USB-ISP 后端用 macOS 的 IOKit IOHID 打开 `34BF:1001`；当前平台没有这条路径\
         （Linux 的 hidraw 没实现，按纪律也不引第三方 crate）"
            .to_string(),
        "usb-hid-macos",
    ))
}

/// 会话本体：`INIT` → `ERASE` → 逐块 `WRITE` → `EXIT`（verify 模式只做 `INIT`）。
fn session<T: HidTransport>(
    isp: &mut Isp<T>,
    plan: &SessionPlan,
    image: &[u8],
    mode: Mode,
    report: &mut Report,
) -> Result<(), ErrInfo> {
    // ⑤ INIT：芯片 ID 必须 = 0xF784（不符 ⇒ E9321 + reason=chip-id-mismatch）
    let t = Instant::now();
    let info = match isp.init(Some(TARGET.id)) {
        Ok(i) => i,
        Err(e) => {
            report.step("init", false, t.elapsed().as_millis() as u64);
            return Err(e);
        }
    };
    report.step("init", true, t.elapsed().as_millis() as u64);
    report.set("chipId", Value::str(format!("0x{:04X}", info.id)));
    report.set("chipName", Value::str(info.name.clone()));
    report.set("fosc", Value::str(info.fosc_string()));
    report.set("deviceVersion", Value::str(info.version_string()));
    report.set("initPayload", Value::str(hex(&info.payload)));

    if mode == Mode::Verify {
        // 协议没有读回：能复核的只有"芯片身份 + 帧计划"。
        report.set("verifyMode", Value::str("identity"));
        report.set("mismatches", Value::int(0));
        report.set(
            "mismatchesScope",
            Value::str("芯片身份（INIT 应答的 ID/型号）；**不是** Flash 内容的逐字节比对"),
        );
        report.set("blocksPlanned", Value::int(plan.blocks() as i64));
        report.set("plan", Value::str(plan.text()));
        report.set(
            "note",
            Value::str(
                "这套协议没有读 Flash 的命令（stc8usb.py v0.2 的 8 条命令里没有，stcgal 也没有）\
                 ⇒ `verify` 只复核芯片身份与帧计划；`readbackChecked=false` 明写。\
                 没有发 ERASE / WRITE / EXIT：芯片仍在下载模式，重新上电即运行原程序",
            ),
        );
        return Ok(());
    }

    // ⑥ 进入可编程状态：BAUD_SET + BAUD_CHECK（参考实现 `connect()` 的固定两步）
    let t = Instant::now();
    if let Err(e) = isp.handshake() {
        report.step("baud-handshake", false, t.elapsed().as_millis() as u64);
        return Err(e);
    }
    report.step("baud-handshake", true, t.elapsed().as_millis() as u64);
    report.set("baudSet", Value::bool(true));
    report.set("baudCheck", Value::bool(true));
    report.set(
        "baudHandshakeNote",
        Value::str(
            "照参考实现 stc8usb.py 的 `connect()`：INIT 之后发 dummy BAUD_SET（01 00 00 00 00 00 00 80）\
             与 BAUD_CHECK（05 00 00 5A A5）。真机上**只发 INIT 就 ERASE 收不到应答**（docs/15 §S69）",
        ),
    );

    // ⑦ ERASE：整片用户 Flash（不碰选项字节）
    let t = Instant::now();
    if let Err(e) = isp.erase() {
        report.step("erase", false, t.elapsed().as_millis() as u64);
        return Err(e);
    }
    report.step("erase", true, t.elapsed().as_millis() as u64);
    report.set(
        "eraseScope",
        Value::str("整片用户 Flash（03 00 00 5A A5，参考实现 erase()）；**不碰选项字节**"),
    );

    // ⑧ 逐块 WRITE：第一块 0x32，其后 0x02
    let t = Instant::now();
    let summary = match isp.write_flash(plan.addr, image, plan.chunk) {
        Ok(s) => s,
        Err(e) => {
            report.step("program", false, t.elapsed().as_millis() as u64);
            return Err(e);
        }
    };
    report.step("program", true, t.elapsed().as_millis() as u64);
    report.set("bytes", Value::int(summary.padded_bytes as i64));
    report.set("chunks", Value::int(summary.blocks as i64));
    report.set(
        "writtenBlocks",
        Value::List(
            summary
                .chunks
                .iter()
                .map(|(at, len, cmd)| Value::str(format!("0x{at:04X} {} B cmd={cmd:02X}", len)))
                .collect(),
        ),
    );
    report.set("verifyMode", Value::str("ack"));
    report.set("mismatches", Value::int(0));
    report.set(
        "mismatchesScope",
        Value::str("写命令应答（每块 data[0] == 02；不符会直接失败，不会记成 0）"),
    );
    report.set(
        "note",
        Value::str(
            "这套协议**没有读 Flash 的命令** ⇒ 没有逐字节读回对账（readbackChecked=false）。\
             `mismatches=0` 只代表每一块的写应答都是 `02`。烧完 `FF EXIT` 让芯片跑用户程序；\
             若失败，芯片留在 ISP 里，P3.2 接地 + 重新上电即可重来（不会变砖）",
        ),
    );

    // ⑨ EXIT：**只在成功路径发**（失败不发，让芯片留在 ISP 里可重来）
    let t = Instant::now();
    if let Err(e) = isp.exit() {
        report.step("exit", false, t.elapsed().as_millis() as u64);
        return Err(e);
    }
    report.step("exit", true, t.elapsed().as_millis() as u64);
    Ok(())
}

/// INIT 解出来的设备事实（报告字段）。
fn fill_device(report: &mut Report, info: &DeviceInfo) {
    report.set("chipId", Value::str(format!("0x{:04X}", info.id)));
    report.set("chipName", Value::str(info.name.clone()));
    report.set("fosc", Value::str(info.fosc_string()));
    report.set("deviceVersion", Value::str(info.version_string()));
    report.set("optionsSnapshot", Value::str(hex(&info.options)));
    report.set(
        "optionsSnapshotNote",
        Value::str(
            "INIT 应答里的选项字节**快照**（只读，参考实现镜像 v0.1 的 reply[9:12]+reply[15:17]）；\
             本后端**不发** OPTIONS(0x04)，不写选项字节",
        ),
    );
}

fn last_name<T: HidTransport>(isp: &Isp<T>) -> String {
    isp.frames()
        .last()
        .map(|f| f.name.clone())
        .unwrap_or_else(|| "（还没发过帧）".to_string())
}

// ───────────────────────────── reset ─────────────────────────────

fn reset(req: &Request<'_>, report: &mut Report) -> Result<(), ErrInfo> {
    report.set(
        "plan",
        Value::str("00 INIT 识别（校验芯片 ID）→ FF EXIT 让芯片跑用户程序"),
    );
    if req.dry_run {
        report.set("dryRun", Value::bool(true));
        report.set(
            "framePlan",
            Value::List(vec![
                Value::str(crate::PlannedFrame::new("init", crate::init_payload()).line()),
                Value::str(crate::PlannedFrame::new("exit", crate::exit_payload()).line()),
            ]),
        );
        report.step("dry-run", true, 0);
        if req.text {
            println!("将执行：00 INIT 识别 → FF EXIT 让芯片跑用户程序（不打开 USB）");
        }
        return Ok(());
    }
    real_reset(report)
}

#[cfg(target_os = "macos")]
fn real_reset(report: &mut Report) -> Result<(), ErrInfo> {
    use crate::{TransportError, hardware_absent};

    let t = Instant::now();
    let link = match crate::iohid::Transport::open(VID, PID, DEFAULT_POLL) {
        Ok(l) => l,
        Err(e) => {
            report.step("open-usb", false, t.elapsed().as_millis() as u64);
            let (reason, note) = match e {
                TransportError::Absent(m) => ("no-device", m),
                TransportError::Timeout { ms } => (
                    "no-device",
                    format!("{ms} ms 内没有找到 USB-ISP 设备（34BF:1001）"),
                ),
                TransportError::Io(m) => ("io", m),
            };
            return Err(hardware_absent(
                reason,
                format!(
                    "{note}\n`reset` 用 `FF EXIT` 让芯片离开下载模式；要重新进来就 P3.2 接地 + 重新上电"
                ),
                &[("pid", Value::str(format!("0x{PID:04X}")))],
            ));
        }
    };
    report.step("open-usb", true, t.elapsed().as_millis() as u64);
    report.probe.present = true;
    let mut isp = Isp::new(link);
    let res = (|isp: &mut Isp<crate::iohid::Transport>| -> Result<(), ErrInfo> {
        let t = Instant::now();
        let info = isp.init(Some(TARGET.id))?;
        report.step("init", true, t.elapsed().as_millis() as u64);
        fill_device(report, &info);
        let t = Instant::now();
        isp.exit()?;
        report.step("exit", true, t.elapsed().as_millis() as u64);
        report.set(
            "note",
            Value::str("已发 `FF EXIT`：芯片离开下载模式并运行用户程序（参考实现 disconnect()）"),
        );
        Ok(())
    })(&mut isp);
    report_frames(report, &isp);
    if res.is_ok() {
        report.set("verifiedOnHardware", Value::bool(true));
    } else {
        report.set("lastCommand", Value::str(last_name(&isp)));
    }
    res
}

#[cfg(not(target_os = "macos"))]
fn real_reset(_report: &mut Report) -> Result<(), ErrInfo> {
    Err(unsupported(
        "STC USB-ISP 的 `reset`（FF EXIT）走 macOS 的 IOKit IOHID；当前平台没有这条路径"
            .to_string(),
        "usb-hid-macos",
    ))
}
