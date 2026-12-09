//! zl-spec —— **由 `spec/` 生成**的规范数据表。
//!
//! 现状：标准库外设种类与内建函数签名（`spec/stdlib.json` → [`stdlib`]）。
//! 错误码表（`spec/diagnostics.json` → `zl-diag`）同为生成物，P2 一并迁入本 crate，
//! 让"规范 → 数据表"只有一处落点。
//!
//! 依赖：**无**（纯数据 + 查表），因此任何层都能安全依赖它。

pub mod stdlib;

pub use stdlib::{
    BUILTIN_RECORDS, BUILTINS, KINDS, PIN_ROLES, StdConfig, StdEvent, StdFn, StdKind, StdMethod,
    StdMode, StdParam, StdPinRole, StdRecord, StdRet, StdRetPart,
};

/// 规范里的类型名（中性表示，各层自行映射到自己的类型）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StdTy {
    /// 无返回值 `()`
    Void,
    /// `bool`
    Bool,
    /// `u8`
    U8,
    /// `u16`
    U16,
    /// `u32`
    U32,
    /// `u64`
    U64,
    /// `i8`
    I8,
    /// `i16`
    I16,
    /// `i32`
    I32,
    /// `i64`
    I64,
    /// `f32`
    F32,
    /// 时间量
    Duration,
    /// 字符串（不可变 UTF-8 字节序列 + 显式长度；见 `spec/stdlib.md`）
    Str,
    /// 只读字节切片 `u8[]`（C 侧是「指针 + 长度」两个实参）
    U8Slice,
    /// 定长数组（记录字段用）：元素类型 + 长度（如 `u8[8]`）。
    Array(&'static StdTy, usize),
    /// **内建记录**（`spec/stdlib.json` 的 `records` 段，如 CAN 的 `CanFrame`）。
    /// 字段表在 [`StdRecord`]；应用侧只读（由运行时构造）。
    Record(&'static str),
    /// 由上下文决定（见 [`spec/type-system.md`](../../spec/type-system.md)§4.1）
    Ctx,
}

impl StdTy {
    /// 规范里的名字。
    pub fn name(self) -> &'static str {
        match self {
            StdTy::Void => "()",
            StdTy::Bool => "bool",
            StdTy::U8 => "u8",
            StdTy::U16 => "u16",
            StdTy::U32 => "u32",
            StdTy::U64 => "u64",
            StdTy::I8 => "i8",
            StdTy::I16 => "i16",
            StdTy::I32 => "i32",
            StdTy::I64 => "i64",
            StdTy::F32 => "f32",
            StdTy::Duration => "Duration",
            StdTy::Str => "str",
            StdTy::U8Slice => "u8[]",
            // 数组只出现在记录字段里，不参与联合命名；给个可读名字即可
            StdTy::Array(_, _) => "数组",
            StdTy::Record(n) => n,
            StdTy::Ctx => "ctx",
        }
    }

    /// 从规范名解析。
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "()" => StdTy::Void,
            "bool" => StdTy::Bool,
            "u8" => StdTy::U8,
            "u16" => StdTy::U16,
            "u32" => StdTy::U32,
            "u64" => StdTy::U64,
            "i8" => StdTy::I8,
            "i16" => StdTy::I16,
            "i32" => StdTy::I32,
            "i64" => StdTy::I64,
            "f32" => StdTy::F32,
            "Duration" => StdTy::Duration,
            "str" => StdTy::Str,
            "u8[]" => StdTy::U8Slice,
            "ctx" => StdTy::Ctx,
            _ => return None,
        })
    }

    /// 是否是「由上下文决定」。
    pub fn is_ctx(self) -> bool {
        self == StdTy::Ctx
    }

    /// 是否是无符号整数类型（`u8`/`u16`/`u32`/`u64`）。
    ///
    /// 用途：`Uart.write` 的 `accepts` 集合里既有切片又有标量整数；HIR 需要知道
    /// "第一个整数候选"是哪个（给无后缀整数字面量一个确定的期望类型）。
    pub fn is_int(self) -> bool {
        matches!(self, StdTy::U8 | StdTy::U16 | StdTy::U32 | StdTy::U64)
    }
}

