//! `Gpio.Input*.is_high()/is_low()` 的**真跑**断言（docs/15 S28 的收口）。
//!
//! 这一条要挡住的失败模式是"读到的值与硬件无关、却看起来一切正常"：
//!
//! 1. **读**：`is_high()` / `is_low()` 以前落到 `zl_gpio_last_write()`（"上次写进去的值"），
//!    而输入脚从不写 ⇒ 真机档 `is_low()` **恒真**、`is_high()` **恒假** ——
//!    按键/跳线类程序永远认为自己被按着。
//! 2. **配**：启动时只按 `ZL_KIND_GPIO_OUT` 配引脚，而 `Gpio.InputPullUp` 也在 `Gpio` 族里 ⇒
//!    输入脚被配成**推挽输出**（复位后输出低），等于芯片自己把按键脚拉低 ——
//!    这时哪怕"读 IDR"是对的，读到的也仍然是低。
//!
//! 所以这里不做"看生成的 C 里有没有某个符号"这种间接断言，而是：
//!
//! * 用 `zl build --target thumbv7m-none-eabi` 真的编出固件（`app.elf`）；
//! * 把 ELF 的 `PT_LOAD` 段按**装载地址**装进仓库自带的 Thumb 解释器
//!   （`zl_arm::sim`，S19b 已经用它跑过 clang 生成的机器码）；
//! * 预置 `GPIOA->IDR` 的**输入位**为高/低各跑一次，断言 **`GPIOC->BSRR` 的写值随之不同**
//!   （低电平 → `is_low()` 为真 → 亮；高电平 → 灭）。修之前两次跑出来的写值**必然相同**
//!   （都是"亮"），所以这条断言能区分修没修。
//! * 顺带断言**引脚配置**真的落地了：`GPIOA->CRL` 的 PA0 那 4 位是 `0b1000`
//!   （上/下拉输入），且 `BSRR` 写的是"选上拉"。
//!
//! 宿主档那一半也一起改（以前两档**一致地错**）：宿主档没有引脚模型，读输入**点名报错**，
//! 只有 `bind` 的 `FakeGpio` 有确定值。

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

/// 夹具工程：`led1`（PC13，低电平点亮）+ `btn1`（PA0，InputPullUp）。
fn fixture(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).expect("建夹具目录");
    let root = workspace_root();
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/gpio-input\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"S28 夹具：输入读真值\"\n\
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
        "import \"zhul/bluepill\" as board\n\n\
         periph led: Gpio.Output on board.led1\n\
         periph btn: Gpio.InputPullUp on board.btn1\n\n\
         every 100ms {\n  if btn.is_low() {\n    led.high()\n  } else {\n    led.low()\n  }\n}\n",
    )
    .expect("写夹具源文件");
    dir.to_path_buf()
}

