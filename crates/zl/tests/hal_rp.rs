//! **HAL-RP2040 / RP2350 的四路新钩子**：I²C / SPI / ADC / 微秒时基 ——
//! 全部断言都不依赖硬件（真板一律未验证，见文末）。
//!
//! 为什么要这一条：`docs/15` 的下一步写着「HAL-RP2040（RP2040/RP2350 的 I²C/SPI/ADC/µs）」。
//! 两个芯片包此前只有 GPIO 与毫秒节拍；`I2c.Master` / `Spi.Master` / `Adc` / `us_now` 绑上去
//! 都是链接期/编译期点名报缺符号。本文件证明这四路**真的接上了**，而且**驱动包一行不改**。
//!
//! 六个角度（每个都是"真跑"或"真编译"，没有一个是"看代码觉得对"）：
//!
//! 1. `fixture_*`：把两个芯片包的 `registers.c`（**真源码，一行未改**，只有两道 `cpsid/cpsie`
//!    被 `ZL_CHIP_HOST_TEST` 关掉）编进宿主夹具 `crates/zl/tests/fixtures/hal_rp_fake.c`。
//!    夹具把两个访存入口（`ZL_RP_RD32` / `ZL_RP_WR32`）接到假 MMIO + 设备模型
//!    （I²C 从机、SPI 移位器、ADC、64 位 µs 计数器、RESETS 别名）上，跑 **129 条**断言：
//!    逐寄存器（分频/命令/状态/焊盘/FUNCSEL）、逐字节事务日志（`S a0W 00 11 22 P` 这种形状）、
//!    µs 的 64 位低半与两处回绕、以及 **14 条具名错误路径** + 4 条 `panic` 路径。
//! 2. `timing_math_*`：`drivers.h` 里的纯换算函数（I²C 的 HCNT/LCNT/SPKLEN/SDA_HOLD、
//!    SPI 的 CPSDVSR/SCR、ADC 的 mV 换算）在宿主上真跑，与 Rust 侧**按 pico-sdk 算法独立重算**
//!    的真值逐条比对（不复用 C 的式子）。
//! 3. `caps_*`：`chip.toml` 的 `[pin.*].caps` ↔ **数据手册 GPIO 功能表**（在 Rust 侧独立抄一份）
//!    ↔ 驱动自己的 `zl_rp_i2c_pins` / `zl_rp_spi_pins` / `zl_rp_adc_channel` 三处逐脚一致。
//! 4. `bit_positions_*`：`periph.h` 里每个常量 ↔ **入库 pico-sdk 原文的 `#define`**（逐条解 `_u(0x…)`），
//!    所以"手抄寄存器表"这件事被机器盯着；两个包各自对**自己那份**原文比（ADC 的 AINSEL 宽度不同）。
//! 5. `driver_packages_*`：`bosch/bme280`（I²C）与 `winbond/w25q64`（SPI）**源码零改动**，
//!    分别对 `zhul/cortex-m0plus`（RP2040）与 `zhul/cortex-m33`（RP2350）编过 ——
//!    构建前后逐文件 SHA-256 相同、12 个芯片钩子全部进 ELF、`llvm-nm -u` 为空、
//!    产物里没有 `__aeabi_llsl/llsr/lasr` 与 `__udivdi3/__aeabi_uldivmod` 这类运行时符号。
//! 6. `example_*`：`examples/bme280-rp` 端到端出五种产物（RP2040 还带二级引导）。
//!
//! **`__aeabi_llsl/llsr/lasr` 的处置（本批的重点之一）**：RP 的系统定时器是 **64 位** 1 MHz
//! 计数器，但 `us_now()` 承诺的是 **32 位 µs 时基**（无符号差），所以驱动只读 `TIMERAWL`
//! （低 32 位，一次 32 位读原子完成），**不做** 64 位拼接 —— 于是 M0+ 上根本不会拉出那三个
//! 64 位移位助手（本仓库的运行时也**没有**提供它们）。这不是"遗憾地没用上"，而是**证明不需要**：
//! 第 5 个角度的 `llvm-nm -u` 为空 + 符号表里没有 `__aeabi_ll*`。
//!
//! **未验证** ✗：真板（没有 Pico / Pico 2，也没有逻辑分析仪）—— I²C 的 100k/400k 波形与上拉、
//! SPI 的模式 0..3 相位、ADC 的实际读数（**未校准**）、µs 时基的实测精度、以及"RP 的时钟树
//! 到底被配成了多少"（本包**没有**实现时钟树，见 SOURCE 的点名缺口）全部没有硅上数据。
//! 本文件证明的是「寄存器序列、换算、错误码与链接结果正确」，不是「接上器件就能通」。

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

fn chip_dir(chip: &str) -> PathBuf {
    workspace_root()
        .join("packages/chip/raspberrypi")
        .join(chip)
}

/// (芯片包名, 目标, 手册功能表的名字)
const CHIPS: &[(&str, &str, &str)] = &[
    (
        "rp2040",
        "zhul/cortex-m0plus",
        "RP2040 数据手册 §1.4.3 Table 2（PDF p.12–13）",
    ),
    (
        "rp2350",
        "zhul/cortex-m33",
        "RP2350 数据手册 §1.2.3 Table 3（PDF p.18–20，页脚 17–19）",
    ),
];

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

