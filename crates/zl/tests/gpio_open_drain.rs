//! `Gpio.OpenDrain` / `Gpio.Output(open_drain = true)` 的**真实现**断言（docs/15 S36）。
//!
//! 修前：语言层接受 `open_drain = true`（`spec/stdlib.json` 的配置项），但芯片驱动
//! **仍配推挽**，`[pin.*].caps` 里也没有 `Gpio.OpenDrain` —— 配置被静默忽略。
//! 1-Wire / DHT11/22 / 多器件单总线要求"写 1 = 释放、外部上拉拉高"；推挽输出高而
//! 从机同时拉低是**对灌电流**，不是"时序差一点"。
//!
//! 这里钉住四件事（都不需要硬件）：
//!
//! 1. **能力表**：芯片包 `[pin.*].caps` 里，凡有 `Gpio.Output` 的脚也有 `Gpio.OpenDrain`；
//!    没有输出能力的脚（PA0）**不许**乱加。c8t6 与 cbt6 两份必须一致。
//! 2. **生成物**：`zl_pin_od[]` 逐项对（`Gpio.OpenDrain` 种类、`open_drain = true`、
//!    普通推挽三档各一个），启动代码按它分派 `zl_gpio_init_pin_od` / `zl_gpio_init_pin`。
//! 3. **寄存器位**：宿主夹具（`hal_stm32f103_fake.c`）真跑芯片包的 `registers.c`，
//!    断言 CRL/CRH 的 4 位 = `0x6`（CNF=01 + MODE=10，RM0008 §9.1.4 Table 20），
//!    推挽对照 = `0x2`。那是 `hal_stm32f103.rs` 那条测试的一部分。
//! 4. **做不到的芯片点名**：没有 `zl_gpio_init_pin_od` 的芯片包（F401）⇒ 生成的 C 里
//!    `#error` 点名缺什么，**不是**静默退回推挽、也不是链接期才发现。
//!
//! **未验证**：真板（本机没有外部上拉/示波器）—— 寄存器配置对不等于上板波形对。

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

/// 一个最小应用：三档输出形态各一个（开漏种类 / 配置参数 / 普通推挽）。
fn fixture(dir: &Path, chip: &str, chip_dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/gpio-open-drain\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"开漏夹具：种类 / 配置参数 / 推挽对照\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"{chip}\" = {{ path = \"{}\" }}\n",
            chip_dir.display()
        ),
    )
    .expect("写夹具清单");
    dir.to_path_buf()
}

fn write_source(dir: &Path, chip_alias: &str) {
    std::fs::write(
        dir.join("main.zl"),
        format!(
            "import \"{chip_alias}\" as chip\n\n\
             periph line: Gpio.OpenDrain on chip.pb12\n\
             periph od: Gpio.Output(open_drain = true) on chip.pb13\n\
             periph led: Gpio.Output on chip.pb15\n\n\
             every 100ms {{\n  line.high()\n  od.low()\n  led.high()\n}}\n"
        ),
    )
    .expect("写夹具源文件");
}

/// 从生成的 C 里读 `zl_pin_od[]` 的初值（数字逐项解析，不按文本"看起来像"）。
fn array_numbers(text: &str, name: &str) -> Vec<u8> {
    let start = text
        .find(&format!("static const u8 {name}[] = {{"))
        .unwrap_or_else(|| panic!("生成的 C 里没有 {name}[]：\n{text}"));
    let rest = &text[start..];
    let end = rest.find("};").expect("数组没有闭合");
    rest[..end]
        .lines()
        .filter_map(|line| {
            let v = line.trim();
            if v.is_empty() || v.starts_with("static") || v.starts_with("/*") {
                return None;
            }
            v.strip_suffix('u')
                .and_then(|n| n.split_whitespace().next())
                .and_then(|n| n.parse::<u8>().ok())
                .or_else(|| {
                    // 形如 `1u, /* line */`
                    v.split('u')
                        .next()
                        .and_then(|n| n.trim().parse::<u8>().ok())
                })
        })
        .collect()
}

/// 芯片包 `chip.toml` 的 `[pin.*]` → (pin 名, caps)。
fn pin_caps(path: &Path) -> Vec<(String, Vec<String>)> {
    let text = std::fs::read_to_string(path).expect("读 chip.toml");
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut cur: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("[pin.") {
            cur = Some(rest.trim_end_matches(']').to_string());
            continue;
        }
        if line.starts_with('[') {
            cur = None;
        }
        if let (Some(name), Some(rest)) = (cur.as_ref(), line.strip_prefix("caps = [")) {
            let body = rest.trim_end_matches(']');
            let caps: Vec<String> = body
                .split(',')
                .map(|c| c.trim().trim_matches('"').to_string())
                .filter(|c| !c.is_empty())
                .collect();
            out.push((name.clone(), caps));
        }
    }
    out
}

