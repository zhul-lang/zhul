//! **ESP32-C3 的启动链装配**（二级引导 + 分区表 + 应用镜像 → 一条待烧镜像）。
//!
//! 为什么需要这个文件：`zl build` 产出的 `app.espimage.bin` 只是**应用镜像**
//! （见 [`crate::image`]），而芯片 ROM 上电时**不是**去应用偏移找代码 —— 它去
//! **Flash 偏移 0** 找**二级引导**。把应用镜像单独烧到 `0x10000`，板子复位后
//! 必然不跑我们的代码（本仓库真板实测：`Illegal instruction` + `PC = 0`）。
//! 所以"能启动"需要三样东西按偏移拼在一起，**每一样的位置与长度都要是可执行断言**。
//!
//! # 依据（逐条，全部来自官方原文；**不许猜**）
//!
//! | 事实 | 值 | 出处 |
//! | --- | --- | --- |
//! | ROM 从 Flash **偏移 0** 取二级引导，加载到 IRAM & DRAM，然后跳它**镜像头里的入口** | `0x0` | ESP-IDF v5.1.4 `api-guides/startup.html`（ESP32-C3）原文两处：`First stage bootloader in ROM loads second-stage bootloader image to RAM (IRAM & DRAM) from flash offset 0x0.` / `Second stage bootloader binary image is loaded from the start of flash at offset 0x0.` / `… jumps to the second stage bootloader entry point found in the binary image header.` |
//! | 分区表默认偏移 | `0x8000` | `components/partition_table/Kconfig.projbuild` 的 `config PARTITION_TABLE_OFFSET`（`default 0x8000`，help 原文 `The address of partition table (by default 0x8000)`）；同一偏移也是**二级引导的大小上限**（见下） |
//! | 分区表条目 32 字节 `<2sBBLL16sL`（魔数 `0x50AA` + type + subtype + offset + size + label\[16\] + flags） | 32 B | `components/partition_table/gen_esp32part.py` 的 `STRUCT_FORMAT = b'<2sBBLL16sL'` 与 `MAGIC_BYTES = b'\xAA\x50'`；结构体 `esp_partition_info_t` 与 `ESP_PARTITION_MAGIC 0x50AA` 见 `components/bootloader_support/include/esp_flash_partitions.h` |
//! | 分区表**完整性校验是 MD5 不是 CRC32**（条目后跟一条 `EB EB` + 14×`FF` + 16 字节 MD5，覆盖它之前的全部表数据；表最大 `0xC00`，整扇区补 `0xFF` 到 `0x1000`） | MD5 | `gen_esp32part.py` 的 `MD5_PARTITION_BEGIN = b'\xEB\xEB' + b'\xFF' * 14`、`MAX_PARTITION_LENGTH = 0xC00`、`to_binary()`；校验方 `components/bootloader_support/src/flash_partitions.c` 的 `esp_partition_table_verify()`（`ESP_PARTITION_MD5_OFFSET = 16`、`ESP_PARTITION_TABLE_MAX_LEN 0xC00`、`ESP_PARTITION_MAGIC_MD5 0xEBEB`、结束标记 = 魔数 `0xFFFF` + type `0xFF` + subtype `0xFF`） |
//! | app 分区偏移默认 `0x10000`（分区表里的 `factory` 条目），app 分区必须 64 KB 对齐 | `0x10000` | `components/partition_table/partitions_singleapp.csv`（`factory, app, factory, 0x10000, 1M`）与 `gen_esp32part.py` 的 `ALIGNMENT = {APP_TYPE: 0x10000, …}` |
//! | 二级引导**必须整个落在分区表之前** | `< 0x8000` | ESP-IDF 文档 `api-guides/bootloader.html` §Bootloader Size：`When using the default CONFIG_PARTITION_TABLE_OFFSET value 0x8000, the size limit is 0x8000 bytes.` |
//! | 二级引导的段**全在 SRAM**（IRAM/DRAM），可用上界 `0x3fcdc710`；IRAM 与 DRAM 相差 `0x700000` | — | IDF 的 C3 二级引导链接脚本 `components/bootloader/subproject/main/ld/esp32c3/bootloader.ld`：`iram_dram_offset = 0x700000`、`bootloader_usable_dram_end = 0x3fcdc710`、三段 `iram_seg 0x2000` + `iram_loader_seg 0x7000` + `dram_seg 0x5000` |
//! | 应用镜像的头/段表/校验和/附加 SHA-256 | — | [`crate::image`] 的模块注释（espressif/esptool `esptool/bin_image.py`） |
//! | 应用镜像**不需要** `esp_app_desc_t` | — | `components/bootloader_support/src/bootloader_utility.c` 里 `bootloader_common_get_partition_description()` 只被 `check_anti_rollback()` / `update_anti_rollback()` 调用，而那两个函数体整体包在 `#ifdef CONFIG_BOOTLOADER_APP_ANTI_ROLLBACK` 里（缺省关闭）⇒ 缺 `esp_app_desc_t` 不影响启动（**只影响**防回滚与 `esp_app_get_description()`） |
//!
//! # 我们不做什么
//!
//! * **分区表按 IDF 的默认单 app 表来**：`nvs`（data/nvs，0x9000，0x6000）、
//!   `phy_init`（data/phy，0xF000，0x1000）、`factory`（app，0x10000，剩余全部），
//!   与 esp-idf v5.1.4 `components/partition_table/partitions_singleapp.csv` 的三条逐字对应。
//!   为什么必须补前两条：`nvs_flash_init()` 要找一个 **data/nvs** 分区（找不到就失败），
//!   而 PHY 校准数据的持久化落在 **NVS** 里（`vendor/idf/sdkconfig` 的
//!   `CONFIG_ESP_PHY_CALIBRATION_AND_DATA_STORAGE=y`）⇒ 缺 `nvs` 就每次上电做全量校准。
//!   `phy_init` 那一格是 IDF 默认表的一部分（本构建 `CONFIG_ESP_PHY_INIT_DATA_IN_PARTITION`
//!   **未设** ⇒ init data 是编进固件的，这一格今天是"与官方表一致 + 留给将来"），
//!   标签 `phy_init` 在入库的 `vendor/idf/lib/libesp_phy.a` 里能搜到（`strings`）。
//!   子类型号来自入库副本 `vendor/gen_esp32part.py`（`DATA_TYPE: phy = 0x01, nvs = 0x02`）。
//!
//!   **尺寸的出处**：`nvs` = 0x6000（24 KB）、`phy_init` = 0x1000（一个 4 KB 扇区）是
//!   esp-idf `partitions_singleapp.csv` 的默认值；本轮**离线**（网络不可用）没能重新抓取
//!   CSV 原文 ⇒ 这一点登记在 docs/15 的「未核实」里，仓库内可核的是子类型号与
//!   "分区表 @0x8000 占一个扇区 ⇒ nvs 从 0x9000 起"这两个约束（见 `[`IDF_*`]` 常量）。
//! * **不做签名/加密**（`secure_pad` / flash encryption）：那需要私钥与 eFuse。
//! * **不产出二级引导本身**：那是 IDF 的产物（`BootloaderArtifact`，由 `zl` 从芯片包的 `[boot.idf]` 取），
//!   本仓库只**校验**它、**打包**它、**拼**它（理由与许可证见 `spec/packages.md` §4.5）。

use zl_pkg::sha256;

