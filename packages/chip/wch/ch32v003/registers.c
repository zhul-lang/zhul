/* CH32V003（青稞 V2A / RV32EC）的运行时挂钩实现（spec/packages.md §4.3）。
 *
 * 寄存器名/位号全部来自厂商 SVD 生成物（`registers.h`）与厂商 SVD 的位定义；
 * 没有出处的不写（见 SOURCE 的「未核实」）。
 *
 * 与 Arm 的差别（S18 说的"非 Arm 的真正缺口是运行时/启动/链接脚本"）：
 *   - 没有 SysTick：系统时基是 WCH 的 **STK**，**映射在外设地址空间**（0xE000F000 起）
 *     而不是 CSR —— 这颗核**没有**标准 `mtime`/`cycle`/`time`，不能照通用 RISC-V 写；
 *   - 没有 NVIC/PRIMASK：临界区是 `mstatus.MIE`（CSR 0x300），中断是 WCH 的 PFIC 机制；
 *   - 没有内存向量表：trap 入口在 `mtvec`，由启动文件（startup_riscv.c）装。
 */
#include "drivers.h"

/* ── 寄存器读写入口 ────────────────────────────────────────────────────────────
 * 真机档：`ZL_V003_RD32/WR32` 就是一次 volatile 访存（**零开销**，没有函数调用）。
 * 宿主夹具（`crates/zl/tests/fixtures/hal_ch32v003_fake.c`）把这两个宏换成
 * `sim_read/sim_write`，于是"读状态寄存器"能驱动设备模型（I2C 从机、SPI 移位器、
 * ADC 的 EOC/SWSTART、STK 计数器）。与 esp32c3 / stm32f103c8t6 同一做法：
 * **只有需要模型参与的那几个点**走入口，其余仍是直接访存（夹具从假内存里读回值来断言）。 */
#ifndef ZL_V003_RD32
#define ZL_V003_RD32(p) (*(p))
#endif
#ifndef ZL_V003_WR32
#define ZL_V003_WR32(p, v) ((*(p)) = (v))
#endif
#define ZL_V003_RD(expr) ZL_V003_RD32(&(expr))
#define ZL_V003_WR(expr, v) ZL_V003_WR32(&(expr), (v))


/* ── STK（系统时基）位号（来源：厂商 SVD 的 PFIC 段 ＋ 厂商 EVT 的 SYSTICK 示例）──
 * STK_CTLR：bit0 STE（计数使能）/ bit1 STIE（中断使能）/ bit2 STCLK（时钟源选择：
 *           **1 = 系统时钟 HCLK，0 = HCLK/8**）/ bit3 STRE（自动重装）/ bit31 SWIE（软件触发）
 * STK_SR：bit0 CNTIF（计数比较命中标志）
 * STK_CNTL / STK_CMPLR：32 位计数与比较值（手册里写作 STK_CNTR / STK_CMPR）。
 *
 * STCLK 的取向**已有厂商原文**（不再是"未核实"）：官方 SYSTICK 示例
 * `EVT/EXAM/SYSTICK/SYSTICK_Interrupt/User/main.c` 写
 * `SysTick->CMP = SystemCoreClock-1; SysTick->CTLR = 0xF;`
 * —— 比较值是"一个系统时钟周期"，`0xF` = STE|STIE|STCLK|STRE（STCLK=1）⇒ **1 = HCLK**。
 * 参考手册同一节的文字（"置1选取系统时钟，置0取系统时钟的 8 分频"）与之一致。 */
#define ZL_STK_CTLR_STE (1u << 0)
#define ZL_STK_CTLR_STIE (1u << 1)
#define ZL_STK_CTLR_STCLK (1u << 2)
#define ZL_STK_CTLR_STRE (1u << 3)
#define ZL_STK_SR_CNTIF (1u << 0)
/* PFIC 的中断使能寄存器：**系统时基也要单独使能**（厂商 SYSTICK 示例第一句就是
 * `NVIC_EnableIRQ(SysTick_IRQn)`，`SysTick_IRQn = 12`，见厂商头 ch32v00x.h 的 IRQn 表；
 * `NVIC_EnableIRQ` 在 core_riscv.h 里就是 `PFIC->IENR[irq>>5] = 1 << (irq & 31)`）。
 * 不使能它，STK 的 CNTIF 会置起来但**中断永远不来** —— 那种"看着在跑、其实不走"最难查。 */
#define ZL_SYSTICK_IRQ 12u

/* ── 临界区：mstatus.MIE（RISC-V 标准 CSR 0x300 的 bit3）──
 *
 * 宿主档假外设（`ZL_CHIP_HOST_TEST`，见 `crates/zl/tests/fixtures/hal_ch32v003_fake.c`）
 * 编不了这两条 RISC-V 指令 —— 那一档不测中断，两个函数直接省掉（缺了谁调用谁会在
 * 链接期报缺符号，不会静默变成一个空函数；与 esp32c3 / stm32f103c8t6 同一做法）。 */
#ifndef ZL_CHIP_HOST_TEST
void zl_chip_irq_disable(void) { __asm__ volatile("csrci mstatus, 8" ::: "memory"); }
void zl_chip_irq_enable(void) { __asm__ volatile("csrsi mstatus, 8" ::: "memory"); }
#endif

/* ── 时钟树：HSE 直连（HCLK = SYSCLK = HSE）──
 *
 * 序列来源：厂商 EVT `EVT/EXAM/SRC/Startup/system_ch32v00x.c` 的 `SetSysClockTo_24MHz_HSE()`
 *（同族的 24MHZ_HSI / 48MHz_HSE 等分支也在那里）；位号来源：厂商头
 * `EVT/EXAM/SRC/Peripheral/inc/ch32v00x.h` 的 `RCC_HSEON(0x00010000)` /
 * `RCC_HSERDY(0x00020000)` / `RCC_SW(0x3)` / `RCC_SW_HSE(0x1)` / `RCC_SWS(0xC)` /
 * `RCC_SWS_HSE(0x4)` / `RCC_AFIOEN(0x1)` / `FLASH_ACTLR_LATENCY_0(0)`；寄存器名与偏移
 * 来自 SVD 生成物（`ZL_RCC` / `ZL_FLASH` / `ZL_AFIO`，偏移由
 * `crates/zl/tests/svd_offsets.rs` 逐条核对）。
 *
 * 本包**只实现 HSE 直连**：板级 `[clock]` 的 sysclk 必须等于 hse_hz。要别的频率
 *（如厂商的 48MHz = HSE×2 走 PLL）得按上面那份 EVT 代码补 PLL 序列 —— 在补出来之前
 * **点名停机**，不猜、不静默换档。 */
void zl_chip_clock_init(void) {
#if !defined(ZL_CLOCK_SYSCLK_HZ) || !defined(ZL_CLOCK_HSE_HZ)
  /* 构建期已拦（`ZL_CHIP_REQUIRES_BOARD_CLOCK` + `zl build` 的检查）；这里是防御性停机 */
  zl_panic("CH32V003 时钟：没有板级 [clock]（HSE/HCLK 未知）");
#else
  if (ZL_CLOCK_SYSCLK_HZ != ZL_CLOCK_HSE_HZ) {
    zl_panic("CH32V003 时钟：只实现 HSE 直连（HCLK = HSE）");
  }
  /* 与厂商代码一致：先把 PA1/PA2 的 GPIO 功能关掉（晶振脚），再开 HSE */
  ZL_RCC->APB2PCENR |= (1u << 0); /* RCC_AFIOEN */
  ZL_AFIO->PCFR |= (1u << 15);
  ZL_RCC->CTLR |= (1u << 16); /* RCC_HSEON */
  {
    uint32_t guard = 1000000u;
    while ((ZL_RCC->CTLR & (1u << 17)) == 0u && guard > 0u) { /* RCC_HSERDY */
      guard--;
    }
    if (guard == 0u) {
      zl_panic("CH32V003 时钟：HSE 未起振");
    }
  }
  ZL_FLASH->ACTLR &= ~0x3u; /* 24MHz 及以下：Flash 0 等待周期（厂商 LATENCY_0） */
  ZL_RCC->CFGR0 &= ~0x3u;
  ZL_RCC->CFGR0 |= 0x1u; /* RCC_SW_HSE：HCLK = SYSCLK = HSE（HPRE 保持 DIV1） */
  {
    uint32_t guard = 1000000u;
    while ((ZL_RCC->CFGR0 & 0xCu) != 0x4u && guard > 0u) { /* RCC_SWS_HSE */
      guard--;
    }
    if (guard == 0u) {
      zl_panic("CH32V003 时钟：SYSCLK 未切到 HSE");
    }
  }
#endif
}

/* ── 周期节拍：STK 计数 + 比较值 ── */
void zl_chip_tick_init(uint32_t hz) {
  if (hz == 0u) {
    zl_panic("CH32V003 节拍：hz 不能为 0");
  }
#if !ZL_STK_HCLK_KNOWN
  /* **点名报错**：没有板级 `[clock]` 就不知道 HCLK，重装值只能靠猜 ——
   * 猜错会得到"看起来在跑、时间全错"的固件（最难查的一类）。
   * 正常情况下 `zl build` 已经在构建期拦下这一档（ZL_CHIP_REQUIRES_BOARD_CLOCK）。 */
  zl_panic("CH32V003 节拍：没有板级 [clock]（HCLK 未知）");
#else
  if (ZL_STK_HCLK_HZ < hz) {
    zl_panic("CH32V003 节拍：HCLK 低于请求频率");
  }
  /* **只支持 1 kHz**：RV32EC 没有硬件除法，`HCLK / hz`（hz 是运行期参数）会拉
   * `__udivsi3` —— 而 `-nostdlib` 下没有 libgcc，链接期会缺符号。这里改成
   * `HCLK / 1000u`（编译期常量除法，clang 展开成乘加），并对别的频率**点名拒绝**
   * 而不是留一个链接不过或算错的分支。运行时目前只会请求 1000（见 zl_rt_init）。 */
  if (hz != 1000u) {
    zl_panic("CH32V003 节拍：只实现 1 kHz");
  }
  uint32_t reload = (ZL_STK_HCLK_HZ / 1000u) - 1u;
  ZL_V003_WR(ZL_PFIC->STK_CTLR, 0u); /* 先停：改比较值时不要在半路命中 */
  ZL_V003_WR(ZL_PFIC->STK_SR, 0u);   /* 清 CNTIF（写 0 清除） */
  ZL_V003_WR(ZL_PFIC->STK_CNTL, 0u);
  ZL_V003_WR(ZL_PFIC->STK_CMPLR, reload);
  /* **PFIC 侧也要使能这一路中断**（厂商示例的 NVIC_EnableIRQ(SysTick_IRQn=12)）；
   * IENR1 覆盖 IRQ 0..31，写 1 使能（PFIC 的 IENR 是 write-only 的置位寄存器）。 */
  ZL_PFIC->IENR1 = (1u << ZL_SYSTICK_IRQ);
  /* STCLK = 1 取 HCLK（取向见文件头：厂商 SYSTICK 示例用 0xF 配 SystemCoreClock-1 的周期）；
   * STRE = 1 自动重装；STIE = 1 允许时基中断；STE = 1 开跑。 */
  ZL_V003_WR(ZL_PFIC->STK_CTLR,
             ZL_STK_CTLR_STE | ZL_STK_CTLR_STIE | ZL_STK_CTLR_STCLK | ZL_STK_CTLR_STRE);
  /* 自检：计数器必须真的在走（时钟/分频写错时这里就暴露，而不是等"节拍不动"） */
  {
    uint32_t a = ZL_V003_RD(ZL_PFIC->STK_CNTL);
    uint32_t guard = 100000u;
    while (ZL_V003_RD(ZL_PFIC->STK_CNTL) == a && guard > 0u) {
      guard--;
    }
    if (guard == 0u) {
      zl_panic("CH32V003 节拍：STK 没有在计数");
    }
  }
#endif
}

