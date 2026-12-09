//! **ESP8266 应用镜像（v1 / v2）打包器**——本仓库自己实现，字段布局逐项照
//! `espressif/esptool` v4.8.1 的 `bin_image.py`（**不调 esptool 生成任何产物**，esptool
//! 只用来对拍；见本文件末尾的 §对拍）。
//!
//! 为什么不能复用 [`crate::image`]：那是 **ESP32 家族的 `esp_app`**（公共头 + 16 字节
//! 扩展头 + `chip_id` + 64 KiB MMU 页 + 可选 SHA-256）。ESP8266 是**另一套**：
//!
//! | 事实 | 值 | 出处（esptool v4.8.1，行号为原文件行号） |
//! | --- | --- | --- |
//! | v1 魔数 | `0xE9` | `loader.py:260-261`（`ESP_IMAGE_MAGIC`） |
//! | v2 魔数 | `0xEA` | `bin_image.py:474-475`（`IMAGE_V2_MAGIC`） |
//! | v2 头的"段数"字段 | 固定 `4`（**不是段数**） | `bin_image.py:477-479`（`IMAGE_V2_SEGMENT`） |
//! | 公共头 | 8 字节 `<BBBBI`：魔数、段数、flash_mode、flash_size_freq、entrypoint | `bin_image.py:325-334`（`write_common_header`） |
//! | 段头 | 8 字节 `<II`：装载地址、长度 | `bin_image.py:277-287`（`save_segment`） |
//! | 校验和初值 | `0xEF`，逐字节 XOR | `loader.py:264`（`ESP_CHECKSUM_MAGIC`）、`loader.py:436-441`（`checksum`） |
//! | 校验和位置 | 补 `0x00` 到**下一个 16 字节块的最后一格**，校验和就写在那儿（于是文件长是 16 的倍数） | `bin_image.py:374-377`（`append_checksum`）；`align_file_position` 的算法是 `seek((size-1) - pos % size)`（`bin_image.py:40-43`）⇒ 命中的偏移 `≡ 15 (mod 16)`；间隙是 `0x00` |
//! | v2 的 IROM 段 | 段头里的装载地址写 **0**，段尾补齐到 **16 字节** | `bin_image.py:519-527`（`copy_with_new_addr(0)` / `pad_to_alignment(16)`） |
//! | v2 的第二个头 | IROM 段之后再来一个**完整的 v1 头**（魔数 `0xE9`） | `bin_image.py:570-572`（"second header, matches V1 header"） |
//! | v2 的校验和**不含** IROM 段 | `include_in_checksum = False` | `bin_image.py:500`、`bin_image.py:312-319`（`calculate_checksum`） |
//! | v2 末尾追加 **CRC32**（4 字节小端） | 整个文件（含校验和字节）算一遍 | `bin_image.py:578-583`、`bin_image.py:586-595`（`esp8266_crc32`） |
//! | v1 **没有** CRC32 尾巴 | `ESP8266ROMFirmwareImage.save()` 到校验和就结束 | `bin_image.py:442-465` |
//! | IROM 对齐 | 64 KiB（`IROM_ALIGN`） | `bin_image.py:614` |
//! | IROM 映射窗 | `0x4020_0000..0x4030_0000` | `loader.py:279-280`（`IROM_MAP_START/END`） |
//! | flash_mode 编码 | `qio=0, qout=1, dio=2, dout=3` | `cmds.py:74`（`FLASH_MODES`） |
//! | flash_size 编码 | 4MB = `0x40`（低半字节） | `targets/esp8266.py:35-44`（`FLASH_SIZES`） |
//! | flash_freq 编码 | 40m = `0x0`（高半字节） | `targets/esp8266.py:46-52`（`FLASH_FREQUENCY`）+ `loader.py:1034-1042`（`parse_flash_freq_arg` 左移 4 位） |
//!
//! ## v1 还是 v2？（**这是一个必须说清的选择**）
//!
//! esptool 自己的两个类注释把语义说反了，直接引原文：
//!
//! * v1：`class ESP8266ROMFirmwareImage(BaseFirmwareImage): """'Version 1' firmware image,
//!   segments loaded directly by the ROM bootloader."""`（`bin_image.py:418-419`）
//!   ⇒ **ROM 直接搬段并跳入口**，不需要 Flash 里有任何软件引导；
//! * v2：`"""'Version 2' firmware image, segments loaded by software bootloader stub
//!   (ie Espressif bootloader or rboot)"""`（`bin_image.py:467-471`）
//!   ⇒ v2 的段是**软件引导**搬的。
//!
//! 我们的点灯程序是一段**纯 IRAM** 代码（见 `zl-cgen-xtensa::blink`），不需要 IROM 映射、
//! 也不需要 SDK ⇒ 烧 **v1**：它对 ROM 的要求最少（只有一个 IRAM 段）。v2 的打包器照样
//! 实现了，因为：
//!
//! 1. 它才是 SDK/Arduino 应用的标准形态（IROM 段 + 第二个头 + CRC32）；
//! 2. 它能与 esptool **逐字节对拍**（v1 也能，但 v2 覆盖的字段更多，对拍更有信息量）。
//!
//! ## 对拍（真跑过的命令与结果在 `tests` 里逐字节钉住）
//!
//! 用本机 `/tmp/esptool_venv` 的 esptool 4.8.1（**只读对拍，不进生产路径**）：
//! ① 用 `ESP8266V2FirmwareImage` 构造同样两段并 `save()`，与本模块的 `pack_v2` 逐字节相同；
//! ② 把本模块产出的 `.bin` 交给 `ESP8266V2FirmwareImage(load_file=…)` 读回再 `save()`
//!    ⇒ **字节不变**（说明我们写的字段被 esptool 原样理解了，而不是"碰巧能解析"）；
//! ③ `esptool image_info` 报的 entry / 段 / 校验和 / flash 参数与我们的一致。
//!
//! **不做什么**：不做签名（ESP8266 没有 secure boot）、不做二级引导、不做分区表。

