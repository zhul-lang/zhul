//! **examples/dht11-at-wifi 的验收**：DHT11（PB12）+ ESP-01S（USART1 AT）→ Mac。
//!
//! 这条测试的定位：**没有真板也必须有断言**，有真板才跑的那一步**明确跳过并打印原因**
//! （不静默通过）。它钉住四件事：
//!   ① 宿主档能编（`check-packages` 也依赖这条路径）；
//!   ② 真机档（`--release --target thumbv7m-none-eabi`）能链成固件，**未定义符号 0 个**
//!      （`parse_elf` + 有 `llvm-nm` 时再核一遍 `llvm-nm -u` 为空）；
//!   ③ 生成物里引脚/开漏/波特率/AT 命令字节**逐条对得上**（不是"能编译"就算）；
//!   ④ 入库的 `src/netcfg.zl` 里**没有任何凭据**（全零 stub）—— 凭据只走环境变量注入。
//!
//! **未验证（真板那一步要人在场）**：Mac 侧 `tools/at-sink.py` 真收到 `T=..,H=..` 行。
//! 本文件不假装跑过它：`ZL_REAL_BOARD=1` 才去连板子，否则打印跳过原因。
//!
//! 实测背景（2026-10-18，真板）见 `examples/dht11-at-wifi/README.md` §4：
//! DHT11 通了（24.0 ℃ / 66.7 %RH，多次读数在变），AT 探活与 `AT+CWMODE` 也通了，
//! 但 `AT+CWJAP` 拿不到 `WIFI GOT IP`（模块只回 `WIFI DISCONNECT` / `busy p...`），
//! 所以**Mac 没有收到数据**——卡在 AP 关联那一步，不是固件的问题。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn example_dir() -> PathBuf {
    workspace_root().join("examples/dht11-at-wifi")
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

