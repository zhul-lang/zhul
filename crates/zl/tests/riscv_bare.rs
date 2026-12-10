//! **RISC-V 真机档的五种产物**（S18 的收口断言）。
//!
//! 为什么单独一条：Arm 的产物契约（`artifact_contract.rs`）**整条建立在"内存里有向量表"**
//! 这个 Arm 约定上（`.isr_vector` 首字 = 栈顶、次字 = 复位入口）。RISC-V 没有那张表
//! （`mtvec` 是 CSR，栈由启动代码自己设），所以非 Arm 的启动契约必须**另立**断言 ——
//! 否则"RISC-V 也通过了 Arm 的契约"只可能意味着把 Arm 的启动文件编进去了。
//!
//! 工具链：clang 的 RISC-V 后端（`/opt/homebrew/opt/llvm/bin/clang`，keg-only）。
//! 本机没有带该后端的 clang 时**跳过**（与 `targets.rs` 里那条缺后端诊断测试同一策略）——
//! 跳过会打印原因，不会伪装成通过。
//!
//! **硅上未验证**：这里验证的是"能产出形状正确的产物 + 挂钩都真的编进去了"，
//! 不是"上板能跑"（那要硬件，属于zhul-hardware/zhul-simulation那一边）。

use std::path::PathBuf;
use std::process::Command;

mod common;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

/// 找一个**带 riscv32 后端**的 clang；找不到返回 None（跳过而不是假装通过）。
fn riscv_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang",
        "clang",
        "cc",
        "/usr/bin/clang",
    ] {
        let ok = Command::new(cand)
            .arg("--print-targets")
            .output()
            .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("riscv32"))
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

/// ESP32-C3 的内存事实（与芯片包 `chip.toml` 同源；这里显式写一遍是为了让
/// "产物落在哪个地址"这条断言不依赖被测对象自己）。
const C3_FLASH_ORIGIN: u32 = 0x4200_0000;
const C3_FLASH_LEN: u32 = 0x0080_0000;

fn build_riscv(clang: &str) -> (PathBuf, String) {
    // **X1**：这个文件自己的构建目录（以前与 `esp_image` / `riscv_uart` / `board_bind`
    // 共用工作区根的 `target/zl-build/rv32imc-release-blink-c3-main`）。
    let e2e = common::e2e_dir("riscv-bare-blink-c3");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "zhul/rv32imc",
            "--cc",
            clang,
            "examples/blink-c3/main.zl",
        ])
        .current_dir(&e2e)
        .output()
        .expect("运行 zl build");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        out.status.success(),
        "RISC-V 真机档应能构建（clang = {clang}）：\n{stdout}\n{stderr}"
    );
    (
        e2e.join("target/zl-build/rv32imc-release-blink-c3-main"),
        stdout,
    )
}

/// 共享的构建结果：**两个测试用同一份产物**（同一个 `--rebuild` 的 slug）。
///
/// 为什么必须缓存：`cargo test` 在同一个测试二进制里**并发跑测试**，而 `--rebuild`
/// 会先删产物目录再建 —— 两个测试同时构建同一个 slug 时，一个正在读、
/// 另一个把目录删了，症状是"文件不存在"这种与断言无关的偶发红（实测）。
/// `OnceLock::get_or_init` 让构建只发生一次，其余线程等它。
static BUILT: std::sync::OnceLock<(PathBuf, String)> = std::sync::OnceLock::new();

fn build_riscv_cached(clang: &str) -> &'static (PathBuf, String) {
    BUILT.get_or_init(|| build_riscv(clang))
}

/// ESP32-C3 的 IRAM 窗口（= DRAM 窗口 `0x3FC80000..0x3FCE0000` 的 `+0x70_0000`
/// 别名；与芯片包 `ram_origin`/`ram_len` 同源，见 `zl/src/main.rs` 的入口校验）。
const C3_IRAM: (u32, u32) = (0x4038_0000, 0x403E_0000);

