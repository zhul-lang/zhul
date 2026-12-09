/* st/stm32g431cbt6 驱动行为（**手写**；寄存器映射见生成的 registers.h）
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
#ifndef ZL_ST_STM32G431CBT6_DRIVERS_H
#define ZL_ST_STM32G431CBT6_DRIVERS_H

#include "registers.h"
#include "zl_rt.h"

/* 说明：`ZL_PORT_*`（端口编号）与 `ZL_GPIOx` / `ZL_RCC->*ENR` 都来自生成的 registers.h，
 * 驱动里不再写一遍 —— 端口编号必须与编译器为引脚描述符发的编号是**同一套**。 */

void zl_gpio_init_pin(uint8_t port, uint8_t bit);
void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value);
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull);
uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit);


/* ══ ADC 时钟事实（task-99，2026-11-06）═════════════════════════════════════════════════════
 * 芯片级关系事实（**不是**板级晶振频率）：
 *   · `adc_hclk = HCLK = SYSCLK / ZL_ADC_HCLK_DIV`：复位后 RCC_CFGR.HPRE[3:0]=0xxx（AHB 未分频，
 *     HCLK=SYSCLK；RM0440 §6.4.2 p.290 的 HPRE 位表；系统时钟上限 170 MHz：RM0440 p.279）。
 *     有板级 `[clock]` 事实时 HCLK = SYSCLK（板级运行频率来自板级包，此处不写晶振）。
 *   · `ZL_ADC_FADC_MAX_HZ = 60 MHz`：DS12589 Rev 6 **p.118** Table 60 的「Range 1, single ADC
 *     operation」上限（Range 2 = 26MHz；多 ADC 单端 52/42MHz、差分 56MHz —— 驱动未做多 ADC 同时
 *     采样，见 SOURCE）。tSTAB = 1 个转换周期、tCAL = 1.93µs/116 周期、tADCVREG_STUP max 20µs（p.119）。
 *   · 同步时钟 CKMODE 只有 adc_hclk/1(01)、/2(10)、/4(11)（RM0440 §21.4.3 p.596-597 与
 *     ADCx_CCR p.707；CKMODE=01 要求 AHB 预分频=0xxx 且 50% 占空，p.707 注）。 */
#define ZL_ADC_FADC_MAX_HZ 60000000u
#define ZL_ADC_HCLK_DIV 1u

/* ══ ADC 稳压器建立时间（task-101，2026-11-06）══════════════════════════════════════════════
 * `tADCVREG_STUP`（ADC 内部稳压器建立时间）max 20 µs：DS12589 Rev 6 **p.119**（Table 60）。
 * 手册要求：ADVREGEN=1 后**必须等**该时间再启动校准/使能 ADC（RM0440 §21.4.6 **p.603** 的
 * 步骤 "2. Enable the ADC voltage regulator by setting ADVREGEN. 3. Wait for the startup time…"；
 * 校准流程 §21.4.8 **p.605** 第 1 步 "Ensure DEEPPWD = 0, ADVREGEN = 1 and that ADC voltage
 * regulator startup time has elapsed"）。驱动在 `zl_g4_adc_calibrate()` 里消费它。*/
#define ZL_ADC_VREG_STUP_US 20u


/* ══ 微秒延时 `zl_delay_us`（task-106，2026-11-06）══════════════════════════════════════════
 * 契约（`crates/zl-rt/runtime/zl_rt.h` 的 `busy_wait_us`，spec/stdlib.md §1）：`zl_delay_us(n)`
 * 忙等**至少** n 微秒；n=0 立即返回；**不推进**调度时基、不依赖中断、不改 SysTick 中断配置。
 * cgen 在程序真的用 `busy_wait_us` 时把语言层调用转发到本函数（判据 = drivers.h 里有这条声明）。
 * 实现（M4）：DWT 周期计数器（DWT_CYCCNT，每内核周期 +1；DEMCR.TRCENA=1、DWT_CTRL.CYCCNTENA=1，懒初始化并验证计数器在走）。
 * **主频依赖**：`ZL_DELAY_CPU_HZ` = 板级 `[clock]` 注入的 `ZL_CLOCK_SYSCLK_HZ`；**没有板级
 * 事实**时按**复位后的 HSI 频率 16000000 Hz** 换算（无 `[clock]` 时运行时不配时钟 ⇒ 就是 HSI）。
 * 因此无板级事实也能"至少等够"（若实际时钟更高，等得更久，方向安全）—— 不存在"没事实就不延时"。
 * 页号（G4）：SysTick（NVIC 章）**RM0440 p.436-437**；复位时钟 HSI16 = 16 MHz **RM0440 p.104**；
 * DWT 寄存器（DWT_CTRL 的 CYCCNTENA、CYCCNT）**RM0440 p.2103-2104**；SysTick 寄存器地址/位定义
 * **PM0214 Rev 10 p.246**（Cortex-M4 通用）；DWT 地址 0xE0001000/0xE0001004 按 ARMv7-M 通用定义
 * （与 F103 包同一出处，见 SOURCE 的证据等级说明）。 */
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

