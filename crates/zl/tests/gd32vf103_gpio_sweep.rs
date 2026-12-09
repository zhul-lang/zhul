//! **GD32VF103CBT6 的 GPIO 扫描固件**（`examples/gd32vf103-gpio-sweep`）的可执行断言。
//!
//! 这块板（用户手上的 GD32VF103CBT6 真板）**没有原理图**，所以"D1/D2 接在哪两根脚上"
//! 不能靠推理 —— 只能让固件把**序号编成节奏**，由持有实物的人报"闪了几下"。于是这份
//! 固件本身必须先把下面五件事钉死，否则用户数出来的结论就是不可信的：
//!
//! 1. **被声明的脚 = 芯片包 `[pin.*]` 里真实声明过的脚**（顺序一致、一根不多一根不少），
//!    只去掉 SWD 的两根（PA13 本来就没进包；PA14 是本轮策略性回避）——
//!    拉一根没声明的脚是写不存在的能力，漏一根则是"灯在它上面永远扫不到"。
//!    **计数扫描只取前 6 根（PA0..PA5）**：k 次「1 秒高 + 1 秒低」= 2k 秒，1..6 合计
//!    42 秒 + 收尾 6 秒 + 开机标记 4 秒 = 52 秒（≤ 60 秒，万用表一只手数得完）。
//! 2. **真机档产物能出来**：入口 = `flash_origin`（`0x08000000`）、SP = RAM 顶端、
//!    没有未定义符号、`zl_chip_clock_init` 不是空壳（时钟这一关真编进去了）。
//! 3. **生成的 C 就是那张表**：27 个引脚描述符按声明顺序、整个程序只有**一个**
//!    `every 200ms` 任务（节奏只从一个地方出），1 秒脉冲/收尾各 5 拍。
//! 4. **宿主档真跑一遍**（不是读代码相信）：前 6 根的翻转次数 == `2k + 2`
//!    （2 次开机标记 + 2k 次脉冲边沿），其余 21 根 == 2（只被开机标记驱动）；
//!    一轮恰好 `52 000 ms`，且抽查两个时刻"只有第 k 根脚是高"。
//! 5. **真板那一步（烧写）默认跳过并打印原因** —— 进引导要人手 BOOT0 + RST，
//!    软件做不到（GD32VF103 User Manual Rev1.5 §1.4 Table 1-3 p.29）。
//!
//! 工具链：真机档要**带 riscv32 后端**的 clang，本机没有就跳过并打印原因（与
//! `chip_packages.rs` / `riscv_bare.rs` 同一策略，不假装通过）。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use zl_json::Json;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn zl() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

/// 示例目录（`zl build` / `zl probe flash` 的 cwd 就是这里 —— 清单在这里）。
fn example_dir() -> PathBuf {
    workspace_root().join("examples/gd32vf103-gpio-sweep")
}

fn chip_dir() -> PathBuf {
    workspace_root().join("packages/chip/gigadevice/gd32vf103cbt6")
}

/// **所有 `zl build` 调用都要串行**：它们共用示例目录下的 `target/zl-build/<档位>/`，
/// 并行跑会两次写同一份 `main.c` —— 实测后果是"生成的 C 多一个大括号"（假失败）。
static BUILD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn build_lock() -> std::sync::MutexGuard<'static, ()> {
    BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/gpio-sweep-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 找一个**带 riscv32 后端**的 clang；找不到返回 `None`（跳过而不是假装通过）。
