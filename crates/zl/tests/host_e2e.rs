//! 端到端：源码 → C → 宿主可执行 → 运行 → 断言行为。
//!
//! 这是 P1b 最重要的回归：**不依赖交叉工具链**就能验证整条流水线。
//! 若本机没有 C 编译器则跳过（不把环境缺失当成失败）。

use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, MutexGuard, OnceLock};

mod common;

/// 端到端测试会真的调 C 编译器/链接器：串行执行，避免大量进程并发导致失败。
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

fn cc_available() -> bool {
    Command::new("cc")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[test]
fn blink_example_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`，无法验证宿主闭环");
        return;
    }
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-blink_example_runs_on_host");
    let _guard = build_lock();
    let zl = env!("CARGO_BIN_EXE_zl");
    let out = Command::new(zl)
        .args([
            "build",
            "--run",
            "--ticks",
            "1000",
            "examples/blink/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    // 1000 个 1ms 节拍、100ms 周期 → 10 次任务；模拟光照序列使 LED 恰好切换 4 次
    for want in [
        "zl: ticks=1000",
        "zl: gpio[0] writes=10 transitions=4 last=0",
        "zl: adc[1] reads=10",
        "zl: pwm[2] writes=10 last=0",
    ] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
}

/// 联合 + `match` 的端到端：模拟输入每 4 次给一次 NoData，两个分支都会被走到。
#[test]
fn street_light_example_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`，无法验证宿主闭环");
        return;
    }
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-street_light_example_runs_on_host");
    let _guard = build_lock();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--run",
            "--ticks",
            "1000",
            "examples/street-light/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    for want in [
        "zl: ticks=1000",
        "zl: gpio[0] writes=10 transitions=3 last=1",
        "zl: adc[1] reads=10",
        "zl: pwm[2] writes=10 last=100",
    ] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
}

/// 中断 + 临界区：`--irq` 按脚本注入，ISR 在临界区里累加状态。
#[test]
fn interrupt_counter_example_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-interrupt_counter_example_runs_on_host");
    let _guard = build_lock();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--run",
            "--ticks",
            "1000",
            "--irq",
            "EXTI0@250ms",
            "examples/interrupt-counter/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    for want in [
        "zl: state presses=4 seen=4 level=100",
        "zl: irq[0] raises=4 deferred=0",
        "zl: critical sections=4",
        "zl: gpio[0] writes=10 transitions=3 last=1",
        "zl: pwm[1] writes=10 last=100",
    ] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
}

/// `on stall(state.f, T)`：字段超时不变即触发。
#[test]
fn stall_watchdog_example_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-stall_watchdog_example_runs_on_host");
    let _guard = build_lock();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--run",
            "--ticks",
            "2000",
            "examples/stall-watchdog/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    for want in [
        "zl: state beat=3 resets=1",
        "zl: gpio[0] writes=1 transitions=1 last=1",
    ] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
}

/// `--irq` 指到未声明的中断 → 用法错误（不生成代码）。
#[test]
fn unknown_irq_is_a_usage_error() {
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-unknown_irq_is_a_usage_error");
    let _guard = build_lock();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--irq",
            "NOPE@10ms",
            "examples/interrupt-counter/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("未声明的中断 `NOPE`"), "{stderr}");
    assert!(stderr.contains("EXTI0"), "应列出已声明的中断：{stderr}");
}

/// `after D`：一次性任务，相对启动时刻触发一次。
#[test]
fn after_oneshot_example_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-after_oneshot_example_runs_on_host");
    let _guard = build_lock();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "examples/after-oneshot/main.zl"])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}");
    for want in [
        "zl: state stage=5",
        "zl: gpio[0] writes=1 transitions=1 last=1",
    ] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
}

/// 不变式运行期检查：debug 档违反即 trap（退出码 3）；release 档不做检查。
#[test]
fn invariant_check_traps_in_debug_only() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let root = workspace_root();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-invariant_check_traps_in_debug_only");
    let _guard = build_lock();
    let dir = root.join("target/zl-e2e");
    std::fs::create_dir_all(&dir).expect("创建临时目录");
    let src = dir.join("inv.zl");
    std::fs::write(
        &src,
        "type Phase = Red | Green\n\nstate S = {\n  phase: Phase = Red\n} invariant phase != Green\n\nevery 100ms {\n  state.phase = Green\n}\n",
    )
    .expect("写临时源文件");
    let path = bad_path_str(&src);
    let debug = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", path])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    assert_eq!(debug.status.code(), Some(3), "debug 档应 trap");
    let stderr = String::from_utf8_lossy(&debug.stderr);
    assert!(
        stderr.contains("invariant 失败 #1: phase != Green"),
        "{stderr}"
    );
    let release = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "--release", path])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    assert!(release.status.success(), "release 档不做运行期检查");
}

/// 数组 + `in`/`inout` 切片：取行进定长缓冲再整段回发。
#[test]
fn uart_line_example_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-uart_line_example_runs_on_host");
    let _guard = build_lock();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "examples/uart-line/main.zl"])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    for want in [
        // 行按时间到达（每 250ms 一行）→ 1000ms 内 4 行；10 次取行里 4 次成功 × 8 字节 = 32
        "zl: state buf[16]=65 lines=10 got=10 len=32 flushes=10",
        "zl: uart[0] bytes=160 frames=10",
        "zl: uart[0] lines=10",
        "zl: gpio[1] writes=10 transitions=8 last=0",
    ] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
}

/// 下标赋值（常量与动态下标）在宿主上可运行且数值可验。
#[test]
fn indexed_assignment_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let root = workspace_root();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-indexed_assignment_runs_on_host");
    let _guard = build_lock();
    let dir = root.join("target/zl-e2e");
    std::fs::create_dir_all(&dir).expect("创建临时目录");
    let src = dir.join("idx.zl");
    std::fs::write(
        &src,
        "state S = {\n  buf: u8[4] = 0\n  i: u16 = 0\n  sum: u16 = 0\n}\n\nevery 100ms {\n  state.buf[0] = 7\n  state.i = state.i +% 1\n  state.buf[state.i] = state.buf[0]\n  state.sum = state.sum +% (state.buf[state.i] as u16)\n}\n",
    )
    .expect("写临时源文件");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "--ticks", "300", bad_path_str(&src)])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    // 3 次任务：每次 buf[0]=7，逐个写入并累加 → sum = 7+7+7 = 21
    assert!(
        stdout.contains("zl: state buf[4]=7 i=3 sum=21"),
        "输出不符合预期：\n{stdout}"
    );
}