/// 分区表条目魔数（`esp_flash_partitions.h` 的 `ESP_PARTITION_MAGIC`）。
pub const PART_MAGIC: u16 = 0x50AA;
/// 分区表 MD5 条目魔数（`ESP_PARTITION_MAGIC_MD5`）。
pub const PART_MAGIC_MD5: u16 = 0xEBEB;
/// 一条分区表条目的字节数（`<2sBBLL16sL` = 2+1+1+4+4+16+4）。
pub const PART_ENTRY_LEN: usize = 32;
/// 表数据的**打包长度**（`gen_esp32part.py` 的 `MAX_PARTITION_LENGTH = 0xC00`）。
///
/// **注意这里是 `0xC00` 而不是 `0x1000`**：官方工具把它补到 `0xC00`
/// （`to_binary()` 末尾那句 `result += b'\xFF' * (MAX_PARTITION_LENGTH - len(result))`，
/// 注释原文 `pad the sector, for signing` —— 剩下 1 KB 留给签名块）。
/// 分区表**占的 Flash 空间**由芯片包的 `[boot.idf] partition_table_flash_size` 给
/// （ESP32-C3 = 一个 4 KB 扇区），这条合并镜像会在它之后补 `0xFF` 到下一个部分，
/// 所以**烧到板上与官方产物逐字节相同**。
pub const PART_TABLE_MAX_LEN: usize = 0xC00;
/// `ESP_PARTITION_MD5_OFFSET`：MD5 在 `EB EB` 条目起点之后的第 16 字节。
pub const PART_MD5_OFFSET: usize = 16;
/// 分区类型：app（`PART_TYPE_APP`）。
pub const PART_TYPE_APP: u8 = 0x00;
/// 分区类型：data（`PART_TYPE_DATA`）。
pub const PART_TYPE_DATA: u8 = 0x01;
/// app 的 `factory` 子类型（`PART_SUBTYPE_FACTORY`）。
pub const PART_SUBTYPE_FACTORY: u8 = 0x00;
/// MD5 条目的前 16 字节（`EB EB` + 14×`FF`）。
const MD5_ENTRY_HEAD: [u8; 16] = [
    0xEB, 0xEB, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
];
/// 结束标记条目的魔数（`0xFFFF`，即擦除后的 `0xFF 0xFF`）。
const END_MAGIC: u16 = 0xFFFF;

/// 分区偏移的对齐规则（**每颗芯片各自一对数**，来自芯片包的 `[boot.idf]`）。
///
/// 以前这里是两个写死的常量（`ALIGNMENT[APP_TYPE] = 0x10000` / `[DATA_TYPE] = 0x1000`），
/// 换一颗芯片就得改内核 —— 现在由包里给（`app_align` / `data_align`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartitionRules {
    /// app 分区的偏移对齐（`gen_esp32part.py` 的 `ALIGNMENT[APP_TYPE]`）。
    pub app_align: u32,
    /// data 分区的偏移对齐（`ALIGNMENT[DATA_TYPE]`）。
    pub data_align: u32,
}

impl PartitionRules {
    /// 某个类型的分区要按哪一档对齐。
    pub fn align_of(&self, ptype: u8) -> u32 {
        match ptype {
            PART_TYPE_APP => self.app_align,
            _ => self.data_align,
        }
    }
}

/// 一条分区表条目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partition {
    /// 标签（`label[16]`，最长 16 字节）。
    pub label: String,
    /// 类型（0 = app，1 = data）。
    pub ptype: u8,
    /// 子类型（app 的 factory = 0）。
    pub subtype: u8,
    /// 在 Flash 里的偏移。
    pub offset: u32,
    /// 大小。
    pub size: u32,
    /// 标志位（`PART_FLAG_ENCRYPTED = 1<<0`）。
    pub flags: u32,
}

impl Partition {
    /// 按芯片包给的条目表建一条（**名字/类型/子类型/偏移/大小全部由包里写**）。
    ///
    /// 以前这里有 `factory_app` / `nvs_data` / `phy_init_data` 三个构造器 —— 它们把
    /// 「IDF 默认单 app 表」的三条（`nvs` / `phy_init` / `factory`）写进了内核。
    /// 现在条目来自 `chip.toml` 的 `[boot.idf.partition.*]`，那三个构造器已删除
    /// （删掉是安全的：`esp_boot_chain` 的分区表逐字节断言与 `gen_esp32part.py` 对拍兜住）。
    pub fn new(label: &str, kind: &str, subtype: u8, offset: u32, size: u32) -> Self {
        Self {
            label: label.to_string(),
            ptype: if kind == "app" {
                PART_TYPE_APP
            } else {
                PART_TYPE_DATA
            },
            subtype,
            offset,
            size,
            flags: 0,
        }
    }

    /// 这条条目要求的偏移对齐。
    pub fn align(&self, rules: &PartitionRules) -> u32 {
        rules.align_of(self.ptype)
    }

    /// 打包成 32 字节（`gen_esp32part.py` 的 `to_binary()`）。
    fn to_bytes(&self, rules: &PartitionRules) -> Result<[u8; PART_ENTRY_LEN], String> {
        let mut out = [0u8; PART_ENTRY_LEN];
        if self.label.len() > 16 {
            return Err(format!(
                "分区标签 `{}` 是 {} 字节，超过 label[16]（espressif 的 `gen_esp32part.py` 也会截断/报错）",
                self.label,
                self.label.len()
            ));
        }
        if self.offset % self.align(rules) != 0 {
            return Err(format!(
                "分区 `{}` 的偏移 0x{:X} 不是 0x{:X} 的倍数（`gen_esp32part.py` 的 `verify()` 同样拒绝）",
                self.label,
                self.offset,
                self.align(rules)
            ));
        }
        out[0..2].copy_from_slice(&PART_MAGIC.to_le_bytes());
        out[2] = self.ptype;
        out[3] = self.subtype;
        out[4..8].copy_from_slice(&self.offset.to_le_bytes());
        out[8..12].copy_from_slice(&self.size.to_le_bytes());
        out[12..12 + self.label.len()].copy_from_slice(self.label.as_bytes());
        out[28..32].copy_from_slice(&self.flags.to_le_bytes());
        Ok(out)
    }

    /// 从 32 字节里读一条（`gen_esp32part.py` 的 `from_binary()`）。
    fn from_bytes(b: &[u8]) -> Result<Self, String> {
        if b.len() != PART_ENTRY_LEN {
            return Err(format!("分区条目必须是 {PART_ENTRY_LEN} 字节"));
        }
        let magic = u16::from_le_bytes([b[0], b[1]]);
        if magic != PART_MAGIC {
            return Err(format!(
                "分区条目的魔数是 0x{magic:04X}，不是 0x{PART_MAGIC:04X}"
            ));
        }
        let label = b[12..28].to_vec();
        let label = label
            .iter()
            .position(|&c| c == 0)
            .map_or(label.as_slice(), |n| &label[..n]);
        Ok(Self {
            label: String::from_utf8_lossy(label).into_owned(),
            ptype: b[2],
            subtype: b[3],
            offset: u32::from_le_bytes([b[4], b[5], b[6], b[7]]),
            size: u32::from_le_bytes([b[8], b[9], b[10], b[11]]),
            flags: u32::from_le_bytes([b[28], b[29], b[30], b[31]]),
        })
    }
}

/// 打包一张分区表（`0xC00` 字节，含 MD5 条目与 `0xFF` 补齐）—— **与 `gen_esp32part.py` 逐字节相同**。
///
/// 逐字节对齐官方工具的 `PartitionTable.to_binary()`：
/// 条目 → MD5 条目（`EB EB` + 14×`FF` + 16 字节 MD5）→ `0xFF` 补到 [`PART_TABLE_MAX_LEN`]。
pub fn pack_partition_table(
    parts: &[Partition],
    rules: &PartitionRules,
) -> Result<Vec<u8>, String> {
    let mut out: Vec<u8> = Vec::new();
    for p in parts {
        out.extend_from_slice(&p.to_bytes(rules)?);
    }
    let md5 = md5::digest(&out);
    out.extend_from_slice(&MD5_ENTRY_HEAD);
    out.extend_from_slice(&md5);
    if out.len() > PART_TABLE_MAX_LEN {
        return Err(format!(
            "分区表数据 {} 字节，超过上限 {PART_TABLE_MAX_LEN}（espressif 的 `gen_esp32part.py` 同样拒绝）",
            out.len()
        ));
    }
    out.resize(PART_TABLE_MAX_LEN, 0xFF);
    Ok(out)
}