/* 单调毫秒：由节拍中断推进的运行时计数（`zl_tick_isr()`）。
 *
 * 为什么不读 STK 计数器换算：中断每来一次就是一拍，计数本身就是毫秒
 *（`zl_rt_init` 按 1 kHz 启）。读计数器换算会额外引入"HCLK 与分频是否与声明一致"的假设。 */
uint32_t zl_chip_tick_ms(void) { return zl_tick_ms; }

/* ── 软复位：PFIC.SCTLR.SYSRESET（SVD 给的 bit31）── */
void zl_chip_reset(void) {
  ZL_PFIC->SCTLR |= (1u << 31);
  /* 复位若没生效，**停机**而不是继续跑（继续跑会得到"看起来复位了"的假象）。 */
  for (;;) {
    __asm__ volatile("nop");
  }
}

/* ── RISC-V trap / 中断分发（走**厂商机制**：内存向量表 + 硬件压栈）──
 *
 * 与厂商路径的差异（本轮对齐，仍**未在硅上验证**）：厂商启动文件把 `mtvec` 写成
 * `向量表基址 | 3`（低两位 = 3）并开 `INTSYSCR` 的硬件压栈；本仓库以前走的是
 * "通用 trap 入口"（`mtvec` = 入口地址、低两位 0、`mcause` 分发）。现在本包声明
 * `ZL_CHIP_OWNS_MTVEC`，由启动文件按厂商序列装 `mstatus`/`0x804`/`mtvec`，表在这里。
 *
 * 表里**每个槽位都指向同一个入口** `zl_v003_vector_entry`：它把 `mcause`/`mepc`
 * 交给本函数。这样有两个好处：①不必为每个中断名写一个桩；
 * ②即便"模式 3 的表项语义"与我们的理解有偏差，也不会出现"某个号落进空槽位"。
 * 来源：厂商 `vendor/startup_ch32v00x.S`（`_start` 起 39 个 `.word` 槽位、
 * `csrw mtvec` / `csrw 0x804` 的序列）。 */

/* 入口：保存调用者保存寄存器（RV32EC 只有 8 个）→ 交给 C → 恢复 → mret。
 * 硬件压栈已经在做同一件事时，这一保存是**多余但无害**的；反过来，如果某颗核的
 * 硬件压栈语义与预期不同，这一保存就是正确性所必需的（宁可多存 32 字节）。 */
#ifndef ZL_CHIP_HOST_TEST /* 宿主编不了 RISC-V 的 csrr/mret（见文件头）*/
__attribute__((naked, used, section(".text.zl_vector"))) void zl_v003_vector_entry(void) {
  __asm__ volatile("addi sp, sp, -32\n"
                   "sw ra,  0(sp)\n"
                   "sw t0,  4(sp)\n"
                   "sw t1,  8(sp)\n"
                   "sw t2, 12(sp)\n"
                   "sw a0, 16(sp)\n"
                   "sw a1, 20(sp)\n"
                   "sw a2, 24(sp)\n"
                   "sw a3, 28(sp)\n"
                   "csrr a0, mcause\n"
                   "csrr a1, mepc\n"
                   "call zl_chip_trap_handler\n"
                   "lw ra,  0(sp)\n"
                   "lw t0,  4(sp)\n"
                   "lw t1,  8(sp)\n"
                   "lw t2, 12(sp)\n"
                   "lw a0, 16(sp)\n"
                   "lw a1, 20(sp)\n"
                   "lw a2, 24(sp)\n"
                   "lw a3, 28(sp)\n"
                   "addi sp, sp, 32\n"
                   "mret\n");
}
#endif /* ZL_CHIP_HOST_TEST */

/* 向量表：槽位号 = 中断号（0..ZL_IRQ_MAX = 38），全部指向同一个入口。
 * `aligned(4)`：表项是 32 位地址（厂商表也是 `.align 2`）。 */
#ifndef ZL_IRQ_MAX
#define ZL_IRQ_MAX 38 /* 与 interrupts.h 一致；缺了头文件时的兜底 */
#endif
#define ZL_V003_VECTOR_COUNT (ZL_IRQ_MAX + 1)
#define ZL_V003_VEC_ENTRY ((uint32_t)&zl_v003_vector_entry)

#ifndef ZL_CHIP_HOST_TEST
__attribute__((used, section(".zl_vector"), aligned(4))) const uint32_t
    zl_chip_vector_table[ZL_V003_VECTOR_COUNT] = {
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY,
    ZL_V003_VEC_ENTRY
};
#undef ZL_V003_VEC_ENTRY
#endif /* ZL_CHIP_HOST_TEST */

/* ── PFIC 侧使能链（`zl_rt_register_irq` 登记时调用）──
 *
 * 以前**完全没有这一步**：向量表/陷阱入口会分发，但 PFIC 的 IENR 没置位 ⇒
 * 中断永远不来，而且没有任何提示。厂商 `core_riscv.h` 的 `NVIC_EnableIRQ` 就是
 * `PFIC->IENR[irq >> 5] = 1 << (irq & 31)`（SVD 生成物里是 IENR1..IENR4）。 */
void zl_chip_irq_route_enable(int idx) {
  if (idx < 0 || idx > ZL_IRQ_MAX) {
    return;
  }
  volatile uint32_t *ienr = &ZL_PFIC->IENR1 + (uint32_t)idx / 32u;
  *ienr = 1u << ((uint32_t)idx & 31u);
}

/* ── 中断分发 ──
 *
 * WCH 的中断走 PFIC（不是通用 PLIC）。这里的顺序：
 *   ① `STK_SR.CNTIF`（系统时基，IRQ 12）→ 清标志 + `zl_tick_isr()`；
 *   ② 否则扫 PFIC 的 `IACTR1..4`（"正在活动的中断号"，厂商 `core_riscv.h` 的
 *      `NVIC_GetActive()` 读的就是它，SVD 生成物里是 IACTR1..IACTR4）→
 *      `zl_irq_dispatch(号)`（号 = 芯片中断号，与登记用的号同一个来源）；
 *   ③ 都不是 → **点名停机**（不假装处理了）。
 * 异常（mcause 最高位 = 0）一律停机：原样 `mret` 会原地再 trap。 */
static int zl_v003_active_irq(void) {
  volatile uint32_t *iactr = &ZL_PFIC->IACTR1;
  for (int i = 0; i < 4; i++) {
    uint32_t v = iactr[i];
    if (v != 0u) {
      /* 取最低置位 */
      int bit = 0;
      while (((v >> bit) & 1u) == 0u && bit < 31) {
        bit++;
      }
      return i * 32 + bit;
    }
  }
  return -1;
}

void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc) {
  (void)mcause;
  (void)mepc;
  if ((ZL_V003_RD(ZL_PFIC->STK_SR) & ZL_STK_SR_CNTIF) != 0u) {
    ZL_V003_WR(ZL_PFIC->STK_SR, 0u); /* 清 CNTIF */
    zl_tick_isr();
    return;
  }
  int irq = zl_v003_active_irq();
  if (irq >= 0) {
    zl_irq_dispatch(irq);
    return;
  }
  /* 既不是系统时基、PFIC 也没有活动的中断号 —— 明确停机，不假装处理了 */
  zl_panic("CH32V003：无法识别的中断");
}

/* ── 数字 GPIO 输出 ──
 *
 * 事实来源：厂商 EVT `EVT/EXAM/SRC/Peripheral/src/ch32v00x_gpio.c` 的 `GPIO_Init`
 *（CFGLR 每引脚 4 位；输出推挽 = `GPIO_Mode_Out_PP|GPIO_Speed_30MHz` = 0b0011；
 * 置位写 `BSHR`、清位写 `BCR`，都是**单次写**、不读改写）
 * ＋ 厂商头 `ch32v00x.h` 的 `RCC_IOPAEN(1<<2)` / `RCC_IOPCEN(1<<4)` / `RCC_IOPDEN(1<<5)`。
 * 端口号用编译器那一套（A=0、C=2、D=3，见 registers.h 的 ZL_PORT_*）。 */
static zl_gpioa_t *zl_gpio_port(uint8_t port) {
  if (port == ZL_PORT_A) {
    return ZL_GPIOA;
  }
  if (port == ZL_PORT_C) {
    return ZL_GPIOC;
  }
  if (port == ZL_PORT_D) {
    return ZL_GPIOD;
  }
  return 0;
}

static uint32_t zl_gpio_clock_bit(uint8_t port) {
  if (port == ZL_PORT_A) {
    return (1u << 2); /* RCC_IOPAEN */
  }
  if (port == ZL_PORT_C) {
    return (1u << 4); /* RCC_IOPCEN */
  }
  if (port == ZL_PORT_D) {
    return (1u << 5); /* RCC_IOPDEN */
  }
  return 0u;
}

void zl_gpio_init_pin(uint8_t port, uint8_t bit) {
  zl_gpioa_t *g = zl_gpio_port(port);
  uint32_t clk = zl_gpio_clock_bit(port);
  if (g == 0 || bit > 7u || clk == 0u) {
    /* 编译器已按芯片包的引脚表校验过；走到这里说明包与驱动不一致 —— 点名，不静默写错寄存器 */
    zl_panic("CH32V003 GPIO：端口/位号不在引脚表里（端口只有 A/C/D）");
  }
  ZL_RCC->APB2PCENR |= clk;
  {
    uint32_t sh = (uint32_t)bit * 4u;
    g->CFGLR = (g->CFGLR & ~(0xFu << sh)) | (0x3u << sh); /* 输出推挽 50MHz */
  }
}

void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value) {
  zl_gpioa_t *g = zl_gpio_port(port);
  if (g == 0 || bit > 7u) {
    return;
  }
  if (value != 0u) {
    g->BSHR = (1u << bit); /* 置位 */
  } else {
    g->BCR = (1u << bit); /* 清位 */
  }
}

/* ── 输入引脚配置 + 读电平（docs/15 S28）──
 *
 * 事实来源：厂商 `EVT/EXAM/SRC/Peripheral/src/ch32v00x_gpio.c` 的 `GPIO_Init`
 *   （`currentmode = (mode & 0x0F) | ((mode & 0x10) ? speed : 0)`，写进 CFGLR 的 4 位/引脚）：
 *   - `GPIO_Mode_IN_FLOATING = 0x04` ⇒ 4 位 = 0b0100（CNF=01 浮空输入、MODE=00 输入）；
 *   - `GPIO_Mode_IPU = 0x48` ⇒ 4 位 = 0b1000（CNF=10 上/下拉输入），再 `BSHR` 置位选**上拉**；
 *   - `GPIO_Mode_IPD = 0x28` ⇒ 同样是 0b1000，再 `BCR` 清位选**下拉**。
 *   读电平读 **`INDR`**（同一份 SVD 生成的输入数据寄存器）。
 * 以前这里**没有**输入配置这一档：输入脚被当成输出配成推挽（输出寄存器复位值是低电平，
 * 等于芯片在把脚拉低），读的又是"上次写入值" —— 按键类程序永远认为自己被按着。 */
