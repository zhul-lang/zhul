//! ESP 应用镜像打包（**本仓库自己实现**，字段布局逐项照 `espressif/esptool`）。
//!
//! 为什么在这里：`app.bin`（`objcopy -O binary` 的语义）**不是** ESP32 家族能启动的东西 ——
//! ROM/二级引导要的是带头部、段表、校验和（与可选 SHA-256）的**应用镜像**。
//! 格式是 espressif 的事实标准，所以实现照抄官方实现，而不是照抄文档或凭记忆。
//!
//! **依据来源（逐项）**：`espressif/esptool` 仓的 `esptool/bin_image.py`
//! （本仓库实测用的版本：pip 装的 **esptool 4.7.0**；行号按该版本的 `bin_image.py`）：
//!
//! | 本文件的东西 | esptool 的对应 | 行（4.7.0） |
//! | --- | --- | --- |
//! | `ESP_IMAGE_MAGIC = 0xE9` | `ESPLoader.ESP_IMAGE_MAGIC`（`loader.py`） | `loader.py:238` |
//! | `ESP_CHECKSUM_MAGIC = 0xEF` | `ESPLoader.ESP_CHECKSUM_MAGIC`（`loader.py`） | `loader.py:241` |
//! | 校验和 = 逐字节 XOR，初值 0xEF | `ESPLoader.checksum()` | `loader.py:393` |
//! | 公共头 8 字节 `<BBBBI` | `write_common_header` / `load_common_header` | 295 / 246 |
//! | 扩展头 16 字节（wp_pin / 驱动 / chip_id / rev / 保留 4 / append_digest） | `EXTENDED_HEADER_STRUCT_FMT = "<BBBBHBHH" + "B"*4 + "B"` + `save_extended_header` | 591 / 1046 |
//! | 段表项 8 字节 `<II>`（装载地址 + 长度） | `save_segment` | 337 |
//! | 校验和写在前 16 字节对齐处、占 1 字节 | `append_checksum` | 374 |
//! | 头里的段数**含填充段**，最后回填 | `save()` 里 `f.seek(1); f.write(bytes([total_segments]))` | 973 |
//! | flash 段（IROM/DROM）按 64 KB 对齐、RAM 段最后写 | `save()` 的 `get_alignment_data_needed` 与主循环 | 822 / 888 |
//! | 填充优先"借用" RAM 段的前若干字节（**保留原地址**，剩余部分地址前移） | `ram_segments[0].split_image(pad_len)` / `split_image()` | `792-804` / `134-144` |
//! | SHA-256 覆盖"校验和之前 + 校验和字节"，附在末尾 32 字节 | `save()` 末段 | 985 |
//! | `is_flash_addr` = IROM ∪ DROM | `ESP32FirmwareImage.is_flash_addr` | 767 |
//! | IROM `0x4200_0000..0x4280_0000`、DROM `0x3C00_0000..0x3C80_0000` | `ESP32C3ROM.IROM_MAP_*` / `DROM_MAP_*` | `targets.py` |
//! | `IMAGE_CHIP_ID = 5`（ESP32-C3） | `ESP32C3ROM.IMAGE_CHIP_ID` | `targets.py` |
//! | `WP_PIN_DISABLED = 0xEE` | `ESP32FirmwareImage.WP_PIN_DISABLED` | 722 |
//! | `IROM_ALIGN = 65536` | `ESP32FirmwareImage.IROM_ALIGN` | 725 |
//! | 段长必须是 4 的倍数、段数 ≤ 16 | `save_segment` / `verify` | 337 / 265 |
//! | **真段（addr != 0）在构造时就补齐到 4 字节**（长度字段是补齐后的长度，补零也计入校验和）| `ImageSegment.__init__` 的 `if self.addr != 0: self.pad_to_alignment(4)` | 110–116 |
//!
//! **不做什么**：不做二级引导、不做分区表、不做签名（`secure_pad`）——
//! 那三样要么需要链接 ESP-IDF 的 bootloader（跨仓库二进制依赖），要么需要私钥；
//! 应用镜像之外的事交给官方 `esptool`（它只是 host 侧的烧写/校验工具，与 `clang` 同地位）。

use zl_link::ElfSegment;
use zl_pkg::sha256;

/// ESP 应用镜像的魔数（`loader.py:238`）。
pub const ESP_IMAGE_MAGIC: u8 = 0xE9;
/// 校验和的初值（`loader.py:241`）。
pub const ESP_CHECKSUM_MAGIC: u8 = 0xEF;
/// `wp_pin` 的"忽略"取值（`bin_image.py:722`）。
pub const WP_PIN_DISABLED: u8 = 0xEE;
/// 段数上限（`bin_image.py:265`，超了 esptool 直接拒绝）。
pub const MAX_SEGMENTS: usize = 16;
/// 一个段表项的长度。
pub const SEG_HEADER_LEN: usize = 8;
/// 公共头 + 扩展头。
pub const HEADER_LEN: usize = 8 + 16;
/// 附在末尾的 SHA-256 摘要长度。
pub const SHA256_DIGEST_LEN: usize = 32;

