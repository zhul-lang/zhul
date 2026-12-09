//! **UF2 拖入**后端（`backend = "uf2"`）：把固件打包成 **UF2 文件**，
//! 用户把它拖进 RP2040 / RP2350 的 BOOTSEL 大容量盘即完成烧录 —— **不需要任何 host 工具**
//! （不用 `picotool`、不用 `uf2conv`、不经任何命令行）。
//!
//! 与 `zl-probe` 的 `native` / `serial_bootloader` 的关系：**命令面与报告完全一样**
//! （[`spec/probes.md`](../../../spec/probes.md) §1），差别只有"字节怎么进芯片" ——
//! 这里根本不与设备通信：**我们只产出文件**，板子的 BOOTSEL 流程（按住 BOOTSEL 插 USB、
//! 系统挂出大容量盘、拖文件）由用户与 ROM 引导完成（见包 README）。
//!
//! 本模块只做两件事：
//!
//! 1. **编码**：[`encode`] —— 把（地址, 字节）区间按 UF2 的 512 字节块打出来；
//! 2. **解析**：[`parse`] —— 一个**按规范独立实现**的读回器（不是"编码器反过来跑"：
//!    它逐项校验三个魔数、`payloadSize ≤ 476`、`blockNo` 连续、`numBlocks` 一致、
//!    `familyID` 是否声明，并把各块 payload 按 `targetAddr` 拼回镜像）。
//!    测试用它做**逐字节对账**；`zl probe flash <app.uf2>` 也用它验一份现成的 UF2。
//!
//! 三条硬规矩（与全仓库一致）：
//!
//! * **不猜格式**：下面每一条常量都写明依据（**文件 + 章节/行**），见 [`BLOCK_SIZE`] 起的表；
//! * **不猜 familyID**：RP2040 / RP2350 的家族号来自 `raspberrypi/pico-sdk` 的原文
//!   （[`FAMILIES`] 每一项都带 `source`），**表里没有的型号一律点名报错**，绝不套用别的型号；
//! * **不静默**：产物不在 Flash 范围、空产物、地址没来源、UF2 坏块 —— 每条都带码 + `detail`。
//!
//! # 格式依据（逐项）
//!
//! | 本文件的东西 | 值 | 出处 |
//! | --- | --- | --- |
//! | 块大小 512 字节 | [`BLOCK_SIZE`] | Microsoft UF2 规范 `README.md` §Overview 与 §File format（"The UF2 file consists of 512 byte blocks"、"| 0 | 4 | First magic number, `0x0A324655` …"） |
//! | 首魔数 `0x0A324655` | [`MAGIC_START0`] | 同上 §File format 表（偏移 0） |
//! | 次魔数 `0x9E5D5157` | [`MAGIC_START1`] | 同上 §File format 表（偏移 4） |
//! | 尾魔数 `0x0AB16F30` | [`MAGIC_END`] | 同上 §File format 表（偏移 508） |
//! | `flags` 偏移 8 | — | 同上 §File format 表 |
//! | `targetAddr` 偏移 12（该块数据的 Flash 目标地址） | — | 同上 §File format 表 |
//! | `payloadSize` 偏移 16（数据里有效的字节数） | ≤ 476 | 同上 §File format 表 + §Overview（"up to 476 bytes of data"） |
//! | `blockNo` 偏移 20（**从 0 开始**） | — | 同上 §File format 表 |
//! | `numBlocks` 偏移 24（**整个文件的块数**） | — | 同上 §File format 表 + §"The fields `blockNo` and `numBlocks` refer to the entire UF2 file" |
//! | `familyID` 偏移 28（`familyID present` 位置） | — | 同上 §File format 表（"File size or board family ID or zero"）+ §Flags（`0x00002000` = **familyID present**）+ §Family ID |
//! | 数据起点偏移 32，补齐到 476 字节 | [`PAYLOAD_MAX`] | 同上 §File format 表（"| 32 | 476 | Data, padded with zeros |"） |
//! | 块内字段都是 32 位小端 | — | 同上 §File format（"All fields, except for data, are 32 bit unsigned little endian integers"） |
//! | `INFO_UF2.TXT` 用来认"这是不是一块 UF2 板子" | [`INFO_FILE`] | 同上 §INFO_UF2.TXT（"Flashing tools can use the presence of `INFO_UF2.TXT` … to determine whether a mounted drive is actually a connected UF2 board"） |
//! | RP2040 家族号 `0xe48bff56`、RP2350（含 RISC-V / 非安全档） | [`FAMILIES`] | `raspberrypi/pico-sdk` 的 `src/common/boot_uf2_headers/include/boot/uf2.h`（`RP2040_FAMILY_ID` / `RP2350_ARM_S_FAMILY_ID` / `RP2350_RISCV_FAMILY_ID` / `RP2350_ARM_NS_FAMILY_ID`）；与 Microsoft UF2 的家族表 `utils/uf2families.json` 逐值一致 |
//! | XIP（Flash）基址 `0x10000000` | [`XIP_BASE`] | `raspberrypi/pico-sdk` 的 `src/rp2040/hardware_regs/include/hardware/regs/addressmap.h` **第 24 行**与 `src/rp2350/hardware_regs/include/hardware/regs/addressmap.h` **第 24 行**（都是 `#define XIP_BASE _u(0x10000000)`；rp2040 那份没有 `XIP_END`，所以本文件也不假造一个） |
//! | 每块 payload 取 256 字节（规范允许 ≤476） | [`PAYLOAD_SIZE`] | 规范 §File format 表把 16 号字段注成 "often 256"，§CURRENT.UF2 也说 "with `256` payload size"；官方 `utils/uf2conv.py` 的 `convert_to_uf2` 同样按 256 切块 —— 取最常见的形状，跨引导器最稳 |
//!
//! 规范原文（本仓库实测可达，2026-10-16）：
//! <https://cdn.jsdelivr.net/gh/microsoft/uf2@master/README.md>；
//! 家族号原文：<https://cdn.jsdelivr.net/gh/raspberrypi/pico-sdk@master/src/common/boot_uf2_headers/include/boot/uf2.h>。

use zl_diag::Diagnostic;

use zl_probe_core::backend::{DEFAULT_PROTOCOL, Key};
use zl_probe_core::report::{ErrInfo, ErrKind};

