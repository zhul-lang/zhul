//! **ESP32-C3 的 PWM（LEDC）驱动**：位号对得上 SVD、分频算得对、链路真的编进去了。
//!
//! RISC-V 侧本仓库**没有解释器**（`zl-arm::sim` 只跑 Thumb），所以"真机档跑一遍"在这台
//! 机器上做不到。能做的、也确实做了的是四件真跑/真编译的事（与 `riscv_uart.rs` 同一形状）：
//!
//! 1. **位号 = 厂商 SVD**：`ledc_fields.rs` 逐条比对（单独一个测试文件，因为它要解析 SVD）。
//! 2. **分频换算是纯函数、在宿主上真跑**：`zl_c3_ledc_clk_div()` 与
//!    `zl_c3_ledc_timer_conf_value()` 都在 `drivers.h` 里（不碰寄存器），测试把它编成
//!    宿主可执行文件跑起来，与**Rust 侧独立算出**的期望值逐条比对。
//! 3. **`--emit-c` 断言链路上每一环都在**：生成的 C 必须调用 `zl_pwm_init_pin` /
//!    `zl_pwm_write_pin` 并安装 `zl_pwm_set` 钩子。
//! 4. **真机档端到端**：五种产物 + `app.espimage.bin` + `e_machine = 243` +
//!    **未定义符号 0 个** + 驱动符号真的在产物里。
//!
//! **未验证**：硅上行为（没有 ESP32-C3 开发板）；APB 时钟频率只是"复位默认档"的假设
//! （本包不实现 CPU/APB 时钟树，缺 TRM 的 SYSTEM/RTC_CNTL 章节）。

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

