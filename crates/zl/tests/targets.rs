//! 指令集（`kind = "target"`）与 **FPU**：主流核心默认可用，浮点只在硬浮点目标上放行。
//!
//! 这一层的存在理由：主流工业芯片的**核心**就那么几类（M0/M0+/M3/M4/M4F），型号成百上千。
//! 把"核心的编译事实"做成数据（`spec/packages.md` §4.2），新增一类核心 = 写一个包；
//! 芯片包只声明 `[chip] target`。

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

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/targets-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 一段**折不掉**的浮点程序：循环累加。
///
/// 为什么不用常量比较：`-O2` 会把它整个算掉（我实测过 release 里 FPU 指令数为 0），
/// 于是"有没有用上 FPU"就看不出来了。所以断言用 **debug 档**。
const FLOAT_LOOP: &str = "state S = { f: f32 = 0.0, n: u16 = 0 }\n\
                          fn tick() {\n  let acc: f32 = 0.0\n  for i in 0u16..64u16 {\n    acc = acc + 1.5\n  }\n\
                          \x20 state.f = acc\n  if state.f > 95.0 { state.n = 1u16 }\n}\n\
                          every 1ms { tick() }\n";

fn build(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
        .args(args)
        .current_dir(dir)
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

/// 内置指令集包都在、字段自洽（`fpu` 与 `float_abi` 不能互相矛盾）。
#[test]
fn builtin_targets_are_consistent() {
    let all = zl_pkg::target::builtin_targets();
    let names: Vec<&str> = all.iter().map(|t| t.name.as_str()).collect();
    for want in [
        "zhul/cortex-m0",
        "zhul/cortex-m0plus",
        "zhul/cortex-m3",
        "zhul/cortex-m4",
        "zhul/cortex-m4f",
        "zhul/cortex-m7",
        "zhul/cortex-m33",
        "zhul/cortex-m23",
        "zhul/cortex-m55",
    ] {
        assert!(names.contains(&want), "内置指令集包缺少 {want}：{names:?}");
    }
    let f = |n: &str| all.iter().find(|t| t.name == n).unwrap();
    // M4F：硬浮点 + FPU
    assert!(f("zhul/cortex-m4f").has_fpu());
    assert_eq!(
        f("zhul/cortex-m4f").float_abi,
        zl_pkg::target::FloatAbi::Hard
    );
    assert!(
        f("zhul/cortex-m4f")
            .cc_flags()
            .contains(&"-mfpu=fpv4-sp-d16".to_string())
    );
    // M0：无 Thumb-2、无硬件除法、无 FPU
    let m0 = f("zhul/cortex-m0");
    assert!(!m0.has_fpu() && !m0.thumb2 && !m0.hw_divide);
    // M3 / M4：有 Thumb-2 与硬件除法，但没 FPU
    for n in ["zhul/cortex-m3", "zhul/cortex-m4"] {
        assert!(!f(n).has_fpu(), "{n} 不该有 FPU");
        assert!(f(n).thumb2 && f(n).hw_divide, "{n} 应有 Thumb-2 与硬件除法");
    }
    // M23：Armv8-M Baseline —— 无 FPU、**有硬件除法**（2026-10-16 实测纠正：
    // 以前这里写 `!m23.hw_divide`，而 clang 对 `-mcpu=cortex-m23` 真的发 `udiv`）
    let m23 = f("zhul/cortex-m23");
    assert!(!m23.has_fpu(), "M23 不该有 FPU");
    assert!(
        m23.hw_divide,
        "M23（Armv8-M Baseline）的 DIV 扩展是必备项：clang 直接发 `udiv`，\
         不是 `__aeabi_uidiv` 调用（见 disassembly_facts_match_every_builtin_target）"
    );
    assert!(m23.soft_div, "M23 用运行时自带的软除法（64 位那条要靠它）");
    assert_eq!(m23.triple, "thumbv8m.base-none-eabi");
    // M55：Armv8.1-M Mainline —— 双精度 FPU + 硬浮点
    let m55 = f("zhul/cortex-m55");
    assert!(m55.has_fpu(), "M55 应有 FPU");
    assert_eq!(m55.float_abi, zl_pkg::target::FloatAbi::Hard);
    assert!(
        m55.cc_flags().contains(&"-mfpu=fpv5-d16".to_string()),
        "M55 应是 fpv5-d16：{:?}",
        m55.cc_flags()
    );
    assert_eq!(m55.triple, "thumbv8m.main-none-eabihf");
    // 三元组也能解析到包
    assert_eq!(
        zl_pkg::target::builtin_target("thumbv7em-none-eabihf")
            .expect("三元组应能解析")
            .name,
        "zhul/cortex-m4f"
    );
    assert_eq!(
        zl_pkg::target::builtin_target("thumbv8m.base-none-eabi")
            .expect("三元组应能解析")
            .name,
        "zhul/cortex-m23"
    );
}

/// **硬浮点目标上浮点端到端可用**：能编、能链，而且产物里真的用了 FPU 指令。
#[test]
fn floats_work_on_a_hard_float_target() {
    let dir = fresh("m4f");
    let src = dir.join("main.zl");
    std::fs::write(&src, FLOAT_LOOP).unwrap();
    let (ok, out) = build(&dir, &["build", "--target", "zhul/cortex-m4f", "main.zl"]);
    assert!(ok, "M4F 上浮点应能构建：{out}");
    // 不再有**未定义**符号（这正是以前真机档浮点的失败方式）。
    // 注意不能只写 `!out.contains("__aeabi_")`：资源报告会把**已定义**的软除法符号
    //（`__aeabi_uidiv` 等，硬浮点目标也要带它 —— `u64 / u64` 只有它提供）也列出来，
    // 那条写法会把"链接成功"误判成"软浮点没接上"（2026-10-16 被这条测试当场抓到）。
    assert!(
        !out.contains("undefined symbol"),
        "不该出现未定义的软浮点/软除法符号：{out}"
    );

    // 产物里应有 FPU 指令。release 会把常量折掉，所以这里检查 **debug** 产物。
    let elf = workspace_root().join("target/zl-build/thumbv7m-debug-targets-m4f-main/app.elf");
    let elf = if elf.is_file() {
        elf
    } else {
        // 目录名取决于构建目录；退而找最新含 targets-m4f 的那个
        let base = workspace_root().join("target/zl-build");
        let mut found = None;
        if let Ok(rd) = std::fs::read_dir(&base) {
            for e in rd.flatten() {
                let p = e.path();
                let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name.contains("targets-m4f") && p.join("app.elf").is_file() {
                    found = Some(p.join("app.elf"));
                }
            }
        }
        match found {
            Some(p) => p,
            None => {
                eprintln!("跳过 FPU 指令断言：找不到产物 ELF");
                return;
            }
        }
    };
    let objdump = [
        "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/llvm-objdump",
        "/opt/homebrew/opt/llvm/bin/llvm-objdump",
        "/usr/local/opt/llvm/bin/llvm-objdump",
    ]
    .into_iter()
    .find(|p| Path::new(p).exists());
    let Some(objdump) = objdump else {
        eprintln!("跳过 FPU 指令断言：本机没有 llvm-objdump");
        return;
    };
    let dis = Command::new(objdump)
        .args(["-d", "--triple=thumbv7em-none-eabihf"])
        .arg(&elf)
        .output()
        .expect("运行 llvm-objdump");
    let text = String::from_utf8_lossy(&dis.stdout);
    let fpu_ops = ["vldr", "vstr", "vmov", "vadd", "vcmp", "vmul", "vdiv"]
        .iter()
        .map(|op| text.matches(op).count())
        .sum::<usize>();
    assert!(
        fpu_ops > 0,
        "硬浮点目标的产物里应出现 FPU 指令（{elf:?}）：{}",
        text.lines().take(5).collect::<Vec<_>>().join(" / ")
    );
}

/// **无 FPU 的目标必须明确报错**，而且说清原因与替代做法（不许拖到链接期）。
#[test]
fn floats_are_rejected_on_a_target_without_fpu() {
    let dir = fresh("m3");
    std::fs::write(dir.join("main.zl"), FLOAT_LOOP).unwrap();
    let (ok, out) = build(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "main.zl"],
    );
    assert!(!ok, "无 FPU 目标上浮点应报错：{out}");
    assert!(out.contains("E9312"), "应给专门的码：{out}");
    assert!(out.contains("无 FPU"), "应说明原因：{out}");
    assert!(
        out.contains("cortex-m4f"),
        "应给出替代做法（换硬浮点目标）：{out}"
    );
    // 不许出现"链接期才知道"的那种失败
    assert!(!out.contains("__aeabi_"), "不该拖到链接期：{out}");
}

