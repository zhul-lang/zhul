//! **Xtensa/ESP32-S3 CPU 时钟事实的守卫测试（task-180，L1 子集）**。
//!
//! 本后端**不配置时钟**（不写 `SYSTEM_SOC_CLK_SEL` / PLL / `SYSTEM_CPUPERIOD_SEL`），
//! 因此 `every`/`after` 的 CCOUNT 周期换算**完全依赖芯片包里的 `cpu_hz` 事实**：
//!
//! * **TRM v1.8 p.530 §7.2.4.1**（原文）："By default, the CPU clock is sourced from
//!   XTAL_CLK with a divider of 2, i.e., **the CPU clock is 20 MHz**"；同页
//!   "can be **as high as 240 MHz** when CPUx works in high performance mode" ——
//!   **240 MHz 是高性能模式上限、不是默认值**。
//! * **TRM p.529 §7.2**：XTAL_CLK = 40 MHz；PLL_CLK 320/480 MHz。
//! * **CCOUNT**（SR 234）是自由运行的 **CPU 周期计数器**（`SpecReg.tex:17`）⇒ 计数频率 = CPU_CLK。
//!
//! 本测试守两件事：
//! 1) 芯片包事实没被悄悄改成"上限值"或非整除值（`20 MHz`、`max = 240 MHz`、`% 1000 == 0`）；
//! 2) **事实确实驱动下译**：把芯片包副本的 `cpu_hz` 改成 40 MHz 后，同一份
//!    `every 10ms` 程序的字面池从 `200_000` 变成 `400_000`（不是硬编码 20 MHz）。
//!
//! **L2（写时钟寄存器把 CPU 配到目标频率）未做 ✗**：需要先从 TRM 抽 `SYSTEM_SOC_CLK_SEL` /
//! `SYSTEM_PLL_FREQ_SEL` / `SYSTEM_CPUPERIOD_SEL` 的地址/位域页号，本任务未取证到
//! ⇒ 启动垫片不写任何时钟寄存器（宁可不做，也不写 magic 值）。**真板未验证 ✗**（无 S3 板/QEMU）。

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

/// 构建产物目录共享 ⇒ 串行。
static BUILD_LOCK: Mutex<()> = Mutex::new(());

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
    workspace_root().join("packages/chip/espressif/esp32s3")
}

/// 从芯片包的 `chip.toml` 里取一个 `key = 数字` 事实（只认十进制/0x 前缀，取第一处）。
fn chip_fact(toml_text: &str, key: &str) -> u64 {
    for line in toml_text.lines() {
        let line = line.trim();
        // 跳过注释行；真值行形如 `cpu_hz        = 20000000     # …`
        if line.starts_with('#') {
            continue;
        }
        let Some(rest) = line.strip_prefix(key) else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix('=') else {
            continue;
        };
        let value = rest.split('#').next().unwrap_or_default().trim();
        let value = value.trim_matches('"');
        let parsed = if let Some(hex) = value
            .strip_prefix("0x")
            .or_else(|| value.strip_prefix("0X"))
        {
            u64::from_str_radix(hex, 16).ok()
        } else {
            value.parse::<u64>().ok()
        };
        if let Some(v) = parsed {
            return v;
        }
    }
    panic!("芯片包 chip.toml 里找不到事实 `{key}`");
}

/// 独立解析 Intel HEX（与 `xtensa_build.rs` 同口径）：返回 `(基址, 数据字节)`。
fn parse_hex(text: &str) -> (u32, Vec<u8>) {
    let mut out = Vec::new();
    let mut base = 0u32;
    let mut low = 0u32; // 当前段内的 16 位偏移期望值
    for line in text.lines() {
        let body = line
            .strip_prefix(':')
            .unwrap_or_else(|| panic!("记录必须以 `:` 开头：{line}"));
        assert_eq!(body.len() % 2, 0, "十六进制字符成对：{line}");
        let bytes: Vec<u8> = (0..body.len() / 2)
            .map(|i| u8::from_str_radix(&body[i * 2..i * 2 + 2], 16).unwrap())
            .collect();
        assert_eq!(bytes.len(), bytes[0] as usize + 5, "长度字段自洽：{line}");
        assert_eq!(
            bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b)),
            0,
            "校验和自洽：{line}"
        );
        match bytes[3] {
            0x00 => {
                let addr = ((bytes[1] as u32) << 8) | bytes[2] as u32;
                assert_eq!(addr, low & 0xFFFF, "段内地址连续：{line}");
                for b in &bytes[4..bytes.len() - 1] {
                    out.push(*b);
                    low = low.wrapping_add(1);
                }
            }
            0x01 => break,
            0x04 => {
                // 扩展线性地址记录：2 字节高 16 位
                assert_eq!(bytes[0], 2, "04 记录长度必须是 2：{line}");
                base = ((bytes[4] as u32) << 24) | ((bytes[5] as u32) << 16);
                low = 0;
            }
            other => panic!("不认识的 HEX 记录类型 {other:#04X}"),
        }
    }
    (base, out)
}

/// 递归找 `target/zl-build/` 下名字含 `tag` 的构建目录（产物目录命名由命令行决定）。
fn find_build_dir(tag: &str) -> PathBuf {
    let root = workspace_root().join("target/zl-build");
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                if p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.contains(tag))
                    .unwrap_or(false)
                    && p.join("app.hex").is_file()
                {
                    return p;
                }
                stack.push(p);
            }
        }
    }
    panic!("找不到含 `{tag}` 的构建目录");
}

