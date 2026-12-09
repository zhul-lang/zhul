//! **task-189**：数组作返回值在 MIR/HIR 开放后，**支持的后端只有 AVR**；
//! 其它后端（C / 8051 / Xtensa）必须在**后端** `E8002` 点名"数组返回未实现"，
//! 不许静默/生成坏码（以前 C 会生成不存在的 `zl_array` 类型，把错误拖到 C 编译器）。
//!
//! AVR 的真跑证据在 `crates/zl-cgen-avr/tests/semantics.rs`（spec 源码 + `zl-avr-sim`）
//! 与 `crates/zl/tests/avr_build.rs`（CLI HEX 断言）。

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

/// 造一个临时应用工程（`target/zl-e2e/…`）：`deps` 是 `zl.toml` 里的依赖行。
fn project(tag: &str, deps: &str, main: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/array-return-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/array-return-{tag}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"数组返回值后端点名 e2e\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n{deps}"
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/main.zl"), main).unwrap();
    dir
}

const ARRAY_RETURN_MAIN: &str = "state S = {\n  x: u16 = 0\n}\n\n\
fn make() -> u8[3] {\n  [7, 8, 9]\n}\n\n\
fn main() {\n  loop { }\n}\n";

/// **C 后端**：数组作返回值 ⇒ 后端 `E8002` 点名（C 没有数组返回值语义）。
#[test]
fn c_backend_rejects_array_return() {
    let _g = BUILD_LOCK.lock().unwrap();
    let dir = project("c", "", ARRAY_RETURN_MAIN);
    let (ok, log) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "src/main.zl"],
    );
    assert!(!ok, "C 后端不应接受数组返回值：{log}");
    assert!(log.contains("error[E8002]"), "应报 E8002：{log}");
    assert!(
        log.contains("返回数组") && log.contains("C 后端"),
        "诊断应点名 C 后端数组返回未实现：{log}"
    );
    assert!(
        !log.contains("unknown type name"),
        "不该拖到 C 编译器才报：{log}"
    );
}

/// **8051 后端**：数组作返回值 ⇒ 后端 `E8002` 点名（8051 没有栈帧/数组返回值）。
#[test]
fn mcs51_backend_rejects_array_return() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let chip = root.join("packages/chip/stc/stc8h8k64u");
    let deps = format!("\"stc/stc8h8k64u\" = {{ path = \"{}\" }}\n", chip.display());
    let main = format!("import \"stc/stc8h8k64u\" as chip\n\n{ARRAY_RETURN_MAIN}");
    let dir = project("mcs51", &deps, &main);
    let (ok, log) = run(
        &dir,
        &["build", "--release", "--target", "stc/mcs51", "src/main.zl"],
    );
    assert!(!ok, "8051 后端不应接受数组返回值：{log}");
    assert!(log.contains("error[E8002]"), "应报 E8002：{log}");
    assert!(
        log.contains("返回数组") || log.contains("数组返回"),
        "诊断应点名 8051 数组返回未做：{log}"
    );
}

/// **Xtensa 后端**：数组作返回值 ⇒ 后端 `E8002` 点名（不允许静默/崩溃）。
#[test]
fn xtensa_backend_rejects_array_return() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = workspace_root();
    let chip = root.join("packages/chip/espressif/esp32s3");
    let deps = format!(
        "\"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
        chip.display()
    );
    let main = format!("import \"espressif/esp32s3\" as chip\n\n{ARRAY_RETURN_MAIN}");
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
    assert!(!ok, "Xtensa 后端不应接受数组返回值：{log}");
    assert!(log.contains("error[E8002]"), "应报 E8002：{log}");
    // Xtensa 后端的既有口径是**泛化的复合返回类型点名**（"返回类型 `<复合类型>`（本批只做
    // u32/i32/bool/u8/void）"），不是专门的"数组返回"字样；这里只要求 E8002 + 返回类型点名
    // （不静默、不生成坏码）。写域不含其它 cgen，故不改 Xtensa 文案。
    assert!(
        log.contains("返回类型") && (log.contains("复合") || log.contains("返回数组")),
        "诊断应点名 Xtensa 不支持该返回类型：{log}"
    );
}
