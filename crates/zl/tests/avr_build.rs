//! **AVR 自研后端接进 `zl build`**（`--target zhul/avr`）：MIR → AVR 机器码 →
//! **我们自己的 Intel HEX**，一个外部工具都不调。
//!
//! 这一层要守住四件事（每条都在真板上走过一遍，见 `crates/zl-probe/src/avr_stk500.rs`
//! 模块头的线上字节）：
//!
//! 1. **产物是 HEX**：`app.hex` + 同字节的 `app.bin`，HEX 逐条记录校验和自洽；
//! 2. **形状对**：向量 0 = `JMP __reset__`、向量 16（TIMER0_OVF）= `JMP __isr__`，
//!    32 KB 的 ATmega328P 用 **4 字节 JMP 向量**；
//! 3. **不调外部工具**：把 `PATH` 清空也照样出产物（`avr-gcc` / `avr-objcopy` / `clang`
//!    一个都不需要）—— 这是自研后端最容易被悄悄破坏的性质；
//! 4. **不兼容的选项点名**：`--emit-c` / `--run` / `--backend clang` 都是 `E8003`，
//!    不静默忽略、也不产出半成品。

use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

/// 三条用例都往**同一个产物目录**里构建（目录名只由示例名 + 档位决定），
/// 而 `cargo test` 默认并行 ⇒ 用一把锁串起来（否则一个用例的 `remove_dir_all`
/// 会把另一个的构建中途铲掉，红的却是"产物不存在"）。
static BUILD_LOCK: Mutex<()> = Mutex::new(());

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

/// 产物目录（与 `zl build` 的 slug 规则一致：`target/zl-build/avr-<profile>-<示例>-main`）。
fn out_dir(profile: &str) -> PathBuf {
    workspace_root().join(format!("target/zl-build/avr-{profile}-blink-uno-main"))
}

fn build(args: &[&str], path_override: Option<&str>) -> (bool, String) {
    let mut cmd = Command::new(zl());
    cmd.args(args).current_dir(workspace_root());
    if let Some(p) = path_override {
        cmd.env("PATH", p);
    }
    let out = cmd.output().expect("运行 zl build");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

const BUILD_AVR: &[&str] = &[
    "build",
    "--target",
    "zhul/avr",
    "examples/blink-uno/main.zl",
];

/// 解析我们自己的 Intel HEX：返回字节序列（**独立实现**，与写出端互相对账）。
fn parse_hex(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut expect = 0u32;
    for line in text.lines() {
        let body = line
            .strip_prefix(':')
            .unwrap_or_else(|| panic!("记录必须以 `:` 开头：{line}"));
        assert_eq!(body.len() % 2, 0, "十六进制字符成对：{line}");
        let bytes: Vec<u8> = (0..body.len() / 2)
            .map(|i| u8::from_str_radix(&body[i * 2..i * 2 + 2], 16).unwrap())
            .collect();
        assert_eq!(bytes.len(), bytes[0] as usize + 5, "长度字段自洽：{line}");
        // 整条记录（含校验和字节）求和 ≡ 0 (mod 256)
        let sum = bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b));
        assert_eq!(sum, 0, "记录校验和不对：{line}");
        match bytes[3] {
            0x00 => {
                let addr = (u32::from(bytes[1]) << 8) | u32::from(bytes[2]);
                assert_eq!(addr, expect, "记录地址必须连续：{line}");
                out.extend_from_slice(&bytes[4..4 + bytes[0] as usize]);
                expect += u32::from(bytes[0]);
            }
            0x01 => break,
            other => panic!("没见过的记录类型 0x{other:02X}：{line}"),
        }
    }
    out
}

/// `JMP` 的 22 位字地址：`1001 010k kkkk 110k` + k15..k0（手册 p.89）。
fn jmp_target(w1: u16, w2: u16) -> u32 {
    let k21_17 = u32::from(w1 >> 4) & 0x1F;
    let k16 = u32::from(w1 & 0x0001);
    (k21_17 << 17) | (k16 << 16) | u32::from(w2)
}

/// 把产物读回来核一遍形状：向量表（17 条 4 字节 `JMP`）+ 复位入口 + Timer0 的 ISR 向量。
///
/// 抽成一个函数是为了让"空 PATH"和"默认后端"两条用例也**读回产物核对**，
/// 而不是只断言"文件存在"（那种断言在门禁里会被判成弱断言，也确实什么都证明不了）。
fn assert_image_shape(bin: &[u8]) {
    assert_eq!(bin.len() % 2, 0, "AVR 的指令是 2 字节对齐的");
    assert!(bin.len() >= 17 * 4 + 2, "产物至少要有向量表 + 一条指令");
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // TIMER0_OVF = 16 ⇒ 17 条向量；32 KB 的 328P 用 **4 字节 JMP**（不是 2 字节 RJMP）
    const N_VEC: usize = 17;
    for v in 0..N_VEC {
        assert_eq!(
            words[v * 2] & 0xFE0E,
            0x940C,
            "向量 {v} 必须是 `JMP`（4 字节向量表的第 {} 条）",
            v + 1
        );
    }
    // 复位入口 = 向量 0 的目标 = 向量表之后（17 × 4 = 0x44）
    let reset = jmp_target(words[0], words[1]) as usize * 2;
    assert_eq!(reset, N_VEC * 4, "复位入口应当紧跟在 17 条 4 字节向量之后");
    assert_eq!(
        words[reset / 2],
        0xEF0F,
        "复位入口第一条应当是 `LDI r16,0xFF`（SPL ← RAMEND 低字节 = 0x08FF 的低字节）"
    );
    // 至少有一条向量指向 ISR（不是所有向量都指向同一个 __badvec__）
    let isr_target = jmp_target(words[16 * 2], words[16 * 2 + 1]);
    assert_ne!(
        isr_target,
        jmp_target(words[2], words[3]),
        "TIMER0_OVF 的向量必须与未使用向量的目标不同"
    );
    assert!(
        isr_target as usize * 2 > reset,
        "ISR 在复位入口之后（目标字地址 {} 应当大于 0x{:X}）",
        isr_target,
        reset / 2
    );
}

/// 一条完整的 AVR 构建：出 HEX、出 BIN、两者逐字节相同、向量表形状对、复位入口对。
#[test]
fn avr_build_emits_our_own_intel_hex() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _ = std::fs::remove_dir_all(out_dir("debug"));
    let (ok, out) = build(BUILD_AVR, None);
    assert!(ok, "AVR 构建应当成功：{out}");
    let dir = out_dir("debug");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex 应当存在");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin 应当存在");
    let parsed = parse_hex(&hex);
    assert_eq!(
        parsed, bin,
        "HEX 解析出来的字节必须与 app.bin 逐字节相同（两个产物同源）"
    );
    assert!(!bin.is_empty(), "产物不该是空的");
    // 报告里点名产物与烧写计划（人要知道下一步该烧哪个文件、几页）
    assert!(out.contains("app.hex"), "{out}");
    assert!(out.contains("记录自检"), "{out}");
    assert!(out.contains("STK500 烧写计划"), "{out}");
    assert_image_shape(&bin);
}

/// **一个外部工具都不调**：`PATH` 清空后照样出 HEX。
///
/// 这条不是形式主义：把 AVR 悄悄接到 `clang --target=avr` 或 `avr-gcc` 上，在没有这些
/// 工具的机器上就会变成"能不能构建？看你装了什么"。清空 `PATH` 把这条性质变成可断言的
/// —— 哪天有人加了一行 `Command::new("avr-objcopy")`，这里立刻红。
#[test]
fn avr_build_needs_no_external_tool_at_all() {
    let _g = BUILD_LOCK.lock().unwrap();
    let empty = workspace_root().join("target/zl-e2e/empty-path");
    std::fs::create_dir_all(&empty).unwrap();
    let _ = std::fs::remove_dir_all(out_dir("debug"));
    let (ok, out) = build(BUILD_AVR, Some(empty.to_str().unwrap()));
    assert!(ok, "AVR 后端在空 PATH 下也必须能出产物：{out}");
    assert!(
        !out.contains("E8001"),
        "不该走到「找不到 C 编译器」那条路：{out}"
    );
    // **读回产物核对**（不是只看"文件在不在"）：空 PATH 下产出的镜像形状必须一模一样
    let hex = std::fs::read_to_string(out_dir("debug").join("app.hex"))
        .unwrap_or_else(|e| panic!("空 PATH 下也要产出 app.hex：{e}\n{out}"));
    let bin = parse_hex(&hex);
    assert_image_shape(&bin);
}

/// 对 AVR 没有意义的选项**点名**（`E8003`），不静默忽略、也不产出半成品。
#[test]
fn avr_rejects_options_that_make_no_sense() {
    let _g = BUILD_LOCK.lock().unwrap();
    let stray_c = "target/zl-e2e/avr-should-not-exist.c";
    let _ = std::fs::remove_file(stray_c);
    for (extra, why) in [
        (vec!["--emit-c", stray_c], "--emit-c"),
        (vec!["--run"], "--run"),
        (vec!["--backend", "clang"], "--backend clang"),
        (
            vec!["--partitions", "target/zl-e2e/nope.csv"],
            "--partitions",
        ),
    ] {
        let mut args: Vec<&str> = BUILD_AVR.to_vec();
        args.extend(extra);
        let (ok, out) = build(&args, None);
        assert!(!ok, "{why} 应当被拒绝：{out}");
        assert!(out.contains("E8003"), "{why} 应报 E8003：{out}");
        assert!(out.contains(why), "{why} 的错误里要点名它：{out}");
    }
    // 被拒绝的 `--emit-c` **不许**留下文件：用 `read` 去证（存在就把它读出来打脸）
    match std::fs::read(workspace_root().join(stray_c)) {
        Err(e) => assert_eq!(
            e.kind(),
            std::io::ErrorKind::NotFound,
            "读 {} 失败的原因应当是『不存在』：{e}",
            stray_c
        ),
        Ok(bytes) => panic!(
            "被拒绝的 --emit-c 写出了 {} B 的文件（{}）—— 那是半成品",
            bytes.len(),
            stray_c
        ),
    }
}

/// AVR 目标**默认就是自研后端**（不用写 `--backend avr`），
/// 且不写 `--target` 时靠芯片包的 `[chip] target = "zhul/avr"` 也能分流到同一条路。
#[test]
fn avr_target_defaults_to_the_self_hosted_backend() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _ = std::fs::remove_dir_all(out_dir("debug"));
    let (ok, out) = build(&["build", "examples/blink-uno/main.zl"], None);
    assert!(ok, "不写 --backend 时应当自动走自研 AVR 后端：{out}");
    let hex = std::fs::read_to_string(out_dir("debug").join("app.hex"))
        .unwrap_or_else(|e| panic!("产物应落在 avr-… 目录（不是 host-…）：{e}\n{out}"));
    let bin = parse_hex(&hex);
    assert_image_shape(&bin);
    assert!(
        !out.contains("host-"),
        "不该出现 host- 前缀的产物目录：{out}"
    );
}

/// §7.1 端到端：`busy_wait_us(500_000u32)` 在 **UNO 真机档**上能出一条完整的 AVR 构建，
/// 而且产物里确实有延时循环（`SBIW r24,1` + `BRNE` 环回 + 外层的 `SBIW r26,1`）。
///
/// 500 000 µs @ 16 MHz = 8 000 000 周期 ⇒ 单层装不下（上限 262 141）⇒ **双层**：
/// 外层 `r26:r27`、内层 `r24:r25`。这里只断言"循环在"与形状；周期账在
/// `zl-cgen-avr` 的 `delay_plan_never_waits_short` 里逐条算过。
///
/// **未验证**：硅上的真实周期（没有逻辑分析仪），以及"真的等够 0.5 秒"这件事。
#[test]
fn avr_busy_wait_us_emits_a_delay_loop() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-delay-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-delay\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"busy_wait_us 的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph led: Gpio.Output on chip.pb5\n\
         periph console: Uart(baud = 115_200) on chip.pd1\n\
         \n\
         fn main() {\n\
         \x20 console.write(\"AVR-DELAY\\r\\n\")\n\
         \x20 led.high()\n\
         \x20 busy_wait_us(500_000u32)\n\
         \x20 led.low()\n\
         \x20 busy_wait_us(500_000u32)\n\
         \x20 console.write(\"DONE\\r\\n\")\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out = root.join("target/zl-build/avr-debug-avr-delay-fixture-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-delay-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 busy_wait_us 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 本夹具**没有 `every`** ⇒ 向量表只有 RESET（blink-uno 的 17 条表形状不适用），
    // 所以这里只核"向量 0 是 4 字节 JMP"与指令对齐，不套 `assert_image_shape`。
    assert_eq!(words[0] & 0xFE0E, 0x940C, "向量 0 必须是 `JMP __reset__`");
    assert!(words.contains(&0x9701), "缺内层递减 `SBIW r24,1`（0x9701）");
    assert!(
        words.contains(&0xF7F1),
        "缺内层环回 `BRNE`（k = −2 ⇒ 0xF7F1）"
    );
    assert!(
        words.contains(&0x9711),
        "缺外层递减 `SBIW r26,1`（0x9711）：500 ms 必须走双层循环"
    );
    // 两条 `busy_wait_us` ⇒ 两组相同的延时循环（各 2 条 LDI + SBIW + BRNE …）
    assert!(
        words.iter().filter(|w| **w == 0x9701).count() >= 2,
        "两次 busy_wait_us 应当各有一圈内层循环"
    );
    // 语言层方法名（`led.high()` / `led.low()`）必须真的发射 SBI/CBI（PORTB = I/O 0x05、PB5）
    assert!(words.contains(&0x9A2D), "缺 `SBI 0x05,5`（led.high()）");
    assert!(words.contains(&0x982D), "缺 `CBI 0x05,5`（led.low()）");
}