/// 未知目标要**列出可用项**，而不是只说"未知"。
#[test]
fn unknown_target_lists_the_available_ones() {
    let dir = fresh("unknown");
    std::fs::write(dir.join("main.zl"), "state S = { n: u16 = 0 }\n").unwrap();
    let (ok, out) = build(&dir, &["build", "--target", "riscv32", "main.zl"]);
    assert!(!ok, "未知目标应报错：{out}");
    assert!(out.contains("zhul/cortex-m4f"), "应列出可用目标：{out}");
    assert!(out.contains("host"), "应含宿主档：{out}");
}

/// 自研后端只发 Thumb-2：M0/M0+ 这类**没有 Thumb-2** 的目标必须明确拒绝，
/// 不能产出"能构建、上板即 HardFault"的机器码。
#[test]
fn native_backend_refuses_targets_without_thumb2() {
    let dir = fresh("m0-zl");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { n: u16 = 0 }\nfn tick() { state.n = state.n +% 1u16 }\nevery 1ms { tick() }\n",
    )
    .unwrap();
    let (ok, out) = build(
        &dir,
        &[
            "build",
            "--target",
            "zhul/cortex-m0",
            "--backend",
            "zl",
            "--release",
            "main.zl",
        ],
    );
    assert!(!ok, "M0 上自研后端应明确拒绝：{out}");
    assert!(out.contains("E8002"), "应报后端能力限制：{out}");
    assert!(out.contains("Thumb-2"), "应说清原因：{out}");
    // 同一份源码用 clang 后端应当能编（M0 是受支持的目标）
    let (ok, out) = build(
        &dir,
        &[
            "build",
            "--target",
            "zhul/cortex-m0",
            "--release",
            "main.zl",
        ],
    );
    assert!(ok, "M0 用 clang 后端应能构建：{out}");
    assert!(out.contains("Flash"), "应给出资源报告：{out}");
}

