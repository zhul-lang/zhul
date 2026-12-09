//! **C 后端（`CBackend`）**：把"我们生成的 C 交给谁编、那个编译器吃什么方言"变成**一份事实表**。
//!
//! 为什么要有这一层：zhul的链路是 `ZL → C → CC`，而"CC"在 Arm/RISC-V 上一直是 clang
//! （GNU11 方言）。8051 **没有 LLVM 后端**（`clang --print-targets` 里没有 mcs51），
//! 那条路只能用 **SDCC**（`-mmcs51`）。两个编译器的差别不是"几个 `-D`"，而是：
//!
//! | 维度 | clang/GNU11 | SDCC/mcs51 |
//! | --- | --- | --- |
//! | 目标怎么描述 | `--target=<三元组>` + `-mcpu/-march` | `-mmcs51` + `--model-*`（**没有三元组**）|
//! | 语句表达式 `({…})` | 有（GNU 扩展） | **没有**（见 [`Dialect::SDCC_MCS51`] 的 `gnu`）|
//! | `int` 宽度 | 32（宿主/Arm/RV32） | **16** |
//! | 通用指针 | 4/8 字节 | **3 字节**（`data/xdata/code` 三字节混编）|
//! | 只读常量 | `.rodata` + `const` | `__code`（Harvard：代码空间要用 `movc` 读）|
//! | 中断函数 | `__attribute__((interrupt))` | `__interrupt (n)` |
//! | 启动/链接 | 我们的 `startup_*.c` + `ld.lld` + `linker.ld` | SDCC 的 `crt0` + `sdld`（`.ihx`）|
//!
//! 所以"后端"必须是一等事实，而不是散落在 `main.rs` 里的 `if 是 Arm {…}`。
//!
//! ## 第三列：AVR（ATmega328P）
//!
//! LLVM **有** AVR 后端（`clang --print-targets` 里能看到 `avr`），但它当不了这条链的编译器：
//! 在 **`-O0`**（我们 dev 档的优化级别，见 `zl_rt::c_opt_flags`）下编运行时会死在寄存器分配上
//! （实测：`zl_rt_bare.c` 报 4 处 `ran out of registers during register allocation`，Arm 芯片包的
//! `registers.c` 报 19 处；`-Os`/`-O2` 下分别回到 **0** 与 **2**（只剩 `cpsid/cpsie` 两条
//! `invalid instruction`）—— 这条**与优化档强相关**，三档实测表见 docs/15 §S65.3）；
//! 更要紧的是它**没有链接器**：AVR 的 crt0、器件 specs、`libgcc` 的 `__mulsi3` 一族都在 avr-gcc 那侧。
//! 所以 AVR 这条链落到 **avr-gcc**（`avr-gcc -mmcu=atmega328p`）：
//!
//! | 维度 | avr-gcc（GCC 的 AVR 后端） |
//! | --- | --- |
//! | 目标怎么描述 | `-mmcu=<器件名>`（如 `-mmcu=atmega328p`；**没有三元组开关**）|
//! | 语句表达式 `({…})` | 有（avr-gcc 就是 GCC）|
//! | `int` / `long` / `long long` | **16** / 32 / 64 |
//! | 通用指针 | **2 字节**（avr5 档：Flash ≤ 64 KB、无外部 RAM）|
//! | 只读常量 | `PROGMEM` + `pgm_read_byte`（Harvard：代码空间要用 `LPM` 读）|
//! | 中断函数 | avr-libc 的 `ISR(<向量>)` 宏（展开为 `__attribute__((signal,used,…))`）|
//! | 启动/链接 | avr-gcc 的 `crt0`（`crtatmega328p.o`）+ 器件向量表 + `avr-ld` |
//! | 镜像 | ELF，再由 `avr-objcopy -O ihex` 转 Intel HEX |
//!
//! AVR 这一列的**实测状态**（2026-10-20）：
//!
//! * **本机没有 avr-gcc**（`which avr-gcc` 空）⇒ 上面这些参数/产物**一条都没有被 avr-gcc
//!   真实跑过**，它们是"按 avr-libc 与 GCC 手册登记的事实"，不是"已支持"；
//! * 但是**C 侧兼容性有真实数据**：本机 Homebrew clang 23 带 AVR 后端，用
//!   `clang --target=avr -mmcu=atmega328p -dM -E -` 实测到 `__SIZEOF_INT__=2` /
//!   `__SIZEOF_POINTER__=2` / `__SIZEOF_LONG__=4` / `__AVR_ARCH__=5`，且我们 `--emit-c`
//!   出的 5 个示例的 `main.c` 用同一个 clang **三档优化（-O0/-Os/-O2）都是 0 error**、
//!   出真实 `.o`（见 docs/15 §S65.3，与 docs/20 §7.3 的 4/4 抽样互相印证）。
//!   这证明"我们生成的 C 的形状 AVR 认"，**不**证明"avr-gcc 编得过、能出 HEX"。
//! * 与 SDCC 一列同一条边界：启动文件、链接脚本、镜像格式的落点仍在 `zl-rt` / `zl-link`
//!   （文件:行清单见 docs/15 §S65.3），本模块只登记事实。
//!
//! ## 第四列：Xtensa（ESP8266 / LX106，**自研后端，不经过 C**）
//!
//! 这一列与其他三列**性质不同**：它登记的不是"把 C 交给谁编"，而是"这条链根本没有 C"。
//!
//! * **上游 LLVM 没有 Xtensa 后端**：本机 Homebrew LLVM 23.1.3 的 `llvm-mc --version`
//!   目标列表里没有 `xtensa`（AVR 那列还有 `avr`，Xtensa 连这个都没有）；Xtensa 后端只
//!   存在于 Espressif 的 LLVM 分支里；
//! * 本机也没有 `xtensa-lx106-elf-gcc` / `xtensa-esp-elf-*`（`~/.espressif` 不存在）。
//!
//! 所以 `zl-cgen-xtensa` 走的是与 AVR 自研后端同一条路：**直接出机器码 + 自己的 Intel HEX**，
//! 不生成 C、不调外部编译器。这一列现在只登记事实（`image` / `cites` / 启动与链接的归属），
//! **还没有接进 `zl build`**：`parse()` 不认这个名字、`for_isa_arch()` 也不返回它 —— 接线是
//! 第二阶段（`crates/zl/src/main.rs::is_avr_isa` 旁边加 `is_xtensa_isa`）。
//!
//! 编码的事实来源：Espressif *Overview of Xtensa ISA* v0021604（2021-02-17），
//! <https://dl.espressif.com/github_assets/espressif/xtensa-isa-doc/releases/download/latest/Xtensa.pdf>，
//! SHA-256 `cce3a3135f7d66bf8836e130f287bde0a923301e7bf74af875ab472259b68402`。
//!
//! **本模块的边界（重要，别把它当成已经跑通的东西）**：
//!
//! * 表里的 clang 一列是**在用的、被 861 个测试守着的**（[`CBackend::CLANG_GNU11`]）；
//! * SDCC 一列的事实**全部来自 SDCC 4.6.4 手册**（每项在 `cites` 里带章节与页码），
//!   但**本机没有装 sdcc**（`which sdcc` 空）⇒ 这一列**一次都没有被真实编译器验证过**。
//!   它现在的用途是"把下一阶段要做什么写死成数据"，而不是"声称已经支持 8051"。
//! * 启动文件、链接脚本、镜像格式这三件事的**落点**仍在 `zl-rt` / `zl-link`（见 docs/15 §S66.4
//!   的文件:行清单）。它们不在这一批的写范围里，所以本模块只**登记事实**，不改那三处行为。
//!
//! 依据：SDCC Compiler User Guide 4.6.4（<https://sdcc.sourceforge.net/doc/sdccman.pdf>，
//! SHA-256 `c364cd01f74e8e07bbaf9dec82c250eaa0495eb04a72b2a602ec83df4d90cb54`，134 页）。