/// ELF 的 `PT_LOAD` 段（按**装载地址** `p_paddr`，即 `objcopy -O binary` 的语义）。
///
/// 不用段表：`.data` 的初值在 Flash 里（`AT> FLASH`），它的 LMA 只出现在程序头里 ——
/// 只按段表装会让启动代码从 `_sidata` 拷到一堆 0。这里按程序头装，启动代码的
/// "搬 .data" 这一步因此也是**真在跑**。
fn pt_loads(elf: &[u8]) -> Vec<(u32, Vec<u8>)> {
    let u16_at = |o: usize| u16::from_le_bytes([elf[o], elf[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([elf[o], elf[o + 1], elf[o + 2], elf[o + 3]]);
    let phoff = u32_at(28) as usize;
    let phentsize = u16_at(42) as usize;
    let phnum = u16_at(44) as usize;
    let mut out = Vec::new();
    for i in 0..phnum {
        let o = phoff + i * phentsize;
        let ty = u32_at(o);
        if ty != 1 {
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

/// STM32F103C8 的寄存器地址（来自芯片包生成物 `registers.h` 的基址）。
const RCC_CR: u32 = 0x4002_1000;
const RCC_CFGR: u32 = 0x4002_1004;
const GPIOA_CRL: u32 = 0x4001_0800;
const GPIOA_IDR: u32 = 0x4001_0808;
const GPIOA_BSRR: u32 = 0x4001_0810;
const GPIOC_BSRR: u32 = 0x4001_1010;

/// 跑一次固件：`idr` 是 `GPIOA->IDR` 的预置值（输入脚读的就是它）。
///
/// 返回 `(GPIOC->BSRR, GPIOA->CRL, GPIOA->BSRR, 解释器结论)`。
///
/// 固件**不会返回**（`zl_main` 是个死循环，而且解释器里没有 SysTick 中断来推进节拍），
/// 所以这里不靠"跑到步数上限再看内存"，而是**单步跑到 `GPIOC->BSRR` 真的被写**为止：
/// 这样失败信息能说清"是没走到、还是走错了"，而不是一句"跑了 N 步"。
fn run_firmware(elf: &[u8], idr: u32) -> (u32, u32, u32, String) {
    let mut segs = pt_loads(elf);
    // 时钟：预置 HSE 就绪 + PLL 锁定 + SYSCLK 已经切到 PLL。
    // 解释器只模拟内存、不模拟 RCC 的状态机（写 SW=PLL 之后 SWS 不会自己变成 PLL），
    // 所以把"已经锁好"的状态预先摆在那儿，让 `zl_clock_init()` 的等待循环立刻通过。
    segs.push((RCC_CR, ((1u32 << 17) | (1u32 << 25)).to_le_bytes().to_vec()));
    segs.push((RCC_CFGR, 0x8u32.to_le_bytes().to_vec())); // SWS = PLL
    segs.push((GPIOA_IDR, idr.to_le_bytes().to_vec()));
    let refs: Vec<(u32, &[u8])> = segs.iter().map(|(a, b)| (*a, b.as_slice())).collect();
    let mut m = Machine::new(&refs);
    let entry = u32::from_le_bytes([elf[24], elf[25], elf[26], elf[27]]);
    m.setup(entry, &[], 0xFFFF_FFF0);
    let mut concl = String::new();
    let mut reached = false;
    for _ in 0..400_000u64 {
        if m.read_word_public(GPIOC_BSRR) != 0 {
            reached = true;
            break;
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
    if !reached && concl.is_empty() {
        concl = format!("跑了 {} 步仍未写 GPIOC->BSRR", m.steps);
    }
    (
        m.read_word_public(GPIOC_BSRR),
        m.read_word_public(GPIOA_CRL),
        m.read_word_public(GPIOA_BSRR),
        concl,
    )
}

/// 从生成的 C 里把 `static const u8 <name>[] = { 1u, 2u, ... };` 的数字读出来。
///
/// 用解析而不是 `contains("1u")`：那种断言在**任何**数字里都能匹配到（S2 审计的教训）。
fn array_numbers(text: &str, name: &str) -> Vec<u32> {
    let head = format!("{name}[] = {{");
    let start = text
        .find(&head)
        .unwrap_or_else(|| panic!("生成的 C 里没有 {name} 数组：\n{text}"));
    let rest = &text[start + head.len()..];
    let end = rest.find("};").expect("数组应有结尾");
    // 去掉 `/* … */` 注释（元素后面跟着 `/* led */` 这类说明）
    let body = rest[..end].to_string();
    let mut body = body;
    while let Some(a) = body.find("/*") {
        if let Some(b) = body[a..].find("*/") {
            body.replace_range(a..a + b + 2, " ");
        } else {
            break;
        }
    }
    let mut out = Vec::new();
    for item in body.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let num: String = item.chars().take_while(|c| c.is_ascii_digit()).collect();
        out.push(num.parse().expect("数组元素应是数字"));
    }
    out
}

/// **真跑**：同一份固件、只改模拟输入寄存器的位，`is_low()` 的结果必须跟着变。
#[test]
fn input_register_value_changes_what_the_firmware_writes() {
    let root = workspace_root();
    let dir = fixture(&root.join("target/zl-e2e/gpio-input"));
    let src = dir.join("main.zl");
    let (ok, log) = run(Command::new(env!("CARGO_BIN_EXE_zl")).args([
        "build",
        "--rebuild",
        "--target",
        "thumbv7m-none-eabi",
        src.to_str().expect("路径"),
    ]));
    assert!(ok, "夹具应能构建到真机档：{log}");

    let elf_path = root.join("target/zl-build/thumbv7m-debug-gpio-input-main/app.elf");
    let elf =
        std::fs::read(&elf_path).unwrap_or_else(|e| panic!("读 {} 失败：{e}", elf_path.display()));

    // 输入脚被按键**拉低**（上拉电阻 + 按键接地）：is_low() 为真 ⇒ led.high()
    // led1 在 PC13 且 active_low ⇒ 逻辑"亮"= 引脚低 ⇒ BSRR 写的是**清位**（高 16 位）
    let (bsrr_low, crl_low, bsrr_a_low, concl_low) = run_firmware(&elf, 0);
    // 输入脚**浮空/被拉高**：is_low() 为假 ⇒ led.low()
    let (bsrr_high, _crl_high, _bsrr_a_high, concl_high) = run_firmware(&elf, 1);

    // ① 引脚配置真的做了：PA0 的 4 位 = 0b1000（上/下拉输入），BSRR 写"置位"选上拉。
    //    修之前 PA0 被配成推挽输出（4 位 = 0b0010），这一条就会红。
    assert_eq!(
        crl_low & 0xF,
        0x8,
        "PA0（btn1，Gpio.InputPullUp）应配成上/下拉输入（CNF=10,MODE=00 ⇒ 0b1000），\
         实际 CRL={crl_low:#010x}（解释器结论：{concl_low}）"
    );
    assert_eq!(
        bsrr_a_low & 0xFFFF,
        1u32 << 0,
        "上拉要由 ODR 位选：BSRR 应写 PA0 的置位（1<<0），实际 {bsrr_a_low:#010x}"
    );

    // ② **结果随输入变化**：这是这条测试的核心。
    assert_ne!(
        bsrr_low, bsrr_high,
        "输入寄存器从低改成高之后，固件写出的 GPIOC->BSRR 没变（{bsrr_low:#010x}）——\
         说明 is_low() 读的不是输入寄存器（S28 的原始症状）。解释器结论：低={concl_low} / 高={concl_high}"
    );
    assert_eq!(
        bsrr_low,
        1u32 << 29,
        "输入为低（按键按下）⇒ is_low() 为真 ⇒ led 亮 ⇒ active_low 引脚写低 ⇒ \
         GPIOC->BSRR = 1<<(13+16)；实际 {bsrr_low:#010x}（低跑：{concl_low}）"
    );
    assert_eq!(
        bsrr_high,
        1u32 << 13,
        "输入为高（按键松开）⇒ is_low() 为假 ⇒ led 灭 ⇒ 引脚写高 ⇒ GPIOC->BSRR = 1<<13；\
         实际 {bsrr_high:#010x}（高跑：{concl_high}）"
    );
}

/// 生成物侧：`is_low()` 必须落到**读输入**的调用，且不再出现"上次写入值"。
#[test]
fn emitted_c_reads_the_input_data_register() {
    let root = workspace_root();
    let dir = fixture(&root.join("target/zl-e2e/gpio-input-emit"));
    let src = dir.join("main.zl");
    let c_path = dir.join("main.c");
    let (ok, log) = run(Command::new(env!("CARGO_BIN_EXE_zl")).args([
        "build",
        "--rebuild",
        "--target",
        "thumbv7m-none-eabi",
        "--emit-c",
        c_path.to_str().expect("路径"),
        src.to_str().expect("路径"),
    ]));
    assert!(ok, "应能生成 C：{log}");
    let text = std::fs::read_to_string(&c_path).expect("读 main.c");

    // `is_low()` → `!zl_gpio_read(...)`：读的是引脚下层，而不是"上次写入值"
    assert!(
        text.contains("!zl_gpio_read(ZL_PERIPH_btn)"),
        "`is_low()` 应生成 `!zl_gpio_read(ZL_PERIPH_btn)`：\n{text}"
    );
    // 生成的 `is_high/is_low` 调用里**不许**再出现上次写入值
    assert!(
        !text.contains("!zl_gpio_last_write(ZL_PERIPH_btn)"),
        "`is_low()` 还在读『上次写入值』：\n{text}"
    );
    // 引脚按种类配置：输入脚走 `zl_gpio_init_input_pin` + 上拉档（spec/stdlib.json 的 pinRoles）
    assert!(
        text.contains("zl_gpio_init_input_pin(zl_pins[i].port, zl_pins[i].bit, zl_pin_pull[i])"),
        "启动时应按种类配置输入脚：\n{text}"
    );
    // 上拉档是数据（来自 spec/stdlib.json 的 pinRoles），所以**解析出来比一比**，
    // 而不是找一句长得像的文本
    let pull = array_numbers(&text, "zl_pin_pull");
    assert_eq!(
        pull,
        vec![0, 1],
        "输入脚的上拉档应是 [led=0（输出，不参与）, btn=1=ZL_PULL_UP]：{pull:?}\n{text}"
    );
    // 读钩子要装
    assert!(
        text.contains("zl_rt_set_gpio_read_hook(zl_gpio_read_hook_fn)"),
        "启动时应装 GPIO 读钩子：\n{text}"
    );
    // 输入脚不再被当成输出配：`btn` 的 kind flag 是输入位（16），不是输出位（1）
    let flags = array_numbers(&text, "zl_kind_flags");
    assert_eq!(
        flags,
        vec![1, 16],
        "kind flag 应是 [led=1=ZL_KIND_GPIO_OUT, btn=16=ZL_KIND_GPIO_IN]：{flags:?}\n{text}"
    );
}

/// 下拉输入：`Gpio.InputPullDown` 要真的走到"下拉"档（`zl_pin_pull[]` 里是 2 = `ZL_PULL_DOWN`），
/// 且 F103 的驱动按 RM0008 表 20 用 **ODR=0** 表达下拉（`registers.c` 的 else 支）。
///
/// 为什么要有这一条：`Gpio.InputPullDown` 是 2026-10-30 才进 `spec/stdlib.json` 的种类；
/// F103 芯片包的能力表也同时补了 `Gpio.InputPullDown` —— 若两者缺一，这个夹具体**构不出来**
/// （HIR 的 E9010 能力不符 或 periph 种类不认识），所以"能构建"本身就是一层断言。
#[test]
fn pull_down_input_selects_the_down_pull_role() {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/gpio-input-pulldown");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/gpio-input-pulldown\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"下拉输入夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写夹具清单");
    let src = dir.join("main.zl");
    std::fs::write(
        &src,
        "import \"st/stm32f103c8t6\" as chip\n\n\
         periph btn: Gpio.InputPullDown on chip.pa0\n\n\
         state S = {\n  n: u32 = 0\n}\n\n\
         fn main() {\n  if btn.is_low() {\n    state.n = 1u32\n  }\n}\n\n\
         every 100ms {\n  if btn.is_high() {\n    state.n = 2u32\n  }\n}\n",
    )
    .expect("写夹具源文件");
    let c_path = dir.join("main.c");
    let (ok, log) = run(Command::new(env!("CARGO_BIN_EXE_zl")).args([
        "build",
        "--rebuild",
        "--target",
        "thumbv7m-none-eabi",
        "--emit-c",
        c_path.to_str().expect("路径"),
        src.to_str().expect("路径"),
    ]));
    assert!(
        ok,
        "带 `Gpio.InputPullDown` 的夹具应能构建（能力表 + 种类都要在）：{log}"
    );
    let text = std::fs::read_to_string(&c_path).expect("读 main.c");
    // `zl_pin_pull[]` 的数值来自 spec/stdlib.json 的 pinRoles：down = 2（zl_rt.h 的 ZL_PULL_DOWN）
    let pull = array_numbers(&text, "zl_pin_pull");
    assert_eq!(pull.len(), 1, "夹具只有一个引脚：{pull:?}");
    assert_eq!(
        pull[0], 2,
        "`Gpio.InputPullDown` 的 pull 档应是 2（ZL_PULL_DOWN）：{pull:?}"
    );
    // 输入脚仍走统一的输入初始化（F103 里再按 ODR 选上/下拉）
    assert!(
        text.contains("zl_gpio_init_input_pin(zl_pins[i].port, zl_pins[i].bit, zl_pin_pull[i])"),
        "启动时应按种类配置输入脚：\n{text}"
    );
}

/// 下拉输入的第二个芯片：**GD32VF103CBT6**（UM Rev1.5 §7.1 p.101 ＋ §7.5.1 p.111–113，
/// 每根 GPIO 都能作为输入、CTL=10 时由 OCTL 选上/下拉）。这条同时证明"能力表 + 生成物"在
/// **另一个后端（rv32imac 真机档）** 上也成立。
#[test]
fn pull_down_input_builds_for_gd32vf103() {
    let clang = ["/opt/homebrew/opt/llvm/bin/clang", "clang", "cc"]
        .into_iter()
        .find(|c| {
            Command::new(c)
                .args([
                    "-target",
                    "riscv32-unknown-none-elf",
                    "-march=rv32imac",
                    "-mabi=ilp32",
                    "--version",
                ])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        });
    let Some(clang) = clang else {
        eprintln!("跳过：本机没有能编 rv32imac 的 clang");
        return;
    };
    let root = workspace_root();
    let dir = root.join("target/zl-e2e/gpio-input-pulldown-rv");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/gpio-input-pulldown-rv\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"下拉输入夹具（RISC-V）\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"gigadevice/gd32vf103cbt6\" = {{ path = \"{}\" }}\n\
             \"gigadevice/gd32vf103cbt6_core\" = {{ path = \"{}\" }}\n",
            root.join("packages/chip/gigadevice/gd32vf103cbt6").display(),
            root.join("packages/board/gigadevice/gd32vf103cbt6_core").display()
        ),
    )
    .expect("写夹具清单");
    let src = dir.join("main.zl");
    std::fs::write(
        &src,
        // 板级包只给 `[clock]`（8 MHz 晶振）；引脚由应用自己 `on chip.pXX`（见板级包 README）
        "import \"gigadevice/gd32vf103cbt6_core\" as board\n\
         import \"gigadevice/gd32vf103cbt6\" as chip\n\n\
         periph btn: Gpio.InputPullDown on chip.pa0\n\n\
         state S = {\n  n: u32 = 0\n}\n\n\
         fn main() {\n  if btn.is_high() {\n    state.n = 1u32\n  }\n}\n",
    )
    .expect("写夹具源文件");
    let c_path = dir.join("main.c");
    let (ok, log) = run(Command::new(env!("CARGO_BIN_EXE_zl"))
        .current_dir(&dir)
        .args([
            "build",
            "--rebuild",
            "--target",
            "zhul/rv32imac",
            "--cc",
            clang,
            "--emit-c",
            c_path.to_str().expect("路径"),
            "main.zl",
        ]));
    assert!(ok, "GD32VF103 的 `Gpio.InputPullDown` 应能构建：{log}");
    let text = std::fs::read_to_string(&c_path).expect("读 main.c");
    let pull = array_numbers(&text, "zl_pin_pull");
    assert_eq!(
        pull,
        vec![2],
        "GD32VF103 的 pull 档应是 ZL_PULL_DOWN=2：{pull:?}"
    );
    // 该芯片的驱动：输入模式 CTL=10，下拉 = OCTL 清位（BOP 高 16 位）
    let regs =
        std::fs::read_to_string(root.join("packages/chip/gigadevice/gd32vf103cbt6/registers.c"))
            .expect("读 registers.c");
    assert!(
        regs.contains("else {\n    g->BOP = (1u << (bit + 16u));"),
        "GD32VF103 的下拉应走 OCTL 清位（BOP 高 16 位）：registers.c 里没找到"
    );
}

/// 宿主档：没有输入引脚模型时**点名报错**，不许静默给一个与硬件无关的值。
#[test]
fn host_reports_an_error_instead_of_faking_the_level() {
    let root = workspace_root();
    let dir = fixture(&root.join("target/zl-e2e/gpio-input-host"));
    let src = dir.join("main.zl");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--run",
            "--ticks",
            "10",
            src.to_str().expect("路径"),
        ])
        // **X1**：cwd 是夹具自己的目录（产物落进 `<夹具>/target/zl-build/…`）。
        .current_dir(&dir)
        .output()
        .expect("运行 zl build --run");
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !out.status.success(),
        "宿主档读输入必须失败（点名报错），实际成功：{log}"
    );
    assert_eq!(
        out.status.code(),
        Some(3),
        "宿主档读输入应走 zl_panic（退出码 3）：{log}"
    );
    assert!(
        log.contains("宿主档没有输入引脚模型"),
        "失败原因要点名『宿主档没有输入引脚模型』：{log}"
    );
}
