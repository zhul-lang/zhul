//! 探针动作的**统一报告**（[`spec/probes.md`](../../../spec/probes.md) §3）。
//!
//! 一条硬规矩：**JSON 是权威，text 由同一份结构渲染**。所以本模块里
//! [`Report::to_json`] 与 [`Report::to_text`] 都只读 [`Report`] 的字段 ——
//! 想加一个字段就必须两处同时出现（漏了 text 会被"同源对账"的测试抓住）。
//!
//! 错误一律走 [`ErrKind`]（**机器判据**）+ `zl_diag::Diagnostic`（码与消息的唯一来源）：
//! 脚本按 `error.detail.kind` 分支，不去解析中文消息。

use std::collections::BTreeMap;
use std::fmt::Write as _;

use zl_diag::Diagnostic;
use zl_json::Json;

/// 契约版本（`MAJOR.MINOR`；MINOR 只增字段，MAJOR 才允许删除或改语义）。
pub const SCHEMA_VERSION: &str = "1.0";

/// 报告里的一个结构化取值。
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// 字符串。
    Str(String),
    /// 整数。
    Int(i64),
    /// 布尔。
    Bool(bool),
    /// 空（"不知道"，不等于"没有"）。
    Null,
    /// 列表。
    List(Vec<Value>),
    /// 对象（字段顺序稳定：`BTreeMap`）。
    Map(BTreeMap<String, Value>),
}

impl Value {
    /// 字符串取值。
    pub fn str(s: impl Into<String>) -> Value {
        Value::Str(s.into())
    }

    /// 整数值。
    pub fn int(n: impl Into<i64>) -> Value {
        Value::Int(n.into())
    }

    /// 布尔值。
    pub fn bool(b: bool) -> Value {
        Value::Bool(b)
    }

    /// 转成 JSON。
    pub fn to_json(&self) -> Json {
        match self {
            Value::Str(s) => Json::Str(s.clone()),
            Value::Int(n) => Json::Num(*n as f64),
            Value::Bool(b) => Json::Bool(*b),
            Value::Null => Json::Null,
            Value::List(items) => Json::Arr(items.iter().map(Value::to_json).collect()),
            Value::Map(map) => {
                Json::Obj(map.iter().map(|(k, v)| (k.clone(), v.to_json())).collect())
            }
        }
    }

    /// text 里的写法（含空白或为空时加引号，这样 `key=value` 仍然可切分）。
    pub fn to_text(&self) -> String {
        match self {
            Value::Str(s) => {
                if s.is_empty() || s.chars().any(char::is_whitespace) {
                    format!("\"{s}\"")
                } else {
                    s.clone()
                }
            }
            Value::Int(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Null => "-".to_string(),
            Value::List(items) => {
                let inner: Vec<String> = items.iter().map(Value::to_text).collect();
                format!("[{}]", inner.join(","))
            }
            Value::Map(map) => {
                let inner: Vec<String> = map
                    .iter()
                    .map(|(k, v)| format!("{k}={}", v.to_text()))
                    .collect();
                format!("{{{}}}", inner.join(","))
            }
        }
    }
}

/// 错误种类：**稳定的机器判据**（`error.detail.kind`）。
///
/// 为什么要它：脚本要按错误分支（硬件不在 vs 能力不支持 vs 用法错误），
/// 而中文消息是会改的。退出码也从它推出（[`ErrKind::exit_code`]），于是"同一个错
/// 在 JSON 与退出码里说法一致"只有一处定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrKind {
    /// 选项用法错误（退出码 2）。
    Usage,
    /// 探针没有这个能力（退出码 5）。
    CapabilityNotSupported,
    /// 外部工具不在 `PATH` 或版本不符（退出码 3）。
    ToolMissing,
    /// 探针不在 USB 上 / 打不开（退出码 3）。
    HardwareAbsent,
    /// 该后端不做这个动作（退出码 5）。
    BackendUnsupported,
    /// 探针包字段缺失或非法（退出码 1）。
    ProbePackageInvalid,
    /// 找不到探针包（退出码 1）。
    ProbePackageNotFound,
    /// 命令模板不合法（退出码 1）。
    TemplateInvalid,
    /// 产物不存在或格式不符（退出码 1）。
    ArtifactMissing,
    /// 产物超出芯片 Flash 范围（退出码 1）。
    ArtifactOutsideFlash,
    /// 动手之后失败（退出码 1）。
    OperationFailed,
}

