//! **STM32 双 ADC 常规同步（regular simultaneous）+ 软件触发**（task-168）的驱动级验收。
//!
//! 事实出处（RM0440 Rev 9 第 21 章 ADC，仓库内 PDF）：
//! * **p.661 §21.4.30**：regular simultaneous 的 `DUAL[4:0]` 编码 = **0b00110**；同步触发来自
//!   master ADC 的 EXTSEL，slave 由硬件同步触发；
//! * **p.706 §21.8.2**：`ADCx_CCR` 地址 offset **0x308**（= 0x50000300+0x08），DUAL 在 bits 4:0；
//! * **p.710 §21.8.3**：`ADCx_CDR` 地址 offset **0x30C**，`RDATA_SLV[31:16]`/`RDATA_MST[15:0]`；
//! * **p.658**：写 master 的 ADSTART 会自动置 slave 的 ADSTART。
//!
//! 覆盖：`st/stm32g431cbt6`、`st/stm32g474ret6`（同属 RM0440 家族，两份 `registers.c` 都实现）。
//! **未做 ✗**：triple（ADC1+2+3）/ADC3-5 组合、injected/alternate/interleaved、DMA、AUTDLY；
//! **F4（RM0090）/H7（RM0433）的同名驱动本轮未实现**（事实已摘录，见 SOURCE/报告）；
//! **F411/F070 是单 ADC 硬件（无 dual）**；F103/F401 未取证 ⇒ 仍点名。
//! **真板未验证 ✗**：这里只证明「真源码编得过 + 契约符号在 + 关键寄存器/编码出现在实现里」。
//!
//! 运行条件：本机 `cc` 可用（没有就跳过，不把环境缺失当失败）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn cc_available() -> bool {
    Command::new("cc")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn build_dir(tag: &str) -> PathBuf {
    let d = workspace_root().join(format!("target/zl-e2e/adc-dual-{tag}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建目录");
    d
}

/// 编一份芯片包的真 `registers.c`（含 `zl_adc_read_dual`）到宿主目标文件。
fn compile_registers(chip: &str, out: &Path) -> String {
    let root = workspace_root();
    let pkg = root.join("packages/chip/st").join(chip);
    let st = Command::new("cc")
        .args([
            "-c",
            "-std=c11",
            "-O1",
            "-I",
            pkg.to_str().expect("路径"),
            "-I",
            root.join("crates/zl-rt/runtime").to_str().expect("路径"),
            pkg.join("registers.c").to_str().expect("路径"),
            "-o",
            out.to_str().expect("路径"),
        ])
        .output()
        .expect("运行 cc");
    format!(
        "{}{}",
        String::from_utf8_lossy(&st.stdout),
        String::from_utf8_lossy(&st.stderr)
    )
}

fn symbols(obj: &Path) -> String {
    let out = Command::new("nm").arg(obj).output().expect("运行 nm");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn check_chip(chip: &str, tag: &str) {
    let dir = build_dir(tag);
    let obj = dir.join("registers.o");
    let log = compile_registers(chip, &obj);
    assert!(
        log.is_empty() || !log.contains("error:"),
        "`{chip}` 的 registers.c 应当编得过（真源码）：\n{log}"
    );
    let syms = symbols(&obj);
    assert!(
        syms.contains("_zl_adc_read_dual") || syms.contains(" zl_adc_read_dual"),
        "`{chip}` 应导出 `zl_adc_read_dual`（双 ADC 契约符号）：\n{syms}"
    );
    // 契约与实现的关键事实必须真的在文件里（防止"符号在但实现是空壳/写错寄存器"的假实现）
    let src = std::fs::read_to_string(
        workspace_root().join(format!("packages/chip/st/{chip}/registers.c")),
    )
    .expect("读 registers.c");
    for want in [
        "0x06u",
        "c->CDR",
        "ZL_ADC12_Common",
        "RDATA_SLV",
        "RDATA_MST",
    ] {
        assert!(
            src.contains(want),
            "`{chip}` 的 dual 实现应包含 `{want}`（DUAL=0b00110 / 读 CDR 的主从半字）"
        );
    }
    // 头文件里也必须有契约声明（cgen/用户 C 才能调用）
    let hdr = std::fs::read_to_string(
        workspace_root().join(format!("packages/chip/st/{chip}/drivers.h")),
    )
    .expect("读 drivers.h");
    assert!(
        hdr.contains("uint32_t zl_adc_read_dual("),
        "`{chip}` 的 drivers.h 应声明 zl_adc_read_dual"
    );
}

#[test]
fn g4_dual_adc_driver_compiles_and_exposes_the_contract() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    check_chip("stm32g431cbt6", "g431");
    check_chip("stm32g474ret6", "g474");
}

/// 逐芯片核对"关键事实"用的源码 token（不同芯片的寄存器/字段名不同）。
fn chip_tokens(chip: &str) -> &'static [&'static str] {
    match chip {
        // G4（RM0440）：公共寄存器 ADC12_Common，CDR 字段 RDATA_SLV/RDATA_MST
        "stm32g431cbt6" | "stm32g474ret6" => &[
            "0x06u",
            "c->CDR",
            "ZL_ADC12_Common",
            "RDATA_SLV",
            "RDATA_MST",
        ],
        // H7（RM0433）：同一套字段名（ADC12_Common / RDATA_SLV / RDATA_MST），DUAL 编码相同
        "stm32h743vit6" => &[
            "0x06u",
            "c->CDR",
            "ZL_ADC12_Common",
            "RDATA_SLV",
            "RDATA_MST",
        ],
        // F4（RM0090）：公共寄存器 ADC_Common，CDR 字段 DATA2（slave 上半字）/DATA1（master 下半字）
        "stm32f407vgt6" => &["0x06u", "c->CDR", "ZL_ADC_Common", "DATA2", "DATA1"],
        other => panic!("没有为 `{other}` 配置事实 token"),
    }
}

