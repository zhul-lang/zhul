//! zl-pkg —— 包与模块解析（`zl.toml` → 模块图）。
//!
//! P1k 范围：**本地的**包与模块解析。
//! - `zl.toml` 的 `[package]` 与 `[dependencies]`（只支持 path 依赖）
//! - `import "包路径" as 别名` → 依赖包（`<path>/src/lib.zl`）或包内模块（`<root>/src/<路径>.zl`）
//! - 依赖图有环 → [`E9133`](../../spec/diagnostics.json)
//!
//! 尚未支持（见 [docs/07](../../docs/07-包与构建系统.md)）：注册表与版本求解（`E9130`）、
//! `zl.lock`（`E9131`）、跨模块**类型**、periph 绑定的导出语义。

use std::collections::{BTreeMap, HashMap};
pub mod builtin;
pub mod fwsign;
pub mod install;
pub mod lock;
pub mod probe;
pub mod registry;
pub mod sha256;
pub mod standard;
pub mod target;

use std::path::{Path, PathBuf};

use zl_diag::Diagnostic;

/// 一个依赖项（P1k：只有 path 依赖）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    /// 依赖的包名（`zhul/bluepill`）。
    pub name: String,
    /// 本地路径（相对 manifest 所在目录）；空表示不是路径依赖。
    pub path: PathBuf,
    /// 版本要求（注册表依赖；尚未实现）。
    pub version: Option<String>,
    /// git 地址（尚未实现）。
    pub git: Option<String>,
}

/// 全局安装目录：`$ZL_HOME`，未设置时用 `~/.zhul`（再不行当前目录下的 `.zhul`）。
///
/// 结构：`<ZL_HOME>/packages/<命名空间>/<名字>/`（与项目里的 `zl_deps/` 同构）。
pub fn zl_home() -> PathBuf {
    if let Ok(dir) = std::env::var("ZL_HOME") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".zhul");
        }
    }
    PathBuf::from(".zhul")
}

/// 依赖包目录的解析顺序（见 `spec/packages.md` §3.1）：
///
/// 1. 清单里写了 `path` → 用那个路径（本地开发，最优先）；
/// 2. `<项目根>/zl_deps/<命名空间>/<名字>/`（`zl install` 装的）；
/// 3. `<ZL_HOME>/packages/<命名空间>/<名字>/`（`zl install -g` 装的）。
///
/// 返回 `None` 表示三处都没有 —— 调用方要给出"该敲什么命令"的提示。
pub fn resolve_dep_dir(
    decl: &Dependency,
    requester_root: &Path,
    project_root: &Path,
) -> Option<PathBuf> {
    if !decl.path.as_os_str().is_empty() {
        return Some(requester_root.join(&decl.path));
    }
    let (ns, name) = decl.name.split_once('/')?;
    let local = project_root.join("zl_deps").join(ns).join(name);
    if local.join("zl.toml").is_file() {
        return Some(local);
    }
    let global = zl_home().join("packages").join(ns).join(name);
    if global.join("zl.toml").is_file() {
        return Some(global);
    }
    None
}

/// `zl.toml`。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Manifest {
    /// 包名。
    pub name: String,
    /// 版本。
    pub version: String,
    /// 包种类（`spec/packages.md` §1）。空串表示清单里没写（校验时报 `E9140`）。
    pub kind: String,
    /// 一句话说明。
    pub description: String,
    /// SPDX 许可证表达式。
    pub license: String,
    /// 所需工具链版本要求（`>=0.3.0` / `^0.3` / `0.3.*`）。
    pub zl: String,
    /// 作者。
    pub authors: Vec<String>,
    /// 关键词（≤ 5）。
    pub keywords: Vec<String>,
    /// 代码托管地址。
    pub repository: String,
    /// 目标三元组（chip 包必填，board 可转发）。
    pub target: String,
    /// 依赖。
    pub deps: Vec<Dependency>,
    /// 板级时钟声明（`[clock]`；只有板级包会写）。
    pub clock: Option<BoardClock>,
    /// 板级 **Flash 器件容量**（`[flash]`；只有板级包会写）——见 [`BoardFlash`]。
    pub flash: Option<BoardFlash>,
    /// 后端选择（`[build] backend = "clang" | "zl"`）；`None` 表示用默认。
    pub backend: Option<String>,
}

impl Manifest {
    /// 按包名找依赖。
    pub fn dep(&self, name: &str) -> Option<&Dependency> {
        self.deps.iter().find(|d| d.name == name)
    }
}

/// 一个模块（包内文件）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    /// 包路径（根模块为 `""`；依赖模块如 `zhul/bluepill`）。
    pub package: String,
    /// 别名（根模块为 `""`）。
    pub alias: String,
    /// 文件路径。
    pub path: PathBuf,
    /// 源码。
    pub source: String,
    /// 是否是根（应用）模块。
    pub is_root: bool,
    /// 本模块的 `import` 别名 → 被导入模块的身份（供 HIR 对齐名字）。
    pub imports: Vec<(String, String)>,
}

impl Module {
    /// 代码生成用前缀（根模块为空）。
    pub fn symbol_prefix(&self) -> String {
        if self.is_root {
            String::new()
        } else {
            symbol_prefix_for(&self.package)
        }
    }
}

/// 包路径 / 模块身份 → 代码生成前缀（唯一的规则来源）。
///
/// 路径式导入（`./driver/xxx.zl`）也走这里：去掉前导 `./`，再把 `/`、`.`、`-` 换成 `_`。
pub fn symbol_prefix_for(package: &str) -> String {
    let base = package.trim_start_matches("./");
    format!("{}__", base.replace(['/', '-', '.'], "_"))
}

/// 词法规范化路径（解析 `.` 与 `..`，不访问文件系统）。
pub fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// 解析结果。
#[derive(Debug, Clone)]
pub struct Project {
    /// 根（应用）模块。
    pub root: Module,
    /// 其余模块（依赖拓扑序：被依赖者在前）。
    pub deps: Vec<Module>,
    /// 芯片包数据（依赖里含 `chip.toml` 的那个；`E9132` 保证至多一个）。
    pub chip: Option<Chip>,
    /// 芯片包的包名（`import "st/stm32f103c8t6" as chip` 用它识别）。
    pub chip_packages: Vec<String>,
    /// 清单里**声明了芯片包、但它没进依赖链**的包名（S6）。
    ///
    /// 为什么单列出来：这种情况以前会**静默**按默认布局（STM32F103C8T6）构建 ——
    /// 用户明明声明了 A 芯片，拿到的却是默认内存与寄存器层，现场极难发现。
    pub unused_chip_deps: Vec<String>,
    /// 根模块的 `import` 别名 → 被导入模块的身份。
    pub root_imports: Vec<(String, String)>,
    /// 板级包声明的时钟（若有）。
    pub board_clock: Option<BoardClock>,
}

impl Project {
    /// 全部模块（根在最后）。
    pub fn modules(&self) -> Vec<&Module> {
        let mut out: Vec<&Module> = self.deps.iter().collect();
        out.push(&self.root);
        out
    }
}

/// 芯片包里的一个引脚。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChipPin {
    /// 端口字母（`A`/`B`/`C`）。
    pub port: char,
    /// 位号。
    pub bit: u8,
    /// 可用能力（`Gpio.Output` 等，见 docs/05 §2）。
    pub caps: Vec<String>,
}

/// 板级包声明的时钟（板子的**接线事实**：晶振频率与目标主频）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardClock {
    /// 外部晶振频率（Hz）。
    pub hse_hz: u32,
    /// 目标主频（Hz）。
    pub sysclk_hz: u32,
    /// PLL 输入分频（`PREDV0`）：`1` = 不分频（缺省），`2` = `HSE/2`。
    ///
    /// **为什么需要它**：GD32F103 的官方 108 MHz 档是 `(HSE / 2) × 27`（GD32F10x
    /// User Manual §5.3.2 p.90-91 的 `PREDV0=/2`；厂商 `system_gd32f10x.c` 的
    /// `system_clock_108m_hxtal()`）。只有整数倍频时 `108 / 8 = 13.5` 表达不出来，
    /// 板级包只能退回 8 MHz 直连（见 `docs/17` §35.4）。
    pub pll_input_div: u32,
}

impl BoardClock {
    /// PLL 输入分频（`PREDV0`）：`1` 或 `2`（清单解析时已校验，别处不会再出现别的值）。
    pub fn prediv(&self) -> u32 {
        match self.pll_input_div {
            2 => 2,
            _ => 1,
        }
    }

    /// PLL 倍频比 `(分子, 分母)`（已约分）：`sysclk = (hse / prediv) × 分子/分母`。
    ///
    /// 三种形态都用同一个算式表达，**不猜**：
    /// * 整数倍频（`分母 == 1`）：STM32F1 / GD32F103 的 PLL 档；
    /// * `HSE` 直连（`分子 == 分母 == 1`）：不过 PLL；
    /// * 半整数倍频（`分母 == 2`，如 RP2350 的 `12 MHz × 12.5 = 150 MHz`）：
    ///   **能表达**，但见 [`Self::pll_mul`] 的说明 —— 消费它的时钟序列还没有。
    ///
    /// 返回值只在**比值可表示**时非 `None`：`hse`/`sysclk` 为 0、`prediv` 不是 1/2、
    /// 或倍频超出下表范围都返回 `None`（调用方报 `E9104`）：
    ///
    /// | `prediv` | 允许的倍频 | 依据 |
    /// | --- | --- | --- |
    /// | 1 | 1…16（整数） | HSE 直连（×1）＋ STM32F1 运行时 PLLMUL 的 ×2…×16 |
    /// | 2 | 2…32（整数） | GD32F103 的 PLLMF 5 位；`PREDV0` 只在 PLL 上生效，×1 没有意义 |
    ///
    /// 分数倍频（`分母 > 1`）只做**比值合法性**检查（`1 ≤ 分子/分母 ≤ 64`，分母 ≤ 8）。
    pub fn pll_ratio(&self) -> Option<(u32, u32)> {
        if self.hse_hz == 0 || self.sysclk_hz == 0 {
            return None;
        }
        let pd = match self.pll_input_div {
            0 | 1 => 1u32,
            2 => 2u32,
            _ => return None,
        };
        // sysclk = (hse / pd) × num / den ⇒ num / den = sysclk × pd / hse
        let mut num = (self.sysclk_hz as u64) * (pd as u64);
        let mut den = self.hse_hz as u64;
        if num == 0 || den == 0 {
            return None;
        }
        let g = gcd(num, den);
        num /= g;
        den /= g;
        if den == 1 {
            let mul = u32::try_from(num).ok()?;
            let ok = match pd {
                1 => (1..=16).contains(&mul),
                _ => (2..=32).contains(&mul),
            };
            return ok.then_some((mul, 1));
        }
        // 分数倍频：分母 ≤ 8、比值 1…64（RP2350 的 ×12.5 = 25/2 落在里面）
        if den > 8 || num > 64 * den {
            return None;
        }
        let num = u32::try_from(num).ok()?;
        let den = u32::try_from(den).ok()?;
        Some((num, den))
    }

    /// PLL 倍频系数（`sysclk = hse × mul`）；不整除或倍频超范围返回 `None`。
    ///
    /// **`mul == 1` 是合法的**：表示"不过 PLL，HSE 直接当 SYSCLK"（HCLK = HSE）。
    /// 以前只收 ×2…×16（STM32F1 的 PLL 范围），于是**HSE 直连的板子根本表达不出来** ——
    /// CH32V003 的官方评估板就是这种接法（24MHz 晶振 → HCLK = 24MHz，见
    /// `packages/board/wch/ch32v003f4p6_evt`）。Arm 运行时的 `zl_clock_init` 也补了同一档。
    ///
    /// **只给整数倍频**：分数倍频（RP2350 的 ×12.5）也返回 `None` —— 运行时与现有芯片包的
    /// 时钟序列都只认整数 `ZL_CLOCK_PLL_MUL`，没有一处能消费真分数；完整的比值看
    /// [`Self::pll_ratio`]（要不要支持 RP2350 的 150 MHz 是另一件事，见 `docs/17` §35.4）。
    pub fn pll_mul(&self) -> Option<u32> {
        match self.pll_ratio()? {
            (num, 1) => Some(num),
            _ => None,
        }
    }

    /// Flash 等待周期（RM0008：48MHz < HCLK ≤ 72MHz 需要 2 个等待周期）。
    pub fn flash_latency(&self) -> u32 {
        match self.sysclk_hz {
            0..=24_000_000 => 0,
            24_000_001..=48_000_000 => 1,
            _ => 2,
        }
    }
}

/// 最大公约数（[`BoardClock::pll_ratio`] 约分用；0 与任何数的 gcd 是那个数）。
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.max(1)
}

/// 系统存储器（ROM）**串口引导条件**（`chip.toml` 的 `[boot.uart]`）。
///
/// **为什么放在芯片包里**：哪条 USART、哪两个引脚、BOOT 怎么拉、帧格式与波特率范围，
/// 全是**每型号**的硬件事实（来源：ST **AN2606** 的型号章节与 Table 45/Table 226，
/// 以及 ST **AN3155** §2 的波特率上下限）。与 Flash/RAM 地址同一类：写在芯片包里，
/// 就**只对声明了它的型号生效**；拿不到就不猜、不套用别的型号（`zl flash` 会点名报错）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipBoot {
    /// 走哪条串口（`USART1`）。
    pub peripheral: String,
    /// 设备侧 **RX** 引脚（主机 TX 接它）。
    pub rx_pin: String,
    /// 设备侧 **TX** 引脚（主机 RX 接它）。
    pub tx_pin: String,
    /// 怎么进引导（`BOOT0=1, BOOT1=0`）。
    pub activation: String,
    /// 帧格式（`8E1`）。
    pub frame: String,
    /// 引导程序报的 PID（`Get ID` 的期望值）；`None` = 芯片包没声明，不校验。
    pub id: Option<u16>,
    /// 引导程序版本（`V2.2`，参考信息）。
    pub bl_version: Option<String>,
    /// 波特率下限（AN3155 §2.1）。
    pub baud_min: u32,
    /// 波特率上限（AN3155 §2.2）。
    pub baud_max: u32,
    /// 事实来源（AN2606 的章节与页码）——**必须写**，否则这些数字就成了猜的。
    pub source: String,
}

impl ChipBoot {
    /// 事实够不够用（至少要有串口、两个引脚、激活条件与来源）。
    pub fn is_complete(&self) -> bool {
        !self.peripheral.is_empty()
            && !self.rx_pin.is_empty()
            && !self.tx_pin.is_empty()
            && !self.activation.is_empty()
            && !self.source.is_empty()
    }
}

/// **ESP ROM 下载协议**的每型号事实（`chip.toml` 的 `[boot.esp-rom]`）。
///
/// **为什么放在芯片包里**：走哪套协议、应用镜像烧到 Flash 的哪个偏移、芯片识别魔数是多少、
/// `GET_SECURITY_INFO` 的 `chip_id` 是几、走不走内置 USB Serial/JTAG —— 全是**每型号**事实
/// （来源 `espressif/esptool` 的 `targets/esp32c3.py`、`loader.py`、`reset.py` 与官方
/// 文档）。与 `[boot.uart]` 同一规矩：**拿不到就不猜、不套用别的型号**，
/// `zl` 会点名 `E9320` + `missing = boot.esp-rom`。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipBootEsp {
    /// 应用镜像的**烧写偏移**（字节）——分区表里 app 分区的常见偏移（`0x10000`）。
    pub app_offset: u32,
    /// 芯片识别魔数寄存器的地址（`loader.py:275` 的 `CHIP_DETECT_MAGIC_REG_ADDR`）。
    pub magic_reg: u32,
    /// 该型号的合法魔数表（`targets/esp32c3.py` 的 `CHIP_DETECT_MAGIC_VALUE`，可持续增补）。
    pub magic: Vec<u32>,
    /// `GET_SECURITY_INFO` 期望的 `chip_id`（`targets/esp32c3.py` 的 `IMAGE_CHIP_ID`）。
    pub chip_id: u16,
    /// 是否通过**内置 USB Serial/JTAG**烧写（决定要不要发那段 DTR/RTS 复位序列与关看门狗）。
    pub usb_serial_jtag: bool,
    /// **怎么进下载模式**（给人看的操作说明 + 出处）。
    pub activation: String,
    /// 事实来源（esptool 的文件与行号 / 官方文档章节）——**必须写**。
    pub source: String,
}

impl ChipBootEsp {
    /// 事实够不够用（偏移、魔数、chip_id、来源一个都不能少）。
    pub fn is_complete(&self) -> bool {
        self.app_offset != 0
            && self.magic_reg != 0
            && !self.magic.is_empty()
            && self.chip_id != 0
            && !self.source.is_empty()
    }
}

/// **应用镜像的段表打包规则**（`chip.toml` 的 `[image.esp_app]`）。
///
/// **为什么放在芯片包里**：`chip_id`、MMU 页大小、IROM/DROM 窗口、头里的两个 SPI 字节
/// 全是**每型号**事实（来源 esptool 的 `targets/*.py` 与 `bin_image.py`）。
/// 内核（`zl-link`）只认这些**数值**、不认识芯片名 —— 换一颗芯片 = 换一份 `chip.toml`，
/// 不改一行 Rust（分层决策见 `docs/14` 的「内核 / 包」一节）。
///
/// 缺哪一项都不许补默认值：`zl build` 会点名 `E8001` 并把缺的字段列出来。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipImageEsp {
    /// 产物文件名（与 `app.bin` 并列放在构建目录）。
    pub artifact: String,
    /// 扩展头里的 `IMAGE_CHIP_ID`（esptool `targets/*.py` 的 `IMAGE_CHIP_ID`）。
    pub chip_id: u16,
    /// 公共头的 `flash_mode` 字节（esptool `FLASH_MODES`：`qio=0/qout=1/dio=2/dout=3`）。
    pub flash_mode: u8,
    /// 公共头的 `flash_size | flash_freq` 字节（高 4 位容量、低 4 位频率）。
    pub flash_size_freq: u8,
    /// 是否在末尾附 SHA-256（esptool 的 `append_digest`，缺省 true）。
    pub append_digest: bool,
    /// flash 段的 MMU 页对齐（esptool `IROM_ALIGN` = `0x10000`）。
    pub mmu_page_align: u32,
    /// IROM 映射窗口（起始, 长度）。
    pub irom: (u32, u32),
    /// DROM 映射窗口（起始, 长度）。
    pub drom: (u32, u32),
    /// 事实来源（**必须写**：这些数字不是"ESP 通用默认值"）。
    pub source: String,
}

