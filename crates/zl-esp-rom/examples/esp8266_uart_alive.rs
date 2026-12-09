//! **ESP-12E 串口自证一条龙**（示例，不是生产路径）：手写机器码 → ESP8266 镜像 →
//! ROM 串口烧写 → **读回 UART，确认芯片真的在跑我们的字节**。
//!
//! 和 `esp8266_blink` 的区别只有一处，但很关键：点灯程序的输出是**给眼睛看的**
//! （GPIO2 的板载 LED），自动化跑不了；本示例让芯片往 UART0 反复打印
//! `ZL8266-ALIVE`，于是"机器码真的在跑"这件事变成**可读回、可断言**的证据
//! （[`zl_cgen_xtensa::alive`]）。
//!
//! ## 跑法
//!
//! ```text
//! # ① 只打包（不碰串口）
//! cargo run -p zl-esp-rom --example esp8266_uart_alive -- --dump /tmp/esp8266-alive.bin
//!
//! # ② 真烧 ＋ 读回（板上 DTR/RTS 接着 RST/GPIO0 时最省事）
//! cargo run -p zl-esp-rom --example esp8266_uart_alive -- --port /dev/cu.usbserial-310 --auto-reset
//! ```
//!
//! ## 两种自证（`--gpio-check` 切换）
//!
//! | 模式 | 程序 | 期望读回的字节流 | 证明了什么 |
//! | --- | --- | --- | --- |
//! | 缺省（`ZL8266-ALIVE`）| [`zl_cgen_xtensa::alive::alive_program`] | 反复出现 `ZL8266-ALIVE\r\n` | 机器码在跑（编码器→镜像→烧写→引导 全链）|
//! | `--gpio-check` | [`zl_cgen_xtensa::alive::gpio_readback_program`] | 反复出现 `1`（一个字符/轮）| **点灯循环那两条 GPIO 写真的落进了输出锁存器**：置位后与清零后读回 `GPIO_OUT`，差值必须正好是 `1<<2`；不通过就吐 `?` |
//!
//! 为什么要第二种：本机这块 ESP-12E **板上没有 LED**（用户确认），"闪不闪"用眼睛验不了；
//! 而 `GPIO_OUT` 是 `R/W`（TRM v1.7 Appendix 1，PDF p.107）⇒ 可以把"写了"升级成"读回来对上了"。
//!
//! ## 采集波特率：74880（跟 ROM 走，不自己设分频）
//!
//! ROM 引导的横幅在 74880 baud 上（26 MHz 晶振那个分频），本程序**不写 `UART_CLKDIV`**，
//! 直接沿用 ROM 留下的配置 ⇒ 采集端也用 74880。理由见 [`zl_cgen_xtensa::alive`] 的模块头：
//! "ROM 引导后 CPU 实际跑多少 MHz"与分频公式这两条本仓库都还没有真板证据，不猜。
//!
//! ## 退出码
//!
//! * `0`：烧完、复位、并且在 UART 上**真的读到了** `ZL8266-ALIVE`；
//! * `2`：串口/下载模式/烧写失败（stderr 上有原始帧账）；
//! * `3`：打包失败（`--dump` 模式）；
//! * `4`：烧写成功了，但没在 UART 上读到自证短语（**如实报"没验到"，不假装成功**）。

use std::io::Write;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use zl_cgen_xtensa::alive;
use zl_esp_image::esp8266 as img;
use zl_esp_rom::esp8266::{APP_FLASH_OFFSET, Esp8266Rom};
use zl_probe_core::serial_bootloader::{SerialTransport, Transport, TransportError};

/// 采集用的波特率：ROM 引导横幅那个（见模块头）。
const CAPTURE_BAUD: u32 = 74_880;

