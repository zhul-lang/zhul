/* 假外设夹具：在**宿主上真跑** CH32V003 芯片包的 `registers.c`（不是复制品、不是替身实现）。
 *
 * 编译/运行由 `crates/zl/tests/hal_ch32v003.rs` 负责
 * （`cc -DZL_CLOCK_SYSCLK_HZ=24000000 -DZL_CLOCK_HSE_HZ=24000000 -I <芯片包> -I <运行时>`）。
 *
 * 与 `hal_esp32c3_fake.c` 同一个做法（这颗芯片包也是 `registers.h` 生成的**结构体指针**）：
 *   ① 先 `#include "registers.h"` 拿类型（include guard：后面 registers.c 里再包含是空操作）；
 *   ② `#undef`/`#define` 把每个外设指针**重定向到假内存**（`g_rcc` / `g_i2c1` / …），
 *      于是"写寄存器"落在可以逐字断言的地方；
 *   ③ 再 `#include "registers.c"`（**真源码**；只有两处 RISC-V 的 `csrci/csrsi` 与
 *      向量入口被 `ZL_CHIP_HOST_TEST` 关掉 —— 宿主上没有那些指令）。
 *
 * **哪些点需要设备模型**：芯片包把 I2C 的 `STAR1/STAR2/DATAR/CTLR1`、SPI 的 `STATR/DATAR`、
 * ADC 的 `STATR/CTLR2/RDATAR`、STK 的四个寄存器走 `ZL_V003_RD32/WR32` 入口（真机档 = 一次
 * volatile 访存、零开销）。这里把这两个宏换成 `sim_read/sim_write`，于是"读状态寄存器"
 * 能驱动模型（从机状态机、移位寄存器、EOC、计数器）。**其余寄存器仍是普通访存** ——
 * 断言直接从假内存里读回值（`PSC`/`ATRLR`/`CVR`/`CFGLR`/`CKCFGR`/`AFIO.PCFR` …）。
 *
 * 设备模型（都在"读写的那一点上"驱动，不需要线程/定时器）：
 *   · **I2C1 从机**：地址比对、ACK/NACK、器件内部字地址指针、256 字节寄存器组、
 *     SB/ADDR/BTF/TxE/RxNE 的手递手；可注入 NACK/总线忙/起始不发/地址不来/数据不来/
 *     读不到/停不下来/BERR/ARLO/OVR。
 *   · **SPI1 移位器**：写 DATAR 记 MOSI，按脚本回 MISO 并置 RXNE；可注入"不回" / BSY 不落 /
 *     OVR / MODF。
 *   · **ADC1**：`SWSTART` 之后按当前通道出样本并置 EOC；`RSTCAL`/`CAL` 自清；可注入 EOC 不来。
 *   · **STK**：默认每次读 `STK_CNTL` **前进 step 个计数**（默认 24 = 24MHz 下的 1µs），
 *     越过 CMP 就归零并把 `zl_tick_ms` 加一（模拟 1kHz 节拍中断）；`manual` 模式下由断言
 *     亲手摆布 `cnt/flag/ms`，用来打**跨回绕**那几条。
 *
 * 断言全部打印 `PASS <名字>` / `FAIL <名字>`，最后打印 `SUMMARY pass=N fail=M`；
 * `main` 的返回码 = 是否有失败（0 = 全过）。Rust 侧再核对「pass 数 == 期望值」，
 * 避免"什么都没跑也算通过"。
 */
#include <setjmp.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "registers.h" /* 先拿类型（include guard）*/

/* ── 假外设窗口（每个外设一块；大小按结构体的最高偏移留够）──────────────────── */
static uint32_t g_rcc[0x100u];
static uint32_t g_afio[0x10u];
static uint32_t g_gpio_a[0x10u];
static uint32_t g_gpio_c[0x10u];
static uint32_t g_gpio_d[0x10u];
static uint32_t g_i2c1[0x10u];
static uint32_t g_spi1[0x10u];
static uint32_t g_adc1[0x20u];
static uint32_t g_tim1[0x20u];
static uint32_t g_tim2[0x20u];
/* PFIC 的 STK 在偏移 0x1000（registers.h 的 `zl_pfic_t`：SCTLR@0xD10 + 保留到 0xFFF）*/
static uint32_t g_pfic[0x800u];

#undef ZL_RCC
#define ZL_RCC ((zl_rcc_t *)(void *)g_rcc)
#undef ZL_AFIO
#define ZL_AFIO ((zl_afio_t *)(void *)g_afio)
#undef ZL_GPIOA
#define ZL_GPIOA ((zl_gpioa_t *)(void *)g_gpio_a)
#undef ZL_GPIOC
#define ZL_GPIOC ((zl_gpioa_t *)(void *)g_gpio_c)
#undef ZL_GPIOD
#define ZL_GPIOD ((zl_gpioa_t *)(void *)g_gpio_d)
#undef ZL_I2C1
#define ZL_I2C1 ((zl_i2c1_t *)(void *)g_i2c1)
#undef ZL_SPI1
#define ZL_SPI1 ((zl_spi1_t *)(void *)g_spi1)
#undef ZL_ADC1
#define ZL_ADC1 ((zl_adc1_t *)(void *)g_adc1)
#undef ZL_TIM1
#define ZL_TIM1 ((zl_tim1_t *)(void *)g_tim1)
#undef ZL_TIM2
#define ZL_TIM2 ((zl_tim2_t *)(void *)g_tim2)
#undef ZL_PFIC
#define ZL_PFIC ((zl_pfic_t *)(void *)g_pfic)

/* ── 寄存器偏移（**在这里再写一遍**：断言不能与被测对象共用同一个宏）──────────── */
#define OFF_RCC_CFGR0 0x04u
#define OFF_RCC_APB2PCENR 0x18u
#define OFF_RCC_APB1PCENR 0x1Cu
#define OFF_AFIO_PCFR 0x04u
#define OFF_GPIO_CFGLR 0x00u
#define OFF_GPIO_INDR 0x08u
#define OFF_GPIO_OUTDR 0x0Cu
#define OFF_GPIO_BSHR 0x10u
#define OFF_GPIO_BCR 0x14u
#define OFF_I2C_CTLR1 0x00u
#define OFF_I2C_CTLR2 0x04u
#define OFF_I2C_DATAR 0x10u
#define OFF_I2C_STAR1 0x14u
#define OFF_I2C_STAR2 0x18u
#define OFF_I2C_CKCFGR 0x1Cu
#define OFF_SPI_CTLR1 0x00u
#define OFF_SPI_CTLR2 0x04u
#define OFF_SPI_STATR 0x08u
#define OFF_SPI_DATAR 0x0Cu
#define OFF_ADC_STATR 0x00u
#define OFF_ADC_CTLR2 0x08u
#define OFF_ADC_SAMPTR2 0x10u
#define OFF_ADC_RSQR1 0x2Cu
#define OFF_ADC_RSQR3 0x34u
#define OFF_ADC_RDATAR 0x4Cu
#define OFF_TIM_CTLR1 0x00u
#define OFF_TIM_CHCTLR1 0x18u
#define OFF_TIM_CHCTLR2 0x1Cu
#define OFF_TIM_CCER 0x20u
#define OFF_TIM_PSC 0x28u
#define OFF_TIM_ATRLR 0x2Cu
#define OFF_TIM_CCR1 0x34u
#define OFF_TIM_CCR2 0x38u
#define OFF_TIM_CCR3 0x3Cu
#define OFF_TIM_CCR4 0x40u
#define OFF_TIM_BDTR 0x44u
#define OFF_TIM_SWEVGR 0x14u

/* ── 位号（**故意在这里再写一遍**：来源是 RM V1.6 的寄存器章节 + SVD 字段，
 * 见芯片包 registers.c 顶部的出处清单）──────────────────────────────────────── */
#define I2C_CTLR1_PE (1u << 0)
#define I2C_CTLR1_START (1u << 8)
#define I2C_CTLR1_STOP (1u << 9)
#define I2C_CTLR1_ACK (1u << 10)
#define I2C_CTLR1_SWRST (1u << 15)
#define I2C_STAR1_SB (1u << 0)
#define I2C_STAR1_ADDR (1u << 1)
#define I2C_STAR1_BTF (1u << 2)
#define I2C_STAR1_RXNE (1u << 6)
#define I2C_STAR1_TXE (1u << 7)
#define I2C_STAR1_BERR (1u << 8)
#define I2C_STAR1_ARLO (1u << 9)
#define I2C_STAR1_AF (1u << 10)
#define I2C_STAR1_OVR (1u << 11)
#define I2C_STAR2_MSL (1u << 0)
#define I2C_STAR2_BUSY (1u << 1)
#define I2C_CKCFGR_FS (1u << 15)
#define SPI_CTLR1_CPHA (1u << 0)
#define SPI_CTLR1_CPOL (1u << 1)
#define SPI_CTLR1_MSTR (1u << 2)
#define SPI_CTLR1_SPE (1u << 6)
#define SPI_CTLR1_LSBFIRST (1u << 7)
#define SPI_CTLR1_SSI (1u << 8)
#define SPI_CTLR1_SSM (1u << 9)
#define SPI_STATR_RXNE (1u << 0)
#define SPI_STATR_TXE (1u << 1)
#define SPI_STATR_MODF (1u << 5)
#define SPI_STATR_OVR (1u << 6)
#define SPI_STATR_BSY (1u << 7)
#define ADC_CTLR2_ADON (1u << 0)
#define ADC_CTLR2_CAL (1u << 2)
#define ADC_CTLR2_RSTCAL (1u << 3)
#define ADC_CTLR2_SWSTART (1u << 22)
#define ADC_CTLR2_CONT (1u << 1)
#define ADC_STATR_EOC (1u << 1)
#define TIM_CTLR1_CEN (1u << 0)
#define TIM_CTLR1_ARPE (1u << 7)
#define TIM_BDTR_MOE (1u << 15)
#define AFIO_I2C1RM (1u << 1)
#define AFIO_I2C1RM1 (1u << 22)
#define AFIO_PA12RM (1u << 15)

/* ── 断言 ──────────────────────────────────────────────────────────────────── */
static int g_pass;
static int g_fail;

#define CHECK(name, cond)                                                                          \
  do {                                                                                             \
    if (cond) {                                                                                     \
      g_pass++;                                                                                     \
      printf("PASS %s\n", name);                                                                    \
    } else {                                                                                        \
      g_fail++;                                                                                     \
      printf("FAIL %s\n", name);                                                                    \
    }                                                                                               \
  } while (0)

/* ── panic 捕获（芯片包用 zl_panic 做"不静默"失败）── */
static jmp_buf g_panic_env;
static char g_panic_msg[256];
static int g_panic_caught;