/// 构建形态：**vendor 了 esp-idf 的芯片包会把启动契约换人**。
///
/// * **裸机形态**（`Bare`）：本仓库的 `startup_riscv.c` —— 入口是 Flash 起始
///   （`0x42000000`）的 `Reset_Handler`。
/// * **IDF 形态**（`Idf`）：esp-idf 的链接脚本 `ENTRY(call_start_cpu0)` —— 那个函数带
///   `IRAM_ATTR`，落在 IRAM；启动/中断入口是 IDF 的 `call_start_cpu0` /
///   `_vector_table` / `_interrupt_handler`，`Reset_Handler` 这条链上没有调用方。
///
/// 判据取**产物符号表**（`call_start_cpu0` 只在 IDF 形态出现），不靠环境变量猜。
fn is_idf_form(o: &zl_link::ObjectFile) -> bool {
    o.symbols.contains_key("call_start_cpu0")
}

/// 一条命令产出**五种产物**，且 ELF 真的是 RISC-V（不是把 Arm 的启动文件编了进去）。
#[test]
fn riscv_bare_build_produces_all_five_artifacts() {
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang（装 LLVM 官方版，或用 --cc 指定）");
        return;
    };
    let (dir, stdout) = build_riscv_cached(&clang);
    let dir = dir.clone();
    let stdout = stdout.clone();

    // ① 五种产物都在，且都不是空文件
    for name in ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"] {
        let p = dir.join(name);
        let len = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        assert!(len > 0, "缺少产物 {name}（或为空）：{}", p.display());
    }

    // ② 报告的**目标行**必须报实际指令集（不是写死的 thumbv7m）
    assert!(
        stdout.contains("riscv32-unknown-none-elf") && stdout.contains("zhul/rv32imc"),
        "构建报告应报实际目标：\n{stdout}"
    );

    // ③ ELF 必须是 RISC-V（e_machine = 243）；入口要**与构建形态匹配**：
    //    裸机形态 ⇒ Flash 起始处的 `Reset_Handler`；IDF 形态（vendor 了 esp-idf）⇒
    //    IRAM 里的 `call_start_cpu0`（`IRAM_ATTR`）。**两种形态都断言"入口落在正确的
    //    窗口"** —— 不因为换了启动链就把这条断言删掉。
    let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    assert_eq!(&elf[0..4], b"\x7fELF", "app.elf 不是 ELF");
    let machine = u16::from_le_bytes([elf[18], elf[19]]);
    assert_eq!(machine, 243, "e_machine 应为 RISC-V(243)，实际 {machine}");
    let o = zl_link::parse_elf(&elf).expect("解析 ELF");
    let idf = is_idf_form(&o);
    let entry = zl_link::entry_point(&elf).expect("应有入口点");
    if idf {
        assert!(
            (C3_IRAM.0..C3_IRAM.1).contains(&entry),
            "IDF 形态的入口应在 IRAM（0x{:08X}..0x{:08X}），实际 0x{entry:08X}",
            C3_IRAM.0,
            C3_IRAM.1
        );
        assert_eq!(
            o.symbols.get("call_start_cpu0"),
            Some(&entry),
            "IDF 形态的入口必须就是 `call_start_cpu0`（IDF 链接脚本的 ENTRY）"
        );
    } else {
        assert_eq!(
            entry, C3_FLASH_ORIGIN,
            "裸机形态的入口应是 Flash 起始处的 Reset_Handler"
        );
    }

    // ④ 启动/挂钩符号必须都在：这正是"运行时/启动/链接脚本移植到位"的证据。
    //    **按构建形态取符号表**：IDF 形态没有 `Reset_Handler`/`zl_trap_entry`，
    //    取而代之的是 IDF 的启动/中断入口；两边都必须**非空且能区分**。
    let want: &[&str] = if idf {
        &[
            "call_start_cpu0",
            "_vector_table",
            "_interrupt_handler",
            "app_main",
            "zl_main",
            "zl_chip_tick_init",
        ]
    } else {
        &[
            "Reset_Handler",
            "zl_start_c",
            "zl_trap_entry",
            "zl_chip_trap_handler",
            "zl_chip_tick_init",
            "zl_tick_isr",
            "zl_main",
        ]
    };
    for want in want {
        assert!(
            o.symbols.contains_key(*want),
            "RISC-V 产物里缺少 `{want}`（启动文件/芯片包挂钩没进去，形态：{}）：现有 {} 个符号",
            if idf { "IDF" } else { "裸机" },
            o.symbols.len()
        );
    }
    // Arm 的内存向量表**不许**出现在 RISC-V 产物里（出现了就说明选错了启动文件/链接脚本）
    assert!(
        !o.sections.iter().any(|s| s.name == ".isr_vector"),
        "RISC-V 产物不该有 .isr_vector 节：{:?}",
        o.sections
            .iter()
            .map(|s| s.name.clone())
            .collect::<Vec<_>>()
    );
    // 没有未定义符号（`-nostdlib` 下把 `__udivdi3`/`memset` 之类留到最后是很常见的坑）
    assert!(
        o.undefined.is_empty(),
        "RISC-V 产物还有未定义符号：{:?}",
        o.undefined
    );

    // ⑤ HEX 与 BIN 逐字节一致，且起始地址 = 芯片 Flash 起始（只断言"文件存在"没有意义）
    let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
    assert!(
        (bin.len() as u32) < C3_FLASH_LEN,
        "镜像 {} B 超出 Flash 窗口 {} B",
        bin.len(),
        C3_FLASH_LEN
    );
    let hex_text = std::fs::read_to_string(dir.join("app.hex")).expect("读 app.hex");
    let (base, back) = zl_link::artifacts::hex_to_bin(&hex_text).expect("app.hex 应能解析");
    assert_eq!(base, C3_FLASH_ORIGIN, "HEX 的起始地址应是 IROM 窗口起始");
    assert_eq!(back, bin, "HEX 读回来应与 BIN 逐字节相同");

    // ⑥ 符号表可用于回显函数名（zhul-simulation的装载契约要它）——按形态取入口符号
    let sym = std::fs::read_to_string(dir.join("app.sym")).expect("读 app.sym");
    let sym_want: &[&str] = if idf {
        &["call_start_cpu0", "app_main"]
    } else {
        &["Reset_Handler", "zl_chip_trap_handler"]
    };
    for want in sym_want {
        assert!(sym.contains(want), "app.sym 应含 {want}：{sym}");
    }

    // ⑦ **板级包的引脚链路真的接上了**：示例走 `espressif/esp32c3_devkitm_1`，
    //    绑的是板载 RGB LED（GPIO8）的数据线 ⇒ 生成的引脚描述符是 (端口 A, 位 8)，
    //    且芯片包的 GPIO 驱动被链接进来（不再是"声明了引脚但没人实现"）。
    let main_c = std::fs::read_to_string(dir.join("main.c")).expect("读生成的 main.c");
    let pins_line = main_c
        .lines()
        .find(|l| l.trim_start().starts_with("{ ") && l.contains("/* rgb"))
        .unwrap_or_else(|| panic!("生成的 main.c 里应有引脚描述符（rgb）：{main_c}"));
    assert!(
        pins_line.contains("{ 0u, 8u,"),
        "板载 RGB LED 的数据线应是端口 A(0)、位 8（GPIO8）：{pins_line}"
    );
    for want in ["zl_gpio_init_pin", "zl_gpio_write_pin", "zl_chip_tick_init"] {
        assert!(
            o.symbols.contains_key(want),
            "ESP32-C3 产物里缺少 `{want}`（板级引脚链路/芯片挂钩没接上）：现有 {} 个符号",
            o.symbols.len()
        );
    }
}

