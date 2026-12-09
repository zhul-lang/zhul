//! 两颗 RISC-V 芯片的 **UART 驱动**（docs/15 S28 之后的下一批「点名缺驱动」缺口）。
//!
//! 为什么这条断言要长这样：这两颗芯片的 UART 是**新写的寄存器驱动**，
//! 而 RISC-V 侧本仓库**没有解释器**（`zl-arm::sim` 只跑 Thumb），所以"真机档跑一遍"
//! 在这台机器上做不到。能做的、也确实做了的是三件**真跑/真编译**的事：
//!
//! 1. **波特率换算在宿主上真跑**：两颗芯片的 `BRR`/`CLKDIV` 编码都被抽成
//!    `static inline` **纯函数**（不碰寄存器），测试把它编成宿主可执行文件跑起来，
//!    与 Rust 侧**独立算出**的期望值逐条比对（`USARTDIV = PCLK/(16·baud)` 的整数/小数编码）。
//!    这一步挡住的正是"能编译但波特率是错的"那类错。
//! 2. **`--emit-c` 断言链路上每一环都在**：生成的 C 必须调用芯片包的
//!    `zl_uart_init_pin` / `zl_uart_tx_byte_pin` 并安装 `zl_uart_hooks`。
//! 3. **真机档端到端**：五种产物 + `e_machine = RISC-V(243)` + **未定义符号 0 个**
//!    —— 这条证明"驱动真的被链进来了"（缺任何一个 `zl_uart_*_pin` 会在链接期
//!    `undefined symbol`；那正是本轮要消灭的"绑 UART 报缺符号"）。
//!
//! **未验证**：硅上行为（没有 RISC-V 开发板，也没有 RISC-V 解释器）；
//! 引脚复用表只写了厂商示例给的那一组（CH32V003 的 PD5/PD6、ESP32-C3 的 GPIO21/20）。

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

/// 带 riscv32 后端的 clang（与 `riscv_bare.rs` 同一策略：没有就跳过并说明）。
fn riscv_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang",
        "clang",
        "cc",
        "/usr/bin/clang",
    ] {
        let ok = Command::new(cand)
            .arg("--print-targets")
            .output()
            .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("riscv32"))
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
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

/// 纯函数宿主跑：把 `exprs` 里每个表达式算出来打印（一行一个）。
///
/// `drivers.h` 里的 `static inline` 是**纯的**（不碰寄存器），所以能在宿主上跑 ——
/// 这也是把它们放头文件而不是 `.c` 里的原因。
fn host_eval(tag: &str, header: &Path, exprs: &[String]) -> Vec<u32> {
    let root = workspace_root();
    // **每个测试一个目录**：`cargo test` 并发跑测试，共用目录会互相覆盖产物
    // （实测：一个测试读到另一个测试的 8 行输出，断言的数字对不上）
    let dir = root.join(format!("target/zl-e2e/uart-math-{tag}"));
    std::fs::create_dir_all(&dir).expect("建目录");
    let mut code = String::new();
    code.push_str("#include <stdio.h>\n");
    // **绝对路径**：两个芯片包的 `drivers.h` 同名，写相对名会按 `-I` 顺序命中错的那一个
    code.push_str(&format!("#include \"{}\"\n", header.display()));
    code.push_str("int main(void) {\n");
    for e in exprs {
        code.push_str(&format!("  printf(\"%u\\n\", (unsigned)({e}));\n"));
    }
    code.push_str("  return 0;\n}\n");
    let c = dir.join("math.c");
    std::fs::write(&c, code).expect("写 math.c");
    let exe = dir.join("math");
    let (ok, log) = sh(Command::new("cc").args([
        "-std=gnu11",
        "-I",
        header.parent().expect("头文件目录").to_str().expect("路径"),
        "-I",
        root.join("crates/zl-rt/runtime").to_str().expect("路径"),
        c.to_str().expect("路径"),
        "-o",
        exe.to_str().expect("路径"),
    ]));
    assert!(ok, "纯函数夹具应能编成宿主可执行文件：{log}");
    let (ok, out) = sh(&mut Command::new(&exe));
    assert!(ok, "夹具应能跑：{out}");
    out.lines()
        .filter_map(|l| l.trim().parse::<u32>().ok())
        .collect()
}

