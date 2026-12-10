//! `zl-hw` —— 硬件声明模型、确定性网表 IR、电气规则检查（ERC）与一期交接物导出。
//!
//! 设计依据：[`docs/13-硬件产出与电气检查.md`](../../docs/13-硬件产出与电气检查.md)（一期范围）：
//! - 硬件声明模型（§2）：`[hardware]` 的 `io_voltage`、`rails`、`requires`、`waivers`；
//! - 网表 IR（§4）：确定性 `netlist.json`（组件按 `ref`、网络按 `name`、引脚按字典序，无时间戳与绝对路径）；
//! - 电气规则检查 ERC（§5）：`H1001`（缺上拉）、`H1002`（重复驱动）、`H1004`（电压域冲突）、
//!   `H1040`（必需引脚未连接）、`H1090`（声明缺失/非法），码表与 `spec/diagnostics.json` 一致；
//! - 一期交接物（§6）：`netlist.json`、接线表（CSV/Markdown）、引脚分配图（SVG）、BOM 草稿（不编造字段）、ERC 报告。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use zl_diag::Diagnostic;

/// 硬件电源轨声明（`docs/13 §2`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PowerRail {
    /// 电源轨名（如 `"3V3"`）。
    pub name: String,
    /// 来源（如 `"ldo"` / `"buck"`）。
    pub source: String,
    /// 最大电流能力（如 `"300mA"`）。
    pub max_current: String,
}

/// 硬件外部电路需求（`docs/13 §2` 的 `[hardware] requires`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareRequirement {
    /// 需求类型：`pullup` / `series` / `transceiver` / `termination` / `crystal` / `decoupling` / `device`。
    pub kind: String,
    /// 作用的总线或网络名（如 `"i2c1"` / `"led1"` / `"I2C1_SCL"`）。
    pub target: String,
    /// 参数值（如 `"4.7k"` / `"330R"` / `"120R"`）；缺失时为空字符串。
    pub value: String,
    /// 器件型号（可选，来自包声明，不编造）。
    pub part: String,
    /// IO 电压域（可选，如 `"3V3"` / `"5V"`）。
    pub io_voltage: String,
    /// 声明来源包（可追溯 `declared_by`）。
    pub declared_by: String,
    /// 原因说明。
    pub reason: String,
}

/// ERC 豁免条目（`docs/13 §5`：`reason` 不得为空，否则报 `H1090`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiver {
    /// 豁免的诊断码（如 `"H1031"`）。
    pub code: String,
    /// 豁免原因（必填）。
    pub reason: String,
    /// 有效期（可选）。
    pub until: Option<String>,
}

/// 单个引脚的电气驱动方向（用于 `H1002` 重复驱动检查）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinDrive {
    /// 推挽输出（同一网络出现 >= 2 个推挽输出 ⇒ `H1002`）。
    PushPullOutput,
    /// 开漏输出（共享总线需上拉，否则 `H1001`）。
    OpenDrain,
    /// 输入（高阻）。
    Input,
    /// 电源/被动引脚。
    Passive,
}

/// 网表组件（`docs/13 §4`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    /// 唯一参考标号（如 `"U1"`、`"D1"`）。
    pub refdes: String,
    /// 型号（来自芯片/板级/驱动包；缺失时为空，不编造）。
    pub part: String,
    /// 封装（来自包声明；缺失时为空，不编造）。
    pub package: String,
    /// 角色（如 `"mcu"` / `"device"` / `"transceiver"`）。
    pub role: String,
    /// 声明来源包名。
    pub declared_by: String,
}

/// 网表中的一根网络（`docs/13 §4`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Net {
    /// 网络名（全局唯一）。
    pub name: String,
    /// 连接的引脚列表（形如 `"U1.PC13"`），序列化时自动按字典序去重排序。
    pub pins: Vec<String>,
    /// 该网络上的电气需求标签（形如 `"pullup:4.7k"`），序列化时按字典序排序。
    pub requires: Vec<String>,
    /// 每个引脚的驱动形态（用于 ERC 检查，不猜测）。
    pub drives: BTreeMap<String, PinDrive>,
    /// 该网络是否已声明外部上拉（供 `H1001` 检查）。
    pub has_pullup: bool,
}

