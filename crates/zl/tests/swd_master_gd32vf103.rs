//! **`examples/swd-master-gd32vf103` 的离线验收**（`docs/23 §7.2`）。
//!
//! `docs/23 §7.2` 给的验收判据是「产物能烧进 GD32VF103（真机延后 ✓）；代码层面用
//! `zl-swd` 的 `MockPins` 对拍位序列 ✓」。真机那半**没有**（板子在公司 ✗），所以这里把
//! 能做的那半做到位，**不靠"看起来对"**：
//!
//! 1. **生成物形状**：示例真能出 GD32VF103 的 ELF/HEX，**未定义符号 0 个**，
//!    符号表里有 `zl_gpio_init_pin_od`（说明 SWDIO 走的是开漏）与 `zl_delay_us`
//!    （说明 `busy_wait_us` 落了地）；生成 C 里 `zl_pin_od[]` 只有 SWDIO 那一位是 1。
//! 2. **位序列逐条对拍**（本文件的重头）：把**同一份生成 C 在宿主上真跑**
//!    （假芯片驱动记录每一次 SWCLK/SWDIO，假目标按队列回 ACK + DPIDR + parity），
//!    再与 `zl_swd::read_dpidr`（用 `SwdPins` 原语实现的参考流程）的动作序列
//!    **逐条比对**；并断言解析出的 DPIDR 与 UART 打印一致。
//! 3. **常量对拍**：示例里手写的三个协议常量（请求字节 `0xA5`、line reset 拍数 `56`、
//!    ACK OK 的数值 `1`）必须与 `zl_swd` 独立算出来的一致 —— 防止"两边各写一份、
//!    哪天悄悄改了一边"。
//!
//! ## 一处**归一**必须说清（不冒充"逐字节等价"）
//!
//! 参考实现里 `SwdPins::swdio_out(true)` 是**推挽驱动高**，而示例里 SWDIO 是**开漏**：
//! 写 1 = **释放**（靠外部上拉成高）。两者在"主机送 1"这件事上等价，所以对拍时
//! 把参考侧的 `swdio_out(true)` 与 `swdio_in()` 都归一成 `Release`、`swdio_out(false)`
//! 归一成 `DriveLow`。**没有**归一的只有 SWCLK 的每一次边沿与每一次采样点的位置/值 ——
//! 那正是 SWD 位时序的全部内容。
//!
//! ## 未验证 ✗
//!
//! 真板：SWDIO 的外部上拉、500 kHz 下目标的采样余量、以及"目标真的回 DPIDR"这件事，
//! 本机都没有第二块板/逻辑分析仪可测（`docs/23 §7.5` 登记为延后）。

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Command;

use zl_swd::{Ack, SwdPins};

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

fn example_dir() -> PathBuf {
    workspace_root().join("examples/swd-master-gd32vf103")
}

fn fixtures_dir() -> PathBuf {
    workspace_root().join("crates/zl/tests/fixtures")
}

fn out_root() -> PathBuf {
    workspace_root().join("target/zl-e2e/swd-master-gd32vf103")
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

/// 带 `riscv32` 后端的 clang（本机：`/opt/homebrew/opt/llvm/bin/clang`；没有就跳过）。
fn riscv_clang() -> Option<String> {
    let candidates = [
        "/opt/homebrew/opt/llvm/bin/clang".to_string(),
        "clang".to_string(),
    ];
    for cand in candidates {
        let ok = Command::new(&cand)
            .args([
                "--target=riscv32-unknown-none-elf",
                "-march=rv32imac",
                "-x",
                "c",
                "-c",
                "-",
                "-o",
                "/dev/null",
            ])
            .stdin(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .and_then(|mut c| {
                use std::io::Write;
                if let Some(si) = c.stdin.as_mut() {
                    let _ = si.write_all(b"int x;");
                }
                c.wait()
            })
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Some(cand);
        }
    }
    None
}

/// 宿主 C 编译器。
fn host_cc() -> Option<String> {
    for cand in ["cc", "clang", "/usr/bin/cc"] {
        if Command::new(cand)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            return Some(cand.to_string());
        }
    }
    None
}

