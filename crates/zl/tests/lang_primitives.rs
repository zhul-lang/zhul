//! 两个**语言层原语**的验收（都能在开发机上跑完，不需要硬件）：
//!
//! **A. `busy_wait_us(n: u32)` —— 阻塞式微秒等待**
//! 1-Wire / DHT11/22 / HC-SR04 / WS2812 全靠它。修前它在 `spec/stdlib.json` 里只是"登记"，
//! 用起来报 `E8002 后端尚不支持该构造：调用 busy_wait_us`。现在：
//!   · **宿主档** = **记录型假微秒时钟**（`zl_rt_host.c` 的 `zl_busy_wait_us`）：
//!     **不真的 sleep**，把每次等待写进一张表（`fake_waited_us()` 总和、
//!     `fake_wait_us(i)` 逐次、`fake_clock_us()` 当前值、`fake_clock_advance_us()` 推进）；
//!   · **真机档** = cgen 生成一层只转发的 glue `zl_busy_wait_us(us) { zl_delay_us(us); }`，
//!     实现归**芯片包**（STM32F1 = DWT 周期计数器）；芯片包没实现时在**生成 C 里 `#error`
//!     点名**（不是链接期 `undefined symbol`）。
//!
//! **B. `pub const` 定长数组**
//! 修前 `pub const FONT: u8[3] = [1u8, 2u8, 3u8]` 报 `E8002 非常量类型的常量值`
//! （真因：MIR 用**不可变**的 `hir_ty`，数组类型没有登记入口），于是 SSD1306 的 5×7 字库
//! 只能写成 95 条 `if/else`。现在常量表能放数组，cgen 发 `static const` ⇒ 进 `.rodata`
//! （Flash），不占 RAM。
//!
//! 七个断言（每个一个 `#[test]`）：
//! 1. 宿主档：连续 `busy_wait_us(480); (70); (1)` ⇒ 总和 551 + **逐次序列**；0 不等待、
//!    极大值只是一次记录（真机档由芯片分块）；
//! 2. DS18B20 包自带的 15 个 `test` 块全过（位时序的**逐微秒迹**：复位 480 + 存在脉冲
//!    tPDHIGH 30 / tPDLOW 120 + 恢复 1 = 631µs；写 1 低 2µs、写 0 低 60µs、读时隙采样点 12µs）；
//! 3. 真机档（`st/stm32f103c8t6`）：ELF **未定义符号 0 个**，`zl_delay_us` 与
//!    `zl_busy_wait_us` 都在符号表里，生成的 glue **没有算术**（不可能溢出），
//!    `llvm-nm -u` 独立复核为空；
//! 4. 芯片包**没有** `zl_delay_us` 时（`st/stm32f401ccu6`）⇒ **C 编译期 `#error`**，
//!    报错原文点名缺的函数与芯片包名（不是链接期缺符号）；
//! 5. SSD1306 字库是**真 const 数组**（`u8[475]`），原 12 个测试仍逐字节通过，
//!    真机档 ELF 里按符号能找到那 475 字节，'A' 的 5 个字节 `7C 12 11 12 7C` 一字不差；
//! 6. const 数组的内容在宿主档可断言（取第 i 个字节）、真机档在 `.rodata` 里
//!    （目标文件 `.rodata.ZL_CONST_…` 段 + 链接产物按符号取字节，两条证据）；
//! 7. 不合法形态**点名报错**：长度不符（E3001 两边长度）、常量下标越界（E4002 带 value/len）、
//!    元素非常量（E8002 带下标）、值不是数组字面量（E8002 说清写法）。
//!
//! **未验证** ✗：真板一律未验证（本机没有 DS18B20 / SSD1306 / 逻辑分析仪）。
//! 这里证明的是「宿主档的时序账与字节账对、生成的 C 与链接产物对」，不是「接上器件就能通」。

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