/// 镜像格式（"链接产物往后一步"的差别）。
///
/// 现在只有 ELF（及其派生的 `.bin`/`.hex`）；8051 那条链是 SDCC 自己的 `.ihx`（Intel HEX，
/// 手册 §2.10 p.29「sourcefile.ihx - The load module in Intel hex format」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    /// ELF + 由它派生的 `.bin` / `.hex`（现状：Arm / RISC-V 全部走这条）。
    Elf,
    /// 只有 Intel HEX（SDCC 的 `.ihx`；`--out-fmt-s19` 可换 S19）。
    IntelHex,
    /// **先 ELF，再转 Intel HEX**（AVR：`avr-gcc` 出 ELF，`avr-objcopy -O ihex` 出 HEX）。
    ///
    /// 与 [`ImageFormat::Elf`] 的差别不是"有没有 HEX"，而是 **HEX 由谁生成**：
    /// Arm/RISC-V 那条链的 HEX 是我们自己的 `zl_link::artifacts::bin_to_hex` 从 `.bin`
    /// 编出来的；AVR 这条链的 HEX 是 binutils 的标准产物（`avr-objcopy`），它还能顺带出
    /// `.eep`（EEPROM 段）—— 那是 AVR 特有的第二个镜像。
    ElfAndIntelHex,
}

impl ImageFormat {
    /// 命令行/文档里用的名字。
    pub fn name(self) -> &'static str {
        match self {
            ImageFormat::Elf => "elf",
            ImageFormat::IntelHex => "intel-hex",
            ImageFormat::ElfAndIntelHex => "elf+intel-hex",
        }
    }
}

/// C 方言：的**事实**（宽度、扩展、关键字拼法）。不是"配置项"，全是编译器事实。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dialect {
    /// 方言名（打印与 `--emit-c` 报告用）。
    pub name: &'static str,
    /// 允不允许 **GNU 扩展**（语句表达式 `({…})`、`__attribute__`、`__asm__`）。
    ///
    /// clang 允许；SDCC 以 ISO C 为口径（手册 §3.1 p.25「aims to be a conforming freestanding
    /// implementation of the C programming language」），且整本手册**没有**语句表达式这一节
    /// ⇒ 按"没有"处理（这一条是**推断**，本机无 sdcc，未实测；见 docs/15 §S66.3）。
    pub gnu: bool,
    /// 编译 C 源时的标准开关（`-std=gnu11` / `--std-c11`）。
    pub c_std_flag: Option<&'static str>,
    /// `int` 的位宽（`sizeof(int)` 的来源）。
    pub int_bits: u16,
    /// `long` 的位宽。
    pub long_bits: u16,
    /// `long long` 的位宽（0 = 没这个类型）。
    pub longlong_bits: u16,
    /// **通用指针**的字节数（`sizeof(void*)`）。8051 不是单一值，这里记"小模型下的通用指针"。
    pub generic_ptr_bytes: u8,
    /// 内存模型开关（SDCC 的 `--model-small`；clang 没有这一维）。
    pub model_flag: Option<&'static str>,
    /// 只读常量数组该放哪个地址空间（`__code`；None = 普通 `const`）。
    pub code_space: Option<&'static str>,
    /// 大数组/大缓冲该放哪个地址空间（`__xdata`；None = 普通全局）。
    pub xdata_space: Option<&'static str>,
    /// 中断函数的写法（`__interrupt`；None = 用 `__attribute__((interrupt))`）。
    pub interrupt_key: Option<&'static str>,
    /// 重入函数的写法（`__reentrant`；None = 默认就重入）。
    pub reentrant_key: Option<&'static str>,
    /// 特殊功能寄存器/位的声明写法（`__sfr __at` / `__sbit __at`）。
    pub sfr_key: Option<&'static str>,
}