/// 网表目标信息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetlistTarget {
    /// 芯片包名（如 `"st/stm32f103c8t6"`）。
    pub chip: String,
    /// 板级包名（如 `"zhul/bluepill"`）。
    pub board: String,
}

/// 网表附加属性（键按字典序输出）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NetlistAttributes {
    /// 引脚 → IO 电压域（如 `"U1.PC13" -> "3V3"`）。
    pub io_voltage: BTreeMap<String, String>,
    /// 未连接的芯片必需引脚（如 `["U1.VDDA"]`）。
    pub unconnected_required_pins: Vec<String>,
}

/// 确定性硬件网表 IR（`docs/13 §4`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Netlist {
    /// Schema 版本（固定 `"1.0"`）。
    pub schema_version: String,
    /// 目标芯片与板子。
    pub target: NetlistTarget,
    /// 组件列表（构造/序列化时按 `refdes` 稳定排序）。
    pub components: Vec<Component>,
    /// 网络列表（构造/序列化时按 `name` 稳定排序）。
    pub nets: Vec<Net>,
    /// 属性表。
    pub attributes: NetlistAttributes,
    /// ERC 豁免列表。
    pub waivers: Vec<Waiver>,
}

impl Netlist {
    /// 规范化内部顺序（保证同一输入产出逐字节一致的 JSON）。
    pub fn canonicalize(&mut self) {
        self.components.sort_by(|a, b| a.refdes.cmp(&b.refdes));
        self.nets.sort_by(|a, b| a.name.cmp(&b.name));
        for net in &mut self.nets {
            net.pins.sort();
            net.pins.dedup();
            net.requires.sort();
            net.requires.dedup();
        }
        self.attributes.unconnected_required_pins.sort();
        self.attributes.unconnected_required_pins.dedup();
    }

    /// 序列化为确定性 `netlist.json`（格式稳定、无时间戳与绝对路径）。
    pub fn to_json(&self) -> String {
        let mut canon = self.clone();
        canon.canonicalize();
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str(&format!(
            "  \"schemaVersion\": {},\n",
            json_str(&canon.schema_version)
        ));
        out.push_str(&format!(
            "  \"target\": {{ \"chip\": {}, \"board\": {} }},\n",
            json_str(&canon.target.chip),
            json_str(&canon.target.board)
        ));

        // components
        out.push_str("  \"components\": [\n");
        for (i, c) in canon.components.iter().enumerate() {
            let comma = if i + 1 < canon.components.len() {
                ","
            } else {
                ""
            };
            out.push_str(&format!(
                "    {{ \"ref\": {}, \"part\": {}, \"package\": {}, \"role\": {}, \"declared_by\": {} }}{comma}\n",
                json_str(&c.refdes),
                json_str(&c.part),
                json_str(&c.package),
                json_str(&c.role),
                json_str(&c.declared_by),
            ));
        }
        out.push_str("  ],\n");

        // nets
        out.push_str("  \"nets\": [\n");
        for (i, n) in canon.nets.iter().enumerate() {
            let comma = if i + 1 < canon.nets.len() { "," } else { "" };
            let pins: Vec<String> = n.pins.iter().map(|p| json_str(p)).collect();
            let reqs: Vec<String> = n.requires.iter().map(|r| json_str(r)).collect();
            out.push_str(&format!(
                "    {{ \"name\": {}, \"pins\": [{}], \"requires\": [{}] }}{comma}\n",
                json_str(&n.name),
                pins.join(", "),
                reqs.join(", "),
            ));
        }
        out.push_str("  ],\n");

        // attributes
        out.push_str("  \"attributes\": {\n");
        out.push_str("    \"io_voltage\": {");
        for (i, (pin, volt)) in canon.attributes.io_voltage.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&format!("{}: {}", json_str(pin), json_str(volt)));
        }
        out.push_str("},\n");
        let unconn: Vec<String> = canon
            .attributes
            .unconnected_required_pins
            .iter()
            .map(|p| json_str(p))
            .collect();
        out.push_str(&format!(
            "    \"unconnected_required_pins\": [{}]\n",
            unconn.join(", ")
        ));
        out.push_str("  }\n");
        out.push_str("}\n");
        out
    }
}

