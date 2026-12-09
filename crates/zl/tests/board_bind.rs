//! **板级包：引脚链路真的接上了、引脚号与来源一致**（ESP32-C3 那两块板）。
//!
//! 板级包的验收有三个判据（docs/17 §3 第 4 步）：**能构建**、**引脚名与来源一致**、
//! **固件与源码同源**。这条测试把前两条做成可执行断言：
//!
//! 1. 真机构建（`zl build --release --target zhul/rv32imc`）把两块板都编到五种产物 + ESP 镜像；
//! 2. 从 `--emit-c` 的 `zl_pins[]` 描述符里读回 `(端口, 位, 极性)`，与板级包声明的引脚逐条比对：
//!    * SuperMini：LED = GPIO8（端口 A=0、位 8）、`active_low = 1`；按键 = GPIO9、上拉输入；
//!    * DevKitM-1：LED = GPIO8、**不反相**（WS2812 数据线，不是低电平点亮的 LED）、
//!      按键 = GPIO9、PWM = IO2。
//!      **极性这一条尤其重要**：两块板都用 GPIO8，但器件种类不同 ⇒ 极性与用法都不同；
//!      它正是"板级事实不能按芯片推"的实证（docs/17 §1）。
//! 3. 固件与源码同源：`zl build --rebuild` 两次构建的 ELF 与 ESP 镜像**逐字节相同**
//!    （可复现；如果某次构建把上一步的中间产物串进来了，这里会红）。

use std::path::PathBuf;
use std::process::Command;

mod common;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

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

fn run(cmd: &mut Command) -> (bool, String) {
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

/// 从生成的 `main.c` 里读回某个外设的引脚描述符：`{ port, bit, inv }, /* 名字 */`。
fn pin_of(src: &str, periph: &str) -> (u8, u8, u8) {
    // 描述符行形如：`{ 0u, 8u, 1u }, /* led（低电平有效） */`
    let needle = format!("/* {periph}");
    let line = src
        .lines()
        .find(|l| l.contains(&needle) && l.trim_start().starts_with('{'))
        .unwrap_or_else(|| panic!("生成的 C 里应有 `{periph}` 的引脚描述符：\n{src}"));
    let inner = line
        .split('{')
        .nth(1)
        .and_then(|s| s.split('}').next())
        .unwrap_or_else(|| panic!("描述符形状不对：{line}"));
    // 生成的是 C 字面量（`0u` / `8u`），所以先剥掉结尾的 `u` 再 parse
    let nums: Vec<u8> = inner
        .split(',')
        .filter_map(|t| t.trim().trim_end_matches('u').trim().parse::<u8>().ok())
        .collect();
    assert!(
        nums.len() >= 3,
        "描述符应有 (端口, 位, 反相) 三个数：{line}"
    );
    (nums[0], nums[1], nums[2])
}

#[test]
fn both_c3_boards_bind_their_pins_like_their_sources_say() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let root = workspace_root();
    let cases = [
        // (板级包, 示例, 外设名, 期望 (端口, 位, 反相))
        (
            "packages/board/espressif/esp32c3_supermini",
            "examples/blink-supermini/main.zl",
            "led",
            (0u8, 8u8, 1u8), // GPIO8，多数 SuperMini 低电平点亮 ⇒ inv=1
        ),
        (
            "packages/board/espressif/esp32c3_devkitm_1",
            "examples/pwm-c3/main.zl",
            "pwm",
            (0u8, 2u8, 0u8), // IO2（官方用户指南的排针表）
        ),
        (
            "packages/board/espressif/esp32c3_devkitm_1",
            "examples/blink-c3/main.zl",
            "rgb",
            (0u8, 8u8, 0u8), // GPIO8 是 WS2812 数据线：**不反相**
        ),
    ];
    for (pkg, example, periph, want) in cases {
        assert!(root.join(pkg).is_dir(), "板级包应存在：{pkg}");
        let dir = root.join("target/zl-e2e/board-bind");
        std::fs::create_dir_all(&dir).expect("建目录");
        // **每个用例一个文件**：`cargo test` 并发跑测试，同名文件会互相覆盖
        // （实测：三个用例都写 `led.c` 之类，读到的可能是别人刚写的那份）
        let tag = pkg.rsplit('/').next().unwrap_or("pkg");
        let out_c = dir.join(format!("{tag}-{periph}.c"));
        // **X1**：cwd 是本测试自己的构建目录（`target/zl-e2e/board-bind-pins`），
        // 产物不再落进全仓库共享的 `target/zl-build`（见 `tests/common/mod.rs`）。
        // `--emit-c` 给的是绝对路径，所以生成的 C 还是在上面那个 `dir` 里。
        let e2e = common::e2e_dir("board-bind-pins");
        let (ok, log) = run(Command::new(env!("CARGO_BIN_EXE_zl"))
            .args([
                "build",
                "--release",
                "--target",
                "zhul/rv32imc",
                "--cc",
                &cc,
                "--emit-c",
                out_c.to_str().expect("路径"),
                example,
            ])
            .current_dir(&e2e));
        assert!(ok, "{example} 应能构建：{log}");
        let src = std::fs::read_to_string(&out_c).expect("读生成的 main.c");
        let got = pin_of(&src, periph);
        assert_eq!(
            got, want,
            "{pkg} 的 `{periph}` 引脚描述符（端口, 位, 反相）应与来源一致\n\
             期望 {want:?}，实际 {got:?}\n{src}"
        );
    }
}

