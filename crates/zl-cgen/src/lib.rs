//! zl-cgen —— C 后端（P1–P3 的路线，见 [OQ-7](../../docs/11-风险与待决问题.md#oq7)）。
//!
//! 生成的 C 只使用**定义良好的子集**：无 UB、有符号回绕靠 `-fwrapv`、饱和/检查运算走运行时辅助；
//! `if` 表达式用 GNU 语句表达式 `({ ... })`，因此编译需要 `-std=gnu11`（我们的目标工具链都支持）。
//!
//! "交给哪个 C 编译器、它吃什么方言"这件事是**数据**，在 [`backend`]（`CBackend` / `Dialect`）里；
//! "生成出来的 C 用了哪些构造"是**可执行的审计**，在 [`audit`]（`stmt-expr` / `attribute` / …）。
//! 两者合起来回答"换一个 C 编译器（例如 8051 的 SDCC）要改哪里" —— 见 docs/15 §S64。
//!
//! 设计依据：[`docs/06-编译器后端与运行时.md`](../../docs/06-编译器后端与运行时.md)。

pub mod audit;
pub mod backend;

use zl_diag::Diagnostic;
use zl_mir::{Arm, BinOp, Const, DbgArg, Expr, Fake, Init, Program, Stmt, Target, Ty, UnOp};
use zl_rt::Target as RtTarget;

/// 把一个字符串转成 C 字符串字面量里的转义形式（测试名可能含引号）。
fn c_string(s: &str) -> String {
    c_bytes(s.as_bytes())
}

/// 字节 → C 字符串字面量的**内容**（不含两侧引号）：可打印 ASCII 原样，其余**逐字节**写成
/// **三位八进制**（`\012`）。
///
/// 为什么不要 C 的 `\x`：`\x` 是**贪婪**的 —— `"\x41B"` 会把 `B` 也吃进去当成 `0x41B`
/// 再截断（静默错一个字节）。八进制转义**恰好三位**、遇非八进制字符即止，是唯一无歧义的
/// 逐字节写法。字符串内容的转义**已在 MIR 侧解码**（`zl_mir::decode_str_literal`），
/// 这里只负责重新编码 —— 全仓库只有这一处把字节变成 C 字面量。
fn c_bytes(b: &[u8]) -> String {
    let mut out = String::with_capacity(b.len());
    for &x in b {
        match x {
            b'\\' => out.push_str("\\\\"),
            b'"' => out.push_str("\\\""),
            0x20..=0x7E => out.push(x as char),
            _ => out.push_str(&format!("\\{x:03o}")),
        }
    }
    out
}

/// 芯片包的 **ADC 事实**（`chip.toml` 的 `[adc]` 段；schema 定义在 `zl_pkg::ChipAdc`）。
///
/// 为什么 cgen 不直接用 `zl_pkg` 的类型：`zl-cgen` 刻意只依赖 `zl-mir`/`zl-spec`/
/// `zl-diag`/`zl-rt`（依赖树更轻），所以由 `zl build`（`crates/zl/src/main.rs`）把
/// `zl_pkg::ChipAdc` **映射成这份纯数据**传进来。字段语义与 `zl_pkg::ChipAdc` 一一对应：
/// **每个 `None` = 该芯片包没有取证（缺键）**，cgen 必须点名，不许用默认值猜。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AdcFacts {
    /// 硬件分辨率（位）；`None` = 未取证。
    pub resolution_bits: Option<u32>,
    /// 原始码是否**右对齐**（`[adc].raw_align = "right"` ⇒ `Some(true)`、
    /// `"left"` ⇒ `Some(false)`）；`None` = 未取证。
    ///
    /// 本轮不参与生成：芯片包的 `zl_adc_read_pin_ex()` 已按各自硬件的右对齐语义返回
    /// 原始码（N<硬件位数时驱动自己右移取高位）；这里保留为事实登记/诊断备用。
    pub raw_align_right: Option<bool>,
    /// **硬件**是否支持连续转换；`None` = 未取证。
    ///
    /// 注意与 [`Self::continuous_driver`] 的区别：这里说"硬件能不能"，
    /// `continuous_driver` 说"本芯片包驱动做没做"；生成连续转换调用要两者都 `Some(true)`。
    pub continuous: Option<bool>,
    /// ADC 时钟上限（Hz）；`None` = 未声明。
    ///
    /// task-91 起：这颗芯片**驱动侧**的事实消费方是芯片包 `drivers.h` 的
    /// `ZL_ADC_FADC_MAX_HZ`（与 `chip.toml [adc] max_clock_hz` 由一致性测试
    /// `crates/zl/tests/adc_clock_facts.rs` 锁死），驱动在**有板级 `[clock]` 事实**
    /// （`-DZL_CLOCK_SYSCLK_HZ`）时按 `ceil(PCLK/fADC_max)` 编译期选 ADCPRE/CKMODE；
    /// cgen 只把事实带进来、不参与选档（选档在芯片包 C 里，见各包 SOURCE）。
    pub max_clock_hz: Option<u32>,
    /// **硬件**是否有分辨率字段（`[adc].resolution_programmable`）；`None` = 未取证。
    pub resolution_programmable: Option<bool>,
    /// **本包驱动**是否已实现可配分辨率（task-47 起的 `zl_adc_init_pin_ex`/`_read_pin_ex`）；
    /// `None`/`Some(false)` = 驱动未实现 ⇒ 用户写 `resolution_bits` 要 `E8002` 点名。
    pub resolution_driver: Option<bool>,
    /// **本包驱动**是否已实现连续转换；`None`/`Some(false)` = 驱动未实现 ⇒ 用户写
    /// `continuous = true` 要 `E8002` 点名（即使硬件支持）。
    pub continuous_driver: Option<bool>,
}

/// 芯片包的 **PWM 驱动事实**（`chip.toml` 的 `[pwm]` 段；schema 定义在 `zl_pkg::ChipPwm`）。
///
/// 与 [`AdcFacts`] 同一模式：`zl-cgen` 不依赖 `zl-pkg`，由 `zl build` 把
/// `zl_pkg::ChipPwm` 映射成这份纯数据传进来。**每个 `None` = 该芯片包没实现/没取证**，
/// cgen 必须点名，不许用默认值猜。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PwmFacts {
    /// **硬件**是否有输出极性控制（STM32/CH32 的 `CCER.CCxP`、ESP32-C3 的 GPIO 矩阵
    /// `INV_SEL`）；`None` = 未取证。
    pub invert_hw: Option<bool>,
    /// **本包驱动**是否已实现输出极性（`zl_pwm_init_pin_ex(port, bit, hz, invert)`）；
    /// `None`/`Some(false)` = 驱动未实现 ⇒ 用户写 `invert = true` 要 `E8002` 点名。
    pub invert_driver: Option<bool>,
}

/// 生成选项。
#[derive(Debug, Clone)]
pub struct Options {
    /// 目标档位。
    pub target: RtTarget,
    /// 宿主档跑多少个 1ms 节拍（真机档忽略）。
    pub ticks: u32,
    /// 宿主档脚本注入的中断：（中断名, 周期毫秒）。真机档由硬件触发，忽略此项。
    pub irqs: Vec<(String, u64)>,
    /// 中断名 → **芯片的中断号**（来自芯片包的 `interrupts.h`，由 `zl build` 解析后传入）。
    ///
    /// 真机档必须用它，不能用"程序里第几个 interrupt"：运行时按芯片号登记、
    /// 芯片包的向量表/陷阱入口也按芯片号分发，两边必须是同一个数。
    /// 宿主档传空（宿主没有中断控制器，注入用的就是声明序）。
    pub irq_numbers: Vec<(String, u32)>,
    /// release 档：普通 `+ - *` 回绕；否则（dev/test）生成**检查**版本（溢出即 panic）。
    ///
    /// 这是 [OQ-3](../../docs/11-风险与待决问题.md#oq3) 的落地：dev/test 检查、release 回绕。
    pub release: bool,
    /// 时钟配置（板级包声明 + 芯片上限校验后得到）：
    /// （HSE Hz, 主频 Hz, PLL 倍频分子, 分母, Flash 等待周期）。
    ///
    /// 分母为 1 是整数倍频；`(25, 2)` = RP2350 的 ×12.5 这种半整数（见 `zl_pkg::BoardClock::pll_ratio`）。
    pub clock: Option<(u32, u32, u32, u32, u32)>,
    /// 测试模式：宿主档 `main` 不跑节拍循环，而是依次调用 `test "…" { }` 块并汇报。
    ///
    /// 由 `zl test` 打开；正常构建保持关闭。
    pub tests: bool,
    /// 真机档是否接入芯片包的寄存器层（`registers.h`）。
    ///
    /// 为真时生成"引脚描述符 + GPIO 写钩子"，并由芯片包的 `zl_gpio_write_pin`
    /// 落到真实寄存器（单次置位/清位，无 read-modify-write；见 docs/07 §5 规则 3）。
    pub chip_registers: bool,
    /// 真机档：芯片包的 `drivers.h` 有没有声明 `void zl_delay_us(uint32_t)`。
    ///
    /// `busy_wait_us` 在真机档**必须真的等**，而"怎么等"是芯片事实（STM32F1 = DWT 周期
    /// 计数器；别的芯片可能用 TIM）。所以 cgen 只发一层**转发 glue**，实现归芯片包：
    ///   · 有 ⇒ `void zl_busy_wait_us(u32 us) { zl_delay_us(us); }`
    ///   · 没有 ⇒ 生成的 C 里一行 **`#error` 点名**（缺什么、要哪个函数、去哪补），
    ///     而不是链接期 `undefined symbol`（那时已经编译了一整轮，报错离真因很远）。
    /// 只在程序**真的用到** `busy_wait_us` 时才发（不用的固件不该被无关能力要求挡住）。
    pub chip_delay_us: bool,
    /// 真机档：芯片包的 `drivers.h` 有没有声明 `uint32_t zl_chip_us_now(void)`。
    ///
    /// `us_now()` / `us_since()` / `Timer.Capture.capture_edge()` 都要一个**微秒时基**，
    /// 而"µs 从哪来"是芯片事实（STM32F1 = 读 DWT 的 `CYCCNT` 换算；别的芯片可能是 TIM）。
    /// 所以 cgen 只发一层**转发 glue**：
    ///   · 有 ⇒ `u32 zl_us_now(void) { return zl_chip_us_now(); }`
    ///   · 没有 ⇒ 生成的 C 里一行 **`#error` 点名**（与 `busy_wait_us` 的
    ///     `zl_delay_us` 完全同一条先例：编译期点名，不是链接期 `undefined symbol`）。
    ///
    /// 为什么语言层符号叫 `zl_us_now` 而芯片钩子叫 `zl_chip_us_now`：两者**同名**的话
    /// glue 就是 `u32 zl_us_now(void) { return zl_us_now(); }` —— 自己调自己。
    pub chip_us_now: bool,
    /// 真机档：芯片包的 `drivers.h` 有没有 **WiFi HAL**（`ZL_WIFI_OK` / `ZL_WIFI_ERR_*`
    /// 具名错误码与 `zl_wifi_*` 声明）。
    ///
    /// 与 `zl_delay_us` / `zl_chip_us_now` 那两档同一条先例：程序声明了 `Wifi` / `Net`
    /// 而芯片包没有这套声明 ⇒ 生成的 C 里 **`#error` 点名**，而不是留到链接期报
    /// `undefined symbol: zl_wifi_scan`（那时已经编译了一整轮，离真因很远）。
    pub chip_wifi: bool,
    /// 真机档：芯片包的 `drivers.h` 有没有 **BLE HAL**（`ZL_BT_OK` / `ZL_BT_ERR_*`
    /// 具名错误码与 `zl_bt_*` 声明）。
    ///
    /// 与 `chip_wifi` 完全同一条先例：程序声明了 `Bluetooth` 而芯片包没有这套声明 ⇒
    /// 生成的 C 里 **`#error` 点名**，而不是留到链接期报 `undefined symbol:
    /// zl_bt_ble_advertise`。
    pub chip_bt: bool,
    /// 真机档：芯片包的 `drivers.h` 有没有 **802.15.4 HAL**（`ZL_IEEE802154_OK` 那套）。
    /// 同上：没有就**编译期点名**。
    pub chip_ieee802154: bool,
    /// 真机档：芯片包的 `drivers.h` 有没有 **Zigbee HAL**（`ZL_ZIGBEE_OK` / `ZL_ZIGBEE_ROLE_*`
    /// 具名码与 `zl_zigbee_*` 声明）。
    ///
    /// **为什么不能复用 `chip_ieee802154`**：802.15.4 是无线电底座（PHY+MAC），Zigbee 是
    /// 它上面的一层协议栈（ZBOSS）。一颗芯片可以有射频而没有 Zigbee 栈（ESP32-C3 就是这样），
    /// 合成一个开关会让"C3 上写 Zigbee"看起来像"支持"。
    pub chip_zigbee: bool,
    /// 真机档：芯片包的 `drivers.h` 有没有 **Thread HAL**（`ZL_THREAD_OK` /
    /// `ZL_THREAD_ROLE_*` 具名码与 `zl_thread_*` 声明）。
    ///
    /// **为什么与 `chip_zigbee` 分开**：Zigbee（ZBOSS）与 Thread（OpenThread）是
    /// **两条独立的协议栈**，跑在同一份 802.15.4 射频之上。一颗芯片可以有射频而两条栈
    /// 都没有（ESP32-C3），也可以只vendor其中一条 —— 合成一个开关会让"C6 上写 Thread"
    /// 看起来像"永远支持"，而真实情况要看芯片包的 `drivers.h` 声明了哪一份。
    pub chip_thread: bool,
    /// 真机档：芯片包的 `drivers.h` 有没有声明 `void zl_gpio_init_pin_od(uint8_t, uint8_t)`。
    ///
    /// 开漏输出是**电气形态**，不是"可选的优化"：1-Wire / DHT11/22 / 多器件单总线
    /// 写高必须释放（靠外部上拉拉高）。芯片包没有实现时，生成的 C 里 **`#error` 点名**
    /// —— 绝不静默退回推挽（推挽输出高、从机拉低 = 对灌电流）。
    pub chip_open_drain: bool,
    /// 真机档：芯片包的 `drivers.h` 有没有声明
    /// `void zl_uart_rx_init_pin(uint8_t, uint8_t, uint32_t)`（**逐字节接收**的支持钩子）。
    ///
    /// 语言层 `Uart.read()` 在真机档走哪条路，取决于这条能力：
    ///   · 有 ⇒ 程序**真的用** `read()` 时改调它：开 USART RX 中断，字节先进运行时的
    ///     128 B 环（`-DZL_HAS_UART_RX_RING=1`），`read()` 从环里取 ⇒ 连续流量不丢；
    ///   · 没有 ⇒ 保持**轮询**（行为与以前完全一样；可能丢字节，生成的 C 里有注释点名，
    ///     但不 `#error`：`read()` 本身是能用的，只是更快时才丢 —— 与"能力根本没有"不同）。
    ///
    /// 判据是**芯片包自己声明了没有**（`drivers.h` 里的名字），不是 cgen 猜的。
    pub chip_uart_rx: bool,
    /// 真机档的芯片包名（`#error` 与注释里点名用；没有芯片包时为 `None`）。
    pub chip_name: Option<String>,
    /// 芯片包的 **ADC 事实**（`[adc]` 段，见 [`AdcFacts`]）。
    ///
    /// `None` = 没有芯片包或芯片包没有 `[adc]` 段 ⇒ "这颗芯片没有 ADC 事实"，
    /// `Adc(resolution_bits = …)` / `continuous = true` 的声明级检查按"无事实"点名。
    /// 由 `zl build` 从 `zl_pkg::Chip.adc` 映射进来（cgen 不依赖 zl-pkg）。
    pub chip_adc: Option<AdcFacts>,
    /// 芯片包的 **PWM 驱动事实**（`[pwm]` 段，见 [`PwmFacts`]）。
    ///
    /// `None` = 没有芯片包或芯片包没有 `[pwm]` 段 ⇒ 写 `invert = true` 按"驱动未实现"点名
    /// （不是"晶片没有 PWM"）。由 `zl build` 从 `zl_pkg::Chip.pwm` 映射进来。
    pub chip_pwm: Option<PwmFacts>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            target: RtTarget::Host,
            ticks: 1000,
            irqs: Vec::new(),
            irq_numbers: Vec::new(),
            release: false,
            tests: false,
            clock: None,
            chip_registers: false,
            chip_delay_us: false,
            chip_us_now: false,
            chip_wifi: false,
            chip_bt: false,
            chip_ieee802154: false,
            chip_zigbee: false,
            chip_thread: false,
            chip_open_drain: false,
            chip_uart_rx: false,
            chip_name: None,
            chip_adc: None,
            chip_pwm: None,
        }
    }
}

/// 生成结果。
#[derive(Debug, Clone, Default)]
pub struct Emitted {
    /// C 源文件内容。
    pub source: String,
    /// 诊断（无法映射到运行时的构造）。
    pub diagnostics: Vec<Diagnostic>,
}

/// 生成 C 源文件。
pub fn emit(program: &Program, opts: &Options) -> Emitted {
    let mut g = Gen {
        out: String::new(),
        early: String::new(),
        pre_main: String::new(),
        main_buf: String::new(),
        stage: Stage::File,
        diags: Vec::new(),
        indent: 0,
        program,
        opts: opts.clone(),
        tmp_seq: 0,
        break_labels: Vec::new(),
        switch_depth: 0,
        cur_params: Vec::new(),
        cur_handles: std::collections::HashSet::new(),
    };
    g.run();
    Emitted {
        source: g.out,
        diagnostics: g.diags,
    }
}

/// 输出阶段：C 要求「先声明后使用」，而节拍主体在发射顺序上晚于 `int main`。
/// 于是把它先缓冲到 `pre_main`，最后按 `pre_main + main_buf` 拼接。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// 文件级（声明等）
    File,
    /// 需要排在 `int main` **之前**的定义（节拍主体、`step`）
    Pre,
    /// `int main` 及其之后
    Main,
    /// **函数定义之前**的前置声明（`step` / 节拍主体的原型）
    Early,
}

struct Gen<'a> {
    out: String,
    early: String,
    pre_main: String,
    main_buf: String,
    stage: Stage,
    diags: Vec<Diagnostic>,
    indent: usize,
    program: &'a Program,
    opts: Options,
    tmp_seq: usize,
    /// 每层循环一个 `break` 目标标签（**需要时才分配**：没有 `match` 夹在中间就还是普通 `break`）。
    ///
    /// 为什么需要：`match` 生成的是 C 的 `switch`，而 C 里 `break` 打断的是**switch**，
    /// 不是外层的循环。于是 `for { match x { A => { break } } }` 以前只跳出 match、
    /// 循环继续跑（静默算错，见 docs/15 S32 的回归）。`switch` 里的 `break` 改用 `goto`。
    break_labels: Vec<Option<String>>,
    /// 当前嵌套的 `switch`（`match`）深度：> 0 时 `break` 必须走 `goto`。
    switch_depth: usize,
    /// 当前正在发射的函数的**形参名**（用于区分"句柄形参"与"全局外设"）。
    ///
    /// 为什么需要：`Ty::Handle` 的形参在 C 侧是局部变量（`v_cs`），全局外设是枚举常量
    /// （`ZL_PERIPH_cs`）。以前只凭 MIR 的 `Periph.kind` 判断，而一个**全局**外设被当句柄
    /// 实参传给函数之后，MIR 会把后续对它的方法调用也标上 `kind` ⇒ 生成 `v_cs` 却没有这个
    /// 变量（C 报"use of undeclared identifier 'v_cs'"），或者把实参错发成 `ZL_PERIPH_cs`
    /// （把**声明的那个**脚当成形参传下去）。判据改成"这个名字是不是当前函数的形参"。
    cur_params: Vec<String>,
    /// 当前函数里**局部句柄变量**（`let x = pick()`）的名字：`handle_ref` 要发局部名
    /// （`v_x`）而不是全局枚举常量（`ZL_PERIPH_x` 根本不存在）。MIR 的 `Ty::Handle`
    /// 形参已由 `cur_params` 覆盖；这里补 `let` 绑定的那类（task-71）。
    cur_handles: std::collections::HashSet<String>,
}

impl<'a> Gen<'a> {
    /// IR 类型 → C 类型名（联合按表解析）。
    fn ty_name(&self, ty: Ty) -> String {
        match ty {
            Ty::Union(i) => self
                .program
                .union(i)
                .map(|u| u.name.clone())
                .unwrap_or_else(|| "zl_unknown".to_string()),
            // 记录名与联合一样：HIR 已按模块加前缀（跨包同名不冲突）
            Ty::Record(i) => self
                .program
                .records
                .get(i as usize)
                .map(|r| r.name.clone())
                .unwrap_or_else(|| "zl_unknown".to_string()),
            other => other.c_name().to_string(),
        }
    }

    // IR 里的名字已经是限定过的（含模块前缀），C 名直接拼即可

    /// C 声明（数组要用 `u8 name[N]` 的形式，不能只拼类型名）。
    fn declare(&self, ty: Ty, name: &str) -> String {
        match ty {
            Ty::Array(i) => match self.program.array(i) {
                Some(a) => format!("{} {name}[{}]", self.ty_name(a.elem), a.len),
                None => format!("u8 {name}[1]"),
            },
            other => format!("{} {name}", self.ty_name(other)),
        }
    }

    /// 数组类型的 C 类型名（用于复合字面量：`(u8[3]){...}`）。
    fn array_c_type(&self, ty: Ty) -> String {
        match ty {
            Ty::Array(i) => match self.program.array(i) {
                Some(a) => format!("{}[{}]", self.ty_name(a.elem), a.len),
                None => "u8[1]".to_string(),
            },
            other => self.ty_name(other),
        }
    }

    /// 变体常量名：`Phase_Red`。
    fn variant_const(&self, ty: Ty, variant: u16) -> String {
        match self.program.union_of(ty, variant) {
            Some((u, v)) => format!("{}_{}", u, v),
            None => "0".to_string(),
        }
    }

    /// 顶格写一行（预处理器指令用：C 里 `#` 前允许空白，但与文件其余部分保持一致）。
    fn line0(&mut self, s: &str) {
        let saved = self.indent;
        self.indent = 0;
        self.line(s);
        self.indent = saved;
    }

    fn line(&mut self, s: &str) {
        let sink = match self.stage {
            Stage::File => &mut self.out,
            Stage::Early => &mut self.early,
            Stage::Pre => &mut self.pre_main,
            Stage::Main => &mut self.main_buf,
        };
        for _ in 0..self.indent {
            sink.push_str("  ");
        }
        sink.push_str(s);
        sink.push('\n');
    }

    /// 收尾：按 C 要求的顺序拼接（节拍主体 → main）。
    fn flush_stages(&mut self) {
        if !self.pre_main.is_empty() {
            self.out.push_str(&self.pre_main);
            self.out.push('\n');
        }
        self.out.push_str(&self.main_buf);
    }

    fn blank(&mut self) {
        self.out.push('\n');
    }

    fn run(&mut self) {
        // **先做声明级配置校验**（在发射任何代码之前）：配置写在 `periph` 声明上、
        // 与"有没有调用方法"无关；只在调用点查会漏掉"声明了却没用"的静默忽略。
        self.check_periph_config();
        self.line("/* 由 `zl build` 生成 —— 请勿手工编辑 */");
        self.line("#include \"zl_rt.h\"");
        if self.opts.target == RtTarget::Host {
            // 宿主档要打印观测摘要；真机档没有 stdio
            self.line("#include <stdio.h>");
        } else if self.opts.chip_registers {
            // 真机档接芯片包寄存器层（`-I` 指向芯片包目录）
            self.line("#include \"drivers.h\"");
        }
        // 注意：时钟宏由 `zl build` 通过 `-D` 注入**所有**目标源文件
        // （运行时是独立编译单元，写在 main.c 里它看不到 → 时钟代码会被条件编译掉）
        self.blank();
        if self.opts.target != RtTarget::Host {
            self.emit_delay_glue();
            self.emit_wifi_contract();
            self.emit_radio_contract();
        } else {
            self.emit_host_wifi_stubs();
            self.emit_host_radio_stubs();
        }
        self.emit_str_buf_prelude();
        self.emit_strings();
        // 记录 typedef 必须排在**引用它的联合**前面：只有"联合载荷是记录"时才提前发
        // （`CanFrame | Empty`，task-111）——既有程序（联合载荷都是标量）保持原顺序，
        // 产物逐字节不变。
        let unions_need_records = self.program.unions.iter().any(|u| {
            u.variants
                .iter()
                .any(|v| v.payload.is_some_and(|t| matches!(t, Ty::Record(_))))
        });
        if unions_need_records {
            self.emit_records();
            self.emit_unions();
            self.emit_consts();
        } else {
            self.emit_unions();
            self.emit_consts();
            self.emit_records();
        }
        self.emit_periphs();
        self.emit_state();
        self.emit_irqs();
        self.emit_stalls();
        self.emit_events();
        self.emit_invariants();
        if self.opts.target != RtTarget::Host {
            // 引脚描述符与 GPIO 钩子要在 zl_main 之前定义
            self.emit_pin_table();
        }
        if self.opts.target == RtTarget::Host {
            self.emit_state_dump();
        }
        self.emit_fns();
        self.emit_tasks();
        self.emit_main();
    }

    /// 联合类型 → tag + payload 的 struct，变体 → 复合字面量宏。
    /// `str` / `Buf` 的 C 侧表示与辅助函数（**语言内建**，不是运行时库的一部分）。
    ///
    /// 为什么写在生成的 C 里而不是 `zl_rt.h`：`str` 的值语义（不可变 UTF-8 + 显式长度）
    /// 是**编译器**的事，运行时不该知道"什么是字符串"；而且这些辅助全是 `static inline`，
    /// 不用它们的固件一个字节都不会多（链接期直接消失）。
    fn emit_str_buf_prelude(&mut self) {
        self.line("/* ── str / Buf：语言内建的字符串视图与固定缓冲 ── */");
        self.line("typedef struct { const u8 *p; u32 n; } zl_str;");
        self.line("typedef struct { u8 d[128]; u16 n; } zl_buf;");
        self.line("static inline zl_str zl_str_view(const u8 *p, u32 n) { zl_str s; s.p = p; s.n = n; return s; }");
        self.line("static inline u32 zl_str_len(zl_str s) { return s.n; }");
        self.line("static inline bool zl_str_eq(zl_str a, zl_str b) {");
        self.indent += 1;
        self.line("if (a.n != b.n) return false;");
        self.line("for (u32 i = 0; i < a.n; i++) if (a.p[i] != b.p[i]) return false;");
        self.line("return true;");
        self.indent -= 1;
        self.line("}");
        self.line("static inline bool zl_str_has_prefix(zl_str s, zl_str p) {");
        self.indent += 1;
        self.line("if (p.n > s.n) return false;");
        self.line("for (u32 i = 0; i < p.n; i++) if (s.p[i] != p.p[i]) return false;");
        self.line("return true;");
        self.indent -= 1;
        self.line("}");
        self.line("static inline zl_buf zl_buf_zero(void) { zl_buf b; b.n = 0; for (u32 i = 0; i < (u32)sizeof b.d; i++) b.d[i] = 0; return b; }");
        self.line("static inline bool zl_buf_write_bytes(zl_buf *b, const u8 *p, u32 n) {");
        self.indent += 1;
        self.line("if (n > (u32)sizeof b->d - (u32)b->n) return false; /* 有界：装不下就一个字节都不写 */");
        self.line("for (u32 i = 0; i < n; i++) b->d[(u32)b->n + i] = p[i];");
        self.line("b->n = (u16)((u32)b->n + n);");
        self.line("return true;");
        self.indent -= 1;
        self.line("}");
        self.line("static inline bool zl_buf_write_u8(zl_buf *b, u32 v) {");
        self.indent += 1;
        self.line("u8 c = (u8)(v & 0xFFu);");
        self.line("return zl_buf_write_bytes(b, &c, 1u);");
        self.indent -= 1;
        self.line("}");
        self.line("static inline bool zl_buf_write_u32(zl_buf *b, u32 v) {");
        self.indent += 1;
        self.line("u8 tmp[10]; u32 n = 0;");
        self.line("do { tmp[n++] = (u8)(48u + (v % 10u)); v /= 10u; } while (v != 0u);");
        self.line("if (n > (u32)sizeof b->d - (u32)b->n) return false;");
        self.line("for (u32 i = 0; i < n; i++) b->d[(u32)b->n + i] = tmp[n - 1u - i];");
        self.line("b->n = (u16)((u32)b->n + n);");
        self.line("return true;");
        self.indent -= 1;
        self.line("}");
        self.line("static inline bool zl_buf_write_i32(zl_buf *b, i32 v) {");
        self.indent += 1;
        self.line("if (v < 0) { if (!zl_buf_write_u8(b, 45u)) return false; return zl_buf_write_u32(b, 0u - (u32)v); }");
        self.line("return zl_buf_write_u32(b, (u32)v);");
        self.indent -= 1;
        self.line("}");
        self.line("static inline bool zl_buf_write_hex(zl_buf *b, u32 v, u32 digits) {");
        self.indent += 1;
        self.line(
            "if (digits == 0u || digits > 8u) return false; /* 位数非法：点名式失败，不猜 */",
        );
        self.line("if (digits > (u32)sizeof b->d - (u32)b->n) return false;");
        self.line("for (u32 i = 0; i < digits; i++) {");
        self.indent += 1;
        self.line("u32 shift = (digits - 1u - i) * 4u;");
        self.line("u32 d = (v >> shift) & 0xFu;");
        self.line("b->d[(u32)b->n + i] = (u8)(d < 10u ? (48u + d) : (87u + d));");
        self.indent -= 1;
        self.line("}");
        self.line("b->n = (u16)((u32)b->n + digits);");
        self.line("return true;");
        self.indent -= 1;
        self.line("}");
        self.blank();
    }

    /// 编译期字符串常量 → `.rodata` 里的静态字节数组（`Expr::StrLit` 指向它）。
    ///
    /// 逐字节写成**十进制**：不经过 C 的转义（`\x` 贪婪、`\0` 会被续写吃掉），
    /// 也就没有"源码转义二次解释"的空间。空串声明成 1 字节（C 不允许 0 长数组），
    /// 长度由视图的 `n` 给出（**不是** `sizeof`）。
    fn emit_strings(&mut self) {
        if self.program.strings.is_empty() {
            return;
        }
        self.line("/* ── 字符串常量（.rodata；长度在视图里，不靠 NUL） ── */");
        let strings = self.program.strings.clone();
        for (i, bytes) in strings.iter().enumerate() {
            let lits: Vec<String> = bytes.iter().map(|b| b.to_string()).collect();
            if lits.is_empty() {
                self.line(&format!(
                    "static const u8 ZL_STR_LIT_{i}[1] = {{0}}; /* 0 字节 */"
                ));
                continue;
            }
            self.line(&format!(
                "static const u8 ZL_STR_LIT_{i}[{}] = {{ /* {} 字节 */",
                bytes.len(),
                bytes.len()
            ));
            self.indent += 1;
            for chunk in lits.chunks(12) {
                self.line(&format!("{},", chunk.join(", ")));
            }
            self.indent -= 1;
            self.line("};");
        }
        self.blank();
    }

    fn emit_unions(&mut self) {
        if self.program.unions.is_empty() {
            return;
        }
        // 只有"载荷含记录"的联合才会生成 `memcmp`/`memcpy`（记录是结构体，不能直接比较/
        // 从 u64 载荷赋值）⇒ 仅在这种情况下补 `<string.h>`，**不让既有程序多一个头文件**。
        let needs_mem = self.program.unions.iter().any(|u| {
            u.variants
                .iter()
                .any(|v| v.payload.is_some_and(|t| matches!(t, Ty::Record(_))))
        });
        if needs_mem {
            self.line("#include <string.h>");
            self.blank();
        }
        self.line("/* ── 联合类型（tagged union） ── */");
        let unions = self.program.unions.clone();
        for u in &unions {
            let payload: Vec<&zl_mir::VariantDef> =
                u.variants.iter().filter(|v| v.payload.is_some()).collect();
            if payload.is_empty() {
                self.line(&format!("typedef struct {{ u8 tag; }} {};", u.name));
            } else {
                self.line("typedef struct {");
                self.indent += 1;
                self.line("u8 tag;");
                self.line("union {");
                self.indent += 1;
                for v in &payload {
                    let t = self.ty_name(v.payload.expect("payload"));
                    self.line(&format!("{t} {};", v.name));
                }
                self.indent -= 1;
                self.line("} payload;");
                self.indent -= 1;
                self.line(&format!("}} {};", u.name));
            }
            for (i, v) in u.variants.iter().enumerate() {
                match v.payload {
                    Some(t) => {
                        let t = self.ty_name(t);
                        self.line(&format!(
                            "#define {}_{}(v) (({}){{ .tag = {}, .payload.{} = (v) }})",
                            u.name, v.name, u.name, i, v.name
                        ));
                        let _ = t;
                    }
                    None => {
                        self.line(&format!(
                            "#define {}_{} (({}){{ .tag = {} }})",
                            u.name, v.name, u.name, i
                        ));
                    }
                }
            }
            // 相等：先比判别式，再比载荷
            self.line(&format!(
                "static inline bool {}_eq({} a, {} b) {{",
                u.name, u.name, u.name
            ));
            self.indent += 1;
            self.line("if (a.tag != b.tag) return false;");
            if payload.is_empty() {
                self.line("return true;");
            } else {
                self.line("switch (a.tag) {");
                self.indent += 1;
                for (i, v) in u.variants.iter().enumerate() {
                    if let Some(t) = v.payload {
                        if matches!(t, Ty::Record(_)) {
                            // 记录载荷（`Frame`）是结构体，不能 `==`：逐字节比（宿主侧构造时
                            // 会先把帧结构清零 ⇒ 填充字节也是确定的；见 `zl_rt_host.c` 的约定）。
                            let cn = self.ty_name(t);
                            self.line(&format!(
                                "case {i}: return memcmp(&a.payload.{}, &b.payload.{}, sizeof({})) == 0;",
                                v.name, v.name, cn
                            ));
                        } else {
                            self.line(&format!(
                                "case {i}: return a.payload.{} == b.payload.{};",
                                v.name, v.name
                            ));
                        }
                    }
                }
                self.line("default: return true;");
                self.indent -= 1;
                self.line("}");
            }
            self.indent -= 1;
            self.line("}");
            // 从运行时的 zl_any 适配（外设返回"类型由上下文决定"的值）
            self.line(&format!(
                "static inline {} {}_from_zl_any(zl_any a) {{",
                u.name, u.name
            ));
            self.indent += 1;
            self.line(&format!("{} r;", u.name));
            self.line("r.tag = a.tag;");
            if !payload.is_empty() {
                self.line("switch (a.tag) {");
                self.indent += 1;
                for (i, v) in u.variants.iter().enumerate() {
                    if let Some(pty) = v.payload {
                        let is_record = matches!(pty, Ty::Record(_));
                        let t = self.ty_name(pty);
                        if is_record {
                            // 记录载荷：运行时在 `zl_any.payload` 里放**指向帧结构的指针**
                            // （见 `zl_rt.h` 的 `zl_can_recv` 契约）。按 sizeof 拷进来，
                            // 不依赖指针类型的别名规则；运行时保证结构已清零。
                            self.line(&format!(
                                "case {i}: memcpy(&r.payload.{}, (const void *)(uintptr_t)a.payload, sizeof({})); break;",
                                v.name, t
                            ));
                        } else {
                            self.line(&format!(
                                "case {i}: r.payload.{} = ({})a.payload; break;",
                                v.name, t
                            ));
                        }
                    }
                }
                self.line("default: break;");
                self.indent -= 1;
                self.line("}");
            }
            self.line("return r;");
            self.indent -= 1;
            self.line("}");
            self.blank();
        }
    }

    fn emit_consts(&mut self) {
        if self.program.consts.is_empty() {
            return;
        }
        self.line("/* ── 常量 ── */");
        let consts = self.program.consts.clone();
        for c in &consts {
            // 标量常量：`#define`（与以前逐字一致，不改变既有产物）。
            if let Some(v) = c.value.scalar() {
                let lit = v.c_lit(c.ty);
                self.line(&format!("#define {} ({})", const_name(&c.name), lit));
                continue;
            }
            // **数组常量**：`static const <elem> NAME[N] = { … };`
            //
            // 为什么是文件作用域的 `static const` 而不是宏：宏没有"数组"这个值形态
            // （`#define X {1,2,3}` 在表达式里非法）。`const` 让编译器把它放进
            // **`.rodata`** —— 这正是"字库不占 RAM"的要求，也是真机档能拿
            // `llvm-objdump -s -j .rodata` 直接找到那串字节的原因。
            let Some(elems) = c.value.elems() else {
                // 记录/变体常量（P1b 起就不允许出现在 `const` 里；HIR/MIR 已报错）
                continue;
            };
            let Ty::Array(idx) = c.ty else {
                continue;
            };
            let Some(def) = self.program.array(idx) else {
                continue;
            };
            let elem_c = self.ty_name(def.elem);
            let name = const_name(&c.name);
            self.line(&format!(
                "static const {} {}[{}] = {{ /* {} 字节 */",
                elem_c,
                name,
                def.len,
                elems.len()
            ));
            self.indent += 1;
            let lits: Vec<String> = elems
                .iter()
                .map(|e| match e.scalar() {
                    Some(v) => v.c_lit(def.elem),
                    None => "0".to_string(),
                })
                .collect();
            // 每行 8 个：475 字节的字库排成 60 行（逐字节对照手册时行号好数）
            for chunk in lits.chunks(8) {
                self.line(&format!("{},", chunk.join(", ")));
            }
            self.indent -= 1;
            self.line("};");
        }
        self.blank();
    }