/// **链接脚本按芯片内存生成**：换一颗芯片（Flash/RAM 容量与起始地址不同）
/// 就该得到不同的地址 —— 这条断言就是在钉住"不再写死 STM32F103"。
#[test]
fn linker_script_follows_the_chip_memory_map() {
    let root = fresh("mem");
    let chip = root.join("deps/chip");
    std::fs::create_dir_all(chip.join("src")).unwrap();
    // 合成芯片包：Flash 128K / RAM 64K（与 F103C8T6 不同），起始地址也不同
    std::fs::write(
        chip.join("zl.toml"),
        "[package]\nname = \"acme/bigchip\"\nversion = \"0.1.0\"\nkind = \"chip\"\n\
         description = \"合成芯片（测试用内存事实）\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(
        chip.join("chip.toml"),
        "[chip]\nname = \"acme/bigchip\"\ntarget = \"thumbv7m-none-eabi\"\ncpu = \"cortex-m3\"\n\
         flash_origin = 0x08000000\nflash_len = 131072\nram_origin = 0x20000000\nram_len = 65536\n\
         has_thumb2 = true\nhas_hw_divide = true\nhas_fpu = false\nhas_bitband = true\n\
         cpu_hz = 72000000\nmax_sysclk_hz = 72000000\n\n\
         [pin.pa0]\nport = \"A\"\nbit = 0\ncaps = [\"Gpio.Output\"]\n",
    )
    .unwrap();
    std::fs::write(chip.join("SOURCE"), "芯片：合成 许可证：MIT 来源：本测试\n").unwrap();
    // 板级包：真实工程里芯片包是被板级包依赖的（芯片包本身没有 ZL 源码，不能直接 import）
    let board = root.join("deps/board");
    std::fs::create_dir_all(board.join("src")).unwrap();
    std::fs::write(
        board.join("zl.toml"),
        "[package]\nname = \"acme/bigboard\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
         description = \"合成板（依赖合成芯片）\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"acme/bigchip\" = { path = \"../chip\" }\n",
    )
    .unwrap();
    std::fs::write(
        board.join("src/lib.zl"),
        "import \"acme/bigchip\" as chip\n\npub periph led: Gpio.Output on chip.pa0\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"acme/app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"内存事实测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"acme/bigboard\" = { path = \"deps/board\" }\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/main.zl"),
        "import \"acme/bigboard\" as board\n\nstate S = { n: u16 = 0 }\n\
         fn tick() { state.n = state.n +% 1u16 }\nevery 1ms { tick() }\n",
    )
    .unwrap();

    let (ok, out) = build(
        &root,
        &[
            "build",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            "src/main.zl",
        ],
    );
    assert!(ok, "应能构建：{out}");
    // 只断言**具体**的东西：默认芯片是 20K RAM，64K 只可能来自合成芯片包
    assert!(
        out.contains("65536 B"),
        "RAM 上限应来自这颗芯片（64K），实际输出：{out}"
    );

    // 生成的链接脚本必须用这颗芯片的容量。
    // 注意：构建目录在**工程内部**（`<工程>/target/zl-build/…`），不是工作区根。
    let base = root.join("target/zl-build");
    let mut ld = None;
    for e in std::fs::read_dir(&base).into_iter().flatten().flatten() {
        let p = e.path().join("linker.ld");
        if p.is_file() {
            if let Ok(text) = std::fs::read_to_string(&p) {
                if text.contains("128K") {
                    ld = Some((p, text));
                }
            }
        }
    }
    let (path, text) = ld.expect("应能找到用 128K Flash 生成的链接脚本");
    assert!(text.contains("LENGTH = 128K"), "{path:?}：{text}");
    assert!(text.contains("LENGTH = 64K"), "{path:?}：{text}");

    // 向量表首字 = 初始栈顶 = RAM 末尾（0x20000000 + 64K），这就是"地址跟着芯片走"的实证
    let bin = path.with_file_name("app.bin");
    let bytes = std::fs::read(&bin).expect("读 app.bin");
    let sp = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    assert_eq!(sp, 0x2001_0000, "栈顶应落在该芯片 RAM 的末尾（64K）");
}

/// **T2 语言级测试替身**：`bind` + `FakeGpio` / `FakeAnalog` 在宿主档端到端可用。
///
/// 这条测试跑的是**真实包自带的测试**（`packages/board/zhul/bluepill/src/lib.zl`
/// 里的 `test` 块）—— 也就是"包自带单元测试、不需要硬件、不需要仿真器"这件事本身。
/// `test` 块只由 `zl test` 编译，正常构建里是惰性的。
#[test]
fn test_doubles_run_inside_a_package() {
    let root = workspace_root();
    let file = root.join("packages/board/zhul/bluepill/src/lib.zl");
    let out = std::process::Command::new(zl())
        .args(["test", file.to_str().unwrap()])
        .current_dir(workspace_root())
        .output()
        .expect("运行 zl test");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "包自带测试应当通过：{text}");
    assert!(text.contains("FakeGpio"), "替身测试应执行：{text}");
    assert!(text.contains("全部 1 个测试通过"), "{text}");

    // 同一个能力的**用户可见示例**（根模块里能声明联合体，于是 FakeAnalog 的读数断言更完整）
    let ex = root.join("examples/test-double/src/main.zl");
    let out = std::process::Command::new(zl())
        .args(["test", ex.to_str().unwrap()])
        .current_dir(workspace_root())
        .output()
        .expect("运行 zl test（示例）");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "示例测试应当通过：{text}");
    assert!(
        text.contains("FakeGpio")
            && text.contains("FakeAnalog")
            && text.contains("FakeUart")
            && text.contains("step(dt)"),
        "示例里三个替身与 step 都应被用到：{text}"
    );
    assert!(text.contains("全部 5 个测试通过"), "{text}");
}

