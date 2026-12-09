//! 标准库签名表 —— **由 `spec/stdlib.json` 生成，请勿手工编辑**。
//!
//! 重新生成：`python3 tools/gen-stdlib.py`
//!
//! 本文件整体跳过 rustfmt（`cargo fmt` 不得改动生成物，否则新鲜度检查会失败）。

use crate::StdTy;

/// 外设种类（含方法签名与 C 调用模板）。
#[derive(Debug)]
#[rustfmt::skip]
pub struct StdKind {
    /// 种类族名（如 `Gpio`）。
    pub family: &'static str,
    /// 可接受的种类路径（如 `Gpio.Output`）。
    pub paths: &'static [&'static str],
    /// 这个种类绑**几根引脚**：1（绝大多数）或 2（互补对 `PwmPair`）。
    ///
    /// 2 根时语法是 `on <主脚>` ＋ periph 体内 `pin_b = <从脚>`（解析器已支持，
    /// 见 HIR 的 `check_periph`）；HIR 会查两脚的可用能力与重复绑定。
    pub pins: u8,
    /// 能力标签（见 spec/stdlib.md）。
    pub capabilities: &'static [&'static str],
    /// 已实现的方法。
    pub methods: &'static [StdMethod],
    /// 规范已声明、尚未实现的方法（HIR 报 E2001 时附说明）。
    pub pending: &'static [&'static str],
    /// 每个 `pending` 方法的**具名原因**（方法名, 原因）。用时报错里点名缺什么。
    pub pending_notes: &'static [(&'static str, &'static str)],
    /// 事件（`on <外设>.<事件>`）：名字 + 宿主轮询模板。
    pub events: &'static [StdEvent],
    /// 声明时的配置参数（`Gpio.Output(active_low = true)`）。
    pub config: &'static [StdConfig],
}

/// 外设声明时的配置参数（docs/05 §2 的「配置参数」列）。
#[derive(Debug)]
#[rustfmt::skip]
pub struct StdConfig {
    /// 参数名。
    pub name: &'static str,
    /// 类型（`bool` / `u32`）；符号值参数为空串。
    pub ty: &'static str,
    /// 符号值集合（`parity` 的 `None`/`Even`/`Odd`）；值参数为空。
    pub values: &'static [&'static str],
    /// 布尔默认值（`None` 表示必须显式给出）。
    pub default_bool: Option<bool>,
}

/// 方法形参：类型 + 传递方式（值 / 只读切片 / 可写切片）。
#[derive(Debug)]
#[rustfmt::skip]
pub struct StdParam {
    /// 元素类型。
    pub ty: StdTy,
    /// 传递方式。
    pub mode: StdMode,
    /// 是否是切片（`u8[]`）：C 侧是「指针 + 长度」两个实参。
    pub slice: bool,
}

