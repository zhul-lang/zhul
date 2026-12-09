//! zl-rt —— 运行时接口与宿主档实现（P1b）。
//!
//! 运行时用 C 写：真机上它就是 HAL 之上薄薄的一层，宿主上它是**可观测的桩**，
//! 让「源码 → C → 可执行 → 断言行为」这条闭环不需要任何交叉工具链就能验证。
//!
//! 设计依据：[`docs/06-编译器后端与运行时.md`](../../docs/06-编译器后端与运行时.md)。
//! 真机档（SysTick / 启动文件 / 链接脚本）随 P2 落地。

/// 运行时头文件 `zl_rt.h`。
pub const HEADER: &str = include_str!("../runtime/zl_rt.h");

/// 宿主档运行时实现 `zl_rt_host.c`。
pub const HOST_SOURCE: &str = include_str!("../runtime/zl_rt_host.c");

/// 真机档运行时实现（裸机：SysTick 节拍，无 stdio）。
pub const BARE_SOURCE: &str = include_str!("../runtime/zl_rt_bare.c");

/// 调试打印（`dbg.println` / `dbg.print_hex` / `dbg.dropped`）的**唯一实现**。
///
/// 它是一个**被两档运行时各自 `#include` 一次**的头文件（不是单独编译的翻译单元）：
/// 拼接、定宽十六进制、行缓冲、有界超时与丢弃计数在两档里必须逐字同义，写成两份就是
/// 「同一逻辑写两处」。每档只提供 `zl_dbg_sink_ready` / `zl_dbg_sink_write` 两个原语。
pub const DBG_IMPL: &str = include_str!("../runtime/zl_rt_dbg.h");

/// 真机档启动文件（Arm：向量表 + Reset_Handler）。
pub const STARTUP: &str = include_str!("../runtime/startup_stm32f103.c");

/// 真机档启动文件（RISC-V：Reset_Handler + trap 入口）。
pub const STARTUP_RISCV: &str = include_str!("../runtime/startup_riscv.c");

/// 软件整数除法/取余运行时（S19 ② + S19b）。
///
/// **只在目标没有硬件除法时编进真机档**（判据是指令集包的 `hw_divide`，见
/// `spec/packages.md` §4.2 与 [`SoftDivPlan::of`]）—— 无条件编进去会在有硬件除法
/// 的目标上白占体积，也会与用户自己链的 compiler-rt/libgcc 抢符号。
/// 同一份源码同时给两套符号名：通用名（`__udivsi3` 等，RISC-V 用）与
/// Arm EABI 名（`__aeabi_*`）。
pub const SOFTDIV_SOURCE: &str = include_str!("../runtime/zl_rt_softdiv.c");

/// 真机档要编哪些运行时文件（**策略的载体**：一处决定，`zl build` 与测试都问它）。
///
/// 为什么要有这个类型：以前运行时文件表只按**架构**选（`runtime_files_for(BareArch)`），
/// "要不要软除法"这件事没有地方表达。而它恰恰是 S19 的核心判定。今天的选择规则是
/// **只看架构有没有软除法实现**（不看程序用不用 `/`、`%`）：
/// 有硬件除法的目标也要带（**64 位除法只有它提供**），没有硬件除法的目标更要带
///（32 位与 64 位都要它）。进不进镜像交给链接器的 `--gc-sections`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeFiles {
    /// 基础运行时（头 + `zl_rt_bare.c` + 启动文件）。
    Base,
    /// 基础运行时 + 软件除法（`zl_rt_softdiv.c`）。
    WithSoftDiv,
}

/// **这个目标（的 32 位与 64 位除法）在这个程序下**该怎么办。
///
/// 这是 S19 ③ 与 S19b 的**唯一判定点**：`zl build` 的 `E9313` 与"编不编
/// `zl_rt_softdiv.c`"都问它，不许两处各判一次（两处各判一次就会漂移：
/// 一处说"能编"、另一处说"要报错"）。
///
/// 三个输入各自是"唯一来源"：
/// - `has_hw_divide`：指令集包的 `hw_divide`（`spec/packages.md` §4.2 的 CPU 事实）；
/// - `uses_int_div`：**ZL 程序**里有没有整数 `/` 或 `%`（MIR 的 `uses_int_div()`）；
/// - `soft_div_runtime`：**这个架构的运行时里有软除法实现吗**（[`RuntimeFiles::soft_div_available`]）。
///
/// **`has_hw_divide` 只管 32 位**（2026-10-16 补）：`u64 / u64` 在**任何** Cortex-M / RV32
/// 上都没有硬件指令（`UDIV`/`SDIV` 都只做 32 位），clang 一律降级成 `__aeabi_uldivmod` /
/// `__udivdi3` 这类库调用。所以"目标有硬件除法"**不**等于"64 位除法可用"——
/// 64 位那条路的可用性只取决于 `soft_div_runtime`（`zl_rt_softdiv.c` 里就有那两个入口）。
/// 这就是为什么 `HwDivide` 也要把软除法文件带进构建（由 `--gc-sections` 决定进不进镜像）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoftDivPlan {
    /// 目标有硬件除法：**32 位** `/`、`%` 直接编成除法指令。
    ///
    /// 仍要带 `zl_rt_softdiv.c`：**64 位** `/`、`%` 只有它提供
    ///（`zl_sd_uldivmod` / `zl_sd_ldivmod`，以及 AEABI/RISC-V 的 libcall 名）。
    /// 不带的后果是链接期 `undefined symbol: __aeabi_uldivmod`（M3/M4 上实测过）。
    /// 实测代价为 0：未被引用的函数被 `--gc-sections` 丢掉，M3 的五种产物逐字节不变。
    HwDivide,
    /// 没有硬件除法，**架构的运行时里有软除法** ⇒ 把它编进构建。
    ///
    /// **不按"程序用没用 `/`、`%`"做取舍**（S19b 的教训）：除法还会藏在**运行时与
    /// 芯片包的 C** 里，编译期看不见 —— `zl_rt_bare.c` 的节拍重装值
    /// （`ZL_CLOCK_SYSCLK_HZ / hz`）就是一处。曾经按程序事实省这份文件，结果是
    /// M0/M0+ 上"程序里一个 `/` 都没有、却链接期报 `undefined symbol: __aeabi_uidiv`"。
    /// 多带的代价由链接器兜：`--gc-sections` 会把没被引用的部分丢掉
    ///（实测：RV32EC 的 nodiv 程序带与不带，`app.bin` 与符号表逐字节相同）。
    Bundle,
    /// 没有硬件除法、架构里也**没有**软除法运行时，而**程序**里出现了 `/`、`%`
    /// ⇒ `zl build` 在编译期点名 `E9313`（不许拖到链接期只报 `undefined symbol`）。
    ///
    /// 这一档**今天有真目标命中**：`zhul/rv32i`（不带 M 扩展的 RV32I 基线，
    /// `soft_div = false` —— 见 `spec/packages.md` §4.2 的 `soft_div` 字段）。
    /// 内置的另外 11 个指令集包都声明了自带软除法。
    Unavailable,
    /// 没有硬件除法、没有软除法运行时、**程序**里也没有 `/`、`%`：照常编译。
    /// 这一档的产物里若仍有除法，只可能来自运行时/芯片包的 C —— 那会由链接期报错兜底
    ///（这一档没有可用的软除法符号可给）。
    NotNeeded,
}

/// **程序**里用到了哪些整数除法（`/`、`%`）—— 判定的"程序事实"，宽度也算事实。
///
/// 为什么宽度要单独一档（2026-10-16）：`u64 / u64` 在**任何** Cortex-M / RV32 上都没有
/// 硬件指令，clang 一律降级成 `__aeabi_uldivmod` / `__udivdi3` 这类库调用。所以
/// "没有硬件除法也没软除法"这个条件对 32 位成立、对 64 位**并不成立** ——
/// 64 位那条只看"软除法实现有没有（`soft_div_runtime`）"。
/// 把宽度并进判定，才不会出现"程序里只有 32 位除法、却被 64 位那条规则拦下"的误报。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsesDiv {
    /// 程序里没有 `/`、`%`。
    None,
    /// 只有 8/16/32 位操作数（走 `UDIV`/`SDIV` 或 32 位软除法例程）。
    Only32,
    /// 只有 64 位操作数（**没有**硬件指令，只有库调用）。
    Only64,
    /// 两种宽度都有。
    Both,
}

impl UsesDiv {
    /// 从"有没有 32 位除法""有没有 64 位除法"两个扫描结果合成（`zl-mir` 给出）。
    pub fn of(uses32: bool, uses64: bool) -> UsesDiv {
        match (uses32, uses64) {
            (false, false) => UsesDiv::None,
            (true, false) => UsesDiv::Only32,
            (false, true) => UsesDiv::Only64,
            (true, true) => UsesDiv::Both,
        }
    }

    /// 程序里有没有**任何一种**整数除法（32 位或 64 位）。
    pub fn any(self) -> bool {
        !matches!(self, UsesDiv::None)
    }

    /// 程序里有没有 **64 位**整数除法。
    pub fn wide(self) -> bool {
        matches!(self, UsesDiv::Only64 | UsesDiv::Both)
    }

    /// 程序里有没有 **8/16/32 位**整数除法。
    pub fn narrow(self) -> bool {
        matches!(self, UsesDiv::Only32 | UsesDiv::Both)
    }
}

