//! `zl probe flash/erase` 的 STC ISP 会话（命令面在 `zl`，每型号事实在芯片包）。
//!
//! 动手之前的顺序（一条都不能少，也不能调换）：
//! ① 芯片包有没有 `[boot.stc-isp]`（缺就 `E9320` + `missing = boot.stc-isp`）
//! → ② `--port` 给了没有（用法错 `E9309`）→ ③ 波特率在握手/下载两档之内
//! → ④ 产物与 Flash 范围（拿不到范围就 `E9304`，不跳过）→ ⑤ `--dry-run` 到此为止
//! → ⑥ 才开串口（8E1：手册 §8.3 p.799）。
//!
//! 报告字段与另三条串口线同形：`protocol` / `frame` / `baud` / `plan` / `frames` /
//! `rawRequest` / `rawResponse`。**没有读回**：这套协议没有读 Flash 的命令 ⇒ `verify` / `read`
//! 一律 `E9320`，`readbackChecked = false`、`verifiedOnHardware = false` 如实写清。

use zl_probe_core::facts::ChipInfo;
use zl_probe_core::report::{ErrInfo, Report, Value};
use zl_probe_core::serial_bootloader::{SerialTransport, hardware_absent};
use zl_probe_core::session::{Request, diag_usage, outside_flash};

use crate::{FRAME, HANDSHAKE_ATTEMPTS, Isp, MAX_CHUNK, reload_for, report_frames, unsupported};

