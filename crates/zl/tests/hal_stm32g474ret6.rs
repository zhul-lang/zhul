//! **stm32g474ret6 的 ADC 驱动**（task-57）：在宿主上真跑 `packages/chip/st/stm32g474ret6/registers.c`，
//! 逐寄存器断言 `zl_adc_init_pin_ex` / `zl_adc_read_pin_ex` 的行为。
//!
//! 证据形状与 `hal_stm32f103.rs` / `hal_esp32c3.rs` 一致：`crates/zl/tests/fixtures/hal_stm32g474_adc_fake.c`
//! 把用到的外设指针重定向到 RAM 假寄存器数组、预置 EOC/ADRDY（"硬件会做的事"），再 `#include`
//! **真 registers.c**。本文件只负责编译/运行并核对「PASS 数 == 期望值」，避免"什么都没跑也算通过"。
//!
//! 覆盖：RES 档位（12/10/8/6）、ALIGN 右对齐、序列长度/通道号、GPIO 模拟模式、ADC 时钟使能、
//! ADVREGEN、DEEPPWD 退出、CKMODE=SyncDiv1、N<12 右移取高位、continuous 写 CONT+启动且 read 读最新 DR、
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
    workspace_root().join("packages/chip/st/stm32g474ret6")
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
    let dir = root.join("target/zl-e2e/hal-stm32g474ret6-adc");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_stm32g474_adc_fake.c");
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
    // 62 条断言（task-101/106 的 tADCVREG_STUP → zl_delay_us(20) 证据；数字只增不减）。
    assert_eq!(field("pass"), 67, "断言条数变了（应为 67）：{summary}");
    assert_eq!(field("fail"), 0, "有断言失败：{summary}（细节见夹具输出）");
    assert_eq!(
        stdout.matches("PASS ").count(),
        67,
        "PASS 行数与汇总不一致（有断言被跳过？）"
    );
    assert!(run.status.success(), "夹具本身应返回 0：\n{stdout}{stderr}");

    // 逐字节证据：关键寄存器写/换算的行都留一份。
    for want in [
        "PASS 精度/ADC3 ch5（PB13）SMPR1[17:15]=111",
        "PASS 精度/ADC5 校准+使能（ADVREGEN=1/ADEN=1）",
        "PASS 精度/校准：tADCVREG_STUP 等待 = zl_delay_us(20)，且在 ADVREGEN 后、ADCAL 前（task-106）",
        "PASS 精度/us_now：1000µs 的周期数换算回 1000µs",
        "PASS 精度/BOOSTEN：无低 VDDA 事实 ⇒ 不写 BOOSTEN（复位 0；默认产物不变）",
    ] {
        assert!(
            stdout.contains(want),
            "夹具输出里缺少证据 `{want}`：\n{stdout}"
        );
    }
}

