//! 探针包（`kind = "probe"`）：`probe.toml` 的解析与校验。
//!
//! 规范见 `spec/packages.md` §4.1。这里只做**与产物无关**的校验：
//! 字段齐不齐、取值合不合法、模板里的占位符认不认识。
//! "工具在不在 PATH 里""产物格式对不对""地址在不在 Flash 内"要拿产物与芯片信息，
//! 由 `zl flash` 在**动手之前**做（见 `crates/zl/src/flash.rs`）。
//!
//! 为什么烧写是包而不是内建功能：主流探针是一个**开放集合**（ST-Link、J-Link、DAPLink、
//! 串口 bootloader、厂内工装……）。做成包，扩展成本就是"写一个包"。

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use zl_diag::Diagnostic;

/// 探针吃的产物格式。
///
/// `Uf2` 只对 `backend = "uf2"` 有意义（那是"拖进 BOOTSEL 盘的东西"）；
/// 别的后端收到 `.uf2` 一律**点名**（`probe-rs` 报 `E9303`，见 `zl-probe` 的 `loader_for`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Artifact {
    /// 纯镜像（按地址写入）。
    Bin,
    /// ELF（工具自己从段表读地址）。
    Elf,
    /// Intel HEX。
    Hex,
    /// UF2（RP2040 / RP2350 的拖盘格式，`spec/probes.md` §6.5）。
    Uf2,
}

impl Artifact {
    /// 规范里的写法（`bin` / `elf` / `hex` / `uf2`）。
    pub fn as_str(self) -> &'static str {
        match self {
            Artifact::Bin => "bin",
            Artifact::Elf => "elf",
            Artifact::Hex => "hex",
            Artifact::Uf2 => "uf2",
        }
    }

    /// 从规范里的写法解析；未知取值返回 `None`（调用方报 `E9307`）。
    pub fn parse(s: &str) -> Option<Artifact> {
        Some(match s {
            "bin" => Artifact::Bin,
            "elf" => Artifact::Elf,
            "hex" => Artifact::Hex,
            "uf2" => Artifact::Uf2,
            _ => return None,
        })
    }
}

/// 探针的实现后端（`spec/probes.md` §6）。
///
/// **命令面与后端无关**：用户与 agent 看到的命令、JSON 字段、错误码、退出码完全一样，
/// 差别只在 `probe.toml` 的这一行。`external-tool` 之外的后端由 `zl` 自己实现
/// （本机 USB / 串口 / UF2），**不写 `command` 模板** —— 写了就是两套命令面，必然漂移。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// 拼命令 + 执行厂商工具（缺省值，向后兼容三个内置包）。
    ExternalTool,
    /// 本机 USB 原生后端（`probe-rs` 库）。
    ProbeRs,
    /// 串口引导（AN3155 / ESP32 ROM / WCH ISP）。STM32 **AN3155 已实现**（R4）；
    /// ESP32 ROM / WCH ISP 还没做 —— 用到时报 `E9320`（点名）。
    SerialBootloader,
    /// UF2 拖入（RP2040 / RP2350）。**已实现**（R5，`crates/zl-probe/src/uf2.rs`）：
    /// 把 `.bin` / `.elf` 打成 `.uf2`，由用户拖进 BOOTSEL 大容量盘 —— 不需要任何 host 工具。
    Uf2,
    /// **自研 WCH-Link 后端**（`crates/zl-probe/src/wchlink.rs`）：自己解 WCH-Link 的
    /// USB 批量帧（`0x81 CMD LEN PAYLOAD` / `0x82 …`），不经过 `probe-rs`。
    /// 老固件只回 2 字节版本负载（`82 0D 02 02 01`），`probe-rs` 会报 `Invalid payload`。
    WchLink,
    /// **USB HID 后端**（`crates/zl-stc-usb`）：字节走 **HID 64 B 报告**，不开串口。
    ///
    /// 现在只有一套协议在它下面：`protocol = "stc-usb"`（STC8H 板载 USB-ISP，
    /// `34BF:1001`）。`protocol` 这一层对 `usb-hid` 与 `serial-bootloader` 都成立 ——
    /// 前者是"从 USB 报告里出去"，后者是"从串口线出去"，两者都需要再说清"线上跑的是哪套帧"。
    UsbHid,
}

