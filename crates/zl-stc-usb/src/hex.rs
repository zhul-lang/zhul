//! **Intel HEX 解析**（带校验和；只认 8051 能寻址的 16 位程序空间）。
//!
//! 为什么本 crate 自带一份：`zl probe flash` 的 STC USB-ISP 后端吃的是
//! **`zl build` 产出的 `app.hex`**（Intel HEX），而仓库里现有的 HEX 写出端在
//! `zl-cgen-8051` / `zl` 里，**没有可复用的读入端**（`zl/src/probe.rs` 的
//! `parse_hex_bytes` 只是把命令行里的 `0x1234` 转成数字，不是 HEX 文件解析）。
//! 这里按 Intel HEX 规范（Intel *Hexadecimal Object File Format Specification*
//! Rev. A，1988）实现，**每条记录都核校验和**，不对付。
//!
//! 支持与不支持都写清楚：
//!
//! * 支持：`00` 数据、`01` 文件结束、`02` 扩展段地址（`base = value << 4`）、
//!   `04` 扩展线性地址（`base = value << 16`）；
//! * 支持但忽略：`03` / `05` 起始地址记录（8051 的复位向量固定 `0000H`，
//!   起始地址记录对烧写没有意义 —— **忽略不等于接受它的语义**，报告里会记 `startRecords`）；
//! * **点名报错**：校验和不符、记录长度不符、未知记录类型、地址不连续（有洞）、
//!   数据超出 16 位程序空间、没有 `01` 结束记录、空文件。
//!
//! 不连续为什么要报错而不是补 `FF`：补洞会改变镜像形状（写成"用户没写过"的字节），
//! 这类"看起来成功了"的静默修补正是本仓库明令禁止的。要烧带洞的镜像，先自己 gap-fill。

/// 解析出来的一张镜像。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HexImage {
    /// 从 [`HexImage::origin`] 开始的连续字节。
    pub bytes: Vec<u8>,
    /// 最低地址（8051 程序空间里的绝对地址）。
    pub origin: u32,
    /// 数据记录条数。
    pub data_records: usize,
    /// 跳过的起始地址记录条数（`03` / `05`）。
    pub start_records: usize,
}

/// Intel HEX 解析失败的原因（每一条都点名到记录号/地址）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HexError {
    /// 某一行不是以 `:` 开头（`line` 从 1 开始）。
    Marker {
        /// 行号（1 起）。
        line: usize,
    },
    /// 记录太短（连 `:LLAAAATTCC` 都装不下）或长度字段与实际字节数不符。
    Length {
        /// 行号（1 起）。
        line: usize,
        /// 期望的字符数（不含 `:`）。
        want: usize,
        /// 实际字符数。
        got: usize,
    },
    /// 有非十六进制字符。
    Digit {
        /// 行号（1 起）。
        line: usize,
    },
    /// 校验和不符：`sum(所有字节) & 0xFF` 必须是 0。
    Checksum {
        /// 行号（1 起）。
        line: usize,
        /// 实际的和（低 8 位）。
        sum: u8,
    },
    /// 不认识的记录类型。
    RecordType {
        /// 行号（1 起）。
        line: usize,
        /// 记录类型字节。
        kind: u8,
    },
    /// 地址不连续（下一条数据记录没有接在上一条后面）。
    Gap {
        /// 行号（1 起）。
        line: usize,
        /// 上一段结束后的地址。
        want: u32,
        /// 这一条数据记录的起始地址。
        got: u32,
    },
    /// 数据超出 16 位程序空间（8051 只能寻址 `0000H..FFFFH`）。
    Address {
        /// 行号（1 起）。
        line: usize,
        /// 出界的绝对地址。
        at: u32,
    },
    /// 没有 `01` 结束记录（文件被截断）。
    NoEof,
    /// 一条数据记录都没有。
    Empty,
}

impl std::fmt::Display for HexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HexError::Marker { line } => write!(f, "第 {line} 行不是以 ':' 开头"),
            HexError::Length { line, want, got } => write!(
                f,
                "第 {line} 行长度不符：记录头声明需要 {want} 个十六进制字符，实际 {got} 个"
            ),
            HexError::Digit { line } => write!(f, "第 {line} 行有非十六进制字符"),
            HexError::Checksum { line, sum } => write!(
                f,
                "第 {line} 行校验和不符：全部字节之和的低 8 位是 {sum:02X}，应为 00"
            ),
            HexError::RecordType { line, kind } => {
                write!(
                    f,
                    "第 {line} 行的记录类型 {kind:02X} 不认识（只认 00/01/02/03/04/05）"
                )
            }
            HexError::Gap { line, want, got } => write!(
                f,
                "第 {line} 行的数据记录从 0x{got:04X} 开始，但上一段结束在 0x{want:04X} —— \
                 镜像有洞（本后端不替你补洞，先 gap-fill 再烧）"
            ),
            HexError::Address { line, at } => write!(
                f,
                "第 {line} 行的数据落在 0x{at:08X}，超出 8051 的 16 位程序空间 0000H..FFFFH"
            ),
            HexError::NoEof => write!(f, "没有 `01` 结束记录（文件被截断）"),
            HexError::Empty => write!(f, "一条数据记录都没有"),
        }
    }
}