/// `on <外设>.<事件>`：UART 行到达时在 main 上下文触发处理器。
#[test]
fn uart_event_example_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-uart_event_example_runs_on_host");
    let _guard = build_lock();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "examples/uart-event/main.zl"])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    for want in [
        // 1000ms / 250ms = 4 次到达 → 处理器跑 4 次；处理器 toggle + 任务 set(false) 共 6 次写
        "zl: state lines=4 toggles=4",
        "zl: gpio[1] writes=6 transitions=5 last=1",
    ] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
}

/// 内建联合返回类型：`u16 | Empty`（裸绑定）与 `u8 | Empty`、`Ok | Timeout`。
#[test]
fn builtin_union_returns_run_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let root = workspace_root();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-builtin_union_returns_run_on_host");
    let _guard = build_lock();
    let dir = root.join("target/zl-e2e");
    std::fs::create_dir_all(&dir).expect("创建临时目录");
    let src = dir.join("unions.zl");
    // 单文件工程**没有包**可以 `on` 绑定：`on board.usart1` 这种写法在这里解析不到，
    // 现在会被点名 `E2001`（以前是静默不绑定）。这条测试验的是内建联合返回类型，
    // 引脚与它无关，所以 Uart 不写 `on`（总线性外设本来就可以不绑脚）。
    std::fs::write(
        &src,
        "periph console: Uart(baud = 115_200)\n\nstate S = {\n  buf: u8[16] = 0\n  last: u8 = 0\n  n: u16 = 0\n  flushed: u16 = 0\n}\n\nevery 100ms {\n  state.last = match console.read() {\n    b => b\n    Empty => 0\n  }\n  state.n = match console.take_line(inout state.buf) {\n    got => got\n    Empty => 0\n  }\n  match console.flush(10ms) {\n    Ok => state.flushed = state.flushed +% 1\n    Timeout => state.flushed = state.flushed\n  }\n}\n",
    )
    .expect("写临时源文件");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "--ticks", "600", bad_path_str(&src)])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    // 6 次任务；read 在 take_line 之前 → 第 6 次读到 'G'(71)；flush 全 Ok → 6
    for want in [
        "zl: state buf[16]=65 last=71 n=8 flushed=6",
        "zl: uart[0] reads=6",
        "zl: uart[0] flushes=6",
    ] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
}

/// 多文件包：应用包 + 两个本地依赖包（`zl.toml` 的 path 依赖），跨模块调用 `pub` 函数/常量/类型。
#[test]
fn two_packages_example_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-two_packages_example_runs_on_host");
    let _guard = build_lock();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "examples/two-packages/src/main.zl"])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    for want in [
        // raw: 30 → 每次 +2 共 10 次 = 50；adjusted = clamp(raw*2+5, ≤100) → 100
        "zl: state raw=50 adjusted=100 level.tag=2",
        // 依赖包的外设是绑定能力，不占运行时句柄：应用的外设是 0/1
        "zl: gpio[0] writes=10 transitions=1 last=1",
        "zl: pwm[1] writes=10 last=100",
    ] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
}