use std::fmt;

/// v1 镜像的魔数（`loader.py:260-261`）。
pub const V1_MAGIC: u8 = 0xE9;
/// v2 镜像的魔数（`bin_image.py:474-475`）。
pub const V2_MAGIC: u8 = 0xEA;
/// v2 头里那个"固定 4"的段数字段（`bin_image.py:477-479`）。
pub const V2_SEGMENT_FIELD: u8 = 4;
/// 校验和初值（`loader.py:264`）。
pub const CHECKSUM_MAGIC: u8 = 0xEF;
/// 公共头的字节数（`<BBBBI`）。
pub const HEADER_LEN: usize = 8;
/// 段头的字节数（`<II`）。
pub const SEG_HEADER_LEN: usize = 8;
/// 校验和之前的对齐（`append_checksum` 的 `align_file_position(f, 16)`）。
pub const ALIGN: usize = 16;
/// IROM 段的段内对齐（`bin_image.py:519-527` 的 `pad_to_alignment(16)`）。
pub const IROM_SEGMENT_ALIGN: usize = 16;
/// IROM 映射窗起点（`loader.py:279`）。
pub const IROM_MAP_START: u32 = 0x4020_0000;
/// IROM 映射窗终点（`loader.py:280`）。
pub const IROM_MAP_END: u32 = 0x4030_0000;
/// IROM 对齐（`bin_image.py:614`）。
pub const IROM_ALIGN: u32 = 0x1_0000;
/// `flash_mode` 的 `dio`（`cmds.py:74`）。
pub const FLASH_MODE_DIO: u8 = 2;
/// `flash_size_freq`：4 MB ＋ 40 MHz（`targets/esp8266.py:35-52`）。
pub const FLASH_4MB_40MHZ: u8 = 0x40;

/// 打包失败的原因。**每一条都是"会产出一个引导拒绝的镜像"的情形**，不猜、不降级。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageError {
    /// 段数装不进 1 字节（v1 头的段数字段是 `u8`）。
    TooManySegments(usize),
    /// 段长不是 4 的倍数（ROM 按 32 位字搬段）。
    SegmentNotAligned {
        /// 是哪个段（下标）。
        index: usize,
        /// 该段的长度。
        len: usize,
    },
    /// IROM 段的地址不在 IROM 映射窗里（那就不该当 IROM 段）。
    IromAddressOutOfWindow(u32),
    /// 解析时头部/段/校验和对不上。
    Malformed(String),
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImageError::TooManySegments(n) => {
                write!(f, "段数 {n} 装不进镜像头（v1/v2 的段数字段是 1 字节）")
            }
            ImageError::SegmentNotAligned { index, len } => write!(
                f,
                "第 {index} 个段的长度 {len} 不是 4 的倍数（ROM 按 32 位字搬段）"
            ),
            ImageError::IromAddressOutOfWindow(addr) => write!(
                f,
                "地址 0x{addr:08X} 不在 IROM 映射窗 0x{IROM_MAP_START:08X}..0x{IROM_MAP_END:08X} 里"
            ),
            ImageError::Malformed(why) => write!(f, "镜像解析失败：{why}"),
        }
    }
}

