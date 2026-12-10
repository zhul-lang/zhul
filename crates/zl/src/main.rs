//! `zl` —— zhul平台命令行入口。
//!
//! 设计依据：[`docs/07-包与构建系统.md`](../../docs/07-包与构建系统.md)§8 的命令表
//! 与 [`docs/08-诊断接口与编辑器.md`](../../docs/08-诊断接口与编辑器.md)§1 的机器可读接口。
//!
//! 已实现（P0）：`check`（文本 / `--json` 诊断）、`explain`（读码表）、`parse`（CST 概览）。
//! 退出码约定见 [`docs/08`](../../docs/08-诊断接口与编辑器.md)：0 成功、1 编译错误、2 用法错误。

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use zl_diag::{Diagnostic, Diagnostics, codes};
use zl_hir::analyze as analyze_hir;
use zl_syntax::{Parse, parse};
mod pkg;
mod probe;

use zl_text::SourceMap;

const USAGE: &str = "\
zl —— zhul平台命令行（嵌入式 ZL 语言的编译、校验与测试）

用法：
  zl check [--json] <文件.zl>...   解析并输出诊断（默认文本，--json 为机器可读）
  zl parse [--dump] <文件.zl>      输出 CST 概览（--dump 打印整棵树）
  zl build [选项] <文件.zl>       编译到目标（默认 host 档，可直接运行）
  zl test [<文件>]                   运行文件里的 test 块（宿主档真跑）
        --target <host|thumbv7m-none-eabi>  --ticks N   --emit-c <路径>  --release
        --rebuild（忽略构建缓存，强制重新编译链接）  --stats（打印性能统计）
        --irq <中断名>@<周期，如 EXTI0@250ms>（可重复；宿主档脚本注入）
        --backend <clang|zl>           代码生成后端（默认 clang；可在 zl.toml 的 [build] backend 指定）
        -o <可执行>   --cc <C 编译器>   --run
        --sign <密钥文件>（R11：给产物旁写 <产物>.manifest.json + <产物>.sig，见 spec/probes.md §6.7）
        --version <N>（清单版本号；不写就是上一次清单 +1，**不许回退**）
        --boot-chain（ESP32-C3：多产**能启动的**合并镜像 flash.espimage.bin = 二级引导 + 分区表 + 应用，
                     见 spec/packages.md §4.5.1；拿不到引导就点名 E8004）
        --bootloader <路径>（二级引导产物：IDF 打的 .bin 或 esp32-arduino-libs 的 .elf）
        --partitions <file.csv>（自定义分区表：ESP-IDF gen_esp32part.py 的 CSV 格式；
                                 S3 直接产出 partitions.bin，C3 需配合 --boot-chain；装不进 app 分区报 E8004）
  zl probe list|info [选项]        列出探针与能力矩阵 / 看一个探针的详情（agent 先查这个）
  zl probe <能力> [参数] [选项]     探针动作：reset / halt / run / step / regs / read / write /
                                   verify / erase / bp add|del|list / debug（规范见 spec/probes.md）
  zl flash [<产物>] [选项]          把真机档产物写进芯片（探针来自包，见 spec/packages.md §4.1）
        --probe <包名或含 probe.toml 的目录>   --chip <型号名>   --port <取值>
        --baud <整数>（串口引导的波特率，默认 115200，范围 1200..115200；其它后端忽略）
        --family <十六进制>（UF2 的家族号，如 0xE48BFF56；与 --chip 二选一或同给，见 spec/probes.md §6.5）
        --gdb <命令>（debug 的 GDB 客户端，缺省 arm-none-eabi-gdb；见 spec/probes.md §6.6）
        --gdb-port <整数>（debug 的 GDB server 监听端口；缺省按工具名取：st-util 4242 / JLinkGDBServer 2331 / pyocd 3333）
        --serial <序列号>   --core <核号>   --addr <十六进制，默认取芯片包 flash_origin>
        --verify-sig（R11：动手前验清单 + 签名块 + 镜像摘要 + 版本防回退，见 spec/probes.md §6.7）
        --sig-key <密钥文件>（验签密钥；也可用环境变量 ZL_SIGN_KEY）
        --min-version <整数>（设备/记录里已有的版本；清单比它旧 ⇒ 点名 E9334 拒绝）
        --readback <文件>（「烧完读回」的字节从哪来；不给就如实写 readbackChecked=false）
        --partition-table <bin|auto>（ESP ROM 引导：**连分区表一起烧**（写在应用之前、各自读回对账）；
                                      auto = 按芯片包 [boot.idf.partition.*] 现场打包；见 spec/probes.md §6.8）
        --partitions <file.csv>（配合 `--partition-table auto`：用自定义表代替芯片包默认表；
                                 app 偏移仍必须等于芯片包 app_offset，只换数据分区布局）
        --format <json|text>（默认 text；JSON 为权威，text 与 JSON 同源）
        --dry-run（只打印计划，不执行；原生后端连设备都不打开）
        例：zl probe list --format json ｜ zl probe read 0xE000E010 8 --format json
        例（debug 的 GDB 联动）：zl probe debug app.elf --probe zhul/stlink（起 st-util，再由 gdb 连上去读符号）
        例（串口引导，AN3155）：zl flash app.bin --probe zhul/stm32-an3155 --port /dev/cu.usbserial-XXXX
        例（UF2 拖盘，RP2040）：zl flash app.bin --probe zhul/uf2 --chip rp2040（产出同目录 app.uf2）
  zl svd <文件.svd> --name <包名> -o <目录> [--target <三元组>] [--check] [--license <许可证>]
                                  由 SVD 生成芯片包（registers.h / chip.toml / SOURCE）
  zl pkg check [<目录>] [--json]  按社区包标准校验包（spec/packages.md）
  zl new <目录> [--name <命名空间/名字>]
                                  新建应用（zl.toml + src/main.zl + README，默认包名 demo/<目录名>）
  zl pkg init <命名空间/名字> --kind <种类>
                                  生成合规骨架（chip/board/platform/driver/lib/sim/probe/app）
  zl lsp                          以 LSP 服务器方式运行（stdio；供编辑器插件调用）
  zl fmt [--check|--stdout] <文件.zl>...
                                  格式化源码（默认原地写回；--check 仅检查差异；--stdout 输出到标准输出）
  zl hw check [--json] <文件或工程>
                                  构建确定性网表并运行电气规则检查（ERC）
  zl hw export <文件或工程> --out <目录>
                                  导出硬件一期交接物（netlist.json / 接线表 / 引脚图 / BOM 草稿 / ERC 报告）
  zl sim run <文件.zl> [--stats] [--ms <N>] [--max-steps <N>]
                                  在 MIR 确定性解释器中运行程序（虚拟时间推进，--stats 打印步数/栈深/虚拟时间）
  zl explain <错误码>             解释一个错误码（如 E3007）
  zl explain --all [--json]       列出全部错误码
  zl --version                    打印版本（`zl <版本>`，供脚本与插件解析）\n  zl --help                       显示本帮助

退出码：0 成功 ｜ 1 编译错误/操作失败 ｜ 2 用法错误 ｜ 3 工具链或硬件不可用 ｜ 4 资源超限 ｜ 5 能力不支持
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("test") => cmd_test(&args[1..]),
        Some("check") => cmd_check(&args[1..]),
        Some("parse") => cmd_parse(&args[1..]),
        Some("build") => cmd_build(&args[1..]),
        Some("svd") => cmd_svd(&args[1..]),
        Some("flash") => probe::cmd_flash(&args[1..]),
        Some("probe") => probe::cmd_probe(&args[1..]),
        Some("pkg") => pkg::cmd_pkg(&args[1..]),
        Some("new") => pkg::cmd_new(&args[1..]),
        Some("lsp") => match zl_lsp::server::run_stdio() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error[E8001]: LSP 服务器退出：{e}");
                ExitCode::from(3)
            }
        },
        Some("fmt") => cmd_fmt(&args[1..]),
        Some("hw") => cmd_hw(&args[1..]),
        Some("sim") => cmd_sim(&args[1..]),
        Some("explain") => cmd_explain(&args[1..]),
        Some("--version" | "-V") => {
            // 机器可读：脚本与编辑器插件会解析这一行
            println!("zl {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--help" | "-h") => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn usage_error(msg: &str) -> ExitCode {
    eprintln!("错误：{msg}\n\n{USAGE}");
    ExitCode::from(2)
}

/// 把语法层的结构化错误转成诊断（语法层不依赖诊断呈现，转换放在这里）。
fn to_diagnostic(e: &zl_syntax::SyntaxError) -> Diagnostic {
    let mut d = Diagnostic::new(e.code).span(e.span);
    for (k, v) in &e.args {
        d = d.arg(k, v);
    }
    for n in &e.notes {
        d = d.note(n.clone());
    }
    d
}

/// 项目级编译：解析模块图 → 逐模块语法/语义分析 → 合成一个目标程序。
///
/// 返回（SourceMap, 诊断, 降级结果）。根文件不在 `Project` 里时退化为单文件。
/// 构建附加信息（真机档需要：芯片寄存器层与时钟）。
#[derive(Debug, Clone, Default)]
struct BuildInfo {
    /// 芯片包目录（提供 `registers.h`/`registers.c`）。
    chip_dir: Option<std::path::PathBuf>,
    /// 芯片包目录 —— **不管有没有 `registers.h`**。
    ///
    /// 为什么要和 `chip_dir` 分开：`chip_dir` 的语义是"这个包有 C 寄存器层"（C 后端要编
    /// `registers.c`），而 AVR 的芯片包**没有** C 寄存器层（它的寄存器地址在 `[avr.reg]`），
    /// 但 AVR 后端一样要读这个目录（`chip.toml` 的 `[avr.reg]` / `[avr.vec]` / `[boot.stk500]`）。
    /// 只有 AVR 分支读它，其它目标零影响。
    chip_pkg_dir: Option<std::path::PathBuf>,
    /// 时钟：(HSE Hz, 主频 Hz, PLL 倍频分子, 分母, Flash 等待周期)。
    ///
    /// 分母恒为 1 时是整数倍频；`(25, 2)` 是 RP2350 的 ×12.5 这类半整数
    /// （表达式见 `zl_pkg::BoardClock::pll_ratio`；目前只有"芯片包自己接管时钟"的
    /// 目标才允许非 1 的 PREDV0/分母，见构建期校验）。
    clock: Option<(u32, u32, u32, u32, u32)>,
    /// 芯片的内存事实（Flash / RAM 的起始与长度）—— **链接脚本由它生成**。
    memory: Option<zl_rt::MemoryMap>,
    /// 芯片包名（报告里点名用；没声明芯片时为 None）。
    chip_name: Option<String>,
    /// 芯片包 `[pin.*]` 的条数（运行时静态缓冲按它缩放；没有芯片包时为 0）。
    ///
    /// 事实只有一个来源：解析后的 `chip.toml`（`zl_pkg::Chip::pins`），不在这里重数
    /// `[pin.` 行 —— 见 [`zl_rt::RuntimeBudget`]。
    chip_pins: usize,
    /// 指令集（芯片包 `[chip] target` 或命令行 `--target` 指定）。
    ///
    /// 这是**编译事实的唯一来源**：`-mcpu` / `-mfpu` / `-mfloat-abi` / 三元组都从这里出，
    /// 别处不许再写死（以前写死过 `-mcpu=cortex-m3`，而且出现在两个地方）。
    isa: Option<zl_pkg::target::Targeting>,
    /// 芯片包 `[image.esp_app]`：应用镜像的段表打包规则（窗口 / 对齐 / `chip_id`）。
    ///
    /// **显式声明才产出**：没写这一段的芯片，产物与以前**逐字节相同**。
    /// 这里只放**配置值**，没有"按芯片名查表"的分支（见 `docs/14` 的内核/包分层决策）。
    image_esp: Option<zl_pkg::ChipImageEsp>,
    /// 芯片包 `[entry]`：入口契约（入口该落在 Flash 还是 SRAM/IRAM、窗口在哪）。
    entry: Option<zl_pkg::ChipEntry>,
    /// 芯片包 `[boot.rp]`：RP 系列引导 ROM 的契约（boot2 位置/校验算法、IMAGE_DEF 字节）。
    boot_rp: Option<zl_pkg::ChipBootRp>,
    /// 芯片包 `[chip.boot]`：Flash 镜像的引导契约（二级引导 / `IMAGE_DEF`）。
    ///
    /// 缺省 = `Direct`（向量表在 Flash 起始，STM32 那一套）—— 与以前逐字节相同。
    boot: zl_pkg::BootCfg,
}

/// 芯片包 `[image.esp_app]` ⇒ `zl_esp_image::image::EspImageConfig`（内核只认数值）。
fn esp_image_config_of(cfg: &zl_pkg::ChipImageEsp) -> zl_esp_image::image::EspImageConfig {
    zl_esp_image::image::EspImageConfig {
        chip_id: cfg.chip_id,
        flash_mode: cfg.flash_mode,
        flash_size_freq: cfg.flash_size_freq,
        append_digest: cfg.append_digest,
        flash_windows: cfg.flash_windows(),
        mmu_page_align: cfg.mmu_page_align,
    }
}

/// 引导契约（芯片包 `[chip.boot]` + `[boot.rp]`）在构建侧的样子：链接脚本怎么生成 + 镜像怎么补字节。
///
/// **一处决定，两处用**（写链接脚本、收尾补镜像）—— 两边各判一次就会出现
/// "脚本预留了 256 字节但镜像没补"这种半成品。
struct BootPlan {
    /// 链接脚本头部预留（RP2040 的二级引导槽位）。
    reserve: zl_rt::Reserve,
    /// 二级引导 blob 的路径（相对芯片包目录）。
    stage2: Option<String>,
    /// 二级引导 blob 的 SHA-256（构建期核对）。
    stage2_sha256: Option<String>,
    /// 收尾补镜像的数值契约（交给 `zl_rp_boot::fixup_flash_image`）。
    rules: zl_rp_boot::FlashImageRules,
}

/// 把芯片包的 `[chip.boot]` + `[boot.rp]` 契约翻成构建参数。
///
/// **数值全部来自包里**：`boot2_len` / `vector_offset` / `image_def_window` / `image_def` 字节
/// / 校验算法 —— 以前这些写死在 `zl_rt` 里（`STAGE2_LEN` / `IMAGE_DEF_WINDOW` / 一个常量数组）。
fn boot_plan_of(
    boot: &zl_pkg::BootCfg,
    rp: Option<&zl_pkg::ChipBootRp>,
) -> Result<BootPlan, String> {
    match boot.layout {
        zl_pkg::BootLayout::Direct => Ok(BootPlan {
            reserve: zl_rt::Reserve::None,
            stage2: None,
            stage2_sha256: None,
            rules: zl_rp_boot::FlashImageRules::default(),
        }),
        // RP2040：`boot2_offset .. boot2_offset + boot2_len` 是二级引导的槽位
        //（引导 ROM 读它、它再把 VTOR 指到 `vector_offset`）
        zl_pkg::BootLayout::Rp2040Boot2 => {
            let rp = rp.ok_or_else(|| {
                "芯片包声明了 `[chip.boot] layout = \"rp2040-boot2\"`，但没有 `[boot.rp]` 段 —— \
                 二级引导的长度/向量表偏移/校验算法都是芯片事实，缺一条都不许猜"
                    .to_string()
            })?;
            if rp.boot2_len == 0 {
                return Err(
                    "芯片包 `[boot.rp] boot2_len` 是 0，但 layout 要求二级引导（引导 ROM 读的就是那一段）"
                        .to_string(),
                );
            }
            Ok(BootPlan {
                reserve: zl_rt::Reserve::Head(rp.boot2_len),
                stage2: boot.stage2.clone(),
                stage2_sha256: boot.stage2_sha256.clone(),
                rules: zl_rp_boot::FlashImageRules {
                    stage2_offset: rp.boot2_offset,
                    stage2_len: rp.boot2_len as usize,
                    stage2_checksum: rp.checksum == zl_pkg::ChecksumKind::Rp2040PadChecksum,
                    image_def: None,
                    image_def_window: 0,
                },
            })
        }
        // RP2350：不需要二级引导，但前 `image_def_window` 字节内必须有 IMAGE_DEF
        zl_pkg::BootLayout::Rp2350ImageDef => {
            let rp = rp.ok_or_else(|| {
                "芯片包声明了 `[chip.boot] layout = \"rp2350-image-def\"`，但没有 `[boot.rp]` 段 —— \
                 IMAGE_DEF 的字节内容与窗口都是芯片事实，缺一条都不许猜"
                    .to_string()
            })?;
            if rp.image_def.is_empty() {
                return Err(
                    "芯片包 `[boot.rp]` 缺 `image_def`（IMAGE_DEF 块的字节内容）—— 没有它引导 ROM 会掉回 BOOTSEL"
                        .to_string(),
                );
            }
            Ok(BootPlan {
                reserve: zl_rt::Reserve::None,
                stage2: None,
                stage2_sha256: None,
                rules: zl_rp_boot::FlashImageRules {
                    stage2_offset: rp.boot2_offset,
                    stage2_len: rp.boot2_len as usize,
                    stage2_checksum: false,
                    image_def: Some(rp.image_def.clone()),
                    image_def_window: rp.image_def_window as usize,
                },
            })
        }
    }
}

/// 编译一个工程：语法 → HIR → MIR（`stop_after_hir` 时只到 HIR）。
///
/// `debug` = 是否**debug 档**（`zl build` 不带 `--release`）：它决定 `dbg.*` 的去留 ——
/// release 档在降级阶段把调试打印**整段剔除**（零体积零开销），且**不检查**调试语句里的
/// 未解析名（那些名字可能只为调试存在）。`zl check` 一律按 debug 档检查（编辑器要看到全部问题）。
fn compile_project(
    map: &mut SourceMap,
    root_file: &str,
    stop_after_hir: bool,
    debug: bool,
) -> Result<(Diagnostics, zl_mir::Lowered, BuildInfo), Box<Diagnostics>> {
    let path = std::path::Path::new(root_file);
    let project = match zl_pkg::load_project(path) {
        Ok(p) => p,
        Err(ds) => {
            // 包解析错误没有 span，用根文件承载
            if let Ok(src) = std::fs::read_to_string(path) {
                map.add(root_file, src);
            }
            let mut out = Diagnostics::new();
            out.extend(ds);
            return Err(Box::new(out));
        }
    };
    let modules = project.modules();
    let mut sources = Vec::new();
    for (i, m) in modules.iter().enumerate() {
        let name = m.path.display().to_string();
        let id = map.add(name.as_str(), m.source.clone());
        debug_assert_eq!(id.0 as usize, i);
        let _ = id;
        sources.push((m, m.source.clone()));
    }
    // 语法 + 语义（按拓扑序）
    let mut parsed = Vec::new();
    for (i, (m, src)) in sources.iter().enumerate() {
        let p = zl_syntax::parse(zl_text::FileId(i as u32), src);
        parsed.push((m, src, p));
    }
    let mut ds = Diagnostics::new();
    for (_, _, p) in &parsed {
        ds.extend(p.errors.iter().map(to_diagnostic));
    }
    if ds.has_errors() {
        return Err(Box::new(ds));
    }
    let hir_prefixes: Vec<String> = parsed.iter().map(|(m, _, _)| m.symbol_prefix()).collect();
    // 芯片包信息（绑定解析与引脚能力检查）
    // 芯片的中断向量名：复用**同一个**解析器（自研后端也用它），避免两处各解析一遍
    let chip_irq_names: Vec<String> =
        parse_irq_numbers(project.chip.as_ref().map(|c| c.dir.as_path()))
            .into_iter()
            .map(|(n, _)| n)
            .collect();
    let chip_info: Option<zl_hir::ChipInfo> = project.chip.as_ref().map(|c| zl_hir::ChipInfo {
        package: c.name.clone(),
        interrupts: chip_irq_names.clone(),
        pins: c
            .pins
            .iter()
            .map(|(n, p)| {
                (
                    n.clone(),
                    zl_hir::ChipPinInfo {
                        port: p.port,
                        bit: p.bit,
                        caps: p.caps.clone(),
                    },
                )
            })
            .collect(),
    });
    // 别名 → 模块身份：根模块的映射由 Project 给出（路径式导入也能对齐）
    let alias_maps: Vec<Vec<(String, String)>> = parsed
        .iter()
        .enumerate()
        .map(|(i, (m, _, _))| {
            if m.is_root || i + 1 == parsed.len() {
                project.root_imports.clone()
            } else {
                m.imports.clone()
            }
        })
        .collect();
    let inputs: Vec<zl_hir::ModuleInput<'_>> = parsed
        .iter()
        .enumerate()
        .map(|(i, (m, src, p))| zl_hir::ModuleInput {
            package: &m.package,
            prefix: hir_prefixes[i].as_str(),
            src,
            cst: &p.cst,
            is_root: m.is_root || i + 1 == parsed.len(),
            debug,
            chip: chip_info.as_ref(),
            import_aliases: &alias_maps[i],
        })
        .collect();
    // 芯片寄存器层与时钟（板级包声明 + 芯片上限校验）
    let mut info = BuildInfo::default();
    // S6：清单声明了芯片包却没进依赖链 —— **说清楚**本次用什么布局，不静默回退
    for name in &project.unused_chip_deps {
        eprintln!(
            "提示：清单声明了芯片包 `{name}`，但它不在依赖链里（没有被 import，也没被板级包依赖）；\n\
             本次按默认/实际解析到的布局构建。要用它，请在板级包里 import 它，或把 periph 绑到它的引脚上。"
        );
    }
    if let Some(chip) = &project.chip {
        if chip.dir.join("registers.h").is_file() {
            info.chip_dir = Some(chip.dir.clone());
        }
        // AVR 后端（`zl-cgen-avr`）要的是**芯片包目录本身**（`[avr.reg]` / `[avr.vec]` /
        // `[boot.stk500]` 都在 `chip.toml` 里，没有 `registers.h` 这一层）
        info.chip_pkg_dir = Some(chip.dir.clone());
        // 芯片包只声明它用哪个核心；核心的编译事实来自指令集包
        if !chip.target.is_empty() {
            info.isa = zl_pkg::target::resolve_target(&chip.target);
        }
        // 内存事实：链接脚本按它生成（换芯片就是换地址，不许写死）
        info.chip_name = Some(chip.name.clone());
        info.chip_pins = chip.pins.len();
        info.memory = Some(zl_rt::MemoryMap {
            flash_origin: chip.flash.0,
            flash_len: chip.flash.1,
            ram_origin: chip.ram.0,
            ram_len: chip.ram.1,
        });
        // 引导契约（二级引导 / IMAGE_DEF）：与 Flash 地址一样是**芯片事实**，
        // 缺省 Direct ⇒ 别的芯片一个字节都不变。
        info.boot = chip.boot_cfg.clone();
        info.boot_rp = chip.boot_rp.clone();
        info.entry = chip.entry.clone();
        // 镜像种类：`[chip] image = "esp-app"` 指向 `[image.esp_app]` 段。
        // **不认识的取值点名报错**（不许静默忽略，也不许对别的芯片生效）；
        // 声明了种类却没写打包规则同样是错（少一项就是编造芯片事实）。
        if let Some(kind) = &chip.image {
            if kind != "esp-app" {
                ds.push(Diagnostic::new("E8001").note(format!(
                    "芯片包 `{}` 声明了 `[chip] image = \"{kind}\"`，但编译器不认识这种镜像：目前只支持 \"esp-app\"（ESP 应用镜像，见 spec/packages.md §4.5）",
                    chip.name
                )));
            } else {
                match &chip.image_esp {
                    None => ds.push(Diagnostic::new("E8001").note(format!(
                        "芯片包 `{}` 声明了 `[chip] image = \"esp-app\"`，但没有 `[image.esp_app]` 段 —— \
                         段表打包规则（`chip_id` / 窗口 / 对齐）是芯片事实，缺一项都不许猜",
                        chip.name
                    ))),
                    Some(cfg) => match cfg.missing_fields() {
                        missing if missing.is_empty() => info.image_esp = Some(cfg.clone()),
                        missing => ds.push(Diagnostic::new("E8001").note(format!(
                            "芯片包 `{}` 的 `[image.esp_app]` 缺字段：{}（这些数字不是\"ESP 通用默认值\"，\
                             逐颗芯片各不相同，出处写在段里的 `source`）",
                            chip.name,
                            missing.join(" / ")
                        ))),
                    },
                }
            }
        }
    }
    if let Some(bc) = project.board_clock {
        // 时钟比值有三档（见 `zl_pkg::BoardClock::pll_ratio`）：HSE 直连（1/1）、整数倍频
        // （n/1）、半整数倍频（n/2 这类）。**能表达 ≠ 有消费者**：
        // * 运行时 `zl_rt_bare.c` 的 `zl_clock_init` 只认整数 `ZL_CLOCK_PLL_MUL`（ST 的
        //   PLLMUL），也不认 PREDV0；
        // * 所以 `prediv != 1` 或分母 `!= 1` 时，**必须**是芯片包自己接管时钟
        //   （`registers.c` 里定义 `zl_clock_init`，即 `ZL_CHIP_OWNS_CLOCK`）——
        //   否则就是"清单写得出、上板配错"，宁可构建期点名 `E9104`。
        match bc.pll_ratio() {
            None => ds.push(Diagnostic::new("E9104").arg(
                "detail",
                format!(
                    "HSE {} Hz（PREDV0=/{}）无法整倍数或半整数到主频 {} Hz：\
                     整数倍频只收 ×1…×16（PREDV0=1）或 ×2…×32（PREDV0=2），\
                     分数倍频的分母必须 ≤ 8",
                    bc.hse_hz,
                    bc.prediv(),
                    bc.sysclk_hz
                ),
            )),
            Some((num, den)) => {
                let over = project
                    .chip
                    .as_ref()
                    .map(|c| c.max_sysclk_hz)
                    .filter(|m| *m != 0 && bc.sysclk_hz > *m);
                match over {
                    Some(max) => ds.push(Diagnostic::new("E9104").arg(
                        "detail",
                        format!("请求 {} Hz，芯片上限 {} Hz", bc.sysclk_hz, max),
                    )),
                    None => {
                        let owns = chip_owns_clock(project.chip.as_ref());
                        if !owns && bc.prediv() != 1 {
                            ds.push(Diagnostic::new("E9104").arg(
                                "detail",
                                format!(
                                    "板级包写了 `pll_input_div = {}`（PREDV0=/{}），但这个芯片包的时钟序列\
                                     没有接管（`registers.c` 里没有 `zl_clock_init`）：运行时只认整数\
                                     `ZL_CLOCK_PLL_MUL`，不认识 PREDV0。要么在芯片包里接管时钟，\
                                     要么去掉 `pll_input_div`",
                                    bc.prediv(),
                                    bc.prediv()
                                ),
                            ));
                        } else if !owns && den != 1 {
                            ds.push(Diagnostic::new("E9104").arg(
                                "detail",
                                format!(
                                    "板级包的时钟比是 {num}/{den}（非整数倍频），而这个芯片包的时钟序列\
                                     没有接管（`registers.c` 里没有 `zl_clock_init`）：运行时只认整数\
                                     `ZL_CLOCK_PLL_MUL`，会把分数倍频静默配错。要么在芯片包里接管时钟，\
                                     要么写一个能整倍数表达的 sysclk_hz"
                                ),
                            ));
                        } else {
                            info.clock =
                                Some((bc.hse_hz, bc.sysclk_hz, num, den, bc.flash_latency()));
                        }
                    }
                }
            }
        }
    }
    let pa = zl_hir::analyze_project(&inputs);
    ds.extend(pa.diagnostics.iter().cloned());
    if ds.has_errors() || stop_after_hir {
        if stop_after_hir && !ds.has_errors() {
            return Ok((ds, zl_mir::Lowered::default(), BuildInfo::default()));
        }
        return Err(Box::new(ds));
    }
    // 降级：依赖在前，根在最后
    // 前缀与别名映射要活得比 units 久（返回 String）
    let prefixes: Vec<String> = parsed.iter().map(|(m, _, _)| m.symbol_prefix()).collect();
    let import_maps: Vec<std::collections::HashMap<String, String>> = alias_maps
        .iter()
        .map(|m| {
            m.iter()
                .map(|(alias, pkg)| (alias.clone(), zl_pkg::symbol_prefix_for(pkg)))
                .collect()
        })
        .collect();
    // 引脚绑定（HIR 解析结果）→ 代码生成需要（端口/位）
    let pin_maps: Vec<std::collections::HashMap<String, zl_mir::PinTuple>> = pa
        .bindings
        .iter()
        .map(|b| {
            b.iter()
                .map(|(n, port, bit, inv, od)| {
                    // 端口字母 → 索引：唯一来源在 `zl_pkg::port_index`（0=A/1=B/…/0xFF=不可用）
                    let idx = zl_pkg::port_index(*port);
                    (n.clone(), (idx, *bit, *inv, *od))
                })
                .collect()
        })
        .collect();
    let units: Vec<zl_mir::UnitInput<'_>> = parsed
        .iter()
        .enumerate()
        .map(|(i, (m, src, p))| zl_mir::UnitInput {
            prefix: prefixes[i].as_str(),
            imports: &import_maps[i],
            pins: &pin_maps[i],
            src,
            cst: &p.cst,
            hir: &pa.modules[i],
            is_root: m.is_root || i + 1 == parsed.len(),
            // 调试打印绑定：HIR 已经解析并检查过（`periph dbg: Dbg on console`）
            debug_bindings: &pa.modules[i].debug_bindings,
        })
        .collect();
    let lowered = zl_mir::lower_units(&units, zl_mir::Options { debug });
    ds.extend(lowered.diagnostics.iter().cloned());
    if ds.has_errors() {
        return Err(Box::new(ds));
    }
    Ok((ds, lowered, info))
}

/// 解析 + 语义分析，收集全部诊断（语法层在前，语义层在后）。
fn analyze(name: &str, src: &str) -> (SourceMap, Parse, Diagnostics) {
    let mut map = SourceMap::new();
    let id = map.add(name, src);
    let p = parse(id, src);
    let mut ds = Diagnostics::new();
    ds.extend(p.errors.iter().map(to_diagnostic));
    // 语法有错时不再做语义分析：避免在错误恢复出来的树上产生噪声
    if p.errors.is_empty() {
        let hir = analyze_hir(id, src, &p.cst);
        ds.extend(hir.diagnostics.iter().cloned());
    }
    (map, p, ds)
}

/// `check` 的核心：返回（输出文本, 退出码）。仅供测试驱动。
#[cfg(test)]
fn check_source(name: &str, src: &str, json: bool) -> (String, i32) {
    let (map, _p, ds) = analyze(name, src);
    let out = if json {
        zl_diag::render_json(ds.items(), &map, None, None)
    } else if ds.is_empty() {
        format!("{name}: 无问题\n")
    } else {
        zl_diag::render_text(ds.items(), &map)
    };
    (out, ds.exit_code())
}

fn cmd_check(args: &[String]) -> ExitCode {
    let json = args.iter().any(|a| a == "--json");
    let files: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if files.is_empty() {
        return usage_error("check 需要一个或多个源文件");
    }
    // 一次读入全部文件，共用一个 SourceMap（JSON 报告需要统一编号）
    let mut map = SourceMap::new();
    let mut sources: Vec<(String, String, Parse)> = Vec::new();
    for f in &files {
        let Ok(src) = std::fs::read_to_string(f) else {
            return usage_error(&format!("无法读取文件：{f}"));
        };
        let id = map.add(f.as_str(), src.clone());
        let p = parse(id, &src);
        sources.push((f.to_string(), src, p));
    }

    // 每个文件独立做「解析 + 语义」，再合并（SourceMap 已统一编号）
    let mut per_file: Vec<(String, Vec<Diagnostic>)> = Vec::new();
    let mut all = Diagnostics::new();
    for (name, src, _p) in &sources {
        // 项目级检查：解析 import 图后再做语法/语义检查；渲染用项目自己的 SourceMap
        let mut pm = SourceMap::new();
        // `zl check` 一律按 **debug 档**检查：编辑器里要把调试语句的问题也报出来
        let items: Vec<Diagnostic> = match compile_project(&mut pm, name, true, true) {
            Ok((ds, _, _)) => ds.items().to_vec(),
            Err(ds) => ds.items().to_vec(),
        };
        let _ = src;
        all.extend(items.clone());
        per_file.push((name.clone(), items));
        // 文本输出立即渲染（JSON 用外层 map，见下）
        if !json && !per_file.is_empty() {
            let (n, its) = per_file.last().expect("刚 push");
            if its.is_empty() {
                println!("{n}: 无问题");
            } else {
                print!("{}", zl_diag::render_text(its, &pm));
            }
        }
    }
    if !json {
        return ExitCode::from(all.exit_code() as u8);
    }

    if json {
        print!("{}", zl_diag::render_json(all.items(), &map, None, None));
    } else {
        for (name, items) in &per_file {
            if items.is_empty() {
                println!("{name}: 无问题");
            } else {
                print!("{}", zl_diag::render_text(items, &map));
            }
        }
    }
    ExitCode::from(all.exit_code() as u8)
}

/// `parse` 的核心：返回（输出文本, 退出码）。
fn parse_summary(name: &str, src: &str, dump: bool) -> (String, i32) {
    let (_map, p, ds) = analyze(name, src);
    let mut out = String::new();
    if dump {
        out.push_str(&p.cst.dump(src));
    } else {
        let items: Vec<&str> = p
            .cst
            .node_children(p.cst.root())
            .map(|n| kind_name(p.cst.kind(n)))
            .collect();
        out.push_str(&format!(
            "{name}: {} 个顶层项，{} 个 CST 节点，{} 个 token，{} 个错误\n",
            items.len(),
            p.cst.node_count(),
            p.lexed.tokens.len(),
            ds.len()
        ));
        out.push_str(&format!("  顶层项：{}\n", items.join(" ")));
    }
    (out, ds.exit_code())
}

fn cmd_parse(args: &[String]) -> ExitCode {
    let dump = args.iter().any(|a| a == "--dump");
    let files: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if files.is_empty() {
        return usage_error("parse 需要一个源文件");
    }
    let mut code = 0;
    for f in files {
        let Ok(src) = std::fs::read_to_string(f) else {
            return usage_error(&format!("无法读取文件：{f}"));
        };
        let (out, c) = parse_summary(f, &src, dump);
        print!("{out}");
        code = code.max(c);
    }
    ExitCode::from(code as u8)
}

/// `explain` 的核心：返回渲染文本（码不存在时为 `None`）。
fn explain_text(code: &str) -> Option<String> {
    let info = codes::get(code)?;
    let mut out = String::new();
    out.push_str(&format!(
        "{}  {}  分类 {}\n",
        info.code,
        info.severity.as_str(),
        info.category
    ));
    out.push_str(&format!("中文：{}\n", info.message));
    out.push_str(&format!("英文：{}\n", info.message_en));
    out.push_str(&format!("定义：{}\n", info.defined_in));
    out.push_str(&format!(
        "可机器修复：{}\n",
        if info.fixable { "是" } else { "否" }
    ));
    Some(out)
}

/// 选定的代码生成后端。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Backend {
    /// 生成 C，交 C 编译器（clang/gcc）汇编链接。
    Clang,
    /// 自研 ARMv7-M 后端（`zl-arm`）：直接产机器码，不依赖 C 编译器。
    Zl,
    /// **自研 AVR 后端**（`zl-cgen-avr`）：直接产机器码 + 自己的 Intel HEX。
    ///
    /// 与 [`Backend::Clang`] 里那条 `CBackend::AVR_GCC` 列（"生成 C 交给 avr-gcc"）
    /// 是**两条路**：AVR 这条线一个外部工具都不调，所以 `avr` 后端**根本不生成 C**、
    /// 也不碰 `cc`。`--emit-c` 对它是无效选项（会点名）。
    Avr,
    /// **自研 Xtensa 后端**（`zl-cgen-xtensa`）：MIR → Xtensa 机器码 + 自己的 Intel HEX。
    ///
    /// 范围见 `zl_cgen_xtensa::mir_lower` 的模块头：整数算术/比较/控制流/CALL0 调用/
    /// GPIO 电平——**还没有启动代码与镜像头**（`docs/23 §7.4`），所以产出的 HEX 是
    /// "代码 ＋ 字面池"，不是能直接烧成应用镜像的那张（报告里会点名）。
    Xtensa,
}

