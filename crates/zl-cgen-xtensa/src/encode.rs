//! **`encode()` 与一个小汇编器**：把 [`Instr`] 变成三个字节，顺便解决标签与偏移。
//!
//! 这一层只做三件事：
//!
//! 1. **算偏移**（分支是字节、`j`/`call0` 是字、`l32r` 是相对 `align4(pc+3)` 的负偏移），
//!    单位与公式逐条写在 [`crate::isa`] 的模块头；
//! 2. **解析标签**（前向引用先占位、`finish()` 时回填）；
//! 3. **对齐**（`call0`/`j` 的目标必须 4 字节对齐；3 字节指令靠 `nop` 补齐）。
//!
//! 这里**不猜编码**：每一条都落到 [`crate::isa`] 里带手册页的函数；越界就返回
//! [`EncodeError`]，绝不截断。

use std::collections::BTreeMap;

use crate::Image;
use crate::isa::{self, EncodeError};

/// 跳转/常量池的目标：绝对地址（第二阶段链接器算好的）或标签（本模块回填）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// 绝对地址（虚拟地址，32 位）。
    Absolute(u32),
    /// 标签名；由 [`Assembler::finish`] 回填。
    Label(String),
}

impl From<u32> for Target {
    fn from(value: u32) -> Self {
        Target::Absolute(value)
    }
}

impl From<&str> for Target {
    fn from(value: &str) -> Self {
        Target::Label(value.to_string())
    }
}

impl From<String> for Target {
    fn from(value: String) -> Self {
        Target::Label(value)
    }
}

