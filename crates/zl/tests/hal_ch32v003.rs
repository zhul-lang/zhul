//! **CH32V003 的 HAL 五路新钩子**：I²C1 / SPI1 / ADC1 / PWM / 微秒时基 —— 全部断言都不依赖硬件
//! （真板一律未验证，见文末）。
//!
//! 为什么要有这一条：这颗芯片以前只有 GPIO + UART，绑 I²C/SPI/ADC/PWM 会在链接期报缺符号
//! （点名但不静默）。本批按厂商参考手册的 **AFIO 重映射表**（RM V1.6 §7.3.2.1，p.60–61）
//! 与厂商 EVT 的外设寄存器序列补齐了这五路；`I2c.Master` / `Spi.Master` / `Adc` / `Pwm`
//! 的句柄 API 由 `crates/zl-cgen` 翻成 `zl_*_pin(...)`，芯片包必须提供同名同签名的实现。
//!
//! RISC-V 侧本仓库**没有解释器**（`zl-arm::sim` 只跑 Thumb），所以"真机档跑一遍"做不到。
//! 能做、也确实做了的是六件真跑/真编译的事：
//!
//! 1. `fake_peripherals_...`：把芯片包的 `registers.c`（**真源码**，只有 RISC-V 的
//!    `csrci/csrsi`、向量入口与向量表被 `ZL_CHIP_HOST_TEST` 关掉）编进宿主夹具
//!    `tests/fixtures/hal_ch32v003_fake.c` —— 夹具把每个外设指针重定向到假内存，并给
//!    I²C 从机 / SPI 移位器 / ADC / STK 建了设备模型。夹具跑 **164 条**断言：
//!    AFIO 重映射表逐脚、I²C 的 CCR/FREQ 与 `S A W… P` 逐字节、SPI 的 BR/模式/MOSI/MISO、
//!    ADC 的 ADCPRE/通道/采样时间/SWSTART/EOC、PWM 的 PSC/ATRLR/CCR/CCxE/MOE、
//!    µs 时基的 STK 24/32 位语义与**跨回绕**、以及**每一条错误路径的具名错误码**。
//! 2. `timing_math_...`：`drivers.h` 里那些**纯换算函数**在宿主上真跑，与 Rust 侧
//!    **独立算出**的真值逐条比对（不复用 C 的式子）：I²C 的 CCR、SPI 的 BR、PWM 的
//!    PSC/ARR/CCR、µs 的 `ms*1000 + cnt/cpu`（含 2^32 回绕）、四个引脚配对表。
//! 3. `pin_caps_...`：`chip.toml` 的 `[pin.*].caps` 与重映射表/ADC 通道表**逐脚对账**
//!    （不能把晶振脚/SWIO/RST 标成外设脚，也不能漏标能用的脚）。
//! 4. `afio_bits_...`：`drivers.h` 的 AFIO 位宏 = **厂商 SVD** 的字段（逐条比对）。
//! 5. `example_...`：`examples/bme280-v003` 真机档出五种产物、`e_machine = 243`、
//!    `llvm-nm -u` 空、钩子在产物里、没有 `__mulsi3`/`__udivsi3` 之类。
//! 6. `driver_packages_...`：`bosch/bme280`（I²C）与 `winbond/w25q64`（SPI）**源码零改动**
//!    就能为 CH32V003 编过 —— 构建前后对驱动包的每个文件取 SHA-256 比对；`zl build`
//!    先把所有编译单元编成 rv32ec 目标文件，再用**同一个 rust-lld + 同一份 linker.ld**
//!    手工链接，断言 `llvm-nm -u` 空、12 个钩子全在、没有运行时符号，并打印真实占用。
//!
//! **一个必须说清的事实（2026-10-19 发布收尾后已变）**：`zl build` 以前对**带驱动包**的
//! 工程以 `E9120` 拒绝 —— 不是因为编不过，而是 2 KB SRAM 被共享运行时的静态 RAM
//! （1844 B：`uart_buf[32][32]` = 1024 B、GPIO 记账 512 B）占掉 90%，而容量门禁按
//! **全量调用图**算出的栈上界是 321 B ⇒ 1844 + 321 = 2165 > 2048。手工链接的产物只有
//! 1844 B 静态 RAM 与真实栈（远小于上界），**能烧进 2 KB** —— 那是"估算口径"与
//! "真实镜像"的差异。**两条口径都收紧了**（①运行时静态缓冲按芯片 RAM 与引脚数缩放、
//! ②栈上界只算可达函数），现在同一个工程 `zl build` **直接通过**：
//! `RAM 静态 1187 + 栈上界 202 = 1389/2048 B（67.8%）`。本文件仍两边给数字
//! （`driver_packages_...` 里断言 `zl build` 通过 + 手工链接的产物）。
//!
//! **未验证** ✗：真板（没有 CH32V003 开发板，也没有逻辑分析仪）—— I²C 的 100k/400k 波形与
//! 上拉、SPI 的相位/时序、ADC 的实际读数（**未校准**）、PWM 的实际频率与占空比、STK 的
//! 实测节拍与 µs 分辨率，全部没有在硅上量过。本文件证明的是「寄存器序列、换算、重映射表、
//! 错误码与链接结果正确」，不是「接上器件就能通」。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

mod common;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn chip_dir() -> PathBuf {
    workspace_root().join("packages/chip/wch/ch32v003")
}

fn sh(cmd: &mut Command) -> (bool, String) {
    let out = cmd.output().expect("运行命令");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 宿主 C 编译器（三个候选都试一遍；都没有就跳过并打印原因 —— 不假装通过）。
fn host_cc() -> Option<String> {
    for cand in ["cc", "clang", "/usr/bin/cc"] {
        if Command::new(cand)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(cand.to_string());
        }
    }
    None
}

/// 带 riscv32 后端的 clang（与 `riscv_uart.rs` / `hal_esp32c3.rs` 同一策略）。
fn riscv_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang",
        "clang",
        "cc",
        "/usr/bin/clang",
    ] {
        let ok = Command::new(cand)
            .arg("--print-targets")
            .output()
            .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("riscv32"))
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