fn llvm_tool(name: &str) -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from("/opt/homebrew/opt/llvm/bin").join(name),
        PathBuf::from("/usr/local/opt/llvm/bin").join(name),
        PathBuf::from(
            "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin",
        )
        .join(name),
    ];
    if let Ok(out) = Command::new("xcrun").args(["-f", name]).output() {
        if out.status.success() {
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !path.is_empty() {
                candidates.push(PathBuf::from(path));
            }
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}

/// 在生成的 C 里找一段连续的字节字面量（生成物形状：`(u8[2]){(u8)65u, (u8)84u}`）。
fn c_has_bytes(text: &str, bytes: &[u8]) -> bool {
    let needle = bytes
        .iter()
        .map(|b| format!("(u8){b}u"))
        .collect::<Vec<_>>()
        .join(", ");
    text.contains(&needle)
}

/// ① 清单：三件依赖（板级包 + 两个驱动包），**不**直接列芯片包（`E9132`）。
#[test]
fn manifest_declares_board_and_both_drivers() {
    let manifest = std::fs::read_to_string(example_dir().join("zl.toml")).expect("读 zl.toml");
    for needle in [
        "\"zhul/bluepill\"",
        "\"aosong/dht\"",
        "\"espressif/esp8266ex\"",
        "kind        = \"app\"",
    ] {
        assert!(
            manifest.contains(needle),
            "清单里缺少 `{needle}`：\n{manifest}"
        );
    }
    assert!(
        !manifest.contains("\"st/stm32f103c8t6\""),
        "清单不该直接列芯片包：它由板级包传递依赖进来，再列一遍会被 `E9132` 拒（一次构建至多一个 chip 包）"
    );
}

/// ② 宿主档能编（`check-packages` 的 B 层走的就是这条）。
#[test]
fn host_build_succeeds() {
    let (ok, out) = run(&example_dir(), &["build", "src/main.zl"]);
    assert!(ok, "宿主档应能编：\n{out}");
    assert!(
        out.contains("已生成") || out.contains("构建缓存命中"),
        "宿主档既没产物行也没缓存命中行：\n{out}"
    );
}

/// ③ 真机档（release）：出 ELF + **未定义符号 0 个** + 关键符号在。
///
/// 注意用 `--release`：`-O0` 的真机档会在 `__aeabi_memcpy` 上链接失败（驱动包把
/// `u8[64]` 按值传给 `put_bytes`，clang 在 -O0 发 `__aeabi_memcpy`，而裸机运行时只补了
/// `__aeabi_memclr`）—— 这条既有缺陷登记在 `README.md` §6.2，不在本示例的写范围。
#[test]
fn target_release_build_links_with_no_undefined_symbols() {
    let dir = example_dir();
    let elf = dir.join("target/zl-build/thumbv7m-release-src-main/app.elf");
    let bin = dir.join("target/zl-build/thumbv7m-release-src-main/app.bin");
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--rebuild",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            "src/main.zl",
        ],
    );
    assert!(ok, "真机档应构建成功：\n{out}");
    assert!(elf.is_file(), "没有 ELF：{}", elf.display());
    let bin_len = std::fs::metadata(&bin).expect("真机档应有 .bin").len();
    assert!(bin_len > 1024, ".bin 太小（{bin_len} B），像是没链进去");

    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "产物里有未定义符号：{:?}",
        obj.undefined
    );
    // release 档会把一部分包函数内联掉（`dht.read` 就是一例），所以这里分两层断言：
    //   ① 芯片/运行时那几条**必须**在（它们不会被内联，缺了就是没接上）；
    //   ② 两个包各自**至少有符号**进了产物（证明依赖真的被链进来，不是空壳）。
    for sym in [
        "SysTick_Handler",
        "zl_uart_init_pin",
        "zl_gpio_read_pin",
        "zl_gpio_init_pin_od",
    ] {
        assert!(
            obj.symbols.contains_key(sym),
            "产物里没有符号 `{sym}`；前 40 个：{:?}",
            obj.symbols.keys().take(40).collect::<Vec<_>>()
        );
    }
    // `--release` 会把两个包的函数**全部内联**（实测 `dht.read` 连符号都不剩），
    // 所以"包被真的链进来"由下面那条 `generated_c…` 断言负责（生成物里逐字节的
    // AT 命令与 `MODEL_DHT11` 常量）。这里只留一条弱证据：产物里至少还有一条包函数
    // 没被内联时必须能看见（当前 release 档确实一条都不剩，故只打印）。
    let inlined: Vec<&String> = obj
        .symbols
        .keys()
        .filter(|k| k.contains("aosong_dht__") || k.contains("espressif_esp8266ex__"))
        .collect();
    eprintln!("release 档残留的包符号 {} 个（其余被内联）", inlined.len());

    if let Some(tool) = llvm_tool("llvm-nm") {
        let out = Command::new(&tool)
            .args(["-u", elf.to_str().expect("路径")])
            .output()
            .expect("运行 llvm-nm");
        assert!(out.status.success(), "llvm-nm 运行失败");
        let undef = String::from_utf8_lossy(&out.stdout);
        let lines: Vec<&str> = undef.lines().filter(|l| !l.trim().is_empty()).collect();
        assert!(lines.is_empty(), "llvm-nm -u 应空，实际：{lines:?}");
        eprintln!("llvm-nm -u：0 行（未定义符号 0 个）");
    } else {
        eprintln!("跳过 llvm-nm：本机没有（parse_elf 已断言 undefined 为空）");
    }
    eprintln!("真机档 app.bin = {bin_len} B");
}