/// 后端注册表键：`backend = "uf2"`（这个后端不区分协议，用缺省 `an3155`）。
pub const KEY: Key = Key::new("uf2", DEFAULT_PROTOCOL);

/// 一块 UF2 的字节数（规范 §Overview / §File format）。
pub const BLOCK_SIZE: usize = 512;
/// 首魔数 `0x0A324655`（`"UF2\n"`，偏移 0）。
pub const MAGIC_START0: u32 = 0x0A32_4655;
/// 次魔数 `0x9E5D5157`（偏移 4）。
pub const MAGIC_START1: u32 = 0x9E5D_5157;
/// 尾魔数 `0x0AB16F30`（偏移 508）。
pub const MAGIC_END: u32 = 0x0AB1_6F30;
/// `flags` 里的 **familyID present** 位（规范 §Flags：`0x00002000`）。
///
/// 置上它，偏移 28 那个字段才是家族号；否则它是"文件大小或 0"。
/// 我们的产物**总是**置上它 —— 规范 §Family ID 建议新引导器要求家族号存在，
/// 否则"写一个家族号不匹配的整文件"就可能在别的板子上被当成有效数据。
pub const FLAG_FAMILY_ID_PRESENT: u32 = 0x0000_2000;
/// 一块最多装多少 payload 字节（偏移 32 起、到偏移 508 前，共 476）。
pub const PAYLOAD_MAX: usize = 476;
/// 我们每块装多少 payload 字节（< [`PAYLOAD_MAX`]，依据见模块头那张表最后一行）。
pub const PAYLOAD_SIZE: usize = 256;
/// 块头 32 字节 + 尾魔数 4 字节。
pub const HEADER_SIZE: usize = 32;
/// RP2040 / RP2350 的 **XIP（Flash）基址**（pico-sdk `addressmap.h`，两颗都是它）。
pub const XIP_BASE: u32 = 0x1000_0000;
/// BOOTSEL 大容量盘根目录里那个"我是 UF2 板子"的文件名（规范 §INFO_UF2.TXT）。
pub const INFO_FILE: &str = "INFO_UF2.TXT";

/// 一个 **UF2 家族**（家族号 + 它对应的 Flash 基址 + **出处**）。
///
/// **家族号不许凭记忆写**：每一项的 `source` 都指向 `raspberrypi/pico-sdk` 里那行 `#define`。
/// 表里没有的型号 → 点名报错（[`unknown_family`]），**绝不套用别的型号**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Family {
    /// 稳定短名（命令行 `--chip` 认它，如 `rp2040`）。
    pub name: &'static str,
    /// 32 位家族号（写进 UF2 偏移 28）。
    pub id: u32,
    /// 该家族的 Flash（XIP）基址。
    pub flash_base: u32,
    /// 家族号的**出处**（文件 + 宏名）。
    pub source: &'static str,
    /// 别称（同义写法，命令行认）。
    pub aliases: &'static [&'static str],
}

/// pico-sdk 家族号头的路径（出处字符串里反复用）。
const PICO_UF2_H: &str = "raspberrypi/pico-sdk src/common/boot_uf2_headers/include/boot/uf2.h";

/// 我们认识的 UF2 家族（**全部来自 pico-sdk 原文**，见每个 `source`）。
pub const FAMILIES: &[Family] = &[
    Family {
        name: "rp2040",
        id: 0xe48b_ff56,
        flash_base: XIP_BASE,
        source: "raspberrypi/pico-sdk src/common/boot_uf2_headers/include/boot/uf2.h: \
                 L33 `#define RP2040_FAMILY_ID 0xe48bff56u`",
        aliases: &["pico", "raspberrypi/rp2040"],
    },
    Family {
        name: "rp2350",
        id: 0xe48b_ff59,
        flash_base: XIP_BASE,
        source: "raspberrypi/pico-sdk src/common/boot_uf2_headers/include/boot/uf2.h: \
                 L36 `#define RP2350_ARM_S_FAMILY_ID 0xe48bff59u`（安全 Arm 镜像）",
        aliases: &["pico2", "rp2350-arm-s", "raspberrypi/rp2350"],
    },
    Family {
        name: "rp2350-riscv",
        id: 0xe48b_ff5a,
        flash_base: XIP_BASE,
        source: "raspberrypi/pico-sdk src/common/boot_uf2_headers/include/boot/uf2.h: \
                 L37 `#define RP2350_RISCV_FAMILY_ID 0xe48bff5au`（RISC-V 镜像）",
        aliases: &["rp2350-riscv32"],
    },
    Family {
        name: "rp2350-arm-ns",
        id: 0xe48b_ff5b,
        flash_base: XIP_BASE,
        source: "raspberrypi/pico-sdk src/common/boot_uf2_headers/include/boot/uf2.h: \
                 L38 `#define RP2350_ARM_NS_FAMILY_ID 0xe48bff5bu`（非安全 Arm 镜像）",
        aliases: &["rp2350-ns"],
    },
];

/// 按名字（或别称、或 `命名空间/名字` 的末段）找家族；**找不到就是 `None`，不猜**。
///
/// 大小写不敏感；`raspberrypi/rp2040`、`zhul/rp2040` 这类写法取末段比。
pub fn family_of(name: &str) -> Option<&'static Family> {
    let n = name.trim().to_ascii_lowercase();
    let last = n.rsplit('/').next().unwrap_or(n.as_str());
    FAMILIES
        .iter()
        .find(|f| f.name == n || f.name == last || f.aliases.contains(&last))
}

/// 家族号写进 UF2 的一个数据区间（起始地址 + 字节）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Range {
    /// 装载地址（Flash 上的目标地址，LMA）。
    pub addr: u32,
    /// 该区间的字节。
    pub data: Vec<u8>,
}

