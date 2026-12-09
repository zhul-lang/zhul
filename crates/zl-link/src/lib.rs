//! zl-link —— 目标文件检查与资源报告（真机档）。
//!
//! 本机可能没有 `arm-none-eabi-gcc` / `ld.lld`，因此 `zl build` 的真机档分两步：
//! 1. **编译**：用 `cc --target=thumbv7m-none-eabi` 产出 ELF 目标文件（clang 天然是交叉编译器）；
//! 2. **检查与报告**：本 crate **自己解析 ELF**（段表 + 符号表），算出 Flash / RAM 占用、
//!    校验向量表与复位入口，并对芯片容量做检查（`E9120`）。
//!
//! 若系统里存在真正的链接器（`arm-none-eabi-gcc` 或 `ld.lld`），再走完整链接产出 `.elf` / `.bin`。
//!
//! 设计依据：[`docs/06`](../../docs/06-编译器后端与运行时.md) ｜ [`docs/13`](../../docs/13-硬件产出与电气检查.md)

use std::collections::HashMap;
use std::path::Path;

pub mod artifacts;

/// 测试夹具（手工拼 ELF）。只在测试构建里存在 —— 手工拼 ELF 是"用真产物验证"的补充，
/// 不是替代：`elf_to_bin` 另有"拿真链接产物跑"的断言。
#[cfg(test)]
pub(crate) mod tests_support;

use zl_diag::Diagnostic;
use zl_rt::{MemoryMap, STM32F103C8T6};

/// 一个段的占用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// 段名。
    pub name: String,
    /// 大小（字节）。
    pub size: u32,
    /// 是否占用 RAM（`.data` / `.bss` / `COMMON`）。
    pub ram: bool,
    /// 是否占用 Flash（`.text` / `.rodata` / `.isr_vector` / `.data` 的初值）。
    pub flash: bool,
}

/// 资源报告。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// 各段。
    pub sections: Vec<Section>,
    /// Flash 占用（字节）。
    pub flash: u32,
    /// RAM 静态占用（字节，不含栈）。
    pub ram_static: u32,
    /// 栈上界（字节）——禁递归换来"可静态计算"。
    pub stack_bound: u32,
    /// 符号表（名字 → 地址）。
    pub symbols: HashMap<String, u32>,
}

impl Report {
    /// 检查容量上限；超限报 `E9120`。
    pub fn check_capacity(&self, map: &MemoryMap) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let total_ram = self.ram_static + self.stack_bound;
        if self.flash > map.flash_len {
            out.push(Diagnostic::new("E9120").note(format!(
                "Flash 占用 {} B 超过芯片的 {} B",
                self.flash, map.flash_len
            )));
        }
        if total_ram > map.ram_len {
            out.push(Diagnostic::new("E9120").note(format!(
                "RAM 占用 {} B（静态 {} + 栈上界 {}）超过芯片的 {} B",
                total_ram, self.ram_static, self.stack_bound, map.ram_len
            )));
        }
        out
    }

    /// 一行摘要（`zl build` 输出用）。
    pub fn summary(&self, map: &MemoryMap) -> String {
        format!(
            "Flash {}/{} B（{:.1}%）｜ RAM 静态 {}+栈上界 {}={}/{} B（{:.1}%）",
            self.flash,
            map.flash_len,
            100.0 * f64::from(self.flash) / f64::from(map.flash_len),
            self.ram_static,
            self.stack_bound,
            self.ram_static + self.stack_bound,
            map.ram_len,
            100.0 * f64::from(self.ram_static + self.stack_bound) / f64::from(map.ram_len),
        )
    }
}

/// 一个 ELF 段。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElfSection {
    /// 段名。
    pub name: String,
    /// 装载地址（可重定位文件里通常为 0）。
    pub addr: u32,
    /// 大小（字节）。
    pub size: u32,
    /// 段标志（`SHF_ALLOC` = 0x2，`SHF_WRITE` = 0x1，`SHF_EXEC` = 0x4）。
    pub flags: u64,
    /// 段数据在文件中的偏移。
    pub offset: u32,
}

impl ElfSection {
    /// 是否占用地址空间（进最终镜像）。
    pub fn is_alloc(&self) -> bool {
        self.flags & 0x2 != 0
    }
}

/// 一个 ELF 目标文件的解析结果。
#[derive(Debug, Clone, Default)]
pub struct ObjectFile {
    /// 段。
    pub sections: Vec<ElfSection>,
    /// 符号（名字 → 值）。
    pub symbols: HashMap<String, u32>,
    /// 符号大小（名字 → `st_size`）。
    ///
    /// 用来做"某个函数真的编出了代码"这类**按大小**的判断：只看符号是否存在，
    /// 一个空壳函数也会通过 —— 那正是要防的静默错。
    pub symbol_sizes: HashMap<String, u32>,
    /// 未定义符号。
    pub undefined: Vec<String>,
}