impl ErrKind {
    /// 规范里的写法（`spec/probes.md` §5）。
    pub fn as_str(self) -> &'static str {
        match self {
            ErrKind::Usage => "usage",
            ErrKind::CapabilityNotSupported => "capability-not-supported",
            ErrKind::ToolMissing => "tool-missing",
            ErrKind::HardwareAbsent => "hardware-absent",
            ErrKind::BackendUnsupported => "backend-unsupported",
            ErrKind::ProbePackageInvalid => "probe-package-invalid",
            ErrKind::ProbePackageNotFound => "probe-package-not-found",
            ErrKind::TemplateInvalid => "template-invalid",
            ErrKind::ArtifactMissing => "artifact-missing",
            ErrKind::ArtifactOutsideFlash => "artifact-outside-flash",
            ErrKind::OperationFailed => "operation-failed",
        }
    }

    /// 这个种类对应的退出码（`spec/probes.md` §7）。
    pub fn exit_code(self) -> u8 {
        match self {
            ErrKind::Usage => 2,
            ErrKind::CapabilityNotSupported | ErrKind::BackendUnsupported => 5,
            ErrKind::ToolMissing | ErrKind::HardwareAbsent => 3,
            _ => 1,
        }
    }
}

/// 探针身份（`probe{}`）。
#[derive(Debug, Clone, PartialEq)]
pub struct ProbeRef {
    /// 包名（`命名空间/名字`）；`list` 时为空串。
    pub name: String,
    /// 后端（`probe-rs` / `external-tool` / …）；`list` 时为空串。
    pub backend: String,
    /// 序列号；拿不到就是 `None`（**不表示没有**）。
    pub serial: Option<String>,
    /// 现在能不能用。
    pub present: bool,
}

impl ProbeRef {
    /// 空探针（`zl probe list` 用：本次动作不对某一个探针下手）。
    pub fn none() -> ProbeRef {
        ProbeRef {
            name: String::new(),
            backend: String::new(),
            serial: None,
            present: false,
        }
    }

    /// 给出包名与后端。
    pub fn new(name: impl Into<String>, backend: impl Into<String>) -> ProbeRef {
        ProbeRef {
            name: name.into(),
            backend: backend.into(),
            serial: None,
            present: false,
        }
    }
}

/// 目标（`target{}`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TargetRef {
    /// 芯片型号。
    pub chip: Option<String>,
    /// 内核（如 `cortex-m3`）。
    pub core: Option<String>,
    /// 本次动作的地址。
    pub addr: Option<u32>,
    /// 本次动作的长度。
    pub size: Option<u32>,
}

/// 一步流水（`steps[]`）。
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// 步骤名（稳定标识，如 `check-probe-package`）。
    pub step: String,
    /// 是否成功。
    pub ok: bool,
    /// 耗时（毫秒）。
    pub ms: u64,
}

/// 失败信息（`error{}`）。
#[derive(Debug, Clone, PartialEq)]
pub struct ErrInfo {
    /// 诊断码（`spec/diagnostics.json` 里登记过）。
    pub code: String,
    /// 给人看的一句话（来自码表模板，占位符已替换）。
    pub message: String,
    /// 机器判据。
    pub kind: ErrKind,
    /// 结构化细节（必有 `kind`）。
    pub detail: BTreeMap<String, Value>,
    /// 补给人看的说明（进 `detail.notes`，文本里逐行 `= note:`）。
    pub notes: Vec<String>,
}

impl ErrInfo {
    /// 由诊断构造（消息与码的唯一来源是 `zl_diag` 的码表）。
    pub fn from_diagnostic(kind: ErrKind, d: Diagnostic) -> ErrInfo {
        let mut detail: BTreeMap<String, Value> = BTreeMap::new();
        detail.insert("kind".to_string(), Value::str(kind.as_str()));
        // 模板里没有对应占位符的参数，正是"细节不许丢"要保住的那些
        for (k, v) in d.unused_args() {
            detail.insert(k.clone(), Value::Str(v.clone()));
        }
        let notes: Vec<String> = d.notes().to_vec();
        if !notes.is_empty() {
            detail.insert(
                "notes".to_string(),
                Value::List(notes.iter().cloned().map(Value::Str).collect()),
            );
        }
        ErrInfo {
            code: d.code().to_string(),
            message: d.message().to_string(),
            kind,
            detail,
            notes,
        }
    }

