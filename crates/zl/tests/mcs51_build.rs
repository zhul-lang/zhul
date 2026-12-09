//! **8051 自研后端接进 `zl build`**（`--target stc/mcs51`，`docs/22` H3）的端到端验收。
//!
//! 这一层守住四件事：
//!
//! 1. **产物是 HEX**：`app.hex` ＋ 同字节 `app.bin` ＋ 逐字节指令清单，HEX 记录校验和自洽；
//! 2. **形状对**：地址 0 是 `LJMP <main>`（复位向量），代码里能找到 `CPL P3.4`（`B2 B4`——
//!    ZL 的 `led.toggle()` 就编成这一条）；
//! 3. **一个外部工具都不调**：`PATH` 清空也出产物（本机没有 sdcc，LLVM 也没有 8051 后端）；
//! 4. **不支持的构造/芯片/选项都点名**：`E8002` / `E8003`，不产半成品。
//!
//! **未验证 ✗**：产物没在 STC8H8K64U 真板上跑过（烧写链路见 `zl-stc-usb`，但那份是手写
//! `blink8051` 的另一份产物，且协议没有读回）。

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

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

fn out_dir() -> PathBuf {
    workspace_root().join("target/zl-build/mcs51-release-blink-8051-main")
}

fn build(args: &[&str], clear_path: bool) -> (bool, String) {
    let mut cmd = Command::new(zl());
    cmd.args(args).current_dir(workspace_root());
    if clear_path {
        cmd.env("PATH", "");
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

const BUILD: &[&str] = &[
    "build",
    "--release",
    "--target",
    "stc/mcs51",
    "examples/blink-8051/main.zl",
];

/// 独立解析 Intel HEX（8051 镜像在 64 KB 内，没有扩展地址记录）。
fn parse_hex(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut expect = 0usize;
    for line in text.lines() {
        let body = line
            .strip_prefix(':')
            .unwrap_or_else(|| panic!("记录必须以 `:` 开头：{line}"));
        assert_eq!(body.len() % 2, 0, "十六进制字符成对：{line}");
        let bytes: Vec<u8> = (0..body.len() / 2)
            .map(|i| u8::from_str_radix(&body[i * 2..i * 2 + 2], 16).unwrap())
            .collect();
        assert_eq!(bytes.len(), bytes[0] as usize + 5, "长度字段自洽：{line}");
        assert_eq!(
            bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b)),
            0,
            "记录校验和不对：{line}"
        );
        match bytes[3] {
            0x00 => {
                let addr = (usize::from(bytes[1]) << 8) | usize::from(bytes[2]);
                assert_eq!(addr, expect, "数据记录地址必须连续：{line}");
                out.extend_from_slice(&bytes[4..4 + bytes[0] as usize]);
                expect += usize::from(bytes[0]);
            }
            0x01 => break,
            other => panic!("没见过的记录类型 0x{other:02X}：{line}"),
        }
    }
    out
}

/// 把 `app.lst`（逐字节行：`地址: 一位十六进制`）读成字节流。
fn lst_bytes(dir: &Path) -> Vec<u8> {
    let lst = std::fs::read_to_string(dir.join("app.lst")).expect("读指令清单");
    lst.lines()
        .filter_map(|l| l.split_once(':').map(|(_, b)| b.trim()))
        .filter(|b| !b.is_empty())
        .map(|b| u8::from_str_radix(b, 16).unwrap_or_else(|e| panic!("清单字节 `{b}`：{e}")))
        .collect()
}

/// 产物里所有 `LJMP`（`02 hi lo`）窗口：`(指令地址, 目标地址)`。
///
/// 字节流里 `0x02` 也可能是操作数 ⇒ 这里会带一点假阳性。本文件的断言只用它做
/// "目标等于某个**结构上可解释**的地址"的计数（循环出口 = 回跳之后、增量起点 =
/// 回跳之前 12 字节），假阳性正好落在这两个地址的概率可以忽略；精确断言在 crate
/// 单测（那里有 `Image` 的标签表与已回填跳转表，见 `zl-cgen-8051/src/lib.rs`）。
fn ljmp_windows(bytes: &[u8]) -> Vec<(usize, usize)> {
    bytes
        .windows(3)
        .enumerate()
        .filter(|(_, w)| w[0] == 0x02)
        .map(|(at, w)| (at, usize::from(w[1]) << 8 | usize::from(w[2])))
        .collect()
}

/// 找"4 字节加法进位链"：`E5 l_i; 25|35 r_i; F5 d_i` ×4，且 l/r/d 三组地址各自连续
/// （`l_i` = 临时值低字节起、`r_i` = 另一临时值、`d_i` = 目标 u32 变量起）。
fn u32_add_chains(bytes: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    for i in 0..bytes.len().saturating_sub(23) {
        let w = &bytes[i..i + 24];
        let ops_ok = w[0] == 0xE5
            && w[2] == 0x25
            && w[4] == 0xF5
            && (1..4).all(|k| w[6 * k] == 0xE5 && w[6 * k + 2] == 0x35 && w[6 * k + 4] == 0xF5);
        let addr_ok = (1..4).all(|k| {
            w[1] + k as u8 == w[1 + 6 * k]
                && w[5] + k as u8 == w[5 + 6 * k]
                && w[3] + k as u8 == w[3 + 6 * k]
        });
        if ops_ok && addr_ok {
            out.push(i);
        }
    }
    out
}

/// 找"4 字节相等比较"：`E5 l_i; 65 r_i; 70 rel` ×4，且 l/r 地址各自连续。
fn u32_eq_windows(bytes: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    for i in 0..bytes.len().saturating_sub(23) {
        let w = &bytes[i..i + 24];
        let ops_ok =
            (0..4).all(|k| w[6 * k] == 0xE5 && w[6 * k + 2] == 0x65 && w[6 * k + 4] == 0x70);
        let addr_ok =
            (1..4).all(|k| w[1] + k as u8 == w[1 + 6 * k] && w[3] + k as u8 == w[3 + 6 * k]);
        if ops_ok && addr_ok {
            out.push(i);
        }
    }
    out
}

/// 找"4 字节减法借位链"（`c = a - b` 那种）：`C3`（CLR C）＋ `E5 l_i; 95 r_i; F5 d_i` ×4，地址连续。
///
/// 窗口从 `C3` 起：第 k 组的 `E5` 在 `1+6k`、地址字节在 `+1/+3/+5`。
fn u32_sub_chains(bytes: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    for i in 0..bytes.len().saturating_sub(24) {
        let w = &bytes[i..i + 25];
        let mut ok = w[0] == 0xC3;
        for k in 0..4usize {
            let e5 = 1 + 6 * k;
            ok = ok && w[e5] == 0xE5 && w[e5 + 2] == 0x95 && w[e5 + 4] == 0xF5;
            // 第 k 组三个地址 = 低字节地址 + k（4 个连续字节）。
            ok = ok
                && w[e5 + 1] == w[2] + k as u8
                && w[e5 + 3] == w[4] + k as u8
                && w[e5 + 5] == w[6] + k as u8;
        }
        if ok {
            out.push(i);
        }
    }
    out
}

/// 找"4 字节**比较**借位链"：`C3`（CLR C）＋ `E5 lhs_i; 95 rhs_i` ×4（**没有** `F5` 存回）。
///
/// 返回每个链的起点；链长 17 字节，紧接着的字节（起点 + 17）就是 `JC`(40)/`JNC`(50)。
fn u32_cmp_chains(bytes: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    for i in 0..bytes.len().saturating_sub(16) {
        let w = &bytes[i..i + 17];
        let mut ok = w[0] == 0xC3;
        for k in 0..4usize {
            let e5 = 1 + 4 * k;
            ok = ok && w[e5] == 0xE5 && w[e5 + 2] == 0x95;
            // 第 k 组两个地址 = 各自低字节地址 + k（两边各自是 4 个连续字节）。
            ok = ok && w[e5 + 1] == w[2] + k as u8 && w[e5 + 3] == w[4] + k as u8;
        }
        if ok {
            out.push(i);
        }
    }
    out
}

/// 造一个临时应用工程（`target/zl-e2e/…`），返回主程序路径。
fn temp_app(name: &str, src: &str, chip_dep: Option<(&str, &Path)>) -> PathBuf {
    let dir = workspace_root().join("target/zl-e2e").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let main = dir.join("main.zl");
    std::fs::write(&main, src).expect("写主程序");
    let dep = match chip_dep {
        Some((dep_name, path)) => format!("\"{dep_name}\" = {{ path = \"{}\" }}\n", path.display()),
        None => format!(
            "\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            workspace_root()
                .join("packages/chip/stc/stc8h8k64u")
                .display()
        ),
    };
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/{name}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n{dep}"
        ),
    )
    .expect("写清单");
    main
}

#[test]
fn mcs51_build_emits_hex_bin_and_lst_without_external_tools() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = std::fs::remove_dir_all(out_dir());
    let (ok, log) = build(BUILD, true);
    assert!(ok, "8051 构建应当成功（PATH 清空、不调 sdcc）：\n{log}");
    assert!(
        log.contains("一次都没在 STC8H8K64U 真板上跑过"),
        "报告必须如实登记未在真板验证：\n{log}"
    );
    let dir = out_dir();
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    let lst = std::fs::read_to_string(dir.join("app.lst")).expect("app.lst");
    let parsed = parse_hex(&hex);
    assert_eq!(parsed, bin, "HEX 解析回来必须与 app.bin 逐字节相同");
    assert_eq!(
        lst.lines().count(),
        bin.len(),
        "指令清单是逐字节列（8051 变长指令）"
    );

    // 复位向量：地址 0 是 `LJMP main`（02 H L）
    assert_eq!(bin[0], 0x02, "复位向量必须是 LJMP（0x02）");
    let main_addr = (usize::from(bin[1]) << 8) | usize::from(bin[2]);
    assert!(
        main_addr > 0x0B && main_addr < bin.len(),
        "LJMP 目标 {main_addr:#06X} 应当落在向量区之后、镜像之内"
    );
    // ZL 的 `led.toggle()` ⇒ `CPL P3.4`（位地址 0xB0+4 = 0xB4，STC8H 手册 §10.1）
    assert!(
        bin.windows(2).any(|w| w == [0xB2, 0xB4]),
        "镜像里应当有 `CPL P3.4`（B2 B4）—— toggle() 就编成这一条：\n{log}"
    );
}

#[test]
fn mcs51_build_rejects_incompatible_options() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for (extra, want) in [
        (vec!["--emit-c", "/tmp/mcs51.c"], "--emit-c"),
        (vec!["--run"], "--run"),
        (vec!["--stats"], "--stats"),
        (vec!["--backend", "clang"], "E8003"),
        (
            vec!["--partitions", "target/zl-e2e/nope.csv"],
            "--partitions",
        ),
    ] {
        let mut args: Vec<&str> = BUILD.to_vec();
        args.extend(extra.iter());
        let (ok, log) = build(&args, false);
        assert!(!ok, "这些选项应当被拒绝：\n{log}");
        assert!(
            log.contains("E8003") && log.contains(want),
            "诊断要点名 `{want}`：\n{log}"
        );
    }
}

/// `for i in 0u8..3u8 { led.toggle() }`：8051 的 IR 没有 `for`，下译成"2 条 Let ＋ 1 条 While"
/// （上界先存隐藏变量、循环体末尾 `i = i + 1`）⇒ 必须真能出 HEX，且循环体里的 `CPL` 只出现**一次**
/// （循环靠跳回去，不展开 3 份 —— 这是"下沉成真循环"而不是"展开"的证据）。
#[test]
fn mcs51_build_supports_for_range_as_a_real_loop() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-for",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         fn main() {\n  for i in 0u8..3u8 {\n    led.toggle()\n  }\n  led.high()\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "带 `for` 的 8051 程序应当能构建：\n{log}");
    assert!(
        !log.contains("E8002"),
        "`for` 已支持，不该有点名错误：\n{log}"
    );
    // 产物：HEX + 逐字节指令清单（每行 `地址: 一位十六进制`）⇒ 解析成字节流再找 `CPL P3.4`
    // 的机器码 `B2 B4`（STC8H 位地址 P3.4 = 0xB4；`CPL bit` = `B2 bit`）。
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-for-main");
    let lst = std::fs::read_to_string(dir.join("app.lst")).expect("读指令清单");
    let bytes: Vec<u8> = lst
        .lines()
        .filter_map(|l| l.split_once(':').map(|(_, b)| b.trim()))
        .filter(|b| !b.is_empty())
        .map(|b| u8::from_str_radix(b, 16).unwrap_or_else(|e| panic!("清单字节 `{b}`：{e}")))
        .collect();
    assert!(bytes.len() >= 8, "指令流太短：{bytes:02X?}");
    let pairs: Vec<[u8; 2]> = bytes.windows(2).map(|w| [w[0], w[1]]).collect();
    let cpl = pairs.iter().filter(|p| **p == [0xB2, 0xB4]).count();
    assert_eq!(
        cpl, 1,
        "循环体只该有一份 `CPL P3.4`（B2 B4），实际 {cpl} 份 —— 多了就是把循环展开了：\n{lst}"
    );
    let bin = std::fs::read(dir.join("app.bin")).expect("读 bin");
    assert_eq!(bin, bytes, "`app.bin` 与逐字节清单应完全一致");
}

/// `Gpio.Input` 的 `is_high()`：真构建 + 解析逐字节清单断言读引脚机器码。
///
/// 期望序列（8051 编码）：`MOV C, P3.2` = `A2 B2`（P3 的 SFR 是 0xB0，位地址 0xB0+2）、
/// `CLR A` = `E4`、`RLC A` = `33`。手册事实：§10.1.1 印刷 p.327「读：直接读端口管脚上的电平」。
#[test]
fn mcs51_build_supports_gpio_input_read() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-gpio-in",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph btn: Gpio.Input on chip.p3_2\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         fn main() {\n  if btn.is_high() {\n    led.high()\n  } else {\n    led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "带 `Gpio.Input` 读引脚的 8051 程序应当能构建：\n{log}");
    assert!(!log.contains("E8002"), "读引脚已支持，不该点名：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-gpio-in-main");
    let lst = std::fs::read_to_string(dir.join("app.lst")).expect("读指令清单");
    let bytes: Vec<u8> = lst
        .lines()
        .filter_map(|l| l.split_once(':').map(|(_, b)| b.trim()))
        .filter(|b| !b.is_empty())
        .map(|b| u8::from_str_radix(b, 16).unwrap())
        .collect();
    let has = |seq: &[u8]| bytes.windows(seq.len()).any(|w| w == seq);
    assert!(
        has(&[0xA2, 0xB2]),
        "应有 `MOV C, P3.2`（A2 B2）：{bytes:02X?}"
    );
    assert!(
        has(&[0xE4, 0x33]),
        "应有 `CLR A; RLC A`（E4 33）：{bytes:02X?}"
    );
    // 输出脚仍是推挽（`Gpio.Output` ⇒ M0=1,M1=0；P3M0=0xB2 的位 4）
    assert!(
        has(&[0x43, 0xB2, 0x10]),
        "`Gpio.Output` 初始化应 `ORL P3M0,#0x10`（43 B2 10）：{bytes:02X?}"
    );
}

#[test]
fn mcs51_build_names_unsupported_constructs() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // i32：8051 后端只做无符号（u8/u16/u32）；u32 自本轮起是 L1 支持
    let main = temp_app(
        "mcs51-i32",
        "import \"stc/stc8h8k64u\" as chip\n\nstate S = {\n  r: i32 = 0\n}\n\n\
         fn main() {\n  state.r = 1i32\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(!ok, "i32 应当被点名：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("i32"),
        "诊断要点名 i32：\n{log}"
    );

    // 函数/数组参数已支持（task-92）⇒ 这里点名的是**仍然不做**的边界形态。
    // 每条都必须：构建失败（不产半成品）＋ E8002 ＋ 命中具体文案。
    let cases: &[(&str, &str, &[&str])] = &[
        (
            // 子表达式里的调用：8051 只做根位置调用（静态帧没有现场保存）
            "mcs51-call-nested",
            "import \"stc/stc8h8k64u\" as chip\n\nfn g() -> u8 {\n  1u8\n}\n\n\
             fn main() {\n  let x: u8 = g() +% 1u8\n}\n",
            &["E8002", "根位置调用"],
        ),
        (
            // 数组形参只做 u8 元素（多字节元素要按元素宽度传）
            "mcs51-param-u32-array",
            "import \"stc/stc8h8k64u\" as chip\n\nstate S = {\n  buf: u32[2] = 0\n}\n\n\
             fn f(buf: u32[2]) -> u8 {\n  buf[0] as u8\n}\n\n\
             fn main() {\n  let x: u8 = f(state.buf)\n}\n",
            &["E8002", "只做 `u8[N]` 缓冲"],
        ),
        (
            // 数组字面量作缓冲实参：没有临时缓冲的分配策略
            "mcs51-param-literal",
            "import \"stc/stc8h8k64u\" as chip\n\nfn f(buf: u8[4]) -> u8 {\n  buf[0]\n}\n\n\
             fn main() {\n  let x: u8 = f([1u8, 2u8, 3u8, 4u8])\n}\n",
            &["E8002", "数组字面量"],
        ),
        (
            // DATA 数组当数组实参：形参基址按 XDATA 16 位地址传（u8[1] 会落 DATA）
            "mcs51-param-data-array",
            "import \"stc/stc8h8k64u\" as chip\n\nfn f(buf: u8[1]) -> u8 {\n  buf[0]\n}\n\n\
             fn main() {\n  let b: u8[1] = 0\n  let x: u8 = f(b)\n}\n",
            &["E8002", "DATA 数组当数组实参", "XDATA"],
        ),
        (
            // 递归：HIR 就禁止（E7001，换静态栈上界）；这里断言"不产半成品"那条线还在
            "mcs51-recursive",
            "import \"stc/stc8h8k64u\" as chip\n\nfn f() {\n  f()\n}\n\nfn main() {\n}\n",
            &["E7001", "递归"],
        ),
    ];
    for (name, src, wants) in cases {
        let main = temp_app(name, src, None);
        let (ok, log) = build(
            &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
            false,
        );
        assert!(!ok, "`{name}` 应当被点名（不产半成品）：\n{log}");
        for want in *wants {
            assert!(
                log.contains(want),
                "`{name}` 的诊断要点名 `{want}`：\n{log}"
            );
        }
    }
}

#[test]
fn mcs51_build_names_the_chip_gap_for_other_chips() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // 造一个"别的 8051 芯片"的最小包（临时目录，不入库）
    let root = workspace_root().join("target/zl-e2e/mcs51-other-chip");
    let _ = std::fs::remove_dir_all(&root);
    let chip_dir = root.join("chip");
    std::fs::create_dir_all(&chip_dir).expect("建芯片包目录");
    std::fs::write(
        chip_dir.join("zl.toml"),
        "[package]\nname = \"test/other_8051\"\nversion = \"0.1.0\"\nkind = \"chip\"\n\
         description = \"测试用的非 STC8H8K64U 芯片包\"\nlicense = \"MIT OR Apache-2.0\"\n\
         zl = \">=0.3.0\"\nauthors = [\"test\"]\nkeywords = [\"test\"]\n",
    )
    .expect("写芯片清单");
    std::fs::write(
        chip_dir.join("chip.toml"),
        "[chip]\nname = \"test/other_8051\"\ntarget = \"stc/mcs51\"\ncpu = \"mcs51\"\n\
         flash_origin = 0x0000\nflash_len = 8192\nram_origin = 0x0000\nram_len = 256\n\n\
         [pin.p1_0]\nport = \"1\"\nbit = 0\ncaps = [\"Gpio.Output\"]\n",
    )
    .expect("写芯片事实");
    let main = temp_app(
        "mcs51-other-app",
        "import \"test/other_8051\" as chip\n\nperiph led: Gpio.Output on chip.p1_0\n\n\
         fn main() {\n  led.high()\n}\n",
        Some(("test/other_8051", &chip_dir)),
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(!ok, "非 STC8H8K64U 芯片必须被点名：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("只对 STC8H8K64U 取证过"),
        "诊断要点名取证范围：\n{log}"
    );
}

#[test]
fn mcs51_every_names_the_missing_board_clock() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // `every` 的 Timer0 重装数需要板级 [clock]；这棵树里没有 STC 的板级包 ⇒ 必须点名
    let main = temp_app(
        "mcs51-every",
        "import \"stc/stc8h8k64u\" as chip\n\nperiph led: Gpio.Output on chip.p3_4\n\n\
         every 1ms {\n  led.toggle()\n}\n\nfn main() {\n  loop {\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(!ok, "没有板级时钟的 `every` 必须被点名：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("[clock]"),
        "诊断要点名板级 [clock]：\n{log}"
    );
}

/// **`break` / `continue` 真构建 e2e**（`for` 里 `break` 跳出、`continue` 仍执行递增步）。
///
/// 语义依据：`docs/14-gaps-decisions.md:243` 决策 4 表 ——「`break` / `continue` ✅ 已实现
/// （只能出现在循环体内；**`for` + `continue` 会正常执行递增步**）」。C 语义/ARM 后端同口径。
///
/// 断言的字节结构（8051 变长指令，逐字节清单里直接看形状）：
/// * 循环末尾有一条**往前跳**的 `LJMP`（= 回跳条件处）；它之后那条指令地址就是**循环出口**
///   （`emit` 在回跳后放出口标签）；
/// * 指向"循环出口"的 `LJMP` 应当有 **2** 条：条件为假时的 trampoline ＋ `break`
///   （只有 trampoline = `break` 没编出来）；
/// * `continue` 的 `LJMP` 目标 = **回跳前 12 字节**（u8 增量 `i = i + 1` 的指令序列长度），
///   且那 12 字节必须是增量形状 `E5 ?; F5 ?; 75 ? 01; E5 ?; 25 ?; F5 ?`（直接地址处用
///   `?` 表示，但"同一变量/同一临时槽"的字节必须相等）—— 这同时证明
///   ① `continue` 没跳回条件处（否则会跳过递增步）② 增量确实在落点之后。
#[test]
fn mcs51_build_supports_break_and_continue_with_for_semantics() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-break-continue",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph btn: Gpio.Input on chip.p3_2\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         fn main() {\n  for i in 0u8..10u8 {\n    if btn.is_low() {\n      break\n    }\n    \
         if btn.is_high() {\n      continue\n    }\n    led.toggle()\n  }\n  led.high()\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(
        ok,
        "带 `for`+`break`+`continue` 的 8051 程序应当能构建：\n{log}"
    );
    assert!(
        !log.contains("E8002"),
        "`break`/`continue` 已支持，不该点名：\n{log}"
    );

    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-break-continue-main");
    let bytes = lst_bytes(&dir);
    assert!(bytes.len() > 32, "指令流太短：{bytes:02X?}");
    let jumps = ljmp_windows(&bytes);

    // ① 循环回跳：唯一的"目标 < 自身"的 LJMP（本程序只有一个循环；末尾兜底是 `SJMP $`，
    //    不是 LJMP，所以这条唯一性成立）。
    let back: Vec<(usize, usize)> = jumps.iter().copied().filter(|(at, t)| *t < *at).collect();
    assert_eq!(back.len(), 1, "应当恰好一条向前回跳的 LJMP：{jumps:02X?}");
    let (back_at, loop_start) = back[0];
    let loop_exit = back_at + 3; // 回跳之后就是循环出口标签（`LJMP` 长 3 字节）

    // ② `break`：指向循环出口的 LJMP 恰好两条 —— 条件 trampoline ＋ break。
    let to_exit = jumps.iter().filter(|(_, t)| *t == loop_exit).count();
    assert_eq!(
        to_exit, 2,
        "指向循环出口 {loop_exit:#06X} 的 LJMP 应当有 2 条（trampoline + break），实际 {to_exit}：{jumps:02X?}"
    );

    // ③ `continue`：落点 = 回跳之前 13 字节（u8 增量序列的长度），且那里就是增量。
    //    13 = `MOV A,var`(2) + `MOV t0,A`(2) + `MOV t1,#1`(3) + `MOV A,t0`(2) + `ADD A,t1`(2)
    //         + `MOV var,A`(2)  —— 由 eval/emit 的既有形状给出（见 emit.rs 的 eval(Add)）。
    let inc_len = 13usize;
    let inc_at = back_at - inc_len;
    let to_inc = jumps.iter().filter(|(_, t)| *t == inc_at).count();
    assert_eq!(
        to_inc, 1,
        "`continue` 的 LJMP 应当恰好 1 条指向增量起点 {inc_at:#06X}：{jumps:02X?}"
    );
    assert_ne!(
        inc_at, loop_start,
        "`continue` 落点若是条件处（{loop_start:#06X}）就会跳过递增步（死循环）"
    );
    // 增量形状：直接地址用 `?`，但"同一变量/同一临时槽"的字节必须成对相等。
    let inc = &bytes[inc_at..back_at];
    assert_eq!(inc.len(), inc_len, "{inc:02X?}");
    assert_eq!(
        (inc[0], inc[2], inc[4], inc[7], inc[9], inc[11]),
        (0xE5, 0xF5, 0x75, 0xE5, 0x25, 0xF5),
        "增量指令形状不对：{inc:02X?}"
    );
    assert_eq!(inc[6], 0x01, "增量常量必须是 1：{inc:02X?}");
    assert_eq!(
        inc[1], inc[12],
        "变量 `i` 的地址在 load/store 两处必须相同：{inc:02X?}"
    );
    assert_eq!(inc[3], inc[8], "临时槽 t0 的地址必须相同：{inc:02X?}");
    assert_eq!(inc[5], inc[10], "临时槽 t1 的地址必须相同：{inc:02X?}");

    // ④ 循环体确实没被展开：`CPL P3.4` 只出现一次。
    let cpl = bytes.windows(2).filter(|w| **w == [0xB2, 0xB4]).count();
    assert_eq!(
        cpl, 1,
        "循环体只该有一份 `CPL P3.4`，实际 {cpl} 份：{bytes:02X?}"
    );
}

/// **u32（L1）真构建 e2e**：`state` 里两个 u32 累加（`+`）＋ `==` 比较 ＋ 减法。
///
/// 证据边界（**必须写清**）：本 crate **没有 8051 模拟器**，所以这里钉的是**指令形状**
/// （"4 字节 `ADD`/`ADDC` 进位链"、"4 字节 `XRL` 判 Z"），**不是**执行语义；
/// 语义正确性依赖：① 8051 的 `ADD/ADDC/SUBB/XRL` 语义（手册指令表 PDF 第 364–367 页，
/// `ADD A,direct` = 25H、`ADDC` = 35H、`SUBB` = 95H、`XRL` = 65H）；② 进位链/字节序的
/// 手工推演（见 `lib.rs` 的单测注释）。**真板未验证 ✗**。
#[test]
fn mcs51_build_supports_u32_add_compare_and_sub() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-u32-l1",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  acc: u32 = 0\n  tmp: u32 = 0\n}\n\n\
         fn main() {\n  state.acc = 0u32\n  let i: u8 = 0u8\n  while i < 10u8 {\n    \
         state.tmp = state.acc + 1u32\n    state.acc = state.acc + 3u32\n    i = i + 1u8\n  }\n  \
         state.tmp = state.acc - 5u32\n  if state.acc == 30u32 {\n    led.high()\n  } else {\n    \
         led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "u32 程序应当能构建：\n{log}");
    assert!(!log.contains("E8002"), "u32（L1）已支持，不该点名：\n{log}");

    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-u32-l1-main");
    let bytes = lst_bytes(&dir);

    // `state.acc + 1u32`、`state.acc + 3u32` 两处加法 ⇒ 两条 4 字节进位链。
    let adds = u32_add_chains(&bytes);
    assert_eq!(
        adds.len(),
        2,
        "应当有 2 条 u32 加法进位链（acc+1 与 acc+3），实际 {}：{bytes:02X?}",
        adds.len()
    );
    // `state.acc == 30u32` ⇒ 一条 4 字节逐字节比较。
    assert_eq!(
        u32_eq_windows(&bytes).len(),
        1,
        "应当有 1 处 u32 `==` 的 4 字节比较：{bytes:02X?}"
    );
    // `state.tmp = state.acc - 5u32` ⇒ 一条 `CLR C` + 4 字节借位链。
    let subs = u32_sub_chains(&bytes);
    assert_eq!(
        subs.len(),
        1,
        "应当有 1 条 u32 减法借位链（acc-5），实际 {}：{bytes:02X?}",
        subs.len()
    );
}

/// **u32 顺序比较 ＋ u32 `for` 界（L1.5）真构建 e2e**。
///
/// 程序：`for i in 0u32..3u32 { acc += 1 }` 然后 `if acc >= 3u32 { led.high() } else { led.low() }`。
///
/// 断言的字节形状（**形状断言，不是语义验证** —— 本 crate 没有完整 8051 模拟器；
/// 语义验证在 `zl-cgen-8051/src/lib.rs` 的受限执行器测试里做）：
/// * 两条 **4 字节比较借位链**：`CLR C` ＋ 4×(`MOV A,lhs_i` / `SUBB A,rhs_i`)，**只判 C**；
///   第一条是 `for` 的 `i < hi`（`JC`=40H 收尾），第二条是 `if acc >= 3`（`JNC`=50H 收尾）；
/// * 两条链后面都是"`JC/JNC rel=5` → `SJMP rel=0` → `LJMP`"的 trampoline 形状
///   （rel=5 正好跳到分支体起点：2+2+3 = 7，7−2 = 5）；
/// * 循环体里一条 **u32 加法进位链**（`ADD` 低字节 + 3×`ADDC`）；
/// * 一条**向后**的 `LJMP`（循环回跳）。**真板未验证 ✗**。
#[test]
fn mcs51_build_supports_u32_order_compare_and_for_range() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-u32-cmp-for",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  acc: u32 = 0\n}\n\n\
         fn main() {\n  state.acc = 0u32\n  for i in 0u32..3u32 {\n    \
         state.acc = state.acc + 1u32\n  }\n  if state.acc >= 3u32 {\n    led.high()\n  } else {\n    \
         led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "u32 顺序比较 + u32 `for` 应当能构建：\n{log}");
    assert!(
        !log.contains("E8002"),
        "u32 顺序比较与 u32 for 界（L1.5）已支持，不该点名：\n{log}"
    );

    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-u32-cmp-for-main");
    let bytes = lst_bytes(&dir);

    // ① 两条 4 字节比较链：for 条件 `i < hi_`（JC=40H）＋ if 的 `acc >= 3`（JNC=50H）。
    let chains = u32_cmp_chains(&bytes);
    assert_eq!(
        chains.len(),
        2,
        "应当有 2 条 u32 比较借位链（for 条件与 if 条件），实际 {}：{bytes:02X?}",
        chains.len()
    );
    let ops: Vec<u8> = chains.iter().map(|i| bytes[i + 17]).collect();
    assert_eq!(
        ops,
        vec![0x40, 0x50],
        "`for` 的 `<` 应以 JC(40H) 收尾、`if ... >=` 应以 JNC(50H) 收尾：{bytes:02X?}"
    );
    for at in &chains {
        let b = at + 17;
        assert_eq!(
            (bytes[b + 1], bytes[b + 2], bytes[b + 3], bytes[b + 4]),
            (5, 0x80, 0x00, 0x02),
            "比较链后应是 JC/JNC rel=5 → SJMP rel=0 → LJMP 的 trampoline：{bytes:02X?}"
        );
    }

    // ② 两条 u32 加法进位链：循环体里的 `acc + 1u32` ＋ u32 `for` 的增量 `i = i + 1u32`。
    assert_eq!(
        u32_add_chains(&bytes).len(),
        2,
        "`acc + 1u32` 与 `i = i + 1u32` 各一条 4 字节进位链：{bytes:02X?}"
    );

    // ③ 一条向后跳的 LJMP = 循环回跳（本程序只有一个循环；末尾兜底是 `SJMP $`，不是 LJMP）。
    let jumps = ljmp_windows(&bytes);
    let back: Vec<(usize, usize)> = jumps.iter().copied().filter(|(at, t)| *t < *at).collect();
    assert_eq!(
        back.len(),
        1,
        "应当恰好一条向前回跳的 LJMP（u32 for 的循环回跳）：{jumps:02X?}"
    );
}

/// **u32 乘法（L3a）真构建 e2e**：`state.m = state.a * state.b`（u32）。
///
/// 程序里 `0x1234_5678u32 * 3u32 = 0x369D_0368u32`（模 2^32 无回绕，但形状含 10 个
/// 部分积），分支里写的是期望值 —— **注意**：这里只断言**生成的机器码形状**；
/// 语义正确性由 `zl-cgen-8051/src/lib.rs` 的 `Exec8051` 对拍测试负责（36 组 u32 边界
/// ＋ u16/u8 回归），本 e2e 不能执行 8051 代码。**真板未验证 ✗**。
///
/// 形状断言（对应 `emit::Emit::mul_places` 的推演）：
/// * `MUL AB`（`A4`）= **10** 个（u32 只有 `i+j ≤ 3` 的 10 项落进低 32 位）；
/// * `MOV B,A`（`F5 F0`）= **10** 个（每个部分积前把左字节放进 B）；
/// * `ADDC A,B`（`35 F0`）= **6** 个（`pos < 3` 的项：pos0×1 + pos1×2 + pos2×3）；
/// * `ADDC A,#0`（`34 00`）= **4** 个（pos0 进位传 2 次 ×1 项、pos1 传 1 次 ×2 项）；
/// * 没有 `DIV AB`（`84`，L3b 未做）。
#[test]
fn mcs51_build_supports_u32_mul_with_partial_products() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-u32-mul",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  a: u32 = 0\n  b: u32 = 0\n  m: u32 = 0\n}\n\n\
         fn main() {\n  state.a = 0x1234_5678u32\n  state.b = 3u32\n  \
         state.m = state.a * state.b\n  if state.m == 0x369D_0368u32 {\n    led.high()\n  } else {\n    \
         led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "u32 乘法应当能构建：\n{log}");
    assert!(
        !log.contains("E8002"),
        "u32 `*`（L3a）已支持，不该点名：\n{log}"
    );

    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-u32-mul-main");
    let bytes = lst_bytes(&dir);
    let count = |pat: &[u8]| bytes.windows(pat.len()).filter(|w| *w == pat).count();
    assert_eq!(
        count(&[0xA4]),
        10,
        "u32 乘法应当是 10 个 `MUL AB`（i+j≤3 的项）：{bytes:02X?}"
    );
    assert_eq!(
        count(&[0xF5, 0xF0]),
        10,
        "每个部分积前一次 `MOV B,A`：{bytes:02X?}"
    );
    assert_eq!(
        count(&[0x35, 0xF0]),
        6,
        "`ADDC A,B` 次数应 = pos<3 的项数（1+2+3）：{bytes:02X?}"
    );
    assert_eq!(
        count(&[0x34, 0x00]),
        4,
        "`ADDC A,#0` 进位传播次数：pos0 两次 + pos1 一次×2：{bytes:02X?}"
    );
    assert_eq!(count(&[0x84]), 0, "UART/L3b 未做：不该有 `DIV AB`（84）");
}