/// 真机档：clang 交叉编译 → 自研 ELF 检查 → 资源报告（Flash/RAM/栈上界）。
///
/// 本机没有 ELF 链接器，因此验证到"目标文件 + 资源报告"为止；
/// 报告里必须出现向量表/复位入口符号与芯片容量占比。
#[test]
fn real_target_build_reports_resources() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-real_target_build_reports_resources");
    let _guard = build_lock();
    // 先建一次：`zl build` 的资源报告在**链接之前**算（`bare_report` 的 `linked` 判据是
    // "`app.elf` 与 `app.bin` 在不在"），所以**首次**构建打的是"按目标文件汇总"的上界，
    // 要点出下面这条 `镜像：Flash …` 就必须先有一份链接产物落盘。
    // X1 之前这里靠的是全仓库共享的 `target/zl-build/thumbv7m-debug-blink-main`
    // 早已被别的测试建好 —— 那是**测试之间的隐性依赖**（单跑这个测试时也能红）。
    let _primed = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "examples/blink/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("预热构建：运行 zl build");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "examples/blink/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "真机档构建失败：{stdout}\n{stderr}");
    let dir = wd.join("target/zl-build/thumbv7m-debug-blink-main");
    for want in [
        // 目标行要报**实际用的**指令集（三元组 + 包名 + 核心名）—— 曾经写死 thumbv7m，
        // 于是 `--target zhul/cortex-m4f` 的构建也印 thumbv7m（编译对、报告错）
        "目标：thumbv7m-none-eabi（zhul/cortex-m3，cortex-m3）",
        "（芯片：st/stm32f103c8t6）",
        "Flash ",
        "/65536 B",
        "/20480 B",
        ".isr_vector",
        // 报告现在是**链接产物**的口径（`app.elf` 的段 + `app.bin` 的长度），
        // 而链接脚本把 `*(.text*)` 收进一个 `.text` ⇒ 逐函数的 `.text.<名字>` 明细
        // 只存在于"按目标文件汇总"那种口径里。所以这里查 `.text` 段本身，
        // "函数真的编出来了"由下面读 ELF 符号表断言（那比字符串匹配更硬）。
        ".text",
        ".bss",
    ] {
        assert!(stdout.contains(want), "报告缺少 `{want}`：\n{stdout}");
    }
    // 摘要里的 Flash 数字必须就是**交付镜像**的字节数（以前是"目标文件段大小之和"，
    // 那是上界：`--gc-sections` 之后实际会小一截 —— 实测 blink 上差 1 KB 以上）
    let bin_now = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
    let line = stdout
        .lines()
        .find(|l| l.starts_with("镜像：Flash "))
        .unwrap_or_else(|| panic!("报告里应有 `镜像：Flash N/… B`（链接产物口径）：\n{stdout}"));
    let n: u32 = line
        .trim_start_matches("镜像：Flash ")
        .split('/')
        .next()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0);
    assert_eq!(
        n,
        bin_now.len() as u32,
        "报告的 Flash 占用应等于 app.bin 的字节数：{line}"
    );
    // 被报告点名的符号必须在**链接产物**的符号表里（那是"真的编进去了"的硬判据）
    let elf_now = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    let syms = zl_link::parse_elf(&elf_now).expect("解析 app.elf");
    for want in ["Reset_Handler", "zl_main", "SysTick_Handler"] {
        assert!(
            syms.symbols.contains_key(want),
            "链接产物的符号表里缺少 `{want}`"
        );
    }
    // 有链接器时应链接出 .elf/.bin，并校验向量表；没有链接器时只到目标文件
    let linked = stdout.contains("已链接");
    if linked {
        assert!(
            stdout.contains("向量表：@0x08000000 SP=0x20005000"),
            "链接报告缺少向量表校验：\n{stdout}"
        );
        let elf_path = dir.join("app.elf");
        let bin_path = dir.join("app.bin");
        assert!(elf_path.exists(), "缺少 app.elf");
        let bin = std::fs::read(&bin_path).expect("读 app.bin");
        assert!(bin.len() > 256, "Flash 镜像太小：{}", bin.len());
        // .bin 的首 8 字节就是向量表前两项：初始栈顶 + 复位入口（Thumb 位置 1）
        let sp = u32::from_le_bytes([bin[0], bin[1], bin[2], bin[3]]);
        let reset = u32::from_le_bytes([bin[4], bin[5], bin[6], bin[7]]);
        assert_eq!(sp, 0x2000_5000, "初始栈顶应为 RAM 末尾");
        assert_eq!(reset & 1, 1, "复位入口应带 Thumb 位");
        assert!(
            (0x0800_0000..0x0801_0000).contains(&(reset & !1)),
            "复位入口应在 Flash 内：0x{reset:08X}"
        );
        // ELF 入口同样是复位入口
        let elf = std::fs::read(&elf_path).expect("读 app.elf");
        assert_eq!(zl_link::entry_point(&elf).map(|e| e & !1), Some(reset & !1));
    } else {
        eprintln!("本机没有 ELF 链接器，跳过链接与向量表断言");
    }
    // 时钟：板级包声明（HSE 8MHz → 72MHz）必须真的编入代码，而不是被条件编译掉
    let rt_obj = std::fs::read(dir.join("zl_rt_bare.c.o")).expect("读运行时目标文件");
    let rt = zl_link::parse_elf(&rt_obj).expect("解析运行时 ELF");
    let clock = rt
        .sections
        .iter()
        .find(|s| s.name == ".text.zl_clock_init")
        .expect("缺少 .text.zl_clock_init（时钟初始化没编进去）");
    assert!(clock.size > 32, "时钟初始化是空函数：{} 字节", clock.size);
    // 真寄存器：生成的代码里有引脚描述符 + 芯片包寄存器层 + 单次置位/清位
    let main_c = std::fs::read_to_string(dir.join("main.c")).expect("读 main.c");
    for want in [
        "#include \"drivers.h\"", // 驱动层（含生成的 registers.h）
        "static const zl_rt_pin zl_pins[]",
        "{ 2u, 13u, 1u }, /* led（低电平有效） */", // board.led1 → chip.pc13
        "zl_rt_set_gpio_hook(zl_gpio_hook)",
        "zl_gpio_write_pin(zl_pins[h].port, zl_pins[h].bit",
        "zl_pins_init();",
    ] {
        assert!(main_c.contains(want), "生成的 C 缺少 `{want}`");
    }
    assert!(
        !main_c.contains("gpio_writes[h]++"),
        "真机档不应退化成计数桩"
    );
    // PWM：频率表 + 写钩子 + 初始化（blink 里有 `Pwm(hz = 1_000)`）
    for want in [
        "static const u32 zl_pwm_hz[]",
        "1000u, /* lamp */",
        "zl_rt_set_pwm_hook(zl_pwm_hook)",
        "zl_pwm_write_pin(zl_pins[h].port, zl_pins[h].bit, zl_pwm_hz[h], percent)",
        "zl_pwm_pins_init();",
    ] {
        assert!(main_c.contains(want), "生成的 C 缺少 `{want}`");
    }
    // ADC：种类标志 + 读钩子（blink 里有 `AnalogIn`）
    for want in [
        "static const u8 zl_kind_flags[]",
        "#define ZL_KIND_ADC 2u",
        "zl_rt_set_analog_hook(zl_adc_hook);",
        "return zl_adc_read_pin(zl_pins[h].port, zl_pins[h].bit);",
    ] {
        assert!(main_c.contains(want), "生成的 C 缺少 `{want}`");
    }
    // 定时器寄存器层必须真的进了镜像（PWM 描述表里的 TIM 基址在 Flash 常量里）
    if linked {
        let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
        let has = |v: u32| {
            bin.windows(4)
                .any(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]) == v)
        };
        assert!(has(0x4000_0000), "镜像里没有 TIM2 基址（PWM 表没进 Flash）");
        assert!(has(0x4000_0400), "镜像里没有 TIM3 基址");
    }
    // 目标文件确实产出
    for f in [
        "main.c.o",
        "zl_rt_bare.c.o",
        "startup_stm32f103.c.o",
        "registers.c.o",
    ] {
        assert!(dir.join(f).exists(), "缺少目标文件 {f}");
    }
    // 向量表符号在 ELF 符号表里（zl-link 自己解析出来的）
    let obj = std::fs::read(dir.join("startup_stm32f103.c.o")).expect("读目标文件");
    let parsed = zl_link::parse_elf(&obj).expect("解析 ELF");
    // 外设中断不再"一个名字一个槽位"：所有外设槽位共用一个入口
    // （`zl_irq_dispatch_generic` 读 `ICSR.VECTACTIVE` 再分发）—— 见该文件的说明。
    for sym in ["__Vectors", "Reset_Handler", "zl_irq_dispatch_generic"] {
        assert!(
            parsed.symbols.contains_key(sym),
            "启动文件缺少符号 {sym}：{:?}",
            parsed.symbols.keys().collect::<Vec<_>>()
        );
    }
    // 芯片包寄存器层进了链接（符号在可执行文件里）
    if linked {
        let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
        let syms = zl_link::parse_elf(&elf)
            .map(|o| o.symbols)
            .unwrap_or_default();
        for sym in [
            "zl_gpio_write_pin",
            "zl_gpio_init_pin",
            "zl_gpio_hook",
            "zl_adc_init_pin",
            "zl_adc_read_pin",
        ] {
            assert!(syms.contains_key(sym), "可执行文件缺少 {sym}");
        }
    }
    // 运行时对象提供节拍推进（`zl_tick_isr`）；**SysTick 由芯片包接管**
    //（spec/packages.md §4.3）—— 这一条就是"接管机制真的生效"的证据：
    // 运行时的 Arm 默认实现必须被 `ZL_CHIP_OWNS_TICK` 条件编译掉，
    // 否则芯片包再实现一遍就是**重复定义**（链接期 `duplicate symbol`）。
    let rt = std::fs::read(dir.join("zl_rt_bare.c.o")).expect("读运行时目标文件");
    let rt = zl_link::parse_elf(&rt).expect("解析运行时 ELF");
    for sym in ["zl_tick_isr", "zl_tick_ms"] {
        assert!(rt.symbols.contains_key(sym), "运行时缺少符号 {sym}");
    }
    for sym in ["SysTick_Handler", "zl_systick_init", "zl_chip_tick_init"] {
        assert!(
            !rt.symbols.contains_key(sym),
            "运行时的 `{sym}` 应被芯片包接管（ZL_CHIP_OWNS_*）后条件编译掉：{:?}",
            rt.symbols.keys().collect::<Vec<_>>()
        );
    }
    // 接管者：芯片包的 registers.c 提供全套挂钩（缺一个就是链接期缺符号）
    let chip = std::fs::read(dir.join("registers.c.o")).expect("读芯片包目标文件");
    let chip = zl_link::parse_elf(&chip).expect("解析芯片包 ELF");
    for sym in [
        "SysTick_Handler",
        "zl_chip_tick_init",
        "zl_chip_tick_ms",
        "zl_chip_irq_enable",
        "zl_chip_irq_disable",
        "zl_chip_reset",
    ] {
        assert!(
            chip.symbols.contains_key(sym),
            "芯片包缺少挂钩 `{sym}`：{:?}",
            chip.symbols.keys().collect::<Vec<_>>()
        );
    }
    // 链接产物里 `SysTick_Handler` **只有一个定义**（重复定义会让 ld 直接失败，
    // 这里是第二道：符号表里它确实来自芯片包那个目标文件）。
    if linked {
        let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
        let syms = zl_link::parse_elf(&elf).expect("解析 app.elf").symbols;
        for sym in ["SysTick_Handler", "zl_chip_tick_init", "zl_tick_isr"] {
            assert!(
                syms.contains_key(sym),
                "链接产物里缺少接管后的挂钩 `{sym}`：{:?}",
                syms.keys().collect::<Vec<_>>()
            );
        }
    }
}