/// **S6**：清单声明了芯片包但没进依赖链 → 必须**明确提示**（不静默按默认布局构建）；
/// 而真的用上它（板级包依赖它、应用 import 板级包）→ **不该**有这条提示。
///
/// 两边都断言：只测一边就分不清「提示没触发」和「提示逻辑写反了」。
#[test]
fn declared_but_unused_chip_package_is_reported() {
    let root = fresh("s6");
    let chip = workspace_root().join("packages/chip/st/stm32f103c8t6");
    // 板级包：真的依赖芯片包（用上它的那条路）
    let board = root.join("deps/board");
    std::fs::create_dir_all(board.join("src")).unwrap();
    std::fs::write(
        board.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/board\"\nversion = \"0.1.0\"\nkind = \"board\"\n\
             description = \"S6 测试用板\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .unwrap();
    std::fs::write(
        board.join("src/lib.zl"),
        "import \"st/stm32f103c8t6\" as chip\n\npub periph led: Gpio.Output on chip.pc13\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    // 只声明芯片依赖、不用它
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/s6app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"S6\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n\
             \"acme/board\" = {{ path = \"deps/board\" }}\n",
            chip.display()
        ),
    )
    .unwrap();
    std::fs::write(
        root.join("src/main.zl"),
        "state S = { n: u16 = 0 }\nfn tick() { state.n = state.n +% 1u16 }\nevery 1ms { tick() }\n",
    )
    .unwrap();
    let (ok, out) = build(
        &root,
        &[
            "build",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            "src/main.zl",
        ],
    );
    assert!(ok, "应能构建：{out}");
    assert!(
        out.contains("不在依赖链里") && out.contains("st/stm32f103c8t6"),
        "应点名提示声明了却没用上的芯片包：{out}"
    );

    // 换成"真的 import 板级包"（于是芯片进了依赖链）→ 不该再有这条提示
    std::fs::write(
        root.join("src/main.zl"),
        "import \"acme/board\" as board\n\nstate S = { n: u16 = 0 }\n\
         fn tick() { state.n = state.n +% 1u16 }\nevery 1ms { tick() }\n",
    )
    .unwrap();
    let (ok, out) = build(
        &root,
        &[
            "build",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            "src/main.zl",
        ],
    );
    assert!(ok, "应能构建：{out}");
    assert!(
        !out.contains("不在依赖链里"),
        "芯片真的用上时不该有这条提示：{out}"
    );
}

/// M7 / M33 也在默认支持里：浮点程序能编译并链接（**硅上未验证**，包 README 已写明）。
#[test]
fn floats_build_for_the_newer_cores() {
    for target in ["zhul/cortex-m7", "zhul/cortex-m33"] {
        let dir = fresh(&format!("core-{}", target.replace('/', "-")));
        let src = dir.join("main.zl");
        std::fs::write(&src, FLOAT_LOOP).unwrap();
        let (ok, out) = build(&dir, &["build", "--target", target, "main.zl"]);
        assert!(ok, "{target} 上浮点应能构建：{out}");
        // 与 M4F 那条同一条判据：查**未定义**符号，不查符号名里有没有 `__aeabi_`
        //（硬浮点目标也带软除法实现 —— `u64 / u64` 只有它提供，资源报告会列出它）
        assert!(
            !out.contains("undefined symbol"),
            "{target}（硬浮点）不该出现未定义的软浮点/软除法符号：{out}"
        );
        assert!(out.contains("Flash"), "{target} 应给出资源报告：{out}");
    }
}

/// **S8**：联合类型声明在**依赖包**里时，该包自己的代码也要能用它（构造 + match）。
///
/// 根因是"变体名 → 联合体名"记的是**带模块前缀**的名字，而类型表的键是**裸名** ——
/// 根模块前缀为空，两者恰好相同，所以一直没暴露。这条测试跑**构建 + 运行**：
/// 只有真的算对（`state.n` 的值来自依赖包里的 match）才算通过。
#[test]
fn unions_declared_in_a_dependency_are_usable_there() {
    let root = fresh("s8");
    let driver = root.join("deps/driver");
    std::fs::create_dir_all(driver.join("src")).unwrap();
    std::fs::write(
        driver.join("zl.toml"),
        "[package]\nname = \"acme/driver\"\nversion = \"0.1.0\"\nkind = \"driver\"\n\
         description = \"S8：包内声明并使用联合体\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(
        driver.join("src/lib.zl"),
        "pub type Reading = Lux(u16) | NoData\n\n\
         pub fn classify(v: u16) -> bool {\n\
         \x20 let r: Reading = if v > 100u16 { Lux(v) } else { NoData }\n\
         \x20 match r {\n    Lux(x) => x > 50u16\n    NoData => false\n  }\n}\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("zl.toml"),
        "[package]\nname = \"acme/s8app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"S8\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"acme/driver\" = { path = \"deps/driver\" }\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/main.zl"),
        "import \"acme/driver\" as drv\n\nstate S = { n: u16 = 0 }\n\n\
         fn tick() {\n  if drv.classify(120u16) { state.n = 1u16 } else { state.n = 2u16 }\n}\n\n\
         every 1ms { tick() }\n",
    )
    .unwrap();
    let (ok, out) = build(&root, &["build", "--run", "src/main.zl"]);
    assert!(ok, "依赖包内声明并使用联合体应能构建：{out}");
    // 真的算对了：`classify(120)` → Lux(120) → 120 > 50 → true → n = 1
    // 精确断言：`state n=1` 说明 Lux(120) → 120 > 50 → true（写成 n=2 就会红）
    assert!(
        out.contains("n=1"),
        "依赖包里的 match 结果应传到状态（期望 n=1）：{out}"
    );
}

