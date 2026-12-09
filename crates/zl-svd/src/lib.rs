//! zl-svd —— 厂商 SVD → 芯片包生成器（含一致性回归）。
//!
//! 设计依据：[`docs/07-包与构建系统.md`](../../docs/07-包与构建系统.md)§4。
//!
//! 分工（与芯片包现状一致）：
//! - **生成**（本 crate）：`registers.h`（外设/寄存器映射、基址、时钟使能位）、`chip.toml` 的芯片数据、`SOURCE`
//! - **手写**（包作者）：引脚能力表（SVD 不含封装引脚）、驱动行为（`drivers.h` / `registers.c`）
//!
//! `zl svd --check` 对生成结果与原始 SVD 做一致性回归，防止"生成后手改"引入错误。

use std::collections::BTreeMap;

/// 一个寄存器位域（仅取生成时钟使能位所需的字段）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvdField {
    /// 字段名（如 `IOPAEN`）。
    pub name: String,
    /// 起始位。
    pub bit_offset: u32,
    /// 位宽。
    pub bit_width: u32,
}

/// 一个寄存器。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvdRegister {
    /// 寄存器名（如 `CR1`）。
    pub name: String,
    /// 相对基址的偏移。
    pub offset: u32,
    /// 位宽。
    pub size: u32,
    /// 位域。
    pub fields: Vec<SvdField>,
}

/// 一个外设。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvdPeripheral {
    /// 外设名（如 `GPIOA`）。
    pub name: String,
    /// 基址。
    pub base: u32,
    /// `derivedFrom`（继承寄存器布局）。
    pub derived_from: Option<String>,
    /// 寄存器（按偏移升序）。
    pub registers: Vec<SvdRegister>,
}

/// 一段内存。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvdMemory {
    /// 名字（`FLASH` / `RAM`）。
    pub name: String,
    /// 起始地址。
    pub address: u32,
    /// 大小（字节）。
    pub size: u32,
}

/// 解析后的设备。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvdDevice {
    /// 设备名。
    pub name: String,
    /// CPU 名（`CM3` → `cortex-m3`）。
    pub cpu: String,
    /// 中断优先级位数。
    pub nvic_prio_bits: u32,
    /// 内存段。
    pub memory: Vec<SvdMemory>,
    /// 外设。
    pub peripherals: Vec<SvdPeripheral>,
    /// 中断：名字 → 向量号。
    pub interrupts: BTreeMap<String, u32>,
    /// 中断号的**更正说明**（IRQ 名 → 说明）。
    ///
    /// 只在 SVD 自己写错、且**有厂商头/手册作为出处**时才出现（见 [`SVD_ERRATA`]）：
    /// `generate_interrupts_h` 把说明写进生成物，`zl svd` 同时打到 stderr —— 改过就必须看得见。
    pub irq_notes: BTreeMap<String, String>,
    /// 生成期间的**非致命**警告（内存块读不出、`derivedFrom` 父节点不存在、寄存器重名改名…）。
    ///
    /// 这些情况以前要么整包失败（`derivedFrom` / 内存块缺字段），要么静默产出编不过的
    /// C（重名成员）。现在一律"跳过该节点 + 说明为什么"，并让调用方（`zl svd`）打印出来。
    pub warnings: Vec<String>,
}

/// 解析最小 SVD 子集（标签 + 文本，不依赖 XML 库）。
///
/// 支持的标签：`device/name`、`cpu/name`、`nvicPrioBits`、`memory`、`peripheral`
/// （`name`/`baseAddress`/`derivedFrom`/`register`/`field`）、`interrupt`。
pub fn parse_svd(xml: &str) -> Result<SvdDevice, String> {
    let text = strip_comments(xml);
    let mut warnings: Vec<String> = Vec::new();
    let mut device = SvdDevice {
        name: String::new(),
        cpu: String::new(),
        nvic_prio_bits: 4,
        memory: Vec::new(),
        peripherals: Vec::new(),
        interrupts: BTreeMap::new(),
        irq_notes: BTreeMap::new(),
        warnings: Vec::new(),
    };
    // 逐段处理：<peripheral …> … </peripheral>
    for block in split_blocks(&text, "peripheral") {
        let p = parse_peripheral(&block, &mut warnings)?;
        device.peripherals.push(p);
    }
    // 内存段：三种写法都要认（详见 [`parse_memories`]）。
    device.memory = parse_memories(&text, &mut warnings);
    // 中断：CMSIS-SVD 标准是把 `<interrupt>` 放在**每个 `<peripheral>` 里**。
    //
    // 以前只认顶层 `<interrupts>` 块 —— 那是我早先手写的夹具的形状，于是拿**真厂商 SVD**
    // （STM32F103.svd，63 个外设）一试，中断数是 **0**。两种形状都认。
    for block in split_blocks(&text, "interrupts") {
        for ib in split_blocks(&block, "interrupt") {
            let name = tag_text(&ib, "name").unwrap_or_default();
            let value = parse_num(&tag_text(&ib, "value").unwrap_or_default())?;
            device.interrupts.insert(irq_name(&name), value);
        }
    }
    // 兜底：**文档级**扫一遍 `<interrupt>` —— 一份 SVD 里它可能出现在三种位置：
    // 顶层列表、`<interrupts>` 包装里、或每个 `<peripheral>` 里（CMSIS 标准）。
    // 都收集进同一个 map，重复也无害。
    for ib in split_blocks(&text, "interrupt") {
        let name = tag_text(&ib, "name").unwrap_or_default();
        let value = tag_text(&ib, "value")
            .and_then(|v| parse_num(&v).ok())
            .unwrap_or(0);
        if !name.is_empty() {
            device.interrupts.insert(irq_name(&name), value);
        }
    }
    // 外设里的 <interrupt>：逐块扫（`<peripheral>` 块内部）
    for pblock in split_blocks(&text, "peripheral") {
        for ib in split_blocks(&pblock, "interrupt") {
            let name = tag_text(&ib, "name").unwrap_or_default();
            let value = tag_text(&ib, "value")
                .and_then(|v| parse_num(&v).ok())
                .unwrap_or(0);
            if !name.is_empty() {
                device.interrupts.insert(irq_name(&name), value);
            }
        }
    }
    // device/cpu 的 name：**设备名**优先（`<device><name>STM32F103</name>`），
    // 抓不到再退回第一个 `<name>`。以前直接取第一个 `<name>`，而真 SVD 的
    // `<cpu><name>CM3</name>` 在前 —— 于是 SOURCE 里写成了"芯片：CM3"（错的是芯片名）。
    // 设备名 = **`</cpu>` 之后**的第一个 `<name>`：SVD 里 `<cpu><name>CM3</name>` 在设备名之前，
    // 直接取第一个 `<name>` 会写成"芯片：CM3"（CPU 名当芯片名）。
    // 两种排布都要认：设备名可能写在 `<cpu>` **之前**（CMSIS 常见）也可能在**之后**（ST 的文件）。
    // 所以先**排除 `<cpu>` 段**，再取第一个 `<name>` —— 只按"</cpu> 之后"取，
    // 遇到设备名在前的夹具就会抓到外设名（实测抓到 `FLASH`）。
    let cpu_block = section(&text, "cpu").unwrap_or_default();
    let outside_cpu = if cpu_block.is_empty() {
        text.clone()
    } else {
        text.replacen(&cpu_block, "", 1)
    };
    device.name = tag_text(&outside_cpu, "name")
        .filter(|n| !n.is_empty())
        .or_else(|| first_tag_text(&text, "name"))
        .unwrap_or_default();
    device.cpu = section(&text, "cpu")
        .and_then(|c| tag_text(&c, "name"))
        .unwrap_or_default();
    if let Some(n) = section(&text, "cpu")
        .and_then(|c| tag_text(&c, "nvicPrioBits"))
        .and_then(|v| v.parse::<u32>().ok())
    {
        device.nvic_prio_bits = n;
    }
    // SVD 自己写错的中断号：**逐条、带出处**地更正（见 [`SVD_ERRATA`]）。
    // 必须放在设备名解析之后：erratum 是按设备名登记的。
    for err in SVD_ERRATA {
        if !device.name.eq_ignore_ascii_case(err.device) {
            continue;
        }
        let Some(old) = device.interrupts.get(err.irq).copied() else {
            continue;
        };
        if old == err.value {
            continue;
        }
        device.interrupts.insert(err.irq.to_string(), err.value);
        let note = format!(
            "SVD 的 <value>={old} 与厂商头冲突，按 {} 更正为 {}",
            err.source, err.value
        );
        device.irq_notes.insert(err.irq.to_string(), note.clone());
        warnings.push(format!(
            "中断号 {}：{note}（不改就会落到 0 号输入；`interrupts.h` 里已写注释）",
            err.irq
        ));
    }
    device.warnings = warnings;
    if device.peripherals.is_empty() {
        return Err("SVD 里没有 <peripheral>".to_string());
    }
    Ok(device)
}

/// SVD 里**已知的厂商数据错误**：中断号 `<value>` 与厂商头/手册冲突时，按厂商文档值更正。
///
/// 为什么要这张表：`<interrupt><value>` 是厂商 SVD 自己的数据，正常情况下生成器必须
/// **原样照抄**（"不编造硬件事实"）。但语料里确实有 SVD 抄错的一格，而且不是我们
/// 能靠规则推出来的（见下面 GD32VF103 那条：同一份文件里别的中断号都加了 CLIC 偏移，
/// 只有 WWDGT 留着 Arm 的 0 —— "全部加偏移"这种猜测会把它算成 19，可也会把
/// GD32F103（Arm，WWDGT_IRQn **确实是 0**）算错）。所以这里**不做猜测式修正**：
/// 只接受**逐条登记、带厂商文档出处**的更正，命中就改并打警告 + 在 `interrupts.h`
/// 留注释；没有出处的冲突一律保持 SVD 原值。
pub struct SvdErratum {
    /// SVD 的设备名（`<device><name>`）。
    pub device: &'static str,
    /// 更正后的中断名（已归一化，不带 `_IRQn`）。
    pub irq: &'static str,
    /// 厂商文档给出的中断号。
    pub value: u32,
    /// 出处（厂商文档 + 行号/符号名；必须能复核）。
    pub source: &'static str,
}

/// 逐条登记的 SVD 勘误表（每条都必须带出处）。
pub const SVD_ERRATA: &[SvdErratum] = &[SvdErratum {
    // 实测：`packages/chip/gigadevice/gd32vf103cbt6/vendor/GD32VF103.svd:38034-38037`
    //   <interrupt><name>WWDGT</name><value>0</value></interrupt>
    // 而厂商头（riscv-mcu/GD32VF103_Firmware_Library 的 gd32vf103.h:106）写的是 19，
    // 同一份 SVD 的邻居也全是 CLIC 号（RTC=22、FMC=23、RCU=24、EXTI0=25、TIMER0_UP=44），
    // 只有 WWDGT 还是 Arm 的 0 —— 抄漏了偏移（不是"向量表下标"）。
    device: "GD32VF103",
    irq: "WWDGT",
    value: 19,
    source: "厂商 gd32vf103.h 的 IRQn_Type（WWDGT_IRQn = 19，riscv-mcu/GD32VF103_Firmware_Library）",
}];

/// 内存段解析：**三种写法都认**（同一个语料里同时在用）。
///
/// * ① 子元素式（CMSIS-SVD 经典）：`<memory><name/><address/><size/></memory>`
/// * ② TI 的变体：`<memory><name/><baseAddress/><addressBlock><size/></addressBlock></memory>`
///   （实测 `data/TexasInstruments/*.svd` 的 52 份全是这一种）
/// * ③ CMSIS-SVD 1.3 的**属性式**：`<memory name="…" start="…" size="…" />`
///   （实测 `data/AlifSemi/*.svd` 的 25 份全是这一种）
///
/// 读不出地址或大小时**跳过该块并警告**：以前 `parse_num("")` 直接返回
/// `非法数字：`，那 52 个 TI 包是整包生成失败 —— 一块内存读不出不该让整颗芯片消失；
/// 但也不能静默跳过，所以进 `warnings`（`zl svd` 打到 stderr，生成物里也留注释）。
fn parse_memories(text: &str, warnings: &mut Vec<String>) -> Vec<SvdMemory> {
    let mut out: Vec<SvdMemory> = Vec::new();
    // ① / ②：子元素式（`split_blocks` 已跳过自闭合标签，两种形态不会重复）
    for block in split_blocks(text, "memory") {
        let name = tag_text(&block, "name").unwrap_or_default();
        // 地址：老写法 `<address>`、TI 的 `<baseAddress>`、1.3 子元素 `<start>` 都认
        let address = tag_text(&block, "address")
            .or_else(|| tag_text(&block, "baseAddress"))
            .or_else(|| tag_text(&block, "start"));
        // 大小：`<size>` 直接在块里，或在 `<addressBlock><size>` 里（TI）
        let size = tag_text(&block, "size")
            .or_else(|| section(&block, "addressBlock").and_then(|b| tag_text(&b, "size")));
        push_memory(
            &mut out,
            &name,
            address.as_deref(),
            size.as_deref(),
            warnings,
        );
    }
    // ③：属性式。`<memories>` / `<memoryMap>` 这类前缀不算 —— 要求 `<memory` 后面是空白 / `/` / `>`
    for (i, _) in text.match_indices("<memory") {
        let rest = &text[i + "<memory".len()..];
        let Some(first) = rest.chars().next() else {
            continue;
        };
        if !(first.is_whitespace() || first == '/' || first == '>') {
            continue;
        }
        let Some(gt) = rest.find('>') else { continue };
        let head = &rest[..gt];
        if !head.trim_end().ends_with('/') {
            continue; // 子元素式已在上面处理
        }
        let name = attr_value(head, "name").unwrap_or_default();
        let address = attr_value(head, "start")
            .or_else(|| attr_value(head, "address"))
            .or_else(|| attr_value(head, "baseAddress"));
        let size = attr_value(head, "size");
        push_memory(
            &mut out,
            &name,
            address.as_deref(),
            size.as_deref(),
            warnings,
        );
    }
    out
}