fn riscv_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang",
        "clang",
        "cc",
        "/usr/bin/clang",
    ] {
        let ok = Command::new(cand)
            .args([
                "-target",
                "riscv32-unknown-none-elf",
                "-march=rv32imac",
                "-mabi=ilp32",
            ])
            .arg("--version")
            .output()
            .map(|o| {
                o.status.success()
                    && !String::from_utf8_lossy(&o.stderr).contains("No available targets")
            })
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

// ── ① 引脚清单：芯片包声明了什么、固件扫了什么 ────────────────────────────────

/// 芯片包 `[pin.*]` 的**声明顺序**：`(脚名, port, bit, 能力表是否含 Gpio.Output)`。
///
/// 只读 `chip.toml` 的文本（不引入 toml 依赖）：段头 `[pin.pa0]` + 两行 `port`/`bit` +
/// 一行 `caps`。**顺序就是文件里的顺序** —— 固件的扫描序号必须与它一致。
fn chip_pins() -> Vec<(String, String, u32, bool)> {
    let text = std::fs::read_to_string(chip_dir().join("chip.toml")).expect("读 chip.toml");
    let mut out: Vec<(String, String, u32, bool)> = Vec::new();
    let mut cur: Option<(String, String, u32, bool)> = None;
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("[pin.") {
            if let Some(name) = rest.strip_suffix(']') {
                if let Some(p) = cur.take() {
                    out.push(p);
                }
                cur = Some((name.to_string(), String::new(), 0, false));
                continue;
            }
        }
        if t.starts_with('[') && cur.is_some() {
            if let Some(p) = cur.take() {
                out.push(p);
            }
        }
        let Some(p) = cur.as_mut() else { continue };
        if let Some(v) = t.strip_prefix("port") {
            p.1 = v
                .trim_start_matches([' ', '='])
                .trim()
                .trim_matches('"')
                .into();
        } else if let Some(v) = t.strip_prefix("bit") {
            p.2 = v.trim_start_matches([' ', '=']).trim().parse().unwrap_or(0);
        } else if t.starts_with("caps") {
            p.3 = t.contains("Gpio.Output");
        }
    }
    if let Some(p) = cur.take() {
        out.push(p);
    }
    out
}

/// 示例里 `periph <名>: Gpio.Output on chip.<脚>` 的**声明顺序**（= 扫描序号 1..N）。
fn sweep_pins() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(example_dir().join("main.zl")).expect("读 main.zl");
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("periph ") else {
            continue;
        };
        let Some((name, tail)) = rest.split_once(':') else {
            continue;
        };
        let Some(pos) = tail.find("on chip.") else {
            continue;
        };
        let pin = tail[pos + "on chip.".len()..]
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();
        out.push((name.trim().to_string(), pin));
    }
    out
}

/// 本轮的策略性回避（**不是**硬件结论）：PA14 不扫、PA13 不在芯片包引脚表里。
const SKIPPED: &[&str] = &["pa13", "pa14"];

/// 期望的扫描清单 = 芯片包声明的、能力里有 `Gpio.Output` 的脚，去掉 `SKIPPED`。
fn expected_scan_list() -> Vec<String> {
    chip_pins()
        .into_iter()
        .filter(|(name, _, _, has_out)| *has_out && !SKIPPED.contains(&name.as_str()))
        .map(|(name, _, _, _)| name)
        .collect()
}

/// 固件里 `const SCAN_N` 的值：**参与计数扫描**的脚数（声明清单的前 SCAN_N 根）。
fn scan_n() -> usize {
    let text = std::fs::read_to_string(example_dir().join("main.zl")).expect("读 main.zl");
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("const SCAN_N:"))
        .expect("main.zl 里应有 `const SCAN_N: u32 = …`");
    line.split('=')
        .nth(1)
        .and_then(|v| v.trim().parse().ok())
        .expect("`const SCAN_N` 不是整数")
}

