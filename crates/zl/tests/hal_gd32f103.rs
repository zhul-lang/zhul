//! GD32F103C8T6（Cortex-M3）芯片包 / 板级包 / 示例的**无硬件断言**。
//!
//! 为什么要有这一条：这颗芯片的 Cortex-M3 与 STM32F103 **同代**（寄存器布局与位号大面积相同），
//! 最容易犯的错正是"照抄 ST 的序列"—— 而 GD 有两处**真不一样**，抄错就是
//! 「编得过、上板时钟/串口一起偏」：
//!   ① PLL 倍频是 **5 位**（`PLLMF[3:0]` @21:18 + `PLLMF[4]` @**bit27**，可到 ×32），
//!      108 MHz = **HXTAL/2 × 27**（PREDV0=/2），ST 的 `(mul-2)<<18` 只对 ×2…×16 成立；
//!   ② `USART_BAUD` **在 UEN=1 时不许写**（GD UM §16.4.3 p.465）⇒ 改波特率要先清 UEN。
//!
//! 五条断言（各一个 `#[test]`，全部可在开发机上重复跑）：
//!
//! 1. `fake_peripherals_...`：把芯片包的 `registers.c`（**真源码，一行未改**）编进宿主夹具
//!    `tests/fixtures/hal_gd32f103_fake.c`——后者的 `ZL_HW_R/ZL_HW_W` 把每一次寄存器访问接到
//!    「假寄存器文件 + 设备模型」（RCU 自答 HXTALSTB/PLLSTB、CFG0 的 SCSS 镜像 SCS、
//!    USART 的 TBE/TC/RBNE 可注入）。夹具按**两个变体**各编一次、各跑一次：
//!    **8MHz**（板级 `[clock]` 的真实配置）**103 条** PASS、**108MHz**（PLL 档）**106 条** PASS，
//!    `fail=0` / `unmapped=0`。
//! 2. `pure_conversions_...`：`drivers.h` 的两个纯换算（波特率分频、PLL 5 位编码）在宿主上
//!    真跑，与 Rust 侧**独立算出的真值**逐条比对（不复用 C 的式子，避免"两次都错得一样"）。
//! 3. `registers_c_...`：`registers.c` 用 `clang --target=thumbv7m-none-eabi -mcpu=cortex-m3`
//!    编得过、`llvm-nm -u` 只有运行时该给的符号（本包**没有**接管节拍/临界区/复位，
//!    所以 `zl_panic` 与 `zl_chip_*` 都不该出现多个）。
//! 4. `firmware_...`：`examples/blink-gd32f103c8t6` 端到端 **五种产物**（elf/bin/hex/map/sym）、
//!    `e_machine = 40`（ARM）、向量表首字 = SP = `ram_origin+ram_len`、第二字 = 入口、
//!    **`llvm-nm -u` 输出 0 行**、`zl_clock_init` 不是空壳、生成的 C 里 GPIO/USART 的钩子都在。
//! 5. `board_package_...`：板级 `[clock]`（8 MHz→8 MHz）与 `src/lib.zl` 的常量一致、
//!    芯片包的 `[pin.*]` 里 PA5/PA9 的能力与本示例用法一致。
//!
//! **未验证**：真板（本机没有 GD32F103 板、`st-info --probe` = `Found 0 stlink programmers`）——
//! 断言只证明**寄存器序列/换算/错误路径/链接**是对的，不证明"接上板子就能跑"。

use std::path::PathBuf;
use std::process::Command;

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
    workspace_root().join("packages/chip/gigadevice/gd32f103c8t6")
}

fn board_dir() -> PathBuf {
    workspace_root().join("packages/board/gigadevice/gd32f103c8t6_core")
}

fn example_dir() -> PathBuf {
    workspace_root().join("examples/blink-gd32f103c8t6")
}

fn fixture() -> PathBuf {
    workspace_root().join("crates/zl/tests/fixtures/hal_gd32f103_fake.c")
}