impl Backend {
    /// 规范里的写法。
    pub fn as_str(self) -> &'static str {
        match self {
            Backend::ExternalTool => "external-tool",
            Backend::ProbeRs => "probe-rs",
            Backend::SerialBootloader => "serial-bootloader",
            Backend::Uf2 => "uf2",
            Backend::WchLink => "wchlink",
            Backend::UsbHid => "usb-hid",
        }
    }

    /// 从规范里的写法解析；未知取值返回 `None`（调用方报 `E9307`）。
    pub fn parse(s: &str) -> Option<Backend> {
        Some(match s {
            "external-tool" => Backend::ExternalTool,
            "probe-rs" => Backend::ProbeRs,
            "serial-bootloader" => Backend::SerialBootloader,
            "uf2" => Backend::Uf2,
            "wchlink" => Backend::WchLink,
            "usb-hid" => Backend::UsbHid,
            _ => return None,
        })
    }

    /// 是不是"由 `zl` 自己实现"的后端（不拼外部命令）。
    pub fn is_native(self) -> bool {
        !matches!(self, Backend::ExternalTool)
    }
}

/// **`serial-bootloader` 后端下的四套线上协议**（`probe.toml` 的 `protocol`）。
///
/// 为什么要有这一层：`backend` 说的是"字节从哪条线出去"（串口），`protocol` 说的是
/// "线上跑的是哪套帧格式"。两者**正交**：STM32 的系统存储器引导是 ST **AN3155**
/// （命令码＋反码、`ACK/NACK`、8E1），ESP32-C3 的 ROM 下载协议是 **SLIP 帧＋ESP 命令**
/// （`0xC0` 定界、`0xDB` 转义、8N1），WCH 的 ISP 下载协议是 **`57 AB` 请求帧 / `55 AA` 应答帧
/// ＋ `0xA1`..`0xAB` 命令码**（`ch32-rs/wchisp`，115200 8N1），AVR 的串口引导是
/// **STK500 v1**（`cmd + payload + 0x20` / `0x14` ＋ 数据 ＋ `0x10`，115200 8N1）。
/// 同一根串口线，几套完全不同的帧 —— 少一层声明就得 `zl` 去猜，而"猜协议"是本仓库明令禁止的。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Protocol {
    /// ST **AN3155**（STM32 系统存储器串口引导）；缺省取值。
    #[default]
    An3155,
    /// **ESP ROM 下载协议**（ESP32-C3；SLIP + `SYNC`/`FLASH_BEGIN`/`FLASH_DATA`/…）。
    EspRom,
    /// **WCH ISP 下载协议**（CH59x 等；`57 AB` 请求 / `55 AA` 应答 +
    /// `IDENTIFY`/`ISP_KEY`/`ERASE`/`PROGRAM`/`VERIFY`/`DATA_READ`/`ISP_END`）。
    WchIsp,
    /// **AVR 的 STK500(v1) 串口引导**（Optiboot / Arduino UNO 说的那套：
    /// 请求 = `cmd + payload + 0x20`，应答 = `0x14` ＋ 数据 ＋ `0x10`；
    /// `GET_SYNC 0x30` / `LOAD_ADDRESS 0x55` / `PROG_PAGE 0x64` / `READ_PAGE 0x74` /
    /// `CHIP_ERASE 0x52` / `LEAVE_PROGMODE 0x51`）。
    ///
    /// **注意**：这是 STK500 **v1**（Atmel AVR061 那一套），不是 v2（AVR068：`1B … 20` ＋
    /// 序列号 ＋ CRC）。两者命令码部分重叠但帧格式不同，混用直接握不上手 —— 见
    /// `crates/zl-probe/src/avr_stk500.rs` 的模块头。
    Stk500,
    /// **STC ISP 串口下载**（STC8H 等；`46 B9 6A/68` 包络 + `7F` 握手 +
    /// `01`/`05`/`03`/`22`/`02` 命令 + 16 位和校验）。
    StcIsp,
    /// **STC8H 板载 USB-ISP**（`backend = "usb-hid"`；`stc8usb.py` v0.2，MIT）：
    /// 同样是 `46 B9` 包络 + 16 位大端和校验，但走 **HID 64 B 报告**，
    /// 命令是 `00`（INIT）/ `03`（擦除）/ `32` 与 `02`（写块）/ `FF`（EXIT）。
    /// 与 `stc-isp` **不是**同一套线上协议（命令码与写块语义都不同），所以分成两个取值。
    StcUsb,
}