/// 建一个临时工程（依赖哪些包由调用方写进 `zl.toml`）。
fn project(tag: &str, deps: &[(&str, PathBuf)], main: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/lang-primitives-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建工程目录");
    let mut toml = String::from(
        "[package]\nname = \"acme/lang-primitives\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"语言层原语验收\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n",
    );
    for (name, path) in deps {
        toml.push_str(&format!(
            "\"{name}\" = {{ path = \"{}\" }}\n",
            path.display()
        ));
    }
    std::fs::write(dir.join("zl.toml"), toml).expect("写 zl.toml");
    std::fs::write(dir.join("src/main.zl"), main).expect("写 main.zl");
    dir
}

fn chip(name: &str) -> PathBuf {
    workspace_root().join("packages/chip/st").join(name)
}

fn ds18b20() -> PathBuf {
    workspace_root().join("packages/driver/maxim/ds18b20")
}

fn ssd1306() -> PathBuf {
    workspace_root().join("packages/driver/solomon/ssd1306")
}

/// `zl build` 的产物目录（相对 cwd：`target/zl-build/<目标>-<档位>-<父目录>-<文件名>/`）。
///
/// 目标文件（`main.c.o`）里有 `.rodata.*` 段 —— 那是"常量真的进了只读数据"的**编译期**证据，
/// 比在链接产物里按符号取字节更靠近源头（两条都断言，互为佐证）。
fn build_dir(proj: &Path) -> PathBuf {
    proj.join("target/zl-build/thumbv7m-debug-src-main")
}

/// 在宿主上找 `llvm-<tool>`（找不到就返回 `None`：调用方打印跳过原因，**不假装跑过**）。
fn llvm_tool(tool: &str) -> Option<String> {
    [
        tool.to_string(),
        format!("/opt/homebrew/opt/llvm/bin/{tool}"),
        format!("/usr/local/opt/llvm/bin/{tool}"),
    ]
    .into_iter()
    .find(|cand| {
        Command::new(cand)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

/// ELF 里某个符号的**字节**：按符号地址找到所在段、换算文件偏移再读。
///
/// 为什么不用 `objdump` 硬找：地址 → 偏移的换算是 ELF 的确定性事实，而"在乱序的
/// dump 文本里 grep 十六进制"会把对齐/换行的小差别当成失败。
fn symbol_bytes(elf_path: &Path, symbols: &[&str], want: usize) -> Option<Vec<u8>> {
    let bytes = std::fs::read(elf_path).ok()?;
    let o = zl_link::parse_elf(&bytes).ok()?;
    for name in symbols {
        let Some(&addr) = o.symbols.get(*name) else {
            continue;
        };
        for s in &o.sections {
            if !s.is_alloc() || s.flags & 0x1 != 0 {
                continue; // 只看只读的装载段（.text/.rodata*）
            }
            if addr >= s.addr && addr < s.addr + s.size {
                let off = (s.offset + (addr - s.addr)) as usize;
                let end = off.checked_add(want)?;
                if end <= bytes.len() {
                    return Some(bytes[off..end].to_vec());
                }
            }
        }
    }
    None
}

// ══ A1. 宿主档：假微秒时钟的**序列**与边界 ═════════════════════════════════
#[test]
fn host_fake_clock_records_the_wait_sequence() {
    let dir = workspace_root().join("target/zl-e2e/lang-primitives-host");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let src = dir.join("clock.zl");
    std::fs::write(
        &src,
        r#"// 宿主档：busy_wait_us **不真的 sleep**，写进可注入的假微秒时钟
test "序列与总和：480 + 70 + 1 = 551（逐次可查）" {
  fake_clock_reset()
  busy_wait_us(480u32)
  busy_wait_us(70u32)
  busy_wait_us(1u32)
  assert fake_waited_us() == 551u32
  assert fake_clock_us() == 551u32
  assert fake_wait_us(0u32) == 480u32
  assert fake_wait_us(1u32) == 70u32
  assert fake_wait_us(2u32) == 1u32
}

test "边界：0 不等待（记录这次调用）；4e9µs 只是一次记录（真机档分块）" {
  fake_clock_reset()
  busy_wait_us(0u32)
  assert fake_waited_us() == 0u32
  assert fake_clock_us() == 0u32
  assert fake_wait_us(0u32) == 0u32
  busy_wait_us(4_000_000_000u32)
  assert fake_waited_us() == 4_000_000_000u32
  assert fake_wait_us(1u32) == 4_000_000_000u32
}

test "推进：advance 进当前值、不进累计等待" {
  fake_clock_reset()
  busy_wait_us(10u32)
  fake_clock_advance_us(90u32)
  assert fake_clock_us() == 100u32
  assert fake_waited_us() == 10u32
}
"#,
    )
    .expect("写 clock.zl");
    let (ok, out) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "clock.zl"]));
    assert!(ok, "宿主档的假时钟断言应当全过：\n{out}");
    assert!(
        out.contains("全部 3 个测试通过"),
        "应当有 3 个 test 块全过：\n{out}"
    );
    // 宿主档**没有**真的 sleep：真睡 551µs 也不会被发现，但"假时钟"的证据是
    // 生成的 C 只调 `zl_busy_wait_us`（宿主运行时把它记进表里，不调 nanosleep/usleep）
    let host_rt =
        std::fs::read_to_string(workspace_root().join("crates/zl-rt/runtime/zl_rt_host.c"))
            .expect("读宿主运行时");
    let body = host_rt
        .split("void zl_busy_wait_us(u32 us) {")
        .nth(1)
        .and_then(|s| s.split("\n}").next())
        .expect("宿主运行时应当实现 zl_busy_wait_us");
    for forbidden in ["sleep", "usleep", "nanosleep", "clock_nanosleep"] {
        assert!(
            !body.contains(forbidden),
            "宿主档的 `busy_wait_us` 里不许真的睡（出现 `{forbidden}`）：\n{body}"
        );
    }
    assert!(
        body.contains("fake_waits[") && body.contains("fake_waited_us +="),
        "宿主档的 `busy_wait_us` 应写进假时钟的表里：\n{body}"
    );
}

