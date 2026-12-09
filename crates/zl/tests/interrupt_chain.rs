//! **中断链**：登记 → 中断控制器使能 → 分发 → 语言层 ISR（docs/15 S20 / S28 的邻居）。
//!
//! 这一组断言要挡住的失败模式是"中断永远不来、而编译链接门禁全绿"：
//!
//! 1. **中断号两处不一致**：cgen 以前发的是"程序里第几个 `interrupt`"（声明序），
//!    而向量表用的是**芯片包的中断号**（`interrupts.h`）。只有"第一个声明的恰好是
//!    EXTI0"时才歪打正着，别的全部"登记了但永远不会被调用"。
//! 2. **中断控制器那一侧没人使能**：Arm 需要 `NVIC_ISERn`、WCH 需要 `PFIC->IENR`。
//!    以前**两处都没有** —— 向量表里有槽位、处理函数也登记了，中断就是不来。
//! 3. **Arm 的向量表只声明了两个名字**（EXTI0/TIM2），而且分发的序号写死成 0/1。
//!    别的 `interrupt X` 在真机档**根本没有槽位**。现在所有外设槽位共用同一个入口
//!    （读 `ICSR.VECTACTIVE` 再分发），槽位数按芯片报的 `ZL_IRQ_MAX` 开。
//! 4. **CH32V003 走厂商路径**：厂商 `startup_ch32v00x.S` 用"内存向量表 + 硬件压栈"
//!    （`mstatus = 0x1880`、`csrw 0x804, 3`、`mtvec = 表|3`），而本仓库原先走
//!    "通用 trap 入口"（`mtvec` = 入口地址）。现在这颗核走厂商序列、表由芯片包提供。
//!
//! **真跑的那一半**（Arm，用仓库自带的 Thumb 解释器 `zl_arm::sim`）：
//! 直接调用固件里的 `zl_rt_register_irq(37, &zl_irq_USART1)`（37 = STM32F103 的 USART1），
//! 断言 ①**NVIC_ISER1 的第 5 位真的被置起**（中断控制器使能链），
//! ②再調 `zl_irq_dispatch(37)`，断言**语言层 ISR 真的跑了**（状态里的计数 +1）。
//! 这两步都是机器码在跑，不是"看生成的 C 里有没有某个符号"。
//!
//! **未验证**：硅上行为（没有开发板）。CH32V003 那一半是结构断言（表内容/号/符号）。
//! 厂商"模式 3"的硬件语义取自厂商向量表的形状，不是手册章节（手册仍未到手）。

use std::path::PathBuf;
use std::process::Command;

use zl_arm::sim::Machine;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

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

fn fixture(dir: &PathBuf, board: &str, board_rel: &str, isr: &str, uart_pin: &str) -> PathBuf {
    std::fs::create_dir_all(dir).expect("建目录");
    let root = workspace_root();
    let manifest = format!(
        "[package]\nname        = \"zhul-test/intr-{isr}\"\nversion     = \"0.1.0\"\n\
         kind        = \"app\"\ndescription = \"中断链夹具\"\n\
         license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
         [dependencies]\n\"{board}\" = {{ path = \"{board_path}\" }}\n\
         \"{chip}\" = {{ path = \"{chip_path}\" }}\n",
        board_path = root.join(board_rel).display(),
        chip = chip_of(board),
        chip_path = root.join(chip_rel_of(board)).display(),
    );
    std::fs::write(dir.join("zl.toml"), manifest).expect("写清单");
    std::fs::write(
        dir.join("main.zl"),
        format!(
            "import \"{board}\" as board\n\n\
             periph led: Gpio.Output on board.led1\n\
             periph console: Uart(baud = 115_200) on {uart_pin}\n\n\
             state S = {{\n  hits: u32 = 0\n  ticks: u32 = 0\n}}\n\n\
             interrupt {isr} priority 2 {{\n  state.hits = state.hits +% 1u32\n}}\n\n\
             every 100ms {{\n  state.ticks = state.ticks +% 1u32\n  led.set(true)\n  led.set(false)\n}}\n"
        ),
    )
    .expect("写源码");
    dir.join("main.zl")
}

fn chip_of(board: &str) -> &'static str {
    if board.starts_with("wch/") {
        "wch/ch32v003"
    } else if board.starts_with("espressif/") {
        "espressif/esp32c3"
    } else {
        "st/stm32f103c8t6"
    }
}

fn chip_rel_of(board: &str) -> &'static str {
    if board.starts_with("wch/") {
        "packages/chip/wch/ch32v003"
    } else if board.starts_with("espressif/") {
        "packages/chip/espressif/esp32c3"
    } else {
        "packages/chip/st/stm32f103c8t6"
    }
}