void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull) {
  zl_gpioa_t *g = zl_gpio_port(port);
  uint32_t clk = zl_gpio_clock_bit(port);
  if (g == 0 || bit > 7u || clk == 0u) {
    zl_panic("CH32V003 GPIO：端口/位号不在引脚表里（端口只有 A/C/D）");
  }
  ZL_RCC->APB2PCENR |= clk;
  {
    uint32_t sh = (uint32_t)bit * 4u;
    /* 浮空输入 0b0100；上/下拉输入 0b1000（上下拉由 BSHR/BCR 的 ODR 位选） */
    const uint32_t cfg = (pull == ZL_PULL_NONE) ? 0x4u : 0x8u;
    g->CFGLR = (g->CFGLR & ~(0xFu << sh)) | (cfg << sh);
  }
  if (pull == ZL_PULL_UP) {
    g->BSHR = (1u << bit);
  } else if (pull == ZL_PULL_DOWN) {
    g->BCR = (1u << bit);
  }
}

uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit) {
  zl_gpioa_t *g = zl_gpio_port(port);
  if (g == 0 || bit > 7u) {
    return 0u;
  }
  return (uint8_t)((g->INDR >> bit) & 1u);
}

/* ── USART1（真机档串口）──
 *
 * 引脚（厂商 `EVT/EXAM/USART/USART_Polling/User/main.c`）：**TX = PD5、RX = PD6**，
 * `GPIO_Init(GPIOD, Pin_5, AF_PP)` + `GPIO_Init(GPIOD, Pin_6, IN_FLOATING)`；
 * 时钟 `RCC_APB2Periph_GPIOD | RCC_APB2Periph_USART1`。
 * 位号（厂商头 `ch32v00x.h`，全部逐条对过）：
 *   STATR  TXE = 0x0080、RXNE = 0x0020、PE|FE|NE|ORE = 0x000F
 *   CTLR1  UE = 0x2000、TE = 0x0008、RE = 0x0004（8 位、无校验、1 停止位 ⇒ M/PCE/STOP 全 0）
 *   DATAR  数据在低 9 位（`USART_DATAR_DR = 0x01FF`）
 *   RCC    APB2PCENR：IOPDEN(1<<5) | USART1EN(1<<14)
 * **只有这一组映射**：别的引脚**点名停机**（AFIO 重映射表要数据手册的引脚复用章节，
 * 本包没有那份来源 —— 不猜）。 */
#define ZL_V003_USART_TXE (1u << 7)
#define ZL_V003_USART_RXNE (1u << 5)
#define ZL_V003_USART_RCC_IOPD (1u << 5)   /* RCC_IOPDEN */
#define ZL_V003_USART_RCC_USART1 (1u << 14) /* RCC_USART1EN */

/* PCLK2：USART1 挂在 APB2 上，而本包的时钟树只把 HCLK 切到 HSE、**没动 PPRE2**
 *（复位值 = 不分频）⇒ PCLK2 = SYSCLK = 板级 `[clock]` 的 sysclk_hz。
 * 没有板级 `[clock]` 时构建期就被拦下（`ZL_CHIP_REQUIRES_BOARD_CLOCK`）。 */
static uint32_t zl_v003_pclk2(void) {
#ifdef ZL_CLOCK_SYSCLK_HZ
  return ZL_CLOCK_SYSCLK_HZ;
#else
  zl_panic("CH32V003 USART1：没有板级 [clock]（PCLK2 未知）");
  return 0u;
#endif
}

static zl_usart1_t *zl_v003_usart_of(uint8_t port, uint8_t bit) {
  /* 只认 TX 脚（与板级 `pub periph usart1: Uart on chip.pd5` 一致） */
  if (port == ZL_PORT_D && bit == 5u) {
    return ZL_USART1;
  }
  return 0;
}

/* 把 USART1 的两个脚配好（TX 复用推挽、RX 浮空输入），并使能 USART1 */
static void zl_v003_usart_gpio(void) {
  /* TX = PD5：CFGLR 的 4 位 = 0b1011（CNF=10 复用推挽、MODE=11 50MHz）
   * RX = PD6：4 位 = 0b0100（CNF=01 浮空输入、MODE=00 输入） */
  ZL_GPIOD->CFGLR = (ZL_GPIOD->CFGLR & ~(0xFu << (5u * 4u))) | (0xBu << (5u * 4u));
  ZL_GPIOD->CFGLR = (ZL_GPIOD->CFGLR & ~(0xFu << (6u * 4u))) | (0x4u << (6u * 4u));
}

void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  if (zl_v003_usart_of(port, bit) == 0) {
    zl_panic("CH32V003 USART1：不是本包实现的 TX（只有 PD5）");
  }
  if (baud == 0u) {
    zl_panic("CH32V003 USART1：波特率不能为 0");
  }
  ZL_RCC->APB2PCENR |= ZL_V003_USART_RCC_IOPD | ZL_V003_USART_RCC_USART1;
  zl_v003_usart_gpio();
  zl_usart1_t *u = ZL_USART1;
  u->CTLR2 = 0u; /* STOP = 1 个停止位（CTLR2 复位值即 0，这里显式写） */
  u->BRR = zl_v003_usart_brr(zl_v003_pclk2(), baud);
  u->CTLR1 = (1u << 13) | (1u << 3) | (1u << 2); /* UE | TE | RE */
}

void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  if (zl_v003_usart_of(port, bit) == 0 || baud == 0u) {
    zl_panic("CH32V003 USART1：引脚/波特率不合法");
  }
  ZL_USART1->BRR = zl_v003_usart_brr(zl_v003_pclk2(), baud);
}

void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte) {
  zl_usart1_t *u = zl_v003_usart_of(port, bit);
  if (u == 0) {
    zl_panic("CH32V003 USART1：不是本包实现的 TX（只有 PD5）");
  }
  uint32_t n = ZL_HW_TIMEOUT;
  while ((u->STATR & ZL_V003_USART_TXE) == 0u && n > 0u) {
    n--;
  }
  if (n == 0u) {
    zl_panic("CH32V003 USART1：发送超时（TXE=0）");
  }
  u->DATAR = (uint32_t)byte;
}

int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit) {
  zl_usart1_t *u = zl_v003_usart_of(port, bit);
  if (u == 0) {
    return -1;
  }
  if ((u->STATR & ZL_V003_USART_RXNE) == 0u) {
    return -1;
  }
  return (int)(u->DATAR & 0x1FFu);
}

int zl_uart_error_bits_pin(uint8_t port, uint8_t bit) {
  zl_usart1_t *u = zl_v003_usart_of(port, bit);
  if (u == 0) {
    return -1;
  }
  /* STATR：PE(0) FE(1) NE(2) ORE(3)；运行时约定的顺序是
   * bit0 校验、bit1 帧、bit2 噪声、bit3 溢出 —— 低 4 位恰好同名同位。 */
  return (int)(u->STATR & 0xFu);
}

/* ══════════════════════════════════════════════════════════════════════════════
 * I2C1 / SPI1 / ADC1 / PWM / µs 时基（2026-10-19）
 *
 * 事实来源（每条都能对回原文；URL/ref/SHA-256/许可证/页码见包内 `SOURCE`）：
 *   · **引脚复用 = AFIO 重映射表**：RM V1.6 §7.3.2.1（p.60–61）的 `AFIO_PCFR1` 位域与
 *     四条组合表（SPI1_RM / I2C1_RM+I2C1_RM1 / USART1 / TIM1_RM / TIM2_RM）。
 *     位域还与 SVD 的 `AFIO.PCFR` 字段逐条核对过（`SPI1RM[0]`/`I2C1RM[1]`/`TIM1RM[7:6]`/
 *     `TIM2RM[9:8]`/`I2C1REMAP1[22]`），并与厂商 EVT `ch32v00x_gpio.h:77-94` 的
 *     `GPIO_Remap_*` 常量交叉核对。**不许猜**：表里没有的组合一律点名停机。
 *   · **I2C 的 CCR/FREQ**：厂商 `ch32v00x_i2c.c` 的 `I2C_Init()` 逐行（标准模式
 *     `PCLK1/(2·hz)` 下限 4；快速模式 `PCLK1/(3·hz)`、`F_S=1`、`DUTY=0`）。
 *     注意这颗的 I2C **没有 TRISE 寄存器**（RM V1.6 §13.11 的寄存器表只有 8 个：
 *     CTLR1/CTLR2/OADDR1/OADDR2/DATAR/STAR1/STAR2/CKCFGR）—— 与 STM32F1 的差别就在这。
 *   · **SPI 的 BR**：RM V1.6 §14.3.1（p.164）的 `BR[2:0]` 表（000 = FHCLK/2 … 111 = /256），
 *     主模式初始化顺序照 §14.2.2（p.162）：「配置 BR/CPOL/CPHA/DEF/LSBFIRST → NSS
 *     （软件模式：SSM 置 1、SSI 置 1）→ MSTR + SPE」。
 *   · **ADC**：RM V1.6 第 9 章（10 位、8 个外部通道、`TCONV = 采样 + 11·TADCCLK`）、
 *     校准序列 §9.2.2(4)（ADON=1 → 等 2 个 ADCCLK → RSTCAL → 等它自清 → CAL → 等它自清）、
 *     采样时间编码（`SMPx = 101` = 55.5 个周期，与厂商 `ADC_SampleTime_55Cycles5` 同值）。
 *   · **PWM**：RM V1.6 第 10/11 章的 `CTLR1.CEN/ARPE`、`CHCTLRx.OCxM=110`（PWM 模式 1）、
 *     `CCER.CCxE`、`PSC`/`ATRLR`/`CHxCVR`/`SWEVGR.UG`；TIM1 是高级定时器 ⇒ 还要
 *     `BDTR.MOE=1`（厂商 `TIM_CtrlPWMOutputs()` 就是 `BDTR |= TIM_MOE`）。
 *   · **µs 时基**：RM V1.6 §6.5.4（STK 的四个寄存器，`CNT[31:0]`/`CMP[31:0]` 都是 32 位）
 *     + §6.5.4.1 的 `STRE` 语义（到 CMP 归零）+ §6.5.4.2 的 `CNTIF`（写 0 清除）。
 *
 * **本文件没有任何文件作用域的变量**：2KB SRAM 下，「上一次的值」「初始化过了没有」
 * 这类状态一个都不存 —— 初始化状态直接用外设自己的使能位（I2C 的 `CTLR1.PE`、
 * SPI 的 `CTLR1.SPE`），时间戳直接用 STK + 运行时那份 `zl_tick_ms`。
 * 证据：`llvm-nm -S registers.c.o` 里只有 `t`/`r`，没有 b/B/d/D（见 docs/17 §21）。
 * ══════════════════════════════════════════════════════════════════════════════ */