/// AVR 目标判定（`zhul/avr` / `arch = "avr5"` / `triple = "avr"`）。
///
/// 只看**目标事实**（指令集包），不看芯片名：换一颗 AVR 只要写一个新的指令集包/芯片包，
/// 这条分支不用改。
fn is_avr_isa(isa: Option<&zl_pkg::target::Targeting>) -> bool {
    isa.is_some_and(|t| {
        t.cpu == "avr"
            || t.triple.starts_with("avr")
            || t.arch.as_deref().is_some_and(|a| a.starts_with("avr"))
    })
}

/// Xtensa 目标判定（`espressif/xtensa-lx7` / `triple = "xtensa"` / `arch = "xtensa-lx7"`）。
///
/// 与 [`is_avr_isa`] 同一口径：只看**目标事实**，不看芯片名。
fn is_xtensa_isa(isa: Option<&zl_pkg::target::Targeting>) -> bool {
    isa.is_some_and(|t| {
        t.triple.starts_with("xtensa") || t.arch.as_deref().is_some_and(|a| a.starts_with("xtensa"))
    })
}

/// 8051（MCS-51）目标判定（`stc/mcs51` / `arch = "mcs51"` / `triple = "mcs51"` / `cpu = "stc8h…"`）。
///
/// 与 [`is_avr_isa`] 同一口径：只看**目标事实**，不看芯片名。
fn is_8051_isa(isa: Option<&zl_pkg::target::Targeting>) -> bool {
    isa.is_some_and(|t| {
        t.triple.starts_with("mcs51")
            || t.arch.as_deref().is_some_and(|a| a.starts_with("mcs51"))
            || t.cpu.starts_with("stc8")
    })
}

/// 产物目录：`target/zl-build/<slug>-<profile>-<父目录名>-<文件名主干>`。
///
/// slug 按**目标档 + 指令集**分（`host` / `thumbv7m` / `cortex-m4f` / `avr` …）：
/// 同一示例的不同核心产物不互相覆盖。
///
/// 约定：默认真机档（M3 = thumbv7m）保留历史名字 `thumbv7m`（文档里到处是它），
/// 其余指令集用自己的短名（`cortex-m4f` / `avr` 等）。以前 slug 只看 `o.target`
/// （只有 host / 真机两档），于是 M0、M4F、M23、M55 的产物全落进 `thumbv7m-…`
/// —— 后一次构建把前一次的 elf/bin/hex 覆盖掉。
fn build_dir_of(o: &BuildOpts, info: &BuildInfo) -> PathBuf {
    let path = Path::new(&o.file);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("app");
    // 用「父目录名-文件名」做产物目录，避免 examples/a/main.zl 与 examples/b/main.zl 撞车
    let parent = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty() && *s != "." && *s != "..");
    let name = match parent {
        Some(p) => format!("{p}-{stem}"),
        None => stem.to_string(),
    };
    // 指令集：命令行 `--target` 优先，其次芯片包 `[chip] target`
    let isa = o.isa.as_ref().or(info.isa.as_ref());
    let slug = if is_avr_isa(isa) {
        // AVR 不看 `o.target`：那边只有 "host / 真机" 两档（AVR 是自研后端直接出镜像），
        // 不看芯片包 `[chip] target` 的写法会把产物落进 `host-…` 这种自相矛盾的名字里
        "avr".to_string()
    } else if is_xtensa_isa(isa) {
        // Xtensa 同理：自研后端直接出 HEX，与 host/thumbv7m 两档无关。
        "xtensa".to_string()
    } else if is_8051_isa(isa) {
        // 8051 同理（`stc/mcs51`）。
        "mcs51".to_string()
    } else {
        match o.target {
            zl_rt::Target::Host => "host".to_string(),
            zl_rt::Target::ThumbV7m => match isa {
                Some(isa) if isa.name != "zhul/cortex-m3" && !isa.name.is_empty() => isa
                    .name
                    .rsplit('/')
                    .next()
                    .unwrap_or("thumbv7m")
                    .to_string(),
                _ => "thumbv7m".to_string(),
            },
        }
    };
    // 档位也进目录名：同一文件的 debug 与 release 产物不互相覆盖
    let profile = if o.release { "release" } else { "debug" };
    PathBuf::from("target/zl-build").join(format!("{slug}-{profile}-{name}"))
}

/// **Intel HEX 自检**（AVR 与 Xtensa 两个自研后端共用同一份判据）。
///
/// 每条记录（含校验和字节）求和 ≡ 0 (mod 256)，且长度字段与记录长度自洽。
/// 返回 `(记录总数, 数据记录数)`；不通过就返回可读原因。
///
/// 为什么要在**写出之前**核：把一张自己都读不回来的 HEX 交给烧写器，等于让它踩雷。
/// 烧写器那边另有一份独立解析（`zl_probe`），两层都错才会漏网。
fn self_check_intel_hex(hex: &str) -> Result<(usize, usize), String> {
    let mut n_rec = 0usize;
    let mut bad_rec = 0usize;
    for line in hex.lines() {
        let bytes: Vec<u8> = line
            .strip_prefix(':')
            .map(|body| {
                (0..body.len() / 2)
                    .map(|i| u8::from_str_radix(&body[i * 2..i * 2 + 2], 16).unwrap_or(0xFF))
                    .collect()
            })
            .unwrap_or_default();
        let sum = bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b));
        let ok = !bytes.is_empty()
            && bytes.len() >= 5
            && sum == 0
            && bytes.len() == usize::from(bytes[0]) + 5;
        if !ok {
            bad_rec += 1;
        }
        n_rec += 1;
    }
    // 数据记录 = 全部记录数 − 最后那条 EOF
    let n_data = n_rec.saturating_sub(1);
    if bad_rec != 0 || n_data == 0 {
        return Err(format!(
            "自算的 Intel HEX 没通过自检（{bad_rec}/{n_rec} 条记录不对，数据记录 {n_data} 条）"
        ));
    }
    Ok((n_rec, n_data))
}

/// 8051 自研后端的收尾：MIR → **8051 IR** → 机器码 → **我们自己的 Intel HEX**。
///
/// 两级失败都要**点名**：① 下译（`zl_cgen_8051::lower`，这里的诊断是 `E8002`）；
/// ② 编码（`zl_cgen_8051::compile` 的 `CgError`，同样渲染成 `E8002`，不 panic、不产半成品）。
fn finish_8051_build(
    dir: &Path,
    program: &zl_mir::Program,
    chip_dir: Option<&Path>,
    clock_hz: u32,
    map: &zl_text::SourceMap,
) -> ExitCode {
    let Some(chip_dir) = chip_dir else {
        eprintln!(
            "error[E8002]: 8051 目标需要芯片包（引脚/SFR/Flash 事实都在 `chip.toml` 里）；\
             当前工程没有 `import` 任何芯片包"
        );
        return ExitCode::from(1);
    };
    let chip = match zl_pkg::load_chip(chip_dir) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error[E8002]: 读取芯片包失败：{e}");
            return ExitCode::from(1);
        }
    };
    // 本批的 SFR 地址/位号来自 STC8H 手册取证（`zl-cgen-8051` 的 `regs` 模块）；别的 8051
    // 芯片要各自核手册 —— 点名，不拿 S 系列的地址硬套。
    if chip.name != "stc/stc8h8k64u" {
        eprintln!(
            "error[E8002]: 8051 后端的 SFR/中断向量只对 STC8H8K64U 取证过（STC8H 手册）；\
             芯片包是 `{}` ⇒ 请先按该芯片手册取证",
            chip.name
        );
        return ExitCode::from(1);
    }
    let target = zl_cgen_8051::LowerTarget { clock_hz };
    let ir_program = match zl_cgen_8051::lower(program, &target) {
        Ok(p) => p,
        Err(diags) => {
            print!("{}", zl_diag::render_text(&diags, map));
            return ExitCode::from(1);
        }
    };
    let image = match zl_cgen_8051::compile(&ir_program) {
        Ok(i) => i,
        Err(e) => {
            let d = zl_diag::Diagnostic::new("E8002")
                .arg("what", e.to_string())
                .note("zl-cgen-8051 的编码阶段（见 docs/22 H3）".to_string());
            print!("{}", zl_diag::render_text(&[d], map));
            return ExitCode::from(1);
        }
    };
    let (n_rec, n_data) = match self_check_intel_hex(&image.hex) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error[E8002]: {e}——不写出产物");
            return ExitCode::from(1);
        }
    };
    let hex_path = dir.join("app.hex");
    let bin_path = dir.join("app.bin");
    let lst_path = dir.join("app.lst");
    for (path, bytes) in [
        (&hex_path, image.hex.as_bytes().to_vec()),
        (&bin_path, image.code.clone()),
    ] {
        if let Err(e) = std::fs::write(path, &bytes) {
            eprintln!("错误：无法写入 {}：{e}", path.display());
            return ExitCode::from(3);
        }
    }
    // 指令清单：8051 是变长指令，逐字节列（地址 + 6 位十六进制）
    let mut lst = String::new();
    for (i, b) in image.code.iter().enumerate() {
        lst.push_str(&format!("{:04X}: {:02X}\n", i, b));
    }
    if let Err(e) = std::fs::write(&lst_path, lst.as_bytes()) {
        eprintln!("错误：无法写入 {}：{e}", lst_path.display());
        return ExitCode::from(3);
    }
    println!(
        "已生成 {}（代码 {} B）",
        hex_path.display(),
        image.code.len()
    );
    println!(
        "  扁平镜像 {}（{} B，逐字节与 HEX 一致）｜Intel HEX：{n_data} 条数据记录 + EOF \
         （记录自检 {n_rec}/{n_rec} 通过）",
        bin_path.display(),
        image.code.len()
    );
    println!("  指令清单 {}", lst_path.display());
    println!(
        "  内存计划：DATA {} B / XDATA {} B｜时钟 {} Hz",
        image.ram.data_used(),
        image.ram.xdata_used(),
        clock_hz
    );
    for n in &image.notes {
        println!("  · {n}");
    }
    // 如实登记：这条链只到"编译期 + 产物"，没在真板上跑过（ISP 那条线验过的是手写 blink8051）。
    println!(
        "  ⚠ 本批只做到「ZL 源码 → 8051 机器码 → Intel HEX」；**这份产物一次都没在 STC8H8K64U \
         真板上跑过**（未验证 ✗）。烧写链路见 `zl-stc-usb`（2026-10-20 用手写 blink8051 验过 \
         INIT/ERASE/WRITE，但那是另一份产物），且**没有读回**能力"
    );
    ExitCode::SUCCESS
}

/// Xtensa 自研后端的收尾：MIR → Xtensa 机器码 → **我们自己的 Intel HEX**（+ `.bin`/`.lst`）。
///
/// 芯片事实（Flash/RAM 起点、GPIO/IO_MUX 基址、引脚）**全部来自芯片包**
/// （`chip.toml` 的 `[chip] flash_origin/ram_origin`、`[periph.gpio]/[periph.io_mux]`、
/// `[pin.*]`）—— 后端不认识任何芯片名。GPIO 的**寄存器偏移**这一层是 TRM 取证过的常量
/// （见 `zl_cgen_xtensa::mir_lower::GpioFacts`），只对 S3 成立 ⇒ 这里按 CPU 名点名。
#[allow(clippy::too_many_arguments)]
fn finish_xtensa_build(
    dir: &Path,
    program: &zl_mir::Program,
    chip_dir: Option<&Path>,
    image_esp: Option<&zl_pkg::ChipImageEsp>,
    map: &zl_text::SourceMap,
    partitions_path: Option<&str>,
) -> ExitCode {
    let Some(chip_dir) = chip_dir else {
        eprintln!(
            "error[E8002]: Xtensa 目标需要芯片包（Flash/RAM 起点、GPIO/IO_MUX 基址、引脚事实\
             都在 `chip.toml` 里）；当前工程没有 `import` 任何芯片包"
        );
        return ExitCode::from(1);
    };
    let chip = match zl_pkg::load_chip(chip_dir) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error[E8002]: 读取芯片包失败：{e}");
            return ExitCode::from(1);
        }
    };
    // GPIO 的寄存器**偏移**只对 ESP32-S3 取证过（TRM v1.8 §6.14/§6.15）；别的 Xtensa 芯片
    // 要各自按手册摘，不在本批范围 —— 点名而不是猜。
    if chip.name != "espressif/esp32s3" {
        eprintln!(
            "error[E8002]: Xtensa 后端的 GPIO 寄存器偏移只对 ESP32-S3 取证过（TRM v1.8 \
             §6.14/§6.15）；芯片包是 `{}`（CPU `{}`）⇒ 请先按该芯片手册取证",
            chip.name, chip.cpu
        );
        return ExitCode::from(1);
    }
    let (Some(&gpio_base), Some(&iomux_base)) =
        (chip.periphs.get("gpio"), chip.periphs.get("io_mux"))
    else {
        eprintln!(
            "error[E8002]: 芯片包 `{}` 缺少 `[periph.gpio] base` / `[periph.io_mux] base`\
             （Xtensa 的 GPIO 下译需要这两个基址）",
            chip.name
        );
        return ExitCode::from(1);
    };
    let mut gpio = zl_cgen_xtensa::mir_lower::GpioFacts::esp32s3();
    gpio.base = gpio_base;
    gpio.iomux_base = iomux_base;
    // 启动垫片要一个真实可用的栈顶：芯片包 RAM 的高端、16 字节对齐（Xtensa ABI 要求）。
    if chip.ram.1 < 64 {
        eprintln!(
            "error[E8002]: 芯片包 `{}` 的 `ram_len` 是 {} B，放不下栈（启动垫片要至少 64 B）",
            chip.name, chip.ram.1
        );
        return ExitCode::from(1);
    }
    let stack_top = (chip.ram.0 + chip.ram.1) & !15;
    // UART0 的事实（偏移/位段）只有 S3 取证过（见 `UartFacts`）；基址来自芯片包。
    let Some(&uart0_base) = chip.periphs.get("uart0") else {
        eprintln!(
            "error[E8002]: 芯片包 `{}` 缺少 `[periph.uart0] base`（Xtensa 的 UART 下译需要它）",
            chip.name
        );
        return ExitCode::from(1);
    };
    let mut uart = zl_cgen_xtensa::mir_lower::UartFacts::esp32s3();
    uart.base = uart0_base;
    // `every` 的协作式调度要把"毫秒"换成 CCOUNT 周期 ⇒ 需要 CPU 频率。
    // 取芯片包的 `cpu_hz`（S3：Datasheet 第 3 页的 **240 MHz 上限**）—— 见报告注记：
    // 二级引导把 CPU 配到别的频率时，`every` 的周期会按比例偏（真板未验证 ✗）。
    let cpu_hz = (chip.cpu_hz > 0).then_some(chip.cpu_hz);
    let target = zl_cgen_xtensa::mir_lower::LowerTarget {
        origin: chip.flash.0,
        state_base: chip.ram.0,
        gpio: Some(gpio),
        uart: Some(uart),
        cpu_hz,
        startup: Some(zl_cgen_xtensa::mir_lower::Startup { stack_top }),
    };
    let image = match zl_cgen_xtensa::mir_lower::lower(program, &target) {
        Ok(img) => img,
        Err(diags) => {
            print!("{}", zl_diag::render_text(&diags, map));
            return ExitCode::from(1);
        }
    };
    let hex = image.to_hex();
    let (n_rec, n_data) = match self_check_intel_hex(&hex) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error[E8002]: {e}——不写出产物");
            return ExitCode::from(1);
        }
    };
    let hex_path = dir.join("app.hex");
    let bin_path = dir.join("app.bin");
    let lst_path = dir.join("app.lst");
    for (path, bytes) in [
        (&hex_path, hex.as_bytes().to_vec()),
        (&bin_path, image.code.clone()),
    ] {
        if let Err(e) = std::fs::write(path, &bytes) {
            eprintln!("错误：无法写入 {}：{e}", path.display());
            return ExitCode::from(3);
        }
    }
    // 指令清单：地址 + 6 位十六进制（24 位指令；字节序按 Xtensa 的小端 3 字节）。
    // 代码起点 = `code_origin`（有启动垫片时前面还有 4 字节镜像头：`j` + 填充）。
    let code_off = (image.code_origin - image.origin) as usize;
    let code = &image.code[code_off..];
    let mut lst = String::new();
    for (i, c) in code.chunks(3).enumerate() {
        let w = u32::from(c[0]) | (u32::from(c[1]) << 8) | (u32::from(c[2]) << 16);
        lst.push_str(&format!(
            "{:08X}: {:06X}\n",
            image.code_origin + 3 * i as u32,
            w
        ));
    }
    if let Err(e) = std::fs::write(&lst_path, lst.as_bytes()) {
        eprintln!("错误：无法写入 {}：{e}", lst_path.display());
        return ExitCode::from(3);
    }
    // ── ESP 应用镜像（`[image.esp_app]`）：把"代码 ＋ 字面池"包成 esptool 认的镜像 ──
    //
    // 应用镜像的头/段表/校验和/SHA-256 的布局由 `zl_esp_image::image` 实现（那张表逐项照
    // esptool 的 `bin_image.py`，并在 ESP32-C3 上与 esptool 逐字节对拍过）。这里只提供
    // **S3 的数值**（`chip_id=9`、IROM/DROM 窗口、MMU 页对齐）—— 全部来自芯片包的
    // `[image.esp_app]`，内核不认识芯片名。
    let mut image_line = String::new();
    let mut app_image_len: Option<u64> = None;
    if let Some(img_cfg) = image_esp {
        let cfg = esp_image_config_of(img_cfg);
        let artifact = img_cfg.artifact.clone();
        let segs = vec![zl_esp_image::image::Seg {
            // 镜像第一段 = 启动垫片 + 池 + 代码，装载地址就是 flash 映射起点 ⇒
            // ROM/二级引导跳进来的第一字节正是我们的 `j code_origin`。
            addr: image.origin,
            data: image.code.clone(),
        }];
        match zl_esp_image::image::pack_segments(&segs, image.entry, &cfg) {
            Ok(packed) => {
                let path = dir.join(&artifact);
                if let Err(e) = std::fs::write(&path, &packed.bytes) {
                    eprintln!("错误：无法写入 {}：{e}", path.display());
                    return ExitCode::from(3);
                }
                app_image_len = Some(packed.bytes.len() as u64);
                image_line = format!(
                    "  ESP 应用镜像 {}（{} B：头 24 ＋ {} 段 ＋ 校验和/摘要；\
                     chip_id={}｜段数 {}｜checksum 0x{:02X}｜entry 0x{:08X}）",
                    path.display(),
                    packed.bytes.len(),
                    packed.input_segments,
                    cfg.chip_id,
                    packed.segment_count,
                    packed.checksum,
                    packed.entry
                );
            }
            Err(e) => {
                eprintln!("error[E8002]: ESP 应用镜像打包失败：{e}");
                return ExitCode::from(1);
            }
        }
    }
    // ── 分区表 `partitions.bin`（芯片包 `[boot.idf]`）：纯离线产物，S3 的引导链里
    //    "二级引导 / 分区表 / 应用镜像"三件中的一件（另外两件见 docs/23 §7.4 的余项）。
    //
    // 与 C3 的 `--boot-chain` 走**同一个** `pack_boot_partition_table`（一处实现两处用），
    // 所以两边的条目顺序、对齐、MD5、`0xFF` 补齐口径不会漂。
    let mut partition_line = String::new();
    let mut partition_note = String::new();
    // `(app 分区 label, 剩余字节)`：报告里给"还能长多少"这个数（不许只给"通过/失败"）
    let mut app_headroom: Option<(String, u64)> = None;
    if partitions_path.is_some() && chip.boot_idf.is_none() {
        eprintln!(
            "error[E8004]: 传了 `--partitions`，但芯片包 `{}` 没有 `[boot.idf]` 段 —— \
             这个目标不产出分区表（分区表是 ESP32 系列引导链的一部分，见 docs/23 §7.4）",
            chip.name
        );
        return ExitCode::from(1);
    }
    if let Some(boot) = chip.boot_idf.as_ref() {
        let flash_len = chip.flash.1;
        // `--partitions <csv>`：自定义表（构建期检查"不压表/不重叠/不越界"）。
        let custom = match partitions_path {
            Some(path) => match load_custom_partitions(path, boot, flash_len) {
                Ok(p) => Some(p),
                Err(e) => {
                    eprintln!("error[E8004]: {e}");
                    return ExitCode::from(1);
                }
            },
            None => None,
        };
        match pack_boot_partition_table(boot, flash_len, custom.as_deref()) {
            Ok((parts, pt, back)) => {
                // **应用镜像必须装得进 app 分区**（与 C3 引导链同一条判据）
                if let (Some(app_len), Some(app_part)) = (
                    app_image_len,
                    parts
                        .iter()
                        .find(|p| p.ptype == zl_esp_image::boot_chain::PART_TYPE_APP),
                ) {
                    app_headroom = Some((
                        app_part.label.clone(),
                        u64::from(app_part.size).saturating_sub(app_len),
                    ));
                    if app_len > u64::from(app_part.size) {
                        eprintln!(
                            "error[E8004]: 应用镜像 {app_len} B 装不进 app 分区 `{}`（0x{:X} = {} B，偏移 0x{:X}）—— \
                             改大分区（`--partitions` 的 CSV / 芯片包 `[boot.idf.partition.*]`）或缩小程序",
                            app_part.label, app_part.size, app_part.size, app_part.offset
                        );
                        return ExitCode::from(1);
                    }
                }
                let offset = boot.partition_table_offset.unwrap_or(0);
                let path = dir.join("partitions.bin");
                if let Err(e) = std::fs::write(&path, &pt) {
                    eprintln!("错误：无法写入 {}：{e}", path.display());
                    return ExitCode::from(3);
                }
                let labels: Vec<String> = parts
                    .iter()
                    .map(|p| format!("{}@0x{:X}/0x{:X}", p.label, p.offset, p.size))
                    .collect();
                let src = match partitions_path {
                    Some(p) => format!("来自 `--partitions {p}`"),
                    None => "来自芯片包 `[boot.idf.partition.*]`".to_string(),
                };
                let headroom = match &app_headroom {
                    Some((label, left)) => format!("｜app 分区 `{label}` 余量 {left} B"),
                    None => String::new(),
                };
                partition_line = format!(
                    "  分区表 {}（{} B：{} 条 ＋ MD5 条目；放在 Flash 0x{:X}，读回复算 MD5 = {}）｜{src}｜{}{headroom}",
                    path.display(),
                    pt.len(),
                    parts.len(),
                    offset,
                    zl_esp_image::boot_chain::md5::hex(&back.md5),
                    labels.join("、")
                );
                // **不许含糊**：产物齐了一半就直说
                partition_note = if boot.bootloader.is_none() {
                    format!(
                        "  ⚠ 分区表与 `{}` 都在了，但**二级引导产物没有**（芯片包没有 `[boot.idf] bootloader_*`）\
                         ⇒ 还不能拼出可烧的整片镜像；分区表本身与 ESP-IDF 的 `gen_esp32part.py` 逐字节对拍过（见 \
                         `crates/zl/tests/xtensa_build.rs`）",
                        image_esp
                            .map(|c| c.artifact.clone())
                            .unwrap_or_else(|| "app.espimage.bin".to_string())
                    )
                } else {
                    String::new()
                };
            }
            Err(e) => {
                eprintln!("error[E8004]: 分区表打包失败：{e}");
                return ExitCode::from(1);
            }
        }
    }
    let pool_bytes = image.pool.len() * 4;
    println!(
        "已生成 {}（代码 {} B + 字面池 {} B = {} B，{} 条指令）",
        hex_path.display(),
        code.len(),
        pool_bytes,
        image.code.len(),
        code.len() / 3
    );
    println!(
        "  镜像起点 0x{:08X}（入口跳转 + 字面池）｜代码起点 0x{:08X}（4 字节对齐）｜入口 0x{:08X}",
        image.origin, image.code_origin, image.entry
    );
    println!(
        "  扁平镜像 {}（{} B，逐字节与 HEX 一致）｜Intel HEX：{n_data} 条数据记录 + EOF \
         （记录自检 {n_rec}/{n_rec} 通过）",
        bin_path.display(),
        image.code.len()
    );
    println!("  指令清单 {}", lst_path.display());
    if !program.tasks.is_empty() {
        let periods: Vec<String> = program
            .tasks
            .iter()
            .map(|t| {
                if t.oneshot {
                    format!("after {}ms", t.period_ms)
                } else {
                    format!("every {}ms", t.period_ms)
                }
            })
            .collect();
        println!(
            "  `every`/`after` 任务：{} 个（{}）—— 由启动垫片里的 **CCOUNT 协作式调度循环**驱动\
             （无中断；`after` 只跑一次）；周期按芯片包 `cpu_hz = {} Hz` 换算（S3 Datasheet 第 3 页的**上限**，\
             二级引导若配到别的频率会按比例偏 —— 真板未验证 ✗）",
            program.tasks.len(),
            periods.join(" / "),
            chip.cpu_hz
        );
    }
    let frames: Vec<String> = image
        .frames
        .iter()
        .map(|(n, f)| format!("{n}={}B", f.size))
        .collect();
    println!("  栈帧：{}", frames.join(" "));
    if !image_line.is_empty() {
        println!("{image_line}");
    }
    if !partition_line.is_empty() {
        println!("{partition_line}");
    }
    if !partition_note.is_empty() {
        println!("{partition_note}");
    }
    // **不许含糊**：这里说清"到哪一步了"。
    if image_esp.is_some() {
        println!(
            "  ⚠ `app.espimage.bin` 是 **ESP 应用镜像**（头 24 B ＋ 段表 ＋ 校验和 ＋ SHA-256，\
             布局照 esptool 的 `bin_image.py`），启动垫片已做「设栈顶 → 清 state → call0 main \
             → 自旋」；但**它还不能单独启动**：S3 的 ROM 从 flash 偏移 0 取**二级引导**，\
             再由二级引导按**分区表**（默认 app 在 0x10000）跳进应用 —— 分区表本构建已产出\
             `partitions.bin`，**二级引导产物仍是余项**（要 ESP-IDF 的 bootloader 二进制，\
             属 docs/23 §7.4 的余项）。本机也没有 S3 真板 ⇒ 这份镜像一次都没烧过（未验证 ✗）"
        );
    } else {
        println!(
            "  ⚠ 芯片包没有 `[image.esp_app]` ⇒ 只出「代码 ＋ 字面池」的 HEX/BIN；\
             这不是能烧的应用镜像，也没有启动垫片（未验证 ✗）"
        );
    }
    ExitCode::SUCCESS
}

/// AVR 自研后端的收尾：MIR → AVR 机器码 → **我们自己的 Intel HEX**（+ 同名 `.bin`）。
///
/// 一条外部工具都不调：机器码是 `zl_cgen_avr::lower` 发的，HEX 是 `zl_cgen_avr::hex`
/// 算的（校验和按 Intel HEX 的定义自己加）。
///
/// 产物：
/// * `app.hex` —— Intel HEX（`zl probe flash` 直接吃这个文件）；
/// * `app.bin` —— 同样的字节的扁平镜像（不带地址记录，便于按字节对账/给别的工具）；
/// * `app.lst` —— 一页「地址、指令字、字节」的清单，真板对不上时用来反查。
fn finish_avr_build(
    dir: &Path,
    program: &zl_mir::Program,
    chip_dir: Option<&Path>,
    clock: Option<(u32, u32, u32, u32, u32)>,
    map: &zl_text::SourceMap,
) -> ExitCode {
    // 芯片事实：寄存器地址 / 向量号 / Flash / SRAM / 页大小**全部**来自芯片包
    let Some(chip_dir) = chip_dir else {
        eprintln!(
            "error[E8002]: AVR 目标需要芯片包（`[avr.reg]` / `[avr.vec]` / `[boot.stk500]` 都在里面）；\
             当前工程没有 `import` 任何芯片包"
        );
        return ExitCode::from(1);
    };
    let chip = match zl_pkg::load_chip(chip_dir) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error[E8002]: 读取芯片包失败：{e}");
            return ExitCode::from(1);
        }
    };
    // F_CPU 是**板级**事实（UNO = 16 MHz）：没有板级 `[clock]` 就传 0，
    // 让 `lower` 用它自己的话点名（不在这里猜 16 MHz）。
    let f_cpu = clock.map(|c| c.1).unwrap_or(0);
    let target = zl_cgen_avr::AvrTarget::from_chip(&chip, f_cpu);
    let image = match zl_cgen_avr::lower(program, &target) {
        Ok(img) => img,
        Err(diags) => {
            print!("{}", zl_diag::render_text(&diags, map));
            return ExitCode::from(1);
        }
    };
    let hex = image.to_hex();
    // 自检：每条记录（含校验和字节）求和 ≡ 0 (mod 256)，长度字段自洽。**写出去之前先核**，
    // 而且**核不过就不写**（把一张自己都读不回来的 HEX 交出去，等于让烧写器去踩雷；
    // 烧写器那边另有一份独立解析，两层都错才会漏网）。
    let (n_rec, n_data) = match self_check_intel_hex(&hex) {
        Ok(v) => v,
        Err(e) => {
            eprintln!(
                "error[E8002]: {e}——不写出产物：一张自己都读不回来的 HEX 交出去，\
                      等于让烧写器去踩雷"
            );
            return ExitCode::from(1);
        }
    };
    let hex_path = dir.join("app.hex");
    let bin_path = dir.join("app.bin");
    let lst_path = dir.join("app.lst");
    for (path, bytes) in [
        (&hex_path, hex.as_bytes().to_vec()),
        (&bin_path, image.code.clone()),
    ] {
        if let Err(e) = std::fs::write(path, &bytes) {
            eprintln!("错误：无法写入 {}：{e}", path.display());
            return ExitCode::from(3);
        }
    }
    // 指令清单：地址 + 4 位十六进制指令字（小端字节序按 AVR 的惯例显示）
    let mut lst = String::new();
    for (i, w) in image
        .code
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .enumerate()
    {
        lst.push_str(&format!("{:04X}: {:04X}\n", i * 2, w));
    }
    if let Err(e) = std::fs::write(&lst_path, lst.as_bytes()) {
        eprintln!("错误：无法写入 {}：{e}", lst_path.display());
        return ExitCode::from(3);
    }
    let sum16 = image
        .code
        .iter()
        .fold(0u16, |a, b| a.wrapping_add(u16::from(*b)));
    let page = target.page_size.max(1);
    let pages = image.len().div_ceil(page as usize);
    println!(
        "已生成 {}（{} B / {} 条指令，F_CPU = {} Hz）",
        hex_path.display(),
        image.len(),
        image.words(),
        f_cpu
    );
    println!(
        "  扁平镜像 {}（{} B，逐字节与 HEX 一致）",
        bin_path.display(),
        image.code.len()
    );
    println!(
        "  Intel HEX：{n_data} 条数据记录 + EOF，记录自检 {n_rec}/{n_rec} 通过；\
         字节累加和 0x{sum16:04X}"
    );
    println!(
        "  STK500 烧写计划：页大小 {page} B ⇒ {pages} 页（末页补 0x{:02X} 到 {page} B），\
         地址 0x{:04X}..0x{:04X}",
        zl_probe::avr_stk500::ERASED,
        image.origin,
        image.origin as usize + pages * page as usize
    );
    println!("  指令清单 {}", lst_path.display());
    println!(
        "  RAM 变量区：SRAM 0x{:04X} 起（state/局部变量 + `every` 的软件计数器）",
        target.ram_origin
    );
    ExitCode::SUCCESS
}