/// 按种类路径找族：先精确匹配路径，再按首段匹配（`Gpio.Output` → `Gpio` 族）。
pub fn kind_of_path(path: &str) -> Option<&'static StdKind> {
    if let Some(k) = KINDS.iter().find(|k| k.paths.contains(&path)) {
        return Some(k);
    }
    let head = path.split('.').next().unwrap_or(path);
    KINDS.iter().find(|k| k.paths.contains(&head))
}

/// 族名 → 种类。
pub fn kind(family: &str) -> Option<&'static StdKind> {
    KINDS.iter().find(|k| k.family == family)
}

/// （族名, 方法名）→ 该 pending 方法的**具名原因**（`spec/stdlib.json` 的 `pendingNotes`）。
///
/// 用例：HIR 把「已声明但尚未实现」报成 `E2001` 时，note 里要说明**缺什么**（例如
/// `Net.ping` 缺的是 lwIP 的 ICMP 接线）—— 只写「尚未实现」读者不知道该去哪补。
/// 没写原因的方法返回 `None`，调用方退回一句通用说明（**不编造原因**）。
pub fn pending_note(family: &str, name: &str) -> Option<&'static str> {
    kind(family)?
        .pending_notes
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, note)| *note)
}

/// 种类路径 → 引脚下层动作（是不是输入、要不要上下拉）。
///
/// **唯一来源是 `spec/stdlib.json` 的 `pinRoles`**（不是这里写死的名字表）：cgen 按它决定
/// `zl_gpio_init_input_pin(port, bit, pull)` 的参数。说不清的角色返回 `None` ——
/// 调用方必须点名报错，不许默默按"输出"配置（那样输入脚会停在复位态）。
pub fn pin_role(path: &str) -> Option<&'static StdPinRole> {
    PIN_ROLES.iter().find(|r| r.path == path)
}

/// `ZL_PULL_*` 的数值（与 `zl_rt.h` 里那三个宏一一对应）。
///
/// 字符串名来自 `spec/stdlib.json` 的 `pinRoles[].pull`；**数值是与 C 运行时的约定**
/// （`zl_rt.h` 的 `ZL_PULL_NONE/UP/DOWN`），所以这里是 Rust 与 C 的交界 ——
/// 由 `pull_codes_match_the_runtime_header` 这条测试读 C 头文件钉住两边一致。
pub fn pull_code(pull: &str) -> u8 {
    match pull {
        "up" => 1,
        "down" => 2,
        _ => 0,
    }
}

/// （族名, 方法名）→ 方法签名。
///
/// 先查本族，再按 `also()` 链查（测试替身就是这样**复用**被替换能力的方法：
/// `FakeGpio` 直接拥有 `set`/`high`/`low`/`toggle`，不必再抄一遍）。
pub fn method(family: &str, name: &str) -> Option<&'static StdMethod> {
    if let Some(m) = kind(family)?.methods.iter().find(|m| m.name == name) {
        return Some(m);
    }
    for base in also(family) {
        if let Some(m) = kind(base).and_then(|k| k.methods.iter().find(|m| m.name == name)) {
            return Some(m);
        }
    }
    None
}

/// 测试替身清单（`bind` 能用哪些名字）。
///
/// **从生成的 `TEST_DOUBLES` 派生**（唯一来源是 `spec/stdlib.json`）——
/// 以前这里手抄了一份名单，加上生成的 kind 表、`zl-mir` 的枚举、工具脚本里的集合，
/// 同一个事实有四处，改一处漏三处只是时间问题。
pub fn fakes() -> Vec<&'static str> {
    stdlib::TEST_DOUBLES.iter().map(|d| d.name).collect()
}

/// 已经**实现**的替身；其余的在降级时点名报 `E8002`。
pub fn fakes_implemented() -> Vec<&'static str> {
    stdlib::TEST_DOUBLES
        .iter()
        .filter(|d| d.implemented)
        .map(|d| d.name)
        .collect()
}