impl Protocol {
    /// 规范里的写法。
    pub fn as_str(self) -> &'static str {
        match self {
            Protocol::An3155 => "an3155",
            Protocol::EspRom => "esp-rom",
            Protocol::WchIsp => "wch-isp",
            Protocol::Stk500 => "stk500",
            Protocol::StcIsp => "stc-isp",
            Protocol::StcUsb => "stc-usb",
        }
    }

    /// 从规范里的写法解析；未知取值返回 `None`（调用方报 `E9307`）。
    pub fn parse(s: &str) -> Option<Protocol> {
        Some(match s {
            "an3155" => Protocol::An3155,
            "esp-rom" => Protocol::EspRom,
            "wch-isp" => Protocol::WchIsp,
            "stk500" => Protocol::Stk500,
            "stc-isp" => Protocol::StcIsp,
            "stc-usb" => Protocol::StcUsb,
            _ => return None,
        })
    }
}

/// 探针的一个**能力**（烧写、复位、擦除、起 GDB server……）。
///
/// 为什么按能力声明而不是"一个探针一条命令"：主流探针不止会烧写，
/// 而且不同能力常常用**不同的工具**（例如 ST-Link 烧写用 `st-flash`、调试用 `st-util`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capability {
    /// 工具名（缺省时用探针的 `tool`）。
    pub tool: Option<String>,
    /// 命令模板（原生后端为空：动作由 `zl` 实现，不经命令行）。
    pub command: Vec<String>,
    /// 命令文件内容（可选）。
    pub script: Option<Vec<String>>,
    /// 这个能力吃什么产物（缺省时用探针的 `artifact`）。
    pub artifact: Option<Artifact>,
    /// 给人看的提示。
    pub notes: Option<String>,
}

/// 一个探针包的能力描述。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    /// 包名（用于诊断与 `--probe` 解析）。
    pub name: String,
    /// 实现后端。
    pub backend: Backend,
    /// **线上协议**（只对 `backend = "serial-bootloader"` 有意义）：`an3155`（缺省）/
    /// `esp-rom` / `wch-isp`。别的后端恒为缺省值（写了 `protocol` 会被 [`load_probe`] 点名拒收）。
    pub protocol: Protocol,
    /// 烧写工具的可执行名（原生后端为 `None`）。
    pub tool: Option<String>,
    /// 吃什么产物。
    pub artifact: Artifact,
    /// 命令模板（含占位符；原生后端为空）。
    pub command: Vec<String>,
    /// 命令文件内容（可选；用了才有 `{script}`）。
    pub script: Option<Vec<String>>,
    /// 取版本的参数。
    pub version_args: Vec<String>,
    /// 版本输出里必须出现的子串（或通配，见 [`version_ok`]）。
    pub version_expect: Option<String>,
    /// 版本输出的**多候选**判据（任意一条命中即通过）——见 [`version_ok`]。
    pub version_expect_any: Vec<String>,
    /// 接口（信息性）。
    pub interface: Option<String>,
    /// 覆盖的探针族（仅原生后端用；`zl probe list` 据此说明覆盖范围）。
    pub families: Vec<String>,
    /// **GDB 客户端**（`debug` 能力的联动用，见 `spec/probes.md` §6.6）。
    ///
    /// 缺省 = `["arm-none-eabi-gdb"]`（ARM 裸机的标准调试器）。`zl probe debug` 会
    /// **真的**用它去连后端起的 GDB server（`target extended-remote 127.0.0.1:<端口>`）并读符号；
    /// 不在 `PATH` 里就点名 `E9301`（工具缺失），**不静默退回"你自己去连"**。
    pub gdb: Vec<String>,
    /// GDB server 的监听端口（`debug` 能力用）。
    ///
    /// **不猜**：包里没写就按 [`gdb_server_default_port`] 的**具名规则**取（那是各厂商工具
    /// 文档里的默认端口），并在报告里 `result.gdbPortSource` 写清"是包声明的还是按工具名取的"。
    pub gdb_port: Option<u16>,
    /// 包里写了 `command`/`script`，但后端是原生的 ⇒ **不会被执行**（命令面由 `zl` 实现）。
    ///
    /// 为什么允许而不报错：包作者常把命令模板当"文档"写一份，删掉它反而是信息损失；
    /// 但**绝不能静默**：`zl probe list`/`info` 会给出 `ignoredTemplate: true`，
    /// 动作前 `zl` 也会提示一句（见 `spec/probes.md` §6.1）。
    pub template_ignored: bool,
    /// 给人看的提示。
    pub notes: Option<String>,
    /// 包目录（诊断里显示用）。
    pub dir: PathBuf,
    /// 各能力（`flash` 至少要有）。
    pub capabilities: std::collections::BTreeMap<String, Capability>,
}

