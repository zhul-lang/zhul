//! **GD32VF103CBT6 的 USART0（TX=PA9 / RX=PA10，8N1）**：寄存器序列、波特率编码、
//! 时钟使能位、以及 `examples/gd32vf103-hello` 的端到端产物。
//!
//! 为什么要有这一条：这块真板**没有原理图、没有 SWD**，串口是唯一可观测的输出；
//! 而在本轮之前芯片包**根本没有 UART 驱动**（`chip.pa9` 只有 `Gpio.Output` / `Gpio.Input`，
//! 绑 `Uart` 就是链接期缺符号）⇒ 烧进去的程序只能靠"灯/万用表"，失败时无从二分。
//! 但在动真板之前，先得把"驱动写得对不对"变成**宿主上能重复跑**的断言：
//!
//! 1. `fake_usart0_proves_the_register_sequence`：把芯片包的 `registers.c`（**真源码，
//!    一行未改**）编进宿主夹具 `tests/fixtures/hal_gd32vf103_fake.c` —— 后者的
//!    `ZL_RCU` / `ZL_GPIOA` / `ZL_USART0` 指向假内存。夹具跑 **34 条**断言并打印
//!    `PASS/FAIL`：①PA9 的 4 位 = 0xB、PA10 = 0x4（UM §7.5.1 p.111-113）；
//!    ②`RCU_APB2EN` 的 USART0EN = bit14（§5.3.7 p.82）；③`BAUD` = 0x45
//!    （8MHz/115200，§16.3.2 p.312 + §16.4.3 p.327）；④发一个字节 ⇒ `DATA` = 该字节；
//!    ⑤TBE=0 时**不写 DATA** 且点名停机（"先等 TBE"的直接证据）；⑥TBE 永不来 ⇒
//!    **有界**（< 5 s）点名停机，不是死等；另有 TC/RX/错误位/改波特率/非法参数的路径。
//! 2. `baud_math_matches_independent_truth`：`drivers.h` 的纯函数 `zl_gd32_usart_baud`
//!    在宿主上真跑，与 Rust 侧**独立算出**的 `round(PCLK2/baud)` 逐条比对
//!    （不复用 C 的式子，避免"两次都错得一样"）。
//! 3. `registers_c_compiles_for_riscv_and_exports_the_uart_hooks`：`registers.c` 用
//!    `clang --target=riscv32-unknown-none-elf -march=rv32imac` 编得过；九个 `zl_uart_*_pin`
//!    符号都在；未定义符号只有运行时提供的四个（**没有**任何一个 `zl_uart_*`）。
//! 4. `hello_example_links_end_to_end`：`examples/gd32vf103-hello` 真的出五种产物、
//!    `e_machine = RISC-V(243)`、入口 = `0x08000000`、**未定义符号 0 个**、驱动符号在产物里；
//!    生成的 C 里 `fn main` 的 `ZL-BOOT-OK` 与 `every 1s` 的 `ZL-ALIVE` 都在，
//!    且启动顺序是"时钟 → 节拍 → GPIO → **USART0 初始化** → `fn main`"。
//!
//! **未验证** ✗：真板上的字节（串口线是否真的收到 `ZL-BOOT-OK` / `ZL-ALIVE`）——
//! 宿主夹具证明的是"寄存器序列/换算/错误路径正确"，不证明"接上 USB-TTL 就能打印"。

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
    workspace_root().join("packages/chip/gigadevice/gd32vf103cbt6")
}

