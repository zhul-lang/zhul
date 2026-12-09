//! 「真机档：节拍在推进时，周期任务**每一轮都跑**」的**真跑**断言（docs/15 S32）。
//!
//! 这一条要挡住的失败模式是：**中断在跑、`now()` 在涨、主循环却停住了**。
//!
//! 形状：真机档的时间源是 SysTick 中断，它异步改写 `zl_tick_ms`；主循环那一侧是
//! `for (;;) { u32 now = zl_tick_ms; if (now == zl_last) continue; … }`。
//! `zl_tick_ms` 只要不是 `volatile`，优化器就有权把主循环里的读当成**冗余读**
//! （它看不见中断，只看见"这一段里没人写过这个全局"）⇒ 第二轮的 `now` 与
//! `zl_last` 恒等 ⇒ `continue` 变成永不退出、也不再重读的死循环。
//! 症状因此非常有欺骗性：SysTick 的 `CTRL/LOAD/VAL` 全对、`zl_tick_ms` 每秒 +1000，
//! 而 `every …` 的任务只在**上电第一轮**（tick 0，任何周期的整数倍）各跑一次。
//!
//! 所以这里不看生成物长什么样，而是：
//!
//! 1. 用 `zl build --release --target thumbv7m-none-eabi` 编**真**固件
//!    （必须是 release：`-O0` 下优化器不折叠，症状不出现）；
//! 2. 把 ELF 的 `PT_LOAD` 段按装载地址装进仓库自带的 Thumb 解释器（`zl_arm::sim`）；
//! 3. **注入异步中断**（`Machine::call_async`，从向量表第 15 项取 `SysTick_Handler`）：
//!    解释器里没有中断控制器，不注入就永远只有第一轮；
//! 4. 跑满 1100 个 tick，断言**两个不同周期**的任务各自触发的**次数**：
//!    `every 250ms` → 5 次（tick 0 / 250 / 500 / 750 / 1000）、
//!    `every 1000ms` → 2 次（tick 0 / 1000），同时断言 `zl_tick_ms == 1100`
//!    （节拍本身一直在涨 —— 失败信息因此能区分"中断没跑"与"主循环停了"）。
//!
//! 修之前：`zl_tick_ms` 涨到 1100，两个计数器却都停在 1（只有 tick 0 那一轮）。
//!
//! 节拍与仿真周期的比例**故意不对应**真机的 72000 周期/tick：固件里唯一的时间量是
//! `zl_tick_ms`（周期任务只做 `now % period == 0`），所以"每 K 个仿真周期来一次中断"
//! 与真机的语义完全一致，而仿真步数从几千万降到十几万 —— 这条断言要证的是
//! "中断异步到来时主循环还跑不跑"，不是周期精确性。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_arm::sim::Machine;

/// SysTick 的重装值寄存器（`SYST_RVR`）：运行时装上节拍时会写它。
const SYST_RVR: u32 = 0xE000_E014;
/// 72 MHz / 1 kHz 的重装值（`zl_systick_init` 写的就是这个）。
const SYSTICK_RELOAD_72MHZ_1KHZ: u32 = 71_999;

/// 中断注入的间隔（仿真周期）。真机是 72000（= 72 MHz / 1 kHz）；这里只要
/// "主循环每转几圈就会遇到一次中断"即可，见文件头。
const CYCLES_PER_TICK: u64 = 1000;

/// 观测窗口：1100 个 tick。
const WINDOW_TICKS: u32 = 1100;

/// 期望的触发次数（tick 0 / 250 / 500 / 750 / 1000 与 tick 0 / 1000）。
const EXPECT_250: u32 = 5;
const EXPECT_1000: u32 = 2;

/// 跨整点夹具的期望：250ms 仍是 0/250/500/750/1000 五次；
/// 1000ms 必须在 tick 0 与 tick 1000 **都跑**（后者正是缺陷①的验收点）。
const EXPECT_OVERRUN_250: u32 = 5;
const EXPECT_OVERRUN_1000: u32 = 2;