/// 解析 **ESP-IDF 分区表 CSV**（`gen_esp32part.py` 的输入格式；`--partitions <file.csv>` 用）。
///
/// 格式（与 IDF 的 `partitions_*.csv` 一致）：
///
/// ```text
/// # 注释行（`#` 开头）忽略；空行忽略；表头行忽略
/// nvs,      data, nvs,     0x9000,  0x4000
/// otadata,  data, ota,     0xd000,  0x2000
/// phy_init, data, phy,     0xf000,  0x1000
/// factory,  app,  factory, 0x10000, 0x100000
/// ```
///
/// * `type` 只收 `app` / `data`（`gen_esp32part.py` 的 `TYPES`）；
/// * `subtype` 收名字（`gen_esp32part.py` 的 `SUBTYPES`：app 的 `factory`=0x00；data 的
///   `ota`=0x00、`phy`=0x01、`nvs`=0x02、`coredump`=0x03、`nvs_keys`=0x04、`fat`=0x81、`spiffs`=0x82）
///   或数字；
/// * `offset` / `size` 收 `0x…`、十进制、以及 `K`/`M` 后缀（`gen_esp32part.py` 的 `parse_int`）。
///
/// **不做**"条目首尾相接"的强制（自定义表允许留洞/换布局；默认单 app 表的相接约束在
/// `crates/zl/src/main.rs` 的 `pack_boot_partition_table`，只作用于"芯片包默认表"的条目）。
pub fn parse_partition_csv(text: &str) -> Result<Vec<Partition>, String> {
    fn one_int(tok: &str) -> Option<u32> {
        let t = tok.trim();
        let (body, mult) = if let Some(b) = t.strip_suffix(['K', 'k']) {
            (b, 1024u64)
        } else if let Some(b) = t.strip_suffix(['M', 'm']) {
            (b, 1024 * 1024)
        } else {
            (t, 1u64)
        };
        let v = if let Some(h) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
            u64::from_str_radix(h, 16).ok()?
        } else {
            body.parse::<u64>().ok()?
        };
        u32::try_from(v.checked_mul(mult)?).ok()
    }
    fn one_subtype(kind: &str, tok: &str) -> Option<u8> {
        let t = tok.trim();
        if let Some(v) = one_int(t) {
            return u8::try_from(v).ok();
        }
        let v = match (kind, t) {
            ("app", "factory") => 0x00,
            ("app", "test") => 0x20,
            ("data", "ota") => 0x00,
            ("data", "phy") => 0x01,
            ("data", "nvs") => 0x02,
            ("data", "coredump") => 0x03,
            ("data", "nvs_keys") => 0x04,
            ("data", "efuse") => 0x05,
            ("data", "undefined") => 0x06,
            ("data", "fat") => 0x81,
            ("data", "spiffs") => 0x82,
            _ => return None,
        };
        Some(v)
    }
    let mut out: Vec<Partition> = Vec::new();
    for (lineno, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        if fields.len() < 5 {
            return Err(format!(
                "第 {} 行不是 5 列（`name, type, subtype, offset, size`）：`{line}`",
                lineno + 1
            ));
        }
        if fields[0].eq_ignore_ascii_case("name") && fields[1].eq_ignore_ascii_case("type") {
            continue;
        }
        let kind = fields[1];
        if kind != "app" && kind != "data" {
            return Err(format!(
                "第 {} 行的 `type = \"{kind}\"` 不认识（只收 app / data）",
                lineno + 1
            ));
        }
        let Some(subtype) = one_subtype(kind, fields[2]) else {
            return Err(format!(
                "第 {} 行的 `subtype = \"{}\"` 不认识（收名字或数字；见 `gen_esp32part.py` 的 SUBTYPES）",
                lineno + 1,
                fields[2]
            ));
        };
        let (Some(offset), Some(size)) = (one_int(fields[3]), one_int(fields[4])) else {
            return Err(format!(
                "第 {} 行的 `offset`/`size` 解析不了（`{}` / `{}`；收 0x…、十进制、K/M 后缀）",
                lineno + 1,
                fields[3],
                fields[4]
            ));
        };
        if size == 0 {
            return Err(format!(
                "第 {} 行的 `size = 0`（分区必须有大小）",
                lineno + 1
            ));
        }
        let mut p = Partition::new(fields[0], kind, subtype, offset, size);
        if fields.len() > 5 && !fields[5].is_empty() {
            let Some(v) = one_int(fields[5]) else {
                return Err(format!(
                    "第 {} 行的 `flags` 解析不了：`{}`",
                    lineno + 1,
                    fields[5]
                ));
            };
            p.flags = v;
        }
        out.push(p);
    }
    if out.is_empty() {
        return Err("分区表 CSV 里一条有效条目都没有".to_string());
    }
    out.sort_by_key(|p| p.offset);
    Ok(out)
}

/// 校验一张**自定义**分区表布局（`--partitions` 的 CSV 用；`build` 与 `flash` 共用这一处）。
///
/// 三条判据（任一条不满足就拒绝 —— 产出一张"能烧但引导会踩自己"的表比拒绝糟糕得多）：
/// ① 分区表自身区间 `[pt_offset, pt_offset + pt_flash_size)` 不许被任何条目压住；
/// ② 条目之间不许重叠（允许留洞）；
/// ③ 不许越过板载 Flash 容量。
///
/// **不做**"条目首尾相接"（那是芯片包默认单 app 表的约束，在 `crates/zl/src/main.rs` 的
/// `pack_boot_partition_table` 里只对默认表生效）。
pub fn validate_partition_layout(
    parts: &[Partition],
    pt_offset: u32,
    pt_flash_size: u32,
    flash_len: u32,
) -> Result<(), String> {
    let pt_end = pt_offset
        .checked_add(pt_flash_size)
        .ok_or_else(|| "分区表偏移 ＋ 占用长度溢出 u32".to_string())?;
    let mut prev_end = pt_end; // 分区表自身占位；条目必须从它之后开始
    for p in parts {
        if p.offset >= pt_offset && p.offset < pt_end {
            return Err(format!(
                "分区 `{}` @0x{:X} 压在分区表自身（0x{pt_offset:X}..0x{pt_end:X}）上",
                p.label, p.offset
            ));
        }
        if p.offset < pt_end {
            return Err(format!(
                "分区 `{}` @0x{:X} 在分区表区（到 0x{pt_end:X}）之前，会被二级引导读表时覆盖",
                p.label, p.offset
            ));
        }
        if p.offset < prev_end {
            return Err(format!(
                "分区 `{}` @0x{:X} 与上一条（到 0x{prev_end:X}）重叠",
                p.label, p.offset
            ));
        }
        let end = p
            .offset
            .checked_add(p.size)
            .ok_or_else(|| format!("分区 `{}` 的偏移 ＋ 大小溢出 u32", p.label))?;
        if end > flash_len {
            return Err(format!(
                "分区 `{}` @0x{:X}+0x{:X} 越过板载 Flash 容量 0x{flash_len:X}",
                p.label, p.offset, p.size
            ));
        }
        prev_end = end;
    }
    Ok(())
}

/// 读回的分区表（含**独立复算**的 MD5，供对账用）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedPartitionTable {
    /// 有效条目（不含 MD5 条目）。
    pub parts: Vec<Partition>,
    /// 表里写的 MD5。
    pub md5: [u8; 16],
}

/// 解析并校验一张分区表（**独立实现**，不读 [`pack_partition_table`] 的中间量）。
///
/// 校验项与 `flash_partitions.c` 的 `esp_partition_table_verify()` 一致：
/// 每条条目魔数必须是 `0x50AA`；`EB EB` 条目的第 16 字节起必须是它**之前全部表数据**的 MD5；
/// 结束标记 = 魔数 `0xFFFF` + type `0xFF` + subtype `0xFF`；缺结束标记、缺 MD5、重复 MD5 都是错。
pub fn parse_partition_table(bytes: &[u8]) -> Result<ParsedPartitionTable, String> {
    if bytes.len() < PART_ENTRY_LEN {
        return Err(format!("分区表只有 {} 字节，连一条条目都不够", bytes.len()));
    }
    let mut parts: Vec<Partition> = Vec::new();
    let mut md5_written: Option<[u8; 16]> = None;
    let mut off = 0usize;
    loop {
        if off + PART_ENTRY_LEN > bytes.len() {
            return Err("分区表没有结束标记（读到表尾也没见到 0xFFFF/0xFF/0xFF）".to_string());
        }
        let e = &bytes[off..off + PART_ENTRY_LEN];
        let magic = u16::from_le_bytes([e[0], e[1]]);
        if magic == PART_MAGIC {
            parts.push(Partition::from_bytes(e)?);
        } else if magic == PART_MAGIC_MD5 {
            if md5_written.is_some() {
                return Err(
                    "分区表里出现第二条 MD5 条目（`flash_partitions.c`：只允许一条）".to_string(),
                );
            }
            if e[2..PART_MD5_OFFSET] != MD5_ENTRY_HEAD[2..] {
                return Err("MD5 条目的填充字节不是 14 个 0xFF".to_string());
            }
            let mut got = [0u8; 16];
            got.copy_from_slice(&e[PART_MD5_OFFSET..PART_ENTRY_LEN]);
            let want = md5::digest(&bytes[..off]);
            if got != want {
                return Err(format!(
                    "分区表的 MD5 不符（表里写 {}，按 `flash_partitions.c` 复算 {}）",
                    md5::hex(&got),
                    md5::hex(&want)
                ));
            }
            md5_written = Some(got);
        } else if magic == END_MAGIC && e[2] == 0xFF && e[3] == 0xFF {
            if md5_written.is_none() {
                return Err(
                    "分区表有结束标记但没有 MD5 条目（IDF 缺省带 MD5，见 `PARTITION_TABLE_MD5`）"
                        .to_string(),
                );
            }
            if parts.is_empty() {
                return Err("分区表里一条有效条目都没有".to_string());
            }
            return Ok(ParsedPartitionTable {
                parts,
                md5: md5_written.unwrap_or([0u8; 16]),
            });
        } else {
            return Err(format!(
                "分区表第 {} 字节处的条目魔数 0x{magic:04X} 既不是 0x{PART_MAGIC:04X}、也不是 0x{PART_MAGIC_MD5:04X}/结束标记",
                off
            ));
        }
        off += PART_ENTRY_LEN;
    }
}