/// 打包一个 ESP 应用镜像所需的全部参数（**每个字段都有来源，见模块头**）。
///
/// **这里只有数值、没有芯片名**：`chip_id` / 窗口 / MMU 页对齐都由芯片包的
/// `[image.esp_app]` 给（`zl_pkg::ChipImageEsp`），内核不做"按名字查表"
/// ——加一颗芯片是加一份 `chip.toml`，不改这个文件（见 `docs/14` 的分层决策）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EspImageConfig {
    /// `chip_id` 写进扩展头（`IMAGE_CHIP_ID`）。
    pub chip_id: u16,
    /// 公共头的 `flash_mode` 字节。
    ///
    /// **为什么可以写 0**：应用镜像的头里这两个字节**不被 ROM 使用**（ROM 只处理二级引导），
    /// 二级引导从它自己的头部取 SPI 参数；esptool 自己 `elf2image` 也只是把它写成
    /// 命令行给的值（`cmds.py: elf2image` 的 `image.flash_mode = FLASH_MODES[args.flash_mode]`，
    /// 缺省 `qio` = 0，见 `__init__.py` 的 `--flash_mode` 默认值）。
    pub flash_mode: u8,
    /// `flash_size | flash_freq` 一个字节（应用镜像里同样不被 ROM 使用）。
    ///
    /// 0 = 1 MB / 40 MHz，正是 esptool `elf2image` 的缺省（`FLASH_SIZES['1MB'] = 0`、
    /// `parse_flash_freq_arg(None) = 0`）。
    pub flash_size_freq: u8,
    /// 是否在末尾附 SHA-256（esptool 的 `append_digest`，缺省 true）。
    pub append_digest: bool,
    /// flash 映射窗口（IROM ∪ DROM）；落在这里的段按 MMU 页对齐。
    pub flash_windows: [(u32, u32); 2],
    /// flash 段的 MMU 页对齐（esptool 的 `IROM_ALIGN`；每颗芯片各自一个数）。
    pub mmu_page_align: u32,
}

impl EspImageConfig {
    /// 该地址是否落在 flash 映射窗口内（`is_flash_addr`）。
    fn is_flash_addr(&self, addr: u32) -> bool {
        self.flash_windows
            .iter()
            .any(|(lo, hi)| addr >= *lo && addr < *hi)
    }
}

/// 一个待打包的段（地址 + 数据）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seg {
    /// 装载地址。
    pub addr: u32,
    /// 段数据（真段会被补齐到 4 字节，与 esptool `ImageSegment` 一致）。
    pub data: Vec<u8>,
}

/// 打包结果（含可读回核对的事实，测试与报告都用它）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EspImage {
    /// 镜像字节（可直接 `esptool write_flash` 烧的那个文件）。
    pub bytes: Vec<u8>,
    /// 入口地址（= ELF 的 `e_entry`）。
    pub entry: u32,
    /// 头里回填的段数（**含填充段**）。
    pub segment_count: usize,
    /// 校验和字节。
    pub checksum: u8,
    /// 真实写入的非填充段（顺序与文件里一致）。
    pub input_segments: usize,
}

/// 打包 ESP 应用镜像。
///
/// `load_segments` 是 ELF 的 `PT_LOAD`（`p_paddr` = LMA、`p_filesz` = 文件中的字节数）；
/// `filesz == 0` 的（`.bss`）不进镜像 —— 它们上电时由启动代码清零，不是"要烧的字节"。
///
/// 失败（而不是产出一个引导会拒绝的镜像）的三种情形：段数超 [`MAX_SEGMENTS`]、
/// ELF 里一个可装载段都没有。（段长不是 4 的倍数**不**是失败：按 esptool 语义补零到 4 字节。）
pub fn pack_esp_app_image(
    load_segments: &[ElfSegment],
    elf: &[u8],
    cfg: &EspImageConfig,
) -> Result<EspImage, String> {
    let entry = zl_link::entry_point(elf).ok_or_else(|| "ELF 没有入口地址".to_string())?;
    let mut segs: Vec<Seg> = Vec::new();
    for s in load_segments {
        if s.kind != 1 || s.filesz == 0 {
            continue;
        }
        let start = s.offset as usize;
        let end = start + s.filesz as usize;
        let data = elf
            .get(start..end)
            .ok_or_else(|| format!("程序头指向的数据越界（0x{start:X}..0x{end:X}）"))?;
        segs.push(Seg {
            addr: s.lma,
            data: data.to_vec(),
        });
    }
    if segs.is_empty() {
        return Err("ELF 里没有可装载段（PT_LOAD 且 filesz > 0）".to_string());
    }
    segs.sort_by_key(|s| s.addr);
    pack_segments(&segs, entry, cfg)
}

/// 一个 ELF **节**（`SHT_PROGBITS` 等，够 esptool 的口径用）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElfSection {
    /// 节名（原样字节，`\0` 结尾已去掉）。
    pub name: Vec<u8>,
    /// `sh_type`。
    pub kind: u32,
    /// `sh_addr`（esptool 的口径里它当 LMA 用）。
    pub addr: u32,
    /// 数据在文件中的偏移（`sh_offset`）。
    pub offset: u32,
    /// `sh_size`。
    pub size: u32,
}

