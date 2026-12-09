//! 语言层 ↔ 芯片 HAL 之间的**两处缺环**（都能在开发机上跑完，不需要硬件）：
//!
//! **A. 真机档的总线 glue**（`crates/zl-cgen`）：语言层的方法模板是**句柄式**的
//! （`zl_i2c_write(ZL_PERIPH_bus, …)`，`spec/stdlib.json`），芯片包按**引脚**实现
//! （`zl_i2c_write_pin(scl_port, scl_bit, addr7, data, n)`，见 `packages/chip/st/…/drivers.h`）。
//! 修前两边对接不上 ⇒ 真机档一用到 `I2c.Master.write()` 就是
//! `rust-lld: error: undefined symbol: zl_i2c_write`。现在 cgen 生成一层薄 glue：
//! 句柄 → `zl_pins[h]`（`periph … on <引脚>` 的 port/bit）→ `*_pin(…)`，并把芯片侧的
//! **具名错误码**映射成语言层 `Ok | Nack | Timeout | ArbitrationLost`。
//!
//! **B. `bind <外设> = <异族替身>` 的族校验**（`crates/zl-hir`）：修前
//! `periph console: Uart(…)` + `bind console = FakeI2c()` **直接通过**（`console.write(…)`
//! 之后按 I²C 解析，源码写着串口、产物却走 I²C 假总线）。现在按 `zl_spec::also()` 校验，
//! 不匹配报 `E3001`。
//!
//! 六条断言（每条一个 `#[test]`）：
//! 1. 真机档 `zl build` 出 ELF 且 **未定义符号 0 个**，glue 与芯片侧 `*_pin` 都在符号表里
//!    （同时用 `llvm-nm` 复核：`-u` 输出为空）；
//! 2. 生成的 C 里**引脚号常量正确**（PB6 → `{ 1u, 6u }`、PA5 → `{ 0u, 5u }`），
//!    且换一条总线（PB10 / PB13）常量跟着变 ⇒ 证明不是写死的；
//! 3. 错误码映射**逐条覆盖**芯片包 `drivers.h` 里的每一个 `ZL_I2C_ERR_*`
//!    （芯片包新增一个码而 glue 没跟进 ⇒ 这条红），且 `nack-*` → `Nack`、
//!    `arbitration-lost` → `ArbitrationLost`、超时族 → `Timeout`、其余 → `Timeout`（保守映射，绝不当 `Ok`）；
//! 4. `Spi.transfer` 的**长度取两个缓冲里较短者**由 glue 算（`wn < rn ? wn : rn`）；
//! 5. 宿主档**不被这层 glue 影响**：宿主档的生成 C 里没有 glue、仍调 `zl_i2c_write(ZL_PERIPH_…, …)`
//!    （假总线那条路），且宿主档能链接成可执行文件；
//! 6. `bind` 的族校验：反例报 `E3001`（断言**报错原文**）、正例（`FakeUart` → `Uart`、
//!    `FakeI2c` → `I2c`）仍通过。
//!
//! **未验证** ✗：真板（本机 ST-Link 不在线）—— SCL/SDA 上拉下的 400 kHz 波形、
//! AT24C02 的 ACK、SPI 模式 0..3 的相位，全都没有硅上数据。这里证明的是
//! 「生成代码正确、符号齐全、错误码不丢」，不是「接上器件就能通」。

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

fn chip_dir() -> PathBuf {
    workspace_root().join("packages/chip/st/stm32f103c8t6")
}

fn drivers_h() -> String {
    std::fs::read_to_string(chip_dir().join("drivers.h")).expect("读芯片包 drivers.h")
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

/// 建一个只依赖芯片包的最小工程（不依赖板级包：总线引脚直接绑 `chip.*`）。
fn chip_project(tag: &str, main: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/periph-glue-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建工程目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/glue-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"总线 glue 验收\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip_dir().display()
        ),
    )
    .expect("写 zl.toml");
    std::fs::write(dir.join("src/main.zl"), main).expect("写 main.zl");
    dir
}

/// 六个方法都用到：这样 glue 的六个入口与芯片侧的六个 `*_pin` 都不会被 `--gc-sections` 回收
/// ⇒ 符号表断言才有意义（只用 `write` 的话，`read`/`probe`/`write` 会被回收，断言会"空过"）。
const BUS_APP: &str = r#"// I²C1（SCL=PB6）+ SPI1（SCK=PA5）都用满方法集：验证句柄 → 引脚函数的完整 glue
import "st/stm32f103c8t6" as chip