/// **每个实现了 dual 的芯片**都必须：真 `registers.c` 编得过 + 导出契约符号 +
/// 关键事实（DUAL=0b00110 / 读公共 CDR 的主从半字 / 正确公共寄存器）真的在实现里。
/// 这是"符号在但实现是空壳/写错寄存器"的反假实现检查；`0x06u` 是精确编码 ⇒
/// **反空转**：把 DUAL 编码改坏（例如 0x06→0x07）这里必红。
#[test]
fn h7_and_f4_dual_adc_drivers_compile_and_expose_the_contract() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    for chip in ["stm32h743vit6", "stm32f407vgt6"] {
        let dir = build_dir(chip);
        let obj = dir.join("registers.o");
        let log = compile_registers(chip, &obj);
        assert!(
            log.is_empty() || !log.contains("error:"),
            "`{chip}` 的 registers.c 应当编得过（真源码）：\n{log}"
        );
        let syms = symbols(&obj);
        assert!(
            syms.contains("_zl_adc_read_dual") || syms.contains(" zl_adc_read_dual"),
            "`{chip}` 应导出 `zl_adc_read_dual`（双 ADC 契约符号）：\n{syms}"
        );
        let src = workspace_root().join(format!("packages/chip/st/{chip}/registers.c"));
        let src = std::fs::read_to_string(&src).expect("读 registers.c");
        for want in chip_tokens(chip) {
            assert!(
                src.contains(want),
                "`{chip}` 的 dual 实现应包含 `{want}`（DUAL=0b00110 / 读公共 CDR 的主从半字）"
            );
        }
        // 精确编码：DUAL[4:0] = 0b00110 ⇒ `(c->CCR & ~0x1Fu) | 0x06u`（改坏编码必红）
        assert!(
            src.contains("(c->CCR & ~0x1Fu) | 0x06u"),
            "`{chip}` 的 DUAL 编码必须精确等于 0b00110（`0x06u`）：`(c->CCR & ~0x1Fu) | 0x06u`"
        );
        let hdr = std::fs::read_to_string(
            workspace_root().join(format!("packages/chip/st/{chip}/drivers.h")),
        )
        .expect("读 drivers.h");
        assert!(
            hdr.contains("uint32_t zl_adc_read_dual("),
            "`{chip}` 的 drivers.h 应声明 zl_adc_read_dual"
        );
    }
}

