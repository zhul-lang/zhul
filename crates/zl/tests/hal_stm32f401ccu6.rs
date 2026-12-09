//! **stm32f401ccu6 的 ADC 驱动**（task-57）：在宿主上真跑 `packages/chip/st/stm32f401ccu6/registers.c`，
//! 逐寄存器断言 `zl_adc_init_pin_ex` / `zl_adc_read_pin_ex` 的行为。
//!
//! 证据形状与 `hal_stm32f103.rs` / `hal_esp32c3.rs` 一致：`crates/zl/tests/fixtures/hal_stm32f4_adc_fake.c`
//! 把用到的外设指针重定向到 RAM 假寄存器数组、预置 EOC/ADRDY（"硬件会做的事"），再 `#include`
//! **真 registers.c**。本文件只负责编译/运行并核对「PASS 数 == 期望值」，避免"什么都没跑也算通过"。
//!
//! 覆盖：RES 档位（12/10/8/6）、ALIGN 右对齐、序列长度/通道号、GPIO 模拟模式、ADC 时钟使能、
//! ADVREGEN、N<12 右移取高位、continuous 写 CONT+启动且 read 读最新 DR、
//! 切回单次清 CONT、以及"N>12 / 非法档位 / 无 ADC1 通道"三条点名停机。
//!
//! **真板未验证 ✗**：这里证明的是寄存器序列与换算，不是硅上精度；校准/ADCCLK 没有手册出处（未做）。

use std::path::PathBuf;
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
    workspace_root().join("packages/chip/st/stm32f401ccu6")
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

#[test]
fn adc_driver_runs_on_the_host_and_matches_register_facts() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32f401ccu6-adc");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_stm32f4_adc_fake.c");
    let exe = dir.join("hal_adc");
    let out = Command::new(&cc)
        .args([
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
        ])
        .output()
        .expect("运行宿主 C 编译器");
    assert!(
        out.status.success(),
        "ADC 夹具应能编过（真 registers.c）：\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&exe).output().expect("运行 ADC 夹具");
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    let summary = stdout
        .lines()
        .find(|l| l.starts_with("SUMMARY "))
        .unwrap_or_else(|| panic!("夹具没有打印 SUMMARY：{stdout}{stderr}"));
    let field = |key: &str| -> u32 {
        summary
            .split_whitespace()
            .find_map(|w| w.strip_prefix(&format!("{key}=")))
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| panic!("SUMMARY 里没有 {key}：{summary}"))
    };
    // 21 条断言（数字只增不减：少一条说明断言被删了）。
    assert_eq!(field("pass"), 21, "断言条数变了（应为 18）：{summary}");
    assert_eq!(field("fail"), 0, "有断言失败：{summary}（细节见夹具输出）");
    assert_eq!(
        stdout.matches("PASS ").count(),
        21,
        "PASS 行数与汇总不一致（有断言被跳过？）"
    );
    assert!(run.status.success(), "夹具本身应返回 0：\n{stdout}{stderr}");

    // 逐字节证据：关键寄存器写/换算的行都留一份。
    for want in [
        "PASS 精度/ADCPRE=11（PCLK2/8 保守，无 PCLK2 事实；F4 家族 RM0368 §11.12.15 p.233 / RM0383 / RM0090 §13.3.2 p.388）",
        "PASS 精度/PA0（ch0）SMPR1[2:0]=111（480 周期；F4 家族 RM0368 §11.12.4 p.227 / RM0090 §13.12.4 p.418）",
    ] {
        assert!(
            stdout.contains(want),
            "夹具输出里缺少证据 `{want}`：\n{stdout}"
        );
    }
}

/// **task-91 事实路径**：板级 `[clock]` 会被 `zl build` 注入 `-DZL_CLOCK_SYSCLK_HZ`（每个编译单元，
/// 包括芯片包 `registers.c`）；这里用同一个宏直接编译**真 registers.c**，断言驱动按
/// `ceil(PCLK/fADC_max)` 选出的分频满足上限且是最小满足档（夹具里验性质，不复制算法）。
/// **真板未验证 ✗**（只证明编译期选档与寄存器写入）。
#[test]
fn adc_driver_with_board_clock_fact_selects_fastest_divider() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32f401ccu6-adc-clock-fact");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_stm32f4_adc_fake.c");
    let exe = dir.join("hal_adc");
    let out = Command::new(&cc)
        .args([
            "-std=gnu11",
            "-Wall",
            "-Wextra",
            "-O1",
            "-DZL_CLOCK_SYSCLK_HZ=84000000u",
            "-I",
            chip_dir().to_str().unwrap(),
            "-I",
            root.join("crates/zl-rt/runtime").to_str().unwrap(),
            fixture.to_str().unwrap(),
            "-o",
            exe.to_str().unwrap(),
        ])
        .output()
        .expect("运行宿主 C 编译器");
    assert!(
        out.status.success(),
        "事实路径夹具应能编过：\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&exe).output().expect("运行 ADC 夹具");
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    let summary = stdout
        .lines()
        .find(|l| l.starts_with("SUMMARY "))
        .unwrap_or_else(|| panic!("夹具没有打印 SUMMARY：{stdout}{stderr}"));
    let field = |key: &str| -> u32 {
        summary
            .split_whitespace()
            .find_map(|w| w.strip_prefix(&format!("{key}=")))
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| panic!("SUMMARY 里没有 {key}：{summary}"))
    };
    assert_eq!(field("pass"), 21, "事实路径断言条数变了：{summary}");
    assert_eq!(field("fail"), 0, "事实路径有断言失败：{summary}");
    assert!(
        stdout.contains("PASS 精度/ADCPRE 自动选档：ADCCLK<=fADC 且最小满足（task-91 事实路径）"),
        "事实路径缺少证据行：\n{stdout}"
    );
}
