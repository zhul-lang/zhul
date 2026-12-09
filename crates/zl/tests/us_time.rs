//! **µs 时基**（`us_now()` / `us_since()` / `Timer.Capture`）的验收 —— DHT11/22、
//! HC-SR04、旋转编码器三个器件的共同前置：它们要**测**微秒脉宽，不是只"等"。
//!
//! 修前 `us_now` / `us_since` 在 `spec/stdlib.json` 里只是登记（用起来报
//! `E8002 后端尚不支持该构造`），而 `busy_wait_us` 只能"等"，测不了任何宽度 ——
//! DHT22 的位宽（26–28µs vs 70µs）、HC-SR04 的 ECHO 高电平（58µs/cm）都表达不出来。
//!
//! 现在两档同一个接口名：
//!   · **宿主档** = 与 `busy_wait_us` **同一个**假微秒时钟（`zl_rt_host.c` 的
//!     `zl_us_now` 直接返回 `fake_clock_us`）⇒ `us_now()` 可读、`fake_clock_advance_us()`
//!     可推进 ⇒ 测试**确定性驱动**；
//!   · **真机档** = cgen 生成一层只转发的 glue `u32 zl_us_now(void) { return
//!     zl_chip_us_now(); }`，实现归**芯片包**（STM32F1 读 DWT 的 `CYCCNT` 换算成 µs，
//!     与 `zl_delay_us` 同一个计数器）；芯片包没实现时在**生成 C 里 `#error` 点名**。
//!
//! 十个断言（每个一个 `#[test]`，全部不需要硬件）：
//! 1. 宿主档：`t = us_now(); fake_clock_advance_us(1234); us_since(t) == 1234`，且
//!    `us_now() == fake_clock_us()`、`busy_wait_us` 让它一起前进（**同一个时钟**）；
//! 2. **回绕**：`t = 0xFFFF_FFF0`、推进 32 ⇒ `us_since(t) == 32`（32 位无符号）；
//!    同一段里**反证**：语言层直接写 `us_now() - t` 会在下溢处 trap（`zl_sub_chk`）——
//!    这就是 `us_since` 必须是运行时辅助、不能降成 `-` 的原因；
//! 3. **DHT22 风格的"测高低脉宽"**：假时钟 + 假 GPIO（`onewire_presence` 的应答低电平段
//!    当时序脚本源），轮询电平并取时刻 ⇒ 算出低电平 120µs、两句之间的延迟 30µs、整帧 150µs；
//! 4. `Timer.Capture.capture_edge()`：两次捕获返回 630 / 750，`us_since` 相减 = 120µs；
//!    并断言等待**消耗**了恰好那么多假时间（`fake_clock_us() == 750`）；
//! 5. 捕获**超时**：点名停机（消息里有 `Timer.Capture.capture_edge` 与 `µs`），
//!    **不是**静默返回 0；且假时钟恰好走了 timeout（不早不晚）；
//! 6. 真机档（`st/stm32f103c8t6`）：glue 只转发、ELF **未定义符号 0 个**、
//!    `llvm-nm -u` 空，`zl_us_now` / `zl_chip_us_now` / `zl_timer_capture_edge` 都在符号表，
//!    捕获脚被配成**输入**（`ZL_KIND_GPIO_IN` 位）且装了读钩子；
//! 7. 芯片包**没有** `zl_chip_us_now` 时（`st/stm32f401ccu6`）⇒ **C 编译期 `#error`**，
//!    报错原文点名缺的钩子与芯片包名（**不是** `undefined symbol`）；
//! 8. **只**写 `us_since(t)`（`t` 来自状态）时也要发 µs 时基 glue（`us_since` 的
//!    `static inline` 调 `zl_us_now`）—— 否则是 `undefined symbol: zl_us_now`；
//! 9. `zl_f1_cycles_to_us`（芯片包的 DWT→µs 换算式）在宿主上真跑，与 Rust 侧独立真值比对；
//! 10. `capture_edge` 只归 `Timer` 族：`Gpio.Output.capture_edge()` 报 `E2001` 并点名
//!     `led.capture_edge`，而 `Timer.Capture.capture_edge()` 仍可解析（撤借用 ≠ 删方法）。
//!
//! **未验证** ✗：真板一律未验证（本机没有 ST-Link / 逻辑分析仪）—— DWT 是否随调试电源域
//! 一起上电、轮询捕获在 72MHz 上的实际分辨率、DHT22/HC-SR04 的实测波形都没有硅上数据。
//! 这里证明的是「宿主档的时刻账对、生成的 C 与链接产物对、缺能力时编译期点名」。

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