/// 独立的真值（Rust 侧按定义算，**不复用** C 的实现）。
///
/// CH32V003：`USARTDIV = PCLK2 / (16·baud)` ⇒ `mant = floor(div)`、
/// `frac = round((div − mant)·16)`、`BRR = mant<<4 | frac`（厂商 `USART_Init`，OVER8=0）。
fn expect_v003_brr(pclk: u32, baud: u32) -> u32 {
    let div = pclk as f64 / (16.0 * baud as f64);
    let mant = div.floor() as u32;
    let frac = ((div - div.floor()) * 16.0 + 0.5).floor() as u32;
    // 厂商的整数实现先做 `(25*pclk)/(4*baud)`（截断），再做一次"×100"的定点；
    // 与这里按 1/16 取整在下面这些（pclk, baud）上**逐位一致**（否则断言会红）。
    (mant << 4) | (frac & 0xF)
}

/// ESP32-C3：`clk_div = (XTAL<<4)/baud` ⇒ `CLKDIV = div>>4`、`FRAG = div&0xF`。
fn expect_c3_clkdiv(sclk: u32, baud: u32) -> u32 {
    let div = ((sclk as u64) << 4) / baud as u64;
    (((div & 0xF) as u32) << 20) | (((div >> 4) as u32) & 0xFFF)
}

/// 波特率换算：**在宿主上真跑**两颗芯片的纯函数，与独立真值比对。
#[test]
fn uart_baud_math_runs_on_the_host_and_matches_independent_truth() {
    let root = workspace_root();
    // 24 MHz = CH32V003 评估板 `[clock]` 的 HCLK；40 MHz = ESP32-C3 的 XTAL（UART sclk）
    let cases = [
        (24_000_000u32, 9_600u32),
        (24_000_000, 19_200),
        (24_000_000, 115_200),
        (24_000_000, 1_000_000),
        (40_000_000, 9_600),
        (40_000_000, 115_200),
        (40_000_000, 921_600),
        (40_000_000, 2_000_000),
    ];
    let exprs: Vec<String> = cases
        .iter()
        .map(|(pclk, baud)| format!("zl_v003_usart_brr({pclk}u, {baud}u)"))
        .collect();
    let header = root.join("packages/chip/wch/ch32v003/drivers.h");
    let got = host_eval("v003", &header, &exprs);
    assert_eq!(got.len(), cases.len(), "每一条都要有输出：{got:?}");
    for ((pclk, baud), g) in cases.iter().zip(got.iter()) {
        let want = expect_v003_brr(*pclk, *baud);
        assert_eq!(
            *g, want,
            "CH32V003 BRR：pclk={pclk} baud={baud} → 期望 {want:#x}，实际 {g:#x}"
        );
    }
    // 空波特率 → 0（不静默算出一个假的除数）
    let z = host_eval(
        "v003-zero",
        &header,
        &["zl_v003_usart_brr(24000000u, 0u)".to_string()],
    );
    assert_eq!(z, vec![0], "波特率为 0 时应给 0（调用方会点名报错）");
}

/// ESP32-C3 的 `CLKDIV` 同样真跑 + 比对（单独一个 TU：两颗芯片的头不共存）。
#[test]
fn esp32c3_uart_clock_divider_runs_on_the_host() {
    let cases = [
        (40_000_000u32, 9_600u32),
        (40_000_000, 115_200),
        (40_000_000, 921_600),
        (40_000_000, 2_000_000),
        (40_000_000, 5_000_000),
    ];
    let exprs: Vec<String> = cases
        .iter()
        .map(|(sclk, baud)| format!("zl_c3_uart_clkdiv({sclk}u, {baud}u)"))
        .collect();
    let header = workspace_root().join("packages/chip/espressif/esp32c3/drivers.h");
    let got = host_eval("c3", &header, &exprs);
    assert_eq!(got.len(), cases.len());
    for ((sclk, baud), g) in cases.iter().zip(got.iter()) {
        let want = expect_c3_clkdiv(*sclk, *baud);
        assert_eq!(
            *g, want,
            "ESP32-C3 CLKDIV：sclk={sclk} baud={baud} → 期望 {want:#x}，实际 {g:#x}"
        );
    }
}

