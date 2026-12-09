/* esp32c6 驱动实现（**手写**）—— 路线说明见 `drivers.h` 的模块头：
 * 本包**不碰外设寄存器**，全部落到芯片 ROM 里已有的函数（地址见 `registers.h`，
 * 逐条来自 esp-idf v5.1.4 的 `esp_rom/esp32c6/ld/esp32c6.rom.ld`）。
 *
 * 这里唯一的"直接写内存"是关 RTC 看门狗那三个寄存器（LP_WDT），来源是
 * esptool v4.8.1 `targets/esp32c6.py:89-93`，**不是**照抄 C3 的 RTC_CNTL 偏移。
 */
#include "drivers.h"

/* **IDF 构建**（程序声明了 `Wifi` ⇒ `zl build` 换上 `vendor/idf/` 那条链）与裸机构建的
 * 差别只在本文件的**看门狗/控制台**两处；节拍**两边都没有源**（见 `zl_chip_tick_init`）。 */

/* ── ROM 函数的**类型**：原型逐条对 esp-idf `esp_rom/include/esp32c6/rom/gpio.h`
 *    与 `rom/uart.h`（同一个 ref）。调用约定：RISC-V ILP32，与我们的 clang 产物一致。 */
typedef void (*zl_c6_fn_out_set)(uint32_t set_mask, uint32_t clear_mask, uint32_t enable_mask,
                                 uint32_t disable_mask);
typedef uint32_t (*zl_c6_fn_input_get)(void);
typedef void (*zl_c6_fn_matrix_out)(uint32_t gpio, uint32_t signal_idx, bool out_inv, bool oen_inv);
typedef void (*zl_c6_fn_pin_u32)(uint32_t gpio_num);
typedef void (*zl_c6_fn_tx_char)(uint8_t c);
typedef int (*zl_c6_fn_rx_char)(uint8_t *c);
typedef void (*zl_c6_fn_delay_us)(uint32_t us);

static inline zl_c6_fn_out_set zl_c6_rom_out_set(void) {
  return (zl_c6_fn_out_set)ZL_C6_ROM_GPIO_OUTPUT_SET;
}
static inline zl_c6_fn_input_get zl_c6_rom_input_get(void) {
  return (zl_c6_fn_input_get)ZL_C6_ROM_GPIO_INPUT_GET;
}
static inline zl_c6_fn_matrix_out zl_c6_rom_matrix_out(void) {
  return (zl_c6_fn_matrix_out)ZL_C6_ROM_GPIO_MATRIX_OUT;
}
static inline zl_c6_fn_pin_u32 zl_c6_rom_pad_select(void) {
  return (zl_c6_fn_pin_u32)ZL_C6_ROM_GPIO_PAD_SELECT_GPIO;
}
static inline zl_c6_fn_pin_u32 zl_c6_rom_pad_pullup(void) {
  return (zl_c6_fn_pin_u32)ZL_C6_ROM_GPIO_PAD_PULLUP;
}
static inline zl_c6_fn_pin_u32 zl_c6_rom_pad_pulldown(void) {
  return (zl_c6_fn_pin_u32)ZL_C6_ROM_GPIO_PAD_PULLDOWN;
}
static inline zl_c6_fn_pin_u32 zl_c6_rom_pad_input_en(void) {
  return (zl_c6_fn_pin_u32)ZL_C6_ROM_GPIO_PAD_INPUT_EN;
}
static inline zl_c6_fn_pin_u32 zl_c6_rom_pad_input_dis(void) {
  return (zl_c6_fn_pin_u32)ZL_C6_ROM_GPIO_PAD_INPUT_DIS;
}
static inline zl_c6_fn_tx_char zl_c6_rom_tx_char(void) {
  return (zl_c6_fn_tx_char)ZL_C6_ROM_UART_TX_ONE_CHAR2;
}
static inline zl_c6_fn_rx_char zl_c6_rom_rx_char(void) {
  return (zl_c6_fn_rx_char)ZL_C6_ROM_UART_RX_ONE_CHAR;
}
static inline zl_c6_fn_delay_us zl_c6_rom_delay_us(void) {
  return (zl_c6_fn_delay_us)ZL_C6_ROM_ETS_DELAY_US;
}

