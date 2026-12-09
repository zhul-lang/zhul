//! **运行时静态缓冲按芯片 RAM 与引脚数缩放**（① 的端到端回归）。
//!
//! 修前：`zl_rt_bare.c` 的共享静态是写死的 `#define ZL_MAX_PERIPH_BARE 32`
//! ⇒ `uart_buf[32][32]` = 1024 B + GPIO 记账 `4×32×4` = 512 B + 其余 ≈ **1844 B**。
//! 20 KB RAM 的 F103 上只占 9%，但 **2 KB SRAM 的 CH32V003** 上剩不到 200 B：
//! 「只调用驱动包一个函数」的工程被算成 `静态 1847 + 栈上界 321 > 2048` ⇒ 构建期
//! 误报 `E9120`（真实镜像其实能烧）。
//!
//! 修后：`zl build` 按芯片包 `chip.toml` 的 `ram_len` 与 `[pin.*]` 条数、以及本程序
//! 的外设句柄数算出通道数，写成 `zl_chip_budget.h`（`zl_rt::RuntimeBudget` 是唯一规则），
//! 运行时用 `__has_include` 引它。**大 RAM 芯片的默认值不变**（F103 仍是 32 通道）。
//!
//! 三条断言：
//!  1. CH32V003 + 驱动包：能构建（不再 `E9120`）、报告里有缩放说明、RAM 合计 ≤ 2048；
//!  2. 同一个工程里预算头写着 `ZL_GPIO_TRACK_MAX 20` 与 `ZL_CHIP_PIN_COUNT 18`
//!     （20 = max(18 脚, 2 句柄) + 2 的余量）；
//!  3. F103：**一次缩放都不许有**（没有"缩到"那行、静态 RAM 仍在 1800 B 以上、
//!     预算头写 32）—— 大 RAM 芯片的默认值不许缩水。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

/// 带 riscv32 后端的 clang；没有就跳过（打印原因，不伪装成通过）。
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

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// CH32V003 + `bosch/bme280` 驱动包（修前正是这个形状撞 `E9120`）。
///
/// `tag` 让两个测试各用**自己的目录**：`cargo test` 在同一个二进制里并发跑测试，
/// 共用一个夹具目录时一个会删掉另一个正在写的清单（实测红过 —— 与断言无关的偶发）。
fn v003_fixture(tag: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/runtime-budget-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/runtime-budget-v003\"\n\
             version     = \"0.1.0\"\nkind        = \"app\"\n\
             description = \"运行时预算：CH32V003 + 驱动包\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\
             target      = \"zhul/rv32ec\"\n\n[dependencies]\n\
             \"wch/ch32v003f4p6_evt\" = {{ path = \"{}\" }}\n\
             \"bosch/bme280\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/wch/ch32v003f4p6_evt").display(),
            root.join("packages/driver/bosch/bme280").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("src/main.zl"),
        "import \"wch/ch32v003f4p6_evt\" as board\n\
         import \"bosch/bme280\" as bme\n\n\
         periph bus: I2c.Master(speed = Standard) on board.i2c1\n\
         periph led: Gpio.Output on board.led1\n\n\
         state S = {\n  reg: u8[1] = [0xD0u8]\n  id: u8[1] = [0u8]\n  ok: u8 = 0\n}\n\n\
         every 1s {\n\
           state.ok = bme.verify_id(bus, 0x76u8, state.reg, inout state.id)\n\
           led.set(state.ok == 0u8)\n}\n",
    )
    .expect("写夹具源文件");
    dir
}

/// 找构建目录里的预算头（`target/zl-build/<slug>/zl_chip_budget.h`）。
fn budget_header(dir: &Path) -> String {
    let builds = dir.join("target/zl-build");
    let mut found: Option<PathBuf> = None;
    if let Ok(entries) = std::fs::read_dir(&builds) {
        for e in entries.flatten() {
            let p = e.path().join("zl_chip_budget.h");
            if p.is_file() {
                found = Some(p);
            }
        }
    }
    let p =
        found.unwrap_or_else(|| panic!("构建目录里应有 zl_chip_budget.h（{}）", builds.display()));
    std::fs::read_to_string(&p).expect("读预算头")
}

