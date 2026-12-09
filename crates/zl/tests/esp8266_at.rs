//! ESP8266EX（ESP8266 AT 指令）驱动包 + 示例的**可执行验收**。
//!
//! 这一层把"驱动到底对不对"钉进门禁，而不是只跑一次给人看：
//!   · 驱动包自带的 `test` 块（纯解析：行分类 / `+IPD` 头 / 错误码 / 被动模式）；
//!   · 示例里的**脚本化回包**断言（`FakeUart(rx = […])` → 逐字节对账 + 结论 + 字节数）；
//!   · 注入脚本本身的**边界**（越界字节、非字面量元素都要**点名报错**，不许静默当空脚本）；
//!   · 替身句柄作形参的语言规则（可以传给"它替换的能力族"，不能传给别的族）。
//!
//! 为什么值得存在：`FakeUart` 以前只能查收发**计数**，注入不了模块回包 —— 于是
//! "协议驱动"在宿主档只能断言"能编译"。现在这条链路上每一格都有数字对账。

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

fn pkg_dir() -> PathBuf {
    workspace_root().join("packages/driver/espressif/esp8266ex")
}

/// 驱动包自带测试：`zl test` 在宿主档跑纯解析断言（不需要硬件、不需要替身）。
#[test]
fn driver_package_ships_its_own_unit_tests() {
    let file = pkg_dir().join("src/lib.zl");
    let (ok, out) = run(&workspace_root(), &["test", file.to_str().unwrap()]);
    assert!(ok, "驱动包自带测试应当通过：{out}");
    assert!(
        out.contains("全部 10 个测试通过"),
        "驱动包应有 10 个测试（行分类/`+IPD` 头/错误码/被动模式/工具函数）：{out}"
    );
    // 关键断言名必须在输出里（否则"测试通过了"可能是别的测试）
    for name in [
        "+IPD 头：单连接 +IPD,5: → Payload(5)",
        "+IPD 头：多连接 +IPD,2,123: → Payload(123)（link ID 不是长度）",
        "AT+CWJAP 的错误码：+CWJAP:2 → 2（密码错）",
    ] {
        assert!(out.contains(name), "应包含断言「{name}」：{out}");
    }
}

/// 示例的**脚本化回包**断言：16 条，逐字节对账。
#[test]
fn example_asserts_driver_behaviour_against_scripted_bytes() {
    let file = workspace_root().join("examples/esp8266-at/src/main.zl");
    let (ok, out) = run(&workspace_root(), &["test", file.to_str().unwrap()]);
    assert!(ok, "示例的脚本化断言应当全过：{out}");
    assert!(
        out.contains("全部 16 个测试通过"),
        "示例应有 16 个测试：{out}"
    );
    for name in [
        "完整流程：CWMODE → CWJAP → CIPMUX → CIPSTART → CIPSEND+数据 → CIPCLOSE",
        "+IPD 单连接帧：长度前缀读载荷，尾随 CRLF 留在缓冲里（分片边界）",
        "分片/多包：feed 追加的字节按调用边界各出一帧（served 逐次对账）",
        "超长帧：载荷放不下 → Oversize(70)，但按长度读干净（后面的 OK 不受影响）",
        "超时路径 ①：期限到点（now() 已过 timeout_ms）→ Timeout，一个字节都不吃",
        "CIPSEND busy：提示符没等到就**不发数据**（发送字节数不变）",
    ] {
        assert!(out.contains(name), "应包含断言「{name}」：{out}");
    }
}

/// 建一个最小工程：依赖真实芯片包与**这个驱动包**，用来验注入脚本的边界。
fn script_project(tag: &str, main: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/esp8266-at-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let chip = root.join("packages/chip/st/stm32f103c8t6");
    let drv = pkg_dir();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"acme/at-probe\"\nversion     = \"0.1.0\"\nkind        = \"app\"\n\
             description = \"注入脚本边界探针\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n\
             \"espressif/esp8266ex\" = {{ path = \"{}\" }}\n",
            chip.display(),
            drv.display()
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/main.zl"), main).unwrap();
    dir
}

/// 注入字节越界 → **点名**报错（以前这类整数字面量会让注入静默变成 0）。
#[test]
fn out_of_range_injected_bytes_are_reported() {
    let dir = script_project(
        "rx-range",
        "import \"st/stm32f103c8t6\" as chip\nimport \"espressif/esp8266ex\" as esp\n\n\
         periph console: Uart(baud = 115_200) on chip.pa9\n\n\
         state S = { line: esp.LineBuf = 0, payload: esp.Buf = 0 }\n\n\
         every 100ms { }\n\n\
         test \"越界注入\" {\n  bind console = FakeUart(rx = [79u8, 300u8])\n  assert console.rx_len() == 2u16\n}\n",
    );
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(!ok, "越界字节应当被拒：{out}");
    assert!(out.contains("error[E8002]"), "应报 E8002：{out}");
    assert!(out.contains("0..=255"), "应说清合法范围：{out}");
    assert!(
        out.contains("第 2 个"),
        "应点名是第几个元素（不靠猜）：{out}"
    );
}

