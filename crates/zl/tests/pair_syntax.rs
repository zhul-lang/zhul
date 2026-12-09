//! **`on (a, b)` 元组双引脚语法**（task-63）：`PwmPair` 的语法糖。
//!
//! 背景：`PwmPair`（互补对，`spec/stdlib.json` 的 `pins == 2`）原先只能写
//! `on chip.gpio4 { pin_b = chip.gpio5 }`；用户会自然写 `on (chip.gpio4, chip.gpio5)`，
//! 而这条在解析期是 `E1000`。本任务让**两种写法都支持、语义完全等价**：语法层接元组、
//! HIR 把第 2 根脚落到与 `pin_b` 同一份 `pair_pins`（MIR/cgen 零改动）。
//!
//! 核心断言：**两种写法构建出的产物逐字节相同**（`app.hex` / `app.lst` / `app.bin`）。
//! 这不是"看起来等价"，而是同一个后端吃同一份 IR 产出的同一份机器码。
//!
//! 目标用 **Xtensa（S3 + MCPWM0）**：今天唯一实现 `PwmPair` 的后端（C/AVR/8051 对该族
//! 声明级点名，属另一条线）；构建不需要外部工具链（自研后端直接出 HEX/清单）。
//! **真板未验证 ✗**（PWM 波形/死区只能上板量）。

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

fn build(args: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
        .args(args)
        .current_dir(workspace_root())
        .output()
        .expect("运行 zl build");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 独立工程目录（依赖 S3 芯片包；元组与 `pin_b` 两个源文件同属一个包，
/// 产物目录按**源文件名**区分：`...-pair-syntax-tuple` / `...-pair-syntax-pinb`）。
fn fixture(tag: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/pair-syntax-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/pair-syntax\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"espressif/esp32s3\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/espressif/esp32s3").display()
        ),
    )
    .expect("写清单");
    dir
}

fn write(dir: &Path, name: &str, src: &str) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, src).expect("写源文件");
    p
}

/// 找构建目录：`target/zl-build/*pair-syntax*<stem>*`（按源文件名区分两种写法）。
fn build_dir(stem: &str) -> Option<PathBuf> {
    let root = workspace_root().join("target/zl-build");
    let mut hits: Vec<PathBuf> = std::fs::read_dir(&root)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            let n = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            n.contains("pair-syntax") && n.ends_with(&format!("-{stem}"))
        })
        .collect();
    hits.sort();
    hits.pop()
}

/// 读产物字节（不存在 ⇒ 点名失败，不静默当空）。
fn artifact(dir: &Path, file: &str) -> Vec<u8> {
    let p = dir.join(file);
    std::fs::read(&p).unwrap_or_else(|e| panic!("读产物 {} 失败：{e}", p.display()))
}

/// **核心证据**：`on (a, b)` 与 `on a { pin_b = b }` 的产物**逐字节相同**。
///
/// 两边除这一处语法糖外**源码完全一样**（同包、同 `main`、同 `set(50)`），构建成功且
/// `app.hex` / `app.lst` / `app.bin` 三个产物字节级相等 ⇒ 元组就是纯语法糖，
/// 没有偷偷改变初始化/通道选择/死区计算。
#[test]
fn tuple_and_pin_b_produce_byte_identical_images() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = fixture("cmp");
    let tuple = write(
        &dir,
        "tuple.zl",
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio4, chip.gpio5)\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    );
    let pinb = write(
        &dir,
        "pinb.zl",
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(50)\n}\n",
    );
    let target = "espressif/xtensa-lx7";
    let (ok_t, out_t) = build(&["build", "--target", target, tuple.to_str().unwrap()]);
    assert!(ok_t, "元组写法应当能构建：\n{out_t}");
    let (ok_b, out_b) = build(&["build", "--target", target, pinb.to_str().unwrap()]);
    assert!(ok_b, "`pin_b` 写法应当能构建：\n{out_b}");

    let dt = build_dir("tuple").expect("找不到元组写法的构建目录");
    let db = build_dir("pinb").expect("找不到 pin_b 写法的构建目录");
    for file in ["app.hex", "app.lst", "app.bin"] {
        let a = artifact(&dt, file);
        let b = artifact(&db, file);
        assert!(!a.is_empty(), "{file} 不该是空的（元组写法）");
        assert_eq!(
            a,
            b,
            "`{file}`：元组与 `pin_b` 应当**逐字节相同**（{} vs {} 字节）\n--- tuple ---\n{out_t}\n--- pin_b ---\n{out_b}",
            a.len(),
            b.len()
        );
    }
    // 产物不是"只编过"：指令清单里应有成规模的 24 位指令行（地址: 指令 形式）
    let lst = String::from_utf8_lossy(&artifact(&dt, "app.lst")).to_string();
    let insn_lines = lst.lines().filter(|l| l.contains(':')).count();
    assert!(
        insn_lines > 20,
        "指令清单应有 >20 条指令行（实际 {insn_lines}）——产物不该是空壳"
    );
}

/// 旧写法（`pin_b`）**零回归**：单独构建成功且不出现任何 `E2001`（双引脚语义照旧）。
#[test]
fn pin_b_form_still_builds() {
    let _g = BUILD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = fixture("pinb");
    let src = write(
        &dir,
        "pinb_only.zl",
        "import \"espressif/esp32s3\" as chip\n\n\
         periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
         fn main() {\n  drv.set(25)\n}\n",
    );
    let (ok, out) = build(&[
        "build",
        "--target",
        "espressif/xtensa-lx7",
        src.to_str().unwrap(),
    ]);
    assert!(ok, "旧写法应当照常构建：\n{out}");
    assert!(!out.contains("E2001"), "旧写法不该有点名错误：\n{out}");
}

/// **错误路径**（`zl check`，语义/语法都在这里点名，不静默）：
/// ① 元组与 `pin_b` 同时写 ⇒ `E2001`（歧义，不静默取舍）；
/// ② 单脚种类写元组 ⇒ `E2001`（不静默忽略第二根脚）；
/// ③ 双引脚种类缺第二根脚 ⇒ `E2001`；
/// ④ 元组只写一根脚 ⇒ 语法错误 `E1000`。
#[test]
fn tuple_misuse_is_diagnosed() {
    let dir = fixture("misuse");
    let cases: &[(&str, &str, &[&str])] = &[
        (
            "both.zl",
            "import \"espressif/esp32s3\" as chip\n\
             periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio4, chip.gpio5) {\n\
             \x20 pin_b = chip.gpio5\n}\n\
             fn main() { drv.set(50) }\n",
            &["E2001", "等价"],
        ),
        (
            "single.zl",
            "import \"espressif/esp32s3\" as chip\n\
             periph led: Pwm(hz = 1_000) on (chip.gpio4, chip.gpio5)\n\
             fn main() { led.set(50) }\n",
            &["E2001", "一根"],
        ),
        (
            "missing.zl",
            "import \"espressif/esp32s3\" as chip\n\
             periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4\n\
             fn main() { drv.set(50) }\n",
            &["E2001"],
        ),
        (
            "one_pin.zl",
            "import \"espressif/esp32s3\" as chip\n\
             periph drv: PwmPair(hz = 20_000) on (chip.gpio4)\n\
             fn main() { drv.set(50) }\n",
            &["E1000"],
        ),
    ];
    for (file, src, wants) in cases {
        let path = write(&dir, file, src);
        let (ok, out) = build(&["check", path.to_str().unwrap()]);
        assert!(!ok, "`{file}` 应当报错：\n{out}");
        for want in *wants {
            assert!(out.contains(want), "`{file}` 的诊断应含 `{want}`：\n{out}");
        }
    }
}
