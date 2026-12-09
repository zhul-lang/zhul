//! **ESP-12E 点灯一条龙**（示例，不是生产路径）：手写机器码 → ESP8266 镜像 → ROM 串口烧写。
//!
//! 三件事都在本仓库里：
//!
//! 1. 机器码：`zl_cgen_xtensa::blink`（20 条指令 ＋ 16 字节常量池，**不经 MIR**）；
//! 2. 镜像：`zl_esp_image::esp8266`（v1 = ROM 直接搬段的那个格式，见那里的模块头）；
//! 3. 烧写：`zl_esp_rom::esp8266`（SLIP ＋ SYNC/FLASH_BEGIN/FLASH_DATA ＋ `RTS` 硬复位；
//!    **ROM 模式不发 `FLASH_END`**，理由见那模块的 `hard_reset`）。
//!
//! **不调 esptool、不调 xtensa-gcc**：esptool 只在对拍时用（见 `zl-esp-image` 的
//! `esp8266` 模块与 `docs/` 的记录），这里一个外部工具都不碰。
//!
//! ## 跑法
//!
//! ```text
//! # ① 只打包（不碰串口）：产物给 esptool image_info 对拍、或手工烧
//! cargo run -p zl-esp-rom --example esp8266_blink -- --dump /tmp/esp8266-blink.bin
//!
//! # ② 真烧（先按住 FLASH/GPIO0，再点一下 RST，松开 RST，**别松 FLASH**，然后回车）
//! cargo run -p zl-esp-rom --example esp8266_blink -- --port /dev/cu.usbserial-310
//!
//! # ③ 烧完拉一次 RTS 硬复位让芯片跑新程序，LED 应该每 ~200 ms 翻一次
//! ```
//!
//! ## 为什么要人按按键
//!
//! ESP-12E 进下载模式要 **GPIO0 拉低 ＋ 复位**。板上有没有把 RST/GPIO0 接到
//! USB-TTL 的 RTS/DTR（"自动复位电路"）**不是芯片事实**，本仓库不猜：默认流程是
//! "人按按键 + 工具在 `--window` 秒的窗口里一直发 SYNC"。
//!
//! 如果板上确实接了自动复位，可以用 `--auto-reset` 让工具自己拉 DTR/RTS
//! （序列照 esptool `reset.py:61-79` 的 `ClassicReset`：DTR=F → RTS=T → 100 ms →
//! **DTR=T（GPIO0 拉低）** → RTS=F → 50 ms → DTR=F。上一版漏了中间那拍 DTR=T，
//! 于是 GPIO0 全程为高、芯片只会正常启动，`SYNC` 一句都不回）。
//!
//! ## 退出码
//!
//! * `0`：烧完并（默认）让芯片重启了；
//! * `2`：拿不到串口 / 没进下载模式 / 芯片不是 ESP8266 / 传输失败 —— 每条都在 stderr
//!   上给出**原始帧账**与失败那一步的名字；
//! * `3`：只打包模式（`--dump`）里打包失败。

use std::io::Write;
use std::process::ExitCode;
use std::time::Duration;

