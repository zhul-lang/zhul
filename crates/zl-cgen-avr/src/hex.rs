//! **Intel HEX**（自己算校验和，**不调 `objcopy` / `avr-objcopy` / `srec_cat`**）。
//!
//! 格式（Intel HEX 的公开定义，两条规则就是全部）：
//!
//! * 一条记录 = `:` + `LL`（数据字节数）+ `AAAA`（16 位地址，**大端**）+ `TT`（类型）
//!   + 数据 + `CC`（校验和）；
//! * 校验和 = **该记录除 `:` 与 `CC` 外所有字节之和的低 8 位的二补数**
//!   （等价说法：整条记录所有字节 —— 含 `CC` —— 相加 ≡ 0 (mod 256)）。
//!
//! 只出两种记录：数据记录（`TT = 00`）与文件结束记录（`TT = 01`，地址 `0000`、长度 0）。
//! 记录长度取 **16 字节**（Intel HEX 的常见上限，也是 `avrdude` 的缺省；32 字节也可以，
//! 但 16 对老工具最稳）。

/// 每条数据记录的字节数（Intel HEX 允许 1..255；取 16 与 avrdude 的缺省一致）。
pub const RECORD_LEN: usize = 16;

/// 一条记录的校验和：**除 `:` 与校验和字节外所有字节之和的二补数**。
///
/// 单独一个函数是为了能对账：测试用"全记录求和 ≡ 0 (mod 256)"这条独立性质复核它。
pub fn checksum(bytes: &[u8]) -> u8 {
    let sum = bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b));
    0u8.wrapping_sub(sum)
}

/// 把一段字节编成 Intel HEX 文本（`origin` 是起始地址；**AVR 是 0x0000**）。
///
/// 返回的文本每行以 `\n` 结尾，最后一行是 `:00000001FF`（EOF 记录）。
pub fn intel_hex(code: &[u8], origin: u32) -> String {
    let mut out = String::new();
    let mut addr = origin;
    for chunk in code.chunks(RECORD_LEN) {
        let mut rec: Vec<u8> = Vec::with_capacity(chunk.len() + 5);
        rec.push(chunk.len() as u8);
        rec.push((addr >> 8) as u8); // 高字节在前
        rec.push((addr & 0xFF) as u8);
        rec.push(0x00); // 数据记录
        rec.extend_from_slice(chunk);
        let cc = checksum(&rec);
        out.push(':');
        for b in &rec {
            out.push_str(&format!("{b:02X}"));
        }
        out.push_str(&format!("{cc:02X}"));
        out.push('\n');
        addr = addr.wrapping_add(chunk.len() as u32);
    }
    // EOF 记录：长度 0、地址 0、类型 1 ⇒ 和 = 0x01 ⇒ 校验和 0xFF
    out.push_str(":00000001FF\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 手算固定向量：数据 `0C 94` @ 0x0000
    /// ⇒ 和 = 02+00+00+00+0C+94 = 0xA2 ⇒ 校验和 = 0x100 − 0xA2 = **0x5E**。
    #[test]
    fn hand_computed_record() {
        let s = intel_hex(&[0x0C, 0x94], 0);
        assert_eq!(s, ":020000000C945E\n:00000001FF\n");
    }

    /// 独立性质复核：每条记录（含 `CC`）逐字节相加 ≡ 0 (mod 256)。
    ///
    /// 这条性质与 [`checksum`] 的实现**互相独立**：实现写错了它就对不上。
    #[test]
    fn every_record_sums_to_zero_mod_256() {
        let code: Vec<u8> = (0..=255u8).collect();
        let s = intel_hex(&code, 0);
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

    /// 地址是**大端**两字节、且按块递增；最后一块可以是短块。
    #[test]
    fn addresses_are_big_endian_and_advance() {
        let s = intel_hex(&[0xAA; 17], 0x0100);
        let lines: Vec<&str> = s.lines().collect();
        assert_eq!(lines.len(), 3, "17 B ⇒ 16 + 1 + EOF");
        assert!(lines[0].starts_with(":10010000"), "{}", lines[0]);
        assert!(lines[1].starts_with(":01011000"), "{}", lines[1]);
        assert_eq!(lines[2], ":00000001FF");
    }

    /// 空输入只出 EOF 记录（不产一条假的数据记录）。
    #[test]
    fn empty_input_is_just_eof() {
        assert_eq!(intel_hex(&[], 0), ":00000001FF\n");
    }

    /// 校验和函数的边界：全 `0xFF` 的一字节 ⇒ 0x01；空 ⇒ 0x00。
    #[test]
    fn checksum_edges() {
        assert_eq!(checksum(&[]), 0x00);
        assert_eq!(checksum(&[0xFF]), 0x01);
        assert_eq!(checksum(&[0x01, 0x02]), 0xFD);
    }
}