impl Dialect {
    /// clang 的 GNU11 方言（**在用的那一条**）。
    pub const GNU11: Dialect = Dialect {
        name: "gnu11",
        gnu: true,
        c_std_flag: Some("-std=gnu11"),
        int_bits: 32,
        long_bits: 64,
        longlong_bits: 64,
        generic_ptr_bytes: 8,
        model_flag: None,
        code_space: None,
        xdata_space: None,
        interrupt_key: None,
        reentrant_key: None,
        sfr_key: None,
    };

    /// SDCC 的 mcs51 方言。
    ///
    /// 逐项出处（SDCC 4.6.4 手册）：
    /// * `int` 16 位 / `long` 32 / `long long` 64（且"64 位运算不完整"）/ 指针 1–4 字节：
    ///   §1.2「Data types」的表，p.8（"long long¹ 64 bits … ¹Incomplete"）。
    /// * 函数**默认不可重入**，除非 `__reentrant` 或 `--stack-auto`：§3.1.1 p.26、§3.6 p.48。
    /// * `__code` / `__xdata` / `__idata` / `__pdata` / `__bit` / `__sfr` / `__sbit`：
    ///   §3.5.1.1–§3.5.1.7，p.41–42。
    /// * `__interrupt (n)`：§3.8 p.48 起（mcs51 的 ISR 一节；关键字写法见 §3.5 p.37 的
    ///   "extended keywords (like `__at (0xab)` and `__interrupt (2))`"）。
    /// * `--std-c11`：§3.1.4 p.27（"Except for the issues mentioned in the section above,
    ///   this standard is supported"）。
    /// * `--model-small` 是默认模型：§3.3.7 p.38。
    pub const SDCC_MCS51: Dialect = Dialect {
        name: "sdcc-mcs51",
        gnu: false,
        c_std_flag: Some("--std-c11"),
        int_bits: 16,
        long_bits: 32,
        longlong_bits: 64,
        generic_ptr_bytes: 3,
        model_flag: Some("--model-small"),
        code_space: Some("__code"),
        xdata_space: Some("__xdata"),
        interrupt_key: Some("__interrupt"),
        reentrant_key: Some("__reentrant"),
        sfr_key: Some("__sfr"),
    };

    /// avr-gcc 的 AVR 方言（ATmega328P / avr5 档）。
    ///
    /// 逐项出处（**事实来源**，按项标注；本机无 avr-gcc，故本列的"-"指未用 avr-gcc 实测）：
    /// * `gnu = true`、`-std=gnu11`：avr-gcc **就是** GCC，GNU 扩展（语句表达式、
    ///   `__attribute__`、`__asm__`）全部可用。出处：GCC 手册 AVR Options 一节与 GCC 的
    ///   GNU C 扩展章节（<https://gcc.gnu.org/onlinedocs/gcc/AVR-Options.html>，SHA-256
    ///   `9e4b22abb4718021258c52a3cd8248889fd52b5466c5bbe0ae93bdfdd2c57085`）。
    /// * `int` 16 / `long` 32 / `long long` 64、通用指针 **2 字节**：avr5 的 ABI 事实；
    ///   本机用 clang 23 的 AVR 后端实测 `__SIZEOF_INT__=2`、`__SIZEOF_LONG__=4`、
    ///   `__SIZEOF_POINTER__=2`、`__SIZEOF_DOUBLE__=4`、`__AVR_ARCH__=5`
    ///   （命令：`clang --target=avr -mmcu=atmega328p -dM -E -`，见 docs/15 §S65.1）。
    ///   **avr-gcc 那一侧未实测**（本机没装）。
    /// * `code_space = PROGMEM`：avr-libc 的 `<avr/pgmspace.h>`——"`PROGMEM` 把变量放进
    ///   程序存储空间（Flash），只能用 `pgm_read_byte`/`pgm_read_word` 一族读回"
    ///   （<https://www.nongnu.org/avr-libc/user-manual/pgmspace.html>，SHA-256
    ///   `7524d744c2975a6c02c1b8023b1700c12bbb7a3acae17dd9a2f0cf8c40f0bb05`）。
    /// * `interrupt_key = ISR`：avr-libc `<avr/interrupt.h>` 的 `ISR(vector)` 宏，展开为
    ///   `__attribute__((signal, used, externally_visible))` 的函数定义；`vector` 是
    ///   `<avr/io.h>` 里 `_VECTOR(n)` 定义的向量名（ATmega328P：`TIMER0_OVF_vect` = 16）
    ///   （<https://www.nongnu.org/avr-libc/user-manual/group__avr__interrupts.html>，
    ///   SHA-256 `e27f84bf908cae4d9cac0cb9f8774c141b73f6b8599a66e61e552fc277b7febc`）。
    /// * `sfr_key = _SFR_MEM8`：avr-libc 的 SFR 写法是 `(*(volatile uint8_t *)(addr))`，
    ///   `_SFR_MEM8(addr)` / `_SFR_IO8(io)` 是它的两个入口宏（后者加 `__SFR_OFFSET` =
    ///   0x20）。ATmega328P 的地址与向量号取自 avr-libc 的 `avr/iom328p.h`
    ///   （<https://raw.githubusercontent.com/avrdudes/avr-libc/main/include/avr/iom328p.h>，
    ///   SHA-256 `c7227f0fb809ecd959087a79b3a8618bad60d1a6a92bc2050618e0c22f407024`）。
    /// * `reentrant_key = None`：AVR 的函数**默认可重入**（avr-gcc 不需要 `__reentrant`），
    ///   `None` 就是"默认就重入"，与 clang 一列同义。
    pub const AVR_GCC: Dialect = Dialect {
        name: "avr-gcc-gnu11",
        gnu: true,
        c_std_flag: Some("-std=gnu11"),
        int_bits: 16,
        long_bits: 32,
        longlong_bits: 64,
        generic_ptr_bytes: 2,
        model_flag: None,
        code_space: Some("PROGMEM"),
        xdata_space: None,
        interrupt_key: Some("ISR"),
        reentrant_key: None,
        sfr_key: Some("_SFR_MEM8"),
    };