/* ── 一个不依赖 printf 的十六进制输出（trap 里用：那时栈/堆都不该依赖）── */
static void zl_c6_put_hex(uint32_t v) {
  static const char digits[] = "0123456789abcdef";
  zl_c6_fn_tx_char tx = zl_c6_rom_tx_char();
  tx((uint8_t)'0');
  tx((uint8_t)'x');
  for (int shift = 28; shift >= 0; shift -= 4) {
    tx((uint8_t)digits[(v >> shift) & 0xFu]);
  }
}
static void zl_c6_puts(const char *s) {
  zl_c6_fn_tx_char tx = zl_c6_rom_tx_char();
  while (*s != '\0') {
    tx((uint8_t)*s);
    s++;
  }
}

/* ── 起手：关 RTC/LP 看门狗 ──────────────────────────────────────────────────
 *
 * 为什么必须关：这颗板子上跑的二级引导（IDF v5.2）在装应用期间开着 RTC WDT 并喂它，
 * 跳进我们的应用后**没人喂** ⇒ 约 9 s 后被复位（现象：跑到一半又打一遍引导日志）。
 * 关闭序列照 esptool v4.8.1 `targets/esp32c6.py` 的 `disable_watchdogs`（C3 那一份在
 * `targets/esp32c3.py:233-240`）：先写保护钥匙、把 CONFIG0 清 0、再把保护关回去。
 * 三个地址与钥匙都来自 C6 的 `targets/esp32c6.py:89-93`。 */
static void zl_c6_disable_rwdt(void) {
  volatile uint32_t *wprotect = (volatile uint32_t *)ZL_C6_RWDT_WPROTECT;
  volatile uint32_t *config0 = (volatile uint32_t *)ZL_C6_RWDT_CONFIG0;
  *wprotect = ZL_C6_WDT_WKEY;
  *config0 = 0u;
  *wprotect = 0u;
}

/* ── 两个**有初值**的静态变量：记录 trap 现场 ＋ 让 `.data` 非空 ────────────────
 *
 * 为什么必须"有初值"：C6 的二级引导在 `unpack_load_app()` 里要求应用镜像的段表里
 * **恰好有两个** flash 段（`assert(rom_index == 2)`，esp-idf v5.1.4
 * `components/bootloader_support/src/bootloader_utility.c:764`）。**真板实测**
 * （2026-10-20，本机 C6）：应用只有一段 flash 段时，引导器打印
 * `Assert failed in unpack_load_app, bootloader_utility.c:764 (rom_index == 2)` 后停住，
 * 我们的代码一行都没跑。
 * 而 `zl` 生成的链接脚本在 `mmu_page_align != 0` 时**已经**为 `.data` 的装载镜像留了
 * 独立的一页（`FLASH_DATA = FLASH 起始 + 64 KiB`，见 `linker_script_page_aligned`），
 * 只是 `.data` 为空时那一页没有被任何段使用。这里放两个有初值的变量，`.data` 就非空
 * ⇒ ELF 多一个 `PT_LOAD`（p_paddr = `0x42010000`）⇒ 镜像里就是"正文一段 + 数据一段"，
 * 正好满足引导器的 `rom_index == 2`。
 * **副作用**：镜像里多一段最多 64 KiB 的对齐填充（MMU 页粒度，不是我们的选择）。
 * 两个变量本身也有用：trap 时把 mcause/mepc 存进来（调试器或串口可读）。 */
volatile uint32_t zl_c6_trap_mcause = 0xC6C6C6C6u; /* 哨兵值 ⇒ 落在 .data */
volatile uint32_t zl_c6_trap_mepc = 0xC6C6C6C6u;

/* ── 控制台镜像写（`vendor/idf/src/zl_esp_libc.c` 的 `printf` 走它）──
 *
 * 与 `zl_uart_tx_byte_pin` 同一条路：ROM 的 `uart_tx_one_char2`（地址见 `registers.h`）。
 * **不新开寄存器直写**：C6 的 `uart_reg.h` 没有入库（见 drivers.h 的说明）。 */
void zl_console_write(const char *s, unsigned n) {
  zl_c6_fn_tx_char tx = zl_c6_rom_tx_char();
  for (unsigned i = 0; i < n; i++) {
    tx((uint8_t)s[i]);
  }
}