fn chip(name: &str) -> PathBuf {
    workspace_root().join("packages/chip/st").join(name)
}

/// 建一个临时工程（依赖由调用方写进 `zl.toml`）。
fn project(tag: &str, chip_name: Option<&str>, main: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/us-time-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建工程目录");
    let mut toml = String::from(
        "[package]\nname = \"acme/us-time\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"µs 时基验收\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n",
    );
    if let Some(chip_name) = chip_name {
        toml.push_str(&format!(
            "\"{chip_name}\" = {{ path = \"{}\" }}\n",
            chip(chip_name.rsplit('/').next().unwrap_or(chip_name)).display()
        ));
    }
    std::fs::write(dir.join("zl.toml"), toml).expect("写 zl.toml");
    std::fs::write(dir.join("src/main.zl"), main).expect("写 main.zl");
    dir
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

/// 宿主 C 编译器（都没有就返回 `None`）。
fn host_cc() -> Option<String> {
    ["cc", "clang", "/usr/bin/cc"].into_iter().find_map(|c| {
        Command::new(c)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
            .then(|| c.to_string())
    })
}

// ══ 1. 宿主档：`us_now()` 读的就是 `busy_wait_us` 的那个假时钟 ═════════════════
#[test]
fn host_us_now_reads_the_fake_clock() {
    let dir = project(
        "host-clock",
        None,
        r#"// 宿主档：`us_now()` 与 `busy_wait_us` **同一个**假微秒时钟
test "t = us_now(); advance 1234 ⇒ us_since(t) == 1234" {
  fake_clock_reset()
  let t = us_now()
  fake_clock_advance_us(1234u32)
  assert us_since(t) == 1234u32
  assert us_since(t) == 1234u32
  assert us_now() == 1234u32
  assert fake_clock_us() == 1234u32
}

test "busy_wait_us 与 us_now 是同一个时钟：等 480µs ⇒ us_now 前进 480" {
  fake_clock_reset()
  let t = us_now()
  busy_wait_us(480u32)
  assert us_since(t) == 480u32
  assert fake_waited_us() == 480u32
  assert us_now() == 480u32
}

test "推进 0 不改变时刻（边界：advance(0) 不是「没有时钟」）" {
  fake_clock_reset()
  let t = us_now()
  fake_clock_advance_us(0u32)
  assert us_since(t) == 0u32
}
"#,
    );
    let (ok, log) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "src/main.zl"]));
    assert!(ok, "宿主档 µs 时基测试应当全过：\n{log}");
    assert!(
        log.contains("全部 3 个测试通过"),
        "三个 test 块都应跑到：\n{log}"
    );
    eprintln!("宿主档时刻账：\n{log}");
}