impl Probe {
    /// 支持的能力名（**排序稳定**，用于列表与点名报错）。
    pub fn capability_names(&self) -> Vec<String> {
        self.capabilities.keys().cloned().collect()
    }
}

/// 规范里要求探针**必须**具备的能力（没有它，"烧写"这件事无从谈起）。
pub const REQUIRED_CAPABILITY: &str = "flash";

/// 模板里认识的全部占位符。
///
/// `gdb_port` 是 R6 为 `debug` 能力加的：**GDB server 的监听端口**（与 `{port}` 的
/// 串口设备不是一回事 —— 见 `spec/probes.md` §2 与 §6.6）。
pub const KNOWN_PLACEHOLDERS: &[&str] = &["artifact", "addr", "chip", "port", "script", "gdb_port"];

/// 收集一段模板里用到的占位符（`{name}`）。
pub fn placeholders(template: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in template {
        let mut rest = line.as_str();
        while let Some(start) = rest.find('{') {
            let after = &rest[start + 1..];
            let Some(end) = after.find('}') else { break };
            out.insert(after[..end].to_string());
            rest = &after[end + 1..];
        }
    }
    out
}

/// 用给定取值渲染模板；缺值 → 报错（**不静默传空**）。
pub fn render(
    template: &[String],
    values: &std::collections::BTreeMap<&str, String>,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for line in template {
        let mut s = line.clone();
        for name in placeholders(std::slice::from_ref(line)) {
            let value = values
                .get(name.as_str())
                .ok_or_else(|| format!("占位符 {{{name}}} 没有取值"))?;
            s = s.replace(&format!("{{{name}}}"), value);
        }
        out.push(s);
    }
    Ok(out)
}