fn example_dir() -> PathBuf {
    workspace_root().join("examples/gd32vf103-hello")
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

/// 宿主 C 编译器（三个候选都试一遍；都没有就跳过并打印原因 —— 不假装通过）。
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

/// 找一个**带 riscv32 后端**的 clang；找不到返回 `None`（跳过而不是假装通过）。
fn riscv_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang",
        "clang",
        "cc",
        "/usr/bin/clang",
    ] {
        let ok = Command::new(cand)
            .args([
                "-target",
                "riscv32-unknown-none-elf",
                "-march=rv32imac",
                "-mabi=ilp32",
            ])
            .arg("--version")
            .output()
            .map(|o| {
                o.status.success()
                    && !String::from_utf8_lossy(&o.stderr).contains("No available targets")
            })
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

fn llvm_tool(name: &str) -> Option<String> {
    let mut cands: Vec<String> = Vec::new();
    if let Some(cc) = riscv_clang() {
        if let Some(p) = Path::new(&cc).parent().map(|d| d.join(name)) {
            cands.push(p.display().to_string());
        }
    }
    cands.push(name.to_string());
    cands.push(format!("/opt/homebrew/opt/llvm/bin/{name}"));
    cands.into_iter().find(|cand| {
        Command::new(cand)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

fn summary_field(out: &str, key: &str) -> u32 {
    let summary = out
        .lines()
        .find(|l| l.starts_with("SUMMARY "))
        .unwrap_or_else(|| panic!("夹具没有打印 SUMMARY：{out}"));
    summary
        .split_whitespace()
        .find_map(|f| f.strip_prefix(&format!("{key}=")))
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| panic!("SUMMARY 里没有 {key}=：{summary}"))
}

/// ══ 1. 假 USART0：真 HAL 源码在宿主上真跑 ═══════════════════════════════════
#[test]
fn fake_usart0_proves_the_register_sequence() {
    let Some(cc) = host_cc() else {
        eprintln!("跳过：本机没有宿主 C 编译器（cc/clang）");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-gd32vf103");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let fixture = root.join("crates/zl/tests/fixtures/hal_gd32vf103_fake.c");
    let exe = dir.join("hal_fake");
    let (ok, log) = sh(Command::new(&cc).args([
        "-std=gnu11",
        "-Wall",
        "-Wextra",
        "-O1",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        // 板级 `[clock]`：8 MHz 晶振 → HXTAL 直连 8 MHz（与 examples/gd32vf103-hello 同）
        "-D",
        "ZL_CLOCK_SYSCLK_HZ=8000000u",
        "-D",
        "ZL_CLOCK_HSE_HZ=8000000u",
        fixture.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]));
    assert!(
        ok,
        "假外设夹具应能编过（真 registers.c + 假 RCU/GPIOA/USART0）：\n{log}"
    );

    let (ok, out) = sh(&mut Command::new(&exe));
    println!("{out}");
    assert!(ok, "假外设夹具的断言有失败：\n{out}");
    assert_eq!(summary_field(&out, "fail"), 0, "夹具报告失败：\n{out}");
    assert_eq!(
        summary_field(&out, "pass"),
        51,
        "通过的断言数不符（期望 51；改夹具时同步这里，避免「少跑几条也算过」）：\n{out}"
    );
    // 五条要求逐条点名（防止"数字对上了但某一条被删了"）：
    for want in [
        "PASS init/PA9(TX) 的 4 位 = 0xB",
        "PASS init/APB2EN.USART0(bit14) 置起",
        "PASS init/BAUD=0x45",
        "PASS tx/DATA=0x4F",
        "PASS tx/TBE=0 时 DATA 没被写",
        "PASS tx/TBE 永不来 ⇒ 有界点名停机",
        // §7.1：微秒延时 / 微秒时基（芯片包侧）
        "PASS delay/SysTimer 不计数 ⇒ 点名停机",
        "PASS delay/1000us 至少 2000 个计数",
        "PASS delay/2500us 分块后至少 5000 个计数",
        "PASS us_now/5000 计数 = 2500 µs",
        "PASS us_now/跨 u32 回绕的 us_since 差 = 2 µs",
        "PASS delay/us_now 同一条时间轴",
        // 开漏输出（`Gpio.OpenDrain` 的芯片实现，UM §7.5.1 p.112-113）
        "PASS od/PA1 的 4 位 = 0x6",
        "PASS od/APB2EN.PA(bit2) 置起",
        "PASS od/写 1 走 BOP 低半",
        "PASS od/读回走 ISTAT",
        "PASS od/只读请求的那一根",
    ] {
        assert!(
            out.lines().any(|l| l.starts_with(want)),
            "缺条断言 `{want}`（夹具被改弱了）：\n{out}"
        );
    }
}

/// ══ 2. 波特率纯函数 ↔ Rust 独立真值 ═════════════════════════════════════════
#[test]
fn baud_math_matches_independent_truth() {
    let cases = [
        (8_000_000u32, 9_600u32),
        (8_000_000, 19_200),
        (8_000_000, 115_200),
        (8_000_000, 921_600),
        (8_000_000, 1_000_000),
        (24_000_000, 115_200),
        (108_000_000, 9_600),
        (108_000_000, 115_200),
    ];
    let mut exprs: Vec<String> = cases
        .iter()
        .map(|(pclk, baud)| format!("zl_gd32_usart_baud({pclk}u, {baud}u)"))
        .collect();
    exprs.push("zl_gd32_usart_baud(8000000u, 0u)".to_string());
    exprs.push("zl_gd32_usart_baud(8000000u, 100u)".to_string());

    let root = workspace_root();
    let dir = root.join("target/zl-e2e/gd32vf103-uart-math");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let mut code = String::from("#include <stdio.h>\n");
    code.push_str(&format!(
        "#include \"{}\"\n",
        chip_dir().join("drivers.h").display()
    ));
    code.push_str("int main(void) {\n");
    for e in &exprs {
        code.push_str(&format!("  printf(\"%u\\n\", (unsigned)({e}));\n"));
    }
    code.push_str("  return 0;\n}\n");
    let c = dir.join("math.c");
    std::fs::write(&c, code).expect("写 math.c");
    let exe = dir.join("math");
    let (ok, log) = sh(Command::new("cc").args([
        "-std=gnu11",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        c.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]));
    assert!(ok, "纯函数夹具应能编成宿主可执行文件：{log}");
    let (ok, out) = sh(&mut Command::new(&exe));
    assert!(ok, "夹具应能跑：{out}");
    let got: Vec<u32> = out
        .lines()
        .filter_map(|l| l.trim().parse::<u32>().ok())
        .collect();
    assert_eq!(got.len(), exprs.len(), "每一条都要有输出：{got:?}");

    for ((pclk, baud), g) in cases.iter().zip(got.iter()) {
        // 独立真值：UM §16.3.2 p.312 的 `USARTDIV = PCLK/(16·baud)`，
        // 再按 §16.4.3 p.327 编成 `INTDIV[15:4]+FRADIV[3:0]` ⇒ 就是 `round(PCLK/baud)`。
        let want = ((*pclk as f64) / (*baud as f64)).round() as u32;
        assert_eq!(
            *g, want,
            "GD32VF103 BAUD：pclk={pclk} baud={baud} → 期望 {want}（0x{want:X}），实际 {g}"
        );
    }
    assert_eq!(got[cases.len()], 0, "波特率为 0 时应给 0（调用方点名停机）");
    // 8MHz / 100 baud ⇒ 80000 > 0xFFFF（INTDIV 超过 12 位），调用方必须拒绝
    assert_eq!(
        got[cases.len() + 1],
        80_000,
        "过慢的波特率要算出超 16 位的值，让调用方点名停机（不静默截断）"
    );
    println!(
        "BAUD 编码 {} 条全部与独立真值一致（含 0 与不可表示）",
        cases.len()
    );
}

/// ══ 3. riscv 目标文件：符号在、没有缺 UART 钩子 ═════════════════════════════
#[test]
fn registers_c_compiles_for_riscv_and_exports_the_uart_hooks() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang（brew install llvm）");
        return;
    };
    let Some(nm) = llvm_tool("llvm-nm") else {
        eprintln!("跳过：找不到 llvm-nm");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-gd32vf103-obj");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let obj = dir.join("registers.o");
    let (ok, log) = sh(Command::new(&cc).args([
        "--target=riscv32-unknown-none-elf",
        "-march=rv32imac",
        "-mabi=ilp32",
        "-std=gnu11",
        "-O2",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        "-D",
        "ZL_CLOCK_SYSCLK_HZ=8000000u",
        "-D",
        "ZL_CLOCK_HSE_HZ=8000000u",
        "-c",
        chip_dir().join("registers.c").to_str().unwrap(),
        "-o",
        obj.to_str().unwrap(),
    ]));
    assert!(ok, "registers.c 应能编成 rv32imac 目标文件：{log}");
    let (ok, out) = sh(Command::new(&nm).arg(&obj));
    assert!(ok, "llvm-nm 应能读目标文件：{out}");
    println!("{out}");
    for sym in [
        "zl_uart_init_pin",
        "zl_uart_tx_byte_pin",
        "zl_uart_rx_byte_pin",
        "zl_uart_tx_ready_pin",
        "zl_uart_rx_ready_pin",
        "zl_uart_tx_flush_pin",
        "zl_uart_error_bits_pin",
        "zl_uart_clear_errors_pin",
        "zl_uart_set_baud_pin",
    ] {
        let defined = out
            .lines()
            .any(|l| l.split_whitespace().last() == Some(sym) && !l.contains(" U "));
        assert!(defined, "目标文件里应有定义的 `{sym}`：\n{out}");
    }
    let mut undef: Vec<&str> = out
        .lines()
        .filter(|l| l.contains(" U "))
        .filter_map(|l| l.split_whitespace().last())
        .collect();
    undef.sort_unstable();
    assert_eq!(
        undef,
        vec!["zl_irq_dispatch", "zl_panic", "zl_tick_isr", "zl_tick_ms"],
        "未定义符号应只有运行时的四个（多一个 UART 钩子就是「驱动没写」）：{undef:?}"
    );
}

/// ══ 4. 示例端到端：能编、能链、入口/未定义符号/驱动符号都对 ═════════════════
#[test]
fn hello_example_links_end_to_end() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang（真机档产物无法验证；示例仍可 --emit-c）");
        return;
    };
    // 所有 `zl build` 调用串行：它们共用示例目录下的 `target/zl-build/<档位>/`
    static BUILD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let root = workspace_root();
    let dir = root.join("target/zl-e2e/gd32vf103-hello");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let elf = dir.join("app.elf");
    let c_path = dir.join("main.c");
    let (ok, log) = sh(Command::new(zl()).current_dir(example_dir()).args([
        "build",
        "--release",
        "--rebuild",
        "--target",
        "zhul/rv32imac",
        "--cc",
        &cc,
        "-o",
        elf.to_str().unwrap(),
        "--emit-c",
        c_path.to_str().unwrap(),
        "main.zl",
    ]));
    assert!(ok, "examples/gd32vf103-hello 真机档构建应成功：\n{log}");

    // 五种产物都在（`-o app.elf` 的兄弟文件：app.bin / app.hex / app.sym / app.map）
    for name in [
        elf.clone(),
        dir.join("app.bin"),
        dir.join("app.hex"),
        dir.join("app.sym"),
        dir.join("app.map"),
    ] {
        let len = std::fs::metadata(&name).map(|m| m.len()).unwrap_or(0);
        assert!(len > 0, "缺产物 {}：\n{log}", name.display());
    }

    let bytes = std::fs::read(&elf).expect("读 app.elf");
    assert_eq!(
        u16::from_le_bytes([bytes[18], bytes[19]]),
        243,
        "产物应是 RISC-V（e_machine = 243）"
    );
    let entry = zl_link::entry_point(&bytes).expect("ELF 入口");
    assert_eq!(entry, 0x0800_0000, "入口不是 flash_origin");
    let parsed = zl_link::parse_elf(&bytes).expect("解析 ELF");
    assert!(
        parsed.undefined.is_empty(),
        "产物里不该留未定义符号（缺驱动就是这个形状）：{:?}",
        parsed.undefined
    );
    for sym in [
        "zl_uart_init_pin",
        "zl_uart_tx_byte_pin",
        "zl_uart_rx_byte_pin",
        "zl_uart_error_bits_pin",
        "zl_uart_set_baud_pin",
    ] {
        assert!(
            parsed.symbols.contains_key(sym),
            "产物里应有芯片包的 `{sym}`（绑 UART 不再缺符号）"
        );
    }
    let bin_len = std::fs::metadata(dir.join("app.bin"))
        .map(|m| m.len())
        .unwrap_or(0);
    println!(
        "真机档：app.bin {bin_len} 字节，入口 0x{entry:08X}，未定义符号 0 个，UART 钩子在产物里"
    );

    // 生成的 C：两条输出字符串、唯一 usart0 初始化、且顺序是"时钟 → 节拍 → GPIO →
    // USART0 → fn main"（没有这一条，串口可能在 main 之前就没被初始化）。
    let c = std::fs::read_to_string(&c_path).expect("读 main.c");
    for lit in ["ZL-BOOT-OK", "ZL-ALIVE"] {
        let bytes = lit.as_bytes();
        let needle = bytes
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        assert!(
            c.contains(&needle),
            "生成的 C 里没有 `{lit}` 的字节序列（应为 {needle}）：\n{c}"
        );
    }
    assert!(
        c.contains("zl_uart_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_uart_baud[i])"),
        "启动时应调用芯片包的 `zl_uart_init_pin`：\n{c}"
    );
    assert!(
        c.contains("115200u"),
        "波特率 115_200 应落到生成的 C 里：\n{c}"
    );
    let clock = c
        .find("zl_clock_init();")
        .expect("生成的 C 里应有 zl_clock_init");
    let uart = c
        .find("zl_uart_pins_init();")
        .expect("生成的 C 里应有 zl_uart_pins_init");
    let main = c.find("zl_fn_main();").expect("生成的 C 里应有 zl_fn_main");
    assert!(
        clock < uart && uart < main,
        "启动顺序必须是 时钟({clock}) → USART0({uart}) → fn main({main})"
    );
    assert!(
        c.contains("zl_now_tick % 1000u == 0u"),
        "`every 1s` 应生成 1000 ms 的周期判断（判据用节拍体开头锁存的 `zl_now_tick`，\
         不是 live 的 `zl_tick_ms` —— 否则前一个任务跨过整点就会把它跳过）：\n{c}"
    );
}

/// ══ 5. 节拍初始化必须**真的开全局中断**（`mstatus.MIE`）══════════════════════════
///
/// 为什么单列一条：RISC-V 的 `mstatus.MIE`（CSR `0x300` 的 bit3）**复位值是 0**，而 Arm 的
/// PRIMASK 复位是 0 —— 于是"照抄 Arm 的节拍初始化"在这颗上得到的正是**编译链接全绿、
/// `every` 一行都打不出来**：ECLIC 的 IE/CTL 配好了、`mtimecmp` 也写好了，但 CPU 永远不取中断。
///
/// 判据直接取**编译产物**（不是源码 grep）：`registers.c` 用
/// `clang --target=riscv32-unknown-none-elf -march=rv32imac` 编成目标文件，
/// 反汇编后 `zl_chip_tick_init` 里必须有 `csrsi mstatus, 8`（= `mstatus.MIE = 1`），
/// 且**只能有一条**（不许重复开）。
#[test]
fn tick_init_enables_global_interrupts() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang（brew install llvm）");
        return;
    };
    let Some(objdump) = llvm_tool("llvm-objdump") else {
        eprintln!("跳过：找不到 llvm-objdump，无法核对 `csrsi mstatus, 8`");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/hal-gd32vf103-tick");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let obj = dir.join("registers.o");
    let (ok, log) = sh(Command::new(&cc).args([
        "--target=riscv32-unknown-none-elf",
        "-march=rv32imac",
        "-mabi=ilp32",
        "-std=gnu11",
        "-O2",
        "-I",
        chip_dir().to_str().unwrap(),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().unwrap(),
        "-D",
        "ZL_CLOCK_SYSCLK_HZ=8000000u",
        "-D",
        "ZL_CLOCK_HSE_HZ=8000000u",
        "-c",
        chip_dir().join("registers.c").to_str().unwrap(),
        "-o",
        obj.to_str().unwrap(),
    ]));
    assert!(ok, "registers.c 应能编成 rv32imac 目标文件：{log}");
    let (ok, dis) = sh(Command::new(&objdump)
        .arg("-d")
        .arg("--no-show-raw-insn")
        .arg(&obj));
    assert!(ok, "llvm-objdump 应能读目标文件：{dis}");

    // 只取 `zl_chip_tick_init` 这一段（objdump 的符号行以 `<名字>:` 结尾，指令行以空格开头）
    let mut body: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in dis.lines() {
        if line.ends_with("<zl_chip_tick_init>:") {
            inside = true;
            continue;
        }
        if inside {
            if !line.starts_with(' ') {
                break; // 下一个符号
            }
            body.push(line.trim());
        }
    }
    assert!(
        !body.is_empty(),
        "反汇编里没找到 `zl_chip_tick_init`：\n{dis}"
    );
    let csrsi = body
        .iter()
        .filter(|l| (l.contains("csrsi") || l.contains("csrrsi")) && l.contains("mstatus"))
        .count();
    // 允许两种合法形态（都等价）：
    //   ① `csrsi mstatus, 8` 直接内联在 `zl_chip_tick_init` 里；
    //   ② 调一次 `zl_chip_irq_enable`（该函数体里有 `csrsi mstatus, 8`）。
    // 判据用**产物**：调用点必须在 `zl_chip_tick_init` 体内，且全文件里确有那条 csrsi。
    let calls = body
        .iter()
        .filter(|l| l.contains("zl_chip_irq_enable"))
        .count();
    let has_enable_body = dis
        .lines()
        .any(|l| (l.contains("csrsi") || l.contains("csrrsi")) && l.contains("mstatus"));
    assert!(
        (csrsi == 1 || calls == 1) && has_enable_body,
        "`zl_chip_tick_init` 必须开全局中断（`csrsi mstatus, 8` 内联 或 调一次 `zl_chip_irq_enable`）；\
         实测：tick_init 内 csrsi={csrsi} 条、调 zl_chip_irq_enable={calls} 次、全文件有 csrsi={has_enable_body}。\n\
         没有它 ⇒ `every` 永远不会被触发（`mstatus.MIE` 复位值 = 0）。\n反汇编：\n{}",
        body.join("\n")
    );
}
