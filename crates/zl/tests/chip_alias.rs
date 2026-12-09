//! 芯片包 `import` 的**别名登记**：`periph … on chip.pb12` 必须真的落成 `{1,12}`。
//!
//! 修前有两个缺口叠在一起，后果是**静默错值**：
//!
//! 1. `crates/zl-pkg/src/lib.rs` 扫 import 时，对**芯片包**（目录里有 `chip.toml`）
//!    走了一条 `continue` 分支，跳过了「登记别名到引用方」那一步 ⇒ 根模块的
//!    `root_imports` 里没有 `("chip", "st/stm32f103c8t6")`。只有该模块**没有别的
//!    import** 时，HIR 才会退回从源码文本提取别名（`collect_imports`）瞎猫碰上。
//! 2. HIR 的 `resolve_binding` 在 `import_packages` 里找不到别名时**既不报错也不绑定**
//!    （返回默认 `Binding`），而 cgen 对「没绑定」发的是 `{ 0xFFu, 0xFFu, … }`。
//!
//! 于是「芯片包 + 驱动包」的应用（`w25q64-jedec` / `ws2812-rgb` / `mpu6050-tilt` …）
//! `periph cs: Gpio.Output on chip.pb12` **编得过**、`zl_pins[]` 却是 `{0xFF,0xFF}`，
//! 真机 `zl_gpio_init_pin(0xFF,0xFF)` 会点名停机或写错寄存器。
//!
//! 四条断言（前三条是修法的两半，第四条是「绕行层不再需要」的实证）：
//!
//! 1. **正例**：芯片包 + 另一个包 ⇒ `zl_pins[]` 是 `{1,12}`、真机档 ELF 的
//!    `llvm-nm -u` 为空；
//! 2. **反例 A**：没 import 芯片包却写 `on chip.pb12` ⇒ 点名 `E2001`（不许静默不绑定）；
//! 3. **反例 B**：芯片包 import 成了 `mcu` ⇒ `E2001` 且提示应写 `import "…" as chip`；
//! 4. **模块侧**：同包模块 `src/pins.zl` 自己 import 芯片包 + 另一个包、导出
//!    `pub periph … on chip.pb12`，根模块 `on pins.cs` 也要拿到 `{1,12}`
//!    （这正是 `examples/lora-sx1278/src/pins.zl` 那个绕行层——现在已经删掉了）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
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

/// 建一个夹具工程：`deps` 是 `[dependencies]` 的正文，`files` 是（相对 `src/` 的文件名，内容）。
///
/// 入口文件**故意不叫 `main.zl`**：真机档的构建目录 slug 是
/// `…-<src 目录名>-<文件主干>`，若都叫 `src/main.zl`，`cargo test` 并行跑时
/// 两个测试会共用 `target/zl-build/thumbv7m-release-src-main/` 互相删目录/覆盖产物
/// （`crates/zl/tests/board_bind.rs` 的注释里记着这个坑）。这里每个用例一个唯一 slug。
fn fixture(tag: &str, deps: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/chip-alias-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/chip-alias-{tag}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"芯片包 import 别名回归\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n{deps}"
        ),
    )
    .expect("写夹具清单");
    for (name, text) in files {
        std::fs::write(dir.join("src").join(name), text).expect("写夹具源文件");
    }
    dir
}

/// 芯片包 + 一个 lib 包的依赖表（路径都指向本仓库，夹具才能拿到真的 `chip.toml`）。
fn chip_plus_lib_deps() -> String {
    let root = workspace_root();
    format!(
        "\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n\
         \"zhul/sx127x\" = {{ path = \"{}\" }}\n",
        root.join("packages/chip/st/stm32f103c8t6").display(),
        root.join("packages/protocol/zhul/sx127x").display()
    )
}

fn only_lib_deps() -> String {
    let root = workspace_root();
    format!(
        "\"zhul/sx127x\" = {{ path = \"{}\" }}\n",
        root.join("packages/protocol/zhul/sx127x").display()
    )
}