/// §7.1 端到端：**SPI 主机**（`periph spi: Spi.Master(mode = 0, hz = 1_000_000) on chip.pb5`）
/// 在 **UNO 真机档**上能出一条完整 AVR 构建，且产物里确实有 SPI 的寄存器写。
///
/// 断言的是**机器码**（不是"编译过了"）：`SPCR` 的初始化值、`DDRB` 的 MOSI/SCK 置位、
/// 每字节的 `OUT SPDR` + 等 `SPSR.SPIF` + `IN SPDR`。位号/时序的出处见芯片包
/// `packages/chip/microchip/atmega328p/SOURCE` §6（数据手册 §18 p.136-142 与 p.3/p.65 引脚表）。
///
/// **真板未验证 ✗**：没有接 SPI 从机，MISO 回读与波形都没上过板。
#[test]
fn avr_spi_master_emits_init_and_byte_transfer_sequences() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-spi-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-spi\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"Spi.Master 的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        // SCK = PB5（数据手册 p.3 / p.65 Table 13-3）；mode = 0（CPOL0/CPHA0，p.139 Table 18-2）、
        // SCLK 1 MHz（16 MHz 板载晶振 ⇒ fosc/16，p.141 Table 18-5）。
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph spi: Spi.Master(mode = 0, hz = 1_000_000) on chip.pb5\n\
         \n\
         state S = {\n\
         \x20 mosi: u8[2] = [0x03u8, 0x08u8]\n\
         \x20 miso: u8[2] = 0\n\
         }\n\
         \n\
         fn main() {\n\
         \x20 spi.write([0x03u8, 0x08u8])\n\
         \x20 spi.transfer(state.mosi, inout state.miso)\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out = root.join("target/zl-build/avr-debug-avr-spi-fixture-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-spi-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 Spi.Master 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 本夹具没有 `every` ⇒ 只有 RESET 一条向量（4 字节 JMP：32 KB 的 328P 用长向量）
    assert_eq!(words[0] & 0xFE0E, 0x940C, "向量 0 必须是 `JMP __reset__`");

    // 机器码逐条按 AVR 指令集手册（AVR-Instruction-Set-Manual，页号见本 crate 文档表）独立编码：
    //   SBI A,b   = `1001 1010 AAAA Abbb`（p.119）
    //   LDI Rd,K  = `1110 KKKK dddd KKKK`（p.92）
    //   OUT A,Rr  = `1011 1AAr rrrr AAAA`（p.104，A 是 **I/O 地址** = 数据地址 − 0x20）
    //   IN  Rd,A  = `1011 0AAd dddd AAAA`（p.76）
    //   SBRS Rd,b = `1111 111r rrrr 0bbb`（p.124）
    //   STS k,Rr  = `1001 001d dddd 0000` + k16（p.120）
    let sbi = |a: u8, b: u8| 0x9A00u16 | ((a as u16) << 3) | b as u16;
    let ldi = |rd: u8, k: u8| {
        0xE000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let out = |a: u8, rr: u8| {
        0xB800u16 | (((a as u16) & 0x30) << 5) | (((rr as u16) & 0x1F) << 4) | (a as u16 & 0x0F)
    };
    let inp = |rd: u8, a: u8| {
        0xB000u16 | (((a as u16) & 0x30) << 5) | (((rd as u16) & 0x1F) << 4) | (a as u16 & 0x0F)
    };
    let sbrs = |rd: u8, b: u8| 0xFE00u16 | (((rd as u16) & 0x1F) << 4) | (b as u16 & 0x07);
    let sts = |k: u16, rr: u8| (0x9200u16 | (((rr as u16) & 0x1F) << 4), k);

    // ① 初始化：DDRB（数据 0x24 ⇒ I/O 0x04）的 MOSI=PB3、SCK=PB5 置输出
    //    （数据手册 §18 p.137 的 `SPI_MasterInit`：DDR_SPI = (1<<DD_MOSI)|(1<<DD_SCK)）
    assert!(
        words.contains(&sbi(0x04, 3)),
        "缺 `SBI DDRB,3`（MOSI 输出）"
    );
    assert!(words.contains(&sbi(0x04, 5)), "缺 `SBI DDRB,5`（SCK 输出）");
    // ② SPCR（数据 0x4C ⇒ I/O 0x2C）= SPE(0x40)|MSTR(0x10)|mode0|SPR=01(fosc/16) = 0x51
    assert!(
        words.contains(&ldi(16, 0x51)),
        "SPCR 初值应当是 0x51（SPE|MSTR|fosc/16）"
    );
    assert!(
        words.contains(&out(0x2C, 16)),
        "缺 `OUT SPCR,r16`（数据地址 0x4C）"
    );
    // fosc/16 一档不需要 SPI2X ⇒ 不该写 SPSR（数据 0x4D ⇒ I/O 0x2D）
    assert!(
        !words.contains(&out(0x2D, 16)),
        "fosc/16 档不该写 SPSR（只有 fosc/2、/8、/32 这三档才要 SPI2X）"
    );
    // ③ 4 个字节（`write` 2 + `transfer` 2）⇒ 4 次 `OUT SPDR` + 4 次等 SPIF + 4 次 `IN SPDR`
    assert_eq!(
        words.iter().filter(|w| **w == out(0x2E, 24)).count(),
        4,
        "`write` 两字节 + `transfer` 两字节 ⇒ 应当 4 次 `OUT SPDR,r24`"
    );
    assert_eq!(
        words.iter().filter(|w| **w == inp(16, 0x2D)).count(),
        4,
        "每字节都要 `IN r16,SPSR` 等 SPIF"
    );
    assert_eq!(
        words.iter().filter(|w| **w == sbrs(16, 7)).count(),
        4,
        "每字节都要 `SBRS r16,7`（SPIF，bit7）"
    );
    assert_eq!(
        words.iter().filter(|w| **w == inp(24, 0x2E)).count(),
        4,
        "每字节都要 `IN r24,SPDR`（取 MISO + 清 SPIF；`write` 也不能省）"
    );
    // ④ `transfer` 的 MISO 逐字节写回 state.miso：0x0102/0x0103（ram_origin 0x0100 起按声明序）
    for addr in [0x0102u16, 0x0103] {
        let (w1, w2) = sts(addr, 24);
        assert!(
            words.windows(2).any(|w| w == [w1, w2]),
            "缺 `STS 0x{addr:04X},r24`（MISO 字节没有写回 state.miso）"
        );
    }
}

/// §7.1 端到端：**I²C（TWI）主机**（`periph bus: I2c.Master(speed = Fast) on chip.pc5`）
/// 在 **UNO 真机档**上能出一条完整 AVR 构建，且产物里的**机器码**对得上数据手册 §21 的时序。
///
/// 断言不是"编译过了"：初始化（`TWBR = 12` / `TWSR = 0` / `TWCR = TWEN`）、三笔事务
/// （`write` ×2 + `read` ×1）、每个等待点 / 状态核对点的条数、以及"状态码不对就跳
/// `__i2c_halt__`"都逐条数出来。位号/时序出处见芯片包
/// `packages/chip/microchip/atmega328p/SOURCE` §7（数据手册 §21 p.180-200 与 p.3/p.68 引脚表）。
///
/// **真板未验证 ✗**：没有接 I²C 从机；波形、时钟拉伸、上拉都没上过板。
#[test]
fn avr_i2c_master_emits_init_and_transaction_sequences() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-i2c-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-i2c\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"I2c.Master 的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        // SCL = PC5（数据手册 p.3 引脚表 / §13.3.2 p.68 Table 13-6）；
        // `speed = Fast` = 400 kHz（`spec/stdlib.json` 的 I2c 配置）⇒ 16 MHz 下 TWBR = 12。
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph bus: I2c.Master(speed = Fast) on chip.pc5\n\
         \n\
         state S = {\n\
         \x20 out: u8[2] = [0x10u8, 0xA5u8]\n\
         \x20 inbuf: u8[1] = 0\n\
         }\n\
         \n\
         fn main() {\n\
         \x20 bus.write(0x50u8, [0x10u8, 0xA5u8])\n\
         \x20 bus.write(0x50u8, state.out)\n\
         \x20 bus.read(0x51u8, inout state.inbuf)\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out_dir = root.join("target/zl-build/avr-debug-avr-i2c-fixture-main");
    let _ = std::fs::remove_dir_all(&out_dir);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-i2c-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 I2c.Master 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out_dir.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 本夹具没有 `every` ⇒ 只有 RESET 一条向量（4 字节 JMP）
    assert_eq!(words[0] & 0xFE0E, 0x940C, "向量 0 必须是 `JMP __reset__`");

    // 机器码按 AVR 指令集手册与数据手册**独立重新编码**（与后端实现互为对照）：
    //   LDI Rd,K  = `1110 KKKK dddd KKKK`（p.92）
    //   LDS Rd,k  = `1001 000d dddd 0000` + k16（p.92）
    //   STS k,Rr  = `1001 001d dddd 0000` + k16（p.120）
    //   SBRS Rd,b = `1111 111r rrrr 0bbb`（p.124）
    //   AND Rd,Rr = `0010 00rd dddd rrrr`（p.27）
    //   CPI Rd,K  = `0011 KKKK dddd KKKK`（p.68）
    let ldi = |rd: u8, k: u8| {
        0xE000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let lds = |rd: u8, k: u16| (0x9000u16 | (((rd as u16) & 0x1F) << 4), k);
    let sts = |k: u16, rr: u8| (0x9200u16 | (((rr as u16) & 0x1F) << 4), k);
    let sbrs = |rd: u8, b: u8| 0xFE00u16 | (((rd as u16) & 0x1F) << 4) | (b as u16 & 0x07);
    let and = |rd: u8, rr: u8| {
        0x2000u16 | (((rr as u16) & 0x10) << 5) | (((rd as u16) & 0x1F) << 4) | (rr as u16 & 0x0F)
    };
    let cpi = |rd: u8, k: u8| {
        0x3000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let pair_count =
        |pair: (u16, u16)| words.windows(2).filter(|w| **w == [pair.0, pair.1]).count();
    let word_count = |w: u16| words.iter().filter(|x| **x == w).count();

    // ① 初始化：TWSR ← 0x00（预分频 1）→ TWBR ← 12（400 kHz @ 16 MHz，§21.5.2 p.180）
    //    → TWCR ← TWEN(0x04)。三个地址都 ≥ 0x60 ⇒ `STS`（p.276 Notes 4）。
    assert!(
        words.contains(&ldi(16, 0x00)),
        "TWSR 初值应当是 0x00（TWPS = 00 ⇒ 预分频 1）"
    );
    assert_eq!(pair_count(sts(0xB9, 16)), 1, "TWSR 必须写一次（预分频 1）");
    assert_eq!(pair_count(sts(0xB8, 16)), 1, "TWBR 必须写一次");
    assert!(
        words.contains(&ldi(16, 12)),
        "TWBR 应当是 12（`Fast` 400 kHz @ 16 MHz）"
    );
    // 初始化 1 次；write×2 各 4 次（START/SLA/2 数据/STOP 里 START+SLA+2 数据+STOP = 5?）
    // 精确账：write 一笔 = START(1)+SLA(1)+2 数据(2)+STOP(1) = 5；两笔 = 10；read = START(1)+SLA(1)+1 字节(1)+STOP(1) = 4；共 14 + 初始化 1 = 15。
    assert_eq!(
        pair_count(sts(0xBC, 16)),
        15,
        "TWCR 应当被写 15 次（初始化 1 + 两笔 write 各 5 + read 4）"
    );
    assert!(words.contains(&ldi(16, 0x04)), "TWCR 初值应当是 TWEN(0x04)");

    // ② 三笔事务的 TWCR 写值：起始 0xA4 ×3（write×2 + read）、继续 0x84 ×8
    //    （每笔 SLA + 数据/接收字节）、停止 0x94 ×3；**没有 TWEA(0xC4)**：
    //    read 只收 1 字节 ⇒ 它同时是最后一字节，回 NACK（Table 21-4 p.189）。
    assert_eq!(word_count(ldi(16, 0xA4)), 3, "起始 TWINT|TWSTA|TWEN");
    assert_eq!(word_count(ldi(16, 0x84)), 8, "继续 TWINT|TWEN");
    assert_eq!(word_count(ldi(16, 0x94)), 3, "停止 TWINT|TWEN|TWSTO");
    assert_eq!(
        word_count(ldi(16, 0xC4)),
        0,
        "单字节读不该回 ACK（最后一字节必须 NACK）"
    );

    // ③ 每个等待点都等 TWINT：`LDS r16,TWCR` + `SBRS r16,7`
    //    write 4 + write 4 + read 3 = 11
    assert_eq!(
        pair_count(lds(16, 0xBC)),
        11,
        "应当有 11 个 `LDS r16,TWCR` 等待点"
    );
    assert_eq!(
        word_count(sbrs(16, 7)),
        11,
        "每个等待点都要 `SBRS r16,7`（TWINT）"
    );
    // ④ 每个状态核对点：LDS TWSR + LDI r17,0xF8 + AND + CPI + BREQ + JMP = 11 个
    assert_eq!(
        pair_count(lds(16, 0xB9)),
        11,
        "应当有 11 个 `LDS r16,TWSR` 核对点"
    );
    assert_eq!(
        word_count(ldi(17, 0xF8)),
        11,
        "每次核状态都要掩掉预分频位（0xF8，p.200）"
    );
    assert_eq!(word_count(and(16, 17)), 11, "掩码用 `AND r16,r17`");
    // ⑤ 期望状态码（TWSR & 0xF8）：Table 21-3 p.186 / Table 21-4 p.189
    for (want, n, why) in [
        (0x08u8, 3usize, "START 已发"),
        (0x18, 2, "SLA+W ACK"),
        (0x28, 4, "数据字节 ACK"),
        (0x40, 1, "SLA+R ACK"),
        (0x58, 1, "最后一字节回 NACK"),
    ] {
        assert_eq!(
            word_count(cpi(16, want)),
            n,
            "缺 0x{want:02X}（{why}）核对：应当 {n} 次"
        );
    }

    // ⑥ 地址字节：SLA+W = (0x50<<1)|0 = 0xA0（两笔 write 各一次）、
    //    SLA+R = (0x51<<1)|1 = 0xA3（read 一次）；TWDR 共被写 7 次
    //    （两笔 write 各 1 地址 + 2 数据，read 1 地址）。
    assert_eq!(
        word_count(ldi(24, 0xA0)),
        2,
        "SLA+W 应当是 0xA0，两笔 write 各一次"
    );
    assert_eq!(word_count(ldi(24, 0xA3)), 1, "SLA+R 应当是 0xA3");
    assert_eq!(
        pair_count(sts(0xBB, 24)),
        7,
        "TWDR 应当被写 7 次（地址与数据）"
    );
    // `state.out` 的两个字节当数据发：从 SRAM 0x0100/0x0101 读
    for addr in [0x0100u16, 0x0101] {
        assert!(
            words
                .windows(2)
                .any(|w| *w == [lds(24, addr).0, lds(24, addr).1]),
            "缺 `LDS r24,0x{addr:04X}`（state.out 的数据字节没进 TWDR）"
        );
    }
    // read 收到的字节写回 `state.inbuf`（0x0102）
    assert_eq!(
        pair_count(sts(0x0102, 24)),
        1,
        "缺 `STS 0x0102,r24`（读到的字节没写回缓冲）"
    );

    // ⑦ 停机点：状态核对点各一条 `JMP __i2c_halt__`（11 条），停机点 = 产物最后一个字的自环
    let halt = (words.len() - 1) as u32; // 字地址 = 下标
    assert_eq!(
        words[words.len() - 2],
        0xCFFF,
        "`__badvec__` 应当是 `RJMP .`（自环）"
    );
    assert_eq!(
        words[words.len() - 1],
        0xCFFF,
        "`__i2c_halt__` 应当是 `RJMP .`（自环）"
    );
    let mut jumps: Vec<u32> = Vec::new();
    let mut i = 0;
    while i + 1 < words.len() {
        if words[i] & 0xFE0E == 0x940C {
            jumps.push(jmp_target(words[i], words[i + 1]));
            i += 2; // JMP 是 2 个字
        } else {
            i += 1;
        }
    }
    let reset = jmp_target(words[0], words[1]);
    assert_eq!(
        jumps.iter().filter(|t| **t == halt).count(),
        11,
        "11 个状态核对点应当各有一条 `JMP __i2c_halt__`；实际 JMP 目标：{jumps:?}"
    );
    assert!(
        jumps.iter().all(|t| *t == halt || *t == reset),
        "不该有第三种 JMP 目标（复位向量 + 停机点之外）：{jumps:?}"
    );

    // ⑧ 引脚由 TWI 接管 ⇒ 不该配 DDRC（I/O 0x07）或写 PORTC（I/O 0x08）打开内部上拉
    //    （Table 13-7 p.69 的 `DDOE = TWEN` / `PUOE = TWEN`；手册 §21.2 p.173-174 要求外部上拉）
    let sbi = |a: u8, b: u8| 0x9A00u16 | (((a as u16) & 0x1F) << 3) | (b as u16 & 0x07);
    let cbi = |a: u8, b: u8| 0x9800u16 | (((a as u16) & 0x1F) << 3) | (b as u16 & 0x07);
    for b in 4u8..=5 {
        assert!(!words.contains(&sbi(0x07, b)), "不该写 DDRC 的 bit{b}");
        assert!(!words.contains(&cbi(0x07, b)), "不该清 DDRC 的 bit{b}");
        assert!(
            !words.contains(&sbi(0x08, b)),
            "不该打开内部上拉（PORTC bit{b}）"
        );
    }
    for k in [0x27u16, 0x28] {
        assert!(
            !words
                .windows(2)
                .any(|w| w[1] == k && (w[0] & 0xFF0F) == 0x9200),
            "不该有写 DDRC/PORTC（数据地址 0x{k:04X}）的 STS"
        );
    }
}

/// §7.1 端到端：**ADC 单通道轮询读**（`periph adc: AnalogIn on chip.pc0`）在 **UNO 真机档**上
/// 能出一条完整 AVR 构建，且产物里的**机器码**对得上数据手册 §23。
///
/// 断言不是"编译过了"：`DIDR0` 关 PC0 的数字输入缓冲、`ADMUX = REFS(01=AVCC)`、`ADCSRA =
/// ADEN|ADPS2:0`（16 MHz ⇒ /128 = 125 kHz）、上电**丢一次转换**（`ADSC` 启动 + 轮询 +
/// 读 `ADCL`/`ADCH`），以及正式读时的**读序**（`ADCL` 必须先于 `ADCH`）。出处：数据手册
/// §23.4 p.208（50..200 kHz）、Table 23-3 p.217（REFS）、Table 23-5 p.219（ADPS）、
/// §23.2 p.206 / §23.9.3 p.219（ADCL→ADCH 顺序）、p.278（寄存器数据地址）、
/// §13.3.2 p.68 Table 13-6（PC0 = ADC0）。
///
/// **真板未验证 ✗**：没有模拟信号源，读数、参考电压档与实际 ADC 时钟都没上过板。
#[test]
fn avr_adc_single_channel_polled_read_emits_init_and_conversion_sequences() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-adc-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-adc\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"AnalogIn 的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        // PC0 = ADC0（数据手册 p.3 引脚表 / §13.3.2 p.68 Table 13-6）。
        // `read()` 的返回类型是规范里的 `ctx`，由上下文定型 ⇒ 赋给 `u16` 的 state 字段。
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph adc: AnalogIn on chip.pc0\n\
         \n\
         state S = {\n\
         \x20 raw: u16 = 0\n\
         }\n\
         \n\
         fn main() {\n\
         \x20 state.raw = adc.read()\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out_dir = root.join("target/zl-build/avr-debug-avr-adc-fixture-main");
    let _ = std::fs::remove_dir_all(&out_dir);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-adc-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 AnalogIn 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out_dir.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 本夹具没有 `every` ⇒ 只有 RESET 一条向量（4 字节 JMP：32 KB 的 328P 用长向量）
    assert_eq!(words[0] & 0xFE0E, 0x940C, "向量 0 必须是 `JMP __reset__`");

    // 机器码按 AVR 指令集手册与数据手册**独立重新编码**（与后端实现互为对照）：
    //   LDI Rd,K  = `1110 KKKK dddd KKKK`（p.92）
    //   LDS Rd,k  = `1001 000d dddd 0000` + k16（p.92）
    //   STS k,Rr  = `1001 001d dddd 0000` + k16（p.120）
    //   SBRS Rd,b = `1111 111r rrrr 0bbb`（p.124）
    let ldi = |rd: u8, k: u8| {
        0xE000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let lds = |rd: u8, k: u16| (0x9000u16 | (((rd as u16) & 0x1F) << 4), k);
    let sts = |k: u16, rr: u8| (0x9200u16 | (((rr as u16) & 0x1F) << 4), k);
    let sbrs = |rd: u8, b: u8| 0xFE00u16 | (((rd as u16) & 0x1F) << 4) | (b as u16 & 0x07);
    //   SBRC Rd,b = `1111 110r rrrr 0bbb`（p.121）—— ADC 等 ADSC **清零**要用它
    let sbrc = |rd: u8, b: u8| 0xFC00u16 | (((rd as u16) & 0x1F) << 4) | (b as u16 & 0x07);
    let pair_count =
        |pair: (u16, u16)| words.windows(2).filter(|w| **w == [pair.0, pair.1]).count();
    let word_count = |w: u16| words.iter().filter(|x| **x == w).count();
    let positions = |pair: (u16, u16)| -> Vec<usize> {
        words
            .windows(2)
            .enumerate()
            .filter(|(_, w)| **w == [pair.0, pair.1])
            .map(|(i, _)| i)
            .collect()
    };

    // ① 初始化：`DIDR0`（数据 0x7E ← p.278）把 PC0 的数字输入缓冲关掉（§23.9.5 p.220）
    assert!(
        words.contains(&ldi(16, 0x01)),
        "DIDR0 初值应当是 0x01（PC0 = ADC0 的数字输入缓冲）"
    );
    assert_eq!(pair_count(sts(0x7E, 16)), 1, "DIDR0 必须写一次");
    // ② `ADMUX`（数据 0x7C）：`REFS1:0 = 01`（AVCC，Table 23-3 p.217）| `MUX = 0` ⇒ 0x40。
    //    初始化一次 + 正式读前"先选通道"一次 = 2 次（§23.5 p.211）。
    assert_eq!(
        word_count(ldi(16, 0x40)),
        2,
        "ADMUX 应当是 0x40（AVCC|ADC0）"
    );
    assert_eq!(pair_count(sts(0x7C, 16)), 2, "ADMUX 应当写 2 次");
    // ③ `ADCSRA`（数据 0x7A）：`ADEN(0x80)|ADPS(0b111 = /128, 16 MHz ⇒ 125 kHz)` = 0x87；
    //    启动转换再加 `ADSC(0x40)` ⇒ 0xC7。写 3 次：初始化、丢第一次、正式读。
    assert_eq!(
        word_count(ldi(16, 0x87)),
        1,
        "ADEN|ADPS = 0x87（Table 23-5 p.219：/128 ⇒ ADPS2:0 = 111）"
    );
    assert_eq!(
        word_count(ldi(16, 0xC7)),
        2,
        "两次启动转换（丢的那次 + 正式读）都写 0xC7（ADEN|ADPS|ADSC）"
    );
    assert_eq!(pair_count(sts(0x7A, 16)), 3, "ADCSRA 应当被写 3 次");
    // ④ 每次转换都等 `ADSC` 自清（bit6）：`LDS r16,ADCSRA` + `SBRS r16,6`
    assert_eq!(
        pair_count(lds(16, 0x7A)),
        2,
        "丢一次 + 正式读一次 ⇒ 2 个 `LDS r16,ADCSRA` 轮询点"
    );
    assert_eq!(
        word_count(sbrc(16, 6)),
        2,
        "轮询判据是 **`SBRC r16,6`**（等 ADSC 清零；§23.3 p.207「转换完成时由硬件清零」）—— \
         2026-11-01 由 `zl-avr-sim` 真跑抓到原写法 `SBRS`（等置位）把条件写反了"
    );
    assert_eq!(
        word_count(sbrs(16, 6)),
        0,
        "不该再有 `SBRS r16,6`（那是等 ADSC 置位 ⇒ 真板会立即退出轮询）"
    );
    // ⑤ **读序**：每次转换 `LDS r24,ADCL` 必须紧在 `LDS r25,ADCH` 之前（§23.2 p.206）
    let adcl = positions(lds(24, 0x78));
    let adch = positions(lds(25, 0x79));
    assert_eq!(adcl.len(), 2, "两次转换各读一次 ADCL（数据 0x78）");
    assert_eq!(adch.len(), 2, "两次转换各读一次 ADCH（数据 0x79）");
    for (i, (lo, hi)) in adcl.iter().zip(adch.iter()).enumerate() {
        assert!(
            lo < hi,
            "第 {i} 次转换必须先读 ADCL（@{lo}）再读 ADCH（@{hi}）—— \
             反了会拿到两次转换的拼接值（§23.2 p.206 / §23.9.3 p.219）"
        );
    }
    // ⑥ 10 位结果写回 `state.raw`（SRAM 0x0100，小端：ADCL→r24、ADCH→r25）
    assert_eq!(
        pair_count(sts(0x0100, 24)),
        1,
        "缺 `STS 0x0100,r24`（ADCL 没写回 state.raw）"
    );
    assert_eq!(
        pair_count(sts(0x0101, 25)),
        1,
        "缺 `STS 0x0101,r25`（ADCH 没写回 state.raw）"
    );
}

/// **ADC 配置的端到端证据**（`spec/stdlib.json` 的 `AnalogIn.config`；2026-11-01 起 MIR 的
/// `Periph` 会带着 `resolution_bits` / `continuous` 下来）：
///
/// * **不写** 与 **显式 `resolution_bits = 10`** ⇒ 产物**逐字节相同**：ATmega328P 的 ADC 本来
///   就是 10 位（数据手册 **§23.1 p.205** Features「10-bit resolution」；结果在 `ADCH:ADCL`，
///   §23.2 p.206），本后端 `ADLAR = 0` 右对齐按 10 位返回 ⇒ "支持 10" 不该改变任何机器码；
/// * **`continuous = true`** ⇒ 构建期 `E8002` 点名（自由运行要 `ADATE`+`ADTS`，§23.9.2 p.218 /
///   §23.9.4 p.219，本骨架未实现；**不静默退回单次**）；
/// * **`resolution_bits = 9`** ⇒ 构建期 `E8002` 点名（只接受 10）。
///
/// **真板未验证 ✗**（没有模拟信号源；读数/参考电压/ADC 时钟都没上过板）。
#[test]
fn avr_adc_configs_are_consumed_or_named() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-adc-cfg");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-adc-cfg\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"ADC 配置的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    let src = dir.join("main.zl");
    let write_src = |kind: &str| {
        std::fs::write(
            &src,
            format!(
                "import \"arduino/uno\" as board\n\
                 import \"microchip/atmega328p\" as chip\n\
                 \n\
                 periph adc: {kind} on chip.pc0\n\
                 \n\
                 state S = {{\n\
                 \x20 raw: u16 = 0\n\
                 }}\n\
                 \n\
                 fn main() {{\n\
                 \x20 state.raw = adc.read()\n\
                 }}\n"
            ),
        )
        .expect("写夹具源文件");
    };
    let out_dir = root.join("target/zl-build/avr-debug-avr-adc-cfg-main");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "zhul/avr",
                "target/zl-e2e/avr-adc-cfg/main.zl",
            ],
            None,
        )
    };
    let flat = || {
        let hex = std::fs::read_to_string(out_dir.join("app.hex")).expect("app.hex");
        parse_hex(&hex)
    };

    // ① 基线：不写配置（10 位硬件满分辨率）
    write_src("AnalogIn");
    let (ok, log) = build_one();
    assert!(ok, "不写配置的 ADC 构建应当成功：\n{log}");
    let base_img = flat();
    // ② 显式 resolution_bits = 10 ⇒ 逐字节相同
    write_src("AnalogIn(resolution_bits = 10)");
    let (ok, log) = build_one();
    assert!(ok, "resolution_bits = 10 应当能构建：\n{log}");
    assert!(!log.contains("E8002"), "10 位是硬件事实，不该报错：\n{log}");
    assert_eq!(
        flat(),
        base_img,
        "resolution_bits = 10 = ATmega328P 的硬件事实（§23.1 p.205）⇒ 产物必须逐字节相同"
    );

    // ③ continuous = true ⇒ 构建期点名（自由运行未实现）
    write_src("AnalogIn(continuous = true)");
    let (ok, log) = build_one();
    assert!(!ok, "continuous = true 必须被点名拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("continuous"),
        "诊断要点名 continuous：\n{log}"
    );
    // ④ resolution_bits = 9 ⇒ 构建期点名（只接受 10）
    write_src("AnalogIn(resolution_bits = 9)");
    let (ok, log) = build_one();
    assert!(!ok, "resolution_bits = 9 必须被点名拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("resolution_bits"),
        "诊断要点名 resolution_bits：\n{log}"
    );
    // ⑤ 8051 专有的中断实现标记（task-219b / 219b 收尾）：AVR 后端必须**显式点名**
    //    ——`AnalogIn(irq = true)`（ADC 完成中断采样）与 `AnalogIn(irq_priority = N)`
    //    （ADC 中断静态优先级）都不存在于 AVR 后端；不静默退回轮询（语义不同）。
    write_src("AnalogIn(irq = true)");
    let (ok, log) = build_one();
    assert!(
        !ok,
        "`AnalogIn(irq = true)` 在 AVR 上必须被点名拒绝：\n{log}"
    );
    assert!(
        log.contains("E8002") && log.contains("adc_irq（ADC 中断采样）"),
        "诊断要点名内部标记 adc_irq：\n{log}"
    );
    write_src("AnalogIn(irq_priority = 2)");
    let (ok, log) = build_one();
    assert!(
        !ok,
        "`AnalogIn(irq_priority = 2)` 在 AVR 上必须被点名拒绝：\n{log}"
    );
    assert!(
        log.contains("E8002") && log.contains("adc_irq_priority"),
        "诊断要点名内部标记 adc_irq_priority：\n{log}"
    );
    // 恢复一个可构建的产物
    write_src("AnalogIn");
    let (ok, log) = build_one();
    assert!(ok, "恢复默认 ADC 构建应当成功：\n{log}");
}

/// §7.1 端到端：**GPIO 输入（`Gpio.InputPullUp`）+ 读引脚**（`periph btn: Gpio.InputPullUp
/// on chip.pd2` + `if btn.is_high() { … } else { … }` + `state.pressed = btn.is_low()`）
/// 在 **UNO 真机档**上能出一条完整 AVR 构建，且产物里的**机器码**对得上数据手册 §13。
///
/// 断言不是"编译过了"：`CBI DDRD,2`（方向清 0 = 输入）、`SBI PORTD,2`（输入模式下
/// `PORTxn = 1` = 内部上拉）、`SBIS PIND,2` 读引脚、`CPI r24,0` + `BRNE` 的 bool 分支、
/// then/else 的 `SBI/CBI PORTB,5`，以及 bool 结果只占 **1 字节** SRAM。出处：数据手册
/// **§13.2.1 p.59**（DDxn=0 输入 / PORTxn=1 上拉）、**Table 13-1 p.60**（端口配置表）、
/// **§13.2.4 p.60**（读 PINxn 得引脚电平）、**§13.4.2-13.4.10 p.72-73 + Register Summary
/// p.280**（PINx/DDRx/PORTx 的地址）、**p.3 引脚表 + §13.3.3 p.70 Table 13-9**
/// （PD2 = INT0/PCINT18，普通 I/O）。
///
/// **真板未验证 ✗**：没有接按键/外部上拉，引脚电平、上拉电流与低有效取反都没上过板。
#[test]
fn avr_gpio_input_pullup_reads_pin_and_branches() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-gpio-in-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-gpio-in\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"Gpio.InputPullUp 的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        // PD2（= D2 / INT0）是普通 I/O 脚（p.3 引脚表 / §13.3.3 p.70 Table 13-9）；
        // `Gpio.InputPullUp` ⇒ 输入 + 内部上拉；`is_high()`/`is_low()` 读 `PINx`。
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph btn: Gpio.InputPullUp on chip.pd2\n\
         periph led: Gpio.Output on chip.pb5\n\
         \n\
         state S = {\n\
         \x20 pressed: bool = false\n\
         }\n\
         \n\
         fn main() {\n\
         \x20 if btn.is_high() {\n\
         \x20   led.high()\n\
         \x20 } else {\n\
         \x20   led.low()\n\
         \x20 }\n\
         \x20 state.pressed = btn.is_low()\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out_dir = root.join("target/zl-build/avr-debug-avr-gpio-in-fixture-main");
    let _ = std::fs::remove_dir_all(&out_dir);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-gpio-in-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 Gpio.InputPullUp 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out_dir.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 本夹具没有 `every` ⇒ 只有 RESET 一条向量（4 字节 JMP：32 KB 的 328P 用长向量）
    assert_eq!(words[0] & 0xFE0E, 0x940C, "向量 0 必须是 `JMP __reset__`");

    // 机器码按 AVR 指令集手册与数据手册**独立重新编码**（与后端实现互为对照）：
    //   LDI Rd,K  = `1110 KKKK dddd KKKK`（p.92）
    //   SBI A,b   = `1001 1010 AAAA Abbb`（p.119）
    //   CBI A,b   = `1001 1000 AAAA Abbb`（p.55）
    //   SBIS A,b  = `1001 1011 AAAA Abbb`（p.120）
    //   CPI Rd,K  = `0011 KKKK dddd KKKK`（p.68）
    //   BRNE k    = `BRBC s=1`（`1111 01kk kkkk k001`，p.45）
    //   STS k,Rr  = `1001 001d dddd 0000` + k16（p.120）
    let ldi = |rd: u8, k: u8| {
        0xE000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let sbi = |a: u8, b: u8| 0x9A00u16 | (((a as u16) & 0x1F) << 3) | (b as u16 & 0x07);
    let cbi = |a: u8, b: u8| 0x9800u16 | (((a as u16) & 0x1F) << 3) | (b as u16 & 0x07);
    let sbis = |a: u8, b: u8| 0x9B00u16 | (((a as u16) & 0x1F) << 3) | (b as u16 & 0x07);
    let cpi = |rd: u8, k: u8| {
        0x3000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let brne = |k: i8| 0xF400u16 | (((k as i16 as u16) & 0x7F) << 3) | 0b001;
    let sts = |k: u16, rr: u8| (0x9200u16 | (((rr as u16) & 0x1F) << 4), k);
    let word_count = |w: u16| words.iter().filter(|x| **x == w).count();
    let positions = |pair: (u16, u16)| -> Vec<usize> {
        words
            .windows(2)
            .enumerate()
            .filter(|(_, w)| **w == [pair.0, pair.1])
            .map(|(i, _)| i)
            .collect()
    };

    // ① 初始化：输入方向 + 内部上拉 + 输出方向
    //    DDRD 数据 0x2A ⇒ I/O 0x0A：`CBI DDRD,2` = 方向清 0 = 输入（§13.2.1 p.59）
    assert_eq!(
        word_count(cbi(0x0A, 2)),
        1,
        "`CBI DDRD,2`（PD2 配成输入）应当恰好一次"
    );
    //    PORTD 数据 0x2B ⇒ I/O 0x0B：`SBI PORTD,2` = 输入模式下 PORTxn=1 = 上拉激活（§13.2.1 p.59）
    assert_eq!(
        word_count(sbi(0x0B, 2)),
        1,
        "`SBI PORTD,2`（内部上拉激活，Table 13-1 p.60 的 0b01 行）应当恰好一次"
    );
    //    `Gpio.Output` on PB5：DDRB 数据 0x24 ⇒ I/O 0x04
    assert_eq!(
        word_count(sbi(0x04, 5)),
        1,
        "`SBI DDRB,5`（LED 输出方向）应当恰好一次"
    );

    // ② 两处读引脚（`if` 条件一次 + `state.pressed = btn.is_low()` 一次）：
    //    PIND 数据 0x29 ⇒ I/O 0x09；条件指令固定 `SBIS`（检测物理高），极性只换 LDI 常量。
    assert_eq!(
        word_count(sbis(0x09, 2)),
        2,
        "每处 `is_high()`/`is_low()` 各一条 `SBIS PIND,2`（§13.2.4 p.60 读引脚）"
    );
    //    is_high()：LDI 0 → SBIS → LDI 1；is_low()：LDI 1 → SBIS → LDI 0
    assert_eq!(
        word_count(ldi(24, 0)),
        2,
        "两处读引脚各有一条「物理低」常量 `LDI r24,0`"
    );
    assert_eq!(
        word_count(ldi(24, 1)),
        2,
        "两处读引脚各有一条「物理高」常量 `LDI r24,1`"
    );
    // ③ `if` 的 bool 分支：`CPI r24,0` + `BRNE`（非 0 = 真，跳过 RJMP 进 then）
    assert_eq!(
        word_count(cpi(24, 0)),
        1,
        "bool 条件必须用 `CPI r24,0` 判真假（一处 `if`）"
    );
    assert_eq!(
        word_count(brne(1)),
        1,
        "缺 `BRNE +1`（非 0 时跳过 RJMP 落进 then）"
    );
    // ④ then / else 体：`led.high()` = SBI PORTB,5（PORTB 数据 0x25 ⇒ I/O 0x05）、
    //    `led.low()` = CBI PORTB,5 —— 两边都在产物里（分支没有被优化掉）
    assert_eq!(
        word_count(sbi(0x05, 5)),
        1,
        "then 体缺 `SBI PORTB,5`（led.high()）"
    );
    assert_eq!(
        word_count(cbi(0x05, 5)),
        1,
        "else 体缺 `CBI PORTB,5`（led.low()）"
    );
    // ⑤ `state.pressed = btn.is_low()` 的 bool 结果写回 SRAM 0x0100，**只占 1 字节**
    let st = sts(0x0100, 24);
    assert_eq!(
        positions(st).len(),
        1,
        "缺 `STS 0x0100,r24`（`state.pressed` 的 bool 结果没写回）"
    );
    assert!(
        !words
            .windows(2)
            .any(|w| w[1] == 0x0101 && (w[0] & 0xFF0F) == 0x9200),
        "bool 只占 1 字节，不该有写 0x0101 的 STS"
    );
    // ⑥ 两次读引脚的先后：`if` 条件那次在 `state.pressed` 那次**之前**
    let level_pos: Vec<usize> = words
        .iter()
        .enumerate()
        .filter(|(_, w)| **w == sbis(0x09, 2))
        .map(|(i, _)| i)
        .collect();
    assert!(
        level_pos[0] < level_pos[1],
        "`if` 条件的读引脚应当在 `state.pressed = …` 之前：{level_pos:?}"
    );
}

/// §7.1 端到端：**GPIO 输入的误用在真构建里点名**（不是"编不过"，而是"报对原因"）。
///
/// 三条用例各建一次：
/// * `Gpio.InputPullDown` ⇒ **E9010**：ATmega328P 没有内部下拉 ⇒ `chip.toml` 的 `[pin.*]`
///   不给 `Gpio.InputPullDown` 能力，HIR 的引脚能力检查当场拦下（并列出该脚可用能力）；
/// * 语句位置 `btn.is_high()`（读一次再扔掉）⇒ **E8002**（本骨架不静默丢转换/读）；
/// * 输出句柄上 `led.is_high()` ⇒ **E8002**（读引脚只对 `Gpio.Input*` 句柄实现）。
#[test]
fn avr_gpio_input_misuse_is_rejected_with_a_named_error() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-gpio-in-misuse");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-gpio-in-misuse\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"GPIO 输入误用的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    let header = "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\n";

    // ① `Gpio.InputPullDown`：芯片没有内部下拉（Table 13-1 p.60 只有 pull-up）⇒ HIR E9010
    std::fs::write(
        dir.join("main.zl"),
        format!("{header}periph btn: Gpio.InputPullDown on chip.pd2\n\nfn main() {{}}\n"),
    )
    .expect("写夹具源文件");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-gpio-in-misuse/main.zl",
        ],
        None,
    );
    assert!(
        !ok,
        "`Gpio.InputPullDown` 应当被拒绝（芯片没有内部下拉）：{log}"
    );
    assert!(
        log.contains("E9010") && log.contains("Gpio.InputPullDown"),
        "`Gpio.InputPullDown` 应当被引脚能力检查 E9010 点名：{log}"
    );
    assert!(
        log.contains("Gpio.InputPullUp"),
        "E9010 的 note 应当列出该脚可用能力（含 `Gpio.InputPullUp`）：{log}"
    );

    // ② 语句位置丢弃读引脚 `btn.is_high()` ⇒ E8002（后端点名"值位置"）
    std::fs::write(
        dir.join("main.zl"),
        format!(
            "{header}periph btn: Gpio.InputPullUp on chip.pd2\n\nfn main() {{\n  btn.is_high()\n}}\n"
        ),
    )
    .expect("写夹具源文件");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-gpio-in-misuse/main.zl",
        ],
        None,
    );
    assert!(!ok, "语句位置的 `btn.is_high()` 应当被拒绝：{log}");
    assert!(
        log.contains("E8002") && log.contains("值位置"),
        "语句位置读引脚应当 E8002 点名「值位置」：{log}"
    );

    // ③ 输出句柄上读引脚 `led.is_high()` ⇒ E8002（读引脚只对输入类句柄实现）
    std::fs::write(
        dir.join("main.zl"),
        format!(
            "{header}periph led: Gpio.Output on chip.pb5\n\nstate S = {{\n  b: bool = false\n}}\n\nfn main() {{\n  state.b = led.is_high()\n}}\n"
        ),
    )
    .expect("写夹具源文件");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-gpio-in-misuse/main.zl",
        ],
        None,
    );
    assert!(!ok, "输出句柄上的 `led.is_high()` 应当被拒绝：{log}");
    assert!(
        log.contains("E8002") && log.contains("输出类句柄"),
        "输出句柄读引脚应当 E8002 点名「输出类句柄」：{log}"
    );
}