/// 端到端：`Uart` 外设在这两颗芯片上**能编、能链、能出五种产物**。
///
/// 两条一起跑（同一份夹具源码只换板级包与 target）：这条正是本轮要消灭的
/// "绑 UART 就 `undefined symbol: zl_uart_init_pin`"。
#[test]
fn uart_programs_link_end_to_end_on_both_riscv_chips() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang（brew install llvm）");
        return;
    };
    let root = workspace_root();
    let cases = [
        (
            "wch/ch32v003f4p6_evt",
            "packages/board/wch/ch32v003f4p6_evt",
            "zhul/rv32ec",
            "rv32ec-release-uart-v003-main",
            "wch/ch32v003",
            "v003",
        ),
        (
            "espressif/esp32c3_devkitm_1",
            "packages/board/espressif/esp32c3_devkitm_1",
            "zhul/rv32imc",
            "rv32imc-release-uart-c3-main",
            "espressif/esp32c3",
            "c3",
        ),
    ];
    for (board, board_rel, target, slug, chip, short) in cases {
        let dir = root.join(format!("target/zl-e2e/uart-{short}"));
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(
            dir.join("zl.toml"),
            format!(
                "[package]\nname        = \"zhul-test/uart-{short}\"\nversion     = \"0.1.0\"\n\
                 kind        = \"app\"\ndescription = \"UART 端到端夹具\"\n\
                 license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
                 [dependencies]\n\"{board}\" = {{ path = \"{}\" }}\n",
                root.join(board_rel).display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            dir.join("main.zl"),
            format!(
                "import \"{board}\" as board\n\n{}",
                uart_fixture_body(board)
            ),
        )
        .expect("写源码");

        // ① --emit-c：链路上每一环都在
        let c_path = dir.join("main.c");
        let (ok, log) = sh(Command::new(env!("CARGO_BIN_EXE_zl"))
            .args([
                "build",
                "--rebuild",
                "--target",
                target,
                "--cc",
                &cc,
                "--emit-c",
                c_path.to_str().expect("路径"),
                dir.join("main.zl").to_str().expect("路径"),
            ])
            // **X1**：cwd 是夹具自己的目录（产物落进 `<夹具>/target/zl-build/…`）。
            .current_dir(&dir));
        assert!(ok, "[{chip}] --emit-c 应成功：{log}");
        let c = std::fs::read_to_string(&c_path).expect("读 main.c");
        // 生成代码把串口的引脚/波特率交给芯片包；`zl_uart_pins_init` 是那一步的唯一入口
        assert!(
            c.contains("zl_uart_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_uart_baud[i])"),
            "[{chip}] 启动时应调用芯片包的 `zl_uart_init_pin`：\n{c}"
        );
        assert!(
            c.contains("zl_rt_set_uart_hooks((int)i, &zl_uart_drv)"),
            "[{chip}] 应安装串口驱动钩子（收发都走芯片包）：\n{c}"
        );
        assert!(
            c.contains("zl_uart_tx_byte_pin(zl_pins[h].port, zl_pins[h].bit, b)"),
            "[{chip}] 发送应落到芯片包的 `zl_uart_tx_byte_pin`：\n{c}"
        );
        assert!(
            c.contains("zl_uart_rx_byte_pin(zl_pins[h].port, zl_pins[h].bit)"),
            "[{chip}] 接收应落到芯片包的 `zl_uart_rx_byte_pin`：\n{c}"
        );

        // ② 真机档端到端：五种产物 + RISC-V 机器类型 + 未定义符号 0 个
        let (ok, log) = sh(Command::new(env!("CARGO_BIN_EXE_zl"))
            .args([
                "build",
                "--rebuild",
                "--release",
                "--target",
                target,
                "--cc",
                &cc,
                dir.join("main.zl").to_str().expect("路径"),
            ])
            .current_dir(&dir));
        assert!(ok, "[{chip}] 真机档构建应成功：{log}");
        let out = dir.join("target/zl-build").join(slug);
        for name in ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"] {
            let p = out.join(name);
            assert!(
                std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0) > 0,
                "[{chip}] 缺产物 {name}：{}\n构建输出：{log}\n目录内容：{:?}",
                p.display(),
                std::fs::read_dir(dir.join("target/zl-build"))
                    .map(|d| d
                        .filter_map(|e| e.ok())
                        .map(|e| e.file_name().to_string_lossy().to_string())
                        .filter(|n| n.contains("uart"))
                        .collect::<Vec<_>>())
                    .unwrap_or_default()
            );
        }
        let elf = std::fs::read(out.join("app.elf")).expect("读 app.elf");
        assert_eq!(
            u16::from_le_bytes([elf[18], elf[19]]),
            243,
            "[{chip}] 应是 RISC-V（e_machine = 243）"
        );
        let obj = zl_link::parse_elf(&elf).expect("解析 ELF");
        assert!(
            obj.undefined.is_empty(),
            "[{chip}] 不该留未定义符号（缺驱动就是这个形状）：{:?}",
            obj.undefined
        );
        // 驱动真的进了产物（而不是被 gc-sections 丢掉、或根本没写）
        for sym in [
            "zl_uart_init_pin",
            "zl_uart_tx_byte_pin",
            "zl_uart_rx_byte_pin",
        ] {
            assert!(
                obj.symbols.contains_key(sym),
                "[{chip}] 产物里应有芯片包的 `{sym}`（绑 UART 不再缺符号）"
            );
        }
        check_registers_source_uses_verified_names(chip);
    }
}

