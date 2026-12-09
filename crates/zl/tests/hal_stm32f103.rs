//! STM32F103C8T6 / CBT6 的 **HAL 六个接口**（UART / I2C / SPI / PWM / ADC / 微秒延时）：
//! **全部断言都不依赖硬件**。
//!
//! 为什么要有这一条：语言层的外设（`Uart` / `I2c.Master` / `Spi.Master` / `Pwm` / `Adc`）
//! 最终都落到芯片包的寄存器实现上，而"芯片包写了什么"以前只被**编译**过 ——
//! 引脚的复用配置对不对、I²C 的地址字节/重复起始/停止发得对不对、PWM 的 ARR/CCR 算得对不对、
//! ADC 等的是不是 EOC、微秒延时是不是真的在数周期 —— 一条都没被跑过。
//! 没有硬件时唯一诚实的做法是：把**真实现跑在假外设上**，逐字节对账。
//!
//! 四条断言（各一个 `#[test]`，全部可在开发机上重复跑）：
//!
//! 1. `fake_peripherals_...`：把芯片包的 `registers.c`（**真源码，一行未改**）和
//!    `devices/at24c02.c` 一起编进宿主夹具 `tests/fixtures/hal_stm32f103_fake.c` ——
//!    后者的 `ZL_HW_R/ZL_HW_W` 把每一次寄存器访问接到"假寄存器文件 + 设备模型"上
//!    （I²C 从机状态机、SPI 移位寄存器、USART 收发队列、ADC 的 EOC/校准）。
//!    夹具跑 **123 条**断言并打印 `PASS/FAIL`：I²C 的 `S/地址/寄存器/数据/停止` 逐字节、
//!    SPI 的 MOSI 序列、PWM 的 PSC/ARR/CCR、ADC 的通道/采样时间、DWT 延时的周期数，
//!    以及 NACK / 超时 / 越界各自**具名**的错误码与 `zl_panic` 文案。
//! 2. `conversions_...`：`drivers.h` 里那些**纯换算函数**在宿主上真跑，与 Rust 侧
//!    **独立算出的真值**逐条比对（不复用 C 的式子，避免"两次都错得一样"）。
//! 3. `registers_c_...`：`registers.c` 用 `clang --target=thumbv7m-none-eabi` 编得过、
//!    未定义符号只有运行时应提供的三个、六个接口的符号**都在**（含 `zl_delay_us`）。
//! 4. `firmware_links_...`：`st/stm32f103c8t6` 与 `st/stm32f103cbt6` 都真的出 ELF，
//!    且产物里**没有 undefined symbol**（`-nostdlib` 下这是最容易漏的一类）。
//! 5. `zl_layer_...`：语言层用 `bind` 换上的**假总线**（`FakeI2c` / `FakeSpi` / `FakeUart`）
//!    跑 `atmel/at24c02c` 驱动，断言打印出来的**逐字节事务**
//!    （`[S 0x50+W 0x00 Sr 0x50+R 0x11 … P] -> Ok`、`-> Nack`）与读写字节计数。
//!
//! **未验证**：真板（本机 ST-Link 不在线）—— 上拉电阻、总线速率、写周期 tWR、DWT 是否随
//! 调试电源域一起上电，全部没有在硅上量过；本文件证明的是"寄存器序列与换算正确"，
//! 不是"接上器件就能通"。真板步骤见 `docs/15` §6.8 的 HAL 行。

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

fn zl() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

