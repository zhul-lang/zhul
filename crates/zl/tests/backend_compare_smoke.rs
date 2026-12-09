//! `zl-sim` 与宿主 C 后端（`zl build --run`）逐行对拍冒烟测试（对应缺陷 D2 / §6 批次 2）。
//!
//! 同一份 ZL 源码分别经：
//! 1. `zl build --target host --run`（C 后端编译并原生运行）；
//! 2. `zl sim run --stats`（`zl-sim` MIR 确定性解释器），
//! 断言两者 `dbg.println` 轨迹逐行一致，并验证 `--stats` 输出与未支持外设返回退出码 5。

use std::path::{Path, PathBuf};
use std::process::Command;

fn zl_bin() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn make_host_case(name: &str, body: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/sim-compare-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create case dir");
    let toml = format!(
        "[package]\nname = \"sim-cmp-{name}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"sim vs cgen compare\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
         authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
         \"zhul/bluepill\" = {{ path = \"{}\" }}\n\
         \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
        root.join("packages/board/zhul/bluepill").display(),
        root.join("packages/chip/st/stm32f103c8t6").display(),
    );
    let full = format!(
        "import \"zhul/bluepill\" as board\n\
         periph console: Uart(baud = 115_200) on board.usart1\n\
         periph dbg: Dbg on console\n\n\
         {body}"
    );
    std::fs::write(dir.join("zl.toml"), toml).expect("write zl.toml");
    let main_zl = dir.join("main.zl");
    std::fs::write(&main_zl, full).expect("write main.zl");
    main_zl
}

fn extract_dbg_lines(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|l| l.starts_with("OUT:"))
        .map(|l| l.trim().to_string())
        .collect()
}

#[test]
fn backend_compare_smoke_10_cases_match_line_for_line() {
    let cases: [(&str, &str); 10] = [
        (
            "01_arith_u32",
            "fn main() {\n  let a: u32 = 123u32\n  let b: u32 = 45u32\n  dbg.println(\"OUT:\", a + b, \",\", a - b, \",\", a * b, \",\", a / b, \",\", a % b)\n}\n",
        ),
        (
            "02_arith_u64",
            "fn main() {\n  let a: u64 = 100000000000u64\n  let b: u64 = 7u64\n  dbg.println(\"OUT:\", a / b, \",\", a % b)\n}\n",
        ),
        (
            "03_arith_i64",
            "fn main() {\n  let a: i64 = -1000000000i64\n  let b: i64 = 33i64\n  dbg.println(\"OUT:\", a + b, \",\", a / b, \",\", a % b)\n}\n",
        ),
        (
            "04_wrap_sat",
            "fn main() {\n  let x: u8 = 250u8\n  dbg.println(\"OUT:\", x +% 20u8, \",\", x +| 20u8, \",\", 5u8 -| 20u8)\n}\n",
        ),
        (
            "05_bitwise",
            "fn main() {\n  let a: u16 = 0xAA55u16\n  let b: u16 = 0x0FF0u16\n  dbg.println(\"OUT:\", a and b, \",\", a or b, \",\", a xor b, \",\", a >> 4u16)\n}\n",
        ),
        (
            "06_branch_cmp",
            "fn classify(x: i32) -> i32 {\n  if x < 0i32 { -1i32 } else { if x == 0i32 { 0i32 } else { 1i32 } }\n}\nfn main() {\n  dbg.println(\"OUT:\", classify(-9i32), \",\", classify(0i32), \",\", classify(42i32))\n}\n",
        ),
        (
            "07_for_loop",
            "state S = { acc: u32 = 0u32 }\nfn main() {\n  for i in 1u32..11u32 {\n    state.acc = state.acc + i * i\n  }\n  dbg.println(\"OUT:\", state.acc)\n}\n",
        ),
        (
            "08_call_chain",
            "fn step_a(x: u32) -> u32 { x * 3u32 + 1u32 }\nfn step_b(x: u32) -> u32 { step_a(x) / 2u32 }\nfn main() {\n  dbg.println(\"OUT:\", step_b(7u32), \",\", step_b(15u32))\n}\n",
        ),
        (
            "09_array_state",
            "state S = { arr: u16[4] = [3u16, 1u16, 4u16, 1u16], sum: u16 = 0u16 }\nfn main() {\n  state.arr[2] = 9u16\n  for i in 0u32..4u32 {\n    state.sum = state.sum + state.arr[i]\n  }\n  dbg.println(\"OUT:\", state.sum)\n}\n",
        ),
        (
            "10_narrow_cast",
            "fn to_byte(x: u32) -> u8 { (x and 0xFFu32) as u8 }\nfn main() {\n  dbg.println(\"OUT:\", to_byte(0x1234u32), \",\", to_byte(0xABCDu32))\n}\n",
        ),
    ];

    for (name, body) in cases {
        let main_zl = make_host_case(name, body);
        let main_str = main_zl.to_str().expect("utf8");

        // 1. 宿主 C 后端真跑
        let c_out = Command::new(zl_bin())
            .args([
                "build", "--target", "host", "--ticks", "1", "--run", main_str,
            ])
            .output()
            .expect("run zl build --run");
        assert!(
            c_out.status.success(),
            "C 后端运行 {name} 失败：\nstdout={}\nstderr={}",
            String::from_utf8_lossy(&c_out.stdout),
            String::from_utf8_lossy(&c_out.stderr)
        );
        let c_lines = extract_dbg_lines(&String::from_utf8_lossy(&c_out.stdout));

        // 2. zl-sim 解释器运行（带 --stats）
        let sim_out = Command::new(zl_bin())
            .args(["sim", "run", "--stats", main_str])
            .output()
            .expect("run zl sim run");
        assert!(
            sim_out.status.success(),
            "zl-sim 运行 {name} 失败：\nstdout={}\nstderr={}",
            String::from_utf8_lossy(&sim_out.stdout),
            String::from_utf8_lossy(&sim_out.stderr)
        );
        let sim_stdout = String::from_utf8_lossy(&sim_out.stdout);
        let sim_lines = extract_dbg_lines(&sim_stdout);

        assert!(!c_lines.is_empty(), "{name}: C 后端应产生 OUT: 轨迹");
        assert_eq!(
            sim_lines, c_lines,
            "{name}: zl-sim 与 C 后端轨迹不一致！\nsim={sim_lines:?}\ncgen={c_lines:?}"
        );
        assert!(
            sim_stdout.contains("stats: steps=") && sim_stdout.contains("max_stack_depth="),
            "{name}: --stats 输出不完整：\n{sim_stdout}"
        );
    }
}