fn llvm_nm() -> Option<String> {
    for cand in ["llvm-nm", "/opt/homebrew/opt/llvm/bin/llvm-nm"] {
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

fn nm(elf: &Path) -> String {
    let Some(nm) = llvm_nm() else {
        return String::new();
    };
    let Ok(out) = Command::new(nm).arg(elf).output() else {
        return String::new();
    };
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn nm_sized(elf: &Path) -> String {
    let Some(nm) = llvm_nm() else {
        return String::new();
    };
    let Ok(out) = Command::new(nm).arg("-S").arg(elf).output() else {
        return String::new();
    };
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn nm_undefined(elf: &Path) -> String {
    let Some(nm) = llvm_nm() else {
        return String::new();
    };
    let Ok(out) = Command::new(nm).arg("-u").arg(elf).output() else {
        return String::new();
    };
    String::from_utf8_lossy(&out.stdout).to_string()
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

/// 64 位除法/移位/软浮点的运行时符号：`-nostdlib` 下出现一个就是链接期 undefined。
/// **`__aeabi_llsl/llsr/lasr` 在这张表里**（本批要证明的两个目标都不需要它们）。
const FORBIDDEN: &[&str] = &[
    "__aeabi_llsl",
    "__aeabi_llsr",
    "__aeabi_lasr",
    "__aeabi_lmul",
    "__aeabi_uldivmod",
    "__aeabi_ldivmod",
    "__aeabi_uidivmod",
    "__udivdi3",
    "__divdi3",
    "__umoddi3",
    "__muldi3",
    "__clzsi2",
    "__multi3",
];

/// ══ 1. 假外设：真 HAL 源码在宿主上真跑，逐寄存器断言 ═══════════════════════════
#[test]
fn fixture_proves_the_rp_hal_byte_for_byte() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    for (chip, _target, table) in CHIPS {
        let dir = root.join(format!("target/zl-e2e/hal-{chip}-fake"));
        std::fs::create_dir_all(&dir).expect("建临时目录");
        let fixture = root.join("crates/zl/tests/fixtures/hal_rp_fake.c");
        let exe = dir.join("hal_fake");
        let (ok, log) = sh(Command::new(&cc).args([
            "-std=gnu11",
            "-Wall",
            "-Wextra",
            "-O1",
            // 板级包的 `[clock] sysclk_hz = 132MHz`（packages/board/raspberrypi/pico|pico2）；
            // 这样夹具里的期望值就是"真工程里会用的那个基数"。
            "-DZL_CLOCK_SYSCLK_HZ=132000000u",
            "-DZL_CHIP_HOST_TEST",
            "-I",
            chip_dir(chip).to_str().unwrap(),
            "-I",
            root.join("crates/zl-rt/runtime").to_str().unwrap(),
            fixture.to_str().unwrap(),
            "-o",
            exe.to_str().unwrap(),
        ]));
        assert!(ok, "假外设夹具应能编过（{chip}，真 registers.c）：\n{log}");
        assert!(
            !log.contains("warning:"),
            "夹具应当零警告（{chip}；位号/寄存器写错的第一道门槛）：\n{log}"
        );

        let (ok, out) = sh(&mut Command::new(&exe));
        println!("{out}");
        assert!(ok, "假外设夹具的断言有失败（{chip}）：\n{out}");

        let summary = out
            .lines()
            .find(|l| l.starts_with("SUMMARY "))
            .unwrap_or_else(|| panic!("夹具没有打印 SUMMARY（{chip}）：{out}"));
        let field = |key: &str| -> u32 {
            summary
                .split_whitespace()
                .find_map(|w| w.strip_prefix(&format!("{key}=")))
                .and_then(|v| v.parse().ok())
                .unwrap_or_else(|| panic!("SUMMARY 里没有 {key}：{summary}"))
        };
        // 136 条 = 引脚表 7 + 错误码名字 3 + µs 12 + I2C 初始化 23 + I2C 事务 11 +
        // I2C 错误路径 17 + SPI 27 + ADC 22（含 2026-11-02 扩展接口 7 条）+ GPIO/节拍 14 …
        // （数字**只增不减**：少一条说明断言被删了）
        assert_eq!(
            field("pass"),
            136,
            "断言条数变了（{chip}，应为 136）：{summary}"
        );
        assert_eq!(field("fail"), 0, "有断言失败（{chip}）：{summary}");
        assert_eq!(
            out.matches("PASS ").count(),
            136,
            "PASS 行数与汇总不一致（{chip}；有断言被跳过？）"
        );
        // 逐字节的证据留在 stdout 里
        for want in [
            "i2c/写 3 字节 rc=0 log=S a0W 00 11 22 P",
            "i2c/读 2 字节 rc=0 log=S a0R r r P",
            "有重复起始（Sr）",
            "spi/MOSI 序列逐字节",
            "adc/单次转换读回脚本值 0x333",
            "adc_ex/10 位读回 = 脚本值右移 2 位（0xABC>>2 = 0x2AF）",
            "adc_ex/连续 ⇒ CS.START_MANY(bit3) 置起",
            "地址 NACK → nack-addr",
            "仲裁丢失 → arbitration-lost",
            "接收溢出 → overrun",
        ] {
            assert!(
                out.contains(want),
                "夹具输出里缺少证据 `{want}`（{chip}，功能表出处 {table}）：\n{out}"
            );
        }
        // 夹具的 PIN 行是"驱动自己的解析结果"，第 3 个角度会拿它和数据手册的表逐脚比
        assert_eq!(
            out.matches("PIN ").count(),
            30,
            "夹具应打印 30 行逐脚解析（{chip}）"
        );
    }
}

/// I²C 分频的**独立真值**：按 pico-sdk `i2c_set_baudrate()` 的算式在 Rust 里重算一遍
/// （`vendor/pico-sdk/hardware_i2c/i2c.c`：period = round(clk/hz)、lcnt = period×3/5、
/// hcnt = period−lcnt、spklen = lcnt<16 ? 1 : lcnt/16、hold = clk×3/1e7+1）。
fn expect_i2c(clk: u32, hz: u32) -> Option<[u32; 4]> {
    if hz == 0 || clk == 0 {
        return None;
    }
    let period = (clk + hz / 2) / hz;
    let lcnt = period * 3 / 5;
    let hcnt = period - lcnt;
    if hcnt < 8 || lcnt < 8 || hcnt > 0xFFFF || lcnt > 0xFFFF {
        return None;
    }
    let hold = ((clk as u64 * 3 / 10_000_000) + 1) as u32;
    if hold > lcnt - 2 {
        return None;
    }
    Some([hcnt, lcnt, if lcnt < 16 { 1 } else { lcnt / 16 }, hold])
}

/// SPI 分频的**独立真值**：pico-sdk `spi_set_baudrate()` 的两个循环（prescale 偶数 2..254、
/// postdiv 1..256），返回 (CPSDVSR, SCR)。
fn expect_spi(clk: u32, hz: u32) -> Option<(u32, u32)> {
    if hz == 0 || hz > clk {
        return None;
    }
    let mut pre = 2;
    while pre <= 254 {
        if (clk as u64) < (pre as u64) * 256 * (hz as u64) {
            break;
        }
        pre += 2;
    }
    if pre > 254 {
        return None;
    }
    let mut post = 256;
    while post > 1 {
        if clk / (pre * (post - 1)) > hz {
            break;
        }
        post -= 1;
    }
    Some((pre, post - 1))
}

/// ══ 2. 纯换算函数在宿主上真跑，与独立真值逐条相等 ═════════════════════════════
#[test]
fn timing_math_matches_independent_truth() {
    let Some(_cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器");
        return;
    };
    let root = workspace_root();
    let mut lines: Vec<String> = Vec::new();
    let clocks = [132_000_000u32, 133_000_000, 48_000_000];
    let mut want_i2c = Vec::new();
    for clk in clocks {
        for hz in [10_000u32, 100_000, 400_000] {
            lines.push(format!(
                "{{ uint32_t h=0,l=0,k=0,d=0; int ok = zl_rp_i2c_counts({clk}u, {hz}u, &h,&l,&k,&d); \
                 printf(\"%d %u %u %u %u\\n\", ok, h, l, k, d); }}"
            ));
            want_i2c.push(expect_i2c(clk, hz));
        }
    }
    // 退化输入
    for (clk, hz) in [(132_000_000u32, 0u32), (0, 100_000), (132_000_000, 1)] {
        lines.push(format!(
            "{{ uint32_t h=0,l=0,k=0,d=0; int ok = zl_rp_i2c_counts({clk}u, {hz}u, &h,&l,&k,&d); \
             printf(\"%d 0 0 0 0\\n\", ok); }}"
        ));
        want_i2c.push(expect_i2c(clk, hz));
    }
    let mut want_spi = Vec::new();
    for clk in clocks {
        for hz in [
            1_000u32, 10_000, 100_000, 400_000, 1_000_000, 4_000_000, 8_000_000, 10_000_000,
        ] {
            lines.push(format!(
                "{{ uint32_t p=0,s=0; int ok = zl_rp_spi_div({clk}u, {hz}u, &p, &s); \
                 printf(\"%d %u %u\\n\", ok, p, s); }}"
            ));
            want_spi.push(expect_spi(clk, hz));
        }
    }
    // ADC 的 mV 换算（除数 4096；vref 由调用方给）
    let mut want_mv = Vec::new();
    for (raw, vref) in [
        (0u32, 3300u32),
        (1, 3300),
        (2048, 3300),
        (4095, 3300),
        (1234, 3300),
        (4095, 5000),
    ] {
        lines.push(format!("printf(\"%u\\n\", zl_rp_adc_mv({raw}u, {vref}u));"));
        want_mv.push(((raw as u64) * (vref as u64) / 4096) as u32);
    }

    for (chip, _target, _table) in CHIPS {
        let dir = root.join(format!("target/zl-e2e/rp-hal-math-{chip}"));
        std::fs::create_dir_all(&dir).expect("建目录");
        let header = chip_dir(chip).join("drivers.h");
        let mut code = String::from("#include <stdint.h>\n#include <stdio.h>\n");
        code.push_str(&format!("#include \"{}\"\n", header.display()));
        code.push_str("int main(void) {\n");
        for l in &lines {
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
            "-Wall",
            "-Wextra",
            "-I",
            header.parent().unwrap().to_str().unwrap(),
            "-I",
            root.join("crates/zl-rt/runtime").to_str().unwrap(),
            c.to_str().unwrap(),
            "-o",
            exe.to_str().unwrap(),
        ]));
        assert!(ok, "纯换算夹具应能编过（{chip}）：{log}");
        assert!(
            !log.contains("warning:"),
            "纯换算夹具应当零警告（{chip}）：{log}"
        );
        let (ok, out) = sh(&mut Command::new(&exe));
        assert!(ok, "纯换算夹具应能跑（{chip}）：{out}");
        let rows: Vec<Vec<u32>> = out
            .lines()
            .map(|l| {
                l.split_whitespace()
                    .map(|w| w.parse::<u32>().expect("数字"))
                    .collect()
            })
            .collect();
        assert_eq!(rows.len(), want_i2c.len() + want_spi.len() + want_mv.len());

        let mut at = 0usize;
        for (i, w) in want_i2c.iter().enumerate() {
            let r = &rows[at];
            at += 1;
            match w {
                Some([h, l, k, d]) => {
                    assert_eq!(r[0], 1, "I²C 计数应可表示（{chip} #{i}）：{r:?}");
                    assert_eq!(&r[1..], &[*h, *l, *k, *d], "I²C 计数（{chip} #{i}）");
                }
                None => assert_eq!(r[0], 0, "I²C 计数应判不可表示（{chip} #{i}）：{r:?}"),
            }
        }
        for (i, w) in want_spi.iter().enumerate() {
            let r = &rows[at];
            at += 1;
            match w {
                Some((p, s)) => {
                    assert_eq!(r[0], 1, "SPI 分频应可表示（{chip} #{i}）：{r:?}");
                    assert_eq!(&r[1..], &[*p, *s], "SPI 分频（{chip} #{i}）");
                }
                None => assert_eq!(r[0], 0, "SPI 分频应判不可表示（{chip} #{i}）：{r:?}"),
            }
        }
        for (i, w) in want_mv.iter().enumerate() {
            let r = &rows[at];
            at += 1;
            assert_eq!(r[0], *w, "ADC mV 换算（{chip} #{i}）");
        }
        assert_eq!(at, rows.len());
    }
}

/// ══ 3. caps ↔ 数据手册功能表 ↔ 驱动解析：逐脚对账 ═════════════════════════════
///
/// Rust 侧**独立抄写**功能表（两列：F1 = SPI、F3 = I2C），与 `chip.toml` 的 caps、
/// 以及夹具里驱动自己的解析结果（`PIN n i2c=… spi=… adc=…` 那 30 行）三处比对。
#[test]
fn caps_match_the_gpio_function_table() {
    // 数据手册 §1.4.3 Table 2 / §1.2.3 Table 3 的 F1（SPI）列，**逐行照抄**。
    // 两代芯片在 GPIO0..29 上这张表**逐项相同**（这是抄表得到的事实，不是"假设它们一样"：
    // 两包的断言各自对着自己的手册表，值恰好一致）。
    const SPI_FN: [&str; 30] = [
        "SPI0 RX", "SPI0 CSn", "SPI0 SCK", "SPI0 TX", "SPI0 RX", "SPI0 CSn", "SPI0 SCK", "SPI0 TX",
        "SPI1 RX", "SPI1 CSn", "SPI1 SCK", "SPI1 TX", "SPI1 RX", "SPI1 CSn", "SPI1 SCK", "SPI1 TX",
        "SPI0 RX", "SPI0 CSn", "SPI0 SCK", "SPI0 TX", "SPI0 RX", "SPI0 CSn", "SPI0 SCK", "SPI0 TX",
        "SPI1 RX", "SPI1 CSn", "SPI1 SCK", "SPI1 TX", "SPI1 RX", "SPI1 CSn",
    ];
    // F3（I2C）列：每个脚只有这四种取值
    const I2C_FN: [&str; 30] = [
        "I2C0 SDA", "I2C0 SCL", "I2C1 SDA", "I2C1 SCL", "I2C0 SDA", "I2C0 SCL", "I2C1 SDA",
        "I2C1 SCL", "I2C0 SDA", "I2C0 SCL", "I2C1 SDA", "I2C1 SCL", "I2C0 SDA", "I2C0 SCL",
        "I2C1 SDA", "I2C1 SCL", "I2C0 SDA", "I2C0 SCL", "I2C1 SDA", "I2C1 SCL", "I2C0 SDA",
        "I2C0 SCL", "I2C1 SDA", "I2C1 SCL", "I2C0 SDA", "I2C0 SCL", "I2C1 SDA", "I2C1 SCL",
        "I2C0 SDA", "I2C0 SCL",
    ];

    // 期望能力：按语言层的"一个脚"约定推导（I2C 传 SCL、SPI 传 SCK），逐脚核对
    let mut want_i2c: Vec<u32> = Vec::new();
    let mut want_spi: Vec<u32> = Vec::new();
    for p in 0..30usize {
        if I2C_FN[p].ends_with("SCL") && p >= 1 {
            let inst = I2C_FN[p].split(' ').next().unwrap();
            if I2C_FN[p - 1] == format!("{inst} SDA") {
                want_i2c.push(p as u32);
            }
        }
        if SPI_FN[p].ends_with("SCK") && p + 2 < 30 {
            let inst = SPI_FN[p].split(' ').next().unwrap();
            if SPI_FN[p + 1] == format!("{inst} TX") && SPI_FN[p + 2] == format!("{inst} RX") {
                want_spi.push(p as u32);
            }
        }
    }
    assert_eq!(
        want_i2c,
        vec![1u32, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29]
    );
    assert_eq!(
        want_spi,
        vec![2u32, 10, 18, 26],
        "SCK 的 +1/+2 组合只在这 4 个脚上成立"
    );

    for (chip, _target, table) in CHIPS {
        let toml = std::fs::read_to_string(chip_dir(chip).join("chip.toml")).expect("读 chip.toml");
        let mut pins: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        let mut bit = 0u32;
        for line in toml.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("bit = ") {
                bit = rest.trim().parse().expect("bit");
            } else if let Some(rest) = line.strip_prefix("caps = [") {
                let body = rest.trim_end_matches(']');
                let caps: Vec<String> = body
                    .split(',')
                    .map(|c| c.trim().trim_matches('"').to_string())
                    .filter(|c| !c.is_empty())
                    .collect();
                pins.insert(bit, caps);
            }
        }
        assert_eq!(
            pins.len(),
            30,
            "{chip} 的 chip.toml 应有 GPIO0..29 共 30 个引脚"
        );

        let cap_pins = |cap: &str| -> Vec<u32> {
            pins.iter()
                .filter(|(_, caps)| caps.iter().any(|c| c == cap))
                .map(|(b, _)| *b)
                .collect()
        };
        assert_eq!(
            cap_pins("I2c.Master"),
            want_i2c,
            "{chip} 的 I2c.Master（{table}）"
        );
        assert_eq!(
            cap_pins("Spi.Master"),
            want_spi,
            "{chip} 的 Spi.Master（{table}）"
        );
        assert_eq!(
            cap_pins("Adc"),
            vec![26u32, 27, 28, 29],
            "{chip} 的 Adc（AINSEL 0..3 = GPIO26..29）"
        );
        // 每个脚都要有 Gpio 能力（没人被误标成"不能用"），且 I2C/SPI/ADC 之外没有多标
        for (b, caps) in &pins {
            assert!(
                caps.iter().any(|c| c == "Gpio.Output"),
                "GPIO{b} 缺 Gpio.Output"
            );
            assert!(
                caps.iter().any(|c| c == "Gpio.Input"),
                "GPIO{b} 缺 Gpio.Input"
            );
            for c in caps {
                assert!(
                    [
                        "Gpio.Output",
                        "Gpio.Input",
                        "Gpio.InputPullUp",
                        "Gpio.InputPullDown", /* 2026-10-30：同一组 PUE/PDE 位，能力表成对标 */
                        "Uart",
                        "Pwm",
                        "I2c.Master",
                        "Spi.Master",
                        "Adc"
                    ]
                    .contains(&c.as_str()),
                    "GPIO{b} 上出现了未知能力 `{c}`"
                );
            }
        }
    }
}

/// ══ 4. `periph.h` 的每个常量 = 入库 pico-sdk 原文的 `#define` ══════════════════
/// (pico-sdk 头文件, 原文里的名字, 我们 `periph.h` 里的宏名)
const FIELDS: &[(&str, &str, &str)] = &[
    // —— 基址 / 复位位 ——
    ("addressmap.h", "SPI0_BASE", "ZL_RP_SPI0_BASE"),
    ("addressmap.h", "SPI1_BASE", "ZL_RP_SPI1_BASE"),
    ("addressmap.h", "I2C0_BASE", "ZL_RP_I2C0_BASE"),
    ("addressmap.h", "I2C1_BASE", "ZL_RP_I2C1_BASE"),
    ("addressmap.h", "ADC_BASE", "ZL_RP_ADC_BASE"),
    (
        "resets.h",
        "RESETS_RESET_I2C0_BITS",
        "ZL_RP_RESETS_I2C0_BITS",
    ),
    (
        "resets.h",
        "RESETS_RESET_I2C1_BITS",
        "ZL_RP_RESETS_I2C1_BITS",
    ),
    (
        "resets.h",
        "RESETS_RESET_SPI0_BITS",
        "ZL_RP_RESETS_SPI0_BITS",
    ),
    (
        "resets.h",
        "RESETS_RESET_SPI1_BITS",
        "ZL_RP_RESETS_SPI1_BITS",
    ),
    ("resets.h", "RESETS_RESET_ADC_BITS", "ZL_RP_RESETS_ADC_BITS"),
    // —— I2C 偏移 ——
    ("i2c.h", "I2C_IC_CON_OFFSET", "ZL_RP_I2C_IC_CON"),
    ("i2c.h", "I2C_IC_TAR_OFFSET", "ZL_RP_I2C_IC_TAR"),
    ("i2c.h", "I2C_IC_DATA_CMD_OFFSET", "ZL_RP_I2C_IC_DATA_CMD"),
    (
        "i2c.h",
        "I2C_IC_FS_SCL_HCNT_OFFSET",
        "ZL_RP_I2C_IC_FS_SCL_HCNT",
    ),
    (
        "i2c.h",
        "I2C_IC_FS_SCL_LCNT_OFFSET",
        "ZL_RP_I2C_IC_FS_SCL_LCNT",
    ),
    ("i2c.h", "I2C_IC_INTR_MASK_OFFSET", "ZL_RP_I2C_IC_INTR_MASK"),
    (
        "i2c.h",
        "I2C_IC_RAW_INTR_STAT_OFFSET",
        "ZL_RP_I2C_IC_RAW_INTR_STAT",
    ),
    ("i2c.h", "I2C_IC_RX_TL_OFFSET", "ZL_RP_I2C_IC_RX_TL"),
    ("i2c.h", "I2C_IC_TX_TL_OFFSET", "ZL_RP_I2C_IC_TX_TL"),
    ("i2c.h", "I2C_IC_CLR_INTR_OFFSET", "ZL_RP_I2C_IC_CLR_INTR"),
    (
        "i2c.h",
        "I2C_IC_CLR_TX_ABRT_OFFSET",
        "ZL_RP_I2C_IC_CLR_TX_ABRT",
    ),
    (
        "i2c.h",
        "I2C_IC_CLR_STOP_DET_OFFSET",
        "ZL_RP_I2C_IC_CLR_STOP_DET",
    ),
    (
        "i2c.h",
        "I2C_IC_CLR_START_DET_OFFSET",
        "ZL_RP_I2C_IC_CLR_START_DET",
    ),
    ("i2c.h", "I2C_IC_ENABLE_OFFSET", "ZL_RP_I2C_IC_ENABLE"),
    ("i2c.h", "I2C_IC_STATUS_OFFSET", "ZL_RP_I2C_IC_STATUS"),
    ("i2c.h", "I2C_IC_TXFLR_OFFSET", "ZL_RP_I2C_IC_TXFLR"),
    ("i2c.h", "I2C_IC_RXFLR_OFFSET", "ZL_RP_I2C_IC_RXFLR"),
    ("i2c.h", "I2C_IC_SDA_HOLD_OFFSET", "ZL_RP_I2C_IC_SDA_HOLD"),
    (
        "i2c.h",
        "I2C_IC_TX_ABRT_SOURCE_OFFSET",
        "ZL_RP_I2C_IC_TX_ABRT_SOURCE",
    ),
    ("i2c.h", "I2C_IC_DMA_CR_OFFSET", "ZL_RP_I2C_IC_DMA_CR"),
    ("i2c.h", "I2C_IC_FS_SPKLEN_OFFSET", "ZL_RP_I2C_IC_FS_SPKLEN"),
    // —— I2C 位号 ——
    (
        "i2c.h",
        "I2C_IC_CON_MASTER_MODE_LSB",
        "ZL_RP_I2C_CON_MASTER_MODE_LSB",
    ),
    ("i2c.h", "I2C_IC_CON_SPEED_LSB", "ZL_RP_I2C_CON_SPEED_LSB"),
    (
        "i2c.h",
        "I2C_IC_CON_SPEED_VALUE_FAST",
        "ZL_RP_I2C_CON_SPEED_FAST",
    ),
    (
        "i2c.h",
        "I2C_IC_CON_IC_RESTART_EN_LSB",
        "ZL_RP_I2C_CON_RESTART_EN_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_CON_IC_SLAVE_DISABLE_LSB",
        "ZL_RP_I2C_CON_SLAVE_DISABLE_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_CON_TX_EMPTY_CTRL_LSB",
        "ZL_RP_I2C_CON_TX_EMPTY_CTRL_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_DATA_CMD_DAT_BITS",
        "ZL_RP_I2C_DATA_CMD_DAT_BITS",
    ),
    (
        "i2c.h",
        "I2C_IC_DATA_CMD_CMD_LSB",
        "ZL_RP_I2C_DATA_CMD_CMD_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_DATA_CMD_STOP_LSB",
        "ZL_RP_I2C_DATA_CMD_STOP_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_DATA_CMD_RESTART_LSB",
        "ZL_RP_I2C_DATA_CMD_RESTART_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_ENABLE_ENABLE_LSB",
        "ZL_RP_I2C_ENABLE_ENABLE_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_STATUS_ACTIVITY_LSB",
        "ZL_RP_I2C_STATUS_ACTIVITY_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_STATUS_TFNF_LSB",
        "ZL_RP_I2C_STATUS_TFNF_LSB",
    ),
    ("i2c.h", "I2C_IC_STATUS_TFE_LSB", "ZL_RP_I2C_STATUS_TFE_LSB"),
    (
        "i2c.h",
        "I2C_IC_STATUS_RFNE_LSB",
        "ZL_RP_I2C_STATUS_RFNE_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_STATUS_MST_ACTIVITY_LSB",
        "ZL_RP_I2C_STATUS_MST_ACTIVITY_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_RAW_INTR_STAT_START_DET_LSB",
        "ZL_RP_I2C_RAW_START_DET_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_RAW_INTR_STAT_STOP_DET_LSB",
        "ZL_RP_I2C_RAW_STOP_DET_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_RAW_INTR_STAT_RX_OVER_LSB",
        "ZL_RP_I2C_RAW_RX_OVER_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_TX_ABRT_SOURCE_ABRT_7B_ADDR_NOACK_LSB",
        "ZL_RP_I2C_ABRT_7B_ADDR_NOACK_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_TX_ABRT_SOURCE_ABRT_TXDATA_NOACK_LSB",
        "ZL_RP_I2C_ABRT_TXDATA_NOACK_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_TX_ABRT_SOURCE_ABRT_MASTER_DIS_LSB",
        "ZL_RP_I2C_ABRT_MASTER_DIS_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_TX_ABRT_SOURCE_ARB_LOST_LSB",
        "ZL_RP_I2C_ABRT_ARB_LOST_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_FS_SPKLEN_RESET",
        "ZL_RP_I2C_FS_SPKLEN_RESET",
    ),
    (
        "i2c.h",
        "I2C_IC_DMA_CR_TDMAE_LSB",
        "ZL_RP_I2C_DMA_CR_TDMAE_LSB",
    ),
    (
        "i2c.h",
        "I2C_IC_DMA_CR_RDMAE_LSB",
        "ZL_RP_I2C_DMA_CR_RDMAE_LSB",
    ),
    // —— SPI 偏移/位号 ——
    ("spi.h", "SPI_SSPCR0_OFFSET", "ZL_RP_SPI_SSPCR0"),
    ("spi.h", "SPI_SSPCR1_OFFSET", "ZL_RP_SPI_SSPCR1"),
    ("spi.h", "SPI_SSPDR_OFFSET", "ZL_RP_SPI_SSPDR"),
    ("spi.h", "SPI_SSPSR_OFFSET", "ZL_RP_SPI_SSPSR"),
    ("spi.h", "SPI_SSPCPSR_OFFSET", "ZL_RP_SPI_SSPCPSR"),
    ("spi.h", "SPI_SSPDMACR_OFFSET", "ZL_RP_SPI_SSPDMACR"),
    ("spi.h", "SPI_SSPCR0_DSS_LSB", "ZL_RP_SPI_CR0_DSS_LSB"),
    ("spi.h", "SPI_SSPCR0_FRF_LSB", "ZL_RP_SPI_CR0_FRF_LSB"),
    ("spi.h", "SPI_SSPCR0_SPO_LSB", "ZL_RP_SPI_CR0_SPO_LSB"),
    ("spi.h", "SPI_SSPCR0_SPH_LSB", "ZL_RP_SPI_CR0_SPH_LSB"),
    ("spi.h", "SPI_SSPCR0_SCR_LSB", "ZL_RP_SPI_CR0_SCR_LSB"),
    ("spi.h", "SPI_SSPCR0_SCR_BITS", "ZL_RP_SPI_CR0_SCR_BITS"),
    ("spi.h", "SPI_SSPCR1_LBM_LSB", "ZL_RP_SPI_CR1_LBM_LSB"),
    ("spi.h", "SPI_SSPCR1_SSE_LSB", "ZL_RP_SPI_CR1_SSE_LSB"),
    ("spi.h", "SPI_SSPCR1_MS_LSB", "ZL_RP_SPI_CR1_MS_LSB"),
    ("spi.h", "SPI_SSPCR1_SOD_LSB", "ZL_RP_SPI_CR1_SOD_LSB"),
    ("spi.h", "SPI_SSPSR_TFE_LSB", "ZL_RP_SPI_SR_TFE_LSB"),
    ("spi.h", "SPI_SSPSR_TNF_LSB", "ZL_RP_SPI_SR_TNF_LSB"),
    ("spi.h", "SPI_SSPSR_RNE_LSB", "ZL_RP_SPI_SR_RNE_LSB"),
    ("spi.h", "SPI_SSPSR_RFF_LSB", "ZL_RP_SPI_SR_RFF_LSB"),
    ("spi.h", "SPI_SSPSR_BSY_LSB", "ZL_RP_SPI_SR_BSY_LSB"),
    (
        "spi.h",
        "SPI_SSPCPSR_CPSDVSR_LSB",
        "ZL_RP_SPI_CPSR_CPSDVSR_LSB",
    ),
    (
        "spi.h",
        "SPI_SSPCPSR_CPSDVSR_BITS",
        "ZL_RP_SPI_CPSR_CPSDVSR_BITS",
    ),
    ("spi.h", "SPI_SSPDR_DATA_LSB", "ZL_RP_SPI_DR_DATA_LSB"),
    // —— ADC 偏移/位号（**AINSEL 的宽度两代不同，各对各的原文**）——
    ("adc.h", "ADC_CS_OFFSET", "ZL_RP_ADC_CS"),
    ("adc.h", "ADC_RESULT_OFFSET", "ZL_RP_ADC_RESULT"),
    ("adc.h", "ADC_DIV_OFFSET", "ZL_RP_ADC_DIV"),
    ("adc.h", "ADC_CS_EN_LSB", "ZL_RP_ADC_CS_EN_LSB"),
    ("adc.h", "ADC_CS_TS_EN_LSB", "ZL_RP_ADC_CS_TS_EN_LSB"),
    (
        "adc.h",
        "ADC_CS_START_ONCE_LSB",
        "ZL_RP_ADC_CS_START_ONCE_LSB",
    ),
    (
        "adc.h",
        "ADC_CS_START_MANY_LSB",
        "ZL_RP_ADC_CS_START_MANY_LSB",
    ),
    ("adc.h", "ADC_CS_READY_LSB", "ZL_RP_ADC_CS_READY_LSB"),
    ("adc.h", "ADC_CS_ERR_LSB", "ZL_RP_ADC_CS_ERR_LSB"),
    ("adc.h", "ADC_CS_AINSEL_LSB", "ZL_RP_ADC_CS_AINSEL_LSB"),
    ("adc.h", "ADC_CS_AINSEL_BITS", "ZL_RP_ADC_CS_AINSEL_BITS"),
    ("adc.h", "ADC_RESULT_BITS", "ZL_RP_ADC_RESULT_BITS"),
];

/// 从入库原文里解 `#define NAME _u(0x…)`（与 `tools/gen-rp-registers.py` 同一个正则口径）。
fn pico_define(path: &Path, name: &str) -> Option<u64> {
    let text = std::fs::read_to_string(path).ok()?;
    let needle = format!("#define {name}");
    let mut pos = 0usize;
    let mut rest = "";
    while let Some(i) = text[pos..].find(&needle) {
        let at = pos + i;
        let after = &text[at + needle.len()..];
        // 名字之后必须是空白（避免把 `X_BITS2` 当成 `X_BITS`），再跳过任意空白等 `_u(`
        if after.starts_with(|c: char| c.is_whitespace()) {
            let trimmed = after.trim_start();
            if let Some(body) = trimmed.strip_prefix("_u(") {
                rest = body;
                break;
            }
        }
        pos = at + needle.len();
    }
    if rest.is_empty() {
        return None;
    }
    let end = rest.find(')')?;
    let v = rest[..end].trim();
    if let Some(hex) = v.strip_prefix("0x") {
        u64::from_str_radix(hex, 16).ok()
    } else if let Some(hex) = v.strip_prefix("0X") {
        u64::from_str_radix(hex, 16).ok()
    } else {
        v.parse::<u64>().ok()
    }
}

#[test]
fn bit_positions_match_the_vendored_pico_sdk_headers() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器");
        return;
    };
    let root = workspace_root();
    for (chip, _target, _table) in CHIPS {
        let dir = root.join(format!("target/zl-e2e/rp-hal-fields-{chip}"));
        std::fs::create_dir_all(&dir).expect("建目录");
        let header = chip_dir(chip).join("drivers.h");
        let mut code = String::from("#include <stdint.h>\n#include <stdio.h>\n");
        code.push_str(&format!("#include \"{}\"\n", header.display()));
        code.push_str("int main(void) {\n");
        for (i, (_file, _pico, ours)) in FIELDS.iter().enumerate() {
            code.push_str(&format!(
                "  printf(\"{i} %llu\\n\", (unsigned long long)({ours}));\n"
            ));
        }
        // DSS 的"8 位"编码：原文用文字写「0111 8-bit data」，这里把宏打出来对 7
        code.push_str(
            "  printf(\"dss8 %llu\\n\", (unsigned long long)(ZL_RP_SPI_CR0_DSS_8BIT));\n",
        );
        code.push_str(
            "  printf(\"base_scan %llu\\n\", (unsigned long long)(ZL_RP_ADC_CH_BASE_GPIO));\n",
        );
        code.push_str(
            "  printf(\"full_scale %llu\\n\", (unsigned long long)(ZL_RP_ADC_FULL_SCALE));\n",
        );
        code.push_str("  return 0;\n}\n");
        let c = dir.join("fields.c");
        std::fs::write(&c, code).expect("写 fields.c");
        let exe = dir.join("fields");
        let (ok, log) = sh(Command::new(&cc).args([
            "-std=gnu11",
            "-I",
            chip_dir(chip).to_str().unwrap(),
            "-I",
            root.join("crates/zl-rt/runtime").to_str().unwrap(),
            c.to_str().unwrap(),
            "-o",
            exe.to_str().unwrap(),
        ]));
        assert!(ok, "位号夹具应能编过（{chip}）：{log}");
        let (ok, out) = sh(&mut Command::new(&exe));
        assert!(ok, "位号夹具应能跑（{chip}）：{out}");

        let regs = chip_dir(chip).join("vendor/pico-sdk/hardware/regs");
        let mut checked = 0usize;
        for line in out.lines() {
            let mut f = line.split_whitespace();
            let key = f.next().unwrap_or("");
            let got: u64 = f.next().unwrap_or("0").parse().expect("数字");
            if key == "dss8" {
                assert_eq!(
                    got, 7,
                    "DSS 的 8 位编码应为 0b0111（原文「0111 8-bit data」，{chip}）"
                );
                checked += 1;
                continue;
            }
            if key == "base_scan" {
                assert_eq!(got, 26, "ADC 的通道基脚（手册：GPIO26..29，{chip}）");
                checked += 1;
                continue;
            }
            if key == "full_scale" {
                assert_eq!(
                    got, 4096,
                    "ADC 换算的除数（手册 §12.4.6 的 891↔20.1°C 例子反算，{chip}）"
                );
                checked += 1;
                continue;
            }
            let idx: usize = key.parse().expect("序号");
            let (file, pico, ours) = FIELDS[idx];
            let want = pico_define(&regs.join(file), pico).unwrap_or_else(|| {
                panic!("入库原文 {file} 里找不到 `{pico}`（{chip}；改了原文就要重核 periph.h）")
            });
            assert_eq!(
                got, want,
                "宏 `{ours}` 应等于 {file} 的 `{pico}`（{chip}）：{got} != {want}"
            );
            checked += 1;
        }
        assert_eq!(checked, FIELDS.len() + 3, "比对的条数不对（{chip}）");
    }
}