/// 读 ELF 的**节表**（`e_shoff` / `e_shentsize` / `e_shnum` / `e_shstrndx`）。
///
/// 只取 esptool `ELFFile._read_sections()` 认的那几种（`PROGBITS` / `INITARRAY` / `FINIARRAY`）、
/// 且 `sh_addr != 0 && sh_size > 0` 的节 —— **节名取得到**（用 `shstrndx` 那张字串表）。
pub fn parse_sections(elf: &[u8]) -> Vec<ElfSection> {
    const PROGBITS: u32 = 1;
    const INITARRAY: u32 = 0x0E;
    const FINIARRAY: u32 = 0x0F;
    if elf.len() < 52 {
        return Vec::new();
    }
    let u16_at = |o: usize| u16::from_le_bytes([elf[o], elf[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([elf[o], elf[o + 1], elf[o + 2], elf[o + 3]]);
    let shoff = u32_at(32) as usize;
    let shentsize = u16_at(46) as usize;
    let shnum = u16_at(48) as usize;
    let shstrndx = u16_at(50) as usize;
    // esptool 要求节头正好 0x28 字节（`LEN_SEC_HEADER`）；这里按"至少 40 字节"取，
    // 因为节头是固定 40 字节起始布局，多出来的扩展字段不影响前 24 字节。
    // `shstrndx` 越界会让下面的取串表读越界 —— 那是**坏 ELF**，不是崩溃的理由
    if shentsize < 40 || shnum == 0 || shstrndx >= shnum || shoff + shnum * shentsize > elf.len() {
        return Vec::new();
    }
    let entry = |i: usize| -> (u32, u32, u32, u32, u32) {
        let o = shoff + i * shentsize;
        (
            u32_at(o),      // sh_name
            u32_at(o + 4),  // sh_type
            u32_at(o + 12), // sh_addr
            u32_at(o + 16), // sh_offset
            u32_at(o + 20), // sh_size
        )
    };
    let (_, _, _, str_off, str_size) = entry(shstrndx);
    let strtab = elf
        .get(str_off as usize..(str_off as usize + str_size as usize))
        .unwrap_or(&[]);
    let mut out = Vec::new();
    for i in 0..shnum {
        let (name_off, kind, addr, offset, size) = entry(i);
        if !matches!(kind, PROGBITS | INITARRAY | FINIARRAY) || addr == 0 || size == 0 {
            continue;
        }
        let name = {
            let s = &strtab[(name_off as usize).min(strtab.len())..];
            let end = s.iter().position(|&b| b == 0).unwrap_or(s.len());
            s[..end].to_vec()
        };
        out.push(ElfSection {
            name,
            kind,
            addr,
            offset,
            size,
        });
    }
    out
}

/// 按 **esptool `elf2image` 的缺省口径**（读 ELF 的**节**，不是程序头）打包一个镜像。
///
/// **为什么二级引导要用这个口径**：IDF 自己就是这么做的 ——
/// `components/esptool_py/project_include.cmake:32-36` 给 `elf2image` 传的参数只有
/// `--flash_mode/--flash_freq/--flash_size`（**没有** `--use_segments`），
/// 所以 `bootloader.bin` 是按**节**打的。逐条对应的原文（esptool 4.7.0
/// `esptool/bin_image.py`）：
///
/// * 只认 `SHT_PROGBITS(1)` / `SHT_INITARRAY(0x0E)` / `SHT_FINIARRAY(0x0F)`，且 `lma != 0 && size > 0`
///   —— `ELFFile._read_sections()`；
/// * **每个"真"段按 4 字节补齐**（`ImageSegment.__init__`：`if self.addr != 0: self.pad_to_alignment(4)`）
///   —— 这条很关键：真实的 IDF 二级引导里有 **1850 字节**的 IRAM 节，不补就打不出来；
/// * **相邻节合并**（`merge_adjacent_segments()`：同类内存且 `next.addr == elem.addr + len(elem.data)`）；
/// * **`.dram0.bootdesc` 提到 RAM 段最前**（`save()`：`For the bootloader image … So bootdesc will be
///   at the very top of the binary at 0x20 offset`）；
/// * 之后与 [`pack_segments`] 同一条路（flash 段页对齐、RAM 段跟在后面、校验和、附加 SHA-256）。
pub fn pack_esp_image_from_sections(elf: &[u8], cfg: &EspImageConfig) -> Result<EspImage, String> {
    let entry = zl_link::entry_point(elf).ok_or_else(|| "ELF 没有入口地址".to_string())?;
    let sections = parse_sections(elf);
    if sections.is_empty() {
        return Err("ELF 里没有可用的节（PROGBITS 且 addr != 0、size > 0）".to_string());
    }
    // 内存类型：只为"相邻节能不能合并"服务（esptool 的 `get_memory_type()`）。
    // **简化的地方要说出来**：这里只分"IROM 窗口 / DROM 窗口 / 其它"三档；
    // 对 ESP32-C3 的真实产物没有影响（DRAM 与 IRAM 的窗口不邻接），而且
    // `crates/zl/tests/esp_boot_chain.rs` 里与 `esptool elf2image` **逐字节对账**兜底。
    let mem_type = |addr: u32| -> u8 {
        if (cfg.flash_windows[0].0..cfg.flash_windows[0].1).contains(&addr) {
            0
        } else if (cfg.flash_windows[1].0..cfg.flash_windows[1].1).contains(&addr) {
            1
        } else {
            2
        }
    };
    let mut segs: Vec<Seg> = Vec::new();
    let mut i = sections.len();
    // 与 esptool 一样**从后往前**合并（`merge_adjacent_segments()` 的注释：反过来做最容易）
    while i > 0 {
        i -= 1;
        let s = &sections[i];
        let end = s.offset as usize + s.size as usize;
        let data = elf
            .get(s.offset as usize..end)
            .ok_or_else(|| format!("节的数据越界（0x{:X}..0x{end:X}）", s.offset))?;
        let mut cur = Seg {
            addr: s.addr,
            data: data.to_vec(),
        };
        if let Some(next) = segs.first_mut() {
            if next.addr == cur.addr + cur.data.len() as u32
                && mem_type(next.addr) == mem_type(cur.addr)
            {
                cur.data.extend_from_slice(&next.data);
                *next = cur;
                continue;
            }
        }
        segs.insert(0, cur);
    }
    // 每个"真"段补到 4 字节（`ImageSegment.__init__`）
    for s in &mut segs {
        while s.data.len() % 4 != 0 {
            s.data.push(0);
        }
    }
    // `.dram0.bootdesc` 提到 RAM 段最前（esptool `save()` 的二级引导专用那一段）
    if let Some(pos) = sections.iter().position(|s| s.name == b".dram0.bootdesc") {
        let addr = sections[pos].addr;
        let mut boot: Vec<Seg> = Vec::new();
        let mut rest: Vec<Seg> = Vec::new();
        for s in segs {
            if s.addr == addr && boot.is_empty() {
                boot.push(s);
            } else {
                rest.push(s);
            }
        }
        boot.extend(rest);
        segs = boot;
    }
    pack_segments(&segs, entry, cfg)
}

/// 同上，但直接收"地址 + 数据"（测试与别的调用方用）。
pub fn pack_segments(
    segments: &[Seg],
    entry: u32,
    cfg: &EspImageConfig,
) -> Result<EspImage, String> {
    // ① 分流（`save()` 里 flash_segments / ram_segments 那两段推导式）
    let mut flash: Vec<Seg> = segments
        .iter()
        .filter(|s| cfg.is_flash_addr(s.addr))
        .cloned()
        .collect();
    let mut ram: Vec<Seg> = segments
        .iter()
        .filter(|s| !cfg.is_flash_addr(s.addr))
        .cloned()
        .collect();
    flash.sort_by_key(|s| s.addr);
    ram.sort_by_key(|s| s.addr);

    // ①.5 真段（addr != 0）补齐到 4 字节 —— **这是 esptool 的行为**：
    // `ImageSegment.__init__` 里 `if self.addr != 0: self.pad_to_alignment(4)`，
    // 段长字段写的是补齐后的长度，补的零也进校验和。少了这一步，只要代码长度
    // 不是 4 的倍数，产出的镜像就与 `esptool elf2image` 逐字节不一致（实测：265 B 的
    // S3 代码，esptool 写 268，我们写 265）。
    for seg in flash.iter_mut().chain(ram.iter_mut()) {
        if seg.addr != 0 && seg.data.len() % 4 != 0 {
            seg.data.resize(seg.data.len().div_ceil(4) * 4, 0);
        }
    }

    // ② 同一个 64 KB MMU 页里不许有两个 flash 段（`save()` 的检查）
    if flash.len() > 1 {
        let mut last = flash[0].addr;
        for s in &flash[1..] {
            if s.addr / cfg.mmu_page_align == last / cfg.mmu_page_align {
                return Err(format!(
                    "0x{:08X} 与 0x{:08X} 落在同一个 {} KB 的 flash 映射页里，\
                     无法生成二进制（esptool 会拒绝：请调整链接脚本或合并段）",
                    s.addr,
                    last,
                    cfg.mmu_page_align / 1024
                ));
            }
            last = s.addr;
        }
    }

    let mut out: Vec<u8> = Vec::new();
    // ③ 公共头（段数先占位，最后回填 —— 与 esptool 一样，这个字节不进校验和）
    let total_guess = segments.len().min(255) as u8;
    out.push(ESP_IMAGE_MAGIC);
    out.push(total_guess);
    out.push(cfg.flash_mode);
    out.push(cfg.flash_size_freq);
    out.extend_from_slice(&entry.to_le_bytes());
    // ④ 扩展头（`save_extended_header`；字段与字节偏移逐条对上
    //    `EXTENDED_HEADER_STRUCT_FMT = "<BBBBHBHH" + "B"*4 + "B"`：
    //    [0] wp_pin [1] clk|q [2] d|cs [3] hd|wp [4:6] chip_id(H) [6] min_rev
    //    [7:9] min_rev_full(H) [9:11] max_rev_full(H) [11:15] 保留 [15] append_digest）
    out.push(WP_PIN_DISABLED);
    out.push(0); // clk_drv | q_drv
    out.push(0); // d_drv | cs_drv
    out.push(0); // hd_drv | wp_drv
    out.extend_from_slice(&cfg.chip_id.to_le_bytes());
    out.push(0); // min_rev（legacy；esptool 缺省 0）
    out.extend_from_slice(&[0u8; 2]); // min_rev_full（esptool 缺省 0）
    // max_rev_full：esptool 的 `--max-rev-full` **缺省就是 65535**（`__init__.py:439`），
    // 而不是 0 —— 写成 0 会被引导理解成"只接受 0 修订"。这条是拿 esptool 的输出
    // 逐字节比对时发现的（唯一的差异就是这两个字节）。
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&[0u8; 4]); // 保留 4 字节
    out.push(u8::from(cfg.append_digest));
    debug_assert_eq!(out.len(), HEADER_LEN);

    let mut checksum = ESP_CHECKSUM_MAGIC;
    let mut count = 0usize;

    // ⑤ flash 段：每段都要让"写完下一个段表项之后"的文件位置 ≡ 段地址（mod 64 KB）
    //
    // **循环结构逐行对应 `bin_image.py` 4.8.1 `save()` 的 `while len(flash_segments) > 0:`
    // （`:792`）**：一轮要么写填充、要么写一个 flash 段；填充**优先借用 RAM 段**
    // （`ram_segments[0].split_image(pad_len)`，`:797`），一个 RAM 段不够就**再来一轮**
    // 借下一个 —— 所以这里**不能**写成"一次补齐"。
    //
    // 这一条踩过一个让 ESP32-C3 应用镜像**跑不起来**的真缺陷：原先写成"一次补齐"
    // （借到的字节后面补零到 `pad_len`）且填充段的地址**写死 0** ⇒ `.dram0.data`
    // （9080 B，`0x3FC89400`）的初值全被搬进一个 `addr = 0` 的填充段，段表里再也不出现
    // `0x3FC89400`。而二级引导把 `load_addr < 0x10000000` 的段当填充**跳过**
    // （esp-idf v5.1.4 `components/bootloader_support/src/esp_image_format.c:782-788`）
    // ⇒ DRAM 初值永不加载 ⇒ 应用起不来。
    //
    // **`split_image()` 的语义（4.8.1 `:134-144`）**：切出去的填充段**保留原地址**，
    // 剩下的字节留在原段里、地址**前移 `split_len`**：
    // ```python
    // result.data = self.data[:split_len]   # 填充段：原地址 + 前 split_len 字节
    // self.data  = self.data[split_len:]    # 原段：剩下的字节
    // self.addr += split_len                #        地址 += split_len
    // ```
    // 所以镜像里**不该有**"地址 0 的填充段"—— 只有"没有 RAM 段可借"时才走
    // `ImageSegment(0, b"\x00" * pad_len, …)`（`:801`）那一支。
    //
    // 空段先摘掉：`split_image` 对空数据会切出一个 0 字节段，那会让下面的循环原地打转
    // （esptool 那边由"段都来自 `size > 0` 的节/程序头"保证，这里显式挡住）。
    ram.retain(|s| !s.data.is_empty());
    while !flash.is_empty() {
        let pad_len = alignment_pad(out.len(), flash[0].addr, cfg.mmu_page_align);
        if pad_len > 0 {
            let (pad_addr, pad_data) = if !ram.is_empty() && pad_len > SEG_HEADER_LEN {
                let take = pad_len.min(ram[0].data.len());
                let data = ram[0].data[..take].to_vec();
                let addr = ram[0].addr;
                ram[0].data.drain(..take);
                ram[0].addr = ram[0].addr.wrapping_add(pad_len as u32);
                if ram[0].data.is_empty() {
                    ram.remove(0);
                }
                (addr, data)
            } else {
                // `ImageSegment(0, b"\x00" * pad_len, f.tell())`（`:801`）：没有 RAM 段可借
                (0, vec![0u8; pad_len])
            };
            checksum = write_segment(&mut out, pad_addr, &pad_data, checksum);
            count += 1;
        } else {
            let seg = flash.remove(0);
            checksum = write_segment(&mut out, seg.addr, &seg.data, checksum);
            count += 1;
        }
    }
    // ⑥ flash 段写完，再写剩下的 RAM 段（没有对齐要求）
    for seg in &ram {
        checksum = write_segment(&mut out, seg.addr, &seg.data, checksum);
        count += 1;
    }
    if count > MAX_SEGMENTS {
        return Err(format!(
            "段数 {count} 超过 esptool 的上限 {MAX_SEGMENTS}（通常是链接脚本太碎）"
        ));
    }

    // ⑦ 校验和：**落在 16 的倍数位置上**（`append_checksum` → `align_file_position(f, 16)`
    //    之后写 1 字节）。对齐量必须逐字照 esptool 的算法：
    //    `align = (size - 1) - (f.tell() % size)`，然后 `seek(align, 1)` ——
    //    它跳过的字节数**包含**那一个校验和字节（所以正好落在边界上）。
    //    这里踩过坑：写成"补到 16 的倍数再写"会多出 1 字节，读回时 `read_checksum()`
    //    读到的就是 0，而后面附的 SHA-256 也会被读偏一个字节
    //    （esptool 会同时报 `Checksum: 00 (invalid - calculated …)` 与
    //    `Validation hash: … (invalid)`，而两个值其实都对）。
    let align_skip = (16 - 1) - (out.len() % 16);
    if align_skip > 0 {
        out.resize(out.len() + align_skip, 0);
    }
    out.push(checksum);
    let image_length = out.len();
    debug_assert_eq!(image_length % 16, 0, "写完校验和之后长度必须回到 16 的倍数");

    // ⑧ 回填段数（**含填充段**；这一步在算 SHA-256 之前，与 esptool 一致）
    out[1] = count as u8;

    // ⑨ 附加 SHA-256：覆盖"校验和之前 + 校验和字节"，即 `image_length` 个字节
    if cfg.append_digest {
        let d = sha256::digest(&out[..image_length]);
        out.extend_from_slice(&d);
    }

    Ok(EspImage {
        bytes: out,
        entry,
        segment_count: count,
        checksum,
        input_segments: segments.len(),
    })
}

/// 写一个段：8 字节段表项（地址 + 长度）+ 数据，返回新的校验和。
///
/// 对应 `bin_image.py: save_segment`（277-286）—— 它写进文件的是 `segment.addr`
/// 与**数据的长度**。填充段的地址**不是 0**：`split_image()` 切出来的填充段保留
/// 被借用 RAM 段的原地址（见 [`pack_segments`] 的 ⑤ 那段注释）；只有"没有 RAM 段可借"
/// 时才写 `addr = 0` 的全零填充。
fn write_segment(out: &mut Vec<u8>, addr: u32, data: &[u8], mut checksum: u8) -> u8 {
    out.extend_from_slice(&addr.to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(data);
    for b in data {
        checksum ^= *b;
    }
    checksum
}

/// 还需要多少字节的填充，才能让"下一个段表项之后"的文件位置与段地址同余（mod 64 KB）。
///
/// 逐行对应 `bin_image.py:save()` 里的 `get_alignment_data_needed`（822）：
/// ```text
/// align_past = (segment.addr % IROM_ALIGN) - SEG_HEADER_LEN
/// pad_len = (IROM_ALIGN - (f.tell() % IROM_ALIGN)) + align_past
/// if pad_len == 0 or pad_len == IROM_ALIGN: return 0
/// pad_len -= SEG_HEADER_LEN
/// if pad_len < 0: pad_len += IROM_ALIGN
/// ```
///
/// **`pad_len == IROM_ALIGN` 的那一支今天不可达**（文件位置在写完公共头时已经是 24，
/// 永远不可能是 64 KB 的倍数），保留它是为了与 esptool 的分支逐条对应 ——
/// 这也是为什么这里不做 `% (2 * IROM_ALIGN)` 这种"聪明"的改写。
fn alignment_pad(pos: usize, addr: u32, mmu_page_align: u32) -> usize {
    let align = mmu_page_align as usize;
    // esptool 的 `align_past` 可以是负数（`addr % IROM_ALIGN < SEG_HEADER_LEN`），
    // Python 的整数不会溢出而 Rust 会 —— 所以这里用**回绕算术**模拟它的语义，
    // 与后面那句 `if pad_len < 0: pad_len += IROM_ALIGN` 一起构成同一套判定。
    let align_past = (addr as usize % align).wrapping_sub(SEG_HEADER_LEN);
    let pad = (align - (pos % align)).wrapping_add(align_past);
    if pad == 0 || pad == align {
        return 0;
    }
    let pad = pad.wrapping_sub(SEG_HEADER_LEN);
    if (pad as isize) < 0 {
        pad.wrapping_add(align)
    } else {
        pad
    }
}

/// 计算镜像的校验和（用于校验器：与 [`pack_segments`] 的输出对照）。
///
/// 对应 `bin_image.py: calculate_checksum`（374）—— **只累加段数据**，
/// 初值 `ESP_CHECKSUM_MAGIC`；这里的实现读的是**已打包的字节流**，
/// 与 esptool 读回时走的是同一条路（因此能验证"写进去的"与"算出来的"一致）。
pub fn checksum_of_segments(segs: &[(u32, Vec<u8>)]) -> u8 {
    let mut c = ESP_CHECKSUM_MAGIC;
    for (_, d) in segs {
        for b in d {
            c ^= *b;
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ESP32-C3 的镜像参数（**测试夹具**：这些数字与
    /// `packages/chip/espressif/esp32c3/chip.toml` 的 `[image.esp_app]` 一一对应）。
    ///
    /// 为什么测试里可以写死：本文件测的是**格式实现**（对照 esptool）
    /// —— 真链路「包配置 → 产物」由 `zl --test esp_image` / `hal_esp32c3` 覆盖。
    fn c3_cfg() -> EspImageConfig {
        EspImageConfig {
            chip_id: 5,
            flash_mode: 0,
            flash_size_freq: 0,
            append_digest: true,
            flash_windows: [(0x4200_0000, 0x4280_0000), (0x3C00_0000, 0x3C80_0000)],
            mmu_page_align: 65536,
        }
    }

    fn seg(addr: u32, data: &[u8]) -> Seg {
        Seg {
            addr,
            data: data.to_vec(),
        }
    }

    /// 魔数、入口、段数、校验和：四项都能从字节里读回来（不靠"实现自己说它对"）。
    #[test]
    fn header_fields_are_where_esptool_reads_them() {
        let a = seg(0x4200_0000, &[1, 2, 3, 4, 5, 6, 7, 8]);
        let b = seg(0x3FC8_0000, &[0xAA, 0xBB, 0xCC, 0xDD]);
        let img = pack_segments(&[a, b], 0x4200_0000, &c3_cfg()).expect("打包");
        assert_eq!(img.bytes[0], ESP_IMAGE_MAGIC);
        assert_eq!(img.bytes[1] as usize, img.segment_count);
        assert_eq!(
            u32::from_le_bytes([img.bytes[4], img.bytes[5], img.bytes[6], img.bytes[7]]),
            0x4200_0000
        );
        // 扩展头：wp_pin 关闭、chip_id = 5（ESP32-C3）
        assert_eq!(img.bytes[8], WP_PIN_DISABLED);
        assert_eq!(
            u16::from_le_bytes([img.bytes[12], img.bytes[13]]),
            c3_cfg().chip_id
        );
        // 扩展头的**最后一个字节**（偏移 23）是 append_digest 标志
        assert_eq!(img.bytes[23], 1);
        // 校验和字节：写在"摘要之前的最后一个字节"（16 对齐处），且与按段数据
        // **独立**累加的结果一致（不读实现自己的中间量）。
        let n = img.bytes.len() - SHA256_DIGEST_LEN;
        assert_eq!(n, img.bytes.len() - SHA256_DIGEST_LEN);
        // 校验和字节**正好落在 16 对齐处**（esptool 的 `read_checksum` 用它定位：
        // `align_file_position(f, 16)` 之后 `f.read(1)`）
        // esptool 的 `read_checksum`：跳到下一个 16 的倍数再读 1 字节 ⇒
        // 校验和字节在 `index % 16 == 15`，写完它之后长度才是 16 的倍数
        assert_eq!(n % 16, 0, "写完校验和之后长度应是 16 的倍数");
        assert_eq!(img.bytes[n - 1], img.checksum);
        let expect = checksum_of_segments(&[
            (0x4200_0000, vec![1, 2, 3, 4, 5, 6, 7, 8]),
            // 对齐填充段：**借用 RAM 段的前 4 字节**（地址是 RAM 段的原地址，不是 0），
            // 剩下的 65492 字节才是零填充（esptool 此时只借了 4 字节，因为段的长度就这么多）
            (0x3FC8_0000, {
                let mut v = vec![0xAA, 0xBB, 0xCC, 0xDD];
                v.resize(65496, 0);
                v
            }),
            // RAM 段的 4 个字节被借走之后就没有独立段表项了（esptool `split_image` 后
            // `ram_segments[0].data` 为空 ⇒ `pop(0)`）；校验和只加一遍
        ]);
        assert_eq!(img.checksum, expect);
    }

    /// 段数据在镜像里逐字节可见：flash 段按 64 KB 对齐，RAM 段跟在后面。
    ///
    /// 读法照 esptool 的 `load_segment`：`<II>`（地址, 长度）+ 数据，按**头里写的段数**走。
    #[test]
    fn segments_are_page_aligned_and_data_is_present() {
        let text: Vec<u8> = (0..64u32).map(|i| i as u8).collect();
        let ram = vec![0x11u8, 0x22, 0x33, 0x44];
        let img = pack_segments(
            &[seg(0x4200_0000, &text), seg(0x3FC8_0000, &ram)],
            0x4200_0000,
            &c3_cfg(),
        )
        .expect("打包");
        // 第一个 flash 段（地址 0x42000000）在文件里的位置由**对齐公式**决定：
        // 读回时它的数据起点必须与 0x42000000 同余（mod 64 KB），见下面的循环断言。
        // 因此这里不写死"紧跟头部"，而是按段表走一遍。
        // 按段表读回来：每个段的地址/长度都在，flash 段的地址与页对齐关系成立
        let mut pos = 24usize;
        let mut segs: Vec<(u32, Vec<u8>)> = Vec::new();
        for _ in 0..img.segment_count {
            let addr = u32::from_le_bytes([
                img.bytes[pos],
                img.bytes[pos + 1],
                img.bytes[pos + 2],
                img.bytes[pos + 3],
            ]);
            let len = u32::from_le_bytes([
                img.bytes[pos + 4],
                img.bytes[pos + 5],
                img.bytes[pos + 6],
                img.bytes[pos + 7],
            ]) as usize;
            pos += 8;
            segs.push((addr, img.bytes[pos..pos + len].to_vec()));
            pos += len;
        }
        // text 段必须原样出现（地址 + 数据都对）
        assert!(segs.iter().any(|(a, d)| *a == 0x4200_0000 && *d == text));
        // RAM 段的 4 个字节**必须真的在镜像里**。注意它未必是"独立的一段"：
        // 对齐填充会借用 RAM 段的前若干字节（esptool 的 `split_image`），
        // 借用之后那段就不再有独立段表项 —— 所以这里查的是**字节在不在**，
        // 不是"有没有那一项"（写死后者会与 esptool 的行为冲突）。
        let all: Vec<u8> = segs.iter().flat_map(|(_, d)| d.clone()).collect();
        assert!(
            all.windows(ram.len()).any(|w| w == ram),
            "RAM 段的初值必须真的写进镜像（借到填充段里也算）"
        );
        // 每个非填充段的**数据起点**与它的地址同余（mod 64 KB）—— 这正是对齐公式的目的
        let mut pos = 24usize;
        for _ in 0..img.segment_count {
            let len = u32::from_le_bytes([
                img.bytes[pos + 4],
                img.bytes[pos + 5],
                img.bytes[pos + 6],
                img.bytes[pos + 7],
            ]) as usize;
            let addr = u32::from_le_bytes([
                img.bytes[pos],
                img.bytes[pos + 1],
                img.bytes[pos + 2],
                img.bytes[pos + 3],
            ]);
            pos += 8;
            // **只有 flash 段**要同余：对齐填充只作用在 flash 段上（`alignment_pad`），
            // RAM 段按文件顺序接着写、被搬进 RAM，没有"地址 ≡ 偏移（mod 64 KB）"这条要求。
            // 对所有段断言只是碰巧成立，RAM 段一变长就会误报。
            let is_flash = (0x3C00_0000..0x3C80_0000).contains(&addr)
                || (0x4200_0000..0x4280_0000).contains(&addr);
            if is_flash {
                assert_eq!(
                    pos as u32 % c3_cfg().mmu_page_align,
                    addr % c3_cfg().mmu_page_align,
                    "flash 段 0x{addr:08X} 的数据起点 0x{pos:X} 与它不同余"
                );
            }
            pos += len;
        }
    }

    /// 按段表读回 `(地址, 数据)`；读法照 esptool 的 `load_segment`（`<II>` + 数据）。
    fn read_back(img: &[u8]) -> Vec<(u32, Vec<u8>)> {
        let n = img[1] as usize;
        let mut pos = HEADER_LEN;
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            let addr = u32::from_le_bytes([img[pos], img[pos + 1], img[pos + 2], img[pos + 3]]);
            let len = u32::from_le_bytes([img[pos + 4], img[pos + 5], img[pos + 6], img[pos + 7]])
                as usize;
            pos += SEG_HEADER_LEN;
            out.push((addr, img[pos..pos + len].to_vec()));
            pos += len;
        }
        out
    }

    /// **填充段必须带被借用 RAM 段的原地址**（esptool `split_image()`，`bin_image.py:134-144`）。
    ///
    /// 这条防的是一个让 ESP32-C3 应用镜像**跑不起来**的真缺陷：填充段写成 `addr = 0` ⇒
    /// `.dram0.data` 的初值整段落进"地址 0 的填充块"，段表里再也没有 DRAM 段的地址 ⇒
    /// 二级引导把 `load_addr < 0x10000000` 的段当填充**跳过**
    /// （esp-idf v5.1.4 `components/bootloader_support/src/esp_image_format.c:782-788`）
    /// ⇒ DRAM 初值永不加载。
    #[test]
    fn pad_segment_keeps_the_borrowed_ram_segment_address() {
        let text: Vec<u8> = (0..64u32).map(|i| i as u8).collect();
        // 0x2000 字节的 DRAM 段：先被借进填充段（它比缺口 65496 短）
        let dram: Vec<u8> = (0..0x2000u32).map(|i| (i % 251) as u8).collect();
        let img = pack_segments(
            &[seg(0x4200_0000, &text), seg(0x3FC8_9400, &dram)],
            0x4200_0000,
            &c3_cfg(),
        )
        .expect("打包");
        let segs = read_back(&img.bytes);
        // 关键断言：填充段的地址 == 被借用 RAM 段的原地址（**不是 0**）
        assert_eq!(
            segs[0].0, 0x3FC8_9400,
            "填充段必须保留被借用 RAM 段的原地址（esptool `split_image`）"
        );
        assert_eq!(segs[0].1, dram, "填充段的数据 == DRAM 段的全部初值");
        // 借完这个段后 RAM 队列空了 ⇒ 剩下的缺口才是 `addr = 0` 的全零填充（`:801` 那一支）
        assert_eq!(segs[1].0, 0, "没有 RAM 段可借时才出现 addr = 0 的填充段");
        assert_eq!(segs[1].1.len(), 57296);
        assert!(segs[1].1.iter().all(|b| *b == 0), "那一段必须是全零");
        assert_eq!(segs[2].0, 0x4200_0000, "flash 段照旧落在 64 KB 页首");
        assert_eq!(segs[2].1, text);
    }

    /// RAM 段**比缺口长** ⇒ 切成两段：填充段（原地址）+ 剩余段（地址**前移 `pad_len`**）。
    ///
    /// 逐字节照 esptool `split_image()`（`bin_image.py:139-141`）。
    #[test]
    fn a_ram_segment_longer_than_the_gap_is_split_with_the_address_advanced() {
        let text: Vec<u8> = (0..64u32).map(|i| i as u8).collect();
        let ram: Vec<u8> = (0..0x20000u32).map(|i| (i % 249) as u8).collect();
        let img = pack_segments(
            &[seg(0x4200_0000, &text), seg(0x3FC8_9400, &ram)],
            0x4200_0000,
            &c3_cfg(),
        )
        .expect("打包");
        let segs = read_back(&img.bytes);
        // 缺口 = 65496（0x42000000 在 64 KB 页首，文件位置 24）
        assert_eq!(segs[0].0, 0x3FC8_9400);
        assert_eq!(segs[0].1.len(), 65496, "填充段拿走了缺口那么多字节");
        assert_eq!(segs[0].1, ram[..65496], "填充段内容 == RAM 段开头");
        assert_eq!(segs[1].0, 0x4200_0000, "flash 段照旧落在 64 KB 页首");
        // 剩下的部分：地址前移 split_len
        assert_eq!(segs[2].0, 0x3FC8_9400 + 65496, "剩余 RAM 段的地址前移");
        assert_eq!(segs[2].1, ram[65496..], "剩余 RAM 段的内容不丢");
        let all: Vec<u8> = segs.iter().flat_map(|(_, d)| d.clone()).collect();
        assert_eq!(
            all.len(),
            65496 + 64 + ram.len() - 65496,
            "借走的字节不重复写（esptool 的语义）"
        );
    }

    /// RAM 段**比缺口短** ⇒ 分**多轮**补：一轮借一个 RAM 段（esptool 的 `while` 循环）。
    ///
    /// 原先"一次补齐 + 零填充"的写法在这里就会偏离 esptool：它会把第二个 RAM 段
    /// 的前缀写成零（真数据留在原段里重复写一遍）。
    #[test]
    fn a_short_ram_segment_only_fills_one_round() {
        let text: Vec<u8> = (0..64u32).map(|i| i as u8).collect();
        let dram: Vec<u8> = (0..0x2000u32).map(|i| (i % 241) as u8).collect();
        let iram: Vec<u8> = (0..0x10000u32).map(|i| (i % 239) as u8).collect();
        let img = pack_segments(
            &[
                seg(0x4200_0000, &text),
                seg(0x3FC8_9400, &dram),
                seg(0x4038_0000, &iram),
            ],
            0x4200_0000,
            &c3_cfg(),
        )
        .expect("打包");
        let segs = read_back(&img.bytes);
        assert_eq!(segs[0].0, 0x3FC8_9400);
        assert_eq!(segs[0].1, dram, "第一轮借走整个 DRAM 段（0x2000）");
        assert_eq!(segs[1].0, 0x4038_0000, "第二轮借的是 IRAM 段（原地址）");
        assert_eq!(segs[1].1.len(), 57296, "第二轮借满剩下的缺口 57296");
        assert_eq!(segs[1].1, iram[..57296]);
        assert_eq!(segs[2].0, 0x4200_0000);
        assert_eq!(segs[3].0, 0x4038_0000 + 57296, "IRAM 剩余段的地址前移");
        assert_eq!(segs[3].1, iram[57296..]);
        assert!(
            segs.iter().all(|(a, _)| *a != 0),
            "两个 RAM 段都借完了，仍然不该出现 addr = 0 的填充段"
        );
    }

    /// 附 SHA-256 时：摘要覆盖"校验和之前 + 校验和字节"，且自洽。
    #[test]
    fn appended_sha256_covers_everything_before_it() {
        let img = pack_segments(
            &[seg(0x4200_0000, &[0xDE, 0xAD, 0xBE, 0xEF])],
            0x4200_0000,
            &c3_cfg(),
        )
        .expect("打包");
        let n = img.bytes.len() - SHA256_DIGEST_LEN;
        assert_eq!(n % 16, 0, "写完校验和之后长度应是 16 的倍数");
        assert_eq!(&img.bytes[n..], &sha256::digest(&img.bytes[..n])[..]);
    }

    /// 同一个 64 KB 页里的两个 flash 段 → **拒绝**（esptool 也会拒绝）。
    #[test]
    fn two_flash_segments_in_one_page_are_rejected() {
        let e = pack_segments(
            &[seg(0x4200_0000, &[0; 4]), seg(0x4200_0010, &[0; 4])],
            0x4200_0000,
            &c3_cfg(),
        )
        .expect_err("同页两个 flash 段必须被拒绝");
        assert!(e.contains("同一个"), "{e}");
    }

    /// 段长不是 4 的倍数 → 拒绝（而不是产出一个引导会拒绝的镜像）。
    ///
    /// esptool 的 `save_segment` 对 `segment_len & 3` 直接 FatalError，所以这里也必须是**错误**。
    /// 段长不是 4 的倍数 → **补零到 4 字节**（esptool `ImageSegment.pad_to_alignment(4)`；
    /// 不是拒绝 —— 以前这里写"esptool 同样拒绝"，与 esptool 4.7.0 的实际行为不符，
    /// 是 S3 镜像与 `esptool elf2image` 对不上时查出来的）。
    #[test]
    fn non_multiple_of_four_segment_is_padded_like_esptool() {
        let elf =
            crate::elf_fixture::elf_with_segments(&[(0x4200_0000, vec![1, 2, 3])], 0x4200_0000);
        let img = pack_esp_app_image(&zl_link::parse_program_headers(&elf), &elf, &c3_cfg())
            .expect("3 字节段应当被补齐而不是拒绝");
        let segs = read_back(&img.bytes);
        let real = segs
            .iter()
            .find(|(a, _)| *a == 0x4200_0000)
            .expect("必须有一段装载在 IROM 起点");
        assert_eq!(
            real.1,
            vec![1, 2, 3, 0],
            "段数据必须补零到 4 字节（补的零也进校验和）"
        );
    }

    /// 没有可装载段 → 拒绝（不是产出一个只有头的空壳）。
    #[test]
    fn no_loadable_segment_is_rejected() {
        let elf = crate::elf_fixture::elf_with_segments(&[], 0);
        let e = pack_esp_app_image(&zl_link::parse_program_headers(&elf), &elf, &c3_cfg())
            .expect_err("空 ELF 必须被拒绝");
        assert!(e.contains("可装载段"), "{e}");
    }
}