/// 流水灯：联合位置 + 穷尽 match 导出四灯亮灭；数字全部手算可核。
#[test]
fn running_light_example_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let _guard = build_lock();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-running_light_example_runs_on_host");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "examples/running-light/main.zl"])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    // 1000 拍、每 120ms 一次 → 9 次调度；位置 S2,S3,S4,S1,S2,S3,S4,S1,S2
    // 每盏灯每次都被 set → 各 9 次写；翻转数按序列手算
    for want in [
        "zl: state spot.tag=1 laps=2",               // 末位置 S2；走了 2 整圈
        "zl: gpio[0] writes=9 transitions=4 last=0", // led1（S1）亮于第 4、8 次
        "zl: gpio[1] writes=9 transitions=5 last=1", // led2（S2）亮于第 1、5、9 次
        "zl: gpio[2] writes=9 transitions=4 last=0", // led3（S3）
        "zl: gpio[3] writes=9 transitions=4 last=0", // led4（S4）
    ] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
    // 流水的核心不变量：任一时刻恰好一盏灯亮 → 末态只有一盏 last=1
    assert_eq!(
        stdout.matches("last=1").count(),
        1,
        "末态应恰好一盏灯亮：\n{stdout}"
    );
}

/// 流水灯真机档：四个灯 → 四个物理引脚，走芯片包寄存器层。
#[test]
fn running_light_builds_for_real_target() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let _guard = build_lock();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-running_light_builds_for_real_target");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "examples/running-light/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "真机档构建失败：{stdout}\n{stderr}");
    let main_c = std::fs::read_to_string(
        wd.join("target/zl-build/thumbv7m-debug-running-light-main/main.c"),
    )
    .expect("读 main.c");
    for want in [
        // led1：PC13，板级包声明 active_low → 描述符极性位为 1，且注明低电平有效
        "{ 2u, 13u, 1u }, /* led1（低电平有效） */",
        "{ 1u, 12u, 0u }, /* led2 */", // PB12，外部 LED 高电平点亮
        "{ 1u, 13u, 0u }, /* led3 */", // PB13
        "{ 1u, 0u, 0u }, /* led4 */",  // PB0
        // 极性在写寄存器那一刻翻转；语言层 set(true) 永远表示"亮"
        "unsigned char level = (zl_pins[h].invert != 0u) ? (v ? 0u : 1u) : (v ? 1u : 0u);",
    ] {
        assert!(main_c.contains(want), "生成代码缺少 `{want}`");
    }
}

/// 多文件：相对路径导入子目录模块 + `../` 跨目录导入 + 跨模块常量/函数。
#[test]
fn multi_file_path_imports_run_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let _guard = build_lock();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-multi_file_path_imports_run_on_host");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "examples/multi-file/src/main.zl"])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    // 3 → 每次 v*2+7，10 次调度 → 10233（上限 20000 未触发）
    for want in ["zl: state n=10233 steps=10", "zl: ticks=1000"] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
}

/// UART 真机档：驱动钩子 + USART1 寄存器层进镜像。
#[test]
fn uart_line_builds_for_real_target_with_usart_driver() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let _guard = build_lock();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-uart_line_builds_for_real_target_with_usart_driver");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "examples/uart-line/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "真机档构建失败：{stdout}\n{stderr}");
    let dir = wd.join("target/zl-build/thumbv7m-debug-uart-line-main");
    let main_c = std::fs::read_to_string(dir.join("main.c")).expect("读 main.c");
    for want in [
        "static const u32 zl_uart_baud[]",
        "115200u, /* console */",
        "static const zl_uart_hooks zl_uart_drv",
        "zl_rt_set_uart_hooks((int)i, &zl_uart_drv);",
        "zl_uart_init_pin(zl_pins[i].port, zl_pins[i].bit, zl_uart_baud[i]);",
    ] {
        assert!(main_c.contains(want), "生成的 C 缺少 `{want}`");
    }
    if stdout.contains("已链接") {
        let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
        let has = |v: u32| {
            bin.windows(4)
                .any(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]) == v)
        };
        assert!(has(0x4001_3800), "镜像里没有 USART1 基址");
        let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
        let syms = zl_link::parse_elf(&elf)
            .map(|o| o.symbols)
            .unwrap_or_default();
        for sym in [
            "zl_uart_init_pin",
            "zl_uart_tx_byte_pin",
            "zl_uart_rx_byte_pin",
            "zl_uart_error_bits_pin",
        ] {
            assert!(syms.contains_key(sym), "可执行文件缺少 {sym}");
        }
    }
}

/// 记录类型：声明/构造/字段读写/作为参数与返回值，全部手算可核。
#[test]
fn record_example_runs_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let _guard = build_lock();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-record_example_runs_on_host");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "examples/record-point/main.zl"])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    // 10 次调度：p.x 每次 +2（1 → 21），sum 取最后一次的 21 + 2 = 23
    for want in ["zl: state p.x=21 p.y=2 sum=23 steps=10", "zl: ticks=1000"] {
        assert!(stdout.contains(want), "输出缺少 `{want}`：\n{stdout}");
    }
    // 生成的 C 必须有记录结构体与字段访问（不是打平成一堆标量）
    let main_c =
        std::fs::read_to_string(wd.join("target/zl-build/host-debug-record-point-main/main.c"))
            .expect("读 main.c");
    for want in ["typedef struct {", "} Point;", "zl_state.p.x"] {
        assert!(main_c.contains(want), "生成的 C 缺少 `{want}`");
    }
}