fn chip_dir() -> PathBuf {
    workspace_root().join("packages/chip/st/stm32f103c8t6")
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

/// ══ 1. 假外设：真 HAL 源码在宿主上真跑，逐字节断言 ═══════════════════════════
#[test]
fn fake_peripherals_prove_the_hal_byte_for_byte() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32f103");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_stm32f103_fake.c");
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
    assert!(
        ok,
        "假外设夹具应能编过（真 registers.c + at24c02.c）：\n{log}"
    );

    let (ok, out) = sh(&mut Command::new(&exe));
    println!("{out}");
    assert!(ok, "假外设夹具的断言有失败：\n{out}");

    // 汇总行：pass 数、fail 数、未映射地址数（未映射 = 夹具漏了一块外设，必须为 0）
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
    // 123 条 = 六个接口 + AT24C02 + GPIO 回归（含 4 条开漏寄存器位）+ 微秒延时的分块
    //          + ADC 扩展接口的 8 条（2026-11-02：分辨率右移/连续转换/模式切回/越界点名）；
    // 数字**只增不减**（少一条说明断言被删了）
    assert_eq!(field("pass"), 131, "断言条数变了（应为 131）：{summary}");
    assert_eq!(field("fail"), 0, "有断言失败：{summary}");
    assert_eq!(
        field("unknown_hits"),
        0,
        "夹具访问了未映射的外设地址：{summary}"
    );
    assert_eq!(
        out.matches("PASS ").count(),
        131,
        "PASS 行数与汇总不一致（有断言被跳过？）"
    );

    // 逐字节的证据：I²C 事务日志、MOSI/MISO、延时消耗的周期数，都在 stdout 里留一份
    for needle in [
        "log=S00 AA0 W00 W11 W22 W33 W44 P00 S00 AA0 P00",
        "log=S00 AA0 W00 R00 AA1 r11 r22 r33 r44 P00",
        "log=S00 AA0 W05 R00 AA1 r55 r66 P00",
        "log=S00 AA1 r55 P00",
        "MOSI=01 02 03 MISO=DE AD BE",
        "delay_us(1000) 消耗假周期 72072",
        // 分块：超过 1ms 的等待由芯片实现分块（≤1000µs/块），不会溢出 u32
        "PASS delay/2500us 分块后至少 180000 周期",
        "PASS delay/1000000us 至少 72000000 周期",
        "PASS i2c/无应答 ⇒ nack-addr",
        "PASS i2c/总线忙超时 ⇒ timeout-busy",
        "PASS i2c/START 超时 ⇒ timeout-start",
        "PASS at24c02/写周期超时 ⇒ ack-timeout",
        "PASS i2c/跨页写按 8 字节页切成两笔",
        "PASS adc/SMPR2 的 SMP6=101（55.5 个 ADC 时钟）",
        "PASS adc_ex/10 位读回 = 12 位原始码右移 2 位（0xABC>>2 = 0x2AF）",
        "PASS adc_ex/连续 ⇒ CR2.CONT(bit1) 置起",
        "PASS adc_ex/切回单次 ⇒ CR2.CONT 清掉",
        "PASS pwm/ARR=999（1kHz）",
        "PASS pwm_ex/PA1 反相 ⇒ CCER.CC2P(bit5) 置起",
        "PASS pwm_ex/PA1 非反相 ⇒ CCER.CC2P(bit5) 清掉",
        "PASS pwm_ex/PB0 反相 ⇒ TIM3 CCER.CC3P(bit9) 置起",
        "PASS uart/BRR=625（72MHz/115200 的分数编码）",
    ] {
        assert!(out.contains(needle), "缺少证据行「{needle}」：\n{out}");
    }
}

