//! 栈上界**只算可达函数**（② 的回归）：不可达的深调用链不许抬高 `栈上界`。
//!
//! 修前的口径是**全量调用图**：`frames_of` 把 `program.fns` 里每个函数都当作潜在根，
//! 于是驱动包里**一个都没被调用**的函数也会进"最长帧路径"。CH32V003（2 KB SRAM）上
//! 实测：只用到 `bosch/bme280` 的 `verify_id`，其余 23 个函数一个都没被调用，
//! 栈上界却是 **321 B**（其中不可达的那条路径贡献了大头）⇒ `1847 + 321 > 2048`
//! ⇒ 构建期误报 `E9120`，而真镜像其实能烧。
//!
//! 修后：栈上界从固件入口（任务 / 中断 / 看门狗体）出发的**可达子图**上算
//! （`Program::reachability`，与 `W8001` 同一份分析）⇒ 同一个项目 **202 B**。
//!
//! 三条断言：
//!  1. **主体**：同一个程序再加一条 4 层深、每层 10 个 `u32` 局部变量的**不可达**链，
//!     栈上界**一个字节都不变**（修前会变大 —— 这正是不许发生的事）；
//!  2. 那条链必须真的被判成「未被引用」（否则第 1 条会因为"根本没编译进去"而空转）；
//!  3. **非退化**：把任务里那次调用去掉，栈上界必须**变小** —— 证明可达的函数真的被算进去
//!     （否则"永远相等"也可能是"根本没算任何函数"）。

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

/// 建一个夹具工程（依赖指向仓库里的真芯片包，这样内存布局与容量门禁都是真的）。
///
/// 入口文件名各不相同：真机档的构建目录 slug 是 `…-<src 目录名>-<文件主干>`，
/// 同名会让并行跑的测例互相删产物目录（`board_bind.rs` 的注释里记着这个坑）。
fn fixture(tag: &str, source: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/stack-reachable-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/stack-reachable-{tag}\"\n\
             version     = \"0.1.0\"\nkind        = \"app\"\n\
             description = \"栈上界只算可达函数\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(dir.join("src").join(format!("{tag}.zl")), source).expect("写夹具源文件");
    dir
}

/// 真机档构建，返回（成功与否，输出）。栈上界是报告里的一行，构建失败也要能读到数字
/// （容量门禁红的时候正是最需要复查口径的时候）。
fn build_bare(dir: &Path, entry: &str) -> (bool, String) {
    run(
        dir,
        &[
            "build",
            "--rebuild",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            entry,
        ],
    )
}