/// 本阶段支持的 15 条指令（与 [`crate::isa::INSTRUCTIONS`] 一一对应）。
///
/// 指令都是 **24 位**：`code.len()` 是 3 的整数倍。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instr {
    /// `movi at, imm`（p.16）：12 位有符号立即数。
    Movi {
        /// 目标寄存器 `a0..a15`。
        at: u8,
        /// 12 位有符号立即数（−2048..2047）。
        imm: i32,
    },
    /// `addi at, as, imm`（p.14）：8 位有符号立即数。
    Addi {
        /// 目标寄存器。
        at: u8,
        /// 源寄存器。
        as_: u8,
        /// 8 位有符号立即数。
        imm: i8,
    },
    /// `add ar, as, at`（p.12）。
    Add {
        /// 目标寄存器。
        ar: u8,
        /// 第一源寄存器。
        as_: u8,
        /// 第二源寄存器。
        at: u8,
    },
    /// `sub ar, as, at`（p.13）。
    Sub {
        /// 目标寄存器。
        ar: u8,
        /// 第一源寄存器。
        as_: u8,
        /// 第二源寄存器。
        at: u8,
    },
    /// `l32i at, as, offset`（RM p.378）：读 32 位内存/外设寄存器。
    L32i {
        /// 目标寄存器。
        at: u8,
        /// 基址寄存器。
        as_: u8,
        /// 字节偏移：0..=1020 且 4 的倍数（编码时除以 4）。
        offset: i16,
    },
    /// `s32i at, as, offset`（RM p.510）：写 32 位内存/外设寄存器。
    S32i {
        /// 源寄存器。
        at: u8,
        /// 基址寄存器。
        as_: u8,
        /// 字节偏移：0..=1020 且 4 的倍数（编码时除以 4）。
        offset: i16,
    },
    /// `beqz as, target`（p.17）：字节偏移分支。
    Beqz {
        /// 被测试的寄存器。
        as_: u8,
        /// 目标（绝对地址或标签）。
        target: Target,
    },
    /// `bnez as, target`（p.17）：字节偏移分支。
    Bnez {
        /// 被测试的寄存器。
        as_: u8,
        /// 目标（绝对地址或标签）。
        target: Target,
    },
    /// `j target`（RM p.366）：**字节**偏移跳转（目标不必 4 字节对齐）。
    J {
        /// 目标（绝对地址或标签）。
        target: Target,
    },
    /// `call0 target`（RM p.297）：**字**偏移调用，目标 4 字节对齐。
    Call0 {
        /// 目标（绝对地址或标签）。
        target: Target,
    },
    /// `l32r at, target`（p.18）：从**低地址**常量池取 32 位常量。
    L32r {
        /// 目标寄存器。
        at: u8,
        /// 常量地址（绝对地址或标签）；必须 4 字节对齐且在 `align4(pc+3) − 0x40000` 之上。
        target: Target,
    },
    /// `and ar, as, at`（`InstructionsRRR.tex:13`）。
    And {
        /// 目标寄存器。
        ar: u8,
        /// 第一源寄存器。
        as_: u8,
        /// 第二源寄存器。
        at: u8,
    },
    /// `or ar, as, at`（`InstructionsRRR.tex:25`）。
    Or {
        /// 目标寄存器。
        ar: u8,
        /// 第一源寄存器。
        as_: u8,
        /// 第二源寄存器。
        at: u8,
    },
    /// `xor ar, as, at`（`InstructionsRRR.tex:41`）。
    Xor {
        /// 目标寄存器。
        ar: u8,
        /// 第一源寄存器。
        as_: u8,
        /// 第二源寄存器。
        at: u8,
    },
    /// `slli ar, as, sh`（`InstructionsRRR.tex:27`，立即数左移 0..31）。
    Slli {
        /// 目标寄存器。
        ar: u8,
        /// 源寄存器。
        as_: u8,
        /// 移位量（0..31）。
        sh: u8,
    },
    /// `srli ar, at, sh`（`InstructionsRRR.tex:31`，立即数**逻辑**右移）。
    Srli {
        /// 目标寄存器。
        ar: u8,
        /// 源寄存器。
        as_: u8,
        /// 移位量（0..31）。
        sh: u8,
    },
    /// `srai ar, at, sh`（`InstructionsRRR.tex:29`，立即数**算术**右移）。
    Srai {
        /// 目标寄存器。
        ar: u8,
        /// 源寄存器。
        as_: u8,
        /// 移位量（0..31）。
        sh: u8,
    },
    /// `ssl as`（`InstructionsRRR.tex:35`）：`SAR ← 32 − AR[s][4:0]`（左移前用；SLL 移 (32−SAR)）。
    Ssl {
        /// 移位量寄存器（低 5 位）。
        as_: u8,
    },
    /// `ssr as`（`InstructionsRRR.tex:36`）：`SAR ← AR[s][4:0]`（右移前用）。
    Ssr {
        /// 移位量寄存器（低 5 位）。
        as_: u8,
    },
    /// `sll ar, as`（`InstructionsRRR.tex:26` + RM p.548）：`AR[r] ← AR[s] << (32 − SAR)`。
    Sll {
        /// 目标寄存器。
        ar: u8,
        /// 源寄存器。
        as_: u8,
    },
    /// `srl ar, at`（`InstructionsRRR.tex:31`）：`AR[r] ← AR[t] >> SAR`（逻辑）。
    Srl {
        /// 目标寄存器。
        ar: u8,
        /// 源寄存器。
        at: u8,
    },
    /// `sra ar, at`（`InstructionsRRR.tex:28`）：`AR[r] ← AR[t] >> SAR`（算术）。
    Sra {
        /// 目标寄存器。
        ar: u8,
        /// 源寄存器。
        at: u8,
    },
    /// `rsr at, sr`（`InstructionsRSR.tex:4`）：读特殊寄存器（本批只用于 `CCOUNT`）。
    Rsr {
        /// 目标寄存器。
        at: u8,
        /// 特殊寄存器号（`CCOUNT` = 234，见 `SpecReg.tex:17`）。
        sr: u8,
    },
    /// `ill`（RM **p.382**，全零字）：非法指令异常（= 运行期 trap 出口）。
    Ill,
    /// `l8ui at, as, off`（`InstructionsRRI8.tex:34`）：`AR[t] ← 零扩展(mem8[AR[s]+off])`。
    L8ui {
        /// 目标寄存器。
        at: u8,
        /// 基址寄存器。
        as_: u8,
        /// 字节偏移（0..=255）。
        off: u8,
    },
    /// `s8i at, as, off`（`InstructionsRRI8.tex:40`）：`mem8[AR[s]+off] ← AR[t][7:0]`。
    ///
    /// 用途：写 ESP32-S3 的 `UART_FIFO_REG`（一个字节推一对 TX FIFO；TRM §26.2 p.928 原文
    /// "put data into TX FIFO by writing UART_RXFIFO_RD_BYTE"）。
    S8i {
        /// 源寄存器（要写的字节在低 8 位）。
        at: u8,
        /// 基址寄存器。
        as_: u8,
        /// 字节偏移（0..=255）。
        off: u8,
    },
    /// `beq as, at, target`（`InstructionsRRI8.tex:17`，寄存器相等，imm8 字节偏移）。
    Beq {
        /// 左操作数。
        as_: u8,
        /// 右操作数。
        at: u8,
        /// 目标（绝对地址或标签）。
        target: Target,
    },
    /// `bne as, at, target`（`InstructionsRRI8.tex:30`）。
    Bne {
        /// 左操作数。
        as_: u8,
        /// 右操作数。
        at: u8,
        /// 目标（绝对地址或标签）。
        target: Target,
    },
    /// `blt as, at, target`（`InstructionsRRI8.tex:24`，**有符号**小于，imm8 字节偏移）。
    Blt {
        /// 左操作数。
        as_: u8,
        /// 右操作数。
        at: u8,
        /// 目标（绝对地址或标签）。
        target: Target,
    },
    /// `bge as, at, target`（`InstructionsRRI8.tex:20`，**有符号**大于等于）。
    Bge {
        /// 左操作数。
        as_: u8,
        /// 右操作数。
        at: u8,
        /// 目标（绝对地址或标签）。
        target: Target,
    },
    /// `bltu as, at, target`（`InstructionsRRI8.tex:26`，**无符号**小于；task-196 的
    /// 调度循环用它做回绕安全的"已过周期数 ≥ 周期"判断：`delta` 越大越该触发）。
    Bltu {
        /// 左操作数（`s`；语义里作**右**比较项 `(0||AR[t]) < (0||AR[s])`）。
        as_: u8,
        /// 右操作数（`t`）。
        at: u8,
        /// 目标（绝对地址或标签）。
        target: Target,
    },
    /// `ret`（p.18）。
    Ret,
    /// `nop`（p.12，24 位）。
    Nop,
    /// `isync`（p.12）。
    Isync,
    /// `rsync`（p.12）。
    Rsync,
}

