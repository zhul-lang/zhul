/* startup_riscv.c —— RISC-V 真机档的启动与 trap 入口。
 *
 * 与 Arm 那份（startup_stm32f103.c）的差别不是风格，是架构：
 *   - **没有内存里的向量表**：trap 入口地址写在 `mtvec` CSR 里，不是 Flash 起始的一张表；
 *   - **没有"首字即栈顶"的约定**：栈由 Reset_Handler 自己设（`_estack`）；
 *   - **中断控制器各芯片不同**（ESP32-C3 是中断矩阵 + SYSTIMER，CH32V003 是 WCH 的 PFIC +
 *     映射在外设空间的 SysTick）：按 spec/packages.md §4.3，分发交给芯片包的
 *     `zl_chip_trap_handler()` —— 它**缺失时链接期点名缺哪个符号**，不静默退化成空实现。
 *
 * 链接脚本由 `zl` 按芯片内存事实 + 架构生成（见 zl-rt 的 `linker_script_for`）：
 * RISC-V 那份**不生成** `.isr_vector`（没有那张表），只把 `.text.init` 放在 Flash 起始。
 */
#include <stdint.h>

/* 有芯片包时把它的 `drivers.h` 引进来 —— 与 `zl_rt_bare.c` 同一手法，
 * 目的是拿到芯片包的**接管声明**（`ZL_CHIP_OWNS_MTVEC`：走厂商的内存向量表路径）。
 * 少了这一步，下面那个 `#ifdef` 永远为假：启动文件装的是通用 trap 入口，
 * 而芯片包提供的向量表**没有任何引用**、被 `--gc-sections` 丢掉（实测：ELF 里
 * 连 `.zl_vector` 段都不存在，`mtvec|3` 会指向一片空）。 */
#if defined(__has_include)
#if __has_include("drivers.h")
#include "drivers.h"
#endif
#endif

extern uint32_t _sidata, _sdata, _edata, _sbss, _ebss, _estack;
extern int zl_main(void);

/* 芯片包提供（spec/packages.md §4.3 的 RISC-V 条目）：处理一次 trap/中断。
 *
 * 这里**只声明、不定义**：芯片包没实现时链接期报 `undefined symbol: zl_chip_trap_handler`
 * —— 这正是"挂钩缺失必须点名报错"要的形状（比一个什么都不做的弱符号好查得多）。 */
void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc);

/* 通用 trap 入口（定义在下面；`zl_start_c` 要取它的地址装进 `mtvec`）。 */
void zl_trap_entry(void);

/* **厂商机制**（`ZL_CHIP_OWNS_MTVEC`）：芯片包提供一张内存向量表、`mtvec` 指向它。
 * 目前只有 WCH 的 CH32V003（青稞 V2A）走这条 —— 见下面 `zl_start_c` 的说明。 */
#ifdef ZL_CHIP_OWNS_MTVEC
extern const uint32_t zl_chip_vector_table[];
#endif