/// 解析 ELF32（小端；ARM 目标文件）。
///
/// 只实现报告所需的部分：段表、`.shstrtab`、`.symtab`/`.strtab`。
pub fn parse_elf(data: &[u8]) -> Result<ObjectFile, String> {
    if data.len() < 52 || &data[0..4] != b"\x7fELF" {
        return Err("不是 ELF 文件".to_string());
    }
    if data[4] != 1 {
        return Err("只支持 ELF32".to_string());
    }
    let u16_at = |o: usize| u16::from_le_bytes([data[o], data[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]);
    let shoff = u32_at(32) as usize;
    let shentsize = u16_at(46) as usize;
    let shnum = u16_at(48) as usize;
    let shstrndx = u16_at(50) as usize;
    if shoff == 0 || shnum == 0 || shentsize == 0 {
        return Err("没有段表".to_string());
    }
    // ELF32 段头：name(0) type(4) flags(8) addr(12) offset(16) size(20) link(24) info(28)
    let section = |i: usize| -> (u32, u32, u64, u32, u32, u32) {
        let b = shoff + i * shentsize;
        (
            u32_at(b),
            u32_at(b + 4),
            u64::from(u32_at(b + 8)),
            u32_at(b + 12),
            u32_at(b + 16),
            u32_at(b + 20),
        )
    };
    let strtab_of = |idx: usize| -> Vec<u8> {
        let (_, _, _, _, off, size) = section(idx);
        data[off as usize..(off + size) as usize].to_vec()
    };
    let shstr = strtab_of(shstrndx);
    let name_of = |off: u32, tab: &[u8]| -> String {
        let start = off as usize;
        let end = tab[start..]
            .iter()
            .position(|c| *c == 0)
            .map(|p| start + p)
            .unwrap_or(tab.len());
        String::from_utf8_lossy(&tab[start..end]).to_string()
    };

    let mut out = ObjectFile::default();
    let mut symtab: Option<usize> = None;
    for i in 0..shnum {
        let (name_off, _ty, flags, addr, offset, size) = section(i);
        let name = name_of(name_off, &shstr);
        out.sections.push(ElfSection {
            name: name.clone(),
            addr,
            size,
            flags,
            offset,
        });
        if name == ".symtab" {
            symtab = Some(i);
        }
    }
    if let Some(i) = symtab {
        let (_, _, _, _, off, size) = section(i);
        let link = u32_at(shoff + i * shentsize + 24) as usize;
        let strtab = strtab_of(link);
        let count = size as usize / 16;
        for k in 0..count {
            let b = off as usize + k * 16;
            let n = u32_at(b);
            let value = u32_at(b + 4);
            let st_size = u32_at(b + 8);
            let shndx = u16_at(b + 14);
            // `st_info` 的高 4 位是绑定（STB_LOCAL=0 / STB_GLOBAL=1 / STB_WEAK=2）。
            let weak = (data[b + 12] >> 4) == 2;
            let name = name_of(n, &strtab);
            if name.is_empty() {
                continue;
            }
            if shndx == 0 {
                // **弱未定义符号不算"缺符号"**：按 ELF 的语义它由链接器解析成 0，
                // 那是 esp-idf / FreeRTOS 的**钩子**用法（`port_start_app_hook`、
                // `esp_task_wdt_isr_user_handler`、lwIP 的 `block_absorb_post_hook`）——
                // 没实现就是"不挂这个钩子"，链接完全合法。把这些算成错误会让
                // "链进了 esp-idf 的固件"永远过不了"未定义符号 == 0"这条门禁。
                if !weak {
                    out.undefined.push(name);
                }
            } else {
                out.symbol_sizes.insert(name.clone(), st_size);
                out.symbols.insert(name, value);
            }
        }
    }
    Ok(out)
}

/// 一个 ELF 程序头里打包 `.bin` 需要的字段。
///
/// **为什么需要它**：段头（section header）里只有**运行地址**（`sh_addr` = VMA）；一个段的
/// **装载地址**（LMA，即"上电时这些字节在 Flash 的哪里"）只写在程序头里
/// （`p_paddr`）。带初值的 `.data` 正是 VMA 在 RAM、LMA 在 Flash 的段 ——
/// 按 VMA 筛就会把它的初值**漏出** `.bin`，烧进去的固件 `_sidata` 指向空白。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElfSegment {
    /// 程序头类型（`PT_LOAD` = 1）。
    pub kind: u32,
    /// 该段数据在文件中的偏移。
    pub offset: u32,
    /// 装载地址（LMA）。
    pub lma: u32,
    /// 文件中的字节数（`p_filesz`；`.bss` 这类只有 `memsz` 的是 0）。
    pub filesz: u32,
}

/// 解析 ELF32 的程序头表（没有程序头时返回空表）。
///
/// 只做打包 `.bin` 需要的事：`PT_LOAD` 的 `p_offset` / `p_paddr` / `p_filesz`。
pub fn parse_program_headers(data: &[u8]) -> Vec<ElfSegment> {
    if data.len() < 52 {
        return Vec::new();
    }
    let u16_at = |o: usize| u16::from_le_bytes([data[o], data[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]);
    let phoff = u32_at(28) as usize;
    let phentsize = u16_at(42) as usize;
    let phnum = u16_at(44) as usize;
    if phoff == 0 || phnum == 0 || phentsize < 32 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(phnum);
    for i in 0..phnum {
        let b = phoff + i * phentsize;
        if b + 32 > data.len() {
            break; // 表被截断：已读到的照用，不 panic
        }
        out.push(ElfSegment {
            kind: u32_at(b),
            offset: u32_at(b + 4),
            lma: u32_at(b + 12),
            filesz: u32_at(b + 16),
        });
    }
    out
}

/// **链接产物**上的那一组数字（报告里唯一"能烧进 Flash 的字节数"来源）。
///
/// 为什么需要它：段大小的**和**只是上界 —— 链接器的 `--gc-sections` 会把没被引用的段丢掉，
/// 那也是为什么 `-ffunction-sections` 才有意义。此前报告是按**目标文件**汇总的，
/// 于是"带了但没用到"的代码会被算进 Flash 占用（实测：`record-point` 的 M3 release
/// 报告 3078 B，而 `app.bin` 只有 520 B）。现在报告从**链接产物**出，
/// 而"构建缓存命中时也要能重印报告"这条要求也顺势满足了（产物在，`.o` 可能已被清）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageFacts {
    /// Flash 镜像字节数＝`app.bin` 的长度（链接器排完版、`--gc-sections` 回收之后的结果）。
    pub flash: u32,
    /// RAM 静态占用（`.data` + `.bss` + `COMMON`，不含栈）。
    pub ram_static: u32,
}

/// 从**链接产物**（`app.elf` + `app.bin`）出资源报告。
///
/// 与 [`report`] 的分工：那条按目标文件汇总（给出"每个函数多大"的明细，用于诊断），
/// 这条给出**真正交付的那份镜像**的占用。段明细按 ELF 的 `SHF_ALLOC` 段列出，
/// 读法与 `--gc-sections` 之后的结果一致。
///
/// `stack_bound` 由调用方给出（编译器静态算出的栈上界；此处不重新分析调用图）；
/// 符号表从 ELF 的 `.symtab` 读 —— **回收之后**还剩的那些正是"固件里真有的函数"，
/// 这也让"某个函数真的编出了代码"这类判断不会被死代码骗过。
pub fn report_from_elf(elf: &[u8], image: ImageFacts, stack_bound: u32) -> Result<Report, String> {
    let o = parse_elf(elf)?;
    let mut sections: Vec<Section> = Vec::new();
    for sec in &o.sections {
        // 只列会进镜像的段（`.symtab`/`.shstrtab`/`.comment`/调试段都不是）
        if !sec.is_alloc() || sec.size == 0 {
            continue;
        }
        let ram =
            sec.name.starts_with(".data") || sec.name.starts_with(".bss") || sec.name == "COMMON";
        let flash = sec.name.starts_with(".text")
            || sec.name.starts_with(".rodata")
            || sec.name.starts_with(".isr_vector");
        if !(ram || flash) {
            continue;
        }
        sections.push(Section {
            name: sec.name.clone(),
            size: sec.size,
            ram,
            flash,
        });
    }
    sections.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Report {
        sections,
        flash: image.flash,
        ram_static: image.ram_static,
        stack_bound,
        symbols: o.symbols.clone(),
    })
}

/// 汇总多个目标文件，产出资源报告。
///
/// `stack_bound` 由调用方给出（编译器静态算出的栈上界；此处不重新分析调用图）。
///
/// **注意**：这是"按目标文件汇总"的口径，段大小之和是 Flash 占用的**上界**
///（`--gc-sections` 之后会更小）。要"能烧进 Flash 的字节数"，用
/// [`report_from_elf`] + [`ImageFacts`]。
pub fn report(objects: &[ObjectFile], stack_bound: u32) -> Report {
    let mut by_name: HashMap<String, Section> = HashMap::new();
    let mut symbols = HashMap::new();
    for o in objects {
        for sec in &o.sections {
            let name = &sec.name;
            // 只统计会进最终镜像的段
            let ram = name.starts_with(".data") || name.starts_with(".bss") || name == "COMMON";
            let flash = name.starts_with(".text")
                || name.starts_with(".rodata")
                || name.starts_with(".isr_vector");
            if !(ram || flash) {
                continue;
            }
            let e = by_name.entry(name.clone()).or_insert(Section {
                name: name.clone(),
                size: 0,
                ram,
                flash,
            });
            e.size += sec.size;
        }
        for (n, v) in &o.symbols {
            symbols.entry(n.clone()).or_insert(*v);
        }
    }
    let mut sections: Vec<Section> = by_name.into_values().collect();
    sections.sort_by(|a, b| a.name.cmp(&b.name));
    let mut flash = 0u32;
    let mut ram_static = 0u32;
    for s in &sections {
        if s.flash {
            flash += s.size;
        }
        if s.ram {
            ram_static += s.size;
        }
        // `.data` 的初值同时占 Flash 与 RAM
        if s.ram && s.name.starts_with(".data") {
            flash += s.size;
        }
    }
    Report {
        sections,
        flash,
        ram_static,
        stack_bound,
        symbols,
    }
}