/// 非 Arm 目标**必须**用芯片包的启动文件与链接脚本：换回 Arm 的那份就编不过或链接不过。
///
/// 这条钉的是"按目标选择"本身：`runtime_files_for(RiscV)` 里要有 `startup_riscv.c`
/// 而不是 `startup_stm32f103.c`，链接脚本里不许有 `.isr_vector`。
#[test]
fn riscv_build_uses_the_riscv_startup_and_linker_script() {
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let (dir, _) = build_riscv_cached(&clang);
    let dir = dir.clone();
    // 产物目录里的启动文件就是 RISC-V 那份（按架构选出来的）
    assert!(
        dir.join("startup_riscv.c").is_file(),
        "产物目录里应有 startup_riscv.c"
    );
    assert!(
        !dir.join("startup_stm32f103.c").is_file(),
        "产物目录里不该有 Arm 的启动文件"
    );
    // 形态按产物符号表判：IDF 形态下 `startup_riscv.c` 只是**落盘**了、并不参与编译
    // （入口是 IDF 的 `call_start_cpu0`），所以链接脚本与 `.o` 的形状要分开断言。
    let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    let o = zl_link::parse_elf(&elf).expect("解析 ELF");
    let idf = is_idf_form(&o);
    let ld = std::fs::read_to_string(dir.join("linker.ld")).expect("读生成的链接脚本");
    assert!(
        !ld.contains(".isr_vector"),
        "RISC-V 的链接脚本不该生成 .isr_vector：\n{ld}"
    );
    if idf {
        assert!(
            ld.contains("ENTRY(call_start_cpu0)"),
            "IDF 形态的链接脚本应以 IDF 的 `call_start_cpu0` 为入口：\n{ld}"
        );
        assert!(
            ld.contains(".iram0.text") && ld.contains(".flash.text"),
            "IDF 形态的链接脚本应按 IDF 的段名放置 IRAM/IROM（`.iram0.text` / `.flash.text`）：\n{ld}"
        );
        // IROM 段从 `0x42000020` 起（芯片包 `flash_origin` + ESP 镜像段头 0x20）
        assert!(
            ld.contains("0x42000020"),
            "IDF 链接脚本的 IROM 起始应来自芯片包（0x42000020）：\n{ld}"
        );
        assert!(
            !dir.join("startup_riscv.c.o").is_file(),
            "IDF 形态不该把裸机 `startup_riscv.c` 编进产物（入口已换成 IDF 的 call_start_cpu0）"
        );
    } else {
        assert!(
            ld.contains(".text.init"),
            "裸机形态的链接脚本应把 .text.init（启动代码）放在 Flash 起始：\n{ld}"
        );
        assert!(
            ld.contains(&format!("ORIGIN = 0x{C3_FLASH_ORIGIN:08X}")),
            "裸机形态链接脚本的 Flash 起始应来自芯片包：\n{ld}"
        );
        assert!(
            dir.join("startup_riscv.c.o").is_file(),
            "裸机形态应把 startup_riscv.c 编进产物"
        );
    }
}

