//! `I2c` / `Spi` 外设种类（主机）+ 假总线（`FakeI2c` / `FakeSpi`）的**可执行验收**。
//!
//! 这一层是"元器件驱动内置库"的**主干**：没有总线种类，任何器件驱动都写不出来
//! （以前 `spec/stdlib.md` 写着 `I2c.Master` / `Spi.Master` 的方法集，而
//! `spec/stdlib.json` 里**根本没有这两个种类** —— 芯片包的引脚 caps 写着
//! `I2c.Master` 却解析不到任何东西）。
//!
//! 四条硬承诺，每条都在这里真跑一遍（不需要硬件、不需要仿真器）：
//! ① **逐字节事务**：`FakeI2c` 把每个事务打印成一行
//!    （`[S 0x50+W 0x10 0xA5 P] -> Ok`），断言的是**原始字节序**而不是"调用了几次"；
//! ② **具名错误**：无应答 → `Nack`、脚本取完 → `Timeout`（都**不静默**）；
//! ③ **MOSI/MISO 逐字节**：`FakeSpi` 记录 MOSI、按脚本回放 MISO，脚本不够计入 `short()`；
//! ④ **引脚 caps 与种类对齐**：芯片包里写着的 `I2c.Master` / `Spi.Master` 必须解析成
//!    真实种类、并且真的能拿那个引脚声明外设（否则 `E9010` / `E9208`）。
//!
//! 这些测试全部走 **ZL 语言层**：写的是 `bind bus = FakeI2c(...)` + `bus.write(...)`，
//! 由 `zl test` 编成宿主档可执行文件跑一遍 —— 断言的是语言行为，不是 C 源码文本。

use std::path::{Path, PathBuf};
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

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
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

/// 建一个**不依赖任何包**的最小工程（`periph` 不写 `on <引脚>`：总线本来就不是单引脚，
/// 见 `spec/stdlib.md` §2.3）。不依赖板级/芯片包 ⇒ 这条测试不会被别的线在飞的引脚表影响。
fn bus_project(tag: &str, main: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/periph-bus-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname        = \"acme/bus-test\"\nversion     = \"0.1.0\"\nkind        = \"app\"\n\
         description = \"I2C/SPI 种类与假总线验收\"\nlicense     = \"MIT OR Apache-2.0\"\n\
         zl          = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("src/main.zl"), main).unwrap();
    dir
}

/// ZL 语言层测试程序：7 个 `test` 块，每个都断言**返回值 / 计数 / 逐字节事务**。
///
/// 句柄序（`periph` 声明序）决定 C 侧下标：`bus` = 0、`dev` = 1 —— 事务行的
/// `i2c[0]` / `spi[1]` 就是这个下标。写死下标是**故意的**：下标变了说明声明序变了，
/// 断言应该跟着红（而不是"随便哪个句柄都行"）。
const BUS_PROGRAM: &str = r#"// I²C / SPI 主机种类 + 假总线（逐字节事务）
periph bus: I2c.Master(speed = Standard)
periph dev: Spi.Master(mode = 0, hz = 1_000_000)

state S = {
  wr:   u8[2] = 0,
  reg:  u8[1] = 0,
  buf:  u8[2] = 0,
  mosi: u8[2] = 0,
  miso: u8[2] = 0,
  code: u8 = 0
}

every 100ms { }

test "I2C 写：逐字节事务（起始 / 地址7位+W / 数据 / 停止）" {
  bind bus = FakeI2c()
  state.wr[0] = 0x10u8
  state.wr[1] = 0xA5u8
  match bus.write(0x50u8, state.wr) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
  assert state.code == 0u8
  assert bus.transactions() == 1u32
  assert bus.bytes() == 2u32
}

test "I2C 读寄存器：写 word address → 重复起始 → 读回 2 字节" {
  bind bus = FakeI2c(rx = [0x42u8, 0x00u8])
  state.reg[0] = 0x08u8
  match bus.write_read(0x50u8, state.reg, inout state.buf) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
  assert state.code == 0u8
  assert state.buf[0] == 0x42u8
  assert state.buf[1] == 0x00u8
  assert bus.transactions() == 1u32
  assert bus.bytes() == 1u32
  assert bus.served() == 2u32
}