/// 在宿主上跑芯片包的纯函数（每个测试一个目录：并发跑测试时共用目录会互相覆盖）。
fn host_eval(tag: &str, exprs: &[String]) -> Vec<u32> {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/ledc-math-{tag}"));
    std::fs::create_dir_all(&dir).expect("建目录");
    let header = root.join("packages/chip/espressif/esp32c3/drivers.h");
    let mut code = String::from("#include <stdio.h>\n");
    code.push_str(&format!("#include \"{}\"\n", header.display()));
    code.push_str("int main(void) {\n");
    for e in exprs {
        code.push_str(&format!("  printf(\"%u\\n\", (unsigned)({e}));\n"));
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
    assert!(ok, "纯函数夹具应能编成宿主可执行文件：{log}");
    let (ok, out) = sh(&mut Command::new(&exe));
    assert!(ok, "夹具应能跑：{out}");
    out.lines()
        .filter_map(|l| l.trim().parse::<u32>().ok())
        .collect()
}

/// **独立真值**：按厂商那条 `ledc_calculate_divisor()` 用 128 位整数算（Rust 侧不复用 C 的
/// 32 位简化实现 —— 那样只能证明"两次都算错得一样"）。
///
/// 厂商式子：`((src << 8) + (freq * (1<<res)) / 2) / (freq * (1<<res))`。
/// 我们驱动里的 32 位形式是 `((src >> res) << 8 + freq/2) / freq`，两者在下面这些用例上
/// 应当**相等或至多差 1**（差 1 来自"半个量化档"的舍入项简化）—— 断言按这个口径写。
fn expect_div(src: u32, freq: u32, res: u32) -> u64 {
    let src = src as u128;
    let freq = freq as u128;
    let precision = 1u128 << res;
    (((src << 8) + (freq * precision) / 2) / (freq * precision)) as u64
}

#[test]
fn ledc_clock_divider_runs_on_the_host_and_matches_the_vendor_formula() {
    // 覆盖 PWM 常用档：1 Hz…40 kHz，分辨率 8/10/12 位
    let cases: &[(u32, u32)] = &[
        (40_000_000, 1_000),
        (40_000_000, 100),
        (40_000_000, 50),
        (40_000_000, 2_000),
        (40_000_000, 5_000),
        (40_000_000, 20_000),
    ];
    let res = 10u32;
    let exprs: Vec<String> = cases
        .iter()
        .map(|(src, f)| format!("zl_c3_ledc_clk_div({src}u, {f}u, {res}u)"))
        .collect();
    let got = host_eval("div", &exprs);
    assert_eq!(got.len(), cases.len(), "每一条都要有输出：{got:?}");
    for ((src, f), g) in cases.iter().zip(got.iter()) {
        let want = expect_div(*src, *f, res);
        assert_eq!(
            *g as u64, want,
            "LEDC 分频：src={src} freq={f} res={res} → 厂商 {want}，我们 {g}"
        );
        // 分频必须 > 255（否则 LEDC 的分频无效，驱动会点名停机）
        assert!(*g > 255, "这些用例都应在有效范围内：{g}");
    }
    // 退化输入：频率 0 / 分辨率越界 → 0（调用方据此停机，不静默给一个假除数）
    let z = host_eval(
        "div-zero",
        &[
            "zl_c3_ledc_clk_div(40000000u, 0u, 10u)".to_string(),
            "zl_c3_ledc_clk_div(40000000u, 1000u, 0u)".to_string(),
            "zl_c3_ledc_clk_div(40000000u, 1000u, 15u)".to_string(),
        ],
    );
    assert_eq!(z, vec![0, 0, 0], "频率为 0 / 分辨率非法时应给 0");
    // 太高的频率要能被判到"无效区"（esp-idf: `LEDC_IS_DIV_INVALID(div) = div <= 255 || …`）
    // 40 kHz 在 10 位档下分频只有 250 ⇒ 驱动必须点名停机（这里只核算式给出的值）。
    let hi = host_eval(
        "div-high",
        &[
            "zl_c3_ledc_clk_div(40000000u, 40000u, 10u)".to_string(),
            "zl_c3_ledc_clk_div(40000000u, 20000u, 10u)".to_string(),
        ],
    );
    assert_eq!(hi[0], 250, "40 kHz/10 位 的分频应是 250（落在无效区）");
    assert!(hi[1] > 255, "20 kHz/10 位 的分频应在有效区：{}", hi[1]);
}

/// 定时器配置寄存器的**位布局**：`DUTY_RES [3:0] | CLK_DIV [21:4] | PARA_UP [25]`。
#[test]
fn ledc_timer_conf_register_lays_out_the_fields_the_svd_declares() {
    let cases = [
        (40_000_000u32, 1_000u32, 10u32),
        (40_000_000, 5_000, 10),
        (40_000_000, 1_000, 12),
    ];
    let exprs: Vec<String> = cases
        .iter()
        .map(|(src, f, res)| format!("zl_c3_ledc_timer_conf_value({src}u, {f}u, {res}u)"))
        .collect();
    let got = host_eval("conf", &exprs);
    assert_eq!(got.len(), cases.len());
    for ((src, f, res), g) in cases.iter().zip(got.iter()) {
        let div = (*g >> 4) & 0x3FFFF;
        let want_div = expect_div(*src, *f, *res);
        assert_eq!(
            div as u64, want_div,
            "TIMER_CONF 的 CLK_DIV 字段：期望 {want_div}，实际 {div}（整寄存器 {g:#x}）"
        );
        assert_eq!(*g & 0xF, *res, "DUTY_RES 应在 [3:0]：{g:#x}");
        assert_eq!(
            (*g >> 25) & 1,
            1,
            "PARA_UP（[25]）应写 1 让配置生效：{g:#x}"
        );
        // 不许碰到别的字段（PAUSE/RST/TICK_SEL 都是 0 = 不暂停、不复位、用慢速时钟）
        assert_eq!((*g >> 22) & 0x7, 0, "PAUSE/RST/TICK_SEL 应为 0：{g:#x}");
    }
}

/// `--emit-c`：生成的 C 里 PWM 链路的每一环都在（这是"板级/芯片包真的被接上"的证据）。
#[test]
fn pwm_codegen_calls_the_chip_driver_hooks() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/ledc-emitc");
    // **X1**：cwd 是本测试自己的构建目录（同文件的另一个测试也建 `examples/pwm-c3`，
    // 以前两者共用 `target/zl-build/rv32imc-release-pwm-c3-main`）。
    let e2e = common::e2e_dir("ledc-emitc");
    std::fs::create_dir_all(&dir).expect("建目录");
    let out_c = dir.join("main.c");
    let (ok, log) = sh(Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--release",
            "--target",
            "zhul/rv32imc",
            "--cc",
            &cc,
            "--emit-c",
            out_c.to_str().expect("路径"),
            "examples/pwm-c3/main.zl",
        ])
        .current_dir(&e2e));
    assert!(ok, "PWM 示例应能构建：{log}");
    let src = std::fs::read_to_string(&out_c).expect("读生成的 main.c");
    for want in [
        "zl_pwm_init_pin",  // 启动时按声明配定时器/引脚
        "zl_pwm_write_pin", // 占空比落到 LEDC 的 CHn_DUTY
        "zl_pwm_hook",      // 生成侧的分派钩子
        "{ 0u, 2u,",        // 引脚描述符：端口 A(0)、位 2（IO2）
    ] {
        assert!(src.contains(want), "生成的 C 里缺少 `{want}`：\n{src}");
    }
    // 极性与种类：PWM 引脚必须带 ZL_KIND_PWM(4) 标志，且不该被当成 GPIO 输出
    let kind_line = src
        .lines()
        .find(|l| l.contains("/* pwm（Pwm） */"))
        .unwrap_or_else(|| panic!("应有 PWM 引脚种类行：{src}"));
    assert!(
        kind_line.trim_start().starts_with("4u") || kind_line.trim_start().starts_with("12u"),
        "PWM 引脚的种类标志应含 ZL_KIND_PWM(4)：{kind_line}"
    );
}