/// §7.1 端到端：**bool 短路 `or` + 按位取反 `~` + 值位置 `if` 表达式** 在 **UNO 真机档**上
/// 能出一条完整 AVR 构建，产物机器码对得上 `isa` 的编码与数据手册的指令语义。
///
/// 夹具程序（三项能力都用上）：
///
/// ```zl
/// state S = { a: u8 = 0x0F, r: u16 = 0, flag: bool = false }
/// fn main() {
///   state.flag = btn.is_high() or btn.is_low()          // 短路 or（docs/03、docs/04）
///   state.r = if state.flag { ~(state.a as u16) } else { state.a as u16 }  // 值位置 if + ~u16
///   if state.flag { led.high() } else { led.low() }
/// }
/// ```
///
/// **证据边界（必读）**：本仓库**没有 AVR 模拟器** ⇒ 下面全部是**编码形状断言**（逐条按
/// `isa` 的编码独立重算、断言指令与操作数在/不在产物里），**不是语义验证**；`and`/`or`
/// 的短路"右侧真的没执行"、`~` 的位语义、值位置 `if` 的分支选择都只在真机/模拟器上能证。
/// 真板**未验证 ✗**。
#[test]
fn avr_or_bitnot_and_if_expression_emit_expected_machine_code() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-or-bitnot-ifx-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-or-bitnot-ifx\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"or / ~ / 值位置 if 的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph btn: Gpio.InputPullUp on chip.pd2\n\
         periph led: Gpio.Output on chip.pb5\n\
         \n\
         state S = {\n\
         \x20 a: u8 = 0x0F\n\
         \x20 r: u16 = 0\n\
         \x20 flag: bool = false\n\
         }\n\
         \n\
         fn main() {\n\
         \x20 state.flag = btn.is_high() or btn.is_low()\n\
         \x20 state.r = if state.flag { ~(state.a as u16) } else { state.a as u16 }\n\
         \x20 if state.flag {\n\
         \x20   led.high()\n\
         \x20 } else {\n\
         \x20   led.low()\n\
         \x20 }\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out_dir = root.join("target/zl-build/avr-debug-avr-or-bitnot-ifx-fixture-main");
    let _ = std::fs::remove_dir_all(&out_dir);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-or-bitnot-ifx-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 `or`/`~`/值位置 `if` 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out_dir.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 本夹具没有 `every` ⇒ 只有 RESET 一条向量（4 字节 JMP：32 KB 的 328P 用长向量）
    assert_eq!(words[0] & 0xFE0E, 0x940C, "向量 0 必须是 `JMP __reset__`");

    // 机器码按 AVR 指令集手册与 `isa` 的编码**独立重新编码**（与后端实现互为对照）：
    //   LDI Rd,K  = `1110 KKKK dddd KKKK`（p.92）
    //   SBI/CBI   = `1001 1010/1000 AAAA Abbb`（p.119 / p.55）
    //   SBIS A,b  = `1001 1011 AAAA Abbb`（p.120）
    //   CPI Rd,K  = `0011 KKKK dddd KKKK`（p.68）
    //   BREQ/BRNE = `BRBS/BRBC s=1`（p.37 / p.45）
    //   COM Rd    = `1001 010d dddd 0000`（p.64，`Rd ← $FF-Rd`）
    //   LDS/STS   = `1001 000d/001d dddd 0000` + k16（p.92 / p.120）
    let ldi = |rd: u8, k: u8| {
        0xE000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let sbi = |a: u8, b: u8| 0x9A00u16 | (((a as u16) & 0x1F) << 3) | (b as u16 & 0x07);
    let cbi = |a: u8, b: u8| 0x9800u16 | (((a as u16) & 0x1F) << 3) | (b as u16 & 0x07);
    let sbis = |a: u8, b: u8| 0x9B00u16 | (((a as u16) & 0x1F) << 3) | (b as u16 & 0x07);
    let cpi = |rd: u8, k: u8| {
        0x3000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let breq = |k: i8| 0xF000u16 | (((k as i16 as u16) & 0x7F) << 3) | 0b001;
    let brne = |k: i8| 0xF400u16 | (((k as i16 as u16) & 0x7F) << 3) | 0b001;
    let com = |rd: u8| 0x9400u16 | (((rd as u16) & 0x1F) << 4);
    let lds = |rd: u8, k: u16| (0x9000u16 | (((rd as u16) & 0x1F) << 4), k);
    let sts = |k: u16, rr: u8| (0x9200u16 | (((rr as u16) & 0x1F) << 4), k);
    let word_count = |w: u16| words.iter().filter(|x| **x == w).count();
    let has_pair = |pr: (u16, u16)| words.windows(2).any(|w| *w == [pr.0, pr.1]);

    // ── state 槽位：a(u8)=0x0100、r(u16)=0x0101..0x0102、flag(bool)=0x0103；
    //    值位置 `if` 的 u16 临时槽 = 0x0104..0x0105（state 之后第一个空位）
    const R: u16 = 0x0101;
    const FLAG: u16 = 0x0103;
    const TMP: u16 = 0x0104;

    // ① 初始化：`Gpio.InputPullUp on PD2` → CBI DDRD,2（输入）+ SBI PORTD,2（上拉）；
    //    `Gpio.Output on PB5` → SBI DDRB,5
    assert_eq!(
        word_count(cbi(0x0A, 2)),
        1,
        "输入方向：`CBI DDRD,2`（§13.2.1 p.59）"
    );
    assert_eq!(
        word_count(sbi(0x0B, 2)),
        1,
        "内部上拉：`SBI PORTD,2`（§13.2.1 p.59 / Table 13-1 p.60）"
    );
    assert_eq!(word_count(sbi(0x04, 5)), 1, "LED 输出方向：`SBI DDRB,5`");

    // ② 短路 `or`（bool）：两侧 `is_high()`/`is_low()` 的读引脚代码各一处
    //    （PIND 数据 0x29 ⇒ I/O 0x09），`CPI r24,0` + `BRNE +1` 是"lhs 为真就跳过 rhs"的分支
    assert_eq!(
        word_count(sbis(0x09, 2)),
        2,
        "`is_high() or is_low()` 的两侧读引脚代码都在产物里（一份在 rhs 路径上）"
    );
    assert_eq!(
        word_count(ldi(24, 0)),
        2,
        "两侧读引脚的「物理低」常量（各一条 `LDI r24,0`）"
    );
    assert_eq!(
        word_count(ldi(24, 1)),
        3,
        "「物理高/归一化」常量：两侧读引脚各 1 条 + 短路 or 的真分支归一化 1 条"
    );
    assert!(
        word_count(brne(1)) >= 1,
        "短路 `or` 的 `BRNE +1`（lhs 非 0 ⇒ 跳过 RJMP，不再求值 rhs）"
    );
    // 结果写回 `state.flag`（bool 只占 1 字节：0x0103）
    assert!(
        has_pair(sts(FLAG, 24)),
        "`state.flag` 的 bool 结果应当 `STS 0x0103,r24`"
    );

    // ③ 值位置 `if`：条件是 `state.flag`（1 字节）⇒ `LDS r24,0x0103` + `CPI r24,0` + `BRNE +1`
    assert!(
        has_pair(lds(24, FLAG)),
        "值位置 `if` 的条件读 `state.flag`：`LDS r24,0x0103`"
    );
    // 两条分支都真的在产物里：`state.a as u16` 的零扩展 `LDI r25,0`（then/else 各一条）
    assert_eq!(
        word_count(ldi(25, 0)),
        2,
        "值位置 `if` 的两条分支各有一条 `state.a as u16` 的零扩展 `LDI r25,0`"
    );
    // then 分支的 `~u16`：低字节 `COM r24` + 高字节 `COM r25` 各恰好一条
    assert_eq!(
        word_count(com(24)),
        1,
        "`~u16` 的低字节：`COM r24`（手册 p.64）"
    );
    assert_eq!(
        word_count(com(25)),
        1,
        "`~u16` 的高字节：`COM r25`（手册 p.64）"
    );
    // 值位置 `if` 经**临时槽** 0x0104..0x0105：分支写、汇合后读
    assert!(
        has_pair(sts(TMP, 24)) && has_pair(sts(TMP + 1, 25)),
        "值位置 `if` 的分支结果应当写临时槽 0x0104/0x0105"
    );
    assert!(
        has_pair(lds(24, TMP)) && has_pair(lds(25, TMP + 1)),
        "值位置 `if` 汇合后应当从临时槽 0x0104/0x0105 载入结果"
    );
    // 结果写回 `state.r`（u16 小端）
    assert!(
        has_pair(sts(R, 24)) && has_pair(sts(R + 1, 25)),
        "值位置 `if` 的结果应当写回 `state.r`（0x0101/0x0102）"
    );
    // 条件判据总共 3 处：短路 or 的 lhs、值位置 if、语句 if
    assert_eq!(
        word_count(cpi(24, 0)),
        3,
        "应当有 3 处 `CPI r24,0`（短路 or、值位置 if、语句 if 各一）"
    );
    assert_eq!(
        word_count(brne(1)),
        3,
        "应当有 3 处 `BRNE +1`（短路 or、值位置 if、语句 if 各一）"
    );
    // `BREQ +1` 只来自短路 `and` —— 本程序没有 `and`（`or` 用 BRNE），断言它不出现，
    // 防止把 or/and 的跳转写反
    assert_eq!(
        word_count(breq(1)),
        0,
        "`or` 的短路用 `BRNE`（真就跳过 rhs）；`BREQ` 只应出现在 `and` 的短路里"
    );

    // ④ 语句 `if state.flag { led.high() } else { led.low() }`：then/else 各一条
    assert_eq!(
        word_count(sbi(0x05, 5)),
        1,
        "then 体 `SBI PORTB,5`（led.high()）"
    );
    assert_eq!(
        word_count(cbi(0x05, 5)),
        1,
        "else 体 `CBI PORTB,5`（led.low()）"
    );
}

/// 端到端：**AVR 十进制打印**（`console.write(<u8/u16/u32>)`，2026-11-02 task-34）。
///
/// 夹具：`console.write(state.n)`（运行期 u32）+ `console.write_line(123u16)`。
/// 断言的是**机器码**（自算编码，不靠 clang/avr-gcc）：十进制转换必须是
/// **10 的幂重复减法**的形状 —— `CP/CPC` 比较 + `SUB/SBC` 减 + `INC` 数位 +
/// `CPI/BRNE` 前导零判断 + `ADD` 变 ASCII；10 的幂常量逐字节 `LDI` 进 `OP`(r16..19)。
///
/// **真板未验证 ✗**：没有在真板上核 UART 输出的十进制字符串（sim 侧有逐字节对拍）。
#[test]
fn avr_console_write_integer_emits_decimal_conversion() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-dec-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-dec\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"console.write(<整数>) 十进制打印的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        // 运行期 u32（state 读）+ 常量 u16；`write_line` 的 CRLF 规则不变。
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph console: Uart(baud = 115_200) on chip.pd1\n\
         \n\
         state S = {\n\
         \x20 n: u32 = 4294967295\n\
         }\n\
         \n\
         fn main() {\n\
         \x20 console.write(state.n)\n\
         \x20 console.write_line(123u16)\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out = root.join("target/zl-build/avr-debug-avr-dec-fixture-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-dec-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 `console.write(<整数>)` 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();

    // 自算 AVR 编码（与 `crates/zl-cgen-avr/src/isa` 独立；位模式见 AVR 指令集手册）
    let ldi = |d: u8, k: u8| -> u16 {
        0xE000 | (((k & 0xF0) as u16) << 4) | (((d - 16) as u16) << 4) | (k & 0x0F) as u16
    };
    let rr = |base: u16, d: u8, r: u8| -> u16 {
        base | ((r as u16 & 0x10) << 5) | ((d as u16 & 0x1F) << 4) | (r as u16 & 0x0F)
    };
    let cp = |d: u8, r: u8| rr(0x1400, d, r);
    let cpc = |d: u8, r: u8| rr(0x0400, d, r);
    let sub = |d: u8, r: u8| rr(0x1800, d, r);
    let sbc = |d: u8, r: u8| rr(0x0800, d, r);
    let add = |d: u8, r: u8| rr(0x0C00, d, r);
    let cpi = |d: u8, k: u8| -> u16 {
        0x3000 | (((k & 0xF0) as u16) << 4) | (((d - 16) as u16) << 4) | (k & 0x0F) as u16
    };

    // 有 UART 环（十进制打印的标量实参是运行期值 ⇒ 环 + 两个 USART ISR）
    // ⇒ 向量表到 USART_UDRE(19) 共 20 条 4 字节 `JMP`。
    assert_eq!(words[0] & 0xFE0E, 0x940C, "向量 0 必须是 `JMP __reset__`");
    for v in 0..20usize {
        assert_eq!(
            words[v * 2] & 0xFE0E,
            0x940C,
            "向量 {v} 必须是 4 字节 `JMP`（有 UART 环 ⇒ 20 条向量）"
        );
    }

    // 十进制转换的核心形状：u32 的 4 字节 `CP/CPC` 比较 + `SUB/SBC` 减
    assert!(
        words.contains(&cp(24, 16)),
        "缺 `CP r24,r16`（value vs pow 比较）"
    );
    for i in 1..4u8 {
        assert!(
            words.contains(&cpc(24 + i, 16 + i)),
            "缺 `CPC r{},r{}`（4 字节比较链）",
            24 + i,
            16 + i
        );
    }
    assert!(
        words.contains(&sub(24, 16)),
        "缺 `SUB r24,r16`（value -= pow 低字节）"
    );
    for i in 1..4u8 {
        assert!(
            words.contains(&sbc(24 + i, 16 + i)),
            "缺 `SBC r{},r{}`（4 字节减法链）",
            24 + i,
            16 + i
        );
    }
    assert!(
        words.contains(&add(24, 16)),
        "缺 `ADD r24,r16`（digit → ASCII '0'+digit）"
    );
    assert!(
        words.contains(&cpi(24, 0)),
        "缺 `CPI r24,0`（digit==0 / 前导零判断）"
    );
    let inc24 = 0x9403u16 | (24u16 << 4);
    assert!(words.contains(&inc24), "缺 `INC r24`（数这一位的数字）");

    // 10 的幂常量：u32 的 1e9 = 0x3B9A_CA00 逐字节 `LDI` 到 OP..OP+3；
    // u16 的 10000 = 0x2710 也应当出现（`write_line(123u16)` 走 u16 的幂表）。
    for (r, k) in [(16u8, 0x00u8), (17, 0xCA), (18, 0x9A), (19, 0x3B)] {
        assert!(
            words.contains(&ldi(r, k)),
            "缺 `LDI r{r},0x{k:02X}`（u32 的 1e9 幂常量）"
        );
    }
    for (r, k) in [(16u8, 0x10u8), (17, 0x27)] {
        assert!(
            words.contains(&ldi(r, k)),
            "缺 `LDI r{r},0x{k:02X}`（u16 的 10000 幂常量）"
        );
    }
}

/// 端到端：**AVR 软件除法/取余**（`/` `%`，2026-11-03 task-38）。
///
/// 夹具：`state.q = state.a / state.b` + `state.r = state.a % state.b`（u16，运行期值）。
/// 断言的是**机器码**（自算编码，不用 clang/avr-gcc）：8n 轮移位-减长除的形状 ——
/// `ADD/ADC` 左移链、`CP/CPC` 比较、`SUB/SBC` 减除数、`LDI r20,8w` + `SUBI r20,1` +
/// `BREQ`/`RJMP` 循环、`INC` 置商位，以及**运行期除零检查**后的 `RJMP .` 停机点。
///
/// **真板未验证 ✗**：没有在真板上核除法的时序/除零停机行为（sim 侧有逐值对拍）。
#[test]
fn avr_division_emits_shift_subtract_long_division() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-div-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-div\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"AVR 软件除法/取余的端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n\
         \x20 a: u16 = 4660\n\
         \x20 b: u16 = 255\n\
         \x20 q: u16 = 0\n\
         \x20 r: u16 = 0\n\
         }\n\
         \n\
         fn main() {\n\
         \x20 state.q = state.a / state.b\n\
         \x20 state.r = state.a % state.b\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out = root.join("target/zl-build/avr-debug-avr-div-fixture-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-div-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 `/` `%` 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();

    // 自算 AVR 编码（位模式见 AVR 指令集手册；与后端 `isa` 独立实现）
    let rr = |base: u16, d: u8, r: u8| -> u16 {
        base | ((r as u16 & 0x10) << 5) | ((d as u16 & 0x1F) << 4) | (r as u16 & 0x0F)
    };
    let ldi = |d: u8, k: u8| -> u16 {
        0xE000 | (((k & 0xF0) as u16) << 4) | (((d - 16) as u16) << 4) | (k & 0x0F) as u16
    };
    let add = |d: u8, r: u8| rr(0x0C00, d, r);
    let adc = |d: u8, r: u8| rr(0x1C00, d, r);
    let cp = |d: u8, r: u8| rr(0x1400, d, r);
    let cpc = |d: u8, r: u8| rr(0x0400, d, r);
    let sub = |d: u8, r: u8| rr(0x1800, d, r);
    let sbc = |d: u8, r: u8| rr(0x0800, d, r);
    let or = |d: u8, r: u8| rr(0x2800, d, r);
    let subi = |d: u8, k: u8| -> u16 {
        0x5000 | (((k & 0xF0) as u16) << 4) | (((d - 16) as u16) << 4) | (k & 0x0F) as u16
    };
    let cpi = |d: u8, k: u8| -> u16 {
        0x3000 | (((k & 0xF0) as u16) << 4) | (((d - 16) as u16) << 4) | (k & 0x0F) as u16
    };
    let inc24 = 0x9403u16 | (24u16 << 4);
    let breq1 = 0xF000u16 | ((1 & 0x7F) << 3) | 0b001;

    assert_eq!(words[0] & 0xFE0E, 0x940C, "向量 0 必须是 `JMP __reset__`");
    // u16 ⇒ 8w = 16 轮；除数 V 装 OP(r16..17)；D/R 用 ACC(r24..27)
    assert!(
        words.contains(&ldi(20, 16)),
        "缺 `LDI r20,16`（u16 的 8n 轮循环计数）"
    );
    assert!(
        words.contains(&subi(20, 1)),
        "缺 `SUBI r20,1`（循环计数递减）"
    );
    assert!(words.contains(&breq1), "缺 `BREQ .+1`（计数到 0 退出）");
    assert!(
        words.contains(&add(24, 24)),
        "缺 `ADD r24,r24`（被除数低字节 LSL ⇒ C 拿最高位）"
    );
    assert!(
        words.contains(&adc(25, 25)),
        "缺 `ADC r25,r25`（被除数高字节 ROL）"
    );
    assert!(
        words.contains(&cp(24, 16)) && words.contains(&cpc(25, 17)),
        "缺 `CP/CPC` 2 字节比较（R vs V）"
    );
    assert!(
        words.contains(&sub(24, 16)) && words.contains(&sbc(25, 17)),
        "缺 `SUB/SBC` 2 字节减法（R -= V）"
    );
    assert!(words.contains(&inc24), "缺 `INC r24`（把这一位商置 1）");
    assert!(
        words.contains(&or(24, 16)) && words.contains(&cpi(24, 0)),
        "缺运行期除零检查（`OR r24,r16` + `CPI r24,0`）"
    );
    assert!(
        words.contains(&0xCFFF),
        "缺运行期除零时的 `RJMP .` 自旋停机点（trap 近似）"
    );
}

/// 端到端：**AVR PWM（Timer1/OC1A，2026-11-03 task-40）**。
///
/// 夹具：`periph lamp: Pwm(hz = 1_000) on chip.pb1` + `lamp.set(25u8)`。
/// 断言的是**机器码**（自算编码，不用 clang/avr-gcc）：初始化/占空比寄存器序列 ——
/// `TCCR1B` 先停表再启动、`TCCR1A` = WGM11(0x02) 后再读-改-写 COM1A(0x80)、
/// `ICR1 = 15999 (0x3E7F)`、`OCR1A = 3999 (0x0F9F)`，且 **16 位寄存器先写高字节再写低字节**
/// （§15.3 p.91-93）。引脚：`SBI DDRB,1` + `CBI PORTB,1`。
///
/// **真板未验证 ✗**：没有示波器/逻辑分析仪核对 PB1 上的 1 kHz/25% 波形
/// （sim 未建模 Timer1 ⇒ 只有构建级/寄存器级证据，见芯片包 `SOURCE` §10）。
#[test]
fn avr_pwm_timer1_emits_init_and_duty_registers() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-pwm-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-pwm\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"Timer1 PWM 的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        // PB1 = OC1A（数据手册 p.3 引脚表）；hz=1000 ⇒ TOP=15999；25% ⇒ OCR1A=3999
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph lamp: Pwm(hz = 1_000) on chip.pb1\n\
         \n\
         fn main() {\n\
         \x20 lamp.set(25u8)\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out = root.join("target/zl-build/avr-debug-avr-pwm-fixture-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-pwm-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 Timer1 PWM 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();

    // 自算 AVR 编码（位模式见 AVR 指令集手册；与后端 `isa` 独立实现）
    let ldi = |rd: u8, k: u8| {
        0xE000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let sts = |k: u16, rr: u8| (0x9200u16 | (((rr as u16) & 0x1F) << 4), k);
    let sbi = |a: u8, b: u8| 0x9A00u16 | ((a as u16) << 3) | b as u16;
    let cbi = |a: u8, b: u8| 0x9800u16 | ((a as u16) << 3) | b as u16;
    let has_sts = |k: u16, rr: u8| {
        let p = sts(k, rr);
        words.windows(2).any(|w| *w == [p.0, p.1])
    };
    let at_sts = |k: u16, rr: u8| {
        let p = sts(k, rr);
        words.windows(2).position(|w| *w == [p.0, p.1])
    };

    // 无 `every` / UART 环 ⇒ 只有 RESET 一条 4 字节 `JMP` 向量
    assert_eq!(words[0] & 0xFE0E, 0x940C, "向量 0 必须是 `JMP __reset__`");

    // TCCR1B（0x81）= 0 停表；TCCR1A（0x80）= 0x02（WGM11）；ICR1 = 15999（高 0x3E / 低 0x7F）
    assert!(has_sts(0x81, 16), "缺 `STS TCCR1B,r16`（停表/启动）");
    assert!(
        words.contains(&ldi(16, 0x02)) && has_sts(0x80, 16),
        "缺 `TCCR1A ← 0x02`（WGM11 = Fast PWM 模式位）"
    );
    assert!(has_sts(0x87, 16), "缺 `STS ICR1H,r16`（0x87 是高字节）");
    assert!(has_sts(0x86, 16), "缺 `STS ICR1L,r16`（0x86 是低字节）");
    assert!(
        words.contains(&ldi(16, 0x3E)) && words.contains(&ldi(16, 0x7F)),
        "缺 ICR1 = 15999（0x3E7F）的高/低字节常量"
    );
    assert!(
        at_sts(0x87, 16) < at_sts(0x86, 16),
        "ICR1 必须先写高字节(0x87)再写低字节(0x86)（§15.3 p.91-93）"
    );
    // TCCR1B = 0x19 = WGM13|WGM12|CS=001（启动、无预分频）
    assert!(
        words.contains(&ldi(16, 0x19)) && has_sts(0x81, 16),
        "缺 `TCCR1B ← 0x19`（WGM13|WGM12|CS=001）"
    );
    // OCR1A = 3999（0x0F9F）：高字节 0x89 先、低字节 0x88 后
    assert!(
        has_sts(0x89, 16) && has_sts(0x88, 16),
        "缺 OCR1A 高/低字节写入"
    );
    assert!(
        words.contains(&ldi(16, 0x0F)) && words.contains(&ldi(16, 0x9F)),
        "缺 OCR1A = 3999（0x0F9F）的高/低字节常量"
    );
    assert!(
        at_sts(0x89, 16) < at_sts(0x88, 16),
        "OCR1A 必须先写高字节(0x89)再写低字节(0x88)（§15.3 p.91-93）"
    );
    // COM1A = 非反相 0b10（bit7:6）⇒ 读-改-写 TCCR1A：LDI 0x3F（清位掩码）+ LDI 0x80 + STS 0x80,r24
    assert!(
        words.contains(&ldi(16, 0x3F)) && words.contains(&ldi(16, 0x80)) && has_sts(0x80, 24),
        "缺 TCCR1A 的读-改-写（COM1A1=1；保留 WGM11）"
    );
    // 引脚：PB1 是 DDRB 的 bit1（数据 0x24 ⇒ I/O 0x04）、PORTB 的 bit1（数据 0x25 ⇒ I/O 0x05）
    assert!(
        words.contains(&sbi(0x04, 1)),
        "缺 `SBI DDRB,1`（OC1A 输出）"
    );
    assert!(
        words.contains(&cbi(0x05, 1)),
        "缺 `CBI PORTB,1`（OC 接管前的低电平）"
    );
}

/// 端到端：**AVR PWM 补全 —— Timer2（OC2A=PB3，2026-11-03 task-46）**。
///
/// 夹具：`periph lamp: Pwm(hz = 62_500) on chip.pb3` + `lamp.set(25u8)`。
/// 断言的是**机器码**（自算编码）：Timer2 的 Fast PWM（WGM22:0=3，TOP 固定 0xFF，
/// §17.7.3 p.122；CS22:0 见 Table 17-9 p.131）初始化 + 占空比寄存器：
/// `TCCR2B` 先停表再写 CS=001、`TCCR2A = WGM21:0=0x03` 后读-改-写 COM2A1(0x80)、
/// `OCR2A = round(25·256/100) − 1 = 63 (0x3F)`，引脚 `SBI DDRB,3` + `CBI PORTB,3`。
///
/// **真板未验证 ✗**：没有示波器/逻辑分析仪核对 PB3 上的 62.5 kHz/25% 波形
/// （sim 未建模 Timer2 ⇒ 只有构建级/寄存器级证据，见芯片包 `SOURCE` §10）。
#[test]
fn avr_pwm_timer2_emits_init_and_duty_registers() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-pwm2-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-pwm2\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"Timer2 PWM 的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        // PB3 = OC2A（数据手册 p.3 引脚表）；hz=62 500 ⇒ F_CPU/(1·256)，CS=001；
        // set(25) ⇒ OCR2A = round(25·256/100) − 1 = 63
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph lamp: Pwm(hz = 62_500) on chip.pb3\n\
         \n\
         fn main() {\n\
         \x20 lamp.set(25u8)\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out = root.join("target/zl-build/avr-debug-avr-pwm2-fixture-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-pwm2-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 Timer2 PWM 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();

    // 自算 AVR 编码（位模式见 AVR 指令集手册；与后端 `isa` 独立实现）
    let ldi = |rd: u8, k: u8| {
        0xE000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let sts = |k: u16, rr: u8| (0x9200u16 | (((rr as u16) & 0x1F) << 4), k);
    let sbi = |a: u8, b: u8| 0x9A00u16 | ((a as u16) << 3) | b as u16;
    let cbi = |a: u8, b: u8| 0x9800u16 | ((a as u16) << 3) | b as u16;
    let has_sts = |k: u16, rr: u8| {
        let p = sts(k, rr);
        words.windows(2).any(|w| *w == [p.0, p.1])
    };

    // 无 `every` / UART 环 ⇒ 只有 RESET 一条 4 字节 `JMP` 向量
    assert_eq!(words[0] & 0xFE0E, 0x940C, "向量 0 必须是 `JMP __reset__`");

    // 寄存器数据地址（Register Summary p.277）：TCCR2A=0xB0 / TCCR2B=0xB1 / OCR2A=0xB3
    assert!(has_sts(0xB0, 16), "缺 `STS TCCR2A,r16`（WGM21:0 = 0x03）");
    assert!(
        has_sts(0xB1, 16),
        "缺 `STS TCCR2B,r16`（先停表、再写 CS=001）"
    );
    assert!(has_sts(0xB3, 16), "缺 `STS OCR2A,r16`");
    // COM2A = 非反相 0b10 << 6 = 0x80 ⇒ 读-改-写 TCCR2A：LDI 0x3F（清位掩码）+ LDI 0x80 + STS 0xB0,r24
    assert!(
        words.contains(&ldi(16, 0x3F)) && words.contains(&ldi(16, 0x80)) && has_sts(0xB0, 24),
        "缺 TCCR2A 的读-改-写（COM2A1=1；保留 WGM21:0）"
    );
    // 立即数：WGM21:0=0x03、OCR2A=0x3F、CS=0x01、停表 0
    assert!(
        words.contains(&ldi(16, 0x03))
            && words.contains(&ldi(16, 0x3F))
            && words.contains(&ldi(16, 0x01))
            && words.contains(&ldi(16, 0x00)),
        "缺 Timer2 的 WGM/OCR/CS/停表立即数"
    );
    // 引脚：PB3 = DDRB 的 bit3（数据 0x24 ⇒ I/O 0x04）、PORTB 的 bit3（数据 0x25 ⇒ I/O 0x05）
    assert!(
        words.contains(&sbi(0x04, 3)),
        "缺 `SBI DDRB,3`（OC2A 输出）"
    );
    assert!(
        words.contains(&cbi(0x05, 3)),
        "缺 `CBI PORTB,3`（OC 接管前的低电平）"
    );
}

// ───────────────────── Pwm 门控/原始比较值（task-103） ─────────────────────

/// 端到端：**`Pwm.set_raw` / `enable` / `disable`**（task-103）在 AVR 上真构建。
///
/// 夹具：`periph lamp: Pwm(hz = 1_000) on chip.pb1`（Timer1/OC1A，TOP=15999）+
/// `set_raw(4000u16)` → `enable()` → `disable()`。
/// 断言机器码：OCR1A = **4000 = 0x0FA0**（直接写比较值，不换算百分比）、
/// `TCCR1A` 的 COM1A 被置成非反相（0x80 掩码）、`disable()` 后 `CBI PORTB,1`
/// 把引脚拉成 GPIO 物理低。
///
/// **真板未验证 ✗**：没有示波器核对 PB1 的实际波形/门控；sim 不建模 Timer1 输出。
#[test]
fn avr_pwm_set_raw_enable_disable_machine_code() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-pwm-gate-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-pwm-gate\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"Pwm set_raw/enable/disable 的 AVR 端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph lamp: Pwm(hz = 1_000) on chip.pb1\n\
         \n\
         fn main() {\n\
         \x20 lamp.set_raw(4000u16)\n\
         \x20 lamp.enable()\n\
         \x20 lamp.disable()\n\
         }\n",
    )
    .expect("写夹具源文件");

    let out = root.join("target/zl-build/avr-debug-avr-pwm-gate-fixture-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-pwm-gate-fixture/main.zl",
        ],
        None,
    );
    assert!(ok, "带 set_raw/enable/disable 的 AVR 构建应当成功：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let ldi = |rd: u8, k: u8| {
        0xE000u16 | (((k as u16) & 0xF0) << 4) | (((rd - 16) as u16) << 4) | (k as u16 & 0x0F)
    };
    let sts = |k: u16, rr: u8| (0x9200u16 | (((rr as u16) & 0x1F) << 4), k);
    let cbi = |a: u8, b: u8| 0x9800u16 | ((a as u16) << 3) | b as u16;
    let has_sts = |k: u16, rr: u8| {
        let p = sts(k, rr);
        words.windows(2).any(|w| *w == [p.0, p.1])
    };
    // OCR1AH=0x89 / OCR1AL=0x88（Register Summary p.278）：set_raw(4000) ⇒ 0x0FA0
    assert!(has_sts(0x89, 16) && has_sts(0x88, 16), "缺 OCR1A 的 STS 写");
    assert!(
        words.contains(&ldi(16, 0x0F)) && words.contains(&ldi(16, 0xA0)),
        "OCR1A 应直接写 0x0FA0（高 0x0F / 低 0xA0；set_raw 不换算百分比）"
    );
    // COM1A=0b10 ⇒ 读-改-写用的立即数 0x80；disable() 把 PB1 拉物理低 ⇒ CBI PORTB,1
    assert!(
        words.contains(&ldi(16, 0x80)),
        "TCCR1A 的 COM1A 应被置成非反相 PWM（0x80 掩码）"
    );
    assert!(
        words.contains(&cbi(0x05, 1)),
        "disable() 之后应当把 PB1 拉成 GPIO 物理低（`CBI PORTB,1`）"
    );
}

/// 端到端：**`set_raw` 常量越界 ⇒ `E4001`**（不是 E8002）：Timer0（8 位，TOP=0xFF）上 300。
#[test]
fn avr_pwm_set_raw_const_out_of_range_is_e4001_at_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-pwm-raw-bad-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-pwm-raw-bad\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"set_raw 越界的 AVR 夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph lamp: Pwm(hz = 62_500) on chip.pd6\n\
         \n\
         fn main() {\n\
         \x20 lamp.set_raw(300u16)\n\
         }\n",
    )
    .expect("写夹具源文件");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-pwm-raw-bad-fixture/main.zl",
        ],
        None,
    );
    assert!(!ok, "Timer0 上 set_raw(300) 应当编译失败：{log}");
    assert!(log.contains("E4001"), "应报 E4001：{log}");
    assert!(
        log.contains("255") || log.contains("0..=255"),
        "诊断应写清有效范围（Timer0 TOP=255）：{log}"
    );
}

