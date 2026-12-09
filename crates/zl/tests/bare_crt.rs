//! 真机档 `-O0` 的 AEABI 运行时助手：**`__aeabi_memcpy`（含 /4 /8）**（docs/15 S53）。
//!
//! 修前的实测失败（2026-10-18，`examples/dht11-at-wifi` 的 debug 档）：
//!
//! ```text
//! rust-lld: error: undefined symbol: __aeabi_memcpy
//! >>> referenced by main.c
//! >>>               .../main.c.o:(zl_fn_espressif_esp8266ex__at_tcp_connect)
//! ```
//!
//! 根因不是"用户写了 memcpy"：**数组字面量按值传给方法**（`console.write([65u8, …])`）
//! 在生成的 C 里是复合字面量 `((u8[19]){ … })`，clang 在 `-O0` 下从 `.rodata` 逐字节
//! 拷进临时数组 ⇒ 发 `__aeabi_memcpy`；而 `--release`（-O2）把这次拷贝消掉了，所以
//! 只有真机档的 debug 构建才暴露。裸机运行时（`-nostdlib`）当时只补了
//! `__aeabi_memclr`，同族的 `memcpy` 缺失。
//!
//! 这里钉住三件事：
//! 1. 触发形状真的出现在**生成的 C** 里（`(u8[19]){ … }`），否则测试会变成空转；
//! 2. debug 档（`-O0`）**能链接**，`parse_elf` 的未定义符号为 0，且 ELF 里真的有
//!    `__aeabi_memcpy`（证明它是被这次拷贝引用进来的，不是只写在源码里）；
//! 3. 运行时源码单编出来的目标文件里，`__aeabi_memclr{,4,8}` / `__aeabi_memcpy{,4,8}`
//!    **六个都在**（`/4` `/8` 通常被 `--gc-sections` 回收，所以另编一份 `.o` 看符号）。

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

fn llvm_tool(name: &str) -> Option<PathBuf> {
    for dir in [
        "/opt/homebrew/opt/llvm/bin",
        "/usr/local/opt/llvm/bin",
        "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin",
    ] {
        let p = PathBuf::from(dir).join(name);
        // 弱断言-可接受：这里只挑**候选可执行文件**是否存在（找到后真的运行它并读输出）；
        // 符号级断言走下面的 parse_elf / llvm-nm。
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// 夹具：一个 Uart（板级 `usart1`）+ 一个把 `u8[64]` 按值收下的函数。
///
/// `console.write([65u8, 84u8, …19 字节…])` 是**数组字面量作实参** —— 正是修前
/// `espressif/esp8266ex` 的 `at_tcp_connect` 触发 `__aeabi_memcpy` 的形状。
fn fixture() -> PathBuf {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/bare-crt-memcpy");
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/bare-crt-memcpy\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"裸机运行时 __aeabi_memcpy 夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"zhul/bluepill\" = {{ path = \"{}\" }}\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/zhul/bluepill").display(),
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写夹具清单");
    let lit = b"AT+CIPSTART=\"TCP\",\"";
    let elems: Vec<String> = lit.iter().map(|b| format!("{b}u8")).collect();
    std::fs::write(
        dir.join("main.zl"),
        format!(
            "import \"zhul/bluepill\" as board\n\n\
             periph console: Uart(baud = 115_200) on board.usart1\n\n\
             fn drain(in b: u8[64]) -> u32 {{\n  b[0] as u32\n}}\n\n\
             fn main() {{\n  console.write([{}])\n  let buf: u8[64] = 0\n  buf[0] = 7u8\n  \
             let n: u32 = drain(buf)\n  if n == 7u32 {{\n    console.write([79u8, 75u8])\n  }}\n}}\n",
            elems.join(", ")
        ),
    )
    .expect("写夹具源文件");
    dir
}

/// `-O0` 真机档：数组字面量 → `__aeabi_memcpy`，必须能链接且未定义符号为 0。
#[test]
fn debug_build_links_and_resolves_aeabi_memcpy() {
    let dir = fixture();
    let c_path = dir.join("main.c");
    let (ok, log) = run(
        &dir,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "--emit-c",
            c_path.to_str().expect("路径"),
            "main.zl",
        ],
    );
    assert!(
        ok,
        "修前这里就是 `undefined symbol: __aeabi_memcpy`；现在 debug 档应能链接：{log}"
    );
    assert!(
        !log.contains("undefined symbol"),
        "链接日志里不该再有未定义符号：{log}"
    );

    // ① 触发形状真的在生成的 C 里（19 字节数组字面量 ⇒ 复合字面量临时量）
    let text = std::fs::read_to_string(&c_path).expect("读 main.c");
    assert!(
        text.contains("(u8[19]){"),
        "生成的 C 里应有 19 字节复合字面量（`__aeabi_memcpy` 的触发形状），否则这条测试是空转：\n{text}"
    );

    // ② ELF：未定义符号 0，且 `__aeabi_memcpy` 真的被链进来（定义在运行时里）
    let elf_path = dir.join("target/zl-build/thumbv7m-debug-main/app.elf");
    let elf = std::fs::read(&elf_path).expect("读 ELF");
    let obj = zl_link::parse_elf(&elf).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "产物里有未定义符号：{:?}",
        obj.undefined
    );
    assert!(
        obj.symbols.contains_key("__aeabi_memcpy"),
        "ELF 里应有 `__aeabi_memcpy`（证明它被这次拷贝引用、由运行时提供）；前 40 个符号：{:?}",
        obj.symbols.keys().take(40).collect::<Vec<_>>()
    );

    // ③ 外部工具复核（本机有 llvm-nm 才跑，没有就**打印原因**，不静默通过）
    match llvm_tool("llvm-nm") {
        Some(nm) => {
            let out = Command::new(&nm)
                .args(["-u", elf_path.to_str().expect("路径")])
                .output()
                .expect("运行 llvm-nm");
            assert!(out.status.success(), "llvm-nm 运行失败");
            let undef = String::from_utf8_lossy(&out.stdout);
            let lines: Vec<&str> = undef.lines().filter(|l| !l.trim().is_empty()).collect();
            assert!(lines.is_empty(), "llvm-nm -u 应空，实际：{lines:?}");
        }
        None => eprintln!("跳过 llvm-nm -u 复核：本机没有 llvm-nm（ELF 符号表断言已覆盖）"),
    }
}