/// 注入数组里放**非字面量**（`rx = [esp.CR, esp.LF]`）→ 点名报错，不许静默当空脚本。
///
/// 这条是防"断言在空气上"的：如果它被静默当成空脚本，测试里的 `Timeout` 断言反而会过。
#[test]
fn non_literal_injected_elements_are_reported() {
    let dir = script_project(
        "rx-nonliteral",
        "import \"st/stm32f103c8t6\" as chip\nimport \"espressif/esp8266ex\" as esp\n\n\
         periph console: Uart(baud = 115_200) on chip.pa9\n\n\
         state S = { line: esp.LineBuf = 0, payload: esp.Buf = 0 }\n\n\
         every 100ms { }\n\n\
         test \"非字面量注入\" {\n  bind console = FakeUart(rx = [esp.CR, esp.LF])\n  assert console.rx_len() == 2u16\n}\n",
    );
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(!ok, "非字面量元素应当被拒：{out}");
    assert!(out.contains("error[E8002]"), "应报 E8002：{out}");
    assert!(
        out.contains("不是整数字面量"),
        "应说清「注入数据必须是整数字面量」：{out}"
    );
}

/// 语义：`served()` 只数**交付给程序**的接收字节；`feed()` 之后接着数。
#[test]
fn served_counts_only_bytes_handed_to_the_program() {
    let dir = script_project(
        "served",
        "import \"st/stm32f103c8t6\" as chip\nimport \"espressif/esp8266ex\" as esp\n\n\
         periph console: Uart(baud = 115_200) on chip.pa9\n\n\
         state S = { line: esp.LineBuf = 0, payload: esp.Buf = 0, b: u8 = 0 }\n\n\
         every 100ms { }\n\n\
         test \"served 计数\" {\n  bind console = FakeUart(rx = [79u8, 75u8, 13u8, 10u8])\n\
           assert console.served() == 0u32\n\
           assert console.rx_len() == 4u16\n\
           match console.read() {\n    b => { state.b = b }\n    Empty => { assert false }\n  }\n\
           assert state.b == 79u8\n\
           assert console.served() == 1u32\n\
           assert console.rx_len() == 3u16\n\
           console.feed([65u8])\n\
           assert console.rx_len() == 4u16\n\
           assert console.served() == 1u32\n\
         }\n",
    );
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(ok, "served/feed 的计数断言应当通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// 语言规则：`bind` 之后的句柄**可以**传给"它替换的能力族"的形参（驱动包收 `Uart`），
/// 但**不能**传给别的族（`Gpio.Output`）—— 两个方向都要断言，否则分不清"放开了"与"没检查"。
#[test]
fn a_bound_fake_handle_can_be_passed_to_its_own_family_but_not_another() {
    let base = "import \"st/stm32f103c8t6\" as chip\n\n\
                periph console: Uart(baud = 115_200) on chip.pa9\n\
                periph led: Gpio.Output on chip.pc13\n\n\
                state S = { line: u8[96] = 0 }\n\n\
                fn want_uart(u: Uart) -> u16 {\n  let n: u16 = u.rx_len()\n  n\n}\n\n\
                fn want_gpio(g: Gpio.Output) {\n  g.high()\n}\n\n\
                every 100ms { }\n\n";
    // ① 传给被替换的族 → 合法（驱动包就是这样收句柄的）
    let dir = script_project(
        "fake-to-own-family",
        &format!(
            "{base}test \"替身句柄传给自己替换的族\" {{\n  bind console = FakeUart(rx = [79u8, 75u8])\n  assert want_uart(console) == 2u16\n}}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "src/main.zl"]);
    assert!(ok, "FakeUart 句柄传给 Uart 形参应当合法：{out}");

    // ② 传给别的族 → 仍然报类型不符
    let dir = script_project(
        "fake-to-other-family",
        &format!(
            "{base}test \"替身句柄不能传给别的族\" {{\n  bind console = FakeUart(rx = [79u8])\n  want_gpio(console)\n}}\n"
        ),
    );
    let (ok, out) = run(&dir, &["check", "src/main.zl"]);
    assert!(!ok, "FakeUart 句柄传给 Gpio.Output 形参应当报错：{out}");
    assert!(out.contains("error[E3001]"), "应报类型不符：{out}");
}
