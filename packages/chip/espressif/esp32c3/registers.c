/* ESP32-C3 的运行时挂钩实现（spec/packages.md §4.3）。
 *
 * 全部寄存器名/位号来自厂商 SVD 生成物（`registers.h`）或 esp-idf 的 HAL 源码；
 * 每条都写明出处，没有出处的**不写**（见 SOURCE 的「未核实」）。
 *
 * 与 Arm 的差别（这就是 S18 说的"非 Arm 的真正缺口是运行时/启动/链接脚本"）：
 *   - 没有 SysTick：周期节拍由 **SYSTIMER** 的 TARGET0 周期告警产生；
 *   - 没有 NVIC/PRIMASK：临界区是 `mstatus.MIE`（CSR 0x300），中断路由是**中断矩阵**
 *     （`INTERRUPT_CORE0.*_INT_MAP` + `CPU_INT_ENABLE`）；
 *   - 没有内存向量表：trap 入口在 `mtvec`，由启动文件（startup_riscv.c）装。
 */
#include "drivers.h"

/* ── 周期节拍由谁产生：按「谁拥有 mtvec」分两条路 ──
 *
 * **IDF 构建**（`CONFIG_IDF_TARGET_ESP32C3`，由 `vendor/idf/sdkconfig.h` 经 `-include` 带进来）：
 * ELF 的入口是 IDF 的 `call_start_cpu0`，`mtvec` 是 IDF 的 `_vector_table`，中断由 IDF 的
 * `_interrupt_handler` 派发 —— **我们生成的 `startup_riscv.c` / `zl_trap_entry` 根本没进链接**
 *（`llvm-nm app.elf` 里没有这两个符号，只有 `_vector_table`；构建目录里也没有
 * `startup_riscv.c.o`）。所以裸写中断矩阵 + 自己的 trap 入口这条路在 IDF 构建里**收不到中断**：
 * 真板症状是任务只在 tick 0 跑一圈就不再触发（原始字节见 `docs/15` §S51）。
 * 这一档改用 **IDF 自己的 `esp_timer`** 周期定时器（IDF 启动链已经把 esp_timer 初始化好，
 * `esp_timer_create` + `esp_timer_start_periodic` 都是公开 API，回调跑在 esp_timer 任务里，
 * 优先级比我们的超级循环高 ⇒ 一定抢得到 CPU）。这也正是 IDF 应用自己的做法。
 *
 * **裸构建**（没有 IDF）：启动文件把 `mtvec` 装成 `zl_trap_entry`，由 `zl_chip_trap_handler`
 * 分发 ⇒ 直接写中断矩阵 + `CPU_INT_ENABLE`，ISR 里清源并推进节拍。 */
#if defined(CONFIG_IDF_TARGET_ESP32C3)
#include "esp_timer.h"
#endif

/* ── SYSTIMER 位号（来源：target/svd/esp32c3.svd 的 SYSTIMER 段）──
 *
 * CONF：bit0 SYSTIMER_CLK_FO / bit24 TARGET0_WORK_EN / bit27-28 TIMER_UNIT0_COREx_STALL_EN
 *       / bit30 TIMER_UNIT0_WORK_EN / bit31 CLK_EN
 * UNIT0_OP：bit29 TIMER_UNIT0_VALUE_VALID / bit30 TIMER_UNIT0_UPDATE（写 1 锁存）
 * TARGET0_CONF：bit0-25 TARGET0_PERIOD / bit30 TARGET0_PERIOD_MODE / bit31 TIMER_UNIT_SEL
 * INT_ENA / INT_RAW / INT_CLR / INT_ST：bit0 = TARGET0
 * 与 esp-idf `hal/esp32c3/include/hal/systimer_ll.h` 的写法逐位一致（那边是同一份 SVD 的来源）。 */
#define ZL_SYSTIMER_CONF_CLK_EN (1u << 31)
#define ZL_SYSTIMER_CONF_UNIT0_WORK_EN (1u << 30)
#define ZL_SYSTIMER_CONF_UNIT0_CORE0_STALL_EN (1u << 28)
#define ZL_SYSTIMER_CONF_UNIT0_CORE1_STALL_EN (1u << 27)
#define ZL_SYSTIMER_CONF_TARGET0_WORK_EN (1u << 24)
#define ZL_UNIT0_OP_UPDATE (1u << 30)
#define ZL_UNIT0_OP_VALUE_VALID (1u << 29)
#define ZL_TARGET0_CONF_PERIOD_MODE (1u << 30)
#define ZL_TARGET0_PERIOD_MAX 0x03FFFFFFu /* 26 位 */
#define ZL_SYSTIMER_INT_TARGET0 (1u << 0)

/* ── 临界区：mstatus.MIE（RISC-V 标准 CSR 0x300 的 bit3）──
 * 用 CSR 立即数形式（csrci/csrsi），不需要通用寄存器。
 * 宿主档假外设（`ZL_CHIP_HOST_TEST`，见 `crates/zl/tests/fixtures/hal_esp32c3_fake.c`）
 * 编不了这两条 RISC-V 指令 —— 那一档不测中断，两个函数直接省掉
 * （缺了谁调用谁会在链接期报缺符号，不会静默变成一个空函数；与 st/stm32f103c8t6 同一做法）。 */
#ifndef ZL_CHIP_HOST_TEST
void zl_chip_irq_disable(void) { __asm__ volatile("csrci mstatus, 8" ::: "memory"); }
void zl_chip_irq_enable(void) { __asm__ volatile("csrsi mstatus, 8" ::: "memory"); }
#endif

/* ── 周期节拍：SYSTIMER UNIT0 计数 + TARGET0 周期告警 ── */
#if defined(CONFIG_IDF_TARGET_ESP32C3)
/* 节拍回调（IDF 构建；跑在 IDF 的 esp_timer 任务里）。
 * `zl_tick_isr` 只做 `zl_tick_ms++`（见 zl_rt_bare.c），在这里调用是安全的。 */
static void zl_c3_tick_cb(void *arg) {
  (void)arg;
  zl_tick_isr();
}
#endif

void zl_chip_tick_init(uint32_t hz) {
  if (hz == 0u || hz > ZL_SYSTIMER_CLK_HZ) {
    zl_panic("ESP32-C3 节拍：hz 必须在 1..16_000_000 之间");
  }
  uint32_t period = ZL_SYSTIMER_CLK_HZ / hz;
  if (period == 0u || period > ZL_TARGET0_PERIOD_MAX) {
    zl_panic("ESP32-C3 节拍：周期超出 TARGET0_PERIOD 的 26 位范围");
  }
  /* 时钟与计数器：开时钟 + 启用 UNIT0，并**放掉**"CPU 调试可停摆计数器"那两位
   *（默认值可能让计数器在 CPU 停顿时停住 —— 那样节拍会慢，且很难查）。 */
  ZL_SYSTIMER->CONF = ZL_SYSTIMER_CONF_CLK_EN | ZL_SYSTIMER_CONF_UNIT0_WORK_EN;
  (void)ZL_SYSTIMER->CONF;
  /* 计数器清零（SVD：UNIT0_LOAD_HI/LO 写值、UNIT0_LOAD 写 1 生效）——
   * 这样"毫秒数"与运行时 `zl_tick_ms`（zl_rt_init 里清 0）从同一个零点起算。 */
  ZL_SYSTIMER->UNIT0_LOAD_HI = 0u;
  ZL_SYSTIMER->UNIT0_LOAD_LO = 0u;
  ZL_SYSTIMER->UNIT0_LOAD = 1u;
  /* TARGET0 = period（首次到期点），周期模式，比较 UNIT0 */
  ZL_SYSTIMER->TARGET0_HI = 0u;
  ZL_SYSTIMER->TARGET0_LO = period;
  ZL_SYSTIMER->TARGET0_CONF = period | ZL_TARGET0_CONF_PERIOD_MODE;
  ZL_SYSTIMER->COMP0_LOAD = 1u; /* 装载生效 */
  ZL_SYSTIMER->CONF |= ZL_SYSTIMER_CONF_TARGET0_WORK_EN;
#if defined(CONFIG_IDF_TARGET_ESP32C3)
  /* IDF 构建：用 IDF 的 esp_timer 周期定时器驱动节拍（见文件顶部那段注释）。
   * 1/hz 秒 = 1e6/hz 微秒（hz = 1000 ⇒ 1000 µs）。
   * SYSTIMER 的 TARGET0 中断**不使能**（中断矩阵/派发表归 IDF，裸写收不到）。 */
  ZL_SYSTIMER->INT_CLR = ZL_SYSTIMER_INT_TARGET0;
  esp_timer_create_args_t args = {0};
  args.callback = &zl_c3_tick_cb;
  args.dispatch_method = ESP_TIMER_TASK;
  args.name = "zl_tick";
  esp_timer_handle_t timer = 0;
  if (esp_timer_create(&args, &timer) != 0) {
    zl_panic("ESP32-C3 节拍：esp_timer_create 失败");
  }
  if (esp_timer_start_periodic(timer, 1000000u / hz) != 0) {
    zl_panic("ESP32-C3 节拍：esp_timer_start_periodic 失败");
  }
#else
  /* 清悬挂 + 使能 SYSTIMER 侧的 TARGET0 中断 */
  ZL_SYSTIMER->INT_CLR = ZL_SYSTIMER_INT_TARGET0;
  ZL_SYSTIMER->INT_ENA = ZL_SYSTIMER_INT_TARGET0;
  /* 裸构建：启动文件把 `mtvec` 装成了我们自己的 trap 入口，直接写中断矩阵。
   * 把 SYSTIMER TARGET0 源映射到自选的 CPU 中断线，并打开它。
   * `CPU_INT_TYPE` 置 0 = 电平触发（SOC_SYSTIMER_INT_LEVEL = 1）。 */
  ZL_INTERRUPT_CORE0->SYSTIMER_TARGET0_INT_MAP = ZL_SYSTIMER_CPU_INT_LINE;
  ZL_INTERRUPT_CORE0->CPU_INT_TYPE &= ~(1u << ZL_SYSTIMER_CPU_INT_LINE);
  /* 优先级：SVD 里 CPU_INT_PRI_0..31 是连续偏移（0x114 起、步长 4），按线号索引。
   * 给 1（最低的**可用**优先级）；阈值寄存器 CPU_INT_THRESH 保持默认 0。 */
  ((volatile uint32_t *)&ZL_INTERRUPT_CORE0->CPU_INT_PRI_0)[ZL_SYSTIMER_CPU_INT_LINE] = 1u;
  ZL_INTERRUPT_CORE0->CPU_INT_ENABLE |= (1u << ZL_SYSTIMER_CPU_INT_LINE);
#endif
}

/* 单调毫秒：读 SYSTIMER UNIT0（52 位：高 20 位 + 低 32 位），按 16 MHz 换算。
 *
 * 读之前必须先"锁存"（UNIT0_OP.TIMER_UNIT0_UPDATE 写 1），再等
 * TIMER_UNIT0_VALUE_VALID —— 否则高/低 32 位可能来自两个不同的计数时刻
 *（这正是厂商把这个流程写进 SVD 的原因）。 */
uint32_t zl_chip_tick_ms(void) {
  ZL_SYSTIMER->UNIT0_OP = ZL_UNIT0_OP_UPDATE;
  uint32_t guard = 1000u;
  while (((ZL_SYSTIMER->UNIT0_OP & ZL_UNIT0_OP_VALUE_VALID) == 0u) && guard > 0u) {
    guard--;
  }
  if (guard == 0u) {
    zl_panic("ESP32-C3 SYSTIMER：计数锁存未就绪（VALUE_VALID 一直为 0）");
  }
  uint64_t ticks = ((uint64_t)(ZL_SYSTIMER->UNIT0_VALUE_HI & 0xFFFFFu) << 32) |
                   (uint64_t)ZL_SYSTIMER->UNIT0_VALUE_LO;
  /* 常量除法：clang 会展开成乘加，**不会**拉 `__udivdi3`（`-nostdlib` 下没有 libgcc）。
   * 实测：`clang --target=riscv32-unknown-none-elf -O0/-O2` 的目标文件里没有未定义符号。 */
  return (uint32_t)(ticks / (ZL_SYSTIMER_CLK_HZ / 1000u));
}

/* ── 软复位：RTC_CNTL.OPTIONS0.SW_SYS_RST（SVD 给的 bit31）── */
void zl_chip_reset(void) {
  ZL_RTC_CNTL->OPTIONS0 |= (1u << 31);
  /* 复位若没生效（时钟域异常等），**停机**而不是继续跑：继续跑会得到"看起来复位了"的假象。 */
  for (;;) {
    __asm__ volatile("nop");
  }
}

/* ── 关掉 IDF 启动链留下的看门狗（**进语言层超级循环之前**必须做）──
 *
 * 为什么必须关：ZL 的真机档把 CPU 整个交给 `zl_main` 的超级循环 —— 不建 FreeRTOS 任务、
 * 也不喂 IDF 的 INT WDT。而 IDF 的启动链（`call_start_cpu0` → … → `app_main`）在把控制权
 * 交出来之前已经按 `vendor/idf/sdkconfig.h` 启用了两只：
 *   · INT WDT：`CONFIG_ESP_INT_WDT 1` / `CONFIG_ESP_INT_WDT_TIMEOUT_MS 300`（同文件 :593-594），
 *     由 FreeRTOS 的 tick 钩子喂；超级循环不跑调度器 ⇒ 300 ms 后必定
 *     `Guru Meditation Error: Core 0 panic'ed (Interrupt wdt timeout on CPU0)` 并软复位
 *     （关之前真板抓到的原始字节见 `docs/15` §S51）。
 *   · RTC WDT / 引导期看门狗：`CONFIG_BOOTLOADER_WDT_ENABLE 1`（同文件 :269-270）。
 *
 * 关法与写保护钥匙（**逐条有来源**）：
 *   · 钥匙 `0x50D83AA1` = `RTC_CNTL_WDT_WKEY`；解锁 → 清 `WDTCONFIG0` → 重新上锁，
 *     就是 IDF `components/hal/wdt_hal_iram.c` 的 `wdt_hal_disable()` 干的事；
 *   · 同一份事实本仓库已经在探针侧实现过一次：`crates/zl-esp-rom/src/lib.rs:905-914`
 *     的 `disable_watchdogs()`（出处：esptool v4.8.1 `targets/esp32c3.py` 的
 *     `disable_watchdogs`，入库副本见 `packages/probe/zhul/esp32c3-serial/vendor/`）；
 *   · 寄存器地址与字段偏移全部来自本包 `registers.h`（ESP32-C3 SVD）：RTC_CNTL 基址
 *     0x60008000 的 `WDTCONFIG0` = +0x90、`WDTWPROTECT` = +0xA8；TIMG0 基址 0x6001F000
 *     的 `WDTCONFIG0` = +0x48、`WDTWPROTECT` = +0x64。下面用编译期断言钉住这 4 个偏移：
 *     SVD 换了会**编不过**，而不是静默写错寄存器；
 *   · TIMG0 的 WDT 正是 INT WDT 用的那只（IDF `soc/timer_group_reg.h` 的
 *     `TIMG_WDTCONFIG0_REG` = 0x48、`TIMG_WDTWPROTECT_REG` = 0x64）。
 *
 * 宿主档（`ZL_CHIP_HOST_TEST`）不编：假外设不该被写 0x60008000。 */
