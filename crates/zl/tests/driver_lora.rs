//! **LoRa 协议库 + SX1278 驱动**的验收：**全部无硬件**。
//!
//! 两个包（`spec/capabilities.json` 的 `pkg.sx127x` / `pkg.driver-sx1278` 指向本文件）：
//!
//! * `zhul/sx127x`（`kind = "lib"`，纯计算）：寄存器地址/复位值/位域、频率字
//!   `Frf = round(fRF × 2^19 / FXOSC)`、十个带宽档、SF 7..12、编码率 4/5..4/8、
//!   功率 2..17 与 20 dBm、前导码 6..65535、RX 超时 4..1023、负载 1..255、
//!   八个模式、IRQ 位、DIO0 映射、RSSI/SNR 定点换算。出处是 Semtech 数据手册 Rev.4
//!   （原件在 `packages/protocol/zhul/sx127x/vendor/`）。
//! * `zhul/sx1278`（`kind = "driver"`）：初始化序列、FIFO 逐字节事务、TX/RX
//!   状态迁移、有界等待（轮询次数）、具名超时/CRC/版本错误。状态由调用方用
//!   `St = u8[32]` 持有，包静态 RAM = 0。
//!
//! 本文件一次跑六件事：
//!   ① 协议库自带的 14 个 `test` 块；
//!   ② 驱动包自带的 14 个 `test` 块 + **逐字节 SPI 迹断言**（从 `zl: spi[...]` 的输出里
//!      按顺序抽出 `[S mosi ... | miso ...]`，与手写的期望列表逐条比 —— 计数断言不够，
//!      这里要的是"第 N 个事务发的到底是哪两个字节"）；
//!   ③ 示例 `examples/lora-sx1278` 的 6 个 `FakeSpi` 回放断言；
//!   ④ 真机档（`thumbv7m-none-eabi` / `st/stm32f103c8t6`）出 ELF：未定义符号 0 个、
//!      两个包的符号真的链进产物、`zl_state` 装得下 `St` 32 + 两块 255 字节缓冲；
//!   ⑤ 有 `llvm-nm` / `llvm-size` 时用外部工具再核一遍（`llvm-nm -u` 必须为空），
//!      并把 `.text`/`.data`/`.bss` 的实际数字写进断言消息；
//!   ⑥ **F103 的 SPI 分频**：把芯片包的 `drivers.h` 编成宿主程序，断言
//!      `zl_f1_spi_br(72 MHz, 10 MHz) = 2`、实际 SCLK = **9 MHz**（≤ 手册 10 MHz）、
//!      `zl_f1_spi_br(72 MHz, 18 MHz) = 1` —— 数字来自**实现**，不是手算。
//!
//! **未验证**：真模块、真天线、真实空中收发 —— 上面的断言只证明"字节 → SPI 事务 → 寄存器
//! 状态机"、"生成物"、"链接产物"三件事；能不能在空中通是另一回事（两个包的 SOURCE 都
//! 逐条列了未验证项）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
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

/// 跑一个包的 `zl test`，断言**全过**且条数正好是 `tests`，并要求这些行出现在输出里
/// （`lines` 是"这次到底断言了什么"的可读证据：测试名里写着期望值）。返回完整输出，
/// 供 `trace_between` 抽 SPI 迹。
fn check_pkg(dir: &Path, entry: &str, tests: usize, lines: &[&str]) -> String {
    let (ok, out) = run(dir, &["test", entry]);
    assert!(
        ok,
        "{entry} 的 `zl test` 应全过：\n{}",
        out.lines().take(80).collect::<Vec<_>>().join("\n")
    );
    assert!(
        out.contains(&format!("全部 {tests} 个测试通过")),
        "{entry} 应有 {tests} 个测试全过：\n{out}"
    );
    for line in lines {
        assert!(
            out.contains(line),
            "{entry} 的输出里缺少这行证据：\n  期望：{line}\n实际：\n{out}"
        );
    }
    out
}

