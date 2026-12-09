//! **ESP32-C3 的 HAL 四路新钩子**：I²C / SPI / ADC1 / 微秒时基（SYSTIMER）——
//! 全部断言都不依赖硬件（真板一律未验证，见文末）。
//!
//! 为什么要有这一条：`docs/17 §18` 把「**驱动包一行不改**就能在 ESP32-C3 上编过」写成
//! 目标。芯片侧要补的就是这四路（GPIO/UART/LEDC 上一批已经有了）：
//! `I2c.Master` / `Spi.Master` / `Adc` 的句柄 API 由 `crates/zl-cgen` 翻成
//! `zl_*_pin(...)`，芯片包必须提供同名同签名的实现；`us_now` / `busy_wait_us` 则要落到
//! `zl_chip_us_now` / `zl_delay_us` 上。
//!
//! RISC-V 侧本仓库**没有解释器**（`zl-arm::sim` 只跑 Thumb），所以"真机档跑一遍"做不到。
//! 能做、也确实做了的是六件真跑/真编译的事：
//!
//! 1. `fake_peripherals_...`：把芯片包的 `registers.c`（**真源码，一行未改**，只有两处
//!    RISC-V 的 `csrci/csrsi` 被 `ZL_CHIP_HOST_TEST` 关掉）编进宿主夹具
//!    `tests/fixtures/hal_esp32c3_fake.c` —— 夹具把整块 1 MB 的 MMIO 窗口（0x60000000 起）
//!    换成假内存，并给 I²C 从机 / SPI 移位寄存器 / ADC / SYSTIMER 建了**设备模型**。
//!    夹具跑 **142 条**断言并打印 `PASS/FAIL`：I²C 的 `S/地址/数据/重复起始/停止` 逐字节、
//!    SPI 的 MOSI/MISO 与 64 字节分块、ADC 的通道/衰减/启动/读回、SYSTIMER 的 µs 换算
//!    （含 2^32 µs 回绕），以及**每一条错误路径的具名错误码**（nack-addr / nack-data /
//!    timeout-busy / timeout-start / timeout-btf / timeout-txe / timeout-rxne /
//!    arbitration-lost / overrun / not-init / no-bus / SPI 的 timeout-bsy）。
//! 2. `timing_math_...`：`drivers.h` 里那些**纯换算函数**在宿主上真跑（I²C 的 SCL 高低
//!    电平计数分频、SPI 的 pre/n/h/l 穷举、SYSTIMER→µs、引脚配对、ADC 通道），与 Rust 侧
//!    **独立算出**的真值逐条比对（不复用 C 的式子）。
//! 3. `pin_pairing_and_caps_...`：`chip.toml` 的 `[pin.*].caps` 与芯片包的配对规则、
//!    与保留脚表**逐条对账**（不能把 Flash/USB 脚标成总线脚，也不能漏标能用 I²C 的脚）。
//! 4. `bit_positions_...`：`drivers.h` 里的位号宏 = **厂商 SVD** 的事实（逐字段比对）。
//! 5. `example_...`：`examples/bme280-c3` 真机档出五种产物 + ESP 应用镜像、
//!    `e_machine = 243`、**未定义符号 0 个**、`llvm-nm -u` 空、驱动符号在产物里。
//! 6. `driver_packages_...`：`bosch/bme280`（I²C）与 `winbond/w25q64`（SPI）**源码零改动**
//!    就能为 ESP32-C3 编过 —— 构建前后对驱动包的每个文件取 SHA-256 比对，并断言 12 个
//!    芯片侧钩子**全部**链进了 ELF，且**没有** `__udivdi3`/`__aeabi_*`/`__clzsi2` 这类
//!    运行时符号（RV32IMC 没有 64 位除法指令、`-nostdlib` 也没有 libgcc）。
//!
//! **未验证** ✗：真板（没有 ESP32-C3 开发板，也没有逻辑分析仪）—— I²C 的 400 kHz 波形与
//! 上拉、SPI 的相位/时序、ADC 的实际读数（尤其**未校准**这一点）、SYSTIMER 的实测频率、
//! GPIO matrix 路由下的最高 SCLK，全部没有在硅上量过。本文件证明的是
//! 「寄存器序列、换算、分块、错误码与链接结果正确」，不是「接上器件就能通」。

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
    workspace_root().join("packages/chip/espressif/esp32c3")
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

/// 带 riscv32 后端的 clang（与 `riscv_uart.rs` / `ledc_pwm.rs` 同一策略）。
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

