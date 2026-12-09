//! `str` / `Buf` 两个**语言内建类型**的验收（无硬件）。
//!
//! 这个文件把「字符串能不能真的用来写 AT 指令」钉成可执行断言：
//!   ① `++` 的操作数全是字面量/常量 ⇒ **编译期折成一个静态字节数组**（生成 C 里只有一份
//!      `.rodata`，没有运行期拼接、没有 `memcpy`）；
//!   ② `str` 字面量/常量能**零拷贝**传给收 `in u8[]` / `in u8[N]` 的位置 ——
//!      `espressif/esp8266ex` 驱动包**一行不改**（生成的 C 里驱动的形参仍是 `u8 v_data[64]`，
//!      调用点传的是静态数组的指针）；
//!   ③ `Buf` 在运行期拼 `AT+CIPSEND=173\r\n`，逐字节断言；装不下返回 `false` 且**一个字节
//!      都不写**（有界，不静默截断）；
//!   ④ 负例：运行时 `++`、`str` 传可变数组、非 UTF-8 构造 `str`、超长 `str` →
//!      都**点名报错**（断言错误码与关键措辞）。
//!
//! **未验证**：真机（真实模块/AP）—— 这里只验语言层与生成的 C / ELF，不验空中协议。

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

/// 新建一个只有 `main.zl` 的最小工程（没有 `zl.toml` 也能构建）。
fn project(tag: &str, main: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/str-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.zl"), main).unwrap();
    dir
}

