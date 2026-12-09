//! **元器件驱动第 2 批**（SG90 舵机 + WS2812B RGB LED）的验收。
//!
//! 两台器件共用一件事：**时序是硬件事实，必须有出处、有断言**。
//!
//! * SG90：角度 → 脉宽（500/1500/2400 µs，Handsontec 用户指南 p.1/p.2）→ 50 Hz 占空比。
//!   语言层 `Pwm.set` 只有整百分比 ⇒ 50 Hz 下 1% = 200 µs，量化误差 ≤100 µs。
//!   这里的断言逐点核对映射、边界与量化后的实际脉宽；示例 `examples/servo-sweep`
//!   真机档出 ELF，生成物里 `zl_pwm_hz[] = 50`、`zl_pwm_write_pin` 在链路上。
//!
//! * WS2812B：800 kHz 单线归零码（T0H 0.4 / T0L 0.85 / T1H 0.8 / T1L 0.45 µs ±150 ns、
//!   复位 >50 µs、GRB、MSB first，数据手册 p.1/p.3/p.5）。
//!   语言层 `busy_wait_us` 的分辨率是 1 µs —— 0.4/0.8 µs 表达不出来，所以 GPI 位拍
//!   必然是假实现；本包用 **SPI 3 位编码**（0→100、1→110）在 2.25 MHz 上得到
//!   T0H 444 / T0L 889 / T1H 889 / T1L 444 ns（逐窗口都在手册内）。
//!   `busy_wait_us(60)` 只用于复位。**临界区**包住整帧；生成物里断言
//!   `zl_critical_enter()` → `zl_spi_write(...)` → `zl_critical_exit()`。
//!
//! **未验证**：真板一律未验证（没有 SG90 / WS2812B / 示波器 / 逻辑分析仪）；
//! 上面只证明"换算、编码、生成物、链接产物"正确。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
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

/// 从生成的 C 里读某个 `static const u32 NAME[] = { … }` 的初值。
fn u32_array(text: &str, name: &str) -> Vec<u32> {
    let start = text
        .find(&format!("static const u32 {name}[] = {{"))
        .unwrap_or_else(|| panic!("生成物里没有 {name}[]：\n{text}"));
    let rest = &text[start..];
    let end = rest.find("};").expect("数组没有闭合");
    rest[..end]
        .lines()
        .filter_map(|line| {
            let v = line.trim();
            let head = v.split('u').next()?.trim();
            if v.starts_with("static") || head.is_empty() || head.starts_with("/*") {
                return None;
            }
            head.parse::<u32>().ok()
        })
        .collect()
}

fn check_pkg(root: &Path, pkg: &str, tests: usize, lines: &[&str]) {
    let dir = root.join("packages/driver").join(pkg);
    let (ok, out) = run(&dir, &["test", "src/lib.zl"]);
    assert!(
        ok,
        "{pkg} 的 `zl test` 应全过：\n{}",
        out.lines().take(50).collect::<Vec<_>>().join("\n")
    );
    assert!(
        out.contains(&format!("全部 {tests} 个测试通过")),
        "{pkg} 应有 {tests} 个测试全过：\n{out}"
    );
    for line in lines {
        assert!(
            out.contains(line),
            "{pkg} 的输出里缺少这行证据：\n  期望：{line}\n实际：\n{out}"
        );
    }
}

fn build_and_check_elf(
    root: &Path,
    example: &str,
    slug: &str,
    emit_name: &str,
    symbol: &str,
) -> String {
    let emit = root.join("target/zl-e2e").join(emit_name);
    std::fs::create_dir_all(emit.parent().expect("父目录")).expect("建目录");
    let (ok, out) = run(
        root,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            emit.to_str().expect("路径"),
            &format!("{example}/main.zl"),
        ],
    );
    assert!(ok, "{example} 的真机档应构建成功：\n{out}");
    let elf = root.join("target/zl-build").join(slug).join("app.elf");
    assert!(elf.is_file(), "没有产物 ELF：{}", elf.display());
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "{example} 的产物里有未定义符号：{:?}",
        obj.undefined
    );
    assert!(
        obj.symbols.contains_key(symbol),
        "{example} 的产物里没有驱动符号 `{symbol}`；符号表前 30 个：{:?}",
        obj.symbols.keys().take(30).collect::<Vec<_>>()
    );
    assert!(
        obj.symbols.contains_key("SysTick_Handler"),
        "{example} 的产物里没有 SysTick_Handler"
    );
    std::fs::read_to_string(&emit).expect("读生成的 C")
}

