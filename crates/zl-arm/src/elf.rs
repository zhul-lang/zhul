//! 最小 ELF32（小端、ARM）写出器：不依赖 assembler / linker。
//!
//! 同时写出程序头（`PT_LOAD`）与节头（`.isr_vector` / `.text` / `.shstrtab` / `.symtab`），
//! 因此 `objdump -d`、`nm`、以及我们自己的 `zl-link`（自研解析器）都能读。

/// 一段代码/数据。
pub struct Section {
    /// 段名（如 `.text`）。
    pub name: &'static str,
    /// 装载地址。
    pub addr: u32,
    /// 内容。
    pub data: Vec<u8>,
    /// 是否可执行（决定段标志）。
    pub exec: bool,
}

/// 符号（名字 + 地址 + 所在节 + 绑定/类型）。
#[derive(Debug, Clone)]
pub struct Symbol {
    /// 名字（映射符号 `$t`/`$d` 用局部绑定）。
    pub name: String,
    /// 地址。
    pub value: u32,
    /// `st_shndx`：所在节的下标（1 起；0 表示未定义）。
    pub section: u16,
    /// `st_info`：`(bind << 4) | type`；`0x12` = 全局函数，`0x00` = 局部未定型。
    pub info: u8,
}

impl Symbol {
    /// 全局函数符号。
    pub fn func(name: &str, value: u32, section: u16) -> Self {
        Self {
            name: name.to_string(),
            value,
            section,
            info: 0x12,
        }
    }

    /// ARM EABI 映射符号（`$t` = Thumb 代码，`$d` = 数据）。
    ///
    /// **必须是局部符号**，否则反汇编器仍按 ARM 指令解码 Thumb 字节。
    pub fn mapping(name: &str, value: u32, section: u16) -> Self {
        Self {
            name: name.to_string(),
            value,
            section,
            info: 0x00,
        }
    }
}