// ══ 1. 能力表：只给能开漏的脚，c8t6 / cbt6 一致 ═════════════════════════════
#[test]
fn chip_caps_declare_open_drain_only_where_output_exists() {
    let root = workspace_root();
    let c8 = pin_caps(&root.join("packages/chip/st/stm32f103c8t6/chip.toml"));
    let cb = pin_caps(&root.join("packages/chip/st/stm32f103cbt6/chip.toml"));
    assert!(!c8.is_empty(), "芯片包应当有 [pin.*]");
    assert_eq!(c8, cb, "c8t6 与 cbt6 的引脚能力表必须逐项一致");
    let mut outputs = 0;
    for (pin, caps) in &c8 {
        let has_out = caps.iter().any(|c| c == "Gpio.Output");
        let has_od = caps.iter().any(|c| c == "Gpio.OpenDrain");
        if has_out {
            outputs += 1;
            assert!(
                has_od,
                "{pin} 有 Gpio.Output 却没有 Gpio.OpenDrain —— 开漏是通用输出的合法形态"
            );
        } else {
            assert!(
                !has_od,
                "{pin} 没有 Gpio.Output 却声明了 Gpio.OpenDrain（能力表不许乱加）"
            );
        }
    }
    assert!(outputs >= 10, "至少应有 10 个可输出脚（实际 {outputs}）");
    let pa0 = c8
        .iter()
        .find(|(n, _)| n == "pa0")
        .expect("PA0 应在能力表里");
    assert!(
        !pa0.1.iter().any(|c| c == "Gpio.OpenDrain"),
        "PA0 在本包里只声明输入/ADC，不许凭空加开漏：{:?}",
        pa0.1
    );
}

// ══ 2. 生成物：三档 `zl_pin_od[]` 与启动分派 ═══════════════════════════════
#[test]
fn emitted_c_selects_open_drain_per_pin() {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/gpio-open-drain-emit");
    fixture(
        &dir,
        "st/stm32f103c8t6",
        &root.join("packages/chip/st/stm32f103c8t6"),
    );
    write_source(&dir, "st/stm32f103c8t6");
    let c_path = dir.join("main.c");
    let (ok, log) = run(
        &dir,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().expect("路径"),
            "main.zl",
        ],
    );
    assert!(ok, "应能生成 C 并链接出 ELF：{log}");
    let text = std::fs::read_to_string(&c_path).expect("读 main.c");

    // 逐项：line = 开漏种类、od = open_drain 配置、led = 普通推挽
    assert_eq!(
        array_numbers(&text, "zl_pin_od"),
        vec![1, 1, 0],
        "zl_pin_od[] 应是 [line=1, od=1, led=0]：\n{text}"
    );
    // 启动时按表分派（两种配置都必须出现在生成物里，且是同一个循环）
    assert!(
        text.contains(
            "if (zl_pin_od[i] != 0u) zl_gpio_init_pin_od(zl_pins[i].port, zl_pins[i].bit);"
        ),
        "启动时应按 zl_pin_od[] 调 zl_gpio_init_pin_od：\n{text}"
    );
    assert!(
        text.contains("else zl_gpio_init_pin(zl_pins[i].port, zl_pins[i].bit);"),
        "推挽脚仍走 zl_gpio_init_pin（不是全部开漏）：\n{text}"
    );
    // 引脚描述符本身对：PB12 / PB13 / PB15（`zl_rt_pin` 是结构体数组，按原文找三项）
    for (name, bit) in [("line", 12u8), ("od", 13u8), ("led", 15u8)] {
        let want = format!("{{ 1u, {bit}u, 0u }}, /* {name} */");
        assert!(
            text.contains(&want),
            "引脚描述符应有 `{want}`（{name} = PB{bit}）：\n{text}"
        );
    }

    // 真机档 ELF：未定义符号 0（`zl_gpio_init_pin_od` 真的被芯片包实现）
    let elf = dir.join("target/zl-build/thumbv7m-debug-main/app.elf");
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "产物里有未定义符号：{:?}",
        obj.undefined
    );
    assert!(
        obj.symbols.contains_key("zl_gpio_init_pin_od"),
        "芯片包的 zl_gpio_init_pin_od 应真的链进固件"
    );
}

