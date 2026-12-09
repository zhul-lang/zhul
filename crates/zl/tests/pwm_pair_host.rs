//! **`PwmPair`（互补对）的 C 宿主档假模型**（task-164）。
//!
//! 背景：C 后端此前对 `PwmPair` 是**声明级 `E8002`**（C 侧没有互补通道/硬件死区的驱动接口
//! 与芯片事实）；本轮加了**宿主档假模型** —— `zl_pwm_pair_*` 只在宿主档的
//! `zl_rt_host.c` 里实现（记录 last/enabled/tripped/raw + trace），**不假装输出波形、
//! 不假装有互补/死区硬件**（真板未验证 ✗）。真机档仍是声明级 `E8002`（由 cgen 单测钉住，
//! 见 `crates/zl-cgen/src/lib.rs` 的 `pwm_pair_real_target_is_still_named`）。
//!
//! 这里做**可执行验收**：真走 `zl build --run`，断言运行期 trace 与断言结果，而不是只看生成物。

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard, OnceLock};

mod common;

fn build_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn cc_available() -> bool {
    Command::new("cc")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// 造一个**宿主档芯片包**（`target = "host"` + 两个 `PwmPair` 能力引脚）。
///
/// 用合成芯片包而不是复用真芯片：`PwmPair` 的引脚能力只有部分芯片包声明（S3/STC8），
/// 而那些芯片包的 target 是 Xtensa/8051（`--run` 会被拒绝）。宿主假模型只需要"两个
/// 绑定了 `PwmPair` 能力的引脚"，所以这里造最小事实包（宿主档不需要寄存器/SVD）。
fn write_host_chip(dir: &Path) {
    std::fs::create_dir_all(dir).expect("建芯片包目录");
    std::fs::write(
        dir.join("chip.toml"),
        "[chip]\n\
         name          = \"test/hostpins\"\n\
         target        = \"host\"\n\
         cpu           = \"host\"\n\
         flash_origin  = 0x00000000\n\
         flash_len     = 1048576\n\
         ram_origin    = 0x20000000\n\
         ram_len       = 65536\n\
         has_thumb2    = false\n\
         has_hw_divide = true\n\
         has_fpu       = false\n\
         has_bitband   = false\n\
         cpu_hz        = 1000000\n\
         max_sysclk_hz = 1000000\n\n\
         [pin.p0]\nport = \"A\"\nbit  = 0\ncaps = [\"PwmPair\"]\n\n\
         [pin.p1]\nport = \"A\"\nbit  = 1\ncaps = [\"PwmPair\"]\n",
    )
    .expect("写 chip.toml");
    std::fs::write(
        dir.join("SOURCE"),
        "测试用宿主档芯片事实（task-164 PwmPair 宿主假模型）\n",
    )
    .expect("写 SOURCE");
}

/// 造一个依赖该芯片包的应用包，返回（应用目录, 主程序路径）。
fn write_app(dir: &Path, chip_dir: &Path, body: &str) -> PathBuf {
    std::fs::create_dir_all(dir).expect("建应用目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/pwm-pair-host-app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"PwmPair 宿主假模型 e2e\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\nauthors = [\"test\"]\nkeywords = [\"test\"]\n\n\
             [dependencies]\n\"test/hostpins\" = {{ path = \"{}\" }}\n",
            chip_dir.display()
        ),
    )
    .expect("写 zl.toml");
    let main = dir.join("main.zl");
    std::fs::write(&main, body).expect("写 main.zl");
    main
}

/// 真跑 `zl build --run`，返回（是否成功, stdout + stderr）。
fn run_host(app_dir: &Path, main: &Path, ticks: u32) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--run",
            "--ticks",
            &ticks.to_string(),
            main.to_str().expect("UTF-8 路径"),
        ])
        .current_dir(app_dir)
        .output()
        .expect("运行 zl build");
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.success(), text)
}