/// 解析后端：CLI > 清单 `[build] backend` > 芯片包默认 > `clang`。
fn resolve_backend(cli: Option<&str>, root_file: &str) -> Result<Backend, String> {
    // 芯片包默认后端（芯片能自己决定用哪个后端）
    let chip_backend = zl_pkg::load_project(std::path::Path::new(root_file))
        .ok()
        .and_then(|p| p.chip.and_then(|c| c.backend));
    let manifest_backend = zl_pkg::find_manifest(std::path::Path::new(root_file))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| zl_pkg::parse_manifest(&t).ok())
        .and_then(|m| m.backend);
    let raw = cli
        .map(str::to_string)
        .or(manifest_backend)
        .or(chip_backend)
        .unwrap_or_else(|| "clang".to_string());
    match raw.as_str() {
        "clang" => Ok(Backend::Clang),
        "zl" => Ok(Backend::Zl),
        "avr" => Ok(Backend::Avr),
        "xtensa" => Ok(Backend::Xtensa),
        other => Err(other.to_string()),
    }
}

/// `zl svd`：由 SVD 生成芯片包的寄存器映射与芯片数据。
fn cmd_svd(args: &[String]) -> ExitCode {
    let mut svd: Option<String> = None;
    let mut name: Option<String> = None;
    let mut out_dir: Option<String> = None;
    let mut license: Option<String> = None;
    let mut check = false;
    let mut target: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--name" => {
                i += 1;
                name = args.get(i).cloned();
            }
            "-o" | "--out" => {
                i += 1;
                out_dir = args.get(i).cloned();
            }
            "--license" => {
                i += 1;
                license = args.get(i).cloned();
            }
            "--check" => check = true,
            // 生成时写进 [chip] target 的三元组；不给就按 SVD 的 CPU 推断
            "--target" => {
                i += 1;
                target = args.get(i).cloned();
            }
            other => {
                if svd.is_none() {
                    svd = Some(other.to_string());
                } else {
                    return usage_error("svd 只接受一个 SVD 文件");
                }
            }
        }
        i += 1;
    }
    let (Some(svd), Some(name), Some(out_dir)) = (svd, name, out_dir) else {
        return usage_error("用法：zl svd <文件.svd> --name <包名> -o <目录> [--check]");
    };
    let Ok(xml) = std::fs::read_to_string(&svd) else {
        eprintln!("error[E8001]: 无法读取 {svd}");
        return ExitCode::from(3);
    };
    let device = match zl_svd::parse_svd(&xml) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error[E8001]: 解析 SVD 失败：{e}");
            return ExitCode::from(3);
        }
    };
    // 解析期间的**非致命**警告（内存块读不出、寄存器重名改名、中断号按厂商头更正…）：
    // 打到 stderr，不进 stdout —— 生成物的 stdout 只有"生成成功（N 外设 / M 中断）"那一行，
    // 导入流水线靠它取计数。
    for w in &device.warnings {
        eprintln!("警告：{w}");
    }
    let dir = std::path::Path::new(&out_dir).join(&name);
    let (registers_h, reg_warnings) = match zl_svd::generate_registers_h_report(&device) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("error[E8001]: 生成 registers.h 失败：{e}");
            return ExitCode::from(3);
        }
    };
    for w in &reg_warnings {
        eprintln!("警告：{w}");
    }
    let existing = std::fs::read_to_string(dir.join("chip.toml")).ok();
    let existing_source = std::fs::read_to_string(dir.join("SOURCE")).ok();
    // 许可证：显式给的最优先，否则从已有 SOURCE 读回（`--check` 不必重复传）
    let license = license
        .or_else(|| {
            existing_source
                .as_deref()
                .and_then(zl_svd::license_of_source)
        })
        .unwrap_or_else(|| "未知（随 SVD 原始许可证）".to_string());
    // 目标优先用 `--target`；否则按 SVD 的 CPU 推断（RISC-V 芯片不能拿到 Arm 的 triple）
    let triple = match target.clone() {
        Some(t) => t,
        None => match zl_svd::default_target_for_cpu(&device.cpu) {
            Some(t) => {
                // 推断要**说出来**，不能静默：厂商 SVD 的 <cpu> 字段可能是过期的
                // （实测 gd32vf103.svd 里写着 CM3，而那是颗 RISC-V 芯片）。
                eprintln!(
                    "提示：按 SVD 的 CPU `{}` 推断目标 = {t}；若与该芯片实际不符，请用 `--target` 覆盖",
                    device.cpu
                );
                t.to_string()
            }
            None => {
                // **推不出来就不猜**：WCH 的 SVD 没有可用的 `<cpu>`，以前这里静默写 Arm 默认，
                // 于是 CH32V003（RISC-V）生成的配置里写着 thumbv7m。
                eprintln!(
                    "error[E9310]: 无法从 SVD 的 CPU 推断目标（读到的是 `{}`）\n  = note: 请用 `--target <三元组或指令集包名>` 显式指定，例如 `--target zhul/rv32imc`",
                    device.cpu
                );
                return ExitCode::from(2);
            }
        },
    };
    // 推断/指定的目标必须**真的能解析到指令集包**：否则生成出来的 `[chip] target` 是错的，
    // 而错误会推迟到构建期才以「未知目标」的形式出现（拿 RISC-V 芯片的 SVD 生成 Arm triple 就是这样）。
    if zl_pkg::target::resolve_target(&triple).is_none() {
        let list = zl_pkg::target::builtin_targets()
            .iter()
            .map(|t| t.name.clone())
            .collect::<Vec<_>>()
            .join(" / ");
        eprintln!(
            "error[E9310]: 生成时要用到的指令集包找不到：`{triple}`（SVD 的 CPU 是 `{}`）\n  = note: 可用：{list}；也可以用 `--target <三元组>` 显式指定",
            device.cpu
        );
        return ExitCode::from(3);
    }
    // `[chip] cpu` 与 `[chip] target` **不许自相矛盾**：目标包说了算。
    // 实测 gd32vf103.svd 的 <cpu> 是过期的 CM3（那是颗 RISC-V），若不校正就会生成
    // `target = zhul/rv32imc` 而 `cpu = cortex-m3` 的配置 —— 后面的人只能靠猜哪个是真的。
    let mut device = device;
    let resolved = zl_pkg::target::resolve_target(&triple);
    if let Some(t) = &resolved {
        if let Some(arch) = &t.arch {
            device.cpu = arch.clone(); // 非 Arm：cpu 记架构（rv32imc）
        } else if !t.cpu.is_empty() {
            device.cpu = t.cpu.clone();
        }
    }
    // `[chip] has_*` 三条机器事实**从指令集包来**（§4.2 的 `target.toml` 是它们的唯一来源）：
    // 以前生成器无条件写 true/true/true，拿 RISC-V 的 SVD 生成时三行全错
    //（`RV32EC` 既没有 Thumb-2 也没有硬件除法，更没有 Arm 的位带）。
    let flags = zl_svd::MachineFlags {
        thumb2: resolved.as_ref().map(|t| t.thumb2).unwrap_or(true),
        hw_divide: resolved.as_ref().map(|t| t.hw_divide).unwrap_or(true),
        bitband: resolved
            .as_ref()
            .map(|t| zl_svd::cpu_has_bitband(&t.cpu))
            .unwrap_or(true),
        // `has_fpu` **从指令集包来**（`target.toml` 的 `fpu` 项）：以前写死 false，
        // 于是 STM32F401CC / H743VI 这些**带 FPU** 的芯片包都记着"没有 FPU"。
        fpu: resolved.as_ref().map(|t| t.fpu.is_some()).unwrap_or(false),
    };
    let chip_toml = zl_svd::generate_chip_toml(&device, existing.as_deref(), &name, &triple, flags);
    let interrupts_h = zl_svd::generate_interrupts_h(&device);
    let source = zl_svd::generate_source(&device, &svd, &license, existing_source.as_deref());

    if check {
        let mut drift = Vec::new();
        for (file, want) in [
            ("registers.h", &registers_h),
            ("interrupts.h", &interrupts_h),
            ("chip.toml", &chip_toml),
            ("SOURCE", &source),
        ] {
            match std::fs::read_to_string(dir.join(file)) {
                Ok(have) if &have == want => {}
                Ok(_) => drift.push(format!("{file} 与 SVD 不一致（生成后手改过？）")),
                Err(_) => drift.push(format!("{file} 不存在")),
            }
        }
        if drift.is_empty() {
            println!("{}：生成物与 SVD 一致", dir.display());
            return ExitCode::SUCCESS;
        }
        for d in &drift {
            eprintln!("error[E9131]: {d}");
        }
        return ExitCode::from(1);
    }

    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("error[E8001]: 无法创建目录 {}：{e}", dir.display());
        return ExitCode::from(3);
    }
    for (file, content) in [
        ("registers.h", &registers_h),
        ("interrupts.h", &interrupts_h),
        ("chip.toml", &chip_toml),
        ("SOURCE", &source),
    ] {
        let path = dir.join(file);
        if let Err(e) = std::fs::write(&path, content) {
            eprintln!("error[E8001]: 写入 {} 失败：{e}", path.display());
            return ExitCode::from(3);
        }
        println!("已生成 {}", path.display());
    }
    println!(
        "（{} 个外设 / {} 条中断；引脚能力表与驱动实现是手写文件，不会被覆盖）",
        device.peripherals.len(),
        device.interrupts.len()
    );
    ExitCode::SUCCESS
}

fn cmd_explain(args: &[String]) -> ExitCode {
    let json = args.iter().any(|a| a == "--json");
    if args.iter().any(|a| a == "--all") {
        if json {
            let mut s = String::from("[\n");
            for (i, c) in codes::all().iter().enumerate() {
                if i > 0 {
                    s.push_str(",\n");
                }
                s.push_str(&format!(
                    "  {{\"code\":{},\"severity\":{},\"category\":{},\"message\":{},\"messageEn\":{},\"definedIn\":{},\"fixable\":{}}}",
                    zl_diag::json_string(c.code),
                    zl_diag::json_string(c.severity.as_str()),
                    zl_diag::json_string(c.category),
                    zl_diag::json_string(c.message),
                    zl_diag::json_string(c.message_en),
                    zl_diag::json_string(c.defined_in),
                    c.fixable
                ));
            }
            s.push_str("\n]\n");
            print!("{s}");
        } else {
            for c in codes::all() {
                println!(
                    "{:<6} {:<8} {:<12} {}",
                    c.code,
                    c.severity.as_str(),
                    c.category,
                    c.message
                );
            }
            println!(
                "\n共 {} 条（来源：spec/diagnostics.json）",
                codes::all().len()
            );
        }
        return ExitCode::SUCCESS;
    }
    let Some(code) = args.iter().find(|a| !a.starts_with("--")) else {
        return usage_error("explain 需要一个错误码，如 E3007");
    };
    match explain_text(code) {
        Some(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        None => {
            eprintln!("未知错误码：{code}（用 `zl explain --all` 查看全部）");
            ExitCode::from(2)
        }
    }
}

/// `build` 的选项。
struct BuildOpts {
    target: zl_rt::Target,
    /// 指令集（`--target` 给了指令集包/三元组时）。
    isa: Option<zl_pkg::target::Targeting>,
    ticks: u32,
    emit_c: Option<String>,
    out: Option<String>,
    cc: Option<String>,
    /// 代码生成后端：`clang`（生成 C 交 C 编译器）或 `zl`（自研 zl-arm 后端）。
    backend: Option<String>,
    run: bool,
    release: bool,
    /// 打印性能统计（zl 后端：解释器执行步数；clang 后端：静态指令数）。
    stats: bool,
    /// 忽略构建缓存，强制重新编译链接。
    rebuild: bool,
    /// 测试模式：宿主档 `main` 跑 `test "…" { }` 块（`zl test` 用）。
    test_mode: bool,
    irqs: Vec<(String, u64)>,
    file: String,
    /// `--sign <密钥文件>`：给产物写 `<产物>.manifest.json` + `<产物>.sig`（R11）。
    sign: Option<String>,
    /// `--version <N>`：清单里的版本号（不写就是"上一次清单 +1"，单调递增）。
    sign_version: Option<u64>,
    /// `--boot-chain`：除了应用镜像，再产出**能真正启动的合并镜像**
    /// （二级引导 + 分区表 + 应用，见 `zl_link::boot_chain`）。
    ///
    /// **显式请求才做**：二级引导是外部产物（本仓库不含二进制，见 `spec/packages.md` §4.5），
    /// 拿不到就点名 `E8004` —— 绝不静默退回"能烧但跑不起来"的裸应用镜像。
    boot_chain: bool,
    /// `--bootloader <路径>`：显式指定二级引导产物（ELF 或已打好的 ESP 镜像 `.bin`）。
    bootloader: Option<String>,
    /// `--partitions <file.csv>`：**自定义分区表**（ESP-IDF `gen_esp32part.py` 的 CSV 格式）。
    ///
    /// 给了就用它覆盖芯片包的默认单 app 表；不给就沿用芯片包 `[boot.idf.partition.*]`。
    /// 只影响产出 `partitions.bin` 的目标（ESP32-S3 / C3 引导链）。
    partitions: Option<String>,
}

fn parse_build_args(args: &[String]) -> Result<BuildOpts, String> {
    let mut o = BuildOpts {
        target: zl_rt::Target::Host,
        isa: None,
        ticks: 1000,
        emit_c: None,
        out: None,
        cc: None,
        backend: None,
        run: false,
        release: false,
        stats: false,
        rebuild: false,
        test_mode: false,
        irqs: Vec::new(),
        file: String::new(),
        sign: None,
        sign_version: None,
        boot_chain: false,
        bootloader: None,
        partitions: None,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--target" => {
                i += 1;
                let v = args
                    .get(i)
                    .ok_or_else(|| "--target 需要一个值".to_string())?;
                if v == "host" {
                    o.target = zl_rt::Target::Host;
                } else if let Some(isa) = zl_pkg::target::resolve_target(v) {
                    o.target = zl_rt::Target::ThumbV7m;
                    o.isa = Some(isa);
                } else {
                    let list = zl_pkg::target::builtin_targets()
                        .iter()
                        .map(|t| t.name.clone())
                        .collect::<Vec<_>>()
                        .join(" / ");
                    return Err(format!(
                        "未知目标：{v}（可用：host / {list}；也可以直接写三元组）"
                    ));
                }
            }
            "--ticks" => {
                i += 1;
                let v = args
                    .get(i)
                    .ok_or_else(|| "--ticks 需要一个值".to_string())?;
                o.ticks = v.parse().map_err(|_| format!("--ticks 需要整数：{v}"))?;
            }
            "--emit-c" => {
                i += 1;
                o.emit_c = Some(
                    args.get(i)
                        .ok_or_else(|| "--emit-c 需要一个路径".to_string())?
                        .clone(),
                );
            }
            "-o" | "--out" => {
                i += 1;
                o.out = Some(
                    args.get(i)
                        .ok_or_else(|| "-o 需要一个路径".to_string())?
                        .clone(),
                );
            }
            "--cc" => {
                i += 1;
                o.cc = Some(
                    args.get(i)
                        .ok_or_else(|| "--cc 需要一个命令".to_string())?
                        .clone(),
                );
            }
            "--backend" => {
                i += 1;
                o.backend = Some(
                    args.get(i)
                        .ok_or_else(|| "--backend 需要一个值（clang / zl）".to_string())?
                        .clone(),
                );
            }
            "--run" => o.run = true,
            "--irq" => {
                i += 1;
                let v = args.get(i).ok_or_else(|| "--irq 需要值".to_string())?;
                o.irqs.push(parse_irq_spec(v)?);
            }
            "--release" => o.release = true,
            "--stats" => o.stats = true,
            "--rebuild" => o.rebuild = true,
            "--test-mode" => o.test_mode = true,
            "--boot-chain" => o.boot_chain = true,
            "--bootloader" => {
                i += 1;
                o.bootloader = Some(
                    args.get(i)
                        .ok_or_else(|| {
                            "--bootloader 需要一个路径（二级引导的 .elf 或已打好的 .bin）"
                                .to_string()
                        })?
                        .clone(),
                );
            }
            "--partitions" => {
                i += 1;
                o.partitions = Some(
                    args.get(i)
                        .ok_or_else(|| {
                            "--partitions 需要一个 CSV 路径（ESP-IDF gen_esp32part.py 的格式：\
                             name, type, subtype, offset, size）"
                                .to_string()
                        })?
                        .clone(),
                );
            }
            "--sign" => {
                i += 1;
                o.sign = Some(
                    args.get(i)
                        .ok_or_else(|| "--sign 需要一个密钥文件路径（.zlkey）".to_string())?
                        .clone(),
                );
            }
            "--version" => {
                i += 1;
                let v = args
                    .get(i)
                    .ok_or_else(|| "--version 需要一个整数（清单版本号）".to_string())?;
                o.sign_version = Some(
                    v.parse::<u64>()
                        .map_err(|_| format!("--version 需要非负整数，收到 `{v}`"))?,
                );
            }
            other if other.starts_with("--") => return Err(format!("未知选项：{other}")),
            other => {
                if o.file.is_empty() {
                    o.file = other.to_string();
                } else {
                    return Err("只能指定一个源文件".to_string());
                }
            }
        }
        i += 1;
    }
    if o.file.is_empty() {
        return Err("build 需要一个源文件".into());
    }
    Ok(o)
}

/// 解析 `--irq NAME@250ms`。
fn parse_irq_spec(spec: &str) -> Result<(String, u64), String> {
    let (name, period) = spec
        .split_once('@')
        .ok_or_else(|| format!("--irq 需要形如 EXTI0@250ms：{spec}"))?;
    if name.is_empty() {
        return Err(format!("--irq 缺少中断名：{spec}"));
    }
    let digits: String = period
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '_')
        .collect();
    let unit: String = period
        .chars()
        .skip_while(|c| c.is_ascii_digit() || *c == '_')
        .collect();
    let v: u64 = digits
        .replace('_', "")
        .parse()
        .map_err(|_| format!("--irq 的周期不是整数：{spec}"))?;
    let ms = match unit.as_str() {
        "ms" | "" => v,
        "s" => v.checked_mul(1000).ok_or("--irq 周期过大")?,
        "us" if v % 1000 == 0 => v / 1000,
        other => return Err(format!("--irq 的周期单位应是 ms/s/us，得到 `{other}`")),
    };
    if ms == 0 {
        return Err(format!("--irq 的周期必须大于 0：{spec}"));
    }
    Ok((name.to_string(), ms))
}

/// WiFi 凭据的**构建期注入**：环境变量 → C 宏（`spec/stdlib.md` §2.6）。
///
/// 规矩（可执行断言见 `crates/zl/tests/wifi_hal.rs`）：
/// * **凭据绝不进仓库**：没有默认值，没设环境变量就是**没有**这个宏（`wifi.c` 的
///   `zl_wifi_join()` 于是返回 `ZL_WIFI_ERR_NO_CRED` 并在串口点名「未注入凭据」）；
/// * 空字符串等于没设（`ZL_WIFI_SSID=""` 不该变成一个"空 SSID 的宏"）；
/// * 值按 C 字符串字面量转义（`\` 与 `"`）；含换行/回车的值**拒绝注入**并打印原因
///   （静默把它吞成一行 = 悄悄改用户的密码）；
/// * 宏进**构建缓存键**（见 `build_cmd`）：换了 SSID 再构建必须重编 —— 否则会复用
///   连旧 AP 的旧固件，而报错只会出现在"怎么连的还是上一个网"。
fn wifi_credential_defines() -> Vec<String> {
    let mut out = Vec::new();
    for name in ["ZL_WIFI_SSID", "ZL_WIFI_PASS"] {
        let Some(value) = std::env::var_os(name) else {
            continue;
        };
        let value = value.to_string_lossy().to_string();
        if value.is_empty() {
            continue;
        }
        if value.contains(['\n', '\r']) {
            eprintln!(
                "警告：环境变量 {name} 里有换行/回车 —— 拒绝把它编进固件（凭据里不该有换行，\
                 静默吞掉等于改你的密码）；本次构建按「未注入」处理"
            );
            continue;
        }
        let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
        out.push(format!("-D{name}=\"{escaped}\""));
    }
    out
}

/// 真机档收尾：编译每个 .c 到目标文件，解析 ELF 出资源报告，尽量链接。
/// 构建缓存键：**生成的 C/H 文件内容 + 编译器及其版本 + zl 自身二进制指纹**。
///
/// 为什么不只哈希源文件：代码生成选项（target / release / ticks / 芯片时钟 / irqs …）
/// 都会改变生成的 C，哈希「已生成的 C」就等于覆盖了**代码生成**的全部选项——不会出现
/// 「改了选项却复用旧产物」这种最难查的假象。
///
/// **但"编译选项"不在生成的 C 里**：同一个 C 配 `-O2` 与配 `-O2 -flto` 是两个产物。
/// 这一条曾经漏了 —— 给 release 加上 `-flto` 之后，旧缓存会被继续复用，
/// 于是"量到的是旧产物的数字"。所以 `cflags` 也进键。
///
/// 为什么哈希 zl 自身：开发期版本号不变，但后端逻辑可能已经改了；
/// 用二进制指纹兜住这一类（同「拿旧二进制量结果」是同一个坑）。
fn build_cache_key(dir: &std::path::Path, cc: &str, variant: &str, cflags: &[&str]) -> String {
    let mut items: Vec<(String, Vec<u8>)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            let is_src = matches!(
                p.extension().and_then(|x| x.to_str()),
                Some("c") | Some("h") | Some("ld")
            );
            // `linker.ld` 是**算完键之后**由构建写的，把它算进键会自己制造缓存失效
            //（第一次不存在、第二次存在 → 键不同）。内存事实已经进 variant 了，这里排除。
            let is_ld = p.file_name().and_then(|n| n.to_str()) == Some("linker.ld");
            if is_src && !is_ld && p.is_file() {
                if let (Some(name), Ok(bytes)) =
                    (p.file_name().and_then(|x| x.to_str()), std::fs::read(&p))
                {
                    items.push((name.to_string(), bytes));
                }
            }
        }
    }
    items.sort();
    let mut buf = Vec::new();
    for (name, bytes) in &items {
        buf.extend_from_slice(name.as_bytes());
        buf.push(0);
        buf.extend_from_slice(bytes);
        buf.push(0);
    }
    // 后端/档位必须进键：同一个 C 在 clang 与 zl 后端下**产物不同**（且 zl 后端不产 .o），
    // 而两者共用同一个产物目录 —— 少了这一段就会互相误命中。
    buf.extend_from_slice(b"|variant=");
    buf.extend_from_slice(variant.as_bytes());
    buf.extend_from_slice(b"|cflags=");
    for f in cflags {
        buf.extend_from_slice(f.as_bytes());
        buf.push(b' ');
    }
    buf.extend_from_slice(b"|cc=");
    buf.extend_from_slice(cc.as_bytes());
    buf.extend_from_slice(b"|ccver=");
    buf.extend_from_slice(cc_version(cc).as_bytes());
    buf.extend_from_slice(b"|zl=");
    if let Ok(me) = std::env::current_exe() {
        if let Ok(bytes) = std::fs::read(&me) {
            buf.extend_from_slice(zl_pkg::sha256::digest_hex(&bytes).as_bytes());
        }
    }
    zl_pkg::sha256::digest_hex(&buf)
}

/// 编译器版本（第一行）——换编译器/换版本不能让缓存命中。
fn cc_version(cc: &str) -> String {
    std::process::Command::new(cc)
        .arg("--version")
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .to_string()
        })
        .unwrap_or_default()
}

/// 真机档资源报告：解析构建目录里的 `.o`，打印目标 / 摘要 / 段布局，并校验容量。
///
/// 抽成独立函数的理由：**构建缓存命中时不重新编译**，但报告是用户预期的一部分
/// （也有测试钉着），所以命中路径要能重新导出同一份报告 —— `.o` 就在构建目录里。
/// 确保 `app.hex` / `app.sym` 与 `app.bin` / `app.elf` 同时存在。
///
/// 正常链接时由 `zl_link::link` 一次写全；这个函数管的是**缓存命中**那条路
/// （产物是复用的，但目录可能是旧版本留下的）。
fn ensure_extra_artifacts(exe: &std::path::Path, map: zl_rt::MemoryMap) -> Result<(), String> {
    let bin_path = exe.with_extension("bin");
    let hex_path = exe.with_extension("hex");
    let sym_path = exe.with_extension("sym");
    if hex_path.is_file() && sym_path.is_file() {
        return Ok(());
    }
    let elf = std::fs::read(exe).map_err(|e| format!("读取 {} 失败：{e}", exe.display()))?;
    if !hex_path.is_file() {
        let bin = zl_link::elf_to_bin(&elf, &map)?;
        std::fs::write(
            &hex_path,
            zl_link::artifacts::bin_to_hex(&bin, map.flash_origin),
        )
        .map_err(|e| format!("写 {} 失败：{e}", hex_path.display()))?;
        let _ = &bin_path;
    }
    if !sym_path.is_file() {
        let sym = zl_link::artifacts::symbols_text(&elf)?;
        std::fs::write(&sym_path, sym)
            .map_err(|e| format!("写 {} 失败：{e}", sym_path.display()))?;
    }
    Ok(())
}

/// clang 真机档固件的**额外入口**：语言层 `fn main()`（cgen `emit_main_bare` 会调它）。
///
/// cgen 的 `emit_main_bare` 现在在上电时调一次 `zl_fn_main()`（早于第一轮任务），
/// 所以可达性分析必须把它当入口 —— 否则一个**只写 `fn main()`** 的核会被报
/// `W8001`（"上电后只会空转"），而那是与事实相反的假警告；栈上界也会漏掉
/// main 调用的那些函数。只认**根模块**的零参 `main`（与 cgen 发射调用点的判据一致）。
fn firmware_entry_roots(program: &zl_mir::Program) -> Vec<String> {
    if program
        .fns
        .iter()
        .any(|f| f.prefix.is_empty() && f.name == "main" && f.params.is_empty())
    {
        vec!["main".to_string()]
    } else {
        Vec::new()
    }
}

/// **入口可达性**（W8001）：这份固件到底会不会执行语言层函数。
///
/// 必须在链接之前算 —— `--gc-sections` 之后未被引用的符号已经回收，事后扫 ELF 查不出来。
/// 抽成独立函数是因为**两条后端路径都要报**：以前只有 clang 路径调 `bare_report`，
/// 自研后端走自己的报告，于是同一份程序换个后端就**少一条警告**（同一事实两条路径，S1 的老毛病）。
fn emit_entry_reachability(program: &zl_mir::Program, extra_roots: &[String]) {
    {
        let r = program.reachability_from(extra_roots);
        if r.roots.is_empty() {
            // **正式诊断**（不是打印一行）：编辑器与 CI 都能看到同一个码。
            let d = zl_diag::Diagnostic::new("W8001").note(format!(
            "这个核没有任何任务/中断会调用语言层函数；`bench()` 这类零参入口只在 `--stats` / `zl test` 下被调用，真机档不会执行它{}",
            if r.unreachable.is_empty() {
                String::new()
            } else {
                format!(
                    "（未被引用的函数：{}）",
                    r.unreachable.iter().cloned().collect::<Vec<_>>().join("、")
                )
            }
        ));
            print!("{}", zl_diag::render_text(&[d], &SourceMap::new()));
        } else {
            println!(
                "入口可达性：从 {} 个入口函数可达 {} 个语言层函数",
                r.roots.len(),
                r.reachable.len()
            );
            if !r.unreachable.is_empty() {
                println!(
                    "  未被引用（链接期会被 --gc-sections 回收）：{}",
                    r.unreachable.into_iter().collect::<Vec<_>>().join("、")
                );
            }
        }
    }
}

/// 语言层栈上界（唯一算法：最长帧路径 + 中断嵌套预留）。
///
/// 抽成函数是为了让"链接前的容量校验"与"链接后的镜像报告"用**同一个数**：
/// 两处各算一次迟早会漂移，而栈上界是容量判断的一半。
fn stack_of(program: &zl_mir::Program) -> u32 {
    let frames = frames_of(program);
    zl_link::stack_bound(&frames, 128) // + 中断嵌套预留
}

