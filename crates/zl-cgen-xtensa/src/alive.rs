//! **ESP8266 串口自证程序（手写，不经 MIR）**：往 UART0 反复打印 `ZL8266-ALIVE`。
//!
//! [`crate::blink`] 证明的是"编码器产出的字节能在 ROM 引导后跑起来"——但它唯一的
//! 输出是**板载 LED**，那是给眼睛看的，自动化验证拿不到。本模块补一个**能被读回来**的
//! 自证信号：把同一个链（机器码 → 镜像 → ROM 串口烧写 → ROM 引导）跑完后，芯片应当
//! 在 UART0 上每 ~14 ms 吐一行 `ZL8266-ALIVE`（真板实测：2 s 收到 145 行）。这与本仓库其它后端的
//! `UNO-ALIVE` / `C3-ALIVE` / `ZL-ALIVE` 是同一套路子（自证串口短语）。
//!
//! ## 寄存器（每条都有出处，仓库内可复核）
//!
//! | 事实 | 值 | 出处 |
//! | --- | --- | --- |
//! | UART0 基址 | `0x6000_0000` | RTOS SDK `esp8266-rtos-sdk-uart_register.h:24`（`REG_UART_BASE(i) = 0x60000000 + i*0xf00`） |
//! | TX FIFO 寄存器偏移 | `+0x0`（`UART_FIFO`） | 同上 `:27`（`UART_FIFO(i) = REG_UART_BASE(i) + 0x0`） |
//! | 该寄存器写、读**共用同一地址**；FIFO 长度 128 | `0x0 UART_FIFO` | TRM v1.7 **Appendix 3「UART Registers」，PDF p.109**（原文 "R/W share the same address"、"UART FIFO, length 128"） |
//! | 看门狗基址 | `0x6000_0900` | RTOS SDK `eagle_soc.h:161`（与 [`crate::blink`] 用的是同一条） |
//! | `WDT_CTL` 偏移 / 关它的写法 | `+0x0` 写 0 | `eagle_soc.h:163-174`（`WDT_CTL_EN_MASK = 0x1`） |
//!
//! **一次 32 位写往 FIFO 里塞几个字节**：TRM 那一页只说了"读写共用同一地址、FIFO 长 128"，
//! **没有**明确"每次写 1 字节"。所以这一条本模块**不写成芯片事实**，而是把程序做成
//! "每写一次就等一会儿"的形状，并且在真板上**用输出验证**：
//! 2025-10-23 ESP-12E 实测打印出干净的 `ZL8266-ALIVE`（13 字节/次写 1 字节，
//! 见 `zl-esp-rom` 的 `esp8266_uart_alive` 示例输出）⇒ 一次 32 位写 = **1 字节**。
//! 若哪天换了块板子、输出变成 `Z\0\0\0L…`，那就是"一次写 4 字节"，程序本身不用改。
//!
//! ## 为什么每字符之间要 `call0 delay`
//!
//! FIFO 只有 128 字节深，而 UART 按 baud 往外挪一个字节要 ~134 µs（74880 8N1）。
//! 若一口气把整行塞进去再立刻塞下一行，几十毫秒内就会灌满 FIFO。每字符之间空
//! ~0.5 ms（100 × 100 轮软件循环；真板实测 ~1 ms）就够了，也让"写得太快→丢字节"这种错误**不会**
//! 伪装成"协议不对"。
//!
//! ## 附加自证：`gpio_readback_program()`（没有 LED 的板子怎么验点灯循环）
//!
//! ESP-12E 有些批次**板上没有 LED**（本机这块就是：`esp8266_blink` 烧进去没人能看出闪不闪）。
//! 于是补一条**不需要眼睛**的等价证据：把点灯循环里那两条写操作（`GPIO_OUT_W1TS` /
//! `GPIO_OUT_W1TC`）**照做一遍**，再把 `GPIO_OUT` 寄存器读回来相减 —— 若"置位后 − 清零后"
//! 正好等于 `1 << 2`，说明这两条写**真的落进了 GPIO 输出锁存器**（而不只是"发出去了"）。
//!
//! | 事实 | 值 | 出处 |
//! | --- | --- | --- |
//! | `GPIO_OUT` 地址 / 位含义 | `0x6000_0300 + 0x0`，`GPIO_OUT_DATA[15:0]` = "The output value when the GPIO pin is set as output." | TRM v1.7 Appendix 1，**PDF p.107**（`GPIO_OUT` 那一行，`R/W`）|
//! | `GPIO_ENABLE_W1TS` | `+0x10`（写 1 置输出使能）| 同上（`0x60000310`）|
//! | `GPIO_OUT_W1TS` / `W1TC` | `+0x4` / `+0x8`（写 1 置位 / 清零）| 同上 |
//!
//! 串口上看到的是**每个循环一个字符**：`1` = 读回验证通过（正好翻 `bit2`），
//! `?` = 差值不对（写没落地，或别的位也在动）。所以"全 `1`"就是这个循环的正确性证据。
//! **仍然不证明引脚上的电压**（那要 LED/示波器）；它证明的是寄存器层面的事实。
//!
//! ## 波特率：**不设**，就吃 ROM 留下的那一个
//!
//! ROM 引导打印横幅用的是 **74880**（26 MHz 晶振 ÷ 那个分频；真板上
//! `ets Jan  8 2013,rst cause:2, boot mode:(3,7)` 正是在 74880 读到的）。
//! 本模块**不写 `UART_CLKDIV`**：写它需要"ROM 引导后 CPU 实际跑多少 MHz"与分频公式
//! 两件事都对——那两条本仓库都还没有真板证据。所以采取更保守的做法：**沿用 ROM 配置**，
//! 采集端按 74880 读。读不到再说分频，不猜。