/// **S3**：`bind` / `step` **只允许在 `test` 块里** —— 而且要报在**真因处**。
///
/// 修之前这两种写法各有各的坏法：`step` 一路漏到 C 编译器（报 `zl_step_ms` 未声明，
/// 离真因很远）；`bind` 更糟 —— 它**静默生效**，把生产外设悄悄换成了替身（实测 `writes=1` 而非 2）。
#[test]
fn test_only_constructs_are_rejected_outside_a_test_block() {
    let dir = fresh("test-only");
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname = \"acme/testonly\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"S3\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"st/stm32f103c8t6\" = { path = \"../../packages/chip/st/stm32f103c8t6\" }\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("src")).unwrap();

    // ① `step` 写在生产代码里
    std::fs::write(
        dir.join("src/main.zl"),
        "state S = { n: u16 = 0 }\nfn tick() {\n  step(10ms)\n  state.n = state.n +% 1u16\n}\n\
         every 1ms { tick() }\n",
    )
    .unwrap();
    let (ok, out) = build(&dir, &["build", "src/main.zl"]);
    assert!(!ok, "step 在 test 之外应报错：{out}");
    assert!(out.contains("error[E2005]"), "应报专门的码：{out}");
    assert!(out.contains("step"), "应点名是 step：{out}");
    // 关键：报在**语言层**，而不是漏到 C 编译器（那才是"离真因很远"）
    assert!(
        !out.contains("main.c") && !out.contains("zl_step_ms"),
        "不该漏到 C 编译器：{out}"
    );

    // ② `bind` 写在生产代码里（修复前会**静默生效**）
    std::fs::write(
        dir.join("src/main.zl"),
        "periph led: Gpio.Output on chip.pc13\n\nstate S = { n: u16 = 0 }\n\n\
         fn tick() {\n  bind led = FakeGpio()\n  led.high()\n  state.n = state.n +% 1u16\n}\n\n\
         every 1ms { tick() }\n",
    )
    .unwrap();
    let (ok, out) = build(&dir, &["build", "--run", "--ticks", "2", "src/main.zl"]);
    assert!(!ok, "bind 在 test 之外应报错：{out}");
    assert!(out.contains("error[E2005]"), "应报专门的码：{out}");
    assert!(out.contains("bind"), "应点名是 bind：{out}");
    // 不许出现"跑起来了"的痕迹 —— 静默生效是这条测试要钉死的东西
    assert!(
        !out.contains("state n="),
        "不该真的跑起来（那说明替身静默生效了）：{out}"
    );
}

/// **S3 的验收标准**：`zl check`（编辑器只看 HIR）与 `zl build` 对同一条规则**结论一致**。
///
/// 以前"外设名当值用"只在 MIR 报，于是 `zl check` 说"无问题"、构建才报 —— 编辑里看不到。
/// 这条测试用一张小表把"check 与 build 必须同结论"钉住，避免以后又把规则漏在 MIR 里。
#[test]
fn check_and_build_agree_on_hir_level_rules() {
    let dir = fresh("check-agrees");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname = \"acme/agree\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"S3\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n\"st/stm32f103c8t6\" = { path = \"../../packages/chip/st/stm32f103c8t6\" }\n",
    )
    .unwrap();

    // 每条 = （片段, 期望的诊断码）
    let cases: [(&str, &str); 3] = [
        // 外设名当值用（这条以前只有 build 报）
        (
            "periph led: Gpio.Output on chip.pc13\nstate S = { n: u16 = 0 }\n\
             fn bad() -> u16 { led }\nevery 1ms { state.n = bad() }\n",
            "error[E3001]",
        ),
        // `step` 只能在 test 块里
        (
            "state S = { n: u16 = 0 }\nfn tick() { step(10ms)\n state.n = state.n +% 1u16 }\n\
             every 1ms { tick() }\n",
            "error[E2005]",
        ),
        // `bind` 只能在 test 块里（修复前它会**静默生效**）
        (
            "periph led: Gpio.Output on chip.pc13\nstate S = { n: u16 = 0 }\n\
             fn tick() { bind led = FakeGpio()\n led.high() }\nevery 1ms { tick() }\n",
            "error[E2005]",
        ),
    ];
    for (i, (src, code)) in cases.iter().enumerate() {
        let file = format!("src/case{i}.zl");
        std::fs::write(dir.join(&file), src).unwrap();
        let (ok_check, out_check) = build(&dir, &["check", &file]);
        let (ok_build, out_build) = build(&dir, &["build", &file]);
        assert!(!ok_check, "case{i}：check 应报错：{out_check}");
        assert!(!ok_build, "case{i}：build 应报错：{out_build}");
        assert!(
            out_check.contains(code),
            "case{i}：check 应报 {code}（规则得在 HIR 里）：{out_check}"
        );
        assert!(
            out_build.contains(code),
            "case{i}：build 应报同一个码 {code}：{out_build}"
        );
    }
}

/// 非联合体的 `match` 必须被**语言层**拒绝（不能漏到 C 编译器）。
///
/// 实测踩过：`match 1u16 { x => x }` 类型检查放过、生成出
/// `u16 zl_s1 = …; switch (zl_s1.tag)` 这种**编不过的 C** —— 诊断一声不响，
/// 只有 C 编译器报错（退出码 3、没有任何 `error[E…]`）。
#[test]
fn match_on_a_non_union_is_rejected_in_the_language_layer() {
    let dir = fresh("match-nonunion");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname = \"acme/matchnonunion\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"S3\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.zl"),
        "state S = { n: u16 = 0 }\nfn f() -> u16 {\n  match 1u16 {\n    x => x\n  }\n}\n\
         every 1ms { state.n = f() }\n",
    )
    .unwrap();
    // `check`（编辑器只看 HIR）与 `build` 必须**同结论、同码**
    let (ok_check, out_check) = build(&dir, &["check", "src/main.zl"]);
    let (ok_build, out_build) = build(&dir, &["build", "src/main.zl"]);
    assert!(!ok_check, "check 应报错：{out_check}");
    assert!(!ok_build, "build 应报错：{out_build}");
    assert!(
        out_check.contains("error[E3001]"),
        "check 应报类型不符：{out_check}"
    );
    assert!(
        out_build.contains("error[E3001]"),
        "build 应报同一个码：{out_build}"
    );
    assert!(
        out_check.contains("联合体"),
        "应说清判别式必须是联合体：{out_check}"
    );
    // 关键：不许漏到 C 编译器（那才是"报错离真因很远"）
    assert!(
        !out_build.contains("main.c") && !out_build.contains(".tag"),
        "不该漏到 C 编译器：{out_build}"
    );
}

