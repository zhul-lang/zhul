//! **`Pwm.set_raw` / `enable` / `disable`**（task-103）的可执行验收。
//!
//! 证据分级（如实）：
//! * **C 宿主档**：`zl_rt_host.c` 的假模型记录 raw / 门控开关并**打印轨迹**
//!   （`zl: pwm[h] set_raw=…` / `enabled=1` / `enabled=0 (physical low)`）——这里真跑断言。
//! * **C 真机档**：芯片驱动 hook `zl_pwm_hook(int, u8)` 只有 percent 入口 ⇒ 这 3 个方法
//!   **`E8002` 点名**（不留 undefined symbol）。
//! * `hz`：spec 仍是 `pending`（运行期改频要重算 prescaler/TOP 并重量化占空，风险大）⇒
//!   语言层按 pending 点名。
//! * **真板未验证 ✗**：宿主假模型不是波形/定时器模型。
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
    let dir = workspace_root().join(format!("target/zl-e2e/pwm-gate-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let chip = workspace_root().join("packages/chip/st/stm32f103c8t6");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/pwm-gate-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写 zl.toml");
    dir
}

fn write(dir: &Path, src: &str) -> PathBuf {
    let p = dir.join("main.zl");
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

const SRC: &str = "import \"st/stm32f103c8t6\" as chip\n\nperiph lamp: Pwm(hz = 1_000) on chip.pa1\n\n\
                   fn main() {\n\
                   \x20 lamp.set_raw(400u16)\n\
                   \x20 lamp.enable()\n\
                   \x20 lamp.disable()\n\
                   }\n";

/// **C 宿主档真跑**：`set_raw/enable/disable` 的假模型轨迹逐条可断言。
#[test]
fn c_host_pwm_gate_trace() {
    let dir = fixture("host");
    write(&dir, SRC);
    let (ok, out) = run(&dir, &["build", "--run", "main.zl"]);
    assert!(ok, "C 宿主档 set_raw/enable/disable 应能编译并跑完：{out}");
    assert!(
        out.contains("zl: pwm[") && out.contains("set_raw=400"),
        "宿主轨迹应记录 set_raw=400：{out}"
    );
    assert!(out.contains("enabled=1"), "enable() 应记录门控开启：{out}");
    assert!(
        out.contains("enabled=0 (physical low)"),
        "disable() 应记录门控关闭 + 物理低：{out}"
    );
}

/// **C 真机档**：3 个方法都 `E8002` 点名（芯片 hook 只有 percent 入口），不产出半成品。
#[test]
fn c_real_target_pwm_gate_is_named_e8002() {
    let dir = fixture("real");
    write(&dir, SRC);
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "main.zl"],
    );
    assert!(!ok, "真机档 set_raw 应编译失败：{out}");
    assert!(out.contains("E8002"), "应报 E8002：{out}");
    assert!(
        out.contains("zl_pwm_hook") && out.contains("set_raw"),
        "点名信息应说清缺哪个驱动 hook：{out}"
    );
}

/// **`hz` 仍是 pending**：运行期改频没定语义（AVR 8/16 位 TOP + 占空重量化风险大）⇒
/// 语言层点名并给出原因，不静默当成 set 或忽略。
#[test]
fn runtime_hz_is_still_pending_and_named() {
    let dir = fixture("hz");
    write(
        &dir,
        "import \"st/stm32f103c8t6\" as chip\n\nperiph lamp: Pwm(hz = 1_000) on chip.pa1\n\n\
         fn main() {\n  lamp.hz(2_000u32)\n}\n",
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "`Pwm.hz` 仍是 pending，应当报错：{out}");
    assert!(out.contains("E2001"), "pending 方法应报 E2001：{out}");
    assert!(
        out.contains("pending") || out.contains("改频"),
        "点名应说明它还是 pending / 为什么：{out}"
    );
}