fn hex_digit(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// 解析 Intel HEX 文本。
pub fn parse(text: &str) -> Result<HexImage, HexError> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut origin: u32 = 0;
    let mut next: Option<u32> = None;
    let mut base: u32 = 0;
    let mut data_records = 0usize;
    let mut start_records = 0usize;
    let mut saw_eof = false;

    for (idx, raw) in text.lines().enumerate() {
        let line = idx + 1;
        let s = raw.trim();
        if s.is_empty() {
            continue;
        }
        let Some(body) = s.strip_prefix(':') else {
            return Err(HexError::Marker { line });
        };
        // 最短的记录是 `:00000001FF`（11 个字符）。
        if body.len() < 10 {
            return Err(HexError::Length {
                line,
                want: 10,
                got: body.len(),
            });
        }
        // 先按声明长度校验字符数，再解数字（顺序反了会报"长度不符"而不是"校验和不符"）。
        let Some(count) = hex_digit(body.as_bytes()[0])
            .zip(hex_digit(body.as_bytes()[1]))
            .map(|(h, l)| (h << 4 | l) as usize)
        else {
            return Err(HexError::Digit { line });
        };
        let want = 2 * (count + 5);
        if body.len() != want {
            return Err(HexError::Length {
                line,
                want,
                got: body.len(),
            });
        }
        let mut rec = Vec::with_capacity(count + 5);
        for i in 0..(count + 5) {
            let hi = hex_digit(body.as_bytes()[i * 2]).ok_or(HexError::Digit { line })?;
            let lo = hex_digit(body.as_bytes()[i * 2 + 1]).ok_or(HexError::Digit { line })?;
            rec.push(hi << 4 | lo);
        }
        let sum = rec.iter().fold(0u8, |a, b| a.wrapping_add(*b));
        if sum != 0 {
            return Err(HexError::Checksum { line, sum });
        }
        let kind = rec[3];
        let addr = u32::from(rec[1]) << 8 | u32::from(rec[2]);
        let data = &rec[4..4 + count];
        match kind {
            0x00 => {
                let at = base + addr;
                if let Some(want_at) = next {
                    if at != want_at {
                        return Err(HexError::Gap {
                            line,
                            want: want_at,
                            got: at,
                        });
                    }
                } else {
                    origin = at;
                }
                let end = at + count as u32;
                if end > 0x1_0000 {
                    return Err(HexError::Address { line, at: end - 1 });
                }
                bytes.extend_from_slice(data);
                next = Some(end);
                data_records += 1;
            }
            0x01 => {
                saw_eof = true;
                break;
            }
            0x02 => {
                if count != 2 {
                    return Err(HexError::Length {
                        line,
                        want: 2 * (count + 5),
                        got: body.len(),
                    });
                }
                base = (u32::from(data[0]) << 8 | u32::from(data[1])) << 4;
            }
            0x04 => {
                if count != 2 {
                    return Err(HexError::Length {
                        line,
                        want: 2 * (count + 5),
                        got: body.len(),
                    });
                }
                base = (u32::from(data[0]) << 8 | u32::from(data[1])) << 16;
            }
            0x03 | 0x05 => {
                // 起始地址记录：8051 的复位向量固定 0000H，对烧写没有意义。
                start_records += 1;
            }
            other => return Err(HexError::RecordType { line, kind: other }),
        }
    }

    if !saw_eof {
        return Err(HexError::NoEof);
    }
    if bytes.is_empty() {
        return Err(HexError::Empty);
    }
    Ok(HexImage {
        bytes,
        origin,
        data_records,
        start_records,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 真机要烧的那份：`cargo run -p zl-cgen-8051 --example blink8051` 的输出。
    ///
    /// 期望：**79 B**、起始 `0x0000`、5 条数据记录（16+16+16+16+15）、1 条 EOF。
    const BLINK: &str = "\
:10000000020030000000000000000002004C000070
:1000100000000000000000000000000000000000E0
:1000200000000000000000000000000000000000D0
:100030004392015391FE5389F0438E80758CA275D3
:0F0040008A40D28CD2A9D2AFD29080FEC2903229
:00000001FF
";

    #[test]
    fn parses_the_blink8051_hex_byte_for_byte() {
        let image = parse(BLINK).unwrap();
        assert_eq!(image.bytes.len(), 79);
        assert_eq!(image.origin, 0);
        assert_eq!(image.data_records, 5);
        assert_eq!(image.start_records, 0);
        // 复位向量（`02003000` = LJMP 0030H）与最后一条 `C29032`。
        assert_eq!(&image.bytes[..4], &[0x02, 0x00, 0x30, 0x00]);
        assert_eq!(&image.bytes[76..], &[0xC2, 0x90, 0x32]);
    }

    #[test]
    fn bad_checksum_is_named_with_the_line() {
        // 把第 1 行最后一个字节 70 改成 71。
        let text = BLINK.replacen(
            "020030000000000000000002004C000070",
            "020030000000000000000002004C000071",
            1,
        );
        match parse(&text) {
            Err(HexError::Checksum { line, sum }) => {
                assert_eq!(line, 1);
                assert_eq!(sum, 0x01);
            }
            other => panic!("期望 checksum 错误，得到 {other:?}"),
        }
    }

    #[test]
    fn gap_and_missing_eof_are_named() {
        // 第二条记录跳 0x10 个字节 → 有洞。
        let gap = ":0100000000FF\n:0100200000DF\n:00000001FF\n";
        match parse(gap) {
            Err(HexError::Gap { want, got, .. }) => {
                assert_eq!(want, 1);
                assert_eq!(got, 0x20);
            }
            other => panic!("期望 gap 错误，得到 {other:?}"),
        }
        assert_eq!(parse(":0100000000FF\n"), Err(HexError::NoEof));
    }

    #[test]
    fn extended_linear_address_is_applied() {
        // `:020000040001F9` 把基址设成 0x00010000，下一条数据落在 0x00010002。
        let text = ":020000040001F9\n:0100020042BB\n:00000001FF\n";
        match parse(text) {
            Err(HexError::Address { at, .. }) => assert_eq!(at, 0x1_0002),
            other => panic!("期望超 16 位地址，得到 {other:?}"),
        }
    }
}