/// `zl svd --check`：芯片包的生成物必须与 SVD 一致（防"生成后手改"）。
#[test]
fn svd_generated_chip_package_is_in_sync() {
    let root = workspace_root();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "svd",
            "packages/chip/st/stm32f103c8t6/vendor/STM32F103.svd",
            "--name",
            "st/stm32f103c8t6",
            "-o",
            "packages/chip",
            "--check",
        ])
        .current_dir(&root)
        .output()
        .expect("运行 zl svd --check");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "生成物与 SVD 不一致（改寄存器请改 SVD 后重新生成）：\n{stdout}\n{stderr}"
    );
    // 生成的头文件必须带"勿手改"标记，且手写文件不被覆盖
    let reg = std::fs::read_to_string(root.join("packages/chip/st/stm32f103c8t6/registers.h"))
        .expect("读 registers.h");
    assert!(reg.contains("由 `zl svd` 生成"), "缺少生成标记");
    let ints = std::fs::read_to_string(root.join("packages/chip/st/stm32f103c8t6/interrupts.h"))
        .expect("读 interrupts.h");
    assert!(ints.contains("由 `zl svd` 生成"), "interrupts.h 应是生成物");
    for hand in ["drivers.h", "registers.c"] {
        assert!(
            root.join("packages/chip/st/stm32f103c8t6")
                .join(hand)
                .is_file(),
            "手写文件 {hand} 不见了"
        );
    }
    // 手写段（引脚表）必须在生成的 chip.toml 里保留
    let toml = std::fs::read_to_string(root.join("packages/chip/st/stm32f103c8t6/chip.toml"))
        .expect("读 chip.toml");
    assert!(toml.contains("[pin.pc13]"), "引脚能力表被生成器丢了");
    assert!(toml.contains("cpu_hz = 72000000"), "手写主频被丢了");
}

/// 没有 `state` 的程序也必须能构建。
///
/// 曾经的真实 bug：宿主档 `main` 无条件调用 `zl_state_dump()`，
/// 而该函数只在声明了 `state` 时才生成 → C 编译报"未声明的函数"。
#[test]
fn builds_program_without_state() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let _guard = build_lock();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-builds_program_without_state");
    let dir = wd.join("target/zl-build/doc-check-no-state");
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("main.zl");
    std::fs::write(&src, "fn add(a: u16, b: u16) -> u16 {\n  a + b\n}\n").unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run"])
        .arg(&src)
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "没有 state 也该能构建：{stdout}\n{stderr}"
    );
    assert!(stdout.contains("zl: ticks="), "应打印 tick 行：{stdout}");
    // 没有 state 就不该有 state 行
    assert!(
        !stdout.contains("zl: state"),
        "没有 state 不该打印状态行：{stdout}"
    );
}

/// 资源报告必须包含 **Flash / RAM / 栈上界**（目标 ③ 的静态验证项）。
#[test]
fn real_target_report_includes_stack_bound() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let _guard = build_lock();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-real_target_report_includes_stack_bound");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "examples/interrupt-counter/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    // 报告行：Flash x/y B（..%）｜ RAM 静态 a+栈上界 b=c/y B（..%）
    assert!(stdout.contains("Flash "), "应有 Flash 占用：{stdout}");
    assert!(stdout.contains("RAM 静态 "), "RAM 应标明静态占用：{stdout}");
    assert!(stdout.contains("栈上界 "), "应给出栈上界：{stdout}");
    assert!(
        stdout.contains("栈上界口径"),
        "应说明栈上界的口径：{stdout}"
    );
    // 数字自洽：静态 + 栈上界 = 合计
    let line = stdout
        .lines()
        .find(|l| l.contains("RAM 静态 "))
        .expect("找到 RAM 报告行");
    // 只取 "RAM 静态 " 之后的部分（同一行里还有 Flash 的数字）
    let ram_part = line.split("RAM 静态 ").nth(1).unwrap_or("");
    let nums: Vec<u32> = ram_part
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<u32>().ok())
        .collect();
    // 依次为：静态、栈上界、合计、RAM 总量
    assert!(nums.len() >= 4, "报告行数字不全：{line}");
    assert_eq!(
        nums[0] + nums[1],
        nums[2],
        "静态 + 栈上界 应等于合计：{line}"
    );
    assert!(nums[1] >= 128, "栈上界至少应含 128 B 中断预留：{line}");
    assert!(nums[2] <= nums[3], "合计不应超过 RAM 容量：{line}");
}