const FLASH_BASE: u32 = 0x0800_0000;
const FLASH_END: u32 = 0x0801_0000;
/// 向量表里第 15 项（异常号 15 = SysTick）。
const SYSTICK_VECTOR: u32 = FLASH_BASE + 15 * 4;
/// 返回哨兵：不在任何真实地址上，所以"返回到它"只可能是我们放的那次返回。
const SENTINEL: u32 = 0xF000_0000;

const RCC_CR: u32 = 0x4002_1000;
const RCC_CFGR: u32 = 0x4002_1004;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn run(cmd: &mut Command) -> (bool, String) {
    let out = cmd.output().expect("运行命令");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 夹具工程：两个**不同周期**的周期任务，各自把状态里的计数器加一。
///
/// `state` 的声明顺序就是内存布局顺序（`u32` 自然对齐 ⇒ 偏移 0 与 4），
/// 断言直接按这个偏移读 RAM（见 `zl_state` 符号）。
fn fixture(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).expect("建夹具目录");
    let root = workspace_root();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/bare-tick-schedule\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"S32 夹具：节拍推进下周期任务每轮都跑\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"zhul/bluepill\" = {{ path = \"{}\" }}\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/zhul/bluepill").display(),
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写夹具清单");
    // 1ms 的探针任务：它数的是"主循环**看到**了几个节拍"，用来把窗口的起点钉死
    // （见断言 ③）。`every 1ms` 在生成代码里是**无条件调用**，而整段节拍体只在
    // "节拍变了"时才跑，所以它每轮恰好 +1。
    std::fs::write(
        dir.join("main.zl"),
        "import \"zhul/bluepill\" as board\n\n\
         periph led2: Gpio.Output on board.led2\n\n\
         state S = {\n  n1: u32 = 0\n  n250: u32 = 0\n  n1000: u32 = 0\n}\n\n\
         every 1ms {\n  state.n1 = state.n1 +% 1\n}\n\n\
         every 250ms {\n  state.n250 = state.n250 +% 1\n  led2.set(state.n250 % 2u32 == 0u32)\n}\n\n\
         every 1000ms {\n  state.n1000 = state.n1000 +% 1\n}\n",
    )
    .expect("写夹具源文件");
    dir.to_path_buf()
}

/// 夹具工程（docs/15 §S71）：**250ms 任务自己跨过 tick 整点**，1000ms 任务排在它后面。
///
/// `burn_cycles()` 的循环每轮都读一次 `now()`。这不是装饰：`now()` 读的是
/// `volatile` 的 `zl_tick_ms`，LLVM 因此**不能**把循环折叠成一段算术（实测把
/// `for i in 0..1000 { acc = acc *% 1664525 +% i }` 折成了 4 条 `movw/movt`，
/// 0 个周期，夹具永远跨不过整点）。1000 轮 ≈ 12k 仿真周期 = 12 个节拍
/// （`CYCLES_PER_TICK = 1000`），上下界都远离 1 与 250（见断言里的 n1）。
///
/// `state` 的字段与 `fixture()` **逐字段同序同类型**（n1 / n250 / n1000），
/// 所以 `drive()` 按 +0/+4/+8 读取的那套偏移可以直接复用。
fn fixture_burn(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).expect("建夹具目录");
    let root = workspace_root();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/bare-tick-overrun\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"S71 夹具：任务跨整点时后面的任务仍要跑\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"zhul/bluepill\" = {{ path = \"{}\" }}\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/zhul/bluepill").display(),
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(
        dir.join("main.zl"),
        r#"import "zhul/bluepill" as board

periph led2: Gpio.Output on board.led2

state S = {
  n1: u32 = 0
  n250: u32 = 0
  n1000: u32 = 0
}

// 纯 CPU 忙等：每轮读一次 `now()`（volatile），编译器不能折叠。
fn burn_cycles() {
  let acc: u32 = 0u32
  for i in 0u32..1000u32 {
    acc = acc +% now() +% i
  }
  led2.set((acc and 1u32) == 0u32)
}

every 1ms {
  state.n1 = state.n1 +% 1
}

every 250ms {
  state.n250 = state.n250 +% 1
  burn_cycles()
}

every 1000ms {
  state.n1000 = state.n1000 +% 1
}
"#,
    )
    .expect("写夹具源文件");
    dir.to_path_buf()
}

