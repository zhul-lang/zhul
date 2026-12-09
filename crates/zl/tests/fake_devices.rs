//! **`bind` / `step` 测试替身**（FakeGpio / FakeUart / FakeAnalog / FakeI2c / FakeSpi）的
//! **可执行验收**：`zl test` 在宿主档**真跑**设备替身，不是静态检查。
//!
//! 背景（很重要）：`docs/14` 决策 5 里写着「`bind` / `step` 设备替身 ❌ 仍未实现」——
//! 这条**已过期**：`spec/stdlib.md` §1.1 早已定义替身、实现也已落地（HIR 作用域/族校验 →
//! MIR `Stmt::Bind` → cgen 发 `zl_fake_*` → `zl_rt_host.c` 的宿主机模型）。本文件的作用是
//! **把"用户能不能在电脑上测自己的程序"这件事钉住**：每条都真的走 `zl test` / `zl check` /
//! `zl build`，断言真实 stdout/退出码/生成物。
//!
//! 四条硬规矩（`spec/stdlib.md` §1.1）在这里逐条验收：
//! 1. 只在 `test` 块里有效（`bind` 写在外面 ⇒ `E2005`）；
//! 2. 只在宿主档（真机档固件里没有替身代码 —— `zl build --target` 的生成 C 里搜不到 `zl_fake_`）；
//! 3. 约束由类型系统保证（没 `bind` 就 `led.writes()` ⇒ `E2001`，note 直接教怎么写）；
//! 4. 替身句柄能传给被替换能力族的形参（由 `periph_glue` 的既有用例覆盖，不在此重复）。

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

/// 定位板级包 `bluepill`：**动态查**（仓库正在把 `zhul`/`zhul` 命名统一，
/// 目录与包名都可能变；e2e 不要写死，否则改名会让测试假红）。
/// 返回（依赖名, 包目录）。
fn board_pkg() -> (String, PathBuf) {
    let root = workspace_root();
    for ns in ["zhul", "zhul"] {
        let dir = root.join(format!("packages/board/{ns}/bluepill"));
        if dir.join("zl.toml").is_file() {
            let text = std::fs::read_to_string(dir.join("zl.toml")).unwrap_or_default();
            let name = text
                .lines()
                .find_map(|l| {
                    let l = l.trim();
                    let rest = l.strip_prefix("name")?.trim_start();
                    let rest = rest.strip_prefix('=')?.trim();
                    Some(rest.trim_matches('"').to_string())
                })
                .unwrap_or_else(|| format!("{ns}/bluepill"));
            return (name, dir);
        }
    }
    panic!("找不到板级包 bluepill（packages/board/{{zhul,zhul}}/bluepill）");
}

/// 合成句柄名：`ZL_PERIPH_<包名前缀><外设名>`（前缀规则同 `zl_pkg::symbol_prefix_for`：
/// `zhul/bluepill` → `zhul_bluepill__`）。**动态算**，不写死（迁移期间包名会变）。
fn periph_handle(name: &str) -> String {
    let (dep, _) = board_pkg();
    let base = dep.trim_start_matches("./").replace(['/', '-', '.'], "_");
    format!("ZL_PERIPH_{base}__{name}")
}

/// 每个用例一个独立工程目录（互不覆盖 `target/zl-build`），带 STM32F103 芯片包依赖
/// （替身只用芯片包的**引脚能力**声明，不碰真机驱动）。
fn fixture(tag: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/fake-devices-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let chip = workspace_root().join("packages/chip/st/stm32f103c8t6");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/fake-devices-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写 zl.toml");
    dir
}

fn write(dir: &Path, name: &str, src: &str) -> PathBuf {
    let p = dir.join(name);
    // `@BOARD@` = 动态发现的板级包依赖名（迁移期间可能是 `zhul/bluepill` 或 `zhul/bluepill`）
    let src = src.replace("@BOARD@", &board_pkg().0);
    std::fs::write(&p, src).expect("写源文件");
    p
}