/// 中断向量表：外设中断槽位必须由**芯片包生成的中断号**决定。
///
/// 这是"向量表与芯片手册不可能不一致"的回归测试：EXTI0 在 IRQ6、TIM2 在 IRQ28
/// （都来自 `packages/chip/st/stm32f103c8t6/interrupts.h`，而该文件由 SVD 生成）。
#[test]
fn vector_table_slots_match_generated_irq_numbers() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let _guard = build_lock();
    let root = workspace_root();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-vector_table_slots_match_generated_irq_numbers");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "examples/interrupt-counter/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let elf_path = wd.join("target/zl-build/thumbv7m-debug-interrupt-counter-main/app.elf");
    let elf = std::fs::read(&elf_path).expect("读 app.elf");
    let parsed = zl_link::parse_elf(&elf).expect("解析 ELF");
    let vec = parsed
        .sections
        .iter()
        .find(|s| s.name == ".isr_vector")
        .expect("应有 .isr_vector 段");
    let word = |i: usize| -> u32 {
        let o = vec.offset as usize + i * 4;
        u32::from_le_bytes([elf[o], elf[o + 1], elf[o + 2], elf[o + 3]])
    };
    let sym = |name: &str| -> u32 {
        *parsed
            .symbols
            .get(name)
            .unwrap_or_else(|| panic!("缺少符号 {name}"))
            & !1
    };
    let map = zl_link::stm32f103c8t6();
    assert_eq!(word(0), map.ram_origin + map.ram_len, "初始栈顶");
    assert_eq!(word(1) & !1, sym("Reset_Handler"), "复位向量");
    assert_eq!(word(15) & !1, sym("SysTick_Handler"), "SysTick");
    // **所有外设中断槽位**都指向同一个通用入口（`zl_irq_dispatch_generic`）：
    // 它读 NVIC 的"当前活动向量号"（ICSR.VECTACTIVE）再按**芯片中断号**分发。
    // 这条比以前强：以前只断言 EXTI0/TIM2 两个名字各占一个槽位，于是
    // "别的 `interrupt X` 没有槽位 ⇒ 永远不会被调用"没人管。
    let generic = sym("zl_irq_dispatch_generic");
    let hdr = std::fs::read_to_string(root.join("packages/chip/st/stm32f103c8t6/interrupts.h"))
        .expect("读 interrupts.h");
    let irq_max: usize = hdr
        .lines()
        .find_map(|l| l.strip_prefix("#define ZL_IRQ_MAX "))
        .and_then(|v| v.trim().parse().ok())
        .expect("interrupts.h 应有 ZL_IRQ_MAX");
    for irq in [0usize, 6, 28, 37, irq_max] {
        assert_eq!(
            word(16 + irq) & !1,
            generic,
            "外设中断槽位 {irq} 应指向通用入口（槽位数按芯片报的 ZL_IRQ_MAX 开）"
        );
    }
    assert_eq!(word(2) & !1, sym("Default_Handler"), "内核异常槽位兜底");
    // 芯片包里的中断号与这里用的是同一个来源（单一来源）
    assert!(hdr.contains("#define ZL_IRQ_EXTI0 6"), "{hdr}");
    assert!(hdr.contains("#define ZL_IRQ_TIM2 28"), "{hdr}");
    assert!(hdr.contains("#define ZL_IRQ_USART1 37"), "{hdr}");
    assert!(hdr.contains("由 `zl svd` 生成"), "中断号应由 SVD 生成");
    // 生成代码里的 `ZL_IRQ_*` 必须是**芯片号**（不是"第几个 interrupt"）；
    // 这条同时是"两处口径一致"的护栏：登记用号 = 向量表分发用号。
    let src = std::fs::read_to_string(
        wd.join("target/zl-build/thumbv7m-debug-interrupt-counter-main/main.c"),
    )
    .expect("读生成的 main.c");
    assert!(
        src.contains("ZL_IRQ_EXTI0 = 6,"),
        "真机档的 `ZL_IRQ_EXTI0` 应是芯片号 6：\n{src}"
    );
    assert!(
        src.contains("zl_rt_register_irq(ZL_IRQ_EXTI0, zl_irq_EXTI0);"),
        "应把 ISR 按芯片号登记：\n{src}"
    );
}

/// 自研后端（`--backend zl`）：直接产机器码 + 自造 ELF，**不经 C 编译器/链接器**。
#[test]
fn native_backend_produces_elf_and_bin() {
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-native_backend_produces_elf_and_bin");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--backend",
            "zl",
            "examples/native-backend/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build --backend zl");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "原生后端构建失败：{stdout}\n{stderr}");
    assert!(
        stdout.contains("后端：zl"),
        "应报告用的是自研后端：{stdout}"
    );

    let dir = wd.join("target/zl-build/thumbv7m-debug-native-backend-main");
    let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
    // 1) 我们自己的 ELF 解析器能读回（自产自检）
    let parsed = zl_link::parse_elf(&elf).expect("解析自产 ELF");
    for want in [".isr_vector", ".text", ".symtab"] {
        assert!(
            parsed.sections.iter().any(|s| s.name == want),
            "缺少节 {want}：{:?}",
            parsed.sections.iter().map(|s| &s.name).collect::<Vec<_>>()
        );
    }
    for sym in ["Reset_Handler", "zl_main", "sum3", "scaled", "$t"] {
        assert!(parsed.symbols.contains_key(sym), "缺少符号 {sym}");
    }
    // 2) 入口 = Flash 起始 + 向量表(64B)，且是 Thumb（奇数地址）
    let map = zl_link::stm32f103c8t6();
    assert_eq!(zl_link::entry_point(&elf), Some(map.flash_origin + 64));
    // 3) 向量表：首字 = 栈顶（RAM 末尾），复位向量带 Thumb 位
    let sp = u32::from_le_bytes([bin[0], bin[1], bin[2], bin[3]]);
    let reset = u32::from_le_bytes([bin[4], bin[5], bin[6], bin[7]]);
    assert_eq!(sp, map.ram_origin + map.ram_len, "初始栈顶应为 RAM 末尾");
    assert_eq!(reset & 1, 1, "复位向量应带 Thumb 位");
    assert_eq!(reset & !1, map.flash_origin + 64, "复位入口应在 .text 起始");
    // 4) 机器码与指令编码核对（字节级：`bl` 与 `str r0,[sp]`）
    let text = &bin[64..];
    // 第一条是 `bl`（Reset_Handler 调 zl_main）。这里只校验"是 BL"，
    // 不钉死偏移 —— 中间多一个 `zl_init`，偏移就会变，钉死等于每次改布局都要改测试。
    assert_eq!(
        (text[0], text[1]),
        (0x00, 0xF0),
        "第一条应是 BL 的第一个半字（11110 …）"
    );
    assert_eq!(text[3] & 0xF8, 0xF8, "BL 的第二个半字高 5 位应是 11111");
    // MOVS r0,#0 / BX LR（zl_main 的收尾）
    assert!(
        text.windows(2).any(|w| w == [0x00, 0x20]),
        "应有 MOVS r0,#0"
    );
    // 非叶函数必须保存 LR、收尾用 POP {pc}
    assert!(
        text.windows(2).any(|w| w == [0x00, 0xB5]),
        "应保存 LR（PUSH {{lr}}）"
    );
    assert!(
        text.windows(2).any(|w| w == [0x00, 0xBD]),
        "收尾应 POP {{pc}}"
    );
    // 5) 反汇编可见（有 objdump 时）
    if let Ok(o) = Command::new("objdump")
        .args(["-d", "--no-show-raw-insn"])
        .arg(dir.join("app.elf"))
        .output()
    {
        if o.status.success() {
            let dis = String::from_utf8_lossy(&o.stdout);
            for want in [
                "<Reset_Handler>:",
                "<zl_main>:",
                "<sum3>:",
                "bl	",
                "adds	r0",
            ] {
                assert!(dis.contains(want), "反汇编缺少 `{want}`：\n{dis}");
            }
        }
    }
}