/// 一个函数的栈帧信息（语言层：局部变量 + 形参）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnFrame {
    /// 函数名。
    pub name: String,
    /// 语言层帧大小（字节）。
    pub frame: u32,
    /// 它调用的函数。
    pub callees: Vec<String>,
}

/// 静态栈上界：调用图上**最长的帧累加路径** + 中断嵌套预留。
///
/// 这是"禁递归"换来的能力（[`spec/language-semantics.md`](../../spec/language-semantics.md)§2）：
/// 有环时这个计算没有意义，因此 `E7001` 是这个报告的前提。
///
/// **注意**：我们生成 C，最终帧大小由 C 编译器决定；因此这里按语言层帧累加，
/// 并对每帧加余量（`MARGIN_PER_FRAME`）覆盖保存寄存器与对齐开销。
pub fn stack_bound(fns: &[FnFrame], isr_reserve: u32) -> u32 {
    /// 每帧的编译器开销余量（保存寄存器、对齐、临时量）。
    pub const MARGIN_PER_FRAME: u32 = 16;
    let index: HashMap<&str, &FnFrame> = fns.iter().map(|f| (f.name.as_str(), f)).collect();
    fn depth(name: &str, index: &HashMap<&str, &FnFrame>, seen: &mut Vec<String>) -> u32 {
        if seen.iter().any(|s| s == name) {
            return 0; // 递归已被 E7001 拦住；这里防御性截断
        }
        let Some(f) = index.get(name) else {
            return 0;
        };
        seen.push(name.to_string());
        let mut worst = 0u32;
        for c in &f.callees {
            worst = worst.max(depth(c, index, seen));
        }
        seen.pop();
        f.frame
            .saturating_add(MARGIN_PER_FRAME)
            .saturating_add(worst)
    }
    let mut best = 0u32;
    for f in fns {
        let mut seen = Vec::new();
        best = best.max(depth(&f.name, &index, &mut seen));
    }
    best.saturating_add(isr_reserve)
}

/// 链接器种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkerKind {
    /// `arm-none-eabi-gcc`（GNU 交叉工具链）
    ArmGcc,
    /// LLVM 的 `ld.lld` / `rust-lld`（GNU flavor）
    Lld,
}

/// 可用的链接器。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linker {
    /// 可执行文件路径。
    pub program: String,
    /// 种类（决定命令行与后续工具）。
    pub kind: LinkerKind,
    /// 需要设置的环境变量（`rust-lld` 需要 `DYLD_LIBRARY_PATH` 指向 rustc 的 `lib`）。
    pub env: Vec<(String, String)>,
}

impl Linker {
    /// 短名（报告用）。
    pub fn name(&self) -> String {
        let base = Path::new(&self.program)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&self.program);
        if self.env.is_empty() {
            base.to_string()
        } else {
            format!("{base}（已修正 libLLVM 路径）")
        }
    }
}