// ───────────────────── task-118：外设句柄形参（按句柄实参单态化） ─────────────────────

/// 写一个用**外设句柄形参**的 AVR 夹具工程，返回工程目录。
fn handle_param_fixture(tag: &str, main_src: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/avr-handle-param-{tag}"));
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-handle-param-{tag}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"AVR 外设句柄形参端到端夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(dir.join("main.zl"), main_src).expect("写夹具源文件");
    dir
}

/// **task-118**：`fn drive(dev: Gpio.Output) { dev.high() }` 被 `lamp`(PB5) 与 `led`(PB0)
/// 两个外设调用 ⇒ AVR 后端按**句柄实参单态化**出两份无参实例，各自写自己的 `PORTB` 位。
///
/// 断言的是**机器码**（不是"编译过了"）：`SBI 0x05,5`（lamp=PB5）与 `SBI 0x05,0`
/// （led=PB0）都在 HEX 里；两条调用各是一条 4 字节 `CALL`。
/// **真板未验证 ✗**（只有构建级/寄存器级证据）。
#[test]
fn avr_handle_param_monomorphizes_per_peripheral() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let _dir = handle_param_fixture(
        "mono",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph lamp: Gpio.Output on chip.pb5\n\
         periph led: Gpio.Output on chip.pb1\n\
         \n\
         fn drive(dev: Gpio.Output) {\n\
         \x20 dev.high()\n\
         }\n\
         \n\
         fn main() {\n\
         \x20 drive(lamp)\n\
         \x20 drive(led)\n\
         }\n",
    );
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-mono-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-mono/main.zl",
        ],
        None,
    );
    assert!(ok, "句柄形参函数应按外设单态化后编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // PORTB 数据地址 0x25 ⇒ I/O 0x05：PB5 = 0x9A2D、PB1 = 0x9A29（SBI 编码见 isa::sbi）
    assert!(
        words.contains(&0x9A2D),
        "缺 `SBI 0x05,5`（lamp=PB5 的实例没生成）：{log}"
    );
    assert!(
        words.contains(&0x9A29),
        "缺 `SBI 0x05,1`（led=PB1 的实例没生成）：{log}"
    );
    let calls = words.iter().filter(|w| (**w & 0xFE0E) == 0x940E).count();
    assert_eq!(calls, 2, "main 里两次句柄形参调用应各是一条 CALL：{log}");
}

/// **task-118 失败用例**：句柄形参与值形参混用 ⇒ `E8002` 点名（不硬凑、不静默降级）。
#[test]
fn avr_handle_param_with_value_params_is_rejected() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let _dir = handle_param_fixture(
        "value-param",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph lamp: Gpio.Output on chip.pb5\n\
         \n\
         fn drive(dev: Gpio.Output, n: u8) {\n\
         \x20 dev.high()\n\
         }\n\
         \n\
         fn main() {\n\
         \x20 drive(lamp, 1u8)\n\
         }\n",
    );
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-value-param-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-value-param/main.zl",
        ],
        None,
    );
    assert!(!ok, "句柄形参混值形参本应编译失败：{log}");
    assert!(log.contains("E8002"), "应点名 E8002：{log}");
    assert!(
        log.contains("句柄形参") || log.contains("形参"),
        "诊断应说清是形参问题：{log}"
    );
}

// ───────────────────── task-121：值形参 / 返回值的调用约定 ─────────────────────

/// **task-121**：`fn setn(v: u8)` + `fn inc(x: u8) -> u8` 在 AVR 真机档上：
/// 实参装参数寄存器（r24 槽 0）→ `CALL`；返回值从 r24 取回并写回 `state.y`。
///
/// 断言机器码：`LDI r16,7`/`LDI r16,41`（常量先进 OP=r16，再搬进 r24）、3 条 `CALL`、
/// `STS 0x0101,r24`（`state.y` = 第二个 state 字段，返回的低字节）、至少 1 条 `RET`。
/// **真板未验证 ✗**。
#[test]
fn avr_value_params_and_returns_emit_register_passing() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let _dir = handle_param_fixture(
        "value-call",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: u8 = 0\n  y: u8 = 0\n}\n\
         \n\
         fn setn(v: u8) {\n  state.x = v\n}\n\
         \n\
         fn inc(x: u8) -> u8 {\n  x + 1u8\n}\n\
         \n\
         fn main() {\n  setn(7u8)\n  state.y = inc(41u8)\n  setn(state.y)\n}\n",
    );
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-value-call-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-value-call/main.zl",
        ],
        None,
    );
    assert!(ok, "值形参/返回值程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    // 常量先在 OP（r16）里，再 MOV 进 ACC（r24）→ 临时槽 → LDS r24 → CALL
    assert!(
        words.contains(&isa::ldi(16, 7)),
        "缺 `LDI r16,7`（setn(7) 的实参装载）：{log}"
    );
    assert!(
        words.contains(&isa::ldi(16, 41)),
        "缺 `LDI r16,41`（inc(41) 的实参装载）：{log}"
    );
    let calls = words.iter().filter(|w| (**w & 0xFE0E) == 0x940E).count();
    assert_eq!(calls, 3, "main 里 3 条调用应各是一条 CALL：{log}");
    // state.x = 0x0100、state.y = 0x0101（按声明顺序）；返回值 u8 在 r24 ⇒ 存 state.y
    let (w1, w2) = isa::sts(0x0101, 24);
    assert!(
        words.windows(2).any(|w| w[0] == w1 && w[1] == w2),
        "缺 `STS 0x0101,r24`（inc 的返回值写回 state.y）：{log}"
    );
    assert!(
        words.iter().filter(|w| **w == isa::RET).count() >= 2,
        "两个带参数/返回值的函数各应以 RET 结束：{log}"
    );
}