/// 从报告里读回栈上界（`RAM 静态 1844+栈上界 144=1988/20480 B`）。
fn stack_bound(log: &str) -> u32 {
    let marker = "栈上界 ";
    let start = log
        .find(marker)
        .unwrap_or_else(|| panic!("报告里应有 `栈上界 N`：\n{log}"))
        + marker.len();
    let digits: String = log[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits
        .parse()
        .unwrap_or_else(|_| panic!("栈上界后面不是数字：\n{log}"))
}

/// 一个可达的小函数（`bump` 有 10 个 `u32` 局部 = 40 B 帧）。
const REACHABLE: &str = "fn bump() -> u32 {\n\
  let a0: u32 = 1\n  let a1: u32 = 2\n  let a2: u32 = 3\n  let a3: u32 = 4\n  let a4: u32 = 5\n\
  let a5: u32 = 6\n  let a6: u32 = 7\n  let a7: u32 = 8\n  let a8: u32 = 9\n  let a9: u32 = 10\n\
  a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7 + a8 + a9\n}\n";

/// 一条 4 层、每层 10 个 `u32` 局部的调用链 —— **没有任何入口调用它**。
///
/// 名字带 `ghost` 前缀，第 2 条断言据此确认它们被判成「未被引用」。
/// **按被调者先定义**：本实现不允许调用写在后面的函数（会报 `E8002`），所以顺序是 d4→d1。
const UNREACHABLE_CHAIN: &str = "fn ghost_d4() -> u32 {\n\
  let d0: u32 = 1\n  let d1: u32 = 2\n  let d2: u32 = 3\n  let d3: u32 = 4\n  let d4: u32 = 5\n\
  let d5: u32 = 6\n  let d6: u32 = 7\n  let d7: u32 = 8\n  let d8: u32 = 9\n  let d9: u32 = 10\n\
  d0 + d1 + d2 + d3 + d4 + d5 + d6 + d7 + d8 + d9\n}\n\
fn ghost_d3() -> u32 {\n\
  let c0: u32 = 1\n  let c1: u32 = 2\n  let c2: u32 = 3\n  let c3: u32 = 4\n  let c4: u32 = 5\n\
  let c5: u32 = 6\n  let c6: u32 = 7\n  let c7: u32 = 8\n  let c8: u32 = 9\n  let c9: u32 = 10\n\
  let t: u32 = ghost_d4()\n  c0 + c1 + c2 + c3 + c4 + c5 + c6 + c7 + c8 + c9 + t\n}\n\
fn ghost_d2() -> u32 {\n\
  let b0: u32 = 1\n  let b1: u32 = 2\n  let b2: u32 = 3\n  let b3: u32 = 4\n  let b4: u32 = 5\n\
  let b5: u32 = 6\n  let b6: u32 = 7\n  let b7: u32 = 8\n  let b8: u32 = 9\n  let b9: u32 = 10\n\
  let t: u32 = ghost_d3()\n  b0 + b1 + b2 + b3 + b4 + b5 + b6 + b7 + b8 + b9 + t\n}\n\
fn ghost_d1() -> u32 {\n\
  let a0: u32 = 1\n  let a1: u32 = 2\n  let a2: u32 = 3\n  let a3: u32 = 4\n  let a4: u32 = 5\n\
  let a5: u32 = 6\n  let a6: u32 = 7\n  let a7: u32 = 8\n  let a8: u32 = 9\n  let a9: u32 = 10\n\
  let t: u32 = ghost_d2()\n  a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7 + a8 + a9 + t\n}\n";

fn program(with_chain: bool, call_reachable: bool) -> String {
    let mut s = String::new();
    s.push_str("import \"st/stm32f103c8t6\" as chip\n\nstate S = {\n  n: u32 = 0\n}\n\n");
    s.push_str(REACHABLE);
    s.push('\n');
    if with_chain {
        s.push_str(UNREACHABLE_CHAIN);
        s.push('\n');
    }
    s.push_str("every 1s {\n");
    if call_reachable {
        s.push_str("  state.n = bump()\n");
    }
    s.push_str("}\n");
    s
}

/// **主体断言**：不可达的深链**不抬高**栈上界；它必须真的被判成「未被引用」。
#[test]
fn unreachable_deep_chain_does_not_raise_the_stack_bound() {
    let plain = fixture("plain", &program(false, true));
    let (ok_plain, log_plain) = build_bare(&plain, "src/plain.zl");
    assert!(ok_plain, "基准程序应能构建：\n{log_plain}");
    let bound_plain = stack_bound(&log_plain);

    let deep = fixture("deep", &program(true, true));
    let (ok_deep, log_deep) = build_bare(&deep, "src/deep.zl");
    assert!(ok_deep, "带不可达链的程序也应能构建：\n{log_deep}");
    let bound_deep = stack_bound(&log_deep);

    // ②-a：链必须真的存在且被判定不可达（否则下面那条相等断言是空转的）。
    assert!(
        log_deep.contains("未被引用（链接期会被 --gc-sections 回收）："),
        "应有一行点名「未被引用」的函数（W8001 同一份可达性分析）：\n{log_deep}"
    );
    for ghost in ["ghost_d1", "ghost_d2", "ghost_d3", "ghost_d4"] {
        assert!(
            log_deep.contains(ghost),
            "链上的 `{ghost}` 应被判成「未被引用」（列出函数名才算真的分析过）：\n{log_deep}"
        );
    }

    // ②-b：**一个字节都不许变**。修前这里会变大（每层 40 B 局部 + 16 B 余量）。
    assert_eq!(
        bound_deep, bound_plain,
        "不可达的深调用链不许抬高栈上界：带链 {bound_deep} B vs 不带链 {bound_plain} B\n\
         —— 修前口径是「全量调用图 + 每个函数都当根」，会把驱动包里没被调用的函数算进去\n\
         （CH32V003 上实测 202 → 321 B，直接撞穿 2 KB SRAM 的容量门禁）：\n{log_deep}"
    );
}

/// **非退化断言**：可达的调用真的被算进栈上界（去掉调用必须变小）。
#[test]
fn reachable_calls_still_count_toward_the_stack_bound() {
    let with_call = fixture("withcall", &program(false, true));
    let (ok1, log1) = build_bare(&with_call, "src/withcall.zl");
    assert!(ok1, "带可达调用的程序应能构建：\n{log1}");

    let without = fixture("nocall", &program(false, false));
    let (ok2, log2) = build_bare(&without, "src/nocall.zl");
    assert!(ok2, "不带可达调用的程序应能构建：\n{log2}");

    assert!(
        stack_bound(&log2) < stack_bound(&log1),
        "任务里调 `bump()` 与不调，栈上界必须不同（否则「可达函数被算进去」这条是空话）：\n\
         不调 = {} B，调 = {} B\n{log1}",
        stack_bound(&log2),
        stack_bound(&log1)
    );
}