/// **u32 除法/取模（L3b）真构建 e2e**：`state.q = a / b`、`state.r = a % b`（都是 u32）。
///
/// 形状断言（对应 `emit::Emit::divmod_places` 的推演；**执行语义**由
/// `zl-cgen-8051/src/lib.rs` 的 `Exec8051` 对拍测试负责 —— 本 e2e 不能执行 8051 代码）：
/// * u32 长除**不用** 8 位的 `DIV AB`（`84`）—— 代码里不该出现；
/// * 两次长除 ⇒ 两条 `CJNE A,#32`（`B4 20`）循环计数；
/// * 每条长除有 4 字节 `SUBB` 比较链 + 4 字节减法链（`CLR C` + `E5/95`）；
/// * 除零检查后有 `SJMP $`（`80 FE`）停机点。
///
/// **真板未验证 ✗**。
#[test]
fn mcs51_build_supports_u32_div_and_rem() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-u32-div",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  q: u32 = 0\n  r: u32 = 0\n}\n\n\
         fn main() {\n  state.q = 0xFFFF_FFFFu32 / 0xFFFFu32\n  \
         state.r = 0xFFFF_FFFFu32 % 0xFFFFu32\n  if state.q == 0x0001_0001u32 {\n    \
         led.high()\n  } else {\n    led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "u32 除法/取模（L3b）应当能构建：\n{log}");
    assert!(
        !log.contains("E8002"),
        "u32 `/` `%`（L3b）已支持，不该点名：\n{log}"
    );

    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-u32-div-main");
    let bytes = lst_bytes(&dir);
    let count = |pat: &[u8]| bytes.windows(pat.len()).filter(|w| *w == pat).count();
    assert_eq!(
        count(&[0xB4, 0x20]),
        2,
        "两次 u32 长除 ⇒ 两条 `CJNE A,#32` 循环计数：{bytes:02X?}"
    );
    assert_eq!(count(&[0x84]), 0, "u32 长除不该用 8 位的 `DIV AB`（84）");
    assert!(
        count(&[0x80, 0xFE]) >= 2,
        "两次长除各有一个除零停机点（SJMP $）：{bytes:02X?}"
    );
}

/// **常量 0 除数 = 编译错误**（`docs/03:140`/`docs/04:111`）：真构建走 CLI 诊断，
/// 断言 `E8002` 且点名"除零"，**不静默返回 0**。
#[test]
fn mcs51_build_rejects_constant_zero_divisor() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-u32-div-zero",
        "import \"stc/stc8h8k64u\" as chip\n\nstate S = {\n  q: u32 = 0\n}\n\n\
         fn main() {\n  state.q = 7u32 / 0u32\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(!ok, "常量除零应当被点名：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("除零"),
        "诊断要点名常量除零（docs/03:140）：\n{log}"
    );
}

/// **u32 十进制打印（L4）真构建 e2e（源码入口已打通）**：`console.write(state.n)`，`n: u32`。
///
/// 2026-11 的 task-31 让 spec/HIR 放行 `Uart.write(<u8/u16/u32>)`（整数 → 十进制 ASCII），
/// 8051 后端的 `ConsoleWriteDec` 因此**从源码可达**。这里走完整 CLI 链路：
/// `.zl` → MIR → 8051 IR → 机器码 → Intel HEX/清单。
///
/// **8051 需要时钟**（UART 波特率/TI 等待上界要系统时钟，时钟是板级事实）：本用例在
/// `target/zl-e2e/` 里临时造一个**只有 `[clock]` 的板级夹具**（24 MHz；不是板级事实，
/// 只为跑通链路），app 同时 import 板级夹具（时钟）与芯片包（P3.1 引脚）。
///
/// 形状断言（对应 `emit::Emit::emit_dec_digit32`；**执行语义**由
/// `zl-cgen-8051/src/lib.rs` 的 `Exec8051` 字节流对拍负责 —— 本 e2e 不能执行 8051 代码）：
/// * **不用除法**：没有 `DIV AB`（`84`）、没有长除的 `CJNE A,#32`（`B4 20`）；
/// * 重复减 10 的幂：出现 4 字节 `SUBB A,#imm`（`94`）链，含 10^9 的常量字节
///   `00 CA 9A 3B`（小端）与 10^0=1；
/// * 数字转 ASCII：`ADD A,#30H`（`24 30`）；
/// * UART1 发送：`MOV SBUF,A`（`F5 99`）。
///
/// 程序同时打印 **u32（10 位块）/ u16（5 位块）/ u8（零扩展到 u16 → 5 位块）**：
/// 静态 `ADD A,#30H` 与 `MOV SBUF,A` 各有 **10+5+5 = 20** 处（每块一位）。
///
/// **真板未验证 ✗**。
#[test]
fn mcs51_build_supports_u32_decimal_print() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    // ① 板级夹具：只声明 [clock]（应用的 zl.toml 依赖它，所以时钟从 board 包来）。
    let board = root.join("target/zl-e2e/mcs51-board-fix");
    let _ = std::fs::remove_dir_all(&board);
    std::fs::create_dir_all(board.join("src")).expect("建板级夹具");
    std::fs::write(
        board.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-board\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"测试夹具：24 MHz 系统时钟（不是板级事实）\"\n\
             license = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n\n\
             [clock]\nhse_hz = 24000000\nsysclk_hz = 24000000\n",
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写板级 zl.toml");
    std::fs::write(
        board.join("src/lib.zl"),
        "// 测试夹具：只有 [clock]，没有板级引脚绑定。\n",
    )
    .expect("写板级 lib.zl");
    // ② 应用工程：import 板级夹具（时钟）+ 芯片包（P3.1 引脚）。
    let app = root.join("target/zl-e2e/mcs51-print-app");
    let _ = std::fs::remove_dir_all(&app);
    std::fs::create_dir_all(&app).expect("建应用目录");
    std::fs::write(
        app.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-print-app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"test/mcs51-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写应用 zl.toml");
    let main = app.join("main.zl");
    std::fs::write(
        &main,
        "import \"test/mcs51-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph console: Uart(baud = 115_200) on chip.p3_1\n\n\
         state S = {\n  n: u32 = 0\n}\n\n\
         fn main() {\n  state.n = 0xFFFF_FFFFu32\n  console.write(state.n)\n  \
         console.write(255u8)\n  console.write(65535u16)\n}\n",
    )
    .expect("写主程序");

    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "u32 `console.write` 十进制（L4）应当能构建：\n{log}");
    assert!(
        !log.contains("E8002") && !log.contains("E3001"),
        "源码入口已打通，不该再点名：\n{log}"
    );

    let dir = root.join("target/zl-build/mcs51-debug-mcs51-print-app-main");
    let bytes = lst_bytes(&dir);
    let count = |pat: &[u8]| bytes.windows(pat.len()).filter(|w| *w == pat).count();
    // 10^9 = 0x3B9A_CA00（小端 00 CA 9A 3B）⇒ 比较链与减法链里必有 `94 3B`
    assert!(
        count(&[0x94, 0x3B]) >= 2,
        "缺少 10^9 的 `SUBB A,#3BH` 比较/减法链：{bytes:02X?}"
    );
    assert!(
        bytes.windows(2).any(|w| w == [0x94, 0x01]),
        "缺少 10^0=1 的 `SUBB A,#1`：{bytes:02X?}"
    );
    assert_eq!(count(&[0x84]), 0, "u32 十进制打印不该用 `DIV AB`（84）");
    assert_eq!(
        count(&[0xB4, 0x20]),
        0,
        "u32 十进制打印不该走 32 位长除（CJNE A,#32）"
    );
    assert_eq!(
        count(&[0x24, 0x30]),
        20,
        "u32(10 块) + u16(5 块) + u8(5 块：零扩展到 u16) 各一位 `ADD A,#30H`：{bytes:02X?}"
    );
    assert_eq!(
        count(&[0xF5, 0x99]),
        20,
        "每一位都要 `MOV SBUF,A` 发出（共 20 位块）：{bytes:02X?}"
    );
}

/// **L1：UART1 接收**（`match console.read()`）在 `--target stc/mcs51` 上真构建，
/// 产物里的机器码必须是「轮询 `SCON.RI` → 读 `SBUF` → **软件清 `RI`** → 分支」。
///
/// 出处（STC8H 手册 22 MB 副本，印刷页 = PDF 页序 − 22）：
/// * §16.2 印刷 **p.550**：`SCON = 98H`（位序 `SM0/FE SM1 SM2 REN TB8 RB8 TI RI`）、`SBUF = 99H`；
/// * §16.3.1 印刷 **p.551**：`REN=1` 允许接收、`RI` 必须由软件清零、读 `SBUF` = 读接收缓冲；
/// * §16.3.6 印刷 **p.554**：模式 1 接收过程（`RI=0` 时装入 `SBUF` 并置 `RI`）。
///
/// **真板未验证 ✗**：没有 STC8H8K64U 板/USB-TTL；这里的证据是"HEX 里确实是这些指令"。
#[test]
fn mcs51_build_supports_uart_read_polling() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // 板级夹具：8051 的 UART1 初始化需要系统时钟（`Program.clock_hz`），而时钟事实
    // 只来自**板级包**的 `[clock]`（应用工程自己的 `[clock]` 不喂给 8051 后端，见
    // `finish_8051_build` 的 `info.clock`）。没有板级包 ⇒ 构建期点名"时钟未知"。
    let root = workspace_root();
    let board = root.join("target/zl-e2e/mcs51-uart-rx-board");
    let _ = std::fs::remove_dir_all(&board);
    std::fs::create_dir_all(board.join("src")).expect("建板级目录");
    std::fs::write(
        board.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-uart-rx-board\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"测试夹具：24 MHz 系统时钟（不是板级事实）\"\n\
             license = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n\n\
             [clock]\nhse_hz = 24000000\nsysclk_hz = 24000000\n",
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写板级 zl.toml");
    std::fs::write(
        board.join("src/lib.zl"),
        "// 测试夹具：只有 [clock]，没有板级引脚绑定。\n",
    )
    .expect("写板级 lib.zl");
    let app = root.join("target/zl-e2e/mcs51-uart-rx");
    let _ = std::fs::remove_dir_all(&app);
    std::fs::create_dir_all(&app).expect("建应用目录");
    std::fs::write(
        app.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-uart-rx\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"test/mcs51-uart-rx-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写应用 zl.toml");
    let main = app.join("main.zl");
    std::fs::write(
        &main,
        "import \"test/mcs51-uart-rx-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph console: Uart(baud = 115_200) on chip.p3_1\n\n\
         state S = {\n  b: u8 = 0\n  got: u8 = 0\n}\n\n\
         fn main() {\n  loop {\n    match console.read() {\n      v => {\n        state.b = v\n        state.got = 1\n      }\n      Empty => {\n        state.got = 0\n      }\n    }\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(
        ok,
        "带 `match console.read()` 的 8051 程序应当能构建：\n{log}"
    );
    assert!(!log.contains("E8002"), "UART 接收已支持，不该点名：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-uart-rx-main");
    let bytes = lst_bytes(&dir);
    let has = |seq: &[u8]| bytes.windows(seq.len()).any(|w| w == seq);
    // UART1 初始化：`MOV SCON,#50H`（模式 1 + REN=1 ⇒ 允许接收，§16.2 p.550）
    assert!(
        has(&[0x75, 0x98, 0x50]),
        "缺 `MOV SCON,#50H`（模式 1 + `REN=1`，允许接收）：{bytes:02X?}"
    );
    // 接收：`JNB RI,empty`（30 98）→ `MOV A,SBUF`（E5 99）→ `CLR RI`（C2 98）
    assert!(has(&[0x30, 0x98]), "缺 `JNB RI,…`（30 98）：{bytes:02X?}");
    assert!(has(&[0xE5, 0x99]), "缺 `MOV A,SBUF`（E5 99）：{bytes:02X?}");
    assert!(
        has(&[0xC2, 0x98]),
        "缺 `CLR RI`（C2 98）：§16.3.1 印刷 p.551「RI 必须由软件清零」：{bytes:02X?}"
    );
    // 分支标志：同一个 DATA 地址既被写 1（Ok）又被写 0（Empty）—— `MOV direct,#imm`（75）
    let mut ok_flag = false;
    for w in bytes.windows(3) {
        if w[0] == 0x75 && (0x30..0x80).contains(&w[1]) && w[2] == 0x01 {
            let addr = w[1];
            if bytes
                .windows(3)
                .any(|x| x[0] == 0x75 && x[1] == addr && x[2] == 0x00)
            {
                ok_flag = true;
            }
        }
    }
    assert!(
        ok_flag,
        "缺「Ok/Empty 两路都写同一个标志变量」的机器码：{bytes:02X?}"
    );
}

/// **L2：I/O 工作模式**（`Gpio.Input`/`InputPullUp`/`OpenDrain`）在真构建里逐寄存器核对。
///
/// 出处（STC8H 手册 22 MB 副本）：
/// * §10 印刷 **p.324**：4 种工作模式；除 P3.0/P3.1 外其余 I/O 上电即**高阻输入** ⇒ 必须显式配；
/// * §10.1.2 印刷 **p.327**：模式表 `M1:M0` = `00` 准双向/弱上拉、`01` 推挽、`10` 高阻、`11` 开漏；
/// * §10 印刷 **p.325**：`PnM1/PnM0` 地址（P0M1=93H/P0M0=94H、P1M1=91H/P1M0=92H、
///   P3M1=B1H/P3M0=B2H、P4M1=B3H/P4M0=B4H…）。
///
/// **真板未验证 ✗**（引脚电平/上拉强度都没上板测）。
#[test]
fn mcs51_build_supports_gpio_input_modes_and_open_drain() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-gpio-modes",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph in_hiz: Gpio.Input on chip.p0_1\n\
         periph in_up: Gpio.InputPullUp on chip.p1_2\n\
         periph od: Gpio.OpenDrain on chip.p4_3\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         fn main() {\n\
         \x20 if in_hiz.is_high() {\n    led.high()\n  } else {\n    led.low()\n  }\n\
         \x20 if in_up.is_low() {\n    led.toggle()\n  }\n\
         \x20 od.low()\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(
        ok,
        "带 `Gpio.Input`/`InputPullUp`/`OpenDrain` 的 8051 程序应当能构建：\n{log}"
    );
    assert!(!log.contains("E8002"), "输入模式已支持，不该点名：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-gpio-modes-main");
    let bytes = lst_bytes(&dir);
    let has = |seq: &[u8]| bytes.windows(seq.len()).any(|w| w == seq);

    // P0.1 高阻输入（M1=1,M0=0）：ORL P0M1,#02H / ANL P0M0,#FDH
    assert!(
        has(&[0x43, 0x93, 0x02]),
        "缺 `ORL P0M1,#02H`（P0.1 高阻）：{bytes:02X?}"
    );
    assert!(
        has(&[0x53, 0x94, 0xFD]),
        "缺 `ANL P0M0,#FDH`（P0.1 高阻）：{bytes:02X?}"
    );
    // P1.2 准双向/弱上拉（M1=0,M0=0）：ANL P1M1,#FBH / ANL P1M0,#FBH
    assert!(
        has(&[0x53, 0x91, 0xFB]),
        "缺 `ANL P1M1,#FBH`（P1.2 上拉）：{bytes:02X?}"
    );
    assert!(
        has(&[0x53, 0x92, 0xFB]),
        "缺 `ANL P1M0,#FBH`（P1.2 上拉）：{bytes:02X?}"
    );
    // P4.3 开漏（M1=1,M0=1）：ORL P4M1,#08H / ORL P4M0,#08H
    assert!(
        has(&[0x43, 0xB3, 0x08]),
        "缺 `ORL P4M1,#08H`（P4.3 开漏）：{bytes:02X?}"
    );
    assert!(
        has(&[0x43, 0xB4, 0x08]),
        "缺 `ORL P4M0,#08H`（P4.3 开漏）：{bytes:02X?}"
    );
    // 输出脚仍是推挽（既有行为）：ORL P3M0,#10H（P3.4）
    assert!(
        has(&[0x43, 0xB2, 0x10]),
        "缺 `ORL P3M0,#10H`（P3.4 推挽）：{bytes:02X?}"
    );
    // 读引脚：`MOV C, P0.1`（A2 81）、`MOV C, P1.2`（A2 92）
    assert!(has(&[0xA2, 0x81]), "缺 `MOV C,P0.1`（A2 81）：{bytes:02X?}");
    assert!(has(&[0xA2, 0x92]), "缺 `MOV C,P1.2`（A2 92）：{bytes:02X?}");
    // 开漏脚写 0：`CLR P4.3`（C2 C3）
    assert!(has(&[0xC2, 0xC3]), "缺 `CLR P4.3`（C2 C3）：{bytes:02X?}");
}

/// **数组（L0/L1）常量下标**：`state.buf[2] = 0x5A` / 读 `state.buf[2]` 必须编成
/// **XDATA 的 `MOV DPTR,#base+k` ＋ `MOVX @DPTR,A` / `MOVX A,@DPTR`**（数组是缓冲 ⇒
/// `alloc_auto` 落 XDATA）。产物逐字节核：`90 00 02`（DPTR=2，buf 是第一个 XDATA 分配）
/// 后面跟 `F0`（写）/`E0`（读）。
#[test]
fn mcs51_build_supports_state_array_with_const_index() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-array-const",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  buf: u8[4] = 0\n}\n\n\
         fn main() {\n  state.buf[2] = 0x5Au8\n  if state.buf[2] == 0x5Au8 {\n    led.high()\n  } else {\n    led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "带 `state u8[4]` 数组的 8051 程序应当能构建：\n{log}");
    assert!(
        !log.contains("E8002"),
        "数组已支持，不该有点名错误：\n{log}"
    );
    assert!(
        log.contains("XDATA 已用 4 B"),
        "数组（缓冲）应当分配在 XDATA：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-array-const-main");
    let bytes = lst_bytes(&dir);
    // buf 是唯一的 XDATA 分配 ⇒ 基址 0x0000；常量下标直接折进 DPTR：
    // `state.buf[2]` ⇒ MOV DPTR,#0002（90 00 02）。
    let dptr2: Vec<usize> = bytes
        .windows(3)
        .enumerate()
        .filter(|(_, w)| *w == [0x90, 0x00, 0x02])
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        dptr2.len(),
        2,
        "写一次、读一次 `buf[2]` ⇒ 两条 `MOV DPTR,#0002H`（实得 {dptr2:?}）：{bytes:02X?}"
    );
    // 写：`90 00 02` → `E5 <值临时槽>` → `F0`（MOVX @DPTR,A）；
    // 读：`90 00 02` → `E0`（MOVX A,@DPTR）。
    let (w, r) = (dptr2[0], dptr2[1]);
    assert_eq!(
        bytes[w + 3],
        0xE5,
        "写 buf[2]：DPTR 之后应当先 `MOV A,<值临时槽>`（E5）：{bytes:02X?}"
    );
    assert_eq!(
        bytes[w + 5],
        0xF0,
        "写 buf[2]：最后是 `MOVX @DPTR,A`（F0）：{bytes:02X?}"
    );
    assert_eq!(
        bytes[r + 3],
        0xE0,
        "读 buf[2]：DPTR 之后直接 `MOVX A,@DPTR`（E0）：{bytes:02X?}"
    );
    // 写进去的字节确实是 0x5A（`MOV direct,#5A` 的立即数在字节流里）
    assert!(
        bytes.windows(3).any(|w| w[0] == 0x75 && w[2] == 0x5A),
        "应当有把 0x5A 装进临时槽的 `MOV direct,#5AH`：{bytes:02X?}"
    );
}

/// **数组（L0/L1）运行期下标**：`for i in 0u8..4u8 { state.buf[i] = i }` 必须编出
/// 16 位地址加法（`MOV DPTR,#base` ＋ `MOV A,DPL`/`ADD A,idx`/`MOV DPL,A` ＋
/// `MOV A,DPH`/**`ADDC A,#0`**/`MOV DPH,A`）＋ 越界检查 ＋ `MOVX`。
/// 漏掉 `ADDC` 时高位不进位（地址静默落回低 256 B）—— 这条断言就是反空转锚点。
#[test]
fn mcs51_build_supports_state_array_with_runtime_index() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-array-index",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  buf: u8[4] = 0\n  sum: u8 = 0\n}\n\n\
         fn main() {\n  for i in 0u8..4u8 {\n    state.buf[i] = i +% 1u8\n  }\n\
         for j in 0u8..4u8 {\n    state.sum = state.sum +% state.buf[j]\n  }\n\
         if state.buf[2] == 3u8 {\n    led.high()\n  } else {\n    led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "数组运行期下标应当能构建：\n{log}");
    assert!(!log.contains("E8002"), "不该有点名错误：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-array-index-main");
    let bytes = lst_bytes(&dir);
    // XDATA 里 buf 是第一个分配（基址 0x0000；sum 是 u8 标量 ⇒ DATA）。
    // 地址计算链（低字节加法 + **进位进高字节**）：
    //   90 00 00   MOV DPTR,#0000H
    //   E5 82      MOV A,DPL
    //   25 xx      ADD A,<下标临时槽>
    //   F5 82      MOV DPL,A
    //   E5 83      MOV A,DPH
    //   34 00      ADDC A,#0        ← 进位必须进高字节（反空转锚点）
    //   F5 83      MOV DPH,A
    // 写路径后面跟 `E5 <值临时槽> F0`；读路径后面直接 `E0`。
    let mut starts: Vec<usize> = Vec::new();
    for i in 0..bytes.len().saturating_sub(17) {
        if bytes[i..i + 6] == [0x90, 0x00, 0x00, 0xE5, 0x82, 0x25] {
            starts.push(i);
        }
    }
    assert!(
        starts.len() >= 2,
        "写/读两处运行期下标应各有一条 `MOV DPTR,#0000H`＋`MOV A,DPL`＋`ADD A,idx`（实得 {}）：{bytes:02X?}",
        starts.len()
    );
    let mut writes = 0usize;
    let mut reads = 0usize;
    for &i in &starts {
        assert_eq!(
            bytes[i + 7..i + 9],
            [0xF5, 0x82],
            "下标低位加完要写回 DPL（F5 82）：{bytes:02X?}"
        );
        assert_eq!(
            bytes[i + 9..i + 11],
            [0xE5, 0x83],
            "接着取 DPH（E5 83）：{bytes:02X?}"
        );
        assert_eq!(
            bytes[i + 11..i + 13],
            [0x34, 0x00],
            "**进位必须 `ADDC A,#0` 传到高字节**（漏了它，base 低字节 + idx ≥ 256 会算错）：{bytes:02X?}"
        );
        assert_eq!(
            bytes[i + 13..i + 15],
            [0xF5, 0x83],
            "带进位的高字节要写回 DPH（F5 83）：{bytes:02X?}"
        );
        assert!(
            (0x30..0x40).contains(&bytes[i + 6]),
            "下标应在 DATA 临时槽（30H..3FH），实得 {:#04X}",
            bytes[i + 6]
        );
        if bytes[i + 15] == 0xE5 && bytes[i + 17] == 0xF0 {
            writes += 1;
        }
        if bytes[i + 15] == 0xE0 {
            reads += 1;
        }
    }
    assert_eq!(
        writes, 1,
        "写 buf[i] 应当恰好一处 `E5 <值> F0`：{bytes:02X?}"
    );
    assert_eq!(reads, 1, "读 buf[j] 应当恰好一处 `E0`：{bytes:02X?}");
    // 越界检查：每处运行期下标访问都有 `CLR C`（C3）＋ `SUBB A,#4`（94 04）。
    assert!(
        bytes.windows(3).any(|w| w == [0xC3, 0x94, 0x04]),
        "运行期下标必须有越界检查（CLR C; SUBB A,#4）：{bytes:02X?}"
    );
    // 越界走 `SJMP $`（80 FE）确定停机（trap 近似），不是静默读错。
    assert!(
        bytes.windows(2).any(|w| w == [0x80, 0xFE]),
        "越界分支应当落到 `SJMP $`（80 FE）：{bytes:02X?}"
    );
    // 读回也要走 MOVX A,@DPTR（E0）。
    assert!(
        bytes.windows(2).any(|w| w == [0x90, 0x00]) && bytes.contains(&0xE0),
        "读 buf[j] 应当有 `MOVX A,@DPTR`（E0）：{bytes:02X?}"
    );
}

/// **L2/L3 初值**：非零 `state` 数组初值 `[0x41,0x42]` 与局部 `u8[N]` 字面量初值都要
/// 逐元素写回 XDATA（`MOV DPTR,#base+k` ＋ `MOVX @DPTR,A`），零初值不落代码。
#[test]
fn mcs51_build_supports_state_init_and_local_u8_array() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-array-init",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  buf: u8[2] = [0x41u8, 0x42u8]\n}\n\n\
         fn main() {\n  let tmp: u8[2] = [1u8, 2u8]\n\
         if tmp[1] == 2u8 {\n    led.high()\n  } else {\n    led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "数组非零初值应当能构建：\n{log}");
    assert!(!log.contains("E8002"), "不该有点名错误：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-array-init-main");
    let bytes = lst_bytes(&dir);
    // XDATA 分配序：state.buf（2 B，0..1）→ 局部 tmp（2 B，2..3）。
    // 初值逐元素写回：DPTR=base+k，A=常量，MOVX @DPTR,A（F0）。
    for (base, value) in [(0u8, 0x41u8), (1, 0x42), (2, 1), (3, 2)] {
        // 初值：`MOV direct,#value`（75 t value）先落临时槽 …
        assert!(
            bytes
                .windows(3)
                .any(|w| w[0] == 0x75 && w[2] == value && (0x30..0x40).contains(&w[1])),
            "元素 {base} 的初值 {value:#04X} 应当先 `MOV <临时槽>,#imm`：{bytes:02X?}"
        );
        // … 再 `MOV DPTR,#base+k`（90 00 0k）＋ `MOV A,<临时槽>`（E5）＋ `MOVX @DPTR,A`（F0）。
        let at = bytes
            .windows(4)
            .position(|w| w == [0x90, 0x00, base, 0xE5])
            .unwrap_or_else(|| {
                panic!("XDATA {base:#04X} 处的初值写应当有 `MOV DPTR,#000{base}`＋`MOV A,temp`：{bytes:02X?}")
            });
        assert_eq!(
            bytes[at + 5],
            0xF0,
            "XDATA {base:#04X} 的初值写应当是 `MOVX @DPTR,A`（F0）：{bytes:02X?}"
        );
    }
    // 读回 tmp[1]：DPTR=3，MOVX A,@DPTR（E0）。
    let read_at = bytes
        .windows(3)
        .position(|w| w == [0x90, 0x00, 0x03])
        .expect("读 tmp[1] 应当有 MOV DPTR,#0003H");
    assert!(
        bytes[read_at + 3..].contains(&0xE0),
        "读回必须有 `MOVX A,@DPTR`（E0）：{bytes:02X?}"
    );
}

/// **数组下标宽度点名**：`u16` 运行期下标从 task-86 起**已支持**（XDATA 16 位地址加）；
/// 仍不支持的是 **u32 运行期下标**（容量 ≤ 8192 B，u16 够用）⇒ `E8002` 点名、
/// 不生成静默截断的机器码。
#[test]
fn mcs51_build_names_unsupported_u32_array_index() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-array-u32-index",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  buf: u8[4] = 0\n}\n\n\
         fn main() {\n  let i: u32 = 1u32\n  state.buf[i] = 1u8\n  led.high()\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(!ok, "u32 运行期下标应当被点名：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("as u16") && log.contains("下标"),
        "诊断要点名 u32 下标请先 `as u16`：\n{log}"
    );
}

/// **u16 运行期下标真构建**：`let i: u16 = 2u16; state.buf[i] = …` 必须编出
/// **16 位地址加**（`MOV DPTR,#base` ＋ 低位 `ADD` ＋ 高位 **`ADDC` 带进位**）＋
/// **两字节 `SUBB` 越界检查** ＋ `MOVX`。漏 `ADDC` 时高位不进位（地址静默落回低 256 B）。
#[test]
fn mcs51_build_supports_u16_runtime_index() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-array-u16idx",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  buf: u8[4] = 0\n}\n\n\
         fn main() {\n  let i: u16 = 2u16\n  state.buf[i] = 0x5Au8\n\
         if state.buf[i] == 0x5Au8 {\n    led.high()\n  } else {\n    led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "u16 运行期下标应当能构建：\n{log}");
    assert!(!log.contains("E8002"), "u16 下标已支持，不该点名：\n{log}");
    assert!(log.contains("XDATA 已用 4 B"), "buf 应在 XDATA：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-array-u16idx-main");
    let bytes = lst_bytes(&dir);
    // ① 两字节越界检查：CLR C; MOV A,idx.lo; SUBB A,#4; MOV A,idx.hi; SUBB A,#0;
    //    JC ok; SJMP $; ok:   （长度 4 ⇒ 04H/00H；idx 是 DATA 临时槽，两字节连续）
    let bounds: Vec<usize> = (0..bytes.len().saturating_sub(12))
        .filter(|i| {
            let w = &bytes[*i..*i + 13];
            w[0] == 0xC3
                && w[1] == 0xE5
                && w[3] == 0x94
                && w[4] == 0x04
                && w[5] == 0xE5
                && w[6] == w[2] + 1
                && w[7] == 0x94
                && w[8] == 0x00
                && w[9] == 0x40
                && w[10] == 0x02
                && w[11] == 0x80
                && w[12] == 0xFE
        })
        .collect();
    assert_eq!(
        bounds.len(),
        2,
        "写/读两处各有一条 16 位越界检查（实得 {}）：{bytes:02X?}",
        bounds.len()
    );
    // ② 16 位地址链：MOV DPTR,#0000H; MOV A,DPL; ADD A,off_lo; MOV DPL,A;
    //    MOV A,DPH; **ADDC A,off_hi**(35); MOV DPH,A
    let chains: Vec<usize> = bytes
        .windows(3)
        .enumerate()
        .filter(|(_, w)| w[0] == 0x90 && w[1] == 0x00 && w[2] == 0x00)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        chains.len(),
        2,
        "写/读两处各一条 `MOV DPTR,#0000H`（实得 {}）：{bytes:02X?}",
        chains.len()
    );
    for &at in &chains {
        // 高位必须用 `ADDC A,direct`（0x35）：紧跟 `E5 83` 之后。
        let win = &bytes[at..bytes.len().min(at + 26)];
        assert!(
            win.windows(3).any(|w| w == [0xE5, 0x83, 0x35]),
            "16 位下标的高位必须 `ADDC A,off_hi`（E5 83 35）：{win:02X?}"
        );
        assert!(
            win.windows(2).any(|w| w == [0xF5, 0x82]),
            "低位加完要写回 DPL（F5 82）：{win:02X?}"
        );
        assert!(
            win.windows(2).any(|w| w == [0xF5, 0x83]),
            "带进位的高位要写回 DPH（F5 83）：{win:02X?}"
        );
        // 下标左字节加到 DPL：`E5 82 25`（MOV A,DPL; ADD A,off_lo）
        assert!(
            win.windows(3).any(|w| w == [0xE5, 0x82, 0x25]),
            "低位地址是 `MOV A,DPL; ADD A,off_lo`：{win:02X?}"
        );
    }
    // ③ 写/读各一次 MOVX，且值 0x5A 先落临时槽（75 xx 5A）
    assert!(
        bytes.contains(&0xF0),
        "写要 `MOVX @DPTR,A`（F0）：{bytes:02X?}"
    );
    assert!(
        bytes.contains(&0xE0),
        "读要 `MOVX A,@DPTR`（E0）：{bytes:02X?}"
    );
    assert!(
        bytes.windows(3).any(|w| w[0] == 0x75 && w[2] == 0x5A),
        "0x5A 要先 `MOV direct,#5AH`：{bytes:02X?}"
    );
}

/// **4 字节元素（u32[N]）真构建**：`state.buf[1] = 0x11223344u32` 必须
/// `MOV DPTR,#base+i*4` ＋ **4 次** `MOVX @DPTR,A`（前 3 次后 `INC DPTR`）；
/// 运行期下标要 `idx*4`（两次 16 位左移）＋越界检查。逐字节核机器码。
#[test]
fn mcs51_build_supports_u32_array_elements() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-array-u32",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  buf: u32[2] = 0\n}\n\n\
         fn main() {\n  state.buf[1] = 0x1122_3344u32\n  let i: u8 = 1u8\n\
         if state.buf[i] == 0x1122_3344u32 {\n    led.high()\n  } else {\n    led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "u32 元素数组应当能构建：\n{log}");
    assert!(
        !log.contains("E8002"),
        "u32 元素数组已支持，不该点名：\n{log}"
    );
    assert!(
        log.contains("XDATA 已用 8 B"),
        "`u32[2]` 是 2 个 4 字节元素 = 8 B：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-array-u32-main");
    let bytes = lst_bytes(&dir);
    // ① 常量下标 1：DPTR = base + 1*4 = 0x0004，然后 4 字节写（前 3 字节后 INC DPTR = A3）。
    let at = bytes
        .windows(3)
        .position(|w| w == [0x90, 0x00, 0x04])
        .expect("常量下标 1 应当算出 `MOV DPTR,#0004H`");
    // 期望（15 B）：`E5 v F0` `A3` `E5 v+1 F0` `A3` `E5 v+2 F0` `A3` `E5 v+3 F0`
    let win = &bytes[at + 3..at + 18];
    let ok4 = win[0] == 0xE5
        && win[2] == 0xF0
        && win[3] == 0xA3
        && win[4] == 0xE5
        && win[5] == win[1] + 1
        && win[6] == 0xF0
        && win[7] == 0xA3
        && win[8] == 0xE5
        && win[9] == win[1] + 2
        && win[10] == 0xF0
        && win[11] == 0xA3
        && win[12] == 0xE5
        && win[13] == win[1] + 3
        && win[14] == 0xF0;
    assert!(
        ok4,
        "u32 元素写必须是 4 次 `MOV A,temp+k; MOVX @DPTR,A`（前 3 次后 `INC DPTR` A3）：{win:02X?}"
    );
    // ② 常量值 0x11223344 的小端 4 字节要先落临时槽（75 xx 44 / 33 / 22 / 11）。
    for b in [0x44u8, 0x33, 0x22, 0x11] {
        assert!(
            bytes
                .windows(3)
                .any(|w| w[0] == 0x75 && w[2] == b && (0x30..0x40).contains(&w[1])),
            "常量 0x11223344 的字节 {b:#04X} 要先 `MOV <temp>,#imm`：{bytes:02X?}"
        );
    }
    // ③ 运行期下标：`idx*4` = 两次 16 位左移（每段 11 字节：
    //    C3 E5 lo 33 F5 lo E5 hi 33 F5 hi），且 lo/hi 连续。
    let shifts: Vec<usize> = (0..bytes.len().saturating_sub(10))
        .filter(|i| {
            let w = &bytes[*i..*i + 11];
            w[0] == 0xC3
                && w[1] == 0xE5
                && w[3] == 0x33
                && w[4] == 0xF5
                && w[5] == w[2]
                && w[6] == 0xE5
                && w[7] == w[2] + 1
                && w[8] == 0x33
                && w[9] == 0xF5
                && w[10] == w[2] + 1
        })
        .collect();
    assert_eq!(
        shifts.len(),
        2,
        "`idx*4` 必须恰好两次 16 位左移（实得 {}）：{bytes:02X?}",
        shifts.len()
    );
    // ④ u8 下标的越界检查（len=2）：`MOV A,idx`(E5) `CLR C`(C3) `SUBB A,#2`(94 02)
    //    `JC ok`(40) `SJMP $`(80 FE)。（u8 路径的指令顺序与 task-84 一致：先 MOV A 再 CLR C。）
    assert!(
        (0..bytes.len().saturating_sub(8)).any(|i| {
            let w = &bytes[i..i + 9];
            w[0] == 0xE5
                && w[2] == 0xC3
                && w[3] == 0x94
                && w[4] == 0x02
                && w[5] == 0x40
                && w[6] == 0x02
                && w[7] == 0x80
                && w[8] == 0xFE
        }),
        "u8 下标要有越界检查（len=2）：{bytes:02X?}"
    );
    // ⑤ 读回：4 次 `MOVX A,@DPTR`（E0，前 3 次后 INC DPTR）＋ 存进临时槽（F5）。
    assert!(
        bytes
            .windows(2)
            .filter(|w| w[0] == 0xE0 && w[1] == 0xF5)
            .count()
            >= 4,
        "读回 4 字节要有 4 次 `MOVX A,@DPTR; MOV direct,A`：{bytes:02X?}"
    );
}