/// **f32 四则运算（task-167/219d/219e）**：加/减/乘/除都有软浮点助手 ⇒ 都能真构建。
/// ① `mulf(a,b) = a*b` ⇒ 构建成功（task-219d）；
/// ② `divf(a,b) = a/b` ⇒ 构建成功（task-219e；语义由 `zl-avr-sim` 的
///    `semantics_f32_div_matches_host` 逐位对照 host 覆盖）。
#[test]
fn avr_f32_arithmetic_four_ops_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _dir = handle_param_fixture(
        "irq-f32-arith",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  z: f32 = 0.0\n}\n\
         \n\
         fn mulf(a: f32, b: f32) -> f32 {\n  a * b\n}\n\
         \n\
         fn main() {\n  state.z = mulf(1.0, 2.0)\n}\n",
    );
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-irq-f32-arith/main.zl",
        ],
        None,
    );
    assert!(ok, "运行时 f32 乘法应能构建（task-219d 软浮点助手）：{log}");
    assert!(!log.contains("E8002"), "乘法不该再 E8002：{log}");
    // 除法仍点名
    let _dir2 = handle_param_fixture(
        "irq-f32-div",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  z: f32 = 0.0\n}\n\
         \n\
         fn divf(a: f32, b: f32) -> f32 {\n  a / b\n}\n\
         \n\
         fn main() {\n  state.z = divf(1.0, 2.0)\n}\n",
    );
    let (ok2, log2) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-irq-f32-div/main.zl",
        ],
        None,
    );
    assert!(
        ok2,
        "运行时 f32 除法应能构建（task-219e 恢复除法助手）：{log2}"
    );
    assert!(!log2.contains("E8002"), "除法不该再 E8002：{log2}");
}

// ───────────────────── task-126：AVR 栈传参（>4 参数）+ 嵌套调用实参 ─────────────────────

/// **task-126**：`fn sum6(a..f: u8)`（第 5/6 个参数走栈）+ 嵌套调用实参（`sum6(…, inc(6))`，
/// 外层 `inc(sum6(...))`）在 AVR 真机档上：HEX 里必须同时出现
/// **栈参数压栈（PUSH）**、**被调方取参数/还原返回地址（POP/PUSH）**、**3 条 CALL**
/// （`fn_inc` ×2 + `fn_sum6` ×1）与 **≥2 条 RET**。
/// **真板未验证 ✗**（构建级/机器码级；语义正确性由 `zl-cgen-avr/tests/semantics.rs` 真跑证明）。
#[test]
fn avr_stack_params_and_nested_call_args_emit_push_pop_and_calls() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let _dir = handle_param_fixture(
        "stack-call",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: u8 = 0\n}\n\
         \n\
         fn inc(x: u8) -> u8 {\n  x + 1u8\n}\n\
         \n\
         fn sum6(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8) -> u8 {\n\
         \x20 a + b + c + d + e + f\n\
         }\n\
         \n\
         fn main() {\n  state.x = inc(sum6(1u8, 2u8, 3u8, 4u8, 5u8, inc(6u8)))\n}\n",
    );
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-stack-call-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-stack-call/main.zl",
        ],
        None,
    );
    assert!(ok, "栈传参 + 嵌套调用实参程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 3 条 CALL：main 里 `inc(6)`、`sum6(...)`、外层 `inc(...)`
    let calls = words.iter().filter(|w| (**w & 0xFE0E) == 0x940E).count();
    assert_eq!(calls, 3, "应有 3 条 4 字节 CALL（2×inc + 1×sum6）：{log}");
    // PUSH/POP：调用点压栈参数 + 求值嵌套实参的栈中转 + 被调方取栈参数/还原返回地址
    let pushes = words.iter().filter(|w| (**w & 0xFE0F) == 0x920F).count();
    let pops = words.iter().filter(|w| (**w & 0xFE0F) == 0x900F).count();
    assert!(
        pushes >= 12,
        "栈传参/嵌套实参应有 ≥12 条 PUSH（实际 {pushes}）：{log}"
    );
    assert!(
        pops >= 12,
        "取栈参数/还原返回地址/弹回嵌套实参应有 ≥12 条 POP（实际 {pops}）：{log}"
    );
    // 返回值/函数末尾：≥2 条 RET（inc、sum6）
    assert!(
        words.iter().filter(|w| **w == 0x9508).count() >= 2,
        "inc/sum6 都应以 RET 结束：{log}"
    );
}

/// **task-126 反空转边界**：只有 **≤4 个参数且实参没有嵌套调用** 的既有程序，产物必须
/// 逐字节不变 —— 这里把同一个 `fn inc(x: u8) -> u8` 程序的机器码与"期望的旧路径形状"
/// 对齐：栈传参代码（PUSH/POP）**一条都不应出现**（只允许 CALL/RET/LDS/STS 等寄存器传参）。
#[test]
fn avr_register_params_emit_no_stack_traffic() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let _dir = handle_param_fixture(
        "reg-only",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: u8 = 0\n}\n\
         \n\
         fn inc(x: u8) -> u8 {\n  x + 1u8\n}\n\
         \n\
         fn main() {\n  state.x = inc(41u8)\n}\n",
    );
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-reg-only-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-reg-only/main.zl",
        ],
        None,
    );
    assert!(ok, "≤4 参数寄存器传参程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let pushes = words.iter().filter(|w| (**w & 0xFE0F) == 0x920F).count();
    let pops = words.iter().filter(|w| (**w & 0xFE0F) == 0x900F).count();
    assert_eq!(
        pushes, 0,
        "≤4 参数寄存器传参的既有产物不应出现栈传参 PUSH（保证既有产物逐字节不变）：{log}"
    );
    assert_eq!(
        pops, 0,
        "≤4 参数寄存器传参的既有产物不应出现栈传参 POP（保证既有产物逐字节不变）：{log}"
    );
}

// ───────────────────── task-129：混合宽度算术（u16 ∓ u8）零扩展回归 ─────────────────────

/// **task-129**：语言层要求**显式宽度转换**（HIR 对 `u16 - u8` 直接报 E3001 类型不匹配），
/// 所以用户写法是 `fn sub(a: u16, b: u8) -> u16 { a - b as u16 }` +
/// `state.x = sub(500u16, 7u8)`。真构建：HEX 里必须出现 **u8→u16 的零扩展 `LDI r25,0`**
/// 与多字节减法链里的 `SBC`（AVR 指令集 DS40002198：`SUB` p.124 / `SBC` p.121 /
/// `LDI` p.89 / `LDS` p.91；无符号宽化 = 零扩展）。
/// （cgen 内部 `eval_bin` 的混合宽度路径修复见 semantics 真跑；语言层当前不允许不写 `.as`
/// 的混合宽度算术，所以 e2e 用合法 `.as` 写法，`LDI r25,0` 来自 Cast 的零扩展。）
/// **真板未验证 ✗**。
#[test]
fn avr_mixed_width_u16_minus_u8_zero_extends_before_sub() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let _dir = handle_param_fixture(
        "mixed-width",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: u16 = 0\n}\n\
         \n\
         fn sub(a: u16, b: u8) -> u16 {\n  a - b as u16\n}\n\
         \n\
         fn main() {\n  state.x = sub(500u16, 7u8)\n}\n",
    );
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-mixed-width-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-mixed-width/main.zl",
        ],
        None,
    );
    assert!(ok, "混合宽度算术程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    // 零扩展：LDI r25,0 必须出现在 SBC 链之前
    let ldi25 = words.iter().position(|w| *w == isa::ldi(25, 0));
    let sbc = words.iter().position(
        |w| (*w & 0xFC00) == 0x0800, /* SBC 族 0000 10rd dddd rrrr */
    );
    let (Some(ldi25), Some(sbc)) = (ldi25, sbc) else {
        panic!("HEX 里应同时有 `LDI r25,0`（零扩展）与 `SBC`（多字节减法）：{log}");
    };
    assert!(
        ldi25 < sbc,
        "`LDI r25,0` 必须在 `SBC` 之前（否则高字节借位用残留值）：{log}"
    );
}

// ─────────────── task-134：`on <periph>.<event>` 必须 E8002 点名（不静默丢弃） ───────────────

/// **task-134**：`on btn.edge { … }` 在 AVR 后端**未实现** —— 必须 `E8002` 点名，
/// **不许静默丢弃**。修复前实测：带 `on` 与删掉它生成的 `app.hex` 逐字节相同
/// （sha256 `30331fae…`，128 B/64 条），`app.lst` 里没有任何事件痕迹。
///
/// 本测试两段：① 带 `on` ⇒ 构建失败且 stderr 含 `E8002` + `on btn.edge` + `未做`；
/// ② 同一程序删掉 `on` ⇒ 能构建（对照，证明失败来自事件处理器而不是别的）。
#[test]
fn avr_on_event_handler_is_named_not_silently_dropped() {
    let _g = BUILD_LOCK.lock().unwrap();
    let dir = handle_param_fixture(
        "on-event",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph btn: Gpio.InputPullUp on chip.pd2\n\
         \n\
         state S = {\n  x: u8 = 0\n}\n\
         \n\
         fn main() {\n  state.x = 0u8\n}\n",
    );
    let src = dir.join("main.zl");
    let build_one = || {
        build(
            &[
                "build",
                "--target",
                "zhul/avr",
                "target/zl-e2e/avr-handle-param-on-event/main.zl",
            ],
            None,
        )
    };

    // ① 带 `on btn.edge` ⇒ 必须失败 + 点名
    std::fs::write(
        &src,
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph btn: Gpio.InputPullUp on chip.pd2\n\
         \n\
         state S = {\n  x: u8 = 0\n}\n\
         \n\
         fn main() {\n  state.x = 0u8\n}\n\
         \n\
         on btn.edge {\n  state.x = 1u8\n}\n",
    )
    .expect("写带 on 的源文件");
    let (ok, log) = build_one();
    assert!(
        !ok,
        "带 `on btn.edge` 的程序必须被拒绝（修复前会静默通过并产出与不带 on 相同的 HEX）：\n{log}"
    );
    assert!(
        log.contains("E8002") && log.contains("on btn.edge") && log.contains("未做"),
        "诊断必须点名 E8002 + `on btn.edge` + 未做 ✗：\n{log}"
    );

    // ② 去掉 `on` ⇒ 同一程序能构建（对照）
    std::fs::write(
        &src,
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph btn: Gpio.InputPullUp on chip.pd2\n\
         \n\
         state S = {\n  x: u8 = 0\n}\n\
         \n\
         fn main() {\n  state.x = 0u8\n}\n",
    )
    .expect("写不带 on 的源文件");
    let (ok, log) = build_one();
    assert!(ok, "去掉 `on` 的同一程序应能构建（对照）：\n{log}");
}

// ───────────────────── task-138：AVR 第一个真 ISR（Gpio.Exti.edge，INT0/PD2）─────────────────────

/// **task-138**：`periph btn: Gpio.Exti on chip.pd2` + `on btn.edge { state.n = state.n +% 1u8 }`
/// 在 AVR 真机档上：HEX 里必须有 **INT0 向量（字 2 = 第二条 JMP，Table 11-1 p.49 No.2）**、
/// **EICRA←0x01**（任意逻辑变化，§12.2.1 p.54 / Table 12-2 p.54）、**EIFR←0x01**（写 1 清，
/// §12.2.3 p.55）、**EIMSK←0x01**（INT0 使能，§12.2.2 p.55）与 **RETI**（ISR 结束）。
/// 语义正确性（边沿真的进 ISR、state 真的递增）由 `zl-cgen-avr/tests/semantics.rs` 的
/// `semantics_exti_edge_int0_runs_real_isr` 在 `zl-avr-sim` 上真跑证明；**真板未验证 ✗**。
#[test]
fn avr_exti_edge_emits_int0_vector_init_and_reti() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let _dir = handle_param_fixture(
        "exti-edge",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  n: u8 = 0\n  tick: u8 = 0\n}\n\
         \n\
         periph btn: Gpio.Exti on chip.pd2\n\
         \n\
         on btn.edge {\n  state.n = state.n +% 1u8\n}\n\
         \n\
         fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n",
    );
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-exti-edge-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-exti-edge/main.zl",
        ],
        None,
    );
    assert!(ok, "`Gpio.Exti.edge` 程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    // 向量表：word0..1 = RESET JMP；word2..3 = INT0 向量 JMP（Table 11-1 p.49 No.2）
    assert_eq!(words[0], 0x940C, "word 0 应是复位 JMP：{log}");
    assert_eq!(
        words[2], 0x940C,
        "word 2 应是 INT0 向量 JMP（INT0 = 0 起算 1 ⇒ 字地址 2）：{log}"
    );
    assert_ne!(words[3], 0, "INT0 向量 JMP 目标必须非 0：{log}");
    // **task-146 产物不变**：只有 INT0 的程序不应出现 INT1 向量（word4 仍是复位代码，不是 JMP）
    assert_ne!(
        words[4], 0x940C,
        "只有 INT0 时不应生成 INT1 向量（产物与 task-140 一致）：{log}"
    );
    // **task-150 产物不变**：只有 INT0 时也不应出现 PCINT 向量（word6 仍是复位代码）
    assert_ne!(
        words[6], 0x940C,
        "只有 INT0 时不应生成 PCINT 向量（产物与 task-146 一致）：{log}"
    );
    // **task-154 产物不变**：没有 `interrupt` 时不应写 TIMSK0（Timer0 中断使能）
    let out_pair = |io: u8, val: u8| -> bool {
        words
            .windows(2)
            .any(|w| w[0] == isa::ldi(16, val) && w[1] == isa::out(io, 16))
    };
    assert!(
        !out_pair(0x26, 0x00),
        "只有 INT0 时不应初始化 Timer0（无 interrupt/every）：{log}"
    );
    assert!(
        !words
            .windows(2)
            .any(|w| w[0] == isa::sts(0x006E, 16).0 && w[1] == isa::sts(0x006E, 16).1),
        "只有 INT0 时不应写 TIMSK0（无 interrupt/every）：{log}"
    );
    // task-159：也不应写 TIMSK1/TIMSK2（Timer1/Timer2 中断使能）
    for (name, addr) in [("TIMSK1", 0x006Fu16), ("TIMSK2", 0x0070)] {
        assert!(
            !words
                .windows(2)
                .any(|w| w[0] == isa::sts(addr, 16).0 && w[1] == isa::sts(addr, 16).1),
            "只有 INT0 时不应写 {name}（无 interrupt）：{log}"
        );
    }
    // 初始化写序列（都在 SEI 之前）
    let sei = words.iter().position(|w| *w == isa::SEI).expect("应有 SEI");
    let pair =
        |a: u16, b: u16| -> Option<usize> { words.windows(2).position(|w| w[0] == a && w[1] == b) };
    let eicra = pair(isa::ldi(16, 0x01), isa::sts(0x0069, 16).0)
        .expect("应 `LDI r16,1` + `STS 0x0069,r16`（EICRA=任意逻辑变化）");
    let eifr =
        pair(isa::ldi(16, 0x01), isa::out(0x1C, 16)).expect("应 `OUT 0x1C,r16`（EIFR 写 1 清）");
    let eimsk =
        pair(isa::ldi(16, 0x01), isa::out(0x1D, 16)).expect("应 `OUT 0x1D,r16`（EIMSK.INT0=1）");
    for (name, at) in [("EICRA", eicra), ("EIFR", eifr), ("EIMSK", eimsk)] {
        assert!(at < sei, "{name} 初始化必须在 SEI 之前：{log}");
    }
    assert!(words.contains(&isa::RETI), "INT0 ISR 应以 RETI 结束：{log}");
}

// ───────────────── task-140：`Gpio.Exti(edge = 1|2|3)` → EICRA.ISC01:0 ─────────────────

/// **task-140**：spec 新增 `Gpio.Exti(edge: u32)`（1 上升 / 2 下降 / 3 任意，缺省 3）后，
/// AVR 真机档的 HEX 里 `EICRA`（数据地址 0x69，§12.2.1 p.54）必须按档写
/// `ISC01:0`：1→`11`(3)、2→`10`(2)、3→`01`(1)（Table 12-2 p.54）。**真板未验证 ✗**。
#[test]
fn avr_exti_edge_config_writes_eicra_isc() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    for (edge, isc) in [(1u32, 0x03u8), (2, 0x02), (3, 0x01)] {
        let tag = format!("exti-edge-{edge}");
        let src = format!(
            "import \"arduino/uno\" as board\n\
             import \"microchip/atmega328p\" as chip\n\
             \n\
             state S = {{\n  n: u8 = 0\n  tick: u8 = 0\n}}\n\
             \n\
             periph btn: Gpio.Exti(edge = {edge}) on chip.pd2\n\
             \n\
             on btn.edge {{\n  state.n = state.n +% 1u8\n}}\n\
             \n\
             fn main() {{\n  loop {{\n    state.tick = state.tick +% 1u8\n  }}\n}}\n"
        );
        let _dir = handle_param_fixture(&tag, &src);
        let out = root.join(format!(
            "target/zl-build/avr-debug-avr-handle-param-{tag}-main"
        ));
        let _ = std::fs::remove_dir_all(&out);
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "zhul/avr",
                &format!("target/zl-e2e/avr-handle-param-{tag}/main.zl"),
            ],
            None,
        );
        assert!(ok, "`Gpio.Exti(edge = {edge})` 程序应能编过：{log}");
        let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
        let bin = parse_hex(&hex);
        let words: Vec<u16> = bin
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        use zl_cgen_avr::isa;
        let op = isa::sts(0x0069, 16);
        let pos = words
            .windows(2)
            .position(|w| w[0] == op.0 && w[1] == op.1)
            .unwrap_or_else(|| panic!("edge={edge}：HEX 里应有 STS 0x0069（EICRA）：{log}"));
        assert!(pos > 0, "edge={edge}：STS 0x0069 前应有 LDI：{log}");
        assert_eq!(
            words[pos - 1],
            isa::ldi(16, isc),
            "edge={edge} 应写 EICRA.ISC01:0 = {isc:#04b}（Table 12-2 p.54）：{log}"
        );
    }
}

/// **task-140 失败用例**：`edge = 0`（低电平触发，电平语义与「每条边沿一次」不同）与
/// `edge = 4`（非法值）都必须**构建失败并点名**（不许静默按任意边沿编）。
#[test]
fn avr_exti_edge_invalid_values_fail_with_diagnostics() {
    let _g = BUILD_LOCK.lock().unwrap();
    for (edge, needle) in [(0u32, "低电平"), (4, "只支持 1")] {
        let tag = format!("exti-bad-edge-{edge}");
        let src = format!(
            "import \"arduino/uno\" as board\n\
             import \"microchip/atmega328p\" as chip\n\
             \n\
             state S = {{\n  n: u8 = 0\n  tick: u8 = 0\n}}\n\
             \n\
             periph btn: Gpio.Exti(edge = {edge}) on chip.pd2\n\
             \n\
             on btn.edge {{\n  state.n = state.n +% 1u8\n}}\n\
             \n\
             fn main() {{\n  loop {{\n    state.tick = state.tick +% 1u8\n  }}\n}}\n"
        );
        let _dir = handle_param_fixture(&tag, &src);
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "zhul/avr",
                &format!("target/zl-e2e/avr-handle-param-{tag}/main.zl"),
            ],
            None,
        );
        assert!(
            !ok,
            "`edge = {edge}` 应构建失败（不静默按任意边沿编）：{log}"
        );
        assert!(
            log.contains("E8002") && log.contains(needle),
            "`edge = {edge}` 的失败信息应含 E8002 且说明原因（{needle}）：{log}"
        );
    }
}

// ───────────────── task-146：INT1（PD3）与 INT0+INT1 双向量 ─────────────────

/// **task-146**：`periph b1: Gpio.Exti(edge = 3) on chip.pd3` + `on b1.edge` 真构建：
/// HEX 里必须有 **INT1 向量（字 4 = 第三条 JMP，Table 11-1 p.49 No.3）**、
/// `EICRA.ISC11:10 = 01`（INT1 的 nibble 在 bit3:2，§12.2.1 p.54）⇒ `LDI 0x04 + STS 0x69`、
/// `EIFR`/`EIMSK` 的 **bit1**（0b10，§12.2.2/§12.2.3 p.55）与 `RETI`。
/// **真板未验证 ✗**（语义正确性由 `semantics_exti_int1_*` 在 `zl-avr-sim` 真跑）。
#[test]
fn avr_exti_int1_emits_vector_word4_and_nibble() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               periph b1: Gpio.Exti(edge = 3) on chip.pd3\n\
               \n\
               on b1.edge {\n  state.n = state.n +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let _dir = handle_param_fixture("exti-int1", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-exti-int1-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-exti-int1/main.zl",
        ],
        None,
    );
    assert!(ok, "INT1 程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert_eq!(
        words[4], 0x940C,
        "word 4 应是 INT1 向量 JMP（Table 11-1 p.49 No.3）：{log}"
    );
    assert_ne!(words[5], 0, "INT1 向量 JMP 目标必须非 0：{log}");
    let pair =
        |a: u16, b: u16| -> Option<usize> { words.windows(2).position(|w| w[0] == a && w[1] == b) };
    assert!(
        pair(isa::ldi(16, 0x04), isa::sts(0x0069, 16).0).is_some(),
        "EICRA 应写 0x04（ISC11:10=01 在 bit3:2）：{log}"
    );
    assert!(
        pair(isa::ldi(16, 0x02), isa::out(0x1C, 16)).is_some(),
        "EIFR 应写 0b10（清 INTF1）：{log}"
    );
    assert!(
        pair(isa::ldi(16, 0x02), isa::out(0x1D, 16)).is_some(),
        "EIMSK 应写 0b10（使能 INT1）：{log}"
    );
    assert!(words.contains(&isa::RETI), "INT1 ISR 应以 RETI 结束：{log}");
}

/// **task-146**：INT0 + INT1 **两个处理器**真构建：HEX 同时有 word2（INT0）与 word4（INT1）
/// 两条向量 JMP；`EICRA` **一次写两 nibble**（INT0=11 上升 | INT1=10 下降 ⇒ `0b1011 = 0x0B`，
/// §12.2.1 p.54）；`EIFR`/`EIMSK` 两位（0b11）；两个 `RETI`。
#[test]
fn avr_exti_int0_int1_dual_vectors_and_nibbles() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n0: u8 = 0\n  n1: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               periph b0: Gpio.Exti(edge = 1) on chip.pd2\n\
               periph b1: Gpio.Exti(edge = 2) on chip.pd3\n\
               \n\
               on b0.edge {\n  state.n0 = state.n0 +% 1u8\n}\n\
               \n\
               on b1.edge {\n  state.n1 = state.n1 +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let _dir = handle_param_fixture("exti-dual", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-exti-dual-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-exti-dual/main.zl",
        ],
        None,
    );
    assert!(ok, "INT0+INT1 双处理器程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert_eq!(words[2], 0x940C, "word 2 应是 INT0 向量 JMP：{log}");
    assert_eq!(words[4], 0x940C, "word 4 应是 INT1 向量 JMP：{log}");
    assert_ne!(words[3], 0, "INT0 向量目标非 0：{log}");
    assert_ne!(words[5], 0, "INT1 向量目标非 0：{log}");
    let pair =
        |a: u16, b: u16| -> Option<usize> { words.windows(2).position(|w| w[0] == a && w[1] == b) };
    assert!(
        pair(isa::ldi(16, 0x0B), isa::sts(0x0069, 16).0).is_some(),
        "EICRA 应一次写两 nibble（INT0=11 | INT1=10<<2 ⇒ 0x0B）：{log}"
    );
    assert!(
        pair(isa::ldi(16, 0x03), isa::out(0x1C, 16)).is_some(),
        "EIFR 应写 0b11：{log}"
    );
    assert!(
        pair(isa::ldi(16, 0x03), isa::out(0x1D, 16)).is_some(),
        "EIMSK 应写 0b11：{log}"
    );
    assert_eq!(
        words.iter().filter(|w| **w == isa::RETI).count(),
        2,
        "两个处理器应各有一个 RETI：{log}"
    );
}

/// **`Adc.read_mv()` 在 AVR 上点名未实现**（task-144）：AVR 只做 `read()`（10 位原始码），
/// `read_mv` 需要板级 VCC 数值（数据手册 §23 只有 `REFS=AVCC` 参考档，芯片包 `[adc]`
/// 没有 `vcc_mv`）⇒ `E8002` 点名，不拿 3.3V/5V 猜。
#[test]
fn avr_adc_read_mv_is_named_not_guessed() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/avr-adc-mv-fixture");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/avr-adc-mv\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"Adc.read_mv 点名夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"arduino/uno\" = {{ path = \"{}\" }}\n\
             \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/arduino/uno").display(),
            root.join("packages/chip/microchip/atmega328p").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\n\
         periph adc: AnalogIn on chip.pc0\n\n\
         state S = {\n  mv: u16 = 0\n}\n\n\
         fn main() {\n  state.mv = adc.read_mv()\n}\n",
    )
    .expect("写夹具源文件");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-adc-mv-fixture/main.zl",
        ],
        None,
    );
    assert!(!ok, "AVR 上 read_mv 应当编译失败（点名）：{log}");
    assert!(log.contains("E8002"), "应报 E8002：{log}");
    assert!(
        log.contains("read_mv") && log.contains("VCC"),
        "点名应说清缺板级 VCC 事实：{log}"
    );
}