/// **每个 RISC-V 芯片包的挂钩实现都要真的编得过**（按它自己的 `-march`/`-mabi`）。
///
/// 为什么单独一条：芯片包的 `registers.c` 不在任何示例的构建里（示例只用得到其中一部分），
/// 所以"包能过 `zl pkg check`"完全不代表它的 C 能编 —— 实测正是一次这样的漏检让
/// ESP32-C3 的 `registers.h` 里带着 `PIN%s`（SVD 的 `<dim>` 没展开）当了很久的"生成成功"。
///
/// 顺带钉住**链接期**才会暴露的那类问题：`-nostdlib` 下不能留未定义符号
///（RV32EC 没有硬件除法，一处不经意的 `HCLK / hz` 就会拉 `__udivsi3`）。
#[test]
fn every_riscv_chip_package_hooks_compile() {
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let root = workspace_root();
    let runtime = root.join("crates/zl-rt/runtime");
    let out = std::env::temp_dir().join("zl-chip-package-check");
    std::fs::create_dir_all(&out).expect("建临时目录");

    // (包目录, -march, -mabi, 额外的 -D)
    let cases: &[(&str, &str, &str, &[&str])] = &[
        ("packages/chip/espressif/esp32c3", "rv32imc", "ilp32", &[]),
        ("packages/chip/wch/ch32v003", "rv32ec", "ilp32e", &[]),
        // 板级包声明了 [clock] 的那一支也要编得过（`-DZL_CLOCK_SYSCLK_HZ` 与 `_HSE_HZ`
        // 都由 `zl build` 注入；芯片包的 `zl_chip_clock_init` 用它们）
        (
            "packages/chip/wch/ch32v003",
            "rv32ec",
            "ilp32e",
            &[
                "-DZL_CLOCK_SYSCLK_HZ=24000000u",
                "-DZL_CLOCK_HSE_HZ=24000000u",
            ],
        ),
        // GD32VF103（rv32imac）：无 `[clock]` 与有 `[clock]` 两支都要编得过 ——
        // 后者的 `ZL_GD32_SYSTIMER_TICKS_PER_MS` 由宏算出来（8MHz/4/1000 = 2000）。
        (
            "packages/chip/gigadevice/gd32vf103cbt6",
            "rv32imac",
            "ilp32",
            &[],
        ),
        (
            "packages/chip/gigadevice/gd32vf103cbt6",
            "rv32imac",
            "ilp32",
            &[
                "-DZL_CLOCK_SYSCLK_HZ=8000000u",
                "-DZL_CLOCK_HSE_HZ=8000000u",
            ],
        ),
    ];
    for (pkg, march, mabi, defs) in cases {
        let dir = root.join(pkg);
        let obj = out.join(format!(
            "{}-{}{}.o",
            pkg.replace('/', "_"),
            march,
            if defs.is_empty() { "" } else { "-clock" }
        ));
        let mut cmd = Command::new(&clang);
        cmd.arg("--target=riscv32-unknown-none-elf")
            .arg(format!("-march={march}"))
            .arg(format!("-mabi={mabi}"))
            .args(*defs)
            .args(["-std=gnu11", "-ffreestanding", "-Wall", "-c"])
            .arg(dir.join("registers.c"))
            .arg("-I")
            .arg(&dir)
            .arg("-I")
            .arg(&runtime)
            .arg("-o")
            .arg(&obj);
        let p = cmd.output().expect("运行 clang");
        assert!(
            p.status.success(),
            "{pkg} 的 registers.c 编不过（-march={march} -mabi={mabi} {defs:?}）：\n{}",
            String::from_utf8_lossy(&p.stderr)
        );
        // 未定义符号只允许是运行时要提供的这几个（其余说明拉了 libgcc/libc）
        let elf = std::fs::read(&obj).expect("读目标文件");
        let o = zl_link::parse_elf(&elf).expect("解析目标文件");
        // 芯片包**允许**留的未定义符号（都由运行时的其他文件提供）：
        //   - `zl_panic` / `zl_tick_isr` / `zl_tick_ms`：`zl_rt_bare.c`；
        //   - `zl_irq_dispatch`：`zl_rt_bare.c` 的中断分发（芯片包的陷阱入口回调它）；
        //   - `__udivsi3` 等：`zl_rt_softdiv.c` 的软除法（UART 的 BRR 里有一次运行期除法，
        //     RV32EC 没有硬件除法）。
        const PROVIDED_BY_RUNTIME: &[&str] = &[
            "zl_panic",
            "zl_tick_isr",
            "zl_tick_ms",
            "zl_irq_dispatch",
            "zl_chip_irq_route_enable",
            "__udivsi3",
            "__umodsi3",
            "__divsi3",
            "__modsi3",
        ];
        let bad: Vec<&String> = o
            .undefined
            .iter()
            .filter(|s| !PROVIDED_BY_RUNTIME.contains(&s.as_str()))
            .collect();
        assert!(
            bad.is_empty(),
            "{pkg}（-march={march}）留了运行时之外的未定义符号（`-nostdlib` 下会链接失败）：{bad:?}"
        );

        // 启动文件也要按**同一个** `-march`/`-mabi` 编得过：它的 trap 入口是内联汇编，
        // 寄存器集合随指令集而变 —— RV32E 只有 16 个寄存器，`t3..t6` / `a6` / `a7` 不存在，
        // 照抄 RV32I 那份会报 `unrecognized instruction mnemonic`。
        //（这不是假想：CH32V003 的端到端构建第一次真跑起来时就是栽在这里。）
        let startup_obj = out.join(format!("startup_riscv-{march}.o"));
        let p = Command::new(&clang)
            .arg("--target=riscv32-unknown-none-elf")
            .arg(format!("-march={march}"))
            .arg(format!("-mabi={mabi}"))
            .args(["-std=gnu11", "-ffreestanding", "-Wall", "-c"])
            .arg(runtime.join("startup_riscv.c"))
            .arg("-o")
            .arg(&startup_obj)
            .output()
            .expect("运行 clang");
        assert!(
            p.status.success(),
            "startup_riscv.c 在 -march={march} -mabi={mabi} 下编不过：\n{}",
            String::from_utf8_lossy(&p.stderr)
        );
    }
}