/// 族 → 它**借来方法**（`also` 链）的族：**仅测试替身**的归属，不是"类型相容"的声明。
///
/// **只有测试替身**（`FakeGpio` / `FakeUart` …）走这条链：它们**复用**被替换能力的方法，
/// `FakeGpio` 直接拥有 `set`/`high`/`low`/`toggle`，不必再抄一遍。新增一个**已实现**的
/// 替身时必须在这里补一条：`implemented_fakes_declare_what_they_replace` 会拦住漏写
/// （否则 `bind bus = FakeI2c()` 之后 `bus.write(...)` 报"方法不存在"——错的是归属声明，
/// 报的却是方法名，离真因很远）。
///
/// **不再有跨族借用**（2026-10-18 撤）：以前 `Gpio` 借 `Timer` 的 `capture_edge`，
/// 理由是"等一个边沿本来就是引脚能力"。那让 `Gpio.Output.capture_edge()` 也能解析 ——
/// 可 `Gpio.Output` 在生成物里是**只写**的推挽脚，捕获根本不会按输入脚初始化，
/// 而且门禁 `check-stdlib-methods.py` 给 `Timer` 合成的句柄正好回退到 `Gpio.Output`，
/// 于是那条断言测的是**借来的 Gpio 方法**（跑得过但测错东西）。现在方法只归 `Timer`
/// 族：`Timer.Capture` 要有 `capture_edge`，`Gpio` 没有 —— 写错就点名报方法不存在。
///
/// 保留的一句是 **test-only**：`FakeGpio` 仍声明替换 `Timer` 族，只为让
/// `bind cap = FakeGpio()` 在宿主档能测 `Timer.Capture`（`onewire_presence` 是本仓库
/// 唯一的**时间驱动**假从机）。它是**测试替身**，不是"Gpio 值可以当 Timer 用"。
///
/// **借用只影响方法解析**，而且只为替身开：HIR 的 `expect_type` 判据是 `is_fake`，
/// 真外设值跨族传参仍报 `E3001`。
/// **内建记录表**（`spec/stdlib.json` 的 `records` 段，如 `CanFrame`）。
pub fn records() -> &'static [StdRecord] {
    BUILTIN_RECORDS
}

/// 按名字查内建记录（运行时构造、应用只读；`Can.recv() -> CanFrame | Empty`）。
pub fn record(name: &str) -> Option<&'static StdRecord> {
    BUILTIN_RECORDS.iter().find(|r| r.name == name)
}

/// 替身 `also` 链：这个替身同时拥有哪些被替换能力的族（见 `spec/stdlib.md` §1.1）。
pub fn also(family: &str) -> &'static [&'static str] {
    match family {
        // **仅为测试替身**：`FakeGpio` 同时替换 `Timer` 族 —— 捕获脚就是一根输入脚，
        // 宿主档要让 `capture_edge` 有确定语义，唯一能用的替身就是它。
        // 不给这一条，`bind cap = FakeGpio()` 会被 HIR 的族校验判成"替换错族"，
        // 于是 `Timer.Capture` 在宿主档**根本没法测**（读引脚会点名停机）。
        // 这不是 `Gpio` 族的能力：真 `Gpio` 值仍然没有 `capture_edge`。
        "FakeGpio" => &["Gpio", "Timer"],
        "FakeAnalog" => &["AnalogIn"],
        "FakeUart" => &["Uart"],
        "FakeI2c" => &["I2c"],
        "FakeSpi" => &["Spi"],
        "FakeCan" => &["Can"],
        _ => &[],
    }
}

/// 名字是不是测试替身。
pub fn is_fake(name: &str) -> bool {
    stdlib::TEST_DOUBLES.iter().any(|d| d.name == name)
}

/// 这个替身实现了没有。
pub fn fake_implemented(name: &str) -> bool {
    stdlib::TEST_DOUBLES
        .iter()
        .any(|d| d.name == name && d.implemented)
}