test "I2C NAK：probe 为假、write 返回具名 Nack" {
  bind bus = FakeI2c()
  bus.nak(0x50u8)
  assert bus.probe(0x50u8) == false
  state.wr[0] = 0x01u8
  state.wr[1] = 0x02u8
  match bus.write(0x50u8, state.wr) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
  assert state.code == 0xE1u8
  assert bus.transactions() == 2u32
  assert bus.bytes() == 0u32
}

test "I2C 脚本取完：具名 Timeout（不静默补 0）" {
  bind bus = FakeI2c()
  match bus.read(0x50u8, inout state.buf) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
  assert state.code == 0xE2u8
  assert bus.served() == 0u32
}

test "SPI：MOSI 序列与 MISO 回放（逐字节）" {
  bind dev = FakeSpi(miso = [0x3Cu8, 0x5Au8])
  state.mosi[0] = 0xA5u8
  state.mosi[1] = 0x01u8
  state.miso[0] = 0xEEu8
  state.miso[1] = 0xEEu8
  dev.transfer(state.mosi, inout state.miso)
  assert state.miso[0] == 0x3Cu8
  assert state.miso[1] == 0x5Au8
  assert dev.transactions() == 1u32
  assert dev.mosi_bytes() == 2u32
  assert dev.miso_bytes() == 2u32
  assert dev.short() == 0u32
  dev.write(state.mosi)
  assert dev.transactions() == 2u32
  assert dev.mosi_bytes() == 4u32
  assert dev.miso_bytes() == 2u32
}

test "SPI：MISO 脚本不够 → 填 0 且计入 short（可断言、不静默）" {
  bind dev = FakeSpi(miso = [0x3Cu8])
  state.mosi[0] = 0xA5u8
  state.mosi[1] = 0x01u8
  state.miso[0] = 0xEEu8
  state.miso[1] = 0xEEu8
  dev.transfer(state.mosi, inout state.miso)
  assert state.miso[0] == 0x3Cu8
  assert state.miso[1] == 0x00u8
  assert dev.miso_bytes() == 1u32
  assert dev.short() == 1u32
}

test "端到端：I2C EEPROM 与 SPI EEPROM 各读一个寄存器" {
  bind bus = FakeI2c(rx = [0x42u8, 0x00u8])
  bind dev = FakeSpi(miso = [0x00u8, 0x42u8])
  // AT24C02 风格：写 word address 0x08 → 重复起始 → 顺序读 2 字节
  state.reg[0] = 0x08u8
  match bus.write_read(0x50u8, state.reg, inout state.buf) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
  assert state.code == 0u8
  assert state.buf[0] == 0x42u8
  // 25LC 风格 SPI EEPROM：READ 命令 0x03 + 地址 0x08 → 第 2 个 MISO 字节是数据
  state.mosi[0] = 0x03u8
  state.mosi[1] = 0x08u8
  dev.transfer(state.mosi, inout state.miso)
  assert state.miso[1] == 0x42u8
}
"#;