periph bus: I2c.Master(speed = Fast) on chip.pb6
periph dev: Spi.Master(mode = 0, hz = 1_000_000) on chip.pa5
periph led: Gpio.Output on chip.pc13

state S = {
  wr:   u8[2] = 0,
  reg:  u8[1] = 0,
  buf:  u8[2] = 0,
  mosi: u8[2] = 0,
  miso: u8[2] = 0,
  code: u8 = 0
}

every 100ms {
  led.toggle()
  state.wr[0] = 0x10u8
  state.wr[1] = 0xA5u8
  state.reg[0] = 0x08u8
  match bus.write(0x50u8, state.wr) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
  match bus.read(0x50u8, inout state.buf) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
  match bus.write_read(0x50u8, state.reg, inout state.buf) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
  if bus.probe(0x50u8) {
    state.code = 0u8
  }
  state.mosi[0] = 0x03u8
  state.mosi[1] = 0x08u8
  dev.transfer(state.mosi, inout state.miso)
  dev.write(state.mosi)
}
"#;

/// 真机档：构建、`llvm-nm` 复核、符号表断言、生成 C 的引脚常量与映射断言。
fn build_bare(tag: &str, main: &str) -> (String, PathBuf) {
    let dir = chip_project(tag, main);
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
        "真机档应当构建成功（修前是 undefined symbol: zl_i2c_write）：\n{log}"
    );
    let source = std::fs::read_to_string(&c).expect("读生成的 C");
    (source, elf)
}

/// 宿主上有 `llvm-nm` 就用它**独立复核**一遍（找不到就打印跳过原因 —— 不假装跑过）。
fn llvm_nm() -> Option<String> {
    for cand in [
        "llvm-nm",
        "/opt/homebrew/opt/llvm/bin/llvm-nm",
        "/usr/local/opt/llvm/bin/llvm-nm",
    ] {
        if Command::new(cand)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(cand.to_string());
        }
    }
    None
}

