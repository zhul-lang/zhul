//! **STM32 ADC 时钟事实的一致性**（task-91）：
//! `chip.toml [adc] max_clock_hz`（机器可读芯片事实）必须与 `drivers.h` 里驱动实际消费的
//! `ZL_ADC_FADC_MAX_HZ`（编译期选档用）**同一数值** —— 否则"文档事实"和"驱动行为"会漂移。
//! 出处（datasheet 页号）在各自包的 SOURCE「ADC datasheet 电气特性」「ADC 时钟事实与自动分频」节。
//!
//! **真板未验证 ✗**：本测试只做两处事实的一致性。

use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

/// 在 `drivers.h` 里找 `#define ZL_ADC_FADC_MAX_HZ <数字>u`。
fn drivers_fact(hdr: &str) -> u32 {
    let line = hdr
        .lines()
        .find(|l| l.trim_start().starts_with("#define ZL_ADC_FADC_MAX_HZ"))
        .unwrap_or_else(|| panic!("drivers.h 里没有 ZL_ADC_FADC_MAX_HZ：{hdr:.200}"));
    let tok = line
        .split_whitespace()
        .nth(2)
        .expect("宏应有数值")
        .trim_end_matches('u')
        .replace('_', "");
    tok.parse()
        .unwrap_or_else(|_| panic!("宏数值解析失败：{line}"))
}

/// 在 `chip.toml` 的 `[adc]` 段里找 `max_clock_hz = <数字>`。
fn toml_fact(toml: &str) -> u32 {
    let mut in_adc = false;
    for l in toml.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            in_adc = t == "[adc]";
            continue;
        }
        if in_adc {
            if let Some(rest) = t.strip_prefix("max_clock_hz") {
                let val = rest
                    .split('=')
                    .nth(1)
                    .unwrap_or("")
                    .split('#')
                    .next()
                    .unwrap_or("")
                    .trim();
                return val
                    .replace('_', "")
                    .parse()
                    .unwrap_or_else(|_| panic!("max_clock_hz 解析失败：{l}"));
            }
        }
    }
    panic!("[adc] 段里没有 max_clock_hz")
}

#[test]
fn stm32_adc_clock_facts_match_between_chip_toml_and_drivers_h() {
    let root = workspace_root();
    // 7 颗补了 fADC 上限事实的 STM32（task-88/91 五颗 + task-99 G4 两颗；出处见各自 SOURCE）。
    let chips = [
        "stm32f401ccu6",
        "stm32f407vgt6",
        "stm32f411ceu6",
        "stm32g070rbt6",
        "stm32h743vit6",
        // task-99：G4 两颗补了 datasheet fADC 上限（DS12589 p.118 / DS12288 p.139）
        "stm32g431cbt6",
        "stm32g474ret6",
    ];
    for chip in chips {
        let dir = root.join("packages/chip/st").join(chip);
        let toml = std::fs::read_to_string(dir.join("chip.toml")).expect("读 chip.toml");
        let hdr = std::fs::read_to_string(dir.join("drivers.h")).expect("读 drivers.h");
        let a = toml_fact(&toml);
        let b = drivers_fact(&hdr);
        assert_eq!(
            a, b,
            "{chip}: chip.toml [adc] max_clock_hz={a} 与 drivers.h ZL_ADC_FADC_MAX_HZ={b} 不一致（会漂移）"
        );
        assert!(a > 1_000_000, "{chip}: fADC 上限异常小：{a}");
    }
}