/// 端到端：PWM 程序在 ESP32-C3 上**能编、能链、能出产物**，且不留未定义符号。
#[test]
fn pwm_program_links_end_to_end_on_the_esp32c3() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    // **X1**：自己的构建目录（见 `tests/common/mod.rs`）。
    let e2e = common::e2e_dir("ledc-pwm-end-to-end");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "zhul/rv32imc",
            "--cc",
            &cc,
            "examples/pwm-c3/main.zl",
        ])
        .current_dir(&e2e)
        .output()
        .expect("运行 zl build");
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "PWM 示例应能构建：\n{log}");
    let dir = e2e.join("target/zl-build/rv32imc-release-pwm-c3-main");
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
    let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    assert_eq!(
        u16::from_le_bytes([elf[18], elf[19]]),
        243,
        "e_machine 应为 RISC-V(243)"
    );
    let o = zl_link::parse_elf(&elf).expect("解析 ELF");
    assert!(
        o.undefined.is_empty(),
        "PWM 产物还有未定义符号：{:?}",
        o.undefined
    );
    for want in ["zl_pwm_init_pin", "zl_pwm_write_pin", "zl_chip_tick_init"] {
        assert!(
            o.symbols.contains_key(want),
            "产物里缺少 `{want}`（LEDC 驱动没被链进来）：现有 {} 个符号",
            o.symbols.len()
        );
    }
}

/// 没有声明 `Pwm` 能力、也不是 GPIO0..21 的脚：**点名停机**（而不是写别的寄存器）。
///
/// 这条只做静态检查（真机档跑不了），但它钉住的是"驱动里那条 panic 真的在"。
#[test]
fn pwm_driver_refuses_unknown_pins_by_name() {
    let root = workspace_root();
    let src = std::fs::read_to_string(root.join("packages/chip/espressif/esp32c3/registers.c"))
        .expect("读芯片包 registers.c");
    assert!(
        src.contains("ESP32-C3 PWM：该引脚不在引脚表里"),
        "未知引脚必须点名停机"
    );
    assert!(
        src.contains("不符合") || src.contains("超出 LEDC"),
        "超出 LEDC 频率范围必须点名停机"
    );
    // 运行期改频率也必须点名（LEDC 定时器由通道共享）
    assert!(
        src.contains("不支持运行期改频率"),
        "运行期改频率必须点名停机"
    );
    // 引脚描述符与 GPU 矩阵的对应关系写在注释里（可追溯）
    let header = std::fs::read_to_string(root.join("packages/chip/espressif/esp32c3/drivers.h"))
        .expect("读 drivers.h");
    assert!(
        header.contains("LEDC_LS_SIG_OUT0_IDX"),
        "信号索引来源应写明"
    );
    let _ = Path::new("x");
}