/// 一条 ERC 检查发现。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErcFinding {
    /// 诊断码（`H1001` / `H1002` / `H1004` / `H1040` / `H1090` 等）。
    pub code: &'static str,
    /// 严重级别（`"error"` / `"warning"`）。
    pub severity: &'static str,
    /// 受影响的网络或引脚。
    pub subject: String,
    /// 人类可读说明。
    pub message: String,
    /// 是否被合法 `waiver` 豁免。
    pub waived: bool,
    /// 豁免原因（若有）。
    pub waiver_reason: Option<String>,
}

/// ERC 检查报告。
#[derive(Debug, Clone)]
pub struct ErcReport {
    /// 全部发现（按 code + subject 稳定排序）。
    pub findings: Vec<ErcFinding>,
    /// 对应 `zl-diag` 结构化诊断（未豁免项）。
    pub diagnostics: Vec<Diagnostic>,
}

impl ErcReport {
    /// 未豁免错误数。
    pub fn error_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| !f.waived && f.severity == "error")
            .count()
    }

    /// 未豁免警告数。
    pub fn warning_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| !f.waived && f.severity == "warning")
            .count()
    }

    /// 是否通过（无未豁免错误）。
    pub fn is_ok(&self) -> bool {
        self.error_count() == 0
    }

    /// 格式化为人类可读文本报告（`docs/13 §5`）。
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "ERC: {} errors, {} warnings\n",
            self.error_count(),
            self.warning_count()
        );
        for f in &self.findings {
            let tag = if f.waived {
                format!(" [waived: {}]", f.waiver_reason.as_deref().unwrap_or(""))
            } else if f.severity == "warning" {
                " (warning)".to_string()
            } else {
                String::new()
            };
            out.push_str(&format!(
                "  {}  {}: {}{}\n",
                f.code, f.subject, f.message, tag
            ));
        }
        out
    }

    /// 格式化为确定性 JSON 报告。
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str("  \"schemaVersion\": \"1.0\",\n");
        out.push_str(&format!("  \"errors\": {},\n", self.error_count()));
        out.push_str(&format!("  \"warnings\": {},\n", self.warning_count()));
        out.push_str("  \"findings\": [\n");
        for (i, f) in self.findings.iter().enumerate() {
            let comma = if i + 1 < self.findings.len() { "," } else { "" };
            out.push_str(&format!(
                "    {{ \"code\": {}, \"severity\": {}, \"subject\": {}, \"message\": {}, \"waived\": {} }}{comma}\n",
                json_str(f.code),
                json_str(f.severity),
                json_str(&f.subject),
                json_str(&f.message),
                if f.waived { "true" } else { "false" },
            ));
        }
        out.push_str("  ]\n");
        out.push_str("}\n");
        out
    }
}