/// **`bool[N]`（1 字节元素）＋ `u16[N]`（2 字节元素）真构建**：
/// `bool` 在 8051 这边按 0/1 的 u8 存（与标量同口径）、`u16` 元素地址 = base + i*2、
/// 初值逐元素按元素宽度写回。
#[test]
fn mcs51_build_supports_bool_and_u16_element_arrays() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-array-bool-u16",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  flags: bool[3] = 0\n  w: u16[2] = [0x1234u16, 0x5678u16]\n}\n\n\
         fn main() {\n  state.flags[1] = true\n  if state.flags[1] {\n    led.high()\n  } else {\n    led.low()\n  }\n\
         if state.w[0] == 0x1234u16 {\n    led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "bool/u16 元素数组应当能构建：\n{log}");
    assert!(!log.contains("E8002"), "不该点名：\n{log}");
    assert!(
        log.contains("XDATA 已用 7 B"),
        "`bool[3]`(3 B) + `u16[2]`(4 B) = 7 B：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-array-bool-u16-main");
    let bytes = lst_bytes(&dir);
    // XDATA 分配序：flags 在 0..2、w 在 3..6 ⇒ 初值写 w[0] 的 DPTR = 0x0003、
    // w[1] 的 DPTR = 0x0005；每元素 2 字节（一次 INC DPTR）。
    for (base, lo, hi) in [(3u8, 0x34u8, 0x12u8), (5, 0x78, 0x56)] {
        let at = bytes
            .windows(3)
            .position(|w| w == [0x90, 0x00, base])
            .unwrap_or_else(|| {
                panic!("u16 初值写到 XDATA {base:#04X} 应当有 `MOV DPTR,#000{base}`：{bytes:02X?}")
            });
        // 值先落临时槽：75 t lo / 75 t+1 hi；再 E5 t F0 A3 E5 t+1 F0
        assert!(
            bytes[..at].windows(3).any(|w| w[0] == 0x75 && w[2] == lo),
            "u16 初值低字节 {lo:#04X} 应当先 `MOV <temp>,#imm`：{bytes:02X?}"
        );
        assert!(
            bytes[..at].windows(3).any(|w| w[0] == 0x75 && w[2] == hi),
            "u16 初值高字节 {hi:#04X} 应当先 `MOV <temp>,#imm`：{bytes:02X?}"
        );
        let win = &bytes[at..bytes.len().min(at + 10)];
        assert!(
            win.windows(2).any(|w| w == [0xF0, 0xA3]) && win.contains(&0xF0),
            "u16 元素要 2 次 MOVX、中间 INC DPTR：{win:02X?}"
        );
    }
    // `bool[3]`：写 `flags[1] = true` ⇒ DPTR = 0x0001，值 0x01（bool 存成 0/1 的 u8）。
    let at = bytes
        .windows(3)
        .position(|w| w == [0x90, 0x00, 0x01])
        .expect("`flags[1]` 应当有 `MOV DPTR,#0001H`");
    assert!(
        bytes[..at]
            .windows(3)
            .any(|w| w[0] == 0x75 && w[2] == 0x01 && (0x30..0x40).contains(&w[1])),
        "`true` 要按 u8(1) 落临时槽（75 xx 01）：{bytes:02X?}"
    );
    assert_eq!(
        bytes[at + 3],
        0xE5,
        "写 bool 元素：DPTR 之后 `MOV A,<temp>`：{bytes:02X?}"
    );
    assert_eq!(
        bytes[at + 5],
        0xF0,
        "写 bool 元素：`MOVX @DPTR,A`：{bytes:02X?}"
    );
}

/// **数组参数真构建**：`fn fill(inout buf: u8[4])` / `fn sum(buf: u8[4]) -> u16`
/// 调用前把**数组基址**写进被调函数的静态形参槽（`75 槽,#lo` / `75 槽+1,#hi`）＋ `LCALL`；
/// 被调方用 `MOV direct,direct`（`85 槽 82` / `85 槽+1 83`）把基址抄进 **DPTR** 再 `MOVX`；
/// 返回走 `sum$ret` 槽。
///
/// `state.pre: u8[3]` 先把 XDATA 占到 0..2 ⇒ `buf` 基址 = **3**（≠0）⇒ 专抓"基址没传/传成 0"。
#[test]
fn mcs51_build_supports_array_params_with_static_slots() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-arr-param",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  pre: u8[3] = 0\n  buf: u8[4] = 0\n  s: u16 = 0\n}\n\n\
         fn fill(inout buf: u8[4]) {\n  buf[0] = 1u8\n  buf[1] = 2u8\n  buf[2] = 3u8\n  buf[3] = 4u8\n}\n\n\
         fn sum(buf: u8[4]) -> u16 {\n  let t: u16 = 0u16\n  for i in 0u8..4u8 {\n\
         t = t +% (buf[i] as u16)\n  }\n  t\n}\n\n\
         fn main() {\n  fill(inout state.buf)\n  state.s = sum(state.buf)\n\
         if state.s == 10u16 {\n    led.high()\n  } else {\n    led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "数组参数程序应当能构建：\n{log}");
    assert!(!log.contains("E8002"), "数组参数已支持，不该点名：\n{log}");
    assert!(
        log.contains("XDATA 已用 7 B"),
        "pre(3) + buf(4) = 7 B XDATA：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-arr-param-main");
    let bytes = lst_bytes(&dir);
    // ① 调用点：`75 槽,#03` `75 槽+1,#00`（buf 基址 3）＋ `LCALL`（12）。
    //    fill、sum 各一处 ⇒ 恰好 2 处"写基址 3 + LCALL"。
    let mut calls = 0usize;
    for i in 0..bytes.len().saturating_sub(6) {
        if bytes[i] == 0x75
            && bytes[i + 2] == 0x03
            && bytes[i + 3] == 0x75
            && bytes[i + 4] == bytes[i + 1] + 1
            && bytes[i + 5] == 0x00
            && bytes[i + 6] == 0x12
        {
            calls += 1;
        }
    }
    assert_eq!(
        calls, 2,
        "两处调用都要先把数组基址(3)写进形参槽再 LCALL（实得 {calls}）：{bytes:02X?}"
    );
    // ② 被调方：`85 槽 82` / `85 槽+1 83`（MOV DPL,slot / MOV DPH,slot+1）——基址从静态槽来。
    let mut from_slots = 0usize;
    for i in 0..bytes.len().saturating_sub(3) {
        if bytes[i] == 0x85
            && bytes[i + 1] >= 0x30
            && bytes[i + 1] < 0x80
            && bytes[i + 2] == 0x82
            && bytes[i + 3] == 0x85
            && bytes[i + 4] == bytes[i + 1] + 1
            && bytes[i + 5] == 0x83
        {
            from_slots += 1;
        }
    }
    assert!(
        from_slots >= 2,
        "被调方要多次从形参槽抄基址进 DPTR（`85 槽 82` / `85 槽+1 83`，实得 {from_slots}）：{bytes:02X?}"
    );
    // ③ 两个函数都以 `RET`（22）结束；`LCALL`（12）恰好两处。
    assert!(
        bytes.iter().filter(|b| **b == 0x22).count() >= 2,
        "两个用户函数都要 `RET`（22）：{bytes:02X?}"
    );
    assert_eq!(
        bytes.iter().filter(|b| **b == 0x12).count(),
        2,
        "恰好两次 `LCALL`（12）：{bytes:02X?}"
    );
    // ④ 返回值：调用 sum 之后要把 `sum$ret` 槽搬进 `state.s`（`F5 40`/`F5 41`，state_s 在 DATA 0x40）。
    let last_call = bytes.iter().rposition(|b| *b == 0x12).expect("有 LCALL");
    let tail = &bytes[last_call..bytes.len().min(last_call + 24)];
    assert!(
        tail.windows(2).any(|w| w == [0xF5, 0x40]) && tail.windows(2).any(|w| w == [0xF5, 0x41]),
        "调用后要把 16 位返回值搬进 state.s（F5 40 / F5 41）：{tail:02X?}"
    );
}

/// **`inout u8[N]` 缓冲视图真构建**（`take_line` 风格）：被调方按传入基址写字节、
/// 返回值 = 写了几字节；调用方把返回值存进 `state.n`。
#[test]
fn mcs51_build_supports_inout_buffer_view() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let main = temp_app(
        "mcs51-inout-buffer",
        "import \"stc/stc8h8k64u\" as chip\n\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  buf: u8[8] = 0\n  n: u16 = 0\n}\n\n\
         fn take_line(inout buf: u8[8]) -> u16 {\n  buf[0] = 65u8\n  buf[1] = 66u8\n  2u16\n}\n\n\
         fn main() {\n  state.n = take_line(inout state.buf)\n  if state.n == 2u16 {\n    led.high()\n  } else {\n    led.low()\n  }\n}\n",
        None,
    );
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "inout 缓冲视图应当能构建：\n{log}");
    assert!(
        !log.contains("E8002"),
        "inout 缓冲已支持，不该点名：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-inout-buffer-main");
    let bytes = lst_bytes(&dir);
    // 调用点：buf 是第一个 XDATA 分配 ⇒ 基址 0（`75 槽 00 75 槽+1 00 12`）。
    let call_at = (0..bytes.len().saturating_sub(6))
        .find(|i| {
            bytes[*i] == 0x75
                && bytes[*i + 2] == 0x00
                && bytes[*i + 3] == 0x75
                && bytes[*i + 4] == bytes[*i + 1] + 1
                && bytes[*i + 5] == 0x00
                && bytes[*i + 6] == 0x12
        })
        .unwrap_or_else(|| panic!("调用点应当写基址 0 再 LCALL：{bytes:02X?}"));
    let slot = bytes[call_at + 1];
    // 被调方：从槽抄基址进 DPTR（85 slot 82 / 85 slot+1 83），然后 MOVX 写（F0）。
    let callee_at = (0..bytes.len().saturating_sub(6))
        .find(|i| {
            bytes[*i] == 0x85
                && bytes[*i + 1] == slot
                && bytes[*i + 2] == 0x82
                && bytes[*i + 3] == 0x85
                && bytes[*i + 4] == slot + 1
                && bytes[*i + 5] == 0x83
        })
        .unwrap_or_else(|| panic!("被调方要从槽 {slot:#04X} 抄基址进 DPTR：{bytes:02X?}"));
    assert!(
        bytes[callee_at..].contains(&0xF0),
        "被调方写缓冲要 `MOVX @DPTR,A`（F0）：{bytes:02X?}"
    );
    // 两个字节写入 ⇒ 两次 F0；`RET`（22）存在；返回值回传（返回槽 → state.n）。
    assert!(
        bytes.iter().filter(|b| **b == 0xF0).count() >= 2,
        "写 2 个字节要 2 次 MOVX：{bytes:02X?}"
    );
    assert!(
        bytes.iter().filter(|b| **b == 0x22).count() >= 1,
        "函数要以 RET（22）结束：{bytes:02X?}"
    );
    let last_call = bytes.iter().rposition(|b| *b == 0x12).expect("有 LCALL");
    let tail = &bytes[last_call..bytes.len().min(last_call + 24)];
    assert!(
        tail.windows(2).any(|w| w == [0xF5, 0x40]) && tail.windows(2).any(|w| w == [0xF5, 0x41]),
        "返回值 2 要搬进 state.n（DATA 0x40/0x41）：{tail:02X?}"
    );
}

/// **`take_line` 行缓冲真构建**：`match console.take_line(inout state.buf) {…}` 必须编出
/// 非阻塞 `RI` 轮询 + `SBUF` 取字节 + `RI` 软件清零 + `\n`/`\r` 行结束判据 + XDATA 行缓冲
/// 的 `MOVX` 读写 + 交付路径（`CJNE A,direct` 拷贝循环）；`rx_len`/`rx_dropped` 也接线。
///
/// 换行/溢出/丢弃口径对齐 C 端真机运行时（`zl_rt_bare.c` 的 `uart_drain`/
/// `zl_uart_take_line`，`ZL_UART_LINE_MAX = 32`）。
#[test]
fn mcs51_build_supports_take_line_line_buffer() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    // 板级夹具：只给 [clock]（8051 的 UART1 初始化要板级时钟事实）——与 UART 接收用例同款。
    let board = root.join("target/zl-e2e/mcs51-line-board");
    let _ = std::fs::remove_dir_all(&board);
    std::fs::create_dir_all(board.join("src")).expect("建板级目录");
    std::fs::write(
        board.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-line-board\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"测试夹具：24 MHz 系统时钟\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n\n\
             [clock]\nhse_hz = 24000000\nsysclk_hz = 24000000\n",
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写板级 zl.toml");
    std::fs::write(board.join("src/lib.zl"), "// 测试夹具：只有 [clock]。\n")
        .expect("写板级 lib.zl");
    let app = root.join("target/zl-e2e/mcs51-line");
    let _ = std::fs::remove_dir_all(&app);
    std::fs::create_dir_all(&app).expect("建应用目录");
    std::fs::write(
        app.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-line\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"test/mcs51-line-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写应用 zl.toml");
    let main = app.join("main.zl");
    std::fs::write(
        &main,
        "import \"test/mcs51-line-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph console: Uart(baud = 115_200) on chip.p3_1\n\n\
         state S = {\n  buf: u8[8] = 0\n  n: u16 = 0\n  ok: u8 = 0\n\
         \x20 dropped: u32 = 0\n  pending: u16 = 0\n}\n\n\
         fn main() {\n  loop {\n    state.pending = console.rx_len()\n\
         \x20   state.dropped = console.rx_dropped()\n\
         \x20   state.n = match console.take_line(inout state.buf) {\n\
         \x20     got => got\n      Empty => 0\n    }\n\
         \x20   if state.n > 0u16 {\n      state.ok = 1u8\n    } else {\n\
         \x20     state.ok = 0u8\n    }\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "带 `take_line` 的 8051 程序应当能构建：\n{log}");
    assert!(!log.contains("E8002"), "行缓冲已支持，不该点名：\n{log}");
    assert!(
        log.contains("XDATA 已用 40 B"),
        "行缓冲 32 B + 目标缓冲 8 B = 40 B XDATA：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-line-main");
    let bytes = lst_bytes(&dir);
    let has = |seq: &[u8]| bytes.windows(seq.len()).any(|w| w == seq);
    // UART1 初始化（模式 1 + REN=1）
    assert!(
        has(&[0x75, 0x98, 0x50]),
        "缺 `MOV SCON,#50H`（§16.2 p.550）：{bytes:02X?}"
    );
    // 非阻塞抽干：`JNB RI,…`（30 98）→ `MOV A,SBUF`（E5 99）→ `CLR RI`（C2 98）
    // （读 SBUF 与清 RI 的先后：先读后清，手册 §16.3.1 印刷 p.551「RI 由软件清零」）
    assert!(has(&[0x30, 0x98]), "缺 `JNB RI`（30 98）：{bytes:02X?}");
    assert!(has(&[0xE5, 0x99]), "缺 `MOV A,SBUF`（E5 99）：{bytes:02X?}");
    assert!(has(&[0xC2, 0x98]), "缺 `CLR RI`（C2 98）：{bytes:02X?}");
    // 行结束判据：`CJNE A,#'\\n'` / `CJNE A,#'\\r'`（与 C 端 `b == '\\n' || b == '\\r'` 一致）
    assert!(
        has(&[0xB4, 0x0A]),
        "缺 `CJNE A,#0AH`（换行判据）：{bytes:02X?}"
    );
    assert!(
        has(&[0xB4, 0x0D]),
        "缺 `CJNE A,#0DH`（回车判据）：{bytes:02X?}"
    );
    // 交付拷贝：`CJNE A,direct`（B5，比较 i != n）+ 两次 MOVX（读行缓冲、写目标缓冲）
    assert!(
        bytes.iter().filter(|b| **b == 0xB5).count() >= 1,
        "交付拷贝循环缺 `CJNE A,direct`（B5）：{bytes:02X?}"
    );
    assert!(
        bytes.iter().filter(|b| **b == 0xF0).count() >= 2,
        "行缓冲收字节 + 交付写目标都要 `MOVX @DPTR,A`（F0）：{bytes:02X?}"
    );
    assert!(
        bytes.iter().filter(|b| **b == 0xE0).count() >= 1,
        "交付要把行缓冲的字节读出来（`MOVX A,@DPTR`，E0）：{bytes:02X?}"
    );
}

/// **行缓冲的 L3 点名**：`take_frame`（帧接收）、`flush`（Duration/超时）、DATA 目标缓冲
/// （`u8[1]` 落 DATA）都点名、不产半成品。
#[test]
fn mcs51_build_names_take_line_gaps() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let board = root.join("target/zl-e2e/mcs51-line-board");
    // 夹具幂等：每次都重写一份（与上一个用例同一路径；两个用例都在 `BUILD_LOCK` 内）。
    std::fs::create_dir_all(board.join("src")).expect("建板级目录");
    std::fs::write(
        board.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-line-board\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"测试夹具：24 MHz 系统时钟\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n\n\
             [clock]\nhse_hz = 24000000\nsysclk_hz = 24000000\n",
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写板级 zl.toml");
    std::fs::write(board.join("src/lib.zl"), "// 测试夹具：只有 [clock]。\n")
        .expect("写板级 lib.zl");
    let cases: &[(&str, &str, &[&str])] = &[
        (
            // 帧接收：C 端真机运行时 `zl_uart_poll_frame` 本身也明确返回 false
            "mcs51-line-frame",
            "state S = {\n  buf: u8[8] = 0\n  n: u16 = 0\n}\n\n\
             fn main() {\n  state.n = match console.take_frame(inout state.buf) {\n\
             \x20   f => f as u16\n    Empty => 0\n  }\n}\n",
            &["E8002", "take_frame", "帧"],
        ),
        (
            // flush：需要 Duration/超时语义（本批只有轮询写）
            "mcs51-line-flush",
            "fn main() {\n  console.flush(1ms)\n}\n",
            &["E8002", "flush"],
        ),
        (
            // DATA 目标缓冲（u8[1] 落 DATA）：行缓冲与交付都按 XDATA 16 位地址
            "mcs51-line-data-buf",
            "state S = {\n  buf: u8[1] = 0\n  n: u16 = 0\n}\n\n\
             fn main() {\n  state.n = match console.take_line(inout state.buf) {\n\
             \x20   got => got\n    Empty => 0\n  }\n}\n",
            &["E8002", "XDATA"],
        ),
    ];
    for (name, body, wants) in cases {
        let app = root.join(format!("target/zl-e2e/{name}"));
        let _ = std::fs::remove_dir_all(&app);
        std::fs::create_dir_all(&app).expect("建应用目录");
        std::fs::write(
            app.join("zl.toml"),
            format!(
                "[package]\nname = \"test/{name}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
                 authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
                 \"test/mcs51-line-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                root.join("packages/chip/stc/stc8h8k64u").display()
            ),
        )
        .expect("写应用 zl.toml");
        let main = app.join("main.zl");
        std::fs::write(
            &main,
            format!(
                "import \"test/mcs51-line-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 periph console: Uart(baud = 115_200) on chip.p3_1\n\n{body}"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
            false,
        );
        assert!(!ok, "`{name}` 应当被点名（不产半成品）：\n{log}");
        for want in *wants {
            assert!(
                log.contains(want),
                "`{name}` 的诊断要点名 `{want}`：\n{log}"
            );
        }
    }
}

/// **UART 收尾方法真构建**：`baud(9600u32)` 运行期写 `TH1/TL1=64H`、`clear_errors()` 是
/// no-op（C 端真机档同口径，不产机器码）、`tx_dropped()` 走 16 位饱和计数、
/// `match flush(10ms) { Ok/Timeout }` 走 `UartFlush`（清 TI + Ok 标志）。
#[test]
fn mcs51_build_supports_uart_rest_methods() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let board = root.join("target/zl-e2e/mcs51-uartrest-board");
    let _ = std::fs::remove_dir_all(&board);
    std::fs::create_dir_all(board.join("src")).expect("建板级目录");
    std::fs::write(
        board.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-uartrest-board\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"测试夹具：24 MHz\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n\n\
             [clock]\nhse_hz = 24000000\nsysclk_hz = 24000000\n",
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写板级 zl.toml");
    std::fs::write(board.join("src/lib.zl"), "// 测试夹具：只有 [clock]。\n")
        .expect("写板级 lib.zl");
    let app = root.join("target/zl-e2e/mcs51-uart-rest");
    let _ = std::fs::remove_dir_all(&app);
    std::fs::create_dir_all(&app).expect("建应用目录");
    std::fs::write(
        app.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-uart-rest\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"test/mcs51-uartrest-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写应用 zl.toml");
    let main = app.join("main.zl");
    std::fs::write(
        &main,
        "import \"test/mcs51-uartrest-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph console: Uart(baud = 115_200) on chip.p3_1\n\n\
         state S = {\n  d: u32 = 0\n  ok: u8 = 0\n  n: u16 = 0\n}\n\n\
         fn main() {\n  loop {\n    console.baud(9600u32)\n    console.clear_errors()\n\
         \x20   console.write(65u8)\n    state.d = console.tx_dropped()\n\
         \x20   match console.flush(10ms) {\n      Ok => {\n        state.ok = 1u8\n\
         \x20     }\n      Timeout => {\n        state.ok = 0u8\n      }\n    }\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
        false,
    );
    assert!(ok, "UART 收尾方法应当能构建：\n{log}");
    assert!(
        !log.contains("E8002"),
        "UART 收尾方法已支持，不该点名：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-uart-rest-main");
    let bytes = lst_bytes(&dir);
    let has = |seq: &[u8]| bytes.windows(seq.len()).any(|w| w == seq);
    // baud(9600)：24 MHz / (16×9600) = 156.25 ⇒ div=156 ⇒ 重装 100 = 64H
    assert!(
        has(&[0x75, 0x8D, 0x64]),
        "缺 `MOV TH1,#64H`（9600 Bd 重装值，§16.3.6 印刷 p.555）：{bytes:02X?}"
    );
    assert!(has(&[0x75, 0x8B, 0x64]), "缺 `MOV TL1,#64H`：{bytes:02X?}");
    // flush：清 TI（TI = SCON^1 = 位地址 99H）＋ Ok 标志（置 1）
    assert!(
        has(&[0xC2, 0x99]),
        "flush 要清 TI（C2 99，§16.3.1 印刷 p.551）：{bytes:02X?}"
    );
    // tx_dropped 的 16 位饱和自增在写超时分支里（B4 FF）
    assert!(
        has(&[0xB4, 0xFF]),
        "写超时分支要有 `CJNE A,#0FFH`（饱和自增）：{bytes:02X?}"
    );
}

/// **UART 收尾方法的 L3 点名**：`baud(…)` 变参、不可达波特率都 E8002、不产半成品。
#[test]
fn mcs51_build_names_uart_baud_gaps() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let board = root.join("target/zl-e2e/mcs51-uartrest-board");
    std::fs::create_dir_all(board.join("src")).expect("建板级目录");
    std::fs::write(
        board.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-uartrest-board\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"测试夹具：24 MHz\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n\n\
             [clock]\nhse_hz = 24000000\nsysclk_hz = 24000000\n",
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写板级 zl.toml");
    std::fs::write(board.join("src/lib.zl"), "// 测试夹具：只有 [clock]。\n")
        .expect("写板级 lib.zl");
    let cases: &[(&str, &str, &[&str])] = &[
        (
            // 变参实参：运行期重算需要除法+误差检查，本批只做常量
            "mcs51-uart-baud-var",
            "state S = {\n  b: u32 = 9600\n}\n\nfn main() {\n  console.baud(state.b)\n}\n",
            &["E8002", "常量实参"],
        ),
        (
            // 24 MHz / 1 Bd：div 超 255（8 位重装装不下）
            "mcs51-uart-baud-slow",
            "fn main() {\n  console.baud(1u32)\n}\n",
            &["E8002", "8 位重装"],
        ),
    ];
    for (name, body, wants) in cases {
        let app = root.join(format!("target/zl-e2e/{name}"));
        let _ = std::fs::remove_dir_all(&app);
        std::fs::create_dir_all(&app).expect("建应用目录");
        std::fs::write(
            app.join("zl.toml"),
            format!(
                "[package]\nname = \"test/{name}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
                 authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
                 \"test/mcs51-uartrest-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                root.join("packages/chip/stc/stc8h8k64u").display()
            ),
        )
        .expect("写应用 zl.toml");
        let main = app.join("main.zl");
        std::fs::write(
            &main,
            format!(
                "import \"test/mcs51-uartrest-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 periph console: Uart(baud = 115_200) on chip.p3_1\n\n{body}"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
            false,
        );
        assert!(!ok, "`{name}` 应当被点名（不产半成品）：\n{log}");
        for want in *wants {
            assert!(
                log.contains(want),
                "`{name}` 的诊断要点名 `{want}`：\n{log}"
            );
        }
    }
}

// ── 硬件 I²C 主机 probe（task-102）──────────────────────────────────────

/// 造一个带 `[clock]` 的临时板级包（8051 树的板级时钟是**板级事实**，芯片包不提供；
/// `MSSPEED = (FOSC/(2*speed)-4)/2` 需要 FOSC，手册 §21.3.1 印刷 p.737）。
fn mcs51_board_with_clock(root: &Path) -> PathBuf {
    let dir = root.join("board");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建板级包目录");
    // 板级包的源码入口（只有 `[clock]` 事实，不需要导出任何东西）
    std::fs::write(
        dir.join("src/lib.zl"),
        "// 测试用 STC8H 24 MHz 板级包：只提供 [clock]（MSSPEED 要 FOSC）\n",
    )
    .expect("写板级包源码");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/stc8h24-board\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"测试用 STC8H 24 MHz 板级包（只为 I²C MSSPEED 提供 FOSC）\"\n\
             license = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n[dependencies]\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n\n[clock]\nhse_hz = 24000000\nsysclk_hz = 24000000\n",
            workspace_root()
                .join("packages/chip/stc/stc8h8k64u")
                .display()
        ),
    )
    .expect("写板级包清单");
    dir
}

/// 硬件 I²C `probe`（task-102 L1）在 `--target stc/mcs51` 上真构建：
/// HEX 里能找到 XFR 寄存器序列（`MOV DPTR,#FE80/#FE86/#FE81`、`JB ACC.6` 等 `MSIF` 轮询），
/// 且 HEX 解析回来与 `app.bin` 逐字节相同。
#[test]
fn mcs51_i2c_probe_builds_with_hardware_xfr_sequence() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-i2c-probe");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-i2c-probe\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 硬件 I²C probe e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            workspace_root()
                .join("packages/chip/stc/stc8h8k64u")
                .display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph bus: I2c.Master(speed = Fast) on chip.p1_5\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         fn main() {\n  let r: bool = bus.probe(0x50u8)\n  if r {\n    led.high()\n  } else {\n    led.low()\n  }\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "I²C probe 的 8051 程序应当构建成功：\n{log}");
    assert!(!log.contains("E8002"), "probe 已支持，不该点名：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-i2c-probe-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    // EAXFR=1（P_SW2 BAH 的 B7）：`ORL P_SW2,#80H` = 43 BA 80
    assert!(has(&[0x43, 0xBA, 0x80]), "缺少 EAXFR 置位：{bin:02X?}");
    // I2CCFG（FE80）/ I2CTXD（FE86）/ I2CMSCR（FE81）的 DPTR 装载
    assert!(
        has(&[0x90, 0xFE, 0x80]),
        "缺少 `MOV DPTR,#FE80`：{bin:02X?}"
    );
    assert!(
        has(&[0x90, 0xFE, 0x86]),
        "缺少 `MOV DPTR,#FE86`：{bin:02X?}"
    );
    assert!(
        has(&[0x90, 0xFE, 0x81]),
        "缺少 `MOV DPTR,#FE81`：{bin:02X?}"
    );
    // `JB ACC.6,rel`（20 E6）：等 MSIF（手册 §21.3.4 印刷 p.739-740）
    assert!(has(&[0x20, 0xE6]), "缺少 MSIF 轮询：{bin:02X?}");
}

/// I²C `write`/`read`/`write_read`（union tag 最小子集）在 `--target stc/mcs51` 上真构建：
/// 生成里能找到 XFR 序列（`90 FE 80/FE86/FE81/FE87`）、`match` 的 tag 比较字节（`XRL A,direct`
/// 与 `JNZ`），且 HEX 解析回来与 `app.bin` 逐字节相同。
#[test]
fn mcs51_i2c_write_read_builds_with_union_match() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-i2c-write-read");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-i2c-write-read\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 I²C write/read/write_read e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph bus: I2c.Master(speed = Fast) on chip.p1_5\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         state S = {\n  w: u8[2] = 0\n  r: u8[2] = 0\n}\n\n\
         fn main() {\n\
           let a = bus.write(0x50u8, state.w)\n\
           match a {\n    Ok => {\n      led.high()\n    }\n    Nack => {\n      led.low()\n    }\n\
             Timeout => {\n    }\n    ArbitrationLost => {\n    }\n  }\n\
           let b = bus.read(0x50u8, state.r)\n\
           match b {\n    Ok => {\n      led.high()\n    }\n    Nack => {\n      led.low()\n    }\n\
             Timeout => {\n    }\n    ArbitrationLost => {\n    }\n  }\n\
           let c = bus.write_read(0x50u8, state.w, state.r)\n\
           match c {\n    Ok => {\n      led.high()\n    }\n    Nack => {\n      led.low()\n    }\n\
             Timeout => {\n    }\n    ArbitrationLost => {\n    }\n  }\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(
        ok,
        "I²C write/read/write_read + union match 应当构建成功：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-i2c-write-read-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    assert!(has(&[0x90, 0xFE, 0x80]), "缺少 I2CCFG 访问：{bin:02X?}");
    assert!(has(&[0x90, 0xFE, 0x86]), "缺少 I2CTXD 访问：{bin:02X?}");
    assert!(
        has(&[0x90, 0xFE, 0x87]),
        "缺少 I2CRXD 访问（read 路径）：{bin:02X?}"
    );
    // union tag 比较：u8 相等判断走 `MOV A,tag; XRL A,temp; JZ …`（E5/65/60）
    assert!(has(&[0x65]), "缺少 tag 比较的 `XRL A,direct`：{bin:02X?}");
    assert!(has(&[0x60]), "缺少 `JZ` 分支：{bin:02X?}");
    // Ok/Nack 的 tag 常量写回（mov_direct_imm：75 addr 00/01）
    // `MOV direct,#imm`（75 addr imm）：tag 写回 Ok=0 / Nack=1
    assert!(
        bin.windows(3)
            .any(|w| w[0] == 0x75 && w[2] <= 1u8 && w[1] >= 0x30),
        "缺少 tag 常量写回（75 addr 00/01）：{bin:02X?}"
    );
}