/// `llvm-nm` / `llvm-size`：优先用 clang 旁边的那个（brew 的 llvm 不在 PATH 里），否则找 PATH。
///
/// 每个候选都**真的跑 `--version`**（不是只看文件在不在）：同目录下若有同名但跑不起来的
/// 文件（坏链接、架构不符），回退到下一候选，而不是把一个坏路径交给调用方。
fn llvm_tool(name: &str) -> Option<String> {
    let mut cands: Vec<String> = Vec::new();
    if let Some(cc) = riscv_clang() {
        if let Some(p) = Path::new(&cc).parent().map(|d| d.join(name)) {
            cands.push(p.display().to_string());
        }
    }
    cands.push(name.to_string());
    cands.push(format!("/opt/homebrew/opt/llvm/bin/{name}"));
    cands.into_iter().find(|cand| {
        Command::new(cand)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

fn nm(elf: &Path) -> String {
    let Some(nm) = llvm_tool("llvm-nm") else {
        return String::new();
    };
    let Ok(out) = Command::new(nm).arg(elf).output() else {
        return String::new();
    };
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn nm_undefined(elf: &Path) -> String {
    let Some(nm) = llvm_tool("llvm-nm") else {
        return String::new();
    };
    let Ok(out) = Command::new(nm).arg("-u").arg(elf).output() else {
        return String::new();
    };
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn nm_sized(obj: &Path) -> String {
    let Some(nm) = llvm_tool("llvm-nm") else {
        return String::new();
    };
    let Ok(out) = Command::new(nm).arg("-S").arg(obj).output() else {
        return String::new();
    };
    String::from_utf8_lossy(&out.stdout).to_string()
}

/// 12 个芯片侧钩子：cgen 的 `zl_i2c_*` / `zl_spi_*` / `zl_adc_*` / `zl_pwm_*` / µs glue
/// 全落到它们上。
const HOOKS: &[&str] = &[
    "zl_i2c_init_pin",
    "zl_i2c_write_pin",
    "zl_i2c_read_pin",
    "zl_i2c_write_read_pin",
    "zl_i2c_probe_pin",
    "zl_spi_init_pin",
    "zl_spi_transfer_pin",
    "zl_spi_write_pin",
    "zl_adc_init_pin",
    "zl_adc_read_pin",
    "zl_pwm_init_pin",
    "zl_pwm_write_pin",
    // 注意：`zl_pwm_init_pin_ex` **不**在这里 —— 示例程序没写 `invert`，cgen 走老接口，
    // 该函数在 `--gc-sections` 下会被丢掉；它的行为由 hal 夹具的 `pwm_ex/` 段与
    // `crates/zl/tests/pwm_invert.rs` 的 e2e 覆盖（那两处真的引用/调用它）。
    "zl_chip_us_now",
    "zl_delay_us",
];

/// 运行时的 libcall：`-nostdlib` 下出现一个就是链接期 undefined。本包**一个都不拉**
/// （RV32EC 没有 M 扩展：`/`、`%`、`*` 各是一次 libcall，见 drivers.h 的说明）。
const FORBIDDEN: &[&str] = &[
    "__mulsi3",
    "__udivsi3",
    "__umodsi3",
    "__divsi3",
    "__modsi3",
    "__udivdi3",
    "__divdi3",
    "__umoddi3",
    "__moddi3",
    "__muldi3",
    "__clzsi2",
    "__ctzsi2",
    "__aeabi_uldivmod",
    "__aeabi_ldivmod",
];

fn numbers(out: &str) -> Vec<u32> {
    out.lines()
        .filter_map(|l| l.trim().parse::<u32>().ok())
        .collect()
}

/// 编一个宿主程序并跑它，返回 stdout（`tag` 用于并发测试各自的目录）。
fn host_run(tag: &str, prelude: &str, lines: &[String]) -> String {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/v003-hal-math-{tag}"));
    std::fs::create_dir_all(&dir).expect("建目录");
    let header = chip_dir().join("drivers.h");
    let mut code = String::from("#include <stdio.h>\n");
    code.push_str(&format!("#include \"{}\"\n", header.display()));
    code.push_str(prelude);
    code.push_str("int main(void) {\n");
    for l in lines {
        code.push_str("  ");
        code.push_str(l);
        code.push('\n');
    }
    code.push_str("  return 0;\n}\n");
    let c = dir.join("math.c");
    std::fs::write(&c, code).expect("写 math.c");
    let exe = dir.join("math");
    let (ok, log) = sh(Command::new("cc").args([
        "-std=gnu11",
        "-DZL_CLOCK_SYSCLK_HZ=24000000",
        "-DZL_CLOCK_HSE_HZ=24000000",
        "-I",
        header.parent().expect("头文件目录").to_str().expect("路径"),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().expect("路径"),
        c.to_str().expect("路径"),
        "-o",
        exe.to_str().expect("路径"),
    ]));
    assert!(ok, "宿主夹具应能编过（tag={tag}）：{log}");
    let (ok, out) = sh(&mut Command::new(&exe));
    assert!(ok, "宿主夹具应能跑（tag={tag}）：{out}");
    out
}

/// ══ 1. 假外设：真 HAL 源码在宿主上真跑，逐寄存器断言 ═══════════════════════════
#[test]
fn fake_peripherals_prove_the_ch32v003_hal_byte_for_byte() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-ch32v003");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_ch32v003_fake.c");
    let exe = dir.join("hal_fake");
    let (ok, log) = sh(Command::new(&cc).args([
        "-std=gnu11",
        "-Wall",
        "-Wextra",
        "-O1",
        "-DZL_CLOCK_SYSCLK_HZ=24000000",
        "-DZL_CLOCK_HSE_HZ=24000000",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        fixture.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]));
    assert!(ok, "假外设夹具应能编过（真 registers.c）：\n{log}");
    assert!(
        !log.contains("warning:"),
        "夹具应当零警告（位号/寄存器写错的第一道门槛）：\n{log}"
    );

    let (ok, out) = sh(&mut Command::new(&exe));
    println!("{out}");
    assert!(ok, "假外设夹具的断言有失败：\n{out}");

    let summary = out
        .lines()
        .find(|l| l.starts_with("SUMMARY "))
        .unwrap_or_else(|| panic!("夹具没有打印 SUMMARY：{out}"));
    let field = |key: &str| -> u32 {
        summary
            .split_whitespace()
            .find_map(|w| w.strip_prefix(&format!("{key}=")))
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| panic!("SUMMARY 里没有 {key}：{summary}"))
    };
    // 164 条 = 引脚/重映射表 25 + 纯换算 12 + I²C 初始化 16 + I²C 事务/错误 30 +
    // SPI 20 + ADC 12 + PWM 22 + µs 时基 12 + GPIO 回归 7 + 各条 panic（数字**只增不减**）
    assert_eq!(field("pass"), 179, "断言条数变了（应为 179）：{summary}");
    assert_eq!(field("fail"), 0, "有断言失败：{summary}");
    assert_eq!(
        out.matches("PASS ").count(),
        179,
        "PASS 行数与汇总不一致（有断言被跳过？）"
    );

    // 逐字节的证据：I²C 事务日志、SPI 的 MOSI、ADC 的读数、PWM 的寄存器、µs 的跨回绕
    for want in [
        "write rc=0 log=SAWWWP",
        "i2c/写-读：S A W R A r r P（重复起始）",
        "i2c/probe 的事务形状 S A P",
        "spi/MOSI 序列逐字节",
        "spi/MISO 回读 DE AD BE",
        "adc/单次转换读回脚本值 0x222",
        "pwm/TIM1 1kHz：PSC = 23（24MHz → 1MHz 计数）、ATRLR = 999",
        "PASS pwm_ex/TIM1_CH1 反相 ⇒ CCER.CC1P(bit1) 置起",
        "PASS pwm_ex/TIM1_CH1 非反相 ⇒ CCER.CC1P(bit1) 清掉",
        "PASS pwm_ex/TIM2_CH3 反相 ⇒ CCER.CC3P(bit9) 置起",
        "us 跨回绕：1000999 → 1001000 → 1001005",
        "i2c/ARLO ⇒ arbitration-lost",
    ] {
        assert!(out.contains(want), "夹具输出里缺少证据 `{want}`：\n{out}");
    }
}

/// ══ 2. 纯换算 ↔ Rust 侧独立真值 ═══════════════════════════════════════════════
#[test]
fn timing_math_runs_on_the_host_and_matches_independent_truth() {
    // ── I²C CCR：厂商 `I2C_Init`（标准 CCR = PCLK1/(2·hz) 下限 4；快速 = PCLK1/(3·hz) 下限 1）──
    let pclk = 24_000_000u32;
    let hz_cases = [10_000u32, 100_000, 400_000];
    let mut lines = Vec::new();
    for hz in hz_cases {
        lines.push(format!(
            "printf(\"%u\\n\", zl_v003_i2c_ccr({pclk}u, {hz}u));"
        ));
    }
    // 不可表示：0 / 1kHz / 500kHz（手册只到 400kHz）
    for hz in [0u32, 1000, 500_000] {
        lines.push(format!(
            "printf(\"%u\\n\", zl_v003_i2c_ccr({pclk}u, {hz}u));"
        ));
    }
    let got = numbers(&host_run("i2c", "", &lines));
    // 纯函数只负责"能不能表示"（hz=0 / >400kHz ⇒ 0）；10kHz 的下限由 init 那一层
    // 点名拒绝（夹具里有一条 `i2c/1kHz 点名停机`）—— 与 stm32f103c8t6 的分工一致。
    let truth = |hz: u32| -> u32 {
        if hz == 0 || hz > 400_000 {
            0
        } else if hz <= 100_000 {
            (pclk / (2 * hz)).max(4)
        } else {
            (pclk / (3 * hz)).max(1)
        }
    };
    for (i, hz) in hz_cases.iter().enumerate() {
        assert_eq!(got[i], truth(*hz), "I²C CCR @{hz}Hz");
    }
    assert_eq!(
        &got[hz_cases.len()..],
        &[0, 12000, 0],
        "hz=0/500kHz 不可表示；1kHz 由 init 层拒绝"
    );

    // ── SPI BR：SCLK = FHCLK/2^(BR+1)，返回"不超过 hz 的最小分频"，8 = 不可表示 ──
    let br_cases = [
        1_000_000u32,
        4_000_000,
        100_000,
        24_000_000 / 2,
        24_000_000 / 256,
    ];
    let mut lines = Vec::new();
    for hz in br_cases {
        lines.push(format!(
            "printf(\"%u\\n\", zl_v003_spi_br({pclk}u, {hz}u));"
        ));
    }
    for hz in [0u32, 1000] {
        lines.push(format!(
            "printf(\"%u\\n\", zl_v003_spi_br({pclk}u, {hz}u));"
        ));
    }
    let got = numbers(&host_run("spi", "", &lines));
    let br_truth = |hz: u32| -> u32 {
        if hz == 0 {
            return 8;
        }
        let mut br = 0u32;
        while br < 7 && (pclk >> (br + 1)) > hz {
            br += 1;
        }
        if (pclk >> (br + 1)) > hz { 8 } else { br }
    };
    for (i, hz) in br_cases.iter().enumerate() {
        assert_eq!(got[i], br_truth(*hz), "SPI BR @{hz}Hz");
    }
    assert_eq!(
        &got[br_cases.len()..],
        &[8, 8],
        "不可表示的 SPI 频率必须返回 8"
    );
    // 1MHz 在 24MHz 上只能到 750kHz（BR=4）—— 断言这一点，防止有人在算式里"四舍五入"
    assert_eq!(br_truth(1_000_000), 4);

    // ── PWM：PSC = clk/1e6−1、ARR = 1e6/hz−1、CCR = (ARR+1)·pct/100 ──
    let mut lines = Vec::new();
    for hz in [1000u32, 50, 20_000] {
        lines.push(format!(
            "{{ uint32_t psc = 0u, arr = 0u; int ok = zl_v003_pwm_psc_arr({pclk}u, {hz}u, &psc, &arr); \
             printf(\"%d %u %u\\n\", ok, psc, arr); }}"
        ));
    }
    lines.push(
        "{ uint32_t psc = 0u, arr = 0u; printf(\"%d\\n\", zl_v003_pwm_psc_arr(24000000u, 5u, &psc, &arr)); }"
            .to_string(),
    );
    lines.push("printf(\"%u\\n\", zl_v003_pwm_ccr(999u, 50u));".to_string());
    lines.push("printf(\"%u\\n\", zl_v003_pwm_ccr(999u, 100u));".to_string());
    lines.push("printf(\"%u\\n\", zl_v003_pwm_ccr(19999u, 5u));".to_string());
    let out = host_run("pwm", "", &lines);
    let rows: Vec<Vec<u32>> = out
        .lines()
        .map(|l| l.split_whitespace().map(|w| w.parse().unwrap()).collect())
        .collect();
    for (i, hz) in [1000u32, 50, 20_000].iter().enumerate() {
        let want_arr = (1_000_000 / hz) - 1;
        assert_eq!(rows[i], vec![1, 23, want_arr], "PWM PSC/ARR @{hz}Hz");
    }
    assert_eq!(rows[3], vec![0], "5Hz 不可表示（ARR 超过 16 位）");
    assert_eq!(rows[4], vec![500], "50% × 1000");
    assert_eq!(rows[5], vec![1000], "100% × 1000");
    assert_eq!(rows[6], vec![1000], "5% × 20000 = 1000");

    // ── µs：ms*1000 + cnt/cpu（cpu = 24 @24MHz），2^32 处取模 ──
    let us_cases: [(u32, u32); 7] = [
        (0, 0),
        (1, 24),
        (0, 23),
        (0, 23999),
        (1234, 0),
        (0xFFFF_FFFF, 0),
        (0xFFFF_FFFF, 23999),
    ];
    let mut lines = Vec::new();
    for (ms, cnt) in us_cases {
        lines.push(format!(
            "printf(\"%u\\n\", zl_v003_us_from_counts({ms}u, {cnt}u, 24u));"
        ));
    }
    let got = numbers(&host_run("us", "", &lines));
    for ((ms, cnt), g) in us_cases.iter().zip(got.iter()) {
        // 独立真值：u64 里算，再按 2^32 取模
        let truth = ((*ms as u64) * 1000 + (*cnt as u64) / 24) as u32;
        assert_eq!(*g, truth, "µs 换算（ms={ms} cnt={cnt}）");
    }
    // 2^32 µs 的回绕点写死一条（0xFFFFFFFF ms ⇒ 0xFFFFFC18）
    assert_eq!(got[5], 0xFFFF_FC18);

    // ── 四个引脚表 ──
    let lines = vec![
        "printf(\"%u\\n\", (unsigned)(zl_v003_i2c_bus(ZL_PORT_C, 2u)));".to_string(),
        "printf(\"%u\\n\", (unsigned)(zl_v003_i2c_bus(ZL_PORT_C, 5u)));".to_string(),
        "printf(\"%u\\n\", (unsigned)(zl_v003_i2c_bus(ZL_PORT_D, 1u)));".to_string(),
        "printf(\"%u\\n\", (unsigned)(zl_v003_i2c_bus(ZL_PORT_A, 1u)));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_v003_i2c_pins(ZL_PORT_C, 2u, &p, &b) * 100u + (unsigned)b);"
            .to_string(),
        "printf(\"%u\\n\", (unsigned)zl_v003_i2c_pins(ZL_PORT_C, 5u, &p, &b) * 100u + (unsigned)b);"
            .to_string(),
        "printf(\"%u\\n\", (unsigned)(zl_v003_spi_pins(ZL_PORT_C, 5u, &p, &b, &p2, &b2)));"
            .to_string(),
        "printf(\"%u\\n\", (unsigned)zl_v003_adc_channel(ZL_PORT_C, 4u));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_v003_adc_channel(ZL_PORT_D, 4u));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_v003_adc_channel(ZL_PORT_A, 2u));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_v003_pwm_channel(ZL_PORT_D, 2u, &p, &b));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_v003_pwm_channel(ZL_PORT_D, 7u, &p, &b));".to_string(),
    ];
    let got = numbers(&host_run("pins", "static uint8_t p, b, p2, b2;\n", &lines));
    // `-1` 打印成 0xFFFFFFFF（unsigned），所以这里按 u32 期望
    let want: Vec<u32> = vec![
        0,
        2,
        1,
        0xFFFF_FFFF,
        1,   // 总线 0（PC2/PC1）→ 0*100 + SDA 位 1
        206, // 总线 2（PC5/PC6）→ 2*100 + SDA 位 6
        1,
        2,
        7,
        0xFFFF_FFFE, // -2 = 晶振脚
        1,
        0,
    ];
    assert_eq!(got, want, "引脚/重映射/ADC/PWM 表");
}

/// ══ 3. `[pin.*].caps` 与重映射表/通道表逐脚对账 ═══════════════════════════════
#[test]
fn pin_caps_match_the_afio_remap_table() {
    let toml = std::fs::read_to_string(chip_dir().join("chip.toml")).expect("读 chip.toml");
    let mut pins: BTreeMap<(String, u32), Vec<String>> = BTreeMap::new();
    let mut port = String::new();
    let mut bit = 0u32;
    for line in toml.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("port = \"") {
            port = rest.trim_end_matches('"').to_string();
        } else if let Some(rest) = line.strip_prefix("bit = ") {
            bit = rest.trim().parse().expect("bit");
        } else if let Some(rest) = line.strip_prefix("caps = [") {
            let body = rest.trim_end_matches(']');
            let caps: Vec<String> = body
                .split(',')
                .map(|c| c.trim().trim_matches('"').to_string())
                .filter(|c| !c.is_empty())
                .collect();
            pins.insert((port.clone(), bit), caps);
        }
    }
    assert_eq!(
        pins.len(),
        18,
        "chip.toml 应有 18 个引脚（PA1/PA2 + PC0..7 + PD0..7）"
    );
    let has = |port: &str, bit: u32, cap: &str| -> bool {
        pins.get(&(port.to_string(), bit))
            .map(|c| c.iter().any(|x| x == cap))
            .unwrap_or(false)
    };

    // I²C1（RM V1.6 §7.3.2.1 p.60–61）：00 = SCL/PC2 + SDA/PC1、1X = SCL/PC5 + SDA/PC6；
    // 01 档的 SCL=PD1 是 **SWIO** ⇒ 不给。
    for (port, bit) in [("C", 2u32), ("C", 1), ("C", 5), ("C", 6)] {
        assert!(has(port, bit, "I2c.Master"), "P{port}{bit} 应有 I2c.Master");
    }
    for (port, bit) in [("D", 1u32), ("D", 0)] {
        assert!(
            !has(port, bit, "I2c.Master"),
            "P{port}{bit}：01 档（PD1=SWIO）不该给 I2c"
        );
    }
    // SPI1：SCK=PC5、MOSI=PC6、MISO=PC7（两档重映射只动 NSS）
    for (port, bit) in [("C", 5u32), ("C", 6), ("C", 7)] {
        assert!(has(port, bit, "Spi.Master"), "P{port}{bit} 应有 Spi.Master");
    }
    for (port, bit) in [("C", 1u32), ("C", 0)] {
        assert!(
            !has(port, bit, "Spi.Master"),
            "P{port}{bit} 只是 NSS，本包走软件 NSS ⇒ 不给"
        );
    }
    // ADC1：AIN2=PC4、AIN3=PD2、AIN4=PD3、AIN5=PD5、AIN6=PD6、AIN7=PD4；
    // AIN0/AIN1 = PA2/PA1 是 **HSE 晶振脚** ⇒ 不给。
    for (port, bit, ch) in [
        ("C", 4u32, 2u32),
        ("D", 2, 3),
        ("D", 3, 4),
        ("D", 5, 5),
        ("D", 6, 6),
        ("D", 4, 7),
    ] {
        assert!(has(port, bit, "Adc"), "P{port}{bit}（AIN{ch}）应有 Adc");
    }
    for (port, bit) in [("A", 1u32), ("A", 2)] {
        assert!(!has(port, bit, "Adc"), "P{port}{bit} 是晶振脚，不该给 Adc");
    }
    // PWM（默认映射 00）：TIM1 CH1=PD2、CH3=PC3、CH4=PC4；TIM2 CH1=PD4、CH2=PD3、CH3=PC0。
    // PA1（TIM1_CH2）晶振脚、PD7（TIM2_CH4）RST、PD1（CH3N）SWIO ⇒ 都不给。
    for (port, bit) in [
        ("D", 2u32),
        ("C", 3),
        ("C", 4),
        ("D", 4),
        ("D", 3),
        ("C", 0),
    ] {
        assert!(has(port, bit, "Pwm"), "P{port}{bit} 应有 Pwm");
    }
    for (port, bit) in [("A", 1u32), ("A", 2), ("D", 7), ("D", 1), ("D", 0)] {
        assert!(
            !has(port, bit, "Pwm"),
            "P{port}{bit} 不该给 Pwm（晶振/RST/SWIO/互补通道）"
        );
    }
    // UART 还是上一批那两脚（没动）
    assert!(
        has("D", 5, "Uart") && has("D", 6, "Uart"),
        "PD5/PD6 仍是 USART1"
    );

    // 驱动器自己也认同一张表（非法引脚一律点名停机）
    let src = std::fs::read_to_string(chip_dir().join("registers.c")).expect("读 registers.c");
    for want in [
        "不是本包实现的总线脚",
        "不是本包实现的 SCK",
        "该引脚没有 ADC 通道",
        "该引脚没有本包实现的定时器通道",
        "频率不可表示",
        "模式必须是 0..3",
        "PD1 = SWIO，01 档不提供",
    ] {
        assert!(
            src.contains(want),
            "registers.c 里缺少点名停机文案 `{want}`"
        );
    }
}

/// ══ 4. AFIO 位号 = 厂商 SVD（逐字段）══════════════════════════════════════════
fn svd_fields(xml: &str, peripheral: &str, register: &str) -> Vec<(String, u32, u32)> {
    let pneedle = format!("<name>{peripheral}</name>");
    let Some(ppos) = xml.find(&pneedle) else {
        return Vec::new();
    };
    let scope = &xml[ppos..];
    let pstart = scope.find("<registers>").unwrap_or(0);
    let pend = scope.find("</registers>").unwrap_or(scope.len());
    let xml = &scope[pstart..pend];
    let needle = format!("<name>{register}</name>");
    let Some(pos) = xml.find(&needle) else {
        return Vec::new();
    };
    let tail = &xml[pos..];
    let Some(open) = tail.find("<fields>") else {
        return Vec::new();
    };
    let Some(close) = tail[open..].find("</fields>") else {
        return Vec::new();
    };
    let body = &tail[open..open + close];
    let mut out = Vec::new();
    for chunk in body.split("<field>").skip(1) {
        let name = chunk
            .split("<name>")
            .nth(1)
            .and_then(|s| s.split("</name>").next())
            .unwrap_or("")
            .to_string();
        let num = |tag: &str| -> Option<u32> {
            chunk
                .split(tag)
                .nth(1)
                .and_then(|s| s.split('<').next())
                .and_then(|s| s.trim().trim_start_matches("0x").parse::<u32>().ok())
        };
        if let (Some(off), Some(w)) = (num("<bitOffset>"), num("<bitWidth>")) {
            out.push((name, off, w));
        }
    }
    out
}

#[test]
fn afio_bit_positions_match_the_vendor_svd() {
    let xml = std::fs::read_to_string(chip_dir().join("vendor/ch32v003.svd")).expect("读厂商 SVD");
    // (SVD 外设, SVD 寄存器, SVD 字段, drivers.h 的宏名)
    const FIELDS: &[(&str, &str, &str, &str)] = &[
        ("AFIO", "PCFR", "SPI1RM", "ZL_V003_AFIO_SPI1RM"),
        ("AFIO", "PCFR", "I2C1RM", "ZL_V003_AFIO_I2C1RM"),
        ("AFIO", "PCFR", "I2C1REMAP1", "ZL_V003_AFIO_I2C1RM1"),
    ];
    let mut wants = Vec::new();
    for (periph, reg, field, mac) in FIELDS {
        let fs = svd_fields(&xml, periph, reg);
        assert!(!fs.is_empty(), "SVD 里应有 {periph}.{reg} 的字段");
        let (_, off, w) = fs
            .iter()
            .find(|(n, _, _)| n == field)
            .unwrap_or_else(|| panic!("SVD 的 {periph}.{reg} 里应有字段 {field}：{fs:?}"));
        assert_eq!(*w, 1, "{field} 是 1 位字段");
        wants.push((mac.to_string(), *off));
    }
    // 位偏移的两个来源：SVD 的 bitOffset 与 drivers.h 的宏（让 C 编译器把宏打出来）
    let root = workspace_root();
    let out_dir = root.join("target/zl-e2e/v003-hal-fields");
    std::fs::create_dir_all(&out_dir).expect("建临时目录");
    let header = chip_dir().join("drivers.h");
    let mut code = String::from("#include <stdio.h>\n");
    code.push_str(&format!("#include \"{}\"\n", header.display()));
    code.push_str("int main(void) {\n");
    for (i, (mac, _)) in wants.iter().enumerate() {
        // 宏是 `1u << N`：取它的 bit 位置（宏本身没有单独的 shift 常量）
        code.push_str(&format!(
            "  printf(\"shift {i} %u\\n\", (unsigned)__builtin_ctz((unsigned)({mac})));\n"
        ));
    }
    for (i, (_, off)) in wants.iter().enumerate() {
        code.push_str(&format!(
            "  printf(\"want {i} %u\\n\", (unsigned)({off}));\n"
        ));
    }
    code.push_str("  return 0;\n}\n");
    let c = out_dir.join("fields.c");
    std::fs::write(&c, code).expect("写 fields.c");
    let exe = out_dir.join("fields");
    let (ok, log) = sh(Command::new("cc").args([
        "-std=gnu11",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        c.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]));
    assert!(ok, "位号夹具应能编成宿主可执行文件：{log}");
    let (ok, out) = sh(&mut Command::new(&exe));
    assert!(ok, "夹具应能跑：{out}");
    let mut got = BTreeMap::new();
    let mut expect = BTreeMap::new();
    for line in out.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let idx: usize = f[1].parse().expect("序号");
        let v: u32 = f[2].parse().expect("值");
        if f[0] == "shift" {
            got.insert(idx, v);
        } else {
            expect.insert(idx, v);
        }
    }
    for (i, (mac, _)) in wants.iter().enumerate() {
        assert_eq!(
            got.get(&i),
            expect.get(&i),
            "宏 {mac} 的 bit 位置应等于 SVD 的 bitOffset"
        );
    }
}

