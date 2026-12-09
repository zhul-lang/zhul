//! **MFRC522 协议库 + NFC 驱动**的验收：**全部无硬件**。
//!
//! 两个包（`spec/capabilities.json` 的 `pkg.nxp-mfrc522` / `pkg.driver-mfrc522` 指向本文件）：
//!
//! * `nxp/mfrc522`（`kind = "lib"`，纯计算）：SPI 地址字节（bit7=1 读、bit6..1 地址、
//!   bit0=0）、寄存器地址/复位值/位域、命令集（Table 149 p.70）、CRC-A
//!   （poly 0x1021、init 0x6363、低字节先发）、BCC（UID 四字节 XOR）、
//!   REQA/WUPA/ANTICOLL/SELECT/HALT/READ/WRITE 帧、MFAuthent 的 12 字节 FIFO 布局、
//!   PICC 状态机、版本/自检期望表。出处是 NXP MFRC522 Rev 3.9（95 页）、
//!   MF1S50yyX/V1 Rev 3.0（40 页）、MF0ICU1 Rev 3.9（31 页），原件在
//!   `packages/protocol/nxp/mfrc522/vendor/`。
//! * `zhul/mfrc522`（`kind = "driver"`）：初始化序列、SPI 逐字节事务、
//!   REQA/ANTICOLL/SELECT/HALT、MIFARE Classic 认证（LoadKey 12 字节 → MFAuthent）、
//!   读写块、数字自检、有界等待、具名错误。状态由调用方用 `St = u8[32]` 持有，
//!   包静态 RAM = 0。**Crypto1 不实现**（NXP 私有算法）：认证后加解密由 MFRC522
//!   硬件完成，驱动只发明文命令、读状态位；认证后的 HLTA 必须加密（MF1S50 p.6），
//!   驱动**具名拒绝**（`ERR_CRYPTO1`），不发明文帧让卡静默忽略。
//!
//! 本文件一次跑六件事：
//!   ① 协议库自带的 17 个 `test` 块；
//!   ② 驱动包自带的 19 个 `test` 块 + **逐字节 SPI 迹断言**（从 `zl: spi[...]` 的输出里
//!      按顺序抽出 `[S mosi ... | miso ...]`，与手写的期望列表逐条比 —— 计数断言不够，
//!      这里要的是"第 N 个事务发的到底是哪两个字节"）；
//!   ③ 示例 `examples/nfc-mfrc522` 的 8 个 `FakeSpi` 回放断言；
//!   ④ 真机档（`thumbv7m-none-eabi` / `st/stm32f103c8t6`）出 ELF：未定义符号 0 个、
//!      两个包的符号真的链进产物、`zl_state` 装得下 St 32 + Buf 18 + Uid/Key/Block；
//!   ⑤ 有 `llvm-nm` / `llvm-size` 时用外部工具再核一遍（`llvm-nm -u` 必须为空；
//!      `llvm-nm -S` 里**没有任何本包的 `.bss`/`.data` 符号** ⇒ 包静态 RAM = 0），
//!      并把 `.text`/`.data`/`.bss` 的实际数字写进断言消息；
//!   ⑥ 生成物里 SPI 是 9 MHz、三个引脚绑到 PA5/PB12/PB13。
//!
//! **未验证**：真芯片、真模块（RC522 蓝板）、真卡、天线、Crypto1 加密链路 —— 上面的
//! 断言只证明"字节 → SPI 事务 → 寄存器状态机"、"生成物"、"链接产物"三件事；
//! 能不能读到真卡是另一回事（两个包的 SOURCE 都逐条列了未验证项）。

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
        out.lines().take(120).collect::<Vec<_>>().join("\n")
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
    let emit = root.join("target/zl-e2e").join(emit_name);
    std::fs::create_dir_all(emit.parent().expect("父目录")).expect("建目录");
    let (ok, out) = run(
        root,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            emit.to_str().expect("路径"),
            &format!("{example}/src/main.zl"),
        ],
    );
    assert!(ok, "{example} 的真机档应构建成功：\n{out}");
    let elf = root.join("target/zl-build").join(slug).join("app.elf");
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
    // 资源：`zl_state` 里必须真的留出 St(32) + Buf(18) + Uid(4) + Key(6) + Block(16) = 76 字节
    let state_bytes = obj
        .symbol_sizes
        .get("zl_state")
        .copied()
        .unwrap_or_default();
    assert!(
        state_bytes >= 32 + 18 + 4 + 6 + 16,
        "zl_state 只有 {state_bytes} 字节，装不下 St(32) + Buf(18) + Uid(4) + Key(6) + Block(16)"
    );
    let bss = obj
        .sections
        .iter()
        .find(|s| s.name == ".bss")
        .map(|s| s.size)
        .unwrap_or_default();
    assert!(
        bss > 200 && bss < 4096,
        "静态 RAM（.bss）是 {bss} 字节，不在 (200, 4096) 里"
    );
    (std::fs::read_to_string(&emit).expect("读生成的 C"), elf)
}