/// 真机档资源报告 + 启动契约/容量校验。
///
/// **数字来自链接产物**（`app.elf` 的段 + `app.bin` 的长度），不是目标文件的段大小之和：
/// `--gc-sections` 会把没被引用的段丢掉，所以"目标文件和"只是**上界** ——
/// 实测 `record-point` 的 M3 release：目标文件和 3078 B，而真正烧进 Flash 的 `app.bin`
/// 只有 520 B（差的那 2.5 KB 全是 `-ffunction-sections` 之后被回收的死代码）。
/// 报告按链接产物出之后，"构建缓存命中时也能重印报告"这条要求也顺势满足
///（产物在，`.o` 可能已经被清掉；以前靠 `.o`，所以必须重建才能给报告）。
// 参数已经 8 个（多出来的是"入口集合"与"启动契约由谁负责"两条事实）。
// 再包一个结构体只是把清单挪个地方 —— 真正该拆的是这个函数的职责，但那不在本轮范围。
#[allow(clippy::too_many_arguments)]
fn bare_report(
    dir: &std::path::Path,
    program: &zl_mir::Program,
    map: zl_rt::MemoryMap,
    chip_name: Option<&str>,
    isa: Option<&zl_pkg::target::Targeting>,
    arch: zl_rt::BareArch,
    entry_roots: &[String],
    idf_startup: bool,
) -> Result<(), String> {
    let stack = stack_of(program);
    // 优先用**链接产物**（`app.elf` + `app.bin`）：那才是交付物。
    //
    // **但只认"这一轮刚链出来的"那一份**：构建目录是复用的，上一轮（甚至是另一个目标/
    // 另一套启动契约）的 `app.elf` 会留在原地。拿它来验本轮契约会验出**上一轮的产物**
    // （真实现象：`blink-supermini` 的目录里躺着旧的裸机 `app.elf`，于是"缺少符号
    // `app_main`"——而那份符号在这一轮的对象文件里是有的）。
    // 判据：`app.elf` 不旧于目录里最新的目标文件。
    let elf_path = dir.join("app.elf");
    let bin_path = dir.join("app.bin");
    let elf_is_fresh = || -> bool {
        let Ok(elf_meta) = std::fs::metadata(&elf_path) else {
            return false;
        };
        let Ok(elf_t) = elf_meta.modified() else {
            return false;
        };
        let newest_obj = std::fs::read_dir(dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("o"))
            .filter_map(|e| e.metadata().ok()?.modified().ok())
            .max();
        match newest_obj {
            Some(t) => elf_t >= t,
            None => true,
        }
    };
    let fresh = elf_is_fresh();
    let fresh_elf: Option<Vec<u8>> = if fresh {
        std::fs::read(&elf_path).ok()
    } else {
        None
    };
    let report = match (fresh_elf, std::fs::metadata(&bin_path)) {
        (Some(elf), Ok(bin)) => {
            // RAM 静态占用仍从 ELF 段算（`.data` + `.bss` + `COMMON`），
            // 那是"链接之后"的真实占用，与 `.o` 口径无关。
            let o = zl_link::parse_elf(&elf)
                .map_err(|e| format!("错误：解析 {} 失败：{e}", elf_path.display()))?;
            let ram_static = o
                .sections
                .iter()
                .filter(|s| {
                    s.is_alloc()
                        && (s.name.starts_with(".data")
                            || s.name.starts_with(".bss")
                            || s.name == "COMMON")
                })
                .map(|s| s.size)
                .sum();
            zl_link::report_from_elf(
                &elf,
                zl_link::ImageFacts {
                    flash: bin.len() as u32,
                    ram_static,
                },
                stack,
            )
            .map_err(|e| format!("错误：{} 的资源报告失败：{e}", elf_path.display()))?
        }
        // 还没有链接产物（本机没有 ELF 链接器，或链接失败）：退回"按目标文件汇总"，
        // 并在摘要里标明这是**上界**（`report.summary` 之外由调用方补一句）。
        _ => {
            let mut objs: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
                .map_err(|e| format!("错误：读取 {} 失败：{e}", dir.display()))?
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("o"))
                .collect();
            objs.sort();
            if objs.is_empty() {
                return Err(format!(
                    "error[E8001]: {} 里既没有链接产物、也没有目标文件，无法给出资源报告\
                     （可加 `--rebuild` 重建）",
                    dir.display()
                ));
            }
            let mut parsed = Vec::new();
            for obj in &objs {
                let bytes = std::fs::read(obj)
                    .map_err(|e| format!("错误：读取 {} 失败：{e}", obj.display()))?;
                parsed.push(
                    zl_link::parse_elf(&bytes)
                        .map_err(|e| format!("错误：解析 {} 失败：{e}", obj.display()))?,
                );
            }
            zl_link::report(&parsed, stack)
        }
    };

    // 校验：启动与入口符号必须在符号表里。
    // Arm 与 RISC-V 的"启动契约"不同（Arm 有内存向量表；RISC-V 是 `mtvec` + 通用 trap
    // 入口），所以这一处必须按架构问，不能只认 Arm 那一套。
    //
    // **Arm 那条查的是 `.isr_vector` 段，不是 `__Vectors` 符号**：符号在链接产物里是
    // LOCAL（读 `app.elf` 的符号表时名字是 `__Vectors`，但 `--gc-sections` 与 lld 的
    // 局部符号处理会让它时有时无），而"非空的 `.isr_vector` 段在不在"才是这件事的
    // 本质 —— 没有它，上电第一条指令就取不到栈顶。段这一条对两类输入都成立
    // （目标文件里 `.isr_vector` 也在），所以它同时覆盖"链接前"与"链接后"两种口径。
    //
    // **vendor 了 esp-idf 时启动契约换人**：入口是 IDF 的 `call_start_cpu0`（在归档里，
    // 不在我们的目标文件里），trap 入口是 IDF 的 `_vector_table`/`_interrupt_handler`
    // （`vendor/idf/src/vectors.S`）。我们能查的只有 `zl_main` 与 `app_main`
    // （前者是 cgen 生成的入口，后者是 `zl_esp_app.c` 里那层薄包装）。
    let want: &[&str] = match arch {
        zl_rt::BareArch::Arm => &["Reset_Handler", "zl_main"],
        zl_rt::BareArch::RiscV if idf_startup => &["zl_main", "app_main"],
        zl_rt::BareArch::RiscV => &[
            "Reset_Handler",
            "zl_main",
            "zl_trap_entry",
            "zl_chip_trap_handler",
        ],
    };
    for want in want {
        if !report.symbols.contains_key(*want) {
            return Err(format!(
                "error[E8001]: 目标文件里缺少符号 `{want}`（启动文件或生成代码不完整；\
                 架构：{}）",
                arch.name()
            ));
        }
    }
    if arch == zl_rt::BareArch::Arm {
        let vectors = report
            .sections
            .iter()
            .find(|s| s.name == ".isr_vector")
            .map(|s| s.size)
            .unwrap_or(0);
        if vectors == 0 {
            return Err(
                "error[E8001]: 产物里没有非空的 `.isr_vector` 段（Arm 的向量表必须落在 \
                 Flash 起始：首字是初始栈顶、次字是复位入口）"
                    .to_string(),
            );
        }
    }

    // 目标行必须报**实际用的**指令集：以前这里写死了 `thumbv7m-none-eabi`，
    // 于是 `--target zhul/cortex-m4f` 的构建会打印「目标：thumbv7m-none-eabi」——
    // 编译是对的，报告却是错的（用户靠这行确认自己构建了什么）。指令集事实只有一个来源：
    // `o.isa`（`--target` 解析出来的目标包）。
    let isa_line = match isa {
        // 非 Arm 核没有 `-mcpu`：那一位改报 `-march`（`cpu` 字段对它们本就为空）
        Some(isa) if isa.arch.is_some() => format!(
            "{}（{}，{}，非 Arm 核）",
            isa.triple,
            isa.name,
            isa.arch.as_deref().unwrap_or("")
        ),
        Some(isa) => format!("{}（{}，{}）", isa.triple, isa.name, isa.cpu),
        None => "thumbv7m-none-eabi（默认真机档）".to_string(),
    };
    println!(
        "目标：{isa_line}（芯片：{}）",
        chip_name.unwrap_or("未声明芯片包（按默认 STM32F103C8T6 的内存布局）")
    );
    // 入口可达性：回答"这份固件实际会执行什么"（《实际使用问题记录》U1/U3）。
    // 必须在链接之前算 —— `--gc-sections` 之后未被引用的符号已经回收，事后扫 ELF 查不出来。
    emit_entry_reachability(program, entry_roots);
    println!(
        "  栈上界口径：语言层调用链最长帧路径 + 每帧 16 B 余量 + 中断嵌套预留 128 B（不含运行时 C 函数自身的帧）"
    );
    // **资源数字的优先级**（两处只打一处，别打两遍）：
    // · 已经有链接产物（本次是新链的，或缓存命中复用上一次的）⇒ 打 `app.elf` + `app.bin`
    //   上那一组 —— 那才是"能烧进 Flash 的字节数"；
    // · 没有链接产物（本机缺 ELF 链接器）⇒ 退回"按目标文件段大小之和"，并在摘要里
    //   标明这是**上界**（`--gc-sections` 之后实际会更小）。
    // 缓存命中那条路也会走到这里（`bare_report` 是两处唯一的报告出口），所以
    // "命中时也要有一份报告"这条既有要求不会因为口径改了就丢。
    let mut report = report;
    let linked = dir.join("app.elf").is_file() && dir.join("app.bin").is_file();
    if linked {
        if let Some(real) = print_image_report(dir, stack, &map) {
            report = real;
        }
    } else {
        println!("{}", report.summary(&map));
        println!("  （以上按目标文件汇总：本机没有链接产物，`--gc-sections` 之后实际会更小）");
        for s in &report.sections {
            let kind = if s.flash && s.ram {
                "Flash+RAM"
            } else if s.flash {
                "Flash"
            } else {
                "RAM"
            };
            println!("  {:<14} {:>6} B  {}", s.name, s.size, kind);
        }
    }
    // **容量判定**（口径见 `check_linked_capacity` 的表）：
    // · 已有链接产物 ⇒ 按**链接产物**判（那是能烧的字节数，硬错误）；
    // · 没有产物、**没有链接器** ⇒ 按目标文件汇总的**上界**判（硬错误，不会漏报）；
    // · 没有产物、**有链接器** ⇒ 上界超了**只是提示**，真正的判定在链接之后。
    //   以前这里一律按上界拒绝，于是 CH32V003 上「目标文件和 16717 B、真实镜像 10348 B」
    //   的工程被误挡（E9120），而它其实能烧。现在若真实镜像也放不下，**链接器会报
    //   region overflow，我们把它翻成 E9120**（见下面 `link()` 的失败分支）—— 码不变，
    //   只是判定对象从上界换成了真实字节数。
    let capacity = report.check_capacity(&map);
    if !capacity.is_empty() {
        let has_linker = zl_link::find_linker_for(arch).is_some();
        if !has_linker || linked {
            print!("{}", zl_diag::render_text(&capacity, &SourceMap::new()));
            return Err("error[E8001]: 资源超出芯片容量".to_string());
        }
        println!(
            "  注意：按目标文件汇总的上界已超容量（`--gc-sections` 会回收一部分）；本机有 ELF 链接器 ⇒ 先链接，按**真实字节数**判定"
        );
    }
    Ok(())
}

/// **链接产物定稿后的资源数字**（覆盖链接前那份"按目标文件汇总"的上界）。
///
/// 为什么非要有这一步：`--gc-sections` 会把没被引用的段丢掉，所以"目标文件段大小之和"
/// 只是**上界** —— 实测 `record-point` 的 M3 release：目标文件和 3078 B，`app.bin` 只有
/// **520 B**。报告打的是交付物，就该是 520。
/// （这也顺手满足了"构建缓存命中时也要能重印报告"：产物在，`.o` 可能已经被清掉。）
///
/// 打印格式与 [`bare_report`] 完全一致（同样的行数、同样的字段），只是把数字换成
/// 链接产物上的那一组 —— 于是既有断言（解析 `Flash N/…. B`）不用改。
fn print_image_report(
    dir: &std::path::Path,
    stack: u32,
    map: &zl_rt::MemoryMap,
) -> Option<zl_link::Report> {
    let (elf, bin_len) = match (
        std::fs::read(dir.join("app.elf")),
        std::fs::metadata(dir.join("app.bin")),
    ) {
        (Ok(elf), Ok(bin)) => (elf, bin.len() as u32),
        _ => return None,
    };
    let Ok(o) = zl_link::parse_elf(&elf) else {
        return None;
    };
    let ram_static = o
        .sections
        .iter()
        .filter(|s| {
            s.is_alloc()
                && (s.name.starts_with(".data") || s.name.starts_with(".bss") || s.name == "COMMON")
        })
        .map(|s| s.size)
        .sum();
    let Ok(report) = zl_link::report_from_elf(
        &elf,
        zl_link::ImageFacts {
            flash: bin_len,
            ram_static,
        },
        stack,
    ) else {
        return None;
    };
    // 与 bare_report 同一顺序、同一格式：先摘要、再"栈上界口径"、再逐段明细
    println!("镜像：{}", report.summary(map));
    for s in &report.sections {
        let kind = if s.flash && s.ram {
            "Flash+RAM"
        } else if s.flash {
            "Flash"
        } else {
            "RAM"
        };
        println!("  {:<14} {:>6} B  {}", s.name, s.size, kind);
    }
    Some(report)
}

/// **链接产物定稿后的容量门禁**：按 `app.bin` 的字节数与 ELF 的 `.data`/`.bss` 判定。
///
/// 为什么要在链接**之后**再判一次：链接前那一刻还没有产物，只有"目标文件段大小之和"
/// —— 那只是**上界**（`--gc-sections` 会把没被引用的函数整个丢掉）。按上界拒绝会把
/// 真实能烧的固件挡在门外：CH32V003（2 KB SRAM / 16 KB Flash）上带两个驱动包的工程，
/// 目标文件和是 **16717 B**，而链接产物只有 **10382 B**。所以：
///
/// | 情形 | 判定对象 |
/// | --- | --- |
/// | 本机有 ELF 链接器 | **链接产物**（`app.bin` 字节数 + ELF 的 `.data`/`.bss`）—— 可烧的那个数 |
/// | 没有链接器 | 目标文件汇总的**上界**（此时只能这样，报告里会标明"上界"） |
///
/// 两种口径都**不会漏报**：真实镜像超了照样报 `E9120`（只是从"链接前"推迟到"链接后"）。
fn check_linked_capacity(
    dir: &std::path::Path,
    stack: u32,
    map: &zl_rt::MemoryMap,
) -> Result<(), String> {
    let (elf, bin_len) = match (
        std::fs::read(dir.join("app.elf")),
        std::fs::metadata(dir.join("app.bin")),
    ) {
        (Ok(elf), Ok(bin)) => (elf, bin.len() as u32),
        // 没有产物：链接前那条已经按上界判过，这里不重复（也不假装判过）
        _ => return Ok(()),
    };
    let o = zl_link::parse_elf(&elf)
        .map_err(|e| format!("错误：{} 不是可解析的 ELF：{e}", dir.display()))?;
    let ram_static = o
        .sections
        .iter()
        .filter(|s| {
            s.is_alloc()
                && (s.name.starts_with(".data") || s.name.starts_with(".bss") || s.name == "COMMON")
        })
        .map(|s| s.size)
        .sum();
    let report = zl_link::report_from_elf(
        &elf,
        zl_link::ImageFacts {
            flash: bin_len,
            ram_static,
        },
        stack,
    )
    .map_err(|e| format!("错误：{} 的资源报告失败：{e}", dir.display()))?;
    let capacity = report.check_capacity(map);
    if capacity.is_empty() {
        return Ok(());
    }
    print!("{}", zl_diag::render_text(&capacity, &SourceMap::new()));
    Err("error[E8001]: 资源超出芯片容量".to_string())
}

/// 这个芯片包**自己接管时钟初始化**吗（`ZL_CHIP_OWNS_CLOCK` / `zl_chip_clock_init`）？
///
/// 判据是**源码事实**：芯片包的 `registers.c` 里定义了 `void zl_clock_init`（Arm）——
/// 这时板级 `[clock]` 的 PREDV0 与分数倍频才有消费者（芯片包自己按手册配时钟树）。
///
/// 为什么不用 `drivers.h` 里的 `ZL_CHIP_OWNS_CLOCK` 宏：那个宏只在 C 编译单元里可见，
/// 而这处判断发生在生成 C 之前，读不到预处理结果。读源码与运行时的那条判据是同一件事
/// （`finish_bare_build` 里按 `.text.zl_clock_init` 问"这段代码真的编出来了吗"）。
fn chip_owns_clock(chip: Option<&zl_pkg::Chip>) -> bool {
    chip.and_then(|c| std::fs::read_to_string(c.dir.join("registers.c")).ok())
        .is_some_and(|text| text.contains("void zl_clock_init"))
}

/// 从指令集包判定**架构**（真机档的启动文件、链接脚本、链接器机器类型都按它选）。
///
/// 判据是指令集包的 `arch` 字段：非空表示非 Arm 核（RISC-V 等，见 `spec/packages.md` §4.2）。
/// 没有指令集包（`--target` 与芯片包都没给）时按历史默认 = Arm/Cortex-M3。
fn bare_arch_of(isa: Option<&zl_pkg::target::Targeting>) -> zl_rt::BareArch {
    match isa {
        Some(t) if t.arch.is_some() => zl_rt::BareArch::RiscV,
        _ => zl_rt::BareArch::Arm,
    }
}

/// 整数除法策略的**唯一入口**（`E9313` 与"编不编 `zl_rt_softdiv.c`"都问它）。
///
/// 以前这条判定在 `zl build` 里被算了两遍（报错那一处、落盘运行时文件那一处），
/// 两处的输入都是同一套三个事实 —— 那正是"两处各判一次迟早漂移"的形状。
/// 现在两处都只调这个函数：任何输入（目标事实、程序事实、架构有没有软除法）
/// 只有一处组装，判定本身在 `zl_rt::SoftDivPlan::of`。
///
/// `isa == None`（`--target host`，或真机档没给指令集包）按历史默认 `hw_divide = true`：
/// 无目标事实时不做"没有硬件除法"的推断（推断错了会误报 `E9313`）。
///
/// "有没有软除法可用"由**两个事实**合成，缺一不可：
/// ① 架构的运行时里有没有那套符号名（[`zl_rt::RuntimeFiles::soft_div_available`]）；
/// ② 指令集包有没有声明 `soft_div = false`（`spec/packages.md` §4.2 ——
/// 例如 `zhul/rv32i`：不带 M 扩展的基线核，包明确不带软除法实现）。
fn soft_div_plan_for(
    isa: Option<&zl_pkg::target::Targeting>,
    uses: zl_rt::UsesDiv,
) -> zl_rt::SoftDivPlan {
    let arch = bare_arch_of(isa);
    let soft_div_available =
        isa.map(|t| t.soft_div).unwrap_or(true) && zl_rt::RuntimeFiles::soft_div_available(arch);
    zl_rt::SoftDivPlan::of(
        isa.map(|t| t.hw_divide).unwrap_or(true),
        uses,
        soft_div_available,
    )
}

/// 目标 + 程序事实 ⇒ `UsesDiv`（宽度也是事实：64 位除法与 32 位除法在裸机上的可用性不同）。
fn uses_div_of(program: &zl_mir::Program) -> zl_rt::UsesDiv {
    zl_rt::UsesDiv::of(program.uses_int_div(), program.uses_int_div64())
}

/// 芯片包里 vendor 的 esp-idf 组件清单（`vendor/idf/idf.toml`）——**构建输入**。
///
/// 为什么是单独一份清单，而不是塞进 `zl.toml` / `chip.toml`：
/// 那两个文件各有自己的校验规则（`zl pkg check` 的 E9140 系列、`zl svd` 的"手写键保留"），
/// 把第三方组件的链接参数写进去会把"这个包是什么"和"这份 vendor 怎么链"混成一件事。
/// 这份清单只说一件事：**把哪些归档、哪些源文件、按哪份脚本链进产出的固件**。
///
/// 触发方式：芯片包目录下存在 `vendor/idf/idf.toml`。存在即接管，不存在即零改动
/// （其它每颗芯片的构建路径逐字不变）。
#[derive(Debug, Clone, Default)]
struct IdfVendor {
    /// `vendor/idf/` 的绝对路径。
    dir: std::path::PathBuf,
    /// 链接脚本（相对 `dir`；是 `tools/gen-idf-app-ld.py` 拼出来的那一份）。
    script: String,
    /// 入口符号（链接脚本里的 `ENTRY(...)`；这里只用来**核对**产物入口真的落在 IRAM）。
    entry: String,
    /// 强制包含的头（`-include`，相对 `dir`）——`sdkconfig.h` 就是它。
    force_include: Option<String>,
    /// `-I` 搜索目录（相对 `dir/include`）。
    include_dirs: Vec<String>,
    /// 由**我们的编译器**编的源文件（相对 `dir`）。
    sources: Vec<String>,
    /// 归档文件名（相对 `dir/lib`），按链接顺序。
    libs: Vec<String>,
    /// **接管条件**（`trigger = ["Wifi", "Net", …]`，缺省空 = `always`）。
    ///
    /// 空 / `["always"]`：芯片包目录下有 `vendor/idf/idf.toml` 就接管（ESP32-C3 的老行为）。
    /// 否则：只有**程序声明了这里列出的任何一个外设族**时才接管。为什么需要这一档：
    /// ESP32-C6 的芯片包同时有两条路 —— 裸机（走 ROM，`examples/blink-c6` 在用）与
    /// IDF（走 esp_wifi/lwIP/BT，这三件事只能走这条）。若 C6 也"存在即接管"，`blink-c6`
    /// 的产物会因为链接脚本/启动入口换人而**逐字节改变**；于是把 C6 的接管条件写成
    /// 程序事实（用了哪个射频才接管），不用的程序一个字节都不变。
    ///
    /// 旧的单值写法 `trigger = "wifi"` 仍然认（等价于 `["Wifi", "Net"]`）：那是 C6 这
    /// 一轮之前唯一的档位，别把别人的清单读坏。
    trigger: Vec<String>,
    /// 只有程序声明了 `Bluetooth` 时才追加到 `libs` 的**额外**归档（`libs_bt`）。
    ///
    /// 为什么不直接写进 `libs`：`libs` 是 WiFi 那条链的基线，往里面加会把
    /// `examples/wifi-ap-c6` 的链接输入改掉（本轮硬约束是**产物逐字节不变**）。
    /// 分成"基线 + 按外设追加"之后，WiFi 程序的归档列表一个字节都没动。
    libs_bt: Vec<String>,
    /// 只有程序声明了 `Ieee802154` 时才追加到 `libs` 的额外归档（`libs_ieee802154`）。
    libs_ieee802154: Vec<String>,
    /// 只有程序声明了 `Zigbee` 时才追加到 `libs` 的额外归档（`libs_zigbee`）。
    ///
    /// 与 `libs_bt` / `libs_ieee802154` 同一条规矩：**不写进基线 `libs`** ——
    /// ZBOSS 那三份归档（1.0 MB + 5.9 MB + 108 KB）一旦进了基线，`examples/wifi-ap-c6`
    /// 的链接输入就变了（本轮的硬约束是**现有产物逐字节不变**）。
    libs_zigbee: Vec<String>,
    /// 只有程序声明了 `Thread` 时才追加到 `libs` 的额外归档（`libs_openthread`）。
    ///
    /// 同一条规矩：`libopenthread.a` 是 7.3 MB 的协议栈归档（真正进镜像的只有被引用到的
    /// 那些成员，但"链接输入变了"这件事本身就足以改掉别的程序的产物）。它的两份射频依赖
    /// （`libieee802154.a` / `libbtbb.a`）也在这个键里 —— 与 `libs_zigbee` 里那两份是
    /// 同一组文件，`feature_sets` 的逐条去重保证它们只出现一次。
    libs_openthread: Vec<String>,
}

impl IdfVendor {
    /// 归档的绝对路径（按清单顺序）。
    fn lib_paths(&self) -> Vec<String> {
        self.libs
            .iter()
            .map(|l| self.dir.join("lib").join(l).display().to_string())
            .collect()
    }

    /// 源文件的绝对路径。
    fn source_paths(&self) -> Vec<std::path::PathBuf> {
        self.sources.iter().map(|s| self.dir.join(s)).collect()
    }

    /// `-I` 的绝对路径（`<dir>/include/<条目>`）。
    fn include_paths(&self) -> Vec<String> {
        self.include_dirs
            .iter()
            .map(|d| self.dir.join("include").join(d).display().to_string())
            .collect()
    }

    /// 强制包含头文件的绝对路径。
    fn force_include_path(&self) -> Option<String> {
        self.force_include
            .as_ref()
            .map(|f| self.dir.join(f).display().to_string())
    }
}