/// 把一块内存收进 `out`；读不出地址/大小时只警告、不产出（不猜）。
fn push_memory(
    out: &mut Vec<SvdMemory>,
    name: &str,
    address: Option<&str>,
    size: Option<&str>,
    warnings: &mut Vec<String>,
) {
    let label = if name.is_empty() { "<无 name>" } else { name };
    let Some(address_raw) = address else {
        warnings.push(format!(
            "内存块 {label} 没有地址（<address>/<baseAddress>/start 全缺），已跳过（不猜地址）"
        ));
        return;
    };
    let address = match parse_num(address_raw) {
        Ok(v) => v,
        Err(e) => {
            warnings.push(format!(
                "内存块 {label} 的地址读不出（{e}），已跳过（不猜地址）"
            ));
            return;
        }
    };
    let Some(size_raw) = size else {
        warnings.push(format!(
            "内存块 {label} 没有大小（<size>/<addressBlock><size> 全缺），已跳过（不猜大小）"
        ));
        return;
    };
    let size = match parse_num(size_raw) {
        Ok(v) => v,
        Err(e) => {
            warnings.push(format!(
                "内存块 {label} 的大小读不出（{e}），已跳过（不猜大小）"
            ));
            return;
        }
    };
    out.push(SvdMemory {
        name: name.to_string(),
        address,
        size,
    });
}

/// 中断名归一化：厂商 SVD 写 `EXTI0_IRQn` / `EXTI0_IRQHandler`，语言里写 `interrupt EXTI0`。
///
/// 归一化在这里做一次，别处（`interrupts.h`、`zl flash`、HIR 校验）就都用同一个名字。
fn irq_name(raw: &str) -> String {
    raw.trim()
        .trim_end_matches("_IRQn")
        .trim_end_matches("_IRQHandler")
        .to_string()
}

/// `registers.h` 里的一个结构体成员。
///
/// 为什么要区分"别名"：同一个地址在厂商 SVD 里可能有多份视图（`CCMR1_Output` /
/// `CCMR1_Input`），它们必须共用同一个偏移 —— 出成两个成员会让后面所有寄存器偏移错位。
enum Member {
    /// 一个名字（普通寄存器，或按字数补齐的保留数组 `RESERVED_58[12]`）。
    One(String),
    /// 同一偏移上的多个名字（生成匿名 union）。
    Alias(Vec<String>),
}

/// 端口字母 → 引脚描述符里的端口号。
///
/// **必须与编译器同一规则**（`crates/zl/src/main.rs` 的 `pin_maps`）：`A→0、B→1、C→2…`。
/// 生成物里的 `ZL_PORT_*` 是芯片包驱动取寄存器的依据，两边不一致就会写到别的端口。
/// 不认识的字母给 `0xFF`（与编译器一致：表示"没有这个引脚"）。
pub fn port_index(letter: char) -> u8 {
    let c = letter.to_ascii_uppercase();
    if c.is_ascii_uppercase() {
        (c as u8) - b'A'
    } else {
        0xFF
    }
}

/// 由外设基址生成 C 宏名后缀（`GPIOA` → `ZL_GPIOA`）。
fn base_macro(name: &str) -> String {
    format!("ZL_{name}")
}

/// 生成 `registers.h`（寄存器映射；勿手改）。
///
/// 结构体按**偏移升序**排字段，中间的空隙用 `RESERVED` 补齐（与真实寄存器布局一致）。
pub fn generate_registers_h(device: &SvdDevice) -> Result<String, String> {
    generate_registers_h_report(device).map(|(h, _)| h)
}

/// 同 [`generate_registers_h`]，但把生成期间的**非致命警告**一并返回（`zl svd` 打到 stderr）。
///
/// 生成物里也会留一份同样的警告注释：换个人只看包、不看终端，也能知道"哪个外设被跳过了、为什么"。
pub fn generate_registers_h_report(device: &SvdDevice) -> Result<(String, Vec<String>), String> {
    let mut warnings: Vec<String> = Vec::new();
    // derivedFrom 先解析出寄存器布局。
    //
    // **父节点不存在时跳过该外设 + 警告**，不再让整包生成失败：实测
    // `raspberrypi/rp2040` 的 `UART1_IRQ` 写了 `derivedFrom="UART"`，而文件里根本没有
    // 这个外设 —— 以前 `ok_or_else` 直接返回错误，整颗芯片一个包都生成不出来。
    // 少一个外设的宏比整颗芯片没有包好得多；但"少了"必须说出来。
    // 同理：父节点在文件里、但它自己的布局还没解析出来（链式 derivedFrom 指到空布局）时也跳过。
    let mut layout: BTreeMap<String, Vec<SvdRegister>> = BTreeMap::new();
    for p in &device.peripherals {
        if let Some(src) = &p.derived_from {
            let Some(base) = device.peripherals.iter().find(|q| &q.name == src) else {
                warnings.push(format!(
                    "外设 {} 的 derivedFrom 指向 `{src}`，但 SVD 里没有这个外设 —— 已跳过该外设（不出寄存器/基址宏）",
                    p.name
                ));
                continue;
            };
            let regs = if base.registers.is_empty() {
                match layout.get(src) {
                    Some(regs) => regs.clone(),
                    None => {
                        warnings.push(format!(
                            "外设 {} 的 derivedFrom 父节点 `{src}` 的布局未知（父节点也要 derivedFrom 且尚未解析）—— 已跳过该外设",
                            p.name
                        ));
                        continue;
                    }
                }
            } else {
                base.registers.clone()
            };
            layout.insert(p.name.clone(), regs);
        } else {
            layout.insert(p.name.clone(), p.registers.clone());
        }
    }

    let mut out = String::new();
    out.push_str("/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */\n");
    out.push_str(&format!(
        "/* 来源：{}（CPU {}，优先级位宽 {}） */\n",
        device.name, device.cpu, device.nvic_prio_bits
    ));
    // 警告写进生成物（中断号的更正属于 `interrupts.h`，这里不重复）
    let shown: Vec<&String> = device
        .warnings
        .iter()
        .chain(warnings.iter())
        .filter(|w| !w.starts_with("中断号 "))
        .collect();
    if !shown.is_empty() {
        out.push_str("/* 生成器警告（非致命；这些内容在生成物里是**缺**的，不许当成没发生）：\n");
        for w in shown {
            out.push_str(&format!("   - {w}\n"));
        }
        out.push_str("*/\n");
    }
    out.push_str(
        "#ifndef ZL_CHIP_REGISTERS_H\n#define ZL_CHIP_REGISTERS_H\n\n#include <stdint.h>\n\n",
    );

    // 每种布局一个结构体（同名布局复用）
    let mut emitted: BTreeMap<String, String> = BTreeMap::new();
    for p in &device.peripherals {
        let Some(regs) = layout.get(&p.name) else {
            continue; // derivedFrom 缺父节点：上面已警告，跳过
        };
        if regs.is_empty() {
            continue;
        }
        // 布局签名 = 寄存器名与偏移序列
        let sig = regs
            .iter()
            .map(|r| format!("{}@{}", r.name, r.offset))
            .collect::<Vec<_>>()
            .join(",");
        let ty = if let Some(t) = emitted.get(&sig) {
            t.clone()
        } else {
            let ty = format!("zl_{}_t", p.name.to_ascii_lowercase());
            let mut cursor = 0u32;
            // 结构体成员：普通寄存器一个名字；**同偏移的别名寄存器**合成一个匿名 union；
            // 空隙出保留数组。三者都为了同一件事 —— C 结构体里的偏移要与 SVD 一模一样。
            let mut members: Vec<Member> = Vec::new();
            let mut last_offset: Option<u32> = None;
            let mut skipped: Vec<String> = Vec::new();
            for r in regs {
                if r.size != 32 {
                    // **非 32 位寄存器不进结构体**：本生成器只出 `volatile uint32_t` 成员，
                    // 把 8/16 位寄存器当 32 位成员会让它后面所有成员的偏移全错
                    //（实测 CH32V003 的 PFIC.STK_CTLR 因此落到 0x1C4，而 SVD 说是 0x1000）。
                    // 它们的地址范围由**下一个 32 位寄存器之前的空隙**覆盖成保留字段，
                    // 并在生成物里列出来（不静默丢信息：要用就得按字节/半字访问）。
                    skipped.push(format!("{}@0x{:X}({} 位)", r.name, r.offset, r.size));
                    continue;
                }
                // **别名寄存器**：厂商 SVD 里同一个地址常有多份"视图"
                //（ST 的 `CCMR1_Output` / `CCMR1_Input` 都在 0x18；CAN / OTG / DMA 也有）。
                // 当成新成员会让它后面**所有**寄存器偏移 +4（实测被偏移断言当场抓住）。
                // 两份名字都要能用，所以合成匿名 union（C11，构建用 `-std=gnu11`）。
                if Some(r.offset) == last_offset {
                    match members.last_mut() {
                        Some(Member::Alias(v)) => {
                            // **重名去重**：厂商 SVD 里同一个名字在同一个偏移上可以出现多次
                            //（ST 的 OTG_FS：`INT`×4、`TSIZ`×4、`TXFSTS`×2，都是同地址的重复定义）。
                            // 原样放进去会生成 `union { volatile uint32_t INT; volatile uint32_t INT; … }`
                            // —— C 直接报 `duplicate member`，整个 `registers.h` 编不过（实测 F401/F407/
                            // F411/H743 四份 ST SVD 上各踩到 1..2 个这样的结构体）。
                            if !v.iter().any(|n| n == &r.name) {
                                v.push(r.name.clone());
                            }
                        }
                        Some(last @ Member::One(_)) => {
                            let Member::One(first) =
                                std::mem::replace(last, Member::Alias(Vec::new()))
                            else {
                                unreachable!()
                            };
                            if first == r.name {
                                // 同名同偏移 = 厂商写了两遍，保持单成员（不是别名）
                                *last = Member::One(first);
                            } else {
                                *last = Member::Alias(vec![first, r.name.clone()]);
                            }
                        }
                        None => members.push(Member::Alias(vec![r.name.clone()])),
                    }
                    continue;
                }
                if r.offset > cursor {
                    let gap = (r.offset - cursor) / 4;
                    // 名字**按偏移**取，不能只用空隙字数：真厂商 SVD 里同一结构体常有
                    // 多处相同大小的空隙（例如两个 1 字空隙），用字数命名会撞成两个
                    // `RESERVED1` → 生成的 C 直接编不过（`duplicate member`）。
                    //
                    // **空隙必须按字节数补足**：一个空隙可能跨很多字（`ABP_CTRL.DATE` 之后
                    // 有 202 个字）。以前只补一个 `RESERVED_x` 字段 —— 模型里的游标走对了、
                    // C 结构体里却只占 4 字节，于是**空隙之后的所有成员地址都偏**。
                    // 现在按 `gap` 出数组：`volatile uint32_t RESERVED_58[12];`。
                    members.push(Member::One(if gap == 1 {
                        format!("RESERVED_{:X}", cursor)
                    } else {
                        format!("RESERVED_{:X}[{gap}]", cursor)
                    }));
                    cursor += gap * 4;
                }
                members.push(Member::One(r.name.clone()));
                last_offset = Some(r.offset);
                cursor += 4;
            }
            // 全是被跳过的非 32 位寄存器时，仍要给一个合法的 C 成员：
            // 空结构体不是标准 C（`typedef struct {} X;` 只是 GNU 扩展）。
            if members.is_empty() {
                members.push(Member::One("RESERVED_0".to_string()));
            }
            out.push_str("typedef struct {\n");
            for m in &members {
                match m {
                    Member::One(name) => {
                        out.push_str(&format!("  volatile uint32_t {name};\n"));
                    }
                    Member::Alias(names) => {
                        out.push_str("  union {\n");
                        for n in names {
                            out.push_str(&format!("    volatile uint32_t {n};\n"));
                        }
                        out.push_str("  };\n");
                    }
                }
            }
            out.push_str(&format!("}} {ty};\n\n"));
            if !skipped.is_empty() {
                // 生成的 C 编得过、但少了这些寄存器 —— 说出来，别让人以为"生成成功"等于"全都在"
                out.push_str(&format!(
                    "/* {}：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：\n   {}\n */\n",
                    p.name,
                    skipped.join("、")
                ));
            }
            emitted.insert(sig, ty.clone());
            ty
        };
        out.push_str(&format!(
            "#define {} (({ty} *)0x{:08X}u)\n",
            base_macro(&p.name),
            p.base
        ));
    }

    // 时钟使能位：从（复位与）时钟单元的使能寄存器字段生成。
    //
    // 以前只认外设名 `RCC` 与 `APB2ENR` / `APB1ENR` / `AHBENR` 三个寄存器名 ——
    // 拿 STM32F401（`AHB1ENR`）、STM32H743（`AHB4ENR`）、STM32G070（`IOPENR` / `APBENR1`）
    // 生成时**一个 GPIO 时钟位都没有**；GigaDevice 的时钟单元叫 **RCU**、使能寄存器叫
    // `APB2EN`（字段 `PAEN`），同样一个位都出不来。于是芯片包的 `drivers.c` 想使能端口时钟
    // 就只能把位号手抄进 C（本轮实测踩到）。改成按**模式**认：
    //   * 时钟单元：外设名 `RCC` 或 `RCU`（厂商叫法不同，宏前缀跟着走：`ZL_RCC_` / `ZL_RCU_`）
    //   * 使能寄存器：名字里含 `ENR`（`AHB1ENR`），或名字以 `EN` 结尾（GD32 的 `APB2EN`）
    //   * 宏前缀 = 寄存器名去掉结尾的 `R`；`APBENR1` 这种后面带数字的原样保留
    if let Some(unit) = device
        .peripherals
        .iter()
        .find(|p| p.name == "RCC" || p.name == "RCU")
    {
        out.push('\n');
        for reg in &unit.registers {
            let Some(prefix) = clock_enable_prefix(&unit.name, &reg.name) else {
                continue;
            };
            for f in &reg.fields {
                // `IOPAEN` → `IOPA`；`USART1EN` → `USART1`；GD32 的 `PAEN` → `PA`
                let short = f.name.strip_suffix("EN").unwrap_or(&f.name).to_string();
                out.push_str(&format!(
                    "#define {prefix}{short} (1u << {})\n",
                    f.bit_offset
                ));
            }
        }
    }

    // 端口编号（引脚描述符用）：由 GPIOx 外设名推导。
    //
    // **编号必须与编译器一致**：`zl build` 把端口字母按 `A→0、B→1、C→2…`（字母序）编成
    // 引脚描述符里的数字（`crates/zl/src/main.rs` 的 pin_maps）。以前这里用**枚举序号**，
    // 于是"端口不连续"的芯片全错：CH32V003 只有 GPIOA/GPIOC/GPIOD，生成出
    // `ZL_PORT_A 0 / ZL_PORT_C 1 / ZL_PORT_D 2`，而编译器为 `port = "C"` 发出的却是 2 ——
    // 芯片包的 GPIO 驱动按自己的编号取寄存器，就会**写到别的端口上**（编得过、上板错）。
    let mut gpios: Vec<char> = device
        .peripherals
        .iter()
        .filter(|p| p.name.starts_with("GPIO") && p.name.len() == 5)
        .filter_map(|p| p.name.chars().nth(4))
        .filter(|c| c.is_ascii_uppercase())
        .collect();
    gpios.sort_unstable();
    gpios.dedup();
    if !gpios.is_empty() {
        out.push('\n');
        for g in &gpios {
            out.push_str(&format!(
                "#define ZL_PORT_{g} {}u /* 与编译器的字母序编号一致 */\n",
                port_index(*g)
            ));
        }
    }

    out.push_str("\n#endif /* ZL_CHIP_REGISTERS_H */\n");
    Ok((out, warnings))
}