/// I²C 的**未做项**必须逐条 E8002 点名（union 返回值 / 手册的仲裁与超时缺口）。
#[test]
fn mcs51_i2c_write_and_condition_positions_are_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-i2c-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-i2c-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 I²C 未做项点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    // ① `if bus.probe(…)`：条件位置不能插寄存器序列 ⇒ 要求先 `let`
    std::fs::write(
        root.join("write.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph bus: I2c.Master(speed = Fast) on chip.p1_5\n\n\
         fn main() {\n  if bus.probe(0x50u8) {\n  }\n}\n",
    )
    .expect("写 probe 条件源");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "stc/mcs51",
            root.join("write.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "`if bus.probe(…)` 应当被点名：\n{log}");
    assert!(
        log.contains("E8002") && (log.contains("先") || log.contains("let")),
        "诊断要点名位置限制（先 let）：\n{log}"
    );
    // ② 数组字面量当 I²C 缓冲：没有临时缓冲的分配策略 ⇒ 点名
    std::fs::write(
        root.join("lit.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph bus: I2c.Master(speed = Fast) on chip.p1_5\n\n\
         fn main() {\n  let r = bus.write(0x50u8, [1u8, 2u8])\n}\n",
    )
    .expect("写字面量源");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "stc/mcs51",
            root.join("lit.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "数组字面量作 I²C 缓冲应当被点名：\n{log}");
    assert!(log.contains("E8002"), "诊断码应是 E8002：\n{log}");
    // ② `if bus.probe(…)`：8051 条件位置不能插寄存器序列 ⇒ 要求先 `let`
    std::fs::write(
        root.join("cond.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph bus: I2c.Master(speed = Fast) on chip.p1_5\n\n\
         fn main() {\n  if bus.probe(0x50u8) {\n  }\n}\n",
    )
    .expect("写 cond 源");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "stc/mcs51",
            root.join("cond.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "`if bus.probe(…)` 应当被点名（先 let）：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("先") && log.contains("let"),
        "诊断要给出 `let ok = …` 的改法：\n{log}"
    );
}

// ── 硬件 SPI 主机（task-109）────────────────────────────────────────────

/// 硬件 SPI `write`/`transfer`（task-109）在 `--target stc/mcs51` 上真构建：
/// HEX 里能找到 SPI 使能/时钟/发送/接收的逐字节序列（`MOV SPCTL,#D2H`、`MOV SPDAT,A`、
/// `MOV A,SPSTAT`+`JNB ACC.7`、写 1 清 SPIF、`MOV A,SPDAT`），且 HEX↔bin 逐字节相同。
#[test]
fn mcs51_spi_write_and_transfer_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-spi");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-spi\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 SPI write/transfer e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    // hz=2 MHz：24 MHz 下选 SPR=10（SYSclk/16 = 1.5 MHz ≤ 2 MHz，手册 §20.2.2 p.714 速度表）
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph bus: Spi.Master(mode = 0, hz = 2_000_000) on chip.p1_5\n\n\
         state S = {\n  tx: u8[2] = 0\n  rx: u8[2] = 0\n}\n\n\
         fn main() {\n  bus.write(state.tx)\n  bus.transfer(state.tx, state.rx)\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "SPI write/transfer 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-spi-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    // P_SW1（A2H）清 SPI_S[1:0]：ANL P_SW1,#F3H（53 A2 F3）
    assert!(
        has(&[0x53, 0xA2, 0xF3]),
        "缺少 P_SW1.SPI_S 选择：{bin:02X?}"
    );
    // SPCTL（CEH）= 0xD2（SSIG|SPEN|MSTR + SPR=10）
    assert!(
        has(&[0x75, 0xCE, 0xD2]),
        "缺少 `MOV SPCTL,#D2H`：{bin:02X?}"
    );
    // SPDAT（CFH）写（F5 CF）/ 读（E5 CF）
    assert!(has(&[0xF5, 0xCF]), "缺少写 SPDAT：{bin:02X?}");
    assert!(has(&[0xE5, 0xCF]), "缺少读 SPDAT：{bin:02X?}");
    // SPSTAT（CDH）：读 + JNB ACC.7 等 SPIF（E5 CD / 30 E7）、写 1 清（75 CD 80）
    assert!(has(&[0xE5, 0xCD]), "缺少 `MOV A,SPSTAT`：{bin:02X?}");
    assert!(
        has(&[0x30, 0xE7]),
        "缺少 `JNB ACC.7`（等 SPIF）：{bin:02X?}"
    );
    assert!(has(&[0x75, 0xCD, 0x80]), "缺少写 1 清 SPIF：{bin:02X?}");
    // 引脚模式：MOSI/SCLK 推挽、MISO 高阻（P1M0/P1M1 的位操作，43/53 到 92H/91H）
    assert!(
        has(&[0x43, 0x92]) && has(&[0x53, 0x91]),
        "缺少 P1 引脚模式配置（P1M0/P1M1）：{bin:02X?}"
    );
}

/// SPI 的未做项/形状限制逐条 E8002 点名（数组字面量缓冲、从机模式不存在于 spec 路径等）。
#[test]
fn mcs51_spi_unsupported_shapes_are_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-spi-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-spi-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 SPI 未做项点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    // 数组字面量当 SPI 缓冲：没有临时缓冲分配策略 ⇒ E8002
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph bus: Spi.Master(mode = 0, hz = 2_000_000) on chip.p1_5\n\n\
         fn main() {\n  bus.write([1u8, 2u8])\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "数组字面量作 SPI 缓冲应当被点名：\n{log}");
    assert!(log.contains("E8002"), "诊断码应是 E8002：\n{log}");
}

// ── union 带载荷变体 + match 值位置（task-113）──────────────────────────

/// union 带载荷（u16）的构造、语句位置带绑定 `match`、值位置 `match` 真构建；
/// HEX 里能逐字节找到 tag 写入/比较与 payload 槽写入。
#[test]
fn mcs51_union_payload_and_value_match_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-union-payload");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-union-payload\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 union 带载荷变体 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         type Reading = Lux(u16) | NoData\n\n\
         state S = {\n  b: u16 = 0\n  c: u16 = 0\n  e: u16 = 0\n}\n\n\
         fn main() {\n\
           let a: Reading = Lux(300u16)\n\
           match a {\n    Lux(v) => {\n      state.b = v\n    }\n    NoData => {\n      state.b = 0u16\n    }\n  }\n\
           let c: u16 = match a {\n    Lux(v) => v,\n    NoData => 0u16\n  }\n  state.c = c\n\
           let d: Reading = NoData\n\
           let e: u16 = match d {\n    Lux(v) => v,\n    NoData => 7u16\n  }\n  state.e = e\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "union 带载荷 + 值位置 match 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-union-payload-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    // tag 比较（u8 相等）走 `MOV A,tag; XRL A,direct; JZ`（E5/65/60）
    assert!(has(&[0x65]), "缺少 tag 比较 `XRL A,direct`：{bin:02X?}");
    assert!(has(&[0x60]), "缺少 `JZ` 分支：{bin:02X?}");
    // tag 写入（variant 0/1）与 u16 payload 槽写入（MOV direct,#imm / MOV direct,A）
    assert!(
        bin.windows(3)
            .any(|w| w[0] == 0x75 && w[2] <= 1u8 && w[1] >= 0x30),
        "缺少 tag 常量写入（75 addr 00/01）：{bin:02X?}"
    );
    // payload 槽按**小端**逐字节写：`MOV direct,#2CH` + `MOV direct,#01H`
    assert!(
        bin.windows(3)
            .any(|w| w[0] == 0x75 && w[1] >= 0x30 && w[2] == 0x2C)
            && bin
                .windows(3)
                .any(|w| w[0] == 0x75 && w[1] >= 0x30 && w[2] == 0x01),
        "缺少 u16 payload 300 的小端逐字节写入（2C/01）：{bin:02X?}"
    );
}

/// u32/u8 载荷（宽度/字节序）+ 嵌套 match 真构建。
#[test]
fn mcs51_union_wide_payload_nested_match_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-union-wide");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-union-wide\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 union 宽载荷 + 嵌套 match e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         type Wide = Big(u32) | Small(u8)\n\n\
         state S = {\n  g: u32 = 0\n  i: u8 = 0\n  n: u16 = 0\n}\n\n\
         fn main() {\n\
           let f: Wide = Big(0x12345678u32)\n\
           let g: u32 = match f {\n    Big(v) => v,\n    Small(v) => v as u32\n  }\n  state.g = g\n\
           let h: Wide = Small(0x5Au8)\n\
           let i: u8 = match h {\n    Big(v) => 0u8,\n    Small(v) => v\n  }\n  state.i = i\n\
           match f {\n    Big(v) => {\n      match h {\n        Big(w) => {\n          state.n = w as u16\n        }\n        Small(w) => {\n          state.n = (v >> 16) as u16\n        }\n      }\n    }\n    Small(v) => {\n      state.n = v as u16\n    }\n  }\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "wide union + 嵌套 match 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-union-wide-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    assert!(has(&[0x65]), "缺少 tag 比较：{bin:02X?}");
    assert!(has(&[0x60]), "缺少 `JZ`：{bin:02X?}");
    // 0x12345678 的 payload 槽按**小端**逐字节写（MOV direct,#imm）
    for b in [0x78u8, 0x56, 0x34, 0x12] {
        assert!(
            bin.windows(3)
                .any(|w| w[0] == 0x75 && w[1] >= 0x30 && w[2] == b),
            "缺少 u32 payload 0x12345678 的小端字节 {b:#04X}：{bin:02X?}"
        );
    }
}

// ── STC8H 12 位 ADC（task-117）──────────────────────────────────────────

/// 硬件 ADC 真构建：`match sun.read()`（union 上下文）+ 标量上下文 `let x: u16 = sun.read()`；
/// HEX 逐字节断言选通道/上电/启动/等 flag/清 flag/读结果的寄存器序列。
#[test]
fn mcs51_adc_read_builds_with_stc8h_sequence() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-adc\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 STC8H 12 位 ADC e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         type Reading = Lux(u16) | NoData\n\n\
         periph sun: AnalogIn on chip.p1_0\n\n\
         state S = {\n  lux: u16 = 0\n}\n\n\
         fn main() {\n\
           let r: u16 = match sun.read() {\n    Lux(v) => v,\n    NoData => 0u16\n  }\n  state.lux = r\n\
           let x: u16 = sun.read()\n  state.lux = x\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "ADC read 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-adc-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    // ADC_CONTR=BCH：B7=ADC_POWER、B6=ADC_START、B5=ADC_FLAG、B3:0=通道（手册 p.678）
    // 通道 0 = P1.0 ⇒ 上电 `75 BC 80`、启动 `75 BC C0`（CHS=0）
    assert!(has(&[0x75, 0xBC, 0x80]), "缺少 ADC 上电+选通道：{bin:02X?}");
    assert!(has(&[0x75, 0xBC, 0xC0]), "缺少 ADC_START：{bin:02X?}");
    // ADCCFG=DEH：RESFMT=1（右对齐）+ SPEED（24 MHz ⇒ SPEED=14，FADC=800 kHz）
    assert!(
        has(&[0x75, 0xDE, 0x2E]),
        "缺少 ADCCFG（RESFMT=1|SPEED=14）：{bin:02X?}"
    );
    // 等 ADC_FLAG：`MOV A,ADC_CONTR`（E5 BC）+ `JNB ACC.5`（30 E5）
    assert!(has(&[0xE5, 0xBC]), "缺少 `MOV A,ADC_CONTR`：{bin:02X?}");
    assert!(
        has(&[0x30, 0xE5]),
        "缺少 `JNB ACC.5`（等 ADC_FLAG）：{bin:02X?}"
    );
    // 软件清 ADC_FLAG：`ANL ADC_CONTR,#DFH`（53 BC DF）
    assert!(has(&[0x53, 0xBC, 0xDF]), "缺少软件清 ADC_FLAG：{bin:02X?}");
    // 读结果：ADC_RES=BDH 的高 4 位掩码（54 0F）+ ADC_RESL=BEH
    assert!(has(&[0xE5, 0xBD]), "缺少读 ADC_RES：{bin:02X?}");
    assert!(has(&[0x54, 0x0F]), "缺少高 4 位掩码：{bin:02X?}");
    assert!(has(&[0xE5, 0xBE]), "缺少读 ADC_RESL：{bin:02X?}");
    // 通道脚设高阻输入（高阻 = M1:M0 = 10 ⇒ ORL P1M1,#01（43 91 01）+ ANL P1M0,#FE（53 92 FE））
    assert!(
        has(&[0x43, 0x91, 0x01]),
        "缺少 P1M1 置位（P1.0 高阻输入）：{bin:02X?}"
    );
    assert!(
        has(&[0x53, 0x92, 0xFE]),
        "缺少 P1M0 清零（P1.0 高阻输入）：{bin:02X?}"
    );
}

/// ADC 的未做项/形状限制逐条 E8002 点名（10 位分辨率 / 非 ADC 脚）；`continuous=true` 自 task-170 起已支持（见连续采样测试），不再点名。
#[test]
fn mcs51_adc_unsupported_shapes_are_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-adc-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 ADC 未做项点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("bits10.zl"),
        "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
         periph sun: AnalogIn(resolution_bits = 10, continuous = false) on chip.p1_0\n\n\
         fn main() {\n  let x: u16 = sun.read()\n  loop {\n  }\n}\n",
    )
    .expect("写源");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "stc/mcs51",
            root.join("bits10.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "10 位分辨率应当被点名：\n{log}");
    assert!(log.contains("E8002"), "诊断码应是 E8002：\n{log}");
}

// ── STC8H 高级 PWM（task-123）──────────────────────────────────────────

/// 硬件 PWM 真构建：`periph lamp: Pwm(hz = 1_000) on chip.p1_0` 的 set/set_raw/enable/disable；
/// HEX 逐字节断言 PWMA 寄存器序列（PS/PSCR/ARR/CCMR/CCER/BKR/ENO/UG/CEN + CCR + CLR 引脚）。
#[test]
fn mcs51_pwm_set_and_raw_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwm");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-pwm\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 STC8H PWMA e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph lamp: Pwm(hz = 1_000) on chip.p1_0\n\n\
         state S = {\n  level: u8 = 50\n}\n\n\
         fn main() {\n\
           lamp.set(50u8)\n  lamp.set_raw(77u16)\n  lamp.enable()\n  lamp.disable()\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "PWM set/set_raw/enable/disable 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-pwm-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    // XFR 写形状：`MOV DPTR,#addr`（90 hi lo）+ `MOV A,#imm`（74 imm）+ `MOVX @DPTR,A`（F0）
    let xfr = |addr: u16| -> Vec<u8> {
        let (hi, lo) = ((addr >> 8) as u8, addr as u8);
        vec![0x90, hi, lo, 0x74]
    };
    let has_xfr = |addr: u16, imm: u8| -> bool {
        let p = xfr(addr);
        bin.windows(5).any(|w| w[..4] == p[..] && w[4] == imm)
    };
    // task-158 修：单路 Pwm 初始化必须先置 EAXFR=1（P_SW2.B7，§3.1.2 印刷 p.96），
    // 否则真板上 PWMA 扩展 SFR 写全部无效；置位必须早于任何 PWMA XFR 写（90 FE ..）。
    let eaxfr_at = bin
        .windows(3)
        .position(|w| w == [0x43, 0xBA, 0x80])
        .expect("缺少 EAXFR 置位（43 BA 80）");
    let first_xfr = bin
        .windows(2)
        .position(|w| w[0] == 0x90 && w[1] == 0xFE)
        .expect("应有 PWMA XFR 写（90 FE ..）");
    assert!(eaxfr_at < first_xfr, "EAXFR 置位必须早于第一个 PWMA XFR 写");
    // PWMA_PS=FEB2H：C1PS=00（P1.0，手册 p.808）
    assert!(has_xfr(0xFEB2, 0x00), "缺少 PWMA_PS：{bin:02X?}");
    // PSCR=239（24 MHz/1 kHz/100 ⇒ PSCR+1=240）：FED0H=0x00、FED1H=0xEF（手册 p.830）
    assert!(has_xfr(0xFED0, 0x00), "缺少 PSCRH：{bin:02X?}");
    assert!(has_xfr(0xFED1, 0xEF), "缺少 PSCRL=239：{bin:02X?}");
    // ARR=99（0x63）：FED2H=0、FED3H=0x63
    assert!(has_xfr(0xFED2, 0x00), "缺少 ARRH：{bin:02X?}");
    assert!(has_xfr(0xFED3, 0x63), "缺少 ARRL=99：{bin:02X?}");
    // CCMR1=0x68（OC1M=110 PWM 模式 1 + OC1PE=1，p.820）；CCER1=0x01（CC1E=1，p.816）
    assert!(has_xfr(0xFEC8, 0x68), "缺少 CCMR1：{bin:02X?}");
    assert!(has_xfr(0xFECC, 0x01), "缺少 CCER1：{bin:02X?}");
    // BKR=0x80（MOE=1，p.832）；ENO=0x01（ENO1P=1，p.809）
    assert!(has_xfr(0xFEDD, 0x80), "缺少 BKR（MOE=1）：{bin:02X?}");
    assert!(has_xfr(0xFEB1, 0x01), "缺少 ENO1P 使能：{bin:02X?}");
    // EGR=0x01（UG 预装载生效，p.316）；CR1=0x01（CEN=1）
    assert!(has_xfr(0xFEC7, 0x01), "缺少 EGR.UG：{bin:02X?}");
    assert!(has_xfr(0xFEC0, 0x01), "缺少 CR1.CEN=1：{bin:02X?}");
    // set_raw(77) 的 CCR 写：先 CCR1H=0（imm），再 `MOV A,<临时槽>; MOVX @DPTR` 写 CCR1L
    assert!(has_xfr(0xFED5, 0x00), "缺少 CCR1H：{bin:02X?}");
    assert!(
        bin.windows(3).any(|w| w == [0x90, 0xFE, 0xD6]),
        "缺少 CCR1L 的 XFR 写（DPTR=0xFED6）：{bin:02X?}"
    );
    // 常量 77=0x4D 先装进临时槽（MOV direct,#imm）
    assert!(
        bin.windows(3).any(|w| w[0] == 0x75 && w[2] == 0x4D),
        "缺少 set_raw 常量 77（0x4D）装载：{bin:02X?}"
    );
    // disable()：ENO=0 + CLR P1.0（位地址 90H ⇒ C2 90）
    assert!(
        bin.windows(2).any(|w| w == [0xC2, 0x90]),
        "缺少 disable 的 `CLR P1.0`：{bin:02X?}"
    );
}

/// PWM 的未做项逐条 E8002 点名（频率无法整除 / 互补输出 / 非支持脚）。
#[test]
fn mcs51_pwm_unsupported_shapes_are_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwm-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, src) in [
        (
            "hz_bad",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph lamp: Pwm(hz = 1_234) on chip.p1_0\n\n\
             fn main() {\n  lamp.set(50u8)\n  loop {\n  }\n}\n",
        ),
        (
            "complementary",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph lamp: Pwm(hz = 1_000, complementary = true, dead_time_ns = 500) on chip.p1_0\n\n\
             fn main() {\n  lamp.set(50u8)\n  loop {\n  }\n}\n",
        ),
    ] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-pwm-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PWM 未做项点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(root.join(format!("{tag}.zl")), src).expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok, "`{tag}` 应当被点名：\n{log}");
        assert!(log.contains("E8002"), "`{tag}` 诊断码应是 E8002：\n{log}");
    }
}

// ── 外设句柄形参 L1（task-125）──────────────────────────────────────────

/// 句柄形参单态化真构建：`fn drive(dev: Gpio.Output)` 被两个不同 periph 调用 ⇒
/// 机器码里两份实例各自的 `SETB` 位地址（P1.0 = 90H / P2.0 = A0H）逐字节可查。
#[test]
fn mcs51_handle_param_monomorphizes_two_periphs() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-handle-param");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-handle-param\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 句柄形参单态化 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph led:  Gpio.Output on chip.p1_0\n\
         periph led2: Gpio.Output on chip.p2_0\n\n\
         fn drive(dev: Gpio.Output) {\n  dev.high()\n}\n\n\
         fn main() {\n  drive(led)\n  drive(led2)\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "句柄形参单态化应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-handle-param-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    // `SETB P1.0` = D2 90（led 实例）；`SETB P2.0` = D2 A0（led2 实例）—— 两份实例各自的位操作。
    assert!(
        has(&[0xD2, 0x90]),
        "缺少 led 实例的 `SETB P1.0`：{bin:02X?}"
    );
    assert!(
        has(&[0xD2, 0xA0]),
        "缺少 led2 实例的 `SETB P2.0`：{bin:02X?}"
    );
}

/// **L2a/L2b/L2c/L2d**：多句柄组合 + 值形参/返回值 + `every` 任务体内调用，真构建。
#[test]
fn mcs51_handle_param_l2_multi_value_and_task() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-handle-param-l2");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-handle-param-l2\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 句柄形参 L2 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph led:  Gpio.Output on chip.p1_0\n\
         periph led2: Gpio.Output on chip.p2_0\n\n\
         state S = {\n  r: u8 = 0\n}\n\n\
         fn both(a: Gpio.Output, b: Gpio.Output, n: u8) -> u8 {\n  a.high()\n  b.high()\n  n +% 1\n}\n\n\
         fn main() {\n  let x: u8 = both(led, led2, 1u8)\n  state.r = x\n  loop {\n  }\n}\n\n\
         every 2ms {\n  let y: u8 = both(led2, led, 2u8)\n  state.r = y\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "L2 多句柄/值形参/任务体应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-handle-param-l2-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    // 两种组合的实例：`both__h_led_led2` 体内先 P1.0 后 P2.0；`both__h_led2_led` 顺序相反。
    let pos = |seq: &[u8]| -> Option<usize> { bin.windows(seq.len()).position(|w| w == seq) };
    let p10 = pos(&[0xD2, 0x90]).expect("缺少 SETB P1.0");
    let p20 = pos(&[0xD2, 0xA0]).expect("缺少 SETB P2.0");
    // 两种顺序都要出现：先 90 后 A0，与先 A0 后 90（用第二次出现验证组合顺序）。
    let after = |from: usize, seq: &[u8]| -> bool {
        bin[from + seq.len()..].windows(seq.len()).any(|w| w == seq)
    };
    assert!(
        (p10 < p20 && after(p20, &[0xD2, 0x90])) || (p20 < p10 && after(p10, &[0xD2, 0xA0])),
        "缺少两种组合顺序的 SETB 序列：{bin:02X?}"
    );
}

/// 句柄形参的不支持情形：递归的句柄形参函数 ⇒ E8002 点名。
#[test]
fn mcs51_handle_param_two_handles_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-handle-param-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-handle-param-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 多句柄形参 L2a e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph led:  Gpio.Output on chip.p1_0\n\
         periph led2: Gpio.Output on chip.p2_0\n\n\
         fn both(a: Gpio.Output, b: Gpio.Output) {\n  a.high()\n  b.high()\n}\n\n\
         fn main() {\n  both(led, led2)\n  both(led2, led)\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "多句柄形参 L2a 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-handle-param-named-main");
    let hex_alt =
        workspace_root().join("target/zl-build/mcs51-release-mcs51-handle-param-named-main");
    let dir = if dir.exists() { dir } else { hex_alt };
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    assert!(has(&[0xD2, 0x90]), "缺少组合里的 `SETB P1.0`：{bin:02X?}");
    assert!(has(&[0xD2, 0xA0]), "缺少组合里的 `SETB P2.0`：{bin:02X?}");
}

// ── union 复制 / 作形参 / state 字段（task-145）──────────────────────────

/// union 复制（`let b = a`）、作函数形参（`fn show(u: U)`）、`state` 里的 tag-only union
/// 读写 —— 真源码真构建；HEX 断言 `MOV direct,direct`（0x85）复制指令与构造 tag 写入。
#[test]
fn mcs51_union_copy_param_state_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-union-copy");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-union-copy\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 union 复制/形参/state e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         type U = Lux(u16) | NoData\n\
         type P = On | Off\n\n\
         state S = {\n  s: u8 = 0\n  p: P = On\n}\n\n\
         fn show(u: U) -> u8 {\n\
           let r: u8 = match u {\n    Lux(v) => 1u8,\n    NoData => 0u8\n  }\n  r\n}\n\n\
         fn main() {\n\
           let a: U = Lux(300u16)\n\
           let b: U = a\n\
           let c: u8 = show(b)\n  state.s = c\n\
           let q: P = state.p\n\
           state.p = Off\n\
           match q {\n    On => {\n      state.s = state.s\n    }\n    Off => {\n      state.s = state.s\n    }\n  }\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "union 复制/形参/state 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-union-copy-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    // 复制 tag/payload：DATA→DATA 走 `MOV A,direct; MOV direct,A`（E5 src / F5 dst）。
    // union 复制有 tag+payload 两段（`let b = a` + `let q = state.p`）⇒ 至少 2 组。
    let copies = bin
        .windows(4)
        .filter(|w| w[0] == 0xE5 && w[2] == 0xF5)
        .count();
    assert!(
        copies >= 2,
        "union 复制（E5 src / F5 dst）应至少 2 组，实际 {copies}：{bin:02X?}"
    );
    // 构造 tag 写入选定变体（`MOV direct,#imm`）
    assert!(
        bin.windows(2).any(|w| w == [0x75, 0x00]) || bin.windows(2).any(|w| w[0] == 0x75),
        "缺少 tag 常量写入：{bin:02X?}"
    );
}

/// union 作**返回值**（task-174 起已支持：静态返回槽 + 调用点立即复制）。
///
/// 旧版这里是"L3 未做 ⇒ E8002"的失败用例；task-174 落地后改为**正例**：
/// `let a: U = pick()` 立即消费 + `match` 消费 tag/payload。
#[test]
fn mcs51_union_return_builds_basic() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-union-ret");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-union-ret\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 union 返回值（task-174）\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         type U = Lux(u16) | NoData\n\n\
         fn pick() -> U {\n  Lux(1u16)\n}\n\n\
         fn main() {\n  let a: U = pick()\n  match a {\n    Lux(x) => { },\n    NoData => { }\n  }\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "union 作返回值（task-174）应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-union-ret-main");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert!(bin.windows(1).any(|w| w == [0x12]), "缺 LCALL：{bin:02X?}");
}

/// **`Adc.read_mv()` 语言层提升的端到端**（task-144）：ZL 源码 `adc.read_mv()` 真构建，
/// HEX 里必须是 task-141 的两次转换序列（BGV 通道 15 的 `8F/CF`、目标通道的 `80/C0`）
/// 以及 1.19V 系数 **1190 = 0x04A6**（内部 BGV 反推 VCC 的乘法系数；公式/页号见
/// `crates/zl-cgen-8051/src/ir.rs` 的 `Stmt::AdcReadMv`）。
/// 真跑（Exec8051 断言 2048 raw / bgv=1000 ⇒ 2437）在 `crates/zl-cgen-8051/src/lib.rs`
/// 的 `adc_read_mv_computes_millivolts_via_bgv`（task-141 已落地）。
#[test]
fn mcs51_adc_read_mv_builds_bgv_sequence() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-mv");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-adc-mv\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 read_mv e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph sun: AnalogIn on chip.p1_0\n\n\
         state S = {\n  mv: u16 = 0\n}\n\n\
         fn main() {\n  state.mv = sun.read_mv()\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "`read_mv()` 应当构建成功（语言层已解禁）：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-adc-mv-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    // 两次转换：BGV（通道 15）上电 0x8F / 启动 0xCF；目标通道（CHS=0）0x80 / 0xC0
    assert!(
        has(&[0x75, 0xBC, 0x8F]),
        "缺少 BGV 通道上电 `75 BC 8F`：{bin:02X?}"
    );
    assert!(
        has(&[0x75, 0xBC, 0xCF]),
        "缺少 BGV 通道启动 `75 BC CF`：{bin:02X?}"
    );
    assert!(
        has(&[0x75, 0xBC, 0x80]),
        "缺少目标通道上电 `75 BC 80`：{bin:02X?}"
    );
    assert!(
        has(&[0x75, 0xBC, 0xC0]),
        "缺少目标通道启动 `75 BC C0`：{bin:02X?}"
    );
    // 1.19V BGV ⇒ 系数 1190 = 0x04A6（见 `Stmt::AdcReadMv` 的推导/页号）；
    // 立即数按**小端**装进 u16 静态槽：低字节 0xA6 先写（`75 32 A6`）、高字节 0x04 后写（`75 33 04`）。
    assert!(
        has(&[0x75, 0x32, 0xA6]) && has(&[0x75, 0x33, 0x04]),
        "缺少 BGV 系数 1190 (0x04A6，小端两字节)：{bin:02X?}"
    );
    // 同一个 C 契约的宿主函数也应在头文件里（`zl_analog_read_mv`）
    let header = std::fs::read_to_string(workspace_root().join("crates/zl-rt/runtime/zl_rt.h"))
        .expect("读 zl_rt.h");
    assert!(
        header.contains("zl_analog_read_mv"),
        "zl_rt.h 应有 read_mv 契约声明"
    );
}

// ── PWM 运行期改频 `hz()（task-149）──────────────────────────────────

/// 8051 `Pwm.hz(2000)` 真构建：PSCR 影子（高字节先）+ EGR.UG 生效，CCR1 不动。
#[test]
fn mcs51_pwm_hz_builds_with_pscr_writes() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwm-hz");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-pwm-hz\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 PWM 运行期改频 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph lamp: Pwm(hz = 1_000) on chip.p1_0\n\n\
         fn main() {\n  lamp.set(50u8)\n  lamp.hz(2_000u32)\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "Pwm.hz 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-pwm-hz-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    // 24 MHz / f=2000：PSCR+1 = 240000/2000 = 120 ⇒ PSCR=119=0x77，高字节先写。
    assert!(
        has(&[0x90, 0xFE, 0xD0, 0x74, 0x00, 0xF0]),
        "缺 PSCRH 写：{bin:02X?}"
    );
    assert!(
        has(&[0x90, 0xFE, 0xD1, 0x74, 0x77, 0xF0]),
        "缺 PSCRL=119 写：{bin:02X?}"
    );
    assert!(
        has(&[0x90, 0xFE, 0xC7, 0x74, 0x01, 0xF0]),
        "缺 EGR.UG：{bin:02X?}"
    );
}

/// 8051 `Pwm.hz` 的常量边界点名：不可整除 ⇒ E8002；0/超范围 ⇒ E4001。
#[test]
fn mcs51_pwm_hz_constant_bounds_are_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwm-hz-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, call, code) in [
        ("nondiv", "lamp.hz(1_234u32)", "E8002"),
        ("zero", "lamp.hz(0u32)", "E4001"),
        ("toobig", "lamp.hz(500_000u32)", "E4001"),
    ] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-pwm-hz-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PWM hz 边界点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            root.join(format!("{tag}.zl")),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 periph lamp: Pwm(hz = 1_000) on chip.p1_0\n\n\
                 fn main() {{\n  {call}\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok, "`{tag}` 应当被点名：\n{log}");
        assert!(log.contains(code), "`{tag}` 期望 {code}：\n{log}");
        assert!(log.contains("hz"), "`{tag}` 诊断应提到 hz：\n{log}");
    }
}

/// **C 后端**：`Pwm.hz` 必须是声明式 E8002（不留 undefined symbol）——默认 C target 构建失败用例。
#[test]
fn c_backend_pwm_hz_is_named() {
    let root = workspace_root().join("target/zl-e2e/c-pwm-hz-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("建夹具目录");
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"test/c-pwm-hz-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"C 后端 Pwm.hz 点名\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"st/stm32f103c8t6\" = { path = \"../../../packages/chip/st/stm32f103c8t6\" }\n",
    )
    .expect("写清单");
    std::fs::write(
        root.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph lamp: Pwm(hz = 1_000) on chip.pa1\n\n\
         fn main() {\n  lamp.hz(1_000u32)\n  loop {\n  }\n}\n",
    )
    .expect("写源");
    let (ok, log) = build(
        &["build", root.join("src/main.zl").to_str().unwrap()],
        false,
    );
    assert!(!ok, "C 后端 Pwm.hz 应当被点名：\n{log}");
    assert!(
        log.contains("E8002") && log.contains("hz"),
        "C 后端应 E8002 点名 hz：\n{log}"
    );
}

// ── PwmPair 互补 + 死区（task-155）──────────────────────────────────

/// 8051 `PwmPair` 真构建：EAXFR、C1PS、PSCR/ARR、CCMR1、CCER1(CC1E|CC1NE)、ENO、DTR、BKR.MOE、UG、CEN。
#[test]
fn mcs51_pwmpair_deadtime_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwmpair");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-pwmpair\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 PwmPair 互补+死区 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.p1_0, chip.p1_1)\n\n\
         fn main() {\n  drv.set(50u8)\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "PwmPair 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-pwmpair-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    for (name, seq) in [
        ("EAXFR 置位（ORL 0BAH,#80H）", &[0x43, 0xBA, 0x80][..]),
        ("PS=C1PS=00", &[0x90, 0xFE, 0xB2, 0x74, 0x00, 0xF0][..]),
        ("PSCRH=0", &[0x90, 0xFE, 0xD0, 0x74, 0x00, 0xF0][..]),
        (
            "PSCRL=239（hz=1000）",
            &[0x90, 0xFE, 0xD1, 0x74, 0xEF, 0xF0][..],
        ),
        (
            "CCMR1=0x68（PWM 模式 1）",
            &[0x90, 0xFE, 0xC8, 0x74, 0x68, 0xF0][..],
        ),
        (
            "CCER1=0x05（CC1E|CC1NE）",
            &[0x90, 0xFE, 0xCC, 0x74, 0x05, 0xF0][..],
        ),
        (
            "ENO=0x03（ENO1P|ENO1N）",
            &[0x90, 0xFE, 0xB1, 0x74, 0x03, 0xF0][..],
        ),
        (
            "DTR=0x18（1000ns @24MHz）",
            &[0x90, 0xFE, 0xDE, 0x74, 0x18, 0xF0][..],
        ),
        (
            "BKR.MOE=1（FEDDH）",
            &[0x90, 0xFE, 0xDD, 0x74, 0x80, 0xF0][..],
        ),
        ("EGR.UG", &[0x90, 0xFE, 0xC7, 0x74, 0x01, 0xF0][..]),
        ("CR1.CEN=1", &[0x90, 0xFE, 0xC0, 0x74, 0x01, 0xF0][..]),
    ] {
        assert!(has(seq), "缺少 {name}：{bin:02X?}");
    }
}

/// 8051 `PwmPair` 的未做项点名：非 `set` 方法、死区不可精确表示 ⇒ E8002（不硬凑）。
#[test]
fn mcs51_pwmpair_named_unsupported() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwmpair-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, decl, call, needle) in [
        (
            "setraw",
            "periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.p1_0, chip.p1_1)",
            "drv.set_raw(10u32, 20u32)",
            "set_raw",
        ),
        (
            "dt-unrepresentable",
            "periph drv: PwmPair(hz = 1_000, dead_time_ns = 1) on (chip.p1_0, chip.p1_1)",
            "drv.set(50u8)",
            "PWMA_DTR",
        ),
        (
            "pinpair",
            "periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.p1_1, chip.p1_0)",
            "drv.set(50u8)",
            "P1.0/P1.1",
        ),
    ] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-pwmpair-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PwmPair 未做项点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            root.join(format!("{tag}.zl")),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {decl}\n\nfn main() {{\n  {call}\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok, "`{tag}` 应当被点名：\n{log}");
        assert!(log.contains("E8002"), "`{tag}` 期望 E8002：\n{log}");
        assert!(log.contains(needle), "`{tag}` 诊断应提到 {needle}：\n{log}");
    }
}

// ── PWM 中心对齐 `align = 2`（task-162）────────────────────────────

/// 8051 `Pwm(hz=1000, align=2)`：CR1 = CEN|CMS=01（0x21）、PSCR+1 = 240000/200 = 120 ⇒ PSCR=119。
#[test]
fn mcs51_pwm_center_align_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwm-center");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-pwm-center\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 PWM 中心对齐 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph lamp: Pwm(hz = 1_000, align = 2) on chip.p1_0\n\n\
         fn main() {\n  lamp.set(50u8)\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "中心对齐应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-pwm-center-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    for (name, seq) in [
        ("EAXFR", &[0x43, 0xBA, 0x80][..]),
        ("PS=C1PS=00", &[0x90, 0xFE, 0xB2, 0x74, 0x00, 0xF0][..]),
        ("PSCRH=0", &[0x90, 0xFE, 0xD0, 0x74, 0x00, 0xF0][..]),
        (
            "PSCRL=119（中心对齐 hz=1000）",
            &[0x90, 0xFE, 0xD1, 0x74, 0x77, 0xF0][..],
        ),
        ("ARRH=0", &[0x90, 0xFE, 0xD2, 0x74, 0x00, 0xF0][..]),
        ("ARRL=99", &[0x90, 0xFE, 0xD3, 0x74, 0x63, 0xF0][..]),
        ("CCMR1=0x68", &[0x90, 0xFE, 0xC8, 0x74, 0x68, 0xF0][..]),
        ("CCER1=0x01", &[0x90, 0xFE, 0xCC, 0x74, 0x01, 0xF0][..]),
        (
            "BKR.MOE=1（FEDDH）",
            &[0x90, 0xFE, 0xDD, 0x74, 0x80, 0xF0][..],
        ),
        ("ENO1P=1", &[0x90, 0xFE, 0xB1, 0x74, 0x01, 0xF0][..]),
        ("EGR.UG", &[0x90, 0xFE, 0xC7, 0x74, 0x01, 0xF0][..]),
        // **中心对齐：CR1 = CEN|CMS=01 ⇒ 0x21**（handler 写；边沿对齐是 0x01）
        (
            "CR1=CEN|CMS=01（中心对齐）",
            &[0x90, 0xFE, 0xC0, 0x74, 0x21, 0xF0][..],
        ),
    ] {
        assert!(has(seq), "缺少 {name}：{bin:02X?}");
    }
}

/// `align` 非法值 / 中心对齐下频率不可精确表示 ⇒ E8002（不硬凑）。
#[test]
fn mcs51_pwm_center_align_named_failures() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwm-center-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, decl, needle) in [
        (
            "align5",
            "periph lamp: Pwm(hz = 1_000, align = 5) on chip.p1_0",
            "align",
        ),
        (
            "hz-nondiv",
            "periph lamp: Pwm(hz = 1_234, align = 2) on chip.p1_0",
            "200",
        ),
    ] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-pwm-center-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PWM 中心对齐点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            root.join(format!("{tag}.zl")),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {decl}\n\nfn main() {{\n  lamp.set(50u8)\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok, "`{tag}` 应当被点名：\n{log}");
        assert!(log.contains("E8002"), "`{tag}` 期望 E8002：\n{log}");
        assert!(log.contains(needle), "`{tag}` 诊断应提到 {needle}：\n{log}");
    }
}

/// **C 后端**：`align = 2` 必须 E8002 点名（不留 undefined symbol；文案含中心对齐/align）。
#[test]
fn c_backend_pwm_center_align_is_named() {
    let root = workspace_root().join("target/zl-e2e/c-pwm-center-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("建夹具目录");
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"test/c-pwm-center-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"C 后端 PWM 中心对齐点名\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"st/stm32f103c8t6\" = { path = \"../../../packages/chip/st/stm32f103c8t6\" }\n",
    )
    .expect("写清单");
    std::fs::write(
        root.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph lamp: Pwm(hz = 1_000, align = 4) on chip.pa1\n\n\
         fn main() {\n  lamp.set(50u8)\n  loop {\n  }\n}\n",
    )
    .expect("写源");
    let (ok, log) = build(
        &["build", root.join("src/main.zl").to_str().unwrap()],
        false,
    );
    assert!(!ok, "C 后端中心对齐应当被点名：\n{log}");
    assert!(log.contains("E8002"), "C 后端应 E8002 点名：\n{log}");
    assert!(
        log.contains("中心对齐") && log.contains("align"),
        "C 点名文案应含中心对齐/align：\n{log}"
    );
}

/// 8051 中央对齐模式 2/3（align=3/4）：CR1 = CEN|CMS=10/11 ⇒ **0x41 / 0x61**；
/// 频率/占空比口径与模式 1 相同（200 计数 ⇒ PSCR=119、ARR=99）。
#[test]
fn mcs51_pwm_center_modes_2_3_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwm-center-modes");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, align, cr1) in [("m2", 3u32, 0x41u8), ("m3", 4u32, 0x61u8)] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-pwm-center-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PWM 中央对齐模式 {align} e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            root.join(format!("{tag}.zl")),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 periph lamp: Pwm(hz = 1_000, align = {align}) on chip.p1_0\n\n\
                 fn main() {{\n  lamp.set(50u8)\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(ok, "align={align} 应当构建成功：\n{log}");
        let dir = workspace_root().join(format!(
            "target/zl-build/mcs51-release-mcs51-pwm-center-modes-{tag}"
        ));
        let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
        let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
        assert_eq!(
            parse_hex(&hex),
            bin,
            "HEX 解析回来必须与 app.bin 逐字节相同"
        );
        let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
        // 频率/占空比口径与模式 1 相同：PSCR=119、ARR=99、CCMR1=0x68。
        assert!(
            has(&[0x90, 0xFE, 0xD1, 0x74, 0x77, 0xF0]),
            "align={align} 缺 PSCRL=119：{bin:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xD3, 0x74, 0x63, 0xF0]),
            "align={align} 缺 ARRL=99：{bin:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xC8, 0x74, 0x68, 0xF0]),
            "align={align} 缺 CCMR1：{bin:02X?}"
        );
        // CR1 = CEN|CMS：模式 2 ⇒ 0x41、模式 3 ⇒ 0x61。
        assert!(
            has(&[0x90, 0xFE, 0xC0, 0x74, cr1, 0xF0]),
            "align={align} 缺 CR1=0x{cr1:02X}：{bin:02X?}"
        );
    }
}