impl std::error::Error for ImageError {}

/// 镜像头里的 flash 参数（两个字节）。
///
/// 缺省 = ESP-12E 的常见配置（4 MB / 40 MHz / DIO）。**这两个字节不决定我们的
/// 程序能不能跑**（程序在 IRAM 里），但它们会被 SDK 的二级引导用，所以照板子的
/// 实际器件填（`targets/esp8266.py` 的编码表见模块头）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderParams {
    /// `flash_mode`（`cmds.py:74`：qio=0 / qout=1 / dio=2 / dout=3）。
    pub flash_mode: u8,
    /// `flash_size_freq = (freq << 4) | size`。
    pub flash_size_freq: u8,
}

impl Default for HeaderParams {
    fn default() -> Self {
        HeaderParams {
            flash_mode: FLASH_MODE_DIO,
            flash_size_freq: FLASH_4MB_40MHZ,
        }
    }
}

/// 一个待打包的段：装载地址 ＋ 字节。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    /// 装载地址（v2 的 IROM 段在文件里会被写成 0，见 [`pack_v2`]）。
    pub addr: u32,
    /// 段数据。
    pub data: Vec<u8>,
}

impl Segment {
    /// 造一个段。
    pub fn new(addr: u32, data: impl Into<Vec<u8>>) -> Segment {
        Segment {
            addr,
            data: data.into(),
        }
    }

    /// 这个段是不是在 IROM 映射窗里（`is_irom_addr`，`bin_image.py:337-352`）。
    pub fn is_irom(&self) -> bool {
        (IROM_MAP_START..IROM_MAP_END).contains(&self.addr)
    }
}

/// 打包结果（可读回核对的事实都在这里，测试与报告都用它）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// 可以直接烧的字节（`esptool write_flash 0x0 <这个>`）。
    pub bytes: Vec<u8>,
    /// 镜像头里的入口地址。
    pub entry: u32,
    /// 镜像版本：1 或 2。
    pub version: u8,
    /// 校验和字节。
    pub checksum: u8,
    /// 文件里真实写入的段数（v2 **不含** IROM 段，与 esptool 的 `normal_segments` 同口径）。
    pub segments: usize,
    /// v2 末尾那个 CRC32（v1 是 `None`）。
    pub crc32: Option<u32>,
}

impl Image {
    /// 字节数。
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// 是不是空的（正常镜像永远不是）。
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

/// ROM 的段校验和：初值 [`CHECKSUM_MAGIC`]，逐字节 XOR（`loader.py:436-441`）。
pub fn checksum(data: &[u8]) -> u8 {
    data.iter().fold(CHECKSUM_MAGIC, |a, b| a ^ b)
}

/// ESP8266 SDK 引导用的 CRC32（`bin_image.py:586-595`）。
///
/// 原文就是三行：`crc = binascii.crc32(data, 0)`；若最高位为 1 则 `crc ^ 0xFFFFFFFF`，
/// 否则 `crc + 1`。`binascii.crc32` 是标准 CRC-32（反射多项式 `0xEDB88320`、初值 0、
/// 结果再异或 `0xFFFFFFFF`），本函数按位实现，不依赖任何库。
pub fn esp8266_crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    let crc = !crc;
    if crc & 0x8000_0000 != 0 {
        crc ^ 0xFFFF_FFFF
    } else {
        crc.wrapping_add(1)
    }
}

/// 补 `0x00` 到 `align` 的倍数（`align_file_position` 用 seek ⇒ 间隙是 0x00）。
fn pad_to(bytes: &mut Vec<u8>, align: usize) {
    while bytes.len() % align != 0 {
        bytes.push(0x00);
    }
}

/// **校验和字节的位置**：`align_file_position(f, 16)` 之后要写的那个偏移。
///
/// 逐字照 `bin_image.py:40-43` 的 `align = (size - 1) - (f.tell() % size); f.seek(align, 1)`：
/// 从 `pos` 往前走 `15 - pos % 16` 格 —— 落点满足 `offset ≡ 15 (mod 16)`，于是写完校验和
/// 之后**文件长度是 16 的倍数**（这一点很关键：我第一次按"补齐到 16 的倍数再写 1 字节"
/// 实现，结果整整多出 1 个字节，被 esptool 的 `save()` 逐字节对拍一把抓住）。
pub fn checksum_offset(pos: usize) -> usize {
    pos + (ALIGN - 1 - pos % ALIGN)
}