/// 从 **ELF** 里取出要烧的区间：按程序头 `PT_LOAD` 的**装载地址（LMA = `p_paddr`）**取。
///
/// **为什么用 LMA 而不是 VMA**：与 [`zl_link::elf_to_bin`] 同一条口径（`objcopy -O binary` 的
/// 语义）—— 带初值的 `.data` 运行地址在 RAM、装载地址在 Flash，按 VMA 取会把它的初值漏掉。
/// 这里不重写 ELF 解析：程序头是 `zl_link::parse_program_headers` 给的（**唯一实现**），
/// 本函数只做"段 → UF2 区间"的搬运与顺序/重叠校验。
///
/// 没有程序头（例如 `ET_REL` 目标文件）或区间重叠 ⇒ **点名报错**（调用方转 `E9303`），
/// 不猜地址、不静默丢段。
pub fn ranges_from_elf(elf: &[u8]) -> Result<Vec<Range>, String> {
    let segs: Vec<zl_link::ElfSegment> = zl_link::parse_program_headers(elf)
        .into_iter()
        .filter(|s| s.kind == 1 && s.filesz > 0) // PT_LOAD = 1，且文件里真有字节
        .collect();
    if segs.is_empty() {
        return Err(
            "ELF 里没有可装载的程序头（PT_LOAD 且 p_filesz > 0）—— 可能是没有链接的 \
             `ET_REL` 目标文件；改用链接产物（app.elf）或纯镜像（app.bin + --addr）"
                .to_string(),
        );
    }
    let mut out: Vec<Range> = Vec::with_capacity(segs.len());
    let mut sorted = segs;
    sorted.sort_by_key(|s| s.lma);
    for s in sorted {
        let start = s.offset as usize;
        let end = start + s.filesz as usize;
        let data = elf
            .get(start..end)
            .ok_or_else(|| format!("程序头指向的数据越界（0x{start:X}..0x{end:X}）"))?;
        let last_end = out
            .last()
            .map(|l| l.addr + l.data.len() as u32)
            .unwrap_or(0);
        match out.last_mut() {
            // **地址连续就合起来**：真实的链接产物常把 `.isr_vector` 与 `.text` 分成两个
            // 紧挨着的 `PT_LOAD` 段（实测 `app.elf`：0x10000000+68 与 0x10000044+788）
            // —— 合成一个区间后，同一份固件无论喂 `.bin` 还是 `.elf`，打出来的 `.uf2`
            // **逐字节相同**（块边界也一样）。
            Some(last) if last_end == s.lma => {
                last.data.extend_from_slice(data);
            }
            Some(_) if s.lma < last_end => {
                return Err(format!(
                    "程序头区间重叠：LMA 0x{:08X} 落在上一段结束地址 0x{last_end:08X} 之前 \
                     —— 合并区间要另定口径，本后端不猜",
                    s.lma
                ));
            }
            _ => out.push(Range {
                addr: s.lma,
                data: data.to_vec(),
            }),
        }
    }
    Ok(out)
}

/// 编码结果（报告里逐项给出，测试也照它对账）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encoded {
    /// 整个 `.uf2` 文件的内容。
    pub bytes: Vec<u8>,
    /// 块数。
    pub blocks: usize,
    /// 家族号。
    pub family: u32,
    /// 最低装载地址。
    pub min_addr: u32,
    /// 最高装载地址（不含）。
    pub end_addr: u32,
}

/// 把若干（地址, 字节）区间打成 UF2（每块 512 字节，payload [`PAYLOAD_SIZE`]）。
///
/// `blockNo` / `numBlocks` 是**整个文件**的序号（规范 §"blockNo and numBlocks refer to the
/// entire UF2 file"），所以先算总数再逐块写。区间按地址升序输出，块内 payload 最后一块不足
/// [`PAYLOAD_SIZE`] 时**如实写实际字节数**（规范 §File format 表：payloadSize = "Number of bytes
/// used in data"），`data[]` 剩下的按规范补零。
///
/// 空区间（没有数据）由调用方先拦（产物是空的 ⇒ `E9303`），这里也返回空文件而不是骗人的一块。
pub fn encode(ranges: &[Range], family: &Family) -> Encoded {
    let total: usize = ranges
        .iter()
        .map(|r| r.data.len().div_ceil(PAYLOAD_SIZE))
        .sum();
    let mut bytes = Vec::with_capacity(total * BLOCK_SIZE);
    let min_addr = ranges.iter().map(|r| r.addr).min().unwrap_or(0);
    let end_addr = ranges
        .iter()
        .map(|r| r.addr + r.data.len() as u32)
        .max()
        .unwrap_or(0);
    let mut block_no = 0u32;
    for r in ranges {
        for (chunk_no, chunk) in r.data.chunks(PAYLOAD_SIZE).enumerate() {
            let mut block = vec![0u8; BLOCK_SIZE];
            let put = |block: &mut Vec<u8>, off: usize, v: u32| {
                block[off..off + 4].copy_from_slice(&v.to_le_bytes());
            };
            put(&mut block, 0, MAGIC_START0);
            put(&mut block, 4, MAGIC_START1);
            put(&mut block, 8, FLAG_FAMILY_ID_PRESENT);
            put(&mut block, 12, r.addr + (chunk_no * PAYLOAD_SIZE) as u32);
            put(&mut block, 16, chunk.len() as u32);
            put(&mut block, 20, block_no);
            put(&mut block, 24, total as u32);
            put(&mut block, 28, family.id);
            block[HEADER_SIZE..HEADER_SIZE + chunk.len()].copy_from_slice(chunk);
            put(&mut block, BLOCK_SIZE - 4, MAGIC_END);
            bytes.extend_from_slice(&block);
            block_no += 1;
        }
    }
    Encoded {
        bytes,
        blocks: total,
        family: family.id,
        min_addr,
        end_addr,
    }
}

/// 解析出来的一块。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// 块序号（偏移 20）。
    pub block_no: u32,
    /// 目标地址（偏移 12）。
    pub addr: u32,
    /// payload 有效字节数（偏移 16）。
    pub payload_size: u32,
    /// `flags`（偏移 8）。
    pub flags: u32,
    /// 偏移 28 的取值（置了 familyID 位时是家族号，否则是文件大小/0）。
    pub family_or_size: u32,
    /// payload（长度 = `payload_size`）。
    pub data: Vec<u8>,
}

/// 解析结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    /// 逐块（按文件顺序）。
    pub blocks: Vec<Block>,
    /// `numBlocks`（每块都一致才算通过）。
    pub num_blocks: u32,
    /// 家族号（**所有块一致才算通过**；一块都没声明 familyID 时是 `None`）。
    pub family: Option<u32>,
    /// 各块 payload 按 `targetAddr` 拼回来的镜像（块之间按地址留零填充）。
    pub image: Vec<u8>,
    /// 拼回镜像的起始地址。
    pub image_addr: u32,
}