impl Instr {
    /// 助记符（报错用）。
    pub fn mnemonic(&self) -> &'static str {
        match self {
            Instr::Movi { .. } => "movi",
            Instr::Addi { .. } => "addi",
            Instr::Add { .. } => "add",
            Instr::Sub { .. } => "sub",
            Instr::And { .. } => "and",
            Instr::Or { .. } => "or",
            Instr::Xor { .. } => "xor",
            Instr::Slli { .. } => "slli",
            Instr::Srli { .. } => "srli",
            Instr::Srai { .. } => "srai",
            Instr::L8ui { .. } => "l8ui",
            Instr::S8i { .. } => "s8i",
            Instr::Ssl { .. } => "ssl",
            Instr::Ssr { .. } => "ssr",
            Instr::Sll { .. } => "sll",
            Instr::Srl { .. } => "srl",
            Instr::Sra { .. } => "sra",
            Instr::Rsr { .. } => "rsr",
            Instr::Ill => "ill",
            Instr::Beq { .. } => "beq",
            Instr::Bne { .. } => "bne",
            Instr::Blt { .. } => "blt",
            Instr::Bge { .. } => "bge",
            Instr::Bltu { .. } => "bltu",
            Instr::L32i { .. } => "l32i",
            Instr::S32i { .. } => "s32i",
            Instr::Beqz { .. } => "beqz",
            Instr::Bnez { .. } => "bnez",
            Instr::J { .. } => "j",
            Instr::Call0 { .. } => "call0",
            Instr::L32r { .. } => "l32r",
            Instr::Ret => "ret",
            Instr::Nop => "nop",
            Instr::Isync => "isync",
            Instr::Rsync => "rsync",
        }
    }

    /// 这条指令引用的标签（没有就是 `None`）。
    fn label(&self) -> Option<&str> {
        match self {
            Instr::Beqz { target, .. }
            | Instr::Bnez { target, .. }
            | Instr::J { target }
            | Instr::Call0 { target }
            | Instr::Beq { target, .. }
            | Instr::Bne { target, .. }
            | Instr::Blt { target, .. }
            | Instr::Bge { target, .. }
            | Instr::Bltu { target, .. }
            | Instr::L32r { target, .. } => match target {
                Target::Label(name) => Some(name),
                Target::Absolute(_) => None,
            },
            _ => None,
        }
    }
}