/// 从生成的 C 里读回某个外设的引脚描述符：`{ port, bit, inv }, /* 名字 */`。
///
/// 「没有绑定」在生成物里是 `{ 0xFFu, 0xFFu, … }` —— 这里把它当成**失败**读出来，
/// 而不是让 `(255, 255)` 混进断言里看起来"有个值"。
fn pin_of(src: &str, periph: &str) -> (u8, u8) {
    let needle = format!("/* {periph}");
    let line = src
        .lines()
        .find(|l| l.contains(&needle) && l.trim_start().starts_with('{'))
        .unwrap_or_else(|| panic!("生成的 C 里应有 `{periph}` 的引脚描述符：\n{src}"));
    assert!(
        !line.contains("无引脚绑定"),
        "`{periph}` 没有绑定到任何引脚（生成成 0xFF/0xFF 了）：{line}\n{src}"
    );
    let inner = line
        .split('{')
        .nth(1)
        .and_then(|s| s.split('}').next())
        .unwrap_or_else(|| panic!("描述符形状不对：{line}"));
    let nums: Vec<u8> = inner
        .split(',')
        .filter_map(|t| t.trim().trim_end_matches('u').trim().parse::<u8>().ok())
        .collect();
    assert!(nums.len() >= 2, "描述符应有 (端口, 位) 两个数：{line}");
    (nums[0], nums[1])
}