#ifndef ZL_CHIP_HOST_TEST
#define ZL_WDT_WKEY 0x50D83AA1u
#define ZL_SWD_WKEY 0x8F1D312Au
/* 偏移断言（任意版本 C 都能过的写法：条件为假时数组长度为 -1）*/
typedef char zl_wdt_assert_rtc_config0[(__builtin_offsetof(zl_rtc_cntl_t, WDTCONFIG0) == 0x90) ? 1 : -1];
typedef char zl_wdt_assert_rtc_wprot[(__builtin_offsetof(zl_rtc_cntl_t, WDTWPROTECT) == 0xA8) ? 1 : -1];
typedef char zl_wdt_assert_rtc_swdconf[(__builtin_offsetof(zl_rtc_cntl_t, SWD_CONF) == 0xAC) ? 1 : -1];
typedef char zl_wdt_assert_rtc_swdwprot[(__builtin_offsetof(zl_rtc_cntl_t, SWD_WPROTECT) == 0xB0) ? 1 : -1];
typedef char zl_wdt_assert_timg_config0[(__builtin_offsetof(zl_timg0_t, WDTCONFIG0) == 0x48) ? 1 : -1];
typedef char zl_wdt_assert_timg_wprot[(__builtin_offsetof(zl_timg0_t, WDTWPROTECT) == 0x64) ? 1 : -1];

/* 三只一起关：RTC(RWDT)、TIMG0、TIMG1 的 MWDT，外加「超级看门狗」SWD 的自动喂狗。
 * 只关其中一两只时真板仍会 panic（第一版只关了 RTC+TIMG0，300 ms 后照样
 * `Interrupt wdt timeout on CPU0` —— 原始字节见 docs/15 §S51.3），所以按 IDF 三只
 * 都关；SWD 按 esptool 的做法开自动喂狗而不是关掉（它同时负责别的复位保护）。 */
void zl_chip_disable_watchdogs(void) {
  ZL_RTC_CNTL->WDTWPROTECT = ZL_WDT_WKEY;
  ZL_RTC_CNTL->WDTCONFIG0 = 0u;
  ZL_RTC_CNTL->WDTWPROTECT = 0u;
  ZL_TIMG0->WDTWPROTECT = ZL_WDT_WKEY;
  ZL_TIMG0->WDTCONFIG0 = 0u;
  ZL_TIMG0->WDTWPROTECT = 0u;
  ZL_TIMG1->WDTWPROTECT = ZL_WDT_WKEY;
  ZL_TIMG1->WDTCONFIG0 = 0u;
  ZL_TIMG1->WDTWPROTECT = 0u;
  ZL_RTC_CNTL->SWD_WPROTECT = ZL_SWD_WKEY;
  ZL_RTC_CNTL->SWD_CONF |= (1u << 31);
  ZL_RTC_CNTL->SWD_WPROTECT = 0u;
}
#endif /* !ZL_CHIP_HOST_TEST */

/* ── RISC-V trap / 中断分发（启动文件的通用入口把 mcause/mepc 交到这里）──
 *
 * 本包目前只使能了 **SYSTIMER TARGET0** 一个中断源：
 *   - 中断（mcause 最高位 = 1）且 INT_ST 有 TARGET0 → 清源 + `zl_tick_isr()` 推进节拍；
 *   - 其它中断源 / 异常 → **点名停机**（不假装处理了 —— 异常若原样 mret 会原地再 trap）。
 */
void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc) {
  (void)mepc;
  if ((mcause & 0x80000000u) == 0u) {
    zl_panic("ESP32-C3：CPU 异常（本包只处理 SYSTIMER TARGET0 节拍中断）");
  }
  if ((ZL_SYSTIMER->INT_ST & ZL_SYSTIMER_INT_TARGET0) != 0u) {
    ZL_SYSTIMER->INT_CLR = ZL_SYSTIMER_INT_TARGET0; /* 电平中断：不清会立刻再来一次 */
    zl_tick_isr();
    return;
  }
  zl_panic("ESP32-C3：未实现的中断源（本包只接管 SYSTIMER TARGET0）");
}

/* ── 数字 GPIO 输出 ──
 *
 * 事实来源（三条，都是厂商/上游原文）：
 *  1. **置位/清位是单次写**：esp-idf `components/hal/esp32c3/include/hal/gpio_ll.h` 的
 *     `gpio_ll_set_level()` = `hw->out_w1ts = 1 << gpio_num` / `hw->out_w1tc = …`
 *     （寄存器名与偏移来自 SVD 生成物：`ZL_GPIO->OUT_W1TS / OUT_W1TC`）。
 *  2. **输出使能**：同文件 `gpio_ll_output_enable()` = `hw->enable_w1ts = 1 << gpio_num`。
 *  3. **引脚功能选择**：同文件 `gpio_ll_func_sel()` = `PIN_FUNC_SELECT(IO_MUX_GPIO0_REG +
 *     gpio_num*4, func)`，`PIN_FUNC_GPIO = 1` ⇒ IO_MUX 每个引脚的 `MCU_SEL` 写 1
 *     （`ZL_IO_MUX->GPIO0 + gpio`，SVD 给的是 `GPIO%s` 数组、步长 4）。
 *     另外 **必须**把 GPIO 矩阵的输出选择写成 `SIG_GPIO_OUT_IDX`
 *     （esp-idf `gpio_ll_output_disable()` 把 `FUNC0_OUT_SEL_CFG + gpio*4` 写回它）。
 *
 *     **这个值是 128，不是 256 —— 之前这里写错了。** 依据（两条，都是原文）：
 *     ① `components/soc/esp32c3/include/soc/gpio_sig_map.h`：`#define SIG_GPIO_OUT_IDX 128`；
 *     ② `components/soc/esp32c3/include/soc/gpio_reg.h`：`GPIO_FUNC0_OUT_SEL` 是 **8 位**
 *        `bitpos:[7:0]`、`default: 8'h80`，而 bit8/9/10 分别是 `OUT_INV_SEL`/`OEN_SEL`/
 *        `OEN_INV_SEL`。写 0x100 会把 `OUT_INV_SEL` 置 1、`OUT_SEL` 变成 0（指向别的外设，
 *        复位值 0x80 恰好就是"输出取 GPIO_OUT_REG"）—— 也就是**输出会反相并且选错信号源**。
 *        所以那个 256 是 ESP32/S2/S3 的取值（那边字段是 9 位），照抄到 C3 是错的。
 *
 * 端口号用芯片包 `chip.toml` 的命名约定：端口 A = GPIO0..15、端口 B = GPIO16..21
 *（这颗芯片只有一个 GPIO 外设，"两个端口"只是zhul引脚模型的 (端口,位) 记法）。 */
#define ZL_C3_SIG_GPIO_OUT_IDX 0x80u
#define ZL_C3_MCU_SEL_GPIO 1u
#define ZL_C3_FUN_DRV_SHIFT 10u
#define ZL_C3_FUN_DRV_DEFAULT 2u /* 约 20mA（esp-idf 的 GPIO_DRIVE_CAP_2） */
/* IO_MUX 的输入使能与上下拉（来源：esp-idf `soc/esp32c3/include/soc/io_mux_reg.h`
 * 的 `FUN_IE (BIT(9))` / `FUN_PU (BIT(8))` / `FUN_PD (BIT(7))`）。 */
#define ZL_C3_FUN_PD (1u << 7)
#define ZL_C3_FUN_PU (1u << 8)
#define ZL_C3_FUN_IE (1u << 9)

/* 端口号 = **编译器**的字母序编号（A=0、B=1）。这颗芯片的 SVD 里外设就叫 `GPIO`
 *（不是 `GPIOx`），所以 `registers.h` 不生成 `ZL_PORT_*`（那是按 `GPIOx` 名推导的）；
 * 这里直接写编译器的编号，并说明它与 chip.toml 的命名约定（A=GPIO0..15、B=GPIO16..21）
 * 是同一件事。 */
#define ZL_C3_PORT_A 0u
#define ZL_C3_PORT_B 1u

static uint32_t zl_c3_gpio_num(uint8_t port, uint8_t bit) {
  /* 换算只有一处实现（`drivers.h` 的 `zl_c3_gpio_of()`，宿主上可单独测）；
   * 这里保留"非法 → 0xFFFFFFFF"的形状，与既有 GPIO/UART 代码的判据一致。 */
  int n = zl_c3_gpio_of(port, bit);
  return (n < 0) ? 0xFFFFFFFFu : (uint32_t)n;
}

void zl_gpio_init_pin(uint8_t port, uint8_t bit) {
  uint32_t n = zl_c3_gpio_num(port, bit);
  if (n > 21u) {
    /* 编译器已按芯片包的引脚表校验过；走到这里说明包与驱动不一致 —— 点名，不静默写错寄存器 */
    zl_panic("ESP32-C3 GPIO：端口/位号不在芯片包的引脚表里（GPIO0..21）");
  }
  /* GPIO 矩阵：该引脚的输出 = GPIO_OUT_REG（见上面第 3 条；复位值不是它） */
  ((volatile uint32_t *)&ZL_GPIO->FUNC0_OUT_SEL_CFG)[n] = ZL_C3_SIG_GPIO_OUT_IDX;
  /* IO_MUX：MCU_SEL = 1（GPIO 功能）＋ 驱动能力 2；输入使能（FUN_IE = bit9）留下，
   * 这样同一个引脚也能被回读（双向，和 esp-idf 的默认配置一致） */
  {
    volatile uint32_t *mux = ((volatile uint32_t *)&ZL_IO_MUX->GPIO0) + n;
    *mux = (*mux & ~0x7u) | ZL_C3_MCU_SEL_GPIO;
    *mux = (*mux & ~(0x3u << ZL_C3_FUN_DRV_SHIFT)) | (ZL_C3_FUN_DRV_DEFAULT << ZL_C3_FUN_DRV_SHIFT);
    *mux |= (1u << 9); /* FUN_IE：输入使能 */
  }
  ZL_C3_WR32(&ZL_GPIO->ENABLE_W1TS, (1u << n)); /* 输出使能（W1TS：写 1 置位） */
}

void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value) {
  uint32_t n = zl_c3_gpio_num(port, bit);
  if (n > 21u) {
    return;
  }
  if (value != 0u) {
    ZL_C3_WR32(&ZL_GPIO->OUT_W1TS, (1u << n));
  } else {
    ZL_C3_WR32(&ZL_GPIO->OUT_W1TC, (1u << n));
  }
}

/* ── 输入引脚配置 + 读电平（docs/15 S28）──
 *
 * 事实来源：
 *   - IO_MUX 字段：esp-idf `soc/esp32c3/include/soc/io_mux_reg.h` 的
 *     `FUN_IE(BIT(9))` / `FUN_PU(BIT(8))` / `FUN_PD(BIT(7))` / `MCU_SEL(bitpos 12)`；
 *   - 上下拉的写法：`hal/esp32c3/include/hal/gpio_ll.h` 的 `gpio_ll_pullup_en()` →
 *     `PIN_FUNC_SELECT` 那一族宏走 IO_MUX 的 `FUN_PU`/`FUN_PD`（同一份头的 `PIN_PULLUP_EN`）；
 *     两个都清 = 浮空。
 *   - 读电平：同文件 `gpio_ll_get_level()` = `(hw->in.data >> gpio_num) & 0x1`
 *     ⇒ 读 **`GPIO_IN`**（SVD 生成物的 `ZL_GPIO->IN`）。
 *   - **输出要使能关掉**：输入脚不能同时驱动（`gpio_ll_output_disable()` 写
 *     `ENABLE_W1TC` 并把矩阵输出选择写回 `SIG_GPIO_OUT_IDX`）—— 否则芯片会和外部信号较劲，
 *     读到的电平就与接线无关了（那正是 S28 那个 bug 的现象）。 */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull) {
  uint32_t n = zl_c3_gpio_num(port, bit);
  if (n > 21u) {
    zl_panic("ESP32-C3 GPIO：端口/位号不在芯片包的引脚表里（GPIO0..21）");
  }
  /* 该脚不驱动：关输出使能 + 把矩阵输出选择还回 GPIO_OUT_REG（不再指向本脚输出） */
  ((volatile uint32_t *)&ZL_GPIO->FUNC0_OUT_SEL_CFG)[n] = ZL_C3_SIG_GPIO_OUT_IDX;
  ZL_C3_WR32(&ZL_GPIO->ENABLE_W1TC, (1u << n));
  {
    volatile uint32_t *mux = ((volatile uint32_t *)&ZL_IO_MUX->GPIO0) + n;
    volatile uint32_t v = *mux;
    v = (v & ~0x7u) | ZL_C3_MCU_SEL_GPIO; /* MCU_SEL = GPIO 功能 */
    v &= ~(ZL_C3_FUN_PU | ZL_C3_FUN_PD);  /* 先清上下拉，再按声明设置 */
    if (pull == ZL_PULL_UP) {
      v |= ZL_C3_FUN_PU;
    } else if (pull == ZL_PULL_DOWN) {
      v |= ZL_C3_FUN_PD;
    }
    v |= ZL_C3_FUN_IE; /* 输入使能 */
    *mux = v;
  }
}

uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit) {
  uint32_t n = zl_c3_gpio_num(port, bit);
  if (n > 21u) {
    return 0u;
  }
  return (uint8_t)((ZL_GPIO->IN >> n) & 1u);
}

/* ── LEDC（PWM）──
 *
 * 事实来源（逐条，全部来自厂商 SVD 或 esp-idf 的 HAL 源码；本文件不凭记忆写位号）：
 *
 *  1. **寄存器与位号 → 厂商 SVD**（`vendor/esp32c3.svd` 的 `LEDC` 外设，
 *     用 `zl svd` 的同一套解析规则取；注意这几个是 `<dim>` 数组寄存器）：
 *     - `TIMER%s_CONF`：`DUTY_RES [3:0]`（4 位）、`CLK_DIV [21:4]`（**18 位**）、
 *       `PAUSE [22]`、`RST [23]`、`TICK_SEL [24]`、`PARA_UP [25]`
 *     - `CH%s_CONF0`：`TIMER_SEL [1:0]`、`SIG_OUT_EN [2]`、`IDLE_LV [3]`、`PARA_UP [4]`
 *     - `CH%s_DUTY`：`DUTY [18:0]`（19 位）
 *     - `CONF`：`APB_CLK_SEL [1:0]`、`CLK_EN [31]`
 *     - 步长：`CH%s_*` 为 0x14（每通道 5 个寄存器）、`TIMER%s_*` 为 8（见 SVD 的
 *       `<dimIncrement>`），而 SVD 生成物里两边都是**平铺**的 `CH0_CONF0 … CH5_DUTY_R` /
 *       `TIMER0_CONF …`，所以本文件按名字访问，不自己算步长。
 *  2. **时钟源取值 → esp-idf** `components/hal/esp32c3/include/hal/ledc_ll.h` 的
 *     `ledc_ll_set_slow_clk_sel()`：`APB → 1`、`RC_FAST → 2`、`XTAL → 3`。
 *  3. **分频字段是定点 8 位小数 → esp-idf** `hal/esp32c3/include/hal/ledc_ll.h` 的
 *     `ledc_ll_set_clock_divider()` 直接写 `conf.clock_divider`，而
 *     `ledc_ll_set_duty_resolution()` 写 `conf.duty_resolution`；两者都是
 *     `soc/ledc_struct.h` 里的位域（与 SVD 的 `CLK_DIV`/`DUTY_RES` 同一位置）。
 *     **接口单位**按 esp-idf `ledc_hal_set_clock_divider()` 的语义：
 *     `div_param = (src_clk_freq << 8) / (freq << duty_resolution)` —— `<< 8` 就是那 8 位小数，
 *     所以 `CLK_DIV` 字段里存的**就是** `div_param`（不再乘 256）。
 *  4. **引脚路由 → esp-idf** `soc/esp32c3/include/soc/gpio_sig_map.h`：
 *     `LEDC_LS_SIG_OUT0_IDX = 45 … LEDC_LS_SIG_OUT5_IDX = 50`；
 *     写 GPIO 矩阵的 `FUNCn_OUT_SEL_CFG`（与数字 GPIO 同一个寄存器、同一个偏移算法）。
 *  5. **输出使能/空闲电平 → SVD 的 `CH%s_CONF0`**：`SIG_OUT_EN [2]` 使能该通道输出；
 *     空闲电平稳态取低（`IDLE_LV [3] = 0`，也是复位值），避免上电瞬间把脚拉高。
 *
 * **本包只把 LEDC 当"给定频率的 PWM 输出"用**：一个通道绑一个定时器 0、分辨率固定 10 位
 *（`ZL_C3_LEDC_DUTY_RES`）、时钟源固定 APB。**没有**实现渐变（fade）、多个定时器、
 * 输入捕获 —— 那些没有用到，也没有来源要求它们。
 *
 * **频率精度的前提**：APB 时钟。本包**不实现 CPU/APB 时钟树**（缺 TRM 的 SYSTEM/RTC_CNTL
 * 章节，见 SOURCE 的「未核实」），所以 40 MHz 是复位默认档的假设 —— 一旦时钟树被配上，
 * 这里的分频要跟着改。这条**未验证**（硅上没有验证过任何一路 PWM）。 */