#define EXPECT_PANIC(name, needle, stmt)                                                           \
  do {                                                                                             \
    g_panic_caught = 0;                                                                            \
    g_panic_msg[0] = '\0';                                                                         \
    if (setjmp(g_panic_env) == 0) {                                                                 \
      stmt;                                                                                         \
      printf("  (没有停机，消息为空)\n");                                                            \
      CHECK(name, 0);                                                                               \
    } else {                                                                                        \
      printf("  panic: %s\n", g_panic_msg);                                                         \
      CHECK(name, strstr(g_panic_msg, needle) != NULL);                                             \
    }                                                                                               \
  } while (0)

/* ══ 设备模型的状态 ═══════════════════════════════════════════════════════════ */
/* STK（默认自动前进；manual 模式给跨回绕断言用）*/
static uint32_t g_stk_cnt;
static uint32_t g_stk_cmp;
static uint32_t g_stk_step = 24u;
static int g_stk_manual;
static int g_stk_flag;
static uint32_t g_stk_reads;

/* I2C 从机 */
static int g_i2c_present = 1;
static uint8_t g_i2c_addr7 = 0x50u;
static uint8_t g_i2c_mem[256];
static uint8_t g_i2c_ptr;
static int g_i2c_addr_done;
static int g_i2c_wr_dir;
static int g_i2c_first_data;
static int g_i2c_rx_left;
static uint8_t g_i2c_rx_byte;
static uint32_t g_i2c_sr1;
static uint32_t g_i2c_sr2;
static uint32_t g_i2c_ctlr1;
static int g_i2c_sr1_read; /* 读 STAR1 之后读 STAR2 才清 ADDR（RM 的清除条件）*/
static char g_i2c_log[128];
static int g_i2c_nlog;

/* 注入开关 */
static int g_i2c_bus_stuck;
static int g_i2c_no_sb;
static int g_i2c_no_addr;
static int g_i2c_nack_data;
static int g_i2c_no_txe;
static int g_i2c_no_btf;
static int g_i2c_no_rxne;
static int g_i2c_no_stop_clear;
static int g_i2c_berr;
static int g_i2c_arlo;
static int g_i2c_ovr;

/* SPI 移位器 */
static const uint8_t *g_spi_miso;
static int g_spi_miso_n;
static int g_spi_miso_p;
static uint8_t g_spi_tx[512];
static int g_spi_ntx;
static int g_spi_statr;
static int g_spi_no_rxne;
static int g_spi_no_txe_after;
static int g_spi_busy_stuck;
static int g_spi_ovr;
static int g_spi_modf;
static uint8_t g_spi_rx_slot;

/* ADC */
static const uint16_t *g_adc_script; /* 按通道号的样本 */
static int g_adc_script_n;
static uint16_t g_adc_last;
static int g_adc_no_eoc;
static int g_adc_swstarts;

static uint32_t sim_read(volatile uint32_t *p);
static void sim_write(volatile uint32_t *p, uint32_t v);

#define ZL_V003_RD32(p) sim_read((volatile uint32_t *)(p))
#define ZL_V003_WR32(p, v) sim_write((volatile uint32_t *)(p), (uint32_t)(v))
#define ZL_CHIP_HOST_TEST 1

#include "registers.c"

/* ── 运行时那几个符号（真机档由 zl_rt_bare.c 提供；这里给能链接的最小实现）── */
volatile u32 zl_tick_ms;
void zl_tick_isr(void) { zl_tick_ms++; }

void zl_panic(const char *msg) {
  snprintf(g_panic_msg, sizeof(g_panic_msg), "%s", msg != NULL ? msg : "(null)");
  g_panic_caught = 1;
  longjmp(g_panic_env, 1);
}

/* 中断分发（本夹具不测中断链，给个不静默的空实现）*/
void zl_irq_dispatch(int idx) { printf("  (zl_irq_dispatch(%d) —— 夹具未建模)\n", idx); }

/* ══ 模型辅助 ════════════════════════════════════════════════════════════════ */
static uint32_t rd(uint32_t *w, uint32_t off) { return w[off / 4u]; }
static void wr(uint32_t *w, uint32_t off, uint32_t v) { w[off / 4u] = v; }

static void i2c_log_put(char tag) {
  if (g_i2c_nlog < (int)sizeof(g_i2c_log) - 1) {
    g_i2c_log[g_i2c_nlog++] = tag;
    g_i2c_log[g_i2c_nlog] = '\0';
  }
}

static void i2c_model_reset(void) {
  g_i2c_present = 1;
  g_i2c_addr7 = 0x50u;
  memset(g_i2c_mem, 0, sizeof(g_i2c_mem));
  g_i2c_mem[0x05] = 0x55u;
  g_i2c_mem[0x06] = 0x66u;
  g_i2c_mem[0x07] = 0x77u;
  g_i2c_ptr = 0u;
  g_i2c_addr_done = 0;
  g_i2c_wr_dir = 0;
  g_i2c_first_data = 0;
  g_i2c_rx_left = 0;
  g_i2c_rx_byte = 0u;
  g_i2c_sr1 = 0u;
  g_i2c_sr2 = 0u;
  /* **不动** g_i2c_ctlr1：CTLR1.PE 是"驱动初始化过"的证据，清了会让后续事务全变 not-init */
  g_i2c_sr1_read = 0;
  g_i2c_nlog = 0;
  g_i2c_log[0] = '\0';
  g_i2c_bus_stuck = 0;
  g_i2c_no_sb = 0;
  g_i2c_no_addr = 0;
  g_i2c_nack_data = 0;
  g_i2c_no_txe = 0;
  g_i2c_no_btf = 0;
  g_i2c_no_rxne = 0;
  g_i2c_no_stop_clear = 0;
  g_i2c_berr = 0;
  g_i2c_arlo = 0;
  g_i2c_ovr = 0;
}

/* I2C 的写 DATAR：地址阶段 or 数据阶段 */
static void i2c_write_datar(uint32_t byte) {
  if (g_i2c_berr != 0) {
    g_i2c_sr1 |= I2C_STAR1_BERR;
    return;
  }
  if (g_i2c_arlo != 0) {
    g_i2c_sr1 |= I2C_STAR1_ARLO;
    return;
  }
  if (g_i2c_addr_done == 0) {
    uint8_t a7 = (uint8_t)(byte >> 1);
    g_i2c_wr_dir = ((byte & 1u) == 0u);
    g_i2c_addr_done = 1;
    i2c_log_put('A');
    if (g_i2c_present == 0 || a7 != g_i2c_addr7) {
      g_i2c_sr1 |= I2C_STAR1_AF; /* 地址阶段 NACK */
      return;
    }
    if (g_i2c_no_addr != 0) {
      return; /* SB 起来过、ADDR/AF 都不来 ⇒ 驱动只能等超时 */
    }
    g_i2c_sr1 |= I2C_STAR1_ADDR;
    if (g_i2c_wr_dir == 0) {
      /* 读方向：预置一个字节（**地址阶段就把器件指针推进一格**），读走之后再补 */
      g_i2c_rx_left = 8;
      g_i2c_rx_byte = g_i2c_mem[g_i2c_ptr];
      g_i2c_ptr = (uint8_t)(g_i2c_ptr + 1u);
      if (g_i2c_no_rxne == 0) {
        g_i2c_sr1 |= I2C_STAR1_RXNE;
      }
    } else {
      g_i2c_first_data = 1;
      /* 地址移出去之后数据寄存器就空了 ⇒ TxE=1（驱动下一个等待点就在这里）*/
      g_i2c_sr1 |= I2C_STAR1_TXE;
    }
    return;
  }
  if (g_i2c_wr_dir == 0) {
    return; /* 读方向不该写数据 */
  }
  if (g_i2c_nack_data != 0) {
    g_i2c_sr1 |= I2C_STAR1_AF; /* 数据阶段 NACK */
    return;
  }
  g_i2c_sr1 &= ~I2C_STAR1_TXE; /* 写进 DATAR 就把 TxE 清掉（直到移位完成再置回）*/
  if (g_i2c_first_data != 0) {
    g_i2c_ptr = (uint8_t)byte; /* 器件内部字地址 */
    g_i2c_first_data = 0;
    i2c_log_put('W');
  } else {
    g_i2c_mem[g_i2c_ptr] = (uint8_t)byte;
    g_i2c_ptr = (uint8_t)(g_i2c_ptr + 1u);
    i2c_log_put('W');
  }
  if (g_i2c_no_txe != 0) {
    return; /* TxE 不来 ⇒ timeout-txe */
  }
  g_i2c_sr1 |= I2C_STAR1_TXE;
  if (g_i2c_no_btf == 0) {
    g_i2c_sr1 |= I2C_STAR1_BTF; /* 最后一个字节的等待点 */
  }
  if (g_i2c_ovr != 0) {
    g_i2c_sr1 |= I2C_STAR1_OVR;
  }
}

/* ══ 芯片包的读写入口 ═══════════════════════════════════════════════════════ */
static uint32_t sim_read(volatile uint32_t *p) {
  /* STK */
  if (p == &ZL_PFIC->STK_CNTL) {
    uint32_t v = g_stk_cnt;
    g_stk_reads++;
    if (g_stk_manual == 0) {
      g_stk_cnt += g_stk_step;
      if (g_stk_cmp != 0u) {
        while (g_stk_cnt > g_stk_cmp) {
          g_stk_cnt -= (g_stk_cmp + 1u);
          zl_tick_ms++; /* 越过比较值 → 1kHz 节拍中断把毫秒加上去 */
        }
      }
    }
    return v;
  }
  if (p == &ZL_PFIC->STK_SR) {
    return (uint32_t)g_stk_flag;
  }
  if (p == &ZL_PFIC->STK_CTLR) {
    return *p;
  }
  if (p == &ZL_PFIC->STK_CMPLR) {
    return g_stk_cmp;
  }
  /* I2C */
  if (p == &ZL_I2C1->STAR1) {
    uint32_t v = g_i2c_sr1;
    g_i2c_sr1_read = 1;
    return v;
  }
  if (p == &ZL_I2C1->STAR2) {
    uint32_t v = g_i2c_sr2;
    if (g_i2c_sr1_read != 0) {
      /* 读 STAR1 再读 STAR2 = 清 ADDR（RM V1.6 §13 的清除条件）*/
      g_i2c_sr1 &= ~I2C_STAR1_ADDR;
      g_i2c_sr1_read = 0;
    }
    return v;
  }
  if (p == &ZL_I2C1->CTLR1) {
    return g_i2c_ctlr1;
  }
  if (p == &ZL_I2C1->DATAR) {
    uint32_t v = g_i2c_rx_byte;
    i2c_log_put('r');
    if (g_i2c_rx_left > 0) {
      g_i2c_rx_left--;
    }
    if (g_i2c_rx_left > 0 && g_i2c_no_rxne == 0) {
      g_i2c_rx_byte = g_i2c_mem[g_i2c_ptr];
      g_i2c_ptr = (uint8_t)(g_i2c_ptr + 1u);
      g_i2c_sr1 |= I2C_STAR1_RXNE;
    } else {
      g_i2c_sr1 &= ~I2C_STAR1_RXNE;
    }
    return v;
  }
  /* SPI */
  if (p == &ZL_SPI1->STATR) {
    return (uint32_t)g_spi_statr;
  }
  if (p == &ZL_SPI1->CTLR1) {
    return *p;
  }
  if (p == &ZL_SPI1->DATAR) {
    uint32_t v = g_spi_rx_slot;
    g_spi_statr &= ~SPI_STATR_RXNE;
    g_spi_statr |= SPI_STATR_TXE;
    if (g_spi_no_txe_after != 0) {
      g_spi_statr &= ~SPI_STATR_TXE;
    }
    if (g_spi_ovr != 0) {
      g_spi_statr |= SPI_STATR_OVR;
    }
    return v;
  }
  /* ADC */
  if (p == &ZL_ADC1->STATR) {
    /* 连续模式（CTLR2.CONT=1）：模型认为转换在持续完成 ⇒ EOC 恒置（读 RDATAR 不改变这一点）*/
    if ((rd(g_adc1, OFF_ADC_CTLR2) & ADC_CTLR2_CONT) != 0u) {
      return rd(g_adc1, OFF_ADC_STATR) | ADC_STATR_EOC;
    }
    return *p;
  }
  if (p == &ZL_ADC1->CTLR2) {
    return *p;
  }
  if (p == &ZL_ADC1->RDATAR) {
    return *p;
  }
  return *p;
}

