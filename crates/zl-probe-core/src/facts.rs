//! **芯片包与板级包的事实**（与厂商无关：只读包里的数据，不解释协议）。
//!
//! 为什么在 `zl-probe-core`：Step 3 把 ESP / WCH 两条协议线的每型号校验搬进各自的
//! 实现 crate 之后，它们仍然要问「这颗芯片的 Flash 窗口多大、有没有 `[boot.esp-rom]` /
//! `[boot.wch-isp]`」「板子的 Flash 器件多大」。这三个问题的**取数口径**（允许经过板级包、
//! 深度上限 3、找不到就是 `None` 绝不猜）与厂商无关，于是放在共享层，一份实现。
//!
//! **这里没有分支、没有默认值**：字段缺就是 `None`，由各后端自己点名报错。

use std::path::Path;

/// 芯片事实（Flash 范围、型号名、内核、**ROM 串口引导条件**）——来自依赖里的芯片包。
pub struct ChipInfo {
    /// Flash 起始地址（芯片包 `flash_origin`）。
    pub origin: u32,
    /// Flash 映射窗口长度（芯片包 `flash_len`；**不是**器件容量）。
    pub len: u32,
    /// 芯片包 `[chip] name`。
    pub name: String,
    /// 内核名（芯片包 `[chip] core`；空则不填）。
    pub cpu: Option<String>,
    /// `[boot.uart]`：串口引导的**每型号**条件（来源 AN2606）；没声明就是 `None`。
    pub boot: Option<zl_pkg::ChipBoot>,
    /// `[boot.esp-rom]`：**ESP ROM 下载协议**的每型号条件（来源 `espressif/esptool`）；
    /// 没声明就是 `None`（⇒ `protocol = "esp-rom"` 的探针会点名 `E9320`）。
    pub boot_esp: Option<zl_pkg::ChipBootEsp>,
    /// `[boot.idf]`：**引导链装配事实**（二级引导偏移 / 分区表偏移）。
    /// 与 `[boot.esp-rom]`（怎么把镜像灌进去）分工不同：这是"Flash 上怎么摆才能启动"。
    pub boot_idf: Option<zl_pkg::ChipBootIdf>,
    /// `[boot.wch-isp]`：**WCH ISP 下载协议**的每型号条件（来源 `ch32-rs/wchisp` +
    /// WCH 官方评估板说明书）；没声明就是 `None`（⇒ `protocol = "wch-isp"` 点名 `E9320`）。
    pub boot_isp: Option<zl_pkg::ChipBootIsp>,
    /// `[boot.stk500]`：**AVR STK500(v1) 串口引导**的每型号条件（页大小 / Flash 起始 /
    /// 引导波特率；来源 ATmega328P 数据手册 §27.5 + Optiboot）；没声明就是 `None`
    /// （⇒ `protocol = "stk500"` 点名 `E9320` + `missing = boot.stk500`）。
    pub boot_stk500: Option<zl_pkg::ChipBootStk500>,
    /// `[boot.stc-isp]`：**STC ISP 串口下载**的每型号条件（握手/下载波特率、写块大小、
    /// ISP 时钟、串口引脚、进法；来源 STC8H 手册 §8.2 p.797-798、§8.3 p.799-805）；
    /// 没声明就是 `None`（⇒ `protocol = "stc-isp"` 点名 `E9320` + `missing = boot.stc-isp`）。
    pub boot_stc_isp: Option<zl_pkg::ChipBootStcIsp>,
}

/// 从项目清单（`zl.toml`）的依赖里取芯片事实；找不到就是 `None`（**不猜**）。
pub fn chip_of(manifest: &Path) -> Option<ChipInfo> {
    let root = manifest.parent().unwrap_or(Path::new("."));
    let text = std::fs::read_to_string(manifest).ok()?;
    let m = zl_pkg::parse_manifest(&text).ok()?;
    chip_in(&m, root, root, 0)
}

/// 在清单的依赖里找芯片包；**允许经过板级包**（`spec/packages.md` §3：
/// "板卡依赖芯片，应用只写板卡即可"）—— 否则 `[dependencies]` 里只有板级包的工程会拿不到
/// Flash 范围与引导条件，凡是用芯片事实的后端都会误报"没有芯片包"。
///
/// 深度上限 3（应用 → 板级包 → 芯片包），且**不猜**：找不到就是 `None`，由各后端点名报错。
fn chip_in(
    m: &zl_pkg::Manifest,
    requester_root: &Path,
    project_root: &Path,
    depth: usize,
) -> Option<ChipInfo> {
    if depth > 3 {
        return None;
    }
    for dep in &m.deps {
        let Some(dir) = zl_pkg::resolve_dep_dir(dep, requester_root, project_root) else {
            continue;
        };
        if dir.join("chip.toml").is_file()
            && let Ok(chip) = zl_pkg::load_chip(&dir)
        {
            return Some(ChipInfo {
                origin: chip.flash.0,
                len: chip.flash.1,
                name: chip.name.clone(),
                cpu: (!chip.cpu.is_empty()).then(|| chip.cpu.clone()),
                boot: chip.boot.clone(),
                boot_esp: chip.boot_esp.clone(),
                boot_idf: chip.boot_idf.clone(),
                boot_isp: chip.boot_isp.clone(),
                boot_stk500: chip.boot_stk500.clone(),
                boot_stc_isp: chip.boot_stc_isp.clone(),
            });
        }
        // 板级包/中间包：看它自己的依赖（相对路径以**它自己**的目录为基准）
        let zl = dir.join("zl.toml");
        if zl.is_file()
            && let Ok(text) = std::fs::read_to_string(&zl)
            && let Ok(inner) = zl_pkg::parse_manifest(&text)
            && let Some(c) = chip_in(&inner, &dir, project_root, depth + 1)
        {
            return Some(c);
        }
    }
    None
}

/// **板级 Flash 器件容量**（`[flash] len`）——从清单的**直接依赖**里的板级包读。
///
/// 为什么必须问板级包：ESP32-C3 裸片里没有 Flash，容量在模组/板子上；芯片包的
/// `flash_origin/flash_len` 是**地址映射窗口**，把它当器件容量就会放行越界写入
/// （那是"编造事实"，而范围检查的全部意义就是不编）。
pub fn board_flash_of(manifest: Option<&Path>) -> Option<zl_pkg::BoardFlash> {
    let manifest = manifest?;
    let root = manifest.parent().unwrap_or(Path::new("."));
    let text = std::fs::read_to_string(manifest).ok()?;
    let m = zl_pkg::parse_manifest(&text).ok()?;
    for dep in &m.deps {
        let Some(dir) = zl_pkg::resolve_dep_dir(dep, root, root) else {
            continue;
        };
        let zl = dir.join("zl.toml");
        if !zl.is_file() {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&zl) else {
            continue;
        };
        let Ok(bm) = zl_pkg::parse_manifest(&text) else {
            continue;
        };
        if let Some(f) = bm.flash
            && f.len > 0
        {
            return Some(f);
        }
    }
    None
}
