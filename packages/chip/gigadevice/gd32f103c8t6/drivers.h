/* gigadevice/gd32f103c8t6 驱动行为（**手写**；寄存器映射见生成的 registers.h）
 *
 * 分工（与 st/stm32f103c8t6 同一套）：
 *   registers.h —— 外设/寄存器映射、基址、端口编号、时钟使能位（`zl svd` 生成物，勿手改）
 *   drivers.h   —— 运行时挂钩声明、驱动函数原型、**纯换算函数**（手写）
 *   registers.c —— 驱动实现（手写：时钟树、GPIO、USART）
 *
 * ── 与 STM32F103 的**异同**（每个数值的出处见 registers.c 与同目录 SOURCE）────────
 *
 * 同：外设基址与寄存器**偏移/位号**逐个相同（GPIOA 0x4001 0800、RCU 0x4002 1000、
 *     USART0 0x4001 3800 等；GPIO 每脚 4 位 `CTL(3:2)+MD(1:0)`；USART 的
 *     `STAT/DATA/BAUD/CTL0` 位号；`USARTDIV = PCLK/(16×baud)`）——
 *     出处：GD32F10x User Manual Rev2.5 §7.5.1 p.169-171 / §16.4 p.463-466 /
 *     §2.3 存储映射 p.38-40，逐条与 ST RM0008 的对应寄存器对照。
 * 异：**名字**（RCU/RCC、CTL0/OCTL/ISTAT/BOP 对 CRL/ODR/IDR/BSRR、USART0 对 USART1）、
 *     **PLL 倍频是 5 位**（`PLLMF[3:0]` @21:18 + `PLLMF[4]` @27，可到 ×32），
 *     **108 MHz 靠 HXTAL/2 × 27**（UM §5.3.2 p.90-91，官方 `system_gd32f10x.c`
 *     的 `system_clock_108m_hxtal()`），而 STM32F1 的 PLL 只有 ×2…×16；
 *     还有 **BAUD 在 UEN=1 时不许写**（UM §16.4.3 p.465）⇒ 改波特率要先清 UEN。
 *
 * ── 实现状态（本文件与 registers.c 是唯一实现）──────────────────────────────
 *
 *   Gpio   已有：推挽输出（4 位 = 0x2）、**开漏输出**（0x6）、浮空输入（0x4）、
 *          上/下拉输入（0x8 + OCTL 位选）、读 **ISTAT**、写 **BOP**（单次写）。
 *   Uart   已有：USART0/1/2 三路（PA9/PA10、PA2/PA3、PB10/PB11），8N1、波特率换算
 *          是纯函数 `zl_gd32_usart_baud()`；TBE/RBNE 与 `TC` 三态、错误位查询与清除。
 *   时钟   已有：`zl_clock_init()` **由本包接管**（`ZL_CHIP_OWNS_CLOCK`）——
 *          HXTAL 起振 → 预分频（APB1 /2）→ HXTAL 直连 **或** PREDV0(/2)+PLL；
 *          倍频/预分频的编码由纯函数 `zl_gd32_pll_cfg()` / `zl_gd32_pllmf_bits()` 算。
 *   微秒时基 **未提供**：`zl_chip_us_now` / `zl_delay_us` 都没有（用了就是 C 编译期
 *          `#error`，cgen 按 drivers.h 判）—— 与 gd32vf103 包同一状态。
 *   Adc / Pwm / Spi / I2c **未提供**：`chip.toml` 的 `[pin.*].caps` 里声明了这些**引脚
 *          的硬件能力**（有数据手册引脚表依据），但驱动没有实现 ⇒ 绑上去是**链接期
 *          缺符号**，不会被静默当成能跑（见同目录 SOURCE 的「未提供」一节）。
 */
#ifndef ZL_GIGADEVICE_GD32F103C8T6_DRIVERS_H
#define ZL_GIGADEVICE_GD32F103C8T6_DRIVERS_H

#include "registers.h"
#include "zl_rt.h" /* 芯片层是运行时支撑代码：用 zl_panic 做不静默失败 */

/* ── 运行时挂钩的**接管声明**（spec/packages.md §4.3）─────────────────────────
 *
 * 只接管**时钟树**：GD 的 RCU 不是 ST 的 RCC 序列（PLL 5 位、108 MHz 要
 * PREDV0=/2），运行时的 Arm 默认实现（`zl_rt_bare.c` 的 `zl_clock_init`）只认
 * STM32F1 的 ×2…×16 整数倍频，照搬会配出错的频率（8MHz→108MHz 会被算成
 * ×13 = 104MHz，节拍与串口一起偏）。所以本包 `#define ZL_CHIP_OWNS_CLOCK 1`
 * 并提供整个 `zl_clock_init()`。
 *
 * **不接管**节拍/临界区/复位：Cortex-M3 的 SysTick（0xE000E010）、`cpsid i`/`cpsie i`、
 * SCB AIRCR 软复位就是这颗芯片上的正确做法（ARMv7-M 架构）⇒ 运行时的 Arm 默认实现
 * 生效。这是"不写就是默认"，不是"忘了写"。
 *
 * **要求板级 [clock]**：SysTick 的重装值 = SYSCLK/1000，SYSCLK 只能来自板级包
 * （本包不猜晶振频率）。没有 `[clock]` 时 `zl build` 构建期报 E9104 ——
 * 否则会拿运行时的 72MHz 默认值去配 8MHz 的 SysTick，节拍慢 9 倍。 */
