//! **aosong/dht（DHT11 / DHT22 / AM2302）驱动**的验收：**全部无硬件**。
//!
//! 本文件把包内 14 个 `test` 块搬进 CI，并对真机档做三条直接断言：
//!   ① `zl build --target thumbv7m-none-eabi examples/dht22-read/src/main.zl` 出 ELF，
//!      `parse_elf` 的未定义符号 **0**；
//!   ② 有 `llvm-nm` 时再核一遍：`llvm-nm -u` **空**；
//!   ③ **包静态 RAM = 0**：`llvm-nm -S` 里没有任何 `aosong_dht*` 的 `b`/`B`/`d`/`D`
//!      符号（包自己的符号只应是函数 `t`/`T`）；`llvm-size` 的 `.data` 必须是 **0**。
//!      调用方的 `zl_state` 是示例的，不是包的。
//!
//! 生成物里另核三件与电气/接口有关的事：`zl_pin_od[] = { 1u }`（DATA 走**开漏**）、
//! `zl_gpio_init_pin_od` 真的被调用、`read` 的调用带着 `MODEL_DHT22` 常量。
//!
//! **未验证**：真器件 / 真板 —— 没有 DHT11、没有 DHT22、没有逻辑分析仪；
//! 上面的断言只证明「时序/解码在宿主档对」「生成物与链接产物对」，不证明接上器件就能读。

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

/// ① 包内 14 个测试全过，并逐条要求"期望值写在测试名里"的证据行。
#[test]
fn dht_package() {
    let root = workspace_root();
    let dir = root.join("packages/driver/aosong/dht");
    let (ok, out) = run(&dir, &["test", "src/lib.zl"]);
    assert!(
        ok,
        "aosong/dht 的 `zl test` 应全过：\n{}",
        out.lines().take(80).collect::<Vec<_>>().join("\n")
    );
    assert!(
        out.contains("全部 14 个测试通过"),
        "aosong/dht 应有 14 个测试全过：\n{out}"
    );
    for line in [
        // 起始信号：两个型号各自的起始低电平
        "起始信号时序：DHT11 先低 18000µs、DHT22 先低 1000µs",
        // 响应 80+80 被接受 / 50µs 被拒
        "整帧回放 DHT22（55.5%RH / -12.3℃）：OK，响应 80+80 被接受",
        "响应不合格 ⇒ NO_RESPONSE（响应低只有 50µs；不把 50 当成 80）",
        // 40 位逐位解码（脉宽脚本 ⇒ 字节）
        "40 位逐位解码：DHT11 的脉宽脚本（26µs=0 / 70µs=1）⇒ 35 00 18 00 4D",
        // 校验和：正确 + 改一位
        "校验和：正确通过；改一位 ⇒ BAD_CHECKSUM，且 out 一个字节都不改",
        "整帧回放：改一位（校验和不动）⇒ BAD_CHECKSUM，out 不被改写",
        // 负温度：DHT22 符号位 / DHT11 算例
        "DHT22 负温度：最高位是符号（80 7B ⇒ -12.3℃）；正温度 01 5F ⇒ 35.1℃",
        "DHT11 负温度：18 8C ⇒ -24.12℃（中文版 §5.2 算例），校验和 D9 对得上",
        // 三条具名错误
        "BUS_TIMEOUT：响应低电平拉死 200µs（>150 上限）",
        "TOO_SOON：间隔未到不阻塞（不写总线、不等待）；2s 后可读",
        "BAD_MODEL：型号不认识时点名返回，不猜默认型号、不碰总线",
    ] {
        assert!(
            out.contains(line),
            "aosong/dht 的输出里缺少这行证据：\n  期望：{line}\n实际：\n{out}"
        );
    }
}

/// ② 真机档：ELF + 开漏引脚配置 + 未定义符号 0 + 包静态 RAM 0。
#[test]
fn dht_example_elf() {
    let root = workspace_root();
    let emit = root.join("target/zl-e2e/dht22-read.c");
    std::fs::create_dir_all(emit.parent().expect("父目录")).expect("建目录");
    let (ok, out) = run(
        &root,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            emit.to_str().expect("路径"),
            "examples/dht22-read/src/main.zl",
        ],
    );
    assert!(ok, "examples/dht22-read 的真机档应构建成功：\n{out}");

    let elf = root.join("target/zl-build/thumbv7m-debug-src-main/app.elf");
    assert!(elf.is_file(), "没有产物 ELF：{}", elf.display());
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "examples/dht22-read 的产物里有未定义符号：{:?}",
        obj.undefined
    );
    for sym in [
        "zl_fn_aosong_dht__read",
        "zl_fn_aosong_dht__read_frame",
        "zl_fn_aosong_dht__dht22_t_milli",
        "SysTick_Handler",
    ] {
        assert!(
            obj.symbols.contains_key(sym),
            "产物里没有符号 `{sym}`；符号表前 40 个：{:?}",
            obj.symbols.keys().take(40).collect::<Vec<_>>()
        );
    }

    // 生成物：DATA 走开漏（zl_pin_od = 1），且初始化真的分派到 zl_gpio_init_pin_od；
    // read 的调用带着 DHT22 型号常量（不是把型号写死在包里）。
    let text = std::fs::read_to_string(&emit).expect("读生成的 C");
    assert!(
        text.contains("static const u8 zl_pin_od[] = {\n  1u, /* line */\n};"),
        "生成物里 line 必须是开漏引脚（zl_pin_od = 1）：\n{text}"
    );
    assert!(
        text.contains("zl_gpio_init_pin_od(zl_pins[i].port, zl_pins[i].bit)"),
        "生成的 C 里没有开漏初始化调用：\n{text}"
    );
    assert!(
        text.contains("zl_fn_aosong_dht__read(ZL_PERIPH_line, ZL_CONST_aosong_dht__MODEL_DHT22"),
        "生成的 C 里 read 的调用没有带 DHT22 型号：\n{text}"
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
                        && name.starts_with("aosong_dht")
                    {
                        panic!("包的静态 RAM 不为 0：`{line}`");
                    }
                }
            }
            let pkg_syms: Vec<&str> = sized
                .lines()
                .filter(|l| l.contains("aosong_dht__"))
                .collect();
            assert!(
                !pkg_syms.is_empty(),
                "llvm-nm -S 里没有 aosong_dht__ 符号 —— 驱动主体没链进产物"
            );
            eprintln!(
                "llvm-nm -S：{} 个 aosong_dht__ 符号，全部是函数（包静态 RAM 0）",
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
                "静态 RAM {bss} B 不在 [16, 4096) 里（St 8 + Out 8 + 应用计数/状态）"
            );
        }
        None => eprintln!("跳过 llvm-size：本机没有 llvm-size"),
    }
}