/// ELF 的 `PT_LOAD` 段（按**装载地址** `p_paddr`，即 `objcopy -O binary` 的语义）。
///
/// 不用段表：`.data` 的初值在 Flash 里（`AT> FLASH`），它的 LMA 只出现在程序头里 ——
/// 只按段表装会让启动代码从 `_sidata` 拷到一堆 0。按程序头装，启动代码"搬 .data"这一步
/// 因此也是**真在跑**的。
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

/// `app.sym`（产物契约的五种格式之一）里的 `<地址> <类型> <名字>`。
fn symbols(text: &str) -> Vec<(String, u32)> {
    text.lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let addr = it.next()?;
            let _ty = it.next()?;
            let name = it.next()?;
            Some((name.to_string(), u32::from_str_radix(addr, 16).ok()?))
        })
        .collect()
}

fn sym(syms: &[(String, u32)], name: &str) -> u32 {
    syms.iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("产物符号表里没有 `{name}`"))
        .1
}

/// `state` 的基址：C 里它是 `static struct { … } zl_state`，clang 给**匿名结构体的每个
/// 成员**各发一个带序号后缀的局部符号（实测 `zl_state.0` @+0、`zl_state.1` @+4，
/// 每个 size = 4），所以按前缀收集、要求它们是**等距 4 字节**的连续字段，
/// 取最小地址作基址 —— 而不是猜"哪个后缀是基址"。
fn state_base(syms: &[(String, u32)]) -> u32 {
    let mut hits: Vec<u32> = syms
        .iter()
        .filter(|(n, _)| n == "zl_state" || n.starts_with("zl_state."))
        .map(|(_, a)| *a)
        .collect();
    assert!(
        !hits.is_empty(),
        "产物符号表里没有 `zl_state`（state 被优化掉了？断言无从观测）"
    );
    hits.sort_unstable();
    for w in hits.windows(2) {
        assert_eq!(
            w[1] - w[0],
            4,
            "state 的成员符号应当等距 4 字节（每个字段一个 u32），实际 {hits:?}"
        );
    }
    hits[0]
}

/// 一次真跑的观测结果。
struct Observed {
    /// 结束时的节拍（`zl_tick_ms`）：证"中断真的在推进时间"。
    tick_ms: u32,
    /// `state.n1`：主循环**看到过**多少个节拍（1ms 探针任务）。
    n1: u32,
    /// `state.n250`：250ms 任务触发的次数。
    n250: u32,
    /// `state.n1000`：1000ms 任务触发的次数。
    n1000: u32,
    steps: u64,
    cycles: u64,
}