impl SoftDivPlan {
    /// 按**目标事实**与**程序事实**判定（判定的唯一入口，见类型文档）。
    ///
    /// 三条判据的顺序不是风格问题：
    /// 1. 架构**有**软除法 ⇒ 一定带上（`Bundle`/`HwDivide`），什么都不用报 ——
    ///    32 位有硬件就用硬件、没有就用这份软除法，64 位一律用它；
    /// 2. 架构**没有**软除法、程序用了 **64 位**除法 ⇒ 必报（64 位没有硬件可言）；
    /// 3. 架构没有软除法、程序只用了 32 位、而目标**没有**硬件除法 ⇒ 必报；
    ///    目标有硬件除法 ⇒ 32 位那条照常编（`HwDivide`），只是 64 位不可用。
    pub fn of(has_hw_divide: bool, uses: UsesDiv, soft_div_runtime: bool) -> SoftDivPlan {
        if soft_div_runtime {
            return if has_hw_divide {
                SoftDivPlan::HwDivide
            } else {
                SoftDivPlan::Bundle
            };
        }
        if uses.wide() {
            // 64 位除法没有硬件指令，只有库调用；库又不给 ⇒ 编译期点名，不许拖到链接期。
            return SoftDivPlan::Unavailable;
        }
        if has_hw_divide {
            SoftDivPlan::HwDivide
        } else if uses.any() {
            SoftDivPlan::Unavailable
        } else {
            SoftDivPlan::NotNeeded
        }
    }

    /// 这条判定要不要把 `zl_rt_softdiv.c` 编进构建。
    pub fn runtime_files(self) -> RuntimeFiles {
        match self {
            // **HwDivide 也要带**：64 位 `/`、`%` 的实现只在这份文件里（见类型文档）
            SoftDivPlan::Bundle | SoftDivPlan::HwDivide => RuntimeFiles::WithSoftDiv,
            _ => RuntimeFiles::Base,
        }
    }

    /// 这条判定是不是"编译期点名 `E9313`"。
    pub fn is_unavailable(self) -> bool {
        self == SoftDivPlan::Unavailable
    }
}

impl RuntimeFiles {
    /// 按**目标事实**与**程序用不用整数除法**选运行时文件（[`SoftDivPlan`] 的薄包装）。
    pub fn of(has_hw_divide: bool, uses: UsesDiv, soft_div_runtime: bool) -> RuntimeFiles {
        SoftDivPlan::of(has_hw_divide, uses, soft_div_runtime).runtime_files()
    }

    /// 该**架构**的运行时里有没有软除法实现（`zl_rt_softdiv.c` 有没有为它准备符号）。
    ///
    /// S19b 之后**两种架构都有**：RISC-V 用通用名（`__udivsi3`/`__umodsi3`/…），
    /// Arm 用 AEABI 名（`__aeabi_uidiv`/`__aeabi_uidivmod`/…/`__aeabi_ldivmod`）。
    /// 它是"③ 的判定条件"里的第二项。
    ///
    /// **它同时管 64 位**（2026-10-16）：`__aeabi_uldivmod`/`__aeabi_ldivmod` 与
    /// `__udivdi3` 族都在这份源码里，所以"有没有它"就是"64 位除法能不能算对"。
    /// 指令集包可以用 `soft_div = false` 声明"这个核没有自带的软除法实现"
    ///（`spec/packages.md` §4.2），那时本函数返回 false、判定落到 `Unavailable`。
    pub fn soft_div_available(arch: BareArch) -> bool {
        match arch {
            // 通用名：`__udivsi3` / `__umodsi3` / `__divsi3` / `__modsi3`（32 位）
            // 以及 `__udivdi3` / `__umoddi3` / `__divdi3` / `__moddi3`（64 位，RISC-V 用）
            BareArch::RiscV => true,
            // Arm EABI：`__aeabi_uidiv` / `__aeabi_uidivmod` / `__aeabi_idiv` /
            // `__aeabi_idivmod`（32 位）与 `__aeabi_uldivmod` / `__aeabi_ldivmod`（64 位，S19b）
            BareArch::Arm => true,
        }
    }
}

/// 真机档运行时**静态缓冲的容量**（按芯片包声明的 RAM 与引脚数缩放）。
///
/// 为什么要有它：`zl_rt_bare.c` 里的共享静态缓冲原来是写死的 ——
/// `uart_buf[32][32]` = **1024 B**、GPIO 记账 `4 × 32 × 4` = **512 B**，加其余约 300 B
/// 一共 **1844 B**。20 KB RAM 的 F103 上只占 9%，而 **2 KB SRAM 的 CH32V003**
/// 上剩不到 200 B：一个"只调用驱动包里一个函数"的工程会被算成
/// `静态 1868 + 栈上界 321 > 2048` ⇒ 构建期误报 `E9120`，**而真实镜像其实能烧**。
///
/// 缩放规则（**只有这一处**，`zl build` 与测试都问它）：
///
/// | 芯片 RAM | 通道数 | 说明 |
/// | --- | --- | --- |
/// | `> 4096` B | **32**（历史默认值） | 大 RAM 芯片**一个字节都不缩**：F103 20 KB、RP2040 264 KB、ESP32-C3 384 KB 全部照旧 |
/// | `<= 4096` B | `min(32, max(引脚数, 外设句柄数) + 2)` | 小 RAM 芯片按"这颗芯片最多能绑几个脚"定，多留 2 个给没有引脚的外设（`Dbg`）|
///
/// 为什么以**引脚数**为基准而不是随手取个 8：每个 `periph … on <脚>` 必须绑**不同**的物理脚
///（同一脚绑两次报 `E9011`），所以"句柄数 ≤ 引脚数 + 无脚外设"是结构性成立的上界；
/// 再以**实际句柄数**兜底（`max`），越界在构建期就不可能发生。这里不按"程序里确实用了几个
/// 串口"缩 `uart_buf` —— 它是按句柄号索引的，缩到 UART 个数会越界写。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeBudget {
    /// 单通道的容量（GPIO 记账 / UART 行缓冲都按它开）。
    pub lanes: u32,
    /// 该芯片的 RAM 大小（字节，报告与注释用）。
    pub ram_len: u32,
    /// 芯片包 `[pin.*]` 的条数。
    pub pins: u32,
    /// 这个程序的外设句柄数（`zl_pins[]` 的长度）。
    pub periphs: u32,
    /// 是否编了**串口逐字节接收**那套（`Uart.read()` ⇒ `-DZL_HAS_UART_RX_RING=1`）。
    ///
    /// 那时运行时多开 `ZL_UART_BUF_MAX × 128 B` 的 RX 环（按句柄号索引，所以按通道数开）。
    /// 默认 `false`：**不用 `read()` 的程序静态 RAM 与改动前逐字节相同**（H9 的硬约束）。
    pub uart_rx_ring: bool,
}

impl RuntimeBudget {
    /// RAM 超过这个数就**保持历史默认值**（32 通道 / 1024 B + 512 B）。
    ///
    /// 为什么是 4 KB：1844 B 的静态内存在 4 KB RAM 上占 45%，与"栈要留够"冲突；
    /// 而 4 KB 以上的芯片（F103 20 KB 起）继续用 32 通道最省事 —— **不让大 RAM 芯片
    /// 的行为发生变化**是这一版最硬的约束（历史数字逐字节不变）。
    pub const SMALL_RAM_MAX: u32 = 4096;
    /// 大 RAM 芯片的通道数（= 历史值；改它就会改 F103 的资源报告）。
    pub const FULL_LANES: u32 = 32;
    /// 小 RAM 芯片多留的通道数：给"没有引脚的外设"（典型是 `periph dbg: Dbg on <uart>`）。
    pub const SLACK_LANES: u32 = 2;

    /// 按芯片事实与程序事实算出通道数。
    pub fn of(ram_len: u32, pins: usize, periphs: usize) -> Self {
        let pins = pins as u32;
        let periphs = periphs as u32;
        let lanes = if ram_len > Self::SMALL_RAM_MAX {
            Self::FULL_LANES
        } else {
            let need = pins.max(periphs).saturating_add(Self::SLACK_LANES);
            need.clamp(1, Self::FULL_LANES)
        };
        Self {
            lanes,
            ram_len,
            pins,
            periphs,
            uart_rx_ring: false,
        }
    }

    /// 打开"串口逐字节接收"的 RAM 账（见 [`Self::uart_rx_ring`]）。
    pub fn with_uart_rx_ring(mut self, on: bool) -> Self {
        self.uart_rx_ring = on;
        self
    }