/// 找 `llvm-nm` / `llvm-size`（与 `driver_lora` 同一条路径策略）。
fn llvm_tool(name: &str) -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from("/opt/homebrew/opt/llvm/bin").join(name),
        PathBuf::from("/usr/local/opt/llvm/bin").join(name),
        PathBuf::from("/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin")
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

// ══ ① 协议库：寄存器 / 帧 / CRC / 状态机 / 自检表 ═════════════════════════
#[test]
fn mfrc522_protocol_package() {
    let root = workspace_root();
    check_pkg(
        &root.join("packages/protocol/nxp/mfrc522"),
        "src/lib.zl",
        17,
        &[
            "SPI 地址字节：读 = 0x80|(reg<<1)、写 = reg<<1，bit0 恒 0；越界 0x3F 之外 ⇒ 0xFF",
            "寄存器表：地址/复位值与 Table 20、p.36–37 一致；xx 的寄存器 reset_defined=false",
            "命令集：Table 149 p.70 的十个命令码；保留的 0101/0110/1001 具名非法",
            "CRC-A：多项式 0x1021、初值 0x6363；123456789 ⇒ 0xA16F（独立 C 实算）",
            "CRC 追加/校验：低字节在前（C0 C1），crc_ok 反向可判；逐字节固定向量",
            "BCC：UID0..UID3 逐字节 XOR；DE AD BE EF ⇒ 22，04 11 22 33 ⇒ 04",
            "REQA/WUPA/ANTICOLL 帧：26h 与 52h 是 1 字节短帧，93h 20h 是 2 字节",
            "SELECT 帧：93h 70h + 4 字节 UID + BCC + CRC = 9 字节；CRC 逐字节固定",
            "HALT/READ/WRITE 帧：50h 00h + CRC；30h+块号+CRC；A0h+块号+CRC 与 16 字节+CRC",
            "auth_fifo：12 字节 = 60h/61h + 块号 + 6 字节密钥 + 4 字节 UID（p.72）",
            "块号：MIFARE Classic 1K 是 64 块（0..63），64/255 具名非法（不夹到 63）",
            "版本：91h = 1.0、92h = 2.0；90h/93h/00h 具名非法；高 4 位是 chiptype 9",
            "PICC 状态机：IDLE→READY1→(SAK cascade)→READY2→ACTIVE→HALT；非法组合 0xFF",
            "定时器：13.56 MHz、td=(2*TP+1)*(reload+1)/13.56M；TP=169/reload=999 ⇒ 25 ms",
            "位域：IRQ/Error/Status2/FIFO/冲突位置逐位对页（p.39–47）",
            "自检期望表：1.0/2.0 首尾四个字节逐字节；长度 64；未知版本 ⇒ 0xFF",
            "常量对照：命令码之外的卡侧命令 95h/50h/30h/A0h/60h/61h 与 Table 9 p.15 一致",
        ],
    );
}