/// ══ 5. 示例：`examples/bme280-v003` 真机档端到端 ═════════════════════════════
#[test]
fn example_builds_end_to_end_on_the_ch32v003() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let e2e = common::e2e_dir("hal-ch32v003-example");
    let (ok, log) = sh(Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "zhul/rv32ec",
            "--cc",
            &cc,
            "examples/bme280-v003/src/main.zl",
        ])
        // **X1**：cwd 是本测试自己的构建目录，产物落进
        // `target/zl-e2e/hal-ch32v003-example/target/zl-build/…`，
        // 不再与别的测试共用工作区根的 `target/zl-build`（见 `tests/common/mod.rs`）。
        .current_dir(&e2e));
    assert!(ok, "I²C/SPI 的 CH32V003 示例应能构建：\n{log}");
    let dir = e2e.join("target/zl-build/rv32ec-release-src-main");
    for name in ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"] {
        let p = dir.join(name);
        assert!(
            std::fs::metadata(&p).map(|m| m.len() > 0).unwrap_or(false),
            "缺少产物 {name}：{}",
            p.display()
        );
    }
    let elf_path = dir.join("app.elf");
    let elf = std::fs::read(&elf_path).expect("读 app.elf");
    assert_eq!(
        u16::from_le_bytes([elf[18], elf[19]]),
        243,
        "e_machine 应为 RISC-V(243)"
    );
    let obj = zl_link::parse_elf(&elf).expect("解析 ELF");
    assert!(
        obj.undefined.is_empty(),
        "产物还有未定义符号：{:?}",
        obj.undefined
    );
    let undef = nm_undefined(&elf_path);
    assert!(undef.trim().is_empty(), "`llvm-nm -u` 必须为空：{undef}");
    let syms = nm(&elf_path);
    // 示例用到的那几个钩子（而不是全部 14 个）：`--gc-sections` 会把没调用的函数回收，
    // "包提供了全部 14 个"由下面 `driver_packages_...` 对 `registers.c.o` 的断言负责。
    for want in [
        "zl_i2c_init_pin",
        "zl_i2c_probe_pin",
        "zl_i2c_write_read_pin",
        "zl_spi_init_pin",
        "zl_spi_write_pin",
        "zl_chip_us_now",
    ] {
        assert!(
            syms.contains(want),
            "产物里缺少芯片钩子 `{want}`（这个外设在 CH32V003 上没接上）\n符号表：\n{syms}"
        );
    }
    for bad in FORBIDDEN {
        assert!(
            !syms.contains(bad),
            "产物里不该有 `{bad}`（RV32EC 没有 M 扩展、-nostdlib 也没有 libgcc；\
             本包用逐位除法/移位加乘法绕开了 libcall）"
        );
    }
    // RAM/Flash：2 KB / 16 KB 下的真实占用（`llvm-size` 直接给）
    if let Some(size) = llvm_tool("llvm-size") {
        let (ok, out) = sh(Command::new(size).arg(&elf_path));
        assert!(ok, "llvm-size 应能读 ELF：{out}");
        println!("示例 llvm-size：\n{out}");
        // text/data/bss 三列：第二行是数字
        let nums: Vec<u32> = out
            .lines()
            .nth(1)
            .map(|l| {
                l.split_whitespace()
                    .take(3)
                    .filter_map(|w| w.parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(nums.len(), 3, "llvm-size 应给出 text/data/bss：{out}");
        let (text, data, bss) = (nums[0], nums[1], nums[2]);
        println!("text={text} data={data} bss={bss}");
        assert!(text > 0 && text < 16384, "text 应落在 16KB Flash 内");
        assert!(
            data + bss < 2048,
            "静态 RAM（.data {data} + .bss {bss}）应落在 2KB 内"
        );
    }
}

/// ══ 6. 驱动包**源码零改动**就能为 CH32V003 编过（本批的验收核心）═════════════
#[test]
fn driver_packages_compile_unmodified_for_the_ch32v003() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let root = workspace_root();
    // ① 构建**之前**给两个驱动包的每个文件取 SHA-256（构建之后再取一次，必须一字不差）
    let drivers = [
        root.join("packages/driver/bosch/bme280"),
        root.join("packages/driver/winbond/w25q64"),
    ];
    let hash_tree = |dir: &Path| -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).expect("读目录").flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.is_file() {
                    let bytes = std::fs::read(&p).expect("读文件");
                    out.insert(
                        p.strip_prefix(dir).unwrap().display().to_string(),
                        sha256(&bytes),
                    );
                }
            }
        }
        out
    };
    let before: Vec<_> = drivers.iter().map(|d| hash_tree(d)).collect();

    // ② 造一个工程：I²C（BME280）+ SPI（W25Q64），把 I²C/SPI 的钩子全用到
    let proj = root.join("target/zl-e2e/v003-driver-unmodified");
    let _ = std::fs::remove_dir_all(&proj);
    std::fs::create_dir_all(proj.join("src")).expect("建工程目录");
    std::fs::write(
        proj.join("zl.toml"),
        format!(
            "[package]\nname        = \"acme/v003-driver-unmodified\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"驱动包零改动 × CH32V003\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"wch/ch32v003f4p6_evt\" = {{ path = \"{}\" }}\n\
             \"bosch/bme280\" = {{ path = \"{}\" }}\n\
             \"winbond/w25q64\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/wch/ch32v003f4p6_evt").display(),
            drivers[0].display(),
            drivers[1].display()
        ),
    )
    .expect("写 zl.toml");
    std::fs::write(proj.join("src/main.zl"), ZERO_CHANGE_APP).expect("写 main.zl");

    let (ok, log) = sh(Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "zhul/rv32ec",
            "--cc",
            &cc,
            "src/main.zl",
        ])
        .current_dir(&proj));
    // ③ **这个工程现在能过容量门禁**（2026-10-19 收尾：①运行时静态缓冲按芯片 RAM 与
    //    引脚数缩放 + ②栈上界只算可达函数）。修前这里是 `E9120`：
    //    "静态 1847 + 全量调用图栈上界 321 > 2048"。现在断言四件事：
    //    过、不再报 E9120、报告里点名了缩放、RAM 合计真的塞进 2 KB。
    assert!(
        ok,
        "带驱动包的工程现在应当能构建（修前是 E9120；若这里变红，先看 docs/17 §21.4 的实测数字）\n{log}"
    );
    assert!(!log.contains("E9120"), "不该再报容量不足：\n{log}");
    assert!(
        log.contains("运行时静态缓冲：按芯片 RAM 2048 B 与 18 个引脚缩到 20 通道"),
        "报告里应点名运行时缓冲的缩放（20 通道）：\n{log}"
    );
    let ram_total = log
        .split("RAM 静态 ")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .and_then(|head| head.rsplit('=').next())
        .and_then(|n| n.trim().parse::<u32>().ok())
        .unwrap_or_else(|| panic!("报告里应有 `RAM 静态 A+栈上界 B=C/2048 B`：\n{log}"));
    assert!(
        ram_total <= 2048,
        "RAM 合计（静态 + 栈上界）必须塞进这颗芯片的 2 KB：{ram_total} > 2048\n{log}"
    );
    assert!(
        !log.contains("undefined symbol"),
        "不该出现链接期缺符号（那说明钩子没实现）：\n{log}"
    );
    assert!(
        !log.contains("error[E8001]: 编译") && !log.contains("错误：编译"),
        "不该有编译错误：\n{log}"
    );

    // ④ 构建之后：驱动包一个字节都没变
    let after: Vec<_> = drivers.iter().map(|d| hash_tree(d)).collect();
    for (i, (b, a)) in before.iter().zip(after.iter()).enumerate() {
        assert_eq!(
            b,
            a,
            "驱动包 {} 在构建过程中被改动了（本批要求**零改动**）",
            drivers[i].display()
        );
        assert!(!b.is_empty(), "驱动包 {} 应当有文件", drivers[i].display());
    }

    // ⑤ 编出来的目标文件 + **手工链接**（同一个 rust-lld、同一份 linker.ld、
    //    与 `zl build` 完全相同的参数）⇒ 未定义符号 0、钩子全在、没有 libcall。
    let dir = proj.join("target/zl-build/rv32ec-release-src-main");
    for name in [
        "main.c",
        "main.c.o",
        "registers.c.o",
        "startup_riscv.c.o",
        "zl_rt_bare.c.o",
        "linker.ld",
    ] {
        let p = dir.join(name);
        assert!(
            std::fs::metadata(&p).map(|m| m.len() > 0).unwrap_or(false),
            "缺少编译产物 {name}：{}（`zl build` 应在容量门禁之前就把所有单元编完）",
            p.display()
        );
    }
    let Some(lld) = rust_lld() else {
        eprintln!(
            "跳过手工链接：本机找不到 rust-lld（rustup 的 `<sysroot>/lib/rustlib/*/bin/rust-lld`）"
        );
        return;
    };
    let out_elf = dir.join("driver-unmodified.elf");
    let mut cmd = Command::new(&lld.program);
    cmd.current_dir(&dir);
    for (k, v) in &lld.env {
        cmd.env(k, v);
    }
    let (ok, log) = sh(cmd.args([
        "-flavor",
        "gnu",
        "-m",
        "elf32lriscv",
        "--gc-sections",
        "-T",
        "linker.ld",
        "-o",
        out_elf.to_str().unwrap(),
        "main.c.o",
        "registers.c.o",
        "startup_riscv.c.o",
        "zl_rt_bare.c.o",
    ]));
    assert!(ok, "手工链接应成功（与 zl build 同一套参数）：\n{log}");
    let undef = nm_undefined(&out_elf);
    assert!(undef.trim().is_empty(), "`llvm-nm -u` 必须为空：{undef}");
    let syms = nm(&out_elf);
    for want in HOOKS {
        assert!(
            syms.contains(want),
            "产物里缺少芯片钩子 `{want}`（这个外设在 CH32V003 上没接上）\n{syms}"
        );
    }
    for bad in FORBIDDEN {
        assert!(!syms.contains(bad), "产物里不该有 `{bad}`");
    }
    // 驱动包自己的函数也在（release 的 -O2 会内联，所以至少断言**生成物**里有它们的调用）
    let c = std::fs::read_to_string(dir.join("main.c")).expect("读生成的 main.c");
    for want in [
        "bosch_bme280__verify_id",
        "winbond_w25q64__verify_jedec",
        "zl_i2c_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_i2c_hz[i]);",
        "zl_spi_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_spi_hz[i], zl_spi_mode[i], 0u);",
        "zl_i2c_write_read_pin(",
        "zl_i2c_probe_pin(",
        "zl_spi_transfer_pin(",
    ] {
        assert!(c.contains(want), "生成的 C 里缺少 `{want}`：\n{c}");
    }
    // 引脚描述符：I²C 在 PC2（端口 C=2、位 2）、SPI 在 PC5
    for want in ["{ 2u, 2u,", "{ 2u, 5u,"] {
        assert!(c.contains(want), "生成的 C 里缺少引脚常量 `{want}`：\n{c}");
    }
    // ⑥ 数字：真实镜像的 text/data/bss + **芯片包自身静态 RAM = 0**
    if let Some(size) = llvm_tool("llvm-size") {
        let (ok, out) = sh(Command::new(&size).arg(&out_elf));
        assert!(ok, "llvm-size 应能读 ELF：{out}");
        println!("驱动包零改动的镜像（手工链接）：\n{out}");
    }
    let chip_obj = dir.join("registers.c.o");
    let chip_syms = nm(&chip_obj);
    for want in HOOKS {
        let defined = chip_syms.lines().any(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            f.len() >= 3 && f[2] == *want && (f[1] == "T" || f[1] == "t")
        });
        assert!(
            defined,
            "芯片包的目标文件里缺少钩子 `{want}` 的定义（14 个钩子一个都不能少）\n{chip_syms}"
        );
    }
    let sized = nm_sized(&chip_obj);
    let ram_syms: Vec<&str> = sized
        .lines()
        .filter(|l| {
            l.split_whitespace()
                .next()
                .map(|t| t == "b" || t == "B" || t == "d" || t == "D")
                .unwrap_or(false)
        })
        .collect();
    assert!(
        ram_syms.is_empty(),
        "芯片包的目标文件里不该有任何 .data/.bss 符号（**包静态 RAM = 0**）：{ram_syms:?}\n{sized}"
    );
    if let Some(size) = llvm_tool("llvm-size") {
        let (ok, out) = sh(Command::new(size).arg(&chip_obj));
        assert!(ok);
        println!("芯片包目标文件：\n{out}");
        let nums: Vec<u32> = out
            .lines()
            .nth(1)
            .map(|l| {
                l.split_whitespace()
                    .take(3)
                    .filter_map(|w| w.parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(nums.len(), 3, "llvm-size 应给出 text/data/bss：{out}");
        assert_eq!(nums[1], 0, "芯片包 .data 必须是 0");
        assert_eq!(
            nums[2], 0,
            "芯片包 .bss 必须是 0（2KB SRAM 下这条是硬要求）"
        );
    }
}

/// 只用**已有的**驱动包 + 芯片包写成的最小工程（一行都不改驱动）：I²C 读 ID、SPI 读 JEDEC。
const ZERO_CHANGE_APP: &str = r#"import "wch/ch32v003f4p6_evt" as board
import "bosch/bme280" as bme
import "winbond/w25q64" as flash

periph bus: I2c.Master(speed = Standard) on board.i2c1
periph sflash: Spi.Master(mode = 0, hz = 1_000_000) on board.spi1
periph cs: Gpio.Output on board.cs1
periph led: Gpio.Output on board.led1

periph knob: Adc on board.adc1
periph lamp: Pwm(hz = 1_000) on board.pwm1

state S = {
  reg: u8[1] = [0xD0u8]
  id: u8[1] = [0u8]
  cal: u8[4] = [0u8, 0u8, 0u8, 0u8]
  jid: u8[3] = [0u8, 0u8, 0u8]
  present: bool = false
  code: u8 = 0
  ads: u32 = 0
  t0: u32 = 0
  dt: u32 = 0
}

every 1s {
  state.t0 = us_now()
  state.present = bus.probe(bme.ADDR_GND)
  state.reg[0] = bme.REG_ID
  state.code = bme.verify_id(bus, bme.ADDR_GND, state.reg, state.id)
  state.code = bme.write_reg(bus, bme.ADDR_GND, bme.REG_CTRL_MEAS, 0x27u8)
  bus.read(bme.ADDR_GND, inout state.id)
  state.code = flash.verify_jedec(sflash, cs, state.jid)
  sflash.write(state.jid)
  state.ads = knob.read()
  lamp.set(50u8)
  busy_wait_us(10u32)
  state.dt = us_since(state.t0)
  led.toggle()
}
"#;

/// 找一个能用的 `rust-lld`（与 `zl build` 同一条：`<sysroot>/lib/rustlib/*/bin/rust-lld`，
/// 需要 `DYLD_LIBRARY_PATH=<sysroot>/lib` 才能找到 libLLVM）。
struct Lld {
    program: String,
    env: Vec<(String, String)>,
}

fn rust_lld() -> Option<Lld> {
    let out = Command::new("rustc")
        .args(["--print", "sysroot"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let sys = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let rustlib = Path::new(&sys).join("lib/rustlib");
    for e in std::fs::read_dir(rustlib).ok()? {
        let lld = e.ok()?.path().join("bin/rust-lld");
        if lld.is_file() {
            let mut env = Vec::new();
            let lib = Path::new(&sys).join("lib");
            if lib.is_dir() {
                env.push(("DYLD_LIBRARY_PATH".to_string(), lib.display().to_string()));
            }
            let program = lld.display().to_string();
            // 探一下真的能跑（版本检查；失败就放弃而不是让后面的断言红在奇怪的地方）
            let mut c = Command::new(&program);
            for (k, v) in &env {
                c.env(k, v);
            }
            if c.args(["-flavor", "gnu", "--version"])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                return Some(Lld { program, env });
            }
        }
    }
    None
}

/// SHA-256（构建前后比对驱动包源码用；不引第三方 crate）。
fn sha256(bytes: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = bytes.to_vec();
    let bitlen = (bytes.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h;
        for i in 0..64 {
            let s1 = a[4].rotate_right(6) ^ a[4].rotate_right(11) ^ a[4].rotate_right(25);
            let ch = (a[4] & a[5]) ^ ((!a[4]) & a[6]);
            let t1 = a[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a[0].rotate_right(2) ^ a[0].rotate_right(13) ^ a[0].rotate_right(22);
            let maj = (a[0] & a[1]) ^ (a[0] & a[2]) ^ (a[1] & a[2]);
            let t2 = s0.wrapping_add(maj);
            a[7] = a[6];
            a[6] = a[5];
            a[5] = a[4];
            a[4] = a[3].wrapping_add(t1);
            a[3] = a[2];
            a[2] = a[1];
            a[1] = a[0];
            a[0] = t1.wrapping_add(t2);
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(a[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[test]
fn sha256_known_answers() {
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