    /// 记录类型 → C 结构体（字段按声明序、自然对齐，与 spec/type-system.md §5 一致）。
    ///
    /// **输出顺序按依赖拓扑排序**：记录可能按值嵌套（`Out` 有字段 `In`），
    /// 而 C 要求内层结构体先定义——按声明序输出会得到
    /// `unknown type name 'In'`（真实踩过：嵌套记录一直"不可用"，
    /// 根因不在初值，而在这里）。
    fn emit_records(&mut self) {
        if self.program.records.is_empty() {
            return;
        }
        self.line("/* ── 记录类型（按依赖排序：内层在前） ── */");
        let records = self.program.records.clone();
        let order = record_order(&records);
        for idx in order {
            let r = &records[idx];
            self.line("typedef struct {");
            self.indent += 1;
            for (fname, fty) in &r.fields {
                let d = self.declare(*fty, fname);
                self.line(&format!("{d};"));
            }
            self.indent -= 1;
            self.line(&format!("}} {};", record_name(&r.name)));
            self.blank();
        }
    }

    /// **声明级配置校验**：把 `Periph` 上 C 后端**没有出处/能力**的配置变成 `E8002` 点名。
    ///
    /// 背景：`zl-mir` 的 `Periph` 带五个"配置字段"——ADC 的 `resolution_bits`/`continuous`、
    /// PWM 的 `invert`/`complementary`/`dead_time_ns`（见 `crates/zl-mir/src/ir.rs`）。
    /// Xtensa 后端已经消费/点名，而 **C 后端以前完全不读它们** ⇒ 走 C 后端的目标（STM32 /
    /// GD32 / RP2040 / CH32 / ESP32-C3 以及所有 `--cc clang` 的板）**写了配置却没有任何提示**，
    /// 这是"静默忽略"，比拒绝更糟。本函数在发射任何代码之前检查，**绝不静默丢弃**。
    ///
    /// 为什么本轮只点名、不实现（"没有出处不写"）：
    /// * C 后端的 ADC/PWM 落到芯片包的 `zl_adc_init_pin` / `zl_adc_read_pin` /
    ///   `zl_pwm_init_pin` / `zl_pwm_write_pin`——这些接口**只有引脚、频率、百分比参数**，
    ///   没有位宽/连续/极性/互补/死区参数；
    /// * `packages/chip/*/chip.toml` 里**没有任何一条** ADC 位宽/连续转换、PWM 极性/互补/死区
    ///   事实（全仓 `grep` 为 0 条）；PWM 侧只有 STM32 的 `registers.c` 注释提到 `CCER.CCxP`
    ///   极性位（SVD 出处），但**驱动接口没有暴露它**，其它芯片（RP2040/RP2350/CH32V003/
    ///   ESP32-C3）的 PWM 实现里也没有逐颗取证的极性/死区能力。
    ///   ⇒ 硬接就是"编得过、真机行为不知道"，所以本轮**只点名**；要真支持需先扩展
    ///   `packages/chip/**` 的驱动接口并逐颗取证（跨 crate 改动，需另开任务）。
    ///
    /// **默认值不产生任何诊断、也不改生成物**：不写 = `None`、显式 `false` = `Some(false)`
    /// 都走原来的代码路径（`continuous`/`invert`/`complementary` 的 `false` 与"没写"同义）。
    fn check_periph_config(&mut self) {
        let periphs = self.program.periphs.clone();
        for p in &periphs {
            let Some(kind) = zl_spec::kind_of_path(&p.kind) else {
                continue;
            };
            match kind.family {
                // **`PwmPair`（互补对，决策 6 的 B 路线）**：C 后端**没有**高级定时器的
                // 互补/死区驱动接口（`packages/chip/**` 里没有 `zl_pwm_pair_*`，也没有
                // 每颗芯片的死区能力事实）⇒ 声明级 `E8002` 点名，**不假装实现**。
                // Xtensa/ESP32-S3 走自己的 MCPWM 后端（TRM 第 36 章）。
                // **`PwmCapture`（MCPWM 硬件捕获，task-98）**：C 后端没有捕获驱动接口与芯片
                // 事实 ⇒ 声明级 `E8002` 点名（与 `PwmPair` 同一条路线：Xtensa 走 MCPWM 捕获
                // 子模块，TRM §36.3.4 p.1359-1361）。
                "PwmCapture" => {
                    self.diags.push(Diagnostic::new("E8002").arg(
                        "what",
                        format!(
                            "C 后端的 `PwmCapture`（MCPWM 硬件捕获：外设 `{}`）：C 侧没有捕获\
                             驱动接口/芯片事实 ⇒ 本后端拒绝生成（不假装实现）；请用 \
                             Xtensa/ESP32-S3 后端（MCPWM 捕获子模块，task-98）",
                            p.name
                        ),
                    ));
                }
                "PwmPair" => {
                    // **宿主档（task-164）**：C 后端对 `PwmPair` 做**宿主假模型**——
                    // `zl_pwm_pair_*` 只在宿主档的 `zl_rt_host.c` 里定义（记录 last/enabled/
                    // tripped/raw + trace），**不假装输出波形、不假装有互补/死区硬件**
                    //（真板未验证 ✗）。真机档仍然**声明级 E8002 点名**：C 侧没有互补通道/
                    // 硬件死区的驱动接口与芯片事实（`docs/05 §3.2`）。
                    if self.opts.target != RtTarget::Host {
                        let chip = self
                            .opts
                            .chip_name
                            .clone()
                            .unwrap_or_else(|| "（未绑定芯片包）".to_string());
                        self.diags.push(Diagnostic::new("E8002").arg(
                            "what",
                            format!(
                                "C 后端的 `PwmPair`（互补对：外设 `{}`，真机档）：C 后端目前的 PWM \
                                 驱动接口只有「引脚 + 频率 + 百分比」（`zl_pwm_init_pin`/\
                                 `zl_pwm_write_pin`），**没有互补通道/硬件死区**的接口与芯片事实\
                                 （`docs/05 §3.2`：互补输出与死区只有高级定时器支持）；芯片 `{chip}` \
                                 没有取证过该能力 ⇒ **真机档**拒绝生成（不静默当单路 PWM）——\
                                 宿主档可用假模型（`zl_pwm_pair_*`，task-164，trace 可断言）跑业务代码；\
                                 真机请用 Xtensa/ESP32-S3 后端（MCPWM），或补齐芯片高级定时器\
                                 互补/死区事实后再接",
                                p.name
                            ),
                        ));
                    }
                }
                "AnalogIn" => {
                    // 芯片 **ADC 事实**（`chip.toml` 的 `[adc]` 段，由 `zl build` 从
                    // `zl_pkg::ChipAdc` 映射进 `Options::chip_adc`）分两组键：
                    //   · **硬件事实**：`resolution_bits` / `raw_align` / `continuous`；
                    //   · **驱动能力**：`resolution_driver` / `continuous_driver`
                    //     （task-47：芯片包 `registers.c` 里真的实现了 `zl_adc_*_ex`）。
                    // 生成规则（写配置才走扩展路径；不写保持老调用 ⇒ 产物逐字节不变）：
                    //   · `continuous = true` ⇒ 要求 `continuous_driver == Some(true)`；
                    //   · `resolution_bits = N` ⇒ 要求 `resolution_driver == Some(true)`；
                    //     硬件位数事实存在时再校验 `N <= 硬件位数`（`N < 硬件位数` 合法：
                    //     驱动取高位、不缩放）；**硬件位数事实缺键**（STM32F103：vendor 只有
                    //     SVD、没有数据手册页号）时按 Lead 决定**放行** —— 编译期不猜 hw
                    //     位宽，交给驱动 `N > 硬件位数 ⇒ zl_panic` 兜底；
                    //   · 驱动键缺/false ⇒ `E8002` 点名"驱动未实现"，绝不静默忽略。
                    let chip = self
                        .opts
                        .chip_name
                        .clone()
                        .unwrap_or_else(|| "（未绑定芯片包）".to_string());
                    let facts = self.opts.chip_adc.clone();
                    if p.continuous == Some(true) {
                        let driver = facts.as_ref().and_then(|f| f.continuous_driver);
                        if driver != Some(true) {
                            let reason = match facts.as_ref() {
                                None => format!(
                                    "芯片包 `{chip}` **没有 `[adc]` 段**（没有 ADC 事实）\
                                     ⇒ 无法确认该芯片驱动是否实现连续转换（不用默认值猜）"
                                ),
                                Some(f) => {
                                    let hw = match f.continuous {
                                        Some(true) => {
                                            "硬件支持连续转换（`[adc].continuous = true`）"
                                        }
                                        Some(false) => {
                                            "硬件本身不支持连续转换（`[adc].continuous = false`）"
                                        }
                                        None => "硬件的连续转换能力未取证（缺 `[adc].continuous`）",
                                    };
                                    let drv = match f.continuous_driver {
                                        Some(false) => {
                                            "`[adc].continuous_driver = false`：芯片包驱动**没有实现**连续模式"
                                        }
                                        _ => {
                                            "缺 `[adc].continuous_driver` 键：无法确认芯片包驱动实现了连续模式"
                                        }
                                    };
                                    format!(
                                        "{hw}；但{drv} —— 芯片包的 `zl_adc_init_pin_ex` / \
                                         `zl_adc_read_pin_ex` 未提供连续转换能力"
                                    )
                                }
                            };
                            self.diags.push(Diagnostic::new("E8002").arg(
                                "what",
                                format!(
                                    "外设 `{}` 的 `continuous = true`：{reason}；\
                                     去掉该配置（或写 `continuous = false`）就是单次读",
                                    p.name
                                ),
                            ));
                        }
                    }
                    if let Some(n) = p.resolution_bits {
                        let reason = match facts.as_ref() {
                            None => Some(format!(
                                "芯片包 `{chip}` **没有 `[adc]` 段**（这颗芯片没有 ADC 事实）\
                                 ⇒ 无法配置分辨率（不用默认值猜）"
                            )),
                            Some(f) => match f.resolution_driver {
                                Some(true) => {
                                    if n > 255 {
                                        Some(format!(
                                            "用户写的 {n} 超出 C 侧 `zl_adc_read_pin_ex` 的 \
                                             `u8` 参数范围（1..=255）"
                                        ))
                                    } else {
                                        match f.resolution_bits {
                                            Some(hw) if n > hw => Some(format!(
                                                "用户写的 {n} **超过硬件位数**（芯片 `{chip}` 的 \
                                                 `[adc].resolution_bits = {hw}`；出处见 chip.toml \
                                                 的 `[adc]` 键注释与 SOURCE 的「ADC 事实」节）"
                                            )),
                                            _ => None,
                                        }
                                    }
                                }
                                _ => {
                                    let hw = match f.resolution_bits {
                                        Some(hw) => {
                                            format!("（硬件事实 `[adc].resolution_bits = {hw}`）")
                                        }
                                        None => String::new(),
                                    };
                                    Some(format!(
                                        "芯片 `{chip}` 的 ADC 驱动**没有实现可配分辨率**\
                                         （`[adc].resolution_driver` 缺/`false`）{hw} ⇒ 无法把 \
                                         分辨率配置下发到硬件（不假装配置）"
                                    ))
                                }
                            },
                        };
                        if let Some(reason) = reason {
                            self.diags.push(Diagnostic::new("E8002").arg(
                                "what",
                                format!(
                                    "外设 `{}` 的 `resolution_bits = {n}`：{reason}；\
                                     去掉该配置就是芯片硬件满分辨率",
                                    p.name
                                ),
                            ));
                        }
                    }
                }
                "Pwm" => {
                    // 输出极性 `invert`（task-53）：**驱动实现 ⇒ 生成 `_ex`；未实现 ⇒ `E8002` 点名**。
                    // 芯片事实来自 `chip.toml` 的 `[pwm]` 段（`zl_pkg::ChipPwm` → `Options::chip_pwm`），
                    // 分两组键：`invert_hw`（硬件有没有极性控制）与 `invert_driver`
                    // （本包驱动做没做 `zl_pwm_init_pin_ex`）。只有 `invert_driver == Some(true)`
                    // 才生成扩展调用；缺键/false ⇒ 点名（**不许静默降级**）。
                    // `invert = false`（显式）与"没写"语义相同 ⇒ 不产生诊断、生成物不变（走老接口）。
                    if p.invert == Some(true) {
                        let chip = self
                            .opts
                            .chip_name
                            .clone()
                            .unwrap_or_else(|| "（未绑定芯片包）".to_string());
                        let facts = self.opts.chip_pwm.clone();
                        let driver = facts.as_ref().and_then(|f| f.invert_driver);
                        if driver != Some(true) {
                            let reason = match facts.as_ref() {
                                None => format!(
                                    "芯片包 `{chip}` **没有 `[pwm]` 段**（没有 PWM 驱动事实）\
                                     ⇒ 无法确认该芯片驱动是否实现输出极性（不用默认值猜）"
                                ),
                                Some(f) => {
                                    let hw = match f.invert_hw {
                                        Some(true) => "硬件有输出极性控制",
                                        Some(false) => "硬件本身没有输出极性控制",
                                        None => "硬件是否有输出极性控制未取证",
                                    };
                                    let drv = match f.invert_driver {
                                        Some(false) => {
                                            "`[pwm].invert_driver = false`：芯片包驱动**没有实现**输出极性"
                                        }
                                        _ => {
                                            "缺 `[pwm].invert_driver` 键：无法确认芯片包驱动实现了输出极性"
                                        }
                                    };
                                    format!(
                                        "{hw}；但{drv} —— 芯片包没有提供 \
                                         `zl_pwm_init_pin_ex(port, bit, hz, invert)`"
                                    )
                                }
                            };
                            self.diags.push(Diagnostic::new("E8002").arg(
                                "what",
                                format!(
                                    "外设 `{}` 的 `invert = true`：{reason}；\
                                     去掉该配置就是正常极性（高电平有效）",
                                    p.name
                                ),
                            ));
                        }
                    }
                    if p.complementary == Some(true) {
                        self.diags.push(Diagnostic::new("E8002").arg(
                            "what",
                            format!(
                                "外设 `{}` 的 `complementary = true`：互补 PWM 需要**两路反相输出 + \
                                 死区**；C 侧芯片驱动没有互补通道/死区寄存器抽象（`zl_pwm_init_pin`/\
                                 `zl_pwm_write_pin` 只有单路），也没有逐颗取证 ⇒ 未实现 ✗\
                                 （不静默当单路输出）",
                                p.name
                            ),
                        ));
                    }
                    if let Some(ns) = p.dead_time_ns {
                        self.diags.push(Diagnostic::new("E8002").arg(
                            "what",
                            format!(
                                "外设 `{}` 的 `dead_time_ns = {ns}`：死区时间只对**互补输出**有意义，\
                                 而 C 后端的互补输出本轮未做 ✗（见上一条）；\
                                 写了却不生效比拒绝更糟 ⇒ 点名（不静默丢弃）",
                                p.name
                            ),
                        ));
                    }
                }
                // **`Can` 族**（task-78，方案 B）：语言层已有种类，但 **C 端没有任何芯片包
                // 提供 CAN 驱动**（全仓 `zl_can_*` 只有寄存器结构体名）。所以：
                //   · 宿主档 + `bind bus = FakeCan()` ⇒ 走替身（`zl_fake_can`），可真跑；
                //   · **真机档声明 `Can` ⇒ 编译期 E8002 点名**（不留到链接期 undefined symbol，
                //     也不假装生成调用）。
                // 宿主档不报（FakeCan 就是宿主模型）；真机档**一律** E8002。
                // **`Gpio.Exti` 的边沿极性**（task-140）：C 后端的事件是 main 上下文
                // **轮询**（`zl_gpio_poll_edge`，spec/stdlib.json 的 poll 模板），它只回答
                // "这一拍有没有边沿"——**没有极性参数**，所以 `edge = 1`（上升）/`2`（下降）
                // 无法在轮询里表达。→ 声明级 `E8002` 点名（**不静默忽略**）：要么用
                // `edge = 3`（任意变化，缺省，行为与旧写法一致），要么换 AVR 后端
                //（真 ISR，`EICRA.ISC01:0`：1→11 / 2→10 / 3→01，数据手册 §12.2.1 p.54）。
                // `edge` 写在非 `Gpio.Exti` 的 `Gpio.*` 上同样点名（没有边沿中断语义）。
                "Gpio" => {
                    if let Some(edge) = self.program.exti_edge.get(&p.name).copied() {
                        match (p.kind.as_str(), edge) {
                            ("Gpio.Exti", 3) => {}
                            // **宿主档支持极性**（task-156）：生成
                            // `zl_gpio_poll_edge_polarity(h, edge)`（假 GPIO 按"上一拍电平"判断
                            // 上升/下降）。旧函数保持不动 ⇒ `edge=3`/缺省程序产物逐字节不变。
                            // **真机档仍点名**：芯片契约的边沿轮询 `zl_gpio_poll_edge(h)` 没有
                            // 极性参数，也没有逐芯片边沿寄存器事实 ⇒ 不假装可用。
                            ("Gpio.Exti", 1 | 2) if self.opts.target == RtTarget::Host => {}
                            ("Gpio.Exti", 1 | 2) => self.diags.push(Diagnostic::new("E8002").arg(
                                "what",
                                format!(
                                    "C 后端的 `Gpio.Exti(edge = {edge})`（外设 `{}`）的**真机档**：芯片契约的边沿轮询                                      `zl_gpio_poll_edge(h)` 没有极性参数，也没有逐芯片的边沿极性寄存器事实                                     ⇒ `edge = 1/2` 无法表达（宿主档已支持；真机档用 `edge=3` 或换 AVR                                      INT0/PD2 真 ISR：`EICRA.ISC01:0` 1→11 / 2→10 / 3→01）",
                                    p.name
                                ),
                            )),
                            ("Gpio.Exti", n) => self.diags.push(Diagnostic::new("E8002").arg(
                                "what",
                                format!(
                                    "C 后端的 `Gpio.Exti(edge = {n})`（外设 `{}`）：只支持                                      1 上升 / 2 下降 / 3 任意（缺省 3）",
                                    p.name
                                ),
                            )),
                            (other, _) => self.diags.push(Diagnostic::new("E8002").arg(
                                "what",
                                format!(
                                    "C 后端外设 `{}` 的 `edge` 配置（种类 `{other}`）：`edge` 只对                                      `Gpio.Exti` 有意义（`Gpio.Input`/`Gpio.Output` 没有边沿中断语义）                                     ⇒ 拒绝生成（不静默忽略）",
                                    p.name
                                ),
                            )),
                        }
                    }
                }
                "Can" if self.opts.target != RtTarget::Host => {
                    let d = Diagnostic::new("E8002").arg(
                        "what",
                        format!(
                            "外设 `{}` 的 `Can` 族：C 端**没有芯片 CAN 驱动** \
                             （`zl_can_send/recv_*` 在 `packages/chip/**/drivers.h` 里不存在，\
                             只有个别芯片的寄存器结构体名）⇒ 真机档未实现 ✗；\
                             宿主测试请用 `bind {} = FakeCan()`，要上板先做该芯片包的 CAN 驱动",
                            p.name, p.name
                        ),
                    );
                    self.diags.push(d);
                }
                _ => {}
            }
        }
    }

    fn emit_periphs(&mut self) {
        if self.program.periphs.is_empty() {
            return;
        }
        self.line("/* ── 外设句柄 ── */");
        self.line("enum {");
        self.indent += 1;
        let periphs = self.program.periphs.clone();
        for (i, p) in periphs.iter().enumerate() {
            self.line(&format!(
                "{} = {}, /* {} */",
                periph_name(&p.name),
                i,
                p.kind
            ));
        }
        self.indent -= 1;
        self.line("};");
        self.blank();
    }

    fn emit_state(&mut self) {
        if self.program.state.is_empty() {
            return;
        }
        self.line("/* ── 状态 ── */");
        self.line("static struct {");
        self.indent += 1;
        let state = self.program.state.clone();
        for f in &state {
            let d = self.declare(f.ty, &f.name);
            self.line(&format!("{d};"));
        }
        self.indent -= 1;
        let inits: Vec<String> = state
            .iter()
            .map(|f| {
                let v = self.init_lit(f.ty, &f.init);
                format!(".{} = {}", f.name, v)
            })
            .collect();
        self.line(&format!("}} zl_state = {{ {} }};", inits.join(", ")));
        self.blank();
    }

    /// 把一个状态初值渲染成 C 初始化器（递归：记录套记录、数组套元素都要对）。
    ///
    /// 以前这里对嵌套记录只发 `{0}` 占位，数组只支持标量 0 ——
    /// 结果"嵌套记录初值"和"数组字面量初值"都被后端拒绝。
    fn init_lit(&self, ty: Ty, init: &Init) -> String {
        match init {
            // 数组/Buf 的标量初值只能是 0（HIR 保证）→ C 的零填充
            Init::Scalar(_) if ty.is_array() || ty == Ty::Buf => "{0}".to_string(),
            Init::Scalar(c) => c.c_lit(ty),
            Init::Variant(i) => self.variant_const(ty, *i),
            Init::RecordLit(inits) => {
                let field_tys: Vec<Ty> = match ty {
                    Ty::Record(i) => self
                        .program
                        .records
                        .get(i as usize)
                        .map(|r| r.fields.iter().map(|(_, t)| *t).collect())
                        .unwrap_or_default(),
                    _ => Vec::new(),
                };
                let parts: Vec<String> = inits
                    .iter()
                    .enumerate()
                    .map(|(k, i)| {
                        let ft = field_tys.get(k).copied().unwrap_or(Ty::U32);
                        self.init_lit(ft, i)
                    })
                    .collect();
                format!("{{ {} }}", parts.join(", "))
            }
            Init::ArrayLit(inits) => {
                let elem = match ty {
                    Ty::Array(i) => self
                        .program
                        .arrays
                        .get(i as usize)
                        .map(|a| a.elem)
                        .unwrap_or(Ty::U8),
                    _ => Ty::U8,
                };
                let parts: Vec<String> = inits.iter().map(|i| self.init_lit(elem, i)).collect();
                format!("{{ {} }}", parts.join(", "))
            }
        }
    }

    /// 不变式检查：**debug 档**在迁移点求值（release 档依赖静态证明，见 `E3030`）。
    fn emit_invariants(&mut self) {
        if self.program.invariants.is_empty() || self.opts.release {
            return;
        }
        let invariants = self.program.invariants.clone();
        self.line("/* ── 不变式检查（debug 档在每个迁移点求值） ── */");
        self.line("static void zl_check_invariants(void) {");
        self.indent += 1;
        for (i, (text, inv)) in invariants.iter().enumerate() {
            let e = self.expr(inv);
            let msg = text.replace('\\', "\\\\").replace('"', "\\\"");
            self.line(&format!(
                "if (!{e}) zl_panic(\"invariant 失败 #{}: {}\");",
                i + 1,
                msg
            ));
        }
        self.indent -= 1;
        self.line("}");
        self.blank();
    }

    /// `on <外设>.<事件>` 处理器：main 上下文轮询触发。
    fn emit_events(&mut self) {
        if self.program.handlers.is_empty() {
            return;
        }
        let handlers = self.program.handlers.clone();
        self.line("/* ── 事件处理器（main 上下文轮询） ── */");
        for h in &handlers {
            self.line(&format!(
                "static void {}(void) {{ /* on {}.{} */",
                self.event_c_name(&h.handle, &h.event),
                h.handle,
                h.event
            ));
            self.indent += 1;
            self.emit_stmts(&h.body, None);
            self.indent -= 1;
            self.line("}");
            self.blank();
        }
    }

    /// 事件处理器的 C 名（handle 已限定）。
    fn event_c_name(&self, handle: &str, event: &str) -> String {
        event_fn(handle, event)
    }

    /// 事件轮询表达式（模板来自 spec/stdlib.json）。
    fn event_poll(&mut self, handle: &str, event: &str) -> Option<String> {
        let kind_path = self
            .program
            .periphs
            .iter()
            .find(|p| p.name == handle)
            .map(|p| p.kind.clone())?;
        let family = zl_spec::kind_of_path(&kind_path).map(|k| k.family)?;
        let ev = zl_spec::event(family, event)?;
        let mut poll = ev.poll.replace("{handle}", &periph_name(handle));
        // **`Gpio.Exti` 的边沿极性**（task-156）：spec 的 poll 模板是"任意边沿"
        // （`zl_gpio_poll_edge`，无极性参数）。声明了 `edge = 1`（上升）/`2`（下降）时改用
        // 带极性的宿主契约 `zl_gpio_poll_edge_polarity(h, edge)`；`edge = 3`/缺省仍走旧函数
        // ⇒ **既有程序生成物逐字节不变**（旧函数一个字符都不改）。
        // 真机档没有极性事实 ⇒ 在 `check_periph_config` 里声明级 `E8002` 点名。
        if family == "Gpio" && event == "edge" {
            if let Some(edge) = self.program.exti_edge.get(handle).copied() {
                if edge == 1 || edge == 2 {
                    poll = format!(
                        "zl_gpio_poll_edge_polarity({}, {}u)",
                        periph_name(handle),
                        edge
                    );
                }
            }
        }
        Some(poll)
    }

    /// 状态摘要：宿主档结束时打印全部状态字段（联合打印判别式），便于端到端断言。
    fn emit_state_dump(&mut self) {
        if self.program.state.is_empty() {
            return;
        }
        self.line("/* ── 状态摘要（宿主档可观测） ── */");
        self.line("static void zl_state_dump(void) {");
        self.indent += 1;
        self.line("printf(\"zl: state\");");
        let state = self.program.state.clone();
        for f in &state {
            match f.ty {
                // 数组打印首字节与长度（直接 `(unsigned)` 会打印地址）。
                // 元素不是标量时（例如记录数组 `P[2]`）跳过 —— 把结构体当数字打印编不过。
                Ty::Array(i) => {
                    let elem = self.program.array(i).map(|a| a.elem);
                    let len = self.program.array(i).map(|a| a.len).unwrap_or(0);
                    match elem {
                        Some(Ty::Record(_)) | Some(Ty::Union(_)) | Some(Ty::Array(_)) => {
                            self.line(&format!(
                                "/* {}[{}]：元素是复合类型，状态打印跳过 */",
                                f.name, len
                            ));
                        }
                        _ => self.line(&format!(
                            "printf(\" {}[{}]=%u\", (unsigned)zl_state.{}[0]);",
                            f.name, len, f.name
                        )),
                    }
                }
                Ty::Bool => self.line(&format!(
                    "printf(\" {}=%d\", zl_state.{} ? 1 : 0);",
                    f.name, f.name
                )),
                // 浮点要用 %g —— 用 %u 打浮点是未定义行为（实测打出 1 这种假值）
                Ty::F32 => self.line(&format!(
                    "printf(\" {}=%g\", (double)zl_state.{});",
                    f.name, f.name
                )),
                Ty::Union(_) => self.line(&format!(
                    "printf(\" {}.tag=%u\", (unsigned)zl_state.{}.tag);",
                    f.name, f.name
                )),
                // `Buf`：数据区是 `u8[N]`，打印**已写入长度**与首字节（与数组同一口径）
                Ty::Buf => self.line(&format!(
                    "printf(\" {}.len=%u\", (unsigned)zl_state.{}.n);",
                    f.name, f.name
                )),
                // `str` 不能作状态字段（HIR 已拦）；万一到这里，别去 `(unsigned)` 一个结构体
                Ty::Str => self.line(&format!("/* {}：str 是只读视图，状态摘要跳过 */", f.name)),
                // 记录：按子字段展开（嵌套记录递归），便于宿主端核对
                Ty::Record(i) => {
                    let fields = self
                        .program
                        .records
                        .get(i as usize)
                        .map(|r| r.fields.clone())
                        .unwrap_or_default();
                    for (fname, fty) in &fields {
                        let path = format!("zl_state.{}.{}", f.name, fname);
                        match fty {
                            Ty::Union(_) => self.line(&format!(
                                "printf(\" {}.{}.tag=%u\", (unsigned){path}.tag);",
                                f.name, fname
                            )),
                            Ty::Bool => self.line(&format!(
                                "printf(\" {}.{}=%d\", {path} ? 1 : 0);",
                                f.name, fname
                            )),
                            Ty::Record(_) => {
                                // 二级记录：只打印首字段（更深层留待需要时展开）
                                self.line(&format!("printf(\" {}.{}=<记录>\");", f.name, fname));
                            }
                            // 64 位字段按**完整 64 位**打印（以前走下面那条 `(unsigned)` 分支
                            // ⇒ 高 32 位被静默砍掉，状态摘要本身就漏掉了 64 位除法的结果）
                            Ty::U64 => self.line(&format!(
                                "printf(\" {}.{}=%llu\", (unsigned long long){path});",
                                f.name, fname
                            )),
                            Ty::I64 => self.line(&format!(
                                "printf(\" {}.{}=%lld\", (long long){path});",
                                f.name, fname
                            )),
                            _ => self.line(&format!(
                                "printf(\" {}.{}=%u\", (unsigned){path});",
                                f.name, fname
                            )),
                        }
                    }
                }
                // 64 位顶层字段同样按完整 64 位打印（`(unsigned)` 会把高 32 位砍掉）
                Ty::U64 => self.line(&format!(
                    "printf(\" {}=%llu\", (unsigned long long)zl_state.{});",
                    f.name, f.name
                )),
                Ty::I64 => self.line(&format!(
                    "printf(\" {}=%lld\", (long long)zl_state.{});",
                    f.name, f.name
                )),
                _ => self.line(&format!(
                    "printf(\" {}=%u\", (unsigned)zl_state.{});",
                    f.name, f.name
                )),
            }
        }
        self.line("printf(\"\\n\");");
        self.indent -= 1;
        self.line("}");
        self.blank();
    }

    /// 中断服务程序：句柄 + 函数体（临界区走运行时）。
    fn emit_irqs(&mut self) {
        if self.program.irqs.is_empty() {
            return;
        }
        let irqs = self.program.irqs.clone();
        self.line("/* ── 中断服务程序 ── */");
        self.line("enum {");
        self.indent += 1;
        for (i, irq) in irqs.iter().enumerate() {
            // **中断号来自芯片包**（`interrupts.h`）；没有芯片包（宿主档）时才退回声明序
            // —— 那条路是 `--irq` 注入用的（宿主没有中断控制器，"号"只是名字）。
            let num = self
                .opts
                .irq_numbers
                .iter()
                .find(|(n, _)| n == &irq.name)
                .map(|(_, v)| *v)
                .unwrap_or(i as u32);
            self.line(&format!(
                "ZL_IRQ_{} = {}, /* priority {} */",
                irq.name, num, irq.priority
            ));
        }
        self.indent -= 1;
        self.line("};");
        for irq in &irqs {
            self.line(&format!(
                "static void zl_irq_{}(void) {{ /* priority {} */",
                irq.name, irq.priority
            ));
            self.indent += 1;
            self.emit_stmts(&irq.body, None);
            if !self.opts.release && !self.program.invariants.is_empty() {
                self.line("zl_check_invariants();");
            }
            self.indent -= 1;
            self.line("}");
            self.blank();
        }
    }

    /// `on stall(state.f, T)` → 影子值 + 计时器 + 每拍检查（宿主与真机同构）。
    fn emit_stalls(&mut self) {
        if self.program.stalls.is_empty() {
            return;
        }
        let stalls = self.program.stalls.clone();
        self.line("/* ── stall 监视 ── */");
        for (i, st) in stalls.iter().enumerate() {
            let t = self.ty_name(st.ty);
            let zero = self.zero_value(st.ty);
            self.line(&format!("static {t} zl_stall_prev_{i} = {zero};"));
            self.line(&format!("static u32 zl_stall_since_{i} = 0u;"));
            self.line(&format!("static void zl_stall_check_{i}(void) {{"));
            self.indent += 1;
            self.line(&format!(
                "if (zl_state.{f} != zl_stall_prev_{i}) {{",
                f = st.field
            ));
            self.indent += 1;
            self.line(&format!("zl_stall_prev_{i} = zl_state.{f};", f = st.field));
            self.line(&format!("zl_stall_since_{i} = zl_tick_ms;"));
            self.line("return;");
            self.indent -= 1;
            self.line("}");
            self.line(&format!(
                "if ((u32)(zl_tick_ms - zl_stall_since_{i}) >= {}u) {{",
                st.timeout_ms
            ));
            self.indent += 1;
            self.line(&format!("zl_stall_since_{i} = zl_tick_ms;"));
            self.emit_stmts(&st.body, None);
            self.indent -= 1;
            self.line("}");
            self.indent -= 1;
            self.line("}");
            self.blank();
        }
    }

    /// 某个类型的零值字面量（联合用第一个变体）。
    fn zero_value(&self, ty: Ty) -> String {
        match ty {
            Ty::Bool => "false".to_string(),
            Ty::Union(idx) => {
                // 联合的"零值"= 某个变体的构造。
                // ⚠ 带载荷的变体**必须带参数**：`Reading_Lux` 是函数式宏，光写名字
                // 生成的是编不过的 C（实测踩过：`Reading zl_t0 = Reading_Lux;`）。
                // 所以优先挑**无载荷**变体（`Spot_S1` 这类是合法值）；全都带载荷时补一个 0。
                let variants = self
                    .program
                    .union(idx)
                    .map(|u| u.variants.clone())
                    .unwrap_or_default();
                let pick = variants
                    .iter()
                    .position(|v| v.payload.is_none())
                    .unwrap_or(0);
                let name = self.variant_const(ty, pick as u16);
                match variants.get(pick).and_then(|v| v.payload) {
                    Some(_) => format!("{name}(0)"),
                    None => name,
                }
            }
            Ty::F32 => "0.0f".to_string(),
            // **记录/'数组'的零值**：C 的标量转换写法 `(Presence)0` 在结构体上编不过
            //（`use of undeclared identifier 'zl_record'` —— `if` 表达式返回记录时实测踩到）。
            // 复合字面量 `(Presence){0}` 才是 C 里"所有字段清零"的合法写法。
            Ty::Record(_) | Ty::Array(_) | Ty::Str | Ty::Buf => {
                format!("({}){{0}}", self.ty_name(ty))
            }
            other => format!("({})0", other.c_name()),
        }
    }

    fn emit_fns(&mut self) {
        if self.program.fns.is_empty() {
            return;
        }
        // 节拍主体与 `step` 定义排在 `int main` 之前，而测试函数（在它们之前发射）
        // 会调用 `zl_step_ms` —— 所以这里先发**原型**（C 要求先声明后使用）。
        // 只在测试模式需要（`step` 是仅测试的设施）。
        if self.opts.tests {
            self.stage = Stage::Early;
            self.line("/* step(dt) 与节拍主体：定义在 main 之前，原型在此（C 先声明后使用） */");
            self.line("static void zl_tick_body(void);");
            self.line("static void zl_step_ms(u32 ms);");
            self.out.push_str(&self.early);
            self.out.push('\n');
            self.early.clear();
            self.stage = Stage::File;
        }
        self.line("/* ── 函数 ── */");
        // 非测试模式：**不发射测试函数**。
        // 一是测试代码不该进固件（体积与语义都说不通），
        // 二是 `step`/`bind` 这类仅测试的设施在常规构建里本来就不存在（否则编不过）。
        let test_fns: std::collections::HashSet<&str> = if self.opts.tests {
            std::collections::HashSet::new()
        } else {
            self.program.tests.iter().map(|t| t.func.as_str()).collect()
        };
        let fns: Vec<_> = self
            .program
            .fns
            .iter()
            .filter(|f| !test_fns.contains(f.name.as_str()))
            .cloned()
            .collect();
        for f in &fns {
            // **数组作返回值（task-189 起 MIR/HIR 开放，但 C 后端未实现）**：
            // C 没有数组返回值（`u8 f()[3]` 不合法；`zl_array` 也不是真实类型）⇒ 后端
            // E8002 点名。**不静默生成坏 C**（以前靠 C 编译器报 unknown type name，太晚）。
            // AVR 后端已实现（隐藏返回缓冲指针 + 逐字节拷贝，task-186）；8051 也有点名。
            if matches!(f.ret, Ty::Array(_)) {
                self.diags.push(Diagnostic::new("E8002").arg(
                    "what",
                    format!(
                        "C 后端的函数 `{}` 返回数组：C 没有数组返回值语义（需要 sret/包装结构体），\
                         本后端未实现（未做 ✗）；AVR 后端已支持（隐藏返回缓冲指针）",
                        fn_name(&f.name)
                    ),
                ));
                continue;
            }
            let params: Vec<String> = f
                .params
                .iter()
                .map(|(n, t)| self.declare(*t, &local_name(n)))
                .collect();
            let params = if params.is_empty() {
                "void".to_string()
            } else {
                params.join(", ")
            };
            self.line(&format!(
                "static {} {}({}) {{",
                self.ty_name(f.ret),
                fn_name(&f.name),
                params
            ));
            self.indent += 1;
            self.cur_params = f.params.iter().map(|(n, _)| n.clone()).collect();
            self.cur_handles.clear();
            self.emit_stmts(&f.body, None);
            self.cur_params.clear();
            self.indent -= 1;
            self.line("}");
            self.blank();
        }
    }