#[test]
fn scan_list_is_exactly_the_pins_the_chip_package_declares() {
    let declared = chip_pins();
    assert!(
        declared.len() >= 27,
        "芯片包引脚表只有 {} 个脚，与 27 根扫描清单对不上（SOURCE §3 记的是 28 个）",
        declared.len()
    );
    let want = expected_scan_list();
    let got: Vec<String> = sweep_pins().into_iter().map(|(_, pin)| pin).collect();
    assert_eq!(
        got, want,
        "扫描清单与芯片包 `[pin.*]` 的声明顺序不一致：\n  期望 {want:?}\n  实际 {got:?}\n\
         —— 多一根是「写了不存在的能力」，少一根是「灯在它上面永远扫不到」"
    );
    // 序号 -> 脚名 是用户读数的唯一依据：`const N` 必须与清单等长，否则最后一根扫不到/panic。
    let text = std::fs::read_to_string(example_dir().join("main.zl")).expect("读 main.zl");
    let n_line = text
        .lines()
        .find(|l| l.trim_start().starts_with("const N:"))
        .expect("main.zl 里应有 `const N: u32 = …`");
    let n: usize = n_line
        .split('=')
        .nth(1)
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0);
    assert_eq!(
        n,
        got.len(),
        "`const N` = {n}，但扫了 {} 根脚 —— drive() 会 panic 或多扫/少扫",
        got.len()
    );
    // 每个被扫的脚都要在芯片包里声明了 `Gpio.Output`（不然就是写不存在的能力）。
    for (name, port, bit, has_out) in &declared {
        if got.iter().any(|g| g == name) {
            assert!(
                *has_out,
                "`{name}`（P{port}{bit}）在芯片包 caps 里没有 Gpio.Output"
            );
        }
    }
    // SWD 的两根：PA13 不该进包（SOURCE §3 点名过），PA14 在包里但本轮不扫。
    assert!(
        !declared.iter().any(|(n, _, _, _)| n == "pa13"),
        "PA13 若进包了，请回看芯片包 SOURCE §3 的「未进表」说明与本文件的 SKIPPED 策略"
    );
    assert!(
        declared.iter().any(|(n, _, _, _)| n == "pa14"),
        "PA14 在芯片包引脚表里（只是本轮不扫）—— 表变了要同步这里"
    );
    // 计数扫描只取声明清单的**前 6 根**：k 次「1 秒高 + 1 秒低」= 2k 秒，1..6 合计 42 秒，
    // 加收尾 6 秒 + 开机标记 4 秒 = 52 秒（≤ 60 秒）；扫 8 根就是 84 秒，用户数不完。
    let scan = scan_n();
    assert_eq!(
        scan, 6,
        "`const SCAN_N` = {scan}，与本轮「6 根常用脚」的节奏不符（改节奏要同步 README 的 k 表）"
    );
    assert!(
        scan <= got.len(),
        "`const SCAN_N` = {scan} 超过了声明的 {} 根脚 —— 循环会越界",
        got.len()
    );
    let counted: Vec<&str> = got.iter().take(scan).map(|s| s.as_str()).collect();
    assert_eq!(
        counted,
        vec!["pa0", "pa1", "pa2", "pa3", "pa4", "pa5"],
        "计数扫描必须从 PA0 起按顺序取前 {scan} 根（README 的 k 表就按这个顺序）"
    );
    println!(
        "扫描清单 {} 根（跳过 PA13/PA14）；其中计数扫描前 {} 根 = {}",
        got.len(),
        scan,
        counted.join(" ")
    );
}

// ── ② 真机档产物 ────────────────────────────────────────────────────────────