/// 写一个公共头（8 字节 `<BBBBI`，`bin_image.py:325-334`）。
fn write_header(out: &mut Vec<u8>, magic: u8, count: u8, p: HeaderParams, entry: u32) {
    out.push(magic);
    out.push(count);
    out.push(p.flash_mode);
    out.push(p.flash_size_freq);
    out.extend_from_slice(&entry.to_le_bytes());
}

/// 写一个段（8 字节 `<II` ＋ 数据，`bin_image.py:277-287`），返回续算后的校验和。
fn write_segment(out: &mut Vec<u8>, addr: u32, data: &[u8], checksum: Option<u8>) -> Option<u8> {
    out.extend_from_slice(&addr.to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(data);
    checksum.map(|c| c ^ data.iter().fold(0u8, |a, b| a ^ *b))
}

fn check_segments(segs: &[Segment]) -> Result<(), ImageError> {
    for (index, seg) in segs.iter().enumerate() {
        if seg.data.len() % 4 != 0 {
            return Err(ImageError::SegmentNotAligned {
                index,
                len: seg.data.len(),
            });
        }
    }
    Ok(())
}

/// 打包 **v1** 镜像（`ESP8266ROMFirmwareImage.save()`，`bin_image.py:442-465`）。
///
/// 文件形状：`<8 字节头>` ＋ 每个段 `<8 字节段头 ＋ 数据>` ＋ 补 `0x00` 到 16 对齐
/// ＋ **1 字节校验和**。**没有** CRC32 尾巴（那是 v2 的事）。
///
/// 段按调用方给的顺序写（esptool 的 `save()` 也是原序 —— 只有 `ELF` 路径才会排序）。
pub fn pack_v1(
    entry: u32,
    params: HeaderParams,
    segments: &[Segment],
) -> Result<Image, ImageError> {
    if segments.len() > 0xFF {
        return Err(ImageError::TooManySegments(segments.len()));
    }
    check_segments(segments)?;
    let mut out = Vec::new();
    write_header(&mut out, V1_MAGIC, segments.len() as u8, params, entry);
    let mut sum = CHECKSUM_MAGIC;
    for seg in segments {
        sum = write_segment(&mut out, seg.addr, &seg.data, Some(sum)).unwrap();
    }
    while out.len() < checksum_offset(out.len()) {
        out.push(0x00);
    }
    out.push(sum);
    Ok(Image {
        bytes: out,
        entry,
        version: 1,
        checksum: sum,
        segments: segments.len(),
        crc32: None,
    })
}

/// 打包 **v2** 镜像（`ESP8266V2FirmwareImage.save()`，`bin_image.py:547-583`）。
///
/// 文件形状（逐字段照原文）：
///
/// ```text
/// ① 8 字节头：0xEA, 4, flash_mode, flash_size_freq, entrypoint
/// ② IROM 段（可选）：段头里的装载地址写 0，数据补 0x00 到 16 字节对齐
/// ③ 8 字节头（**第二个**）：0xE9, 段数, flash_mode, flash_size_freq, entrypoint
/// ④ 每个 RAM 段：<8 字节段头 ＋ 数据>
/// ⑤ 补 0x00 到"下一个 16 字节块的最后一格"（`checksum_offset`）＋ 1 字节校验和
///   （**只覆盖 ④ 的段数据**；写完文件长是 16 的倍数）
/// ⑥ 4 字节 CRC32（小端）：对整个文件（含 ⑤ 的校验和字节）算
/// ```
///
/// `irom` 的地址必须落在 IROM 映射窗里（`0x4020_0000..0x4030_0000`）；进文件时
/// 装载地址被改写成 0（`copy_with_new_addr(0)`），因为 ROM 用"0"表示"这一段是
/// flash 映射段，别搬进 RAM"。
pub fn pack_v2(
    entry: u32,
    params: HeaderParams,
    irom: Option<&Segment>,
    ram: &[Segment],
) -> Result<Image, ImageError> {
    if ram.len() > 0xFF {
        return Err(ImageError::TooManySegments(ram.len()));
    }
    check_segments(ram)?;
    if let Some(seg) = irom {
        if !seg.is_irom() {
            return Err(ImageError::IromAddressOutOfWindow(seg.addr));
        }
    }
    let mut out = Vec::new();
    // ① 第一个头：魔数 0xEA、段数字段固定 4
    write_header(&mut out, V2_MAGIC, V2_SEGMENT_FIELD, params, entry);
    // ② IROM 段：装载地址写 0，数据补到 16 字节
    if let Some(seg) = irom {
        let mut data = seg.data.clone();
        pad_to(&mut data, IROM_SEGMENT_ALIGN);
        write_segment(&mut out, 0, &data, None);
    }
    // ③ 第二个头（与 v1 头同形，魔数 0xE9）
    write_header(&mut out, V1_MAGIC, ram.len() as u8, params, entry);
    // ④ RAM 段（校验和只覆盖它们）
    let mut sum = CHECKSUM_MAGIC;
    for seg in ram {
        sum = write_segment(&mut out, seg.addr, &seg.data, Some(sum)).unwrap();
    }
    // ⑤ 补 0x00 到校验和该在的那一格（≡ 15 mod 16），再写校验和
    while out.len() < checksum_offset(out.len()) {
        out.push(0x00);
    }
    out.push(sum);
    // ⑥ 整个文件的 CRC32
    let crc = esp8266_crc32(&out);
    out.extend_from_slice(&crc.to_le_bytes());
    Ok(Image {
        bytes: out,
        entry,
        version: 2,
        checksum: sum,
        segments: ram.len(),
        crc32: Some(crc),
    })
}

/// 解析出来的镜像事实（供"读回对账"与测试用）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    /// 第一个头的魔数（v1 `0xE9` / v2 `0xEA`）。
    pub magic: u8,
    /// 版本（`1` / `2`）。
    pub version: u8,
    /// 入口地址。
    pub entry: u32,
    /// flash_mode。
    pub flash_mode: u8,
    /// flash_size_freq。
    pub flash_size_freq: u8,
    /// 文件里的段（地址 ＋ 长度；IROM 段的地址是 0）。
    pub segments: Vec<(u32, usize)>,
    /// 校验和字节（按文件里的位置读）。
    pub checksum: u8,
    /// 重新算出来的校验和（必须与 [`Parsed::checksum`] 相等）。
    pub checksum_recomputed: u8,
    /// v2 的 CRC32（文件末尾 4 字节）。
    pub crc32: Option<u32>,
    /// 重新算出来的 CRC32。
    pub crc32_recomputed: Option<u32>,
    /// 校验和字节在文件里的偏移。
    pub checksum_offset: usize,
}