    /// 编译期预算头（`zl_chip_budget.h`）的内容 —— 由 `zl build` 写进构建目录，
    /// 运行时用 `__has_include` 引它（见 `zl_rt_bare.c` 顶部的预算段）。
    ///
    /// 每个宏都包在 `#ifndef` 里：芯片包想自己定（`drivers.h` 先被包含）就直接生效。
    pub fn header(&self) -> String {
        format!(
            "/* 由 `zl build` 生成（勿手改）：运行时静态缓冲的容量。\n\
             * 事实来源：芯片包 `chip.toml` 的 `ram_len` 与 `[pin.*]` 条数 + 本程序的外设句柄数。\n\
             * 规则与理由见 crates/zl-rt/src/lib.rs 的 `RuntimeBudget`（docs/07 §6、docs/17 §21）。 */\n\
             #ifndef ZL_CHIP_RAM_LEN\n#define ZL_CHIP_RAM_LEN {}u\n#endif\n\
             #ifndef ZL_CHIP_PIN_COUNT\n#define ZL_CHIP_PIN_COUNT {}u\n#endif\n\
             #ifndef ZL_CHIP_PERIPH_COUNT\n#define ZL_CHIP_PERIPH_COUNT {}u\n#endif\n\
             #ifndef ZL_GPIO_TRACK_MAX\n#define ZL_GPIO_TRACK_MAX {}u\n#endif\n\
             #ifndef ZL_UART_BUF_COUNT\n#define ZL_UART_BUF_COUNT {}u\n#endif\n",
            self.ram_len, self.pins, self.periphs, self.lanes, self.lanes
        )
    }

    /// 通道数对应的静态 RAM 估算（**只用于报告与测试**，不是容量门禁的输入）。
    ///
    /// 单通道的账（32 位目标）：GPIO 四个记数数组 `4 × 4` + `uart_hooks` 4 +
    /// `uart_buf` 32（`ZL_UART_LINE_MAX`）+ `uart_len` 2 + `uart_line_ready` 1 = **55 B**。
    ///
    /// 逐字节模式（[`Self::uart_rx_ring`]）再加 **128 B/通道** 的 RX 环。
    /// 这只是**估算**（报告与测试用）；容量门禁看的是**链接出来的真实镜像**。
    pub fn static_bytes(&self) -> u32 {
        let ring = if self.uart_rx_ring { 128 } else { 0 };
        self.lanes * (55 + ring)
    }
}

/// 串口每路的行缓冲长度（`zl_rt.h` 里的同一个数，报告/估算用）。
pub const ZL_UART_LINE_MAX: u32 = 32;

/// 芯片资源上限（链接与资源报告用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryMap {
    /// Flash 起始地址。
    pub flash_origin: u32,
    /// Flash 大小（字节）。
    pub flash_len: u32,
    /// RAM 起始地址。
    pub ram_origin: u32,
    /// RAM 大小（字节）。
    pub ram_len: u32,
}

/// STM32F103C8T6 的内存布局。
pub const STM32F103C8T6: MemoryMap = MemoryMap {
    flash_origin: 0x0800_0000,
    flash_len: 64 * 1024,
    ram_origin: 0x2000_0000,
    ram_len: 20 * 1024,
};

/// 按**架构**选启动文件与链接脚本。
///
/// 为什么不是按 `Target`：`Target::ThumbV7m` 这个名字是历史遗留的"真机档"，
/// 它现在同时装着 Arm 与 RISC-V 两类目标（见 docs/15 S18）。启动文件与链接脚本
/// 是**架构相关**的（Arm 有内存里的向量表与 `0x08000000` 那套；RISC-V 没有），
/// 所以这两处必须问架构，而不是问"是不是真机档"。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BareArch {
    /// Cortex-M（Thumb）：向量表在 Flash 起始。
    Arm,
    /// RISC-V：`mtvec` + 通用 trap 入口，启动代码自己设栈。
    RiscV,
}

impl BareArch {
    /// 文件名与内容（写进产物目录、逐个编译）。
    pub fn startup(self) -> (&'static str, &'static str) {
        match self {
            BareArch::Arm => ("startup_stm32f103.c", STARTUP),
            BareArch::RiscV => ("startup_riscv.c", STARTUP_RISCV),
        }
    }

    /// 命令行/报告用的名字。
    pub fn name(self) -> &'static str {
        match self {
            BareArch::Arm => "Arm（Cortex-M）",
            BareArch::RiscV => "RISC-V",
        }
    }
}

/// 按**芯片的内存事实**生成链接脚本。
///
/// 以前这里是一个写死的 `stm32f103c8t6.ld`：换一颗芯片（Flash/RAM 不同、
/// 甚至起始地址不同）就会拿到**错误的地址** —— 那是"能构建、上板不跑"的典型来源。
/// 现在脚本从 `MemoryMap` 生成，芯片包说什么，链接脚本就是什么。
pub fn linker_script(map: &MemoryMap) -> String {
    linker_script_page_aligned(map, BareArch::Arm, 0)
}

/// 按**芯片内存事实 + 架构**生成链接脚本（真机档的唯一来源）。
///
/// 两处架构差异（不是风格问题）：
/// - Arm 的入口是内存里的向量表（`.isr_vector`，第一个字就是栈顶），链接脚本必须
///   在 Flash 起始保留它；
/// - RISC-V 没有内存向量表（`mtvec` 是 CSR，栈由启动代码自己设），所以**不能**
///   生成 `.isr_vector`，否则 `.bin` 的第一个字会被当成栈顶/入口（那是 Arm 的约定）。
///
/// 等价于 `page_align = 0`（历史行为，见 [`linker_script_page_aligned`]）。
pub fn linker_script_for(map: &MemoryMap, arch: BareArch) -> String {
    linker_script_page_aligned(map, arch, 0)
}

/// [`linker_script_for`] 的完整形式：`page_align` 非 0 时给 `.data` 的**装载镜像**
/// 单独开一个页对齐的存储区。
///
/// **为什么需要它**：ESP 家族的镜像格式硬性要求"两个 flash 段不能落在同一个 MMU 页"
/// （esptool `bin_image.py: ESP32FirmwareImage.save()` 里 `segment.addr // IROM_ALIGN ==
/// last_addr // IROM_ALIGN` 直接 FatalError）。而 `.data` 的初值默认紧跟 `.text` 之后
/// ⇒ 与 `.text` 同页 ⇒ **打不出镜像**（实测：0x42000560 与 0x42000000）。给 `.data` 一个
/// 自己的页之后，两个 PT_LOAD 的 `p_paddr` 差整整一页，镜像里就是两个 flash 段。
/// 代价是镜像里出现一段最多 64 KB 的零填充（MMU 页的粒度，不是我们的选择）。
pub fn linker_script_page_aligned(map: &MemoryMap, arch: BareArch, page_align: u32) -> String {
    linker_script_boot_aligned(map, arch, page_align, Reserve::None)
}

/// 镜像**头部要预留多少字节**（引导契约的一部分，见 [`Reserve`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reserve {
    /// 不预留：向量表就在 Flash 起始（STM32 等）。
    None,
    /// 头部预留 `n` 字节（次级引导的槽位，**不进 ELF、也不该被代码占用**）。
    ///
    /// RP2040 就是这一档：`n = 256`，Flash 偏移 0 是二级引导、向量表在 `+0x100`。
    /// 预留之后链接脚本里的 `FLASH` 区从 `origin + n` 开始 —— 于是**代码段自己不会
    /// 覆盖二级引导**（覆盖了会静默产出一个起不来的镜像）。
    Head(u32),
}

/// 链接脚本的完整形式：`page_align`（ESP 的分页）+ `reserve`（引导镜像的头部预留）。
///
/// `reserve` 只影响 `FLASH` 区的起点；`.bin` 的起始地址仍然是 `map.flash_origin`
/// （镜像的基址是芯片事实，不由预留改），二级引导由 [`fixup_flash_image`] 填进去。
pub fn linker_script_boot_aligned(
    map: &MemoryMap,
    arch: BareArch,
    page_align: u32,
    reserve: Reserve,
) -> String {
    linker_script_full(map, arch, page_align, reserve, None)
}