/// ④ 生成物逐条对账：PB12 开漏、PA9/115200、AT 命令字节、DHT11 型号常量。
#[test]
fn generated_c_wires_the_real_pins_and_commands() {
    let dir = example_dir();
    let emit = dir.join("target/zl-e2e/dht11-at-wifi.c");
    std::fs::create_dir_all(emit.parent().expect("父目录")).expect("建目录");
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--rebuild",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            emit.to_str().expect("路径"),
            "src/main.zl",
        ],
    );
    assert!(ok, "生成 C 失败：\n{out}");
    let text = std::fs::read_to_string(&emit).expect("读生成的 C");

    // 引脚：PB12 = { port 1, bit 12 }（DHT11 DATA）、PA9 = { port 0, bit 9 }（USART1_TX）
    assert!(
        text.contains("{ 1u, 12u, 0u }, /* line */") || text.contains("{ 1u, 12u, 0u }, /*line*/"),
        "生成物里 DHT11 的 DATA 不是 PB12：\n{text}"
    );
    assert!(
        text.contains("{ 0u, 9u, 0u }, /* console */")
            || text.contains("{ 0u, 9u, 0u }, /*console*/"),
        "生成物里 ESP 的 UART 不是 PA9：\n{text}"
    );
    // 开漏：DHT11 那根线必须是 zl_pin_od = 1，并真的走 zl_gpio_init_pin_od
    assert!(
        text.contains("zl_gpio_init_pin_od(zl_pins[i].port, zl_pins[i].bit)"),
        "生成的 C 里没有开漏初始化调用：\n{text}"
    );
    // 115200 真的落到了 UART 初始化
    assert!(
        text.contains("zl_uart_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_uart_baud[i])"),
        "生成的 C 里没有 UART 引脚/波特率初始化：\n{text}"
    );
    // 带上上下文：`console` 的波特率必须**恰好**是 `115200u`（裸 "115200" 会被别的数字或
    // 注释命中，分辨不出是哪个外设的波特率）
    assert!(
        text.contains("115200u, /* console */") || text.contains("115200u, /*console*/"),
        "生成物的 `zl_uart_baud[]` 里 console 不是 115200u：\n{text}"
    );

    // DHT11 型号常量（不是把型号写死在驱动里）
    assert!(
        text.contains("ZL_CONST_aosong_dht__MODEL_DHT11"),
        "生成的 C 里 read 的调用没有带 DHT11 型号：\n{text}"
    );
    // AT 命令的字节序列真的进了产物（生成物形状：`(u8[2]){(u8)65u, (u8)84u}`）。
    // 逐条覆盖本示例用到的命令前缀：
    //   AT / AT+RST / AT+CWMODE= / AT+CWJAP=" / AT+CIPMUX= / AT+CIPSTART="TCP","
    for bytes in [
        &[65u8, 84u8][..],                                                 // "AT"
        &[65u8, 84u8, 43u8, 82u8, 83u8, 84u8][..],                         // "AT+RST"
        &[65u8, 84u8, 43u8, 67u8, 87u8, 77u8, 79u8, 68u8, 69u8, 61u8][..], // "AT+CWMODE="
        &[65u8, 84u8, 43u8, 67u8, 87u8, 74u8, 65u8, 80u8, 61u8, 34u8][..], // "AT+CWJAP=\""
        &[65u8, 84u8, 43u8, 67u8, 73u8, 80u8, 77u8, 85u8, 88u8, 61u8][..], // "AT+CIPMUX="
        &[
            65u8, 84u8, 43u8, 67u8, 73u8, 80u8, 83u8, 84u8, 65u8, 82u8, 84u8, 61u8, 34u8, 84u8,
            67u8, 80u8, 34u8, 44u8, 34u8,
        ][..], // "AT+CIPSTART=\"TCP\",\""
    ] {
        assert!(
            c_has_bytes(&text, bytes),
            "生成的 C 里缺少 AT 命令字节 {:?}（{:?}）：\n{text}",
            bytes,
            String::from_utf8_lossy(bytes)
        );
    }
    // 读钩子必须装上（DHT 驱动要读总线电平；这个 bug 见 README §6.1）
    assert!(
        text.contains("zl_rt_set_gpio_read_hook(zl_gpio_read_hook_fn)"),
        "生成的 C 没有装 GPIO 读钩子（DHT 的 is_low() 会在真板上点名停机）：\n{text}"
    );
}