/// 跑一次 `zl build`（cwd = 示例目录），返回（是否成功，stdout+stderr）。
fn build(image: &Path, emit_c: Option<&Path>) -> (bool, String) {
    let _guard = build_lock();
    let clang = riscv_clang().expect("调用者先确认有 riscv clang");
    let mut cmd = Command::new(zl());
    cmd.current_dir(example_dir()).args([
        "build",
        "--release",
        "--rebuild",
        "--target",
        "zhul/rv32imac",
        "--cc",
        &clang,
        "-o",
        image.to_str().unwrap(),
    ]);
    if let Some(c) = emit_c {
        cmd.arg("--emit-c").arg(c);
    }
    cmd.arg("main.zl");
    let out = cmd.output().expect("运行 zl build");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

#[test]
fn bare_image_points_at_flash_origin_and_has_a_real_clock_init() {
    if riscv_clang().is_none() {
        eprintln!(
            "跳过：本机没有带 riscv32 后端的 clang（`/opt/homebrew/opt/llvm/bin/clang` / clang / cc \
             都试过），真机档产物无法验证"
        );
        return;
    }
    let dir = fresh("build");
    let elf = dir.join("app.elf");
    let (ok, out) = build(&elf, None);
    assert!(ok, "真机档构建失败：\n{out}");
    let bin = dir.join("app.bin");
    let bw = std::fs::metadata(&bin).map(|m| m.len()).unwrap_or(0);
    assert!(bw > 512, "app.bin 只有 {bw} 字节（太小，像是没链进去）");

    let bytes = std::fs::read(&elf).expect("读 app.elf");
    assert_eq!(
        u16::from_le_bytes([bytes[18], bytes[19]]),
        243,
        "产物应是 RISC-V（e_machine = 243）"
    );
    let entry = zl_link::entry_point(&bytes).expect("ELF 入口");
    assert_eq!(
        entry, 0x0800_0000,
        "入口不是 flash_origin=0x08000000，而是 0x{entry:08X}（启动/向量这一关就不对）"
    );
    let parsed = zl_link::parse_elf(&bytes).expect("解析 ELF");
    assert_eq!(
        parsed.symbols.get("_estack").copied(),
        Some(0x2000_8000),
        "初始 SP（`_estack`）不是 ram_origin+ram_len=0x20008000"
    );
    assert!(
        parsed.undefined.is_empty(),
        "产物里有未定义符号（真机会链接失败或跑飞）：{:?}",
        parsed.undefined
    );
    // 时钟这一关：芯片包的 `zl_chip_clock_init` 必须**真的编进来**（不是空壳）。
    // 它现在是 HXTAL 直连 —— 板子上没有 8 MHz 晶振就会在这里停机（README 判读表第 ③ 条）。
    let n = parsed
        .symbol_sizes
        .get("zl_chip_clock_init")
        .copied()
        .unwrap_or(0);
    assert!(
        n > 32,
        "`zl_chip_clock_init` 只有 {n} 字节 —— 时钟初始化是空壳，上板等于没配时钟"
    );
    println!(
        "真机档：app.bin {bw} 字节，入口 0x{entry:08X}，SP 0x20008000，\
         `zl_chip_clock_init` {n} 字节，未定义符号 0 个"
    );
}

// ── ③ 生成的 C 就是那张表 ────────────────────────────────────────────────────

#[test]
fn generated_c_has_the_scan_table_and_exactly_one_200ms_task() {
    if riscv_clang().is_none() {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang，无法核对生成的 C");
        return;
    }
    let dir = fresh("emit-c");
    let elf = dir.join("app.elf");
    let c = dir.join("app.c");
    let (ok, out) = build(&elf, Some(&c));
    assert!(ok, "`--emit-c` 构建失败：\n{out}");
    let text = std::fs::read_to_string(&c).expect("读生成的 C");

    // 引脚描述符：`{ P, B, 0u }, /* pxx */`，顺序必须 = 扫描清单。
    let pins = chip_pins();
    let mut want = String::new();
    for name in expected_scan_list() {
        let (_, port, bit, _) = pins
            .iter()
            .find(|(n, _, _, _)| n == &name)
            .unwrap_or_else(|| panic!("芯片包里找不到 `{name}`"));
        let p = match port.as_str() {
            "A" => 0,
            "B" => 1,
            other => panic!("本断言只认识端口 A/B，遇到 `{other}`（引脚 `{name}`）要同步"),
        };
        want.push_str(&format!("  {{ {p}u, {bit}u, 0u }}, /* {name} */\n"));
    }
    assert!(
        text.contains(&want),
        "生成的 C 里没有按扫描顺序排好的引脚描述符：\n期望片段 =\n{want}\n\
         实际 zl_pins[] 段 =\n{}",
        text.lines()
            .skip_while(|l| !l.contains("zl_pins[]"))
            .take(32)
            .collect::<Vec<_>>()
            .join("\n")
    );

    // 节奏只有一个来源：唯一的 `every 200ms`（改成 100ms 就会让"闪 k 下"变快一倍）。
    // 判据读的是**锁存**的 `zl_now_tick`（节拍体开头取的快照）：读 live 的
    // `zl_tick_ms` 会让"前一个任务跨过 tick 整点"把后面的任务整段跳过（docs/15 S71）。
    let task_lines: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("zl_now_tick %") && l.contains("zl_task_"))
        .collect();
    assert_eq!(
        task_lines.len(),
        1,
        "生成的 C 里应当只有**一个**周期任务，实际：{task_lines:?}"
    );
    assert!(
        task_lines[0].contains("% 200u == 0u"),
        "周期任务的节拍不是 200 ms：{}",
        task_lines[0]
    );
    // 时钟初始化必须在 `zl_main` 里被调用（板级 `[clock]` 的事实不能只写在清单里）。
    assert!(
        text.contains("zl_clock_init();"),
        "生成的 C 里没有 `zl_clock_init();` —— 板级 [clock] 没落到代码里"
    );
    // 节奏常量真的落到了 C 里：1 秒脉冲 / 1 秒收尾各 5 拍（5 × 200 ms = 1 s），
    // 计数扫描的脚数 = `const SCAN_N`（改常量漏改 README 的表，这条不会救；但能防"改了代码没改计数"）。
    assert!(
        text.contains("#define ZL_CONST_TICKS_PULSE ((u32)5u)"),
        "生成的 C 里 1 秒脉冲不是 5 拍（200 ms/拍）：找不到 `ZL_CONST_TICKS_PULSE = 5`"
    );
    assert!(
        text.contains("#define ZL_CONST_TICKS_TAIL ((u32)5u)"),
        "生成的 C 里收尾低电平不是 5 拍（1 s）：找不到 `ZL_CONST_TICKS_TAIL = 5`"
    );
    assert!(
        text.contains(&format!("#define ZL_CONST_SCAN_N ((u32){}u)", scan_n())),
        "生成的 C 里 `ZL_CONST_SCAN_N` 与 main.zl 的 `const SCAN_N` 不一致"
    );
    println!(
        "生成的 C：27 个引脚描述符按声明顺序、唯一 200 ms 任务、1 秒脉冲 = 5 拍、\
         计数扫描 {} 根、时钟初始化在场",
        scan_n()
    );
}