/* GPIO 的 CFGLR 每引脚 4 位（厂商 `ch32v00x_gpio.c` 的 `GPIO_Init`：
 * `currentmode = (mode & 0x0F) | ((mode & 0x10) ? speed : 0)`）。取值与 STM32F1 同名同义：
 *   0b0000 模拟输入、0b0100 浮空输入、0b1000 上/下拉输入、
 *   0b0011 推挽输出 50MHz、0b1011 复用推挽 50MHz、0b1111 复用开漏 50MHz。*/
#define ZL_V003_GPIO_CFG_ANALOG 0x0u
#define ZL_V003_GPIO_CFG_IN_FLOAT 0x4u
#define ZL_V003_GPIO_CFG_OUT_PP 0x3u
#define ZL_V003_GPIO_CFG_AF_PP 0xBu
#define ZL_V003_GPIO_CFG_AF_OD 0xFu

/* AFIO_PCFR1 的读改写（只动 mask 内的位：**PA12RM 是时钟树用的，不能被踩掉**）*/
static void zl_v003_afio_bits(uint32_t mask, uint32_t value) {
  ZL_AFIO->PCFR = (ZL_AFIO->PCFR & ~mask) | (value & mask);
}

static void zl_v003_gpio_cfg(uint8_t port, uint8_t bit, uint32_t cfg) {
  zl_gpioa_t *g = zl_gpio_port(port);
  if (g == 0 || bit > 7u) {
    zl_panic("CH32V003 复用脚：端口/位号不在引脚表里（端口只有 A/C/D）");
  }
  {
    uint32_t sh = (uint32_t)bit * 4u;
    g->CFGLR = (g->CFGLR & ~(0xFu << sh)) | ((cfg & 0xFu) << sh);
  }
}

/* PCLK1 = PCLK2 = HCLK：本包的时钟树只切 SW（HSE 直连），**不动 PPRE1/PPRE2**
 * （RM V1.6 §3.3.5.2 的 HCLK 一节：APB1/APB2 由 HPRE 决定，复位 = 不分频）。
 * 没有板级 `[clock]` 时构建期就被拦下（`ZL_CHIP_REQUIRES_BOARD_CLOCK`）。 */
static uint32_t zl_v003_pclk(void) {
#ifdef ZL_CLOCK_SYSCLK_HZ
  return ZL_CLOCK_SYSCLK_HZ;
#else
  zl_panic("CH32V003：没有板级 [clock]（总线频率未知）");
  return 0u;
#endif
}

/* ══ I2C1（主机、7 位地址）═════════════════════════════════════════════════════
 *
 * 序列照 STM32F1 那一套（这颗 I2C 是同一族的 IP：STAR1 的 SB/ADDR/BTF/TxE/RxNE/AF、
 * STAR2 的 MSL/BUSY、CTLR1 的 START/STOP/ACK/PE/SWRST —— SVD 的字段名与位号逐条对过）：
 *   主发送：START → 等 SB → 写地址 → 等 ADDR/AF → 清 ADDR（读 STAR1 再读 STAR2）→
 *           逐字节等 TxE 写 DATAR → 最后一字节等 BTF → STOP → 等 BUSY 落。
 *   主接收：START → 地址(R) → 1 字节时**先清 ACK 再清 ADDR**（否则从机会继续发下一个字节）→
 *           逐字节等 RxNE 读 DATAR；多字节时在最后一个之前清 ACK。
 *   `AF`/`BERR`/`ARLO`/`OVR` 都是 rc_w0（写 0 清除）。
 * 出处：RM V1.6 第 13 章（p.147–155）的主发送/主接收流程；位号见 SVD 的 I2C1 段。 */
#define ZL_V003_I2C_CTLR1_PE (1u << 0)
#define ZL_V003_I2C_CTLR1_START (1u << 8)
#define ZL_V003_I2C_CTLR1_STOP (1u << 9)
#define ZL_V003_I2C_CTLR1_ACK (1u << 10)
#define ZL_V003_I2C_CTLR1_SWRST (1u << 15)
#define ZL_V003_I2C_STAR1_SB (1u << 0)
#define ZL_V003_I2C_STAR1_ADDR (1u << 1)
#define ZL_V003_I2C_STAR1_BTF (1u << 2)
#define ZL_V003_I2C_STAR1_RXNE (1u << 6)
#define ZL_V003_I2C_STAR1_TXE (1u << 7)
#define ZL_V003_I2C_STAR1_BERR (1u << 8)
#define ZL_V003_I2C_STAR1_ARLO (1u << 9)
#define ZL_V003_I2C_STAR1_AF (1u << 10)
#define ZL_V003_I2C_STAR1_OVR (1u << 11)
#define ZL_V003_I2C_STAR2_MSL (1u << 0)
#define ZL_V003_I2C_STAR2_BUSY (1u << 1)
#define ZL_V003_I2C_CKCFGR_FS (1u << 15)

static int zl_v003_wait_set(volatile uint32_t *reg, uint32_t mask) {
  uint32_t n = ZL_HW_TIMEOUT;
  while ((ZL_V003_RD32(reg) & mask) == 0u) {
    if (--n == 0u) {
      return 0;
    }
  }
  return 1;
}

static int zl_v003_wait_clear(volatile uint32_t *reg, uint32_t mask) {
  uint32_t n = ZL_HW_TIMEOUT;
  while ((ZL_V003_RD32(reg) & mask) != 0u) {
    if (--n == 0u) {
      return 0;
    }
  }
  return 1;
}

/* SCL 脚 → 总线。**表里没有的组合点名停机**（不静默落到默认脚）。 */
static zl_i2c1_t *zl_v003_i2c_bus_of(uint8_t scl_port, uint8_t scl_bit, uint8_t *sda_port,
                                     uint8_t *sda_bit, int *bus) {
  *bus = zl_v003_i2c_pins(scl_port, scl_bit, sda_port, sda_bit);
  if (*bus < 0) {
    return 0;
  }
  /* PD1 = SWIO：重映射表里的 `01`（SCL/PD1、SDA/PD0）虽然存在，但 PD1 是**调试口**。
   * 把它当 I2C 用会失去调试能力（要关 SDI 才行），本包不提供 —— 点名，不静默。 */
  if (*bus == ZL_V003_I2C_BUS_SWIO) {
    return 0;
  }
  return ZL_I2C1;
}

/* 具名错误 → 与 stm32f103c8t6 **逐字相同**的名字（真机档的日志/断言靠它对齐）。 */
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

/* 错误位 → 具名码（顺手清掉，rc_w0）。 */
static int zl_v003_i2c_bus_error(zl_i2c1_t *r) {
  uint32_t sr1 = ZL_V003_RD(r->STAR1);
  if ((sr1 & ZL_V003_I2C_STAR1_BERR) != 0u) {
    ZL_V003_WR(r->STAR1, ~ZL_V003_I2C_STAR1_BERR);
    return ZL_I2C_ERR_BERR;
  }
  if ((sr1 & ZL_V003_I2C_STAR1_ARLO) != 0u) {
    ZL_V003_WR(r->STAR1, ~ZL_V003_I2C_STAR1_ARLO);
    return ZL_I2C_ERR_ARLO;
  }
  if ((sr1 & ZL_V003_I2C_STAR1_OVR) != 0u) {
    ZL_V003_WR(r->STAR1, ~ZL_V003_I2C_STAR1_OVR);
    return ZL_I2C_ERR_OVR;
  }
  return ZL_I2C_OK;
}

void zl_i2c_init_pin(uint8_t scl_port, uint8_t scl_bit, uint32_t hz) {
  uint8_t sda_port = 0u;
  uint8_t sda_bit = 0u;
  int bus = -1;
  zl_i2c1_t *r = zl_v003_i2c_bus_of(scl_port, scl_bit, &sda_port, &sda_bit, &bus);
  uint32_t pclk = zl_v003_pclk();
  uint32_t freq_mhz = zl_v003_udiv(pclk, 1000000u);
  uint32_t ccr;
  int fast;
  if (r == 0) {
    if (bus == ZL_V003_I2C_BUS_SWIO) {
      zl_panic("CH32V003 I2C1：PD1 = SWIO，01 档不提供");
    }
    zl_panic("CH32V003 I2C1：该引脚不是本包实现的总线脚（SCL=PC2 或 PC5）");
  }
  if (hz < 10000u || hz > 400000u) {
    zl_panic("CH32V003 I2C1：频率不可表示（10k..400kHz）");
  }
  ccr = zl_v003_i2c_ccr(pclk, hz);
  if (ccr == 0u || ccr > 0xFFFu) {
    zl_panic("CH32V003 I2C1：CCR 不可表示");
  }
  if (freq_mhz < 2u || freq_mhz > 0x3Fu) {
    zl_panic("CH32V003 I2C1：CTLR2.FREQ 越界（2..63MHz）");
  }
  fast = (hz > 100000u);
  /* 时钟门：I2C1 在 APB1（bit21）、GPIO + AFIO 在 APB2 */
  ZL_RCC->APB1PCENR |= ZL_RCC_APB1PCEN_I2C1;
  ZL_RCC->APB2PCENR |= ZL_RCC_APB2PCEN_AFIO | zl_gpio_clock_bit(scl_port) |
                       zl_gpio_clock_bit(sda_port);
  /* 重映射：`I2C1RM = 1`，`I2C1RM1` 只在 PC5/PC6 那一档置 1（00 = PC2/PC1，1X = PC5/PC6）*/
  zl_v003_afio_bits(ZL_V003_AFIO_I2C1RM | ZL_V003_AFIO_I2C1RM1,
                    ZL_V003_AFIO_I2C1RM |
                        ((bus == ZL_V003_I2C_BUS_REMAP) ? ZL_V003_AFIO_I2C1RM1 : 0u));
  /* 两脚都是**复用开漏**（RM §7.2.10 表 7-5：I2C_SCL/SDA = Open-drain multiplexed output）*/
  zl_v003_gpio_cfg(scl_port, scl_bit, ZL_V003_GPIO_CFG_AF_OD);
  zl_v003_gpio_cfg(sda_port, sda_bit, ZL_V003_GPIO_CFG_AF_OD);
  /* 软复位一次（PE=0/SWRST=1/SWRST=0）：把可能被上次异常拉死的总线状态清掉 */
  ZL_V003_WR(r->CTLR1, ZL_V003_I2C_CTLR1_SWRST);
  ZL_V003_WR(r->CTLR1, 0u);
  ZL_V003_WR(r->CTLR2, freq_mhz & 0x3Fu); /* FREQ[5:0] */
  ZL_V003_WR(r->CKCFGR, (fast ? ZL_V003_I2C_CKCFGR_FS : 0u) | (ccr & 0xFFFu)); /* DUTY = 0 */
  ZL_V003_WR(r->CTLR1, ZL_V003_I2C_CTLR1_PE | ZL_V003_I2C_CTLR1_ACK);
}

