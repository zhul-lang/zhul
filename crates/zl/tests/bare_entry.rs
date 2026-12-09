//! 真机档的**入口可达性**与**启动路径**（《实际使用问题记录》U1/U2/U3）。
//!
//! 背景：真机档的 `zl_main` 只调**任务**与**中断**，而 `bench()` 这类零参入口只在
//! 宿主档的 `--stats` / `zl test` 下被调用。于是"只为 `--stats` 写的核"编出来的固件
//! 上电后只会空转，而且**一声不吭** —— 这类问题在宿主档完全不暴露。
//!
//! U2 的结论是**误报**：`for(;;){}` 编出来的 `E7FE` 就是原地自旋（`b .`），
//! 是观测工具的反汇编把 16 位分支的基址写成了 `addr + 2`（应为 `addr + 4`）。
//! 下面用第三方反汇编器（llvm-objdump）把这条**钉住**，免得以后再被误判一次。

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

/// 每个测试**独立的工作目录**（`target/zl-e2e/builds/<测试名>-<example>/`）。
///
/// `zl build` 的产物目录是相对 **cwd** 的 `target/zl-build/<slug>/`
/// （`crates/zl/src/main.rs`：`let dir = PathBuf::from("target/zl-build")…`）。
/// `cargo test` 在同一个二进制里**并发**跑测试，两个测试构建同一个 example 就会
/// 互删/互写同一个 slug 目录 ⇒ 读到半份产物（实测 `startup_spin…` 偶发
/// "No such file or directory"）。把 cwd 按**测试名**分开，输入走绝对路径，
/// 产物就落在各自的工作目录里，谁也不用等谁。
fn work_dir(example: &str) -> PathBuf {
    let root = workspace_root();
    let test = std::thread::current().name().unwrap_or("test").to_string();
    let safe: String = test
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let dir = root
        .join("target/zl-e2e/builds")
        .join(format!("{safe}-{example}"));
    std::fs::create_dir_all(&dir).expect("建独立构建目录");
    dir
}

/// 构建一个 examples/ 下的核，返回（是否成功, 输出, 产物目录）。
fn build_example(name: &str) -> (bool, String, PathBuf) {
    let root = workspace_root();
    let wd = work_dir(name);
    let input = root.join(format!("examples/{name}/main.zl"));
    let out = Command::new(zl())
        .args(["build", "--target", "thumbv7m-none-eabi"])
        .arg(&input)
        .current_dir(&wd)
        .output()
        .expect("运行 zl build");
    let slug = wd
        .join("target/zl-build")
        .join(format!("thumbv7m-debug-{name}-main"));
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
        slug,
    )
}

/// U1 + U3：没有真机档入口时，必须在**构建期**点名，并把被回收的函数列出来。
#[test]
fn no_firmware_entry_is_reported_at_build_time() {
    let (ok, out, _) = build_example("bench-kernel");
    assert!(ok, "告警不该让构建失败：{out}");
    assert!(out.contains("W8001"), "应给出正式诊断码：{out}");
    assert!(out.contains("没有真机档入口"), "{out}");
    // U3：要点名"定义了但没接进调度"的语言层函数（链接后就查不出来了）
    assert!(out.contains("bench"), "应点名 bench 未被引用：{out}");
    assert!(
        out.contains("--stats"),
        "应解释零参入口只在 --stats 下被调用：{out}"
    );
}

/// 对照组：有任务会调用语言层函数的核，不该报这个告警。
#[test]
fn a_kernel_with_tasks_has_a_reachable_entry() {
    let (ok, out, _) = build_example("blink");
    assert!(ok, "{out}");
    assert!(!out.contains("W8001"), "有任务的核不该报无入口：{out}");
    assert!(out.contains("入口可达性"), "应打印可达性一节：{out}");
    assert!(out.contains("可达"), "{out}");
}

/// U2 的回归：`Reset_Handler` 尾部的 `for(;;){}` 必须是**原地自旋**（`b .`）。
///
/// 判据是第三方反汇编器的解码结果：`e7fe` 在地址 X 处，目标应等于 X 自身。
/// 本地没有 llvm-objdump 时跳过（并说明——不静默通过）。
#[test]
fn startup_spin_is_a_real_self_branch() {
    let (ok, out, dir) = build_example("bench-kernel");
    assert!(ok, "{out}");
    let elf = dir.join("app.elf");
    assert!(elf.exists(), "应有产物：{}", elf.display());

    let objdump = [
        "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/llvm-objdump",
        "/opt/homebrew/opt/llvm/bin/llvm-objdump",
        "/usr/local/opt/llvm/bin/llvm-objdump",
    ]
    .into_iter()
    .find(|p| Path::new(p).exists());
    let Some(objdump) = objdump else {
        eprintln!(
            "跳过：本机没有 llvm-objdump，无法核对 Thumb 分支编码。\
             （用 `arm-none-eabi-objdump -d` 看 `Reset_Handler` 的收尾即可复核）"
        );
        return;
    };
    let dis = Command::new(objdump)
        .args(["-d", "--triple=thumbv7m-none-eabi"])
        .arg(&elf)
        .output()
        .expect("运行 llvm-objdump");
    let text = String::from_utf8_lossy(&dis.stdout).to_string();
    let tail: Vec<&str> = text
        .lines()
        .skip_while(|l| !l.contains("<Reset_Handler>:"))
        .take_while(|l| !l.trim().is_empty() && !l.contains("<Default_Handler>:"))
        .collect();
    assert!(!tail.is_empty(), "应能反汇编 Reset_Handler：{text}");

    // 找 `e7fe`（`b .` 的标准编码），核对目标等于自身
    let mut checked = 0;
    for line in &tail {
        let Some((addr, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(addr.trim(), 16) else {
            continue;
        };
        if !rest.trim_start().starts_with("e7fe") {
            continue;
        }
        // 形如 `b 0x8000236 <Reset_Handler+0x6a> @ imm = #-0x4`
        let target = rest.split_whitespace().find_map(|t| {
            t.strip_prefix("0x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
        });
        if let Some(target) = target {
            assert_eq!(
                target, addr,
                "`e7fe` 必须是原地自旋（b .），实际跳到 {target:#x}：{line}"
            );
            checked += 1;
        }
    }
    assert!(
        checked > 0,
        "应在 Reset_Handler 里找到 `e7fe` 自旋：{tail:?}"
    );
}