/// 读芯片包里的 `vendor/idf/idf.toml`；没有就返回 `None`（构建路径零改动）。
///
/// 解析器是**手写的**：只认 `key = "字符串"` 与 `key = ["a", "b"]` 两种形状
/// （这份清单只有这两种）。仓库里没有 toml 依赖，为一个只有七个键的文件引入一个 crate
/// 不划算。
fn read_idf_vendor(
    chip_dir: Option<&std::path::Path>,
    program: Option<&zl_mir::Program>,
) -> Option<IdfVendor> {
    let dir = chip_dir?.join("vendor/idf");
    let manifest = dir.join("idf.toml");
    if !manifest.is_file() {
        return None;
    }
    let text = std::fs::read_to_string(&manifest).unwrap_or_default();
    let mut v = IdfVendor {
        dir: dir.clone(),
        ..IdfVendor::default()
    };
    // 先去注释、再把**跨行数组**接成一条（`libs = [\n "a",\n "b",\n]` 必须能读）。
    // 手写解析器的唯一理由：这份清单只有七个键、两种形状，为此引入 toml 依赖不划算。
    let mut logical: Vec<String> = Vec::new();
    let mut pending: Option<String> = None;
    for raw in text.lines() {
        let line = match raw.find('#') {
            Some(i) => &raw[..i],
            None => raw,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut cur = match pending.take() {
            Some(p) => p + " " + line,
            None => line.to_string(),
        };
        // 方括号没闭合就继续吃下一行
        let open = cur.matches('[').count();
        let close = cur.matches(']').count();
        if open > close {
            pending = Some(cur);
            continue;
        }
        cur.push('\0');
        logical.push(std::mem::take(&mut cur));
    }
    if let Some(p) = pending {
        logical.push(p);
    }
    for line in logical {
        let line = line.trim_end_matches('\0');
        if line.starts_with('[') {
            continue;
        }
        let Some((k, raw)) = line.split_once('=') else {
            continue;
        };
        let (k, raw) = (k.trim(), raw.trim());
        let strings: Vec<String> =
            if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                inner
                    .split(',')
                    .map(|s| s.trim().trim_matches('"').to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            } else {
                vec![raw.trim_matches('"').to_string()]
            };
        if strings.is_empty() {
            continue;
        }
        match k {
            "script" => v.script = strings[0].clone(),
            "entry" => v.entry = strings[0].clone(),
            "force_include" => v.force_include = Some(strings[0].clone()),
            "include_dirs" => v.include_dirs = strings,
            "include_dirs_file" => {
                // 一行一个目录（esp-idf 的 `-iwithprefixbefore` 列表很长，逐条写进 toml 不可读）
                if let Ok(list) = std::fs::read_to_string(dir.join(&strings[0])) {
                    v.include_dirs = list
                        .lines()
                        .map(|l| l.trim().to_string())
                        .filter(|l| !l.is_empty())
                        .collect();
                }
            }
            "sources" => v.sources = strings,
            "libs" => v.libs = strings,
            "libs_bt" => v.libs_bt = strings,
            "libs_ieee802154" => v.libs_ieee802154 = strings,
            "libs_zigbee" => v.libs_zigbee = strings,
            "libs_openthread" => v.libs_openthread = strings,
            "trigger" => v.trigger = strings,
            _ => {}
        }
    }
    if v.script.is_empty() || v.libs.is_empty() || v.sources.is_empty() {
        eprintln!(
            "error[E8004]: `{}` 不完整（script / sources / libs 三者都必填）",
            manifest.display()
        );
        return None;
    }
    // 接管判定 + **按外设追加归档**。
    //
    // 程序事实取自 `program.periphs` 的族名（`p.kind` 的第一段：`Gpio.Output` ⇒ `Gpio`）。
    // 调用方拿不到程序时（`None`，例如只按 ELF 装配引导链的路径）**不接管**：
    // 宁可退到旧行为，也不在没有程序事实时猜。
    let heads: Vec<&str> = program
        .map(|p| {
            p.periphs
                .iter()
                .filter_map(|p| p.kind.split('.').next())
                .collect()
        })
        .unwrap_or_default();
    let uses = |family: &str| heads.contains(&family);
    // 空 / `always` ⇒ 老行为（存在即接管，ESP32-C3）；`wifi` 是旧单值写法的别名。
    let always = v.trigger.is_empty() || v.trigger.iter().any(|t| t == "always");
    if !always {
        let hit = v.trigger.iter().any(|t| match t.as_str() {
            "wifi" => uses("Wifi") || uses("Net"),
            family => uses(family),
        });
        if !hit {
            return None;
        }
    }
    // 额外归档：程序声明了哪个**射频**，就把哪一套加进来（WiFi 是基线，见 `idf.toml`）。
    // 逐条去重：`libbtbb.a` 同时出现在 `libs_bt` 与 `libs_ieee802154` 里（两套都要基带），
    // 同一个归档在链接行上出现两次不是错误，但没有理由让它出现两次。
    let feature_sets = [
        ("Bluetooth", &v.libs_bt),
        ("Ieee802154", &v.libs_ieee802154),
        ("Zigbee", &v.libs_zigbee),
        // Thread 与 Zigbee 是**两条独立的协议栈链**（都跑在同一份 802.15.4 底座上）：
        // 一个程序可以只声明其中一族；两族都声明时归档会合并去重（`libieee802154.a` /
        // `libbtbb.a` 在两边都列着）。
        ("Thread", &v.libs_openthread),
    ];
    for (family, extra) in feature_sets {
        if !uses(family) {
            continue;
        }
        for l in extra.iter() {
            if !v.libs.contains(l) {
                v.libs.push(l.clone());
            }
        }
    }
    Some(v)
}

/// `--boot-chain` 的请求（引导链装配需要的外部输入）。
///
/// **打包成一个结构体**：`finish_bare_build` 的参数本来就多，再加三个散参数只会更难读；
/// 而且这三个值**只在这里**有意义（别的路径不许顺手读）。
#[derive(Debug, Clone, Default)]
struct BootChainRequest {
    /// 要不要产出合并镜像（`--boot-chain`）。
    enabled: bool,
    /// `--bootloader <路径>`：显式指定的二级引导产物。
    bootloader: Option<String>,
    /// 工程清单（用来读板级包的 `[flash] len` —— app 分区的大小）。
    manifest: Option<std::path::PathBuf>,
    /// `--partitions <csv>`：自定义分区表（不给就用芯片包 `[boot.idf.partition.*]`）。
    partitions: Option<String>,
}

#[allow(clippy::too_many_arguments)] // 收尾参数本来就多；再包一层结构体只会更难读
fn finish_bare_build(
    dir: &std::path::Path,
    exe: &std::path::Path,
    cc: &str,
    program: &zl_mir::Program,
    chip_dir: Option<&std::path::Path>,
    clock: Option<(u32, u32, u32, u32, u32)>,
    release: bool,
    isa: Option<zl_pkg::target::Targeting>,
    mem: zl_rt::MemoryMap,
    chip_name: Option<&str>,
    image_esp: Option<&zl_pkg::ChipImageEsp>,
    boot: &zl_pkg::BootCfg,
    boot_rp: Option<&zl_pkg::ChipBootRp>,
    entry_cfg: Option<&zl_pkg::ChipEntry>,
    chain: &BootChainRequest,
    // WiFi 凭据的 `-D`（来自 `ZL_WIFI_SSID` / `ZL_WIFI_PASS`；空 = 未注入）。
    wifi_defs: &[String],
    cache: (&std::path::Path, &str),
) -> ExitCode {
    // 架构决定**三件事**：用哪份启动文件、生成哪份链接脚本、链接器用什么机器类型。
    // 以前这三处都是 Arm 专属（启动文件名写死、链接脚本带 `.isr_vector`、机器类型 armelf）。
    let arch = bare_arch_of(isa.as_ref());
    // **芯片包的"节拍必须要有板级 [clock]"要在构建期点名**（而不是编出一个猜的重装值、
    // 上板跑出错节拍）。芯片包在 `drivers.h` 里声明 `ZL_CHIP_REQUIRES_BOARD_CLOCK`。
    // 例：CH32V003 的系统时基（STK）计数时钟就是 HCLK，没有 `[clock]` 无从算重装值。
    if clock.is_none() {
        let requires = chip_dir
            .and_then(|cd| std::fs::read_to_string(cd.join("drivers.h")).ok())
            .is_some_and(|t| t.contains("ZL_CHIP_REQUIRES_BOARD_CLOCK"));
        if requires {
            print!(
                "{}",
                zl_diag::render_text(
                    &[Diagnostic::new("E9104").arg(
                        "detail",
                        format!(
                            "芯片包 `{}` 的节拍要靠板级 `[clock]` 算重装值，而当前工程没有任何包声明它；\
                             加一个板级包（`[clock] hse_hz = … / sysclk_hz = …`）并在应用里 `import` 它",
                            chip_name.unwrap_or("<未知芯片包>")
                        )
                    )],
                    &SourceMap::new()
                )
            );
            return ExitCode::from(3);
        }
    }
    // 链接脚本**按芯片内存 + 架构生成**（不再有写死的 STM32F103 脚本）。
    // 写进构建目录，链接时用它 —— 换一颗芯片就是换一份脚本。
    let ld_path = dir.join("linker.ld");
    // 链接脚本还要按**镜像种类**多一个输入：ESP 的应用镜像格式要求"两个 flash 段不能同页"，
    // 所以 `.data` 的装载镜像要单独占一页（见 zl_rt::linker_script_page_aligned 的说明）。
    // 页大小来自芯片包的 `[image.esp_app] mmu_page_align` —— 不再写死 64 KB。
    let page_align = image_esp.map(|cfg| cfg.mmu_page_align).unwrap_or(0);
    // 引导契约（芯片包的 `[chip.boot]` + `[boot.rp]`）：头部要不要给二级引导留槽位、
    // 要不要 IMAGE_DEF 段。没声明就是 `Direct` —— 生成的脚本与以前逐字相同。
    let boot_plan = match boot_plan_of(boot, boot_rp) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error[E8001]: {e}");
            return ExitCode::from(3);
        }
    };
    // **芯片包里 vendor 了 esp-idf 组件时，链接脚本改用 esp-idf 自己那一份**：
    // 那些组件（FreeRTOS / lwIP / esp_wifi / 闭源射频 blob）的段名与段放置是按 IDF 的
    // `sections.ld` 编出来的（`.flash.text` / `.iram0.text` / `.dram0.data` / `.rtc.text` …），
    // 用我们那份"三个段"的通用脚本装不下它们。这一份是 `tools/gen-idf-app-ld.py` 由
    // esp-idf v5.1.4 的片段拼出来的（拼法见那个脚本的模块注释），逐字节可复核。
    let idf = read_idf_vendor(chip_dir, Some(program));
    let ld_text = match &idf {
        Some(v) => {
            let script = v.dir.join(&v.script);
            match std::fs::read_to_string(&script) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!(
                        "error[E8004]: 读 IDF 链接脚本 {} 失败：{e}",
                        script.display()
                    );
                    return ExitCode::from(3);
                }
            }
        }
        None => zl_rt::linker_script_full(
            &mem,
            arch,
            page_align,
            boot_plan.reserve,
            boot_plan.rules.image_def.as_deref(),
        ),
    };
    let _ = std::fs::write(&ld_path, &ld_text);
    // 浮点策略：**只有硬浮点目标才允许程序里出现浮点**（spec/packages.md §4.2）。
    // 宁可在这里明确报错，也不要让它到链接期报 `undefined symbol: __aeabi_fcmpgt`。
    if let Some(t) = &isa {
        if program.uses_f32() && !t.has_fpu() {
            print!(
                "{}",
                zl_diag::render_text(
                    &[Diagnostic::new("E9312").arg(
                        "what",
                        format!(
                            "目标是 {}，程序里出现了浮点；换硬浮点目标（如 zhul/cortex-m4f），\
                             或改用整数/定点",
                            t.describe()
                        )
                    )],
                    &SourceMap::new()
                )
            );
            return ExitCode::from(1);
        }
    }
    // 整数除法策略（S19 ③ / S19b / 64 位那条）：目标**既没有硬件除法、又没有可用的软除法
    // 运行时**时，程序里出现 `/` 或 `%` 就在这里**点名**，而不是拖到链接期报
    // `undefined symbol`。与上面浮点那条同层（都是"目标事实 + 程序事实 ⇒ 编译期点名"）。
    // 判定与"编不编软除法"是**同一个函数**（`soft_div_plan_for` ⇒ `SoftDivPlan::of`），
    // 不在这里另写一份条件。
    //
    // 这里的"程序事实"只用于**报错那一档**（`E9313`）。"编不编软除法"由架构有没有
    // 软除法运行时决定，**不看程序用不用 `/`、`%`** —— 除法还会藏在运行时的 C 里
    // （S19b：`ZL_CLOCK_SYSCLK_HZ / hz`），只看程序会漏掉它。
    let softdiv_plan = soft_div_plan_for(isa.as_ref(), uses_div_of(program));
    if let Some(t) = &isa {
        if softdiv_plan.is_unavailable() {
            // 两种成因的**说法必须不同**（不然用户按提示改了还是过不去）：
            // ① 程序里出现 64 位 `/`、`%` ⇒ 缺的是 64 位的库实现（与硬件除法无关）；
            // ② 程序里只有 32 位 `/`、`%` 而目标没有硬件除法 ⇒ 缺的是 32 位软除法。
            let detail = if program.uses_int_div64() {
                format!(
                    "指令集包 `{}` 声明这个核**没有自带软件除法实现**（`soft_div = false`），\
                     而程序里出现了 64 位 `/` 或 `%` —— 64 位除法在任何 Cortex-M / RV32 上\
                     都没有硬件指令，只有 `__aeabi_uldivmod` / `__udivdi3` 这类库调用，\
                     而这份实现（`zl_rt_softdiv.c`）被这个包明确排除了",
                    t.name
                )
            } else {
                format!(
                    "指令集包 `{}` 声明 `hw_divide = false`（{} 没有硬件除法指令），\
                     而本架构的运行时里没有自带软件除法实现（`zl_rt_softdiv.c` 的符号名\
                     与这个核的 libcall 约定对不上）",
                    t.name,
                    if t.arch.is_some() {
                        "该 RISC-V 核"
                    } else {
                        "该 Arm 核"
                    }
                )
            };
            print!(
                "{}",
                zl_diag::render_text(
                    &[Diagnostic::new("E9313")
                        .arg("target", t.describe())
                        .note(detail)
                        .note(
                            "四条路：① 换一个有硬件除法的目标（如 zhul/cortex-m3、\
                             zhul/rv32imc）；② 改用不带 `/`、`%` 的写法（2 的幂用移位 `>>`、\
                             奇偶判断用 `not` 翻转等）；③ 给这个架构接上运行时自带的软除法\
                             （内置的 Arm 与 RISC-V 都已接上，见 spec/packages.md §4.2；\
                             新增架构要同时补 `zl_rt_softdiv.c` 里的符号名）；\
                             ④ 换一个声明了自带软除法的指令集包（`target.toml` 的 `soft_div`）"
                                .to_string(),
                        )],
                    &SourceMap::new()
                )
            );
            return ExitCode::from(1);
        }
    }
    // 运行时文件已落盘（runtime_files_for()）：逐个编译。
    // 启动文件名**按架构**取 —— 以前写死 `startup_stm32f103.c`，于是 RISC-V 目标
    // 会把 Arm 的向量表+Thumb 复位入口编进产物（编得过、上板跑飞）。
    let (startup_name, _) = arch.startup();
    // **要不要把软除法实现编进来**由上面那条判定给（一处决定，不散在编译循环里）：
    // 只有「没有硬件除法 + 程序真的用 `/`/`%` + 该架构有软除法运行时」才多这一份。
    let softdiv_files = softdiv_plan.runtime_files();
    let softdiv_name = "zl_rt_softdiv.c";
    // **vendor 了 esp-idf 时启动文件与软除法都不进构建**：
    //   * 启动文件：入口是 IDF 的 `call_start_cpu0`（它自己设 gp、搬向量表、清 bss），
    //     `startup_riscv.c` 的 `Reset_Handler` 在这条链上没有调用方；
    //   * 软除法：`zl_rt_softdiv.c` 会**强定义** `__udivdi3` 一类符号，而 IDF 的
    //     `esp32c3.rom.libgcc.ld` 把同一批符号定义成 ROM 地址 ⇒ 两处强定义撞车。
    //     ROM 里那份就是 IDF 官方构建用的那一份。
    let mut sources: Vec<&str> = if idf.is_some() {
        vec!["main.c", "zl_rt_bare.c"]
    } else {
        let mut v = vec!["main.c", "zl_rt_bare.c", startup_name];
        if softdiv_files == zl_rt::RuntimeFiles::WithSoftDiv {
            v.push(softdiv_name);
        }
        v
    };
    sources.retain(|s| !s.is_empty());
    let mut objects: Vec<String> = Vec::new();
    // 芯片包的寄存器层（真机档把引脚访问落到寄存器）＋ 芯片包自带的外设 C 文件
    // （`wifi.c` / `bt.c` / `ieee802154.c` 这类"有来源、按芯片实现"的部分；IDF vendor
    // 路径下它们是 WiFi / BLE / 802.15.4 三种射频的 HAL 落点）。
    //
    // **`bt.c` / `ieee802154.c` 按"程序声明的外设族"取舍，不是无条件编**：这两个文件
    // 的构建门是 `#if defined(CONFIG_IDF_TARGET_ESP32C6)`，而那个宏在 **IDF 构建**里为真
    // ⇒ 它们会产出**真的目标代码**；链接器在归档解析阶段就会因为它们的未定义引用多拉
    // IDF 归档成员（`--gc-sections` 只回收段，不会撤销"已经被拉进来的成员"）。
    // 本机实测：只多编这两个文件、别的都不动，`examples/wifi-ap-c6` 的产物就从
    // `d1dc5e7e…` 变成 `0fc5d0f9…`（`.flash.text` 5679 字节不同；`0x40800690` 处由
    // `heap_caps_free` 变成被 `BT_CONTROLLER_INIT_CONFIG_DEFAULT()` 引用的
    // `efuse_hal_chip_revision`）；把这两个文件移走后重建又逐字节回到 `d1dc5e7e…`。
    // 所以这里按程序事实取舍：不用 BLE / 802.15.4 的程序（WiFi、blink）的链接输入与
    // 改动前**完全一致**。
    //
    // 裸机档本来就不受影响：这两个文件的守护宏只有 IDF 构建才有 ⇒ 即便被列进来也是
    // 空翻译单元（`examples/blink-c6` 的产物逐字节不变，本机对拍过）。`wifi.c` 保持
    // 原来的无条件编 —— 那是 WiFi 那条链原有的行为，这一轮不动它。
    let uses_head = |family: &str| {
        program
            .periphs
            .iter()
            .any(|p| p.kind.split('.').next() == Some(family))
    };
    let extra: Vec<std::path::PathBuf> = chip_dir
        .map(|cd| {
            let mut files = vec![cd.join("registers.c"), cd.join("wifi.c")];
            if uses_head("Bluetooth") {
                files.push(cd.join("bt.c"));
            }
            if uses_head("Ieee802154") {
                files.push(cd.join("ieee802154.c"));
            }
            if uses_head("Zigbee") {
                files.push(cd.join("zigbee.c"));
            }
            // Thread（OpenThread）同理：`thread.c` 的构建门也是
            // `#if defined(CONFIG_IDF_TARGET_ESP32C6)`，只有 IDF 构建才有真代码；
            // 但它一旦被编进来，链接输入就多了 `read`/`write`/`close`/`open` 与
            // driver 组件的那一组替身 ⇒ 只有声明了 `Thread` 的程序才编它
            // （否则 WiFi / BLE / 802.15.4 / Zigbee 的产物会变）。
            if uses_head("Thread") {
                files.push(cd.join("thread.c"));
            }
            files
        })
        .into_iter()
        .flatten()
        .filter(|p| p.is_file())
        .collect();
    let mut all_sources: Vec<std::path::PathBuf> =
        sources.iter().map(|s| dir.join(s)).chain(extra).collect();
    // vendor 的 C / 汇编源（由**我们的** clang 编，不是预编译对象）
    if let Some(v) = &idf {
        all_sources.extend(v.source_paths());
    }
    // **删掉上一轮留下的目标文件**：策略变化时源文件集合会变（多/少 `zl_rt_softdiv.c`），
    // 而 `.o` 是按固定的 `xxx.c.o` 命名的 —— 不删的话残留的 `.o` 会被资源报告算进去
    //（报告是遍历构建目录里的 `.o` 出的），于是"产物里有它、源码里没有它"。
    for p in &all_sources {
        if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
            let stale = dir.join(format!("{name}.o"));
            if stale.is_file() {
                let _ = std::fs::remove_file(&stale);
            }
        }
    }
    for path in all_sources {
        let src = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("src.c")
            .to_string();
        if !path.exists() {
            continue;
        }
        let obj = dir.join(format!("{src}.o"));
        let mut c = Command::new(cc);
        // 目标相关参数**全部**来自指令集包（三元组 / -mcpu / -mfpu / -mfloat-abi）。
        // arm-none-eabi-gcc 本身就是交叉编译器，不吃 `--target=`，所以那条只给 clang。
        let flags = isa.as_ref().map(|t| t.cc_flags()).unwrap_or_else(|| {
            vec![
                "--target=thumbv7m-none-eabi".into(),
                "-mcpu=cortex-m3".into(),
            ]
        });
        for f in &flags {
            if f.starts_with("--target=") && cc.contains("none-eabi") {
                continue;
            }
            c.arg(f);
        }
        // 汇编源（`.S`）不吃 `-std=`：clang 会报 `argument unused` 警告。判据是文件名后缀。
        //
        // **方言开关的唯一来源是 C 后端表**（`zl_cgen::CBackend::source_flags`）：
        // 换一个 C 编译器（8051 ⇒ SDCC）时，"`-std=gnu11` 要换成 `--std-c11`、汇编源的口径也不同"
        // 是必改项。这里只问表，不再在编译循环里写字面量 —— 对 clang 的**取值逐字不变**
        // （`["-std=gnu11"]` / `["-x","assembler-with-cpp"]`，见 zl-cgen 的
        // `clang_source_flags_are_byte_identical`）。
        let c_backend =
            zl_cgen::backend::CBackend::for_isa_arch(isa.as_ref().and_then(|t| t.arch.as_deref()));
        for f in c_backend.source_flags(src.ends_with(".S") || src.ends_with(".s")) {
            c.arg(f);
        }
        // 调试打印的运行时代码按"程序用不用 `dbg.*`"取舍（见宿主档那处注释）
        if program.uses_dbg() {
            c.arg("-DZL_HAS_DBG=1");
        }
        // **`%.*s`（`*` 精度）只在程序声明了 `Thread` 时编进 printf 引擎。**
        //
        // 为什么：OpenThread 的日志前缀是 `"%.*s%s: "`（`ot::StringWriter::Append`），
        // 而 `vendor/idf/src/zl_esp_libc.c` 的 printf 引擎原来只认字面宽度/精度 ⇒ 真板上
        // `%.*s` 的精度实参被当成 `%s` 的指针，`MTVAL=0xE` 的 Load access fault
        // （串口原文与反查见 `examples/thread-c6/README.md` §4.1）。
        //
        // 为什么用宏门而不是无条件修：那个文件是**所有** IDF 构建共用的，无条件改会让
        // WiFi / BLE / 802.15.4 / Zigbee 四个镜像的 `.text` 变化（硬约束：逐字节不变）。
        // 这个 `-D` 只加在声明了 `Thread` 的构建上，别的构建的编译命令行与预处理结果
        // 与改动前**完全相同**（本机对拍过四个镜像的 SHA-256）。
        if program
            .periphs
            .iter()
            .any(|p| p.kind.split('.').next() == Some("Thread"))
        {
            c.arg("-DZL_LIBC_STAR_FORMAT=1");
        }
        // UART 丢弃计数（`rx_dropped` / `tx_dropped`）同理：**只在程序真的读它们时**才编
        // （每句柄两个 u16 的静态 RAM + 写/收路径上的自增；不用就一个字节都不占）
        if program.uses_uart_dropped() {
            c.arg("-DZL_HAS_UART_DROPPED=1");
        }
        // 串口**逐字节接收**（`Uart.read()`）：只有"程序真的逐字节读"**且**"芯片包声明了
        // `zl_uart_rx_init_pin`（RX 中断初始化钩子）"时才编运行时的 RX 环
        // （128 B/句柄的静态 RAM + 中断搬字节的代码）。与 `ZL_HAS_UART_DROPPED` /
        // `ZL_HAS_DBG` 同一条取舍：不用 `read()` 的程序**命令行与产物都不变**。
        if program.uses_uart_read()
            && chip_dir
                .map(|d| d.join("drivers.h"))
                .and_then(|f| std::fs::read_to_string(f).ok())
                .is_some_and(|t| t.contains("zl_uart_rx_init_pin"))
        {
            c.arg("-DZL_HAS_UART_RX_RING=1");
        }
        c.arg("-I").arg(dir);
        if let Some(cd) = chip_dir {
            c.arg("-I").arg(cd);
        }
        // vendor 的 esp-idf 头文件搜索路径（照 `esp32c3/flags/includes` 的顺序，
        // 相对 `vendor/idf/include/`）＋ 强制包含 `sdkconfig.h`（IDF 的头文件按它取宏）。
        if let Some(v) = &idf {
            for inc in v.include_paths() {
                c.arg("-I").arg(inc);
            }
            c.arg("-I").arg(v.dir.join("include"));
            // `sdkconfig.h` 就放在 `vendor/idf/` 根下（与 IDF 的 `build/config/` 同一个角色），
            // 所以根目录也要进搜索路径。
            c.arg("-I").arg(&v.dir);
            // **自写的 freestanding 声明头**（`<stdio.h>` / `<sys/queue.h>` / `<sys/reent.h>` …）
            // 必须排在**最后**：esp-idf 自己的 `newlib/platform_include/sys/reent.h` 用的是
            // `#include_next <sys/reent.h>`，它要找的是**后面**那一个 —— 放最前面会自己撞自己。
            c.arg("-I").arg(v.dir.join("include").join("zl-libc"));
            if let Some(h) = v.force_include_path() {
                c.arg("-include").arg(h);
            }
        }
        // WiFi 凭据注入**每个**编译单元（`wifi.c` 的 `zl_wifi_join()` 读它；与时钟宏同一处，
        // 因为 `-D` 是"整个构建的口径"，不该只为某一个源文件加）。
        c.args(wifi_defs);
        // 时钟宏注入**每个**编译单元（运行时据此决定是否生成时钟序列）
        if let Some((hse, sysclk, num, den, latency)) = clock {
            c.arg(format!("-DZL_CLOCK_HSE_HZ={hse}u"));
            c.arg(format!("-DZL_CLOCK_SYSCLK_HZ={sysclk}u"));
            if den == 1 {
                c.arg(format!("-DZL_CLOCK_PLL_MUL={num}u"));
            } else {
                // 分数倍频（如 RP2350 的 ×12.5）：**不写**整数宏（写了就是截断成错的数），
                // 只给分子/分母。能走到这里的前提是芯片包自己接管时钟（见上面的 E9104 校验）。
                c.arg(format!("-DZL_CLOCK_PLL_MUL_NUM={num}u"));
                c.arg(format!("-DZL_CLOCK_PLL_MUL_DEN={den}u"));
            }
            c.arg(format!("-DZL_CLOCK_FLASH_LATENCY={latency}u"));
        }
        // **编译器能力预检**：非 Arm 目标需要带该后端的 clang。缺后端时 clang 只会抛
        // 内部错误（`unable to create target: no available targets…`），那对用户毫无指引。
        if let Some(t) = &isa {
            if let Some(arch) = &t.arch {
                let want = if arch.starts_with("rv64") {
                    "riscv64"
                } else {
                    "riscv32"
                };
                let has = std::process::Command::new(cc)
                    .arg("--print-targets")
                    .output()
                    .map(|o| String::from_utf8_lossy(&o.stdout).contains(want))
                    .unwrap_or(false);
                if !has {
                    eprintln!(
                        "error[E8001]: C 编译器没有 {want} 后端，编不了目标 `{}`：{cc}\n  = note: 非 Arm 目标要用带该后端的 clang（例如 LLVM 官方版 `brew install llvm`），并用 `--cc <clang 路径>` 指定；见 docs/07「非 Arm 目标（RISC-V）需要什么工具链」",
                        t.triple
                    );
                    return ExitCode::from(3);
                }
            }
        }
        // `-mthumb` **只在 Arm 上加**：RISC-V 不认识它（写死会让非 Arm 目标在某天突然炸）
        if isa.as_ref().is_none_or(|t| t.arch.is_none()) {
            c.arg("-mthumb");
        }
        // **软除法那份源码不许让编译器"认出除法"**：`zl_rt_softdiv.c` 里是一段长除法循环，
        // clang 会把这种模式识别成除法、再降级成对 `__udivsi3` 的调用 —— 于是它**自己调自己**
        //（实测：宿主上还撞 libSystem 的同名强符号，被顶掉后断言全绿而没测到本实现）。
        // `-fno-builtin` 关掉这层识别；只给它加（其它单元不受影响，也就不会改变已有行为）。
        if src == softdiv_name {
            c.arg("-fno-builtin");
        }
        let status = c
            .arg("-ffreestanding")
            .args(zl_rt::c_opt_flags(release, true))
            .arg("-fwrapv")
            .arg("-ffunction-sections")
            .arg("-fdata-sections")
            .arg("-Wall")
            .arg("-c")
            .arg(&path)
            .arg("-o")
            .arg(&obj)
            .output();
        match status {
            Ok(out) if out.status.success() => objects.push(obj.display().to_string()),
            Ok(out) => {
                eprint!("{}", String::from_utf8_lossy(&out.stderr));
                eprintln!("错误：编译 {} 失败", path.display());
                return ExitCode::from(3);
            }
            Err(e) => {
                eprintln!("error[E8001]: 无法执行 `{cc}`：{e}");
                return ExitCode::from(3);
            }
        }
    }

    // 校验：声明了板级时钟 → 时钟初始化必须真的编出代码
    // （曾出现"宏只在 main.c 可见、运行时单元看不到 → 函数被条件编译成空"的静默错）
    if let Some((hse, sysclk, num, den, _)) = clock {
        // 报告/报错里统一按 `×n` 或 `×n/d` 打印（分数倍频别被读成整数）
        let pll = if den == 1 {
            format!("×{num}")
        } else {
            format!("×{num}/{den}")
        };
        // **按架构问**：Arm 的序列在运行时里（`.text.zl_clock_init`）；
        // 非 Arm 的时钟树初始化由芯片包提供（运行时只转发），所以看 `zl_chip_clock_init`。
        let (sec_name, sym_name) = match arch {
            zl_rt::BareArch::Arm => (".text.zl_clock_init", "zl_clock_init"),
            zl_rt::BareArch::RiscV => (".text.zl_chip_clock_init", "zl_chip_clock_init"),
        };
        // 先看链接产物（LTO 下目标文件是 LLVM bitcode，`parse_elf` 读不了它 ——
        // 而链接产物才是真正要交付的那个东西，按它判断本来就更有意义）。
        // 链接没成功（例如本机没有链接器）就退回看目标文件。
        let runtime_obj = dir.join("zl_rt_bare.c.o");
        // 芯片包的 `registers.c` 与运行时同处**构建目录**（编译产物名固定为 registers.c.o）——
        // 以前这里拼的是**芯片包源码目录**，那个路径下永远没有 .o，于是"非 Arm 的
        // 时钟实现有没有编出来"从来查不到（Arm 侧碰巧走运行时那份，所以一直没暴露）。
        let chip_obj = chip_dir.is_some().then(|| dir.join("registers.c.o"));
        // 两种产物两种问法，问的都是同一件事：「这段代码真的编出来了吗」。
        // - 目标文件（非 LTO）：有 `-ffunction-sections`，看每函数节；
        // - 链接产物（LTO 下目标文件是 bitcode，只能看它）：每函数节已被合并，
        //   改看符号表里符号的 `st_size`（`noinline` 保证它作为函数活下来）。
        let has_clock = |bytes: &[u8]| {
            let Ok(o) = zl_link::parse_elf(bytes) else {
                return false;
            };
            if o.sections.iter().any(|s| s.name == sec_name && s.size > 32) {
                return true;
            }
            o.symbol_sizes.get(sym_name).is_some_and(|n| *n > 32)
        };
        // 优先看**链接产物**（那是真正要交付的东西），它不在就退回看目标文件
        //（非 Arm 的实现在芯片包那个目标文件里）。
        let ok = std::fs::read(exe)
            .ok()
            .map(|b| has_clock(&b))
            .filter(|ok| *ok)
            .unwrap_or_else(|| {
                std::fs::read(&runtime_obj)
                    .ok()
                    .map(|b| has_clock(&b))
                    .unwrap_or(false)
                    || chip_obj
                        .as_ref()
                        .and_then(|p| std::fs::read(p).ok())
                        .map(|b| has_clock(&b))
                        .unwrap_or(false)
            });
        if !ok {
            // **两种原因要分开说**：Arm 上是"宏没传到某个编译单元"；非 Arm 上是
            // "芯片包没实现 `zl_chip_clock_init`"（板级声明了 [clock]，但运行时只转发给
            // 芯片包）—— 后者说成"检查 ZL_CLOCK_* 宏"会把人指到错的方向去。
            match arch {
                zl_rt::BareArch::RiscV => eprintln!(
                    "error[E8001]: 板级包声明了 [clock]（HSE {hse}Hz → SYSCLK {sysclk}Hz），\
                     但芯片包 `{}` 没有实现 `zl_chip_clock_init`（非 Arm 目标的时钟树由芯片包负责）：\
                     要么在该芯片包里按厂商手册实现它，要么去掉板级 [clock]",
                    chip_name.unwrap_or("<未知芯片包>")
                ),
                zl_rt::BareArch::Arm => eprintln!(
                    "error[E8001]: 时钟初始化没有编入代码（HSE {hse}Hz PLL {pll} → {sysclk}Hz）：\
                     检查编译单元是否都能看到 ZL_CLOCK_* 宏"
                ),
            }
            return ExitCode::from(3);
        }
    }
    // 内存事实来自芯片包（由调用方传入）：向量表校验、容量检查、报告都用它
    let map = mem;
    // `fn main` 是入口：真机档的 `zl_main` 上电调一次（cgen `emit_main_bare`）；
    // vendor 了 esp-idf 时则是 IDF 的 `app_main` → `zl_main` → `zl_fn_main`（见 `zl_esp_app.c`）。
    let entry_roots: Vec<String> = firmware_entry_roots(program);
    if let Err(e) = bare_report(
        dir,
        program,
        mem,
        chip_name,
        isa.as_ref(),
        arch,
        &entry_roots,
        idf.is_some(),
    ) {
        eprintln!("{e}");
        return ExitCode::from(3);
    }
    // 真链接（有链接器时）：产出 .elf + .bin，并校验启动契约
    match zl_link::find_linker_for(arch) {
        Some(linker) => {
            let ld = ld_path.clone();
            let cpu = isa
                .as_ref()
                .map(|t| t.cpu.clone())
                .unwrap_or_else(|| "cortex-m3".to_string());
            // vendor 的归档 + 两条只对这条链成立的链接器开关：
            //   * `--start-group/--end-group`：组件归档之间是**互相引用**的（esp_wifi ↔
            //     net80211 ↔ pp ↔ freertos …），不包成一组的话链接顺序会变成一个谜；
            //   * `--no-relax`：`libriscv.a(vectors.S.obj)` 的异常向量表里是 `j` 指令，
            //     RISC-V 的 linker relaxation 会把它们改写成长跳序列，而这个向量表**不
            //     允许**被改写（每个表项固定 4 字节，`mtvec` 按索引跳）。IDF 官方用 GNU ld
            //     能过是 ld 的行为差异；rust-lld 必须显式关掉。
            let archives = idf.as_ref().map(|v| v.lib_paths()).unwrap_or_default();
            match zl_link::link_with_archives(
                &linker,
                &objects,
                &archives,
                &ld,
                exe,
                &exe.with_extension("bin"),
                &map,
                &cpu,
                arch,
                zl_link::LinkExtras {
                    no_relax: idf.is_some(),
                    group_archives: idf.is_some(),
                },
            ) {
                Ok(msg) => {
                    println!("链接器：{}", linker.name());
                    println!("{msg}");
                    // **容量门禁按真实字节数**（链接前那一步只报了上界，没有拒绝）：
                    // 超了就在这里报 E9120，并**删掉刚产出的产物** —— 不留"能烧但超容量"的
                    // 镜像，也不写缓存键（否则下一次会被当成成功命中）。
                    //
                    // **vendor 了 esp-idf 时这条门禁换人做**：IDF 的段名（`.flash.text` /
                    // `.dram0.data` / `.iram0.bss` …）不匹配 `check_linked_capacity` 的口径
                    // （它按 `.text`/`.data`/`.bss` 前缀算），拿它算会得出"占用 0 字节"这种
                    // 假绿。替代它的两道真门禁是：① IDF 自己的 `sections.ld` 末尾
                    // `ASSERT(((_bss_end - ORIGIN(dram0_0_seg)) <= LENGTH(dram0_0_seg)))`
                    // （链接期就炸）；② `--boot-chain` 装配时按 app 分区大小核镜像长度
                    // （`verify_merged`，超了报 E9304）。
                    if idf.is_none()
                        && let Err(e) = check_linked_capacity(dir, stack_of(program), &map)
                    {
                        for ext in ["elf", "bin", "hex", "sym", "map"] {
                            let _ = std::fs::remove_file(exe.with_extension(ext));
                        }
                        eprintln!("{e}");
                        return ExitCode::from(3);
                    }
                    let _ = std::fs::write(cache.0, cache.1); // 构建成功 → 记下缓存键
                    // 启动契约校验：**按架构**
                    match std::fs::read(exe) {
                        Ok(elf) => {
                            let bad = match arch {
                                // Arm：首字 = 初始栈顶（RAM 末尾），次字 = 复位入口（Thumb 位 1）
                                zl_rt::BareArch::Arm => {
                                    if let Some((addr, data)) =
                                        zl_link::section_of(&elf, ".isr_vector")
                                    {
                                        let sp = u32::from_le_bytes([
                                            data[0], data[1], data[2], data[3],
                                        ]);
                                        let reset = u32::from_le_bytes([
                                            data[4], data[5], data[6], data[7],
                                        ]);
                                        let expect_sp = map.ram_origin + map.ram_len;
                                        println!(
                                            "向量表：@0x{addr:08X} SP=0x{sp:08X} Reset=0x{reset:08X}"
                                        );
                                        if sp != expect_sp {
                                            Some(format!(
                                                "error[E8001]: 初始栈顶 0x{sp:08X} 不等于 RAM 末尾 0x{expect_sp:08X}"
                                            ))
                                        } else if reset & 1 == 0 {
                                            Some(format!(
                                                "error[E8001]: 复位入口 0x{reset:08X} 缺少 Thumb 位"
                                            ))
                                        } else {
                                            None
                                        }
                                    } else {
                                        Some(
                                            "error[E8001]: 链接结果里没有 .isr_vector 段"
                                                .to_string(),
                                        )
                                    }
                                }
                                // RISC-V：没有向量表，校验的是「入口在 Flash 内，且 Flash 起始
                                // 就是启动代码（裸镜像的第一条指令 = Reset_Handler）」
                                zl_rt::BareArch::RiscV => {
                                    let entry = zl_link::entry_point(&elf);
                                    let flash_end = map.flash_origin + map.flash_len;
                                    // **有外部二级引导时入口按定义不在 Flash 里**：
                                    // 二级引导先把 Flash 里的 IROM/DROM 段映射好、把 RAM 段搬进
                                    // DRAM/IRAM，再跳到 IRAM 里这个入口。所以这条链的校验是
                                    // **「入口落在 RAM 形态区（IRAM 别名 + DRAM）」**，不是 Flash。
                                    //
                                    // 入口符号与 IRAM 窗口**都由芯片包的 `[entry]` 给**
                                    //（ESP32-C3 是 IDF 的 `call_start_cpu0` + `0x40380000..`）：
                                    // 以前窗口是 `ram_origin + 0x700000` 写死的。
                                    let ram_lo = map.ram_origin;
                                    let ram_hi = map.ram_origin + map.ram_len;
                                    let entry_in_ram = idf.is_some();
                                    let iram = entry_cfg.map(|c| c.iram);
                                    if entry_in_ram && iram.is_none() {
                                        eprintln!(
                                            "error[E8001]: 芯片包 vendor 了外部运行时（入口在 IRAM/DRAM 里），\
                                             但没有 `[entry]` 段 —— 入口符号与 IRAM 窗口是芯片事实，缺一条都不许猜"
                                        );
                                        return ExitCode::from(3);
                                    }
                                    let (iram_lo, iram_hi) =
                                        iram.map(|(o, l)| (o, o + l)).unwrap_or((ram_lo, ram_hi));
                                    println!(
                                        "入口：{}0x{:08X}（RISC-V：栈与 mtvec 由启动代码设置，无内存向量表）",
                                        if entry_in_ram {
                                            entry_cfg
                                                .and_then(|c| {
                                                    (!c.boot_symbol.is_empty())
                                                        .then_some(c.boot_symbol.as_str())
                                                })
                                                .unwrap_or("Reset_Handler")
                                        } else {
                                            "Reset_Handler"
                                        },
                                        entry.unwrap_or(0)
                                    );
                                    let ok = entry.is_some_and(|e| {
                                        if entry_in_ram {
                                            (iram_lo..iram_hi).contains(&e)
                                                || (ram_lo..ram_hi).contains(&e)
                                        } else {
                                            (map.flash_origin..flash_end).contains(&e)
                                        }
                                    });
                                    match entry {
                                        _ if ok => None,
                                        Some(e) if entry_in_ram => Some(format!(
                                            "error[E8001]: 入口 0x{e:08X} 不在 IRAM（0x{iram_lo:08X}..0x{iram_hi:08X}）\
                                             也不在 DRAM（0x{ram_lo:08X}..0x{ram_hi:08X}）内；\
                                             有外部二级引导时入口必须落在 RAM 形态区（符号见芯片包的 `[entry]`）"
                                        )),
                                        Some(e) => Some(format!(
                                            "error[E8001]: 入口 0x{e:08X} 不在 Flash 内（0x{:08X}..0x{flash_end:08X}）",
                                            map.flash_origin
                                        )),
                                        None => {
                                            Some("error[E8001]: 链接产物没有入口地址".to_string())
                                        }
                                    }
                                }
                            };
                            if let Some(msg) = bad {
                                eprintln!("{msg}");
                                return ExitCode::from(3);
                            }
                            // 引导契约：**按芯片包声明的布局**把链接产物变成引导 ROM 认得的
                            // Flash 镜像（RP2040 补二级引导 / RP2350 查 IMAGE_DEF）。
                            // 缺 blob、blob 校验和对不上、IMAGE_DEF 不在前 4 KiB —— 一律点名报错，
                            // **绝不静默产出一个起不来的 .bin**。
                            if boot.layout != zl_pkg::BootLayout::Direct {
                                let bin_path = exe.with_extension("bin");
                                match std::fs::read(&bin_path) {
                                    Err(e) => {
                                        eprintln!(
                                            "错误：读 {} 失败：{e}（引导契约 {} 需要按它补镜像）",
                                            bin_path.display(),
                                            boot.layout.name()
                                        );
                                        return ExitCode::from(3);
                                    }
                                    Ok(mut bin) => {
                                        // 二级引导从**芯片包目录**读（路径是相对包目录写的）
                                        let blob = match (boot_plan.stage2.as_deref(), chip_dir) {
                                            (Some(rel), Some(cd)) => {
                                                match std::fs::read(cd.join(rel)) {
                                                    Ok(b) => Some(b),
                                                    Err(e) => {
                                                        eprintln!(
                                                            "错误：读二级引导 {} 失败：{e}\
                                                         （RP2040 的引导 ROM 只执行 Flash 偏移 0 的这 256 字节，\
                                                         缺它镜像不可启动）",
                                                            cd.join(rel).display()
                                                        );
                                                        return ExitCode::from(3);
                                                    }
                                                }
                                            }
                                            _ => None,
                                        };
                                        if boot.layout == zl_pkg::BootLayout::Rp2040Boot2
                                            && blob.is_none()
                                        {
                                            eprintln!(
                                                "错误：芯片包声明了 layout = \"rp2040-boot2\"，但这次构建\
                                                 拿不到二级引导（芯片包目录里没有 stage2 文件）——\
                                                 缺它烧上去起不来，因此**不产出**这个镜像"
                                            );
                                            return ExitCode::from(3);
                                        }
                                        match zl_rp_boot::fixup_flash_image(
                                            &mut bin,
                                            map.flash_origin,
                                            blob.as_deref(),
                                            boot_plan.stage2_sha256.as_deref(),
                                            &boot_plan.rules,
                                        ) {
                                            Ok(msg) => {
                                                if let Err(e) = std::fs::write(&bin_path, &bin) {
                                                    eprintln!(
                                                        "错误：写 {} 失败：{e}",
                                                        bin_path.display()
                                                    );
                                                    return ExitCode::from(3);
                                                }
                                                println!(
                                                    "引导镜像（{}）：{}（{} 字节）",
                                                    boot.layout.name(),
                                                    bin_path.display(),
                                                    bin.len()
                                                );
                                                if !msg.is_empty() {
                                                    println!("{msg}");
                                                }
                                                // hex 也要跟着改（它按 Flash 起始编地址，
                                                // 漏掉这一步就会出现"bin 对、hex 旧"的两份产物）
                                                let hex = zl_link::artifacts::bin_to_hex(
                                                    &bin,
                                                    map.flash_origin,
                                                );
                                                if let Err(e) =
                                                    std::fs::write(exe.with_extension("hex"), hex)
                                                {
                                                    eprintln!(
                                                        "错误：写 {} 失败：{e}",
                                                        exe.with_extension("hex").display()
                                                    );
                                                    return ExitCode::from(3);
                                                }
                                            }
                                            Err(e) => {
                                                eprintln!("错误：{e}");
                                                return ExitCode::from(3);
                                            }
                                        }
                                    }
                                }
                            }
                            // 多产出的镜像种类（`[chip] image`）：**显式声明才产出**，
                            // 打包失败时点名报错（不许静默少一个产物、也不许产出坏的镜像）。
                            if let Some(img_cfg) = image_esp {
                                match make_image_artifact(&elf, img_cfg, exe, idf.is_some()) {
                                    Ok(msg) => println!("{msg}"),
                                    Err(e) => {
                                        eprintln!("错误：{e}");
                                        return ExitCode::from(3);
                                    }
                                }
                                if chain.enabled {
                                    match make_boot_chain_artifacts(
                                        &elf,
                                        chip_name,
                                        chip_dir,
                                        mem,
                                        chain.manifest.as_deref(),
                                        chain.bootloader.as_deref(),
                                        chain.partitions.as_deref(),
                                        exe,
                                        idf.is_some(),
                                    ) {
                                        Ok(msg) => println!("{msg}"),
                                        Err(e) => {
                                            eprintln!("error[E8004]: {e}");
                                            return ExitCode::from(3);
                                        }
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("错误：读取 {} 失败：{e}", exe.display());
                            return ExitCode::from(3);
                        }
                    }
                }
                Err(log) => {
                    // 链接器说"放不进 region" ⇒ 这就是**真实镜像**超容量。
                    // 以前这种情况在链接前就被上界判掉了（E9120）；现在判定对象换成真实字节数，
                    // 所以把 lld 的 region overflow **翻成同一个码**（用户看到的错误码不变），
                    // 并保留原文（溢出多少字节是 lld 算的，不是我们估的）。
                    if log.contains("will not fit in region") {
                        let detail = log
                            .lines()
                            .find(|l| l.contains("will not fit in region"))
                            .unwrap_or("")
                            .trim()
                            .to_string();
                        print!(
                            "{}",
                            zl_diag::render_text(
                                &[Diagnostic::new("E9120").note(format!(
                                    "链接产物放不进芯片的 Flash/RAM（这是**真实字节数**的判定，不是上界）：{detail}"
                                ))],
                                &SourceMap::new()
                            )
                        );
                        eprintln!("{log}");
                        eprintln!("错误：资源超出芯片容量（链接期 region overflow）");
                        return ExitCode::from(3);
                    }
                    eprintln!("{log}");
                    eprintln!("错误：链接失败");
                    return ExitCode::from(3);
                }
            }
        }
        None => {
            println!(
                "已生成目标文件（{} 个）；本机没有 ELF 链接器，可用 arm-none-eabi-gcc 或 ld.lld 链接",
                objects.len()
            );
        }
    }
    ExitCode::SUCCESS
}

/// 多产出的镜像种类：把链接产物 ELF 打成**引导程序要的格式**。
///
/// 目前只有一种：`[chip] image = "esp-app"` → ESP 应用镜像（`app.espimage.bin`，
/// 格式逐项照 espressif/esptool 的 `bin_image.py`，见 `zl_link::image` 的模块注释）。
/// 产出 `[chip] image` 声明的那个镜像；`from_sections` 选**按节**还是**按程序头**打包。
///
/// 两种口径的差别（两边都对着 esptool 的实现写的，见 `zl_link::image` 的模块注释）：
/// * 按**程序头**（`pack_esp_app_image`）：段与段之间的空洞会跟着进镜像；
/// * 按**节**（`pack_esp_image_from_sections`，= esptool `elf2image` 的缺省行为）：
///   跳过 `NOBITS`、把相邻同类节合并。
///
/// **为什么 vendor 了 esp-idf 时必须用后者**：IDF 的链接脚本在 DROM 起始处放了一个
/// 64 KiB 的 `.flash_rodata_dummy`（`NOBITS`，只是为了让 `.flash.rodata` 落在
/// `paddr % 64K == vaddr % 64K` 的位置上，见 `ld/memory.ld` 里 `iram0_2_seg` 那段注释）。
/// 按程序头打包会把那 64 KiB 的空洞当数据写进镜像 —— 能跑，但白烧 64 KiB，
/// 更重要的是它与 IDF 自己产出的 `app.bin` 的段布局不一致（对账时说不清）。
fn make_image_artifact(
    elf: &[u8],
    cfg: &zl_pkg::ChipImageEsp,
    exe: &std::path::Path,
    from_sections: bool,
) -> Result<String, String> {
    if !cfg.is_complete() {
        return Err(format!(
            "芯片包的 `[image.esp_app]` 缺字段：{}（段表打包规则是一颗芯片一份，不许套用别颗的数值）",
            cfg.missing_fields().join(" / ")
        ));
    }
    let link_cfg = esp_image_config_of(cfg);
    let img = if from_sections {
        zl_esp_image::image::pack_esp_image_from_sections(elf, &link_cfg)?
    } else {
        let segs = zl_link::parse_program_headers(elf);
        zl_esp_image::image::pack_esp_app_image(&segs, elf, &link_cfg)?
    };
    let path = exe.with_file_name(&cfg.artifact);
    std::fs::write(&path, &img.bytes).map_err(|e| format!("写 {} 失败：{e}", path.display()))?;
    Ok(format!(
        "镜像（esp-app）：{}（{} 字节，{} 段，入口 0x{:08X}，校验和 0x{:02X}，附 SHA-256={}）",
        path.display(),
        img.bytes.len(),
        img.segment_count,
        img.entry,
        img.checksum,
        if link_cfg.append_digest { "是" } else { "否" },
    ))
}

/// `zl build --boot-chain`：把**二级引导 + 分区表 + 应用镜像**按 Flash 偏移拼成一条待烧镜像。
///
/// 为什么必须显式请求、且拿不到引导就报错：ROM 上电去的是 **Flash 偏移 0**（那里要二级引导），
/// 而 `app.espimage.bin` 只有应用 —— 单独烧它，板子复位后不会跑我们的代码
///（本仓库真板实测：`Illegal instruction` + `PC = 0`）。详见 `zl_link::boot_chain` 的模块头。
///
/// 逐条落地的断言（失败就点名 `E8004`，绝不产出一个"能烧但跑不起来"的镜像）：
/// 1. 芯片包写了引导链事实（`[boot.esp-rom]` 的 `bootloader_offset` / `partition_table_offset`）；
/// 2. 拿到二级引导产物（`--bootloader` > `ZL_ESP_BOOTLOADER` > `<工程>/.zl/boot/<file>`），
///    缓存目录那一份**必须**与芯片包 pin 的 SHA-256 相同；
/// 3. 二级引导是合法的 ESP 镜像（chip_id / 段全在 SRAM / 入口在 IRAM / 校验和 / 短于分区表偏移）；
/// 4. 分区表按 `gen_esp32part.py` 的字节格式打包（魔数 `0x50AA` + MD5 条目 + 补到 0x1000）；
/// 5. 三段按偏移合并，`merge_boot_chain` 再断言"第一段在 0、不重叠、4 字节对齐"。
///
/// `idf` 是本轮新增的第 8 个参数（"这份产物走的是不是 IDF 那条链" —— 决定应用镜像
/// 按节还是按程序头打包）。参数多但每一个都是**不同来源的输入**，打包成结构体只会让
/// 调用点更难读；`clippy::too_many_arguments` 在这里按住。
#[allow(clippy::too_many_arguments)]
/// **按芯片包的 `[boot.idf.partition.*]` 打一张分区表**（C3 引导链与 S3 的 `partitions.bin`
/// 共用；**一处实现两处用**，两边口径不会漂）。
///
/// 三件事：① 算"吃剩余全部"那条的大小（板载 Flash 容量 − 偏移）；② 断言**首尾相接**
/// （不许重叠、不许留洞 —— IDF 默认单 app 表就是这个约束）；③ 按包里的对齐规则打包，
/// 并**自己读回来一遍**核对（MD5 / 结束标记 / 字段都不靠"打包时说它对"）。
///
/// 返回 `(条目, 0xC00 字节的表)`；`flash_len` 是板载 Flash 容量（S3 用芯片包的 `flash_len`）。
/// 读并校验 `--partitions <file.csv>`。
///
/// CSV 解析在 `zl_esp_image::boot_chain::parse_partition_csv`（与 `gen_esp32part.py` 同格式）；
/// 这里补三条**构建期**检查，避免"表能打包但烧上去会出事"：
/// ① 分区表自身（`partition_table_offset` 起、占 `partition_table_flash_size`）不许压在任一条目上；
/// ② 条目之间不许重叠（自定义表允许留洞，但不许叠）；
/// ③ 不许越过板载 Flash 容量。
fn load_custom_partitions(
    path: &str,
    boot: &zl_pkg::ChipBootIdf,
    flash_len: u32,
) -> Result<Vec<zl_esp_image::boot_chain::Partition>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("读不了 `--partitions` 的文件 `{path}`：{e}"))?;
    let parts = zl_esp_image::boot_chain::parse_partition_csv(&text)?;
    // 判据只有一处实现（build 与 flash 共用）：不压表、不重叠、不越界。
    zl_esp_image::boot_chain::validate_partition_layout(
        &parts,
        boot.partition_table_offset.unwrap_or(0),
        boot.partition_table_flash_size,
        flash_len,
    )?;
    Ok(parts)
}