// ── ④ 宿主档真跑：节奏编码本身 ───────────────────────────────────────────────

/// 一轮扫描的长度（ms）：开机标记 20 拍 + 每根脚 `10k + 5` 拍
/// （k 次「1 秒高 + 1 秒低」= 10k 拍，收尾 1 秒 = 5 拍），1 拍 = 200 ms。
fn round_ms(n: usize) -> u64 {
    200 * (20 + (1..=n).map(|k| 10 * k as u64 + 5).sum::<u64>())
}

/// 第 `k` 根脚（1 起）**第一次 1 秒高**的开始时刻（ms）：`[start, start + 1 s)` 里它一直是高。
fn first_pulse_start_ms(k: usize) -> u64 {
    // 开机标记 20 拍；前面 k-1 根脚各 `10j + 5` 拍；本脚的第一拍就是高。
    200 * (20 + (1..k).map(|j| 10 * j as u64 + 5).sum::<u64>())
}

/// 宿主档跑到第 `ticks` 毫秒，返回 `gpio 序号 -> (writes, transitions, last)` 与整段输出。
fn run_host(tag: &str, ticks: u64) -> (BTreeMap<usize, (u32, u32, bool)>, String) {
    let _guard = build_lock();
    let out = Command::new(zl())
        .current_dir(example_dir())
        .args(["build", "--run", "--ticks", &ticks.to_string(), "main.zl"])
        .output()
        .expect("运行 zl build --run");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "宿主档跑不起来（{tag}）：\n{text}");
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("zl: gpio[") else {
            continue;
        };
        let (idx, rest) = rest.split_once(']').expect("gpio 行应有 `]`");
        let idx: usize = idx.parse().expect("gpio 序号");
        let mut nums = [0u32; 3];
        for (i, key) in ["writes=", "transitions=", "last="].iter().enumerate() {
            let at = rest
                .find(key)
                .unwrap_or_else(|| panic!("gpio 行缺 `{key}`：{line}"));
            let v = &rest[at + key.len()..];
            let end = v.find(' ').unwrap_or(v.len());
            nums[i] = v[..end].parse().expect("gpio 数值");
        }
        map.insert(idx, (nums[0], nums[1], nums[2] != 0));
    }
    (map, text)
}