fn run_zl(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args(args)
        .current_dir(workspace_root())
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

/// ELF 的 `PT_LOAD` 段（按装载地址）。
fn pt_loads(elf: &[u8]) -> Vec<(u32, Vec<u8>)> {
    let u16_at = |o: usize| u16::from_le_bytes([elf[o], elf[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([elf[o], elf[o + 1], elf[o + 2], elf[o + 3]]);
    let phoff = u32_at(28) as usize;
    let phentsize = u16_at(42) as usize;
    let phnum = u16_at(44) as usize;
    let mut out = Vec::new();
    for i in 0..phnum {
        let o = phoff + i * phentsize;
        if u32_at(o) != 1 {
            continue;
        }
        let off = u32_at(o + 4) as usize;
        let paddr = u32_at(o + 12);
        let filesz = u32_at(o + 16) as usize;
        if filesz > 0 {
            out.push((paddr, elf[off..off + filesz].to_vec()));
        }
    }
    out
}

/// **真跑**（Arm）：登记 → NVIC 使能 → 分发 → 语言层 ISR。
#[test]
fn arm_register_irq_enables_nvic_and_dispatch_reaches_the_language_isr() {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/intr-arm");
    let src = fixture(
        &dir,
        "zhul/bluepill",
        "packages/board/zhul/bluepill",
        "USART1",
        "board.usart1",
    );
    let (ok, log) = run_zl(&[
        "build",
        "--rebuild",
        "--target",
        "thumbv7m-none-eabi",
        "--emit-c",
        dir.join("main.c").to_str().expect("路径"),
        src.to_str().expect("路径"),
    ]);
    assert!(ok, "Arm 中断夹具应能构建：{log}");
    let c = std::fs::read_to_string(dir.join("main.c")).expect("读 main.c");
    // ① **中断号来自芯片包**：STM32F103 的 USART1 = 37（interrupts.h），不是声明序 0
    assert!(
        c.contains("ZL_IRQ_USART1 = 37,"),
        "真机档的 `ZL_IRQ_USART1` 必须是芯片号 37（写入 interrupts.h 的那个）：\n{c}"
    );
    assert!(
        c.contains("zl_rt_register_irq(ZL_IRQ_USART1, zl_irq_USART1);"),
        "应把 ISR 按芯片号登记：\n{c}"
    );

    // ② 真跑：装进解释器，调 `zl_rt_register_irq` 与 `zl_irq_dispatch`
    let elf_path = root.join("target/zl-build/thumbv7m-debug-intr-arm-main/app.elf");
    let elf =
        std::fs::read(&elf_path).unwrap_or_else(|e| panic!("读 {} 失败：{e}", elf_path.display()));
    let obj = zl_link::parse_elf(&elf).expect("解析 ELF");
    let sym = |name: &str| -> u32 {
        *obj.symbols
            .get(name)
            .unwrap_or_else(|| panic!("产物里缺少符号 {name}"))
    };
    let isr = sym("zl_irq_USART1");

    let segs = pt_loads(&elf);
    let refs: Vec<(u32, &[u8])> = segs.iter().map(|(a, b)| (*a, b.as_slice())).collect();
    let mut m = Machine::new(&refs);
    // NVIC_ISER1（IRQ 32..63）：先确认它是干净的
    assert_eq!(m.read_word_public(0xE000_E104), 0, "NVIC_ISER1 初始应为 0");

    // `zl_rt_register_irq(37, &zl_irq_USART1)`
    m.setup(sym("zl_rt_register_irq"), &[37, isr], 0xFFFF_FFF0);
    let r = m.run(sym("zl_rt_register_irq"), &[37, isr], 0xFFFF_FFF0);
    assert!(r.is_ok(), "调用 zl_rt_register_irq 应正常返回：{r:?}");
    assert_eq!(
        m.read_word_public(0xE000_E104),
        1u32 << 5,
        "登记 IRQ 37 之后 NVIC_ISER1 的第 5 位必须被置起（PM0214 §4.4.5）——\
         缺了这一步，中断永远不来"
    );

    // 语言层 ISR 的效果：`state.hits` 先读一次，调用 `zl_irq_dispatch(37)` 再读一次
    let hits_before = read_state_hits(&m, &obj, &elf);
    m.setup(sym("zl_irq_dispatch"), &[37], 0xFFFF_FFF0);
    let r = m.run(sym("zl_irq_dispatch"), &[37], 0xFFFF_FFF0);
    assert!(r.is_ok(), "调用 zl_irq_dispatch 应正常返回：{r:?}");
    let hits_after = read_state_hits(&m, &obj, &elf);
    assert_eq!(
        hits_after,
        hits_before + 1,
        "分发 IRQ 37 应该真的调用到语言层的 `interrupt USART1` 体（state.hits +1）——\
         before={hits_before} after={hits_after}"
    );

    // ③ 向量表：**所有**外设槽位都指向通用入口（不是"只有 EXTI0/TIM2 两个名字"）
    let bin = std::fs::read(root.join("target/zl-build/thumbv7m-debug-intr-arm-main/app.bin"))
        .expect("读 app.bin");
    let word =
        |i: usize| u32::from_le_bytes([bin[i * 4], bin[i * 4 + 1], bin[i * 4 + 2], bin[i * 4 + 3]]);
    let generic = sym("zl_irq_dispatch_generic") & !1;
    let irq_max = interrupts_max(&root.join("packages/chip/st/stm32f103c8t6/interrupts.h"));
    assert!(irq_max >= 37, "STM32F103 应报到至少 IRQ37");
    for irq in [6usize, 28, 37, irq_max as usize] {
        assert_eq!(
            word(16 + irq) & !1,
            generic,
            "外设中断槽位 {irq} 应指向通用入口（以前只有 EXTI0/TIM2 两个槽位，\
             别的 `interrupt X` 永远不会被调用）"
        );
    }
    assert_eq!(word(1) & !1, sym("Reset_Handler") & !1, "复位向量");
    assert_eq!(word(15) & !1, sym("SysTick_Handler") & !1, "SysTick");
}

/// 从 RAM 里读语言层状态 `state.hits`（cgen 的状态结构体）。
fn read_state_hits(m: &Machine, obj: &zl_link::ObjectFile, elf: &[u8]) -> u32 {
    // `zl_state` 是生成代码里的静态结构体；字段顺序按源码声明（hits 在前）
    let addr = *obj
        .symbols
        .get("zl_state")
        .unwrap_or_else(|| panic!("产物里缺少状态结构体符号 zl_state"));
    let _ = elf;
    m.read_word_public(addr)
}

fn interrupts_max(path: &std::path::Path) -> u32 {
    let text = std::fs::read_to_string(path).expect("读 interrupts.h");
    text.lines()
        .find_map(|l| l.strip_prefix("#define ZL_IRQ_MAX "))
        .and_then(|v| v.trim().parse().ok())
        .expect("interrupts.h 应有 ZL_IRQ_MAX")
}

/// CH32V003：走**厂商机制**（内存向量表 + 硬件压栈），表由芯片包提供。
#[test]
fn ch32v003_uses_the_vendor_vector_table_path() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/intr-v003");
    let src = fixture(
        &dir,
        "wch/ch32v003f4p6_evt",
        "packages/board/wch/ch32v003f4p6_evt",
        "USART1",
        "board.usart1",
    );
    let (ok, log) = run_zl(&[
        "build",
        "--rebuild",
        "--release",
        "--target",
        "zhul/rv32ec",
        "--cc",
        &cc,
        "--emit-c",
        dir.join("main.c").to_str().expect("路径"),
        src.to_str().expect("路径"),
    ]);
    assert!(ok, "CH32V003 中断夹具应能构建：{log}");
    let c = std::fs::read_to_string(dir.join("main.c")).expect("读 main.c");
    // 厂商 IRQn 表里 USART1 = 32、SysTick = 12（`ch32v00x.h`）；芯片包的 SVD 生成物必须一致
    assert!(
        c.contains("ZL_IRQ_USART1 = 32,"),
        "CH32V003 的 `ZL_IRQ_USART1` 必须是厂商号 32：\n{c}"
    );

    let elf_path = root.join("target/zl-build/rv32ec-release-intr-v003-main/app.elf");
    let elf =
        std::fs::read(&elf_path).unwrap_or_else(|e| panic!("读 {} 失败：{e}", elf_path.display()));
    let obj = zl_link::parse_elf(&elf).expect("解析 ELF");
    for want in [
        "zl_chip_vector_table",
        "zl_v003_vector_entry",
        "zl_chip_trap_handler",
        "zl_chip_irq_route_enable",
    ] {
        assert!(
            obj.symbols.contains_key(want),
            "产物里应有 `{want}`（厂商路径的向量表/入口 + PFIC 使能链）：{:?}",
            obj.symbols
                .keys()
                .filter(|k| k.contains("vector") || k.contains("irq"))
                .collect::<Vec<_>>()
        );
    }
    assert!(
        obj.undefined.is_empty(),
        "不该有未定义符号：{:?}",
        obj.undefined
    );

    // 向量表内容：**每个槽位都指向同一个入口**，表长 = ZL_IRQ_MAX + 1 = 39
    let sec = obj
        .sections
        .iter()
        .find(|s| s.name == ".zl_vector")
        .expect("应有 .zl_vector 段（厂商路径的内存向量表）");
    let irq_max = interrupts_max(&root.join("packages/chip/wch/ch32v003/interrupts.h"));
    assert_eq!(
        sec.size,
        (irq_max + 1) * 4,
        "向量表应是 (ZL_IRQ_MAX+1) 个 32 位入口（厂商表也是 39 个槽位）"
    );
    let base = sec.addr;
    let entry = obj.symbols["zl_v003_vector_entry"] & !1;
    for i in 0..(irq_max + 1) {
        let at = base + i * 4;
        let seg = pt_loads(&elf)
            .into_iter()
            .find(|(a, b)| at >= *a && at + 4 <= *a + b.len() as u32)
            .unwrap_or_else(|| panic!("槽位 {i} 的表项不在任何可装载段里"));
        let off = (at - seg.0) as usize;
        let v = u32::from_le_bytes([seg.1[off], seg.1[off + 1], seg.1[off + 2], seg.1[off + 3]]);
        assert_eq!(
            v & !1,
            entry,
            "向量表槽位 {i} 应指向 `zl_v003_vector_entry`（这样任何中断号都不会落进空槽位）"
        );
    }
}
