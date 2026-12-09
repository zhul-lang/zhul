//! **elecfreaks/hc_sr04（HC-SR04 超声波测距）**的验收：**全部无硬件**。
//!
//! 器件事实（出处见包内 `SOURCE`，两份公开数据手册）：
//!   · 触发 **≥10µs 高电平**（Rapid Online 74-1109 p.1/p.2；ElecFreaks p.1/p.2）
//!   · ECHO 高电平宽度 = 声波往返时间；**cm = µs / 58**（Rapid p.2；ElecFreaks p.2），
//!     58 也可由 **340 m/s 往返**推出（2×0.01 m ÷ 340 m/s = 58.82µs/cm）
//!   · 量程 **2–400cm**；**无回波**时 ECHO 给 **38ms 高电平**（Rapid p.2）
//!
//! 本文件把包内 7 个 `test` 块搬进 CI，并对真机档做三条直接断言：
//!   ① `zl build --target thumbv7m-none-eabi examples/hc-sr04-read/src/main.zl` 出 ELF，
//!      `parse_elf` 的未定义符号 **0**；
//!   ② 有 `llvm-nm` 时再核一遍：`llvm-nm -u` **空**；
//!   ③ **包静态 RAM = 0**：`llvm-nm -S` 里没有任何 `elecfreaks_hc_sr04*` 的
//!      `b`/`B`/`d`/`D`（包自己的符号只应是函数 `t`/`T`）；`llvm-size` 的 `.data` = **0**。
//!
//! 生成物里另核两件与接口/电气有关的事：ECHO 脚按 **Timer.Capture 输入**配置
//! （`zl_kind_flags` 的 `16u` + `zl_gpio_init_input_pin` + 读钩子），触发等待用的是
//! **具名常量** `TRIGGER_US`（不是源码里的魔法数 10）。
//!
//! **未验证**：真器件 / 真板 —— 没有 HC-SR04、没有示波器/逻辑分析仪；
//! 上面的断言只证明「时序/换算在宿主档对」「生成物与链接产物对」，不证明接上模块
//! 就能测到距离。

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

fn llvm_tool(name: &str) -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from("/opt/homebrew/opt/llvm/bin").join(name),
        PathBuf::from("/usr/local/opt/llvm/bin").join(name),
        PathBuf::from(
            "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin",
        )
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

/// ① 包内 7 个测试全过，并逐条要求「期望值写在测试名里」的证据行。
#[test]
fn hc_sr04_package() {
    let root = workspace_root();
    let dir = root.join("packages/driver/elecfreaks/hc_sr04");
    let (ok, out) = run(&dir, &["test", "src/lib.zl"]);
    assert!(
        ok,
        "elecfreaks/hc_sr04 的 `zl test` 应全过：\n{}",
        out.lines().take(80).collect::<Vec<_>>().join("\n")
    );
    assert!(
        out.contains("全部 7 个测试通过"),
        "elecfreaks/hc_sr04 应有 7 个测试全过：\n{out}"
    );
    for line in [
        // ① 触发 10µs + 580µs ⇒ 10cm / 100mm
        "触发脉宽 = 10µs（fake_wait_us 断言）；ECHO 高 580µs ⇒ 10cm = 100mm",
        // ② 多组：2/100/400cm 边界
        "多组回波：116/5800/23200µs ⇒ 2/100/400cm = 20/1000/4000mm（含 400cm 上界）",
        // ③ 无回波（手册 38ms）
        "无回波：ECHO 高 38000µs（手册 38ms）⇒ NO_ECHO；out 不写、st 记宽度",
        // ④ 超量程两端
        "超量程两条：25000µs（>400cm）与 50µs（<2cm）⇒ OUT_OF_RANGE，out 不写",
        // ⑤ BAD_ARG 不碰触发脚
        "BAD_ARG：超时配置 39999 / 100001µs ⇒ BAD_ARG，不碰触发脚、不等待、out 不写",
        // ⑥ 纯判据边界
        "换算与边界：58µs/cm；115/116/23205/23206 与 37999/38000 的判据",
        // ⑦ 可配置超时
        "可配置超时生效：st 设 40000µs 时 38000µs 的回波仍测到 ⇒ NO_ECHO",
    ] {
        assert!(
            out.contains(line),
            "elecfreaks/hc_sr04 的输出里缺少这行证据：\n  期望：{line}\n实际：\n{out}"
        );
    }
}

