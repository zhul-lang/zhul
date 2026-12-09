//! `zl pkg` —— 社区包标准（`spec/packages.md`）的工具面。
//!
//! - `zl pkg check <目录> [--json]`：按标准逐条校验，给出错误码与位置
//! - `zl pkg init <命名空间/名字> [--kind <种类>] [--dir <目录>]`：生成合规骨架
//!
//! 校验逻辑**不在这里**：它只有一份实现（`zl_pkg::standard::validate_package`），
//! 仓库门禁 `tools/check-packages.py` 调用的也是它。

use std::path::{Path, PathBuf};

use std::process::ExitCode;

/// 工具链版本（`zl` 字段比对这个）。
pub const TOOLCHAIN_VERSION: &str = env!("CARGO_PKG_VERSION");

/// `zl pkg <子命令>`。
pub fn cmd_pkg(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("check") => cmd_check(&args[1..]),
        Some("init") => cmd_init(&args[1..]),
        Some("install") => cmd_install(&args[1..]),
        Some("remove") | Some("rm") | Some("uninstall") => cmd_remove(&args[1..]),
        Some("list") => cmd_list(&args[1..]),
        Some("update") | Some("upgrade") => cmd_update(&args[1..]),
        Some("--help") | None => {
            print_usage();
            if args.is_empty() {
                ExitCode::from(2)
            } else {
                ExitCode::SUCCESS
            }
        }
        Some(other) => {
            eprintln!("error[E8001]: 未知的 pkg 子命令：{other}");
            print_usage();
            ExitCode::from(2)
        }
    }
}

fn print_usage() {
    println!(
        "\
zl pkg —— 社区包工具（标准见 spec/packages.md）

用法：
  zl pkg check [<目录>] [--json]     按标准校验包（默认当前目录）
  zl pkg init <命名空间/名字> [--kind <种类>] [--dir <目录>]
                                     生成合规骨架（默认 kind = lib）
  zl pkg install [<来源>] [-g] [--frozen]
                                     装依赖到 zl_deps/（-g 装到 $ZL_HOME）并写 zl.lock
        --path <目录> / --git <仓库> [--tag|--branch|--rev] / gh:<属主>/<仓库>
  zl pkg install <命名空间/名字> [--version <要求>] [--registry <来源>]
                                     从索引注册表安装（来源可为本地目录 / file:// / https://）
  zl pkg remove <命名空间/名字> [-g]  删掉依赖（同时更新清单与 zl.lock）
  zl pkg list
  zl pkg update [<命名空间/名字>]   重新解析依赖并重写 zl.lock（清单不动） [-g] [--json]          列出已安装的依赖

种类：{}",
        zl_pkg::standard::KINDS.join(" / ")
    );
}