/// ══ 1. 真机档出 ELF、未定义符号 0 个、glue 与芯片侧 `*_pin` 都在符号表里 ══════════
#[test]
fn bare_build_links_with_glue_and_chip_pin_functions() {
    let (source, elf) = build_bare("link", BUS_APP);
    assert!(!source.contains("undefined symbol"), "{source}");

    let bytes = std::fs::read(&elf).expect("读 ELF");
    assert!(bytes.len() > 1024, "产物太小：{} 字节", bytes.len());
    let o = zl_link::parse_elf(&bytes).expect("产物应当是 ELF");
    assert!(
        o.undefined.is_empty(),
        "真机档产物里有未定义符号（-nostdlib 下就是链接失败）：{:?}",
        o.undefined
    );
    // ① 语言层入口（glue，符号名与 spec 模板/宿主档**逐一相同**）
    for sym in [
        "zl_i2c_write",
        "zl_i2c_read",
        "zl_i2c_write_read",
        "zl_i2c_probe",
        "zl_spi_transfer",
        "zl_spi_write",
    ] {
        assert!(
            o.symbols.contains_key(sym),
            "产物里缺 glue 入口 `{sym}`（真机档的 {sym} 应由 cgen 生成）"
        );
    }
    // ② 芯片侧引脚函数（签名是契约，见 drivers.h）
    for sym in [
        "zl_i2c_init_pin",
        "zl_i2c_write_pin",
        "zl_i2c_read_pin",
        "zl_i2c_write_read_pin",
        "zl_i2c_probe_pin",
        "zl_spi_init_pin",
        "zl_spi_transfer_pin",
        "zl_spi_write_pin",
    ] {
        assert!(
            o.symbols.contains_key(sym),
            "产物里缺芯片包的 `{sym}`：glue 没有真的落到引脚函数上（或被 gc 掉了）"
        );
    }
    // ③ 初始化真的接上了（否则任务里的调用会落到 not-init 的具名错误）
    let main_init_i2c = source.find("zl_i2c_pins_init();");
    let main_init_spi = source.find("zl_spi_pins_init();");
    let boot = source.find("int zl_main(void) {");
    assert!(
        main_init_i2c.is_some_and(|p| boot.is_some_and(|b| p > b)),
        "`zl_i2c_pins_init()` 应当在 `zl_main` 里被调用：{source}"
    );
    assert!(
        main_init_spi.is_some_and(|p| boot.is_some_and(|b| p > b)),
        "`zl_spi_pins_init()` 应当在 `zl_main` 里被调用：{source}"
    );
    assert!(
        source.contains("zl_i2c_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_i2c_hz[i]);"),
        "总线初始化应当用**绑定引脚**：{source}"
    );

    // ④ `llvm-nm -u` 独立复核（有工具才跑；没有就打印跳过原因）
    let Some(nm) = llvm_nm() else {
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
    for sym in ["zl_i2c_write_pin", "zl_spi_transfer_pin", "zl_i2c_write"] {
        assert!(all.contains(sym), "llvm-nm 的符号表里应有 `{sym}`：{all}");
    }
}

/// ══ 2. 引脚号常量来自 `on <引脚>`：值正确，且换总线就跟着变 ═══════════════════════
#[test]
fn glue_pin_constants_come_from_the_bind_expression() {
    let (source, _elf) = build_bare("pins", BUS_APP);
    // PB6 = 端口 B（1）/ 位 6；PA5 = 端口 A（0）/ 位 5；PC13 = 端口 C（2）/ 位 13
    for want in [
        "{ 1u, 6u, 0u }, /* bus */",
        "{ 0u, 5u, 0u }, /* dev */",
        "{ 2u, 13u, 0u }, /* led */",
        "32u, /* bus（I2c） */",
        "64u, /* dev（Spi） */",
        "400000u, /* bus */",
        "1000000u, /* dev */",
        "0u, /* dev */",
    ] {
        assert!(
            source.contains(want),
            "生成的 C 缺少：{want}\n----\n{source}"
        );
    }
    // `Fast` → 400 kHz、`hz = 1_000_000` → 1000000；**没有**把 `speed` 落到 PWM 那种表上
    assert!(
        !source.contains("zl_pwm_hz[]"),
        "I²C/SPI 的 `speed`/`hz` 不该被当成 PWM 频率：{source}"
    );

    // 换一条总线（I²C2 = PB10/PB11、SPI2 = PB13）⇒ 常量必须跟着绑定的引脚走
    let other = r#"import "st/stm32f103c8t6" as chip

periph bus2: I2c.Master(speed = Standard) on chip.pb10
periph dev2: Spi.Master(mode = 3, hz = 500_000) on chip.pb13

state S = {
  wr: u8[1] = 0,
  code: u8 = 0
}

every 100ms {
  state.wr[0] = 0x01u8
  match bus2.write(0x20u8, state.wr) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
}
"#;
    let (source2, _) = build_bare("pins2", other);
    for want in [
        "{ 1u, 10u, 0u }, /* bus2 */",
        "{ 1u, 13u, 0u }, /* dev2 */",
        "100000u, /* bus2 */",
        "500000u, /* dev2 */",
        "3u, /* dev2 */",
    ] {
        assert!(
            source2.contains(want),
            "换到 I²C2/SPI2 后生成的 C 应当有：{want}\n----\n{source2}"
        );
    }
    // 反证：没有把 PB6/PA5 的常量带过来（说明常量真的来自 `on`，不是模板里写死的）
    assert!(
        !source2.contains("{ 1u, 6u, 0u }") && !source2.contains("{ 0u, 5u, 0u }"),
        "PB6/PA5 的常量不该出现在绑 PB10/PB13 的产物里：{source2}"
    );
}

/// ══ 3. 错误码映射：逐条覆盖芯片包的每一个 `ZL_I2C_ERR_*`，且**绝不当 Ok** ═════════
#[test]
fn glue_maps_every_chip_error_code_and_never_silently_ok() {
    let (source, _elf) = build_bare("codes", BUS_APP);
    // 芯片包定义了哪些码（唯一来源：drivers.h —— 不在这里手抄一份名单）
    let mut codes: Vec<String> = Vec::new();
    for line in drivers_h().lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("#define ") else {
            continue;
        };
        let Some(name) = rest.split_whitespace().next() else {
            continue;
        };
        if name.starts_with("ZL_I2C_ERR_") && !codes.iter().any(|c| c == name) {
            codes.push(name.to_string());
        }
    }
    assert!(
        codes.len() >= 15,
        "drivers.h 里应至少 15 个 ZL_I2C_ERR_*（nack/timeout/bus-error/…），实际 {}",
        codes.len()
    );
    for code in &codes {
        assert!(
            source.contains(code.as_str()),
            "glue 没覆盖芯片侧错误码 `{code}`：新码必须显式决定归到哪个变体\
             （保守映射也算，但要在 zl_i2c_tag 里写出来）\n----\n{source}"
        );
    }
    // 三个变体各自的代表码必须在**对应的分支**里（不是随便出现在注释里）：
    // 取 `zl_i2c_tag` 的函数体，对每个 `case CODE:` 找到它之后**第一个** `return`
    // 用的 tag，与期望比对（这样"注释里提到过"不算数）。
    let body_at = source
        .find("static u8 zl_i2c_tag(int rc) {")
        .unwrap_or_else(|| panic!("生成的 C 里没有 `zl_i2c_tag`：{source}"));
    let body_end = source[body_at..]
        .find("\n}\n")
        .map(|p| body_at + p)
        .unwrap_or(source.len());
    let body = &source[body_at..body_end];
    let tag_of = |code: &str| -> String {
        let at = body
            .find(&format!("case {code}:"))
            .unwrap_or_else(|| panic!("`case {code}` 不在映射里：{body}"));
        let rest = &body[at..];
        let ret = rest
            .find("return ZL_I2C_TAG_")
            .unwrap_or_else(|| panic!("`{code}` 后面没有 return：{rest}"));
        let tail = &rest[ret + "return ".len()..];
        tail.split([';', ' '])
            .next()
            .unwrap_or_default()
            .to_string()
    };
    for (code, tag) in [
        ("ZL_I2C_ERR_NACK_ADDR", "ZL_I2C_TAG_NACK"),
        ("ZL_I2C_ERR_NACK_DATA", "ZL_I2C_TAG_NACK"),
        ("ZL_I2C_ERR_ARLO", "ZL_I2C_TAG_ARBITRATION_LOST"),
        ("ZL_I2C_ERR_TIMEOUT_BUSY", "ZL_I2C_TAG_TIMEOUT"),
        ("ZL_I2C_ERR_TIMEOUT_START", "ZL_I2C_TAG_TIMEOUT"),
        ("ZL_I2C_ERR_TIMEOUT_ADDR", "ZL_I2C_TAG_TIMEOUT"),
        ("ZL_I2C_ERR_TIMEOUT_TXE", "ZL_I2C_TAG_TIMEOUT"),
        ("ZL_I2C_ERR_TIMEOUT_BTF", "ZL_I2C_TAG_TIMEOUT"),
        ("ZL_I2C_ERR_TIMEOUT_RXNE", "ZL_I2C_TAG_TIMEOUT"),
        ("ZL_I2C_ERR_TIMEOUT_STOP", "ZL_I2C_TAG_TIMEOUT"),
        // 保守映射的五个：显式列出，落到 Timeout
        ("ZL_I2C_ERR_NO_BUS", "ZL_I2C_TAG_TIMEOUT"),
        ("ZL_I2C_ERR_NOT_INIT", "ZL_I2C_TAG_TIMEOUT"),
        ("ZL_I2C_ERR_HZ", "ZL_I2C_TAG_TIMEOUT"),
        ("ZL_I2C_ERR_BERR", "ZL_I2C_TAG_TIMEOUT"),
        ("ZL_I2C_ERR_OVR", "ZL_I2C_TAG_TIMEOUT"),
    ] {
        assert_eq!(tag_of(code), tag, "`{code}` 应当归到 `{tag}`：\n{body}");
    }
    // 底线：`Ok` 只由 `ZL_I2C_OK` 产生
    let ok_branch = source
        .find("case ZL_I2C_OK: return ZL_I2C_TAG_OK;")
        .unwrap_or_else(|| {
            panic!("映射里应当有 `case ZL_I2C_OK: return ZL_I2C_TAG_OK;`：{source}")
        });
    let _ = ok_branch;
    assert_eq!(
        source.matches("ZL_I2C_TAG_OK").count(),
        2,
        "`ZL_I2C_TAG_OK` 只该出现两次（宏定义 + `ZL_I2C_OK` 那一个 case）—— \
         多一处就可能把失败当成功：{source}"
    );
    // 判别值 = spec 的声明序（`Ok | Nack | Timeout | ArbitrationLost` ⇒ 0/1/2/3），
    // 与宿主档 `zl_rt_host.c` 的 ZL_I2C_OK/NACK/TIMEOUT 同一口径。
    for (i, tag) in ["OK", "NACK", "TIMEOUT", "ARBITRATION_LOST"]
        .iter()
        .enumerate()
    {
        let want = format!("#define ZL_I2C_TAG_{tag} {i}u");
        assert!(
            source.contains(&want),
            "判别值必须等于 spec 的声明序，缺：{want}\n----\n{source}"
        );
    }
}