use crate::Image;
use crate::encode::{Assembler, Instr};
use crate::isa::EncodeError;

/// IRAM 起始（`chip.toml` 的 `[xtensa.mem] iram_origin`，出处 SDK `eagle_soc.h:216-217`）。
pub const IRAM_ORIGIN: u32 = 0x4010_0000;

/// UART0 基址（`esp8266-rtos-sdk-uart_register.h:24`）。
pub const UART0_BASE: u32 = 0x6000_0000;

/// 看门狗基址（`eagle_soc.h:161`）。
pub const WDT_BASE: u32 = 0x6000_0900;

/// `UART_FIFO` 在 UART0 里的偏移（`esp8266-rtos-sdk-uart_register.h:27`）。
pub const UART_FIFO_OFFSET: i16 = 0x000;

/// `WDT_CTL` 在 WDT 里的偏移；写 0 清使能位（`eagle_soc.h:163-174`）。
pub const WDT_CTL_OFFSET: i16 = 0x000;

/// 自证短语。**不带 `\r\n` 之外的格式**：采集端只找这个子串。
pub const ALIVE_TEXT: &[u8] = b"ZL8266-ALIVE\r\n";

/// 常量池的 2 个字：UART0 基址、WDT 基址。
pub fn literal_pool() -> [u32; 2] {
    [UART0_BASE, WDT_BASE]
}

