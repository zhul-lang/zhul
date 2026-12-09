//! **我们自己的 Intel HEX**（不调用 `objcopy` / `srec_cat` 等任何外部工具）。
//!
//! 记录格式（Intel HEX 规范）：`:` + 长度(1 B) + 地址(2 B 大端) + 类型(1 B) + 数据 + 校验和(1 B)；
//! 校验和 = 记录内**除冒号外**所有字节之和的二进制补码（`(0x100 - sum) & 0xFF`）。
//! 每条数据记录最多 16 字节；文件以 `:00000001FF` 结束。

/// 一行的最大数据字节数（Intel HEX 的惯例；也是本实现的固定值）。
pub const RECORD_LEN: usize = 16;

/// 造一条记录（`ty` 是记录类型：`00` 数据、`01` 结束）。
pub fn record(addr: u16, ty: u8, data: &[u8]) -> String {
    let mut bytes = Vec::with_capacity(5 + data.len());
    bytes.push(data.len() as u8);
    bytes.extend_from_slice(&addr.to_be_bytes());
    bytes.push(ty);
    bytes.extend_from_slice(data);
    let sum = bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b));
    let checksum = 0u8.wrapping_sub(sum);
    let mut out = String::from(":");
    for b in bytes {
        out.push_str(&format!("{b:02X}"));
    }
    out.push_str(&format!("{checksum:02X}"));
    out
}

/// 把 `origin` 起的一段机器码写成完整的 Intel HEX（含结束记录）。
pub fn intel_hex(origin: u16, code: &[u8]) -> String {
    let mut out = String::new();
    let mut addr = origin;
    for chunk in code.chunks(RECORD_LEN) {
        out.push_str(&record(addr, 0x00, chunk));
        out.push('\n');
        addr = addr.wrapping_add(chunk.len() as u16);
    }
    out.push_str(":00000001FF\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 手算：`:03 0000 00 02 00 80` ⇒ 和 = 03+00+00+00+02+00+80 = 0x85，补码 = 0x7B。
    #[test]
    fn record_checksum_is_the_twos_complement_of_the_byte_sum() {
        assert_eq!(
            record(0x0000, 0x00, &[0x02, 0x00, 0x80]),
            ":030000000200807B"
        );
    }

    /// 结束记录是固定的 `:00000001FF`。
    #[test]
    fn end_of_file_record_is_fixed() {
        assert_eq!(record(0x0000, 0x01, &[]), ":00000001FF");
    }

    /// 20 字节 → 16 + 4 两行，地址连续；每行整条字节和为 0。
    #[test]
    fn twenty_bytes_make_two_records_with_contiguous_addresses() {
        let code = vec![0xAA; 20];
        let hex = intel_hex(0x0030, &code);
        let lines: Vec<&str> = hex.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with(":10003000"));
        assert!(lines[1].starts_with(":04004000"));
        for line in &lines[..2] {
            let bytes: Vec<u8> = (1..line.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
                .collect();
            let sum = bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b));
            assert_eq!(sum, 0, "整条记录（含校验和）的和必须是 0：{line}");
        }
    }
}