/// ① + ② + ③：逐字节事务、具名错误、MOSI/MISO —— 断言的是**原始输出行**。
#[test]
fn fake_buses_record_byte_level_transactions_and_named_errors() {
    let dir = bus_project("transactions", BUS_PROGRAM);
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(ok, "I2C/SPI 的语言层测试应当全过：{out}");
    assert!(out.contains("全部 7 个测试通过"), "{out}");

    // 每个 test 块的名字都在输出里（否则"7 个通过"可能是别的测试）
    for name in [
        "I2C 写：逐字节事务（起始 / 地址7位+W / 数据 / 停止）",
        "I2C 读寄存器：写 word address → 重复起始 → 读回 2 字节",
        "I2C NAK：probe 为假、write 返回具名 Nack",
        "I2C 脚本取完：具名 Timeout（不静默补 0）",
        "SPI：MOSI 序列与 MISO 回放（逐字节）",
        "SPI：MISO 脚本不够 → 填 0 且计入 short（可断言、不静默）",
        "端到端：I2C EEPROM 与 SPI EEPROM 各读一个寄存器",
    ] {
        assert!(out.contains(name), "应包含断言「{name}」：{out}");
    }

    // ① 写事务逐字节：起始 `S`、7 位地址 0x50 + W、两个数据字节、停止 `P`
    assert!(
        out.contains("zl: i2c[0] txn=1 [S 0x50+W 0x10 0xA5 P] -> Ok"),
        "写事务的逐字节序列应完全一致：{out}"
    );
    // ② 写地址 + **重复起始**（Sr）+ 地址+R + 读回的两个字节
    assert!(
        out.contains("zl: i2c[0] txn=1 [S 0x50+W 0x08 Sr 0x50+R 0x42 0x00 P] -> Ok"),
        "寄存器读应由「写 + 重复起始 + 读」三段组成：{out}"
    );
    // ③ 具名错误：NAK（地址无应答）—— 断言**原文**
    assert!(
        out.contains("zl: i2c[0] txn=1 [S 0x50+W] -> Nack"),
        "probe 到不应答的地址应打印 `-> Nack`：{out}"
    );
    assert!(
        out.contains("zl: i2c[0] txn=2 [S 0x50+W] -> Nack"),
        "写事务遇 NAK 应原样打印地址、不打印数据：{out}"
    );
    // ④ 具名错误：脚本取完 → Timeout（不静默补 0）
    assert!(
        out.contains("zl: i2c[0] txn=1 [S 0x50+R] -> Timeout"),
        "应答脚本取完应打印 `-> Timeout`：{out}"
    );
    // ⑤ SPI：MOSI 序列 + MISO 回放；`write` 只发不收
    assert!(
        out.contains("zl: spi[1] txn=1 [S mosi 0xA5 0x01 | miso 0x3C 0x5A] -> Ok"),
        "SPI 全双工事务的 MOSI/MISO 应逐字节一致：{out}"
    );
    assert!(
        out.contains("zl: spi[1] txn=2 [S mosi 0xA5 0x01 | miso -] -> Ok"),
        "SPI 只发不收时应打印 `miso -`（不假装读了）：{out}"
    );
    assert!(
        out.contains("zl: spi[1] txn=1 [S mosi 0xA5 0x01 | miso 0x3C 0x00] -> Ok"),
        "MISO 脚本不够时应填 0（并计入 short）：{out}"
    );
    // ⑥ 端到端：两条总线各读一个寄存器，同一份输出里都有
    assert!(
        out.contains("zl: spi[1] txn=1 [S mosi 0x03 0x08 | miso 0x00 0x42] -> Ok"),
        "SPI EEPROM 读寄存器的事务应逐字节一致：{out}"
    );
}

/// 一个芯片包的引脚能力表（`[chip] name` + `[pin.<名字>] caps`）。
struct ChipCaps {
    dir: PathBuf,
    name: String,
    /// （引脚名, 能力列表）
    pins: Vec<(String, Vec<String>)>,
}

/// 粗读 `chip.toml` 的 `[chip] name` 与 `[pin.*] caps`（够用即可，不引 TOML 依赖）。
fn read_chip_caps(path: &Path) -> Option<ChipCaps> {
    let text = std::fs::read_to_string(path).ok()?;
    let lines: Vec<&str> = text.lines().collect();
    let mut name = String::new();
    let mut pins: Vec<(String, Vec<String>)> = Vec::new();
    let mut current: Option<String> = None;
    let mut in_chip = false;
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i].trim();
        if let Some(rest) = line.strip_prefix("[pin.") {
            current = Some(rest.trim_end_matches(']').to_string());
            in_chip = false;
            i += 1;
            continue;
        }
        if line.starts_with('[') {
            in_chip = line == "[chip]";
            current = None;
            i += 1;
            continue;
        }
        if in_chip {
            if let Some(v) = line.strip_prefix("name") {
                let v = v.trim_start().trim_start_matches('=').trim();
                name = v.trim_matches('"').to_string();
            }
            i += 1;
            continue;
        }
        if let Some(pin) = &current {
            if let Some(v) = line.strip_prefix("caps") {
                // 数组可能跨行（这里允许，但只认引号内的字符串）
                let mut body = v.to_string();
                while !body.contains(']') && i + 1 < lines.len() {
                    i += 1;
                    body.push_str(lines[i]);
                }
                let caps: Vec<String> = body
                    .split('"')
                    .skip(1)
                    .step_by(2)
                    .map(|s| s.to_string())
                    .collect();
                pins.push((pin.clone(), caps));
            }
        }
        i += 1;
    }
    if name.is_empty() || pins.is_empty() {
        return None;
    }
    Some(ChipCaps {
        dir: path.parent()?.to_path_buf(),
        name,
        pins,
    })
}