/// 把固件装进解释器、**按固定间隔注入 SysTick 中断**，跑满 `WINDOW_TICKS` 个 tick。
fn drive(elf: &[u8], syms: &[(String, u32)]) -> Result<Observed, String> {
    let segs = pt_loads(elf);
    let mut seeded = segs;
    // 时钟：预置 HSE 就绪 + PLL 锁定 + SYSCLK 已切到 PLL。解释器只模拟内存、
    // 不模拟 RCC 的状态机（写 SW=PLL 之后 SWS 不会自己变成 PLL），所以把"已经锁好"
    // 的状态预先摆在那儿，让 `zl_clock_init()` 的等待循环立刻通过。
    seeded.push((RCC_CR, ((1u32 << 17) | (1u32 << 25)).to_le_bytes().to_vec()));
    seeded.push((RCC_CFGR, 0x8u32.to_le_bytes().to_vec()));
    let refs: Vec<(u32, &[u8])> = seeded.iter().map(|(a, b)| (*a, b.as_slice())).collect();
    let mut m = Machine::new(&refs);
    m.max_steps = 20_000_000;

    let entry = u32::from_le_bytes([elf[24], elf[25], elf[26], elf[27]]);
    m.setup(entry, &[], SENTINEL);
    let systick = m.read_word_public(SYSTICK_VECTOR);
    if systick & 1 == 0 || !(FLASH_BASE..FLASH_END).contains(&(systick & !1)) {
        return Err(format!(
            "向量表第 15 项（SysTick）不是一个 Thumb 代码指针：{systick:#010x}"
        ));
    }

    // ── 预热 ①：等运行时**真的把 SysTick 装上**（`SYST_RVR` = sysclk/1000 - 1）──
    // 在此之前注入没有意义：启动代码的 `.bss` 清零与 `zl_rt_init()` 都会写
    // `zl_tick_ms`，把注入的节拍抹掉。真机上也一样 —— 节拍的时间原点就是
    // `zl_rt_init()` 里那句 `zl_tick_ms = 0` 之后装上的 SysTick。
    let mut warmup = 0u64;
    while m.read_word_public(SYST_RVR) == 0 {
        m.step()?;
        warmup += 1;
        if warmup > 2_000_000 {
            return Err(format!(
                "跑了 {warmup} 步也没等到 SysTick 被装上（SYST_RVR 仍是 0）"
            ));
        }
    }
    let reload = m.read_word_public(SYST_RVR);
    if reload != SYSTICK_RELOAD_72MHZ_1KHZ {
        return Err(format!(
            "SysTick 重装值应为 {SYSTICK_RELOAD_72MHZ_1KHZ}（72 MHz / 1 kHz），实际 {reload}"
        ));
    }

    // ── 预热 ②：等主循环**走完第一轮**（tick 0 那一次，1ms 探针任务会把它记下来）──
    // 为什么必须等：主循环第一轮读到的是"当时的 `zl_tick_ms`"（= 0，因为还没注入过）。
    // 若在它读到之前就注入，第一轮读到的就成了别的值 —— 窗口起点随启动代码长度漂移，
    // 期望次数也跟着漂。等 `state.n1 == 1` 就等于等到"tick 0 已经被处理过"。
    let state = state_base(syms);
    let mut warmup2 = 0u64;
    while m.read_word_public(state) == 0 {
        m.step()?;
        warmup2 += 1;
        if warmup2 > 2_000_000 {
            return Err(format!(
                "跑了 {warmup2} 步也没等到主循环处理第一个节拍（state.n1 仍是 0）"
            ));
        }
    }

    // 时间原点 = 主循环处理完 tick 0 那一刻；此后每 `CYCLES_PER_TICK` 个仿真周期注入一次。
    let t0 = m.cycles;
    // 多跑**半个节拍**：最后一次注入发生在窗口边界那一刻，主循环还得有机会
    // 把那个节拍处理掉，否则 `n1` 会少 1（窗口里最后一个节拍没人看）。
    let target_cycles = t0 + CYCLES_PER_TICK * WINDOW_TICKS as u64 + CYCLES_PER_TICK / 2;
    let mut next = t0 + CYCLES_PER_TICK;
    while m.cycles < target_cycles {
        let pc = m.reg_raw(15);
        if !(FLASH_BASE..FLASH_END).contains(&pc) {
            return Err(format!("PC 跑飞：{pc:#010x}（第 {} 步）", m.steps));
        }
        m.step()?;
        // 边界**恰好**每 `CYCLES_PER_TICK` 个周期来一次（`next` 只做加法，不按
        // 当前周期重新对齐 —— 否则中断里花掉的周期会把边界整个跳过，tick 数就少了）。
        while m.cycles >= next {
            // 异步中断：ISR 只把节拍加一，真正的活留给 main 上下文。
            m.call_async(systick & !1, SENTINEL)?;
            next += CYCLES_PER_TICK;
        }
    }

    let tick = m.read_word_public(sym(syms, "zl_tick_ms"));
    Ok(Observed {
        tick_ms: tick,
        n1: m.read_word_public(state),
        n250: m.read_word_public(state + 4),
        n1000: m.read_word_public(state + 8),
        steps: m.steps,
        cycles: m.cycles,
    })
}