/// 链接脚本的**最终形态**：多了 `image_def`（RP2350 的 `IMAGE_DEF` 槽位）。
///
/// 拆成两层是为了让"要不要 IMAGE_DEF"这件事**只由芯片包的配置决定**
/// （`[chip.boot] layout` + `[boot.rp] image_def`），而不是靠调用方记得多传一个布尔。
///
/// `image_def` 是**块的字节本身**（来自芯片包的 `[boot.rp] image_def`）：
/// 内核不认识它，只把它按数据手册要求的落点写出去 —— 换一颗芯片就是换一段字节。
pub fn linker_script_full(
    map: &MemoryMap,
    arch: BareArch,
    page_align: u32,
    reserve: Reserve,
    image_def: Option<&[u8]>,
) -> String {
    let k = |n: u32| format!("{}K", n / 1024);
    let (mem_extra, data_region) = if page_align == 0 || map.flash_len <= page_align {
        (String::new(), "FLASH".to_string())
    } else {
        (
            format!(
                "  FLASH_DATA (rx) : ORIGIN = 0x{:08X}, LENGTH = {}\n",
                map.flash_origin + page_align,
                k(map.flash_len - page_align)
            ),
            "FLASH_DATA".to_string(),
        )
    };
    // 头部预留：`LENGTH` 相应减少 —— 否则"预留 + 代码"的总和会超出 Flash 而链接器不知道。
    let head_reserve = match reserve {
        Reserve::None => 0,
        Reserve::Head(n) => n,
    };
    let flash_origin = map.flash_origin + head_reserve;
    let flash_len = map.flash_len.saturating_sub(head_reserve);
    let head = format!(
        "/* 由 zl 按芯片内存事实与架构生成（见 spec/packages.md §4.3/§4.4）—— 不要手改，改 chip.toml */\n\
         ENTRY(Reset_Handler)\n\n\
         MEMORY\n{{\n  FLASH (rx)  : ORIGIN = 0x{flash:08X}, LENGTH = {flen}\n{mem_extra}           RAM   (rwx) : ORIGIN = 0x{ram:08X}, LENGTH = {rlen}\n}}\n\n         _estack = ORIGIN(RAM) + LENGTH(RAM);\n\n         SECTIONS\n{{\n",
        flash = flash_origin,
        flen = k(flash_len),
        ram = map.ram_origin,
        rlen = k(map.ram_len),
    );
    let vectors = match arch {
        // Arm：向量表必须落在 Flash 起始（首字 = 初始栈顶、次字 = 复位入口）
        //
        // RP2040 例外：向量表落在 **Flash 起始 + 0x100**（引导 ROM 先把偏移 0 的
        // 256 字节二级引导读进 SRAM、由它把 VTOR 设到 `XIP_BASE + 0x100`），
        // 所以那里的"起点"是预留之后的 `FLASH` 区起点，脚本这行本身不用改。
        BareArch::Arm => "  .isr_vector : {\n    KEEP(*(.isr_vector))\n  } > FLASH\n\n",
        // RISC-V：没有内存向量表。`.text.init`（启动代码）由 ENTRY 保证可达，
        // 但仍然 KEEP，避免 `--gc-sections` 把它回收掉（它是入口，不靠引用计数活）。
        BareArch::RiscV => "  .text.init : {\n    KEEP(*(.text.init))\n  } > FLASH\n\n",
    };
    let tail = format!(
        "  .text : {{\n    *(.text*)\n    *(.rodata*)\n    . = ALIGN(4);\n  }} > FLASH\n\n           _sidata = LOADADDR(.data);\n           .data : {{\n    . = ALIGN(4);\n    _sdata = .;\n    *(.data*)\n    . = ALIGN(4);\n    _edata = .;\n  }} > RAM AT > {data_region}\n\n           .bss : {{\n    . = ALIGN(4);\n    _sbss = .;\n    *(.bss*)\n    *(COMMON)\n    . = ALIGN(4);\n    _ebss = .;\n  }} > RAM\n\n           /DISCARD/ : {{ *(.ARM.exidx*) *(.comment) *(.note*) }}\n}}\n"
    );
    let mut out = format!("{head}{vectors}{tail}");
    if let Some(def) = image_def {
        // `IMAGE_DEF` 的落点与字节口径是**引导 ROM 契约**，实现在 `zl-rp-boot`。
        out = zl_rp_boot::inject_image_def(&out, def);
    }
    out
}

// ─────────────────── 引导 ROM 契约（Step 3 起在 `zl-rp-boot`） ───────────────────
//
// `fixup_flash_image` / `FlashImageRules` / `find_image_def` / `bootrom_checksum` /
// `sha256` / `sha256_hex` 的**实现**搬到了 `zl-rp-boot`（RP 引导 ROM 的事实）。
// 这里保留同名再导出：`zl_rt::…` 这条既有路径（含 `crates/zl/tests/rp_boot_images.rs`
// 对 `zl_rt::bootrom_checksum` 的独立复算断言）因此**一行都不用改**。
pub use zl_rp_boot::{FlashImageRules, bootrom_checksum, find_image_def, sha256, sha256_hex};

/// 收尾补镜像（**兼容薄壳**）：实现与全部判据在 [`zl_rp_boot::fixup_flash_image`]。
///
/// 保留它只为一条既有路径：`crates/zl/tests/rp_boot_images.rs` 用 `&MemoryMap` 调用；
/// `zl` 主流程已经直接调 `zl_rp_boot::fixup_flash_image(bin, map.flash_origin, …)`
/// （`flash_origin` 是这里唯一用到 `MemoryMap` 的字段）。
pub fn fixup_flash_image(
    bin: &mut [u8],
    map: &MemoryMap,
    blob: Option<&[u8]>,
    sha256: Option<&str>,
    rules: &FlashImageRules,
) -> Result<String, String> {
    zl_rp_boot::fixup_flash_image(bin, map.flash_origin, blob, sha256, rules)
}

/// 目标档位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// 宿主（本机可执行）：节拍 1ms，外设是桩。
    Host,
    /// 真机（Cortex-M3）。
    ThumbV7m,
}

impl Target {
    /// 命令行名字。
    pub fn name(self) -> &'static str {
        match self {
            Target::Host => "host",
            Target::ThumbV7m => "thumbv7m-none-eabi",
        }
    }

    /// 从命令行解析。
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "host" | "x86_64" | "aarch64" => Some(Target::Host),
            "thumbv7m" | "thumbv7m-none-eabi" | "stm32f103" => Some(Target::ThumbV7m),
            _ => None,
        }
    }

    /// 该档位需要的运行时文件（文件名, 内容）。真机档默认按 **Arm** 选启动文件，
    /// 且**不带**软除法（与 [`Target::runtime_files_for`] 的 `RuntimeFiles::Base` 等价）。
    pub fn runtime_files(self) -> Vec<(&'static str, &'static str)> {
        self.runtime_files_for(BareArch::Arm, RuntimeFiles::Base)
    }

    /// 该档位需要的运行时文件，真机档按**架构**选启动文件、按 [`RuntimeFiles`] 决定
    /// 要不要带上软件除法实现。
    pub fn runtime_files_for(
        self,
        arch: BareArch,
        softdiv: RuntimeFiles,
    ) -> Vec<(&'static str, &'static str)> {
        match self {
            Target::Host => vec![
                ("zl_rt.h", HEADER),
                ("zl_rt_host.c", HOST_SOURCE),
                ("zl_rt_dbg.h", DBG_IMPL),
            ],
            Target::ThumbV7m => {
                let (startup_name, startup_src) = arch.startup();
                let mut files = vec![
                    ("zl_rt.h", HEADER),
                    ("zl_rt_bare.c", BARE_SOURCE),
                    ("zl_rt_dbg.h", DBG_IMPL),
                    (startup_name, startup_src),
                ];
                // 只在策略要求时多一份：目标没有硬件除法、程序真的用 `/`/`%`
                if softdiv == RuntimeFiles::WithSoftDiv {
                    files.push(("zl_rt_softdiv.c", SOFTDIV_SOURCE));
                }
                files
            }
        }
    }
}