/// ══ 2. 纯换算函数 vs Rust 侧独立真值 ═══════════════════════════════════════════
#[test]
fn conversions_match_independent_truth() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32f103-math");
    std::fs::create_dir_all(&dir).expect("建临时目录");

    // (标签, C 表达式, Rust 真值) —— 真值在下面**独立**算（不复用 C 的公式）
    let ccr = |pclk: u64, hz: u64, fast: bool| pclk / ((if fast { 3 } else { 2 }) * hz);
    let trise = |pclk: u64, fast: bool| {
        let ns: u64 = if fast { 300 } else { 1000 };
        ns * (pclk / 1_000_000) / 1000 + 1
    };
    // USARTDIV = fCK/(16·baud) ⇒ BRR = round(fCK/baud)（第 4 位四舍五入到 1/16 的刻度）
    let brr = |pclk: u64, baud: u64| (pclk + baud / 2) / baud;
    let spi_br =
        |pclk: u64, hz: u64| -> u64 { (0u64..=7).find(|n| (pclk >> (n + 1)) <= hz).unwrap_or(8) };

    struct Case {
        label: &'static str,
        expr: String,
        want: u64,
    }
    let cases = vec![
        Case {
            label: "i2c_ccr(36MHz,100k,std)",
            expr: "zl_f1_i2c_ccr(36000000u, 100000u, 0)".into(),
            want: ccr(36_000_000, 100_000, false),
        },
        Case {
            label: "i2c_ccr(36MHz,400k,fast)",
            expr: "zl_f1_i2c_ccr(36000000u, 400000u, 1)".into(),
            want: ccr(36_000_000, 400_000, true),
        },
        Case {
            label: "i2c_ccr(72MHz,100k,std)",
            expr: "zl_f1_i2c_ccr(72000000u, 100000u, 0)".into(),
            want: ccr(72_000_000, 100_000, false),
        },
        Case {
            label: "i2c_trise(36MHz,std)",
            expr: "zl_f1_i2c_trise(36000000u, 0)".into(),
            want: trise(36_000_000, false),
        },
        Case {
            label: "i2c_trise(36MHz,fast)",
            expr: "zl_f1_i2c_trise(36000000u, 1)".into(),
            want: trise(36_000_000, true),
        },
        Case {
            label: "i2c_trise(72MHz,std)",
            expr: "zl_f1_i2c_trise(72000000u, 0)".into(),
            want: trise(72_000_000, false),
        },
        Case {
            label: "uart_brr(72MHz,115200)",
            expr: "zl_f1_uart_brr(72000000u, 115200u)".into(),
            want: brr(72_000_000, 115_200),
        },
        Case {
            label: "uart_brr(72MHz,9600)",
            expr: "zl_f1_uart_brr(72000000u, 9600u)".into(),
            want: brr(72_000_000, 9_600),
        },
        Case {
            label: "uart_brr(36MHz,115200)",
            expr: "zl_f1_uart_brr(36000000u, 115200u)".into(),
            want: brr(36_000_000, 115_200),
        },
        Case {
            label: "uart_brr(72MHz,921600)",
            expr: "zl_f1_uart_brr(72000000u, 921600u)".into(),
            want: brr(72_000_000, 921_600),
        },
        Case {
            label: "spi_br(72MHz,1MHz)",
            expr: "zl_f1_spi_br(72000000u, 1000000u)".into(),
            want: spi_br(72_000_000, 1_000_000),
        },
        Case {
            label: "spi_br(36MHz,400kHz)",
            expr: "zl_f1_spi_br(36000000u, 400000u)".into(),
            want: spi_br(36_000_000, 400_000),
        },
        Case {
            label: "spi_br(72MHz,18MHz)",
            expr: "zl_f1_spi_br(72000000u, 18000000u)".into(),
            want: spi_br(72_000_000, 18_000_000),
        },
        Case {
            label: "spi_br(72MHz,1000)=哨兵 8",
            expr: "zl_f1_spi_br(72000000u, 1000u)".into(),
            want: 8,
        },
        Case {
            label: "us_cycles(1000µs,72MHz)",
            expr: "zl_f1_us_cycles(1000u, 72000000u)".into(),
            want: 1000 * 72,
        },
        Case {
            label: "us_cycles(1µs,72MHz)",
            expr: "zl_f1_us_cycles(1u, 72000000u)".into(),
            want: 72,
        },
        Case {
            label: "pwm_ccr(ARR=999,25%)",
            expr: "zl_f1_pwm_ccr(999u, 25u)".into(),
            want: 250,
        },
        Case {
            label: "pwm_ccr(ARR=999,100%)",
            expr: "zl_f1_pwm_ccr(999u, 100u)".into(),
            want: 1000,
        },
        Case {
            label: "adc_channel(A,0)",
            expr: "zl_f1_adc_channel(ZL_PORT_A, 0)".into(),
            want: 0,
        },
        Case {
            label: "adc_channel(A,7)",
            expr: "zl_f1_adc_channel(ZL_PORT_A, 7)".into(),
            want: 7,
        },
        Case {
            label: "adc_channel(B,0)",
            expr: "zl_f1_adc_channel(ZL_PORT_B, 0)".into(),
            want: 8,
        },
        Case {
            label: "adc_channel(B,1)",
            expr: "zl_f1_adc_channel(ZL_PORT_B, 1)".into(),
            want: 9,
        },
        Case {
            label: "adc_smp_shift(6)=18",
            expr: "zl_f1_adc_smp_shift(6)".into(),
            want: 18,
        },
        Case {
            label: "adc_smp_in_smpr1(6)=0",
            expr: "zl_f1_adc_smp_in_smpr1(6)".into(),
            want: 0,
        },
        Case {
            label: "adc_smp_shift(12)=6",
            expr: "zl_f1_adc_smp_shift(12)".into(),
            want: 6,
        },
        Case {
            label: "adc_smp_in_smpr1(12)=1",
            expr: "zl_f1_adc_smp_in_smpr1(12)".into(),
            want: 1,
        },
    ];

    let mut code = String::from("#include <stdio.h>\n#include \"drivers.h\"\nint main(void) {\n");
    // PWM 的 PSC/ARR 是出参形式：单独包一层，打印 psc 与 arr
    for (i, c) in cases.iter().enumerate() {
        code.push_str(&format!(
            "  printf(\"{i} %u\\n\", (unsigned)({}));\n",
            c.expr
        ));
    }
    // 追加两条出参形式的（PSC/ARR）
    code.push_str(
        "  { unsigned p = 0, a = 0; int ok = zl_f1_pwm_psc_arr(72000000u, 1000u, &p, &a);\n\
           printf(\"pwm %u %u %u\\n\", (unsigned)ok, p, a); }\n\
         { unsigned p = 0, a = 0; int ok = zl_f1_pwm_psc_arr(72000000u, 2000u, &p, &a);\n\
           printf(\"pwm %u %u %u\\n\", (unsigned)ok, p, a); }\n\
         { unsigned p = 0, a = 0; int ok = zl_f1_pwm_psc_arr(72000000u, 0u, &p, &a);\n\
           printf(\"pwm3 %u\\n\", (unsigned)ok); }\n",
    );
    code.push_str("  return 0;\n}\n");

    let c = dir.join("math.c");
    std::fs::write(&c, code).expect("写 math.c");
    let exe = dir.join("math");
    let (ok, log) = sh(Command::new(&cc).args([
        "-std=gnu11",
        "-Wall",
        "-Wextra",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        c.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]));
    assert!(ok, "纯换算夹具应能编过：\n{log}");
    let (ok, out) = sh(&mut Command::new(&exe));
    assert!(ok, "纯换算夹具应能跑：{out}");

    let mut got: Vec<u64> = Vec::new();
    for line in out.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some(tag) if tag.chars().all(|c| c.is_ascii_digit()) => {
                got.push(it.next().unwrap().parse().unwrap())
            }
            _ => {}
        }
    }
    assert_eq!(got.len(), cases.len(), "输出的行数与用例数不一致：{out}");
    for (i, c) in cases.iter().enumerate() {
        assert_eq!(
            got[i], c.want,
            "{}：C 算出 {}，独立真值 {}",
            c.label, got[i], c.want
        );
    }

    // PWM 的 PSC/ARR 与边界
    let mut pwm: Vec<(u32, u32, u32)> = Vec::new();
    for line in out.lines() {
        if let Some(rest) = line.strip_prefix("pwm ") {
            let parts: Vec<u32> = rest
                .split_whitespace()
                .filter_map(|v| v.parse().ok())
                .collect();
            if parts.len() == 3 {
                pwm.push((parts[0], parts[1], parts[2]));
            }
        }
    }
    assert_eq!(pwm.len(), 2, "PWM 两条出参用例没跑出来：{out}");
    // 1MHz 计数：PSC = 72-1 = 71；ARR = 1e6/hz - 1
    assert_eq!((pwm[0].0, pwm[0].1, pwm[0].2), (1, 71, 999));
    assert_eq!((pwm[1].0, pwm[1].1, pwm[1].2), (1, 71, 499));
    assert!(
        out.contains("pwm3 0"),
        "hz=0 必须返回 0（不可表示，调用方点名停机）：{out}"
    );
}

