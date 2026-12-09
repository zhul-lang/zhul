//! 把**我们的打包器**与**官方 esptool 的 `elf2image`** 对同一份 ELF 的输出逐字节比对。
//!
//! 这是"照 `bin_image.py` 实现"这句话唯一的硬证据：同一输入、同一参数，
//! 两个实现的输出必须一模一样。工程实践上它比"读源码照着写"强得多 ——
//! 段表、对齐填充、校验和、附加 SHA-256 只要有一处理解错，这里就会红。
//!
//! 用法（需要工作区里装了 esptool）：
//!
//! ```text
//! cargo run -p zl-link --example compare_with_esptool -- \
//!   target/zl-build/rv32imc-release-blink-c3-main/app.elf
//! ```
//!
//! 环境变量 `ZL_ESPTOOL_PYTHONPATH` 指向 `.tooling/esptool`（pip 的 `--target` 目录）；
//! 不设就用系统里的 `esptool`。本机两者都没有时**明确报"未运行"并退出码 2**（不假装通过）。
use std::path::Path;
use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(elf_path) = args.first() else {
        eprintln!("用法：compare_with_esptool <app.elf>");
        std::process::exit(2);
    };
    let elf = std::fs::read(elf_path).expect("读 ELF");
    // ESP32-C3 的镜像参数（与 `packages/chip/espressif/esp32c3/chip.toml` 的
    // `[image.esp_app]` 同源；这里写死是因为本示例要**对着 esptool 的 C3 目标**比，
    // 不是走包配置的真链路 —— 真链路由 `zl build` 覆盖）。
    let cfg = zl_esp_image::image::EspImageConfig {
        chip_id: 5,
        flash_mode: 0,
        flash_size_freq: 0,
        append_digest: true,
        flash_windows: [(0x4200_0000, 0x4280_0000), (0x3C00_0000, 0x3C80_0000)],
        mmu_page_align: 65536,
    };
    let segs = zl_link::parse_program_headers(&elf);
    let ours =
        zl_esp_image::image::pack_esp_app_image(&segs, &elf, &cfg).expect("打包我们自己的镜像");

    let theirs_path = Path::new("/tmp").join("esptool-elf2image.bin");
    let py = std::env::var("ZL_ESPTOOL_PYTHONPATH").unwrap_or_default();
    let mut cmd = if py.is_empty() {
        let mut c = Command::new("esptool");
        c.args(["--chip", "esp32c3", "elf2image", "--flash_mode", "qio"])
            .args(["--flash_size", "1MB", "--flash_freq", "40m"])
            // 按**程序头**（PT_LOAD）而不是段头：我们的 ELF 里 `.text.init` 与 `.text` 是
            // 两个节、同一个页，esptool 按节走会直接拒绝（那是它的链接脚本约定）；
            // 按段走才是与 `pack_esp_app_image` 同一套输入。
            .arg("--use_segments")
            .arg("-o")
            .arg(&theirs_path);
        c
    } else {
        let mut c = Command::new("python3");
        c.env("PYTHONPATH", &py).args([
            "-m",
            "esptool",
            "--chip",
            "esp32c3",
            "elf2image",
            "--flash_mode",
            "qio",
            "--flash_size",
            "1MB",
            "--flash_freq",
            "40m",
            "--use_segments",
            "-o",
        ]);
        c.arg(&theirs_path);
        c
    };
    let out = match cmd.arg(elf_path).output() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("未运行：本机找不到 esptool（{e}）");
            std::process::exit(2);
        }
    };
    if !out.status.success() {
        eprintln!("esptool elf2image 失败：");
        eprintln!("{}", String::from_utf8_lossy(&out.stderr));
        std::process::exit(2);
    }
    let theirs = std::fs::read(&theirs_path).expect("读 esptool 的输出");
    println!(
        "我们的镜像：{} 字节（{} 段）",
        ours.bytes.len(),
        ours.segment_count
    );
    println!("esptool    ：{} 字节", theirs.len());
    if ours.bytes == theirs {
        println!("✓ 逐字节相同（{} 字节）", ours.bytes.len());
        return;
    }
    eprintln!("✗ 不一致");
    let n = ours.bytes.len().min(theirs.len());
    for i in 0..n {
        if ours.bytes[i] != theirs[i] {
            eprintln!(
                "首个不同字节 @0x{i:06X}：我们 {:02X} / esptool {:02X}",
                ours.bytes[i], theirs[i]
            );
            let lo = i.saturating_sub(16);
            let hi = (i + 16).min(n);
            eprintln!(
                "我们    [0x{lo:06X}..0x{hi:06X}] {:02X?}",
                &ours.bytes[lo..hi]
            );
            eprintln!("esptool [0x{lo:06X}..0x{hi:06X}] {:02X?}", &theirs[lo..hi]);
            break;
        }
    }
    std::process::exit(1);
}