// ══ A2. DS18B20 的位时序：包自带的 15 个 test 块（逐微秒迹）═══════════════
#[test]
fn ds18b20_bit_timing_trace_assertions_pass() {
    let pkg = ds18b20();
    let (ok, out) =
        sh(Command::new(zl())
            .current_dir(&pkg)
            .args(["test", "src/lib.zl", "--rebuild"]));
    assert!(ok, "DS18B20 的 `zl test` 应当全过：\n{out}");
    assert!(
        out.contains("全部 15 个测试通过"),
        "应当有 15 个 test 块（7 条协议纯函数 + 8 条位时序/假时钟）：\n{out}"
    );
    // 位时序的五个入口真的在包里（不是"文档里写了、代码里没有"）
    let src = std::fs::read_to_string(pkg.join("src/lib.zl")).expect("读包源码");
    for want in [
        // 1-Wire 的电气形态是**开漏**（2026-10-18 起真实现）：形参是 `Gpio.OpenDrain`
        "pub fn reset(line: Gpio.OpenDrain) -> Presence {",
        "pub fn write_bit(line: Gpio.OpenDrain, b: bool) {",
        "pub fn read_bit(line: Gpio.OpenDrain) -> bool {",
        "pub fn write_byte(line: Gpio.OpenDrain, b: u8) {",
        "pub fn read_byte(line: Gpio.OpenDrain) -> u8 {",
        "busy_wait_us(T_RSTL_US as u32)",
    ] {
        assert!(src.contains(want), "包里缺位时序的那一段：`{want}`");
    }
    // 断言里出现的是**测出来的宽度**（不是只看 bool）
    for want in [
        "assert p.high_us == 30u16",
        "assert p.low_us == 120u16",
        "assert fake_waited_us() == 631u32",
        "assert fake_wait_us(0u32) == 480u32",
    ] {
        assert!(src.contains(want), "位时序断言缺一条：`{want}`");
    }
}

// ══ A3. 真机档：glue 只转发 + ELF 未定义符号 0 + `zl_delay_us` 在符号表 ═══════
const ONEWIRE_APP: &str = r#"// 1-Wire 读一次温度（Skip ROM → Convert T → 等转换 → Skip ROM → Read Scratchpad）
// 这一版的 `busy_wait_us` 在真机档落到芯片包的 `zl_delay_us`（STM32F1 = DWT）。
import "st/stm32f103c8t6" as chip
import "maxim/ds18b20" as ds

periph line: Gpio.OpenDrain on chip.pc13