fn runtime_dir() -> PathBuf {
    workspace_root().join("crates/zl-rt/runtime")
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

/// 宿主 C 编译器（三个候选都试；都没有就跳过并打印原因 —— 不假装通过）。
fn host_cc() -> Option<String> {
    for cand in ["cc", "clang", "/usr/bin/clang"] {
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

/// 带 thumbv7m 后端的 clang（Apple clang 与 Homebrew LLVM 都行；都没有就跳过）。
fn thumb_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang",
        "clang",
        "/usr/bin/clang",
        "cc",
    ] {
        let ok = Command::new(cand)
            .args([
                "--target=thumbv7m-none-eabi",
                "-mcpu=cortex-m3",
                "-x",
                "c",
                "-c",
                "-",
                "-o",
                "/dev/null",
            ])
            .stdin(std::process::Stdio::piped())
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

/// `llvm-nm`（Homebrew LLVM 有；系统 clang 没有 —— 退回 `llvm-nm`/`nm` 字样都试一遍）。
fn llvm_nm() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/llvm-nm",
        "llvm-nm",
        "nm",
        "/usr/bin/nm",
    ] {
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

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/hal-gd32f103-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

// ── ① 假外设：真 HAL 源码在宿主上真跑，逐字节断言（两个时钟变体）────────────────

#[test]
fn fake_peripherals_prove_the_hal_byte_for_byte() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let dir = fresh("fake");
    // (标签, hse, sysclk, 期望 PASS 数)：108MHz = 板级 `[clock]` 的真实配置
    // （PREDV0=/2 × 27，见 `zl.toml` 的 `pll_input_div = 2`）；
    // 8MHz = HXTAL 直连那一档（同一份代码、另一组时钟寄存器期望值）。
    let variants = [
        ("8m", 8_000_000u32, 8_000_000u32, 103u32),
        ("108m", 8_000_000u32, 108_000_000u32, 106u32),
    ];
    for (tag, hse, sysclk, want_pass) in variants {
        let exe = dir.join(format!("fake_{tag}"));
        let (ok, log) = sh(Command::new(&cc).args([
            "-std=gnu11",
            "-Wall",
            "-Wextra",
            "-O1",
            "-I",
            chip_dir().to_str().unwrap(),
            "-I",
            runtime_dir().to_str().unwrap(),
            &format!("-DZL_CLOCK_HSE_HZ={hse}u"),
            &format!("-DZL_CLOCK_SYSCLK_HZ={sysclk}u"),
            fixture().to_str().unwrap(),
            "-o",
            exe.to_str().unwrap(),
        ]));
        assert!(ok, "[{tag}] 假外设夹具应能编过（真 registers.c）：\n{log}");

        let (ok, out) = sh(&mut Command::new(&exe));
        println!("── 变体 {tag}（HSE {hse} → SYSCLK {sysclk}）──\n{out}");
        assert!(ok, "[{tag}] 假外设夹具的断言有失败：\n{out}");

        let summary = out
            .lines()
            .find(|l| l.starts_with("SUMMARY "))
            .unwrap_or_else(|| panic!("[{tag}] 夹具没有打印 SUMMARY：{out}"));
        let field = |key: &str| -> u32 {
            summary
                .split_whitespace()
                .find_map(|kv| kv.strip_prefix(key))
                .and_then(|v| v.parse().ok())
                .unwrap_or_else(|| panic!("[{tag}] SUMMARY 缺字段 {key}：{summary}"))
        };
        let pass = field("pass=");
        let fail = field("fail=");
        let unmapped = field("unmapped=");
        assert_eq!(fail, 0, "[{tag}] 有 FAIL 断言：\n{out}");
        assert_eq!(
            unmapped, 0,
            "[{tag}] 有 {unmapped} 次未映射的寄存器访问（夹具漏了一块外设）：\n{out}"
        );
        assert_eq!(
            pass, want_pass,
            "[{tag}] PASS 数 {pass} != 期望 {want_pass}（断言被删/被跳过时这里会红）：\n{out}"
        );
    }
}

// ── ② 纯换算：与 Rust 独立真值逐条比对 ──────────────────────────────────────

/// Rust 侧**独立**算出的波特率分频（浮点四舍五入 + 自己的可表示性判定），
/// 与 C 的整数式 `(pclk + baud/2)/baud` 不是同一段代码。
fn baud_truth(pclk: u32, baud: u32) -> u32 {
    if pclk == 0 || baud == 0 {
        return 0;
    }
    let div = (pclk as f64 / baud as f64).round();
    // USARTDIV ≥ 1（16 倍过采样下最高 PCLK/16）且要装进 16 位
    if div < 16.0 || div > 65535.0 {
        return 0;
    }
    div as u32
}

/// Rust 侧**独立**算出的 PLL 配置（半整数比 ⇒ PREDV0=/2）。
fn pll_truth(hse: u32, sysclk: u32) -> Option<(u8, u8)> {
    if hse == 0 || sysclk == 0 {
        return None;
    }
    if sysclk % hse == 0 {
        let mul = sysclk / hse;
        if (2..=32).contains(&mul) {
            return Some((0, mul as u8));
        }
        return None;
    }
    if (sysclk as u64 * 2) % hse as u64 == 0 {
        let mul = (sysclk as u64 * 2 / hse as u64) as u32;
        if (2..=32).contains(&mul) && mul % 2 == 1 {
            return Some((1, mul as u8));
        }
    }
    None
}

/// 5 位 PLLMF 编码（UM §5.3.2 p.90-91 的表）：编码 0..14 = ×2..×16、15 = ×16、
/// 16..31 = ×17..×32；低 4 位在 21:18、高 1 位在 bit27。
fn pllmf_bits_truth(mul: u32) -> Option<u32> {
    if !(2..=32).contains(&mul) {
        return None;
    }
    let code = if mul <= 16 { mul - 2 } else { mul - 1 };
    Some(((code & 0xF) << 18) | ((code >> 4) << 27))
}

#[test]
fn pure_conversions_match_independent_truth() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let dir = fresh("convert");
    let src = dir.join("conv.c");
    let caselist = [
        (8_000_000u32, 115_200u32),
        (8_000_000, 9_600),
        (8_000_000, 4_800),
        (8_000_000, 460_800),
        (8_000_000, 500_000),
        (8_000_000, 921_600),
        (8_000_000, 1_000_000),
        (8_000_000, 0),
        (4_000_000, 115_200),
        (54_000_000, 115_200),
        (72_000_000, 115_200),
        (108_000_000, 115_200),
        (108_000_000, 3_000_000),
        (0, 9_600),
    ];
    let pll_cases = [
        (8_000_000u32, 108_000_000u32),
        (8_000_000, 96_000_000),
        (8_000_000, 72_000_000),
        (8_000_000, 104_000_000),
        (8_000_000, 8_000_000),
        (8_000_000, 4_000_000),
        (8_000_000, 264_000_000),
        (12_000_000, 108_000_000),
        (16_000_000, 108_000_000),
        (0, 72_000_000),
    ];
    let mut code = String::from(
        "#include <stdio.h>\n#include <stdint.h>\n\
         #define ZL_HW_R(a) (*(volatile uint32_t *)(a))\n\
         #define ZL_HW_W(a, v) (*(volatile uint32_t *)(a) = (uint32_t)(v))\n\
         void zl_panic(const char *m) { (void)m; }\n\
         #include \"registers.c\"\n\
         int main(void) {\n",
    );
    for (pclk, baud) in caselist {
        code.push_str(&format!(
            "  printf(\"B {pclk} {baud} %u\\n\", (unsigned)zl_gd32_usart_baud({pclk}u, {baud}u));\n"
        ));
    }
    for (hse, sysclk) in pll_cases {
        code.push_str(&format!(
            "  {{ uint8_t pd = 0xAA, mul = 0xAA; \
             unsigned ok = (unsigned)zl_gd32_pll_cfg({hse}u, {sysclk}u, &pd, &mul); \
             printf(\"P {hse} {sysclk} %u %u %u\\n\", ok, (unsigned)pd, (unsigned)mul); }}\n"
        ));
    }
    for mul in 2u32..=32 {
        code.push_str(&format!(
            "  {{ uint32_t bits = 0xDEADBEEF; \
             unsigned ok = (unsigned)zl_gd32_pllmf_bits({mul}u, &bits); \
             printf(\"M {mul} %u 0x%08X\\n\", ok, (unsigned)bits); }}\n"
        ));
    }
    code.push_str("  return 0;\n}\n");
    std::fs::write(&src, &code).expect("写临时 C");

    let exe = dir.join("conv");
    let (ok, log) = sh(Command::new(&cc).args([
        "-std=gnu11",
        "-O1",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        runtime_dir().to_str().unwrap(),
        src.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]));
    assert!(ok, "换算夹具应能编过：\n{log}");
    let (ok, out) = sh(&mut Command::new(&exe));
    assert!(ok, "换算夹具运行失败：\n{out}");

    let mut checked = 0u32;
    for line in out.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        match f.first().copied() {
            Some("B") => {
                let pclk: u32 = f[1].parse().unwrap();
                let baud: u32 = f[2].parse().unwrap();
                let got: u32 = f[3].parse().unwrap();
                let want = baud_truth(pclk, baud);
                assert_eq!(
                    got, want,
                    "波特率分频：C 给 {got}，Rust 独立真值 {want}（pclk={pclk}, baud={baud}）"
                );
                checked += 1;
            }
            Some("P") => {
                let hse: u32 = f[1].parse().unwrap();
                let sysclk: u32 = f[2].parse().unwrap();
                let ok_c: u32 = f[3].parse().unwrap();
                let pd: u32 = f[4].parse().unwrap();
                let mul: u32 = f[5].parse().unwrap();
                match pll_truth(hse, sysclk) {
                    None => assert_eq!(
                        ok_c, 0,
                        "Rust 认为 ({hse}→{sysclk}) 不可表示，C 却给了 pd={pd} mul={mul}"
                    ),
                    Some((wpd, wmul)) => {
                        assert_eq!(
                            (ok_c, pd, mul),
                            (1, wpd as u32, wmul as u32),
                            "PLL 配置：C 给 ({ok_c},{pd},{mul})，Rust 独立真值 ({wpd},{wmul})"
                        );
                    }
                }
                checked += 1;
            }
            Some("M") => {
                let mul: u32 = f[1].parse().unwrap();
                let ok_c: u32 = f[2].parse().unwrap();
                let bits: u32 = u32::from_str_radix(f[3].trim_start_matches("0x"), 16).unwrap();
                let want = pllmf_bits_truth(mul);
                match want {
                    None => assert_eq!(ok_c, 0, "×{mul} 应不可表示"),
                    Some(w) => {
                        assert_eq!(
                            (ok_c, bits),
                            (1, w),
                            "PLLMF 编码 ×{mul}：C 给 0x{bits:08X}，Rust 独立真值 0x{w:08X}"
                        );
                    }
                }
                checked += 1;
            }
            _ => {}
        }
    }
    assert_eq!(
        checked,
        (caselist.len() + pll_cases.len() + 31) as u32,
        "逐条比对的条数不对（有输出行没被解析）：\n{out}"
    );
    // 顺手钉住两条最关键的数值（万一 Rust 与 C 一起被改错，这两条会红）
    assert_eq!(
        baud_truth(8_000_000, 115_200),
        69,
        "8MHz/115200 必须是 0x45"
    );
    assert_eq!(
        pll_truth(8_000_000, 108_000_000),
        Some((1, 27)),
        "108MHz 必须是 PREDV0=/2 + ×27（官方 system_clock_108m_hxtal）"
    );
    println!("纯换算：{checked} 条与 Rust 独立真值逐条相等");
}

