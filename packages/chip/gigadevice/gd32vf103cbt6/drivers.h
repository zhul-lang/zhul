/* gigadevice/gd32vf103cbt6 驱动行为（**手写**；寄存器映射见生成的 registers.h）
 *
 * 分工（与 st/stm32f103c8t6 同一套）：
 *   registers.h —— 外设/寄存器映射、基址、端口编号、时钟使能位（`zl svd` 生成物，勿手改）
 *   drivers.h   —— 运行时挂钩与驱动函数原型（手写）
 *   registers.c —— 驱动实现（手写：时钟树、系统时基、临界区、复位、trap 分发、GPIO）
 *
 * **本包接管**节拍 / 临界区 / 复位 / trap —— RISC-V 上这四个挂钩**必须**由芯片包给：
 * `zl_rt_bare.c` 里那几份"默认实现"是 **Arm 专属**的（SysTick 在 `0xE000E010`、
 * 临界区是 `cpsid i`、复位是 `0xE000ED0C` 的 AIRCR），照抄到 RISC-V 上就是
 * 「编得过、上板写坏外设 / 中断永远不来」；而 `zl_chip_trap_handler` **连默认实现都没有**
 * （启动文件只声明、不定义），缺了就是链接期点名缺符号。
 *
 * 事实来源（寄存器名/偏移优先来自生成的 `registers.h`；SVD 里没有的部分逐条点名厂商原文）：
 *
 *   - **ECLIC**（`ZL_ECLIC`，基址 `0xD2000000`）：`vendor/GD32VF103.svd` 的 ECLIC 段
 *     （`CLICCFG@0x0`、`CLICINFO@0x4`、`MTH@0xB`、`CLICINTIP_x@0x1000+4x`、
 *     `CLICINTIE_x@+1`、`CLICINTATTR_x@+2`（bit0 = SHV、bit1..2 = TRIG）、`CLICINTCTL_x@+3`）。
 *   - **CLIC 模式与 mcause**：RISC-V CLIC 规范（`riscv-fast-interrupt/clic.adoc`）：
 *     `mtvec.MODE = 3` 才是 CLIC 模式；CLIC 模式下取 trap 时
 *     `mcause[XLEN-1] = 1`（中断）、`mcause[11:0] = 中断号`。
 *   - **SysTimer（核内机器定时器；SVD 里没有这个外设 —— 点名缺出处）**：厂商固件库
 *     `Firmware/RISCV/drivers/n200_timer.h`
 *     （`TIMER_CTRL_ADDR 0xd1000000`、`TIMER_MTIME 0x0`、`TIMER_MTIMECMP 0x8`、
 *     `TIMER_MSIP 0xFFC`、**`TIMER_FREQ = SystemCoreClock/4`**）；
 *     同一仓库的 `Examples/…/systick.c` 用 `SystemCoreClock/4000*count` 等 1ms × count
 *     ⇒ 与"计数频率 = 核心时钟 / 4"一致。`MTIMECTL`（`0xFF8`）与软件复位密钥
 *     （`MSFTRST@0xFF0` = `0x80000A5F`）来自 NMSIS `core_feature_timer.h`。
 *   - **厂商启动/中断序列**（同一仓库）：`env_Eclipse/start.S`（`mtvt2 = irq_entry|1`、
 *     `mtvec = trap_entry`）、`drivers/n200_func.c` 的 `eclic_mode_enable()`
 *     （`mtvec = (mtvec & ~0x3F) | 3`）、`eclic_init()`（`CLICCFG = 0`、`MTH = 0`）、
 *     `eclic_enable_interrupt()`（IE 写 1）、`eclic_set_nlbits()`（`ECLIC_GROUP_LEVEL3_PRIO1 = 3`）、
 *     `n200_eclic.h`（`ECLICINTCTLBITS 4`）、`env_Eclipse/entry.S`
 *     （CLIC 模式入口必须 **64 字节对齐** `.align 6`）。
 *   - **中断号**：厂商 `gd32vf103.h` 的 `IRQn_Type`（`WWDGT_IRQn = 19` … `TIMER0_UP_IRQn = 44`）
 *     与 NMSIS `core_feature_eclic.h` 的核内部号（`SysTimerSW_IRQn = 3`、`SysTimer_IRQn = 7`）
 *     —— 0..18 是核内部，19 起是外设。本包 `interrupts.h`（SVD 生成）里的号与之一致；
 *     `WWDGT` 那一格 SVD 写成 0，生成器按厂商 `WWDGT_IRQn = 19` 更正（`SVD_ERRATA`，
 *     生成物里有带出处的注释；见 SOURCE）。
 *   - **RCU（时钟）**：`RCU_CTL_HXTALEN BIT(16)` / `RCU_CTL_HXTALSTB BIT(17)`、
 *     `RCU_CKSYSSRC_HXTAL = CFG0_SCS(1)`、`RCU_SCSS_HXTAL = CFG0_SCSS(1)`
 *     （厂商 `Firmware/GD32VF103_standard_peripheral/Include/gd32vf103_rcu.h`；
 *     位偏移与 `registers.h` 里 `ZL_RCU->CTL/CFG0` 的字段表一致）。
 *   - **IRC8M（HSI）回退**：GD32VF103 User Manual Rev1.5 —— §5.2.3 p.65（IRC8M 是 8 MHz、
 *     上电默认时钟源）、p.66（复位后 CK_SYS = IRC8M；改 SCS 后要等目标稳定）、
 *     §5.3.1 p.68（RCU_CTL 复位值 `0x0000xx83` ⇒ IRC8MEN/IRC8MSTB 复位为 1）、
 *     p.70（`IRC8MEN = bit0`、`IRC8MSTB = bit1`）、§5.3.2 p.73（`SCS`/`SCSS`：
 *     00 IRC8M / 01 HXTAL / 10 PLL，「software should read SCSS to confirm whether the
 *     switching is complete」）。`zl_chip_clock_init` 先试 HXTAL，超时则切 IRC8M，
 *     两路都失败才 `zl_panic`；用的是哪一路可从 `zl_chip_clock_source()` 读到（不 printf）。
 *     注意：没人调用这个 accessor 时它会被 `--gc-sections` 回收 —— 最终产物里能直接看的
 *     是 `registers.c` 的 1 字节静态符号 `zl_gd32_clock_source`（调试器可读）。
 *   - **USART0（2026-10-19 补，见 §3）**：GD32VF103 User Manual Rev1.5 —— §16.4 p.324
 *     （USART0 基址 `0x4001 3800`）、§16.4.1 p.324-326（`STAT`：TBE=bit7、TC=bit6、
 *     RBNE=bit5、ORERR=bit3、NERR=bit2、FERR=bit1、PERR=bit0，复位值 `0x0000 00C0`）、
 *     §16.4.2 p.326（`DATA[8:0]`）、§16.4.3 p.326-327（`BAUD`：INTDIV[15:4] +
 *     FRADIV[3:0]，且 **UEN=1 时不许写**）、§16.4.4 p.327-329（`CTL0`：UEN=bit13、
 *     WL=bit12、PCEN=bit10、TEN=bit3、REN=bit2）、§16.4.5 p.329（`CTL1`：STB[13:12]）、
 *     §16.3.2 p.312（`USARTDIV = UCLK/(16×Baud)` 与 12 位整数 + 4 位小数的编码/进位）、
 *     §5.3.7 p.82（`RCU_APB2EN` @0x18 的 USART0EN = **bit14**）、Figure 5-2 p.63
 *     （APB2 预分频复位 /1 ⇒ PCLK2 = CK_AHB = CK_SYS）。
 *     引脚：**PA9 = USART0_TX、PA10 = USART0_RX**（UM Table 7-6 p.108 的
 *     `USART0_REMAP = 0`；Datasheet Rev2.3 Table 2-6 印刷 p.30 的 LQFP48 第 30/31 脚）。
 *     GPIO 复用推挽/浮空输入的 4 位编码见 §7.5.1 p.111-113（MD[1:0] + CTL[1:0]：
 *     输出 50MHz + AFIO 推挽 = `0b1011`、输入浮空 = `0b0100`）。
 *
 * **已实现**：GPIO、上面这些运行时挂钩、**USART0（轮询档，8N1）**。
 * `Adc` / `Pwm` / `Timer.Capture` / `Uart` 的其余能力（RX 之外的 `Spi` / `I2c` 等）仍未实现
 * —— 用到就是链接期缺符号，不会静默当成能跑。见同目录 SOURCE 的「未提供」一节。
 *
 * **真板状态（2026-10-19）**：用户手上的 GD32VF103CBT6 真板已经烧过扫描固件
 * （`written=3768`、`mismatches=0`、`reset=run`，见 SOURCE 与 `docs/15` §S59.8）；
 * 但「CLIC 中断真的送达」「SysTimer 计数」「实际走 HXTAL 还是 IRC8M」仍未读回。
 * 本包其余数字来自 SVD 与厂商原文。
 */