    fn emit_tasks(&mut self) {
        if self.program.tasks.is_empty() {
            return;
        }
        // **`every … priority N`**（task-219a）：C 后端的 `every` 是**轮询节拍**（不是硬件
        // 中断）⇒ 没有可写的 ISR 优先级寄存器。**不许静默丢弃**：点名 E8002（产物照旧生成，
        // 但诊断会让 `zl build` 失败；与后端其它"无法映射到运行时"的诊断同一口径）。
        for (name, prio) in &self.program.task_irq_priority {
            let mut d = Diagnostic::new("E8002").arg(
                "what",
                format!("`every … priority {prio}`（任务 `{name}` 的静态中断优先级）"),
            );
            d = d.note(
                "C 后端的 `every` 是主循环轮询节拍、没有硬件 ISR 优先级可配 ⇒ 该修饰未实现 ✗；                 请删掉 `priority` 或改用 8051 后端（只有它把优先级写成 IP/IPH 位）",
            );
            self.diags.push(d);
        }
        self.line("/* ── 任务 ── */");
        for (i, t) in self.program.tasks.iter().enumerate() {
            if t.oneshot {
                self.line(&format!("static bool zl_after_done_{i} = false;"));
            }
        }
        let tasks = self.program.tasks.clone();
        for t in &tasks {
            self.line(&format!(
                "static void {}(void) {{ /* every {}ms */",
                t.name, t.period_ms
            ));
            self.indent += 1;
            self.emit_stmts(&t.body, None);
            self.indent -= 1;
            self.line("}");
            self.blank();
        }
    }

    fn emit_main(&mut self) {
        match self.opts.target {
            RtTarget::Host => self.emit_main_host(),
            RtTarget::ThumbV7m => self.emit_main_bare(),
        }
    }

    /// 真机档要不要定义/安装 GPIO **读钩子**：`pinRoles[].input` 为真（输入 / 捕获 /
    /// 开漏输出）或者有任意 `Gpio` 族句柄（输出脚读 IDR 也合法）。
    ///
    /// 定义与安装**必须是同一个判据**：以前钩子函数按「有 Gpio 族」定义，而
    /// `emit_main_bare` 只听 `pinRoles[].input` 决定装不装 —— `Gpio.OpenDrain` 在旧
    /// spec 里是 `input: false` ⇒ 函数生成了、钩子却没装上，只用开漏的程序在真板
    /// 第一次 `is_low()` 就点名停机（docs/15 S53）。
    fn needs_gpio_read_hook(&self) -> bool {
        self.program.periphs.iter().any(|p| {
            zl_spec::pin_role(&p.kind).map(|r| r.input).unwrap_or(false)
                || zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("Gpio")
        })
    }

    /// 引脚描述符表 + GPIO 读写钩子 + 开漏/输入/总线引脚的启动配置（真机档接芯片包寄存器层）。
    fn emit_pin_table(&mut self) {
        let periphs = self.program.periphs.clone();
        if periphs.is_empty() {
            return;
        }
        self.line("/* ── 引脚描述符（按句柄序）与真寄存器访问 ── */");
        self.line("static const zl_rt_pin zl_pins[] = {");
        self.indent += 1;
        for p in &periphs {
            let inv = if p.active_low { 1 } else { 0 };
            match p.pin {
                Some((port, bit)) => {
                    let note = if p.active_low {
                        format!("{}（低电平有效）", p.name)
                    } else {
                        p.name.clone()
                    };
                    self.line(&format!("{{ {port}u, {bit}u, {inv}u }}, /* {note} */"));
                }
                None => {
                    self.line(&format!(
                        "{{ 0xFFu, 0xFFu, {inv}u }}, /* {}（无引脚绑定） */",
                        p.name
                    ));
                }
            }
        }
        self.indent -= 1;
        self.line("};");
        self.line("#define ZL_PIN_COUNT (sizeof(zl_pins) / sizeof(zl_pins[0]))");
        // 每个句柄的种类标志：按标志初始化**同类**引脚，避免把别的引脚配错
        // （曾出现"ADC 初始化遍历所有引脚、对没有 ADC 通道的引脚停机"的真机死机路径）
        self.line("static const u8 zl_kind_flags[] = {");
        self.indent += 1;
        for p in periphs.iter() {
            let fam = zl_spec::kind_of_path(&p.kind)
                .map(|k| k.family)
                .unwrap_or("");
            // 引脚角色（spec/stdlib.json 的 pinRoles）：**输入类引脚不能按输出配**。
            // 真 bug（docs/15 S28）：以前 `fam == "Gpio"` 就置 `ZL_KIND_GPIO_OUT`，
            // 于是 `Gpio.InputPullUp` 的脚被配成**推挽输出**（还驱动低电平）、
            // `is_low()` 读到的是"上次写入值"——按键类程序永远认为自己被按着。
            let role = zl_spec::pin_role(&p.kind);
            let is_input = role.map(|r| r.input).unwrap_or(false);
            // 开漏脚在 `pinRoles` 里是 `input: true`（要装读钩子读 IDR），但它**仍然是输出**：
            // 启动时必须走 `zl_gpio_init_pin_od`，不能被当成高阻输入脚（那会把输出一起弄丢）。
            let is_od = zl_pin_is_open_drain(p);
            let mut f = 0u8;
            if fam == "Gpio" && (!is_input || is_od) {
                f |= 1;
            }
            if fam == "Gpio" && is_input && !is_od {
                f |= 16;
            }
            // `Timer.Capture` 的脚同样是**输入脚**：捕获读的是 IDR，与 Gpio 输入走同一条
            // 底层动作（`pinRoles[Timer.Capture].input = true` ⇒ `zl_gpio_init_input_pin`）。
            // 不置这一位的话脚停在复位态、读回恒为 0 ⇒ 捕获永远等不到边沿（且没有报错）。
            if fam == "Timer" && is_input {
                f |= 16;
            }
            if fam == "AnalogIn" {
                f |= 2;
            }
            // PWM 标志**必须看种类族**，不能只看「声明里有没有 `hz`」：
            // `Spi.Master(hz = …)` 也有 `hz`（那是 SCLK 频率），若按 `p.hz.is_some()`
            // 判，SPI 的引脚会被当成定时器通道去初始化（`zl_pwm_init_pin`）——
            // 编得过、真机上却把引脚配错，正是 S28 那一类静默错。
            if fam == "Pwm" && p.hz.is_some() {
                f |= 4;
            }
            if fam == "Uart" {
                f |= 8;
            }
            // 总线标志：I²C / SPI 的 glue 按它认"这个句柄是不是这种总线"
            // （`zl_i2c_write(h, …)` 的 `h` 可以是形参传进来的句柄，不能只看常量）。
            if fam == "I2c" {
                f |= 32;
            }
            if fam == "Spi" {
                f |= 64;
            }
            self.line(&format!("{f}u, /* {}（{}） */", p.name, fam));
        }
        self.indent -= 1;
        self.line("};");
        self.line("#define ZL_KIND_GPIO_OUT 1u");
        self.line("#define ZL_KIND_ADC 2u");
        self.line("#define ZL_KIND_PWM 4u");
        self.line("#define ZL_KIND_UART 8u");
        self.line("#define ZL_KIND_GPIO_IN 16u");
        self.line("#define ZL_KIND_I2C 32u");
        self.line("#define ZL_KIND_SPI 64u");
        // 每个句柄的**电气形态**：1 = 开漏输出（`Gpio.OpenDrain` 种类，或
        // `Gpio.Output(open_drain = true)` / 板级包继承来的 open_drain）。
        // 以前这个配置被接受但芯片驱动仍推挽（docs/15 S36）；现在它是启动配置的一部分。
        self.line("static const u8 zl_pin_od[] = {");
        self.indent += 1;
        for p in periphs.iter() {
            let od = zl_pin_is_open_drain(p);
            self.line(&format!("{}u, /* {} */", if od { 1 } else { 0 }, p.name));
        }
        self.indent -= 1;
        self.line("};");
        // 输入类引脚的上下拉档：值来自 spec/stdlib.json 的 pinRoles[].pull
        // （`zl_spec::pull_code` → zl_rt.h 的 ZL_PULL_*）——**不是**在这里另写一套名字判断。
        // 读钩子：**只要有一个 Gpio 族的句柄就装**（不再只限"输入种类"）。
        // 理由：`Gpio` 族的方法表里 `is_high()/is_low()` 对**每个**路径都成立 ——
        // 输出脚读的是 IDR（STM32 的输入数据寄存器在推挽/开漏输出下都反映引脚电平），
        // 1-Wire/单总线器件就是"写高 = 释放、读回看从机拉低"这一个句柄干的活。
        // 以前只给 `Gpio.Input*` 装钩子 ⇒ 那种驱动在真机档一读就 panic
        //（"没有装引脚下层驱动"），而宿主档的 FakeGpio 一切正常 —— 典型的"测试绿、上板炸"。
        let has_gpio_in = self.needs_gpio_read_hook();
        if has_gpio_in {
            self.line("static const u8 zl_pin_pull[] = {");
            self.indent += 1;
            for p in periphs.iter() {
                let code = zl_spec::pin_role(&p.kind)
                    .map(|r| zl_spec::pull_code(r.pull))
                    .unwrap_or(0);
                self.line(&format!("{code}u, /* {} */", p.name));
            }
            self.indent -= 1;
            self.line("};");
        }
        // PWM：频率表（按句柄序）+ 写钩子（落到芯片层定时器比较寄存器）。
        // 判据与上面的标志位**同一口径**（`Pwm` 族 + 有 `hz`）：`Spi` 的 `hz` 是 SCLK，
        // 不是定时器频率（按 `p.hz.is_some()` 判会把 SPI 引脚当定时器通道初始化）。
        //
        // **输出极性 `invert`（task-53）两条路径**：
        //   · 程序**没写** `invert`（或显式 `invert = false`）⇒ 与以前**逐字节相同**：
        //     仍调 `zl_pwm_init_pin(port, bit, hz)`（默认 = 硬件复位极性/非反相）；
        //   · 任一句柄写了 `invert = true` ⇒ **全部 PWM 句柄**统一走扩展接口
        //     `zl_pwm_init_pin_ex(port, bit, hz, invert)`；每句柄的 invert 放在
        //     `zl_pwm_inv[]`（长度 = ZL_PIN_COUNT，句柄序、非 PWM 句柄 0）。写钩子
        //     `zl_pwm_write_pin(.., percent)` 不变：percent 仍是高电平占比，反相由硬件
        //     极性位完成（不是把 percent 换成 100-percent —— 0%/100% 边界会错）。
        //     没写 invert 的 PWM 句柄在表里是 0 = 非反相，与老路径语义相同。
        //   · `p.complementary` / `p.dead_time_ns`：互补输出/死区。C 侧定时器驱动没有
        //     互补通道与死区寄存器抽象（且需先有极性的两路）⇒ 本轮仍**点名**（E8002，
        //     见 `check_periph_config`），不静默忽略。
        let is_pwm = |p: &zl_mir::Periph| {
            p.hz.is_some() && zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("Pwm")
        };
        let has_pwm = periphs.iter().any(is_pwm);
        // 有**有效**极性配置吗？`invert = false` 与"没写"语义相同（非反相），不算配置。
        let pwm_has_invert = periphs.iter().any(|p| is_pwm(p) && p.invert == Some(true));
        if has_pwm {
            self.line("static const u32 zl_pwm_hz[] = {");
            self.indent += 1;
            for p in periphs.iter() {
                let hz = match p.hz {
                    Some(h) if is_pwm(p) => format!("{h}u"),
                    _ => "0u".to_string(),
                };
                self.line(&format!("{hz}, /* {} */", p.name));
            }
            self.indent -= 1;
            self.line("};");
            if pwm_has_invert {
                self.line(
                    "/* 每句柄 PWM 输出极性（0 = 非反相/高有效、1 = 反相/低有效；句柄序同 zl_pins[]） */",
                );
                self.line("static const u8 zl_pwm_inv[] = {");
                self.indent += 1;
                for p in periphs.iter() {
                    let inv = if is_pwm(p) && p.invert == Some(true) {
                        1u8
                    } else {
                        0u8
                    };
                    self.line(&format!("{inv}u, /* {} */", p.name));
                }
                self.indent -= 1;
                self.line("};");
            }
            self.line("static void zl_pwm_hook(int h, u8 percent) {");
            self.indent += 1;
            self.line("if (h < 0 || (unsigned)h >= ZL_PIN_COUNT) return;");
            self.line("if (zl_pins[h].port == 0xFFu || zl_pwm_hz[h] == 0u) return;");
            self.line("zl_pwm_write_pin(zl_pins[h].port, zl_pins[h].bit, zl_pwm_hz[h], percent);");
            self.indent -= 1;
            self.line("}");
            self.line("static void zl_pwm_pins_init(void) {");
            self.indent += 1;
            self.line("for (unsigned i = 0; i < ZL_PIN_COUNT; i++) {");
            self.indent += 1;
            self.line("if ((zl_kind_flags[i] & ZL_KIND_PWM) != 0u && zl_pins[i].port != 0xFFu &&");
            self.line("    zl_pwm_hz[i] != 0u)");
            if pwm_has_invert {
                self.line(
                    "  zl_pwm_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_pwm_hz[i], \
                     zl_pwm_inv[i]);",
                );
            } else {
                self.line("  zl_pwm_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_pwm_hz[i]);");
            }
            self.indent -= 1;
            self.line("}");
            self.indent -= 1;
            self.line("}");
        }
        // ADC：引脚初始化 + 读钩子（落到芯片包的 `zl_adc_*`）。
        //
        // **两条路径（task-49）**：
        //   · 程序**没写** `resolution_bits` / `continuous = true` ⇒ 与以前**逐字节相同**：
        //     仍调 `zl_adc_init_pin` / `zl_adc_read_pin`（默认 = 硬件满分辨率 + 单次）；
        //   · 任一句柄写了有效配置 ⇒ **全部 ADC 句柄**统一走扩展接口
        //     `zl_adc_init_pin_ex(port, bit, N, continuous)` / `zl_adc_read_pin_ex(port, bit, N)`。
        //     每句柄的 N / 连续标志放在 `zl_adc_res[]` / `zl_adc_cont[]` 两张**句柄序**表里
        //     （长度 = ZL_PIN_COUNT，非 ADC 句柄填 0）；没写配置的 ADC 句柄是 0/0 =
        //     满分辨率 + 单次，与老路径语义相同。
        //     为什么用表而不是在 hook 里写字面量：`zl_adc_hook(h)` 的 `h` 是**运行期句柄**
        //     （可以是形参传进来的），只能按句柄索引查表；同时 `read_ex` 每次都要 N。
        //     `continuous = false`（显式）与"没写"语义相同 ⇒ 不算配置（仍走老路径）。
        let has_adc = periphs
            .iter()
            .any(|p| zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("AnalogIn"));
        let adc_has_config = periphs.iter().any(|p| {
            zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("AnalogIn")
                && (p.resolution_bits.is_some() || p.continuous == Some(true))
        });
        if has_adc {
            if adc_has_config {
                self.line("/* 每句柄 ADC 配置（0 = 满分辨率 / 单次；与 zl_pins[] 同一句柄序） */");
                self.line("static const u8 zl_adc_res[] = {");
                self.indent += 1;
                for p in periphs.iter() {
                    let is_adc = zl_spec::kind_of_path(&p.kind)
                        .map(|k| k.family == "AnalogIn")
                        .unwrap_or(false);
                    let n = if is_adc {
                        p.resolution_bits.unwrap_or(0)
                    } else {
                        0
                    };
                    self.line(&format!("{n}u, /* {} */", p.name));
                }
                self.indent -= 1;
                self.line("};");
                self.line("static const u8 zl_adc_cont[] = {");
                self.indent += 1;
                for p in periphs.iter() {
                    let is_adc = zl_spec::kind_of_path(&p.kind)
                        .map(|k| k.family == "AnalogIn")
                        .unwrap_or(false);
                    let c = if is_adc && p.continuous == Some(true) {
                        1u8
                    } else {
                        0u8
                    };
                    self.line(&format!("{c}u, /* {} */", p.name));
                }
                self.indent -= 1;
                self.line("};");
            }
            self.line("static void zl_adc_pins_init(void) {");
            self.indent += 1;
            self.line("for (unsigned i = 0; i < ZL_PIN_COUNT; i++) {");
            self.indent += 1;
            self.line("if ((zl_kind_flags[i] & ZL_KIND_ADC) != 0u && zl_pins[i].port != 0xFFu)");
            if adc_has_config {
                self.line(
                    "  zl_adc_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_adc_res[i], \
                     zl_adc_cont[i]);",
                );
            } else {
                self.line("  zl_adc_init_pin(zl_pins[i].port, zl_pins[i].bit);");
            }
            self.indent -= 1;
            self.line("}");
            self.indent -= 1;
            self.line("}");
            self.line("static u16 zl_adc_hook(int h) {");
            self.indent += 1;
            self.line("if (h < 0 || (unsigned)h >= ZL_PIN_COUNT) return 0u;");
            self.line("if ((zl_kind_flags[h] & ZL_KIND_ADC) == 0u || zl_pins[h].port == 0xFFu)");
            self.line("  return 0u;");
            if adc_has_config {
                self.line(
                    "return zl_adc_read_pin_ex(zl_pins[h].port, zl_pins[h].bit, zl_adc_res[h]);",
                );
            } else {
                self.line("return zl_adc_read_pin(zl_pins[h].port, zl_pins[h].bit);");
            }
            self.indent -= 1;
            self.line("}");
        }
        // UART：波特率表 + 驱动钩子（落到芯片层 USART 寄存器）
        let has_uart = periphs
            .iter()
            .any(|p| zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("Uart"));
        if has_uart {
            self.line("static const u32 zl_uart_baud[] = {");
            self.indent += 1;
            for p in periphs.iter() {
                let b = p
                    .baud
                    .map(|b| format!("{b}u"))
                    .unwrap_or_else(|| "0u".to_string());
                self.line(&format!("{b}, /* {} */", p.name));
            }
            self.indent -= 1;
            self.line("};");
            self.line("static int zl_uart_rx_hook(int h) {");
            self.indent += 1;
            self.line("return zl_uart_rx_byte_pin(zl_pins[h].port, zl_pins[h].bit);");
            self.indent -= 1;
            self.line("}");
            self.line("static void zl_uart_tx_hook(int h, u8 b) {");
            self.indent += 1;
            self.line("zl_uart_tx_byte_pin(zl_pins[h].port, zl_pins[h].bit, b);");
            self.indent -= 1;
            self.line("}");
            self.line("static int zl_uart_tx_ready_hook(int h) {");
            self.indent += 1;
            self.line("(void)h;");
            self.line("return 1; /* 发送内部等 TXE，恒可写 */");
            self.indent -= 1;
            self.line("}");
            self.line("static int zl_uart_err_hook(int h) {");
            self.indent += 1;
            self.line("return zl_uart_error_bits_pin(zl_pins[h].port, zl_pins[h].bit);");
            self.indent -= 1;
            self.line("}");
            self.line("static void zl_uart_baud_hook(int h, u32 b) {");
            self.indent += 1;
            self.line("zl_uart_set_baud_pin(zl_pins[h].port, zl_pins[h].bit, b);");
            self.indent -= 1;
            self.line("}");
            self.line("static const zl_uart_hooks zl_uart_drv = {");
            self.indent += 1;
            self.line("zl_uart_rx_hook, zl_uart_tx_hook, zl_uart_tx_ready_hook, zl_uart_err_hook,");
            self.line("zl_uart_baud_hook,");
            self.indent -= 1;
            self.line("};");
            self.line("static void zl_uart_pins_init(void) {");
            self.indent += 1;
            self.line("for (unsigned i = 0; i < ZL_PIN_COUNT; i++) {");
            self.indent += 1;
            self.line("if ((zl_kind_flags[i] & ZL_KIND_UART) == 0u || zl_pins[i].port == 0xFFu)");
            self.line("  continue;");
            // 逐字节接收（`Uart.read()`）且芯片包支持 ⇒ 开 RX 中断（字节进 128 B 环）。
            // 否则走原来的轮询初始化 —— 不是静默降级：能力不存在时行为与之前**完全一样**，
            // 只是慢/丢字节的风险仍在（生成 C 里有一行注释点名）。
            if self.program.uses_uart_read() {
                if self.opts.chip_uart_rx {
                    self.line(
                        "zl_uart_rx_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_uart_baud[i]);",
                    );
                } else {
                    self.line("/* 芯片包没有 `zl_uart_rx_init_pin` ⇒ `read()` 走轮询（快流量下会丢字节） */");
                    self.line(
                        "zl_uart_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_uart_baud[i]);",
                    );
                }
            } else {
                self.line("zl_uart_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_uart_baud[i]);");
            }
            self.line("zl_rt_set_uart_hooks((int)i, &zl_uart_drv);");
            self.indent -= 1;
            self.line("}");
            self.indent -= 1;
            self.line("}");
        }
        self.line("static void zl_gpio_hook(int h, bool v) {");
        self.indent += 1;
        self.line("if (h < 0 || (unsigned)h >= ZL_PIN_COUNT) return;");
        self.line("if (zl_pins[h].port == 0xFFu) return;");
        // 极性：低电平有效（板载 LED）时按逻辑值取反
        self.line(
            "unsigned char level = (zl_pins[h].invert != 0u) ? (v ? 0u : 1u) : (v ? 1u : 0u);",
        );
        // 单次置位/清位：芯片包用 BSRR，不做 read-modify-write
        self.line("zl_gpio_write_pin(zl_pins[h].port, zl_pins[h].bit, level);");
        self.indent -= 1;
        self.line("}");
        // 读钩子：**只要有一个 Gpio 族的句柄就装**（不再只限"输入种类"）。
        // 理由：`Gpio` 族的方法表里 `is_high()/is_low()` 对**每个**路径都成立 ——
        // 输出脚读的是 IDR（STM32 的输入数据寄存器在推挽/开漏输出下都反映引脚电平），
        // 1-Wire/单总线器件就是"写高 = 释放、读回看从机拉低"这一个句柄干的活。
        // 以前只给 `Gpio.Input*` 装钩子 ⇒ 那种驱动在真机档一读就 panic
        //（"没有装引脚下层驱动"），而宿主档的 FakeGpio 一切正常 —— 典型的"测试绿、上板炸"。
        let has_gpio_in = self.needs_gpio_read_hook();
        if has_gpio_in {
            // **读**钩子：`is_high()/is_low()` 走这里读输入数据寄存器（IDR）。
            // 以前它落到 `zl_gpio_last_write`（"上次写入值"），输入脚从不写 ⇒ 恒为低。
            self.line("static bool zl_gpio_read_hook_fn(int h) {");
            self.indent += 1;
            self.line("if (h < 0 || (unsigned)h >= ZL_PIN_COUNT) return false;");
            self.line("if (zl_pins[h].port == 0xFFu) return false;");
            self.line("bool level = (zl_gpio_read_pin(zl_pins[h].port, zl_pins[h].bit) != 0u);");
            // 极性：与写钩子同一套规则（低电平有效的脚，逻辑高 = 引脚低）
            self.line("return (zl_pins[h].invert != 0u) ? !level : level;");
            self.indent -= 1;
            self.line("}");
        }
        // 开漏的**能力缺失**在编译期点名（不是链接期 `undefined symbol`，更不是静默推挽）。
        let any_od = periphs.iter().any(zl_pin_is_open_drain);
        if any_od && !self.opts.chip_open_drain {
            let chip = self
                .opts
                .chip_name
                .clone()
                .unwrap_or_else(|| "（未绑定芯片包）".to_string());
            self.line(&format!(
                "#error \"芯片包 {chip} 没有开漏输出：drivers.h 缺 `void zl_gpio_init_pin_od(uint8_t port, uint8_t bit)`。\""
            ));
            self.line("/* 开漏是电气形态（写 1 = 释放、外部上拉），**不许**静默退回推挽：");
            self.line(
                " * 推挽输出高、从机同时拉低会对灌电流。请在该芯片包的 drivers.h/registers.c",
            );
            self.line(" * 实现开漏（STM32F1 = CRL/CRH 的 CNF=01，RM0008 §9.1.4 Table 20），");
            self.line(" * 或不要在这颗芯片上声明 `Gpio.OpenDrain` / `open_drain = true`。 */");
        }
        self.line("static void zl_pins_init(void) {");
        self.indent += 1;
        self.line("for (unsigned i = 0; i < ZL_PIN_COUNT; i++) {");
        self.indent += 1;
        // 按**种类**配置：输出脚按 `zl_pin_od[]` 配推挽或开漏、输入脚配输入
        // （含声明的上下拉）；模拟/PWM/UART 引脚由各自的初始化负责。
        //
        // **没有开漏脚时保持旧产物逐字不变**（只发 `zl_gpio_init_pin`）：否则所有芯片包
        // 都会被迫声明 `zl_gpio_init_pin_od`，哪怕程序里一个开漏都没有。
        self.line("if ((zl_kind_flags[i] & ZL_KIND_GPIO_OUT) != 0u && zl_pins[i].port != 0xFFu)");
        if any_od {
            self.line("  {");
            self.line(
                "    if (zl_pin_od[i] != 0u) zl_gpio_init_pin_od(zl_pins[i].port, zl_pins[i].bit);",
            );
            self.line("    else zl_gpio_init_pin(zl_pins[i].port, zl_pins[i].bit);");
            self.line("  }");
        } else {
            self.line("  zl_gpio_init_pin(zl_pins[i].port, zl_pins[i].bit);");
        }
        if has_gpio_in {
            self.line(
                "if ((zl_kind_flags[i] & ZL_KIND_GPIO_IN) != 0u && zl_pins[i].port != 0xFFu)",
            );
            self.line("  zl_gpio_init_input_pin(zl_pins[i].port, zl_pins[i].bit, zl_pin_pull[i]);");
        }
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        self.emit_bus_glue();
        self.blank();
    }

    /// 语言层 ↔ 芯片 HAL 之间的 **总线 glue**（I²C / SPI）。
    ///
    /// 分工：`spec/stdlib.json` 的方法模板是**句柄式**的（`zl_i2c_write({handle}, …)`），
    /// 宿主档由假总线（`crates/zl-rt/runtime/zl_rt_host.c`）实现；芯片包按**引脚**实现
    /// （`drivers.h` 的 `zl_i2c_write_pin(scl_port, scl_bit, addr7, data, n)`，签名是契约）。
    /// 以前两边直接对接 ⇒ 真机档一用到总线就 `undefined symbol: zl_i2c_write`。
    /// 这一层就是"句柄 → 引脚"的翻译，并且把芯片侧的**具名错误码**翻成语言层的四个变体。
    ///
    /// I²C **只写一根线**：`on chip.pb6` 就是 SCL；SDA 由芯片驱动按 SCL 选定的总线一起配
    /// （`drivers.h`「引脚即总线」：I2C1 = PB6/PB7、I2C2 = PB10/PB11），与
    /// `spec/stdlib.md` §2.3「`on` 只能写一个脚，引脚复用与配对归芯片包驱动」一致。
    /// 程序里有没有调用某个**内建辅助**（`busy_wait_us` 这类）。
    ///
    /// 只看**会进固件**的函数：`test` 块降级出来的函数在常规构建里不发射
    /// （`opts.tests == false`），所以只在测试里用到的 `busy_wait_us` **不该**
    /// 逼芯片包实现 `zl_delay_us` —— 否则一个纯协议包加一条时序断言，
    /// 就会让所有芯片的固件构建都被一个无关的能力要求挡住。
    fn program_uses_intrinsic(&self, name: &str) -> bool {
        let skip: std::collections::HashSet<&str> = if self.opts.tests {
            std::collections::HashSet::new()
        } else {
            self.program.tests.iter().map(|t| t.func.as_str()).collect()
        };
        self.program
            .fns
            .iter()
            .filter(|f| !skip.contains(f.name.as_str()))
            .any(|f| zl_mir::ir::stmts_use_intrinsic(&f.body, name))
            || self
                .program
                .tasks
                .iter()
                .any(|t| zl_mir::ir::stmts_use_intrinsic(&t.body, name))
            || self
                .program
                .irqs
                .iter()
                .any(|i| zl_mir::ir::stmts_use_intrinsic(&i.body, name))
            || self
                .program
                .stalls
                .iter()
                .any(|h| zl_mir::ir::stmts_use_intrinsic(&h.body, name))
    }

    /// 程序里有没有调用某个**外设方法**（`capture_edge` 这类）。
    ///
    /// 与 [`Self::program_uses_intrinsic`] 同一套口径（同样跳过 `test` 块降级出来的
    /// 函数）：`Timer.Capture.capture_edge()` 在真机档由运行时轮询 `zl_us_now()`，
    /// 所以"用没用捕获"决定了 µs 时基的 glue 要不要发。
    fn program_uses_method(&self, method: &str) -> bool {
        let skip: std::collections::HashSet<&str> = if self.opts.tests {
            std::collections::HashSet::new()
        } else {
            self.program.tests.iter().map(|t| t.func.as_str()).collect()
        };
        self.program
            .fns
            .iter()
            .filter(|f| !skip.contains(f.name.as_str()))
            .any(|f| zl_mir::ir::stmts_use_periph_method(&f.body, method))
            || self
                .program
                .tasks
                .iter()
                .any(|t| zl_mir::ir::stmts_use_periph_method(&t.body, method))
            || self
                .program
                .irqs
                .iter()
                .any(|i| zl_mir::ir::stmts_use_periph_method(&i.body, method))
            || self
                .program
                .stalls
                .iter()
                .any(|h| zl_mir::ir::stmts_use_periph_method(&h.body, method))
    }

    /// 语言层 `busy_wait_us` ↔ 芯片包的 `zl_delay_us` 之间的 **glue**。
    ///
    /// 为什么需要一层：语言层只有"忙等 n 微秒"这一个抽象，而**怎么等是芯片事实**
    /// （STM32F1 用 DWT 周期计数器、别的芯片可能用 TIM/DWT）。所以：
    ///   · 这一层**只转发**：`zl_busy_wait_us(us) { zl_delay_us(us); }` —— 不做算术，
    ///     所以 `us` 再大也不可能在 glue 里溢出（分块是芯片实现的事：每块 ≤1ms，
    ///     避免 `us × 周期/微秒` 溢出 u32）；`us = 0` 由芯片实现立即返回；
    ///   · 芯片包没实现 ⇒ **C 编译期 `#error` 点名**（`#error` 里写清缺哪一个函数、
    ///     它该实现什么、去哪里补）。以前这种"能力缺失"要到**链接期**才以
    ///     `undefined symbol: zl_delay_us` 出现，用户从报错里看不出该改哪个包。
    ///
    /// 同一个函数里还有第二层 glue：**微秒时基** `us_now()` → 芯片包的
    /// `zl_chip_us_now()`（`us_since` / `capture_edge` 都建在它上面）。两者的形状与
    /// 判据完全同源：只转发、芯片包没实现就在**编译期点名**；各自只看自己的内建有没有
    /// 被**真的用到**（只 `us_now()` 的固件不该被 `zl_delay_us` 的能力要求挡住，反之亦然）。
    ///
    /// 宿主档不走这条路：宿主运行时自己实现 `zl_busy_wait_us` / `zl_us_now`
    /// （同一个假微秒时钟，**不真的 sleep**），见 `crates/zl-rt/runtime/zl_rt_host.c`。
    fn emit_delay_glue(&mut self) {
        let chip = self
            .opts
            .chip_name
            .clone()
            .unwrap_or_else(|| "（未绑定芯片包）".to_string());
        // **微秒时基**（`us_now()`）：与下面的延时分开发，判据只看"程序用没用 µs 时基"
        // —— 直接写 `us_now()`，或只写 `us_since(t)`（它的 `static inline` 实现里也调
        // `zl_us_now()`：`us_since` 的实参**不必**来自 `us_now`，例如从形参/状态里拿），
        // 或调 `Timer.Capture.capture_edge()`（运行时那份轮询实现同样调 `zl_us_now()`）。
        // 三条漏一条都是一个 `undefined symbol: zl_us_now`（glue 与芯片钩子都在，缺的只是
        // cgen 没发它 —— 那正是"报错离真因很远"的形状）。
        if self.opts.chip_registers
            && (self.program_uses_intrinsic("zl_us_now")
                || self.program_uses_intrinsic("zl_us_since")
                || self.program_uses_method("capture_edge"))
        {
            self.line("/* ── 微秒时基 glue：`us_now()` → 芯片包的 `zl_chip_us_now()` ── */");
            self.line(
                "/* 语言层只承诺「单调的 µs 计数」；μs 从哪来是芯片事实（STM32F1 = DWT CYCCNT）。",
            );
            self.line(
                " * 这一层**只转发**；`us_since(t)` 是 zl_rt.h 的 static inline（无符号回绕安全）。 */",
            );
            if self.opts.chip_us_now {
                self.line(&format!(
                    "/* 芯片包 {chip} 的 drivers.h 声明了 zl_chip_us_now() ⇒ us_now() 读真计数器。 */"
                ));
                self.line("u32 zl_us_now(void) { return zl_chip_us_now(); }");
            } else {
                self.line(&format!(
                    "#error \"芯片包 {chip} 没有微秒时基：drivers.h 缺 `uint32_t zl_chip_us_now(void)`。\""
                ));
                self.line(
                    "/* 真机档的 `us_now()` 必须读一个**真的在走的**计数器（不许假实现），所以",
                );
                self.line(" * 这里是**编译期**点名：请在这个芯片包的 drivers.h 声明");
                self.line(" * `uint32_t zl_chip_us_now(void);` 并在 registers.c 里实现它");
                self.line(" * （DWT 的 CYCCNT 换算成 µs，或别的自由运行定时器 -- 但要真的走）。");
                self.line(
                    " * 不实现就别用 `us_now`/`us_since`/`Timer.Capture`（DHT11/22、HC-SR04 需要它）。 */",
                );
            }
            self.blank();
        }
        if !self.program_uses_intrinsic("zl_busy_wait_us") {
            return;
        }
        if !self.opts.chip_registers {
            // **没有芯片包**的构建（例如只跑纯函数的示例、或 `--emit-c` 的对照构建）：
            // 没有 `zl_delay_us` 可调，也**没有可点名的芯片**。这里既不转发也不 `#error`
            // —— 真的调到它时是链接期缺符号（这种构建本来就没有硬件对象）。
            return;
        }
        self.line("/* ── 微秒延时 glue：`busy_wait_us` → 芯片包的 `zl_delay_us` ── */");
        self.line("/* 语言层只承诺「忙等 n 微秒」；怎么等是芯片事实（STM32F1 = DWT 周期计数器）。");
        self.line(
            " * 这一层**只转发**（不做算术 ⇒ glue 里不可能溢出）；`us = 0` 与大于分块上界的值",
        );
        self.line(" * 都由芯片实现处理（分块每块 ≤1ms，避免 us × 周期/微秒 溢出 u32）。 */");
        if self.opts.chip_delay_us {
            self.line(&format!(
                "/* 芯片包 {chip} 的 drivers.h 声明了 zl_delay_us(uint32_t) ⇒ 真机档真的等。 */"
            ));
            self.line("void zl_busy_wait_us(u32 us) { zl_delay_us(us); }");
        } else {
            self.line(&format!(
                "#error \"芯片包 {chip} 没有微秒延时：drivers.h 缺 `void zl_delay_us(uint32_t us)`。\""
            ));
            self.line("/* 真机档的 `busy_wait_us` 必须真的等（不许假实现），所以这里是**编译期**");
            self.line(" * 点名：请在这个芯片包的 drivers.h 声明 `void zl_delay_us(uint32_t us);`");
            self.line(
                " * 并在 registers.c 里实现它（DWT 周期计数器 / 定时器任选，但要真的等够）。",
            );
            self.line(
                " * 不实现就别用 `busy_wait_us`（1-Wire、DHT、WS2812 这类时序驱动需要它）。 */",
            );
        }
        self.blank();
    }

    /// WiFi / `Net` 的**芯片 HAL 契约**（`spec/stdlib.md` §2.6）。
    ///
    /// 与 `us_now` / `busy_wait_us` 的 glue 不同，这一层**没有转发函数**：`spec/stdlib.json`
    /// 的方法模板直接调用芯片包的 `zl_wifi_*`（WiFi 是单实例硬件，没有句柄可翻译）。所以
    /// cgen 只做一件事 —— 程序真的声明了 `Wifi` / `Net` 时，在生成的 C 里检查芯片包有没有
    /// 那套具名错误码：没有就在**编译期**点名（而不是链接期 `undefined symbol`）。
    fn emit_wifi_contract(&mut self) {
        // 没有芯片包的构建（`--emit-c` 的对照构建、宿主档）没有 `drivers.h` 可查，
        // 也不该被这条挡：真的调到时是"缺符号"（这种构建本来就没有 WiFi 对象）。
        if !self.opts.chip_registers {
            return;
        }
        let uses = self.program.periphs.iter().any(|p| {
            matches!(
                zl_spec::kind_of_path(&p.kind).map(|k| k.family),
                Some("Wifi") | Some("Net")
            )
        });
        if !uses {
            return;
        }
        let chip = self
            .opts
            .chip_name
            .clone()
            .unwrap_or_else(|| "（未绑定芯片包）".to_string());
        self.line("/* ── WiFi / `Net` 的芯片 HAL 契约（spec/stdlib.md §2.6）──");
        self.line(" *");
        self.line(" * 语言层只承诺「扫描 / 关联 / 取值」与**具名状态码**；真正的调用序列是芯片");
        self.line(" * 事实（ESP32-C3 = esp-idf 的 esp_wifi + NVS + lwIP），落在芯片包的 wifi.c。");
        self.line(" * 方法模板直接调芯片包的 `zl_wifi_*`（WiFi 是单实例硬件，没有句柄），所以");
        self.line(" * 这里不转发，只**在编译期检查契约在不在**。 */");
        if self.opts.chip_wifi {
            self.line(&format!(
                "/* 芯片包 {chip} 的 drivers.h 声明了 ZL_WIFI_* ⇒ 具名状态码与 zl_wifi_* 都在。 */"
            ));
        } else {
            self.line(&format!(
                "#error \"芯片包 {chip} 没有 WiFi HAL：drivers.h 缺 `ZL_WIFI_OK` / `ZL_WIFI_ERR_*` 具名错误码与 `zl_wifi_*` 声明。\""
            ));
            self.line(
                "/* 语言层的 `Wifi` / `Net` 就落在这套声明上：`zl_wifi_scan` / `zl_wifi_join` /",
            );
            self.line(
                " * `zl_wifi_ip` / `zl_wifi_rssi` / `zl_wifi_disconnect`（签名见 spec/stdlib.md",
            );
            self.line(" * §2.6）。没有实现的芯片包别声明 `Wifi` / `Net` 外设 —— 这条会在编译期");
            self.line(" * 把你拦住，而不是让链接器报 `undefined symbol: zl_wifi_scan`。 */");
        }
        self.blank();
    }