/// 这个种类路径是不是**测试替身**。
///
/// 替身是**表达式层**的类型（只在 `bind` 里当右值、只在 test 块里），
/// **不是外设能力** —— 所以 `periph dev: FakeGpio` 必须被拒（E9208），
/// 这条不变量由 `tools/check-stdlib-methods.py` 守着。
pub fn is_test_double_path(path: &str) -> bool {
    let head = path.split('.').next().unwrap_or(path);
    is_fake(head)
}

/// 内建联合的规范形状：变体列表 `(变体名, 载荷类型)`。
///
/// `T | Empty` → `[("Ok", Some(T)), ("Empty", None)]`；
/// `Ok | Timeout` → `[("Ok", None), ("Timeout", None)]`。
pub fn union_variants(ret: &StdRet) -> Vec<(String, Option<StdTy>)> {
    let StdRet::Union(parts) = ret else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for p in parts.iter() {
        match p {
            // 类型部分成为 `Ok(T)`（规范只允许一个载荷部分）
            StdRetPart::Ty(t) => out.push(("Ok".to_string(), Some(*t))),
            StdRetPart::Variant(v) => out.push(((*v).to_string(), None)),
        }
    }
    // `Ok | Timeout`：第一个部分已经叫 Ok，无需调整
    out
}

/// 内建联合的规范名字（生成 C 类型用，确定性）。
pub fn union_name(variants: &[(String, Option<StdTy>)]) -> String {
    let mut n = String::from("ZlRet");
    for (name, ty) in variants {
        n.push('_');
        n.push_str(name);
        if let Some(t) = ty {
            n.push('_');
            n.push_str(t.name().trim_matches(|c: char| !c.is_ascii_alphanumeric()));
        }
    }
    n
}

/// （族名, 事件名）→ 事件。
/// 取某个种类族的配置参数声明（`Gpio` 的 `active_low` 等）。
pub fn config_of(family: &str, name: &str) -> Option<&'static StdConfig> {
    kind(family)?.config.iter().find(|c| c.name == name)
}

/// 某个种类族的全部配置参数名（诊断里列"可用参数"用）。
pub fn config_names(family: &str) -> Vec<&'static str> {
    kind(family)
        .map(|k| k.config.iter().map(|c| c.name).collect())
        .unwrap_or_default()
}

/// 布尔配置参数的值（未声明则取默认值）。
pub fn config_bool(family: &str, name: &str) -> Option<bool> {
    config_of(family, name).and_then(|c| c.default_bool)
}

/// （族名, 事件名）→ 事件定义。
pub fn event(family: &str, name: &str) -> Option<&'static StdEvent> {
    kind(family)?.events.iter().find(|e| e.name == name)
}

/// 某个族声明的事件名（诊断里列出可用事件）。
pub fn event_names(family: &str) -> Vec<&'static str> {
    kind(family)
        .map(|k| k.events.iter().map(|e| e.name).collect())
        .unwrap_or_default()
}

/// 内建函数签名。
pub fn builtin(name: &str) -> Option<&'static StdFn> {
    BUILTINS.iter().find(|f| f.name == name)
}

/// 一个实参的展开：指针/值 + 可选的切片长度。
#[derive(Debug, Clone, Default)]
pub struct ArgSlot {
    /// 传值表达式，或切片的指针部分。
    pub value: String,
    /// 切片的长度表达式（`{i:len}` 占位符）。
    pub len: Option<String>,
}