    /// 补一条结构化细节。
    pub fn with_detail(mut self, key: &str, value: Value) -> ErrInfo {
        self.detail.insert(key.to_string(), value);
        self
    }

    /// 转成 JSON。
    pub fn to_json(&self) -> Json {
        Json::obj([
            ("code", Json::Str(self.code.clone())),
            (
                "detail",
                Json::Obj(
                    self.detail
                        .iter()
                        .map(|(k, v)| (k.clone(), v.to_json()))
                        .collect(),
                ),
            ),
            ("message", Json::Str(self.message.clone())),
        ])
    }
}

/// 一次探针动作的完整报告。
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// 能力名（`list` / `flash` / `reset` / …）。
    pub capability: String,
    /// 探针身份。
    pub probe: ProbeRef,
    /// 目标。
    pub target: TargetRef,
    /// 结构化结果。
    pub result: BTreeMap<String, Value>,
    /// 步骤流水。
    pub steps: Vec<Step>,
    /// 失败信息（成功时 `None`）。
    pub error: Option<ErrInfo>,
}

impl Report {
    /// 新建一份成功报告。
    pub fn new(capability: impl Into<String>, probe: ProbeRef) -> Report {
        Report {
            capability: capability.into(),
            probe,
            target: TargetRef::default(),
            result: BTreeMap::new(),
            steps: Vec::new(),
            error: None,
        }
    }

    /// 记一步。
    pub fn step(&mut self, name: impl Into<String>, ok: bool, ms: u64) {
        self.steps.push(Step {
            step: name.into(),
            ok,
            ms,
        });
    }

    /// 写一条结果。
    pub fn set(&mut self, key: &str, value: Value) {
        self.result.insert(key.to_string(), value);
    }

    /// 标成失败（消息与码来自 `zl_diag` 的诊断）。
    pub fn fail_with(&mut self, kind: ErrKind, d: Diagnostic) -> &mut Report {
        self.error = Some(ErrInfo::from_diagnostic(kind, d));
        self
    }

    /// 标成失败（直接用现成的 [`ErrInfo`]）。
    pub fn fail(&mut self, e: ErrInfo) -> &mut Report {
        self.error = Some(e);
        self
    }

    /// 是否成功（**唯一**判据）。
    pub fn ok(&self) -> bool {
        self.error.is_none()
    }

    /// 进程退出码（`spec/probes.md` §7）。
    pub fn exit_code(&self) -> u8 {
        match &self.error {
            None => 0,
            Some(e) => e.kind.exit_code(),
        }
    }

