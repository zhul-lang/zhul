//! `PwmPair` / `PwmCapture` / `Can` 的目标档板级证据测试（对应缺陷 D5 / §8）。
//!
//! - `PwmPair` 与 `PwmCapture`：通过真实板级包 `espressif/esp32s3_n16r8` 导出的
//!   `board.pwm_pair1` / `board.pwm_cap1`（出处：ESP32-S3 Datasheet v2.2 p.16 + TRM 第 36 章），
//!   在目标档 `--target espressif/xtensa-lx7` 编译出真实的 Xtensa 产物。
//! - `Can`：`st/stm32f103c8t6` 的 SVD 有 `CAN1`（`0x40006400`，`STM32F103.svd:14326-14330`），
//!   但芯片包尚无 `zl_can_*` C 驱动，因此在 `thumbv7m-none-eabi` 真机档必须明确报 `E8002`
//!   （不静默生成空桩，也不推到链接期未定义符号）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn zl_bin() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn make_s3_project(tag: &str, main_src: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/board-periph-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create e2e dir");
    let toml = format!(
        "[package]\nname = \"test/board-periph-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"板级外设目标档证据\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
         authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
         \"espressif/esp32s3_n16r8\" = {{ path = \"{}\" }}\n\
         \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
        root.join("packages/board/espressif/esp32s3_n16r8")
            .display(),
        root.join("packages/chip/espressif/esp32s3").display(),
    );
    std::fs::write(dir.join("zl.toml"), toml).expect("write zl.toml");
    std::fs::write(dir.join("main.zl"), main_src).expect("write main.zl");
    dir
}

#[test]
fn esp32s3_board_pwm_pair_target_build() {
    let dir = make_s3_project(
        "pwm-pair",
        "import \"espressif/esp32s3_n16r8\" as board\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 1_000) on (board.pwm_a, board.pwm_b)\n\n\
         fn main() {\n  drv.set(50u8)\n}\n",
    );
    let out = Command::new(zl_bin())
        .args([
            "build",
            "--target",
            "espressif/xtensa-lx7",
            dir.join("main.zl").to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run zl build");
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success(),
        "ESP32-S3 板级 PwmPair 目标档构建应成功：\n{log}"
    );
    assert!(
        log.contains("app.bin") || log.contains("已生成") || log.contains("esp32s3"),
        "构建输出应包含目标产物信息：\n{log}"
    );
}

#[test]
fn esp32s3_board_pwm_capture_target_build() {
    let dir = make_s3_project(
        "pwm-capture",
        "import \"espressif/esp32s3_n16r8\" as board\n\n\
         periph cap: PwmCapture(edge = 1) on board.pwm_cap1\n\n\
         state S = {\n  ticks: u32 = 0\n}\n\n\
         fn main() {\n  state.ticks = cap.read_ticks()\n}\n",
    );
    let out = Command::new(zl_bin())
        .args([
            "build",
            "--target",
            "espressif/xtensa-lx7",
            dir.join("main.zl").to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run zl build");
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success(),
        "ESP32-S3 板级 PwmCapture 目标档构建应成功：\n{log}"
    );
    assert!(
        log.contains("app.bin") || log.contains("已生成") || log.contains("esp32s3"),
        "构建输出应包含目标产物信息：\n{log}"
    );
}

#[test]
fn bluepill_can_target_reports_e8002_explicitly() {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/board-periph-can-e8002");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create e2e dir");
    let toml = format!(
        "[package]\nname = \"test/board-periph-can\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"CAN 真机档未实现点名检查\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
         authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
         \"zhul/bluepill\" = {{ path = \"{}\" }}\n\
         \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
        root.join("packages/board/zhul/bluepill").display(),
        root.join("packages/chip/st/stm32f103c8t6").display(),
    );
    std::fs::write(dir.join("zl.toml"), toml).expect("write zl.toml");
    std::fs::write(
        dir.join("main.zl"),
        "import \"zhul/bluepill\" as board\n\n\
         periph bus: Can(bitrate = 500_000)\n\n\
         every 100ms {\n  let _ = bus.last_error()\n}\n",
    )
    .expect("write main.zl");

    let out = Command::new(zl_bin())
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            dir.join("main.zl").to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run zl build");
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !out.status.success(),
        "Can 真机档尚无芯片驱动，不应假装构建成功"
    );
    assert!(
        log.contains("E8002") && log.contains("Can"),
        "Can 真机档必须明确报 E8002：\n{log}"
    );
}