/// 把一条指令编成三个字节。
///
/// `pc` 是指令自身的**虚拟地址**（分支/调用的相对量都以它为基准）；`labels` 是已定义的
/// 标签表（前向引用请用 [`Assembler`]，它会在 `finish()` 时再调一次本函数）。
pub fn encode(
    instr: &Instr,
    pc: u32,
    labels: &BTreeMap<String, u32>,
) -> Result<[u8; 3], EncodeError> {
    let word = match instr {
        Instr::Movi { at, imm } => isa::movi(*at, *imm)?,
        Instr::Addi { at, as_, imm } => isa::addi(*at, *as_, *imm),
        Instr::Add { ar, as_, at } => isa::add(*ar, *as_, *at),
        Instr::Sub { ar, as_, at } => isa::sub(*ar, *as_, *at),
        Instr::And { ar, as_, at } => isa::and(*ar, *as_, *at),
        Instr::Or { ar, as_, at } => isa::or(*ar, *as_, *at),
        Instr::Xor { ar, as_, at } => isa::xor(*ar, *as_, *at),
        Instr::Slli { ar, as_, sh } => isa::slli(*ar, *as_, *sh),
        Instr::Srli { ar, as_, sh } => isa::srli(*ar, *as_, *sh),
        Instr::Srai { ar, as_, sh } => isa::srai(*ar, *as_, *sh),
        Instr::Ssl { as_ } => isa::ssl(*as_),
        Instr::Ssr { as_ } => isa::ssr(*as_),
        Instr::Sll { ar, as_ } => isa::sll(*ar, *as_),
        Instr::Srl { ar, at } => isa::srl(*ar, *at),
        Instr::Sra { ar, at } => isa::sra(*ar, *at),
        Instr::Rsr { at, sr } => isa::rsr(*at, *sr),
        Instr::Ill => isa::ILL,
        Instr::L8ui { at, as_, off } => isa::l8ui(*at, *as_, *off),
        Instr::S8i { at, as_, off } => isa::s8i(*at, *as_, *off),
        Instr::Beq { as_, at, target } => isa::beq(
            *as_,
            *at,
            i8::try_from(branch_delta(*as_, target, pc, labels, "beq")?)
                .map_err(|_| EncodeError::new("beq", "imm8 只收 −128..127 字节"))?
                as u8,
        ),
        Instr::Bne { as_, at, target } => isa::bne(
            *as_,
            *at,
            i8::try_from(branch_delta(*as_, target, pc, labels, "bne")?)
                .map_err(|_| EncodeError::new("bne", "imm8 只收 −128..127 字节"))?
                as u8,
        ),
        Instr::Blt { as_, at, target } => isa::blt(
            *as_,
            *at,
            i8::try_from(branch_delta(*as_, target, pc, labels, "blt")?)
                .map_err(|_| EncodeError::new("blt", "imm8 只收 −128..127 字节"))?
                as u8,
        ),
        Instr::Bge { as_, at, target } => isa::bge(
            *as_,
            *at,
            i8::try_from(branch_delta(*as_, target, pc, labels, "bge")?)
                .map_err(|_| EncodeError::new("bge", "imm8 只收 −128..127 字节"))?
                as u8,
        ),
        Instr::Bltu { as_, at, target } => isa::bltu(
            *as_,
            *at,
            i8::try_from(branch_delta(*as_, target, pc, labels, "bltu")?)
                .map_err(|_| EncodeError::new("bltu", "imm8 只收 −128..127 字节"))?
                as u8,
        ),
        Instr::L32i { at, as_, offset } => isa::l32i(*at, *as_, *offset)?,
        Instr::S32i { at, as_, offset } => isa::s32i(*at, *as_, *offset)?,
        Instr::Beqz { as_, target } => {
            let delta = branch_delta(*as_, target, pc, labels, "beqz")?;
            isa::beqz(*as_, delta)?
        }
        Instr::Bnez { as_, target } => {
            let delta = branch_delta(*as_, target, pc, labels, "bnez")?;
            isa::bnez(*as_, delta)?
        }
        Instr::J { target } => isa::j(jump_delta(target, pc, labels, "j")?)?,
        Instr::Call0 { target } => isa::call0(word_delta(target, pc, labels, "call0")?)?,
        Instr::L32r { at, target } => {
            let addr = resolve(target, labels, "l32r")?;
            let delta = isa::l32r_delta(pc, addr);
            let delta = i32::try_from(delta).map_err(|_| {
                EncodeError::new(
                    "l32r",
                    format!("偏移 {delta} 超出 32 位（目标 {addr:#010X}）"),
                )
            })?;
            isa::l32r(*at, delta)?
        }
        Instr::Ret => isa::RET,
        Instr::Nop => isa::NOP,
        Instr::Isync => isa::ISYNC,
        Instr::Rsync => isa::RSYNC,
    };
    Ok(isa::to_bytes(word))
}