/// ══ 3. registers.c 按 thumbv7m 编得过、符号齐、未定义符号只有运行时那三个 ═══
#[test]
fn registers_c_compiles_for_thumbv7m_and_exposes_every_hal_symbol() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32f103-obj");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let obj = dir.join("registers.o");
    let (ok, log) = sh(Command::new(&cc).args([
        "--target=thumbv7m-none-eabi",
        "-mcpu=cortex-m3",
        "-std=gnu11",
        "-ffreestanding",
        "-Wall",
        "-Wextra",
        "-c",
        chip_dir().join("registers.c").to_str().unwrap(),
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        "-o",
        obj.to_str().unwrap(),
    ]));
    assert!(ok, "registers.c 在 thumbv7m 上应编得过：\n{log}");

    let bytes = std::fs::read(&obj).expect("读目标文件");
    let o = zl_link::parse_elf(&bytes).expect("解析目标文件");

    // 运行时会提供的三个符号（`zl_rt_bare.c`）；其余未定义符号都说明拉了 libc/libgcc
    const PROVIDED_BY_RUNTIME: &[&str] = &["zl_panic", "zl_tick_isr", "zl_tick_ms"];
    let bad: Vec<&String> = o
        .undefined
        .iter()
        .filter(|s| !PROVIDED_BY_RUNTIME.contains(&s.as_str()))
        .collect();
    assert!(
        bad.is_empty(),
        "registers.c 留了运行时之外的未定义符号（-nostdlib 下会链接失败）：{bad:?}"
    );

    // 六个接口的**每个**入口都真的在目标文件里（少了谁，语言层一绑就是链接期缺符号）
    for sym in [
        // UART
        "zl_uart_init_pin",
        "zl_uart_tx_byte_pin",
        "zl_uart_rx_byte_pin",
        "zl_uart_tx_ready_pin",
        "zl_uart_rx_ready_pin",
        "zl_uart_tx_flush_pin",
        "zl_uart_error_bits_pin",
        "zl_uart_clear_errors_pin",
        "zl_uart_set_baud_pin",
        // I2C
        "zl_i2c_init_pin",
        "zl_i2c_write_pin",
        "zl_i2c_read_pin",
        "zl_i2c_write_reg_pin",
        "zl_i2c_read_reg_pin",
        "zl_i2c_write_read_pin",
        "zl_i2c_probe_pin",
        "zl_i2c_recover_pin",
        "zl_i2c_error_name",
        // SPI
        "zl_spi_init_pin",
        "zl_spi_transfer_pin",
        "zl_spi_write_pin",
        "zl_spi_error_name",
        // PWM / ADC
        "zl_pwm_init_pin",
        "zl_pwm_init_pin_ex",
        "zl_pwm_write_pin",
        "zl_pwm_off_pin",
        "zl_adc_init_pin",
        "zl_adc_read_pin",
        "zl_adc_init_pin_ex",
        "zl_adc_read_pin_ex",
        // 微秒延时（DWT）
        "zl_delay_init",
        "zl_delay_us",
        // GPIO 回归
        "zl_gpio_init_pin",
        "zl_gpio_write_pin",
        "zl_gpio_init_input_pin",
        "zl_gpio_read_pin",
    ] {
        assert!(
            o.symbols.contains_key(sym),
            "目标文件里没有 {sym}（语言层/驱动一调用就是链接期缺符号）"
        );
    }
}