#ifndef ZL_GIGADEVICE_GD32VF103CBT6_DRIVERS_H
#define ZL_GIGADEVICE_GD32VF103CBT6_DRIVERS_H

#include "registers.h"
#include "zl_rt.h" /* 芯片层是运行时支撑代码：用 zl_panic 做不静默失败 */

/* ── 运行时挂钩的**接管声明**（spec/packages.md §4.3）──
 * RISC-V（Nuclei Bumblebee）没有 Arm 的 SysTick/NVIC/SCB：节拍走核内 **SysTimer**
 * （`0xD1000000`，计数频率 = 核心时钟 / 4），临界区走 `mstatus.MIE`，
 * 复位走 SysTimer 的软件复位请求，trap 分发走 **ECLIC**。 */
#define ZL_CHIP_OWNS_TICK 1
#define ZL_CHIP_OWNS_IRQ 1
#define ZL_CHIP_OWNS_RESET 1

/* **节拍必须要板级 `[clock]`**：SysTimer 的计数频率是"核心时钟 / 4"，而核心时钟
 * （= `[clock] sysclk_hz`，本包只实现 HXTAL 直连）只能由板级声明给出来。没有 `[clock]`
 * 时 `zl build` 会**在构建期点名报错**（E9104），而不是编出一个猜的 mtimecmp、上板跑出错节拍
 * —— 这个宏就是那条检查的开关（与 CH32V003 同一套，见 `crates/zl/src/main.rs`）。 */