/// **CH32V003 的板级包 → 芯片包 → 产物**走通；且 `.data` 初值真的在 `app.bin` 里。
///
/// 这条把三件事钉在一起（它们是 B 项的全部意义）：
///   ① **端到端构建出五种产物**：`examples/blink-v003` 走板级包
///      `wch/ch32v003f4p6_evt`（`[clock]` + `led1 on chip.pd0`），而 CH32V003 的节拍
///      **必须**有板级 `[clock]`（芯片包用 `ZL_CHIP_REQUIRES_BOARD_CLOCK` 声明）；
///   ② **`.data` 的初值在镜像里**：按 `_sidata` 换算偏移后逐字节核对 `app.bin`；
///   ③ **引脚链路真的接上了**：`zl_pins[]` 里的端口号必须等于芯片包 `registers.h`
///      里 `ZL_PORT_D` 的值（编译器按**字母序**编号，芯片包驱动按同一编号取寄存器 ——
///      以前生成器按枚举序号编号，端口不连续的芯片会写到别的端口上）。
///
/// 用 CH32V003（`zhul/rv32ec`）而不是 ESP32-C3：它是**第二个** RISC-V 目标
///（`-march=rv32ec -mabi=ilp32e`，16 个寄存器、没有 M 扩展），且它的节拍路径
///（板级 `[clock]` → 芯片包 `zl_chip_clock_init` → STK 重装值）是 B 项的核心。
#[test]
fn riscv_bin_carries_initialized_data_at_its_load_address() {
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    // **X1**：自己的构建目录（`examples/blink-v003` 的 debug 产物以前也落在共享目录）。
    let e2e = common::e2e_dir("riscv-bare-blink-v003");
    let root = workspace_root();
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--target",
            "zhul/rv32ec",
            "--cc",
            &clang,
            "examples/blink-v003/main.zl",
        ])
        .current_dir(&e2e)
        .output()
        .expect("运行 zl build");
    assert!(
        out.status.success(),
        "CH32V003 示例（走板级包）应能构建：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let dir = e2e.join("target/zl-build/rv32ec-debug-blink-v003-main");
    // ① 五种产物齐
    for name in ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"] {
        let p = dir.join(name);
        let len = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        assert!(len > 0, "缺少产物 {name}（或为空）：{}", p.display());
    }

    let elf_bytes = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    assert_eq!(
        u16::from_le_bytes([elf_bytes[18], elf_bytes[19]]),
        243,
        "产物应是 RISC-V（e_machine = 243）"
    );
    let o = zl_link::parse_elf(&elf_bytes).expect("解析 ELF");
    // 板级/芯片包的两条挂钩必须真的被链接进来（缺了会在这里红，而不是等上板）
    for want in [
        "zl_chip_tick_init",
        "zl_chip_clock_init",
        "zl_gpio_init_pin",
        "zl_gpio_write_pin",
        "zl_trap_entry",
    ] {
        assert!(
            o.symbols.contains_key(want),
            "CH32V003 产物里缺少 `{want}`（板级 [clock]/引脚链路或芯片挂钩没接上）：现有 {} 个符号",
            o.symbols.len()
        );
    }
    assert!(
        !o.sections.iter().any(|s| s.name == ".isr_vector"),
        "RISC-V 产物不该有 Arm 的内存向量表"
    );

    // ② `.data` 非空，且初值真的在 `app.bin` 的 `_sidata` 处
    let (vma, init) = zl_link::section_of(&elf_bytes, ".data").expect("夹具应有 .data 段");
    assert!(
        !init.is_empty() && init.iter().any(|b| *b != 0),
        ".data 必须非空且有非零初值（示例里的 `state.n = 1`），否则这条断言是空的：{init:?}"
    );
    assert!(
        vma >= 0x2000_0000,
        ".data 的运行地址应落在 RAM，实际 0x{vma:08X}"
    );
    let sidata = *o
        .symbols
        .get("_sidata")
        .expect("链接脚本应导出 _sidata（.data 的装载地址）");
    assert!(
        sidata < 0x2000_0000,
        "_sidata 应是 Flash 地址，实际 0x{sidata:08X}"
    );
    let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
    let off = (sidata - 0x0800_0000) as usize;
    assert!(
        off + init.len() <= bin.len(),
        "app.bin 只到 {} B，装不下 _sidata=0x{sidata:08X} 起的 {} B 初值",
        bin.len(),
        init.len()
    );
    assert_eq!(
        &bin[off..off + init.len()],
        init,
        "app.bin 在 _sidata（0x{sidata:08X}）处应与 ELF 的 .data 初值逐字节相同"
    );

    // ③ 引脚端口号：编译器与芯片包必须**同一套编号**（板级包绑的是 chip.pd0 ⇒ 端口 D）
    let main_c = std::fs::read_to_string(dir.join("main.c")).expect("读生成的 main.c");
    let pins_line = main_c
        .lines()
        .find(|l| l.trim_start().starts_with("{ ") && l.contains("/* led"))
        .unwrap_or_else(|| panic!("生成的 main.c 里应有引脚描述符：{main_c}"));
    let port: u32 = pins_line
        .trim()
        .trim_start_matches('{')
        .trim()
        .split('u')
        .next()
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or_else(|| panic!("解析引脚描述符失败：{pins_line}"));
    let regs = std::fs::read_to_string(root.join("packages/chip/wch/ch32v003/registers.h"))
        .expect("读芯片包 registers.h");
    let zl_port_d: u32 = regs
        .lines()
        .find_map(|l| l.strip_prefix("#define ZL_PORT_D "))
        .and_then(|v| v.split('u').next())
        .and_then(|n| n.trim().parse().ok())
        .expect("芯片包应定义 ZL_PORT_D");
    assert_eq!(
        port, zl_port_d,
        "编译器给 `chip.pd0` 的端口号（{port}）与芯片包 `ZL_PORT_D`（{zl_port_d}）不一致 —— \
         芯片包驱动会按自己的编号取寄存器，于是写到**别的端口**上（编得过、上板错）"
    );
    assert_eq!(port, 3, "端口 D 的字母序编号应是 3");

    // HEX 与 BIN 一致（产物契约）
    let hex_text = std::fs::read_to_string(dir.join("app.hex")).expect("读 app.hex");
    let (base, back) = zl_link::artifacts::hex_to_bin(&hex_text).expect("app.hex 应能解析");
    assert_eq!(base, 0x0800_0000, "HEX 的起始地址应是 Flash 起始");
    assert_eq!(back, bin, "HEX 读回来应与 BIN 逐字节相同");
}

