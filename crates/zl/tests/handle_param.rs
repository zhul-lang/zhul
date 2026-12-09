//! 外设句柄作函数参数（`fn f(dev: Gpio.Output)`）。
//!
//! 这是决策 1 路线 A 的直接成果：句柄可以穿过函数边界 —— 包括**跨包**，
//! 于是"驱动包封装硬件"终于成立（在此之前硬件访问只能写在应用根模块里）。
//!
//! 句柄在运行期只是一个值（C 侧是 `ZL_PERIPH_*` 枚举），所以传参零成本；
//! 种类信息跟着**形参类型**走，方法签名照旧从 spec/stdlib.json 查。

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

/// 造一个引用了真实板级包的临时工程；可选地加一个**本地驱动包**。
fn project(tag: &str, driver: Option<&str>, app: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/handle-param-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let board = root.join("packages/board/zhul/bluepill");
    let mut deps = format!("\"zhul/bluepill\" = {{ path = \"{}\" }}\n", board.display());
    if let Some(driver_src) = driver {
        deps.push_str("\"acme/blink-driver\" = { path = \"deps/blink-driver\" }\n");
        let d = dir.join("deps/blink-driver");
        std::fs::create_dir_all(d.join("src")).unwrap();
        std::fs::write(
            d.join("zl.toml"),
            "[package]\nname        = \"acme/blink-driver\"\nversion     = \"0.1.0\"\nkind        = \"driver\"\ndescription = \"把「点亮」封装成函数\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n",
        )
        .unwrap();
        std::fs::write(d.join("src/lib.zl"), driver_src).unwrap();
    }
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"acme/app\"\nversion     = \"0.1.0\"\nkind        = \"app\"\ndescription = \"句柄参数探针\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n[dependencies]\n{deps}"
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/main.zl"), app).unwrap();
    dir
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

/// 同一个模块里：函数收句柄、在函数体里操作硬件。
#[test]
fn handle_parameter_in_the_same_module() {
    let dir = project(
        "same-module",
        None,
        "import \"zhul/bluepill\" as board\n\n\
         periph led: Gpio.Output on board.led1\n\n\
         fn drive(dev: Gpio.Output, enabled: bool) {\n  dev.set(enabled)\n}\n\n\
         state S = { n: u16 = 0 }\n\n\
         every 100ms {\n  drive(led, true)\n  state.n = state.n +% 1\n}\n",
    );
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "src/main.zl"]);
    assert!(ok, "句柄作形参应能构建并运行：{out}");
    assert!(out.contains("n=1"), "任务应跑过：{out}");
    assert!(
        out.contains("writes=1"),
        "函数里通过句柄写引脚应被记录：{out}"
    );
}

/// **跨包**：驱动包里的函数收句柄并操作硬件 —— 这是决策 1 路线 A 的目标场景。
#[test]
fn handle_parameter_across_a_driver_package() {
    let dir = project(
        "driver-package",
        Some(
            "pub fn drive(dev: Gpio.Output, enabled: bool) {\n  dev.set(enabled)\n}\n\
             pub fn blink(dev: Gpio.Output, n: u8) {\n  dev.set(n % 2u8 == 1u8)\n}\n",
        ),
        "import \"zhul/bluepill\" as board\n\
         import \"acme/blink-driver\" as drv\n\n\
         periph led: Gpio.Output on board.led1\n\n\
         state S = { n: u16 = 0 }\n\n\
         every 100ms {\n  drv.drive(led, true)\n  state.n = state.n +% 1\n}\n",
    );
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "src/main.zl"]);
    assert!(ok, "驱动包里收句柄应能构建并运行：{out}");
    assert!(out.contains("n=1"), "{out}");
    assert!(
        out.contains("writes=1"),
        "驱动包里的 dev.set 应真的落到引脚上：{out}"
    );
}

/// 真机档也能编（句柄就是一个枚举常量，传参零成本）。
#[test]
fn handle_parameter_builds_for_bare_metal() {
    let dir = project(
        "bare",
        None,
        "import \"zhul/bluepill\" as board\n\n\
         periph led: Gpio.Output on board.led1\n\n\
         fn drive(dev: Gpio.Output) {\n  dev.set(true)\n}\n\n\
         state S = { n: u16 = 0 }\n\n\
         every 100ms {\n  drive(led)\n}\n",
    );
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "src/main.zl"],
    );
    assert!(ok, "真机档应能构建：{out}");
    assert!(out.contains("Flash"), "应有资源报告：{out}");
}

/// 边界没有被顺手放开：**外设名当值用**（不在句柄期望位置上）仍然报错。
///
/// 注意这里用 `build` 而不是 `check`：这条目前拦在 MIR（`check` 只跑到 HIR，还看不到）。
/// 安全性不打折 —— 它在**生成任何代码之前**就报错，不会产出错码。
#[test]
fn periph_name_as_a_value_is_still_rejected() {
    let dir = project(
        "still-rejected",
        None,
        "import \"zhul/bluepill\" as board\n\n\
         periph led: Gpio.Output on board.led1\n\n\
         fn want_num(x: u16) -> u16 { x }\n\n\
         state S = { n: u16 = 0 }\n\n\
         every 100ms {\n  state.n = want_num(led)\n}\n",
    );
    // S3：这条规则**上移到了 HIR** —— 所以 `zl check`（编辑器只看 HIR）就该报，
    // 而且报的是**位置感知**的类型不匹配（期望 u16、实际 Gpio.Output），
    // 不是含糊的"当值使用"。`drive(led, true)` 那种"句柄作形参"仍然合法。
    let (ok, out) = run(&dir, &["check", "src/main.zl"]);
    assert!(!ok, "外设名当普通值用应报错（HIR 就该报）：{out}");
    assert!(out.contains("error[E3001]"), "应报类型不匹配：{out}");
    assert!(out.contains("Gpio.Output"), "应说清实际是什么类型：{out}");

    // 结论一致：`build` 也不该放过
    let (ok, out) = run(&dir, &["build", "src/main.zl"]);
    assert!(!ok, "build 同样应报：{out}");
    assert!(out.contains("error[E3001]"), "{out}");
}

/// 句柄形参不能当整数用（类型是句柄，不是 u8）。
#[test]
fn handle_parameter_is_not_an_integer() {
    let dir = project(
        "not-int",
        None,
        "import \"zhul/bluepill\" as board\n\n\
         periph led: Gpio.Output on board.led1\n\n\
         fn bad(dev: Gpio.Output) -> u16 { dev }\n\n\
         state S = { n: u16 = 0 }\n\n\
         every 100ms {\n  state.n = bad(led)\n}\n",
    );
    let (ok, out) = run(&dir, &["check", "src/main.zl"]);
    // 两条都要：**命令得失败**（不是"有这行字但整体成功"），且原因是具体的类型不符。
    // E3001 = 类型不匹配：说清期望与实际，而不是含糊的"句柄不能当整数"。
    assert!(!ok, "句柄不能当整数返回：{out}");
    assert!(out.contains("error[E3001]"), "应报类型不符：{out}");
}