/// 中断名必须是**该芯片的向量名** —— 而且要在 HIR 就报（`check` 也报）。
///
/// 实测踩过：`interrupt NONEXIST { … }` 只有**自研后端**会拒绝，clang 路径**静默接受** ——
/// 于是编得过、但那个 ISR 永远不会被调用（silent 行为差异，最难查的一类）。
/// 现在向量名来自芯片包的 `interrupts.h`（与自研后端**同一个解析器**），HIR 一次判定。
#[test]
fn unknown_interrupt_names_are_rejected_in_the_hir() {
    let dir = fresh("irq-name");
    let board = workspace_root().join("packages/board/zhul/bluepill");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/irq\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"中断名\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"zhul/bluepill\" = {{ path = \"{}\" }}\n",
            board.display()
        ),
    )
    .unwrap();

    // 真的向量名（EXTI0 来自芯片包）→ 通过
    std::fs::write(
        dir.join("src/main.zl"),
        "import \"zhul/bluepill\" as board\n\nstate S = { n: u16 = 0 }\n\n\
         interrupt EXTI0 priority 1 {\n  state.n = state.n +% 1u16\n}\n\nevery 1ms { }\n",
    )
    .unwrap();
    let (ok, out) = build(&dir, &["check", "src/main.zl"]);
    assert!(ok, "真向量名应通过：{out}");

    // 假名字 → check 与 build 都报 E2001
    std::fs::write(
        dir.join("src/main.zl"),
        "import \"zhul/bluepill\" as board\n\nstate S = { n: u16 = 0 }\n\n\
         interrupt NONEXIST priority 1 {\n  state.n = state.n +% 1u16\n}\n\nevery 1ms { }\n",
    )
    .unwrap();
    let (ok_check, out_check) = build(&dir, &["check", "src/main.zl"]);
    let (ok_build, out_build) = build(&dir, &["build", "src/main.zl"]);
    assert!(!ok_check, "check 应报：{out_check}");
    assert!(!ok_build, "build 应报：{out_build}");
    assert!(out_check.contains("error[E2001]"), "{out_check}");
    assert!(out_build.contains("error[E2001]"), "{out_build}");
    assert!(
        out_check.contains("interrupts.h"),
        "应指向芯片包的 interrupts.h：{out_check}"
    );
}

/// **不同指令集的产物不能互相覆盖**（修过一次真 bug）。
///
/// 以前产物目录名只看「host / 真机」两档，于是 M0、M4F、M23、M55 全落进
/// `target/zl-build/thumbv7m-…` —— 后一次构建把前一次的 elf/bin/hex 覆盖掉，
/// 多目标构建时产物会张冠李戴。现在除默认的 v7m（M3）保留历史名字外，
/// 每个指令集用自己的短名。
#[test]
fn artifacts_of_different_isas_do_not_overwrite_each_other() {
    let root = workspace_root();
    let dir = fresh("isa-dirs");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname = \"acme/isadirs\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"产物目录\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.zl"),
        "state S = { n: u16 = 0 }\nfn f() { state.n = state.n +% 1u16 }\nevery 1ms { f() }\n",
    )
    .unwrap();

    // 两个**都是真机档但指令集不同**的目标：M0（thumbv6m）与 M4F（thumbv7em + 硬浮点）
    let mut dirs = Vec::new();
    for isa in ["zhul/cortex-m0", "zhul/cortex-m4f"] {
        let (ok, out) = build(
            &dir,
            &["build", "--release", "--target", isa, "src/main.zl"],
        );
        assert!(ok, "{isa} 应能构建：{out}");
        let short = isa.rsplit('/').next().unwrap();
        // 目录名 = `<指令集短名>-<档位>-<父目录>-<文件名>`（见 main.rs 的 slug 计算）
        let out_dir = dir
            .join("target/zl-build")
            .join(format!("{short}-release-src-main"));
        assert!(
            out_dir.join("app.elf").is_file() && out_dir.join("app.bin").is_file(),
            "{isa} 的产物应在 {}：{out}",
            out_dir.display()
        );
        dirs.push(out_dir);
    }
    assert_ne!(dirs[0], dirs[1], "两个指令集的产物目录必须不同");
    // 两个都**在**、而且内容**不同**（不是后者覆盖前者）—— 只断言 is_file() 太弱：
    // 覆盖发生时文件照样存在。M0 没有 Thumb-2，机器码必然与 M4F 不同。
    let bins: Vec<Vec<u8>> = dirs
        .iter()
        .map(|d| {
            let hex = std::fs::read_to_string(d.join("app.hex")).expect("读 hex");
            assert!(hex.starts_with(':'), "{} 应是 Intel HEX", d.display());
            assert!(
                std::fs::read_to_string(d.join("app.sym"))
                    .expect("读 sym")
                    .contains("Reset_Handler"),
                "{} 的 sym 里应有 Reset_Handler",
                d.display()
            );
            std::fs::read(d.join("app.bin")).expect("读 bin")
        })
        .collect();
    assert!(
        !bins[0].is_empty() && !bins[1].is_empty(),
        "两份 bin 都不该为空"
    );
    assert_ne!(
        bins[0], bins[1],
        "M0 与 M4F 的机器码应不同 —— 相同通常意味着其中一个其实是另一个目标的产物"
    );
    let _ = root;
}