#define ZL_C3_LEDC_CLK_EN (1u << 31)
#define ZL_C3_LEDC_APB_CLK_SEL 1u /* APB */
#define ZL_C3_LEDC_LS_SIG_OUT0_IDX 45u
/* GPIO 矩阵输出配置寄存器的 `INV_SEL`（bit8）——task-53 的 PWM 输出极性用它：
 * SVD `FUNC%s_OUT_SEL_CFG` 的 `INV_SEL` bitOffset 8（svd:10222-10226，
 * 原文「set this bit to invert output signal.1:invert.0:not invert.」）。 */
#define ZL_C3_GPIO_OUT_INV (1u << 8)
#define ZL_C3_LEDC_DUTY_RES 10u
#define ZL_C3_LEDC_APB_HZ 40000000u /* 复位默认档：XTAL 直通 APB（未核实，见上） */
/* SVD `CH%s_CONF0`：SIG_OUT_EN [2] */
#define ZL_C3_LEDC_CH_SIG_OUT_EN (1u << 2)

static volatile uint32_t *zl_c3_ledc_timer_conf(uint32_t t) {
  return &((volatile uint32_t *)&ZL_LEDC->TIMER0_CONF)[t * 2u];
}
static volatile uint32_t *zl_c3_ledc_ch_conf(uint32_t c) {
  return &((volatile uint32_t *)&ZL_LEDC->CH0_CONF0)[c * 5u];
}
static volatile uint32_t *zl_c3_ledc_ch_duty(uint32_t c) {
  return &((volatile uint32_t *)&ZL_LEDC->CH0_CONF0)[c * 5u] + 2u;
}

/* 定时器配置寄存器值的编码在 `drivers.h` 的 `zl_c3_ledc_timer_conf_value()`
 * （纯函数，宿主上也能编能测）—— **只有一处实现**，这里不再抄一遍。 */

void zl_pwm_init_pin(uint8_t port, uint8_t bit, uint32_t hz) {
  uint32_t n = zl_c3_gpio_num(port, bit);
  if (n > 21u || hz == 0u) {
    zl_panic("ESP32-C3 PWM：该引脚不在引脚表里（GPIO0..21）或频率为 0");
  }
  uint32_t conf = zl_c3_ledc_timer_conf_value(ZL_C3_LEDC_APB_HZ, hz, ZL_C3_LEDC_DUTY_RES);
  /* 分频值 <= 255（整数部分为 0）时 LEDC 的分频**无效** ⇒ 这个频率超出该量化档能产生的
   * 范围，点名停机（依据：esp-idf `driver/ledc/ledc.c` 的
   * `LEDC_IS_DIV_INVALID(div) ((div) <= LEDC_LL_FRACTIONAL_MAX || …)`）。 */
  if (conf == 0u || zl_c3_ledc_clk_div(ZL_C3_LEDC_APB_HZ, hz, ZL_C3_LEDC_DUTY_RES) <= 255u) {
    zl_panic("ESP32-C3 PWM：该频率超出 LEDC 在 10 位量化档下能产生的范围");
  }
  /* 时钟：开 LEDC 时钟（CONF.CLK_EN）、慢速时钟源选 APB（CONF.APB_CLK_SEL） */
  ZL_LEDC->CONF = (1u << ZL_LEDC_CONF_CLK_EN_SHIFT) | ZL_LEDC_SLOW_CLK_APB;
  /* 引脚复用：IO_MUX 的 MCU_SEL = 1（GPIO 功能）＋ 输入使能；
   * GPIO 矩阵把 LEDC 通道 n 的输出接到本脚（`LEDC_LS_SIG_OUT0_IDX + n`） */
  {
    volatile uint32_t *mux = ((volatile uint32_t *)&ZL_IO_MUX->GPIO0) + n;
    volatile uint32_t v = *mux;
    v = (v & ~0x7u) | ZL_C3_MCU_SEL_GPIO;
    v &= ~(ZL_C3_FUN_PU | ZL_C3_FUN_PD);
    v |= ZL_C3_FUN_IE;
    *mux = v;
  }
  ((volatile uint32_t *)&ZL_GPIO->FUNC0_OUT_SEL_CFG)[n] = ZL_LEDC_LS_SIG_OUT0_IDX + n;
  /* 定时器 0 的分辨率与分频；通道 n 输出使能（TIMER_SEL = 0 是复位值，绑的就是定时器 0） */
  *zl_c3_ledc_timer_conf(0u) = conf;
  *zl_c3_ledc_ch_duty(n) = 0u;
  *zl_c3_ledc_ch_conf(n) = (1u << ZL_LEDC_CH_CONF0_SIG_OUT_EN_SHIFT);
}

/* ── PWM 扩展接口（2026-11-03）：输出极性 invert（task-53）────────────────────
 *
 * 老接口 `zl_pwm_init_pin()` / `zl_pwm_write_pin()` 逐字保留（默认 = 非反相，产物不变）。
 * 极性位：GPIO 矩阵输出配置 `GPIO_FUNCn_OUT_SEL_CFG` 的 `INV_SEL`（bit8）。
 * SVD 出处：本包 `vendor/esp32c3.svd` 的 `FUNC%s_OUT_SEL_CFG`（offset 0x554，
 * svd:10208-10212）—— `OUT_SEL` bitOffset 0 width 8（svd:10215-10218）、
 * `INV_SEL` bitOffset 8 width 1（svd:10222-10226，原文「set this bit to invert output
 * signal.1:invert.0:not invert.」）、`OEN_SEL`/`OEN_INV_SEL`（svd:10229-10241）。
 * 本包 `zl_pwm_init_pin()` 第 434 行已在同一个寄存器里写 `OUT_SEL = LEDC_LS_SIG_OUT0_IDX+n`；
 * 这里读-改-写、只动 bit8（保留 OUT_SEL/OEN_SEL/OEN_INV_SEL），不碰 LEDC 占空比语义。
 * **出处等级**：SVD 明确写了 1=invert/0=not invert ⇒ 不是推断；**真板未验证 ✗**。
 * 占空比语义不变（percent 仍是高电平占比；反相由 GPIO 矩阵输出反相器完成）。 */
void zl_pwm_init_pin_ex(uint8_t port, uint8_t bit, uint32_t hz, uint8_t invert) {
  uint32_t n = zl_c3_gpio_num(port, bit);
  volatile uint32_t *cfg;
  uint32_t v;
  zl_pwm_init_pin(port, bit, hz); /* 老路径：引脚表/频率校验、IO_MUX、OUT_SEL、LEDC 配置 */
  if (n > 21u) {
    zl_panic("ESP32-C3 PWM：该引脚不在引脚表里（GPIO0..21）");
  }
  cfg = &((volatile uint32_t *)&ZL_GPIO->FUNC0_OUT_SEL_CFG)[n];
  v = *cfg;
  if (invert != 0u) {
    v |= ZL_C3_GPIO_OUT_INV; /* 反相：GPIO 矩阵输出反相器开 */
  } else {
    v &= ~ZL_C3_GPIO_OUT_INV; /* 非反相 */
  }
  *cfg = v;
}

void zl_pwm_write_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t percent) {
  uint32_t n = zl_c3_gpio_num(port, bit);
  if (n > 21u) {
    zl_panic("ESP32-C3 PWM：该引脚不在引脚表里");
  }
  /* `hz` 与 init 时不一致 ⇒ 调用方要的是"运行期改频率"，而 LEDC 的定时器由多个通道共享、
   * 本包不支持改。**点名停机**，不装作改了（那会得到与期望不符的波形）。 */
  if (hz != 0u) {
    volatile uint32_t cur = *zl_c3_ledc_timer_conf(0u);
    uint32_t want = zl_c3_ledc_timer_conf_value(ZL_C3_LEDC_APB_HZ, hz, ZL_C3_LEDC_DUTY_RES);
    uint32_t mask = ZL_LEDC_TIMER_CONF_CLK_DIV_MASK << ZL_LEDC_TIMER_CONF_CLK_DIV_SHIFT;
    if ((cur & mask) != (want & mask)) {
      zl_panic("ESP32-C3 PWM：不支持运行期改频率（LEDC 定时器由通道共享）");
    }
  }
  /* 占空比按量化档换算：`duty = max_duty * percent / 100`（esp-idf 的
   * `ledc_ll_set_duty_int_part()` 就是把 duty 写进 `CHn_DUTY.DUTY`；
   * `max_duty = 1 << duty_res` 来自同一份头的 `ledc_ll_get_max_duty()`）。
   * 非零占空比至少给 1 个计数（与另两颗芯片包同一条约定）。 */
  uint32_t max_duty = 1u << ZL_C3_LEDC_DUTY_RES;
  uint32_t duty = (max_duty * (uint32_t)percent) / 100u;
  if (percent > 0u && duty == 0u) {
    duty = 1u;
  }
  *zl_c3_ledc_ch_duty(n) = duty & ZL_LEDC_CH_DUTY_MASK;
}

/* ── 内置 USB Serial/JTAG（USB-C 口）：控制台**镜像**输出 ──
 *
 * 为什么需要它：这块板（合宙 AirM2M CORE ESP32-C3）的 USB-C 直连芯片**内置的
 * USB Serial/JTAG**（GPIO19=D+ / GPIO18=D−，见 esp-idf v5.1.4
 * `docs/en/api-guides/usb-serial-jtag-console.rst` 的 "Hardware Requirements" 表），
 * **不是** UART0 —— UART0 只引到排针（GPIO21=U0TXD，见板级包
 * `packages/board/air2m/core_esp32c3/src/lib.zl` 的 `uart1` 一行）。所以只写 UART0 的
 * 数据寄存器时，USB 口上**一个字节也没有**（真板实测 0 字节，记录见 docs/15）。
 *
 * 事实来源（全部 esp-idf **v5.1.4** 原文，逐条给了 `文件:行`；URL/ref/SHA-256 见 SOURCE）：
 *   · 基址 0x60043000：`components/soc/esp32c3/include/soc/reg_base.h:46`
 *     `#define DR_REG_USB_SERIAL_JTAG_BASE 0x60043000`（本包 `registers.h` 的
 *     `ZL_USB_DEVICE` 同址，结构体 `zl_usb_device_t` 的字段偏移与这份头逐条对得上）。
 *   · `EP1`（+0x00）：写低 8 位 = 把一字节压进 TX FIFO
 *     —— `components/soc/esp32c3/include/soc/usb_serial_jtag_reg.h:20`、位域
 *     `USB_SERIAL_JTAG_RDWR_BYTE bitpos:[8:0]` 同文件 `:226`。
 *   · `EP1_CONF`（+0x04）：`WR_DONE bit0`（WT，写 1 =「这批写完了，交给主机」）同文件 `:229`；
 *     `SERIAL_IN_EP_DATA_FREE bit1`（RO，1 = TX FIFO 还有空位）同文件 `:239`。
 *   · FIFO 64 字节：`components/hal/esp32c3/include/hal/usb_serial_jtag_ll.h:24`
 *     `#define USB_SERIAL_JTAG_PACKET_SZ_BYTES 64`；写满 64 字节硬件自动 flush
 *     （同文件 `:169-175` 的 `usb_serial_jtag_ll_txfifo_flush()` 注释）。
 *   · **时钟与 pad 不必另外开**：`SYSTEM_USB_DEVICE_CLK_EN`（`PERIP_CLK_EN0` 的 bit23）
 *     复位值 `default: 1'b1`（`components/soc/esp32c3/include/soc/system_reg.h:133-135`）；
 *     `USB_PAD_ENABLE`（`CONF0` 的 bit14）复位值也 `default: 1`（同 `usb_serial_jtag_reg.h:136-140`）。
 *
 * 为什么是「镜像」（UART0 与 USB 都写）而不是「只写 USB」：IDF 自己的 panic 就
 * 这么干 —— `components/esp_system/panic.c:121-133`（v5.1.4）在 `CONFIG_ESP_CONSOLE_UART`
 * 与 `CONFIG_ESP_CONSOLE_SECONDARY_USB_SERIAL_JTAG` 同时为真时**两边都写**；同目录
 * `vendor/idf/sdkconfig` 正是这个组合（UART0 主 + USB 次）。
 *
 * 没接主机时：一批写完后 `SERIAL_IN_EP_DATA_FREE` 会一直是 0（主机不来取），后续字节
 * **丢弃**（不阻塞主循环）—— 与 `panic.c:105-107` 的注释同一个现象（"no host listening"）。
 * 以 `\n` 结尾的短行会立刻 flush，所以开机横幅会留在 FIFO 里等主机来取。
 *
 * 开关：`CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED`（由 `vendor/idf/sdkconfig.h` 给，
 * `-include` 进每个编译单元）。它的 Kconfig 定义见 esp-idf v5.1.4
 * `components/esp_system/Kconfig:270-273`（`default y if ESP_CONSOLE_USB_SERIAL_JTAG ||
 * ESP_CONSOLE_SECONDARY_USB_SERIAL_JTAG`）。没有这个宏时（例如不链 IDF 的裸构建）
 * 这段整段不编 —— 那些构建的行为**逐字不变**。 */
#if defined(CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED)
#define ZL_C3_USJ_WR_DONE (1u << 0)
#define ZL_C3_USJ_IN_EP_DATA_FREE (1u << 1)
#define ZL_C3_USJ_FIFO_LEN 64u

static uint8_t zl_c3_usj_buf[ZL_C3_USJ_FIFO_LEN];
static uint32_t zl_c3_usj_len;

/* 把攒下的字节交给主机；主机上次还没取走就**丢弃**整批（不无限等）。 */
static void zl_c3_usj_flush(void) {
  if (zl_c3_usj_len == 0u) {
    return;
  }
  uint32_t i = 0u;
  while (i < zl_c3_usj_len) {
    if ((ZL_USB_DEVICE->EP1_CONF & ZL_C3_USJ_IN_EP_DATA_FREE) == 0u) {
      break; /* 主机没在取：剩下的丢掉（不阻塞，也不假装发出去了） */
    }
    ZL_USB_DEVICE->EP1 = (uint32_t)zl_c3_usj_buf[i];
    i++;
  }
  if (i == zl_c3_usj_len) {
    ZL_USB_DEVICE->EP1_CONF |= ZL_C3_USJ_WR_DONE; /* 通知主机来取这一批 */
  }
  zl_c3_usj_len = 0u;
}