/// **真跑**：跑满 1100 个 tick，两个不同周期的任务各自的触发次数必须符合预期。
///
/// 这条断言在修 `zl_tick_ms` 的 `volatile` 之前**必然失败**：`zl_tick_ms` 涨到 1100，
/// 而两个计数器都停在 1（只有上电第一轮的 tick 0 被看到一次）。
#[test]
fn periodic_tasks_keep_firing_while_the_tick_advances() {
    let root = workspace_root();
    let dir = fixture(&root.join("target/zl-e2e/bare-tick-schedule"));
    let src = dir.join("main.zl");
    let (ok, log) = run(Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            src.to_str().expect("路径"),
        ])
        // **X1**：产物目录是**相对当前目录**的（`target/zl-build/…`）。cwd 取夹具自己的
        // 目录，产物就落进 `…/bare-tick-schedule/target/zl-build/…`，不再与别的测试共用
        // 工作区根的 `target/zl-build`（见 `tests/common/mod.rs`）。
        .current_dir(&dir));
    assert!(ok, "夹具应能构建到真机档（release）：{log}");

    let out = dir.join("target/zl-build/thumbv7m-release-bare-tick-schedule-main");
    let elf = std::fs::read(out.join("app.elf")).expect("读 app.elf");
    let sym_text = std::fs::read_to_string(out.join("app.sym")).expect("读 app.sym");
    let syms = symbols(&sym_text);

    let obs = match drive(&elf, &syms) {
        Ok(o) => o,
        Err(e) => panic!("解释器跑固件失败：{e}"),
    };

    // ① 节拍本身一直在涨 —— SysTick 中断（我们注入的）与 `zl_tick_isr` 都正常。
    //    这一条保证下面的失败信息能区分"中断没跑"与"主循环停了"。
    assert_eq!(
        obs.tick_ms, WINDOW_TICKS,
        "跑满 {} 个 tick 后 `zl_tick_ms` 应是 {}，实际 {}（第 {} 步 / {} 周期）",
        WINDOW_TICKS, WINDOW_TICKS, obs.tick_ms, obs.steps, obs.cycles
    );

    // ② 两个不同周期的任务各自的触发次数（这条断言就是本用例的验收点）。
    //    窗口是 tick 0..1100：250ms → 0/250/500/750/1000 共 5 次；1000ms → 0/1000 共 2 次。
    //    修之前两个都停在 1（主循环只看到 tick 0 那一次，之后卡在 `continue` 的死循环里），
    //    而 `zl_tick_ms` 照涨到 1100。
    assert_eq!(
        (obs.n250, obs.n1000),
        (EXPECT_250, EXPECT_1000),
        "节拍已推进到 {}，但周期任务只触发了 (250ms→{} 次, 1000ms→{} 次)，\
         期望 (250ms→{} 次, 1000ms→{} 次)：主循环没有跟着节拍继续跑\
         （`zl_tick_ms` 被中断异步改写，主循环里的读必须每次都重读）。\
         1ms 探针任务记录『主循环看到过几个节拍』= {}（窗口里共有 {} 个）",
        obs.tick_ms,
        obs.n250,
        obs.n1000,
        EXPECT_250,
        EXPECT_1000,
        obs.n1,
        WINDOW_TICKS + 1
    );

    // ③ 窗口的**起点**要钉死：主循环必须看到 tick 0..1100 这 1101 个节拍。
    //    这一条是 ② 的期望值「0/250/500/750/1000」成立的前提 —— 如果哪一天启动代码
    //    变长、主循环进场晚于第一个节拍，这里会**点名**说清"窗口少看了几个节拍"，
    //    而不是让 ② 悄悄换一组数字。
    assert_eq!(
        obs.n1,
        WINDOW_TICKS + 1,
        "主循环看到过的节拍数是 {}，期望 {}（tick 0..{}）——窗口起点没对齐",
        obs.n1,
        WINDOW_TICKS + 1,
        WINDOW_TICKS
    );
}