/// 待合并的一段：**它在 Flash 里的偏移** + 字节。
pub struct ChainPart<'a> {
    /// 给人看的名字（`bootloader` / `partition-table` / `app`）。
    pub name: &'a str,
    /// 在 Flash 里的偏移。
    pub offset: u32,
    /// 内容。
    pub bytes: &'a [u8],
}

/// 合并结果里的一段（偏移与长度就是断言要断的东西）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartSpan {
    /// 名字。
    pub name: String,
    /// 偏移。
    pub offset: u32,
    /// 长度。
    pub len: usize,
}

/// 合并后的待烧镜像。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergedImage {
    /// 字节（从偏移 0 起，中间的空隙按 `esptool merge_bin` 的口径补 `0xFF`）。
    pub bytes: Vec<u8>,
    /// 每段的偏移与长度（顺序 = 偏移升序）。
    pub parts: Vec<PartSpan>,
}

/// 把几段按各自的 Flash 偏移合并成**一条待烧镜像**（偏移 0 = 文件头）。
///
/// 逐条断言：第一段必须在偏移 0、每段偏移 4 字节对齐、**两段不许重叠**、
/// 每段长度非 0；空隙按 esptool `merge_bin` 的口径补 `0xFF`（`cmds.py:1322` 的 `pad_to`）。
pub fn merge_boot_chain(parts: &[ChainPart<'_>]) -> Result<MergedImage, String> {
    if parts.is_empty() {
        return Err("引导链一段都没有（至少要二级引导 + 分区表 + 应用镜像）".to_string());
    }
    let mut sorted: Vec<&ChainPart<'_>> = parts.iter().collect();
    sorted.sort_by_key(|p| p.offset);
    if sorted[0].offset != 0 {
        return Err(format!(
            "引导链的第一段 `{}` 在偏移 0x{:X}，不是 0 —— ROM 只从 Flash 偏移 0 取二级引导，文件必须以它开头",
            sorted[0].name, sorted[0].offset
        ));
    }
    let mut bytes: Vec<u8> = Vec::new();
    let mut spans: Vec<PartSpan> = Vec::new();
    for p in &sorted {
        if p.bytes.is_empty() {
            return Err(format!("引导链的 `{}` 是空的（0 字节）", p.name));
        }
        if p.offset % 4 != 0 {
            return Err(format!(
                "引导链的 `{}` 偏移 0x{:X} 不是 4 的倍数（Flash 写入按 4 字节对齐）",
                p.name, p.offset
            ));
        }
        let off = p.offset as usize;
        if off < bytes.len() {
            let prev = spans.last().map(|s| s.name.clone()).unwrap_or_default();
            return Err(format!(
                "引导链的 `{}`（偏移 0x{:X}，{} 字节）与 `{prev}` 重叠（上一段占到 0x{:X}）—— \
                 这种镜像烧上去只会互相覆盖",
                p.name,
                p.offset,
                p.bytes.len(),
                bytes.len()
            ));
        }
        bytes.resize(off, 0xFF); // esptool merge_bin 的空隙填充就是 0xFF
        bytes.extend_from_slice(p.bytes);
        spans.push(PartSpan {
            name: p.name.to_string(),
            offset: p.offset,
            len: p.bytes.len(),
        });
    }
    Ok(MergedImage {
        bytes,
        parts: spans,
    })
}

/// 在分区表里找 `factory` app 分区的偏移（**只看结构，不核 MD5**）。
///
/// 为什么要与 [`parse_partition_table`] 分开：**形状判定**（"这到底是不是一条合并镜像"）
/// 不该被"MD5 坏了"影响 —— 坏了要说的是"分区表不合法"，而不是"这不是合并镜像"。
/// 这里照 `flash_partitions.c` 的走法读条目，遇到 `0xFFFF`/`FF FF` 结束标记或
/// `EB EB` 的 MD5 条目就停。
fn scan_factory_app_offset(bytes: &[u8], at: usize) -> Option<u32> {
    let mut off = at;
    for _ in 0..(PART_TABLE_MAX_LEN / PART_ENTRY_LEN) {
        let e = bytes.get(off..off + PART_ENTRY_LEN)?;
        let magic = u16::from_le_bytes([e[0], e[1]]);
        if magic == PART_MAGIC {
            if e[2] == PART_TYPE_APP && e[3] == PART_SUBTYPE_FACTORY {
                let addr = u32::from_le_bytes([e[4], e[5], e[6], e[7]]);
                let size = u32::from_le_bytes([e[8], e[9], e[10], e[11]]);
                if size > 0 && bytes.get(addr as usize) == Some(&crate::image::ESP_IMAGE_MAGIC) {
                    return Some(addr);
                }
            }
        } else {
            return None;
        }
        off += PART_ENTRY_LEN;
    }
    None
}

/// 一份待烧产物的形状（判"这到底是裸应用镜像还是合并镜像"）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlashImageShape {
    /// 二级引导 + 分区表 + 应用镜像**都在**（一条能启动的链）。
    BootChain {
        /// 分区表里 `factory` app 分区的偏移（必须与 ROM/引导口径一致）。
        app_offset: u32,
    },
    /// 只有应用镜像（**烧上去不会启动** —— ROM 在偏移 0 等的是二级引导）。
    BareApp {
        /// 镜像头里的 `chip_id`。
        chip_id: u16,
    },
    /// 既不是应用镜像、也不是合并镜像。
    NotEsp,
}

/// 按**字节**判断一份待烧产物是什么形状（不靠文件名、不靠"用户说是"）。
///
/// 判据（三条都是格式事实）：
/// * 合并镜像：偏移 0 是 ESP 镜像头（`0xE9`）、`partition_table_offset` 处是分区表魔数
///   （`AA 50`）、分区表里那条 `factory` app 分区的偏移处又是 ESP 镜像头；
/// * 裸应用镜像：偏移 0 是 ESP 镜像头且 `chip_id` 与芯片包声明一致，但**没有**分区表；
/// * 其余：`NotEsp`。
///
/// 合并镜像的 app 偏移**以分区表里的 `factory` 条目为准**（那才是引导去读的）；
/// `chip_id` 只用于裸应用镜像的记账（"是不是给这颗芯片的"由调用方按已有的
/// `want`/`got` 断言去点，别在这里吞掉）。
pub fn classify_flash_image(bytes: &[u8], partition_table_offset: u32) -> FlashImageShape {
    let esp_header_at = |at: u32| -> bool {
        let i = at as usize;
        bytes.len() >= i + 2 && bytes[i] == crate::image::ESP_IMAGE_MAGIC
    };
    if !esp_header_at(0) {
        return FlashImageShape::NotEsp;
    }
    let i = partition_table_offset as usize;
    let looks_like_table = bytes.len() >= i + PART_ENTRY_LEN
        && u16::from_le_bytes([bytes[i], bytes[i + 1]]) == PART_MAGIC;
    if looks_like_table {
        // 形状判定只认"这里有一张分区表 + 它指的 app 偏移处有镜像头"（**不核 MD5**：
        // 表坏掉由 `parse_partition_table` 在校验那一步点名"分区表不合法"，
        // 而不是在这里把"是不是合并镜像"判错）。
        if let Some(app_offset) = scan_factory_app_offset(bytes, i) {
            return FlashImageShape::BootChain { app_offset };
        }
    }
    match image_chip_id(bytes) {
        Some(chip_id) => FlashImageShape::BareApp { chip_id },
        None => FlashImageShape::NotEsp,
    }
}