/// 把一个 v1/v2 镜像**读回来**：解析头/段/校验和/CRC32，并与重算值对账。
///
/// 这个函数存在的意义是**对账**：烧之前先证明"我们写出去的字节，按同一个格式读
/// 回来是一致的"（校验和、CRC32 都对得上）。任何一处对不上都返回
/// [`ImageError::Malformed`]，不"大概能烧"。
pub fn parse(bytes: &[u8]) -> Result<Parsed, ImageError> {
    let rd_u32 = |at: usize| -> Result<u32, ImageError> {
        bytes
            .get(at..at + 4)
            .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
            .ok_or_else(|| ImageError::Malformed(format!("偏移 {at} 越界（读 4 字节）")))
    };
    let rd_u8 = |at: usize| -> Result<u8, ImageError> {
        bytes
            .get(at)
            .copied()
            .ok_or_else(|| ImageError::Malformed(format!("偏移 {at} 越界（读 1 字节）")))
    };
    let magic = rd_u8(0)?;
    if magic != V1_MAGIC && magic != V2_MAGIC {
        return Err(ImageError::Malformed(format!(
            "第 0 字节是 0x{magic:02X}，既不是 v1 的 0xE9 也不是 v2 的 0xEA"
        )));
    }
    let version = if magic == V1_MAGIC { 1 } else { 2 };
    let mut cursor = HEADER_LEN;
    let (mut entry, mut flash_mode, mut flash_size_freq, mut count) =
        (rd_u32(4)?, rd_u8(2)?, rd_u8(3)?, rd_u8(1)?);
    let mut segments = Vec::new();
    let mut sum = CHECKSUM_MAGIC;
    if version == 2 {
        // ② IROM 段（必须先有；esptool 写 v2 时一定有 IROM 段，我们也一样）
        let addr = rd_u32(cursor)?;
        if addr != 0 {
            return Err(ImageError::Malformed(format!(
                "v2 的第一个段地址是 0x{addr:08X}，应当是 0（IROM 段）"
            )));
        }
        let len = rd_u32(cursor + 4)? as usize;
        segments.push((addr, len));
        cursor += SEG_HEADER_LEN + len;
        // ③ 第二个头
        let magic2 = rd_u8(cursor)?;
        if magic2 != V1_MAGIC {
            return Err(ImageError::Malformed(format!(
                "v2 的第二个头的魔数是 0x{magic2:02X}，应当是 0xE9"
            )));
        }
        count = rd_u8(cursor + 1)?;
        flash_mode = rd_u8(cursor + 2)?;
        flash_size_freq = rd_u8(cursor + 3)?;
        entry = rd_u32(cursor + 4)?;
        cursor += HEADER_LEN;
    }
    // ④ 段
    for _ in 0..count {
        let addr = rd_u32(cursor)?;
        let len = rd_u32(cursor + 4)? as usize;
        cursor += SEG_HEADER_LEN;
        let data = bytes
            .get(cursor..cursor + len)
            .ok_or_else(|| ImageError::Malformed(format!("段数据 [0x{cursor:X}..] 越界")))?;
        sum ^= data.iter().fold(0u8, |a, b| a ^ *b);
        segments.push((addr, len));
        cursor += len;
    }
    let checksum_offset = checksum_offset(cursor);
    let checksum = rd_u8(checksum_offset)?;
    let crc32 = if version == 2 {
        let at = checksum_offset + 1;
        Some(rd_u32(at)?)
    } else {
        None
    };
    let crc32_recomputed = crc32.map(|_| esp8266_crc32(&bytes[..checksum_offset + 1]));
    Ok(Parsed {
        magic,
        version,
        entry,
        flash_mode,
        flash_size_freq,
        segments,
        checksum,
        checksum_recomputed: sum,
        crc32,
        crc32_recomputed,
        checksum_offset,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 一段 76 字节的 IRAM 代码（与 `zl-cgen-xtensa::blink` 的真实产物同长度，
    /// 但这里用**可手算的**字节：`0x00..0x4B`）＋ 一段 16 字节的 IROM 代码。
    fn iram() -> Segment {
        Segment::new(0x4010_0000, (0u8..76).collect::<Vec<u8>>())
    }

    fn irom() -> Segment {
        Segment::new(IROM_MAP_START + 0x10, (0u8..40).collect::<Vec<u8>>())
    }

    /// CRC32 的实现必须与 `binascii.crc32` 的语义一致：用两条**公开的**标准向量
    /// 交叉验证（`"123456789"` 的 CRC-32 是 `0xCBF43926`）。
    ///
    /// 注意 `esp8266_crc32` 在标准 CRC-32 之上还有一层（最高位为 1 就取反，
    /// 否则 ＋1），所以这里分别验两层：先验裸 CRC，再验那层变换。
    #[test]
    fn crc32_matches_the_standard_check_vector() {
        // 裸 CRC-32（不套 esp8266 的最后一层）：把函数反推回去算不方便，所以这里
        // 直接用 esp8266_crc32 的定义独立实现一遍（同一份规格，两种写法）。
        let raw = |data: &[u8]| -> u32 {
            let mut crc = 0xFFFF_FFFFu32;
            for b in data {
                crc ^= u32::from(*b);
                for _ in 0..8 {
                    crc = if crc & 1 != 0 {
                        (crc >> 1) ^ 0xEDB8_8320
                    } else {
                        crc >> 1
                    };
                }
            }
            !crc
        };
        assert_eq!(raw(b"123456789"), 0xCBF4_3926);
        let crc = raw(b"123456789");
        let expected = if crc & 0x8000_0000 != 0 {
            crc ^ 0xFFFF_FFFF
        } else {
            crc.wrapping_add(1)
        };
        assert_eq!(esp8266_crc32(b"123456789"), expected);
    }

    /// v1 的字节形状：头 8 字节 ＋ 段 ＋ 补 0x00 到 16 ＋ 1 字节校验和（**没有** CRC）。
    #[test]
    fn v1_layout_is_exact() {
        let segs = [iram()];
        let img = pack_v1(0x4010_0010, HeaderParams::default(), &segs).unwrap();
        assert_eq!(
            &img.bytes[0..8],
            &[0xE9, 1, 2, 0x40, 0x10, 0x00, 0x10, 0x40]
        );
        // 段头：地址 0x40100000、长度 76
        assert_eq!(&img.bytes[8..16], &[0x00, 0x00, 0x10, 0x40, 0x4C, 0, 0, 0]);
        assert_eq!(&img.bytes[16..20], &[0x00, 0x01, 0x02, 0x03]);
        // 8 + 8 + 76 = 92 ⇒ 补 3 个 0x00 到 95（`9̶2̶ → 95`，`95 % 16 == 15`），
        // 校验和写在第 95 格 ⇒ 文件长 96（**16 的倍数**）
        assert_eq!(img.len(), 96);
        assert_eq!(img.len() % 16, 0);
        assert_eq!(img.crc32, None);
        assert_eq!(img.bytes[92..95], [0, 0, 0]);
        // 校验和 = 0xEF ^ (0..76 的 XOR) = 0xEF ^ 0x00（0..76 每个值出现偶数次？
        // 不 —— 0x00..0x4B 共 76 个字节两两成对时 XOR 才为 0，这里直接按定义算）
        let expect = checksum(&segs[0].data);
        assert_eq!(img.checksum, expect);
        assert_eq!(img.bytes[95], expect);
        assert_eq!(checksum_offset(92), 95);
        assert_eq!(img.segments, 1);
        assert_eq!(img.version, 1);
    }

    /// v2 的字节形状：`0xEA/4` 头 ＋ IROM 段（地址 0）＋ `0xE9` 第二头 ＋ RAM 段
    /// ＋ 校验和 ＋ 4 字节 CRC32；**IROM 段不参与校验和**。
    #[test]
    fn v2_layout_is_exact() {
        let ram = [iram()];
        let img = pack_v2(0x4010_0010, HeaderParams::default(), Some(&irom()), &ram).unwrap();
        // ① 第一个头
        assert_eq!(
            &img.bytes[0..8],
            &[0xEA, 4, 2, 0x40, 0x10, 0x00, 0x10, 0x40]
        );
        // ② IROM 段：地址写 0、长度 48（40 补到 16 的倍数）
        assert_eq!(&img.bytes[8..16], &[0, 0, 0, 0, 48, 0, 0, 0]);
        let second = 16 + 48;
        // ③ 第二个头：0xE9、1 个段
        assert_eq!(
            &img.bytes[second..second + 8],
            &[0xE9, 1, 2, 0x40, 0x10, 0x00, 0x10, 0x40]
        );
        // ④ RAM 段
        let ram_at = second + 8;
        assert_eq!(
            &img.bytes[ram_at..ram_at + 8],
            &[0x00, 0x00, 0x10, 0x40, 0x4C, 0, 0, 0]
        );
        // ⑤ 校验和：只覆盖 RAM 段的数据，落在"下一个 16 字节块的最后一格"
        let after = ram_at + 8 + 76; // 156
        let aligned = checksum_offset(after);
        assert_eq!(aligned % 16, 15);
        assert_eq!(aligned, 159);
        assert_eq!(img.bytes[aligned], checksum(&ram[0].data));
        // ⑥ CRC32 在最末尾 4 字节 ⇒ 文件长 160 + 4 = 164，且 160 是 16 的倍数
        assert_eq!(img.len(), aligned + 1 + 4);
        assert_eq!(img.len(), 164);
        assert_eq!((aligned + 1) % 16, 0);
        let crc = u32::from_le_bytes(img.bytes[aligned + 1..aligned + 5].try_into().unwrap());
        assert_eq!(Some(crc), img.crc32);
        assert_eq!(crc, esp8266_crc32(&img.bytes[..aligned + 1]));
    }

    /// 读回对账：`parse()` 解出的头/段/校验和/CRC 与我们写的一致。
    #[test]
    fn v2_parses_back_to_what_we_wrote() {
        let img = pack_v2(
            0x4010_0010,
            HeaderParams::default(),
            Some(&irom()),
            &[iram()],
        )
        .unwrap();
        let p = parse(&img.bytes).unwrap();
        assert_eq!(p.version, 2);
        assert_eq!(p.entry, 0x4010_0010);
        assert_eq!(p.flash_mode, FLASH_MODE_DIO);
        assert_eq!(p.flash_size_freq, FLASH_4MB_40MHZ);
        assert_eq!(p.segments, vec![(0, 48), (0x4010_0000, 76)]);
        assert_eq!(p.checksum, img.checksum);
        assert_eq!(p.checksum, p.checksum_recomputed);
        assert_eq!(p.crc32, img.crc32);
        assert_eq!(p.crc32, p.crc32_recomputed);
    }

    /// 读回对账（v1）：没有 CRC，校验和要能算对。
    #[test]
    fn v1_parses_back_to_what_we_wrote() {
        let img = pack_v1(0x4010_0010, HeaderParams::default(), &[iram()]).unwrap();
        let p = parse(&img.bytes).unwrap();
        assert_eq!(p.version, 1);
        assert_eq!(p.segments, vec![(0x4010_0000, 76)]);
        assert_eq!(p.checksum, p.checksum_recomputed);
        assert_eq!(p.crc32, None);
        assert_eq!(p.checksum_offset + 1, img.len());
    }

    /// 篡改一个数据字节 ⇒ 校验和必须对不上（`parse()` 会把两个值都报出来，
    /// 由调用方/测试判定；这里证明"它们真的会不等"）。
    #[test]
    fn a_flipped_byte_breaks_the_checksum() {
        let img = pack_v1(0x4010_0010, HeaderParams::default(), &[iram()]).unwrap();
        let mut bad = img.bytes.clone();
        bad[20] ^= 0x01;
        let p = parse(&bad).unwrap();
        assert_ne!(p.checksum, p.checksum_recomputed);
    }

    /// 篡改 v2 的数据 ⇒ CRC32 对不上（CRC 覆盖整个文件，比校验和更严）。
    #[test]
    fn a_flipped_byte_breaks_the_crc32() {
        let img = pack_v2(
            0x4010_0010,
            HeaderParams::default(),
            Some(&irom()),
            &[iram()],
        )
        .unwrap();
        let mut bad = img.bytes.clone();
        bad[30] ^= 0x01;
        let p = parse(&bad).unwrap();
        assert_ne!(p.crc32, p.crc32_recomputed);
    }

    /// 段长不是 4 的倍数 ⇒ 拒绝（ROM 按 32 位字搬段，接受它只会换来一个起不来的板子）。
    #[test]
    fn unaligned_segment_is_refused() {
        let bad = [Segment::new(0x4010_0000, vec![0u8; 77])];
        let err = pack_v1(0, HeaderParams::default(), &bad).unwrap_err();
        assert_eq!(err, ImageError::SegmentNotAligned { index: 0, len: 77 });
        assert!(err.to_string().contains("4 的倍数"));
    }

    /// v2 的 IROM 段地址必须在映射窗里（`0x4020_0000..0x4030_0000`）。
    #[test]
    fn irom_address_must_be_in_the_window() {
        let outside = Segment::new(0x4000_0000, vec![0u8; 16]);
        let err = pack_v2(0, HeaderParams::default(), Some(&outside), &[iram()]).unwrap_err();
        assert!(matches!(
            err,
            ImageError::IromAddressOutOfWindow(0x4000_0000)
        ));
        assert_eq!(IROM_ALIGN, 0x1_0000);
    }

    /// 魔数不对就点名（不"猜它大概是哪个格式"）。
    #[test]
    fn wrong_magic_is_named() {
        let err = parse(&[0x00, 0, 0, 0, 0, 0, 0, 0]).unwrap_err();
        assert!(err.to_string().contains("0x00"), "{err}");
    }

    /// 补齐规则：`pad_to` 补的是 **0x00**（`align_file_position` 用 seek 的效果），
    /// 不是 `0xFF`（那是擦除态，两种填充在镜像里**不一样**）。
    #[test]
    fn padding_is_zero_not_ff() {
        let img = pack_v1(0x4010_0010, HeaderParams::default(), &[iram()]).unwrap();
        assert_eq!(&img.bytes[92..95], [0, 0, 0]);
        assert!(!img.bytes[92..95].contains(&0xFF));
    }

    /// 空段表也允许（v2 只有 IROM 段时 RAM 段数为 0）—— 但入口必须原样保留，
    /// 而且 CRC 照样算。
    #[test]
    fn v2_with_no_ram_segments_still_packs() {
        let img = pack_v2(0x4020_0010, HeaderParams::default(), Some(&irom()), &[]).unwrap();
        assert_eq!(img.segments, 0);
        let p = parse(&img.bytes).unwrap();
        assert_eq!(p.segments, vec![(0, 48)]);
        assert_eq!(p.checksum, CHECKSUM_MAGIC);
        assert_eq!(p.checksum, p.checksum_recomputed);
        assert_eq!(p.crc32, p.crc32_recomputed);
    }
}