#define ZL_CHIP_OWNS_CLOCK 1
#define ZL_CHIP_REQUIRES_BOARD_CLOCK 1

/* GPIO 端口编号（生成的引脚描述符用；与 cgen 的 A..H → 0..7 映射同一套） */
#define ZL_PORT_A 0u
#define ZL_PORT_B 1u
#define ZL_PORT_C 2u

/* 引脚描述符：端口 + 位 */
typedef struct {
  uint8_t port;
  uint8_t bit;
} zl_pin_t;

/* ── 总线时钟（UM §5.3.2 p.92：APB2 预分频复位值 = CK_AHB/1，APB1 = CK_AHB/2）──
 *
 * `zl_clock_init()` 把 APB1 配成 /2（UM p.92 的上限：CK_APB1 ≤ 60MHz，
 * 108MHz/2 = 54MHz）、APB2 保持 /1。所以：
 *   PCLK2 = SYSCLK（USART0 挂 APB2，UM §16.3.2 p.451）
 *   PCLK1 = SYSCLK/2（USART1/2 挂 APB1）
 * 板级包声明 `[clock]` 时 `zl build` 注入 `-DZL_CLOCK_SYSCLK_HZ=…`。 */
#ifndef ZL_CLOCK_SYSCLK_HZ
#define ZL_CLOCK_SYSCLK_HZ 8000000u /* 复位后 IRC8M = 8MHz（UM §5.2.3 p.83）；真构建一定有 [clock] */
#endif
#define ZL_PCLK1_HZ (ZL_CLOCK_SYSCLK_HZ / 2u)
#define ZL_PCLK2_HZ (ZL_CLOCK_SYSCLK_HZ)

/* ── 纯换算函数（无寄存器访问；宿主夹具逐条对账）────────────────────────────── */

/// USART 的波特率分频：`USARTDIV = PCLK/(16×baud)`（UM §16.3.2 式 16-1 p.451），
/// 寄存器编码是 `INTDIV[11:0]` @15:4 + `FRADIV[3:0]` @3:0（UM §16.4.3 p.465-466）⇒
/// 数值上等于 `round(PCLK/baud)`。不可表示（baud=0 / 结果 0 / > 0xFFFF）返回 **0**。
uint32_t zl_gd32_usart_baud(uint32_t pclk_hz, uint32_t baud);

/// 由 HSE 与目标 SYSCLK 反推 PLL 配置：`*prediv` 0 = 不分频、1 = 分频 2；
/// `*pllmf` = ×2…×32 的整数倍频因子。**支持半整数比**（8MHz→108MHz 即
/// PREDV0=/2 后 ×27，官方 `system_clock_108m_hxtal()` 的写法）。
/// 不可表示返回 0。
uint8_t zl_gd32_pll_cfg(uint32_t hse_hz, uint32_t sysclk_hz, uint8_t *prediv, uint8_t *pllmf);

/// PLLMF 的寄存器编码（UM §5.3.2 p.90-91 的表：编码 0…14 = ×2…×16、
/// 编码 15 = ×16（重复）、编码 16…31 = ×17…×32；高 1 位在 **bit27**，
/// 低 4 位在 **21:18**）。`*bits` 只含这两位段。越界返回 0。
uint8_t zl_gd32_pllmf_bits(uint8_t pllmf, uint32_t *bits);

/* ── 时钟树（接管 `zl_clock_init`；UM §5.3.1-§5.3.2 p.88-92）──────────────── */
void zl_clock_init(void);

/* ── GPIO（UM §7.5.1-§7.5.4 p.169-173）───────────────────────────────────── */
void zl_gpio_init_pin(uint8_t port, uint8_t bit);    /* 推挽输出 2MHz */
void zl_gpio_init_pin_od(uint8_t port, uint8_t bit); /* 开漏输出 2MHz */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);

/* `pull` 的取值（与 st/stm32f103c8t6、wch/ch32v003 同名同值） */
#define ZL_PULL_NONE 0u
#define ZL_PULL_UP 1u
#define ZL_PULL_DOWN 2u

/* ── USART（UM 第 16 章 p.449-466）────────────────────────────────────────
 *
 * 引脚映射只有**默认复用**（不碰 AFIO 的重映射）：
 *   USART0 = PA9(TX) / PA10(RX)   —— 数据手册 Table 2-8 印刷 p.43
 *   USART1 = PA2(TX) / PA3(RX)    —— 同上 印刷 p.42
 *   USART2 = PB10(TX) / PB11(RX)  —— 同上 印刷 p.43
 * 时钟：USART0 在 APB2（RCU_APB2EN bit14），USART1/2 在 APB1（bit17/bit18）。
 */
void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud);
void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud);
int zl_uart_tx_ready_pin(uint8_t port, uint8_t bit);
int zl_uart_rx_ready_pin(uint8_t port, uint8_t bit);
void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte);
void zl_uart_tx_flush_pin(uint8_t port, uint8_t bit);
int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit);
int zl_uart_error_bits_pin(uint8_t port, uint8_t bit);
void zl_uart_clear_errors_pin(uint8_t port, uint8_t bit);

#endif /* ZL_GIGADEVICE_GD32F103C8T6_DRIVERS_H */