/* ── 冷启动的**重定基**（芯片包声明 `ZL_CHIP_BOOT_ALIAS`）──
 *
 * 事实（GD32VF103 / Nuclei Bumblebee 核）：**直接从 Flash 冷启动时，复位后的 PC 是
 * `0x00000000`**；而 `0x0000 0000 - 0x001F FFFF` / `0x0002 0000 - 0x000F FFFF` /
 * `0x0010 0000 - 0x002F FFFF` 这三行（= 整段 `0x0000 0000 - 0x002F FFFF`）是「Main Flash
 * 或 Boot loader 的**别名区**」（GD32VF103 User Manual Rev1.5 §1.2 Table 1-2 印刷 p.28，
 * 三行的 `Peripherals` 栏合并写 `Aliased to Main Flash or Boot loader`；`Main Flash` 本身是
 * `0x0800 0000 - 0x0801 FFFF`。BOOT0 = 0 ⇒ 别名到 Main Flash，见同手册 §1.4 Table 1-3 p.29）。
 * **由引导器 `Go 0x08000000` 进来时 PC 是 `0x08000000`（= 链接地址）**
 * ⇒ 同一个镜像，冷启动与 `Go` 的**起始 PC 相差 0x08000000**。
 *
 * 为什么这会把程序打死：`la`（= `auipc` + `addi`）是 **PC 相对**的。
 * `la sp, _estack` 在链接地址 `0x08000000` 上算出 `0x20008000`（对，RAM 末尾），
 * 在别名区 `0x00000000` 上算出的却是 `0x18008000`（RAM 之外）⇒ `zl_start_c` 的第一条
 * `sw ra, 0xc(sp)` 就是一次非法访存 ⇒ trap ⇒ `mtvec` 还是复位值 0 ⇒ 又回到 `0x0`
 * （别名区的第一条指令）⇒ **死循环、串口一个字节都没有**。
 * 实测（修前，`llvm-objdump -d app.elf`）：`08000000: auipc sp, 0x18008` + `mv sp, sp`；
 * 从 `0x0` 执行 ⇒ `sp = 0x00000000 + 0x18008000 = 0x18008000`（越界 384 MB）。
 *
 * 修法：复位后的**第一条**指令做一次**绝对**跳转（`lui` + `addi` 是立即数寻址，
 * 结果与 PC 无关；`jr` 用寄存器），落到本镜像在链接地址上的 `.Lzl_rebased`，
 * 之后所有 `auipc`/`la`/`call` 才与链接时算的一致。
 *   - `Go 0x08000000` 进来：跳转恒等（跳到同一个地址），行为不变；
 *   - 冷启动 `0x00000000` 进来：先"重定基"到 `0x08000000`，再照原样跑。
 * 同一手法见两处独立实现（本轮核对原文）：
 *   - libopencm3 的 GD32VF103 移植 `lib/gd32v/vector.c`：
 *     `reset_handler` 里 `lui a0, %hi(start); jr %lo(start)(a0)` —— 注释
 *     「Position independent jump to start()」，且 `.reset` 段原来就放在别名区 `0x0`；
 *   - `rust-embedded/riscv-rt` issue #44「Execution start address varies」的原文：
 *     「With GD32VF103, if an application is booted by DFU bootloader, PC is set to
 *      0x0800_0000. But when an application is booted directly, default value of PC
 *      after reset is 0x0000_0000. … Mainly because SP will get initialized with
 *      wrong value.」
 *
 * 为什么**不**无条件加：别的 RISC-V 芯片没有这条事实（CH32V003 的链接基址、ESP32-C3 由
 * IDF 引导链设 PC），无条件加会改掉它们的产物字节。所以这条能力由芯片包在 `drivers.h`
 * 里**显式声明**，与 `ZL_CHIP_OWNS_MTVEC` / `ZL_CHIP_MTVEC_CLIC` 同一手法。 */

/* ── 复位入口 ──
 *
 * 必须是 `.text.init` 里**第一个**函数（链接脚本把它放 Flash 起始，裸镜像的第一条指令
 * 就是它）；顺序由本文件里的定义顺序保证。 */
__attribute__((naked, used, section(".text.init"))) void Reset_Handler(void) {
  __asm__ volatile(
#ifdef ZL_CHIP_BOOT_ALIAS
      /* 绝对跳转：`lui`/`addi` 的立即数由链接器按**符号的绝对地址**填，不带 PC。
       * `norelax` 保证这一对不会被链接松弛改成别的东西。 */
      ".option push\n"
      ".option norelax\n"
      "lui  t0, %hi(.Lzl_rebased)\n"
      "addi t0, t0, %lo(.Lzl_rebased)\n"
      "jr   t0\n"
      ".option pop\n"
      ".Lzl_rebased:\n"
#endif
      /* 栈：RAM 末尾（Arm 由向量表首字给出，RISC-V 只能自己设） */
      "la sp, _estack\n"
      "call zl_start_c\n"
      /* zl_main 正常情况下不返回；返回了也停机，不跑飞到 0 地址 */
      "1: j 1b\n");
}

/* C 侧启动：搬 .data、清 .bss、装 trap 入口、进 zl_main。
 * `used` + 非 static：入口是从内联汇编里 `call` 的，编译器看不见这个引用。 */
