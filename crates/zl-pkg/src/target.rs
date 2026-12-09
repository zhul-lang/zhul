//! **指令集 / 目标**：CPU 核心的编译事实（`kind = "target"`，见 `spec/packages.md` §4.2）。
//!
//! 为什么要把它从编译器里搬出来：主流工业芯片的**核心**就那么几类（Cortex-M0/M0+/M3/M4/M4F，
//! 将来还有 RISC-V 等），而型号成百上千。做成数据之后，新增一类核心的代价是**写一个包**；
//! 芯片包只声明它用哪个核心（`[chip] target` 写三元组）。
//!
//! 与探针包同一套机制：内容 `include_str!` 进二进制，`zl pkg install --builtin` 物化到 `$ZL_HOME`。

use std::path::Path;

use zl_diag::Diagnostic;

/// 浮点 ABI。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatAbi {
    /// 完全软件浮点。
    Soft,
    /// 参数用整数寄存器、运算用 FPU。
    Softfp,
    /// 参数与运算都走 FPU。
    Hard,
}

impl FloatAbi {
    /// `-mfloat-abi` 的取值。
    pub fn as_str(self) -> &'static str {
        match self {
            FloatAbi::Soft => "soft",
            FloatAbi::Softfp => "softfp",
            FloatAbi::Hard => "hard",
        }
    }

    /// 从规范写法解析。
    pub fn parse(s: &str) -> Option<FloatAbi> {
        Some(match s {
            "soft" => FloatAbi::Soft,
            "softfp" => FloatAbi::Softfp,
            "hard" => FloatAbi::Hard,
            _ => return None,
        })
    }
}

/// 一个指令集（CPU 核心）的编译事实。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Targeting {
    /// 包名（`zhul/cortex-m4f`）。
    pub name: String,
    /// 目标三元组。
    pub triple: String,
    /// `-mcpu` 取值（Arm）。非 Arm 核留空 —— 那时用 `arch`。
    pub cpu: String,
    /// `-march` 取值（如 `rv32imc`）。**非空表示这是非 Arm 核**：
    /// clang 对 RISC-V 用 `-march`/`-mabi`，`-mcpu` 不适用；`thumb2`/`has_fpu`
    /// 这些 Arm 概念对它们也没有意义（解析时按"无"处理，不当成错误）。
    pub arch: Option<String>,
    /// `-mabi` 取值（如 `ilp32`）。
    pub abi: Option<String>,
    /// 浮点 ABI。
    pub float_abi: FloatAbi,
    /// `-mfpu` 取值；**为空表示没有 FPU**。
    pub fpu: Option<String>,
    /// 是否有 Thumb-2。
    pub thumb2: bool,
    /// 是否有**硬件**除法（32 位；`u64`/`i64` 在任何 Cortex-M / RV32 上都没有硬件指令）。
    pub hw_divide: bool,
    /// 这个核是否**自带软件除法实现**（`zl_rt_softdiv.c` 的符号名与它的 libcall 约定对不对得上）。
    ///
    /// 缺省 `true`：内置的 12 个指令集包都接了那份源码。`false` 表示这个核**没有**可用的
    /// 软除法 ⇒ 程序里一旦出现 `/`、`%`（32 位且无硬件除法，或任何 64 位），
    /// `zl build` 就在**编译期**点名 `E9313`，而不是拖到链接期只报 `undefined symbol`
    /// （见 `spec/packages.md` §4.2 与 `crates/zl-rt/src/lib.rs` 的 `SoftDivPlan`）。
    pub soft_div: bool,
    /// 说明。
    pub notes: Option<String>,
}

impl Targeting {
    /// 有没有浮点单元。**没有它就不允许程序里出现浮点**（见 `spec/packages.md` §4.2）。
    pub fn has_fpu(&self) -> bool {
        self.fpu.is_some()
    }