/// C 后端的优化档位（**唯一来源**：`zl` CLI 与测试都问它）。
///
/// 放在库里而不是 CLI 里，是为了让"选项本身"可被测试断言 ——
/// LTO 的收益在宿主档耗时（−26% ~ −31%）与体积（−6.8%）上，而耗时随机器负载抖动、
/// 不适合进回归门禁；体积降幅又小于体积门禁的 10% 阈值。于是把"选项"钉住最实在：
/// 它一旦消失，`release_host_build_uses_lto` 这类断言立刻红。
///
/// 档位选择的依据见 `docs-site/toolchain/performance.md`：
/// - debug 保持 `-O0`（编译最快、可调试——开发体验优先）；
/// - release 用 `-O2 -flto`（发布件的运行时优先，实测 −20.7% 耗时、−6.8% 体积）；
/// - 真机档**不带 `-flto`**：资源报告按目标文件汇总，而 `-flto` 之后 `.o` 是 LLVM bitcode，
///   解析器读不了 —— 要吃这份收益得先把报告改成从链接产物出。
pub fn c_opt_flags(release: bool, bare_metal: bool) -> &'static [&'static str] {
    if !release {
        return &["-O0"];
    }
    if bare_metal {
        &["-O2"]
    } else {
        &["-O2", "-flto"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ① 运行时静态缓冲按芯片 RAM 与引脚数缩放（`RuntimeBudget`）。
    ///
    /// 四条：大 RAM 芯片**一个字节都不缩**（F103 20 KB / ESP32-C3 384 KB 仍是 32 通道）、
    /// 2 KB 的 CH32V003 按 18 个脚缩到 20 通道、句柄数比引脚多时以句柄数为准、
    /// 生成的头把两个容量都写出来（运行时读它们）。
    #[test]
    fn runtime_budget_scales_by_chip_ram_and_pins() {
        // F103C8T6：20 KB / 17 个 [pin.*] —— 与历史值**完全一致**（32 通道 = 1024+512 B）
        let f103 = RuntimeBudget::of(20 * 1024, 17, 3);
        assert_eq!(f103.lanes, RuntimeBudget::FULL_LANES);
        assert_eq!(f103.static_bytes(), 32 * 55);
        // ESP32-C3：384 KB / 20+ 脚 —— 更不该缩
        assert_eq!(
            RuntimeBudget::of(384 * 1024, 22, 4).lanes,
            RuntimeBudget::FULL_LANES
        );
        // CH32V003：2 KB / 18 个 [pin.*]、程序 2 个句柄 ⇒ max(18,2)+2 = 20 通道
        let v003 = RuntimeBudget::of(2048, 18, 2);
        assert_eq!(v003.lanes, 20);
        assert!(
            v003.static_bytes() < 1844,
            "2 KB 档必须真的变小：{} B",
            v003.static_bytes()
        );
        // 句柄数超过引脚数（无脚外设）时以句柄数为准，绝不越界
        assert_eq!(RuntimeBudget::of(2048, 4, 30).lanes, 32);
        // 一个句柄都没有的程序也要能编（C 里零长数组非法）
        assert_eq!(RuntimeBudget::of(2048, 0, 0).lanes, 2);
        // 头里必须两个容量都在，且都包在 #ifndef 里（芯片包可覆盖）
        let h = v003.header();
        for want in [
            "#ifndef ZL_GPIO_TRACK_MAX",
            "#define ZL_GPIO_TRACK_MAX 20u",
            "#ifndef ZL_UART_BUF_COUNT",
            "#define ZL_UART_BUF_COUNT 20u",
            "#define ZL_CHIP_RAM_LEN 2048u",
            "#define ZL_CHIP_PIN_COUNT 18u",
        ] {
            assert!(h.contains(want), "预算头里缺少 `{want}`：\n{h}");
        }
    }

    /// 运行时**读**这份预算（不是各写一份默认值）：`zl_rt_bare.c` 里必须有预算段，
    /// 且 UART 行缓冲的通道数不许比 GPIO 记账小（两个数组都按句柄号索引）。
    #[test]
    fn bare_runtime_uses_the_generated_budget() {
        for want in [
            "#if __has_include(\"zl_chip_budget.h\")",
            "#ifndef ZL_GPIO_TRACK_MAX",
            "#define ZL_GPIO_TRACK_MAX 32",
            "#ifndef ZL_UART_BUF_COUNT",
            "#define ZL_UART_BUF_MAX ZL_UART_BUF_COUNT",
            "static u8 uart_buf[ZL_UART_BUF_MAX][ZL_UART_LINE_MAX];",
            "static volatile u32 gpio_last[ZL_MAX_PERIPH_BARE];",
            "#if ZL_UART_BUF_COUNT < ZL_GPIO_TRACK_MAX",
        ] {
            assert!(BARE_SOURCE.contains(want), "裸机运行时缺少：{want}");
        }
        // 写死 32 的那一行已经删掉（否则预算头永远不会生效）
        assert!(
            !BARE_SOURCE.contains("\n#define ZL_MAX_PERIPH_BARE 32\n"),
            "`ZL_MAX_PERIPH_BARE` 不许再写死 32（要能从预算头取值）"
        );
    }

    #[test]
    fn target_parsing() {
        assert_eq!(Target::parse("host"), Some(Target::Host));
        assert_eq!(Target::parse("stm32f103"), Some(Target::ThumbV7m));
        assert_eq!(Target::parse("nope"), None);
    }

    #[test]
    fn bare_runtime_has_systick_and_no_stdio() {
        for want in [
            "void SysTick_Handler(void) { zl_tick_isr(); }",
            "void zl_systick_init(u32 hz)",
            /* 一拍是什么属于运行时：芯片包的 ISR 调它，不自己写 `zl_tick_ms++`
             *（spec/packages.md §4.3 要求挂钩里调用 `zl_tick_isr()`）。 */
            "void zl_tick_isr(void) { zl_tick_ms++; }",
            "cpsid i",
            "cpsie i",
        ] {
            assert!(BARE_SOURCE.contains(want), "裸机运行时缺少：{want}");
        }
        // 节拍推进**只有一处**实现：`zl_tick_ms++` 不能同时出现在 ISR 与别处
        assert_eq!(
            BARE_SOURCE.matches("zl_tick_ms++;").count(),
            1,
            "`zl_tick_ms++` 应只在 zl_tick_isr 里出现一次"
        );
        assert!(!BARE_SOURCE.contains("printf"), "真机档不应依赖 stdio");
        // **Arm 专属的默认实现不许漏给非 Arm**：SysTick 的 `0xE000E010` 在 RISC-V 上
        // 是一片没映射的地址 —— 少了架构门禁就变成"编得过、上板错"（GD32VF103 那一轮的
        // 教训：芯片包忘接管时节拍永远不走，构建却全绿）。非 Arm 缺挂钩必须**构建期点名**。
        // 判法：从 `#ifndef ZL_CHIP_OWNS_*` 到那段默认实现之间必须有 `#if defined(__arm__)`
        //（中间允许有注释 —— 所以不看字面相邻）。
        let guarded = |from: &str, to: &str| -> bool {
            match (BARE_SOURCE.find(from), BARE_SOURCE.find(to)) {
                (Some(a), Some(b)) if a < b => BARE_SOURCE[a..b].contains("#if defined(__arm__)"),
                _ => false,
            }
        };
        for (from, to) in [
            ("#ifndef ZL_CHIP_OWNS_TICK", "void zl_systick_init(u32 hz)"),
            ("#ifndef ZL_CHIP_OWNS_IRQ", "void zl_chip_irq_disable"),
            (
                "#ifndef ZL_CHIP_OWNS_IRQ",
                "void zl_chip_irq_route_enable(int idx)",
            ),
            ("#ifndef ZL_CHIP_OWNS_RESET", "void zl_chip_reset(void)"),
        ] {
            assert!(
                guarded(from, to),
                "Arm 专属的默认实现缺少架构门禁（非 Arm 要点名缺符号）：{from} → {to}"
            );
        }
        // 启动文件：向量表在 FLASH 起始、Reset_Handler 搬运 .data 并清零 .bss
        for want in [
            "\".isr_vector\"",
            "(const void *)&_estack",
            "while (dst < &_edata)",
            "while (dst < &_ebss)",
            "(void)zl_main();",
        ] {
            assert!(STARTUP.contains(want), "启动文件缺少：{want}");
        }
        // 链接脚本**按芯片内存生成**：容量与起始地址都来自 MemoryMap，入口约定不变
        let ld = linker_script(&STM32F103C8T6);
        for want in [
            "ENTRY(Reset_Handler)",
            "ORIGIN = 0x08000000",
            "LENGTH = 64K",
            "ORIGIN = 0x20000000",
            "LENGTH = 20K",
            "_estack = ORIGIN(RAM) + LENGTH(RAM)",
        ] {
            assert!(ld.contains(want), "生成的链接脚本缺少：{want}\n{ld}");
        }
        // 换一颗芯片（不同容量与起始地址）→ 脚本随之改变（这就是"不再写死"的证明）
        let other = linker_script(&MemoryMap {
            flash_origin: 0x0000_0000,
            flash_len: 128 * 1024,
            ram_origin: 0x2000_0000,
            ram_len: 64 * 1024,
        });
        assert!(other.contains("ORIGIN = 0x00000000"));
        assert!(other.contains("LENGTH = 128K"));
        assert!(other.contains("LENGTH = 64K"));
        assert_eq!(Target::ThumbV7m.runtime_files().len(), 4);
        assert_eq!(STM32F103C8T6.flash_len, 64 * 1024);
        assert_eq!(STM32F103C8T6.ram_len, 20 * 1024);
    }

    /// RISC-V 的启动文件与链接脚本**必须与 Arm 的不同**（S18：非 Arm 的真正缺口
    /// 不是编译器，而是启动/trap/链接脚本的移植）。
    ///
    /// 这条是"按架构选"的可执行证据：如果谁把启动文件写回 Arm 那份，
    /// `runtime_files_for(RiscV)` 的断言立刻红。
    #[test]
    fn riscv_startup_and_linker_script_differ_from_arm() {
        // 启动文件按架构选，名字与内容都不同
        let arm = Target::ThumbV7m.runtime_files_for(BareArch::Arm, RuntimeFiles::Base);
        let rv = Target::ThumbV7m.runtime_files_for(BareArch::RiscV, RuntimeFiles::Base);
        let names =
            |v: &[(&'static str, &'static str)]| v.iter().map(|(n, _)| *n).collect::<Vec<_>>();
        assert!(names(&arm).contains(&"startup_stm32f103.c"));
        assert!(names(&rv).contains(&"startup_riscv.c"));
        assert!(!names(&rv).contains(&"startup_stm32f103.c"));
        assert_eq!(
            rv.len(),
            4,
            "真机档是四份：头 + 运行时 + 调试打印实现 + 启动"
        );
        // RISC-V 启动文件：设栈（没有"首字即栈顶"的约定）、装 mtvec、通用 trap 入口、
        // 缺芯片包的分发时**链接期点名**（只声明不定义）
        for want in [
            "la sp, _estack",
            "csrw mtvec",
            ".text.init",
            "void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc);",
            "call zl_chip_trap_handler",
            "mret",
            "dst < &_edata",
        ] {
            assert!(STARTUP_RISCV.contains(want), "RISC-V 启动文件缺少：{want}");
        }
        // Arm 的向量表约定**不许**跑到 RISC-V 启动文件里
        //（注释里提到这个词是允许的，这里钉的是"没有把它当段名用"）
        assert!(
            !STARTUP_RISCV.contains("\".isr_vector\""),
            "RISC-V 没有内存向量表：不该出现 .isr_vector 段"
        );
        // 链接脚本：Arm 保留 .isr_vector，RISC-V 不生成它、改放 .text.init
        let arm_ld = linker_script_for(&STM32F103C8T6, BareArch::Arm);
        let rv_ld = linker_script_for(&STM32F103C8T6, BareArch::RiscV);
        assert!(arm_ld.contains(".isr_vector"));
        assert!(!rv_ld.contains(".isr_vector"));
        assert!(rv_ld.contains(".text.init"));
        // 两者都从芯片内存事实出（换芯片就换地址）
        for ld in [&arm_ld, &rv_ld] {
            for want in [
                "ENTRY(Reset_Handler)",
                "ORIGIN = 0x08000000",
                "LENGTH = 64K",
                "_estack = ORIGIN(RAM) + LENGTH(RAM)",
            ] {
                assert!(ld.contains(want), "链接脚本缺少：{want}\n{ld}");
            }
        }
    }

    /// `page_align` 非 0 时，`.data` 的装载区必须**与 `.text` 不同一页**。
    ///
    /// 这是 ESP 家族镜像格式的前提（esptool 拒绝同页的两个 flash 段）：
    /// 实测过 `.data` 紧跟 `.text` 时两个 PT_LOAD 的 `p_paddr` 是 0x42000000 与 0x42000560
    /// —— 同一个 64 KB 页，镜像打不出来。
    #[test]
    fn page_aligned_linker_script_gives_data_its_own_page() {
        let map = MemoryMap {
            flash_origin: 0x4200_0000,
            flash_len: 8 * 1024 * 1024,
            ram_origin: 0x3FC8_0000,
            ram_len: 384 * 1024,
        };
        let ld = linker_script_page_aligned(&map, BareArch::RiscV, 65536);
        assert!(
            ld.contains("FLASH_DATA (rx) : ORIGIN = 0x42010000"),
            "`.data` 的装载区应比 Flash 起始高整整一页：\n{ld}"
        );
        assert!(ld.contains("> RAM AT > FLASH_DATA"), "{ld}");
        assert!(
            ld.contains("LENGTH = 8128K"),
            "第二区长度应扣掉那一页：\n{ld}"
        );
        // 默认（page_align = 0）一个字节都不变 —— 别的芯片不该被这条改动影响
        let plain = linker_script_for(&map, BareArch::RiscV);
        assert!(!plain.contains("FLASH_DATA"), "{plain}");
        assert!(plain.contains("> RAM AT > FLASH"), "{plain}");
    }

    /// 两个运行时必须提供同一套 `zl_*` 接口（宿主有而裸机没有会导致真机档链接失败）
    #[test]
    fn bare_runtime_covers_host_interface() {
        fn fns(src: &str) -> Vec<String> {
            // 定义行 = `<返回类型> zl_name(` 开头（调用行没有返回类型）。
            // `zl_rt_softdiv.c` 里还多一个前缀 `ZL_SD_USED`（`__attribute__((used))`），
            // 所以先把它剥掉 —— 否则软除法那份文件里的定义会被**静默漏掉**，
            // 而"漏掉"在这里正是最危险的方向（会放过"宿主有、真机没有"）。
            const RET: [&str; 11] = [
                "void", "bool", "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64", "zl_any",
            ];
            let mut out: Vec<String> = Vec::new();
            for line in src.lines() {
                let line = line.trim_start();
                let line = line.strip_prefix("ZL_SD_USED ").unwrap_or(line);
                let mut it = line.split_whitespace();
                let Some(ret) = it.next() else { continue };
                if !RET.contains(&ret) {
                    continue;
                }
                let Some(name) = it.next() else { continue };
                let name = name.split('(').next().unwrap_or(name);
                if name.starts_with("zl_") && name.len() > 3 {
                    out.push(name.to_string());
                }
            }
            out.sort();
            out.dedup();
            out
        }

        let host = fns(HOST_SOURCE);
        let bare = fns(BARE_SOURCE);
        let softdiv = fns(SOFTDIV_SOURCE);
        // **宿主专有**接口：只可能在宿主档出现，不会出现在真机档的产物里。
        // 列在这里的目的不是"放过它们"，而是把这件事写成**显式清单**：
        // 测试替身（`bind`）是语言级测试设施，降级阶段对真机档直接报 E8002，
        // 所以裸机运行时不需要（也不应该）有它们。
        //
        // **64 位除法辅助**也在这张清单里，但理由不同：真机档的实现在
        // `zl_rt_softdiv.c`（软除法那份文件）里，所以它们**要有**——只是不在
        // `zl_rt_bare.c` 里。下面另外断言"必须能在两份里任一份找到"，不能只列进清单
        // 就放过（那样"宿主有、真机没有"就没人管了 —— 那正是链接期
        // `undefined symbol: zl_udiv64_chk` 的形状）。
        const ELSEWHERE_IS_FINE: &[&str] = &[
            "zl_fake_gpio",
            "zl_fake_gpio_writes",
            "zl_fake_gpio_transitions",
            "zl_fake_gpio_last",
            // 假 1-Wire 从机模型（`bind line = FakeGpio()` + `line.onewire(…)`）：
            // 与其余替身同一条边界 —— 替身只在宿主档的 test 块里成立。
            "zl_fake_onewire",
            "zl_fake_onewire_presence",
            // 完整电平波形回放（DHT11/22 的脉宽）：同样是**宿主档测试专用**，
            // 真机档的 `zl_rt_bare.c` 没有它、也不该有（`bind` 只在宿主 test 块成立）。
            "zl_fake_onewire_wave",
            // 假微秒时钟（`busy_wait_us` 的宿主档 + `fake_*` 查询/推进）：
            // 真机档没有"假时钟"，等待由芯片包的 `zl_delay_us` 真的做；
            // 这五个查询/推进只出现在 test 块里（HIR 用 E2005 把非 test 用法挡住）。
            "zl_fake_clock_us",
            "zl_fake_waited_us",
            "zl_fake_wait_us",
            "zl_fake_clock_advance_us",
            "zl_fake_clock_reset",
            // **Pwm 的 set_raw/enable/disable**（task-103）：只有 **C 宿主档**有实现
            // （`zl_rt_host.c` 的假模型 + trace）；**真机档 cgen 已按 `E8002` 点名**
            // （芯片 `zl_pwm_hook` 只有 percent 入口）⇒ 真机档根本不会生成这几个调用，
            // 裸机运行时也不需要它们（将来做真机 hook 时再一起加）。
            "zl_pwm_set_raw",
            "zl_pwm_enable",
            "zl_pwm_disable",
            // **`PwmPair` 互补对（task-164）**：9 个 `zl_pwm_pair_*` 只在 **C 宿主档**有实现
            // （`zl_rt_host.c` 假模型 + trace）；**真机档 cgen 仍是声明级 E8002**
            // （互补/死区需要高级定时器驱动接口与芯片事实，未取证）⇒ 真机产物不引用，
            // 裸机运行时不需要。
            "zl_pwm_pair_set",
            "zl_pwm_pair_trip",
            "zl_pwm_pair_release",
            "zl_pwm_pair_is_tripped",
            "zl_pwm_pair_cbc_active",
            "zl_pwm_pair_fault_event",
            "zl_pwm_pair_set_raw",
            "zl_pwm_pair_enable",
            "zl_pwm_pair_disable",
            // **`Adc.read_mv()`（task-144）**：只有 C 宿主档有实现（假值，注释写清不是
            // 真实 VCC）；**真机档 cgen 按 `E8002` 点名**（芯片包没有 `zl_analog_read_mv`
            // 实现、也没有 VCC/BGV 校准事实）⇒ 真机产物不会引用它，裸机运行时不需要。
            "zl_analog_read_mv",
            // **`Gpio.Exti(edge=1|2)` 的宿主边沿极性**（task-156）：只有宿主档实现（假 GPIO
            // 的"上一拍电平"模型）；真机档 cgen 对 edge=1/2 声明级 `E8002`（无极性事实）
            // ⇒ 真机产物不引用，裸机不需要。
            "zl_gpio_poll_edge_polarity",
            "zl_fake_analog",
            "zl_fake_analog_reads",
            "zl_fake_uart",
            "zl_fake_uart_bytes",
            "zl_fake_uart_frames",
            "zl_fake_uart_lines",
            "zl_fake_uart_flushes",
            "zl_fake_uart_feed",
            "zl_fake_uart_served",
            // `FakeUart(stall_tx = true)`：替身是**宿主档**的东西（`bind` 只在宿主档的
            // test 块里成立），真机档没有"模拟没有接收方"这回事 —— 真机档的形态就是
            // "串口驱动没装"，由 `zl_dbg_sink_ready`（真机档有实现）自然照顾到。
            "zl_fake_uart_stall_tx",
            // 宿主档专用的**测试钩子**（C 侧置"没有接收方"）：真机档不定义也不该被调用。
            "zl_dbg_set_stalled",
            // 假 I²C 总线 / 假 SPI 的注入与查询：与 FakeUart 同理 —— `bind` 只在宿主档
            // 的 test 块里成立，真机档没有"观察总线"这回事（降级阶段对真机档报 E8002）。
            "zl_fake_i2c",
            "zl_fake_i2c_feed",
            "zl_fake_i2c_nak",
            "zl_fake_i2c_transactions",
            "zl_fake_i2c_bytes",
            "zl_fake_i2c_served",
            "zl_fake_spi",
            "zl_fake_spi_feed",
            "zl_fake_spi_transactions",
            "zl_fake_spi_mosi_bytes",
            "zl_fake_spi_miso_bytes",
            "zl_fake_spi_short",
            // 假 CAN 总线（task-78，`bind bus = FakeCan()` + 查询/注入）：替身只在宿主档
            // test 块里成立；真机档没有"观察总线"这回事（真机档的 `Can` 声明在 cgen 被
            // 声明级 `E8002` 拦住 —— 芯片包今天没有 CAN 驱动）。
            "zl_fake_can",
            "zl_fake_can_feed",
            "zl_fake_can_error_after",
            "zl_fake_can_sent",
            "zl_fake_can_sent_id",
            "zl_fake_can_sent_dlc",
            "zl_fake_can_sent_byte",
            "zl_fake_can_bus_errors",
            // `Can.last_error()` 的注入入口（task-176，仅宿主假模型）
            "zl_fake_can_set_error_bits",
            "zl_fake_can_inject_busoff",
            "zl_udiv64_chk",
            "zl_urem64_chk",
            "zl_sdiv64_chk",
            "zl_srem64_chk",
        ];
        // **芯片包提供**的接口：宿主档没有寄存器这回事，所以给一个空实现（
        // 让 `--emit-c` 的产物在宿主档也能编过）；真机档由芯片包实现 ——
        // 缺了就是链接期点名缺符号（`zl_gpio_init_input_pin`、`zl_gpio_read_pin`…）。
        // 它们不该出现在 `zl_rt_bare.c` 里，也不该被这条"接口对齐"检查误报。
        const CHIP_PROVIDED: &[&str] = &[
            "zl_gpio_init_input_pin",
            // **CAN 驱动入口归芯片包**（`drivers.h` 契约，与 GPIO 输入脚同一类：
            // 宿主档 `zl_rt_host.c` 只有服务 `FakeCan` 的实现；真机档要有这些符号就得
            // 由芯片包提供）。今天**没有任何芯片包实现 CAN** ⇒ `Can` 声明在 cgen 的
            // `check_periph_config` 里被**声明级 `E8002`** 点名，根本不产生产物，
            // 所以真机档既不会链接也不需要这些符号；将来某颗芯片做 CAN 驱动时，
            // 从这张表移除并让芯片包 `drivers.h` 提供同名入口（接口对齐测试会重新盯住）。
            "zl_can_send",
            "zl_can_recv_ready",
            "zl_can_recv_into",
            "zl_can_rx_id",
            "zl_can_rx_dlc",
            "zl_can_rx_flags",
            // `Can.recv() -> CanFrame | Empty`（task-111）：与上面同一分类（芯片包契约 /
            // 宿主档服务 FakeCan）。真机档 `Can` 仍是声明级 E8002 ⇒ 不会链接它。
            "zl_can_recv",
            // `Can.frame` / `Can.error` 事件轮询入口（task-133）：同一分类（芯片包契约 /
            // 宿主档服务 FakeCan）。真机档 `Can` 声明级 E8002 ⇒ 不会链接。
            "zl_can_poll_frame",
            "zl_can_poll_error",
            // `Can.last_error()`（task-176）：芯片包契约（宿主档服务 FakeCan；
            // 真机档 `Can` 声明级 E8002 ⇒ 不会链接）。
            "zl_can_last_error",
        ];
        // **cgen glue 提供**的接口：`I2c.Master` / `Spi.Master` 的四个/两个入口在宿主档是
        // **可观测的假总线**（`zl_rt_host.c`），真机档则由 **cgen 生成的总线 glue** 提供 ——
        // glue 把"句柄"翻成芯片侧的**引脚函数**（`zl_i2c_write_pin(scl_port, scl_bit, …)`、
        // `zl_spi_transfer_pin(sck_port, sck_bit, …)`，签名是契约，见芯片包 `drivers.h`）。
        // 所以这一组既不在 `zl_rt_bare.c` 里，也**不该**由芯片包直接实现（芯片包只提供带
        // 引脚参数的函数）。断言见 `crates/zl/tests/periph_glue.rs`（真机档产物未定义符号 0）。
        const CGEN_GLUE: &[&str] = &[
            "zl_i2c_write",
            "zl_i2c_write_read",
            "zl_i2c_read",
            "zl_i2c_probe",
            "zl_spi_transfer",
            "zl_spi_write",
            // `busy_wait_us` 的真机实现：宿主档 = 记录型假微秒时钟（`zl_rt_host.c`），
            // 真机档 = **cgen 生成的转发 glue**（`zl_busy_wait_us(us) { zl_delay_us(us); }`），
            // 落地实现归芯片包（STM32F1 = DWT 周期计数器）。芯片包没实现时 cgen 在生成的 C 里
            // `#error` 点名 —— 所以 BOTH 两档都不该在 `zl_rt_bare.c` 里找它。
            "zl_busy_wait_us",
            // `us_now()` 的 µs 时基同理：宿主档读假微秒时钟（`zl_rt_host.c`），真机档是
            // cgen 的转发 glue（`u32 zl_us_now(void) { return zl_chip_us_now(); }`），
            // 落地实现归芯片包（STM32F1 = DWT CYCCNT 换算）。芯片包没实现时同样是
            // **C 编译期 `#error` 点名**。
            // `us_since` 不在这张表里：它是 `zl_rt.h` 的 `static inline`（两档同一份），
            // 这条断言扫的是两份 `.c` 里的**定义**，所以它本来就不该出现。
            "zl_us_now",
        ];
        let missing: Vec<&String> = host
            .iter()
            .filter(|f| {
                !bare.contains(f)
                    && !ELSEWHERE_IS_FINE.contains(&f.as_str())
                    && !CHIP_PROVIDED.contains(&f.as_str())
                    && !CGEN_GLUE.contains(&f.as_str())
            })
            .collect();
        assert!(
            missing.is_empty(),
            "裸机运行时缺少这些接口（真机档会链接失败）：{missing:?}"
        );
        // 64 位除法辅助必须**真的**在真机档的某一份运行时里（软除法那份），
        // 且两边的名字完全一致（cgen 只发这四个名字）
        for want in [
            "zl_udiv64_chk",
            "zl_urem64_chk",
            "zl_sdiv64_chk",
            "zl_srem64_chk",
        ] {
            assert!(
                host.contains(&want.to_string()),
                "宿主运行时缺少 64 位除法辅助 `{want}`（宿主档会链接失败）"
            );
            assert!(
                softdiv.contains(&want.to_string()),
                "真机档的 64 位除法辅助 `{want}` 应在 `zl_rt_softdiv.c` 里 —— \
                 它不在，真机档就会出现 `undefined symbol: {want}`"
            );
        }
        // 真机档的四个入口就是两个可移植核心的除零包装，核心也必须在那份文件里
        for want in ["zl_sd_uldivmod", "zl_sd_ldivmod"] {
            assert!(
                softdiv.contains(&want.to_string()),
                "软除法文件里缺少 64 位核心 `{want}`"
            );
        }
        // 裸机档额外提供 SysTick 与分发
        for extra in ["zl_systick_init", "zl_irq_dispatch"] {
            assert!(bare.iter().any(|f| f == extra), "裸机运行时缺少 {extra}");
        }
    }

    #[test]
    fn host_runtime_is_self_contained() {
        // 头文件必须自带 typedef 与全部桩声明
        for want in [
            "typedef uint8_t u8;",
            "void zl_gpio_set(int h, bool v);",
            "u32 zl_add_sat(u32 a, u32 b, u32 max);",
            "} zl_any;",
            "void zl_rt_finish(void);",
        ] {
            assert!(HEADER.contains(want), "头文件缺少：{want}");
        }
        for want in [
            "void zl_gpio_set(int h, bool v)",
            "zl_any zl_analog_read(int h)",
            "void zl_panic(const char *msg)",
            "void zl_rt_finish(void)",
        ] {
            assert!(HOST_SOURCE.contains(want), "宿主实现缺少：{want}");
        }
        assert_eq!(Target::Host.runtime_files().len(), 3);
    }

    /// **S19 ③ / S19b / 64 位那条的策略函数**（`SoftDivPlan::of`）：四档都要钉住 ——
    /// 有硬件除法 ⇒ 32 位走指令，但**仍然要带**软除法文件（64 位只有它提供）；
    /// 没有硬件除法 + 架构有软除法运行时 ⇒ 带；
    /// 架构没有软除法 ⇒ 按**程序用了哪种宽度**分成"报错"与"照常编译"两支。
    ///
    /// 每一档今天都有真目标命中：M3/M4（有硬件除法）、RV32EC 与 M0/M0+（无硬件除法）、
    /// 不用除法的程序（`NotNeeded` 那支的兄弟）、`zhul/rv32i`（`soft_div = false`
    /// ⇒ `Unavailable`，端到端断言在 `crates/zl/tests/softdiv_runtime.rs`）。
    ///
    /// 断言的是**真正决定行为的那几个函数**，不是它们的复制品。
    #[test]
    fn soft_div_policy_covers_both_available_and_unavailable() {
        use UsesDiv::*;
        // ① 两种架构的运行时里都带软除法实现（S19b 之后 Arm 也接上了）
        assert!(RuntimeFiles::soft_div_available(BareArch::RiscV));
        assert!(RuntimeFiles::soft_div_available(BareArch::Arm));

        // ② 有硬件除法（M3/M4/RV32IMC）：32 位走指令，但**软除法文件照样要带**
        //    —— 64 位 `/`、`%` 在 Arm/RISC-V 上没有硬件指令，只有这份文件提供
        //    `__aeabi_uldivmod`/`__aeabi_ldivmod`（Arm）与 `__udivdi3` 族（RISC-V）。
        //    不带就是链接期 `undefined symbol: __aeabi_uldivmod`（M3 上实测过）。
        for uses in [None, Only32, Only64, Both] {
            assert_eq!(
                SoftDivPlan::of(true, uses, true),
                SoftDivPlan::HwDivide,
                "有硬件除法时 32 位走指令；64 位由软除法文件兜（{uses:?}）"
            );
            assert_eq!(
                SoftDivPlan::of(true, uses, true).runtime_files(),
                RuntimeFiles::WithSoftDiv,
                "HwDivide **也要带**软除法文件（64 位只有它有）：{uses:?}"
            );
            assert!(
                !SoftDivPlan::of(true, uses, true).is_unavailable(),
                "有软除法就不该报 E9313：{uses:?}"
            );
        }
        assert_eq!(
            RuntimeFiles::of(true, Only32, true),
            RuntimeFiles::WithSoftDiv,
            "`RuntimeFiles::of` 是上面那条判定的薄包装"
        );

        // ③ 没有硬件除法 + 有软除法运行时（RV32EC 与 Arm M0/M0+）：带 `zl_rt_softdiv.c`
        for arch in [BareArch::RiscV, BareArch::Arm] {
            let soft = RuntimeFiles::soft_div_available(arch);
            assert!(soft, "{arch:?} 的运行时自带软除法");
            for uses in [None, Only32, Only64, Both] {
                assert_eq!(
                    SoftDivPlan::of(false, uses, soft),
                    SoftDivPlan::Bundle,
                    "{arch:?} 这类目标要靠运行时自带软除法（{uses:?}）"
                );
                assert_eq!(
                    RuntimeFiles::of(false, uses, soft),
                    RuntimeFiles::WithSoftDiv,
                    "{arch:?}：策略说要带，文件表就得真带（{uses:?}）"
                );
            }
            // **S19b 的关键取值**：程序里没有 `/`、`%` 也照样带 —— 因为除法还会藏在
            // 运行时/芯片包的 C 里（MIR 看不见），漏了它就退回链接期
            // `undefined symbol: __aeabi_uidiv`。多带的由 `--gc-sections` 丢掉。
            assert_eq!(
                SoftDivPlan::of(false, None, soft),
                SoftDivPlan::Bundle,
                "{arch:?}：程序没用除法也要带（运行时的 C 自己可能用）"
            );
        }

        // ④ **没有软除法运行时**（指令集包 `soft_div = false`，如 `zhul/rv32i`）
        //    ⇒ 按程序用了什么宽度分两支：
        //    · 用了 64 位 ⇒ 一定报（64 位没有硬件指令可言，只有库调用）；
        //    · 只用了 32 位 + 目标没有硬件除法 ⇒ 报；
        //    · 只用了 32 位 + 目标**有**硬件除法 ⇒ 32 位那条照常编（产物里不该有除法库调用）。
        let plan = SoftDivPlan::of(false, Only32, false);
        assert_eq!(plan, SoftDivPlan::Unavailable);
        assert!(plan.is_unavailable(), "这一档才是编译期点名 E9313 的那一条");
        assert_eq!(
            plan.runtime_files(),
            RuntimeFiles::Base,
            "缺软除法时不该悄悄塞一个空实现进去"
        );
        assert_eq!(
            SoftDivPlan::of(false, Only64, false),
            SoftDivPlan::Unavailable,
            "64 位除法在任何 Cortex-M / RV32 上都只能靠库调用 ⇒ 没有软除法就必报"
        );
        assert_eq!(
            SoftDivPlan::of(false, Both, false),
            SoftDivPlan::Unavailable
        );
        assert_eq!(
            SoftDivPlan::of(false, None, false),
            SoftDivPlan::NotNeeded,
            "程序没用除法就不该报错（这一档没有软除法可给，有除法也只会在链接期炸）"
        );
        assert!(!SoftDivPlan::of(false, None, false).is_unavailable());
        assert_eq!(
            SoftDivPlan::of(true, Only32, false),
            SoftDivPlan::HwDivide,
            "有硬件除法 + 只用了 32 位除法 + 没有软除法：32 位那条是能算对的，不该拦"
        );
        assert_eq!(
            SoftDivPlan::of(true, Only64, false),
            SoftDivPlan::Unavailable,
            "有硬件除法也救不了 64 位：`UDIV`/`SDIV` 只做 32 位"
        );
        // 而"有软除法运行时"的那一支**不是** E9313（否则 M0/M0+ 又坏了）
        assert!(!SoftDivPlan::of(false, Only32, true).is_unavailable());
        assert!(!SoftDivPlan::of(false, None, true).is_unavailable());

        // ⑤ `UsesDiv` 自身的三个判据（判定靠它们分宽度，不能反）
        assert_eq!(UsesDiv::of(false, false), None);
        assert_eq!(UsesDiv::of(true, false), Only32);
        assert_eq!(UsesDiv::of(false, true), Only64);
        assert_eq!(UsesDiv::of(true, true), Both);
        assert!(!None.any() && !None.wide() && !None.narrow());
        assert!(Only32.any() && !Only32.wide() && Only32.narrow());
        assert!(Only64.any() && Only64.wide() && !Only64.narrow());
        assert!(Both.any() && Both.wide() && Both.narrow());
    }

    /// 剥掉 C 源码里的 `/* … */`（可跨行）与 `//` 注释、以及字符串/字符字面量，只留代码。
    ///
    /// 为什么要这个：`-nostdlib` 下软除法**不能**出现 `/`、`%` 运算符（会递归调用自己），
    /// 而注释里会**说明**这件事（写着 `` `/` ``、`%` 这些字）、汇编模板里还有
    /// `.type …, %function` 这种**指令里的 `%`**。按行切注释不够用 ——
    /// 跨行块注释中间那些行会被当成代码（第一版就是那么写的，于是被自己的断言抓住）。
    fn strip_c_comments(src: &str) -> String {
        let mut out = String::with_capacity(src.len());
        let mut chars = src.chars().peekable();
        loop {
            match chars.next() {
                None => break,
                Some('/') if chars.peek() == Some(&'*') => {
                    chars.next();
                    while let Some(c) = chars.next() {
                        if c == '*' && chars.peek() == Some(&'/') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some('/') if chars.peek() == Some(&'/') => {
                    chars.next();
                    for c in chars.by_ref() {
                        if c == '\n' {
                            out.push('\n');
                            break;
                        }
                    }
                }
                // 字符串字面量（含内联汇编模板）：里面的 `%function` 是指令的一部分，
                // 不是 C 的取余运算符。
                Some('"') => {
                    while let Some(c) = chars.next() {
                        if c == '\\' {
                            chars.next();
                        } else if c == '"' {
                            break;
                        }
                    }
                }
                // 字符字面量（`'/'`、`'%'` 这类，多字符常量不支持，够用）
                Some('\'') => {
                    while let Some(c) = chars.next() {
                        if c == '\\' {
                            chars.next();
                        } else if c == '\'' {
                            break;
                        }
                    }
                }
                Some(c) => out.push(c),
            }
        }
        out
    }

    /// 运行时文件表的**两条分支**都要能真的把文件交出去：
    /// 选了 `WithSoftDiv` 就必须有 `zl_rt_softdiv.c`，否则"策略说要带"只是空话。
    #[test]
    fn with_soft_div_actually_ships_the_softdiv_source() {
        let names = |v: &[(&'static str, &'static str)]| {
            v.iter().map(|(n, _)| *n).collect::<Vec<&'static str>>()
        };
        let base = names(&Target::ThumbV7m.runtime_files_for(BareArch::RiscV, RuntimeFiles::Base));
        let soft =
            names(&Target::ThumbV7m.runtime_files_for(BareArch::RiscV, RuntimeFiles::WithSoftDiv));
        assert!(!base.contains(&"zl_rt_softdiv.c"));
        assert!(soft.contains(&"zl_rt_softdiv.c"));
        assert_eq!(soft.len(), base.len() + 1);
        // 软除法实现里**不许**出现 `/`、`%` 运算符（那会递归拉自己），
        // 也不许依赖 libgcc/compiler-rt 的任何东西。先把注释与字符串字面量剥掉：
        // 文件头里有 `` `/` `` 这类**说明文字**，汇编模板里有 `%function`，都允许。
        let code = strip_c_comments(SOFTDIV_SOURCE);
        assert!(
            !code.contains('/') && !code.contains('%'),
            "软除法实现里出现了除法运算符（会递归调用自己）：\n{code}"
        );
        // 两套符号名都要在：RISC-V 的通用名 + Arm 的 AEABI 名（S19b）
        for want in [
            "__udivsi3",
            "__umodsi3",
            "__divsi3",
            "__modsi3",
            "__aeabi_uidiv",
            "__aeabi_uidivmod",
            "__aeabi_idiv",
            "__aeabi_idivmod",
            "__aeabi_uldivmod",
            "__aeabi_ldivmod",
            "zl_sd_udivmod",
            "zl_sd_idivmod",
            "zl_sd_uldivmod",
            "zl_sd_ldivmod",
        ] {
            assert!(SOFTDIV_SOURCE.contains(want), "软除法缺少 {want}");
        }
        // 只查**代码**里的东西：注释里写"不依赖 libgcc"是允许的，`#include` 不许有
        for banned in ["libgcc", "compiler-rt", "#include", "ubsan"] {
            assert!(
                !code.contains(banned),
                "软除法不该依赖 `{banned}`（`-nostdlib` 且不能拉别的运行时）"
            );
        }
    }
}