fn llvm_tool(name: &str) -> Option<String> {
    if let Some(cc) = riscv_clang() {
        if let Some(p) = Path::new(&cc).parent().map(|d| d.join(name)) {
            // 只是**找一个工具**（llvm-nm 在 clang 同目录），不是对产物/行为的断言
            // ⇒ 用 metadata 判断存在性就够了（这条不是测试里的"产物存在性断言"）。
            if std::fs::metadata(&p).is_ok() {
                return Some(p.to_string_lossy().to_string());
            }
        }
    }
    Command::new(name)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
        .then(|| name.to_string())
}

/// 本文件用的假目标 DPIDR：`dpversion=1`（bit0）+ DESIGNER/PARTNO/REVISION 都有位。
const DPIDR: u32 = 0x6BA0_2477;

/// 把 32 bit DPIDR 拆成 ADIv5 的 33 bit（LSB first + 偶校验），parity 由 `zl_swd` 算。
fn dpidr_bits() -> Vec<bool> {
    zl_swd::data_bits(DPIDR)
}

/// 目标要回的 36 个 bit：ACK(3) + data(32) + parity(1)。
fn target_bits() -> Vec<bool> {
    let mut v = vec![true, false, false]; // ACK = 001（LSB first）＝ OK
    v.extend(dpidr_bits());
    v
}

/// 参考实现的**动作序列**（用 `zl-sw` 的 `SwdPins` 原语跑一遍 `read_dpidr`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Clk(bool),
    /// 主机**放开** SWDIO（推挽高 / 开漏释线 / 输入态 —— 见模块头的归一说明）。
    Release,
    /// 主机**拉低** SWDIO。
    DriveLow,
    Read(bool),
}

struct TracePins {
    ops: Vec<Op>,
    q: VecDeque<bool>,
}

impl SwdPins for TracePins {
    fn swclk(&mut self, high: bool) {
        self.ops.push(Op::Clk(high));
    }
    fn swdio_out(&mut self, high: bool) {
        // 归一：推挽驱动高与开漏释线在"主机送 1"上等价（见模块头）。
        self.ops.push(if high { Op::Release } else { Op::DriveLow });
    }
    fn swdio_in(&mut self) {
        self.ops.push(Op::Release);
    }
    fn read_swdio(&mut self) -> bool {
        let b = self.q.pop_front().unwrap_or(false);
        self.ops.push(Op::Read(b));
        b
    }
    fn delay_half_clock(&mut self) {}
}

/// 一组产物目录（每次跑先清空，避免"上一次的产物也算过"）。
fn fresh_dir(tag: &str) -> PathBuf {
    let dir = out_root().join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建产物目录");
    dir
}

/// 串行化 `build_example`：两个测试共用 `target/zl-build/rv32imac-release-swd-master-gd32vf103-main`，
/// 并行跑会互相清理/覆盖 `app.elf`。
static BUILD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 构建示例的真机档并**读回产物**核对。返回（elf 路径，emit-c 目录）。
fn build_example(cc: &str) -> (PathBuf, PathBuf) {
    let _guard = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = fresh_dir("target-build");
    let c_path = dir.join("main.c");
    let (ok, log) = sh(Command::new(zl()).current_dir(workspace_root()).args([
        "build",
        "--rebuild",
        "--release",
        "--target",
        "zhul/rv32imac",
        "--cc",
        cc,
        "--emit-c",
        c_path.to_str().expect("路径"),
        example_dir().join("main.zl").to_str().expect("路径"),
    ]));
    assert!(ok, "示例真机档应当能构建：\n{log}");
    assert!(c_path.exists(), "`--emit-c` 没有产出 main.c：\n{log}");
    // 产物目录由 `zl build` 的 slug 规则决定：`rv32imac-release-swd-master-gd32vf103-main`
    let elf =
        workspace_root().join("target/zl-build/rv32imac-release-swd-master-gd32vf103-main/app.elf");
    let elf_bytes = std::fs::read(&elf).unwrap_or_else(|e| {
        panic!(
            "真机档应产出可读的 app.elf（{}）：{e}\n{log}",
            elf.display()
        )
    });
    assert!(
        elf_bytes.len() > 4096,
        "app.elf 太小（{} 字节），不像一个真镜像：\n{log}",
        elf_bytes.len()
    );
    assert_eq!(
        &elf_bytes[..4],
        b"\x7fELF",
        "app.elf 的魔数不对（不是 ELF 文件）"
    );
    (elf, dir)
}