/// 板级包声明了 `[clock]`，但芯片包没有 `zl_chip_clock_init` ⇒ **构建期点名**（不是链接期的
/// `undefined symbol`，也不是"看起来配了时钟"）。
///
/// ESP32-C3 就是这一档：它的 CPU 时钟树序列没有来源（要 TRM 的 SYSTEM/RTC_CNTL 章节），
/// 所以 `packages/board/espressif/esp32c3_devkitm_1` **故意不声明 `[clock]`**。
/// 这条用一个临时板级包**故意声明**它，钉住错误信息与错误码。
#[test]
fn a_board_clock_without_the_chip_hook_is_a_named_build_error() {
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let root = workspace_root();
    let base = root.join("target/zl-e2e/clock-without-hook");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("board/src")).expect("建临时板级包");
    std::fs::create_dir_all(base.join("app")).expect("建临时应用");
    let chip = root.join("packages/chip/espressif/esp32c3");
    std::fs::write(
        base.join("board/zl.toml"),
        format!(
            "[package]\nname        = \"github-acme/fake-c3-board\"\nversion     = \"0.1.0\"\n\
             kind        = \"board\"\ndescription = \"故意声明 [clock] 的临时板级包\"\n\
             license     = \"MIT\"\nzl          = \">=0.3.0\"\n\n[clock]\nhse_hz = 40_000_000\n\
             sysclk_hz = 40_000_000\n\n[dependencies]\n\"espressif/esp32c3\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写临时板级包清单");
    std::fs::write(
        base.join("board/src/lib.zl"),
        "import \"espressif/esp32c3\" as chip\n\npub periph led1: Gpio.Output on chip.gpio8\n",
    )
    .expect("写临时板级包源文件");
    std::fs::write(
        base.join("app/zl.toml"),
        "[package]\nname        = \"github-acme/clock-without-hook\"\nversion     = \"0.1.0\"\n\
         kind        = \"app\"\ndescription = \"d\"\nlicense     = \"MIT\"\nzl          = \">=0.3.0\"\n\n\
         [dependencies]\n\"github-acme/fake-c3-board\" = { path = \"../board\" }\n",
    )
    .expect("写临时应用清单");
    std::fs::write(
        base.join("app/main.zl"),
        "import \"github-acme/fake-c3-board\" as board\n\nstate S = {\n  n: u32 = 1\n}\n\nevery 100ms {\n  state.n = state.n +% 1u32\n}\n",
    )
    .expect("写临时应用源文件");

    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--target",
            "zhul/rv32imc",
            "--cc",
            &clang,
            "main.zl",
        ])
        .current_dir(base.join("app"))
        .output()
        .expect("运行 zl build");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !out.status.success(),
        "声明了 [clock] 但没有芯片挂钩时应构建失败：{text}"
    );
    assert!(
        text.contains("E8001") && text.contains("zl_chip_clock_init"),
        "应点名缺的挂钩与芯片包：{text}"
    );
    assert!(
        !text.contains("undefined symbol"),
        "这必须是**构建期**点名，而不是把问题推到链接期的 undefined symbol：{text}"
    );
}