/// **缺陷①的验收点**：前面的任务用掉时间、把 `zl_tick_ms` 推过 tick 整点时，
/// 同一 tick 上排在**后面**的任务仍然要执行。
///
/// 夹具：`every 250ms` 里跑 1000 轮 `now()` 忙等（≈12 个节拍），`every 1000ms`
/// 排在它后面。tick 1000 上两者都到期 —— 修之前 250ms 任务把 live 的
/// `zl_tick_ms` 从 1000 推到 ~1012，1000ms 任务的判据 `zl_tick_ms % 1000 == 0`
/// 就成了假，于是**整个 tick 被跳过**（真板现象：500ms 任务里加 2.5ms 串口输出，
/// `every 1s` 的 `C3-ALIVE` 从 16 行/15s 变成 0 行）。
///
/// 修之后判据用节拍体开头**锁存**的 `zl_now_tick`，1000ms 任务照跑。
#[test]
fn a_task_that_overruns_the_tick_does_not_starve_later_tasks() {
    let root = workspace_root();
    let dir = fixture_burn(&root.join("target/zl-e2e/bare-tick-overrun"));
    let src = dir.join("main.zl");
    let (ok, log) = run(Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            src.to_str().expect("路径"),
        ])
        // **X1**：同第一条 —— cwd 是夹具自己的目录，产物不与他人共享。
        .current_dir(&dir));
    assert!(ok, "跨整点夹具应能构建到真机档（release）：{log}");

    let out = dir.join("target/zl-build/thumbv7m-release-bare-tick-overrun-main");
    let elf = std::fs::read(out.join("app.elf")).expect("读 app.elf");
    let sym_text = std::fs::read_to_string(out.join("app.sym")).expect("读 app.sym");
    let syms = symbols(&sym_text);

    let obs = match drive(&elf, &syms) {
        Ok(o) => o,
        Err(e) => panic!("解释器跑固件失败：{e}"),
    };

    // ① 节拍本身跑满了窗口。
    assert_eq!(
        obs.tick_ms, WINDOW_TICKS,
        "跑满 {} 个 tick 后 `zl_tick_ms` 应是 {}，实际 {}（第 {} 步 / {} 周期）",
        WINDOW_TICKS, WINDOW_TICKS, obs.tick_ms, obs.steps, obs.cycles
    );

    // ② 先证明**夹具真的跨了整点**：主循环每轮只处理一个节拍，250ms 任务每次
    //    烧掉十几个节拍 ⇒ 那些节拍主循环看不到 ⇒ n1 必然小于 1101。
    //    这一条若失败，说明忙等被优化掉了（或周期数变了），下面 ④ 的"跳过"
    //    就不是缺陷①造成的，测试必须先在这里点名。
    assert!(
        obs.n1 < WINDOW_TICKS + 1,
        "夹具没有跨过 tick 整点：主循环看到 {} 个节拍（期望 < {}）——\
         250ms 任务里的忙等被优化掉了？这一步不成立，下面的断言就证明不了缺陷①",
        obs.n1,
        WINDOW_TICKS + 1
    );

    // ③ 250ms 任务本身照常：0/250/500/750/1000 五次（它自己跨整点不影响自己）。
    assert_eq!(
        obs.n250, EXPECT_OVERRUN_250,
        "250ms 任务触发了 {} 次，期望 {} 次（它每次跨整点后仍应在下一个 250ms 整点跑）",
        obs.n250, EXPECT_OVERRUN_250
    );

    // ④ 本用例的验收点：tick 1000 的 1000ms 任务**没有被前面跨整点的任务挤掉**。
    //    窗口 0..1100 内 1000ms 只有 0 与 1000 两个整点 ⇒ 次数必须是 2。
    assert_eq!(
        obs.n1000,
        EXPECT_OVERRUN_1000,
        "节拍已推进到 {}，但 1000ms 任务只触发了 {} 次（期望 {} 次：tick 0 与 tick 1000）。\
         250ms 任务在 tick 1000 里把 live `zl_tick_ms` 推过了整点 ⇒ 后面的任务被整段跳过\
         （修法：调度判据用节拍体开头锁存的 `zl_now_tick`，不是 live 的 `zl_tick_ms`）。\
         1ms 探针记录主循环看到过 {} 个节拍（窗口共 {} 个）",
        obs.tick_ms,
        obs.n1000,
        EXPECT_OVERRUN_1000,
        obs.n1,
        WINDOW_TICKS + 1
    );
}