/* 起始：`repeated != 0` = 重复起始（总线还在我方手里，**不能等 BUSY 落**）。 */
static int zl_v003_i2c_start(zl_i2c1_t *r, int repeated) {
  if (!repeated && !zl_v003_wait_clear(&r->STAR2, ZL_V003_I2C_STAR2_BUSY)) {
    return ZL_I2C_ERR_TIMEOUT_BUSY;
  }
  ZL_V003_WR(r->CTLR1, ZL_V003_RD(r->CTLR1) | ZL_V003_I2C_CTLR1_START);
  if (!zl_v003_wait_set(&r->STAR1, ZL_V003_I2C_STAR1_SB)) {
    return ZL_I2C_ERR_TIMEOUT_START;
  }
  return zl_v003_i2c_bus_error(r);
}

/* 地址阶段：写地址字节 → 等 ADDR（ACK）或 AF（NACK）→ 读 STAR1+STAR2 清 ADDR。
 * `nread` 只在读方向有意义：**1 字节读**要在清 ADDR **之前**就清 ACK。 */
static int zl_v003_i2c_send_addr_n(zl_i2c1_t *r, uint8_t addr7, uint8_t rd, uint16_t nread) {
  uint32_t n = ZL_HW_TIMEOUT;
  ZL_V003_WR(r->DATAR, ((uint32_t)addr7 << 1) | (uint32_t)(rd & 1u));
  for (;;) {
    uint32_t sr1 = ZL_V003_RD(r->STAR1);
    int be;
    if ((sr1 & ZL_V003_I2C_STAR1_AF) != 0u) {
      ZL_V003_WR(r->STAR1, ~ZL_V003_I2C_STAR1_AF);
      return ZL_I2C_ERR_NACK_ADDR;
    }
    if ((sr1 & ZL_V003_I2C_STAR1_ADDR) != 0u) {
      if (rd != 0u && nread == 1u) {
        ZL_V003_WR(r->CTLR1, ZL_V003_RD(r->CTLR1) & ~ZL_V003_I2C_CTLR1_ACK);
      }
      break;
    }
    if ((be = zl_v003_i2c_bus_error(r)) != ZL_I2C_OK) {
      return be;
    }
    if (--n == 0u) {
      return ZL_I2C_ERR_TIMEOUT_ADDR;
    }
  }
  (void)ZL_V003_RD(r->STAR1); /* 清 ADDR：读 STAR1 … */
  (void)ZL_V003_RD(r->STAR2); /* … 再读 STAR2 */
  return ZL_I2C_OK;
}

static int zl_v003_i2c_send_addr(zl_i2c1_t *r, uint8_t addr7, uint8_t rd) {
  return zl_v003_i2c_send_addr_n(r, addr7, rd, (rd != 0u) ? 0u : 1u);
}

/* 写一个字节（最后一个等 BTF 再停）。 */
static int zl_v003_i2c_put(zl_i2c1_t *r, uint8_t byte, int last) {
  int be;
  if (!zl_v003_wait_set(&r->STAR1, ZL_V003_I2C_STAR1_TXE)) {
    return ZL_I2C_ERR_TIMEOUT_TXE;
  }
  ZL_V003_WR(r->DATAR, (uint32_t)byte);
  if (last) {
    uint32_t n = ZL_HW_TIMEOUT;
    while ((ZL_V003_RD(r->STAR1) & ZL_V003_I2C_STAR1_BTF) == 0u) {
      uint32_t sr1 = ZL_V003_RD(r->STAR1);
      if ((sr1 & ZL_V003_I2C_STAR1_AF) != 0u) {
        ZL_V003_WR(r->STAR1, ~ZL_V003_I2C_STAR1_AF);
        return ZL_I2C_ERR_NACK_DATA;
      }
      if (--n == 0u) {
        return ZL_I2C_ERR_TIMEOUT_BTF;
      }
    }
  }
  if ((ZL_V003_RD(r->STAR1) & ZL_V003_I2C_STAR1_AF) != 0u) {
    ZL_V003_WR(r->STAR1, ~ZL_V003_I2C_STAR1_AF);
    return ZL_I2C_ERR_NACK_DATA;
  }
  if ((be = zl_v003_i2c_bus_error(r)) != ZL_I2C_OK) {
    return be;
  }
  return ZL_I2C_OK;
}

/* 读 n 个字节：只有最后一个回 NACK。 */
static int zl_v003_i2c_get(zl_i2c1_t *r, uint8_t *buf, uint16_t n) {
  uint16_t i;
  if (n == 0u) {
    return ZL_I2C_OK;
  }
  if (n > 1u) {
    ZL_V003_WR(r->CTLR1, ZL_V003_RD(r->CTLR1) | ZL_V003_I2C_CTLR1_ACK);
  }
  for (i = 0; i < n; i++) {
    if (n > 1u && (uint16_t)(i + 1u) == n) {
      ZL_V003_WR(r->CTLR1, ZL_V003_RD(r->CTLR1) & ~ZL_V003_I2C_CTLR1_ACK);
    }
    if (!zl_v003_wait_set(&r->STAR1, ZL_V003_I2C_STAR1_RXNE)) {
      return ZL_I2C_ERR_TIMEOUT_RXNE;
    }
    buf[i] = (uint8_t)(ZL_V003_RD(r->DATAR) & 0xFFu);
  }
  return ZL_I2C_OK;
}

static int zl_v003_i2c_stop(zl_i2c1_t *r) {
  ZL_V003_WR(r->CTLR1, ZL_V003_RD(r->CTLR1) | ZL_V003_I2C_CTLR1_STOP);
  if (!zl_v003_wait_clear(&r->STAR2, ZL_V003_I2C_STAR2_BUSY)) {
    return ZL_I2C_ERR_TIMEOUT_STOP;
  }
  ZL_V003_WR(r->CTLR1, ZL_V003_RD(r->CTLR1) | ZL_V003_I2C_CTLR1_ACK); /* 恢复默认回 ACK */
  return ZL_I2C_OK;
}

/* 出错时尽力发 STOP（返回值以**首个**错误为准，不覆盖）。 */
static int zl_v003_i2c_abort(zl_i2c1_t *r, int rc) {
  if ((ZL_V003_RD(r->STAR2) & ZL_V003_I2C_STAR2_MSL) != 0u) {
    (void)zl_v003_i2c_stop(r);
  }
  return rc;
}

/* 每次调用都重新解析引脚（没有"记住上次的总线"这种静态状态）。返回 0 = 不是总线脚。 */
static zl_i2c1_t *zl_v003_i2c_ready(uint8_t scl_port, uint8_t scl_bit, int *rc) {
  uint8_t sda_port = 0u;
  uint8_t sda_bit = 0u;
  int bus = -1;
  zl_i2c1_t *r = zl_v003_i2c_bus_of(scl_port, scl_bit, &sda_port, &sda_bit, &bus);
  (void)sda_port;
  (void)sda_bit;
  if (r == 0) {
    *rc = ZL_I2C_ERR_NO_BUS;
    return 0;
  }
  if ((ZL_V003_RD(r->CTLR1) & ZL_V003_I2C_CTLR1_PE) == 0u) {
    *rc = ZL_I2C_ERR_NOT_INIT;
    return 0;
  }
  return r;
}

int zl_i2c_write_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *data,
                     uint16_t n) {
  int rc = ZL_I2C_OK;
  zl_i2c1_t *r = zl_v003_i2c_ready(scl_port, scl_bit, &rc);
  uint16_t i;
  if (r == 0) {
    return rc;
  }
  if (n != 0u && data == 0) {
    return ZL_I2C_ERR_NO_BUS; /* 调用方给了长度却没给缓冲：与"不是总线脚"同一类用法错 */
  }
  if ((rc = zl_v003_i2c_start(r, 0)) != ZL_I2C_OK) {
    return zl_v003_i2c_abort(r, rc);
  }
  if ((rc = zl_v003_i2c_send_addr(r, addr7, 0u)) != ZL_I2C_OK) {
    return zl_v003_i2c_abort(r, rc);
  }
  for (i = 0; i < n; i++) {
    if ((rc = zl_v003_i2c_put(r, data[i], (uint16_t)(i + 1u) == n)) != ZL_I2C_OK) {
      return zl_v003_i2c_abort(r, rc);
    }
  }
  return zl_v003_i2c_stop(r);
}

int zl_i2c_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, uint8_t *buf, uint16_t n) {
  int rc = ZL_I2C_OK;
  zl_i2c1_t *r = zl_v003_i2c_ready(scl_port, scl_bit, &rc);
  if (r == 0) {
    return rc;
  }
  if (n != 0u && buf == 0) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if ((rc = zl_v003_i2c_start(r, 0)) != ZL_I2C_OK) {
    return zl_v003_i2c_abort(r, rc);
  }
  if ((rc = zl_v003_i2c_send_addr_n(r, addr7, 1u, n)) != ZL_I2C_OK) {
    return zl_v003_i2c_abort(r, rc);
  }
  if ((rc = zl_v003_i2c_get(r, buf, n)) != ZL_I2C_OK) {
    return zl_v003_i2c_abort(r, rc);
  }
  return zl_v003_i2c_stop(r);
}

int zl_i2c_write_read_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7, const uint8_t *w,
                          uint16_t wn, uint8_t *r, uint16_t rn) {
  int rc = ZL_I2C_OK;
  zl_i2c1_t *bus = zl_v003_i2c_ready(scl_port, scl_bit, &rc);
  uint16_t i;
  if (bus == 0) {
    return rc;
  }
  if ((wn != 0u && w == 0) || (rn != 0u && r == 0)) {
    return ZL_I2C_ERR_NO_BUS;
  }
  if ((rc = zl_v003_i2c_start(bus, 0)) != ZL_I2C_OK) {
    return zl_v003_i2c_abort(bus, rc);
  }
  if ((rc = zl_v003_i2c_send_addr(bus, addr7, 0u)) != ZL_I2C_OK) {
    return zl_v003_i2c_abort(bus, rc);
  }
  for (i = 0; i < wn; i++) {
    if ((rc = zl_v003_i2c_put(bus, w[i], (uint16_t)(i + 1u) == wn)) != ZL_I2C_OK) {
      return zl_v003_i2c_abort(bus, rc);
    }
  }
  if (rn != 0u) {
    /* 重复起始：不发 STOP，直接再置 START（总线还在我方手里）。 */
    if ((rc = zl_v003_i2c_start(bus, 1)) != ZL_I2C_OK) {
      return zl_v003_i2c_abort(bus, rc);
    }
    if ((rc = zl_v003_i2c_send_addr_n(bus, addr7, 1u, rn)) != ZL_I2C_OK) {
      return zl_v003_i2c_abort(bus, rc);
    }
    if ((rc = zl_v003_i2c_get(bus, r, rn)) != ZL_I2C_OK) {
      return zl_v003_i2c_abort(bus, rc);
    }
  }
  return zl_v003_i2c_stop(bus);
}