// ══ 3. 做不到的芯片：编译期 `#error` 点名（不是静默推挽/链接期）═══════════
#[test]
fn chip_without_open_drain_fails_with_named_error() {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/gpio-open-drain-f401");
    // F401 的 PA0 有 Gpio.Output 能力，但芯片包没有 zl_gpio_init_pin_od。
    fixture(
        &dir,
        "st/stm32f401ccu6",
        &root.join("packages/chip/st/stm32f401ccu6"),
    );
    std::fs::write(
        dir.join("main.zl"),
        "import \"st/stm32f401ccu6\" as chip\n\n\
         periph line: Gpio.Output(open_drain = true) on chip.pa0\n\n\
         every 100ms {\n  line.high()\n}\n",
    )
    .expect("写夹具源文件");
    let c_path = dir.join("main.c");
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().expect("路径"),
            "main.zl",
        ],
    );
    assert!(!ok, "没有开漏实现的芯片包应构建失败：{out}");
    assert!(
        out.contains("没有开漏输出"),
        "报错应点名「没有开漏输出」：{out}"
    );
    assert!(
        out.contains("zl_gpio_init_pin_od"),
        "报错应点名缺的函数：{out}"
    );
    assert!(
        !out.contains("undefined symbol"),
        "应是 C 编译期 #error，不是链接期缺符号：{out}"
    );
    let text = std::fs::read_to_string(&c_path).expect("读 main.c");
    assert!(
        text.contains("#error") && text.contains("st/stm32f401ccu6"),
        "生成的 C 里应有 #error 点名芯片包：\n{text}"
    );
    assert_eq!(array_numbers(&text, "zl_pin_od"), vec![1]);
}

// ══ 4. 只用 `Gpio.OpenDrain` ⇒ 必须装 GPIO **读**钩子（docs/15 S53）══════════
//
// 修前：`spec/stdlib.json` 的 `pinRoles` 把 `Gpio.OpenDrain` 记成 `input: false`
// ⇒ cgen 不装读钩子（读钩子函数生成了、`zl_rt_set_gpio_read_hook` 却没调用）⇒
// 只用开漏的单总线程序（`examples/dht22-read`）在真板上第一次 `is_low()` 就
// `zl: panic: gpio 读：没有装引脚下层驱动`。这条断言钉住两件事**同时成立**：
//   ① 开漏脚**要能读**（装钩子、`is_low()` 落到 `zl_gpio_read`）；
//   ② 开漏脚**仍然是输出**（`zl_kind_flags` = 1 而不是输入位 16，启动走
//      `zl_gpio_init_pin_od`）—— 只改 spec 的 `input` 而不改 cgen 会把输出配成
//      高阻输入，那是另一种"编得过、上板错"。
#[test]
fn open_drain_pin_gets_the_read_hook_but_stays_an_open_drain_output() {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/gpio-open-drain-read-hook");
    fixture(
        &dir,
        "st/stm32f103c8t6",
        &root.join("packages/chip/st/stm32f103c8t6"),
    );
    std::fs::write(
        dir.join("main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph line: Gpio.OpenDrain on chip.pb12\n\n\
         every 100ms {\n  if line.is_low() {\n    line.high()\n  }\n}\n",
    )
    .expect("写夹具源文件");
    let c_path = dir.join("main.c");
    let (ok, log) = run(
        &dir,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().expect("路径"),
            "main.zl",
        ],
    );
    assert!(ok, "只用 Gpio.OpenDrain 的工程应能生成 C 并链接：{log}");
    let text = std::fs::read_to_string(&c_path).expect("读 main.c");

    // ① 读：`is_low()` 走读钩子，且钩子在启动时真的装上
    assert!(
        text.contains("!zl_gpio_read(ZL_PERIPH_line)"),
        "`is_low()` 应生成 `!zl_gpio_read(ZL_PERIPH_line)`：\n{text}"
    );
    assert!(
        text.contains("zl_rt_set_gpio_read_hook(zl_gpio_read_hook_fn)"),
        "只用 `Gpio.OpenDrain` 的工程也必须装 GPIO 读钩子（否则真板第一次 is_low() 就停机）：\n{text}"
    );
    // ② 配：仍然按开漏输出初始化，不是高阻输入
    assert_eq!(
        array_numbers(&text, "zl_kind_flags"),
        vec![1],
        "开漏脚的种类标志应是 1（ZL_KIND_GPIO_OUT），不是 16（ZL_KIND_GPIO_IN）：\n{text}"
    );
    assert_eq!(
        array_numbers(&text, "zl_pin_od"),
        vec![1],
        "开漏脚应进 `zl_pin_od[]`（1 = 开漏）：\n{text}"
    );
    assert!(
        text.contains(
            "if (zl_pin_od[i] != 0u) zl_gpio_init_pin_od(zl_pins[i].port, zl_pins[i].bit);"
        ),
        "启动时应按 `zl_pin_od[]` 调 `zl_gpio_init_pin_od`：\n{text}"
    );
    // ELF 里读钩子与开漏配置都真的链进来了（不是只出现在 C 文本里）
    let elf = dir.join("target/zl-build/thumbv7m-debug-main/app.elf");
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "产物里有未定义符号：{:?}",
        obj.undefined
    );
    for sym in [
        "zl_rt_set_gpio_read_hook",
        "zl_gpio_read_pin",
        "zl_gpio_init_pin_od",
    ] {
        assert!(
            obj.symbols.contains_key(sym),
            "产物里没有符号 `{sym}`；前 40 个：{:?}",
            obj.symbols.keys().take(40).collect::<Vec<_>>()
        );
    }
}