/// 跑一次 `flash` / `erase`（`zl` 只递命令面与芯片事实）。
pub fn run(req: &Request<'_>, chip: Option<&ChipInfo>, report: &mut Report) -> Result<(), ErrInfo> {
    // ① 芯片事实：每型号的握手/下载波特率、写块大小、ISP 时钟、引脚、进法
    let Some(chip) = chip else {
        return Err(unsupported(
            "没有找到芯片包（当前目录的清单里没有 chip.toml 依赖）：STC ISP 的每型号事实\
             （握手/下载波特率、写块大小、ISP 时钟、串口引脚、进法）在芯片包的 \
             `[boot.stc-isp]` 里 —— 拿不到就不猜、不套用别的型号。先在清单里依赖这颗芯片的包。"
                .to_string(),
            "chip-package",
        ));
    };
    report.target.chip = Some(chip.name.clone());
    report.target.core = chip.cpu.clone();
    let Some(boot) = chip.boot_stc_isp.clone().filter(|b| b.is_complete()) else {
        let have = match &chip.boot_stc_isp {
            Some(b) => format!(
                "现有字段：page_size={} handshake_baud={} baud={} isp_clock_hz={} serial_tx={:?} serial_rx={:?} activation={:?} source={:?}",
                b.page_size,
                b.handshake_baud,
                b.baud,
                b.isp_clock_hz,
                b.serial_tx,
                b.serial_rx,
                b.activation,
                b.source
            ),
            None => "芯片包里没有 [boot.stc-isp] 段".to_string(),
        };
        return Err(unsupported(
            format!(
                "芯片包 `{}` 没有可用的 `[boot.stc-isp]`：{have} —— STC8H 手册 §8.3 p.799-805 \
                 的波特率/写块大小与 §18.1 p.1267 的串口引脚是**每型号**事实，\
                 本后端拿不到就不猜、不套用别的型号。补齐后再跑。",
                chip.name
            ),
            "boot.stc-isp",
        ));
    };
    report.set("ispFactsSource", Value::str(boot.source.clone()));
    report.set("txPin", Value::str(boot.serial_tx.clone()));
    report.set("rxPin", Value::str(boot.serial_rx.clone()));
    report.set("activation", Value::str(boot.activation.clone()));
    if let Some(over) = req.chip {
        report.set("chipOverride", Value::str(over.to_string()));
        eprintln!(
            "提示：`--chip {over}` 只作显示；STC ISP 的每型号事实来自芯片包 `{}` 的 [boot.stc-isp]（不套用别的型号）。",
            chip.name
        );
    }
    report.step("check-chip-facts", true, 0);

    // ② 端口（`--dry-run` 也要给：计划里要写端口，但不打开它）
    let Some(port) = req.port else {
        return Err(diag_usage(
            "STC ISP 需要 --port <串口设备>",
            Some(
                "USB-TTL 的设备路径，例如 --port /dev/cu.usbserial-XXXX；\
                 `zl probe list --format json` 的 result.serialPorts 是候选口。\
                 串口 1 缺省 P3.0(RxD)/P3.1(TxD)，8E1（芯片包 [boot.stc-isp]）"
                    .to_string(),
            ),
        ));
    };
    if req.serial.is_some() {
        eprintln!("提示：串口设备没有序列号，`--serial` 不适用 —— 已忽略。");
    }

    // ③ 波特率：`--baud` 缺省用芯片包的下载波特率；允许在握手档与下载档之间
    let baud = req.baud.unwrap_or(boot.baud);
    if baud < boot.handshake_baud || baud > boot.baud {
        return Err(diag_usage(
            &format!(
                "--baud {baud} 不在芯片包声明的范围 {}..={} 内",
                boot.handshake_baud, boot.baud
            ),
            Some(format!(
                "芯片包 `{}` 的 [boot.stc-isp]：handshake_baud={} / baud={}（来源：{}）",
                chip.name, boot.handshake_baud, boot.baud, boot.source
            )),
        ));
    }
    let reload = reload_for(boot.isp_clock_hz, baud).ok_or_else(|| {
        diag_usage(
            &format!(
                "--baud {baud} 在 {} Hz 下装不进 16 位重装数",
                boot.isp_clock_hz
            ),
            Some("重装数公式：65536 - (FUSER/baud + 2)/4（手册 §8.3 p.799）".to_string()),
        )
    })?;

    // ④ Flash 范围与产物
    if chip.len == 0 {
        return Err(outside_flash(format!(
            "芯片包 `{}` 没有 Flash 范围（flash_origin/flash_len）：STC ISP **不跳过**范围检查 —— \
             没有范围就无法证明产物落在 Flash 里（不猜容量）",
            chip.name
        )));
    }
    let addr = req.addr.unwrap_or(boot.flash_origin);
    let end = u64::from(addr) + u64::from(chip.len);
    if u64::from(addr) < u64::from(chip.origin)
        || end > u64::from(chip.origin) + u64::from(chip.len)
    {
        return Err(outside_flash(format!(
            "地址 0x{addr:08X} 不在芯片包 `{}` 的 Flash 范围 0x{:08X}..0x{:08X} 内",
            chip.name,
            chip.origin,
            u64::from(chip.origin) + u64::from(chip.len)
        )));
    }
    let addr16 = u16::try_from(addr).map_err(|_| {
        diag_usage(
            &format!("地址 0x{addr:08X} 超过 8051 的 16 位程序空间"),
            Some("STC8H8K64U 的程序空间是 0000H..FFFFH（64 KB）".to_string()),
        )
    })?;

    let mut artifact: Vec<u8> = Vec::new();
    if req.cap == "flash" {
        let (path, bytes) = req.require_bin(
            "STC ISP 只写 `.bin`",
            "；用 `zl build` 的真机档产出 app.bin",
        )?;
        if u64::from(addr) + bytes.len() as u64 > u64::from(chip.origin) + u64::from(chip.len) {
            return Err(outside_flash(format!(
                "产物 {} 有 {} 字节，从 0x{addr:08X} 起会越过 Flash 末尾 0x{:08X}",
                path.display(),
                bytes.len(),
                u64::from(chip.origin) + u64::from(chip.len)
            )));
        }
        artifact = bytes;
    } else if req.cap != "erase" {
        return Err(unsupported(
            format!(
                "STC ISP 只做 `flash` / `erase`；`{}` 需要读回或调试通道，这套协议没有",
                req.cap
            ),
            "stc-isp-readback",
        ));
    }
    // 写块大小来自芯片包（`page_size`），但不能超过协议上限 128（手册 §8.3 p.804）。
    let chunk = (boot.page_size as usize).clamp(1, MAX_CHUNK);
    let chunks = if artifact.is_empty() {
        0
    } else {
        artifact.len().div_ceil(chunk)
    };
    report.step("check-range", true, 0);

    // ⑤ `--dry-run`：只打印计划，**连串口都不打开**
    if req.dry_run {
        let plan = plan_text(
            &boot,
            port,
            baud,
            reload,
            addr,
            artifact.len(),
            chunks,
            chunk,
            chip,
        );
        report.set("dryRun", Value::bool(true));
        report.set("backend", Value::str("serial-bootloader"));
        report.set("protocol", Value::str("stc-isp"));
        report.set("port", Value::str(port.to_string()));
        report.set("baud", Value::int(baud as i64));
        report.set("handshakeBaud", Value::int(boot.handshake_baud as i64));
        report.set("reload", Value::str(format!("0x{reload:04X}")));
        report.set("frame", Value::str(FRAME));
        report.set("pageSize", Value::int(boot.page_size as i64));
        report.set("writeChunk", Value::int(chunk as i64));
        report.set("addr", Value::str(format!("0x{addr:08X}")));
        report.set("bytes", Value::int(artifact.len() as i64));
        report.set("chunks", Value::int(chunks as i64));
        report.set("flashOrigin", Value::str(format!("0x{:08X}", chip.origin)));
        report.set("flashLen", Value::int(chip.len as i64));
        report.set("verifiedOnHardware", Value::bool(false));
        report.set("plan", Value::str(plan.clone()));
        report.step("dry-run", true, 0);
        if req.text {
            println!("将执行：{plan}");
        }
        return Ok(());
    }

    // ⑥ 开串口：STC ISP 是 8E1（手册 §8.3 p.799），不是 8N1
    let t = std::time::Instant::now();
    let link = match SerialTransport::open(port, boot.handshake_baud) {
        Ok(l) => l,
        Err(e) => {
            report.step("open-port", false, t.elapsed().as_millis() as u64);
            return Err(with_entry_steps(hardware_absent(port, e), &boot));
        }
    };
    report.step("open-port", true, t.elapsed().as_millis() as u64);
    report.probe.present = true;

    let mut isp = Isp::new(link);
    let res = session(
        &mut isp, req, &boot, port, baud, reload, addr16, &artifact, chunk, report,
    );
    // **无论成败都把每帧字节账写进报告**（不假装什么都没发生）
    report.set("protocol", Value::str("stc-isp"));
    report.set("port", Value::str(port.to_string()));
    report.set("baud", Value::int(baud as i64));
    report.set("handshakeBaud", Value::int(boot.handshake_baud as i64));
    report.set("frame", Value::str(FRAME));
    report.set("pageSize", Value::int(boot.page_size as i64));
    report.set("writeChunk", Value::int(chunk as i64));
    report.set("reload", Value::str(format!("0x{reload:04X}")));
    report.set("flashOrigin", Value::str(format!("0x{:08X}", chip.origin)));
    report.set("flashLen", Value::int(chip.len as i64));
    report.set("padded", Value::int(0));
    report.set("finishPacket", Value::bool(false));
    report.set(
        "finishPacketNote",
        Value::str(
            "手册 §8.3 p.803-805 的参考代码没有 `07` 收尾包；第二实现 stcgal 对 BSL≥7.2 会多发，\
         本后端按手册不发（真板未验证）",
        ),
    );
    report.set("readbackChecked", Value::bool(false));
    report.set("readbackNote", Value::str(
        "STC ISP 没有读 Flash 的命令 ⇒ 不做读回逐字节对账；写命令返回 `02 54` 只代表芯片接受了这一块",
    ));
    report.set("verifiedOnHardware", Value::bool(false));
    report.set(
        "framesSource",
        Value::str("STC8H 系列技术手册 §8.2 p.797-798、§8.3 p.799-805（入库摘录见 packages/probe/zhul/stc-isp/vendor/）"),
    );
    report_frames(report, &isp);
    res
}