    /// 转成 JSON（权威形式）。
    pub fn to_json(&self) -> Json {
        let mut result = BTreeMap::new();
        for (k, v) in &self.result {
            result.insert(k.clone(), v.to_json());
        }
        Json::obj([
            ("schemaVersion", Json::Str(SCHEMA_VERSION.to_string())),
            ("ok", Json::Bool(self.ok())),
            ("capability", Json::Str(self.capability.clone())),
            (
                "probe",
                Json::obj([
                    ("name", Json::Str(self.probe.name.clone())),
                    ("backend", Json::Str(self.probe.backend.clone())),
                    (
                        "serial",
                        match &self.probe.serial {
                            Some(s) => Json::Str(s.clone()),
                            None => Json::Null,
                        },
                    ),
                    ("present", Json::Bool(self.probe.present)),
                ]),
            ),
            (
                "target",
                Json::obj([
                    (
                        "chip",
                        match &self.target.chip {
                            Some(s) => Json::Str(s.clone()),
                            None => Json::Null,
                        },
                    ),
                    (
                        "core",
                        match &self.target.core {
                            Some(s) => Json::Str(s.clone()),
                            None => Json::Null,
                        },
                    ),
                    (
                        "addr",
                        match self.target.addr {
                            Some(n) => Json::Num(n as f64),
                            None => Json::Null,
                        },
                    ),
                    (
                        "size",
                        match self.target.size {
                            Some(n) => Json::Num(n as f64),
                            None => Json::Null,
                        },
                    ),
                ]),
            ),
            ("result", Json::Obj(result)),
            (
                "steps",
                Json::Arr(
                    self.steps
                        .iter()
                        .map(|s| {
                            Json::obj([
                                ("step", Json::Str(s.step.clone())),
                                ("ok", Json::Bool(s.ok)),
                                ("ms", Json::Num(s.ms as f64)),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "error",
                match &self.error {
                    Some(e) => e.to_json(),
                    None => Json::Null,
                },
            ),
        ])
    }

    /// JSON 文本（一行，便于脚本与 agent 直接吃）。
    pub fn to_json_text(&self) -> String {
        let mut out = self.to_json().to_text();
        out.push('\n');
        out
    }

    /// text 文本。**与 [`Report::to_json`] 同源**：每个机器可读字段都带 `key=value`。
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        let serial = match &self.probe.serial {
            Some(s) => s.clone(),
            None => "-".to_string(),
        };
        let _ = writeln!(
            out,
            "探针 probe={} backend={} present={} serial={}",
            dash(&self.probe.name),
            dash(&self.probe.backend),
            self.probe.present,
            serial
        );
        let _ = writeln!(out, "能力 capability={} ok={}", self.capability, self.ok());
        let _ = writeln!(
            out,
            "目标 target chip={} core={} addr={} size={}",
            opt(&self.target.chip),
            opt(&self.target.core),
            match self.target.addr {
                Some(n) => format!("0x{n:08X}"),
                None => "-".to_string(),
            },
            match self.target.size {
                Some(n) => n.to_string(),
                None => "-".to_string(),
            }
        );
        if !self.result.is_empty() {
            let kv: Vec<String> = self
                .result
                .iter()
                .map(|(k, v)| format!("{k}={}", v.to_text()))
                .collect();
            let _ = writeln!(out, "结果 result {}", kv.join(" "));
        }
        if !self.steps.is_empty() {
            let total = self.steps.len();
            let _ = writeln!(out, "步骤：");
            for (i, s) in self.steps.iter().enumerate() {
                let _ = writeln!(
                    out,
                    "  step {}/{} {} ok={} ms={}",
                    i + 1,
                    total,
                    s.step,
                    s.ok,
                    s.ms
                );
            }
        }
        if let Some(e) = &self.error {
            let _ = writeln!(out, "错误：error[{}] {}", e.code, e.message);
            let kv: Vec<String> = e
                .detail
                .iter()
                .filter(|(k, _)| k.as_str() != "notes")
                .map(|(k, v)| format!("{k}={}", v.to_text()))
                .collect();
            let _ = writeln!(out, "  detail {}", kv.join(" "));
            for n in &e.notes {
                let _ = writeln!(out, "  = note: {n}");
            }
        }
        out
    }
}

/// 空串在 text 里写成 `-`（与 `null` 的写法一致，便于对账）。
fn dash(s: &str) -> String {
    if s.is_empty() {
        "-".to_string()
    } else {
        s.to_string()
    }
}

/// `Option<String>` 在 text 里写成 `-` 或原值。
fn opt(s: &Option<String>) -> String {
    match s {
        Some(v) => dash(v),
        None => "-".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **同源**：JSON 里的每个机器可读字段，text 里都能按 `key=value` 找到。
    ///
    /// 这条测的就是"不许各写一套"：谁把 text 渲染改成另一份数据，这里立刻红。
    #[test]
    fn text_and_json_render_the_same_fields() {
        let mut r = Report::new("reset", ProbeRef::new("zhul/probe-rs", "probe-rs"));
        r.probe.serial = Some("ABC123".to_string());
        r.probe.present = true;
        r.target.chip = Some("st/stm32f103c8t6".to_string());
        r.target.core = Some("cortex-m3".to_string());
        r.target.addr = Some(0x0800_0000);
        r.target.size = Some(65536);
        r.set("bytes", Value::int(1024));
        r.step("select-probe", true, 3);

        let text = r.to_text();
        let json = r.to_json();
        for want in [
            format!(
                "probe={}",
                json.get("probe").unwrap().str_at("name").unwrap()
            ),
            format!(
                "backend={}",
                json.get("probe").unwrap().str_at("backend").unwrap()
            ),
            format!(
                "present={}",
                json.get("probe").unwrap().bool_at("present").unwrap()
            ),
            format!(
                "serial={}",
                json.get("probe").unwrap().str_at("serial").unwrap()
            ),
            format!(
                "capability={}",
                json.get("capability").unwrap().as_str().unwrap()
            ),
            format!(
                "ok={}",
                match json.get("ok").unwrap() {
                    Json::Bool(b) => *b,
                    other => panic!("ok 应是布尔：{other:?}"),
                }
            ),
            format!(
                "chip={}",
                json.get("target").unwrap().str_at("chip").unwrap()
            ),
            "addr=0x08000000".to_string(),
            "size=65536".to_string(),
            "bytes=1024".to_string(),
            "step 1/1 select-probe ok=true ms=3".to_string(),
        ] {
            assert!(text.contains(&want), "text 里应有 `{want}`：\n{text}");
        }
    }

    /// 失败的 text 里要能看到码、种类与提示（`error[...]` 是既有测试也在找的形状）。
    #[test]
    fn failure_text_carries_code_kind_and_notes() {
        let mut r = Report::new("flash", ProbeRef::new("zhul/stlink", "external-tool"));
        let d = Diagnostic::new("E9301")
            .arg("tool", "st-flash")
            .arg("probe", "zhul/stlink")
            .note("装好它再试");
        r.fail_with(ErrKind::ToolMissing, d);
        let text = r.to_text();
        assert!(text.contains("error[E9301]"), "{text}");
        assert!(text.contains("detail kind=tool-missing"), "{text}");
        assert!(text.contains("= note: 装好它再试"), "{text}");
        assert_eq!(r.exit_code(), 3, "工具缺失是退出码 3");
        assert!(!r.ok());
    }

    /// 没被模板用掉的参数不许消失（S11 的教训）：它们进 `detail`。
    #[test]
    fn unused_diagnostic_args_become_error_detail() {
        let d = Diagnostic::new("E9304")
            .arg("addr", "0x08010000")
            .arg("len", "71680 B");
        let e = ErrInfo::from_diagnostic(ErrKind::ArtifactOutsideFlash, d);
        assert_eq!(
            e.detail.get("kind").unwrap(),
            &Value::str("artifact-outside-flash")
        );
        assert_eq!(e.detail.get("addr").unwrap(), &Value::str("0x08010000"));
        assert_eq!(e.detail.get("len").unwrap(), &Value::str("71680 B"));
        assert_eq!(ErrKind::ArtifactOutsideFlash.exit_code(), 1);
    }

    /// 退出码表（`spec/probes.md` §7）：种类 → 码，一处定义。
    #[test]
    fn exit_codes_follow_the_spec() {
        for (k, want) in [
            (ErrKind::Usage, 2),
            (ErrKind::CapabilityNotSupported, 5),
            (ErrKind::BackendUnsupported, 5),
            (ErrKind::ToolMissing, 3),
            (ErrKind::HardwareAbsent, 3),
            (ErrKind::ProbePackageInvalid, 1),
            (ErrKind::OperationFailed, 1),
        ] {
            assert_eq!(k.exit_code(), want, "{} 的退出码", k.as_str());
        }
        assert_eq!(kinds().len(), 11, "种类的数量（新增时要一并想退出码）");
    }

    fn kinds() -> Vec<ErrKind> {
        vec![
            ErrKind::Usage,
            ErrKind::CapabilityNotSupported,
            ErrKind::ToolMissing,
            ErrKind::HardwareAbsent,
            ErrKind::BackendUnsupported,
            ErrKind::ProbePackageInvalid,
            ErrKind::ProbePackageNotFound,
            ErrKind::TemplateInvalid,
            ErrKind::ArtifactMissing,
            ErrKind::ArtifactOutsideFlash,
            ErrKind::OperationFailed,
        ]
    }

    /// JSON 是**一行**、可解析、字段齐（agent 直接吃）。
    #[test]
    fn json_output_is_one_parseable_object() {
        let mut r = Report::new("list", ProbeRef::none());
        r.set("probes", Value::List(vec![Value::str("zhul/probe-rs")]));
        let text = r.to_json_text();
        assert_eq!(text.trim_end().lines().count(), 1, "一行：{text}");
        let v = zl_json::parse(&text).expect("可解析");
        assert_eq!(v.str_at("schemaVersion"), Some(SCHEMA_VERSION));
        assert_eq!(v.bool_at("ok"), Some(true));
        assert_eq!(v.get("error"), Some(&Json::Null), "成功时 error = null");
        assert_eq!(v.get("probe").unwrap().str_at("name"), Some(""));
        assert_eq!(
            v.get("result").unwrap().get("probes").unwrap(),
            &Json::Arr(vec![Json::Str("zhul/probe-rs".to_string())]),
            "列表结果不许丢"
        );
    }
}