/* 控制台镜像写：按行（`\n`）或满 64 字节 flush。`printf`（`zl_esp_libc.c`）与
 * `dbg.println`（UART0 那一节）两条路都调它。 */
void zl_usb_console_write(const char *s, unsigned n) {
  for (unsigned i = 0; i < n; i++) {
    if (zl_c3_usj_len >= ZL_C3_USJ_FIFO_LEN) {
      zl_c3_usj_flush();
    }
    if (zl_c3_usj_len < ZL_C3_USJ_FIFO_LEN) {
      zl_c3_usj_buf[zl_c3_usj_len] = (uint8_t)s[i];
      zl_c3_usj_len++;
    }
    if (s[i] == '\n') {
      zl_c3_usj_flush();
    }
  }
}
#endif /* CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED */

/* ── UART0（真机档串口）──
 *
 * 事实来源（逐条，全部来自 esp-idf 与厂商 SVD，没有编造的位）：
 *   1. **引脚与复用**：`soc/esp32c3/include/soc/io_mux_reg.h`
 *      `PERIPHS_IO_MUX_U0RXD_U`（偏移 0x54 = GPIO20）、`PERIPHS_IO_MUX_U0TXD_U`（0x58 = GPIO21），
 *      `FUNC_U0RXD_U0RXD = 0` / `FUNC_U0TXD_U0TXD = 0` ⇒ **MCU_SEL = 0 就是 UART0 直连**。
 *      SVD 生成物里这两个偏移就是 `ZL_IO_MUX->GPIO20 / GPIO21`（`svd_offsets` 逐条核过）。
 *   2. **时钟源**：`uart_reg.h` 的 `UART_SCLK_SEL bitpos:[21:20]`，注释原文
 *      `1: 80Mhz 2: 8Mhz 3: XTAL`，**复位值就是 3**；`XTAL_CLK_FREQ = 40 MHz`
 *      （`soc/esp32c3/include/soc/soc.h`）。本包显式写 3，让波特率不依赖 CPU/APB 档位。
 *   3. **寄存器位**（同一份 `uart_reg.h`）：
 *      `UART_CLKDIV bitpos:[11:0]` / `UART_CLKDIV_FRAG bitpos:[23:20]`
 *      `UART_TXFIFO_CNT bitpos:[25:16]` / `UART_RXFIFO_CNT bitpos:[9:0]`（STATUS）
 *      `UART_FIFO` 低 8 位 = 收发数据（`UART_RXFIFO_RD_BYTE bitpos:[7:0]`）
 *      `CONF0`：`UART_BIT_NUM [3:2]`（3 = 8 位）、`UART_STOP_BIT_NUM [5:4]`（1 = 1 位）、
 *              `UART_TXFIFO_RST 18`、`UART_RXFIFO_RST 17`、`UART_MEM_CLK_EN 28`
 *      `INT_RAW`：`PARITY_ERR 2`、`FRM_ERR 3`、`RXFIFO_OVF 4`
 *      `CLK_CONF`：`UART_SCLK_EN 22`
 *   4. **外设时钟**：`soc/system_reg.h` 的 `SYSTEM_UART_CLK_EN (BIT(2))`（`system_reg.h` 里
 *      `PERIP_CLK_EN0` 的 bit2；`periph_defs.h` 的 `PERIPH_UART0_MODULE` 排第一）。
 *
 * **只实现 UART0 的这两个脚**：别的引脚（UART1 的任意脚路由）需要 GPIO 矩阵的
 * 引脚→信号选择策略 —— 信号索引是有的（esp-idf `gpio_sig_map.h` 的 `U1TXD_OUT_IDX = 9`），
 * 但"哪个脚当 U1TXD"是**板级事实**，本包没有这样的来源，所以**点名停机**而不是替用户选。 */
#define ZL_C3_UART_MCU_SEL_U0RXD 0u
#define ZL_C3_UART_MCU_SEL_U0TXD 0u
#define ZL_C3_UART_SCLK_XTAL 3u
#define ZL_C3_UART_SCLK_SEL_SHIFT 20u
#define ZL_C3_UART_SCLK_EN (1u << 22)
#define ZL_C3_UART_CONF0_BIT_NUM_8 (3u << 2)
#define ZL_C3_UART_CONF0_STOP_1 (1u << 4)
#define ZL_C3_UART_CONF0_TXFIFO_RST (1u << 18)
#define ZL_C3_UART_CONF0_RXFIFO_RST (1u << 17)
#define ZL_C3_UART_CONF0_MEM_CLK_EN (1u << 28)
#define ZL_C3_UART_STATUS_TXFIFO_CNT_SHIFT 16u
#define ZL_C3_UART_STATUS_RXFIFO_CNT_MASK 0x3FFu
#define ZL_C3_UART_INT_PARITY_ERR (1u << 2)
#define ZL_C3_UART_INT_FRM_ERR (1u << 3)
#define ZL_C3_UART_INT_RXFIFO_OVF (1u << 4)
#define ZL_C3_UART_SYSTEM_CLK_EN (1u << 2) /* SYSTEM_UART_CLK_EN */
#define ZL_C3_UART_XTAL_HZ 40000000u        /* XTAL_CLK_FREQ */

/* 引脚 → 角色：只有 UART0 的两个脚。返回 0 表示"不是本包实现的串口脚"。 */
static zl_uart0_t *zl_c3_uart_of(uint8_t port, uint8_t bit, uint8_t *is_tx) {
  if (port == ZL_C3_PORT_B && bit == 5u) { /* GPIO21 = U0TXD */
    *is_tx = 1u;
    return ZL_UART0;
  }
  if (port == ZL_C3_PORT_B && bit == 4u) { /* GPIO20 = U0RXD */
    *is_tx = 0u;
    return ZL_UART0;
  }
  return 0;
}

void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  uint8_t is_tx = 0u;
  zl_uart0_t *u = zl_c3_uart_of(port, bit, &is_tx);
  if (u == 0) {
    zl_panic("ESP32-C3 串口：该引脚不是本包实现的串口脚"
             "（只有 UART0 的 GPIO21=TX / GPIO20=RX，走 IO_MUX 直连）");
  }
  if (baud == 0u) {
    zl_panic("ESP32-C3 UART0：波特率不能为 0");
  }
  ZL_SYSTEM->PERIP_CLK_EN0 |= ZL_C3_UART_SYSTEM_CLK_EN;
  (void)ZL_SYSTEM->PERIP_CLK_EN0;
  /* 引脚复用：两个脚都要配（TX 与 RX 是同一路 UART 的两端），
   * 无论调用方先碰到哪一个，结果都一样 —— 所以这里一次把 U0TXD/U0RXD 都配好。 */
  {
    volatile uint32_t *mux_tx = ((volatile uint32_t *)&ZL_IO_MUX->GPIO0) + 21u;
    volatile uint32_t *mux_rx = ((volatile uint32_t *)&ZL_IO_MUX->GPIO0) + 20u;
    *mux_tx = (*mux_tx & ~0x7u) | ZL_C3_UART_MCU_SEL_U0TXD;
    *mux_rx = (*mux_rx & ~0x7u) | ZL_C3_UART_MCU_SEL_U0RXD;
    *mux_rx |= (1u << 9); /* FUN_IE：RX 要输入使能 */
  }
  u->CLK_CONF = (u->CLK_CONF & ~(0x3u << ZL_C3_UART_SCLK_SEL_SHIFT)) |
                (ZL_C3_UART_SCLK_XTAL << ZL_C3_UART_SCLK_SEL_SHIFT) | ZL_C3_UART_SCLK_EN;
  u->CLKDIV = zl_c3_uart_clkdiv(ZL_C3_UART_XTAL_HZ, baud);
  u->CONF0 = ZL_C3_UART_CONF0_MEM_CLK_EN | ZL_C3_UART_CONF0_TXFIFO_RST |
             ZL_C3_UART_CONF0_RXFIFO_RST | ZL_C3_UART_CONF0_BIT_NUM_8 |
             ZL_C3_UART_CONF0_STOP_1;
}

void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  uint8_t is_tx = 0u;
  zl_uart0_t *u = zl_c3_uart_of(port, bit, &is_tx);
  if (u == 0 || baud == 0u) {
    zl_panic("ESP32-C3 UART0：改波特率时引脚/波特率不合法");
  }
  u->CLKDIV = zl_c3_uart_clkdiv(ZL_C3_UART_XTAL_HZ, baud);
}

void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte) {
  uint8_t is_tx = 0u;
  zl_uart0_t *u = zl_c3_uart_of(port, bit, &is_tx);
  if (u == 0) {
    zl_panic("ESP32-C3 串口：该引脚不是本包实现的串口脚");
  }
  /* 等 FIFO 有位置（TXFIFO_CNT < 128；FIFO 深 128 字节，来源 `uart_ll.h` 的
   * `UART_HW_FIFO_LEN` / `SOC_UART_FIFO_LEN`）。超时即停机，不无限等。 */
  uint32_t n = ZL_HW_TIMEOUT;
  while (((u->STATUS >> ZL_C3_UART_STATUS_TXFIFO_CNT_SHIFT) & 0x3FFu) >= 128u && n > 0u) {
    n--;
  }
  if (n == 0u) {
    zl_panic("ESP32-C3 UART0：发送 FIFO 一直满（TXFIFO_CNT 不降）");
  }
  u->FIFO = (uint32_t)byte;
#if defined(CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED)
  /* 控制台镜像到 USB-C 口的内置 USB Serial/JTAG（这一板 USB 不走 UART0；
   * 见上面「内置 USB Serial/JTAG」一节）。字节先攒着，按行/满 64 字节才交给主机。 */
  zl_usb_console_write((const char *)&byte, 1u);
#endif
}

int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit) {
  uint8_t is_tx = 0u;
  zl_uart0_t *u = zl_c3_uart_of(port, bit, &is_tx);
  if (u == 0) {
    return -1;
  }
  if ((u->STATUS & ZL_C3_UART_STATUS_RXFIFO_CNT_MASK) == 0u) {
    return -1;
  }
  return (int)(u->FIFO & 0xFFu);
}

int zl_uart_error_bits_pin(uint8_t port, uint8_t bit) {
  uint8_t is_tx = 0u;
  zl_uart0_t *u = zl_c3_uart_of(port, bit, &is_tx);
  if (u == 0) {
    return -1;
  }
  /* 运行时的约定：bit0 校验、bit1 帧、bit2 噪声、bit3 溢出。
   * ESP32-C3 有校验/帧/溢出三位（没有单独的"噪声"位，按 0 处理）。 */
  uint32_t raw = u->INT_RAW;
  int bits = 0;
  if ((raw & ZL_C3_UART_INT_PARITY_ERR) != 0u) {
    bits |= 1;
  }
  if ((raw & ZL_C3_UART_INT_FRM_ERR) != 0u) {
    bits |= 2;
  }
  if ((raw & ZL_C3_UART_INT_RXFIFO_OVF) != 0u) {
    bits |= 8;
  }
  return bits;
}

/* ══ 微秒时基：SYSTIMER UNIT0（16 MHz）═════════════════════════════════════════
 *
 * 为什么不是 DWT：RISC-V 没有 Arm 的 DWT。C3 的 SYSTIMER 计数频率 = XTAL 40 MHz ÷
 * 硬件固定 2.5 分频 = **16 MHz**（`soc_caps.h` 的 `SOC_SYSTIMER_FIXED_DIVIDER 1`
 * 注释原文「Clock source divider is fixed: 2.5」+ `systimer_ll.h` 的
 * `systimer_ll_get_clock_source()` 返回 XTAL + `soc.h` 的 `XTAL_CLK_FREQ (40*1000000)`）。
 * 16 = 2^4 ⇒ 换算只是**移位**（`zl_c3_systimer_us()`），不会拉 `__udivdi3`。
 *
 * 读计数必须先**锁存**再等 VALUE_VALID（与 `zl_chip_tick_ms` 同一套流程，见那一段）：
 * 高 20 位与低 32 位若不是同一次快照，µs 会在 2^32/16 = 268 秒的进位处跳一下。 */
static void zl_c3_systimer_snapshot(uint32_t *hi, uint32_t *lo) {
  ZL_C3_WR32(&ZL_SYSTIMER->UNIT0_OP, ZL_UNIT0_OP_UPDATE);
  uint32_t guard = 1000u;
  while (((ZL_C3_RD32(&ZL_SYSTIMER->UNIT0_OP) & ZL_UNIT0_OP_VALUE_VALID) == 0u) && guard > 0u) {
    guard--;
  }
  if (guard == 0u) {
    zl_panic("ESP32-C3 SYSTIMER：计数锁存未就绪（VALUE_VALID 一直为 0）");
  }
  *hi = ZL_C3_RD32(&ZL_SYSTIMER->UNIT0_VALUE_HI) & 0xFFFFFu;
  *lo = ZL_C3_RD32(&ZL_SYSTIMER->UNIT0_VALUE_LO);
}

/* 让 UNIT0 跑起来（幂等）。**不动** TARGET0/COMP0/中断：那是节拍那条路的东西
 * （`zl_chip_tick_init`），时基不该顺手改别人的配置。 */
static void zl_c3_systimer_ensure(void) {
  if ((ZL_SYSTIMER->CONF & (ZL_SYSTIMER_CONF_CLK_EN | ZL_SYSTIMER_CONF_UNIT0_WORK_EN)) !=
      (ZL_SYSTIMER_CONF_CLK_EN | ZL_SYSTIMER_CONF_UNIT0_WORK_EN)) {
    ZL_SYSTIMER->CONF =
        (ZL_SYSTIMER->CONF & ~(ZL_SYSTIMER_CONF_UNIT0_CORE0_STALL_EN |
                               ZL_SYSTIMER_CONF_UNIT0_CORE1_STALL_EN)) |
        ZL_SYSTIMER_CONF_CLK_EN | ZL_SYSTIMER_CONF_UNIT0_WORK_EN;
    (void)ZL_SYSTIMER->CONF;
  }
}

/* 计数器是不是真的在走：读两次，低 32 位必须变。**没在走就点名停机** ——
 * 返回一个冻住的时刻会让"脉宽永远是 0"一路静默传到驱动里（F1 的 DWT 同一口径）。 */
static uint8_t s_systimer_verified; /* 计数器"已验证在走"（只验一次：忙等里 3 次读太贵） */

static void zl_c3_systimer_verify_running(void) {
  uint32_t hi = 0u;
  uint32_t lo1 = 0u;
  uint32_t lo2 = 0u;
  zl_c3_systimer_snapshot(&hi, &lo1);
  zl_c3_systimer_snapshot(&hi, &lo2);
  if (lo1 == lo2) {
    zl_panic("ESP32-C3 SYSTIMER：计数器没有在计数（UNIT0 的两次读数相同）");
  }
}

uint32_t zl_chip_us_now(void) {
  zl_c3_systimer_ensure();
  if (s_systimer_verified == 0u) {
    zl_c3_systimer_verify_running();
    s_systimer_verified = 1u;
  }
  uint32_t hi = 0u;
  uint32_t lo = 0u;
  zl_c3_systimer_snapshot(&hi, &lo);
  return zl_c3_systimer_us(hi, lo);
}