    /// Xtensa（LX106）**自研后端**：这条链不生成 C，所以方言字段只为 `CBackend` 的结构
    /// 完整性而存在，**不参与任何现有路径**。
    ///
    /// `int_bits = 32` / `generic_ptr_bytes = 4` 是 Xtensa 的事实（LX106 是 32 位核，
    /// 通用寄存器 32 位、地址 32 位），但本列不拿它编 C；`gnu = false` 表示"没有 C 方言
    /// 这一维"，不是"Xtensa 不支持 GNU 扩展"。
    pub const XTENSA_SELF: Dialect = Dialect {
        name: "xtensa-self（无 C）",
        gnu: false,
        c_std_flag: None,
        int_bits: 32,
        long_bits: 32,
        longlong_bits: 64,
        generic_ptr_bytes: 4,
        model_flag: None,
        code_space: None,
        xdata_space: None,
        interrupt_key: None,
        reentrant_key: None,
        sfr_key: None,
    };
}

/// 目标怎么描述给编译器。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TripleStyle {
    /// clang：`--target=<三元组>` 加 `-mcpu/-march/-mabi`（事实来自指令集包，见
    /// `zl_pkg::target::Targeting::cc_flags`）。
    ClangTriple,
    /// SDCC：**没有三元组**，只有 `-mmcs51` 这类机器开关。
    SdccMachine,
    /// avr-gcc：**没有三元组**，只有 **器件名**开关 `-mmcu=<器件>`（如 `-mmcu=atmega328p`）。
    ///
    /// 与 SDCC 那档的差别：SDCC 的机器开关是**架构级**（`-mmcs51` 覆盖所有 8051 派生），
    /// avr-gcc 必须给到**具体器件**——Flash/RAM 大小、向量表长度、外设寄存器地址都由它决定
    /// （GCC 手册 AVR Options：`-mmcu=mcu` "Specify ATMEL AVR instruction set architecture
    /// or device type"，SHA-256 `9e4b22ab…c57085`）。器件名因此来自**芯片包**，不是指令集包。
    AvrMcu,
    /// **自研后端，没有 C 编译器**（Xtensa / ESP8266 这一列）。
    ///
    /// 没有三元组、没有 `-march`、没有 `-mmcu`：机器码由 `zl-cgen-xtensa` 自己出，
    /// 参数一个都没有。这个变体存在是为了让表里的第四列**truthful**（而不是借
    /// `AvrMcu` 或 `ClangTriple` 的语义），不是为了让 `zl build` 现在就用它。
    SelfBuilt,
}

/// 一个 C 后端：谁编、怎么描述目标、什么方言、出什么镜像、谁来启动/链接。
#[derive(Debug, Clone, Copy)]
pub struct CBackend {
    /// 后端名（`[target] backend = "…"` 的取值；也用于打印）。
    pub name: &'static str,
    /// 期望的编译器可执行名（`--cc` 不给时的默认值）。
    pub cc_bin: &'static str,
    /// 目标描述方式。
    pub triple: TripleStyle,
    /// C 方言。
    pub dialect: Dialect,
    /// 镜像格式。
    pub image: ImageFormat,
    /// 链接器（`None` = 编译器自己调 `ld`；SDCC 是自带的 `sdld`）。
    pub linker: Option<&'static str>,
    /// 启动文件从哪来（我们自己的 `startup_*.c` / SDCC 的 `crt0`）。
    pub startup: &'static str,
    /// 这一列事实的出处。
    pub cites: &'static [&'static str],
}

impl CBackend {
    /// clang + GNU11（**现状唯一在用的后端**；改这里就是改所有现有产物）。
    pub const CLANG_GNU11: CBackend = CBackend {
        name: "clang",
        cc_bin: "clang",
        triple: TripleStyle::ClangTriple,
        dialect: Dialect::GNU11,
        image: ImageFormat::Elf,
        linker: Some("ld.lld"),
        startup: "zl-rt 的 startup_stm32f103.c / startup_riscv.c（按架构选）",
        cites: &[
            "clang 的 --target / -mcpu / -march：见 zl_pkg::target::Targeting::cc_flags（唯一来源）",
        ],
    };

    /// SDCC + mcs51（8051）。**未实测**：本机没有 sdcc。
    pub const SDCC_MCS51: CBackend = CBackend {
        name: "sdcc",
        cc_bin: "sdcc",
        triple: TripleStyle::SdccMachine,
        dialect: Dialect::SDCC_MCS51,
        image: ImageFormat::IntelHex,
        linker: Some("sdld"),
        startup: "SDCC 的 crt0（不是我们的 startup_*.c）",
        cites: &[
            "SDCC 4.6.4 手册 §3.3.7 p.38：-mmcs51 / --model-small（默认）/ --iram-size / --xram-size / --code-size",
            "SDCC 4.6.4 手册 §2.10 p.29：产物 sourcefile.ihx（Intel HEX）、.map/.mem/.sym；packihx 压缩",
            "SDCC 4.6.4 手册 §3.8 p.48：__interrupt (n) 的 ISR 写法",
        ],
    };

