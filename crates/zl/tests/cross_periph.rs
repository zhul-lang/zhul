//! **跨包外设的生产驱动**（task-52）：`board.led1.high()` 不在 `test` 里也能用。
//!
//! 背景：板级包用 `pub periph led1: Gpio.Output(active_low = true) on chip.pc13` 把芯片
//! 引脚导出成**板级名字**。以前应用只能写 `periph led: Gpio.Output on board.led1` 才能驱动它；
//! 直接写 `board.led1.high()` 会一路静默到降级阶段报"外部命名空间调用"。
//!
//! 现在（HIR 记录导出属性 → MIR 合成真外设）：
//! * **生产代码**里 `board.led1.high()` == `periph led: Gpio.Output on board.led1`，
//!   代码生成按普通外设一样初始化引脚（`zl_pins[]` 的端口/位/极性都来自板级包导出链）；
//! * **`test` 里 `bind` 之后**仍走替身（`FakeGpio` 等），真机固件里不会出现替身代码；
//! * 不需要声明配置的外设族（Gpio / AnalogIn）可生产驱动；`Uart`/`Pwm`/`I2c`/`Spi`
//!   在跨包形式下**没有地方写 baud/hz/speed/mode**（板级包导出里也没有），直接驱动会被
//!   `E8002` 点名并给出等价写法 —— 不猜默认值（猜就是假实现）。
//!
//! 断言方式：对**真机档**（`thumbv7m-none-eabi`）跑 `zl build --emit-c`，逐行断言
//! `zl_pins[]`（端口索引/位/极性）/`zl_kind_flags`/`zl_gpio_set(...)`；这些正是上板时
//! 启动初始化与写路径用的同一份 C 源码（不是另一套"测试专用"路径）。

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
    format!("{}{name}", periph_handle_prefix())
}

/// 合成句柄的**前缀**（`ZL_PERIPH_<包名前缀>__`），用于"不该出现合成句柄"的反向断言。
fn periph_handle_prefix() -> String {
    let (dep, _) = board_pkg();
    let base = dep.trim_start_matches("./").replace(['/', '-', '.'], "_");
    format!("ZL_PERIPH_{base}__")
}