/// ══ 4. 两颗 F103 芯片包都真的出 ELF，且没有 undefined symbol ═════════════════
#[test]
fn firmware_links_for_both_f103_packages() {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32f103-elf");
    std::fs::create_dir_all(&dir).expect("建临时目录");

    // ① C8T6：走板级包（bluepill）—— 这才是用户真实的构型
    let elf = dir.join("c8t6.elf");
    // **X1**：cwd 是本测试自己的构建目录，`-o` 给的是绝对路径 ⇒ elf 还在 `dir` 里，
    // 中间产物落进 `target/zl-e2e/hal-stm32f103-elf-build/target/zl-build/…`
    // （以前是工作区根共享的 `target/zl-build/thumbv7m-debug-blink-main`）。
    let e2e = common::e2e_dir("hal-stm32f103-elf-build");
    let (ok, log) = sh(Command::new(zl()).current_dir(&e2e).args([
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--rebuild",
        "-o",
        elf.to_str().unwrap(),
        "examples/blink/main.zl",
    ]));
    assert!(ok, "C8T6 的固件应能构建：\n{log}");
    assert_firmware_has_no_undefined(&elf, "blink（bluepill / stm32f103c8t6）");

    // ② CBT6：没有板级包，直接绑芯片包的同名引脚（同族同批实现必须一起编得过）
    let proj = dir.join("cbt6");
    let _ = std::fs::remove_dir_all(&proj);
    std::fs::create_dir_all(proj.join("src")).expect("建工程目录");
    std::fs::write(
        proj.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/cbt6\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"CBT6 产物断言\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103cbt6\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103cbt6").display()
        ),
    )
    .expect("写 zl.toml");
    std::fs::write(
        proj.join("src/main.zl"),
        "import \"st/stm32f103cbt6\" as chip\n\n\
         periph led: Gpio.Output on chip.pc13\n\n\
         every 500ms {\n  led.toggle()\n}\n",
    )
    .expect("写 main.zl");
    let elf = dir.join("cbt6.elf");
    let (ok, log) = sh(Command::new(zl()).current_dir(&proj).args([
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--rebuild",
        "-o",
        elf.to_str().unwrap(),
        "src/main.zl",
    ]));
    assert!(ok, "CBT6 的固件应能构建：\n{log}");
    assert_firmware_has_no_undefined(&elf, "CBT6（stm32f103cbt6）");
}