/// ══ 5. 驱动包**源码零改动**就能对两个 RP 目标编过（本批的验收核心）═════════════
#[test]
fn driver_packages_compile_unmodified_for_both_rp_targets() {
    let root = workspace_root();
    // ① 构建**之前**给两个驱动包的每个文件取 SHA-256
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

    for (chip, target, table) in CHIPS {
        // ② 造工程：I²C（BME280）+ SPI（W25Q64）+ ADC + µs，12 个钩子全用到
        let proj = root.join(format!("target/zl-e2e/rp-driver-unmodified-{chip}"));
        let _ = std::fs::remove_dir_all(&proj);
        std::fs::create_dir_all(proj.join("src")).expect("建工程目录");
        std::fs::write(
            proj.join("zl.toml"),
            format!(
                "[package]\nname        = \"acme/{chip}-driver-unmodified\"\nversion     = \"0.1.0\"\n\
                 kind        = \"app\"\ndescription = \"驱动包零改动 × {chip}\"\n\
                 license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
                 [dependencies]\n\"raspberrypi/{chip}\" = {{ path = \"{}\" }}\n\
                 \"bosch/bme280\" = {{ path = \"{}\" }}\n\
                 \"winbond/w25q64\" = {{ path = \"{}\" }}\n",
                chip_dir(chip).display(),
                drivers[0].display(),
                drivers[1].display()
            ),
        )
        .expect("写 zl.toml");
        std::fs::write(
            proj.join("src/main.zl"),
            ZERO_CHANGE_APP.replace("CHIPMOD", &format!("raspberrypi/{chip}")),
        )
        .expect("写 main.zl");

        let (ok, log) = sh(Command::new(env!("CARGO_BIN_EXE_zl"))
            .args([
                "build",
                "--rebuild",
                "--release",
                "--target",
                target,
                "src/main.zl",
            ])
            .current_dir(&proj));
        assert!(ok, "驱动包（零改动）+ {chip} 应能构建（{target}）：\n{log}");
        assert!(
            !log.contains("undefined symbol"),
            "不该有未定义符号（{chip}）：\n{log}"
        );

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

        // ④ ELF：产物齐、12 个钩子全在、未定义符号 0 个、没有运行时符号
        let dir = proj.join(format!(
            "target/zl-build/{}-release-src-main",
            target_slug(target)
        ));
        for name in ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"] {
            let p = dir.join(name);
            assert!(
                std::fs::metadata(&p).map(|m| m.len() > 0).unwrap_or(false),
                "缺少产物 {name}（{chip}）：{}",
                p.display()
            );
        }
        let elf_path = dir.join("app.elf");
        let elf = std::fs::read(&elf_path).expect("读 app.elf");
        assert_eq!(
            u16::from_le_bytes([elf[18], elf[19]]),
            40,
            "e_machine 应为 ARM(40)（{chip}）"
        );
        let obj = zl_link::parse_elf(&elf).expect("解析 ELF");
        assert!(
            obj.undefined.is_empty(),
            "不该留未定义符号（{chip}，功能表出处 {table}）：{:?}",
            obj.undefined
        );
        let undef = nm_undefined(&elf_path);
        assert!(
            undef.trim().is_empty(),
            "`llvm-nm -u` 必须为空（{chip}）：{undef}"
        );
        let syms = nm(&elf_path);
        for want in HOOKS {
            assert!(
                syms.contains(want),
                "产物里缺少芯片钩子 `{want}`（{chip} 上这个外设没接上）\n符号表：\n{syms}"
            );
        }
        for bad in FORBIDDEN {
            assert!(
                !syms.contains(bad),
                "产物里不该有 `{bad}`（{chip}：32 位 µs 时基不拼 64 位；-nostdlib 也没有 libgcc）"
            );
        }
        // 生成的 C：句柄 → 引脚函数那一层 glue 在（引脚号来自 `on chip.gpio1` 等）
        let c = std::fs::read_to_string(dir.join("main.c")).expect("读生成的 main.c");
        for want in [
            "zl_i2c_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_i2c_hz[i]);",
            "zl_spi_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_spi_hz[i], zl_spi_mode[i], 0u);",
            "zl_adc_init_pin(zl_pins[i].port, zl_pins[i].bit);",
            "u32 zl_us_now(void) { return zl_chip_us_now(); }",
            "void zl_busy_wait_us(u32 us) { zl_delay_us(us); }",
        ] {
            assert!(
                c.contains(want),
                "生成的 C 里缺少 `{want}`（{chip}）：\n{c}"
            );
        }
        // 引脚常量：I²C 在 GPIO1（端口 GPIO=0、位 1）、SPI 在 GPIO2、ADC 在 GPIO26
        for want in ["{ 0u, 1u,", "{ 0u, 2u,", "{ 0u, 26u,"] {
            assert!(
                c.contains(want),
                "生成的 C 里缺少引脚常量 `{want}`（{chip}）：\n{c}"
            );
        }

        // ⑤ **包静态 RAM = 0**：`registers.c.o` 里只许有 t（代码）与 r（只读表，落 Flash），
        //    不许有 b/B（.bss）、d/D（.data）—— 芯片包存一个 `static uint8_t ready` 就会红。
        let obj_path = dir.join("registers.c.o");
        assert!(
            obj_path.is_file(),
            "缺 registers.c.o（{chip}）：{}",
            obj_path.display()
        );
        let sized = nm_sized(&obj_path);
        let mut ram = Vec::new();
        let mut text_or_ro = 0usize;
        for line in sized.lines() {
            let mut f = line.split_whitespace();
            let (Some(_addr), Some(_size), Some(kind), Some(name)) =
                (f.next(), f.next(), f.next(), f.next())
            else {
                continue;
            };
            match kind {
                "t" | "T" | "r" | "R" => text_or_ro += 1,
                "b" | "B" | "d" | "D" => ram.push(name.to_string()),
                _ => {}
            }
        }
        assert!(
            ram.is_empty(),
            "芯片包不该有静态 RAM 符号（{chip}）：{ram:?}\n{sized}"
        );
        assert!(
            text_or_ro >= 20,
            "registers.c.o 的符号太少（{chip}）：\n{sized}"
        );

        // ⑥ debug 档：驱动的语言层函数真的在产物里（release 会内联掉）
        let (ok, log) = sh(Command::new(env!("CARGO_BIN_EXE_zl"))
            .args(["build", "--rebuild", "--target", target, "src/main.zl"])
            .current_dir(&proj));
        assert!(ok, "debug 档也应能构建（{chip}）：\n{log}");
        let dbg_elf = proj.join(format!(
            "target/zl-build/{}-debug-src-main/app.elf",
            target_slug(target)
        ));
        assert!(
            dbg_elf.is_file(),
            "缺 debug 产物（{chip}）：{}",
            dbg_elf.display()
        );
        let dbg_syms = nm(&dbg_elf);
        for want in [
            "zl_fn_bosch_bme280__verify_id",
            "zl_fn_winbond_w25q64__verify_jedec",
        ] {
            assert!(
                dbg_syms.contains(want),
                "debug 产物里缺少驱动符号 `{want}`（{chip}；驱动包没被编进固件？）\n{dbg_syms}"
            );
        }
        assert!(
            nm_undefined(&dbg_elf).trim().is_empty(),
            "debug 产物也不许有未定义符号（{chip}）：{}",
            nm_undefined(&dbg_elf)
        );
    }
}