// ── ③ registers.c 能编到 thumbv7m，未定义符号只有运行时该给的 ────────────────

#[test]
fn registers_c_compiles_for_thumbv7m() {
    let Some(cc) = thumb_clang() else {
        eprintln!("跳过：本机没有带 thumbv7m 后端的 clang");
        return;
    };
    let dir = fresh("obj");
    let obj = dir.join("registers.o");
    let (ok, log) = sh(Command::new(&cc).args([
        "--target=thumbv7m-none-eabi",
        "-mcpu=cortex-m3",
        "-std=gnu11",
        "-Wall",
        "-Wextra",
        "-O2",
        "-ffunction-sections",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        runtime_dir().to_str().unwrap(),
        "-DZL_CLOCK_HSE_HZ=8000000u",
        "-DZL_CLOCK_SYSCLK_HZ=8000000u",
        "-c",
        chip_dir().join("registers.c").to_str().unwrap(),
        "-o",
        obj.to_str().unwrap(),
    ]));
    assert!(ok, "`registers.c` 应能编到 thumbv7m-none-eabi：\n{log}");

    // 未定义符号：本包**没有**接管节拍/临界区/复位 ⇒ 只该有运行时提供的 `zl_panic` 一族。
    let Some(nm_tool) = llvm_nm() else {
        eprintln!("跳过符号检查：本机没有 llvm-nm/nm");
        return;
    };
    let (ok, undef) = sh(Command::new(&nm_tool).args(["-u", obj.to_str().unwrap()]));
    assert!(ok, "`{nm_tool} -u` 失败：\n{undef}");
    let names: Vec<String> = undef
        .lines()
        .filter_map(|l| l.split_whitespace().last().map(|s| s.to_string()))
        .collect();
    let allowed = ["zl_panic"];
    for n in &names {
        assert!(
            allowed.contains(&n.as_str()),
            "`registers.c` 有不该出现的未定义符号 `{n}`（本包不接管节拍/临界区/复位，\
             这些由运行时的 Arm 默认实现提供）：{names:?}"
        );
    }
    // 关键符号必须真的定义出来（不是被优化掉/改名的空壳）
    let (ok, syms) = sh(Command::new(&nm_tool).arg(obj.to_str().unwrap()));
    assert!(ok, "`{nm_tool}` 失败：\n{syms}");
    for want in [
        "zl_clock_init",
        "zl_gd32_pllmf_bits",
        "zl_gd32_pll_cfg",
        "zl_gd32_usart_baud",
        "zl_gpio_init_pin",
        "zl_gpio_init_pin_od",
        "zl_gpio_init_input_pin",
        "zl_gpio_read_pin",
        "zl_uart_init_pin",
        "zl_uart_set_baud_pin",
        "zl_uart_tx_flush_pin",
    ] {
        assert!(
            syms.lines()
                .any(|l| l.split_whitespace().last() == Some(want)),
            "目标文件里没有 `{want}`（芯片包的钩子少了/改名了）"
        );
    }
    println!("thumbv7m 目标文件：未定义符号 {names:?}（只允许 {allowed:?}）");
}