/// 读一个探针包目录。
pub fn load_probe(dir: &Path) -> Result<Probe, Vec<Diagnostic>> {
    let path = dir.join("probe.toml");
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => {
            diagnostics.push(Diagnostic::new("E9144").note(format!(
                "探针包缺少 {}（见 spec/packages.md §4.1）",
                path.display()
            )));
            return Err(diagnostics);
        }
    };
    let toml = match crate::parse_toml(&text) {
        Ok(t) => t,
        Err(e) => {
            diagnostics.push(
                Diagnostic::new("E9307").note(format!("{}：TOML 解析失败：{e}", path.display())),
            );
            return Err(diagnostics);
        }
    };
    let Some(sec) = toml.get("probe") else {
        diagnostics
            .push(Diagnostic::new("E9307").note(format!("{}：缺少 [probe] 段", path.display())));
        return Err(diagnostics);
    };

    let field = |k: &str| sec.get(k).and_then(|v| v.as_str()).map(|s| s.to_string());
    let arr = |k: &str| -> Vec<String> {
        sec.get(k)
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default()
    };

    let bad = |what: String| -> Vec<Diagnostic> {
        vec![Diagnostic::new("E9307").note(format!("{}：{what}", path.display()))]
    };

    let Some(name) = field("name") else {
        return Err(bad("缺少 name".to_string()));
    };
    // 后端：缺省 `external-tool`（向后兼容）；取值不认识**点名**报错，不静默当缺省
    let backend = match field("backend") {
        Some(v) => match Backend::parse(&v) {
            Some(b) => b,
            None => {
                return Err(bad(format!(
                    "backend 取值不认识：`{v}`（可用：external-tool / probe-rs / serial-bootloader / uf2 / wchlink / usb-hid）"
                )));
            }
        },
        None => Backend::ExternalTool,
    };
    let tool = field("tool");
    if !backend.is_native() && tool.is_none() {
        return Err(bad("缺少 tool（烧写工具的可执行名）".to_string()));
    }
    // 协议：`serial-bootloader` 这一个后端下有**三套线上协议**（`spec/probes.md` §6.4/§6.8/§6.9）。
    // 缺省 `an3155`（向后兼容 `zhul/stm32-an3155`）；取值不认识**点名**报错，不静默当缺省。
    let protocol = match field("protocol") {
        Some(v) => match Protocol::parse(&v) {
            Some(p) => p,
            None => {
                return Err(bad(format!(
                    "protocol 取值不认识：`{v}`（可用：an3155 / esp-rom / wch-isp / stk500 / stc-isp / stc-usb）"
                )));
            }
        },
        None => Protocol::An3155,
    };
    if !matches!(backend, Backend::SerialBootloader | Backend::UsbHid)
        && field("protocol").is_some()
    {
        // 别的后端没有"线上协议"这一层：写了就是**空的声明**，点名（不静默忽略）
        return Err(bad(format!(
            "protocol 只对 backend = \"serial-bootloader\" 或 \"usb-hid\" 有意义（当前是 {}）",
            backend.as_str()
        )));
    }
    let Some(artifact) = field("artifact").and_then(|s| Artifact::parse(&s)) else {
        return Err(bad("artifact 必须是 bin / elf / hex / uf2 之一".to_string()));
    };
    let command = arr("command");
    let script_arr = arr("script");
    let script = (!script_arr.is_empty()).then_some(script_arr);
    // 原生后端的动作由 `zl` 实现。包里若还写了 `command`/`script`（有人拿它当文档写），
    // **不执行、但不静默**：记下来，`probe list`/`info` 会报 `ignoredTemplate: true`。
    let mut template_ignored = backend.is_native() && (!command.is_empty() || script.is_some());
    if !backend.is_native() {
        if command.is_empty() {
            return Err(bad("缺少 command（命令模板）".to_string()));
        }
        // 占位符：认识的、且用到的都有来源
        let used = placeholders(&command)
            .into_iter()
            .chain(script.as_deref().map(placeholders).unwrap_or_default())
            .collect::<BTreeSet<_>>();
        for p in &used {
            if !KNOWN_PLACEHOLDERS.contains(&p.as_str()) {
                return Err(bad(format!(
                    "命令模板里的 {{{p}}} 不是认识的占位符（可用：{}）",
                    KNOWN_PLACEHOLDERS.join(" / ")
                )));
            }
        }
        if used.contains("script") && script.is_none() {
            return Err(bad(
                "命令模板用了 {script}，但没有声明 script（命令文件内容）".to_string(),
            ));
        }
    }

    // 能力：顶层 command 是 `flash` 的简写（external-tool）；
    // 原生后端用 `capabilities = [...]` 声明"支持哪些能力"（spec/probes.md §4）。
    let mut capabilities: std::collections::BTreeMap<String, Capability> =
        std::collections::BTreeMap::new();
    let declared = arr("capabilities");
    for cname in &declared {
        if !KNOWN_CAPABILITIES.contains(&cname.as_str()) {
            return Err(bad(format!(
                "capabilities 里的 `{cname}` 不是认识的能力（可用：{}）",
                KNOWN_CAPABILITIES.join(" / ")
            )));
        }
        capabilities.insert(
            cname.clone(),
            Capability {
                tool: None,
                command: Vec::new(),
                script: None,
                artifact: None,
                notes: None,
            },
        );
    }
    if !backend.is_native() {
        let top = Capability {
            tool: None,
            command: command.clone(),
            script: script.clone(),
            artifact: None,
            notes: None,
        };
        capabilities.insert(REQUIRED_CAPABILITY.to_string(), top);
    }
    if let Some(caps) = sec.get("capability").and_then(|v| v.as_table()) {
        for (cname, ctab) in caps {
            let cap_arr = |k: &str| -> Vec<String> {
                ctab.get(k)
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let ccmd = cap_arr("command");
            let cscript = cap_arr("script");
            if !KNOWN_CAPABILITIES.contains(&cname.as_str()) {
                return Err(bad(format!(
                    "能力 `{cname}` 不是认识的能力（可用：{}）",
                    KNOWN_CAPABILITIES.join(" / ")
                )));
            }
            if backend.is_native() {
                // 同上：不执行，但如实记下"这个模板被忽略了"
                if !ccmd.is_empty() || !cscript.is_empty() {
                    template_ignored = true;
                }
            } else if ccmd.is_empty() {
                return Err(bad(format!("能力 `{cname}` 缺少 command")));
            }
            let cartifact = ctab
                .get("artifact")
                .and_then(|v| v.as_str())
                .map(Artifact::parse);
            let cap = Capability {
                tool: ctab
                    .get("tool")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                command: ccmd,
                script: (!cscript.is_empty()).then_some(cscript),
                artifact: cartifact.unwrap_or(None),
                notes: ctab
                    .get("notes")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
            };
            // 占位符同样要校验（每个能力各自一套模板；原生后端没有模板）
            if !backend.is_native() {
                let cused = placeholders(&cap.command)
                    .into_iter()
                    .chain(cap.script.as_deref().map(placeholders).unwrap_or_default())
                    .collect::<BTreeSet<_>>();
                for p in &cused {
                    if !KNOWN_PLACEHOLDERS.contains(&p.as_str()) {
                        return Err(bad(format!(
                            "能力 `{cname}` 里的 {{{p}}} 不是认识的占位符（可用：{}）",
                            KNOWN_PLACEHOLDERS.join(" / ")
                        )));
                    }
                }
                if cused.contains("script") && cap.script.is_none() {
                    return Err(bad(format!(
                        "能力 `{cname}` 用了 {{script}} 但没声明 script"
                    )));
                }
            }
            capabilities.insert(cname.clone(), cap);
        }
    }
    if !capabilities.contains_key(REQUIRED_CAPABILITY) {
        return Err(bad(format!(
            "探针必须能烧写：缺少 `{}` 能力（external-tool 用顶层 command；原生后端写进 capabilities）",
            REQUIRED_CAPABILITY
        )));
    }

    // GDB 客户端与监听端口（`debug` 能力的联动，`spec/probes.md` §6.6）。
    // 两条都**可缺省**（缺省值有具名规则：`DEFAULT_GDB` / `gdb_server_default_port`），
    // 但写了就必须合法 —— 端口是 1..=65535 的整数，GDB 命令是非空数组。
    let gdb = arr("gdb");
    if !gdb.is_empty() && gdb[0].trim().is_empty() {
        return Err(bad("gdb 的第一项不能是空串（它是可执行名）".to_string()));
    }
    let gdb_port = match sec.get("gdb_port") {
        None => None,
        Some(v) => match v.as_int() {
            Some(n) if (1..=65535).contains(&n) => Some(n as u16),
            _ => {
                return Err(bad(format!(
                    "gdb_port 必须是 1..65535 的十进制整数（GDB server 的监听端口），收到 {:?}",
                    v
                )));
            }
        },
    };

    Ok(Probe {
        name,
        backend,
        protocol,
        tool,
        artifact,
        command,
        script,
        version_args: arr("version_args"),
        version_expect: field("version_expect"),
        version_expect_any: arr("version_expect_any"),
        interface: field("interface"),
        families: arr("families"),
        gdb,
        gdb_port,
        template_ignored,
        notes: field("notes"),
        dir: dir.to_path_buf(),
        capabilities,
    })
}