#define ZL_CHIP_REQUIRES_BOARD_CLOCK 1

/* ── 实际时钟来源（可观测；不 printf）──
 *
 * `zl_chip_clock_init()` 完成后写一份"到底用的是哪一路"：
 *   `ZL_CHIP_CLOCK_HXTAL` = 板载晶振（正常路径）；
 *   `ZL_CHIP_CLOCK_IRC8M` = HXTAL 未起振、**回退到内部 8 MHz RC**（HSI）；
 *   `ZL_CHIP_CLOCK_UNKNOWN` = 还没跑完/两路都失败（后者会 `zl_panic`，不会静默成功）。
 * 读法：调试器直接看 `registers.c` 里的 `zl_gd32_clock_source`，或调用下面的只读函数。
 * 这两条路都不依赖串口，也不改变运行时行为。 */
#define ZL_CHIP_CLOCK_UNKNOWN 0u
#define ZL_CHIP_CLOCK_HXTAL 1u
#define ZL_CHIP_CLOCK_IRC8M 2u

uint8_t zl_chip_clock_source(void);

/* **CLIC 模式**（ECLIC）：厂商 `eclic_mode_enable()` 把 `mtvec` 低 6 位清掉再置 3
 * —— `MODE = 0` 不是 CLIC 模式，ECLIC 的中断不会按预期交付。声明之后由启动文件
 * （`startup_riscv.c`）在搬完 `.data`/清完 `.bss` 后装 `mtvec`/`mtvt2`（见那里的注释）；
 * 入口 `zl_trap_entry` 在 CLIC 模式下必须 **64 字节对齐**（厂商 `entry.S` 的 `.align 6`）。 */
#define ZL_CHIP_MTVEC_CLIC 1

/* **冷启动 PC 落在 Flash 的别名区**（`0x00000000`），与链接地址 `0x08000000` 相差
 * `0x08000000`：本包声明之后，`startup_riscv.c` 的 `Reset_Handler` 会先做一次
 * **绝对**跳转（`lui`+`addi`+`jr`）把 PC 落到链接地址，再设 `sp`/搬 `.data`/清 `.bss`。
 *
 * 出处（两条独立证据，逐条可复核）：
 *   - **手册**：GD32VF103 User Manual Rev1.5 §1.2 Table 1-2 印刷 p.28 把
 *     `0x0000 0000 - 0x002F FFFF` 整段标成 `Aliased to Main Flash or Boot loader`
 *     （BOOT0 = 0 ⇒ 别名到 Main Flash，同手册 §1.4 Table 1-3 p.29）；即"直接从 Flash
 *     启动"时 PC 读到的是别名区的**同一份字节**，但 PC 的值是 `0x00000000`。
 *   - **第三方实现**：libopencm3 的 gd32v 移植（`lib/gd32v/vector.c` 的
 *     `reset_handler`：`lui a0, %hi(start); jr %lo(start)(a0)`，注释写
 *     "Position independent jump to start()"）与 `rust-embedded/riscv-rt` issue #44
 *     （"with GD32VF103 … default value of PC after reset is 0x0000_0000 …
 *      SP will get initialized with wrong value"）。
 *
 * 真板症状（修前，2026-10-20 用户实测两次）：`Go 0x08000000` 之后串口 TICK 正常；
 * 按板载 RESET（BOOT0=0，冷启动）**一个字节都没有** —— 因为 `la sp` 在别名区算出
 * `0x18008000`，`zl_start_c` 的第一条 `sw` 就非法访存 ⇒ trap ⇒ 回到 `0x0` 死循环。
 * 只有这个**多一层别名**的型号需要它；别的 RISC-V 芯片不声明，产物字节因此不变。 */