fn pack_boot_partition_table(
    boot: &zl_pkg::ChipBootIdf,
    flash_len: u32,
    custom: Option<&[zl_esp_image::boot_chain::Partition]>,
) -> Result<
    (
        Vec<zl_esp_image::boot_chain::Partition>,
        Vec<u8>,
        zl_esp_image::boot_chain::ParsedPartitionTable,
    ),
    String,
> {
    let pt_offset = boot.partition_table_offset.unwrap_or(0);
    let mut next = pt_offset + boot.partition_table_flash_size;
    let mut parts: Vec<zl_esp_image::boot_chain::Partition> = Vec::new();
    if let Some(custom) = custom {
        // 自定义表：条目已经过 `load_custom_partitions` 的构建期检查（不压表、不重叠、不越界），
        // 这里只补"偏移对齐由 `pack_partition_table` 按芯片包规则强制"这条。
        parts.extend_from_slice(custom);
        let align = zl_esp_image::boot_chain::PartitionRules {
            app_align: boot.app_align,
            data_align: boot.data_align,
        };
        let pt = zl_esp_image::boot_chain::pack_partition_table(&parts, &align)?;
        let back = zl_esp_image::boot_chain::parse_partition_table(&pt)?;
        if back.parts != parts {
            return Err("分区表读回后与写进去的不一致（打包/解析有一边错了）".to_string());
        }
        return Ok((parts, pt, back));
    }
    for e in &boot.partitions {
        if e.offset != next {
            return Err(format!(
                "分区表布局接不上：上一条占到 0x{next:X}，`{}` 却从 0x{:X} 起 —— \
                 IDF 默认单 app 表要求条目**首尾相接**（偏移由 `[boot.idf.partition.*] offset` 声明）",
                e.name, e.offset
            ));
        }
        let size = match e.size {
            Some(sz) => sz,
            None => {
                // "吃剩余全部"的那条 = 板载 Flash 容量 − 它的偏移
                if e.offset >= flash_len {
                    return Err(format!(
                        "分区 `{}` 的偏移 0x{:X} 不小于板载 Flash 容量 0x{:X}",
                        e.name, e.offset, flash_len
                    ));
                }
                flash_len - e.offset
            }
        };
        parts.push(zl_esp_image::boot_chain::Partition::new(
            &e.name, &e.kind, e.subtype, e.offset, size,
        ));
        next = e.offset + size;
    }
    let align = zl_esp_image::boot_chain::PartitionRules {
        app_align: boot.app_align,
        data_align: boot.data_align,
    };
    let pt = zl_esp_image::boot_chain::pack_partition_table(&parts, &align)?;
    // 读回核对
    let back = zl_esp_image::boot_chain::parse_partition_table(&pt)?;
    if back.parts != parts {
        return Err("分区表读回后与写进去的不一致（打包/解析有一边错了）".to_string());
    }
    Ok((parts, pt, back))
}

// 这是个**编排函数**：参数就是把 CLI/构建上下文原样传进来（拆成结构体只会把一处摊开成两处）。
// 真正干活的逻辑都在被它调用的 `pack_boot_partition_table` / `merge_boot_chain` 里。
#[allow(clippy::too_many_arguments)]
fn make_boot_chain_artifacts(
    elf: &[u8],
    chip_name: Option<&str>,
    chip_dir: Option<&std::path::Path>,
    memory: zl_rt::MemoryMap,
    manifest: Option<&std::path::Path>,
    bootloader_arg: Option<&str>,
    partitions_arg: Option<&str>,
    exe: &std::path::Path,
    idf: bool,
) -> Result<String, String> {
    let chip_name = chip_name.unwrap_or("<未知>");
    // ① 芯片包的引导链事实（**不猜**：缺一条就 E8004）
    //
    // 事实分两段读：`[boot.idf]` 是"Flash 上怎么摆才能启动"，`[image.esp_app]` 是
    // "应用镜像怎么打包"，`[entry]` 是"入口在哪个窗口"。以前这些数值写在本文件里。
    let chip = chip_dir
        .and_then(|d| zl_pkg::load_chip(d).ok())
        .ok_or_else(|| {
            format!("芯片包 `{chip_name}` 读不出来，没法拼引导链（`spec/packages.md` §4.5）")
        })?;
    let boot = chip.boot_idf.clone().ok_or_else(|| {
        format!(
            "芯片包 `{chip_name}` 没有 `[boot.idf]` 段 —— 没有 ROM 取二级引导的偏移、\
             也没有分区表偏移，没法拼引导链（`spec/packages.md` §4.8）。\n  \
             = note: 这些事实以前写在 `[boot.esp-rom]` 里，已搬到独立的 `[boot.idf]` 段\
             （`[boot.esp-rom]` 只留\"怎么把镜像灌进芯片\"）；按 §4.8 的字段名补一段即可"
        )
    })?;
    if let Some(missing) = boot.boot_chain_complete() {
        return Err(format!(
            "芯片包 `{chip_name}` 的引导链事实不全：{missing}（`spec/packages.md` §4.5 的表里\
             逐条记了出处；缺一条都不许替你补默认值）"
        ));
    }
    let image_cfg = chip.image_esp.as_ref().ok_or_else(|| {
        format!(
            "芯片包 `{chip_name}` 没有 `[image.esp_app]` 段 —— 应用镜像的段表打包规则\
             （`chip_id` / 窗口 / 对齐）是芯片事实，缺它拼不出应用镜像"
        )
    })?;
    let entry_cfg = chip.entry.as_ref().ok_or_else(|| {
        format!(
            "芯片包 `{chip_name}` 没有 `[entry]` 段 —— 二级引导的段与入口必须落在 SRAM/IRAM 里，\
             窗口是芯片事实，缺它无法校验"
        )
    })?;
    // 分区表条目：`[boot.idf.partition.*]` 按偏移排好，`type = "app"` 的那一条就是应用分区。
    let art = boot
        .bootloader
        .as_ref()
        .expect("boot_chain_complete 已查过");
    let bootloader_offset = boot.bootloader_offset.unwrap_or(0);
    let pt_offset = boot.partition_table_offset.unwrap_or(0);

    // ② 板级 Flash 容量：app 分区的大小 = 器件容量 − app 偏移（芯片包的 flash_len 是**映射窗口**，
    //    不是器件容量，拿它当容量就是编造事实）
    let Some(board_flash) = crate::probe::board_flash_of(manifest) else {
        return Err(
            "要给 app 分区一个大小，但清单的直接依赖里没有板级包 `[flash] len` —— \
             芯片包的 `flash_len` 是**映射窗口**（ESP32-C3 的 IROM 8MB），不是器件容量；\
             拿它当容量会在引导里被 `esp_partition_table_verify()` 判越界（见 `spec/packages.md` §4.5）"
                .to_string(),
        );
    };
    // `--partitions <csv>`：自定义表（构建期检查与 S3 那条线共用同一个函数）。
    //
    // **app 偏移必须从"真正打进镜像的那份 entries"里取**：以前这里是
    // `boot.partitions`（芯片包默认表），配 `--partitions` 改了 factory 偏移时，
    // 合并镜像会把应用放到芯片包默认偏移、分区表却写自定义偏移 —— 真 bug，本轮修。
    let custom = match partitions_arg {
        Some(path) => Some(load_custom_partitions(path, &boot, board_flash.len)?),
        None => None,
    };
    let (parts, pt, back) = pack_boot_partition_table(&boot, board_flash.len, custom.as_deref())?;
    let app_part = parts
        .iter()
        .find(|p| p.ptype == zl_esp_image::boot_chain::PART_TYPE_APP)
        .ok_or_else(|| "分区表里没有 app 分区（`type = app` 的那一条）".to_string())?;
    let app_label = app_part.label.clone();
    let app_offset = app_part.offset;

    // 与 `[boot.esp-rom] app_offset` 交叉核对：**只在用芯片包默认表时**做 —— 自定义表是用户
    // 显式换的布局，不该被芯片包的烧写默认值否掉（烧写时读分区表即可）。
    if custom.is_none()
        && let Some(esp) = &chip.boot_esp
        && esp.app_offset != 0
        && esp.app_offset != app_offset
    {
        return Err(format!(
            "芯片包 `{chip_name}` 的两处 app 偏移不一致：`[boot.esp-rom] app_offset = 0x{:X}`、\
             `[boot.idf.partition.{app_label}] offset = 0x{app_offset:X}` —— 烧写偏移与分区表必须同一个数",
            esp.app_offset
        ));
    }

    if app_offset == 0 || app_offset % boot.app_align != 0 {
        return Err(format!(
            "app 偏移 0x{app_offset:X} 不是 0x{:X} 的倍数（app 分区必须按 \
             `[boot.idf] app_align` 对齐，`gen_esp32part.py` 的 `ALIGNMENT[APP_TYPE]` 同一条规矩）",
            boot.app_align
        ));
    }
    if app_offset >= board_flash.len {
        return Err(format!(
            "app 偏移 0x{app_offset:X} 已经不小于板载 Flash 容量 0x{:X}（板级包的 `[flash] len`）",
            board_flash.len
        ));
    }

    // ③ 二级引导产物：显式路径 > 环境变量 > 工程缓存目录（缓存目录那一份必须命中 pin 的 SHA-256）
    let project_root = manifest
        .and_then(|m| m.parent())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let env_path = std::env::var("ZL_ESP_BOOTLOADER").ok();
    let cache = project_root.join(".zl").join("boot").join(&art.file);
    let (src_path, pinned) = match (bootloader_arg, env_path) {
        (Some(p), _) => (std::path::PathBuf::from(p), false),
        (None, Some(p)) => (std::path::PathBuf::from(p), false),
        (None, None) if cache.is_file() => (cache.clone(), true),
        _ => {
            return Err(format!(
                "拿不到二级引导产物 —— 本仓库**不收录**这份二进制（`{file}` 所在仓库没有 LICENSE 文件，\
                 见 `spec/packages.md` §4.5），所以要你放一份。两条路任选：\n  \
                 = 路 1（官方预编译，最省事）：下载 {url}\n    \
                   期望 SHA-256 = {sha}\n    \
                   放到 {cache}\n  \
                 = 路 2（自己构建，许可最干净，Apache-2.0）：用 ESP-IDF 构建任意 C3 工程，\
                 把 build/bootloader/bootloader.bin 用 `--bootloader <路径>` 指过来\n  \
                 = 拿到之后本条会产出 flash.espimage.bin（二级引导 + 分区表 + 应用，从偏移 0 烧）\n  \
                 = 许可证说明（照抄芯片包）：{lic}",
                file = art.file,
                url = art.url,
                sha = art.sha256,
                lic = art.license,
                cache = cache.display(),
            ));
        }
    };
    let raw = std::fs::read(&src_path)
        .map_err(|e| format!("读二级引导 {} 失败：{e}", src_path.display()))?;
    let got_sha = zl_esp_image::boot_chain::hex(&zl_pkg::sha256::digest(&raw));
    if pinned && got_sha != art.sha256 {
        return Err(format!(
            "{} 的 SHA-256 与芯片包 pin 的不一致：\n  期望 {}\n  实际 {got_sha}\n\
             缓存目录（`.zl/boot/`）里的那一份是**声明过的**产物，对不上就拒绝使用\
             （要换成你自己的构建，请用 `--bootloader <路径>` 显式指定）",
            src_path.display(),
            art.sha256,
        ));
    }

    // ④ 打包二级引导：`.elf` 按 ESP 镜像格式打包（与 esptool `elf2image` 同口径），`.bin` 直接用
    let bootloader_bytes = if src_path.extension().and_then(|e| e.to_str()) == Some("elf") {
        let cfg = zl_esp_image::image::EspImageConfig {
            flash_mode: boot.bootloader_flash_mode.unwrap_or(0),
            flash_size_freq: boot.bootloader_flash_size_freq.unwrap_or(0),
            ..esp_image_config_of(image_cfg)
        };
        let img = zl_esp_image::image::pack_esp_image_from_sections(&raw, &cfg)?;
        img.bytes
    } else {
        raw.clone()
    };

    // ⑤ 校验它够不够格当"ROM 从偏移 0 取的那份镜像"
    let dram = (memory.ram_origin, memory.ram_origin + memory.ram_len);
    // IRAM 窗口来自芯片包的 `[entry]`（DRAM 别名；以前这里是 `ram_origin + 0x700000`）。
    let iram = (entry_cfg.iram.0, entry_cfg.iram.0 + entry_cfg.iram.1);
    let facts = zl_esp_image::boot_chain::verify_bootloader_image(
        &bootloader_bytes,
        image_cfg.chip_id,
        pt_offset,
        dram,
        iram,
    )
    .map_err(|e| format!("二级引导（{}）不合格：{e}", src_path.display()))?;
    let declared_flash = zl_esp_image::boot_chain::flash_size_of_byte(facts.flash_size_freq);
    if let Some(size) = declared_flash
        && size != board_flash.len
    {
        if pinned {
            // 缓存目录里那一份是**芯片包 pin 过的变体**：容量对不上就是拿错了变体 ⇒ 拒绝
            return Err(format!(
                "二级引导按 {size} 字节 Flash 构建（镜像头的 `flash_size | flash_freq` = 0x{:02X}），\
                 而板级包说板载 Flash 是 {} 字节 —— 缓存目录里这份是芯片包 pin 的变体，对不上就拒绝；\
                 要换成按这块板子构建的，请用 `--bootloader <路径>` 显式指定",
                facts.flash_size_freq, board_flash.len
            ));
        }
        // 使用者显式指定的路径：**不拦**（那是他自己的构建，容量由他负责），但**不静默**
        eprintln!(
            "警告：{} 的镜像头声明 {size} 字节 Flash，而板级包说板载是 {} 字节 —— \
             若这块板子真的只有 {} 字节，请换对应变体（这条不拦，因为是你显式指定的）",
            src_path.display(),
            board_flash.len,
            board_flash.len
        );
    }

    // ⑥ 分区表：条目**全部来自芯片包的 `[boot.idf.partition.*]`**（与 S3 那条线共用
    //    `pack_boot_partition_table`，一处实现两处用）。
    //
    // 为什么默认表必须有 `nvs`：`nvs_flash_init()` 找的就是 **data/nvs** 分区（找不到就失败），
    // 而 PHY 校准数据存在 NVS 里（`CONFIG_ESP_PHY_CALIBRATION_AND_DATA_STORAGE=y`）。
    // 这条事实写在芯片包 `[boot.idf.partition.nvs]` 的注释里。
    // 分区表已在前面（②.5）打包并读回校验过，这里只做"表不压到 app"这条几何检查。
    if pt_offset as usize + pt.len() > app_offset as usize {
        return Err(format!(
            "分区表放在 0x{pt_offset:X}（{} 字节），会压到 app 偏移 0x{app_offset:X} 上",
            pt.len()
        ));
    }

    // ⑦ 应用镜像：与 `app.espimage.bin` 同源（同一个 ELF 重新打包，产物逐字节相同）
    let cfg = esp_image_config_of(image_cfg);
    // 打包口径必须与 `make_image_artifact` **同一处判定**：vendor 了 esp-idf 时按节，
    // 否则按程序头。两处不一致的话 `app.espimage.bin` 与合并镜像里的那份就不是同一份字节。
    let app = if idf {
        zl_esp_image::image::pack_esp_image_from_sections(elf, &cfg)?
    } else {
        zl_esp_image::image::pack_esp_app_image(&zl_link::parse_program_headers(elf), elf, &cfg)?
    };
    // **应用镜像必须装得进 app 分区**（装不下就别产出一个"烧上去跑一半"的合并镜像）；
    // 通过时顺便算"还能长多少"，进报告的括号里（与 S3 那条线的报告口径一致）
    let mut app_headroom: Option<(String, u64)> = None;
    if let Some(app_part) = parts
        .iter()
        .find(|p| p.ptype == zl_esp_image::boot_chain::PART_TYPE_APP)
    {
        app_headroom = Some((
            app_part.label.clone(),
            u64::from(app_part.size).saturating_sub(app.bytes.len() as u64),
        ));
        if app.bytes.len() as u64 > u64::from(app_part.size) {
            return Err(format!(
                "应用镜像 {} B 装不进 app 分区 `{}`（0x{:X} = {} B，偏移 0x{:X}）—— \
                 改大分区（`--partitions` 的 CSV / 芯片包 `[boot.idf.partition.*]`）或缩小程序",
                app.bytes.len(),
                app_part.label,
                app_part.size,
                app_part.size,
                app_part.offset
            ));
        }
    }

    // ⑧ 合并（再断言一遍偏移：第一段在 0、不重叠、4 字节对齐、空隙补 0xFF 同 esptool merge_bin）
    let merged = zl_esp_image::boot_chain::merge_boot_chain(&[
        zl_esp_image::boot_chain::ChainPart {
            name: "bootloader",
            offset: bootloader_offset,
            bytes: &bootloader_bytes,
        },
        zl_esp_image::boot_chain::ChainPart {
            name: "partition-table",
            offset: pt_offset,
            bytes: &pt,
        },
        zl_esp_image::boot_chain::ChainPart {
            name: "app",
            offset: app_offset,
            bytes: &app.bytes,
        },
    ])?;

    // ⑨ 落盘：三个组成部分 + 合并镜像（前三个给"对账"，合并那份才是拿去烧的）
    let write = |name: &str, bytes: &[u8]| -> Result<std::path::PathBuf, String> {
        let p = exe.with_file_name(name);
        std::fs::write(&p, bytes).map_err(|e| format!("写 {} 失败：{e}", p.display()))?;
        Ok(p)
    };
    let bl_path = write("bootloader.espimage.bin", &bootloader_bytes)?;
    let pt_path = write("partition-table.bin", &pt)?;
    let merged_path = write("flash.espimage.bin", &merged.bytes)?;

    let mut spans = String::new();
    for s in &merged.parts {
        spans.push_str(&format!(
            "\n  {} @ 0x{:06X}（{} 字节）",
            s.name, s.offset, s.len
        ));
    }
    // 分区表条目的偏移/长度（证据用）：**按包里的条目表逐条打**，不在格式串里写死名字
    let part_spans: Vec<String> = parts
        .iter()
        .map(|p| format!("{} @0x{:06X}+0x{:06X}", p.label, p.offset, p.size))
        .collect();
    let parts_line = part_spans.join(" / ");
    Ok(format!(
        "引导链：{}（{} 字节，{} 段；二级引导 {} 字节 / 入口 0x{:08X} / {} 段、\
         分区表 {} 字节（MD5 {}；{parts_line}）、\
         应用 {} 字节 / 入口 0x{:08X}；app 分区余量 {} B）\n  \
         二级引导来源：{}（SHA-256 {}{}）\n  \
         组成部分：{spans}\n  \
         中间产物：{}、{}",
        merged_path.display(),
        merged.bytes.len(),
        merged.parts.len(),
        bootloader_bytes.len(),
        facts.entry,
        facts.segments,
        pt.len(),
        zl_esp_image::boot_chain::md5::hex(&back.md5),
        app.bytes.len(),
        app.entry,
        app_headroom
            .as_ref()
            .map(|(_, left)| left.to_string())
            .unwrap_or_else(|| "（无 app 分区）".to_string()),
        src_path.display(),
        got_sha,
        if pinned {
            "，与芯片包 pin 的一致"
        } else {
            "，显式指定未按 pin 校验"
        },
        bl_path.display(),
        pt_path.display(),
    ))
}

/// 自研后端收尾：`zl-arm` 直接产机器码与 ELF，自己"链接"。
/// 从芯片包的 `interrupts.h` 里读「中断名 → 向量号」。
///
/// 这是**单一事实来源**：那份头文件由 `zl svd` 从 SVD 生成，C 后端与自研后端读同一份。
/// 自研后端不自己去解析头文件（它不认识包目录），所以由这里解析好再传进去。
fn parse_irq_numbers(chip_dir: Option<&std::path::Path>) -> Vec<(String, u32)> {
    let Some(dir) = chip_dir else {
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(dir.join("interrupts.h")) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("#define ZL_IRQ_") else {
            continue;
        };
        let mut it = rest.split_whitespace();
        let (Some(name), Some(num)) = (it.next(), it.next()) else {
            continue;
        };
        if name == "MAX" {
            continue;
        }
        if let Ok(n) = num.parse::<u32>() {
            out.push((name.to_string(), n));
        }
    }
    out
}

fn finish_native_build(
    dir: &std::path::Path,
    exe: &std::path::Path,
    program: &zl_mir::Program,
    // 系统时钟（Hz）：来自板级包的 `pub const clock`；0 表示没声明 ——
    // 这时 `every` / `after` 会明确报错（算不出 SysTick 的 1ms 重装值）。
    sysclk_hz: u32,
    // 芯片包目录：用来读 `interrupts.h`（中断名 → 向量号）。
    chip_dir: Option<&std::path::Path>,
    stats: bool,
    cache: (&std::path::Path, &str),
) -> ExitCode {
    // 内存事实来自芯片包（自研后端自己布局，同样不该写死）
    let map = zl_link::stm32f103c8t6();
    let stack_top = map.ram_origin + map.ram_len;
    let irq_numbers = parse_irq_numbers(chip_dir);
    let image = match zl_arm::build_program(
        program,
        map.flash_origin,
        stack_top,
        map.ram_origin,
        sysclk_hz,
        &irq_numbers,
    ) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("error[E8002]: 后端尚不支持该构造：{e}");
            return ExitCode::from(1);
        }
    };
    let elf_path = exe.with_extension("elf");
    let bin_path = exe.with_extension("bin");
    for (path, bytes) in [(&elf_path, &image.elf), (&bin_path, &image.bin)] {
        if let Err(e) = std::fs::write(path, bytes) {
            eprintln!("error[E8001]: 写入 {} 失败：{e}", path.display());
            return ExitCode::from(3);
        }
    }
    // 自校验：用自己的 ELF 解析器读回，确认向量表/入口/符号
    let parsed = match std::fs::read(&elf_path)
        .ok()
        .map(|b| zl_link::parse_elf(&b))
    {
        Some(Ok(o)) => o,
        _ => {
            eprintln!("error[E8001]: 自产 ELF 解析失败");
            return ExitCode::from(3);
        }
    };
    let mut sections: Vec<(String, u32)> = parsed
        .sections
        .iter()
        .filter(|s| s.size > 0 && s.flags & 0x2 != 0)
        .map(|s| (s.name.clone(), s.size))
        .collect();
    sections.sort();
    println!("后端：zl（自研 ARMv7-M 后端，不经 C 编译器/链接器）");
    println!(
        "已生成 {}（{} 字节）｜ {}（{} 字节）",
        elf_path.display(),
        image.elf.len(),
        bin_path.display(),
        image.bin.len()
    );
    let _ = std::fs::write(cache.0, cache.1); // 构建成功 → 记下缓存键
    println!("入口：0x{:08X}（Reset_Handler）", image.entry);
    // 与 clang 路径**同一份**可达性检查（以前自研后端不报 W8001，换个后端就少一条警告）。
    // **不**把 `fn main` 当入口：自研后端今天在有任务时只跑 `zl_tick_body`（不调 main），
    // 把 main 算成可达会是一条与实现相反的假报告（`crates/zl-arm` 不在本批写范围）。
    emit_entry_reachability(program, &[]);
    if stats {
        // 自研后端唯一的动态指标：解释器真的执行了多少条指令。
        // 约定：优先跑叫 `bench` 的函数，否则把所有零参函数各跑一次求和。
        let zero_arg: Vec<String> = program
            .fns
            .iter()
            .filter(|f| f.params.is_empty())
            .map(|f| f.name.clone())
            .collect();
        let target = if image.symbols.iter().any(|(n, _)| n == "bench") {
            vec!["bench".to_string()]
        } else {
            zero_arg
        };
        let mut total = 0u64;
        let mut total_cycles = 0u64;
        let mut ran = 0;
        for name in &target {
            match zl_arm::run_steps(&image, name, &[], map.ram_len, stats_budget()) {
                Ok((steps, cycles, r0)) => {
                    println!("解释器：{name}() → r0={r0}，步数 {steps}，估算周期 {cycles}");
                    total += steps;
                    total_cycles += cycles;
                    ran += 1;
                }
                Err(e) => println!("解释器：{name}() 未能执行：{e}"),
            }
        }
        if ran == 0 {
            println!("性能统计：没有可执行的零参函数（加一个 `bench()` 入口即可）");
        } else {
            println!("解释器步数: {total}");
            println!("估算周期: {total_cycles}");
        }
    }
    for (name, size) in &sections {
        println!("  {name:<14} {size:>6} B");
    }
    println!("符号（{} 个）：{}", parsed.symbols.len(), {
        let mut names: Vec<&String> = parsed.symbols.keys().collect();
        names.sort();
        names
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("、")
    });
    println!(
        // 这行是**对用户的能力声明**，必须与实现一致：`native_backend_capability_hint_matches_reality`
        // 会逐条跑一遍（列在"已覆盖"的必须能构建、列在"会报 E8002"的必须真的报 E8002），
        // 所以后端一长本事、这行不改就会红 —— 它曾经写着"中断会报 E8002"，而中断其实早已支持。
        "（提示：原生后端已覆盖 u16/u32 整数与四则运算（含除法，u32 内联）/控制流/函数调用/状态字段/数组下标/记录字段/无载荷联合 match/周期任务/中断；外设通道与浮点会明确报 E8002）"
    );
    let _ = dir;
    ExitCode::SUCCESS
}