/// 读镜像头偏移 12 的 `chip_id`（与 `zl_probe::esp_rom::image_chip_id` 同一字段）。
pub fn image_chip_id(bytes: &[u8]) -> Option<u16> {
    (bytes.len() >= 14).then(|| u16::from_le_bytes([bytes[12], bytes[13]]))
}

/// 二级引导镜像的**结构事实**（校验通过后回给调用方，用来打日志/断言）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootloaderFacts {
    /// 文件字节数。
    pub len: usize,
    /// 镜像头里的入口地址。
    pub entry: u32,
    /// 段数（头里那个字节，含填充段）。
    pub segments: usize,
    /// 段覆盖的地址区间（去重后的 `(起, 止)` 列表，按地址升序）。
    pub ranges: Vec<(u32, u32)>,
    /// 独立复算出来的校验和。
    pub checksum: u8,
    /// 镜像头里的 `flash_mode` 字节。
    pub flash_mode: u8,
    /// 镜像头里的 `flash_size | flash_freq` 字节。
    pub flash_size_freq: u8,
    /// 有没有附 SHA-256（扩展头的 `append_digest`）。
    pub append_digest: bool,
}

/// 校验一份**二级引导镜像**够不够格当"ROM 从偏移 0 取的那份镜像"。
///
/// 逐条检查（每条都对应一个格式或内存布局事实，见模块头）：
/// 1. 头魔数 `0xE9`、段数 ≥ 1；
/// 2. `chip_id` 与芯片包声明一致（别把别的芯片的引导烧进去）；
/// 3. 段表可走完、每段长度是 4 的倍数、段表不越界；
/// 4. **所有段都落在 SRAM**（二级引导由 ROM 拷进 IRAM/DRAM 跑，不做 flash 映射）——
///    两个窗口由芯片包给（DRAM 窗口 + IRAM 窗口，二者相差 `0x700000`，见 `bootloader.ld:19`）；
/// 5. 入口地址落在 **IRAM** 窗口里；
/// 6. 校验和（初值 `0xEF` 逐字节 XOR，写在 16 对齐处）独立复算后相等；
/// 7. 附了 SHA-256 就核对（覆盖摘要之前的全部字节）；
/// 8. 整个镜像**必须短于分区表偏移**（`bootloader.html` §Bootloader Size 的原文）。
pub fn verify_bootloader_image(
    bytes: &[u8],
    chip_id: u16,
    limit: u32,
    dram: (u32, u32),
    iram: (u32, u32),
) -> Result<BootloaderFacts, String> {
    if bytes.len() < crate::image::HEADER_LEN {
        return Err(format!(
            "二级引导只有 {} 字节，连 {} 字节的镜像头都不够",
            bytes.len(),
            crate::image::HEADER_LEN
        ));
    }
    if bytes[0] != crate::image::ESP_IMAGE_MAGIC {
        return Err(format!(
            "二级引导的首字节是 0x{:02X}，不是 ESP 镜像魔数 0x{:02X}",
            bytes[0],
            crate::image::ESP_IMAGE_MAGIC
        ));
    }
    let segments = bytes[1] as usize;
    if segments == 0 {
        return Err("二级引导的段数是 0".to_string());
    }
    let got_id = image_chip_id(bytes).unwrap_or(0);
    if got_id != chip_id {
        return Err(format!(
            "二级引导的 chip_id = {got_id}，芯片包声明的是 {chip_id} —— 这不是给这颗芯片的引导"
        ));
    }
    let len = bytes.len();
    if len as u64 > u64::from(limit) {
        return Err(format!(
            "二级引导 {len} 字节，没有短于分区表偏移 0x{limit:X} —— \
             ESP-IDF 文档 `bootloader.html` §Bootloader Size 原文：缺省 0x8000 下大小上限就是 0x8000，\
             超了会盖掉分区表（`invalid partition table` / `invalid bootloader checksum`）"
        ));
    }
    let entry = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    if entry < iram.0 || entry >= iram.1 {
        return Err(format!(
            "二级引导的入口 0x{entry:08X} 不在 IRAM 窗口 0x{:08X}..0x{:08X} 里 —— \
             ROM 跳的就是这个地址，代码必须已经在 SRAM",
            iram.0, iram.1
        ));
    }
    let mut checksum = crate::image::ESP_CHECKSUM_MAGIC;
    let mut pos = crate::image::HEADER_LEN;
    let mut ranges: Vec<(u32, u32)> = Vec::new();
    for i in 0..segments {
        if pos + crate::image::SEG_HEADER_LEN > len {
            return Err(format!("二级引导的第 {i} 条段表项就超出文件尾了"));
        }
        let addr = u32::from_le_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]);
        let seg_len = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]);
        pos += crate::image::SEG_HEADER_LEN;
        if seg_len % 4 != 0 {
            return Err(format!("二级引导第 {i} 段的长度 {seg_len} 不是 4 的倍数"));
        }
        let end = pos + seg_len as usize;
        if end > len {
            return Err(format!(
                "二级引导第 {i} 段（0x{addr:08X}，{seg_len} 字节）越过文件尾"
            ));
        }
        let in_sram = |a: u32, n: u32| {
            let e = a.saturating_add(n);
            (a >= dram.0 && e <= dram.1) || (a >= iram.0 && e <= iram.1)
        };
        if !in_sram(addr, seg_len) {
            return Err(format!(
                "二级引导第 {i} 段落在 0x{addr:08X}（{seg_len} 字节），不在 SRAM 里 —— \
                 二级引导是 ROM 拷进 IRAM/DRAM 跑的，段只能落在 0x{:08X}..0x{:08X} 或 0x{:08X}..0x{:08X}",
                dram.0, dram.1, iram.0, iram.1
            ));
        }
        for b in &bytes[pos..end] {
            checksum ^= *b;
        }
        ranges.push((addr, addr + seg_len));
        pos = end;
    }
    let cs_at = pos + ((16 - 1) - (pos % 16));
    if cs_at >= len {
        return Err("二级引导里找不到校验和字节（段表之后 16 对齐处）".to_string());
    }
    let stored = bytes[cs_at];
    if stored != checksum {
        return Err(format!(
            "二级引导的校验和不符（镜像里是 0x{stored:02X}，按 segment 数据独立复算是 0x{checksum:02X}）"
        ));
    }
    let append_digest = bytes[23] != 0;
    if append_digest {
        if len < 32 {
            return Err("二级引导声明附了 SHA-256，但总长不足 32 字节".to_string());
        }
        let n = len - 32;
        let digest = &bytes[n..];
        let want = sha256::digest(&bytes[..n]);
        if digest != want.as_slice() {
            return Err(format!(
                "二级引导的附加 SHA-256 不符（镜像里 {}，独立复算 {}）",
                hex(digest),
                hex(&want)
            ));
        }
    }
    ranges.sort();
    Ok(BootloaderFacts {
        len,
        entry,
        segments,
        ranges,
        checksum,
        flash_mode: bytes[2],
        flash_size_freq: bytes[3],
        append_digest,
    })
}

