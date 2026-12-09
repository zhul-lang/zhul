//! **alps/rotary_encoder（EC11 类旋转编码器）**的验收：**全部无硬件**。
//!
//! 器件事实（出处见包内 `SOURCE`，两份 ALPS 公开资料）：
//!   · 输出是**两相 A 和 B**（EC11E18244AU 数据手册 p.1；波形图 p.2）
//!   · 去抖：p.3「Sliding Noise」——「At R=5kΩ Chattering: 3ms max. Bounce: 2ms max.」
//!     ⇒ 默认窗口 **3000µs**（取较大者）
//!   · 方向：**A 上升沿时 B 为低 ⇒ +1（顺时针）**、B 高 ⇒ −1（逆时针）；
//!     符号是本包的约定（ALPS 没给 CW/CCW 的文字），已写进 `SOURCE`/README
//!
//! 本文件把包内 7 个 `test` 块搬进 CI，并对真机档做三条直接断言：
//!   ① `zl build --target thumbv7m-none-eabi examples/rotary-encoder/src/main.zl` 出 ELF，
//!      `parse_elf` 的未定义符号 **0**；
//!   ② 有 `llvm-nm` 时再核一遍：`llvm-nm -u` **空**；
//!   ③ **包静态 RAM = 0**：`llvm-nm -S` 里没有任何 `alps_rotary_encoder*` 的
//!      `b`/`B`/`d`/`D`（包自己的符号只应是函数 `t`/`T`）；`llvm-size` 的 `.data` = **0**。
//!
//! 生成物里另核两件事：A/B 两脚按 **Gpio.Input** 配置（`ZL_KIND_GPIO_IN` 标志 16 +
//! `zl_gpio_init_input_pin` + 读钩子），去抖用的是 `us_since`（32 位回绕安全）与
//! 具名常量 `DEBOUNCE_US`。
//!
//! **未验证**：真器件 / 真板 —— 没有 EC11、没有逻辑分析仪；上面的断言只证明
//! 「正交/去抖/回绕在宿主档对」「生成物与链接产物对」，不证明接上编码器就能转。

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
fn encoder_package() {
    let root = workspace_root();
    let dir = root.join("packages/driver/alps/rotary_encoder");
    let (ok, out) = run(&dir, &["test", "src/lib.zl"]);
    assert!(
        ok,
        "alps/rotary_encoder 的 `zl test` 应全过：\n{}",
        out.lines().take(80).collect::<Vec<_>>().join("\n")
    );
    assert!(
        out.contains("全部 7 个测试通过"),
        "alps/rotary_encoder 应有 7 个测试全过：\n{out}"
    );
    for line in [
        // ① 顺时针 4 步
        "顺时针 4 步 ⇒ delta = +4（A 上升沿时 B 低），每次 4 个相位变化都照常返回 OK",
        // ② 逆时针 4 步（走 poll）
        "逆时针 4 步 ⇒ delta = −4（A 上升沿时 B 高），走 poll 入口",
        // ③ 抖动计数 + delta 不乱跳
        "抖动序列：3ms 内的 A 反复 ⇒ 计入 BOUNCED（2 次），delta 不乱跳；窗口外恢复",
        // ④ 边界：只动 B / A 下降沿 / 非法窗口
        "边界：只动 B / A 下降沿 / 两相同跳 ⇒ delta 不变、OK（同跳计入 AMBIGUOUS）；非法窗口 ⇒ BAD_ARG 不动状态",
        // ⑤ 可配置窗口
        "可配置窗口生效：5000µs 窗口把 4000µs 后的 A 上升判 BOUNCED（默认 3000 会接受）",
        // ⑥ 回绕
        "回绕安全：32 位 µs 计数跨过 2^32 时，去抖窗口仍按差值判（us_since）",
        // ⑦ 常量与首次调用
        "常量与判据：3ms 出处、窗口边界 1/50000、状态码、第一次调用只建立初始状态",
    ] {
        assert!(
            out.contains(line),
            "alps/rotary_encoder 的输出里缺少这行证据：\n  期望：{line}\n实际：\n{out}"
        );
    }
}

/// ② 真机档：ELF + A/B 输入脚配置 + 未定义符号 0 + 包静态 RAM 0。
#[test]
fn encoder_example_elf() {
    let root = workspace_root();
    let out_dir = root.join("target/zl-e2e/rotary-encoder");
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
            "examples/rotary-encoder/src/main.zl",
        ],
    );
    assert!(ok, "examples/rotary-encoder 的真机档应构建成功：\n{log}");
    assert!(elf.is_file(), "没有产物 ELF：{}", elf.display());

    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "examples/rotary-encoder 的产物里有未定义符号：{:?}",
        obj.undefined
    );
    for sym in [
        "zl_fn_alps_rotary_encoder__update",
        "zl_fn_alps_rotary_encoder__debounce_us",
        "zl_fn_alps_rotary_encoder__debounce_ok",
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

    // 生成物：A/B 两脚必须是 **Gpio.Input**（标志 16 = ZL_KIND_GPIO_IN），启动时配成
    // 输入并装读钩子；去抖是 `us_since`（回绕安全）+ 具名常量 `DEBOUNCE_US`。
    let text = std::fs::read_to_string(&emit).expect("读生成的 C");
    for pin in ["a", "b"] {
        assert!(
            text.contains(&format!("16u, /* {pin}（Gpio）")),
            "引脚 {pin} 应按输入配置（标志位 16 = ZL_KIND_GPIO_IN）：\n{text}"
        );
    }
    assert!(
        text.contains("zl_gpio_init_input_pin(zl_pins[i].port, zl_pins[i].bit, zl_pin_pull[i])"),
        "生成的 C 里没有输入脚初始化调用：\n{text}"
    );
    assert!(
        text.contains("zl_rt_set_gpio_read_hook(zl_gpio_read_hook_fn)"),
        "读输入要装读钩子：\n{text}"
    );
    assert!(
        text.contains("zl_us_since("),
        "去抖窗口的差值必须走 us_since（32 位回绕安全）：\n{text}"
    );
    assert!(
        text.contains("ZL_CONST_alps_rotary_encoder__DEBOUNCE_US"),
        "默认去抖窗口应使用具名常量 DEBOUNCE_US（3000µs，ALPS p.3）：\n{text}"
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
                        && name.starts_with("alps_rotary_encoder")
                    {
                        panic!("包的静态 RAM 不为 0：`{line}`");
                    }
                }
            }
            let pkg_syms: Vec<&str> = sized
                .lines()
                .filter(|l| l.contains("alps_rotary_encoder__"))
                .collect();
            assert!(
                !pkg_syms.is_empty(),
                "llvm-nm -S 里没有 alps_rotary_encoder__ 符号 —— 驱动主体没链进产物"
            );
            eprintln!(
                "llvm-nm -S：{} 个 alps_rotary_encoder__ 符号，全部是函数（包静态 RAM 0）",
                pkg_syms.len()
            );
        }
        None => eprintln!("跳过 llvm-nm：本机没有 llvm-nm（parse_elf 已断言未定义符号为空）"),
    }

    // `llvm-size`：.data 必须 0；.bss 只需装得下调用方的 St + Delta + 计数。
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
                (28..4096).contains(&bss),
                "静态 RAM {bss} B 不在 [28, 4096) 里（St 28 + Delta 4 + 应用计数/状态）"
            );
        }
        None => eprintln!("跳过 llvm-size：本机没有 llvm-size"),
    }
}