/// 运行时**源码**单编出来的 `.o` 里，`memclr`/`memcpy` 两个家族的六个入口都在。
#[test]
fn bare_runtime_defines_the_whole_aeabi_memcpy_family() {
    let root = workspace_root();
    let rt = root.join("crates/zl-rt/runtime/zl_rt_bare.c");
    let out_dir = root.join("target/zl-e2e/bare-crt-runtime-obj");
    std::fs::create_dir_all(&out_dir).expect("建输出目录");
    let obj = out_dir.join("zl_rt_bare.o");
    let st = Command::new("clang")
        .args([
            "--target=thumbv7m-none-eabi",
            "-mcpu=cortex-m3",
            "-O0",
            "-ffreestanding",
            "-nostdlib",
            "-c",
        ])
        .arg(&rt)
        .arg(format!("-I{}", root.join("crates/zl-rt/runtime").display()))
        .arg("-o")
        .arg(&obj)
        .output();
    let st = match st {
        Ok(o) => o,
        Err(e) => {
            eprintln!("跳过：本机没有可用的 clang（{e}）");
            return;
        }
    };
    assert!(
        st.status.success(),
        "编译 zl_rt_bare.c 失败：{}",
        String::from_utf8_lossy(&st.stderr)
    );
    let bytes = std::fs::read(&obj).expect("读目标文件");
    let parsed = zl_link::parse_elf(&bytes).expect("目标文件不是 ELF");
    for sym in [
        "__aeabi_memclr",
        "__aeabi_memclr4",
        "__aeabi_memclr8",
        "__aeabi_memcpy",
        "__aeabi_memcpy4",
        "__aeabi_memcpy8",
    ] {
        let hit = parsed.symbols.get(sym).is_some_and(|v| *v != 0);
        assert!(
            hit,
            "zl_rt_bare.c 里没有定义 `{sym}`（AAPCS 的编译器运行时接口，-nostdlib 下必须自带）"
        );
    }
}
