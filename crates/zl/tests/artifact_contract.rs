//! **产物契约**：真机档产物的形状（zhul-simulation装载器依赖它）。
//!
//! 这条契约不是zhul自己的洁癖 —— zhul-simulation（独立的仿真运行时）只吃**二进制镜像**，
//! 它装载时依赖三件事（见 `zhul-simulation/docs/01-定位与原则.md`§2.3、`16-与zhul的关系…`§3）：
//!
//! 1. 产物里有**可用作栈顶与入口的向量表**（向量表在 Flash 起始）；
//! 2. `app.bin` 是**纯镜像**，加载地址由链接脚本决定（本芯片是 `0x08000000`）；
//! 3. 可选产出**符号表**，供故障报文与 trace 回显函数名。
//!
//! 契约一旦漂移，症状出现在**另一边**（"装载失败/地址不对"），定位成本极高。
//! 所以这里把它钉成可执行断言 —— 这是zhul侧为"端到端能跑"必须兑现的部分；
//! 真正的端到端（镜像 + 电路 → 断言）由zhul-simulation负责，不在本仓库做。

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

/// **X1**：本测试自己的 e2e 构建目录（`target/zl-e2e/<tag>`，见 `tests/common/mod.rs`）。
///
/// 以前这里是 `current_dir(&root)` ＋ `examples/blink/main.zl`，产物落进**全仓库共享**的
/// `target/zl-build/<slug>`：两个测试（甚至两个并发的 `cargo test`）构建同一个 slug 时
/// 会互相 `rm -rf`/覆盖（`docs/22` §5 X1）。现在 cwd 是本测试自己的目录，产物落进它下面的
/// `target/zl-build/…`。目录里的 `examples` 是指向工作区 `<root>/examples` 的符号链接，
/// 所以 `examples/…` 这种相对路径照旧能写 —— 产物与改动前**逐字节相同**（同一份源码、
/// 同一套参数，只是 cwd 不同；见 `docs/22` §5 X1 的验收记录）。
fn e2e_dir(tag: &str) -> PathBuf {
    common::e2e_dir(tag)
}

/// 构建真机档 release 的 blink，返回产物目录。
fn build_bare() -> PathBuf {
    let dir = e2e_dir("artifact-contract-bare");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            "examples/blink/main.zl",
        ])
        .current_dir(&dir)
        .output()
        .expect("运行 zl build");
    assert!(
        out.status.success(),
        "真机档应能构建：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    dir.join("target/zl-build/thumbv7m-release-blink-main")
}

/// 契约①②：`app.bin` 是纯镜像，且**头两个字就是向量表的前两项**（初始栈顶、复位入口）。
///
/// zhul-simulation装载器取的就是这两个字：SP 用来建栈，入口用来起跑。
#[test]
fn app_bin_starts_with_the_vector_table() {
    let dir = build_bare();
    let bin = dir.join("app.bin");
    let elf = dir.join("app.elf");
    assert!(bin.is_file(), "应产出 app.bin：{}", bin.display());
    assert!(elf.is_file(), "应产出 app.elf：{}", elf.display());

    let bytes = std::fs::read(&bin).expect("读 app.bin");
    assert!(
        bytes.len() >= 8,
        "app.bin 太小，装不下向量表：{} B",
        bytes.len()
    );
    let sp = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let reset = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);

    // 栈顶：STM32F103C8T6 是 20 KiB RAM，栈从 RAM 末尾向下长
    assert_eq!(sp, 0x2000_5000, "向量表首字应是初始栈顶（RAM 末尾）");
    assert_eq!(sp % 8, 0, "按 AAPCS 栈顶应 8 字节对齐");

    // 复位入口：Thumb 位必须置起（奇数），且落在 Flash 内
    assert_eq!(reset & 1, 1, "复位入口必须是 Thumb 地址（bit0 = 1）");
    let reset_addr = reset & !1;
    assert!(
        (0x0800_0000..0x0800_0000 + 64 * 1024).contains(&reset_addr),
        "复位入口应落在 Flash 内，实际 {reset_addr:#010x}"
    );

    // ELF 的入口点应与 bin 里那个入口一致（两个格式指的是同一次启动）
    let elf_bytes = std::fs::read(&elf).expect("读 app.elf");
    let entry = zl_link::entry_point(&elf_bytes).expect("ELF 应有入口点");
    assert_eq!(
        entry & !1,
        reset_addr,
        "ELF 入口与 app.bin 的向量表入口应一致（{entry:#010x} vs {reset:#010x}）"
    );
}