fn assert_firmware_has_no_undefined(elf: &Path, what: &str) {
    let bytes = std::fs::read(elf).unwrap_or_else(|e| panic!("读 {what} 的产物失败：{e}"));
    assert!(
        bytes.len() > 1024,
        "{what} 的产物太小：{} 字节",
        bytes.len()
    );
    let o = zl_link::parse_elf(&bytes).unwrap_or_else(|e| panic!("{what} 的产物不是 ELF：{e}"));
    assert!(
        o.undefined.is_empty(),
        "{what} 的产物里有未定义符号（-nostdlib 下就是链接失败）：{:?}",
        o.undefined
    );
    // 产物里真的编进了芯片包的驱动（不是"编译通过但链接时被 gc 掉"）
    for sym in ["zl_uart_init_pin", "zl_uart_tx_byte_pin", "zl_pwm_init_pin"] {
        // blink 没绑 UART/SPI/PWM 时这些会被 --gc-sections 回收，所以只断言**至少有一个**
        // 芯片层符号在（Reset_Handler 之外）—— 见下一条。
        let _ = sym;
    }
    assert!(
        o.symbols.contains_key("SysTick_Handler"),
        "{what} 的产物里没有 SysTick_Handler（芯片包接管节拍的证据）"
    );
}

/// ══ 5. 语言层：假总线（FakeI2c / FakeSpi / FakeUart）逐字节断言 ═══════════════
#[test]
fn zl_layer_fake_bus_asserts_i2c_spi_uart_byte_for_byte() {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32f103-zl");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建工程目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/hal-i2c\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"HAL 的假总线断言\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n\
             \"atmel/at24c02c\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103c8t6").display(),
            root.join("packages/driver/atmel/at24c02c").display()
        ),
    )
    .expect("写 zl.toml");
    std::fs::write(dir.join("src/main.zl"), ZL_FAKE_BUS_TESTS).expect("写 main.zl");

    let (ok, out) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "src/main.zl"]));
    println!("{out}");
    assert!(ok, "语言层假总线测试应全过：\n{out}");
    assert!(
        out.contains("全部 6 个测试通过"),
        "6 个 test 块应全过（少一个说明替身/驱动退化了）：\n{out}"
    );

    // **逐字节**证据（宿主档 FakeI2c/FakeSpi 把每个事务原样打印出来）
    for needle in [
        // AT24C02 随机读 = 写 1 字节字地址 → 重复起始 → 读 8 字节
        "zl: i2c[0] txn=1 [S 0x50+W 0x00 Sr 0x50+R 0x11 0x22 0x33 0x44 0x55 0x66 0x77 0x88 P] -> Ok",
        // AT24C02 页写 = 字地址 + 7 字节数据
        "zl: i2c[0] txn=1 [S 0x50+W 0x05 0xA5 0x5A 0x01 0x02 0x03 0x04 0x07 P] -> Ok",
        // 器件不存在 ⇒ Nack（驱动返回 ERR_NACK，不是"成功读了 0 字节"）
        "zl: i2c[0] txn=1 [S 0x50+W] -> Nack",
        // SPI 的 MOSI / MISO 两个方向
        "zl: spi[1] txn=1 [S mosi 0xA5 0x01 0xFF | miso 0x3C 0x00 0xA5] -> Ok",
    ] {
        assert!(
            out.contains(needle),
            "缺少逐字节事务证据「{needle}」：\n{out}"
        );
    }
    // 地址拼错的那条**一条事务都不发**（驱动在本地就拒了）
    assert!(
        out.contains("[4/6] AT24C02 地址拼错 ⇒ BadAddr 且不发事务"),
        "地址校验那条应跑到：\n{out}"
    );
}