/* 微秒忙等：**同一个计数器**（所以"等 480µs"与"两次读数的差"是同一条时间轴）。
 * 每块 ≤1000µs（`us × 16` 最多 16000，不溢出 u32）；块内用无符号差比较 ⇒ 回绕安全。
 * 循环里有一个"计数器必须往前走"的守卫：计数器停了就**点名停机**，不无限等、也不
 * 假装等到了（`ZL_HW_TIMEOUT` 是运行时给的固定上界）。 */
void zl_delay_us(uint32_t us) {
  zl_c3_systimer_ensure();
  if (s_systimer_verified == 0u) {
    zl_c3_systimer_verify_running();
    s_systimer_verified = 1u;
  }
  while (us > 0u) {
    uint32_t chunk = (us > 1000u) ? 1000u : us;
    uint32_t want = chunk * ZL_C3_SYSTIMER_TICKS_PER_US;
    uint32_t hi = 0u;
    uint32_t lo = 0u;
    zl_c3_systimer_snapshot(&hi, &lo);
    uint32_t start = lo;
    uint32_t guard = 0u;
    for (;;) {
      uint32_t delta = ZL_C3_RD32(&ZL_SYSTIMER->UNIT0_VALUE_LO) - start; /* 无符号差 */
      if (delta >= want) {
        break;
      }
      if (++guard > ZL_HW_TIMEOUT) {
        zl_panic("ESP32-C3 zl_delay_us：SYSTIMER 不前进（延时等不到）");
      }
    }
    us -= chunk;
  }
}

/* ══ I2C（主机、7 位地址、标准/快速模式）══════════════════════════════════════
 *
 * 事实来源（每条都能对回原文；URL/ref/SHA-256 见包内 SOURCE）：
 *   1. **引脚走 GPIO matrix**（C3 的 I2C **没有** IO_MUX 复用功能：`io_mux_reg.h` 里
 *      没有任何 I2C 的 `FUNC_*`），两路信号都要单独接：
 *        SCL：`FUNC<GPIO>_OUT_SEL_CFG = I2CEXT0_SCL_OUT_IDX(53)`、
 *             `FUNC<I2CEXT0_SCL_IN_IDX(53)>_IN_SEL_CFG = GPIO 号`
 *        SDA：同法用 `I2CEXT0_SDA_OUT_IDX(54)` / `I2CEXT0_SDA_IN_IDX(54)`
 *      出处：`gpio_sig_map.h:87-90` 的四个索引 + `i2c_periph.c` 的 `i2c_periph_signal[]`
 *      把 `scl_out_sig/scl_in_sig/sda_out_sig/sda_in_sig` 绑到这四个值；
 *      接线的写法逐行照 `components/driver/i2c/i2c.c` 的 `i2c_set_pin()`：
 *      `gpio_hal_iomux_func_sel(PIN_FUNC_GPIO)`、`GPIO_MODE_INPUT_OUTPUT_OD`
 *      （= `GPIO_PINn.PAD_DRIVER = 1` + 输出使能）、`esp_rom_gpio_connect_out_signal()`、
 *      `esp_rom_gpio_connect_in_signal()`。
 *      **开漏是电气要求**：I2C 是多主/双向总线，推挽输出高会与从机的低电平对灌。
 *   2. **源时钟 = XTAL 40 MHz**：`CLK_CONF.SCLK_SEL = 0` 即 XTAL
 *      （`i2c_ll_set_source_clk()` 原文「src_clk : (1) for RTC_CLK, (0) for XTAL」）——
 *      与 CPU/APB 档位无关，这是本包不做时钟树却不影响 I2C 速率的原因。
 *   3. **SCL 高低电平计数分频**：`i2c_ll_cal_bus_clk()` + `i2c_ll_set_bus_timing()`
 *      逐行搬进 `drivers.h` 的纯函数 `zl_c3_i2c_timing()`（宿主上可跑、逐条断言）。
 *      注意厂商的两处口径：`scl_high`/`scl_wait_high` **不减一**，其余减一
 *      （原注释：「if wait_high_period and scl_high minus one, the SCL frequency would be
 *      a little higher than expected」）。
 *   4. **一次事务 = 一条命令表**（`i2c_ll_write_cmd_reg()` 写 COMD0..7，
 *      `SOC_I2C_CMD_REG_NUM = 8`）：`RESTART → WRITE(1)[地址] → WRITE(n)[数据] → STOP → END`，
 *      读事务把中间换成 `READ(n)`；写-读事务是
 *      `RESTART → WRITE(1) → WRITE(wn) → RESTART → WRITE(1) → READ(rn) → STOP → END`
 *      —— **正好 8 条**（这就是本包一次事务的上限）。命令字布局
 *      `byte_num[7:0] / ack_en[8] / ack_exp[9] / ack_val[10] / op_code[13:11]`
 *      来自 `i2c_ll.h` 的 `i2c_ll_hw_cmd_t` 与 `i2c_reg.h` 的 `I2C_COMMAND0 [13:0]`；
 *      操作码 `RESTART=6/WRITE=1/READ=3/STOP=2/END=4` 是 `i2c_ll.h` 的 `I2C_LL_CMD_*`。
 *   5. **主机初始化**：`i2c_ll_master_init()` 写
 *      `CTR = ms_mode | clk_en | sda_force_out | scl_force_out`；`i2c_hal_master_init()`
 *      再置 FIFO 模式（`FIFO_CONF.NONFIFO_EN = 0`）与 MSB first
 *      （`CTR.TX_LSB_FIRST = RX_LSB_FIRST = 0`）并复位两个 FIFO。
 *      本包**多写一位** `CTR.ARBITRATION_EN`：SVD 里 `CTR` 的复位值是 `0x20B`（这一位是 1），
 *      而 esp-idf 的写法把它清 0（⇒ ARBITRATION_LOST 事件永远不来）。保留 1 之后
 *      `arbitration-lost` 才是一条真路径。
 *   6. **事件**：`INT_RAW/INT_CLR` 的 `NACK(10) / TIME_OUT(8) / TRANS_COMPLETE(7) /
 *      ARBITRATION_LOST(5) / END_DETECT(3) / RXFIFO_OVF(2) / SCL_ST_TO(13) /
 *      SCL_MAIN_ST_TO(14)`（`i2c_reg.h`），与 `i2c_ll_master_get_event()` 的判定顺序一致
 *      （仲裁 > NACK > 超时 > end_detect > trans_complete）。
 *   7. **FIFO**：深 32（`SOC_I2C_FIFO_LEN`），写 `DATA.FIFO_WDATA`（bit0..7）、
 *      读 `DATA.FIFO_RDATA`（bit0..7）。所以一笔事务的 TX 总量（地址+数据）≤32、
 *      RX ≤32 —— 超了返回具名 `overrun`（`ZL_I2C_ERR_OVR`），**不静默截断**。
 */
#define ZL_C3_I2C_INTR_ALL 0xFFFFu /* i2c_ll.h 的 I2C_LL_INTR_MASK */
#define ZL_C3_I2C_GPIO_PAD_DRIVER (1u << 2) /* gpio_reg.h 的 GPIO_PINn_PAD_DRIVER */
#define ZL_C3_MCU_SEL_GPIO_FUNC 1u          /* io_mux_reg.h 的 PIN_FUNC_GPIO */

static uint8_t s_i2c_ready; /* 是否 init 过（C3 只有一路 I2C0） */

/* 引脚 → (SCL, SDA) 的 GPIO 号；返回 1 = 有效。规则见 drivers.h 的「引脚约定」。 */
static int zl_c3_i2c_resolve(uint8_t scl_port, uint8_t scl_bit, int *scl, int *sda) {
  int g = zl_c3_gpio_of(scl_port, scl_bit);
  if (g < 0) {
    return 0;
  }
  if (!zl_c3_i2c_pins(g, sda)) {
    return 0;
  }
  *scl = g;
  return 1;
}

/* 一个引脚的 IO_MUX 指针（SVD 的 `GPIO%s` 数组，步长 4；GPIO0 在 0x04，
 * GPIO11 = VDD_SPI(0x30)、GPIO12..17 = SPIHD..SPIQ —— 与 `io_mux_reg.h` 的偏移一致）。 */
static volatile uint32_t *zl_c3_mux_reg(uint32_t gpio) {
  return ((volatile uint32_t *)&ZL_IO_MUX->GPIO0) + gpio;
}

/* 把引脚接到 GPIO matrix 的**输出**信号 `sig`（并配成开漏输出）。
 * 逐行等价于 esp-idf 的 `gpio_set_direction(OUTPUT_OD)` + `connect_out_signal()`：
 *   IO_MUX：MCU_SEL = 1（GPIO 功能）、清上下拉、FUN_IE = 1（要能回读总线电平）；
 *   GPIO：`PINn.PAD_DRIVER = 1`（开漏）、`ENABLE_W1TS = 1<<n`（脚驱动器打开）；
 *   矩阵：`FUNC<n>_OUT_SEL_CFG = sig`（8 位字段，复位值 0x80 = SIG_GPIO_OUT_IDX）。 */
static void zl_c3_pin_matrix_out(uint32_t gpio, uint32_t sig, uint8_t pullup) {
  volatile uint32_t *mux = zl_c3_mux_reg(gpio);
  uint32_t v = *mux;
  v = (v & ~0x7u) | ZL_C3_MCU_SEL_GPIO_FUNC; /* MCU_SEL */
  v &= ~(ZL_C3_FUN_PU | ZL_C3_FUN_PD);
  if (pullup != 0u) {
    v |= ZL_C3_FUN_PU;
  }
  v |= ZL_C3_FUN_IE;
  *mux = v;
  ((volatile uint32_t *)&ZL_GPIO->PIN0)[gpio] |= ZL_C3_I2C_GPIO_PAD_DRIVER;
  ZL_C3_WR32(&ZL_GPIO->ENABLE_W1TS, (1u << gpio));
  ((volatile uint32_t *)&ZL_GPIO->FUNC0_OUT_SEL_CFG)[gpio] = sig;
}

/* 把引脚接到矩阵的**输入**信号 `sig`（`FUNC<sig>_IN_SEL_CFG = gpio 号`）。
 * 注意这里的下标记的是**信号索引**（不是 GPIO 号）—— 这是 C3 输入矩阵的方向。
 * 字段：`IN_SEL [4:0] = GPIO 号`、`IN_INV_SEL [5] = 0`（不反相）、`SEL [6] = 0`（不旁路）。
 * 本包只写 GPIO 号 0..21（5 位装得下），所以 SVD 与 `gpio_reg.h` 对 `IN_SEL` 位宽的
 * 分歧（5 位 vs 描述里出现的 0x38/0x3C 常量）**不影响**这里的写值。 */
static void zl_c3_pin_matrix_in(uint32_t gpio, uint32_t sig) {
  ((volatile uint32_t *)&ZL_GPIO->FUNC0_IN_SEL_CFG)[sig] = gpio;
}

void zl_i2c_init_pin(uint8_t scl_port, uint8_t scl_bit, uint32_t hz) {
  int scl = 0;
  int sda = 0;
  if (!zl_c3_i2c_resolve(scl_port, scl_bit, &scl, &sda)) {
    zl_panic("ESP32-C3 I2C：该引脚不是本包实现的 I2C 总线脚"
             "（约定：传入 SCL，必须是偶数号且 SCL+1 是 SDA；GPIO11..17/18/19 是保留脚）");
  }
  if (hz < ZL_C3_I2C_MIN_HZ || hz > ZL_C3_I2C_MAX_HZ) {
    zl_panic("ESP32-C3 I2C：频率不可表示（只支持 10kHz..400kHz）");
  }
  zl_c3_i2c_timing_t t;
  if (zl_c3_i2c_timing(ZL_C3_XTAL_HZ, hz, &t) == 0) {
    zl_panic("ESP32-C3 I2C：频率不可表示（SCL 高低电平计数或分频字段溢出）");
  }
  /* 外设时钟门：`SYSTEM_I2C_EXT0_CLK_EN`（复位 0 ⇒ 必须开） */
  ZL_SYSTEM->PERIP_CLK_EN0 |= ZL_C3_SYSTEM_I2C_EXT0_CLK_EN;
  (void)ZL_SYSTEM->PERIP_CLK_EN0;
  /* 主机初始化（见上面第 5 条）：CTR 的四位 + ARBITRATION_EN */
  ZL_I2C0->CTR = (1u << ZL_C3_I2C_CTR_MS_MODE_SHIFT) | (1u << ZL_C3_I2C_CTR_CLK_EN_SHIFT) |
                 (1u << ZL_C3_I2C_CTR_SDA_FORCE_OUT_SHIFT) |
                 (1u << ZL_C3_I2C_CTR_SCL_FORCE_OUT_SHIFT) |
                 (1u << ZL_C3_I2C_CTR_ARBITRATION_EN_SHIFT);
  /* 源时钟 XTAL + 控制器时钟打开 + 分频（CLK_CONF：SCLK_DIV_NUM [7:0] / SCLK_SEL [20] /
   * SCLK_ACTIVE [21]） */
  ZL_I2C0->CLK_CONF = (t.clk_div_num & ZL_C3_I2C_CLK_CONF_SCLK_DIV_NUM_MASK) |
                      (0u << ZL_C3_I2C_CLK_CONF_SCLK_SEL_SHIFT) | /* 0 = XTAL */
                      (1u << ZL_C3_I2C_CLK_CONF_SCLK_ACTIVE_SHIFT);
  /* FIFO 模式（NONFIFO_EN = 0）+ MSB first（TX/RX_LSB_FIRST = 0） */
  ZL_I2C0->FIFO_CONF &= ~(1u << ZL_C3_I2C_FIFO_CONF_NONFIFO_EN_SHIFT);
  ZL_I2C0->CTR &= ~((1u << ZL_C3_I2C_CTR_TX_LSB_FIRST_SHIFT) |
                    (1u << ZL_C3_I2C_CTR_RX_LSB_FIRST_SHIFT));
  /* 时序寄存器（值来自纯函数，`-1` 已在里面算好） */
  ZL_I2C0->SCL_LOW_PERIOD = t.scl_low & ZL_C3_I2C_PERIOD_MASK;
  ZL_I2C0->SCL_HIGH_PERIOD = (t.scl_high & ZL_C3_I2C_PERIOD_MASK) |
                             ((t.scl_wait_high & ZL_C3_I2C_WAIT_HIGH_MASK)
                              << ZL_C3_I2C_WAIT_HIGH_SHIFT);
  ZL_I2C0->SDA_HOLD = t.sda_hold & ZL_C3_I2C_PERIOD_MASK;
  ZL_I2C0->SDA_SAMPLE = t.sda_sample & ZL_C3_I2C_PERIOD_MASK;
  ZL_I2C0->SCL_START_HOLD = t.start_hold & ZL_C3_I2C_PERIOD_MASK;
  ZL_I2C0->SCL_RSTART_SETUP = t.rstart_setup & ZL_C3_I2C_PERIOD_MASK;
  ZL_I2C0->SCL_STOP_HOLD = t.stop_hold & ZL_C3_I2C_PERIOD_MASK;
  ZL_I2C0->SCL_STOP_SETUP = t.stop_setup & ZL_C3_I2C_PERIOD_MASK;
  ZL_I2C0->TO = (t.tout & ZL_C3_I2C_TO_VALUE_MASK) | (1u << ZL_C3_I2C_TO_EN_SHIFT);
  /* 把配置锁进硬件（CONF_UPGATE），并复位两个 FIFO（FIFO_CONF 的两位是自清位） */
  ZL_I2C0->CTR |= (1u << ZL_C3_I2C_CTR_CONF_UPGATE_SHIFT);
  ZL_I2C0->FIFO_CONF |= (1u << ZL_C3_I2C_FIFO_CONF_TX_FIFO_RST_SHIFT) |
                        (1u << ZL_C3_I2C_FIFO_CONF_RX_FIFO_RST_SHIFT);
  ZL_I2C0->FIFO_CONF &= ~((1u << ZL_C3_I2C_FIFO_CONF_TX_FIFO_RST_SHIFT) |
                          (1u << ZL_C3_I2C_FIFO_CONF_RX_FIFO_RST_SHIFT));
  /* 引脚：开漏 + 矩阵两路（SCL/SDA 各一个输出、一个输入）。内部上拉默认打开 ——
   * 没有上拉时总线悬空、每笔事务都以 timeout 结束（那是"静默的硬件陷阱"）；
   * 但 400kHz 与多器件总线仍然**必须**外部 4.7kΩ 上拉（内部上拉强度未验证）。 */
  zl_c3_pin_matrix_out((uint32_t)scl, ZL_C3_I2C_SCL_OUT_IDX, 1u);
  zl_c3_pin_matrix_out((uint32_t)sda, ZL_C3_I2C_SDA_OUT_IDX, 1u);
  zl_c3_pin_matrix_in((uint32_t)scl, ZL_C3_I2C_SCL_IN_IDX);
  zl_c3_pin_matrix_in((uint32_t)sda, ZL_C3_I2C_SDA_IN_IDX);
  s_i2c_ready = 1u;
}