__attribute__((used)) void zl_start_c(void) {
  uint32_t *src = &_sidata;
  for (uint32_t *dst = &_sdata; dst < &_edata;) {
    *dst++ = *src++;
  }
  for (uint32_t *dst = &_sbss; dst < &_ebss;) {
    *dst++ = 0u;
  }
#ifdef ZL_CHIP_OWNS_MTVEC
  /* ── 走**厂商机制**（青稞 V2A / CH32V003）：内存向量表 + 硬件压栈 ──
   *
   * 与"通用 trap 入口"（mtvec 低两位 = 0，所有 trap 进同一个入口）的差别来自厂商原文
   * `packages/chip/wch/ch32v003/vendor/startup_ch32v00x.S`：
   *   `li t0, 0x1880; csrw mstatus, t0`     —— MPP=11（机器模式）+ MPIE=1
   *   `li t0, 0x3;    csrw 0x804, t0`       —— INTSYSCR：中断嵌套 + **硬件压栈**
   *   `la t0, _start; ori t0, t0, 3; csrw mtvec, t0` —— 向量表**基址**写进 mtvec、低两位 = 3
   * 表里每个槽位是**入口地址**（厂商表里是 `.word XXX_IRQHandler`），槽位号 = 中断号。
   *
   * **未在硅上验证**（没有 CH32V003 开发板）：这里对齐的是厂商启动序列与表结构；
   * "模式 3 的硬件语义"取自厂商表的形状，不是手册章节（手册的中断章节仍未到手，见
   * docs/15 的 W1/S20）。芯片包的表把**每个槽位都指向同一个入口**，
   * 由它读 `mcause` 交给 `zl_chip_trap_handler` —— 因此即便槽位语义有别，
   * 也不会出现"某个中断号落进空槽位"。 */
  uint32_t vec = (uint32_t)zl_chip_vector_table;
  __asm__ volatile(
      "li t0, 0x1880\n"
      "csrw mstatus, t0\n"
      "li t0, 0x3\n"
      "csrw 0x804, t0\n"
      "csrw mtvec, %0\n" ::"r"(vec | 3u));
#elif defined(ZL_CHIP_MTVEC_CLIC)
  /* ── **CLIC 模式**（RISC-V ECLIC；GD32VF103 的 Nuclei Bumblebee 核走这条）──
   *
   * 出处（厂商 GD32VF103 固件库，逐条）：
   *   - `Firmware/RISCV/drivers/n200_func.c` 的 `eclic_mode_enable()`：
   *     `mtvec = (mtvec & 0xFFFFFFC0) | 0x00000003` —— **MODE = 3 才是 CLIC 模式**
   *     （`MODE = 0` 时 ECLIC 的中断不会按预期交付）；BASE 低 6 位被清掉，
   *     所以入口必须 **64 字节对齐**（同仓库 `env_Eclipse/entry.S` 的 `.align 6`）
   *     —— `zl_trap_entry` 上带了 `aligned(64)`。
   *   - `Firmware/RISCV/env_Eclipse/start.S`：
   *     `la t0, irq_entry; csrw CSR_MTVT2, t0; csrs CSR_MTVT2, 0x1` —— `mtvt2` 指向入口
   *     并置 bit0（=1 ⇒ **非向量**中断从 `mtvt2` 进；异常仍走 `mtvec` 的 BASE）。
   *     芯片包把所有中断都按**非向量**启用（`zl_chip_irq_route_enable` 清 `SHV`），
   *     因此异常与非向量中断都进同一个入口 `zl_trap_entry`，不需要 `mtvt` 向量表。
   *     `CSR_MTVT2 = 0x7EC` 取自同仓库 `Firmware/RISCV/drivers/riscv_encoding.h`。
   *
   * **未在硅上验证**（没有 GD32VF103 开发板）：装的就是厂商那两行序列。 */
  uint32_t clic_entry = (uint32_t)&zl_trap_entry;
  __asm__ volatile("csrw mtvec, %0" ::"r"(clic_entry | 3u));
  __asm__ volatile("csrw 0x7ec, %0" ::"r"(clic_entry | 1u));
#else
  /* mtvec = 通用 trap 入口（等价于 Arm "把向量表放进 Flash 起始"那一步）。
   * 低 2 位是模式位：0 = Direct（所有 trap 都进同一个入口，再由芯片包分发）。 */
  uint32_t entry = (uint32_t)&zl_trap_entry;
  __asm__ volatile("csrw mtvec, %0" ::"r"(entry));
#endif
  (void)zl_main();
  for (;;) {
  }
}