fn cmd_check(args: &[String]) -> ExitCode {
    let json = args.iter().any(|a| a == "--json");
    let dir: PathBuf = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let report = zl_pkg::standard::validate_package(&dir, TOOLCHAIN_VERSION);

    if json {
        let mut s = String::from("{\n");
        s.push_str(&format!(
            "  \"package\": {},\n  \"dir\": {},\n  \"kind\": {},\n  \"version\": {},\n  \"ok\": {},\n  \"diagnostics\": [\n",
            zl_diag::json_string(&report.manifest.name),
            zl_diag::json_string(&dir.display().to_string()),
            zl_diag::json_string(&report.manifest.kind),
            zl_diag::json_string(&report.manifest.version),
            report.is_ok()
        ));
        for (i, d) in report.diagnostics.iter().enumerate() {
            if i > 0 {
                s.push_str(",\n");
            }
            s.push_str(&format!(
                "    {{\"code\":{},\"message\":{},\"notes\":[{}]}}",
                zl_diag::json_string(d.code()),
                zl_diag::json_string(d.message()),
                d.notes()
                    .iter()
                    .map(|n| zl_diag::json_string(n))
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        s.push_str("\n  ]\n}\n");
        print!("{s}");
    } else if report.is_ok() {
        println!(
            "{} ok：{}（{} {}）符合 spec/packages.md",
            dir.display(),
            report.manifest.name,
            report.manifest.kind,
            report.manifest.version
        );
    } else {
        for d in &report.diagnostics {
            eprintln!("error[{}]: {}", d.code(), d.message());
            for n in d.notes() {
                eprintln!("  = {n}");
            }
        }
        eprintln!(
            "\n{} 有 {} 处不符合 spec/packages.md",
            dir.display(),
            report.diagnostics.len()
        );
    }

    if report.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// `zl new <目录>`：应用骨架的便捷入口（等价于 `zl pkg init demo/<目录> --kind app`）。
///
/// 为什么单独做一个命令：新用户的第一条命令不该是"先想一个命名空间"——
/// 目录名就是应用名，命名空间默认 `demo`；要正式名字再传 `--name github/you/app`。
pub fn cmd_new(args: &[String]) -> ExitCode {
    let dir = match args.iter().find(|a| !a.starts_with("--")) {
        Some(d) => d.clone(),
        None => {
            eprintln!("error[E8001]: 用法：zl new <目录> [--name <命名空间/名字>]");
            return ExitCode::from(2);
        }
    };
    let short = std::path::Path::new(&dir)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("app")
        .to_string();
    // 目录名可能带大写/下划线：包名规则要求小写字母开头，这里做个最小归一。
    let short: String = short
        .chars()
        .map(|c| {
            if c.is_ascii_uppercase() {
                c.to_ascii_lowercase()
            } else {
                c
            }
        })
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let name = flag(args, "--name").unwrap_or_else(|| format!("demo/{short}"));
    let inner = vec![
        name,
        "--kind".to_string(),
        "app".to_string(),
        "--dir".to_string(),
        dir,
    ];
    cmd_init(&inner);
    ExitCode::SUCCESS
}

fn cmd_init(args: &[String]) -> ExitCode {
    let Some(name) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("error[E8001]: 用法：zl pkg init <命名空间/名字> [--kind <种类>] [--dir <目录>]");
        return ExitCode::from(2);
    };
    let kind = flag(args, "--kind").unwrap_or_else(|| "lib".to_string());
    if !zl_pkg::standard::KINDS.contains(&kind.as_str()) {
        eprintln!(
            "error[E9143]: 未知的包种类：{kind}（可用：{}）",
            zl_pkg::standard::KINDS.join(" / ")
        );
        return ExitCode::from(2);
    }
    if !zl_pkg::standard::is_valid_package_name(name) {
        eprintln!("error[E9141]: 包名不合规：{name}（写成 `命名空间/名字`，小写字母开头）");
        return ExitCode::from(2);
    }
    let short = name.split_once('/').map(|(_, n)| n).unwrap_or(name);
    let dir = flag(args, "--dir")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(short));

    if dir.join("zl.toml").is_file() {
        eprintln!("error[E8001]: {} 已经有 zl.toml，不覆盖", dir.display());
        return ExitCode::from(2);
    }

    if let Err(e) = scaffold(&dir, name, short, &kind) {
        eprintln!("error[E8001]: 生成失败：{e}");
        return ExitCode::from(3);
    }

    println!("已生成 {kind} 包骨架：{}", dir.display());
    for f in scaffold_files(&kind) {
        println!("  {f}");
    }
    // 生成后立刻自校验：脚手架必须**天然合规**，否则标准就白写了
    let report = zl_pkg::standard::validate_package(&dir, TOOLCHAIN_VERSION);
    if report.is_ok() {
        println!("自校验：符合 spec/packages.md ✓");
        if kind == "app" {
            println!("下一步：");
            println!(
                "  zl build {}/src/main.zl --run     # 先在宿主档跑起来（不需要硬件）",
                dir.display()
            );
            println!(
                "  zl test  {}/src/main.zl          # 跑 test 块",
                dir.display()
            );
            println!("  上真机前在 zl.toml 加板级/芯片包依赖，然后 zl build ... --target <目标>");
        }
        ExitCode::SUCCESS
    } else {
        eprintln!("error[E8001]: 生成的骨架竟然不合规（这是工具链的 bug）：");
        for d in &report.diagnostics {
            eprintln!("  [{}] {}", d.code(), d.message());
        }
        ExitCode::from(3)
    }
}

/// `zl pkg install`：把依赖物化到 `zl_deps/` 并写 `zl.lock`。
fn cmd_install(args: &[String]) -> ExitCode {
    let global = args.iter().any(|a| a == "-g" || a == "--global");
    let frozen = args.iter().any(|a| a == "--frozen");
    let positional: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();

    // `--builtin`：把**装好 zl 就自带**的包（主流探针）物化到全局目录。
    //
    // 为什么要有这条：烧写是"第一次上板"就会用到的动作，不该要求用户先自己写一个包。
    // ST-Link / J-Link / CMSIS-DAP 属于"装上就该能用"的一类；自定义探针仍走普通包机制。
    if args.iter().any(|a| a == "--builtin") {
        let home = zl_pkg::zl_home();
        let targets = match zl_pkg::target::install_builtin_targets(&home) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("error[E8001]: 安装内置指令集包失败：{e}");
                return ExitCode::from(3);
            }
        };
        return match zl_pkg::builtin::install_builtin_probes(&home) {
            Ok(written) if written.is_empty() => {
                println!(
                    "内置包已是最新（{}）：{}",
                    home.display(),
                    zl_pkg::builtin::BUILTIN_PROBES
                        .iter()
                        .map(|b| b.name)
                        .chain(zl_pkg::target::BUILTIN_TARGETS.iter().map(|(n, _)| *n))
                        .collect::<Vec<_>>()
                        .join("、")
                );
                ExitCode::SUCCESS
            }
            Ok(written) => {
                let mut all = written;
                all.extend(targets);
                println!("已安装内置包到 {}：{}", home.display(), all.join("、"));
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error[E8001]: 安装内置包失败：{e}");
                ExitCode::from(3)
            }
        };
    }

    // 来源判定：显式开关 > gh:/git+ 简写 > 存在的目录 > 裸名字（注册表，未实现）
    let source: Option<zl_pkg::install::InstallSource> = if let Some(dir) = flag(args, "--path") {
        Some(zl_pkg::install::InstallSource::Path(PathBuf::from(dir)))
    } else if let Some(url) = flag(args, "--git") {
        Some(zl_pkg::install::InstallSource::Git {
            url,
            tag: flag(args, "--tag"),
            branch: flag(args, "--branch"),
            rev: flag(args, "--rev"),
        })
    } else if let Some(spec) = positional.first() {
        let s: &str = spec;
        if let Some(rest) = s.strip_prefix("gh:") {
            Some(zl_pkg::install::InstallSource::Git {
                url: format!("https://github.com/{rest}.git"),
                tag: flag(args, "--tag"),
                branch: flag(args, "--branch"),
                rev: flag(args, "--rev"),
            })
        } else if let Some(rest) = s.strip_prefix("git+") {
            Some(zl_pkg::install::InstallSource::Git {
                url: rest.to_string(),
                tag: flag(args, "--tag"),
                branch: flag(args, "--branch"),
                rev: flag(args, "--rev"),
            })
        } else if Path::new(s).is_dir() {
            Some(zl_pkg::install::InstallSource::Path(PathBuf::from(s)))
        } else if s.contains('/') {
            // 名字（`命名空间/名字`）→ 索引注册表解析
            match zl_pkg::registry::find_registry(flag(args, "--registry").as_deref()) {
                Some(source) => Some(zl_pkg::install::InstallSource::Registry {
                    name: s.to_string(),
                    requirement: flag(args, "--version"),
                    source,
                }),
                None => {
                    eprintln!(
                        "error[E9146]: 不知道去哪查 `{s}` ——\
                         用 `--registry <来源>` 或环境变量 `ZL_REGISTRY` 指定索引\
                         （本地目录 / file:// / https://）"
                    );
                    return ExitCode::from(2);
                }
            }
        } else {
            eprintln!(
                "error[E9146]: `{s}` 不是 `命名空间/名字`，也不是存在的目录 ——\
                 请用 `--path <目录>`、`--git <仓库>`、`gh:<属主>/<仓库>` 或 `命名空间/名字`"
            );
            return ExitCode::from(2);
        }
    } else {
        None
    };

    let root = match std::env::current_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error[E8001]: 取当前目录失败：{e}");
            return ExitCode::from(3);
        }
    };
    let opts = zl_pkg::install::InstallOptions {
        global,
        frozen,
        refresh: false,
    };
    match zl_pkg::install::install(&root, source, &opts) {
        Ok(report) => {
            if report.installed.is_empty() {
                println!("没有依赖需要安装（清单里 [dependencies] 是空的）");
            } else {
                println!(
                    "{}：{} 个包{}",
                    if frozen {
                        "已按 zl.lock 校验"
                    } else {
                        "已安装"
                    },
                    report.installed.len(),
                    if global {
                        "（全局）"
                    } else {
                        "（zl_deps/）"
                    }
                );
                for (name, version, src) in &report.installed {
                    if src.is_empty() {
                        println!("  {name} {version}");
                    } else {
                        println!("  {name} {version}  {src}");
                    }
                }
            }
            if report.wrote_lock {
                println!("已写 zl.lock");
            }
            if report.wrote_manifest {
                println!("已更新 zl.toml");
            }
            ExitCode::SUCCESS
        }
        Err(ds) => {
            for d in &ds {
                eprintln!("error[{}]: {}", d.code(), d.message());
                for n in d.notes() {
                    eprintln!("  = {n}");
                }
            }
            ExitCode::from(1)
        }
    }
}