/* 一条硬件命令字。`ack_en = 1` 表示"检查从机的应答"（NACK 会置 INT.NACK）。 */
static uint32_t zl_c3_i2c_cmd(uint32_t op, uint32_t nbytes, uint32_t ack_en, uint32_t ack_val) {
  return ((nbytes & ZL_C3_I2C_CMD_BYTE_NUM_MASK)) |
         ((ack_en & 1u) << ZL_C3_I2C_CMD_ACK_EN_SHIFT) |
         ((ack_val & 1u) << ZL_C3_I2C_CMD_ACK_VAL_SHIFT) |
         ((op & ZL_C3_I2C_CMD_OP_CODE_MASK) << ZL_C3_I2C_CMD_OP_CODE_SHIFT);
}

static void zl_c3_i2c_cmd_write(uint32_t idx, uint32_t word) {
  ((volatile uint32_t *)&ZL_I2C0->COMD0)[idx] = word;
}

static void zl_c3_i2c_fifo_push(uint8_t byte) { ZL_C3_WR32(&ZL_I2C0->DATA, (uint32_t)byte); }

static uint8_t zl_c3_i2c_fifo_pop(void) {
  return (uint8_t)(ZL_C3_RD32(&ZL_I2C0->DATA) & 0xFFu);
}

/* 发命令表并等结束。`queued` = 推进 TX FIFO 的字节数（用来判断 NACK 落在地址还是数据：
 * 地址字节被取走 ⇒ 剩 `queued-1`；数据字节也被取走 ⇒ 更少）。 */
static int zl_c3_i2c_run(uint32_t queued) {
  ZL_C3_WR32(&ZL_I2C0->INT_CLR, ZL_C3_I2C_INTR_ALL); /* 清上一笔的遗留（含 NACK/超时） */
  ZL_I2C0->CTR |= (1u << ZL_C3_I2C_CTR_CONF_UPGATE_SHIFT);
  ZL_I2C0->CTR |= (1u << ZL_C3_I2C_CTR_TRANS_START_SHIFT);
  uint32_t guard = ZL_HW_TIMEOUT;
  for (;;) {
    uint32_t st = ZL_C3_RD32(&ZL_I2C0->INT_RAW);
    uint32_t sr = ZL_I2C0->SR;
    if ((st & (1u << ZL_C3_I2C_INT_ARBITRATION_LOST_SHIFT)) != 0u ||
        (sr & (1u << ZL_C3_I2C_SR_ARB_LOST_SHIFT)) != 0u) {
      ZL_C3_WR32(&ZL_I2C0->INT_CLR, ZL_C3_I2C_INTR_ALL);
      return ZL_I2C_ERR_ARLO;
    }
    if ((st & (1u << ZL_C3_I2C_INT_NACK_SHIFT)) != 0u) {
      uint32_t left = (sr >> ZL_C3_I2C_SR_TXFIFO_CNT_SHIFT) & ZL_C3_I2C_SR_TXFIFO_CNT_MASK;
      ZL_C3_WR32(&ZL_I2C0->INT_CLR, ZL_C3_I2C_INTR_ALL);
      /* 地址字节刚被取走 ⇒ 剩下的就是"除地址之外的全部"⇒ 地址阶段被 NACK。
       * （这条判据依赖 FIFO 计数在 NACK 时反映"已弹出的字节数"，**未在硅上核对**；
       *   判不出来时按 data 处理 —— 两者都是"从机没应答"，不会误报成功。） */
      if (left + 1u >= queued && queued > 0u) {
        return ZL_I2C_ERR_NACK_ADDR;
      }
      return ZL_I2C_ERR_NACK_DATA;
    }
    if ((st & (1u << ZL_C3_I2C_INT_TIME_OUT_SHIFT)) != 0u ||
        (st & (1u << ZL_C3_I2C_INT_SCL_ST_TO_SHIFT)) != 0u ||
        (st & (1u << ZL_C3_I2C_INT_SCL_MAIN_ST_TO_SHIFT)) != 0u) {
      ZL_C3_WR32(&ZL_I2C0->INT_CLR, ZL_C3_I2C_INTR_ALL);
      return ZL_I2C_ERR_TIMEOUT_BUSY; /* 总线/SCL 被拉死的超时（与 F1 的 timeout-busy 同义） */
    }
    if ((st & (1u << ZL_C3_I2C_INT_RXFIFO_OVF_SHIFT)) != 0u) {
      ZL_C3_WR32(&ZL_I2C0->INT_CLR, ZL_C3_I2C_INTR_ALL);
      return ZL_I2C_ERR_OVR; /* RX FIFO 溢出：读得比硬件慢 */
    }
    if ((st & (1u << ZL_C3_I2C_INT_TRANS_COMPLETE_SHIFT)) != 0u) {
      ZL_C3_WR32(&ZL_I2C0->INT_CLR, ZL_C3_I2C_INTR_ALL);
      return ZL_I2C_OK;
    }
    if (--guard == 0u) {
      /* 软件守卫用尽：一个字节都没被取走 ⇒ START 没起来；否则事务起了头没结束 */
      uint32_t left = (sr >> ZL_C3_I2C_SR_TXFIFO_CNT_SHIFT) & ZL_C3_I2C_SR_TXFIFO_CNT_MASK;
      ZL_C3_WR32(&ZL_I2C0->INT_CLR, ZL_C3_I2C_INTR_ALL);
      return (left == queued) ? ZL_I2C_ERR_TIMEOUT_START : ZL_I2C_ERR_TIMEOUT_BTF;
    }
  }
}
/* 总线忙：先按 esp-idf 的做法复位主机 FSM（`i2c_ll_master_fsm_rst()` 是自清位）并清两个
 * FIFO，然后再判一次；仍然忙 ⇒ 具名 `timeout-busy`（不无限等、也不硬闯）。 */
static int zl_c3_i2c_bus_ready(void) {
  if ((ZL_I2C0->SR & (1u << ZL_C3_I2C_SR_BUS_BUSY_SHIFT)) == 0u) {
    return ZL_I2C_OK;
  }
  ZL_C3_WR32(&ZL_I2C0->CTR, ZL_C3_RD32(&ZL_I2C0->CTR) | (1u << ZL_C3_I2C_CTR_FSM_RST_SHIFT));
  ZL_I2C0->FIFO_CONF |= (1u << ZL_C3_I2C_FIFO_CONF_TX_FIFO_RST_SHIFT) |
                        (1u << ZL_C3_I2C_FIFO_CONF_RX_FIFO_RST_SHIFT);
  ZL_I2C0->FIFO_CONF &= ~((1u << ZL_C3_I2C_FIFO_CONF_TX_FIFO_RST_SHIFT) |
                          (1u << ZL_C3_I2C_FIFO_CONF_RX_FIFO_RST_SHIFT));
  if ((ZL_I2C0->SR & (1u << ZL_C3_I2C_SR_BUS_BUSY_SHIFT)) != 0u) {
    return ZL_I2C_ERR_TIMEOUT_BUSY;
  }
  return ZL_I2C_OK;
}

/* 一笔事务的公共骨架：命令表 + FIFO 预装 + 一次 trans_start + 等结束 + 取回读字节。
 *
 * `send_addr_w`/`send_addr_r` 决定事务形状（地址字节由本函数拼：W 是 `addr7<<1`、
 * R 是 `(addr7<<1)|1`）：
 *   写：      RESTART, WRITE(1)addrW, WRITE(wn), STOP, END                 （5 条）
 *   读：      RESTART, WRITE(1)addrR, READ(rn), STOP, END                  （5 条）
 *   写-读：   RESTART, WRITE(1)addrW, WRITE(wn), RESTART, WRITE(1)addrR,
 *             READ(rn), STOP, END                                          （8 条 = 上限）
 *   探测：    RESTART, WRITE(1)addrW, STOP, END                            （4 条）
 * 命令数超过 `SOC_I2C_CMD_REG_NUM`（8）或 FIFO 装不下 ⇒ `overrun`（点名，不截断）。 */
static int zl_c3_i2c_xfer(uint8_t addr7, int send_addr_w, const uint8_t *w, uint16_t wn,
                          int send_addr_r, uint8_t *r, uint16_t rn) {
  uint32_t queued = 0u;
  uint32_t idx = 0u;
  int rc;
  if (send_addr_w != 0) {
    queued += 1u;
  }
  queued += wn;
  if (send_addr_r != 0) {
    queued += 1u;
  }
  /* 命令条数：RESTART + [写地址] + [写数据] + [RESTART + 读地址 + READ] + STOP + END */
  uint32_t cmds = 3u; /* RESTART + STOP + END */
  if (send_addr_w != 0) {
    cmds += 1u;
  }
  if (wn > 0u) {
    cmds += 1u;
  }
  if (send_addr_r != 0) {
    cmds += 2u + ((send_addr_w != 0) ? 1u : 0u);
  }
  if (queued > ZL_C3_I2C_FIFO_LEN || rn > ZL_C3_I2C_FIFO_LEN || cmds > ZL_C3_I2C_CMD_MAX) {
    return ZL_I2C_ERR_OVR;
  }
  if ((send_addr_w != 0 && addr7 > 0x7Fu) || (send_addr_r != 0 && addr7 > 0x7Fu)) {
    return ZL_I2C_ERR_NO_BUS; /* 不是 7 位地址：语言层已校验过，走到这里是包与驱动不一致 */
  }
  rc = zl_c3_i2c_bus_ready();
  if (rc != ZL_I2C_OK) {
    return rc;
  }
  /* 清 FIFO（上一笔的残留会让命令表读到错的数据） */
  ZL_I2C0->FIFO_CONF |= (1u << ZL_C3_I2C_FIFO_CONF_TX_FIFO_RST_SHIFT) |
                        (1u << ZL_C3_I2C_FIFO_CONF_RX_FIFO_RST_SHIFT);
  ZL_I2C0->FIFO_CONF &= ~((1u << ZL_C3_I2C_FIFO_CONF_TX_FIFO_RST_SHIFT) |
                          (1u << ZL_C3_I2C_FIFO_CONF_RX_FIFO_RST_SHIFT));
  ZL_I2C0->CTR |= (1u << ZL_C3_I2C_CTR_CONF_UPGATE_SHIFT);
  /* ── 命令表 ── */
  zl_c3_i2c_cmd_write(idx++, zl_c3_i2c_cmd(ZL_C3_I2C_OP_RESTART, 0u, 0u, 0u));
  if (send_addr_w != 0) {
    zl_c3_i2c_cmd_write(idx++, zl_c3_i2c_cmd(ZL_C3_I2C_OP_WRITE, 1u, 1u, 0u));
    zl_c3_i2c_fifo_push((uint8_t)(addr7 << 1));
    if (wn > 0u) {
      zl_c3_i2c_cmd_write(idx++, zl_c3_i2c_cmd(ZL_C3_I2C_OP_WRITE, wn, 1u, 0u));
      for (uint16_t i = 0u; i < wn; i++) {
        zl_c3_i2c_fifo_push(w[i]);
      }
    }
  }
  if (send_addr_r != 0) {
    if (send_addr_w != 0) { /* 写-读之间是**重复起始**（不是停止再起） */
      zl_c3_i2c_cmd_write(idx++, zl_c3_i2c_cmd(ZL_C3_I2C_OP_RESTART, 0u, 0u, 0u));
    }
    zl_c3_i2c_cmd_write(idx++, zl_c3_i2c_cmd(ZL_C3_I2C_OP_WRITE, 1u, 1u, 0u));
    zl_c3_i2c_fifo_push((uint8_t)((addr7 << 1) | 1u));
    /* 读：`ack_val = 1` ⇒ 最后一个字节回 **NACK**（主机告诉从机"读完了"） */
    zl_c3_i2c_cmd_write(idx++, zl_c3_i2c_cmd(ZL_C3_I2C_OP_READ, rn, 0u, 1u));
  }
  zl_c3_i2c_cmd_write(idx++, zl_c3_i2c_cmd(ZL_C3_I2C_OP_STOP, 0u, 0u, 0u));
  zl_c3_i2c_cmd_write(idx++, zl_c3_i2c_cmd(ZL_C3_I2C_OP_END, 0u, 0u, 0u));
  /* ── 跑 ── */
  rc = zl_c3_i2c_run(queued);
  if (rc != ZL_I2C_OK) {
    return rc;
  }
  if (send_addr_r != 0) {
    uint32_t got = (ZL_I2C0->SR >> ZL_C3_I2C_SR_RXFIFO_CNT_SHIFT) & ZL_C3_I2C_SR_RXFIFO_CNT_MASK;
    if (got != (uint32_t)rn) {
      return ZL_I2C_ERR_TIMEOUT_RXNE; /* 读回字节数不对：不把半截数据当结果 */
    }
    for (uint16_t i = 0u; i < rn; i++) {
      r[i] = zl_c3_i2c_fifo_pop();
    }
  } else {
    uint32_t left = (ZL_I2C0->SR >> ZL_C3_I2C_SR_TXFIFO_CNT_SHIFT) & ZL_C3_I2C_SR_TXFIFO_CNT_MASK;
    if (left != 0u) {
      return ZL_I2C_ERR_TIMEOUT_TXE; /* 事务"完成"了但 FIFO 没排空：不当作成功 */
    }
  }
  return ZL_I2C_OK;
}

/* 引脚/初始化检查（每个对外函数都走一遍：**没 init 就传数据**必须点名，不静默）。
 * 返回具名错误码；`*scl` 只在成功时被写。 */
static int zl_c3_i2c_check(uint8_t scl_port, uint8_t scl_bit) {
  int scl = 0;
  int sda = 0;
  if (!zl_c3_i2c_resolve(scl_port, scl_bit, &scl, &sda)) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if (s_i2c_ready == 0u) {
    return ZL_I2C_ERR_NOT_INIT;
  }
  return ZL_I2C_OK;
}

int zl_i2c_write_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *data,
                     uint16_t n) {
  int rc = zl_c3_i2c_check(scl_port, scl_bit);
  if (rc != ZL_I2C_OK) {
    return rc;
  }
  if (data == 0 && n != 0u) {
    zl_panic("ESP32-C3 I2C：写缓冲是空指针但长度不为 0（芯片包与驱动的契约不一致）");
  }
  return zl_c3_i2c_xfer(addr7, 1, data, n, 0, 0, 0u);
}