/// ② 真机档：ELF + ECHO 输入脚配置 + 未定义符号 0 + 包静态 RAM 0。
#[test]
fn hc_sr04_example_elf() {
    let root = workspace_root();
    let out_dir = root.join("target/zl-e2e/hc-sr04-read");
    std::fs::create_dir_all(&out_dir).expect("建目录");
    let emit = out_dir.join("main.c");
    let elf = out_dir.join("app.elf");
    let (ok, log) = run(
        &root,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            emit.to_str().expect("路径"),
            "-o",
            elf.to_str().expect("路径"),
            "examples/hc-sr04-read/src/main.zl",
        ],
    );
    assert!(ok, "examples/hc-sr04-read 的真机档应构建成功：\n{log}");
    assert!(elf.is_file(), "没有产物 ELF：{}", elf.display());

    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "examples/hc-sr04-read 的产物里有未定义符号：{:?}",
        obj.undefined
    );
    for sym in [
        "zl_fn_elecfreaks_hc_sr04__read",
        "zl_fn_elecfreaks_hc_sr04__us_to_mm",
        "zl_fn_elecfreaks_hc_sr04__width_to_status",
        "zl_timer_capture_edge",
        "zl_us_now",
        "zl_chip_us_now",
        "SysTick_Handler",
    ] {
        assert!(
            obj.symbols.contains_key(sym),
            "产物里没有符号 `{sym}`；符号表前 40 个：{:?}",
            obj.symbols.keys().take(40).collect::<Vec<_>>()
        );
    }

    // 生成物：ECHO 必须是 **Timer.Capture 输入脚**（标志 16 = ZL_KIND_GPIO_IN），
    // 启动时配成输入并装读钩子；触发等待用**具名常量** TRIGGER_US（不是魔数 10）。
    let text = std::fs::read_to_string(&emit).expect("读生成的 C");
    assert!(
        text.contains("16u, /* echo"),
        "ECHO 脚应按输入配置（标志位 16 = ZL_KIND_GPIO_IN）：\n{text}"
    );
    assert!(
        text.contains("zl_gpio_init_input_pin(zl_pins[i].port, zl_pins[i].bit, zl_pin_pull[i])"),
        "生成的 C 里没有输入脚初始化调用：\n{text}"
    );
    assert!(
        text.contains("zl_rt_set_gpio_read_hook(zl_gpio_read_hook_fn)"),
        "捕获/读输入要装读钩子：\n{text}"
    );
    assert!(
        text.contains("zl_timer_capture_edge(v_echo,"),
        "ECHO 的两次捕获应落到 zl_timer_capture_edge：\n{text}"
    );
    assert!(
        text.contains("zl_busy_wait_us(ZL_CONST_elecfreaks_hc_sr04__TRIGGER_US)"),
        "触发等待应使用具名常量 TRIGGER_US（不是魔法数 10）：\n{text}"
    );
    assert!(
        text.contains("ZL_CONST_elecfreaks_hc_sr04__RISE_TIMEOUT_US"),
        "上升沿超时应使用具名常量 RISE_TIMEOUT_US：\n{text}"
    );

    // 外部工具再核一遍：`llvm-nm -u` 必须为空。
    match llvm_tool("llvm-nm") {
        Some(tool) => {
            let undef = tool_output(&tool, &["-u", elf.to_str().expect("路径")]);
            let lines: Vec<&str> = undef.lines().filter(|l| !l.trim().is_empty()).collect();
            assert!(
                lines.is_empty(),
                "llvm-nm -u 应该为空，实际有 {} 行：{lines:?}",
                lines.len()
            );

            // **包静态 RAM = 0** 的直接断言：包的符号只应是函数（t/T），不能有
            // `.bss`/`.data` 的 b/B/d/D。`zl_state` 是调用方的，不在此列。
            let sized = tool_output(&tool, &["-S", elf.to_str().expect("路径")]);
            for line in sized.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 4 {
                    let kind = cols[2];
                    let name = cols[3];
                    if (kind == "b" || kind == "B" || kind == "d" || kind == "D")
                        && name.starts_with("elecfreaks_hc_sr04")
                    {
                        panic!("包的静态 RAM 不为 0：`{line}`");
                    }
                }
            }
            let pkg_syms: Vec<&str> = sized
                .lines()
                .filter(|l| l.contains("elecfreaks_hc_sr04__"))
                .collect();
            assert!(
                !pkg_syms.is_empty(),
                "llvm-nm -S 里没有 elecfreaks_hc_sr04__ 符号 —— 驱动主体没链进产物"
            );
            eprintln!(
                "llvm-nm -S：{} 个 elecfreaks_hc_sr04__ 符号，全部是函数（包静态 RAM 0）",
                pkg_syms.len()
            );
        }
        None => eprintln!("跳过 llvm-nm：本机没有 llvm-nm（parse_elf 已断言未定义符号为空）"),
    }

    // `llvm-size`：.data 必须 0；.bss 只需装得下调用方的 St + Out + 计数。
    match llvm_tool("llvm-size") {
        Some(tool) => {
            let sized = tool_output(&tool, &[elf.to_str().expect("路径")]);
            eprintln!("llvm-size：{sized}");
            let line = sized
                .lines()
                .find(|l| {
                    let f = l.split_whitespace().next().unwrap_or("");
                    !f.is_empty() && f.chars().all(|c| c.is_ascii_digit())
                })
                .unwrap_or("");
            let cols: Vec<&str> = line.split_whitespace().collect();
            assert!(cols.len() >= 4, "llvm-size 的输出格式不对：{sized}");
            assert_eq!(cols[1], "0", "示例不该有 .data：{line}");
            let bss: u32 = cols[2].parse().expect("bss");
            assert!(
                (16..4096).contains(&bss),
                "静态 RAM {bss} B 不在 [16, 4096) 里（St 8 + Out 2 + 应用计数/状态）"
            );
        }
        None => eprintln!("跳过 llvm-size：本机没有 llvm-size"),
    }
}