#define ZL_CHIP_BOOT_ALIAS 1

/* ── RISC-V trap / 中断分发（启动文件的通用入口把 mcause/mepc 交到这里）──
 * 缺了就是链接期缺符号（启动文件只声明、不定义）。 */
void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc);

/* ECLIC 侧使能一路中断：`zl_rt_register_irq` 登记时调用（不使能 ⇒ 中断永远不来）。 */
void zl_chip_irq_route_enable(int idx);

/* 说明：`ZL_PORT_*`（端口编号）与 `ZL_GPIOx` / `ZL_RCU->*EN` 都来自生成的 registers.h，
 * 驱动里不再写一遍 —— 端口编号必须与编译器为引脚描述符发的编号是**同一套**。 */

/* ── 微秒忙等 ＋ 微秒时基（语言层 `busy_wait_us` / `us_now()` / `us_since()`）──
 *
 * 两者共用**同一条时间轴**：核内 SysTimer 的 `MTIMER@0x0`（64 位；计数频率 =
 * 核心时钟 / 4，即厂商 `n200_timer.h` 的 `TIMER_FREQ`，出处见 SOURCE §5）。
 * cgen 只在程序**真的用到**时才发转发 glue（`zl_busy_wait_us` / `zl_us_now`），
 * 所以不用的固件不受这两条影响、产物也不变。
 *
 * 契约（与 `st/stm32f103c8t6` 完全同名同参 —— 语言层只有一套语义）：
 *   - `zl_delay_us(n)`：**至少** n 微秒的忙等（**纯忙等**，不用 `every`/调度器 ⇒ 上界可控）；
 *     `n = 0` 立即返回；内部按 ≤1ms 分块，大 n 也不会在 `n × 计数/µs` 上溢出 u32。
 *     第一次调用先验证计数器真的在走，没在走就**点名停机**（不返回一个"等过了"的假结果）。
 *   - `zl_chip_us_now()`：单调微秒计数，32 位、按无符号回绕（配 `us_since()` 用）。
 *
 * **前提**：板级必须声明 `[clock] sysclk_hz`（构建期 E9104 已拦），且 `sysclk_hz / 4`
 * 必须是 1 MHz 的整数倍（不整除时 `registers.c` 在**编译期** `#error` 点名，不悄悄偏掉）。
 *
 * **未验证（如实登记）**：真板上的实际延时精度、SysTimer 是否真的按核心时钟 / 4 计数
 * —— 本机没有逻辑分析仪，也没有第二路独立时基可对拍。 */
void zl_delay_us(uint32_t us);
uint32_t zl_chip_us_now(void);

/* ── 数字 GPIO（真机档：cgen 在引脚描述符上调用这几个）──
 *
 * **开漏输出 `zl_gpio_init_pin_od`**：cgen 按"本头文件有没有声明它"判断这颗芯片支不支持
 * `Gpio.OpenDrain`（没有就在生成的 C 里 `#error` 点名，绝不退化成推挽 ✗）。
 * 本包实现了它（出处见 `registers.c` 里那个函数的注释：UM Rev1.5 §7.5.1 p.112-113，
 * `CTL=01` 开漏 + `MD=10` 2 MHz ⇒ 4 位 `0x6`），所以 `Gpio.OpenDrain` 在这颗上可用。
 * 为什么需要它：单总线（1-Wire/DHT）与 SWD/JTAG 的**双向线**必须能"释放总线"，
 * 推挽输出高电平遇到对端拉低就是抢线（对灌电流）。 */
void zl_gpio_init_pin(uint8_t port, uint8_t bit);
void zl_gpio_init_pin_od(uint8_t port, uint8_t bit);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);

