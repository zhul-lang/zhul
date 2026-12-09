//! 两个"编得过、跑起来悄悄是错的"缺陷的回归门禁（`const` 数组实参 / 记录初值前向引用）
//! ＋ 同类的一条"生成编不过的 C"。
//!
//! 三条都按同一个口径钉：**不许静默错值** —— 要么能用且数字对得上，要么**点名报错**。
//!
//! ① `const` 数组作数组类**注入实参**（`FakeUart(rx = CONST)`）：以前名字被当成
//!    "没给注入数据" ⇒ 静默按 **0 长度**：一个字节都收不到、`served()` 恒 0、`read()`
//!    立刻 `Empty`，而且**没有任何诊断**。现在与数组字面量实参走同一条路（值 + 长度都
//!    来自常量本身），本文件钉 `rx_len` / `served` / 逐字节回放，以及跨模块（`pkg.CONST`）。
//! ② **前向引用**（被调函数声明在后面）在**记录初值位置**静默取零值：表达式位置报
//!    `E8002 调用 X`（看得见），而 `let x: T = later()` 被当成"记录构造"、字段全走默认值
//!    ⇒ 零值 + **零诊断**（实测 `lat_e7` 一直是 0）。现在两个位置是**同一个诊断**。
//! ③ 本地数组零初始化（`let f: u8[16] = 0`）：以前生成 `u8 v_f[16] = (zl_array)0u;`
//!    （`zl_array` 这个 C 类型不存在 ⇒ **编不过**）。现在发 C 的 `{0}`；而"数组整体赋值
//!    为 0"（C 里数组不可赋值）**点名报错**，不生成编不过的 C。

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

/// 新建一个最小工程（依赖真实的 STM32F103C8T6 芯片包 —— `periph … on chip.pa9` 要用）。
fn project(tag: &str, main: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/silent-zero-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let chip = root.join("packages/chip/st/stm32f103c8t6");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"acme/silent-zero\"\nversion     = \"0.1.0\"\nkind        = \"app\"\n\
             description = \"静默错值回归工程\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/main.zl"), main).unwrap();
    dir
}