fn llvm_tool(name: &str) -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from("/opt/homebrew/opt/llvm/bin").join(name),
        PathBuf::from("/usr/local/opt/llvm/bin").join(name),
        PathBuf::from(
            "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin",
        )
        .join(name),
    ];
    if let Ok(out) = Command::new("xcrun").args(["-f", name]).output() {
        if out.status.success() {
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !path.is_empty() {
                candidates.push(PathBuf::from(path));
            }
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}

/// 真机档构建 + `--emit-c`，返回生成的 C 文本。
fn build_emit_c(dir: &Path, entry: &str, c_name: &str) -> String {
    let root = workspace_root();
    let c_path = dir.join(c_name);
    let (ok, log) = run(
        &root,
        &[
            "build",
            "--rebuild",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().expect("路径"),
            dir.join("src").join(entry).to_str().expect("路径"),
        ],
    );
    assert!(ok, "{entry} 应能编到真机档：\n{log}");
    std::fs::read_to_string(&c_path).expect("读生成的 C")
}

// ══ ① 正例：芯片包 + 第二个 import，`on chip.pb12` 必须是 (1,12) ═══════════════
#[test]
fn chip_plus_a_second_import_binds_the_pin() {
    let main = "import \"zhul/sx127x\" as x\n\
                import \"st/stm32f103c8t6\" as chip\n\n\
                periph cs: Gpio.Output on chip.pb12\n\n\
                every 1s {\n  cs.high()\n}\n";
    let dir = fixture(
        "positive",
        &chip_plus_lib_deps(),
        &[("chip_alias_main.zl", main)],
    );
    let text = build_emit_c(&dir, "chip_alias_main.zl", "chip_alias.c");

    // 修前这里是 `{ 0xFFu, 0xFFu, 0u }, /* cs（无引脚绑定） */`
    assert_eq!(
        pin_of(&text, "cs"),
        (1u8, 12u8),
        "`on chip.pb12` 必须落成 PB12 = (端口 1, 位 12)，不是 0xFF/0xFF：\n{text}"
    );
    assert!(
        !text.contains("0xFFu, 0xFFu"),
        "生成的 C 里不该有任何『无引脚绑定』的占位描述符：\n{text}"
    );

    // 真机档产物：ELF 解析出的未定义符号为空（引脚链路没引入悬空符号）
    let elf = workspace_root().join("target/zl-build/thumbv7m-release-src-chip_alias_main/app.elf");
    let bytes = std::fs::read(&elf).expect("读真机档 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "真机档 ELF 有未定义符号：{:?}",
        obj.undefined
    );
    // 外部工具再核一遍：`llvm-nm -u` 为空（缺工具就如实跳过，不假装跑过）
    match llvm_tool("llvm-nm") {
        Some(tool) => {
            let out = Command::new(&tool)
                .args(["-u", elf.to_str().expect("路径")])
                .output()
                .expect("运行 llvm-nm");
            assert!(out.status.success(), "llvm-nm 运行失败");
            let undef = String::from_utf8_lossy(&out.stdout);
            let lines: Vec<&str> = undef.lines().filter(|l| !l.trim().is_empty()).collect();
            assert!(lines.is_empty(), "llvm-nm -u 应为空，实际：{lines:?}");
        }
        None => eprintln!("跳过 llvm-nm -u：本机没有 llvm-nm（parse_elf 已断言未定义符号为空）"),
    }
}

// ══ ② 反例 A：没 import 芯片包却写 `on chip.pb12` ⇒ 点名 E2001 ════════════════
#[test]
fn chip_pin_without_the_chip_package_is_a_named_error() {
    let main = "import \"zhul/sx127x\" as x\n\n\
                periph cs: Gpio.Output on chip.pb12\n\n\
                every 1s {\n  cs.high()\n}\n";
    let dir = fixture(
        "no-chip-import",
        &only_lib_deps(),
        &[("chip_alias_missing.zl", main)],
    );
    let root = workspace_root();
    let (ok, log) = run(
        &root,
        &[
            "check",
            dir.join("src/chip_alias_missing.zl")
                .to_str()
                .expect("路径"),
        ],
    );
    assert!(
        !ok,
        "没 import 芯片包却绑它的引脚，必须编译失败（不许静默不绑定）：\n{log}"
    );
    assert!(log.contains("error[E2001]"), "应是 E2001：\n{log}");
    assert!(
        log.contains("`chip.pb12` 解析不到：本次构建没有芯片包"),
        "报错要点名『解析不到 chip.pb12』且说清本次构建没有芯片包：\n{log}"
    );
}

// ══ ③ 反例 B：芯片包 import 成了别的别名 ⇒ 点名「应写 as chip」═══════════════
#[test]
fn chip_pin_requires_the_alias_to_be_chip() {
    let main = "import \"st/stm32f103c8t6\" as mcu\n\n\
                periph cs: Gpio.Output on chip.pb12\n\n\
                every 1s {\n  cs.high()\n}\n";
    // 依赖表里给芯片包，但源码 import 成了 `mcu` —— 别名对不上就是名字错误
    let root = workspace_root();
    let deps = format!(
        "\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
        root.join("packages/chip/st/stm32f103c8t6").display()
    );
    let dir = fixture("wrong-alias", &deps, &[("chip_alias_wrong.zl", main)]);
    let (ok, log) = run(
        &root,
        &[
            "check",
            dir.join("src/chip_alias_wrong.zl").to_str().expect("路径"),
        ],
    );
    assert!(!ok, "别名对不上必须编译失败：\n{log}");
    assert!(log.contains("error[E2001]"), "应是 E2001：\n{log}");
    assert!(
        log.contains("芯片引脚要求本模块写 `import \"st/stm32f103c8t6\" as chip`"),
        "报错要直接给出该写的 import 原文：\n{log}"
    );
}

// ══ ④ 模块侧：同包模块自己 import 芯片包 + 另一个包，导出 pub periph ══════════
#[test]
fn local_module_with_chip_and_a_second_import_exports_the_right_pin() {
    let pins = "import \"zhul/sx127x\" as x\n\
                import \"st/stm32f103c8t6\" as chip\n\n\
                pub periph cs: Gpio.Output on chip.pb12\n";
    let main = "import \"./pins\" as pins\n\n\
                periph cs: Gpio.Output on pins.cs\n\n\
                every 1s {\n  cs.high()\n}\n";
    let dir = fixture(
        "local-module",
        &chip_plus_lib_deps(),
        &[("chip_alias_pins.zl", main), ("pins.zl", pins)],
    );
    let text = build_emit_c(&dir, "chip_alias_pins.zl", "chip_alias_pins.c");
    assert_eq!(
        pin_of(&text, "cs"),
        (1u8, 12u8),
        "同包模块里的 `on chip.pb12` 也要经导出链落到 (1,12)：\n{text}"
    );
    assert!(
        !text.contains("0xFFu, 0xFFu"),
        "生成的 C 里不该有任何『无引脚绑定』的占位描述符：\n{text}"
    );
}