/// `debug` 能力缺省用的 GDB 客户端（`spec/probes.md` §6.6）。
///
/// 为什么是它：STM32 / RP2040 这类裸机目标的标准调试器就是 `arm-none-eabi-gdb`（GNU Arm
/// 工具链的一部分）；`gdb` / `gdb-multiarch` 也可用，用 `--gdb <命令>` 或包里的 `gdb` 字段换。
pub const DEFAULT_GDB: &str = "arm-none-eabi-gdb";

/// **GDB server 的默认端口**（`debug` 能力）。
///
/// 这些数值不是我们编的：它们是各厂商 GDB server **文档里的默认监听端口** ——
/// `st-util` 4242、`JLinkGDBServer` 2331、`pyocd gdbserver` / `openocd` 3333。
/// 包里显式写了 `gdb_port` 就以包为准（探针包是后端事实的来源）；都没有就按这里取，
/// 报告里用 `result.gdbPortSource` 写清是哪一种 —— **不静默**。
pub fn gdb_server_default_port(tool: &str) -> Option<u16> {
    let base = tool.rsplit('/').next().unwrap_or(tool);
    if base.starts_with("st-util") {
        Some(4242)
    } else if base.starts_with("JLinkGDBServer") {
        Some(2331)
    } else if base.starts_with("pyocd") || base.starts_with("openocd") {
        Some(3333)
    } else {
        None
    }
}

/// 规范里认识的能力名（`spec/packages.md` §4.1 与 `spec/probes.md` §2）。
///
/// 这份表是**命令面的唯一来源**：`zl probe <能力>` 只认这里列的名字；
/// 探针包声明了不认识的名字 → `E9307`（**不许**静默忽略，否则能力矩阵会撒谎）。
pub const KNOWN_CAPABILITIES: &[&str] = &[
    "flash", "verify", "reset", "halt", "run", "step", "regs", "read", "write", "erase", "bp",
    "debug",
];