    /// avr-gcc + AVR（这一列的**事实**以 ATmega328P 为准；本机无 avr-gcc ⇒ 未实测编译）。
    ///
    /// 器件名（`-mmcu=`）不写在这里：它是**芯片包**的事实（同一份 avr-gcc 既能编
    /// atmega328p 也能编 attiny85），所以由 `[chip] target` 选出的指令集包/芯片包提供，
    /// 经 [`CBackend::device_flag`] 拼成 `-mmcu=<器件>`。
    pub const AVR_GCC: CBackend = CBackend {
        name: "avr-gcc",
        cc_bin: "avr-gcc",
        triple: TripleStyle::AvrMcu,
        dialect: Dialect::AVR_GCC,
        image: ImageFormat::ElfAndIntelHex,
        linker: Some("avr-gcc（用 -mmcu= 驱动 avr-ld + 器件 specs avr/avr5.x）"),
        startup: "avr-gcc 的 crt0（crtatmega328p.o）+ 器件向量表；不是我们的 startup_*.c",
        cites: &[
            "GCC 手册 AVR Options：-mmcu=mcu 选器件；-mrelax/-mno-interrupts 等（SHA-256 9e4b22abb4718021258c52a3cd8248889fd52b5466c5bbe0ae93bdfdd2c57085）",
            "avr-libc <avr/pgmspace.h>：PROGMEM 与 pgm_read_byte 一族（SHA-256 7524d744c2975a6c02c1b8023b1700c12bbb7a3acae17dd9a2f0cf8c40f0bb05）",
            "avr-libc <avr/interrupt.h>：ISR(vector) 宏与 _VECTOR(n) 向量号（SHA-256 e27f84bf908cae4d9cac0cb9f8774c141b73f6b8599a66e61e552fc277b7febc）",
            "avr-libc avr/iom328p.h：SFR 地址（_SFR_IO8 = 数据地址 0x20+IO）与 26 个向量号（SHA-256 c7227f0fb809ecd959087a79b3a8618bad60d1a6a92bc2050618e0c22f407024）",
        ],
    };

    /// Xtensa LX106（ESP8266 / ESP-12E）：**自研后端，不经过 C**。
    ///
    /// 这一列是"事实登记"，不是"已接线的后端"：`parse()` / `for_isa_arch()` 都还没有
    /// 返回它（第二阶段在 `zl build` 里按 `is_xtensa_isa` 分流）。它存在的意义是把
    /// "Xtensa 没有可用的 C 编译器、镜像由自己算"写死成数据，而不是散落在注释里。
    pub const XTENSA_LX106: CBackend = CBackend {
        name: "xtensa-lx106-self",
        // **没有外部编译器**：空串是刻意的（不是"默认 clang"）。
        cc_bin: "",
        triple: TripleStyle::SelfBuilt,
        dialect: Dialect::XTENSA_SELF,
        image: ImageFormat::IntelHex,
        linker: None,
        startup: "zl-cgen-xtensa 自己的启动代码（第二阶段：IRAM 入口 + 向量表；本批未实现）",
        cites: &[
            "Tensilica *Xtensa ISA Reference Manual*（2010，638 页）：逐条编码/操作语义（SHA-256 52c28fa26c5287825953c12bb69e4cd7683f46f2f0efa0994d1a78e6318dbd46）",
            "Espressif *Overview of Xtensa ISA* v0021604（2021-02-17）：指令格式 §2.4、编码表 §3（SHA-256 cce3a3135f7d66bf8836e130f287bde0a923301e7bf74af875ab472259b68402）",
            "ESP8266EX Datasheet v7.1 §3.1.1 p.12：CPU 是 Tensilica L106 32 位 RISC，并把读者指到 Xtensa ISA Summary（SHA-256 3a038e2fd3040ad06d95d41b16afc8292090339e9f8e728ce46a83db439cecf1）",
            "本机 LLVM 23.1.3 的 llvm-mc --version 目标清单里没有 xtensa（上游无 Xtensa 后端）；本机也没有 xtensa-*-gcc ⇒ 没有可用的 C 编译器",
        ],
    };

