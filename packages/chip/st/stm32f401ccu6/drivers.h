/* st/stm32f401ccu6 驱动行为（**手写**；寄存器映射见生成的 registers.h）
 *
 * 分工（与 st/stm32f103c8t6 同一套）：
 *   registers.h —— 外设/寄存器映射、基址、端口编号、时钟使能位（`zl svd` 生成物，勿手改）
 *   drivers.h   —— 驱动函数原型（手写）
 *   registers.c —— 驱动实现（手写：初始化序列、单次写）
 *
 * **本包不接管节拍/临界区/复位**：因此这里没有 `ZL_CHIP_OWNS_TICK/IRQ/RESET`，
 * 运行时 `zl_rt_bare.c` 的Arm默认实现生效 —— 这是「不写就是默认」，不是「忘了写」。
 * 要换成芯片自己的定时器，就在这里加 `#define ZL_CHIP_OWNS_TICK 1` 并实现
 * `zl_chip_tick_init` / `zl_chip_tick_ms` / 对应中断处理函数（少一个就是链接期缺符号）。
 *
 * **只实现 GPIO 输出/输入**。`Adc` / `Pwm` / `Timer.Capture` / `Uart` / `Spi` / `I2c` 的能力
 * 在 `chip.toml` 的 `[pin.*]` 里**声明了**（那是引脚的硬件事实），但驱动**尚未实现** ——
 * 用到就是链接期缺符号，不会静默当成能跑。见同目录 SOURCE 的「未提供」一节。
 */
#ifndef ZL_ST_STM32F401CCU6_DRIVERS_H
#define ZL_ST_STM32F401CCU6_DRIVERS_H

#include "registers.h"
#include "zl_rt.h"

/* 说明：`ZL_PORT_*`（端口编号）与 `ZL_GPIOx` / `ZL_RCC->*ENR` 都来自生成的 registers.h，
 * 驱动里不再写一遍 —— 端口编号必须与编译器为引脚描述符发的编号是**同一套**。 */

void zl_gpio_init_pin(uint8_t port, uint8_t bit);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);


/* ══ ADC 时钟事实（task-91，2026-11-06）═════════════════════════════════════════════════════
 * 这里登记**芯片级**关系事实（不是板级晶振频率）：
 *   · `PCLK2 = SYSCLK / ZL_ADC_PCLK2_DIV`：复位后 RCC_CFGR.PPRE2=000（APB2 = AHB，/1；
 *     RM0368 §6.3.3 p.104 的 PPRE2[2:0]：000=/1…；该表同时写 APB2 域不得超过 84 MHz）；
 *     运行时 `zl_clock_init`（Arm 默认实现）只写 PPRE1=/2，不动 PPRE2 ⇒ 有板级 `[clock]`
 *     事实时 PCLK2 = SYSCLK。**板级运行频率本身来自板级包，不在这里写**。
 *   · `ZL_ADC_FADC_MAX_HZ = 36 MHz`：DS9716（DocID024738 Rev 4）p.106 `fADC` 上限
 *     （VDDA 2.4–3.6 V；VDDA 1.7–2.4 V 时只有 18 MHz —— 本驱动未区分 VDDA，按 36 MHz 选档，
 *     低 VDDA 场景登记在 SOURCE，未做编译期校验）。
 *   · `ADCPRE` 只能在 /2、/4、/6、/8 里选（RM0368 §11.12.15 p.233）。 */
#define ZL_ADC_FADC_MAX_HZ 36000000u
#define ZL_ADC_PCLK2_DIV 1u