/// 常量池的字节（小端 32 位，与 `L32R` 取字一致）。
pub fn literal_pool_bytes() -> Vec<u8> {
    let mut out = Vec::with_capacity(POOL_LEN as usize);
    for word in literal_pool() {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out
}

/// 常量池字节数：代码从 `origin + POOL_LEN` 开始。
pub const POOL_LEN: u32 = 8;

/// 入口：常量池之后的第一条指令（4 字节对齐）。
pub const fn entry_point() -> u32 {
    IRAM_ORIGIN + POOL_LEN
}

/// 池里第 `index` 个字的虚拟地址（`l32r` 的目标，必须在代码的低地址侧）。
pub const fn literal_addr(index: u32) -> u32 {
    IRAM_ORIGIN + index * 4
}

/// 寄存器分配（与 [`crate::blink`] 的约定一致：`a2`/`a3`/`a4`/`a5` 做数据，`a6` 做 WDT）。
mod regs {
    /// 要写出去的字节。
    pub const BYTE: u8 = 2;
    /// UART0 FIFO 的地址。
    pub const UART: u8 = 3;
    /// 延时外层计数。
    pub const OUTER: u8 = 4;
    /// 延时内层计数。
    pub const INNER: u8 = 5;
    /// WDT 基址。
    pub const WDT: u8 = 6;
    /// 零值（关看门狗用）。
    pub const ZERO: u8 = 7;
}

/// 生成自证程序的机器码（常量池 ＋ 代码，都在 `0x4010_0000` 起的 IRAM 里）。
///
/// 返回的 [`Image::origin`] 是 [`IRAM_ORIGIN`]；`code` 长度已补到 4 的倍数
/// （段长必须是 4 的倍数，见 `zl-esp-image` 的 ESP8266 打包器）。
pub fn alive_program() -> Result<Image, EncodeError> {
    let mut a = Assembler::new(entry_point());
    // ── 常量池 → 寄存器（RM p.382：池在低地址，偏移为负）──
    a.emit(Instr::L32r {
        at: regs::UART,
        target: literal_addr(0).into(),
    })?;
    a.emit(Instr::L32r {
        at: regs::WDT,
        target: literal_addr(1).into(),
    })?;
    // ── 关看门狗：WDT_CTL = 0（eagle_soc.h:163-174）──
    a.emit(Instr::Movi {
        at: regs::ZERO,
        imm: 0,
    })?;
    a.emit(Instr::S32i {
        at: regs::ZERO,
        as_: regs::WDT,
        offset: WDT_CTL_OFFSET,
    })?;
    // ── 主循环：整行逐字节写进 TX FIFO，每字节之间等一会儿 ──
    a.label("loop");
    for byte in ALIVE_TEXT {
        a.emit(Instr::Movi {
            at: regs::BYTE,
            imm: i32::from(*byte),
        })?;
        a.emit(Instr::S32i {
            at: regs::BYTE,
            as_: regs::UART,
            offset: UART_FIFO_OFFSET,
        })?;
        a.emit(Instr::Call0 {
            target: "delay".into(),
        })?;
    }
    a.emit(Instr::J {
        target: "loop".into(),
    })?;
    // `call0` 的目标必须 4 字节对齐（RM p.297）。
    a.align4()?;
    a.label("delay");
    a.emit(Instr::Movi {
        at: regs::OUTER,
        imm: 100,
    })?;
    a.label("outer");
    a.emit(Instr::Movi {
        at: regs::INNER,
        imm: 100,
    })?;
    a.label("inner");
    a.emit(Instr::Addi {
        at: regs::INNER,
        as_: regs::INNER,
        imm: -1,
    })?;
    a.emit(Instr::Bnez {
        as_: regs::INNER,
        target: "inner".into(),
    })?;
    a.emit(Instr::Addi {
        at: regs::OUTER,
        as_: regs::OUTER,
        imm: -1,
    })?;
    a.emit(Instr::Bnez {
        as_: regs::OUTER,
        target: "outer".into(),
    })?;
    a.emit(Instr::Ret)?;
    let code = a.finish()?;

    let mut bytes = literal_pool_bytes();
    bytes.extend_from_slice(&code.code);
    while bytes.len() % 4 != 0 {
        bytes.push(0x00);
    }
    Ok(Image {
        origin: IRAM_ORIGIN,
        code: bytes,
    })
}

// ───────────── 附加自证：点灯循环的寄存器读回 ─────────────

/// GPIO 基址（TRM v1.7 Appendix 1，PDF p.107：`GPIO_OUT` 在 `0x60000300`）。
pub const GPIO_BASE: u32 = 0x6000_0300;

/// `GPIO_OUT` 偏移（PDF p.107：`GPIO_OUT_DATA[15:0]` = 引脚输出值，**可读**）。
pub const GPIO_OUT_OFFSET: i16 = 0x00;

/// `GPIO_OUT_W1TS` 偏移（PDF p.107，地址 `0x60000304`）。
pub const GPIO_OUT_W1TS_OFFSET: i16 = 0x04;

/// `GPIO_OUT_W1TC` 偏移（PDF p.107，地址 `0x60000308`）。
pub const GPIO_OUT_W1TC_OFFSET: i16 = 0x08;

/// `GPIO_IN` 偏移（TRM v1.7 Appendix 1，**PDF p.107**：`GPIO_IN` 行，
/// `0x6000_0318`，`GPIO_IN_DATA[15:0]` = "The input value when the GPIO pin is set as input."）。
pub const GPIO_IN_OFFSET: i16 = 0x18;

/// `GPIO_ENABLE_W1TS` 偏移（PDF p.107，地址 `0x60000310`）。
pub const GPIO_ENABLE_W1TS_OFFSET: i16 = 0x10;

/// 点灯程序用的就是 `1 << 2`（GPIO2；位号 = 引脚号，见 [`crate::blink`]）。
pub const GPIO2_MASK: u32 = 1 << 2;

/// 读回程序置位时的常量池：`[GPIO 基址, UART0, WDT, 4]`（4 = `GPIO2_MASK`）。
pub fn readback_literal_pool() -> [u32; 4] {
    [GPIO_BASE, UART0_BASE, WDT_BASE, GPIO2_MASK]
}

/// 读回程序的常量池字节（入口 = `origin + 16`）。
pub fn readback_pool_bytes() -> Vec<u8> {
    let mut out = Vec::with_capacity(READBACK_POOL_LEN as usize);
    for word in readback_literal_pool() {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out
}

/// 读回程序的常量池长度。
pub const READBACK_POOL_LEN: u32 = 16;

/// 读回程序的入口。
pub const fn readback_entry_point() -> u32 {
    IRAM_ORIGIN + READBACK_POOL_LEN
}

/// 读回程序通过时每轮打印的字节：`b"1"`。
pub const READBACK_OK_BYTE: u8 = b'1';

/// 读回程序失败时每轮打印的字节：`b"?"`。
pub const READBACK_BAD_BYTE: u8 = b'?';

/// 生成**GPIO 寄存器读回自证**程序：每轮"置位 bit2 → 读 `GPIO_OUT` → 清零 bit2 →
/// 再读 `GPIO_OUT` → 差值必须正好是 `1<<2`"，然后打一个 `1`（通过）或 `?`（不通过）。
///
/// 这条程序存在的理由见模块头：本机这块 ESP-12E **没有 LED**，"闪不闪"用眼睛验不了；
/// 那就验"那两条写有没有落进 GPIO 输出锁存器"。
pub fn gpio_readback_program() -> Result<Image, EncodeError> {
    // 寄存器分配（复用 [`alive_program`] 的约定）：a2 字节、a3 GPIO、a4 MASK、
    // a5/a6 两次读回、a7 差值、a9 UART、a10 WDT、a8/a11 延时计数。
    const GPIO: u8 = 3;
    const MASK: u8 = 4;
    const SET_READ: u8 = 5;
    const CLR_READ: u8 = 6;
    const DELTA: u8 = 7;
    const OUTER: u8 = 8;
    const UART: u8 = 9;
    const WDT: u8 = 10;
    const INNER: u8 = 11;

    let mut a = Assembler::new(readback_entry_point());
    for (reg, idx) in [(GPIO, 0u32), (UART, 1), (WDT, 2), (MASK, 3)] {
        a.emit(Instr::L32r {
            at: reg,
            target: literal_addr(idx).into(),
        })?;
    }
    // 关看门狗（`eagle_soc.h:161-174`，与 blink 同一条事实）
    a.emit(Instr::Movi {
        at: regs::ZERO,
        imm: 0,
    })?;
    a.emit(Instr::S32i {
        at: regs::ZERO,
        as_: WDT,
        offset: WDT_CTL_OFFSET,
    })?;
    // GPIO2 设为输出（`GPIO_ENABLE_W1TS`）
    a.emit(Instr::S32i {
        at: MASK,
        as_: GPIO,
        offset: GPIO_ENABLE_W1TS_OFFSET,
    })?;
    a.label("loop");
    // 置位 bit2 → 读回
    a.emit(Instr::S32i {
        at: MASK,
        as_: GPIO,
        offset: GPIO_OUT_W1TS_OFFSET,
    })?;
    a.emit(Instr::L32i {
        at: SET_READ,
        as_: GPIO,
        offset: GPIO_OUT_OFFSET,
    })?;
    // 清零 bit2 → 读回
    a.emit(Instr::S32i {
        at: MASK,
        as_: GPIO,
        offset: GPIO_OUT_W1TC_OFFSET,
    })?;
    a.emit(Instr::L32i {
        at: CLR_READ,
        as_: GPIO,
        offset: GPIO_OUT_OFFSET,
    })?;
    // 差值 = 置位后 − 清零后；再减 MASK ⇒ 恰好翻 bit2 时为 0
    a.emit(Instr::Sub {
        ar: DELTA,
        as_: SET_READ,
        at: CLR_READ,
    })?;
    a.emit(Instr::Sub {
        ar: DELTA,
        as_: DELTA,
        at: MASK,
    })?;
    a.emit(Instr::Movi {
        at: regs::BYTE,
        imm: i32::from(READBACK_BAD_BYTE),
    })?;
    a.emit(Instr::Bnez {
        as_: DELTA,
        target: "emit".into(),
    })?;
    a.emit(Instr::Movi {
        at: regs::BYTE,
        imm: i32::from(READBACK_OK_BYTE),
    })?;
    a.label("emit");
    a.emit(Instr::S32i {
        at: regs::BYTE,
        as_: UART,
        offset: UART_FIFO_OFFSET,
    })?;
    a.emit(Instr::Call0 {
        target: "delay".into(),
    })?;
    a.emit(Instr::J {
        target: "loop".into(),
    })?;
    a.align4()?;
    a.label("delay");
    a.emit(Instr::Movi {
        at: OUTER,
        imm: 100,
    })?;
    a.label("outer");
    a.emit(Instr::Movi {
        at: INNER,
        imm: 100,
    })?;
    a.label("inner");
    a.emit(Instr::Addi {
        at: INNER,
        as_: INNER,
        imm: -1,
    })?;
    a.emit(Instr::Bnez {
        as_: INNER,
        target: "inner".into(),
    })?;
    a.emit(Instr::Addi {
        at: OUTER,
        as_: OUTER,
        imm: -1,
    })?;
    a.emit(Instr::Bnez {
        as_: OUTER,
        target: "outer".into(),
    })?;
    a.emit(Instr::Ret)?;
    let code = a.finish()?;

    let mut bytes = readback_pool_bytes();
    bytes.extend_from_slice(&code.code);
    while bytes.len() % 4 != 0 {
        bytes.push(0x00);
    }
    Ok(Image {
        origin: IRAM_ORIGIN,
        code: bytes,
    })
}

/// 生成**GPIO 输入读取自证**程序：每轮读 `GPIO_IN` 的 bit2（GPIO2），
/// 高电平打 `1`、低电平打 `0`，然后软件延时再循环。
///
/// 为什么需要它：`gpio_readback_program()` 只证明"输出锁存器的写能读回"；**输入方向**
/// （`GPIO_IN` 读回外部电平）此前没有任何产物覆盖。这条自证程序把输入读回变成串口上
/// 可断言的一串 `1`/`0`（仿真里由外部电路 → `GPIO_IN` 写回驱动，见 zhul-simulation 的 cosim）。
pub fn gpio_input_program() -> Result<Image, EncodeError> {
    // 寄存器分配（复用读回程序的约定）：a2 GPIO、a3 UART0、a4 MASK、a10 WDT，
    // a5 = GPIO_IN 原始值、a6 = 要打的字符、a8/a11 = 延时计数。
    const GPIO: u8 = 2;
    const UART: u8 = 3;
    const MASK: u8 = 4;
    const READ: u8 = 5;
    const BYTE: u8 = 6;
    const OUTER: u8 = 8;
    const WDT: u8 = 10;
    const INNER: u8 = 11;

    const INPUT_LOW_BYTE: u8 = b'0';
    const INPUT_HIGH_BYTE: u8 = b'1';

    let mut a = Assembler::new(readback_entry_point());
    for (reg, idx) in [(GPIO, 0u32), (UART, 1), (WDT, 2), (MASK, 3)] {
        a.emit(Instr::L32r {
            at: reg,
            target: literal_addr(idx).into(),
        })?;
    }
    // 关看门狗（与 alive/readback 同一条事实：`eagle_soc.h:161-174`）
    a.emit(Instr::Movi {
        at: regs::ZERO,
        imm: 0,
    })?;
    a.emit(Instr::S32i {
        at: regs::ZERO,
        as_: WDT,
        offset: WDT_CTL_OFFSET,
    })?;
    a.label("loop");
    a.emit(Instr::L32i {
        at: READ,
        as_: GPIO,
        offset: GPIO_IN_OFFSET,
    })?;
    a.emit(Instr::And {
        ar: READ,
        as_: READ,
        at: MASK,
    })?;
    a.emit(Instr::Movi {
        at: BYTE,
        imm: i32::from(INPUT_LOW_BYTE),
    })?;
    a.emit(Instr::Beqz {
        as_: READ,
        target: "emit".into(),
    })?;
    a.emit(Instr::Movi {
        at: BYTE,
        imm: i32::from(INPUT_HIGH_BYTE),
    })?;
    a.label("emit");
    a.emit(Instr::S32i {
        at: BYTE,
        as_: UART,
        offset: UART_FIFO_OFFSET,
    })?;
    a.emit(Instr::Call0 {
        target: "delay".into(),
    })?;
    a.emit(Instr::J {
        target: "loop".into(),
    })?;
    a.align4()?;
    a.label("delay");
    a.emit(Instr::Movi {
        at: OUTER,
        imm: 100,
    })?;
    a.label("outer");
    a.emit(Instr::Movi {
        at: INNER,
        imm: 100,
    })?;
    a.label("inner");
    a.emit(Instr::Addi {
        at: INNER,
        as_: INNER,
        imm: -1,
    })?;
    a.emit(Instr::Bnez {
        as_: INNER,
        target: "inner".into(),
    })?;
    a.emit(Instr::Addi {
        at: OUTER,
        as_: OUTER,
        imm: -1,
    })?;
    a.emit(Instr::Bnez {
        as_: OUTER,
        target: "outer".into(),
    })?;
    a.emit(Instr::Ret)?;
    let code = a.finish()?;
    let mut bytes = readback_pool_bytes();
    bytes.extend_from_slice(&code.code);
    while bytes.len() % 4 != 0 {
        bytes.push(0x00);
    }
    Ok(Image {
        origin: IRAM_ORIGIN,
        code: bytes,
    })
}

/// 输入读取自证程序作为**一个可装载段**。
pub fn gpio_input_segments() -> Result<Vec<(u32, Vec<u8>)>, EncodeError> {
    let image = gpio_input_program()?;
    Ok(vec![(image.origin, image.code)])
}

/// 读回程序作为**一个可装载段**。
pub fn gpio_readback_segments() -> Result<Vec<(u32, Vec<u8>)>, EncodeError> {
    let image = gpio_readback_program()?;
    Ok(vec![(image.origin, image.code)])
}

/// 自证程序作为**一个可装载段**（`(装载地址, 字节)`）。
pub fn alive_segments() -> Result<Vec<(u32, Vec<u8>)>, EncodeError> {
    let image = alive_program()?;
    Ok(vec![(image.origin, image.code)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **GPIO 输入自证程序**（task-292）：每轮 `l32i` 读 `GPIO_IN(+0x18)`、`and` 掩码 bit2，
    /// 高电平 `movi '1'`、低电平 `movi '0'`，再写 UART0 FIFO。
    ///
    /// 证据是**编码形状**：`l32i` 的基址/偏移、`and` 的三寄存器形式、两个 `movi` 立即数
    /// 与 `beqz` 跳转都必须出现（这是仿真侧 `03-esp8266-gpio-input.hex` 的源头）。
    #[test]
    fn gpio_input_program_reads_gpio_in_and_prints_level() {
        let img = gpio_input_program().expect("出机器码");
        assert_eq!(img.origin, IRAM_ORIGIN);
        assert_eq!(img.code.len() % 4, 0, "指令段按 4 字节对齐");
        // Xtensa 指令是 **3 字节小端**（24 位）；尾部补 0 对齐到 4 字节，按 3 字节切。
        let words: Vec<u32> = img.code[READBACK_POOL_LEN as usize..]
            .chunks(3)
            .filter(|c| c.len() == 3)
            .map(|c| u32::from(c[0]) | (u32::from(c[1]) << 8) | (u32::from(c[2]) << 16))
            .collect();
        let read = crate::isa::l32i(5, 2, GPIO_IN_OFFSET).expect("编码 GPIO_IN 读");
        assert!(
            words.contains(&read),
            "必须出现 `l32i a5, a2, +0x18`（读 GPIO_IN）"
        );
        let and = crate::isa::and(5, 5, 4);
        assert!(
            words.contains(&and),
            "必须出现 `and a5, a5, a4`（掩码 bit2）"
        );
        assert!(
            words.contains(&crate::isa::movi(6, i32::from(b'1')).unwrap()),
            "必须出现 `movi a6, '1'`"
        );
        assert!(
            words.contains(&crate::isa::movi(6, i32::from(b'0')).unwrap()),
            "必须出现 `movi a6, '0'`"
        );
    }

    #[test]
    fn entry_point_is_after_the_pool_and_aligned() {
        assert_eq!(POOL_LEN, 8);
        assert_eq!(entry_point(), IRAM_ORIGIN + 8);
        assert_eq!(entry_point() % 4, 0, "entry 必须 4 字节对齐");
        assert_eq!(literal_pool_bytes().len(), 8);
    }

    #[test]
    fn pool_holds_the_two_bases_little_endian() {
        let b = literal_pool_bytes();
        assert_eq!(&b[0..4], &[0x00, 0x00, 0x00, 0x60], "UART0 = 0x60000000");
        assert_eq!(&b[4..8], &[0x00, 0x09, 0x00, 0x60], "WDT = 0x60000900");
    }

    #[test]
    fn program_is_word_multiple_and_in_iram() {
        let img = alive_program().unwrap();
        assert_eq!(img.origin, IRAM_ORIGIN);
        assert_eq!(img.code.len() % 4, 0, "段长必须是 4 的倍数");
        // 一行 14 个字符 ×（movi＋s32i＋call0）= 42 条，加前后几条 ⇒ 一定 > 42 条。
        // 注意 `Image::code` 里含常量池，指令数要减掉池再除 3（`instructions()` 此时没意义）。
        let instructions = (img.code.len() - POOL_LEN as usize) / 3;
        assert!(
            instructions > 42,
            "只有 {instructions} 条指令，字符没写全？"
        );
        // 一个 0x400 块装得下（FLASH_WRITE_SIZE = 0x400）
        assert!(img.code.len() <= 0x400);
    }

    /// 每个字符都得出现一条 `movi a2, <char>`，**紧跟**一条 `s32i a2, a3, 0`
    /// （写 UART0 FIFO）。期望值直接用 [`crate::isa`] 的编码函数算 —— 单一真源，
    /// 不在测试里再手抄一遍位模式。
    #[test]
    fn every_char_of_the_sentinel_is_emitted() {
        let img = alive_program().unwrap();
        let words: Vec<u32> = img.code[POOL_LEN as usize..]
            .chunks_exact(3)
            .map(|c| u32::from(c[0]) | (u32::from(c[1]) << 8) | (u32::from(c[2]) << 16))
            .collect();
        let store = crate::isa::s32i(regs::BYTE, regs::UART, UART_FIFO_OFFSET).unwrap();
        for byte in ALIVE_TEXT {
            let load = crate::isa::movi(regs::BYTE, i32::from(*byte)).unwrap();
            let hit = words.windows(2).any(|w| w[0] == load && w[1] == store);
            assert!(
                hit,
                "字符 0x{byte:02X} 没有 `movi a2,…` ＋ `s32i a2,a3,0` 这一对"
            );
        }
    }

    /// 读回程序：池 16 B、入口 `origin+16`，段长 4 的倍数、一个 0x400 块装得下。
    #[test]
    fn gpio_readback_program_shape() {
        let img = gpio_readback_program().unwrap();
        assert_eq!(img.origin, IRAM_ORIGIN);
        assert_eq!(readback_entry_point(), IRAM_ORIGIN + 16);
        assert_eq!(readback_entry_point() % 4, 0);
        assert_eq!(readback_pool_bytes().len(), 16);
        assert_eq!(img.code.len() % 4, 0);
        assert!(img.code.len() <= 0x400);
    }

    /// 读回程序必须**同时**含两条 `s32i`（置位/清零）、两条 `l32i`（读回 `GPIO_OUT`）、
    /// 一条 `sub`（求差），并且把 `'1'` 与 `'?'` 两个字节都编出来 —— 逐条按 `isa` 的单源编码核对。
    #[test]
    fn gpio_readback_program_reads_back_the_output_latch() {
        let img = gpio_readback_program().unwrap();
        let words: Vec<u32> = img.code[READBACK_POOL_LEN as usize..]
            .chunks_exact(3)
            .map(|c| u32::from(c[0]) | (u32::from(c[1]) << 8) | (u32::from(c[2]) << 16))
            .collect();
        let w1ts = crate::isa::s32i(4, 3, GPIO_OUT_W1TS_OFFSET).unwrap();
        let w1tc = crate::isa::s32i(4, 3, GPIO_OUT_W1TC_OFFSET).unwrap();
        let read = crate::isa::l32i(5, 3, GPIO_OUT_OFFSET).unwrap();
        let read2 = crate::isa::l32i(6, 3, GPIO_OUT_OFFSET).unwrap();
        let enable = crate::isa::s32i(4, 3, GPIO_ENABLE_W1TS_OFFSET).unwrap();
        for (want, why) in [
            (enable, "GPIO_ENABLE_W1TS 没写"),
            (w1ts, "GPIO_OUT_W1TS 没写"),
            (w1tc, "GPIO_OUT_W1TC 没写"),
            (read, "第一次读回 GPIO_OUT 没读"),
            (read2, "第二次读回 GPIO_OUT 没读"),
            (
                crate::isa::movi(2, i32::from(READBACK_OK_BYTE)).unwrap(),
                "通过字符 '1' 没编出来",
            ),
            (
                crate::isa::movi(2, i32::from(READBACK_BAD_BYTE)).unwrap(),
                "失败字符 '?' 没编出来",
            ),
        ] {
            assert!(words.contains(&want), "{why}");
        }
        // 池里的 GPIO 基址 / 位掩码
        assert_eq!(&readback_pool_bytes()[0..4], &GPIO_BASE.to_le_bytes());
        assert_eq!(&readback_pool_bytes()[12..16], &GPIO2_MASK.to_le_bytes());
    }

    /// 读回程序的段包装。
    #[test]
    fn gpio_readback_segments_wrap_one_segment() {
        let segs = gpio_readback_segments().unwrap();
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].0, IRAM_ORIGIN);
        assert!(!segs[0].1.is_empty());
    }

    #[test]
    fn segments_wrap_the_single_iram_segment() {
        let segs = alive_segments().unwrap();
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].0, IRAM_ORIGIN);
        assert!(!segs[0].1.is_empty());
    }
}