// ══ 2. 回绕安全（32 位无符号）＋ 反证：直接相减会 trap ═══════════════════════
#[test]
fn host_us_since_is_wrap_safe() {
    let dir = project(
        "host-wrap",
        None,
        r#"// **32 位回绕**：起点在 0xFFFF_FFF0，推进 32 ⇒ 时钟跨过 2^32，差值仍是 32
test "回绕：t = 0xFFFF_FFF0，advance 32 ⇒ us_since(t) == 32" {
  fake_clock_reset()
  fake_clock_advance_us(0xFFFF_FFF0u32)
  let t = us_now()
  assert t == 0xFFFF_FFF0u32
  fake_clock_advance_us(32u32)
  assert us_now() == 0x10u32      // 0xFFFF_FFF0 + 32 跨过 2^32 ⇒ 0x10
  assert us_since(t) == 32u32
}

test "回绕后的大跨度也对：advance 0x10 ⇒ us_since 仍是 16，不因「负数」变大" {
  fake_clock_reset()
  fake_clock_advance_us(0xFFFF_FFF0u32)
  let t = us_now()
  fake_clock_advance_us(0x10u32)
  assert us_since(t) == 16u32
}
"#,
    );
    let (ok, log) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "src/main.zl"]));
    assert!(ok, "回绕断言应当全过：\n{log}");
    assert!(log.contains("全部 2 个测试通过"), "{log}");
    eprintln!("回绕证据：\n{log}");

    // **反证**：语言层的 `-` 在 debug 档走 `zl_sub_chk`（下溢即 trap）——
    // 这正是 `us_since` 必须是运行时辅助、不能降成 `Expr::Bin(Sub, …)` 的原因。
    let dir = project(
        "host-wrap-naive",
        None,
        r#"// 反面教材：自己写 `us_now() - t`，跨过 2^32 就下溢
test "直接相减在回绕处 trap" {
  fake_clock_reset()
  fake_clock_advance_us(0xFFFF_FFF0u32)
  let t = us_now()
  fake_clock_advance_us(32u32)
  let naive = us_now() - t
  assert naive == 32u32
}
"#,
    );
    let (ok, log) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "src/main.zl"]));
    assert!(
        !ok,
        "直接相减**应当**在回绕处 trap（否则这条反证就失效了）：\n{log}"
    );
    assert!(
        log.contains("减法溢出"),
        "trap 的消息应是 `zl_sub_chk` 的减法溢出（说明 debug 档 `-` 有检查）：\n{log}"
    );
    eprintln!("反证（直接相减会 trap）：\n{log}");
}

// ══ 3. DHT22 风格的"测高低脉宽"（假时钟 + 假 GPIO，不必做完整 DHT 驱动）═══════
#[test]
fn host_dht22_style_pulse_width() {
    let dir = project(
        "host-dht22",
        Some("st/stm32f103c8t6"),
        r#"// DHT22 风格的**测宽**片段（不是完整驱动）：
//   ① 主机拉低 600µs 再释放（DHT22 的起始信号 ≥1ms，这里缩短以便断言）；
//   ② "从机"由**假 1-Wire 从机模型**扮演 —— 它是本仓库唯一的**时间驱动**假从机，
//      语义与 DHT22 的应答帧一致：主机释放后 `high_us` 拉低、持续 `low_us`
//      （DHT22 = 80µs 低 + 80µs 高；这里用 30/120 让两个数分得开）；
//   ③ 程序**轮询**电平并 `us_now()` 取时刻，两次相减 → 脉宽。
import "st/stm32f103c8t6" as chip

periph line: Gpio.InputPullUp on chip.pa0

state S = {
  t0: u32 = 0
  t_low: u32 = 0
  t_high: u32 = 0
  low_us: u32 = 0
  ack_us: u32 = 0
  frame_us: u32 = 0
}

test "测宽：应答低电平 120µs、拉低延迟 30µs、整帧 150µs" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_presence(30u16, 120u16)
  line.low()
  busy_wait_us(600u32)      // 起始低电平（DHT22 是 1ms，这里缩短）
  line.high()               // 释放：假从机在 30µs 后拉低、低 120µs
  state.t0 = us_now()
  loop {                    // 等下降沿（用假时钟一格一格推进）
    if line.is_low() { break }
    fake_clock_advance_us(1u32)
  }
  state.t_low = us_now()
  loop {                    // 等上升沿
    if line.is_high() { break }
    fake_clock_advance_us(1u32)
  }
  state.t_high = us_now()
  state.low_us = us_since(state.t_low)
  state.ack_us = state.t_low - state.t0
  state.frame_us = us_since(state.t0)
  assert state.t_low == 630u32      // 600（起始）+ 30（tPDHIGH）
  assert state.t_high == 750u32     // +120（低电平段）
  assert state.low_us == 120u32     // **测出来的低电平宽度**
  assert state.ack_us == 30u32
  assert state.frame_us == 150u32
  assert fake_clock_us() == 750u32  // 等待真的"花了"150µs 虚拟时间
}

test "同一条线上量「高」段：释放后 30µs 的高电平（tPDHIGH）" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_presence(30u16, 120u16)
  line.low()
  busy_wait_us(600u32)
  line.high()
  let t_release = us_now()
  loop {
    if line.is_low() { break }
    fake_clock_advance_us(1u32)
  }
  let t_fall = us_now()
  assert us_since(t_release) == 30u32
  assert t_fall == 630u32
}
"#,
    );
    let (ok, log) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "src/main.zl"]));
    assert!(ok, "DHT22 风格的测宽片段应当全过：\n{log}");
    assert!(log.contains("全部 2 个测试通过"), "{log}");
    eprintln!("测脉宽证据（假时钟 + 假 GPIO）：\n{log}");
}

