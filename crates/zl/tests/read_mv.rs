//! **`Adc.read_mv()` 语言层提升（task-144）**：宿主档真跑 + 其它后端点名。
//!
//! 宿主档**没有真实 VCC/基准**：实现按「注入原始码 × 3300 / 4095（默认 3.3V/12 位）」
//! 换算（`zl_rt.h` 注释写清是**假值，不是真实 VCC**；真板未验证 ✗）。
//! `FakeAnalog(series=[…])` 注入的就是原始码（与 `read()` 同一个假模型读数）。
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
    let dir = workspace_root().join(format!("target/zl-e2e/read-mv-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let chip = workspace_root().join("packages/chip/st/stm32f103c8t6");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/read-mv-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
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

/// **宿主档真跑**：`FakeAnalog(series=…)` 的原始码经 `read_mv()` 按默认 3.3V/12 位换算
/// （整数截断）：1000 → 805、2048 → 1650、4095 → 3300。
#[test]
fn host_adc_read_mv_converts_raw_with_default_3v3() {
    let dir = fixture("host");
    write(
        &dir,
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph pot: Adc on chip.pa0\n\n\
         state S = { mv: u16 = 0 }\n\n\
         fn main() {}\n\n\
         test \"read_mv：假值换算（默认 3.3V/12 位）\" {\n\
         \x20 bind pot = FakeAnalog(series = [1000u16, 2048u16, 4095u16])\n\
         \x20 let a: u16 = pot.read_mv()\n\
         \x20 let b: u16 = pot.read_mv()\n\
         \x20 let c: u16 = pot.read_mv()\n\
         \x20 assert a == 805u16\n\
         \x20 assert b == 1650u16\n\
         \x20 assert c == 3300u16\n\
         }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "宿主 read_mv 应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// **C 真机档**：`read_mv` ⇒ `E8002` 点名（芯片包只有原始码契约，缺 VCC/BGV 校准事实）。
#[test]
fn c_real_target_read_mv_is_named() {
    let dir = fixture("real");
    write(
        &dir,
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph pot: Adc on chip.pa0\n\n\
         state S = { mv: u16 = 0 }\n\n\
         fn main() {\n  state.mv = pot.read_mv()\n}\n",
    );
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "main.zl"],
    );
    assert!(!ok, "真机档 read_mv 应编译失败：{out}");
    assert!(out.contains("E8002"), "应报 E8002：{out}");
    assert!(
        out.contains("read_mv") && (out.contains("VCC") || out.contains("校准")),
        "点名应说清缺 VCC/校准事实：{out}"
    );
}
