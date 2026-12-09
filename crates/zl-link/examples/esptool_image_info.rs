//! 用**官方 esptool** 解析我们产出的 ESP 应用镜像（host 侧校验，不进构建依赖）。
//!
//! 用法（`ZL_ESPTOOL_PYTHONPATH` 指向工作区里 `.tooling/esptool` 的**父目录**）：
//!
//! ```text
//! ZL_ESPTOOL_PYTHONPATH=.tooling/esptool \
//!   cargo run -p zl-link --example esptool_image_info -- \
//!     target/zl-build/rv32imc-release-blink-c3-main/app.espimage.bin
//! ```
//!
//! 为什么做成 example 而不是测试：**它需要工作区里装了 esptool**（或系统里有），
//! 而仓库的测试必须在没有它的机器上也全绿。可执行断言那一半在
//! `crates/zl/tests/esp_image.rs`（不依赖 esptool）。
//!
//! 若本机既没有 `esptool` 命令也没有 `ZL_ESPTOOL_PYTHONPATH`，它会**明确说"未验证"**并返回
//! 非零 —— 不做"看起来跑了"的假通过。
use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = args.first() else {
        eprintln!("用法：esptool_image_info <app.espimage.bin>");
        std::process::exit(2);
    };
    let py = std::env::var("ZL_ESPTOOL_PYTHONPATH").unwrap_or_default();
    let mut cmd = if py.is_empty() {
        // 系统里有 esptool 命令
        let mut c = Command::new("esptool");
        c.arg("image_info");
        c
    } else {
        let mut c = Command::new("python3");
        c.env("PYTHONPATH", &py)
            .args(["-m", "esptool", "image_info"]);
        c
    };
    cmd.arg(path);
    match cmd.output() {
        Ok(o) => {
            print!("{}", String::from_utf8_lossy(&o.stdout));
            eprint!("{}", String::from_utf8_lossy(&o.stderr));
            if !o.status.success() {
                eprintln!("（esptool image_info 退出码 {:?}）", o.status.code());
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("未用厂商工具验证：本机找不到 esptool（{e}）");
            eprintln!(
                "安装到工作区内：python3 -m pip install --target .tooling/esptool esptool；\
                 然后设 ZL_ESPTOOL_PYTHONPATH=.tooling/esptool"
            );
            std::process::exit(1);
        }
    }
}