/// **task-101 → task-106**：`tADCVREG_STUP`（max 20µs）等待必须是芯片包**真实** `zl_delay_us`
/// 的调用，位置在 ADVREGEN=1 之后、ADCAL=1 之前；并且 7 颗 STM32 包的 `zl_delay_us` 实现
/// （M4/M7 = DWT CYCCNT；G070 = SysTick VAL）必须在源码里可审计。
/// 本测试是静态文本事实（编译/运行证据在 `hal_stm32g0*/g4*` 夹具与 `busy_wait_stm32` e2e 里）。
#[test]
fn stm32_delay_us_and_adc_vreg_wait_are_pinned() {
    let root = workspace_root();
    // ① 7 颗包都要声明 zl_delay_us（cgen 的 chip_delay_us 判据）+ SOURCE 写清 task-106 事实。
    let dwt_chips = [
        "stm32f401ccu6",
        "stm32f407vgt6",
        "stm32f411ceu6",
        "stm32g431cbt6",
        "stm32g474ret6",
        "stm32h743vit6",
    ];
    for chip in dwt_chips.iter().copied().chain(["stm32g070rbt6"]) {
        let dir = root.join("packages/chip/st").join(chip);
        let hdr = std::fs::read_to_string(dir.join("drivers.h")).expect("读 drivers.h");
        assert!(
            hdr.contains("void zl_delay_us(uint32_t us);"),
            "{chip}: drivers.h 缺 `void zl_delay_us(uint32_t us);`（cgen 的 busy_wait_us 转发判据）"
        );
        assert!(
            hdr.contains("ZL_DELAY_CPU_HZ"),
            "{chip}: drivers.h 缺 ZL_DELAY_CPU_HZ（主频事实宏）"
        );
        assert!(
            hdr.contains("uint32_t zl_chip_us_now(void);"),
            "{chip}: drivers.h 缺 `uint32_t zl_chip_us_now(void);`（cgen 的 us_now 转发判据）"
        );
        let src = std::fs::read_to_string(dir.join("SOURCE")).expect("读 SOURCE");
        assert!(
            src.contains("task-106") && src.contains("zl_delay_us"),
            "{chip}: SOURCE 缺 task-106 的 zl_delay_us 事实登记"
        );
    }
    // ② DWT 包：实现必须读 CYCCNT；G070（M0+）必须走 SysTick VAL。
    for chip in dwt_chips {
        let regs =
            std::fs::read_to_string(root.join("packages/chip/st").join(chip).join("registers.c"))
                .expect("读 registers.c");
        assert!(
            regs.contains("ZL_DELAY_DWT_CYCCNT"),
            "{chip}: 驱动没有用 DWT CYCCNT 实现 zl_delay_us"
        );
    }
    for chip in dwt_chips {
        let regs =
            std::fs::read_to_string(root.join("packages/chip/st").join(chip).join("registers.c"))
                .expect("读 registers.c");
        assert!(
            regs.contains("zl_chip_us_now(void)") && regs.contains("ZL_DELAY_DWT_CYCCNT"),
            "{chip}: 驱动里缺 zl_chip_us_now（应该用 DWT CYCCNT 累计实现 µs 时基）"
        );
    }
    let g0 = std::fs::read_to_string(root.join("packages/chip/st/stm32g070rbt6/registers.c"))
        .expect("读 G070 registers.c");
    assert!(
        g0.contains("ZL_DELAY_SYSTICK_VAL") && !g0.contains("ZL_DELAY_DWT_CYCCNT"),
        "G070（Cortex-M0+，无 DWT）必须用 SysTick VAL 实现 zl_delay_us"
    );
    assert!(
        g0.contains("zl_chip_us_now(void)") && g0.contains("zl_now()"),
        "G070: zl_chip_us_now 应该用 SysTick 节拍（zl_now）+ VAL 细分实现"
    );
    // ③ ADC 稳压等待：ADVREGEN → ZL_ADC_VREG_WAIT(a) → ADCAL，且等待体是 zl_delay_us(20)。
    for chip in ["stm32g070rbt6", "stm32g431cbt6", "stm32g474ret6"] {
        let dir = root.join("packages/chip/st").join(chip);
        let hdr = std::fs::read_to_string(dir.join("drivers.h")).expect("读 drivers.h");
        assert!(
            hdr.contains("#define ZL_ADC_VREG_STUP_US 20u"),
            "{chip}: drivers.h 缺 ZL_ADC_VREG_STUP_US 20u（DS: tADCVREG_STUP max 20µs）"
        );
        let regs = std::fs::read_to_string(dir.join("registers.c")).expect("读 registers.c");
        let adv = regs
            .find("a->CR |= (1u << 28);")
            .unwrap_or_else(|| panic!("{chip}: registers.c 里找不到 ADVREGEN 置位行"));
        let wait = regs
            .find("ZL_ADC_VREG_WAIT(a);")
            .unwrap_or_else(|| panic!("{chip}: registers.c 里找不到 ZL_ADC_VREG_WAIT(a); 调用"));
        let adcal = regs
            .find("a->CR |= (1u << 31);")
            .unwrap_or_else(|| panic!("{chip}: registers.c 里找不到 ADCAL 置位行"));
        assert!(
            adv < wait && wait < adcal,
            "{chip}: 顺序应为 ADVREGEN 置位 → ZL_ADC_VREG_WAIT(a) → ADCAL 置位（现在是 {adv} / {wait} / {adcal}）"
        );
        assert!(
            regs.contains("#  define ZL_ADC_VREG_WAIT(a) zl_delay_us(ZL_ADC_VREG_STUP_US)"),
            "{chip}: ZL_ADC_VREG_WAIT 必须调用真实 zl_delay_us(ZL_ADC_VREG_STUP_US)（task-106）"
        );
    }
}