/// 解析失败（**点名**：码 + 机器判据）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// 文件长度不是 512 的整数倍（规范：UF2 由 512 字节块构成）。
    NotBlockAligned {
        /// 实际字节数。
        len: usize,
    },
    /// 第 `index` 块的某个魔数不对。
    BadMagic {
        /// 块序号（文件顺序，从 0 起）。
        index: usize,
        /// 哪个魔数（`start0` / `start1` / `end`）。
        which: &'static str,
        /// 实际取值。
        got: u32,
    },
    /// `payloadSize > 476`（规范 §File format 表）。
    PayloadTooLarge {
        /// 块序号。
        index: usize,
        /// 实际的 payloadSize。
        size: u32,
    },
    /// `blockNo` 不连续 / 与 `numBlocks` 对不上。
    BadBlockNo {
        /// 块序号。
        index: usize,
        /// 文件里写的 blockNo。
        got: u32,
        /// 期望的 blockNo。
        want: u32,
    },
    /// 各块 `numBlocks` 不一致。
    NumBlocksMismatch {
        /// 块序号。
        index: usize,
        /// 文件里写的 numBlocks。
        got: u32,
        /// 第一块写的 numBlocks。
        want: u32,
    },
    /// 文件里的块数与 `numBlocks` 对不上。
    BlockCount {
        /// 实际块数。
        got: usize,
        /// numBlocks 声明的块数。
        want: u32,
    },
    /// 各块 `familyID` 不一致（拼接不同家族的 UF2 才会这样）。
    FamilyMismatch {
        /// 块序号。
        index: usize,
        /// 本块的家族号。
        got: u32,
        /// 第一块的家族号。
        want: u32,
    },
    /// 块与块之间的地址顺序倒退（拼不回镜像）。
    OutOfOrder {
        /// 块序号。
        index: usize,
        /// 本块地址。
        addr: u32,
        /// 上一块结束的地址。
        prev_end: u32,
    },
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::NotBlockAligned { len } => {
                write!(
                    f,
                    "文件 {len} 字节不是 512 的整数倍（UF2 由 512 字节块构成）"
                )
            }
            ParseError::BadMagic { index, which, got } => write!(
                f,
                "第 {index} 块的 {which} 魔数不对：0x{got:08X}（规范里的三个魔数是 \
                 0x0A324655 / 0x9E5D5157 / 0x0AB16F30）"
            ),
            ParseError::PayloadTooLarge { index, size } => write!(
                f,
                "第 {index} 块的 payloadSize = {size} 超过 476（规范 §File format：偏移 32 起 476 字节）"
            ),
            ParseError::BadBlockNo { index, got, want } => write!(
                f,
                "第 {index} 块的 blockNo = {got}，应为 {want}（规范：从 0 起连续）"
            ),
            ParseError::NumBlocksMismatch { index, got, want } => write!(
                f,
                "第 {index} 块的 numBlocks = {got}，与第一块的 {want} 不一致（规范：整个文件的块数）"
            ),
            ParseError::BlockCount { got, want } => {
                write!(f, "文件里有 {got} 块，而 numBlocks 写的是 {want}")
            }
            ParseError::FamilyMismatch { index, got, want } => write!(
                f,
                "第 {index} 块的 familyID = 0x{got:08X}，与第一块的 0x{want:08X} 不一致"
            ),
            ParseError::OutOfOrder {
                index,
                addr,
                prev_end,
            } => write!(
                f,
                "第 {index} 块的地址 0x{addr:08X} 在上一块结束地址 0x{prev_end:08X} 之前"
            ),
        }
    }
}

/// **按规范独立实现**的读回器：逐块校验三个魔数 / `payloadSize` / `blockNo` / `numBlocks` /
/// `familyID`，并把各块 payload 按 `targetAddr` 拼回镜像。
///
/// 为什么值得单独写一个（而不是"把 [`encode`] 反过来跑"）：编码器与解析器**共用同一套常量**
/// 却走**不同的代码路径**，于是"编码器把字段写错位"这类错误能被自己的断言抓住；再叠上官方
/// `uf2conv.py` 的交叉验证（见 `crates/zl/tests/probe_uf2.rs`）就是两道独立的关卡。
pub fn parse(buf: &[u8]) -> Result<Parsed, ParseError> {
    if buf.is_empty() || buf.len() % BLOCK_SIZE != 0 {
        return Err(ParseError::NotBlockAligned { len: buf.len() });
    }
    let n = buf.len() / BLOCK_SIZE;
    let u32_at = |b: &[u8], o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let mut blocks: Vec<Block> = Vec::with_capacity(n);
    let mut num_blocks: Option<u32> = None;
    let mut family: Option<u32> = None;
    for i in 0..n {
        let b = &buf[i * BLOCK_SIZE..(i + 1) * BLOCK_SIZE];
        let start0 = u32_at(b, 0);
        let start1 = u32_at(b, 4);
        let end = u32_at(b, BLOCK_SIZE - 4);
        for (which, got, want) in [
            ("start0", start0, MAGIC_START0),
            ("start1", start1, MAGIC_START1),
            ("end", end, MAGIC_END),
        ] {
            if got != want {
                return Err(ParseError::BadMagic {
                    index: i,
                    which,
                    got,
                });
            }
        }
        let flags = u32_at(b, 8);
        let addr = u32_at(b, 12);
        let payload_size = u32_at(b, 16);
        if payload_size as usize > PAYLOAD_MAX {
            return Err(ParseError::PayloadTooLarge {
                index: i,
                size: payload_size,
            });
        }
        let block_no = u32_at(b, 20);
        if block_no as usize != i {
            return Err(ParseError::BadBlockNo {
                index: i,
                got: block_no,
                want: i as u32,
            });
        }
        let file_blocks = u32_at(b, 24);
        match num_blocks {
            None => num_blocks = Some(file_blocks),
            Some(want) if want != file_blocks => {
                return Err(ParseError::NumBlocksMismatch {
                    index: i,
                    got: file_blocks,
                    want,
                });
            }
            _ => {}
        }
        let family_or_size = u32_at(b, 28);
        if flags & FLAG_FAMILY_ID_PRESENT != 0 {
            match family {
                None => family = Some(family_or_size),
                Some(want) if want != family_or_size => {
                    return Err(ParseError::FamilyMismatch {
                        index: i,
                        got: family_or_size,
                        want,
                    });
                }
                _ => {}
            }
        }
        let data = b[HEADER_SIZE..HEADER_SIZE + payload_size as usize].to_vec();
        blocks.push(Block {
            block_no,
            addr,
            payload_size,
            flags,
            family_or_size,
            data,
        });
    }
    let declared = num_blocks.unwrap_or(0);
    if declared as usize != n {
        return Err(ParseError::BlockCount {
            got: n,
            want: declared,
        });
    }
    // 按 targetAddr 拼回镜像：块之间留零填充（与官方 uf2conv.py 的 convert_from_uf2 同口径）
    let image_addr = blocks.iter().map(|b| b.addr).min().unwrap_or(0);
    let end = blocks
        .iter()
        .map(|b| b.addr + b.payload_size)
        .max()
        .unwrap_or(image_addr);
    let mut image = vec![0u8; (end - image_addr) as usize];
    let mut prev_end = image_addr;
    let mut ordered: Vec<&Block> = blocks.iter().collect();
    ordered.sort_by_key(|b| b.addr);
    for (i, b) in ordered.iter().enumerate() {
        if b.addr < prev_end {
            return Err(ParseError::OutOfOrder {
                index: i,
                addr: b.addr,
                prev_end,
            });
        }
        let off = (b.addr - image_addr) as usize;
        image[off..off + b.data.len()].copy_from_slice(&b.data);
        prev_end = b.addr + b.payload_size;
    }
    Ok(Parsed {
        blocks,
        num_blocks: declared,
        family,
        image,
        image_addr,
    })
}