/// 从目标程序收集栈帧信息（语言层）。
///
/// **只收「可达」的语言层函数**：可达性从固件入口（任务 / 中断 / 看门狗体）出发算
/// （[`zl_mir::Program::reachability`]，与 `W8001` 用的是同一份分析）。为什么必须过这一刀：
/// 被 `--gc-sections` 回收的函数**根本不在镜像里**，把它们的最深帧路径算进栈上界
/// 会把数字抬高到假的量级 —— CH32V003（2 KB SRAM）上「只用到 `verify_id` 的 bme280 项目」
/// 就是这样被算成 321 B 的（修前实测）：其中 23 个 bme280 函数一个都没被调用，
/// 于是 `1847 + 321 > 2048` ⇒ 构建期误报 `E9120`，而真镜像 10382 B / 1864 B 其实能烧。
///
/// 任务与中断**总是**进表（它们是入口，即使函数体为空也占一帧）；
/// `program.fns` 里只有可达的那些进表。
fn frames_of(program: &zl_mir::Program) -> Vec<zl_link::FnFrame> {
    let reach = program.reachability_from(&firmware_entry_roots(program));
    fn ty_size(t: zl_mir::Ty) -> u32 {
        match t {
            zl_mir::Ty::U64 | zl_mir::Ty::I64 => 8,
            zl_mir::Ty::U32 | zl_mir::Ty::I32 | zl_mir::Ty::F32 | zl_mir::Ty::Duration => 4,
            zl_mir::Ty::U16 | zl_mir::Ty::I16 => 2,
            _ => 1,
        }
    }
    fn calls(stmts: &[zl_mir::Stmt], out: &mut Vec<String>) {
        for s in stmts {
            match s {
                zl_mir::Stmt::Expr(e) => call_in(e, out),
                zl_mir::Stmt::Let { value, .. } => call_in(value, out),
                zl_mir::Stmt::Assign { value, .. } => call_in(value, out),
                zl_mir::Stmt::If { cond, then, els } => {
                    call_in(cond, out);
                    calls(then, out);
                    calls(els, out);
                }
                zl_mir::Stmt::While { cond, body } => {
                    call_in(cond, out);
                    calls(body, out);
                }
                zl_mir::Stmt::Loop { body } => calls(body, out),
                zl_mir::Stmt::Critical(b) => calls(b, out),
                zl_mir::Stmt::Assert(e) => call_in(e, out),
                zl_mir::Stmt::Match { scrutinee, arms } => {
                    call_in(scrutinee, out);
                    for a in arms {
                        calls(&a.body, out);
                    }
                }
                zl_mir::Stmt::Return(Some(e)) => call_in(e, out),
                _ => {}
            }
        }
    }
    fn call_in(e: &zl_mir::Expr, out: &mut Vec<String>) {
        match e {
            zl_mir::Expr::Call(n, args, _) => {
                out.push(n.clone());
                for a in args {
                    call_in(a, out);
                }
            }
            zl_mir::Expr::Bin(_, l, r, _) => {
                call_in(l, out);
                call_in(r, out);
            }
            zl_mir::Expr::Un(_, i, _) | zl_mir::Expr::Cast(i, _) => call_in(i, out),
            zl_mir::Expr::Index { base, index, .. } => {
                call_in(base, out);
                call_in(index, out);
            }
            zl_mir::Expr::ArrayLit { elems, .. } => {
                for x in elems {
                    call_in(x, out);
                }
            }
            zl_mir::Expr::If(c, t, e2, _) => {
                call_in(c, out);
                calls(t, out);
                calls(e2, out);
            }
            zl_mir::Expr::Match {
                scrutinee, arms, ..
            } => {
                call_in(scrutinee, out);
                for a in arms {
                    calls(&a.body, out);
                }
            }
            zl_mir::Expr::Periph { args, .. } => {
                for a in args {
                    call_in(a, out);
                }
            }
            zl_mir::Expr::Variant { arg: Some(a), .. } => call_in(a, out),
            _ => {}
        }
    }
    fn frame(stmts: &[zl_mir::Stmt]) -> u32 {
        let mut total = 0;
        for s in stmts {
            match s {
                zl_mir::Stmt::Let { ty, .. } => total += ty_size(*ty),
                zl_mir::Stmt::If { then, els, .. } => total += frame(then) + frame(els),
                zl_mir::Stmt::While { body, .. } => total += frame(body),
                zl_mir::Stmt::Loop { body } => total += frame(body),
                zl_mir::Stmt::Critical(b) => total += frame(b),
                zl_mir::Stmt::Match { arms, .. } => {
                    total += arms.iter().map(|a| frame(&a.body)).max().unwrap_or(0);
                }
                _ => {}
            }
        }
        total
    }
    let mut out = Vec::new();
    for f in &program.fns {
        // 不可达 ⇒ 不进镜像（`--gc-sections` 回收）⇒ 不进栈上界。见函数文档。
        if !reach.reachable.contains(&f.name) {
            continue;
        }
        let mut callees = Vec::new();
        calls(&f.body, &mut callees);
        callees.sort();
        callees.dedup();
        let params = f.params.iter().map(|(_, t)| ty_size(*t)).sum::<u32>();
        out.push(zl_link::FnFrame {
            name: f.name.clone(),
            frame: params + frame(&f.body),
            callees,
        });
    }
    for t in &program.tasks {
        let mut callees = Vec::new();
        calls(&t.body, &mut callees);
        callees.sort();
        callees.dedup();
        out.push(zl_link::FnFrame {
            name: t.name.clone(),
            frame: frame(&t.body),
            callees,
        });
    }
    for i in &program.irqs {
        let mut callees = Vec::new();
        calls(&i.body, &mut callees);
        callees.sort();
        callees.dedup();
        out.push(zl_link::FnFrame {
            name: format!("zl_irq_{}", i.name),
            frame: frame(&i.body),
            callees,
        });
    }
    out
}

/// C 编译器是否可用。
fn cc_available(cc: &str) -> bool {
    Command::new(cc)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// `zl test [<文件>]`：把 `test "名称" { … }` 块编译成宿主档程序并真跑一遍。
///
/// 主机：宿主档（不是真机档）—— 测试要能跑、能读 state；
/// 逐条打印名称再执行，所以**断言失败时最后打印的那条就是失败项**（进程会被断言终止）。
fn cmd_test(args: &[String]) -> ExitCode {
    let file = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "src/main.zl".to_string());
    if !std::path::Path::new(&file).is_file() {
        eprintln!("error[E8001]: 找不到测试文件 `{file}`");
        return ExitCode::from(2);
    }
    println!("运行测试：{file}");
    let mut build_args: Vec<String> =
        vec!["--test-mode".to_string(), "--run".to_string(), file.clone()];
    // 透传 release / ticks（其余选项测试用不上）
    if args.iter().any(|a| a == "--release") {
        build_args.push("--release".to_string());
    }
    if let Some(i) = args.iter().position(|a| a == "--ticks") {
        if let Some(v) = args.get(i + 1) {
            build_args.push("--ticks".to_string());
            build_args.push(v.clone());
        }
    }
    if let Some(i) = args.iter().position(|a| a == "--cc") {
        if let Some(v) = args.get(i + 1) {
            build_args.push("--cc".to_string());
            build_args.push(v.clone());
        }
    }
    cmd_build(&build_args)
}

/// `--stats` 跑解释器时的步数上限。
///
/// 默认放到 5000 万步（真跑基准内核要几千步，另留足余量）；
/// 测试里用 `ZL_STATS_MAX_STEPS` 调小，这样"落陷阱"的用例不必真的跑到上限。
fn stats_budget() -> u64 {
    std::env::var("ZL_STATS_MAX_STEPS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(50_000_000)
}

/// 签名类失败的退出码（与 `spec/probes.md` §7 同一口径：用法/输入错 2，其余 1）。
fn sign_failure_exit(code: &str) -> u8 {
    if code == "E9335" { 2 } else { 1 }
}

/// `--sign` 的失败渲染。
///
/// **码、占位符、机器判据都来自 `zl_pkg::fwsign`**（那里是唯一来源）；这里只排版与给退出码，
/// 与 `zl flash --verify-sig` 那边是两份**渲染器读同一份 `SignFailure`**，不是两套判定。
fn print_sign_failure(f: &zl_pkg::fwsign::SignFailure) -> ExitCode {
    let d = f.to_diagnostic();
    eprint!(
        "{}",
        zl_diag::render_text(std::slice::from_ref(&d), &SourceMap::new())
    );
    if let Some(r) = &f.reason {
        eprintln!("  = reason: {r}");
    }
    ExitCode::from(sign_failure_exit(f.code))
}

/// 当前时间（Unix 秒，UTC；拿不到就 0 —— 时间戳只给人看，不参与校验）。
fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// `zl build --sign <密钥文件>`：给刚产出的镜像写 `<产物>.manifest.json` + `<产物>.sig`。
///
/// 分工（**单一来源**）：清单 / 签名块 / 密钥 / HMAC / 校验全在 `zl_pkg::fwsign`；
/// 这里只决定"签哪个文件、版本取多少、写到哪"，并且**签完立刻用同一个 `verify_image` 自检** ——
/// 所以 `zl build --sign` 与 `zl flash --verify-sig` 走的是**同一份代码路径**。
fn sign_if_needed(o: &BuildOpts, exe: &Path, target_label: &str) -> Result<(), ExitCode> {
    let Some(key_path) = o.sign.as_deref() else {
        return Ok(());
    };
    // 镜像：真机档签 `app.bin`（链接产物），宿主档签可执行文件本身
    let bin = exe.with_extension("bin");
    let image_path = if bin.is_file() {
        bin
    } else {
        exe.to_path_buf()
    };
    let key = zl_pkg::fwsign::load_key(Path::new(key_path)).map_err(|f| print_sign_failure(&f))?;
    // 版本：显式 `--version` 就用它；没给就是"上一次清单 +1"。**回退一律点名拒绝。**
    let prev = zl_pkg::fwsign::previous_version(&image_path).map_err(|f| print_sign_failure(&f))?;
    let version = match o.sign_version {
        Some(v) => v,
        None => prev.map(|p| p + 1).unwrap_or(1),
    };
    if let Some(p) = prev
        && let Err(f) = zl_pkg::fwsign::check_no_downgrade(version, p)
    {
        return Err(print_sign_failure(&f));
    }
    let image = match std::fs::read(&image_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("错误：签名前读产物 {} 失败：{e}", image_path.display());
            return Err(ExitCode::from(3));
        }
    };
    let artifact = image_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("app")
        .to_string();
    let sig = zl_pkg::fwsign::sign(&image, &artifact, target_label, version, unix_now(), &key);
    let mpath = zl_pkg::fwsign::manifest_path_for(&image_path);
    let spath = zl_pkg::fwsign::sig_path_for(&image_path);
    for (p, text) in [(&mpath, &sig.manifest_text), (&spath, &sig.sig_text)] {
        if let Err(e) = std::fs::write(p, text) {
            eprintln!("错误：写 {} 失败：{e}", p.display());
            return Err(ExitCode::from(3));
        }
    }
    // **自检**：读回来、用同一个 `verify_image` 验一遍（签与验不可能两套实现）
    match zl_pkg::fwsign::verify_image(&image_path, &key) {
        Ok(v) => {
            println!(
                "已签名 {}（算法 {}，签名者 {}，版本 {}，{} 字节，{}）",
                image_path.display(),
                v.manifest.sig_algorithm,
                v.manifest.signer,
                v.manifest.version,
                v.image_bytes,
                v.image_sha256
            );
            println!("  {} ｜ {}", mpath.display(), spath.display());
            println!("  = 自检：同一个 verify_image 校验通过（清单 + 签名块 + 镜像摘要一致）");
            Ok(())
        }
        Err(f) => Err(print_sign_failure(&f)),
    }
}

fn cmd_build(args: &[String]) -> ExitCode {
    let o = match parse_build_args(args) {
        Ok(o) => o,
        Err(m) => return usage_error(&m),
    };
    let Ok(src) = std::fs::read_to_string(&o.file) else {
        return usage_error(&format!("无法读取文件：{}", o.file));
    };
    let mut map = SourceMap::new();
    let id = map.add(o.file.as_str(), src.as_str());

    // 1) 语法 + 语义 + 降级（项目级：解析 import 图）
    let mut project_map = SourceMap::new();
    // 构建档位决定 `dbg.*` 的去留（release ⇒ 整段剔除）
    let (_ok, lowered, info) = match compile_project(&mut project_map, &o.file, false, !o.release) {
        Ok(v) => v,
        Err(ds) => {
            print!("{}", zl_diag::render_text(ds.items(), &project_map));
            return ExitCode::from(1);
        }
    };
    let map = project_map;
    let _ = id;
    // 有效的目标事实：命令行 `--target` 优先，其次芯片包 `[chip] target`。
    // （AVR 的分流要在**生成 C 之前**做，所以这里先算一遍。）
    let isa_early = o.isa.clone().or(info.isa.clone());
    // 后端选择：CLI `--backend` > 清单 `[build] backend` > 芯片包默认 > clang
    let mut backend = match resolve_backend(o.backend.as_deref(), &o.file) {
        Ok(b) => b,
        Err(name) => {
            // 未知后端名是**命令行/配置**问题：给出可用取值比只说"不支持"有用
            let d = zl_diag::Diagnostic::new("E8003").arg("name", name);
            print!("{}", zl_diag::render_text(&[d], &map));
            eprintln!(
                "可用后端：clang（生成 C，默认）、zl（自研 ARMv7-M 后端，直接产机器码）、\
                 avr（自研 AVR 后端，直接产机器码 + Intel HEX）"
            );
            return ExitCode::from(1);
        }
    };
    if is_avr_isa(isa_early.as_ref()) {
        // AVR 这条线**没有外部工具链**：缺省（或清单写的 `zl`）都收成 `Avr`；
        // 只有用户**显式**要 clang 才是配置矛盾，点名而不是偷偷换掉。
        if o.backend.as_deref() == Some("clang") {
            eprintln!(
                "error[E8003]: `--backend clang` 与 AVR 目标冲突：`zhul/avr` 走自研后端 \
                 `zl-cgen-avr`（自己发机器码、自己算 Intel HEX），**不调 avr-gcc / avr-objcopy**，\
                 所以这条线上没有『生成 C 再交给 C 编译器』那一步。去掉 `--backend`（或写 \
                 `--backend avr`）"
            );
            return ExitCode::from(2);
        }
        backend = Backend::Avr;
    }
    if backend == Backend::Avr && !is_avr_isa(isa_early.as_ref()) {
        eprintln!(
            "error[E8003]: `avr` 后端只服务 AVR 目标（收到的是 {}）；\
             其它目标请用 clang（默认）或 zl",
            isa_early
                .as_ref()
                .map(|t| t.describe())
                .unwrap_or_else(|| "host".to_string())
        );
        return ExitCode::from(2);
    }
    // Xtensa：自研后端 `zl-cgen-xtensa` 已能出机器码与 Intel HEX（GPIO/整数/控制流/CALL0）。
    // 与 AVR 同形：缺省收成 `Xtensa`，只有用户**显式**要 clang 才是配置矛盾。
    if is_xtensa_isa(isa_early.as_ref()) {
        if o.backend.as_deref() == Some("clang") {
            eprintln!(
                "error[E8003]: `--backend clang` 与 Xtensa 目标冲突：`espressif/xtensa-lx7` 走自研后端 \
                 `zl-cgen-xtensa`（自己发机器码、自己算 Intel HEX）；clang 没有 Xtensa 后端。\
                 去掉 `--backend`（或写 `--backend xtensa`）"
            );
            return ExitCode::from(2);
        }
        backend = Backend::Xtensa;
    }
    if backend == Backend::Xtensa && !is_xtensa_isa(isa_early.as_ref()) {
        eprintln!(
            "error[E8003]: `xtensa` 后端只服务 Xtensa 目标（收到的是 {}）；\
             其它目标请用 clang（默认）或 zl",
            isa_early
                .as_ref()
                .map(|t| t.describe())
                .unwrap_or_else(|| "host".to_string())
        );
        return ExitCode::from(2);
    }
    // 8051（MCS-51）：自研后端 `zl-cgen-8051`。**H3 已接上**：`zl-cgen-8051::lower`
    // 把 MIR 下译成 8051 IR，再出机器码与 Intel HEX。与 AVR/Xtensa 同形：在生成 C 之前分流，
    // 一个外部工具都不调（本机没有 sdcc，LLVM 也完全没有 8051 后端）。
    if is_8051_isa(isa_early.as_ref()) {
        if o.backend.as_deref() == Some("clang") {
            eprintln!(
                "error[E8003]: `--backend clang` 与 8051 目标冲突：`stc/mcs51` 走自研后端 \
                 `zl-cgen-8051`（自己发机器码、自己算 Intel HEX）；clang 没有 MCS-51 后端。\
                 去掉 `--backend`"
            );
            return ExitCode::from(2);
        }
        let mut bad: Vec<&str> = Vec::new();
        if o.emit_c.is_some() {
            bad.push("--emit-c（8051 后端不生成 C）");
        }
        if o.run {
            bad.push("--run（8051 镜像跑不到宿主上）");
        }
        if o.stats {
            bad.push("--stats（8051 后端不出指令统计）");
        }
        if o.sign.is_some() {
            bad.push("--sign（8051 没有签名块）");
        }
        if o.boot_chain {
            bad.push("--boot-chain（STC8H 的下载走板载 USB-ISP，不经二级引导）");
        }
        if o.partitions.is_some() {
            bad.push("--partitions（8051 不产出分区表：分区表只属于 ESP32 引导链）");
        }
        if !bad.is_empty() {
            eprintln!("error[E8003]: 8051 目标不支持这些选项：{}", bad.join("、"));
            return ExitCode::from(2);
        }
        let dir = build_dir_of(&o, &info);
        if let Err(e) = std::fs::create_dir_all(&dir) {
            eprintln!("错误：无法创建 {}：{e}", dir.display());
            return ExitCode::from(3);
        }
        return finish_8051_build(
            &dir,
            &lowered.program,
            info.chip_pkg_dir.as_deref(),
            info.clock.map(|c| c.1).unwrap_or(0),
            &map,
        );
    }
    if backend == Backend::Zl && o.target == zl_rt::Target::Host {
        eprintln!(
            "error[E8003]: `zl` 后端只支持交叉目标（本机是 {}，无法直接生成可执行文件）；\
             宿主档请用 `--backend clang`",
            std::env::consts::ARCH
        );
        return ExitCode::from(2);
    }
    // 校验 `--irq` 指定的中断确实存在
    for (name, _) in &o.irqs {
        if lowered.program.irq_index(name).is_none() {
            let declared: Vec<&str> = lowered
                .program
                .irqs
                .iter()
                .map(|i| i.name.as_str())
                .collect();
            return usage_error(&format!(
                "未声明的中断 `{name}`（已声明：{}）",
                if declared.is_empty() {
                    "无".to_string()
                } else {
                    declared.join(", ")
                }
            ));
        }
    }
    // ── AVR（`zhul/avr`）：**在生成 C 之前分流**到自研后端 `zl-cgen-avr` ──
    //
    // 为什么不在 `zl_rt` 里加一档 `BareArch::Avr`：AVR 这条线的启动代码（向量表 +
    // SP/DDR/UART/Timer0 初始化 + Timer0 溢出 ISR）**全部由后端自己发**，没有 C 运行时
    // 文件要编、没有链接脚本要生成 —— 加一档只会让 `runtime_files_for` 返回一堆用不上的
    // C 文件，再在下游每个分支里"跳过我"。最小侵入 = 在这一处分流：产物目录、诊断渲染、
    // 退出码与其它目标共用，其余（C 生成、`cc`、缓存、链接、资源报告）**一行都不碰**。
    if is_avr_isa(isa_early.as_ref()) {
        // 这几个选项对 AVR 没有意义：**逐条点名**，不静默忽略、也不产出半成品
        let mut bad: Vec<&str> = Vec::new();
        if o.emit_c.is_some() {
            bad.push("--emit-c（AVR 后端不生成 C）");
        }
        if o.run {
            bad.push("--run（AVR 镜像跑不到宿主上）");
        }
        if o.stats {
            bad.push("--stats（AVR 后端不出指令统计）");
        }
        if o.sign.is_some() {
            bad.push("--sign（AVR 没有签名块）");
        }
        if o.boot_chain {
            bad.push("--boot-chain（AVR 的引导在芯片里，不经二级引导）");
        }
        if o.partitions.is_some() {
            bad.push("--partitions（AVR 不产出分区表：分区表只属于 ESP32 引导链）");
        }
        if !bad.is_empty() {
            eprintln!("error[E8003]: AVR 目标不支持这些选项：{}", bad.join("、"));
            return ExitCode::from(2);
        }
        let dir = build_dir_of(&o, &info);
        if let Err(e) = std::fs::create_dir_all(&dir) {
            eprintln!("错误：无法创建 {}：{e}", dir.display());
            return ExitCode::from(3);
        }
        return finish_avr_build(
            &dir,
            &lowered.program,
            info.chip_pkg_dir.as_deref(),
            info.clock,
            &map,
        );
    }
    // ── Xtensa（`espressif/xtensa-lx7`）：同样在生成 C 之前分流 ──
    //
    // 与 AVR 同形：产物目录、诊断渲染、退出码共用；C 生成/`cc`/缓存/链接一行都不碰。
    // 这一批的边界（**报告里点名**）：只有代码 ＋ 字面池，**没有**启动代码与 ESP 应用
    // 镜像头（`docs/23 §7.4`）。
    if is_xtensa_isa(isa_early.as_ref()) {
        let mut bad: Vec<&str> = Vec::new();
        if o.emit_c.is_some() {
            bad.push("--emit-c（Xtensa 后端不生成 C）");
        }
        if o.run {
            bad.push("--run（Xtensa 镜像跑不到宿主上）");
        }
        if o.stats {
            bad.push("--stats（Xtensa 后端不出指令统计）");
        }
        if o.sign.is_some() {
            bad.push("--sign（Xtensa 没有签名块）");
        }
        if o.boot_chain {
            bad.push("--boot-chain（S3 的二级引导属 docs/23 §7.4）");
        }
        if !bad.is_empty() {
            eprintln!(
                "error[E8003]: Xtensa 目标不支持这些选项：{}",
                bad.join("、")
            );
            return ExitCode::from(2);
        }
        let dir = build_dir_of(&o, &info);
        if let Err(e) = std::fs::create_dir_all(&dir) {
            eprintln!("错误：无法创建 {}：{e}", dir.display());
            return ExitCode::from(3);
        }
        return finish_xtensa_build(
            &dir,
            &lowered.program,
            info.chip_pkg_dir.as_deref(),
            info.image_esp.as_ref(),
            &map,
            o.partitions.as_deref(),
        );
    }
    // 2) 生成 C
    let emitted = zl_cgen::emit(
        &lowered.program,
        &zl_cgen::Options {
            target: o.target,
            ticks: o.ticks,
            release: o.release,
            tests: o.test_mode,
            clock: info.clock,
            chip_registers: info.chip_dir.is_some(),
            // `busy_wait_us` 的真机实现归芯片包：**按 drivers.h 有没有声明 `zl_delay_us`
            // 判断**（这是芯片包自己的能力声明，不是 cgen 猜的）。没有就在生成的 C 里
            // `#error` 点名，不留到链接期。
            chip_delay_us: info
                .chip_dir
                .as_deref()
                .and_then(|d| std::fs::read_to_string(d.join("drivers.h")).ok())
                .is_some_and(|t| t.contains("zl_delay_us")),
            // 微秒时基同理（`us_now()` / `us_since()` / `Timer.Capture`）：**按芯片包
            // drivers.h 有没有声明 `zl_chip_us_now` 判断**。没有就在生成的 C 里 `#error`
            // 点名（与 `busy_wait_us` 那条完全同一条先例），不留到链接期。
            //
            // 判据用**芯片钩子的名字**（`zl_chip_us_now`）而不是语言层符号
            // （`zl_us_now`）：后者是 cgen 的 glue 自己发的，拿它当"芯片实现了没有"的
            // 判据会恒真（glue 一写就自证）。
            chip_us_now: info
                .chip_dir
                .as_deref()
                .and_then(|d| std::fs::read_to_string(d.join("drivers.h")).ok())
                .is_some_and(|t| t.contains("zl_chip_us_now")),
            // 开漏输出同理：**按芯片包 drivers.h 有没有声明 `zl_gpio_init_pin_od` 判断**
            // （芯片包自己的能力声明，不是 cgen 猜的）。没有就 `#error` 点名，绝不退推挽。
            // WiFi HAL 同理：**按芯片包 drivers.h 有没有 `ZL_WIFI_OK`（具名错误码表）判断**。
            // 没有就 `#error` 点名（与 `zl_delay_us` / `zl_gpio_init_pin_od` 同一条先例），
            // 不留到链接期 `undefined symbol: zl_wifi_scan`。
            chip_wifi: info
                .chip_dir
                .as_deref()
                .and_then(|d| std::fs::read_to_string(d.join("drivers.h")).ok())
                .is_some_and(|t| t.contains("ZL_WIFI_OK")),
            // 蓝牙 / 802.15.4 同理，但**各自一个判据**：三件射频是不同的硬件能力，
            // 一颗芯片可以只有其中两件（C3 有 BT 没有 802.15.4，C6 三件都有）。
            // 合成一个开关会让"C3 上写 Ieee802154"变成链接期错误而不是编译期点名。
            chip_bt: info
                .chip_dir
                .as_deref()
                .and_then(|d| std::fs::read_to_string(d.join("drivers.h")).ok())
                .is_some_and(|t| t.contains("ZL_BT_OK")),
            chip_ieee802154: info
                .chip_dir
                .as_deref()
                .and_then(|d| std::fs::read_to_string(d.join("drivers.h")).ok())
                .is_some_and(|t| t.contains("ZL_IEEE802154_OK")),
            // Zigbee 同理：判据是芯片包 `drivers.h` 有没有 `ZL_ZIGBEE_OK`。
            // 一颗芯片有 802.15.4 射频**不等于**有 Zigbee 协议栈（射频是底座、栈是另一层），
            // 所以这一族必须单独一个开关 —— 否则"C6 上写 Zigbee"会看起来像"永远支持"。
            chip_zigbee: info
                .chip_dir
                .as_deref()
                .and_then(|d| std::fs::read_to_string(d.join("drivers.h")).ok())
                .is_some_and(|t| t.contains("ZL_ZIGBEE_OK")),
            // Thread 同理：判据是芯片包 `drivers.h` 有没有 `ZL_THREAD_OK`。
            // **与 `chip_zigbee` 分开**：Zigbee 与 Thread 是两条独立的协议栈（ZBOSS /
            // OpenThread），一颗芯片可以有 802.15.4 射频而两条栈都没有（C3），
            // 也可以只有其中一条。合成一个开关会让"C6 上写 Thread"看起来像"永远支持"。
            chip_thread: info
                .chip_dir
                .as_deref()
                .and_then(|d| std::fs::read_to_string(d.join("drivers.h")).ok())
                .is_some_and(|t| t.contains("ZL_THREAD_OK")),
            chip_open_drain: info
                .chip_dir
                .as_deref()
                .and_then(|d| std::fs::read_to_string(d.join("drivers.h")).ok())
                .is_some_and(|t| t.contains("zl_gpio_init_pin_od")),
            // 逐字节接收（`Uart.read()`）同理：**按芯片包 drivers.h 有没有
            // `zl_uart_rx_init_pin` 判断**（芯片包自己的能力声明）。有 ⇒ 程序真的读串口时
            // 开 RX 中断 + 128 B 环；没有 ⇒ 保持轮询（行为不变，生成 C 里有注释点名）。
            chip_uart_rx: info
                .chip_dir
                .as_deref()
                .and_then(|d| std::fs::read_to_string(d.join("drivers.h")).ok())
                .is_some_and(|t| t.contains("zl_uart_rx_init_pin")),
            chip_name: info.chip_name.clone(),
            // 芯片包的 **ADC 事实**（`chip.toml` 的 `[adc]` 段，task-41 定稿的 schema）：
            // `zl-cgen` 刻意不依赖 `zl-pkg`，所以在这里把 `zl_pkg::ChipAdc` 映射成纯数据
            //（`zl_cgen::AdcFacts`）。cgen 用它做**声明级校验**：`Adc(resolution_bits = …)`
            // 等于该芯片硬件位数才合法、`continuous = true` 的点名理由也按事实措辞。
            // 没芯片包 / 芯片包没 `[adc]` 段 ⇒ `None`（= "没有 ADC 事实"，仍旧点名）。
            //
            // 只在这一处映射（不改 `BuildInfo`）：代价是构建期多一次几 KB 的 TOML 解析，
            // 换来"事实只有一个来源（`load_chip`）"、不在构建路径里再抄一份 ChipAdc。
            chip_adc: info
                .chip_pkg_dir
                .as_deref()
                .and_then(|d| zl_pkg::load_chip(d).ok())
                .and_then(|c| c.adc)
                .map(|a| zl_cgen::AdcFacts {
                    resolution_bits: a.resolution_bits,
                    raw_align_right: a.raw_align.map(|r| r == zl_pkg::AdcRawAlign::Right),
                    continuous: a.continuous,
                    max_clock_hz: a.max_clock_hz,
                    // task-47 起的两组键：硬件"可编程分辨率" vs 本包驱动"实现没实现"。
                    // cgen 用 `resolution_driver`/`continuous_driver` 决定**生成 _ex 调用还是点名**，
                    // 缺键（None）= 驱动没实现/没取证 ⇒ 点名，不许假装支持。
                    resolution_programmable: a.resolution_programmable,
                    resolution_driver: a.resolution_driver,
                    continuous_driver: a.continuous_driver,
                }),
            // 芯片包的 **PWM 驱动事实**（`chip.toml` 的 `[pwm]` 段，task-53）：同样只在这一处
            // 从 `zl_pkg::ChipPwm` 映射成 `zl_cgen::PwmFacts`。cgen 用 `invert_driver` 决定
            // `Pwm(invert = true)` 是**生成 `zl_pwm_init_pin_ex`** 还是 `E8002` 点名；
            // 缺键（None）= 驱动没实现/没取证 ⇒ 点名，不许假装支持。
            chip_pwm: info
                .chip_pkg_dir
                .as_deref()
                .and_then(|d| zl_pkg::load_chip(d).ok())
                .and_then(|c| c.pwm)
                .map(|p| zl_cgen::PwmFacts {
                    invert_hw: p.invert_hw,
                    invert_driver: p.invert_driver,
                }),
            irqs: o.irqs.clone(),
            // 宿主档没有中断控制器：它的 `--irq` 注入按"声明序"，所以这里传空。
            // 真机档必须用芯片的中断号（与向量表/陷阱入口同一个来源）。
            irq_numbers: if o.target == zl_rt::Target::Host {
                Vec::new()
            } else {
                parse_irq_numbers(info.chip_dir.as_deref())
            },
        },
    );
    if !emitted.diagnostics.is_empty() {
        print!("{}", zl_diag::render_text(&emitted.diagnostics, &map));
        return ExitCode::from(1);
    }

    // 3) 落盘
    let dir = build_dir_of(&o, &info);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("错误：无法创建 {}：{e}", dir.display());
        return ExitCode::from(3);
    }
    let main_c = dir.join("main.c");
    if let Err(e) = std::fs::write(&main_c, &emitted.source) {
        eprintln!("错误：无法写入 {}：{e}", main_c.display());
        return ExitCode::from(3);
    }
    // 落盘运行时文件：**同一套策略**（`SoftDivPlan`）决定要不要带软除法 ——
    // 判定发生在 `finish_bare_build` 里，这里调**同一个入口**
    //（以前这里把三个输入又组装了一遍，是"两处各判一次"的形状）。
    let plan_isa = o.isa.as_ref().or(info.isa.as_ref());
    let bare_arch = bare_arch_of(plan_isa);
    let rfs = soft_div_plan_for(plan_isa, uses_div_of(&lowered.program)).runtime_files();
    for (name, content) in o.target.runtime_files_for(bare_arch, rfs) {
        if let Err(e) = std::fs::write(dir.join(name), content) {
            eprintln!("错误：无法写入运行时 {name}：{e}");
            return ExitCode::from(3);
        }
    }
    // ── 运行时静态缓冲按**这颗芯片的 RAM 与引脚数**缩放（docs/07 §6、docs/17 §21.4）──
    //
    // 规则只在 `zl_rt::RuntimeBudget` 里（ram_len / [pin.*] 条数 / 本程序句柄数 ⇒ 通道数），
    // 这里只把它写成构建目录里的 `zl_chip_budget.h`：`zl_rt_bare.c` 用 `__has_include` 引它
    //（`-I dir` 已经在编译参数里），于是**运行时的缓冲按芯片事实开**，不用改 cgen、
    // 也不用往 `zl_rt.h` 里塞芯片常量。大 RAM 芯片算出历史的 32 通道 ⇒ F103 / RP2040 /
    // ESP32-C3 的静态 RAM 数字**逐字节不变**。
    //
    // **必须写在缓存键之前**（`build_cache_key` 会把目录里所有 `.c`/`.h` 算进键）：
    // 写在编译阶段的话，第一次键里没有它、第二次有 ⇒ 永远不命中（`linker.ld` 那段注释
    // 记的就是同一个坑）。
    if o.target == zl_rt::Target::ThumbV7m {
        let mem = info.memory.unwrap_or(zl_rt::STM32F103C8T6);
        // 逐字节接收（`Uart.read()`）会多开 128 B/通道的 RX 环（见 `zl_rt::RuntimeBudget`）。
        // 判据与编译 `-DZL_HAS_UART_RX_RING=1` 的那处**同一个**：程序真的读 && 芯片包声明了钩子。
        let budget =
            zl_rt::RuntimeBudget::of(mem.ram_len, info.chip_pins, lowered.program.periphs.len())
                .with_uart_rx_ring(
                    lowered.program.uses_uart_read()
                        && info
                            .chip_dir
                            .as_deref()
                            .and_then(|d| std::fs::read_to_string(d.join("drivers.h")).ok())
                            .is_some_and(|t| t.contains("zl_uart_rx_init_pin")),
                );
        if let Err(e) = std::fs::write(dir.join("zl_chip_budget.h"), budget.header()) {
            eprintln!("错误：无法写入运行时预算头 zl_chip_budget.h：{e}");
            return ExitCode::from(3);
        }
        if budget.lanes < zl_rt::RuntimeBudget::FULL_LANES {
            // 只在**真的缩了**的时候说一句：这行数字是 E9120 那类"误报容量不足"的解释。
            println!(
                "运行时静态缓冲：按芯片 RAM {} B 与 {} 个引脚缩到 {} 通道\
                 （uart_buf {}×{} B + GPIO 记账 4×{}×4 B ≈ {} B；大 RAM 芯片仍是 {} 通道）",
                budget.ram_len,
                budget.pins,
                budget.lanes,
                budget.lanes,
                zl_rt::ZL_UART_LINE_MAX,
                budget.lanes,
                budget.static_bytes(),
                zl_rt::RuntimeBudget::FULL_LANES,
            );
        }
    }
    if let Some(path) = &o.emit_c {
        if let Err(e) = std::fs::write(path, &emitted.source) {
            eprintln!("错误：无法写入 {path}：{e}");
            return ExitCode::from(3);
        }
        println!("已生成 {path}");
    }

    // 4) 调用 C 编译器
    let cc = o.cc.clone().unwrap_or_else(|| match o.target {
        zl_rt::Target::Host => "cc".to_string(),
        // clang 本身就是交叉编译器（用 `--target=` 指定三元组）
        zl_rt::Target::ThumbV7m => {
            if cc_available("arm-none-eabi-gcc") {
                "arm-none-eabi-gcc".to_string()
            } else {
                "cc".to_string()
            }
        }
    });
    if !cc_available(&cc) {
        eprintln!("error[E8001]: 找不到 C 编译器 `{cc}`\n  = 提示：用 --cc 指定，或安装目标工具链");
        return ExitCode::from(3);
    }
    let exe = match &o.out {
        Some(p) => PathBuf::from(p),
        None => match o.target {
            zl_rt::Target::Host => dir.join("app"),
            zl_rt::Target::ThumbV7m => dir.join("app.elf"),
        },
    };
    // 3.5) 构建缓存：源码与选项没变就跳过编译/链接，直接复用上次产物。
    //      `--stats`（要跑解释器）与 `--emit-c`（要的是源码）不走缓存。
    let exe_paths: Vec<PathBuf> = match o.target {
        zl_rt::Target::Host => vec![exe.clone()],
        zl_rt::Target::ThumbV7m => vec![exe.clone(), exe.with_extension("bin")],
    };
    let key_path = dir.join("build-key.txt");
    let backend_name = match backend {
        Backend::Clang => "clang",
        Backend::Zl => "zl",
        // AVR / Xtensa 在生成 C 之前就分流了，走不到这里；写出来是为了让 `match` 保持穷尽
        Backend::Avr => "avr",
        Backend::Xtensa => "xtensa",
    };
    // 指令集：命令行 `--target` 优先，其次芯片包 `[chip] target`，最后退回 M3。
    // **在缓存判定之前**算出来 —— 缓存命中时那条路径也要给出同一份资源报告与同一个架构。
    let isa_all = o
        .isa
        .clone()
        .or_else(|| info.isa.clone())
        .or_else(|| zl_pkg::target::builtin_target("zhul/cortex-m3"));
    let arch = bare_arch_of(isa_all.as_ref());
    // 清单里记的目标档（`--sign` 用；只给人核对，不参与校验）
    let target_label = match o.target {
        zl_rt::Target::Host => "host".to_string(),
        zl_rt::Target::ThumbV7m => isa_all
            .as_ref()
            .map(|t| t.name.clone())
            .unwrap_or_else(|| "thumbv7m-none-eabi".to_string()),
    };
    let mut variant = format!("{backend_name}/{:?}/release={}", o.target, o.release);
    // `--boot-chain` 的产物也进缓存键：同一个 ELF 配不同引导产物是两个产物
    //（换了二级引导/改了偏移却复用旧合并镜像，就是"能烧但跑不起来"的经典来源）
    let chain = BootChainRequest {
        enabled: o.boot_chain,
        bootloader: o.bootloader.clone(),
        manifest: zl_pkg::find_manifest(Path::new(&o.file)),
        partitions: o.partitions.clone(),
    };
    // `--partitions` 只有产出分区表的构建才有意义：S3（走上面的 Xtensa 分支）或 C3 的
    // `--boot-chain`。走到这里的 C 目标如果只给 `--partitions` 而不给 `--boot-chain`，
    // 静默忽略就是"用户以为改了分区表、产物里却没有"——必须点名。
    if chain.partitions.is_some() && !chain.enabled {
        eprintln!(
            "error[E8003]: `--partitions` 需要配合 `--boot-chain`（C 目标的合并镜像）或 \
             `espressif/xtensa-lx7` 目标（S3 直接产出 partitions.bin）；当前构建两者都没有，\
             选项会被忽略，所以这里拒绝"
        );
        return ExitCode::from(2);
    }
    if chain.enabled {
        variant.push_str(&format!(
            "/chain={}/partitions={}",
            chain.bootloader.as_deref().unwrap_or("cache"),
            chain.partitions.as_deref().unwrap_or("default")
        ));
    }
    if o.target == zl_rt::Target::ThumbV7m {
        // 内存事实与**架构**进键：链接脚本、向量表、启动文件都按它们生成，改了就必须重编
        //（不能指望"生成的 .ld 也被哈希"——那只覆盖写到文件之后的情况）
        let m = info.memory.unwrap_or(zl_rt::STM32F103C8T6);
        variant.push_str(&format!(
            "/mem={:08X}:{}:{:08X}:{}",
            m.flash_origin, m.flash_len, m.ram_origin, m.ram_len
        ));
        variant.push_str(&format!("/arch={:?}", arch));
        // 引导契约也进键：二级引导槽位/IMAGE_DEF 段都改链接脚本（改脚本不重编就会
        // 复用一个"预留了槽位却没补 blob"的旧产物）。数值来自芯片包，所以也把
        // `[boot.rp]` 的 boot2 长度与 IMAGE_DEF 字节一起进键。
        variant.push_str(&format!(
            "/boot={}:{}:{}",
            info.boot.layout.name(),
            info.boot.stage2_sha256.as_deref().unwrap_or("-"),
            info.boot_rp
                .as_ref()
                .map(|rp| format!("{}:{:?}", rp.boot2_len, rp.image_def))
                .unwrap_or_default()
        ));
    }
    let variant = variant;
    // 编译选项进缓存键：同一个 C 配不同选项是两个产物（见 build_cache_key 的说明）
    // 凭据（WiFi SSID/密码）从**环境变量**来，编成 `-D` 交给 C：它们不进生成的 C 源文件，
    // 所以必须单独进缓存键（换了 SSID 再构建却复用旧固件 = "怎么连的还是上一个网"）。
    let wifi_defs = wifi_credential_defines();
    let mut cflags_owned: Vec<String> =
        zl_rt::c_opt_flags(o.release, o.target == zl_rt::Target::ThumbV7m)
            .iter()
            .map(|s| s.to_string())
            .collect();
    cflags_owned.extend(wifi_defs.iter().cloned());
    let cflags: Vec<&str> = cflags_owned.iter().map(|s| s.as_str()).collect();
    let key = build_cache_key(&dir, &cc, &variant, &cflags);
    // 自研后端不经 C 工具链（构建本身只要几十毫秒），缓存对它没有收益，
    // 却会改变输出（它打印 ELF 段与符号表）——所以只给走 C 编译器的路径用缓存。
    let cache_applies = !(o.target == zl_rt::Target::ThumbV7m && backend == Backend::Zl);
    let usable = cache_applies
        && !o.rebuild
        && !o.stats
        && o.emit_c.is_none()
        && std::fs::read_to_string(&key_path).ok().as_deref() == Some(key.as_str())
        && exe_paths.iter().all(|p| p.is_file())
        // 真机档的资源报告是从 `.o` 导出的：目标文件不在了就不算命中（宁可重编）
        && (o.target != zl_rt::Target::ThumbV7m
            || std::fs::read_dir(&dir)
                .map(|rd| {
                    rd.flatten()
                        .any(|e| e.path().extension().and_then(|x| x.to_str()) == Some("o"))
                })
                .unwrap_or(false));
    if usable {
        println!("构建缓存命中：生成的 C 与编译选项都没变，跳过编译与链接");
        for p in &exe_paths {
            println!("  复用 {}", p.display());
        }
        // 报告是从 `.o` 导出的（就在构建目录里），所以命中时也能给出同一份报告 ——
        // 用户与测试都预期它存在，不能因为走了缓存就少一块输出。
        if o.target == zl_rt::Target::ThumbV7m {
            // 缓存命中时 `.elf`/`.bin` 是复用的 —— 另外两种格式也要确保在
            //（可能是旧版本构建留下的目录，那时还没有 hex/sym）
            if let Err(e) =
                ensure_extra_artifacts(&exe, info.memory.unwrap_or(zl_rt::STM32F103C8T6))
            {
                eprintln!("{e}");
                return ExitCode::from(3);
            }
            // 缓存命中那条路：入口集合与首次构建**同一处判定**
            let idf_used =
                read_idf_vendor(info.chip_dir.as_deref(), Some(&lowered.program)).is_some();
            let hit_roots: Vec<String> = if idf_used {
                vec!["main".to_string()]
            } else {
                Vec::new()
            };
            if let Err(e) = bare_report(
                &dir,
                &lowered.program,
                info.memory.unwrap_or(zl_rt::STM32F103C8T6),
                info.chip_name.as_deref(),
                isa_all.as_ref(),
                arch,
                &hit_roots,
                idf_used,
            ) {
                eprintln!("{e}");
                return ExitCode::from(3);
            }
            // 多产出的镜像种类也要在**缓存命中**时补齐：`.elf` 是复用的，镜像可能来自
            // 旧版本的构建目录（那时还没有这项）。从复用的 ELF 重新打包即可（很快）。
            if let Some(img_cfg) = info.image_esp.as_ref() {
                match std::fs::read(&exe) {
                    Ok(elf) => {
                        if let Err(e) = make_image_artifact(&elf, img_cfg, &exe, idf_used) {
                            eprintln!("错误：{e}");
                            return ExitCode::from(3);
                        }
                        if chain.enabled
                            && let Err(e) = make_boot_chain_artifacts(
                                &elf,
                                info.chip_name.as_deref(),
                                info.chip_dir.as_deref(),
                                info.memory.unwrap_or(zl_rt::STM32F103C8T6),
                                chain.manifest.as_deref(),
                                chain.bootloader.as_deref(),
                                chain.partitions.as_deref(),
                                &exe,
                                idf_used,
                            )
                        {
                            eprintln!("error[E8004]: {e}");
                            return ExitCode::from(3);
                        }
                    }
                    Err(e) => {
                        eprintln!("错误：读取 {} 失败：{e}", exe.display());
                        return ExitCode::from(3);
                    }
                }
            }
        }
        println!("（要重新编译：`zl build --rebuild`）");
        if let Err(code) = sign_if_needed(&o, &exe, &target_label) {
            return code;
        }
        if o.run {
            match Command::new(&exe).status() {
                Ok(st) => return ExitCode::from(st.code().unwrap_or(3) as u8),
                Err(e) => {
                    eprintln!("错误：无法运行 {}：{e}", exe.display());
                    return ExitCode::from(3);
                }
            }
        }
        return ExitCode::SUCCESS;
    }

    let mut cmd = Command::new(&cc);
    // 真机档：自研后端直接产机器码；否则编译 C（分别编译三个源文件 + ELF 检查 + 资源报告）
    if o.target == zl_rt::Target::ThumbV7m && backend == Backend::Zl {
        // 自研后端只发 **Thumb-2**。M0/M0+ 没有 Thumb-2，发了就是跑不起来的机器码 ——
        // 宁可在这里明确拒绝，也不要产出「能构建、上板即 HardFault」的固件。
        if let Some(t) = &isa_all {
            if !t.thumb2 {
                print!(
                    "{}",
                    zl_diag::render_text(
                        &[Diagnostic::new("E8002").arg(
                            "what",
                            format!(
                                "指令集 {}：自研后端只发 Thumb-2，而它没有 Thumb-2；请用 --backend clang（默认），或在自研后端里支持该指令集",
                                t.describe()
                            )
                        )],
                        &SourceMap::new()
                    )
                );
                return ExitCode::from(1);
            }
        }
        let code = finish_native_build(
            &dir,
            &exe,
            &lowered.program,
            info.clock.map(|c| c.1).unwrap_or(0),
            info.chip_dir.as_deref(),
            o.stats,
            (&key_path, &key),
        );
        if code == ExitCode::SUCCESS
            && let Err(c) = sign_if_needed(&o, &exe, &target_label)
        {
            return c;
        }
        return code;
    }
    if o.target == zl_rt::Target::ThumbV7m {
        // 指令集已在上方解析（`isa_all`）—— 同一事实只解析一处
        let isa = isa_all;
        let code = finish_bare_build(
            &dir,
            &exe,
            &cc,
            &lowered.program,
            info.chip_dir.as_deref(),
            info.clock,
            o.release,
            isa,
            info.memory.unwrap_or(zl_rt::STM32F103C8T6),
            info.chip_name.as_deref(),
            info.image_esp.as_ref(),
            &info.boot,
            info.boot_rp.as_ref(),
            info.entry.as_ref(),
            &chain,
            &wifi_defs,
            (&key_path, &key),
        );
        if code == ExitCode::SUCCESS
            && let Err(c) = sign_if_needed(&o, &exe, &target_label)
        {
            return c;
        }
        return code;
    }
    cmd.arg("-std=gnu11")
        .arg("-Wall")
        .arg("-Wextra")
        .args(zl_rt::c_opt_flags(o.release, false))
        .arg("-fwrapv")
        // 凭据注入在**两档都同一处**（宿主档没有 wifi.c，但"同一个构建口径"比分档更少意外）
        .args(&wifi_defs);
    // 调试打印那部分运行时（行缓冲 + 丢弃计数）**只在程序真的用到 `dbg.*` 时**才编：
    // 判据是降级后的产物里还有没有 `Stmt::Dbg`（release 档已被整段剔除 ⇒ 这里自然为假）。
    if lowered.program.uses_dbg() {
        cmd.arg("-DZL_HAS_DBG=1");
    }
    // UART 丢弃计数：与 `ZL_HAS_DBG` 同一条取舍（只在用到时才编那部分运行时）
    if lowered.program.uses_uart_dropped() {
        cmd.arg("-DZL_HAS_UART_DROPPED=1");
    }
    cmd.arg("-I")
        .arg(&dir)
        .arg(&main_c)
        .arg(dir.join("zl_rt_host.c"));
    cmd.arg("-o").arg(&exe);
    let output = match cmd.output() {
        Ok(out) => out,
        Err(e) => {
            eprintln!("error[E8001]: 无法执行 `{cc}`：{e}");
            return ExitCode::from(3);
        }
    };
    if !output.status.success() {
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
        eprintln!("错误：C 编译失败（产物源码：{}）", main_c.display());
        return ExitCode::from(3);
    }

    let _ = std::fs::write(&key_path, &key); // 构建成功 → 记下缓存键
    if let Err(code) = sign_if_needed(&o, &exe, &target_label) {
        return code;
    }
    if o.run {
        match Command::new(&exe).status() {
            Ok(st) => return ExitCode::from(st.code().unwrap_or(3) as u8),
            Err(e) => {
                eprintln!("错误：无法运行 {}：{e}", exe.display());
                return ExitCode::from(3);
            }
        }
    }
    println!("已生成 {}（C 源码：{}）", exe.display(), main_c.display());
    ExitCode::SUCCESS
}