fn resolve(
    target: &Target,
    labels: &BTreeMap<String, u32>,
    what: &'static str,
) -> Result<u32, EncodeError> {
    match target {
        Target::Absolute(addr) => Ok(*addr),
        Target::Label(name) => labels
            .get(name)
            .copied()
            .ok_or_else(|| EncodeError::new(what, format!("标签 `{name}` 未定义"))),
    }
}

/// 分支偏移 = 目标 − (PC + 4)，单位**字节**（手册 p.17）。
fn branch_delta(
    _as: u8,
    target: &Target,
    pc: u32,
    labels: &BTreeMap<String, u32>,
    what: &'static str,
) -> Result<i32, EncodeError> {
    let addr = resolve(target, labels, what)?;
    let delta = i64::from(addr) - (i64::from(pc) + 4);
    i32::try_from(delta).map_err(|_| EncodeError::new(what, format!("分支偏移 {delta} 超出 32 位")))
}

/// `j` 的字节偏移 = 目标 − (PC + 4)（RM p.366；与 `call0` 的**字**偏移不同）。
fn jump_delta(
    target: &Target,
    pc: u32,
    labels: &BTreeMap<String, u32>,
    what: &'static str,
) -> Result<i32, EncodeError> {
    let addr = resolve(target, labels, what)?;
    let delta = i64::from(addr) - (i64::from(pc) + 4);
    i32::try_from(delta).map_err(|_| EncodeError::new(what, format!("J 偏移 {delta} 超出 32 位")))
}

/// `call0` 的字偏移 = `(目标 >> 2) − (PC >> 2) − 1`（RM p.297）。
///
/// 目标必须 **4 字节对齐**：`CALL` 格式的语义是 `PC ← (PC[31:2] + imm + 1)[31:2] || 00`，
/// 低两位被强制清零。给一个非对齐目标就是编码错误，不静默取整。
fn word_delta(
    target: &Target,
    pc: u32,
    labels: &BTreeMap<String, u32>,
    what: &'static str,
) -> Result<i32, EncodeError> {
    let addr = resolve(target, labels, what)?;
    if addr & 3 != 0 {
        return Err(EncodeError::new(
            what,
            format!(
                "目标 {addr:#010X} 没有 4 字节对齐（CALL 格式的 PC 低两位固定为 00，手册 p.17）"
            ),
        ));
    }
    let delta = i64::from(addr >> 2) - i64::from(pc >> 2) - 1;
    i32::try_from(delta).map_err(|_| EncodeError::new(what, format!("字偏移 {delta} 超出 32 位")))
}