    /// 传给 C 编译器的目标相关参数（**唯一来源**：别处不许再写 `-mcpu=`）。
    pub fn cc_flags(&self) -> Vec<String> {
        let mut out = vec![format!("--target={}", self.triple)];
        if let Some(arch) = &self.arch {
            // 非 Arm：`-march` / `-mabi`；`-mcpu` 与 `-mfpu`/`-mfloat-abi` 都不适用
            out.push(format!("-march={arch}"));
            if let Some(abi) = &self.abi {
                out.push(format!("-mabi={abi}"));
            }
            return out;
        }
        out.push(format!("-mcpu={}", self.cpu));
        if let Some(fpu) = &self.fpu {
            out.push(format!("-mfpu={fpu}"));
        }
        out.push(format!("-mfloat-abi={}", self.float_abi.as_str()));
        out
    }

    /// 目标描述（打印用）。
    pub fn describe(&self) -> String {
        if let Some(arch) = &self.arch {
            return format!("{}（{}，{}，非 Arm 核）", self.name, self.triple, arch);
        }
        match &self.fpu {
            Some(f) => format!(
                "{}（{}，{}，硬浮点 {}）",
                self.name, self.triple, self.cpu, f
            ),
            None => format!("{}（{}，{}，无 FPU）", self.name, self.triple, self.cpu),
        }
    }
}

/// 内置指令集包（`packages/target/**` 是唯一来源）。
pub const BUILTIN_TARGETS: &[(&str, &str)] = &[
    (
        "zhul/cortex-m0",
        include_str!("../../../packages/target/zhul/cortex-m0/target.toml"),
    ),
    (
        "zhul/cortex-m0plus",
        include_str!("../../../packages/target/zhul/cortex-m0plus/target.toml"),
    ),
    (
        "zhul/cortex-m3",
        include_str!("../../../packages/target/zhul/cortex-m3/target.toml"),
    ),
    (
        "zhul/cortex-m4",
        include_str!("../../../packages/target/zhul/cortex-m4/target.toml"),
    ),
    (
        "zhul/cortex-m4f",
        include_str!("../../../packages/target/zhul/cortex-m4f/target.toml"),
    ),
    (
        "zhul/cortex-m7",
        include_str!("../../../packages/target/zhul/cortex-m7/target.toml"),
    ),
    (
        "zhul/cortex-m33",
        include_str!("../../../packages/target/zhul/cortex-m33/target.toml"),
    ),
    (
        "zhul/cortex-m23",
        include_str!("../../../packages/target/zhul/cortex-m23/target.toml"),
    ),
    (
        "zhul/cortex-m55",
        include_str!("../../../packages/target/zhul/cortex-m55/target.toml"),
    ),
    (
        "zhul/rv32imc",
        include_str!("../../../packages/target/zhul/rv32imc/target.toml"),
    ),
    (
        "zhul/rv32ec",
        include_str!("../../../packages/target/zhul/rv32ec/target.toml"),
    ),
    (
        "zhul/rv32imac",
        include_str!("../../../packages/target/zhul/rv32imac/target.toml"),
    ),
    (
        // 8 位 AVR（avr5）：**不走 C 编译器**，`zl build` 在调 `cc` 之前就分流到
        // 自研后端 `zl-cgen-avr`（自己出机器码 + 自己的 Intel HEX）。
        "zhul/avr",
        include_str!("../../../packages/target/zhul/avr/target.toml"),
    ),
    // Xtensa LX7（ESP32-S3）：目前只作目标身份（自研后端未实现，见 docs/22 H8）。
    (
        "espressif/xtensa-lx7",
        include_str!("../../../packages/target/espressif/xtensa-lx7/target.toml"),
    ),
    // 8051（MCS-51 核，STC8H8K64U）：同样由自研后端直接出机器码（不经 sdcc/Keil）。
    (
        "stc/mcs51",
        include_str!("../../../packages/target/stc/mcs51/target.toml"),
    ),
];