use zl_cgen_xtensa::blink::{self, BlinkSpec};
use zl_esp_image::esp8266 as img;
use zl_esp_rom::esp8266::{APP_FLASH_OFFSET, Esp8266Rom};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut port: Option<String> = None;
    let mut baud: u32 = 115_200;
    let mut dump: Option<String> = None;
    let mut version: u8 = 1;
    let mut window = Duration::from_secs(30);
    let mut reboot = true;
    let mut auto_reset = false;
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
            "--version" => {
                version = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(1);
                i += 2;
            }
            "--window" => {
                let secs = args
                    .get(i + 1)
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(30);
                window = Duration::from_secs(secs);
                i += 2;
            }
            "--no-reboot" => {
                reboot = false;
                i += 1;
            }
            "--auto-reset" => {
                auto_reset = true;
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
    let spec = BlinkSpec::default();
    let program = match blink::blink_program(spec) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("编码失败：{e}");
            return ExitCode::from(3);
        }
    };
    println!("── 机器码 ──");
    println!(
        "IRAM 段：0x{:08X} + {} B（常量池 {} B ＋ {} 条指令）",
        program.origin,
        program.len(),
        blink::POOL_LEN,
        (program.len() as u32 - blink::POOL_LEN) / 3
    );
    println!(
        "入口：0x{:08X}　延时估算：{:.0} ms @ 80 MHz（{} × {} 轮）",
        blink::entry_point(),
        spec.delay_ms(80_000_000),
        spec.outer,
        spec.inner
    );
    println!("常量池：{:08X?}", blink::literal_pool());
    println!("字节：{}", hex(&program.code));

    // ② 镜像
    let params = img::HeaderParams::default();
    let ram = img::Segment::new(program.origin, program.code.clone());
    let built = match version {
        2 => {
            // v2：IROM 段（映射到 0x40200010）＋ 同一份代码的 IRAM 段。
            // entry 仍指向 IRAM：这样即使 ROM 不肯替我们映射 IROM，代码也在 RAM 里跑得起来
            // （v2 的段本来是"软件引导"搬的，见 `bin_image.py:467-471` 的类注释）。
            let irom = img::Segment::new(img::IROM_MAP_START + 0x10, program.code.clone());
            img::pack_v2(blink::entry_point(), params, Some(&irom), &[ram])
        }
        _ => img::pack_v1(blink::entry_point(), params, &[ram]),
    };
    let built = match built {
        Ok(b) => b,
        Err(e) => {
            eprintln!("打包失败：{e}");
            return ExitCode::from(3);
        }
    };
    // 读回来对账（烧之前先自证：头/段/校验和/CRC 都读得回来）
    match img::parse(&built.bytes) {
        Ok(p) => {
            println!("── 镜像 ──");
            println!(
                "v{}　{} B　entry=0x{:08X}　段={:?}　flash_mode={} size_freq=0x{:02X}",
                p.version,
                built.bytes.len(),
                p.entry,
                p.segments,
                p.flash_mode,
                p.flash_size_freq
            );
            println!(
                "校验和 0x{:02X}（重算 0x{:02X}，{}）",
                p.checksum,
                p.checksum_recomputed,
                if p.checksum == p.checksum_recomputed {
                    "一致"
                } else {
                    "**不一致**"
                }
            );
            if let Some(crc) = p.crc32 {
                println!(
                    "CRC32 0x{crc:08X}（重算 0x{:08X}，{}）",
                    p.crc32_recomputed.unwrap_or(0),
                    if Some(crc) == p.crc32_recomputed {
                        "一致"
                    } else {
                        "**不一致**"
                    }
                );
            }
            println!("SHA-256 {}", zl_pkg::sha256::digest_hex(&built.bytes));
            println!("字节：{}", hex(&built.bytes));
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
        println!("自动复位（拉 DTR/RTS，时序 = esptool `reset.py` 的 `ClassicReset`）…");
        if let Err(e) = rom.reset_into_bootloader() {
            eprintln!("自动复位失败：{} {}", e.message, e.notes.join(" "));
            return ExitCode::from(2);
        }
    }
    println!(
        "── 进下载模式 ──\n现在：①按住板上 FLASH（就是 GPIO0）键 ②点一下 RST 键 ③松开 RST ④别松 FLASH；\
         工具会在 {} s 内一直发 SYNC。",
        window.as_secs()
    );
    let _ = std::io::stdout().flush();
    let (sync, attempts) = match rom.sync_until(window, Duration::from_millis(200)) {
        Ok(v) => v,
        Err(e) => {
            eprintln!(
                "进不了下载模式：{} {}\n（窗口用完了还是没应答：先松开 FLASH 键再重试；还不行就检查 TX/RX 有没有接反、GND 共了没有）",
                e.message,
                e.notes.join(" ")
            );
            eprintln!("── 原始帧账 ──");
            for line in frame_lines(&rom) {
                eprintln!("{line}");
            }
            return ExitCode::from(2);
        }
    };
    println!(
        "SYNC 成功（第 {attempts} 次；val=0x{:08X}；之后又读到 {} 个包{}）",
        sync.val,
        sync.tail_packets,
        if sync.stub_like {
            "；**val=0 像是 stub 而不是 ROM**"
        } else {
            ""
        }
    );
    let magic = match rom.identify() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("识别失败：{} {}", e.message, e.notes.join(" "));
            for line in frame_lines(&rom) {
                eprintln!("{line}");
            }
            return ExitCode::from(2);
        }
    };
    println!("芯片魔数 0x{magic:08X}（ESP8266 ✓）");
    let frames_before_flash = rom.frames().len();
    match rom.flash_image(
        &built.bytes,
        APP_FLASH_OFFSET,
        reboot,
        magic,
        sync.tail_packets,
    ) {
        Ok(report) => {
            println!("── 烧写完成 ──");
            for line in report.summary_lines(&rom.frames()[frames_before_flash..]) {
                println!("{line}");
            }
            for (step, ms) in &report.steps {
                println!("  {step}: {ms} ms");
            }
            if reboot {
                println!(
                    "收尾：拉了一次 RTS 硬复位（`reset.py:114-134` 的 `HardReset`）⇒ ROM 从复位向量\
                     重新启动去跑刚写进 Flash 的程序。\n\
                     现在看 ESP-12E 的板载 LED（GPIO2）：应该每 ~200 ms 翻一次。\n\
                     如果没闪：先按一下 RST；还不行就贴出上面的帧账。"
                );
            } else {
                println!("`--no-reboot` ⇒ 没拉复位，芯片留在 ROM 下载模式（复位后才会跑新程序）。");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("烧写失败：{} {}", e.message, e.notes.join(" "));
            eprintln!("── 原始帧账（含失败的那一条）──");
            for line in frame_lines(&rom) {
                eprintln!("{line}");
            }
            ExitCode::from(2)
        }
    }
}

fn frame_lines(rom: &Esp8266Rom<zl_probe_core::serial_bootloader::SerialTransport>) -> Vec<String> {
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

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

const USAGE: &str = "\
用法：esp8266_blink [选项]

  --port <设备>     串口设备（真烧时必填，例如 /dev/cu.usbserial-310）
  --baud <波特率>   缺省 115200（ROM 自动波特率，`loader.py:257-258`）
  --dump <路径>     只打包并把 .bin 写到这个路径（不碰串口）
  --version <1|2>   镜像版本，缺省 1（ROM 直接搬段的那一版）
  --window <秒>     SYNC 的等待窗口，缺省 30（按按键用）
  --no-reboot       烧完不拉 RTS 复位 ⇒ 芯片留在 ROM 下载模式
  --auto-reset      烧之前拉 DTR/RTS（只在板上确实接了自动复位时有用）
  -h, --help        这一屏";