/// 运行一期基础 ERC 规则（`docs/13 §5`）：
/// - `H1001`：开漏网络或声明需要 `pullup` 的网络缺少上拉声明；
/// - `H1002`：同一网络存在 >= 2 个推挽输出驱动（短路风险）；
/// - `H1004`：同一网络连接的引脚存在不兼容的电压域（如 `5V` 与 `3V3`）；
/// - `H1040`：存在未连接的芯片必需引脚；
/// - `H1090`：网表声明不完整（缺少 chip/board 名称或 waiver 缺 reason）。
pub fn run_erc(netlist: &Netlist) -> ErcReport {
    let mut findings: Vec<ErcFinding> = Vec::new();
    let mut diagnostics: Vec<Diagnostic> = Vec::new();

    // 校验豁免表合法性（docs/13 §5：缺 reason 必须报错 H1090）
    let mut valid_waivers: BTreeMap<&str, &str> = BTreeMap::new();
    for w in &netlist.waivers {
        if w.reason.trim().is_empty() {
            findings.push(ErcFinding {
                code: "H1090",
                severity: "error",
                subject: format!("waiver:{}", w.code),
                message: format!("豁免 `{}` 缺少必填的 reason 说明", w.code),
                waived: false,
                waiver_reason: None,
            });
            diagnostics.push(
                Diagnostic::new("H1090").arg("what", format!("waiver {} 缺少 reason", w.code)),
            );
        } else {
            valid_waivers.insert(w.code.as_str(), w.reason.as_str());
        }
    }

    let mut push_finding =
        |code: &'static str, severity: &'static str, subject: String, msg: String| {
            if let Some(reason) = valid_waivers.get(code) {
                findings.push(ErcFinding {
                    code,
                    severity,
                    subject,
                    message: msg,
                    waived: true,
                    waiver_reason: Some((*reason).to_string()),
                });
            } else {
                findings.push(ErcFinding {
                    code,
                    severity,
                    subject: subject.clone(),
                    message: msg.clone(),
                    waived: false,
                    waiver_reason: None,
                });
                diagnostics.push(Diagnostic::new(code).note(format!("{subject}: {msg}")));
            }
        };

    // H1090：基本声明完整度
    if netlist.target.chip.trim().is_empty() || netlist.target.board.trim().is_empty() {
        push_finding(
            "H1090",
            "error",
            "target".to_string(),
            "缺少 chip 或 board 目标声明（不猜测默认值）".to_string(),
        );
    }

    // 逐网络检查 H1001 / H1002 / H1004
    for net in &netlist.nets {
        // H1001：开漏或显式 requires pullup 却无上拉声明
        let has_open_drain = net.drives.values().any(|d| *d == PinDrive::OpenDrain);
        let requires_pullup = net.requires.iter().any(|r| r.starts_with("pullup"));
        if (has_open_drain || requires_pullup) && !net.has_pullup {
            push_finding(
                "H1001",
                "error",
                net.name.clone(),
                "开漏/共享总线网络缺少上拉电阻声明".to_string(),
            );
        }

        // H1002：同一网络存在多个推挽输出驱动
        let push_pull_drivers: Vec<&String> = net
            .drives
            .iter()
            .filter_map(|(pin, d)| (*d == PinDrive::PushPullOutput).then_some(pin))
            .collect();
        if push_pull_drivers.len() >= 2 {
            let list: Vec<&str> = push_pull_drivers.iter().map(|s| s.as_str()).collect();
            push_finding(
                "H1002",
                "error",
                net.name.clone(),
                format!("同一网络存在多个推挽输出驱动（{}）", list.join(", ")),
            );
        }

        // H1004：电压域冲突
        let domains: BTreeSet<&str> = net
            .pins
            .iter()
            .filter_map(|p| netlist.attributes.io_voltage.get(p).map(String::as_str))
            .collect();
        if domains.len() >= 2 {
            let ds: Vec<&str> = domains.into_iter().collect();
            push_finding(
                "H1004",
                "error",
                net.name.clone(),
                format!("电压域不兼容：同一网络混接 {}", ds.join(" 与 ")),
            );
        }
    }

    // H1040：未连接的芯片必需引脚
    for pin in &netlist.attributes.unconnected_required_pins {
        push_finding(
            "H1040",
            "error",
            pin.clone(),
            "芯片必需引脚未连接或未声明处理方式".to_string(),
        );
    }

    findings.sort_by(|a, b| a.code.cmp(b.code).then(a.subject.cmp(&b.subject)));
    ErcReport {
        findings,
        diagnostics,
    }
}

/// 导出接线表（CSV，确定性排序）。
pub fn export_wiring_csv(netlist: &Netlist) -> String {
    let mut canon = netlist.clone();
    canon.canonicalize();
    let mut out = String::from("net,pins,requires\n");
    for n in &canon.nets {
        out.push_str(&format!(
            "{},{},{}\n",
            csv_cell(&n.name),
            csv_cell(&n.pins.join("; ")),
            csv_cell(&n.requires.join("; "))
        ));
    }
    out
}

/// 导出接线表（Markdown）。
pub fn export_wiring_markdown(netlist: &Netlist) -> String {
    let mut canon = netlist.clone();
    canon.canonicalize();
    let mut out = String::from("# 接线表\n\n| 网络 | 引脚 | 电气需求 |\n| --- | --- | --- |\n");
    for n in &canon.nets {
        let reqs = if n.requires.is_empty() {
            "—".to_string()
        } else {
            n.requires.join(", ")
        };
        out.push_str(&format!(
            "| `{}` | {} | {} |\n",
            n.name,
            n.pins.join(", "),
            reqs
        ));
    }
    out
}