/* ── 通用 trap 入口 ──
 *
 * 只保存**调用者保存**的寄存器：trap 可能打断任意代码，而被调用者保存的
 * `s0..s11` 由 C 侧处理函数按 ABI 自己保全 —— 这是编译器生成的代码本来就遵守的约定，
 * 多存反而是没必要的开销。trap 进来自动清 `mstatus.MIE`，`mret` 会恢复。
 *
 * **RV32E（`-march=rv32ec`，例如 CH32V003 的青稞 V2A）只有 16 个通用寄存器**：
 * `t3..t6` / `a6` / `a7` 在 E 扩展里**不存在**，照抄 RV32I 那份会得到
 * `unrecognized instruction mnemonic`（`lw t6, 60(sp)`）—— 这是把 CH32V003 的构建
 * 真跑一遍才暴露的（在那之前只做过 rv32imc 的端到端）。E 档的调用者保存集合是
 * `ra, t0..t2, a0..a5`（8 个）。
 *
 * 参数是 `mcause`（第 31 位 = 1 表示中断）与 `mepc`（被打断的 PC）。异常（第 31 位 = 0）
 * 不能原样 `mret`（会原地再 trap），所以芯片包的默认做法必须是**停机/复位**而不是返回。
 *
 * `aligned(64)`：走 CLIC 模式（`ZL_CHIP_MTVEC_CLIC`）的核要求入口地址 64 字节对齐
 * （厂商 `eclic_mode_enable()` 会清掉 `mtvec` 低 6 位）。对别的架构/芯片只是多几字节填充。 */
#if defined(__riscv_e)
/* 16 个寄存器：ra + t0..t2 + a0..a5 */
#define ZL_TRAP_PUSH          \
  "addi sp, sp, -32\n"        \
  "sw ra,  0(sp)\n"           \
  "sw t0,  4(sp)\n"           \
  "sw t1,  8(sp)\n"           \
  "sw t2, 12(sp)\n"           \
  "sw a0, 16(sp)\n"           \
  "sw a1, 20(sp)\n"           \
  "sw a2, 24(sp)\n"           \
  "sw a3, 28(sp)\n"
#define ZL_TRAP_POP           \
  "lw ra,  0(sp)\n"           \
  "lw t0,  4(sp)\n"           \
  "lw t1,  8(sp)\n"           \
  "lw t2, 12(sp)\n"           \
  "lw a0, 16(sp)\n"           \
  "lw a1, 20(sp)\n"           \
  "lw a2, 24(sp)\n"           \
  "lw a3, 28(sp)\n"           \
  "addi sp, sp, 32\n"
#else
/* RV32I/M/C：调用者保存的有 16 个（ra, t0..t6, a0..a7） */
#define ZL_TRAP_PUSH          \
  "addi sp, sp, -64\n"        \
  "sw ra,  0(sp)\n"           \
  "sw t0,  4(sp)\n"           \
  "sw t1,  8(sp)\n"           \
  "sw t2, 12(sp)\n"           \
  "sw a0, 16(sp)\n"           \
  "sw a1, 20(sp)\n"           \
  "sw a2, 24(sp)\n"           \
  "sw a3, 28(sp)\n"           \
  "sw a4, 32(sp)\n"           \
  "sw a5, 36(sp)\n"           \
  "sw a6, 40(sp)\n"           \
  "sw a7, 44(sp)\n"           \
  "sw t3, 48(sp)\n"           \
  "sw t4, 52(sp)\n"           \
  "sw t5, 56(sp)\n"           \
  "sw t6, 60(sp)\n"
#define ZL_TRAP_POP           \
  "lw ra,  0(sp)\n"           \
  "lw t0,  4(sp)\n"           \
  "lw t1,  8(sp)\n"           \
  "lw t2, 12(sp)\n"           \
  "lw a0, 16(sp)\n"           \
  "lw a1, 20(sp)\n"           \
  "lw a2, 24(sp)\n"           \
  "lw a3, 28(sp)\n"           \
  "lw a4, 32(sp)\n"           \
  "lw a5, 36(sp)\n"           \
  "lw a6, 40(sp)\n"           \
  "lw a7, 44(sp)\n"           \
  "lw t3, 48(sp)\n"           \
  "lw t4, 52(sp)\n"           \
  "lw t5, 56(sp)\n"           \
  "lw t6, 60(sp)\n"           \
  "addi sp, sp, 64\n"
#endif

__attribute__((naked, used, section(".text.init"), aligned(64))) void zl_trap_entry(void) {
  __asm__ volatile(
      ZL_TRAP_PUSH
      "csrr a0, mcause\n"
      "csrr a1, mepc\n"
      "call zl_chip_trap_handler\n"
      ZL_TRAP_POP
      "mret\n");
}