int zl_i2c_probe_pin(uint8_t scl_port, uint8_t scl_bit, uint8_t addr7) {
  int rc = ZL_I2C_OK;
  zl_i2c1_t *r = zl_v003_i2c_ready(scl_port, scl_bit, &rc);
  if (r == 0) {
    return rc;
  }
  if ((rc = zl_v003_i2c_start(r, 0)) != ZL_I2C_OK) {
    return zl_v003_i2c_abort(r, rc);
  }
  rc = zl_v003_i2c_send_addr(r, addr7, 0u);
  if (rc == ZL_I2C_ERR_NACK_ADDR) {
    (void)zl_v003_i2c_abort(r, rc);
    return 0; /* 无应答：probe 的**正常**答案（0），不是错误 */
  }
  if (rc != ZL_I2C_OK) {
    return zl_v003_i2c_abort(r, rc);
  }
  return (zl_v003_i2c_stop(r) == ZL_I2C_OK) ? 1 : ZL_I2C_ERR_TIMEOUT_STOP;
}

/* ══ SPI1（主机、8 位、全双工）═════════════════════════════════════════════════
 *
 * 位号全来自 SVD 的 SPI1 段（与厂商头 `ch32v00x.h` 的 `SPI_CTLR1_*`/`SPI_STATR_*` 同值）：
 *   CTLR1：CPHA[0] CPOL[1] MSTR[2] BR[5:3] SPE[6] LSBFIRST[7] SSI[8] SSM[9]
 *   STATR：RXNE[0] TXE[1] MODF[5] OVR[6] BSY[7]
 * 初始化顺序照 RM §14.2.2 的主模式步骤：**SPE=0 时**才写 BR/CPOL/CPHA/LSBFIRST，
 * 软件 NSS（SSM=1、SSI=1）→ 最后 MSTR+SPE。 */
#define ZL_V003_SPI_CTLR1_CPHA (1u << 0)
#define ZL_V003_SPI_CTLR1_CPOL (1u << 1)
#define ZL_V003_SPI_CTLR1_MSTR (1u << 2)
#define ZL_V003_SPI_CTLR1_SPE (1u << 6)
#define ZL_V003_SPI_CTLR1_LSBFIRST (1u << 7)
#define ZL_V003_SPI_CTLR1_SSI (1u << 8)
#define ZL_V003_SPI_CTLR1_SSM (1u << 9)
#define ZL_V003_SPI_STATR_RXNE (1u << 0)
#define ZL_V003_SPI_STATR_TXE (1u << 1)
#define ZL_V003_SPI_STATR_MODF (1u << 5)
#define ZL_V003_SPI_STATR_OVR (1u << 6)
#define ZL_V003_SPI_STATR_BSY (1u << 7)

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

static zl_spi1_t *zl_v003_spi_of(uint8_t port, uint8_t bit) {
  uint8_t mosi_port = 0u;
  uint8_t mosi_bit = 0u;
  uint8_t miso_port = 0u;
  uint8_t miso_bit = 0u;
  if (!zl_v003_spi_pins(port, bit, &mosi_port, &mosi_bit, &miso_port, &miso_bit)) {
    return 0;
  }
  return ZL_SPI1;
}

void zl_spi_init_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t mode, uint8_t lsb_first) {
  zl_spi1_t *s = zl_v003_spi_of(port, bit);
  uint32_t br;
  uint32_t ctlr1;
  if (s == 0) {
    zl_panic("CH32V003 SPI1：该引脚不是本包实现的 SCK（只有 PC5）");
  }
  if (mode > 3u) {
    zl_panic("CH32V003 SPI1：模式必须是 0..3");
  }
  br = zl_v003_spi_br(zl_v003_pclk(), hz);
  if (br > 7u) {
    zl_panic("CH32V003 SPI1：频率不可表示（最慢 FHCLK/256）");
  }
  ZL_RCC->APB2PCENR |= ZL_RCC_APB2PCEN_SPI1 | ZL_RCC_APB2PCEN_AFIO | zl_gpio_clock_bit(ZL_PORT_C);
  /* 三个脚：SCK/MOSI = 复用推挽，MISO = 浮空输入（RM §7.2.10 表 7-4）*/
  zl_v003_gpio_cfg(ZL_PORT_C, 5u, ZL_V003_GPIO_CFG_AF_PP);
  zl_v003_gpio_cfg(ZL_PORT_C, 6u, ZL_V003_GPIO_CFG_AF_PP);
  zl_v003_gpio_cfg(ZL_PORT_C, 7u, ZL_V003_GPIO_CFG_IN_FLOAT);
  /* NSS 走软件（SSM=1 + SSI=1）⇒ **不写 SPI1RM**：那一档只影响 NSS 落在 PC1 还是 PC0，
   * 而片选是调用方的普通 GPIO（cgen 的 `cs` 句柄）。这里不改 AFIO 的任何位。 */
  ctlr1 = ZL_V003_SPI_CTLR1_MSTR | ZL_V003_SPI_CTLR1_SSM | ZL_V003_SPI_CTLR1_SSI |
          (br << 3u) | ZL_V003_SPI_CTLR1_SPE;
  if ((mode & 2u) != 0u) {
    ctlr1 |= ZL_V003_SPI_CTLR1_CPOL;
  }
  if ((mode & 1u) != 0u) {
    ctlr1 |= ZL_V003_SPI_CTLR1_CPHA;
  }
  if (lsb_first != 0u) {
    ctlr1 |= ZL_V003_SPI_CTLR1_LSBFIRST;
  }
  ZL_V003_WR(s->CTLR1, 0u); /* SPE=0 时才能改 BR/CPOL/CPHA/LSBFIRST */
  ZL_V003_WR(s->CTLR2, 0u);
  ZL_V003_WR(s->CTLR1, ctlr1);
}

int zl_spi_transfer_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint8_t *rx, uint16_t n) {
  zl_spi1_t *s = zl_v003_spi_of(port, bit);
  uint16_t i;
  if (s == 0) {
    return ZL_SPI_ERR_NO_BUS;
  }
  if ((ZL_V003_RD(s->CTLR1) & ZL_V003_SPI_CTLR1_SPE) == 0u) {
    return ZL_SPI_ERR_NOT_INIT;
  }
  if (!zl_v003_wait_set(&s->STATR, ZL_V003_SPI_STATR_TXE)) {
    return ZL_SPI_ERR_TIMEOUT_TXE;
  }
  for (i = 0; i < n; i++) {
    /* `tx == NULL` ⇒ 发 0xFF（「只读时钟」：很多器件只要时钟就吐数据）*/
    ZL_V003_WR(s->DATAR, (tx != 0) ? (uint32_t)tx[i] : 0xFFu);
    if (!zl_v003_wait_set(&s->STATR, ZL_V003_SPI_STATR_RXNE)) {
      return ZL_SPI_ERR_TIMEOUT_RXNE;
    }
    if (rx != 0) {
      rx[i] = (uint8_t)(ZL_V003_RD(s->DATAR) & 0xFFu);
    } else {
      (void)ZL_V003_RD(s->DATAR);
    }
    if ((ZL_V003_RD(s->STATR) & ZL_V003_SPI_STATR_OVR) != 0u) {
      return ZL_SPI_ERR_OVR;
    }
    if (!zl_v003_wait_set(&s->STATR, ZL_V003_SPI_STATR_TXE)) {
      return ZL_SPI_ERR_TIMEOUT_TXE;
    }
  }
  if (!zl_v003_wait_clear(&s->STATR, ZL_V003_SPI_STATR_BSY)) {
    return ZL_SPI_ERR_TIMEOUT_BSY;
  }
  if ((ZL_V003_RD(s->STATR) & ZL_V003_SPI_STATR_MODF) != 0u) {
    return ZL_SPI_ERR_MODF;
  }
  return ZL_SPI_OK;
}

int zl_spi_write_pin(uint8_t port, uint8_t bit, const uint8_t *tx, uint16_t n) {
  return zl_spi_transfer_pin(port, bit, tx, 0, n);
}

/* ══ ADC1（规则通道、单次转换、10 位右对齐）════════════════════════════════════
 *
 * 校准时序（RM §9.2.2(4)）：ADON=1 → 至少 2 个 ADCCLK → RSTCAL=1 等自清 → CAL=1 等自清。
 * **ADCPRE 用 /8**：RM §9.2.2(2) 说 ADCCLK 由 `RCC_CFGR0` 的 `ADCPRE` 分频，
 * 图上标的上限是 4MHz 或 6MHz；24MHz/8 = 3MHz。
 *
 * **SVD 与手册不一致（如实登记）**：SVD 的 `RCC.CFGR0.ADCPRE` 是 `[14+2]`（2 位，
 * 只有 /2 /4 /6 /8），而 RM V1.6 §3.4 的位域是 **`{13:11,15:14}` 5 位**（多了 /12…/128）。
 * 本包只用两支都同义的 `11` 档（= /8），所以两种解释下结果相同；扩展档**未实现**。 */
#define ZL_V003_ADC_CTLR2_ADON (1u << 0)
#define ZL_V003_ADC_CTLR2_CAL (1u << 2)
#define ZL_V003_ADC_CTLR2_RSTCAL (1u << 3)
#define ZL_V003_ADC_CTLR2_SWSTART (1u << 22)
#define ZL_V003_ADC_STATR_EOC (1u << 1)
#define ZL_V003_ADC_CTLR2_CONT (1u << 1) /* CTLR2.CONT（svd:6992-6995「Continuous conversion」）*/
#define ZL_V003_ADC_SMP_55C5 5u /* 55.5 个 ADCCLK（RM 的 SMPx 编码 101）*/

static void zl_v003_adc_wait_selfclear(zl_adc1_t *a, uint32_t mask, const char *what) {
  uint32_t n = ZL_HW_TIMEOUT;
  while ((ZL_V003_RD(a->CTLR2) & mask) != 0u) {
    if (--n == 0u) {
      zl_panic(what);
    }
  }
}

void zl_adc_init_pin(uint8_t port, uint8_t bit) {
  int ch = zl_v003_adc_channel(port, bit);
  zl_adc1_t *a = ZL_ADC1;
  uint32_t adc_clk;
  if (ch == -2) {
    zl_panic("CH32V003 ADC1：PA1/PA2 是 HSE 晶振脚");
  }
  if (ch < 0) {
    zl_panic("CH32V003 ADC1：该引脚没有 ADC 通道");
  }
  zl_v003_gpio_cfg(port, bit, ZL_V003_GPIO_CFG_ANALOG);
  ZL_RCC->APB2PCENR |= ZL_RCC_APB2PCEN_ADC1;
  /* ADCPRE = 11 → AHBCLK/8（SVD 的 2 位解释与 RM 的 5 位解释在这支上同义）*/
  ZL_RCC->CFGR0 = (ZL_RCC->CFGR0 & ~(0x1Fu << 11)) | (0x3u << 14);
  adc_clk = zl_v003_udiv(zl_v003_pclk(), 8u);
  if (adc_clk > 6000000u) {
    zl_panic("CH32V003 ADC1：ADCCLK 超过上限（4/6MHz）");
  }
  /* 单通道：规则序列长度 L = 0（1 个转换），SQ1 = 通道 */
  a->RSQR1 = 0u;
  a->RSQR3 = (uint32_t)ch;
  /* 采样时间写这个通道的 SMPx（通道 0..9 都在 SAMPTR2，3 位/通道）*/
  {
    uint32_t sh = (uint32_t)ch * 3u;
    a->SAMPTR2_CHARGE2 =
        (a->SAMPTR2_CHARGE2 & ~(0x7u << sh)) | ((uint32_t)ZL_V003_ADC_SMP_55C5 << sh);
  }
  /* 上电 + 校准 */
  ZL_V003_WR(a->CTLR2, ZL_V003_RD(a->CTLR2) | ZL_V003_ADC_CTLR2_ADON);
  zl_delay_us(1u); /* tSTAB（手册：Power-up time 1µs 量级）+ 至少 2 个 ADCCLK */
  ZL_V003_WR(a->CTLR2, ZL_V003_RD(a->CTLR2) | ZL_V003_ADC_CTLR2_RSTCAL);
  zl_v003_adc_wait_selfclear(a, ZL_V003_ADC_CTLR2_RSTCAL, "CH32V003 ADC1：复位校准超时（RSTCAL 不落）");
  ZL_V003_WR(a->CTLR2, ZL_V003_RD(a->CTLR2) | ZL_V003_ADC_CTLR2_CAL);
  zl_v003_adc_wait_selfclear(a, ZL_V003_ADC_CTLR2_CAL, "CH32V003 ADC1：校准超时（CAL 不落）");
}

