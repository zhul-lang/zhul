//! **Intel HEX**（自己算校验和，**不调 `objcopy` / `esptool` / `srec_cat`**）。
//!
//! 格式（Intel HEX 的公开定义，规则就这几条）：
//!
//! * 一条记录 = `:` + `LL`（数据字节数）+ `AAAA`（16 位地址，**大端**）+ `TT`（类型）
//!   + 数据 + `CC`（校验和）；
//! * 校验和 = **该记录除 `:` 与 `CC` 外所有字节之和的低 8 位的二补数**
//!   （等价说法：整条记录所有字节 —— 含 `CC` —— 相加 ≡ 0 (mod 256)）。
//!
//! 与 `zl-cgen-avr` 的 `hex.rs` 同一套校验和，只多了一种记录：**扩展线性地址**
//! （`TT = 04`，两个数据字节 = 高 16 位，大端）。ESP8266 的代码在
//! `0x4010_0000`（IRAM）或 `0x4020_0000`（Flash 映射窗），16 位地址装不下；
//! 地址 < 64 KiB 时**不产生** 04 记录，所以 AVR 那边的产物形状逐字节不变。
//!
//! 记录数据长度取 **16 字节**（Intel HEX 常见上限，也是 `avrdude` 的缺省）。

/// 每条数据记录的字节数（Intel HEX 允许 1..255；取 16 与 avrdude 的缺省一致）。
pub const RECORD_LEN: usize = 16;

/// 一条记录的校验和：**除 `:` 与校验和字节外所有字节之和的二补数**。
///
/// 单独一个函数是为了能对账：测试用「全记录求和 ≡ 0 (mod 256)」这条独立性质复核它。
pub fn checksum(bytes: &[u8]) -> u8 {
    let sum = bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b));
    0u8.wrapping_sub(sum)
}

/// 把一段字节编成 Intel HEX 文本（`origin` 是 32 位起始地址）。
///
/// 返回的文本每行以 `\n` 结尾，最后一行是 `:00000001FF`（EOF 记录）。
/// 高 16 位变化时先插一条 `TT = 04` 的扩展线性地址记录；高 16 位为 0 时不插
/// （与 `zl-cgen-avr` 的 16 位产物逐字节相同）。
pub fn intel_hex(code: &[u8], origin: u32) -> String {
    let mut out = String::new();
    let mut addr = origin;
    let mut pos = 0usize;
    // 没有 04 记录时，CPU 认为高 16 位是 0。
    let mut upper: u16 = 0;
    while pos < code.len() {
        let hi = (addr >> 16) as u16;
        if hi != upper {
            push_record(&mut out, 0, 0x04, &[(hi >> 8) as u8, (hi & 0xFF) as u8]);
            upper = hi;
        }
        // 一条记录**不许跨 64 KiB 边界**：16 位地址会在记录内部回绕。
        let room = 0x1_0000 - usize::from(addr as u16);
        let n = RECORD_LEN.min(room).min(code.len() - pos);
        push_record(&mut out, (addr & 0xFFFF) as u16, 0x00, &code[pos..pos + n]);
        pos += n;
        addr = addr.wrapping_add(n as u32);
    }
    // EOF 记录：长度 0、地址 0、类型 1 ⇒ 和 = 0x01 ⇒ 校验和 0xFF
    out.push_str(":00000001FF\n");
    out
}