/// ══ 4. SPI：长度取较短者由 glue 算；错误**点名停机**（语言层返回 `()` 没有错误通道）══
#[test]
fn spi_glue_takes_the_shorter_length_and_panics_on_named_errors() {
    let (source, _elf) = build_bare("spi", BUS_APP);
    assert!(
        source.contains("zl_spi_len(wn < rn ? wn : rn)"),
        "`Spi.transfer` 的长度必须取两个缓冲里较短的那个（由 glue 算）：{source}"
    );
    assert!(
        source.contains("if (rc != ZL_SPI_OK) zl_panic(zl_spi_error_name(rc));"),
        "SPI 失败必须**点名停机**（`transfer` 没有错误通道，静默返回半截 MISO 更糟）：{source}"
    );
    // SPI 的入参顺序是 `(sck_port, sck_bit, tx, rx, n)`：两个缓冲都在，`n` 是较短者
    assert!(
        source.contains("zl_spi_transfer_pin(zl_pins[h].port, zl_pins[h].bit, w, r,"),
        "glue 应当把绑定引脚与两个缓冲一起交给芯片侧 `zl_spi_transfer_pin`：{source}"
    );
    assert!(
        source.contains("zl_spi_write_pin(zl_pins[h].port, zl_pins[h].bit, w, zl_spi_len(n))"),
        "`Spi.write` 应当落到 `zl_spi_write_pin`（丢掉回读）：{source}"
    );
    // I²C 的三个数据入口都带 7 位地址检查（10 位地址今天表达不出来，也不静默截断）
    assert_eq!(
        source.matches("zl_i2c_addr(addr);").count(),
        4,
        "write / read / write_read / probe 四个入口都要检查 7 位地址：{source}"
    );
}