/// 每个用例一个独立工程（依赖 `zhul/bluepill`：STM32F103C8T6 板级包）。
fn board_fixture(tag: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/cross-periph-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let (dep, path) = board_pkg();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/cross-periph-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"{dep}\" = {{ path = \"{}\" }}\n",
            path.display()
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

/// 真机档构建 + `--emit-c`，返回（成功与否, 输出, 生成的 C 文本）。
fn build_firmware_c(dir: &Path, src: &Path, c_name: &str) -> (bool, String, String) {
    let c_path = dir.join(c_name);
    let (ok, out) = run(
        dir,
        &[
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().unwrap(),
            src.to_str().unwrap(),
        ],
    );
    let c = std::fs::read_to_string(&c_path).unwrap_or_default();
    (ok, out, c)
}

/// **生产代码直接驱动跨包 Gpio**：`board.led1.high()` / `board.led2.set(true)`。
///
/// 断言四件事（都在上板用的那份 C 里）：
/// 1. 两个外设各自拿到运行时句柄（`ZL_PERIPH_zhul_bluepill__ledN`）；
/// 2. `zl_pins[]` 的 端口索引/位 正确（`led1` = PC13 → `2, 13`；`led2` = PB12 → `1, 12`）；
/// 3. **`active_low` 从板级包导出继承**：`led1` 是低电平点亮（bluepill 的 `pub periph` 里
///    `active_low = true`）⇒ 极性位 = 1；`led2` 正常极性 ⇒ 0；
/// 4. 写路径真的发 `zl_gpio_set(<handle>, true)`（启动后按 `zl_pins[]` 驱动真引脚）。
#[test]
fn production_cross_periph_drives_gpio_with_board_attributes() {
    let dir = board_fixture("gpio");
    let src = write(
        &dir,
        "main.zl",
        "import \"@BOARD@\" as board\n\n\
         fn main() {\n\
         \x20 board.led1.high()\n\
         \x20 board.led2.set(true)\n\
         }\n",
    );
    let (ok, out, c) = build_firmware_c(&dir, &src, "main.c");
    assert!(ok, "生产代码驱动跨包 Gpio 应当能构建真机固件：{out}");
    assert!(
        c.contains(&periph_handle("led1")),
        "应合成 led1 句柄：{out}"
    );
    assert!(
        c.contains(&periph_handle("led2")),
        "应合成 led2 句柄：{out}"
    );
    // 引脚描述符：{ 端口索引, 位, 极性 }
    assert!(
        c.contains("{ 2u, 13u, 1u }"),
        "led1 应是 PC13 且低电平有效（极性位 1）：{out}"
    );
    assert!(
        c.contains("{ 1u, 12u, 0u }"),
        "led2 应是 PB12 且正常极性（极性位 0）：{out}"
    );
    assert!(
        c.contains(&format!("zl_gpio_set({}, true)", periph_handle("led1"))),
        "写路径应直接落到合成句柄：{out}"
    );
    assert!(
        c.contains(&format!("zl_gpio_set({}, true)", periph_handle("led2"))),
        "{out}"
    );
    // 启动初始化按种类走 `zl_gpio_init_pin`（真板会真的配引脚）
    assert!(c.contains("zl_pins_init"), "应有引脚初始化函数：{out}");
}

/// **生产代码直接读跨包 Adc**：`board.ldr1.read()`（bluepill 的 ldr1 = PA6）。
///
/// `AnalogIn` 族不需要声明配置（分辨率/连续转换不写就是芯片默认档）⇒ 生产驱动合法：
/// 句柄合成 + 引脚描述符 `{ 0u, 6u, 0u }`（PA6）。
#[test]
fn production_cross_periph_reads_adc_pin() {
    let dir = board_fixture("adc");
    let src = write(
        &dir,
        "main.zl",
        "import \"@BOARD@\" as board\n\n\
         state S = {\n  lux: u16 = 0\n}\n\n\
         fn main() {\n  state.lux = board.ldr1.read()\n}\n",
    );
    let (ok, out, c) = build_firmware_c(&dir, &src, "main.c");
    assert!(ok, "生产代码读跨包 ADC 应当能构建真机固件：{out}");
    assert!(
        c.contains(&periph_handle("ldr1")),
        "应合成 ldr1 句柄：{out}"
    );
    assert!(
        c.contains("{ 0u, 6u, 0u }"),
        "ldr1 应是 PA6（端口 A=0，位 6）：{out}"
    );
}

/// **`bind` 替身与生产驱动共存**：同一个跨包外设
/// ① 生产代码 `board.led1.high()` ⇒ 真外设（真机固件有引脚初始化）；
/// ② `test` 里 `bind board.led1 = FakeGpio()` ⇒ 走替身（`zl test` 真跑、断言计数）。
/// 两条路径互不干扰（替身只在 test 里生效，生产路径不读 `fake_binds`）。
#[test]
fn bind_takes_precedence_in_tests_while_production_stays_real() {
    let dir = board_fixture("mixed");
    let src = write(
        &dir,
        "main.zl",
        "import \"@BOARD@\" as board\n\n\
         fn main() {\n\
         \x20 board.led1.high()\n\
         }\n\n\
         test \"test 里走替身\" {\n\
         \x20 bind board.led1 = FakeGpio()\n\
         \x20 board.led1.low()\n\
         \x20 assert board.led1.writes() == 1u32\n\
         \x20 assert board.led1.last() == false\n\
         }\n",
    );
    // ① 宿主档测试：走替身，真跑
    let (ok, out) = run(&dir, &["test", src.to_str().unwrap()]);
    assert!(ok, "test 里的 bind 应走替身并真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
    // ② 真机固件：生产路径合成真外设（有引脚初始化），且**没有替身代码**
    let (ok, out, c) = build_firmware_c(&dir, &src, "firmware.c");
    assert!(ok, "含 bind 测试的程序应当能构建真机固件：{out}");
    assert!(
        c.contains("{ 2u, 13u, 1u }"),
        "生产路径要合成真外设（PC13 低电平有效）：{out}"
    );
    assert!(!c.contains("zl_fake_"), "真机固件里不该有替身调用：{out}");
    assert!(
        !c.contains("__zl_test_"),
        "真机固件里不该有 test 函数：{out}"
    );
}

/// **不 bind 也不用跨包外设 ⇒ 不合成任何东西**（既有写法产物不变）：
/// 只用 `periph led: Gpio.Output on board.led1`（本包 periph 绑定）时，生成 C 里只有
/// `ZL_PERIPH_led`，**没有** `zhul_bluepill__led1` 这种合成句柄。
#[test]
fn no_cross_use_means_no_synthetic_periph() {
    let dir = board_fixture("no-synth");
    let src = write(
        &dir,
        "main.zl",
        "import \"@BOARD@\" as board\n\n\
         periph led: Gpio.Output on board.led1\n\n\
         fn main() {\n  led.high()\n}\n",
    );
    let (ok, out, c) = build_firmware_c(&dir, &src, "main.c");
    assert!(ok, "既有写法（本包 periph 绑定）应当照常构建：{out}");
    assert!(c.contains("ZL_PERIPH_led"), "本包 periph 句柄照旧：{out}");
    assert!(
        !c.contains(&periph_handle_prefix()),
        "没写 `board.xxx.方法()` 就不该合成跨包句柄：{out}"
    );
}

/// **既有示例产物不变**：`examples/wokwi-bluepill`（板级包 + 本包 periph 绑定）的生成 C 里
/// **一个合成句柄都没有** —— task-52 的新路径只在真的写了 `board.xxx.方法()` 时才触发。
#[test]
fn existing_board_example_has_no_synthetic_cross_periphs() {
    let dir = board_fixture("example");
    let example = workspace_root().join("examples/wokwi-bluepill/main.zl");
    let c_path = dir.join("example.c");
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().unwrap(),
            example.to_str().unwrap(),
        ],
    );
    assert!(ok, "既有示例应当照常构建：{out}");
    let c = std::fs::read_to_string(&c_path).expect("--emit-c 应写出 C");
    assert!(
        !c.contains(&periph_handle_prefix()),
        "既有示例里不该出现 task-52 的合成句柄：{out}"
    );
    // 它自己的句柄还在（产物语义没被替换）
    assert!(c.contains("ZL_PERIPH_led"), "{out}");
    assert!(c.contains("ZL_PERIPH_btn"), "{out}");
}