// ══ ② 驱动包：逐字节 SPI 迹（不是只数事务）════════════════════════════════
#[test]
fn mfrc522_driver_package() {
    let root = workspace_root();
    let out = check_pkg(
        &root.join("packages/driver/zhul/mfrc522"),
        "src/lib.zl",
        19,
        &[
            "init：硬复位 100µs+1ms、软复位 0x0F → 等 PowerDown 落 0 → 版本 0x92 → 定时器/调制/天线，12 个事务",
            "init：0x91（1.0 版）也接受；版本 0x00 ⇒ 具名 ERR_BAD_VERSION，只发到读版本",
            "init：PowerDown 一直不落 ⇒ 具名 ERR_TIMEOUT（limit=3，3 次读、不发版本读）",
            "request_a：REQA 0x26 是 7 位短帧（BitFraming 07/87）、ATQA 04 00 ⇒ 0x0004",
            "anticoll：0x93 0x20 收 5 字节，BCC = DE^AD^BE^EF = 0x22；UID 逐字节",
            "anticoll：BCC 0x23 ⇒ 具名 ERR_BAD_BCC（UID 填、BCC 原样留），不是 CRC 错",
            "anticoll：CollErr(0x08) ⇒ 具名 ERR_COLLISION（冲突优先于长度/CRC）",
            "select：93 70 + UID + BCC + CRC、SAK 08 + CRC ⇒ OK；SAK 04 ⇒ 具名 ERR_CASCADE",
            "无卡 vs 超时：TimerIRq+0 字节 ⇒ ERR_NO_CARD；轮询用尽 ⇒ ERR_TIMEOUT（两者分开）",
            "authenticate：12 字节 FIFO（60 04 + 6×FF + UID）、命令 0x0E、MFCrypto1On=1 ⇒ OK",
            "authenticate：ProtocolErr=1 / MFCrypto1On=0 ⇒ 具名 ERR_AUTH；TimerIRq ⇒ ERR_TIMEOUT + 中止",
            "前置状态：未 init/未 select/未认证各自具名，且 0 个新事务（不猜默认状态）",
            "read_block：30h + 块号 + CRC、18 字节响应、CRC 逐字节校验、16 字节块",
            "write_block：两段（A0+块号+CRC → ACK；16 字节+CRC → ACK）；NAK ⇒ 具名 ERR_NAK",
            "halt：50 00 + CRC、ACK ⇒ OK 并清 selected；认证之后 ⇒ 具名 ERR_CRYPTO1（p.6）",
            "越界块号 64 与 255 ⇒ 具名 ERR_BAD_CONFIG、0 事务；class_of 覆盖全部具名码；reset 清 32 字节",
            "self_test：64 字节与 2.0 版表逐字节相同 ⇒ OK（103 个事务），自检后 initialized=false",
            "self_test：第 10 个字节不符 ⇒ 具名 ERR_SELF_TEST（CLS_BAD_DEVICE）",
            "antenna_on/off：0x28 写 0x03/0x00，关场清 selected 与认证标志（卡会复位）",
        ],
    );

    // ① 初始化：12 条事务，逐字节（含软复位 0x0F、PowerDown 轮询、版本 0x37 读）
    let init = trace_between(&out, "[1/19]", "[2/19]");
    assert_trace(
        "init",
        &init,
        &[
            "[S mosi 0x02 0x0F | miso -]",
            "[S mosi 0x82 0x00 | miso 0x00 0x20]",
            "[S mosi 0xEE 0x00 | miso 0x00 0x92]",
            "[S mosi 0x54 0x80 | miso -]",
            "[S mosi 0x56 0xA9 | miso -]",
            "[S mosi 0x58 0x03 | miso -]",
            "[S mosi 0x5A 0xE7 | miso -]",
            "[S mosi 0x2A 0x40 | miso -]",
            "[S mosi 0x22 0x21 | miso -]",
            "[S mosi 0x24 0x00 | miso -]",
            "[S mosi 0x26 0x00 | miso -]",
            "[S mosi 0x28 0x03 | miso -]",
        ],
    );

    // ② REQA：初始化 12 条之后的 12 条；0x26 配 BitFraming 07/87（7 位短帧）
    let req = trace_between(&out, "[4/19]", "[5/19]");
    assert_eq!(req.len(), 12 + 12, "REQA 测试的总事务数");
    assert_trace(
        "request_a",
        &req[12..],
        &[
            "[S mosi 0x02 0x00 | miso -]",
            "[S mosi 0x08 0x7F | miso -]",
            "[S mosi 0x14 0x80 | miso -]",
            "[S mosi 0x12 0x26 | miso -]",
            "[S mosi 0x1A 0x07 | miso -]",
            "[S mosi 0x02 0x0C | miso -]",
            "[S mosi 0x1A 0x87 | miso -]",
            "[S mosi 0x88 0x00 | miso 0x00 0x30]",
            "[S mosi 0x8C 0x00 | miso 0x00 0x00]",
            "[S mosi 0x94 0x00 | miso 0x00 0x02]",
            "[S mosi 0x92 0x00 | miso 0x00 0x04]",
            "[S mosi 0x92 0x00 | miso 0x00 0x00]",
        ],
    );

    // ③ ANTICOLL：0x93 0x20 + 5 字节（UID + BCC），BCC 在第 5 个 FIFO 字节
    let anticoll = trace_between(&out, "[5/19]", "[6/19]");
    assert_eq!(anticoll.len(), 12 + 16, "anticoll 测试的总事务数");
    assert_trace(
        "anticoll",
        &anticoll[12..],
        &[
            "[S mosi 0x02 0x00 | miso -]",
            "[S mosi 0x08 0x7F | miso -]",
            "[S mosi 0x14 0x80 | miso -]",
            "[S mosi 0x12 0x93 | miso -]",
            "[S mosi 0x12 0x20 | miso -]",
            "[S mosi 0x1A 0x00 | miso -]",
            "[S mosi 0x02 0x0C | miso -]",
            "[S mosi 0x1A 0x80 | miso -]",
            "[S mosi 0x88 0x00 | miso 0x00 0x30]",
            "[S mosi 0x8C 0x00 | miso 0x00 0x00]",
            "[S mosi 0x94 0x00 | miso 0x00 0x05]",
            "[S mosi 0x92 0x00 | miso 0x00 0xDE]",
            "[S mosi 0x92 0x00 | miso 0x00 0xAD]",
            "[S mosi 0x92 0x00 | miso 0x00 0xBE]",
            "[S mosi 0x92 0x00 | miso 0x00 0xEF]",
            "[S mosi 0x92 0x00 | miso 0x00 0x22]",
        ],
    );

    // ④ SELECT：93 70 DE AD BE EF 22 14 31（BCC=22，CRC=0x3114 低字节 14 在前）
    let sel = trace_between(&out, "[8/19]", "[9/19]");
    assert!(
        sel.len() >= 12 + 21,
        "select 测试的事务数不够：{}",
        sel.len()
    );
    assert_trace(
        "select",
        &sel[12..33],
        &[
            "[S mosi 0x02 0x00 | miso -]",
            "[S mosi 0x08 0x7F | miso -]",
            "[S mosi 0x14 0x80 | miso -]",
            "[S mosi 0x12 0x93 | miso -]",
            "[S mosi 0x12 0x70 | miso -]",
            "[S mosi 0x12 0xDE | miso -]",
            "[S mosi 0x12 0xAD | miso -]",
            "[S mosi 0x12 0xBE | miso -]",
            "[S mosi 0x12 0xEF | miso -]",
            "[S mosi 0x12 0x22 | miso -]",
            "[S mosi 0x12 0x14 | miso -]",
            "[S mosi 0x12 0x31 | miso -]",
            "[S mosi 0x1A 0x00 | miso -]",
            "[S mosi 0x02 0x0C | miso -]",
            "[S mosi 0x1A 0x80 | miso -]",
            "[S mosi 0x88 0x00 | miso 0x00 0x30]",
            "[S mosi 0x8C 0x00 | miso 0x00 0x00]",
            "[S mosi 0x94 0x00 | miso 0x00 0x03]",
            "[S mosi 0x92 0x00 | miso 0x00 0x08]",
            "[S mosi 0x92 0x00 | miso 0x00 0xCD]",
            "[S mosi 0x92 0x00 | miso 0x00 0xBE]",
        ],
    );

    // ⑤ 认证：12 字节 FIFO 逐字节（60 04 + 6×FF + DE AD BE EF）+ 命令 0x0E + 状态位
    let auth = trace_between(&out, "[10/19]", "[11/19]");
    assert_eq!(auth.len(), 12 + 21 + 19, "认证测试的总事务数");
    assert_trace(
        "authenticate",
        &auth[33..],
        &[
            "[S mosi 0x02 0x00 | miso -]",
            "[S mosi 0x08 0x7F | miso -]",
            "[S mosi 0x14 0x80 | miso -]",
            "[S mosi 0x12 0x60 | miso -]",
            "[S mosi 0x12 0x04 | miso -]",
            "[S mosi 0x12 0xFF | miso -]",
            "[S mosi 0x12 0xFF | miso -]",
            "[S mosi 0x12 0xFF | miso -]",
            "[S mosi 0x12 0xFF | miso -]",
            "[S mosi 0x12 0xFF | miso -]",
            "[S mosi 0x12 0xFF | miso -]",
            "[S mosi 0x12 0xDE | miso -]",
            "[S mosi 0x12 0xAD | miso -]",
            "[S mosi 0x12 0xBE | miso -]",
            "[S mosi 0x12 0xEF | miso -]",
            "[S mosi 0x02 0x0E | miso -]",
            "[S mosi 0x88 0x00 | miso 0x00 0x10]",
            "[S mosi 0x90 0x00 | miso 0x00 0x08]",
            "[S mosi 0x8C 0x00 | miso 0x00 0x00]",
        ],
    );

    // ⑥ 读块：30 04 AD 47（CRC 0x47AD）+ 18 字节响应（16 数据 + CRC 01 64）
    let read = trace_between(&out, "[13/19]", "[14/19]");
    assert_eq!(read.len(), 12 + 21 + 19 + 31, "读块测试的总事务数");
    assert_trace(
        "read_block",
        &read[52..62],
        &[
            "[S mosi 0x02 0x00 | miso -]",
            "[S mosi 0x08 0x7F | miso -]",
            "[S mosi 0x14 0x80 | miso -]",
            "[S mosi 0x12 0x30 | miso -]",
            "[S mosi 0x12 0x04 | miso -]",
            "[S mosi 0x12 0xAD | miso -]",
            "[S mosi 0x12 0x47 | miso -]",
            "[S mosi 0x1A 0x00 | miso -]",
            "[S mosi 0x02 0x0C | miso -]",
            "[S mosi 0x1A 0x80 | miso -]",
        ],
    );
    assert_eq!(
        read[62 + 3],
        "[S mosi 0x92 0x00 | miso 0x00 0x00]",
        "读块的第 1 个数据字节"
    );
    assert_eq!(
        read[81],
        "[S mosi 0x92 0x00 | miso 0x00 0x01]", // CRC 低字节
        "读块响应的 CRC 低字节"
    );
    assert_eq!(
        read[82],
        "[S mosi 0x92 0x00 | miso 0x00 0x64]", // CRC 高字节
        "读块响应的 CRC 高字节"
    );

    // ⑦ 写块：两段；A0 04 46 5F（CRC 0x5F46）+ 16 字节 00..FF（有 01 64 结尾）
    let write = trace_between(&out, "[14/19]", "[15/19]");
    assert!(
        write.len() >= 52 + 14 + 28,
        "写块测试的事务数不够：{}",
        write.len()
    );
    assert_trace(
        "write_block 第一段",
        &write[52..66],
        &[
            "[S mosi 0x02 0x00 | miso -]",
            "[S mosi 0x08 0x7F | miso -]",
            "[S mosi 0x14 0x80 | miso -]",
            "[S mosi 0x12 0xA0 | miso -]",
            "[S mosi 0x12 0x04 | miso -]",
            "[S mosi 0x12 0x46 | miso -]",
            "[S mosi 0x12 0x5F | miso -]",
            "[S mosi 0x1A 0x00 | miso -]",
            "[S mosi 0x02 0x0C | miso -]",
            "[S mosi 0x1A 0x80 | miso -]",
            "[S mosi 0x88 0x00 | miso 0x00 0x30]",
            "[S mosi 0x8C 0x00 | miso 0x00 0x00]",
            "[S mosi 0x94 0x00 | miso 0x00 0x01]",
            "[S mosi 0x92 0x00 | miso 0x00 0x0A]",
        ],
    );
    // 第二段 = 16 字节数据 + CRC（0x6401 ⇒ 01 64），最后读回 ACK 0x0A
    assert_eq!(
        write[69], "[S mosi 0x12 0x00 | miso -]",
        "第二段第 1 个数据字节"
    );
    assert_eq!(
        write[70], "[S mosi 0x12 0x11 | miso -]",
        "第二段第 2 个数据字节"
    );
    assert_eq!(
        write[84], "[S mosi 0x12 0xFF | miso -]",
        "第二段第 16 个数据字节"
    );
    assert_eq!(
        write[85], "[S mosi 0x12 0xCF | miso -]",
        "第二段 CRC 低字节"
    );
    assert_eq!(
        write[86], "[S mosi 0x12 0x88 | miso -]",
        "第二段 CRC 高字节"
    );
    assert_eq!(
        write[93], "[S mosi 0x92 0x00 | miso 0x00 0x0A]",
        "写块第二段的 ACK"
    );

    // ⑧ HALT：50 00 03 0C（CRC 0x0C03）+ ACK
    let halt = trace_between(&out, "[15/19]", "[16/19]");
    assert!(
        halt.len() >= 12 + 21 + 14,
        "HALT 测试的事务数不够：{}",
        halt.len()
    );
    assert_trace(
        "halt",
        &halt[33..47],
        &[
            "[S mosi 0x02 0x00 | miso -]",
            "[S mosi 0x08 0x7F | miso -]",
            "[S mosi 0x14 0x80 | miso -]",
            "[S mosi 0x12 0x50 | miso -]",
            "[S mosi 0x12 0x00 | miso -]",
            "[S mosi 0x12 0x03 | miso -]",
            "[S mosi 0x12 0x0C | miso -]",
            "[S mosi 0x1A 0x00 | miso -]",
            "[S mosi 0x02 0x0C | miso -]",
            "[S mosi 0x1A 0x80 | miso -]",
            "[S mosi 0x88 0x00 | miso 0x00 0x30]",
            "[S mosi 0x8C 0x00 | miso 0x00 0x00]",
            "[S mosi 0x94 0x00 | miso 0x00 0x01]",
            "[S mosi 0x92 0x00 | miso 0x00 0x0A]",
        ],
    );
}