int zl_i2c_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t *buf, uint16_t n) {
  int rc = zl_c3_i2c_check(scl_port, scl_bit);
  if (rc != ZL_I2C_OK) {
    return rc;
  }
  if (buf == 0 && n != 0u) {
    zl_panic("ESP32-C3 I2C：读缓冲是空指针但长度不为 0（芯片包与驱动的契约不一致）");
  }
  if (n == 0u) {
    return ZL_I2C_OK; /* 读 0 字节：什么都不做（不产生空事务） */
  }
  return zl_c3_i2c_xfer(addr7, 0, 0, 0u, 1, buf, n);
}

int zl_i2c_write_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *w,
                          uint16_t wn, uint8_t *r, uint16_t rn) {
  int rc = zl_c3_i2c_check(scl_port, scl_bit);
  if (rc != ZL_I2C_OK) {
    return rc;
  }
  if ((w == 0 && wn != 0u) || (r == 0 && rn != 0u)) {
    zl_panic("ESP32-C3 I2C：write_read 的缓冲是空指针但长度不为 0");
  }
  if (rn == 0u) { /* 退化成纯写（与 STM32F1 的同一约定） */
    return zl_c3_i2c_xfer(addr7, 1, w, wn, 0, 0, 0u);
  }
  if (wn == 0u) { /* 退化成纯读 */
    return zl_c3_i2c_xfer(addr7, 0, 0, 0u, 1, r, rn);
  }
  return zl_c3_i2c_xfer(addr7, 1, w, wn, 1, r, rn);
}

/* 地址探测（语言层 `I2c.Master.probe`）：`START + addr(W) + STOP`。
 * 返回 1 = 有应答、0 = 无应答（NACK，**这是正常的答案**）、负数 = 别的具名失败。 */
int zl_i2c_probe_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7) {
  int rc = zl_c3_i2c_check(scl_port, scl_bit);
  if (rc != ZL_I2C_OK) {
    return rc;
  }
  rc = zl_c3_i2c_xfer(addr7, 1, 0, 0u, 0, 0, 0u);
  if (rc == ZL_I2C_ERR_NACK_ADDR) {
    return 0; /* 无应答：probe 的"没有器件"就是这个 */
  }
  if (rc != ZL_I2C_OK) {
    return rc;
  }
  return 1;
}

const char *zl_i2c_error_name(int code) {
  switch (code) {
  case ZL_I2C_OK:
    return "ok";
  case ZL_I2C_ERR_NO_BUS:
    return "no-bus";
  case ZL_I2C_ERR_NOT_INIT:
    return "not-init";
  case ZL_I2C_ERR_HZ:
    return "bad-hz";
  case ZL_I2C_ERR_TIMEOUT_BUSY:
    return "timeout-busy";
  case ZL_I2C_ERR_TIMEOUT_START:
    return "timeout-start";
  case ZL_I2C_ERR_NACK_ADDR:
    return "nack-addr";
  case ZL_I2C_ERR_TIMEOUT_ADDR:
    return "timeout-addr";
  case ZL_I2C_ERR_NACK_DATA:
    return "nack-data";
  case ZL_I2C_ERR_TIMEOUT_TXE:
    return "timeout-txe";
  case ZL_I2C_ERR_TIMEOUT_BTF:
    return "timeout-btf";
  case ZL_I2C_ERR_TIMEOUT_RXNE:
    return "timeout-rxne";
  case ZL_I2C_ERR_TIMEOUT_STOP:
    return "timeout-stop";
  case ZL_I2C_ERR_BERR:
    return "bus-error";
  case ZL_I2C_ERR_ARLO:
    return "arbitration-lost";
  case ZL_I2C_ERR_OVR:
    return "overrun";
  default:
    return "?";
  }
}

/* ══ SPI（SPI2/FSPI、主机、8 位、全双工、CPU 模式）═════════════════════════════
 *
 * 事实来源（原文 + URL/SHA-256 见 SOURCE）：
 *   1. **用 SPI2（FSPI）不用 SPI1**：SPI0/1 是片内 Flash 控制器
 *      （`spi_pins.h` 的 `SPI_IOMUX_PIN_NUM_*` = GPIO12..17、`SPI_FUNC_NUM 0`），
 *      拿它当用户 SPI 会直接踩到固件自己脚下的 Flash 总线与控制器。
 *   2. **引脚走 GPIO matrix**：`gpio_sig_map.h` 的 `FSPICLK_OUT_IDX(63)` /
 *      `FSPID_OUT_IDX(65)`（MOSI）/ `FSPIQ_IN_IDX(64)`（MISO），与
 *      `soc/esp32c3/spi_periph.c` 的 `spi_periph_signal[1]` 同值。
 *      写法照 `esp_rom_gpio_connect_out_signal()` / `connect_in_signal()`：
 *      SCK/MOSI 走 `FUNC<n>_OUT_SEL_CFG`，MISO 走 `FUNC<FSPIQ_IN_IDX>_IN_SEL_CFG`。
 *   3. **时钟**：`spi_ll_master_cal_clock()`（穷举 pre/n，见 `drivers.h` 的
 *      `zl_c3_spi_clock_reg()`）；源时钟选 **XTAL**（`CLK_GATE.MST_CLK_SEL = 0`，
 *      `spi_reg.h` 的字段说明原文「1: PLL_CLK_80M. 0: XTAL CLK.」）。
 *   4. **模式**：`spi_ll_master_set_mode()` 逐行 ——
 *      mode0: idle=0/out_edge=0、mode1: 0/1、mode2: 1/1、mode3: 1/0
 *      （`MISC.CK_IDLE_EDGE` 与 `USER.CK_OUT_EDGE`）。
 *   5. **主机初始化**：`spi_ll_master_init()` —— `CLK_GATE` 的三位、
 *      `USER/SLAVE = 0`、`USER.USR_MOSI_HIGHPART/USR_MISO_HIGHPART = 0`（用满 64 字节缓冲）。
 *      本包**不碰** `DMA_CONF`/段传输/四线模式（CPU 模式一次性搬 W0..W15）。
 *   6. **一次用户传输**：`spi_ll_enable_mosi/miso()` 置 `USER.USR_MOSI/USR_MISO`、
 *      `spi_ll_set_mosi_bitlen()` 写 `MS_DLEN = bitlen-1`、`spi_ll_write_buffer()`
 *      把字节按 32 位字写进 `W0..W15`（**小端字内序**：`memcpy(&word, &buf[x/8], 4)`）、
 *      `spi_ll_apply_config()`（`CMD.UPDATE=1` 等它自清）、`spi_ll_user_start()`
 *      （`CMD.USR=1`）、`spi_ll_usr_is_done()` 等 `DMA_INT_RAW.TRANS_DONE`、
 *      `spi_ll_read_buffer()` 从同一批 `W0..W15` 取回 MISO。
 *   7. **片选**：语言层的 `Spi.Master` 没有 CS 概念（驱动包用一根普通 GPIO 做 CS），
 *      所以本包把硬件六路 CS 全关（`MISC.CS0_DIS..CS5_DIS = 1`），不与用户的脚抢。
 *      这也意味着**两次 `zl_spi_transfer_pin` 之间总线是空闲的** —— 分块（≤64 字节）
 *      时块间会有短暂停，从机看到的是"CS 未释放的一条事务"（由调用方的 GPIO 保持）。
 *   8. **上限**：`SOC_SPI_MAXIMUM_BUFFER_SIZE (64)`；更长的传输由本函数按 64 字节分块。
 */
static uint8_t s_spi_ready; /* init 过没有（NOT_INIT 判据） */

void zl_spi_init_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t mode, uint8_t lsb_first) {
  int sck = zl_c3_gpio_of(port, bit);
  int mosi = 0;
  int miso = 0;
  if (sck < 0 || !zl_c3_spi_pins(sck, &mosi, &miso)) {
    zl_panic("ESP32-C3 SPI：该引脚不是本包实现的 SPI 总线脚"
             "（约定：传入 SCK，必须是偶数号且 SCK+1=MOSI、SCK+2=MISO；"
             "GPIO11..17/18/19 是保留脚）");
  }
  if (mode > ZL_SPI_MODE3) {
    zl_panic("ESP32-C3 SPI：模式必须是 0..3（CPOL/CPHA 两位）");
  }
  uint32_t clk = zl_c3_spi_clock_reg(ZL_C3_SPI_SRC_HZ, hz);
  if (clk == 0u) {
    zl_panic("ESP32-C3 SPI：该频率不可表示（XTAL 40MHz 只能分频出 39.06kHz..20MHz）");
  }
  /* 外设时钟门（SPI2 的复位值就是 1；仍显式置位，不靠复位值） */
  ZL_SYSTEM->PERIP_CLK_EN0 |= ZL_C3_SYSTEM_SPI2_CLK_EN;
  (void)ZL_SYSTEM->PERIP_CLK_EN0;
  /* 主机初始化：CLK_GATE（CLK_EN + MST_CLK_ACTIVE + MST_CLK_SEL=0=XTAL）；
   * USER/SLAVE 清零（全双工位稍后再置），缓冲用满 64 字节（highpart = 0） */
  ZL_SPI2->CLK_GATE = (1u << ZL_C3_SPI_CLK_GATE_CLK_EN_SHIFT) |
                      (1u << ZL_C3_SPI_CLK_GATE_MST_CLK_ACTIVE_SHIFT) |
                      (0u << ZL_C3_SPI_CLK_GATE_MST_CLK_SEL_SHIFT);
  ZL_SPI2->USER = 0u;
  ZL_SPI2->SLAVE = 0u;
  ZL_SPI2->CLOCK = clk;
  /* 全双工 + 位序（语言层没有位序参数；cgen 固定传 0 = MSB first） */
  ZL_SPI2->USER |= (1u << ZL_C3_SPI_USER_DOUTDIN_SHIFT);
  ZL_SPI2->CTRL = (ZL_SPI2->CTRL & ~((1u << ZL_C3_SPI_CTRL_WR_BIT_ORDER_SHIFT) |
                                     (1u << ZL_C3_SPI_CTRL_RD_BIT_ORDER_SHIFT))) |
                  ((lsb_first != 0u) ? ((1u << ZL_C3_SPI_CTRL_WR_BIT_ORDER_SHIFT) |
                                        (1u << ZL_C3_SPI_CTRL_RD_BIT_ORDER_SHIFT))
                                     : 0u);
  /* 模式（CPOL = CK_IDLE_EDGE、CPHA = CK_OUT_EDGE，见上面第 4 条） */
  {
    uint32_t idle = (mode == ZL_SPI_MODE2 || mode == ZL_SPI_MODE3) ? 1u : 0u;
    uint32_t edge = (mode == ZL_SPI_MODE1 || mode == ZL_SPI_MODE2) ? 1u : 0u;
    ZL_SPI2->MISC = (ZL_SPI2->MISC & ~((1u << ZL_C3_SPI_MISC_CK_IDLE_EDGE_SHIFT) |
                                       (1u << ZL_C3_SPI_MISC_CS_KEEP_ACTIVE_SHIFT))) |
                    (idle << ZL_C3_SPI_MISC_CK_IDLE_EDGE_SHIFT);
    ZL_SPI2->USER = (ZL_SPI2->USER & ~(1u << ZL_C3_SPI_USER_CK_OUT_EDGE_SHIFT)) |
                    (edge << ZL_C3_SPI_USER_CK_OUT_EDGE_SHIFT);
  }
  /* 六路硬件 CS 全关（片选由调用方的 GPIO 驱动） */
  ZL_SPI2->MISC = (ZL_SPI2->MISC & ~(ZL_C3_SPI_MISC_CS_DIS_MASK << ZL_C3_SPI_MISC_CS0_DIS_SHIFT)) |
                  (ZL_C3_SPI_MISC_CS_DIS_MASK << ZL_C3_SPI_MISC_CS0_DIS_SHIFT);
  /* 引脚：SCK/MOSI 矩阵输出（推挽，不开漏）、MISO 矩阵输入（FUN_IE，不驱动） */
  zl_c3_pin_matrix_out((uint32_t)sck, ZL_C3_SPI_CLK_OUT_IDX, 0u);
  zl_c3_pin_matrix_out((uint32_t)mosi, ZL_C3_SPI_D_OUT_IDX, 0u);
  {
    volatile uint32_t *mux = zl_c3_mux_reg((uint32_t)miso);
    uint32_t v = *mux;
    v = (v & ~0x7u) | ZL_C3_MCU_SEL_GPIO_FUNC;
    v &= ~(ZL_C3_FUN_PU | ZL_C3_FUN_PD);
    v |= ZL_C3_FUN_IE;
    *mux = v;
    ZL_C3_WR32(&ZL_GPIO->ENABLE_W1TC, (1u << (uint32_t)miso)); /* MISO 不驱动 */
    zl_c3_pin_matrix_in((uint32_t)miso, ZL_C3_SPI_Q_IN_IDX);
  }
  (void)clk;
  s_spi_ready = 1u;
}

/* 把 `n`（≤64）个字节按 32 位字写进 W0..W15（`tx == NULL` 时填 0xFF：
 * 语言层"只读时钟"的形态，与 STM32F1 的驱动同一约定）。 */
static void zl_c3_spi_load(const uint8_t *tx, uint16_t n) {
  uint32_t words = ((uint32_t)n + 3u) / 4u;
  for (uint32_t wi = 0u; wi < words; wi++) {
    uint32_t word = 0xFFFFFFFFu;
    for (uint32_t b = 0u; b < 4u; b++) {
      uint32_t i = wi * 4u + b;
      if (i >= (uint32_t)n) {
        break;
      }
      uint32_t byte = (tx != 0) ? (uint32_t)tx[i] : 0xFFu;
      word = (word & ~(0xFFu << (b * 8u))) | (byte << (b * 8u));
    }
    ((volatile uint32_t *)&ZL_SPI2->W0)[wi] = word;
  }
}

static void zl_c3_spi_unload(uint8_t *rx, uint16_t n) {
  uint32_t words = ((uint32_t)n + 3u) / 4u;
  for (uint32_t wi = 0u; wi < words; wi++) {
    uint32_t word = ((volatile uint32_t *)&ZL_SPI2->W0)[wi];
    for (uint32_t b = 0u; b < 4u; b++) {
      uint32_t i = wi * 4u + b;
      if (i >= (uint32_t)n) {
        break;
      }
      rx[i] = (uint8_t)((word >> (b * 8u)) & 0xFFu);
    }
  }
}