#[test]
fn host_simulation_shows_k_blinks_for_pin_number_k() {
    let n = scan_n();
    let declared = expected_scan_list().len();
    // 一轮刚跑完（下一个 200 ms 边界才进入第二轮的开机标记）⇒ 统计正好是"一轮"的量。
    let ticks = round_ms(n) + 100;
    let (stats, text) = run_host("round", ticks);
    assert_eq!(
        stats.len(),
        declared,
        "宿主档里应被驱动的脚有 {declared} 根（27 根全参与开机标记），实际 {} 根：\n{text}",
        stats.len()
    );
    for idx in 0..declared {
        let (writes, transitions, _last) = stats[&idx];
        // 开机标记 2 次翻转 + 本脚 k 下 1 秒脉冲的 2k 次边沿 = 2k + 2；
        // 其余 21 根只在开机标记里被驱动 ⇒ 2。
        // 这条数就是"用户会数到的几次 1 秒高"：k 下脉冲 ⇒ k 次 3.3 V（两种极性都一样）。
        let want = if idx < n { 2 * (idx as u32 + 1) + 2 } else { 2 };
        assert_eq!(
            transitions,
            want,
            "第 {} 根脚（`{}`）一轮里翻转了 {transitions} 次，应为 {want}\n{text}",
            idx + 1,
            expected_scan_list()[idx]
        );
        assert!(
            writes >= transitions,
            "第 {} 根脚 writes < transitions：{text}",
            idx + 1
        );
    }
    // 一轮结束时状态机回到"开机标记"（phase=0）且 idx 已经数到 SCAN_N（其余脚只参与标记）。
    assert!(
        text.contains(&format!("zl: state phase=0 idx={n} ")),
        "一轮跑完应回到开机标记（phase=0）且 idx={n}：\n{text}"
    );
    println!(
        "宿主档一轮（{ticks} ms ≈ {:.1} s）：前 {n} 根翻转 = 2k+2、其余 {} 根 = 2（只被开机标记驱动）",
        ticks as f64 / 1000.0,
        declared - n
    );
}

#[test]
fn host_simulation_only_the_current_pin_is_high() {
    // ① 开机标记"全高 2 s"结束后（t = 2000..3800 是全低）：所有被驱动的脚都不该亮。
    let (stats, text) = run_host("mark-lo", 2_100);
    for (idx, (_w, _t, last)) in &stats {
        assert!(!last, "开机标记的低电平段里 gpio[{idx}] 不该是高：\n{text}");
    }
    // ② 第 5 根脚（`PA4`）**第一次 1 秒高**的中间：**只有它**是高。
    let k = 5;
    let t = first_pulse_start_ms(k) + 500;
    let (stats, text) = run_host("pin5-high", t);
    let high: Vec<usize> = stats
        .iter()
        .filter(|(_, (_w, _t, last))| *last)
        .map(|(i, _)| *i)
        .collect();
    assert_eq!(
        high,
        vec![k - 1],
        "第 {k} 根脚的 1 秒脉冲高电平段里应当只有 gpio[{}] 是高，实际 {high:?}\n{text}",
        k - 1
    );
    println!(
        "宿主档抽查：t=2.1 s 全低；t={:.1} s 只有第 {k} 根脚（`{}`）是高",
        t as f64 / 1000.0,
        expected_scan_list()[k - 1]
    );
}

// ── ⑤ 真板：烧写（需要人做一步，所以默认跳过）──────────────────────────────

fn real_port() -> Option<String> {
    std::env::var("ZL_GD32VF103_PORT").ok()
}