// ── ④ 示例端到端：五种产物 + 零未定义符号 ──────────────────────────────────

#[test]
fn firmware_builds_five_artifacts_with_zero_undefined_symbols() {
    let Some(clang) = thumb_clang() else {
        eprintln!("跳过：本机没有带 thumbv7m 后端的 clang，真机档产物无法验证");
        return;
    };
    // `zl build` 会写 `examples/blink-gd32f103c8t6/target/`，并行跑会互相踩 → 串行化。
    static BUILD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let dir = fresh("build");
    let elf = dir.join("app.elf");
    let c = dir.join("app.c");
    let (ok, out) = sh(Command::new(zl()).current_dir(example_dir()).args([
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--cc",
        &clang,
        "-o",
        elf.to_str().unwrap(),
        "--emit-c",
        c.to_str().unwrap(),
        "main.zl",
    ]));
    assert!(ok, "真机档构建失败：\n{out}");

    // 五种产物（与 st/stm32f103c8t6 的示例同一套）
    let mut sizes = String::new();
    for (name, min) in [
        ("app.elf", 4096u64),
        ("app.bin", 512),
        ("app.hex", 512),
        ("app.map", 512),
        ("app.sym", 128),
    ] {
        let p = dir.join(name);
        let sz = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        assert!(sz >= min, "{name} 只有 {sz} 字节（产物没落盘或太小）");
        sizes.push_str(&format!("{name}={sz} "));
    }

    let bytes = std::fs::read(&elf).expect("读 app.elf");
    // e_machine：ARM = 40（thumb 也是 40）
    assert_eq!(
        u16::from_le_bytes([bytes[18], bytes[19]]),
        40,
        "产物应是 ARM（e_machine = 40）"
    );
    // 向量表：从 ELF 的 `.isr_vector` 段取（文件开头是 ELF 头，不是向量表）
    let parsed0 = zl_link::parse_elf(&bytes).expect("解析 ELF（找向量表）");
    let isr = parsed0
        .sections
        .iter()
        .find(|s| s.name == ".isr_vector")
        .expect("ELF 里没有 `.isr_vector` 段");
    assert_eq!(
        isr.addr, 0x0800_0000,
        "向量表不在 flash_origin=0x08000000，而在 0x{:08X}",
        isr.addr
    );
    let vo = isr.offset as usize;
    let sp = u32::from_le_bytes([bytes[vo], bytes[vo + 1], bytes[vo + 2], bytes[vo + 3]]);
    let reset = u32::from_le_bytes([bytes[vo + 4], bytes[vo + 5], bytes[vo + 6], bytes[vo + 7]]);
    assert_eq!(
        sp, 0x2000_5000,
        "向量表首字（初始 SP）应为 ram_origin+ram_len = 0x20005000，实际 0x{sp:08X}"
    );
    let entry = zl_link::entry_point(&bytes).expect("ELF 入口");
    assert_eq!(
        entry, reset,
        "e_entry 0x{entry:08X} 与向量表第二字（Reset 0x{reset:08X}）不一致"
    );
    assert!(
        (0x0800_0000..0x0801_0000).contains(&reset),
        "Reset 入口 0x{reset:08X} 不在 Flash 窗口内"
    );
    let parsed = zl_link::parse_elf(&bytes).expect("解析 ELF");
    assert_eq!(
        parsed.symbols.get("_estack").copied(),
        Some(0x2000_5000),
        "`_estack` 不是 ram_origin+ram_len"
    );
    assert!(
        parsed.undefined.is_empty(),
        "产物里有未定义符号：{:?}",
        parsed.undefined
    );
    let clock_size = parsed
        .symbol_sizes
        .get("zl_clock_init")
        .copied()
        .unwrap_or(0);
    assert!(
        clock_size > 32,
        "`zl_clock_init` 只有 {clock_size} 字节 —— 时钟序列是空壳，上板等于没配时钟"
    );

    // `llvm-nm -u` **0 行**（这是任务要求的硬指标）
    if let Some(nm_tool) = llvm_nm() {
        let (ok, undef) = sh(Command::new(&nm_tool).args(["-u", elf.to_str().unwrap()]));
        assert!(ok, "`{nm_tool} -u` 失败：\n{undef}");
        assert_eq!(
            undef.lines().count(),
            0,
            "`{nm_tool} -u` 应输出 0 行，实际：\n{undef}"
        );
    } else {
        eprintln!(
            "跳过 `llvm-nm -u`：本机没有 llvm-nm/nm（`parse_elf` 的 undefined 断言仍然成立）"
        );
    }

    // 生成的 C：GPIO 与 USART 的钩子都必须真的被调用（而不是只声明）
    let generated = std::fs::read_to_string(&c).expect("读生成的 C");
    for want in [
        "zl_gpio_init_pin",
        "zl_gpio_write_pin",
        "zl_uart_init_pin",
        "zl_uart_tx_byte_pin",
        "zl_clock_init",
    ] {
        assert!(
            generated.contains(want),
            "生成的 C 里没有 `{want}` —— 这条链没接上"
        );
    }
    // 波特率表与引脚描述符：按**整行**核对（不是"出现过 115200"这种子串断言）
    assert!(
        generated.contains("  115200u, /* console */"),
        "生成的 C 的 `zl_uart_baud[]` 里没有 `115200u, /* console */` 这一行"
    );
    assert!(
        generated.contains("  { 0u, 5u, 0u }, /* led */"),
        "生成的 C 的 `zl_pins[]` 里没有 PA5 的描述符行（端口 0 / 位 5 / 标志 0，注释 led）"
    );
    assert!(
        generated.contains("  { 0u, 9u, 0u }, /* console */"),
        "生成的 C 的 `zl_pins[]` 里没有 PA9 的描述符行（端口 0 / 位 9 / 标志 0，注释 console）"
    );
    println!("真机档：{sizes}入口 0x{entry:08X}，SP 0x20005000，`zl_clock_init` {clock_size} 字节");
}