/// 导出 BOM 草稿（CSV；缺失字段明确标「未声明」，绝不编造封装或型号）。
pub fn export_bom_csv(netlist: &Netlist) -> String {
    let mut canon = netlist.clone();
    canon.canonicalize();
    let mut out = String::from("ref,part,package,role,declared_by\n");
    for c in &canon.components {
        let part = if c.part.is_empty() {
            "未声明"
        } else {
            &c.part
        };
        let pkg = if c.package.is_empty() {
            "未声明"
        } else {
            &c.package
        };
        let decl = if c.declared_by.is_empty() {
            "未声明"
        } else {
            &c.declared_by
        };
        out.push_str(&format!(
            "{},{},{},{},{}\n",
            csv_cell(&c.refdes),
            csv_cell(part),
            csv_cell(pkg),
            csv_cell(&c.role),
            csv_cell(decl)
        ));
    }
    out
}

/// 导出确定性引脚分配图（SVG）。
pub fn export_pinout_svg(netlist: &Netlist) -> String {
    let mut canon = netlist.clone();
    canon.canonicalize();
    let row_h = 26usize;
    let height = 70 + canon.nets.len().max(1) * row_h;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"{height}\" viewBox=\"0 0 640 {height}\">\n"
    );
    out.push_str("  <rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n");
    out.push_str(&format!(
        "  <text x=\"16\" y=\"28\" font-family=\"monospace\" font-size=\"14\" font-weight=\"bold\">{} ({})</text>\n",
        xml_escape(&canon.target.board),
        xml_escape(&canon.target.chip)
    ));
    for (i, n) in canon.nets.iter().enumerate() {
        let y = 56 + i * row_h;
        out.push_str(&format!(
            "  <text x=\"16\" y=\"{y}\" font-family=\"monospace\" font-size=\"12\">{} : {}</text>\n",
            xml_escape(&n.name),
            xml_escape(&n.pins.join(" -- "))
        ));
    }
    out.push_str("</svg>\n");
    out
}

/// 一次导出全部一期交接物到 `out_dir`（`docs/13 §6`）。
pub fn export_handoff(netlist: &Netlist, erc: &ErcReport, out_dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(out_dir)?;
    std::fs::write(out_dir.join("netlist.json"), netlist.to_json())?;
    std::fs::write(out_dir.join("wiring.csv"), export_wiring_csv(netlist))?;
    std::fs::write(out_dir.join("wiring.md"), export_wiring_markdown(netlist))?;
    std::fs::write(out_dir.join("bom.csv"), export_bom_csv(netlist))?;
    std::fs::write(out_dir.join("pinout.svg"), export_pinout_svg(netlist))?;
    std::fs::write(out_dir.join("erc-report.txt"), erc.to_text())?;
    std::fs::write(out_dir.join("erc-report.json"), erc.to_json())?;
    std::fs::write(
        out_dir.join("README.md"),
        "# 硬件交接物说明\n\n\
         - `netlist.json`：确定性硬件网表 IR（schema 1.0），供脚本与 EDA 消费。\n\
         - `wiring.csv` / `wiring.md`：按网络与引脚字典序排列的接线表。\n\
         - `pinout.svg`：引脚分配概览图。\n\
         - `bom.csv`：BOM 草稿（仅来自包声明，缺失字段标注「未声明」，不编造参数）。\n\
         - `erc-report.txt` / `erc-report.json`：电气规则检查（ERC）报告。\n",
    )?;
    Ok(())
}

/// 从编译器外设列表构建网表的输入条目（由 CLI 从 MIR `Program::periphs` 映射而来，
/// 保持 `zl-hw` 不依赖 `zl-mir` 的单向分层）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriphPinInfo {
    /// 外设实例名（如 `"led"`）。
    pub name: String,
    /// 外设种类路径（如 `"Gpio.Output"` / `"I2c.Master"`）。
    pub kind: String,
    /// 物理引脚（端口字母如 `'C'`，位号如 `13`）；总线型外设为 `None`。
    pub pin: Option<(char, u8)>,
    /// 是否开漏。
    pub open_drain: bool,
}

