//! 内存分配：**按大小与用途**把变量放进 DATA 或 XDATA。
//!
//! 依据（STC8H 手册）：
//!
//! * **DATA 128 B / IDATA 128 B / XDATA 8192 B**（§10.2 容量表 p.834）；
//! * 低 128 B 的直接寻址区里：`00H..1FH` 工作寄存器、`20H..2FH` 可位寻址区、
//!   `30H..7FH` 用户 RAM；复位 `SP = 07H`，堆栈**向上**长（§10.2.1 p.834-835）。
//!
//! 所以本骨架把 `00H..2FH` 留给寄存器组 / 位区 / 堆栈，用户 DATA 从 [`DATA_FIRST`]（`30H`）起，
//! 只有 **80 B**；数组/大缓冲进 XDATA（`0000H..1FFFH`，8192 B）。
//! **DATA 满了不静默丢**：自动溢出到 XDATA 并在 [`Allocation::spilled`] 里标出来；
//! 显式要求 DATA 的变量装不下就报错。

use crate::CgError;

/// 用户 DATA 的第一个可用地址（`30H`）：`00H..2FH` 留给寄存器组/位区/堆栈。
pub const DATA_FIRST: u16 = 0x30;
/// 用户 DATA 的结束（不含）：`80H`。
pub const DATA_END: u16 = 0x80;
/// 内部扩展 RAM（XDATA）起点（§10.2.3 p.836）。
pub const XDATA_FIRST: u16 = 0x0000;
/// STC8H8K64U 的 XDATA 容量（§10.2 容量表 p.834：8192 B）。
pub const XDATA_LEN: u16 = 0x2000;

/// **UART 行缓冲上限**（字节/实例）：与 C 端真机运行时同一个数 ——
/// `crates/zl-rt/runtime/zl_rt.h` 的 `#define ZL_UART_LINE_MAX 32u`（真机档
/// `zl_rt_bare.c` 的 `uart_buf[h][ZL_UART_LINE_MAX]` 行缓冲）。8051 后端按这个上限
/// 在 XDATA 里给 UART 行缓冲分配固定的 32 B（`$rxline`），超出的字节按 C 端口径
/// 计入 `rx_dropped`（饱和），见 [`crate::ir::Stmt::UartTakeLine`]。
pub const UART_LINE_MAX: u8 = 32;

/// 变量落在哪块地址空间。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    /// 内部直接寻址 RAM（`30H..7FH`，80 B 可用）。
    Data,
    /// 内部扩展 RAM（`0000H..1FFFH`，8192 B）。
    Xdata,
}

/// 一次分配的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allocation {
    /// 变量名（临时变量以 `$t` 开头）。
    pub name: String,
    /// 字节数。
    pub size: u16,
    /// 起始地址（DATA 是 8 位直接地址；XDATA 是 16 位地址）。
    pub addr: u16,
    /// 地址空间。
    pub space: Space,
    /// 是否因为 DATA 装不下而**溢出**到 XDATA（自动分配才有）。
    pub spilled: bool,
}

/// 分配计划（DATA / XDATA 两个水位）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryPlan {
    allocations: Vec<Allocation>,
    data_next: u16,
    xdata_next: u16,
}

impl MemoryPlan {
    /// 空计划（水位在各自起点；调用方应先放临时变量）。
    pub fn new() -> MemoryPlan {
        MemoryPlan {
            allocations: Vec::new(),
            data_next: DATA_FIRST,
            xdata_next: XDATA_FIRST,
        }
    }

    /// 所有分配（按分配顺序）。
    pub fn allocations(&self) -> &[Allocation] {
        &self.allocations
    }

    /// 按名字找分配。
    pub fn lookup(&self, name: &str) -> Option<&Allocation> {
        self.allocations.iter().find(|a| a.name == name)
    }

    /// 已用的 DATA 字节数。
    pub fn data_used(&self) -> u16 {
        self.data_next - DATA_FIRST
    }

    /// 已用的 XDATA 字节数。
    pub fn xdata_used(&self) -> u16 {
        self.xdata_next - XDATA_FIRST
    }

    /// 在指定空间分配 `size` 字节；显式 DATA 装不下就报错。
    pub fn alloc(&mut self, name: &str, size: u16, space: Space) -> Result<&Allocation, CgError> {
        if size == 0 {
            return Err(CgError::internal(format!("变量 `{name}` 的大小是 0")));
        }
        let (addr, spilled) = match space {
            Space::Data => {
                let end = self.data_next + size;
                if end > DATA_END {
                    return Err(CgError::out_of_memory(format!(
                        "DATA 用户区 {DATA_FIRST:02X}H..{DATA_END:02X}H 只剩 {} B，\
                         放不下 `{name}` 的 {size} B；把大缓冲显式标成 XDATA",
                        DATA_END - self.data_next
                    )));
                }
                let addr = self.data_next;
                self.data_next = end;
                (addr, false)
            }
            Space::Xdata => {
                let end = self.xdata_next + size;
                if end > XDATA_LEN {
                    return Err(CgError::out_of_memory(format!(
                        "XDATA 只有 {XDATA_LEN} B（§10.2 p.834），放不下 `{name}` 的 {size} B\
                         （已用 {} B）",
                        self.xdata_used()
                    )));
                }
                let addr = self.xdata_next;
                self.xdata_next = end;
                (addr, false)
            }
        };
        self.allocations.push(Allocation {
            name: name.to_string(),
            size,
            addr,
            space,
            spilled,
        });
        Ok(self.allocations.last().expect("刚 push 过"))
    }

    /// **自动**分配：小标量（`size <= 4` 且不是缓冲）先试 DATA，装不下就溢出到 XDATA 并标记。
    pub fn alloc_auto(
        &mut self,
        name: &str,
        size: u16,
        is_buffer: bool,
    ) -> Result<&Allocation, CgError> {
        if is_buffer || size > 4 {
            return self.alloc(name, size, Space::Xdata);
        }
        if self.data_next + size <= DATA_END {
            return self.alloc(name, size, Space::Data);
        }
        // DATA 用户区满了：溢出到 XDATA（不是静默丢），并打标。
        let end = self.xdata_next + size;
        if end > XDATA_LEN {
            return Err(CgError::out_of_memory(format!(
                "DATA 已满（{} B），XDATA 也放不下 `{name}` 的 {size} B",
                self.data_used()
            )));
        }
        let addr = self.xdata_next;
        self.xdata_next = end;
        self.allocations.push(Allocation {
            name: name.to_string(),
            size,
            addr,
            space: Space::Xdata,
            spilled: true,
        });
        Ok(self.allocations.last().expect("刚 push 过"))
    }
}