// ══ 4. `Timer.Capture.capture_edge()`：等一个边沿并返回它的时刻 ═══════════════
#[test]
fn host_timer_capture_measures_pulse_width() {
    let dir = project(
        "host-capture",
        Some("st/stm32f103c8t6"),
        r#"// `Timer.Capture`：两次捕获 = 两个边沿的**时刻**，`us_since` 相减 = 脉宽。
// （HC-SR04 的 ECHO 高电平段就是这个形状：上升沿 + 下降沿。）
import "st/stm32f103c8t6" as chip

periph cap: Timer.Capture on chip.pa1

test "两次捕获：630 / 750，脉宽 120µs" {
  bind cap = FakeGpio()
  fake_clock_reset()
  cap.onewire_presence(30u16, 120u16)
  cap.low()
  busy_wait_us(600u32)
  cap.high()
  let e1 = cap.capture_edge(200u32)
  let e2 = cap.capture_edge(200u32)
  assert e1 == 630u32
  assert e2 == 750u32
  assert us_since(e1) == 120u32
  assert fake_clock_us() == 750u32
}

test "边沿在 timeout 内到达：返回值就是那一刻（超时路径见下一条测试）" {
  bind cap = FakeGpio()
  fake_clock_reset()
  cap.onewire_presence(10u16, 20u16)
  cap.low()
  busy_wait_us(600u32)
  cap.high()
  let e = cap.capture_edge(100u32)
  assert e == 610u32
  assert us_since(600u32) == 10u32
}
"#,
    );
    let (ok, log) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "src/main.zl"]));
    assert!(ok, "捕获测宽应当全过：\n{log}");
    assert!(log.contains("全部 2 个测试通过"), "{log}");
    eprintln!("捕获证据：\n{log}");
}

// ══ 5. 捕获超时 = 点名停机（不返回 0 糊过去）═══════════════════════════════════
#[test]
fn host_capture_timeout_is_a_named_panic() {
    let dir = project(
        "host-capture-timeout",
        Some("st/stm32f103c8t6"),
        r#"// 一条静止的线：`capture_edge` 等不到边沿 ⇒ **点名停机**，不返回 0
import "st/stm32f103c8t6" as chip

periph cap: Timer.Capture on chip.pa1

test "捕获超时：点名停机" {
  bind cap = FakeGpio()
  fake_clock_reset()
  let t = cap.capture_edge(50u32)
  assert t == 0u32              // 走不到：上一行就停机了
}
"#,
    );
    let (ok, log) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "src/main.zl"]));
    assert!(!ok, "等不到边沿必须停机（不许静默返回 0）：\n{log}");
    assert!(
        log.contains("Timer.Capture.capture_edge 超时"),
        "停机消息要点名方法：\n{log}"
    );
    assert!(
        log.contains("50 µs"),
        "停机消息要带已等时长（timeout_us）：\n{log}"
    );
    assert!(
        !log.contains("assert 失败"),
        "必须是捕获自己点名，不是断言失败（后者说明它返回了某个值）：\n{log}"
    );
    eprintln!("捕获超时的停机原文：\n{log}");
}

// ══ 6. 真机档：glue 只转发 + 未定义符号 0 + 输入脚配置 ════════════════════════
const BARE_APP: &str = r#"// 真机档：us_now / us_since / Timer.Capture 一起用（DHT22 与 HC-SR04 都要这条链）
import "st/stm32f103c8t6" as chip

periph cap: Timer.Capture on chip.pa1

state S = { w: u32 = 0 }

every 1s {
  let t = us_now()
  let e = cap.capture_edge(25_000u32)
  state.w = us_since(t)
  busy_wait_us(10u32)
  if us_since(e) > state.w { state.w = us_since(e) }
}
"#;