/* ── 看门狗（IDF 构建的 `app_main` 第一件事）── */
void zl_chip_disable_watchdogs(void) { zl_c6_disable_rwdt(); }

/* ── 运行时挂钩（spec/packages.md §4.3）── */

void zl_chip_tick_init(uint32_t hz) {
  (void)hz;
  zl_c6_disable_rwdt();
  /* **不启动任何定时器**：C6 的 SYSTIMER/TIMG 基址与中断矩阵映射本机没有出处
   * （见 drivers.h 的说明）。所以 `zl_tick_ms` 不会自己走，`every`/`after` 在这颗芯片
   * 上**没有时基** —— 示例改用阻塞延时。
   *
   * **IDF 构建（`CONFIG_IDF_TARGET_ESP32C6`）也一样**：本轮试过用 IDF 的 `esp_timer`
   * 周期定时器驱动节拍，但真板上 `esp_timer_create` 之后的下一条日志就变成一段 .rodata
   * 的原始转储并复位（见 examples/wifi-ap-c6/README.md 的「卡点」）。节拍不是 WiFi
   * 示例的必需品（HTTP 服务端阻塞在 accept、不用 `every`），所以按**裸机同一口径**处理，
   * 不在这里赌一个没查清的东西 —— 两种构建的 `zl_tick_ms` 都不走。 */
}

uint32_t zl_chip_tick_ms(void) {
  /* 一拍 = `zl_tick_isr()` 里那一次 `zl_tick_ms++`（定义在 zl_rt_bare.c，由运行时的
   * ISR 调用）。没有定时器 ⇒ 这里恒为 0，读数如实反映"没有时基"。 */
  return zl_tick_ms;
}

static inline uint32_t zl_c6_mstatus(void) {
  uint32_t v;
  __asm__ volatile("csrr %0, mstatus" : "=r"(v));
  return v;
}

void zl_chip_irq_disable(void) {
  /* mstatus.MIE = bit 3（RISC-V privileged spec：MIE=3）。清它 = 关全局中断。 */
  __asm__ volatile("csrrc zero, mstatus, %0" ::"r"(0x8u));
  (void)zl_c6_mstatus(); /* 读回一次，防止编译器把上面的 csrrc 当无用代码删掉 */
}

void zl_chip_irq_enable(void) {
  __asm__ volatile("csrrs zero, mstatus, %0" ::"r"(0x8u));
}

/* ── trap：异常一律停下并**把现场打到串口**（没有调试器时的唯一线索）──
 *
 * 中断（mcause 最高位 = 1）直接返回：本包没有实现任何中断源的中断服务，
 * 真要有中断进来，返回后 `mret` 会回到被打断处（不静默吞掉，也不假装处理）。
 */
void zl_chip_trap_handler(uint32_t mcause, uint32_t mepc) {
  if ((mcause & 0x80000000u) != 0u) {
    zl_c6_puts("\r\nC6-IRQ mcause=");
    zl_c6_put_hex(mcause);
    zl_c6_puts("\r\n");
    return;
  }
  zl_c6_trap_mcause = mcause;
  zl_c6_trap_mepc = mepc;
  zl_c6_puts("\r\nC6-EXC mcause=");
  zl_c6_put_hex(mcause);
  zl_c6_puts(" mepc=");
  zl_c6_put_hex(mepc);
  zl_c6_puts("\r\n");
  for (;;) {
    __asm__ volatile("nop");
  }
}

/* ── 数字 GPIO ────────────────────────────────────────────────────────────── */

static int zl_c6_pin_or_panic(uint8_t port, uint8_t bit) {
  int p = zl_c6_gpio_of(port, bit);
  if (p < 0) {
    zl_panic("gpio：这个脚不在 ESP32-C6 的端口 A(0..30) 上");
  }
  return p;
}