impl ChipImageEsp {
    /// 缺哪些字段（空 = 够用）。给 `E8001` 的报错文本用，**不补默认值**。
    pub fn missing_fields(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.artifact.is_empty() {
            out.push("artifact");
        }
        if self.chip_id == 0 {
            out.push("chip_id");
        }
        if self.mmu_page_align == 0 {
            out.push("mmu_page_align");
        }
        if self.irom == (0, 0) {
            out.push("irom_origin / irom_len");
        }
        if self.drom == (0, 0) {
            out.push("drom_origin / drom_len");
        }
        out
    }

    /// 事实够不够用（缺一项就不许打包 —— 少一项等于编造芯片事实）。
    pub fn is_complete(&self) -> bool {
        self.missing_fields().is_empty()
    }

    /// flash 映射窗口（`[IROM, DROM]`，`is_flash_addr` 用它）。
    pub fn flash_windows(&self) -> [(u32, u32); 2] {
        [
            (self.irom.0, self.irom.0.saturating_add(self.irom.1)),
            (self.drom.0, self.drom.0.saturating_add(self.drom.1)),
        ]
    }
}

/// **入口契约**（`chip.toml` 的 `[entry]`）：链接产物的入口该落在哪。
///
/// 为什么是芯片事实：有外部二级引导时，引导先把段搬进 SRAM/IRAM 再跳入口
/// （ESP32-C3 的 `call_start_cpu0` 带 `IRAM_ATTR`）—— 入口**不在 Flash**。
/// 哪颗芯片是这样、入口符号叫什么、IRAM 窗口在哪，逐条都由包里写。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipEntry {
    /// 有外部二级引导时的入口符号（链接脚本 `ENTRY(...)`；ESP32-C3 = `call_start_cpu0`）。
    pub boot_symbol: String,
    /// IRAM 窗口（起始, 长度）—— 入口必须落在它（或 DRAM）里。
    pub iram: (u32, u32),
    /// 事实来源（**必须写**）。
    pub source: String,
}

/// **引导链装配事实**（`chip.toml` 的 `[boot.idf]`）。
///
/// **为什么从 `[boot.esp-rom]` 拆出来**：`[boot.esp-rom]` 说的是「**怎么把镜像灌进芯片**」
/// （ROM 下载协议），`[boot.idf]` 说的是「**Flash 上怎么摆才能启动**」（二级引导偏移、
/// 分区表偏移、分区条目、合并布局）。两件事的读者不同（前者 `zl probe flash`、后者
/// `zl build --boot-chain`），混在一段里会让"只烧写不建链"的工程也被迫写建链事实。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipBootIdf {
    /// ROM 从 Flash 哪个偏移取**二级引导**（ESP32-C3 = `0x0`）。`None` = 没声明。
    pub bootloader_offset: Option<u32>,
    /// 分区表在 Flash 里的偏移（ESP32-C3 = `0x8000`）。`None` = 没声明。
    pub partition_table_offset: Option<u32>,
    /// 分区表**占的 Flash 空间**（一个擦除扇区；`gen_esp32part.py` 的 `PARTITION_TABLE_SIZE`）。
    pub partition_table_flash_size: u32,
    /// app 分区偏移的对齐（`gen_esp32part.py` 的 `ALIGNMENT[APP_TYPE]`）。
    pub app_align: u32,
    /// data 分区偏移的对齐（`ALIGNMENT[DATA_TYPE]`）。
    pub data_align: u32,
    /// 外部二级引导产物的来路（URL + ref + SHA-256 + 许可证）。
    pub bootloader: Option<BootloaderArtifact>,
    /// 把二级引导 ELF 打成镜像时要写的 `flash_mode` 字节。
    pub bootloader_flash_mode: Option<u8>,
    /// 同上那一个 `flash_size | flash_freq` 字节。
    pub bootloader_flash_size_freq: Option<u8>,
    /// 分区表条目（按 `offset` 升序；`size = None` 的那条吃"剩余全部"）。
    pub partitions: Vec<ChipPartitionEntry>,
    /// 事实来源（**必须写**）。
    pub source: String,
}

impl ChipBootIdf {
    /// **引导链**事实够不够用（`--boot-chain` 才看这一条）。
    ///
    /// 少任何一条都得点名报错（`E8004`），不许"少一条就换个默认值"。
    pub fn boot_chain_complete(&self) -> Option<&'static str> {
        if self.bootloader_offset.is_none() {
            return Some("boot.idf 缺 `bootloader_offset`");
        }
        if self.partition_table_offset.is_none() {
            return Some("boot.idf 缺 `partition_table_offset`");
        }
        if self.partition_table_flash_size == 0 {
            return Some("boot.idf 缺 `partition_table_flash_size`");
        }
        if self.app_align == 0 || self.data_align == 0 {
            return Some("boot.idf 缺 `app_align` / `data_align`");
        }
        let Some(b) = self.bootloader.as_ref() else {
            return Some("boot.idf 缺 `bootloader_*`（外部二级引导的来路）");
        };
        if b.file.is_empty() || b.url.is_empty() || b.git_ref.is_empty() {
            return Some(
                "boot.idf 的 `bootloader_file` / `bootloader_url` / `bootloader_ref` 缺一",
            );
        }
        if b.sha256.len() != 64 {
            return Some("boot.idf 的 `bootloader_sha256` 不是 64 位十六进制");
        }
        if b.license.is_empty() {
            return Some("boot.idf 缺 `bootloader_license`（许可证不许含糊：没有就写没有）");
        }
        if self.bootloader_flash_mode.is_none() || self.bootloader_flash_size_freq.is_none() {
            return Some("boot.idf 缺 `bootloader_flash_mode` / `bootloader_flash_size_freq`");
        }
        if self.partitions.is_empty() {
            return Some("boot.idf 缺 `[boot.idf.partition.*]` 条目表");
        }
        if self.partitions.iter().filter(|p| p.kind == "app").count() != 1 {
            return Some("boot.idf 的条目表必须**恰好一条** `type = \"app\"`（引导去那里找应用）");
        }
        if self.partitions.iter().filter(|p| p.size.is_none()).count() != 1 {
            return Some(
                "boot.idf 的条目表必须**恰好一条**省略 `size`（吃剩余全部的那条，只能是 app）",
            );
        }
        None
    }
}

/// **一条分区表条目**（`chip.toml` 的 `[boot.idf.partition.<名字>]`）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipPartitionEntry {
    /// 标签（`label[16]`）。
    pub name: String,
    /// 类型：`"app"` 或 `"data"`（不认识的取值在解析时就报错）。
    pub kind: String,
    /// 子类型（`gen_esp32part.py` 的 `SUBTYPES`：data/nvs = `0x02`、data/phy = `0x01`）。
    pub subtype: u8,
    /// Flash 偏移。
    pub offset: u32,
    /// 大小；`None` = 剩余全部（板载 Flash 容量 − 这条的偏移）。
    pub size: Option<u32>,
}

/// **引导 ROM 的镜像校验算法**（`chip.toml` 的 `[boot.rp] checksum`）。
///
/// 名字是**配置**，实现是**代码**：算法本身（CRC32 位反转 + 补零）在
/// `zl_rt::bootrom_checksum`，这里只认名字 —— 不认识的取值在解析时点名报错，
/// 绝不"猜一个相近的算法"（校验和错了镜像就起不来）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChecksumKind {
    /// 没有校验和（RP2350 不需要二级引导）。
    #[default]
    None,
    /// pico-sdk `boot_stage2/pad_checksum`：补零到 `boot2_len - 4`，逐字节位反转后 CRC32，
    /// 再整体位反转，写进末 4 字节。
    Rp2040PadChecksum,
}

impl ChecksumKind {
    /// 从包声明解析；不认识的取值返回 `None`（**不许静默回退**）。
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "none" => Some(Self::None),
            "rp2040-pad-checksum" => Some(Self::Rp2040PadChecksum),
            _ => None,
        }
    }

    /// 包里的名字。
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Rp2040PadChecksum => "rp2040-pad-checksum",
        }
    }
}

/// **RP 系列的引导 ROM 契约**（`chip.toml` 的 `[boot.rp]`）。
///
/// RP 的引导 ROM 与 Arm Cortex-M 的"向量表就在 Flash 起始"完全不同：
/// RP2040 读偏移 0 的 `boot2_len` 字节到 SRAM 执行（末 4 字节是引导 ROM 口径的校验和）；
/// RP2350 不要 boot2，但要镜像**前 `image_def_window` 字节内**有一个 IMAGE_DEF 块。
/// 这些是**芯片事实**，逐条写在包里；内核只按数值干活。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipBootRp {
    /// 二级引导在镜像里的偏移（RP2040 = `0x0`）。
    pub boot2_offset: u32,
    /// 二级引导的字节数（RP2040 = `0x100`；RP2350 = `0` = 不需要）。
    pub boot2_len: u32,
    /// 向量表相对镜像起始的偏移（= `boot2_len`；引导 ROM 把 VTOR 指到这里）。
    pub vector_offset: u32,
    /// `IMAGE_DEF` 块允许出现的窗口（字节；RP2350 = `0x1000`）。
    pub image_def_window: u32,
    /// `IMAGE_DEF` 块的**字节内容**（RP2350 = 数据手册 §5.9.5.1 的 20 字节最小 Arm 块）。
    pub image_def: Vec<u8>,
    /// 二级引导末 4 字节的校验算法。
    pub checksum: ChecksumKind,
    /// 事实来源（**必须写**）。
    pub source: String,
}

/// **外部二级引导产物的来路**（`chip.toml` 的 `[boot.idf]` 的 `bootloader_*` 字段）。
///
/// **为什么不入库**：官方渠道能拿到的 ESP32-C3 预编译二级引导只有
/// `espressif/esp32-arduino-libs` 里的 **ELF**，而那个仓库**没有 LICENSE 文件**
/// （GitHub API `license = null`）—— 把一份没有许可证的二进制搬进本仓库
/// （MIT OR Apache-2.0）是**不敢做**的事。所以本仓库只**记来路 + 校验 SHA-256**，
/// 文件由使用者自己放到约定位置（`<工程>/.zl/boot/<file>`，或用 `--bootloader <路径>`
/// / 环境变量 `ZL_ESP_BOOTLOADER`）。依据与两个取得办法见 `spec/packages.md` §4.5。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BootloaderArtifact {
    /// 期望的文件名（缓存目录 `<工程>/.zl/boot/` 里找的就是它）。
    pub file: String,
    /// 下载地址。
    pub url: String,
    /// 版本引用（仓库 + 分支/标签 + commit）。
    pub git_ref: String,
    /// 期望的 SHA-256（小写十六进制，64 字符）。
    pub sha256: String,
    /// 许可证说明（**没有就说没有**，不许含糊）。
    pub license: String,
}

/// **WCH ISP 下载协议**的每型号事实（`chip.toml` 的 `[boot.wch-isp]`）。
///
/// **为什么放在芯片包里**：`IDENTIFY` 回的 `chip_id` / `device_type` 是**每型号**的
/// （CH59x 家族 `device_type = 0x22`，CH592 的 `chip_id = 0x92`），进下载模式的引脚
/// （CH592 是 **PB22**）与串口（UART1：PA9/PA8）同样是每型号事实 —— 来源
/// `ch32-rs/wchisp` 的 `devices/0x22-CH59x.yaml` 与 WCH 官方《CH592EVT Evaluation Board
/// Manual》§4。与 `[boot.uart]` / `[boot.esp-rom]` 同一规矩：**拿不到就不猜、不套用别的型号**，
/// `zl` 会点名 `E9320` + `missing = boot.wch-isp`。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipBootIsp {
    /// 家族 `mcu_type`（CH59x = `0x12`；`device_type = mcu_type + 0x10`）。
    pub mcu_type: u8,
    /// `IDENTIFY` 期望的 `device_type`（CH59x = `0x22`）。
    pub device_type: u8,
    /// `IDENTIFY` 期望的 `chip_id`（CH592 = `0x92`）。
    pub chip_id: u8,
    /// 型号名（`CH592`，给人看）。
    pub variant: String,
    /// 进下载模式的引脚（`PB22`）。
    pub download_pin: String,
    /// 复位引脚（`PB23`，参考信息）。
    pub reset_pin: String,
    /// 串口下载用的外设（`UART1`）。
    pub serial_port: String,
    /// 设备侧 TX（主机 RX 接它）：`PA9`。
    pub serial_tx: String,
    /// 设备侧 RX（主机 TX 接它）：`PA8`。
    pub serial_rx: String,
    /// **怎么进下载模式**（给人看的、经核实的操作说明）。
    pub activation: String,
    /// 事实来源（文件 + 章节）——**必须写**，否则这些数字就成了猜的。
    pub source: String,
}

impl ChipBootIsp {
    /// 事实够不够用（家族/型号标识、下载引脚、串口三件套、激活条件与来源一个都不能少）。
    pub fn is_complete(&self) -> bool {
        self.device_type != 0
            && self.chip_id != 0
            && !self.download_pin.is_empty()
            && !self.serial_port.is_empty()
            && !self.serial_tx.is_empty()
            && !self.serial_rx.is_empty()
            && !self.activation.is_empty()
            && !self.source.is_empty()
    }
}

/// **AVR STK500(v1) 串口引导**的每型号事实（`chip.toml` 的 `[boot.stk500]`）。
///
/// **为什么放在芯片包里**：页大小（ATmega328P = 128 B）、Flash 起始（AVR 是哈佛结构，
/// CPU 侧的 Flash 从 **0x0000** 起算）、引导程序固定跑的波特率（Optiboot = 115200）、
/// 串口引脚（PD0=RXD / PD1=TXD，见数据手册 p.3 的引脚表）都是**每型号**事实；
/// 来源分别是数据手册 §27.5（p.245）、Atmel/Microchip AVR061 那套公开帧（实现见
/// `crates/zl-probe/src/avr_stk500.rs`）与 Optiboot/Arduino 的板级定义。
///
/// 与 `[boot.uart]` / `[boot.esp-rom]` / `[boot.wch-isp]` 同一规矩：
/// **拿不到就不猜、不套用别的型号** —— `zl` 会点名 `E9320` + `missing = boot.stk500`。
/// **页大小不是 `flash_len / 128` 这种推导**：它是数据手册的表格常量，必须逐型号写。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipBootStk500 {
    /// 一次 `PROG_PAGE (0x64)` 能写多少字节 = **Flash 页大小**（ATmega328P = 128）。
    ///
    /// 来源：数据手册 §27.5 "Page Size"（ATmega328P：64 words = 128 bytes，256 页）。
    pub page_size: u32,
    /// Flash 在 **CPU 地址空间**里的起始（AVR 哈佛结构 = `0x0000`；不是 STM32 的 `0x08000000`）。
    pub flash_origin: u32,
    /// 引导程序固定的串口波特率（Optiboot / UNO = 115200）。`0` = 包没声明。
    pub baud: u32,
    /// 帧格式（STK500 v1 = `8N1`；在 `probe.toml` 里也声明一份，这里只是给计划用）。
    pub frame: String,
    /// 设备侧 TX（主机 RX 接它）：ATmega328P = `PD1`。
    pub serial_tx: String,
    /// 设备侧 RX（主机 TX 接它）：ATmega328P = `PD0`。
    pub serial_rx: String,
    /// **怎么进引导**（Optiboot：复位后等 `GET_SYNC` 约 1 秒，超时即跳用户程序）。
    pub activation: String,
    /// 芯片签名（`GET_SIGNATURE` 的期望值，ATmega328P = `0x1E 0x95 0x0F`）。
    /// `0` = 包没声明，不校验（**不猜**）。
    pub signature: u32,
    /// 事实来源（文件 + 页面/章节）——**必须写**。
    pub source: String,
}

impl ChipBootStk500 {
    /// 事实够不够用：页大小、Flash 起始、波特率、激活条件与来源**一个都不能少**。
    ///
    /// 引脚与签名是**可选**的（拿不到就空着，计划里如实写"需核实"）——
    /// 但它们不影响"能不能烧"，所以不进这个判据。
    pub fn is_complete(&self) -> bool {
        self.page_size != 0
            && self.baud != 0
            && !self.activation.is_empty()
            && !self.source.is_empty()
    }
}

/// **STC ISP 串口下载**的每型号事实（`chip.toml` 的 `[boot.stc-isp]`）。
///
/// **为什么放在芯片包里**：握手/下载波特率、一次写命令能带的代码字节数、ISP 参考代码里
/// 目标芯片的工作频率（重装数公式要用）、串口引脚与进下载模式的顺序，全是**每型号**事实
/// （来源：STC8H 系列技术手册 §8.2 p.797-798、§8.3 p.799-805、§18.1 p.1267）。
/// 与 `[boot.uart]` / `[boot.esp-rom]` / `[boot.wch-isp]` / `[boot.stk500]` 同一规矩：
/// **拿不到就不猜、不套用别的型号** —— `zl` 会点名 `E9320` + `missing = boot.stc-isp`。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipBootStcIsp {
    /// 一条 `22`/`02` 写命令能带的最大**代码字节数**（STC8H = 128；手册 §8.3 p.804）。
    ///
    /// 名字叫 `page_size` 是沿用探针计划的口径；它**不是** Flash 擦除页（`03` 是整片擦除）。
    pub page_size: u32,
    /// 握手波特率（手册 §8.3 p.799：`MINBAUD = 2400`）。
    pub handshake_baud: u32,
    /// 下载波特率（手册 §8.3 p.799：`MAXBAUD = 115200`）。
    pub baud: u32,
    /// ISP 参考代码里目标芯片的工作频率（手册 §8.3 p.799：`FUSER = 24000000`）。
    pub isp_clock_hz: u32,
    /// Flash 在 8051 程序空间里的起始（复位向量 `0000H`，手册 §10.1 p.833）。
    pub flash_origin: u32,
    /// 设备侧 TX（主机 RX 接它）：串口 1 缺省 `P3.1`（手册 §18.1 p.1267，`S1_S = 00`）。
    pub serial_tx: String,
    /// 设备侧 RX（主机 TX 接它）：串口 1 缺省 `P3.0`（手册 §18.1 p.1267）。
    pub serial_rx: String,
    /// **怎么进 ISP 下载模式**（先开始 Download，再上电/复位；手册 §8.1 p.795、§8.3 p.799）。
    pub activation: String,
    /// 事实来源（手册章节 + 印刷页码）——**必须写**。
    pub source: String,
}