/// 采集窗口（要够看几行：一行 ~7 ms，2 s 是 200+ 行）。
const CAPTURE_WINDOW: Duration = Duration::from_secs(2);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut port: Option<String> = None;
    let mut baud: u32 = 115_200;
    let mut dump: Option<String> = None;
    let mut window = Duration::from_secs(15);
    let mut auto_reset = false;
    let mut gpio_check = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                port = args.get(i + 1).cloned();
                i += 2;
            }
            "--baud" => {
                baud = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(baud);
                i += 2;
            }
            "--dump" => {
                dump = args.get(i + 1).cloned();
                i += 2;
            }
            "--window" => {
                let secs = args
                    .get(i + 1)
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(15);
                window = Duration::from_secs(secs);
                i += 2;
            }
            "--auto-reset" => {
                auto_reset = true;
                i += 1;
            }
            "--gpio-check" => {
                gpio_check = true;
                i += 1;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("不认识的参数 `{other}`\n\n{USAGE}");
                return ExitCode::from(2);
            }
        }
    }

    // ① 机器码
    println!(
        "── 机器码（zl_cgen_xtensa::alive，{}）──",
        if gpio_check {
            "GPIO 读回自证"
        } else {
            "UART 自证"
        }
    );
    let encoded = if gpio_check {
        alive::gpio_readback_program()
    } else {
        alive::alive_program()
    };
    let program = match encoded {
        Ok(p) => p,
        Err(e) => {
            eprintln!("编码失败：{e}");
            return ExitCode::from(3);
        }
    };
    let pool_len = if gpio_check {
        alive::READBACK_POOL_LEN
    } else {
        alive::POOL_LEN
    };
    let entry = if gpio_check {
        alive::readback_entry_point()
    } else {
        alive::entry_point()
    };
    println!(
        "IRAM 段：0x{:08X} + {} B（常量池 {} B ＋ {} 条指令）　入口 0x{:08X}",
        program.origin,
        program.len(),
        pool_len,
        // `Image::code` 里含常量池，所以指令数要**减掉池**再除 3（`instructions()` 在这里没意义）
        (program.len() - pool_len as usize) / 3,
        entry
    );
    if gpio_check {
        println!(
            "读回判据：置位 bit2 后读 GPIO_OUT 与清零后读 GPIO_OUT 的差值必须 = {} ；通过打 `{}`、不通过打 `{}`",
            alive::GPIO2_MASK,
            char::from(alive::READBACK_OK_BYTE),
            char::from(alive::READBACK_BAD_BYTE)
        );
    } else {
        println!(
            "自证短语：{:?}（{} 字节，每字节一条 movi ＋ 一条 s32i 到 UART0 FIFO 0x{:08X}）",
            std::str::from_utf8(alive::ALIVE_TEXT).unwrap_or("?"),
            alive::ALIVE_TEXT.len(),
            alive::UART0_BASE + u32::from(alive::UART_FIFO_OFFSET as u16)
        );
    }
    println!("字节：{}", hex(&program.code));

    // ② 镜像
    let params = img::HeaderParams::default();
    let ram = img::Segment::new(program.origin, program.code.clone());
    let built = match img::pack_v1(entry, params, &[ram]) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("打包失败：{e}");
            return ExitCode::from(3);
        }
    };
    match img::parse(&built.bytes) {
        Ok(p) => {
            println!("── 镜像 ──");
            println!(
                "v{}　{} B　entry=0x{:08X}　段={:?}　校验和 0x{:02X}（重算 0x{:02X}）",
                p.version,
                built.bytes.len(),
                p.entry,
                p.segments,
                p.checksum,
                p.checksum_recomputed
            );
            println!("SHA-256 {}", zl_pkg::sha256::digest_hex(&built.bytes));
        }
        Err(e) => {
            eprintln!("读回对账失败：{e}");
            return ExitCode::from(3);
        }
    }

    if let Some(path) = dump {
        if let Err(e) = std::fs::write(&path, &built.bytes) {
            eprintln!("写 {path} 失败：{e}");
            return ExitCode::from(3);
        }
        println!("已写入 {path}（{} B）", built.bytes.len());
        return ExitCode::SUCCESS;
    }

    // ③ 烧写
    let Some(port) = port else {
        eprintln!("没有 `--port`（也没有 `--dump`）：不知道该往哪个串口烧。\n\n{USAGE}");
        return ExitCode::from(2);
    };
    let mut rom = match Esp8266Rom::open(&port, baud) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{} {}", e.message, e.notes.join(" "));
            return ExitCode::from(2);
        }
    };
    if auto_reset {
        println!("自动复位（`reset.py` 的 `ClassicReset`）…");
        if let Err(e) = rom.reset_into_bootloader() {
            eprintln!("自动复位失败：{} {}", e.message, e.notes.join(" "));
            return ExitCode::from(2);
        }
    } else {
        println!(
            "── 进下载模式 ──\n现在：①按住板上 FLASH（GPIO0）②点一下 RST ③松开 RST ④别松 FLASH；\
             工具会在 {} s 内一直发 SYNC。",
            window.as_secs()
        );
        let _ = std::io::stdout().flush();
    }
    let (sync, attempts) = match rom.sync_until(window, Duration::from_millis(200)) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("进不了下载模式：{} {}", e.message, e.notes.join(" "));
            for line in frame_lines(&rom) {
                eprintln!("{line}");
            }
            return ExitCode::from(2);
        }
    };
    println!(
        "SYNC 成功（第 {attempts} 次；val=0x{:08X}；尾部 {} 个包）",
        sync.val, sync.tail_packets
    );
    let magic = match rom.identify() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("识别失败：{} {}", e.message, e.notes.join(" "));
            return ExitCode::from(2);
        }
    };
    println!("芯片魔数 0x{magic:08X}（ESP8266 ✓）");
    let report = match rom.flash_image(
        &built.bytes,
        APP_FLASH_OFFSET,
        true,
        magic,
        sync.tail_packets,
    ) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("烧写失败：{} {}", e.message, e.notes.join(" "));
            for line in frame_lines(&rom) {
                eprintln!("{line}");
            }
            return ExitCode::from(2);
        }
    };
    println!(
        "烧写完成：written={} imageLen={} blocks={} checksum=0x{:02X} frames={}",
        report.written, report.image_len, report.blocks, report.checksum, report.frames
    );

    // ④ 读回自证短语：芯片此时已经在跑我们的程序，往 UART0 吐 `ZL8266-ALIVE`。
    println!(
        "── 读回 UART（{CAPTURE_BAUD} baud，{} s）──",
        CAPTURE_WINDOW.as_secs()
    );
    let captured = match capture_uart(rom.link(), CAPTURE_BAUD, CAPTURE_WINDOW) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("读 UART 失败：{e}");
            return ExitCode::from(2);
        }
    };
    println!("收到 {} 字节", captured.len());
    if !captured.is_empty() {
        println!("ASCII：{}", ascii(&captured));
        println!("HEX：{}", hex(&captured));
    }
    if gpio_check {
        let ok = captured
            .iter()
            .filter(|b| **b == alive::READBACK_OK_BYTE)
            .count();
        let bad = captured
            .iter()
            .filter(|b| **b == alive::READBACK_BAD_BYTE)
            .count();
        println!("读回统计：通过 `1` = {ok} 次，失败 `?` = {bad} 次");
        if ok > 0 && bad == 0 {
            println!(
                "✅ GPIO 读回自证通过：{ok} 轮里 `GPIO_OUT` 的 bit2 每一次都正好翻 {mask} \
                 ⇒ 点灯循环的 `GPIO_OUT_W1TS`/`W1TC` 真的落进了输出锁存器\n\
                 （**仍然不证明引脚电压** —— 那要 LED 或示波器；这块板没有 LED，见模块头）",
                mask = alive::GPIO2_MASK
            );
            return ExitCode::SUCCESS;
        }
        eprintln!(
            "❌ GPIO 读回自证没通过（通过 {ok} / 失败 {bad}）—— 说明写 GPIO 输出锁存器的路径有问题，\
             不是「程序没跑」（能吐字符就说明在跑）"
        );
        return ExitCode::from(4);
    }

    if let Some(pos) = find_subslice(&captured, alive::ALIVE_TEXT) {
        let hits = count_subslice(&captured, alive::ALIVE_TEXT);
        println!(
            "✅ 在第 {pos} 字节处读到自证短语 `{}`，共 {hits} 次 ⇒ 机器码在真板上跑起来了",
            std::str::from_utf8(alive::ALIVE_TEXT)
                .unwrap_or("?")
                .trim_end()
        );
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "❌ 烧写是成功的，但 {} s 内没在 UART 上读到 `{}` —— **这一条没验到**。\
             排查顺序：①采集波特率（本示例按 ROM 的 74880 读）②TX 脚有没有接到 USB-TTL 的 RX \
             ③是不是被 ROM 的引导横幅盖掉了（看上面 HEX 里有没有 `ets Jan  8 2013`）",
            CAPTURE_WINDOW.as_secs(),
            std::str::from_utf8(alive::ALIVE_TEXT)
                .unwrap_or("?")
                .trim_end()
        );
        ExitCode::from(4)
    }
}