/// `zl pkg remove`：删掉依赖（物化目录 + 清单条目），并重算锁文件。
fn cmd_remove(args: &[String]) -> ExitCode {
    let global = args.iter().any(|a| a == "-g" || a == "--global");
    let positional: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
    let Some(name) = positional.first() else {
        eprintln!("用法：zl pkg remove <命名空间/名字> [-g]");
        return ExitCode::from(2);
    };
    let root = match std::env::current_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error[E8001]: 取当前目录失败：{e}");
            return ExitCode::from(3);
        }
    };
    match zl_pkg::install::remove(&root, global, name) {
        Ok((removed, orphans)) => {
            for r in &removed {
                println!("已删除依赖 {r}{}", if global { "（全局）" } else { "" });
            }
            println!("已更新 zl.toml 与 zl.lock");
            if !orphans.is_empty() {
                println!();
                println!("以下包已没有依赖方（未自动删除，确认后可用 remove 处理）：");
                for o in &orphans {
                    println!("  {o}");
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error[E9146]: {e}");
            ExitCode::from(1)
        }
    }
}

/// `zl pkg list`：列出已安装的依赖。
/// `zl pkg update [<命名空间/名字>] [-g] [--registry <来源>]`：重新解析依赖并重写锁。
///
/// 与 `install` 的区别：install 尊重锁（照锁冷装、不重复取），update 刻意**不看旧的解析结果** ——
/// 注册表依赖重读索引取最高版本，git 依赖按**分支/标签**重新解析。清单（意图）一律不改。
fn cmd_update(args: &[String]) -> ExitCode {
    let global = args.iter().any(|a| a == "-g" || a == "--global");
    // 位置参数是「要更新的包名」，但要**跳过 flag 的值** ——
    // 否则 `--registry file:///…` 的值（含 `/`、不以 `-` 开头）会被误当成包名。
    const VALUE_FLAGS: [&str; 4] = ["--registry", "--path", "--git", "--version"];
    let mut only: Option<&str> = None;
    let mut skip_next = false;
    for a in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if a.starts_with('-') {
            skip_next = VALUE_FLAGS.contains(&a.as_str());
            continue;
        }
        if a.contains('/') && !a.contains("://") && only.is_none() {
            only = Some(a.as_str());
        }
    }
    let opts = zl_pkg::install::InstallOptions {
        global,
        frozen: false,
        refresh: true,
    };
    let registry = flag(args, "--registry");
    match zl_pkg::install::update(Path::new("."), only, registry.as_deref(), &opts) {
        Ok(report) => {
            for (name, old, new) in &report.changed {
                println!("已更新 {name}：{old} → {new}");
            }
            for (name, version) in &report.unchanged {
                println!("已是最新 {name}：{version}");
            }
            if report.changed.is_empty() && report.unchanged.is_empty() {
                println!("没有可更新的依赖");
            }
            ExitCode::SUCCESS
        }
        Err(ds) => {
            for d in &ds {
                eprintln!("error[{}]: {}", d.code(), d.message());
                for n in d.notes() {
                    eprintln!("  = {n}");
                }
            }
            ExitCode::from(1)
        }
    }
}