/// 解析一段 `target.toml`。
pub fn parse_target(text: &str, path: &str) -> Result<Targeting, Vec<Diagnostic>> {
    let toml = crate::parse_toml(text)
        .map_err(|e| vec![Diagnostic::new("E9311").note(format!("{path}：TOML 解析失败：{e}"))])?;
    let sec = toml
        .get("target")
        .ok_or_else(|| vec![Diagnostic::new("E9311").note(format!("{path}：缺少 [target] 段"))])?;
    let field = |k: &str| sec.get(k).and_then(|v| v.as_str()).map(|s| s.to_string());
    let bad = |what: &str| vec![Diagnostic::new("E9311").note(format!("{path}：{what}"))];

    let name = field("name").ok_or_else(|| bad("缺少 name"))?;
    let triple = field("triple").ok_or_else(|| bad("缺少 triple"))?;
    // 非 Arm 核没有 `-mcpu` 概念：缺 `cpu` 时若给了 `arch` 就允许（否则仍报错）
    let cpu = field("cpu").unwrap_or_default();
    // 非 Arm 核（RISC-V 等）用 `arch` + 可选 `abi`；Arm 核用 `float_abi`
    let arch = field("arch").filter(|a| !a.trim().is_empty());
    let riscv_abi = field("mabi").filter(|a| !a.trim().is_empty());
    let float_abi = match field("float_abi") {
        Some(abi) => FloatAbi::parse(&abi)
            .ok_or_else(|| bad("float_abi 必须是 soft / softfp / hard 之一"))?,
        None if arch.is_some() => FloatAbi::Soft, // 非 Arm：此字段不适用，按 soft 占位
        None => return Err(bad("缺少 float_abi（soft / softfp / hard）")),
    };
    // `fpu = "none"` 之类的写法要**明确**表示"没有 FPU"：以前它会被当成一个 FPU 名字，
    // 于是 `has_fpu()` 返回 true、`-mfpu=none` 还会塞给编译器 —— 包作者很自然这么写，是个陷阱。
    let fpu = field("fpu").filter(|f| {
        !matches!(
            f.trim().to_ascii_lowercase().as_str(),
            "none" | "no" | "-" | "false"
        )
    });
    // 硬/软浮点 ABI 与有无 FPU 必须自洽，否则产物会很难查（Arm 概念，非 Arm 核跳过）
    if arch.is_none() && float_abi == FloatAbi::Hard && fpu.is_none() {
        return Err(bad("float_abi = hard 但没有 fpu"));
    }
    let flag = |k: &str, dflt: bool| sec.get(k).and_then(|v| v.as_bool()).unwrap_or(dflt);
    Ok(Targeting {
        name,
        triple,
        cpu,
        arch,
        abi: riscv_abi,
        float_abi,
        fpu,
        // Arm 概念：非 Arm 核按"无"处理（不误导也不报错）
        thumb2: flag("thumb2", false),
        hw_divide: flag("hw_divide", false),
        // 缺省 true：没写这一行 = "这个核用运行时自带的软除法"（内置 12 个包都是）。
        // 写了 `soft_div = false` 的包会被 `E9313` 那条判定当成"没有软除法可用"。
        soft_div: flag("soft_div", true),
        notes: field("notes"),
    })
}

/// 内置指令集包全部解析出来。
pub fn builtin_targets() -> Vec<Targeting> {
    BUILTIN_TARGETS
        .iter()
        .filter_map(|(name, text)| parse_target(text, name).ok())
        .collect()
}

/// 内置指令集包里**解析失败**的那些（包名 + 失败原因）。
///
/// 为什么要单独暴露：`builtin_targets()` 用的是 `filter_map(…ok())` —— 解析失败的包会
/// **从「可用目标」列表里静默消失**。我漏写 `cpu` 时就是这么丢的：命令只报「未知目标」，
/// 不告诉你"其实有这个包、只是它自己坏了"，只能靠数列表长度发现。
/// 门禁与测试用这个函数把这些包**点名报出来**。
pub fn broken_builtin_targets() -> Vec<(String, String)> {
    BUILTIN_TARGETS
        .iter()
        .filter_map(|(name, text)| match parse_target(text, name) {
            Ok(_) => None,
            Err(diags) => Some((
                (*name).to_string(),
                diags
                    .iter()
                    .map(|d| d.message().to_string())
                    .collect::<Vec<_>>()
                    .join("；"),
            )),
        })
        .collect()
}