/// 夹具源码：一个串口 + 一个 LED（发送、接收、改波特率三条路径都碰到）。
fn uart_fixture_body(board: &str) -> String {
    let uart = if board.starts_with("wch/") {
        "board.usart1"
    } else {
        "board.uart1"
    };
    format!(
        r#"periph console: Uart(baud = 115_200) on {uart}
periph led: Gpio.Output on board.led1

state S = {{
  buf: u8[8] = 0
  n: u16 = 0
  sent: u32 = 0
}}

every 100ms {{
  state.buf[0] = 65u8
  console.write(state.buf)
  state.sent = state.sent +% 1u32
  console.baud(9_600u32)
  console.baud(115_200u32)
  led.set(true)
  led.set(false)
}}
"#
    )
}

/// 去掉 C 注释，返回**与输入逐行对应**的代码部分（注释被删掉，行号不变）。
///
/// 必须按 C 的注释语法处理三种形态，缺一种都会把注释内容当代码看：
///  - `/* … */` 块注释**可以跨行**，中间的 ` * ` 续行仍是注释；
///  - `//` 到行尾；
///  - 字符串/字符字面量里的 `//`、`/*` **不是**注释（按 C 语义）。
///
/// 以前这里只写 `line.split("/*").next()`：只去掉"以 `/*` 开头"的那一段，
/// **不认 ` * ` 续行** ⇒ `packages/chip/espressif/esp32c3/registers.c:174` 一条
/// 合法文档注释（` *     0x60008000 的 WDTCONFIG0 = +0x90…`）被误判成裸外设地址
/// （docs/15 §S71）。修的是**解析器**，不是那条注释：它是合法文档，删它才是倒果为因。
fn code_without_comments(src: &str) -> Vec<String> {
    let mut out = Vec::with_capacity(src.lines().count());
    let mut in_block = false;
    for line in src.lines() {
        let chars: Vec<char> = line.chars().collect();
        let mut code = String::with_capacity(line.len());
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if in_block {
                if c == '*' && chars.get(i + 1) == Some(&'/') {
                    in_block = false;
                    i += 2;
                } else {
                    i += 1;
                }
                continue;
            }
            match c {
                '/' if chars.get(i + 1) == Some(&'*') => {
                    in_block = true;
                    i += 2;
                }
                '/' if chars.get(i + 1) == Some(&'/') => break,
                '"' | '\'' => {
                    // 字面量整段原样保留（里面的 `//` / `/*` 不启动注释），
                    // 但**只保留到收尾引号**；转义按 C 的 `\` 处理。
                    let quote = c;
                    code.push(c);
                    i += 1;
                    while i < chars.len() {
                        let d = chars[i];
                        code.push(d);
                        i += 1;
                        if d == '\\' {
                            if i < chars.len() {
                                code.push(chars[i]);
                                i += 1;
                            }
                        } else if d == quote {
                            break;
                        }
                    }
                }
                _ => {
                    code.push(c);
                    i += 1;
                }
            }
        }
        out.push(code);
    }
    out
}

