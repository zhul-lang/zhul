//! **NMEA 协议库 + GNSS 模块驱动**（GPS / 北斗）的验收：**全部无硬件**。
//!
//! 两个包（`spec/capabilities.json` 的 `pkg.nmea` / `pkg.driver-gps` 指向本文件）：
//!
//! * `zhul/nmea`（`kind = "lib"`，纯解析）：帧层（`$…*hh<CR><LF>`、XOR 校验、四相状态机）、
//!   字段层（按逗号切、**不截断**）、数值层（十进制/定点/`hhmmss.ss`/`ddmmyy`/`ddmm.mmmm`），
//!   以及 GGA / RMC / GSA / GSV 的语义记录。**talker 不参与类型判定** —— `GP`/`GN`/`BD`/`GB`
//!   同一套字段，这就是"GPS 与北斗共用同一个解析器"的落点。
//! * `zhul/gps`（`kind = "driver"`，模块封装，共用于 u-blox NEO-6M 与中科微 ATGM336H）：
//!   逐字节 `feed` + 语义 `Fix` + `position()`（有效/无解/超时三态，**超时不给旧坐标**）。
//!
//! 本文件一次跑四件事：
//!   ① 两个包**自带的 `test` 块**（宿主档真跑）：条数 + 逐条输出；
//!   ② 示例 `examples/gps-uart` 的宿主档断言（`FakeUart` 回放真实抓包、分片注入、
//!      超时判据、无定位），**不需要模块、不需要天线**；
//!   ③ 真机档（`thumbv7m-none-eabi` / st/stm32f103c8t6）出 ELF：`zl_link::parse_elf` 断言
//!      **未定义符号 0 个**、两个包的符号真的链进产物（不是"编译过、链接时被 gc 光"）；
//!   ④ 有 `llvm-nm` / `llvm-size` 时**用外部工具再核一遍**（`llvm-nm -u` 必须为空），
//!      并把 `.text`/`.data`/`.bss` 的实际数字写进断言消息（无工具则明确跳过，不静默）。
//!
//! **未验证**：真模块、真天线、真天空 —— 上面的断言只证明"字节 → 语义"、"生成物"、
//! "链接产物"三件事；卫星能不能定上位是另一回事（两个包的 SOURCE 里都逐条列了未验证项）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 跑一个包的 `zl test`，断言**全过**且条数正好是 `tests`，并要求这些行出现在输出里
/// （`lines` 是"这次到底断言了什么"的可读证据：测试名里写着期望值）。
fn check_pkg(dir: &Path, entry: &str, tests: usize, lines: &[&str]) {
    let (ok, out) = run(dir, &["test", entry]);
    assert!(
        ok,
        "{entry} 的 `zl test` 应全过：\n{}",
        out.lines().take(60).collect::<Vec<_>>().join("\n")
    );
    assert!(
        out.contains(&format!("全部 {tests} 个测试通过")),
        "{entry} 应有 {tests} 个测试全过：\n{out}"
    );
    for line in lines {
        assert!(
            out.contains(line),
            "{entry} 的输出里缺少这行证据：\n  期望：{line}\n实际：\n{out}"
        );
    }
}