/// 从真实工程的芯片/板级包名与外设列表构建确定性 [`Netlist`]。
///
/// 不编造任何未声明字段：封装留空（BOM 导出时显式标为「未声明」），
/// 电压域仅在传入 `io_voltage` 时写入。
pub fn build_netlist_from_periphs(
    chip: &str,
    board: &str,
    io_voltage: Option<&str>,
    periphs: &[PeriphPinInfo],
) -> Netlist {
    let mcu_part = chip.rsplit('/').next().unwrap_or("").to_ascii_uppercase();
    let mut components = Vec::new();
    if !chip.is_empty() {
        components.push(Component {
            refdes: "U1".to_string(),
            part: mcu_part,
            package: String::new(),
            role: "mcu".to_string(),
            declared_by: chip.to_string(),
        });
    }

    let mut nets = Vec::new();
    let mut io_volts = BTreeMap::new();

    for p in periphs {
        let net_name = p.name.to_ascii_uppercase();
        let mut pins = Vec::new();
        let mut drives = BTreeMap::new();
        let mut requires = Vec::new();

        let drive = if p.open_drain || p.kind.starts_with("I2c") {
            PinDrive::OpenDrain
        } else if p.kind.starts_with("Gpio.Input")
            || p.kind == "Adc"
            || p.kind == "AnalogIn"
            || p.kind == "Timer.Capture"
            || p.kind.starts_with("PwmCapture")
        {
            PinDrive::Input
        } else if p.kind.starts_with("Gpio.Output")
            || p.kind.starts_with("Pwm")
            || p.kind.starts_with("Uart")
            || p.kind.starts_with("Spi")
        {
            PinDrive::PushPullOutput
        } else {
            PinDrive::Passive
        };

        if p.kind.starts_with("I2c") {
            requires.push("pullup:declared-required".to_string());
        }

        if let Some((port, bit)) = p.pin {
            let pin_id = format!("U1.P{}{}", port.to_ascii_uppercase(), bit);
            if let Some(v) = io_voltage {
                io_volts.insert(pin_id.clone(), v.to_string());
            }
            drives.insert(pin_id.clone(), drive);
            pins.push(pin_id);
        }

        nets.push(Net {
            name: net_name,
            pins,
            requires,
            drives,
            has_pullup: false,
        });
    }

    let mut nl = Netlist {
        schema_version: "1.0".to_string(),
        target: NetlistTarget {
            chip: chip.to_string(),
            board: board.to_string(),
        },
        components,
        nets,
        attributes: NetlistAttributes {
            io_voltage: io_volts,
            unconnected_required_pins: Vec::new(),
        },
        waivers: Vec::new(),
    };
    nl.canonicalize();
    nl
}

/// 从 `zl.toml` 的 `[hardware]` 段解析出的硬件补充声明（`docs/13 §2` & `§5`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HardwareConfig {
    /// 全局默认 IO 电压域（如 `"3V3"`）。
    pub io_voltage: Option<String>,
    /// 已声明上拉的网络/总线名集合（小写匹配）。
    pub pullup_targets: BTreeSet<String>,
    /// ERC 豁免列表。
    pub waivers: Vec<Waiver>,
}

/// 解析 `zl.toml` 中的 `[hardware]` 段（支持 `io_voltage`、`requires` 中的 `pullup`、`waivers`）。
pub fn parse_hardware_toml(toml_text: &str) -> HardwareConfig {
    let mut cfg = HardwareConfig::default();
    let mut in_hw = false;
    let mut list_mode: Option<&str> = None;

    for raw in toml_text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && !line.starts_with("[[") && line.ends_with(']') {
            in_hw = line == "[hardware]";
            list_mode = None;
            continue;
        }
        if !in_hw {
            continue;
        }

        if let Some(rest) = line.strip_prefix("io_voltage") {
            if let Some(val) = rest.trim().strip_prefix('=') {
                let s = val.trim().trim_matches('"');
                if !s.is_empty() {
                    cfg.io_voltage = Some(s.to_string());
                }
            }
            continue;
        }

        if line.starts_with("waivers") && line.contains('[') {
            list_mode = Some("waivers");
        } else if line.starts_with("requires") && line.contains('[') {
            list_mode = Some("requires");
        }

        if let Some(mode) = list_mode {
            // 解析单行内联表 `{ key = "val", ... }`
            let mut rest = line;
            while let Some(open) = rest.find('{') {
                let after_open = &rest[open + 1..];
                let Some(close) = after_open.find('}') else {
                    break;
                };
                let body = &after_open[..close];
                let kv = parse_inline_kv(body);
                match mode {
                    "waivers" => {
                        if let Some(code) = kv.get("code") {
                            cfg.waivers.push(Waiver {
                                code: code.clone(),
                                reason: kv.get("reason").cloned().unwrap_or_default(),
                                until: kv.get("until").cloned(),
                            });
                        }
                    }
                    "requires" if kv.get("kind").map(String::as_str) == Some("pullup") => {
                        if let Some(t) = kv.get("bus").or_else(|| kv.get("net")) {
                            cfg.pullup_targets.insert(t.to_ascii_lowercase());
                        }
                    }
                    _ => {}
                }
                rest = &after_open[close + 1..];
            }
            if line.ends_with(']') {
                list_mode = None;
            }
        }
    }
    cfg
}