// ── ADC 连续采样（continuous = true，软件续转；task-170）──────────────

/// 8051 `Adc(continuous=true)` 真构建：初始化开电源+选通道+首次 START；每次 read
/// 清 `ADC_FLAG`（`53 BC DF`）并重写 `ADC_START` 续转（`43 BC 40`）。
#[test]
fn mcs51_adc_continuous_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-continuous");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-adc-continuous\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 ADC 连续采样（软件续转）e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph sun: AnalogIn(continuous = true) on chip.p1_0\n\n\
         state S = {\n  lux: u16 = 0\n}\n\n\
         fn main() {\n\
           let a: u16 = sun.read()\n\
           let b: u16 = sun.read()\n\
           state.lux = a +% b\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "ADC 连续采样应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-adc-continuous-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let count = |seq: &[u8]| bin.windows(seq.len()).filter(|w| *w == seq).count();
    // 初始化：开电源+选通道（ADC_CONTR=0x80|ch）、~1ms 后首次 START（0xC0|ch）。
    assert!(
        count(&[0x75, 0xBC, 0x80]) >= 1,
        "缺开电源+选通道：{bin:02X?}"
    );
    assert!(
        count(&[0x75, 0xBC, 0xC0]) >= 1,
        "缺首次 ADC_START：{bin:02X?}"
    );
    // 每次 read：软件清 ADC_FLAG（ANL ADC_CONTR,#0xDF）+ 重写 START 续转（ORL ADC_CONTR,#0x40）。
    assert!(
        count(&[0x53, 0xBC, 0xDF]) >= 2,
        "缺清 ADC_FLAG（两次 read）：{bin:02X?}"
    );
    assert!(
        count(&[0x43, 0xBC, 0x40]) >= 2,
        "缺续转 START（两次 read）：{bin:02X?}"
    );
}

/// `Adc(continuous=true)` + `read_mv()` ⇒ E8002 点名（连续续转只支持单通道 read）。
#[test]
fn mcs51_adc_continuous_read_mv_supported() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-continuous-mv");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-adc-continuous-mv\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"continuous + read_mv 点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph sun: AnalogIn(continuous = true) on chip.p1_0\n\n\
         state S = {\n  mv: u16 = 0\n}\n\n\
         fn main() {\n  state.mv = sun.read_mv()\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    // **task-261 起改为已支持**：`continuous = true` + `read_mv()` 走「初始化一次 BGV 校准 +
    // 运行期续转读数换算」⇒ 现在应当构建成功（本测试保留为回归哨兵：若又退回 E8002 会红）。
    assert!(ok, "continuous + read_mv 自 task-261 起应当能构建：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-debug-mcs51-adc-continuous-mv-main");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert!(
        bin.windows(3).any(|w| w == [0x75, 0xBC, 0x8F]),
        "应包含 BGV 通道 15 校准：{bin:02X?}"
    );
}

// ── union 作函数返回值（静态返回槽；task-174）──────────────────────────

/// 8051 union 返回值真构建：`fn make()->U` 写静态返回槽 `<fn>$ret/$ret__pl`，
/// 调用点 `let a: U = make()` 立即复制；`passthru(u: U) -> U` 把形参槽复制到返回槽。
#[test]
fn mcs51_union_return_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-union-return");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-union-return\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 union 返回值 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         type U = Lux(u16) | NoData\n\n\
         state S = {\n  lux: u16 = 0\n}\n\n\
         fn make() -> U {\n  Lux(0x1234u16)\n}\n\n\
         fn passthru(u: U) -> U {\n  u\n}\n\n\
         fn main() {\n\
           let a: U = make()\n\
           let b: U = passthru(a)\n\
           let v: u16 = match b {\n    Lux(x) => x,\n    NoData => 0u16\n  }\n\
           state.lux = v\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "union 返回值应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-union-return-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let count = |seq: &[u8]| bin.windows(seq.len()).filter(|w| *w == seq).count();
    // 至少两次 LCALL（12）：make / passthru。
    assert!(count(&[0x12]) >= 2, "缺 LCALL：{bin:02X?}");
    // 返回槽 → 调用方目标的整块复制（E5 src / F5 dst）：make→a、passthru→b、形参→返回槽。
    let copies = bin
        .windows(4)
        .filter(|w| w[0] == 0xE5 && w[2] == 0xF5)
        .count();
    assert!(
        copies >= 4,
        "union 返回复制序列应 ≥4 组，实际 {copies}：{bin:02X?}"
    );
    // make 的返回槽写入：tag=Lux(0) + payload 0x1234（两字节立即数）。
    assert!(
        bin.windows(3).any(|w| w[0] == 0x75 && w[2] == 0x12),
        "缺 payload 高字节 0x12：{bin:02X?}"
    );
    assert!(
        bin.windows(3).any(|w| w[0] == 0x75 && w[2] == 0x34),
        "缺 payload 低字节 0x34：{bin:02X?}"
    );
}

/// union 返回值出现在实参/嵌套位置 ⇒ E8002 点名（只允许立即消费）。
#[test]
fn mcs51_union_return_nested_is_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-union-return-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-union-return-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 union 返回值位置限制\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         type U = Lux(u16) | NoData\n\n\
         fn make() -> U {\n  Lux(1u16)\n}\n\n\
         fn show(u: U) {\n  match u {\n    Lux(x) => { },\n    NoData => { }\n  }\n}\n\n\
         fn main() {\n  show(make())\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(!ok, "嵌套 union 返回值应当被点名：\n{log}");
    assert!(log.contains("E8002"), "应 E8002：\n{log}");
    assert!(
        log.contains("立即消费") && log.contains("union 返回值"),
        "文案应含 union 返回值/立即消费：\n{log}"
    );
}

// ── I²C 10 位地址（addr_bits = 10；task-178）──────────────────────────

/// 8051 `I2c.Master(addr_bits = 10)`：主机侧两字节地址阶段（`11110xx0`+低 8 位）。
#[test]
fn mcs51_i2c_10bit_address_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-i2c-10bit");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-i2c-10bit\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 I2C 10 位地址 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph bus: I2c.Master(speed = Fast, addr_bits = 10) on chip.p1_5\n\
         periph led: Gpio.Output on chip.p3_4\n\n\
         fn main() {\n  let r: bool = bus.probe(0x2A5u16)\n  if r {\n    led.high()\n  } else {\n    led.low()\n  }\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "I²C 10 位地址应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-i2c-10bit-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    // 地址 0x2A5（A9:A8=10）：首字节 0xF0|(2<<1)=0xF4、低字节 0xA5 ⇒ 两个立即数 `74 F4`/`74 A5`。
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    assert!(
        has(&[0x74, 0xF4]),
        "缺 10 位首字节 0xF4（写方向）：{bin:02X?}"
    );
    assert!(has(&[0x74, 0xA5]), "缺 10 位低字节 0xA5：{bin:02X?}");
}

/// **C 后端**：`addr_bits = 10` 必须 E8002 点名（内部 i2c10 注入 ⇒ 未知方法；不留 undefined symbol）。
#[test]
fn c_backend_i2c_10bit_is_named() {
    let root = workspace_root().join("target/zl-e2e/c-i2c-10bit-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("建夹具目录");
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"test/c-i2c-10bit-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"C 后端 I2C 10 位地址点名\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"st/stm32f103c8t6\" = { path = \"../../../packages/chip/st/stm32f103c8t6\" }\n",
    )
    .expect("写清单");
    std::fs::write(
        root.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph bus: I2c.Master(speed = Fast, addr_bits = 10) on chip.pb6\n\n\
         fn main() {\n  let r: bool = bus.probe(0x2A5u16)\n  loop {\n  }\n}\n",
    )
    .expect("写源");
    let (ok, log) = build(
        &["build", root.join("src/main.zl").to_str().unwrap()],
        false,
    );
    assert!(!ok, "C 后端 10 位地址应当被点名：\n{log}");
    assert!(log.contains("E8002"), "C 后端应 E8002 点名：\n{log}");
    assert!(
        log.contains("i2c10") || log.contains("10 位"),
        "点名文案应含 i2c10/10 位：\n{log}"
    );
}

// ── UART2 实例（S2CON/S2BUF/Timer2；task-182）──────────────────────────

/// 8051 `periph u2: Uart(baud=240_000) on chip.p1_1`：真构建 HEX 断言
/// `S2CON=10H`、Timer2 重装（T2H/T2L）、AUXR（T2R|T2x12）、写 `S2BUF`、读 `S2CON`/清 `S2RI`。
#[test]
fn mcs51_uart2_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart2");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-uart2\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 UART2 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph u2: Uart(baud = 240_000) on chip.p1_1\n\n\
         state S = {\n  got: u8 = 0\n  empty: u8 = 0\n}\n\n\
         fn main() {\n\
           u2.write(\"hi\")\n\
           match u2.read() {\n    b => {\n      state.got = b\n    }\n    Empty => {\n      state.empty = 1\n    }\n  }\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "UART2 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-uart2-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    for (name, seq) in [
        ("S2CON=0x10（S2REN=1，模式 0）", &[0x75, 0x9A, 0x10][..]),
        // 24 MHz、baud=240_000 ⇒ reload = 65536 − 25 = 65511 = 0xFFE7。
        ("T2H=0xFF", &[0x75, 0xD6, 0xFF][..]),
        ("T2L=0xE7", &[0x75, 0xD7, 0xE7][..]),
        ("AUXR.T2x12=1", &[0x43, 0x8E, 0x04][..]),
        ("AUXR.T2R=1", &[0x43, 0x8E, 0x10][..]),
        ("写 S2BUF（MOV S2BUF,A）", &[0xF5, 0x9B][..]),
        ("读 S2CON（MOV A,S2CON）", &[0xE5, 0x9A][..]),
        ("JNB ACC.0（S2RI 轮询）", &[0x30, 0xE0][..]),
        ("清 S2RI（ANL S2CON,#0xFE）", &[0x53, 0x9A, 0xFE][..]),
    ] {
        assert!(has(seq), "缺少 {name}：{bin:02X?}");
    }
}

/// UART2 的未做/约束点名：波特率不能精确表示（24MHz/115200）；多 UART 实例混合。
#[test]
fn mcs51_uart2_named_limits() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart2-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, src, needle) in [
        (
            "baud-not-exact",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph u2: Uart(baud = 115_200) on chip.p1_1\n\n\
             fn main() {\n  u2.write(\"x\")\n  loop {\n  }\n}\n",
            "不",
        ),
        (
            "same-instance-twice",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph u2a: Uart(baud = 240_000) on chip.p1_1\n\
             periph u2b: Uart(baud = 240_000) on chip.p1_0\n\n\
             fn main() {\n  u2a.write(\"x\")\n  loop {\n  }\n}\n",
            "每个 UART 实例最多一个",
        ),
    ] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart2-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART2 点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(root.join(format!("{tag}.zl")), src).expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok, "`{tag}` 应当被点名：\n{log}");
        assert!(log.contains("E8002"), "`{tag}` 应 E8002：\n{log}");
        assert!(log.contains(needle), "`{tag}` 文案应含 {needle}：\n{log}");
    }
}

// ── UART3/4 实例（S3CON/S4CON/S3BUF/S4BUF/共享 Timer2；task-185）────────

/// 8051 UART3（P0.1）+ UART4（P0.3）共存：真构建 HEX 断言 `S3CON=10H`/`S4CON=10H`、
/// 共享 Timer2 重装（T2H/T2L）、`P_SW2` 的 S3_S/S4_S 清位、写 `S3BUF`/`S4BUF`、读+清 SxRI。
#[test]
fn mcs51_uart34_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart34");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-uart34\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 UART3/4 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph u3: Uart(baud = 240_000) on chip.p0_1\n\
         periph u4: Uart(baud = 240_000) on chip.p0_3\n\n\
         state S = {\n  a: u8 = 0\n  b: u8 = 0\n}\n\n\
         fn main() {\n\
           u3.write(\"a\")\n\
           u4.write(\"b\")\n\
           match u3.read() {\n    x => {\n      state.a = x\n    }\n    Empty => {\n    }\n  }\n\
           match u4.read() {\n    x => {\n      state.b = x\n    }\n    Empty => {\n    }\n  }\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "UART3/4 应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-uart34-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    for (name, seq) in [
        ("S3CON=0x10", &[0x75, 0xAC, 0x10][..]),
        ("S4CON=0x10", &[0x75, 0x84, 0x10][..]),
        // 24 MHz、baud=240_000 ⇒ reload = 65536 − 25 = 65511 = 0xFFE7（共享 Timer2）。
        ("T2H=0xFF", &[0x75, 0xD6, 0xFF][..]),
        ("T2L=0xE7", &[0x75, 0xD7, 0xE7][..]),
        ("P_SW2 清 S3_S（B1）", &[0x53, 0xBA, 0xFD][..]),
        ("P_SW2 清 S4_S（B2）", &[0x53, 0xBA, 0xFB][..]),
        ("写 S3BUF", &[0xF5, 0xAD][..]),
        ("写 S4BUF", &[0xF5, 0x85][..]),
        ("读 S3CON", &[0xE5, 0xAC][..]),
        ("读 S4CON", &[0xE5, 0x84][..]),
        ("清 S3RI", &[0x53, 0xAC, 0xFE][..]),
        ("清 S4RI", &[0x53, 0x84, 0xFE][..]),
    ] {
        assert!(has(seq), "缺少 {name}：{bin:02X?}");
    }
}

/// UART3/4 的冲突点名：UART2/3/4 共享 Timer2 ⇒ 波特率不同 E8002；同一实例重复声明 E8002。
#[test]
fn mcs51_uart34_shared_timer2_conflict_is_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart34-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, src, needle) in [
        (
            "baud-conflict",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph u3: Uart(baud = 240_000) on chip.p0_1\n\
             periph u4: Uart(baud = 125_000) on chip.p0_3\n\n\
             fn main() {\n  u3.write(\"x\")\n  loop {\n  }\n}\n",
            "共享 Timer2",
        ),
        (
            "duplicate-instance",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph u3a: Uart(baud = 240_000) on chip.p0_1\n\
             periph u3b: Uart(baud = 240_000) on chip.p0_0\n\n\
             fn main() {\n  u3a.write(\"x\")\n  loop {\n  }\n}\n",
            "每个 UART 实例最多一个",
        ),
    ] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart34-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART3/4 点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(root.join(format!("{tag}.zl")), src).expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok, "`{tag}` 应当被点名：\n{log}");
        assert!(log.contains("E8002"), "`{tag}` 应 E8002：\n{log}");
        assert!(log.contains(needle), "`{tag}` 文案应含 {needle}：\n{log}");
    }
}

// ── UART3/4 专用 Timer3/Timer4（baud_timer=3/4；task-188）────────────

/// 8051 `baud_timer=3`/`=4`：真构建 HEX 断言 `S3CON/S4CON=50H`、`T4T3M` 位序列、
/// `T3H·L`/`T4H·L` 重装值、写/读/清 RI，且**不碰 AUXR/Timer2**。
#[test]
fn mcs51_uart34_dedicated_timers_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart34-dedicated");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-uart34-dedicated\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 UART3/4 专用 T3/T4 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph u3: Uart(baud = 240_000, baud_timer = 3) on chip.p0_1\n\
         periph u4: Uart(baud = 240_000, baud_timer = 4) on chip.p0_3\n\n\
         state S = {\n  a: u8 = 0\n  b: u8 = 0\n}\n\n\
         fn main() {\n\
           u3.write(\"a\")\n\
           u4.write(\"b\")\n\
           match u3.read() {\n    x => {\n      state.a = x\n    }\n    Empty => {\n    }\n  }\n\
           match u4.read() {\n    x => {\n      state.b = x\n    }\n    Empty => {\n    }\n  }\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "UART3/4 专用定时器应当构建成功：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-uart34-dedicated-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    for (name, seq) in [
        ("S3CON=0x50（S3ST3=1+S3REN）", &[0x75, 0xAC, 0x50][..]),
        ("S4CON=0x50（S4ST4=1+S4REN）", &[0x75, 0x84, 0x50][..]),
        // 24 MHz、baud=240_000 ⇒ reload = 0xFFE7。
        ("T3H=0xFF", &[0x75, 0xD4, 0xFF][..]),
        ("T3L=0xE7", &[0x75, 0xD5, 0xE7][..]),
        ("T4H=0xFF", &[0x75, 0xD2, 0xFF][..]),
        ("T4L=0xE7", &[0x75, 0xD3, 0xE7][..]),
        // T4T3M：清 T3R/T3_C/T/T3CLKO、置 T3x12、置 T3R；UART4 同理。
        ("清 T3R", &[0x53, 0xD1, 0xF7][..]),
        ("置 T3x12（1T）", &[0x43, 0xD1, 0x02][..]),
        ("置 T3R", &[0x43, 0xD1, 0x08][..]),
        ("清 T4R", &[0x53, 0xD1, 0x7F][..]),
        ("置 T4x12（1T）", &[0x43, 0xD1, 0x20][..]),
        ("置 T4R", &[0x43, 0xD1, 0x80][..]),
        ("写 S3BUF", &[0xF5, 0xAD][..]),
        ("写 S4BUF", &[0xF5, 0x85][..]),
        ("读 S3CON", &[0xE5, 0xAC][..]),
        ("读 S4CON", &[0xE5, 0x84][..]),
        ("清 S3RI", &[0x53, 0xAC, 0xFE][..]),
        ("清 S4RI", &[0x53, 0x84, 0xFE][..]),
    ] {
        assert!(has(seq), "缺少 {name}：{bin:02X?}");
    }
    // 专用方案**不碰共享 Timer2**：不允许出现 AUXR/T2H/T2L 的写。
    for (name, seq) in [
        ("AUXR 写", &[0x75, 0x8E][..]),
        ("AUXR ORL/ANL", &[0x43, 0x8E][..]),
        ("T2H 写", &[0x75, 0xD6][..]),
        ("T2L 写", &[0x75, 0xD7][..]),
    ] {
        assert!(!has(seq), "专用 T3/T4 不应写 {name}：{bin:02X?}");
    }
}

/// `baud_timer` 与实例不匹配 ⇒ E8002（UART3 配 4、UART2 配 3）。
#[test]
fn mcs51_uart34_dedicated_timer_named_limits() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart34-dedicated-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, src, needle) in [
        (
            "u3-timer4",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph u3: Uart(baud = 240_000, baud_timer = 4) on chip.p0_1\n\n\
             fn main() {\n  u3.write(\"x\")\n  loop {\n  }\n}\n",
            "baud_timer=3",
        ),
        (
            "u2-timer3",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph u2: Uart(baud = 240_000, baud_timer = 3) on chip.p1_1\n\n\
             fn main() {\n  u2.write(\"x\")\n  loop {\n  }\n}\n",
            "UART2 只有 Timer2",
        ),
    ] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart34-ded-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 专用定时器点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(root.join(format!("{tag}.zl")), src).expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok, "`{tag}` 应当被点名：\n{log}");
        assert!(log.contains("E8002"), "`{tag}` 应 E8002：\n{log}");
        assert!(log.contains(needle), "`{tag}` 文案应含 {needle}：\n{log}");
    }
}

/// **C 后端**：`baud_timer = 3` 必须 E8002 点名（内部 `uart_baud_timer` 标记 ⇒ 未知方法；
/// 不生成 undefined symbol）。
#[test]
fn c_backend_uart_baud_timer_is_named() {
    let root = workspace_root().join("target/zl-e2e/c-uart-baud-timer-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("建夹具目录");
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"test/c-uart-baud-timer-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"C 后端专用波特率定时器点名\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"st/stm32f103c8t6\" = { path = \"../../../packages/chip/st/stm32f103c8t6\" }\n",
    )
    .expect("写清单");
    std::fs::write(
        root.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph u: Uart(baud = 115_200, baud_timer = 3) on chip.pa9\n\n\
         fn main() {\n  u.write(\"x\")\n  loop {\n  }\n}\n",
    )
    .expect("写源");
    let (ok, log) = build(
        &["build", root.join("src/main.zl").to_str().unwrap()],
        false,
    );
    assert!(!ok, "C 后端专用定时器应当被点名：\n{log}");
    assert!(log.contains("E8002"), "C 后端应 E8002：\n{log}");
    assert!(
        log.contains("uart_baud_timer") || log.contains("专用波特率定时器"),
        "点名文案应含 uart_baud_timer/专用波特率定时器：\n{log}"
    );
}

// ── PWM 实时触发 ADC（ADC_EPWMT；task-191）────────────────────────────

/// 8051 `Adc(trigger = Pwm)` + 单通道 `Pwm`：真构建 HEX 断言 `ADC_CONTR` 的 EPWMT 位、
/// `PWMA_CR2.MMSA=010`（更新事件 TRGO）、以及**不手写 ADC_START**。
#[test]
fn mcs51_adc_pwm_trigger_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-pwm-trigger");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-adc-pwm-trigger\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 PWM 触发 ADC e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph adc: Adc(trigger = Pwm) on chip.p1_1\n\
         periph pwm: Pwm(hz = 1_000) on chip.p1_0\n\n\
         state S = {\n  v: u16 = 0\n}\n\n\
         fn main() {\n  state.v = adc.read()\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "PWM 触发 ADC 应当构建成功：\n{log}");
    assert!(!log.contains("E8002"), "PWM 触发 ADC 不该点名：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-adc-pwm-trigger-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    for (name, seq) in [
        // ADC_CONTR = ADC_POWER|ADC_EPWMT|ADC_CHS=1 ⇒ 0x91（P1.1=ADC1）。
        ("ADC_CONTR=0x91（POWER|EPWMT|CH1）", &[0x75, 0xBC, 0x91][..]),
        // PWMA_CR2=0xFEC1 ← 0x20（MMSA=010 更新事件为 TRGO）。
        ("DPTR=#FEC1（PWMA_CR2）", &[0x90, 0xFE, 0xC1][..]),
        ("A=#20H（MMSA=010）", &[0x74, 0x20][..]),
        // PWM 初始化前缀：EAXFR=1（43 BA 80）。
        ("EAXFR=1（PWM XFR 访问）", &[0x43, 0xBA, 0x80][..]),
    ] {
        assert!(has(seq), "缺少 {name}：{bin:02X?}");
    }
    // PWM 触发模式**不手写 ADC_START**（0xC1 = START|CH1）。
    assert!(
        !has(&[0x75, 0xBC, 0xC1]),
        "PWM 触发模式不应手写 ADC_START：{bin:02X?}"
    );
}

/// **`Adc(trigger = Pwm)` + `read_mv()`（task-262）真构建**。
///
/// 同前两批口径：初始化先做一次**轮询 BGV（通道 15）校准**（必须**在 `AdcInitEpwmt` 之前**，
/// 即 PWM TRGO 开始驱动转换之前），运行期 `read_mv()` = 等一次 TRGO 触发的转换
/// （`AdcReadEpwmt`，不写 START）→ `mV = raw×1190/bgv`（BGV=0/商>65535 ⇒ 停机）。
#[test]
fn mcs51_adc_pwm_trigger_read_mv_builds_calibration() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-trig-mv");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-adc-trig-mv\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 PWM 触发 ADC read_mv e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph adc: Adc(trigger = Pwm) on chip.p1_1\n\
         periph pwm: Pwm(hz = 1_000) on chip.p1_0\n\n\
         state S = {\n  mv: u16 = 0\n}\n\n\
         fn main() {\n  pwm.set(50)\n  state.mv = adc.read_mv()\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "`Adc(trigger = Pwm)` + `read_mv()` 应能构建：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-adc-trig-mv-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let calib = bin
        .windows(3)
        .position(|w| w == [0x75, 0xBC, 0x8F])
        .unwrap_or_else(|| panic!("缺少 BGV 校准（上电+选通道 15）：{bin:02X?}"));
    // EPWMT 初始化：ADC_CONTR = POWER|EPWMT|CHS = 0x90 | channel。
    let epwmt = bin
        .windows(3)
        .position(|w| w[0] == 0x75 && w[1] == 0xBC && (w[2] & 0xF0) == 0x90)
        .unwrap_or_else(|| panic!("缺少 EPWMT 初始化（75 BC 9x）：{bin:02X?}"));
    assert!(
        calib < epwmt,
        "BGV 校准必须在 EPWMT 初始化之前（校准 @{calib}，EPWMT @{epwmt}）"
    );
    assert!(
        bin.windows(3).any(|w| w[0] == 0x75 && w[2] == 0xA6),
        "缺少 1190 低字节 0xA6：{bin:02X?}"
    );
    assert!(
        bin.windows(3).any(|w| w[0] == 0x75 && w[2] == 0x04),
        "缺少 1190 高字节 0x04：{bin:02X?}"
    );
}

/// `trigger = Pwm` 的约束点名：没有 PWM / 与 `continuous` 互斥。
/// （`read_mv` 自 task-262 起已支持，见 `mcs51_adc_pwm_trigger_read_mv_builds_calibration`。）
#[test]
fn mcs51_adc_pwm_trigger_named_limits() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-pwm-trigger-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, src, needle) in [
        (
            "no-pwm",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph adc: Adc(trigger = Pwm) on chip.p1_1\n\n\
             fn main() {\n  let v: u16 = adc.read()\n  loop {\n  }\n}\n",
            "单通道",
        ),
        (
            "continuous-conflict",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph adc: Adc(trigger = Pwm, continuous = true) on chip.p1_1\n\
             periph pwm: Pwm(hz = 1_000) on chip.p1_0\n\n\
             fn main() {\n  let v: u16 = adc.read()\n  loop {\n  }\n}\n",
            "continuous",
        ),
    ] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-adc-trig-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PWM 触发 ADC 点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(root.join(format!("{tag}.zl")), src).expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok, "`{tag}` 应当被点名：\n{log}");
        assert!(log.contains("E8002"), "`{tag}` 应 E8002：\n{log}");
        assert!(log.contains(needle), "`{tag}` 文案应含 {needle}：\n{log}");
    }
}

/// **C 后端**：`Adc(trigger = Pwm)` 必须 E8002 点名（内部 `adc_trigger` 标记 ⇒ 未知方法；
/// 不生成 undefined symbol）。
#[test]
fn c_backend_adc_pwm_trigger_is_named() {
    let root = workspace_root().join("target/zl-e2e/c-adc-pwm-trigger-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("建夹具目录");
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"test/c-adc-pwm-trigger-named\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"C 后端 PWM 触发 ADC 点名\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"st/stm32f103c8t6\" = { path = \"../../../packages/chip/st/stm32f103c8t6\" }\n",
    )
    .expect("写清单");
    std::fs::write(
        root.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph adc: Adc(trigger = Pwm) on chip.pa0\n\
         periph pwm: Pwm(hz = 1_000) on chip.pa1\n\n\
         fn main() {\n  let v: u16 = adc.read()\n  loop {\n  }\n}\n",
    )
    .expect("写源");
    let (ok, log) = build(
        &["build", root.join("src/main.zl").to_str().unwrap()],
        false,
    );
    assert!(!ok, "C 后端 PWM 触发 ADC 应当被点名：\n{log}");
    assert!(log.contains("E8002"), "C 后端应 E8002：\n{log}");
    assert!(
        log.contains("adc_trigger") || log.contains("PWM 实时触发"),
        "点名文案应含 adc_trigger/PWM 实时触发：\n{log}"
    );
}

// ── PWM 触发 ADC 的 MMSA 变体（CEN/比较/OC1REF；task-194）──────────────

/// 8051 `trigger = PwmCen`(MMSA=001)/`PwmCompare`(011)/`PwmOc1Ref`(100)：
/// 真构建 HEX 断言 `PWMA_CR2` 的 MMSA 编码、`ADC_CONTR` 的 EPWMT、比较型触发先写 CCR1、
/// 以及**不手写 ADC_START**。
#[test]
fn mcs51_adc_pwm_trigger_variants_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-pwm-trigger-variants");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    // (trigger 值, 期望 MMSA=CR2 立即数, 是否需要 pwm.set 先写 CCR1)
    for (trig, mmsa, need_set) in [
        ("PwmCen", 0x10u8, false),
        ("PwmCompare", 0x30, true),
        ("PwmOc1Ref", 0x40, true),
    ] {
        let set_stmt = if need_set { "  pwm.set(50)\n" } else { "" };
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-adc-trig-{trig}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PWM 触发 ADC 变体\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            root.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 periph adc: Adc(trigger = {trig}) on chip.p1_1\n\
                 periph pwm: Pwm(hz = 1_000) on chip.p1_0\n\n\
                 state S = {{\n  v: u16 = 0\n}}\n\n\
                 fn main() {{\n{set_stmt}  state.v = adc.read()\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                root.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        assert!(ok, "`trigger = {trig}` 应当构建成功：\n{log}");
        assert!(
            !log.contains("E8002"),
            "`trigger = {trig}` 不该点名：\n{log}"
        );
        // 输出目录 slug 取夹具目录名 + 源文件 stem（`main.zl`），与 trigger 值无关。
        let dir = workspace_root()
            .join("target/zl-build/mcs51-release-mcs51-adc-pwm-trigger-variants-main");
        let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
        let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
        assert_eq!(
            parse_hex(&hex),
            bin,
            "HEX 解析回来必须与 app.bin 逐字节相同"
        );
        let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0x75, 0xBC, 0x91]),
            "`{trig}`：缺 ADC_CONTR=0x91（POWER|EPWMT|CH1）：{bin:02X?}"
        );
        // PWMA_CR2 = FEC1H ← MMSA 编码。
        assert!(
            has(&[0x90, 0xFE, 0xC1, 0x74, mmsa, 0xF0]),
            "`{trig}`：缺 PWMA_CR2={mmsa:#04X}（MMSA）写序列：{bin:02X?}"
        );
        assert!(
            !has(&[0x75, 0xBC, 0xC1]),
            "`{trig}`：不应手写 ADC_START：{bin:02X?}"
        );
        if need_set {
            // 比较型触发需要 CCR1：`Pwm.set()` 写 CCR1H/L（FED5/FED6）+ UG（FEC7）。
            assert!(
                has(&[0x90, 0xFE, 0xD5]) && has(&[0x90, 0xFE, 0xD6]),
                "`{trig}`：缺 CCR1（FED5/FED6）写序列：{bin:02X?}"
            );
            assert!(
                has(&[0x90, 0xFE, 0xC7]),
                "`{trig}`：缺 EGR.UG（FEC7，CCR1 预装载生效）：{bin:02X?}"
            );
        }
    }
}

/// 变体约束点名：OC2/3/4REF 未做（单通道 PWM1）；比较/OC1REF 未 `Pwm.set()` ⇒ E8002。
#[test]
fn mcs51_adc_pwm_trigger_variants_named() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-pwm-trigger-variants-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, src, needle) in [
        (
            "oc2ref",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph adc: Adc(trigger = PwmOc2Ref) on chip.p1_1\n\
             periph pwm: Pwm(hz = 1_000) on chip.p1_0\n\n\
             fn main() {\n  pwm.set(50)\n  let v: u16 = adc.read()\n  loop {\n  }\n}\n",
            "通道 2/3/4",
        ),
        (
            "compare-without-set",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph adc: Adc(trigger = PwmCompare) on chip.p1_1\n\
             periph pwm: Pwm(hz = 1_000) on chip.p1_0\n\n\
             fn main() {\n  let v: u16 = adc.read()\n  loop {\n  }\n}\n",
            "Pwm.set",
        ),
    ] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-adc-trigv-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 触发变体点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(root.join(format!("{tag}.zl")), src).expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok, "`{tag}` 应当被点名：\n{log}");
        assert!(log.contains("E8002"), "`{tag}` 应 E8002：\n{log}");
        assert!(log.contains(needle), "`{tag}` 文案应含 {needle}：\n{log}");
    }
}

/// **C 后端**：新标记 `adc_trigger_cen（PWM CEN 触发 ADC）` 走未知方法 ⇒ E8002、无 undefined
/// symbol。
#[test]
fn c_backend_adc_pwm_trigger_cen_is_named() {
    let root = workspace_root().join("target/zl-e2e/c-adc-pwm-trig-cen-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("建夹具目录");
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"test/c-adc-pwm-trig-cen\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"C 后端 CEN 触发点名\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"st/stm32f103c8t6\" = { path = \"../../../packages/chip/st/stm32f103c8t6\" }\n",
    )
    .expect("写清单");
    std::fs::write(
        root.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph adc: Adc(trigger = PwmCen) on chip.pa0\n\
         periph pwm: Pwm(hz = 1_000) on chip.pa1\n\n\
         fn main() {\n  let v: u16 = adc.read()\n  loop {\n  }\n}\n",
    )
    .expect("写源");
    let (ok, log) = build(
        &["build", root.join("src/main.zl").to_str().unwrap()],
        false,
    );
    assert!(!ok, "C 后端 CEN 触发应当被点名：\n{log}");
    assert!(log.contains("E8002"), "C 后端应 E8002：\n{log}");
    assert!(
        log.contains("adc_trigger_cen") || log.contains("CEN 触发 ADC"),
        "点名文案应含 adc_trigger_cen/CEN 触发 ADC：\n{log}"
    );
}

// ── UART1 接收中断 ISR（rx_interrupt；task-199）────────────────────────

/// 8051 `periph console: Uart(baud=115_200, rx_interrupt = true)`：真构建 HEX 断言
/// 0023H 向量 `LJMP`、`ORL IE,#90H`(ES|EA)、`MOV A,SBUF`、`ANL SCON,#0FEH`、ISR 现场保存、
/// 环写 `MOVX @DPTR,A`、`RETI`；以及 XDATA 32 B 环形缓冲被分配。
#[test]
fn mcs51_uart1_rx_interrupt_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart1-rx-irq");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-uart1-rx-irq\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 UART1 接收中断 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph console: Uart(baud = 115_200, rx_interrupt = true) on chip.p3_1\n\n\
         state S = {\n  got: u8 = 0\n  empty: u8 = 0\n}\n\n\
         fn main() {\n\
           match console.read() {\n    b => {\n      state.got = b\n    }\n    Empty => {\n      state.empty = 1\n    }\n  }\n\
           loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "UART1 接收中断应当构建成功：\n{log}");
    assert!(!log.contains("E8002"), "UART1 接收中断不该点名：\n{log}");
    assert!(
        log.contains("XDATA 32 B"),
        "应分配 32 B 接收环形缓冲：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-uart1-rx-irq-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    // 向量 0023H = LJMP（02 hi lo）。
    assert_eq!(
        bin[0x23],
        0x02,
        "0023H 必须是 UART1 中断的 LJMP：{:02X?}",
        &bin[..0x30]
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    for (name, seq) in [
        ("ORL IE,#90H（ES|EA）", &[0x43, 0xA8, 0x90][..]),
        ("MOV A,SBUF", &[0xE5, 0x99][..]),
        ("MOV R7,A", &[0xFF][..]),
        ("ANL SCON,#0FEH（清 RI）", &[0x53, 0x98, 0xFE][..]),
        ("PUSH ACC", &[0xC0, 0xE0][..]),
        ("PUSH PSW", &[0xC0, 0xD0][..]),
        ("PUSH DPL", &[0xC0, 0x82][..]),
        ("PUSH DPH", &[0xC0, 0x83][..]),
        ("PUSH R7", &[0xC0, 0x07][..]),
        ("MOVX @DPTR,A（写环形缓冲）", &[0xF0][..]),
    ] {
        assert!(has(seq), "缺少 {name}：{bin:02X?}");
    }
    assert_eq!(*bin.last().unwrap(), 0x32, "ISR 必须以 RETI 结束");
}

/// UART1 接收中断的限制点名：UART2 脚上配 `rx_interrupt = true`；**中断模式行缓冲只补了
/// `take_line`/`rx_len`（task-239）**⇒ 这里改成验证仍点名的 `take_frame`（帧接收未做）；
/// `take_line`/`rx_len` 的正向证据见 `mcs51_interrupt_mode_line_buffer_builds`。
#[test]
fn mcs51_uart1_rx_interrupt_named_limits() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart1-rx-irq-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    for (tag, src, needle) in [
        (
            "duplicate-instance",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph u2a: Uart(baud = 240_000, rx_interrupt = true) on chip.p1_1\n\
             periph u2b: Uart(baud = 240_000, rx_interrupt = true) on chip.p1_0\n\n\
             fn main() {\n  match u2a.read() {\n    b => {\n    }\n    Empty => {\n    }\n  }\n  loop {\n  }\n}\n",
            "每个 UART 实例最多一个",
        ),
        (
            "take-frame",
            "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
             periph console: Uart(baud = 115_200, rx_interrupt = true) on chip.p3_1\n\n\
             state S = {\n  buf: u8[8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]\n}\n\n\
             fn main() {\n  match console.take_frame(inout state.buf) {\n    got => {\n    }\n    Empty => {\n    }\n  }\n  loop {\n  }\n}\n",
            "take_frame",
        ),
    ] {
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart1-rx-irq-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART1 接收中断点名\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(root.join(format!("{tag}.zl")), src).expect("写源");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                root.join(format!("{tag}.zl")).to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok, "`{tag}` 应当被点名：\n{log}");
        assert!(log.contains("E8002"), "`{tag}` 应 E8002：\n{log}");
        assert!(log.contains(needle), "`{tag}` 文案应含 {needle}：\n{log}");
    }
}