/// 逐行找**代码里**（注释之外）的裸外设地址，返回 `(1-based 行号, 原始行)`。
fn bare_periph_addresses(src: &str) -> Vec<(usize, String)> {
    let originals: Vec<&str> = src.lines().collect();
    code_without_comments(src)
        .into_iter()
        .enumerate()
        .filter(|(_, code)| {
            code.contains("0x4001") || code.contains("0x6000") || code.contains("0x6001")
        })
        .map(|(i, _)| (i + 1, originals[i].to_string()))
        .collect()
}

/// 芯片包用的是 `registers.h` 里的寄存器名，而**那些偏移由 `svd_offsets` 逐条核过**
/// （3760 条）。这里再确认一次"驱动没有绕开生成物去写裸地址" ——
/// 裸地址（`0x40013800` 这种字面量）出现在驱动里就意味着偏移不再受 SVD 约束。
fn check_registers_source_uses_verified_names(chip: &str) {
    let root = workspace_root();
    let src = std::fs::read_to_string(root.join("packages/chip").join(chip).join("registers.c"))
        .expect("读芯片包 registers.c");
    let hits = bare_periph_addresses(&src);
    assert!(
        hits.is_empty(),
        "[{chip}] registers.c 出现了裸外设地址（应该用 `registers.h` 的名字，\
         那样才受 `svd_offsets` 的 3760 条偏移断言约束）：{hits:?}"
    );
}

/// **解析器的自测**：注释里的地址必须放过，**非注释代码里的必须仍然抓住** ——
/// 修缺陷②不许靠"把断言放宽"蒙混过去。
#[test]
fn bare_address_scanner_ignores_comments_but_still_catches_code() {
    // 行号是这条断言的一部分（报错要指到真的代码行）。
    let src = "\
/* 块注释第一行：0x60008000 */
// 行注释：0x60008000
/*
 * 续行（原来是 0x60008000，属于文档）
 * 第二条续行，仍然不是代码
 */
static const char *url = \"http://example.com/docs\"; /* 尾注释 0x60008000 */
static void f(void) {
  *(volatile unsigned *)0x60008000u = 1u;
}
static void g(void) { const char *s = \"http://x\"; *(volatile unsigned *)0x40013800u = 0u; }
";
    let hits = bare_periph_addresses(src);
    assert_eq!(
        hits.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
        vec![9, 11],
        "只应抓到两条**真代码**里的裸地址（第 9、11 行），实际：{hits:?}"
    );
    assert!(hits[0].1.contains("0x60008000u"), "{}", hits[0].1);
    assert!(hits[1].1.contains("0x40013800u"), "{}", hits[1].1);
}

/// 两个板级包都必须**真的**提供可用的 `Uart` 绑定（不然夹具写不出来，
/// 而且这条是"绑 UART 报缺符号"的起点：绑定存在 ⇒ 能力校验过 ⇒ 驱动必须存在）。
#[test]
fn both_boards_expose_a_uart_binding_on_a_pin_with_the_capability() {
    let root = workspace_root();
    for (board, pin) in [
        ("packages/board/wch/ch32v003f4p6_evt/src/lib.zl", "pd5"),
        (
            "packages/board/espressif/esp32c3_devkitm_1/src/lib.zl",
            "gpio21",
        ),
    ] {
        let src = std::fs::read_to_string(root.join(board)).expect("读板级包");
        assert!(
            src.contains(&format!("Uart on chip.{pin}")),
            "{board} 应把 Uart 绑到芯片的 {pin}：\n{src}"
        );
    }
    let _ = Path::new("");
}