/// 一条待回填的指令（前向标签）。
#[derive(Debug)]
struct Fixup {
    /// 指令在 `code` 里的字节偏移。
    at: usize,
    /// 指令自身的虚拟地址。
    pc: u32,
    /// 原始指令。
    instr: Instr,
}

/// **小汇编器**：按顺序发指令、记标签，`finish()` 回填前向引用并出 [`Image`]。
///
/// 它不分配常量池（`l32r` 的目标要么是绝对地址、要么是已定义的标签）；常量池的布局
/// 是第二阶段链接器的事。这也意味着 `l32r` 目前只能指向**低地址**的常量——这是
/// 硬件语义，不是本骨架的偷懒（见 [`crate::isa::l32r`]）。
#[derive(Debug)]
pub struct Assembler {
    origin: u32,
    code: Vec<u8>,
    labels: BTreeMap<String, u32>,
    fixups: Vec<Fixup>,
}

impl Assembler {
    /// 从 `origin` 开始放代码。
    pub fn new(origin: u32) -> Assembler {
        Assembler {
            origin,
            code: Vec::new(),
            labels: BTreeMap::new(),
            fixups: Vec::new(),
        }
    }

    /// 当前地址（`origin + 已发字节数`）。
    pub fn pc(&self) -> u32 {
        self.origin + self.code.len() as u32
    }

    /// 定义标签（指向**下一条**指令的地址）。
    ///
    /// 重名是程序员的错：直接 `panic`（内部 API，不是用户输入）。
    pub fn label(&mut self, name: &str) -> &mut Self {
        assert!(
            !self.labels.contains_key(name),
            "标签 `{name}` 重复定义（上一个在 {:#010X}）",
            self.labels[name]
        );
        self.labels.insert(name.to_string(), self.pc());
        self
    }

    /// 发一条指令。前向标签先写三个零字节占位，[`Assembler::finish`] 时回填。
    pub fn emit(&mut self, instr: Instr) -> Result<&mut Self, EncodeError> {
        let pc = self.pc();
        let at = self.code.len();
        match instr.label() {
            Some(name) if !self.labels.contains_key(name) => {
                self.code.extend_from_slice(&[0, 0, 0]);
                self.fixups.push(Fixup { at, pc, instr });
            }
            _ => {
                let bytes = encode(&instr, pc, &self.labels)?;
                self.code.extend_from_slice(&bytes);
            }
        }
        Ok(self)
    }

    /// 用 `nop` 补齐到 4 字节边界（`call0`/`j` 的目标要求）。
    pub fn align4(&mut self) -> Result<&mut Self, EncodeError> {
        while self.pc() & 3 != 0 {
            self.emit(Instr::Nop)?;
        }
        Ok(self)
    }

    /// 已发出的机器码字节。
    pub fn bytes(&self) -> &[u8] {
        &self.code
    }