void zl_gpio_init_pin(uint8_t port, uint8_t bit) {
  int p = zl_c6_pin_or_panic(port, bit);
  uint32_t mask = 1u << (uint32_t)p;
  /* ① 焊盘选成 GPIO 功能（`gpio_pad_select_gpio`，rom.ld:272） */
  zl_c6_rom_pad_select()((uint32_t)p);
  /* ② 输出旁路显式指回 GPIO_OUT（128；C6 `FUNC0_OUT_SEL` 的复位值，见 registers.h）。
   *    复位值本来就是这个数，但二级引导可能动过某些脚的 OUT_SEL ⇒ 写一次才确定。 */
  zl_c6_rom_matrix_out()((uint32_t)p, ZL_C6_SIG_GPIO_OUT_IDX, false, false);
  /* ③ 关pad 输入（纯输出脚），再使能输出、电平先置 0。
   *    `gpio_output_set` 的四个掩码语义见 rom/gpio.h:44-64；把"使能"单独发一次，
   *    这样不依赖"set/clear 与 enable/disable 是否互斥"这一实现细节。 */
  zl_c6_rom_pad_input_dis()((uint32_t)p);
  zl_c6_rom_out_set()(0u, 0u, mask, 0u);
  zl_c6_rom_out_set()(0u, mask, 0u, 0u);
}

void zl_gpio_write_pin(uint8_t port, uint8_t bit, uint8_t value) {
  int p = zl_c6_pin_or_panic(port, bit);
  uint32_t mask = 1u << (uint32_t)p;
  if (value != 0u) {
    zl_c6_rom_out_set()(mask, 0u, 0u, 0u);
  } else {
    zl_c6_rom_out_set()(0u, mask, 0u, 0u);
  }
}

void zl_gpio_init_input_pin(uint8_t port, uint8_t bit, uint8_t pull) {
  int p = zl_c6_pin_or_panic(port, bit);
  zl_c6_rom_pad_select()((uint32_t)p);
  zl_c6_rom_pad_input_en()((uint32_t)p);
  if (pull == ZL_PULL_UP) {
    zl_c6_rom_pad_pullup()((uint32_t)p);
  } else if (pull == ZL_PULL_DOWN) {
    zl_c6_rom_pad_pulldown()((uint32_t)p);
  }
}

uint8_t zl_gpio_read_pin(uint8_t port, uint8_t bit) {
  int p = zl_c6_pin_or_panic(port, bit);
  uint32_t all = zl_c6_rom_input_get()();
  return (uint8_t)((all >> (uint32_t)p) & 1u);
}

/* ── UART0（控制台，ROM 已经把 UART0 配好了）────────────────────────────────── */

void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  /* 只做"这个脚存在吗"的校验；引脚/波特率**不重配**：
   * 出厂二级引导已经把 UART0（本机实测 115200 8N1）配在这条线的两个脚上。 */
  (void)zl_c6_pin_or_panic(port, bit);
  if (baud != 115200u) {
    /* 不静默：改波特率需要 UART0 的时钟源事实（本机缺 uart_reg.h/soc.h），
     * `uart_div_modify` 的分频值算不出来 ⇒ 保持引导器留下的 115200，
     * 并在串口上说明一句（真板可观测）。 */
    zl_c6_puts("\r\nC6-UART: 只支持 115200（请求的波特率被忽略）\r\n");
  }
}

void zl_uart_tx_byte_pin(uint8_t port, uint8_t bit, uint8_t byte) {
  (void)zl_c6_pin_or_panic(port, bit);
  zl_c6_rom_tx_char()(byte);
}

int zl_uart_rx_byte_pin(uint8_t port, uint8_t bit) {
  (void)zl_c6_pin_or_panic(port, bit);
  uint8_t c = 0u;
  int st = zl_c6_rom_rx_char()(&c);
  /* ROM 的 `uart_rx_one_char` 返回 ETS_STATUS：0 = 读到、非 0 = 没数据
   *（`rom/uart.h` 的原型 `ETS_STATUS uart_rx_one_char(uint8_t *buf)`）。 */
  return (st == 0) ? (int)c : -1;
}

int zl_uart_error_bits_pin(uint8_t port, uint8_t bit) {
  (void)zl_c6_pin_or_panic(port, bit);
  return 0; /* ROM 控制台不暴露 UART_INT_RAW 的错误位 */
}

void zl_uart_set_baud_pin(uint8_t port, uint8_t bit, uint32_t baud) {
  zl_uart_init_pin(port, bit, baud);
}

/* ── 微秒延时（`busy_wait_us` 的下层）────────────────────────────────────────── */

void zl_delay_us(uint32_t us) {
  zl_c6_rom_delay_us()(us); /* ROM `ets_delay_us`（rom.ld:31） */
}
