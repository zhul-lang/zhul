//! **`on bus.frame` / `on bus.error` 事件（FakeCan、C 宿主真跑）**（task-133）。
//!
//! 机制（调研结论）：C 后端的事件是 **main 上下文轮询**——处理器函数在生成 C 里定义，
//! 每个节拍由 `zl_tick_body()` 按 `spec` 的 `poll` 模板轮询（`zl-cgen/src/lib.rs` 的
//! `emit_events`/`emit_tick_body`）。**`zl test` 默认不跑节拍循环**，但 `step(1ms)` 会调
//! `zl_step_ms()` → 逐毫秒执行同一个 `zl_tick_body()`（`zl-cgen/src/lib.rs:3251-3256`）
//! ⇒ 测试块里用 `step()` 驱动事件是**真实可触发路径**（不是假触发）。
//!
//! 语义：
//! * `frame`：**电平**——接收 FIFO 有未处理帧为真（处理器应 `recv()` 消费，否则下次 tick 还触发）；
//! * `error`：**边沿**——发送遇 `BusError` 后为真一次，轮询读到即清。
//!
//! **真机档未验证 ✗**：`Can` 声明在真机档被 cgen 声明级 `E8002` 点名（宿主才有假总线）。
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
    let dir = workspace_root().join(format!("target/zl-e2e/can-event-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let chip = workspace_root().join("packages/chip/st/stm32f103c8t6");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/can-event-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写 zl.toml");
    dir
}

fn write(dir: &Path, name: &str, src: &str) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, src).expect("写源文件");
    p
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

/// 公共前缀：一个 `Can` 总线 + 两个事件处理器（frame 里 `recv()` 取帧后逐字段记到 state）。
const PRELUDE: &str = "periph bus: Can(bitrate = 500_000)\n\n\
state S = {\n\
\x20 frames: u16 = 0\n\
\x20 errors: u16 = 0\n\
\x20 fid: u32 = 0\n\
\x20 flen: u8 = 0\n\
\x20 fdata0: u8 = 0\n\
}\n\n\
on bus.frame {\n\
\x20 match bus.recv() {\n\
\x20   Ok(f) => {\n\
\x20     state.frames = state.frames +% 1u16\n\
\x20     state.fid = f.id\n\
\x20     state.flen = f.len\n\
\x20     state.fdata0 = f.data[0]\n\
\x20   }\n\
\x20   Empty => {}\n\
\x20 }\n\
}\n\n\
on bus.error {\n\
\x20 state.errors = state.errors +% 1u16\n\
}\n\n\
fn main() {}\n\n";

/// ① 有帧 ⇒ `frame` 事件触发一次；处理器内 `recv()` 拿到该帧（字段逐个断言）；
/// 消费后再 `step` 不重复触发（电平语义 + 已消费）。
#[test]
fn can_frame_event_triggers_and_handler_consumes_frame() {
    let dir = fixture("frame");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"frame 事件：触发 + 处理器内 recv 逐字段\" {{\n\
             \x20 bind bus = FakeCan(rx = [0x00u8, 0x00u8, 0x01u8, 0x23u8, 0x01u8, 0x02u8, 0xAAu8, 0xBBu8])\n\
             \x20 assert state.frames == 0u16\n\
             \x20 step(1ms)\n\
             \x20 assert state.frames == 1u16\n\
             \x20 assert state.fid == 0x123u32\n\
             \x20 assert state.flen == 2u8\n\
             \x20 assert state.fdata0 == 0xAAu8\n\
             \x20 step(1ms)\n\
             \x20 assert state.frames == 1u16\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "frame 事件应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// ② 无帧 ⇒ 处理器**不执行**（不是"总是调用一次"）。
#[test]
fn can_frame_event_does_not_fire_without_frame() {
    let dir = fixture("noframe");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"frame 事件：无帧不触发\" {{\n\
             \x20 bind bus = FakeCan()\n\
             \x20 step(5ms)\n\
             \x20 assert state.frames == 0u16\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "无帧时 frame 事件不该触发：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// ③ `error_after` ⇒ 发送遇 `BusError` 后 `error` 事件触发**一次**（边沿：读到即清，不重复）。
#[test]
fn can_error_event_fires_once_on_bus_error() {
    let dir = fixture("error");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"error 事件：BusError 触发一次\" {{\n\
             \x20 bind bus = FakeCan()\n\
             \x20 bus.error_after(0u32)\n\
             \x20 match bus.send(0x101u32, false, false, [0x01u8]) {{\n\
             \x20   Ok => {{}}\n\
             \x20   MailboxFull => {{}}\n\
             \x20   BusError => {{}}\n\
             \x20 }}\n\
             \x20 step(1ms)\n\
             \x20 assert state.errors == 1u16\n\
             \x20 step(1ms)\n\
             \x20 assert state.errors == 1u16\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "error 事件应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
    assert!(out.contains("-> BusError"), "发送轨迹应有 BusError：{out}");
}

/// ④ 队列里两帧：每个 tick 消费一帧（电平语义的"未处理帧"），第二次 `step` 触发第二次，
/// 第三次 `step` 不再触发。
#[test]
fn can_frame_event_drains_queue_over_ticks() {
    let dir = fixture("two");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"frame 事件：两帧分两次 tick 消费\" {{\n\
             \x20 bind bus = FakeCan(rx = [0x00u8,0x00u8,0x01u8,0x11u8,0x00u8,0x01u8,0x11u8,\n\
             \x20                        0x00u8,0x00u8,0x02u8,0x22u8,0x00u8,0x01u8,0x22u8])\n\
             \x20 step(1ms)\n\
             \x20 assert state.frames == 1u16\n\
             \x20 assert state.fid == 0x111u32\n\
             \x20 step(1ms)\n\
             \x20 assert state.frames == 2u16\n\
             \x20 assert state.fid == 0x222u32\n\
             \x20 step(1ms)\n\
             \x20 assert state.frames == 2u16\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "两帧分两次 tick 应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}