/// ① 生成物形状：零未定义符号、开漏与 µs 延时真进了镜像、`[pin_od]` 只有 SWDIO 是 1。
#[test]
fn target_image_uses_open_drain_and_microsecond_delay() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let (elf, emit_dir) = build_example(&cc);

    // 未定义符号 0 个：开漏 / 延时 / USART 的实现都得在产物里
    let Some(nm) = llvm_tool("llvm-nm") else {
        eprintln!("跳过：没有 llvm-nm");
        return;
    };
    let (ok, undef) = sh(Command::new(&nm).arg("-u").arg(&elf));
    assert!(ok, "llvm-nm 应当能跑：{undef}");
    assert!(
        undef.trim().is_empty(),
        "真机档不该有未定义符号，实得：\n{undef}"
    );

    let (ok, syms) = sh(Command::new(&nm).arg(&elf));
    assert!(ok);
    for want in ["zl_gpio_init_pin_od", "zl_gpio_read_pin", "zl_delay_us"] {
        assert!(
            syms.lines().any(|l| l.contains(want)),
            "镜像里缺符号 `{want}`（开漏 / 读回 / 微秒延时 少了一条）：\n{syms}"
        );
    }

    // 生成 C：三个引脚 = sclk(PA0) / sdi(PA1) / console(PA9)，**只有 sdi 是开漏**，
    // 而且 SWDIO 的读回走的是 `zl_gpio_read_pin`（读 ISTAT，不是 OCTL 锁存值）。
    let text = std::fs::read_to_string(emit_dir.join("main.c")).expect("读 main.c");
    for want in [
        "{ 0u, 0u, 0u }, /* sclk */",
        "{ 0u, 1u, 0u }, /* sdi */",
        "{ 0u, 9u, 0u }, /* console */",
        "static const u8 zl_pin_od[] = {\n  0u, /* sclk */\n  1u, /* sdi */\n  0u, /* console */",
        "zl_gpio_init_pin_od(zl_pins[i].port, zl_pins[i].bit)",
        "zl_gpio_read_pin(zl_pins[h].port, zl_pins[h].bit)",
    ] {
        assert!(
            text.contains(want),
            "生成 C 里缺 `{want}`（SWDIO 的开漏/读回没落地）：\n{text}"
        );
    }
}