/// 从已有 `SOURCE` 里读回许可证（`--check` 无需重复传 `--license`）。
pub fn license_of_source(source: &str) -> Option<String> {
    source
        .lines()
        .find_map(|l| l.strip_prefix("许可证：").map(|s| s.trim().to_string()))
}

/// 生成 `interrupts.h`：中断名与向量号、向量表规模。
///
/// 这是**中断号的单一来源**：startup 的向量表用 `[16 + ZL_IRQ_*] = …` 指定初始化，
/// 改中断号只改 SVD 后重新生成，不再有"手写向量表和芯片手册不一致"的可能。
pub fn generate_interrupts_h(device: &SvdDevice) -> String {
    let mut out = String::new();
    out.push_str("/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */\n");
    out.push_str(&format!(
        "/* 来源：{}（{} 条中断） */\n",
        device.name,
        device.interrupts.len()
    ));
    out.push_str("#ifndef ZL_CHIP_INTERRUPTS_H\n#define ZL_CHIP_INTERRUPTS_H\n\n");
    if !device.irq_notes.is_empty() {
        out.push_str("/* 生成器警告（非致命；SVD 自己写错、按厂商文档更正 —— 出处见注释）：\n");
        for (irq, note) in &device.irq_notes {
            out.push_str(&format!("   - {irq}：{note}\n"));
        }
        out.push_str("*/\n");
    }
    out.push_str("/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */\n");
    let mut max = 0u32;
    for (name, value) in &device.interrupts {
        // `EXTI0_IRQn` → `ZL_IRQ_EXTI0`
        let short = name.strip_suffix("_IRQn").unwrap_or(name);
        if let Some(note) = device.irq_notes.get(name) {
            // 紧挨着宏写一行：只看生成物的人也知道这一号不是 SVD 原值
            out.push_str(&format!("/* {name}：{note} */\n"));
        }
        out.push_str(&format!("#define ZL_IRQ_{short} {value}\n"));
        max = max.max(*value);
    }
    out.push_str("\n/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */\n");
    out.push_str(&format!("#define ZL_IRQ_MAX {max}\n"));
    out.push_str(&format!("#define ZL_VECTOR_COUNT {}\n", 16 + max + 1));
    out.push_str("\n#endif /* ZL_CHIP_INTERRUPTS_H */\n");
    out
}

/// 生成 `SOURCE`（来源与许可证）。
/// `SOURCE` 由生成器写的**前四行**（芯片 / 来源 / 许可证 / 生成）。
fn source_head(device: &SvdDevice, svd_file: &str, license: &str) -> String {
    format!(
        "芯片：{}（CPU {}，优先级位宽 {}）\n\
         来源：{}\n\
         许可证：{}\n\
         生成：zl svd（寄存器映射为生成物；引脚能力表与驱动实现为手写）\n",
        device.name, device.cpu, device.nvic_prio_bits, svd_file, license
    )
}

/// 生成 `SOURCE`：**前四行是生成物，之后的正文原样保留**（与 `chip.toml` 的 `[pin.*]` 同一个规矩）。
///
/// 为什么要保留正文：`spec/packages.md` §5 要求 SOURCE 写清来源与许可证，而"哪些事实
/// **没有**来源（未核实）"也属于来源说明 —— 那是人写出来的、且必须能长期维护的内容
///（CH32V003 的 `STCLK` 取向、PFIC 使能、Flash 基址都在那里）。以前 `generate_source`
/// 只产出那四行，于是**手写正文一进 `zl svd --check` 就报"与 SVD 不一致"**，
/// 等于逼着人把来源说明挪出 SOURCE 或干脆不把该包纳入门禁。
pub fn generate_source(
    device: &SvdDevice,
    svd_file: &str,
    license: &str,
    existing: Option<&str>,
) -> String {
    let head = source_head(device, svd_file, license);
    let Some(old) = existing else {
        return head;
    };
    let body = old
        .lines()
        .skip(4) // 生成器的四行
        .collect::<Vec<_>>()
        .join("\n");
    let body = body.trim_end_matches(['\n', ' ', '\t']);
    if body.trim().is_empty() {
        head
    } else {
        format!("{head}{body}\n")
    }
}

/// `[chip] has_*` 三条机器事实：**从指令集包来**（`[chip] target` 指向的那个包）。
///
/// zl-svd 不认识包，所以由调用方（`zl svd` 命令）解析后传进来 —— 事实只有一处
///（`spec/packages.md` §4.2 的 `target.toml`），这里不再自己推断一遍。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MachineFlags {
    /// 有 Thumb-2（Arm 概念；非 Arm 核为 false）。
    pub thumb2: bool,
    /// 有硬件除法。
    pub hw_divide: bool,
    /// 有位带（bit-band）：只有 ARMv7-M（M3/M4/M7）有。
    pub bitband: bool,
    /// 有 FPU：来自**指令集包**的 `fpu` 项（`cortex-m4f`/`cortex-m7`/`cortex-m33`/`cortex-m55` 有）。
    ///
    /// 以前这里写死 `has_fpu = false` —— 对 STM32F103（M3，确实没有）碰巧是对的，
    /// 对 F401CC / F407VG / G431CB / H743VI（都带 FPU）就是**错的芯片事实**。
    pub fpu: bool,
}

impl Default for MachineFlags {
    fn default() -> Self {
        // 缺省按"Arm 主流核"（历史行为：生成器以前写死 true/true/true）
        MachineFlags {
            thumb2: true,
            hw_divide: true,
            bitband: true,
            fpu: false,
        }
    }
}

/// 时钟使能寄存器的宏前缀（`None` = 这不是使能寄存器）。
///
/// * `APB2ENR` → `ZL_RCC_APB2EN_`（老行为，必须保持）
/// * `AHB1ENR` → `ZL_RCC_AHB1EN_`
/// * `IOPENR` → `ZL_RCC_IOPEN_`
/// * `APBENR1` → `ZL_RCC_APBENR1_`（后面带数字时**不**去掉 `R`，否则 `APBEN1` 会与
///   `APB1EN` 混淆）
pub fn clock_enable_prefix(unit: &str, name: &str) -> Option<String> {
    let (head, tail) = if let Some(idx) = name.find("ENR") {
        let head = &name[..idx + 3];
        let tail = &name[idx + 3..];
        if !tail.is_empty() && !tail.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        // 后面还带数字（`APBENR1`）时**不**去掉 `R`，免得 `APBEN` + `1` 与 `APB1EN` 撞名
        let head = if tail.is_empty() {
            head.strip_suffix('R').unwrap_or(head)
        } else {
            head
        };
        (head, tail)
    } else if name.ends_with("EN") {
        // GD32 的时钟使能寄存器就叫 `APB2EN` / `APB1EN` / `AHBEN`：寄存器名本身就是前缀
        (name, "")
    } else {
        return None;
    };
    Some(format!("ZL_{unit}_{head}{tail}_"))
}

/// 由 `-mcpu` 取值判断有没有位带（ARMv7-M 有；ARMv6-M / ARMv8-M / 非 Arm 没有）。
pub fn cpu_has_bitband(cpu: &str) -> bool {
    matches!(
        cpu.trim().to_ascii_lowercase().as_str(),
        "cortex-m3" | "cortex-m4" | "cortex-m7"
    )
}

/// 由 SVD 的 CPU 名推断**默认目标三元组**（写进 `chip.toml` 的 `[chip] target`）。
///
/// 为什么需要：`[chip] target` 是"这颗芯片用哪个核心"的**唯一声明**，构建期就靠它选指令集包。
/// 以前生成时写死 `thumbv7m-none-eabi` —— 拿 ESP32-C3（`RV32IMC`）的 SVD 生成，
/// 配置文件里就写了 Arm 的 triple：芯片名、CPU 都对，只有 target 是错的，
/// 而它恰恰是最要紧的那个字段。可用 `--target` 显式覆盖。
pub fn default_target_for_cpu(cpu: &str) -> Option<&'static str> {
    match cpu.to_ascii_uppercase().as_str() {
        "CM0" | "CM0+" | "CM0PLUS" => Some("thumbv6m-none-eabi"),
        "CM3" => Some("thumbv7m-none-eabi"),
        "CM4" | "CM7" => Some("thumbv7em-none-eabi"),
        "CM23" => Some("thumbv8m.base-none-eabi"),
        "CM33" | "CM35P" => Some("thumbv8m.main-none-eabi"),
        "CM55" | "CM85" => Some("thumbv8m.main-none-eabi"),
        // RISC-V：ESP32-C3 / CH32V003 这类
        c if c.starts_with("RV32") => Some("riscv32-unknown-none-elf"),
        c if c.starts_with("RV64") => Some("riscv64-unknown-none-elf"),
        // **推不出来就不猜**：WCH 的 SVD 没有可用的 `<cpu>`，以前这里退回 Arm 默认,
        // 于是 CH32V003（RISC-V）生成的配置里写着 thumbv7m —— 静默的错配置。
        _ => None,
    }
}

/// 从内存段里挑 `flash_*` / `ram_*` 的来源：名字**含**关键字的第一块。
///
/// 唯一的排除项是 **`BACKUP`**：备份域 SRAM 只有几 KB，把它当主 RAM 会让链接脚本
/// 把栈/数据放到备份域去（实测 AlifSemi 的属性式内存块里 `Backup_SRAM` 排第一，
/// `start=0x4902C000 size=0x1000`；真正的 SRAM0 是 `0x02000000 / 0x400000`）。
/// 这是**选择规则**，不是改数值：值仍然逐字节来自 SVD。
///
/// 名字里**没有** `FLASH`/`RAM` 的块不会被冒充（例如 AlifSemi 的代码存储叫 `MRAM`）：
/// 宁可让 `flash_*` 缺、点名缺，也不猜"MRAM 就是 flash"。
fn pick_memory<'a>(memory: &'a [SvdMemory], needle: &str) -> Option<&'a SvdMemory> {
    memory.iter().find(|m| {
        let backup = needle == "RAM" && m.name.to_ascii_uppercase().contains("BACKUP");
        m.name.contains(needle) && !backup
    })
}