// ───────────────────────────── 认盘（BOOTSEL）─────────────────────────────

/// 一个挂载点是不是 **BOOTSEL 大容量盘**：盘根有 [`INFO_FILE`]（规范 §INFO_UF2.TXT 明说
/// 大小写两种都认）。**不按盘符名字猜**（`RP2350` 这类名字是惯例，不是契约）。
pub fn is_bootsel_dir(dir: &std::path::Path) -> bool {
    [INFO_FILE, "info_uf2.txt"]
        .iter()
        .any(|n| dir.join(n).is_file())
}

/// 本机挂着的 BOOTSEL 盘（按 [`is_bootsel_dir`] 认）。
///
/// 找哪些目录：macOS 的 `/Volumes`、Linux 的 `/media` / `/media/<用户>` / `/run/media/<用户>` /
/// `/mnt`。**只读一层、拿不到就当空表**（不猜盘符、不递归扫盘）。
pub fn bootsel_volumes() -> Vec<String> {
    let mut roots: Vec<std::path::PathBuf> = vec![std::path::PathBuf::from("/Volumes")];
    if let Some(user) = std::env::var_os("USER") {
        roots.push(std::path::PathBuf::from("/run/media").join(&user));
        roots.push(std::path::PathBuf::from("/media").join(&user));
    }
    roots.push(std::path::PathBuf::from("/media"));
    roots.push(std::path::PathBuf::from("/mnt"));
    let mut out: Vec<String> = Vec::new();
    for root in roots {
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() && is_bootsel_dir(&p) {
                let s = p.display().to_string();
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
    }
    out.sort();
    out
}

// ───────────────────────────── 点名错误 ─────────────────────────────

/// `E9303`：产物不存在 / 格式不对 / 是空的 / 家族号没有来源。
pub fn artifact_missing(note: String) -> ErrInfo {
    let d = Diagnostic::new("E9303").note(note);
    ErrInfo::from_diagnostic(ErrKind::ArtifactMissing, d)
}

/// `E9304` 产物超出芯片 Flash 范围（UF2 这里同样**不跳过**范围检查）。
pub fn outside_flash(note: String) -> ErrInfo {
    let d = Diagnostic::new("E9304").note(note);
    ErrInfo::from_diagnostic(ErrKind::ArtifactOutsideFlash, d)
}

/// `E9320`：这个后端不做这个动作 / 拿不到某条**必须有来源**的事实（这里是 familyID）。
pub fn backend_unsupported(note: String, missing: &str, model: &str) -> ErrInfo {
    let d = Diagnostic::new("E9320")
        .arg("what", "uf2")
        .note(note)
        .arg("missing", missing)
        .arg("model", model);
    ErrInfo::from_diagnostic(ErrKind::BackendUnsupported, d)
}

/// `E9322` 操作失败：UF2 文件解析不过（坏块、家族号不一致、块数对不上……）。
pub fn operation_failed(what: &str, reason: &str, note: String) -> ErrInfo {
    let d = Diagnostic::new("E9322")
        .arg("what", what)
        .arg("reason", reason)
        .note(note);
    ErrInfo::from_diagnostic(ErrKind::OperationFailed, d)
}

/// 家族号没有来源时的报错（**列出现在认识的型号 + 出处**，绝不套用别的型号）。
pub fn unknown_family(model: &str) -> ErrInfo {
    let known: Vec<String> = FAMILIES
        .iter()
        .map(|f| format!("{} = 0x{:08X}", f.name, f.id))
        .collect();
    backend_unsupported(
        format!(
            "UF2 的 familyID 按 pico-sdk 是**每型号**事实，拿不到就不猜、也不套用别的型号。\
             现在认识的型号：{}。来源：{}。给 `--chip <型号>`（或让清单**直接依赖**该芯片的包）后重跑。",
            known.join(" / "),
            PICO_UF2_H
        ),
        "familyID",
        model,
    )
}

/// 族表里某个家族的「(名字, 家族号, 出处)」三元组（报告里给出**来源**用）。
pub fn family_facts(f: &Family) -> Vec<(String, String)> {
    vec![
        ("name".to_string(), f.name.to_string()),
        ("familyID".to_string(), format!("0x{:08X}", f.id)),
        ("familySource".to_string(), f.source.to_string()),
        ("flashBase".to_string(), format!("0x{:08X}", f.flash_base)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rp2040() -> &'static Family {
        family_of("rp2040").expect("rp2040 在族表里")
    }

    fn rp2350() -> &'static Family {
        family_of("rp2350").expect("rp2350 在族表里")
    }

    /// 家族号**逐个**与 pico-sdk 原文一致（来源写在每项的 `source` 里）。
    ///
    /// 这条断言是"不许凭记忆写 ID"的机器判据：改了表就得对着 `boot/uf2.h` 重新抄一遍。
    #[test]
    fn family_ids_come_from_pico_sdk() {
        let want = [
            ("rp2040", 0xe48b_ff56u32, "RP2040_FAMILY_ID"),
            ("rp2350", 0xe48b_ff59, "RP2350_ARM_S_FAMILY_ID"),
            ("rp2350-riscv", 0xe48b_ff5a, "RP2350_RISCV_FAMILY_ID"),
            ("rp2350-arm-ns", 0xe48b_ff5b, "RP2350_ARM_NS_FAMILY_ID"),
        ];
        assert_eq!(FAMILIES.len(), want.len(), "族表项数");
        for (name, id, mac) in want {
            let f = family_of(name).unwrap_or_else(|| panic!("{name} 应在族表里"));
            assert_eq!(f.id, id, "{name} 的家族号");
            assert!(
                f.source.contains(mac),
                "{name} 的出处应写宏名 {mac}：{}",
                f.source
            );
            assert!(
                f.source.contains("pico-sdk"),
                "{name} 的出处应指向 pico-sdk：{}",
                f.source
            );
            assert_eq!(f.flash_base, XIP_BASE, "{name} 的 XIP 基址");
        }
        assert!(family_of("stm32f103").is_none(), "不认识的型号不许猜");
        assert!(family_of("esp32c3").is_none());
    }

    /// **族号不是抄来的**：直接从**入库的 pico-sdk 原文**（随包 `vendor/pico-sdk-boot-uf2.h`）里
    /// 解 `#define`，与 [`FAMILIES`] 逐项比 —— 于是"家族号来自 pico-sdk"这条有**仓库内的机器判据**
    /// （离线可复核：改一个数就得同时改原文与表，两边对不上立刻红）。
    #[test]
    fn family_ids_match_the_vendored_pico_sdk_header() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packages/probe/zhul/uf2/vendor/pico-sdk-boot-uf2.h");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("读 {}：{e}（入库原文不许删）", path.display()));
        let define = |name: &str| -> u32 {
            for line in text.lines() {
                let Some(rest) = line.trim().strip_prefix("#define") else {
                    continue;
                };
                let mut it = rest.split_whitespace();
                if it.next() != Some(name) {
                    continue;
                }
                let raw = it.next().unwrap_or("").trim_end_matches('u');
                let hex = raw.trim_start_matches("0x").trim_start_matches("0X");
                return u32::from_str_radix(hex, 16)
                    .unwrap_or_else(|_| panic!("原文里 {name} 的取值解不出：{raw}"));
            }
            panic!("入库原文里没有 {name}");
        };
        for (mac, want) in [
            ("RP2040_FAMILY_ID", 0xe48b_ff56u32),
            ("RP2350_ARM_S_FAMILY_ID", 0xe48b_ff59),
            ("RP2350_RISCV_FAMILY_ID", 0xe48b_ff5a),
            ("RP2350_ARM_NS_FAMILY_ID", 0xe48b_ff5b),
            ("UF2_FLAG_FAMILY_ID_PRESENT", FLAG_FAMILY_ID_PRESENT),
            ("UF2_MAGIC_START0", MAGIC_START0),
            ("UF2_MAGIC_START1", MAGIC_START1),
            ("UF2_MAGIC_END", MAGIC_END),
        ] {
            assert_eq!(define(mac), want, "pico-sdk 原文里的 {mac}");
        }
        // 表里每一项都要给出处，且出处指向入库的那份（`source` 里带行号）
        for f in FAMILIES {
            assert!(
                f.source.contains("boot/uf2.h") && f.source.contains('L'),
                "{} 的出处要指向 boot/uf2.h 且带行号：{}",
                f.name,
                f.source
            );
        }
    }

    /// 别名与 `命名空间/名字` 写法都能认（`raspberrypi/rp2040` 取末段比）。
    #[test]
    fn family_aliases_resolve() {
        assert_eq!(family_of("PICO").unwrap().name, "rp2040");
        assert_eq!(family_of("raspberrypi/rp2040").unwrap().name, "rp2040");
        assert_eq!(family_of("Pico2").unwrap().name, "rp2350");
        assert_eq!(family_of("rp2350-riscv").unwrap().id, 0xe48b_ff5a);
    }

    /// 编码 → 独立解析 → **逐字节相同**；字段逐项对账。
    #[test]
    fn encode_then_parse_round_trips_byte_for_byte() {
        let data: Vec<u8> = (0..1000u32).map(|i| (i % 251) as u8).collect();
        let enc = encode(
            &[Range {
                addr: XIP_BASE,
                data: data.clone(),
            }],
            rp2040(),
        );
        assert_eq!(enc.bytes.len(), 4 * BLOCK_SIZE, "1000 B / 256 = 4 块");
        assert_eq!(enc.blocks, 4);
        let p = parse(&enc.bytes).expect("自己编的自己解得开");
        assert_eq!(p.num_blocks, 4);
        assert_eq!(p.family, Some(0xe48b_ff56));
        assert_eq!(p.image_addr, XIP_BASE);
        assert_eq!(p.image, data, "拼回来的镜像必须与输入逐字节相同");
        // 每块的三个魔数 + 字段（不用 encode 的常量，用规范里的字面值）
        assert_eq!(
            u32::from_le_bytes(enc.bytes[0..4].try_into().unwrap()),
            0x0A32_4655
        );
        assert_eq!(
            u32::from_le_bytes(enc.bytes[4..8].try_into().unwrap()),
            0x9E5D_5157
        );
        assert_eq!(
            u32::from_le_bytes(enc.bytes[508..512].try_into().unwrap()),
            0x0AB1_6F30
        );
        assert_eq!(
            u32::from_le_bytes(enc.bytes[8..12].try_into().unwrap()),
            FLAG_FAMILY_ID_PRESENT,
            "flags 必须置 familyID present"
        );
        assert_eq!(
            u32::from_le_bytes(enc.bytes[12..16].try_into().unwrap()),
            XIP_BASE,
            "第一块的 targetAddr"
        );
        assert_eq!(
            u32::from_le_bytes(enc.bytes[16..20].try_into().unwrap()),
            256
        );
        assert_eq!(u32::from_le_bytes(enc.bytes[20..24].try_into().unwrap()), 0);
        assert_eq!(u32::from_le_bytes(enc.bytes[24..28].try_into().unwrap()), 4);
        assert_eq!(
            u32::from_le_bytes(enc.bytes[28..32].try_into().unwrap()),
            0xe48b_ff56,
            "familyID 在偏移 28"
        );
        for (i, b) in p.blocks.iter().enumerate() {
            assert_eq!(b.block_no, i as u32);
            assert_eq!(b.addr, XIP_BASE + (i as u32) * 256);
            let want: u32 = if i == 3 { 232 } else { 256 }; // 1000 = 256*3 + 232
            assert_eq!(b.payload_size, want);
            assert_eq!(b.data.len(), want as usize);
        }
    }

    /// 末块不足 256：`payloadSize` **如实写实际字节数**，data 其余补零。
    #[test]
    fn short_final_block_reports_its_real_size() {
        let enc = encode(
            &[Range {
                addr: XIP_BASE,
                data: vec![0x5Au8; 300],
            }],
            rp2350(),
        );
        assert_eq!(enc.bytes.len(), 2 * BLOCK_SIZE);
        let p = parse(&enc.bytes).unwrap();
        assert_eq!(p.blocks[0].payload_size, 256);
        assert_eq!(p.blocks[1].payload_size, 44);
        assert_eq!(p.blocks[1].data.len(), 44);
        assert_eq!(p.image, vec![0x5Au8; 300]);
        // 补齐的字节真的是 0（规范："Data, padded with zeros"）
        assert!(
            enc.bytes[BLOCK_SIZE + HEADER_SIZE + 44..BLOCK_SIZE + 508]
                .iter()
                .all(|b| *b == 0),
            "data 剩余部分应补零"
        );
        assert_eq!(p.family, Some(0xe48b_ff59));
    }

    /// 多区间（ELF 的多个 PT_LOAD 段）：地址不连续也能逐字节拼回来。
    #[test]
    fn multiple_ranges_keep_their_addresses() {
        let enc = encode(
            &[
                Range {
                    addr: XIP_BASE,
                    data: vec![0x11u8; 256],
                },
                Range {
                    addr: XIP_BASE + 0x1000,
                    data: vec![0x22u8; 16],
                },
            ],
            rp2040(),
        );
        assert_eq!(enc.blocks, 2);
        assert_eq!(enc.min_addr, XIP_BASE);
        assert_eq!(enc.end_addr, XIP_BASE + 0x1010);
        let p = parse(&enc.bytes).unwrap();
        assert_eq!(p.blocks[1].addr, XIP_BASE + 0x1000);
        assert_eq!(p.image.len(), 0x1010);
        assert_eq!(p.image[0], 0x11);
        assert_eq!(p.image[0x0FFF], 0x00, "段间空隙补零");
        assert_eq!(p.image[0x1000], 0x22);
    }

    /// 坏块**逐条点名**：魔数、payloadSize、blockNo、numBlocks、家族号、块数。
    #[test]
    fn parser_points_out_every_bad_block() {
        let good = encode(
            &[Range {
                addr: XIP_BASE,
                data: vec![1u8; 300],
            }],
            rp2040(),
        )
        .bytes;
        // 长度不是 512 的倍数
        assert!(matches!(
            parse(&good[..100]).unwrap_err(),
            ParseError::NotBlockAligned { .. }
        ));
        // 三个魔数各改一处
        for (off, which) in [(0usize, "start0"), (4, "start1"), (BLOCK_SIZE - 4, "end")] {
            let mut bad = good.clone();
            bad[off] ^= 0xFF;
            match parse(&bad).unwrap_err() {
                ParseError::BadMagic { which: w, .. } => assert_eq!(w, which),
                other => panic!("应报 BadMagic({which})，实得 {other:?}"),
            }
        }
        // payloadSize > 476
        let mut bad = good.clone();
        bad[16..20].copy_from_slice(&477u32.to_le_bytes());
        assert!(matches!(
            parse(&bad).unwrap_err(),
            ParseError::PayloadTooLarge { size: 477, .. }
        ));
        // blockNo 不连续
        let mut bad = good.clone();
        bad[BLOCK_SIZE + 20..BLOCK_SIZE + 24].copy_from_slice(&7u32.to_le_bytes());
        assert!(matches!(
            parse(&bad).unwrap_err(),
            ParseError::BadBlockNo { got: 7, .. }
        ));
        // numBlocks 各块不一致
        let mut bad = good.clone();
        bad[BLOCK_SIZE + 24..BLOCK_SIZE + 28].copy_from_slice(&9u32.to_le_bytes());
        assert!(matches!(
            parse(&bad).unwrap_err(),
            ParseError::NumBlocksMismatch { got: 9, .. }
        ));
        // 家族号不一致（把第二块的家族号改掉）
        let mut bad = good.clone();
        bad[BLOCK_SIZE + 28..BLOCK_SIZE + 32].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        assert!(matches!(
            parse(&bad).unwrap_err(),
            ParseError::FamilyMismatch {
                got: 0x1234_5678,
                ..
            }
        ));
        // 文件里块数与 numBlocks 对不上（追加一块）
        let mut bad = good.clone();
        bad.extend_from_slice(&good[..BLOCK_SIZE]);
        assert!(matches!(
            parse(&bad).unwrap_err(),
            ParseError::BadBlockNo {
                index: 2,
                got: 0,
                want: 2
            }
        ));
    }

    /// `--dry-run`、报告与 CLI 用的错误码都在码表里（`E9303` / `E9304` / `E9320` / `E9322`）。
    #[test]
    fn errors_use_registered_codes() {
        for e in [
            artifact_missing("x".to_string()),
            outside_flash("x".to_string()),
            unknown_family("stm32f103"),
            operation_failed("uf2-parse", "bad-magic", "x".to_string()),
        ] {
            assert!(
                ["E9303", "E9304", "E9320", "E9322"].contains(&e.code.as_str()),
                "码应是登记过的探针码：{}",
                e.code
            );
        }
    }

    /// 认盘：**只有**盘根有 `INFO_UF2.TXT`（大小写两种写法都认）的目录才算 BOOTSEL 盘 ——
    /// 盘符名字（`RP2350`）是惯例不是契约，**不按名字猜**。
    #[test]
    fn bootsel_detection_uses_the_info_file() {
        let base = std::env::temp_dir().join(format!("zl-uf2-vol-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let upper = base.join("RP2350");
        let lower = base.join("PICO");
        let other = base.join("NOT-A-BOARD");
        for d in [&upper, &lower, &other] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(upper.join("INFO_UF2.TXT"), "UF2 Bootloader v1.0\n").unwrap();
        std::fs::write(lower.join("info_uf2.txt"), "UF2 Bootloader v1.0\n").unwrap();
        std::fs::write(other.join("readme.txt"), "不是板子\n").unwrap();
        assert!(is_bootsel_dir(&upper), "大写文件名要认");
        assert!(
            is_bootsel_dir(&lower),
            "小写文件名也要认（规范：upper or lower case）"
        );
        assert!(!is_bootsel_dir(&other), "没有 INFO_UF2.TXT 就不是 UF2 盘");
        assert!(!is_bootsel_dir(&base.join("no-such-dir")));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// `INFO_UF2.TXT` 是认盘的唯一依据（规范 §INFO_UF2.TXT），名字不许改。
    #[test]
    fn info_file_name_matches_the_spec() {
        assert_eq!(INFO_FILE, "INFO_UF2.TXT");
        assert_eq!(PAYLOAD_MAX, 476, "偏移 32 起 476 字节");
        assert_eq!(BLOCK_SIZE, 512);
    }

    /// 手工拼一个 ELF32（只有程序头，够 `parse_program_headers` 用）。
    ///
    /// 这是**补充**：真产物的 ELF 走集成测试 `crates/zl/tests/probe_uf2.rs`（`zl build` 出来的
    /// `app.elf`），这里只覆盖"没有程序头 / 重叠 / 乱序"这几条 CLI 造不出来的路径。
    fn tiny_elf(segs: &[(u32, Vec<u8>)]) -> Vec<u8> {
        let phoff = 52u32;
        let phentsize = 32u32;
        let data_off = phoff + phentsize * segs.len() as u32;
        let mut e = vec![0u8; 52];
        e[0..4].copy_from_slice(b"\x7fELF");
        e[4] = 1; // ELF32
        e[5] = 1; // little endian
        e[16] = 2; // ET_EXEC
        e[18] = 40; // EM_ARM
        e[28..32].copy_from_slice(&phoff.to_le_bytes());
        e[42..44].copy_from_slice(&(phentsize as u16).to_le_bytes());
        e[44..46].copy_from_slice(&(segs.len() as u16).to_le_bytes());
        let mut ph = Vec::new();
        let mut data = Vec::new();
        for (lma, bytes) in segs {
            let off = data_off + data.len() as u32;
            let mut h = vec![0u8; 32];
            h[0..4].copy_from_slice(&1u32.to_le_bytes()); // PT_LOAD
            h[4..8].copy_from_slice(&off.to_le_bytes()); // p_offset
            h[8..12].copy_from_slice(&lma.to_le_bytes()); // p_vaddr
            h[12..16].copy_from_slice(&lma.to_le_bytes()); // p_paddr（LMA）
            h[16..20].copy_from_slice(&(bytes.len() as u32).to_le_bytes()); // p_filesz
            h[20..24].copy_from_slice(&(bytes.len() as u32).to_le_bytes()); // p_memsz
            ph.extend_from_slice(&h);
            data.extend_from_slice(bytes);
        }
        e.extend_from_slice(&ph);
        e.extend_from_slice(&data);
        e
    }

    /// ELF 的**多个** `PT_LOAD` 段：按 LMA 取出、顺序稳定、逐字节进 UF2。
    #[test]
    fn elf_segments_come_out_in_lma_order() {
        let elf = tiny_elf(&[
            (XIP_BASE + 0x1000, vec![0xBBu8; 8]),
            (XIP_BASE, vec![0xAAu8; 300]),
        ]);
        let ranges = ranges_from_elf(&elf).expect("解出区间");
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].addr, XIP_BASE, "按 LMA 升序");
        assert_eq!(ranges[0].data.len(), 300);
        assert_eq!(ranges[1].addr, XIP_BASE + 0x1000);
        let enc = encode(&ranges, rp2040());
        let p = parse(&enc.bytes).unwrap();
        assert_eq!(p.image.len(), 0x1008);
        assert_eq!(p.image[0], 0xAA);
        assert_eq!(p.image[300], 0x00, "段间空隙补零");
        assert_eq!(p.image[0x1000], 0xBB);
    }

    /// 没有程序头 / 区间重叠 ⇒ **点名**（不猜地址、不静默丢段）。
    #[test]
    fn elf_without_program_headers_or_with_overlap_is_rejected() {
        let mut no_ph = tiny_elf(&[(XIP_BASE, vec![1u8; 4])]);
        no_ph[44..46].copy_from_slice(&0u16.to_le_bytes()); // e_phnum = 0
        let e = ranges_from_elf(&no_ph).unwrap_err();
        assert!(e.contains("PT_LOAD"), "{e}");
        let overlap = tiny_elf(&[(XIP_BASE, vec![1u8; 64]), (XIP_BASE + 32, vec![2u8; 64])]);
        let e = ranges_from_elf(&overlap).unwrap_err();
        assert!(e.contains("重叠"), "{e}");
        // 程序头指向的数据越界也要报，不许 panic
        let mut trunc = tiny_elf(&[(XIP_BASE, vec![7u8; 64])]);
        trunc.truncate(60);
        assert!(ranges_from_elf(&trunc).is_err());
    }

    /// 地址**连续**的两个 `PT_LOAD` 合成一个区间 ⇒ `.bin` 与 `.elf` 打出的 `.uf2`
    /// 逐字节相同（实测真产物就是 0x10000000+68 与 0x10000044+788 两段）。
    #[test]
    fn contiguous_segments_merge_so_bin_and_elf_agree() {
        let mut whole = vec![0x11u8; 68];
        whole.extend_from_slice(&[0x22u8; 788]);
        let elf = tiny_elf(&[
            (XIP_BASE, vec![0x11u8; 68]),
            (XIP_BASE + 68, vec![0x22u8; 788]),
        ]);
        let merged = ranges_from_elf(&elf).expect("解出区间");
        assert_eq!(merged.len(), 1, "连续段应合并成一个区间");
        assert_eq!(merged[0].addr, XIP_BASE);
        assert_eq!(merged[0].data, whole, "合并后的字节与整段相同");
        // 同一条数据走"单个区间"这条路的编码结果必须逐字节一致
        let from_elf = encode(&merged, rp2040());
        let from_bin = encode(
            &[Range {
                addr: XIP_BASE,
                data: whole,
            }],
            rp2040(),
        );
        assert_eq!(
            from_elf.bytes, from_bin.bytes,
            ".elf 与 .bin 的 UF2 应逐字节相同"
        );
    }
}