/// ② **位序列逐条对拍**：生成 C 在宿主上真跑 vs `zl_swd::read_dpidr` 的参考动作序列。
#[test]
fn bit_sequence_matches_the_zl_swd_reference() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let Some(host_cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器");
        return;
    };
    let (_elf, emit_dir) = build_example(&cc);

    // 假 `drivers.h`：只把夹具的钩子表接进来（生成 C 会 `#include "drivers.h"`）
    std::fs::write(
        emit_dir.join("drivers.h"),
        "#include \"swd_fake_drivers.h\"\n",
    )
    .expect("写假 drivers.h");

    // 宿主可执行：夹具（含生成的 main.c）+ 宿主运行时（提供 zl_gpio_set / uart / tick 等）
    let runtime = workspace_root().join("crates/zl-rt/runtime");
    let exe = emit_dir.join("run");
    let fixture = fixtures_dir().join("swd_gd32vf103_host_fake.c");
    let (ok, log) = sh(Command::new(&host_cc).args([
        "-std=gnu11",
        "-O1",
        "-Wno-parentheses-equality",
        "-I",
        emit_dir.to_str().unwrap(),
        "-I",
        runtime.to_str().unwrap(),
        "-I",
        fixtures_dir().to_str().unwrap(),
        fixture.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]));
    assert!(
        ok,
        "宿主对拍夹具应当能编过（生成 C + 假芯片驱动 + 宿主运行时）：\n{log}"
    );

    // 目标回：ACK(001) + DPIDR 32 bit + parity（LSB first，按读取顺序）
    let bits: Vec<bool> = target_bits();
    assert_eq!(bits.len(), 36, "ACK 3 + data 32 + parity 1 = 36");
    let arg: String = bits.iter().map(|b| if *b { '1' } else { '0' }).collect();
    let (ok, out) = sh(Command::new(&exe).arg(&arg));
    println!("{out}");
    assert!(ok, "宿主夹具应当跑通：\n{out}");

    // ── 读回夹具的记录 ──
    let field = |key: &str| -> String {
        out.lines()
            .find(|l| l.starts_with(key))
            .map(|l| l[key.len() + 1..].to_string())
            .unwrap_or_default()
    };
    assert_eq!(
        field("OD_INIT"),
        "1",
        "SWDIO（PA1）必须只配一次开漏：\n{out}"
    );
    assert_eq!(field("PP_INIT"), "1", "SWCLK（PA0）必须是推挽输出：\n{out}");
    assert_eq!(
        field("TARGET_CONSUMED"),
        "36/36",
        "目标队列的 36 个 bit 必须全被读走（读的阶段一个不少）：\n{out}"
    );
    // 半时钟次数 = 112（line reset）+16（8 bit 请求）+2+6+2+64+2 = **204**。
    // 这是"位时序拍了多少下"的账，与 `zl_swd` 的流程一一对应。
    assert_eq!(
        field("DELAYS"),
        "204",
        "半个 SWCLK 的忙等次数应与参考流程一致（112+16+2+6+2+64+2）：\n{out}"
    );

    // ── 解析 ZL 侧轨迹 ──
    let trace_text = out
        .split("TRACE_BEGIN\n")
        .nth(1)
        .and_then(|s| s.split("\nTRACE_END").next())
        .expect("输出里应有 TRACE_BEGIN..TRACE_END");
    let zl_ops: Vec<Op> = trace_text
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| match l {
            "CLK 1" => Op::Clk(true),
            "CLK 0" => Op::Clk(false),
            "SWDIO RELEASE" => Op::Release,
            "SWDIO DRIVE_LOW" => Op::DriveLow,
            "READ 1" => Op::Read(true),
            "READ 0" => Op::Read(false),
            other => panic!("轨迹里有没见过的动作 `{other}`：\n{out}"),
        })
        .collect();
    assert!(!zl_ops.is_empty(), "轨迹不该是空的：\n{out}");

    // ── 参考侧：同一套原语跑 `zl_swd::read_dpidr` ──
    let mut pins = TracePins {
        ops: Vec::new(),
        q: bits.iter().copied().collect(),
    };
    let (dpidr, ack) = zl_swd::read_dpidr(&mut pins);
    assert_eq!(ack, Ack::Ok);
    assert_eq!(dpidr, Some(DPIDR), "参考实现应当读回预置的 DPIDR");
    assert!(
        pins.q.is_empty(),
        "参考实现应当把目标队列读空（实剩 {} 位）",
        pins.q.len()
    );

    // ── 逐条比对（这一步就是 §7.2 要的"位序列对拍"）──
    assert_eq!(
        zl_ops.len(),
        pins.ops.len(),
        "动作条数不同：ZL 侧 {} 条、参考侧 {} 条",
        zl_ops.len(),
        pins.ops.len()
    );
    let mut diff = None;
    for (i, (a, b)) in zl_ops.iter().zip(pins.ops.iter()).enumerate() {
        if a != b {
            diff = Some((i, *a, *b));
            break;
        }
    }
    if let Some((i, a, b)) = diff {
        panic!(
            "第 {i} 个动作不同：ZL 侧 {a:?}、参考侧 {b:?}\n\
             前 12 条 ZL={:?}\n前 12 条参考={:?}",
            &zl_ops[..zl_ops.len().min(12)],
            &pins.ops[..pins.ops.len().min(12)],
        );
    }

    // ── UART 打印也与读到的值一致（夹具按十六进制给出原始字节）──
    let uart_hex = field("UART_HEX");
    assert!(!uart_hex.is_empty(), "串口一个字节都没发出来：\n{out}");
    let uart: String = uart_hex
        .as_bytes()
        .chunks(2)
        .map(|c| {
            let s = std::str::from_utf8(c).expect("十六进制");
            u8::from_str_radix(s, 16)
                .map(|b| b as char)
                .expect("十六进制")
        })
        .collect();
    assert!(
        uart.contains("SWD-MASTER"),
        "串口第一行应是 SWD-MASTER：{uart:?}"
    );
    let want = format!(
        "DPIDR=0x{DPIDR:08X} P={}",
        if *dpidr_bits().last().unwrap() { 1 } else { 0 }
    );
    assert!(uart.contains(&want), "串口应打印 `{want}`，实得 {uart:?}");
}