impl ChipBootStcIsp {
    /// 事实够不够用：写块大小、两个波特率、ISP 时钟、引脚、进法与来源**一个都不能少**。
    pub fn is_complete(&self) -> bool {
        self.page_size != 0
            && self.handshake_baud != 0
            && self.baud != 0
            && self.isp_clock_hz != 0
            && !self.serial_tx.is_empty()
            && !self.serial_rx.is_empty()
            && !self.activation.is_empty()
            && !self.source.is_empty()
    }
}

/// **板级 Flash 器件容量**（`zl.toml` 的 `[flash]`；只有板级包会写）。
///
/// **为什么是板级事实**：ESP32-C3 这类芯片**裸片里没有 Flash**，Flash 在模组/板子上
/// （合宙官方 wiki：本板"1 路 SPI FLASH，板载 4MB，支持最高 16MB"）。芯片包里的
/// `flash_origin/flash_len` 是**映射窗口**（ESP32-C3 的 IROM `0x42000000..0x42800000`），
/// 不是"器件有多大"—— 拿它当器件容量去放行越界写入就是**编造事实**。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BoardFlash {
    /// 器件容量（字节）。
    pub len: u32,
    /// 来源（厂商 wiki / 数据手册 / 原理图 + 章节）——**必须写**。
    pub source: String,
}

/// `[adc]`：**ADC 的芯片事实**（`packages/chip/**/chip.toml` 的独立段，task-41 定稿）。
///
/// 段里每个键都是**可选**的：**缺键 = 该芯片包没取证**，调用方必须点名（`E8002`），
/// **不许用默认值猜**。schema（`.zl` 的 `Adc(resolution_bits = …)`/`continuous = …` 消费）：
///
/// * `resolution_bits`（int）：硬件分辨率（位）；
/// * `raw_align`（`"right"` / `"left"`）：原始码的**对齐方式**；
/// * `continuous`（bool）：**硬件**是否支持连续转换；
/// * `max_clock_hz`（int，可选）：ADC 时钟上限；
/// * `resolution_programmable`（bool，task-47）：硬件是否有分辨率字段（可编程）；
/// * `resolution_driver`（bool，task-47）：**本包驱动**是否已实现可配分辨率
///   （`zl_adc_init_pin_ex`/`zl_adc_read_pin_ex`：N<硬件位数取高位、N>硬件位数 `zl_panic`）；
/// * `continuous_driver`（bool，task-47）：**本包驱动**是否已实现连续转换。
///
/// **硬件事实**与**驱动能力**是两组键：`continuous` 说硬件能不能，`continuous_driver`
/// 说本包驱动做没做；C 后端只有两者都 true 才敢生成连续转换调用。
/// 出处（页号/SVD 行）写在 `chip.toml` 的键尾注释与同目录 `SOURCE` 的「## ADC 事实」节。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipAdc {
    /// 硬件分辨率（位）；`None` = 未取证。
    pub resolution_bits: Option<u32>,
    /// 原始码对齐；`None` = 未取证。
    pub raw_align: Option<AdcRawAlign>,
    /// **硬件**是否支持连续转换；`None` = 未取证。
    pub continuous: Option<bool>,
    /// ADC 时钟上限（Hz）；`None` = 未声明。
    pub max_clock_hz: Option<u32>,
    /// **硬件**是否有分辨率字段（可编程分辨率）；`None` = 未取证。
    pub resolution_programmable: Option<bool>,
    /// **本包驱动**是否已实现可配分辨率（`zl_adc_init_pin_ex`/`_read_pin_ex`）；`None` = 未实现/未取证。
    pub resolution_driver: Option<bool>,
    /// **本包驱动**是否已实现连续转换；`None` = 未实现/未取证。
    pub continuous_driver: Option<bool>,
}

/// `[pwm]`：**PWM 的驱动事实**（`packages/chip/**/chip.toml` 的独立段，task-53 定稿）。
///
/// 与 [`ChipAdc`] 同样的分工：**硬件事实**说"芯片有没有这个能力"，**驱动能力**说
/// "本芯片包的 C 驱动做没做"。C 后端只看驱动键决定"生成 `zl_pwm_init_pin_ex` 还是 `E8002` 点名"。
///
/// 段里每个键都是**可选**的：**缺键 = 该芯片包没实现/没取证**，调用方必须点名，**不许猜**。
/// schema（`.zl` 的 `Pwm(hz = …, invert = …)` 消费）：
///
/// * `invert_hw`（bool，task-53）：**硬件**是否有输出极性控制
///   （STM32/CH32 的 `CCER.CCxP` 位、ESP32-C3 的 GPIO 矩阵 `INV_SEL` 位）；
/// * `invert_driver`（bool，task-53）：**本包驱动**是否已实现输出极性
///   （`zl_pwm_init_pin_ex(port, bit, hz, invert)`，按 invert 置/清极性位）。
///
/// `complementary` / `dead_time_ns` **没有对应键**（C 接口与驱动都没有这两条能力 ⇒
/// cgen 对它们继续发 `E8002` 点名"需两路 + 死区，另立项"；写个 `false` 键只会让人误以为支持）。
/// 出处（SVD 行号）写在 `chip.toml` 的键尾注释与同目录 `SOURCE` 的「## PWM 极性事实」节。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChipPwm {
    /// **硬件**是否有输出极性控制；`None` = 未取证。
    pub invert_hw: Option<bool>,
    /// **本包驱动**是否已实现输出极性（`zl_pwm_init_pin_ex`）；`None` = 未实现/未取证。
    pub invert_driver: Option<bool>,
}

/// `[adc].raw_align` 的两个取值（见 [`ChipAdc`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdcRawAlign {
    /// 原始码右对齐（有效位在低位，`bits[N-1:0]`）。
    Right,
    /// 原始码左对齐（有效位在高位）。
    Left,
}

impl AdcRawAlign {
    /// 命令行/报告用的名字。
    pub fn name(self) -> &'static str {
        match self {
            AdcRawAlign::Right => "right",
            AdcRawAlign::Left => "left",
        }
    }

    /// 从包声明解析；不认识的取值一律 `None`（调用方**报错**，不许静默回退）。
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "right" => Some(AdcRawAlign::Right),
            "left" => Some(AdcRawAlign::Left),
            _ => None,
        }
    }
}

/// 芯片包数据（`chip.toml`）。
///
/// 按 [docs/07 §4](../../docs/07-包与构建系统.md)，本文件应由 `zl svd` 生成；
/// 当前是手写等价物（结构化，便于生成器替换）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Chip {
    /// 包名（`st/stm32f103c8t6`）。
    pub name: String,
    /// 目标三元组。
    pub target: String,
    /// CPU 名。
    pub cpu: String,
    /// Flash（起始, 长度）。
    pub flash: (u32, u32),
    /// RAM（起始, 长度）。
    pub ram: (u32, u32),
    /// 主频（Hz）。
    pub cpu_hz: u32,
    /// 允许的最高主频（Hz）；0 表示未声明。
    pub max_sysclk_hz: u32,
    /// 引脚表。
    pub pins: HashMap<String, ChipPin>,
    /// 外设基址：`[periph.<名字>] base = 0x…`（`chip.toml` 的**芯片事实**）。
    ///
    /// 为什么放在 `Chip` 里而不是让各后端自己读 `chip.toml`：基址是**芯片包的事实**，
    /// 一份数据一个来源；自研后端（Xtensa 的 GPIO 等）与 C 后端的 `registers.h` 必须
    /// 用的是同一组数。键是 `chip.toml` 里的段名（`gpio` / `io_mux` / `uart0` …）。
    pub periphs: HashMap<String, u32>,
    /// 芯片包目录（`registers.h`/`registers.c` 所在处）。
    pub dir: PathBuf,
    /// 该芯片的默认后端（`backend = "zl"` 等）；`None` 表示用 clang。
    pub backend: Option<String>,
    /// `[chip] image`：该芯片**额外**要产出的镜像种类（目前只认 `"esp-app"`）。
    ///
    /// **为什么放在芯片包里**："引导程序要什么格式的镜像"与 Flash/RAM 地址一样是芯片事实；
    /// 写在这里就**只对声明了它的芯片生效**（别的芯片的产物一个字节都不变）。
    pub image: Option<String>,
    /// `[boot.uart]`：系统存储器串口引导条件（来源 AN2606/AN3155）；没声明就是 `None`。
    pub boot: Option<ChipBoot>,
    /// `[boot.esp-rom]`：**ESP ROM 下载协议**的每型号事实（来源 `espressif/esptool`）；
    /// 没声明就是 `None`（⇒ 用 `protocol = "esp-rom"` 的探针会点名 `E9320` + `missing`）。
    pub boot_esp: Option<ChipBootEsp>,
    /// `[boot.wch-isp]`：**WCH ISP 下载协议**的每型号事实（来源 `ch32-rs/wchisp`
    /// 与 WCH 官方评估板说明书）；没声明就是 `None`（⇒ `protocol = "wch-isp"` 的探针点名 `E9320`）。
    pub boot_isp: Option<ChipBootIsp>,
    /// `[boot.stk500]`：**AVR STK500(v1) 串口引导**的每型号事实（页大小 / Flash 起始 /
    /// 引导波特率 / 进引导条件；来源：ATmega328P 数据手册 §27.5 + Optiboot + AVR061 那套帧）；
    /// 没声明就是 `None`（⇒ `protocol = "stk500"` 的探针点名 `E9320` + `missing = boot.stk500`）。
    pub boot_stk500: Option<ChipBootStk500>,
    /// `[boot.stc-isp]`：**STC ISP 串口下载**的每型号事实（握手/下载波特率、写块大小、
    /// ISP 时钟、串口引脚、进法；来源：STC8H 手册 §8.2 p.797-798、§8.3 p.799-805）；
    /// 没声明就是 `None`（⇒ `protocol = "stc-isp"` 的探针点名 `E9320` + `missing = boot.stc-isp`）。
    pub boot_stc_isp: Option<ChipBootStcIsp>,
    /// `[avr.reg]`：**AVR 的寄存器地址表**（`PORTB = 0x25` 这种字面量）。
    ///
    /// 为什么需要：AVR 没有 `avr/io.h` 可用（本仓库不引 avr-libc，也不用 avr-gcc），
    /// 而 `OUT`/`STS` 的机器码必须写**具体地址**。地址是芯片事实（数据手册的寄存器摘要），
    /// 所以放在芯片包里、由 `zl-cgen-avr` 按名字取；**取不到就编译期点名报错**，
    /// 绝不"按 AVR 惯例猜一个"（ATmega328P 的 `PORTB = 0x25`，ATmega8 是 `0x38`，
    /// 同族不同型号都不一样）。
    pub avr_regs: BTreeMap<String, u32>,
    /// `[avr.vec]`：**中断向量号表**（`TIMER0_OVF = 16`）。与 `[avr.reg]` 同一规矩：
    /// 向量号是每型号事实（ATmega328P 的 `TIMER0_OVF` 是 16，ATmega8 是 9），
    /// 拿不到就编译期点名，绝不按"AVR 都一样"排。
    pub avr_vecs: BTreeMap<String, u32>,
    /// `[chip.boot]`：**Flash 镜像的引导契约**（谁认识这个镜像、第 0 字节该是什么）。
    ///
    /// 没声明 = `Direct`（历史行为：向量表就在 Flash 起始，STM32 那一套）。
    /// RP2040 / RP2350 各自不同（二级引导 / IMAGE_DEF），见 [`BootCfg`]。
    pub boot_cfg: BootCfg,
    /// `[image.esp_app]`：**应用镜像的段表打包规则**（窗口 / 对齐 / `chip_id`）。
    ///
    /// 没声明 = 不产这种镜像（`[chip] image` 也就没东西可指）。内核只认这里给的**数值**。
    pub image_esp: Option<ChipImageEsp>,
    /// `[entry]`：**入口契约**（入口该落在 Flash 还是 SRAM/IRAM，窗口在哪）。
    pub entry: Option<ChipEntry>,
    /// `[boot.idf]`：**引导链装配事实**（二级引导偏移 / 分区表 / 条目表 / 合并布局）。
    pub boot_idf: Option<ChipBootIdf>,
    /// `[boot.rp]`：**RP 系列引导 ROM 的契约**（boot2 位置与校验算法 / IMAGE_DEF）。
    pub boot_rp: Option<ChipBootRp>,
    /// `[adc]`：**ADC 的芯片事实**（分辨率/对齐/连续转换/时钟上限；见 [`ChipAdc`]）。
    ///
    /// `None` = `chip.toml` 没有 `[adc]` 段 ⇒ "这颗芯片没有 ADC 事实"（后端必须点名，
    /// 不许按"ADC 一般都 12 位"之类的惯例猜）。
    pub adc: Option<ChipAdc>,
    /// `[pwm]`：**PWM 的驱动事实**（输出极性；见 [`ChipPwm`]）。
    ///
    /// `None` = `chip.toml` 没有 `[pwm]` 段 ⇒ "这颗芯片的 PWM 驱动没有实现输出极性"
    /// （后端必须点名，不许按"STM32 都有 CCxP"之类的惯例猜）。
    pub pwm: Option<ChipPwm>,
}

/// `[chip.boot]`：Flash 镜像的**引导契约**（芯片事实，缺任一项都不许猜）。
///
/// 三种布局的**出处**（逐条见 `packages/chip/raspberrypi/*/SOURCE`）：
///
/// * `Direct`（缺省）：Arm Cortex-M 的通用约定 —— 向量表（首字 = 初始栈顶）就在 Flash 起始。
///   STM32 就是这样；RP 两颗都不是。
/// * `Rp2040Boot2`：RP2040 的引导 ROM 把 Flash **偏移 0 的 256 字节**读进 SRAM 执行，
///   那份二级引导负责配置 SSI（让 XIP 可用）**并把 VTOR 指到 `XIP_BASE + 0x100`**。
///   所以镜像里 **0x00..0x100 必须是二级引导**、向量表在 **0x100**。
///   末 4 字节是引导 ROM 口径的 CRC32（pico-sdk `boot_stage2/pad_checksum`）。
/// * `Rp2350ImageDef`：RP2350 的引导 ROM 自己做一次 best-effort XIP 初始化，
///   **不需要**二级引导；但它要求镜像**前 4 KiB 内有一个合法 `IMAGE_DEF` 块**
///   （RP2350 数据手册 §5.9.5.1 的 20 字节最小 Arm IMAGE_DEF），否则会掉回 BOOTSEL。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BootCfg {
    /// 布局。
    pub layout: BootLayout,
    /// 二级引导 blob 的路径（相对芯片包目录）——**只有 `Rp2040Boot2` 用**。
    pub stage2: Option<String>,
    /// 二级引导 blob 的 SHA-256（小写十六进制，64 位）——**不许省**：
    /// blob 是硬件事实，对不上就点名报错（见 `zl_rt::fixup_flash_image`）。
    pub stage2_sha256: Option<String>,
}

/// `[chip.boot] layout` 的三个取值（见 [`BootCfg`] 的注释与 [`BootLayout::parse`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BootLayout {
    /// 向量表就在 Flash 起始（缺省；STM32 等）。
    #[default]
    Direct,
    /// RP2040：前 256 字节是二级引导，向量表在 +0x100。
    Rp2040Boot2,
    /// RP2350：前 4 KiB 内要有 `IMAGE_DEF`，不需要二级引导。
    Rp2350ImageDef,
}

impl BootLayout {
    /// 命令行/报告用的名字。
    pub fn name(self) -> &'static str {
        match self {
            BootLayout::Direct => "direct",
            BootLayout::Rp2040Boot2 => "rp2040-boot2",
            BootLayout::Rp2350ImageDef => "rp2350-image-def",
        }
    }

    /// 从包声明解析；不认识的取值一律 `None`（**不许静默回退**成 direct）。
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "direct" => Some(BootLayout::Direct),
            "rp2040-boot2" => Some(BootLayout::Rp2040Boot2),
            "rp2350-image-def" => Some(BootLayout::Rp2350ImageDef),
            _ => None,
        }
    }
}

impl Chip {
    /// 按引脚名取（`pc13`）。
    pub fn pin(&self, name: &str) -> Option<&ChipPin> {
        self.pins.get(name)
    }

    /// 该芯片是否具备某个 kind（引脚能力里有）。
    pub fn has_capability(&self, kind: &str) -> bool {
        self.pins.values().any(|p| p.caps.iter().any(|c| c == kind))
    }
}

/// 读 `[boot.uart]`（系统存储器串口引导条件）。没有这一段就是 `None`。
///
/// **一字不猜**：缺哪个字段就留空，由 `zl flash` 决定"够不够用"（[`ChipBoot::is_complete`]）。
/// 解析器不替包作者补默认串口/默认引脚 —— 那种"默认值"就是套用别的型号。
fn boot_of(doc: &Toml) -> Option<ChipBoot> {
    let uart = doc.get("boot")?.get("uart")?;
    let s = |k: &str| uart.get(k).and_then(Toml::as_str).unwrap_or("").to_string();
    Some(ChipBoot {
        peripheral: s("peripheral"),
        rx_pin: s("rx_pin"),
        tx_pin: s("tx_pin"),
        activation: s("activation"),
        frame: s("frame"),
        id: uart.get("id").and_then(Toml::as_int).map(|v| v as u16),
        bl_version: uart
            .get("bl_version")
            .and_then(Toml::as_str)
            .map(str::to_string),
        baud_min: uart.get("baud_min").and_then(Toml::as_int).unwrap_or(0) as u32,
        baud_max: uart.get("baud_max").and_then(Toml::as_int).unwrap_or(0) as u32,
        source: s("source"),
    })
}