/// 把串口切到 `baud` 并把接下来 `window` 里到达的字节全收下来。
fn capture_uart(
    link: &mut SerialTransport,
    baud: u32,
    window: Duration,
) -> Result<Vec<u8>, String> {
    link.set_baud(baud)?;
    link.flush_input()?;
    let mut out = Vec::new();
    let deadline = Instant::now() + window;
    let mut buf = [0u8; 1];
    while Instant::now() < deadline {
        match link.read_exact(&mut buf, Duration::from_millis(200)) {
            Ok(()) => out.push(buf[0]),
            Err(TransportError::Timeout { .. }) => {}
            Err(TransportError::Io(m)) => return Err(m),
        }
    }
    Ok(out)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn count_subslice(haystack: &[u8], needle: &[u8]) -> usize {
    if needle.is_empty() || haystack.len() < needle.len() {
        return 0;
    }
    haystack
        .windows(needle.len())
        .filter(|w| *w == needle)
        .count()
}

fn ascii(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| {
            if (0x20..0x7F).contains(b) || *b == b'\r' || *b == b'\n' {
                char::from(*b)
            } else {
                '.'
            }
        })
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn frame_lines(rom: &Esp8266Rom<SerialTransport>) -> Vec<String> {
    rom.frames()
        .iter()
        .enumerate()
        .map(|(i, f)| {
            format!(
                "[{:02}] {:<18} send={} recv={}",
                i + 1,
                f.name,
                zl_probe_core::serial_bootloader::hex_short(&f.sent),
                zl_probe_core::serial_bootloader::hex_short(&f.received)
            )
        })
        .collect()
}

const USAGE: &str = "\
用法：esp8266_uart_alive [选项]

  --port <设备>     串口设备（真烧时必填，例如 /dev/cu.usbserial-310）
  --baud <波特率>   进 ROM 下载用的波特率，缺省 115200（ROM 自动波特率）
  --dump <路径>     只打包并写到这个路径（不碰串口）
  --window <秒>     SYNC 的等待窗口，缺省 15
  --auto-reset      烧之前按 `ClassicReset` 拉 DTR/RTS 自动进下载模式
  --gpio-check      改烧「GPIO 读回」自证程序：验 GPIO_OUT 锁存器是不是真的被翻（没有 LED 的板用这个）
  -h, --help        这一屏

采集固定用 74880 baud（ROM 引导横幅那个），见模块头。";