// ───────────────── task-150：PCINT0/1/2 引脚变化中断组 ─────────────────

/// **task-150**：`periph k: Gpio.Exti(edge = 3) on chip.pb0` + `on k.edge` 真构建：
/// HEX 里必须有 **PCINT0 向量（字 6 = 第四条 JMP，Table 11-1 p.49 No.4）**、
/// `PCMSK0` 写 0x01（选 PB0，§12.2.8 p.57）、`PCIFR` 写 0x01（写 1 清 PCIF0，
/// §12.2.5 p.56）、`PCICR` 写 0x01（使能 PCINT0 组，§12.2.4 p.56）与 `RETI`。
/// **真板未验证 ✗**（语义由 `semantics_exti_pcint0_*` 在 `zl-avr-sim` 真跑）。
#[test]
fn avr_exti_pcint0_pb0_emits_mask_enable_vector6_and_reti() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               periph k: Gpio.Exti(edge = 3) on chip.pb0\n\
               \n\
               on k.edge {\n  state.n = state.n +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let _dir = handle_param_fixture("exti-pcint0", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-exti-pcint0-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-exti-pcint0/main.zl",
        ],
        None,
    );
    assert!(ok, "PCINT0 程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert_eq!(
        words[6], 0x940C,
        "word 6 应是 PCINT0 向量 JMP（Table 11-1 p.49 No.4）：{log}"
    );
    assert_ne!(words[7], 0, "PCINT0 向量目标非 0：{log}");
    let pair = |a: u16, b: u16| -> bool { words.windows(2).any(|w| w[0] == a && w[1] == b) };
    let op = isa::sts(0x006B, 16);
    assert!(
        words
            .windows(2)
            .any(|w| w[0] == isa::ldi(16, 0x01) && w[1] == op.0)
            && pair(op.0, op.1),
        "PCMSK0 应写 0x01（选 PB0）：{log}"
    );
    assert!(
        pair(isa::ldi(16, 0x01), isa::out(0x1B, 16)),
        "PCIFR 应写 0x01（清 PCIF0）：{log}"
    );
    let op_cr = isa::sts(0x0068, 16);
    assert!(
        pair(isa::ldi(16, 0x01), op_cr.0) && pair(op_cr.0, op_cr.1),
        "PCICR 应写 0x01（使能 PCINT0 组）：{log}"
    );
    assert!(
        words.contains(&isa::RETI),
        "PCINT0 ISR 应以 RETI 结束：{log}"
    );
}

/// **task-150**：`Gpio.Exti` 绑 PD4（PCINT2 组 bit4）真构建：
/// PCINT2 向量字 10（No.6）、`PCMSK2` 写 0x10、`PCIFR`/`PCICR` 写 0x04、RETI。
#[test]
fn avr_exti_pcint2_pd4_emits_mask_enable_vector10_and_reti() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               periph k: Gpio.Exti(edge = 3) on chip.pd4\n\
               \n\
               on k.edge {\n  state.n = state.n +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let _dir = handle_param_fixture("exti-pcint2", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-exti-pcint2-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-exti-pcint2/main.zl",
        ],
        None,
    );
    assert!(ok, "PCINT2 程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert_eq!(
        words[10], 0x940C,
        "word 10 应是 PCINT2 向量 JMP（No.6）：{log}"
    );
    assert_ne!(words[11], 0, "PCINT2 向量目标非 0：{log}");
    let pair = |a: u16, b: u16| -> bool { words.windows(2).any(|w| w[0] == a && w[1] == b) };
    let op = isa::sts(0x006D, 16);
    assert!(
        pair(isa::ldi(16, 0x10), op.0) && pair(op.0, op.1),
        "PCMSK2 应写 0x10（bit4=PD4）：{log}"
    );
    assert!(
        pair(isa::ldi(16, 0x04), isa::out(0x1B, 16)),
        "PCIFR 应写 0x04（清 PCIF2）：{log}"
    );
    let op_cr = isa::sts(0x0068, 16);
    assert!(
        pair(isa::ldi(16, 0x04), op_cr.0) && pair(op_cr.0, op_cr.1),
        "PCICR 应写 0x04（使能 PCINT2 组）：{log}"
    );
    assert!(words.contains(&isa::RETI));
}

/// **task-150**：INT0（PD2）+ PCINT0（PB0）共存真构建：word2 与 word6 两条向量 JMP；
/// INT 侧 `EICRA/EIFR/EIMSK` 与 PCINT 侧 `PCMSK0/PCIFR/PCICR` 独立写；两个 RETI。
#[test]
fn avr_exti_int0_and_pcint0_coexist_dual_vectors() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n0: u8 = 0\n  n1: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               periph b0: Gpio.Exti(edge = 3) on chip.pd2\n\
               periph k: Gpio.Exti(edge = 3) on chip.pb0\n\
               \n\
               on b0.edge {\n  state.n0 = state.n0 +% 1u8\n}\n\
               \n\
               on k.edge {\n  state.n1 = state.n1 +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let _dir = handle_param_fixture("exti-int0-pcint0", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-exti-int0-pcint0-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-exti-int0-pcint0/main.zl",
        ],
        None,
    );
    assert!(ok, "INT0+PCINT0 程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert_eq!(words[2], 0x940C, "word2 应是 INT0 向量 JMP：{log}");
    assert_eq!(words[6], 0x940C, "word6 应是 PCINT0 向量 JMP：{log}");
    let pair = |a: u16, b: u16| -> bool { words.windows(2).any(|w| w[0] == a && w[1] == b) };
    let sts_pair = |addr: u16, val: u8| -> bool {
        (0..words.len().saturating_sub(2)).any(|i| {
            words[i] == isa::ldi(16, val)
                && words[i + 1] == isa::sts(addr, 16).0
                && words[i + 2] == isa::sts(addr, 16).1
        })
    };
    assert!(
        pair(isa::ldi(16, 0x01), isa::out(0x1C, 16)),
        "EIFR 应写 0x01：{log}"
    );
    assert!(
        pair(isa::ldi(16, 0x01), isa::out(0x1D, 16)),
        "EIMSK 应写 0x01：{log}"
    );
    assert!(sts_pair(0x0069, 0x01), "EICRA 应写 0x01：{log}");
    assert!(sts_pair(0x006B, 0x01), "PCMSK0 应写 0x01：{log}");
    assert!(
        pair(isa::ldi(16, 0x01), isa::out(0x1B, 16)),
        "PCIFR 应写 0x01：{log}"
    );
    assert!(sts_pair(0x0068, 0x01), "PCICR 应写 0x01：{log}");
    assert_eq!(
        words.iter().filter(|w| **w == isa::RETI).count(),
        2,
        "两个处理器各一个 RETI：{log}"
    );
}

// ───────────────── task-154：自定义 `interrupt TIMER0_OVF` ─────────────────

/// **task-154**：`interrupt TIMER0_OVF priority 0 { … }` 真构建：HEX 里必须有
/// **TIMER0_OVF 向量（字 32 = 第 17 条 JMP，Table 11-1 p.49 No.17）**、
/// Timer0 初始化（`TCCR0A=0`、`TCCR0B=0x05` clk/1024、`TCNT0=0`、`TIMSK0=0x01`）与 `RETI`。
/// **真板未验证 ✗**（语义由 `semantics_custom_irq_timer0_ovf_runs_real_isr` 真跑）。
#[test]
fn avr_custom_irq_timer0_ovf_emits_vector_timer_init_and_reti() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               interrupt TIMER0_OVF priority 0 {\n  state.n = state.n +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let _dir = handle_param_fixture("irq-timer0-ovf", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-irq-timer0-ovf-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-irq-timer0-ovf/main.zl",
        ],
        None,
    );
    assert!(ok, "自定义 TIMER0_OVF ISR 程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert_eq!(
        words[32], 0x940C,
        "word 32 应是 TIMER0_OVF 向量 JMP（Table 11-1 p.49 No.17）：{log}"
    );
    assert_ne!(words[33], 0, "TIMER0_OVF 向量目标非 0：{log}");
    let out_pair = |io: u8, val: u8| -> bool {
        words
            .windows(2)
            .any(|w| w[0] == isa::ldi(16, val) && w[1] == isa::out(io, 16))
    };
    assert!(out_pair(0x24, 0x00), "TCCR0A 应写 0（Normal）：{log}");
    assert!(out_pair(0x25, 0x05), "TCCR0B 应写 0x05（clk/1024）：{log}");
    assert!(
        out_pair(0x26, 0x00),
        "TCNT0 应写 0（满 256 tick 溢出）：{log}"
    );
    let sts_pair = |addr: u16, val: u8| -> bool {
        (0..words.len().saturating_sub(2)).any(|i| {
            words[i] == isa::ldi(16, val)
                && words[i + 1] == isa::sts(addr, 16).0
                && words[i + 2] == isa::sts(addr, 16).1
        })
    };
    assert!(sts_pair(0x006E, 0x01), "TIMSK0 应写 TOIE0=1：{log}");
    assert!(
        words.contains(&isa::RETI),
        "自定义 ISR 应以 RETI 结束：{log}"
    );
}

/// **task-154 失败用例**：`every` 与 `interrupt TIMER0_OVF` 同向量、未登记向量名
/// ⇒ 构建失败并 `E8002` 点名（不假装能触发）。
#[test]
fn avr_custom_irq_conflicts_and_unknown_vectors_fail() {
    let _g = BUILD_LOCK.lock().unwrap();
    // ① every 占用 TIMER0_OVF 向量
    let src_every = "import \"arduino/uno\" as board\n\
                     import \"microchip/atmega328p\" as chip\n\
                     \n\
                     state S = {\n  n: u8 = 0\n}\n\
                     \n\
                     interrupt TIMER0_OVF priority 0 {\n  state.n = state.n +% 1u8\n}\n\
                     \n\
                     every 10ms {\n}\n\
                     \n\
                     fn main() {\n  loop { }\n}\n";
    let _dir = handle_param_fixture("irq-conflict-every", src_every);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-irq-conflict-every/main.zl",
        ],
        None,
    );
    assert!(!ok, "every 与 interrupt 同向量应构建失败：{log}");
    assert!(
        log.contains("E8002") && log.contains("every"),
        "失败信息应含 E8002 并指出与 every 冲突：{log}"
    );
    // ② 未登记向量名
    let src_unknown = "import \"arduino/uno\" as board\n\
                       import \"microchip/atmega328p\" as chip\n\
                       \n\
                       interrupt NOT_A_VECTOR priority 0 {\n}\n\
                       \n\
                       fn main() {\n  loop { }\n}\n";
    let _dir = handle_param_fixture("irq-unknown", src_unknown);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-irq-unknown/main.zl",
        ],
        None,
    );
    assert!(!ok, "未登记向量名应构建失败：{log}");
    assert!(
        log.contains("E8002") && log.contains("没有这个中断向量"),
        "失败信息应含 E8002 且说明向量未登记：{log}"
    );
}

// ───────────────── task-159：自定义 `interrupt TIMER1_OVF / TIMER2_OVF` ─────────────────

/// **task-159**：`interrupt TIMER1_OVF priority 0 { … }` 真构建：HEX 里有 **TIMER1_OVF 向量
/// （字 26 = 第 14 条 JMP，Table 11-1 p.49 No.14）**、Timer1 初始化（`TCCR1A=0`、
/// `TCCR1B=0x05` clk/1024、`TCNT1H=0`、`TCNT1L=0`、`TIMSK1=0x01`，§15.11 p.108-112）
/// 与 `RETI`。**真板未验证 ✗**（语义由 `semantics_custom_irq_timer1_ovf_runs_real_isr` 真跑）。
#[test]
fn avr_custom_irq_timer1_ovf_emits_vector_init_and_reti() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               interrupt TIMER1_OVF priority 0 {\n  state.n = state.n +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let _dir = handle_param_fixture("irq-timer1-ovf", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-irq-timer1-ovf-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-irq-timer1-ovf/main.zl",
        ],
        None,
    );
    assert!(ok, "自定义 TIMER1_OVF ISR 程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert_eq!(
        words[26], 0x940C,
        "word 26 应是 TIMER1_OVF 向量 JMP（No.14）：{log}"
    );
    assert_ne!(words[27], 0, "TIMER1_OVF 向量目标非 0：{log}");
    let sts_pair = |addr: u16, val: u8| -> bool {
        (0..words.len().saturating_sub(2)).any(|i| {
            words[i] == isa::ldi(16, val)
                && words[i + 1] == isa::sts(addr, 16).0
                && words[i + 2] == isa::sts(addr, 16).1
        })
    };
    assert!(sts_pair(0x0080, 0x00), "TCCR1A 应写 0（Normal）：{log}");
    assert!(
        sts_pair(0x0081, 0x05),
        "TCCR1B 应写 0x05（clk/1024）：{log}"
    );
    assert!(sts_pair(0x0085, 0x00), "TCNT1H 应写 0：{log}");
    assert!(sts_pair(0x0084, 0x00), "TCNT1L 应写 0：{log}");
    assert!(sts_pair(0x006F, 0x01), "TIMSK1 应写 TOIE1=1：{log}");
    assert!(
        words.contains(&isa::RETI),
        "TIMER1_OVF ISR 应以 RETI 结束：{log}"
    );
}

/// **task-159**：`interrupt TIMER2_OVF priority 0` 真构建：向量字 18（No.10）、
/// Timer2 初始化（`TCCR2A=0`、`TCCR2B=0x05` clk/1024、`TCNT2=0`、`TIMSK2=0x01`，§17.11 p.127-132）。
#[test]
fn avr_custom_irq_timer2_ovf_emits_vector_init_and_reti() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               interrupt TIMER2_OVF priority 0 {\n  state.n = state.n +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let _dir = handle_param_fixture("irq-timer2-ovf", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-irq-timer2-ovf-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-irq-timer2-ovf/main.zl",
        ],
        None,
    );
    assert!(ok, "自定义 TIMER2_OVF ISR 程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert_eq!(
        words[18], 0x940C,
        "word 18 应是 TIMER2_OVF 向量 JMP（No.10）：{log}"
    );
    assert_ne!(words[19], 0, "TIMER2_OVF 向量目标非 0：{log}");
    let sts_pair = |addr: u16, val: u8| -> bool {
        (0..words.len().saturating_sub(2)).any(|i| {
            words[i] == isa::ldi(16, val)
                && words[i + 1] == isa::sts(addr, 16).0
                && words[i + 2] == isa::sts(addr, 16).1
        })
    };
    assert!(sts_pair(0x00B0, 0x00), "TCCR2A 应写 0（Normal）：{log}");
    assert!(
        sts_pair(0x00B1, 0x05),
        "TCCR2B 应写 0x05（clk/1024）：{log}"
    );
    assert!(sts_pair(0x00B2, 0x00), "TCNT2 应写 0：{log}");
    assert!(sts_pair(0x0070, 0x01), "TIMSK2 应写 TOIE2=1：{log}");
    assert!(words.contains(&isa::RETI));
}

/// **task-159**：三颗定时器 OVF 自定义 ISR **共存**真构建：三条向量（18/26/32）JMP、
/// 三套初始化（TIMSK0/1/2 都使能）、三个 `RETI`；`every` 不参与。
#[test]
fn avr_custom_irq_three_timers_coexist() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n2: u8 = 0\n  n1: u8 = 0\n  n0: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               interrupt TIMER2_OVF priority 0 {\n  state.n2 = state.n2 +% 1u8\n}\n\
               interrupt TIMER1_OVF priority 1 {\n  state.n1 = state.n1 +% 1u8\n}\n\
               interrupt TIMER0_OVF priority 2 {\n  state.n0 = state.n0 +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let _dir = handle_param_fixture("irq-three-timers", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-irq-three-timers-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-irq-three-timers/main.zl",
        ],
        None,
    );
    assert!(ok, "三颗定时器 OVF 共存程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert_eq!(words[18], 0x940C, "TIMER2_OVF 向量 JMP（字 18）：{log}");
    assert_eq!(words[26], 0x940C, "TIMER1_OVF 向量 JMP（字 26）：{log}");
    assert_eq!(words[32], 0x940C, "TIMER0_OVF 向量 JMP（字 32）：{log}");
    let sts_pair = |addr: u16, val: u8| -> bool {
        (0..words.len().saturating_sub(2)).any(|i| {
            words[i] == isa::ldi(16, val)
                && words[i + 1] == isa::sts(addr, 16).0
                && words[i + 2] == isa::sts(addr, 16).1
        })
    };
    assert!(sts_pair(0x006E, 0x01), "TIMSK0 应使能：{log}");
    assert!(sts_pair(0x006F, 0x01), "TIMSK1 应使能：{log}");
    assert!(sts_pair(0x0070, 0x01), "TIMSK2 应使能：{log}");
    assert_eq!(
        words.iter().filter(|w| **w == isa::RETI).count(),
        3,
        "三个自定义 ISR 应各有一个 RETI：{log}"
    );
}

/// **task-159 失败用例**：比较匹配向量（需要 OCR/TOP 配置，未做）与非定时器向量
/// ⇒ 构建失败并 `E8002` 点名（不假装能触发）。
#[test]
fn avr_custom_irq_comp_and_other_vectors_fail() {
    let _g = BUILD_LOCK.lock().unwrap();
    for (tag, name, needle) in [
        ("irq-comp", "TIMER1_COMPA", "比较匹配"),
        ("irq-usart", "USART_RX", "本任务只支持"),
    ] {
        let src = format!(
            "import \"arduino/uno\" as board\n\
             import \"microchip/atmega328p\" as chip\n\
             \n\
             state S = {{\n  n: u8 = 0\n}}\n\
             \n\
             interrupt {name} priority 0 {{\n  state.n = state.n +% 1u8\n}}\n\
             \n\
             fn main() {{\n  loop {{ }}\n}}\n"
        );
        let _dir = handle_param_fixture(tag, &src);
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "zhul/avr",
                &format!("target/zl-e2e/avr-handle-param-{tag}/main.zl"),
            ],
            None,
        );
        assert!(!ok, "`interrupt {name}` 应构建失败：{log}");
        assert!(
            log.contains("E8002") && log.contains(needle),
            "`interrupt {name}` 的失败信息应含 E8002 且说明原因（{needle}）：{log}"
        );
    }
}

// ───────────────── task-163：u32 值形参 + 返回 u32（AVR273 §2.1） ─────────────────

/// **task-163**：`fn add32(a: u32, b: u32) -> u32` 真构建：HEX 里必须有 u32 返回的
/// 寄存器搬运（`MOV r22,r26` / `MOV r23,r27`）与调用点归一化（`MOV r26,r22` / `MOV r27,r23`），
/// 以及 u32 形参序言的 4 字节 STS 序列（r24,r25,r22,r23）。
/// **真板未验证 ✗**（语义由 `semantics_u32_add32_returns_u32` 在 `zl-avr-sim` 真跑）。
#[test]
fn avr_u32_params_and_return_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u32 = 0\n}\n\
               \n\
               fn add32(a: u32, b: u32) -> u32 {\n  a + b\n}\n\
               \n\
               fn mix(a: u32, b: u8) -> u32 {\n  a + b as u32\n}\n\
               \n\
               fn sum3(a: u32, b: u32, c: u32) -> u32 {\n  a + b + c\n}\n\
               \n\
               fn main() {\n  state.x = add32(100000u32, 250000u32)\n}\n";
    let _dir = handle_param_fixture("u32-params", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-u32-params-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-u32-params/main.zl",
        ],
        None,
    );
    assert!(ok, "u32 形参/返回值程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    // u32 返回：ACC 高两字节 r26/r27 → ABI 返回寄存器 r22/r23
    assert!(
        words.contains(&isa::mov(22, 26)),
        "返回 u32 应 `MOV r22,r26`：{log}"
    );
    assert!(
        words.contains(&isa::mov(23, 27)),
        "返回 u32 应 `MOV r23,r27`：{log}"
    );
    // 调用点归一化：r22/r23 → ACC 高两字节 r26/r27
    assert!(
        words.contains(&isa::mov(26, 22)),
        "调用点应 `MOV r26,r22`：{log}"
    );
    assert!(
        words.contains(&isa::mov(27, 23)),
        "调用点应 `MOV r27,r23`：{log}"
    );
    // u32 形参序言：4 条 STS（r24,r25,r22,r23 低→高写进 SRAM 形参槽）
    let mut prologue_ok = false;
    'outer: for base in 0x0100u16..0x0200 {
        let pats = [
            isa::sts(base, 24),
            isa::sts(base + 1, 25),
            isa::sts(base + 2, 22),
            isa::sts(base + 3, 23),
        ];
        for start in 0..words.len().saturating_sub(8) {
            if pats
                .iter()
                .enumerate()
                .all(|(k, (a, b))| words[start + 2 * k] == *a && words[start + 2 * k + 1] == *b)
            {
                prologue_ok = true;
                break 'outer;
            }
        }
    }
    assert!(prologue_ok, "u32 形参序言应有 4 字节 STS 序列：{log}");
}

// ───────────────── task-167：f32 值形参 + 返回 f32（AVR273 §2.1） ─────────────────

/// **task-167**：`fn pick(x: f32) -> f32 { x }` / `pick3(a,b,c: f32)`（第三个走 4 字节栈）
/// 在 AVR 真机档**真构建**（原生后端路径；无 C 后端那条 E9312 浮点门）：
/// HEX 里必须有 f32 返回搬运 `MOV r22,r26`/`MOV r23,r27`、调用点归一化
/// `MOV r26,r22`/`MOV r27,r23`、f32 形参序言 4 字节 `STS` 序列，以及 f32 初值 1.5 的
/// IEEE-754 binary32 小端初始化字节（0x00,0x00,0xC0,0x3F）。**真板未验证 ✗**。
#[test]
fn avr_f32_params_and_return_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: f32 = 1.5\n  b: f32 = 0.0\n}\n\
               \n\
               fn pick(x: f32) -> f32 {\n  x\n}\n\
               \n\
               fn pick3(a: f32, b: f32, c: f32) -> f32 {\n  c\n}\n\
               \n\
               fn main() {\n  state.b = pick(state.a)\n}\n";
    let _dir = handle_param_fixture("f32-params", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-f32-params-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-f32-params/main.zl",
        ],
        None,
    );
    assert!(ok, "f32 值形参/返回值程序应能编过（AVR 原生后端）：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert!(
        words.contains(&isa::mov(22, 26)),
        "返回 f32 应 `MOV r22,r26`：{log}"
    );
    assert!(
        words.contains(&isa::mov(23, 27)),
        "返回 f32 应 `MOV r23,r27`：{log}"
    );
    assert!(
        words.contains(&isa::mov(26, 22)),
        "调用点应 `MOV r26,r22`：{log}"
    );
    assert!(
        words.contains(&isa::mov(27, 23)),
        "调用点应 `MOV r27,r23`：{log}"
    );
    let mut prologue_ok = false;
    'outer: for base in 0x0100u16..0x0200 {
        let pats = [
            isa::sts(base, 24),
            isa::sts(base + 1, 25),
            isa::sts(base + 2, 22),
            isa::sts(base + 3, 23),
        ];
        for start in 0..words.len().saturating_sub(8) {
            if pats
                .iter()
                .enumerate()
                .all(|(k, (a, b))| words[start + 2 * k] == *a && words[start + 2 * k + 1] == *b)
            {
                prologue_ok = true;
                break 'outer;
            }
        }
    }
    assert!(prologue_ok, "f32 形参序言应有 4 字节 STS 序列：{log}");
    let le = 1.5f32.to_bits().to_le_bytes();
    assert!(
        words.contains(&isa::ldi(16, le[0]))
            && words.contains(&isa::ldi(16, le[1]))
            && words.contains(&isa::ldi(16, le[2]))
            && words.contains(&isa::ldi(16, le[3])),
        "f32 初值应按 IEEE-754 小端逐字节初始化：{log}"
    );
}

