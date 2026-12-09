/* st/stm32g070rbt6 驱动行为（**手写**；寄存器映射见生成的 registers.h）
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
#ifndef ZL_ST_STM32G070RBT6_DRIVERS_H
#define ZL_ST_STM32G070RBT6_DRIVERS_H

#include "registers.h"
#include "zl_rt.h"

/* 说明：`ZL_PORT_*`（端口编号）与 `ZL_GPIOx` / `ZL_RCC->*ENR` 都来自生成的 registers.h，
 * 驱动里不再写一遍 —— 端口编号必须与编译器为引脚描述符发的编号是**同一套**。 */

void zl_gpio_init_pin(uint8_t port, uint8_t bit);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);


/* ══ ADC 时钟事实（task-91，2026-11-06）═════════════════════════════════════════════════════
 * 芯片级关系事实（不是板级晶振频率）：`PCLK = SYSCLK / ZL_ADC_PCLK_DIV` ——
 * 复位后 RCC_CFGR.PPRE[2:0]=000（APB=/1；RM0444 §6.3.3 p.178 的 PPRE[2:0]：000=/1…），
 * 有板级 `[clock]` 事实时 PCLK = SYSCLK。板级运行频率来自板级包，不在这里写。
 * `ZL_ADC_FADC_MAX_HZ = 35 MHz`：DS12766 Rev 2 p.67 Table 52 的 `fADC`（Range 1；Range 2 为
 * 16 MHz，对应低 VDDA + `SYSCFG_CFGR1.BOOSTEN=1` 场景，本驱动未做该场景）。
 * ADC 同步时钟只有 CKMODE=11(PCLK)、01(PCLK/2)、10(PCLK/4)（RM0444 §15.12.5 p.387）。 */
#define ZL_ADC_FADC_MAX_HZ 35000000u
#define ZL_ADC_PCLK_DIV 1u

/* ══ ADC 稳压器建立时间（task-101，2026-11-06）══════════════════════════════════════════════
 * `tADCVREG_STUP`（ADC 内部稳压器建立时间）max 20 µs：DS12766 Rev 2 **p.68** Table 52。
 * 手册要求：ADVREGEN=1 后**必须等**该时间再启动校准/使能 ADC（RM0444 §15.3.2 **p.344**：
 * "The software must wait for the ADC voltage regulator startup time (tADCVREG_STUP) before
 * launching a calibration or enabling the ADC. This delay must be managed by software";
 * 校准流程 RM0444 **p.346**）。驱动在 `zl_g0_adc_calibrate()` 里消费它（有板级时钟事实时真等）。*/
#define ZL_ADC_VREG_STUP_US 20u


/* ══ 微秒延时 `zl_delay_us`（task-106，2026-11-06）══════════════════════════════════════════
 * 契约（`crates/zl-rt/runtime/zl_rt.h` 的 `busy_wait_us`，spec/stdlib.md §1）：`zl_delay_us(n)`
 * 忙等**至少** n 微秒；n=0 立即返回；**不推进**调度时基、不依赖中断、不改 SysTick 中断配置。
 * cgen 在程序真的用 `busy_wait_us` 时把语言层调用转发到本函数（判据 = drivers.h 里有这条声明）。
 * 实现（M0+）：SysTick 的 VAL 递减计数（不改 SysTick 配置/中断；运行时 1ms 节拍已把 SysTick 打开）。
 * **主频依赖**：`ZL_DELAY_CPU_HZ` = 板级 `[clock]` 注入的 `ZL_CLOCK_SYSCLK_HZ`；**没有板级
 * 事实**时按**复位后的 HSI 频率 16000000 Hz** 换算（无 `[clock]` 时运行时不配时钟 ⇒ 就是 HSI）。
 * 因此无板级事实也能"至少等够"（若实际时钟更高，等得更久，方向安全）—— 不存在"没事实就不延时"。
 * 页号（G0/M0+）：SysTick 时钟源（HCLK 或 HCLK/8，由 SysTick 控制/状态寄存器选）
 * **RM0444 p.160**；复位时钟 HSI16 = 16 MHz **RM0444 p.79**；**SysTick 寄存器描述（STK_CTRL/
 * RVR/CVR 的地址 0xE000E010/14/18 与位定义）见 PM0223（Cortex-M0+ 编程手册）p.70-71**。
 * G0 的 Cortex-M0+ **没有 DWT 周期计数器** ⇒ 本包用 SysTick 的 VAL 递减计数做 µs 延时。 */
void zl_delay_us(uint32_t us);
#ifndef ZL_DELAY_CPU_HZ
#  if defined(ZL_CLOCK_SYSCLK_HZ)
#    define ZL_DELAY_CPU_HZ ZL_CLOCK_SYSCLK_HZ
#  else
#    define ZL_DELAY_CPU_HZ 16000000u
#  endif
#endif

/* ══ 微秒时基 `zl_chip_us_now`（task-110，2026-11-06）═════════════════════════════════════════
 * 契约：同其它 STM32 包 —— 返回单调递增的 32 位微秒计数（无符号回绕），语言层 `us_since` 用
 * `(u32)(now - t)` 做差、支持回绕；不推进调度时基。
 * G070 是 Cortex-M0+（无 DWT CYCCNT），实现走 **SysTick**：运行时 1ms 节拍把 SysTick 打开
 * （`LOAD = CPU_hz/1000 - 1`、`CTRL = 内核时钟|中断|使能`），本函数**只读**（不改配置）：
 *   us = `zl_now() × 1000 + (LOAD - VAL) / (CPU_hz/1e6)`
 * 读 tick/VAL 之间用"两次 `zl_now()` 一致"保证采样自洽（避免跨 1ms 边界时倒退）。
 * SysTick 尚未初始化（`zl_rt_init` 之前）⇒ 只有 ms 时基可用，返回 `zl_now() × 1000`
 * （分辨率降为 1ms；运行时初始化后就是 µs 分辨率）。**依赖 SysTick 中断在跑**（`zl_rt_init`
 * 之后成立；中断被长时间关掉时 tick 会停 —— 这一点在 SOURCE 里如实标注）。
 * 页号：SysTick 时钟源 **RM0444 p.160**；HSI16=16MHz **RM0444 p.79**；SysTick 寄存器
 * （STK_CTRL/RVR/CVR=0xE000E010/14/18）**PM0223 p.70-71**。**真板未验证 ✗**。*/
uint32_t zl_chip_us_now(void);

/* ══ 多 ADC 同时采样（task-114，2026-11-06）：**G070 只有 ADC1 ⇒ 不存在多 ADC 场景** ══
 * DS12766 Rev 2 **p.67** Table 52 的 `fADC` 只有单 ADC 的两档（Range 1 = 35 MHz / Range 2 = 16 MHz），
 * **没有"所有 ADC 同时"的行**（本芯片只有 1 个 ADC）。驱动也只做单实例单通道。
 * 编译期守卫：若板级/应用声明 `-DZL_ADC_SIMULTANEOUS=1` ⇒ **`#error E8002` 点名**
 * （G070 上这个配置不成立；不假装支持）。*/
#endif /* ZL_ST_STM32G070RBT6_DRIVERS_H */

/* ADC（2026-11-03，task-57）：单通道读 + 可配分辨率/连续转换。
 * 语义见 `crates/zl-rt/runtime/zl_rt.h` 的 `_ex` 契约；老接口是 `_ex` 的满分辨率/单次包装。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous);
uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits);
void zl_adc_init_pin(uint8_t port, uint8_t bit);
uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit);