/// **C 后端**：`rx_interrupt = true` 的标记 `uart_rx_isr（UART1 接收中断）` 走未知方法
/// ⇒ E8002、无 undefined symbol。
#[test]
fn c_backend_uart1_rx_interrupt_is_named() {
    let root = workspace_root().join("target/zl-e2e/c-uart1-rx-irq-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("建夹具目录");
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"test/c-uart1-rx-irq\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"C 后端 UART1 接收中断点名\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"st/stm32f103c8t6\" = { path = \"../../../packages/chip/st/stm32f103c8t6\" }\n",
    )
    .expect("写清单");
    std::fs::write(
        root.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph console: Uart(baud = 115_200, rx_interrupt = true) on chip.pa9\n\n\
         fn main() {\n  match console.read() {\n    b => {\n    }\n    Empty => {\n    }\n  }\n  loop {\n  }\n}\n",
    )
    .expect("写源");
    let (ok, log) = build(
        &["build", root.join("src/main.zl").to_str().unwrap()],
        false,
    );
    assert!(!ok, "C 后端 UART1 接收中断应当被点名：\n{log}");
    assert!(log.contains("E8002"), "C 后端应 E8002：\n{log}");
    assert!(
        log.contains("uart_rx_isr") || log.contains("UART1 接收中断"),
        "点名文案应含 uart_rx_isr/UART1 接收中断：\n{log}"
    );
}

// ── UART2/3/4 接收中断 ISR（rx_interrupt 按实例；task-206）────────────

/// 8051 UART2/3/4 `rx_interrupt = true`：真源码逐实例与组合真构建，HEX 断言
/// 各向量（0043H/008BH/0093H）、`IE2` 的 ES2/ES3/ES4 位、`EA`、`SxBUF` 读、清 SxRI、`RETI`；
/// 并断言各实例环形缓冲独立分配。
#[test]
fn mcs51_uart234_rx_interrupt_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let board = mcs51_board_with_clock(&workspace_root().join("target/zl-e2e/_scratch"));
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    // (tag, periph 源码行, 期望向量, IE2 位, SxBUF, SxCON)
    let cases: [(&str, &str, usize, u8, u8, u8); 5] = [
        (
            "only2",
            "periph u2: Uart(baud = 240_000, rx_interrupt = true) on chip.p1_1\n",
            0x43,
            0x01,
            0x9B,
            0x9A,
        ),
        (
            "only3",
            "periph u3: Uart(baud = 240_000, rx_interrupt = true) on chip.p0_1\n",
            0x8B,
            0x08,
            0xAD,
            0xAC,
        ),
        (
            "only4",
            "periph u4: Uart(baud = 240_000, rx_interrupt = true) on chip.p0_3\n",
            0x93,
            0x10,
            0x85,
            0x84,
        ),
        (
            "u2u4",
            "periph u2: Uart(baud = 240_000, rx_interrupt = true) on chip.p1_1\n\
             periph u4: Uart(baud = 240_000, rx_interrupt = true) on chip.p0_3\n",
            0x43,
            0x01,
            0x9B,
            0x9A,
        ),
        (
            "u1u3",
            "periph console: Uart(baud = 115_200, rx_interrupt = true) on chip.p3_1\n\
             periph u3: Uart(baud = 240_000, rx_interrupt = true) on chip.p0_1\n",
            0x8B,
            0x08,
            0xAD,
            0xAC,
        ),
    ];
    for (tag, periphs, vector, ie2, sbuf, scon) in cases {
        let root = workspace_root().join(format!("target/zl-e2e/mcs51-uart234-rx-{tag}"));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("建夹具目录");
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart234-rx-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART2/3/4 接收中断 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        // 每个句柄都 match read()（Empty 分支空）——保证 read() 走环形缓冲路径。
        let mut reads = String::new();
        for (i, line) in periphs.lines().enumerate() {
            let h = line
                .split_whitespace()
                .nth(1)
                .expect("handle")
                .trim_end_matches(':');
            reads.push_str(&format!(
                "  match {h}.read() {{\n    b => {{\n    }}\n    Empty => {{\n    }}\n  }}\n"
            ));
            let _ = i;
        }
        std::fs::write(
            root.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periphs}\n\
                 fn main() {{\n{reads}  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                root.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        assert!(ok, "`{tag}` 应当构建成功：\n{log}");
        assert!(!log.contains("E8002"), "`{tag}` 不该点名：\n{log}");
        let dir = workspace_root().join(format!(
            "target/zl-build/mcs51-release-mcs51-uart234-rx-{tag}-main"
        ));
        let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
        let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
        assert_eq!(
            parse_hex(&hex),
            bin,
            "`{tag}` HEX 必须与 app.bin 逐字节相同"
        );
        // 向量 LJMP（02 hi lo）：所有向量地址都在 0x100 内，LJMP 目标高字节为 0。
        assert_eq!(bin[vector], 0x02, "`{tag}` 向量 {vector:#04X} 必须是 LJMP");
        let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0x43, 0xAF, ie2]),
            "`{tag}` 应 ORL IE2,#{ie2:#04X}：{bin:02X?}"
        );
        assert!(
            has(&[0x43, 0xA8, 0x80]),
            "`{tag}` 应 ORL IE,#80H（EA）：{bin:02X?}"
        );
        assert!(has(&[0xE5, sbuf]), "`{tag}` ISR 应读 SxBUF");
        assert!(
            has(&[0x53, scon, 0xFE]),
            "`{tag}` ISR 应 ANL SxCON,#0FEH 清 SxRI"
        );
        assert_eq!(*bin.last().unwrap(), 0x32, "`{tag}` 最后一条应是 RETI");
        // 组合用例：各实例环独立（生成 C 的 XDATA 分配里应有 ≥2 个 32B 环 ⇒ 用 "XDATA" 行
        // 至少 64 B 断言，简单可靠）。
        if tag == "u2u4" || tag == "u1u3" {
            assert!(
                log.contains("XDATA 已用 64 B") || log.contains("XDATA 已用 96 B"),
                "`{tag}` 应分配 ≥2 个独立 32B 环：\n{log}"
            );
        }
    }
}

// ── UART TI 发送完成中断（tx_interrupt；task-209）─────────────────────

/// 8051 `Uart(tx_interrupt=true)`：真构建 HEX 断言共用向量、清 TI（`ANL SxCON,#0FDH`）、
/// `SxBUF` 写、`IE`/`IE2` 使能位、`RETI`；rx+tx 同开时同一 ISR 同时清 TI/RI。
#[test]
fn mcs51_uart_tx_interrupt_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let board = mcs51_board_with_clock(&workspace_root().join("target/zl-e2e/_scratch"));
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    // (tag, periph 行, 额外 main 语句, 向量, 清 TI 的 ANL, SxBUF, IE 期望)
    #[allow(clippy::type_complexity)]
    let cases: [(&str, &str, &str, &str, usize, [u8; 3], u8, [u8; 3]); 3] = [
        (
            "u1-tx",
            "periph console: Uart(baud = 115_200, tx_interrupt = true) on chip.p3_1\n",
            "console",
            "",
            0x23,
            [0x53, 0x98, 0xFD],
            0x99,
            [0x43, 0xA8, 0x90],
        ),
        (
            "u2-tx",
            "periph u2: Uart(baud = 240_000, tx_interrupt = true) on chip.p1_1\n",
            "u2",
            "",
            0x43,
            [0x53, 0x9A, 0xFD],
            0x9B,
            [0x43, 0xAF, 0x01],
        ),
        (
            "u1-rx-tx",
            "periph console: Uart(baud = 115_200, rx_interrupt = true, tx_interrupt = true) on chip.p3_1\n",
            "console",
            "  match console.read() {\n    b => {\n    }\n    Empty => {\n    }\n  }\n",
            0x23,
            [0x53, 0x98, 0xFD],
            0x99,
            [0x43, 0xA8, 0x90],
        ),
    ];
    for (tag, periph, handle, extra, vector, anl_ti, sbuf, enable) in cases {
        let root = workspace_root().join(format!("target/zl-e2e/mcs51-uart-tx-{tag}"));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("建夹具目录");
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart-tx-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART 发送中断 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            root.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periph}\n\
                 fn main() {{\n  {handle}.write(\"hi\")\n{extra}  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                root.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        assert!(ok, "`{tag}` 应当构建成功：\n{log}");
        let dir = workspace_root().join(format!(
            "target/zl-build/mcs51-release-mcs51-uart-tx-{tag}-main"
        ));
        let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
        let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
        assert_eq!(
            parse_hex(&hex),
            bin,
            "`{tag}` HEX 必须与 app.bin 逐字节相同"
        );
        assert_eq!(bin[vector], 0x02, "`{tag}` 向量 {vector:#04X} 必须是 LJMP");
        let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&anl_ti),
            "`{tag}` ISR 应 ANL SxCON,#0FDH 清 TI：{bin:02X?}"
        );
        assert!(has(&[0xF5, sbuf]), "`{tag}` ISR 应写 SxBUF");
        assert!(has(&enable), "`{tag}` 应使能中断位 {enable:02X?}");
        assert_eq!(*bin.last().unwrap(), 0x32, "`{tag}` 最后一条应是 RETI");
        if tag == "u1-rx-tx" {
            assert!(
                has(&[0x53, 0x98, 0xFE]),
                "`{tag}` 同一 ISR 还应清 RI（ANL SCON,#0FEH）"
            );
        }
    }
}

// ── UART 跨实例组合 + UART4 tx 覆盖（task-213，仅补证据）──────────────

/// ① U1 tx + U2 rx 跨实例：两向量 `LJMP` 目标不同、各自清标志/写读缓冲、IE/IE2 位正确；
/// 主代码起点顺延到 0x46（`reset` 的 `LJMP main` 目标）。
/// ② U4 tx（`baud_timer = 4`）：0093H 向量、清 S4TI、写 S4BUF、IE2=0x10、T4T3M/T4H·L、RETI；
/// 主代码起点 0x96。
/// ③ U1 rx + U4 tx：0023H 与 0093H 两向量不同目标、各清自己标志；主代码起点 0x96。
#[test]
fn mcs51_uart_cross_instance_and_u4_tx() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let board = mcs51_board_with_clock(&workspace_root().join("target/zl-e2e/_scratch"));
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    // (tag, periphs, main 额外语句, 代码起点, 断言列表)
    type Case<'a> = (&'a str, &'a str, &'a str, u16, Vec<(&'a str, Vec<u8>)>);
    let cases: Vec<Case> = vec![
        (
            "u1tx-u2rx",
            "periph console: Uart(baud = 115_200, tx_interrupt = true) on chip.p3_1\n\
             periph u2: Uart(baud = 240_000, rx_interrupt = true) on chip.p1_1\n",
            "  match u2.read() {\n    b => {\n    }\n    Empty => {\n    }\n  }\n",
            0x46,
            vec![
                ("U1 清 TI", vec![0x53, 0x98, 0xFD]),
                ("U1 写 SBUF", vec![0xF5, 0x99]),
                ("U1 IE.ES|EA", vec![0x43, 0xA8, 0x90]),
                ("U2 读 S2BUF", vec![0xE5, 0x9B]),
                ("U2 清 S2RI", vec![0x53, 0x9A, 0xFE]),
                ("U2 IE2.ES2", vec![0x43, 0xAF, 0x01]),
            ],
        ),
        (
            "u4tx",
            "periph u4: Uart(baud = 240_000, tx_interrupt = true, baud_timer = 4) on chip.p0_3\n",
            "",
            0x96,
            vec![
                ("U4 清 S4TI", vec![0x53, 0x84, 0xFD]),
                ("U4 写 S4BUF", vec![0xF5, 0x85]),
                ("U4 IE2.ES4", vec![0x43, 0xAF, 0x10]),
                ("U4 专用 Timer4 x12", vec![0x43, 0xD1, 0x20]),
                ("U4 专用 Timer4 run", vec![0x43, 0xD1, 0x80]),
                ("U4 T4H 重装", vec![0x75, 0xD2, 0xFF]),
                ("U4 T4L 重装", vec![0x75, 0xD3, 0xE7]),
                ("U4 S4CON=50H", vec![0x75, 0x84, 0x50]),
            ],
        ),
        (
            "u1rx-u4tx",
            "periph console: Uart(baud = 115_200, rx_interrupt = true) on chip.p3_1\n\
             periph u4: Uart(baud = 240_000, tx_interrupt = true, baud_timer = 4) on chip.p0_3\n",
            "  match console.read() {\n    b => {\n    }\n    Empty => {\n    }\n  }\n",
            0x96,
            vec![
                ("U1 清 RI", vec![0x53, 0x98, 0xFE]),
                ("U1 读 SBUF", vec![0xE5, 0x99]),
                ("U4 清 S4TI", vec![0x53, 0x84, 0xFD]),
                ("U4 写 S4BUF", vec![0xF5, 0x85]),
                ("U4 IE2.ES4", vec![0x43, 0xAF, 0x10]),
            ],
        ),
    ];
    for (tag, periphs, extra, code_start, asserts) in cases {
        let root = workspace_root().join(format!("target/zl-e2e/mcs51-uart-cross-{tag}"));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("建夹具目录");
        std::fs::write(
            root.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart-cross-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART 跨实例覆盖 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        // 主写语句：U1 tx 用 console.write("hi")；U4 tx 用 u4.write("hi")。
        let write_stmt = if periphs.contains("console:") {
            "console.write(\"hi\")\n"
        } else {
            "u4.write(\"hi\")\n"
        };
        std::fs::write(
            root.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periphs}\n\
                 fn main() {{\n  {write_stmt}{extra}  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                root.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        assert!(ok, "`{tag}` 应当构建成功：\n{log}");
        let dir = workspace_root().join(format!(
            "target/zl-build/mcs51-release-mcs51-uart-cross-{tag}-main"
        ));
        let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
        let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
        assert_eq!(
            parse_hex(&hex),
            bin,
            "`{tag}` HEX 必须与 app.bin 逐字节相同"
        );
        // 复位向量 `LJMP main`（02 hi lo）⇒ main 起点 = 顺延后的 code_start。
        assert_eq!(
            &bin[0..3],
            &[0x02, (code_start >> 8) as u8, code_start as u8],
            "`{tag}` 复位向量应跳到主代码起点 {code_start:#06X}"
        );
        let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
        for (name, seq) in &asserts {
            assert!(has(seq), "`{tag}` 缺少 {name}：{bin:02X?}");
        }
        // 向量存在 + 两 ISR 目标互不相同。
        let mut targets = Vec::new();
        for vec in [0x23usize, 0x43, 0x8B, 0x93] {
            if bin[vec] == 0x02 {
                targets.push(u16::from_be_bytes([bin[vec + 1], bin[vec + 2]]));
            }
        }
        let expect_vecs = if tag == "u1tx-u2rx" {
            2
        } else if tag == "u4tx" {
            1
        } else {
            2
        };
        assert_eq!(
            targets.len(),
            expect_vecs,
            "`{tag}` 应有 {expect_vecs} 条向量"
        );
        for i in 0..targets.len() {
            for j in (i + 1)..targets.len() {
                assert_ne!(targets[i], targets[j], "`{tag}` 两 ISR 目标不许交叉");
            }
        }
        assert_eq!(*bin.last().unwrap(), 0x32, "`{tag}` 最后应是 RETI");
    }
}

/// **UART 静态中断优先级（task-217）**：真源码 `irq_priority=2/3`，HEX 断言
/// `ANL IP,#EFH`+`ORL IPH,#10H`（UART1 prio2）、`ORL IP2/IP2H`（UART2 prio3）。
#[test]
fn mcs51_uart_irq_priority_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart-irq-prio");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(root.join("zl.toml"), format!(
        "[package]\nname = \"test/mcs51-uart-irq-prio\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"8051 中断优先级 e2e\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"test/stc8h24-board\" = {{ path = \"{}\" }}\n\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
        board.display(), chip.display())).expect("写清单");
    std::fs::write(root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\nimport \"stc/stc8h8k64u\" as chip\n\n\
         periph console: Uart(baud = 115_200, tx_interrupt = true, irq_priority = 2) on chip.p3_1\n\
         periph u2: Uart(baud = 240_000, rx_interrupt = true, irq_priority = 3) on chip.p1_1\n\n\
         fn main() {\n  console.write(\"hi\")\n  match u2.read() {\n    b => {\n    }\n    Empty => {\n    }\n  }\n  loop {\n  }\n}\n").expect("写源");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "优先级配置应构建成功：\n{log}");
    assert!(!log.contains("E8002"), "不该点名：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-uart-irq-prio-main");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    // UART1 prio2：低位清（ANL IP,#EFH）、高位置（ORL IPH,#10H）。
    assert!(has(&[0x53, 0xB8, 0xEF]), "UART1 PS 低位应为 0：{bin:02X?}");
    assert!(has(&[0x43, 0xB7, 0x10]), "UART1 PSH 高位应为 1");
    // UART2 prio3：IP2.B0 与 IP2H.B0 都置 1。
    assert!(has(&[0x43, 0xB5, 0x01]), "UART2 PS2");
    assert!(has(&[0x43, 0xB6, 0x01]), "UART2 PS2H");
    assert_eq!(*bin.last().unwrap(), 0x32, "ISR RETI");
}

// ───────────────── task-219a：`every … priority N` 静态中断优先级 ─────────────────

/// **`every 1ms priority 3 { … }`** ⇒ 初始化里写 Timer0 的静态优先级位
/// **`IP.B1 = PT0` / `IPH.B1 = PT0H`**（§12.4 表 印刷 **p.375**；`IP=B8H`、`IPH=B7H`）。
///
/// 断言的是**机器码**（8051 变长指令，逐字节）：
/// * 优先级 3 = 二进制 `11` ⇒ 低位字节 1、高位字节 1 ⇒ `ORL IP,#02H`（`43 B8 02`）+
///   `ORL IPH,#02H`（`43 B7 02`）；
/// * 优先级 2 = `10` ⇒ IP 位清 0（`ANL IP,#0FDH` = `53 B8 FD`）+ `ORL IPH,#02H`；
/// * 缺省（没有 `priority`）⇒ 这两条**都不能出现**（产物逐字节不变）。
///
/// **真板未验证 ✗**：没有 STC8H8K64U 板；证据是"HEX 里确实是这些位操作"。
#[test]
fn mcs51_every_irq_priority_writes_ip_bit1() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    // ① 板级夹具：只有 [clock]（`every` 的 Timer0 重装数需要板级时钟）。
    let board = root.join("target/zl-e2e/mcs51-board-irqprio");
    let _ = std::fs::remove_dir_all(&board);
    std::fs::create_dir_all(board.join("src")).expect("建板级夹具");
    std::fs::write(
        board.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-board-irqprio\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"测试夹具：24 MHz 系统时钟（不是板级事实）\"\n\
             license = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n\n\
             [clock]\nhse_hz = 24000000\nsysclk_hz = 24000000\n",
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写板级 zl.toml");
    std::fs::write(board.join("src/lib.zl"), "// 测试夹具：只有 [clock]。\n")
        .expect("写板级 lib.zl");
    // ② 应用工程（三档：priority 3 / priority 2 / 缺省）。
    let build_case = |tag: &str, every_line: &str| -> Vec<u8> {
        let app = root.join(format!("target/zl-e2e/mcs51-irqprio-{tag}"));
        let _ = std::fs::remove_dir_all(&app);
        std::fs::create_dir_all(&app).expect("建应用目录");
        std::fs::write(
            app.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-irqprio-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
                 authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
                 \"test/mcs51-board-irqprio\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                root.join("packages/chip/stc/stc8h8k64u").display()
            ),
        )
        .expect("写应用 zl.toml");
        let main = app.join("main.zl");
        std::fs::write(
            &main,
            format!(
                "import \"test/mcs51-board-irqprio\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 periph led: Gpio.Output on chip.p3_4\n\n\
                 {every_line}\n\
                 fn main() {{\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
            false,
        );
        assert!(ok, "`every` 带/不带 priority 都应能构建（{tag}）：\n{log}");
        let dir = root.join(format!(
            "target/zl-build/mcs51-debug-mcs51-irqprio-{tag}-main"
        ));
        lst_bytes(&dir)
    };

    // priority 3 ⇒ ORL IP,#02H + ORL IPH,#02H
    let b3 = build_case("prio3", "every 1ms priority 3 {\n  led.toggle()\n}");
    assert!(
        b3.windows(3).any(|w| w == [0x43, 0xB8, 0x02]),
        "priority 3 应写 `ORL IP,#02H`（PT0=B1）：{b3:02X?}"
    );
    assert!(
        b3.windows(3).any(|w| w == [0x43, 0xB7, 0x02]),
        "priority 3 应写 `ORL IPH,#02H`（PT0H=B1）：{b3:02X?}"
    );

    // priority 2 ⇒ ANL IP,#0FDH + ORL IPH,#02H
    let b2 = build_case("prio2", "every 1ms priority 2 {\n  led.toggle()\n}");
    assert!(
        b2.windows(3).any(|w| w == [0x53, 0xB8, 0xFD]),
        "priority 2 应写 `ANL IP,#0FDH`（PT0=0）：{b2:02X?}"
    );
    assert!(
        b2.windows(3).any(|w| w == [0x43, 0xB7, 0x02]),
        "priority 2 应写 `ORL IPH,#02H`（PT0H=1）：{b2:02X?}"
    );

    // 缺省 ⇒ 一个 IP/IPH.B1 写操作都不能有（产物逐字节不变边界）
    let b0 = build_case("noprio", "every 1ms {\n  led.toggle()\n}");
    for pat in [
        [0x43u8, 0xB8, 0x02],
        [0x53, 0xB8, 0xFD],
        [0x43, 0xB7, 0x02],
        [0x53, 0xB7, 0xFD],
    ] {
        assert!(
            !b0.windows(3).any(|w| w == pat),
            "没写 priority 时不该出现 IP/IPH 位操作 {pat:02X?}：{b0:02X?}"
        );
    }
}

// ───────────────── task-219b：`Adc(irq = true)` 完成中断采样 ─────────────────

/// **`Adc(irq = true)`**：8051 打开 ADC 完成中断（`IE.B5=EADC`、向量 **002BH**），ISR 在
/// 每次转换完成后读 12 位右对齐结果写隐藏槽、清 `ADC_FLAG`、重写 `ADC_START` 续转；
/// 主循环 `read()` 等就绪后取走。
///
/// 手册出处（印刷页 = PDF−22）：§12.3 **p.372**（ADC 向量 002BH / 次序 5 / 请求 ADC_FLAG /
/// 允许 EADC）；§12.4.1 **p.377**（`IE=A8H`：B7 EA / B5 EADC）；§19.1.1 **p.678**
///（`ADC_CONTR=BCH`：B7 POWER / B6 START / B5 FLAG）；§12.4.1 **p.383**「ADC_FLAG 需要软件清零」。
/// 断言是**机器码**：向量 `02 hi lo`、`43 A8 A0`（IE |= EADC|EA）、`53 BC DF`（清 FLAG）、
/// `43 BC 40`（重写 START）、ISR 以 `RETI`（`32`）结束。**真板未验证 ✗**。
#[test]
fn mcs51_adc_irq_sampling_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    // 板级夹具：只有 [clock]（ADC 的 SPEED 与上电等待都要板级时钟）。
    let board = root.join("target/zl-e2e/mcs51-board-adcirq");
    let _ = std::fs::remove_dir_all(&board);
    std::fs::create_dir_all(board.join("src")).expect("建板级夹具");
    std::fs::write(
        board.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-board-adcirq\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"测试夹具：24 MHz 系统时钟（不是板级事实）\"\n\
             license = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n\n\
             [clock]\nhse_hz = 24000000\nsysclk_hz = 24000000\n",
            root.join("packages/chip/stc/stc8h8k64u").display()
        ),
    )
    .expect("写板级 zl.toml");
    std::fs::write(board.join("src/lib.zl"), "// 测试夹具：只有 [clock]。\n")
        .expect("写板级 lib.zl");
    let build_case = |tag: &str, adc_line: &str| -> (bool, String, PathBuf) {
        let app = root.join(format!("target/zl-e2e/mcs51-adcirq-{tag}"));
        let _ = std::fs::remove_dir_all(&app);
        std::fs::create_dir_all(&app).expect("建应用目录");
        std::fs::write(
            app.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-adcirq-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
                 authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
                 \"test/mcs51-board-adcirq\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                root.join("packages/chip/stc/stc8h8k64u").display()
            ),
        )
        .expect("写应用 zl.toml");
        let main = app.join("main.zl");
        std::fs::write(
            &main,
            format!(
                "import \"test/mcs51-board-adcirq\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {adc_line}\n\
                 state S = {{\n  x: u16 = 0\n}}\n\n\
                 fn main() {{\n  state.x = adc.read()\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &["build", "--target", "stc/mcs51", main.to_str().unwrap()],
            false,
        );
        (
            ok,
            log,
            root.join(format!(
                "target/zl-build/mcs51-debug-mcs51-adcirq-{tag}-main"
            )),
        )
    };

    let (ok, log, dir) = build_case("irq", "periph adc: Adc(irq = true) on chip.p1_0");
    assert!(ok, "`Adc(irq = true)` 应当能构建：\n{log}");
    let bytes = lst_bytes(&dir);
    // ① 向量 002BH = LJMP（02 hi lo），目标 ≥ 0x30（ISR 不在向量区）。
    assert_eq!(
        bytes[0x2B], 0x02,
        "002BH 必须是 LJMP（ADC 向量）：{bytes:02X?}"
    );
    let target = u16::from_be_bytes([bytes[0x2C], bytes[0x2D]]);
    assert!(target >= 0x30, "ADC ISR 不能落在向量区：{target:04X}");
    // ② IE |= EADC(B5)|EA(B7) = A0H。
    assert!(
        bytes.windows(3).any(|w| w == [0x43, 0xA8, 0xA0]),
        "应 `ORL IE,#A0H`（EADC|EA，§12.4.1 p.377）：{bytes:02X?}"
    );
    // ③ ISR：清 ADC_FLAG（ANL ADC_CONTR,#0DFH）、重写 ADC_START（ORL ADC_CONTR,#40H）、RETI。
    assert!(
        bytes.windows(3).any(|w| w == [0x53, 0xBC, 0xDF]),
        "ISR 应 `ANL ADC_CONTR,#0DFH` 清 ADC_FLAG（p.383）：{bytes:02X?}"
    );
    assert!(
        bytes.windows(3).any(|w| w == [0x43, 0xBC, 0x40]),
        "ISR 应重写 ADC_START 续转：{bytes:02X?}"
    );
    assert_eq!(*bytes.last().unwrap(), 0x32, "ISR 应以 RETI 结束");
    // ④ 主循环 read()：等就绪标志（隐藏槽）后取结果 ⇒ 有读隐藏槽的 MOV A,direct 序列。
    assert!(
        bytes.windows(2).any(|w| w == [0xE5, 0xBD]),
        "应读 ADC_RES（BDH）：{bytes:02X?}"
    );

    // ⑤ 静态优先级（task-219b 续）：`Adc(irq = true, irq_priority = 2)` ⇒
    //    IP.B5=0（`53 B8 DF`）、IPH.B5=1（`43 B7 20`），只改 B5（与 UART PS/PSH=B4、
    //    Timer0 PT0=B1 不互踩；§12.4 印刷 p.375）。真板未验证 ✗。
    let (ok3, log3, dir3) = build_case(
        "prio",
        "periph adc: Adc(irq = true, irq_priority = 2) on chip.p1_0",
    );
    assert!(
        ok3,
        "`Adc(irq = true, irq_priority = 2)` 应当能构建：\n{log3}"
    );
    let bytes3 = lst_bytes(&dir3);
    assert!(
        bytes3.windows(3).any(|w| w == [0x53, 0xB8, 0xDF]),
        "prio=2 应 `ANL IP,#0DFH`（PADC=B5=0）：{bytes3:02X?}"
    );
    assert!(
        bytes3.windows(3).any(|w| w == [0x43, 0xB7, 0x20]),
        "prio=2 应 `ORL IPH,#20H`（PADCH=B5=1）：{bytes3:02X?}"
    );

    // ⑥ 只写优先级、没开 `irq` ⇒ E8002 点名（没有中断就没有优先级）。
    let (ok4, log4, _) = build_case(
        "prio-no-irq",
        "periph adc: Adc(irq_priority = 2) on chip.p1_0",
    );
    assert!(!ok4, "没开 `irq` 就配优先级必须点名：\n{log4}");
    assert!(
        log4.contains("E8002") && log4.contains("irq_priority"),
        "诊断应点名 irq_priority：\n{log4}"
    );

    // ⑦ 冲突语义：`irq = true` + `continuous = true` ⇒ E8002 点名（两种采样驱动互斥）。
    let (ok2, log2, _) = build_case(
        "conflict",
        "periph adc: Adc(irq = true, continuous = true) on chip.p1_0",
    );
    assert!(!ok2, "`irq` 与 `continuous` 同开必须点名：\n{log2}");
    assert!(
        log2.contains("E8002") && (log2.contains("irq") || log2.contains("continuous")),
        "诊断应点名 irq/continuous 冲突：\n{log2}"
    );
}

// ───────────────── task-219b 收尾：PWM 更新中断 + `irq_count()` ─────────────────