static void sim_write(volatile uint32_t *p, uint32_t v) {
  /* STK */
  if (p == &ZL_PFIC->STK_CTLR) {
    *p = v;
    return;
  }
  if (p == &ZL_PFIC->STK_SR) {
    g_stk_flag = (int)(v & 1u); /* 写 0 清除 */
    *p = v;
    return;
  }
  if (p == &ZL_PFIC->STK_CNTL) {
    g_stk_cnt = v;
    *p = v;
    return;
  }
  if (p == &ZL_PFIC->STK_CMPLR) {
    g_stk_cmp = v;
    *p = v;
    return;
  }
  /* I2C */
  if (p == &ZL_I2C1->CTLR1) {
    if ((v & I2C_CTLR1_SWRST) != 0u) {
      i2c_model_reset();
      g_i2c_ctlr1 = 0u;
      *p = 0u;
      return;
    }
    g_i2c_ctlr1 = v;
    if ((v & I2C_CTLR1_START) != 0u) {
      /* 起始/重复起始：SB 起来（可注入"不发"）；MSL/BUSY 置位；
       * **下一个写进 DATAR 的字节一定是地址**（重复起始也走同一条路）。 */
      int repeated = (g_i2c_sr2 & I2C_STAR2_MSL) != 0;
      g_i2c_sr2 |= I2C_STAR2_MSL;
      if (g_i2c_bus_stuck == 0) {
        g_i2c_sr2 |= I2C_STAR2_BUSY;
      }
      g_i2c_addr_done = 0;
      g_i2c_first_data = 0;
      if (g_i2c_no_sb == 0) {
        g_i2c_sr1 |= I2C_STAR1_SB;
        i2c_log_put(repeated ? 'R' : 'S');
      }
      g_i2c_ctlr1 &= ~I2C_CTLR1_START; /* 自清 */
    }
    if ((v & I2C_CTLR1_STOP) != 0u) {
      i2c_log_put('P');
      if (g_i2c_no_stop_clear == 0) {
        g_i2c_sr2 &= ~(I2C_STAR2_BUSY | I2C_STAR2_MSL);
      }
      g_i2c_addr_done = 0;
      g_i2c_first_data = 0;
      g_i2c_ctlr1 &= ~I2C_CTLR1_STOP;
    }
    *p = g_i2c_ctlr1;
    return;
  }
  if (p == &ZL_I2C1->DATAR) {
    i2c_write_datar(v & 0xFFu);
    return;
  }
  if (p == &ZL_I2C1->STAR1) {
    /* rc_w0：写 0 的位被清掉 */
    g_i2c_sr1 &= v;
    *p = g_i2c_sr1;
    return;
  }
  /* SPI */
  if (p == &ZL_SPI1->DATAR) {
    uint8_t b = (uint8_t)(v & 0xFFu);
    if (g_spi_ntx < (int)sizeof(g_spi_tx)) {
      g_spi_tx[g_spi_ntx++] = b;
    }
    g_spi_statr |= SPI_STATR_BSY;
    g_spi_statr &= ~SPI_STATR_TXE;
    if (g_spi_busy_stuck == 0) {
      g_spi_statr &= ~SPI_STATR_BSY;
    }
    if (g_spi_no_rxne == 0) {
      uint8_t m = 0xFFu;
      if (g_spi_miso != NULL && g_spi_miso_n > 0) {
        m = g_spi_miso[g_spi_miso_p % g_spi_miso_n];
        g_spi_miso_p++;
      }
      g_spi_rx_slot = m;
      g_spi_statr |= SPI_STATR_RXNE;
    }
    if (g_spi_modf != 0) {
      g_spi_statr |= SPI_STATR_MODF;
    }
    return;
  }
  /* ADC */
  if (p == &ZL_ADC1->CTLR2) {
    uint32_t nv = v;
    if ((v & ADC_CTLR2_RSTCAL) != 0u) {
      nv &= ~ADC_CTLR2_RSTCAL; /* 自清 */
    }
    if ((v & ADC_CTLR2_CAL) != 0u) {
      nv &= ~ADC_CTLR2_CAL; /* 自清 */
    }
    if ((v & ADC_CTLR2_SWSTART) != 0u) {
      uint32_t ch = rd(g_adc1, OFF_ADC_RSQR3) & 0x1Fu;
      uint16_t sample = 0x3FFu;
      g_adc_swstarts++;
      nv &= ~ADC_CTLR2_SWSTART; /* 自清 */
      if (g_adc_no_eoc == 0) {
        if (g_adc_script != NULL && (int)ch < g_adc_script_n) {
          sample = g_adc_script[ch];
        }
        g_adc_last = sample;
        wr(g_adc1, OFF_ADC_RDATAR, (uint32_t)sample);
        wr(g_adc1, OFF_ADC_STATR, rd(g_adc1, OFF_ADC_STATR) | ADC_STATR_EOC);
      }
    }
    *p = nv;
    return;
  }
  if (p == &ZL_ADC1->STATR) {
    *p = v; /* RW0：写 0 清 EOC */
    return;
  }
  *p = v;
}

/* ══ 复位假机器 ═════════════════════════════════════════════════════════════ */
static void sim_reset_machine(void) {
  memset(g_rcc, 0, sizeof(g_rcc));
  memset(g_afio, 0, sizeof(g_afio));
  memset(g_gpio_a, 0, sizeof(g_gpio_a));
  memset(g_gpio_c, 0, sizeof(g_gpio_c));
  memset(g_gpio_d, 0, sizeof(g_gpio_d));
  memset(g_i2c1, 0, sizeof(g_i2c1));
  memset(g_spi1, 0, sizeof(g_spi1));
  memset(g_adc1, 0, sizeof(g_adc1));
  memset(g_tim1, 0, sizeof(g_tim1));
  memset(g_tim2, 0, sizeof(g_tim2));
  memset(g_pfic, 0, sizeof(g_pfic));
  /* 时钟树已经切到 HSE（本夹具不重跑 clock_init，但把 PA12RM 置成它留下的样子）*/
  wr(g_afio, OFF_AFIO_PCFR, AFIO_PA12RM);
  zl_tick_ms = 0u;
  g_stk_cnt = 0u;
  g_stk_cmp = 0u;
  g_stk_step = 24u;
  g_stk_manual = 0;
  g_stk_flag = 0;
  g_stk_reads = 0u;
  i2c_model_reset();
  memset(g_spi_tx, 0, sizeof(g_spi_tx));
  g_spi_miso = NULL;
  g_spi_miso_n = 0;
  g_spi_miso_p = 0;
  g_spi_ntx = 0;
  g_spi_statr = SPI_STATR_TXE;
  g_spi_no_rxne = 0;
  g_spi_no_txe_after = 0;
  g_spi_busy_stuck = 0;
  g_spi_ovr = 0;
  g_spi_modf = 0;
  g_adc_script = NULL;
  g_adc_script_n = 0;
  g_adc_last = 0;
  g_adc_no_eoc = 0;
  g_adc_swstarts = 0;
}

/* SPI 模型复位：TXE=1、其余标志清（每条错误用例之前调一次，用例之间互不影响）*/
static void spi_model_reset(void) {
  g_spi_statr = SPI_STATR_TXE;
  g_spi_no_rxne = 0;
  g_spi_no_txe_after = 0;
  g_spi_busy_stuck = 0;
  g_spi_ovr = 0;
  g_spi_modf = 0;
  g_spi_ntx = 0;
}

/* 每个"测试段"开头都调一次：假寄存器清零 + 把节拍启起来（us/delay/ADC 的 tSTAB 要用）*/
static void sim_reset_and_tick(void) {
  sim_reset_machine();
  zl_chip_tick_init(1000u);
}