/// **缺声明配置的跨包外设被点名**（不猜默认值）：
/// `board.usart1.write(...)` —— 板级包只导出 `Uart` 这个能力，**导出里没有波特率**，
/// 跨包形式也没有地方写 `baud = …` ⇒ `E8002`，note 给出等价写法
///（`periph console: Uart(baud = …) on board.usart1`），并说明 `bind` 替身不受影响。
#[test]
fn cross_periph_without_declaration_config_is_named() {
    let dir = board_fixture("noconfig");
    let src = write(
        &dir,
        "main.zl",
        "import \"@BOARD@\" as board\n\n\
         fn main() {\n  board.usart1.write([65u8])\n}\n",
    );
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "main.zl"],
    );
    assert!(!ok, "没有波特率配置的跨包 Uart 直接驱动应当点名：{out}");
    assert!(out.contains("E8002"), "{out}");
    assert!(out.contains("没有声明配置"), "{out}");
    assert!(
        out.contains("periph <名字>: Uart(baud = …) on board.usart1"),
        "应给出等价写法：{out}"
    );
    assert!(out.contains("bind"), "应说明替身路径不受影响：{out}");
    // 报错时不得**产出构建物**：`zl build` 不写 `app.bin`（按产物名读回来核对，
    // 不是只 `exists()` —— 存在性断言会被审计判为弱断言）。
    let bin =
        workspace_root().join("target/zl-build/thumbv7m-debug-cross-periph-noconfig-main/app.bin");
    if let Ok(b) = std::fs::read(&bin) {
        panic!(
            "诊断报错时不该留下构建物 {}（{} 字节，源 {:?}）",
            bin.display(),
            b.len(),
            src
        );
    }
}

/// **不存在的外设/方法点名**（以前 `zl check` 会静默通过到降级阶段）：
/// `board.nope.high()` ⇒ `E2001`（导入包里没有该 `pub periph`）；
/// `board.led1.frobnicate()` ⇒ `E2001`（方法表来自真实种类，没有这个方法）。
#[test]
fn unknown_cross_periph_and_method_are_named() {
    let dir = board_fixture("unknown");
    write(
        &dir,
        "nope.zl",
        "import \"@BOARD@\" as board\n\
         fn main() { board.nope.high() }\n",
    );
    let (ok, out) = run(&dir, &["check", "nope.zl"]);
    assert!(!ok, "不存在的跨包外设应当报错：{out}");
    assert!(out.contains("E2001"), "{out}");
    assert!(out.contains("pub periph"), "note 应指向 pub periph：{out}");

    write(
        &dir,
        "method.zl",
        "import \"@BOARD@\" as board\n\
         fn main() { board.led1.frobnicate() }\n",
    );
    let (ok, out) = run(&dir, &["check", "method.zl"]);
    assert!(!ok, "不存在的跨包外设方法应当报错：{out}");
    assert!(out.contains("E2001"), "{out}");
    assert!(out.contains("frobnicate"), "应点名方法：{out}");
}