/// 芯片包声明"节拍要靠板级 `[clock]`"，而工程里没有任何 `[clock]` ⇒ **构建期点名 E9104**。
///
/// CH32V003 就是这样：STK 的计数时钟是 HCLK，重装值只能由板级频率算出来。
/// 以前没有这条检查 —— 它会一路编过去，然后在运行期 panic（"看起来能编、上板才知道"）。
#[test]
fn a_missing_board_clock_is_a_named_build_error() {
    let Some(clang) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let root = workspace_root();
    let proj = root.join("target/zl-e2e/missing-board-clock");
    std::fs::create_dir_all(&proj).expect("建临时工程");
    let chip = root.join("packages/chip/wch/ch32v003");
    std::fs::write(
        proj.join("zl.toml"),
        format!(
            "[package]\nname        = \"github-acme/missing-clock\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"d\"\nlicense     = \"MIT\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"wch/ch32v003\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写清单");
    std::fs::write(
        proj.join("main.zl"),
        "import \"wch/ch32v003\" as chip\n\nstate S = {\n  n: u32 = 1\n}\n\nevery 100ms {\n  state.n = state.n +% 1u32\n}\n",
    )
    .expect("写源文件");

    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--target",
            "zhul/rv32ec",
            "--cc",
            &clang,
            "main.zl",
        ])
        .current_dir(&proj)
        .output()
        .expect("运行 zl build");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !out.status.success(),
        "缺板级 [clock] 时应构建失败（而不是编出猜的重装值）：{text}"
    );
    assert!(
        text.contains("E9104") && text.contains("[clock]"),
        "应点名缺 `[clock]` 并给 E9104：{text}"
    );
}