/// 写出可执行 ELF（`ET_EXEC`）。
pub fn write_executable(sections: &[Section], symbols: &[Symbol], entry: u32) -> Vec<u8> {
    const EHDR: usize = 52;
    const PHDR: usize = 32;
    const SHDR: usize = 40;

    // 布局：ELF 头 → 程序头 → 节数据 → 节头 → 字符串表
    let phnum = sections.len();
    let ph_off = EHDR;
    let data_off = ph_off + PHDR * phnum;
    let mut data: Vec<u8> = Vec::new();
    let mut phs: Vec<(u32, u32, u32, bool)> = Vec::new();
    let mut sec_offsets: Vec<(usize, u32)> = Vec::new(); // (节头下标, 数据偏移)
    for s in sections {
        let off = data_off + data.len();
        phs.push((off as u32, s.addr, s.data.len() as u32, s.exec));
        sec_offsets.push((0, off as u32));
        data.extend_from_slice(&s.data);
    }
    // 符号表（每项 16 字节；符号名先进字符串表）
    let mut strtab: Vec<u8> = vec![0];
    let mut sym_data: Vec<u8> = vec![0u8; 16]; // 空符号
    for sym in symbols {
        let name_off = strtab.len() as u32;
        strtab.extend_from_slice(sym.name.as_bytes());
        strtab.push(0);
        sym_data.extend_from_slice(&name_off.to_le_bytes());
        sym_data.extend_from_slice(&sym.value.to_le_bytes());
        sym_data.extend_from_slice(&0u32.to_le_bytes()); // size
        sym_data.push(sym.info);
        sym_data.push(0); // STV_DEFAULT
        sym_data.extend_from_slice(&sym.section.to_le_bytes());
    }
    // ELF 要求：局部符号排在全局符号之前，`sh_info` = 第一个全局符号的下标
    let local_count = 1 + symbols.iter().filter(|s| s.info >> 4 == 0).count();
    let sym_off = data_off + data.len();
    data.extend_from_slice(&sym_data);
    // 节名字符串表
    let mut shstr: Vec<u8> = vec![0];
    let mut name_offs: Vec<u32> = Vec::new();
    for s in sections {
        name_offs.push(shstr.len() as u32);
        shstr.extend_from_slice(s.name.as_bytes());
        shstr.push(0);
    }
    for extra in [".symtab", ".strtab", ".shstrtab"] {
        name_offs.push(shstr.len() as u32);
        shstr.extend_from_slice(extra.as_bytes());
        shstr.push(0);
    }
    let strtab_off = data_off + data.len();
    data.extend_from_slice(&strtab);
    let shstr_off = data_off + data.len();
    data.extend_from_slice(&shstr);

    let shnum = 1 + sections.len() + 3; // null + sections + symtab/strtab/shstrtab
    let sh_off = data_off + data.len();

    let mut out = Vec::new();
    // ── ELF 头 ──
    out.extend_from_slice(b"\x7fELF");
    out.push(1); // ELF32
    out.push(1); // 小端
    out.push(1); // EV_CURRENT
    out.extend_from_slice(&[0u8; 9]);
    out.extend_from_slice(&2u16.to_le_bytes()); // ET_EXEC
    out.extend_from_slice(&40u16.to_le_bytes()); // EM_ARM
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&entry.to_le_bytes());
    out.extend_from_slice(&(EHDR as u32).to_le_bytes());
    out.extend_from_slice(&(sh_off as u32).to_le_bytes());
    // EF_ARM_EABI_VER5：不设这个，反汇编器会把 Thumb 代码当成 ARM 指令
    out.extend_from_slice(&0x0500_0000u32.to_le_bytes()); // e_flags
    out.extend_from_slice(&(EHDR as u16).to_le_bytes());
    out.extend_from_slice(&(PHDR as u16).to_le_bytes());
    out.extend_from_slice(&(phnum as u16).to_le_bytes());
    out.extend_from_slice(&(SHDR as u16).to_le_bytes());
    out.extend_from_slice(&(shnum as u16).to_le_bytes());
    // 节头下标：0=null，1..n=各段，随后 symtab / strtab / shstrtab
    out.extend_from_slice(&((1 + sections.len() + 2) as u16).to_le_bytes()); // shstrndx

    // ── 程序头 ──
    for (off, addr, size, exec) in &phs {
        out.extend_from_slice(&1u32.to_le_bytes()); // PT_LOAD
        out.extend_from_slice(&off.to_le_bytes());
        out.extend_from_slice(&addr.to_le_bytes());
        out.extend_from_slice(&addr.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(if *exec { 5u32 } else { 4u32 }).to_le_bytes()); // R-X / R
        out.extend_from_slice(&4u32.to_le_bytes());
    }
    // ── 节数据 ──
    out.extend_from_slice(&data);

    // ── 节头 ──
    let shdr = |name: u32,
                ty: u32,
                flags: u32,
                addr: u32,
                off: u32,
                size: u32,
                link: u32,
                info: u32,
                align: u32,
                entsize: u32| {
        let mut v = Vec::new();
        v.extend_from_slice(&name.to_le_bytes());
        v.extend_from_slice(&ty.to_le_bytes());
        v.extend_from_slice(&flags.to_le_bytes());
        v.extend_from_slice(&addr.to_le_bytes());
        v.extend_from_slice(&off.to_le_bytes());
        v.extend_from_slice(&size.to_le_bytes());
        v.extend_from_slice(&link.to_le_bytes());
        v.extend_from_slice(&info.to_le_bytes());
        v.extend_from_slice(&align.to_le_bytes());
        v.extend_from_slice(&entsize.to_le_bytes());
        v
    };
    out.extend_from_slice(&shdr(0, 0, 0, 0, 0, 0, 0, 0, 0, 0)); // SHN_UNDEF
    for (i, s) in sections.iter().enumerate() {
        let flags = if s.exec { 0x6 } else { 0x2 }; // ALLOC|EXEC / ALLOC
        out.extend_from_slice(&shdr(
            name_offs[i],
            1, // PROGBITS
            flags,
            s.addr,
            sec_offsets[i].1,
            s.data.len() as u32,
            0,
            0,
            4,
            0,
        ));
    }
    let nsym = (sym_data.len() / 16) as u32;
    let _ = nsym;
    let symtab_index = 1 + sections.len();
    let strtab_index = symtab_index + 1;
    out.extend_from_slice(&shdr(
        name_offs[sections.len()],
        2, // SYMTAB
        0,
        0,
        sym_off as u32,
        sym_data.len() as u32,
        strtab_index as u32,
        local_count as u32, // 第一个全局符号的下标
        4,
        16,
    ));
    out.extend_from_slice(&shdr(
        name_offs[sections.len() + 1],
        3, // STRTAB
        0,
        0,
        strtab_off as u32,
        strtab.len() as u32,
        0,
        0,
        1,
        0,
    ));
    out.extend_from_slice(&shdr(
        name_offs[sections.len() + 2],
        3, // STRTAB（节名字表）
        0,
        0,
        shstr_off as u32,
        shstr.len() as u32,
        0,
        0,
        1,
        0,
    ));
    let _ = nsym;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_sections_and_symbols() {
        let elf = write_executable(
            &[
                Section {
                    name: ".isr_vector",
                    addr: 0x0800_0000,
                    data: vec![0u8; 64],
                    exec: false,
                },
                Section {
                    name: ".text",
                    addr: 0x0800_0040,
                    data: vec![0x70, 0x47],
                    exec: true,
                },
            ],
            &[Symbol::func("Reset_Handler", 0x0800_0040, 2)],
            0x0800_0040,
        );
        assert_eq!(&elf[0..4], b"\x7fELF");
        assert_eq!(elf[4], 1, "ELF32");
        assert_eq!(u16::from_le_bytes([elf[16], elf[17]]), 2, "ET_EXEC");
        assert_eq!(u16::from_le_bytes([elf[18], elf[19]]), 40, "EM_ARM");
        assert_eq!(
            u32::from_le_bytes([elf[24], elf[25], elf[26], elf[27]]),
            0x0800_0040,
            "入口"
        );
        // 段名可在字符串表里找到
        let hay = String::from_utf8_lossy(&elf);
        assert!(hay.contains(".isr_vector") && hay.contains(".text"));
        assert!(hay.contains("Reset_Handler"));
    }
}