/* ── USART0（轮询档；**契约与 st/stm32f103、wch/ch32v003 完全同名同参**）──
 *
 * cgen 的 `zl_uart_*` 钩子只认这几个名字（不是为这颗芯片新造的接口）：
 * `init_pin` / `tx_byte_pin` / `rx_byte_pin` / `error_bits_pin` / `set_baud_pin`；
 * 另有两个查询/排空入口（`tx_ready_pin` / `rx_ready_pin` / `tx_flush_pin`）供语言层
 * 与 `Dbg` 使用。**中断路径未接线（如实登记）**：语言层的串口钩子是轮询的，
 * `CTL0` 的 `TBEIE[7]` / `RBNEIE[5]`（UM p.328）与 `zl_chip_irq_route_enable` 都已就位，
 * 但 cgen 不生成中断使能、也没有 USART0 的 ISR 分发 —— 与 STM32F103 包同一状态。
 *
 * 引脚：只有 **PA9（TX）/ PA10（RX）** 这一组（`USART0_REMAP = 0`，UM Table 7-6 p.108）；
 * 别的引脚**点名停机**（重映射到 PB6/PB7 的 `USART0_REMAP = 1` 本包未实现，不猜）。
 * 帧格式固定 **8N1**（`CTL0.WL=0`、`CTL1.STB=00`，UM p.327/p.329 的复位值，
 * 本包的 `init` 显式写 0，不沿用引导可能留下的 8E1）。
 * 波特率换算见下面的纯函数（宿主上逐条对账，`hal_gd32vf103.rs`）。 */
void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud);
/* **逐字节接收**（语言层 `Uart.read()`）：同一条 8N1 配置 ＋ 打开 RBNE/ORERR 中断
 * （`CTL0.RBNEIE`，UM Rev1.5 §16.4.4 印刷 p.328）＋ 把 USART0 的 56 号中断登记到运行时的
 * `zl_uart_rx_isr`（它把字节搬进 128 B 环，`read()` 从环里取）。
 *
 * cgen 按"本头文件有没有声明这个名字"判断这颗芯片支不支持**逐字节接收**；不支持就
 * 继续走轮询（行为与以前一样，可能丢字节，生成 C 里有注释点名）。**只在程序真的用
 * `read()` 时**才调用，且只在 `-DZL_HAS_UART_RX_RING=1` 时才有定义（见 registers.c）。 */
void zl_uart_rx_init_pin(uint8_t port, uint8_t bit, uint32_t baud);
void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte);
int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit);
int zl_uart_tx_ready_pin(uint8_t port, uint8_t bit);  /* STAT.TBE（UM §16.4.1 p.324，bit7） */
int zl_uart_rx_ready_pin(uint8_t port, uint8_t bit);  /* STAT.RBNE（同节 p.325，bit5） */
void zl_uart_tx_flush_pin(uint8_t port, uint8_t bit); /* 等 STAT.TC（p.325，bit6）；超时点名停机 */
int zl_uart_error_bits_pin(uint8_t port, uint8_t bit);   /* bit0 PERR / 1 FERR / 2 NERR / 3 ORERR */
void zl_uart_clear_errors_pin(uint8_t port, uint8_t bit); /* 读 STAT 再读 DATA（UM p.325-326）*/
void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud);

/* USART0 的波特率寄存器编码（**纯函数**：不碰寄存器，宿主上可直接跑）。
 *
 * UM Rev1.5 §16.3.2 p.312 式(16-1)：`USARTDIV = UCLK / (16 × Baud Rate)`；
 * §16.4.3 p.327：`BAUD` 的低 16 位 = `INTDIV[15:4]` + `FRADIV[3:0]`，即
 * **`BAUD = round(USARTDIV × 16) = round(UCLK / Baud)`**。
 * 原文的取整例子：`USARTDIV = 30.37` ⇒ `16×0.37 = 5.92` ⇒ `FRADIV = 6`；并注明
 * 「If the roundness of FRADIV is 16 (overflow), the carry must be added to the
 * integer part」—— 四舍五入到 1/16 后整体进位，正好由 `round(UCLK/baud)` 一次算完。
 *
 * `baud == 0` 返回 0（调用方点名停机）；`UCLK×2` 在 108MHz 上限下也不溢出 u32。
 * 返回值 > 0xFFFF 表示整数部分超过 12 位（波特率太慢），调用方同样点名停机。 */
static inline uint32_t zl_gd32_usart_baud(uint32_t pclk2_hz, uint32_t baud) {
  if (baud == 0u) {
    return 0u;
  }
  return ((pclk2_hz * 2u / baud) + 1u) / 2u;
}

#endif /* ZL_GIGADEVICE_GD32VF103CBT6_DRIVERS_H */