/// 返回类型：具体类型 / 由上下文决定 / 内建联合。
#[derive(Debug)]
#[rustfmt::skip]
pub enum StdRet {
    /// 具体类型。
    Ty(StdTy),
    /// 由上下文决定（`ctx`）。
    Ctx,
    /// 内建联合：`T | 变体`。
    Union(&'static [StdRetPart]),
}

/// 内建联合的一个组成部分。
#[derive(Debug)]
#[rustfmt::skip]
pub enum StdRetPart {
    /// 载荷类型（成为 `Ok(T)`）。
    Ty(StdTy),
    /// 无载荷的内建变体名（如 `Empty`）。
    Variant(&'static str),
}

/// 形参传递方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
pub enum StdMode {
    /// 传值。
    Value,
    /// `in`：只读切片。
    In,
    /// `inout`：可写切片。
    InOut,
}

/// 外设方法签名。
#[derive(Debug)]
#[rustfmt::skip]
pub struct StdMethod {
    /// 方法名。
    pub name: &'static str,
    /// 形参类型。
    pub params: &'static [StdParam],
    /// 形参的**类型集合**（可选；非空时实参只需匹配其中任一项）。
    ///
    /// 用途：`Uart.write` 既要收 `str`/`u8[]`（原始字节），也要收 u8/u16/u32
    /// （十进制 ASCII 文本）。`params` 仍是「主签名」（切片 = 指针+长度，C 模板按它展开），
    /// `accepts` 只放宽**实参类型检查**；整数实参的发射由各后端按自身能力处理。
    pub accepts: &'static [StdParam],
    /// 返回类型。
    pub ret: StdRet,
    /// 运行时是否以 `zl_any` 传值（生成代码按上下文适配）。
    pub returns_any: bool,
    /// 变参形态：空 = 定参；`any` / `hex` = 任意个实参（调试打印，见 spec/stdlib.md §2.5）。
    pub variadic: &'static str,
    /// C 调用模板：`{handle}` 与 `{0}`/`{1}` 为占位符。
    pub c: &'static str,
}

/// 外设事件（闭集，见 spec/stdlib.md §4）。
#[derive(Debug)]
#[rustfmt::skip]
pub struct StdEvent {
    /// 事件名。
    pub name: &'static str,
    /// 宿主轮询模板（`{handle}` 为占位符）：返回真表示事件到达。
    pub poll: &'static str,
}

/// 种类路径 → 引脚动作（要不要读？上下拉？）。
///
/// 唯一来源是 `spec/stdlib.json` 的 `pinRoles`：cgen 按 `input` 决定**装不装 GPIO 读钩子**，
/// 并对真正的输入种类决定 `zl_gpio_init_input_pin(port, bit, pull)` 的参数。
/// `Gpio.OpenDrain` 是唯一的例外：它 `input = true`（开漏输出脚要能读 IDR，1-Wire 必需），
/// 但启动仍按 `zl_pin_od[]` 配成开漏输出 —— 见 cgen 的 `zl_pin_is_open_drain`。
/// 以前只按「输出」一种档配置引脚，于是输入脚停在复位态（真机档 `is_low()` 恒真 —— docs/15 S28）。
#[derive(Debug)]
#[rustfmt::skip]
pub struct StdPinRole {
    /// 种类路径（如 `Gpio.InputPullUp`）。
    pub path: &'static str,
    /// 这个脚**可读吗**（要读 IDR 就得装读钩子）；真正的输入种类也用它来配输入脚。
    pub input: bool,
    /// 上下拉：`none` / `up` / `down`（对应运行时的 `ZL_PULL_*`）。
    pub pull: &'static str,
}

/// 全部引脚角色（覆盖 `KINDS` 里出现的每一条种类路径）。
#[rustfmt::skip]
pub static PIN_ROLES: &[StdPinRole] = &[
    StdPinRole {
        path: "Gpio",
        input: false,
        pull: "none",
    },
    StdPinRole {
        path: "Gpio.Output",
        input: false,
        pull: "none",
    },
    StdPinRole {
        path: "Gpio.Input",
        input: true,
        pull: "none",
    },
    StdPinRole {
        path: "Gpio.InputPullUp",
        input: true,
        pull: "up",
    },
    StdPinRole {
        path: "Gpio.InputPullDown",
        input: true,
        pull: "down",
    },
    StdPinRole {
        path: "Gpio.OpenDrain",
        input: true,
        pull: "none",
    },
    StdPinRole {
        path: "Gpio.Exti",
        input: true,
        pull: "none",
    },
    StdPinRole {
        path: "Timer",
        input: false,
        pull: "none",
    },
    StdPinRole {
        path: "Timer.Capture",
        input: true,
        pull: "none",
    },
    StdPinRole {
        path: "PwmPair",
        input: false,
        pull: "none",
    },
    StdPinRole {
        path: "PwmCapture",
        input: true,
        pull: "none",
    },
];

/// 内建函数签名。
#[derive(Debug)]
#[rustfmt::skip]
pub struct StdFn {
    /// 名字。
    pub name: &'static str,
    /// 形参类型（内建只有传值）。
    pub params: &'static [StdTy],
    /// 返回类型。
    pub ret: StdTy,
}

/// 全部外设种类。
#[rustfmt::skip]
pub static KINDS: &[StdKind] = &[
    StdKind {
        family: "Gpio",
        paths: &["Gpio", "Gpio.Output", "Gpio.Input", "Gpio.InputPullUp", "Gpio.InputPullDown", "Gpio.OpenDrain", "Gpio.Exti"],
        pins: 1,
        capabilities: &["set", "read"],
        methods: &[
            StdMethod {
                name: "set",
                params: &[StdParam { ty: StdTy::Bool, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_gpio_set({handle}, {0})",
            },
            StdMethod {
                name: "high",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_gpio_set({handle}, true)",
            },
            StdMethod {
                name: "low",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_gpio_set({handle}, false)",
            },
            StdMethod {
                name: "toggle",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_gpio_set({handle}, !zl_gpio_last_write({handle}))",
            },
            StdMethod {
                name: "is_high",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Bool),
                returns_any: false,
                variadic: "",
                c: "zl_gpio_read({handle})",
            },
            StdMethod {
                name: "is_low",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Bool),
                returns_any: false,
                variadic: "",
                c: "(!zl_gpio_read({handle}))",
            },
            StdMethod {
                name: "last_write",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Bool),
                returns_any: false,
                variadic: "",
                c: "zl_gpio_last_write({handle})",
            },
        ],
        config: &[
            StdConfig {
                name: "active_low",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "open_drain",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "speed_mhz",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "edge",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
        ],
        pending: &["edge_count", "reset_count"],
        pending_notes: &[
        ],
        events: &[
            StdEvent {
                name: "edge",
                poll: "zl_gpio_poll_edge({handle})",
            },
        ],
    },
    StdKind {
        family: "Pwm",
        paths: &["Pwm"],
        pins: 1,
        capabilities: &["set_duty"],
        methods: &[
            StdMethod {
                name: "set",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_set({handle}, (u8){0})",
            },
            StdMethod {
                name: "set_raw",
                params: &[StdParam { ty: StdTy::U16, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_set_raw({handle}, {0})",
            },
            StdMethod {
                name: "enable",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_enable({handle})",
            },
            StdMethod {
                name: "disable",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_disable({handle})",
            },
            StdMethod {
                name: "hz",
                params: &[StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_set_hz({handle}, {0})",
            },
            StdMethod {
                name: "irq_count",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_irq_count({handle})",
            },
            StdMethod {
                name: "irq_count_reset",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_irq_count_reset({handle})",
            },
        ],
        config: &[
            StdConfig {
                name: "hz",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "align",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "invert",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "complementary",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "dead_time_ns",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "irq",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "cc_irq",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "irq_priority",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "PwmPair",
        paths: &["PwmPair"],
        pins: 2,
        capabilities: &["set_duty"],
        methods: &[
            StdMethod {
                name: "set",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_pair_set({handle}, (u8){0})",
            },
            StdMethod {
                name: "trip",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_pair_trip({handle})",
            },
            StdMethod {
                name: "release",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_pair_release({handle})",
            },
            StdMethod {
                name: "is_tripped",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Bool),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_pair_is_tripped({handle})",
            },
            StdMethod {
                name: "cbc_active",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Bool),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_pair_cbc_active({handle})",
            },
            StdMethod {
                name: "fault_event",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_pair_fault_event({handle})",
            },
            StdMethod {
                name: "set_raw",
                params: &[StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_pair_set_raw({handle}, {0}, {1})",
            },
            StdMethod {
                name: "enable",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_pair_enable({handle})",
            },
            StdMethod {
                name: "disable",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_pair_disable({handle})",
            },
            StdMethod {
                name: "irq_count",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_irq_count({handle})",
            },
            StdMethod {
                name: "irq_count_reset",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_irq_count_reset({handle})",
            },
        ],
        config: &[
            StdConfig {
                name: "hz",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "dead_time_ns",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "carrier_hz",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "carrier_duty",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "carrier_first_pulse",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "fault_gpio",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "fault_polarity",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "fault_mode",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "fault_cbc_pulse",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "sync_group",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "phase_ticks",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "irq",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "irq_priority",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
        ],
        pending: &["hz"],
        pending_notes: &[
            ("hz", "运行期改频率（要重算 PERIOD/PRESCALE 并保证死区 < 周期；`Pwm` 族同样 pending，未做）"),
        ],
        events: &[
        ],
    },
    StdKind {
        family: "PwmCapture",
        paths: &["PwmCapture"],
        pins: 1,
        capabilities: &["capture"],
        methods: &[
            StdMethod {
                name: "read_ticks",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_capture_read_ticks({handle})",
            },
            StdMethod {
                name: "status",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_capture_status({handle})",
            },
            StdMethod {
                name: "trigger",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_capture_trigger({handle})",
            },
            StdMethod {
                name: "sync",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_pwm_capture_sync({handle})",
            },
        ],
        config: &[
            StdConfig {
                name: "edge",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "prescale",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "timer",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "timer_phase",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "invert",
                ty: "bool",
                values: &[],
                default_bool: None,
            },
        ],
        pending: &["read_and_clear"],
        pending_notes: &[
            ("read_and_clear", "时间戳寄存器是只读（TRM p.1403：MCPWM_CAPx_VALUE (RO)；CAP_STATUS 的 CAPx_EDGE 也只读），硬件没有「清时间戳」语义 ⇒ 不造 read_and_clear()；用 read_ticks() + status()（CAPx_EDGE 判边沿）轮询"),
        ],
        events: &[
        ],
    },
    StdKind {
        family: "Timer",
        paths: &["Timer", "Timer.Capture"],
        pins: 1,
        capabilities: &["capture"],
        methods: &[
            StdMethod {
                name: "capture_edge",
                params: &[StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_timer_capture_edge({handle}, {0})",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "AnalogIn",
        paths: &["AnalogIn", "Adc"],
        pins: 1,
        capabilities: &["sample"],
        methods: &[
            StdMethod {
                name: "read",
                params: &[],
                accepts: &[],
                ret: StdRet::Ctx,
                returns_any: true,
                variadic: "",
                c: "zl_analog_read({handle})",
            },
            StdMethod {
                name: "irq_count",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_adc_irq_count({handle})",
            },
            StdMethod {
                name: "irq_count_reset",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_adc_irq_count_reset({handle})",
            },
            StdMethod {
                name: "read_mv",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U16),
                returns_any: false,
                variadic: "",
                c: "zl_analog_read_mv({handle})",
            },
        ],
        config: &[
            StdConfig {
                name: "resolution_bits",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "continuous",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "trigger",
                ty: "enum",
                values: &["None", "Pwm", "PwmCen", "PwmCompare", "PwmOc1Ref", "PwmOc2Ref", "PwmOc3Ref", "PwmOc4Ref"],
                default_bool: None,
            },
            StdConfig {
                name: "irq",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "irq_priority",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
            StdEvent {
                name: "conversion",
                poll: "zl_analog_poll_conversion({handle})",
            },
        ],
    },
    StdKind {
        family: "Uart",
        paths: &["Uart"],
        pins: 1,
        capabilities: &["write", "rx_ring"],
        methods: &[
            StdMethod {
                name: "write",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }, StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U16, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_uart_write({handle}, {0}, {0:len})",
            },
            StdMethod {
                name: "write_line",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }, StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U16, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_uart_write_line({handle}, {0}, {0:len})",
            },
            StdMethod {
                name: "take_line",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::InOut, slice: true }],
                accepts: &[],
                ret: StdRet::Union(&[StdRetPart::Ty(StdTy::U16), StdRetPart::Variant("Empty")]),
                returns_any: true,
                variadic: "",
                c: "zl_uart_take_line({handle}, {0}, {0:len})",
            },
            StdMethod {
                name: "take_frame",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::InOut, slice: true }],
                accepts: &[],
                ret: StdRet::Union(&[StdRetPart::Ty(StdTy::U16), StdRetPart::Variant("Empty")]),
                returns_any: true,
                variadic: "",
                c: "zl_uart_take_frame({handle}, {0}, {0:len})",
            },
            StdMethod {
                name: "read",
                params: &[],
                accepts: &[],
                ret: StdRet::Union(&[StdRetPart::Ty(StdTy::U8), StdRetPart::Variant("Empty")]),
                returns_any: true,
                variadic: "",
                c: "zl_uart_read({handle})",
            },
            StdMethod {
                name: "rx_len",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U16),
                returns_any: false,
                variadic: "",
                c: "zl_uart_rx_len({handle})",
            },
            StdMethod {
                name: "rx_dropped",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_uart_rx_dropped({handle})",
            },
            StdMethod {
                name: "tx_dropped",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_uart_tx_dropped({handle})",
            },
            StdMethod {
                name: "flush",
                params: &[StdParam { ty: StdTy::Duration, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Union(&[StdRetPart::Variant("Ok"), StdRetPart::Variant("Timeout")]),
                returns_any: true,
                variadic: "",
                c: "zl_uart_flush({handle})",
            },
            StdMethod {
                name: "clear_errors",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_uart_clear_errors({handle})",
            },
            StdMethod {
                name: "baud",
                params: &[StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_uart_set_baud({handle}, {0})",
            },
        ],
        config: &[
            StdConfig {
                name: "baud",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "mode",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "data_bits",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "parity",
                ty: "",
                values: &["None", "Even", "Odd"],
                default_bool: None,
            },
            StdConfig {
                name: "stop",
                ty: "",
                values: &["One", "Two"],
                default_bool: None,
            },
            StdConfig {
                name: "flow",
                ty: "",
                values: &["None", "RtsCts"],
                default_bool: None,
            },
            StdConfig {
                name: "baud_timer",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "baud_12t",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "rx_interrupt",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "tx_interrupt",
                ty: "bool",
                values: &[],
                default_bool: Some(false),
            },
            StdConfig {
                name: "irq_priority",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
        ],
        pending: &["rx_errors"],
        pending_notes: &[
        ],
        events: &[
            StdEvent {
                name: "rx_line",
                poll: "zl_uart_poll_rx_line({handle})",
            },
            StdEvent {
                name: "rx_full",
                poll: "zl_uart_poll_rx_full({handle})",
            },
            StdEvent {
                name: "rx_error",
                poll: "zl_uart_poll_rx_error({handle})",
            },
            StdEvent {
                name: "tx_empty",
                poll: "zl_uart_poll_tx_empty({handle})",
            },
            StdEvent {
                name: "frame",
                poll: "zl_uart_poll_frame({handle})",
            },
        ],
    },
    StdKind {
        family: "I2c",
        paths: &["I2c", "I2c.Master"],
        pins: 1,
        capabilities: &["write", "write_read", "read", "probe"],
        methods: &[
            StdMethod {
                name: "write",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U16, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                ret: StdRet::Union(&[StdRetPart::Variant("Ok"), StdRetPart::Variant("Nack"), StdRetPart::Variant("Timeout"), StdRetPart::Variant("ArbitrationLost")]),
                returns_any: true,
                variadic: "",
                c: "zl_i2c_write({handle}, {0}, {1}, {1:len})",
            },
            StdMethod {
                name: "write_read",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }, StdParam { ty: StdTy::U8, mode: StdMode::InOut, slice: true }],
                accepts: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U16, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }, StdParam { ty: StdTy::U8, mode: StdMode::InOut, slice: true }],
                ret: StdRet::Union(&[StdRetPart::Variant("Ok"), StdRetPart::Variant("Nack"), StdRetPart::Variant("Timeout"), StdRetPart::Variant("ArbitrationLost")]),
                returns_any: true,
                variadic: "",
                c: "zl_i2c_write_read({handle}, {0}, {1}, {1:len}, {2}, {2:len})",
            },
            StdMethod {
                name: "read",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U8, mode: StdMode::InOut, slice: true }],
                accepts: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U16, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U8, mode: StdMode::InOut, slice: true }],
                ret: StdRet::Union(&[StdRetPart::Variant("Ok"), StdRetPart::Variant("Nack"), StdRetPart::Variant("Timeout"), StdRetPart::Variant("ArbitrationLost")]),
                returns_any: true,
                variadic: "",
                c: "zl_i2c_read({handle}, {0}, {1}, {1:len})",
            },
            StdMethod {
                name: "probe",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }],
                accepts: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U16, mode: StdMode::Value, slice: false }],
                ret: StdRet::Ty(StdTy::Bool),
                returns_any: false,
                variadic: "",
                c: "zl_i2c_probe({handle}, {0})",
            },
        ],
        config: &[
            StdConfig {
                name: "speed",
                ty: "",
                values: &["Standard", "Fast"],
                default_bool: None,
            },
            StdConfig {
                name: "addr_bits",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "Spi",
        paths: &["Spi", "Spi.Master"],
        pins: 1,
        capabilities: &["transfer", "write"],
        methods: &[
            StdMethod {
                name: "transfer",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }, StdParam { ty: StdTy::U8, mode: StdMode::InOut, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_spi_transfer({handle}, {0}, {0:len}, {1}, {1:len})",
            },
            StdMethod {
                name: "write",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_spi_write({handle}, {0}, {0:len})",
            },
        ],
        config: &[
            StdConfig {
                name: "mode",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
            StdConfig {
                name: "hz",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "Wifi",
        paths: &["Wifi"],
        pins: 1,
        capabilities: &["scan", "join", "ip", "rssi", "disconnect", "ap_start", "ap_stop", "ap_ip", "http_serve"],
        methods: &[
            StdMethod {
                name: "scan",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::InOut, slice: true }, StdParam { ty: StdTy::I16, mode: StdMode::InOut, slice: true }, StdParam { ty: StdTy::U32, mode: StdMode::InOut, slice: true }, StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_wifi_scan({0}, {0:len}, {1}, {1:len}, {2}, {2:len}, {3})",
            },
            StdMethod {
                name: "join",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }, StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_wifi_join({0}, {0:len}, {1}, {1:len})",
            },
            StdMethod {
                name: "ip",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_wifi_ip()",
            },
            StdMethod {
                name: "rssi",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::I32),
                returns_any: false,
                variadic: "",
                c: "zl_wifi_rssi()",
            },
            StdMethod {
                name: "disconnect",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_wifi_disconnect()",
            },
            StdMethod {
                name: "ap_start",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }, StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_wifi_ap_start({0}, {0:len}, {1}, {1:len})",
            },
            StdMethod {
                name: "ap_stop",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_wifi_ap_stop()",
            },
            StdMethod {
                name: "ap_ip",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_wifi_ap_ip()",
            },
            StdMethod {
                name: "http_serve",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }, StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_wifi_http_serve({0}, {0:len}, {1})",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "Bluetooth",
        paths: &["Bluetooth"],
        pins: 1,
        capabilities: &["ble_advertise", "advertising", "stop"],
        methods: &[
            StdMethod {
                name: "ble_advertise",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_bt_ble_advertise({0}, {0:len})",
            },
            StdMethod {
                name: "advertising",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_bt_advertising()",
            },
            StdMethod {
                name: "stop",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_bt_stop()",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "Ieee802154",
        paths: &["Ieee802154"],
        pins: 1,
        capabilities: &["tx_broadcast", "channel"],
        methods: &[
            StdMethod {
                name: "tx_broadcast",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_ieee802154_tx_broadcast({0}, {0:len})",
            },
            StdMethod {
                name: "channel",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_ieee802154_channel()",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "Zigbee",
        paths: &["Zigbee"],
        pins: 1,
        capabilities: &["start_coordinator", "role", "pan_id", "channel"],
        methods: &[
            StdMethod {
                name: "start_coordinator",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_zigbee_start_coordinator()",
            },
            StdMethod {
                name: "role",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_zigbee_role()",
            },
            StdMethod {
                name: "pan_id",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_zigbee_pan_id()",
            },
            StdMethod {
                name: "channel",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_zigbee_channel()",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "Thread",
        paths: &["Thread"],
        pins: 1,
        capabilities: &["start", "role", "rloc", "channel"],
        methods: &[
            StdMethod {
                name: "start",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_thread_start()",
            },
            StdMethod {
                name: "role",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_thread_role()",
            },
            StdMethod {
                name: "rloc",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_thread_rloc()",
            },
            StdMethod {
                name: "channel",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_thread_channel()",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "Net",
        paths: &["Net"],
        pins: 1,
        capabilities: &["ping", "tcp", "dns"],
        methods: &[
        ],
        config: &[
        ],
        pending: &["ping", "tcp_connect", "tcp_send", "tcp_recv", "tcp_close", "dns_resolve"],
        pending_notes: &[
            ("ping", "本构建没有接 lwIP 的 ICMP 回环路径（raw socket 的许可与回调接线都没做）"),
            ("tcp_connect", "lwIP 的 socket 层没有接线（`socket()` / `connect()` 与 netif 的绑定没做）"),
            ("tcp_send", "lwIP 的 socket 层没有接线（`send()` 没做）"),
            ("tcp_recv", "lwIP 的 socket 层没有接线（`recv()` 没做）"),
            ("tcp_close", "lwIP 的 socket 层没有接线（`close()` 没做）"),
            ("dns_resolve", "lwIP 的 DNS 客户端没有接线（`netconn_gethostbyname()` / 回调没做）"),
        ],
        events: &[
        ],
    },
    StdKind {
        family: "Dbg",
        paths: &["Dbg"],
        pins: 1,
        capabilities: &[],
        methods: &[
            StdMethod {
                name: "println",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "any",
                c: "zl_dbg_str({handle}, s); zl_dbg_u64({handle}, v); zl_dbg_end({handle})",
            },
            StdMethod {
                name: "print_hex",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "hex",
                c: "zl_dbg_hex({handle}, v, digits); zl_dbg_end({handle})",
            },
            StdMethod {
                name: "dropped",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_dbg_dropped({handle})",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "Can",
        paths: &["Can"],
        pins: 2,
        capabilities: &["can_tx", "can_rx"],
        methods: &[
            StdMethod {
                name: "send",
                params: &[StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::Bool, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::Bool, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Union(&[StdRetPart::Variant("Ok"), StdRetPart::Variant("MailboxFull"), StdRetPart::Variant("BusError")]),
                returns_any: true,
                variadic: "",
                c: "zl_can_send({handle}, {0}, {1}, {2}, {3}, {3:len})",
            },
            StdMethod {
                name: "recv_ready",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Bool),
                returns_any: false,
                variadic: "",
                c: "zl_can_recv_ready({handle})",
            },
            StdMethod {
                name: "recv_into",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::InOut, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U8),
                returns_any: false,
                variadic: "",
                c: "zl_can_recv_into({handle}, {0}, {0:len})",
            },
            StdMethod {
                name: "rx_id",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_can_rx_id({handle})",
            },
            StdMethod {
                name: "rx_dlc",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U8),
                returns_any: false,
                variadic: "",
                c: "zl_can_rx_dlc({handle})",
            },
            StdMethod {
                name: "rx_flags",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U8),
                returns_any: false,
                variadic: "",
                c: "zl_can_rx_flags({handle})",
            },
            StdMethod {
                name: "recv",
                params: &[],
                accepts: &[],
                ret: StdRet::Union(&[StdRetPart::Ty(StdTy::Record("CanFrame")), StdRetPart::Variant("Empty")]),
                returns_any: true,
                variadic: "",
                c: "zl_can_recv({handle})",
            },
            StdMethod {
                name: "last_error",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_can_last_error({handle})",
            },
        ],
        config: &[
            StdConfig {
                name: "bitrate",
                ty: "u32",
                values: &[],
                default_bool: None,
            },
        ],
        pending: &["set_filter", "bitrate"],
        pending_notes: &[
            ("set_filter", "滤波器组要编译期分配（docs/05 §2.3），属芯片驱动任务"),
            ("bitrate", "运行期改速率要重算 BTR/预分频；本轮 `bitrate` 只是声明事实（无 C 驱动）"),
        ],
        events: &[
            StdEvent {
                name: "frame",
                poll: "zl_can_poll_frame({handle})",
            },
            StdEvent {
                name: "error",
                poll: "zl_can_poll_error({handle})",
            },
        ],
    },
    StdKind {
        family: "FakeCan",
        paths: &["FakeCan"],
        pins: 1,
        capabilities: &[],
        methods: &[
            StdMethod {
                name: "sent",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_can_sent({handle})",
            },
            StdMethod {
                name: "sent_id",
                params: &[StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_can_sent_id({handle}, {0})",
            },
            StdMethod {
                name: "sent_dlc",
                params: &[StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U8),
                returns_any: false,
                variadic: "",
                c: "zl_fake_can_sent_dlc({handle}, {0})",
            },
            StdMethod {
                name: "sent_byte",
                params: &[StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U8),
                returns_any: false,
                variadic: "",
                c: "zl_fake_can_sent_byte({handle}, {0}, {1})",
            },
            StdMethod {
                name: "bus_errors",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_can_bus_errors({handle})",
            },
            StdMethod {
                name: "inject_error",
                params: &[StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_can_set_error_bits({handle}, {0})",
            },
            StdMethod {
                name: "inject_busoff",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_can_inject_busoff({handle})",
            },
            StdMethod {
                name: "rx_script",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_can_feed({handle}, {0}, {0:len})",
            },
            StdMethod {
                name: "error_after",
                params: &[StdParam { ty: StdTy::U32, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_can_error_after({handle}, {0})",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "FakeGpio",
        paths: &["FakeGpio"],
        pins: 1,
        capabilities: &[],
        methods: &[
            StdMethod {
                name: "writes",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_gpio_writes({handle})",
            },
            StdMethod {
                name: "transitions",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_gpio_transitions({handle})",
            },
            StdMethod {
                name: "last",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Bool),
                returns_any: false,
                variadic: "",
                c: "zl_fake_gpio_last({handle})",
            },
            StdMethod {
                name: "onewire",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_onewire({handle}, {0}, {0:len})",
            },
            StdMethod {
                name: "onewire_presence",
                params: &[StdParam { ty: StdTy::U16, mode: StdMode::Value, slice: false }, StdParam { ty: StdTy::U16, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_onewire_presence({handle}, {0}, {1})",
            },
            StdMethod {
                name: "onewire_wave",
                params: &[StdParam { ty: StdTy::U16, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_onewire_wave({handle}, {0}, {0:len})",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "FakeAnalog",
        paths: &["FakeAnalog"],
        pins: 1,
        capabilities: &[],
        methods: &[
            StdMethod {
                name: "reads",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_analog_reads({handle})",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "FakeUart",
        paths: &["FakeUart"],
        pins: 1,
        capabilities: &[],
        methods: &[
            StdMethod {
                name: "bytes",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_uart_bytes({handle})",
            },
            StdMethod {
                name: "frames",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_uart_frames({handle})",
            },
            StdMethod {
                name: "lines",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_uart_lines({handle})",
            },
            StdMethod {
                name: "flushes",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_uart_flushes({handle})",
            },
            StdMethod {
                name: "served",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_uart_served({handle})",
            },
            StdMethod {
                name: "feed",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_uart_feed({handle}, {0}, {0:len})",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "FakeI2c",
        paths: &["FakeI2c"],
        pins: 1,
        capabilities: &[],
        methods: &[
            StdMethod {
                name: "transactions",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_i2c_transactions({handle})",
            },
            StdMethod {
                name: "bytes",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_i2c_bytes({handle})",
            },
            StdMethod {
                name: "served",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_i2c_served({handle})",
            },
            StdMethod {
                name: "feed",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_i2c_feed({handle}, {0}, {0:len})",
            },
            StdMethod {
                name: "nak",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::Value, slice: false }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_i2c_nak({handle}, {0})",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
    StdKind {
        family: "FakeSpi",
        paths: &["FakeSpi"],
        pins: 1,
        capabilities: &[],
        methods: &[
            StdMethod {
                name: "transactions",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_spi_transactions({handle})",
            },
            StdMethod {
                name: "mosi_bytes",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_spi_mosi_bytes({handle})",
            },
            StdMethod {
                name: "miso_bytes",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_spi_miso_bytes({handle})",
            },
            StdMethod {
                name: "short",
                params: &[],
                accepts: &[],
                ret: StdRet::Ty(StdTy::U32),
                returns_any: false,
                variadic: "",
                c: "zl_fake_spi_short({handle})",
            },
            StdMethod {
                name: "feed",
                params: &[StdParam { ty: StdTy::U8, mode: StdMode::In, slice: true }],
                accepts: &[],
                ret: StdRet::Ty(StdTy::Void),
                returns_any: false,
                variadic: "",
                c: "zl_fake_spi_feed({handle}, {0}, {0:len})",
            },
        ],
        config: &[
        ],
        pending: &[],
        pending_notes: &[
        ],
        events: &[
        ],
    },
];

/// 全部内建函数。
#[rustfmt::skip]
pub static BUILTINS: &[StdFn] = &[
    StdFn {
        name: "barrier",
        params: &[],
        ret: StdTy::Void,
    },
    StdFn {
        name: "now",
        params: &[],
        ret: StdTy::U32,
    },
    StdFn {
        name: "us_now",
        params: &[],
        ret: StdTy::U32,
    },
    StdFn {
        name: "us_since",
        params: &[StdTy::U32],
        ret: StdTy::U32,
    },
    StdFn {
        name: "busy_wait_us",
        params: &[StdTy::U32],
        ret: StdTy::Void,
    },
    StdFn {
        name: "fake_clock_us",
        params: &[],
        ret: StdTy::U32,
    },
    StdFn {
        name: "fake_waited_us",
        params: &[],
        ret: StdTy::U32,
    },
    StdFn {
        name: "fake_wait_us",
        params: &[StdTy::U32],
        ret: StdTy::U32,
    },
    StdFn {
        name: "fake_clock_advance_us",
        params: &[StdTy::U32],
        ret: StdTy::Void,
    },
    StdFn {
        name: "fake_clock_reset",
        params: &[],
        ret: StdTy::Void,
    },
    StdFn {
        name: "step",
        params: &[StdTy::Duration],
        ret: StdTy::Void,
    },
    StdFn {
        name: "min",
        params: &[StdTy::Ctx, StdTy::Ctx],
        ret: StdTy::Ctx,
    },
    StdFn {
        name: "max",
        params: &[StdTy::Ctx, StdTy::Ctx],
        ret: StdTy::Ctx,
    },
    StdFn {
        name: "clamp",
        params: &[StdTy::Ctx, StdTy::Ctx, StdTy::Ctx],
        ret: StdTy::Ctx,
    },
    StdFn {
        name: "abs",
        params: &[StdTy::Ctx],
        ret: StdTy::Ctx,
    },
    StdFn {
        name: "FakeGpio",
        params: &[],
        ret: StdTy::Ctx,
    },
    StdFn {
        name: "FakeAnalog",
        params: &[],
        ret: StdTy::Ctx,
    },
    StdFn {
        name: "FakeUart",
        params: &[],
        ret: StdTy::Ctx,
    },
    StdFn {
        name: "FakeI2c",
        params: &[],
        ret: StdTy::Ctx,
    },
    StdFn {
        name: "FakeSpi",
        params: &[],
        ret: StdTy::Ctx,
    },
    StdFn {
        name: "FakeCan",
        params: &[],
        ret: StdTy::Ctx,
    },
    StdFn {
        name: "len",
        params: &[StdTy::Str],
        ret: StdTy::U32,
    },
    StdFn {
        name: "eq",
        params: &[StdTy::Str, StdTy::Str],
        ret: StdTy::Bool,
    },
    StdFn {
        name: "has_prefix",
        params: &[StdTy::Str, StdTy::Str],
        ret: StdTy::Bool,
    },
    StdFn {
        name: "bytes",
        params: &[StdTy::Str],
        ret: StdTy::U8Slice,
    },
];

/// 一个内建记录（`records` 段；如 CAN 的 `CanFrame`）：字段类型也是规范类型。
#[derive(Debug)]
pub struct StdRecord {
    /// 记录名（如 `CanFrame`）。
    pub name: &'static str,
    /// 规范里的说明。
    pub doc: &'static str,
    /// 字段（声明序；C 侧结构体布局按这个顺序）。
    pub fields: &'static [(&'static str, StdTy)],
}

/// 内建记录表（唯一来源是 `spec/stdlib.json` 的 `records`）。
#[rustfmt::skip]
pub static BUILTIN_RECORDS: &[StdRecord] = &[
    StdRecord {
        name: "CanFrame",
        doc: "CAN 帧（**内置记录**）：经典 CAN 2.0A/B 的一帧。由运行时构造（`Can.recv()`），应用侧只读、**不能字面量构造**；字段访问/`match` 解构/`f.data[i]` 下标都可用。",
        fields: &[("id", StdTy::U32), ("ext", StdTy::Bool), ("rtr", StdTy::Bool), ("len", StdTy::U8), ("data", StdTy::Array(&StdTy::U8, 8))],
    },
];

/// 一个测试替身（`bind` 用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestDouble {
    /// 名字（`FakeGpio` / `FakeAnalog` / …）。
    pub name: &'static str,
    /// 实现了没有（未实现的在用时报 `E8002` 并点名）。
    pub implemented: bool,
}

/// 测试替身（`bind` 用）：名字 + 实现状态。
///
/// **唯一来源是 `spec/stdlib.json`** —— 别处（zl-spec 的判据、zl-mir 的枚举、
/// 工具脚本）都必须从这里派生，否则就是「同一事实写多处」。
#[rustfmt::skip]
pub static TEST_DOUBLES: &[TestDouble] = &[
    TestDouble {
        name: "FakeGpio",
        implemented: true,
    },
    TestDouble {
        name: "FakeAnalog",
        implemented: true,
    },
    TestDouble {
        name: "FakeUart",
        implemented: true,
    },
    TestDouble {
        name: "FakeI2c",
        implemented: true,
    },
    TestDouble {
        name: "FakeSpi",
        implemented: true,
    },
    TestDouble {
        name: "FakeCan",
        implemented: true,
    },
];