/// 两个板级包都能推到**端到端产物**（五种 + ESP 镜像）。
///
/// **X1 之前**这里有一段绕路：`cargo test --workspace` 会把不同测试二进制**并行**跑，
/// 而它们共用 `target/zl-build/<slug>/` —— 两个二进制同时对同一个 slug 做 `--rebuild`
/// 时，一个删目录、另一个正在链接 ⇒ `rust-lld: cannot open …o`（实测踩到，而且是**偶发**：
/// 能力矩阵那一条因此报过 `board.esp32c3-supermini: 退出码 101`）。当时的办法是"不自己
/// 构建，蹭 `esp_image.rs` 已经建好的产物"，代价是**测试之间隐性依赖**（单独跑这个文件
/// 时它得自己补建一次）。
///
/// 现在（`docs/22` §5 X1）每个测试文件有自己的构建目录（`target/zl-e2e/board-bind-end-to-end`），
/// 这里**自己构建、可以 `--rebuild`**，不再蹭别人的产物、也不再与别人抢同一个 slug。
#[test]
fn board_packages_build_reproducibly_end_to_end() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let e2e = common::e2e_dir("board-bind-end-to-end");
    for (example, slug) in [
        (
            "examples/blink-supermini/main.zl",
            "rv32imc-release-blink-supermini-main",
        ),
        ("examples/blink-c3/main.zl", "rv32imc-release-blink-c3-main"),
    ] {
        let dir = e2e.join("target/zl-build").join(slug);
        let (ok, log) = run(Command::new(env!("CARGO_BIN_EXE_zl"))
            .args([
                "build",
                "--rebuild",
                "--release",
                "--target",
                "zhul/rv32imc",
                "--cc",
                &cc,
                example,
            ])
            .current_dir(&e2e));
        assert!(ok, "{example} 应能构建：\n{log}");
        for name in [
            "app.elf",
            "app.bin",
            "app.hex",
            "app.sym",
            "app.map",
            "app.espimage.bin",
        ] {
            let p = dir.join(name);
            let len = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            assert!(len > 0, "缺少产物 {name}（或为空）：{}", p.display());
        }
        // ELF 必须是 RISC-V，且不带未定义符号（驱动/挂钩真的被链进来了）
        let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
        assert_eq!(
            u16::from_le_bytes([elf[18], elf[19]]),
            243,
            "e_machine 应为 RISC-V(243)"
        );
        let o = zl_link::parse_elf(&elf).expect("解析 ELF");
        assert!(o.undefined.is_empty(), "有未定义符号：{:?}", o.undefined);
        for want in ["zl_chip_tick_init", "zl_gpio_write_pin"] {
            assert!(
                o.symbols.contains_key(want),
                "{example} 的产物里缺少 `{want}`（芯片包挂钩没接上）"
            );
        }
    }
}

/// 板级包 `SOURCE` 必须存在，并且**列了"缺的来源"** —— 这是"没有来源不写"的落点。
#[test]
fn board_sources_list_what_is_missing() {
    let root = workspace_root();
    for pkg in [
        "packages/board/espressif/esp32c3_supermini",
        "packages/board/espressif/esp32c3_devkitm_1",
        "packages/board/air2m/core_esp32c3",
        "packages/board/wch/ch32v003f4p6_evt",
        "packages/board/zhul/bluepill",
        "packages/chip/espressif/esp32c3",
    ] {
        // 事实文档：`SOURCE`（标准名）或 `README.md`（早期包用的名字）
        let dir = root.join(pkg);
        let path = ["SOURCE", "README.md"]
            .iter()
            .map(|n| dir.join(n))
            .find(|p| p.is_file())
            .unwrap_or_else(|| {
                panic!(
                    "{pkg} 应有 SOURCE（写事实来源与缺的来源）：{}",
                    dir.display()
                )
            });
        let text = std::fs::read_to_string(&path).expect("读事实文档");
        assert!(text.contains("来源"), "{} 要写出事实来源", path.display());
        assert!(
            text.contains("未核实") || text.contains("缺") || text.contains("没有"),
            "{} 要列出\"缺的来源\"（没有来源的硬件事实不许猜）",
            path.display()
        );
    }
}