uint16_t zl_adc_read_pin(uint8_t port, uint8_t bit) {
  int ch = zl_v003_adc_channel(port, bit);
  zl_adc1_t *a = ZL_ADC1;
  uint32_t n = ZL_HW_TIMEOUT;
  if (ch == -2) {
    zl_panic("CH32V003 ADC1：PA1/PA2 是 HSE 晶振脚");
  }
  if (ch < 0) {
    zl_panic("CH32V003 ADC1：该引脚没有 ADC 通道");
  }
  if ((ZL_V003_RD(a->CTLR2) & ZL_V003_ADC_CTLR2_ADON) == 0u) {
    zl_panic("CH32V003 ADC1：没有先 zl_adc_init_pin");
  }
  a->RSQR1 = 0u;
  a->RSQR3 = (uint32_t)ch;
  ZL_V003_WR(a->CTLR2, ZL_V003_RD(a->CTLR2) | ZL_V003_ADC_CTLR2_SWSTART); /* 软件启动 */
  while ((ZL_V003_RD(a->STATR) & ZL_V003_ADC_STATR_EOC) == 0u) {
    if (--n == 0u) {
      zl_panic("CH32V003 ADC1：等 EOC 超时");
    }
  }
  {
    uint16_t v = (uint16_t)(ZL_V003_RD(a->RDATAR) & 0x3FFu); /* 10 位右对齐 */
    ZL_V003_WR(a->STATR, ~ZL_V003_ADC_STATR_EOC);            /* EOC 是 RW0：写 0 清除 */
    return v;
  }
}

/* ── ADC 扩展接口（2026-11-02）：可配分辨率 + 连续转换（**无软件状态**）──────
 *
 * `.bss` 必须为 0（本包只有 2KB SRAM，`hal_ch32v003` 测试把这条钉死）⇒ 不存静态变量：
 * 连续模式从 `CTLR2.CONT` 读回，分辨率由调用方每次把 `resolution_bits` 传给
 * `zl_adc_read_pin_ex()`（N<10 ⇒ 右移取高位）。老接口仍是「10 位满分辨率 + 单次」，行为不变。
 *
 * 出处：`vendor/ch32v003.svd:6992-6995` 的 `ADC1.CTLR2.CONT`（bit1「Continuous conversion」）、
 * `SWSTART`（svd:6926）、`RDATAR`（svd:7519-7532）、`STATR.EOC`（svd:…见文件前文 ADC 位定义）。
 * **真板未验证 ✗**。 */
void zl_adc_init_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits, uint8_t continuous) {
  int ch = zl_v003_adc_channel(port, bit);
  zl_adc1_t *a = ZL_ADC1;
  if (ch == -2) {
    zl_panic("CH32V003 ADC1：PA1/PA2 是 HSE 晶振脚");
  }
  if (ch < 0) {
    zl_panic("CH32V003 ADC1：该引脚没有 ADC 通道");
  }
  if (resolution_bits != 0u && resolution_bits > 10u) {
    zl_panic("CH32V003 ADC1：分辨率超过硬件位数（固定 10 位）—— cgen 应先按 [adc] 事实拦住");
  }
  zl_adc_init_pin(port, bit); /* 上电/校准/采样时间（与老路径同一份实现）*/
  a->RSQR1 = 0u;
  a->RSQR3 = (uint32_t)ch;
  if (continuous != 0u) {
    ZL_V003_WR(a->CTLR2, ZL_V003_RD(a->CTLR2) | ZL_V003_ADC_CTLR2_CONT);    /* 连续转换 */
    ZL_V003_WR(a->CTLR2, ZL_V003_RD(a->CTLR2) | ZL_V003_ADC_CTLR2_SWSTART); /* 启动第一轮 */
  } else {
    ZL_V003_WR(a->CTLR2, ZL_V003_RD(a->CTLR2) & ~ZL_V003_ADC_CTLR2_CONT); /* 单次：关掉 CONT */
  }
}

uint16_t zl_adc_read_pin_ex(uint8_t port, uint8_t bit, uint8_t resolution_bits) {
  int ch = zl_v003_adc_channel(port, bit);
  zl_adc1_t *a = ZL_ADC1;
  uint32_t n = ZL_HW_TIMEOUT;
  uint16_t v;
  if (ch == -2) {
    zl_panic("CH32V003 ADC1：PA1/PA2 是 HSE 晶振脚");
  }
  if (ch < 0) {
    zl_panic("CH32V003 ADC1：该引脚没有 ADC 通道");
  }
  if (resolution_bits != 0u && resolution_bits > 10u) {
    zl_panic("CH32V003 ADC1：分辨率超过硬件位数（固定 10 位）—— cgen 应先按 [adc] 事实拦住");
  }
  if ((ZL_V003_RD(a->CTLR2) & ZL_V003_ADC_CTLR2_ADON) == 0u) {
    zl_panic("CH32V003 ADC1：没有先 zl_adc_init_pin");
  }
  if ((ZL_V003_RD(a->CTLR2) & ZL_V003_ADC_CTLR2_CONT) == 0u) {
    /* 单次：每次读重新配序列 + 软件启动（与老 read 同一路径）*/
    a->RSQR1 = 0u;
    a->RSQR3 = (uint32_t)ch;
    ZL_V003_WR(a->CTLR2, ZL_V003_RD(a->CTLR2) | ZL_V003_ADC_CTLR2_SWSTART);
  }
  while ((ZL_V003_RD(a->STATR) & ZL_V003_ADC_STATR_EOC) == 0u) {
    if (--n == 0u) {
      zl_panic("CH32V003 ADC1：等 EOC 超时");
    }
  }
  v = (uint16_t)(ZL_V003_RD(a->RDATAR) & 0x3FFu); /* 10 位右对齐 */
  ZL_V003_WR(a->STATR, ~ZL_V003_ADC_STATR_EOC);
  if (resolution_bits != 0u && resolution_bits < 10u) {
    v = (uint16_t)(v >> (10u - (uint32_t)resolution_bits));
  }
  return v;
}


/* ══ PWM（TIM1 高级 / TIM2 通用；默认映射，见 drivers.h 的通道表）══════════════
 *
 * 配置序列（RM 第 10/11 章 + 厂商 `TIM_TimeBaseInit`/`TIM_OC1Init`/`TIM_CtrlPWMOutputs`）：
 *   ① `CTLR1 = 0`（停计数器，才能在改 PSC/ATRLR）；
 *   ② PSC、ATRLR；
 *   ③ `CHCTLRx` 的 `OCxM = 110`（PWM 模式 1）+ `OCxPE = 1`（预装载）；
 *   ④ `CCER` 的 `CCxE = 1`；
 *   ⑤ `SWEVGR = UG`（把 PSC/ATRLR 立刻装载）；
 *   ⑥ `CTLR1 = ARPE | CEN` 开跑；TIM1 还要 `BDTR.MOE = 1`（否则输出被刹车单元挡住）。
 * 每个通道的 `CHxCVR` 就是占空比。 */
typedef struct {
  volatile uint32_t *CTLR1;
  volatile uint32_t *CHCTLR1;
  volatile uint32_t *CHCTLR2;
  volatile uint32_t *CCER;
  volatile uint32_t *PSC;
  volatile uint32_t *ATRLR;
  volatile uint32_t *SWEVGR;
  volatile uint32_t *BDTR; /* TIM2 没有刹车单元 ⇒ 0 */
  volatile uint32_t *CVR[4];
} zl_v003_tim_t;

#define ZL_V003_TIM_CTLR1_CEN (1u << 0)
#define ZL_V003_TIM_CTLR1_ARPE (1u << 7)
#define ZL_V003_TIM_SWEVGR_UG (1u << 0)
#define ZL_V003_TIM_BDTR_MOE (1u << 15)
#define ZL_V003_TIM_OCM_PWM1 6u      /* CHCTLR 的 OCxM = 110 */
#define ZL_V003_TIM_OCPE (1u << 3)   /* OCxPE：相对通道字段的基址（每通道 +8 位）*/
#define ZL_V003_TIM_CCxE_SHIFT(ch) (((uint32_t)(ch) - 1u) * 4u)
/* CCER 每通道 4 位一组：CCxE = 组内 bit0、CCxP = 组内 bit1（TIM1/TIM2 同布局）。
 * 出处：vendor/ch32v003.svd 的 TIM1.CCER（svd:4395，resetValue 0x0000 svd:4403）——
 * CC4P bitOffset 13（svd:4406）、CC3P 9（svd:4434）、CC2P 5（svd:4462）、CC1P 1（svd:4490）；
 * TIM2.CCER（svd:5401，resetValue 0x0000 svd:5409）—— CC4P 13（svd:5412）、CC3P 9
 * （svd:5426）、CC2P 5（svd:5440）、CC1P 1（svd:5454），字段都叫「Polarity」。 */
#define ZL_V003_TIM_CCxP_SHIFT(ch) (ZL_V003_TIM_CCxE_SHIFT(ch) + 1u)

static void zl_v003_tim_of(uint8_t tim, zl_v003_tim_t *t) {
  if (tim == 1u) {
    t->CTLR1 = &ZL_TIM1->CTLR1;
    t->CHCTLR1 = &ZL_TIM1->CHCTLR1_Output;
    t->CHCTLR2 = &ZL_TIM1->CHCTLR2_Output;
    t->CCER = &ZL_TIM1->CCER;
    t->PSC = &ZL_TIM1->PSC;
    t->ATRLR = &ZL_TIM1->ATRLR;
    t->SWEVGR = &ZL_TIM1->SWEVGR;
    t->BDTR = &ZL_TIM1->BDTR;
    t->CVR[0] = &ZL_TIM1->CH1CVR;
    t->CVR[1] = &ZL_TIM1->CH2CVR;
    t->CVR[2] = &ZL_TIM1->CH3CVR;
    t->CVR[3] = &ZL_TIM1->CH4CVR;
  } else {
    t->CTLR1 = &ZL_TIM2->CTLR1;
    t->CHCTLR1 = &ZL_TIM2->CHCTLR1_Output;
    t->CHCTLR2 = &ZL_TIM2->CHCTLR2_Output;
    t->CCER = &ZL_TIM2->CCER;
    t->PSC = &ZL_TIM2->PSC;
    t->ATRLR = &ZL_TIM2->ATRLR;
    t->SWEVGR = &ZL_TIM2->SWEVGR;
    t->BDTR = 0;
    t->CVR[0] = &ZL_TIM2->CH1CVR;
    t->CVR[1] = &ZL_TIM2->CH2CVR;
    t->CVR[2] = &ZL_TIM2->CH3CVR;
    t->CVR[3] = &ZL_TIM2->CH4CVR;
  }
}