/// **task-99 事实路径**：板级 `[clock]` 会被 `zl build` 注入 `-DZL_CLOCK_SYSCLK_HZ`（每个编译单元，
/// 含芯片包 `registers.c`）；这里用同一宏直接编译**真 registers.c**，断言驱动按
/// `ceil(adc_hclk/fADC_max)` 选出的 CKMODE 满足上限且是最小满足档（夹具验性质，不复制算法）。
/// **真板未验证 ✗**（只证明编译期选档与寄存器写入）。
#[test]
fn adc_driver_with_board_clock_fact_selects_fastest_divider() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32g474ret6-adc-clock-fact");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_stm32g474_adc_fake.c");
    let exe = dir.join("hal_adc");
    let out = Command::new(&cc)
        .args([
            "-std=gnu11",
            "-Wall",
            "-Wextra",
            "-O1",
            "-DZL_CLOCK_SYSCLK_HZ=170000000u",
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
    assert_eq!(field("pass"), 67, "事实路径断言条数变了：{summary}");
    assert_eq!(field("fail"), 0, "事实路径有断言失败：{summary}");
    assert!(
        stdout.contains("PASS 精度/校准：tADCVREG_STUP 等待 = zl_delay_us(20)，且在 ADVREGEN 后、ADCAL 前（task-106）"),
        "事实路径缺少 zl_delay_us(20) 等待证据：\n{stdout}"
    );
    assert!(
        stdout.contains("PASS adc_ex/CKMODE 自动选档：adc_hclk/N<=fADC 且最小（task-99 事实路径）"),
        "事实路径缺少证据行：\n{stdout}"
    );
}

/// **task-99 失败用例**：时钟事实与 fADC 上限**组合无解**时，驱动必须编译期点名 E8002。
/// 这里给一个不可能的板级事实（SYSCLK=300 MHz，G4 芯片上限只有 170 MHz ⇒ /4=75 MHz > 60 MHz）。
#[test]
fn adc_clock_fact_with_no_valid_divider_is_rejected_at_compile_time() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32g474ret6-adc-clock-fact-bad");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_stm32g474_adc_fake.c");
    let exe = dir.join("hal_adc");
    let out = Command::new(&cc)
        .args([
            "-std=gnu11",
            "-O1",
            "-DZL_CLOCK_SYSCLK_HZ=300000000u",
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
        !out.status.success(),
        "无解组合本应编译失败，但它编过了：\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(log.contains("E8002"), "编译失败应点名 E8002：\n{log}");
    assert!(log.contains("无解"), "编译失败应说明组合无解：\n{log}");
}

/// **task-114**：低 VDDA（`-DZL_VDDA_MV=1800`）⇒ 驱动必须置 `SYSCFG_CFGR1.BOOSTEN`（bit8）
/// 且断言数不变（默认/事实两套断言）。出处：DS 注 2（G070 p.69 / G431 p.120 / G474 p.141）；
/// 位定义 G0 RM0444 p.248 / G4 RM0440 p.366 + Table 60 p.367。
#[test]
fn boosten_is_enabled_only_when_vdda_below_2400() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32g474ret6-boosten");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_stm32g474_adc_fake.c");
    let exe = dir.join("hal_adc");
    let out = Command::new(&cc)
        .args([
            "-std=gnu11",
            "-Wall",
            "-Wextra",
            "-O1",
            "-DZL_VDDA_MV=1800",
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
        "低 VDDA 事实应能编过：\n{}{}",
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
    assert_eq!(field("pass"), 67, "低 VDDA 事实下断言条数变了：{summary}");
    assert_eq!(field("fail"), 0, "低 VDDA 事实下有断言失败：{summary}");
    assert!(stdout.contains("PASS 精度/BOOSTEN：VDDA<2.4V ⇒ SYSCFG_CFGR1.BOOSTEN(bit8)=1（DS 注 2 / RM p.248/p.366）"),
        "低 VDDA 事实下应有 BOOSTEN=1 的证据：\n{stdout}");
}

/// **task-114 失败用例**：声明"多 ADC 同时采样"（`-DZL_ADC_SIMULTANEOUS=1`）⇒ 驱动**未实现**
/// 多 ADC/双 ADC 同步 ⇒ 编译期 `#error E8002` 点名（不假装支持）。
#[test]
fn multi_adc_simultaneous_is_rejected_at_compile_time() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32g474ret6-multi-adc");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_stm32g474_adc_fake.c");
    let exe = dir.join("hal_adc");
    let out = Command::new(&cc)
        .args([
            "-std=gnu11",
            "-O1",
            "-DZL_ADC_SIMULTANEOUS=1",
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
        !out.status.success(),
        "多 ADC 同时采样本应编译失败，但它编过了：\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(log.contains("E8002"), "编译失败应点名 E8002：\n{log}");
    assert!(
        log.contains("多 ADC"),
        "编译失败应说明多 ADC 未实现：\n{log}"
    );
}

/// **task-114 失败用例（G4）**：VDD≥2.4V 且 VDDA<2.4V ⇒ 按 RM0440 Table 60 p.367 应设
/// `ANASWVDD(bit9)` 而不是 `BOOSTEN`；驱动未实现 ANASWVDD ⇒ 编译期 `#error E8002` 点名。
#[test]
fn vdd_high_vdda_low_requires_anaswvdd_and_is_rejected() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-stm32g474ret6-anaswvdd");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_stm32g474_adc_fake.c");
    let exe = dir.join("hal_adc");
    let out = Command::new(&cc)
        .args([
            "-std=gnu11",
            "-O1",
            "-DZL_VDDA_MV=1800",
            "-DZL_VDD_MV=3300",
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
        !out.status.success(),
        "VDD≥2.4V+VDDA<2.4V 本应编译失败，但它编过了：\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(log.contains("E8002"), "编译失败应点名 E8002：\n{log}");
    assert!(
        log.contains("ANASWVDD"),
        "编译失败应说明 ANASWVDD 未实现：\n{log}"
    );
}
