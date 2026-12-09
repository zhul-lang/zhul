//! **`Can.last_error()`：错误码快照**（task-176）—— spec 提升 + C 宿主真跑 + 真机档点名。
//!
//! **错误码语义（新增 spec 定义，见 `spec/stdlib.md §2.3`）**：`u32` 位掩码，`0` = 无错；
//! `bit0` = 位错误（bit error）、`bit1` = 格式错误（form error）、`bit2` = ACK 错误
//! （acknowledgement error）、`bit3` = 总线关闭（bus-off）。位定义是**语言层稳定语义**，
//! **不暴露芯片寄存器位**。
//!
//! 来源：宿主假模型（FakeCan）由 `inject_error(bits)` / `inject_busoff()` 注入；
//! `send()` 遇注入的 `BusError` 时自动记 `bit2`，且与 `on bus.error` 事件**共用同一份快照**
//! （事件触发时 `bus.last_error()` 读到同一份）。**真机档**：C 端没有芯片 CAN 驱动 ⇒ cgen 在
//! `Can` 声明处声明级 `E8002` 点名（未做 ✗；**真板未验证 ✗**）。
//!
//! 反空转：把宿主 `can_last_error` 的位映射写反/`inject_busoff` 漏设 bit3 ⇒ 本文件真跑断言红。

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

fn fixture(tag: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/can-last-error-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let chip = workspace_root().join("packages/chip/st/stm32f103c8t6");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/can-last-error-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写 zl.toml");
    dir
}

fn write(dir: &Path, name: &str, src: &str) {
    std::fs::write(dir.join(name), src).expect("写源文件");
}

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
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

const PRELUDE: &str = "periph bus: Can(bitrate = 500_000)\n\n\
                       state S = {\n  e: u32 = 0\n  errors: u16 = 0\n}\n\n\
                       fn main() {}\n\n";

/// ① 快照注入：无错 ⇒ 0；`inject_error(1)` ⇒ bit0=1；`inject_error(6)` ⇒ bits1:2=6；
/// `inject_busoff()` ⇒ bit3=8；`inject_error(0)` ⇒ 清回 0。**逐值真跑断言**。
#[test]
fn can_last_error_snapshot_reflects_injected_bits() {
    let dir = fixture("bits");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"last_error：错误码快照注入\" {{\n\
             \x20 bind bus = FakeCan()\n\
             \x20 assert bus.last_error() == 0u32\n\
             \x20 bus.inject_error(1u32)\n\
             \x20 assert bus.last_error() == 1u32\n\
             \x20 bus.inject_error(6u32)\n\
             \x20 assert bus.last_error() == 6u32\n\
             \x20 bus.inject_busoff()\n\
             \x20 assert bus.last_error() == 8u32\n\
             \x20 bus.inject_error(0u32)\n\
             \x20 assert bus.last_error() == 0u32\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "`Can.last_error()` 快照注入应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// ② 与 `on bus.error` 事件**同一份快照**：`error_after(0)` 让发送遇 `BusError` ⇒
/// 事件在下一拍触发，处理器里 `bus.last_error()` 应读到 **bit2（ACK 错误 = 4）**。
#[test]
fn can_error_event_and_last_error_share_the_snapshot() {
    let dir = fixture("event");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}on bus.error {{\n\
             \x20 state.errors = state.errors +% 1u16\n\
             \x20 state.e = bus.last_error()\n\
             }}\n\n\
             test \"error 事件与 last_error 同快照\" {{\n\
             \x20 bind bus = FakeCan()\n\
             \x20 assert bus.last_error() == 0u32\n\
             \x20 bus.error_after(0u32)\n\
             \x20 match bus.send(0x101u32, false, false, [0x01u8]) {{\n\
             \x20   Ok => {{}}\n\
             \x20   MailboxFull => {{}}\n\
             \x20   BusError => {{}}\n\
             \x20 }}\n\
             \x20 step(1ms)\n\
             \x20 assert state.errors == 1u16\n\
             \x20 assert state.e == 4u32\n\
             \x20 assert bus.last_error() == 4u32\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "error 事件与 last_error 同快照应真跑通过：{out}");
    assert!(out.contains("-> BusError"), "发送轨迹应有 BusError：{out}");
}

/// ③ **真机档点名**：同一程序构建到真机目标（`thumbv7m-none-eabi`）⇒ `Can` 声明级
/// `E8002`（C 端没有芯片 CAN 驱动，`last_error` 不能假装可用）。
#[test]
fn can_last_error_is_rejected_on_real_target() {
    let dir = fixture("bare");
    write(
        &dir,
        "main.zl",
        "periph bus: Can(bitrate = 500_000)\n\n\
         state S = {\n  e: u32 = 0\n}\n\n\
         fn main() {\n  state.e = bus.last_error()\n}\n",
    );
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "main.zl"],
    );
    assert!(
        !ok,
        "真机档 `Can.last_error()` 必须被拒绝（无芯片 CAN 驱动）：{out}"
    );
    assert!(out.contains("E8002"), "应点名 E8002：{out}");
    assert!(
        out.contains("CAN") || out.contains("Can"),
        "诊断应说清是 Can 族缺驱动：{out}"
    );
}
