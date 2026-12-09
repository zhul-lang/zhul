//! 真机档的 `fn main()` **真的会被执行**（docs/15 S53 的收口）。
//!
//! 修前：cgen 的 `emit_main_bare` 只发射调度循环，`zl_fn_main` **只有定义、没有调用点**
//! ⇒ `fn main()` 在真机档是死代码（`--gc-sections` 直接回收），而 `every` 任务照跑 ——
//! 这类"编得过、上板什么都不做"的缺陷在宿主档完全看不出来（宿主档的 `zl test` 走测试块）。
//!
//! 这里不只看生成的 C 文本，而是把固件装进仓库自带的 Thumb 解释器（`zl_arm::sim`）**真跑**：
//!
//! 1. `fn main()` 里 `led.high()`（低电平有效的 PC13）⇒ 第一条 GPIO 写是 **BSRR = 1<<29**；
//! 2. 同时有一个 `every 100ms { led.low() }` —— 调度循环的**第一轮**（`zl_tick_ms == 0`）
//!    就会跑这个任务，它写的是 `BSRR = 1<<13`。所以"谁先写"能区分「main 执行了」与
//!    「main 是死代码、任务先跑」：修前解释器看到的必然是 1<<13。
//!
//! 另有一条只写 `fn main()` 的最小核：它必须**不**报 `W8001`（"上电后只会空转"），
//! 因为 `zl_main` 现在上电就调它 —— 可达性分析把 `fn main` 当入口（与 cgen 同一个判据）。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_arm::sim::Machine;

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

/// 夹具工程（板级包 `zhul/bluepill`：`led1` = PC13、低电平点亮）。
fn fixture(name: &str, source: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e").join(name);
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/{name}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"真机档 fn main 可达性夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"zhul/bluepill\" = {{ path = \"{}\" }}\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/zhul/bluepill").display(),
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(dir.join("main.zl"), source).expect("写夹具源文件");
    dir
}

/// ELF 的 `PT_LOAD` 段（按**装载地址** `p_paddr`，与 `objcopy -O binary` 同语义）。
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
            continue; // 只看 PT_LOAD
        }
        let off = u32_at(o + 4) as usize;
        let paddr = u32_at(o + 12);
        let filesz = u32_at(o + 16) as usize;
        if filesz > 0 {
            out.push((paddr, elf[off..off + filesz].to_vec()));
        }
    }
    assert!(!out.is_empty(), "ELF 里没有 PT_LOAD 段");
    out
}

/// STM32F103C8 的寄存器地址（与 `gpio_input.rs` 同一套）。
const RCC_CR: u32 = 0x4002_1000;
const RCC_CFGR: u32 = 0x4002_1004;
const GPIOC_BSRR: u32 = 0x4001_1010;

/// 跑一次固件，返回**第一条**写进 `GPIOC->BSRR` 的值。
///
/// 固件不会返回（`zl_main` 是死循环，且解释器里没有 SysTick 中断推进节拍），所以
/// 单步跑到 BSRR 第一次被写为止 —— 这一条写是 main 还是第一轮任务写的，正是被测事实。
fn first_gpio_write(elf: &[u8]) -> (u32, String) {
    let mut segs = pt_loads(elf);
    // 时钟：HSE 就绪 + PLL 锁定 + SYSCLK 已切到 PLL（解释器不模拟 RCC 状态机）
    segs.push((RCC_CR, ((1u32 << 17) | (1u32 << 25)).to_le_bytes().to_vec()));
    segs.push((RCC_CFGR, 0x8u32.to_le_bytes().to_vec()));
    let refs: Vec<(u32, &[u8])> = segs.iter().map(|(a, b)| (*a, b.as_slice())).collect();
    let mut m = Machine::new(&refs);
    let entry = u32::from_le_bytes([elf[24], elf[25], elf[26], elf[27]]);
    m.setup(entry, &[], 0xFFFF_FFF0);
    let mut concl = String::new();
    for _ in 0..400_000u64 {
        let bsrr = m.read_word_public(GPIOC_BSRR);
        if bsrr != 0 {
            return (bsrr, concl);
        }
        let pc = m.reg_raw(15);
        if !(0x0800_0000..0x0801_0000).contains(&pc) {
            concl = format!("PC 跑飞：{pc:#010x}（第 {} 步）", m.steps);
            break;
        }
        if let Err(e) = m.step() {
            concl = format!("{e}（第 {} 步）", m.steps);
            break;
        }
    }
    (0, format!("跑了 {} 步仍未写 GPIOC->BSRR；{concl}", m.steps))
}