/// ══ 5. 宿主档不受影响：没有 glue，仍走假总线那条路，且能链接成可执行文件 ═════════
#[test]
fn host_target_keeps_the_fake_bus_path() {
    let app = r#"// 宿主档：没有 `bind` 时 `I2c.Master` 仍然是"运行期点名停机"的假总线语义 ——
// 关键是**不能**把真机档的 glue 发到宿主档（否则链接会撞上 zl_rt_host.c 的定义）。
periph bus: I2c.Master(speed = Standard)
periph dev: Spi.Master(mode = 0, hz = 1_000_000)

state S = {
  wr: u8[1] = 0,
  code: u8 = 0
}

every 100ms {
  state.wr[0] = 0x01u8
  match bus.write(0x20u8, state.wr) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
}
"#;
    let dir = chip_project("host", app);
    let c = dir.join("host.c");
    let exe = dir.join("host.out");
    let (ok, log) = sh(Command::new(zl()).current_dir(&dir).args([
        "build",
        "--rebuild",
        "--emit-c",
        c.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
        "src/main.zl",
    ]));
    assert!(ok, "宿主档应当仍然构建成功：\n{log}");
    let source = std::fs::read_to_string(&c).expect("读宿主档生成的 C");
    assert!(
        !source.contains("总线 glue"),
        "宿主档不该生成真机档的 glue（宿主档由 zl_rt_host.c 的假总线实现）：{source}"
    );
    assert!(
        source.contains("zl_i2c_write(ZL_PERIPH_bus,"),
        "宿主档应当仍按 spec 模板调 `zl_i2c_write(ZL_PERIPH_bus, …)`：{source}"
    );
    assert!(
        !source.contains("zl_i2c_write_pin"),
        "宿主档不该引用芯片侧的 `*_pin` 函数（宿主没有寄存器）：{source}"
    );
    assert!(exe.exists(), "宿主档产物应当存在：{}", exe.display());
}

