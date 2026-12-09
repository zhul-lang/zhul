//! **task-192 后端审计**：语言层 `inout` 数组形参（spec/type-system.md §6）在各后端的现状。
//!
//! 审计结论（写进任务报告，不按任务描述"一律 E8002"硬改，因为 C/8051 **本来就能正确工作**）：
//! * **C 后端**：数组形参在 C 里退化为指针（引用），被调方写 `p[i]` 写穿调用方数组 ⇒ **天然
//!   支持**（`crates/zl/tests/array_param.rs::inout_writes_back_to_the_caller` 有真值用例）；
//! * **8051 后端**：数组参数写回已实现（`crates/zl/tests/mcs51_build.rs` 的 `fill(inout buf)`）；
//! * **Xtensa 后端**：数组形参未实现 ⇒ 以"形参类型 `<复合类型>`（本批只做 u32/i32/bool/u8）"
//!   `E8002` 点名（泛化文案，不是专门"inout"字样；本测试锁定"必须报错、不静默"）。
//!
//! AVR 后端 task-192 起直传调用方地址、写穿即写回（真跑见 `crates/zl-cgen-avr/tests/semantics.rs`）。

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

static BUILD_LOCK: Mutex<()> = Mutex::new(());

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

fn project(tag: &str, deps: &str, main: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/inout-policy-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/inout-policy-{tag}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"inout 后端审计\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n{deps}"
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/main.zl"), main).unwrap();
    dir
}

const INOUT_MAIN: &str = "state S = {\n  x: u16 = 0\n}\n\n\
fn fill(inout xs: u8[3]) {\n  xs[0] = 7\n  xs[1] = 8\n  xs[2] = 9\n}\n\n\
fn main() {\n  let ys: u8[3] = [0, 0, 0]\n  fill(inout ys)\n  \
state.x = ys[0] as u16 + ys[1] as u16 + ys[2] as u16\n  loop { }\n}\n";

/// C 后端：`inout` 数组天然可用（数组形参是引用）⇒ **构建成功**（不是 E8002）。
#[test]
fn c_backend_supports_inout_array() {
    let _g = BUILD_LOCK.lock().unwrap();
    let dir = project("c", "", INOUT_MAIN);
    let (ok, log) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "src/main.zl"],
    );
    assert!(ok, "C 后端应当天然支持 inout 数组（数组形参=指针）：{log}");
}

/// 8051 后端：数组参数写回已实现 ⇒ **构建成功**（不是 E8002）。
#[test]
fn mcs51_backend_supports_inout_array() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let chip = root.join("packages/chip/stc/stc8h8k64u");
    let deps = format!("\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n", chip.display());
    let main = format!("import \"stc/stc8h8k64u\" as chip\n\n{INOUT_MAIN}");
    let dir = project("mcs51", &deps, &main);
    let (ok, log) = run(
        &dir,
        &["build", "--release", "--target", "stc/mcs51", "src/main.zl"],
    );
    assert!(ok, "8051 后端应支持 inout 数组参数写回：{log}");
}

/// Xtensa 后端：数组形参未实现 ⇒ 必须 `E8002` 点名（不静默/不生成坏码）。
#[test]
fn xtensa_backend_rejects_inout_array() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let chip = root.join("packages/chip/espressif/esp32s3");
    let deps = format!(
        "\"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
        chip.display()
    );
    let main = format!("import \"espressif/esp32s3\" as chip\n\n{INOUT_MAIN}");
    let dir = project("xtensa", &deps, &main);
    let (ok, log) = run(
        &dir,
        &[
            "build",
            "--release",
            "--target",
            "espressif/xtensa-lx7",
            "src/main.zl",
        ],
    );
    assert!(!ok, "Xtensa 后端不应接受数组形参：{log}");
    assert!(log.contains("error[E8002]"), "应报 E8002：{log}");
    assert!(
        log.contains("形参类型") && log.contains("复合"),
        "诊断应点名形参类型不支持复合类型：{log}"
    );
}
