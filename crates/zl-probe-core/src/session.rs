//! **一次探针动作的请求与被搬走的通用小工具**（与厂商无关）。
//!
//! 为什么要这一层：Step 3 把 ESP / WCH 两条协议线的**每型号校验与会话**从
//! `crates/zl/src/probe.rs` 搬进各自的实现 crate（`zl-esp-rom` / `zl-wch-isp`）。
//! 搬走的那部分代码仍然要读「哪个能力、哪个产物、哪个串口、什么波特率」，也仍然要
//! 造 `E9303` / `E9304` / `E9309` 那几种点名错误 —— 这些**与厂商无关**的东西就放在这里，
//! 内核（`zl`）只负责把它们填好。
//!
//! * [`Request`]：命令面**只读**的部分（能力名、位置参数、`--port` / `--baud` /
//!   `--addr` / `--len` / `--chip` / `--dry-run`、是否 text 输出）；
//! * [`err`] / [`diag_usage`] / [`outside_flash`] / [`read_artifact`]：错误与产物读取的
//!   **唯一实现**（错误码、`detail` 键、措辞都在这里，各后端共用一份，绝不各抄一遍）；
//! * [`hex_upper`] / [`parse_u32_hex`]：报告与参数里的十六进制口径。
//!
//! 规范：[`spec/probes.md`](../../../spec/probes.md)。

use std::path::PathBuf;

use zl_diag::Diagnostic;

use crate::report::{ErrInfo, ErrKind};

/// 一次动作的请求（内核填、后端读）。
///
/// **字段全是命令面的事实**，没有一个是厂商知识：搬进实现 crate 的校验只读这些字段，
/// 再叠加芯片包里的每型号事实（[`crate::facts::ChipInfo`]）。
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    /// 能力名（`flash` / `verify` / `reset` / `read` / `erase` / …）。
    pub cap: &'a str,
    /// 位置参数（`zl probe read <地址> <长度>` 那种用法要吃它）。
    pub positionals: &'a [String],
    /// `--chip`：**只是显示名**（每型号事实来自芯片包，绝不用它换一套偏移/魔数）。
    pub chip: Option<&'a str>,
    /// `--port <串口设备>`。
    pub port: Option<&'a str>,
    /// `--serial <序列号>`：串口设备没有序列号可读，各后端只是**提示已忽略**。
    pub serial: Option<&'a str>,
    /// `--baud <整数>`。
    pub baud: Option<u32>,
    /// `--addr <十六进制>`。
    pub addr: Option<u32>,
    /// `--len <十六进制>`。
    pub len: Option<u32>,
    /// `--partition-table <bin|auto>`：**连分区表一起烧**（ESP ROM 引导用）。
    ///
    /// 取值有两种，含义由后端解释（`zl flash` 只有 esp-rom 这一个后端认它）：
    /// `auto` = 按芯片包 `[boot.idf.partition.*]` 打包；其它 = 一个 `partition-table.bin` 的路径。
    /// 为什么放在命令面上而不放芯片包里：**烧不烧分区表是使用者的决定**（默认不烧，
    /// 现有流程逐字节不变），芯片包只说"表在哪、能有多大"。
    pub partition_table: Option<&'a str>,
    /// `--partitions <file.csv>`：`--partition-table auto` 时用**这份自定义 CSB**
    /// （ESP-IDF `gen_esp32part.py` 的格式）代替芯片包默认表。
    ///
    /// 只影响 `auto`；给的是 `partition-table.bin` 路径时本字段不用（那是一张打好的表）。
    /// **app 分区偏移必须仍等于芯片包的 `[boot.esp-rom] app_offset`** —— 烧写偏移来自芯片包，
    /// 自定义表只用来换**数据分区布局**（例如更大的 nvs）。
    pub partitions: Option<&'a str>,
    /// `--dry-run`：只打印计划，**连串口都不打开**。
    pub dry_run: bool,
    /// 是否人读格式（`--format text`）：只有"将执行：…"那一行受影响。
    pub text: bool,
}

impl<'a> Request<'a> {
    /// 一次动作需要的产物路径（`None` 表示这个能力不吃产物）。
    ///
    /// `debug` **不走这里**：它吃的是带符号的 `app.elf`，提示语与格式判据都不一样
    /// （在 `zl` 的 `debug_elf` 里）。
    pub fn artifact_path(&self) -> Result<Option<PathBuf>, ErrInfo> {
        artifact_path_of(self.cap, self.positionals)
    }