// ── ⑤ 板级包与芯片包的事实一致 ─────────────────────────────────────────────

#[test]
fn board_and_chip_packages_agree_on_facts() {
    let toml = std::fs::read_to_string(board_dir().join("zl.toml")).expect("读板级 zl.toml");
    let num = |key: &str| -> u32 {
        toml.lines()
            .find_map(|l| l.trim().strip_prefix(key))
            .map(|v| v.trim_start_matches([' ', '=']).trim().replace('_', ""))
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| panic!("板级 zl.toml 里读不出 `{key}`"))
    };
    let hse = num("hse_hz");
    let sysclk = num("sysclk_hz");
    let prediv = num("pll_input_div");
    assert_eq!(
        hse, 8_000_000,
        "板级 hse_hz 应为 8MHz（GD32F103 的常见晶振）"
    );
    assert_eq!(
        sysclk, 108_000_000,
        "板级 sysclk_hz 应为 108MHz（GD 官方 108MHz 档）"
    );
    // 工具链的 [clock] 模型：PREDV0 之后是**整数倍频**（(8MHz/2)×27）
    assert_eq!(prediv, 2, "108MHz 档要写 pll_input_div = 2（PREDV0=/2）");
    assert_eq!(sysclk % (hse / prediv), 0, "PREDV0 之后必须整除");
    let mul = sysclk / (hse / prediv);
    assert_eq!(mul, 27, "官方 108MHz 档的 PLLMF 是 27");
    assert!(
        (2..=32).contains(&mul),
        "倍频 {mul} 超出 PREDV0=2 时的模型（2..32）"
    );
    // 芯片包的 max_sysclk_hz 是 108MHz（工具链会在 sysclk 超过它时报 E9104）
    let chip = std::fs::read_to_string(chip_dir().join("chip.toml")).expect("读 chip.toml");
    assert!(
        chip.contains("max_sysclk_hz = 108000000"),
        "芯片包的 max_sysclk_hz 应为 108000000（厂商 pack 的 <processor Dclock>）"
    );
    // src/lib.zl 的常量与 [clock] 是同一个事实（防漂移）
    let lib = std::fs::read_to_string(board_dir().join("src/lib.zl")).expect("读板级 lib.zl");
    assert!(
        lib.contains("pub const SYS_CLOCK_HZ: u32 = 108_000_000"),
        "板级 lib.zl 的 SYS_CLOCK_HZ 与 [clock] sysclk_hz 不一致"
    );
    // 示例用到的两个脚必须在芯片包里有对应能力（写错能力比缺它更糟）
    for (pin, cap) in [("pa5", "Gpio.Output"), ("pa9", "Uart")] {
        let seg = chip
            .split(&format!("[pin.{pin}]"))
            .nth(1)
            .unwrap_or_else(|| panic!("chip.toml 里没有 [pin.{pin}]"));
        let caps = seg
            .lines()
            .take_while(|l| !l.trim_start().starts_with('['))
            .find(|l| l.trim_start().starts_with("caps"))
            .unwrap_or_else(|| panic!("[pin.{pin}] 没有 caps"));
        assert!(
            caps.contains(cap),
            "[pin.{pin}] 的 caps 里没有 {cap}：{caps}"
        );
    }
    // 板级包**不 import** 芯片包（否则与应用撞 E9132），但 [dependencies] 要指向它
    assert!(
        !lib.contains("import \"gigadevice/gd32f103c8t6\""),
        "板级包不应 import 芯片包（包图按 import 路径判重，会与应用撞 E9132）"
    );
    assert!(
        toml.contains("\"gigadevice/gd32f103c8t6\" = { path ="),
        "板级 zl.toml 的 [dependencies] 应指向芯片包"
    );
    println!(
        "板级/芯片包一致：HSE {hse} / PREDV0 {prediv} × {mul} → SYSCLK {sysclk}，max_sysclk 108MHz"
    );
}