    /// 回填前向标签，产出 [`Image`]。
    pub fn finish(mut self) -> Result<Image, EncodeError> {
        for fixup in &self.fixups {
            let bytes = encode(&fixup.instr, fixup.pc, &self.labels)?;
            self.code[fixup.at..fixup.at + 3].copy_from_slice(&bytes);
        }
        Ok(Image {
            origin: self.origin,
            code: self.code,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 前向标签：`bnez` 跳到后面定义的标签，偏移按**字节**算（p.17）。
    #[test]
    fn forward_label_resolves_to_byte_offset() {
        let mut a = Assembler::new(0);
        a.emit(Instr::Nop).unwrap();
        a.emit(Instr::Bnez {
            as_: 2,
            target: "end".into(),
        })
        .unwrap();
        a.emit(Instr::Nop).unwrap();
        a.label("end");
        let image = a.finish().unwrap();
        // nop @0，bnez @3：目标 9 ⇒ delta = 9 − (3+4) = +2 ⇒ imm12=2，s=2 ⇒ 0x002256
        assert_eq!(&image.code[3..6], &[0x56, 0x22, 0x00]);
        assert_eq!(image.code.len(), 9);
    }

    /// 后向标签：循环回跳，偏移为负。
    #[test]
    fn backward_label_resolves_to_negative_offset() {
        let mut a = Assembler::new(0);
        a.label("loop");
        a.emit(Instr::Nop).unwrap();
        a.emit(Instr::Bnez {
            as_: 6,
            target: "loop".into(),
        })
        .unwrap();
        let image = a.finish().unwrap();
        // bnez @3：delta = 0 − 7 = −7 ⇒ imm12=0xFF9，s=6 ⇒ 0xFF9656
        assert_eq!(&image.code[3..6], &[0x56, 0x96, 0xFF]);
    }

    /// `call0` 的目标必须 4 字节对齐（p.17 的 `PC[31:2] || 00`）。
    #[test]
    fn call_target_must_be_word_aligned() {
        let mut a = Assembler::new(0);
        let err = a
            .emit(Instr::Call0 {
                target: 0x4010_0003u32.into(),
            })
            .unwrap_err();
        assert_eq!(err.what, "call0");
        assert!(err.detail.contains("4 字节对齐"), "{}", err.detail);
    }

    /// 标签未定义时 `finish()` 报错，而不是留三个零字节（**不许假实现**）。
    #[test]
    fn undefined_label_is_an_error() {
        let mut a = Assembler::new(0);
        a.emit(Instr::J {
            target: "nowhere".into(),
        })
        .unwrap();
        let err = a.finish().unwrap_err();
        assert_eq!(err.what, "j");
        assert!(err.detail.contains("未定义"), "{}", err.detail);
    }

    /// `align4` 用 24 位 `nop` 补齐：0 → 3 → 6 → 9 → 12，最多三个 nop。
    #[test]
    fn align4_pads_with_24_bit_nops() {
        let mut a = Assembler::new(0);
        a.emit(Instr::Nop).unwrap();
        a.align4().unwrap();
        assert_eq!(a.pc(), 12);
        assert_eq!(a.bytes(), &[0xF0, 0x20, 0x00].repeat(4));
    }

    /// `j` 的**字节**偏移（RM p.366）：`delta = target − (pc + 4)`。
    ///
    /// 与 `call0` 的字偏移是两套单位：`j 0x4010_0100` 从 `0x4010_0000` 出发是
    /// `0x100 − 4 = 0xFC` 字节 ⇒ `(0xFC << 6) | 6 = 0x3F06`。
    #[test]
    fn j_uses_byte_offset() {
        let mut a = Assembler::new(0x4010_0000);
        a.emit(Instr::J {
            target: 0x4010_0100u32.into(),
        })
        .unwrap();
        let image = a.finish().unwrap();
        assert_eq!(image.code, vec![0x06, 0x3F, 0x00]);
    }

    /// `j` 的目标**不必** 4 字节对齐（字节偏移）；`call0` 才要求对齐。
    #[test]
    fn j_target_need_not_be_aligned_but_call0_does() {
        let labels = BTreeMap::new();
        assert!(
            encode(
                &Instr::J {
                    target: 0x4010_0101u32.into()
                },
                0x4010_0000,
                &labels
            )
            .is_ok()
        );
        assert!(
            encode(
                &Instr::Call0 {
                    target: 0x4010_0101u32.into()
                },
                0x4010_0000,
                &labels
            )
            .is_err()
        );
    }

    /// `encode()` 对**绝对地址**也能用（不经过标签表）。
    #[test]
    fn encode_absolute_target() {
        let labels = BTreeMap::new();
        let bytes = encode(
            &Instr::Beqz {
                as_: 2,
                target: 8u32.into(),
            },
            0,
            &labels,
        )
        .unwrap();
        assert_eq!(bytes, [0x16, 0x42, 0x00]);
    }
}