// ══ ③ 示例：FakeSpi 回放（完整流程 + 五类具名失败）════════════════════════
#[test]
fn nfc_example_fake_spi_replay() {
    let root = workspace_root();
    check_pkg(
        &root.join("examples/nfc-mfrc522"),
        "src/main.zl",
        8,
        &[
            "初始化 + 完整流程：版本 0x92、ATQA 0x0004、UID DEADBEEF、SAK 08、认证成功、读块 4",
            "没卡：REQA 的 TimerIRq + 0 字节 ⇒ 具名 ERR_NO_CARD，no_card 加一，其余计数不动",
            "BCC 错：ANTICOLL 第 5 字节 0x23 ⇒ 具名 ERR_BAD_BCC，bcc_bad 加一、不认证",
            "冲突：ANTICOLL 的 CollErr(0x08) ⇒ 具名 ERR_COLLISION，collisions 加一",
            "认证失败：Status2=0、ProtocolErr=1 ⇒ 具名 ERR_AUTH，auth_fail 加一、cards 不动",
            "cascade 卡：SAK 04h ⇒ 具名 ERR_CASCADE（本驱动只做 CL1 的 4 字节 UID）",
            "认证后 HALT：HLTA 必须加密（p.6）⇒ 本驱动具名 ERR_CRYPTO1，0 个事务",
            "块号越界：64 不是 1K 卡的块 ⇒ 认证前就具名 ERR_BAD_CONFIG，0 个新事务",
        ],
    );
}