state S = {
  seen: bool = false
  sp: u8[9] = 0
  crc_ok: bool = false
}

every 1s {
  let p = ds.reset(line)
  state.seen = p.seen
  if p.seen {
    ds.write_byte(line, 0xCCu8)
    ds.write_byte(line, 0x44u8)
    busy_wait_us(750_000u32)      // 12 位分辨率的转换时间上限 750ms；**远超芯片每块 1000µs 的分块上界**
    ds.write_byte(line, 0xCCu8)
    ds.write_byte(line, 0xBEu8)
    for i in 0u8..9u8 {
      state.sp[i] = ds.read_byte(line)
    }
    state.crc_ok = ds.scratch_crc_ok(state.sp)
  } else {
  }
}
"#;

#[test]
fn bare_busy_wait_calls_the_chip_delay() {
    let dir = project(
        "bare-f103",
        &[
            ("st/stm32f103c8t6", chip("stm32f103c8t6")),
            ("maxim/ds18b20", ds18b20()),
        ],
        ONEWIRE_APP,
    );
    let c = dir.join("main.c");
    let elf = dir.join("app.elf");
    let (ok, log) = sh(Command::new(zl()).current_dir(&dir).args([
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--rebuild",
        "--emit-c",
        c.to_str().unwrap(),
        "-o",
        elf.to_str().unwrap(),
        "src/main.zl",
    ]));
    assert!(
        ok,
        "真机档应当构建成功（芯片包 F103 有 zl_delay_us）：\n{log}"
    );
    let source = std::fs::read_to_string(&c).expect("读生成的 C");

    // ① glue 是**只转发**：没有算术（`us * 72` 这种才会溢出），0 与超大值都交给芯片实现
    let glue = "void zl_busy_wait_us(u32 us) { zl_delay_us(us); }";
    assert!(
        source.contains(glue),
        "生成的 C 里应有只转发的 glue `{glue}`：\n{source}"
    );
    let line = source
        .lines()
        .find(|l| l.contains("void zl_busy_wait_us("))
        .expect("找不到 glue 行");
    for forbidden in ['*', '/', '+'] {
        assert!(
            !line.contains(forbidden),
            "glue 里不许有算术（`{forbidden}`）—— 溢出只可能在芯片实现里：{line}"
        );
    }
    // 芯片包名出现在注释里（#error 那一支用的也是同一个名字）
    assert!(
        source.contains("st/stm32f103c8t6"),
        "glue 的注释应点名芯片包：\n{source}"
    );

    // ② ELF：未定义符号 0 个，`zl_delay_us` 与 `zl_busy_wait_us` 都在
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let o = zl_link::parse_elf(&bytes).expect("产物应当是 ELF");
    assert!(
        o.undefined.is_empty(),
        "真机档产物里有未定义符号（-nostdlib 下就是链接失败）：{:?}",
        o.undefined
    );
    assert!(
        o.symbols.contains_key("zl_delay_us"),
        "符号表里应有芯片包的 `zl_delay_us`（DWT 延时）：{:?}",
        o.symbols.keys().take(30).collect::<Vec<_>>()
    );
    assert!(
        o.symbols.contains_key("zl_busy_wait_us"),
        "符号表里应有语言层入口 `zl_busy_wait_us`（cgen 的 glue）"
    );
    // 芯片实现里的**分块**真的在（每块 ≤1000µs ⇒ 750_000µs 也不会溢出）
    let chip_c = std::fs::read_to_string(chip("stm32f103c8t6").join("registers.c"))
        .expect("读芯片包 registers.c");
    assert!(
        chip_c.contains("chunk = (us > 1000u) ? 1000u : us;"),
        "芯片包的分块得在（这是 `busy_wait_us(750_000)` 不溢出的依据）"
    );

    // ③ `llvm-nm -u` 独立复核（有工具才跑；没有就打印跳过原因）
    let Some(nm) = llvm_tool("llvm-nm") else {
        eprintln!("跳过 `llvm-nm -u` 复核：本机没有 llvm-nm（parse_elf 那侧已断言未定义符号为空）");
        return;
    };
    let (ok, undef) = sh(Command::new(&nm).arg("-u").arg(&elf));
    assert!(ok, "llvm-nm -u 应当成功：{undef}");
    assert!(
        undef.trim().is_empty(),
        "llvm-nm -u 应当没有任何未定义符号，实际：{undef}"
    );
    let (ok, all) = sh(Command::new(&nm).arg(&elf));
    assert!(ok, "llvm-nm 应当成功：{all}");
    for sym in ["zl_delay_us", "zl_busy_wait_us"] {
        assert!(all.contains(sym), "llvm-nm 的符号表里应有 `{sym}`：{all}");
    }
    eprintln!(
        "llvm-nm 证据：\n{}",
        all.lines()
            .filter(|l| l.contains("delay_us") || l.contains("busy_wait"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

// ══ A4. 没有实现的芯片包 ⇒ C 编译期 `#error` 点名（不是链接期缺符号）═══════════
#[test]
fn bare_missing_chip_delay_is_a_named_compile_error() {
    // 真实 `st/stm32f401ccu6` 已在 task-106 补齐 `zl_delay_us`，因此构造一份剥离
    // `zl_delay_us` 声明的最小芯片包副本，专门验证「缺驱动时必须 C 编译期 #error 点名」。
    let stub_chip = workspace_root().join("target/zl-e2e/lang-primitives-stub-nodelay");
    let _ = std::fs::remove_dir_all(&stub_chip);
    std::fs::create_dir_all(&stub_chip).expect("建 stub 芯片目录");
    let src_chip = chip("stm32f401ccu6");
    for f in [
        "zl.toml",
        "chip.toml",
        "registers.h",
        "registers.c",
        "interrupts.h",
    ] {
        let p = src_chip.join(f);
        if p.is_file() {
            std::fs::copy(&p, stub_chip.join(f)).expect("复制芯片文件");
        }
    }
    let drv = std::fs::read_to_string(src_chip.join("drivers.h")).expect("读 drivers.h");
    let stripped: String = drv
        .lines()
        .filter(|l| !l.contains("zl_delay_us"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    std::fs::write(stub_chip.join("drivers.h"), stripped).expect("写剥离后的 drivers.h");

    let dir = project(
        "bare-f401",
        &[("st/stm32f401ccu6", stub_chip)],
        r#"// 芯片包没有 zl_delay_us ⇒ 真机档用 busy_wait_us 必须在编译期被点名
import "st/stm32f401ccu6" as chip

periph line: Gpio.Output on chip.pa0

every 1s {
  busy_wait_us(480u32)
  line.toggle()
}
"#,
    );
    let c = dir.join("main.c");
    let (ok, log) = sh(Command::new(zl()).current_dir(&dir).args([
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--rebuild",
        "--emit-c",
        c.to_str().unwrap(),
        "src/main.zl",
    ]));
    assert!(!ok, "芯片包没有 zl_delay_us 时构建必须失败：\n{log}");
    let source = std::fs::read_to_string(&c).expect("生成的 C 应当已落盘（编译期才炸）");
    assert!(
        source.contains("#error"),
        "生成的 C 里应有 `#error` 指令（C 编译期点名）：\n{source}"
    );
    assert!(
        source.contains("zl_delay_us"),
        "`#error` 要点名缺的函数 `zl_delay_us`：\n{source}"
    );
    assert!(
        source.contains("st/stm32f401ccu6"),
        "`#error` 要点名是**哪个芯片包**缺实现：\n{source}"
    );
    assert!(
        log.contains("#error") && log.contains("zl_delay_us"),
        "C 编译器的报错里应当能读到 `#error` 原文（而不是 `undefined symbol`）：\n{log}"
    );
    assert!(
        !log.contains("undefined symbol"),
        "这必须是**编译期**点名，不许拖到链接期：\n{log}"
    );
}

// ══ B5. SSD1306 字库是真 const 数组：原测试逐字节过 + ELF 里能找到那串字节 ═══
#[test]
fn ssd1306_font_is_a_const_array_in_flash() {
    let pkg = ssd1306();
    let src = std::fs::read_to_string(pkg.join("src/lib.zl")).expect("读 SSD1306 源码");
    assert!(
        src.contains("pub const FONT_5X7: u8[475] = ["),
        "字库应当是 `pub const FONT_5X7: u8[475]`（95 字形 × 5 列）"
    );
    assert!(
        !src.contains("} else if ch == 0x41u8 {"),
        "字库不应该再是 95 条 `if/else`（'A' 的分支还在 ⇒ 没换成 const 数组）"
    );
    // 原 12 个测试必须仍逐字节通过（'A' = 7C 12 11 12 7C、'0' = 3E 51 49 45 3E）
    let (ok, out) =
        sh(Command::new(zl())
            .current_dir(&pkg)
            .args(["test", "src/lib.zl", "--rebuild"]));
    assert!(ok, "SSD1306 的 `zl test` 应当全过：\n{out}");
    assert!(
        out.contains("全部 12 个测试通过"),
        "应当有 12 个 test 块全过：\n{out}"
    );
    assert!(
        out.contains("[S 0x3C+W 0x40 0x7C 0x12 0x11 0x12 0x7C 0x00 P] -> Ok"),
        "写 'A' 的逐字节事务应当与改字库前**一字不差**：\n{out}"
    );
    assert!(
        out.contains("[S 0x3D+W 0x40 0x3E 0x51 0x49 0x45 0x3E 0x00 P] -> Ok"),
        "写 '0' 的逐字节事务应当与改字库前**一字不差**：\n{out}"
    );

    // 真机档：`putc('A')` 真的被调用 ⇒ 字库不会被 `--gc-sections` 回收
    let dir = project(
        "font-bare",
        &[
            ("st/stm32f103c8t6", chip("stm32f103c8t6")),
            ("solomon/ssd1306", ssd1306()),
        ],
        r#"import "st/stm32f103c8t6" as chip
import "solomon/ssd1306" as oled

periph bus: I2c.Master(speed = Fast) on chip.pb6

state S = { code: u8 = 0 }

every 100ms {
  state.code = oled.putc(bus, oled.ADDR_3C, 0x41u8)
}
"#,
    );
    let c = dir.join("main.c");
    let elf = dir.join("app.elf");
    let (ok, log) = sh(Command::new(zl()).current_dir(&dir).args([
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--rebuild",
        "--emit-c",
        c.to_str().unwrap(),
        "-o",
        elf.to_str().unwrap(),
        "src/main.zl",
    ]));
    assert!(ok, "SSD1306 的真机档应当构建成功：\n{log}");
    let source = std::fs::read_to_string(&c).expect("读生成的 C");
    // 常量名带**模块前缀**（cgen 的 `const_name`：`ZL_CONST_<模块>__<名字>`）
    let font_sym = "ZL_CONST_solomon_ssd1306__FONT_5X7";
    assert!(
        source.contains(&format!("static const u8 {font_sym}[475] = {{")),
        "字库应当是 C 的 `static const` 数组（进 Flash / .rodata）：\n{source}"
    );
    // 'A' = FONT_5X7[(0x41-0x20)*5 = 165 .. 170) = 7C 12 11 12 7C
    let got = symbol_bytes(&elf, &[font_sym], 475).expect("ELF 里应有字库符号的字节");
    assert_eq!(got.len(), 475, "字库应当是 475 字节");
    assert_eq!(
        &got[165..170],
        &[0x7C, 0x12, 0x11, 0x12, 0x7C],
        "'A' 的 5 列字节必须一字不差（7C 12 11 12 7C）"
    );
    assert_eq!(
        &got[16 * 5..16 * 5 + 5],
        &[0x3E, 0x51, 0x49, 0x45, 0x3E],
        "'0' 的 5 列字节必须一字不差（3E 51 49 45 3E）"
    );

    // `.rodata` 证据（目标文件里那一段就是编译器给的只读数据段）
    if let Some(objdump) = llvm_tool("llvm-objdump") {
        let obj = build_dir(&dir).join("main.c.o");
        let (ok, dump) = sh(Command::new(&objdump).args(["-h"]).arg(&obj));
        assert!(ok, "llvm-objdump -h 应当成功：{dump}");
        assert!(
            dump.contains(&format!(".rodata.{font_sym}")),
            "目标文件里应有 `.rodata.ZL_CONST_FONT_5X7`（const ⇒ 只读数据）：\n{dump}"
        );
        let (ok, bytes) = sh(Command::new(&objdump)
            .args(["-s", "-j", &format!(".rodata.{font_sym}")])
            .arg(&obj));
        assert!(ok, "llvm-objdump -s 应当成功：{bytes}");
        // objdump 每 4 字节一组，'A' 的起点（偏移 165）可能落在组中间 ⇒ 去掉空白再找
        let flat: String = bytes.chars().filter(|c| !c.is_whitespace()).collect();
        assert!(
            flat.contains("7c1211127c"),
            "`.rodata` 里应当能直接看到 'A' 的 5 个字节 `7c 12 11 12 7c`：\n{bytes}"
        );
        assert!(
            flat.contains("3e5149453e"),
            "`.rodata` 里应当能直接看到 '0' 的 5 个字节 `3e 51 49 45 3e`：\n{bytes}"
        );
        eprintln!("llvm-objdump 证据（.rodata）：\n{bytes}");
    } else {
        eprintln!(
            "跳过 `llvm-objdump` 的 .rodata 证据：本机没有 llvm-objdump（ELF 符号字节已断言）"
        );
    }
}

// ══ B6. const 数组：宿主档内容断言 + 真机档 `.rodata` 字节 ═════════════════════
#[test]
fn const_array_content_is_assertable_and_lands_in_rodata() {
    let dir = workspace_root().join("target/zl-e2e/lang-primitives-const");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("const.zl"),
        r#"// 5×7 字库的迷你版：顶层 `pub const` 定长数组（语法就是已有的数组字面量）
pub const FONT: u8[10] = [
  0x7Cu8, 0x12u8, 0x11u8, 0x12u8, 0x7Cu8,
  0x3Eu8, 0x51u8, 0x49u8, 0x45u8, 0x3Eu8,
]
pub const BYTES: u8[3] = [0u8, 127u8, 255u8]

test "const 数组：大小/内容在宿主档可断言" {
  assert FONT[0] == 0x7Cu8
  assert FONT[4] == 0x7Cu8
  assert FONT[5] == 0x3Eu8
  assert FONT[9] == 0x3Eu8
  assert BYTES[1] == 127u8
  assert BYTES[2] == 255u8
  // 数组本身可下标遍历（`FONT` 的类型是 `u8[10]`）
  let sum: u32 = 0u32
  for i in 0u8..10u8 {
    sum = sum + (FONT[i] as u32)
  }
  assert sum == 0x7Cu32 + 0x12u32 + 0x11u32 + 0x12u32 + 0x7Cu32 + 0x3Eu32 + 0x51u32 + 0x49u32 + 0x45u32 + 0x3Eu32
}
"#,
    )
    .expect("写 const.zl");
    let (ok, out) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "const.zl"]));
    assert!(ok, "const 数组的宿主档断言应当全过：\n{out}");
    assert!(
        out.contains("全部 1 个测试通过"),
        "应当有 1 个 test 块：\n{out}"
    );

    // 真机档：`.rodata`（目标文件）里就是那串字节
    let proj = project(
        "const-bare",
        &[("st/stm32f103c8t6", chip("stm32f103c8t6"))],
        r#"import "st/stm32f103c8t6" as chip

pub const FONT: u8[10] = [
  0x7Cu8, 0x12u8, 0x11u8, 0x12u8, 0x7Cu8,
  0x3Eu8, 0x51u8, 0x49u8, 0x45u8, 0x3Eu8,
]

periph led: Gpio.Output on chip.pc13

state S = { code: u8 = 0 }

every 100ms {
  for i in 0u8..10u8 {
    if FONT[i] == 0x7Cu8 {
      led.toggle()
    } else {
    }
  }
  state.code = FONT[0]
}
"#,
    );
    let c = proj.join("main.c");
    let elf = proj.join("app.elf");
    let (ok, log) = sh(Command::new(zl()).current_dir(&proj).args([
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--rebuild",
        "--emit-c",
        c.to_str().unwrap(),
        "-o",
        elf.to_str().unwrap(),
        "src/main.zl",
    ]));
    assert!(ok, "const 数组的真机档应当构建成功：\n{log}");
    let source = std::fs::read_to_string(&c).expect("读生成的 C");
    assert!(
        source.contains("static const u8 ZL_CONST_FONT[10] = {"),
        "const 数组应当生成 `static const u8 …[10]`：\n{source}"
    );
    let got = symbol_bytes(&elf, &["ZL_CONST_FONT"], 10).expect("ELF 里应有常量数组的字节");
    assert_eq!(
        got,
        vec![0x7C, 0x12, 0x11, 0x12, 0x7C, 0x3E, 0x51, 0x49, 0x45, 0x3E],
        "ELF 里的 10 个字节必须与源码一致"
    );
    if let Some(objdump) = llvm_tool("llvm-objdump") {
        let obj = build_dir(&proj).join("main.c.o");
        let (ok, dump) = sh(Command::new(&objdump).args(["-h"]).arg(&obj));
        assert!(ok, "llvm-objdump -h 应当成功：{dump}");
        assert!(
            dump.contains(".rodata.ZL_CONST_FONT"),
            "const 数组应在 `.rodata.*` 段（只读数据、进 Flash）：\n{dump}"
        );
    }
}

// ══ B7. 不合法形态：点名报错（长度 / 越界 / 非常量元素 / 非字面量）═══════════
#[test]
fn const_array_illegal_forms_are_named() {
    let dir = workspace_root().join("target/zl-e2e/lang-primitives-bad");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");

    // ① 长度不符：报 E3001，两边长度都写出来
    let p = dir.join("len.zl");
    std::fs::write(
        &p,
        "pub const A: u8[3] = [1u8, 2u8]\n\ntest \"x\" { assert A[0] == 1u8 }\n",
    )
    .expect("写");
    let (ok, out) = sh(Command::new(zl()).args(["check", p.to_str().unwrap()]));
    assert!(!ok, "长度不符应当编译失败：{out}");
    assert!(out.contains("error[E3001]"), "长度不符应报 E3001：{out}");
    assert!(
        out.contains("u8[3]") && out.contains("u8[2]"),
        "报错要点名两边的长度：{out}"
    );

    // ② 常量下标越界：报 E4002（带 value/len）
    let p = dir.join("oob.zl");
    std::fs::write(
        &p,
        "pub const A: u8[3] = [1u8, 2u8, 3u8]\n\ntest \"x\" { assert A[3] == 1u8 }\n",
    )
    .expect("写");
    let (ok, out) = sh(Command::new(zl()).args(["check", p.to_str().unwrap()]));
    assert!(!ok, "越界下标应当编译失败：{out}");
    assert!(out.contains("error[E4002]"), "越界应报 E4002：{out}");
    assert!(
        out.contains("数组下标越界") && out.contains("value=3"),
        "报错要点名越界值：{out}"
    );

    // ③ 元素非常量：报 E8002，点名是**第几个**元素
    let p = dir.join("expr.zl");
    std::fs::write(
        &p,
        "pub const A: u8[3] = [1u8, 2u8, 1u8 + 2u8]\n\ntest \"x\" { assert A[0] == 1u8 }\n",
    )
    .expect("写");
    let (ok, out) = sh(Command::new(zl()).args(["build", p.to_str().unwrap()]));
    assert!(!ok, "元素非常量应当编译失败：{out}");
    assert!(
        out.contains("error[E8002]") && out.contains("数组常量的第 2 个元素不是编译期常量"),
        "报错要点名是第几个元素不是常量：{out}"
    );

    // ④ 值不是数组字面量：报 E8002 并给出写法（不许静默当成别的东西）
    let p = dir.join("notlit.zl");
    std::fs::write(
        &p,
        "pub const A: u8[2] = [1u8, 2u8]\npub const B: u8[2] = A\n\ntest \"x\" { assert B[0] == 1u8 }\n",
    )
    .expect("写");
    let (ok, out) = sh(Command::new(zl()).args(["build", p.to_str().unwrap()]));
    assert!(
        !ok,
        "`const B: u8[2] = A` 应当编译失败（数组常量只接受字面量）：{out}"
    );
    assert!(
        out.contains("数组常量的值必须是数组字面量"),
        "报错要说清写法（`[…]`）：{out}"
    );
}