/// 在工程目录里跑 `zl <args>`，返回（成功与否, stdout+stderr）。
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

/// 公共前缀：两个外设（GPIO + UART）。
const ADC_GPIO_UART: &str = "import \"st/stm32f103c8t6\" as chip\n\n\
     periph led: Gpio.Output on chip.pc13\n\
     periph console: Uart(baud = 115_200) on chip.pa9\n\n";

// ── L1：FakeGpio ───────────────────────────────────────────────────────

/// **L1 FakeGpio**：`set/high/low/toggle` 都记到替身上，`writes()/transitions()/last()` 可断言。
///
/// 这是"用户能在电脑上测自己的逻辑"的最小形状：
/// `test { bind led = FakeGpio(); led.high(); assert led.writes() == 1 }`。
#[test]
fn fake_gpio_records_writes_transitions_and_last() {
    let dir = fixture("gpio");
    write(
        &dir,
        "main.zl",
        &format!(
            "{ADC_GPIO_UART}fn main() {{}}\n\n\
             test \"FakeGpio：写/切换/最后值\" {{\n\
             \x20 bind led = FakeGpio()\n\
             \x20 led.high()\n\
             \x20 assert led.writes() == 1u32\n\
             \x20 led.low()\n\
             \x20 assert led.writes() == 2u32\n\
             \x20 led.toggle()\n\
             \x20 assert led.writes() == 3u32\n\
             \x20 assert led.transitions() == 3u32\n\
             \x20 assert led.last() == true\n\
             }}\n\n\
             test \"FakeGpio：set 记逻辑值\" {{\n\
             \x20 bind led = FakeGpio()\n\
             \x20 led.set(false)\n\
             \x20 assert led.last() == false\n\
             \x20 assert led.writes() == 1u32\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "两个 FakeGpio 用例应真跑通过：{out}");
    assert!(out.contains("[1/2] FakeGpio：写/切换/最后值"), "{out}");
    assert!(out.contains("[2/2] FakeGpio：set 记逻辑值"), "{out}");
    assert!(out.contains("全部 2 个测试通过"), "{out}");
}

// ── L1：FakeUart ───────────────────────────────────────────────────────

/// **L1 FakeUart**：发送路径记 `bytes()/frames()`（含十进制 write 的字节数），
/// 接收走 `rx` 脚本（`read()`），`take_line/feed/lines/flush` 也都有确定语义。
#[test]
fn fake_uart_counts_tx_and_serves_rx_script() {
    let dir = fixture("uart");
    write(
        &dir,
        "main.zl",
        &format!(
            "{ADC_GPIO_UART}fn main() {{}}\n\n\
             test \"FakeUart：发送字节/帧\" {{\n\
             \x20 bind console = FakeUart()\n\
             \x20 console.write([1u8, 2u8, 3u8])\n\
             \x20 assert console.bytes() == 3u32\n\
             \x20 assert console.frames() == 1u32\n\
             \x20 console.write(123u8)\n\
             \x20 assert console.bytes() == 6u32\n\
             \x20 assert console.frames() == 2u32\n\
             }}\n\n\
             test \"FakeUart：rx 脚本逐字节交付\" {{\n\
             \x20 bind console = FakeUart(rx = [65u8, 66u8, 10u8])\n\
             \x20 let a: u8 = match console.read() {{\n    b => b\n    Empty => 0u8\n  }}\n\
             \x20 assert a == 65u8\n\
             \x20 let b: u8 = match console.read() {{\n    b => b\n    Empty => 0u8\n  }}\n\
             \x20 assert b == 66u8\n\
             \x20 assert console.served() == 2u32\n\
             }}\n\n\
             test \"FakeUart：take_line + feed + flush\" {{\n\
             \x20 bind console = FakeUart(rx = \"ab\\ncd\\n\")\n\
             \x20 let buf: u8[8] = 0\n\
             \x20 let n: u16 = match console.take_line(inout buf) {{\n    got => got\n    Empty => 0u16\n  }}\n\
             \x20 assert n == 3u16\n\
             \x20 assert buf[0] == 97u8\n\
             \x20 assert buf[2] == 10u8\n\
             \x20 assert console.lines() == 1u32\n\
             \x20 console.feed([101u8, 102u8, 10u8])\n\
             \x20 let m: u16 = match console.take_line(inout buf) {{\n    got => got\n    Empty => 0u16\n  }}\n\
             \x20 assert m == 3u16\n\
             \x20 assert console.lines() == 2u32\n\
             \x20 console.flush(1ms)\n\
             \x20 assert console.flushes() == 1u32\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "三个 FakeUart 用例应真跑通过：{out}");
    assert!(out.contains("全部 3 个测试通过"), "{out}");
}

// ── L2：FakeAnalog / FakeI2c / FakeSpi ─────────────────────────────────

/// **L2 FakeAnalog**：`series` 按序读数、走完停在最后一个值、`reads()` 计数。
#[test]
fn fake_analog_series_and_reads() {
    let dir = fixture("analog");
    write(
        &dir,
        "main.zl",
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph pot: Adc on chip.pa0\n\n\
         fn main() {}\n\n\
         test \"FakeAnalog：序列读数\" {\n\
         \x20 bind pot = FakeAnalog(series = [120u16, 25u16, 5u16])\n\
         \x20 let a: u16 = pot.read()\n\
         \x20 let b: u16 = pot.read()\n\
         \x20 let c: u16 = pot.read()\n\
         \x20 let d: u16 = pot.read()\n\
         \x20 assert a == 120u16\n\
         \x20 assert b == 25u16\n\
         \x20 assert c == 5u16\n\
         \x20 assert d == 5u16\n\
         \x20 assert pot.reads() == 4u32\n\
         }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "FakeAnalog 应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// **L2 FakeI2c**：事务/写字节/脚本应答/`nak()` 全部可断言，且**逐字节打印事务**（可对账）。
#[test]
fn fake_i2c_transactions_bytes_nak() {
    let dir = fixture("i2c");
    write(
        &dir,
        "main.zl",
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph bus: I2c.Master(speed = Fast) on chip.pb6\n\
         state S = { ret: u8 = 0 }\n\n\
         fn main() {}\n\n\
         test \"FakeI2c：事务/字节/脚本/NAK\" {\n\
         \x20 bind bus = FakeI2c(rx = [0x42u8, 0x00u8])\n\
         \x20 match bus.write(0x48u8, [0x01u8, 0x60u8]) {\n\
         \x20   Ok => { state.ret = 1u8 }\n\
         \x20   Nack => { state.ret = 2u8 }\n\
         \x20   Timeout => { state.ret = 3u8 }\n\
         \x20   ArbitrationLost => { state.ret = 4u8 }\n\
         \x20 }\n\
         \x20 assert state.ret == 1u8\n\
         \x20 assert bus.transactions() == 1u32\n\
         \x20 assert bus.bytes() == 2u32\n\
         \x20 let buf: u8[2] = 0\n\
         \x20 match bus.read(0x48u8, inout buf) {\n\
         \x20   Ok => { state.ret = 1u8 }\n\
         \x20   Nack => { state.ret = 2u8 }\n\
         \x20   Timeout => { state.ret = 3u8 }\n\
         \x20   ArbitrationLost => { state.ret = 4u8 }\n\
         \x20 }\n\
         \x20 assert state.ret == 1u8\n\
         \x20 assert buf[0] == 0x42u8\n\
         \x20 assert buf[1] == 0x00u8\n\
         \x20 assert bus.served() == 2u32\n\
         \x20 assert bus.probe(0x48u8) == true\n\
         \x20 bus.nak(0x50u8)\n\
         \x20 assert bus.probe(0x50u8) == false\n\
         }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "FakeI2c 应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
    // 逐字节事务轨迹（`spec/stdlib.md` 承诺）：起始/地址+W/数据/停止/C 结果都可对账
    assert!(
        out.contains("zl: i2c[") && out.contains("0x48+W 0x01 0x60 P") && out.contains("-> Ok"),
        "应打印 I²C 事务轨迹：{out}"
    );
    assert!(
        out.contains("-> Nack"),
        "`nak()` 之后的事务应显示 Nack：{out}"
    );
}

/// **L2 FakeSpi**：MOSI/MISO 字节计数、脚本化 MISO 回放、`short()`（脚本不够时的确定性行为）。
#[test]
fn fake_spi_mosi_miso_and_short() {
    let dir = fixture("spi");
    write(
        &dir,
        "main.zl",
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph flash: Spi.Master(mode = 0, hz = 9_000_000) on chip.pa5\n\n\
         fn main() {}\n\n\
         test \"FakeSpi：写/传输/MISO 脚本\" {\n\
         \x20 bind flash = FakeSpi(miso = [0x3Cu8, 0x00u8])\n\
         \x20 flash.write([0x06u8])\n\
         \x20 assert flash.transactions() == 1u32\n\
         \x20 assert flash.mosi_bytes() == 1u32\n\
         \x20 let mosi: u8[2] = [0xA5u8, 0x01u8]\n\
         \x20 let miso: u8[2] = 0\n\
         \x20 flash.transfer(mosi, inout miso)\n\
         \x20 assert miso[0] == 0x3Cu8\n\
         \x20 assert miso[1] == 0x00u8\n\
         \x20 assert flash.mosi_bytes() == 3u32\n\
         \x20 assert flash.miso_bytes() == 2u32\n\
         \x20 assert flash.short() == 0u32\n\
         }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "FakeSpi 应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
    assert!(
        out.contains("zl: spi[")
            && out.contains("mosi 0xA5 0x01")
            && out.contains("miso 0x3C 0x00"),
        "应打印 SPI 事务轨迹（MOSI/MISO 逐字节）：{out}"
    );
}

// ── L3：step / 假时钟 ─────────────────────────────────────────────────

/// **L3 `step(dt)`**：推进虚拟时间并触发到期的 `every` 任务（`spec/stdlib.md` §1）。
#[test]
fn step_advances_virtual_time_and_runs_tasks() {
    let dir = fixture("step");
    write(
        &dir,
        "main.zl",
        &format!(
            "{ADC_GPIO_UART}state S = {{ ticks: u32 = 0 }}\n\n\
             every 10ms {{\n  state.ticks = state.ticks +% 1u32\n}}\n\n\
             fn main() {{}}\n\n\
             test \"step 推进 every 任务\" {{\n\
             \x20 state.ticks = 0u32\n\
             \x20 step(10ms)\n\
             \x20 assert state.ticks == 1u32\n\
             \x20 step(20ms)\n\
             \x20 assert state.ticks == 3u32\n\
             }}\n\n\
             test \"假微秒时钟（busy_wait_us / advance）\" {{\n\
             \x20 fake_clock_reset()\n\
             \x20 busy_wait_us(100u32)\n\
             \x20 assert fake_clock_us() == 100u32\n\
             \x20 assert fake_waited_us() == 100u32\n\
             \x20 assert fake_wait_us(0u32) == 100u32\n\
             \x20 fake_clock_advance_us(50u32)\n\
             \x20 assert fake_clock_us() == 150u32\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "step / 假时钟应真跑通过：{out}");
    assert!(out.contains("[1/2] step 推进 every 任务"), "{out}");
    assert!(out.contains("[2/2] 假微秒时钟"), "{out}");
    assert!(out.contains("全部 2 个测试通过"), "{out}");
}

// ── 误用/边界（类型系统保证，不静默） ─────────────────────────────────

/// 没 `bind` 就调替身查询方法 ⇒ `E2001`，且 note 直接教"在 test 块里先 `bind …`"
///（第一次用替身最容易踩的一步，不许只报"未解析的引用"）。
#[test]
fn unbound_fake_query_is_diagnosed_with_bind_hint() {
    let dir = fixture("unbound");
    write(
        &dir,
        "main.zl",
        &format!(
            "{ADC_GPIO_UART}fn main() {{}}\n\n\
             test \"忘了 bind\" {{ assert led.writes() == 1u32 }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "没 bind 就查替身方法应当报错：{out}");
    assert!(out.contains("E2001"), "{out}");
    assert!(
        out.contains("bind led = FakeGpio()"),
        "note 应给可照抄的 bind：{out}"
    );
    assert!(out.contains("spec/stdlib.md"), "note 应指向规范：{out}");
}

/// `bind` 写在 `test` 块**外面** ⇒ `E2005`（生产代码零测试痕迹）。
#[test]
fn bind_outside_test_block_is_diagnosed() {
    let dir = fixture("outside");
    write(
        &dir,
        "main.zl",
        &format!("{ADC_GPIO_UART}fn main() {{\n  bind led = FakeGpio()\n}}\n"),
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "bind 写在外面应当报错：{out}");
    assert!(out.contains("E2005"), "{out}");
    assert!(out.contains("test"), "消息应点名 `test` 块：{out}");
}

/// `bind` 到**错误的能力族** ⇒ `E3001`（`led` 是 Gpio，不能 bind 成 FakeUart）。
#[test]
fn bind_wrong_family_is_diagnosed() {
    let dir = fixture("wrongfam");
    write(
        &dir,
        "main.zl",
        &format!(
            "{ADC_GPIO_UART}fn main() {{}}\n\n\
             test \"错误族\" {{ bind led = FakeUart() }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "错误能力族应当报错：{out}");
    assert!(out.contains("E3001"), "{out}");
    assert!(out.contains("替换该外设能力族"), "{out}");
}

/// **`bind` 作用域是词法的**：块内 `bind` 之后同块可用；出了块 `writes()` 不再解析。
#[test]
fn bind_scope_is_lexical() {
    let dir = fixture("scope");
    write(
        &dir,
        "main.zl",
        &format!(
            "{ADC_GPIO_UART}fn main() {{}}\n\n\
             test \"块内有效\" {{\n\
             \x20 if true {{\n\
             \x20   bind led = FakeGpio()\n\
             \x20   led.high()\n\
             \x20   assert led.writes() == 1u32\n\
             \x20 }}\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(ok, "同块的 bind 之后查询应当合法：{out}");
    write(
        &dir,
        "outside.zl",
        &format!(
            "{ADC_GPIO_UART}fn main() {{}}\n\n\
             test \"块外失效\" {{\n\
             \x20 if true {{ bind led = FakeGpio() }}\n\
             \x20 assert led.writes() == 1u32\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["check", "outside.zl"]);
    assert!(!ok, "块外查询替身方法应当报错：{out}");
    assert!(out.contains("E2001"), "{out}");
}

/// **真机档固件里没有替身代码**：含 `bind` 的 `test` 块在 `--target` 构建时整块不进固件，
/// 生成的 C 里搜不到任何 `zl_fake_*`；构建本身成功（用户写了测试照样能出固件）。
#[test]
fn firmware_build_excludes_test_blocks_and_fake_devices() {
    let dir = fixture("firmware");
    write(
        &dir,
        "main.zl",
        &format!(
            "{ADC_GPIO_UART}fn main() {{\n  led.high()\n}}\n\n\
             test \"宿主档测试不进固件\" {{\n\
             \x20 bind led = FakeGpio()\n\
             \x20 bind console = FakeUart()\n\
             \x20 led.low()\n\
             \x20 console.write([65u8])\n\
             \x20 assert led.writes() == 1u32\n\
             }}\n"
        ),
    );
    let c_path = dir.join("firmware.c");
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().unwrap(),
            "main.zl",
        ],
    );
    assert!(ok, "含 test 块的程序应当能构建真机固件：{out}");
    let c = std::fs::read_to_string(&c_path).expect("--emit-c 应写出 C");
    assert!(
        !c.contains("zl_fake_"),
        "真机档固件里不该出现替身调用（`zl_fake_*`）：{out}"
    );
    assert!(
        !c.contains("__zl_test_"),
        "真机档不该发射 test 块函数：{out}"
    );
}

/// **断言失败必须非零退出**（证明上面那些"通过"是真跑出来的，而不是静态检查）。
#[test]
fn fake_assertion_failure_exits_nonzero() {
    let dir = fixture("fail");
    write(
        &dir,
        "main.zl",
        &format!(
            "{ADC_GPIO_UART}fn main() {{}}\n\n\
             test \"应当失败\" {{\n\
             \x20 bind led = FakeGpio()\n\
             \x20 led.high()\n\
             \x20 assert led.writes() == 99u32\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(!ok, "断言失败时 `zl test` 必须非零退出：{out}");
    assert!(
        !out.contains("全部 1 个测试通过"),
        "失败时不该有通过汇总：{out}"
    );
    assert!(out.contains("assert 失败"), "应打印断言失败：{out}");
}

// ── 跨包 bind（task-50）：`bind board.led1 = FakeGpio()`（板级包导出外设的替身） ──

/// 让 fixture 依赖板级包 `zhul/bluepill`（它导出 `pub periph led1/usart1/ldr1`）。
fn board_fixture(tag: &str) -> PathBuf {
    let dir = fixture(tag);
    let (dep, path) = board_pkg();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/fake-devices-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"{dep}\" = {{ path = \"{}\" }}\n",
            path.display()
        ),
    )
    .expect("写 zl.toml");
    dir
}

/// **跨包 `bind` 真跑**（task-50 的核心）：板级包导出的外设 `board.led1` 可以在 `test` 块里
/// 换成 `FakeGpio`，之后 `board.led1.high()/writes()/transitions()/last()` 全部落到替身上。
///
/// 以前：`bind board.led1 = …` 在**解析期 E1000**（`bind` 只收单个名字）⇒ 板级外设没法在
/// 宿主上测；现在语法/HIR/MIR/cgen 全链路打通（MIR 为跨包外设合成一个替身专用句柄，
/// 宿主运行时按句柄下标记录，不碰引脚）。
#[test]
fn cross_package_bind_fake_gpio_runs_on_host() {
    let dir = board_fixture("xbind-gpio");
    write(
        &dir,
        "main.zl",
        "import \"@BOARD@\" as board\n\
         fn main() {}\n\n\
         test \"跨包 FakeGpio：写/切换/最后值\" {\n\
         \x20 bind board.led1 = FakeGpio()\n\
         \x20 board.led1.high()\n\
         \x20 assert board.led1.writes() == 1u32\n\
         \x20 board.led1.low()\n\
         \x20 board.led1.toggle()\n\
         \x20 assert board.led1.writes() == 3u32\n\
         \x20 assert board.led1.transitions() == 3u32\n\
         \x20 assert board.led1.last() == true\n\
         }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "跨包 bind 应真跑通过：{out}");
    assert!(out.contains("[1/1] 跨包 FakeGpio：写/切换/最后值"), "{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// **跨包 `bind` 的其它替身**：`FakeUart`（发送计数 + `rx` 脚本读取）与
/// `FakeAnalog`（序列读数）对板级包导出的 `board.usart1` / `board.ldr1` 同样生效。
#[test]
fn cross_package_bind_fake_uart_and_analog_run_on_host() {
    let dir = board_fixture("xbind-uart");
    write(
        &dir,
        "main.zl",
        "import \"@BOARD@\" as board\n\
         fn main() {}\n\n\
         test \"跨包 FakeUart：发送计数 + rx 脚本\" {\n\
         \x20 bind board.usart1 = FakeUart(rx = [79u8, 75u8, 10u8])\n\
         \x20 board.usart1.write([65u8, 66u8])\n\
         \x20 assert board.usart1.bytes() == 2u32\n\
         \x20 assert board.usart1.frames() == 1u32\n\
         \x20 let a: u8 = match board.usart1.read() {\n\
         \x20   b => b\n\
         \x20   Empty => 0u8\n\
         \x20 }\n\
         \x20 assert a == 79u8\n\
         \x20 assert board.usart1.served() == 1u32\n\
         }\n\n\
         test \"跨包 FakeAnalog：序列读数\" {\n\
         \x20 bind board.ldr1 = FakeAnalog(series = [120u16, 25u16])\n\
         \x20 let x: u16 = board.ldr1.read()\n\
         \x20 let y: u16 = board.ldr1.read()\n\
         \x20 assert x == 120u16\n\
         \x20 assert y == 25u16\n\
         \x20 assert board.ldr1.reads() == 2u32\n\
         }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "跨包 FakeUart/FakeAnalog 应真跑通过：{out}");
    assert!(out.contains("全部 2 个测试通过"), "{out}");
}

/// **跨包 `bind` 的误用/边界**（沿用既有错误码，note 不再说"只能本包"）：
/// 族不匹配 `E3001`、导入包里没有该外设 `E2001`（note 指向 `pub periph`）、
/// 三段路径 `E2001`、`bind` 写在 test 外 `E2005`、作用域外查询 `E2001`。
#[test]
fn cross_package_bind_misuse_is_diagnosed() {
    let dir = board_fixture("xbind-misuse");
    let cases: &[(&str, &str, &[&str])] = &[
        (
            "fam.zl",
            "import \"@BOARD@\" as board\n\
             fn main() {}\n\
             test \"族错误\" { bind board.led1 = FakeUart() }\n",
            &["E3001", "替换该外设能力族"],
        ),
        (
            "nope.zl",
            "import \"@BOARD@\" as board\n\
             fn main() {}\n\
             test \"不存在\" { bind board.nope = FakeGpio() }\n",
            &["E2001", "pub periph"],
        ),
        (
            "deep.zl",
            "import \"@BOARD@\" as board\n\
             fn main() {}\n\
             test \"三段\" { bind board.led1.x = FakeGpio() }\n",
            &["E2001", "两段路径"],
        ),
        (
            "outside.zl",
            "import \"@BOARD@\" as board\n\
             fn main() { bind board.led1 = FakeGpio() }\n",
            &["E2005", "test"],
        ),
        (
            "scope.zl",
            "import \"@BOARD@\" as board\n\
             fn main() {}\n\
             test \"作用域\" {\n\
             \x20 if true { bind board.led1 = FakeGpio() }\n\
             \x20 assert board.led1.writes() == 1u32\n\
             }\n",
            &["E2001", "bind board.led1 = FakeGpio()"],
        ),
    ];
    for (file, src, wants) in cases {
        write(&dir, file, src);
        let (ok, out) = run(&dir, &["check", file]);
        assert!(!ok, "`{file}` 应当报错：{out}");
        for want in *wants {
            assert!(out.contains(want), "`{file}` 的诊断应含 `{want}`：{out}");
        }
    }
}

/// **跨包外设不 bind 也能生产驱动**（task-52 打通后，这条替换了原先"必须 bind"的旧断言）：
/// `board.led1.high()` 在非 test 代码里会被 MIR 合成**带引脚的真外设** —— 真机构建成功、
/// 生成 C 里有句柄与引脚描述符（替身路径仍只走 `bind`，见 `cross_periph.rs` 的完整覆盖）。
#[test]
fn cross_package_periph_call_without_bind_is_production_driven() {
    let dir = board_fixture("xbind-nobind");
    write(
        &dir,
        "main.zl",
        "import \"@BOARD@\" as board\n\
         fn main() {\n  board.led1.high()\n}\n",
    );
    let c_path = dir.join("main.c");
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().unwrap(),
            "main.zl",
        ],
    );
    assert!(ok, "不 bind 也应能生产驱动跨包外设（task-52）：{out}");
    let c = std::fs::read_to_string(&c_path).expect("--emit-c 应写出 C");
    assert!(
        c.contains(&periph_handle("led1")),
        "应合成真外设句柄：{out}"
    );
    assert!(
        c.contains("{ 2u, 13u, 1u }"),
        "引脚描述符应是 PC13 且低电平有效：{out}"
    );
}

/// **真机档仍排除替身代码**（跨包 bind 版）：含 `bind board.led1` 的 test 块
/// `--target` 构建成功，生成 C 里没有 `zl_fake_`、没有 test 函数。
#[test]
fn cross_package_bind_firmware_excludes_fake_code() {
    let dir = board_fixture("xbind-fw");
    write(
        &dir,
        "main.zl",
        // 生产代码走**本包 periph 绑定**（跨包外设直接 `board.led1.high()` 目前还不行：
        // 跨包外设不占运行时句柄，见本文件「跨包外设调用」那条测试）；
        // test 块里则可以把**板级包导出的外设**换成替身来观察。
        "import \"@BOARD@\" as board\n\
         periph led: Gpio.Output on board.led1\n\
         fn main() { led.high() }\n\n\
         test \"宿主档跨包测试不进固件\" {\n\
         \x20 bind board.led1 = FakeGpio()\n\
         \x20 board.led1.low()\n\
         \x20 assert board.led1.writes() == 1u32\n\
         }\n",
    );
    let c_path = dir.join("firmware.c");
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().unwrap(),
            "main.zl",
        ],
    );
    assert!(ok, "含跨包 bind 测试的程序应当能构建真机固件：{out}");
    let c = std::fs::read_to_string(&c_path).expect("--emit-c 应写出 C");
    assert!(
        !c.contains("zl_fake_"),
        "真机档固件里不该出现替身调用（`zl_fake_*`）：{out}"
    );
    assert!(
        !c.contains("__zl_test_"),
        "真机档不该发射 test 块函数：{out}"
    );
}

/// **FakeCan 不可达**：语言层**没有 `Can` 种类**（`spec/stdlib.json` 的种类表里没有），
/// 所以 `periph bus: Can` 在 HIR 就报 `E9208 未定义的外设种类`，`FakeCan` 也无法解析。
///
/// 结论：spec/stdlib.md 里「`FakeCan` 未实现（报 `E8002` 并点名）」这句话与实际不符 ——
/// 实际是**种类本身不存在**（E9208/E2001）。这是 spec 措辞问题（不在本任务写范围），
/// 已登记在报告里。
#[test]
fn fake_can_is_no_longer_blocked_by_missing_can_kind() {
    // task-78 起 `Can` 种类已实现（方案 B 标量 API）：`periph bus: Can` 能过类型检查，
    // `bind bus = FakeCan()` 在 test 块里合法。真机档才由 cgen 声明级 `E8002` 点名
    //（无芯片 CAN 驱动，见 `crates/zl/tests/fake_can.rs` 的 real-target 用例）。
    let dir = fixture("fakecan");
    write(
        &dir,
        "main.zl",
        "periph bus: Can(bitrate = 500_000)\n\
         fn main() {}\n\
         test \"FakeCan 已可实现\" { bind bus = FakeCan() }\n",
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(ok, "`Can` 种类 + `FakeCan` 现在应当过检查：{out}");
    assert!(
        !out.contains("E9208"),
        "不该再报「未定义的外设种类」：{out}"
    );
}