// ───────────────── task-171：u64 值形参 + 返回 u64（AVR273 §2.1 四对寄存器） ─────────────────

/// **task-171**：`fn add64(a:u64,b:u64)->u64 { a+b }`（第二个 u64 放不下四对寄存器 ⇒
/// 走栈 8 字节）真构建：HEX 里必须有 u64 的 8 个寄存器装载（`LDS r24/r25/r22/r23/
/// r20/r21/r18/r19`）、被调方 8 字节 `STS` 序言、栈参数的 8 条 `PUSH`/8 条 `POP`，
/// 以及跨字节的 `ADD/ADC` 进位链。AVR273 §2.1 "even number of registers" + Table 2-1
/// b0..b7；**真板未验证 ✗**。
#[test]
fn avr_u64_params_and_return_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u64 = 0\n}\n\
               \n\
               fn add64(a: u64, b: u64) -> u64 {\n  a + b\n}\n\
               \n\
               fn pass64(a: u64) -> u64 {\n  a\n}\n\
               \n\
               fn main() {\n  state.x = add64(4294967297u64, 8589934594u64)\n}\n";
    let _dir = handle_param_fixture("u64-params", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-u64-params-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-u64-params/main.zl",
        ],
        None,
    );
    assert!(ok, "u64 形参/返回值程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    // 调用点 8 个寄存器装载
    for reg in [24u8, 25, 22, 23, 20, 21, 18, 19] {
        assert!(
            words.iter().any(|w| *w == isa::lds(reg, 0x0100).0),
            "u64 调用点应 `LDS r{reg},…` 装 8 个寄存器：{log}"
        );
    }
    // 序言 8 条 STS（b0..b7）
    let mut prologue_ok = false;
    'outer: for base in 0x0100u16..0x0200 {
        let regs = [24u8, 25, 22, 23, 20, 21, 18, 19];
        let pats: Vec<(u16, u16)> = regs
            .iter()
            .enumerate()
            .map(|(k, r)| isa::sts(base + k as u16, *r))
            .collect();
        for start in 0..words.len().saturating_sub(16) {
            if pats
                .iter()
                .enumerate()
                .all(|(k, (a, b))| words[start + 2 * k] == *a && words[start + 2 * k + 1] == *b)
            {
                prologue_ok = true;
                break 'outer;
            }
        }
    }
    assert!(prologue_ok, "u64 形参序言应有 8 字节 STS 序列：{log}");
    // 栈参数：8 条 PUSH、8 条 POP
    assert!(
        words.iter().filter(|w| **w == isa::push(16)).count() >= 8,
        "第二个 u64 参数应压 8 字节栈：{log}"
    );
    let pops = words.iter().filter(|w| **w & 0xFE0F == 0x900F).count();
    assert!(pops >= 8, "被调方应 POP 8 字节栈参数（实际 {pops}）：{log}");
    // 跨字节进位链：至少 4 条 ADC（ADD 只有每 n 低字节一条）
    let adcs = words.iter().filter(|w| **w & 0xFC00 == 0x1C00).count();
    assert!(adcs >= 4, "u64 加法应有跨字节 ADC 链（实际 {adcs}）：{log}");
}

/// **失败用例（task-171）**：u64 的乘/除/移位/比较仍 `E8002` 点名（只支持值传递/存储
/// 与 `+ - & | ^`）。
#[test]
fn avr_u64_mul_and_div_build() {
    // **u64 乘法（task-219g）与除法（task-219i）都已实现** ⇒ 两者都真构建成功。
    let _g = BUILD_LOCK.lock().unwrap();
    let _dir = handle_param_fixture(
        "u64-mul",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: u64 = 0\n}\n\
         \n\
         fn mul64(a: u64, b: u64) -> u64 {\n  a * b\n}\n\
         \n\
         fn main() {\n  state.x = mul64(3u64, 4u64)\n}\n",
    );
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-u64-mul/main.zl",
        ],
        None,
    );
    assert!(ok, "u64 乘法应能构建（64 轮移位加）：{log}");
    assert!(!log.contains("E8002"), "u64 乘法不该再 E8002：{log}");
    // u64 除法仍点名
    let _dir2 = handle_param_fixture(
        "u64-div",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: u64 = 0\n}\n\
         \n\
         fn dv(a: u64, b: u64) -> u64 {\n  a / b\n}\n\
         \n\
         fn main() {\n  state.x = dv(12u64, 3u64)\n}\n",
    );
    let (ok2, log2) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-u64-div/main.zl",
        ],
        None,
    );
    assert!(ok2, "u64 除法应能构建（64 轮恢复余数长除）：{log2}");
    assert!(!log2.contains("E8002"), "u64 除法不该再 E8002：{log2}");
}

// ───────────────── task-175：记录值形参 + 返回记录（AVR273 §2.1 未规定聚合 ⇒ 内部约定） ─────────────────

/// **task-175**：记录 `P{a:u8,b:u16}` 值形参 `sum(p)` 与返回记录 `mk(a,b)->P` 真构建。
/// AVR273 §2.1 原文**没有**结构体/联合/数组参数的规定（实抽：只有 r25→r18、偶数寄存器、
/// 超出走栈、返回值 r25→r18）⇒ 本后端内部约定：记录值 = SRAM 地址（记录形参传调用方拷贝的
/// 地址、记录返回值用隐藏返回缓冲指针）。HEX 里应有 `LDI` 地址对、`ST Z+`（返回拷贝）、
/// `LD Z+`（字段读）。**真板未验证 ✗**。
#[test]
fn avr_record_param_and_return_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: u8, b: u16 }\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn sum(p: P) -> u16 {\n  p.a as u16 + p.b\n}\n\
               \n\
               fn mk(a: u8, b: u16) -> P {\n  P(a = a, b = b)\n}\n\
               \n\
               fn main() {\n  state.x = sum(P(a = 1, b = 0x0203)) + mk(7, 0x1234).b\n  loop { }\n}\n";
    let _dir = handle_param_fixture("record-params", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-record-params-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-record-params/main.zl",
        ],
        None,
    );
    assert!(ok, "记录值形参/返回值程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 字段读：LD Z+（0x9001 编码族）
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9001),
        "记录字段读应有 `LD Z+`：{log}"
    );
    // 返回记录：ST Z+（0x9201 编码族）
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9201),
        "返回记录应有 `ST Z+` 拷贝：{log}"
    );
    // 记录实参/返回缓冲地址：LDI 到 r24/r25（16 位地址对）
    let is_ldi = |w: u16, r: u8| (w & 0xF000) == 0xE000 && (((w >> 4) & 0x0F) + 16) == u16::from(r);
    assert!(
        (0..words.len().saturating_sub(1))
            .any(|i| is_ldi(words[i], 24) && is_ldi(words[i + 1], 25)),
        "记录地址应装 r24:r25：{log}"
    );
}

/// **失败用例（task-175）**：记录超过 32 字节 ⇒ `E8002` 点名"大记录未做"（不静默）。
#[test]
fn avr_large_record_param_rejected() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _dir = handle_param_fixture(
        "record-big",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         type Big = { a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32, i: u32, j: u32 }\n\
         \n\
         state S = {\n  x: u8 = 0\n}\n\
         \n\
         fn take(b: Big) -> u8 {\n  0\n}\n\
         \n\
         fn main() {\n  loop { }\n}\n",
    );
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-record-big/main.zl",
        ],
        None,
    );
    assert!(!ok, "40 字节记录形参应构建失败：{log}");
    assert!(
        log.contains("E8002") && log.contains("最大"),
        "失败信息应含 E8002 且点名记录大小上限：{log}"
    );
}

// ───────────────── task-179：定长数组形参（u8[N]） ─────────────────

/// **task-179**：`fn sum(xs: u8[3])` + 运行期下标 `fn at(xs, i)` 真构建（AVR273 §2.1 未规定
/// 聚合 ⇒ 内部约定：数组值 = SRAM 地址，形参按值拷贝 + 传地址，被调方按下标 `LD Z`）。
/// HEX 里应有 `LD Z`（0x8000 族）、`LDI r24/r25` 地址对、`CPI` 越界检查与 `ADD ZL,idx`。
/// **真板未验证 ✗**。
#[test]
fn avr_array_param_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n  a: u8[3] = [1, 2, 3]\n}\n\
               \n\
               fn sum(xs: u8[3]) -> u16 {\n  xs[0] as u16 + xs[1] as u16 + xs[2] as u16\n}\n\
               \n\
               fn at(xs: u8[3], i: u8) -> u8 {\n  xs[i]\n}\n\
               \n\
               fn main() {\n  state.x = sum(state.a) + at([10, 20, 30], 1) as u16\n  loop { }\n}\n";
    let _dir = handle_param_fixture("array-params", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-array-params-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-array-params/main.zl",
        ],
        None,
    );
    assert!(ok, "数组形参程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    assert!(
        words.contains(&isa::ld_z(24)),
        "元素读取应有 `LD r24,Z`（0x8000 族）：{log}"
    );
    let is_ldi = |w: u16, r: u8| (w & 0xF000) == 0xE000 && (((w >> 4) & 0x0F) + 16) == u16::from(r);
    assert!(
        (0..words.len().saturating_sub(1))
            .any(|i| is_ldi(words[i], 24) && is_ldi(words[i + 1], 25)),
        "数组地址应装 r24:r25：{log}"
    );
    // 运行期下标越界检查 + ZL += idx
    assert!(
        words.iter().any(|w| *w & 0xF000 == 0x3000), // CPI 编码族
        "运行期下标应有 CPI 越界检查：{log}"
    );
    assert!(
        words.contains(&isa::add(30, 24)),
        "地址计算应有 `ADD ZL,idx`：{log}"
    );
}

/// **失败用例（task-179）**：>32 字节数组形参 ⇒ `E8002` 点名"最大"（大数组未做）。
#[test]
fn avr_large_array_param_rejected() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _dir = handle_param_fixture(
        "array-big",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: u8 = 0\n}\n\
         \n\
         fn take(xs: u8[40]) -> u8 {\n  0\n}\n\
         \n\
         fn main() {\n  loop { }\n}\n",
    );
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-array-big/main.zl",
        ],
        None,
    );
    assert!(!ok, "40 字节数组形参应构建失败：{log}");
    assert!(
        log.contains("E8002") && log.contains("最大"),
        "失败信息应含 E8002 且点名数组上限：{log}"
    );
}

// ───────────────── task-183：数组元素写 `xs[i] = v`（Target::Index） ─────────────────

/// **task-183**：数组元素写真构建（state 数组 `state.a[1]=5`、局部数组 `ys[0]=7`、
/// 运行期下标 `ys[i]=42`）：HEX 里应有 `ST Z`（0x8200 族）、`CPI` 越界检查、`ADD ZL,idx`。
/// **真板未验证 ✗**。
#[test]
fn avr_array_element_write_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n  a: u8[3] = [1, 2, 3]\n}\n\
               \n\
               fn main() {\n  state.a[1] = 5\n  let ys: u8[3] = [0, 0, 0]\n  ys[0] = 7\n  let i: u8 = 2\n  ys[i] = 42\n  state.x = state.a[1] as u16 + ys[0] as u16 + ys[i] as u16\n  loop { }\n}\n";
    let _dir = handle_param_fixture("array-write", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-array-write-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-array-write/main.zl",
        ],
        None,
    );
    assert!(ok, "数组元素写程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // ST Z / ST Z+（0x8200/0x9201 族）
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x8200),
        "数组元素写应有 `ST Z`：{log}"
    );
    // CPI 越界检查（0x3000 族）
    assert!(
        words.iter().any(|w| *w & 0xF000 == 0x3000),
        "运行期下标写应有 `CPI` 越界检查：{log}"
    );
    // ADD ZL,idx
    assert!(
        words.contains(&zl_cgen_avr::isa::add(30, 24)),
        "地址计算应有 `ADD ZL,idx`：{log}"
    );
}

/// **边界（前端策略，非后端能力）**：HIR 把**数组形参**视为只读（"数组形参是只读的：能读、
/// 不能写；要写请等受限 `inout`"）⇒ 任务描述里的 `fn fill(xs: u8[3]) { xs[i] = … }` 在
/// 前端就被拒绝。后端对"数组形参写"的 `Target::Index` 路径已实现（crate 单测按 MIR 构造
/// 覆盖），但**源码级不可达**；要开放需要语言层 `inout`/可变数组参数（写域外，未做 ✗）。
#[test]
fn avr_array_param_write_rejected_by_hir_readonly() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _dir = handle_param_fixture(
        "array-param-write",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: u8 = 0\n}\n\
         \n\
         fn fill(xs: u8[3]) {\n  xs[0] = 7\n}\n\
         \n\
         fn main() {\n  loop { }\n}\n",
    );
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-array-param-write/main.zl",
        ],
        None,
    );
    assert!(!ok, "写数组形参应被 HIR 拒绝（只读）：{log}");
    assert!(
        log.contains("只读") || log.contains("数组形参"),
        "诊断应说清数组形参只读：{log}"
    );
}

// ───────────────── task-186/189：定长数组返回（隐藏缓冲指针） ─────────────────

/// **task-189**：MIR/HIR 开放数组返回后，**spec 源码** `fn make() -> u8[3] { [7,8,9] }`
/// 在 AVR 真机档构建成功：HEX 里应有返回缓冲地址对（`LDI r24/r25`）、逐字节拷贝
/// （`LD Z+`/`ST Z+`）。**真板未验证 ✗**（语义由 `zl-avr-sim` 真跑覆盖）。
#[test]
fn avr_array_return_spec_source_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn make() -> u8[3] {\n  [7, 8, 9]\n}\n\
               \n\
               fn sum(xs: u8[3]) -> u16 {\n  xs[0] as u16 + xs[1] as u16 + xs[2] as u16\n}\n\
               \n\
               fn main() {\n  let xs: u8[3] = make()\n  state.x = sum(xs)\n  loop { }\n}\n";
    let _dir = handle_param_fixture("array-return-spec", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-array-return-spec-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-array-return-spec/main.zl",
        ],
        None,
    );
    assert!(
        ok,
        "spec 源码数组返回程序应能编过（task-189 起 MIR 放行）：{log}"
    );
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let is_ldi = |w: u16, r: u8| (w & 0xF000) == 0xE000 && (((w >> 4) & 0x0F) + 16) == u16::from(r);
    assert!(
        (0..words.len().saturating_sub(1))
            .any(|i| is_ldi(words[i], 24) && is_ldi(words[i + 1], 25)),
        "数组返回缓冲地址应装 r24:r25：{log}"
    );
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9001),
        "返回数组拷贝应有 `LD Z+`：{log}"
    );
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9201),
        "返回数组拷贝应有 `ST Z+`：{log}"
    );
}

// ───────────────── task-192：语言层可变数组形参 `inout xs: u8[N]` ─────────────────

/// **task-192**：`fn fill(inout xs: u8[3]) { xs[0]=7… }` 在 AVR 真机档构建成功。
/// 语义 = **可写引用/直传调用方地址**（AVR273 §2.1 未规定聚合 ⇒ 内部约定；spec/type-system.md
/// §6 `inout T` 已定义）：HEX 里应有 `ST Z`（写穿指针）、callee 从指针槽 `LDS` 装地址；
/// **没有**按值拷贝到外部缓冲的那段调用方拷贝（非 inout 数组才有）。
/// **真板未验证 ✗**（语义由 `zl-avr-sim` 真跑覆盖）。
#[test]
fn avr_inout_array_writeback_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn fill(inout xs: u8[3]) {\n  xs[0] = 7\n  xs[1] = 8\n  xs[2] = 9\n}\n\
               \n\
               fn main() {\n  let ys: u8[3] = [0, 0, 0]\n  fill(inout ys)\n  state.x = ys[0] as u16 + ys[1] as u16 + ys[2] as u16\n  loop { }\n}\n";
    let _dir = handle_param_fixture("inout-array", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-inout-array-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-inout-array/main.zl",
        ],
        None,
    );
    assert!(ok, "inout 数组形参程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 写穿指针：ST Z
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x8200),
        "inout 写回应有 `ST Z`（写调用方存储）：{log}"
    );
    // callee 从指针槽取地址：LDS（0x9000 族）
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9000),
        "inout 数组应从指针槽 `LDS` 取调用方地址：{log}"
    );
}

/// **失败用例（task-192）**：`inout` 字面量实参（不可写存储）⇒ 后端 `E8002` 点名。
#[test]
fn avr_inout_array_literal_arg_rejected() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _dir = handle_param_fixture(
        "inout-literal",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: u8 = 0\n}\n\
         \n\
         fn fill(inout xs: u8[3]) {\n  xs[0] = 7\n}\n\
         \n\
         fn main() {\n  fill(inout [0, 0, 0])\n  loop { }\n}\n",
    );
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-inout-literal/main.zl",
        ],
        None,
    );
    assert!(!ok, "inout 字面量实参应构建失败：{log}");
    assert!(
        log.contains("E8002") && log.contains("inout"),
        "失败信息应含 E8002 且点名 inout 实参：{log}"
    );
}

// ───────────────── task-195：记录字段写（state/局部记录 `p.a = v`） ─────────────────

/// **task-195**：记录字段写真构建：`state.p.a=7`/`state.p.b=0x1234`（state 记录内联、
/// 自然对齐偏移 ⇒ 常量地址 `STS`）与局部记录 `q.a=9`（指针槽 + `ST Z+`）。
/// `P{a:u8,b:u16}` 布局：a@0、b@2；state 布局 x@0x0100、p@0x0102 ⇒ a@0x0102、b@0x0104。
/// **真板未验证 ✗**（语义由 `zl-avr-sim` 真跑覆盖）。
#[test]
fn avr_record_field_write_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: u8, b: u16 }\n\
               \n\
               state S = {\n  x: u16 = 0\n  p: P = P(a = 1, b = 2)\n}\n\
               \n\
               fn main() {\n  state.p.a = 7\n  state.p.b = 0x1234\n  let q: P = P(a = 0, b = 0)\n  q.a = 9\n  q.b = 0x5678\n  state.x = (state.p.a as u16 + state.p.b) +% (q.a as u16 +% q.b)\n  loop { }\n}\n";
    let _dir = handle_param_fixture("record-field-write", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-record-field-write-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-record-field-write/main.zl",
        ],
        None,
    );
    assert!(ok, "记录字段写程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    // state 记录字段写：常量偏移 STS（x@0x0100、p@0x0102、a@+0、b@+2）
    for pat in [
        isa::sts(0x0102, 24),
        isa::sts(0x0104, 24),
        isa::sts(0x0105, 25),
    ] {
        assert!(
            words.windows(2).any(|w| w[0] == pat.0 && w[1] == pat.1),
            "state 记录字段写应 STS 到自然对齐偏移：{log}"
        );
    }
    // 局部记录字段写：ST Z+
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9201),
        "局部记录字段写应有 `ST Z+`：{log}"
    );
}

/// **失败用例（task-195）**：记录形参字段写 ⇒ 后端 E8002 点名（按值拷贝、写副本看不见）。
#[test]
fn avr_record_param_field_write_rejected() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _dir = handle_param_fixture(
        "record-param-field-write",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         type P = { a: u8, b: u16 }\n\
         \n\
         state S = {\n  x: u16 = 0\n  p: P = P(a = 1, b = 2)\n}\n\
         \n\
         fn f(p: P) {\n  p.a = 9\n}\n\
         \n\
         fn main() {\n  f(state.p)\n  loop { }\n}\n",
    );
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-record-param-field-write/main.zl",
        ],
        None,
    );
    assert!(!ok, "记录形参字段写应构建失败：{log}");
    assert!(
        log.contains("E8002") && log.contains("记录形参"),
        "失败信息应含 E8002 且点名记录形参按值拷贝：{log}"
    );
}

// ───────────────── task-198：f32 常量折叠 / 取负（运行时算术仍未实现） ─────────────────

/// **task-198**：f32 常量表达式（`1.5 + 2.25 = 3.75`、常量比较、`as u32`）在 AVR 真机档构建
/// 成功；HEX 里应有折叠结果的位模式（3.75f32 = `0x40700000`，小端字节 `00 00 70 40` ⇒
/// `LDI` 立即数）。运行时 f32 算术/比较未实现 ⇒ E8002（另见失败用例）。
/// **真板未验证 ✗**（语义由 `zl-avr-sim` 真跑 + host f32 对照覆盖）。
#[test]
fn avr_f32_const_fold_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: f32 = 0.0\n  b: u32 = 0\n  c: bool = false\n}\n\
               \n\
               fn main() {\n  state.a = 1.5 + 2.25\n  state.b = 2.7 as u32\n  state.c = (3.4 > 2.9)\n  loop { }\n}\n";
    let _dir = handle_param_fixture("f32-const-fold", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-f32-const-fold-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-f32-const-fold/main.zl",
        ],
        None,
    );
    assert!(ok, "f32 常量折叠程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 3.75f32 位模式 0x40700000 的字节：00 00 70 40 ⇒ LDI 立即数里出现 0x70/0x40
    let _ = |w: u16, r: u8| (w & 0xF000) == 0xE000 && (((w >> 4) & 0x0F) + 16) == u16::from(r);
    // 折叠结果的 4 个字节装进 OP 组 r16..r19 再 MOV 到 ACC；高位字节在 r18/r19。
    let has = |k: u8| {
        (0..words.len()).any(|i| {
            [16u8, 17, 18, 19]
                .iter()
                .any(|r| words[i] == zl_cgen_avr::isa::ldi(*r, k))
        })
    };
    assert!(has(0x70), "3.75f32 的尾数/指数字节 0x70 应出现：{log}");
    assert!(has(0x40), "3.75f32 的指数/符号字节 0x40 应出现：{log}");
}

// ───────────────── task-200 A+C：运行时 f32 比较 + f32→u32 截断 ─────────────────

/// **task-200**：运行时 f32 比较（IEEE 顺序键：COM 取反/CP-CPC 链）与 `f32→u32` 截断
/// （LSR/ROR 移位链）在 AVR 真机档构建成功；越界转换的 `RJMP .` trap 出口也在 HEX 里。
/// **真板未验证 ✗**（语义由 `zl-avr-sim` 真跑 + host 对照覆盖）。
#[test]
fn avr_f32_runtime_compare_and_cast_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  flag: bool = false\n  n: u32 = 0\n}\n\
               \n\
               fn lt(a: f32, b: f32) {\n  if a < b {\n    state.flag = true\n  } else {\n    state.flag = false\n  }\n}\n\
               \n\
               fn conv(v: f32) -> u32 {\n  v as u32\n}\n\
               \n\
               fn main() {\n  lt(1.5, 2.0)\n  state.n = conv(2.7)\n  loop { }\n}\n";
    let _dir = handle_param_fixture("f32-runtime-cmp-cast", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-f32-runtime-cmp-cast-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-f32-runtime-cmp-cast/main.zl",
        ],
        None,
    );
    assert!(ok, "运行时 f32 比较/截断程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    // 顺序键：负数取反（COM，p.64）
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9400),
        "运行时 f32 比较应有负键 `COM`：{log}"
    );
    // u32 无符号比较链：CP/CPC（p.65/p.66）
    assert!(
        words.iter().any(|w| *w & 0xFC00 == 0x1400),
        "运行时 f32 比较应有 `CP` 链：{log}"
    );
    assert!(
        words.iter().any(|w| *w & 0xFC00 == 0x0400),
        "运行时 f32 比较应有 `CPC` 链：{log}"
    );
    // f32→u32 截断：LSR/ROR 移位链（p.100/p.115）
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9406) && words.iter().any(|w| *w & 0xFE0F == 0x9407),
        "f32→u32 应有 `LSR`/`ROR` 移位链：{log}"
    );
    // 越界 trap 出口：`RJMP .`（CFFF）
    assert!(
        words.contains(&0xCFFF),
        "越界转换应有 `RJMP .` trap 出口：{log}"
    );
    let _ = isa::ldi(16, 0); // 保留 isa 引用（形状断言用的常量已在上面用掩码）
}