/// **真板用例**：把扫描固件烧进去（`flash` → `verify` → `reset`）。
///
/// 没设 `ZL_REAL_BOARD=1` / `ZL_GD32VF103_PORT` 就**跳过并打印原因**：
/// 进引导要人手把 BOOT0 拉高后复位（GD32VF103 User Manual Rev1.5 §1.4 Table 1-3 p.29），
/// 软件做不到这一步 ⇒ 这条路径不该让 `cargo test` 变红。
#[test]
fn real_board_flash_is_gated_by_env() {
    let port = real_port();
    if std::env::var("ZL_REAL_BOARD").as_deref() != Ok("1") || port.is_none() {
        eprintln!(
            "跳过真板用例（未设置 ZL_REAL_BOARD=1 与 ZL_GD32VF103_PORT）。\n\
             \x20 要跑它，需要人做的**一步**：\n\
             \x20   把 BOOT0 拉高到 3.3V（BOOT1 保持低）→ 按一下 RESET（复位后第 4 个 CK_SYS 上升沿采样，\n\
             \x20   GD32VF103 User Manual Rev1.5 §1.4 Table 1-3 p.29）\n\
             \x20 然后：ZL_REAL_BOARD=1 ZL_GD32VF103_PORT=/dev/cu.usbserial-1110 \\\n\
             \x20   cargo test -p zl --test gd32vf103_gpio_sweep real_board_flash -- --nocapture\n\
             \x20 烧完看灯/表：README 的判读表（前 6 根「k 次 1 秒高 → 收尾 1 秒低」，k = 序号）。"
        );
        return;
    }
    let port = port.unwrap();
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang，编不出可烧写的镜像");
        return;
    };
    let dir = fresh("real");
    let elf = dir.join("app.elf");
    let (ok, out) = build(&elf, None);
    assert!(ok, "真机档构建失败：\n{out}");
    let bin = dir.join("app.bin");
    // cwd = 示例目录：串口引导的**引导条件**（USART0 / PA9 / PA10 / 8E1）按型号来自芯片包，
    // `zl probe flash` 要从当前工程的依赖图里认它。
    let run = |args: &[&str]| -> (i32, Json, String) {
        let mut a = args.to_vec();
        a.push("--format");
        a.push("json");
        let out = Command::new(zl())
            .current_dir(example_dir())
            .args(&a)
            .output()
            .expect("运行 zl probe");
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        let combined = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
        let v = zl_json::parse(&stdout).unwrap_or_else(|e| {
            panic!(
                "`zl {}` 的 stdout 不是 JSON（{e}）：\n{stdout}",
                args.join(" ")
            )
        });
        (out.status.code().unwrap_or(-1), v, combined)
    };
    let bin_s = bin.to_str().unwrap();
    let (code, json, out) = run(&[
        "probe",
        "flash",
        bin_s,
        "--probe",
        "zhul/gd32vf103-usart",
        "--port",
        &port,
    ]);
    assert_eq!(code, 0, "烧写失败（进引导了吗？BOOT0 + RST）：\n{out}");
    let r = json.get("result").expect("result");
    assert_eq!(r.bool_at("ok"), Some(true), "{out}");
    assert!(
        r.int_at("written").unwrap_or(0) > 0,
        "没有写入任何字节：{out}"
    );
    // 原始字节：串口引导的每一帧都打出来（"真板操作贴原始字节"）。
    println!("flash 原始输出：\n{out}");
    let (code, json, out) = run(&[
        "probe",
        "verify",
        bin_s,
        "--probe",
        "zhul/gd32vf103-usart",
        "--port",
        &port,
    ]);
    assert_eq!(code, 0, "读回对账失败：\n{out}");
    let r = json.get("result").expect("result");
    assert_eq!(r.int_at("mismatches"), Some(0), "读回不一致：{out}");
    println!("verify 原始输出：\n{out}");
    let (code, json, out) = run(&[
        "probe",
        "reset",
        "--probe",
        "zhul/gd32vf103-usart",
        "--port",
        &port,
    ]);
    assert_eq!(code, 0, "跳转失败：\n{out}");
    assert_eq!(
        json.get("result").and_then(|r| r.str_at("reset")),
        Some("run"),
        "{out}"
    );
    println!("reset 原始输出：\n{out}");
    println!(
        "已烧写并跳转：{bin_s}（{} 字节）。现在看灯/用万用表：前 6 根逐根「k 次 1 秒高 → 收尾 1 秒低」。\n\
         本轮**不**写 D1/D2 的结论 —— 要等持有实物的人报『数到几次 1 秒高』。",
        std::fs::metadata(&bin).map(|m| m.len()).unwrap_or(0)
    );
    let _ = clang;
}