fn runs(program: &str, env: &[(String, String)], args: &[&str]) -> bool {
    let mut c = std::process::Command::new(program);
    for (k, v) in env {
        c.env(k, v);
    }
    c.args(args)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// 找一个能用的 ELF 链接器（默认按 **Arm** 目标找；非 Arm 用 [`find_linker_for`]）。
///
/// 顺序：`arm-none-eabi-gcc` → `ld.lld` → **`rust-lld`（带 `DYLD_LIBRARY_PATH` 修正）**。
/// 最后一条是 macOS 上的常见情况：rustup 装了 `rust-lld`，但它按 `@rpath` 找
/// `libLLVM.dylib` 会失败（库其实在 `<sysroot>/lib/`），设置环境变量即可使用。
pub fn find_linker() -> Option<Linker> {
    find_linker_for(zl_rt::BareArch::Arm)
}

/// 按**架构**找链接器。
///
/// 为什么必须分开：`arm-none-eabi-gcc` 只会在 Arm 目标上派上用场 —— 让它去链 RISC-V
/// 目标文件（`ld.lld -m elf32lriscv` 才是对的）只会得到一个与硬件无关的报错。
/// 非 Arm 目标因此跳过它，直接找 LLD（`ld.lld` / `rust-lld` 都支持 elf32lriscv）。
pub fn find_linker_for(arch: zl_rt::BareArch) -> Option<Linker> {
    if arch == zl_rt::BareArch::Arm && runs("arm-none-eabi-gcc", &[], &["--version"]) {
        return Some(Linker {
            program: "arm-none-eabi-gcc".to_string(),
            kind: LinkerKind::ArmGcc,
            env: Vec::new(),
        });
    }
    if runs("ld.lld", &[], &["--version"]) {
        return Some(Linker {
            program: "ld.lld".to_string(),
            kind: LinkerKind::Lld,
            env: Vec::new(),
        });
    }
    // rust-lld：先直接试，失败则带上 sysroot/lib
    if let Some(path) = rust_lld_path() {
        // rust-lld 是"通用驱动"，必须带 flavor 才会正常退出
        let probe = ["-flavor", "gnu", "--version"];
        if runs(&path, &[], &probe) {
            return Some(Linker {
                program: path,
                kind: LinkerKind::Lld,
                env: Vec::new(),
            });
        }
        if let Some(lib) = rust_sysroot_lib() {
            let env = vec![("DYLD_LIBRARY_PATH".to_string(), lib)];
            if runs(&path, &env, &probe) {
                return Some(Linker {
                    program: path,
                    kind: LinkerKind::Lld,
                    env,
                });
            }
        }
    }
    None
}

fn rust_sysroot() -> Option<String> {
    let out = std::process::Command::new("rustc")
        .args(["--print", "sysroot"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// `<sysroot>/lib/rustlib/<host>/bin/rust-lld`
pub fn rust_lld_path() -> Option<String> {
    let sys = rust_sysroot()?;
    let rustlib = Path::new(&sys).join("lib/rustlib");
    for entry in std::fs::read_dir(rustlib).ok()? {
        let dir = entry.ok()?.path();
        let lld = dir.join("bin/rust-lld");
        if lld.is_file() {
            return Some(lld.display().to_string());
        }
    }
    None
}

/// `<sysroot>/lib`（`libLLVM.dylib` 所在处）
pub fn rust_sysroot_lib() -> Option<String> {
    let sys = rust_sysroot()?;
    let lib = Path::new(&sys).join("lib");
    lib.is_dir().then(|| lib.display().to_string())
}

/// 链接时额外要的两件事（目前只有 vendor 了 esp-idf 组件的那条链会用到）。
///
/// **为什么不是默认行为**：这两条都会改变链接器对**所有**输入的处置方式，而其它芯片的
/// 构建路径这些年一直是"三个段 + `--gc-sections`"，把它们变成默认等于悄悄改所有产物。
/// 用法只有一处：`crates/zl/src/main.rs` 里存在 `vendor/idf/idf.toml` 时。
#[derive(Debug, Clone, Copy, Default)]
pub struct LinkExtras {
    /// 传 `--no-relax`。RISC-V 的 linker relaxation 会改写 `j`/`jal`/`auipc+jalr`，
    /// 而 esp-idf 的异常向量表（`.exception_vectors.text`）**每项固定 4 字节**、由
    /// `mtvec` 按索引跳 —— 被改写就全错位（真实现象：rust-lld 直接报
    /// `relocation R_RISCV_JAL out of range`）。
    pub no_relax: bool,
    /// 把归档包进 `--start-group … --end-group`（组件之间互相引用，顺序不该成为谜）。
    pub group_archives: bool,
}

/// 执行链接，产出 `.elf` 与 `.bin`。
///
/// `.bin` 由**本 crate 自己**从 ELF 里抽出来（不依赖 `objcopy`），
/// 因此即使只有链接器、没有 binutils 也能产出可烧写的镜像。
#[allow(clippy::too_many_arguments)] // 链接本来就这么多输入（对象/脚本/产物/内存/架构），再包一层只是换个地方写
pub fn link(
    linker: &Linker,
    objects: &[String],
    ld_script: &Path,
    out_elf: &Path,
    out_bin: &Path,
    map: &MemoryMap,
    cpu: &str,
    arch: zl_rt::BareArch,
) -> Result<String, String> {
    link_with_archives(
        linker,
        objects,
        &[],
        ld_script,
        out_elf,
        out_bin,
        map,
        cpu,
        arch,
        LinkExtras::default(),
    )
}

/// 与 [`link`] 同一条路，但可以**再带一批归档**（`.a`）与 [`LinkExtras`] 的两条开关。
///
/// 归档走 `--start-group/--end-group`：静态库之间的引用是双向的（A 的成员引用 B 的符号、
/// B 的成员又引用 A 的），不包成一组的话链接顺序会决定成败 —— 那是给使用者埋雷。
#[allow(clippy::too_many_arguments)] // 同上：链接输入本来就多
pub fn link_with_archives(
    linker: &Linker,
    objects: &[String],
    archives: &[String],
    ld_script: &Path,
    out_elf: &Path,
    out_bin: &Path,
    map: &MemoryMap,
    cpu: &str,
    arch: zl_rt::BareArch,
    extras: LinkExtras,
) -> Result<String, String> {
    let mut c = std::process::Command::new(&linker.program);
    for (k, v) in &linker.env {
        c.env(k, v);
    }
    match linker.kind {
        LinkerKind::ArmGcc => {
            c.arg(format!("-mcpu={cpu}"))
                .arg("-mthumb")
                .arg("-nostdlib")
                // 死代码消除：没有它，编译期的 `-ffunction-sections` 等于白传
                .arg("-Wl,--gc-sections")
                .arg("-T")
                .arg(ld_script)
                .arg(format!(
                    "-Wl,-Map={}",
                    out_elf.with_extension("map").display()
                ));
        }
        LinkerKind::Lld => {
            c.arg("-flavor")
                .arg("gnu")
                .arg("-m")
                // 机器类型按**架构**选：Arm 用 armelf，RISC-V 用 elf32lriscv。
                // 写死 armelf 的话，RISC-V 目标文件会拿到「格式不匹配」这类与用户无关的报错。
                .arg(match arch {
                    zl_rt::BareArch::Arm => "armelf",
                    zl_rt::BareArch::RiscV => "elf32lriscv",
                })
                // 死代码消除（与 ArmGcc 那支一致）
                .arg("--gc-sections");
            if extras.no_relax {
                c.arg("--no-relax");
            }
            c.arg("-T")
                .arg(ld_script)
                .arg("--Map=".to_string() + &out_elf.with_extension("map").display().to_string());
        }
    }
    for o in objects {
        c.arg(o);
    }
    if !archives.is_empty() {
        if extras.group_archives {
            c.arg("--start-group");
        }
        for a in archives {
            c.arg(a);
        }
        if extras.group_archives {
            c.arg("--end-group");
        }
    }
    c.arg("-o").arg(out_elf);
    let out = c
        .output()
        .map_err(|e| format!("无法执行 {}：{e}", linker.program))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string());
    }
    // 从 ELF 生成 bin（自己做，不依赖 objcopy）
    let elf_bytes =
        std::fs::read(out_elf).map_err(|e| format!("读取 {} 失败：{e}", out_elf.display()))?;
    let bin = elf_to_bin(&elf_bytes, map)?;
    std::fs::write(out_bin, &bin).map_err(|e| format!("写 {} 失败：{e}", out_bin.display()))?;
    // 另外两种格式（zhul-simulation的装载契约收 elf/bin/hex 三者之一 + 可选符号表）：
    // **在同一处产出**，别处不用再各写一遍。
    let hex_path = out_bin.with_extension("hex");
    let hex = artifacts::bin_to_hex(&bin, map.flash_origin);
    std::fs::write(&hex_path, &hex).map_err(|e| format!("写 {} 失败：{e}", hex_path.display()))?;
    let sym_path = out_bin.with_extension("sym");
    let sym = artifacts::symbols_text(&elf_bytes)?;
    std::fs::write(&sym_path, &sym).map_err(|e| format!("写 {} 失败：{e}", sym_path.display()))?;
    Ok(format!(
        "已链接 {}；Flash 镜像 {}（{} 字节）+ app.hex + app.sym",
        out_elf.display(),
        out_bin.display(),
        bin.len(),
    ))
}

/// 从 ELF 里抽出一个段的装载地址与内容。
pub fn section_of<'a>(elf: &'a [u8], name: &str) -> Option<(u32, &'a [u8])> {
    let o = parse_elf(elf).ok()?;
    let sec = o.sections.iter().find(|s| s.name == name)?;
    let start = sec.offset as usize;
    let end = start + sec.size as usize;
    elf.get(start..end).map(|d| (sec.addr, d))
}

/// ELF 入口地址。
pub fn entry_point(elf: &[u8]) -> Option<u32> {
    (elf.len() >= 28).then(|| u32::from_le_bytes([elf[24], elf[25], elf[26], elf[27]]))
}

/// 把 ELF 里的 Flash 内容拼成可烧写的 `.bin`（按 `flash_origin` 对齐）。
///
/// **按装载地址（LMA）取，不按运行地址（VMA）取** —— 这是 `objcopy -O binary` 的语义：
/// `.bin` 要含 Flash 上**所有需要烧写的字节**。
///
/// 这两者在带初值的 `.data` 上**不同**：链接脚本写的是 `.data : { … } > RAM AT > FLASH`，
/// 于是它 VMA 在 RAM、LMA 紧跟在 `.text` 之后的 Flash 里，而启动代码正是从
/// `_sidata = LOADADDR(.data)` 把这段初值拷进 RAM 的。
/// 早先按 VMA 过滤，非空 `.data` 的初值就被**静默漏掉**：编得过、烧得上，
/// 但全局变量拿到的是垃圾（最坏的一类 bug：只在有初值时出现，且现场离真因很远）。
///
/// LMA 只在**程序头**里（`PT_LOAD.p_paddr`）；段头永远只有 VMA。所以：
/// 有程序头就按程序头（`objcopy` 的做法），没有（手工拼的夹具 / 无程序头的目标文件）
/// 才退回到段头的 `sh_addr`。无论走哪条路，落在
/// `[flash_origin, flash_origin + flash_len)` 之外的（RAM 的运行地址区）都不进镜像。
pub fn elf_to_bin(elf: &[u8], map: &MemoryMap) -> Result<Vec<u8>, String> {
    let o = parse_elf(elf)?;
    let flash_end = map.flash_origin + map.flash_len;
    let in_flash = |addr: u32, size: u32| addr >= map.flash_origin && addr + size <= flash_end;
    let mut parts: Vec<(u32, &[u8])> = Vec::new();
    let segments = parse_program_headers(elf);
    let loadable: Vec<ElfSegment> = segments
        .iter()
        .copied()
        .filter(|s| s.kind == 1 && s.filesz > 0)
        .collect();
    if !loadable.is_empty() {
        // ① 有程序头：按 `p_paddr`（LMA）取，这才是"Flash 上要烧的字节"
        for seg in &loadable {
            if !in_flash(seg.lma, seg.filesz) {
                continue; // 装到 RAM 的（例如 `AT> RAM` 的段）不进 Flash 镜像
            }
            let start = seg.offset as usize;
            let end = start + seg.filesz as usize;
            let data = elf
                .get(start..end)
                .ok_or_else(|| format!("程序头指向的数据越界（0x{start:X}..0x{end:X}）"))?;
            parts.push((seg.lma, data));
        }
        if parts.is_empty() {
            return Err(format!(
                "ELF 的可装载段都不在 Flash 范围 0x{:08X}..0x{:08X} 内",
                map.flash_origin, flash_end
            ));
        }
    } else {
        // ② 没有程序头：只有段头可用（其 `sh_addr` 就当 LMA —— 手工夹具与
        //    `ET_REL` 目标文件都属于这一档）
        for sec in &o.sections {
            if !sec.is_alloc() || sec.size == 0 {
                continue;
            }
            if !in_flash(sec.addr, sec.size) {
                continue;
            }
            let start = sec.offset as usize;
            let end = start + sec.size as usize;
            let data = elf
                .get(start..end)
                .ok_or_else(|| format!("段 {} 数据越界", sec.name))?;
            parts.push((sec.addr, data));
        }
        if parts.is_empty() {
            return Err("ELF 里没有落在 Flash 内的段".to_string());
        }
    }
    parts.sort_by_key(|(a, _)| *a);
    // **`.bin` 的基址是 Flash 起始，不是"第一个段的最低 LMA"**（这是 `objcopy -O binary`
    // 的语义，也是镜像契约的一部分）：镜像的第 0 字节就是 `flash_origin` 那一格。
    //
    // 以前这里取 `parts[0].0`（最低 LMA）—— 对 STM32 恰好没问题（向量表就在 0x08000000），
    // 但对**向量表不在偏移 0** 的芯片会静默错位：RP2040 的向量表在 `XIP_BASE + 0x100`，
    // 于是 `.bin` 从 0x10000100 开始 ⇒ 按 `targetAddr = 0x10000000` 烧进去，
    // 整份镜像前移 256 字节、**二级引导那一格是空的**（引导 ROM 读到的不是 boot2）。
    // 前面那段（`[flash_origin, 最低 LMA)`）补零占位：它在链接产物里本来就没有字节，
    // 由构建侧按芯片包的引导契约填进去（RP2040 就是填 256 字节的二级引导）。
    let base = map.flash_origin;
    let end = parts
        .iter()
        .map(|(a, d)| a + d.len() as u32)
        .max()
        .unwrap_or(base);
    if end <= base {
        return Err(format!(
            "ELF 的可装载段都落在 Flash 起始 0x{base:08X} 之前，产不出镜像"
        ));
    }
    let mut out = vec![0u8; (end - base) as usize];
    for (addr, data) in parts {
        let off = (addr - base) as usize;
        let stop = off + data.len();
        if stop > out.len() {
            return Err(format!(
                "段 0x{addr:08X}..0x{stop:08X} 超出镜像范围 0x{base:08X}..0x{end:08X}"
            ));
        }
        out[off..stop].copy_from_slice(data);
    }
    Ok(out)
}

/// STM32F103C8T6 的内存布局（便捷再导出）。
pub fn stm32f103c8t6() -> MemoryMap {
    STM32F103C8T6
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 构造一个最小的 ELF32 目标文件（只有一个 .text 段与一个符号）。
    fn tiny_elf() -> Vec<u8> {
        // 用真实工具链产物不可得时也能测解析器：手工拼一个最小 ELF
        let mut e = vec![0u8; 52];
        e[0..4].copy_from_slice(b"\x7fELF");
        e[4] = 1; // ELF32
        e[5] = 1; // little endian
        e[16] = 1; // ET_REL
        e[18] = 40; // EM_ARM
        let shoff = 52u32;
        let shnum = 3u16; // null, .text, .shstrtab
        e[32..36].copy_from_slice(&shoff.to_le_bytes());
        e[46..48].copy_from_slice(&40u16.to_le_bytes());
        e[48..50].copy_from_slice(&shnum.to_le_bytes());
        e[50..52].copy_from_slice(&2u16.to_le_bytes());
        // 段表：3 * 40 字节
        let mut sh = vec![0u8; 3 * 40];
        let shstr = b"\0.text\0.shstrtab\0";
        let strtab_off = shoff + 3 * 40;
        // .text：名字偏移 1，类型 PROGBITS，大小 8
        sh[40..44].copy_from_slice(&1u32.to_le_bytes());
        sh[44..48].copy_from_slice(&1u32.to_le_bytes());
        sh[40 + 20..40 + 24].copy_from_slice(&8u32.to_le_bytes());
        // .shstrtab：名字偏移 7，类型 STRTAB
        sh[80..84].copy_from_slice(&7u32.to_le_bytes());
        sh[80 + 4..80 + 8].copy_from_slice(&3u32.to_le_bytes());
        sh[80 + 16..80 + 20].copy_from_slice(&strtab_off.to_le_bytes());
        sh[80 + 20..80 + 24].copy_from_slice(&(shstr.len() as u32).to_le_bytes());
        e.extend_from_slice(&sh);
        e.extend_from_slice(shstr);
        e
    }

    #[test]
    fn parses_sections() {
        let o = parse_elf(&tiny_elf()).expect("解析成功");
        let text = o
            .sections
            .iter()
            .find(|s| s.name == ".text")
            .expect(".text");
        assert_eq!(text.size, 8);
        assert!(o.sections.iter().any(|s| s.name == ".shstrtab"));
    }

    #[test]
    fn rejects_non_elf() {
        assert!(parse_elf(b"not an elf").is_err());
    }

    fn sec(name: &str, size: u32) -> ElfSection {
        ElfSection {
            name: name.to_string(),
            addr: 0,
            size,
            flags: 0x2,
            offset: 0,
        }
    }

    #[test]
    fn report_counts_flash_and_ram() {
        let mut o = ObjectFile::default();
        o.sections.push(sec(".text", 100));
        o.sections.push(sec(".rodata", 20));
        o.sections.push(sec(".isr_vector", 160));
        o.sections.push(sec(".data", 8));
        o.sections.push(sec(".bss", 64));
        o.sections.push(sec(".comment", 999)); // 不进镜像
        let r = report(&[o], 512);
        assert_eq!(r.flash, 100 + 20 + 160 + 8);
        assert_eq!(r.ram_static, 8 + 64);
        assert_eq!(r.stack_bound, 512);
        assert!(r.summary(&STM32F103C8T6).contains("Flash 288/65536 B"));
        // 超容量 → E9120
        let big = Report {
            flash: STM32F103C8T6.flash_len + 1,
            ..Default::default()
        };
        assert_eq!(big.check_capacity(&STM32F103C8T6).len(), 1);
        let tight = Report {
            ram_static: STM32F103C8T6.ram_len,
            stack_bound: 1,
            ..Default::default()
        };
        assert_eq!(tight.check_capacity(&STM32F103C8T6).len(), 1);
    }

    #[test]
    fn stack_bound_follows_the_longest_path() {
        // main → a → b，帧 100 / 200 / 300（各加 16 余量）
        let fns = vec![
            FnFrame {
                name: "main".to_string(),
                frame: 0,
                callees: vec!["a".to_string()],
            },
            FnFrame {
                name: "a".to_string(),
                frame: 200,
                callees: vec!["b".to_string()],
            },
            FnFrame {
                name: "b".to_string(),
                frame: 300,
                callees: vec![],
            },
        ];
        let b = stack_bound(&fns, 64);
        assert_eq!(b, 16 + 216 + 316 + 64);
        // 环被防御性截断（正常情况 E7001 已拦）
        let cyc = vec![FnFrame {
            name: "x".to_string(),
            frame: 8,
            callees: vec!["x".to_string()],
        }];
        assert_eq!(stack_bound(&cyc, 0), 24);
    }

    #[test]
    fn elf_to_bin_packs_flash_sections() {
        // 手工拼一个带 .isr_vector(4B@0x08000000) 与 .text(4B@0x08000004) 的 ELF
        let elf = flash_elf();
        let bin = elf_to_bin(&elf, &STM32F103C8T6).expect("打包");
        assert_eq!(bin.len(), 8);
        assert_eq!(&bin[0..4], &0x2000_5000u32.to_le_bytes());
        assert_eq!(&bin[4..8], &0x0000_0101u32.to_le_bytes());
        let (addr, data) = section_of(&elf, ".isr_vector").expect("段");
        assert_eq!(addr, 0x0800_0000);
        assert_eq!(data.len(), 4);
        assert_eq!(entry_point(&elf), Some(0x0800_0001));
    }

    /// **`.bin` 的第 0 字节是 `flash_origin`，不是"第一个段的最低 LMA"**（真 bug 的回归）。
    ///
    /// RP2040 的向量表在 `XIP_BASE + 0x100`（引导 ROM 先把偏移 0 的 256 字节二级引导读进
    /// SRAM 执行、由它把 VTOR 指到 +0x100 再跳过来）。旧实现取 `parts[0].0` 当基址 ⇒
    /// `.bin` 从 `flash_origin + 0x100` 开始、**前面 256 字节凭空消失** ⇒
    /// 按 `targetAddr = XIP_BASE` 烧进去整份镜像前移 256 字节，二级引导那一格是空的。
    ///
    /// 这条断言把"镜像第 0 字节对应 flash_origin"钉死（前 0x100 字节是补零占位，
    /// 由构建侧按芯片包的引导契约填二级引导）。
    #[test]
    fn elf_to_bin_starts_at_flash_origin_even_when_the_first_segment_is_offset() {
        // 夹具：唯一一个 PT_LOAD 在 `flash_origin + 0x100`（就是 RP2040 的形状）
        let origin = 0x1000_0000u32;
        let map = MemoryMap {
            flash_origin: origin,
            flash_len: 0x100_0000,
            ram_origin: 0x2000_0000,
            ram_len: 0x8_0000,
        };
        let elf =
            tests_support::elf_with_segments(&[(origin + 0x100, b"ABCD".to_vec())], origin + 0x100);
        // 夹具本身要符合预期形状：段就在 +0x100（不是把测试写空）
        let segs = parse_program_headers(&elf);
        assert_eq!(
            segs[0].lma,
            origin + 0x100,
            "夹具的段应在 flash_origin + 0x100"
        );
        assert_eq!(segs[0].filesz, 4, "夹具的段长 4 字节");

        let bin = elf_to_bin(&elf, &map).expect("打包");
        assert_eq!(
            bin.len(),
            0x100 + 4,
            "镜像要覆盖 [flash_origin, 最后一个段尾)，长度 = 0x100 + 4"
        );
        assert!(
            bin[..0x100].iter().all(|b| *b == 0),
            "前 0x100 字节是**补零占位**（由引导契约填二级引导），不能是别的段的字节"
        );
        assert_eq!(&bin[0x100..], b"ABCD", "段的数据落在 +0x100 处");
    }

    /// **`.data` 的初值必须在 `.bin` 里**（真 bug 的回归）。
    ///
    /// `.data` 的 VMA 在 RAM（0x20000000）、LMA 在 Flash（0x08000008）。按 VMA 筛的旧实现
    /// 只打包 `.text` 的 8 字节，初值 8 字节**静默丢失** —— 烧进芯片的固件 `_sidata`
    /// 指向空白，有初值的全局变量就成了垃圾。这条断言直接读回 `.bin` 核对那 8 个初值字节。
    #[test]
    fn elf_to_bin_includes_the_lma_image_of_initialized_data() {
        let elf = elf_with_data_init();
        // 先确认夹具本身是"VMA 在 RAM、LMA 在 Flash"那个形状（不是把测试写空）
        let (vma, init) = section_of(&elf, ".data").expect(".data 段");
        assert_eq!(vma, 0x2000_0000, ".data 的运行地址应在 RAM");
        assert_eq!(init, &[0x78, 0, 0, 0, 0x11, 0x22, 0x33, 0x44]);
        let segs = parse_program_headers(&elf);
        let data_seg = segs
            .iter()
            .find(|s| s.filesz == 8 && s.kind == 1)
            .expect("应有装 .data 初值的 PT_LOAD");
        assert_eq!(data_seg.lma, 0x0800_0008, "它的 LMA 应在 Flash 里");
        assert_ne!(data_seg.lma, vma, "这条测试的意义就在 LMA ≠ VMA");

        let bin = elf_to_bin(&elf, &STM32F103C8T6).expect("打包");
        assert_eq!(
            bin.len(),
            16,
            "镜像应覆盖到 Flash 里 .data 初值的末尾（0x08000010 - 0x08000000）"
        );
        assert_eq!(&bin[0..4], &0x2000_5000u32.to_le_bytes());
        assert_eq!(
            &bin[8..16],
            &[0x78, 0, 0, 0, 0x11, 0x22, 0x33, 0x44],
            "Flash 里 0x08000008 起的字节就是启动代码要拷进 RAM 的 .data 初值"
        );
    }

    /// 装到 RAM 的段（`AT> RAM`，LMA 也在 RAM）**不许**混进 Flash 镜像。
    #[test]
    fn elf_to_bin_skips_segments_whose_lma_is_not_flash() {
        let elf = elf_with_data_init_and_ram_segment();
        let bin = elf_to_bin(&elf, &STM32F103C8T6).expect("打包");
        // RAM 那个段的内容（0xDEADBEEF）不该出现在镜像里
        assert!(
            !bin.windows(4).any(|w| w == 0xDEAD_BEEFu32.to_le_bytes()),
            "LMA 在 RAM 的段被错误地烧进了镜像"
        );
        assert_eq!(bin.len(), 16);
    }

    /// 夹具：`.isr_vector` / `.text` / 非空 `.data`（VMA 在 RAM、LMA 在 Flash）。
    ///
    /// 同时给出程序头（LMA 的唯一出处）与段头（VMA），这就是真实链接产物的形状。
    fn elf_with_data_init() -> Vec<u8> {
        elf_fixture(false)
    }

    /// 同上，但额外加一个"LMA 也在 RAM"的段（模拟 `AT> RAM`）。
    fn elf_with_data_init_and_ram_segment() -> Vec<u8> {
        elf_fixture(true)
    }

    #[allow(clippy::too_many_lines)] // 手工拼 ELF 就是这么多字段；拆开只会让人来回跳
    fn elf_fixture(extra_ram_segment: bool) -> Vec<u8> {
        let shstr = b"\0.isr_vector\0.text\0.data\0.bss\0.shstrtab\0";
        let phnum: usize = if extra_ram_segment { 5 } else { 4 };
        let ph_off = 52usize;
        let sh_off = ph_off + phnum * 32;
        let shnum = 6usize;
        let blob_off = sh_off + shnum * 40;
        // 段数据 blob：2 个字（4+4）+ .data 初值 8（+ RAM 段 4）
        let blob_len = if extra_ram_segment { 20 } else { 16 };
        let strtab_off = blob_off + blob_len;

        let mut e = vec![0u8; 52];
        e[0..4].copy_from_slice(b"\x7fELF");
        e[4] = 1; // ELF32
        e[5] = 1; // little endian
        e[16] = 2; // ET_EXEC
        e[18] = 40; // EM_ARM
        e[24..28].copy_from_slice(&0x0800_0001u32.to_le_bytes()); // e_entry
        e[28..32].copy_from_slice(&(ph_off as u32).to_le_bytes()); // e_phoff
        e[32..36].copy_from_slice(&(sh_off as u32).to_le_bytes()); // e_shoff
        e[42..44].copy_from_slice(&32u16.to_le_bytes()); // e_phentsize
        e[44..46].copy_from_slice(&(phnum as u16).to_le_bytes()); // e_phnum
        e[46..48].copy_from_slice(&40u16.to_le_bytes()); // e_shentsize
        e[48..50].copy_from_slice(&(shnum as u16).to_le_bytes()); // e_shnum
        e[50..52].copy_from_slice(&5u16.to_le_bytes()); // e_shstrndx

        // 程序头：p_type(0) p_offset(4) p_vaddr(8) p_paddr(12) p_filesz(16) p_memsz(20)
        //         p_flags(24) p_align(28)
        let mut ph = vec![0u8; phnum * 32];
        let put_ph = |ph: &mut Vec<u8>, i: usize, off: u32, vaddr: u32, paddr: u32, filesz: u32| {
            let b = i * 32;
            ph[b..b + 4].copy_from_slice(&1u32.to_le_bytes()); // PT_LOAD
            ph[b + 4..b + 8].copy_from_slice(&off.to_le_bytes());
            ph[b + 8..b + 12].copy_from_slice(&vaddr.to_le_bytes());
            ph[b + 12..b + 16].copy_from_slice(&paddr.to_le_bytes());
            ph[b + 16..b + 20].copy_from_slice(&filesz.to_le_bytes());
            ph[b + 20..b + 24].copy_from_slice(&filesz.to_le_bytes()); // memsz = filesz
            ph[b + 24..b + 28].copy_from_slice(&6u32.to_le_bytes()); // RW
        };
        put_ph(&mut ph, 0, blob_off as u32, 0x0800_0000, 0x0800_0000, 4);
        put_ph(&mut ph, 1, blob_off as u32 + 4, 0x0800_0004, 0x0800_0004, 4);
        // .data：VMA 在 RAM 0x20000000，**LMA 在 Flash 0x08000008**
        put_ph(&mut ph, 2, blob_off as u32 + 8, 0x2000_0000, 0x0800_0008, 8);
        // .bss：只有 memsz，不进文件
        put_ph(&mut ph, 3, 0, 0x2000_0008, 0x2000_0008, 0);
        if extra_ram_segment {
            // LMA 也在 RAM 的段（例如"上电时的初值就放在 RAM"）：不该进 Flash 镜像
            put_ph(
                &mut ph,
                4,
                blob_off as u32 + 16,
                0x2000_1000,
                0x2000_1000,
                4,
            );
        }

        let mut sh = vec![0u8; shnum * 40];
        let put_sh = |sh: &mut Vec<u8>,
                      i: usize,
                      name: u32,
                      ty: u32,
                      flags: u32,
                      addr: u32,
                      off: u32,
                      size: u32| {
            let b = i * 40;
            sh[b..b + 4].copy_from_slice(&name.to_le_bytes());
            sh[b + 4..b + 8].copy_from_slice(&ty.to_le_bytes());
            sh[b + 8..b + 12].copy_from_slice(&flags.to_le_bytes());
            sh[b + 12..b + 16].copy_from_slice(&addr.to_le_bytes());
            sh[b + 16..b + 20].copy_from_slice(&off.to_le_bytes());
            sh[b + 20..b + 24].copy_from_slice(&size.to_le_bytes());
        };
        // 段头只写 VMA（LMA 只在程序头里 —— 这正是这条 bug 的根因）
        put_sh(&mut sh, 1, 1, 1, 0x2, 0x0800_0000, blob_off as u32, 4);
        put_sh(&mut sh, 2, 13, 1, 0x6, 0x0800_0004, blob_off as u32 + 4, 4);
        put_sh(&mut sh, 3, 19, 1, 0x3, 0x2000_0000, blob_off as u32 + 8, 8);
        put_sh(&mut sh, 4, 25, 8, 0x3, 0x2000_0008, 0, 8); // NOBITS(.bss)
        put_sh(
            &mut sh,
            5,
            30,
            3,
            0,
            0,
            strtab_off as u32,
            shstr.len() as u32,
        );

        e.extend_from_slice(&ph);
        e.extend_from_slice(&sh);
        e.extend_from_slice(&0x2000_5000u32.to_le_bytes()); // .isr_vector
        e.extend_from_slice(&0x0000_0101u32.to_le_bytes()); // .text
        e.extend_from_slice(&[0x78, 0, 0, 0, 0x11, 0x22, 0x33, 0x44]); // .data 初值
        if extra_ram_segment {
            e.extend_from_slice(&0xDEAD_BEEFu32.to_le_bytes());
        }
        e.extend_from_slice(shstr);
        e
    }

    /// 一个最小的"已链接"ELF：两个 Flash 段 + 入口。
    fn flash_elf() -> Vec<u8> {
        let shstr = b"\0.isr_vector\0.text\0.shstrtab\0";
        let data_off = 52 + 4 * 40;
        let mut e = vec![0u8; 52];
        e[0..4].copy_from_slice(b"\x7fELF");
        e[4] = 1;
        e[5] = 1;
        e[16] = 2; // ET_EXEC
        e[18] = 40; // EM_ARM
        e[24..28].copy_from_slice(&0x0800_0001u32.to_le_bytes()); // e_entry
        e[32..36].copy_from_slice(&52u32.to_le_bytes()); // e_shoff
        e[46..48].copy_from_slice(&40u16.to_le_bytes());
        e[48..50].copy_from_slice(&4u16.to_le_bytes()); // shnum
        e[50..52].copy_from_slice(&3u16.to_le_bytes()); // shstrndx
        let mut sh = vec![0u8; 4 * 40];
        let put = |sh: &mut Vec<u8>,
                   i: usize,
                   name: u32,
                   ty: u32,
                   flags: u32,
                   addr: u32,
                   off: u32,
                   size: u32| {
            let b = i * 40;
            sh[b..b + 4].copy_from_slice(&name.to_le_bytes());
            sh[b + 4..b + 8].copy_from_slice(&ty.to_le_bytes());
            sh[b + 8..b + 12].copy_from_slice(&flags.to_le_bytes());
            sh[b + 12..b + 16].copy_from_slice(&addr.to_le_bytes());
            sh[b + 16..b + 20].copy_from_slice(&off.to_le_bytes());
            sh[b + 20..b + 24].copy_from_slice(&size.to_le_bytes());
        };
        put(&mut sh, 1, 1, 1, 0x2, 0x0800_0000, data_off, 4);
        put(&mut sh, 2, 13, 1, 0x6, 0x0800_0004, data_off + 4, 4);
        put(&mut sh, 3, 18, 3, 0, 0, data_off + 8, shstr.len() as u32);
        e.extend_from_slice(&sh);
        e.extend_from_slice(&0x2000_5000u32.to_le_bytes());
        e.extend_from_slice(&0x0000_0101u32.to_le_bytes());
        e.extend_from_slice(shstr);
        e
    }

    /// 没有符号表时：不 panic，也**不伪造**符号大小。
    ///
    /// 真机档的时钟校验会走到「按 `zl_clock_init` 的 `st_size` 判断」这条路
    /// （链接产物里每函数节已被合并，只能看符号大小；那条路每次真机档 release 构建都会走）。
    /// 这里守的是它的**边界**：拿到的产物没有符号表时，必须老实返回空，
    /// 而不是编一个大小出来让校验误判成通过。
    #[test]
    fn no_symtab_means_no_symbol_sizes() {
        // 手工拼一个带 st_size 的最小 ELF（与 tiny_elf 同构，但把符号大小写成 64）
        let mut e = vec![0u8; 52];
        e[0..4].copy_from_slice(b"\x7fELF");
        e[4] = 1;
        e[5] = 1;
        e[16] = 1;
        e[18] = 40;
        let shoff = 52u32;
        e[32..36].copy_from_slice(&shoff.to_le_bytes());
        e[46..48].copy_from_slice(&40u16.to_le_bytes());
        e[48..50].copy_from_slice(&3u16.to_le_bytes());
        e[50..52].copy_from_slice(&2u16.to_le_bytes());
        let mut sh = vec![0u8; 3 * 40];
        let shstr = b"\0.text\0.shstrtab\0";
        // .text 段（索引 1）：偏移 52+3*40，大小 8
        let text_off = 52 + 3 * 40;
        sh[40 + 16..40 + 20].copy_from_slice(&(text_off as u32).to_le_bytes());
        sh[40 + 20..40 + 24].copy_from_slice(&8u32.to_le_bytes());
        sh[40 + 24..40 + 28].copy_from_slice(&1u32.to_le_bytes()); // name = ".text"
        // .shstrtab 段（索引 2）
        let str_off = text_off + 8;
        sh[80 + 16..80 + 20].copy_from_slice(&(str_off as u32).to_le_bytes());
        sh[80 + 20..80 + 24].copy_from_slice(&(shstr.len() as u32).to_le_bytes());
        sh[80 + 24..80 + 28].copy_from_slice(&2u32.to_le_bytes()); // name = ".shstrtab"
        let mut out = e;
        out.extend_from_slice(&sh);
        out.extend_from_slice(&[0u8; 8]);
        out.extend_from_slice(shstr);
        // 没有 symtab 时不该 panic，也不该伪造大小
        let o = parse_elf(&out).expect("应能解析");
        assert!(o.symbol_sizes.is_empty(), "没有符号表时不该有符号大小");
    }

    /// Intel HEX 往返：写出去的必须能读回来，且起始地址正确。
    ///
    /// 这里特意用 `0x08000000`（Flash 起始）：它**必须**走类型 04 扩展线性地址记录，
    /// 而 16 位地址的朴素实现会在这里出错（写出来看着像，烧进去地址全错）。
    #[test]
    fn intel_hex_round_trips_at_flash_origin() {
        let bytes: Vec<u8> = (0..200u32).map(|i| (i * 7 % 251) as u8).collect();
        for origin in [0x0800_0000u32, 0x0000_0000, 0x0003_FFF0] {
            let hex = artifacts::bin_to_hex(&bytes, origin);
            assert!(hex.contains(":02000004"), "跨 64K 边界必须用类型 04：{hex}");
            let (base, back) = artifacts::hex_to_bin(&hex).expect("应能解析回来");
            assert_eq!(base, origin, "起始地址应保持");
            assert_eq!(back, bytes, "内容应逐字节相同（origin={origin:#x}）");
        }
        // 每行校验和必须自洽（解析器会校验）
        let hex = artifacts::bin_to_hex(&[0xAA; 40], 0x0800_0000);
        assert!(artifacts::hex_to_bin(&hex).is_ok());
    }

    /// 空的/极短的输入也不能崩（边界）
    #[test]
    fn intel_hex_handles_empty_and_tiny_input() {
        for n in [0usize, 1, 15, 16, 17] {
            let bytes = vec![0x5Au8; n];
            let hex = artifacts::bin_to_hex(&bytes, 0x0800_0000);
            let (base, back) = artifacts::hex_to_bin(&hex).expect("应能解析");
            if n == 0 {
                // 空镜像里没有任何地址信息（连类型 04 都不发），读回来的起始地址只能是 0。
                // 这不是 bug：没有字节就没有"从哪开始"这回事。
                assert_eq!(base, 0);
            } else {
                assert_eq!(base, 0x0800_0000, "n={n}");
            }
            assert_eq!(back, bytes, "n={n}");
        }
    }
}