/// 原生后端遇到还没实现的构造要**明确报错**，不能静默丢功能。
#[test]
fn native_backend_reports_unsupported_constructs() {
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-native_backend_reports_unsupported_constructs");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--backend",
            "zl",
            "examples/blink/main.zl",
        ])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "应报错退出");
    assert!(
        stderr.contains("zl 后端已覆盖"),
        "错误应说明后端覆盖范围：{stderr}"
    );
    // 旧文案（"只覆盖纯整数函数"/"第一片"）会误导：后端早已支持状态与记录
    assert!(
        !stderr.contains("第一片") && !stderr.contains("纯整数函数"),
        "不该再出现过时的覆盖范围描述：{stderr}"
    );
    // 周期任务**已经支持**了（`every` / `after` + SysTick），所以它不该再出现在「缺什么」里。
    // blink 本身没有任务（它用外设 + 主循环），因此这里看到的是外设与常量的缺口。
    // "有任务但板级包没声明时钟"那条错误由 zl-arm 的单测覆盖。
    let missing_part = stderr.split("；zl 后端已覆盖").next().unwrap_or("");
    assert!(
        !missing_part.contains("周期任务（"),
        "周期任务已支持，不应再列为缺失：{stderr}"
    );
    for want in ["外设", "常量"] {
        assert!(stderr.contains(want), "应点名缺什么：{want}\n{stderr}");
    }
    // 状态字段**已经支持**，不该再出现在「缺什么」那一段里
    // （注意：它可以出现在「已覆盖」那一段——所以要按分隔符切开看）
    let missing_part = stderr.split("；zl 后端已覆盖").next().unwrap_or("");
    assert!(
        !missing_part.contains("状态字段"),
        "状态字段已支持，不应再列为缺失：{stderr}"
    );
}

#[test]
fn build_reports_semantic_errors_instead_of_emitting_c() {
    let root = workspace_root();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-build_reports_semantic_errors_instead_of_emitting_c");
    let _guard = build_lock();
    let dir = root.join("target/zl-e2e");
    std::fs::create_dir_all(&dir).expect("创建临时目录");
    let src = dir.join("bad.zl");
    std::fs::write(&src, "fn f() {\n  let x: u8 = 300\n}\n").expect("写临时源文件");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", bad_path_str(&src)])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    assert_eq!(out.status.code(), Some(1), "语义错误应以 1 退出");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("error[E4001]"), "{stdout}");
}

fn bad_path_str(p: &std::path::Path) -> &str {
    p.to_str().expect("utf-8 路径")
}

// ── 社区包标准（spec/packages.md）的端到端回归 ────────────────────────────────

/// `zl pkg init` 生成的骨架必须**天然合规** —— 否则标准就白写了。
///
/// 这条同时也验证了自查路径：init 内部会自己跑一遍 `validate_package`。
#[test]
fn pkg_init_scaffolds_conforming_packages() {
    let root = workspace_root();
    for kind in ["lib", "driver", "board", "platform", "chip", "app"] {
        let dir = root.join(format!("target/zl-e2e/pkg-init-{kind}"));
        let _ = std::fs::remove_dir_all(&dir);
        let out = Command::new(env!("CARGO_BIN_EXE_zl"))
            .args([
                "pkg",
                "init",
                "github-acme",
                "--kind",
                kind,
                "--dir",
                dir.to_str().unwrap(),
            ])
            .current_dir(&root)
            .output()
            .expect("运行 zl pkg init");
        // 包名要带上名字段：`github-acme/<kind>`
        let _ = out;
    }

    // 用规范写法再来一遍（`命名空间/名字`），并对每个种类校验
    for kind in ["lib", "driver", "board", "platform", "chip", "app"] {
        let name = format!("github-acme/demo-{kind}");
        let dir = root.join(format!("target/zl-e2e/pkg-ok-{kind}"));
        let _ = std::fs::remove_dir_all(&dir);
        let out = Command::new(env!("CARGO_BIN_EXE_zl"))
            .args([
                "pkg",
                "init",
                &name,
                "--kind",
                kind,
                "--dir",
                dir.to_str().unwrap(),
            ])
            .current_dir(&root)
            .output()
            .expect("运行 zl pkg init");
        let output = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            out.status.success(),
            "`zl pkg init {name} --kind {kind}` 应成功：{output}"
        );
        assert!(
            output.contains("符合 spec/packages.md"),
            "init 应自校验通过：{output}"
        );

        // 再独立校验一次（走 CLI，与门禁同一条路径）
        let check = Command::new(env!("CARGO_BIN_EXE_zl"))
            .args(["pkg", "check", dir.to_str().unwrap()])
            .current_dir(&root)
            .output()
            .expect("运行 zl pkg check");
        assert!(
            check.status.success(),
            "生成的 {kind} 包应通过校验：{}{}",
            String::from_utf8_lossy(&check.stdout),
            String::from_utf8_lossy(&check.stderr)
        );
    }
}