/// **版本判据**（`spec/packages.md` §4.1）：判断 `tool version_args` 的输出够不够格。
///
/// 为什么要把它做成"多候选 + 通配 + 可留空"三档，而不是一个写死的字符串：
/// 真实工具常常**只打印版本号、什么都不说** —— 实测 `st-flash --version` 的输出就是
/// 一行 `v1.9.0`。原先 `probe.toml` 写死 `version_expect = "st-flash"`（工具自己的名字），
/// 于是**每一次烧写**都停在 `E9301`（提示"版本不符或工具不对"，而工具明明是对的）。
/// 判据比事实更严，就会挡住用户；这里按"能证明工具是对的"来定：
///
/// - `single`（`version_expect`）/ `any`（`version_expect_any`）都是候选，**任意命中**即通过；
/// - 候选不含 `*` 时按**子串**比（老写法照样能用）；
/// - 含 `*` 时是**通配**：各段必须按顺序出现（`v*` 命中 `v1.9.0`、`v2.0.1`……），
///   于是"换了版本号"不会再挡住人；
/// - **一条候选都没声明**时，只要求命令**真的应答了**（输出非空）—— 要挡的是
///   "工具装坏了 / 路径指向别的东西"，不是"版本号长得不一样"。
///
/// 判据本身仍要能拦住"工具不对"：`single` 声明了却不命中 ⇒ 失败（不静默放行）。
pub fn version_ok(single: Option<&str>, any: &[String], output: &str) -> bool {
    let out = output.trim();
    match single {
        Some(s) if candidate_matches(s, out) => true,
        Some(_) => false,
        None => {
            if any.is_empty() {
                !out.is_empty()
            } else {
                any.iter().any(|c| candidate_matches(c, out))
            }
        }
    }
}

/// 单个候选是否命中：无 `*` = 子串；有 `*` = 各段**按顺序**出现（见 [`version_ok`]）。
pub fn candidate_matches(pattern: &str, output: &str) -> bool {
    if !pattern.contains('*') {
        return output.contains(pattern);
    }
    let mut rest = output;
    for seg in pattern.split('*') {
        if seg.is_empty() {
            continue;
        }
        match rest.find(seg) {
            Some(i) => rest = &rest[i + seg.len()..],
            None => return false,
        }
    }
    true
}