/* ══ main ═══════════════════════════════════════════════════════════════════ */
int main(void) {
  /* ══ 0. 引脚/重映射表（纯函数）════════════════════════════════════════════ */
  {
    uint8_t sda_port = 0u, sda_bit = 0u;
    uint8_t mosi_port = 0u, mosi_bit = 0u, miso_port = 0u, miso_bit = 0u;
    uint8_t tim = 0u, ch = 0u;
    CHECK("pin/I2C SCL=PC2 是默认映射 00", zl_v003_i2c_bus(ZL_PORT_C, 2u) == 0);
    CHECK("pin/I2C SCL=PC5 是全重映射 1X", zl_v003_i2c_bus(ZL_PORT_C, 5u) == 2);
    CHECK("pin/I2C SCL=PD1 是 01 档（SWIO）", zl_v003_i2c_bus(ZL_PORT_D, 1u) == 1);
    CHECK("pin/I2C SCL=PA1 不是总线脚", zl_v003_i2c_bus(ZL_PORT_A, 1u) == -1);
    CHECK("pin/I2C 配对：PC2 ⇒ SDA=PC1",
          zl_v003_i2c_pins(ZL_PORT_C, 2u, &sda_port, &sda_bit) == 0 &&
              sda_port == ZL_PORT_C && sda_bit == 1u);
    CHECK("pin/I2C 配对：PC5 ⇒ SDA=PC6",
          zl_v003_i2c_pins(ZL_PORT_C, 5u, &sda_port, &sda_bit) == 2 &&
              sda_port == ZL_PORT_C && sda_bit == 6u);
    CHECK("pin/SPI SCK=PC5 ⇒ MOSI=PC6 MISO=PC7",
          zl_v003_spi_pins(ZL_PORT_C, 5u, &mosi_port, &mosi_bit, &miso_port, &miso_bit) == 1 &&
              mosi_port == ZL_PORT_C && mosi_bit == 6u && miso_port == ZL_PORT_C &&
              miso_bit == 7u);
    CHECK("pin/SPI SCK=PC6（那是 MOSI）⇒ 不是总线",
          zl_v003_spi_pins(ZL_PORT_C, 6u, &mosi_port, &mosi_bit, &miso_port, &miso_bit) == 0);
    CHECK("adc/PC4 = AIN2", zl_v003_adc_channel(ZL_PORT_C, 4u) == 2);
    CHECK("adc/PD2 = AIN3", zl_v003_adc_channel(ZL_PORT_D, 2u) == 3);
    CHECK("adc/PD3 = AIN4", zl_v003_adc_channel(ZL_PORT_D, 3u) == 4);
    CHECK("adc/PD5 = AIN5", zl_v003_adc_channel(ZL_PORT_D, 5u) == 5);
    CHECK("adc/PD6 = AIN6", zl_v003_adc_channel(ZL_PORT_D, 6u) == 6);
    CHECK("adc/PD4 = AIN7", zl_v003_adc_channel(ZL_PORT_D, 4u) == 7);
    CHECK("adc/PA1 = 晶振脚（-2）", zl_v003_adc_channel(ZL_PORT_A, 1u) == -2);
    CHECK("adc/PA2 = 晶振脚（-2）", zl_v003_adc_channel(ZL_PORT_A, 2u) == -2);
    CHECK("adc/PA3 没有通道（-1）", zl_v003_adc_channel(ZL_PORT_A, 3u) == -1);
    CHECK("pwm/PD2 = TIM1_CH1",
          zl_v003_pwm_channel(ZL_PORT_D, 2u, &tim, &ch) == 1 && tim == 1u && ch == 1u);
    CHECK("pwm/PC3 = TIM1_CH3",
          zl_v003_pwm_channel(ZL_PORT_C, 3u, &tim, &ch) == 1 && tim == 1u && ch == 3u);
    CHECK("pwm/PC4 = TIM1_CH4",
          zl_v003_pwm_channel(ZL_PORT_C, 4u, &tim, &ch) == 1 && tim == 1u && ch == 4u);
    CHECK("pwm/PD4 = TIM2_CH1",
          zl_v003_pwm_channel(ZL_PORT_D, 4u, &tim, &ch) == 1 && tim == 2u && ch == 1u);
    CHECK("pwm/PD3 = TIM2_CH2",
          zl_v003_pwm_channel(ZL_PORT_D, 3u, &tim, &ch) == 1 && tim == 2u && ch == 2u);
    CHECK("pwm/PC0 = TIM2_CH3",
          zl_v003_pwm_channel(ZL_PORT_C, 0u, &tim, &ch) == 1 && tim == 2u && ch == 3u);
    CHECK("pwm/PA1（TIM1_CH2 = 晶振脚）⇒ 不给", zl_v003_pwm_channel(ZL_PORT_A, 1u, &tim, &ch) == 0);
    CHECK("pwm/PD7（TIM2_CH4 = RST）⇒ 不给", zl_v003_pwm_channel(ZL_PORT_D, 7u, &tim, &ch) == 0);
    CHECK("pwm/PD1（CH3N = SWIO）⇒ 不给", zl_v003_pwm_channel(ZL_PORT_D, 1u, &tim, &ch) == 0);
  }

  /* ══ 1. 纯换算：与 Rust 侧独立真值对账（这里先给"手算的常数"）═══════════════ */
  {
    CHECK("math/udiv(1000000,1000) = 1000", zl_v003_udiv(1000000u, 1000u) == 1000u);
    CHECK("math/udiv(7,2) = 3（截断）", zl_v003_udiv(7u, 2u) == 3u);
    CHECK("math/udiv(x,0) = 0（调用方先拒）", zl_v003_udiv(123u, 0u) == 0u);
    CHECK("math/udiv16(23999,24) = 999", zl_v003_udiv16(23999u, 24u) == 999u);
    CHECK("math/udiv16 大数退回 32 位版",
          zl_v003_udiv16(1000000u, 1000u) == 1000u);
    CHECK("math/umul(1000,1000) = 1000000", zl_v003_umul(1000u, 1000u) == 1000000u);
    CHECK("math/umul(0,12345) = 0", zl_v003_umul(0u, 12345u) == 0u);
    CHECK("math/us(ms=0,cnt=0) = 0", zl_v003_us_from_counts(0u, 0u, 24u) == 0u);
    CHECK("math/us(ms=1,cnt=24) = 1001", zl_v003_us_from_counts(1u, 24u, 24u) == 1001u);
    CHECK("math/us(ms=0,cnt=23999) = 999", zl_v003_us_from_counts(0u, 23999u, 24u) == 999u);
    CHECK("math/us(ms=1234,cnt=0) = 1234000", zl_v003_us_from_counts(1234u, 0u, 24u) == 1234000u);
    CHECK("math/us 在 2^32 µs 处取模（ms=0xFFFFFFFF ⇒ 0xFFFFFC18）",
          zl_v003_us_from_counts(0xFFFFFFFFu, 0u, 24u) == 0xFFFFFC18u);
  }

  /* ══ 2. I2C：初始化（逐寄存器）════════════════════════════════════════════ */
  {
    sim_reset_machine();
    {
      uint8_t one = 0x5Au;
      CHECK("i2c/未初始化 ⇒ not-init",
            zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, &one, 1u) == ZL_I2C_ERR_NOT_INIT);
      CHECK("i2c/PA1 不是总线脚 ⇒ no-bus",
            zl_i2c_write_pin(ZL_PORT_A, 1u, 0x50u, &one, 1u) == ZL_I2C_ERR_NO_BUS);
    }
    zl_i2c_init_pin(ZL_PORT_C, 2u, 100000u);
    printf("  I2C CTLR2(FREQ)=%u CKCFGR=0x%08X CTLR1=0x%X\n",
           rd(g_i2c1, OFF_I2C_CTLR2), rd(g_i2c1, OFF_I2C_CKCFGR), rd(g_i2c1, OFF_I2C_CTLR1));
    CHECK("i2c/CTLR2.FREQ = 24（PCLK1 = 24MHz）",
          (rd(g_i2c1, OFF_I2C_CTLR2) & 0x3Fu) == 24u);
    CHECK("i2c/100kHz 标准模式：CKCFGR = 120、F_S=0",
          rd(g_i2c1, OFF_I2C_CKCFGR) == 120u);
    CHECK("i2c/CTLR1 = PE|ACK", rd(g_i2c1, OFF_I2C_CTLR1) == (I2C_CTLR1_PE | I2C_CTLR1_ACK));
    CHECK("i2c/AFIO：I2C1RM=1、I2C1RM1=0（PC2/PC1 默认档）",
          (rd(g_afio, OFF_AFIO_PCFR) & AFIO_I2C1RM) != 0u &&
              (rd(g_afio, OFF_AFIO_PCFR) & AFIO_I2C1RM1) == 0u);
    CHECK("i2c/AFIO：PA12RM（时钟树的晶振脚位）没被踩掉",
          (rd(g_afio, OFF_AFIO_PCFR) & AFIO_PA12RM) != 0u);
    CHECK("i2c/GPIO：PC2/PC1 都配成复用开漏（CFGLR 的 4 位 = 0xF）",
          ((rd(g_gpio_c, OFF_GPIO_CFGLR) >> 8) & 0xFu) == 0xFu &&
              ((rd(g_gpio_c, OFF_GPIO_CFGLR) >> 4) & 0xFu) == 0xFu);
    CHECK("i2c/时钟门：APB1PCENR.I2C1 + APB2PCENR.AFIO/IOPC",
          (rd(g_rcc, OFF_RCC_APB1PCENR) & (1u << 21)) != 0u &&
              (rd(g_rcc, OFF_RCC_APB2PCENR) & ((1u << 0) | (1u << 4))) == ((1u << 0) | (1u << 4)));
    /* 400kHz：CCR = 24e6/(3·400k) = 20，F_S=1 */
    zl_i2c_init_pin(ZL_PORT_C, 2u, 400000u);
    printf("  I2C@400k CKCFGR=0x%08X\n", rd(g_i2c1, OFF_I2C_CKCFGR));
    CHECK("i2c/400kHz 快速模式：CKCFGR = 20 | F_S",
          rd(g_i2c1, OFF_I2C_CKCFGR) == (20u | I2C_CKCFGR_FS));
    /* 全重映射档：PC5/PC6 */
    zl_i2c_init_pin(ZL_PORT_C, 5u, 100000u);
    CHECK("i2c/全重映射：AFIO 的 I2C1RM 与 I2C1RM1 都置 1",
          (rd(g_afio, OFF_AFIO_PCFR) & (AFIO_I2C1RM | AFIO_I2C1RM1)) ==
              (AFIO_I2C1RM | AFIO_I2C1RM1));
    CHECK("i2c/全重映射：PC5/PC6 配成复用开漏",
          ((rd(g_gpio_c, OFF_GPIO_CFGLR) >> 20) & 0xFu) == 0xFu &&
              ((rd(g_gpio_c, OFF_GPIO_CFGLR) >> 24) & 0xFu) == 0xFu);
    zl_i2c_init_pin(ZL_PORT_C, 2u, 100000u); /* 后面回到默认档 */
    EXPECT_PANIC("i2c/PD1（SWIO）点名停机", "SWIO",
                 zl_i2c_init_pin(ZL_PORT_D, 1u, 100000u));
    EXPECT_PANIC("i2c/PA1 点名停机", "不是本包实现的总线脚",
                 zl_i2c_init_pin(ZL_PORT_A, 1u, 100000u));
    EXPECT_PANIC("i2c/1kHz 点名停机", "频率不可表示", zl_i2c_init_pin(ZL_PORT_C, 2u, 1000u));
    EXPECT_PANIC("i2c/500kHz 点名停机", "频率不可表示", zl_i2c_init_pin(ZL_PORT_C, 2u, 500000u));
  }

  /* ══ 3. I2C：逐字节事务（写 / 读 / 写-读 / 探测）══════════════════════════ */
  {
    sim_reset_and_tick();
    zl_i2c_init_pin(ZL_PORT_C, 2u, 100000u);
    {
      static const uint8_t data[3] = {0x11u, 0x22u, 0x33u};
      i2c_model_reset();
      int rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, data, 3u);
      printf("  write rc=%d log=%s\n", rc, g_i2c_log);
      CHECK("i2c/写事务：S A W W W P", rc == 0 && strcmp(g_i2c_log, "SAWWWP") == 0);
      CHECK("i2c/写的数据落进器件寄存器组（字地址 = 第一个数据字节）",
            g_i2c_mem[0x11] == 0x22u && g_i2c_mem[0x12] == 0x33u);
      CHECK("i2c/完成后总线不忙（STAR2.BUSY=0）", (g_i2c_sr2 & I2C_STAR2_BUSY) == 0u);
    }
    {
      i2c_model_reset();
      g_i2c_ptr = 0x05u;
      uint8_t buf[2] = {0u, 0u};
      int rc = zl_i2c_read_pin(ZL_PORT_C, 2u, 0x50u, buf, 2u);
      printf("  read rc=%d log=%s buf=%02X %02X\n", rc, g_i2c_log, buf[0], buf[1]);
      CHECK("i2c/读事务：S A r r P", rc == 0 && strcmp(g_i2c_log, "SArrP") == 0);
      CHECK("i2c/读回 0x55 0x66（器件内部指针连续读）", buf[0] == 0x55u && buf[1] == 0x66u);
    }
    {
      i2c_model_reset();
      g_i2c_ptr = 0x05u;
      static const uint8_t w[1] = {0x05u};
      uint8_t r[2] = {0u, 0u};
      int rc = zl_i2c_write_read_pin(ZL_PORT_C, 2u, 0x50u, w, 1u, r, 2u);
      printf("  write_read rc=%d log=%s r=%02X %02X\n", rc, g_i2c_log, r[0], r[1]);
      CHECK("i2c/写-读：S A W R A r r P（重复起始）",
            rc == 0 && strcmp(g_i2c_log, "SAWRArrP") == 0);
      CHECK("i2c/写-读读回 0x55 0x66", r[0] == 0x55u && r[1] == 0x66u);
    }
    {
      i2c_model_reset();
      CHECK("i2c/probe 有器件 ⇒ 1", zl_i2c_probe_pin(ZL_PORT_C, 2u, 0x50u) == 1);
      printf("  probe log=%s\n", g_i2c_log);
      CHECK("i2c/probe 的事务形状 S A P", strcmp(g_i2c_log, "SAP") == 0);
      i2c_model_reset();
      CHECK("i2c/probe 无器件 ⇒ 0（NACK 是正常答案）",
            zl_i2c_probe_pin(ZL_PORT_C, 2u, 0x51u) == 0);
    }
    /* ── 错误路径（每条具名）── */
    {
      static const uint8_t one[1] = {0x00u};
      i2c_model_reset();
      int rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x51u, one, 1u);
      printf("  地址无应答 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/地址 NACK ⇒ nack-addr", rc == ZL_I2C_ERR_NACK_ADDR);
      CHECK("i2c/错误码可读名 = nack-addr", strcmp(zl_i2c_error_name(rc), "nack-addr") == 0);
    }
    {
      static const uint8_t two[2] = {0x05u, 0xFFu};
      i2c_model_reset();
      g_i2c_nack_data = 1;
      int rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, two, 2u);
      printf("  数据 NACK rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/数据 NACK ⇒ nack-data", rc == ZL_I2C_ERR_NACK_DATA);
    }
    {
      static const uint8_t one[1] = {0x00u};
      i2c_model_reset();
      g_i2c_sr2 |= I2C_STAR2_BUSY;
      g_i2c_bus_stuck = 1;
      int rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, one, 1u);
      printf("  总线忙 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/总线一直忙 ⇒ timeout-busy", rc == ZL_I2C_ERR_TIMEOUT_BUSY);
      zl_i2c_init_pin(ZL_PORT_C, 2u, 100000u); /* 软复位把总线状态清掉 */
    }
    {
      static const uint8_t one[1] = {0x00u};
      int rc;
      i2c_model_reset();
      g_i2c_no_sb = 1;
      rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, one, 1u);
      printf("  SB 不来 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/START 没发出去 ⇒ timeout-start", rc == ZL_I2C_ERR_TIMEOUT_START);
    }
    {
      static const uint8_t one[1] = {0x00u};
      int rc;
      i2c_model_reset();
      g_i2c_no_addr = 1;
      rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, one, 1u);
      printf("  ADDR 不来 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/地址发出去但没有 ADDR ⇒ timeout-addr", rc == ZL_I2C_ERR_TIMEOUT_ADDR);
    }
    {
      static const uint8_t one[2] = {0x05u, 0xAAu};
      int rc;
      i2c_model_reset();
      g_i2c_no_txe = 1;
      rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, one, 2u);
      printf("  TxE 不来 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/TxE 不来 ⇒ timeout-txe", rc == ZL_I2C_ERR_TIMEOUT_TXE);
    }
    {
      static const uint8_t one[1] = {0xAAu};
      int rc;
      i2c_model_reset();
      g_i2c_no_btf = 1;
      rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, one, 1u);
      printf("  BTF 不来 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/最后一字节 BTF 不来 ⇒ timeout-btf", rc == ZL_I2C_ERR_TIMEOUT_BTF);
    }
    {
      uint8_t buf[1] = {0u};
      int rc;
      i2c_model_reset();
      g_i2c_ptr = 0x05u;
      g_i2c_no_rxne = 1;
      rc = zl_i2c_read_pin(ZL_PORT_C, 2u, 0x50u, buf, 1u);
      printf("  RxNE 不来 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/RxNE 不来 ⇒ timeout-rxne", rc == ZL_I2C_ERR_TIMEOUT_RXNE);
    }
    {
      static const uint8_t one[1] = {0x00u};
      int rc;
      i2c_model_reset();
      g_i2c_no_stop_clear = 1;
      rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, one, 1u);
      printf("  STOP 后 BUSY 不落 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/STOP 后 BUSY 不落 ⇒ timeout-stop", rc == ZL_I2C_ERR_TIMEOUT_STOP);
      zl_i2c_init_pin(ZL_PORT_C, 2u, 100000u);
    }
    {
      static const uint8_t one[1] = {0x00u};
      int rc;
      i2c_model_reset();
      g_i2c_berr = 1;
      rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, one, 1u);
      printf("  BERR rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/BERR ⇒ bus-error", rc == ZL_I2C_ERR_BERR);
      i2c_model_reset();
      g_i2c_arlo = 1;
      rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, one, 1u);
      printf("  ARLO rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/ARLO ⇒ arbitration-lost", rc == ZL_I2C_ERR_ARLO);
      i2c_model_reset();
      g_i2c_ovr = 1;
      rc = zl_i2c_write_pin(ZL_PORT_C, 2u, 0x50u, one, 1u);
      printf("  OVR rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/OVR ⇒ overrun", rc == ZL_I2C_ERR_OVR);
    }
    {
      /* 16 个错误码都有可读名，未知码 "?" —— 与 stm32f103c8t6 同一口径 */
      static const int codes[] = {ZL_I2C_OK,
                                  ZL_I2C_ERR_NO_BUS,
                                  ZL_I2C_ERR_NOT_INIT,
                                  ZL_I2C_ERR_HZ,
                                  ZL_I2C_ERR_TIMEOUT_BUSY,
                                  ZL_I2C_ERR_TIMEOUT_START,
                                  ZL_I2C_ERR_NACK_ADDR,
                                  ZL_I2C_ERR_TIMEOUT_ADDR,
                                  ZL_I2C_ERR_NACK_DATA,
                                  ZL_I2C_ERR_TIMEOUT_TXE,
                                  ZL_I2C_ERR_TIMEOUT_BTF,
                                  ZL_I2C_ERR_TIMEOUT_RXNE,
                                  ZL_I2C_ERR_TIMEOUT_STOP,
                                  ZL_I2C_ERR_BERR,
                                  ZL_I2C_ERR_ARLO,
                                  ZL_I2C_ERR_OVR};
      int ok = 1;
      unsigned i;
      for (i = 0; i < sizeof(codes) / sizeof(codes[0]); i++) {
        const char *nm = zl_i2c_error_name(codes[i]);
        if (nm == NULL || nm[0] == '\0' || strcmp(nm, "?") == 0) {
          ok = 0;
        }
      }
      CHECK("i2c/16 个错误码都有可读名", ok == 1);
      CHECK("i2c/未知码 ⇒ \"?\"", strcmp(zl_i2c_error_name(-999), "?") == 0);
      CHECK("i2c/名字与 F1 同一口径（arbitration-lost / overrun / bus-error）",
            strcmp(zl_i2c_error_name(ZL_I2C_ERR_ARLO), "arbitration-lost") == 0 &&
                strcmp(zl_i2c_error_name(ZL_I2C_ERR_OVR), "overrun") == 0 &&
                strcmp(zl_i2c_error_name(ZL_I2C_ERR_BERR), "bus-error") == 0);
    }
  }

  /* ══ 4. SPI：初始化（时钟/模式）＋ 逐字节传输 ══════════════════════════════ */
  {
    sim_reset_and_tick();
    {
      uint8_t tx[1] = {0x9Fu};
      uint8_t rx[1] = {0u};
      CHECK("spi/未初始化 ⇒ not-init",
            zl_spi_transfer_pin(ZL_PORT_C, 5u, tx, rx, 1u) == ZL_SPI_ERR_NOT_INIT);
      CHECK("spi/PC6（MOSI，不是 SCK）⇒ no-bus",
            zl_spi_transfer_pin(ZL_PORT_C, 6u, tx, rx, 1u) == ZL_SPI_ERR_NO_BUS);
    }
    zl_spi_init_pin(ZL_PORT_C, 5u, 1000000u, ZL_SPI_MODE0, 0u);
    printf("  SPI CTLR1=0x%08X\n", rd(g_spi1, OFF_SPI_CTLR1));
    {
      /* 24MHz/(2^(BR+1)) ≤ 1MHz ⇒ BR=4（/32 = 750kHz）*/
      uint32_t want = SPI_CTLR1_MSTR | SPI_CTLR1_SSM | SPI_CTLR1_SSI | SPI_CTLR1_SPE |
                      (4u << 3);
      CHECK("spi/CTLR1 = MSTR|SSM|SSI|SPE|BR=4（750kHz@24MHz）",
            rd(g_spi1, OFF_SPI_CTLR1) == want);
      CHECK("spi/软件 NSS：SSM 与 SSI 同时置 1（NSS 脚不参与）",
            (rd(g_spi1, OFF_SPI_CTLR1) & (SPI_CTLR1_SSM | SPI_CTLR1_SSI)) ==
                (SPI_CTLR1_SSM | SPI_CTLR1_SSI));
      CHECK("spi/mode0：CPOL=0 CPHA=0",
            (rd(g_spi1, OFF_SPI_CTLR1) & (SPI_CTLR1_CPOL | SPI_CTLR1_CPHA)) == 0u);
      CHECK("spi/GPIO：PC5/PC6 复用推挽（0xB）、PC7 浮空输入（0x4）",
            ((rd(g_gpio_c, OFF_GPIO_CFGLR) >> 20) & 0xFu) == 0xBu &&
                ((rd(g_gpio_c, OFF_GPIO_CFGLR) >> 24) & 0xFu) == 0xBu &&
                ((rd(g_gpio_c, OFF_GPIO_CFGLR) >> 28) & 0xFu) == 0x4u);
      CHECK("spi/时钟门：APB2PCENR.SPI1 + AFIO + IOPC",
            (rd(g_rcc, OFF_RCC_APB2PCENR) & ((1u << 12) | (1u << 0) | (1u << 4))) ==
                ((1u << 12) | (1u << 0) | (1u << 4)));
      CHECK("spi/没有动 AFIO 的 SPI1RM（那一档只影响 NSS，本包走软件 NSS）",
            (rd(g_afio, OFF_AFIO_PCFR) & 1u) == 0u);
    }
    zl_spi_init_pin(ZL_PORT_C, 5u, 1000000u, ZL_SPI_MODE1, 0u);
    CHECK("spi/mode1：CPHA=1 CPOL=0",
          (rd(g_spi1, OFF_SPI_CTLR1) & (SPI_CTLR1_CPOL | SPI_CTLR1_CPHA)) == SPI_CTLR1_CPHA);
    zl_spi_init_pin(ZL_PORT_C, 5u, 1000000u, ZL_SPI_MODE2, 0u);
    CHECK("spi/mode2：CPOL=1 CPHA=0",
          (rd(g_spi1, OFF_SPI_CTLR1) & (SPI_CTLR1_CPOL | SPI_CTLR1_CPHA)) == SPI_CTLR1_CPOL);
    zl_spi_init_pin(ZL_PORT_C, 5u, 1000000u, ZL_SPI_MODE3, 1u);
    CHECK("spi/mode3 + LSB first：CPOL|CPHA|LSBFIRST",
          (rd(g_spi1, OFF_SPI_CTLR1) & (SPI_CTLR1_CPOL | SPI_CTLR1_CPHA | SPI_CTLR1_LSBFIRST)) ==
              (SPI_CTLR1_CPOL | SPI_CTLR1_CPHA | SPI_CTLR1_LSBFIRST));
    zl_spi_init_pin(ZL_PORT_C, 5u, 1000000u, ZL_SPI_MODE0, 0u);
    EXPECT_PANIC("spi/模式 4 点名停机", "模式必须是 0..3",
                 zl_spi_init_pin(ZL_PORT_C, 5u, 1000000u, 4u, 0u));
    EXPECT_PANIC("spi/1kHz 太慢点名停机", "频率不可表示",
                 zl_spi_init_pin(ZL_PORT_C, 5u, 1000u, 0u, 0u));
    EXPECT_PANIC("spi/PC7（MISO）点名停机", "不是本包实现的 SCK",
                 zl_spi_init_pin(ZL_PORT_C, 7u, 1000000u, 0u, 0u));

    /* ── 传输 ── */
    {
      static const uint8_t miso[3] = {0xDEu, 0xADu, 0xBEu};
      uint8_t tx[3] = {0x01u, 0x02u, 0x03u};
      uint8_t rx[3] = {0u, 0u, 0u};
      int rc;
      g_spi_miso = miso;
      g_spi_miso_n = 3;
      g_spi_miso_p = 0;
      g_spi_ntx = 0;
      rc = zl_spi_transfer_pin(ZL_PORT_C, 5u, tx, rx, 3u);
      printf("  MOSI=%02X %02X %02X MISO=%02X %02X %02X rc=%d\n", g_spi_tx[0], g_spi_tx[1],
             g_spi_tx[2], rx[0], rx[1], rx[2], rc);
      CHECK("spi/MOSI 序列逐字节", rc == 0 && g_spi_ntx == 3 && memcmp(g_spi_tx, tx, 3) == 0);
      CHECK("spi/MISO 回读 DE AD BE", rx[0] == 0xDEu && rx[1] == 0xADu && rx[2] == 0xBEu);
    }
    {
      uint8_t tx[2] = {0x06u, 0x00u};
      int rc;
      g_spi_ntx = 0;
      rc = zl_spi_write_pin(ZL_PORT_C, 5u, tx, 2u);
      CHECK("spi/write 只发不收", rc == 0 && g_spi_ntx == 2 && g_spi_tx[0] == 0x06u);
    }
    {
      /* tx = NULL ⇒ 发 0xFF（「只读时钟」）*/
      uint8_t rx[2] = {0u, 0u};
      int rc;
      g_spi_ntx = 0;
      g_spi_miso = NULL;
      g_spi_miso_n = 0;
      rc = zl_spi_transfer_pin(ZL_PORT_C, 5u, NULL, rx, 2u);
      CHECK("spi/tx=NULL ⇒ MOSI 发 0xFF 0xFF", rc == 0 && g_spi_tx[0] == 0xFFu &&
                                                   g_spi_tx[1] == 0xFFu);
    }
    {
      /* 128 字节：不做分块（CH32V003 的 SPI1 是逐字节 TXE/RXNE，没有 W0..W15 的 64 字节上限）*/
      static uint8_t tx[128];
      static uint8_t rx[128];
      int i;
      int rc;
      for (i = 0; i < 128; i++) {
        tx[i] = (uint8_t)(0x40 + i);
      }
      memset(rx, 0, sizeof(rx));
      g_spi_ntx = 0;
      rc = zl_spi_transfer_pin(ZL_PORT_C, 5u, tx, rx, 128u);
      printf("  128 字节传输：ntx=%d\n", g_spi_ntx);
      CHECK("spi/128 字节逐字节完整", rc == 0 && g_spi_ntx == 128 && memcmp(g_spi_tx, tx, 128) == 0);
    }
    {
      /* 每条错误路径 */
      uint8_t tx[1] = {0x00u};
      uint8_t rx[1] = {0u};
      int rc;
      spi_model_reset();
      g_spi_no_rxne = 1;
      rc = zl_spi_transfer_pin(ZL_PORT_C, 5u, tx, rx, 1u);
      g_spi_no_rxne = 0;
      printf("  RxNE 不来 rc=%d (%s)\n", rc, zl_spi_error_name(rc));
      CHECK("spi/RxNE 不来 ⇒ timeout-rxne", rc == ZL_SPI_ERR_TIMEOUT_RXNE);
      spi_model_reset();
      g_spi_busy_stuck = 1;
      rc = zl_spi_transfer_pin(ZL_PORT_C, 5u, tx, rx, 1u);
      g_spi_busy_stuck = 0;
      printf("  BSY 不落 rc=%d (%s)\n", rc, zl_spi_error_name(rc));
      CHECK("spi/BSY 不落 ⇒ timeout-bsy", rc == ZL_SPI_ERR_TIMEOUT_BSY);
      spi_model_reset();
      g_spi_ovr = 1;
      rc = zl_spi_transfer_pin(ZL_PORT_C, 5u, tx, rx, 1u);
      g_spi_ovr = 0;
      printf("  OVR rc=%d (%s)\n", rc, zl_spi_error_name(rc));
      CHECK("spi/OVR ⇒ overrun", rc == ZL_SPI_ERR_OVR);
      spi_model_reset();
      g_spi_modf = 1;
      rc = zl_spi_transfer_pin(ZL_PORT_C, 5u, tx, rx, 1u);
      g_spi_modf = 0;
      printf("  MODF rc=%d (%s)\n", rc, zl_spi_error_name(rc));
      CHECK("spi/MODF ⇒ mode-fault", rc == ZL_SPI_ERR_MODF);
    }
    {
      static const int codes[] = {ZL_SPI_OK,           ZL_SPI_ERR_NO_BUS,
                                  ZL_SPI_ERR_NOT_INIT, ZL_SPI_ERR_HZ,
                                  ZL_SPI_ERR_MODE,     ZL_SPI_ERR_TIMEOUT_TXE,
                                  ZL_SPI_ERR_TIMEOUT_RXNE, ZL_SPI_ERR_TIMEOUT_BSY,
                                  ZL_SPI_ERR_MODF,     ZL_SPI_ERR_OVR};
      int ok = 1;
      unsigned i;
      for (i = 0; i < sizeof(codes) / sizeof(codes[0]); i++) {
        const char *nm = zl_spi_error_name(codes[i]);
        if (nm == NULL || nm[0] == '\0' || strcmp(nm, "?") == 0) {
          ok = 0;
        }
      }
      CHECK("spi/10 个错误码都有可读名", ok == 1);
      CHECK("spi/未知码 ⇒ \"?\"", strcmp(zl_spi_error_name(-999), "?") == 0);
      CHECK("spi/名字与 F1 同一口径（timeout-bsy / mode-fault）",
            strcmp(zl_spi_error_name(ZL_SPI_ERR_TIMEOUT_BSY), "timeout-bsy") == 0 &&
                strcmp(zl_spi_error_name(ZL_SPI_ERR_MODF), "mode-fault") == 0);
    }
  }

  /* ══ 5. ADC：通道/采样时间/校准/启动/读回 ═══════════════════════════════════ */
  {
    /* 10 位 ADC：所有样本都必须 <= 0x3FF（超出会静默截断 —— 测试里先自己守住）*/
    static const uint16_t script[8] = {0x100u, 0x101u, 0x222u, 0x303u,
                                       0x3C4u, 0x2A5u, 0x166u, 0x247u};
    sim_reset_and_tick();
    g_adc_script = script;
    g_adc_script_n = 8;
    zl_adc_init_pin(ZL_PORT_C, 4u); /* PC4 = AIN2 */
    printf("  ADC CFGR0=0x%08X SAMPTR2=0x%08X RSQR3=%u CTLR2=0x%X\n",
           rd(g_rcc, OFF_RCC_CFGR0), rd(g_adc1, OFF_ADC_SAMPTR2), rd(g_adc1, OFF_ADC_RSQR3),
           rd(g_adc1, OFF_ADC_CTLR2));
    CHECK("adc/ADCPRE = 11（AHBCLK/8 = 3MHz）",
          (rd(g_rcc, OFF_RCC_CFGR0) & (0x3u << 14)) == (0x3u << 14));
    CHECK("adc/GPIO：PC4 配成模拟输入（CFGLR 的 4 位 = 0x0）",
          ((rd(g_gpio_c, OFF_GPIO_CFGLR) >> 16) & 0xFu) == 0x0u);
    CHECK("adc/时钟门：APB2PCENR.ADC1", (rd(g_rcc, OFF_RCC_APB2PCENR) & (1u << 9)) != 0u);
    CHECK("adc/规则序列：RSQR1 = 0（1 个转换）、RSQR3 = 2（AIN2）",
          rd(g_adc1, OFF_ADC_RSQR1) == 0u && rd(g_adc1, OFF_ADC_RSQR3) == 2u);
    CHECK("adc/采样时间：SMP2 = 101（55.5 个 ADCCLK）",
          ((rd(g_adc1, OFF_ADC_SAMPTR2) >> 6) & 0x7u) == 5u);
    CHECK("adc/CTLR2：ADON=1（上电 + 校准完成）",
          (rd(g_adc1, OFF_ADC_CTLR2) & ADC_CTLR2_ADON) != 0u);
    {
      uint16_t v = zl_adc_read_pin(ZL_PORT_C, 4u);
      printf("  ADC.Read(PC4) = 0x%03X（脚本 0x222）\n", v);
      CHECK("adc/单次转换读回脚本值 0x222", v == 0x222u);
      CHECK("adc/读完 EOC 被清（RW0）", (rd(g_adc1, OFF_ADC_STATR) & ADC_STATR_EOC) == 0u);
      CHECK("adc/一次 SWSTART（每次读只启动一次）", g_adc_swstarts == 1);
    }
    {
      uint16_t v;
      zl_adc_init_pin(ZL_PORT_D, 4u); /* PD4 = AIN7 */
      CHECK("adc/换通道：RSQR3 = 7、SMP7 = 101",
            rd(g_adc1, OFF_ADC_RSQR3) == 7u && ((rd(g_adc1, OFF_ADC_SAMPTR2) >> 21) & 0x7u) == 5u);
      v = zl_adc_read_pin(ZL_PORT_D, 4u);
      printf("  ADC.Read(PD4) = 0x%03X（脚本 0x247）\n", v);
      CHECK("adc/PD4（AIN7）读回 0x247", v == 0x247u);
    }
    EXPECT_PANIC("adc/PA1（晶振脚）点名停机", "HSE 晶振脚", zl_adc_init_pin(ZL_PORT_A, 1u));
    EXPECT_PANIC("adc/PA3（没有通道）点名停机", "没有 ADC 通道", zl_adc_init_pin(ZL_PORT_A, 3u));
    {
      /* 没有 init 就读：ADON=0 ⇒ 点名 */
      sim_reset_and_tick();
      EXPECT_PANIC("adc/没 init 就读点名停机", "没有先 zl_adc_init_pin",
                   (void)zl_adc_read_pin(ZL_PORT_C, 4u));
    }
    {
      sim_reset_and_tick();
      g_adc_no_eoc = 1;
      zl_adc_init_pin(ZL_PORT_C, 4u);
      EXPECT_PANIC("adc/EOC 不来点名停机", "等 EOC 超时", (void)zl_adc_read_pin(ZL_PORT_C, 4u));
      g_adc_no_eoc = 0;
    }
    /* ── 扩展接口（2026-11-02）：可配分辨率 + 连续转换 ── */
    {
      sim_reset_and_tick();
      g_adc_script = script;
      g_adc_script_n = 8;
      uint16_t v;
      zl_adc_init_pin_ex(ZL_PORT_C, 4u, 8u, 0u); /* 10 位硬件 → 8 位：右移 2 */
      v = zl_adc_read_pin_ex(ZL_PORT_C, 4u, 8u);
      printf("  ADC.Read8(PC4) = 0x%02X（脚本 0x222 >> 2 = 0x88）\n", v);
      CHECK("adc_ex/8 位读回 = 10 位原始码右移 2 位（0x222>>2 = 0x88）", v == 0x88u);
      zl_adc_init_pin_ex(ZL_PORT_C, 4u, 10u, 0u);
      CHECK("adc_ex/10 位（满分辨率）读回原样 0x222", zl_adc_read_pin_ex(ZL_PORT_C, 4u, 10u) == 0x222u);
      zl_adc_init_pin_ex(ZL_PORT_C, 4u, 0u, 1u);
      CHECK("adc_ex/连续 ⇒ CTLR2.CONT(bit1) 置起",
            (rd(g_adc1, OFF_ADC_CTLR2) & ADC_CTLR2_CONT) != 0u);
      CHECK("adc_ex/连续第一次读 = 最新值 0x222", zl_adc_read_pin_ex(ZL_PORT_C, 4u, 0u) == 0x222u);
      CHECK("adc_ex/连续第二次读仍是 0x222 且 CONT 没被清",
            zl_adc_read_pin_ex(ZL_PORT_C, 4u, 0u) == 0x222u &&
                (rd(g_adc1, OFF_ADC_CTLR2) & ADC_CTLR2_CONT) != 0u);
      zl_adc_init_pin_ex(ZL_PORT_C, 4u, 0u, 0u);
      CHECK("adc_ex/切回单次 ⇒ CTLR2.CONT 清掉",
            (rd(g_adc1, OFF_ADC_CTLR2) & ADC_CTLR2_CONT) == 0u);
      EXPECT_PANIC("adc_ex/分辨率 11 位超过硬件 ⇒ 点名停机", "分辨率超过硬件位数",
                   zl_adc_init_pin_ex(ZL_PORT_C, 4u, 11u, 0u));
    }
  }

  /* ══ 6. PWM：频率/占空比/通道使能 ══════════════════════════════════════════ */
  {
    sim_reset_and_tick();
    zl_pwm_init_pin(ZL_PORT_D, 2u, 1000u); /* TIM1_CH1，1kHz */
    printf("  TIM1 PSC=%u ATRLR=%u CHCTLR1=0x%X CCER=0x%X CTLR1=0x%X BDTR=0x%X\n",
           rd(g_tim1, OFF_TIM_PSC), rd(g_tim1, OFF_TIM_ATRLR), rd(g_tim1, OFF_TIM_CHCTLR1),
           rd(g_tim1, OFF_TIM_CCER), rd(g_tim1, OFF_TIM_CTLR1), rd(g_tim1, OFF_TIM_BDTR));
    CHECK("pwm/TIM1 1kHz：PSC = 23（24MHz → 1MHz 计数）、ATRLR = 999",
          rd(g_tim1, OFF_TIM_PSC) == 23u && rd(g_tim1, OFF_TIM_ATRLR) == 999u);
    CHECK("pwm/TIM1_CH1：CHCTLR1 的 OC1M = 110（PWM 模式 1）+ OC1PE",
          ((rd(g_tim1, OFF_TIM_CHCTLR1) >> 4) & 0x7u) == 6u &&
              (rd(g_tim1, OFF_TIM_CHCTLR1) & (1u << 3)) != 0u);
    CHECK("pwm/TIM1_CH1：CCER.CC1E = 1", (rd(g_tim1, OFF_TIM_CCER) & 1u) != 0u);
    CHECK("pwm/TIM1：CTLR1 = ARPE|CEN", rd(g_tim1, OFF_TIM_CTLR1) == (TIM_CTLR1_ARPE | TIM_CTLR1_CEN));
    CHECK("pwm/TIM1：BDTR.MOE = 1（高级定时器的输出总开关）",
          (rd(g_tim1, OFF_TIM_BDTR) & TIM_BDTR_MOE) != 0u);
    CHECK("pwm/TIM1：GPIO PD2 复用推挽（0xB）",
          ((rd(g_gpio_d, OFF_GPIO_CFGLR) >> 8) & 0xFu) == 0xBu);
    CHECK("pwm/TIM1：时钟门 APB2PCENR.TIM1 + IOPD",
          (rd(g_rcc, OFF_RCC_APB2PCENR) & ((1u << 11) | (1u << 5))) == ((1u << 11) | (1u << 5)));
    zl_pwm_write_pin(ZL_PORT_D, 2u, 1000u, 50u);
    CHECK("pwm/50% ⇒ CCR1 = 500", rd(g_tim1, OFF_TIM_CCR1) == 500u);
    zl_pwm_write_pin(ZL_PORT_D, 2u, 1000u, 25u);
    CHECK("pwm/25% ⇒ CCR1 = 250", rd(g_tim1, OFF_TIM_CCR1) == 250u);
    zl_pwm_write_pin(ZL_PORT_D, 2u, 1000u, 100u);
    CHECK("pwm/100% ⇒ CCR1 = 1000", rd(g_tim1, OFF_TIM_CCR1) == 1000u);
    zl_pwm_write_pin(ZL_PORT_D, 2u, 1000u, 0u);
    CHECK("pwm/0% ⇒ CCR1 = 0", rd(g_tim1, OFF_TIM_CCR1) == 0u);
    /* 换频率：ATRLR 跟着变，CCR 按新基准重算 */
    zl_pwm_write_pin(ZL_PORT_D, 2u, 2000u, 50u);
    printf("  TIM1@2kHz ATRLR=%u CCR1=%u\n", rd(g_tim1, OFF_TIM_ATRLR), rd(g_tim1, OFF_TIM_CCR1));
    CHECK("pwm/换到 2kHz：ATRLR = 499、CCR1 = 250（同步重算）",
          rd(g_tim1, OFF_TIM_ATRLR) == 499u && rd(g_tim1, OFF_TIM_CCR1) == 250u);
    /* TIM1_CH3 / CH4 */
    zl_pwm_init_pin(ZL_PORT_C, 3u, 1000u);
    CHECK("pwm/TIM1_CH3：CHCTLR2 的 OC3M = 110 + CCER.CC3E",
          ((rd(g_tim1, OFF_TIM_CHCTLR2) >> 4) & 0x7u) == 6u &&
              (rd(g_tim1, OFF_TIM_CCER) & (1u << 8)) != 0u);
    zl_pwm_write_pin(ZL_PORT_C, 3u, 1000u, 50u);
    CHECK("pwm/TIM1_CH3 50% ⇒ CCR3 = 500", rd(g_tim1, OFF_TIM_CCR3) == 500u);
    zl_pwm_init_pin(ZL_PORT_C, 4u, 1000u);
    zl_pwm_write_pin(ZL_PORT_C, 4u, 1000u, 10u);
    CHECK("pwm/TIM1_CH4：OC4M = 110、CC4E、CCR4 = 100",
          ((rd(g_tim1, OFF_TIM_CHCTLR2) >> 12) & 0x7u) == 6u &&
              (rd(g_tim1, OFF_TIM_CCER) & (1u << 12)) != 0u &&
              rd(g_tim1, OFF_TIM_CCR4) == 100u);
    /* TIM2_CH3 = PC0 */
    zl_pwm_init_pin(ZL_PORT_C, 0u, 1000u);
    printf("  TIM2 PSC=%u ATRLR=%u CHCTLR2=0x%X CCER=0x%X\n", rd(g_tim2, OFF_TIM_PSC),
           rd(g_tim2, OFF_TIM_ATRLR), rd(g_tim2, OFF_TIM_CHCTLR2), rd(g_tim2, OFF_TIM_CCER));
    CHECK("pwm/TIM2 1kHz：PSC = 23、ATRLR = 999", rd(g_tim2, OFF_TIM_PSC) == 23u &&
                                                    rd(g_tim2, OFF_TIM_ATRLR) == 999u);
    CHECK("pwm/TIM2_CH3：OC3M = 110 + CCER.CC3E", ((rd(g_tim2, OFF_TIM_CHCTLR2) >> 4) & 0x7u) == 6u &&
                                                     (rd(g_tim2, OFF_TIM_CCER) & (1u << 8)) != 0u);
    CHECK("pwm/TIM2：时钟门 APB1PCENR.TIM2（不是 APB2）",
          (rd(g_rcc, OFF_RCC_APB1PCENR) & 1u) != 0u);
    zl_pwm_write_pin(ZL_PORT_C, 0u, 1000u, 50u);
    CHECK("pwm/TIM2_CH3 50% ⇒ CCR3 = 500", rd(g_tim2, OFF_TIM_CCR3) == 500u);
    /* TIM2_CH1 = PD4 */
    zl_pwm_init_pin(ZL_PORT_D, 4u, 1000u);
    zl_pwm_write_pin(ZL_PORT_D, 4u, 1000u, 75u);
    CHECK("pwm/TIM2_CH1：CC1E + CCR1 = 750", (rd(g_tim2, OFF_TIM_CCER) & 1u) != 0u &&
                                                 rd(g_tim2, OFF_TIM_CCR1) == 750u);
    /*
     * 关通道
     */
    zl_pwm_off_pin(ZL_PORT_D, 4u);
    CHECK("pwm/off 清掉 CC1E（通道回到普通输出）", (rd(g_tim2, OFF_TIM_CCER) & 1u) == 0u);
    EXPECT_PANIC("pwm/PA1（晶振脚）点名停机", "该引脚没有本包实现的定时器通道",
                 zl_pwm_init_pin(ZL_PORT_A, 1u, 1000u));
    EXPECT_PANIC("pwm/PD7（RST）点名停机", "该引脚没有本包实现的定时器通道",
                 zl_pwm_init_pin(ZL_PORT_D, 7u, 1000u));
    EXPECT_PANIC("pwm/5Hz 太低点名停机", "频率不可表示", zl_pwm_init_pin(ZL_PORT_D, 2u, 5u));
    EXPECT_PANIC("pwm/占空比 101 点名停机", "占空比超出 0..100",
                 zl_pwm_write_pin(ZL_PORT_D, 2u, 1000u, 101u));
  }

  /* ══ 6b. PWM 扩展接口：输出极性 invert（task-53）══════════════════════════════
   * CCER 每通道 4 位：CCxE = 组内 bit0、CCxP = 组内 bit1 ⇒ TIM1_CH1 的 CC1P = bit1、
   * TIM2_CH3 的 CC3P = bit9（出处见 chip.toml 的 [pwm] 注释 / SOURCE「PWM 极性事实」）。
   * 语义：invert != 0 ⇒ 置极性位（低电平有效）；invert == 0 ⇒ 清掉（高电平有效）；
   * 其余初始化（PSC/ATRLR/OCxM/CCxE/BDTR.MOE）与老接口完全一致。 */
  {
    sim_reset_and_tick();
    zl_pwm_init_pin_ex(ZL_PORT_D, 2u, 1000u, 1u); /* TIM1_CH1，反相 */
    CHECK("pwm_ex/TIM1_CH1 反相 ⇒ CCER.CC1P(bit1) 置起",
          (rd(g_tim1, OFF_TIM_CCER) & (1u << 1)) != 0u);
    CHECK("pwm_ex/TIM1_CH1 反相 ⇒ CCER.CC1E(bit0) 仍置起（老配置没被破坏）",
          (rd(g_tim1, OFF_TIM_CCER) & 1u) != 0u);
    CHECK("pwm_ex/TIM1_CH1 反相 ⇒ 仍是 1kHz（PSC=23/ATRLR=999）",
          rd(g_tim1, OFF_TIM_PSC) == 23u && rd(g_tim1, OFF_TIM_ATRLR) == 999u);

    zl_pwm_init_pin_ex(ZL_PORT_D, 2u, 1000u, 0u); /* 非反相 ⇒ 清极性位 */
    CHECK("pwm_ex/TIM1_CH1 非反相 ⇒ CCER.CC1P(bit1) 清掉",
          (rd(g_tim1, OFF_TIM_CCER) & (1u << 1)) == 0u);
    CHECK("pwm_ex/TIM1_CH1 非反相 ⇒ CCER.CC1E(bit0) 仍置起",
          (rd(g_tim1, OFF_TIM_CCER) & 1u) != 0u);

    zl_pwm_init_pin_ex(ZL_PORT_C, 0u, 1000u, 1u); /* TIM2_CH3，反相 ⇒ CC3P = bit9 */
    CHECK("pwm_ex/TIM2_CH3 反相 ⇒ CCER.CC3P(bit9) 置起",
          (rd(g_tim2, OFF_TIM_CCER) & (1u << 9)) != 0u);
    CHECK("pwm_ex/TIM2_CH3 反相 ⇒ CCER.CC3E(bit8) 仍置起",
          (rd(g_tim2, OFF_TIM_CCER) & (1u << 8)) != 0u);

    EXPECT_PANIC("pwm_ex/PA1（晶振脚）点名停机（_ex 走同一校验）", "该引脚没有本包实现的定时器通道",
                 zl_pwm_init_pin_ex(ZL_PORT_A, 1u, 1000u, 1u));
  }

  /* ══ 7. µs 时基：STK 24/32 位 + 跨回绕 + 单调 ═══════════════════════════════ */
  {
    sim_reset_and_tick();
    printf("  STK CMP = %u（1kHz @24MHz）\n", g_stk_cmp);
    CHECK("us/节拍：STK_CMPLR = 23999（24MHz/1kHz − 1）", g_stk_cmp == 23999u);
    CHECK("us/节拍：STK_CTLR 的 STE|STIE|STCLK|STRE 全置 1",
          (rd(g_pfic, 0x1000u) & 0xFu) == 0xFu);
    {
      /* 自动前进：每次读 CNT 前进 24 个计数 = 1µs */
      uint32_t a = zl_chip_us_now();
      uint32_t b = zl_chip_us_now();
      printf("  连续两次 us_now：%u → %u（差 %u）\n", a, b, b - a);
      CHECK("us/计数器在走（两次读差 ≥ 1µs）", (uint32_t)(b - a) >= 1u && b >= a);
    }
    {
      /* **跨回绕**：手动摆布——边界已经发生（CNTIF=1、CNT 归零）但节拍中断还没跑 */
      g_stk_manual = 1;
      zl_tick_ms = 1000u;
      g_stk_cnt = 23999u;
      g_stk_flag = 0;
      {
        uint32_t before = zl_chip_us_now();
        g_stk_cnt = 0u; /* 越过比较值 → 归零 */
        g_stk_flag = 1; /* CNTIF 置起（中断还没跑）*/
        {
          uint32_t at_wrap = zl_chip_us_now();
          /* 中断跑起来：ms+1、标志清、计数继续从 0 走 */
          zl_tick_ms = 1001u;
          g_stk_flag = 0;
          g_stk_cnt = 125u; /* 125 个计数 = 5µs（24 计数/µs）*/
          {
            uint32_t after = zl_chip_us_now();
            printf("  us 跨回绕：%u → %u → %u\n", before, at_wrap, after);
            CHECK("us/回绕前一拍 = 1000*1000 + 999", before == 1000999u);
            CHECK("us/边界值 = 1001*1000（单调不减）", at_wrap == 1001000u && at_wrap >= before);
            CHECK("us/回绕后 = 1001*1000 + 5（与边界值的差 = 5µs）",
                  after == 1001005u && after >= at_wrap);
          }
        }
      }
      /* 32 位毫秒回绕：2^32 µs 处取模 */
      zl_tick_ms = 0xFFFFFFFFu;
      g_stk_cnt = 0u;
      g_stk_flag = 0;
      CHECK("us/2^32 µs 回绕（ms=0xFFFFFFFF ⇒ 0xFFFFFC18）",
            zl_chip_us_now() == 0xFFFFFC18u);
      g_stk_manual = 0;
      zl_tick_ms = 0u;
      g_stk_cnt = 0u;
    }
    {
      uint32_t before = zl_chip_us_now();
      zl_delay_us(0u);
      CHECK("delay/0µs 立即返回", zl_chip_us_now() - before <= 2u);
    }
    {
      uint32_t before = zl_chip_us_now();
      uint32_t after;
      zl_delay_us(100u);
      after = zl_chip_us_now();
      printf("  delay_us(100) 实际过去 %u µs\n", (uint32_t)(after - before));
      CHECK("delay/100µs 至少等够 100µs", (uint32_t)(after - before) >= 100u);
    }
    {
      /* STK 没启动 ⇒ 点名停机（不返回冻住的时刻）*/
      sim_reset_machine();
      EXPECT_PANIC("us/STK 没启动点名停机", "系统时基（STK）没有启动", (void)zl_chip_us_now());
      EXPECT_PANIC("delay/STK 没启动点名停机", "系统时基（STK）没有启动", zl_delay_us(1u));
    }
  }

  /* ══ 8. GPIO 回归（这批改动不许碰坏上一批）═════════════════════════════════ */
  {
    sim_reset_machine();
    zl_gpio_init_pin(ZL_PORT_D, 0u);
    CHECK("gpio/PD0 推挽输出（CFGLR 的 4 位 = 0x3）",
          (rd(g_gpio_d, OFF_GPIO_CFGLR) & 0xFu) == 0x3u);
    zl_gpio_write_pin(ZL_PORT_D, 0u, 1u);
    CHECK("gpio/写高走 BSHR", rd(g_gpio_d, OFF_GPIO_BSHR) == 1u);
    zl_gpio_write_pin(ZL_PORT_D, 0u, 0u);
    CHECK("gpio/写低走 BCR", rd(g_gpio_d, OFF_GPIO_BCR) == 1u);
    wr(g_gpio_d, OFF_GPIO_INDR, 0x80u);
    CHECK("gpio/读电平读 INDR（PD7 = 1）", zl_gpio_read_pin(ZL_PORT_D, 7u) == 1u);
    CHECK("gpio/读电平读 INDR（PD0 = 0）", zl_gpio_read_pin(ZL_PORT_D, 0u) == 0u);
    zl_gpio_init_input_pin(ZL_PORT_D, 1u, ZL_PULL_UP);
    CHECK("gpio/上拉输入：4 位 = 0x8 且 BSHR 置位",
          (((rd(g_gpio_d, OFF_GPIO_CFGLR) >> 4) & 0xFu) == 0x8u) &&
              (rd(g_gpio_d, OFF_GPIO_BSHR) & 2u) != 0u);
    EXPECT_PANIC("gpio/端口 B 不存在点名停机", "端口只有 A/C/D",
                 zl_gpio_init_pin(1u, 0u));
  }

  printf("SUMMARY pass=%d fail=%d\n", g_pass, g_fail);
  return g_fail == 0 ? 0 : 1;
}