/* ══ 微秒延时 `zl_delay_us`（task-106，2026-11-06）══════════════════════════════════════════
 * 契约（`crates/zl-rt/runtime/zl_rt.h` 的 `busy_wait_us`，spec/stdlib.md §1）：`zl_delay_us(n)`
 * 忙等**至少** n 微秒；n=0 立即返回；**不推进**调度时基、不依赖中断、不改 SysTick 中断配置。
 * cgen 在程序真的用 `busy_wait_us` 时把语言层调用转发到本函数（判据 = drivers.h 里有这条声明）。
 * 实现（M4）：DWT 周期计数器（DWT_CYCCNT，每内核周期 +1；DEMCR.TRCENA=1、DWT_CTRL.CYCCNTENA=1，懒初始化并验证计数器在走）。
 * **主频依赖**：`ZL_DELAY_CPU_HZ` = 板级 `[clock]` 注入的 `ZL_CLOCK_SYSCLK_HZ`；**没有板级
 * 事实**时按**复位后的 HSI 频率 16000000 Hz** 换算（无 `[clock]` 时运行时不配时钟 ⇒ 就是 HSI）。
 * 因此无板级事实也能"至少等够"（若实际时钟更高，等得更久，方向安全）—— 不存在"没事实就不延时"。
 * 页号（F4 家族）：SysTick 时钟源（HCLK 或 HCLK/8，由 SysTick 控制/状态寄存器选）
 * **RM0368 p.92**；复位后 CPU 时钟 16 MHz **RM0368 p.46**；DWT 周期计数器（CYCCNTENA=bit0、
 * 统计"clock cycle"）**RM0368 p.813-814**；SysTick 三个寄存器的地址/位定义见 **PM0214 Rev 10
 * p.246**（0xE000E010 基址）；DWT 寄存器地址 0xE0001000/0xE0001004、DEMCR.TRCENA=bit24 沿用
 * ARMv7-M 通用定义（与 F103 包同一出处，见 SOURCE 的证据等级说明）。 */
void zl_delay_us(uint32_t us);
#ifndef ZL_DELAY_CPU_HZ
#  if defined(ZL_CLOCK_SYSCLK_HZ)
#    define ZL_DELAY_CPU_HZ ZL_CLOCK_SYSCLK_HZ
#  else
#    define ZL_DELAY_CPU_HZ 16000000u
#  endif
#endif

/* ══ 微秒时基 `zl_chip_us_now`（task-110，2026-11-06）═════════════════════════════════════════
 * 契约（`crates/zl-rt/runtime/zl_rt.h` 的 `us_now()`/`us_since()`，spec/stdlib.md §1.3）：
 * 返回**单调递增的 32 位微秒计数**（无符号回绕）；语言层 `us_since(t)` = `(u32)(now - t)`，
 * 直接支持跨 2^32 回绕；**不推进**调度时基。cgen 在程序真的用 `us_now()`/`us_since()`/
 * `Timer.Capture` 时生成 `u32 zl_us_now(void) { return zl_chip_us_now(); }`（判据 =
 * drivers.h 里有 `zl_chip_us_now` 的声明；缺了是编译期 `#error` 点名）。
 * 实现：复用 `zl_delay_us` 的 **DWT CYCCNT 懒初始化**（同一计数器）：每次调用把
 * `(u32)(CYCCNT - 上次)` 累加进 64 位总周期（差值天然回绕安全），再除以
 * `ZL_DELAY_CPU_HZ/1e6` 得 µs ⇒ **µs 计数每 2^32 µs ≈ 4294.97 秒回绕一次**（不是 CYCCNT 的
 * 59.6 秒@72MHz —— 那个只影响单次采样的差值，不影响累计）。
 * 页号：SysTick/DWT 寄存器与 HSI 复位频率的页号见本文件 `zl_delay_us` 段的逐条引用
 * （RM0368 p.92/p.46/p.813-814；RM0440 p.436-437/p.104/p.2103-2104；RM0433 p.752-753/
 * p.3202-3203/p.3215/p.385；PM0214 Rev 10 p.246）。**真板未验证 ✗**（只证明换算/单调性/
 * 回绕语义与真构建链接）。*/
uint32_t zl_chip_us_now(void);
#endif /* ZL_ST_STM32F401CCU6_DRIVERS_H */

/* ADC（2026-11-03，task-57）：单通道读 + 可配分辨率/连续转换。
 * 语义见 `crates/zl-rt/runtime/zl_rt.h` 的 `_ex` 契约；老接口是 `_ex` 的满分辨率/单次包装。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous);
uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits);
void zl_adc_init_pin(uint8_t port, uint8_t bit);
uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit);