/// 静态的那一半：`zl_tick_ms` 必须在**唯一来源**（运行时头文件）上就是 `volatile`。
///
/// 为什么要额外钉住它：这条错误的根因是"中断异步改写、主循环按普通全局读"，
/// 而它只在**优化后的产物**上显形（`-O0` 一切正常）。把 `volatile` 写进头文件是
/// 让这个根因在**编译期**就可见、可审、可回归 —— 而不是等真板跑一两天才发现任务停了。
#[test]
fn the_tick_counter_is_declared_volatile() {
    let header = workspace_root().join("crates/zl-rt/runtime/zl_rt.h");
    let text = std::fs::read_to_string(&header).expect("读 zl_rt.h");
    assert!(
        text.contains("extern volatile u32 zl_tick_ms;"),
        "`zl_tick_ms` 必须声明为 `volatile`（SysTick 中断异步改写它，\
         否则优化器会把主循环里的读折叠掉，周期任务只跑上电第一轮）：\n{text}"
    );
    for f in ["zl_rt_bare.c", "zl_rt_host.c"] {
        let p = workspace_root().join("crates/zl-rt/runtime").join(f);
        let t = std::fs::read_to_string(&p).expect("读运行时实现");
        assert!(
            t.contains("volatile u32 zl_tick_ms = 0;"),
            "{f} 里 `zl_tick_ms` 的定义必须与头文件一致地带 `volatile`：\n{t}"
        );
    }
}

/// 宿主档与真机档必须**同源**地声明这件事：`zl-rt` 的 `Target::runtime_files_for`
/// 决定往产物目录里拷哪些文件，真机档就是头文件 + `zl_rt_bare.c`。
/// 这条断言真跑一次构建并读**产物目录里**的头文件 —— 防止"源码改了、拷进产物的还是旧的"。
#[test]
fn the_built_artifact_carries_the_volatile_declaration() {
    let root = workspace_root();
    let dir = fixture(&root.join("target/zl-e2e/bare-tick-schedule-artifact"));
    let src = dir.join("main.zl");
    let (ok, log) = run(Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--rebuild",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            src.to_str().expect("路径"),
        ])
        // **X1**：同前两条 —— cwd 是夹具自己的目录，产物不与他人共享。
        .current_dir(&dir));
    assert!(ok, "夹具应能构建到真机档（release）：{log}");
    let header =
        dir.join("target/zl-build/thumbv7m-release-bare-tick-schedule-artifact-main/zl_rt.h");
    let text = std::fs::read_to_string(&header).expect("读产物目录里的 zl_rt.h");
    assert!(
        text.contains("extern volatile u32 zl_tick_ms;"),
        "产物目录里的 `zl_rt.h` 必须带 `volatile`（真机档打的运行时目录）"
    );
}