/// `zl build` 的产物目录 slug（`--target zhul/cortex-m0plus` → `cortex-m0plus`）。
fn target_slug(target: &str) -> &str {
    target.rsplit('/').next().unwrap_or(target)
}

/// 只用**已有的**驱动包 + 芯片包写成的最小工程（一行都不改驱动）：
/// I²C 读/写/写-读/探测、SPI 传输/只写、ADC 读、µs 时基与忙等**全部走一遍**。
/// `CHIPMOD` 会被替换成 `raspberrypi/rp2040` / `raspberrypi/rp2350`。
///
/// 引脚按功能表挑（都是"语言层能绑定"的脚）：
///   I²C  SCL = GPIO1（SDA = GPIO0，I2C0）
///   SPI  SCK = GPIO2（MOSI = GPIO3、MISO = GPIO4，SPI0）
///   ADC      = GPIO26（AINSEL 0）
///   CS/LED   = GPIO5 / GPIO25
const ZERO_CHANGE_APP: &str = r#"import "CHIPMOD" as chip
import "bosch/bme280" as bme
import "winbond/w25q64" as flash

periph bus: I2c.Master(speed = Fast) on chip.gpio1
periph sflash: Spi.Master(mode = 0, hz = 1_000_000) on chip.gpio2
periph cs: Gpio.Output on chip.gpio5
periph adc0: Adc on chip.gpio26
periph led: Gpio.Output on chip.gpio25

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