/// 把 C 模板实例化：`{handle}`、`{0}`/`{1}`…、`{0:len}`/`{1:len}`… 为占位符。
///
/// 未提供的实参保留占位符，让生成物在 C 编译期直接暴露问题（不静默补 0）。
pub fn instantiate(method: &StdMethod, handle: &str, args: &[ArgSlot]) -> String {
    let mut s = method.c.replace("{handle}", handle);
    for (i, arg) in args.iter().enumerate() {
        s = s.replace(&format!("{{{i}:len}}"), arg.len.as_deref().unwrap_or("0"));
        s = s.replace(&format!("{{{i}}}"), &arg.value);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_resolve_from_kind_paths() {
        assert_eq!(kind_of_path("Gpio.Output").map(|k| k.family), Some("Gpio"));
        assert_eq!(kind_of_path("Gpio").map(|k| k.family), Some("Gpio"));
        assert_eq!(kind_of_path("Adc").map(|k| k.family), Some("AnalogIn"));
        assert!(kind_of_path("Nope").is_none());
    }

    #[test]
    fn method_signatures_are_complete() {
        let set = method("Gpio", "set").expect("Gpio.set");
        assert_eq!(set.params.len(), 1);
        assert_eq!(set.params[0].ty, StdTy::Bool);
        assert_eq!(set.params[0].mode, StdMode::Value);
        assert!(!set.params[0].slice);
        assert!(matches!(set.ret, StdRet::Ty(StdTy::Void)));
        assert!(!set.returns_any);
        let read = method("AnalogIn", "read").expect("AnalogIn.read");
        assert!(matches!(read.ret, StdRet::Ctx));
        assert!(read.returns_any);
        // 内建联合：`u16 | Empty` → Ok(u16) + Empty；`Ok | Timeout` → 两个无载荷变体
        let take = method("Uart", "take_line").expect("Uart.take_line");
        let v = union_variants(&take.ret);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], ("Ok".to_string(), Some(StdTy::U16)));
        assert_eq!(v[1], ("Empty".to_string(), None));
        let flush = method("Uart", "flush").expect("Uart.flush");
        let fv = union_variants(&flush.ret);
        assert_eq!(fv.len(), 2);
        assert_eq!(fv[0], ("Ok".to_string(), None));
        assert_eq!(fv[1], ("Timeout".to_string(), None));
        assert_eq!(union_name(&v), "ZlRet_Ok_u16_Empty");
        assert!(method("Gpio", "read").is_none(), "Gpio 没有 read");
        assert!(builtin("step").is_some());
        // 事件闭集（spec/stdlib.md §4）
        assert!(event("Uart", "rx_line").is_some());
        assert!(event("Uart", "nope").is_none());
        assert_eq!(event_names("Uart").len(), 5);
        assert!(event("Gpio", "edge").is_some());
        assert!(builtin("nope").is_none());
    }

    #[test]
    fn instantiate_fills_placeholders() {
        let set = method("Gpio", "set").expect("Gpio.set");
        assert_eq!(
            instantiate(
                set,
                "ZL_PERIPH_led",
                &[ArgSlot {
                    value: "v".to_string(),
                    len: None
                }]
            ),
            "zl_gpio_set(ZL_PERIPH_led, v)"
        );
        let toggle = method("Gpio", "toggle").expect("Gpio.toggle");
        assert_eq!(
            instantiate(toggle, "H", &[]),
            "zl_gpio_set(H, !zl_gpio_last_write(H))"
        );
        // 切片形参：`{0}` 是指针，`{0:len}` 是长度
        let write = method("Uart", "write").expect("Uart.write");
        assert_eq!(write.params[0].mode, StdMode::In);
        assert!(write.params[0].slice);
        assert_eq!(
            instantiate(
                write,
                "H",
                &[ArgSlot {
                    value: "buf".to_string(),
                    len: Some("3u".to_string())
                }]
            ),
            "zl_uart_write(H, buf, 3u)"
        );
    }

    /// **同一事实的护栏**（S1）：已实现的替身必须声明它替换哪个能力族（`also`）。
    ///
    /// 少了归属，`bind led = FakeGpio()` 之后 `led.set(...)` 就解析不到 ——
    /// 而且失败信息会指向"方法不存在"，离真因很远。这条把"忘了写归属"变成启动即知。
    #[test]
    fn implemented_fakes_declare_what_they_replace() {
        for name in fakes_implemented() {
            assert!(
                !also(name).is_empty(),
                "已实现的替身 `{name}` 没有声明它替换哪个能力族（见 zl-spec::also）"
            );
            assert!(
                also(name).iter().all(|f| kind(f).is_some()),
                "替身 `{name}` 的归属里有不存在的族：{:?}",
                also(name)
            );
        }
    }
}