/// 递归复制目录（只复制文件；芯片包目录很小）。
fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).expect("建目录");
    for entry in std::fs::read_dir(src).expect("读目录").flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to);
        } else {
            std::fs::copy(&from, &to).expect("复制文件");
        }
    }
}

const EVERY_SRC: &str = "import \"espressif/esp32s3\" as chip\n\nstate S = {\n  n: u32 = 0\n}\n\n\
                         fn main() {\n}\n\nevery 10ms {\n  state.n = state.n + 1u32\n}\n";

/// 写一个最小工程：依赖指定的芯片包路径，主程序是固定的 `every 10ms`。
fn write_project(dir: &Path, name: &str, chip_path: &Path) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).expect("建目录");
    std::fs::write(dir.join("main.zl"), EVERY_SRC).expect("写主程序");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/{name}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            chip_path.display()
        ),
    )
    .expect("写清单");
}

fn build(project: &Path) -> (bool, String) {
    let out = Command::new(zl())
        .args([
            "build",
            "--target",
            "espressif/xtensa-lx7",
            project.join("main.zl").to_str().unwrap(),
        ])
        .current_dir(workspace_root())
        .output()
        .expect("运行 zl build");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// ① 芯片包事实守卫：默认 CPU_CLK = **20 MHz**（TRM p.530），上限 240 MHz 只作 `max_sysclk_hz`，
/// 且 `cpu_hz % 1000 == 0`（`cycles_per_ms = cpu_hz/1000` 必须整除，见 task-160 的 E8002 规则）。
#[test]
fn chip_package_cpu_clock_facts_are_the_verified_defaults() {
    let text = std::fs::read_to_string(chip_dir().join("chip.toml")).expect("读 chip.toml");
    let cpu_hz = chip_fact(&text, "cpu_hz");
    let max = chip_fact(&text, "max_sysclk_hz");

    // TRM v1.8 p.530 §7.2.4.1："By default … XTAL_CLK with a divider of 2 … 20 MHz"；
    // p.529：XTAL_CLK = 40 MHz ⇒ 40/2 = 20 MHz。
    assert_eq!(
        cpu_hz, 20_000_000,
        "CPU_CLK 事实必须是 TRM p.530 的复位默认 20 MHz（不是 240 MHz 上限）"
    );
    // TRM p.530："can be as high as 240 MHz when CPUx works in high performance mode"。
    assert_eq!(max, 240_000_000, "高性能上限必须是 240 MHz（TRM p.530）");
    assert!(
        cpu_hz <= max,
        "实际 CPU_CLK 不能超过上限（{cpu_hz} > {max}）"
    );
    assert_eq!(
        cpu_hz % 1000,
        0,
        "`cycles_per_ms = cpu_hz/1000` 必须整除，否则 `every` 的周期换算 E8002（task-160 规则）"
    );
}

/// ② 事实驱动下译（不是硬编码 20 MHz）：把芯片包副本的 `cpu_hz` 改成 **40 MHz**（TRM p.530
/// Table 7.2-1 XTAL 不分频的档位不在此列——这里只是**用一个人为可整除值**证明事实被读取），
/// 同一份 `every 10ms` 的字面池应从 `200_000` 变成 **`400_000`** 个 CCOUNT 周期。
#[test]
fn every_cycles_follow_the_chip_cpu_hz_fact() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/xtensa-clock-facts");
    let chip_copy = root.join("chip-40mhz");
    copy_dir(&chip_dir(), &chip_copy);

    // 改事实：`cpu_hz = 20000000` → `40000000`（行内注释保留）。
    let toml_path = chip_copy.join("chip.toml");
    let text = std::fs::read_to_string(&toml_path).expect("读副本 chip.toml");
    let mut replaced = false;
    let mut out = String::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        if !replaced && trimmed.starts_with("cpu_hz") && trimmed.contains('=') {
            out.push_str("cpu_hz        = 40000000     # 测试副本：证明事实驱动换算\n");
            replaced = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    assert!(replaced, "副本 chip.toml 里应有 `cpu_hz = …` 行");
    std::fs::write(&toml_path, out).expect("写副本 chip.toml");
    assert_eq!(
        chip_fact(&std::fs::read_to_string(&toml_path).unwrap(), "cpu_hz"),
        40_000_000,
        "副本事实应已改为 40 MHz"
    );

    let project = root.join("clock-facts-project");
    write_project(&project, "xtensa-clock-facts", &chip_copy);
    let (ok, log) = build(&project);
    assert!(ok, "40 MHz 事实下 `every 10ms` 应能构建：\n{log}");
    assert!(
        log.contains("`every`/`after` 任务：1 个"),
        "报告应点名任务数：\n{log}"
    );

    let dir = find_build_dir("clock-facts-project");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("读 app.hex");
    let (_base, data) = parse_hex(&hex);
    let want = 400_000u32; // 10 ms × (40 MHz / 1000) = 400_000
    assert!(
        data.windows(4).any(|w| w == want.to_le_bytes()),
        "字面池应有 10ms × 40000 cycles/ms = 400000（说明换算读取了芯片包事实，不是硬编码 20 MHz）"
    );
    let old = 200_000u32; // 20 MHz 口径的值
    assert!(
        !data.windows(4).any(|w| w == old.to_le_bytes()),
        "不应再出现 20 MHz 口径的 200000（事实被忽略就会留旧值）"
    );
}