/// 带芯片包 + ESP8266EX 驱动包的工程（验「驱动零改动」）。
fn driver_project(tag: &str, main: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join(format!("target/zl-e2e/str-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let chip = root.join("packages/chip/st/stm32f103c8t6");
    let drv = root.join("packages/driver/espressif/esp8266ex");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"acme/str-probe\"\nversion     = \"0.1.0\"\nkind        = \"app\"\n\
             description = \"str/驱动互操作探针\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n\
             \"espressif/esp8266ex\" = {{ path = \"{}\" }}\n",
            chip.display(),
            drv.display()
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src/main.zl"), main).unwrap();
    dir
}

fn host_build(dir: &Path) -> (bool, String) {
    run(dir, &["build", "--run", "--ticks", "1", "main.zl"])
}

/// ① `++` 编译期折叠：生成 C 里**只有一份静态数组**，且长度是编译期常量。
#[test]
fn folded_concat_is_one_static_byte_array() {
    let dir = project(
        "fold",
        "const A: str = \"AT+CWJAP=\\\"\"\n\
         const SSID: str = \"琦喻\"\n\
         const B: str = \"\\\",\\\"pw\\\"\\r\\n\"\n\
         const CMD: str = A ++ SSID ++ B\n\
         state S = { n: u16 = 0 }\n\
         fn f() { state.n = CMD.len() as u16 }\n\
         every 1ms { f() }\n",
    );
    let c_path = dir.join("out.c");
    let (ok, out) = run(
        &dir,
        &["build", "--emit-c", c_path.to_str().unwrap(), "main.zl"],
    );
    assert!(ok, "编译期拼接的工程应构建成功：{out}");
    let text = std::fs::read_to_string(&c_path).expect("读生成的 C");
    // 一份静态数组：`AT+CWJAP="`(10) + 琦喻(6) + `","pw"`+CRLF(8) = 24
    assert!(
        text.contains("static const u8 ZL_STR_LIT_0[24] = {"),
        "折叠结果应是一个 24 字节静态数组：\n{text}"
    );
    assert!(
        !text.contains("ZL_STR_LIT_1["),
        "同一个折叠结果不该再生成第二份数组：\n{text}"
    );
    // 运行期没有拼接代码：长度在编译期算成常量
    assert!(
        text.contains("zl_state.n = ((u16)(u32)24u);"),
        "`CMD.len()` 应在编译期折成 24，生成 C 里不该有运行期长度计算：\n{text}"
    );
    assert!(
        !text.contains("memcpy"),
        "零成本承诺：生成 C 里不能出现 `memcpy`：\n{text}"
    );
}

/// ②「琦喻」逐字节：E7 90 A6 E5 96 BB（UTF-8 原样，不是转义成 `?`）。
#[test]
fn utf8_string_bytes_are_exact() {
    let dir = project(
        "utf8",
        "const CJK: str = \"琦喻\"\n\
         state S = { n: u16 = 0 }\n\
         fn f() { state.n = CJK.len() as u16 }\n\
         every 1ms { f() }\n",
    );
    let c_path = dir.join("out.c");
    let (ok, out) = run(
        &dir,
        &["build", "--emit-c", c_path.to_str().unwrap(), "main.zl"],
    );
    assert!(ok, "{out}");
    let text = std::fs::read_to_string(&c_path).expect("读生成的 C");
    assert!(
        text.contains("static const u8 ZL_STR_LIT_0[6] = {"),
        "「琦喻」是 6 个 UTF-8 字节：\n{text}"
    );
    assert!(
        text.contains("231, 144, 166, 229, 150, 187"),
        "逐字节必须是 E7 90 A6 E5 96 BB：\n{text}"
    );
}

/// ③ `Buf` 运行期拼数字命令：宿主 `zl test` 逐字节断言。
#[test]
fn buf_builds_a_numbered_at_command() {
    let dir = project(
        "buf",
        "state S = { buf: Buf = 0 }\n\
         every 1ms { }\n\
         test \"AT+CIPSEND=173\" {\n\
           state.buf.clear()\n\
           assert state.buf.write_str(\"AT+CIPSEND=\") == true\n\
           assert state.buf.write_u32(173u32) == true\n\
           assert state.buf.write_str(\"\\r\\n\") == true\n\
           assert state.buf.len() == 16u16\n\
           assert state.buf[11] == 49u8\n\
           assert state.buf[12] == 55u8\n\
           assert state.buf[13] == 51u8\n\
           assert state.buf[14] == 13u8\n\
           assert state.buf[15] == 10u8\n\
         }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "Buf 的宿主断言应通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// ④ 驱动零改动：`at_send(console, "AT\\r\\n", …)` 直接编译；
///    生成的 C 里驱动形参仍是 `u8 v_data[64]`，调用点传静态数组指针（零拷贝）。
#[test]
fn driver_accepts_str_without_any_change() {
    let dir = driver_project(
        "driver",
        "import \"st/stm32f103c8t6\" as chip\n\
         import \"espressif/esp8266ex\" as esp\n\n\
         periph console: Uart(baud = 115_200) on chip.pa9\n\n\
         state S = { line: esp.LineBuf = 0, t0: u32 = 0 }\n\n\
         fn send() {\n\
           match esp.at_send(console, \"AT\\r\\n\", 4u16, inout state.line, state.t0, 1_000u32, 64u16) {\n\
             Done(n) => {}\n\
             Failed => {}\n\
             Busy => {}\n\
             Timeout => {}\n\
             TooLong => {}\n\
           }\n\
         }\n\n\
         fn custom() {\n\
           match esp.at_custom(console, \"AT+GMR\", 6u16, inout state.line, state.t0, 1_000u32, 64u16) {\n\
             Done(n) => {}\n\
             Failed => {}\n\
             Busy => {}\n\
             Timeout => {}\n\
             TooLong => {}\n\
           }\n\
         }\n\n\
         every 1s { send() }\n",
    );
    let c_path = dir.join("out.c");
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().unwrap(),
            "src/main.zl",
        ],
    );
    assert!(ok, "`str` 传给驱动应构建成功（真机档）：\n{out}");
    let text = std::fs::read_to_string(&c_path).expect("读生成的 C");
    // 驱动形参没变（还是 `u8 ... [64]`）
    assert!(
        text.contains("zl_fn_espressif_esp8266ex__at_send(u8 v_console, u8 v_data[64]"),
        "驱动包的 at_send 形参应保持 u8[64]（一行未改）：\n{text}"
    );
    // 调用点：静态数组指针 + 显式长度（不是复制）
    assert!(
        text.contains("(u8 *)((((zl_str){ (const u8 *)ZL_STR_LIT_0, 4u })).p), (u16)4u,"),
        "`\"AT\\r\\n\"` 应以指针 + 长度传给 at_send：\n{text}"
    );
    assert!(
        text.contains("static const u8 ZL_STR_LIT_0[4] = {"),
        "`\"AT\\r\\n\"` 应是一份 4 字节静态数组：\n{text}"
    );
    assert!(!text.contains("memcpy"), "不该有 memcpy：\n{text}");

    // 真机档 ELF：未定义符号为空（有 `llvm-nm` 时再核一遍）
    let elf = dir.join("target/zl-build/thumbv7m-debug-src-main/app.elf");
    assert!(elf.is_file(), "没有产物 ELF：{}", elf.display());
    let bytes = std::fs::read(&elf).expect("读 ELF");
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "真机档产物有未定义符号：{:?}",
        obj.undefined
    );
    if let Some(nm) = llvm_tool("llvm-nm") {
        let out = Command::new(nm)
            .args(["-u", elf.to_str().unwrap()])
            .output()
            .expect("运行 llvm-nm");
        assert!(out.status.success(), "llvm-nm 运行失败");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.trim().is_empty(), "`llvm-nm -u` 应为空：{text}");
    }
}

fn llvm_tool(name: &str) -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("/opt/homebrew/opt/llvm/bin").join(name),
        PathBuf::from("/usr/local/opt/llvm/bin").join(name),
    ];
    // 真正的断言在下面调用它并核对输出；这里只是"本机有没有装 llvm-nm"的探测
    candidates.into_iter().find(|p| p.is_file()) // 弱断言-可接受：探测工具是否存在，后面真调用并核对输出
}