/// 取某个能力；探针没有该能力时给出**点名**的错误。
pub fn capability<'a>(probe: &'a Probe, name: &str) -> Result<&'a Capability, String> {
    probe.capabilities.get(name).ok_or_else(|| {
        format!(
            "探针 `{}` 不具备 `{name}` 能力（它有：{}）",
            probe.name,
            probe
                .capabilities
                .keys()
                .cloned()
                .collect::<Vec<_>>()
                .join(" / ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 产物格式的四种写法（`bin` / `elf` / `hex` / `uf2`）：`uf2` 是 R5 加的
    /// （`backend = "uf2"` 的包声明 `artifact = "uf2"`），未知取值仍必须报 `None`。
    #[test]
    fn artifact_formats_round_trip() {
        for (s, a) in [
            ("bin", Artifact::Bin),
            ("elf", Artifact::Elf),
            ("hex", Artifact::Hex),
            ("uf2", Artifact::Uf2),
        ] {
            assert_eq!(Artifact::parse(s), Some(a), "解析 {s}");
            assert_eq!(a.as_str(), s, "回写 {s}");
        }
        assert_eq!(Artifact::parse("srec"), None, "不认识的格式不许当缺省");
    }

    /// `backend = "uf2"` 的包：`artifact = "uf2"` 能加载，`capabilities = ["flash"]` 生效。
    #[test]
    fn parses_a_uf2_probe_package() {
        let dir = std::env::temp_dir().join(format!("zl-probe-uf2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("probe.toml"),
            "[probe]\nname = \"zhul/uf2\"\nbackend = \"uf2\"\nartifact = \"uf2\"\n\
             interface = \"msc\"\ncapabilities = [\"flash\"]\n",
        )
        .unwrap();
        let p = load_probe(&dir).expect("解析 UF2 探针包");
        assert_eq!(p.backend, Backend::Uf2);
        assert_eq!(p.backend.as_str(), "uf2");
        assert!(p.backend.is_native(), "动作由 zl 实现，不经外部命令");
        assert_eq!(p.artifact, Artifact::Uf2);
        assert_eq!(p.capability_names(), vec!["flash"]);
        assert!(p.tool.is_none(), "原生后端不写 tool");
        assert!(!p.template_ignored, "没写模板就没什么可忽略的");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **真实观测**：`st-flash --version`（stlink 1.9.0）的输出就是这一行 ——
    /// 没有工具名、没有多余的话。判据必须以它为准。
    const ST_FLASH_VERSION_OUT: &str = "v1.9.0\n";

    /// 官方 ST-Link 包**原先**写死的判据（工具自己的名字）**必须判不通过** ——
    /// 这一条就是"判据比事实更严 ⇒ 每次烧写都被挡住"的复现。
    #[test]
    fn the_old_hardcoded_criterion_rejects_the_real_output() {
        assert!(
            !version_ok(Some("st-flash"), &[], ST_FLASH_VERSION_OUT),
            "写死 `st-flash` 时，真实输出 `v1.9.0` 必然不命中 —— 这正是 E9301 的来源"
        );
    }

    /// 现在官方包用的判据（多候选 + 通配）对真实输出必须通过，
    /// 而且**换版本号照样通过**（`v*` 是形状，不是具体版本）。
    #[test]
    fn the_shipped_criterion_accepts_real_and_future_outputs() {
        let any = vec![
            "v*".to_string(),
            "stlink".to_string(),
            "st-flash".to_string(),
            "ST-LINK".to_string(),
        ];
        for out in [
            "v1.9.0\n",
            "v1.6.1",
            "v2.0.0",
            "st-flash 1.9.0",
            "ST-LINK v3.1",
        ] {
            assert!(
                version_ok(None, &any, out),
                "官方包的判据应接受 `{out}`（跨版本稳定）"
            );
        }
        // 不是这个工具（没有版本号形状、也没有工具名）⇒ 仍然拦住
        assert!(
            !version_ok(None, &any, "pyocd 0.36.0"),
            "别的工具不该冒充 ST-Link"
        );
        assert!(!version_ok(None, &any, ""), "空输出 = 工具没应答，拦");
    }

    /// 一条候选都没声明 ⇒ 只要求"工具真的应答了"，**不猜版本长什么样**：
    /// 这是"可选字段"那一档，最不容易挡住用户。
    #[test]
    fn no_candidate_means_any_answer_is_enough() {
        assert!(version_ok(None, &[], "whatever 1.2.3"));
        assert!(!version_ok(None, &[], "   "), "没应答（空输出）要拦");
    }

    /// 通配是**各段按顺序出现**，不是"必须从头匹配"；不含 `*` 时是子串。
    #[test]
    fn candidate_matching_rules() {
        assert!(candidate_matches("v*", "v1.9.0"));
        assert!(candidate_matches("*9.0", "v1.9.0"));
        assert!(candidate_matches("v*9", "v1.9.0"));
        assert!(
            candidate_matches("st-flash", "st-flash 1.9.0"),
            "无 * = 子串"
        );
        assert!(
            !candidate_matches("9*v", "v1.9.0"),
            "顺序不能反（9 在 v 之后）"
        );
        assert!(!candidate_matches("v*", "stlink"), "没有 v 就不命中");
    }

    /// 探针清单解析：`version_expect_any` 是字符串数组，`version_expect` 照旧。
    #[test]
    fn parses_the_version_criteria_from_probe_toml() {
        let dir = std::env::temp_dir().join(format!("zl-probe-version-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("probe.toml"),
            "[probe]\nname = \"acme/p\"\ntool = \"st-flash\"\nartifact = \"bin\"\n\
             command = [\"st-flash\", \"write\", \"{artifact}\", \"{addr}\"]\n\
             version_args = [\"--version\"]\n\
             version_expect_any = [\"v*\", \"stlink\"]\n",
        )
        .unwrap();
        let p = load_probe(&dir).expect("解析 probe.toml");
        assert_eq!(p.version_args, vec!["--version".to_string()]);
        assert_eq!(
            p.version_expect_any,
            vec!["v*".to_string(), "stlink".to_string()]
        );
        assert_eq!(p.version_expect, None, "没声明就是 None（可选字段）");
        assert!(version_ok(
            p.version_expect.as_deref(),
            &p.version_expect_any,
            ST_FLASH_VERSION_OUT
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