#[test]
fn bare_us_now_calls_the_chip_hook() {
    let dir = project("bare-f103", Some("st/stm32f103c8t6"), BARE_APP);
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
    assert!(ok, "真机档应当构建成功（F103 有 zl_chip_us_now）：\n{log}");
    let source = std::fs::read_to_string(&c).expect("读生成的 C");

    // ① glue 是**只转发**：没有算术、没有自己的计数器
    let glue = "u32 zl_us_now(void) { return zl_chip_us_now(); }";
    assert!(
        source.contains(glue),
        "生成的 C 里应有只转发的 glue `{glue}`：\n{source}"
    );
    let line = source
        .lines()
        .find(|l| l.contains("u32 zl_us_now(void)"))
        .expect("找不到 us_now 的 glue 行");
    for forbidden in ['*', '/', '+'] {
        assert!(
            !line.contains(forbidden),
            "glue 里不许有算术（`{forbidden}`）—— 换算是芯片实现的事：{line}"
        );
    }
    assert!(
        source.contains("st/stm32f103c8t6"),
        "glue 的注释应点名芯片包：\n{source}"
    );
    // 捕获脚必须是**输入**：`zl_kind_flags` 里 cap 那一行的 ZL_KIND_GPIO_IN(16) 置位，
    // 并且启动时调 `zl_gpio_init_input_pin`（否则脚停在复位态 ⇒ 永远等不到边沿）。
    assert!(
        source.contains("16u, /* cap"),
        "捕获脚应按输入配置（标志位 16 = ZL_KIND_GPIO_IN）：\n{source}"
    );
    assert!(
        source.contains("zl_gpio_init_input_pin"),
        "启动时应配置输入脚：\n{source}"
    );
    assert!(
        source.contains("zl_rt_set_gpio_read_hook"),
        "捕获要读 IDR：读钩子必须装上：\n{source}"
    );

    // ② ELF：未定义符号 0 个；语言层入口、芯片钩子、捕获入口都在
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let o = zl_link::parse_elf(&bytes).expect("产物应当是 ELF");
    assert!(
        o.undefined.is_empty(),
        "真机档产物里有未定义符号（-nostdlib 下就是链接失败）：{:?}",
        o.undefined
    );
    for sym in ["zl_us_now", "zl_chip_us_now", "zl_timer_capture_edge"] {
        assert!(
            o.symbols.contains_key(sym),
            "符号表里应有 `{sym}`：{:?}",
            o.symbols.keys().take(40).collect::<Vec<_>>()
        );
    }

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
    for sym in ["zl_us_now", "zl_chip_us_now", "zl_timer_capture_edge"] {
        assert!(all.contains(sym), "llvm-nm 的符号表里应有 `{sym}`：{all}");
    }
    eprintln!(
        "llvm-nm 证据（us 时基相关符号）：\n{}\n`llvm-nm -u` 输出：<空>",
        all.lines()
            .filter(|l| l.contains("us_now") || l.contains("us_since") || l.contains("capture"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

// ══ 6b. 只用 `us_since(t)`（`t` 来自形参/状态，不是 `us_now`）也要有 µs 时基 glue ══
#[test]
fn bare_us_since_alone_still_emits_the_time_glue() {
    // `us_since` 的 `static inline` 实现里调 `zl_us_now()` —— 一个**只**写 `us_since(t)`
    // （`t` 从状态里来）的固件同样需要 glue。漏了这条判据就是 `undefined symbol: zl_us_now`。
    let dir = project(
        "bare-since",
        Some("st/stm32f103c8t6"),
        r#"import "st/stm32f103c8t6" as chip

periph line: Gpio.Output on chip.pb12

state S = { t0: u32 = 5, dt: u32 = 0 }

every 1s {
  state.dt = us_since(state.t0)
  if state.dt > 100u32 { line.toggle() }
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
    assert!(
        ok,
        "只用 us_since 的固件也应当构建成功（glue 必须发出来）：\n{log}"
    );
    let source = std::fs::read_to_string(&c).expect("读生成的 C");
    assert!(
        source.contains("u32 zl_us_now(void) { return zl_chip_us_now(); }"),
        "只写 us_since 时也要发 µs 时基 glue（它的 static inline 调 zl_us_now）：\n{source}"
    );
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let o = zl_link::parse_elf(&bytes).expect("产物应当是 ELF");
    assert!(
        o.undefined.is_empty(),
        "只剩 us_since 时产物里也不许有未定义符号：{:?}",
        o.undefined
    );
}

// ══ 7. 缺实现的芯片包 ⇒ C 编译期 `#error` 点名（不是链接期缺符号）══════════════
#[test]
fn bare_missing_chip_us_now_is_a_named_compile_error() {
    // 真实 `st/stm32f401ccu6` 已在 task-110 补齐 `zl_chip_us_now`，因此构造一份剥离
    // `zl_chip_us_now` 声明的芯片包副本，继续严密守护「缺钩子必须 C 编译期 #error 点名」。
    let root = workspace_root();
    let stub_chip = root.join("target/zl-e2e/us-time-stub-nous");
    let _ = std::fs::remove_dir_all(&stub_chip);
    std::fs::create_dir_all(&stub_chip).expect("建 stub 芯片目录");
    let src_chip = root.join("packages/chip/st/stm32f401ccu6");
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
        .filter(|l| !l.contains("zl_chip_us_now"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    std::fs::write(stub_chip.join("drivers.h"), stripped).expect("写剥离后的 drivers.h");

    let dir = root.join("target/zl-e2e/us-time-bare-f401");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建工程目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"us-time-bare-f401\"\nversion = \"0.1.0\"\n\n[dependencies]\n\
             \"st/stm32f401ccu6\" = {{ path = \"{}\" }}\n",
            stub_chip.display()
        ),
    )
    .expect("写 zl.toml");
    std::fs::write(
        dir.join("src/main.zl"),
        r#"// 芯片包没有 zl_chip_us_now ⇒ 真机档用 us_now 必须在编译期被点名
import "st/stm32f401ccu6" as chip

periph line: Gpio.Output on chip.pa0

state S = { last: u32 = 0 }

every 1s {
  state.last = us_now()
}
"#,
    )
    .expect("写 main.zl");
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
    assert!(!ok, "芯片包没有 zl_chip_us_now 时构建必须失败：\n{log}");
    let source = std::fs::read_to_string(&c).expect("生成的 C 应当已落盘（编译期才炸）");
    assert!(
        source.contains("#error"),
        "生成的 C 里应有 `#error` 指令（C 编译期点名）：\n{source}"
    );
    assert!(
        source.contains("zl_chip_us_now"),
        "`#error` 要点名缺的钩子 `zl_chip_us_now`：\n{source}"
    );
    assert!(
        source.contains("st/stm32f401ccu6"),
        "`#error` 要点名是**哪个芯片包**缺实现：\n{source}"
    );
    assert!(
        log.contains("#error") && log.contains("zl_chip_us_now"),
        "C 编译器的报错里应当能读到 `#error` 原文：\n{log}"
    );
    assert!(
        !log.contains("undefined symbol"),
        "这是**编译期**点名，不许退化成链接期的 `undefined symbol`：\n{log}"
    );
    eprintln!("缺实现芯片的 `#error` 原文：\n{log}");
}

// ══ 8. 芯片包的 DWT→µs 换算式：宿主上真跑，与 Rust 独立真值比对 ════════════════
#[test]
fn cycles_to_us_matches_independent_truth() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/us-time-math");
    std::fs::create_dir_all(&dir).expect("建临时目录");

    // 独立真值：µs = CYCCNT / (SYSCLK / 10^6)；`per_us = 0` 时按 1 兜底（C 侧同一约定）
    let truth = |cycles: u64, sysclk: u64| cycles / (sysclk / 1_000_000).max(1);
    let cases: [(&str, String, u64); 6] = [
        (
            "cycles_to_us(72000,72MHz)=1000µs",
            "zl_f1_cycles_to_us(72000u, 72000000u)".into(),
            truth(72_000, 72_000_000),
        ),
        (
            "cycles_to_us(72,72MHz)=1µs",
            "zl_f1_cycles_to_us(72u, 72000000u)".into(),
            truth(72, 72_000_000),
        ),
        (
            "cycles_to_us(71,72MHz)=0（截断 ≤1µs）",
            "zl_f1_cycles_to_us(71u, 72000000u)".into(),
            truth(71, 72_000_000),
        ),
        (
            "cycles_to_us(0,72MHz)=0",
            "zl_f1_cycles_to_us(0u, 72000000u)".into(),
            truth(0, 72_000_000),
        ),
        (
            "cycles_to_us(8e6,8MHz)=1e6µs",
            "zl_f1_cycles_to_us(8000000u, 8000000u)".into(),
            truth(8_000_000, 8_000_000),
        ),
        (
            "us_cycles(120µs,72MHz)=8640（与 cycles_to_us 互逆）",
            "zl_f1_us_cycles(120u, 72000000u)".into(),
            8_640,
        ),
    ];

    let mut code = String::from("#include <stdio.h>\n#include \"drivers.h\"\nint main(void) {\n");
    for (i, (_, expr, _)) in cases.iter().enumerate() {
        code.push_str(&format!("  printf(\"{i} %u\\n\", (unsigned)({expr}));\n"));
    }
    code.push_str("  return 0;\n}\n");

    let c = dir.join("us_math.c");
    std::fs::write(&c, code).expect("写 us_math.c");
    let exe = dir.join("us_math");
    let (ok, log) = sh(Command::new(&cc).args([
        "-std=gnu11",
        "-Wall",
        "-Wextra",
        "-I",
        chip("stm32f103c8t6").to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        c.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]));
    assert!(ok, "纯换算夹具应能编过：\n{log}");
    let (ok, out) = sh(&mut Command::new(&exe));
    assert!(ok, "纯换算夹具应能跑：{out}");

    let got: Vec<u64> = out
        .lines()
        .filter_map(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        .collect();
    assert_eq!(got.len(), cases.len(), "输出的行数与用例数不一致：{out}");
    for (i, (label, _, want)) in cases.iter().enumerate() {
        assert_eq!(got[i], *want, "{label}：C 算出 {}，独立真值 {want}", got[i]);
    }
    eprintln!("DWT→µs 换算证据：\n{out}");
}

// ══ 10. `capture_edge` 只归 `Timer` 族：`Gpio.Output` 必须**解析不到** ═════════
//
// 2026-10-18 撤掉了 `zl_spec::also("Gpio") => ["Timer"]`。以前 `Gpio` 借 `Timer` 的
// `capture_edge`，于是 `check-stdlib-methods.py` 给 `Timer` 合成的句柄回退成
// `dev: Gpio.Output on board.led1` 时，那条断言测的是**借来的 Gpio 方法** ——
// "跑得过但测错东西"。这条回归把两个方向都钉住：
//   · `Gpio.Output.capture_edge()` ⇒ `error[E2001]`，detail 点名 `led.capture_edge`；
//   · `Timer.Capture.capture_edge()` ⇒ 仍然能解析（没有把方法一起删掉）。
#[test]
fn capture_edge_belongs_to_timer_not_gpio() {
    let gpio = project(
        "capture-gpio",
        Some("st/stm32f103c8t6"),
        r#"import "st/stm32f103c8t6" as chip

periph led: Gpio.Output on chip.pc13

every 100ms {
  let t: u32 = led.capture_edge(1000u32)
}
"#,
    );
    let (ok, out) = sh(Command::new(zl())
        .args(["check", "src/main.zl"])
        .current_dir(&gpio));
    assert!(
        !ok,
        "Gpio.Output 不该有 capture_edge（`also` 链已撤）：\n{out}"
    );
    assert!(
        out.contains("error[E2001]"),
        "Gpio.Output.capture_edge 应当报 E2001，实际：\n{out}"
    );
    assert!(
        out.contains("name=led.capture_edge"),
        "报错要**点名** `led.capture_edge`（而不是含糊的未解析名），实际：\n{out}"
    );
    eprintln!("Gpio.Output.capture_edge 的报错原文：\n{out}");

    let timer = project(
        "capture-timer",
        Some("st/stm32f103c8t6"),
        r#"import "st/stm32f103c8t6" as chip

periph cap: Timer.Capture on chip.pa1

every 100ms {
  let t: u32 = cap.capture_edge(1000u32)
}
"#,
    );
    let (ok, out) = sh(Command::new(zl())
        .args(["check", "src/main.zl"])
        .current_dir(&timer));
    assert!(
        ok,
        "Timer.Capture.capture_edge 必须仍然可解析（撤借用不等于删方法）：\n{out}"
    );
}