    /// 蓝牙 / IEEE 802.15.4 的**芯片 HAL 契约**（与 `emit_wifi_contract` 同一条先例）。
    ///
    /// 方法模板直接调芯片包的 `zl_bt_*` / `zl_ieee802154_*`（两个都是单实例硬件，没有
    /// 句柄可翻译）⇒ cgen 只在**编译期**检查"芯片包到底声明了没有"，不留到链接期。
    ///
    /// 为什么这两个族**不能复用** `chip_wifi` 那一个开关：它们是三件不同的硬件能力，
    /// 一颗芯片可以只支持其中两件（ESP32-C3 有 BT 没有 802.15.4，C6 三件都有）。用一个
    /// 开关会让"C3 上写 802.15.4"变成链接期错误而不是编译期点名。
    fn emit_radio_contract(&mut self) {
        if !self.opts.chip_registers {
            return;
        }
        let chip = self
            .opts
            .chip_name
            .clone()
            .unwrap_or_else(|| "（未绑定芯片包）".to_string());
        let fam = |p: &zl_mir::Periph| {
            zl_spec::kind_of_path(&p.kind)
                .map(|k| k.family)
                .unwrap_or("")
        };
        let uses_bt = self.program.periphs.iter().any(|p| fam(p) == "Bluetooth");
        let uses_154 = self.program.periphs.iter().any(|p| fam(p) == "Ieee802154");
        if uses_bt {
            self.line("/* ── 蓝牙（BLE）的芯片 HAL 契约 ──");
            self.line(" *");
            self.line(" * 方法模板直接调芯片包的 `zl_bt_*`（BT 控制器是单实例硬件，没有句柄），");
            self.line(" * 所以这里不转发，只**在编译期检查契约在不在**。 */");
            if self.opts.chip_bt {
                self.line(&format!(
                    "/* 芯片包 {chip} 的 drivers.h 声明了 ZL_BT_* ⇒ 具名状态码与 zl_bt_* 都在。 */"
                ));
            } else {
                self.line(&format!(
                    "#error \"芯片包 {chip} 没有 BLE HAL：drivers.h 缺 `ZL_BT_OK` / `ZL_BT_ERR_*` 具名错误码与 `zl_bt_ble_advertise` 声明。\""
                ));
                self.line(
                    "/* 语言层的 `Bluetooth` 就落在这套声明上（签名见 spec/stdlib.md §2.7）。",
                );
                self.line(" * 没有实现的芯片包别声明 `Bluetooth` 外设 —— 这条会在编译期把你拦住，");
                self.line(" * 而不是让链接器报 `undefined symbol: zl_bt_ble_advertise`。 */");
            }
            self.blank();
        }
        if uses_154 {
            self.line("/* ── IEEE 802.15.4 的芯片 HAL 契约 ──");
            self.line(" *");
            self.line(" * 同上：模板直接调 `zl_ieee802154_*`，这里只检查契约在不在。 */");
            if self.opts.chip_ieee802154 {
                self.line(&format!(
                    "/* 芯片包 {chip} 的 drivers.h 声明了 ZL_IEEE802154_* ⇒ 具名状态码与入口都在。 */"
                ));
            } else {
                self.line(&format!(
                    "#error \"芯片包 {chip} 没有 802.15.4 HAL：drivers.h 缺 `ZL_IEEE802154_OK` / `ZL_IEEE802154_ERR_*` 具名错误码与 `zl_ieee802154_tx_broadcast` 声明。\""
                ));
                self.line(
                    "/* 语言层的 `Ieee802154` 就落在这套声明上（签名见 spec/stdlib.md §2.7）。",
                );
                self.line(
                    " * 没有实现的芯片包别声明 `Ieee802154` 外设 —— 这条会在编译期把你拦住。 */",
                );
            }
            self.blank();
        }
        let uses_zigbee = self.program.periphs.iter().any(|p| fam(p) == "Zigbee");
        if uses_zigbee {
            self.line("/* ── Zigbee 的芯片 HAL 契约 ──");
            self.line(" *");
            self.line(
                " * 同上：模板直接调 `zl_zigbee_*`（Zigbee 栈是单实例，没有句柄），这里只检查契约在不在。 */",
            );
            if self.opts.chip_zigbee {
                self.line(&format!(
                    "/* 芯片包 {chip} 的 drivers.h 声明了 ZL_ZIGBEE_* ⇒ 具名状态码、角色码与入口都在。 */"
                ));
            } else {
                self.line(&format!(
                    "#error \"芯片包 {chip} 没有 Zigbee HAL：drivers.h 缺 `ZL_ZIGBEE_OK` / `ZL_ZIGBEE_ERR_*` / `ZL_ZIGBEE_ROLE_*` 具名码与 `zl_zigbee_start_coordinator` 声明。\""
                ));
                self.line("/* 语言层的 `Zigbee` 就落在这套声明上（签名见 spec/stdlib.md §2.7）。");
                self.line(
                    " * 注意：有 802.15.4 射频 **不等于**有 Zigbee 协议栈（前者是 PHY/MAC 底座，",
                );
                self.line(" * 后者是 ZBOSS）—— 所以这两族各有一个开关，别把它们合成一个。 */");
            }
            self.blank();
        }
        let uses_thread = self.program.periphs.iter().any(|p| fam(p) == "Thread");
        if uses_thread {
            self.line("/* ── Thread 的芯片 HAL 契约 ──");
            self.line(" *");
            self.line(
                " * 同上：模板直接调 `zl_thread_*`（OpenThread 是单实例，没有句柄），这里只检查契约在不在。 */",
            );
            if self.opts.chip_thread {
                self.line(&format!(
                    "/* 芯片包 {chip} 的 drivers.h 声明了 ZL_THREAD_* ⇒ 具名状态码、角色码与入口都在。 */"
                ));
            } else {
                self.line(&format!(
                    "#error \"芯片包 {chip} 没有 Thread HAL：drivers.h 缺 `ZL_THREAD_OK` / `ZL_THREAD_ERR_*` / `ZL_THREAD_ROLE_*` 具名码与 `zl_thread_start` 声明。\""
                ));
                self.line("/* 语言层的 `Thread` 就落在这套声明上（签名见 spec/stdlib.md §2.7）。");
                self.line(
                    " * 注意：有 802.15.4 射频 **不等于**有 OpenThread（前者是 PHY/MAC 底座，",
                );
                self.line(
                    " * 后者是协议栈）—— 所以 Zigbee 与 Thread 各有一个开关，别合成一个。 */",
                );
            }
            self.blank();
        }
    }

    /// **宿主档**：`Wifi` / `Net` 调到的芯片 HAL 在宿主上没有实现（宿主没有 WiFi 硬件，
    /// 也没有 esp_wifi / lwIP）。生成的 C 里放一组**点名停机**的桩，而不是：
    ///
    /// * **不生成**：C 会报 `call to undeclared function 'zl_wifi_scan'`（ISO C99 起不允许
    ///   隐式声明）—— 那会把"宿主档没有硬件"变成一句看不懂的 C 报错（`check-packages`
    ///   的编译门禁就是这样撞上的）；
    /// * **返回 0**：`scan` / `join` 的 0 是**成功**，那是最坏的静默错（"扫到 0 个 AP"和
    ///   "根本没扫"分不开）；
    /// * **返回错误码**：也不对 —— 那会让"宿主档"看起来像"设备出错"，而真相是"这里没有
    ///   这件硬件"。
    ///
    /// 所以桩一律 `zl_panic` 并**把话说清楚**（与宿主档读没有钩子的引脚同一条先例）。
    /// 真机档由芯片包的 `wifi.c` 提供同名实现（`emit_wifi_contract` 会检查契约在不在）。
    fn emit_host_wifi_stubs(&mut self) {
        let uses = self.program.periphs.iter().any(|p| {
            matches!(
                zl_spec::kind_of_path(&p.kind).map(|k| k.family),
                Some("Wifi") | Some("Net")
            )
        });
        if !uses {
            return;
        }
        self.line("/* ── 宿主档：WiFi 的芯片 HAL 桩（**点名停机**，不是假实现）──");
        self.line(" *");
        self.line(" * 宿主没有 WiFi 硬件，也没有 esp_wifi / lwIP —— 扫描/关联的调用序列是**芯片");
        self.line(" * 事实**，宿主档无法模拟。所以这里**绝不**返回 0（`scan`/`join` 的 0 是");
        self.line(" * 「成功」，那是最坏的静默错），一律 zl_panic 把话说清楚。");
        self.line(" * 真机档由芯片包的 `wifi.c` 提供同名实现。 */");
        self.line("uint32_t zl_wifi_scan(u8 *a, u32 b, i16 *c, u32 d, u32 *e, u32 f, u32 g) {");
        for n in ["a", "b", "c", "d", "e", "f", "g"] {
            self.line(&format!("(void){n};"));
        }
        self.line(
            "zl_panic(\"Wifi.scan：宿主档没有 WiFi 硬件（扫描序列是芯片事实，ESP32-C3 用 esp-idf 的 esp_wifi）；真机档会调芯片包 wifi.c\");",
        );
        self.line("return 0u;");
        self.line("}");
        self.line("uint32_t zl_wifi_join(const u8 *a, u32 b, const u8 *c, u32 d) {");
        for n in ["a", "b", "c", "d"] {
            self.line(&format!("(void){n};"));
        }
        self.line(
            "zl_panic(\"Wifi.join：宿主档没有 WiFi 硬件（关联序列是芯片事实）；凭据注入只在真机构建里生效\");",
        );
        self.line("return 0u;");
        self.line("}");
        self.line("uint32_t zl_wifi_ip(void) {");
        self.line(
            "zl_panic(\"Wifi.ip：宿主档没有 WiFi 硬件（没有 IP 可言；返回 0 会被误读成「未连接」）\");",
        );
        self.line("return 0u;");
        self.line("}");
        self.line("int32_t zl_wifi_rssi(void) {");
        self.line("zl_panic(\"Wifi.rssi：宿主档没有 WiFi 硬件（返回 0 会被误读成「未连接」）\");");
        self.line("return 0;");
        self.line("}");
        self.line("uint32_t zl_wifi_disconnect(void) {");
        self.line(
            "zl_panic(\"Wifi.disconnect：宿主档没有 WiFi 硬件（真机档会调 esp_wifi_disconnect）\");",
        );
        self.line("return 0u;");
        self.line("}");
        // AP + HTTP 那条（ESP32-C6 的真机档在芯片包 `wifi.c` 里实现；宿主一样没有硬件）。
        // 签名必须与 `spec/stdlib.json` 的模板逐字对上（`{0}` = 指针、`{0:len}` = 长度）。
        self.line("uint32_t zl_wifi_ap_start(const u8 *a, u32 b, const u8 *c, u32 d) {");
        for n in ["a", "b", "c", "d"] {
            self.line(&format!("(void){n};"));
        }
        self.line(
            "zl_panic(\"Wifi.ap_start：宿主档没有 WiFi 硬件（热点是芯片事实，ESP32-C6 用 esp-idf 的 esp_wifi）；真机档会调芯片包 wifi.c\");",
        );
        self.line("return 0u;");
        self.line("}");
        self.line("uint32_t zl_wifi_ap_stop(void) {");
        self.line("zl_panic(\"Wifi.ap_stop：宿主档没有 WiFi 硬件（返回 0 会被误读成「已关」）\");");
        self.line("return 0u;");
        self.line("}");
        self.line("uint32_t zl_wifi_ap_ip(void) {");
        self.line("zl_panic(\"Wifi.ap_ip：宿主档没有 WiFi 硬件（没有 IP 可言）\");");
        self.line("return 0u;");
        self.line("}");
        self.line("uint32_t zl_wifi_http_serve(const u8 *a, u32 b, u32 c) {");
        for n in ["a", "b", "c"] {
            self.line(&format!("(void){n};"));
        }
        self.line(
            "zl_panic(\"Wifi.http_serve：宿主档没有 WiFi 硬件，也没有 lwIP 的 socket（真机档阻塞在 accept 上）\");",
        );
        self.line("return 0u;");
        self.line("}");
        self.blank();
    }