/// 契约③：符号表可用 —— 故障报文与 trace 要能回显函数名。
#[test]
fn elf_carries_a_usable_symbol_table() {
    let dir = build_bare();
    let elf = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    let o = zl_link::parse_elf(&elf).expect("应能解析 ELF");

    // 向量表所在节必须存在（zhul-simulation按"Flash 起始是向量表"装载）
    assert!(
        o.sections
            .iter()
            .any(|s| s.name == ".isr_vector" && s.size >= 64),
        "应有 .isr_vector 节（≥ 一个 Armv7-M 最小向量表）"
    );
    for want in ["Reset_Handler", "SysTick_Handler", "zl_main"] {
        assert!(
            o.symbols.contains_key(want),
            "符号表里应有 `{want}`（供zhul-simulation回显函数名）：现有 {} 个符号",
            o.symbols.len()
        );
    }
    // 还得**有足够多可回显的函数符号**，不是只剩三个入口名字。
    //
    // 注意别断言具体某个语言层符号（例如 `zl_task_100ms_0`）：release 的 `-O2` 会把
    // 只被 `zl_main` 调一次的任务体**内联**进去，符号随之消失 —— 这与时钟校验那条
    // `E8001` 踩过的是同一个现象。契约要的是"能回显函数名"，不是"某个名字必须在"。
    let named_in_flash = o
        .symbols
        .values()
        .filter(|v| (0x0800_0000..0x0800_0000 + 64 * 1024).contains(*v))
        .count();
    assert!(
        named_in_flash >= 5,
        "符号表里落在 Flash 内的符号太少（{named_in_flash} 个），故障报文回显不出函数名"
    );
}

/// 契约①②③补全：`app.hex`（Intel HEX）与 `app.sym`（符号表）也在。
///
/// zhul-simulation的装载契约收 **elf / bin / hex 三者之一**，并且"可选符号表供回显函数名"。
/// 这条断言做的是**往返核对**：把 HEX 读回来必须与 BIN 逐字节相同、起始地址一致 ——
/// 只断言"文件存在"是不够的（地址写错的 HEX 也"存在"）。
#[test]
fn hex_and_sym_are_produced_and_consistent() {
    let dir = build_bare();
    let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
    let hex_text = std::fs::read_to_string(dir.join("app.hex")).expect("读 app.hex");
    let (base, back) = zl_link::artifacts::hex_to_bin(&hex_text).expect("app.hex 应能解析");
    assert_eq!(base, 0x0800_0000, "HEX 的起始地址应是 Flash 起始");
    assert_eq!(back, bin, "HEX 读回来应与 BIN 逐字节相同");

    let sym = std::fs::read_to_string(dir.join("app.sym")).expect("读 app.sym");
    for want in ["Reset_Handler", "zl_main"] {
        assert!(sym.contains(want), "符号表应含 {want}：{sym}");
    }
    assert!(!sym.contains("main.c"), "符号表不该混进文件符号：{sym}");
}