/// 从报告里读回 "RAM 静态 A+栈上界 B=C/RAM" 的 C 与 RAM。
fn ram_total(log: &str) -> Option<(u32, u32)> {
    let m = "RAM 静态 ";
    let start = log.find(m)? + m.len();
    let rest = &log[start..];
    let eq = rest.find('=')?;
    let slash = rest[eq..].find('/')?;
    let total: u32 = rest[eq + 1..eq + slash].trim().parse().ok()?;
    let tail = &rest[eq + slash + 1..];
    let digits: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
    Some((total, digits.parse().ok()?))
}

/// ① CH32V003 + 驱动包不再撞 `E9120`，且 RAM 合计真的进了 2 KB。
#[test]
fn ch32v003_with_a_driver_package_fits_its_2kb() {
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：找不到带 riscv32 后端的 clang");
        return;
    };
    let dir = v003_fixture("v003");
    let (ok, log) = run(
        &dir,
        &[
            "build",
            "--rebuild",
            "--release",
            "--target",
            "zhul/rv32ec",
            "--cc",
            &clang,
            "src/main.zl",
        ],
    );
    assert!(
        ok,
        "CH32V003 + 驱动包应能构建（修前这里报 E9120：静态 1847 + 栈上界 321 > 2048）：\n{log}"
    );
    assert!(!log.contains("E9120"), "不许再报容量不足：\n{log}");
    // 缩放说明必须真的打出来（不是"悄悄变小"）
    assert!(
        log.contains("运行时静态缓冲：按芯片 RAM 2048 B 与 18 个引脚缩到 20 通道"),
        "报告里应有缩放说明（RAM 2048 / 18 脚 / 20 通道）：\n{log}"
    );
    let (total, ram) = ram_total(&log).unwrap_or_else(|| panic!("报告里应有 RAM 一行：\n{log}"));
    assert_eq!(ram, 2048, "CH32V003 的 RAM 应是 2048 B：\n{log}");
    assert!(
        total <= ram,
        "RAM 合计必须塞进这颗芯片：{total} > {ram}\n{log}"
    );
    assert!(
        total < 1844,
        "静态部分应比修前的 1844 B 明显小（现在合计 {total} B）\n{log}"
    );

    // ② 预算头：20 通道、18 个引脚
    let h = budget_header(&dir);
    for want in [
        "#define ZL_CHIP_RAM_LEN 2048u",
        "#define ZL_CHIP_PIN_COUNT 18u",
        "#define ZL_GPIO_TRACK_MAX 20u",
        "#define ZL_UART_BUF_COUNT 20u",
    ] {
        assert!(h.contains(want), "预算头里缺少 `{want}`：\n{h}");
    }
}

/// ③ F103（20 KB）：**默认值不缩水** —— 没有缩放说明、静态 RAM 仍是原来的量级、预算头写 32。
#[test]
fn f103_keeps_the_historical_default_buffers() {
    let dir = v003_fixture("f103");
    // 换清单与源码，改建成 F103 的芯片包依赖（目录是这条测试自己的，见 `v003_fixture`）。
    let root = workspace_root();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/runtime-budget-f103\"\n\
             version     = \"0.1.0\"\nkind        = \"app\"\n\
             description = \"运行时预算：F103 默认值不缩\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写 F103 清单");
    std::fs::write(
        dir.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph led: Gpio.Output on chip.pc13\n\
         periph uart: Uart(baud = 115_200) on chip.pa9\n\n\
         every 1s {\n  led.set(true)\n  uart.write([0x41u8])\n}\n",
    )
    .expect("写 F103 源码");
    let (ok, log) = run(
        &dir,
        &[
            "build",
            "--rebuild",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            "src/main.zl",
        ],
    );
    assert!(ok, "F103 应能构建：\n{log}");
    assert!(
        !log.contains("缩到"),
        "F103（20 KB RAM）**不该**触发缩放 —— 默认值不许缩水：\n{log}"
    );
    let (total, ram) = ram_total(&log).unwrap_or_else(|| panic!("报告里应有 RAM 一行：\n{log}"));
    assert_eq!(ram, 20480, "F103 的 RAM 应是 20480 B：\n{log}");
    assert!(
        total >= 1800,
        "F103 的 RAM 合计应在原来的量级（≈1988 B），实际 {total} B —— 大 RAM 芯片的默认缓冲不许缩：\n{log}"
    );
    let h = budget_header(&dir);
    assert!(
        h.contains("#define ZL_GPIO_TRACK_MAX 32u"),
        "F103 的预算头应写 32 通道（= 历史默认值）：\n{h}"
    );
}