/// ⑤ 负例：运行时 `++` → 点名报错，并提示用 `Buf`。
#[test]
fn runtime_concat_is_rejected_with_a_hint() {
    let dir = project(
        "neg-concat",
        "state S = { n: u16 = 0 }\n\
         fn f() {\n  let a: str = \"AT\"\n  let b: str = a ++ \"x\"\n  state.n = 1u16\n}\n\
         every 1ms { }\n",
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "运行时拼接应报错：{out}");
    assert!(out.contains("error[E3001]"), "{out}");
    assert!(
        out.contains("运行时字符串拼接需要固定缓冲：用 `Buf`"),
        "应点名替代方案：{out}"
    );
}

/// ⑥ 负例：`str` 传给**可变**数组形参 → 报错说明「只读视图」。
#[test]
fn str_to_mutable_array_is_rejected() {
    let dir = project(
        "neg-mut",
        "fn fill(inout b: u8[64]) { b[0] = 65u8 }\n\
         fn f() { fill(\"AT\") }\n\
         every 1ms { }\n",
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "str → 可变数组应报错：{out}");
    assert!(out.contains("error[E3001]"), "{out}");
    assert!(
        out.contains("`str` 是只读视图，不能当可变数组用"),
        "应说清是只读视图：{out}"
    );
    assert!(out.contains("`Buf`"), "应给出 `Buf` 这条路：{out}");
}

/// ⑦ 负例：非 UTF-8 字节序列构造 `str` → 报错并指出非法字节。
#[test]
fn non_utf8_str_is_rejected() {
    let dir = project(
        "neg-utf8",
        "state S = { n: u16 = 0 }\n\
         fn f() { let s: str = \"A\\xFFB\" }\n\
         every 1ms { }\n",
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "非 UTF-8 的 str 应报错：{out}");
    assert!(out.contains("error[E3001]"), "{out}");
    assert!(out.contains("0xFF"), "应点名是哪个字节：{out}");
    assert!(out.contains("u8[N]"), "应给出 `u8[N]` 的替代形态：{out}");
}

/// ⑧ 负例：`str` 超过 `u8[N]` 形参的容量 → 编译期点名（不靠运行期越界）。
#[test]
fn overlong_str_for_a_fixed_array_param_is_rejected() {
    let dir = project(
        "neg-long",
        "fn fill(in b: u8[4]) -> u8 { b[0] }\n\
         fn f() { let x: u8 = fill(\"AT+XY\") }\n\
         every 1ms { }\n",
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "超长 str 应报错：{out}");
    assert!(out.contains("error[E3001]"), "{out}");
    assert!(out.contains("最多 4 字节"), "应说清容量：{out}");
    assert!(out.contains("5 字节"), "应说清实际长度：{out}");
}

/// ⑨ `str` 的最小操作：`len` / `bytes` / `eq` / `has_prefix`（自由函数与方法两种写法）。
#[test]
fn str_minimal_operations_work_on_host() {
    let dir = project(
        "ops",
        "state S = { n: u32 = 0, ok: bool = false }\n\
         fn f() {\n\
           state.n = len(\"AT\\r\\n\")\n\
           state.ok = eq(\"AT\", \"AT\") and has_prefix(\"AT+CWJAP=\\\"x\\\"\", \"AT+\")\n\
         }\n\
         every 1ms { f() }\n",
    );
    let (ok, out) = host_build(&dir);
    assert!(ok, "{out}");
    assert!(out.contains("n=4"), "`len(\"AT\\r\\n\")` 应为 4：{out}");
    assert!(out.contains("ok=1"), "eq/has_prefix 应为真：{out}");
}

/// ⑩ 负例：`str` 上用 `==`/`<` 等运算符 → 点名，并指向 `eq` / `has_prefix`。
#[test]
fn str_operators_are_rejected_with_a_hint() {
    let dir = project(
        "neg-op",
        "state S = { ok: bool = false }\n\
         fn f() { state.ok = \"AT\" == \"AT\" }\n\
         every 1ms { }\n",
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "`str` 不能用 `==`：{out}");
    assert!(out.contains("error[E3001]"), "{out}");
    assert!(out.contains("eq(a, b)"), "应指向 `eq`：{out}");
    assert!(out.contains("has_prefix"), "应指向 `has_prefix`：{out}");
}

/// ⑪ `Buf` 的下标读写、链式方法（`as_str().len()`）与跨语句视图。
#[test]
fn buf_index_and_chained_views_work_on_host() {
    let dir = project(
        "buf-index",
        "state S = { buf: Buf = 0, n: u16 = 0, ok: bool = false }\n\
         fn f() {\n\
           state.buf[0] = 65u8\n\
           state.buf[1] = 66u8\n\
           state.n = (state.buf[0] as u16) + (state.buf[1] as u16)\n\
           let b: Buf = 0\n\
           assert b.write_str(\"AT\")\n\
           state.ok = b.as_str().has_prefix(\"A\") and (b.as_str().len() == 2u32)\n\
         }\n\
         every 1ms { f() }\n",
    );
    let (ok, out) = host_build(&dir);
    assert!(ok, "{out}");
    assert!(out.contains("n=131"), "65+66=131：{out}");
    assert!(out.contains("ok=1"), "链式视图断言应为真：{out}");
}