/// **task-114**：多 ADC fADC 事实（G4 的 52/42/56MHz）与 VDDA<2.4V 的 BOOSTEN 必须被钉死：
/// G431/G474 的 drivers.h 有多个 ADC 上限宏（数值与 datasheet 页号一致），三个包都有
/// `-DZL_ADC_SIMULTANEOUS` 的 E8002 守卫与 `SYSCFG_CFGR1.bit8` 的 BOOSTEN 写路径，
/// 且默认（无 VDDA 事实）不生成写寄存器的代码。
#[test]
fn adc_multi_adc_facts_and_boosten_are_pinned() {
    let root = workspace_root();
    // ① G4：多 ADC fADC 事实宏（DS12589 p.118 / DS12288 p.139）
    for chip in ["stm32g431cbt6", "stm32g474ret6"] {
        let hdr =
            std::fs::read_to_string(root.join("packages/chip/st").join(chip).join("drivers.h"))
                .expect("读 drivers.h");
        assert!(
            hdr.contains("#define ZL_ADC_FADC_MULTI_SE_HIGH_VDDA_MAX_HZ 52000000u")
                && hdr.contains("#define ZL_ADC_FADC_MULTI_SE_MAX_HZ 42000000u")
                && hdr.contains("#define ZL_ADC_FADC_MULTI_DIFF_MAX_HZ 56000000u"),
            "{chip}: drivers.h 缺多 ADC fADC 事实宏（52/42/56MHz，DS12589 p.118 / DS12288 p.139）"
        );
        let src = std::fs::read_to_string(root.join("packages/chip/st").join(chip).join("SOURCE"))
            .expect("读 SOURCE");
        assert!(
            src.contains("p.118") && src.contains("p.139") && src.contains("未做"),
            "{chip}: SOURCE 缺多 ADC 事实页号或未做说明"
        );
    }
    // ② 三个包都有多 ADC 守卫 + BOOSTEN bit8 写路径，且都受 ZL_VDDA_MV / ZL_ADC_SIMULTANEOUS 门控
    for chip in ["stm32g070rbt6", "stm32g431cbt6", "stm32g474ret6"] {
        let regs =
            std::fs::read_to_string(root.join("packages/chip/st").join(chip).join("registers.c"))
                .expect("读 registers.c");
        // G4 的文案在 task-168 已升级为"只实现了 zl_adc_read_dual()（dual 契约），板级
        // 多 ADC 独立采样仍未实现"；判据放宽为"E8002 + 多 ADC + 未做"，不绑死某一个句式。
        assert!(
            regs.contains("E8002:") && regs.contains("多 ADC") && regs.contains("未做"),
            "{chip}: registers.c 缺多 ADC 的 E8002 编译期点名（含「多 ADC」+「未做」）"
        );
        assert!(
            regs.contains("#if defined(ZL_ADC_SIMULTANEOUS)"),
            "{chip}: 多 ADC 守卫必须只在 ZL_ADC_SIMULTANEOUS 时触发（否则默认构建会失败）"
        );
        assert!(
            regs.contains("ZL_SYSCFG->CFGR1 |= (1u << 8)")
                && regs.contains("ZL_SYSCFG->CFGR1 &= ~(1u << 8)")
                && regs.contains("#if defined(ZL_VDDA_MV)"),
            "{chip}: BOOSTEN 写路径必须是 SYSCFG_CFGR1.bit8 且受 ZL_VDDA_MV 门控（默认不写）"
        );
        let src = std::fs::read_to_string(root.join("packages/chip/st").join(chip).join("SOURCE"))
            .expect("读 SOURCE");
        assert!(
            src.contains("BOOSTEN") && src.contains("未做"),
            "{chip}: SOURCE 缺 BOOSTEN 说明或未做项"
        );
    }
}