/// ══ 6. 示例：`examples/bme280-rp` 在 RP2040 上端到端 ═══════════════════════════
#[test]
fn example_bme280_rp_builds_end_to_end() {
    let e2e = common::e2e_dir("hal-rp-example");
    let (ok, log) = sh(Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "zhul/cortex-m0plus",
            "examples/bme280-rp/src/main.zl",
        ])
        // **X1**：cwd 是本测试自己的构建目录（`docs/22` §5 X1）。
        .current_dir(&e2e));
    assert!(ok, "BME280 的 RP2040 示例应能构建：\n{log}");
    let dir = e2e.join("target/zl-build/cortex-m0plus-release-src-main");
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
        40,
        "e_machine 应为 ARM(40)"
    );
    let obj = zl_link::parse_elf(&elf).expect("解析 ELF");
    assert!(
        obj.undefined.is_empty(),
        "产物还有未定义符号：{:?}",
        obj.undefined
    );
    assert!(
        nm_undefined(&elf_path).trim().is_empty(),
        "`llvm-nm -u` 必须为空"
    );
    let syms = nm(&elf_path);
    for want in [
        "zl_i2c_init_pin",
        "zl_i2c_write_read_pin",
        "zl_adc_read_pin",
    ] {
        assert!(syms.contains(want), "产物里缺少 `{want}`（驱动没被链进来）");
    }
    for bad in FORBIDDEN {
        assert!(!syms.contains(bad), "产物里不该有 `{bad}`");
    }
    // RP2040 的引导契约：镜像开头 256 字节是二级引导（chip.toml 的 [chip.boot]），
    // 末 4 字节是引导 ROM 口径的 CRC32（`0x2BB393DD`，出处见包内 SOURCE §2/§3）。
    let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
    assert!(bin.len() > 256, "RP2040 的镜像至少要有 256 字节二级引导");
    assert_eq!(
        &bin[252..256],
        &[0xDDu8, 0x93u8, 0xB3u8, 0x2Bu8],
        "二级引导末 4 字节应按小端写入 CRC32 0x2BB393DD"
    );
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