/* 一块（≤64 字节）的 CPU 模式全双工传输。返回具名错误码。 */
static int zl_c3_spi_block(const uint8_t *tx, uint8_t *rx, uint16_t n) {
  uint32_t bitlen = (uint32_t)n * 8u;
  ZL_SPI2->USER = (ZL_SPI2->USER & ~((1u << ZL_C3_SPI_USER_USR_MOSI_SHIFT) |
                                     (1u << ZL_C3_SPI_USER_USR_MISO_SHIFT))) |
                  (1u << ZL_C3_SPI_USER_USR_MOSI_SHIFT) | (1u << ZL_C3_SPI_USER_USR_MISO_SHIFT);
  ZL_SPI2->MS_DLEN = (bitlen - 1u) & ZL_C3_SPI_MS_DLEN_MASK;
  zl_c3_spi_load(tx, n);
  ZL_SPI2->CMD |= (1u << ZL_C3_SPI_CMD_UPDATE_SHIFT);
  {
    uint32_t guard = ZL_HW_TIMEOUT;
    while ((ZL_C3_RD32(&ZL_SPI2->CMD) & (1u << ZL_C3_SPI_CMD_UPDATE_SHIFT)) != 0u) {
      if (--guard == 0u) {
        return ZL_SPI_ERR_TIMEOUT_BSY; /* 配置没被硬件接收（SPI 控制器没起来） */
      }
    }
  }
  ZL_SPI2->CMD |= (1u << ZL_C3_SPI_CMD_USR_SHIFT);
  {
    uint32_t guard = ZL_HW_TIMEOUT;
    while ((ZL_C3_RD32(&ZL_SPI2->DMA_INT_RAW) & (1u << ZL_C3_SPI_INT_TRANS_DONE_SHIFT)) == 0u) {
      if (--guard == 0u) {
        return ZL_SPI_ERR_TIMEOUT_BSY; /* 传输没完成（USR 卡住 / 控制器没时钟） */
      }
    }
  }
  /* 清 TRANS_DONE（W1C 位）—— 下一块的等待靠它从 0 开始 */
  ZL_C3_WR32(&ZL_SPI2->DMA_INT_CLR, (1u << ZL_C3_SPI_INT_TRANS_DONE_SHIFT));
  if (rx != 0) {
    zl_c3_spi_unload(rx, n);
  }
  return ZL_SPI_OK;
}

int zl_spi_transfer_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint8_t *rx, uint16_t n) {
  int sck = zl_c3_gpio_of(port, bit);
  int mosi = 0;
  int miso = 0;
  if (sck < 0 || !zl_c3_spi_pins(sck, &mosi, &miso)) {
    return ZL_SPI_ERR_NO_BUS;
  }
  if (s_spi_ready == 0u) {
    return ZL_SPI_ERR_NOT_INIT;
  }
  if (n == 0u) {
    return ZL_SPI_OK; /* 0 字节：什么都不做（不产生空传输） */
  }
  if (tx == 0 && rx == 0) {
    zl_panic("ESP32-C3 SPI：收发缓冲都是空指针（芯片包与驱动的契约不一致）");
  }
  for (uint16_t off = 0u; off < n;) {
    uint16_t chunk = (uint16_t)(n - off);
    if (chunk > (uint16_t)ZL_C3_SPI_MAX_BYTES) {
      chunk = (uint16_t)ZL_C3_SPI_MAX_BYTES;
    }
    int rc = zl_c3_spi_block((tx != 0) ? (tx + off) : 0, (rx != 0) ? (rx + off) : 0, chunk);
    if (rc != ZL_SPI_OK) {
      return rc;
    }
    off = (uint16_t)(off + chunk);
  }
  return ZL_SPI_OK;
}

int zl_spi_write_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint16_t n) {
  return zl_spi_transfer_pin(port, bit, tx, 0, n);
}

const char *zl_spi_error_name(int code) {
  switch (code) {
  case ZL_SPI_OK:
    return "ok";
  case ZL_SPI_ERR_NO_BUS:
    return "no-bus";
  case ZL_SPI_ERR_NOT_INIT:
    return "not-init";
  case ZL_SPI_ERR_HZ:
    return "bad-hz";
  case ZL_SPI_ERR_MODE:
    return "bad-mode";
  case ZL_SPI_ERR_TIMEOUT_TXE:
    return "timeout-txe";
  case ZL_SPI_ERR_TIMEOUT_RXNE:
    return "timeout-rxne";
  case ZL_SPI_ERR_TIMEOUT_BSY:
    return "timeout-bsy";
  case ZL_SPI_ERR_MODF:
    return "mode-fault";
  case ZL_SPI_ERR_OVR:
    return "overrun";
  default:
    return "?";
  }
}

/* ══ ADC1（单次、轮询、12 位）══════════════════════════════════════════════════
 *
 * 事实来源：esp-idf `hal/esp32c3/include/hal/adc_ll.h` 的 oneshot 一族（逐行）：
 *   · 时钟：`adc_ll_digi_clk_sel()` → `APB_ADC_CLKM_CONF.CLK_SEL = 2` +
 *     `CTRL.SAR_CLK_GATED = 1`（原文「Only support APB clock, should always set to 1 or 2」）；
 *     `adc_ll_digi_controller_clk_div()` → `CLKM_DIV_NUM/B/A`；
 *   · 上电：`adc_ll_digi_set_power_manage(ADC_LL_POWER_BY_FSM)` →
 *     `CTRL.SAR_CLK_GATED = 1` 且 `CTRL.XPD_SAR_FORCE = 0`（FSM 控制 XPD，轮询模式）；
 *   · FSM 等待：`adc_ll_digi_set_fsm_time()` → `FSM_WAIT.RSTB_XPD_STANDBY`；
 *   · SAR 分频：`adc_ll_digi_set_clk_div()` → `CTRL.SAR_CLK_DIV`；
 *   · 通道/衰减/使能：`adc_oneshot_ll_set_channel()`（`ONETIME_SAMPLE.ONETIME_CHANNEL`）、
 *     `adc_oneshot_ll_set_atten()`（`..._ATTEN`）、`adc_oneshot_ll_enable()`（`ADC1_ONETIME_SAMPLE`）；
 *   · 启动：`adc_oneshot_ll_start()`（`ONETIME_SAMPLE.ONETIME_START`）；
 *   · 完成：`adc_oneshot_ll_get_event(ADC_LL_EVENT_ADC1_ONESHOT_DONE)` = `INT_RAW` 的
 *     `BIT(31)`（`adc_ll.h:30`），清除用 `adc_oneshot_ll_clear_event()`（`INT_CLR`）；
 *   · 结果：`adc_oneshot_ll_get_raw_result()` = `APB_SARADC1_DATA_STATUS.ADC1_DATA & 0xfff`
 *     （`adc_ll.h:830`，注意它自己也是 `& 0xfff`）。
 *   · 通道表：`soc/adc_channel.h`（GPIO0..4 = ADC1_CH0..4）。
 *
 * **没做的事（如实登记，不假装）**：
 *   ① **校准**：`adc_ll_calibration_init/prepare/finish/set_calibration_param()` 走片内
 *      REGI2C（`REGI2C_WRITE_MASK(I2C_SAR_ADC, ...)`）+ eFuse 里的初始码；本批没有取到
 *      REGI2C 时序与 eFuse 布局的可验证依据 ⇒ **不写半个实现**，读回的值是**未校准**的
 *      12 位原始码（这一点写在 `drivers.h` 的 ADC 一节与 SOURCE 里）。
 *   ② `adc_ll_set_sample_cycle()`：它的第一行是 `SET_PERI_REG_MASK(RTC_CNTL_ANA_CONF_REG,
 *      RTC_CNTL_SAR_I2C_PU)` 再写片内 REGI2C ⇒ 同上，用上电默认值。
 *   ③ ADC2（GPIO5）：要过仲裁器（`adc_ll_set_arbiter_work_mode/priority` +
 *      `APB_ADC_ARB_CTRL` 的 grant force），且与 WiFi 共用 ⇒ 不实现、GPIO5 不标 `Adc`。
 *
 * **引脚配置**：ADC 通道是**固定的模拟连接**（不经 GPIO 矩阵），所以只把 IO_MUX 设成
 * "GPIO 功能 + 关上下拉 + 关输入缓冲"（`MCU_SEL=1`、清 `FUN_PU/FUN_PD`、清 `FUN_IE`）——
 * 数字输入缓冲在模拟脚上会漏电/抬高读数。**硅上未验证**。 */
void zl_adc_init_pin(uint8_t port, uint8_t bit) {
  int gpio = zl_c3_gpio_of(port, bit);
  int ch = zl_c3_adc_channel(gpio);
  if (ch < 0) {
    zl_panic("ESP32-C3 ADC：该引脚没有 ADC1 通道（只有 GPIO0..4 = ADC1_CH0..CH4；"
             "GPIO5 是 ADC2_CH0，本包未实现）");
  }
  /* 外设时钟门（复位 1；显式置位） */
  ZL_SYSTEM->PERIP_CLK_EN0 |= ZL_C3_SYSTEM_APB_SARADC_CLK_EN;
  (void)ZL_SYSTEM->PERIP_CLK_EN0;
  /* 数字控制器时钟：APB + 分频 + 时钟使能 */
  ZL_APB_SARADC->CLKM_CONF =
      (ZL_C3_ADC_CLKM_DIV_NUM & ZL_C3_ADC_CLKM_CONF_DIV_NUM_MASK) |
      ((ZL_C3_ADC_CLKM_DIV_B & 0x3Fu) << ZL_C3_ADC_CLKM_CONF_DIV_B_SHIFT) |
      ((ZL_C3_ADC_CLKM_DIV_A & 0x3Fu) << ZL_C3_ADC_CLKM_CONF_DIV_A_SHIFT) |
      (1u << ZL_C3_ADC_CLKM_CONF_CLK_EN_SHIFT) |
      (ZL_C3_ADC_CLK_SEL_APB << ZL_C3_ADC_CLKM_CONF_CLK_SEL_SHIFT);
  /* 上电（FSM 控制 XPD）+ SAR 分频 + FSM 等待 */
  ZL_APB_SARADC->CTRL = (ZL_APB_SARADC->CTRL & ~(ZL_C3_ADC_CTRL_XPD_SAR_FORCE_MASK
                                                 << ZL_C3_ADC_CTRL_XPD_SAR_FORCE_SHIFT)) |
                        (1u << ZL_C3_ADC_CTRL_SAR_CLK_GATED_SHIFT) |
                        ((ZL_C3_ADC_SAR_CLK_DIV & ZL_C3_ADC_CTRL_SAR_CLK_DIV_MASK)
                         << ZL_C3_ADC_CTRL_SAR_CLK_DIV_SHIFT);
  ZL_APB_SARADC->FSM_WAIT =
      ((ZL_C3_ADC_FSM_STANDBY_WAIT & ZL_C3_ADC_FSM_WAIT_MASK)
       << ZL_C3_ADC_FSM_WAIT_STANDBY_SHIFT) |
      ((ZL_C3_ADC_FSM_RSTB_WAIT & ZL_C3_ADC_FSM_WAIT_MASK) << ZL_C3_ADC_FSM_WAIT_RSTB_SHIFT) |
      ((ZL_C3_ADC_FSM_START_WAIT & ZL_C3_ADC_FSM_WAIT_MASK) << ZL_C3_ADC_FSM_WAIT_XPD_SHIFT);
  /* 衰减（全通道共用）＋ 通道本身在每次读时写 */
  ZL_APB_SARADC->ONETIME_SAMPLE =
      (ZL_APB_SARADC->ONETIME_SAMPLE &
       ~(ZL_C3_ADC_ONETIME_ATTEN_MASK << ZL_C3_ADC_ONETIME_ATTEN_SHIFT)) |
      ((ZL_C3_ADC_ATTEN_DB12 & ZL_C3_ADC_ONETIME_ATTEN_MASK)
       << ZL_C3_ADC_ONETIME_ATTEN_SHIFT);
  /* 引脚：GPIO 功能、关上下拉、关数字输入缓冲 */
  {
    volatile uint32_t *mux = zl_c3_mux_reg((uint32_t)gpio);
    uint32_t v = *mux;
    v = (v & ~0x7u) | ZL_C3_MCU_SEL_GPIO_FUNC;
    v &= ~(ZL_C3_FUN_PU | ZL_C3_FUN_PD | ZL_C3_FUN_IE);
    *mux = v;
    ZL_C3_WR32(&ZL_GPIO->ENABLE_W1TC, (1u << (uint32_t)gpio)); /* 不驱动这个脚 */
  }
}

uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit) {
  int gpio = zl_c3_gpio_of(port, bit);
  int ch = zl_c3_adc_channel(gpio);
  if (ch < 0) {
    zl_panic("ESP32-C3 ADC：该引脚没有 ADC1 通道（只有 GPIO0..4）");
  }
  /* 清上一次的 DONE，再写通道 + 使能 + 启动（顺序照 `adc_oneshot_ll_*` 的用法） */
  ZL_C3_WR32(&ZL_APB_SARADC->INT_CLR, (1u << ZL_C3_ADC_INT_ADC1_DONE_SHIFT));
  ZL_APB_SARADC->ONETIME_SAMPLE =
      (ZL_APB_SARADC->ONETIME_SAMPLE &
       ~(ZL_C3_ADC_ONETIME_CHANNEL_MASK << ZL_C3_ADC_ONETIME_CHANNEL_SHIFT)) |
      (((uint32_t)ch & ZL_C3_ADC_ONETIME_CHANNEL_MASK) << ZL_C3_ADC_ONETIME_CHANNEL_SHIFT) |
      (1u << ZL_C3_ADC_ONETIME_ADC1_SAMPLE_SHIFT);
  ZL_APB_SARADC->ONETIME_SAMPLE |= (1u << ZL_C3_ADC_ONETIME_START_SHIFT);
  {
    uint32_t guard = ZL_HW_TIMEOUT;
    while ((ZL_C3_RD32(&ZL_APB_SARADC->INT_RAW) & (1u << ZL_C3_ADC_INT_ADC1_DONE_SHIFT)) == 0u) {
      if (--guard == 0u) {
        zl_panic("ESP32-C3 ADC：转换超时（ADC1_DONE 一直不置位）—— 不返回假数据");
      }
    }
  }
  ZL_C3_WR32(&ZL_APB_SARADC->INT_CLR, (1u << ZL_C3_ADC_INT_ADC1_DONE_SHIFT));
  return (uint16_t)(ZL_APB_SARADC->SAR1DATA_STATUS & ZL_C3_ADC_RESULT_MASK);
}

/* ── ADC 扩展接口（2026-11-02）：可配分辨率（连续转换**未实现**，点名停机）──────
 *
 * `.bss` 必须为 0 ⇒ 不存静态变量：分辨率由调用方每次把 `resolution_bits` 传给
 * `zl_adc_read_pin_ex()`（N<12 ⇒ 右移取高位）。老接口仍是「12 位满分辨率 + 单次」。
 * 连续转换：C3 要走数字控制器（TIMER_EN/模式表）+ DMA 或 ADC2 仲裁器，本包只取证了 ONETIME
 * 路径 ⇒ `continuous != 0` 时 **`zl_panic` 点名**，不静默当单次（`[adc].continuous_driver = false`）。
 * **真板未验证 ✗**。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous) {
  int gpio = zl_c3_gpio_of(port, bit);
  int ch = zl_c3_adc_channel(gpio);
  if (ch < 0) {
    zl_panic("ESP32-C3 ADC：该引脚没有 ADC1 通道（只有 GPIO0..4）");
  }
  if (resolution_bits != 0u && resolution_bits > 12u) {
    zl_panic("ESP32-C3 ADC：分辨率超过硬件位数（固定 12 位）—— cgen 应先按 [adc] 事实拦住");
  }
  if (continuous != 0u) {
    zl_panic("ESP32-C3 ADC：本包驱动未实现连续转换（数字控制器/DMA 与模式表未取证）");
  }
  zl_adc_init_pin(port, bit); /* 时钟/上电/衰减/引脚（与老路径同一份实现）*/
}

uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits) {
  uint16_t raw;
  if (resolution_bits != 0u && resolution_bits > 12u) {
    zl_panic("ESP32-C3 ADC：分辨率超过硬件位数（固定 12 位）—— cgen 应先按 [adc] 事实拦住");
  }
  raw = zl_adc_read_pin(port, bit); /* 单次 oneshot（与老接口同一路径）*/
  if (resolution_bits != 0u && resolution_bits < 12u) {
    raw = (uint16_t)(raw >> (12u - (uint32_t)resolution_bits));
  }
  return raw;
}