    /// 产物路径 →「必须是 `.bin` 且非空」→ 字节。
    ///
    /// `prefix` / `suffix` 是**后端自己**的措辞（判据与错误码共用，提示语由协议 crate 给）：
    /// 消息形状是 `{prefix}（收到 .{ext}）{suffix}`，与搬迁前逐字相同。
    pub fn require_bin(&self, prefix: &str, suffix: &str) -> Result<(PathBuf, Vec<u8>), ErrInfo> {
        let path = self.artifact_path()?.ok_or_else(|| {
            err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[],
                Some("缺产物".to_string()),
            )
        })?;
        if !path.is_file() {
            return Err(err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[],
                Some(format!("产物不存在：{}", path.display())),
            ));
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_string();
        if ext != "bin" {
            return Err(err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[("want", "bin"), ("got", &ext)],
                Some(format!("{prefix}（收到 .{ext}）{suffix}")),
            ));
        }
        let bytes = read_artifact(&path)?;
        if bytes.is_empty() {
            return Err(err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[],
                Some(format!("产物是空的：{}", path.display())),
            ));
        }
        Ok((path, bytes))
    }
}

/// 一次动作需要的产物路径（**唯一实现**；`Request::artifact_path` 与 `zl` 的
/// `artifact_of` 都走这里，所以提示语只有一份）。
pub fn artifact_path_of(cap: &str, positionals: &[String]) -> Result<Option<PathBuf>, ErrInfo> {
    match cap {
        "flash" | "verify" => match positionals.first() {
            Some(p) => Ok(Some(PathBuf::from(p))),
            None => Err(err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[],
                Some(format!(
                    "能力 `{}` 需要产物，但没给。先构建真机档再指过来，例如：\n    \
                     zl build --release --target thumbv7m-none-eabi src/main.zl\n    \
                     zl flash target/zl-build/thumbv7m-release-<名字>-main/app.bin",
                    cap
                )),
            )),
        },
        _ => Ok(None),
    }
}

/// 造一个点名错误（码 + `kind` + 可选细节）。
pub fn err(kind: ErrKind, code: &str, args: &[(&str, &str)], note: Option<String>) -> ErrInfo {
    let mut d = Diagnostic::new(code);
    for (k, v) in args {
        d = d.arg(k, v);
    }
    if let Some(n) = note {
        d = d.note(n);
    }
    ErrInfo::from_diagnostic(kind, d)
}

/// `E9309` 用法错误。
///
/// **字面码 + 字面参数名**是有意的：`tools/check-diagnostic-args.py` 按
/// `Diagnostic::new("E…").arg("k", v)` 这两种写法取键，写成变量码它就看不到 ——
/// 于是模板里的 `{what}` 会被判成"没人提供"（占位符会变成洞）。所以这几个码
/// 走专门的小函数，而不是通用的 `err(code)`。
pub fn diag_usage(what: &str, note: Option<String>) -> ErrInfo {
    let mut d = Diagnostic::new("E9309").arg("what", what);
    if let Some(n) = note {
        d = d.note(n);
    }
    ErrInfo::from_diagnostic(ErrKind::Usage, d)
}

/// `E9304`：产物（或范围）与芯片 Flash 对不上 —— 串口引导**不做静默跳过**。
pub fn outside_flash(note: String) -> ErrInfo {
    err(ErrKind::ArtifactOutsideFlash, "E9304", &[], Some(note))
}

/// 读产物（失败点名 `E9303`）。
pub fn read_artifact(path: &std::path::Path) -> Result<Vec<u8>, ErrInfo> {
    std::fs::read(path).map_err(|e| {
        err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some(format!("读产物 {} 失败：{e}", path.display())),
        )
    })
}

/// 大写十六进制（`read` 的 `result.bytes`，可直接与 `app.bin` 对账）。
pub fn hex_upper(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02X}"));
    }
    out
}

/// 解析十六进制 `u32`（`--addr` / `--len` / 位置参数共用一份口径）。
pub fn parse_u32_hex(what: &str, v: &str) -> Result<u32, String> {
    let t = v.trim_start_matches("0x").trim_start_matches("0X");
    u32::from_str_radix(t, 16).map_err(|_| format!("{what} 需要十六进制数，收到 `{v}`"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request<'a>(cap: &'a str, positionals: &'a [String]) -> Request<'a> {
        Request {
            cap,
            positionals,
            chip: None,
            port: None,
            serial: None,
            baud: None,
            addr: None,
            len: None,
            partition_table: None,
            partitions: None,
            dry_run: false,
            text: true,
        }
    }

    #[test]
    fn missing_artifact_is_e9303() {
        let positionals: Vec<String> = Vec::new();
        let e = request("flash", &positionals)
            .artifact_path()
            .expect_err("没有产物要报错");
        assert_eq!(e.code, "E9303");
        assert!(
            e.notes.iter().any(|n| n.contains("`flash` 需要产物")),
            "notes = {:?}",
            e.notes
        );
    }

    #[test]
    fn capabilities_without_artifact_return_none() {
        let positionals: Vec<String> = Vec::new();
        assert!(
            request("reset", &positionals)
                .artifact_path()
                .expect("reset 不吃产物")
                .is_none()
        );
    }

    #[test]
    fn hex_helpers_share_one_notation() {
        assert_eq!(parse_u32_hex("--addr", "0x10000"), Ok(0x10000));
        assert_eq!(hex_upper(&[0x00, 0xA5, 0xFF]), "00A5FF");
        assert!(parse_u32_hex("--len", "zz").is_err());
    }
}