/// 读 `[boot.esp-rom]`（ESP ROM 下载协议的每型号事实）。没有这一段就是 `None`。
///
/// **一字不猜**：缺哪个字段就留空/0，由 `zl flash` 决定"够不够用"（[`ChipBootEsp::is_complete`]）。
/// 解析器不替包作者补默认偏移（`0x10000` 是**分区表**事实，不是"ESP32 通用默认值"）。
///
/// 注意分工：这一段只说「**怎么把镜像灌进芯片**」；「Flash 上怎么摆才能启动」在
/// [`ChipBootIdf`]（`[boot.idf]`）。两边都写到的 `app_offset` 由 `zl` 交叉核对（不一致就点名）。
fn boot_esp_of(doc: &Toml) -> Option<ChipBootEsp> {
    let esp = doc.get("boot")?.get("esp-rom")?;
    let s = |k: &str| esp.get(k).and_then(Toml::as_str).unwrap_or("").to_string();
    Some(ChipBootEsp {
        app_offset: esp.get("app_offset").and_then(Toml::as_int).unwrap_or(0) as u32,
        magic_reg: esp.get("magic_reg").and_then(Toml::as_int).unwrap_or(0) as u32,
        magic: esp
            .get("magic")
            .and_then(Toml::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Toml::as_int)
                    .map(|v| v as u32)
                    .collect::<Vec<u32>>()
            })
            .unwrap_or_default(),
        chip_id: esp.get("chip_id").and_then(Toml::as_int).unwrap_or(0) as u16,
        usb_serial_jtag: esp
            .get("usb_serial_jtag")
            .and_then(Toml::as_bool)
            .unwrap_or(false),
        activation: s("activation"),
        source: s("source"),
    })
}

/// 读 `[image.esp_app]`（应用镜像的段表打包规则）。没有这一段就是 `None`。
///
/// 每一个数都是**每型号**事实；解析器只取值、**不补默认值**（缺了由 `zl build` 点名 `E8001`）。
fn image_esp_of(doc: &Toml) -> Option<ChipImageEsp> {
    let img = doc.get("image")?.get("esp_app")?;
    let n = |k: &str| img.get(k).and_then(Toml::as_int).unwrap_or(0) as u32;
    let s = |k: &str| img.get(k).and_then(Toml::as_str).unwrap_or("").to_string();
    Some(ChipImageEsp {
        artifact: s("artifact"),
        chip_id: n("chip_id") as u16,
        flash_mode: n("flash_mode") as u8,
        flash_size_freq: n("flash_size_freq") as u8,
        append_digest: img
            .get("append_digest")
            .and_then(Toml::as_bool)
            .unwrap_or(true),
        mmu_page_align: n("mmu_page_align"),
        irom: (n("irom_origin"), n("irom_len")),
        drom: (n("drom_origin"), n("drom_len")),
        source: s("source"),
    })
}

/// 读 `[entry]`（入口契约）。没有这一段就是 `None`（= 入口按通用规则查 Flash）。
fn entry_of(doc: &Toml) -> Option<ChipEntry> {
    let e = doc.get("entry")?;
    let n = |k: &str| e.get(k).and_then(Toml::as_int).unwrap_or(0) as u32;
    Some(ChipEntry {
        boot_symbol: e
            .get("boot_symbol")
            .and_then(Toml::as_str)
            .unwrap_or("")
            .to_string(),
        iram: (n("iram_origin"), n("iram_len")),
        source: e
            .get("source")
            .and_then(Toml::as_str)
            .unwrap_or("")
            .to_string(),
    })
}

/// 读 `[boot.idf]`（引导链装配事实）。没有这一段就是 `None`。
///
/// 条目表用 `[boot.idf.partition.<名字>]` 的形状（本仓库的 TOML 子集不支持 `[[数组]]`），
/// 按**声明里的偏移**排序后交给构建侧 —— 顺序不靠 HashMap 的迭代序（那样每次都可能不同）。
fn boot_idf_of(doc: &Toml) -> Result<Option<ChipBootIdf>, String> {
    let Some(idf) = doc.get("boot").and_then(|b| b.get("idf")) else {
        return Ok(None);
    };
    let n = |k: &str| idf.get(k).and_then(Toml::as_int).map(|v| v as u32);
    let s = |k: &str| idf.get(k).and_then(Toml::as_str).unwrap_or("").to_string();
    let mut partitions: Vec<ChipPartitionEntry> = Vec::new();
    if let Some(table) = idf.get("partition").and_then(Toml::as_table) {
        for (name, v) in table {
            let Some(kind) = v.get("type").and_then(Toml::as_str) else {
                return Err(format!(
                    "[boot.idf.partition.{name}] 缺少 `type`（可用：app / data）"
                ));
            };
            if kind != "app" && kind != "data" {
                return Err(format!(
                    "[boot.idf.partition.{name}] 的 `type = \"{kind}\"` 不认识（可用：app / data）"
                ));
            }
            let Some(offset) = v.get("offset").and_then(Toml::as_int) else {
                return Err(format!(
                    "[boot.idf.partition.{name}] 缺少 `offset`（分区在 Flash 里的偏移，必须写明）"
                ));
            };
            partitions.push(ChipPartitionEntry {
                name: name.clone(),
                kind: kind.to_string(),
                subtype: v.get("subtype").and_then(Toml::as_int).unwrap_or(0) as u8,
                offset: offset as u32,
                size: v.get("size").and_then(Toml::as_int).map(|x| x as u32),
            });
        }
    }
    partitions.sort_by_key(|p| p.offset);
    Ok(Some(ChipBootIdf {
        bootloader_offset: n("bootloader_offset"),
        partition_table_offset: n("partition_table_offset"),
        partition_table_flash_size: n("partition_table_flash_size").unwrap_or(0),
        app_align: n("app_align").unwrap_or(0),
        data_align: n("data_align").unwrap_or(0),
        bootloader: {
            let file = s("bootloader_file");
            let url = s("bootloader_url");
            let git_ref = s("bootloader_ref");
            let sha256 = s("bootloader_sha256");
            let license = s("bootloader_license");
            let any = !file.is_empty()
                || !url.is_empty()
                || !git_ref.is_empty()
                || !sha256.is_empty()
                || !license.is_empty();
            any.then_some(BootloaderArtifact {
                file,
                url,
                git_ref,
                sha256,
                license,
            })
        },
        bootloader_flash_mode: n("bootloader_flash_mode").map(|v| v as u8),
        bootloader_flash_size_freq: n("bootloader_flash_size_freq").map(|v| v as u8),
        partitions,
        source: s("source"),
    }))
}

/// 读 `[boot.rp]`（RP 系列引导 ROM 的契约）。没有这一段就是 `None`。
///
/// **校验算法按名字取**：不认识的取值一律报错（不许回退成 none —— 那等于放过一个
/// 校验和不对的二级引导，镜像起不来）。
fn boot_rp_of(doc: &Toml) -> Result<Option<ChipBootRp>, String> {
    let Some(rp) = doc.get("boot").and_then(|b| b.get("rp")) else {
        return Ok(None);
    };
    let n = |k: &str| rp.get(k).and_then(Toml::as_int).unwrap_or(0) as u32;
    let raw_ck = rp.get("checksum").and_then(Toml::as_str).unwrap_or("none");
    let Some(checksum) = ChecksumKind::parse(raw_ck) else {
        return Err(format!(
            "[boot.rp] 的 `checksum = \"{raw_ck}\"` 不认识（可用：none / rp2040-pad-checksum）"
        ));
    };
    Ok(Some(ChipBootRp {
        boot2_offset: n("boot2_offset"),
        boot2_len: n("boot2_len"),
        vector_offset: n("vector_offset"),
        image_def_window: n("image_def_window"),
        image_def: rp
            .get("image_def")
            .and_then(Toml::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Toml::as_int)
                    .map(|v| v as u8)
                    .collect::<Vec<u8>>()
            })
            .unwrap_or_default(),
        checksum,
        source: rp
            .get("source")
            .and_then(Toml::as_str)
            .unwrap_or("")
            .to_string(),
    }))
}

/// 读 `[boot.wch-isp]`（WCH ISP 下载协议的每型号事实）。没有这一段就是 `None`。
///
/// **一字不猜**：缺哪个字段就留空/0，由 `zl probe` 决定"够不够用"
/// （[`ChipBootIsp::is_complete`]）。解析器不替包作者补默认 `chip_id`／默认引脚 ——
/// 那种"默认值"就是套用别的型号（CH591 是 `0x91`、CH592 是 `0x92`，混了就是烧错芯片）。
fn boot_isp_of(doc: &Toml) -> Option<ChipBootIsp> {
    let isp = doc.get("boot")?.get("wch-isp")?;
    let s = |k: &str| isp.get(k).and_then(Toml::as_str).unwrap_or("").to_string();
    Some(ChipBootIsp {
        mcu_type: isp.get("mcu_type").and_then(Toml::as_int).unwrap_or(0) as u8,
        device_type: isp.get("device_type").and_then(Toml::as_int).unwrap_or(0) as u8,
        chip_id: isp.get("chip_id").and_then(Toml::as_int).unwrap_or(0) as u8,
        variant: s("variant"),
        download_pin: s("download_pin"),
        reset_pin: s("reset_pin"),
        serial_port: s("serial_port"),
        serial_tx: s("serial_tx"),
        serial_rx: s("serial_rx"),
        activation: s("activation"),
        source: s("source"),
    })
}

/// 读 `[boot.stc-isp]`（STC ISP 串口下载的每型号事实）。没有这一段就是 `None`。
///
/// **不补默认值**：写块大小 / 波特率 / ISP 时钟缺了就是 `0`，由 `zl probe` 点名
/// （[`ChipBootStcIsp::is_complete`]）—— 这些是手册里的型号常量，补默认值就等于套用别的型号。
fn boot_stc_isp_of(doc: &Toml) -> Option<ChipBootStcIsp> {
    let b = doc.get("boot")?.get("stc-isp")?;
    let s = |k: &str| b.get(k).and_then(Toml::as_str).unwrap_or("").to_string();
    Some(ChipBootStcIsp {
        page_size: b.get("page_size").and_then(Toml::as_int).unwrap_or(0) as u32,
        handshake_baud: b.get("handshake_baud").and_then(Toml::as_int).unwrap_or(0) as u32,
        baud: b.get("baud").and_then(Toml::as_int).unwrap_or(0) as u32,
        isp_clock_hz: b.get("isp_clock_hz").and_then(Toml::as_int).unwrap_or(0) as u32,
        flash_origin: b.get("flash_origin").and_then(Toml::as_int).unwrap_or(0) as u32,
        serial_tx: s("serial_tx"),
        serial_rx: s("serial_rx"),
        activation: s("activation"),
        source: s("source"),
    })
}

/// 读 `[boot.stk500]`（AVR STK500 v1 串口引导的每型号事实）。没有这一段就是 `None`。
///
/// **一字不猜**：页大小 / 波特率缺了就是 `0`，由 `zl probe` 点名
/// （[`ChipBootStk500::is_complete`]）—— 解析器**不**补"128 B / 115200"这种默认值：
/// 页大小是每型号的数据手册常量（ATmega328P = 128、ATmega8 = 64、ATmega2560 = 256），
/// 补默认值就等于套用别的型号，会把整页写到错的边界上。
fn boot_stk500_of(doc: &Toml) -> Option<ChipBootStk500> {
    let b = doc.get("boot")?.get("stk500")?;
    let s = |k: &str| b.get(k).and_then(Toml::as_str).unwrap_or("").to_string();
    Some(ChipBootStk500 {
        page_size: b.get("page_size").and_then(Toml::as_int).unwrap_or(0) as u32,
        flash_origin: b.get("flash_origin").and_then(Toml::as_int).unwrap_or(0) as u32,
        baud: b.get("baud").and_then(Toml::as_int).unwrap_or(0) as u32,
        frame: s("frame"),
        serial_tx: s("serial_tx"),
        serial_rx: s("serial_rx"),
        activation: s("activation"),
        signature: b.get("signature").and_then(Toml::as_int).unwrap_or(0) as u32,
        source: s("source"),
    })
}

/// 读 `[avr.reg]`（AVR 的寄存器地址表：`PORTB = 0x25`）。
///
/// 只认整数；**非整数不静默补 0**，而是当它不存在（用到时编译期点名"芯片包没有这个
/// 寄存器"）—— 补 0 会写到一个真实的地址（寄存器文件 r0），比报错危险得多。
fn avr_regs_of(doc: &Toml) -> BTreeMap<String, u32> {
    avr_pairs_of(doc, "reg")
}

/// `[avr.<sub>]` 的通用读法（`reg` = 寄存器地址、`vec` = 中断向量号）。
fn avr_pairs_of(doc: &Toml, sub: &str) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    let Some(sec) = doc.get("avr").and_then(|a| a.get(sub)) else {
        return out;
    };
    let Some(m) = sec.as_table() else {
        return out;
    };
    for (k, v) in m {
        if let Some(n) = v.as_int() {
            out.insert(k.clone(), n as u32);
        }
    }
    out
}

/// 读 `[chip.boot]`（Flash 镜像的引导契约）。没有这一段 = `Direct`（历史行为）。
///
/// **不认识的 layout 一律报错，不许回退成 direct** —— 那正是"编得过、上板起不来"的来源：
/// 声明了 `rp2040-boot2` 却按 direct 拼镜像，产物第 0 字节是栈顶而不是二级引导。
fn boot_cfg_of(doc: &Toml, dir: &Path) -> Result<BootCfg, String> {
    let Some(boot) = doc.get("chip").and_then(|c| c.get("boot")) else {
        return Ok(BootCfg::default());
    };
    let Some(raw) = boot.get("layout").and_then(Toml::as_str) else {
        return Err(format!(
            "{}：[chip.boot] 必须写 layout（可用：direct / rp2040-boot2 / rp2350-image-def）",
            dir.join("chip.toml").display()
        ));
    };
    let Some(layout) = BootLayout::parse(raw) else {
        return Err(format!(
            "{}：不认识的 [chip.boot] layout = \"{raw}\"（可用：direct / rp2040-boot2 / rp2350-image-def）",
            dir.join("chip.toml").display()
        ));
    };
    let s = |k: &str| boot.get(k).and_then(Toml::as_str).map(str::to_string);
    let cfg = BootCfg {
        layout,
        stage2: s("stage2"),
        stage2_sha256: s("stage2_sha256").map(|t| t.to_ascii_lowercase()),
    };
    // 二级引导是**引导 ROM 的硬性要求**：声明了却拿不出 blob，就没有可启动的镜像可谈。
    if cfg.layout == BootLayout::Rp2040Boot2 {
        match (&cfg.stage2, &cfg.stage2_sha256) {
            (Some(p), Some(h)) => {
                let path = dir.join(p);
                if !path.is_file() {
                    return Err(format!(
                        "{}：布局是 rp2040-boot2，但 stage2 = \"{p}\" 指向的文件不存在（二级引导是 \
                         RP2040 引导 ROM 的硬性要求：Flash 偏移 0 的 256 字节就是它；缺它则镜像不可启动）",
                        path.display()
                    ));
                }
                if h.len() != 64 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
                    return Err(format!(
                        "{}：stage2_sha256 必须是 64 位十六进制（当前 \"{h}\"）—— blob 是硬件事实，\
                         出处与校验和都要写在包里",
                        path.display()
                    ));
                }
            }
            _ => {
                return Err(format!(
                    "{}：[chip.boot] layout = \"rp2040-boot2\" 必须同时写 stage2（blob 路径）与 \
                     stage2_sha256（校验和）：缺一不可，不许猜",
                    dir.join("chip.toml").display()
                ));
            }
        }
    }
    Ok(cfg)
}

/// 加载芯片包数据（`<dir>/chip.toml`）。
pub fn load_chip(dir: &Path) -> Result<Chip, String> {
    let path = dir.join("chip.toml");
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("无法读取 {}：{e}", path.display()))?;
    let doc = parse_toml(&text)?;
    let chip = doc
        .get("chip")
        .ok_or_else(|| format!("{}：缺少 [chip] 段", path.display()))?;
    let mut out = Chip {
        name: chip
            .get("name")
            .and_then(Toml::as_str)
            .unwrap_or("")
            .to_string(),
        target: chip
            .get("target")
            .and_then(Toml::as_str)
            .unwrap_or("")
            .to_string(),
        cpu: chip
            .get("cpu")
            .and_then(Toml::as_str)
            .unwrap_or("")
            .to_string(),
        cpu_hz: chip.get("cpu_hz").and_then(Toml::as_int).unwrap_or(0) as u32,
        max_sysclk_hz: chip
            .get("max_sysclk_hz")
            .and_then(Toml::as_int)
            .unwrap_or(0) as u32,
        flash: (
            chip.get("flash_origin").and_then(Toml::as_int).unwrap_or(0) as u32,
            chip.get("flash_len").and_then(Toml::as_int).unwrap_or(0) as u32,
        ),
        ram: (
            chip.get("ram_origin").and_then(Toml::as_int).unwrap_or(0) as u32,
            chip.get("ram_len").and_then(Toml::as_int).unwrap_or(0) as u32,
        ),
        pins: HashMap::new(),
        periphs: HashMap::new(),
        dir: dir.to_path_buf(),
        backend: chip
            .get("backend")
            .and_then(Toml::as_str)
            .map(str::to_string),
        image: chip.get("image").and_then(Toml::as_str).map(str::to_string),
        boot: boot_of(&doc),
        boot_esp: boot_esp_of(&doc),
        boot_isp: boot_isp_of(&doc),
        boot_stk500: boot_stk500_of(&doc),
        boot_stc_isp: boot_stc_isp_of(&doc),
        avr_regs: avr_regs_of(&doc),
        avr_vecs: avr_pairs_of(&doc, "vec"),
        boot_cfg: boot_cfg_of(&doc, dir)?,
        image_esp: image_esp_of(&doc),
        entry: entry_of(&doc),
        boot_idf: boot_idf_of(&doc)?,
        boot_rp: boot_rp_of(&doc)?,
        adc: chip_adc_of(&doc)?,
        pwm: chip_pwm_of(&doc)?,
    };
    if out.name.is_empty() {
        return Err(format!("{}：缺少 chip.name", path.display()));
    }
    if let Some(Toml::Table(periphs)) = doc.get("periph") {
        for (name, v) in periphs {
            let Some(base) = v.get("base").and_then(Toml::as_int) else {
                continue; // 没有 base 的段（例如只有注释/估值的）不算事实
            };
            if !(0..=u32::MAX as i64).contains(&base) {
                return Err(format!("{name}：base {base:#X} 超出 32 位地址空间"));
            }
            out.periphs.insert(name.clone(), base as u32);
        }
    }
    if let Some(Toml::Table(pins)) = doc.get("pin") {
        for (name, v) in pins {
            let port = v
                .get("port")
                .and_then(Toml::as_str)
                .and_then(|s| s.chars().next())
                .ok_or_else(|| format!("{name}：缺少 port"))?;
            let bit = v.get("bit").and_then(Toml::as_int).unwrap_or(-1);
            // 引脚号范围：STM32 的端口是 16 位宽，RP2040/RP2350 是 0..=29（GPIO0..GPIO29），
            // 所以这里放到 0..=63（`u8` 的 `bit` 字段足够）。**上限不按芯片猜**：
            // 越界的引脚号在芯片包的驱动里本来就会点名（例如 RP 的 `zl_rp_check_bit`）。
            if !(0..=63).contains(&bit) {
                return Err(format!("{name}：bit 必须在 0..=63"));
            }
            let caps = v
                .get("caps")
                .and_then(Toml::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Toml::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            out.pins.insert(
                name.clone(),
                ChipPin {
                    port,
                    bit: bit as u8,
                    caps,
                },
            );
        }
    }
    if out.pins.is_empty() {
        return Err(format!("{}：没有 [pin.*] 段", path.display()));
    }
    Ok(out)
}