/// `llvm-nm`：优先用 clang 旁边的那个（brew 的 llvm 不在 PATH 里），否则找 PATH。
///
/// 每个候选都**真的跑 `--version`**（不是只看文件在不在）：同目录下若有同名但跑不起来的
/// 文件（坏链接、架构不符），回退到下一候选，而不是把一个坏路径交给调用方。
fn llvm_nm() -> Option<String> {
    let mut cands: Vec<String> = Vec::new();
    if let Some(cc) = riscv_clang() {
        if let Some(p) = Path::new(&cc).parent().map(|d| d.join("llvm-nm")) {
            cands.push(p.display().to_string());
        }
    }
    cands.push("llvm-nm".to_string());
    cands.push("/opt/homebrew/opt/llvm/bin/llvm-nm".to_string());
    cands.into_iter().find(|cand| {
        Command::new(cand)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

/// 编一个宿主程序并跑它，返回 stdout 的每一行（`tag` 用于并发测试各自的目录）。
fn host_run(tag: &str, prelude: &str, lines: &[String]) -> String {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/c3-hal-math-{tag}"));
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

fn numbers(out: &str) -> Vec<u32> {
    out.lines()
        .filter_map(|l| l.trim().parse::<u32>().ok())
        .collect()
}

/// ══ 1. 假外设：真 HAL 源码在宿主上真跑，逐寄存器断言 ═══════════════════════════
#[test]
fn fake_peripherals_prove_the_c3_hal_byte_for_byte() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-esp32c3");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_esp32c3_fake.c");
    let exe = dir.join("hal_fake");
    let (ok, log) = sh(Command::new(&cc).args([
        "-std=gnu11",
        "-Wall",
        "-Wextra",
        "-O1",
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
    // 142 条 = 引脚约定 17 + µs 时基 14 + I²C 初始化/事务/错误 48 + SPI 25 + ADC 14 +
    // GPIO 回归 7 …（数字**只增不减**：少一条说明断言被删了）
    assert_eq!(field("pass"), 153, "断言条数变了（应为 153）：{summary}");
    assert_eq!(field("fail"), 0, "有断言失败：{summary}");
    assert_eq!(
        out.matches("PASS ").count(),
        153,
        "PASS 行数与汇总不一致（有断言被跳过？）"
    );

    // 逐字节的证据：I²C 事务日志、SPI 的 MOSI、ADC 的读数，都在 stdout 里留一份
    for want in [
        "write rc=0 log=SAWWWP",
        "写-读：S A0 W R A1 r r P（重复起始）",
        "probe 的事务形状 S A0 P",
        "spi/MOSI 序列逐字节",
        "adc/单次转换读回脚本值 0x333",
        "PASS pwm_ex/invert=1 ⇒ INV_SEL(bit8) 置起",
        "PASS pwm_ex/invert=0 ⇒ INV_SEL(bit8) 清掉",
        "i2c/地址 NACK ⇒ nack-addr",
        "i2c/仲裁丢失 ⇒ arbitration-lost",
    ] {
        assert!(out.contains(want), "夹具输出里缺少证据 `{want}`：\n{out}");
    }
}

/// I²C 时序的**独立真值**：按 esp-idf `i2c_ll_cal_bus_clk()` 的定义在 Rust 侧重算
/// （不复用 C 的实现）。返回**寄存器值**（`-1` 已算好），顺序与夹具打印一致：
/// `(clk_div_num, scl_low, scl_high, scl_wait_high, sda_hold, sda_sample,
///   rstart_setup, stop_setup, start_hold, stop_hold, tout)`。
#[allow(clippy::type_complexity)]
fn expect_i2c_timing(src: u32, bus: u32) -> [u32; 11] {
    let clkm_div = src / (bus * 1024) + 1;
    let sclk = src / clkm_div;
    let half = sclk / bus / 2;
    let wait_high = if bus >= 80_000 {
        half / 2 - 2
    } else {
        half / 4
    };
    let high = half - wait_high;
    let tout = (5 * half).ilog2() + 2;
    [
        clkm_div - 1,
        half - 1,
        high,
        wait_high,
        half / 4 - 1,
        half / 2 - 1,
        half - 1,
        half - 1,
        half - 1,
        half - 1,
        tout,
    ]
}

/// SPI CLOCK 寄存器的位布局（`spi_reg.h`：CLKCNT_L[5:0] / H[11:6] / N[17:12] /
/// CLKDIV_PRE[21:18] / EQU_SYSCLK[31]），50% 占空比。
fn pack_spi_clock(pre: u32, n: u32) -> u32 {
    let h = ((128 * n + 127) / 256).max(1);
    ((pre - 1) << 18) | ((n - 1) << 12) | ((h - 1) << 6) | (n - 1)
}

/// SPI 时钟的**独立真值**：Rust 侧重做厂商的穷举（n=2..64、pre=round((src/n)/hz) 夹到
/// 1..16、误差相同取更大的 n）。
fn expect_spi_clock(src: u32, hz: u32) -> u32 {
    if hz == 0 || hz > src / 2 || hz < src / 1024 {
        return 0;
    }
    let mut best = (u32::MAX, 0u32, 0u32); // (err, n, pre)
    for n in 2..=64u32 {
        let mut pre = (src / n + hz / 2) / hz;
        if pre == 0 {
            pre = 1;
        }
        if pre > 16 {
            pre = 16;
        }
        let f = src / (pre * n);
        let err = f.abs_diff(hz);
        if err <= best.0 {
            best = (err, n, pre);
        }
    }
    pack_spi_clock(best.2, best.1)
}

#[test]
fn timing_math_runs_on_the_host_and_matches_independent_truth() {
    // ── I²C：40 MHz XTAL 源，慢/标准/快速三档 ──
    let cases = [
        (40_000_000u32, 100_000u32),
        (40_000_000, 400_000),
        (40_000_000, 10_000),
    ];
    let mut lines = Vec::new();
    for (src, bus) in cases {
        lines.push(format!(
            "{{ int ok = zl_c3_i2c_timing({src}u, {bus}u, &t); \
             printf(\"%d %u %u %u %u %u %u %u %u %u %u %u\\n\", ok, t.clk_div_num, \
             t.scl_low, t.scl_high, t.scl_wait_high, t.sda_hold, t.sda_sample, \
             t.rstart_setup, t.stop_setup, t.start_hold, t.stop_hold, t.tout); }}"
        ));
    }
    // 退化输入：频率 0 / 源时钟 0 ⇒ 返回 0（调用方据此点名停机 / 返回 bad-hz）
    lines.push("printf(\"%d\\n\", zl_c3_i2c_timing(40000000u, 0u, &t));".to_string());
    lines.push("printf(\"%d\\n\", zl_c3_i2c_timing(0u, 100000u, &t));".to_string());
    let out = host_run("i2c", "static zl_c3_i2c_timing_t t;\n", &lines);
    let row = |i: usize| -> Vec<u32> {
        out.lines()
            .nth(i)
            .unwrap_or_else(|| panic!("缺第 {i} 行输出：{out}"))
            .split_whitespace()
            .map(|w| w.parse::<u32>().expect("数字"))
            .collect()
    };
    for (i, (src, bus)) in cases.iter().enumerate() {
        let r = row(i);
        assert_eq!(r[0], 1, "({src},{bus}) 应当可表示：{r:?}");
        let want = expect_i2c_timing(*src, *bus);
        assert_eq!(&r[1..], &want[..], "I²C 时序@({src},{bus})");
    }
    assert_eq!(row(cases.len())[0], 0, "bus_hz=0 必须返回不可表示");
    assert_eq!(row(cases.len() + 1)[0], 0, "src_hz=0 必须返回不可表示");

    // ── SPI 时钟：40 MHz XTAL 源的 pre/n/h/l 穷举 ──
    let hz_cases = [1_000_000u32, 4_000_000, 10_000_000, 100_000, 400_000];
    let mut lines = Vec::new();
    for hz in hz_cases {
        lines.push(format!(
            "printf(\"%u\\n\", zl_c3_spi_clock_reg(40000000u, {hz}u));"
        ));
    }
    // 越界：0 / 太慢（< 40M/1024 ≈ 39.06kHz）/ 太快（> 40M/2 = 20MHz）⇒ 0
    for hz in [0u32, 1000, 30_000_000] {
        lines.push(format!(
            "printf(\"%u\\n\", zl_c3_spi_clock_reg(40000000u, {hz}u));"
        ));
    }
    let got = numbers(&host_run("spi", "", &lines));
    assert_eq!(got.len(), hz_cases.len() + 3, "每条都要有输出：{got:?}");
    for (i, hz) in hz_cases.iter().enumerate() {
        assert_eq!(
            got[i],
            expect_spi_clock(40_000_000, *hz),
            "SPI {hz}Hz 的分频寄存器值"
        );
    }
    assert_eq!(
        &got[hz_cases.len()..],
        &[0, 0, 0],
        "不可表示的 SPI 频率必须返回 0"
    );

    // ── SYSTIMER → µs：`(hi & 0xF) << 28 | lo >> 4`（取模 2^32，无 64 位除法）──
    let ticks: [(u32, u32); 6] = [
        (0, 0),
        (0, 15),
        (0, 16),
        (1, 0),
        (16, 0),
        (0xFFFFF, 0xFFFF_FFFF),
    ];
    let lines: Vec<String> = ticks
        .iter()
        .map(|(hi, lo)| format!("printf(\"%u\\n\", zl_c3_systimer_us({hi}u, {lo}u));"))
        .collect();
    let got = numbers(&host_run("us", "", &lines));
    for ((hi, lo), g) in ticks.iter().zip(got.iter()) {
        // 独立真值：52 位计数 ÷16 取低 32 位
        let truth = ((((*hi as u64) << 32) | *lo as u64) / 16) as u32;
        assert_eq!(*g, truth, "SYSTIMER→µs（hi={hi} lo={lo}）");
    }

    // ── 引脚配对 / 保留脚 / ADC 通道 ──
    let lines = vec![
        "printf(\"%u\\n\", (unsigned)(zl_c3_gpio_of(0u, 15u)));".to_string(),
        "printf(\"%u\\n\", (unsigned)(zl_c3_gpio_of(1u, 5u)));".to_string(),
        "printf(\"%u\\n\", (unsigned)(zl_c3_gpio_of(1u, 6u)));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_pin_reserved(11));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_pin_reserved(17));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_pin_reserved(18));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_pin_reserved(19));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_pin_reserved(10));".to_string(),
        "printf(\"%u\\n\", (unsigned)(zl_c3_adc_channel(4)));".to_string(),
        "printf(\"%u\\n\", (unsigned)(zl_c3_adc_channel(5)));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_i2c_pins(4, &sda));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_i2c_pins(3, &sda));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_i2c_pins(10, &sda));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_i2c_pins(20, &sda));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_spi_pins(6, &mosi, &miso));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_spi_pins(10, &mosi, &miso));".to_string(),
        "printf(\"%u\\n\", (unsigned)zl_c3_spi_pins(20, &mosi, &miso));".to_string(),
    ];
    let got = numbers(&host_run(
        "pins",
        "static int sda, mosi, miso, m2;\n",
        &lines,
    ));
    let want = vec![
        15,
        21,
        0xFFFF_FFFF, // 端口 B 的 bit6 不存在（-1）
        1,
        1,
        1,
        1,
        0,
        4,
        0xFFFF_FFFF, // GPIO5 = ADC2，本包不实现
        1,
        0, // 奇数号 SCL
        0, // SCL=10 ⇒ SDA=11 是保留脚
        1, // SCL=20 ⇒ SDA=21
        1,
        0, // SCK=10 ⇒ MISO=12 保留
        0, // SCK=20 ⇒ MISO=22 越界
    ];
    assert_eq!(got.len(), want.len(), "每条都要有输出：{got:?}");
    assert_eq!(got, want, "引脚约定（配对/保留脚/ADC 通道）");
}

/// ══ 3. `[pin.*].caps` 与配对规则/保留脚表逐条对账 ═════════════════════════════
#[test]
fn pin_pairing_and_caps_match_the_chip_package_table() {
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
    assert_eq!(pins.len(), 22, "chip.toml 应有 22 个引脚（GPIO0..21）");
    let gpio_of = |port: &str, bit: u32| -> Option<u32> {
        match port {
            "A" if bit <= 15 => Some(bit),
            "B" if bit <= 5 => Some(16 + bit),
            _ => None,
        }
    };
    let mut i2c = Vec::new();
    let mut spi = Vec::new();
    let mut adc = Vec::new();
    for ((port, bit), caps) in &pins {
        let Some(g) = gpio_of(port, *bit) else {
            continue;
        };
        if caps.iter().any(|c| c == "I2c.Master") {
            i2c.push(g);
        }
        if caps.iter().any(|c| c == "Spi.Master") {
            spi.push(g);
        }
        if caps.iter().any(|c| c == "Adc") {
            adc.push(g);
        }
    }
    // 期望值来自**配对规则**（drivers.h 的「引脚约定」）与**保留脚表**，不是手抄：
    //   I2C：偶数 SCL，且 SCL+1 也可用（11..17 是 VDD_SPI+片内 Flash、18/19 是 USB）
    //   SPI：偶数 SCK，且 SCK+1/SCK+2 都可用
    let reserved = |g: u32| (11..=19).contains(&g);
    let want_i2c: Vec<u32> = (0..=20u32)
        .step_by(2)
        .filter(|g| *g < 21 && !reserved(*g) && !reserved(g + 1))
        .collect();
    let want_spi: Vec<u32> = (0..=20u32)
        .step_by(2)
        .filter(|g| *g < 20 && !reserved(*g) && !reserved(g + 1) && !reserved(g + 2))
        .collect();
    let want_adc: Vec<u32> = (0..=4u32).collect(); // ADC1_CH0..CH4 = GPIO0..4
    assert_eq!(i2c, want_i2c, "I²c.Master 的脚与配对规则不一致");
    assert_eq!(spi, want_spi, "Spi.Master 的脚与配对规则不一致");
    assert_eq!(adc, want_adc, "Adc 的脚与 ADC1 通道表不一致");
    // 保留脚一条都不许标（把 Flash/USB 脚标成总线脚 = 引导用户拆自己的固件）
    for g in 11..=19u32 {
        for cap in ["I2c.Master", "Spi.Master", "Adc"] {
            let bad = pins
                .iter()
                .any(|((p, b), caps)| gpio_of(p, *b) == Some(g) && caps.iter().any(|c| c == cap));
            assert!(!bad, "GPIO{g} 是保留脚，不该有 {cap} 能力");
        }
    }
    // 驱动器自己也认同一张表（非法引脚一律点名停机）
    let src = std::fs::read_to_string(chip_dir().join("registers.c")).expect("读 registers.c");
    for want in [
        "不是本包实现的 I2C 总线脚",
        "不是本包实现的 SPI 总线脚",
        "没有 ADC1 通道",
        "频率不可表示",
        "模式必须是 0..3",
    ] {
        assert!(
            src.contains(want),
            "registers.c 里缺少点名停机文案 `{want}`"
        );
    }
}

/// ══ 3b. 上下拉能力：`Gpio.InputPullDown` 与 `Gpio.InputPullUp` **成对**，且必是输入脚 ══
///
/// `registers.c` 的 `zl_gpio_init_input_pin()` 对 `ZL_PULL_UP/DOWN` 都写同一组 IO_MUX 字段
/// （`FUN_PU`=bit8 / `FUN_PD`=bit7，出处见 `registers.c` 的注释块与 `SOURCE` 的「GPIO 上下拉」节）。
/// 所以芯片包的能力表**不许**只标上拉不标下拉（2026-10-30 补）。
#[test]
fn pins_with_pullup_also_support_pulldown() {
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
    assert!(!pins.is_empty(), "没解析到引脚");
    let mut n_up = 0;
    for ((port, bit), caps) in &pins {
        let has = |c: &str| caps.iter().any(|x| x == c);
        if has("Gpio.InputPullUp") {
            n_up += 1;
            assert!(
                has("Gpio.InputPullDown"),
                "{port}{bit} 标了上拉却没标下拉（同一组 IO_MUX 字段，能力表不该只标一半）"
            );
        }
        if has("Gpio.InputPullDown") {
            assert!(
                has("Gpio.Input") && has("Gpio.InputPullUp"),
                "{port}{bit} 标了下拉但不是「输入脚」或没标上拉：{caps:?}"
            );
        }
    }
    assert_eq!(n_up, 22, "C3 的 22 只 GPIO 都能输入 ⇒ 都该有上拉/下拉");
}

/// ══ 4. 位号 = 厂商 SVD（逐字段）══════════════════════════════════════════════
fn svd_fields(xml: &str, peripheral: &str, register: &str) -> Vec<(String, u32, u32)> {
    // 先缩到**外设**块里：C3 的 SVD 里 `I2C0` 与 `APB_SARADC` 都有 `INT_RAW`/`CTRL`，
    // 不缩范围就会读到别的外设的同名字段（那样断言反而会"过得很巧"）。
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
fn bit_positions_match_the_vendor_svd() {
    let xml = std::fs::read_to_string(chip_dir().join("vendor/esp32c3.svd")).expect("读厂商 SVD");
    let header = chip_dir().join("drivers.h");
    // (SVD 外设, SVD 寄存器, SVD 字段, drivers.h 的 shift 宏, 掩码宏（可选）)
    const FIELDS: &[(&str, &str, &str, &str, Option<&str>)] = &[
        (
            "I2C0",
            "CTR",
            "TRANS_START",
            "ZL_C3_I2C_CTR_TRANS_START_SHIFT",
            None,
        ),
        (
            "I2C0",
            "CTR",
            "MS_MODE",
            "ZL_C3_I2C_CTR_MS_MODE_SHIFT",
            None,
        ),
        ("I2C0", "CTR", "CLK_EN", "ZL_C3_I2C_CTR_CLK_EN_SHIFT", None),
        (
            "I2C0",
            "CTR",
            "ARBITRATION_EN",
            "ZL_C3_I2C_CTR_ARBITRATION_EN_SHIFT",
            None,
        ),
        (
            "I2C0",
            "CTR",
            "CONF_UPGATE",
            "ZL_C3_I2C_CTR_CONF_UPGATE_SHIFT",
            None,
        ),
        (
            "I2C0",
            "FIFO_CONF",
            "NONFIFO_EN",
            "ZL_C3_I2C_FIFO_CONF_NONFIFO_EN_SHIFT",
            None,
        ),
        (
            "I2C0",
            "FIFO_CONF",
            "TX_FIFO_RST",
            "ZL_C3_I2C_FIFO_CONF_TX_FIFO_RST_SHIFT",
            None,
        ),
        (
            "I2C0",
            "FIFO_CONF",
            "RX_FIFO_RST",
            "ZL_C3_I2C_FIFO_CONF_RX_FIFO_RST_SHIFT",
            None,
        ),
        (
            "I2C0",
            "CLK_CONF",
            "SCLK_SEL",
            "ZL_C3_I2C_CLK_CONF_SCLK_SEL_SHIFT",
            None,
        ),
        (
            "I2C0",
            "CLK_CONF",
            "SCLK_ACTIVE",
            "ZL_C3_I2C_CLK_CONF_SCLK_ACTIVE_SHIFT",
            None,
        ),
        (
            "I2C0",
            "SR",
            "BUS_BUSY",
            "ZL_C3_I2C_SR_BUS_BUSY_SHIFT",
            None,
        ),
        (
            "I2C0",
            "SR",
            "ARB_LOST",
            "ZL_C3_I2C_SR_ARB_LOST_SHIFT",
            None,
        ),
        (
            "I2C0",
            "INT_RAW",
            "NACK_INT_RAW",
            "ZL_C3_I2C_INT_NACK_SHIFT",
            None,
        ),
        (
            "I2C0",
            "INT_RAW",
            "TIME_OUT_INT_RAW",
            "ZL_C3_I2C_INT_TIME_OUT_SHIFT",
            None,
        ),
        (
            "I2C0",
            "INT_RAW",
            "TRANS_COMPLETE_INT_RAW",
            "ZL_C3_I2C_INT_TRANS_COMPLETE_SHIFT",
            None,
        ),
        (
            "I2C0",
            "INT_RAW",
            "ARBITRATION_LOST_INT_RAW",
            "ZL_C3_I2C_INT_ARBITRATION_LOST_SHIFT",
            None,
        ),
        ("SPI2", "CMD", "USR", "ZL_C3_SPI_CMD_USR_SHIFT", None),
        ("SPI2", "CMD", "UPDATE", "ZL_C3_SPI_CMD_UPDATE_SHIFT", None),
        (
            "SPI2",
            "USER",
            "DOUTDIN",
            "ZL_C3_SPI_USER_DOUTDIN_SHIFT",
            None,
        ),
        (
            "SPI2",
            "USER",
            "CK_OUT_EDGE",
            "ZL_C3_SPI_USER_CK_OUT_EDGE_SHIFT",
            None,
        ),
        (
            "SPI2",
            "USER",
            "USR_MOSI",
            "ZL_C3_SPI_USER_USR_MOSI_SHIFT",
            None,
        ),
        (
            "SPI2",
            "USER",
            "USR_MISO",
            "ZL_C3_SPI_USER_USR_MISO_SHIFT",
            None,
        ),
        (
            "SPI2",
            "CTRL",
            "WR_BIT_ORDER",
            "ZL_C3_SPI_CTRL_WR_BIT_ORDER_SHIFT",
            None,
        ),
        (
            "SPI2",
            "CTRL",
            "RD_BIT_ORDER",
            "ZL_C3_SPI_CTRL_RD_BIT_ORDER_SHIFT",
            None,
        ),
        (
            "SPI2",
            "MISC",
            "CK_IDLE_EDGE",
            "ZL_C3_SPI_MISC_CK_IDLE_EDGE_SHIFT",
            None,
        ),
        (
            "SPI2",
            "MISC",
            "CS_KEEP_ACTIVE",
            "ZL_C3_SPI_MISC_CS_KEEP_ACTIVE_SHIFT",
            None,
        ),
        (
            "SPI2",
            "CLOCK",
            "CLKCNT_N",
            "ZL_C3_SPI_CLOCK_CLKCNT_N_SHIFT",
            Some("ZL_C3_SPI_CLOCK_CLKCNT_N_MASK"),
        ),
        (
            "SPI2",
            "CLOCK",
            "CLKCNT_H",
            "ZL_C3_SPI_CLOCK_CLKCNT_H_SHIFT",
            Some("ZL_C3_SPI_CLOCK_CLKCNT_H_MASK"),
        ),
        (
            "SPI2",
            "CLOCK",
            "CLKCNT_L",
            "ZL_C3_SPI_CLOCK_CLKCNT_L_SHIFT",
            Some("ZL_C3_SPI_CLOCK_CLKCNT_L_MASK"),
        ),
        (
            "SPI2",
            "CLOCK",
            "CLKDIV_PRE",
            "ZL_C3_SPI_CLOCK_CLKDIV_PRE_SHIFT",
            Some("ZL_C3_SPI_CLOCK_CLKDIV_PRE_MASK"),
        ),
        (
            "SPI2",
            "CLOCK",
            "CLK_EQU_SYSCLK",
            "ZL_C3_SPI_CLOCK_EQU_SYSCLK_SHIFT",
            None,
        ),
        (
            "SPI2",
            "DMA_INT_RAW",
            "TRANS_DONE_INT_RAW",
            "ZL_C3_SPI_INT_TRANS_DONE_SHIFT",
            None,
        ),
        (
            "SPI2",
            "CLK_GATE",
            "CLK_EN",
            "ZL_C3_SPI_CLK_GATE_CLK_EN_SHIFT",
            None,
        ),
        (
            "SPI2",
            "CLK_GATE",
            "MST_CLK_ACTIVE",
            "ZL_C3_SPI_CLK_GATE_MST_CLK_ACTIVE_SHIFT",
            None,
        ),
        (
            "SPI2",
            "CLK_GATE",
            "MST_CLK_SEL",
            "ZL_C3_SPI_CLK_GATE_MST_CLK_SEL_SHIFT",
            None,
        ),
        (
            "APB_SARADC",
            "CTRL",
            "SARADC_SAR_CLK_GATED",
            "ZL_C3_ADC_CTRL_SAR_CLK_GATED_SHIFT",
            None,
        ),
        (
            "APB_SARADC",
            "CTRL",
            "SARADC_SAR_CLK_DIV",
            "ZL_C3_ADC_CTRL_SAR_CLK_DIV_SHIFT",
            Some("ZL_C3_ADC_CTRL_SAR_CLK_DIV_MASK"),
        ),
        (
            "APB_SARADC",
            "CTRL",
            "SARADC_XPD_SAR_FORCE",
            "ZL_C3_ADC_CTRL_XPD_SAR_FORCE_SHIFT",
            Some("ZL_C3_ADC_CTRL_XPD_SAR_FORCE_MASK"),
        ),
        (
            "APB_SARADC",
            "ONETIME_SAMPLE",
            "SARADC_ONETIME_ATTEN",
            "ZL_C3_ADC_ONETIME_ATTEN_SHIFT",
            Some("ZL_C3_ADC_ONETIME_ATTEN_MASK"),
        ),
        (
            "APB_SARADC",
            "ONETIME_SAMPLE",
            "SARADC_ONETIME_CHANNEL",
            "ZL_C3_ADC_ONETIME_CHANNEL_SHIFT",
            Some("ZL_C3_ADC_ONETIME_CHANNEL_MASK"),
        ),
        (
            "APB_SARADC",
            "ONETIME_SAMPLE",
            "SARADC_ONETIME_START",
            "ZL_C3_ADC_ONETIME_START_SHIFT",
            None,
        ),
        (
            "APB_SARADC",
            "CLKM_CONF",
            "CLK_EN",
            "ZL_C3_ADC_CLKM_CONF_CLK_EN_SHIFT",
            None,
        ),
        (
            "APB_SARADC",
            "CLKM_CONF",
            "CLK_SEL",
            "ZL_C3_ADC_CLKM_CONF_CLK_SEL_SHIFT",
            None,
        ),
        (
            "APB_SARADC",
            "FSM_WAIT",
            "SARADC_RSTB_WAIT",
            "ZL_C3_ADC_FSM_WAIT_RSTB_SHIFT",
            Some("ZL_C3_ADC_FSM_WAIT_MASK"),
        ),
    ];
    // **注意**：`APB_SARADC` 的 SVD 字段名带 `SARADC_` 前缀（`SARADC_ONETIME_ATTEN` /
    // `SARADC_ONETIME_CHANNEL` / `SARADC_XPD_SAR_FORCE` / `SARADC_RSTB_WAIT`），
    // 而 esp-idf 的 `apb_saradc_reg.h` 里叫 `ONETIME_ATTEN` / `ONETIME_CHANNEL` /
    // `XPD_SAR_FORCE` / `RSTB_WAIT` —— **名字不同、位号一致**。这里按 SVD 的名字取
    // 期望值、拿我们按 esp-idf 名字起的宏去对：两处独立来源互相核对。
    // ① 期望值来自 SVD；先确认真的解到了（否则这条测试会"空过"）
    let mut wants = Vec::new();
    for (periph, reg, field, shift, mask) in FIELDS {
        let fs = svd_fields(&xml, periph, reg);
        assert!(!fs.is_empty(), "SVD 里应有 {periph}.{reg} 的字段");
        let (_, off, w) = fs
            .iter()
            .find(|(n, _, _)| n == field)
            .unwrap_or_else(|| panic!("SVD 的 {periph}.{reg} 里应有字段 {field}：{fs:?}"));
        wants.push((shift.to_string(), *off, *w, mask.map(|m| m.to_string())));
    }
    // ② 让 C 编译器把宏的值打印出来（宏是唯一来源）
    let root = workspace_root();
    let out_dir = root.join("target/zl-e2e/c3-hal-fields");
    std::fs::create_dir_all(&out_dir).expect("建临时目录");
    let mut code = String::from("#include <stdio.h>\n");
    code.push_str(&format!("#include \"{}\"\n", header.display()));
    code.push_str("int main(void) {\n");
    for (i, (shift, off, w, mask)) in wants.iter().enumerate() {
        code.push_str(&format!(
            "  printf(\"shift {i} %u %u\\n\", (unsigned)({shift}), (unsigned)({off}));\n"
        ));
        if let Some(m) = mask {
            code.push_str(&format!(
                "  printf(\"mask {i} %u %u\\n\", (unsigned)({m}), (unsigned)({w}));\n"
            ));
        }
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
    // ③ 逐条比对
    let mut checked = 0usize;
    for line in out.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let kind = f.first().copied().unwrap_or("");
        let idx: usize = f[1].parse().expect("序号");
        let got: u32 = f[2].parse().expect("宏的值");
        let want: u32 = f[3].parse().expect("SVD 的期望值");
        match kind {
            "shift" => {
                assert_eq!(
                    got, want,
                    "宏 {} 的 shift 应等于 SVD 的 bitOffset",
                    wants[idx].0
                );
                checked += 1;
            }
            "mask" => {
                assert_eq!(
                    got,
                    if want >= 32 {
                        0xFFFF_FFFF
                    } else {
                        (1u32 << want) - 1
                    },
                    "宏 {} 的掩码应与 SVD 字段宽度 {want} 一致（宽度不符 = 会写到相邻字段）",
                    wants[idx].3.clone().unwrap_or_default()
                );
                checked += 1;
            }
            other => panic!("未预期的输出行：{other}"),
        }
    }
    assert_eq!(
        checked,
        FIELDS.len() + FIELDS.iter().filter(|f| f.4.is_some()).count(),
        "比对的条数不对"
    );
}

/// `zl build` 从工程目录跑的产物目录（slug：`<arch>-release-src-main`）。
fn build_dir(proj: &Path) -> PathBuf {
    proj.join("target/zl-build/rv32imc-release-src-main")
}

fn nm(elf: &Path) -> String {
    let Some(nm) = llvm_nm() else {
        return String::new();
    };
    let Ok(out) = Command::new(nm).arg(elf).output() else {
        return String::new();
    };
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn nm_undefined(elf: &Path) -> Option<String> {
    let nm = llvm_nm()?;
    let out = Command::new(nm).arg("-u").arg(elf).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

/// ESP32-C3 的 IRAM 窗口（DRAM 窗口 `0x3FC80000..0x3FCE0000` 的 `+0x70_0000` 别名）。
const C3_IRAM: (u32, u32) = (0x4038_0000, 0x403E_0000);
/// ESP32-C3 的 IROM 窗口（芯片包 `flash_origin` + `flash_len`）。
const C3_IROM: (u32, u32) = (0x4200_0000, 0x4280_0000);

/// 构建形态：**vendor 了 esp-idf 的芯片包会把启动契约换人**。
///
/// * `Idf`：入口是 IDF 的 `call_start_cpu0`（`IRAM_ATTR`，落 IRAM）；
/// * `Bare`：入口是 Flash 起始处的 `Reset_Handler`（本仓库的 `startup_riscv.c`）。
///
/// 判据取**产物符号表**，不靠环境变量猜；两种形态都必须能独立断言。
fn is_idf_form(obj: &zl_link::ObjectFile) -> bool {
    obj.symbols.contains_key("call_start_cpu0")
}

/// `llvm-nm -u` 的输出按**绑定**分流：`U`/`u` 是强未定义（真缺符号），小写 `w` 是弱未定义
/// （esp-idf 的钩子：没实现就是"不挂这个钩子"，链接合法）。
fn split_nm_undefined(text: &str) -> (Vec<String>, Vec<String>) {
    let mut strong = Vec::new();
    let mut weak = Vec::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        // `-u` 不打印地址 ⇒ 第一个 token 就是类型列（`U` / `w` / …）
        let (Some(kind), Some(name)) = (it.next(), it.next()) else {
            continue;
        };
        match kind {
            "w" | "v" => weak.push(name.to_string()),
            _ => strong.push(name.to_string()),
        }
    }
    (strong, weak)
}

/// 入口断言：**按构建形态**判"入口落在正确的地址窗口"，不因为换了启动链就删掉判别力。
fn assert_entry_matches_form(obj: &zl_link::ObjectFile, elf: &[u8], idf: bool, label: &str) {
    let entry = zl_link::entry_point(elf).expect("应有入口点");
    if idf {
        assert!(
            (C3_IRAM.0..C3_IRAM.1).contains(&entry),
            "{label}：IDF 形态的入口应在 IRAM（0x{:08X}..0x{:08X}），实际 0x{entry:08X}",
            C3_IRAM.0,
            C3_IRAM.1
        );
        assert_eq!(
            obj.symbols.get("call_start_cpu0"),
            Some(&entry),
            "{label}：IDF 形态的入口必须就是 `call_start_cpu0`（IDF 链接脚本的 ENTRY）"
        );
    } else {
        assert!(
            (C3_IROM.0..C3_IROM.1).contains(&entry),
            "{label}：裸机形态的入口应在 IROM（0x{:08X}..0x{:08X}），实际 0x{entry:08X}",
            C3_IROM.0,
            C3_IROM.1
        );
        assert!(
            obj.symbols.contains_key("Reset_Handler"),
            "{label}：裸机形态的入口应是 Flash 起始处的 Reset_Handler"
        );
    }
}

/// 未定义符号断言：**强符号一个都不许有**；IDF 形态允许 esp-idf 静态库的**弱**钩子
/// （`block_absorb_post_hook` / `esp_task_wdt_isr_user_handler` / `port_start_app_hook`），
/// 裸机形态连弱符号也不许有。
fn assert_no_undefined(obj: &zl_link::ObjectFile, elf: &Path, idf: bool, label: &str) {
    // 结构化解析：`zl_link::parse_elf` 已按 ELF 绑定把**弱**未定义滤掉，剩下的都是强未定义。
    assert!(
        obj.undefined.is_empty(),
        "{label}：产物还有强未定义符号：{:?}",
        obj.undefined
    );
    // 外部工具再核一遍：按 `nm` 的类型列分流（别把 `w` 当成 `U`）。
    match nm_undefined(elf) {
        Some(text) => {
            let (strong, weak) = split_nm_undefined(&text);
            assert!(
                strong.is_empty(),
                "{label}：`llvm-nm -u` 还有强未定义符号：{strong:?}\n原始输出：{text}"
            );
            if idf {
                eprintln!(
                    "{label}：允许的 IDF 弱未定义钩子 {} 个（`w`）：{weak:?}",
                    weak.len()
                );
            } else {
                assert!(
                    weak.is_empty(),
                    "{label}（裸机形态）不该有未定义符号（含弱）：{weak:?}\n原始输出：{text}"
                );
            }
        }
        None => eprintln!(
            "跳过 llvm-nm -u（{label}）：本机没有 llvm-nm；结构化解析已断言强未定义符号为空"
        ),
    }
}

/// `nm` 的完整符号表里，`name` 是否以**未定义**形态出现（`U`/`u`）。
///
/// `nm` 的列是 `[地址] 类型 名字`（有地址时三列、没有时两列），所以从尾部往前看两列。
fn nm_symbol_is_undefined(syms: &str, name: &str) -> bool {
    syms.lines().any(|line| {
        let mut cols: Vec<&str> = line.split_whitespace().collect();
        let Some(n) = cols.pop() else {
            return false;
        };
        n == name && matches!(cols.last(), Some(&"U") | Some(&"u"))
    })
}

/// 运行时符号断言：裸机形态**不许出现**（`-nostdlib` 下只能来自误拉的 libgcc）；
/// IDF 形态由 `esp32c3.rom.libgcc.ld` **定义在 ROM 地址**（`nm` 类型 `A`，IDF 官方构建
/// 也用同一份）⇒ 只要求它们**不是未定义**，不能把"定义在 ROM"误判成"没接运行时"。
fn assert_no_runtime_symbols(syms: &str, idf: bool, label: &str) {
    for bad in FORBIDDEN {
        if idf {
            assert!(
                !nm_symbol_is_undefined(syms, bad),
                "{label}：`{bad}` 是**未定义**符号（IDF 形态应由 ROM libgcc 定义）：\n{syms}"
            );
        } else {
            assert!(
                !syms.contains(bad),
                "{label}：产物里不该有 `{bad}`（-nostdlib 下没有运行时）"
            );
        }
    }
}

/// 12 个芯片侧钩子：cgen 的 `zl_i2c_*` / `zl_spi_*` / `zl_adc_*` / µs glue 全落到它们上。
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
    "zl_chip_us_now",
    "zl_delay_us",
];

/// 64 位除法 / 软浮点 / clz 的运行时符号：`-nostdlib` 下出现一个就是链接期 undefined。
const FORBIDDEN: &[&str] = &[
    "__udivdi3",
    "__divdi3",
    "__umoddi3",
    "__moddi3",
    "__muldi3",
    "__clzsi2",
    "__ctzsi2",
    "__aeabi_uldivmod",
    "__aeabi_ldivmod",
    "__aeabi_fmul",
    "__aeabi_dmul",
];

/// ══ 5. 示例：`examples/bme280-c3` 真机档端到端 ═══════════════════════════════
#[test]
fn example_builds_end_to_end_on_the_esp32c3() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let e2e = common::e2e_dir("hal-esp32c3-example");
    let (ok, log) = sh(Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "zhul/rv32imc",
            "--cc",
            &cc,
            "examples/bme280-c3/main.zl",
        ])
        // **X1**：cwd 是本测试自己的构建目录（`docs/22` §5 X1）。
        .current_dir(&e2e));
    assert!(ok, "BME280 的 ESP32-C3 示例应能构建：\n{log}");
    let dir = e2e.join("target/zl-build/rv32imc-release-bme280-c3-main");
    for name in [
        "app.elf",
        "app.bin",
        "app.hex",
        "app.sym",
        "app.map",
        "app.espimage.bin",
    ] {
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
    let idf = is_idf_form(&obj);
    assert_entry_matches_form(&obj, &elf, idf, "BME280 示例");
    assert_no_undefined(&obj, &elf_path, idf, "BME280 示例");
    let syms = nm(&elf_path);
    for want in ["zl_i2c_init_pin", "zl_i2c_write_read_pin"] {
        assert!(
            syms.contains(want),
            "产物里缺少 `{want}`（I²C 驱动没被链进来）"
        );
    }
    assert_no_runtime_symbols(&syms, idf, "BME280 示例");
}

/// ══ 6. 驱动包**源码零改动**就能为 ESP32-C3 编过（本批的验收核心）═════════════
#[test]
fn driver_packages_compile_unmodified_for_the_esp32c3() {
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

    // ② 造一个工程：I²C（BME280）+ SPI（W25Q64）+ ADC + µs，把 12 个钩子全用到
    let proj = root.join("target/zl-e2e/c3-driver-unmodified");
    let _ = std::fs::remove_dir_all(&proj);
    std::fs::create_dir_all(proj.join("src")).expect("建工程目录");
    std::fs::write(
        proj.join("zl.toml"),
        format!(
            "[package]\nname        = \"acme/c3-driver-unmodified\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"驱动包零改动 × ESP32-C3\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"espressif/esp32c3\" = {{ path = \"{}\" }}\n\
             \"bosch/bme280\" = {{ path = \"{}\" }}\n\
             \"winbond/w25q64\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32c3").display(),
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
            "zhul/rv32imc",
            "--cc",
            &cc,
            "src/main.zl",
        ])
        .current_dir(&proj));
    assert!(ok, "驱动包（零改动）+ ESP32-C3 应能构建：\n{log}");

    // ③ 构建之后：驱动包一个字节都没变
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

    // ④ ELF：六项产物 + 12 个钩子全部在、未定义符号 0 个、无运行时符号
    let dir = build_dir(&proj);
    for name in [
        "app.elf",
        "app.bin",
        "app.hex",
        "app.sym",
        "app.map",
        "app.espimage.bin",
    ] {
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
    let idf = is_idf_form(&obj);
    assert_entry_matches_form(&obj, &elf, idf, "驱动包零改动工程");
    assert_no_undefined(&obj, &elf_path, idf, "驱动包零改动工程");
    let syms = nm(&elf_path);
    for want in HOOKS {
        assert!(
            syms.contains(want),
            "产物里缺少芯片钩子 `{want}`（这个外设在 C3 上没接上）\n符号表：\n{syms}"
        );
    }
    assert_no_runtime_symbols(&syms, idf, "驱动包零改动工程");
    // ⑤ **驱动包自己的函数也在产物里**：release 档（-O2）会把它们内联进调用者，符号表里
    // 看不到 —— 所以另做一次 **debug** 构建，断言 `zl_fn_<命名空间>_<名字>__<函数>` 在。
    // 这一条证明"驱动包真的被编进这份固件"，不是"编过就被 gc 光"。
    let (ok, log) = sh(Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--target",
            "zhul/rv32imc",
            "--cc",
            &cc,
            "src/main.zl",
        ])
        .current_dir(&proj));
    assert!(ok, "debug 档也应能构建（驱动符号断言用）：\n{log}");
    let dbg_elf = proj.join("target/zl-build/rv32imc-debug-src-main/app.elf");
    assert!(dbg_elf.is_file(), "缺 debug 产物：{}", dbg_elf.display());
    let dbg_syms = nm(&dbg_elf);
    for want in [
        "zl_fn_bosch_bme280__verify_id",
        "zl_fn_winbond_w25q64__verify_jedec",
    ] {
        assert!(
            dbg_syms.contains(want),
            "debug 产物里缺少驱动符号 `{want}`（驱动包没被编进固件？）\n{dbg_syms}"
        );
    }
    // debug 档同样按形态核：入口 + 强未定义（IDF 弱钩子允许）
    let dbg_bytes = std::fs::read(&dbg_elf).expect("读 debug ELF");
    let dbg_obj = zl_link::parse_elf(&dbg_bytes).expect("解析 debug ELF");
    let dbg_idf = is_idf_form(&dbg_obj);
    assert_entry_matches_form(&dbg_obj, &dbg_bytes, dbg_idf, "驱动包零改动工程（debug）");
    assert_no_undefined(&dbg_obj, &dbg_elf, dbg_idf, "驱动包零改动工程（debug）");
    // ⑤ 生成的 C：句柄 → 引脚函数的那一层 glue 在（引脚号来自 `on chip.gpioX`）
    let c = std::fs::read_to_string(dir.join("main.c")).expect("读生成的 main.c");
    for want in [
        "zl_i2c_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_i2c_hz[i]);",
        "zl_spi_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_spi_hz[i], zl_spi_mode[i], 0u);",
        "zl_adc_init_pin(zl_pins[i].port, zl_pins[i].bit);",
        "zl_i2c_write_pin(",
        "zl_i2c_read_pin(",
        "zl_i2c_write_read_pin(",
        "zl_i2c_probe_pin(",
        "zl_spi_transfer_pin(",
        "zl_spi_write_pin(",
        "zl_adc_read_pin(",
        "u32 zl_us_now(void) { return zl_chip_us_now(); }",
        "void zl_busy_wait_us(u32 us) { zl_delay_us(us); }",
    ] {
        assert!(c.contains(want), "生成的 C 里缺少 `{want}`：\n{c}");
    }
    // 引脚描述符：I²C 在 GPIO4（端口 A=0、位 4）、SPI 在 GPIO2、ADC 在 GPIO1
    for want in ["{ 0u, 4u,", "{ 0u, 2u,", "{ 0u, 1u,"] {
        assert!(c.contains(want), "生成的 C 里缺少引脚常量 `{want}`：\n{c}");
    }
}

/// 只用**已有的**驱动包 + 芯片包写成的最小工程（一行都不改驱动）：
/// I²C 读/写/写-读/探测、SPI 传输/只写、ADC 读、µs 时基与忙等**全部走一遍**。
const ZERO_CHANGE_APP: &str = r#"import "espressif/esp32c3" as chip
import "bosch/bme280" as bme
import "winbond/w25q64" as flash

periph bus: I2c.Master(speed = Fast) on chip.gpio4
periph sflash: Spi.Master(mode = 0, hz = 1_000_000) on chip.gpio2
periph cs: Gpio.Output on chip.gpio10
periph adc0: Adc on chip.gpio1
periph led: Gpio.Output on chip.gpio8

state S = {
  reg: u8[1] = [0xD0u8]
  id: u8[1] = [0u8]
  cal: u8[26] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
  ch: u8[7] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
  raw: u8[8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
  jid: u8[3] = [0u8, 0u8, 0u8]
  jw: u8[1] = [0u8]
  ads: u32 = 0
  present: bool = false
  code: u8 = 0
  dt: u32 = 0
}

every 1s {
  let t = us_now()
  state.reg[0] = bme.REG_ID
  state.code = bme.verify_id(bus, bme.ADDR_GND, state.reg, state.id)
  state.reg[0] = bme.REG_CALIB
  state.code = bme.read_calib(bus, bme.ADDR_GND, state.reg, state.cal)
  state.reg[0] = bme.REG_CALIB_H
  state.code = bme.read_calib_h(bus, bme.ADDR_GND, state.reg, state.ch)
  state.present = bus.probe(bme.ADDR_GND)
  state.code = match bus.write(bme.ADDR_GND, state.reg) {
    Ok => 0u8
    Nack => 1u8
    Timeout => 2u8
    ArbitrationLost => 3u8
  }
  state.code = match bus.read(bme.ADDR_GND, inout state.raw) {
    Ok => 0u8
    Nack => 1u8
    Timeout => 2u8
    ArbitrationLost => 3u8
  }
  state.code = flash.verify_jedec(sflash, cs, state.jid)
  state.code = flash.wait_ready(sflash, cs, state.jw, 8u32)
  sflash.write(state.jw)
  state.ads = adc0.read()
  busy_wait_us(10u32)
  state.dt = us_since(t)
  led.toggle()
}
"#;

/// SHA-256（构建前后比对驱动包源码用；不引第三方 crate —— 本 crate 的 dev-deps 里没有）。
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
    // "文件没变"的判据必须自己先对：空串 / "abc" 是两个公开的已知答案
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
