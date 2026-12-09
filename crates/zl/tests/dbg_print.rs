//! R13（`dbg.println` / `dbg.print_hex` / `dbg.dropped`）的**可执行验收**。
//!
//! 三条硬承诺，每条都在这里真跑一遍（不需要硬件、不需要仿真器）：
//! ① **逐字节**：宿主档经 `FakeUart` 产出 `t=1234` 加 **CRLF**（顺带把 G1 钉住：
//!    `write_line` 两档原先都没发行结束符）；覆盖 u64 / bool / hex 各一组；
//! ② **release 整段剔除**：`zl build --release` 的**生成 C** 与**真机档产物**
//!    （`app.sym` / `app.elf`）里都搜不到 dbg 代码，且体积比 debug 档小；
//! ③ **没有接收方时不阻塞**：脚本化"不交付字节"的假串口（`FakeUart(stall_tx = true)`）下，
//!    写路径按**有界超时**返回、丢弃计数递增、程序继续 —— 并用**墙钟上限**保护这条断言
//!    （无限等一个永不到来的 TXE 会让这条测试挂死，而不是变红）。
//!
//! 示例工程是 `examples/dbg-print`（它自带的 6 个 `test` 块覆盖计数与丢弃语义）。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// 这些测试真的调 C 编译器/链接器，而且产物目录是**同一个**（`target/zl-build/…`）——
/// 并行跑会互相盖掉对方的 `main.c`/`app`（实测：链接器报 `errno=17 File exists`）。
/// 与 `host_e2e.rs` 同一套做法：串行执行。
fn build_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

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