/// 真机档构建 + ELF 断言；返回生成的 C 与 ELF 路径。
fn build_elf(
    root: &Path,
    example: &str,
    slug: &str,
    emit_name: &str,
    symbols: &[&str],
) -> (String, PathBuf) {
    let emit = root.join("target/zl-e2e").join(emit_name);
    std::fs::create_dir_all(emit.parent().expect("父目录")).expect("建目录");
    let (ok, out) = run(
        root,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            emit.to_str().expect("路径"),
            &format!("{example}/src/main.zl"),
        ],
    );
    assert!(ok, "{example} 的真机档应构建成功：\n{out}");
    let elf = root.join("target/zl-build").join(slug).join("app.elf");
    assert!(elf.is_file(), "没有产物 ELF：{}", elf.display());
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "{example} 的产物里有未定义符号：{:?}",
        obj.undefined
    );
    for symbol in symbols {
        assert!(
            obj.symbols.contains_key(*symbol),
            "{example} 的产物里没有 `{symbol}`；符号表前 30 个：{:?}",
            obj.symbols.keys().take(30).collect::<Vec<_>>()
        );
    }
    assert!(
        obj.symbols.contains_key("SysTick_Handler"),
        "{example} 的产物里没有 SysTick_Handler"
    );
    // 资源：`state` 里必须真的留出 Line(96) + St(64) 两块（否则驱动会踩到别的内存）
    let state_bytes = obj
        .symbol_sizes
        .get("zl_state")
        .copied()
        .unwrap_or_default();
    assert!(
        state_bytes >= 96 + 64,
        "zl_state 只有 {state_bytes} 字节，装不下 Line(96) + St(64)"
    );
    // 整份固件的静态 RAM 必须装得进 **2 KB**（CH32V003 那一档）—— 这是本包的 RAM 目标
    let bss = obj
        .sections
        .iter()
        .find(|s| s.name == ".bss")
        .map(|s| s.size)
        .unwrap_or_default();
    assert!(
        bss > 0 && bss < 2048,
        "静态 RAM（.bss）是 {bss} 字节，超出 2 KB 的档位"
    );
    (std::fs::read_to_string(&emit).expect("读生成的 C"), elf)
}