/// 同上，但多挂一个**本工程旁边**的 lib 包（验跨模块的 `const` 数组）。
fn project_with_lib(tag: &str, main: &str, lib: &str) -> PathBuf {
    let dir = project(tag, main);
    let libdir = dir.join("dep");
    std::fs::create_dir_all(libdir.join("src")).unwrap();
    std::fs::write(
        libdir.join("zl.toml"),
        "[package]\nname        = \"acme/bytes\"\nversion     = \"0.1.0\"\nkind        = \"lib\"\n\
         description = \"样本常量\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(libdir.join("src/lib.zl"), lib).unwrap();
    let toml = std::fs::read_to_string(dir.join("zl.toml")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        format!("{toml}\"acme/bytes\" = {{ path = \"dep\" }}\n"),
    )
    .unwrap();
    dir
}

fn test_project(dir: &Path) -> (bool, String) {
    run(dir, &["test", "src/main.zl"])
}

// ════════════════════════════════════════════════════════════════════════════
// A. `const` 数组作注入实参：**真的收到字节**
// ════════════════════════════════════════════════════════════════════════════

const UART_HEAD: &str = "import \"st/stm32f103c8t6\" as chip\n\n\
     periph console: Uart(baud = 9_600) on chip.pa9\n\n\
     state S = { b: u8 = 0, n: u16 = 0 }\n\n\
     every 1s { }\n\n";

/// 正例：`const u8[4]` 作 `FakeUart(rx = …)` ⇒ 长度 4、逐字节回放、`served()` 逐次对账。
///
/// 这条就是缺陷的原始复现：修之前 `rx_len()` 是 **0**、`served()` 恒 0、`read()` 立刻 `Empty`
/// ——而且**没有一行诊断**（编得过、跑起来悄悄是错的）。
#[test]
fn a_const_array_as_fake_uart_rx_really_delivers_bytes() {
    let dir = project(
        "rx-local",
        &format!(
            "{UART_HEAD}\
             const DATA: u8[4] = [79u8, 75u8, 13u8, 10u8]\n\n\
             test \"const 数组作 rx\" {{\n  \
             bind console = FakeUart(rx = DATA)\n  \
             assert console.rx_len() == 4u16\n  \
             assert console.served() == 0u32\n  \
             match console.read() {{\n    \
             b => {{ state.b = b }}\n    \
             Empty => {{ assert false }}\n  }}\n  \
             assert state.b == 79u8\n  \
             assert console.served() == 1u32\n  \
             assert console.rx_len() == 3u16\n  \
             state.n = 0u16\n  \
             for i in 0u16..3u16 {{\n    \
             match console.read() {{\n      \
             b => {{ state.n = state.n +% (b as u16) }}\n      \
             Empty => {{ assert false }}\n    }}\n  }}\n  \
             assert state.n == 98u16\n  \
             assert console.served() == 4u32\n  \
             match console.read() {{\n    \
             b => {{ assert false }}\n    \
             Empty => {{ }}\n  }}\n}}\n"
        ),
    );
    let (ok, out) = test_project(&dir);
    assert!(
        ok,
        "const 数组作 rx 应当真的交付 4 个字节（75/13/10 拼成 7513）：{out}"
    );
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// 正例②：跨模块的 `pub const` 数组（`acme.bytes.RX`）—— 常量名要经**导入别名**解析。
#[test]
fn a_cross_module_const_array_as_rx_works_too() {
    let dir = project_with_lib(
        "rx-cross",
        "import \"st/stm32f103c8t6\" as chip\nimport \"acme/bytes\" as bytes\n\n\
         periph console: Uart(baud = 9_600) on chip.pa9\n\n\
         state S = { b: u8 = 0 }\n\n\
         every 1s { }\n\n\
         test \"跨模块 const 数组作 rx\" {\n  \
         bind console = FakeUart(rx = bytes.RX)\n  \
         assert console.rx_len() == 3u16\n  \
         match console.read() {\n    \
         b => { state.b = b }\n    \
         Empty => { assert false }\n  }\n  \
         assert state.b == 65u8\n  \
         assert console.served() == 1u32\n}\n",
        "pub const RX: u8[3] = [65u8, 66u8, 67u8]\n",
    );
    let (ok, out) = test_project(&dir);
    assert!(ok, "跨模块 `pub const` 数组作 rx 应当交付字节：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// 反例：注入数据写成一个**标量**常量 ⇒ 点名报错（不许当成空脚本）。
#[test]
fn a_scalar_const_as_rx_is_named() {
    let dir = project(
        "rx-scalar",
        &format!(
            "{UART_HEAD}\
             const ONE: u16 = 65u16\n\n\
             test \"标量常量当 rx\" {{\n  \
             bind console = FakeUart(rx = ONE)\n}}\n"
        ),
    );
    let (ok, out) = test_project(&dir);
    assert!(!ok, "标量常量不能当注入数据：{out}");
    assert!(out.contains("error[E8002]"), "应报 E8002：{out}");
    assert!(
        out.contains("不是数组常量"),
        "应说清「不是数组常量」：{out}"
    );
    assert!(out.contains("ONE"), "应点名是哪个常量：{out}");
}

/// 反例：注入数据里出现**未知的名字** ⇒ 点名报错（不是"空脚本"）。
#[test]
fn an_unknown_name_as_rx_is_named() {
    let dir = project(
        "rx-unknown",
        &format!(
            "{UART_HEAD}\
             test \"未知名字当 rx\" {{\n  \
             bind console = FakeUart(rx = NOPE)\n}}\n"
        ),
    );
    let (ok, out) = test_project(&dir);
    assert!(!ok, "未知名字不能静默当空脚本：{out}");
    assert!(out.contains("error[E8002]"), "应报 E8002：{out}");
    assert!(out.contains("不是常量"), "应说清它不是一个常量：{out}");
}

// ════════════════════════════════════════════════════════════════════════════
// B. 前向引用：记录初值位置与表达式位置**同一个诊断**
// ════════════════════════════════════════════════════════════════════════════

/// 反例：`let x: T = later()`（`later` 声明在后面）⇒ `E8002 调用 later` **带 span**；
/// 并且**不再**静默取默认值（修之前 `state.v` 是 5，`later()` 真正返回 99）。
#[test]
fn b_forward_reference_in_a_record_initializer_is_an_error() {
    let dir = project(
        "fwd-record",
        "state S = { v: i32 = 0 }\n\n\
         type T = { a: i32 = 5, b: i32 = 7 }\n\n\
         fn f() {\n  \
         let x: T = later()\n  \
         state.v = x.a\n}\n\n\
         fn later() -> T {\n  T(a = 99i32)\n}\n\n\
         every 1s { f() }\n",
    );
    let (ok, out) = test_project(&dir);
    assert!(!ok, "记录初值位置的前向引用必须报错：{out}");
    assert!(out.contains("error[E8002]"), "应报 E8002：{out}");
    assert!(out.contains("调用 later"), "应点名未解析的调用：{out}");
    // span：指向 `later()` 这一处（列号从 1 起，`let x: T = ` 之后是第 14 列）
    assert!(out.contains("fwd-record"), "应带文件路径：{out}");
    assert!(out.contains("6:14"), "span 应指向 `later()`（6:14）：{out}");
    assert!(
        out.contains("let x: T = later()"),
        "应带出错那一行的原文：{out}"
    );
}

/// 反例②：同一个名字在**表达式位置**的报错必须**一模一样**（统一诊断，不是两套）。
#[test]
fn b_expression_position_reports_the_same_diagnostic() {
    let dir = project(
        "fwd-expr",
        "state S = { v: i32 = 0 }\n\n\
         type T = { a: i32 = 5, b: i32 = 7 }\n\n\
         fn f() {\n  \
         state.v = later()\n}\n\n\
         fn later() -> i32 {\n  99i32\n}\n\n\
         every 1s { f() }\n",
    );
    let (ok, out) = test_project(&dir);
    assert!(!ok, "表达式位置的前向引用也报错：{out}");
    assert!(out.contains("error[E8002]"), "应报 E8002：{out}");
    assert!(
        out.contains("调用 later"),
        "两处必须是同一个诊断文字：{out}"
    );
}

/// 正例：正常初始化不受影响 —— 记录构造（显式字段 / 全默认）、先定义后调用的记录返回。
#[test]
fn b_normal_record_initialization_still_works() {
    let dir = project(
        "record-ok",
        "state S = { v: i32 = 0, w: i32 = 0, u: i32 = 0 }\n\n\
         type T = { a: i32 = 5, b: i32 = 7 }\n\n\
         fn make() -> T {\n  T(a = 99i32)\n}\n\n\
         fn f() {\n  \
         let x: T = T(a = 3i32)\n  \
         let y: T = T()\n  \
         let z: T = make()\n  \
         state.v = x.a\n  \
         state.w = y.b\n  \
         state.u = z.a\n}\n\n\
         every 1s { f() }\n",
    );
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "src/main.zl"]);
    assert!(ok, "正常记录初始化应当仍然可用：{out}");
    assert!(out.contains("v=3"), "显式字段 a=3：{out}");
    assert!(out.contains("w=7"), "默认字段 b=7：{out}");
    assert!(out.contains("u=99"), "先定义后调用的 make()=99：{out}");
}

// ════════════════════════════════════════════════════════════════════════════
// C. 本地数组零初始化：不生成编不过的 C
// ════════════════════════════════════════════════════════════════════════════

/// 正例：`let f: u8[16] = 0` ⇒ 生成 `{0}`、真机档能编、运行时**每一个字节都是 0**。
///
/// 修之前生成 `u8 v_buf[16] = (zl_array)0u;` —— `zl_array` 这个 C 类型不存在，直接编不过。
#[test]
fn c_local_array_zero_init_builds_and_is_all_zero() {
    let dir = project(
        "zero-init",
        "state S = { n: u16 = 0 }\n\n\
         fn f() {\n  \
         let buf: u8[24] = 0\n  \
         buf[0] = 5u8\n  \
         buf[23] = 7u8\n  \
         let s: u16 = 0u16\n  \
         for i in 0u16..24u16 {\n    \
         s = s +% (buf[i] as u16)\n  }\n  \
         state.n = s\n}\n\n\
         every 1s { f() }\n",
    );
    // 宿主档：真的跑一遍（只有 0 + 5 + 7 = 12）
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "src/main.zl"]);
    assert!(ok, "`let buf: u8[24] = 0` 应当能编能跑：{out}");
    assert!(
        out.contains("n=12"),
        "24 个字节只应有 5+7 非零（其余全 0）：{out}"
    );
    // 生成的 C 里必须是 `{0}`（不是 `(zl_array)0u`）
    let c = std::fs::read_to_string(dir.join("target/zl-build/host-debug-src-main/main.c"))
        .expect("生成物");
    assert!(
        c.contains("u8 v_buf[24] = {0};"),
        "应生成 C 的零初始化：\n{c}"
    );
    assert!(
        !c.contains("zl_array"),
        "不该再有 `zl_array` 这个不存在的类型：\n{c}"
    );
    // 真机档（clang + 链接）也要过
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "src/main.zl"],
    );
    assert!(ok, "真机档也应当能编：{out}");
    assert!(out.contains("Flash"), "应有资源报告：{out}");
}