    /// 全部后端（顺序即文档/报错里的顺序）。
    pub const ALL: &'static [CBackend] = &[
        CBackend::CLANG_GNU11,
        CBackend::SDCC_MCS51,
        CBackend::AVR_GCC,
        CBackend::XTENSA_LX106,
    ];

    /// 从名字解析（`clang` / `clang-gnu11` / `sdcc` / `sdcc-mcs51`；别名见 `spec/packages.md`）。
    ///
    /// 只认**显式**别名，不做前缀/模糊匹配：后端名将来要进清单（`[target] backend = "…"`），
    /// 拼错时必须报错，不能"猜一个最像的"。
    pub fn parse(name: &str) -> Option<&'static CBackend> {
        Some(match name.trim() {
            "clang" | "gnu11" | "clang-gnu11" => &CBackend::CLANG_GNU11,
            "sdcc" | "mcs51" | "sdcc-mcs51" => &CBackend::SDCC_MCS51,
            "avr-gcc" | "avr" | "avr-gcc-gnu11" => &CBackend::AVR_GCC,
            _ => return None,
        })
    }

    /// 由指令集包的 `arch` 字段选后端（`arch` 为空 = 历史默认 Arm ⇒ clang）。
    ///
    /// 这是**唯一**的"目标事实 → 后端"判据。8051 的指令集包会写 `arch = "mcs51"`
    /// （SDCC 没有 `-march`，这个字段只用来选后端；见 spec/packages.md §4.2 的注）；
    /// AVR 的指令集包写 `arch = "avr5"` 这一族（`avr25`/`avr4`/`avr5`/`avr51` 都是
    /// avr-gcc 的 `-march` 档名，"5"就是 ATmega328P 那一档），同样只用来选后端。
    /// 现有 12 个指令集包的 `arch` 都是空或 `rv32*` ⇒ **全部落到 clang，行为零变化**。
    pub fn for_isa_arch(arch: Option<&str>) -> &'static CBackend {
        match arch {
            Some(a) if a == "mcs51" || a.starts_with("mcs51") => &CBackend::SDCC_MCS51,
            Some(a) if a == "avr" || a.starts_with("avr") => &CBackend::AVR_GCC,
            _ => &CBackend::CLANG_GNU11,
        }
    }

    /// 编译**一个源文件**时，除目标参数外的方言开关（顺序即命令行顺序）。
    ///
    /// 为什么放在这里：以前 `-std=gnu11` 与 `.S` 的 `-x assembler-with-cpp` 直接写在
    /// `crates/zl/src/main.rs` 的编译循环里；换一个 C 编译器时这两条是**必改项**
    ///（SDCC 没有 `-std=gnu11`，汇编源也不吃 `-x assembler-with-cpp`）。
    pub fn source_flags(&self, src_is_asm: bool) -> Vec<&'static str> {
        if src_is_asm {
            // 汇编源不吃 `-std=`（clang 会报 "argument unused"）。
            return match self.triple {
                TripleStyle::ClangTriple => vec!["-x", "assembler-with-cpp"],
                // SDCC 的汇编源是 `.asm`，预处理与 `-x` 都不是它的口径 ⇒ 不猜，返回空。
                // 8051 那条链**目前没有**任何 `.S` 源（要不要有是阶段 3 的事）。
                TripleStyle::SdccMachine => Vec::new(),
                // avr-gcc **是 GCC**：`-x assembler-with-cpp` 正是 GCC 自己认的语言名
                // （GCC 手册 -x 一节），且 `.S` 后缀本来就会走预处理 ⇒ 与 clang 同值。
                // 也就是说这一档**不引入**新行为，只是把"GCC 也吃这一对"写清楚。
                TripleStyle::AvrMcu => vec!["-x", "assembler-with-cpp"],
                // 自研后端根本没有编译器，也就不吃任何源文件开关。
                TripleStyle::SelfBuilt => Vec::new(),
            };
        }
        self.dialect.c_std_flag.into_iter().collect()
    }

    /// 目标参数（`--target=…` 那一族）。clang 由指令集包给；SDCC 只有机器开关。
    ///
    /// **clang 这条现在不由本模块产出**（唯一来源仍是
    /// `zl_pkg::target::Targeting::cc_flags`）—— 这里只给 SDCC 那侧的事实，避免"两处各写
    /// 一份 `-mcpu=`"的漂移。将来 `[target] backend = "sdcc"` 落地时，把两个来源合到这里。
    pub fn machine_flags(&self) -> Vec<&'static str> {
        match self.triple {
            TripleStyle::ClangTriple => Vec::new(),
            TripleStyle::SdccMachine => {
                // 手册 §3.3.7 p.38：`-mmcs51` 是机器选择（在手册的 "MCS51 Options" 一节里），
                // `--model-small` 是默认模型（写出来是为了不让默认值随版本变）。
                vec!["-mmcs51", "--model-small"]
            }
            // avr-gcc 的机器开关依赖**器件名**（`-mmcu=atmega328p`），不是架构常量 ⇒
            // 这里返回空，器件那一条走 [`CBackend::device_flag`]（它要一个参数）。
            TripleStyle::AvrMcu => Vec::new(),
            // 自研后端没有机器开关（没有编译器可传）。
            TripleStyle::SelfBuilt => Vec::new(),
        }
    }

    /// **器件级**机器开关：只有 avr-gcc 这一档需要（`-mmcu=<mcu>`）。
    ///
    /// 器件名是**芯片包**的事实，所以这个函数要一个参数；clang/SDCC 两档返回 `None`
    /// ⇒ 现有两条链**一个参数都不变**（零行为变化）。
    ///
    /// 出处：GCC 手册 AVR Options `-mmcu=mcu`（SHA-256
    /// `9e4b22abb4718021258c52a3cd8248889fd52b5466c5bbe0ae93bdfdd2c57085`）。
    /// 器件名写错时 avr-gcc 的报法是 `device-specs/specs-<名字>` 找不到 —— 所以这里
    /// **不做**大小写/前缀归一化，芯片包写什么就传什么（拼错必须报出来）。
    pub fn device_flag(&self, device: &str) -> Option<String> {
        match self.triple {
            TripleStyle::AvrMcu => Some(format!("-mmcu={device}")),
            TripleStyle::ClangTriple | TripleStyle::SdccMachine | TripleStyle::SelfBuilt => None,
        }
    }

    /// 这段 C 能不能被这个后端接受（按方言事实逐条判，返回**不能接受**的构造）。
    ///
    /// 注意：这是**静态判据**，不是"编过了"。它只回答"生成器用到了后端没有的扩展吗"，
    /// 编译期语义（宽度、指针、栈）由阶段 2 的 conformance 测试负责。
    pub fn rejects(&self, c: &str) -> Vec<crate::audit::Construct> {
        crate::audit::audit(c)
            .into_iter()
            .filter(|k| !self.dialect.gnu && k.kind.gnu_only())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **零行为变化的第一条护栏**：clang 这两条开关与改造前 `main.rs` 里写的逐字相同。
    /// （改造前：`else { c.arg("-std=gnu11") }` 与 `if .S { c.args(["-x","assembler-with-cpp"]) }`。）
    #[test]
    fn clang_source_flags_are_byte_identical() {
        assert_eq!(
            CBackend::CLANG_GNU11.source_flags(false),
            vec!["-std=gnu11"]
        );
        assert_eq!(
            CBackend::CLANG_GNU11.source_flags(true),
            vec!["-x", "assembler-with-cpp"]
        );
        // 机器参数仍由指令集包给，本模块对 clang 一个参数都不加。
        assert!(CBackend::CLANG_GNU11.machine_flags().is_empty());
    }

    /// 现有目标一个都不许被改判成 SDCC（这是"零行为变化"的判据本身）。
    #[test]
    fn existing_arch_values_all_resolve_to_clang() {
        for arch in [
            None,
            Some(""),
            Some("armv7m"),
            Some("rv32imc"),
            Some("rv32ec"),
            Some("rv32imac"),
        ] {
            assert_eq!(
                CBackend::for_isa_arch(arch).name,
                "clang",
                "arch={arch:?} 不该被改判"
            );
        }
        assert_eq!(CBackend::for_isa_arch(Some("mcs51")).name, "sdcc");
    }

    #[test]
    fn parse_accepts_short_and_long_names() {
        for n in ["clang", "clang-gnu11", "gnu11"] {
            assert_eq!(CBackend::parse(n).map(|b| b.name), Some("clang"), "{n}");
        }
        for n in ["sdcc", "sdcc-mcs51", "mcs51"] {
            assert_eq!(CBackend::parse(n).map(|b| b.name), Some("sdcc"), "{n}");
        }
        assert!(CBackend::parse("gcc").is_none());
    }

    /// SDCC 那一列的事实要与手册一致（改这里必须同时改 `cites` 里的页码）。
    #[test]
    fn sdcc_dialect_facts_follow_manual() {
        let d = Dialect::SDCC_MCS51;
        assert_eq!((d.int_bits, d.long_bits, d.longlong_bits), (16, 32, 64));
        assert_eq!(d.generic_ptr_bytes, 3);
        assert!(!d.gnu);
        assert_eq!(d.code_space, Some("__code"));
        assert_eq!(d.interrupt_key, Some("__interrupt"));
        assert_eq!(
            CBackend::SDCC_MCS51.machine_flags(),
            vec!["-mmcs51", "--model-small"]
        );
        assert_eq!(CBackend::SDCC_MCS51.image, ImageFormat::IntelHex);
        // 汇编源在 SDCC 上没有已验证的口径 ⇒ 一个开关都不发（不猜）。
        assert!(CBackend::SDCC_MCS51.source_flags(true).is_empty());
    }

    /// GNU 专有构造：clang 收，SDCC 拒。
    #[test]
    fn gnu_only_construct_is_rejected_by_sdcc_only() {
        let c = "void f(void) {\n  x = ({ u8 t = 0; if (a) { t = 1; } t; });\n}\n";
        assert!(CBackend::CLANG_GNU11.rejects(c).is_empty(), "clang 应接受");
        let bad = CBackend::SDCC_MCS51.rejects(c);
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].kind.name(), "stmt-expr");
        assert_eq!(bad[0].count, 1);
        assert_eq!(bad[0].first_line, 2);
    }

    /// AVR 那一列的事实要与 avr-libc / GCC 手册一致（改这里必须同时改 `cites` 与
    /// docs/15 §S65 的出处）。
    ///
    /// 这里面**每一条都是"登记的事实"，不是"avr-gcc 编过的证据"**：本机没有 avr-gcc。
    /// 其中三条（`int`/`long`/指针宽度）另有本机 clang 23 的 AVR 后端实测支撑
    /// （`__SIZEOF_INT__=2`、`__SIZEOF_LONG__=4`、`__SIZEOF_POINTER__=2`、`__AVR_ARCH__=5`）。
    #[test]
    fn avr_dialect_facts_follow_avr_libc() {
        let d = Dialect::AVR_GCC;
        // 16 位 int / 32 位 long / 64 位 long long（avr5 ABI）
        assert_eq!((d.int_bits, d.long_bits, d.longlong_bits), (16, 32, 64));
        // 2 字节通用指针（avr5：Flash ≤ 64 KB、无外部 RAM）
        assert_eq!(d.generic_ptr_bytes, 2);
        // avr-gcc 就是 GCC：GNU 扩展可用（与 SDCC 那一列相反）
        assert!(d.gnu);
        assert_eq!(d.c_std_flag, Some("-std=gnu11"));
        // 只读常量进程序空间：PROGMEM + pgm_read_byte
        assert_eq!(d.code_space, Some("PROGMEM"));
        // 中断函数写法：avr-libc 的 ISR(vector) 宏
        assert_eq!(d.interrupt_key, Some("ISR"));
        // SFR 写法：_SFR_MEM8 / _SFR_IO8
        assert_eq!(d.sfr_key, Some("_SFR_MEM8"));
        // AVR 默认可重入 ⇒ 与 clang 同义（None = 默认就重入）
        assert_eq!(d.reentrant_key, None);
        // 没有内存模型这一维（那是 SDCC 的 --model-*）
        assert_eq!(d.model_flag, None);
    }

    /// AVR 的后端选择只由 `arch = "avr*"`（或显式名字）触发。
    #[test]
    fn avr_backend_is_selected_by_arch_prefix_only() {
        assert_eq!(CBackend::for_isa_arch(Some("avr5")).name, "avr-gcc");
        // avr-gcc 的 -march 档名都该落到同一列
        for arch in ["avr", "avr25", "avr4", "avr5", "avr51"] {
            assert_eq!(
                CBackend::for_isa_arch(Some(arch)).name,
                "avr-gcc",
                "arch={arch}"
            );
        }
        // 不许把别的架构吸进来（前缀匹配只认 "avr"）
        for arch in [
            None,
            Some(""),
            Some("armv7m"),
            Some("rv32imc"),
            Some("mcs51"),
        ] {
            assert_ne!(
                CBackend::for_isa_arch(arch).name,
                "avr-gcc",
                "arch={arch:?} 不该被改判成 avr-gcc"
            );
        }
        for n in ["avr-gcc", "avr", "avr-gcc-gnu11"] {
            assert_eq!(CBackend::parse(n).map(|b| b.name), Some("avr-gcc"), "{n}");
        }
        assert!(
            CBackend::parse("avr32").is_none(),
            "AVR32 是另一颗核，不许吸附"
        );
    }

    /// **零行为变化的第二条护栏**：AVR 这一列的 `device_flag`/`machine_flags`/`source_flags`
    /// 只在 avr 档上有值；clang 与 SDCC 两列一个参数都不变。
    #[test]
    fn avr_column_adds_no_flags_to_other_backends() {
        // 器件开关只属于 avr-gcc
        assert_eq!(
            CBackend::AVR_GCC.device_flag("atmega328p"),
            Some("-mmcu=atmega328p".to_string())
        );
        assert_eq!(CBackend::CLANG_GNU11.device_flag("atmega328p"), None);
        assert_eq!(CBackend::SDCC_MCS51.device_flag("atmega328p"), None);
        // avr 的机器参数靠器件名，不在这张静态表里
        assert!(CBackend::AVR_GCC.machine_flags().is_empty());
        // 方言开关与 clang 同值（avr-gcc 就是 GCC）
        assert_eq!(
            CBackend::AVR_GCC.source_flags(false),
            CBackend::CLANG_GNU11.source_flags(false)
        );
        assert_eq!(
            CBackend::AVR_GCC.source_flags(true),
            CBackend::CLANG_GNU11.source_flags(true)
        );
        // 镜像：AVR 是 ELF + objcopy 出的 Intel HEX，与 SDCC 的"只有 HEX"不同
        assert_eq!(CBackend::AVR_GCC.image, ImageFormat::ElfAndIntelHex);
        assert_eq!(CBackend::AVR_GCC.image.name(), "elf+intel-hex");
        // 表里顺序：clang 仍是第 0 个（报错/文档按这个顺序说"可用后端"）
        assert_eq!(CBackend::ALL[0].name, "clang");
        assert_eq!(CBackend::ALL[1].name, "sdcc");
        assert_eq!(CBackend::ALL[2].name, "avr-gcc");
    }

    /// avr-gcc 收 GNU 扩展（语句表达式是 `if`/`match` 表达式的实现方式）⇒ 不许被拒。
    #[test]
    fn avr_gcc_accepts_gnu_stmt_expr() {
        let c = "void f(void) {\n  x = ({ u8 t = 0; if (a) { t = 1; } t; });\n}\n";
        assert!(
            CBackend::AVR_GCC.rejects(c).is_empty(),
            "avr-gcc 是 GCC，语句表达式必须被接受"
        );
    }

    /// **第四列（Xtensa）是事实登记，不是已接线后端**：
    ///
    /// * 没有外部编译器（`cc_bin` 空、`linker` 空、`triple = SelfBuilt`）；
    /// * 不产生任何编译开关（`source_flags` / `machine_flags` / `device_flag` 全空）；
    /// * `parse()` 不认它、`for_isa_arch(Some("xtensa"))` 仍返回 clang
    ///   ⇒ 现有 12 个指令集包与所有已通路径**一个字节都不变**；
    /// * 镜像只有 Intel HEX（我们自己的 `zl-cgen-xtensa` 出，不经过 objcopy/esptool）。
    #[test]
    fn xtensa_column_is_self_built_and_inert() {
        assert_eq!(CBackend::XTENSA_LX106.name, "xtensa-lx106-self");
        assert_eq!(CBackend::XTENSA_LX106.cc_bin, "");
        assert_eq!(CBackend::XTENSA_LX106.triple, TripleStyle::SelfBuilt);
        assert_eq!(CBackend::XTENSA_LX106.image, ImageFormat::IntelHex);
        assert!(CBackend::XTENSA_LX106.linker.is_none());
        assert!(CBackend::XTENSA_LX106.source_flags(false).is_empty());
        assert!(CBackend::XTENSA_LX106.source_flags(true).is_empty());
        assert!(CBackend::XTENSA_LX106.machine_flags().is_empty());
        assert_eq!(CBackend::XTENSA_LX106.device_flag("esp8266"), None);
        // 表里第 4 列（顺序：clang / sdcc / avr-gcc / xtensa）
        assert_eq!(CBackend::ALL.len(), 4);
        assert_eq!(CBackend::ALL[3].name, "xtensa-lx106-self");
        // **本批不接线**：名字解析与 arch 判据都不返回它。
        assert_eq!(CBackend::parse("xtensa-lx106-self").map(|b| b.name), None);
        assert_eq!(
            CBackend::for_isa_arch(Some("xtensa")).name,
            "clang",
            "for_isa_arch 的接线是第二阶段；现在必须保持零行为变化"
        );
    }
}