/// 找 `llvm-nm` / `llvm-size`（与 `driver_batch2` 同一条路径策略）。
fn llvm_tool(name: &str) -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from("/opt/homebrew/opt/llvm/bin").join(name),
        PathBuf::from("/usr/local/opt/llvm/bin").join(name),
        PathBuf::from("/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin").join(name),
    ];
    if let Ok(out) = Command::new("xcrun").args(["-f", name]).output() {
        if out.status.success() {
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !path.is_empty() {
                candidates.push(PathBuf::from(path));
            }
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}

fn tool_output(tool: &Path, args: &[&str]) -> String {
    let out = Command::new(tool)
        .args(args)
        .output()
        .expect("运行 llvm 工具");
    assert!(out.status.success(), "{} 运行失败", tool.display());
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

// ══ ① 协议库：帧层 / 字段层 / 数值层 / 四个句子 ══════════════════════════════
#[test]
fn nmea_package() {
    let root = workspace_root();
    check_pkg(
        &root.join("packages/protocol/zhul/nmea"),
        "src/lib.zl",
        27,
        &[
            // 这些测试名本身就是"断言了什么"的可读证据（每条里的期望值都在 `src/lib.zl`）
            "[1/27] 校验和：u-blox 与 ATGM336H 的实抓样本全部自洽（XOR 逐字节实算）",
            "[3/27] 帧层：坏校验和 ⇒ 具名 ERR_BAD_CHECKSUM（不计入 frames）",
            "[4/27] 帧层：超长正文 ⇒ 具名 ERR_OVERFLOW（不截断、不拿半截继续用）",
            "[5/27] 帧层：截断（正文里来 CR 却没见 *）⇒ 具名 ERR_TRUNCATED",
            "[6/27] 帧层：半途遇到 $ ⇒ ERR_RESYNC（半截丢掉、可计数），随后的完整句子照常解析",
            "[9/27] 分片：1/3/7 字节分片与整段喂入，结果逐字段相同（分片只改节奏）",
            "[10/27] talker：GN/GP/BD/GB 都识别，GL 归 TLK_OTHER（不报错）；未知句子 ⇒ SK_UNKNOWN",
            "[11/27] GGA（u-blox p.148 真实样本）：时间/经纬度/质量/星数/HDOP/高度/差距逐字段",
            "[12/27] GGA（ATGM336H 实抓，$GN 组合）：北斗与 GPS 同一套字段，经纬度对上手册算例",
            "[20/27] 经纬度换算：两家手册的算例 + 任务给的 3112.3456，逐位相等",
            "[21/27] 经纬度非法：半球字/位数/分越界/度越界/非数字 各有具名错误",
            "[24/27] 未知句子 ⇒ 忽略：SK_UNKNOWN、零错误，且不影响后面的有效句子",
            "[25/27] u-blox 手册里 GSA/RMC 两个例子的校验和与正文不符（勘误）⇒ 本包判坏，不迁就印刷值",
            "[26/27] 字段层：字段数/空字段/不存在的字段/超长字段各有明确结果（超长不截断）",
        ],
    );
}

// ══ ① 驱动包：语义结构体 / 三态判据 / 混合流 / 分片 ═════════════════════════
#[test]
fn gps_package() {
    let root = workspace_root();
    check_pkg(
        &root.join("packages/driver/zhul/gps"),
        "src/lib.zl",
        12,
        &[
            "[1/12] GGA ⇒ 语义 Fix：有效/纬度/经度/海拔/星数/质量/UTC 逐字段",
            "[2/12] RMC（$GNRMC 实抓）⇒ 日期/时间/速度/航向 + 同一条定位",
            "[3/12] 北斗 talker：$BDGSA 记 navMode/星数；$BDGSV 只计数（不污染定位）",
            "[4/12] GPS 与北斗混合流（交替句子）⇒ 同一条解析器都认，且都更新到同一个 Fix",
            "[5/12] 北斗 $GB talker（u-blox 默认）与 $GP 同构：字段逐项相同",
            "[6/12] 无效解（quality = 0）⇒ valid = false，且 position 返回 POS_NO_FIX（不给旧值）",
            "[7/12] position：有效 ⇒ POS_VALID 带数据；超时 ⇒ POS_STALE 且 fix 被清零",
            "[9/12] 坏校验和 ⇒ 具名错误码（来自 nmea），不产生定位、不计入 msgs",
            "[10/12] 未知句子 ⇒ 只加 ignored（不是错），且不影响后面的有效句子",
            "[11/12] 缺字段 ⇒ 具名 ERR_NO_FIELD，且**不覆盖**上一次有效定位",
            "[12/12] 分片：1/3/7/整段喂入，定位与计数逐一相同（分片只改节奏）",
        ],
    );
}

// ══ ② 示例：FakeUart 回放（真实抓包）+ 分片注入 + 超时 ═══════════════════════
#[test]
fn gps_example_fakeuart_replay() {
    let root = workspace_root();
    check_pkg(
        &root.join("examples/gps-uart"),
        "src/main.zl",
        4,
        &[
            "[1/4] FakeUart 回放（一次给整条流）：GPS 与北斗混在一条流里也能定位",
            "[2/4] 分片注入（每句一次 console.feed）⇒ 与整条流一次给完全相同",
            "[3/4] 超时未更新：虚拟时间推进 3 秒 ⇒ POS_STALE，坐标被清零、stale 计数加一",
            "[4/4] 还没收到任何定位：POS_NO_FIX（不是「沿用旧值」）",
        ],
    );
}

// ══ ③ 真机档 ELF：未定义符号 0 个 + 两个包的符号真的链进去 ═══════════════════
#[test]
fn gps_example_real_machine_elf() {
    let root = workspace_root();
    let (text, elf) = build_elf(
        &root,
        "examples/gps-uart",
        "thumbv7m-debug-src-main",
        "gps-uart.c",
        &[
            "zl_fn_zhul_gps__feed",
            "zl_fn_zhul_gps__position",
            "zl_fn_zhul_nmea__feed",
            "zl_fn_zhul_nmea__decode_gga",
            "zl_fn_zhul_nmea__decode_rmc",
        ],
    );
    // 生成物里要有**逐字节喂入**与**三态判据**的调用点（不是"编译过、什么都没调"）
    assert!(
        text.contains("zl_fn_zhul_gps__feed("),
        "生成的 C 里没有 gps.feed 的调用：\n{text}"
    );
    assert!(
        text.contains("ZL_CONST_FIX_TIMEOUT_MS"),
        "生成的 C 里没有超时窗常量（示例的 2 秒没进产物）：\n{text}"
    );
    assert!(
        text.contains("((u32)2000u)"),
        "生成的 C 里超时窗不是 2000 ms：\n{text}"
    );
    // 9600 真的进了串口初始化表（不是只在源码里写了个数字）：整张 `zl_uart_baud[]` 都要对
    let head = text
        .find("static const u32 zl_uart_baud[] = {")
        .expect("生成的 C 里没有串口波特率表");
    let tail = text[head..].find("};").expect("波特率表没有闭合");
    let table = &text[head..head + tail];
    assert!(
        table.contains("9600u, /* console */"),
        "串口波特率表里没有 console = 9600：\n{table}"
    );
    let pin_table = {
        let h = text
            .find("static const u32 zl_pins[] = {")
            .or_else(|| text.find("zl_pins["));
        h.map(|h| &text[h..(h + 400).min(text.len())]).unwrap_or("")
    };
    assert!(
        !pin_table.is_empty(),
        "生成的 C 里没有引脚表（Uart 没绑到 PA9）：\n{text}"
    );
    // 外部工具再核一遍：`llvm-nm -u` 必须为空
    match llvm_tool("llvm-nm") {
        Some(tool) => {
            let undef = tool_output(&tool, &["-u", elf.to_str().expect("路径")]);
            let lines: Vec<&str> = undef.lines().filter(|l| !l.trim().is_empty()).collect();
            assert!(
                lines.is_empty(),
                "llvm-nm -u 应该为空，实际有 {} 行：{lines:?}",
                lines.len()
            );
        }
        None => {
            eprintln!("跳过 llvm-nm -u：本机没有 llvm-nm（parse_elf 已经断言过未定义符号为空）")
        }
    }
}

// ══ ④ 体积/内存：把数字写出来，并对"装得进 2 KB RAM"下断言 ═══════════════════
#[test]
fn gps_runtime_footprint() {
    let root = workspace_root();
    let (_, elf) = build_elf(
        &root,
        "examples/gps-uart",
        "thumbv7m-debug-src-main",
        "gps-uart.c",
        &["zl_fn_zhul_gps__feed"],
    );
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    let sec = |name: &str| {
        obj.sections
            .iter()
            .find(|s| s.name == name)
            .map(|s| s.size)
            .unwrap_or(0)
    };
    let (text, data, bss) = (sec(".text"), sec(".data"), sec(".bss"));
    // 包自己的代码：两个包的符号大小之和（debug 档、含全部可达的解码器）
    let pkg_code: u32 = obj
        .symbol_sizes
        .iter()
        .filter(|(name, _)| {
            name.starts_with("zl_fn_zhul_gps__") || name.starts_with("zl_fn_zhul_nmea__")
        })
        .map(|(_, size)| *size)
        .sum();
    eprintln!(
        "gps-uart 真机档（debug，st/stm32f103c8t6）：.text={text} .data={data} .bss={bss}；\
         两个包的函数合计 {pkg_code} B；zl_state={}B",
        obj.symbol_sizes.get("zl_state").copied().unwrap_or(0)
    );
    // 断言（都不是"存在性"断言，而是有上下界的判据）：
    assert!(text > 1024, ".text 只有 {text} B —— 驱动的主体代码没进去");
    assert_eq!(data, 0, "驱动不该有 .data（没有可写初值表），实际 {data} B");
    assert!(
        (160..2048).contains(&bss),
        "静态 RAM {bss} B 不在 [160, 2048) 里（160 = Line 96 + St 64）"
    );
    assert!(
        pkg_code > 2048,
        "两个包合计只有 {pkg_code} B，说明大部分解码路径被优化掉了（debug 档不该这样）"
    );
}