/* ══ 多 ADC 同时采样的 fADC 上限（task-114，2026-11-06）：**只登记事实，驱动未实现** ══
 * 本包驱动只做「单实例单通道」；语言层/spec 没有"多 ADC 同时采样"能力 ⇒ **多 ADC 同时/
 * 双 ADC 同步模式未实现（未做 ✗）**，这里只把 datasheet 的上限登记成编译期事实：
 *   · DS12589 Rev 6 **p.118** Table 60 / DS12288 Rev 5 **p.139** Table 66：
 *     `fADC`（ADC clock frequency）：
 *       Range 1，单 ADC 工作 = 60 MHz（本驱动实际采用的档，见 `ZL_ADC_FADC_MAX_HZ`）；
 *       Range 1，**所有 ADC 同时**、单端、VDDA ≥ 2.7 V = **52 MHz**；
 *       Range 1，**所有 ADC 同时**、单端、VDDA ≥ 1.62 V = **42 MHz**；
 *       Range 1，**所有 ADC 同时**、差分、VDDA ≥ 1.62 V = **56 MHz**（差分模式也未实现）；
 *       Range 2 = 26 MHz。
 * 编译期守卫：定义 `-DZL_ADC_SIMULTANEOUS=1` 表示板级/应用要同时用多个 ADC ⇒ 驱动**直接
 * `#error E8002` 点名"未实现"**（不假装支持，也不会静默用错误的单 ADC 上限选档）。
 * 若将来实现多 ADC 同步：选档时应把上限换成上表的 52/42/56 MHz（当前驱动代码里没有走这条路）。*/
#define ZL_ADC_FADC_MULTI_SE_HIGH_VDDA_MAX_HZ 52000000u /* 所有 ADC 同时、单端、VDDA>=2.7V */
#define ZL_ADC_FADC_MULTI_SE_MAX_HZ 42000000u          /* 所有 ADC 同时、单端、VDDA>=1.62V */
#define ZL_ADC_FADC_MULTI_DIFF_MAX_HZ 56000000u        /* 所有 ADC 同时、差分、VDDA>=1.62V（差分未实现）*/
#endif /* ZL_ST_STM32G431CBT6_DRIVERS_H */

/* ADC（2026-11-03，task-57）：单通道读 + 可配分辨率/连续转换。
 * 语义见 `crates/zl-rt/runtime/zl_rt.h` 的 `_ex` 契约；老接口是 `_ex` 的满分辨率/单次包装。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous);
uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits);
void zl_adc_init_pin(uint8_t port, uint8_t bit);
uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit);

/* **双 ADC 常规同步（task-168）**：主 = ADC1、从 = ADC2，各 1 通道；单次模式 + 软件触发。
 * 事实：RM0440 Rev 9 §21.4.30 **p.661**（`DUAL[4:0]` = **0b00110** = regular simultaneous；
 * 同步触发取自 master 的 EXTSEL）、§21.8.2 **p.706**（`ADCx_CCR` offset 0x308，DUAL 在 bits 4:0）、
 * **p.710**（`ADCx_CDR` offset 0x30C：`RDATA_SLV[31:16]`/`RDATA_MST[15:0]`）、**p.658**
 *（写 master ADSTART 会自动置 slave 的）。返回值 `(slave << 16) | master`，都按请求分辨率右移。
 * **未做 ✗**：triple/ADC3-5/injected/alternate/interleaved/DMA/AUTDLY/过采样。**真板未验证 ✗**。*/
uint32_t zl_adc_read_dual(uint8_t port_a, uint8_t bit_a, uint8_t port_b, uint8_t bit_b,
                          uint8_t resolution_bits);