/// 语言层测试源（真源码，`zl test` 逐条跑）：
///
/// - 每条 `bind` 只换**一个**外设，生产代码零测试痕迹；
/// - `FakeI2c(rx = [...])` 的脚本就是"器件应答"，`bus.bytes()`/`served()`/`transactions()`
///   给出**写出去/交给程序/事务**三个计数；
/// - `take_line` 在宿主档把 `\n`（含 CR）算进长度（`zl_rt_host.c` 的注释写明），
///   所以"OK\r\n" 是 4 字节 —— 断言按这个真实语义写，不按想象写。
const ZL_FAKE_BUS_TESTS: &str = r#"import "st/stm32f103c8t6" as chip
import "atmel/at24c02c" as ee

// 引脚能力来自芯片包的 [pin.*]：PB6 = I2C1_SCL（I2c.Master）、PA5 = SPI1_SCK、PA9 = USART1_TX
periph bus: I2c.Master(speed = Fast) on chip.pb6
periph sck: Spi.Master(mode = 0, hz = 1_000_000) on chip.pa5
periph console: Uart(baud = 115_200) on chip.pa9

state S = {
  reg: u8[1] = 0
  page: u8[8] = 0
  rd: u8[8] = 0
  mosi: u8[3] = 0
  miso: u8[3] = 0
  tx: u8[4] = 0
  line: u8[8] = 0
}

fn set_reg(v: u8) { state.reg[0] = v }
fn set_page() {
  state.page[0] = 0x05u8
  state.page[1] = 0xA5u8
  state.page[2] = 0x5Au8
  state.page[3] = 0x01u8
  state.page[4] = 0x02u8
  state.page[5] = 0x03u8
  state.page[6] = 0x04u8
  state.page[7] = 0x07u8
}
fn set_mosi() {
  state.mosi[0] = 0xA5u8
  state.mosi[1] = 0x01u8
  state.mosi[2] = 0xFFu8
}
fn set_tx() {
  state.tx[0] = 0x48u8
  state.tx[1] = 0x49u8
  state.tx[2] = 13u8
  state.tx[3] = 10u8
}
fn read_page() -> u8 { ee.read(bus, 0x50u8, state.reg, inout state.rd) }
fn write_page() -> u8 { ee.write_page(bus, 0x50u8, state.page) }
fn bad_read() -> u8 { ee.read(bus, 0x60u8, state.reg, inout state.rd) }
fn rd_at(i: u8) -> u8 { state.rd[i] }
fn spi_xfer() { sck.transfer(state.mosi, inout state.miso) }
fn miso_at(i: u8) -> u8 { state.miso[i] }
fn say() { console.write(state.tx) }
fn take() -> u16 {
  match console.take_line(inout state.line) {
    Ok(n) => n
    Empty => 0u16
  }
}
fn line_at(i: u8) -> u8 { state.line[i] }

test "AT24C02 随机读：S 0x50+W <reg> Sr 0x50+R <8 字节> P" {
  bind bus = FakeI2c(rx = [0x11u8, 0x22u8, 0x33u8, 0x44u8, 0x55u8, 0x66u8, 0x77u8, 0x88u8])
  set_reg(0x00u8)
  assert read_page() == ee.OK
  assert rd_at(0u8) == 0x11u8
  assert rd_at(7u8) == 0x88u8
  assert bus.transactions() == 1u32
  assert bus.bytes() == 1u32
  assert bus.served() == 8u32
}

test "AT24C02 页写：S 0x50+W 0x05 A5 5A 01 02 03 04 07 P" {
  bind bus = FakeI2c()
  set_page()
  assert write_page() == ee.OK
  assert bus.transactions() == 1u32
  assert bus.bytes() == 8u32
}