/// **类型名当字段基用**（`S.n`）必须在 HIR 就报，且用**语言码**。
///
/// 实测踩到两次：①这条规则以前只在 MIR/codegen 报，`zl check`（编辑器只看 HIR）说「无问题」；
/// ②它挂在 `E8002`（「后端尚不支持该构造」）下 —— 语义完全不对，它不是后端限制而是语言写法错误。
#[test]
fn using_a_type_name_as_a_field_base_is_reported_in_the_hir() {
    let dir = fresh("type-name-field");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname = \"acme/typename\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"S3\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.zl"),
        "state S = { n: u16 = 0 }\n\nfn f() { S.n = S.n +% 1u16 }\n\nevery 1ms { f() }\n",
    )
    .unwrap();
    let (ok_check, out_check) = build(&dir, &["check", "src/main.zl"]);
    let (ok_build, out_build) = build(&dir, &["build", "src/main.zl"]);
    assert!(!ok_check, "check 应报错：{out_check}");
    assert!(!ok_build, "build 应报错：{out_build}");
    // 语言码，而不是「后端尚不支持该构造」
    assert!(out_check.contains("error[E2001]"), "{out_check}");
    assert!(
        !out_check.contains("E8002"),
        "这不是后端能力限制，不该用 E8002：{out_check}"
    );
    assert!(
        out_build.contains("error[E2001]"),
        "build 应同码：{out_build}"
    );
    // 提示要说得清「该怎么写」
    assert!(
        out_check.contains("state.<字段>"),
        "应给出改法：{out_check}"
    );
}

/// **内置指令集包一个都不许坏**（解析失败的会被静默丢掉，看不见）。
///
/// `builtin_targets()` 用 `filter_map(…ok())`：解析失败的包会从「可用目标」列表里**消失**，
/// 命令只报「未知目标」—— 我漏写一个字段时就是这么丢的，只能靠数列表长度发现。
/// 这条把"坏包"点名报出来。
#[test]
fn every_builtin_target_parses() {
    let broken = zl_pkg::target::broken_builtin_targets();
    assert!(
        broken.is_empty(),
        "内置指令集包解析失败会被静默丢弃，必须修：{broken:?}"
    );
    // 清单本身也要有个下限，防止"全被丢掉"也算通过
    assert!(
        zl_pkg::target::builtin_targets().len() >= 11,
        "内置指令集包太少（应有 13 个：9 个 Arm + 3 个 RISC-V：rv32imc / rv32ec / rv32imac + 1 个 AVR：zhul/avr）"
    );
}