// ══ SG90 ════════════════════════════════════════════════════════════════════
#[test]
fn sg90_package_and_example() {
    let root = workspace_root();
    check_pkg(&root, "zhul/sg90", 6, &[]);
    let text = build_and_check_elf(
        &root,
        "examples/servo-sweep",
        "thumbv7m-debug-servo-sweep-main",
        "servo-sweep.c",
        "zl_fn_zhul_sg90__set_angle",
    );
    // 50 Hz 真的进了初始化表（不是只在源码里写了个常量）
    assert_eq!(
        u32_array(&text, "zl_pwm_hz"),
        vec![50],
        "示例的 Pwm(hz = 50) 必须进 zl_pwm_hz[]：\n{text}"
    );
    // 写占空比走芯片包的定时器通道
    assert!(
        text.contains("zl_pwm_write_pin(zl_pins[h].port, zl_pins[h].bit, zl_pwm_hz[h], percent)"),
        "生成的 C 里应有 PWM 写钩子：\n{text}"
    );
    // 角度映射的三个端点常量都进了生成物（不是只在源码里写了数字）
    for c in [
        "ZL_CONST_zhul_sg90__PULSE_MIN_US",
        "ZL_CONST_zhul_sg90__PULSE_MID_US",
        "ZL_CONST_zhul_sg90__PULSE_MAX_US",
    ] {
        assert!(
            text.contains(c),
            "生成物里应有 SG90 的脉宽常量 `{c}`：\n{text}"
        );
    }
}

// ══ WS2812B ═════════════════════════════════════════════════════════════════
#[test]
fn ws2812_package_and_example() {
    let root = workspace_root();
    // FakeSpi 的逐字节事务：R=0x12,G=0x34,B=0x56 ⇒ GRB 编码 93 69 A4 92 69 34 9A 69 B4
    check_pkg(
        &root,
        "zhul/ws2812",
        7,
        &["zl: spi[0] txn=1 [S mosi 0x93 0x69 0xA4 0x92 0x69 0x34 0x9A 0x69 0xB4 | miso -] -> Ok"],
    );
    let text = build_and_check_elf(
        &root,
        "examples/ws2812-rgb",
        "thumbv7m-debug-ws2812-rgb-main",
        "ws2812-rgb.c",
        "zl_fn_zhul_ws2812__send_pixels",
    );
    // SPI 请求 2.25MHz 真的进了初始化表（F103 的实际 SCLK）
    assert_eq!(
        u32_array(&text, "zl_spi_hz"),
        vec![2_250_000],
        "示例的 Spi.Master(hz = 2_250_000) 必须进 zl_spi_hz[]：\n{text}"
    );
    // **临界区证据**：send_9 的函数体里 enter → spi_write → exit，顺序不能反
    let start = text
        .find("static void zl_fn_zhul_ws2812__send_9(")
        .expect("生成物里没有 send_9");
    let body_end = text[start..].find("\n}").expect("send_9 没有结束") + start;
    let body = &text[start..body_end];
    let enter = body
        .find("zl_critical_enter();")
        .expect("send_9 缺 critical enter");
    let write = body
        .find("zl_spi_write(v_bus, v_f, 9u);")
        .expect("send_9 缺 9 字节 SPI 写");
    let exit = body
        .find("zl_critical_exit();")
        .expect("send_9 缺 critical exit");
    assert!(
        enter < write && write < exit,
        "临界区必须包住整帧：enter < write < exit\n{body}"
    );
    assert!(
        body.contains("zl_busy_wait_us(((u32)ZL_CONST_zhul_ws2812__RESET_US))"),
        "复位等待必须在临界区内：\n{body}"
    );
    // 8 颗灯珠的整帧分支也必须恰好 72 字节
    assert!(
        text.contains("zl_spi_write(v_bus, v_f, 72u);"),
        "n = 8 的帧必须恰好 72 字节：\n{text}"
    );
}