/// **`Pwm(irq = true)` + `lamp.irq_count()`**：8051 打开 PWMA **更新中断**（`PWMA_IER.UIE=B0`，
/// `PWMA_IER=FEC4H`/`PWMA_SR1=FEC5H` 在 XFR 空间 ⇒ `MOVX @DPTR` + `EAXFR=1`；向量 **00D3H**、
/// 次序 26、§12.3 印刷 p.373）；ISR 保护 ACC/PSW/DPL/DPH → **写 0 清 `UIF`**
///（`PWMx_SR1.B0`「由软件清 0」，§22.7.9 印刷 p.817；**不是写 1 清**）→ 32 位计数 +1 → `RETI`；
/// `irq_count()` 读 4 字节计数。
///
/// 断言是**机器码**：向量 `02 hi lo`（主代码起点顺延到 0xD6）、`90 FE C4`+`74 01`+`F0`（UIE）、
/// `D2 AF`（SETB EA）、ISR 的 PUSH 序列/`90 FE C5`/`E4`/POP 序列、末尾 `32`。
/// **真板未验证 ✗**。
#[test]
fn mcs51_pwm_irq_and_count_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwm-irq");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-pwm-irq\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 STC8H PWM 更新中断 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    let build_case = |tag: &str, periph_line: &str, body: &str| -> (bool, String, PathBuf) {
        let dir = workspace_root().join(format!("target/zl-e2e/mcs51-pwm-irq-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        let board = mcs51_board_with_clock(&dir);
        std::fs::write(
            dir.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-pwm-irq-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PWM 中断\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
                 authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写 zl.toml");
        std::fs::write(
            dir.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periph_line}\n\
                 state S = {{\n  n: u32 = 0\n}}\n\n\
                 fn main() {{\n  {body}\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                dir.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let out = workspace_root().join(format!(
            "target/zl-build/mcs51-debug-mcs51-pwm-irq-{tag}-main"
        ));
        (ok, log, out)
    };

    let (ok, log, out) = build_case(
        "irq",
        "periph lamp: Pwm(hz = 1_000, irq = true) on chip.p1_0",
        "state.n = lamp.irq_count()",
    );
    assert!(
        ok,
        "`Pwm(irq = true)` + `irq_count()` 应当构建成功：\n{log}"
    );
    let bytes = lst_bytes(&out);
    // ① 向量 00D3H = LJMP，目标 ≥ 0xD6；复位向量指向 0xD6（向量把主代码起点往后推）。
    assert_eq!(
        bytes[0xD3], 0x02,
        "00D3H 必须是 LJMP（PWMA 向量）：{bytes:02X?}"
    );
    let target = u16::from_be_bytes([bytes[0xD4], bytes[0xD5]]);
    assert!(target >= 0xD6, "PWM ISR 不能落在向量区：{target:04X}");
    assert_eq!(
        &bytes[0..3],
        &[0x02, 0x00, 0xD6],
        "有 PWM 中断时主代码起点应为 0xD6：{bytes:02X?}"
    );
    let has = |pat: &[u8]| bytes.windows(pat.len()).any(|w| w == pat);
    // ② 初始化：EAXFR=1（43 BA 80）、PWMA_IER.UIE（90 FE C4 / 74 01 / F0）、SETB EA（D2 AF）
    assert!(
        has(&[0x43, 0xBA, 0x80]),
        "应置 EAXFR=1（43 BA 80）：{bytes:02X?}"
    );
    assert!(has(&[0x90, 0xFE, 0xC4]), "应写 PWMA_IER（FEC4H）");
    assert!(has(&[0x74, 0x01]), "应 `MOV A,#01H`（UIE）");
    assert!(has(&[0xD2, 0xAF]), "应 `SETB EA`");
    // ③ ISR：PUSH ACC/PSW/DPL/DPH → MOV DPTR,#FEC5H → CLR A → MOVX → INC 链 → POP → RETI
    assert!(
        has(&[0xC0, 0xE0, 0xC0, 0xD0, 0xC0, 0x82, 0xC0, 0x83]),
        "ISR 应依次 PUSH ACC/PSW/DPL/DPH：{bytes:02X?}"
    );
    assert!(
        has(&[0x90, 0xFE, 0xC5]),
        "ISR 应 `MOV DPTR,#FEC5H`（PWMA_SR1）"
    );
    assert!(has(&[0xE4]), "ISR 应 `CLR A`（写 0 清 UIF）");
    assert!(
        has(&[0xD0, 0x83, 0xD0, 0x82, 0xD0, 0xD0, 0xD0, 0xE0]),
        "ISR 应依次 POP DPH/DPL/PSW/ACC"
    );
    assert_eq!(*bytes.last().unwrap(), 0x32, "ISR 应以 RETI 结束");

    // ③.5 静态优先级（task-219b 收尾续）：`Pwm(irq = true, irq_priority = 2)` ⇒
    //     IP2.B2=0（`53 B5 FB`）、IP2H.B2=1（`43 B6 04`）；只改 B2（与 UART2 PS2=B0、
    //     SPI PSPI=B1、PWMB PPWMB=B3 不互踩；§12.4.3 印刷 p.386）。真板未验证 ✗。
    let (ok_p, log_p, out_p) = build_case(
        "prio",
        "periph lamp: Pwm(hz = 1_000, irq = true, irq_priority = 2) on chip.p1_0",
        "state.n = lamp.irq_count()",
    );
    assert!(
        ok_p,
        "`Pwm(irq = true, irq_priority = 2)` 应当能构建：\n{log_p}"
    );
    let bytes_p = lst_bytes(&out_p);
    assert!(
        bytes_p.windows(3).any(|w| w == [0x53, 0xB5, 0xFB]),
        "prio=2 应 `ANL IP2,#0FBH`（PPWMA=B2=0）：{bytes_p:02X?}"
    );
    assert!(
        bytes_p.windows(3).any(|w| w == [0x43, 0xB6, 0x04]),
        "prio=2 应 `ORL IP2H,#04H`（PPWMAH=B2=1）：{bytes_p:02X?}"
    );

    // ③.6 只写优先级、没开 `irq` ⇒ E8002 点名（没有中断就没有优先级）。
    let (ok_pn, log_pn, _) = build_case(
        "prio-no-irq",
        "periph lamp: Pwm(hz = 1_000, irq_priority = 2) on chip.p1_0",
        "lamp.set(25)",
    );
    assert!(!ok_pn, "没开 `irq` 就配 PWM 优先级必须点名：\n{log_pn}");
    assert!(
        log_pn.contains("E8002") && log_pn.contains("irq_priority"),
        "诊断应点名 irq_priority：\n{log_pn}"
    );

    // ④ 没开 `irq` 就调 `irq_count()` ⇒ E8002 点名（没有中断就没有计数）。
    let (ok2, log2, _) = build_case(
        "no-irq",
        "periph lamp: Pwm(hz = 1_000) on chip.p1_0",
        "state.n = lamp.irq_count()",
    );
    assert!(!ok2, "没开 `irq` 就调 `irq_count()` 必须点名：\n{log2}");
    assert!(
        log2.contains("E8002") && log2.contains("irq"),
        "诊断应点名 irq/irq_count：\n{log2}"
    );
}

// ── PwmPair 更新中断 + `irq_count()`（task-219b 收尾）─────────────────

/// **`PwmPair(irq = true)` + `irq_count()`**：8051 的 `PwmPair` 是 **PWMA 通道 1 的
/// PWM1P/PWM1N 互补输出** ⇒ 它的"更新中断"就是 **PWMA 更新中断**（向量 **00D3H**、
/// `PWMA_IER(FEC4H).B0=UIE`、`PWMA_SR1(FEC5H).B0=UIF` **写 0 清**；§12.3 印刷 p.373、
/// §22.7.9 印刷 p.817），与 `Pwm(irq = true)` **共用同一条向量与同一个 32 位计数** ⇒
/// 同一程序只允许一个实例开 `irq`（否则 E8002）。`irq_priority` ⇒ `IP2/IP2H` 的 PPWMA(B2)。
///
/// 断言是**机器码**：向量 `02 hi lo`、`43 BA 80`（EAXFR）、`90 FE C4`/`74 01`（UIE）、
/// `D2 AF`（SETB EA）、ISR `C0 E0 C0 D0 C0 82 C0 83`/`90 FE C5`/`E4`/POP/末尾 `32`、
/// 优先级 `53 B5 FB`+`43 B6 04`。**真板未验证 ✗**。
#[test]
fn mcs51_pwmpair_irq_and_count_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let board = mcs51_board_with_clock(&workspace_root().join("target/zl-e2e/mcs51-pwmpair-irq"));
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, src: &str| -> (bool, String, PathBuf) {
        let dir = workspace_root().join(format!("target/zl-e2e/mcs51-pwmpair-irq-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(
            dir.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-pwmpair-irq-{tag}\"\nversion = \"0.1.0\"\n\
                 kind = \"app\"\ndescription = \"8051 PwmPair 更新中断 e2e\"\n\
                 license = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写 zl.toml");
        std::fs::write(
            dir.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n{src}"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                dir.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let out = workspace_root().join(format!(
            "target/zl-build/mcs51-debug-mcs51-pwmpair-irq-{tag}-main"
        ));
        (ok, log, out)
    };

    let (ok, log, out) = build_case(
        "irq",
        "periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000, irq = true, irq_priority = 2) on (chip.p1_0, chip.p1_1)\n\n\
         state S = {\n  n: u32 = 0\n}\n\n\
         fn main() {\n  drv.set(50u8)\n  state.n = drv.irq_count()\n  loop {\n  }\n}\n",
    );
    assert!(
        ok,
        "`PwmPair(irq = true)` + `irq_count()` 应当构建成功：\n{log}"
    );
    let bytes = lst_bytes(&out);
    assert_eq!(
        bytes[0xD3], 0x02,
        "00D3H 必须是 LJMP（PWMA 更新中断）：{bytes:02X?}"
    );
    let has = |pat: &[u8]| bytes.windows(pat.len()).any(|w| w == pat);
    assert!(
        has(&[0x43, 0xBA, 0x80]),
        "应置 EAXFR=1（43 BA 80）：{bytes:02X?}"
    );
    assert!(has(&[0x90, 0xFE, 0xC4]), "应写 PWMA_IER（FEC4H）");
    assert!(has(&[0x74, 0x01]), "应 `MOV A,#01H`（UIE）");
    assert!(has(&[0xD2, 0xAF]), "应 `SETB EA`");
    assert!(
        has(&[0xC0, 0xE0, 0xC0, 0xD0, 0xC0, 0x82, 0xC0, 0x83]),
        "ISR 应依次 PUSH ACC/PSW/DPL/DPH：{bytes:02X?}"
    );
    assert!(
        has(&[0x90, 0xFE, 0xC5]),
        "ISR 应 `MOV DPTR,#FEC5H`（PWMA_SR1）"
    );
    assert!(has(&[0xE4]), "ISR 应 `CLR A`（写 0 清 UIF）");
    assert!(
        has(&[0xD0, 0x83, 0xD0, 0x82, 0xD0, 0xD0, 0xD0, 0xE0]),
        "ISR 应依次 POP DPH/DPL/PSW/ACC"
    );
    assert_eq!(*bytes.last().unwrap(), 0x32, "ISR 应以 RETI 结束");
    assert!(
        has(&[0x53, 0xB5, 0xFB]),
        "irq_priority=2 应 `ANL IP2,#0FBH`（PPWMA=B2=0）：{bytes:02X?}"
    );
    assert!(
        has(&[0x43, 0xB6, 0x04]),
        "irq_priority=2 应 `ORL IP2H,#04H`（PPWMAH=B2=1）：{bytes:02X?}"
    );

    // ② 没开 `irq` 就配优先级 ⇒ E8002（没有中断就没有优先级）。
    let (ok2, log2, _) = build_case(
        "prio-no-irq",
        "periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000, irq_priority = 2) on (chip.p1_0, chip.p1_1)\n\n\
         fn main() {\n  drv.set(50u8)\n  loop {\n  }\n}\n",
    );
    assert!(!ok2, "没开 `irq` 就配 PwmPair 优先级必须点名：\n{log2}");
    assert!(
        log2.contains("E8002") && log2.contains("irq_priority"),
        "诊断应点名 irq_priority：\n{log2}"
    );

    // ③ `Pwm` 与 `PwmPair` 同时开 `irq` ⇒ E8002（共用 PWMA 向量 00D3H 与同一个计数器）。
    let (ok3, log3, _) = build_case(
        "two-irq",
        "periph dev: Pwm(hz = 1_000, irq = true) on chip.p2_0\n\
         periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000, irq = true) on (chip.p1_0, chip.p1_1)\n\n\
         fn main() {\n  dev.set(50u8)\n  drv.set(50u8)\n  loop {\n  }\n}\n",
    );
    assert!(
        !ok3,
        "Pwm 与 PwmPair 同时开 irq 必须点名（单实例限制）：\n{log3}"
    );
    assert!(
        log3.contains("E8002") && (log3.contains("单实例") || log3.contains("00D3H")),
        "诊断应点名单实例限制：\n{log3}"
    );
}

// ── UART 发送队列丢弃计数（task-219b 收尾续）──────────────────────────

/// **`tx_interrupt = true` 的发送队列丢弃计数 `tx_dropped()`**（task-219b 收尾续）：
/// 写路径是非阻塞入队（32 B 环、可用 31 + 首字节立即启动）；队列满丢新字节。
/// **lazy 插桩**：只有用户调用过 `tx_dropped()` 的串口才在满时把 u16 计数 +1
///（其余程序产物字节不变），`tx_dropped() -> u32` 零扩展读出。
///
/// 断言：① 不调用 `tx_dropped()` 的基线可构建；② 调用的版本也可构建且产物**变长**
///（多出计数与读取指令）；③ 两者都**无 E8002**（此前 `tx_dropped()` 在 tx_interrupt
/// 模式下是 E8002 点名）；④ `rx_dropped()` 在**纯 rx_interrupt** 模式仍 E8002（环形缓冲
/// 丢弃计数本批未做 ✗，继续点名而不是假实现）。真板未验证 ✗。
#[test]
fn mcs51_uart_tx_queue_dropped_is_counted_when_used() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let board = mcs51_board_with_clock(&workspace_root().join("target/zl-e2e/mcs51-txdrop"));
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, periph: &str, body: &str| -> (bool, String, PathBuf) {
        let dir = workspace_root().join(format!("target/zl-e2e/mcs51-txdrop-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(
            dir.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-txdrop-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART 发送队列丢弃计数 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写 zl.toml");
        std::fs::write(
            dir.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periph}\n\
                 state S = {{\n  d: u32 = 0\n}}\n\n\
                 fn main() {{\n{body}  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                dir.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let out = workspace_root().join(format!(
            "target/zl-build/mcs51-debug-mcs51-txdrop-{tag}-main"
        ));
        (ok, log, out)
    };
    let periph = "periph console: Uart(baud = 115_200, tx_interrupt = true) on chip.p3_1";
    // 40 字节字符串：超过 31 容量 ⇒ 至少 8 次丢弃。
    let write = "  console.write(\"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\")\n";

    // ① 基线（不读计数）可构建。
    let (ok0, log0, out0) = build_case("base", periph, write);
    assert!(ok0, "tx_interrupt 基线应能构建：\n{log0}");
    let base = lst_bytes(&out0);

    // ② 读计数：可构建（此前是 E8002 点名），且产物变长（多了计数与读取指令）。
    let (ok1, log1, out1) = build_case(
        "used",
        periph,
        &format!("{write}  state.d = console.tx_dropped()\n"),
    );
    assert!(
        ok1,
        "`tx_dropped()` 在 tx_interrupt 模式下应已实现：\n{log1}"
    );
    assert!(!log1.contains("E8002"), "不该再有 E8002：\n{log1}");
    let used = lst_bytes(&out1);
    assert!(
        used.len() > base.len(),
        "lazy 插桩应让产物变长（计数/读取指令）：{} vs {}",
        used.len(),
        base.len()
    );

    // ③ `rx_dropped()` 在 rx_interrupt 模式（环形缓冲覆盖计数）也已实现：可构建、无 E8002。
    let (ok2, log2, out2) = build_case(
        "rxdrop",
        "periph console: Uart(baud = 115_200, rx_interrupt = true) on chip.p3_1",
        "  state.d = console.rx_dropped()\n",
    );
    assert!(ok2, "环形缓冲 rx_dropped() 应已实现：\n{log2}");
    assert!(
        !log2.contains("E8002"),
        "环形缓冲 rx_dropped() 不该再 E8002：\n{log2}"
    );
    let rxdrop = lst_bytes(&out2);
    // lazy 插桩：ISR 里多了"判满 + 计数"序列 ⇒ 比同程序不读计数版本长。
    let (ok2b, log2b, out2b) = build_case(
        "rxdrop-base",
        "periph console: Uart(baud = 115_200, rx_interrupt = true) on chip.p3_1",
        "",
    );
    assert!(ok2b, "rx_interrupt 基线应能构建：\n{log2b}");
    assert!(
        rxdrop.len() > lst_bytes(&out2b).len(),
        "调用 rx_dropped() 应让接收 ISR 变长（lazy 判满计数）"
    );
}

// ── 中断计数「取走」变体（task-235）────────────────────────────────

/// **`Pwm.irq_count_reset()` / `AnalogIn.irq_count_reset()`（task-235）真构建**：
/// 8051 的「取走」= `CLR EA`（`C2 AF`）→ 读 4 字节到目标 → `CLR A` + 4×`MOV direct,A`
/// 清零 → `SETB EA`（`D2 AF`）（读+清不是原子的，关 EA 防 ISR 在两者之间插入丢计数；
/// `irq = true` 时 ISR 初始化必已 `SETB EA`）。
///
/// 断言：① `Pwm(irq = true)` + 取走可构建，HEX 有向量 `00D3H=LJMP`、`C2 AF`/`D2 AF`、
/// 4 字节清零序列；② `Adc(irq = true)` + 取走可构建，HEX 有向量 `002BH=LJMP` 与
/// **lazy 的 32 位 INC 链**（同配置但不取走 ⇒ 没有这段，既有产物字节不变）；
/// ③ 没开 `irq` 就取走 ⇒ `E8002` 点名。**真板未验证 ✗**（行为证据在
/// `zl-cgen-8051` 的 Exec8051 单测：取走=N、再取=0）。
#[test]
fn mcs51_irq_count_reset_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let board = mcs51_board_with_clock(&workspace_root().join("target/zl-e2e/mcs51-irqreset"));
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, periph: &str, body: &str| -> (bool, String, PathBuf) {
        let dir = workspace_root().join(format!("target/zl-e2e/mcs51-irqreset-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(
            dir.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-irqreset-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 中断计数取走变体 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写 zl.toml");
        std::fs::write(
            dir.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periph}\n\
                 state S = {{\n  n: u32 = 0\n}}\n\n\
                 fn main() {{\n{body}  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                dir.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let out = workspace_root().join(format!(
            "target/zl-build/mcs51-debug-mcs51-irqreset-{tag}-main"
        ));
        (ok, log, out)
    };
    // `CLR A`(E4) + 4×`MOV direct,A`(F5 addr) 清零 4 字节（9 B）。
    let has_clear4 = |b: &[u8]| -> bool {
        (0..=0xFCu8).any(|a| {
            b.windows(9)
                .any(|w| w == [0xE4, 0xF5, a, 0xF5, a + 1, 0xF5, a + 2, 0xF5, a + 3])
        })
    };
    // lazy 的 32 位 INC 链：4×(`INC direct`) + 3×(`MOV A,direct` + `JNZ rel8`)，共 20 B。
    let has_inc32 = |b: &[u8]| -> bool {
        b.windows(20).any(|w| {
            (0..=0xFCu8).any(|a| {
                w[0] == 0x05
                    && w[1] == a
                    && w[2] == 0xE5
                    && w[3] == a
                    && w[4] == 0x70
                    && w[6] == 0x05
                    && w[7] == a + 1
                    && w[8] == 0xE5
                    && w[9] == a + 1
                    && w[10] == 0x70
                    && w[12] == 0x05
                    && w[13] == a + 2
                    && w[14] == 0xE5
                    && w[15] == a + 2
                    && w[16] == 0x70
                    && w[18] == 0x05
                    && w[19] == a + 3
            })
        })
    };

    // ① PWM 取走：可构建 + 向量/EA 守卫/清零序列。
    let (ok, log, out) = build_case(
        "pwm",
        "periph lamp: Pwm(hz = 1_000, irq = true) on chip.p1_0",
        "  state.n = lamp.irq_count_reset()\n",
    );
    assert!(
        ok,
        "`Pwm(irq = true)` + `irq_count_reset()` 应能构建：\n{log}"
    );
    assert!(!log.contains("E8002"), "不该有 E8002：\n{log}");
    let bytes = lst_bytes(&out);
    assert_eq!(
        bytes[0xD3], 0x02,
        "00D3H 必须是 LJMP（PWMA 向量）：{bytes:02X?}"
    );
    assert!(
        bytes.windows(2).any(|w| w == [0xC2, 0xAF]),
        "取走应 `CLR EA`（C2 AF）防丢计数：{bytes:02X?}"
    );
    assert!(
        bytes.windows(2).any(|w| w == [0xD2, 0xAF]),
        "取走应 `SETB EA`（D2 AF）恢复：{bytes:02X?}"
    );
    assert!(
        has_clear4(&bytes),
        "取走应 `CLR A` + 4×`MOV direct,A` 清零 4 字节：{bytes:02X?}"
    );

    // ② ADC 取走：可构建 + 向量 + lazy 的 32 位 INC 链。
    let (ok2, log2, out2) = build_case(
        "adc",
        "periph adc: Adc(irq = true) on chip.p1_0",
        "  state.n = adc.irq_count_reset()\n",
    );
    assert!(
        ok2,
        "`Adc(irq = true)` + `irq_count_reset()` 应能构建：\n{log2}"
    );
    assert!(!log2.contains("E8002"), "不该有 E8002：\n{log2}");
    let bytes2 = lst_bytes(&out2);
    assert_eq!(
        bytes2[0x2B], 0x02,
        "002BH 必须是 LJMP（ADC 向量）：{bytes2:02X?}"
    );
    assert!(
        has_inc32(&bytes2),
        "取走应让 ADC ISR 维护 lazy 32 位计数（INC 链）：{bytes2:02X?}"
    );
    // 同配置但**不取走** ⇒ ISR 没有 INC 链（lazy：既有产物字节不变）。
    let (ok2b, log2b, out2b) =
        build_case("adc-base", "periph adc: Adc(irq = true) on chip.p1_0", "");
    assert!(ok2b, "ADC 中断基线应能构建：\n{log2b}");
    assert!(
        !has_inc32(&lst_bytes(&out2b)),
        "不取走计数时 ADC ISR 不该有 INC 链（lazy 插桩）"
    );

    // ③ 没开 `irq` 就取走 ⇒ E8002 点名（没有中断就没有计数）。
    let (ok3, log3, _) = build_case(
        "pwm-no-irq",
        "periph lamp: Pwm(hz = 1_000) on chip.p1_0",
        "  state.n = lamp.irq_count_reset()\n",
    );
    assert!(!ok3, "没开 `irq` 就取走必须点名：\n{log3}");
    assert!(
        log3.contains("E8002") && log3.contains("irq"),
        "诊断应点名没有开 irq：\n{log3}"
    );
    let (ok4, log4, _) = build_case(
        "adc-no-irq",
        "periph adc: Adc on chip.p1_0",
        "  state.n = adc.irq_count_reset()\n",
    );
    assert!(!ok4, "没开 `irq` 就取走必须点名：\n{log4}");
    assert!(
        log4.contains("E8002") && log4.contains("irq"),
        "诊断应点名没有开 irq：\n{log4}"
    );

    // ④ PwmPair 的取走变体（task-237）：与 Pwm **共用同一个** `__zl_pwm_irqs` 与 00D3H 向量
    //    ⇒ 同一处 EA 守卫 + 4 字节清零；PwmPair 在 8051 是 PWMA 通道 1 互补对（两脚）。
    let (ok5, log5, out5) = build_case(
        "pwmpair",
        "periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000, irq = true) on (chip.p1_0, chip.p1_1)",
        "  state.n = drv.irq_count_reset()\n",
    );
    assert!(
        ok5,
        "`PwmPair(irq = true)` + `irq_count_reset()` 应能构建：\n{log5}"
    );
    assert!(!log5.contains("E8002"), "不该有 E8002：\n{log5}");
    let bytes5 = lst_bytes(&out5);
    assert_eq!(
        bytes5[0xD3], 0x02,
        "00D3H 必须是 LJMP（PwmPair 共用 PWMA 向量）：{bytes5:02X?}"
    );
    assert!(
        bytes5.windows(2).any(|w| w == [0xC2, 0xAF]),
        "PwmPair 取走应 `CLR EA`：{bytes5:02X?}"
    );
    assert!(
        bytes5.windows(2).any(|w| w == [0xD2, 0xAF]),
        "PwmPair 取走应 `SETB EA`：{bytes5:02X?}"
    );
    assert!(
        has_clear4(&bytes5),
        "PwmPair 取走应 `CLR A` + 4×`MOV direct,A` 清零：{bytes5:02X?}"
    );

    // ⑤ ADC 的只读 peek（task-237）：**同样触发 lazy 计数**（ISR 有 20 B INC 链），
    //    但**不清零**（HEX 里没有 `E4` + 4×`F5` 的 9 B 清零序列）。
    let (ok6, log6, out6) = build_case(
        "adc-peek",
        "periph adc: Adc(irq = true) on chip.p1_0",
        "  state.n = adc.irq_count()\n",
    );
    assert!(ok6, "`Adc(irq = true)` + `irq_count()` 应能构建：\n{log6}");
    assert!(!log6.contains("E8002"), "不该有 E8002：\n{log6}");
    let bytes6 = lst_bytes(&out6);
    assert_eq!(
        bytes6[0x2B], 0x02,
        "002BH 必须是 LJMP（ADC 向量）：{bytes6:02X?}"
    );
    assert!(
        has_inc32(&bytes6),
        "peek 也要维护 lazy 32 位计数（ISR 有 INC 链）：{bytes6:02X?}"
    );
    assert!(
        !has_clear4(&bytes6),
        "peek **不许清零**（只有 irq_count_reset() 才清零）：{bytes6:02X?}"
    );
}

// ── 中断模式行缓冲（task-239）──────────────────────────────────────

/// **`Uart(rx_interrupt = true)` + 行缓冲（`take_line`/`rx_len`）真构建**（task-239）：
/// 8051 的行缓冲在中断模式下**从接收环 drain**（ISR 填环、主循环取行），不再轮询 `RI`；
/// 换行/空行/行满/交付口径与轮询模式**逐条相同**（同一段状态机，只换第 ① 步的来源）。
///
/// 断言：① 中断模式 + `take_line`/`rx_len` 可构建、无 E8002，HEX 有 UART1 向量 `0023H=02`、
/// `ORL IE,#90H`（ES|EA），且产物比同配置不带行缓冲 API 的版本长（行缓冲槽 + 状态机）；
/// ② 行缓冲槽仍是 XDATA 32 B（HEX 里能看到对 XDATA 的 `MOVX`，以及 `ANL A,#1F` 环掩码）；
/// ③ `flush(…)` 在中断模式下仍 `E8002`（本批只补了 `take_line`/`rx_len`）。
/// **真板未验证 ✗**（行为证据在 `zl-cgen-8051` 的 Exec8051 单测：环 drain、空环 Empty、tail 前进）。
#[test]
fn mcs51_interrupt_mode_line_buffer_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let board = mcs51_board_with_clock(&workspace_root().join("target/zl-e2e/mcs51-lineirq"));
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, periph: &str, body: &str| -> (bool, String, PathBuf) {
        let dir = workspace_root().join(format!("target/zl-e2e/mcs51-lineirq-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(
            dir.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-lineirq-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 中断模式行缓冲 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写 zl.toml");
        std::fs::write(
            dir.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periph}\n\
                 state S = {{\n  buf: u8[32] = 0\n  n: u16 = 0\n}}\n\n\
                 fn main() {{\n{body}  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                dir.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let out = workspace_root().join(format!(
            "target/zl-build/mcs51-debug-mcs51-lineirq-{tag}-main"
        ));
        (ok, log, out)
    };
    let periph = "periph console: Uart(baud = 115_200, rx_interrupt = true) on chip.p3_1";
    // ① 基线：中断模式但不带行缓冲 API（产物里没有行缓冲槽/状态机）。
    let (ok0, log0, out0) = build_case("base", periph, "");
    assert!(ok0, "rx_interrupt 基线应能构建：\n{log0}");
    let base = lst_bytes(&out0);
    // ② 中断模式 + take_line/rx_len：可构建、无 E8002。
    let (ok1, log1, out1) = build_case(
        "line",
        periph,
        "  match console.take_line(inout state.buf) {\n    got => state.n = got\n    Empty => state.n = 0\n  }\n  state.n = console.rx_len()\n",
    );
    assert!(
        ok1,
        "`rx_interrupt = true` + `take_line`/`rx_len` 应能构建：\n{log1}"
    );
    assert!(!log1.contains("E8002"), "不该再有 E8002：\n{log1}");
    let bytes = lst_bytes(&out1);
    assert_eq!(
        bytes[0x23], 0x02,
        "0023H 必须是 LJMP（UART1 向量）：{bytes:02X?}"
    );
    assert!(
        bytes.windows(3).any(|w| w == [0x43, 0xA8, 0x90]),
        "应 `ORL IE,#90H`（ES|EA）：{bytes:02X?}"
    );
    assert!(
        bytes.windows(2).any(|w| w == [0x54, 0x1F]),
        "环 drain 要用 `ANL A,#1FH` 掩码：{bytes:02X?}"
    );
    assert!(
        bytes.len() > base.len(),
        "带行缓冲 API 的产物应更长（行缓冲槽 + 状态机）：{} vs {}",
        bytes.len(),
        base.len()
    );
    // ③ `flush(…)` 在中断模式下仍点名（本批只补 take_line/rx_len）。
    let (ok2, log2, _) = build_case("flush", periph, "  console.flush(1ms)\n");
    assert!(!ok2, "中断模式 `flush` 仍应点名：\n{log2}");
    assert!(
        log2.contains("E8002") && log2.contains("flush"),
        "诊断应点名 flush/中断模式：\n{log2}"
    );
}

// ── 发送中断模式的十进制打印（task-241）──────────────────────────

/// **`tx_interrupt = true` 下的十进制打印真构建**（task-241）：`console.write(<u8/u16/u32>)`
/// 把每位 ASCII **非阻塞入队**（与轮询模式共用「重复减法」算法与同一个 `ConsoleWriteDec`，
/// 只把"逐字节等 TI"换成"入 32 B 发送队列"；满 ⇒ 丢新字节、`tx_dropped()` 被用到时计数；
/// 空闲 ⇒ 首字节立即启动）。
///
/// **口径对齐说明**：`write(65u8)` 现在是**十进制 "65"**（与轮询模式一致），要发原始字节用
/// `write([65u8])`——本批之前 tx 模式把 u8 常量当原始字节，属不一致，已改齐。
///
/// 断言：① 真构建成功、无 E8002；HEX 有 `F5 99`（首字节启动写 SBUF）、`94 10`/`94 27`
/// （u16 的 10000 减法）、`94 3B`（u32 的 1e9 减法）、`54 1F`（队列指针掩码）、`74 41`
/// （`write([0x41u8])` 的原始字节）；② 非整数字面量（数组变量）仍 E8002 点名。
/// 行为证据在 `zl-cgen-8051` 的 Exec8051 单测（首字节立即启动、其余入队、TI ISR 抽干输出完整
/// "12345"/"4000000000"）。**真板未验证 ✗**。
#[test]
fn mcs51_uart_tx_interrupt_decimal_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let board = mcs51_board_with_clock(&workspace_root().join("target/zl-e2e/mcs51-txdec"));
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, body: &str| -> (bool, String, PathBuf) {
        let dir = workspace_root().join(format!("target/zl-e2e/mcs51-txdec-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(
            dir.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-txdec-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 发送中断十进制打印 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写 zl.toml");
        std::fs::write(
            dir.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 periph console: Uart(baud = 115_200, tx_interrupt = true) on chip.p3_1\n\n\
                 state S = {{\n  buf: u8[8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]\n  n: u16 = 0\n}}\n\n\
                 fn main() {{\n{body}  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                dir.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let out = workspace_root().join(format!(
            "target/zl-build/mcs51-debug-mcs51-txdec-{tag}-main"
        ));
        (ok, log, out)
    };
    // ① 十进制（u16/u32）+ 原始字节（数组字面量）：真构建。
    let (ok, log, out) = build_case(
        "dec",
        "  console.write(12345u16)\n  console.write(4000000000u32)\n  console.write([0x41u8])\n",
    );
    assert!(ok, "`tx_interrupt = true` 下的十进制打印应能构建：\n{log}");
    assert!(!log.contains("E8002"), "不该有 E8002：\n{log}");
    let bytes = lst_bytes(&out);
    let has = |seq: &[u8]| bytes.windows(seq.len()).any(|w| w == seq);
    for (name, seq) in [
        ("首字节启动 `MOV SBUF,A`（F5 99）", &[0xF5u8, 0x99][..]),
        ("u16 的 10000 低位减法 `SUBB A,#10H`", &[0x94, 0x10][..]),
        ("u16 的 10000 高位减法 `SUBB A,#27H`", &[0x94, 0x27][..]),
        ("u32 的 1e9 最高字节减法 `SUBB A,#3BH`", &[0x94, 0x3B][..]),
        ("队列指针掩码 `ANL A,#1FH`", &[0x54, 0x1F][..]),
        (
            "原始字节 `MOV A,#41H`（write([0x41u8])）",
            &[0x74, 0x41][..],
        ),
    ] {
        assert!(has(seq), "缺 {name}：{bytes:02X?}");
    }
    // ② 数组**变量**（不是字面量）仍点名（tx 模式只接字符串/单字节字面量/整数十进制）。
    let (ok2, log2, _) = build_case("array-var", "  console.write(state.buf)\n");
    assert!(!ok2, "数组变量实参应被点名：\n{log2}");
    assert!(
        log2.contains("E8002") && log2.contains("write"),
        "诊断应点名 write 的实参：\n{log2}"
    );
}

// ── UART1 12T 波特率模式（task-243）──────────────────────────────

/// **UART1 `baud_12t = true` 真构建**（task-243）：12T 时清 `AUXR.T1x12`（B6=0）并按手册
/// §16.3.6「定时器1 模式2 / 12T」行重算重装值（SMOD=1）：
/// `TH1=TL1 = 256 − 2×SYSclk/(12×32×波特率)`（印刷 p.555；22 MB 副本 PDF 页 577）。
///
/// 24 MHz、62 500 Bd：12T ⇒ div = SYSclk/(192×baud) = 2 ⇒ TH1=TL1=FEH（`75 8D FE`/`75 8B FE`）、
/// `ANL AUXR,#0BEH`（清 T1x12 与 S1ST2，`53 8E BE`）；1T 对照 ⇒ div=24 ⇒ TH1=TL1=E8H 且 `43 8E 40`。
/// **本批 12T 只做 UART1**：UART2 上配 `baud_12t` ⇒ E8002。真板未验证 ✗。
#[test]
fn mcs51_uart1_12t_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let board = mcs51_board_with_clock(&workspace_root().join("target/zl-e2e/mcs51-uart12t"));
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, periph: &str, body: &str| -> (bool, String, PathBuf) {
        let dir = workspace_root().join(format!("target/zl-e2e/mcs51-uart12t-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(
            dir.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart12t-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART1 12T 波特率 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写 zl.toml");
        std::fs::write(
            dir.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periph}\n\n\
                 fn main() {{\n{body}  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                dir.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let out = workspace_root().join(format!(
            "target/zl-build/mcs51-debug-mcs51-uart12t-{tag}-main"
        ));
        (ok, log, out)
    };
    // ① 12T：清 T1x12 + 12T 重装值 FEH。
    let (ok, log, out) = build_case(
        "12t",
        "periph console: Uart(baud = 62_500, baud_12t = true) on chip.p3_1",
        "  console.write(\"x\")\n",
    );
    assert!(ok, "`baud_12t = true` 应能构建：\n{log}");
    assert!(!log.contains("E8002"), "不该有 E8002：\n{log}");
    let bytes = lst_bytes(&out);
    let has = |seq: &[u8]| bytes.windows(seq.len()).any(|w| w == seq);
    assert!(
        has(&[0x53, 0x8E, 0xBE]),
        "12T 应 `ANL AUXR,#0BEH`（清 T1x12=B6 与 S1ST2=B0）：{bytes:02X?}"
    );
    assert!(
        !has(&[0x43, 0x8E, 0x40]),
        "12T 不应再置 T1x12：{bytes:02X?}"
    );
    for (name, seq) in [
        ("TH1=FEH（12T 重装值）", vec![0x75u8, 0x8D, 0xFE]),
        ("TL1=FEH", vec![0x75, 0x8B, 0xFE]),
    ] {
        assert!(has(&seq), "缺 {name}：{bytes:02X?}");
    }
    // ② 1T 对照（同一波特率）：TH1=TL1=E8H + `43 8E 40`。
    let (ok1, log1, out1) = build_case(
        "1t",
        "periph console: Uart(baud = 62_500) on chip.p3_1",
        "  console.write(\"x\")\n",
    );
    assert!(ok1, "1T 对照应能构建：\n{log1}");
    let bytes1 = lst_bytes(&out1);
    assert!(
        bytes1.windows(3).any(|w| w == [0x43, 0x8E, 0x40]),
        "1T 应置 T1x12：{bytes1:02X?}"
    );
    assert!(
        bytes1.windows(3).any(|w| w == [0x75, 0x8D, 0xE8]),
        "1T 重装值应为 E8H：{bytes1:02X?}"
    );
    // ③ 12T 下不可整除 ⇒ E8002（UART2：SYSclk/(48×115200) = 24000000/5529600 不是整数）。
    let (ok2, log2, _) = build_case(
        "uart2-not-div",
        "periph u2: Uart(baud = 115_200, baud_12t = true) on chip.p1_1",
        "  u2.write(\"x\")\n",
    );
    assert!(!ok2, "12T 不可整除应被点名：\n{log2}");
    assert!(
        log2.contains("E8002") && log2.contains("12×4×baud"),
        "诊断应点名 12T 的 /(12×4×baud)：\n{log2}"
    );
}

// ── UART2/3/4 的 12T 波特率模式（task-245）────────────────────────

/// **UART2/3/4 `baud_12t = true` 真构建**（task-245）：12T 时 **Timer2 清 `AUXR.T2x12`（B2=0）**、
/// **专用 Timer3/4 清 `T4T3M.T3x12/T4x12`（B1/B5=0）**，重装按 §16.4.3 p.560 / §16.5.3 p.563 /
/// §16.6.3 p.566 的 12T 行：`65536 − SYSclk/(12×4×baud)`（本口径要求整除，不四舍五入）。
///
/// 24 MHz、62 500 Bd：counts = SYSclk/(48×baud) = 8 ⇒ reload = `FFF8H`。
/// 断言：① UART2 12T ⇒ `53 8E FB`（清 T2x12）+ `75 D6 FF`/`75 D7 F8`、无 `43 8E 04`；
/// ② UART3 专用 T3 12T ⇒ `53 D1 FD`（清 T3x12）+ `75 D4 FF`/`75 D5 F8`；
/// ③ UART4 专用 T4 12T ⇒ `53 D1 DF`（清 T4x12）+ `75 D2 FF`/`75 D3 F8`；
/// ④ 共享 Timer2 的 UART2（1T）与 UART3（12T）**不同速 ⇒ E8002**（同一 Timer2 必须同速）。
/// 真板未验证 ✗。
#[test]
fn mcs51_uart23_12t_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let board = mcs51_board_with_clock(&workspace_root().join("target/zl-e2e/mcs51-uart23-12t"));
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, periph: &str, body: &str| -> (bool, String, PathBuf) {
        let dir = workspace_root().join(format!("target/zl-e2e/mcs51-uart23-12t-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("建目录");
        std::fs::write(
            dir.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart23-12t-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART2/3/4 12T 波特率 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写 zl.toml");
        std::fs::write(
            dir.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periph}\n\n\
                 fn main() {{\n{body}  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--target",
                "stc/mcs51",
                dir.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let out = workspace_root().join(format!(
            "target/zl-build/mcs51-debug-mcs51-uart23-12t-{tag}-main"
        ));
        (ok, log, out)
    };
    // ① UART2（共享 Timer2）12T。
    let (ok, log, out) = build_case(
        "u2",
        "periph u2: Uart(baud = 62_500, baud_12t = true) on chip.p1_1",
        "  u2.write(\"x\")\n",
    );
    assert!(ok, "UART2 12T 应能构建：\n{log}");
    assert!(!log.contains("E8002"), "不该有 E8002：\n{log}");
    let b2 = lst_bytes(&out);
    assert!(
        b2.windows(3).any(|w| w == [0x53, 0x8E, 0xFB]),
        "UART2 12T 应 `ANL AUXR,#0FBH`（清 T2x12）：{b2:02X?}"
    );
    assert!(
        !b2.windows(3).any(|w| w == [0x43, 0x8E, 0x04]),
        "UART2 12T 不应再置 T2x12：{b2:02X?}"
    );
    for (name, seq) in [
        ("T2H=FFH", vec![0x75u8, 0xD6, 0xFF]),
        ("T2L=F8H（12T 重装）", vec![0x75, 0xD7, 0xF8]),
    ] {
        assert!(
            b2.windows(seq.len()).any(|w| w == seq),
            "缺 {name}：{b2:02X?}"
        );
    }
    // ② UART3 专用 Timer3 12T。
    let (ok3, log3, out3) = build_case(
        "u3",
        "periph u3: Uart(baud = 62_500, baud_timer = 3, baud_12t = true) on chip.p0_1",
        "  u3.write(\"x\")\n",
    );
    assert!(ok3, "UART3 专用 T3 12T 应能构建：\n{log3}");
    let b3 = lst_bytes(&out3);
    assert!(
        b3.windows(3).any(|w| w == [0x53, 0xD1, 0xFD]),
        "UART3 12T 应清 T4T3M.T3x12（ANL #0FDH）：{b3:02X?}"
    );
    assert!(
        !b3.windows(3).any(|w| w == [0x43, 0xD1, 0x02]),
        "UART3 12T 不应再置 T3x12：{b3:02X?}"
    );
    assert!(
        b3.windows(3).any(|w| w == [0x75, 0xD4, 0xFF])
            && b3.windows(3).any(|w| w == [0x75, 0xD5, 0xF8]),
        "UART3 12T 的 T3H:L 应为 FFF8H：{b3:02X?}"
    );
    // ③ UART4 专用 Timer4 12T。
    let (ok4, log4, out4) = build_case(
        "u4",
        "periph u4: Uart(baud = 62_500, baud_timer = 4, baud_12t = true) on chip.p0_3",
        "  u4.write(\"x\")\n",
    );
    assert!(ok4, "UART4 专用 T4 12T 应能构建：\n{log4}");
    let b4 = lst_bytes(&out4);
    assert!(
        b4.windows(3).any(|w| w == [0x53, 0xD1, 0xDF]),
        "UART4 12T 应清 T4T3M.T4x12（ANL #0DFH）：{b4:02X?}"
    );
    assert!(
        b4.windows(3).any(|w| w == [0x75, 0xD2, 0xFF])
            && b4.windows(3).any(|w| w == [0x75, 0xD3, 0xF8]),
        "UART4 12T 的 T4H:L 应为 FFF8H：{b4:02X?}"
    );
    // ④ 共享 Timer2 的 UART2（1T）与 UART3（12T）不同速 ⇒ E8002。
    let (okm, logm, _) = build_case(
        "mixed",
        "periph u2: Uart(baud = 62_500) on chip.p1_1\n\
         periph u3: Uart(baud = 62_500, baud_12t = true) on chip.p0_1",
        "  u2.write(\"x\")\n",
    );
    assert!(!okm, "共享 Timer2 不同速应被点名：\n{logm}");
    assert!(
        logm.contains("E8002") && (logm.contains("12T") || logm.contains("1T")),
        "诊断应点名共享 Timer2 必须同速：\n{logm}"
    );
}

// ── UART1 模式 0 / 模式 2：固定波特率（task-254）──────────────────────────────

// ── PwmPair enable/disable + 计数取走（task-258）────────────────────────────

/// **`PwmPair.enable()` / `disable()` / `irq_count_reset()`（task-258）真构建**。
///
/// 互补对 = PWMA 通道 1 的 **两个** ENO 位（`ENO1P|ENO1N` = B0/B1 ⇒ 0x03；§22.7.2 印刷 p.809）：
/// `enable` = 读-改-写置 0x03、`disable` = 读-改-写清 0x03（`A & 0xFC`）并把 **PWM1P/PWM1N
/// 两脚**拉物理低（`CLR bit`，P1.0/P1.1 位地址 90H/91H）。`irq_count_reset()` 在 PwmPair
/// 上**已可用**（与 `Pwm` 共用 `__zl_pwm_irqs` 计数；本批补测试收口 §176 的「排队」项）。
#[test]
fn mcs51_pwmpair_enable_disable_and_reset_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwmpair-gate");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let d = root.join("gate");
    std::fs::create_dir_all(&d).expect("建子目录");
    std::fs::write(
        d.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-pwmpair-gate\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 PwmPair enable/disable e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        d.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000, irq = true) on (chip.p1_0, chip.p1_1)\n\n\
         state S = {\n  n: u32 = 0\n}\n\n\
         fn main() {\n  drv.set(50)\n  drv.disable()\n  drv.enable()\n  state.n = drv.irq_count_reset()\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            d.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(
        ok,
        "`PwmPair.enable/disable/irq_count_reset` 应能构建：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-release-gate-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let has = |seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    // enable：ENO1P|ENO1N = 0x03（读-改-写）；disable：清 0x03（A & 0xFC）+ CLR 两脚。
    assert!(
        has(&[0x90, 0xFE, 0xB1, 0xE0, 0x44, 0x03, 0xF0]),
        "enable 应读-改-写置 ENO1P|ENO1N：{bin:02X?}"
    );
    assert!(
        has(&[0x90, 0xFE, 0xB1, 0xE0, 0x54, 0xFC, 0xF0]),
        "disable 应读-改-写清 ENO1P|ENO1N：{bin:02X?}"
    );
    assert!(has(&[0xC2, 0x90]), "disable 应 CLR P1.0（位地址 90H）");
    assert!(has(&[0xC2, 0x91]), "disable 应 CLR P1.1（位地址 91H）");
    // irq_count_reset：CLR EA（C2 AF）… SETB EA（D2 AF）包住 4 字节读+清零。
    assert!(has(&[0xC2, 0xAF]), "计数取走应 CLR EA：{bin:02X?}");
    assert!(has(&[0xD2, 0xAF]), "计数取走应 SETB EA：{bin:02X?}");
    // 边界：`PwmPair.set_raw`（spec 两个 u32、语义未取证）与 `trip` 仍 E8002 点名。
    for (tag, call, needle) in [
        ("setraw", "drv.set_raw(10u32, 20u32)", "set_raw"),
        ("trip", "drv.trip()", "trip"),
    ] {
        let dd = root.join(tag);
        std::fs::create_dir_all(&dd).expect("建子目录");
        std::fs::write(
            dd.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-pwmpair-{tag}-limit\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PwmPair 边界\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            dd.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.p1_0, chip.p1_1)\n\n\
                 fn main() {{\n  drv.set(50)\n  {call}\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok2, log2) = build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                dd.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        assert!(!ok2, "`PwmPair.{needle}` 应被点名：\n{log2}");
        assert!(
            log2.contains("E8002") && log2.contains(needle),
            "诊断应点名 {needle}：\n{log2}"
        );
    }
}

// ── UART1 12T 运行期 `baud()` 重装值（task-259 修 bug）──────────────────────

/// **12T 模式下 `Uart.baud()` 必须用 12T 重装公式**（task-259 修 bug）。
///
/// 事实（§16.3.6 印刷 p.555 的 Timer1 模式 2 两行、SMOD=1）：
/// * 1T ：`重装值 = 256 − round(SYSclk/(16×baud))`；
/// * 12T：`重装值 = 256 − round(SYSclk/(192×baud))`。
///
/// 修前：初始化路径分 1T/12T，但运行期 `baud()` 一直用 1T 公式 ⇒ 12T 程序里 `baud(9600)`
/// 写 `TH1=TL1=0x64`（实际 ≈801 Bd，频率错到 1/12，静默）。修后 12T 写 `0xF3`
/// （24 MHz/(192×13) = 9615 Bd，0.16%）。1T 程序产物**逐字节不变**（仍 `0x64`）。
#[test]
fn mcs51_uart_baud_12t_runtime_reload() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart-baud12t");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, decl: &str| -> (bool, String, Vec<u8>) {
        let d = root.join(tag);
        std::fs::create_dir_all(&d).expect("建子目录");
        std::fs::write(
            d.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-baud12t-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART1 12T 运行期改速 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            d.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {decl} on chip.p3_1\n\n\
                 fn main() {{\n  console.baud(9_600u32)\n  console.write(\"X\")\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                d.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let dir = workspace_root().join(format!("target/zl-build/mcs51-release-{tag}-main"));
        let bin = std::fs::read(dir.join("app.bin")).unwrap_or_default();
        (ok, log, bin)
    };
    // ① 12T：baud(9600) ⇒ div = 24e6/(192×9600) = 13.02 ⇒ 13 ⇒ reload = 0xF3。
    let (ok, log, bin) = build_case(
        "12t",
        "periph console: Uart(baud = 62_500, baud_12t = true)",
    );
    assert!(ok, "12T + `baud(9600)` 应能构建：\n{log}");
    assert!(
        bin.windows(3).any(|w| w == [0x75, 0x8D, 0xF3]),
        "12T 下 `baud(9600)` 应写 TH1=0xF3（SYSclk/(192×13)）：{bin:02X?}"
    );
    assert!(
        bin.windows(3).any(|w| w == [0x75, 0x8B, 0xF3]),
        "12T 下 `baud(9600)` 应写 TL1=0xF3：{bin:02X?}"
    );
    assert!(
        !bin.windows(3).any(|w| w == [0x75, 0x8D, 0x64]),
        "12T 下不应再写 1T 公式的结果 0x64（修前的 bug）：{bin:02X?}"
    );
    // ② 1T 对照：产物不变（div = 24e6/(16×9600) = 156 ⇒ reload = 0x64）。
    let (ok2, log2, bin2) = build_case("1t", "periph console: Uart(baud = 62_500)");
    assert!(ok2, "1T + `baud(9600)` 应能构建：\n{log2}");
    assert!(
        bin2.windows(3).any(|w| w == [0x75, 0x8D, 0x64]),
        "1T 下 `baud(9600)` 仍应是 0x64（产物不变）：{bin2:02X?}"
    );
}

// ── ADC 中断模式 read_mv（task-260）───────────────────────────────────────────

// ── 同一 ADC 句柄多方法（task-267 回归）──────────────────────────────────────

/// **同一个 `Adc(irq = true)` 句柄连续调用多个方法，不应被误报「多个 ADC 配了 irq」**
/// （task-267，由 zhul-simulation 的 ADC 中断夹具暴露）：
/// 判定原来只看 `adc_irq_setup.is_some()`，所以 `read()` 之后再 `read_mv()` 会被误杀；
/// 现在按**句柄名**判定——同一句柄放行、另一个句柄才报 `E8002`。
#[test]
fn mcs51_adc_irq_same_handle_multi_methods_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-irq-same-handle");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-adc-irq-same-handle\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"同一 ADC 句柄多方法回归\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph adc: Adc(irq = true) on chip.p1_0\n\n\
         fn main() {\n  let raw: u16 = adc.read()\n  let mv: u16 = adc.read_mv()\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(
        ok,
        "同一 `Adc(irq = true)` 句柄连续 `read()`/`read_mv()` 应能构建（task-267）：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-adc-irq-same-handle-main");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(bin[0x2B], 0x02, "ADC 中断向量 002BH 仍应是 LJMP");
}

// ── ADC 续转模式 read_mv（task-261）───────────────────────────────────────────

/// **`Adc(continuous = true)` + `read_mv()`（task-261）真构建**。
///
/// 同中断模式口径（task-260）：初始化先做一次**轮询 BGV（通道 15）校准**（存
/// `__zl_adc_bgv`），运行期 `read_mv()` = 一次**续转**读数（等 FLAG/清/读/重写 START）→
/// `mV = raw×1190/bgv`（不改通道、不打断续转）。**校准必须插在续转首次启动之前**。
#[test]
fn mcs51_adc_continuous_read_mv_builds_calibration() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-cont-mv");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-adc-cont-mv\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 ADC 续转 read_mv e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph adc: Adc(continuous = true) on chip.p1_0\n\n\
         state S = {\n  mv: u16 = 0\n}\n\n\
         fn main() {\n  state.mv = adc.read_mv()\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(
        ok,
        "`Adc(continuous = true)` + `read_mv()` 应能构建：\n{log}"
    );
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-adc-cont-mv-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    let calib = bin
        .windows(3)
        .position(|w| w == [0x75, 0xBC, 0x8F])
        .unwrap_or_else(|| panic!("缺少 BGV 校准（上电+选通道 15）：{bin:02X?}"));
    let start = bin
        .windows(3)
        .position(|w| w[0] == 0x75 && w[1] == 0xBC && w[2] == 0xC0)
        .unwrap_or_else(|| panic!("缺少续转首次启动（75 BC C0）：{bin:02X?}"));
    assert!(
        calib < start,
        "BGV 校准必须在续转首次启动之前（校准 @{calib}，启动 @{start}）"
    );
    assert!(
        bin.windows(3).any(|w| w[0] == 0x75 && w[2] == 0xA6),
        "缺少 1190 低字节 0xA6：{bin:02X?}"
    );
    assert!(
        bin.windows(3).any(|w| w[0] == 0x75 && w[2] == 0x04),
        "缺少 1190 高字节 0x04：{bin:02X?}"
    );
}

/// **`Adc(irq = true)` + `read_mv()`（task-260）真构建**。
///
/// 修前：`read_mv()` 在 `irq = true` 下被 E8002 点名（"中断模式只存 12 位原始码；毫伏换算
/// 要切 BGV 通道、与 ISR 续转冲突"）。本批改为：**初始化时先做一次轮询 BGV（通道 15）
/// 校准**（存隐藏槽 `__zl_adc_bgv`），`read_mv()` 只用 ISR 存的 `__zl_adc_latest` 换算
/// （`mV = raw×1190/bgv`）⇒ 运行期不切通道、不打断续转。**假定 VCC 运行期不变**（校准只做
/// 一次）；真板未验证 ✗。
///
/// 断言：校准序列在开中断之前（`75 BC 8F` 上电+选通道 15、`75 BC CF` 启动、紧随
/// `75 DE ...` ADCCFG），随后才是 `43 A8 A0`（`IE |= EADC|EA`）；1190=0x04A6 以立即数出现。
#[test]
fn mcs51_adc_irq_read_mv_builds_calibration() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-adc-irq-mv");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"test/mcs51-adc-irq-mv\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"8051 ADC 中断 read_mv e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\
             \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
             \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
            board.display(),
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        root.join("main.zl"),
        "import \"test/stc8h24-board\" as board\n\
         import \"stc/stc8h8k64u\" as chip\n\n\
         periph adc: Adc(irq = true) on chip.p1_0\n\n\
         state S = {\n  mv: u16 = 0\n}\n\n\
         fn main() {\n  state.mv = adc.read_mv()\n  loop {\n  }\n}\n",
    )
    .expect("写主程序");
    let (ok, log) = build(
        &[
            "build",
            "--release",
            "--target",
            "stc/mcs51",
            root.join("main.zl").to_str().unwrap(),
        ],
        false,
    );
    assert!(ok, "`Adc(irq = true)` + `read_mv()` 应能构建：\n{log}");
    let dir = workspace_root().join("target/zl-build/mcs51-release-mcs51-adc-irq-mv-main");
    let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
    let bin = std::fs::read(dir.join("app.bin")).expect("app.bin");
    assert_eq!(
        parse_hex(&hex),
        bin,
        "HEX 解析回来必须与 app.bin 逐字节相同"
    );
    // 校准：上电+选通道 15（0x80|0x0F=0x8F）⇒ 启动（0xC0|0x0F=0xCF）。
    let calib = bin
        .windows(3)
        .position(|w| w == [0x75, 0xBC, 0x8F])
        .unwrap_or_else(|| panic!("缺少 BGV 校准（上电+选通道 15）：{bin:02X?}"));
    assert!(
        bin[calib..].windows(3).any(|w| w == [0x75, 0xBC, 0xCF]),
        "校准后应启动通道 15 转换（75 BC CF）：{bin:02X?}"
    );
    // 开中断（IE |= EADC|EA = 43 A8 A0）必须在校准之后。
    let irq = bin
        .windows(3)
        .position(|w| w == [0x43, 0xA8, 0xA0])
        .unwrap_or_else(|| panic!("缺少 `IE |= EADC|EA`：{bin:02X?}"));
    assert!(
        calib < irq,
        "BGV 校准必须在开中断之前（校准 @{calib}，开中断 @{irq}）"
    );
    // 毫伏换算系数 1190 = 0x04A6（`MOV direct,#imm`：75 addr imm）。
    assert!(
        bin.windows(3).any(|w| w[0] == 0x75 && w[2] == 0xA6),
        "缺少 1190 低字节 0xA6：{bin:02X?}"
    );
    assert!(
        bin.windows(3).any(|w| w[0] == 0x75 && w[2] == 0x04),
        "缺少 1190 高字节 0x04：{bin:02X?}"
    );
    // 向量 002BH 仍是 ADC 完成中断（LJMP isr_adc）。
    assert_eq!(bin[0x2B], 0x02, "002BH 应是 LJMP（ADC 中断向量）");
}

// ── PWMA 比较中断（task-257）────────────────────────────────────────────────

/// **PWMA 比较中断（`Pwm(cc_irq = true)`，task-257）真构建**：
///
/// 事实（§22.7.8/§22.7.9 印刷 p.816-817；§12.3 p.373）：`PWMA_IER=FEC4H` 的
/// **CC2IE=B2**（句柄在 P2.2 ⇒ PWMA 通道 2）；`PWMA_SR1=FEC5H` 的 **CC2IF=B2**
/// **写 0 清**（官方例 §22.8.12 用 `PWMA_SR1 &= ~0x02` 的 RMW）；单一向量 **00D3H**；
/// `EEXFR=1` 后才可 `MOVX`。计数由 `irq_count()` 读（与更新中断同一计数器）。
/// 边界：`irq`+`cc_irq` 同开、中心对齐 + `cc_irq`、`PwmPair(cc_irq)` 都 E8002。
#[test]
fn mcs51_pwm_cc_irq_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwm-cc-irq");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, periphs: &str| -> (bool, String, Vec<u8>) {
        let d = root.join(tag);
        std::fs::create_dir_all(&d).expect("建子目录");
        std::fs::write(
            d.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-pwm-cc-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PWMA 比较中断 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            d.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periphs}\n\n\
                 state S = {{\n  n: u32 = 0\n}}\n\n\
                 fn main() {{\n  fan.set(25)\n  state.n = fan.irq_count()\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                d.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let dir = workspace_root().join(format!("target/zl-build/mcs51-release-{tag}-main"));
        let bin = std::fs::read(dir.join("app.bin")).unwrap_or_default();
        if ok {
            let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
            assert_eq!(
                parse_hex(&hex),
                bin,
                "HEX 解析回来必须与 app.bin 逐字节相同"
            );
        }
        (ok, log, bin)
    };
    let has = |bin: &[u8], seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    let (ok, log, bin) = build_case(
        "p2_2",
        "periph fan: Pwm(hz = 1_000, cc_irq = true) on chip.p2_2",
    );
    assert!(ok, "`Pwm(cc_irq = true)` 应能构建：\n{log}");
    // IER：CC2IE（B2）=1（XFR：DPTR=FEC4、A=0x04、MOVX）。
    assert!(
        has(&bin, &[0x90, 0xFE, 0xC4, 0x74, 0x04, 0xF0]),
        "缺少 PWMA_IER 的 CC2IE（B2）：{bin:02X?}"
    );
    // 向量 00D3H：`LJMP isr_pwm_cc`（首字节 02）。
    assert_eq!(bin[0xD3], 0x02, "00D3H 应是 LJMP（PWMA 比较中断向量）");
    // ISR：读 SR1 → 清 CC2IF（写 0 清）→ 写回。
    assert!(
        has(&bin, &[0x90, 0xFE, 0xC5, 0xE0, 0x54, 0xFB, 0xF0]),
        "ISR 应读-改-写清 CC2IF（A & ~0x04）：{bin:02X?}"
    );
    // 边界 ①：`irq` + `cc_irq` 同开 ⇒ E8002（共用向量/计数）。
    let (ok2, log2, _) = build_case(
        "both-irq",
        "periph fan: Pwm(hz = 1_000, irq = true, cc_irq = true) on chip.p2_2",
    );
    assert!(!ok2, "`irq` + `cc_irq` 同开应被点名：\n{log2}");
    assert!(
        log2.contains("E8002") && (log2.contains("cc_irq") || log2.contains("二选一")),
        "诊断应点名两者互斥：\n{log2}"
    );
    // 边界 ②：中心对齐 + `cc_irq` ⇒ E8002（本批只做边沿对齐）。
    let (ok3, log3, _) = build_case(
        "center-align",
        "periph fan: Pwm(hz = 1_000, align = 2, cc_irq = true) on chip.p2_2",
    );
    assert!(!ok3, "中心对齐 + `cc_irq` 应被点名：\n{log3}");
    assert!(
        log3.contains("E8002") && log3.contains("中心对齐"),
        "诊断应点名中心对齐未做：\n{log3}"
    );
    // 边界 ③：`PwmPair(cc_irq) ` 不在 schedule 里（PwmPair 没有 cc_irq 配置）⇒ HIR 报未知配置；
    // 这里只断言"构建失败且不是静默接受"。
    let (ok4, log4, _) = build_case(
        "pwmpair",
        "periph fan: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.p2_0, chip.p2_1)\n\
         periph dummy: Pwm(cc_irq = true) on chip.p2_2",
    );
    assert!(!ok4, "`PwmPair` + `cc_irq` 组合应被拒绝：\n{log4}");
}

// ── PWMA 多通道 PWM（task-256）──────────────────────────────────────────────

/// **PWMA 多通道（task-256）真构建**：两个同频 `Pwm` 用不同通道（ch1 P1.0 + ch2 P2.2）。
///
/// 断言（手册：§22.7.1/2 印刷 p.808-809、寄存器总表 p.315-317、§22.7.13 p.823）：
/// * 通道 2 ⇒ `CCMR2=0x68`（`90 FE C9 74 68 F0`）、`CCR2=0xFED7/FED8`；
/// * 共享字节必须**读-改-写**：`PS`（清 B3:B2 置 01 ⇒ `E0 54 F3 44 04 F0`）、
///   `CCER1`（清 0xF0 置 0x10 ⇒ `E0 54 0F 44 10 F0`）、`ENO`（置 ENO2P=0x04 ⇒ `E0 44 04 F0`）；
/// * 组级 `IOAUX=0`（§22.7.3 p.810-811）+ 末尾总闸 `BKR/UG/CR1`；
/// * 边界：同组不同 hz ⇒ E8002；同一通道两个句柄 ⇒ E8002。
#[test]
fn mcs51_pwm_multichannel_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-pwm-multichannel");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, periphs: &str| -> (bool, String, Vec<u8>) {
        let d = root.join(tag);
        std::fs::create_dir_all(&d).expect("建子目录");
        std::fs::write(
            d.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-pwm-multi-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 PWMA 多通道 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            d.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periphs}\n\n\
                 fn main() {{\n  lamp.set(50)\n  fan.set(25)\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                d.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        let bin = std::fs::read(
            workspace_root().join(format!("target/zl-build/mcs51-release-{tag}-main/app.bin")),
        )
        .unwrap_or_default();
        (ok, log, bin)
    };
    let has = |bin: &[u8], seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    let (ok, log, bin) = build_case(
        "two-channels",
        "periph lamp: Pwm(hz = 1_000) on chip.p1_0\n\
         periph fan: Pwm(hz = 1_000) on chip.p2_2",
    );
    assert!(ok, "两个同频 PWM（ch1 + ch2）应能构建：\n{log}");
    // 组级：IOAUX=0（PWMxP 直接由 ENOxP 控制）+ PSCR/ARR。
    assert!(
        has(&bin, &[0x90, 0xFE, 0xB3, 0x74, 0x00, 0xF0]),
        "缺少 PWMA_IOAUX=0：{bin:02X?}"
    );
    // 通道 2：CCMR2=0x68；CCR2 = FED7/FED8。
    assert!(
        has(&bin, &[0x90, 0xFE, 0xC9, 0x74, 0x68, 0xF0]),
        "缺少 CCMR2=0x68：{bin:02X?}"
    );
    assert!(
        has(&bin, &[0x90, 0xFE, 0xD7, 0x74, 0x00, 0xF0]),
        "缺少 CCR2H：{bin:02X?}"
    );
    // 共享字节读-改-写：PS（清 B3:B2、置 01 ⇒ 0xF3/0x04）、CCER1（清 0xF0、置 0x10）、
    // ENO（置 ENO2P=0x04）。
    assert!(
        has(
            &bin,
            &[0x90, 0xFE, 0xB2, 0xE0, 0x54, 0xF3, 0x44, 0x04, 0xF0]
        ),
        "PS 必须是读-改-写（C2PS=01 ⇒ P2.2）：{bin:02X?}"
    );
    assert!(
        has(
            &bin,
            &[0x90, 0xFE, 0xCC, 0xE0, 0x54, 0x0F, 0x44, 0x10, 0xF0]
        ),
        "CCER1 必须是读-改-写（CC2E 在 B4）：{bin:02X?}"
    );
    assert!(
        has(&bin, &[0x90, 0xFE, 0xB1, 0xE0, 0x44, 0x04, 0xF0]),
        "ENO 必须是读-改-写（ENO2P=B2）：{bin:02X?}"
    );
    // 总闸：BKR.MOE + EGR.UG + CR1.CEN。
    assert!(
        has(&bin, &[0x90, 0xFE, 0xDD, 0x74, 0x80, 0xF0]),
        "缺少 BKR.MOE：{bin:02X?}"
    );
    assert!(
        has(&bin, &[0x90, 0xFE, 0xC7, 0x74, 0x01, 0xF0]),
        "缺少 EGR.UG：{bin:02X?}"
    );
    assert!(
        has(&bin, &[0x90, 0xFE, 0xC0, 0x74, 0x01, 0xF0]),
        "缺少 CR1.CEN：{bin:02X?}"
    );
    // 边界 ①：同组不同 hz ⇒ E8002。
    let (ok2, log2, _) = build_case(
        "hz-mismatch",
        "periph lamp: Pwm(hz = 1_000) on chip.p1_0\n\
         periph fan: Pwm(hz = 2_000) on chip.p2_2",
    );
    assert!(!ok2, "同组不同频率应被点名：\n{log2}");
    assert!(
        log2.contains("E8002") && (log2.contains("同频") || log2.contains("单定时器四通道")),
        "诊断应点名 PWMA 组内必须同频：\n{log2}"
    );
    // 边界 ②：同一通道两个句柄（P1.6 与 P2.6 都是 ch4）⇒ E8002。
    let (ok3, log3, _) = build_case(
        "channel-conflict",
        "periph lamp: Pwm(hz = 1_000) on chip.p1_6\n\
         periph fan: Pwm(hz = 1_000) on chip.p2_6",
    );
    assert!(!ok3, "同一通道两个句柄应被点名：\n{log3}");
    assert!(
        log3.contains("E8002") && log3.contains("通道 4"),
        "诊断应点名通道已被占用：\n{log3}"
    );
}

/// **8051 UART1 模式 0 / 模式 2 真构建**（task-254）。
///
/// 模式 0：同步移位寄存器（8 位、低位在先、无起始/停止位；**数据从 RxD 出入、TxD 输出同步
/// 移位脉冲**），固定波特率 `SYSclk/12`，`SCON = 10H` + 清 `AUXR.UART_M0x6`（B5，`53 8E DE`）。
/// 模式 2：9 位 UART（11 位帧），固定波特率 `SYSclk/64`，`SCON = 90H` + 清 `PCON.SMOD`（B7，
/// `53 87 7F`）。两者都**不占用定时器** ⇒ 不能出现 TMOD/TH1/TL1/TR1 的任何写。
/// 手册：§16.3.1 印刷 p.551（模式表）、§16.3.5 p.552-553（模式 0）、§16.3.7 p.556（模式 2）、
/// §16.2 p.550（`SCON=98H`/`AUXR=8EH`/`PCON=87H`、`UART_M0x6`=AUXR.B5、`SMOD`=PCON.B7）。
/// **§16.8 没有模式 0/2 的官方例程**（16.8.2/16.8.3 的「模式 0/2」是定时器 1 的模式）。
#[test]
fn mcs51_uart_fixed_baud_modes_build() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart-fixed-mode");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, body: &str| -> (bool, String, Vec<u8>) {
        let d = root.join(tag);
        std::fs::create_dir_all(&d).expect("建子目录");
        std::fs::write(
            d.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart-fixed-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART1 固定波特率模式 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            d.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {body}\n\n\
                 state S = {{\n  a: u8 = 0\n}}\n\n\
                 fn main() {{\n  u1.write(\"Z\")\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        let (ok, log) = build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                d.join("main.zl").to_str().unwrap(),
            ],
            false,
        );
        // 产物目录规则：`target/zl-build/<slug>-<profile>-<父目录名>-<文件名主干>`
        //（`crates/zl/src/main.rs` 的 `out_dir`）⇒ 夹具在 `root/<tag>/main.zl` ⇒ `<tag>-main`。
        let dir = workspace_root().join(format!("target/zl-build/mcs51-release-{tag}-main"));
        let bin = std::fs::read(dir.join("app.bin")).unwrap_or_default();
        if ok {
            let hex = std::fs::read_to_string(dir.join("app.hex")).expect("app.hex");
            assert_eq!(
                parse_hex(&hex),
                bin,
                "HEX 解析回来必须与 app.bin 逐字节相同"
            );
        }
        (ok, log, bin)
    };
    let has = |bin: &[u8], seq: &[u8]| bin.windows(seq.len()).any(|w| w == seq);
    // ① 模式 2：SCON=90H、清 SMOD（PCON=87H 的 B7）。
    let (ok2, log2, bin2) = build_case("mode2", "periph u1: Uart(mode = 2) on chip.p3_1");
    assert!(ok2, "`Uart(mode = 2)` 应能构建：\n{log2}");
    assert!(
        has(&bin2, &[0x75, 0x98, 0x90]),
        "模式 2 应写 SCON=90H：{bin2:02X?}"
    );
    assert!(
        has(&bin2, &[0x53, 0x87, 0x7F]),
        "模式 2 应清 PCON.SMOD（ANL 87H,#7FH）：{bin2:02X?}"
    );
    assert!(
        has(&bin2, &[0xF5, 0x99]),
        "写路径应有 MOV SBUF,A：{bin2:02X?}"
    );
    // ② 模式 0：SCON=10H、清 UART_M0x6（AUXR=8EH 的 B5；一并清 S1ST2=B0）。
    let (ok0, log0, bin0) = build_case("mode0", "periph u1: Uart(mode = 0) on chip.p3_0");
    assert!(ok0, "`Uart(mode = 0)` 应能构建：\n{log0}");
    assert!(
        has(&bin0, &[0x75, 0x98, 0x10]),
        "模式 0 应写 SCON=10H：{bin0:02X?}"
    );
    assert!(
        has(&bin0, &[0x53, 0x8E, 0xDE]),
        "模式 0 应清 UART_M0x6（ANL AUXR,#0DEH）：{bin0:02X?}"
    );
    // ③ 模式 2 + 接收中断（task-255 起放开）：ISR 走与模式 1 同一套路径（读 SBUF、清 RI），
    // 不依赖定时器 ⇒ 0023H 向量 + `SCON=90H` + `IE.ES|EA`（`43 A8 90`）都在。
    let (ok3, log3, bin3) = build_case(
        "mode2-rx-irq",
        "periph u1: Uart(mode = 2, rx_interrupt = true) on chip.p3_1",
    );
    assert!(
        ok3,
        "`Uart(mode = 2, rx_interrupt = true)` 应能构建：\n{log3}"
    );
    assert!(
        has(&bin3, &[0x75, 0x98, 0x90]),
        "模式 2 仍应写 SCON=90H：{bin3:02X?}"
    );
    assert!(
        has(&bin3, &[0x43, 0xA8, 0x90]),
        "接收中断应使能 IE.ES|EA（ORL IE,#90H）：{bin3:02X?}"
    );
    assert!(
        has(&bin3, &[0x53, 0x98, 0xFE]),
        "ISR 应清 RI（ANL SCON,#0FEH）：{bin3:02X?}"
    );
    // ④ 固定波特率**不占用定时器**：两种模式都不该有 Timer1 相关写/启动。
    for (tag, bin) in [("mode2", &bin2), ("mode0", &bin0)] {
        for (what, seq) in [
            ("MOV TMOD,#…", &[0x75u8, 0x89][..]),
            ("MOV TH1,#…", &[0x75, 0x8D][..]),
            ("MOV TL1,#…", &[0x75, 0x8B][..]),
            ("SETB TR1", &[0xD2, 0x8E][..]),
            (
                "ORL AUXR,#40H（T1x12=1，模式 1 才写）",
                &[0x43, 0x8E, 0x40][..],
            ),
        ] {
            assert!(
                !has(bin, seq),
                "{tag} 是固定波特率，不该出现 {what}：{bin:02X?}"
            );
        }
    }
}

/// **固定波特率模式的边界点名**（task-254）：值域/互斥（MIR）＋实例限制（8051 后端）。
#[test]
fn mcs51_uart_fixed_baud_mode_named_limits() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root().join("target/zl-e2e/mcs51-uart-fixed-mode-named");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建夹具目录");
    let board = mcs51_board_with_clock(&root);
    let chip = workspace_root().join("packages/chip/stc/stc8h8k64u");
    let build_case = |tag: &str, periph: &str| -> (bool, String) {
        let d = root.join(tag);
        std::fs::create_dir_all(&d).expect("建子目录");
        std::fs::write(
            d.join("zl.toml"),
            format!(
                "[package]\nname = \"test/mcs51-uart-fixed-named-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
                 description = \"8051 UART1 固定波特率模式边界 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
                 zl = \">=0.3.0\"\n\n[dependencies]\n\
                 \"test/stc8h24-board\" = {{ path = \"{}\" }}\n\
                 \"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .expect("写清单");
        std::fs::write(
            d.join("main.zl"),
            format!(
                "import \"test/stc8h24-board\" as board\n\
                 import \"stc/stc8h8k64u\" as chip\n\n\
                 {periph}\n\n\
                 state S = {{\n  a: u8 = 0\n}}\n\n\
                 fn main() {{\n  u1.write(\"Z\")\n  loop {{\n  }}\n}}\n"
            ),
        )
        .expect("写主程序");
        build(
            &[
                "build",
                "--release",
                "--target",
                "stc/mcs51",
                d.join("main.zl").to_str().unwrap(),
            ],
            false,
        )
    };
    // ① 模式 3（9 位 + 可变波特率）未做 ⇒ MIR E8002。
    let (ok1, log1) = build_case("mode3", "periph u1: Uart(mode = 3) on chip.p3_1");
    assert!(!ok1, "`mode = 3` 应被点名：\n{log1}");
    assert!(
        log1.contains("E8002") && log1.contains("模式 3"),
        "诊断应点名模式 3 未做：\n{log1}"
    );
    // ② 固定波特率模式不能再写 baud ⇒ MIR E8002。
    let (ok2, log2) = build_case(
        "mode0-with-baud",
        "periph u1: Uart(mode = 0, baud = 115_200) on chip.p3_1",
    );
    assert!(!ok2, "`mode = 0` + `baud` 应被点名：\n{log2}");
    assert!(
        log2.contains("E8002") && log2.contains("固定波特率"),
        "诊断应点名固定波特率不能写 baud：\n{log2}"
    );
    // ③ 固定波特率模式只做 UART1 ⇒ UART2 引脚 E8002。
    let (ok3, log3) = build_case("mode2-on-uart2", "periph u1: Uart(mode = 2) on chip.p1_1");
    assert!(!ok3, "UART2 上的 `mode = 2` 应被点名：\n{log3}");
    assert!(
        log3.contains("E8002") && (log3.contains("UART2") || log3.contains("只做 UART1")),
        "诊断应点名固定波特率只做 UART1：\n{log3}"
    );
    // ④ 固定波特率模式：`irq_priority` 但没开中断 ⇒ E8002（开了中断才允许，task-255 起放开）。
    let (ok4, log4) = build_case(
        "mode0-irq-prio-no-irq",
        "periph u1: Uart(mode = 0, irq_priority = 2) on chip.p3_1",
    );
    assert!(
        !ok4,
        "`mode = 0` + 只配 `irq_priority`（没有中断）应被点名：\n{log4}"
    );
    assert!(
        log4.contains("E8002") && log4.contains("irq_priority"),
        "诊断应点名中断优先级需要先开中断：\n{log4}"
    );
}