/// 从镜像头的 `flash_size | flash_freq` 字节里解出**声明的 Flash 容量**。
///
/// 编码来自 esptool 的 `FLASH_SIZES`（`ESPLoader.FLASH_SIZES`，本仓库实测 4.7.0：
/// `{'1MB': 0, '2MB': 16, '4MB': 32, '8MB': 48, '16MB': 64, '32MB': 80, '64MB': 96, '128MB': 112}`
/// —— **表里的值已经是"高 4 位"的那个编码**，不是裸容量），高 4 位是容量、低 4 位是频率
/// （`FLASH_FREQUENCY`：`80m=0xF / 40m=0x0 / 26m=0x1 / 20m=0x2`）。
///
/// **为什么要解**：引导产物是"按某个容量构建的变体"（文件名/`sdkconfig` 都写着），
/// 与板级包 `[flash] len` 不一致时要说出来 —— 那说明拿错了变体。
pub fn flash_size_of_byte(byte: u8) -> Option<u32> {
    match (byte >> 4) & 0x0F {
        0 => Some(1 << 20),
        1 => Some(2 << 20),
        2 => Some(4 << 20),
        3 => Some(8 << 20),
        4 => Some(16 << 20),
        5 => Some(32 << 20),
        6 => Some(64 << 20),
        7 => Some(128 << 20),
        _ => None,
    }
}

/// `md5` —— 只要 16 字节摘要，够分区表用（**espressif 的分区表用 MD5，不是 CRC32**）。
pub mod md5 {
    /// 一轮的常量（RFC 1321）。
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];
    /// 每轮的左移位数。
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];

    /// 算 MD5（RFC 1321）。
    pub fn digest(data: &[u8]) -> [u8; 16] {
        let mut msg = data.to_vec();
        let bit_len = (data.len() as u64).wrapping_mul(8);
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bit_len.to_le_bytes());
        let mut a0: u32 = 0x67452301;
        let mut b0: u32 = 0xefcdab89;
        let mut c0: u32 = 0x98badcfe;
        let mut d0: u32 = 0x10325476;
        for chunk in msg.chunks_exact(64) {
            let mut m = [0u32; 16];
            for (i, w) in m.iter_mut().enumerate() {
                *w = u32::from_le_bytes([
                    chunk[i * 4],
                    chunk[i * 4 + 1],
                    chunk[i * 4 + 2],
                    chunk[i * 4 + 3],
                ]);
            }
            let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
            for i in 0..64 {
                let (f, g) = match i / 16 {
                    0 => ((b & c) | (!b & d), i),
                    1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                    2 => (b ^ c ^ d, (3 * i + 5) % 16),
                    _ => (c ^ (b | !d), (7 * i) % 16),
                };
                let tmp = d;
                d = c;
                c = b;
                let sum = a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(m[g]);
                b = b.wrapping_add(sum.rotate_left(S[i]));
                a = tmp;
            }
            a0 = a0.wrapping_add(a);
            b0 = b0.wrapping_add(b);
            c0 = c0.wrapping_add(c);
            d0 = d0.wrapping_add(d);
        }
        let mut out = [0u8; 16];
        for (i, v) in [a0, b0, c0, d0].iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
        out
    }

    /// 小写十六进制（日志与断言用）。
    pub fn hex(d: &[u8]) -> String {
        super::hex(d)
    }
}