/// 从 `zl test` 的输出里抽一段测试的 SPI 迹：取 `[S mosi … ]` 这一段（含 miso），
/// 按出现顺序返回。`from` / `to` 是测试名行里的 `[n/N]` 标记。
fn trace_between(out: &str, from: &str, to: &str) -> Vec<String> {
    let mut res = Vec::new();
    let mut on = false;
    for line in out.lines() {
        if line.contains(from) {
            on = true;
            continue;
        }
        if line.contains(to) {
            break;
        }
        if on {
            if let Some(start) = line.find("[S mosi") {
                let rest = &line[start..];
                if let Some(end) = rest.find(']') {
                    res.push(rest[..=end].to_string());
                }
            }
        }
    }
    res
}

/// 逐条对账；失败时把**第一条差异**与完整实际迹打出来（不是只报长度）。
fn assert_trace(label: &str, got: &[String], want: &[&str]) {
    assert_eq!(
        got.len(),
        want.len(),
        "{label} 的事务数不对：实际 {} 条，期望 {} 条\n实际迹：{got:#?}",
        got.len(),
        want.len()
    );
    for (i, (g, w)) in got.iter().zip(want.iter()).enumerate() {
        assert_eq!(
            g,
            w,
            "{label} 第 {} 个事务不对：\n  实际：{g}\n  期望：{w}",
            i + 1
        );
    }
}

/// 真机档构建 + ELF 断言；返回生成的 C 与 ELF 路径。
fn build_elf(
    root: &Path,
    example: &str,
    slug: &str,
    emit_name: &str,
    symbols: &[&str],
) -> (String, PathBuf) {
    // **每个测试一个独立 cwd**：`zl build` 的产物目录相对 cwd
    //（`target/zl-build/<slug>/`），而 `build_elf` 的两个调用方（ELF 符号 / 体积）
    // 用的是同一个 slug。cargo 并发跑测试 ⇒ 以前一个的 `--rebuild` 会把另一个正在读的
    // ELF 换掉，实测报「读取 …/app.elf 失败：No such file or directory (os error 2)」。
    // 进程内的 Mutex 只护住 `build_elf` 内部；调用方在锁**外**读 ELF，另一个测试仍可
    // 在这之间重建/删掉同一个 slug（实测偶发）。所以改成按**测试名**分目录：
    // 输入走绝对路径，产物落在各自的工作目录里。
    let test = std::thread::current().name().unwrap_or("test").to_string();
    let safe: String = test
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let wd = root
        .join("target/zl-e2e/builds")
        .join(format!("{safe}-{}", example.replace('/', "-")));
    std::fs::create_dir_all(&wd).expect("建独立构建目录");
    let emit = wd.join(emit_name);
    let input = root.join(format!("{example}/src/main.zl"));
    let emit_s = emit.display().to_string();
    let input_s = input.display().to_string();
    let (ok, out) = run(
        &wd,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            &emit_s,
            &input_s,
        ],
    );
    assert!(ok, "{example} 的真机档应构建成功：\n{out}");
    let elf = wd.join("target/zl-build").join(slug).join("app.elf");
    assert!(elf.is_file(), "没有产物 ELF：{}", elf.display());
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "{example} 的产物里有未定义符号：{:?}",
        obj.undefined
    );
    for symbol in symbols {
        assert!(
            obj.symbols.contains_key(*symbol),
            "{example} 的产物里没有 `{symbol}`；符号表前 30 个：{:?}",
            obj.symbols.keys().take(30).collect::<Vec<_>>()
        );
    }
    assert!(
        obj.symbols.contains_key("SysTick_Handler"),
        "{example} 的产物里没有 SysTick_Handler"
    );
    // 资源：`state` 里必须真的留出 St(32) + tx(255) + rx(255) = 542 字节
    let state_bytes = obj
        .symbol_sizes
        .get("zl_state")
        .copied()
        .unwrap_or_default();
    assert!(
        state_bytes >= 32 + 255 + 255,
        "zl_state 只有 {state_bytes} 字节，装不下 St(32) + tx(255) + rx(255)"
    );
    let bss = obj
        .sections
        .iter()
        .find(|s| s.name == ".bss")
        .map(|s| s.size)
        .unwrap_or_default();
    assert!(
        bss > 542 && bss < 4096,
        "静态 RAM（.bss）是 {bss} 字节，不在 542..4096 里"
    );
    (std::fs::read_to_string(&emit).expect("读生成的 C"), elf)
}