/// ══ 6. `bind` 的族校验：异族报 `E3001`（断言原文），同族仍通过 ═══════════════════
#[test]
fn bind_rejects_a_test_double_from_another_family() {
    // 反例：串口句柄被换成 I²C 假总线（修前**直接通过**，源码说串口、产物走 I²C）
    let bad = r#"periph console: Uart(baud = 115_200)
state S = { n: u8 = 0 }
every 100ms { }
test "异族替身必须被拒" {
  bind console = FakeI2c()
  assert state.n == 0u8
}
"#;
    let dir = chip_project("bind-bad", bad);
    let (ok, out) = sh(Command::new(zl())
        .current_dir(&dir)
        .args(["test", "src/main.zl"]));
    assert!(!ok, "异族替身应当报错（退出码非 0）：{out}");
    assert!(
        out.contains("error[E3001]"),
        "应当报 `E3001`（类型不匹配）：{out}"
    );
    assert!(
        out.contains("期望 Uart，实际 FakeI2c（替换 I2c）"),
        "报错原文应当点名两个族：{out}"
    );
    assert!(
        out.contains("`bind` 的右值必须是**替换该外设能力族**的替身"),
        "note 应当说清怎么改：{out}"
    );
    assert!(
        out.contains("`console` 是 `Uart`（Uart 族）"),
        "note 应当点名被绑定项的种类与族：{out}"
    );

    // 反例②：GPIO 输出脚被换成模拟量假器件（`Gpio` 族 ≠ `AnalogIn` 族）
    let bad2 = r#"periph led: Gpio.Output
state S = { n: u8 = 0 }
every 100ms { }
test "异族替身必须被拒（Gpio ← FakeAnalog）" {
  bind led = FakeAnalog()
  assert state.n == 0u8
}
"#;
    let dir2 = chip_project("bind-bad2", bad2);
    let (ok2, out2) = sh(Command::new(zl())
        .current_dir(&dir2)
        .args(["test", "src/main.zl"]));
    assert!(!ok2, "`bind led = FakeAnalog()` 应当报错：{out2}");
    assert!(
        out2.contains("期望 Gpio，实际 FakeAnalog（替换 AnalogIn）"),
        "报错原文应当点名两个族：{out2}"
    );

    // 正例①：同族替身（Uart ← FakeUart）仍然通过，并且**真的跑**
    let good = r#"periph console: Uart(baud = 115_200)
state S = { n: u8 = 0 }
every 100ms { }
test "同族替身仍然通过" {
  bind console = FakeUart(rx = [0x41u8, 0x0Au8])
  assert console.served() == 0u32
  assert console.bytes() == 0u32
}
"#;
    let dir3 = chip_project("bind-good-uart", good);
    let (ok3, out3) = sh(Command::new(zl())
        .current_dir(&dir3)
        .args(["test", "src/main.zl"]));
    assert!(ok3, "同族替身（FakeUart → Uart）应当仍然通过：{out3}");
    assert!(out3.contains("全部 1 个测试通过"), "{out3}");
    assert!(!out3.contains("E3001"), "正例不该报 E3001：{out3}");

    // 正例②：I²C ← FakeI2c（`periph_bus` 那条路径不能被这条校验误伤）
    let good2 = r#"periph bus: I2c.Master(speed = Standard)
state S = {
  wr: u8[1] = 0,
  code: u8 = 0
}
every 100ms { }
test "同族替身仍然通过（I2c ← FakeI2c）" {
  bind bus = FakeI2c()
  state.wr[0] = 0x10u8
  match bus.write(0x50u8, state.wr) {
    Ok => { state.code = 0u8 }
    Nack => { state.code = 0xE1u8 }
    Timeout => { state.code = 0xE2u8 }
    ArbitrationLost => { state.code = 0xE3u8 }
  }
  assert state.code == 0u8
}
"#;
    let dir4 = chip_project("bind-good-i2c", good2);
    let (ok4, out4) = sh(Command::new(zl())
        .current_dir(&dir4)
        .args(["test", "src/main.zl"]));
    assert!(ok4, "同族替身（FakeI2c → I2c）应当仍然通过：{out4}");
    assert!(out4.contains("全部 1 个测试通过"), "{out4}");
    assert!(!out4.contains("E3001"), "正例不该报 E3001：{out4}");
    let _ = Path::new(".");
}