/// 追加一条记录：`:` + 长度 + 16 位地址（大端）+ 类型 + 数据 + 校验和。
fn push_record(out: &mut String, addr: u16, kind: u8, data: &[u8]) {
    let mut rec: Vec<u8> = Vec::with_capacity(data.len() + 5);
    rec.push(data.len() as u8);
    rec.push((addr >> 8) as u8); // 高字节在前
    rec.push((addr & 0xFF) as u8);
    rec.push(kind);
    rec.extend_from_slice(data);
    let cc = checksum(&rec);
    out.push(':');
    for b in &rec {
        out.push_str(&format!("{b:02X}"));
    }
    out.push_str(&format!("{cc:02X}"));
    out.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 手算固定向量（与 AVR 的 `hex.rs` 同一个向量）：数据 `0C 94` @ 0x0000
    /// ⇒ 和 = 02+00+00+00+0C+94 = 0xA2 ⇒ 校验和 = 0x100 − 0xA2 = **0x5E**。
    #[test]
    fn hand_computed_record() {
        let s = intel_hex(&[0x0C, 0x94], 0);
        assert_eq!(s, ":020000000C945E\n:00000001FF\n");
    }

    /// 低地址（< 64 KiB）**不产生** 04 记录：与 AVR 的产物逐字节相同。
    #[test]
    fn low_origin_has_no_extended_record() {
        let s = intel_hex(&[0xAA; 17], 0x0100);
        let lines: Vec<&str> = s.lines().collect();
        assert_eq!(lines.len(), 3, "17 B ⇒ 16 + 1 + EOF");
        assert!(lines[0].starts_with(":10010000"), "{}", lines[0]);
        assert!(lines[1].starts_with(":01011000"), "{}", lines[1]);
        assert_eq!(lines[2], ":00000001FF");
    }

    /// 高地址（IRAM `0x4010_0000`）先出 `TT=04` 记录，再出数据记录。
    ///
    /// 04 记录手算：`02 00 00 04 40 10` 的和 = 0x56 ⇒ 校验和 `AA`
    /// ⇒ `:020000044010AA`；数据 `AA` @ 0x0000 ⇒ `:01000000AA55`。
    #[test]
    fn high_origin_emits_extended_linear_address() {
        let s = intel_hex(&[0xAA], 0x4010_0000);
        assert_eq!(s, ":020000044010AA\n:01000000AA55\n:00000001FF\n");
    }

    /// Flash 映射窗 `0x4020_0000` 的高 16 位是 `0x4020`。
    #[test]
    fn flash_window_origin_uses_4020() {
        let s = intel_hex(&[0xE9], 0x4020_0000);
        assert!(s.starts_with(":0200000440209A\n"), "{s}");
    }

    /// 跨 64 KiB 边界时在正确的位置再插一条 04 记录。
    #[test]
    fn crossing_64k_inserts_another_extended_record() {
        // origin 0xFFF8，32 字节 ⇒ 前 8 字节在 0xFFF8，后 24 字节跨到 0x10000。
        let s = intel_hex(&[0x55; 32], 0x0000_FFF8);
        let lines: Vec<&str> = s.lines().collect();
        assert_eq!(lines.len(), 5, "8B + 16B + 8B + 04 + EOF");
        assert!(lines[0].starts_with(":08FFF800"), "{}", lines[0]);
        assert_eq!(lines[1], ":020000040001F9");
        assert!(lines[2].starts_with(":10000000"), "{}", lines[2]);
        assert!(lines[3].starts_with(":08001000"), "{}", lines[3]);
    }

    /// 独立性质复核：每条记录（含 `CC`）逐字节相加 ≡ 0 (mod 256)。
    ///
    /// 这条性质与 [`checksum`] 的实现**互相独立**：实现写错了它就对不上。
    #[test]
    fn every_record_sums_to_zero_mod_256() {
        let code: Vec<u8> = (0..=255u8).collect();
        for origin in [0u32, 0x4010_0000, 0x0000_FFF8] {
            let s = intel_hex(&code, origin);
            for line in s.lines() {
                let hex = line.strip_prefix(':').expect("记录以 : 开头");
                assert_eq!(hex.len() % 2, 0, "十六进制字符成对：{line}");
                let bytes: Vec<u8> = (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                    .collect();
                let sum = bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b));
                assert_eq!(sum, 0, "记录求和应为 0 (mod 256)：{line}");
                // 长度字段与数据长度自洽
                let len = bytes[0] as usize;
                assert_eq!(bytes.len(), len + 5, "记录长度字段：{line}");
            }
        }
    }

    /// 空输入只出 EOF 记录（不产一条假的数据记录）。
    #[test]
    fn empty_input_is_just_eof() {
        assert_eq!(intel_hex(&[], 0), ":00000001FF\n");
        assert_eq!(intel_hex(&[], 0x4010_0000), ":00000001FF\n");
    }

    /// 校验和函数的边界：全 `0xFF` 的一字节 ⇒ 0x01；空 ⇒ 0x00。
    #[test]
    fn checksum_edges() {
        assert_eq!(checksum(&[]), 0x00);
        assert_eq!(checksum(&[0xFF]), 0x01);
        assert_eq!(checksum(&[0x01, 0x02]), 0xFD);
    }
}