/// 生成 `chip.toml`：`[chip]` 段来自 SVD，`[pin.*]` / `[clock]` 等手写段**原样保留**。
pub fn generate_chip_toml(
    device: &SvdDevice,
    existing: Option<&str>,
    package: &str,
    target: &str,
    flags: MachineFlags,
) -> String {
    let flash = pick_memory(&device.memory, "FLASH");
    let ram = pick_memory(&device.memory, "RAM");
    // `[chip] cpu`：SVD 的 CPU 名（CM3 / CM4 / RV32IMC…）→ 我们习惯的写法
    let cpu = match device.cpu.to_ascii_uppercase().as_str() {
        "CM0" => "cortex-m0".to_string(),
        "CM0+" | "CM0PLUS" => "cortex-m0plus".to_string(),
        "CM3" => "cortex-m3".to_string(),
        "CM4" => "cortex-m4".to_string(),
        "CM7" => "cortex-m7".to_string(),
        "CM23" => "cortex-m23".to_string(),
        "CM33" => "cortex-m33".to_string(),
        "CM55" => "cortex-m55".to_string(),
        other => other.to_ascii_lowercase(),
    };
    let mut out = String::new();
    out.push_str("# 由 `zl svd` 生成的芯片数据（`[pin.*]` / `[clock]` 等手写段会被保留）\n\n");
    out.push_str("[chip]\n");
    out.push_str(&format!("name = \"{package}\"\n"));
    out.push_str(&format!("target = \"{target}\"\n"));
    out.push_str(&format!("cpu = \"{cpu}\"\n"));
    if let Some(f) = flash {
        out.push_str(&format!("flash_origin = 0x{:08X}\n", f.address));
        out.push_str(&format!("flash_len = {}\n", f.size));
    }
    if let Some(r) = ram {
        out.push_str(&format!("ram_origin = 0x{:08X}\n", r.address));
        out.push_str(&format!("ram_len = {}\n", r.size));
    }
    // 三条机器事实**从指令集包来**（调用方传入），不再写死 true：
    // 以前无条件写 `has_thumb2 = true / has_hw_divide = true / has_bitband = true`，
    // 拿 CH32V003（RV32EC，没有 M 扩展、也没有 Thumb/位带这些 Arm 概念）的 SVD 生成时，
    // 这三行全是错的 —— 而包作者手写的正确值又会被生成物覆盖（生成键优先）。
    // `has_fpu` 同理：它由指令集包的 `fpu` 项决定（`cortex-m4f` 有、`cortex-m4` 没有）。
    out.push_str(&format!(
        "has_thumb2 = {}\nhas_hw_divide = {}\nhas_fpu = {}\nhas_bitband = {}\n",
        flags.thumb2, flags.hw_divide, flags.fpu, flags.bitband
    ));
    // `image`（镜像种类，`spec/packages.md` §4.5）**由包作者手写**：SVD 推不出来，
    // 它的值走下面的"保留手写键"那条路。**生成器不为它写任何注释** ——
    // 手写的注释位置会被"生成物 → 手写键 → 手写段"的拼接顺序挪走，
    // 于是 `--check` 永远对不上（实测踩到）；说明放在规范里，不放在生成物里。
    // `[chip]` 里**手写**的键要保留：SVD 不含主频/最高主频（那是数据手册与时钟树的结论）。
    //
    // 内存键是**有条件**的生成键：只有 SVD 真的给了 FLASH/RAM 区块时才算"生成物"。
    // 以前无条件把它们列成生成键 —— 拿真厂商 SVD（没有可用的 FLASH/RAM 区块）一试，
    // `flash_len` / `ram_len` 就被**静默删掉**了，而链接脚本正是按这些事实生成的：
    // 掉了就退回默认 STM32F103C8 布局，等于对着一块别的板子静默用错地址。
    let mut generated_keys: Vec<&str> = vec![
        "name",
        "target",
        "cpu",
        "has_thumb2",
        "has_hw_divide",
        "has_fpu",
        // `has_bitband` 也是**生成键**（来自指令集包的事实：RISC-V 没有位带）。
        // 以前它在保留循环里被特殊跳过 —— 那是"两个地方各写一遍同一个判断"，
        // 现在只在这里列一次。
        "has_bitband",
    ];
    if flash.is_some() {
        generated_keys.extend(["flash_origin", "flash_len"]);
    }
    if ram.is_some() {
        generated_keys.extend(["ram_origin", "ram_len"]);
    }
    if let Some(old) = existing {
        let chip_block = toml_section(old, "chip");
        for line in chip_block.lines() {
            let t = line.trim();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            let Some((k, v)) = t.split_once('=') else {
                continue;
            };
            let key = k.trim();
            // **其余手写键一律原样保留** —— 包括 `image`（`spec/packages.md` §4.5 的
            // 镜像种类，包作者手写）。写错成"跳过 image"会把它**静默删掉**，
            // 而 `--check` 又会报"生成后手改过"——两个错互相掩护（实测踩到）。
            if generated_keys.contains(&key) {
                continue;
            }
            out.push_str(&format!("{key} = {}\n", v.trim()));
        }
    }
    // 保留手写段（`[pin.*]` / `[clock]` / `[image.*]` / `[entry]` / `[boot.*]` …）
    //
    // **从第一个非 `[chip]` 段头起、到文件末尾，逐字重放**，不再按行"重建"。
    // 以前这里是"每遇到一个段头就补一行空行、最后再 trim" ⇒ 三处漂移，`--check`
    // 一律报「生成后手改过」，而包里的内容其实是对的（esp32c3 实测）：
    //   ① 作者写在 `[chip]` 手写键之后、下一个段头之前的注释（esp32c3 那六行
    //      `[image.esp_app]` 说明）被当成 `[chip]` 正文**整块丢掉**；
    //   ② 每个段头前多插一行空行（与原文空行叠加 ⇒ 多一行）；
    //   ③ 文件末尾的空行被 `trim()` 掉。
    // 现在只找**边界**：下一个段头，以及它前面紧挨着的注释/空行块（那几行是写给
    // "下一个段"的，属于它）。从那里到文件末尾**一个字节都不改** —— 段还在、内容不变、
    // 连跑两次生成结果相同（`--check` 因此对三颗芯片都绿）。
    if let Some(old) = existing {
        let lines: Vec<&str> = old.split('\n').collect();
        let chip_head = lines.iter().position(|l| l.trim() == "[chip]");
        let next_section = chip_head.and_then(|h| {
            lines
                .iter()
                .enumerate()
                .skip(h + 1)
                .find(|(_, l)| l.trim_start().starts_with('['))
                .map(|(i, _)| i)
        });
        if let Some(mut tail_start) = next_section {
            // 段头前紧挨着的注释/空行属于下一个段；不越过 `[chip]` 本身
            while tail_start > chip_head.map_or(0, |h| h + 1) {
                let t = lines[tail_start - 1].trim();
                if t.is_empty() || t.starts_with('#') {
                    tail_start -= 1;
                } else {
                    break;
                }
            }
            let tail = lines[tail_start..].join("\n");
            if !tail.is_empty() {
                out.push_str(&tail);
            }
        }
    } else {
        out.push_str("\n# 引脚能力表（SVD 不含封装引脚，需按数据手册手写）\n# [pin.pc13]\n# port = \"C\"\n# bit = 13\n# caps = [\"Gpio.Output\"]\n");
    }
    out
}

/// 取 TOML 里 `[tag]` 段的正文（到下一个 `[` 段之前）。
fn toml_section(text: &str, tag: &str) -> String {
    let want = format!("[{tag}]");
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == want;
            continue;
        }
        if inside {
            out.push(line);
        }
    }
    out.join("\n")
}

// ── 极简 XML 工具（只处理本子集需要的形态） ──

fn strip_comments(xml: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    while let Some(s) = rest.find("<!--") {
        out.push_str(&rest[..s]);
        match rest[s..].find("-->") {
            Some(e) => rest = &rest[s + e + 3..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// 取出 `<tag>…</tag>` 之间的内容。
fn section(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = xml.find(&open)? + open.len();
    let e = xml[s..].find(&close)? + s;
    Some(xml[s..e].to_string())
}

/// 找出所有 `<tag …>…</tag>` 块（含嵌套内的同名块一次）。
fn split_blocks(xml: &str, tag: &str) -> Vec<String> {
    let mut out = Vec::new();
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut rest = xml;
    while let Some(s) = rest.find(&open) {
        let after = &rest[s..];
        // 跳过自闭合
        if let Some(gt) = after.find('>') {
            if after[..gt].ends_with('/') {
                rest = &after[gt + 1..];
                continue;
            }
        }
        let Some(e) = after.find(&close) else { break };
        out.push(after[..e].to_string());
        rest = &after[e + close.len()..];
    }
    out
}

/// 取 `<tag>text</tag>` 的文本（首个）。
fn tag_text(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = xml.find(&open)? + open.len();
    let e = xml[s..].find(&close)? + s;
    Some(xml[s..e].trim().to_string())
}

/// 取**最外层**第一个 `<tag>text</tag>`（避免匹配到嵌套的同名标签）。
fn first_tag_text(xml: &str, tag: &str) -> Option<String> {
    tag_text(xml, tag)
}

/// 取**起始标签**上的属性值（`derivedFrom="GPIOA"`、`name="SRAM0"`）。
///
/// 只用于标签头部（`<…>` 之间）：正文里的 `<name>X</name>` 是子元素，不走这里。
fn attr_value(head: &str, attr: &str) -> Option<String> {
    let pat = format!("{attr}=\"");
    let i = head.find(&pat)? + pat.len();
    head[i..].find('"').map(|e| head[i..i + e].to_string())
}

fn parse_num(s: &str) -> Result<u32, String> {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return u32::from_str_radix(hex, 16).map_err(|_| format!("非法十六进制：{t}"));
    }
    t.parse::<u32>().map_err(|_| format!("非法数字：{t}"))
}

fn parse_peripheral(block: &str, warnings: &mut Vec<String>) -> Result<SvdPeripheral, String> {
    // 起始标签上的 derivedFrom 属性
    let head_end = block.find('>').unwrap_or(0);
    let head = &block[..head_end];
    let derived_from = attr_value(head, "derivedFrom").filter(|s| !s.is_empty());
    // 外设**自己的** `<name>` / `<baseAddress>`：必须把 `<interrupt>` 与 `<registers>`
    // 两个子块摘掉再找。SVD 不保证顺序 —— RP2040 的 `<interrupt><name>UART0_IRQ</name>`
    // 写在 `<name>UART0</name>` **前面**，直接取第一个 `<name>` 会把外设命名成
    // `UART0_IRQ`（宏变成 `ZL_UART0_IRQ`），于是 `derivedFrom="UART0"` 找不到父节点、
    // 整包生成失败 —— 这个现象一度被误诊成"derivedFrom 缺父节点"。
    let own = without_child_blocks(block, &["interrupt", "registers"]);
    let name = tag_text(&own, "name").ok_or_else(|| "peripheral 缺少 <name>".to_string())?;
    let base = parse_num(
        &tag_text(&own, "baseAddress").ok_or_else(|| format!("{name} 缺少 <baseAddress>"))?,
    )?;
    let mut registers = Vec::new();
    if let Some(regs) = section(block, "registers") {
        // `<registers>` 里可能是 `<register>`，也可能是 `<cluster>`（簇里再套寄存器）。
        // **簇必须展开**：以前只按 `<register>` 平铺搜索，簇里的寄存器用的是
        // **簇内相对偏移**，于是全部落到低地址上（Nordic 的 `CH[x].EEP/TEP` 撞上
        // 外设自己的 0x0/0x4，生成出 `member of anonymous union redeclares 'TEP'`
        // 这种编不过的 C；ST 的 OTG_FS 端点簇也是同样被摊平）。
        parse_register_elements(&regs, 0, "", &mut registers, warnings)?;
    }
    registers.sort_by_key(|r| r.offset);
    // 同一结构体里**成员名必须唯一**（C 的匿名 union 会把成员注入外层作用域：
    // 不同偏移上的同名寄存器会让 `registers.h` 直接编不过，实测 psoc63 的 INTR、
    // qn908xc 的 STATE）。重名时后者改名并记警告 —— 不许静默产出编不过的 C。
    dedupe_register_names(&name, &mut registers, warnings);
    Ok(SvdPeripheral {
        name,
        base,
        derived_from,
        registers,
    })
}

/// 去掉若干 `<tag>…</tag>` 子块，只留元素**自己的**直接子元素文本。
///
/// 为什么需要：SVD 不保证子元素顺序 —— RP2040 把 `<interrupt>` 写在 `<name>` 前、
/// 把 `<fields>` 写在寄存器的 `<name>` 前、把 `<enumeratedValues>` 写在字段的 `<name>` 前。
/// 直接对整块 `tag_text(…, "name")` 会把子元素的名字当成元素自己的名字（读得出来、
/// 但是错的，最难查）。去掉子块只影响"取自己的元数据"，不动内容解析。
fn without_child_blocks(block: &str, tags: &[&str]) -> String {
    let mut out = block.to_string();
    for tag in tags {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        let mut search = 0usize;
        while let Some(rel) = out[search..].find(&open) {
            let s = search + rel;
            let Some(e) = out[s..].find(&close) else {
                break;
            };
            let end = s + e + close.len();
            out.replace_range(s..end, "");
            search = s;
        }
    }
    out
}

/// 展开 `<registers>`（或一个簇的正文）里的 `<register>` / `<cluster>`。
///
/// 顺序扫描、**按块消费**：遇到 `<cluster>` 就整块取出（不再看它内部的 `<register>`），
/// 展开簇之后再递归处理簇正文 —— 这样簇内寄存器不会以"相对偏移"混进外设的扁平列表。
fn parse_register_elements(
    xml: &str,
    base: u32,
    prefix: &str,
    out: &mut Vec<SvdRegister>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    let mut pos = 0usize;
    while pos < xml.len() {
        let Some((idx, tag)) = next_register_or_cluster(xml, pos) else {
            break;
        };
        // 自闭合的 `<register … />` / `<cluster … />`：没有内容，跳过（不参与配对）
        let after = &xml[idx..];
        let Some(gt) = after.find('>') else { break };
        if after[..gt].trim_end().ends_with('/') {
            pos = idx + gt + 1;
            continue;
        }
        let close = format!("</{tag}>");
        // **同名标签可以嵌套**（SVD 的 `<cluster>` 里还能有 `<cluster>`：Nordic 的
        // nrf5340 / Cypress 的 psoc63 都是这样）。按"数层数"找匹配的结束标签，
        // 不能拿第一个 `</cluster>` 当结尾 —— 那样会把外层簇截断，剩下的 `</cluster>`
        // 变成无主标签（实测一堆"cluster 块没有闭合标签"）。
        let Some(end) = find_matching_close(xml, idx, tag) else {
            warnings.push(format!("{tag} 块没有闭合标签，已停止解析该段"));
            break;
        };
        let elem = &xml[idx..end]; // 含起始标签，不含 </tag>
        if tag == "register" {
            parse_one_register(elem, base, prefix, out)?;
        } else {
            parse_one_cluster(elem, base, prefix, out, warnings)?;
        }
        pos = end + close.len();
    }
    Ok(())
}

/// 从 `start`（指向 `<tag`）开始，找**与它配对**的 `</tag>` 的起点（跳过嵌套的同名标签）。
///
/// 自闭合的 `<tag … />` 不算一层。
fn find_matching_close(xml: &str, start: usize, tag: &str) -> Option<usize> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut depth = 0usize;
    let mut i = start;
    while i < xml.len() {
        let next_open = xml[i..].find(&open).map(|x| i + x);
        let next_close = xml[i..].find(&close).map(|x| i + x);
        match (next_open, next_close) {
            (Some(o), Some(c)) if o < c => {
                let after = &xml[o + open.len()..];
                let boundary = matches!(after.chars().next(), Some(ch) if ch == '>' || ch == '/' || ch.is_whitespace());
                if !boundary {
                    i = o + open.len();
                    continue;
                }
                let gt = after.find('>')?;
                let head = &after[..gt];
                i = o + open.len() + gt + 1;
                if !head.trim_end().ends_with('/') {
                    depth += 1;
                }
            }
            (Some(o), None) => {
                let after = &xml[o + open.len()..];
                let boundary = matches!(after.chars().next(), Some(ch) if ch == '>' || ch == '/' || ch.is_whitespace());
                if !boundary {
                    i = o + open.len();
                    continue;
                }
                let gt = after.find('>')?;
                let head = &after[..gt];
                i = o + open.len() + gt + 1;
                if !head.trim_end().ends_with('/') {
                    depth += 1;
                }
            }
            (_, Some(c)) => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(c);
                }
                i = c + close.len();
            }
            _ => return None,
        }
    }
    None
}