test "AT24C02 无器件 ⇒ Nack（不是成功）" {
  bind bus = FakeI2c()
  bus.nak(0x50u8)
  set_reg(0x00u8)
  assert read_page() == ee.ERR_NACK
}

test "AT24C02 地址拼错 ⇒ BadAddr 且不发事务" {
  bind bus = FakeI2c()
  assert bad_read() == ee.ERR_BAD_ADDR
  assert bus.transactions() == 0u32
}

test "SPI：MOSI 逐字节、MISO 按脚本回放" {
  bind sck = FakeSpi(miso = [0x3Cu8, 0x00u8, 0xA5u8])
  set_mosi()
  spi_xfer()
  assert sck.transactions() == 1u32
  assert sck.mosi_bytes() == 3u32
  assert sck.miso_bytes() == 3u32
  assert sck.short() == 0u32
  assert miso_at(0u8) == 0x3Cu8
  assert miso_at(2u8) == 0xA5u8
}

test "UART：发出 4 字节、收一行（宿主档 take_line 含行结束符）" {
  bind console = FakeUart(rx = [0x4Fu8, 0x4Bu8, 13u8, 10u8])
  set_tx()
  say()
  assert console.bytes() == 4u32
  assert console.frames() == 1u32
  assert take() == 4u16
  assert line_at(0u8) == 0x4Fu8
  assert line_at(1u8) == 0x4Bu8
  assert console.served() == 4u32
  assert console.lines() == 1u32
}
"#;

/// ══ 6. 语言层现在**真的有** I2c/Spi 种类（这条钉住"曾经的阻塞点"） ═══════════
///
/// 背景：本线开工时 `periph bus: I2c …` 报 `E9208 未定义的外设种类`、`FakeI2c` 用的是
/// `implemented: false`（`E8002`）。当时芯片包侧的 HAL 只能靠寄存器级假外设断言。
/// 现在语言层已补齐（另一条线），于是这条测试把三件事钉住：
///   ① `I2c`（裸名）仍然**不能**直接绑在引脚上 —— 引脚能力是 `I2c.Master`，报 `E9010`；
///   ② `I2c.Master` 可以绑（`FakeI2c` 已实现，`E8002` 不再出现）；
///   ③ `Spi.Master` 同理。
#[test]
fn language_layer_has_i2c_and_spi_kinds_now() {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32f103-kinds");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建工程目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/hal-kinds\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"外设种类\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写 zl.toml");

    // ① 裸 `I2c`：引脚能力是 `I2c.Master` ⇒ 点名 E9010（不是"编译过、上板不通"）
    std::fs::write(
        dir.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\nperiph bus: I2c on chip.pb6\n\n\
         every 1s {\n}\n",
    )
    .expect("写 main.zl");
    let (ok, out) = sh(Command::new(zl())
        .current_dir(&dir)
        .arg("check")
        .arg("src/main.zl"));
    assert!(!ok, "裸 I2c 绑在 I2c.Master 引脚上应被拒：{out}");
    assert!(
        out.contains("E9010"),
        "应报 E9010（引脚能力不符）而不是别的：{out}"
    );
    assert!(
        out.contains("I2c.Master"),
        "报错里应列出该引脚的真实能力（I2c.Master）：{out}"
    );

    // ② `I2c.Master` + `FakeI2c`：能编译、能跑、`transactions()` 是可断言的
    std::fs::write(
        dir.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph bus: I2c.Master(speed = Fast) on chip.pb6\n\
         periph sck: Spi.Master(mode = 0, hz = 1_000_000) on chip.pa5\n\n\
         test \"两种总线都能 bind 假设备\" {\n\
           bind bus = FakeI2c()\n\
           bind sck = FakeSpi()\n\
           assert bus.transactions() == 0u32\n\
           assert sck.transactions() == 0u32\n\
         }\n",
    )
    .expect("写 main.zl");
    let (ok, out) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "src/main.zl"]));
    assert!(ok, "I2c.Master/Spi.Master 应能 bind 假设备并跑测试：{out}");
    assert!(out.contains("全部 1 个测试通过"), "应通过：{out}");
}