/// 按**包名或三元组**找内置指令集。
///
/// 先按名字精确匹配，再按三元组匹配（同一三元组可能有多个核心，例如 `thumbv6m-none-eabi`
/// 同时是 M0 与 M0+ —— 那时取列在前面的那个，并在文档里写明）。
pub fn builtin_target(key: &str) -> Option<Targeting> {
    let all = builtin_targets();
    if let Some(t) = all.iter().find(|t| t.name == key) {
        return Some(t.clone());
    }
    all.into_iter().find(|t| t.triple == key)
}

/// 从已安装的指令集包里找（`$ZL_HOME/packages/<命名空间>/<名字>/target.toml`）。
pub fn installed_target(key: &str) -> Option<Targeting> {
    let (ns, name) = if let Some((ns, name)) = key.split_once('/') {
        (ns.to_string(), name.to_string())
    } else {
        // 三元组形态：在内置表里找它的包名
        let t = builtin_target(key)?;
        let (ns, name) = t.name.split_once('/')?;
        (ns.to_string(), name.to_string())
    };
    let dir = crate::zl_home().join("packages").join(&ns).join(&name);
    let path = dir.join("target.toml");
    let text = std::fs::read_to_string(&path).ok()?;
    parse_target(&text, &path.display().to_string()).ok()
}

/// 解析目标：**已安装的包优先**（社区可以覆盖内置），否则用内置的。
pub fn resolve_target(key: &str) -> Option<Targeting> {
    installed_target(key).or_else(|| builtin_target(key))
}

/// 把内置指令集包物化到 `$ZL_HOME/packages/`（与探针包同一入口）。
pub fn install_builtin_targets(home: &Path) -> Result<Vec<String>, String> {
    let mut written = Vec::new();
    for (name, text) in BUILTIN_TARGETS {
        let (ns, short) = name
            .split_once('/')
            .ok_or_else(|| format!("内置指令集包名不合法：{name}"))?;
        let dir = home.join("packages").join(ns).join(short);
        std::fs::create_dir_all(&dir).map_err(|e| format!("建目录 {} 失败：{e}", dir.display()))?;
        let path = dir.join("target.toml");
        let same = std::fs::read_to_string(&path)
            .map(|old| old == *text)
            .unwrap_or(false);
        if !same {
            std::fs::write(&path, text).map_err(|e| format!("写 {} 失败：{e}", path.display()))?;
            written.push((*name).to_string());
        }
    }
    Ok(written)
}

#[cfg(test)]
mod fpu_none_tests {
    use super::*;

    /// `fpu = "none"` 必须表示**没有 FPU**。
    ///
    /// 以前它被当成一个 FPU 名字：`has_fpu()` 返回 true、`-mfpu=none` 还会传给编译器 ——
    /// 而包作者很自然会写 `none`（我写 M23 包时就这么写了，被自己新加的测试抓住）。
    #[test]
    fn an_explicit_none_fpu_means_no_fpu() {
        let text = r#"
[target]
name        = "acme/cortex-m23x"
triple      = "thumbv8m.base-none-eabi"
cpu         = "cortex-m23"
float_abi   = "soft"
fpu         = "none"
thumb2      = true
hw_divide   = false
"#;
        let t = parse_target(text, "target.toml").expect("应能解析");
        assert!(!t.has_fpu(), "fpu = none 不该算有 FPU");
        assert!(
            !t.cc_flags().iter().any(|f| f.starts_with("-mfpu=")),
            "不该把 -mfpu=none 传给编译器：{:?}",
            t.cc_flags()
        );
    }
}