/// 找下一个**顶层** `<register` 或 `<cluster` 的起点（按出现顺序）。
///
/// 标签必须边界完整：`<registers>` 不算 `<register`（后面是 `s`），`<clusters>` 同理。
fn next_register_or_cluster(xml: &str, from: usize) -> Option<(usize, &'static str)> {
    let mut best: Option<(usize, &'static str)> = None;
    for tag in ["register", "cluster"] {
        let pat = format!("<{tag}");
        let mut at = from;
        while let Some(rel) = xml[at..].find(&pat) {
            let i = at + rel;
            let next = xml[i + pat.len()..].chars().next();
            // 边界：`<registers>` 不算 `<register`；不满足就继续往后找（别把后面的真标签漏了）
            if matches!(next, Some(c) if c == '>' || c == '/' || c.is_whitespace()) {
                if best.map(|(b, _)| i < b).unwrap_or(true) {
                    best = Some((i, tag));
                }
                break;
            }
            at = i + pat.len();
        }
    }
    best
}

/// 解析一个 `<register>…</register>` 块（不含结束标签）。
fn parse_one_register(
    block: &str,
    base: u32,
    prefix: &str,
    out: &mut Vec<SvdRegister>,
) -> Result<(), String> {
    // 寄存器**自己的**元数据：先摘掉 `<fields>` 子块。RP2040 的顺序是
    // `<addressOffset> … <fields>…</fields> <name>…</name>` —— 直接对整块取 `<name>`
    // 会把**第一个字段的名字**当成寄存器名（包能生成、名字全错，最难查）。
    let own = without_child_blocks(block, &["fields"]);
    let rname = tag_text(&own, "name").ok_or_else(|| "register 缺少 <name>".to_string())?;
    let offset = parse_num(
        &tag_text(&own, "addressOffset").ok_or_else(|| format!("{rname} 缺少 <addressOffset>"))?,
    )?;
    // `<size>` 是**位宽**，SVD 里常写成十六进制（`0x20` = 32 位）。
    // 以前用 `s.parse::<u32>()`（只认十进制）解析，`0x20`/`0x8` 一律失败 →
    // 静默退回 32 位：连"这个寄存器不是 32 位"都看不出来（CH32V003 的 64 个
    // 8 位 IPRIOR 就这么被当成 32 位成员，偏移全乱）。现在走 `parse_num`。
    let size = tag_text(&own, "size")
        .map(|s| parse_num(&s))
        .transpose()?
        .unwrap_or(32);
    let mut fields = Vec::new();
    if let Some(fs) = section(block, "fields") {
        for fb in split_blocks(&fs, "field") {
            // 字段自己的 `<name>` 也要摘掉 `<enumeratedValues>`（RP2040 把枚举写在名字前）
            let fown = without_child_blocks(&fb, &["enumeratedValues"]);
            let fname = tag_text(&fown, "name").unwrap_or_default();
            let bit_offset = tag_text(&fown, "bitOffset")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(0);
            let bit_width = tag_text(&fown, "bitWidth")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(1);
            fields.push(SvdField {
                name: fname,
                bit_offset,
                bit_width,
            });
        }
    }
    // `<dim>` 寄存器数组：**必须展开**，否则名字里的 `%s` 会原样进 C
    //（ESP32-C3 的 `PIN%s` / `IV_MEM[%s]`、Nordic 的 `DEVICEID[%s]` 都是这么让生成的
    // registers.h 编不过的）。
    //
    // 用摘掉 `<fields>` 之后的文本：`<dim>` 也会出现在**字段**里
    //（ST 的 `CRL` 里 `MODE0..7` 就带 `<dim>8</dim>`），拿整块去搜会把
    //"寄存器数组"和"字段数组"弄混 —— 实测那样会把 GPIOA 的 CRL 展开成
    // `CRL0@0x00 / CRL1@0x04 …`，与 CRH/IDR 的偏移撞在一起（布局全错）。
    // 用 `own` 而不是"fields 之前那一段"：RP2040 的 `<name>` 在 `</fields>` **之后**。
    let head = &own;
    // `<dim>` 也可能是十六进制（Nordic 写 `<dim>0x2</dim>`）：以前只认十进制，
    // 解析失败就当成"不是数组"，`[%s]` 原样进 C —— 9 个 Nordic 包全是这么编不过的。
    let dim = tag_text(head, "dim")
        .map(|v| parse_num(&v))
        .transpose()?
        .filter(|d| *d > 0);
    match dim {
        None => out.push(SvdRegister {
            name: sanitize_ident(&format!("{prefix}{rname}")),
            offset: base + offset,
            size,
            fields,
        }),
        Some(n) => {
            let inc = tag_text(head, "dimIncrement")
                .map(|v| parse_num(&v))
                .transpose()?
                .unwrap_or(4);
            let indices = dim_indices(head, &rname, n);
            for (i, idx) in indices.iter().enumerate() {
                out.push(SvdRegister {
                    name: dim_name(&format!("{prefix}{rname}"), idx, i),
                    offset: base + offset + inc * i as u32,
                    size,
                    fields: fields.clone(),
                });
            }
        }
    }
    Ok(())
}

/// 解析一个 `<cluster>…</cluster>` 块并展开：`簇基址 + i×dimIncrement + 簇内寄存器偏移`。
fn parse_one_cluster(
    block: &str,
    base: u32,
    prefix: &str,
    out: &mut Vec<SvdRegister>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    let Some(gt) = block.find('>') else {
        return Ok(());
    };
    let inner = &block[gt + 1..];
    // 簇**自己的**元数据：摘掉簇内的 `<register>`/`<cluster>` 子块再取（SVD 不保证顺序）
    let own = without_child_blocks(block, &["register", "cluster"]);
    let cname = tag_text(&own, "name").unwrap_or_default();
    let label = if cname.is_empty() {
        "<无 name>".to_string()
    } else {
        cname.clone()
    };
    let cbase = match tag_text(&own, "addressOffset") {
        Some(v) => match parse_num(&v) {
            Ok(v) => base + v,
            Err(e) => {
                warnings.push(format!(
                    "簇 {label} 的 <addressOffset> 读不出（{e}），已跳过"
                ));
                return Ok(());
            }
        },
        None => {
            warnings.push(format!(
                "簇 {label} 缺少 <addressOffset>，已跳过（不猜偏移）"
            ));
            return Ok(());
        }
    };
    let dim = tag_text(&own, "dim")
        .map(|v| parse_num(&v))
        .transpose()?
        .filter(|d| *d > 0);
    match dim {
        None => {
            let p = format!("{prefix}{}_", sanitize_ident(&cname));
            parse_register_elements(inner, cbase, &p, out, warnings)
        }
        Some(n) => {
            let inc = tag_text(&own, "dimIncrement")
                .map(|v| parse_num(&v))
                .transpose()?
                .unwrap_or(0);
            if inc == 0 {
                warnings.push(format!(
                    "簇 {label} 是数组（dim={n}）但没有 <dimIncrement>：各实例偏移相同（会重名），仍按 SVD 展开"
                ));
            }
            let indices = dim_indices(&own, &cname, n);
            for (i, idx) in indices.iter().enumerate() {
                let p = format!("{prefix}{}_", dim_name(&cname, idx, i));
                parse_register_elements(inner, cbase + inc * i as u32, &p, out, warnings)?;
            }
            Ok(())
        }
    }
}

/// 结构体内成员名去重：同一结构体里两个**不同偏移**的寄存器不能同名。
///
/// C 的匿名 union 成员会注入外层结构体作用域，所以"两个 union 各有一个 `INTR`"也是
/// 重定义（实测 psoc63 的 `member of anonymous union redeclares 'INTR'`、qn908xc 的
/// `duplicate member 'STATE'`）。同偏移同名**不改名**（那是同义视图，生成时并进一个 union）。
fn dedupe_register_names(pname: &str, registers: &mut [SvdRegister], warnings: &mut Vec<String>) {
    let mut used: BTreeMap<String, u32> = BTreeMap::new();
    for r in registers.iter_mut() {
        match used.get(&r.name).copied() {
            Some(off) if off == r.offset => {} // 同偏移同名：union 里会去重，不改名
            Some(_) => {
                let orig = r.name.clone();
                let mut n = 2u32;
                let fresh = loop {
                    let cand = format!("{orig}_{n}");
                    if !used.contains_key(&cand) {
                        break cand;
                    }
                    n += 1;
                };
                warnings.push(format!(
                    "外设 {pname}：两个不同偏移上的寄存器同名 `{orig}`（0x{:X} 与 0x{:X}）—— C 结构体里不能重名，后者改名 `{fresh}`",
                    used[&orig], r.offset
                ));
                r.name = fresh.clone();
                used.insert(fresh, r.offset);
            }
            None => {
                used.insert(r.name.clone(), r.offset);
            }
        }
    }
}

/// `<dimIndex>` 给出的下标列表：`0-25` / `A-D` / `0,1,2` / 缺省。
///
/// 解析不出来时退回 `0..dim-1`（下标只影响**字段名**，不影响偏移 —— 偏移由
/// `addressOffset + i × dimIncrement` 决定，所以退回是安全的）。
fn dim_indices(block: &str, name: &str, dim: u32) -> Vec<String> {
    let fallback = || (0..dim).map(|i| i.to_string()).collect::<Vec<_>>();
    let Some(raw) = tag_text(block, "dimIndex") else {
        return fallback();
    };
    let raw = raw.trim();
    if raw.is_empty() {
        return fallback();
    }
    let mut out: Vec<String> = Vec::new();
    for part in raw.split(',') {
        let part = part.trim();
        if let Some((a, b)) = part.split_once('-') {
            let (a, b) = (a.trim(), b.trim());
            // 数字区间 `0-25`
            if let (Ok(x), Ok(y)) = (a.parse::<u32>(), b.parse::<u32>()) {
                if x > y {
                    return fallback();
                }
                out.extend((x..=y).map(|v| v.to_string()));
                continue;
            }
            // 字母区间 `A-D`
            let (ca, cb) = (a.chars().next(), b.chars().next());
            if let (Some(ca), Some(cb)) = (ca, cb) {
                if ca <= cb && cb.is_ascii_alphabetic() {
                    out.extend((ca as u8..=cb as u8).map(|c| (c as char).to_string()));
                    continue;
                }
            }
            return fallback();
        }
        if part.is_empty() {
            return fallback();
        }
        out.push(part.to_string());
    }
    if out.len() as u32 != dim {
        // 下标个数与 dim 不符：宁可用缺省（只影响名字），不要把偏移算错
        let _ = name;
        return fallback();
    }
    out
}

/// 把一个数组寄存器的名字模板变成**合法的 C 标识符**。
///
/// 厂商 SVD 的写法有三种：`PIN%s`、`IV_MEM[%s]`、以及没有占位符的 `GPIO`。
/// 生成物是 C 头文件，名字必须合法（`[` `]` `%` 都不行），所以占位符替换后统一
/// 把非标识符字符折成 `_`。
fn dim_name(template: &str, index: &str, i: usize) -> String {
    let composed = if template.contains("%s") {
        template.replace("%s", index)
    } else if template.contains("%d") {
        template.replace("%d", index)
    } else {
        format!("{template}{index}")
    };
    let out = sanitize_ident(&composed);
    if out.is_empty() {
        return format!("DIM_{i}");
    }
    out
}

/// 把任意名字折成**合法的 C 标识符**（`[` `]` `%` 空格都不行）。
///
/// 空名返回空串（调用方决定兜底名）。数字开头补 `_`。
fn sanitize_ident(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    // 折叠连续下划线，避免 `IV_MEM__0_` 这种读不出来的名字
    while out.contains("__") {
        out = out.replace("__", "_");
    }
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SVD: &str = r#"<?xml version="1.0"?>
<device>
  <name>STM32F103C8</name>
  <cpu><name>CM3</name><nvicPrioBits>4</nvicPrioBits></cpu>
  <memory><name>FLASH</name><address>0x08000000</address><size>0x10000</size></memory>
  <memory><name>RAM</name><address>0x20000000</address><size>0x5000</size></memory>
  <peripherals>
    <peripheral>
      <name>GPIOA</name>
      <baseAddress>0x40010800</baseAddress>
      <registers>
        <register><name>CRL</name><addressOffset>0x00</addressOffset><size>32</size></register>
        <register><name>BSRR</name><addressOffset>0x10</addressOffset><size>32</size></register>
      </registers>
    </peripheral>
    <peripheral derivedFrom="GPIOA"><name>GPIOB</name><baseAddress>0x40010C00</baseAddress></peripheral>
    <peripheral>
      <name>RCC</name>
      <baseAddress>0x40021000</baseAddress>
      <registers>
        <register>
          <name>APB2ENR</name><addressOffset>0x18</addressOffset><size>32</size>
          <fields>
            <field><name>IOPAEN</name><bitOffset>2</bitOffset><bitWidth>1</bitWidth></field>
            <field><name>USART1EN</name><bitOffset>14</bitOffset><bitWidth>1</bitWidth></field>
          </fields>
        </register>
      </registers>
    </peripheral>
  </peripherals>
  <interrupts>
    <interrupt><name>EXTI0_IRQn</name><value>6</value></interrupt>
  </interrupts>
</device>"#;

    #[test]
    fn parses_device_and_memory() {
        let d = parse_svd(SVD).expect("解析成功");
        assert_eq!(d.name, "STM32F103C8");
        assert_eq!(d.cpu, "CM3");
        assert_eq!(d.nvic_prio_bits, 4);
        assert_eq!(d.memory.len(), 2);
        assert_eq!(d.memory[0].address, 0x0800_0000);
        assert_eq!(d.memory[0].size, 0x1_0000);
        // 中断名**归一化**后入表：厂商 SVD 写 `EXTI0_IRQn`，语言里写 `interrupt EXTI0`
        assert_eq!(d.interrupts.get("EXTI0"), Some(&6));
        assert!(
            !d.interrupts.contains_key("EXTI0_IRQn"),
            "不该保留厂商的 _IRQn 后缀：{:?}",
            d.interrupts
        );
    }

    #[test]
    fn generated_header_matches_layout() {
        let d = parse_svd(SVD).expect("解析成功");
        let h = generate_registers_h(&d).expect("生成成功");
        // 结构体 + 基址
        assert!(h.contains("typedef struct {"), "{h}");
        assert!(h.contains("} zl_gpioa_t;"), "{h}");
        assert!(
            h.contains("#define ZL_GPIOA ((zl_gpioa_t *)0x40010800u);".trim_end_matches(';')),
            "{h}"
        );
        // 偏移空隙补 RESERVED（CRL@0x00 之后到 BSRR@0x10 之间隔 3 个字）
        // 名字按偏移取（`RESERVED_x` 之类）：同一结构体多处空隙不会撞名
        assert!(h.contains("RESERVED_"), "空隙未补 RESERVED：{h}");
        // **空隙必须按字数补足**：漏了这一步，空隙之后的成员地址全偏
        //（实测过：CH32V003 的 PFIC.STK_CTLR 被生成到 0x1C4，SVD 说是 0x1000）
        assert!(
            h.contains("RESERVED_4[3]"),
            "3 个字的空隙要生成数组形式的保留字段：{h}"
        );
        // derivedFrom：GPIOB 复用 GPIOA 布局
        assert!(
            h.contains("#define ZL_GPIOB ((zl_gpioa_t *)0x40010C00u);".trim_end_matches(';')),
            "{h}"
        );
        // 时钟使能位
        assert!(h.contains("#define ZL_RCC_APB2EN_IOPA (1u << 2)"), "{h}");
        assert!(h.contains("#define ZL_RCC_APB2EN_USART1 (1u << 14)"), "{h}");
        // 端口编号
        assert!(h.contains("#define ZL_PORT_A 0u"), "{h}");
        assert!(h.contains("#define ZL_PORT_B 1u"), "{h}");
        // 端口编号必须与编译器的**字母序**一致（不是枚举序号），否则端口不连续的芯片
        //（CH32V003 只有 A/C/D）会写到别的端口上
        assert_eq!(port_index('C'), 2);
        assert_eq!(port_index('D'), 3);
        // 生成物可重复（确定性）
        assert_eq!(h, generate_registers_h(&d).expect("生成成功"));
    }

    #[test]
    fn non_32_bit_registers_are_skipped_and_listed() {
        // `<size>` 是位宽，厂商 SVD 常写十六进制：`0x20` = 32 位、`0x8` = 8 位。
        // 以前用十进制解析（`parse::<u32>()`），`0x8` 静默变成 32 位 —— 8 位寄存器被塞进
        // `uint32_t` 成员，偏移与位宽同时错（CH32V003 的 64 个 IPRIOR 就是这么错的）。
        let svd = r#"<?xml version="1.0"?>
<device>
  <name>T</name>
  <peripherals>
    <peripheral>
      <name>PFIC</name>
      <baseAddress>0xE000E000</baseAddress>
      <registers>
        <register><name>ISR1</name><addressOffset>0x0</addressOffset><size>0x20</size></register>
        <register><name>IPRIOR0</name><addressOffset>0x400</addressOffset><size>0x8</size></register>
        <register><name>IPRIOR1</name><addressOffset>0x401</addressOffset><size>0x8</size></register>
        <register><name>STK_CTLR</name><addressOffset>0x1000</addressOffset><size>0x20</size></register>
      </registers>
    </peripheral>
  </peripherals>
</device>"#;
        let d = parse_svd(svd).expect("解析成功");
        let pfic = &d.peripherals[0];
        assert_eq!(
            pfic.registers
                .iter()
                .find(|r| r.name == "IPRIOR0")
                .map(|r| r.size),
            Some(8),
            "`<size>0x8</size>` 必须解析成 8 位（以前静默当 32 位）"
        );
        let h = generate_registers_h(&d).expect("生成成功");
        // 8 位寄存器不进结构体（只出 32 位成员），但要在注释里列出来
        assert!(!h.contains("IPRIOR0,"), "8 位寄存器不该当 32 位成员：{h}");
        assert!(
            h.contains("IPRIOR0@0x400(8 位)"),
            "被跳过的非 32 位寄存器必须点名列出（不许静默丢）：{h}"
        );
        // 关键：STK_CTLR 之后的偏移要**真的**对 —— 生成物里它的位置由前面的空隙决定，
        // 空隙必须覆盖到 0x1000（0x4 到 0x1000 共 0x3FF 个字）
        assert!(
            h.contains("RESERVED_4[1023]"),
            "从 0x4 到 0x1000 的空隙应补 1023 个字：{h}"
        );
        // 结构体自身必须是**确定的**（同输入同输出）
        assert_eq!(h, generate_registers_h(&d).expect("生成成功"));
    }

    #[test]
    fn chip_toml_keeps_handwritten_sections() {
        let d = parse_svd(SVD).expect("解析成功");
        let old = "[chip]\nname = \"old\"\n\n[pin.pc13]\nport = \"C\"\nbit = 13\ncaps = [\"Gpio.Output\"]\n";
        let t = generate_chip_toml(
            &d,
            Some(old),
            "st/stm32f103c8t6",
            "thumbv7m-none-eabi",
            MachineFlags::default(),
        );
        assert!(t.contains("flash_origin = 0x08000000"), "{t}");
        assert!(t.contains("ram_len = 20480"), "{t}");
        assert!(t.contains("[pin.pc13]"), "手写引脚段被丢了：{t}");
        assert!(t.contains("caps = [\"Gpio.Output\"]"), "{t}");
        assert!(!t.contains("name = \"old\""), "旧的 [chip] 应被覆盖：{t}");
    }

    #[test]
    fn chip_toml_preserves_handwritten_chip_keys() {
        let d = parse_svd(SVD).expect("解析成功");
        let old = "[chip]\nname = \"old\"\ncpu_hz = 72000000\nmax_sysclk_hz = 72000000\n\n[pin.pc13]\nport = \"C\"\n";
        let t = generate_chip_toml(
            &d,
            Some(old),
            "st/stm32f103c8t6",
            "thumbv7m-none-eabi",
            MachineFlags::default(),
        );
        assert!(t.contains("cpu_hz = 72000000"), "手写主频被丢了：{t}");
        assert!(t.contains("max_sysclk_hz = 72000000"), "{t}");
        assert!(t.contains("[pin.pc13]"), "{t}");
    }

    /// 四个新配置段（`[image.esp_app]` / `[entry]` / `[boot.idf]` / `[boot.idf.partition.*]`）
    /// 连**段头前面的注释**一起原样重放，且**连跑两次生成内容不变**。
    ///
    /// 回归的是 esp32c3 的 `E9131 chip.toml 与 SVD 不一致`：以前"保留手写段"是按行重建的
    /// —— 段头前补一行空行、`[chip]` 手写键之后的注释被当 `[chip]` 正文整块丢掉、末尾空行
    /// 被 `trim()` ⇒ 生成物与文件永远差几行，`--check` 一直红，而文件内容其实是对的。
    #[test]
    fn chip_toml_replays_nested_sections_verbatim() {
        let d = parse_svd(SVD).expect("解析成功");
        let old = concat!(
            "# 旧的文件级注释（由生成器的头取代）\n",
            "\n",
            "[chip]\n",
            "name = \"old\"\n",
            "image = \"esp-app\"\n",
            "\n",
            "# 应用镜像的段表打包规则（这两行是写给 [image.esp_app] 的）\n",
            "# 第二行说明\n",
            "[image.esp_app]\n",
            "chip_id = 5\n",
            "\n",
            "[entry]\n",
            "boot_symbol = \"call_start_cpu0\"\n",
            "\n",
            "[boot.idf]\n",
            "partition_table_offset = 0x8000\n",
            "\n",
            "[boot.idf.partition.nvs]\n",
            "type = \"data\"\n",
            "\n",
        );
        let t = generate_chip_toml(
            &d,
            Some(old),
            "espressif/esp32c3",
            "zhul/rv32imc",
            MachineFlags::default(),
        );
        for want in [
            "# 应用镜像的段表打包规则（这两行是写给 [image.esp_app] 的）",
            "# 第二行说明",
            "[image.esp_app]",
            "[entry]",
            "[boot.idf]",
            "[boot.idf.partition.nvs]",
        ] {
            assert!(t.contains(want), "手写段/注释被丢了：{want}\n{t}");
        }
        assert!(t.contains("image = \"esp-app\""), "手写键被丢了：{t}");
        assert!(
            !t.contains("旧的文件级注释"),
            "文件级注释由生成器的头取代：{t}"
        );
        assert!(t.ends_with("\n\n"), "末尾空行必须原样保留：{t:?}");
        // 幂等：把生成物再喂回去必须逐字节相同（`--check` 就是这么比的）
        let again = generate_chip_toml(
            &d,
            Some(t.as_str()),
            "espressif/esp32c3",
            "zhul/rv32imc",
            MachineFlags::default(),
        );
        assert_eq!(t, again, "连跑两次生成内容必须相同");
    }

    /// `SOURCE` 的**前四行是生成物、正文是手写**（未核实清单就写在正文里）。
    #[test]
    fn source_keeps_handwritten_notes_after_the_generated_head() {
        let d = parse_svd(SVD).expect("解析成功");
        let old =
            "芯片：旧的\n来源：旧的\n许可证：旧的\n生成：旧的\n\n## 未核实\n- 某个位的取向未核实\n";
        let s = generate_source(&d, "vendor/x.svd", "MIT", Some(old));
        assert!(s.starts_with("芯片：STM32F103C8"), "{s}");
        assert!(s.contains("来源：vendor/x.svd"), "{s}");
        assert!(s.contains("## 未核实"), "手写的来源正文必须保留：{s}");
        assert!(!s.contains("来源：旧的"), "生成的头必须覆盖旧头：{s}");
        // 没有旧文件时就是干净的四行
        let fresh = generate_source(&d, "vendor/x.svd", "MIT", None);
        assert_eq!(fresh.lines().count(), 4, "{fresh}");
    }

    /// `[chip] has_*` 四条机器事实来自指令集包（不是写死的 true / false）。
    #[test]
    fn chip_toml_machine_flags_come_from_the_target_package() {
        let d = parse_svd(SVD).expect("解析成功");
        let rv = MachineFlags {
            thumb2: false,
            hw_divide: false,
            bitband: false,
            fpu: false,
        };
        let t = generate_chip_toml(&d, None, "wch/ch32v003", "zhul/rv32ec", rv);
        assert!(t.contains("has_thumb2 = false"), "{t}");
        assert!(t.contains("has_hw_divide = false"), "{t}");
        assert!(t.contains("has_bitband = false"), "{t}");
        assert!(t.contains("has_fpu = false"), "{t}");
        // **有 FPU 的核**：`has_fpu` 必须跟着指令集包走（以前写死 false，
        // 于是 STM32F401CC / STM32H743VI 这类带 FPU 的芯片包都记着"没有 FPU"）。
        let m4f = MachineFlags {
            thumb2: true,
            hw_divide: true,
            bitband: true,
            fpu: true,
        };
        let t = generate_chip_toml(&d, None, "st/stm32f401ccu6", "zhul/cortex-m4f", m4f);
        assert!(t.contains("has_fpu = true"), "{t}");
        // 位带只在 ARMv7-M（M3/M4/M7）上为真
        assert!(cpu_has_bitband("cortex-m3"));
        assert!(cpu_has_bitband("cortex-m7"));
        assert!(!cpu_has_bitband("cortex-m0"));
        assert!(!cpu_has_bitband("cortex-m33"));
        assert!(!cpu_has_bitband("rv32imc"));
    }

    #[test]
    fn generates_interrupt_table() {
        let d = parse_svd(SVD).expect("解析成功");
        let h = generate_interrupts_h(&d);
        assert!(h.contains("#define ZL_IRQ_EXTI0 6"), "{h}");
        assert!(h.contains("#define ZL_IRQ_MAX 6"), "{h}");
        assert!(h.contains("#define ZL_VECTOR_COUNT 23"), "{h}"); // 16 + 6 + 1
        assert!(h.contains("请勿手工编辑"), "{h}");
        // 确定性
        assert_eq!(h, generate_interrupts_h(&d));
    }

    /// 非 32 位寄存器：**不再报错中止**（那会让整颗芯片生成不出来），改成跳过 + 点名列出。
    ///
    /// 为什么改：真厂商 SVD 里非 32 位寄存器是常态（CH32V003 有 64 个 8 位 `IPRIOR`、
    /// STM32F103 有一个 8 位 `DR8`）。以前两条路都不对：十进制解析让它们**看起来是 32 位**
    /// （于是被塞进 `uint32_t` 成员、后面所有成员偏移全错），而修好解析后又变成"整颗芯片
    /// 生成失败"。正确做法是：不进结构体（偏移由保留字段覆盖）、但在生成物里**列出名字与位数**。
    #[test]
    fn rejects_unsupported_register_size() {
        let bad = SVD.replace("<size>32</size>", "<size>16</size>");
        let d = parse_svd(&bad).expect("解析成功");
        let h = generate_registers_h(&d).expect("非 32 位寄存器应跳过而不是让整颗芯片生成失败");
        assert!(
            h.contains("CRL@0x0(16 位)"),
            "要点名列出被跳过的寄存器：{h}"
        );
        assert!(!h.contains("CRL,"), "16 位寄存器不该进 32 位结构体：{h}");
    }

    /// `<memory>` 的三种写法：①子元素 `<address>` ②TI 的 `<baseAddress>`＋`<addressBlock><size>`
    /// ③CMSIS-SVD 1.3 属性式 `<memory name= start= size= />`。
    ///
    /// 出处：TI 的 52 份 SVD（`data/TexasInstruments/*.svd`）全是 ②，AlifSemi 的 25 份是 ③。
    /// 以前只认 ①，② 的空字符串被 `parse_num` 判成 `非法数字：` ⇒ **整包生成失败**；
    /// ③ 连标签都没进（`split_blocks` 跳过自闭合）。两种都是"SVD 里明明有、包里没有"。
    #[test]
    fn memory_accepts_child_element_ti_and_attribute_forms() {
        let svd = r#"<?xml version="1.0"?>
<device>
  <name>MEMFORMS</name>
  <memory><name>FLASH</name><address>0x08000000</address><size>0x10000</size></memory>
  <memory>
    <name>SRAM</name>
    <baseAddress>0x20000000</baseAddress>
    <addressBlock><offset>0</offset><size>0x3000</size><usage>SRAM</usage></addressBlock>
  </memory>
  <memory name="SRAM0" start="0x02000000" size="0x00400000" access="rw" default="1"/>
  <peripherals>
    <peripheral><name>GPIOA</name><baseAddress>0x40010800</baseAddress>
      <registers><register><name>CRL</name><addressOffset>0x0</addressOffset></register></registers>
    </peripheral>
  </peripherals>
</device>"#;
        let d = parse_svd(svd).expect("三种 <memory> 写法都要能解析");
        assert_eq!(d.memory.len(), 3, "{:?}", d.memory);
        let by = |n: &str| d.memory.iter().find(|m| m.name == n).cloned();
        assert_eq!(
            by("FLASH").map(|m| (m.address, m.size)),
            Some((0x0800_0000, 0x1_0000))
        );
        // TI：地址取 <baseAddress>、大小取 <addressBlock><size>
        assert_eq!(
            by("SRAM").map(|m| (m.address, m.size)),
            Some((0x2000_0000, 0x3000))
        );
        // CMSIS-SVD 1.3：属性式 start/size
        assert_eq!(
            by("SRAM0").map(|m| (m.address, m.size)),
            Some((0x0200_0000, 0x0040_0000))
        );
        // 读不出的块只警告、不让整颗芯片失败
        let broken = r#"<?xml version="1.0"?>
<device><name>BROKEN</name>
  <memory><name>FLASH</name><baseAddress>0x0</baseAddress></memory>
  <peripherals><peripheral><name>P</name><baseAddress>0x40000000</baseAddress></peripheral></peripherals>
</device>"#;
        let d = parse_svd(broken).expect("一块内存读不出不该让整包失败");
        assert!(d.memory.is_empty(), "{:?}", d.memory);
        assert!(
            d.warnings.iter().any(|w| w.contains("没有大小")),
            "跳过内存块必须点名原因：{:?}",
            d.warnings
        );
    }

    /// `<cluster>` 必须展开：簇内寄存器是**相对簇基址**的偏移。
    ///
    /// 出处：Nordic 的 `CH[x]`（`nrf52.svd:30423` 起）—— 以前摊平后 `EEP/TEP` 落到 0x0/0x4，
    /// 与外设自己的寄存器撞名，生成出 `member of anonymous union redeclares 'TEP'`；
    /// ST 的 OTG_FS 端点簇（`DIEP0`/`DIEP%s`）同样被摊平到低地址（偏移全错，只是碰巧编得过）。
    #[test]
    fn clusters_are_expanded_at_absolute_offsets() {
        let svd = r#"<?xml version="1.0"?>
<device><name>CLUSTERS</name>
  <peripherals>
    <peripheral>
      <name>PPI</name>
      <baseAddress>0x4001F000</baseAddress>
      <registers>
        <register><name>EN</name><addressOffset>0x0</addressOffset><size>0x20</size></register>
        <cluster>
          <dim>2</dim><dimIncrement>8</dimIncrement><name>CH[%s]</name>
          <addressOffset>0x10</addressOffset>
          <register><name>EEP</name><addressOffset>0x0</addressOffset><size>0x20</size></register>
          <register><name>TEP</name><addressOffset>0x4</addressOffset><size>0x20</size></register>
        </cluster>
      </registers>
    </peripheral>
  </peripherals>
</device>"#;
        let d = parse_svd(svd).expect("解析成功");
        let p = &d.peripherals[0];
        let at = |n: &str| p.registers.iter().find(|r| r.name == n).map(|r| r.offset);
        assert_eq!(at("EN"), Some(0x0));
        // 簇实例 i 的基址 = 0x10 + i*8；簇内寄存器再加自己的偏移
        assert_eq!(at("CH_0_EEP"), Some(0x10), "{:?}", p.registers);
        assert_eq!(at("CH_0_TEP"), Some(0x14));
        assert_eq!(at("CH_1_EEP"), Some(0x18));
        assert_eq!(at("CH_1_TEP"), Some(0x1C));
        let h = generate_registers_h(&d).expect("生成成功");
        assert!(!h.contains("%s"), "簇名里的占位符必须展开：{h}");
        assert!(h.contains("CH_0_EEP") && h.contains("CH_1_TEP"), "{h}");
    }

    /// `<dim>` 的取值可以是十六进制（Nordic 写 `<dim>0x2</dim>`）。
    ///
    /// 以前用 `parse::<u32>()`（只认十进制），解析失败就当成"不是数组" ⇒
    /// `DEVICEID[%s]` / `ER[%s]` / `WAY[%s]` 原样进 C —— 9 个 Nordic 包全是这么编不过的。
    #[test]
    fn hex_dim_is_expanded_into_valid_identifiers() {
        let svd = r#"<?xml version="1.0"?>
<device><name>HEXDIM</name>
  <peripherals>
    <peripheral><name>FICR</name><baseAddress>0x10000000</baseAddress>
      <registers>
        <register><dim>0x2</dim><dimIncrement>0x4</dimIncrement><name>DEVICEID[%s]</name>
          <addressOffset>0x60</addressOffset><size>0x20</size></register>
      </registers>
    </peripheral>
  </peripherals>
</device>"#;
        let d = parse_svd(svd).expect("解析成功");
        let p = &d.peripherals[0];
        assert_eq!(p.registers.len(), 2, "{:?}", p.registers);
        assert_eq!(p.registers[0].name, "DEVICEID_0_");
        assert_eq!(p.registers[0].offset, 0x60);
        assert_eq!(p.registers[1].offset, 0x64);
        let h = generate_registers_h(&d).expect("生成成功");
        assert!(!h.contains("[%s]"), "占位符不许进 C：{h}");
    }

    /// 同一结构体里**不同偏移**的同名寄存器：后者改名 + 警告（C 里成员名必须唯一）。
    ///
    /// 出处：`nxp/qn908xc` 的 `USB0.STATE`（0x0 的 union 里一个、0x40 一个）——
    /// 以前生成 `duplicate member 'STATE'`，整份头编不过。
    #[test]
    fn same_name_at_different_offsets_is_renamed_with_warning() {
        let svd = r#"<?xml version="1.0"?>
<device><name>DUPS2</name>
  <peripherals>
    <peripheral><name>USB0</name><baseAddress>0x40084000</baseAddress>
      <registers>
        <register><name>CONFIG</name><addressOffset>0x0</addressOffset><size>0x20</size></register>
        <register><name>STATE</name><addressOffset>0x0</addressOffset><size>0x20</size></register>
        <register><name>STATE</name><addressOffset>0x40</addressOffset><size>0x20</size></register>
      </registers>
    </peripheral>
  </peripherals>
</device>"#;
        let d = parse_svd(svd).expect("解析成功");
        let names: Vec<&str> = d.peripherals[0]
            .registers
            .iter()
            .map(|r| r.name.as_str())
            .collect();
        assert!(names.contains(&"STATE"), "{names:?}");
        assert!(names.contains(&"STATE_2"), "重名必须改名：{names:?}");
        assert!(
            d.warnings.iter().any(|w| w.contains("同名")),
            "改名必须给警告：{:?}",
            d.warnings
        );
        let h = generate_registers_h(&d).expect("生成成功");
        assert!(h.contains("警告（非致命"), "警告要写进生成物：{h}");
    }

    /// `derivedFrom` 指向不存在的外设：**跳过该外设 + 警告**，不是整包失败。
    ///
    /// 出处：`raspberrypi/rp2040` 的 `UART1_IRQ derivedFrom="UART"`（SVD 里没有 `UART`）——
    /// 以前直接返回 `E8001`，整颗芯片一个包都生成不出来。
    #[test]
    fn missing_derived_from_parent_is_skipped_with_warning() {
        let svd = r#"<?xml version="1.0"?>
<device><name>RP2040</name>
  <peripherals>
    <peripheral><name>UART0</name><baseAddress>0x40034000</baseAddress>
      <registers><register><name>DR</name><addressOffset>0x0</addressOffset><size>0x20</size></register></registers>
    </peripheral>
    <peripheral derivedFrom="UART"><name>UART1_IRQ</name><baseAddress>0x40038000</baseAddress></peripheral>
  </peripherals>
</device>"#;
        let d = parse_svd(svd).expect("解析成功");
        let (h, w) =
            generate_registers_h_report(&d).expect("缺少 derivedFrom 父节点不该让整包失败");
        assert!(!h.contains("ZL_UART1_IRQ"), "缺父节点的外设应跳过：{h}");
        assert!(h.contains("ZL_UART0"), "{h}");
        assert!(
            w.iter()
                .any(|x| x.contains("derivedFrom") && x.contains("UART1_IRQ")),
            "跳过必须给警告：{w:?}"
        );
        assert!(h.contains("生成器警告"), "警告要写进生成物：{h}");
    }

    /// 元素**自己的**名字不能被它的子块抢走：SVD 不保证子元素顺序。
    ///
    /// 出处：`raspberrypi/rp2040` —— 外设块 `<interrupt><name>UART0_IRQ</name>` 写在
    /// `<name>UART0</name>` 前；寄存器块 `<fields>…</fields>` 写在 `<name>UARTDR</name>` 前；
    /// 字段块 `<enumeratedValues>` 写在字段 `<name>` 前。直接取"块里第一个 `<name>`"会得到
    /// `UART0_IRQ` / 字段名，于是 `derivedFrom="UART0"` 找不到父节点（被误诊成缺父节点），
    /// 宏名与寄存器成员名也全错。
    #[test]
    fn element_own_names_are_not_stolen_by_child_blocks() {
        let svd = r#"<?xml version="1.0"?>
<device><name>RP2040</name>
  <peripherals>
    <peripheral>
      <baseAddress>0x40034000</baseAddress>
      <interrupt><name>UART0_IRQ</name><value>20</value></interrupt>
      <name>UART0</name>
      <registers>
        <register>
          <addressOffset>0x0</addressOffset>
          <fields>
            <field>
              <enumeratedValues><enumeratedValue><name>ZERO</name><value>0</value></enumeratedValue></enumeratedValues>
              <name>DATA</name><bitOffset>0</bitOffset><bitWidth>8</bitWidth>
            </field>
          </fields>
          <name>UARTDR</name>
        </register>
      </registers>
    </peripheral>
    <peripheral derivedFrom="UART0">
      <baseAddress>0x40038000</baseAddress>
      <interrupt><name>UART1_IRQ</name><value>21</value></interrupt>
      <name>UART1</name>
    </peripheral>
  </peripherals>
</device>"#;
        let d = parse_svd(svd).expect("解析成功");
        assert_eq!(d.peripherals[0].name, "UART0", "外设名被中断名抢走了");
        assert_eq!(d.peripherals[1].name, "UART1");
        assert_eq!(
            d.peripherals[0].registers[0].name, "UARTDR",
            "寄存器名被字段名抢走了"
        );
        assert_eq!(d.peripherals[0].registers[0].fields[0].name, "DATA");
        let (h, w) = generate_registers_h_report(&d).expect("生成成功");
        assert!(h.contains("ZL_UART0") && h.contains("ZL_UART1"), "{h}");
        assert!(!h.contains("ZL_UART0_IRQ"), "外设宏不该带中断名：{h}");
        assert!(h.contains("UARTDR"), "{h}");
        assert!(
            !w.iter().any(|x| x.contains("derivedFrom")),
            "父节点 `UART0` 存在，不该报缺父节点：{w:?}"
        );
    }

    /// GD32VF103 的 `WWDGT`：SVD 写 0（抄漏了 CLIC 偏移），厂商头写 19 —— 按厂商头更正。
    ///
    /// 出处：`packages/chip/gigadevice/gd32vf103cbt6/vendor/GD32VF103.svd:38034-38037`
    /// 的 `<value>0</value>`；厂商 `gd32vf103.h:106` 的 `WWDGT_IRQn = 19`。
    /// 同一份 SVD 的邻居（RTC=22 / FMC=23 / RCU=24 / EXTI0=25 / TIMER0_UP=44）都是 CLIC 号。
    #[test]
    fn gd32vf103_wwdgt_is_corrected_from_the_vendor_header() {
        let svd = r#"<?xml version="1.0"?>
<device><name>GD32VF103</name>
  <cpu><name>CM3</name></cpu>
  <peripherals>
    <peripheral><name>WWDGT</name><baseAddress>0x40002C00</baseAddress>
      <interrupt><name>WWDGT</name><value>0</value></interrupt>
      <registers><register><name>CTL</name><addressOffset>0x0</addressOffset><size>0x20</size></register></registers>
    </peripheral>
    <peripheral><name>RTC</name><baseAddress>0x40002800</baseAddress>
      <interrupt><name>RTC</name><value>22</value></interrupt>
      <registers><register><name>CTL</name><addressOffset>0x0</addressOffset><size>0x20</size></register></registers>
    </peripheral>
  </peripherals>
</device>"#;
        let d = parse_svd(svd).expect("解析成功");
        assert_eq!(d.interrupts.get("WWDGT"), Some(&19), "按厂商头更正为 19");
        assert_eq!(d.interrupts.get("RTC"), Some(&22), "其余中断原样保留");
        assert_eq!(d.irq_notes.len(), 1);
        let h = generate_interrupts_h(&d);
        assert!(h.contains("#define ZL_IRQ_WWDGT 19"), "{h}");
        assert!(h.contains("WWDGT_IRQn = 19"), "更正必须带出处：{h}");
        assert!(
            d.warnings.iter().any(|w| w.starts_with("中断号 WWDGT")),
            "{:?}",
            d.warnings
        );
    }

    /// **反例（防止"猜测式修正"把对的改错）**：GD32F103 是 Arm 核，`WWDGT_IRQn` **本来就是 0**
    /// （与 STM32F103 的 `WWDG_IRQn = 0` 一致）。同一张勘误表不许误伤它。
    #[test]
    fn gd32f103_wwdgt_stays_zero() {
        let svd = r#"<?xml version="1.0"?>
<device><name>GD32F10x</name>
  <cpu><name>CM3</name></cpu>
  <peripherals>
    <peripheral><name>WWDGT</name><baseAddress>0x40002C00</baseAddress>
      <interrupt><name>WWDGT</name><value>0</value></interrupt>
      <registers><register><name>CTL</name><addressOffset>0x0</addressOffset><size>0x20</size></register></registers>
    </peripheral>
  </peripherals>
</device>"#;
        let d = parse_svd(svd).expect("解析成功");
        assert_eq!(
            d.interrupts.get("WWDGT"),
            Some(&0),
            "Arm 的 GD32F103 不许被误改"
        );
        assert!(d.irq_notes.is_empty());
        let h = generate_interrupts_h(&d);
        assert!(h.contains("#define ZL_IRQ_WWDGT 0"), "{h}");
    }
}

#[cfg(test)]
mod target_inference_tests {
    use super::*;

    /// `[chip] target` 是"这颗芯片用哪个核心"的**唯一声明**，构建期靠它选指令集包。
    /// 以前生成时写死 `thumbv7m-none-eabi` —— 拿 ESP32-C3（`RV32IMC`）的 SVD 生成，
    /// 芯片名与 CPU 都对、只有 target 是错的，而它恰恰最要紧。
    #[test]
    fn default_target_follows_the_svd_cpu() {
        assert_eq!(default_target_for_cpu("CM0"), Some("thumbv6m-none-eabi"));
        assert_eq!(default_target_for_cpu("CM3"), Some("thumbv7m-none-eabi"));
        assert_eq!(default_target_for_cpu("CM4"), Some("thumbv7em-none-eabi"));
        assert_eq!(
            default_target_for_cpu("CM33"),
            Some("thumbv8m.main-none-eabi")
        );
        // RISC-V：ESP32-C3 / CH32V003 这类核
        assert_eq!(
            default_target_for_cpu("RV32IMC"),
            Some("riscv32-unknown-none-elf")
        );
        assert_eq!(
            default_target_for_cpu("rv32imac"),
            Some("riscv32-unknown-none-elf")
        );
        // 推不出来就是 None（调用方会要求 `--target`），**不许**退回 Arm 默认
        assert_eq!(default_target_for_cpu("SOMETHING"), None);
        assert_eq!(default_target_for_cpu(""), None);
    }

    /// 同偏移**同名**的重复寄存器：必须去重，否则生成物编不过。
    ///
    /// 出处：ST 的 OTG_FS SVD（stm32f401/f407/f411/h743 四份都有）把 `INT` / `TSIZ` / `TXFSTS`
    /// 在同一地址上写了多遍 —— 生成的 `union { volatile uint32_t INT; volatile uint32_t INT; }`
    /// 会被 C 判成 `duplicate member`，整份 `registers.h` 编不过。
    #[test]
    fn same_name_registers_at_one_offset_are_deduplicated() {
        let svd = r#"<?xml version="1.0"?>
<device>
  <name>DUPS</name>
  <cpu><name>CM4</name><nvicPrioBits>4</nvicPrioBits></cpu>
  <peripherals>
    <peripheral>
      <name>OTG</name>
      <baseAddress>0x50000000</baseAddress>
      <registers>
        <register><name>DSTS</name><addressOffset>0x8</addressOffset><size>0x20</size></register>
        <register><name>INT</name><addressOffset>0x8</addressOffset><size>0x20</size></register>
        <register><name>INT</name><addressOffset>0x8</addressOffset><size>0x20</size></register>
        <register><name>INT</name><addressOffset>0x8</addressOffset><size>0x20</size></register>
        <register><name>TSIZ</name><addressOffset>0xC</addressOffset><size>0x20</size></register>
      </registers>
    </peripheral>
  </peripherals>
</device>"#;
        let d = parse_svd(svd).expect("解析成功");
        let h = generate_registers_h(&d).expect("生成成功");
        // 同一个名字只许出现一次（DSTS 与 INT 是**不同**名字、同偏移 ⇒ 合成 union）
        assert_eq!(h.matches("uint32_t INT;").count(), 1, "{h}");
        assert!(h.contains("union {"), "别名寄存器应合成匿名 union：{h}");
        assert!(h.contains("uint32_t DSTS;"), "{h}");
        // TSIZ 是另一个偏移、只出现一次 ⇒ 普通成员
        assert_eq!(h.matches("uint32_t TSIZ;").count(), 1, "{h}");
    }

    /// 时钟使能宏要按**模式**认，不能只认三个老名字。
    ///
    /// 出处：STM32F401 的 GPIO 时钟在 `AHB1ENR`（字段 `GPIOAEN`）、STM32G070 在 `IOPENR`、
    /// STM32H743 在 `AHB4ENR` —— 以前只认 APB2ENR/APB1ENR/AHBENR，这四份 SVD 生成出来
    /// **一个 GPIO 时钟位都没有**，芯片包驱动只能手抄位号。
    #[test]
    fn clock_enable_prefixes_cover_ahb_and_gpio_registers() {
        assert_eq!(
            clock_enable_prefix("RCC", "APB2ENR").as_deref(),
            Some("ZL_RCC_APB2EN_")
        );
        assert_eq!(
            clock_enable_prefix("RCC", "AHB1ENR").as_deref(),
            Some("ZL_RCC_AHB1EN_")
        );
        assert_eq!(
            clock_enable_prefix("RCC", "AHB4ENR").as_deref(),
            Some("ZL_RCC_AHB4EN_")
        );
        assert_eq!(
            clock_enable_prefix("RCC", "IOPENR").as_deref(),
            Some("ZL_RCC_IOPEN_")
        );
        assert_eq!(
            clock_enable_prefix("RCC", "APBENR1").as_deref(),
            Some("ZL_RCC_APBENR1_")
        );
        // GigaDevice：时钟单元叫 RCU、使能寄存器叫 APB2EN（字段 PAEN → `..._PA`）
        assert_eq!(
            clock_enable_prefix("RCU", "APB2EN").as_deref(),
            Some("ZL_RCU_APB2EN_")
        );
        assert_eq!(clock_enable_prefix("RCU", "GPIOA").as_deref(), None);
        assert_eq!(clock_enable_prefix("RCC", "ENRXYZ").as_deref(), None);
    }
}