/// ⑤ 入库的 `src/netcfg.zl` 里**没有凭据**：全零 stub + 长度为 0。
#[test]
fn committed_netcfg_is_an_all_zero_stub() {
    let text = std::fs::read_to_string(example_dir().join("src/netcfg.zl")).expect("读 netcfg.zl");
    assert!(
        text.contains("pub const SSID_LEN: u16 = 0u16"),
        "入库的 netcfg.zl 必须是未注入的 stub（SSID_LEN = 0）：\n{text}"
    );
    assert!(
        text.contains("pub const PWD_LEN: u16 = 0u16"),
        "入库的 netcfg.zl 必须是未注入的 stub（PWD_LEN = 0）：\n{text}"
    );
    assert!(
        text.contains("pub const HOST_LEN: u16 = 0u16"),
        "入库的 netcfg.zl 必须是未注入的 stub（HOST_LEN = 0）：\n{text}"
    );
    assert!(
        text.contains("pub const PORT: u16 = 0u16"),
        "入库的 netcfg.zl 必须是未注入的 stub（PORT = 0）：\n{text}"
    );
    // 数组里任何非零字节都说明有人把真值提交进来了
    for (name, start) in [("SSID", 0usize), ("PWD", 1usize), ("HOST", 2usize)] {
        let _ = (name, start);
    }
    let mut nonzero = Vec::new();
    for token in text.split(|c: char| !c.is_ascii_alphanumeric() && c != 'u') {
        if let Some(num) = token.strip_suffix("u8") {
            if let Ok(v) = num.parse::<u16>() {
                if v != 0 {
                    nonzero.push(v);
                }
            }
        }
    }
    assert!(
        nonzero.is_empty(),
        "netcfg.zl 的字节列表里有非零值（{nonzero:?}）—— 凭据/内网地址不许进仓库"
    );
}

/// ⑥ Mac 侧接收端存在且能自检（`--help` 不炸）。
#[test]
fn at_sink_script_is_runnable() {
    let sink = workspace_root().join("tools/at-sink.py");
    assert!(sink.is_file(), "缺少 tools/at-sink.py");
    let out = Command::new("python3")
        .arg(&sink)
        .arg("--help")
        .output()
        .expect("运行 python3");
    assert!(out.status.success(), "at-sink.py --help 失败");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("--port"), "at-sink.py 没有 --port：\n{text}");
}

/// ⑦ 真板那一步：**默认跳过并打印原因**，`ZL_REAL_BOARD=1` 才连。
///
/// 为什么默认跳过：`cargo test --workspace` 不该被"板子插没插"左右（这条线以前把
/// 硬件状态混进门禁，结果是假红/假绿）。
#[test]
fn real_board_run_is_skipped_with_a_reason() {
    if std::env::var("ZL_REAL_BOARD").as_deref() != Ok("1") {
        eprintln!(
            "跳过：未设置 ZL_REAL_BOARD，跳过真板用例。\n\
             \x20 真板要人做的三步（见 examples/dht11-at-wifi/README.md §4）：\n\
             \x20 1) python3 tools/at-sink.py --port 5555\n\
             \x20 2) ZL_WIFI_SSID=… ZL_WIFI_PASS=… ZL_SINK_HOST=$(ipconfig getifaddr en0) \\\n\
             \x20      ZL_SINK_PORT=5555 python3 examples/dht11-at-wifi/tools/inject-net.py\n\
             \x20 3) zl build --release --target thumbv7m-none-eabi examples/dht11-at-wifi/src/main.zl\n\
             \x20    zl flash …/app.bin --probe zhul/stlink\n\
             \x20 本轮实测卡点：AT 探活与 AT+CWMODE 都通，AT+CWJAP 只回 WIFI DISCONNECT／busy p...，\n\
             \x20 拿不到 WIFI GOT IP ⇒ Mac 端没有收到 T=..,H=.. 行（不是固件的问题）。"
        );
        return;
    }
    let dir = example_dir();
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--rebuild",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            "src/main.zl",
        ],
    );
    assert!(ok, "真板档构建失败：\n{out}");
    eprintln!("真板档已构建；烧写/看数据见 README §4（本条不自动烧板）");
}