/// 仓库里所有芯片包（`packages/chip/**/chip.toml`）。
fn chip_packages() -> Vec<ChipCaps> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.file_name().and_then(|n| n.to_str()) == Some("chip.toml") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    walk(&workspace_root().join("packages/chip"), &mut files);
    files.sort();
    files.iter().filter_map(|f| read_chip_caps(f)).collect()
}

/// ④ **引脚 caps 与语言种类对齐**：以前芯片包写着 `I2c.Master` / `Spi.Master`，而
/// `spec/stdlib.json` 里**没有这两个种类** —— 引脚上声明着一种语言里不存在的用法，
/// `periph x: I2c.Master on <那个脚>` 会报 `E9208`（种类不存在）。
///
/// 这条测试从**当前磁盘上的**芯片包出发（不写死引脚名）：每个芯片包各取第一个带
/// `I2c.Master` / `Spi.Master` 的引脚，真的用它声明一个外设，断言编译期
/// **既没有 `E9208`（种类不存在）也没有 `E9010`（能力不符）**。
/// 两边任一侧漂移，这条立刻红。
#[test]
fn pin_caps_and_kinds_agree() {
    let mut checked = 0usize;
    for family in ["I2c.Master", "Spi.Master"] {
        let decl = if family.starts_with("I2c") {
            "I2c.Master(speed = Standard)"
        } else {
            "Spi.Master(mode = 0, hz = 1_000_000)"
        };
        for chip in chip_packages() {
            let Some((pin, _)) = chip
                .pins
                .iter()
                .find(|(_, caps)| caps.iter().any(|c| c == family))
            else {
                continue;
            };
            let dir = bus_project(
                "caps",
                &format!(
                    "import \"{}\" as chip\n\nperiph dev: {decl} on chip.{pin}\n\nevery 100ms {{ }}\n",
                    chip.name
                ),
            );
            // 依赖按**绝对路径**写进清单（临时工程的位置随仓库走）
            std::fs::write(
                dir.join("zl.toml"),
                format!(
                    "[package]\nname        = \"acme/bus-caps\"\nversion     = \"0.1.0\"\n\
                     kind        = \"app\"\ndescription = \"引脚 caps 对齐\"\n\
                     license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
                     [dependencies]\n\"{}\" = {{ path = \"{}\" }}\n",
                    chip.name,
                    chip.dir.display()
                ),
            )
            .unwrap();
            let (ok, out) = run(&dir, &["check", "src/main.zl"]);
            assert!(
                !out.contains("error[E9208]"),
                "芯片包 {} 的引脚 {} 声明了能力 `{family}`，但语言层没有这个种类：{out}",
                chip.name,
                pin
            );
            assert!(
                !out.contains("error[E9010]"),
                "芯片包 {} 的引脚 {} 与 `{family}` 对不上（能力表与声明不一致）：{out}",
                chip.name,
                pin
            );
            assert!(
                ok,
                "`periph dev: {decl} on chip.{pin}`（芯片包 {}）应当通过检查：{out}",
                chip.name
            );
            checked += 1;
        }
    }
    // 两类都必须至少有一个芯片包声明（否则这条测试是**空过**的）
    assert!(
        checked >= 2,
        "应当至少覆盖 `I2c.Master` 与 `Spi.Master` 各一个芯片包，实际只检查了 {checked} 个 —— \
         引脚能力表是不是被删空了？"
    );
}