/// 不合规的清单必须被点名，并且给出**具体**错误码。
#[test]
fn pkg_check_rejects_bad_manifests() {
    let root = workspace_root();
    let cases: [(&str, &str, &str); 4] = [
        (
            "missing-kind",
            "[package]\nname = \"github-acme/x\"\nversion = \"0.1.0\"\ndescription = \"d\"\nlicense = \"MIT\"\nzl = \">=0.3.0\"\n",
            "E9140",
        ),
        (
            "bad-version",
            "[package]\nname = \"github-acme/x\"\nversion = \"1.2\"\nkind = \"lib\"\ndescription = \"d\"\nlicense = \"MIT\"\nzl = \">=0.3.0\"\n",
            "E9142",
        ),
        (
            "unknown-kind",
            "[package]\nname = \"github-acme/x\"\nversion = \"0.1.0\"\nkind = \"firmware\"\ndescription = \"d\"\nlicense = \"MIT\"\nzl = \">=0.3.0\"\n",
            "E9143",
        ),
        (
            "reserved-namespace",
            "[package]\nname = \"zhul/not-official\"\nversion = \"0.1.0\"\nkind = \"lib\"\ndescription = \"d\"\nlicense = \"MIT\"\nzl = \">=0.3.0\"\n",
            "E9149",
        ),
    ];
    for (name, manifest, want) in cases {
        let dir = root.join(format!("target/zl-e2e/pkg-bad-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("zl.toml"), manifest).unwrap();
        std::fs::write(dir.join("src/lib.zl"), "pub fn f() -> u16 {\n  1u16\n}\n").unwrap();

        let out = Command::new(env!("CARGO_BIN_EXE_zl"))
            .args(["pkg", "check", dir.to_str().unwrap()])
            .current_dir(&root)
            .output()
            .expect("运行 zl pkg check");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{name} 应当校验失败");
        assert!(stderr.contains(want), "{name} 应报 {want}：{stderr}");
    }
}

/// 依赖模块里调用外设方法目前不被后端支持（`E8002`）——**这是文档里写明的边界**，
/// 用测试锁住它：哪天打通了，这条测试会失败，提醒我们更新文档与能力矩阵。
#[test]
fn dependency_package_cannot_call_periph_methods() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let _guard = build_lock();
    let root = workspace_root();
    let base = root.join("target/zl-e2e/pkg-periph-limit");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("board/src")).unwrap();
    std::fs::create_dir_all(base.join("app/src")).unwrap();

    let bp = root.join("packages/board/zhul/bluepill");
    std::fs::write(
        base.join("board/zl.toml"),
        format!(
            "[package]\nname        = \"github-acme/board\"\nversion     = \"0.1.0\"\nkind        = \"board\"\ndescription = \"d\"\nlicense     = \"MIT\"\nzl          = \">=0.3.0\"\n\n[dependencies]\n\"zhul/bluepill\" = {{ path = \"{}\" }}\n",
            bp.display()
        ),
    )
    .unwrap();
    std::fs::write(
        base.join("board/src/lib.zl"),
        "import \"zhul/bluepill\" as board\n\nperiph led: Gpio.Output on board.led1\n\npub fn set_led(lit: bool) {\n  led.set(lit)\n}\n",
    )
    .unwrap();
    std::fs::write(
        base.join("app/zl.toml"),
        "[package]\nname        = \"github-acme/app\"\nversion     = \"0.1.0\"\nkind        = \"app\"\ndescription = \"d\"\nlicense     = \"MIT\"\nzl          = \">=0.3.0\"\n\n[dependencies]\n\"github-acme/board\" = { path = \"../board\" }\n",
    )
    .unwrap();
    std::fs::write(
        base.join("app/src/main.zl"),
        "import \"github-acme/board\" as board\n\nevery 100ms {\n  board.set_led(true)\n}\n",
    )
    .unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "src/main.zl"])
        .current_dir(base.join("app"))
        .output()
        .expect("运行 zl build");
    // 注意：`zl build` 的诊断写在 **stdout**（诊断就是它的主要产出），
    // 所以这里必须把两路合起来看，只看 stderr 会误判成"构建成功"。
    let output = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.status.success(), "当前应报不支持：{output}");
    assert!(
        output.contains("E8002") && output.contains("外部命名空间调用"),
        "应点名「外部命名空间调用」并给出 E8002：{output}"
    );
}

/// 保留字作形参名：要给**直白**的诊断，而且解析恢复要干净。
///
/// 真问题：`fn f(dev: Gpio.Output, on: bool)` 里的 `on` 是保留字，
/// 早先只会报一句泛泛的"期望标识符"，而且形参表提前结束 —— `on` 在顶层被当成
/// **事件声明**，报出与真因毫不相干的错（写句柄参数测试时实测踩到）。
#[test]
fn reserved_word_as_a_parameter_name_is_explained() {
    let dir = workspace_root().join("target/zl-e2e/reserved-param");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.zl"), "fn f(dev: u16, on: bool) {\n}\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["check", "main.zl"])
        .current_dir(&dir)
        .output()
        .expect("运行 zl parse");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("保留字"), "应直说是保留字：{text}");
    assert!(text.contains("on_"), "应给出可用的替代写法：{text}");
    // 解析恢复要干净：不该再冒出与真因无关的第二个错误
    assert_eq!(
        text.matches("error[E1000]").count(),
        1,
        "应只有一处语法错误：{text}"
    );
}

/// **release 宿主档必须带 `-flto`**（回归门禁钉的是"选项"，不是"耗时"）。
///
/// 为什么门禁钉选项而不是耗时：LTO 的收益在宿主档耗时（−26% ~ −31%）与体积（−6.8%）上，
/// 而耗时随机器负载抖动、不适合进回归门禁；体积降幅又小于体积门禁的 10% 阈值。
/// 于是把"选项本身"做成可断言的（`zl_rt::c_opt_flags`），它一消失这条立刻红。
#[test]
fn release_host_build_uses_lto() {
    assert_eq!(
        zl_rt::c_opt_flags(true, false),
        &["-O2", "-flto"],
        "release 宿主档必须 -O2 -flto（实测 −20.7% 耗时、−6.8% 体积）"
    );
    // debug 档保持 -O0：编译最快、可调试（开发体验优先）
    assert_eq!(zl_rt::c_opt_flags(false, false), &["-O0"]);
    assert_eq!(zl_rt::c_opt_flags(false, true), &["-O0"]);
    // 真机档不带 -flto：资源报告按目标文件汇总，而 -flto 后 .o 是 LLVM bitcode，读不了
    assert_eq!(
        zl_rt::c_opt_flags(true, true),
        &["-O2"],
        "真机档的 -flto 要么等报告改成从链接产物出，要么别加"
    );
}

/// **H10**：`Uart.rx_dropped()` / `tx_dropped()` 在宿主档可读，而且"没取走就丢"真的计数。
///
/// 宿主档的假到达是**每 250 ms 一行**（`zl_rt.h` 的 `ZL_RX_PERIOD_MS`），排队上限 8 行
/// （`ZL_RX_CAP`）。跑 3000 个 tick = 12 次到达、一行都不取 ⇒ 后 4 行被丢，
/// 按 `AT+RST\r\n` 的 8 字节记 ⇒ `rx_dropped = 32`。宿主没有发送队列 ⇒ `tx_dropped`
/// **恒 0**（这不是"假装支持"，是这条路径真的不会丢；`spec/stdlib.md` §2.3 写明）。
#[test]
fn uart_dropped_counters_are_readable_on_host() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`");
        return;
    }
    let root = workspace_root();
    // **X1**：本测试自己的构建目录（`docs/22` §5 X1；见 `tests/common/mod.rs`）。
    let wd = common::e2e_dir("host-e2e-uart_dropped_counters_are_readable_on_host");
    let _guard = build_lock();
    let dir = root.join("target/zl-e2e");
    std::fs::create_dir_all(&dir).expect("创建临时目录");
    let src = dir.join("uart-dropped.zl");
    std::fs::write(
        &src,
        "periph console: Uart(baud = 115_200)\n\n\
         state S = {\n  d: u32 = 0\n  t: u32 = 0\n  n: u16 = 0\n}\n\n\
         every 100ms {\n  state.d = console.rx_dropped()\n  state.t = console.tx_dropped()\n  \
         state.n = state.n +% 1\n}\n",
    )
    .expect("写临时源文件");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(["build", "--run", "--ticks", "3000", bad_path_str(&src)])
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "构建/运行失败：{stdout}\n{stderr}");
    assert!(
        stdout.contains("zl: state d=32 t=0 n=30"),
        "12 次到达只装得下 8 行 ⇒ 丢 4 行 × 8 B = 32；tx 恒 0。实际输出：\n{stdout}"
    );
}