    /// **宿主档**：蓝牙 / 802.15.4 的芯片 HAL 桩（**点名停机**，不是假实现）。
    ///
    /// 与 `emit_host_wifi_stubs` 同一条理由：宿主没有射频，也没有 BT 控制器 / 802.15.4
    /// 驱动。**绝不返回 0** —— `ble_advertise` / `tx_broadcast` 的 0 是"真的做了"，
    /// 返回 0 会让宿主档看起来像"广播开了、帧发了"。一律 `zl_panic` 把话说清楚。
    fn emit_host_radio_stubs(&mut self) {
        let fam = |p: &zl_mir::Periph| {
            zl_spec::kind_of_path(&p.kind)
                .map(|k| k.family)
                .unwrap_or("")
        };
        let uses_bt = self.program.periphs.iter().any(|p| fam(p) == "Bluetooth");
        let uses_154 = self.program.periphs.iter().any(|p| fam(p) == "Ieee802154");
        if uses_bt {
            self.line("/* ── 宿主档：蓝牙的芯片 HAL 桩（点名停机）──");
            self.line(
                " * 宿主没有 BT 控制器。**绝不返回 0**：`ble_advertise` 的 0 是「广播开了」，",
            );
            self.line(" * 那会让「宿主档」看起来像「手机能扫到」。真机档由芯片包 bt.c 实现。 */");
            self.line("uint32_t zl_bt_ble_advertise(const u8 *a, u32 b) {");
            for n in ["a", "b"] {
                self.line(&format!("(void){n};"));
            }
            self.line(
                "zl_panic(\"Bluetooth.ble_advertise：宿主档没有 BT 硬件（广播是芯片事实，ESP32-C6 用 Bluedroid）；真机档会调芯片包 bt.c\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.line("uint32_t zl_bt_advertising(void) {");
            self.line(
                "zl_panic(\"Bluetooth.advertising：宿主档没有 BT 硬件（返回 0 会被误读成「没在广播」）\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.line("uint32_t zl_bt_stop(void) {");
            self.line("zl_panic(\"Bluetooth.stop：宿主档没有 BT 硬件（没有广播可停）\");");
            self.line("return 0u;");
            self.line("}");
            self.blank();
        }
        if uses_154 {
            self.line("/* ── 宿主档：802.15.4 的芯片 HAL 桩（点名停机）──");
            self.line(" * 宿主没有 802.15.4 射频。**绝不返回 0**：`tx_broadcast` 的 0 是「帧真的发完了」。 */");
            self.line("uint32_t zl_ieee802154_tx_broadcast(const u8 *a, u32 b) {");
            for n in ["a", "b"] {
                self.line(&format!("(void){n};"));
            }
            self.line(
                "zl_panic(\"Ieee802154.tx_broadcast：宿主档没有 802.15.4 射频（发送是芯片事实，ESP32-C6 用 esp_ieee802154）；真机档会调芯片包 ieee802154.c\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.line("uint32_t zl_ieee802154_channel(void) {");
            self.line(
                "zl_panic(\"Ieee802154.channel：宿主档没有 802.15.4 射频（返回 0 会被误读成「有效信道」）\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.blank();
        }
        let uses_zigbee = self.program.periphs.iter().any(|p| fam(p) == "Zigbee");
        if uses_zigbee {
            self.line("/* ── 宿主档：Zigbee 的芯片 HAL 桩（点名停机）──");
            self.line(" * 宿主没有 802.15.4 射频、也没有 ZBOSS 协议栈。**绝不返回 0**：");
            self.line(
                " * `start_coordinator` 的 0 是「栈起来了」，返回 0 会让宿主档看起来像已经建了网。 */",
            );
            self.line("uint32_t zl_zigbee_start_coordinator(void) {");
            self.line(
                "zl_panic(\"Zigbee.start_coordinator：宿主档没有 Zigbee 协议栈（建网是芯片事实，ESP32-C6 用 ZBOSS）；真机档会调芯片包 zigbee.c\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.line("uint32_t zl_zigbee_role(void) {");
            self.line(
                "zl_panic(\"Zigbee.role：宿主档没有 Zigbee 协议栈（返回 0 会被误读成「没开始」，那是合法值）\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.line("uint32_t zl_zigbee_pan_id(void) {");
            self.line(
                "zl_panic(\"Zigbee.pan_id：宿主档没有 Zigbee 协议栈（返回 0 会被误读成「还没有网」）\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.line("uint32_t zl_zigbee_channel(void) {");
            self.line(
                "zl_panic(\"Zigbee.channel：宿主档没有 Zigbee 协议栈（返回 0 会被误读成「还没有网」）\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.blank();
        }
        let uses_thread = self.program.periphs.iter().any(|p| fam(p) == "Thread");
        if uses_thread {
            self.line("/* ── 宿主档：Thread 的芯片 HAL 桩（点名停机）──");
            self.line(" * 宿主没有 802.15.4 射频、也没有 OpenThread。**绝不返回 0**：");
            self.line(
                " * `start` 的 0 是「栈起来了」，`role` 的 0 是「没开始」，两者都是合法值 —— ",
            );
            self.line(" * 返回 0 会让宿主档看起来像「已经起来但还没入网」。 */");
            self.line("uint32_t zl_thread_start(void) {");
            self.line(
                "zl_panic(\"Thread.start：宿主档没有 OpenThread（起栈是芯片事实，ESP32-C6 用 libopenthread.a）；真机档会调芯片包 thread.c\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.line("uint32_t zl_thread_role(void) {");
            self.line(
                "zl_panic(\"Thread.role：宿主档没有 OpenThread（返回 0 = 没开始，是个合法值，会被误读）\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.line("uint32_t zl_thread_rloc(void) {");
            self.line(
                "zl_panic(\"Thread.rloc：宿主档没有 OpenThread（返回 0 会被误读成「还没分配 RLOC16」）\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.line("uint32_t zl_thread_channel(void) {");
            self.line(
                "zl_panic(\"Thread.channel：宿主档没有 OpenThread（返回 0 会被误读成「没有信道」）\");",
            );
            self.line("return 0u;");
            self.line("}");
            self.blank();
        }
    }

    fn emit_bus_glue(&mut self) {
        // 没有芯片包 ⇒ 没有 `*_pin` 可落（也没有 `drivers.h`）：保持"缺符号"的老行为，
        // 不假装支持。
        if !self.opts.chip_registers {
            return;
        }
        let periphs = self.program.periphs.clone();
        if periphs.is_empty() {
            return;
        }
        let fam = |p: &zl_mir::Periph| {
            zl_spec::kind_of_path(&p.kind)
                .map(|k| k.family)
                .unwrap_or("")
        };
        let has_i2c = periphs.iter().any(|p| fam(p) == "I2c");
        let has_spi = periphs.iter().any(|p| fam(p) == "Spi");
        if !has_i2c && !has_spi {
            return;
        }
        self.line("/* ── 总线 glue：语言层句柄 → 芯片侧引脚函数（I²C / SPI）──");
        self.line(" *");
        self.line(
            " * 语言层方法模板是**句柄式**的（`zl_i2c_write(ZL_PERIPH_bus, …)`，spec/stdlib.json），",
        );
        self.line(" * 宿主档由假总线实现（`zl_rt_host.c`）；芯片包按**引脚**实现（drivers.h）。");
        self.line(
            " * 这一层把 `h` 翻成 `zl_pins[h]`（`periph … on <引脚>` 的 port/bit）再调 `*_pin(…)`。",
        );
        self.line(" *");
        self.line(
            " * **I²C 只写一根线（SCL）**：`on chip.pb6` 就是 SCL；SDA 由驱动按 SCL 选定的总线",
        );
        self.line(
            " * 一起配（drivers.h「引脚即总线」），与 spec/stdlib.md §2.3「`on` 只能写一个脚、",
        );
        self.line(" * 引脚复用与配对归芯片包驱动」一致 —— 语言层不接第二种写法。");
        self.line(" *");
        self.line(" * **错误一律有名**：芯片侧返回具名错误码，这里逐条映射成语言层的联合变体；");
        self.line(" * 映射不到的一律落到 `Timeout`（保守映射）—— **绝不静默当 `Ok`**。");
        self.line(" */");
        if has_i2c {
            self.emit_i2c_glue(&periphs);
        }
        if has_spi {
            self.emit_spi_glue(&periphs);
        }
    }

    fn emit_i2c_glue(&mut self, periphs: &[zl_mir::Periph]) {
        let fam = |p: &zl_mir::Periph| {
            zl_spec::kind_of_path(&p.kind)
                .map(|k| k.family)
                .unwrap_or("")
        };
        self.line(
            "/* 语言层 `I2cResult = Ok | Nack | Timeout | ArbitrationLost` 的判别值 = spec 的",
        );
        self.line(
            " * **声明序**（spec/stdlib.json 的 `ret`）；宿主档 zl_rt_host.c 用同一套数字。 */",
        );
        self.line("#define ZL_I2C_TAG_OK 0u");
        self.line("#define ZL_I2C_TAG_NACK 1u");
        self.line("#define ZL_I2C_TAG_TIMEOUT 2u");
        self.line("#define ZL_I2C_TAG_ARBITRATION_LOST 3u");
        self.line(
            "/* 下面这层的**前置条件**：`ZL_I2C_*` 错误码是引脚函数契约的一部分（drivers.h 与",
        );
        self.line(" * 签名一起给出）。缺它们的芯片包 = 没有 I²C 主机驱动 —— 给一句**能读懂的**");
        self.line(" * 编译期错误，而不是一屏 `use of undeclared identifier`。 */");
        let cond = I2C_CONTRACT
            .iter()
            .map(|c| format!("defined({c})"))
            .collect::<Vec<_>>()
            .join(" && ");
        self.line(&format!("#if {cond}"));
        self.line("#define ZL_HAS_I2C_DRIVER 1 /* 给 `zl_main` 的总线初始化用（同一个判据）*/");
        self.line("/* 每个句柄的 SCL 速率（Hz）：`speed = Standard` 100 kHz / `Fast` 400 kHz；");
        self.line(" * 0 = 声明里没写 `speed` ⇒ 初始化时点名停机（不默认一个总线速率）。 */");
        self.line("static const u32 zl_i2c_hz[] = {");
        self.indent += 1;
        for p in periphs.iter() {
            let hz = match p.i2c_hz {
                Some(h) if fam(p) == "I2c" => format!("{h}u"),
                _ => "0u".to_string(),
            };
            self.line(&format!("{hz}, /* {} */", p.name));
        }
        self.indent -= 1;
        self.line("};");
        self.line("static void zl_i2c_need(int h) {");
        self.indent += 1;
        self.line("if (h < 0 || (unsigned)h >= ZL_PIN_COUNT)");
        self.line("  zl_panic(\"I2C 句柄越界（生成的 ZL_PERIPH_* 常量不对？）\");");
        self.line("if ((zl_kind_flags[h] & ZL_KIND_I2C) == 0u)");
        self.line(
            "  zl_panic(\"这个句柄不是 I2c 外设：真机档的 I2C 调用只能落在 `I2c.Master` 上\");",
        );
        self.line("if (zl_pins[h].port == 0xFFu)");
        self.line(
            "  zl_panic(\"I2C 句柄没有绑定引脚：真机档要写 `on chip.pb6`（PB6 = I2C1 的 SCL；\"",
        );
        self.line("            \"SDA 由驱动按 SCL 一起配）\");");
        self.indent -= 1;
        self.line("}");
        self.line("static void zl_i2c_addr(u8 addr) {");
        self.indent += 1;
        self.line("if (addr > 0x7Fu)");
        self.line("  zl_panic(\"I2C 地址必须是 7 位（0..=0x7F）：10 位地址今天语言层不支持，\"");
        self.line("            \"也不静默截断\");");
        self.indent -= 1;
        self.line("}");
        self.line("/* 芯片侧具名错误码 → 语言层四个变体。**逐条列出**（不写 `default` 兜住）");
        self.line(" * ⇒ 芯片包新增一个码而这里没跟进时，这条映射会在审阅/断言里立刻暴露；");
        self.line(" * 末尾仍留 `default`，是为了「新码也绝不落到 Ok」这条底线。 */");
        self.line("static u8 zl_i2c_tag(int rc) {");
        self.indent += 1;
        self.line("switch (rc) {");
        self.indent += 1;
        self.line("case ZL_I2C_OK: return ZL_I2C_TAG_OK;");
        self.line("/* 从机没应答：地址阶段 / 数据阶段 */");
        self.line("case ZL_I2C_ERR_NACK_ADDR:");
        self.line("case ZL_I2C_ERR_NACK_DATA: return ZL_I2C_TAG_NACK;");
        self.line("/* 仲裁丢失（多主机同时发起）*/");
        self.line("case ZL_I2C_ERR_ARLO: return ZL_I2C_TAG_ARBITRATION_LOST;");
        self.line("/* 每个等待点的超时 */");
        self.line("case ZL_I2C_ERR_TIMEOUT_BUSY:");
        self.line("case ZL_I2C_ERR_TIMEOUT_START:");
        self.line("case ZL_I2C_ERR_TIMEOUT_ADDR:");
        self.line("case ZL_I2C_ERR_TIMEOUT_TXE:");
        self.line("case ZL_I2C_ERR_TIMEOUT_BTF:");
        self.line("case ZL_I2C_ERR_TIMEOUT_RXNE:");
        self.line("case ZL_I2C_ERR_TIMEOUT_STOP: return ZL_I2C_TAG_TIMEOUT;");
        self.line(
            "/* **保守映射**：这四个变体表达不出下面这五个码，但它们都表示「这次事务没成功」",
        );
        self.line(" * —— 归到 `Timeout`（四个变体里最接近的），**绝不静默当 `Ok`**。");
        self.line(" *   no-bus     引脚不是这条总线的 SCL（源码写错了脚）");
        self.line(" *   not-init   没有先 zl_i2c_init_pin（启动初始化没跑到）");
        self.line(" *   bad-hz     速率不可表示（speed 被改成不支持的取值）");
        self.line(" *   bus-error  SR1.BERR：起始/停止字节位置错（干扰）");
        self.line(" *   overrun    SR1.OVR：接收溢出（我方读得太慢） */");
        self.line("case ZL_I2C_ERR_NO_BUS:");
        self.line("case ZL_I2C_ERR_NOT_INIT:");
        self.line("case ZL_I2C_ERR_HZ:");
        self.line("case ZL_I2C_ERR_BERR:");
        self.line("case ZL_I2C_ERR_OVR: return ZL_I2C_TAG_TIMEOUT;");
        self.line("/* 未知码（芯片包新增了码而这里没跟进）：仍然走 Timeout，绝不返回 Ok */");
        self.line("default: return ZL_I2C_TAG_TIMEOUT;");
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        self.line("static u16 zl_i2c_len(u32 n) {");
        self.indent += 1;
        self.line("if (n > 0xFFFFu)");
        self.line("  zl_panic(\"I2C 事务长度超过芯片驱动的上限（65535 字节）—— 不静默截断\");");
        self.line("return (u16)n;");
        self.indent -= 1;
        self.line("}");
        self.line("static void zl_i2c_pins_init(void) {");
        self.indent += 1;
        self.line("for (unsigned i = 0; i < ZL_PIN_COUNT; i++) {");
        self.indent += 1;
        self.line("if ((zl_kind_flags[i] & ZL_KIND_I2C) == 0u) continue;");
        self.line("if (zl_i2c_hz[i] == 0u)");
        self.line(
            "  zl_panic(\"I2C 外设没有声明 `speed`：写 `I2c.Master(speed = Standard | Fast)`\"",
        );
        self.line("            \"（真机档不猜总线速率）\");");
        self.line("zl_i2c_need((int)i);");
        self.line("zl_i2c_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_i2c_hz[i]);");
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        self.line("zl_any zl_i2c_write(int h, u8 addr, const u8 *p, u32 n) {");
        self.indent += 1;
        self.line("zl_i2c_need(h);");
        self.line("zl_i2c_addr(addr);");
        self.line("return (zl_any){ .tag = zl_i2c_tag(zl_i2c_write_pin(");
        self.line("                    zl_pins[h].port, zl_pins[h].bit, addr, p, zl_i2c_len(n))),");
        self.line("                .payload = 0 };");
        self.indent -= 1;
        self.line("}");
        self.line("zl_any zl_i2c_read(int h, u8 addr, u8 *r, u32 rn) {");
        self.indent += 1;
        self.line("zl_i2c_need(h);");
        self.line("zl_i2c_addr(addr);");
        self.line("return (zl_any){ .tag = zl_i2c_tag(zl_i2c_read_pin(");
        self.line(
            "                    zl_pins[h].port, zl_pins[h].bit, addr, r, zl_i2c_len(rn))),",
        );
        self.line("                .payload = 0 };");
        self.indent -= 1;
        self.line("}");
        self.line("zl_any zl_i2c_write_read(int h, u8 addr, const u8 *w, u32 wn, u8 *r, u32 rn) {");
        self.indent += 1;
        self.line("zl_i2c_need(h);");
        self.line("zl_i2c_addr(addr);");
        self.line("return (zl_any){ .tag = zl_i2c_tag(zl_i2c_write_read_pin(");
        self.line(
            "                    zl_pins[h].port, zl_pins[h].bit, addr, w, zl_i2c_len(wn), r,",
        );
        self.line("                    zl_i2c_len(rn))),");
        self.line("                .payload = 0 };");
        self.indent -= 1;
        self.line("}");
        self.line("bool zl_i2c_probe(int h, u8 addr) {");
        self.indent += 1;
        self.line("int rc;");
        self.line("zl_i2c_need(h);");
        self.line("zl_i2c_addr(addr);");
        self.line("rc = zl_i2c_probe_pin(zl_pins[h].port, zl_pins[h].bit, addr);");
        self.line("/* 1 = 有应答、0 = NACK（真实的无应答）。负数是**别的**失败（引脚不对 /");
        self.line(" * 未初始化 / 总线错误）—— 语言层 `probe` 只有 bool、没有错误通道 ⇒");
        self.line(" * 点名停机，而不是把「没测成」说成「没器件」。 */");
        self.line("if (rc < 0) zl_panic(zl_i2c_error_name(rc));");
        self.line("return rc != 0;");
        self.indent -= 1;
        self.line("}");
        self.line("#else");
        self.line("#error \"这个芯片包没有 I2C 主机驱动：drivers.h 缺 ZL_I2C_* 错误码（真机档的 `I2c.Master` 需要芯片包实现 zl_i2c_*_pin 并给出具名错误码）\"");
        self.line("#endif");
        self.blank();
    }

    fn emit_spi_glue(&mut self, periphs: &[zl_mir::Periph]) {
        let fam = |p: &zl_mir::Periph| {
            zl_spec::kind_of_path(&p.kind)
                .map(|k| k.family)
                .unwrap_or("")
        };
        self.line("/* `ZL_SPI_OK` / `zl_spi_error_name()` 与 I²C 一样是引脚函数契约的一部分；");
        self.line(" * 缺它们的芯片包 = 没有 SPI 主机驱动 ⇒ 给一句能读懂的编译期错误。 */");
        self.line("#if defined(ZL_SPI_OK)");
        self.line("#define ZL_HAS_SPI_DRIVER 1 /* 给 `zl_main` 的总线初始化用（同一个判据）*/");
        self.line("/* 每个句柄的 SCLK 频率（Hz）与模式（0..3）。0 / 255 = 声明里没写 ⇒ 点名停机");
        self.line(
            " * （真机档不猜：hz 决定从机器件能不能跟上，mode 决定相位，猜错就是静默错）。 */",
        );
        self.line("static const u32 zl_spi_hz[] = {");
        self.indent += 1;
        for p in periphs.iter() {
            let hz = match p.hz {
                Some(h) if fam(p) == "Spi" => format!("{h}u"),
                _ => "0u".to_string(),
            };
            self.line(&format!("{hz}, /* {} */", p.name));
        }
        self.indent -= 1;
        self.line("};");
        self.line("static const u8 zl_spi_mode[] = {");
        self.indent += 1;
        for p in periphs.iter() {
            let mode = match p.spi_mode {
                Some(m) if fam(p) == "Spi" => format!("{m}u"),
                _ => "0xFFu".to_string(),
            };
            self.line(&format!("{mode}, /* {} */", p.name));
        }
        self.indent -= 1;
        self.line("};");
        self.line("static void zl_spi_need(int h) {");
        self.indent += 1;
        self.line("if (h < 0 || (unsigned)h >= ZL_PIN_COUNT)");
        self.line("  zl_panic(\"SPI 句柄越界（生成的 ZL_PERIPH_* 常量不对？）\");");
        self.line("if ((zl_kind_flags[h] & ZL_KIND_SPI) == 0u)");
        self.line(
            "  zl_panic(\"这个句柄不是 Spi 外设：真机档的 SPI 调用只能落在 `Spi.Master` 上\");",
        );
        self.line("if (zl_pins[h].port == 0xFFu)");
        self.line(
            "  zl_panic(\"SPI 句柄没有绑定引脚：真机档要写 `on chip.pa5`（PA5 = SPI1 的 SCK；\"",
        );
        self.line("            \"MOSI/MISO 由驱动一起配）\");");
        self.indent -= 1;
        self.line("}");
        self.line("static void zl_spi_pins_init(void) {");
        self.indent += 1;
        self.line("for (unsigned i = 0; i < ZL_PIN_COUNT; i++) {");
        self.indent += 1;
        self.line("if ((zl_kind_flags[i] & ZL_KIND_SPI) == 0u) continue;");
        self.line("if (zl_spi_hz[i] == 0u)");
        self.line("  zl_panic(\"SPI 外设没有声明 `hz`（SCLK 频率）：写\"");
        self.line("            \" `Spi.Master(mode = 0, hz = 1_000_000)`\");");
        self.line("if (zl_spi_mode[i] > 3u)");
        self.line(
            "  zl_panic(\"SPI 外设没有声明 `mode`（0..3）：写 `Spi.Master(mode = 0, hz = …)`\");",
        );
        self.line("zl_spi_need((int)i);");
        self.line(
            "/* `lsb_first = 0`：语言层没有位序配置 ⇒ MSB first（SPI_CR1.LSBFIRST 的复位值）*/",
        );
        self.line(
            "zl_spi_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_spi_hz[i], zl_spi_mode[i], 0u);",
        );
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        self.line("static u16 zl_spi_len(u32 n) {");
        self.indent += 1;
        self.line("if (n > 0xFFFFu)");
        self.line("  zl_panic(\"SPI 事务长度超过芯片驱动的上限（65535 字节）—— 不静默截断\");");
        self.line("return (u16)n;");
        self.indent -= 1;
        self.line("}");
        self.line("void zl_spi_transfer(int h, const u8 *w, u32 wn, u8 *r, u32 rn) {");
        self.indent += 1;
        self.line("int rc;");
        self.line("zl_spi_need(h);");
        self.line(
            "/* 契约（spec/stdlib.json 的 `Spi.transfer` 文档）：长度取**两个缓冲里较短的那个**，",
        );
        self.line(" * 与宿主档假总线的行为一致。 */");
        self.line("rc = zl_spi_transfer_pin(zl_pins[h].port, zl_pins[h].bit, w, r,");
        self.line("                        zl_spi_len(wn < rn ? wn : rn));");
        self.line("/* 语言层 `transfer` 的返回类型是 `()`（没有错误通道）⇒ 失败**点名停机**：");
        self.line(" * 静默返回半截 MISO 比停机更糟（调用方会把 0 当成器件数据）。 */");
        self.line("if (rc != ZL_SPI_OK) zl_panic(zl_spi_error_name(rc));");
        self.indent -= 1;
        self.line("}");
        self.line("void zl_spi_write(int h, const u8 *w, u32 n) {");
        self.indent += 1;
        self.line("int rc;");
        self.line("zl_spi_need(h);");
        self.line("rc = zl_spi_write_pin(zl_pins[h].port, zl_pins[h].bit, w, zl_spi_len(n));");
        self.line("if (rc != ZL_SPI_OK) zl_panic(zl_spi_error_name(rc));");
        self.indent -= 1;
        self.line("}");
        self.line("#else");
        self.line("#error \"这个芯片包没有 SPI 主机驱动：drivers.h 缺 ZL_SPI_OK（真机档的 `Spi.Master` 需要芯片包实现 zl_spi_*_pin 并给出具名错误码）\"");
        self.line("#endif");
        self.blank();
    }

    fn emit_main_bare(&mut self) {
        self.line("/* ── 真机档：main 上下文调度循环（节拍来自 SysTick） ── */");
        self.line("int zl_main(void) {");
        self.indent += 1;
        if let Some((hse, sysclk, num, den, latency)) = self.opts.clock {
            // 时钟配置来自板级包（晶振）与芯片包（上限）；数值在此显式落到宏，便于审阅。
            //
            // **整数倍频的文本逐字保持原样**（`× PLL9`）：这行会进 `main.c`，改一个字
            // 都会让所有真机档产物不可对拍（零行为变化的口径）。分数倍频才换写法
            // （`×25/2` 比 `×12.5` 更不容易被读成整数），今天没有板子用到它。
            let pll = if den == 1 {
                format!("× PLL{num}")
            } else {
                format!("× {num}/{den}")
            };
            self.line(&format!(
                "/* 时钟：HSE {hse} Hz {pll} → SYSCLK {sysclk} Hz（Flash 等待周期 {latency}） */"
            ));
            self.line("zl_clock_init();");
        }
        self.line("zl_rt_init(); /* 初始化 SysTick 1ms 节拍 */");
        if self.opts.chip_registers && !self.program.periphs.is_empty() {
            self.line("zl_rt_set_gpio_hook(zl_gpio_hook);");
            if self.needs_gpio_read_hook() {
                self.line("zl_rt_set_gpio_read_hook(zl_gpio_read_hook_fn); /* 读输入数据寄存器 */");
            }
            self.line("zl_pins_init(); /* 使能时钟并按种类把绑定引脚配成输出/输入 */");
            // PWM 钩子只在**真有一个 `Pwm` 外设**时安装（`Spi` 的 `hz` 不是定时器频率，
            // 见上面 `is_pwm` 的注释）
            if self.program.periphs.iter().any(|p| {
                p.hz.is_some() && zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("Pwm")
            }) {
                self.line("zl_rt_set_pwm_hook(zl_pwm_hook);");
                self.line("zl_pwm_pins_init(); /* 配置定时器通道与引脚复用 */");
            }
            if self
                .program
                .periphs
                .iter()
                .any(|p| zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("AnalogIn"))
            {
                self.line("zl_rt_set_analog_hook(zl_adc_hook);");
                self.line("zl_adc_pins_init(); /* 引脚配模拟输入并校准 ADC */");
            }
            if self
                .program
                .periphs
                .iter()
                .any(|p| zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("Uart"))
            {
                self.line("zl_uart_pins_init(); /* 配置 USART 引脚/波特率并安装驱动 */");
            }
            // 总线：**先把总线配起来**（选总线、配时钟/模式），任务里的
            // `zl_i2c_*` / `zl_spi_*` 才不会落到 `not-init` 的具名错误上。
            if self
                .program
                .periphs
                .iter()
                .any(|p| zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("I2c"))
            {
                // 用 glue 里定义的判据包一层：没有 I²C 驱动的芯片包由那边 `#error` 点名，
                // 这里就不再叠一条 `call to undeclared function`。
                self.line0("#if defined(ZL_HAS_I2C_DRIVER)");
                self.line(
                    "zl_i2c_pins_init(); /* 按 SCL 引脚选总线、按 speed 配时钟（SWRST 一次）*/",
                );
                self.line0("#endif");
            }
            if self
                .program
                .periphs
                .iter()
                .any(|p| zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("Spi"))
            {
                self.line0("#if defined(ZL_HAS_SPI_DRIVER)");
                self.line("zl_spi_pins_init(); /* 按 SCK 引脚选总线、配 mode 与 SCLK 分频 */");
                self.line0("#endif");
            }
        }
        for irq in &self.program.irqs {
            self.line(&format!(
                "zl_rt_register_irq(ZL_IRQ_{}, zl_irq_{});",
                irq.name, irq.name
            ));
        }
        // 语言层 `fn main()`：**上电执行一次**，然后才进调度循环。
        //
        // 以前真机档只调度任务/中断，`zl_fn_main` 只有定义、没有调用点 ⇒ `fn main`
        // 在真机档是死代码（`--gc-sections` 直接回收；docs/15 S53）。顺序：时钟、
        // 节拍、引脚/总线初始化、中断登记之后，第一次任务节拍之前 —— 用户的上电
        // 初始化看得见配好的外设，也不会被 `every` 抢在前面。只调一次，不进循环。
        if self
            .program
            .fns
            .iter()
            .any(|f| f.prefix.is_empty() && f.name == "main" && f.params.is_empty())
        {
            self.line("zl_fn_main(); /* 语言层 fn main()：上电执行一次（早于第一轮任务） */");
        }
        self.line("u32 zl_last = 0xFFFFFFFFu;");
        self.line("for (;;) {");
        self.indent += 1;
        self.line("u32 zl_now_tick = zl_tick_ms;");
        self.line("if (zl_now_tick == zl_last) continue;");
        self.line("zl_last = zl_now_tick;");
        self.emit_tick_body(false);
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        self.blank();
    }

    /// 一轮节拍里要做的事（宿主与真机共用；`inject_irqs` 仅宿主档）。
    fn emit_tick_body(&mut self, inject_irqs: bool) {
        let _ = inject_irqs;
        self.line("zl_rt_tick();");
        let handlers: Vec<(String, String)> = self
            .program
            .handlers
            .iter()
            .map(|h| (h.handle.clone(), h.event.clone()))
            .collect();
        let check_ev = !self.opts.release && !self.program.invariants.is_empty();
        for (handle, event) in &handlers {
            match self.event_poll(handle, event) {
                Some(poll) => {
                    let call = if check_ev {
                        format!(
                            "{{ {}(); zl_check_invariants(); }}",
                            self.event_c_name(handle, event)
                        )
                    } else {
                        format!("{}();", self.event_c_name(handle, event))
                    };
                    self.line(&format!("if ({poll}) {call}"));
                }
                None => {
                    self.diags.push(
                        Diagnostic::new("E8002")
                            .arg("what", format!("事件 {handle}.{event} 的轮询")),
                    );
                }
            }
        }
        let injected: Vec<(String, u64)> = self
            .opts
            .irqs
            .iter()
            .filter(|(name, _)| self.program.irq_index(name).is_some())
            .cloned()
            .collect();
        if inject_irqs && !injected.is_empty() {
            self.line("/* 宿主档：中断按脚本注入（真机档由硬件触发） */");
            for (name, period) in &injected {
                if *period <= 1 {
                    self.line(&format!("zl_irq_raise(ZL_IRQ_{name});"));
                } else {
                    self.line(&format!(
                        "if (zl_now_tick % {period}u == 0u) zl_irq_raise(ZL_IRQ_{name});"
                    ));
                }
            }
        }
        let check = !self.opts.release && !self.program.invariants.is_empty();
        let tasks: Vec<(String, u64, bool)> = self
            .program
            .tasks
            .iter()
            .map(|t| (t.name.clone(), t.period_ms, t.oneshot))
            .collect();
        // **调度判据必须用本节拍开头锁存的 `zl_now_tick`，不能用 live 的 `zl_tick_ms`**
        // （docs/15 S71）。真机档的 `zl_main` 是：
        //     u32 zl_now_tick = zl_tick_ms;   ← 锁存
        //     …事件轮询…
        //     if (zl_now_tick % period == 0) task_b();
        // 若这里读 live 的 `zl_tick_ms`，前面任何一个任务/事件处理器**跨过 tick 整点**
        // （真板实测：500ms 任务里 2.5ms 的串口输出）都会让后面的任务看到
        // `1000 + δ`，`% 1000 != 0` ⇒ 同一 tick 上后面的任务被**整段跳过**。
        // 锁存之后，一个节拍里所有任务看到的是同一个时刻，与"这一拍该跑谁"无关。
        for (i, (name, period, oneshot)) in tasks.iter().enumerate() {
            if *oneshot {
                self.line(&format!(
                    "if (!zl_after_done_{i} && zl_now_tick >= {period}u) {{ zl_after_done_{i} = true; {name}();{cc} }}",
                    cc = if check { " zl_check_invariants();" } else { "" }
                ));
            } else if *period <= 1 {
                self.line(&format!("{name}();"));
            } else if check {
                self.line(&format!(
                    "if (zl_now_tick % {period}u == 0u) {{ {name}(); zl_check_invariants(); }}"
                ));
            } else {
                self.line(&format!("if (zl_now_tick % {period}u == 0u) {name}();"));
            }
        }
        for (i, _) in self.program.stalls.iter().enumerate() {
            self.line(&format!("zl_stall_check_{i}();"));
        }
    }

    fn emit_main_host(&mut self) {
        self.line("/* ── 宿主主循环 ── */");
        self.stage = Stage::Main;
        self.line("int main(void) {");
        self.indent += 1;
        self.line("zl_rt_init();");
        // 登记 UART（宿主档据此按时间产生接收事件）
        let uarts: Vec<String> = self
            .program
            .periphs
            .iter()
            .filter(|p| zl_spec::kind_of_path(&p.kind).map(|k| k.family) == Some("Uart"))
            .map(|p| periph_name(&p.name))
            .collect();
        for u in &uarts {
            self.line(&format!("zl_rt_register_uart({u});"));
        }
        let irqs: Vec<(String, u8)> = self
            .program
            .irqs
            .iter()
            .map(|i| (i.name.clone(), i.priority))
            .collect();
        if !irqs.is_empty() {
            self.line("/* 登记中断服务程序 */");
        }
        let _ = &irqs;
        for irq in &self.program.irqs {
            self.line(&format!(
                "zl_rt_register_irq(ZL_IRQ_{}, zl_irq_{});",
                irq.name, irq.name
            ));
        }
        // 语言层 `fn main()`：与真机档一致 —— **上电执行一次**，早于第一轮任务/节拍。
        //
        // 以前宿主档只跑节拍循环，`zl_fn_main` 只有定义、没有调用点 ⇒ `zl build --run`
        // 根本不执行 `fn main`（task-65 的 `as` 窄化 e2e 才发现：生成的 C 里有检查、
        // 但 `zl_fn_main` 是死代码、链接期被丢掉）。测试模式（`zl test`）仍不跑 `fn main`，
        // 只按 test 序列执行 —— 那是 `zl test` 的既定语义。
        if !self.opts.tests
            && self
                .program
                .fns
                .iter()
                .any(|f| f.prefix.is_empty() && f.name == "main" && f.params.is_empty())
        {
            self.line("zl_fn_main(); /* 语言层 fn main()：上电执行一次（早于第一轮任务） */");
        }
        // 节拍主体抽成函数：**主循环与 `step(dt)` 共用同一份**（两处各写一遍必然漂移）。
        // 它在发射顺序上晚于 `int main`，所以缓冲到 `pre_main`，最后拼到 main 之前
        // （C 要求先声明后使用，而测试序列会调 `zl_step_ms`）。
        let ticks = self.opts.ticks;
        self.stage = Stage::Pre;
        self.line("static void zl_tick_body(void) {");
        self.indent += 1;
        self.line("zl_rt_tick(); /* 节拍钩子：产生时间驱动的事件 */");
        // 事件轮询（在任务之前：本轮事件先被处理）
        let handlers: Vec<(String, String)> = self
            .program
            .handlers
            .iter()
            .map(|h| (h.handle.clone(), h.event.clone()))
            .collect();
        let check_ev = !self.opts.release && !self.program.invariants.is_empty();
        for (handle, event) in &handlers {
            match self.event_poll(handle, event) {
                Some(poll) => {
                    let call = if check_ev {
                        format!(
                            "{{ {}(); zl_check_invariants(); }}",
                            self.event_c_name(handle, event)
                        )
                    } else {
                        format!("{}();", self.event_c_name(handle, event))
                    };
                    self.line(&format!("if ({poll}) {call}"));
                }
                None => {
                    self.diags.push(
                        Diagnostic::new("E8002")
                            .arg("what", format!("事件 {handle}.{event} 的轮询")),
                    );
                }
            }
        }
        // 宿主档：中断按脚本注入（真机档由硬件触发）
        let injected: Vec<(String, u64)> = self
            .opts
            .irqs
            .iter()
            .filter(|(name, _)| self.program.irq_index(name).is_some())
            .cloned()
            .collect();
        if !injected.is_empty() {
            self.line("/* 宿主档：中断按脚本注入 */");
        }
        for (name, period) in &injected {
            if *period <= 1 {
                self.line(&format!("zl_irq_raise(ZL_IRQ_{name});"));
            } else {
                self.line(&format!(
                    "if (zl_tick_ms % {period}u == 0u) zl_irq_raise(ZL_IRQ_{name});"
                ));
            }
        }
        let check = !self.opts.release && !self.program.invariants.is_empty();
        let tasks: Vec<(String, u64, bool)> = self
            .program
            .tasks
            .iter()
            .map(|t| (t.name.clone(), t.period_ms, t.oneshot))
            .collect();
        if tasks.is_empty() {
            self.line("/* 无周期任务 */");
        }
        // 宿主档这里**保留** live 的 `zl_tick_ms`（与真机档的 `zl_now_tick` 相对）：
        // `zl_tick_body()` 由 `for (zl_tick_ms = 0; …)` 或 `zl_step_ms()` **同步**调用，
        // 函数体里没有任何路径推进它（宿主档的延时不会推进虚拟节拍）⇒ 一拍之内
        // 读到的永远是同一个值，不存在"前一个任务跨整点、后一个任务被跳过"。
        // 真机档的 `zl_tick_ms` 由 SysTick 异步改写，才需要 `emit_tick_body` 里的锁存。
        for (i, (name, period, oneshot)) in tasks.iter().enumerate() {
            if *oneshot {
                // `after D`：相对启动时刻触发一次
                self.line(&format!(
                    "if (!zl_after_done_{i} && zl_tick_ms >= {period}u) {{ zl_after_done_{i} = true; {name}();{check_call} }}",
                    check_call = if check { " zl_check_invariants();" } else { "" }
                ));
            } else if *period <= 1 {
                self.line(&format!("{name}();"));
                if check {
                    self.line("zl_check_invariants();");
                }
            } else if check {
                self.line(&format!(
                    "if (zl_tick_ms % {period}u == 0u) {{ {name}(); zl_check_invariants(); }}"
                ));
            } else {
                self.line(&format!("if (zl_tick_ms % {period}u == 0u) {name}();"));
            }
        }
        for (i, _) in self.program.stalls.iter().enumerate() {
            self.line(&format!("zl_stall_check_{i}();"));
        }
        self.indent -= 1;
        self.line("}");
        // `step(dt)`：只推进**虚拟时间**并跑同一份节拍主体（宿主档、仅测试）。
        // 粒度是毫秒：`step(10ms)` = 10 次节拍。真机档另有语义（HIL 由zhul-hardware负责）。
        if self.opts.tests {
            self.line("/* ── step(dt)：虚拟时间推进（毫秒粒度）── */");
            self.line("static void zl_step_ms(u32 ms) {");
            self.indent += 1;
            self.line("for (u32 i = 0; i < ms; i++) {");
            self.indent += 1;
            self.line("zl_tick_ms++;");
            self.line("zl_tick_body();");
            self.indent -= 1;
            self.line("}");
            self.indent -= 1;
            self.line("}");
        }
        // 从这里起又回到 `int main` 里
        self.stage = Stage::Main;
        // 测试模式：不跑节拍循环，而是依次调用 test 块（`zl test` 用）
        if self.opts.tests {
            self.line("/* ── 测试序列（zl test） ── */");
            let total = self.program.tests.len();
            for (i, t) in self.program.tests.iter().enumerate() {
                // 名字作为**参数**传给 printf：名字里若含 % 也不会被当成格式串
                self.line(&format!(
                    "printf(\"[%d/%d] %s\\n\", {}, {}, \"{}\");",
                    i + 1,
                    total,
                    c_string(&t.name)
                ));
                self.line("fflush(stdout);");
                self.line(&format!("{}();", fn_name(&t.func)));
            }
            if total == 0 {
                self.line("printf(\"没有找到 test 块\\n\");");
            } else {
                self.line(&format!("printf(\"全部 {} 个测试通过\\n\");", total));
            }
            self.line("return 0;");
            self.indent -= 1;
            self.line("}");
            self.flush_stages();
            return;
        }
        self.line(&format!(
            "for (zl_tick_ms = 0; zl_tick_ms < {}u; zl_tick_ms++) {{",
            ticks
        ));
        self.indent += 1;
        self.line("zl_tick_body();");
        self.indent -= 1;
        self.line("}");
        // 只在真的声明了 state 时才调用：该函数在 state 为空时不生成，
        // 无条件调用会让"没有 state 的程序"编不过（宿主档 C 报未声明函数）。
        if !self.program.state.is_empty() {
            self.line("zl_state_dump();");
        }
        self.line("zl_rt_finish();");
        self.line("return 0;");
        self.indent -= 1;
        self.line("}");
        self.flush_stages();
    }

    // ── 语句 ────────────────────────────────────────────────────────────

    /// `ret_tmp` 为 `Some` 时表示处于「需要值的分支」里，末尾的 `Return` 变成对临时变量的赋值。
    fn emit_stmts(&mut self, stmts: &[Stmt], ret_tmp: Option<&str>) {
        if stmts.is_empty() {
            if let Some(t) = ret_tmp {
                self.line(&format!("{t} = 0;"));
            }
            return;
        }
        for (i, st) in stmts.iter().enumerate() {
            let is_last = i + 1 == stmts.len();
            self.emit_stmt(st, if is_last { ret_tmp } else { None });
        }
    }

    /// `match` → `switch (判别式.tag)`；判别式先绑到临时变量，避免重复求值。
    fn emit_match(&mut self, scrutinee: &Expr, arms: &[Arm], ret_tmp: Option<&str>) {
        let sty = scrutinee.ty();
        let sv = format!("zl_s{}", self.tmp_seq);
        self.tmp_seq += 1;
        let se = self.expr(scrutinee);
        let t = self.ty_name(sty);
        self.line(&format!("{t} {sv} = {se};"));
        self.line(&format!("switch ({sv}.tag) {{"));
        // 进入 `switch`：里面的 `break` 语义要改成「跳循环出口」（C 的 `break` 会被 switch 吃掉）
        self.switch_depth += 1;
        for arm in arms {
            self.indent += 1;
            self.line(&format!("case {}: {{", arm.variant));
            self.indent += 1;
            if let Some((name, ty)) = &arm.binding {
                if let Some((_, vname)) = self.program.union_of(sty, arm.variant) {
                    let bt = self.ty_name(*ty);
                    self.line(&format!(
                        "{bt} {} = {sv}.payload.{vname};",
                        local_name(name)
                    ));
                }
            }
            self.emit_stmts(&arm.body, ret_tmp);
            self.indent -= 1;
            self.line("} break;");
            self.indent -= 1;
        }
        self.line("}");
        self.switch_depth -= 1;
    }

    /// 取（按需分配）最内层循环的 `break` 目标标签。
    fn break_label(&mut self) -> Option<String> {
        let seq = self.tmp_seq;
        let slot = self.break_labels.last_mut()?;
        if slot.is_none() {
            *slot = Some(format!("zl_brk{seq}"));
            self.tmp_seq += 1;
        }
        slot.clone()
    }

    /// 循环结束时，如果这一层分配过 `break` 标签，就在出口处落标签。
    fn close_loop_label(&mut self) {
        if let Some(Some(label)) = self.break_labels.pop() {
            self.line(&format!("{label}: ;"));
        }
    }

    fn emit_stmt(&mut self, st: &Stmt, ret_tmp: Option<&str>) {
        match st {
            // R13（dbg 打印）：把 `Stmt::Dbg` 发成运行时 `zl_dbg_*` 调用序列
            // —— **每个实参一个调用**（多参数拼接、无格式串），最后 `zl_dbg_end` 刷行
            //（行结束符 `\r\n` 由运行时补；有界超时与丢弃计数也在运行时里）。
            // release 档根本走不到这里：降级阶段已把整段剔除（生成的 C 里一个 `zl_dbg_*` 都不出现）。
            Stmt::Dbg(dbg) => {
                let h = periph_name(&dbg.handle);
                let hex = dbg.flavor == "hex";
                for a in &dbg.args {
                    match a {
                        DbgArg::Label(bytes) => {
                            // 逐字节：**带长度**地交出去，于是标签里的 `\0`（`"\0"`）不会被
                            // C 字符串的终止符截断（`zl_dbg_str` 只到第一个 0）。
                            self.line(&format!(
                                "zl_dbg_bytes({h}, (const u8*)\"{}\", {}u);",
                                c_bytes(bytes),
                                bytes.len()
                            ));
                        }
                        DbgArg::Value(e, ty) => {
                            let v = self.expr(e);
                            match (hex, ty) {
                                // 十六进制：按**该类型的宽度**定长（u8 → 2 位 … u64 → 16 位）
                                (true, t) => match hex_digits(*t) {
                                    Some(n) => {
                                        self.line(&format!("zl_dbg_hex({h}, (u64)({v}), {n});"))
                                    }
                                    None => self.dbg_bad_arg(*t),
                                },
                                (false, Ty::Bool) => {
                                    self.line(&format!("zl_dbg_bool({h}, (int)({v}));"))
                                }
                                (false, Ty::U8 | Ty::U16 | Ty::U32 | Ty::U64) => {
                                    self.line(&format!("zl_dbg_u64({h}, (u64)({v}));"))
                                }
                                (false, Ty::I8 | Ty::I16 | Ty::I32 | Ty::I64) => {
                                    self.line(&format!("zl_dbg_i64({h}, (i64)({v}));"))
                                }
                                // `str` 值：按字节 + 显式长度打印（`zl_str` 的 `p`/`n`）
                                (false, Ty::Str) => self.line(&format!(
                                    "zl_dbg_bytes({h}, (const u8 *)({v}).p, (u32)({v}).n);"
                                )),
                                // HIR 的变参检查已挡在前面；这里是**兜底**（点名，不生成错 C）
                                (false, t) => self.dbg_bad_arg(*t),
                            }
                        }
                    }
                }
                self.line(&format!("zl_dbg_end({h});"));
            }
            Stmt::Bind {
                name,
                fake,
                series,
                stall_tx,
            } => {
                // 替身只在**宿主档**成立：真机档没有"观察外设"这回事，
                // 硬要生成就是假的支持 —— 所以明确报错（降级阶段已挡了一层，这里兜底）。
                if self.opts.target != RtTarget::Host {
                    // 兜底：降级阶段已拦过（`bind` 只允许在 test 块里、而真机档不发射 test 函数），
                    // 万一还是走到这里，要给**编译期**诊断，而不是生成一个运行期才炸的 panic。
                    self.diags.push(Diagnostic::new("E8002").arg(
                        "what",
                        format!("测试替身 {} 只在宿主档可用（这是真机档）", fake.name()),
                    ));
                    return;
                }
                // 句柄名**只有一处拼法**（`periph_name`），别再手写前缀
                let handle = periph_name(name);
                match fake {
                    Fake::Gpio => self.line(&format!("zl_fake_gpio({handle});")),
                    Fake::Analog => {
                        let items: Vec<String> = series.iter().map(|v| v.to_string()).collect();
                        self.line(&format!(
                            "{{ static const u16 s[] = {{{}}}; zl_fake_analog({handle}, s, {}); }}",
                            items.join(", "),
                            items.len()
                        ));
                    }
                    // 串口替身：把宿主运行时本来就在记的收发计数清零，并把
                    // **脚本化接收流**（`rx = [...]`）装进这个句柄 —— 没有 `rx`
                    // 就是"一个字节都没有"（确定、可预期），不再按时间伪造 `AT+RST` 行。
                    Fake::Uart => {
                        let items: Vec<String> = series.iter().map(|v| v.to_string()).collect();
                        self.line(&format!(
                            "{{ static const u8 s[] = {{{}}}; zl_fake_uart({handle}, s, {}); }}",
                            items.join(", "),
                            items.len()
                        ));
                        // `FakeUart(stall_tx = true)`：发送路径不交付字节（模拟"没有接收方"）
                        if *stall_tx {
                            self.line(&format!("zl_fake_uart_stall_tx({handle}, true);"));
                        }
                    }
                    // 假 I²C 总线：装**脚本化应答流**（读事务按它逐字节交付；取完 → `Timeout`，
                    // 不静默补 0）。事务记录 / 打印 / NAK 脚本都在宿主运行时里
                    //（`zl_fake_i2c_nak` 由 ZL 侧的 `bus.nak(addr)` 调）。
                    Fake::I2c => {
                        let items: Vec<String> = series.iter().map(|v| v.to_string()).collect();
                        self.line(&format!(
                            "{{ static const u8 s[] = {{{}}}; zl_fake_i2c({handle}, s, {}); }}",
                            items.join(", "),
                            items.len()
                        ));
                    }
                    // 假 SPI 主机：装**脚本化 MISO 流**（`transfer` 按它逐字节回放）。
                    Fake::Spi => {
                        let items: Vec<String> = series.iter().map(|v| v.to_string()).collect();
                        self.line(&format!(
                            "{{ static const u8 s[] = {{{}}}; zl_fake_spi({handle}, s, {}); }}",
                            items.join(", "),
                            items.len()
                        ));
                    }
                    // 假 CAN 总线（task-78）：装**扁平帧编码**的接收脚本（与
                    // `zl_rt_host.c` 的 `zl_fake_can_feed` 同一编码：每帧
                    // `id_b3..id_b0 | flags | dlc | data[dlc]`）。
                    Fake::Can => {
                        let items: Vec<String> = series.iter().map(|v| v.to_string()).collect();
                        self.line(&format!(
                            "{{ static const u8 s[] = {{{}}}; zl_fake_can({handle}, s, {}); }}",
                            items.join(", "),
                            items.len()
                        ));
                    }
                }
            }
            Stmt::Let { name, ty, value } => {
                // 局部数组的**零初始化**：HIR 允许 `0` 当数组的零填充
                // （`let f: u8[16] = 0`，与 `state` 字段的 `buf: u8[16] = 0` 同一条语言规则）。
                // MIR 已经把那个 `0` 忠实展开成**全零数组字面量**；这里在声明处压成 C 的
                // 零初始化 `{0}`（剩下的元素由 C 自动填 0，与状态字段那份语义一致）。
                // 以前按标量拼成 `u8 v_f[16] = (zl_array)0u;` —— `zl_array` 这个类型在 C 里
                // 根本不存在，**生成的 C 编不过**（实测）。
                if let Ty::Array(i) = *ty {
                    if self.program.array(i).is_some() && all_zero_array_lit(value) {
                        // 声明形式与 `declare()` **同一处**拼法（别手写 `elem name[len]`）
                        let d = self.declare(*ty, &local_name(name));
                        self.line(&format!("{d} = {{0}};"));
                        return;
                    }
                }
                // 句柄值的局部变量：先登记名字，handle_ref 才会发 `v_x` 而不是 `ZL_PERIPH_x`
                if *ty == Ty::Handle {
                    self.cur_handles.insert(name.clone());
                }
                let v = self.expr(value);
                let d = self.declare(*ty, &local_name(name));
                self.line(&format!("{d} = {v};"));
            }
            Stmt::Assign { target, value } => {
                let v = self.expr(value);
                match target {
                    Target::StateField(n) => self.line(&format!("zl_state.{n} = {v};")),
                    Target::StatePath { field, path } => {
                        let f = path.join(".");
                        self.line(&format!("zl_state.{field}.{f} = {v};"));
                    }
                    Target::LocalPath { name, path } => {
                        let n = local_name(name);
                        let f = path.join(".");
                        self.line(&format!("{n}.{f} = {v};"));
                    }
                    Target::Local(n) => self.line(&format!("{} = {v};", local_name(n))),
                    Target::Index {
                        name,
                        is_state,
                        index,
                        len,
                        ..
                    } => {
                        let base = if *is_state {
                            format!("zl_state.{name}")
                        } else {
                            local_name(name)
                        };
                        let _ = len;
                        if let Expr::Const(Const::Int(i), _) = **index {
                            self.line(&format!("{base}[{i}] = {v};"));
                        } else {
                            let idx = self.expr(index);
                            let tmp = format!("zl_i{}", self.tmp_seq);
                            self.tmp_seq += 1;
                            self.line(&format!(
                                "{{ u32 {tmp} = (u32)({idx}); if ({tmp} >= {len}u) zl_panic(\"数组下标越界\"); {base}[{tmp}] = {v}; }}"
                            ));
                        }
                    }
                    // `state.buf[i] = v` / `b[i] = v`：写的是 `d[i]`（边界是容量）
                    Target::BufIndex {
                        name,
                        is_state,
                        index,
                        cap,
                    } => {
                        let base = if *is_state {
                            format!("zl_state.{name}")
                        } else {
                            local_name(name)
                        };
                        if let Expr::Const(Const::Int(i), _) = **index {
                            self.line(&format!("{base}.d[{i}] = {v};"));
                        } else {
                            let idx = self.expr(index);
                            let tmp = format!("zl_i{}", self.tmp_seq);
                            self.tmp_seq += 1;
                            self.line(&format!(
                                "{{ u32 {tmp} = (u32)({idx}); if ({tmp} >= {cap}u) zl_panic(\"Buf 下标越界\"); {base}.d[{tmp}] = {v}; }}"
                            ));
                        }
                    }
                    // `state.ps[i].x = v`：C 侧天然就是"先下标再取字段"
                    Target::IndexPath {
                        field,
                        index,
                        len,
                        path,
                    } => {
                        // C 侧天然就是"先下标、再取字段"
                        let suffix: String = path.iter().map(|f| format!(".{f}")).collect();
                        if let Expr::Const(Const::Int(i), _) = **index {
                            self.line(&format!("zl_state.{field}[{i}]{suffix} = {v};"));
                        } else {
                            let idx = self.expr(index);
                            let tmp = format!("zl_i{}", self.tmp_seq);
                            self.tmp_seq += 1;
                            self.line(&format!(
                                "{{ u32 {tmp} = (u32)({idx}); if ({tmp} >= {len}u) zl_panic(\"数组下标越界\");"
                            ));
                            self.line(&format!("  zl_state.{field}[{tmp}]{suffix} = {v}; }}"));
                        }
                    }
                }
            }
            Stmt::Expr(e) => {
                let s = self.expr(e);
                self.line(&format!("{s};"));
            }
            Stmt::If { cond, then, els } => {
                let c = self.expr(cond);
                if let Some(t) = ret_tmp {
                    self.line(&format!("if ({c}) {{"));
                    self.indent += 1;
                    self.emit_stmts(then, Some(t));
                    self.indent -= 1;
                    if els.is_empty() {
                        self.line("} else {");
                        self.indent += 1;
                        self.line(&format!("{t} = 0;"));
                        self.indent -= 1;
                        self.line("}");
                    } else {
                        self.line("} else {");
                        self.indent += 1;
                        self.emit_stmts(els, Some(t));
                        self.indent -= 1;
                        self.line("}");
                    }
                } else {
                    self.line(&format!("if ({c}) {{"));
                    self.indent += 1;
                    self.emit_stmts(then, None);
                    self.indent -= 1;
                    if !els.is_empty() {
                        self.line("} else {");
                        self.indent += 1;
                        self.emit_stmts(els, None);
                        self.indent -= 1;
                    }
                    self.line("}");
                }
            }
            Stmt::While { cond, body } => {
                let c = self.expr(cond);
                self.line(&format!("while ({c}) {{"));
                self.indent += 1;
                self.break_labels.push(None);
                self.emit_stmts(body, None);
                self.indent -= 1;
                self.line("}");
                self.close_loop_label();
            }
            // `for i in lo..hi { … }` → C 的 `for`：`continue` 会落到 `i++`，语义天然正确
            Stmt::ForRange { name, lo, hi, body } => {
                let ty = self.ty_name(lo.ty());
                let v = local_name(name);
                let lo_s = self.expr(lo);
                let hi_s = self.expr(hi);
                self.line("{");
                self.indent += 1;
                self.line(&format!("{ty} {v} = {lo_s};"));
                self.line(&format!("for (; {v} < {hi_s}; {v}++) {{"));
                self.indent += 1;
                self.break_labels.push(None);
                self.emit_stmts(body, None);
                self.indent -= 1;
                self.line("}");
                self.close_loop_label();
                self.indent -= 1;
                self.line("}");
            }
            // `break`：`match` 生成的是 C 的 `switch`，而 `break` 打断的是**switch** —— 所以
            // 只要 `switch` 夹在中间（`switch_depth > 0`），就必须用 `goto` 跳**循环**的出口，
            // 否则 `for { match … { A => { break } } }` 会只跳出 match、循环继续跑（静默算错）。
            Stmt::Break => {
                if self.switch_depth > 0 {
                    if let Some(label) = self.break_label() {
                        self.line(&format!("goto {label};"));
                        return;
                    }
                }
                self.line("break;");
            }
            Stmt::Continue => self.line("continue;"),
            Stmt::Loop { body } => {
                self.line("for (;;) {");
                self.indent += 1;
                self.break_labels.push(None);
                self.emit_stmts(body, None);
                self.indent -= 1;
                self.line("}");
                self.close_loop_label();
            }
            Stmt::Match { scrutinee, arms } => {
                // 先给临时变量一个定义良好的初值；分支体里的赋值会覆盖它
                if let Some(t) = ret_tmp {
                    self.line(&format!("{t} = 0;"));
                }
                self.emit_match(scrutinee, arms, ret_tmp);
            }
            Stmt::Critical(body) => {
                // 临界区：运行时负责"中断延迟执行"的语义（真机档对应关/开中断）
                self.line("zl_critical_enter();");
                self.line("{");
                self.indent += 1;
                self.emit_stmts(body, ret_tmp);
                self.indent -= 1;
                self.line("}");
                self.line("zl_critical_exit();");
            }
            Stmt::Assert(e) => {
                let s = self.expr(e);
                self.line(&format!("ZL_ASSERT({s});"));
            }
            Stmt::Panic(msg) => {
                self.line(&format!("zl_panic({msg});"));
            }
            Stmt::Return(Some(e)) => {
                let s = self.expr(e);
                match ret_tmp {
                    Some(t) => self.line(&format!("{t} = {s};")),
                    None => self.line(&format!("return {s};")),
                }
            }
            Stmt::Return(None) => match ret_tmp {
                Some(t) => self.line(&format!("{t} = 0;")),
                None => self.line("return;"),
            },
        }
    }

    // ── 表达式 ──────────────────────────────────────────────────────────

    fn expr(&mut self, e: &Expr) -> String {
        match e {
            Expr::Const(c, ty) => c.c_lit(*ty),
            Expr::StateField(n, _) => format!("zl_state.{n}"),
            Expr::Local(n, _) => local_name(n),
            Expr::ConstRef(n, _) => const_name(n),
            Expr::Un(op, inner, ty) => {
                let s = self.expr(inner);
                match op {
                    UnOp::Neg => format!("(-{s})"),
                    // C 的整型提升会把 `~` 的高位带出来：显式按目标类型截断
                    UnOp::BitNot => format!("({})~({})", ty.c_name(), s),
                    UnOp::Not => {
                        if *ty == Ty::Bool {
                            format!("(!{s})")
                        } else {
                            format!("(~{s})")
                        }
                    }
                }
            }
            Expr::Cast(inner, ty) => {
                let s = self.expr(inner);
                format!("(({}){s})", ty.c_name())
            }
            // **宽 → 窄 `as`**：`spec/type-system.md §3` 要求"运行期检查、越界 → trap"。
            // 等宽/扩展路径仍走上面的 `Expr::Cast`（产物逐字节不变）；这里只兜可能越界的。
            Expr::CastChecked(inner, ty) => self.cast_checked(inner, *ty),
            Expr::Bin(op, l, r, ty) => self.bin(*op, l, r, *ty),
            Expr::Call(name, args, _) => {
                let a: Vec<String> = args.iter().map(|x| self.expr(x)).collect();
                format!("{}({})", fn_name(name), a.join(", "))
            }
            Expr::RecordLit(ty, vals) => {
                let a: Vec<String> = vals.iter().map(|x| self.expr(x)).collect();
                format!("({}){{ {} }}", self.ty_name(*ty), a.join(", "))
            }
            Expr::Field(base, field, _) => {
                let b = self.expr(base);
                format!("{b}.{field}")
            }
            // 内建函数内联：名字已是运行时辅助名（`zl_clamp_u16` 等），不再加前缀
            Expr::Intrinsic(name, args, _) => {
                let a: Vec<String> = args.iter().map(|x| self.expr(x)).collect();
                format!("{}({})", name, a.join(", "))
            }
            // 句柄的**值**：C 侧就是那个枚举常量
            Expr::Handle(name) => self.handle_ref(name),
            Expr::Periph {
                handle,
                kind,
                fake,
                method,
                args,
                ret,
            } => self.periph_call(handle, kind.as_deref(), fake.as_deref(), method, args, *ret),
            Expr::Index {
                base,
                index,
                ty,
                elem,
            } => {
                let b = self.expr(base);
                let _ = elem;
                let len = match ty {
                    Ty::Array(i) => self.program.array(*i).map(|a| a.len).unwrap_or(1),
                    _ => 1,
                };
                // 常量下标已在 HIR 做过越界检查；动态下标运行时检查（无 UB 承诺）
                if let Expr::Const(Const::Int(v), _) = **index {
                    format!("{b}[{v}]")
                } else {
                    let i = self.expr(index);
                    let tmp = format!("zl_i{}", self.tmp_seq);
                    self.tmp_seq += 1;
                    format!(
                        "({{ u32 {tmp} = (u32)({i}); if ({tmp} >= {len}u) zl_panic(\"数组下标越界\"); {b}[{tmp}]; }})"
                    )
                }
            }
            Expr::ArrayLit { elems, ty } => {
                let items: Vec<String> = elems.iter().map(|e| self.expr(e)).collect();
                let t = self.array_c_type(*ty);
                format!("(({t}){{{}}})", items.join(", "))
            }
            Expr::StrLit(id) => {
                let n = self.program.string(*id).map(|b| b.len()).unwrap_or(0);
                format!("((zl_str){{ (const u8 *)ZL_STR_LIT_{id}, {n}u }})")
            }
            Expr::StrView { ptr, len } => {
                let p = self.expr(ptr);
                let l = self.expr(len);
                format!("zl_str_view((const u8 *)({p}), (u32)({l}))")
            }
            // `str` → `u8[N]` 形参：只读视图，取指针（**不复制**）。
            Expr::StrAsArray(e) => {
                let v = self.expr(e);
                format!("(u8 *)(({v}).p)")
            }
            Expr::BufCall {
                base,
                method,
                args,
                ret,
            } => self.buf_call(base, method, args, *ret),
            Expr::Variant { ty, variant, arg } => {
                let c = self.variant_const(*ty, *variant);
                match arg {
                    Some(a) => {
                        let v = self.expr(a);
                        let name = match self.program.union_of(*ty, *variant) {
                            Some((u, vn)) => format!("{u}_{vn}"),
                            None => c.clone(),
                        };
                        format!("{name}({v})")
                    }
                    None => c,
                }
            }
            Expr::Match {
                scrutinee,
                arms,
                ty,
            } => {
                let tmp = format!("zl_t{}", self.tmp_seq);
                self.tmp_seq += 1;
                let t = self.ty_name(*ty);
                let zero = self.zero_value(*ty);
                let body = self.capture(|g| {
                    g.emit_match(scrutinee, arms, Some(&tmp));
                    g.line(&format!("{tmp};"));
                });
                format!("({{ {t} {tmp} = {zero}; {body} }})")
            }
            Expr::If(cond, then, els, ty) => {
                // GNU 语句表达式：C 里没有 if 表达式
                let tmp = format!("zl_t{}", self.tmp_seq);
                self.tmp_seq += 1;
                let c = self.expr(cond);
                let mut s = String::new();
                let zero = self.zero_value(*ty);
                s.push_str(&format!(
                    "({{ {} {} = {zero}; if ({c}) {{",
                    self.ty_name(*ty),
                    tmp
                ));
                let then_code = self.capture(|g| g.emit_stmts(then, Some(&tmp)));
                s.push_str(&then_code);
                s.push_str("} else {");
                let els_code = self.capture(|g| g.emit_stmts(els, Some(&tmp)));
                s.push_str(&els_code);
                s.push_str(&format!("}} {tmp}; }})"));
                s
            }
        }
    }

    /// 在一段临时缓冲里生成代码（用于语句表达式）。
    fn capture(&mut self, f: impl FnOnce(&mut Self)) -> String {
        let saved = std::mem::take(&mut self.out);
        let saved_indent = self.indent;
        self.indent = 0;
        f(self);
        let code = std::mem::replace(&mut self.out, saved);
        self.indent = saved_indent;
        // 压成一行，避免换行破坏宏/表达式上下文
        code.trim_end()
            .split('\n')
            .map(|l| l.trim().to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn bin(&mut self, op: BinOp, l: &Expr, r: &Expr, ty: Ty) -> String {
        let ls = self.expr(l);
        let rs = self.expr(r);
        // 饱和/检查运算走运行时辅助
        if let Some(helper) = op.helper() {
            let max = ty
                .bits()
                .map(|b| {
                    if ty.is_unsigned() {
                        format!("{}u", (1u128 << b) - 1)
                    } else {
                        ((1i128 << (b - 1)) - 1).to_string()
                    }
                })
                .unwrap_or_else(|| "0u".to_string());
            return match op {
                BinOp::SubSat | BinOp::SubChk => {
                    format!("({}){}((u32){}, (u32){})", ty.c_name(), helper, ls, rs)
                }
                _ => format!(
                    "({}){}((u32){}, (u32){}, {})",
                    ty.c_name(),
                    helper,
                    ls,
                    rs,
                    max
                ),
            };
        }
        // 除法/取余：走运行时辅助（除零/模零 → trap，与自研后端一致）
        if matches!(op, BinOp::Div | BinOp::Rem) {
            let signed = !ty.is_unsigned();
            let wide = ty.bits() == Some(64);
            let helper = match (op, signed, wide) {
                (BinOp::Div, false, false) => "zl_udiv_chk",
                (BinOp::Rem, false, false) => "zl_urem_chk",
                (BinOp::Div, true, false) => "zl_sdiv_chk",
                (BinOp::Rem, true, false) => "zl_srem_chk",
                (BinOp::Div, false, true) => "zl_udiv64_chk",
                (BinOp::Rem, false, true) => "zl_urem64_chk",
                (BinOp::Div, true, true) => "zl_sdiv64_chk",
                (BinOp::Rem, true, true) => "zl_srem64_chk",
                // 上面的 `matches!` 已经限定只可能是 Div/Rem，这里只是为了穷尽
                (_, _, _) => "zl_udiv_chk",
            };
            // **宽度是这条分支存在的全部理由**：以前不管操作数多宽，一律写成
            // `zl_udiv_chk((u32)a, (u32)b)` —— 64 位除法被静默截断成 32 位
            //（`(1<<40)/1000` 算出来是错的却不报任何错）。64 位有自己的四个入口
            //（`zl_rt.h` 有说明），所以这里**不再截断**，也不再需要 `(u32)` 强转。
            return if wide {
                format!("({}){}({}, {})", ty.c_name(), helper, ls, rs)
            } else {
                format!("({}){}((u32){}, (u32){})", ty.c_name(), helper, ls, rs)
            };
        }

        // 联合相等：不能直接比结构体，走生成的 `<Union>_eq`
        if l.ty().is_union() {
            let u = self.ty_name(l.ty());
            let eq = format!("{u}_eq({ls}, {rs})");
            return match op {
                BinOp::Eq => eq,
                BinOp::Ne => format!("(!{eq})"),
                _ => format!("({ls} {rs})"),
            };
        }
        // dev/test 档：普通加减乘也检查溢出（release 档回绕）—— 见 OQ-3
        if !self.opts.release && ty.is_unsigned() && ty.bits().is_some_and(|b| b <= 32) {
            let helper = match op {
                BinOp::Add => Some("zl_add_chk"),
                BinOp::Sub => Some("zl_sub_chk"),
                BinOp::Mul => Some("zl_mul_chk"),
                _ => None,
            };
            if let Some(h) = helper {
                let max = format!("{}u", (1u128 << ty.bits().unwrap_or(8)) - 1);
                return match op {
                    BinOp::Sub => format!("({}){}((u32){}, (u32){})", ty.c_name(), h, ls, rs),
                    _ => format!("({}){}((u32){}, (u32){}, {})", ty.c_name(), h, ls, rs, max),
                };
            }
        }
        // `and`/`or`/`xor` 按操作数类型分派（bool 走逻辑，整数走逐位）
        let op_str = match op {
            BinOp::And if ty == Ty::Bool => "&&",
            BinOp::Or if ty == Ty::Bool => "||",
            BinOp::Xor if ty == Ty::Bool => "!=",
            BinOp::And => "&",
            BinOp::Or => "|",
            BinOp::Xor => "^",
            other => other.c_op(),
        };
        // 回绕运算（`+%` / `-%` / `*%`）：C 对 u8/u16/i8/i16 会做整数提升（int），
        // 必须显式强转回目标位宽以保证按类型模回绕（如 250u8 +% 20u8 == 14u8）。
        if matches!(op, BinOp::AddWrap | BinOp::SubWrap | BinOp::MulWrap) && ty.is_int() {
            return format!("({})({ls} {op_str} {rs})", ty.c_name());
        }
        format!("({ls} {op_str} {rs})")
    }

    /// 句柄名 → C 侧写法：**当前函数的形参**用局部名，否则用全局枚举常量。
    fn handle_ref(&self, name: &str) -> String {
        if self.cur_params.iter().any(|p| p == name) || self.cur_handles.contains(name) {
            local_name(name)
        } else {
            periph_name(name)
        }
    }

    /// 一个"字节序列"实参 → (指针表达式, 长度表达式)。
    ///
    /// 两种来源：`str` 视图（`.p` / `.n`）与 `u8[N]` 数组（数组名 / 静态长度）。
    fn bytes_arg(&mut self, a: &Expr) -> (String, String) {
        let e = self.expr(a);
        match a.ty() {
            Ty::Str => (format!("({e}).p"), format!("(u32)(({e}).n)")),
            Ty::Array(i) => {
                let n = self.program.array(i).map(|d| d.len).unwrap_or(0);
                (format!("({e})"), format!("{n}u"))
            }
            _ => (format!("({e})"), "0u".to_string()),
        }
    }

    /// 固定缓冲方法调用 → C 辅助函数调用（辅助函数在 `emit_str_buf_prelude` 里）。
    fn buf_call(&mut self, base: &Expr, method: &str, args: &[Expr], ret: Ty) -> String {
        let b = self.expr(base);
        let ptr = format!("(&({b}))");
        match method {
            "write_str" => {
                let Some(a) = args.first() else {
                    return "false".to_string();
                };
                let (p, n) = self.bytes_arg(a);
                format!("zl_buf_write_bytes({ptr}, {p}, {n})")
            }
            "write_u8" => {
                let v = args
                    .first()
                    .map(|a| self.expr(a))
                    .unwrap_or("0".to_string());
                format!("zl_buf_write_u8({ptr}, (u32)({v}))")
            }
            "write_u32" => {
                let v = args
                    .first()
                    .map(|a| self.expr(a))
                    .unwrap_or("0".to_string());
                format!("zl_buf_write_u32({ptr}, (u32)({v}))")
            }
            "write_i32" => {
                let v = args
                    .first()
                    .map(|a| self.expr(a))
                    .unwrap_or("0".to_string());
                format!("zl_buf_write_i32({ptr}, (i32)({v}))")
            }
            "write_hex" => {
                let v = args
                    .first()
                    .map(|a| self.expr(a))
                    .unwrap_or("0".to_string());
                let d = args.get(1).map(|a| self.expr(a)).unwrap_or("1".to_string());
                format!("zl_buf_write_hex({ptr}, (u32)({v}), (u32)({d}))")
            }
            "len" => format!("((u16)({ptr})->n)"),
            // 只读视图：零拷贝（指针指向缓冲自己的数据区，长度是当前写入量）
            "as_str" => {
                let tmp = format!("zl_b{}", self.tmp_seq);
                self.tmp_seq += 1;
                format!(
                    "({{ zl_buf *{tmp} = {ptr}; zl_str_view((const u8 *){tmp}->d, (u32){tmp}->n); }})"
                )
            }
            "clear" => format!("(({ptr})->n = 0)"),
            _ => {
                let _ = ret;
                "0".to_string()
            }
        }
    }

    /// 外设方法调用：方法签名与 C 模板来自 `spec/stdlib.json`（zl-spec）。
    fn periph_call(
        &mut self,
        handle: &str,
        kind: Option<&str>,
        fake: Option<&str>,
        method: &str,
        args: &[Expr],
        ret: Ty,
    ) -> String {
        // 句柄要么是全局 `periph`（C 侧枚举常量），要么是**句柄形参**（就是个局部变量）。
        // 种类：形参带在 `kind` 里，全局去程序里查。
        let (h, kind_path) = match kind {
            Some(k) => (self.handle_ref(handle), k.to_string()),
            None => (
                periph_name(handle),
                self.program
                    .periphs
                    .iter()
                    .find(|p| p.name == handle)
                    .map(|p| p.kind.clone())
                    .unwrap_or_default(),
            ),
        };
        // 替身覆盖优先：bind 之后方法签名按替身族查（`also` 链让它同时拥有被替换能力的方法）
        let family = match fake {
            Some(f) => Some(f),
            None => zl_spec::kind_of_path(&kind_path).map(|k| k.family),
        };
        // `dbg.dropped()`：计数与写入必须是**同一个通道** —— 写路径用的是 `dbg` 显式绑定的
        // 那个 Uart 句柄（`Stmt::Dbg.handle` 就是它）。**句柄的换算在 MIR 侧完成**
        // （`zl_mir` 的 `debug_target_of`：`dbg` → 绑定的 `console`），所以这里拿到的 `h`
        // 已经是那个串口；这里只负责发计数读取，不再自己查 `debug_target`。
        // `dropped` 是 `Dbg` 独有的方法名（spec/stdlib.json 的 `methods`），句柄形参
        // （`fn f(d: Dbg)`）的 `h` 就是那个串口值本身。
        if method == "dropped" {
            return format!("zl_dbg_dropped({h})");
        }
        let sig = family.and_then(|f| zl_spec::method(f, method));
        let Some(sig) = sig else {
            self.diags.push(
                Diagnostic::new("E8002").arg("what", format!("外设方法 {kind_path}.{method}")),
            );
            return "0".to_string();
        };
        // **`Pwm.hz()`（运行期改频）C 后端未实现**（task-149）：`spec` 已提升为方法（8051 用
        // PWMA 真实现），但 C 没有 `zl_pwm_set_hz` 运行时/驱动 hook —— **声明式点名 E8002**，
        // 绝不留 undefined symbol、也不假装可用（宿主档同样没有该符号）。
        if family == Some("Pwm") && method == "hz" {
            self.diags.push(Diagnostic::new("E8002").arg(
                "what",
                format!(
                    "外设方法 `{kind_path}.hz(f)` 的 C 后端实现：运行期改频需要重算                      prescaler/TOP 并保持占空比，C 运行时/芯片驱动没有 `zl_pwm_set_hz` 入口 \
                     （未做 ✗）；8051 后端已实现（PWMA PSCR/ARR 重算），AVR/Xtensa 未实现 ⇒ \
                     请改用声明期 `Pwm(hz = …)` 重新声明 periph"
                ),
            ));
            return "0".to_string();
        }
        // **`Pwm.irq_count()`（task-219b 收尾）C 后端未实现**：C 的 `every`/PWM 是轮询节拍，
        // 没有硬件 PWM 更新中断与计数；spec 里给了 `c` 映射但运行时没有 `zl_pwm_irq_count`
        // 符号 ⇒ **声明式 E8002**（绝不留 undefined symbol、也不假装可用）。8051 后端已实现。
        if matches!(family, Some("Pwm") | Some("PwmPair")) && method == "irq_count" {
            self.diags.push(Diagnostic::new("E8002").arg(
                "what",
                format!(
                    "外设方法 `{kind_path}.irq_count()` 的 C 后端实现：C 的 PWM 是轮询/节拍模型，\
                     没有硬件更新中断与计数（`zl_pwm_irq_count` 不存在）⇒ 未做 ✗；\
                     8051 后端已实现（PWMA 更新中断 + 32 位计数），AVR/Xtensa 未实现"
                ),
            ));
            return "0".to_string();
        }
        // **`AnalogIn.irq_count()`（task-237）C 后端未实现**：C 的 ADC 是轮询/节拍模型，
        // 没有「ADC 完成中断」与中断计数（运行时没有 `zl_adc_irq_count` 符号）⇒ **声明式
        // E8002**（宿主档同样没有，绝不留 undefined symbol、也不假装可用）。8051 已实现。
        if family == Some("AnalogIn") && method == "irq_count" {
            self.diags.push(Diagnostic::new("E8002").arg(
                "what",
                format!(
                    "外设方法 `{kind_path}.irq_count()` 的 C 后端实现：C 的 ADC 是轮询/节拍\
                     模型，没有 ADC 完成中断与中断计数（`zl_adc_irq_count` 不存在）⇒ 未做 ✗；\
                     8051 后端已实现（ADC 完成中断 002BH + 32 位 lazy 计数），AVR/Xtensa 未实现"
                ),
            ));
            return "0".to_string();
        }
        // **`Pwm.irq_count_reset()` / `AnalogIn.irq_count_reset()`（task-235）C 后端未实现**：
        // 两者都是**中断驱动**的计数（C 的 PWM 是轮询/节拍模型、C 的 ADC 没有完成中断模型），
        // 运行时也没有 `zl_pwm_irq_count_reset`/`zl_adc_irq_count_reset` 符号 ⇒ **声明式
        // E8002**（宿主档同样没有，绝不留 undefined symbol、也不假装可用）。8051 已实现。
        if matches!(
            (family, method),
            (
                Some("Pwm") | Some("PwmPair") | Some("AnalogIn"),
                "irq_count_reset"
            )
        ) {
            self.diags.push(Diagnostic::new("E8002").arg(
                "what",
                format!(
                    "外设方法 `{kind_path}.irq_count_reset()` 的 C 后端实现：C 的 PWM 是轮询\
                     节拍模型、C 的 ADC 也没有「完成中断」模型，没有中断计数可读\
                     （`zl_pwm_irq_count_reset`/`zl_adc_irq_count_reset` 都不存在）⇒ 未做 ✗；\
                     8051 后端已实现（PWMA 更新中断 / ADC 完成中断 002BH + 32 位 lazy 计数），\
                     AVR/Xtensa 未实现"
                ),
            ));
            return "0".to_string();
        }
        // **真机档 `Adc.read_mv()` 未做**（task-144）：芯片包只有 `zl_analog_read`（原始码），
        // 没有 `zl_analog_read_mv` 且没有 VCC/BGV 校准事实 ⇒ 声明式点名，不留 undefined symbol。
        // 宿主档走 `zl_rt_host.c` 的假值实现（默认 3.3V/12 位，注释写清不是真实 VCC）。
        if self.opts.target != RtTarget::Host && family == Some("AnalogIn") && method == "read_mv" {
            self.diags.push(Diagnostic::new("E8002").arg(
                "what",
                format!(
                    "外设方法 `{kind_path}.read_mv()` 的真机档实现：芯片包只提供 `zl_analog_read` \
                     （原始 ADC 码），缺 `zl_analog_read_mv` 与 VCC/BGV 校准事实（未取证）\
                     ⇒ 真机档未实现 ✗（宿主档可用假值 3.3V/12 位验证业务代码）"
                ),
            ));
            return "0".to_string();
        }
        // **真机档 `Pwm` 的 set_raw/enable/disable 未做**（task-103）：芯片驱动 hook
        // `zl_pwm_hook(int, u8)` 只有 percent 入口；raw/门控需要新的驱动 hook 与逐颗定时器
        // 事实（未取证）⇒ **声明式点名**，不留 undefined symbol、也不假装真机可用。
        // 宿主档走 `zl_rt_host.c` 的假模型（trace 可逐字节断言）。
        if self.opts.target != RtTarget::Host
            && family == Some("Pwm")
            && matches!(method, "set_raw" | "enable" | "disable")
        {
            self.diags.push(Diagnostic::new("E8002").arg(
                "what",
                format!(
                    "外设方法 `{kind_path}.{method}()` 的真机档驱动：芯片 PWM hook \
                     `zl_pwm_hook(int, u8)` 只有 `set(percent)` 入口，`set_raw`/`enable`/`disable` \
                     的真机 hook 未做 ✗（宿主档可用假模型验证，见 spec/stdlib.md 的 Pwm 表）"
                ),
            ));
            return "0".to_string();
        }
        // 变参方法（只有调试打印的 `println` / `print_hex`）**不能**出现在取值位置：
        // 它们是**语句**（`Stmt::Dbg` → 一串 `zl_dbg_*` 调用），没有返回值可拼进表达式。
        // HIR/MIR 已经把语句位置接管了，这里是兜底 —— 点名报错，绝不 emit 空模板。
        if !sig.variadic.is_empty() {
            self.diags.push(Diagnostic::new("E8002").arg(
                "what",
                format!("调试打印 {kind_path}.{method} 只能作语句（它没有返回值）"),
            ));
            return "0".to_string();
        }
        // spec 的 `accepts` 里含**标量整数**（`Uart.write`/`write_line` 收 u8/u16/u32）：
        // 整数按**十进制 ASCII 文本**发送，而 C 模板是按切片展开的（`{0:len}` 对整数
        // 会变成 `0` ⇒ **静默发空**）。所以这里单独发射内联的十进制转换，
        // 与运行时 `zl_dbg_u64` 的算法一致（从后往前填缓冲，不复制、不额外分配）。
        // **只对 Uart 族**：`accepts` 里的整数按十进制 ASCII（`Uart.write`/`write_line`）。
        // 其它族（如 I2c 的 `accepts` 只用于放宽地址类型 u8/u16）**不能**走十进制转换，
        // 否则会生成 `zl_uart_write(...)`（task-178 实测踩到：ssd1306 示例编不过）。
        if matches!(family, Some("Uart") | Some("FakeUart"))
            && !sig.accepts.is_empty()
            && let Some(arg) = args.first()
            && matches!(arg.ty(), Ty::U8 | Ty::U16 | Ty::U32)
        {
            return self.uart_write_int(&h, method, arg);
        }
        let slots: Vec<zl_spec::ArgSlot> = args
            .iter()
            .map(|a| {
                let e = self.expr(a);
                let (value, len) = match a.ty() {
                    Ty::Array(i) => (e, self.program.array(i).map(|d| format!("{}u", d.len))),
                    // `str` 传给 `in u8[]`：**指针 + 长度**，零拷贝（C 侧两个实参）
                    Ty::Str => (format!("({e}).p"), Some(format!("(u32)(({e}).n)"))),
                    _ => (e, None),
                };
                zl_spec::ArgSlot { value, len }
            })
            .collect();
        let call = zl_spec::instantiate(sig, &h, &slots);
        if sig.returns_any {
            // 运行时以 zl_any 传值：按上下文推出的类型适配
            if ret.is_union() {
                format!("{}_from_zl_any({call})", self.ty_name(ret))
            } else {
                format!("zl_any_u16({call})")
            }
        } else {
            call
        }
    }

    /// **`as` 宽 → 窄的运行期检查**（`Expr::CastChecked`）⇒ GNU 语句表达式。
    ///
    /// 语义（`spec/type-system.md §3`）：先按**数值**判断源值是否落在目标类型范围内 ——
    /// 越界 ⇒ `zl_panic("E4001: …")`（宿主档是 `panic:` 输出 + 非零退出；真机档是
    /// 芯片包/运行时的 `zl_panic` 停机路径，与除零/断言同一个出口）；在范围内 ⇒
    /// 与普通 `as` 一样的截断结果。
    ///
    /// 比较在**源类型**里做（两个界限都装得进源类型：只有 `dst.bits() < src.bits()` 才进来）：
    /// * 无符号源 ⇒ 只需查上界（源值恒 ≥ 0；目标可能有符号，上界取 `iN::MAX`）；
    /// * 有符号源 ⇒ 下界、上界都查。
    ///
    /// 为什么用语句表达式：`as` 是**表达式**（可出现在任意位置），C 的 `?:` 只有两个分支；
    /// 本后端已用同一手法发 `Uart.write(整数)` 的十进制转换（`uart_write_int`）。
    fn cast_checked(&mut self, inner: &Expr, to: Ty) -> String {
        let from = inner.ty();
        let s = self.expr(inner);
        let seq = self.tmp_seq;
        self.tmp_seq += 1;
        let v = format!("zld{seq}v");
        let from_c = from.c_name();
        let to_c = to.c_name();
        // 目标范围（`i128` 装得下 u64::MAX）。
        let (min, max) = match to {
            Ty::U8 => (0i128, 255i128),
            Ty::U16 => (0, 65_535),
            Ty::U32 => (0, 4_294_967_295),
            Ty::I8 => (-128, 127),
            Ty::I16 => (-32_768, 32_767),
            Ty::I32 => (-2_147_483_648, 2_147_483_647),
            _ => {
                // 走到这里说明 MIR 的判据与本函数不一致（内部错误）：点名而不是生成错 C。
                self.diags.push(Diagnostic::new("E8002").arg(
                    "what",
                    format!("`as` 窄化检查的目标类型 {to_c}（只支持整数窄化）"),
                ));
                return format!("(({to_c}){s})");
            }
        };
        if let Expr::Const(Const::Int(x), _) = inner
            && *x >= min
            && *x <= max
        {
            return format!("(({to_c}){s})");
        }
        let signed_src = matches!(from, Ty::I8 | Ty::I16 | Ty::I32 | Ty::I64);
        let cond = if signed_src {
            format!("{v} < ({from_c})({min}) || {v} > ({from_c})({max})")
        } else {
            // 无符号源：源值恒 ≥ 0，只需上界。
            format!("{v} > ({from_c})({max})")
        };
        format!(
            "({{ {from_c} {v} = ({from_c})({s}); \
              if ({cond}) {{ zl_panic(\"E4001: as 窄化越界（{from_c} -> {to_c}）\"); }} \
              ({to_c}){v}; }})"
        )
    }

    /// `Uart.write(<u8/u16/u32>)`：**十进制 ASCII 文本**（spec `Uart.write` 的 `accepts`）。
    ///
    /// 生成一个 C 语句表达式（GCC/clang 的 `({ … })`，本后端动态下标已在用同一手法）：
    /// ```c
    /// ({ u8 b[11]; int n = 11; u32 v = (u32)(<expr>);
    ///    do { b[--n] = (u8)(0x30u + (u8)(v % 10u)); v /= 10u; } while (v != 0u);
    ///    zl_uart_write(<handle>, &b[n], (u32)(11 - n)); })
    /// ```
    /// 缓冲区 11 = u32 最多 10 位 + 1；`v == 0` 时循环体跑一次 ⇒ 输出 `"0"`（与 Rust/8051 一致）。
    ///
    /// 为什么不用模板：模板按 `in u8[]` 展开（`{0:len}`），标量实参没有长度 ⇒ 必须走这里；
    /// 这也保证"不许静默发空/发错字节"。
    fn uart_write_int(&mut self, h: &str, method: &str, arg: &Expr) -> String {
        let seq = self.tmp_seq;
        self.tmp_seq += 1;
        let v = self.expr(arg);
        let call = if method == "write_line" {
            "zl_uart_write_line"
        } else {
            "zl_uart_write"
        };
        let (b, n) = (format!("zld{seq}b"), format!("zld{seq}n"));
        let val = format!("zld{seq}v");
        format!(
            "({{ u8 {b}[11]; int {n} = 11; u32 {val} = (u32)({v}); \
              do {{ {b}[--{n}] = (u8)(0x30u + (u8)({val} % 10u)); {val} /= 10u; }} \
              while ({val} != 0u); \
              {call}({h}, &{b}[{n}], (u32)(11 - {n})); }})"
        )
    }

    /// 调试打印的实参类型不支持（`dbg.println` 只收字符串字面量 / `bool` / 整数）：
    /// 点名报错（`E8002`），**不生成**会静默打出垃圾的 C。
    fn dbg_bad_arg(&mut self, t: Ty) {
        self.diags.push(Diagnostic::new("E8002").arg(
            "what",
            format!(
                "调试打印的实参类型 {}（只能是字符串字面量 / bool / u8..u64 / i8..i64）",
                t.c_name()
            ),
        ));
    }
}

/// I²C 引脚函数的**契约宏**：`zl_i2c_tag()` 的每个 `case` 都要用到它们，所以任何一个缺失
/// ⇒ 那个芯片包没有 I²C 主机驱动 ⇒ 生成的 C 用 `#if defined(...)` 把它挡在外面并 `#error`
/// 说清楚（而不是一屏 `use of undeclared identifier`）。
///
/// 这张名单与 `zl_i2c_tag()` 的 `case` 名单是**同一份事实**（一条断言在
/// `crates/zl/tests/periph_glue.rs`：`drivers.h` 里的每个 `ZL_I2C_ERR_*` 都必须出现在生成的
/// C 里）。加新码时两处一起改。
/// 语言层方法模板里指向**芯片包 HAL**（不是运行时）的符号。
///
/// 为什么单独列：`zl_rt.h` 是「语言层 ↔ 运行时」的契约，而这几个是「语言层 ↔ 芯片包」的
/// 契约 —— 它们的唯一来源是芯片包 `drivers.h`（`crates/zl/tests/wifi_hal.rs` 逐符号断言
/// 「drivers.h 有声明 + 对应 .c 有定义」）。放在一起查会让 `zl_rt.h` 凭空声明一堆只有某颗
/// 芯片才有的函数（那正是"同一事实写两处"）。
///
/// `#[cfg(test)]`：只有 `spec_c_templates_match_runtime_header` 用它（正式构建不需要）。
#[cfg(test)]
const CHIP_HAL_TEMPLATE_SYMBOLS: &[&str] = &[
    "zl_wifi_scan",
    "zl_wifi_join",
    "zl_wifi_ip",
    "zl_wifi_rssi",
    "zl_wifi_disconnect",
    // AP + HTTP（ESP32-C6 上实现；同一张名单，同一个理由）
    "zl_wifi_ap_start",
    "zl_wifi_ap_stop",
    "zl_wifi_ap_ip",
    "zl_wifi_http_serve",
    // BLE 广播（`espressif/esp32c6` 的 `bt.c`）
    "zl_bt_ble_advertise",
    "zl_bt_advertising",
    "zl_bt_stop",
    // IEEE 802.15.4（`espressif/esp32c6` 的 `ieee802154.c`）
    "zl_ieee802154_tx_broadcast",
    "zl_ieee802154_channel",
    // Zigbee / Thread（`espressif/esp32c6` 的 `zigbee.c` / `thread.c`）：同样是芯片包 HAL，
    // 契约由 `crates/zl/tests/radio_hal.rs` 逐符号断言（`drivers.h` 声明 + `.c` 定义）——
    // 与 WiFi / BLE / 802.15.4 同一个规矩，所以不进这张"运行时头文件"名单。
    "zl_zigbee_start_coordinator",
    "zl_zigbee_role",
    "zl_zigbee_pan_id",
    "zl_zigbee_channel",
    "zl_thread_start",
    "zl_thread_role",
    "zl_thread_rloc",
    "zl_thread_channel",
];

const I2C_CONTRACT: &[&str] = &[
    "ZL_I2C_OK",
    "ZL_I2C_ERR_NO_BUS",
    "ZL_I2C_ERR_NOT_INIT",
    "ZL_I2C_ERR_HZ",
    "ZL_I2C_ERR_TIMEOUT_BUSY",
    "ZL_I2C_ERR_TIMEOUT_START",
    "ZL_I2C_ERR_NACK_ADDR",
    "ZL_I2C_ERR_TIMEOUT_ADDR",
    "ZL_I2C_ERR_NACK_DATA",
    "ZL_I2C_ERR_TIMEOUT_TXE",
    "ZL_I2C_ERR_TIMEOUT_BTF",
    "ZL_I2C_ERR_TIMEOUT_RXNE",
    "ZL_I2C_ERR_TIMEOUT_STOP",
    "ZL_I2C_ERR_BERR",
    "ZL_I2C_ERR_ARLO",
    "ZL_I2C_ERR_OVR",
];

/// 用户函数名 → C 名。
fn fn_name(name: &str) -> String {
    format!("zl_fn_{name}")
}

/// 这个外设是不是**开漏输出脚**：`Gpio.OpenDrain` 种类，或 `open_drain = true` 配置
/// （板级包继承来的同名配置也走这一条）。
///
/// 为什么单列一个函数：`Gpio.OpenDrain` 在 `spec/stdlib.json` 的 `pinRoles` 里是
/// `input: true`（开漏输出脚要能读 IDR —— 1-Wire/单总线靠它看从机是否拉低），
/// 但它的**启动配置仍然是开漏输出**（`zl_gpio_init_pin_od`），不是高阻输入。
/// 两处判据（`zl_kind_flags` 与 `zl_pin_od`）必须用同一个名字，否则改一处漏一处。
fn zl_pin_is_open_drain(p: &zl_mir::Periph) -> bool {
    p.open_drain || p.kind == "Gpio.OpenDrain"
}

/// 常量名 → C 名。
fn const_name(name: &str) -> String {
    format!("ZL_CONST_{name}")
}

/// 局部变量/形参名 → C 名（加前缀避免与 C 关键字、运行时符号冲突）。
fn local_name(name: &str) -> String {
    format!("v_{name}")
}

/// 是不是"全零数组字面量"（MIR 把数组类型上的 `0` 展开成的形状）。
///
/// 只用来**压短声明处的写法**：`u8 v_f[16] = {0};` 比 16 个零好读，语义相同
/// （C 的聚合初始化会把没写到的元素填 0）。
fn all_zero_array_lit(e: &Expr) -> bool {
    matches!(e, Expr::ArrayLit { elems, .. }
        if !elems.is_empty()
            && elems
                .iter()
                .all(|x| matches!(x, Expr::Const(Const::Int(0), _))))
}

/// `dbg.print_hex` 的定宽十六进制位数（按**值类型的宽度**，见 spec/stdlib.md §2.5）。
/// 不是整数的类型给 `None` ⇒ 调用方点名报错（不生成错 C）。
fn hex_digits(t: Ty) -> Option<u32> {
    match t {
        Ty::U8 | Ty::I8 => Some(2),
        Ty::U16 | Ty::I16 => Some(4),
        Ty::U32 | Ty::I32 => Some(8),
        Ty::U64 | Ty::I64 => Some(16),
        _ => None,
    }
}

/// 事件处理器函数名。
fn event_fn(handle: &str, event: &str) -> String {
    format!("zl_ev_{handle}_{event}")
}

/// 记录名 → C 结构体名（HIR 已按模块加前缀，直接用）。
/// 记录定义的输出顺序：被嵌套的记录必须排在使用者之前（拓扑序）。
///
/// 成环时（记录按值互相包含，实际是无限大小，HIR 的 `E3002` 会先拦住）
/// 退回声明序，避免这里死循环。
fn record_order(records: &[zl_mir::RecordDef]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    let mut state = vec![0u8; records.len()]; // 0 未访问 / 1 访问中 / 2 完成
    // 递归深度就是嵌套层数，记录数量很小，直接递归即可。
    fn visit(i: usize, records: &[zl_mir::RecordDef], state: &mut Vec<u8>, out: &mut Vec<usize>) {
        if state[i] != 0 {
            return;
        }
        state[i] = 1;
        for (_, fty) in &records[i].fields {
            if let Ty::Record(inner) = fty {
                let j = *inner as usize;
                if j < records.len() && state[j] == 0 {
                    visit(j, records, state, out);
                }
            }
        }
        state[i] = 2;
        out.push(i);
    }
    for i in 0..records.len() {
        visit(i, records, &mut state, &mut out);
    }
    out
}

fn record_name(name: &str) -> String {
    name.to_string()
}

/// 外设名 → 句柄枚举名（**唯一来源**）。
///
/// 枚举定义与所有引用都必须走这里：以前 `bind` 那条路又手写了一遍前缀，
/// 两处一旦漂移，生成的就是"引用了不存在的枚举成员"这种 C 编译错误（离真因很远）。
fn periph_name(name: &str) -> String {
    format!("ZL_PERIPH_{name}")
}

/// 未被使用的常量引用占位（保持 `Const` 可被外部匹配）。
#[allow(dead_code)]
fn const_lit(c: Const, ty: Ty) -> String {
    c.c_lit(ty)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zl_text::FileId;

    const APP: &str = r#"import "zhul/bluepill" as board

periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1
periph lamp: Pwm(hz = 1_000) on board.pwm1

const LIMIT: u16 = 30

state Night = {
  lux: u16 = 120
  bright: u8 = 0
  flag: bool = true
}

fn dark(lux: u16) -> bool {
  lux <= LIMIT
}

every 100ms {
  state.lux = sun.read()
  state.bright = if dark(state.lux) { 100 } else { 0 }
  led.set(dark(state.lux))
  lamp.set(state.bright)
}
"#;

    /// `Uart.write(<u8/u16/u32>)` 的发射：**十进制 ASCII**（spec `Uart.write` 的 `accepts`）。
    ///
    /// 关键回归：**不能**走 C 模板（模板是 `in u8[]` 的 `zl_uart_write(h, ptr, {0:len})`，
    /// 标量实参没有长度 ⇒ `{0:len}` 会展开成 `0`，即**静默发空**）。必须内联
    /// "从后往前填缓冲 + `zl_uart_write(h, &buf[n], 11-n)`"。
    #[test]
    fn uart_write_integer_emits_decimal_conversion() {
        let src = "periph console: Uart(baud = 115_200)\n\
                   fn main() {\n\
                   \x20 console.write(123u8)\n\
                   \x20 console.write_line(1000u16)\n\
                   }\n";
        let (c, ds) = gen_c_with(src, Options::default());
        assert!(ds.is_empty(), "不该有诊断：{ds:?}");
        assert!(c.contains("% 10u"), "十进制转换应逐位取模：{c}");
        assert!(c.contains("0x30u + (u8)"), "数字加 '0' 的 ASCII：{c}");
        assert!(
            c.contains("zl_uart_write(ZL_PERIPH_console, &zld"),
            "`write` 应发原始字节指针 + 长度：{c}"
        );
        assert!(
            c.contains("zl_uart_write_line(ZL_PERIPH_console, &zld"),
            "`write_line` 应走 `zl_uart_write_line`（CRLF 语义不变）：{c}"
        );
        // 不许把标量当切片：模板展开会变成 `, 0)` 的空发送
        assert!(
            !c.contains("zl_uart_write(ZL_PERIPH_console, (u32)(123u), 0)"),
            "不能把标量实参丢给切片模板（会静默发空）：{c}"
        );
    }

    /// ADC 的 `resolution_bits` / `continuous` 在 C 后端**没有出处** ⇒ 写了就 `E8002` 点名
    /// （消灭"静默忽略"）。默认值/显式 `false` 不产生诊断、也不改生成物。
    #[test]
    fn adc_config_without_chip_facts_is_named_by_c_backend() {
        let with = |cfg: &str| {
            format!(
                "import \"zhul/bluepill\" as board\n\nperiph pot: Adc{cfg} on board.ldr1\n\n\
                 state S = {{\n  lux: u16 = 0\n}}\n\nfn main() {{ state.lux = pot.read() }}\n"
            )
        };
        let named = |src: &str, needle: &str| {
            let (_c, ds) = gen_c(src);
            let msgs: Vec<&str> = ds.iter().map(|d| d.message()).collect();
            assert!(
                ds.iter()
                    .any(|d| d.code() == "E8002" && d.message().contains(needle)),
                "`{needle}` 应该被 E8002 点名：{msgs:?}"
            );
            assert!(
                ds.iter().all(|d| d.code() == "E8002"),
                "只该有 E8002：{msgs:?}"
            );
        };
        named(&with("(resolution_bits = 10)"), "resolution_bits");
        named(&with("(resolution_bits = 7)"), "resolution_bits");
        named(&with("(continuous = true)"), "continuous");
        // 两条都写 ⇒ 两条都点名（不是只报第一条）
        let (_c, ds) = gen_c(&with("(resolution_bits = 12, continuous = true)"));
        assert!(
            ds.iter().any(|d| d.message().contains("resolution_bits"))
                && ds.iter().any(|d| d.message().contains("continuous")),
            "两条配置都要点名：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        // 默认值（不写）/显式 false：不产生诊断（C 后端本来就是单次、按芯片默认档读）
        for cfg in ["", "(continuous = false)"] {
            let (_c, ds) = gen_c(&with(cfg));
            assert!(
                ds.is_empty(),
                "`{cfg}` 不该有点名（默认行为就是单次读）：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            );
        }
    }

    /// 生成 C，并**注入芯片 PWM 驱动事实**（`Options::chip_pwm`）——真机档（`chip_registers`），
    /// 因为 PWM 的引脚初始化/写钩子只在真机档发射。
    fn gen_c_pwm_facts(src: &str, pwm: Option<PwmFacts>) -> (String, Vec<Diagnostic>) {
        gen_c_with(
            src,
            Options {
                target: RtTarget::ThumbV7m,
                chip_registers: true,
                chip_pwm: pwm,
                chip_name: Some("test/chip".to_string()),
                ..Options::default()
            },
        )
    }

    /// **驱动已实现输出极性** ⇒ `Pwm(invert = true)` 生成 `zl_pwm_init_pin_ex` + 每句柄
    /// `zl_pwm_inv[]` 表，不再是"只能点名"；不写 invert ⇒ 仍走老 `zl_pwm_init_pin`。
    #[test]
    fn pwm_invert_with_driver_emits_ex_calls() {
        let facts = PwmFacts {
            invert_hw: Some(true),
            invert_driver: Some(true),
        };
        let with = |cfg: &str| {
            format!(
                "import \"zhul/bluepill\" as board\n\nperiph lamp: Pwm(hz = 1_000{cfg}) on board.pwm1\n\n\
                 fn main() {{ lamp.set(50u8) }}\n"
            )
        };
        let (c_plain, ds_plain) = gen_c_pwm_facts(&with(""), Some(facts.clone()));
        let (c_inv, ds_inv) = gen_c_pwm_facts(&with(", invert = true"), Some(facts));
        assert!(ds_plain.is_empty(), "{ds_plain:?}");
        assert!(
            ds_inv.is_empty(),
            "驱动已实现输出极性 ⇒ 写 invert 应当合法：{:?}",
            ds_inv.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            !c_plain.contains("zl_pwm_init_pin_ex") && !c_plain.contains("zl_pwm_inv[]"),
            "不写 invert 必须仍用老接口（默认路径逐字节不变）：{c_plain}"
        );
        assert!(
            c_inv.contains(
                "zl_pwm_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_pwm_hz[i], zl_pwm_inv[i])"
            ),
            "写了 invert 应生成 init_ex：{c_inv}"
        );
        assert!(
            c_inv.contains("static const u8 zl_pwm_inv[] = {") && c_inv.contains("1u, /* lamp */"),
            "极性标志要进句柄表：{c_inv}"
        );
        // 写钩子不变：percent 仍是高电平占比（反相由硬件极性位完成）
        assert!(
            c_inv.contains(
                "zl_pwm_write_pin(zl_pins[h].port, zl_pins[h].bit, zl_pwm_hz[h], percent);"
            ),
            "写钩子不该变（不是把 percent 换成 100-percent）：{c_inv}"
        );
        assert_ne!(c_plain, c_inv, "写了 invert 必须真的改变生成物");
    }

    /// **驱动没实现输出极性** ⇒ `invert = true` 仍 `E8002` 点名，理由按事实说清
    /// （没有 `[pwm]` 段 / 硬件有极性但驱动没做 / 硬件本身没有极性）。
    #[test]
    fn pwm_invert_without_driver_is_named() {
        let src = "import \"zhul/bluepill\" as board\n\n\
                   periph lamp: Pwm(hz = 1_000, invert = true) on board.pwm1\n\n\
                   fn main() { lamp.set(50u8) }\n";
        let msg_of = |pwm: Option<PwmFacts>| {
            let (_, ds) = gen_c_pwm_facts(src, pwm);
            ds.iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
                .join(" / ")
        };
        // ① 没有 `[pwm]` 段（没绑定芯片包 / 芯片包没实现）
        let msg = msg_of(None);
        assert!(msg.contains("没有 `[pwm]` 段"), "{msg}");
        // ② 硬件有极性、驱动缺键 ⇒ 点名"无法确认驱动实现"
        let msg = msg_of(Some(PwmFacts {
            invert_hw: Some(true),
            invert_driver: None,
        }));
        assert!(msg.contains("硬件有输出极性控制"), "{msg}");
        assert!(msg.contains("缺 `[pwm].invert_driver` 键"), "{msg}");
        // ③ 硬件有极性、驱动明确 false ⇒ 点名"驱动没有实现"
        let msg = msg_of(Some(PwmFacts {
            invert_hw: Some(true),
            invert_driver: Some(false),
        }));
        assert!(msg.contains("驱动**没有实现**输出极性"), "{msg}");
        // ④ 硬件本身没有极性控制 ⇒ 理由换成"硬件没有"
        let msg = msg_of(Some(PwmFacts {
            invert_hw: Some(false),
            invert_driver: None,
        }));
        assert!(msg.contains("硬件本身没有输出极性控制"), "{msg}");
        // 显式 `invert = false` = 默认行为（非反相）⇒ 不点名、仍走老接口
        let off = src.replace("invert = true", "invert = false");
        let (c, ds) = gen_c_pwm_facts(&off, None);
        assert!(
            ds.is_empty(),
            "显式 false 与不写同义，不该点名：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            !c.contains("zl_pwm_init_pin_ex"),
            "显式 false 仍走老接口：{c}"
        );
    }

    /// **默认路径零变化**：即使注入"驱动已实现极性"的事实，只要程序没写 `invert`，
    /// 生成 C 仍与"没有事实"时逐字节相同（且不含 `_ex`/`zl_pwm_inv[]`）。
    #[test]
    fn pwm_default_program_is_byte_identical_with_or_without_facts() {
        let src = "import \"zhul/bluepill\" as board\n\n\
                   periph lamp: Pwm(hz = 1_000) on board.pwm1\n\n\
                   fn main() { lamp.set(50u8) }\n";
        let facts = PwmFacts {
            invert_hw: Some(true),
            invert_driver: Some(true),
        };
        let (c_none, ds_none) = gen_c_pwm_facts(src, None);
        let (c_facts, ds_facts) = gen_c_pwm_facts(src, Some(facts));
        assert!(ds_none.is_empty() && ds_facts.is_empty());
        assert_eq!(
            c_none, c_facts,
            "不写 invert 时注入 PWM 事实**不允许**改变生成物（默认路径逐字节不变）"
        );
        assert!(!c_facts.contains("zl_pwm_init_pin_ex"), "{c_facts}");
    }

    /// PWM 的 `invert` / `complementary` / `dead_time_ns` 在 C 侧驱动/芯片事实里没有能力
    /// （驱动接口只有 frequency/percent，`chip.toml` 无极性/死区事实）⇒ 写了就 `E8002` 点名。
    #[test]
    fn pwm_config_without_chip_facts_is_named_by_c_backend() {
        let with = |cfg: &str| {
            format!(
                "import \"zhul/bluepill\" as board\n\nperiph lamp: Pwm(hz = 1_000{cfg}) on board.pwm1\n\n\
                 fn main() {{ lamp.set(50u8) }}\n"
            )
        };
        let named = |cfg: &str, needle: &str| {
            let (_c, ds) = gen_c(&with(cfg));
            assert!(
                ds.iter()
                    .any(|d| d.code() == "E8002" && d.message().contains(needle)),
                "`{needle}` 应该被 E8002 点名：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            );
        };
        named(", invert = true", "invert");
        named(", complementary = true", "complementary");
        named(", dead_time_ns = 500", "dead_time_ns");
        // `complementary = false` + `dead_time_ns`：死区写了却没生效 —— 仍要点名（不许静默丢弃）。
        named(
            ", complementary = false, dead_time_ns = 500",
            "dead_time_ns",
        );
        // 默认值/显式 false：不产生诊断。
        for cfg in ["", ", invert = false", ", complementary = false"] {
            let (_c, ds) = gen_c(&with(cfg));
            assert!(
                ds.is_empty(),
                "`{cfg}` 不该有点名（默认就是正常极性/单路）：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            );
        }
    }

    /// 生成 C，并**注入芯片 ADC 事实**（`Options::chip_adc`）——验证"按事实校验 + 生成"。
    ///
    /// 用**真机档**（`chip_registers`）而不是宿主档：ADC 的引脚初始化/读钩子
    /// （`zl_adc_pins_init` / `zl_adc_hook`）只在真机档发射，宿主档看不到。
    /// **`every … priority N` 在 C 后端点名 E8002**（task-219a）：C 的 `every` 是主循环
    /// 轮询节拍、没有硬件 ISR 优先级可配 ⇒ 不许静默丢弃。源码真解析、真发射 C，断言诊断
    /// 含 E8002 且点名 `priority`（**真板未验证 ✗**；Host 档生成同一份节拍代码）。
    #[test]
    fn every_priority_is_named_unsupported_in_c_backend() {
        let src = "import \"zhul/host\" as board\n\n\
                   every 100ms priority 2 {\n  state.n = state.n +% 1\n}\n\n\
                   state S = {\n  n: u8 = 0\n}\n\n\
                   fn main() {\n  loop { }\n}\n";
        let (l, ds) = zl_mir::compile(FileId(0), src);
        assert!(
            ds.is_empty(),
            "降级应该成功：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let e = emit(
            &l.program,
            &Options {
                target: RtTarget::Host,
                ..Options::default()
            },
        );
        assert!(
            e.diagnostics
                .iter()
                .any(|d| d.code() == "E8002" && d.message().contains("priority")),
            "C 后端应 E8002 点名 `priority`：{:?}",
            e.diagnostics
                .iter()
                .map(|d| (d.code(), d.message()))
                .collect::<Vec<_>>()
        );
    }

    fn gen_c_with_adc_facts(src: &str, adc: Option<AdcFacts>) -> (String, Vec<Diagnostic>) {
        let (l, ds) = zl_mir::compile(FileId(0), src);
        assert!(
            ds.is_empty(),
            "降级应该成功：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let e = emit(
            &l.program,
            &Options {
                target: RtTarget::ThumbV7m,
                chip_registers: true,
                chip_adc: adc,
                chip_name: Some("test/chip".to_string()),
                ..Options::default()
            },
        );
        (e.source, e.diagnostics)
    }

    /// 有 ADC 事实 + **驱动已实现可配分辨率**：`resolution_bits = 12` ⇒ 生成 `_ex` 调用
    /// （`zl_adc_init_pin_ex` / `zl_adc_read_pin_ex`），不再只是"校验"。
    #[test]
    fn adc_resolution_bits_with_driver_emits_ex_calls() {
        let facts = AdcFacts {
            resolution_bits: Some(12),
            raw_align_right: Some(true),
            continuous: Some(true),
            max_clock_hz: Some(48_000_000),
            resolution_programmable: Some(false),
            resolution_driver: Some(true),
            continuous_driver: Some(true),
        };
        let with = |cfg: &str| {
            format!(
                "import \"zhul/bluepill\" as board\n\nperiph pot: Adc{cfg} on board.ldr1\n\n\
                 state S = {{\n  lux: u16 = 0\n}}\n\nfn main() {{ state.lux = pot.read() }}\n"
            )
        };
        let (c_plain, ds_plain) = gen_c_with_adc_facts(&with(""), Some(facts.clone()));
        let (c_ok, ds_ok) = gen_c_with_adc_facts(&with("(resolution_bits = 12)"), Some(facts));
        assert!(ds_plain.is_empty(), "{ds_plain:?}");
        assert!(
            ds_ok.is_empty(),
            "驱动已实现可配分辨率 ⇒ 写分辨率应当合法：{:?}",
            ds_ok.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            !c_plain.contains("zl_adc_init_pin_ex") && !c_plain.contains("zl_adc_read_pin_ex"),
            "不写配置的程序必须仍用老接口：{c_plain}"
        );
        assert!(
            c_ok.contains("zl_adc_init_pin_ex(zl_pins[i].port, zl_pins[i].bit, zl_adc_res[i],"),
            "写了 resolution_bits 应生成 init_ex：{c_ok}"
        );
        assert!(
            c_ok.contains("zl_adc_read_pin_ex(zl_pins[h].port, zl_pins[h].bit, zl_adc_res[h])"),
            "写了 resolution_bits 应生成 read_ex：{c_ok}"
        );
        assert!(
            c_ok.contains("static const u8 zl_adc_res[] = {"),
            "应按句柄生成 N 表：{c_ok}"
        );
        assert!(c_ok.contains("12u, /* pot */"), "N 表里该句柄是 12：{c_ok}");
        assert_ne!(c_plain, c_ok, "写了配置必须真的改变生成物（不再是只校验）");
    }

    /// 驱动已实现可配分辨率时：`N < 硬件位数` **合法**（驱动取高位、不缩放）；
    /// `N > 硬件位数` ⇒ `E8002` 点名（硬件事实值写清）。
    #[test]
    fn adc_resolution_bits_driver_range_is_checked_against_hw_fact() {
        let facts = AdcFacts {
            resolution_bits: Some(12),
            raw_align_right: Some(true),
            continuous: Some(true),
            max_clock_hz: None,
            resolution_programmable: Some(true),
            resolution_driver: Some(true),
            continuous_driver: Some(false),
        };
        let src = |n: u32| {
            format!(
                "import \"zhul/bluepill\" as board\n\nperiph pot: Adc(resolution_bits = {n}) on board.ldr1\n\n\
                 state S = {{\n  lux: u16 = 0\n}}\n\nfn main() {{ state.lux = pot.read() }}\n"
            )
        };
        let (c, ds) = gen_c_with_adc_facts(&src(4), Some(facts.clone()));
        assert!(
            ds.is_empty(),
            "N<硬件位数应合法（驱动取高位）：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(c.contains("4u, /* pot */"), "N 表里该句柄是 4：{c}");
        let (_, ds) = gen_c_with_adc_facts(&src(16), Some(facts));
        let msg = ds
            .iter()
            .map(|d| d.message())
            .collect::<Vec<_>>()
            .join(" / ");
        assert_eq!(ds.len(), 1, "只该有一条点名：{msg}");
        assert!(msg.contains("超过硬件位数"), "{msg}");
        assert!(msg.contains("12"), "要点名事实值：{msg}");
    }

    /// `resolution_bits` **硬件事实缺键**（STM32F103 现状）：按 Lead 决定，只要
    /// `resolution_driver == Some(true)` 就**允许**用户写 —— 编译期不猜 hw 位宽，
    /// 运行期由驱动 `N > 硬件位数 ⇒ zl_panic` 兜底；驱动没实现/没有 `[adc]` 段仍点名。
    #[test]
    fn adc_resolution_bits_without_hw_fact_follows_driver_flag() {
        let src = "import \"zhul/bluepill\" as board\n\n\
                   periph pot: Adc(resolution_bits = 11) on board.ldr1\n\n\
                   state S = {\n  lux: u16 = 0\n}\n\nfn main() { state.lux = pot.read() }\n";
        let facts = AdcFacts {
            resolution_bits: None,
            raw_align_right: None,
            continuous: Some(true),
            max_clock_hz: None,
            resolution_programmable: Some(false),
            resolution_driver: Some(true),
            continuous_driver: Some(true),
        };
        let (c, ds) = gen_c_with_adc_facts(src, Some(facts));
        assert!(
            ds.is_empty(),
            "F103 取舍：驱动已实现时允许写分辨率（位宽交给驱动兜底）：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(c.contains("zl_adc_init_pin_ex"), "应生成 _ex：{c}");
        assert!(c.contains("11u, /* pot */"), "N 表里该句柄是 11：{c}");
        let facts = AdcFacts {
            resolution_bits: Some(12),
            continuous: Some(true),
            ..AdcFacts::default()
        };
        let (_, ds) = gen_c_with_adc_facts(src, Some(facts));
        let msg = ds
            .iter()
            .map(|d| d.message())
            .collect::<Vec<_>>()
            .join(" / ");
        assert!(msg.contains("驱动**没有实现可配分辨率**"), "{msg}");
        assert!(msg.contains("12"), "要点名硬件事实值：{msg}");
        let (_, ds) = gen_c_with_adc_facts(src, None);
        let msg = ds
            .iter()
            .map(|d| d.message())
            .collect::<Vec<_>>()
            .join(" / ");
        assert!(msg.contains("没有 `[adc]` 段"), "{msg}");
    }

    /// `continuous = true`：**驱动实现**才生成 `_ex`；驱动没有实现时点名，理由随
    /// 硬件事实/驱动键变化（硬件支持但驱动没做 / 硬件不支持 / 未取证）。
    #[test]
    fn adc_continuous_requires_driver_flag_and_names_the_gap() {
        let src = "import \"zhul/bluepill\" as board\n\n\
                   periph pot: Adc(continuous = true) on board.ldr1\n\n\
                   state S = {\n  lux: u16 = 0\n}\n\nfn main() { state.lux = pot.read() }\n";
        let mk = |hw: Option<bool>, drv: Option<bool>| AdcFacts {
            resolution_bits: Some(12),
            raw_align_right: Some(true),
            continuous: hw,
            max_clock_hz: None,
            resolution_programmable: Some(false),
            resolution_driver: Some(true),
            continuous_driver: drv,
        };
        let (c, ds) = gen_c_with_adc_facts(src, Some(mk(Some(true), Some(true))));
        assert!(
            ds.is_empty(),
            "驱动已实现连续转换 ⇒ 应当合法：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            c.contains("static const u8 zl_adc_cont[] = {") && c.contains("1u, /* pot */"),
            "连续标志要进句柄表：{c}"
        );
        let (_, ds) = gen_c_with_adc_facts(src, Some(mk(Some(true), Some(false))));
        let msg = ds
            .iter()
            .map(|d| d.message())
            .collect::<Vec<_>>()
            .join(" / ");
        assert!(msg.contains("硬件支持连续转换"), "{msg}");
        assert!(msg.contains("驱动**没有实现**连续模式"), "{msg}");
        let (_, ds) = gen_c_with_adc_facts(src, Some(mk(Some(false), None)));
        let msg = ds
            .iter()
            .map(|d| d.message())
            .collect::<Vec<_>>()
            .join(" / ");
        assert!(msg.contains("硬件本身不支持连续转换"), "{msg}");
        let (_, ds) = gen_c_with_adc_facts(src, Some(mk(None, None)));
        let msg = ds
            .iter()
            .map(|d| d.message())
            .collect::<Vec<_>>()
            .join(" / ");
        assert!(msg.contains("连续转换能力未取证"), "{msg}");
        let off = src.replace("continuous = true", "continuous = false");
        let (c, ds) = gen_c_with_adc_facts(&off, Some(mk(Some(true), Some(true))));
        assert!(
            ds.is_empty(),
            "显式 false 是单次读（= 默认行为），不该点名：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            !c.contains("zl_adc_init_pin_ex"),
            "显式 false 与不写同义 ⇒ 仍走老接口：{c}"
        );
    }

    /// **默认路径零变化**：即使注入"驱动已实现"的事实，只要程序**没写配置**，
    /// 生成 C 仍与"没有事实"时逐字节相同（且不含任何 `_ex` 调用）。
    #[test]
    fn adc_default_program_is_byte_identical_with_or_without_facts() {
        let src = "import \"zhul/bluepill\" as board\n\n\
                   periph pot: Adc on board.ldr1\n\n\
                   state S = {\n  lux: u16 = 0\n}\n\nfn main() { state.lux = pot.read() }\n";
        let facts = AdcFacts {
            resolution_bits: Some(12),
            raw_align_right: Some(true),
            continuous: Some(true),
            max_clock_hz: None,
            resolution_programmable: Some(false),
            resolution_driver: Some(true),
            continuous_driver: Some(true),
        };
        let (c_none, ds_none) = gen_c_with_adc_facts(src, None);
        let (c_facts, ds_facts) = gen_c_with_adc_facts(src, Some(facts));
        assert!(ds_none.is_empty() && ds_facts.is_empty());
        assert_eq!(
            c_none, c_facts,
            "不写配置时注入 ADC 事实**不允许**改变生成物（默认路径逐字节不变）"
        );
        assert!(!c_facts.contains("zl_adc_init_pin_ex"), "{c_facts}");
        assert!(!c_facts.contains("zl_adc_read_pin_ex"), "{c_facts}");
    }

    /// **多句柄**：有的句柄写了配置、有的没写 ⇒ 统一走 `_ex`，没写的句柄在句柄表里是
    /// 0/0（= 满分辨率单次）；`zl_adc_hook(h)` 按运行期句柄查表取 N。
    #[test]
    fn adc_mixed_handles_share_handle_ordered_tables() {
        let src = "import \"zhul/bluepill\" as board\n\n\
                   periph a: Adc(resolution_bits = 8) on board.ldr1\n\
                   periph b: Adc on board.ldr1\n\
                   periph c: Adc(continuous = true) on board.ldr1\n\n\
                   state S = {\n  x: u16 = 0\n}\n\n\
                   fn main() { state.x = a.read() + b.read() + c.read() }\n";
        let facts = AdcFacts {
            resolution_bits: Some(12),
            raw_align_right: Some(true),
            continuous: Some(true),
            max_clock_hz: None,
            resolution_programmable: Some(false),
            resolution_driver: Some(true),
            continuous_driver: Some(true),
        };
        let (c, ds) = gen_c_with_adc_facts(src, Some(facts));
        assert!(
            ds.is_empty(),
            "混合配置应合法：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(c.contains("8u, /* a */"), "{c}");
        assert!(c.contains("0u, /* b */"), "{c}");
        assert!(c.contains("1u, /* c */"), "{c}");
        assert!(
            c.contains("zl_adc_read_pin_ex(zl_pins[h].port, zl_pins[h].bit, zl_adc_res[h])"),
            "{c}"
        );
    }

    /// **`Uart(baud_12t = true)` 的内部标记（task-243）C 后端点名**：MIR 注入
    /// `uart_12t（12T 波特率模式）` 后 C 后端没有对应实现 ⇒ **声明级 E8002**（不留 undefined
    /// symbol、也不静默忽略）。8051 已实现（UART1 清 `AUXR.T1x12` + 12T 重装行）。
    #[test]
    fn uart_baud_12t_marker_is_named_on_c_backend() {
        let src = "import \"zhul/bluepill\" as board\n\n\
                   periph console: Uart(baud = 9600, baud_12t = true) on board.usart1\n\n\
                   fn main() {\n  console.write(\"x\")\n}\n";
        let (_c, ds) = gen_c(src);
        assert!(
            ds.iter()
                .any(|d| d.code() == "E8002" && d.message().contains("uart_12t")),
            "C 后端应点名内部标记 uart_12t：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
    }

    /// **`Uart(mode = 0|2)` 的内部标记（task-254）C 后端点名**：MIR 注入
    /// `uart_mode0/uart_mode2（…固定波特率）` 后 C 后端没有对应实现 ⇒ **声明级 E8002**
    ///（不留 undefined symbol、也不静默忽略）。8051 已实现（`SCON` 模式位 + 清
    /// `UART_M0x6`/`SMOD`、不占用定时器）。
    #[test]
    fn uart_mode_marker_is_named_on_c_backend() {
        let src = "import \"zhul/bluepill\" as board\n\n\
                   periph console: Uart(mode = 2) on board.usart1\n\n\
                   fn main() {\n  console.write(\"x\")\n}\n";
        let (_c, ds) = gen_c(src);
        assert!(
            ds.iter()
                .any(|d| d.code() == "E8002" && d.message().contains("uart_mode2")),
            "C 后端应点名内部标记 uart_mode2：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
    }

    /// **`irq_count_reset()`（task-235）/ `AnalogIn.irq_count()` peek（task-237）C 后端声明级
    /// E8002**：C 的 PWM 是轮询/节拍模型、C 的 ADC 也没有「完成中断」模型 ⇒ `Pwm`/`AnalogIn`
    /// 的取走变体与 ADC 的 peek 都**点名**
    ///（运行时没有 `zl_pwm_irq_count_reset`/`zl_adc_irq_count_reset` 符号：不留 undefined
    /// symbol、也不静默返回 0）。8051 自研后端已实现；AVR/Xtensa 各自点名。
    #[test]
    fn irq_count_reset_is_declaration_level_e8002() {
        for (label, periph, call) in [
            (
                "Pwm",
                "periph lamp: Pwm(hz = 1_000) on board.pwm1",
                "lamp.irq_count_reset()",
            ),
            (
                "AnalogIn",
                "periph pot: Adc on board.ldr1",
                "pot.irq_count_reset()",
            ),
            // task-237：ADC 中断计数的只读 peek 同样声明级 E8002（C 没有 ADC 完成中断）。
            (
                "AnalogIn peek",
                "periph pot: Adc on board.ldr1",
                "pot.irq_count()",
            ),
        ] {
            let src = format!(
                "import \"zhul/bluepill\" as board\n\n{periph}\n\n\
                 state S = {{\n  n: u32 = 0\n}}\n\n\
                 fn main() {{ state.n = {call} }}\n"
            );
            let (_c, ds) = gen_c(&src);
            assert!(
                ds.iter()
                    .any(|d| d.code() == "E8002" && d.message().contains("irq_count")),
                "{label} 的 `irq_count_reset()` 应声明级 E8002：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            );
        }
    }

    /// **`Can.recv() -> CanFrame | Empty`**（task-111）：C 后端要发
    /// ① `CanFrame` 记录 typedef（字段声明序 = spec 的 `records`）；
    /// ② 记录载荷联合 `ZlRet_Ok_CanFrame_Empty` + `#include <string.h>`（memcmp/memcpy 才需要）；
    /// ③ `_from_zl_any` 用 `memcpy` 从 `zl_any.payload` 的**指针**拷帧（不是标量赋值）。
    /// 并且：**不调用 `recv()` 的程序不注册 `CanFrame`/不加 string.h**（既有产物逐字节不变）。
    #[test]
    fn can_recv_frame_record_and_union_shape() {
        let src = "periph bus: Can(bitrate = 500_000)\n\n\
                   state S = { n: u32 = 0 }\n\n\
                   fn main() {\n\
                   \x20 match bus.recv() {\n\
                   \x20   Ok(f) => { state.n = f.id }\n\
                   \x20   Empty => { state.n = 0u32 }\n\
                   \x20 }\n\
                   }\n";
        let (c, ds) = gen_c(src);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        // 记录 typedef：字段声明序与 spec 的 `records.CanFrame.fields` 一致
        assert!(c.contains("typedef struct {"), "{c}");
        assert!(
            c.contains("} CanFrame;"),
            "应生成 `CanFrame` 记录 typedef：{c}"
        );
        assert!(
            c.contains("u32 id;")
                && c.contains("bool ext;")
                && c.contains("bool rtr;")
                && c.contains("u8 len;")
                && c.contains("u8 data[8];"),
            "CanFrame 字段布局（id/ext/rtr/len/data[8]）应原样出现在 typedef 里：{c}"
        );
        // 记录载荷联合：宏 + memcpy + memcmp + 条件 include
        assert!(
            c.contains("#include <string.h>"),
            "记录载荷联合需要 memcmp/memcpy：{c}"
        );
        assert!(
            c.contains("} ZlRet_Ok_CanFrame_Empty;"),
            "应合成 `ZlRet_Ok_CanFrame_Empty` 联合：{c}"
        );
        assert!(
            c.contains(
                "memcpy(&r.payload.Ok, (const void *)(uintptr_t)a.payload, sizeof(CanFrame))"
            ),
            "记录载荷应从 zl_any.payload 的**指针** memcpy 进来：{c}"
        );
        assert!(
            c.contains("ZlRet_Ok_CanFrame_Empty_from_zl_any(zl_can_recv(ZL_PERIPH_bus))"),
            "`Can.recv()` 应发射 `zl_can_recv` 并做联合适配：{c}"
        );
    }

    /// **不调用 `recv()` ⇒ 不注册 `CanFrame`、不加 `<string.h>`**（产物不变）。
    #[test]
    fn can_without_recv_keeps_product_unchanged() {
        let src = "periph bus: Can(bitrate = 500_000)\n\n\
                   state S = { ret: u8 = 0 }\n\n\
                   fn main() {\n\
                   \x20 match bus.send(0x123u32, false, false, [0x11u8]) {\n\
                   \x20   Ok => { state.ret = 1u8 }\n\
                   \x20   MailboxFull => { state.ret = 2u8 }\n\
                   \x20   BusError => { state.ret = 3u8 }\n\
                   \x20 }\n\
                   }\n";
        let (c, ds) = gen_c(src);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            !c.contains("CanFrame"),
            "不用 recv() 不该注册 CanFrame 记录：{c}"
        );
        assert!(
            !c.contains("#include <string.h>"),
            "不用 recv() 不该多 include：{c}"
        );
    }

    /// **`as` 宽→窄 ⇒ 运行期检查**（task-65，C 后端）：
    /// `state.n: u16 as u8` 要生成 `zl_panic("E4001: …")` 的范围检查；
    /// **等宽/宽化不插检查**（`Cast` 原样，产物逐字节不变）。
    #[test]
    fn narrowing_cast_emits_runtime_e4001_check() {
        let src = "import \"zhul/bluepill\" as board\n\n\
                   state S = {\n  n: u16 = 0\n  out: u16 = 0\n}\n\n\
                   fn main() {\n  state.out = state.n as u8 as u16\n}\n";
        let (c, ds) = gen_c(src);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        // 检查形状：源类型临时变量 + 上界比较 + `zl_panic("E4001…")`
        assert!(
            c.contains("E4001: as 窄化越界（u16 -> u8）"),
            "应生成带 E4001 与类型名的 trap 文案：{c}"
        );
        assert!(c.contains("zl_panic("), "应调用运行时的停机入口：{c}");
        assert!(
            c.contains("> (u16)(255)"),
            "无符号源只查上界（255 = u8::MAX，在源类型里比较）：{c}"
        );
        // 结果仍按目标类型截断（与旧 `as` 的结果一致）
        assert!(c.contains("(u8)"), "{c}");
    }

    /// 等宽（跨符号性）与窄→宽 **不插检查**：只发普通 `Cast`，不出现 `E4001`/语句表达式。
    #[test]
    fn equal_and_widening_casts_emit_no_check() {
        for src in [
            // 等宽重解释：i8 → u8（不检查）
            "import \"zhul/bluepill\" as board\n\nstate S = {\n  n: i8 = 0\n  out: u8 = 0\n}\n\n\
             fn main() {\n  state.out = state.n as u8\n}\n",
            // 窄 → 宽：u8 → u16（不检查）
            "import \"zhul/bluepill\" as board\n\nstate S = {\n  n: u8 = 0\n  out: u16 = 0\n}\n\n\
             fn main() {\n  state.out = state.n as u16\n}\n",
            // 恒等：u8 → u8（不检查）
            "import \"zhul/bluepill\" as board\n\nstate S = {\n  n: u8 = 0\n  out: u8 = 0\n}\n\n\
             fn main() {\n  state.out = state.n as u8\n}\n",
        ] {
            let (c, ds) = gen_c(src);
            assert!(
                ds.is_empty(),
                "{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            );
            assert!(
                !c.contains("E4001"),
                "等宽/宽化不该有任何 E4001 检查：\n{c}"
            );
            // 也不该出现"检查用的语句表达式"（`({ … })` 只在窄化检查里发）
            assert!(!c.contains("({"), "等宽/宽化不该多出检查代码：\n{c}");
        }
    }

    /// **声明级**校验：配置写在 `periph` 声明上，与"有没有调用方法"无关 ——
    /// 声明了却没用也会点名（否则仍然是"写了配置、什么也没发生"）。
    #[test]
    fn periph_config_check_is_declaration_level() {
        let src = "import \"zhul/bluepill\" as board\n\n\
                   periph pot: Adc(continuous = true) on board.ldr1\n\
                   periph lamp: Pwm(hz = 1_000, invert = true) on board.pwm1\n\n\
                   fn main() {}\n";
        let (_c, ds) = gen_c(src);
        assert!(
            ds.iter().any(|d| d.message().contains("continuous")),
            "声明了 `continuous = true`（即使没读过 ADC）就该点名：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            ds.iter().any(|d| d.message().contains("invert")),
            "声明了 `invert = true`（即使没调用 set）就该点名：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
    }

    /// **`Gpio.Exti(edge = 1|2)` 的 C 宿主档支持极性**（task-156）：生成
    /// `zl_gpio_poll_edge_polarity(h, edge)`（旧函数保持不动）；**真机档仍声明级 E8002**
    /// （芯片契约的边沿轮询没有极性参数，也没有逐芯片极性事实）。
    #[test]
    fn gpio_exti_edge_polarity_host_supported_real_target_named() {
        let src = "import \"st/stm32f103c8t6\" as chip\n\n\
                   periph btn: Gpio.Exti(edge = 1) on chip.pc13\n\n\
                   on btn.edge { }\n\n\
                   fn main() {}\n";
        // 宿主档：允许，且用带极性的新轮询函数
        let (c1, ds1) = gen_c(src);
        assert!(
            ds1.is_empty(),
            "宿主档 `edge = 1` 应当允许：{:?}",
            ds1.iter()
                .map(|d| (d.code(), d.message()))
                .collect::<Vec<_>>()
        );
        assert!(
            c1.contains("zl_gpio_poll_edge_polarity(ZL_PERIPH_btn, 1u)"),
            "宿主档应生成带极性的轮询：{c1}"
        );
        assert!(
            !c1.contains("if (zl_gpio_poll_edge(ZL_PERIPH_btn))"),
            "edge=1 不该再用无极性旧函数：{c1}"
        );
        let (c2, ds2) = gen_c(&src.replace("edge = 1", "edge = 2"));
        assert!(ds2.is_empty(), "宿主档 edge=2 应允许：{ds2:?}");
        assert!(
            c2.contains("zl_gpio_poll_edge_polarity(ZL_PERIPH_btn, 2u)"),
            "{c2}"
        );
        // 真机档：仍 E8002 点名（缺边沿极性事实）
        let (l, ds) = zl_mir::compile(FileId(0), src);
        assert!(ds.is_empty(), "MIR 应过：{ds:?}");
        let opts = Options {
            target: RtTarget::ThumbV7m,
            ..Options::default()
        };
        let e = emit(&l.program, &opts);
        assert!(
            e.diagnostics
                .iter()
                .any(|d| d.code() == "E8002" && d.message().contains("edge")),
            "真机档 `edge = 1` 应声明级点名：{:?}",
            e.diagnostics
                .iter()
                .map(|d| (d.code(), d.message()))
                .collect::<Vec<_>>()
        );
    }

    /// **`edge = 3`（任意变化）与"不写 edge"在 C 后端逐字符相同**（旧写法产物不变）：
    /// C 的轮询本来就是"任意边沿"，显式写缺省值不应改变生成物。
    #[test]
    fn gpio_exti_edge_any_keeps_c_identical() {
        let plain = "import \"st/stm32f103c8t6\" as chip\n\n\
                     periph btn: Gpio.Exti on chip.pc13\n\n\
                     state S = {\n  n: u8 = 0\n}\n\n\
                     on btn.edge {\n  state.n = state.n +% 1u8\n}\n\n\
                     fn main() {}\n";
        let any = plain.replace("Gpio.Exti", "Gpio.Exti(edge = 3)");
        let (c_plain, ds_plain) = gen_c(plain);
        let (c_any, ds_any) = gen_c(&any);
        assert!(
            ds_plain.is_empty() && ds_any.is_empty(),
            "缺省/显式 3 都不应有点名：{ds_plain:?} {ds_any:?}"
        );
        assert_eq!(
            c_plain, c_any,
            "`edge = 3` 与不写 edge 应生成**逐字符相同**的 C（轮询只支持任意边沿）"
        );
    }

    /// **默认值/显式 false 不改生成物**：`continuous = false` / `invert = false` 与"不写"
    /// 生成的 C **逐字符相同**（本任务只加诊断、不动代码生成）。
    #[test]
    fn default_periph_config_keeps_generated_c_identical() {
        let plain = "import \"zhul/bluepill\" as board\n\n\
                     periph pot: Adc on board.ldr1\n\
                     periph lamp: Pwm(hz = 1_000) on board.pwm1\n\n\
                     state S = {\n  lux: u16 = 0\n  bright: u8 = 0\n}\n\n\
                     fn main() {\n  lamp.set(50u8)\n  state.lux = pot.read()\n  state.bright = 1u8\n}\n";
        let explicit = "import \"zhul/bluepill\" as board\n\n\
                        periph pot: Adc(continuous = false) on board.ldr1\n\
                        periph lamp: Pwm(hz = 1_000, invert = false, complementary = false) on board.pwm1\n\n\
                        state S = {\n  lux: u16 = 0\n  bright: u8 = 0\n}\n\n\
                        fn main() {\n  lamp.set(50u8)\n  state.lux = pot.read()\n  state.bright = 1u8\n}\n";
        let (c_plain, ds_plain) = gen_c(plain);
        let (c_explicit, ds_explicit) = gen_c(explicit);
        assert!(ds_plain.is_empty() && ds_explicit.is_empty());
        assert_eq!(
            c_plain, c_explicit,
            "显式 false 与不写应当生成**逐字符相同**的 C（本任务只加点名，不改代码生成）"
        );
    }

    // ── PwmPair 宿主假模型（task-164）──

    /// 宿主档：`PwmPair` 声明级放行，方法走 `zl_pwm_pair_*` 通用模板（C 模板来自 spec）。
    #[test]
    fn pwm_pair_host_generates_mock_calls() {
        let src = "import \"espressif/esp32s3\" as chip\n\n\
                   periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.gpio4, chip.gpio5)\n\n\
                   fn main() {\n  drv.set(75u8)\n  drv.set_raw(10u32, 20u32)\n  drv.trip()\n  drv.release()\n\
                   \x20 drv.enable()\n  drv.disable()\n  let t: bool = drv.is_tripped()\n\
                   \x20 let c: bool = drv.cbc_active()\n  let f: u32 = drv.fault_event()\n}\n";
        let (c, ds) = gen_c_with(src, Options::default());
        assert!(
            ds.is_empty(),
            "宿主档 PwmPair 不该点名：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        for want in [
            "zl_pwm_pair_set(ZL_PERIPH_drv, (u8)(u8)75u)",
            "zl_pwm_pair_set_raw(ZL_PERIPH_drv, (u32)10u, (u32)20u)",
            "zl_pwm_pair_trip(ZL_PERIPH_drv)",
            "zl_pwm_pair_release(ZL_PERIPH_drv)",
            "zl_pwm_pair_enable(ZL_PERIPH_drv)",
            "zl_pwm_pair_disable(ZL_PERIPH_drv)",
            "zl_pwm_pair_is_tripped(ZL_PERIPH_drv)",
            "zl_pwm_pair_cbc_active(ZL_PERIPH_drv)",
            "zl_pwm_pair_fault_event(ZL_PERIPH_drv)",
        ] {
            assert!(c.contains(want), "宿主档 C 里应有 `{want}`：\n{c}");
        }
    }

    /// 真机档：`PwmPair` 仍是**声明级 E8002**（互补/死区需要高级定时器驱动接口与芯片事实，未取证）。
    #[test]
    fn pwm_pair_real_target_is_still_named() {
        let src = "import \"espressif/esp32s3\" as chip\n\n\
                   periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.gpio4, chip.gpio5)\n\n\
                   fn main() {\n  drv.set(75u8)\n}\n";
        let (c, ds) = gen_c_with(
            src,
            Options {
                target: RtTarget::ThumbV7m,
                chip_registers: true,
                chip_name: Some("test/chip".to_string()),
                ..Options::default()
            },
        );
        assert!(
            ds.iter().any(|d| d.code() == "E8002"
                && d.message().contains("PwmPair")
                && d.message().contains("真机档")),
            "真机档 PwmPair 必须点名 E8002（且区分真机档）：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        // 真机档有诊断 ⇒ 构建失败、不会产出可链接的固件（不需要断言 C 里没有调用；
        // 这里只钉住"必须点名、且点名区分真机档"）。`
        let _ = c;
    }

    /// 指定目标档位生成（真机档要单独测）。
    fn gen_c_with(src: &str, opts: Options) -> (String, Vec<Diagnostic>) {
        let (l, ds) = zl_mir::compile(FileId(0), src);
        assert!(
            ds.is_empty(),
            "降级应该成功：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let e = emit(&l.program, &opts);
        (e.source, e.diagnostics)
    }

    fn gen_c(src: &str) -> (String, Vec<Diagnostic>) {
        let (l, ds) = zl_mir::compile(FileId(0), src);
        assert!(
            ds.is_empty(),
            "降级应该成功：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let e = emit(&l.program, &Options::default());
        (e.source, e.diagnostics)
    }

    #[test]
    fn emits_complete_host_program() {
        let (c, ds) = gen_c(APP);
        assert!(ds.is_empty(), "{:?}", ds);
        for want in [
            "#include \"zl_rt.h\"",
            "#define ZL_CONST_LIMIT ((u16)30u)",
            "ZL_PERIPH_led = 0,",
            "ZL_PERIPH_sun = 1,",
            "ZL_PERIPH_lamp = 2,",
            "static struct {",
            "u16 lux;",
            "} zl_state = { .lux = (u16)120u, .bright = (u8)0u, .flag = true };",
            "static bool zl_fn_dark(u16 v_lux) {",
            "static void zl_task_100ms_0(void)",
            "zl_analog_read(ZL_PERIPH_sun)",
            "zl_gpio_set(ZL_PERIPH_led, zl_fn_dark(zl_state.lux))",
            "zl_pwm_set(ZL_PERIPH_lamp, (u8)zl_state.bright)",
            "if (zl_tick_ms % 100u == 0u) zl_task_100ms_0();",
            "zl_rt_finish();",
        ] {
            assert!(c.contains(want), "生成的 C 缺少：{want}\n----\n{c}");
        }
        // 生成物必须语法平衡
        assert_eq!(c.matches('{').count(), c.matches('}').count());
        assert_eq!(c.matches('(').count(), c.matches(')').count());
    }

    #[test]
    fn if_expression_becomes_statement_expression() {
        let (c, _) = gen_c(APP);
        // 值位置的 if/match 用 GNU 语句表达式，临时量**必须初始化**（否则 -Wmaybe-uninitialized）
        assert!(c.contains("({ u8 zl_t0 = (u8)0; if ("), "{c}");
        assert!(c.contains("zl_t0; })"), "{c}");
    }

    /// **逐字节接收（H9）**：程序真的用 `Uart.read()` **且**芯片包声明了
    /// `zl_uart_rx_init_pin` 时，引脚初始化必须走 **RX 中断版**；否则保持轮询并留注释。
    ///
    /// 这条盯住两件事：
    /// 1. `Program::uses_uart_read()` 真的能从降级后的 MIR 认出来（`read` 在 `every` 调用的
    ///    用户函数里 -- 也就是示例的真实形状）；
    /// 2. 芯片包没声明时**不静默改行为**（仍然 `zl_uart_init_pin` 加一行注释点名）。
    #[test]
    fn uart_read_uses_rx_init_only_when_the_chip_declares_it() {
        let src = r#"periph console: Uart(baud = 115_200) on board.usart1

fn pump() {
  match console.read() {
    b => { console.write([b]) }
    Empty => {}
  }
}

every 1ms {
  pump()
}
"#;
        // 先钉 MIR 判据本身：`uses_uart_read()` 必须认得出这个形状（否则后面两项没意义）
        {
            let (l, ds) = zl_mir::compile(FileId(0), src);
            assert!(ds.is_empty(), "{ds:?}");
            assert!(
                l.program.uses_uart_read(),
                "MIR 的 `uses_uart_read()` 没认出 `every` 任务里调用的 `fn pump()` 中的 console.read()"
            );
        }
        let base = || Options {
            target: RtTarget::ThumbV7m,
            chip_registers: true,
            ..Options::default()
        };

        // 1. 芯片包声明了能力 => 走 RX 中断版
        let (c, ds) = gen_c_with(
            src,
            Options {
                chip_uart_rx: true,
                ..base()
            },
        );
        assert!(ds.is_empty(), "{ds:?}");
        assert!(
            c.contains("zl_uart_rx_init_pin(zl_pins[i].port"),
            "程序用 read() 且芯片声明了钩子时必须走 RX 中断版：\n{c}"
        );

        // 2. 芯片包没声明 => 保持轮询 + 注释点名（不是静默降级，也不报错）
        let (c2, ds2) = gen_c_with(src, base());
        assert!(ds2.is_empty(), "{ds2:?}");
        assert!(
            c2.contains("zl_uart_init_pin(zl_pins[i].port"),
            "没有钩子时必须保持原轮询初始化：\n{c2}"
        );
        assert!(
            c2.contains("`read()` 走轮询"),
            "没有钩子时要在生成 C 里注释点名：\n{c2}"
        );
        assert!(
            !c2.contains("zl_uart_rx_init_pin(zl_pins"),
            "没有钩子时不该**调用**它（会链接失败；注释里点名是可以的）：\n{c2}"
        );

        // 3. 不逐字节读的程序：连注释都不该多（产物逐字节不变的判据）
        let (c3, _) = gen_c_with(
            r#"periph console: Uart(baud = 115_200) on board.usart1

every 1ms {
  console.write("X")
}
"#,
            Options {
                chip_uart_rx: true,
                ..base()
            },
        );
        assert!(!c3.contains("zl_uart_rx_init_pin(zl_pins"), "{c3}");
        assert!(!c3.contains("`read()` 走轮询"), "{c3}");
    }

    /// 真机档 UART：波特率表 + 驱动钩子 + USART 初始化
    #[test]
    fn bare_target_emits_uart_driver() {
        let src = r#"periph console: Uart(baud = 115_200) on board.usart1

state S = {
  buf: u8[8] = 0
  n: u16 = 0
}

every 10ms {
  state.n = console.rx_len()
}
"#;
        let opts = Options {
            target: RtTarget::ThumbV7m,
            chip_registers: true,
            ..Options::default()
        };
        let (c, ds) = gen_c_with(src, opts);
        assert!(ds.is_empty(), "{ds:?}");
        for want in [
            "static const u32 zl_uart_baud[]",
            "115200u, /* console */",
            "static const zl_uart_hooks zl_uart_drv",
            "zl_uart_tx_byte_pin(zl_pins[h].port, zl_pins[h].bit, b);",
            "zl_rt_set_uart_hooks((int)i, &zl_uart_drv);",
            "zl_uart_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_uart_baud[i]);",
        ] {
            assert!(c.contains(want), "生成代码缺少 `{want}`：{c}");
        }
    }

    /// 真机档 ADC：种类标志表 + 读钩子；**初始化必须按种类过滤**
    /// （曾出现"ADC 初始化遍历所有引脚 → 对没有 ADC 通道的引脚停机"的真机死机路径）
    #[test]
    fn bare_target_emits_adc_hook_with_kind_filter() {
        let src = r#"periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1

state S = {
  v: u16 = 0
}

every 10ms {
  led.set(true)
  state.v = sun.read()
}
"#;
        let opts = Options {
            target: RtTarget::ThumbV7m,
            chip_registers: true,
            ..Options::default()
        };
        let (c, ds) = gen_c_with(src, opts);
        assert!(ds.is_empty(), "{ds:?}");
        for want in [
            "static const u8 zl_kind_flags[]",
            "#define ZL_KIND_ADC 2u",
            "if ((zl_kind_flags[i] & ZL_KIND_ADC) != 0u && zl_pins[i].port != 0xFFu)",
            "return zl_adc_read_pin(zl_pins[h].port, zl_pins[h].bit);",
            "zl_rt_set_analog_hook(zl_adc_hook);",
            // GPIO 初始化也要按种类过滤（不能把模拟/PWM 引脚配成推挽输出）
            "if ((zl_kind_flags[i] & ZL_KIND_GPIO_OUT) != 0u && zl_pins[i].port != 0xFFu)",
        ] {
            assert!(c.contains(want), "生成代码缺少 `{want}`：{c}");
        }
    }

    /// 真机档 PWM：频率表 + 写钩子 + 定时器通道初始化
    #[test]
    fn bare_target_emits_pwm_hook() {
        let src = r#"periph lamp: Pwm(hz = 1_000) on board.pwm1

every 10ms {
  lamp.set(50)
}
"#;
        let opts = Options {
            target: RtTarget::ThumbV7m,
            chip_registers: true,
            ..Options::default()
        };
        let (c, ds) = gen_c_with(src, opts);
        assert!(ds.is_empty(), "{ds:?}");
        for want in [
            "static const u32 zl_pwm_hz[]",
            "1000u, /* lamp */",
            "zl_pwm_write_pin(zl_pins[h].port, zl_pins[h].bit, zl_pwm_hz[h], percent)",
            "zl_pwm_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_pwm_hz[i]);",
            "zl_rt_set_pwm_hook(zl_pwm_hook);",
        ] {
            assert!(c.contains(want), "生成代码缺少 `{want}`：{c}");
        }
    }

    /// 真机档 I²C/SPI：**总线 glue**（句柄 → 引脚函数）—— 判别值必须等于 spec 的**声明序**。
    ///
    /// 这条测的是"两处规范不要悄悄漂移"：`spec/stdlib.json` 把 `I2c.write` 的返回写成
    /// `Ok | Nack | Timeout | ArbitrationLost`，cgen 的 glue 把芯片侧错误码映射成
    /// 0/1/2/3；若有人改了 spec 里的变体顺序（或加了变体），这里立刻红。
    #[test]
    fn bare_target_bus_glue_tags_follow_the_spec_declaration_order() {
        let src = r#"periph bus: I2c.Master(speed = Fast) on chip.pb6
periph dev: Spi.Master(mode = 0, hz = 1_000_000) on chip.pa5

state S = {
  wr:  u8[1] = 0
  buf: u8[1] = 0
  code: u8 = 0
}

every 10ms {
  state.wr[0] = 0x10u8
  match bus.write(0x50u8, state.wr) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 1u8 }
    Timeout => { state.code = 2u8 }
    ArbitrationLost => { state.code = 3u8 }
  }
  match bus.read(0x50u8, inout state.buf) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 1u8 }
    Timeout => { state.code = 2u8 }
    ArbitrationLost => { state.code = 3u8 }
  }
  dev.transfer(state.wr, inout state.buf)
}
"#;
        let opts = Options {
            target: RtTarget::ThumbV7m,
            chip_registers: true,
            ..Options::default()
        };
        let (c, ds) = gen_c_with(src, opts);
        assert!(ds.is_empty(), "{ds:?}");
        for want in [
            "static const u32 zl_i2c_hz[]",
            "400000u, /* bus */",
            "#define ZL_KIND_I2C 32u",
            "#define ZL_KIND_SPI 64u",
            "zl_i2c_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_i2c_hz[i]);",
            "zl_spi_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_spi_hz[i], zl_spi_mode[i], 0u);",
            "zl_spi_len(wn < rn ? wn : rn)",
            "if (rc != ZL_SPI_OK) zl_panic(zl_spi_error_name(rc));",
        ] {
            assert!(c.contains(want), "生成代码缺少 `{want}`：{c}");
        }
        // 判别值 = spec 的声明序（不在这里另写一份名单）
        let m = zl_spec::method("I2c", "write").expect("spec 里应有 `I2c.write`");
        let vs = zl_spec::union_variants(&m.ret);
        for (variant, tag) in [
            ("Ok", "OK"),
            ("Nack", "NACK"),
            ("Timeout", "TIMEOUT"),
            ("ArbitrationLost", "ARBITRATION_LOST"),
        ] {
            let idx = vs
                .iter()
                .position(|(v, _)| v == variant)
                .unwrap_or_else(|| {
                    panic!("spec 的 `I2c.write` 返回联合里没有变体 `{variant}`：{vs:?}")
                });
            let want = format!("#define ZL_I2C_TAG_{tag} {idx}u");
            assert!(
                c.contains(&want),
                "glue 的判别值必须等于 spec 的声明序，缺 `{want}`：{c}"
            );
        }
    }

    /// 记录类型：C 结构体（声明序）+ 构造式 + 字段读写
    #[test]
    fn records_become_structs() {
        let src = r#"type Point = { x: i16, y: i16 }

fn shift(p: Point, dx: i16) -> Point {
  Point(x = p.x +% dx, y = p.y)
}

state S = {
  p: Point = Point(x = 1i16, y = 2i16)
}

every 10ms {
  state.p = shift(state.p, 1i16)
  state.p.y = 3i16
}
"#;
        let (c, ds) = gen_c(src);
        assert!(ds.is_empty(), "{ds:?}");
        for want in [
            "typedef struct {",
            "} Point;",
            ".p = { (i16)1u, (i16)2u }", // 状态里的记录初值按声明序、用字段自身类型
            "zl_state.p.x",
            "zl_state.p = zl_fn_shift(zl_state.p,", // 记录按值传参与返回
        ] {
            assert!(c.contains(want), "生成代码缺少 `{want}`：{c}");
        }
    }

    /// 内建函数内联到类型化运行时辅助（`spec/stdlib.json` 的 min/max/clamp/abs/now）
    #[test]
    fn builtins_inline_to_typed_helpers() {
        let src = r#"state S = {
  a: u16 = 0
  b: i32 = 0
  c: u16 = 0
  d: u32 = 0
}

every 10ms {
  state.a = min(9u16, 4u16)
  state.b = clamp(50i32, -10i32, 20i32)
  state.c = abs(-7i16)
  state.d = now()
}
"#;
        let (c, ds) = gen_c(src);
        assert!(ds.is_empty(), "{ds:?}");
        for want in [
            "zl_min_u16(",
            "zl_clamp_i32(",
            "zl_abs_i16(", // 辅助名按**实参**类型选
            "zl_now()",
        ] {
            assert!(c.contains(want), "生成代码缺少 `{want}`：{c}");
        }
    }

    /// 联合/记录类型的值位置临时量不能用标量 `0` 初始化（C 会报类型不兼容）
    #[test]
    fn value_position_temporaries_use_typed_zero() {
        let src = r#"type Spot = S1 | S2

state W = {
  spot: Spot = S1
}

fn next(spot: Spot) -> Spot {
  match spot {
    S1 => S2
    S2 => S1
  }
}

every 10ms {
  state.spot = next(state.spot)
}
"#;
        let (c, ds) = gen_c(src);
        assert!(ds.is_empty(), "{ds:?}");
        // 联合用**首变体**初始化（tag 0 合法），不能用标量 0
        assert!(
            c.contains("Spot zl_t0 = Spot_S1;"),
            "联合临时量必须用首变体初始化：{c}"
        );
        assert!(!c.contains("Spot zl_t0 = 0;"), "{c}");
    }

    /// 联合的"零值"必须**带载荷参数**（否则生成编不过的 C）。
    ///
    /// 实测踩过：`Reading = Lux(u16) | NoData` 且首变体带载荷时，
    /// 生成的是 `Reading zl_t0 = Reading_Lux;` —— `Reading_Lux` 是函数式宏，
    /// 光写名字编不过（C 编译器报错，我们的诊断却一路绿灯）。
    /// 规则：优先挑**无载荷**变体；全都带载荷时补 `(0)`。
    #[test]
    fn union_zero_value_carries_payload() {
        let src = r#"type Reading = Lux(u16) | NoData
state S = {
  r: u16 = 0
}
fn pick(v: u16) -> Reading {
  if v > 100u16 { Lux(v) } else { NoData }
}
every 10ms {
  state.r = match pick(120u16) {
    Lux(x) => x
    NoData => 0
  }
}
"#;
        let (c, ds) = gen_c(src);
        assert!(ds.is_empty(), "{ds:?}");
        // 零值必须是无载荷变体（合法值），不能是裸的带载荷构造器
        assert!(c.contains("Reading zl_t0 = Reading_NoData"), "{c}");
        assert!(
            !c.contains("Reading zl_t0 = Reading_Lux;"),
            "带载荷变体不能当值用：{c}"
        );
        // 全带载荷的联合必须补参数
        let src2 = r#"type Pair = A(u16) | B(u16)
state S = {
  r: u16 = 0
}
fn pick(v: u16) -> Pair {
  if v > 100u16 { A(v) } else { B(0u16) }
}
every 10ms {
  state.r = match pick(120u16) {
    A(x) => x
    B(y) => y
  }
}
"#;
        let (c2, ds2) = gen_c(src2);
        assert!(ds2.is_empty(), "{ds2:?}");
        assert!(
            c2.contains("Pair zl_t0 = Pair_A(0)") || c2.contains("Pair zl_t0 = Pair_B(0)"),
            "全带载荷的联合必须补参数：{c2}"
        );
    }

    #[test]
    fn word_operators_dispatch_by_type() {
        let src = r#"state S = {
  a: u8 = 0
  b: u8 = 0
  p: bool = true
  q: bool = false
}
every 100ms {
  state.a = state.a and state.b
  if state.p and state.q { state.b = 1 }
}
"#;
        let (c, ds) = gen_c(src);
        assert!(ds.is_empty());
        // 整数 → 逐位；bool → 逻辑
        assert!(c.contains("(zl_state.a & zl_state.b)"), "{c}");
        assert!(c.contains("(zl_state.p && zl_state.q)"), "{c}");
    }

    #[test]
    fn saturating_and_checked_use_runtime_helpers() {
        let src = r#"state S = {
  a: u8 = 0
  b: u16 = 0
}
every 100ms {
  state.a = state.a +| 1
  state.b = state.b *? 2
}
"#;
        let (c, ds) = gen_c(src);
        assert!(ds.is_empty());
        assert!(
            c.contains("zl_add_sat((u32)zl_state.a, (u32)(u8)1u, 255u)"),
            "{c}"
        );
        assert!(
            c.contains("zl_mul_chk((u32)zl_state.b, (u32)(u16)2u, 65535u)"),
            "{c}"
        );
    }

    const UNION_APP: &str = r#"type Phase = Red | Green
type Reading = Lux(u16) | NoData
periph sun: AnalogIn on board.ldr1
periph led: Gpio.Output on board.led1
state S = {
  phase: Phase = Red
  lux: u16 = 0
}
every 100ms {
  state.lux = match sun.read() {
    Lux(v) => v
    NoData => state.lux
  }
  state.phase = if state.lux < 30 { Red } else { Green }
  led.set(state.phase == Green)
}
"#;

    #[test]
    fn emits_tagged_unions_and_match() {
        let (c, ds) = gen_c(UNION_APP);
        assert!(ds.is_empty(), "{ds:?}");
        for want in [
            "typedef struct { u8 tag; } Phase;",
            "#define Phase_Red ((Phase){ .tag = 0 })",
            "static inline bool Phase_eq(Phase a, Phase b) {",
            "u16 Lux;",
            "} Reading;",
            "#define Reading_Lux(v) ((Reading){ .tag = 0, .payload.Lux = (v) })",
            "#define Reading_NoData ((Reading){ .tag = 1 })",
            "case 0: return a.payload.Lux == b.payload.Lux;",
            "static inline Reading Reading_from_zl_any(zl_any a)",
            ".phase = Phase_Red",
            "switch (zl_s",
            ".payload.Lux;",
            "Reading_from_zl_any(zl_analog_read(ZL_PERIPH_sun))",
            "Phase_eq(zl_state.phase, Phase_Green)",
        ] {
            assert!(c.contains(want), "生成的 C 缺少：{want}\n----\n{c}");
        }
        assert_eq!(c.matches('{').count(), c.matches('}').count());
    }

    const IRQ_APP: &str = r#"type Phase = Red | Green
periph led: Gpio.Output on board.led1
state S = {
  phase: Phase = Red
  count: u16 = 0
}
interrupt EXTI0 priority 2 {
  critical {
    state.count = state.count +% 1
  }
}
every 100ms {
  state.phase = if state.count % 2 == 0 { Red } else { Green }
  led.set(state.count % 2 == 0)
}
on stall(state.phase, 5s) {
  critical {
    state.count = 0
  }
}
"#;

    #[test]
    fn emits_irq_stall_critical_and_state_dump() {
        let (l, ds) = zl_mir::compile(FileId(0), IRQ_APP);
        assert!(ds.is_empty(), "{ds:?}");
        let e = emit(
            &l.program,
            &Options {
                ticks: 1000,
                irqs: vec![("EXTI0".to_string(), 250)],
                irq_numbers: Vec::new(),
                ..Options::default()
            },
        );
        assert!(e.diagnostics.is_empty(), "{:?}", e.diagnostics);
        let c = e.source;
        for want in [
            "ZL_IRQ_EXTI0 = 0, /* priority 2 */",
            "static void zl_irq_EXTI0(void) { /* priority 2 */",
            "zl_critical_enter();",
            "zl_critical_exit();",
            "zl_rt_register_irq(ZL_IRQ_EXTI0, zl_irq_EXTI0);",
            "if (zl_tick_ms % 250u == 0u) zl_irq_raise(ZL_IRQ_EXTI0);",
            "static Phase zl_stall_prev_0 = Phase_Red;",
            "static u32 zl_stall_since_0 = 0u;",
            "static void zl_stall_check_0(void) {",
            "if ((u32)(zl_tick_ms - zl_stall_since_0) >= 5000u) {",
            "zl_stall_check_0();",
            "static void zl_state_dump(void) {",
            "printf(\" phase.tag=%u\", (unsigned)zl_state.phase.tag);",
        ] {
            assert!(c.contains(want), "生成的 C 缺少：{want}\n----\n{c}");
        }
        assert_eq!(c.matches('{').count(), c.matches('}').count());
    }

    #[test]
    fn overflow_profile_follows_oq3() {
        let src = "state S = {\n  a: u8 = 0\n}\nevery 100ms {\n  state.a = state.a + 1\n}\n";
        let (l, ds) = zl_mir::compile(FileId(0), src);
        assert!(ds.is_empty());
        let dev = emit(&l.program, &Options::default());
        assert!(dev.source.contains("zl_add_chk"), "dev 档应检查溢出");
        let rel = emit(
            &l.program,
            &Options {
                release: true,
                ..Options::default()
            },
        );
        assert!(
            rel.source.contains("(zl_state.a + (u8)1u)"),
            "release 档应回绕：{}",
            rel.source
        );
    }

    #[test]
    fn emits_after_oneshot_and_invariant_checks() {
        let src = r#"type Phase = Red | Green
state S = {
  phase: Phase = Red
  n: u16 = 0
} invariant phase != Green or n >= 30
every 100ms {
  state.n = state.n +% 1
}
after 500ms {
  state.phase = Green
}
"#;
        let (l, ds) = zl_mir::compile(FileId(0), src);
        assert!(ds.is_empty(), "{ds:?}");
        let dev = emit(&l.program, &Options::default()).source;
        assert!(
            dev.contains("static bool zl_after_done_1 = false;"),
            "{dev}"
        );
        assert!(
            dev.contains("if (!zl_after_done_1 && zl_tick_ms >= 500u) { zl_after_done_1 = true; zl_after_500ms_1();"),
            "{dev}"
        );
        assert!(
            dev.contains("static void zl_check_invariants(void) {"),
            "{dev}"
        );
        assert!(
            dev.contains("zl_panic(\"invariant 失败 #1: phase != Green or n >= 30\")"),
            "{dev}"
        );
        assert!(
            dev.contains("zl_state.phase"),
            "不变式应引用 zl_state：{dev}"
        );
        assert!(!dev.contains("v_phase"), "不应引用不存在的局部变量：{dev}");
        let rel = emit(
            &l.program,
            &Options {
                release: true,
                ..Options::default()
            },
        )
        .source;
        assert!(!rel.contains("zl_check_invariants"), "{rel}");
    }

    #[test]
    fn emits_arrays_and_bounds_checks() {
        let src = r#"periph c: Uart(baud = 115_200) on board.usart1
state S = {
  buf: u8[16] = 0
}
every 100ms {
  let n: u16 = match c.take_line(inout state.buf) {
    got => got
    Empty => 0
  }
  c.write(state.buf)
}
"#;
        let (c, ds) = gen_c(src);
        assert!(ds.is_empty(), "{ds:?}");
        for want in [
            "u8 buf[16];",
            ".buf = {0}",
            "zl_uart_take_line(ZL_PERIPH_c, zl_state.buf, 16u)",
            "zl_uart_write(ZL_PERIPH_c, zl_state.buf, 16u)",
            "buf[16]=%u",
        ] {
            assert!(c.contains(want), "生成的 C 缺少：{want}\n----\n{c}");
        }
        // 动态下标 → 运行期越界检查；常量下标 → 直接访问
        let dyn_src = "state S = {\n  buf: u8[4] = 0\n  i: u16 = 0\n}\nevery 10ms {\n  let x: u8 = state.buf[state.i]\n  let y: u8 = state.buf[1]\n}\n";
        let (c2, ds2) = gen_c(dyn_src);
        assert!(ds2.is_empty(), "{ds2:?}");
        assert!(c2.contains("数组下标越界"), "{c2}");
        assert!(c2.contains("zl_state.buf[1]"), "{c2}");
        assert!(!c2.contains("zl_state.buf[1].tag"), "{c2}");
    }

    #[test]
    fn emits_indexed_assignment() {
        let src = "state S = {\n  buf: u8[4] = 0\n  i: u16 = 0\n}\nevery 10ms {\n  state.buf[0] = 7\n  state.buf[state.i] = state.buf[0]\n}\n";
        let (c, ds) = gen_c(src);
        assert!(ds.is_empty(), "{ds:?}");
        assert!(c.contains("zl_state.buf[0] = (u8)7u;"), "{c}");
        assert!(c.contains("数组下标越界"), "{c}");
        assert!(c.contains("zl_state.buf[zl_i0] = zl_state.buf[0];"), "{c}");
    }

    #[test]
    fn emits_event_handlers_and_tick_hook() {
        let src = r#"import "zhul/bluepill" as board
periph console: Uart(baud = 115_200) on board.usart1
periph led: Gpio.Output on board.led1
state S = {
  lines: u16 = 0
}
on console.rx_line(max = 80) {
  state.lines = state.lines +% 1
  led.toggle()
}
"#;
        let (c, ds) = gen_c(src);
        assert!(ds.is_empty(), "{ds:?}");
        for want in [
            "static void zl_ev_console_rx_line(void) { /* on console.rx_line */",
            "zl_rt_register_uart(ZL_PERIPH_console);",
            "zl_rt_tick(); /* 节拍钩子：产生时间驱动的事件 */",
            "if (zl_uart_poll_rx_line(ZL_PERIPH_console)) zl_ev_console_rx_line();",
            // 事件先于任务：轮询行出现在任务分发之前
        ] {
            assert!(c.contains(want), "生成的 C 缺少：{want}\n----\n{c}");
        }
        // 事件轮询与任务分发现在都在**节拍主体函数**里（`zl_tick_body`），
        // 主循环与 `step(dt)` 共用同一份 —— 所以断言「在节拍主体内、且 main 调用它」，
        // 而不是旧结构里的「直接写在 main 里」。
        let poll_at = c.find("zl_uart_poll_rx_line").unwrap();
        let body_at = c.find("static void zl_tick_body(void) {").unwrap();
        let main_at = c.find("int main").unwrap();
        assert!(poll_at > body_at, "轮询应在节拍主体内：{c}");
        assert!(
            c[main_at..].contains("zl_tick_body();"),
            "main 应调用节拍主体：{c}"
        );
        assert!(body_at < main_at, "节拍主体应在 main 之前：{c}");
        // 未登记的事件名由 HIR 拦住（这里验证轮询模板确实来自规范表）
        assert!(zl_spec::event("Uart", "rx_line").is_some());
    }

    #[test]
    fn emits_builtin_union_returns() {
        let src = "import \"zhul/bluepill\" as board\nperiph console: Uart(baud = 115_200) on board.usart1\nstate S = {\n  buf: u8[16] = 0\n  n: u16 = 0\n  b: u8 = 0\n}\nevery 100ms {\n  state.n = match console.take_line(inout state.buf) {\n    got => got\n    Empty => 0\n  }\n  state.b = match console.read() {\n    x => x\n    Empty => 0\n  }\n}\n";
        let (c, ds) = gen_c(src);
        assert!(ds.is_empty(), "{ds:?}");
        for want in [
            // 合成联合：Ok(u16) + Empty
            "typedef struct {",
            "} ZlRet_Ok_u16_Empty;",
            "#define ZlRet_Ok_u16_Empty_Ok(v)",
            "#define ZlRet_Ok_u16_Empty_Empty",
            "static inline ZlRet_Ok_u16_Empty ZlRet_Ok_u16_Empty_from_zl_any(zl_any a)",
            "ZlRet_Ok_u16_Empty_from_zl_any(zl_uart_take_line(ZL_PERIPH_console, zl_state.buf, 16u))",
            "u16 v_got = zl_s",
            ".payload.Ok;",
            // 另一个联合：Ok(u8) + Empty
            "} ZlRet_Ok_u8_Empty;",
            "ZlRet_Ok_u8_Empty_from_zl_any(zl_uart_read(ZL_PERIPH_console))",
        ] {
            assert!(c.contains(want), "生成的 C 缺少：{want}\n----\n{c}");
        }
    }

    /// `spec/stdlib.json` 的每个 C 模板，其运行时函数都必须在 `zl_rt` 头文件里存在。
    /// 这样"规范 → 生成代码 → 运行时"三者不会静默漂移。
    #[test]
    fn spec_c_templates_match_runtime_header() {
        let header = zl_rt::HEADER;
        for kind in zl_spec::KINDS {
            for m in kind.methods {
                // 模板里用到的运行时函数名（`zl_` 开头的标识符）
                let mut names: Vec<&str> = Vec::new();
                for token in
                    m.c.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                {
                    if token.starts_with("zl_") && !names.contains(&token) {
                        names.push(token);
                    }
                }
                assert!(
                    !names.is_empty(),
                    "{}.{} 的模板没有运行时调用",
                    kind.family,
                    m.name
                );
                for n in names {
                    // `PwmPair`（互补对）在 C 后端**声明级拒绝**（`check_periph_config` 的
                    // `"PwmPair"` 分支：C 侧没有互补/死区驱动接口与芯片事实）⇒ 它的 C 模板
                    // 永远不会被发出去，运行时头文件里也就没有 `zl_pwm_pair_set`。
                    // 这里登记这条**有意的例外**（不是漏实现；Xtensa 走 MCPWM 自研后端）。
                    // `Pwm.hz`（运行期改频，task-149）：**C 后端声明级 E8002**
                    // （`periph_call` 对 `Pwm.hz` 点名：C 运行时/芯片驱动没有
                    // `zl_pwm_set_hz`，未做 ✗；8051 由自研后端实现，AVR/Xtensa 点名）
                    // ⇒ 模板永远不会发出去，运行时头文件里也就没有 `zl_pwm_set_hz`。
                    // 这里登记这条**有意的例外**（不是漏实现）。
                    if kind.family == "Pwm" && m.name == "hz" {
                        continue;
                    }
                    // `Pwm.irq_count()`（task-219b 收尾）：**C 后端声明级 E8002**
                    // （`periph_call` 点名：C 的 PWM 是轮询/节拍模型，没有硬件更新中断与
                    // `zl_pwm_irq_count`；8051 自研后端已实现）⇒ 模板永远不会发出去，
                    // 运行时头文件里也就没有该符号。这里登记这条**有意的例外**。
                    if matches!(kind.family, "Pwm" | "PwmPair") && m.name == "irq_count" {
                        continue;
                    }
                    // `irq_count_reset()`（task-235，Pwm/AnalogIn）：同样是 **C 后端声明级 E8002**
                    // （`periph_call` 点名：C 没有中断计数运行时符号）⇒ 模板永远不会发出去，
                    // 运行时头文件里没有该符号。**有意的例外**（不是漏实现）。
                    if matches!(kind.family, "Pwm" | "PwmPair" | "AnalogIn")
                        && m.name == "irq_count_reset"
                    {
                        continue;
                    }
                    // `AnalogIn.irq_count()`（task-237，ADC 完成中断计数的只读 peek）：与
                    // `irq_count_reset()` 同一条理由 —— C 没有 ADC 中断与其计数运行时符号
                    // （`periph_call` 已声明级 E8002）⇒ 模板永远不发出。有意例外，不是漏实现。
                    if kind.family == "AnalogIn" && m.name == "irq_count" {
                        continue;
                    }
                    if kind.family == "PwmCapture" {
                        // **`PwmCapture`**（MCPWM 硬件捕获）由 Xtensa 自研后端实现；C 后端是
                        // 声明级 E8002（`check_periph_config`），模板永远不会发出去 ⇒ 运行时
                        // 头文件里没有 `zl_pwm_capture_*`（有意例外，不是漏实现）。
                        // `PwmPair`（task-164）**不再**是例外：C 宿主档已实现
                        // `zl_pwm_pair_*`（`zl_rt_host.c` 假模型 + `zl_rt.h` 声明），
                        // 所以这里的符号审计要真的查到它们。
                        continue;
                    }
                    if CHIP_HAL_TEMPLATE_SYMBOLS.contains(&n) {
                        // 芯片包 HAL（不是语言层运行时）：契约的**唯一来源**是芯片包的
                        // `drivers.h`，所以这里不查运行时头文件 —— 由
                        // `crates/zl/tests/wifi_hal.rs`（WiFi）与
                        // `crates/zl/tests/radio_hal.rs`（BLE / 802.15.4 / Zigbee / Thread）
                        // 逐符号断言「drivers.h 有声明 + 对应的 .c 有定义」，两处必须对上
                        // （见那张名单的说明）。
                        continue;
                    }
                    assert!(
                        header.contains(n),
                        "运行时头文件缺少 {n}（{}.{} 的模板：{}）",
                        kind.family,
                        m.name,
                        m.c
                    );
                }
            }
        }
    }

    #[test]
    fn wrong_periph_method_is_rejected_before_codegen() {
        // Gpio 没有 read()：由 HIR 按 spec 表报未解析引用（不会走到代码生成）
        let src = "periph led: Gpio.Output on board.led1\nevery 100ms {\n  led.read()\n}\n";
        let (_, ds) = zl_mir::compile(FileId(0), src);
        assert!(
            ds.iter().any(|d| d.code() == "E2001"),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
    }
}

#[cfg(test)]
mod record_order_tests {
    use super::*;
    use zl_mir::RecordDef;

    /// 记录定义必须**按依赖排序输出**：内层结构体先定义。
    ///
    /// 真实 bug：按声明序输出时，`Out` 嵌了 `In` 却在 `In` 之前定义 →
    /// C 报 `unknown type name 'In'`，于是"嵌套记录"看起来像不支持。
    #[test]
    fn nested_records_are_emitted_inner_first() {
        let records = vec![
            RecordDef {
                name: "Out".to_string(),
                fields: vec![("i".to_string(), Ty::Record(1))],
            },
            RecordDef {
                name: "In".to_string(),
                fields: vec![("a".to_string(), Ty::I16)],
            },
        ];
        let order = record_order(&records);
        assert_eq!(order, vec![1, 0], "内层 In 必须先于 Out 输出");

        // 数组字段与自引用不影响顺序，也不能死循环
        let with_array = vec![RecordDef {
            name: "A".to_string(),
            fields: vec![("b".to_string(), Ty::Array(0)), ("c".to_string(), Ty::I16)],
        }];
        assert_eq!(record_order(&with_array), vec![0]);
    }
}