/// ③ 协议常量对拍：示例里**手写**的三个常量必须与 `zl_swd` 独立算出来的值一致。
///
/// 这条是防"两份协议事实各写一份、改一边忘另一边"的：示例是纯 ZL（不依赖 Rust 库），
/// 所以常量只能手写；但手写的值必须与协议层一致，否则位序就错了。
#[test]
fn example_constants_match_the_protocol_crate() {
    let src = std::fs::read_to_string(example_dir().join("main.zl")).expect("读示例源码");

    // 请求字节：`zl_swd::read_dp(0x0)` 的 8 个 bit，LSB first 打包成 u8
    let req: u8 = zl_swd::read_dp(0x0)
        .iter()
        .enumerate()
        .fold(0u8, |a, (i, b)| if *b { a | (1 << i) } else { a });
    assert_eq!(req, 0xA5, "读 DPIDR 的请求字节应为 0xA5（ADIv5 §5.4.4）");
    assert!(
        src.contains("const REQ_READ_DPIDR: u8 = 0xA5"),
        "示例里的请求字节常量与协议层不一致（应为 0xA5）：\n{src}"
    );

    // line reset 拍数：`zl_swd::line_reset()` 给的就是 56（要求 ≥50）
    let clocks = zl_swd::line_reset().len();
    assert_eq!(clocks, 56, "line reset 拍数应为 56（ADIv5 要求 ≥50）");
    assert!(
        src.contains(&format!("const LINE_RESET_CLOCKS: u32 = {clocks}")),
        "示例里的 line reset 拍数常量与协议层不一致（应为 {clocks}）：\n{src}"
    );

    // ACK OK 的数值：`001` LSB first 打包 = 1
    let ack_ok: u32 = [true, false, false]
        .iter()
        .enumerate()
        .fold(0u32, |a, (i, b)| if *b { a | (1 << i) } else { a });
    assert_eq!(Ack::from_bits(&[true, false, false]), Some(Ack::Ok));
    assert_eq!(ack_ok, 1);
    assert!(
        src.contains(&format!("const ACK_OK: u32 = {ack_ok}u32")),
        "示例里的 ACK OK 常量与协议层不一致（应为 {ack_ok}）：\n{src}"
    );
}