/// 会话本体：握手 → `01` 换波特率 → `05` → `03` → `22`/`02` 逐块写。
#[allow(clippy::too_many_arguments)]
fn session(
    isp: &mut Isp<SerialTransport>,
    req: &Request<'_>,
    boot: &zl_pkg::ChipBootStcIsp,
    port: &str,
    baud: u32,
    reload: u16,
    addr: u16,
    artifact: &[u8],
    chunk: usize,
    report: &mut Report,
) -> Result<(), ErrInfo> {
    let t = std::time::Instant::now();
    let status = isp
        .handshake(HANDSHAKE_ATTEMPTS)
        .map_err(|e| with_entry_steps(e, boot))?;
    report.step("enter-download-mode", true, t.elapsed().as_millis() as u64);
    report.set(
        "statusBytes",
        Value::str(
            status
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .join(" "),
        ),
    );
    report.set("baudParam", Value::int(i64::from(status[4])));

    let t = std::time::Instant::now();
    isp.set_baud(&status, boot.isp_clock_hz, baud)?;
    report.step("set-baud", true, t.elapsed().as_millis() as u64);
    report.set("reload", Value::str(format!("0x{reload:04X}")));

    let t = std::time::Instant::now();
    isp.prepare()?;
    report.step("prepare", true, t.elapsed().as_millis() as u64);

    let t = std::time::Instant::now();
    isp.erase()?;
    report.step("erase", true, t.elapsed().as_millis() as u64);
    report.set(
        "eraseScope",
        Value::str("整片用户 Flash（03 命令，手册 §8.2 p.797）"),
    );

    if req.cap == "flash" {
        let t = std::time::Instant::now();
        let written = isp.write_flash(addr, artifact, chunk)?;
        report.step("program", true, t.elapsed().as_millis() as u64);
        report.set("artifactBytes", Value::int(artifact.len() as i64));
        report.set("written", Value::int(written as i64));
        report.set(
            "chunks",
            Value::int(artifact.len().div_ceil(MAX_CHUNK) as i64),
        );
        report.set("addr", Value::str(format!("0x{addr:04X}")));
        report.set(
            "note",
            Value::str(
                "写命令返回 `02 54` 只代表**芯片接受了这一块**；这套协议没有读回命令 ⇒ \
                 没有逐字节对账。烧完让芯片重新上电才运行用户程序（手册 §8.1 p.795）",
            ),
        );
    } else {
        report.set("addr", Value::str(format!("0x{addr:04X}")));
        report.set("note", Value::str("erase 已执行：整片用户 Flash 被擦成 FF"));
    }
    let _ = port;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn plan_text(
    boot: &zl_pkg::ChipBootStcIsp,
    port: &str,
    baud: u32,
    reload: u16,
    addr: u32,
    bytes: usize,
    chunks: usize,
    chunk: usize,
    chip: &ChipInfo,
) -> String {
    let action = if bytes == 0 {
        "03 擦除整片用户 Flash（不写代码）".to_string()
    } else if chunks <= 1 {
        format!(
            "03 擦除 → 22 写唯一一块（≤{} B，共 {} B）",
            boot.page_size, bytes
        )
    } else {
        format!(
            "03 擦除 → 22 写第 1 块 → 02 写后续 {} 块（每块 ≤{chunk} B，共 {bytes} B）",
            chunks - 1
        )
    };
    format!(
        "{FRAME} {port}：握手 {} → 下载 {baud}（重装 0x{reload:04X}，FUSER={} Hz）→ \
         7F 握手 → 01 设波特率 → 05 准备 → {action} @0x{addr:08X}；\
         芯片 {}（Flash {} B）；进法：{}",
        boot.handshake_baud, boot.isp_clock_hz, chip.name, chip.len, boot.activation
    )
}

/// 给"打不开 / 握手超时"补上**这颗芯片**的进法与引脚（不拿别的型号顶）。
fn with_entry_steps(mut e: ErrInfo, boot: &zl_pkg::ChipBootStcIsp) -> ErrInfo {
    let note = format!(
        "这颗芯片的 [boot.stc-isp]：进法={}；串口 1 = TX {} / RX {}，{}（手册 §8.3 p.799、§18.1 p.1267）",
        boot.activation, boot.serial_tx, boot.serial_rx, FRAME
    );
    e.notes.push(note.clone());
    // `detail.notes` 是构造时的快照；补 note 必须同时补这里，否则 JSON 里看不到。
    match e.detail.entry("notes".to_string()) {
        std::collections::btree_map::Entry::Occupied(mut o) => {
            if let Value::List(v) = o.get_mut() {
                v.push(Value::str(note));
            }
        }
        std::collections::btree_map::Entry::Vacant(v) => {
            v.insert(Value::List(vec![Value::str(note)]));
        }
    }
    e
}