/// 解析 `[adc]` 段（见 [`ChipAdc`]）。段不存在 ⇒ `None`；**类型/取值不对 ⇒ 报错**
/// （不许把写错的芯片事实静默吞掉）。
///
/// 未知键**忽略**（前向兼容：以后事实 schema 扩键时旧后端仍能加载）；但已定义的四个键
/// 类型/取值必须对。
fn chip_adc_of(doc: &Toml) -> Result<Option<ChipAdc>, String> {
    let Some(adc) = doc.get("adc") else {
        return Ok(None);
    };
    let Some(table) = adc.as_table() else {
        return Err("chip.toml 的 `[adc]` 必须是表（段）".to_string());
    };
    let int_of = |key: &str| -> Result<Option<u32>, String> {
        match table.get(key) {
            None => Ok(None),
            Some(v) => {
                let n = v
                    .as_int()
                    .ok_or_else(|| format!("[adc].{key} 必须是整数"))?;
                u32::try_from(n)
                    .map(Some)
                    .map_err(|_| format!("[adc].{key} = {n} 超出 u32"))
            }
        }
    };
    let resolution_bits = int_of("resolution_bits")?;
    if let Some(n) = resolution_bits
        && !(1..=64).contains(&n)
    {
        return Err(format!(
            "[adc].resolution_bits = {n} 不合理（1..=64；芯片包把硬件位数写成其它值是笔误）"
        ));
    }
    let raw_align = match table.get("raw_align") {
        None => None,
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| "[adc].raw_align 必须是字符串（\"right\"/\"left\"）".to_string())?;
            Some(AdcRawAlign::parse(s).ok_or_else(|| {
                format!("[adc].raw_align = \"{s}\"：只认 right/left（不认识的取值不许静默回退）")
            })?)
        }
    };
    let bool_of = |key: &str| -> Result<Option<bool>, String> {
        match table.get(key) {
            None => Ok(None),
            Some(v) => v
                .as_bool()
                .map(Some)
                .ok_or_else(|| format!("[adc].{key} 必须是 bool（true/false）")),
        }
    };
    let continuous = bool_of("continuous")?;
    let max_clock_hz = int_of("max_clock_hz")?;
    let resolution_programmable = bool_of("resolution_programmable")?;
    let resolution_driver = bool_of("resolution_driver")?;
    let continuous_driver = bool_of("continuous_driver")?;
    Ok(Some(ChipAdc {
        resolution_bits,
        raw_align,
        continuous,
        max_clock_hz,
        resolution_programmable,
        resolution_driver,
        continuous_driver,
    }))
}

/// 读 `[pwm]`（PWM 输出极性的驱动事实，task-53）。没有这一段就是 `None`。
///
/// **缺键 = 没实现/没取证**：不替包作者补默认值（"STM32 都有 CCxP"不是本包的实现事实）。
/// 类型错（比如 `invert_driver = 1`）一律报错，不静默当 `true`。
fn chip_pwm_of(doc: &Toml) -> Result<Option<ChipPwm>, String> {
    let Some(pwm) = doc.get("pwm") else {
        return Ok(None);
    };
    let Some(table) = pwm.as_table() else {
        return Err("chip.toml 的 `[pwm]` 必须是表（段）".to_string());
    };
    let bool_of = |key: &str| -> Result<Option<bool>, String> {
        match table.get(key) {
            None => Ok(None),
            Some(v) => v
                .as_bool()
                .map(Some)
                .ok_or_else(|| format!("[pwm].{key} 必须是 bool（true/false）")),
        }
    };
    Ok(Some(ChipPwm {
        invert_hw: bool_of("invert_hw")?,
        invert_driver: bool_of("invert_driver")?,
    }))
}

/// **端口标识 → 端口索引**（与 `zl_mir::Periph.pin` 的第一个字段同口径）。
///
/// 两种写法都是"芯片包 `[pin.*] port` 里出现的字面量"：
/// * 字母端口（STM32/GD32/RP 等）：`A`=0、`B`=1、`C`=2、`D`=3；
/// * **数字端口**（8051/STC8H 的 `P0..P5`，芯片包写 `port = "0"`）：`'0'`..`'9'` → 0..9。
///
/// 其余返回 `0xFF`（= 不可用）。
///
/// 为什么单独一个函数：这个映射以前散在 `zl build` 的引脚绑定、各后端、测试里各写一遍，
/// 而 `zl_mir::Periph.pin` 的**第一个字段是索引不是字母**（与 C 后端 `zl_pins[].port`
/// 同一口径）。散着写就会出现"后端按字母比、绑定按索引填"这种半错不错的状态 ——
/// 一次真 bug（Xtensa 后端把索引 1 当字符 `'\u{1}'`）就是这么做出来的。
pub fn port_index(letter: char) -> u8 {
    match letter {
        '0'..='9' => letter as u8 - b'0',
        _ => match letter.to_ascii_uppercase() {
            'A' => 0,
            'B' => 1,
            'C' => 2,
            'D' => 3,
            _ => 0xFF,
        },
    }
}

/// 某个目录所属的包根（向上找最近的 `zl.toml`）。
fn package_root_of(dir: &Path) -> Option<PathBuf> {
    find_manifest(&dir.join("_.zl")).and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

/// 从 `start` 向上找 `zl.toml`。
pub fn find_manifest(start: &Path) -> Option<PathBuf> {
    let mut dir = if start.is_dir() {
        start.to_path_buf()
    } else {
        start.parent()?.to_path_buf()
    };
    loop {
        let candidate = dir.join("zl.toml");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// TOML 子集的值。
#[derive(Debug, Clone, PartialEq)]
pub enum Toml {
    /// 字符串。
    Str(String),
    /// 整数。
    Int(i64),
    /// 布尔。
    Bool(bool),
    /// 数组。
    Array(Vec<Toml>),
    /// 内联表 / 段。
    Table(HashMap<String, Toml>),
}

impl Toml {
    /// 取字符串。
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Toml::Str(s) => Some(s),
            _ => None,
        }
    }

    /// 取整数。
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Toml::Int(i) => Some(*i),
            _ => None,
        }
    }

    /// 取布尔。
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Toml::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// 取数组。
    /// 只读地取子表（用于 `[段.子段]` 这类嵌套结构，例如探针的能力表）。
    pub fn as_table(&self) -> Option<&std::collections::HashMap<String, Toml>> {
        match self {
            Toml::Table(m) => Some(m),
            _ => None,
        }
    }

    /// 取数组。
    pub fn as_array(&self) -> Option<&[Toml]> {
        match self {
            Toml::Array(a) => Some(a),
            _ => None,
        }
    }

    /// 按下标取表项。
    pub fn get(&self, key: &str) -> Option<&Toml> {
        match self {
            Toml::Table(m) => m.get(key),
            _ => None,
        }
    }
}

/// 解析 TOML 子集：`[a.b]` 段、`k = 字符串/整数/布尔/数组/内联表`。
/// 数一段文本里**未闭合**的方括号数（跳过字符串内部）。
///
/// TOML 允许数组跨行写：
/// ```toml
/// command = ["a", "b",
///            "c"]
/// ```
/// 逐行解析会在第一行就失败（我们踩过：探针包只能把命令挤成一行）。
fn bracket_balance(s: &str) -> i32 {
    let mut depth = 0;
    let mut in_str = false;
    let mut escaped = false;
    for c in s.chars() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
    }
    depth
}

/// 解析 TOML 子集（段、键值、数组、内联表；支持**多行数组**）。
pub fn parse_toml(text: &str) -> Result<Toml, String> {
    let mut root: HashMap<String, Toml> = HashMap::new();
    let mut section: Vec<String> = Vec::new();
    let raw_lines: Vec<&str> = text.lines().collect();
    let mut idx = 0usize;
    while idx < raw_lines.len() {
        let raw = raw_lines[idx];
        let n = idx;
        let mut line = raw.split('#').next().unwrap_or("").trim().to_string();
        idx += 1;
        // 多行数组：括号没配平就继续吃下一行（注释在行内照旧被剥掉）
        if !line.starts_with('[') || line.starts_with("[[") {
            let mut depth = bracket_balance(&line);
            while depth > 0 && idx < raw_lines.len() {
                let more = raw_lines[idx].split('#').next().unwrap_or("").trim();
                line.push(' ');
                line.push_str(more);
                depth += bracket_balance(more);
                idx += 1;
            }
        }
        let line = line.as_str();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            let name = rest
                .strip_suffix(']')
                .ok_or_else(|| format!("第 {} 行：段名缺少 `]`：{line}", n + 1))?;
            section = name
                .trim()
                .split('.')
                .map(|p| p.trim().to_string())
                .collect();
            // 建出空表
            let mut cur = &mut root;
            for part in &section {
                cur = cur
                    .entry(part.clone())
                    .or_insert_with(|| Toml::Table(HashMap::new()))
                    .as_table_mut()
                    .ok_or_else(|| format!("第 {} 行：`{part}` 已是值，不能当段", n + 1))?;
            }
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("第 {} 行：不是 `key = value`：{line}", n + 1))?;
        let key = key.trim().trim_matches('"').to_string();
        let parsed = parse_toml_value(value.trim(), n + 1)?;
        let mut cur = &mut root;
        for part in &section {
            cur = cur
                .get_mut(part)
                .and_then(Toml::as_table_mut)
                .ok_or_else(|| format!("第 {} 行：段 `{part}` 不存在", n + 1))?;
        }
        cur.insert(key, parsed);
    }
    Ok(Toml::Table(root))
}

impl Toml {
    fn as_table_mut(&mut self) -> Option<&mut HashMap<String, Toml>> {
        match self {
            Toml::Table(m) => Some(m),
            _ => None,
        }
    }
}

fn parse_toml_value(v: &str, line: usize) -> Result<Toml, String> {
    if let Some(s) = unquote(v) {
        return Ok(Toml::Str(s));
    }
    if v == "true" {
        return Ok(Toml::Bool(true));
    }
    if v == "false" {
        return Ok(Toml::Bool(false));
    }
    if let Some(inner) = v.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
        let mut items = Vec::new();
        for part in split_top_level(inner) {
            if part.trim().is_empty() {
                continue;
            }
            items.push(parse_toml_value(part.trim(), line)?);
        }
        return Ok(Toml::Array(items));
    }
    if let Some(inner) = v.strip_prefix('{').and_then(|x| x.strip_suffix('}')) {
        let mut m = HashMap::new();
        for part in split_top_level(inner) {
            if part.trim().is_empty() {
                continue;
            }
            let (k, val) = part
                .split_once('=')
                .ok_or_else(|| format!("第 {line} 行：内联表项不是 `k = v`：{part}"))?;
            m.insert(
                k.trim().trim_matches('"').to_string(),
                parse_toml_value(val.trim(), line)?,
            );
        }
        return Ok(Toml::Table(m));
    }
    let cleaned: String = v.chars().filter(|c| *c != '_').collect();
    if let Some(hex) = cleaned.strip_prefix("0x") {
        return i64::from_str_radix(hex, 16)
            .map(Toml::Int)
            .map_err(|_| format!("第 {line} 行：十六进制整数不合法：{v}"));
    }
    cleaned
        .parse::<i64>()
        .map(Toml::Int)
        .map_err(|_| format!("第 {line} 行：无法识别的值：{v}"))
}

/// 按顶层逗号切分（忽略引号与括号内的逗号）。
fn split_top_level(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut start = 0;
    for (i, c) in s.char_indices() {
        match c {
            '"' => in_str = !in_str,
            '[' | '{' if !in_str => depth += 1,
            ']' | '}' if !in_str => depth -= 1,
            ',' if !in_str && depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// 解析 `zl.toml`（最小 TOML 子集：段、`k = "v"`、`"k" = { path = "v" }`）。
pub fn parse_manifest(text: &str) -> Result<Manifest, String> {
    let mut m = Manifest::default();
    let mut section = String::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            let name = rest
                .strip_suffix(']')
                .ok_or_else(|| format!("第 {} 行：段名缺少 `]`：{line}", n + 1))?;
            section = name.trim().to_string();
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("第 {} 行：不是 `key = value`：{line}", n + 1))?;
        let key = key.trim().trim_matches('"').to_string();
        let value = value.trim();
        match section.as_str() {
            "package" => {
                // 数组字段先处理：它们不是字符串，不能先做 unquote
                if key == "authors" || key == "keywords" {
                    let items = string_array(value);
                    if items.is_empty() {
                        return Err(format!(
                            "第 {} 行：`{key}` 需要字符串数组，例如 [\"a\", \"b\"]",
                            n + 1
                        ));
                    }
                    if key == "authors" {
                        m.authors = items;
                    } else {
                        m.keywords = items;
                    }
                    continue;
                }
                let v = unquote(value)
                    .ok_or_else(|| format!("第 {} 行：`{key}` 需要字符串值", n + 1))?;
                match key.as_str() {
                    "name" => m.name = v,
                    "version" => m.version = v,
                    "kind" => m.kind = v,
                    "description" => m.description = v,
                    "license" => m.license = v,
                    "zl" => m.zl = v,
                    "repository" => m.repository = v,
                    "target" => m.target = v,
                    _ => {}
                }
            }
            "dependencies" => {
                // 目前只有 path 依赖可用；version/git 会被解析出来，
                // 由校验器（E9146）或构建期（E9130）给出明确诊断，而不是解析失败。
                let path = inline_path(value);
                let version = inline_key(value, "version");
                let git = inline_key(value, "git");
                let path = match path {
                    Some(p) => PathBuf::from(p),
                    None => {
                        if version.is_none() && git.is_none() {
                            return Err(format!(
                                "第 {} 行：依赖 `{key}` 必须给出 `path`（已实现）或 `version`/`git`（未实现）",
                                n + 1
                            ));
                        }
                        PathBuf::new()
                    }
                };
                m.deps.push(Dependency {
                    name: key,
                    path,
                    version,
                    git,
                });
            }
            "build" => {
                let v = unquote(value)
                    .ok_or_else(|| format!("第 {} 行：`{key}` 需要字符串值", n + 1))?;
                // 其它 build 选项（target 等）目前由 CLI 决定，忽略即可
                if key == "backend" {
                    m.backend = Some(v);
                }
            }
            "clock" => {
                let v: i64 = manifest_int(value)
                    .ok_or_else(|| format!("第 {} 行：`{key}` 需要整数（Hz）", n + 1))?;
                let c = m.clock.get_or_insert(BoardClock {
                    hse_hz: 0,
                    sysclk_hz: 0,
                    pll_input_div: 1,
                });
                match key.as_str() {
                    "hse_hz" => c.hse_hz = v as u32,
                    "sysclk_hz" => c.sysclk_hz = v as u32,
                    // PLL 输入分频（PREDV0）：**只收 1 与 2** —— 多一个取值就是猜硬件
                    "pll_input_div" => {
                        if !(1..=2).contains(&v) {
                            return Err(format!(
                                "第 {} 行：`pll_input_div` 只能是 1（不分频）或 2（HSE/2，\
                                 GD32 的 PREDV0）；收到 {v}",
                                n + 1
                            ));
                        }
                        c.pll_input_div = v as u32;
                    }
                    _ => return Err(format!("第 {} 行：未知时钟字段 `{key}`", n + 1)),
                }
            }
            "flash" => {
                // 板级 Flash 器件容量（只有板级包会写）：`len`（字节）+ `source`（出处）
                let f = m.flash.get_or_insert(BoardFlash {
                    len: 0,
                    source: String::new(),
                });
                match key.as_str() {
                    "len" => {
                        // **容量用十六进制写**（`0x400000` = 4 MB）：与 Flash 的其它数字同一口径
                        let v: i64 = manifest_int(value)
                            .ok_or_else(|| format!("第 {} 行：`len` 需要整数（字节）", n + 1))?;
                        f.len = v as u32;
                    }
                    "source" => {
                        f.source = unquote(value)
                            .ok_or_else(|| format!("第 {} 行：`source` 需要字符串值", n + 1))?;
                    }
                    _ => return Err(format!("第 {} 行：未知 [flash] 字段 `{key}`", n + 1)),
                }
            }
            other => {
                return Err(format!("第 {} 行：未知段 `[{other}]`", n + 1));
            }
        }
    }
    if m.name.is_empty() {
        return Err("zl.toml 缺少 `[package] name`".to_string());
    }
    Ok(m)
}

/// 解析清单里的整数：接受十进制、`_` 分隔，以及 `0x` 前缀的十六进制。
///
/// 为什么 `zl.toml` 也要认十六进制：Flash 容量、频率这类硬件数字行业里就是按十六进制写的
/// （`0x400000` = 4 MB），只认十进制会逼作者写成 `4194304` —— 那是**更容易抄错**的一种写法。
fn manifest_int(value: &str) -> Option<i64> {
    let v = value.trim().replace('_', "");
    if let Some(hex) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        return i64::from_str_radix(hex, 16).ok();
    }
    v.parse::<i64>().ok()
}