fn cmd_list(args: &[String]) -> ExitCode {
    let global = args.iter().any(|a| a == "-g" || a == "--global");
    let json = args.iter().any(|a| a == "--json");
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    match zl_pkg::install::list(&root, global) {
        Ok(items) => {
            if json {
                let body: Vec<String> = items
                    .iter()
                    .map(|(n, v, s)| {
                        format!(
                            "    {{ \"name\": {}, \"version\": {}, \"source\": {} }}",
                            zl_diag::json_string(n),
                            zl_diag::json_string(v),
                            zl_diag::json_string(s)
                        )
                    })
                    .collect();
                println!("{{\n  \"packages\": [\n{}\n  ]\n}}", body.join(",\n"));
            } else if items.is_empty() {
                println!("没有已安装的依赖（跑 `zl pkg install`）");
            } else {
                for (n, v, s) in &items {
                    println!("  {n:<28} {v:<10} {s}");
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error[E8001]: {e}");
            ExitCode::from(3)
        }
    }
}

fn flag(args: &[String], name: &str) -> Option<String> {
    let i = args.iter().position(|a| a == name)?;
    args.get(i + 1).cloned()
}

fn scaffold_files(kind: &str) -> Vec<&'static str> {
    match kind {
        "chip" => vec!["zl.toml", "chip.toml", "SOURCE", "src/lib.zl"],
        "app" => vec!["zl.toml", "src/main.zl", "README.md"],
        _ => vec!["zl.toml", "src/lib.zl", "README.md"],
    }
}

fn scaffold(dir: &Path, name: &str, short: &str, kind: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir.join("src"))?;
    let (target_line, clock, dep_block, entry) = match kind {
        "chip" => (
            "target      = \"thumbv7m-none-eabi\"\n",
            String::new(),
            String::new(),
            "lib",
        ),
        "board" => (
            "target      = \"thumbv7m-none-eabi\"\n",
            "\n[clock]\n# 板载时钟事实（按你的板子改）\nhse_hz      = 8_000_000\nsysclk_hz   = 72_000_000\n".to_string(),
            "\n[dependencies]\n# 板卡依赖一个芯片包（把路径改成实际位置）\n# \"vendor/chip\" = { path = \"../../../chip/vendor/chip\" }\n".to_string(),
            "lib",
        ),
        "app" => ("", String::new(), String::new(), "main"),
        _ => ("", String::new(), String::new(), "lib"),
    };

    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"{name}\"\nversion     = \"0.1.0\"\nkind        = \"{kind}\"\ndescription = \"TODO：一句话说明这个包是什么\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\nauthors     = [\"TODO\"]\nkeywords    = [\"{short}\"]\n{target_line}{clock}{dep_block}"
        ),
    )?;

    if entry == "main" {
        std::fs::write(
            dir.join("src/main.zl"),
            format!(
                "// {name} —— 应用入口\n//\n// 先跑宿主档（不接硬件、不需要工具链）：\n//   zl build src/main.zl --run\n//   zl test src/main.zl\n//\n// 上真机时在 zl.toml 里加板级/芯片包依赖，然后：\n//   zl build src/main.zl --target <芯片三元组或后端别名>\n\nfn main() {{\n  // TODO：写你的应用\n}}\n"
            ),
        )?;
        std::fs::write(
            dir.join("README.md"),
            format!(
                "# {name}\n\nZL 应用骨架（`zl new` 生成）。\n\n## 先跑起来（宿主档，不需要硬件）\n\n```console\n$ zl build src/main.zl --run     # 编译并运行\n$ zl test src/main.zl            # 跑 test 块\n```\n\n## 上真机\n\n1. 在 `zl.toml` 的 `[dependencies]` 里加板级/芯片包（例如 `\"arduino/uno\" = {{ path = \"...\" }}`）；\n2. 在 `src/main.zl` 里 `import \"arduino/uno\" as board` / `import \"microchip/atmega328p\" as chip`；\n3. `zl build src/main.zl --target zhul/avr`（或你的目标），再 `zl flash ...` 烧写。\n\n## 下一步\n\n- 外设与协议：[`docs/05`](docs/05-外设与协议.md)；\n- 真板验证步骤：[`docs/26`](docs/26-真板验证手册.md)；\n- 包与构建：[`docs/07`](docs/07-包与构建系统.md)。\n"
            ),
        )?;
    } else {
        std::fs::write(
            dir.join("src/lib.zl"),
            format!(
                "// {name} —— 包入口\n//\n// 只有 `pub` 的声明才对依赖你的包可见（见 spec/syntax.md §7）。\n\npub fn hello() -> u16 {{\n  42u16\n}}\n"
            ),
        )?;
    }

    if kind == "chip" {
        std::fs::write(
            dir.join("chip.toml"),
            format!(
                "# {name} —— 芯片事实。建议用 `zl svd` 生成寄存器部分；\n# [pin.*]（引脚能力）与 cpu_hz 需要人工核对手册后手写——\n# 芯片包**至少要有一个** [pin.*]，否则它没法被板卡包使用。\n\n[chip]\nname          = \"{name}\"\ntarget        = \"thumbv7m-none-eabi\"\ncpu           = \"cortex-m3\"\nflash_origin  = 0x08000000\nflash_len     = 65536\nram_origin    = 0x20000000\nram_len       = 20480\nhas_thumb2    = true\nhas_hw_divide = true\nhas_fpu       = false\nhas_bitband   = true\ncpu_hz        = 72000000\nmax_sysclk_hz = 72000000\n\n# TODO：按手册核对后补全所有引脚能力；caps 取值见 spec/stdlib.md 的外设种类路径\n[pin.pa0]\nport = \"A\"\nbit  = 0\ncaps = [\"Gpio.Output\", \"Gpio.Input\", \"Adc\"]\n"
            ),
        )?;
        std::fs::write(
            dir.join("SOURCE"),
            "芯片：TODO（型号与 CPU 核）\n来源：TODO（SVD 文件路径或手册章节）\n许可证：TODO（芯片厂商文档许可证）\n生成：TODO（哪些是生成物、哪些是手写）\n",
        )?;
    } else if kind != "app" {
        std::fs::write(
            dir.join("README.md"),
            format!(
                "# {name}\n\nTODO：说明用途、依赖、许可证。\n\n```console\n$ zl pkg check .\n```\n"
            ),
        )?;
    }
    Ok(())
}