/// 低电平点亮：逻辑"亮"（`led.high()`）= 引脚低电平 = BSRR 高 16 位的清位。
const LED_ON: u32 = 1u32 << (13 + 16);
/// 逻辑"灭"（`led.low()`）= 引脚高电平 = BSRR 低 16 位的置位。
const LED_OFF: u32 = 1u32 << 13;

/// **真跑**：`fn main()` 的上电逻辑先于第一轮任务执行。
#[test]
fn fn_main_runs_before_the_first_task_tick() {
    let dir = fixture(
        "bare-main-order",
        "import \"zhul/bluepill\" as board\n\n\
         periph led: Gpio.Output on board.led1\n\n\
         fn main() {\n  led.high()\n}\n\n\
         every 100ms {\n  led.low()\n}\n",
    );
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
    assert!(ok, "应能构建真机档：{log}");

    // ① 生成物：`zl_fn_main` 有定义 + **恰好一个调用点**，且调用点在调度循环之前
    let text = std::fs::read_to_string(&c_path).expect("读 main.c");
    assert_eq!(
        text.matches("zl_fn_main").count(),
        2,
        "`zl_fn_main` 应只有「定义 + 调用」两处（修前只有定义）：\n{text}"
    );
    let call = text
        .find("zl_fn_main();")
        .unwrap_or_else(|| panic!("生成的 C 里没有 `zl_fn_main();` 调用点：\n{text}"));
    let loop_head = text
        .find("u32 zl_last = 0xFFFFFFFFu;")
        .expect("生成的 C 里应有调度循环");
    assert!(
        call < loop_head,
        "`zl_fn_main()` 必须在进调度循环之前调用（call={call}，loop={loop_head}）"
    );

    // ② ELF：`--gc-sections` 之后 `zl_fn_main` 仍在（证明调用点真的把它留住了）
    let elf_path = dir.join("target/zl-build/thumbv7m-debug-main/app.elf");
    let elf = std::fs::read(&elf_path).expect("读 ELF");
    let obj = zl_link::parse_elf(&elf).expect("产物不是 ELF");
    assert!(
        obj.symbols.contains_key("zl_fn_main"),
        "修前 `zl_fn_main` 会被 --gc-sections 回收；现在它应留在 ELF 里。前 40 个符号：{:?}",
        obj.symbols.keys().take(40).collect::<Vec<_>>()
    );

    // ③ 真跑：main 的 `led.high()`（BSRR=1<<29）**先于**第一轮任务的 `led.low()`（1<<13）
    let (bsrr, concl) = first_gpio_write(&elf);
    assert_eq!(
        bsrr, LED_ON,
        "第一条 GPIO 写应是 `fn main()` 的点亮（GPIOC->BSRR={LED_ON:#010x}），\
         实际 {bsrr:#010x} —— 若等于 {LED_OFF:#010x} 就是 main 没跑、任务先跑。解释器结论：{concl}"
    );
}

/// 只写 `fn main()` 的最小核：必须**真执行**，且不再被报 `W8001`（假警告）。
#[test]
fn a_main_only_kernel_executes_and_is_not_reported_as_dead() {
    let dir = fixture(
        "bare-main-only",
        "import \"zhul/bluepill\" as board\n\n\
         periph led: Gpio.Output on board.led1\n\n\
         fn main() {\n  led.high()\n}\n",
    );
    let (ok, log) = run(
        &dir,
        &[
            "build",
            "--rebuild",
            "--target",
            "thumbv7m-none-eabi",
            "main.zl",
        ],
    );
    assert!(ok, "只写 fn main() 的核应能构建：{log}");
    assert!(
        !log.contains("W8001"),
        "`zl_main` 上电就调 `fn main()`，不该再报「没有真机档入口」：{log}"
    );
    assert!(log.contains("入口可达性"), "应打印入口可达性一节：{log}");

    let elf_path = dir.join("target/zl-build/thumbv7m-debug-main/app.elf");
    let elf = std::fs::read(&elf_path).expect("读 ELF");
    let (bsrr, concl) = first_gpio_write(&elf);
    assert_eq!(
        bsrr, LED_ON,
        "只写 `fn main()` 的核上电后应执行 main（GPIOC->BSRR={LED_ON:#010x}），\
         实际 {bsrr:#010x}。解释器结论：{concl}"
    );
}