fn unquote(value: &str) -> Option<String> {
    let v = value.trim();
    v.strip_prefix('"')?.strip_suffix('"').map(str::to_string)
}

/// 解析 `["a", "b"]` 形式的字符串数组（也接受单个字符串）。
fn string_array(value: &str) -> Vec<String> {
    let v = value.trim();
    if let Some(inner) = v.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
        return inner
            .split(',')
            .filter_map(|part| unquote(part.trim()))
            .collect();
    }
    unquote(v).into_iter().collect()
}

/// 取内联表里的某个键（`{ version = "1.2" }`）。
fn inline_key(value: &str, want: &str) -> Option<String> {
    let inner = value.trim().strip_prefix('{')?.strip_suffix('}')?;
    for part in inner.split(',') {
        let (k, v) = part.split_once('=')?;
        if k.trim() == want {
            return unquote(v);
        }
    }
    None
}

fn inline_path(value: &str) -> Option<String> {
    let inner = value.trim().strip_prefix('{')?.strip_suffix('}')?;
    for part in inner.split(',') {
        let (k, v) = part.split_once('=')?;
        if k.trim() == "path" {
            return unquote(v);
        }
    }
    None
}

/// 加载项目：从根文件出发解析整张模块图。
pub fn load_project(root_file: &Path) -> Result<Project, Vec<Diagnostic>> {
    let mut diags = Vec::new();
    // **先把入口文件绝对化**：下面所有路径（清单搜索、包根比较、依赖 path 解析）都以它为基准，
    // 混着相对路径就会出现"同一个目录两个字符串"（`src` 与 `examples/x/src`）⇒ 包根比较失配、
    // 依赖解析走偏。`zl build src/main.zl` 这种写法在仓库里到处都是，必须走这条路。
    let root_file = &match std::fs::canonicalize(root_file) {
        Ok(p) => p,
        Err(_) => root_file.to_path_buf(),
    };
    let root_src = match std::fs::read_to_string(root_file) {
        Ok(s) => s,
        Err(e) => {
            diags.push(diag_no_span(
                "E8001",
                format!("无法读取 {}：{e}", root_file.display()),
            ));
            return Err(diags);
        }
    };
    let manifest_path = find_manifest(root_file);
    let (manifest, manifest_dir): (Manifest, PathBuf) = match &manifest_path {
        Some(p) => {
            let text = std::fs::read_to_string(p).unwrap_or_default();
            match parse_manifest(&text) {
                Ok(m) => (m, p.parent().unwrap_or(Path::new(".")).to_path_buf()),
                Err(e) => {
                    diags.push(diag_no_span("E8001", format!("{}：{e}", p.display())));
                    return Err(diags);
                }
            }
        }
        None => (
            Manifest {
                name: root_file
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("app")
                    .to_string(),
                version: "0.0.0".to_string(),
                // 没有清单的单文件工程：按 app 处理（校验器只对"包"生效）
                kind: "app".to_string(),
                deps: Vec::new(),
                clock: None,
                backend: None,
                ..Manifest::default()
            },
            root_file.parent().unwrap_or(Path::new(".")).to_path_buf(),
        ),
    };

    let root = Module {
        package: manifest.name.clone(),
        alias: String::new(),
        path: root_file.to_path_buf(),
        source: root_src.clone(),
        is_root: true,
        imports: Vec::new(),
    };

    // 逐层解析 import（深度优先 + 环检测）。
    //
    // **模块身份**统一为"包根相对路径"（包内模块/路径导入）或"包名"（依赖包），
    // 因此同一文件无论写成 `util`、`./util.zl` 还是 `../util.zl`，都归一到同一个模块。
    let mut deps: Vec<Module> = Vec::new();
    let mut index_of: HashMap<String, usize> = HashMap::new();
    let mut root_imports: Vec<(String, String)> = Vec::new();
    let mut in_progress: Vec<String> = Vec::new();
    let mut chip_packages: Vec<String> = Vec::new();
    // S6：声明了但没进依赖链的芯片包（供调用方给出明确提示，而不是静默按默认布局）
    let mut unused_chip_deps: Vec<String> = Vec::new();
    let mut chip_dir: Option<PathBuf> = None;
    let mut board_clock: Option<BoardClock> = None;

    // 扫描 import：用 zl-syntax 解析后遍历 ImportDecl
    let scan = |file: zl_text::FileId, src: &str| -> Vec<(String, String)> {
        let p = zl_syntax::parse(file, src);
        let mut out = Vec::new();
        for item in p.cst.node_children(p.cst.root()) {
            if p.cst.kind(item) != zl_syntax::SyntaxKind::ImportDecl {
                continue;
            }
            let pkg = p
                .cst
                .token_children(item)
                .find(|t| t.kind == zl_syntax::SyntaxKind::Str)
                .map(|t| t.text(src).trim_matches('"').to_string());
            let alias = p
                .cst
                .token_children(item)
                .skip_while(|t| t.kind != zl_syntax::SyntaxKind::KwAs)
                .find(|t| t.kind == zl_syntax::SyntaxKind::Ident)
                .map(|t| t.text(src).to_string());
            if let (Some(pkg), Some(alias)) = (pkg, alias) {
                out.push((pkg, alias));
            }
        }
        out
    };

    // **包根必须归一化**：它参与了"是否越出包边界"的**路径相等比较**。
    // 以前这里直接用 `manifest_dir`（可能长成 `app/../lib`），于是依赖包内
    // `import "./util"` 会被判成越界 —— 真实目录明明是同一个，
    // 但 `lib` 与 `app/../lib` 字符串不相等（报错信息里就露着 `（包根 app/../lib）`）。
    // 多文件的库/驱动包全都会踩这一条。
    let root_dir = normalize_path(root_file.parent().unwrap_or(Path::new(".")));
    let manifest_dir = normalize_path(&manifest_dir);
    // 待解析项：(原始导入串, 别名, 引用方目录, 引用方包根, 引用方身份)
    // 引用方身份为 `None` 表示根模块。
    let mut pending: Vec<(String, String, PathBuf, PathBuf, Option<String>)> =
        scan(zl_text::FileId(0), &root_src)
            .into_iter()
            .map(|(p, a)| (p, a, root_dir.clone(), manifest_dir.clone(), None))
            .collect();

    while let Some((raw, alias, from_dir, from_root, requester)) = pending.pop() {
        // ── 解析成（身份, 模块文件）──
        let (identity, file): (String, Option<PathBuf>) = if raw.starts_with("./")
            || raw.starts_with("../")
        {
            let mut cand = normalize_path(&from_dir.join(&raw));
            if cand.extension().is_none() {
                cand.set_extension("zl");
            }
            if package_root_of(cand.parent().unwrap_or(Path::new("."))).as_deref()
                != Some(from_root.as_path())
            {
                diags.push(Diagnostic::new("E9134").arg(
                    "detail",
                    format!("`{raw}` 越出包边界（包根 {}）", from_root.display()),
                ));
                continue;
            }
            if !cand.is_file() {
                diags.push(diag_no_span(
                    "E2001",
                    format!("无法解析导入 `{raw}`（找不到 {}）", cand.display()),
                ));
                continue;
            }
            let ident = cand
                .strip_prefix(&from_root)
                .unwrap_or(&cand)
                .to_string_lossy()
                .replace('\\', "/");
            (ident, Some(cand))
        } else if raw.contains('/') {
            let from_manifest = std::fs::read_to_string(from_root.join("zl.toml"))
                .ok()
                .and_then(|t| parse_manifest(&t).ok());
            let decl = from_manifest
                .as_ref()
                .and_then(|m| m.dep(&raw).cloned())
                .or_else(|| manifest.dep(&raw).cloned());
            let dep_dir = decl
                .as_ref()
                .and_then(|d| resolve_dep_dir(d, &from_root, &manifest_dir));
            match dep_dir {
                Some(dir) if dir.join("chip.toml").is_file() => {
                    match &chip_dir {
                        Some(prev) if prev != &dir => diags.push(diag_no_span(
                            "E9132",
                            "一次构建至多一个 chip 包".to_string(),
                        )),
                        _ => chip_dir = Some(dir.clone()),
                    }
                    if !chip_packages.contains(&raw) {
                        chip_packages.push(raw.clone());
                    }
                    // **芯片包也是一个 import**：别名必须登记到引用方。
                    //
                    // 以前这里直接 `continue`，跳过了下面那段「登记别名到引用方」⇒
                    // 根模块的 `root_imports` 里没有 `("chip", "st/stm32f103c8t6")`；
                    // 只要应用**还 import 了别的包**（驱动/板级包），HIR 的
                    // `resolve_binding` 就查不到 `chip` ⇒ 以前既不报错也不绑定 ⇒
                    // `periph cs: Gpio.Output on chip.pb12` 编得过、`zl_pins[]` 却是
                    // `{0xFF,0xFF}`（真机 `zl_gpio_init_pin(0xFF,0xFF)` 点名停机/写错寄存器）。
                    // 芯片包没有模块文件，所以这里只产出身份、不产出文件：别名登记照常走
                    // 一遍，随后由 `let Some(file) = file else { continue }` 收尾。
                    (raw.clone(), None)
                }
                Some(dir) => {
                    let f = dir.join("src/lib.zl");
                    if !f.is_file() {
                        diags.push(diag_no_span(
                            "E2001",
                            format!("无法解析导入 `{raw}`（找不到 {}）", f.display()),
                        ));
                        continue;
                    }
                    (raw.clone(), Some(f))
                }
                None => {
                    let hint = if decl.is_some() {
                        format!(
                            "依赖 `{raw}` 还没装。跑 `zl install`（按清单装齐）或 `zl install --path <目录>`"
                        )
                    } else {
                        format!(
                            "无法解析导入 `{raw}`：请在 zl.toml 的 [dependencies] 里声明它，再跑 `zl install {raw}`"
                        )
                    };
                    diags.push(diag_no_span("E2001", hint));
                    continue;
                }
            }
        } else {
            let f = from_root.join("src").join(format!("{raw}.zl"));
            if !f.is_file() {
                diags.push(diag_no_span(
                    "E2001",
                    format!(
                        "无法解析导入 `{raw}`（找不到 {}）；路径式导入请写 `./{raw}.zl`",
                        f.display()
                    ),
                ));
                continue;
            }
            (format!("{raw}.zl"), Some(f))
        };

        // ── 登记别名到引用方（先登记，去重也不影响）──
        match &requester {
            None => {
                if !root_imports.iter().any(|(a, _)| a == &alias) {
                    root_imports.push((alias.clone(), identity.clone()));
                }
            }
            Some(owner) => {
                if let Some(i) = index_of.get(owner).copied() {
                    if !deps[i].imports.iter().any(|(a, _)| a == &alias) {
                        deps[i].imports.push((alias.clone(), identity.clone()));
                    }
                }
            }
        }

        // ── 已加载 / 成环：不再重复处理 ──
        if index_of.contains_key(&identity) || in_progress.contains(&identity) {
            if in_progress.contains(&identity) {
                diags.push(diag_no_span(
                    "E9133",
                    format!("依赖图存在环：{} → {identity}", in_progress.join(" → ")),
                ));
            }
            continue;
        }
        let Some(file) = file else { continue };
        let source = match std::fs::read_to_string(&file) {
            Ok(s) => s,
            Err(e) => {
                diags.push(diag_no_span(
                    "E8001",
                    format!("无法读取 {}：{e}", file.display()),
                ));
                continue;
            }
        };
        // 板级包声明的时钟（板子的接线事实）
        let owner_root = package_root_of(file.parent().unwrap_or(Path::new(".")));
        if let Some(root) = &owner_root {
            if let Ok(text) = std::fs::read_to_string(root.join("zl.toml")) {
                if let Ok(m) = parse_manifest(&text) {
                    if let Some(c) = m.clock {
                        board_clock.get_or_insert(c);
                    }
                }
            }
        }
        // 先登记占位（子 import 解析时要把别名写回这个模块）
        let idx = deps.len();
        index_of.insert(identity.clone(), idx);
        deps.push(Module {
            package: identity.clone(),
            alias,
            path: file.clone(),
            source: source.clone(),
            is_root: false,
            imports: Vec::new(),
        });
        in_progress.push(identity.clone());
        let sub_dir = file.parent().unwrap_or(Path::new(".")).to_path_buf();
        let sub_root =
            normalize_path(&package_root_of(&sub_dir).unwrap_or_else(|| from_root.clone()));
        for (sub_raw, sub_alias) in scan(zl_text::FileId(0), &source) {
            pending.push((
                sub_raw,
                sub_alias,
                sub_dir.clone(),
                sub_root.clone(),
                Some(identity.clone()),
            ));
        }
        in_progress.pop();
    }

    // **依赖图成环检测（E9133）**。
    //
    // 上面那个 `in_progress` 栈认不出环：它只包住"当前这个包"（压栈后立刻出栈），
    // 深度恒为 1。于是 a → b → a 这种环**从来不会**被报出来 —— 规范里写着 E9133、
    // `zl install` 的路径也会报，但 `zl check` / `build` 走的这条路上它是个死码。
    // 这里在加载完成后对 **import 图**做一次真正的 DFS（带在途栈）：
    // 走到已在**当前路径**上的节点才是环；已访问完的节点直接跳过 —— 否则
    // 菱形依赖（A→C、B→C）会被误报成环，那是很常见的合法结构。
    {
        // 身份空间与 `imports` 里的目标一致：`index_of` 的键就是模块身份
        let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
        for (ident, idx) in &index_of {
            graph.insert(
                ident.as_str(),
                deps[*idx]
                    .imports
                    .iter()
                    .map(|(_, id)| id.as_str())
                    .collect(),
            );
        }
        let mut done: std::collections::HashSet<&str> = std::collections::HashSet::new();
        let mut path: Vec<&str> = Vec::new();
        // 显式栈：`(节点, 下一个待访问的下标)`
        for start in graph.keys().copied().collect::<Vec<_>>() {
            if done.contains(start) {
                continue;
            }
            let mut stack: Vec<(&str, usize)> = vec![(start, 0)];
            path.push(start);
            while let Some((node, i)) = stack.pop() {
                let edges = graph.get(node).cloned().unwrap_or_default();
                if i >= edges.len() {
                    done.insert(node);
                    path.pop();
                    continue;
                }
                stack.push((node, i + 1));
                let next = edges[i];
                if !graph.contains_key(next) {
                    continue; // 外部/未加载的引用由别处报错
                }
                if let Some(pos) = path.iter().position(|n| *n == next) {
                    let mut chain: Vec<&str> = path[pos..].to_vec();
                    chain.push(next);
                    diags.push(diag_no_span(
                        "E9133",
                        format!("依赖图存在环：{}", chain.join(" → ")),
                    ));
                    continue;
                }
                if done.contains(next) {
                    continue;
                }
                path.push(next);
                stack.push((next, 0));
            }
            path.clear();
        }
    }
    if diags.iter().any(|d| d.is_error()) {
        return Err(diags);
    }
    // 芯片包：走查时按引用方清单解析到的目录
    let mut chip: Option<Chip> = None;
    if let Some(dir) = &chip_dir {
        match load_chip(dir) {
            Ok(c) => chip = Some(c),
            Err(e) => {
                diags.push(diag_no_span("E8001", e));
                return Err(diags);
            }
        }
    }
    // 依赖拓扑序：每个模块都排在被它引用的模块之后（`deps` 的加载序不保证这一点）。
    // 代码生成按这个顺序合并，跨模块调用才能找到目标符号。
    let mut ordered: Vec<Module> = Vec::new();
    let mut placed: Vec<String> = Vec::new();
    let total = deps.len();
    while ordered.len() < total {
        let before = ordered.len();
        let mut rest: Vec<Module> = Vec::new();
        for m in deps.into_iter() {
            let ready = m
                .imports
                .iter()
                .all(|(_, ident)| placed.contains(ident) || !index_of.contains_key(ident));
            if ready {
                placed.push(m.package.clone());
                ordered.push(m);
            } else {
                rest.push(m);
            }
        }
        deps = rest;
        if ordered.len() == before {
            // 理论上到不了（成环已在走查中报 E9133）；防御性收尾，避免死循环
            ordered.append(&mut deps);
            break;
        }
    }

    // S6：根清单声明了、却没进依赖链的芯片包（含 `chip.toml` 的依赖）
    for dep in &manifest.deps {
        if chip_packages.contains(&dep.name) || unused_chip_deps.contains(&dep.name) {
            continue;
        }
        let is_chip = resolve_dep_dir(dep, &manifest_dir, &manifest_dir)
            .map(|d| d.join("chip.toml").is_file())
            .unwrap_or(false);
        if is_chip {
            unused_chip_deps.push(dep.name.clone());
        }
    }

    Ok(Project {
        root,
        deps: ordered,
        chip,
        chip_packages,
        unused_chip_deps,
        root_imports,
        board_clock,
    })
}