/// `PwmPair` 宿主档：9 个方法都落 trace，`cbc_active`/`fault_event` 如实返回 false/0，
/// trip/release/enable/disable 的模型状态可被程序自己 `assert` 到。
#[test]
fn pwm_pair_host_mock_runs_and_emits_trace() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`，无法验证宿主闭环");
        return;
    }
    let _g = build_lock();
    let wd = common::e2e_dir("pwm-pair-host-mock");
    let chip = wd.join("hostpins");
    let app = wd.join("app");
    write_host_chip(&chip);
    let main = write_app(
        &app,
        &chip,
        "import \"test/hostpins\" as chip\n\n\
         periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.p0, chip.p1)\n\n\
         fn main() {\n\
         \x20 drv.set(75u8)\n\
         \x20 drv.set_raw(100u32, 200u32)\n\
         \x20 drv.trip()\n\
         \x20 assert(drv.is_tripped())\n\
         \x20 drv.release()\n\
         \x20 assert(drv.is_tripped() == false)\n\
         \x20 assert(drv.cbc_active() == false)\n\
         \x20 assert(drv.fault_event() == 0u32)\n\
         \x20 drv.enable()\n\
         \x20 drv.disable()\n\
         }\n",
    );
    let (ok, text) = run_host(&app, &main, 20);
    assert!(ok, "PwmPair 宿主档应当构建并运行成功：\n{text}");
    for want in [
        "zl: pwm_pair[0] set=75%",
        "zl: pwm_pair[0] set_raw=100,200",
        "zl: pwm_pair[0] trip=1 (enabled=0)",
        "zl: pwm_pair[0] trip=0",
        "zl: pwm_pair[0] enabled=1",
        "zl: pwm_pair[0] enabled=0 (physical low)",
        "zl: ticks=20",
    ] {
        assert!(
            text.contains(want),
            "宿主假模型的 trace 缺少 `{want}`：\n{text}"
        );
    }
    // 程序里的 `assert(...)` 若失败会 trap（运行失败）⇒ 上面 ok 已经覆盖状态语义；
    // 这里额外钉住"没有故障源就如实返回 0/false"，不假装有硬件故障。
    assert!(
        !text.contains("zl: pwm_pair[0] fault"),
        "宿主没有故障源，不该打印假故障事件：\n{text}"
    );
}

/// **反空转**：把 `set(75)` 改成 `set(40)` ⇒ trace 必须跟着变（断言对参数敏感，不是恒真）。
#[test]
fn pwm_pair_host_trace_tracks_the_percent_argument() {
    if !cc_available() {
        eprintln!("跳过：本机没有 `cc`，无法验证宿主闭环");
        return;
    }
    let _g = build_lock();
    let wd = common::e2e_dir("pwm-pair-host-anti-spin");
    let chip = wd.join("hostpins");
    write_host_chip(&chip);
    let body = |pct: u32| {
        format!(
            "import \"test/hostpins\" as chip\n\n\
             periph drv: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.p0, chip.p1)\n\n\
             fn main() {{\n  drv.set({pct}u8)\n}}\n"
        )
    };
    let app_a = wd.join("app75");
    let app_b = wd.join("app40");
    let main_a = write_app(&app_a, &chip, &body(75));
    let main_b = write_app(&app_b, &chip, &body(40));
    let (ok_a, text_a) = run_host(&app_a, &main_a, 5);
    let (ok_b, text_b) = run_host(&app_b, &main_b, 5);
    assert!(
        ok_a && ok_b,
        "两次构建/运行都应成功：\nA:\n{text_a}\nB:\n{text_b}"
    );
    assert!(
        text_a.contains("zl: pwm_pair[0] set=75%"),
        "set(75) 的 trace：\n{text_a}"
    );
    assert!(
        text_b.contains("zl: pwm_pair[0] set=40%"),
        "set(40) 的 trace：\n{text_b}"
    );
    assert!(
        !text_a.contains("set=40%") && !text_b.contains("set=75%"),
        "trace 必须跟着实参变（反空转）：\nA:\n{text_a}\nB:\n{text_b}"
    );
}