/// **单 ADC 硬件 / 未实现 dual 的芯片点名**：F401、F411、G070 **只有 ADC1**
/// （vendor SVD/pinout 里没有 ADC2/3；G070 见 DS12766 p.67），硬件上不存在 dual 同步 ⇒
/// 不允许导出 `zl_adc_read_dual`（防止"假实现"），并必须在 `registers.c` 里点名。
#[test]
fn single_adc_chips_do_not_fake_a_dual_contract() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    for (chip, tag) in [
        ("stm32f401ccu6", "f401"),
        ("stm32f411ceu6", "f411"),
        ("stm32g070rbt6", "g070"),
    ] {
        let dir = build_dir(tag);
        let obj = dir.join("registers.o");
        let log = compile_registers(chip, &obj);
        assert!(
            log.is_empty() || !log.contains("error:"),
            "`{chip}` 的 registers.c 应当编得过：\n{log}"
        );
        let syms = symbols(&obj);
        assert!(
            !syms.contains("zl_adc_read_dual"),
            "`{chip}` 是单 ADC 硬件，不应导出 zl_adc_read_dual（不许假实现）:\n{syms}"
        );
        let src = std::fs::read_to_string(
            workspace_root().join(format!("packages/chip/st/{chip}/registers.c")),
        )
        .expect("读 registers.c");
        assert!(
            src.contains("只有 ADC1") && src.contains("ZL_ADC_SIMULTANEOUS"),
            "`{chip}` 应在 registers.c 里点名「只有 ADC1 / 无多 ADC」并守卫 ZL_ADC_SIMULTANEOUS"
        );
    }
}

/// **未实现的多 ADC 语义仍要点名**：`-DZL_ADC_SIMULTANEOUS=1`（"多个独立 ADC 各自连续采样"）
/// 在已实现 dual 的芯片上也**必须 `E8002` 编译失败**（dual 契约 != 板级多 ADC 独立采样）。
#[test]
fn simultaneous_macro_still_fails_on_dual_capable_chips() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let root = workspace_root();
    for (chip, tag) in [
        ("stm32g431cbt6", "g431-sim"),
        ("stm32h743vit6", "h743-sim"),
        ("stm32f407vgt6", "f407-sim"),
    ] {
        let pkg = root.join("packages/chip/st").join(chip);
        let out = build_dir(tag).join("registers.o");
        let st = Command::new("cc")
            .args([
                "-c",
                "-std=c11",
                "-O1",
                "-DZL_ADC_SIMULTANEOUS=1",
                "-I",
                pkg.to_str().unwrap(),
                "-I",
                root.join("crates/zl-rt/runtime").to_str().unwrap(),
                pkg.join("registers.c").to_str().unwrap(),
                "-o",
                out.to_str().unwrap(),
            ])
            .output()
            .expect("运行 cc");
        assert!(
            !st.status.success(),
            "`{chip}` 带 `-DZL_ADC_SIMULTANEOUS=1` 必须编译失败（E8002 点名，不许假装支持）"
        );
        let log = format!(
            "{}{}",
            String::from_utf8_lossy(&st.stdout),
            String::from_utf8_lossy(&st.stderr)
        );
        assert!(
            log.contains("E8002") && log.contains("未做"),
            "`{chip}` 的诊断应含 E8002 + 未做 ✗：\n{log}"
        );
    }
}