/// 在 `dir` 下跑 `zl …`，返回（成功?, stdout 原始字节, stderr 文本）。
fn run_bytes(dir: &Path, args: &[&str]) -> (bool, Vec<u8>, String) {
    let out = Command::new(zl())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    (
        out.status.success(),
        out.stdout,
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// 在 `dir` 下跑 `zl …`，带**墙钟上限**；超时就杀掉子进程并失败。
///
/// 第 ③ 条验收需要它：如果写路径变成"无限等 TXE"，进程会挂死 —— 门禁要的是**变红**，
/// 不是卡住整条流水线。
fn run_within(dir: &Path, args: &[&str], limit: Duration) -> (bool, Vec<u8>, String) {
    let mut child = Command::new(zl())
        .args(args)
        .current_dir(dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("启动 zl");
    let t0 = Instant::now();
    loop {
        match child.try_wait().expect("等待 zl") {
            Some(_) => break,
            None => {
                if t0.elapsed() > limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!(
                        "`zl {}` 超过 {:?} 还没返回（写路径没有界？）",
                        args.join(" "),
                        limit
                    );
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
    let out = child.wait_with_output().expect("收集 zl 输出");
    (
        out.status.success(),
        out.stdout,
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// 子序列查找（**逐字节**，不做字符串解码 —— 断言的就是原始字节）。
fn find_bytes(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn contains_bytes(hay: &[u8], needle: &[u8]) -> bool {
    find_bytes(hay, needle).is_some()
}

/// ① 宿主档逐字节：调试行原样写到 stdout，**含 CRLF**。
///
/// 断言的是**原始 stdout 字节**（不是字符串包含）：`\r\n` 少一个字节就红。
#[test]
fn host_debug_lines_are_byte_exact() {
    let _guard = build_lock();
    let root = workspace_root();
    // `--rebuild`：这条要的是**主循环**的输出（产物目录是共用的，上一次可能是
    // `zl test` 的 test 模式产物；不清缓存会复核到那份上）
    let (ok, stdout, stderr) = run_bytes(
        &root,
        &[
            "build",
            "--run",
            "--rebuild",
            "--ticks",
            "200",
            "examples/dbg-print/src/main.zl",
        ],
    );
    assert!(ok, "构建/运行失败：{}", String::from_utf8_lossy(&stdout));
    assert!(stderr.is_empty(), "不该有 stderr：{stderr}");

    // 多参数拼接（标签 + u64 + 标签 + u32）、CRLF 结尾
    for want in [
        &b"t=1234 lines=3\r\n"[..],
        // u8 → 2 位、u32 → 8 位、u64 → 16 位（宽度按值类型定）
        &b"a=0x00\r\n"[..],
        &b"b=0x00000abc\r\n"[..],
        &b"w=0x00000123456789ab\r\n"[..],
        // bool → true/false；i32 带负号
        &b"ok=true neg=-5\r\n"[..],
    ] {
        assert!(
            contains_bytes(&stdout, want),
            "stdout 里缺少逐字节序列 {:?}：\n{}",
            String::from_utf8_lossy(want),
            String::from_utf8_lossy(&stdout)
        );
    }
    // 行结束符必须是 CRLF：同一行**不能**只有 LF
    assert!(
        !contains_bytes(&stdout, b"t=1234 lines=3\n"),
        "行结束符必须是 CRLF（少了 \\r）：\n{:?}",
        String::from_utf8_lossy(&stdout)
    );
    // `every 100ms` 在 200 个节拍里跑 2 次（tick 0 与 100）⇒ 每个序列恰好出现 2 次
    //（把"确实成行刷出、每次任务恰好一行"钉住；多一次少一次都红）
    for want in [
        &b"t=1234 lines=3\r\n"[..],
        &b"a=0x00\r\n"[..],
        &b"b=0x00000abc\r\n"[..],
        &b"w=0x00000123456789ab\r\n"[..],
        &b"ok=true neg=-5\r\n"[..],
    ] {
        let hits = stdout.windows(want.len()).filter(|w| *w == want).count();
        assert_eq!(
            hits,
            2,
            "{:?} 应当恰好出现 2 次（200 个节拍 / every 100ms）：\n{:?}",
            String::from_utf8_lossy(want),
            String::from_utf8_lossy(&stdout)
        );
    }
}

/// ① + ③ 的 ZL 层：示例自带的 6 个 `test` 块（计数 / CRLF 字节数 / 丢弃 / 程序继续）。
#[test]
fn example_asserts_byte_counts_and_drops() {
    let _guard = build_lock();
    let root = workspace_root();
    let (ok, stdout, stderr) = run_bytes(&root, &["test", "examples/dbg-print/src/main.zl"]);
    let text = format!("{}{}", String::from_utf8_lossy(&stdout), stderr.clone());
    assert!(ok, "示例测试应当全过：{text}");
    assert!(text.contains("全部 6 个测试通过"), "应有 6 条测试：{text}");
    // 关键断言名必须在输出里（否则"测试通过"可能是别的测试）
    for name in [
        "println：多参数拼接、行尾 CRLF（逐字节计数）",
        "println：u64 十进制走完整 64 位（2^32 不是 0）",
        "print_hex：宽度按值类型定（u8 2 位 / u32 8 位 / u64 16 位）",
        "没有接收方：写路径按有界超时返回、丢弃计数递增、程序继续",
    ] {
        assert!(text.contains(name), "应包含断言「{name}」：{text}");
    }
}

/// ③ **没有接收方也绝不阻塞**：脚本化"不交付字节"的假串口下，写路径按有界超时返回。
///
/// 为什么用墙钟上限：实现若退化成"无限等 TXE"，这里会**超时变红**而不是把流水线挂死。
/// 200 行 × 每行 256 轮重试在宿主上应当是**毫秒级**；给 20 s 的宽松上限足够稳定。
#[test]
fn a_stalled_sink_does_not_block_the_loop() {
    let _guard = build_lock();
    let root = workspace_root();
    let scratch = root.join("target/zl-e2e/dbg-print-stall");
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(scratch.join("src")).expect("建临时工程");
    std::fs::write(
        scratch.join("zl.toml"),
        format!(
            "[package]\nname = \"dbg-stall\"\nversion = \"0.0.0\"\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写清单");
    // 200 行"没人收"的调试打印：整行丢弃 + 计数，程序必须继续往下跑
    std::fs::write(
        scratch.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph console: Uart(baud = 115_200) on chip.pa9\n\
         periph dbg: Dbg on console\n\n\
         state S = { marker: u32 = 0 }\n\n\
         fn marker() -> u32 {\n  state.marker\n}\n\n\
         test \"没有接收方：200 行全部丢弃、计数递增、程序继续\" {\n  \
           bind console = FakeUart(stall_tx = true)\n  \
           for i in 0u32..200u32 {\n    dbg.println(\"丢了 \", i)\n  }\n  \
           assert dbg.dropped() == 200u32\n  \
           assert console.bytes() == 0u32\n  \
           state.marker = 1u32\n  \
           assert marker() == 1u32\n}\n",
    )
    .expect("写源码");

    let (ok, stdout, stderr) =
        run_within(&scratch, &["test", "src/main.zl"], Duration::from_secs(20));
    let text = format!("{}{}", String::from_utf8_lossy(&stdout), stderr.clone());
    assert!(ok, "有界超时路径应当通过：{text}");
    assert!(text.contains("全部 1 个测试通过"), "应有 1 条测试：{text}");
}

/// ② **release 整段剔除**：生成 C 与真机档产物里都搜不到 dbg 代码，且体积更小。
///
/// 四段证据一起给（少任何一段都可能是"看起来剔除了"）：
///  · debug 的生成 C **有** `zl_dbg_*`（说明断言不是在空气上）；
///  · release 的生成 C **没有** `zl_dbg` / `ZL_PERIPH_dbg`；
///  · release 的 `app.sym` / `app.elf` **没有** dbg 符号；
///  · release 的 `app.bin` 比 debug 的小（体积辅助）。
#[test]
fn release_build_carries_no_debug_code() {
    let _guard = build_lock();
    let root = workspace_root();
    let scratch = root.join("target/zl-e2e/dbg-print-release");
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).expect("建临时目录");
    let file = "examples/dbg-print/src/main.zl";

    // 生成 C：debug 有、release 没有
    let dbg_c = scratch.join("debug.c");
    let rel_c = scratch.join("release.c");
    for (out, release) in [(&dbg_c, false), (&rel_c, true)] {
        let mut args = vec!["build", "--emit-c", out.to_str().unwrap(), "--ticks", "100"];
        if release {
            args.push("--release");
        }
        args.push(file);
        let (ok, stdout, stderr) = run_bytes(&root, &args);
        assert!(
            ok,
            "构建失败（release={release}）：{}{}",
            String::from_utf8_lossy(&stdout),
            stderr
        );
    }
    let dbg_src = std::fs::read_to_string(&dbg_c).expect("读 debug.c");
    let rel_src = std::fs::read_to_string(&rel_c).expect("读 release.c");
    assert!(
        dbg_src.contains("zl_dbg_bytes"),
        "debug 档的生成 C 里应当有调试打印（否则下面的断言在空气上）"
    );
    for needle in ["zl_dbg", "ZL_PERIPH_dbg", "dbg.println"] {
        assert!(
            !rel_src.contains(needle),
            "release 的生成 C 里不该出现 `{needle}`"
        );
    }

    // 真机档产物：debug 有 dbg 符号、release 一个都没有；体积也更小
    let mut bins: Vec<u64> = Vec::new();
    let mut syms: Vec<(bool, String)> = Vec::new();
    for (tag, release) in [("debug", false), ("release", true)] {
        let dir = scratch.join(tag);
        std::fs::create_dir_all(&dir).expect("建产物目录");
        let elf = dir.join("app.elf");
        let mut args = vec![
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--out",
            elf.to_str().unwrap(),
        ];
        if release {
            args.push("--release");
        }
        args.push(file);
        let (ok, stdout, stderr) = run_bytes(&root, &args);
        assert!(
            ok,
            "{tag} 真机档构建失败：{}{}",
            String::from_utf8_lossy(&stdout),
            stderr
        );
        let sym = std::fs::read_to_string(dir.join("app.sym")).expect("读 app.sym");
        let elf_bytes = std::fs::read(&elf).expect("读 app.elf");
        let bin = std::fs::metadata(dir.join("app.bin"))
            .expect("app.bin")
            .len();
        bins.push(bin);
        if release {
            assert!(
                !sym.contains("zl_dbg"),
                "release 的 app.sym 不该有 dbg 符号：\n{sym}"
            );
            assert!(
                !contains_bytes(&elf_bytes, b"zl_dbg"),
                "release 的 ELF 里不该有 `zl_dbg`（符号名/字符串表）"
            );
        } else {
            assert!(
                sym.contains("zl_dbg"),
                "debug 的 app.sym 里应当有调试打印符号（否则产物侧断言在空气上）：\n{sym}"
            );
        }
        syms.push((release, sym));
    }
    let _ = &syms;
    assert!(
        bins[1] < bins[0],
        "release 的 app.bin 应当比 debug 小（debug {} B / release {} B）",
        bins[0],
        bins[1]
    );
}

/// ④ **档位差别**：debug 档里 `dbg.*` 的实参**照常全量检查**（`zl check` 与 `zl build`
/// 结论一致 —— 编辑器和构建不会各说一套），release 档里整段剔除、**不查**未解析名
/// （那些名字可能只为调试存在）。
///
/// 这条钉的是 R13 审计里"`HIR` 的 `debug` 字段从未被读"那个真问题：
/// 以前 `zl check` 说"无问题"、`zl build` 却报 `E8002`（误导性的码），
/// 而 release 又必须不报 —— 三个结论只能由**一个**开关给。
#[test]
fn debug_checks_dbg_args_while_release_trims_them() {
    let _guard = build_lock();
    let root = workspace_root();
    let scratch = root.join("target/zl-e2e/dbg-print-args");
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(scratch.join("src")).expect("建临时工程");
    std::fs::write(
        scratch.join("zl.toml"),
        format!(
            "[package]\nname = \"dbg-args\"\nversion = \"0.0.0\"\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        scratch.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph console: Uart(baud = 115_200) on chip.pa9\n\
         periph dbg: Dbg on console\n\n\
         every 100ms {\n  dbg.println(\"t=\", nosuchvalue)\n}\n",
    )
    .expect("写源码");

    // debug 档：`zl check` 与 `zl build` 都报同一个未解析名
    for args in [
        vec!["check", "src/main.zl"],
        vec!["build", "--emit-c", "debug.c", "src/main.zl"],
    ] {
        let (ok, stdout, stderr) = run_bytes(&scratch, &args);
        let text = format!("{}{}", String::from_utf8_lossy(&stdout), stderr);
        assert!(!ok, "debug 档应当报未解析名（{}）：{text}", args.join(" "));
        assert!(
            text.contains("error[E2001]") && text.contains("nosuchvalue"),
            "应当是 E2001 且点名 `nosuchvalue`（{}）：{text}",
            args.join(" ")
        );
    }

    // release 档：整段剔除 ⇒ 不查那个名字，生成的 C 里也没有调试打印
    let (ok, stdout, stderr) = run_bytes(
        &scratch,
        &["build", "--release", "--emit-c", "release.c", "src/main.zl"],
    );
    let text = format!("{}{}", String::from_utf8_lossy(&stdout), stderr);
    assert!(ok, "release 档应当通过（整段剔除）：{text}");
    let src = std::fs::read_to_string(scratch.join("release.c")).expect("读 release.c");
    assert!(
        !src.contains("zl_dbg"),
        "release 的 C 里不该有调试打印：\n{src}"
    );
}

/// ③ **字符串转义**：按 `spec/syntax.md` §1.2 的转义表在 **MIR 侧解码**，cgen 再把每个字节
/// 写成**三位八进制**（不用 C 的 `\x` —— 它是**贪婪**的：`"\x41B"` 会被并成 `0x41B` 再截断）。
///
/// 两段证据一起给（少任何一段都可能是"看起来对了"）：
///  · 宿主 stdout 的**原始字节**：`\t \r \\ \" \x41 \u{4e2d} \0` 七个转义各落成一个/多个字节
///    （含 `\0` ⇒ 只能按字节比，不能按字符串比；旧实现会把 `\x41` 原样打印成四个字符）；
///  · 生成的 C 里的**字面量文本**：是八进制、且**不含** `\x41`。
#[test]
fn string_escapes_are_decoded_then_re_encoded_byte_by_byte() {
    let _guard = build_lock();
    let root = workspace_root();
    let scratch = root.join("target/zl-e2e/dbg-print-escapes");
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(scratch.join("src")).expect("建临时工程");
    std::fs::write(
        scratch.join("zl.toml"),
        format!(
            "[package]\nname = \"dbg-escapes\"\nversion = \"0.0.0\"\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写清单");
    // 一行里把转义表走一遍。`\0` 让长度断言同时证明"带长度交出去、不被 C 字符串截断"。
    std::fs::write(
        scratch.join("src/main.zl"),
        r#"import "st/stm32f103c8t6" as chip

periph console: Uart(baud = 115_200) on chip.pa9
periph dbg: Dbg on console

// 任务体才会进生成的 C（`test` 块只在 `zl test` 的产物里）——`--emit-c` 那段断言用它
every 100ms {
  dbg.println("e[\t][\r][\\][\"][\x41][\u{4e2d}][\0]z")
}

test "转义表：\t \r \\ \" \x41 \u{4e2d} \0" {
  bind console = FakeUart()
  dbg.println("e[\t][\r][\\][\"][\x41][\u{4e2d}][\0]z")
  assert console.bytes() == 27u32
}
"#,
    )
    .expect("写源码");

    let (ok, stdout, stderr) = run_bytes(&scratch, &["test", "src/main.zl"]);
    let text = format!("{}{}", String::from_utf8_lossy(&stdout), stderr);
    assert!(ok, "转义用例应当通过：{text}");
    assert!(
        text.contains("全部 1 个测试通过"),
        "应有 1 条测试通过：{text}"
    );

    // 逐字节期望：e[ +TAB +][ +CR +][ +\ +][ +" +][ +A +][ +中(UTF-8) +][ +NUL +]z +CRLF
    let mut want: Vec<u8> = Vec::new();
    want.extend_from_slice(b"e[\t][\r][\\][\"][A][");
    want.extend_from_slice("\u{4e2d}".as_bytes());
    want.extend_from_slice(b"][\0]z\r\n");
    assert_eq!(
        want.len(),
        27,
        "期望字节数自检（应与 ZL 里的 console.bytes() 一致）"
    );
    assert!(
        contains_bytes(&stdout, &want),
        "stdout 里缺少逐字节的转义结果：\n期望 {:?}\n实际 {:?}",
        want,
        stdout
    );

    // 生成的 C：八进制逐字节、无 `\x`（C 的 `\x` 贪婪，会静默并掉后面的十六进制字符）
    let cfile = scratch.join("escape.c");
    let (ok, out, err) = run_bytes(&scratch, &["build", "--emit-c", "escape.c", "src/main.zl"]);
    assert!(ok, "emit-c 失败：{}{}", String::from_utf8_lossy(&out), err);
    let csrc = std::fs::read_to_string(&cfile).expect("读生成的 C");
    let want_lit = r#"e[\011][\015][\\][\"][A][\344\270\255][\000]z"#;
    assert!(
        csrc.contains(want_lit),
        "生成的 C 里应有八进制逐字节字面量 {want_lit}：\n{csrc}"
    );
    assert!(
        !csrc.contains(r"\x41"),
        "生成的 C 里不该出现 `\\x41`（C 的 \\x 贪婪）：\n{csrc}"
    );
}

/// **G1**（`spec/stdlib.md` §2.3）：`write_line` 在**两档**都补 `\r\n`。
///
/// 断言分两段，都是可执行的（真机档**没有硬件** ⇒ 只能断言编进固件的那份运行时）：
///  · 宿主档**数字节**：`write_line("AT")`（2 字节）落下 `bytes() == 4`（+CRLF 2 字节）；
///  · 真机档：生成的 C **真的调** `zl_uart_write_line`，而从构建目录读回来的
///    `zl_rt_bare.c`（就是编进固件的那一份）里同一个函数发的是同样的两字节。
/// **未验证**：真板串口线上的实际波形（没有开发板 / USB-TTL）。
#[test]
fn write_line_appends_crlf_in_both_profiles() {
    let _guard = build_lock();
    let root = workspace_root();
    let scratch = root.join("target/zl-e2e/dbg-print-write-line");
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(scratch.join("src")).expect("建临时工程");
    std::fs::write(
        scratch.join("zl.toml"),
        format!(
            "[package]\nname = \"dbg-write-line\"\nversion = \"0.0.0\"\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        scratch.join("src/main.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph console: Uart(baud = 115_200) on chip.pa9\n\n\
         // 真机档的路径：任务体才会进生成的 C（`test` 块只在 `zl test` 的产物里）\n\
         every 100ms {\n  console.write_line([65u8, 84u8])\n}\n\n\
         test \"write_line：2 字节 + CRLF\" {\n  \
           bind console = FakeUart()\n  \
           console.write_line([65u8, 84u8])\n  \
           assert console.bytes() == 4u32\n}\n",
    )
    .expect("写源码");

    let (ok, stdout, stderr) = run_bytes(&scratch, &["test", "src/main.zl"]);
    let text = format!("{}{}", String::from_utf8_lossy(&stdout), stderr);
    assert!(ok, "宿主档 `write_line` 应真的补 CRLF（4 字节）：{text}");

    let (ok, out, err) = run_bytes(
        &scratch,
        &["build", "--target", "thumbv7m-none-eabi", "src/main.zl"],
    );
    assert!(
        ok,
        "真机档构建失败：{}{}",
        String::from_utf8_lossy(&out),
        err
    );
    let build = scratch.join("target/zl-build/thumbv7m-debug-src-main");
    let csrc = std::fs::read_to_string(build.join("main.c")).expect("读真机档生成的 C");
    assert!(
        csrc.contains("zl_uart_write_line("),
        "生成的 C 应调用 `zl_uart_write_line`（否则这条断言是空的）：\n{csrc}"
    );
    let rt =
        std::fs::read_to_string(build.join("zl_rt_bare.c")).expect("读编进固件的 zl_rt_bare.c");
    let tail = rt
        .split("void zl_uart_write_line(")
        .nth(1)
        .expect("zl_rt_bare.c 里应有 zl_uart_write_line");
    let body = &tail[..tail.find("\n}").unwrap_or(tail.len())];
    assert!(
        body.contains(r"'\r'") && body.contains(r"'\n'"),
        "真机档 `zl_uart_write_line` 应写 CRLF：\n{body}"
    );
    assert!(
        body.contains("zl_uart_write(h, crlf, 2u)"),
        "真机档的 CRLF 必须真的发出去（不是只定义了一个常量）：\n{body}"
    );
}