static uint32_t zl_v003_tim_clock_bit(uint8_t tim) {
  return (tim == 1u) ? ZL_RCC_APB2PCEN_TIM1 : ZL_RCC_APB1PCEN_TIM2;
}

/* 把通道配成 PWM 模式 1 + 预装载 + 输出使能。 */
static void zl_v003_tim_channel_enable(zl_v003_tim_t *t, uint8_t ch) {
  volatile uint32_t *ccmr = (ch <= 2u) ? t->CHCTLR1 : t->CHCTLR2;
  /* CH1/CH3 在低 16 位（OCxM 在 bit4..6、OCxPE 在 bit3），CH2/CH4 在高 16 位（+8）*/
  uint32_t sh = (((uint32_t)ch - 1u) & 1u) * 8u;
  *ccmr = (*ccmr & ~(0x7u << (sh + 4u))) | ((uint32_t)ZL_V003_TIM_OCM_PWM1 << (sh + 4u));
  *ccmr = *ccmr | (ZL_V003_TIM_OCPE << sh);
  *t->CCER = *t->CCER | (1u << ZL_V003_TIM_CCxE_SHIFT(ch));
}

void zl_pwm_init_pin(uint8_t port, uint8_t bit, uint32_t hz) {
  uint8_t tim = 0u;
  uint8_t ch = 0u;
  zl_v003_tim_t t;
  uint32_t psc = 0u;
  uint32_t arr = 0u;
  if (!zl_v003_pwm_channel(port, bit, &tim, &ch)) {
    zl_panic("CH32V003 PWM：该引脚没有本包实现的定时器通道");
  }
  if (!zl_v003_pwm_psc_arr(zl_v003_pclk(), hz, &psc, &arr)) {
    zl_panic("CH32V003 PWM：频率不可表示（16Hz..1MHz）");
  }
  zl_v003_tim_of(tim, &t);
  zl_v003_gpio_cfg(port, bit, ZL_V003_GPIO_CFG_AF_PP);
  ZL_RCC->APB2PCENR |= zl_gpio_clock_bit(port);
  if (tim == 1u) {
    ZL_RCC->APB2PCENR |= zl_v003_tim_clock_bit(tim);
  } else {
    ZL_RCC->APB1PCENR |= zl_v003_tim_clock_bit(tim);
  }
  *t.CTLR1 = 0u; /* 先停：改 PSC/ATRLR 前把计数器关掉 */
  *t.PSC = psc;
  *t.ATRLR = arr;
  zl_v003_tim_channel_enable(&t, ch);
  *t.SWEVGR = ZL_V003_TIM_SWEVGR_UG; /* 装载 PSC/ATRLR */
  *t.CTLR1 = ZL_V003_TIM_CTLR1_ARPE | ZL_V003_TIM_CTLR1_CEN;
  if (tim == 1u) {
    *t.BDTR = *t.BDTR | ZL_V003_TIM_BDTR_MOE; /* 高级定时器的输出总开关 */
  }
}

void zl_pwm_write_pin(uint8_t port, uint8_t bit, uint32_t hz, uint8_t percent) {
  uint8_t tim = 0u;
  uint8_t ch = 0u;
  zl_v003_tim_t t;
  uint32_t psc = 0u;
  uint32_t arr = 0u;
  if (!zl_v003_pwm_channel(port, bit, &tim, &ch)) {
    zl_panic("CH32V003 PWM：该引脚没有本包实现的定时器通道");
  }
  if (percent > 100u) {
    zl_panic("CH32V003 PWM：占空比超出 0..100");
  }
  if (!zl_v003_pwm_psc_arr(zl_v003_pclk(), hz, &psc, &arr)) {
    zl_panic("CH32V003 PWM：频率不可表示（16Hz..1MHz）");
  }
  zl_v003_tim_of(tim, &t);
  /* 频率变了就同步 PSC/ATRLR：只写 CHxCVR 会让"换频率"变成只改占空比基准 */
  if (*t.ATRLR != arr || *t.PSC != psc) {
    *t.CTLR1 = *t.CTLR1 & ~ZL_V003_TIM_CTLR1_CEN;
    *t.PSC = psc;
    *t.ATRLR = arr;
    *t.SWEVGR = ZL_V003_TIM_SWEVGR_UG;
    *t.CTLR1 = *t.CTLR1 | ZL_V003_TIM_CTLR1_CEN;
  }
  *t.CVR[ch - 1u] = zl_v003_pwm_ccr(arr, percent);
}

void zl_pwm_off_pin(uint8_t port, uint8_t bit) {
  uint8_t tim = 0u;
  uint8_t ch = 0u;
  zl_v003_tim_t t;
  if (!zl_v003_pwm_channel(port, bit, &tim, &ch)) {
    zl_panic("CH32V003 PWM：该引脚没有本包实现的定时器通道");
  }
  zl_v003_tim_of(tim, &t);
  *t.CCER = *t.CCER & ~(1u << ZL_V003_TIM_CCxE_SHIFT(ch)); /* 关 CCxE */
}

/* ── PWM 扩展接口（2026-11-03）：输出极性 invert（task-53）────────────────────
 *
 * 老接口 `zl_pwm_init_pin()` 逐字保留（默认 = 硬件复位极性/非反相，生成 C 与产物不变）。
 * 极性位 = `TIMx_CCER` 的 `CCxP`（每通道 4 位一组的 bit1，即 `CCxE` 的相邻高位）。
 * SVD 出处：本包 `vendor/ch32v003.svd` 的 TIM1.CCER（svd:4395；CC1P/CC2P/CC3P/CC4P =
 * bitOffset 1/5/9/13，见 svd:4406/4434/4462/4490，resetValue 0x0000 svd:4403）与
 * TIM2.CCER（svd:5401；svd:5412/5426/5440/5454，resetValue 0x0000 svd:5409）。
 * **出处等级（如实登记）**：SVD 只给"这是极性子段"与位号，**没有 0/1 枚举值**；
 * 本包按"CCER 复位值 0x0000 = 现有非反相默认行为"实现 **invert != 0 ⇒ 置 1**
 *（低电平有效），属"字段名 + 复位值"级推断（RM V1.6 §10.4 只登记到 CCER 章节/页，
 * 没有逐位 0/1 语义页号）⇒ **真板未验证 ✗**。占空比语义不变（percent 仍是高电平占比）。 */
void zl_pwm_init_pin_ex(uint8_t port, uint8_t bit, uint32_t hz, uint8_t invert) {
  uint8_t tim = 0u;
  uint8_t ch = 0u;
  zl_v003_tim_t t;
  zl_pwm_init_pin(port, bit, hz); /* 老路径：校验/GPIO 复用/时钟/PSC/ATRLR/OCxM/CCxE/开跑 */
  if (!zl_v003_pwm_channel(port, bit, &tim, &ch)) {
    zl_panic("CH32V003 PWM：该引脚没有本包实现的定时器通道");
  }
  zl_v003_tim_of(tim, &t);
  if (invert != 0u) {
    *t.CCER = *t.CCER | (1u << ZL_V003_TIM_CCxP_SHIFT(ch)); /* 反相：低电平有效 */
  } else {
    *t.CCER = *t.CCER & ~(1u << ZL_V003_TIM_CCxP_SHIFT(ch)); /* 非反相：高电平有效 */
  }
}

/* ══ µs 时基：STK 计数 + 运行时的毫秒节拍 ══════════════════════════════════════
 *
 * 见 `drivers.h` 里那段长注释（32 位/回绕/单调性/为什么没有静态状态）。
 * 这里只补两件事：
 *   · `counts_per_us = HCLK/10^6` 是**编译期常量**（板级 `[clock]`）；不是整数倍
 *     （例如 25MHz）就没有整数 µs 分辨率 ⇒ 点名停机，不四舍五入。
 *   · `zl_delay_us` 用**无符号差**判到点，并在计数不前进时点名停机（绝不提前返回）。 */
#ifdef ZL_CLOCK_SYSCLK_HZ
#define ZL_V003_COUNTS_PER_US (ZL_CLOCK_SYSCLK_HZ / 1000000u)
#else
#define ZL_V003_COUNTS_PER_US 0u
#endif

uint32_t zl_chip_us_now(void) {
  uint32_t ms1 = 0u;
  uint32_t ms2 = 0u;
  uint32_t cnt = 0u;
  uint32_t flag = 0u;
  uint32_t cmp;
  if (ZL_V003_COUNTS_PER_US == 0u) {
    zl_panic("CH32V003 微秒时基：HCLK 缺失或不是 1MHz 整数倍");
  }
  cmp = ZL_V003_RD(ZL_PFIC->STK_CMPLR);
  if ((ZL_V003_RD(ZL_PFIC->STK_CTLR) & ZL_STK_CTLR_STE) == 0u || cmp == 0u) {
    zl_panic("CH32V003 微秒时基：系统时基（STK）没有启动");
  }
  /* 读 ms → CNT → CNTIF → ms：两次 ms 不同就重读（有节拍中断插进来时重来）。 */
  do {
    ms1 = zl_tick_ms;
    cnt = ZL_V003_RD(ZL_PFIC->STK_CNTL);
    flag = ZL_V003_RD(ZL_PFIC->STK_SR) & ZL_STK_SR_CNTIF;
    ms2 = zl_tick_ms;
  } while (ms1 != ms2);
  if (cnt > cmp) {
    zl_panic("CH32V003 微秒时基：STK 计数越过比较值");
  }
  if (flag != 0u) {
    /* 本毫秒边界已经发生、时基中断还没把它加上去 ⇒ 报边界值。
     * 中断跑完后读到的也正是这个值 ⇒ **单调不减**（见 drivers.h 的证明）。 */
    return zl_v003_us_from_counts(ms1 + 1u, 0u, ZL_V003_COUNTS_PER_US);
  }
  return zl_v003_us_from_counts(ms1, cnt, ZL_V003_COUNTS_PER_US);
}

void zl_delay_us(uint32_t us) {
  uint32_t start;
  uint32_t last;
  uint32_t guard = 0u;
  if (us == 0u) {
    return;
  }
  start = zl_chip_us_now();
  last = start;
  for (;;) {
    uint32_t now = zl_chip_us_now();
    if ((uint32_t)(now - start) >= us) { /* 无符号差：2^32 µs 处回绕安全 */
      return;
    }
    if (now != last) {
      last = now;
      guard = 0u;
    } else if (++guard > ZL_HW_TIMEOUT) {
      /* 计数不前进（时基停了/被关中断卡住）：**点名停机**，不提前返回一个假延时 */
      zl_panic("CH32V003 zl_delay_us：微秒时基不前进");
    }
  }
}