// ══ ④ 真机档 ELF：未定义符号 0 个 + 两个包的符号真的链进去 ═══════════════
#[test]
fn nfc_example_real_machine_elf() {
    let root = workspace_root();
    let (text, elf) = build_elf(
        &root,
        "examples/nfc-mfrc522",
        "thumbv7m-debug-src-main",
        "nfc-mfrc522.c",
        &[
            "zl_fn_zhul_mfrc522__init",
            "zl_fn_zhul_mfrc522__request_a",
            "zl_fn_zhul_mfrc522__anticoll",
            "zl_fn_zhul_mfrc522__select",
            "zl_fn_zhul_mfrc522__authenticate",
            "zl_fn_zhul_mfrc522__read_block",
            "zl_fn_zhul_mfrc522__antenna_off",
            "zl_fn_nxp_mfrc522__frame_select",
            "zl_fn_nxp_mfrc522__crc_a",
            "zl_fn_nxp_mfrc522__auth_fifo",
        ],
    );
    // 生成物里要有初始化/读卡的调用点、SPI 9 MHz、正确的引脚表
    assert!(
        text.contains("zl_fn_zhul_mfrc522__init("),
        "生成的 C 里没有 mfrc522.init 的调用：\n{text}"
    );
    assert!(
        text.contains("zl_fn_zhul_mfrc522__authenticate("),
        "生成的 C 里没有 authenticate 的调用：\n{text}"
    );
    assert!(
        text.contains("zl_fn_zhul_mfrc522__read_block("),
        "生成的 C 里没有 read_block 的调用：\n{text}"
    );
    assert!(
        text.contains("9000000u, /* bus */"),
        "生成的 C 里 SPI 频率不是 9 MHz：\n{text}"
    );
    // 引脚表：PA5=SCK(0,5)、PB12=CS(1,12)、PB13=RST(1,13)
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

// ══ ⑤ 体积/内存：把数字写出来，并**直接断言包静态 RAM = 0** ═════════════
#[test]
fn nfc_runtime_footprint() {
    let root = workspace_root();
    let (_, elf) = build_elf(
        &root,
        "examples/nfc-mfrc522",
        "thumbv7m-debug-src-main",
        "nfc-mfrc522.c",
        &["zl_fn_zhul_mfrc522__init"],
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
            name.starts_with("zl_fn_zhul_mfrc522__") || name.starts_with("zl_fn_nxp_mfrc522__")
        })
        .map(|(_, size)| *size)
        .sum();
    let state = obj.symbol_sizes.get("zl_state").copied().unwrap_or(0);
    eprintln!(
        "nfc-mfrc522 真机档（debug，st/stm32f103c8t6）：.text={text} .data={data} .bss={bss}；\
         两个包的函数合计 {pkg_code} B；zl_state={state}B"
    );
    // 外部工具：`llvm-size` 的三列必须与 ELF 段一致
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
                // llvm-size 的 text 列 = .text + .isr_vector（与 `zl build` 的 Flash 口径一致）
                let isr = sec(".isr_vector");
                assert_eq!(
                    cols[0],
                    (text + isr).to_string(),
                    "llvm-size 的 text 与 .text+.isr_vector 不一致：{line}"
                );
                assert_eq!(
                    cols[1],
                    data.to_string(),
                    "llvm-size 的 data 与 ELF .data 不一致：{line}"
                );
                assert_eq!(
                    cols[2],
                    bss.to_string(),
                    "llvm-size 的 bss 与 ELF .bss 不一致：{line}"
                );
            }
        }
        None => eprintln!("跳过 llvm-size：本机没有 llvm-size"),
    }
    // **包静态 RAM = 0** 的直接断言：`llvm-nm -S` 里没有任何 `zhul_mfrc522` /
    // `nxp_mfrc522` 的 `.bss`/`.data` 符号（包自己的符号只应是 `t`/`T` 的函数）。
    // `zl_state` 是调用方的，不是包的；`.data` 里那 104 字节是 `zl_state` 的非零初值
    // （`block_no = 4`），不算包的静态 RAM。
    match llvm_tool("llvm-nm") {
        Some(tool) => {
            let out = tool_output(&tool, &["-S", elf.to_str().expect("路径")]);
            let mut pkg_ram: Vec<String> = Vec::new();
            for line in out.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 4 {
                    let kind = cols[2];
                    let name = cols[3];
                    if (kind == "b" || kind == "B" || kind == "d" || kind == "D")
                        && (name.starts_with("zhul_mfrc522") || name.starts_with("nxp_mfrc522"))
                    {
                        pkg_ram.push(line.to_string());
                    }
                }
            }
            assert!(
                pkg_ram.is_empty(),
                "包的静态 RAM 不为 0，扫到这些符号：{pkg_ram:#?}"
            );
            eprintln!(
                "llvm-nm -S：没有任何 zhul_mfrc522* / nxp_mfrc522* 的 .bss/.data 符号（包静态 RAM 0）"
            );
        }
        None => eprintln!("跳过 llvm-nm -S：本机没有 llvm-nm"),
    }
    // 断言（都不是"存在性"断言，而是有上下界的判据）：
    assert!(text > 4096, ".text 只有 {text} B —— 驱动的主体代码没进去");
    assert!(
        data >= 76,
        ".data 只有 {data} B，装不下 zl_state（St 32 + Buf 18 + Uid/Key/Block 26）"
    );
    assert!(
        bss > 200 && bss < 4096,
        "静态 RAM {bss} B 不在 (200, 4096) 里"
    );
    assert!(
        (76..256).contains(&state),
        "zl_state 应为 76..255 B（St+Buf+Uid+Key+Block+计数），实际 {state}"
    );
    assert!(
        pkg_code > 4096,
        "两个包合计只有 {pkg_code} B，说明大部分收发路径被优化掉了（debug 档不该这样）"
    );
}