/// 小写十六进制（日志与断言用）。
pub fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 分区对齐规则（**测试夹具**：与 `packages/chip/espressif/esp32c3/chip.toml` 的
    /// `[boot.idf] app_align / data_align` 同一个数）。
    fn rules() -> PartitionRules {
        PartitionRules {
            app_align: 0x10000,
            data_align: 0x1000,
        }
    }

    /// CSV 解析（`--partitions` 的输入）：名字/数字 subtype、K/M 后缀、注释、flags。
    #[test]
    fn partition_csv_parses_idf_format() {
        let csv = "# 注释\n\
                   name, type, subtype, offset, size\n\
                   nvs,      data, nvs,     0x9000,  16K\n\
                   phy_init, data, 1,       0xf000,  0x1000\n\
                   factory,  app,  factory, 0x10000, 1M\n";
        let parts = parse_partition_csv(csv).expect("CSV 应当能解析");
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0].label, "nvs");
        assert_eq!((parts[0].ptype, parts[0].subtype), (PART_TYPE_DATA, 0x02));
        assert_eq!((parts[0].offset, parts[0].size), (0x9000, 16 * 1024));
        assert_eq!((parts[1].ptype, parts[1].subtype), (PART_TYPE_DATA, 0x01));
        assert_eq!((parts[2].ptype, parts[2].subtype), (PART_TYPE_APP, 0x00));
        assert_eq!(parts[2].size, 1024 * 1024);
        // 错的行要**点名行号**，不许静默跳过
        let e = parse_partition_csv("nvs, data, nvs, 0x9000\n").expect_err("4 列必须报错");
        assert!(e.contains("第 1 行") && e.contains("5 列"), "{e}");
        let e =
            parse_partition_csv("x, app, factory, 0x10000, 0x1000\ny, weird, 0, 0x20000, 0x1000\n")
                .expect_err("type 不认识必须报错");
        assert!(e.contains("第 2 行") && e.contains("type"), "{e}");
    }

    /// 自定义 CSV → 打包：链路自洽（逐字节对拍官方的在 `crates/zl/tests/xtensa_build.rs`）。
    #[test]
    fn custom_csv_packs_into_a_table_that_round_trips() {
        let csv = "nvs, data, nvs, 0x9000, 16K\n\
                   otadata, data, ota, 0xd000, 8K\n\
                   phy_init, data, phy, 0xf000, 0x1000\n\
                   factory, app, factory, 0x10000, 1M\n";
        let parts = parse_partition_csv(csv).expect("CSV");
        let pt = pack_partition_table(&parts, &rules()).expect("打包");
        assert_eq!(pt.len(), PART_TABLE_MAX_LEN);
        let back = parse_partition_table(&pt).expect("读回");
        assert_eq!(back.parts, parts);
    }

    /// 自定义布局校验：不压表 / 条目不重叠 / 不越界；允许留洞。
    #[test]
    fn custom_layout_validation_rejects_overlap_and_pressure() {
        let ok = vec![
            Partition::new("nvs", "data", 0x02, 0x9000, 0x6000),
            Partition::new("factory", "app", 0x00, 0x10000, 0x100000),
        ];
        validate_partition_layout(&ok, 0x8000, 0x1000, 0x400000).expect("合法布局要过");

        // 压在分区表自身上
        let bad = vec![Partition::new("nvs", "data", 0x02, 0x8800, 0x1000)];
        let e = validate_partition_layout(&bad, 0x8000, 0x1000, 0x400000).expect_err("压表要拒");
        assert!(e.contains("压在分区表自身"), "{e}");

        // 条目重叠
        let bad = vec![
            Partition::new("a", "data", 0x02, 0x9000, 0x2000),
            Partition::new("b", "data", 0x02, 0xA000, 0x1000),
        ];
        let e = validate_partition_layout(&bad, 0x8000, 0x1000, 0x400000).expect_err("重叠要拒");
        assert!(e.contains("重叠"), "{e}");

        // 越过 Flash 容量
        let bad = vec![Partition::new("big", "app", 0x00, 0x10000, 0x800000)];
        let e = validate_partition_layout(&bad, 0x8000, 0x1000, 0x400000).expect_err("越界要拒");
        assert!(e.contains("越过板载 Flash 容量"), "{e}");
    }

    /// 一条 `factory` app 分区（测试夹具；真链路的条目来自芯片包）。
    fn factory_app(offset: u32, size: u32) -> Partition {
        Partition::new("factory", "app", PART_SUBTYPE_FACTORY, offset, size)
    }

    /// MD5 的自检：RFC 1321 附录 A.5 的七个标准向量。
    #[test]
    fn md5_matches_rfc1321_vectors() {
        let cases: [(&[u8], &str); 7] = [
            (b"", "d41d8cd98f00b204e9800998ecf8427e"),
            (b"a", "0cc175b9c0f1b6a831c399e269772661"),
            (b"abc", "900150983cd24fb0d6963f7d28e17f72"),
            (b"message digest", "f96b697d7cb7938d525a2f31aaf161d0"),
            (
                b"abcdefghijklmnopqrstuvwxyz",
                "c3fcd3d76192e4007dfb496cca67e13b",
            ),
            (
                b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
                "d174ab98d277d9f5a5611c2c9f419d9f",
            ),
            (
                b"12345678901234567890123456789012345678901234567890123456789012345678901234567890",
                "57edf4a22be3c955ac49da2e2107b67a",
            ),
        ];
        for (input, want) in cases {
            assert_eq!(md5::hex(&md5::digest(input)), want, "输入 {input:?}");
        }
        // 跨过 64 字节分块边界（填充长度 55/56/63/64 四种都要对；真值取自
        // 独立的 Python `hashlib.md5`，不是本实现自己的输出）
        assert_eq!(
            md5::hex(&md5::digest(&[0u8; 55])),
            "c9ea3314b91c9fd4e38f9432064fd1f2"
        );
        assert_eq!(
            md5::hex(&md5::digest(&[0u8; 56])),
            "e3c4dd21a9171fd39d208efa09bf7883"
        );
        assert_eq!(
            md5::hex(&md5::digest(&[0u8; 64])),
            "3b5d3c7d207e37dceeedd301e35e2e58"
        );
    }

    /// 一条 `factory` app 分区的表：逐字节断言（魔数、字段、MD5、补齐）。
    #[test]
    fn partition_table_is_byte_exact() {
        let t = pack_partition_table(&[factory_app(0x10000, 0x300000)], &rules()).expect("打包");
        assert_eq!(
            t.len(),
            PART_TABLE_MAX_LEN,
            "与 gen_esp32part.py 一样是 0xC00"
        );
        // 条目 0：魔数 AA 50、type 0、subtype 0、offset/size 小端、label "factory"、flags 0
        assert_eq!(&t[0..2], &[0xAA, 0x50]);
        assert_eq!(t[2], PART_TYPE_APP);
        assert_eq!(t[3], PART_SUBTYPE_FACTORY);
        assert_eq!(&t[4..8], &0x10000u32.to_le_bytes());
        assert_eq!(&t[8..12], &0x300000u32.to_le_bytes());
        assert_eq!(&t[12..19], b"factory");
        assert!(t[19..28].iter().all(|&b| b == 0), "label 右侧补 0");
        assert_eq!(&t[28..32], &0u32.to_le_bytes());
        // MD5 条目：EB EB + 14×FF + 16 字节 MD5（覆盖它之前的 32 字节）
        assert_eq!(&t[32..34], &[0xEB, 0xEB]);
        assert!(t[34..48].iter().all(|&b| b == 0xFF));
        assert_eq!(&t[48..64], &md5::digest(&t[..32]));
        // 结束标记处（第 64 字节起）是 0xFF 补齐
        assert!(t[64..].iter().all(|&b| b == 0xFF));
        // 读回来一致，且 MD5 独立复算相同
        let back = parse_partition_table(&t).expect("解析");
        assert_eq!(back.parts.len(), 1);
        assert_eq!(back.parts[0].label, "factory");
        assert_eq!(back.parts[0].offset, 0x10000);
        assert_eq!(back.parts[0].size, 0x300000);
        assert_eq!(back.md5, md5::digest(&t[..32]));
    }

    /// **IDF 默认单 app 表**的三条（`nvs` / `phy_init` / `factory`）逐字节断言。
    ///
    /// 修前这张表只有 `factory` 一条 ⇒ `nvs_flash_init()` 找不到 data/nvs 分区、
    /// PHY 校准数据不会持久化。这条把"三条都在、类型/子类型/偏移/大小与 IDF 默认表一致、
    /// 首尾相接"钉成字节断言（不是"看着对"）。
    #[test]
    fn partition_table_has_the_idf_singleapp_layout() {
        let parts = vec![
            Partition::new("nvs", "data", 0x02, 0x9000, 0x6000),
            Partition::new("phy_init", "data", 0x01, 0xF000, 0x1000),
            factory_app(0x10000, 0x300000),
        ];
        let t = pack_partition_table(&parts, &rules()).expect("打包");
        assert_eq!(t.len(), PART_TABLE_MAX_LEN);

        // 条目 0：`nvs, data, nvs, 0x9000, 0x6000`
        assert_eq!(&t[0..2], &[0xAA, 0x50]);
        assert_eq!(t[2], PART_TYPE_DATA, "nvs 是 data 分区");
        assert_eq!(
            t[3], 0x02,
            "data/nvs 的子类型是 0x02（gen_esp32part.py 的 SUBTYPES）"
        );
        assert_eq!(&t[4..8], &0x9000u32.to_le_bytes());
        assert_eq!(&t[8..12], &0x6000u32.to_le_bytes());
        assert_eq!(&t[12..16], b"nvs\0");
        assert_eq!(&t[28..32], &0u32.to_le_bytes());

        // 条目 1：`phy_init, data, phy, 0xF000, 0x1000`
        let p1 = PART_ENTRY_LEN;
        assert_eq!(&t[p1..p1 + 2], &[0xAA, 0x50]);
        assert_eq!(t[p1 + 2], PART_TYPE_DATA, "phy_init 是 data 分区");
        assert_eq!(t[p1 + 3], 0x01, "data/phy 的子类型是 0x01");
        assert_eq!(&t[p1 + 4..p1 + 8], &0xF000u32.to_le_bytes());
        assert_eq!(&t[p1 + 8..p1 + 12], &0x1000u32.to_le_bytes());
        assert_eq!(&t[p1 + 12..p1 + 21], b"phy_init\0");

        // 条目 2：`factory, app, factory, 0x10000, …`
        let p2 = PART_ENTRY_LEN * 2;
        assert_eq!(t[p2 + 2], PART_TYPE_APP);
        assert_eq!(t[p2 + 3], PART_SUBTYPE_FACTORY);
        assert_eq!(&t[p2 + 4..p2 + 8], &0x10000u32.to_le_bytes());

        // 三条**首尾相接**：分区表 @0x8000 占一个扇区 ⇒ nvs 0x9000 +0x6000 ⇒ phy 0xF000
        // +0x1000 ⇒ app 0x10000（IDF 默认表就是这么排的，重叠是烧上去不启动的那类错）
        // 三条的偏移/大小来自芯片包的条目表（`[boot.idf.partition.*]`）与 `partition_table_flash_size`
        assert_eq!(0x8000 + 0x1000, 0x9000);
        assert_eq!(0x9000 + 0x6000, 0xF000);
        assert_eq!(0xF000 + 0x1000, 0x10000);

        // MD5 覆盖**三条**（96 字节），之后是 `EB EB` + 14×FF + MD5，再往后补 0xFF
        let md5_at = PART_ENTRY_LEN * 3;
        assert_eq!(&t[md5_at..md5_at + 2], &[0xEB, 0xEB]);
        assert_eq!(&t[md5_at + 16..md5_at + 32], &md5::digest(&t[..md5_at]));
        assert!(t[md5_at + 32..].iter().all(|&b| b == 0xFF));

        // 读回来三条都在、顺序与字段不变
        let back = parse_partition_table(&t).expect("解析");
        assert_eq!(back.parts, parts);
        assert_eq!(back.parts[0].label, "nvs");
        assert_eq!(back.parts[1].label, "phy_init");
        assert_eq!(back.parts[2].label, "factory");
        assert_eq!(back.md5, md5::digest(&t[..md5_at]));
    }

    /// 两条条目时 MD5 覆盖**两条**（不是一条）。
    #[test]
    fn partition_table_md5_covers_every_entry() {
        let parts = vec![
            factory_app(0x10000, 0x300000),
            Partition {
                label: "nvs".to_string(),
                ptype: PART_TYPE_DATA,
                subtype: 0x02,
                offset: 0x9000,
                size: 0x6000,
                flags: 0,
            },
        ];
        // nvs 在 0x9000 与 app 不重叠；这里只验 MD5 覆盖范围
        let t = pack_partition_table(&parts, &rules()).expect("打包");
        // 两条条目 = 64 字节，MD5 条目占 64..80，MD5 在 80..96 且覆盖前 64 字节
        assert_eq!(&t[64..66], &[0xEB, 0xEB]);
        assert_eq!(&t[80..96], &md5::digest(&t[..64]));
        let back = parse_partition_table(&t).expect("解析");
        assert_eq!(back.parts.len(), 2);
        assert_eq!(back.parts[1].label, "nvs");
    }

    /// 坏 MD5、坏标签长度、未对齐偏移：三种都要**报错**（不是静默产出一张坏表）。
    #[test]
    fn partition_table_rejects_bad_inputs() {
        let mut t = pack_partition_table(&[factory_app(0x10000, 0x1000)], &rules()).expect("打包");
        t[48] ^= 0xFF; // 改一个 MD5 字节
        let e = parse_partition_table(&t).expect_err("MD5 被改坏必须报错");
        assert!(e.contains("MD5"), "{e}");

        let mut long = factory_app(0x10000, 0x1000);
        long.label = "way-too-long-label-x".to_string();
        assert!(
            pack_partition_table(&[long], &rules()).is_err(),
            "标签超过 16 字节必须报错"
        );

        let mut unaligned = factory_app(0x10000, 0x1000);
        unaligned.offset = 0x8000;
        let e =
            pack_partition_table(&[unaligned], &rules()).expect_err("app 分区偏移没对齐必须报错");
        assert!(e.contains("0x10000"), "{e}");
    }

    /// 合并：偏移/长度逐项可控，空隙补 0xFF，重叠/不平移都要报错。
    #[test]
    fn merge_asserts_offsets_and_lengths() {
        let boot = vec![0xE9u8; 16];
        let pt = vec![0xAAu8; 0x1000];
        let app = vec![0x11u8; 32];
        let m = merge_boot_chain(&[
            ChainPart {
                name: "bootloader",
                offset: 0,
                bytes: &boot,
            },
            ChainPart {
                name: "partition-table",
                offset: 0x8000,
                bytes: &pt,
            },
            ChainPart {
                name: "app",
                offset: 0x10000,
                bytes: &app,
            },
        ])
        .expect("合并");
        assert_eq!(
            m.parts,
            vec![
                PartSpan {
                    name: "bootloader".into(),
                    offset: 0,
                    len: 16
                },
                PartSpan {
                    name: "partition-table".into(),
                    offset: 0x8000,
                    len: 0x1000
                },
                PartSpan {
                    name: "app".into(),
                    offset: 0x10000,
                    len: 32
                },
            ]
        );
        assert_eq!(m.bytes.len(), 0x10000 + 32);
        assert_eq!(&m.bytes[0..16], &boot[..]);
        assert!(
            m.bytes[16..0x8000].iter().all(|&b| b == 0xFF),
            "空隙 = 0xFF"
        );
        assert_eq!(&m.bytes[0x8000..0x9000], &pt[..]);
        assert!(m.bytes[0x9000..0x10000].iter().all(|&b| b == 0xFF));
        assert_eq!(&m.bytes[0x10000..], &app[..]);

        // 不以偏移 0 开头 ⇒ 报错（ROM 只看偏移 0）
        let e = merge_boot_chain(&[ChainPart {
            name: "app",
            offset: 0x10000,
            bytes: &app,
        }])
        .expect_err("第一段不在偏移 0 必须报错");
        assert!(e.contains("偏移 0"), "{e}");

        // 重叠 ⇒ 报错
        let e = merge_boot_chain(&[
            ChainPart {
                name: "a",
                offset: 0,
                bytes: &[0u8; 64],
            },
            ChainPart {
                name: "b",
                offset: 32,
                bytes: &[0u8; 64],
            },
        ])
        .expect_err("重叠必须报错");
        assert!(e.contains("重叠"), "{e}");

        // 4 字节对齐
        let e = merge_boot_chain(&[
            ChainPart {
                name: "a",
                offset: 0,
                bytes: &[0u8; 4],
            },
            ChainPart {
                name: "b",
                offset: 6,
                bytes: &[0u8; 4],
            },
        ])
        .expect_err("未对齐必须报错");
        assert!(e.contains("4 的倍数"), "{e}");
    }

    /// 形状判定：合并镜像 / 裸应用镜像 / 都不是 —— 全靠字节，不靠文件名。
    #[test]
    fn shape_detection_is_byte_based() {
        let pt = pack_partition_table(&[factory_app(0x10000, 0x1000)], &rules()).expect("表");
        let mut app = vec![0u8; 32];
        app[0] = crate::image::ESP_IMAGE_MAGIC;
        app[12..14].copy_from_slice(&5u16.to_le_bytes());
        let mut boot = vec![0u8; 24];
        boot[0] = crate::image::ESP_IMAGE_MAGIC;
        let m = merge_boot_chain(&[
            ChainPart {
                name: "bootloader",
                offset: 0,
                bytes: &boot,
            },
            ChainPart {
                name: "partition-table",
                offset: 0x8000,
                bytes: &pt,
            },
            ChainPart {
                name: "app",
                offset: 0x10000,
                bytes: &app,
            },
        ])
        .expect("合并");
        assert_eq!(
            classify_flash_image(&m.bytes, 0x8000),
            FlashImageShape::BootChain {
                app_offset: 0x10000
            }
        );
        assert_eq!(
            classify_flash_image(&app, 0x8000),
            FlashImageShape::BareApp { chip_id: 5 }
        );
        assert_eq!(
            classify_flash_image(&[0u8; 64], 0x8000),
            FlashImageShape::NotEsp
        );
    }

    /// 二级引导校验：好的一份过；改 chip_id / 段落位置 / 校验和 / 超长都要点名。
    #[test]
    fn bootloader_verification_names_every_failure() {
        let dram = (0x3FC8_0000u32, 0x3FCE_0000u32);
        let iram = (0x4038_0000u32, 0x403E_0000u32);
        // 造一份最小合法引导：1 段（IRAM），入口在 IRAM，校验和按规范写
        let mut img = vec![0u8; crate::image::HEADER_LEN];
        img[0] = crate::image::ESP_IMAGE_MAGIC;
        img[1] = 1;
        img[4..8].copy_from_slice(&0x4038_0000u32.to_le_bytes());
        img[12..14].copy_from_slice(&5u16.to_le_bytes());
        img[23] = 0; // 不附 SHA-256，便于手算校验和
        let data = [0x01u8, 0x02, 0x03, 0x04];
        let mut seg = Vec::new();
        seg.extend_from_slice(&0x4038_0000u32.to_le_bytes());
        seg.extend_from_slice(&4u32.to_le_bytes());
        seg.extend_from_slice(&data);
        img.extend_from_slice(&seg);
        let mut checksum = crate::image::ESP_CHECKSUM_MAGIC;
        for b in data {
            checksum ^= b;
        }
        let pos = img.len();
        let pad = (16 - 1) - (pos % 16);
        img.resize(pos + pad, 0);
        img.push(checksum);
        let f = verify_bootloader_image(&img, 5, 0x8000, dram, iram).expect("合法引导应通过");
        assert_eq!(f.entry, 0x4038_0000);
        assert_eq!(f.segments, 1);
        assert_eq!(f.checksum, checksum);
        assert_eq!(f.ranges, vec![(0x4038_0000, 0x4038_0004)]);

        // chip_id 不对
        let mut bad = img.clone();
        bad[12] = 9;
        assert!(
            verify_bootloader_image(&bad, 5, 0x8000, dram, iram)
                .expect_err("chip_id 不符要报错")
                .contains("chip_id")
        );
        // 段落在 flash 映射窗口（0x4200_0000）而不是 SRAM
        let mut bad = img.clone();
        bad[crate::image::HEADER_LEN..crate::image::HEADER_LEN + 4]
            .copy_from_slice(&0x4200_0000u32.to_le_bytes());
        assert!(
            verify_bootloader_image(&bad, 5, 0x8000, dram, iram)
                .expect_err("段不在 SRAM 要报错")
                .contains("SRAM")
        );
        // 入口不在 IRAM
        let mut bad = img.clone();
        bad[4..8].copy_from_slice(&0x3FC8_0000u32.to_le_bytes());
        assert!(
            verify_bootloader_image(&bad, 5, 0x8000, dram, iram)
                .expect_err("入口不在 IRAM 要报错")
                .contains("IRAM")
        );
        // 校验和被改
        let mut bad = img.clone();
        let n = bad.len();
        bad[n - 1] ^= 0xFF;
        assert!(
            verify_bootloader_image(&bad, 5, 0x8000, dram, iram)
                .expect_err("校验和不对要报错")
                .contains("校验和")
        );
        // 比分区表偏移还长（补到 0x9000 之后长度检查先命中）
        let mut long = img.clone();
        long.resize(0x9000, 0xFF);
        assert!(
            verify_bootloader_image(&long, 5, 0x8000, dram, iram)
                .expect_err("超过分区表偏移要报错")
                .contains("0x8000")
        );
    }
}