/// `zl fmt [--check|--stdout] <文件.zl>...`：复用 `zl-lsp` 的确定性格式化器。
///
/// 安全网：非 trivia token 序列不一致时拒绝写回并返回非零退出码（1）。
fn cmd_fmt(args: &[String]) -> ExitCode {
    let mut check_only = false;
    let mut to_stdout = false;
    let mut after_dashdash = false;
    let mut files: Vec<&str> = Vec::new();

    for arg in args {
        if !after_dashdash {
            match arg.as_str() {
                "--check" => {
                    check_only = true;
                    continue;
                }
                "--stdout" => {
                    to_stdout = true;
                    continue;
                }
                "--" => {
                    after_dashdash = true;
                    continue;
                }
                s if s.starts_with('-') => {
                    return usage_error(&format!("zl fmt 不认识选项 `{s}`"));
                }
                _ => {}
            }
        }
        files.push(arg.as_str());
    }

    if check_only && to_stdout {
        return usage_error("zl fmt 不能同时指定 --check 与 --stdout");
    }
    if files.is_empty() {
        return usage_error("zl fmt 需要至少一个 .zl 文件路径");
    }

    let mut has_diff = false;
    let mut failed = false;

    for raw_path in files {
        let path = Path::new(raw_path);
        let src = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("错误：无法读取 `{}`：{e}", path.display());
                failed = true;
                continue;
            }
        };

        match zl_lsp::features::format_checked(&src) {
            zl_lsp::features::FormatOutcome::TokenMismatch => {
                eprintln!(
                    "错误：`{}` 格式化前后 token 序列不一致，已拒绝写回",
                    path.display()
                );
                failed = true;
            }
            zl_lsp::features::FormatOutcome::Unchanged => {
                if to_stdout {
                    print!("{src}");
                }
            }
            zl_lsp::features::FormatOutcome::Formatted(formatted) => {
                if check_only {
                    eprintln!("需要格式化：{}", path.display());
                    has_diff = true;
                } else if to_stdout {
                    print!("{formatted}");
                } else if let Err(e) = std::fs::write(path, formatted) {
                    eprintln!("错误：无法写入 `{}`：{e}", path.display());
                    failed = true;
                }
            }
        }
    }

    if failed || has_diff {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// 解析项目入口文件：若传入目录，则依次查找 `src/main.zl` / `main.zl`。
fn resolve_entry_file(raw: &str) -> Result<PathBuf, String> {
    let p = Path::new(raw);
    if p.is_file() {
        return Ok(p.to_path_buf());
    }
    if p.is_dir() {
        for cand in ["src/main.zl", "main.zl"] {
            let c = p.join(cand);
            if c.is_file() {
                return Ok(c);
            }
        }
        return Err(format!(
            "目录 `{}` 下未找到 src/main.zl 或 main.zl",
            p.display()
        ));
    }
    Err(format!("路径 `{}` 不存在", p.display()))
}

/// 从真实工程加载并构建 `zl_hw::Netlist`。
fn build_hw_netlist(entry: &Path) -> Result<zl_hw::Netlist, String> {
    let entry_str = entry
        .to_str()
        .ok_or_else(|| format!("路径不是合法 UTF-8：{}", entry.display()))?;
    let project = zl_pkg::load_project(entry).map_err(|ds| {
        ds.iter()
            .map(|d| d.message().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    let chip_name = project
        .chip
        .as_ref()
        .map(|c| c.name.clone())
        .or_else(|| project.chip_packages.first().cloned())
        .unwrap_or_default();
    let board_name = project
        .deps
        .iter()
        .find(|m| m.path.to_string_lossy().contains("packages/board/"))
        .map(|m| m.package.clone())
        .unwrap_or_default();

    let mut map = SourceMap::new();
    let (_ds, lowered, _info) = compile_project(&mut map, entry_str, false, true)
        .map_err(|ds| zl_diag::render_text(ds.items(), &map))?;

    let periphs: Vec<zl_hw::PeriphPinInfo> = lowered
        .program
        .periphs
        .iter()
        .map(|p| zl_hw::PeriphPinInfo {
            name: p.name.clone(),
            kind: p.kind.clone(),
            pin: p.pin.map(|(port_idx, bit)| {
                let port_ch = (b'A'.saturating_add(port_idx)) as char;
                (port_ch, bit)
            }),
            open_drain: p.open_drain,
        })
        .collect();

    let mut nl = zl_hw::build_netlist_from_periphs(&chip_name, &board_name, None, &periphs);
    // 若工程根存在 `zl.toml`，读取其中的 `[hardware]` 段（io_voltage / pullup / waivers）
    if let Some(mut dir) = entry.parent().map(Path::to_path_buf) {
        loop {
            let manifest = dir.join("zl.toml");
            if manifest.is_file() {
                if let Ok(text) = std::fs::read_to_string(&manifest) {
                    let cfg = zl_hw::parse_hardware_toml(&text);
                    zl_hw::apply_hardware_config(&mut nl, &cfg);
                }
                break;
            }
            if !dir.pop() {
                break;
            }
        }
    }
    Ok(nl)
}

/// `zl hw check [--json] <文件或工程>` / `zl hw export <文件或工程> --out <目录>`。
fn cmd_hw(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("check") => {
            let mut json = false;
            let mut target: Option<&str> = None;
            for arg in &args[1..] {
                match arg.as_str() {
                    "--json" => json = true,
                    s if s.starts_with('-') => {
                        return usage_error(&format!("zl hw check 不认识选项 `{s}`"));
                    }
                    s => {
                        if target.is_some() {
                            return usage_error("zl hw check 一次只接受一个工程路径");
                        }
                        target = Some(s);
                    }
                }
            }
            let Some(raw) = target else {
                return usage_error("zl hw check 需要指定 .zl 文件或工程目录");
            };
            let entry = match resolve_entry_file(raw) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("错误：{e}");
                    return ExitCode::from(1);
                }
            };
            let nl = match build_hw_netlist(&entry) {
                Ok(nl) => nl,
                Err(e) => {
                    eprintln!("错误：构建硬件网表失败：\n{e}");
                    return ExitCode::from(1);
                }
            };
            let erc = zl_hw::run_erc(&nl);
            if json {
                print!("{}", erc.to_json());
            } else {
                print!("{}", erc.to_text());
            }
            if erc.is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Some("export") => {
            let mut out_dir: Option<PathBuf> = None;
            let mut target: Option<&str> = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--out" => {
                        i += 1;
                        let Some(d) = args.get(i) else {
                            return usage_error("zl hw export 的 --out 需要一个目录路径");
                        };
                        out_dir = Some(PathBuf::from(d));
                    }
                    s if s.starts_with('-') => {
                        return usage_error(&format!("zl hw export 不认识选项 `{s}`"));
                    }
                    s => {
                        if target.is_some() {
                            return usage_error("zl hw export 一次只接受一个工程路径");
                        }
                        target = Some(s);
                    }
                }
                i += 1;
            }
            let (Some(raw), Some(out_dir)) = (target, out_dir) else {
                return usage_error("用法：zl hw export <文件或工程> --out <目录>");
            };
            let entry = match resolve_entry_file(raw) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("错误：{e}");
                    return ExitCode::from(1);
                }
            };
            let nl = match build_hw_netlist(&entry) {
                Ok(nl) => nl,
                Err(e) => {
                    eprintln!("错误：构建硬件网表失败：\n{e}");
                    return ExitCode::from(1);
                }
            };
            let erc = zl_hw::run_erc(&nl);
            if let Err(e) = zl_hw::export_handoff(&nl, &erc, &out_dir) {
                eprintln!("错误：导出硬件交接物失败：{e}");
                return ExitCode::from(1);
            }
            println!(
                "已导出硬件交接物到 {}（ERC: {} errors, {} warnings）",
                out_dir.display(),
                erc.error_count(),
                erc.warning_count()
            );
            ExitCode::SUCCESS
        }
        _ => usage_error("用法：zl hw check [--json] <路径> ｜ zl hw export <路径> --out <目录>"),
    }
}

/// `zl sim run <文件.zl> [--stats] [--ms <N>] [--max-steps <N>]`：运行 `zl-sim` 确定性 MIR 解释器。
fn cmd_sim(args: &[String]) -> ExitCode {
    if args.first().map(String::as_str) != Some("run") {
        return usage_error("用法：zl sim run <文件.zl> [--stats] [--ms <N>] [--max-steps <N>]");
    }
    let mut show_stats = false;
    let mut opts = zl_sim::SimOptions::default();
    let mut target: Option<&str> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--stats" => show_stats = true,
            "--ms" => {
                i += 1;
                let Some(v) = args.get(i).and_then(|s| s.parse::<u64>().ok()) else {
                    return usage_error("zl sim run 的 --ms 需要非负整数（毫秒）");
                };
                opts.virtual_ms = v;
            }
            "--max-steps" => {
                i += 1;
                let Some(v) = args.get(i).and_then(|s| s.parse::<u64>().ok()) else {
                    return usage_error("zl sim run 的 --max-steps 需要正整数");
                };
                opts.max_steps = v;
            }
            s if s.starts_with('-') => {
                return usage_error(&format!("zl sim run 不认识选项 `{s}`"));
            }
            s => {
                if target.is_some() {
                    return usage_error("zl sim run 一次只接受一个 .zl 文件");
                }
                target = Some(s);
            }
        }
        i += 1;
    }

    let Some(raw) = target else {
        return usage_error("zl sim run 需要指定 .zl 文件路径");
    };
    let entry = match resolve_entry_file(raw) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("错误：{e}");
            return ExitCode::from(1);
        }
    };
    let Some(entry_str) = entry.to_str() else {
        eprintln!("错误：路径不是合法 UTF-8：{}", entry.display());
        return ExitCode::from(1);
    };

    let mut map = SourceMap::new();
    let (_ds, lowered, _info) = match compile_project(&mut map, entry_str, false, true) {
        Ok(ok) => ok,
        Err(ds) => {
            eprint!("{}", zl_diag::render_text(ds.items(), &map));
            return ExitCode::from(1);
        }
    };

    let outcome = zl_sim::run_mir_with(&lowered.program, opts);
    for line in &outcome.trace {
        println!("{line}");
    }
    if show_stats {
        println!(
            "stats: steps={} max_stack_depth={} virtual_time_ms={}",
            outcome.steps, outcome.max_stack_depth, outcome.virtual_time_ms
        );
        for (k, v) in &outcome.state {
            println!("state.{k}={v:?}");
        }
    }

    match outcome.exit {
        zl_sim::SimExit::Ok | zl_sim::SimExit::Return(_) => ExitCode::SUCCESS,
        zl_sim::SimExit::Unsupported(reason) => {
            eprintln!("error: 仿真能力不支持：{reason}");
            ExitCode::from(5)
        }
        zl_sim::SimExit::Trap(msg) => {
            eprintln!("error: 仿真 trap：{msg}");
            ExitCode::from(1)
        }
        zl_sim::SimExit::Panic(msg) => {
            eprintln!("error: 仿真 panic：{msg}");
            ExitCode::from(1)
        }
        zl_sim::SimExit::StepLimitExceeded => {
            eprintln!("error: 仿真步数超过上限 {}", opts.max_steps);
            ExitCode::from(1)
        }
    }
}

fn kind_name(k: zl_syntax::SyntaxKind) -> &'static str {
    // 只用于概览输出；需要精确名字时用 --dump
    match k {
        zl_syntax::SyntaxKind::ImportDecl => "ImportDecl",
        zl_syntax::SyntaxKind::TypeDecl => "TypeDecl",
        zl_syntax::SyntaxKind::ConstDecl => "ConstDecl",
        zl_syntax::SyntaxKind::StateDecl => "StateDecl",
        zl_syntax::SyntaxKind::FnDecl => "FnDecl",
        zl_syntax::SyntaxKind::PeriphDecl => "PeriphDecl",
        zl_syntax::SyntaxKind::PinDecl => "PinDecl",
        zl_syntax::SyntaxKind::EveryTask => "EveryTask",
        zl_syntax::SyntaxKind::AfterTask => "AfterTask",
        zl_syntax::SyntaxKind::InterruptDecl => "InterruptDecl",
        zl_syntax::SyntaxKind::EventDecl => "EventDecl",
        zl_syntax::SyntaxKind::TestDecl => "TestDecl",
        zl_syntax::SyntaxKind::ErrorNode => "ErrorNode",
        _ => "Other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_ok_source() {
        let (out, code) = check_source("a.zl", "type T = A | B\n", false);
        assert_eq!(code, 0);
        assert!(out.contains("无问题"), "{out}");
    }

    #[test]
    fn check_reports_and_exit_code() {
        let (out, code) = check_source("a.zl", "type = 1\n", false);
        assert_eq!(code, 1);
        assert!(out.contains("error[E1000]"), "{out}");
        assert!(out.contains("a.zl:1:6"), "{out}");
    }

    #[test]
    fn check_runs_semantic_checks() {
        // 语法正确、语义错误：字面量超出 u8 范围
        let (out, code) = check_source("a.zl", "fn f() { let x: u8 = 300 }\n", false);
        assert_eq!(code, 1);
        assert!(out.contains("error[E4001]"), "{out}");
        // 语义正确的示例
        let ok = "type P = A | B\nstate S = {\n  p: P = A\n}\n";
        let (out2, code2) = check_source("a.zl", ok, false);
        assert_eq!(code2, 0, "{out2}");
    }

    #[test]
    fn check_json_shape() {
        let (out, code) = check_source("a.zl", "let x = @\n", true);
        assert_eq!(code, 1);
        assert!(out.contains("\"schemaVersion\":\"1.0\""), "{out}");
        assert!(out.contains("\"code\":\"E1000\""), "{out}");
        assert!(out.contains("\"exitCode\":1"), "{out}");
        assert_eq!(out.matches('{').count(), out.matches('}').count());
    }

    #[test]
    fn parse_summary_counts_items() {
        let (out, code) = parse_summary("a.zl", "type T = A | B\nfn f() { }\n", false);
        assert_eq!(code, 0);
        assert!(out.contains("2 个顶层项"), "{out}");
        assert!(out.contains("TypeDecl FnDecl"), "{out}");
    }

    #[test]
    fn explain_known_and_unknown() {
        let t = explain_text("E3007").expect("应有解释");
        assert!(t.contains("error"), "{t}");
        assert!(t.contains("04 §8"), "{t}");
        assert!(explain_text("E9999").is_none());
    }

    #[test]
    fn diagnostics_convert_from_syntax_errors() {
        let (_, p, ds) = analyze("a.zl", "type = 1\n");
        assert_eq!(ds.len(), p.errors.len());
        assert_eq!(ds.items()[0].code(), "E1000");
        assert!(!ds.items()[0].notes().is_empty()); // 期望/实际 说明
    }
}