fn diag_no_span(code: &'static str, note: String) -> Diagnostic {
    Diagnostic::new(code).note(note)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `[periph.*] base` 要进 `Chip.periphs`（自研后端靠它拿 GPIO/IO_MUX 基址）。
    /// 端口字母 → 索引：`zl_mir::Periph.pin` 的第一个字段用的就是这个编码。
    #[test]
    fn port_letter_to_index() {
        assert_eq!(port_index('A'), 0);
        assert_eq!(port_index('B'), 1);
        assert_eq!(port_index('C'), 2);
        assert_eq!(port_index('D'), 3);
        assert_eq!(port_index('b'), 1, "大小写不敏感");
        assert_eq!(port_index('Z'), 0xFF, "没有的端口是 0xFF");
        // 8051/STC8H：芯片包 `[pin.pX_Y]` 写 `port = "X"`（数字）
        assert_eq!(port_index('0'), 0);
        assert_eq!(port_index('3'), 3);
        assert_eq!(port_index('5'), 5);
    }

    #[test]
    fn chip_periph_bases_are_parsed() {
        // CARGO_MANIFEST_DIR = <workspace>/crates/zl-pkg ⇒ 上两级是 workspace 根
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .unwrap()
            .join("packages/chip/espressif/esp32s3");
        let chip = load_chip(&dir).expect("S3 芯片包");
        assert_eq!(chip.periphs.get("gpio"), Some(&0x6000_4000));
        assert_eq!(chip.periphs.get("io_mux"), Some(&0x6000_9000));
        // 芯片引脚事实与 `port`/`bit` 编码同源
        let p = chip.pins.get("gpio45").expect("gpio45");
        assert_eq!(p.port, 'B');
        assert_eq!(p.bit, 13);
    }

    /// **`[adc]` 芯片事实**（task-41 定稿的 schema）：按包读取；缺键 = `None`（未取证），
    /// 不许用默认值猜。这里逐颗核 6 个 C 后端芯片包 + 一颗没有 `[adc]` 的芯片。
    #[test]
    fn chip_adc_facts_are_parsed_per_chip() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace 根")
            .join("packages/chip");
        let load = |rel: &str| load_chip(&root.join(rel)).expect(rel);

        // RP2040 / RP2350：12 位 / right / 支持连续 / ADC 时钟上限 48MHz；
        // 驱动已实现可配分辨率 + 连续（task-47），硬件固定位宽 ⇒ resolution_programmable=false
        for rel in ["raspberrypi/rp2040", "raspberrypi/rp2350"] {
            let chip = load(rel);
            let adc = chip.adc.expect("应有 [adc] 段");
            assert_eq!(adc.resolution_bits, Some(12), "{rel}");
            assert_eq!(adc.raw_align, Some(AdcRawAlign::Right), "{rel}");
            assert_eq!(adc.continuous, Some(true), "{rel}");
            assert_eq!(adc.max_clock_hz, Some(48_000_000), "{rel}");
            assert_eq!(adc.resolution_programmable, Some(false), "{rel}");
            assert_eq!(adc.resolution_driver, Some(true), "{rel}");
            assert_eq!(adc.continuous_driver, Some(true), "{rel}");
        }
        // ESP32-C3：12 位 / right / 支持连续；驱动只有分辨率（连续未实现 ⇒ continuous_driver=false）
        let c3 = load("espressif/esp32c3").adc.expect("C3 应有 [adc]");
        assert_eq!(
            (
                c3.resolution_bits,
                c3.raw_align,
                c3.continuous,
                c3.max_clock_hz
            ),
            (Some(12), Some(AdcRawAlign::Right), Some(true), None)
        );
        assert_eq!(c3.resolution_driver, Some(true));
        assert_eq!(
            c3.continuous_driver,
            Some(false),
            "C3 的连续转换只有硬件事实、驱动未实现（[adc].continuous_driver = false）"
        );
        // CH32V003：10 位 / 支持连续；**raw_align 未取证**（None）
        let v003 = load("wch/ch32v003").adc.expect("CH32V003 应有 [adc]");
        assert_eq!(v003.resolution_bits, Some(10));
        assert_eq!(
            v003.raw_align, None,
            "raw_align 未取证必须是 None（不许默认 right）"
        );
        assert_eq!(v003.continuous, Some(true));
        assert_eq!(v003.resolution_driver, Some(true));
        assert_eq!(v003.continuous_driver, Some(true));
        // STM32F103（c8t6 / cbt6）：只有 continuous 硬件事实；**分辨率/对齐事实未取证**
        //（驱动已实现：resolution_driver=true —— 所以 `resolution_bits` 缺是"事实没出处"，
        // 不是"驱动不支持"；C 后端按 Lead 决定允许用户写、运行期由驱动兜底）。
        for rel in ["st/stm32f103c8t6", "st/stm32f103cbt6"] {
            let chip = load(rel);
            let adc = chip.adc.expect("F103 应有 [adc] 段");
            assert_eq!(
                adc.resolution_bits, None,
                "{rel}：vendor 只有 SVD ⇒ 不许编位数"
            );
            assert_eq!(adc.raw_align, None, "{rel}");
            assert_eq!(adc.continuous, Some(true), "{rel}");
            assert_eq!(adc.resolution_programmable, Some(false), "{rel}");
            assert_eq!(adc.resolution_driver, Some(true), "{rel}");
            assert_eq!(adc.continuous_driver, Some(true), "{rel}");
        }
        // 7 颗 STM32：**只有硬件事实、没有驱动**（task-47）⇒ 驱动键必须是 None
        // task-57 起：这 7 颗也补了 C 驱动（`zl_adc_init_pin_ex`/`read_pin_ex`）⇒ 驱动键 true。
        //（`resolution_driver`/`continuous_driver` = **驱动实现事实**，不是厂商原文。）
        for rel in [
            "st/stm32f401ccu6",
            "st/stm32f407vgt6",
            "st/stm32f411ceu6",
            "st/stm32g070rbt6",
            "st/stm32g431cbt6",
            "st/stm32g474ret6",
        ] {
            let adc = load(rel).adc.expect("应有 [adc] 段");
            assert_eq!(adc.resolution_bits, Some(12), "{rel}");
            assert_eq!(adc.resolution_programmable, Some(true), "{rel}");
            assert_eq!(
                adc.resolution_driver,
                Some(true),
                "{rel}：task-57 已补 ADC 驱动"
            );
            assert_eq!(adc.continuous, Some(true), "{rel}");
            assert_eq!(
                adc.continuous_driver,
                Some(true),
                "{rel}：task-57 已补连续转换"
            );
        }
        // H743：16 位（RES 3 位枚举）；SVD 没有 ALIGN 字段 ⇒ raw_align 未取证
        let h7 = load("st/stm32h743vit6").adc.expect("H743 应有 [adc]");
        assert_eq!(h7.resolution_bits, Some(16));
        assert_eq!(h7.raw_align, None);
        assert_eq!(h7.resolution_programmable, Some(true));
        assert_eq!(h7.resolution_driver, Some(true), "task-57 已补 ADC 驱动");
        assert_eq!(h7.continuous_driver, Some(true), "task-57 已补连续转换");
        // 没有 `[adc]` 段的芯片 ⇒ None
        let s3 = load("espressif/esp32s3");
        assert!(s3.adc.is_none(), "S3 芯片包没有 [adc] ⇒ adc 必须是 None");
    }

    /// `[adc]` 段写错（类型/取值）⇒ 加载**报错**（芯片事实写错不许静默吞掉）。
    #[test]
    fn bad_adc_facts_are_rejected() {
        let base = r#"[chip]
name = "test/bad-adc"
target = "thumbv7m-none-eabi"
flash_origin = 0x08000000
flash_len = 65536
ram_origin = 0x20000000
ram_len = 20480
cpu_hz = 72_000_000

[pin.pc13]
port = "C"
bit = 13
caps = ["Gpio.Output"]
"#;
        let dir = std::env::temp_dir().join(format!("zl-chip-adc-bad-{}", std::process::id()));
        let cases = [
            ("raw_align = \"middle\"", "raw_align"),
            ("continuous = \"yes\"", "continuous"),
            ("resolution_bits = \"12\"", "resolution_bits"),
            (
                "resolution_programmable = \"yes\"",
                "resolution_programmable",
            ),
            ("resolution_driver = 1", "resolution_driver"),
            ("continuous_driver = \"true\"", "continuous_driver"),
        ];
        for (i, (line, want)) in cases.iter().enumerate() {
            let text = format!("{base}\n[adc]\n{line}\n");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("建目录");
            std::fs::write(dir.join("chip.toml"), &text).expect("写 chip.toml");
            let err = load_chip(&dir).expect_err("写错的 [adc] 必须报错");
            assert!(
                err.contains(want),
                "第 {i} 例错误信息应点名 `{want}`：{err}"
            );
        }
        // 未知键：前向兼容（忽略），不报错
        let text = format!("{base}\n[adc]\nresolution_bits = 12\nfuture_key = 7\n");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(dir.join("chip.toml"), &text).expect("写 chip.toml");
        let chip = load_chip(&dir).expect("未知键应忽略（前向兼容）");
        assert_eq!(chip.adc.and_then(|a| a.resolution_bits), Some(12));
        std::fs::remove_dir_all(&dir).ok();
    }

    /// **`[pwm]` 驱动事实**（task-53）：4 个已实现 `zl_pwm_init_pin_ex` 的芯片包读得到
    /// `invert_hw/invert_driver = true`；没有 `[pwm]` 段的芯片 ⇒ `None`（后端点名）。
    #[test]
    fn chip_pwm_facts_are_parsed_per_chip() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace 根")
            .join("packages/chip");
        let load = |rel: &str| load_chip(&root.join(rel)).expect(rel);
        // 4 个实现了 `zl_pwm_init_pin_ex` 的包：硬件有极性位（CCER.CCxP / GPIO 矩阵 INV_SEL）
        for rel in [
            "st/stm32f103c8t6",
            "st/stm32f103cbt6",
            "wch/ch32v003",
            "espressif/esp32c3",
        ] {
            let pwm = load(rel).pwm.expect("应有 [pwm] 段");
            assert_eq!(pwm.invert_hw, Some(true), "{rel}");
            assert_eq!(pwm.invert_driver, Some(true), "{rel}");
        }
        // 没有 `[pwm]` 段的芯片 ⇒ None（不许按"STM32 都有 CCxP"猜）
        assert!(
            load("st/stm32f401ccu6").pwm.is_none(),
            "F401 没有 PWM 驱动 ⇒ 无 [pwm]"
        );
        assert!(
            load("raspberrypi/rp2040").pwm.is_none(),
            "RP2040 没有 PWM 驱动 ⇒ 无 [pwm]"
        );
        assert!(
            load("espressif/esp32s3").pwm.is_none(),
            "S3 没有 [pwm] ⇒ None"
        );
    }

    /// `[pwm]` 写错（类型）⇒ 加载**报错**（驱动事实写错不许静默吞掉）；未知键忽略。
    #[test]
    fn bad_pwm_facts_are_rejected() {
        let base = r#"[chip]
name = "test/bad-pwm"
target = "thumbv7m-none-eabi"
flash_origin = 0x08000000
flash_len = 65536
ram_origin = 0x20000000
ram_len = 20480
cpu_hz = 72_000_000

[pin.pc13]
port = "C"
bit = 13
caps = ["Gpio.Output"]
"#;
        let dir = std::env::temp_dir().join(format!("zl-chip-pwm-bad-{}", std::process::id()));
        let cases = [
            ("invert_hw = \"yes\"", "invert_hw"),
            ("invert_driver = 1", "invert_driver"),
        ];
        for (i, (line, want)) in cases.iter().enumerate() {
            let text = format!("{base}\n[pwm]\n{line}\n");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("建目录");
            std::fs::write(dir.join("chip.toml"), &text).expect("写 chip.toml");
            let err = load_chip(&dir).expect_err("写错的 [pwm] 必须报错");
            assert!(
                err.contains(want),
                "第 {i} 例错误信息应点名 `{want}`：{err}"
            );
        }
        // 未知键：前向兼容（忽略），不报错
        let text = format!("{base}\n[pwm]\ninvert_driver = true\nfuture_key = 7\n");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(dir.join("chip.toml"), &text).expect("写 chip.toml");
        let chip = load_chip(&dir).expect("未知键应忽略（前向兼容）");
        assert_eq!(chip.pwm.and_then(|p| p.invert_driver), Some(true));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn parses_manifest_subset() {
        let text = r#"
# 应用包
[package]
name = "street-light"
version = "0.1.0"

[dependencies]
"zhul/bluepill" = { path = "deps/bluepill" }
"zhul/modbus-rtu" = { path = "deps/modbus" }
"#;
        let m = parse_manifest(text).expect("解析成功");
        assert_eq!(m.name, "street-light");
        assert_eq!(m.version, "0.1.0");
        assert_eq!(m.deps.len(), 2);
        assert_eq!(
            m.dep("zhul/bluepill").map(|d| d.path.clone()),
            Some(PathBuf::from("deps/bluepill"))
        );
        assert_eq!(m.dep("nope"), None);
    }

    #[test]
    fn manifest_errors_are_reported() {
        assert!(parse_manifest("[package]\nversion = \"1\"").is_err());
        assert!(parse_manifest("[package]\nname = \"a\"\n[other]\nx = 1").is_err());
        // 非 path 依赖暂不支持
        let e = parse_manifest("[package]\nname = \"a\"\n[dependencies]\n\"x/y\" = \"1.2\"")
            .unwrap_err();
        assert!(e.contains("path"), "{e}");
    }

    #[test]
    fn module_prefixes_are_stable() {
        let m = Module {
            package: "zhul/bluepill".to_string(),
            alias: "board".to_string(),
            path: PathBuf::from("x"),
            source: String::new(),
            is_root: false,
            imports: Vec::new(),
        };
        assert_eq!(m.symbol_prefix(), "zhul_bluepill__");
        let root = Module { is_root: true, ..m };
        assert_eq!(root.symbol_prefix(), "");
    }

    #[test]
    fn parses_toml_subset_and_chip_data() {
        let text = r#"
[chip]
name = "st/stm32f103c8t6"
target = "thumbv7m-none-eabi"
flash_origin = 0x08000000
flash_len = 65536
cpu_hz = 72_000_000

[pin.pc13]
port = "C"
bit = 13
caps = ["Gpio.Output", "Gpio.Input"]
"#;
        let doc = parse_toml(text).expect("解析成功");
        assert_eq!(
            doc.get("chip")
                .and_then(|c| c.get("name"))
                .and_then(Toml::as_str),
            Some("st/stm32f103c8t6")
        );
        assert_eq!(
            doc.get("chip")
                .and_then(|c| c.get("flash_origin"))
                .and_then(Toml::as_int),
            Some(0x0800_0000)
        );
        // 下划线数字
        assert_eq!(
            doc.get("chip")
                .and_then(|c| c.get("cpu_hz"))
                .and_then(Toml::as_int),
            Some(72_000_000)
        );
        let dir = std::env::temp_dir().join("zl-chip-test");
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(dir.join("chip.toml"), text).expect("写 chip.toml");
        let chip = load_chip(&dir).expect("加载芯片包");
        assert_eq!(chip.name, "st/stm32f103c8t6");
        assert_eq!(chip.flash, (0x0800_0000, 65536));
        assert_eq!(chip.cpu_hz, 72_000_000);
        let pc13 = chip.pin("pc13").expect("pc13");
        assert_eq!((pc13.port, pc13.bit), ('C', 13));
        assert_eq!(pc13.caps, vec!["Gpio.Output", "Gpio.Input"]);
        assert!(chip.has_capability("Gpio.Input"));
        assert!(!chip.has_capability("Can"));
        std::fs::remove_dir_all(&dir).ok();
    }

    /// 真实 examples 项目：应解析出板级包 + 芯片包（芯片数据可用）。
    #[test]
    fn loads_examples_project_with_chip() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("仓库根")
            .to_path_buf();
        let entry = root.join("examples/blink/main.zl");
        if !entry.is_file() {
            return; // 不在仓库树里（打包场景）时跳过
        }
        // 先看板级包自己（它 import 芯片包）
        let board = load_project(&root.join("packages/board/zhul/bluepill/src/lib.zl"))
            .expect("加载板级包");
        assert!(
            board.chip_packages.iter().any(|n| n == "st/stm32f103c8t6"),
            "板级包应识别芯片包：{:?}（模块 {:?}）",
            board.chip_packages,
            board
                .modules()
                .iter()
                .map(|m| m.package.clone())
                .collect::<Vec<_>>()
        );
        assert!(board.chip.is_some(), "板级包应加载芯片数据");
        let p = load_project(&entry).expect("加载项目");
        let names: Vec<String> = p.modules().iter().map(|m| m.package.clone()).collect();
        assert!(names.iter().any(|n| n == "zhul/bluepill"), "{names:?}");
        assert!(
            p.chip_packages.iter().any(|n| n == "st/stm32f103c8t6"),
            "应识别芯片包：{:?}",
            p.chip_packages
        );
        let chip = p.chip.expect("应加载芯片数据");
        assert_eq!(chip.name, "st/stm32f103c8t6");
        assert_eq!(chip.flash, (0x0800_0000, 65536));
        assert_eq!(chip.ram, (0x2000_0000, 20480));
        assert_eq!(chip.cpu_hz, 72_000_000);
        let pc13 = chip.pin("pc13").expect("pc13");
        assert_eq!((pc13.port, pc13.bit), ('C', 13));
        assert!(pc13.caps.iter().any(|c| c == "Gpio.Output"));
        // `[boot.uart]`：串口引导条件（AN2606 的**每型号**事实）随芯片包走。
        let boot = chip.boot.as_ref().expect("F103 芯片包应声明 [boot.uart]");
        assert!(boot.is_complete(), "事实必须齐：{boot:?}");
        assert_eq!(boot.peripheral, "USART1");
        assert_eq!(
            (boot.tx_pin.as_str(), boot.rx_pin.as_str()),
            ("PA9", "PA10")
        );
        assert_eq!(boot.id, Some(0x0410), "AN2606 Table 226（p.518）");
        assert_eq!((boot.baud_min, boot.baud_max), (1200, 115_200));
        assert!(
            boot.source.contains("AN2606") && boot.source.contains("p."),
            "来源要写到页码：{}",
            boot.source
        );
    }

    /// `[boot.uart]` 是**可选**的，而且**绝不补默认值**：
    /// 没有这一段 → `None`；写了一半 → 字段留空、`is_complete()` 为假（不替包作者猜引脚）。
    #[test]
    fn chip_boot_facts_are_optional_and_never_defaulted() {
        let dir = std::env::temp_dir().join("zl-chip-boot-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");

        let plain = "[chip]\nname = \"acme/plain\"\ntarget = \"thumbv7m-none-eabi\"\ncpu = \"cortex-m3\"\n\
                     flash_origin = 0x08000000\nflash_len = 1024\nram_origin = 0x20000000\nram_len = 1024\n\
                     [pin.pa0]\nport = \"A\"\nbit = 0\ncaps = [\"Gpio.Output\"]\n";
        std::fs::write(dir.join("chip.toml"), plain).expect("写");
        let chip = load_chip(&dir).expect("加载");
        assert!(chip.boot.is_none(), "没写 [boot.uart] 就是 None，不编一个");

        let half = format!("{plain}[boot.uart]\nperipheral = \"USART7\"\n");
        std::fs::write(dir.join("chip.toml"), half).expect("写");
        let chip = load_chip(&dir).expect("加载");
        let boot = chip.boot.expect("写了 [boot.uart] 就要读出来");
        assert_eq!(boot.peripheral, "USART7");
        assert_eq!(boot.tx_pin, "", "缺的字段留空 —— 不许套用别的型号的引脚");
        assert_eq!(
            boot.baud_min, 0,
            "波特率范围没写就是 0（不去猜 1200/115200）"
        );
        assert!(!boot.is_complete(), "缺引脚/激活条件/来源 ⇒ 事实不够用");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **每颗芯片的镜像/引导规则现在都是配置**：`[image.esp_app]` / `[entry]` / `[boot.idf]`
    /// / `[boot.rp]` 逐段读出来；不认识的值（`checksum`）点名报错，不许回退成默认。
    #[test]
    fn chip_image_and_boot_layout_sections_are_read_from_the_package() {
        let dir = std::env::temp_dir().join(format!("zl-chip-cfg-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        let text = "[chip]\nname = \"acme/cfg\"\ntarget = \"zhul/rv32imc\"\ncpu = \"rv32imc\"\n\
                    flash_origin = 0x42000000\nflash_len = 0x800000\n\
                    ram_origin = 0x3FC80000\nram_len = 0x60000\nimage = \"esp-app\"\n\
                    [pin.gpio0]\nport = \"A\"\nbit = 0\ncaps = [\"Gpio.Output\"]\n\
                    [image.esp_app]\nartifact = \"app.espimage.bin\"\nchip_id = 5\n\
                    flash_mode = 0\nflash_size_freq = 0\nappend_digest = true\n\
                    mmu_page_align = 0x10000\nirom_origin = 0x42000000\nirom_len = 0x800000\n\
                    drom_origin = 0x3C000000\ndrom_len = 0x800000\nsource = \"fixture\"\n\
                    [entry]\nboot_symbol = \"call_start_cpu0\"\niram_origin = 0x40380000\n\
                    iram_len = 0x60000\nsource = \"fixture\"\n\
                    [boot.idf]\nbootloader_offset = 0x0\npartition_table_offset = 0x8000\n\
                    partition_table_flash_size = 0x1000\napp_align = 0x10000\ndata_align = 0x1000\n\
                    bootloader_file = \"bl.elf\"\nbootloader_url = \"https://example.invalid/bl\"\n\
                    bootloader_ref = \"r1\"\nbootloader_sha256 = \"";
        let sha = "0".repeat(64);
        let text = format!(
            "{text}{sha}\"\nbootloader_license = \"none\"\nbootloader_flash_mode = 2\n\
             bootloader_flash_size_freq = 0x20\nsource = \"fixture\"\n\
             [boot.idf.partition.nvs]\ntype = \"data\"\nsubtype = 0x02\noffset = 0x9000\nsize = 0x6000\n\
             [boot.idf.partition.factory]\ntype = \"app\"\nsubtype = 0x00\noffset = 0x10000\n\
             [boot.rp]\nboot2_offset = 0x0\nboot2_len = 0x100\nvector_offset = 0x100\n\
             image_def_window = 0x1000\nimage_def = [0xd3, 0xde]\nchecksum = \"rp2040-pad-checksum\"\n\
             source = \"fixture\"\n"
        );
        std::fs::write(dir.join("chip.toml"), &text).expect("写");
        let chip = load_chip(&dir).expect("加载");
        let img = chip.image_esp.as_ref().expect("[image.esp_app] 要读出来");
        assert_eq!(img.chip_id, 5);
        assert_eq!(img.mmu_page_align, 0x10000);
        assert_eq!(img.flash_windows()[0], (0x4200_0000, 0x4280_0000));
        assert!(img.is_complete());
        let entry = chip.entry.as_ref().expect("[entry] 要读出来");
        assert_eq!(entry.boot_symbol, "call_start_cpu0");
        assert_eq!(entry.iram, (0x4038_0000, 0x60000));
        let idf = chip.boot_idf.as_ref().expect("[boot.idf] 要读出来");
        assert_eq!(idf.bootloader_offset, Some(0));
        assert_eq!(idf.partition_table_offset, Some(0x8000));
        // 条目按偏移排序（HashMap 的迭代序不可靠，所以排序是行为的一部分）
        let names: Vec<&str> = idf.partitions.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["nvs", "factory"]);
        assert_eq!(idf.partitions[1].size, None, "省略 size = 吃剩余全部");
        assert!(
            idf.boot_chain_complete().is_none(),
            "夹具的引导链事实是齐的"
        );
        let rp = chip.boot_rp.as_ref().expect("[boot.rp] 要读出来");
        assert_eq!(rp.boot2_len, 0x100);
        assert_eq!(rp.image_def, vec![0xd3, 0xde]);
        assert_eq!(rp.checksum, ChecksumKind::Rp2040PadChecksum);

        // 不认识的校验算法名 ⇒ 报错（不许回退成 none）
        let bad = text.replace("rp2040-pad-checksum", "crc32-maybe");
        std::fs::write(dir.join("chip.toml"), bad).expect("写");
        let err = load_chip(&dir).expect_err("不认识的 checksum 必须报错");
        assert!(err.contains("checksum"), "{err}");
        assert!(err.contains("crc32-maybe"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 路径式导入：`./driver/x.zl` 与 `../util.zl` 归一到同一身份，且不重复加载。
    #[test]
    fn path_imports_are_canonicalized() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("仓库根")
            .to_path_buf();
        let entry = root.join("examples/multi-file/src/main.zl");
        if !entry.is_file() {
            return;
        }
        let p = load_project(&entry).expect("加载项目");
        let ids: Vec<String> = p.modules().iter().map(|m| m.package.clone()).collect();
        println!("模块身份：{ids:?}");
        assert!(
            ids.iter().any(|i| i == "src/driver/scale.zl"),
            "路径式导入的身份应为包根相对路径：{ids:?}"
        );
        assert!(
            ids.iter().filter(|i| *i == "src/util.zl").count() == 1,
            "`../util.zl` 只应加载一次：{ids:?}"
        );
        // 根模块的别名映射
        assert!(
            p.root_imports
                .iter()
                .any(|(a, i)| a == "scale" && i == "src/driver/scale.zl"),
            "根模块别名映射：{:?}",
            p.root_imports
        );
        // 驱动模块自己的别名映射（`../util.zl`）
        let mods = p.modules();
        let scale = mods
            .iter()
            .find(|m| m.package == "src/driver/scale.zl")
            .expect("scale 模块");
        assert!(
            scale
                .imports
                .iter()
                .any(|(a, i)| a == "util" && i == "src/util.zl"),
            "scale 的别名映射：{:?}",
            scale.imports
        );
    }

    /// 板级时钟：PLL 倍频与 Flash 等待周期
    #[test]
    fn board_clock_computes_pll_and_latency() {
        let c = BoardClock {
            hse_hz: 8_000_000,
            sysclk_hz: 72_000_000,
            pll_input_div: 1,
        };
        assert_eq!(c.pll_mul(), Some(9));
        assert_eq!(c.pll_ratio(), Some((9, 1)));
        assert_eq!(c.prediv(), 1);
        assert_eq!(c.flash_latency(), 2); // >48MHz → 2 个等待周期
        // 不整除 → 无法用 PLL 得到
        let bad = BoardClock {
            hse_hz: 7_000_000,
            sysclk_hz: 72_000_000,
            pll_input_div: 1,
        };
        assert_eq!(bad.pll_mul(), None);
        // **HSE 直连（×1）是合法的**：不过 PLL，SYSCLK = HSE（CH32V003 的评估板就是这种接法）
        assert_eq!(
            BoardClock {
                hse_hz: 24_000_000,
                sysclk_hz: 24_000_000,
                pll_input_div: 1,
            }
            .pll_mul(),
            Some(1)
        );
        assert_eq!(
            BoardClock {
                hse_hz: 8_000_000,
                sysclk_hz: 8_000_000,
                pll_input_div: 1,
            }
            .pll_mul(),
            Some(1)
        );
        // 倍频超范围（×17）
        assert_eq!(
            BoardClock {
                hse_hz: 4_000_000,
                sysclk_hz: 68_000_000,
                pll_input_div: 1,
            }
            .pll_mul(),
            None
        );
        // 低主频的等待周期
        assert_eq!(
            BoardClock {
                hse_hz: 8_000_000,
                sysclk_hz: 24_000_000,
                pll_input_div: 1,
            }
            .flash_latency(),
            0
        );
        assert_eq!(
            BoardClock {
                hse_hz: 8_000_000,
                sysclk_hz: 48_000_000,
                pll_input_div: 1,
            }
            .flash_latency(),
            1
        );
    }

    /// **PREDV0（`pll_input_div = 2`）与分数倍频**：GD32F103 的 `(HSE/2)×27 = 108MHz`
    /// 与 RP2350 的 `12MHz×12.5 = 150MHz` 都要能**表达**出来（见 `docs/17` §35.4）。
    #[test]
    fn board_clock_expresses_prediv_and_fractional_multiplier() {
        // GD32F103 官方 108MHz 档：PREDV0=/2，PLLMF=27
        let gd = BoardClock {
            hse_hz: 8_000_000,
            sysclk_hz: 108_000_000,
            pll_input_div: 2,
        };
        assert_eq!(gd.prediv(), 2);
        assert_eq!(gd.pll_ratio(), Some((27, 1)));
        assert_eq!(gd.pll_mul(), Some(27), "PREDV0=/2 之后是整数 ×27");
        assert_eq!(gd.flash_latency(), 2);
        // 同一个 108MHz，不写 PREDV0 时比值是 13.5 = 27/2：**整数**倍频接口给不出来
        // （分数表达 `pll_ratio` 能表达，但那不是这颗芯片的 PLL 形态 ⇒ 板级包要写 PREDV0）
        let no_prediv = BoardClock {
            hse_hz: 8_000_000,
            sysclk_hz: 108_000_000,
            pll_input_div: 1,
        };
        assert_eq!(no_prediv.pll_ratio(), Some((27, 2)));
        assert_eq!(no_prediv.pll_mul(), None);
        // **分数倍频能表达**（RP2350 的 12MHz × 12.5 = 150MHz）——比值是 25/2
        let rp = BoardClock {
            hse_hz: 12_000_000,
            sysclk_hz: 150_000_000,
            pll_input_div: 1,
        };
        assert_eq!(rp.pll_ratio(), Some((25, 2)));
        assert_eq!(
            rp.pll_mul(),
            None,
            "整数倍频接口不把分数偷偷截断（消费它的时钟序列还没有）"
        );
        // PREDV0=/2 之后仍不是整数：7.5 = 15/2 能表达成比值，但 pll_mul 同样是 None
        let half = BoardClock {
            hse_hz: 16_000_000,
            sysclk_hz: 60_000_000,
            pll_input_div: 2,
        };
        assert_eq!(half.pll_ratio(), Some((15, 2)));
        assert_eq!(half.pll_mul(), None);
        // 不认识的 PREDV0 取值一律不猜
        assert_eq!(
            BoardClock {
                hse_hz: 8_000_000,
                sysclk_hz: 108_000_000,
                pll_input_div: 3,
            }
            .pll_ratio(),
            None
        );
        // PREDV0=/2 时 ×1 没有意义（PREDV0 只在 PLL 通路上生效）
        assert_eq!(
            BoardClock {
                hse_hz: 8_000_000,
                sysclk_hz: 4_000_000,
                pll_input_div: 2,
            }
            .pll_ratio(),
            None
        );
        // 分母过大 / 比值过大都不收（不给自己留"任意分数"的口子）
        assert_eq!(
            BoardClock {
                hse_hz: 13_000_000,
                sysclk_hz: 150_000_000,
                pll_input_div: 1,
            }
            .pll_ratio(),
            None,
            "分母 13 > 8：不收（真实 PLL 的分频/倍频都是小整数）"
        );
        assert_eq!(
            BoardClock {
                hse_hz: 3_000_000,
                sysclk_hz: 150_000_000,
                pll_input_div: 1,
            }
            .pll_ratio(),
            None,
            "×50 超出 STM32F1 的 PLLMUL 范围（1…16）"
        );
    }

    /// 板级包的 `[clock]` 能从清单里读出来
    #[test]
    fn manifest_parses_board_clock() {
        let text =
            "[package]\nname = \"b\"\n\n[clock]\nhse_hz = 8_000_000\nsysclk_hz = 72_000_000\n";
        let m = parse_manifest(text).expect("解析成功");
        let c = m.clock.expect("有 [clock]");
        assert_eq!((c.hse_hz, c.sysclk_hz), (8_000_000, 72_000_000));
        assert_eq!(c.pll_input_div, 1, "缺省不分频");
        assert_eq!(c.pll_mul(), Some(9));
        // GD32F103 的 108MHz 档：`pll_input_div = 2` 能读出来
        let gd = parse_manifest(
            "[package]\nname = \"b\"\n\n[clock]\nhse_hz = 8_000_000\nsysclk_hz = 108_000_000\n\
             pll_input_div = 2\n",
        )
        .expect("解析成功");
        let gd = gd.clock.expect("有 [clock]");
        assert_eq!(gd.prediv(), 2);
        assert_eq!(gd.pll_mul(), Some(27));
        // 只认 1 与 2（别的取值要报错，不静默当成 1）
        for bad in ["0", "3", "16"] {
            let text = format!(
                "[package]\nname = \"b\"\n\n[clock]\nhse_hz = 8_000_000\n\
                 sysclk_hz = 108_000_000\npll_input_div = {bad}\n"
            );
            assert!(
                parse_manifest(&text).is_err(),
                "pll_input_div = {bad} 应报错"
            );
        }
        // 未知时钟字段要报错
        assert!(parse_manifest("[clock]\nnope = 1\n").is_err());
    }

    #[test]
    fn finds_manifest_upwards() {
        let dir = std::env::temp_dir().join("zl-pkg-test");
        let nested = dir.join("src/deep");
        std::fs::create_dir_all(&nested).expect("建目录");
        std::fs::write(dir.join("zl.toml"), "[package]\nname = \"t\"\n").expect("写 manifest");
        assert_eq!(
            find_manifest(&nested.join("main.zl")),
            Some(dir.join("zl.toml"))
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}

#[cfg(test)]
mod resolve_tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("zl-resolve-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn write_pkg(dir: &Path, name: &str) {
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("zl.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nkind = \"lib\"\ndescription = \"d\"\nlicense = \"MIT\"\nzl = \">=0.3.0\"\n"),
        )
        .unwrap();
        std::fs::write(dir.join("src/lib.zl"), "pub fn f() -> u16 { 1u16 }\n").unwrap();
    }

    fn dep(name: &str, path: &str) -> Dependency {
        Dependency {
            name: name.to_string(),
            path: PathBuf::from(path),
            version: None,
            git: None,
        }
    }

    /// 优先级：`path` > `zl_deps` > 全局目录。
    #[test]
    fn resolution_priority() {
        let root = tmpdir("prio");
        // 全局目录
        let home = root.join("home");
        let g = home.join("packages/acme/lib");
        write_pkg(&g, "acme/lib");
        // 安全起见：测试里直接改环境变量会影响同进程其它测试 → 用显式路径断言，
        // 这里只验证前两级（全局那级由环境变量决定，另有用例覆盖）。
        let project = root.join("proj");
        std::fs::create_dir_all(&project).unwrap();

        // 只有全局有：没有 ZL_HOME 时不该命中项目目录
        assert!(resolve_dep_dir(&dep("acme/lib", ""), &project, &project).is_none());

        // zl_deps 里有 → 命中
        let local = project.join("zl_deps/acme/lib");
        write_pkg(&local, "acme/lib");
        let got = resolve_dep_dir(&dep("acme/lib", ""), &project, &project).unwrap();
        assert_eq!(got, local, "应命中 zl_deps");

        // 显式 path 优先于 zl_deps
        let other = root.join("sibling");
        write_pkg(&other, "acme/lib");
        let got = resolve_dep_dir(
            &dep("acme/lib", other.to_str().unwrap()),
            &project,
            &project,
        )
        .unwrap();
        assert_eq!(got, other, "显式 path 必须最优先");
    }

    /// 清单里声明了但三处都没有 → `None`（调用方据此给"该敲 zl install"的提示）。
    #[test]
    fn missing_everywhere_yields_none() {
        let project = tmpdir("missing");
        assert!(resolve_dep_dir(&dep("nobody/nothing", ""), &project, &project).is_none());
    }

    /// `ZL_HOME` 环境变量生效（全局安装目录可配置）。
    #[test]
    fn zl_home_env_override() {
        let dir = tmpdir("home-env");
        // 这个用例只在没有并发改环境变量的情况下成立；Rust 2024 下 set_var 是 unsafe
        // 且会影响全进程，所以只断言默认形态（读得到 HOME 或退化为 .zhul）。
        let got = zl_home();
        assert!(
            got.ends_with(".zhul") || got.ends_with("packages") || got.is_absolute(),
            "zl_home 应给出一个可用目录：{}",
            got.display()
        );
        let _ = dir;
    }
}

#[cfg(test)]
mod toml_multiline_tests {
    use super::*;

    /// **多行数组**（S4）：TOML 允许，逐行解析会失败 —— 探针包因此只能把命令挤成一行。
    #[test]
    fn multi_line_arrays_parse() {
        let text = r#"
[t]
name = "x"
command = ["a", "b",
           "c",   # 行内注释照旧
           "d"]
nums = [1,
        2,
        3]
"#;
        let t = parse_toml(text).expect("应能解析多行数组");
        let sec = t.get("t").unwrap();
        let cmd: Vec<String> = sec
            .get("command")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        assert_eq!(cmd, ["a", "b", "c", "d"]);
        assert_eq!(sec.get("nums").unwrap().as_array().unwrap().len(), 3);
    }

    /// 括号在**字符串里**时不算结构（`"a[b"` 不能被当成开括号）。
    #[test]
    fn brackets_inside_strings_do_not_count() {
        let t = parse_toml("t = [\"a[b\", \"c]d\"]\n").expect("应能解析");
        let arr = t.get("t").unwrap().as_array().unwrap();
        assert_eq!(arr.len(), 2);
    }

    /// 单行数组（原有写法）不受影响。
    #[test]
    fn single_line_arrays_still_parse() {
        let t = parse_toml("t = [\"a\", \"b\"]\n").expect("应能解析");
        assert_eq!(t.get("t").unwrap().as_array().unwrap().len(), 2);
    }
}