/// 找 `llvm-nm` / `llvm-size`（与 `driver_gps` 同一条路径策略）。
fn llvm_tool(name: &str) -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from("/opt/homebrew/opt/llvm/bin").join(name),
        PathBuf::from("/usr/local/opt/llvm/bin").join(name),
        PathBuf::from("/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin").join(name),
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

fn tool_output(tool: &Path, args: &[&str]) -> String {
    let out = Command::new(tool)
        .args(args)
        .output()
        .expect("运行 llvm 工具");
    assert!(out.status.success(), "{} 运行失败", tool.display());
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// 找宿主 C 编译器（与 `hal_stm32f103` 同一策略）。
fn host_cc() -> Option<String> {
    for cand in ["cc", "clang", "/usr/bin/cc"] {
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

// ══ ① 协议库：公式 / 位域 / 边界 ═════════════════════════════════════════════
#[test]
fn sx127x_package() {
    let root = workspace_root();
    check_pkg(
        &root.join("packages/protocol/zhul/sx127x"),
        "src/lib.zl",
        14,
        &[
            "[1/14] 频率字：手册默认 434 MHz = 0x6C8000；433.92/868/915 MHz 与 61.035 Hz 步进逐位对账",
            "[2/14] 频率边界：137/1020 合法、136/1021 不合法 ⇒ freq_word 返回 0（不夹取）",
            "[3/14] 带宽编码：手册 Table 15 的十个档位逐一往返；10/11/78/5001 不合法",
            "[4/14] 扩频因子：7..12 合法（编码=SF），6 与 13 具名不支持（SF6 有独立的 implicit 路径）",
            "[5/14] 编码率：分母 5..8 ⇒ 1..4；4 与 9 不合法",
            "[6/14] 功率：2..17 dBm 的 PaConfig 逐档；18/19 不合法；20 dBm 走 PaDac=0x87",
            "[7/14] 前导码：6..65535；0x0008 是复位值；0xFF 0xFF 是最大；5 与 65536 具名越界",
            "[8/14] RX 单次超时：4..1023 符号；高 2 位进 RegModemConfig2[1:0]、低 8 位进 RegSymbTimeoutLsb",
            "[9/14] FIFO 与负载：256 字节缓冲、单包 1..255（0 与 256 都具名非法）",
            "[10/14] 状态机：八个模式号与 OpMode 字（LoRa 位 + 模式）；>7 具名非法；FSK 字不算 LoRa",
            "[11/14] IRQ：写 1 清零的位值与判据；TxDone=0x08 / RxDone=0x40 / RxTimeout=0x80 / CRC=0x20",
            "[12/14] DIO0 映射：TxDone=0x40、RxDone=0x00、CadDone=0x80；Sleep/Standby 不猜映射",
            "[13/14] RSSI/SNR：LF 偏移 -164、HF 偏移 -157；SNR 两补数×25；SNR<0 的包强度按手册加 0.25dB",
            "[14/14] 寄存器地址与复位值：Table 41 的十个关键地址；版本/同步字/OpMode 的复位值",
        ],
    );
}

// ══ ② 驱动包：逐字节 SPI 迹（不是只数事务）════════════════════════════════
#[test]
fn sx1278_package() {
    let root = workspace_root();
    let out = check_pkg(
        &root.join("packages/driver/zhul/sx1278"),
        "src/lib.zl",
        14,
        &[
            "[1/14] init：复位 100µs + 5ms、0x00→0x80 后等 1ms、读版本 0x12、20 个事务逐条对账",
            "[2/14] init：+20 dBm 多写一条 RegPaDac=0x87（21 个事务）；其它功率不写",
            "[3/14] init：版本不是 0x12 ⇒ 具名 ERR_BAD_VERSION，只发了 0x00/0x80/读版本三条",
            "[4/14] 非法配置：频率/SF/带宽/编码率/功率/前导码/超时各一个具名码；0 事务、0 等待",
            "[5/14] send：11 个事务（Standby/DIO0/指针/4 字节 FIFO/长度/TX/1 次轮询/清 IRQ）",
            "[6/14] send：一直不 TxDone ⇒ 具名 ERR_TX_TIMEOUT（limit=3，3 次轮询后放弃）",
            "[7/14] send：负载 0 与 256 都具名 ERR_BAD_LEN（超 FIFO），一个 FIFO 字节都不写",
            "[8/14] send/recv 未 init：具名 ERR_NOT_INIT，0 事务（不猜一个默认配置）",
            "[9/14] recv：RxDone + CRC 对 ⇒ 15 个事务、读出 3 字节 AA BB CC、rx_count 加一",
            "[10/14] recv：PayloadCrcError ⇒ 具名 ERR_CRC（数据仍读出，p.35），rx_count 不加",
            "[11/14] recv：硬件 RxTimeout(0x80) 与轮询用尽都返回 ERR_RX_TIMEOUT，用 last_irq 区分",
            "[12/14] rssi/snr/packet_status：-164+Rssi、PacketSnr×25、CRC/PLL/长度/频道逐字段",
            "[13/14] sleep/standby：各一条 0x80/0x81 写，模式跟着变；class_of 覆盖全部具名码",
            "[14/14] reset：32 字节清零；getter 的默认值（未 init 时 freq/word/rx_len 都是 0）",
        ],
    );

    // ① 初始化：20 条事务，逐字节（含 RegVersion 的 miso）
    let init = trace_between(&out, "[1/14]", "[2/14]");
    assert_trace(
        "init",
        &init,
        &[
            "[S mosi 0x01 0x00 | miso -]",
            "[S mosi 0x01 0x80 | miso -]",
            "[S mosi 0x42 0x00 | miso 0x00 0x12]",
            "[S mosi 0x01 0x81 | miso -]",
            "[S mosi 0x06 0x6C | miso -]",
            "[S mosi 0x07 0x7A | miso -]",
            "[S mosi 0x08 0xE1 | miso -]",
            "[S mosi 0x09 0xFF | miso -]",
            "[S mosi 0x1D 0x72 | miso -]",
            "[S mosi 0x1E 0xC4 | miso -]",
            "[S mosi 0x1F 0x64 | miso -]",
            "[S mosi 0x26 0x04 | miso -]",
            "[S mosi 0x20 0x00 | miso -]",
            "[S mosi 0x21 0x08 | miso -]",
            "[S mosi 0x39 0x12 | miso -]",
            "[S mosi 0x0E 0x00 | miso -]",
            "[S mosi 0x0F 0x00 | miso -]",
            "[S mosi 0x11 0x00 | miso -]",
            "[S mosi 0x40 0x00 | miso -]",
            "[S mosi 0x12 0xFF | miso -]",
        ],
    );

    // ② 发送 4 字节：20 条 init 之后的 11 条
    let send = trace_between(&out, "[5/14]", "[6/14]");
    assert_eq!(send.len(), 20 + 11, "send 测试的总事务数");
    assert_trace(
        "send",
        &send[20..],
        &[
            "[S mosi 0x01 0x81 | miso -]",
            "[S mosi 0x40 0x40 | miso -]",
            "[S mosi 0x0D 0x00 | miso -]",
            "[S mosi 0x00 0x11 | miso -]",
            "[S mosi 0x00 0x22 | miso -]",
            "[S mosi 0x00 0x33 | miso -]",
            "[S mosi 0x00 0x44 | miso -]",
            "[S mosi 0x22 0x04 | miso -]",
            "[S mosi 0x01 0x83 | miso -]",
            "[S mosi 0x12 0x00 | miso 0x00 0x08]",
            "[S mosi 0x12 0xFF | miso -]",
        ],
    );

    // ③ 发送超时：3 次 0x00 轮询 + 回 Standby + 清 IRQ
    let tmo = trace_between(&out, "[6/14]", "[7/14]");
    assert_eq!(tmo.len(), 20 + 11, "send 超时测试的总事务数");
    assert_trace(
        "send 超时",
        &tmo[20..],
        &[
            "[S mosi 0x01 0x81 | miso -]",
            "[S mosi 0x40 0x40 | miso -]",
            "[S mosi 0x0D 0x00 | miso -]",
            "[S mosi 0x00 0x55 | miso -]",
            "[S mosi 0x22 0x01 | miso -]",
            "[S mosi 0x01 0x83 | miso -]",
            "[S mosi 0x12 0x00 | miso 0x00 0x00]",
            "[S mosi 0x12 0x00 | miso 0x00 0x00]",
            "[S mosi 0x12 0x00 | miso 0x00 0x00]",
            "[S mosi 0x01 0x81 | miso -]",
            "[S mosi 0x12 0xFF | miso -]",
        ],
    );

    // ④ 接收 3 字节：RxNbBytes / HopChannel / FifoRxCurrentAddr / 3 个数据字节
    let recv = trace_between(&out, "[9/14]", "[10/14]");
    assert_eq!(recv.len(), 20 + 15, "recv 测试的总事务数");
    assert_trace(
        "recv",
        &recv[20..],
        &[
            "[S mosi 0x01 0x81 | miso -]",
            "[S mosi 0x40 0x00 | miso -]",
            "[S mosi 0x0D 0x00 | miso -]",
            "[S mosi 0x12 0xFF | miso -]",
            "[S mosi 0x01 0x86 | miso -]",
            "[S mosi 0x12 0x00 | miso 0x00 0x40]",
            "[S mosi 0x13 0x00 | miso 0x00 0x03]",
            "[S mosi 0x1C 0x00 | miso 0x00 0x40]",
            "[S mosi 0x10 0x00 | miso 0x00 0x00]",
            "[S mosi 0x0D 0x00 | miso -]",
            "[S mosi 0x00 0x00 | miso 0x00 0xAA]",
            "[S mosi 0x00 0x00 | miso 0x00 0xBB]",
            "[S mosi 0x00 0x00 | miso 0x00 0xCC]",
            "[S mosi 0x12 0xFF | miso -]",
            "[S mosi 0x01 0x81 | miso -]",
        ],
    );

    // ⑤ CRC 错：IRQ 是 0x60，数据照样读出
    let crc = trace_between(&out, "[10/14]", "[11/14]");
    assert_eq!(crc.len(), 20 + 14, "CRC 错测试的总事务数");
    assert_trace(
        "recv CRC 错",
        &crc[20..],
        &[
            "[S mosi 0x01 0x81 | miso -]",
            "[S mosi 0x40 0x00 | miso -]",
            "[S mosi 0x0D 0x00 | miso -]",
            "[S mosi 0x12 0xFF | miso -]",
            "[S mosi 0x01 0x86 | miso -]",
            "[S mosi 0x12 0x00 | miso 0x00 0x60]",
            "[S mosi 0x13 0x00 | miso 0x00 0x02]",
            "[S mosi 0x1C 0x00 | miso 0x00 0x40]",
            "[S mosi 0x10 0x00 | miso 0x00 0x00]",
            "[S mosi 0x0D 0x00 | miso -]",
            "[S mosi 0x00 0x00 | miso 0x00 0xDE]",
            "[S mosi 0x00 0x00 | miso 0x00 0xAD]",
            "[S mosi 0x12 0xFF | miso -]",
            "[S mosi 0x01 0x81 | miso -]",
        ],
    );
}

// ══ ③ 示例：FakeSpi 回放（4 字节帧、超时、CRC、RxTimeout、非法配置）════════
#[test]
fn lora_example_fake_spi_replay() {
    let root = workspace_root();
    let out = check_pkg(
        &root.join("examples/lora-sx1278"),
        "src/main.zl",
        6,
        &[
            "[1/6] 初始化 + 发一包：版本 0x12、TxDone、sent=1、seq=1，事务数对得上",
            "[2/6] 发一包：一直不 TxDone ⇒ 具名 ERR_TX_TIMEOUT，tx_to 加一、sent 不动",
            "[3/6] 收一包：RxDone + CRC 对 ⇒ got=1、负载 DE AD BE EF、RSSI/SNR 跟着读",
            "[4/6] 收一包 CRC 错：数据仍读出、具名 ERR_CRC、crc_bad 加一（got 不动）",
            "[5/6] 没包：硬件 RxTimeout ⇒ 具名 ERR_RX_TIMEOUT，rx_to 加一（不是错，也不静默成功）",
            "[6/6] 非法配置：频率 600MHz / SF6 / 功率 18 都在 init 前被点名，0 事务",
        ],
    );
    // 示例的第一条测试：init 20 条 + send 11 条；发送的 4 个 FIFO 字节是 C0 00 FF 00
    let t = trace_between(&out, "[1/6]", "[2/6]");
    assert_eq!(t.len(), 20 + 11, "示例 init+send 的总事务数");
    assert_trace(
        "示例 send",
        &t[20..],
        &[
            "[S mosi 0x01 0x81 | miso -]",
            "[S mosi 0x40 0x40 | miso -]",
            "[S mosi 0x0D 0x00 | miso -]",
            "[S mosi 0x00 0xC0 | miso -]",
            "[S mosi 0x00 0x00 | miso -]",
            "[S mosi 0x00 0xFF | miso -]",
            "[S mosi 0x00 0x00 | miso -]",
            "[S mosi 0x22 0x04 | miso -]",
            "[S mosi 0x01 0x83 | miso -]",
            "[S mosi 0x12 0x00 | miso 0x00 0x08]",
            "[S mosi 0x12 0xFF | miso -]",
        ],
    );
}

// ══ ④ 真机档 ELF：未定义符号 0 个 + 两个包的符号真的链进去 ═══════════════
#[test]
fn lora_example_real_machine_elf() {
    let root = workspace_root();
    let (text, elf) = build_elf(
        &root,
        "examples/lora-sx1278",
        "thumbv7m-debug-src-main",
        "lora-sx1278.c",
        &[
            "zl_fn_zhul_sx1278__init",
            "zl_fn_zhul_sx1278__send",
            "zl_fn_zhul_sx1278__recv",
            "zl_fn_zhul_sx1278__config",
            "zl_fn_zhul_sx1278__validate",
            "zl_fn_zhul_sx127x__freq_word",
            "zl_fn_zhul_sx127x__bw_code",
        ],
    );
    // 生成物里要有初始化/发送/接收的调用点与 SPI 9 MHz、正确的引脚表
    assert!(
        text.contains("zl_fn_zhul_sx1278__init("),
        "生成的 C 里没有 sx1278.init 的调用：\n{text}"
    );
    assert!(
        text.contains("zl_fn_zhul_sx1278__send("),
        "生成的 C 里没有 sx1278.send 的调用：\n{text}"
    );
    assert!(
        text.contains("zl_fn_zhul_sx1278__recv("),
        "生成的 C 里没有 sx1278.recv 的调用：\n{text}"
    );
    assert!(
        text.contains("9000000u, /* bus */"),
        "生成的 C 里 SPI 频率不是 9 MHz：\n{text}"
    );
    // 引脚表：PA5=SCK(0,5)、PB12=NSS(1,12)、PB13=RESET(1,13)
    assert!(
        text.contains("{ 0u, 5u, 0u }, /* bus */"),
        "生成的 C 里 bus 没有绑到 PA5：\n{text}"
    );
    assert!(
        text.contains("{ 1u, 12u, 0u }, /* cs */"),
        "生成的 C 里 cs 没有绑到 PB12：\n{text}"
    );
    assert!(
        text.contains("{ 1u, 13u, 0u }, /* rst */"),
        "生成的 C 里 rst 没有绑到 PB13：\n{text}"
    );
    // 外部工具再核一遍：`llvm-nm -u` 必须为空
    match llvm_tool("llvm-nm") {
        Some(tool) => {
            let undef = tool_output(&tool, &["-u", elf.to_str().expect("路径")]);
            let lines: Vec<&str> = undef.lines().filter(|l| !l.trim().is_empty()).collect();
            assert!(
                lines.is_empty(),
                "llvm-nm -u 应该为空，实际有 {} 行：{lines:?}",
                lines.len()
            );
        }
        None => {
            eprintln!("跳过 llvm-nm -u：本机没有 llvm-nm（parse_elf 已经断言过未定义符号为空）")
        }
    }
}

// ══ ⑤ 体积/内存：把数字写出来，并对"装得进 4 KB RAM"下断言 ═══════════════
#[test]
fn lora_runtime_footprint() {
    let root = workspace_root();
    let (_, elf) = build_elf(
        &root,
        "examples/lora-sx1278",
        "thumbv7m-debug-src-main",
        "lora-sx1278.c",
        &["zl_fn_zhul_sx1278__init"],
    );
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    let sec = |name: &str| {
        obj.sections
            .iter()
            .find(|s| s.name == name)
            .map(|s| s.size)
            .unwrap_or(0)
    };
    let (text, data, bss) = (sec(".text"), sec(".data"), sec(".bss"));
    // 包自己的代码：两个包的符号大小之和（debug 档）
    let pkg_code: u32 = obj
        .symbol_sizes
        .iter()
        .filter(|(name, _)| {
            name.starts_with("zl_fn_zhul_sx1278__") || name.starts_with("zl_fn_zhul_sx127x__")
        })
        .map(|(_, size)| *size)
        .sum();
    let state = obj.symbol_sizes.get("zl_state").copied().unwrap_or(0);
    eprintln!(
        "lora-sx1278 真机档（debug，st/stm32f103c8t6）：.text={text} .data={data} .bss={bss}；\
         两个包的函数合计 {pkg_code} B；zl_state={state}B"
    );
    // **包静态 RAM = 0** 的直接断言：`llvm-nm -S` 里没有任何 `zhul_sx*` 的
    // `.bss`/`.data` 符号（包自己的符号只应是 `t`/`T` 的函数）。`zl_state` 是
    // 调用方的，不是包的。
    match llvm_tool("llvm-nm") {
        Some(tool) => {
            let out = tool_output(&tool, &["-S", elf.to_str().expect("路径")]);
            for line in out.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 4 {
                    let kind = cols[2];
                    let name = cols[3];
                    if (kind == "b" || kind == "B" || kind == "d" || kind == "D")
                        && name.starts_with("zhul_sx")
                    {
                        panic!("包的静态 RAM 不为 0：`{line}`");
                    }
                }
            }
            eprintln!("llvm-nm -S：没有任何 zhul_sx* 的 .bss/.data 符号（包静态 RAM 0）");
        }
        None => eprintln!("跳过 llvm-nm -S：本机没有 llvm-nm"),
    }
    // 外部工具再量一遍（有 llvm-size 就用它，没有就跳过并说明）
    match llvm_tool("llvm-size") {
        Some(tool) => {
            let out = tool_output(&tool, &[elf.to_str().expect("路径")]);
            eprintln!("llvm-size：{out}");
            // 第一行是表头（text/data/bss/dec/hex/filename），跳过它
            let line = out
                .lines()
                .find(|l| {
                    let f = l.split_whitespace().next().unwrap_or("");
                    !f.is_empty() && f.chars().all(|c| c.is_ascii_digit())
                })
                .unwrap_or("");
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 4 {
                assert_eq!(cols[1], "0", "llvm-size 的 .data 应为 0：{line}");
                assert_eq!(
                    cols[2],
                    bss.to_string(),
                    "llvm-size 的 .bss 与 ELF 段大小不一致"
                );
            }
        }
        None => eprintln!("跳过 llvm-size：本机没有 llvm-size"),
    }
    // 断言（都不是"存在性"断言，而是有上下界的判据）：
    assert!(text > 4096, ".text 只有 {text} B —— 驱动的主体代码没进去");
    assert_eq!(data, 0, "驱动不该有 .data（没有可写初值表），实际 {data} B");
    assert!(
        bss > 542 && bss < 4096,
        "静态 RAM {bss} B 不在 (542, 4096) 里（542 = St 32 + tx 255 + rx 255）"
    );
    assert_eq!(
        state, 560,
        "zl_state 应为 560 B（542 + 应用计数/状态 18），实际 {state}"
    );
    assert!(
        pkg_code > 1024,
        "两个包合计只有 {pkg_code} B，说明大部分收发路径被优化掉了（debug 档不该这样）"
    );
}

// ══ ⑥ F103 SPI 分频：把 drivers.h 编成宿主程序，断言实际 SCLK ══════════════
#[test]
fn lora_f103_spi_divider() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过 F103 SPI 分频：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/lora-f103-spi");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let src = dir.join("spi_br.c");
    std::fs::write(
        &src,
        r#"#include <stdio.h>
#include "drivers.h"
int main(void) {
  unsigned br10 = zl_f1_spi_br(72000000u, 10000000u);
  unsigned br9  = zl_f1_spi_br(72000000u, 9000000u);
  unsigned br18 = zl_f1_spi_br(72000000u, 18000000u);
  printf("%u %u %u %u %u\n", br10, 72000000u >> (br10 + 1u), br9,
         72000000u >> (br9 + 1u), br18);
  return 0;
}
"#,
    )
    .expect("写 C 夹具");
    let exe = dir.join("spi_br");
    let out = Command::new(&cc)
        .arg("-I")
        .arg(root.join("packages/chip/st/stm32f103c8t6"))
        .arg("-I")
        .arg(root.join("crates/zl-rt/runtime"))
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .expect("运行 cc");
    assert!(
        out.status.success(),
        "编译 F103 SPI 分频夹具失败：\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&exe).output().expect("运行夹具");
    assert!(run.status.success(), "夹具运行失败");
    let text = String::from_utf8_lossy(&run.stdout);
    let cols: Vec<&str> = text.split_whitespace().collect();
    assert_eq!(cols.len(), 5, "夹具输出格式不对：{text}");
    eprintln!(
        "F103 SPI1 @72 MHz：请求 10 MHz ⇒ BR={}、实际 SCLK={} Hz；请求 9 MHz ⇒ BR={}、\
         实际 SCLK={} Hz；请求 18 MHz ⇒ BR={}",
        cols[0], cols[1], cols[2], cols[3], cols[4]
    );
    assert_eq!(cols[0], "2", "请求 10 MHz 应得 BR=2（72/8=9 MHz）");
    assert_eq!(cols[1], "9000000", "实际 SCLK 应为 9 MHz（≤ 手册 10 MHz）");
    assert_eq!(cols[2], "2", "请求 9 MHz 应得 BR=2");
    assert_eq!(cols[3], "9000000", "实际 SCLK 应为 9 MHz");
    assert_eq!(cols[4], "1", "请求 18 MHz 应得 BR=1（72/4=18 MHz）");
}