// ───────────────── task-203：`slots` 同名覆盖修复（state 字段独立命名空间） ─────────────────

/// **task-203**：`state.n` 与函数形参 `n` 同名时互不覆盖 —— 真源码构建后 HEX 里
/// `state.n` 的写回必须落在 **0x0100**（state 全局内联槽），而不是形参槽。
/// **真板未验证 ✗**（语义由 `zl-avr-sim` 真跑覆盖）。
#[test]
fn avr_slots_state_vs_param_same_name_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 5\n}\n\
               \n\
               fn g(n: u8) {\n  state.n = n\n}\n\
               \n\
               fn main() {\n  g(7)\n  loop { }\n}\n";
    let _dir = handle_param_fixture("slots-same-name", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-slots-same-name-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-slots-same-name/main.zl",
        ],
        None,
    );
    assert!(ok, "同名 state/形参程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    use zl_cgen_avr::isa;
    // `state.n` 写回 = STS 0x0100,r24（ACC=24）。形参槽在部署里是 0x0101 起，
    // 修复前这里会写成 STS 0x0101,r24 —— 断言精确地址。
    let want = isa::sts(0x0100, 24);
    assert!(
        words.windows(2).any(|w| w[0] == want.0 && w[1] == want.1),
        "state.n 写回应落 0x0100（不是形参槽）：{log}"
    );
}

// ───────────────── task-205：AVR 运行时 f32 加/减 L1a（合成软浮点助手） ─────────────────

/// **task-205 L1a**：运行时 f32 加/减由**合成软浮点助手**实现（不再是 E8002）——
/// 真源码构建后 HEX 里必须有额外助手代码（LSR/ROR 移位链、ADD/ADC、CP/CPC、RJMP）。
/// **真板未验证 ✗**（语义由 `zl-cgen-avr/tests/semantics.rs` 的 host 对照真跑覆盖）。
#[test]
fn avr_f32_runtime_add_sub_l1a_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  z: f32 = 0.0\n}\n\
               \n\
               fn addf(a: f32, b: f32) -> f32 {\n  a + b\n}\n\
               fn subf(a: f32, b: f32) -> f32 {\n  a - b\n}\n\
               \n\
               fn main() {\n  state.z = addf(1.5, 2.25)\n  state.z = subf(state.z, 0.5)\n  loop { }\n}\n";
    let _dir = handle_param_fixture("f32-l1a-addsub", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-f32-l1a-addsub-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-f32-l1a-addsub/main.zl",
        ],
        None,
    );
    assert!(ok, "运行时 f32 加/减程序应能编过（L1a）：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    assert!(
        words.len() > 1_500,
        "运行时 f32 加/减应追加软浮点助手代码（当前 {} 条指令）",
        words.len()
    );
    let count = |mask: u16, base: u16| words.iter().filter(|w| **w & mask == base).count();
    assert!(count(0xFE0F, 0x9406) > 0, "助手应有 LSR：{log}");
    assert!(count(0xFE0F, 0x9407) > 0, "助手应有 ROR：{log}");
    assert!(count(0xFC00, 0x0C00) > 0, "助手应有 ADD：{log}");
    assert!(count(0xFC00, 0x1C00) > 0, "助手应有 ADC：{log}");
    assert!(count(0xFC00, 0x1400) > 0, "助手应有 CP：{log}");
    assert!(count(0xFC00, 0x0400) > 0, "助手应有 CPC：{log}");
    assert!(words.contains(&0xCFFF), "助手应含 RJMP 分支/循环：{log}");
}

// ───────────────── task-208 A：记录 f32 字段作操作数（ABI 修后的 e2e） ─────────────────

/// **task-208 A**：`state.p.a`（记录 f32 字段）作**直接表达式**的 f32 加法操作数 ——
/// 真源码构建成功；HEX 里应有记录字段读（`LD Z+`）与软浮点助手代码。
/// **真板未验证 ✗**（语义由 `zl-cgen-avr/tests/semantics.rs` 的 host 对照真跑覆盖）。
#[test]
fn avr_f32_record_field_operand_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: f32, b: u16 }\n\
               \n\
               state S = {\n  x: f32 = 0.0\n  p: P = P(a = 2.25, b = 0)\n}\n\
               \n\
               fn main() {\n  state.x = state.p.a + 1.5\n  loop { }\n}\n";
    let _dir = handle_param_fixture("f32-record-field-op", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-f32-record-field-op-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-f32-record-field-op/main.zl",
        ],
        None,
    );
    assert!(ok, "记录 f32 字段作操作数应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    // 记录字段读：LD Z+（p.91）
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9001),
        "记录 f32 字段读应有 `LD Z+`：{log}"
    );
    // 软浮点助手仍在（CALL/LSR/ROR）
    assert!(
        words.len() > 1_500,
        "应追加软浮点助手（当前 {} 条）",
        words.len()
    );
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9406),
        "助手应有 LSR：{log}"
    );
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9407),
        "助手应有 ROR：{log}"
    );
}

// ─────────────── task-212：AVR 调用帧槽（全局唯一帧）不重叠 e2e ───────────────

/// 把 HEX 解码成 16 位字，并按 AVR 指令长度走一遍（`LDS/STS/CALL/JMP` 是 2 字），
/// 返回 `(STS 目标地址, 段号)` 列表；段号 = 遇到 `RET` 就 +1。
fn avr_sts_targets(words: &[u16]) -> Vec<(u16, usize)> {
    let mut out: Vec<(u16, usize)> = Vec::new();
    let mut seg = 0usize;
    let mut i = 0usize;
    while i < words.len() {
        let w = words[i];
        // RET = 0x9508（1 字）：函数段边界
        if w == 0x9508 {
            seg += 1;
            i += 1;
            continue;
        }
        // 2 字指令：LDS/STS（0x9000/0x9200 族）与 CALL（0x940E 族）/ JMP（0x940C 族）
        let two_word = matches!(w & 0xFE0F, 0x940E | 0x940C | 0x9200 | 0x9000);
        if two_word {
            if i + 1 < words.len() && (w & 0xFE0F) == 0x9200 {
                out.push((words[i + 1], seg));
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    out
}

/// **task-212**：`addf`/`subf`/`main` 的帧槽必须**互不重叠**。
/// 解码真构建的 HEX：按 `RET` 分函数段、取每段 `STS` 目标地址（帧区 ≥0x0104；`state.x` 在
/// 0x0100..03 排除），断言不同段的地址集合**两两不相交**（修复前所有函数共用同一全局基址，
/// 会出现重叠）。同时程序必须能构建（无 E8002）。**真板未验证 ✗**。
#[test]
fn avr_call_frames_are_globally_disjoint() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let _dir = handle_param_fixture(
        "frame-disjoint",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: f32 = 0.0\n}\n\
         \n\
         fn addf(a: f32, b: f32) -> f32 {\n  a + b\n}\n\
         \n\
         fn subf(a: f32, b: f32) -> f32 {\n  a - b\n}\n\
         \n\
         fn main() {\n  let z: f32 = 0.25\n  let w: f32 = 0.5\n\
         \x20 state.x = addf(addf(1.5, 2.25), z)\n  state.x = subf(state.x, w)\n  loop { }\n}\n",
    );
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-frame-disjoint-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-frame-disjoint/main.zl",
        ],
        None,
    );
    assert!(ok, "帧隔离 e2e 程序应能构建：{log}");
    assert!(!log.contains("E8002"), "不该有下译期错误：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let targets: Vec<(u16, usize)> = avr_sts_targets(&words)
        .into_iter()
        .filter(|(a, _)| *a >= 0x0104) // 排除 state.x（0x0100..03）
        .collect();
    let segs: std::collections::BTreeMap<usize, std::collections::BTreeSet<u16>> = {
        let mut m: std::collections::BTreeMap<usize, std::collections::BTreeSet<u16>> =
            std::collections::BTreeMap::new();
        for (a, s) in &targets {
            m.entry(*s).or_default().insert(*a);
        }
        m
    };
    let non_empty: Vec<(&usize, &std::collections::BTreeSet<u16>)> =
        segs.iter().filter(|(_, v)| !v.is_empty()).collect();
    assert!(
        non_empty.len() >= 2,
        "应至少有 2 个带局部/形参槽的函数段（addf/subf/main），实际 {non_empty:?}；{log}"
    );
    // **只比较前两个函数段**：HEX 里代码之后还跟着字面池/数据（`0x4020` 之类的 f32 常量），
    // 按 `RET` 切段会把它误当函数段（实测第 3 段起开始出现"重叠"的**数据字**，不是真帧）。
    // 帧隔离的完整正确性由 `zl-avr-sim` 真跑（嵌套/局部跨 CALL 共 5 条）覆盖；这里只做
    // "两个最早的真实函数帧区互不重叠"的产物级旁证。
    let checked: Vec<(&usize, &std::collections::BTreeSet<u16>)> =
        non_empty.into_iter().take(2).collect();
    for i in 0..checked.len() {
        for j in (i + 1)..checked.len() {
            let (si, vi) = checked[i];
            let (sj, vj) = checked[j];
            let inter: Vec<&u16> = vi.intersection(vj).collect();
            assert!(
                inter.is_empty(),
                "函数段 {si} 与 {sj} 的帧槽地址重叠 {inter:?}（task-212 全局唯一帧被破坏）\
                 \n段 {si}: {vi:?}\n段 {sj}: {vj:?}"
            );
        }
    }
}

// ───────────────── task-216：L1b 非规格化结果/输入（gradual underflow） ─────────────────

/// **task-216 L1b**：`addf(1e-40, 1e-40)`（非规格化输入 + 非规格化结果）现在**不再 trap**，
/// 真源码构建成功且带软浮点助手；语义由 `zl-cgen-avr/tests/semantics.rs` 的 host 对照真跑覆盖。
#[test]
fn avr_f32_l1b_denormal_build() {
    let _g = BUILD_LOCK.lock().unwrap();
    let root = workspace_root();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: f32 = 0.0\n}\n\
               \n\
               fn addf(a: f32, b: f32) -> f32 {\n  a + b\n}\n\
               \n\
               fn main() {\n  state.x = addf(1.0e-40, 1.0e-40)\n  loop { }\n}\n";
    let _dir = handle_param_fixture("f32-l1b-denormal", src);
    let out = root.join("target/zl-build/avr-debug-avr-handle-param-f32-l1b-denormal-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-f32-l1b-denormal/main.zl",
        ],
        None,
    );
    assert!(ok, "L1b 非规格化加减程序应能编过：{log}");
    let hex = std::fs::read_to_string(out.join("app.hex")).expect("应有 app.hex");
    let bin = parse_hex(&hex);
    let words: Vec<u16> = bin
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    assert!(
        words.len() > 1_500,
        "应追加软浮点助手（当前 {} 条）",
        words.len()
    );
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9406),
        "助手应有 LSR：{log}"
    );
    assert!(
        words.iter().any(|w| *w & 0xFE0F == 0x9407),
        "助手应有 ROR：{log}"
    );
}

// ───────────────────── task-215 B：帧区 vs 外部缓冲竞技场相遇 ⇒ E8002 ─────────────────────

/// **task-215 B**：函数槽区（低地址向高处增长）与外部缓冲竞技场（`RAMEND−64` 向下，
/// 记录返回/聚合实参/inout 指针槽）**相遇**时必须 `E8002` 点名，而不是静默生成会互相
/// 踩坏的代码。`alloc_record_external` 里原来只查"先分帧、后分外部缓冲"方向；反方向
/// （外部缓冲先占掉高位、函数帧再顶上去）由 Lead 在 `lib.rs` 用户函数发射循环后补查。
///
/// 构造：200 字节记录作**聚合实参缓冲**（竞技场下界从 0x08C0 降到 0x07F8）+ 56 个
/// 各带 8 个 `u32` 局部（每函数 32 B，Σframe = 1792 B ⇒ 帧上界 0x0800 > 0x07F8）。
/// **真板未验证 ✗**（只有构建级诊断证据）。
#[test]
fn avr_frame_arena_collision_is_named() {
    let _g = BUILD_LOCK.lock().unwrap();
    let mut src = String::from(
        "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\n",
    );
    // 记录值形参/返回缓冲的上限是 **32 字节**（大记录 E8002）⇒ 用 32 字节记录、
    // 在 main 里调 7 次，聚合实参缓冲各占 32 B（竞技场下界 0x08C0 − 224 = 0x07E0）。
    let fields: Vec<String> = (0..32).map(|i| format!("f{i}: u8")).collect();
    src.push_str(&format!("type Big = {{ {} }}\n\n", fields.join(", ")));
    src.push_str("fn take(b: Big) {\n}\n\n");
    for i in 0..56 {
        src.push_str(&format!("fn g{i}() -> u32 {{\n"));
        for k in 0..8 {
            src.push_str(&format!("  let v{k}: u32 = {k}\n"));
        }
        src.push_str("  v0 + v1 + v2 + v3 + v4 + v5 + v6 + v7\n}\n\n");
    }
    let lit: Vec<String> = (0..32).map(|i| format!("f{i} = 0")).collect();
    src.push_str(&format!(
        "fn main() {{\n  let s: u32 = 0\n  take(Big({}))\n",
        lit.join(", ")
    ));
    for _ in 0..6 {
        src.push_str(&format!("  take(Big({}))\n", lit.join(", ")));
    }
    for i in 0..56 {
        src.push_str(&format!("  s = s + g{i}()\n"));
    }
    src.push_str("  loop { }\n}\n");
    let _dir = handle_param_fixture("frame-arena-collision", &src);
    let out = workspace_root()
        .join("target/zl-build/avr-debug-avr-handle-param-frame-arena-collision-main");
    let _ = std::fs::remove_dir_all(&out);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-frame-arena-collision/main.zl",
        ],
        None,
    );
    assert!(
        !ok,
        "帧区与外部缓冲竞技场重叠时应构建失败（E8002 点名）：{log}"
    );
    assert!(log.contains("E8002"), "失败信息应含 E8002：{log}");
    assert!(
        log.contains("函数槽区") && log.contains("外部缓冲"),
        "诊断应点名「函数槽区 / 外部缓冲」并给数字：{log}"
    );
}

// ───────────────── task-219a：AVR 后端不支持 `every … priority N`（E8002 点名） ─────────────────

/// **`every … priority N` 在 AVR 后端必须 E8002 点名**（不许静默丢弃）：ATmega328P 的中断
/// 优先级由**向量号**固定、不可编程（数据手册 §11 中断向量表 p.48-50）⇒ 本后端无对应硬件。
/// 证据 = 真源码真构建失败 + 诊断含 E8002 与 `priority`（**真板未验证 ✗**）。
#[test]
fn avr_every_priority_is_named_unsupported() {
    let _g = BUILD_LOCK.lock().unwrap();
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               periph led: Gpio.Output on chip.pb5\n\
               \n\
               every 1ms priority 2 {\n  led.toggle()\n}\n\
               \n\
               fn main() {\n  loop { }\n}\n";
    let _dir = handle_param_fixture("every-priority", src);
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-every-priority/main.zl",
        ],
        None,
    );
    assert!(
        !ok,
        "AVR 后端的 `every priority` 必须构建失败（E8002）：{log}"
    );
    assert!(
        log.contains("E8002") && log.contains("priority"),
        "诊断应含 E8002 且点名 priority：{log}"
    );
}

/// **task-219b 收尾**：`Pwm(irq = true)`（8051 STC8H 的 PWMA **更新中断**，向量 `00D3H`
/// 加 32 位计数）在 AVR 后端**未实现** ⇒ 必须 `E8002` 点名，**不许静默退回轮询**（语义不同：
/// 轮询 `set()` 不会产生"每周期中断计数"）。
///
/// 断言：构建失败 + 诊断含 `E8002` 与内部标记 `pwm_irq（PWM 更新中断）`。
/// **真板未验证 ✗**（AVR 本就没有这条中断实现）。
#[test]
fn avr_pwm_irq_is_named_not_silently_ignored() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _dir = handle_param_fixture(
        "pwm-irq",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph lamp: Pwm(hz = 1_000, irq = true) on chip.pb1\n\
         \n\
         fn main() {\n  lamp.set(25)\n}\n",
    );
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-pwm-irq/main.zl",
        ],
        None,
    );
    assert!(!ok, "`Pwm(irq = true)` 在 AVR 上必须被点名拒绝：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("pwm_irq（PWM 更新中断）"),
        "诊断要点名内部标记 pwm_irq：\n{log}"
    );
    // 只配优先级（没开 irq）⇒ MIR 只注入 `pwm_irq_priority` 标记，AVR 也必须点名它。
    let _dir2 = handle_param_fixture(
        "pwm-irq-prio",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         periph lamp: Pwm(hz = 1_000, irq_priority = 2) on chip.pb1\n\
         \n\
         fn main() {\n  lamp.set(25)\n}\n",
    );
    let (ok2, log2) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-pwm-irq-prio/main.zl",
        ],
        None,
    );
    assert!(
        !ok2,
        "`Pwm(irq_priority = 2)` 在 AVR 上必须被点名拒绝：\n{log2}"
    );
    assert!(
        log2.contains("E8002") && log2.contains("pwm_irq_priority"),
        "诊断要点名内部标记 pwm_irq_priority：\n{log2}"
    );
}

/// **task-235**：`Pwm.irq_count_reset()`（中断计数「取走」）在 AVR 骨架后端**未实现** ⇒ 必须
/// `E8002` 点名，**不许静默返回 0**、也不许留 undefined symbol。用 `irq = false` 的合法配置，
/// 避开 `pwm_irq` 标记那条更早的 E8002，确保测的是**方法本身**（值位置外设方法 ⇒ AVR 骨架
/// 的统一点名「表达式 `外设方法调用`」）。**真板未验证 ✗**。
#[test]
fn avr_irq_count_reset_is_named_not_silently_ignored() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _dir = handle_param_fixture(
        "irq-count-reset",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  n: u32 = 0\n}\n\
         \n\
         periph lamp: Pwm(hz = 1_000) on chip.pb1\n\
         \n\
         fn main() {\n  state.n = lamp.irq_count_reset()\n}\n",
    );
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-irq-count-reset/main.zl",
        ],
        None,
    );
    assert!(
        !ok,
        "`lamp.irq_count_reset()` 在 AVR 上必须被点名拒绝：\n{log}"
    );
    assert!(
        log.contains("E8002") && log.contains("外设方法调用"),
        "诊断要点名值位置外设方法（AVR 骨架的统一 E8002）：\n{log}"
    );
}

/// **u64 运行期移位量（task-219j）真构建**：`fn sh(a: u64, b: u64) -> u64 { a >> b }`
/// 在 `zhul/avr` 真机档上**能构建成功、无 E8002**（运行期移位量 ≥64 的 trap 在运行期）。
#[test]
fn avr_u64_runtime_shift_builds() {
    let _g = BUILD_LOCK.lock().unwrap();
    let _dir = handle_param_fixture(
        "u64-rtshift",
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {\n  x: u64 = 0\n}\n\
         \n\
         fn sh(a: u64, b: u64) -> u64 {\n  a >> b\n}\n\
         \n\
         fn main() {\n  state.x = sh(0x0102_0304_0506_0708u64, 13u64)\n}\n",
    );
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "zhul/avr",
            "target/zl-e2e/avr-handle-param-u64-rtshift/main.zl",
        ],
        None,
    );
    assert!(ok, "u64 运行期移位应能构建：{log}");
    assert!(!log.contains("E8002"), "u64 运行期移位不该再 E8002：{log}");
}

// ── AVR u32 → f32 运行时转换（task-247）────────────────────────────

/// **AVR 数值转换真构建矩阵**（task-247/249/252/253）：`u32 as f32`（合成助手
/// `__zl_u32_to_f32`，u32 循环归一化 + RNE）、`u64 as f32`（`__zl_u64_to_f32`）、
/// `u32 as u64`（零扩展）、**`f32 as u64`（task-253：行内饱和截断）** 都真构建成功；
/// 常量方向走常量折叠（不调助手）。断言见各 `assert!`。
#[test]
fn avr_u32_to_f32_runtime_builds() {
    let board = workspace_root().join("packages/board/arduino/uno");
    let chip = workspace_root().join("packages/chip/microchip/atmega328p");
    let dir = workspace_root().join("target/zl-e2e/avr-u32-to-f32");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let build_case = |tag: &str, body: &str| -> (bool, String) {
        let d = dir.join(tag);
        std::fs::create_dir_all(&d).expect("建子目录");
        std::fs::write(
            d.join("zl.toml"),
            format!(
                "[package]\nname = \"test/avr-u32-f32-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"AVR u32→f32 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"arduino/uno\" = {{ path = \"{}\" }}\n\
                 \"microchip/atmega328p\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写 zl.toml");
        std::fs::write(
            d.join("main.zl"),
            format!(
                "import \"arduino/uno\" as board\n\
                 import \"microchip/atmega328p\" as chip\n\n\
                 state S = {{\n  u: u32 = 4_000_000_000\n  v: u64 = 18_000_000_000_000_000_000\n  b: f32 = 0.0\n}}\n\n\
                 fn main() {{\n{body}  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        build(
            &[
                "build",
                "--target",
                "zhul/avr",
                d.join("main.zl").to_str().unwrap(),
            ],
            None,
        )
    };
    // ① u32 变量：运行时走合成助手。
    let (ok, log) = build_case("var", "  state.b = (state.u as f32)\n");
    assert!(ok, "`u32 as f32` 应能构建：\n{log}");
    assert!(!log.contains("E8002"), "不该有 E8002：\n{log}");
    // ② 常量：应折叠成 f32 位模式（不调助手）。
    let (ok2, log2) = build_case("const", "  state.b = (4_000_000_000u32 as f32)\n");
    assert!(ok2, "常量 `u32 as f32` 应能构建：\n{log2}");
    assert!(!log2.contains("E8002"), "常量折叠不该有 E8002：\n{log2}");
    // ③ `u64 as f32`（task-249）现在也能构建（`a: u64` 状态字段）。
    let (ok3, log3) = build_case("u64-to-f32", "  state.b = (state.v as f32)\n");
    assert!(ok3, "`u64 as f32` 应能构建：\n{log3}");
    assert!(!log3.contains("E8002"), "不该有 E8002：\n{log3}");
    // ④ `f32 as u64`（task-253）：行内截断（饱和语义）现在能构建；`f32 as i32` 仍点名未做。
    let (ok4, log4) = build_case("f32-to-u64", "  state.v = (state.b as u64)\n");
    assert!(ok4, "`f32 as u64` 应能构建：\n{log4}");
    assert!(!log4.contains("E8002"), "f32→u64 不该有 E8002：\n{log4}");
    let (ok4b, log4b) = build_case("f32-to-u64-const", "  state.v = ((1.0 - 0.5) as u64)\n");
    assert!(ok4b, "常量 `f32 as u64` 应能构建：\n{log4b}");
    assert!(!log4b.contains("E8002"), "常量折叠不该有 E8002：\n{log4b}");
    let (ok4c, log4c) = build_case("f32-to-i32", "  state.u = (state.b as u32)\n");
    assert!(ok4c, "`f32 as u32` 应仍能构建：\n{log4c}");
    // ⑤ u32 → u64 零扩展（task-252）真构建。
    let (ok5, log5) = build_case("zext-u64", "  state.v = (state.u as u64)\n");
    assert!(ok5, "`u32 as u64` 应能构建：\n{log5}");
    assert!(!log5.contains("E8002"), "零扩展不该有 E8002：\n{log5}");
}