/// **LMA 初值真的在 `app.bin` 里**（真 bug 的端到端断言）。
///
/// 链接脚本把 `.data` 放在 `> RAM AT > FLASH`：它的运行地址（VMA）在 RAM，
/// 装载地址（LMA = `_sidata`）在 Flash。启动代码正是从 `_sidata` 把初值拷进 RAM 的。
/// 早先 `elf_to_bin` 按 **VMA** 过滤，于是非空 `.data` 的初值**静默漏出** `.bin`：
/// 固件能烧、能跑，但每个有初值的全局变量都是垃圾 —— 这类错误只会在上板后以
/// "行为不对"的形式出现，离真因很远。
///
/// 这条断言不信"文件存在"：它把 `.data` 的初值从 ELF 读出来，再按 `_sidata` 换算成
/// `app.bin` 里的偏移，**逐字节**核对。夹具里那个全局量有非零初值且真的被用到
///（否则编译器会把死全局删掉，断言就空了），所以这条不会退化成"永远通过"。
#[test]
fn initialized_data_is_packed_into_the_bin_at_its_load_address() {
    let dir = build_lma_fixture();
    let elf_bytes = std::fs::read(dir.join("app.elf")).expect("读 app.elf");
    let (vma, init) = zl_link::section_of(&elf_bytes, ".data").expect("夹具应有 .data 段");
    assert!(
        !init.is_empty(),
        "夹具的 .data 不能为空（空了这条断言就没有意义）：{}",
        dir.display()
    );
    assert!(
        vma >= 0x2000_0000,
        ".data 的运行地址应落在 RAM，实际 0x{vma:08X}"
    );
    assert!(
        init.iter().any(|b| *b != 0),
        ".data 的初值里得有非零字节，否则'漏掉初值'看不出来：{init:?}"
    );

    let o = zl_link::parse_elf(&elf_bytes).expect("解析 app.elf");
    let sidata = *o
        .symbols
        .get("_sidata")
        .expect("链接脚本应导出 _sidata（.data 的装载地址）");
    assert!(
        sidata < 0x2000_0000,
        "_sidata 应是 Flash 里的地址（若它落进 RAM，说明这条夹具没造出 LMA ≠ VMA 的形状）"
    );

    let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
    let off = (sidata - 0x0800_0000) as usize;
    assert!(
        off + init.len() <= bin.len(),
        "app.bin 只到 {} B，装不下 _sidata=0x{sidata:08X} 起的 {} B 初值 —— \
         启动代码会从空白处拷贝（这正是修掉的那个 bug）",
        bin.len(),
        init.len()
    );
    assert_eq!(
        &bin[off..off + init.len()],
        init,
        "app.bin 在 _sidata（0x{sidata:08X}）处应与 ELF 的 .data 初值逐字节相同"
    );

    // 产物契约本身没有被这次修复破坏：五种格式齐、HEX 与 BIN 一致、向量表还在最前面
    for name in ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"] {
        let p = dir.join(name);
        let len = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        assert!(len > 0, "缺少产物 {name}（或为空）：{}", p.display());
    }
    let hex_text = std::fs::read_to_string(dir.join("app.hex")).expect("读 app.hex");
    let (base, back) = zl_link::artifacts::hex_to_bin(&hex_text).expect("app.hex 应能解析");
    assert_eq!(base, 0x0800_0000, "HEX 的起始地址应是 Flash 起始");
    assert_eq!(back, bin, "HEX 读回来应与 BIN 逐字节相同");
    assert_eq!(
        u32::from_le_bytes([bin[0], bin[1], bin[2], bin[3]]),
        0x2000_5000,
        "向量表首字仍是初始栈顶（修复不该动到它）"
    );
}

/// 夹具工程：一个**有初值且真的被读**的全局状态（`state`），真机档调试构建。
///
/// 单独建工程、不用 `examples/blink`：一是它的 `state.lux` 初值在 release 的 LTO 下
/// 会被折进 `.bss`（`.data` 变空，断言就空了），二是共用产物目录会与别的测试抢缓存。
fn build_lma_fixture() -> PathBuf {
    let root = workspace_root();
    let proj = root.join("target/zl-e2e/artifact-lma-data-init");
    std::fs::create_dir_all(&proj).expect("建夹具目录");
    let chip = root.join("packages/chip/st/stm32f103c8t6");
    std::fs::write(
        proj.join("zl.toml"),
        format!(
            "[package]\nname        = \"github-acme/lma-data-init\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"非空 .data 的产物契约夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        proj.join("main.zl"),
        [
            "// 芯片包要靠 import 才会被加载（依赖清单本身不触发加载）",
            "import \"st/stm32f103c8t6\" as chip",
            "",
            "// 非空 .data：三个字段都有非零初值，且每拍都真的被读改写",
            "state Probe = {",
            "  magic: u32 = 305419896",
            "  small: u16 = 4660",
            "  flag: bool = true",
            "}",
            "",
            "every 100ms {",
            "  state.magic = state.magic +% 1u32",
            "  state.small = state.small +% 1u16",
            "  state.flag = not state.flag",
            "}",
            "",
        ]
        .join("\n"),
    )
    .expect("写夹具源文件");

    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            proj.join("main.zl").to_str().expect("路径"),
        ])
        // **X1**：cwd 就是这个夹具自己的目录，产物落进 `proj/target/zl-build/…`，
        // 不再和别的测试共用工作区根的 `target/zl-build`。
        .current_dir(&proj)
        .output()
        .expect("运行 zl build");
    assert!(
        out.status.success(),
        "夹具真机档应能构建：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    proj.join("target/zl-build/thumbv7m-debug-artifact-lma-data-init-main")
}