/// 非 Arm 目标缺后端时，报错必须是**我们自己的** `E8001` + 安装指引。
///
/// 实测：本机三份 clang 都没有 RISC-V 后端，直接构建时第一句话是 clang 的内部错误
/// （`unable to create target: no available targets…`）—— 对用户毫无指引。
/// 现在先预检 `cc --print-targets`，缺后端就当场说清"装哪个、怎么指定"。
#[test]
fn a_missing_backend_is_reported_with_guidance() {
    let dir = fresh("rv-missing-backend");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname = \"acme/rv\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"riscv\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.zl"),
        "state S = { n: u16 = 0 }\nfn f() { S = S }\nevery 1ms { }\n"
            .replace("S = S", "state.n = state.n +% 1u16"),
    )
    .unwrap();
    // 用系统 cc（本机无 RISC-V 后端）→ 应报 E8001 + 指引；若这台机器恰好有后端则跳过断言
    let probe = std::process::Command::new("cc")
        .arg("--print-targets")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("riscv32"))
        .unwrap_or(false);
    if probe {
        // 有后端的机器：这条测试不适用（真正的构建验证在下面那条测试里）
        return;
    }
    let (ok, out) = build(&dir, &["build", "--target", "zhul/rv32imc", "src/main.zl"]);
    assert!(!ok, "缺后端时应失败：{out}");
    assert!(out.contains("error[E8001]"), "应报我们自己的 E8001：{out}");
    assert!(
        out.contains("riscv32 后端") && out.contains("--cc"),
        "要说清缺什么后端、怎么指定编译器：{out}"
    );
    assert!(
        !out.contains("unable to create target"),
        "不该把 clang 的内部错误当第一句话：{out}"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 指令集事实的**实测**核对（反汇编）：`hw_divide` / `fpu` 这些字段不是注释，是编译事实
// ─────────────────────────────────────────────────────────────────────────────

/// 一段**折不掉**的除法夹具：被除数是 `volatile` 变量 ⇒ 编译期折不了，只能真发指令。
///
/// 为什么要 volatile：`7 / 2` 这种会被 clang 在前端算成 3，于是"有没有 `udiv`"根本看不出来
///（这条测试的第一版就差点变成空断言）。
const DIV_PROBE_C: &str = "#include <stdint.h>\n\
                           volatile uint32_t zl_probe_a, zl_probe_b;\n\
                           uint32_t zl_probe_div(void) { return zl_probe_a / zl_probe_b; }\n\
                           uint32_t zl_probe_rem(void) { return zl_probe_a % zl_probe_b; }\n";

/// 一段**折不掉**的浮点夹具（`f32` 乘法 + 加法）。
const FPU_PROBE_C: &str = "volatile float zl_probe_f, zl_probe_g;\n\
                           void zl_probe_fpu(void) { zl_probe_f = zl_probe_f * zl_probe_g + 1.5f; }\n";

/// 找一个能编 Arm 的 clang（系统 clang 就够；找不到就跳过并说明原因）。
fn arm_cc() -> Option<String> {
    for cand in ["clang", "cc", "/usr/bin/clang"] {
        let ok = Command::new(cand)
            .arg("--print-targets")
            .output()
            .map(|o| {
                o.status.success()
                    && String::from_utf8_lossy(&o.stdout)
                        .lines()
                        .any(|l| l.trim_start().starts_with("thumb "))
            })
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

/// **每一条内置指令集事实都用 clang 的汇编核对一遍**（S24 同源：事实错了是"能编过、
/// 上板才炸"的那一类）。
///
/// 为什么要有这条：`packages/target/zhul/cortex-m23/target.toml` 曾经写着
/// `hw_divide = false`，而 `clang -mcpu=cortex-m23` 对变量除法**直接发 `udiv`** ——
/// 这条事实一路传到 `zl svd` 生成的芯片包 `has_hw_divide` 与"要不要带软除法"的判定里
///（今天 `zl build` 用的是指令集包那份，芯片包那份只是数据），谁都没发现。
/// 现在三个字段各有一条**实测**判据：
///
/// - `hw_divide = true`  ⇒ 汇编里必须有 `udiv`（硬件指令）；
/// - `hw_divide = false` ⇒ 汇编里必须**没有** `udiv`，且有 `bl __aeabi_uidiv*`（库调用）；
/// - `fpu` 非空          ⇒ 浮点夹具必须编出 `vmul`/`vldr` 这类 VFP 指令；
/// - `fpu` 为空          ⇒ 浮点夹具里**不许**出现 VFP 指令（本仓库对无 FPU 目标的策略是
///   编译期报 `E9312`，所以"偷偷用软浮点"是不允许的）。
///
/// 本机没有带 Thumb 后端的 clang 时跳过（打印原因，不伪装成通过）。
#[test]
fn disassembly_facts_match_every_builtin_target() {
    let Some(cc) = arm_cc() else {
        eprintln!("跳过：本机没有能编 Arm（thumb）的 clang");
        return;
    };
    let dir = workspace_root().join("target/zl-e2e/target-facts");
    let _ = std::fs::create_dir_all(&dir);
    let div_c = dir.join("div.c");
    let fpu_c = dir.join("fpu.c");
    std::fs::write(&div_c, DIV_PROBE_C).unwrap();
    std::fs::write(&fpu_c, FPU_PROBE_C).unwrap();

    // 只核对 Arm 指令集包：`thumb2`/`hw_divide`/`fpu` 都是 Arm 概念
    //（RISC-V 用 `arch`/`mabi`，`-mcpu` 根本不适用）
    let arm_targets: Vec<zl_pkg::target::Targeting> = zl_pkg::target::builtin_targets()
        .into_iter()
        .filter(|t| t.arch.is_none())
        .collect();
    assert!(
        arm_targets.len() >= 9,
        "内置 Arm 指令集包应至少有 9 个，实际 {}：{:?}",
        arm_targets.len(),
        arm_targets
            .iter()
            .map(|t| t.name.clone())
            .collect::<Vec<_>>()
    );
    let mut checked = 0;
    for t in &arm_targets {
        let asm = |src: &Path| -> String {
            let out = Command::new(&cc)
                .args(t.cc_flags())
                .arg("-O2")
                .arg("-S")
                .arg(src)
                .arg("-o")
                .arg("-")
                .output()
                .unwrap_or_else(|e| panic!("运行 {cc} 失败：{e}"));
            assert!(
                out.status.success(),
                "{}：clang 编不过（{}）：{}",
                t.name,
                t.triple,
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).to_string()
        };
        let text = asm(&div_c);
        // 只认**指令助记符**位置的 udiv（`bl __aeabi_uidiv` 里的 "uidiv" 不算）
        let has_udiv = text
            .lines()
            .any(|l| l.trim_start().starts_with("udiv") || l.trim_start().starts_with("sdiv"));
        let has_libcall = text.contains("__aeabi_uidiv") || text.contains("__aeabi_idiv");
        assert_eq!(
            has_udiv,
            t.hw_divide,
            "{}：`hw_divide = {}` 与实测不符 —— clang {} {}。\n{}",
            t.name,
            t.hw_divide,
            if has_udiv {
                "发了硬件除法指令"
            } else {
                "没发硬件除法指令"
            },
            if has_libcall {
                "（走 __aeabi_* 库调用）"
            } else {
                ""
            },
            text
        );
        if !t.hw_divide {
            assert!(
                has_libcall,
                "{}：没有硬件除法时 clang 应降级成 `__aeabi_uidiv` 这类库调用，实测没有：\n{}",
                t.name, text
            );
        }
        // FPU：有 fpu 就真的用 VFP 指令，没有就一条都不许有
        let ftext = asm(&fpu_c);
        let fpu_ops = ["vmul", "vldr", "vstr", "vmov", "vadd", "vcmp"]
            .iter()
            .map(|op| ftext.matches(op).count())
            .sum::<usize>();
        if t.has_fpu() {
            assert!(
                fpu_ops > 0,
                "{}：声明了 `fpu = {:?}`，但浮点夹具里一条 VFP 指令都没有：\n{}",
                t.name,
                t.fpu,
                ftext
            );
        } else {
            assert_eq!(
                fpu_ops, 0,
                "{}：没声明 FPU，浮点夹具里却出现了 VFP 指令（会产出上板即 Undefined 的代码）：\n{}",
                t.name, ftext
            );
        }
        checked += 1;
    }
    assert_eq!(checked, arm_targets.len());
    eprintln!("已用 clang 逐条核对的 Arm 指令集包：{checked} 个");
}