/// 反例：**数组整体赋值为 0**（`state.buf = 0`）⇒ 点名报错，不生成编不过的 C。
///
/// C 里数组不可赋值（`zl_state.buf = (zl_array)0u;` 两处都错：类型不存在、数组不可赋值）。
#[test]
fn c_whole_array_assignment_from_zero_is_named() {
    let dir = project(
        "array-assign",
        "state S = { buf: u8[4] = 0, n: u8 = 0 }\n\n\
         fn f() {\n  \
         state.buf = 0\n  \
         state.n = state.buf[0]\n}\n\n\
         every 1s { f() }\n",
    );
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "src/main.zl"],
    );
    assert!(!ok, "数组整体赋值为 0 应当报错：{out}");
    assert!(out.contains("error[E8002]"), "应报 E8002：{out}");
    assert!(out.contains("数组整体赋值"), "应点名叫什么是错的：{out}");
    assert!(out.contains("零初始化"), "应给出可行写法：{out}");
    assert!(!out.contains("zl_array"), "不该把错误留到 C 编译器：{out}");
}

/// 正例：**`0` 当数组实参**（`total(0)`）也是同一条"零填充"规则 —— 三个位置都要能用。
///
/// 修之前它和 `let … = 0` 一样生成 `(zl_array)0u`（C 编不过）。
#[test]
fn c_zero_as_an_array_argument_is_zero_filled() {
    let dir = project(
        "zero-arg",
        "state S = { n: u16 = 7 }

         fn total(a: u16[3]) -> u16 { a[0] +% a[1] +% a[2] }

         fn f() {
  state.n = total(0)
}

         every 1s { f() }
",
    );
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "src/main.zl"]);
    assert!(ok, "`total(0)` 应当能编能跑：{out}");
    assert!(out.contains("n=0"), "三个元素全零 ⇒ 0：{out}");
}