fn parse_inline_kv(body: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for pair in body.split(',') {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim().trim_matches('"');
        if !key.is_empty() {
            out.insert(key.to_string(), val.to_string());
        }
    }
    out
}

/// 将 [`HardwareConfig`] 应用到已有 [`Netlist`]（设置 `io_voltage`、上拉声明与 `waivers`）。
pub fn apply_hardware_config(netlist: &mut Netlist, cfg: &HardwareConfig) {
    if let Some(v) = &cfg.io_voltage {
        for net in &netlist.nets {
            for pin in &net.pins {
                netlist
                    .attributes
                    .io_voltage
                    .entry(pin.clone())
                    .or_insert_with(|| v.clone());
            }
        }
    }
    for net in &mut netlist.nets {
        let lower = net.name.to_ascii_lowercase();
        if cfg.pullup_targets.contains(&lower) {
            net.has_pullup = true;
        }
    }
    netlist.waivers.extend(cfg.waivers.iter().cloned());
    netlist.canonicalize();
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn csv_cell(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bluepill_netlist() -> Netlist {
        let mut io_voltage = BTreeMap::new();
        io_voltage.insert("U1.PC13".to_string(), "3V3".to_string());
        io_voltage.insert("D1.A".to_string(), "3V3".to_string());
        io_voltage.insert("U1.PB6".to_string(), "3V3".to_string());
        io_voltage.insert("U2.SCL".to_string(), "3V3".to_string());

        let mut led_drives = BTreeMap::new();
        led_drives.insert("U1.PC13".to_string(), PinDrive::PushPullOutput);
        led_drives.insert("D1.A".to_string(), PinDrive::Passive);

        let mut i2c_drives = BTreeMap::new();
        i2c_drives.insert("U1.PB6".to_string(), PinDrive::OpenDrain);
        i2c_drives.insert("U2.SCL".to_string(), PinDrive::OpenDrain);

        Netlist {
            schema_version: "1.0".to_string(),
            target: NetlistTarget {
                chip: "st/stm32f103c8t6".to_string(),
                board: "zhul/bluepill".to_string(),
            },
            components: vec![
                Component {
                    refdes: "U1".to_string(),
                    part: "STM32F103C8T6".to_string(),
                    package: "LQFP48".to_string(),
                    role: "mcu".to_string(),
                    declared_by: "st/stm32f103c8t6".to_string(),
                },
                Component {
                    refdes: "D1".to_string(),
                    part: "LED-GREEN".to_string(),
                    package: String::new(),
                    role: "device".to_string(),
                    declared_by: "zhul/bluepill".to_string(),
                },
            ],
            nets: vec![
                Net {
                    name: "LED1".to_string(),
                    pins: vec!["U1.PC13".to_string(), "D1.A".to_string()],
                    requires: vec!["series:330R".to_string()],
                    drives: led_drives,
                    has_pullup: false,
                },
                Net {
                    name: "I2C1_SCL".to_string(),
                    pins: vec!["U1.PB6".to_string(), "U2.SCL".to_string()],
                    requires: vec!["pullup:4.7k".to_string()],
                    drives: i2c_drives,
                    has_pullup: true,
                },
            ],
            attributes: NetlistAttributes {
                io_voltage,
                unconnected_required_pins: Vec::new(),
            },
            waivers: Vec::new(),
        }
    }

    #[test]
    fn netlist_json_is_byte_deterministic_regardless_of_input_order() {
        let a = sample_bluepill_netlist();
        let mut b = sample_bluepill_netlist();
        b.components.reverse();
        b.nets.reverse();
        for n in &mut b.nets {
            n.pins.reverse();
        }
        let ja = a.to_json();
        let jb = b.to_json();
        assert_eq!(ja, jb, "相同声明打乱顺序后输出必须逐字节一致");
        assert!(ja.contains("\"schemaVersion\": \"1.0\""));
        assert!(ja.contains("\"I2C1_SCL\""));
    }

    #[test]
    fn erc_passes_clean_netlist_and_catches_all_four_basic_violations() {
        let clean = sample_bluepill_netlist();
        let ok = run_erc(&clean);
        assert!(ok.is_ok(), "合规网表应无错误：{}", ok.to_text());

        // 负例 1：去掉上拉声明 ⇒ 必须报 H1001
        let mut no_pullup = sample_bluepill_netlist();
        no_pullup.nets[1].has_pullup = false;
        let r1 = run_erc(&no_pullup);
        assert!(r1.findings.iter().any(|f| f.code == "H1001" && !f.waived));

        // 负例 2：同一网络双推挽输出 ⇒ 必须报 H1002
        let mut dual_drive = sample_bluepill_netlist();
        dual_drive.nets[0]
            .drives
            .insert("D1.A".to_string(), PinDrive::PushPullOutput);
        let r2 = run_erc(&dual_drive);
        assert!(r2.findings.iter().any(|f| f.code == "H1002" && !f.waived));

        // 负例 3：电压域冲突（5V 接 3V3）⇒ 必须报 H1004
        let mut volt_conflict = sample_bluepill_netlist();
        volt_conflict
            .attributes
            .io_voltage
            .insert("U2.SCL".to_string(), "5V".to_string());
        let r3 = run_erc(&volt_conflict);
        assert!(r3.findings.iter().any(|f| f.code == "H1004" && !f.waived));

        // 负例 4：必需引脚未连接 ⇒ 必须报 H1040
        let mut unconn = sample_bluepill_netlist();
        unconn
            .attributes
            .unconnected_required_pins
            .push("U1.VDDA".to_string());
        let r4 = run_erc(&unconn);
        assert!(r4.findings.iter().any(|f| f.code == "H1040" && !f.waived));
    }

    #[test]
    fn handoff_exports_all_artifacts_without_fabricating_missing_fields() {
        let nl = sample_bluepill_netlist();
        let erc = run_erc(&nl);
        let dir = std::env::temp_dir().join(format!("zl-hw-handoff-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        export_handoff(&nl, &erc, &dir).expect("export handoff");

        for f in [
            "netlist.json",
            "wiring.csv",
            "wiring.md",
            "bom.csv",
            "pinout.svg",
            "erc-report.txt",
            "erc-report.json",
            "README.md",
        ] {
            assert!(dir.join(f).is_file(), "缺少交接物 {f}");
        }
        let bom = std::fs::read_to_string(dir.join("bom.csv")).unwrap();
        assert!(
            bom.contains("D1,LED-GREEN,未声明,device,zhul/bluepill"),
            "缺失封装必须标「未声明」而不编造：{bom}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_hardware_toml_and_applies_pullup_and_waivers() {
        let toml = r#"
[package]
name = "demo"
version = "0.1.0"

[hardware]
io_voltage = "3V3"
requires = [
  { kind = "pullup", bus = "i2c1_scl", value = "4.7k", to = "3V3" },
]
waivers = [
  { code = "H1040", reason = "演示板未引出 VDDA", until = "1.0" },
]
"#;
        let cfg = parse_hardware_toml(toml);
        assert_eq!(cfg.io_voltage.as_deref(), Some("3V3"));
        assert!(cfg.pullup_targets.contains("i2c1_scl"));
        assert_eq!(cfg.waivers.len(), 1);

        let mut nl = sample_bluepill_netlist();
        nl.nets[1].has_pullup = false;
        nl.attributes
            .unconnected_required_pins
            .push("U1.VDDA".to_string());
        apply_hardware_config(&mut nl, &cfg);

        let erc = run_erc(&nl);
        assert!(
            erc.is_ok(),
            "应用 pullup 与合法 waiver 后 ERC 应通过：{}",
            erc.to_text()
        );

        // 缺 reason 的 waiver 必须触发 H1090
        let bad = parse_hardware_toml("[hardware]\nwaivers = [{ code = \"H1040\" }]\n");
        let mut nl2 = sample_bluepill_netlist();
        apply_hardware_config(&mut nl2, &bad);
        let erc2 = run_erc(&nl2);
        assert!(erc2.findings.iter().any(|f| f.code == "H1090"));
    }
}
