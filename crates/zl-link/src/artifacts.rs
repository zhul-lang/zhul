//! 产物格式转换：Intel HEX 与符号表 `.sym`。
//!
//! 为什么单独成模块：**zhul-simulation**（独立仿真运行时）的装载契约是
//! 「`app.elf` / `app.bin` / `app.hex` 三者之一 + 可选符号表」（见 `spec/abi-and-targets.md` §1.1），
//! 这三种格式与符号表的写法属于"对外契约"，放在一处便于对照规范与测试。

use crate::parse_elf;

/// 生成 Intel HEX（`:LLAAAATT…CC`）。
///
/// 两条容易写错的规则，这里都按标准来：
/// 1. **地址是 16 位偏移**，超出部分必须先用 **类型 04（扩展线性地址）** 记录声明高 16 位 ——
///    我们的 Flash 起始是 `0x08000000`，**必然**需要它；
/// 2. 每行校验和 = 该行所有字节（含长度、地址、类型、数据）之和的**二进制补码**低 8 位。
pub fn bin_to_hex(bytes: &[u8], origin: u32) -> String {
    const PER_LINE: usize = 16;
    let mut out = String::new();
    let mut upper = u32::MAX; // 哨兵：第一行一定先发一条类型 04
    for (i, chunk) in bytes.chunks(PER_LINE).enumerate() {
        let off = origin + (i * PER_LINE) as u32;
        let hi = off >> 16;
        if hi != upper {
            upper = hi;
            out.push_str(&record(4, 0, &[(hi >> 8) as u8, (hi & 0xFF) as u8]));
        }
        out.push_str(&record(0, (off & 0xFFFF) as u16, chunk));
    }
    out.push_str(":00000001FF\n"); // EOF 记录
    out
}

/// 一条 HEX 记录：`:` + 长度 + 地址 + 类型 + 数据 + 校验和。
fn record(ty: u8, addr: u16, data: &[u8]) -> String {
    let len = data.len() as u8;
    let mut sum = len as u32 + (addr >> 8) as u32 + (addr & 0xFF) as u32 + ty as u32;
    let mut line = format!(":{len:02X}{addr:04X}{ty:02X}");
    for b in data {
        sum += *b as u32;
        line.push_str(&format!("{b:02X}"));
    }
    let checksum = (0x100 - (sum & 0xFF)) & 0xFF;
    line.push_str(&format!("{checksum:02X}\n"));
    line
}

/// 把 Intel HEX 解析回（起始地址, 字节）。**只用于测试与自检**：写出去的东西要能读回来。
pub fn hex_to_bin(text: &str) -> Result<(u32, Vec<u8>), String> {
    let mut upper: u32 = 0;
    let mut base: Option<u32> = None;
    let mut out: Vec<u8> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let body = line
            .strip_prefix(':')
            .ok_or_else(|| format!("第 {} 行不以 : 开头", n + 1))?;
        let raw = (0..body.len() / 2)
            .map(|i| u8::from_str_radix(&body[i * 2..i * 2 + 2], 16))
            .collect::<Result<Vec<u8>, _>>()
            .map_err(|e| format!("第 {} 行不是十六进制：{e}", n + 1))?;
        if raw.len() < 5 {
            return Err(format!("第 {} 行太短", n + 1));
        }
        let len = raw[0] as usize;
        let addr = u16::from_be_bytes([raw[1], raw[2]]) as u32;
        let ty = raw[3];
        let data = &raw[4..4 + len];
        // 校验和：整行字节和应为 0
        let sum: u32 = raw.iter().map(|b| *b as u32).sum();
        if sum & 0xFF != 0 {
            return Err(format!("第 {} 行校验和不对", n + 1));
        }
        match ty {
            0 => {
                let a = (upper << 16) | addr;
                if base.is_none() {
                    base = Some(a);
                }
                let base_v = base.unwrap();
                let off = (a - base_v) as usize;
                if out.len() < off + data.len() {
                    out.resize(off + data.len(), 0);
                }
                out[off..off + data.len()].copy_from_slice(data);
            }
            4 => {
                upper = ((data[0] as u32) << 8) | data[1] as u32;
            }
            1 => break, // EOF
            _ => {}
        }
    }
    Ok((base.unwrap_or(0), out))
}

/// 生成 `.sym`（GDB/`nm` 习惯的格式：`地址 类型 名字`）。
///
/// 裸 BIN 场景没有 ELF 头可查符号，所以给一份纯文本；ELF 里也带符号表，
/// 交互式调试器两者都认。只列有意义的符号，跳过编译器的临时标签。
pub fn symbols_text(elf: &[u8]) -> Result<String, String> {
    let o = parse_elf(elf)?;
    let mut rows: Vec<(u32, String)> = Vec::new();
    for (name, addr) in &o.symbols {
        // 跳掉编译器生成的杂项：临时标签、以及地址为 0 的文件/未定义符号
        // （真实代码都在 Flash 里，地址不可能是 0）
        if name.is_empty() || name.starts_with('$') || name.starts_with(".L") || *addr == 0 {
            continue;
        }
        // 有大小的是函数（`T`），否则当作数据（`D`）——够调试器回显用了
        let kind = if o.symbol_sizes.get(name).copied().unwrap_or(0) > 0 {
            'T'
        } else {
            'D'
        };
        rows.push((*addr, format!("{addr:08X} {kind} {name}")));
    }
    rows.sort();
    let mut out = String::from("# zl 产物符号表（裸 BIN 场景给调试器回显函数名用）\n");
    for (_, line) in rows {
        out.push_str(&line);
        out.push('\n');
    }
    Ok(out)
}