/// 自研后端（`--backend zl`）：同一段代码**明确报不支持**，而不是把 0 当数组基址。
///
/// 修之前它把 `0` 当标量写进槽位、随后按下标算出基址 `0 + i*4` ⇒ 写**地址 0**
/// （真机上就是一句 `str` 打到 Flash 向量表），而解释器里看不出（内存初值是 0）。
/// 这条钉住"宁可报错，也不生成静默错值"；自研后端以后支持局部数组时把这条改成断言值。
#[test]
fn c_native_backend_rejects_local_array_zero_init_by_name() {
    let dir = project(
        "zero-init-native",
        "fn bench() -> u8 {
  let buf: u8[16] = 0
  buf[0] = 5u8
  buf[0]
}
",
    );
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--backend",
            "zl",
            "src/main.zl",
        ],
    );
    assert!(!ok, "自研后端应当明确报不支持：{out}");
    assert!(out.contains("error[E8002]"), "应报 E8002：{out}");
    assert!(
        out.contains("ArrayLit") || out.contains("数组字面量"),
        "应点名是「数组值」这条边界：{out}"
    );
}

/// 反例：`let f: u8[4] = 5` ⇒ HIR 的 `E3001`（只有 `0` 是零填充，别的标量不是数组初值）。
#[test]
fn c_nonzero_scalar_initializer_for_an_array_is_rejected() {
    let dir = project(
        "nonzero-init",
        "state S = { n: u8 = 0 }\n\n\
         fn f() {\n  \
         let buf: u8[4] = 5\n  \
         state.n = buf[0]\n}\n\n\
         every 1s { f() }\n",
    );
    let (ok, out) = test_project(&dir);
    assert!(!ok, "非零标量不能初始化数组：{out}");
    assert!(out.contains("error[E3001]"), "应报 E3001：{out}");
}
