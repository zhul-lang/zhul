/* 假外设夹具：在**宿主上真跑** ESP32-C3 芯片包的 `registers.c`（不是复制品、不是替身实现）。
 *
 * 编译/运行由 `crates/zl/tests/hal_esp32c3.rs` 负责（`cc -I <芯片包> -I <运行时>` + 运行结果）。
 *
 * 与 `hal_stm32f103_fake.c` 的**做法不同**（因为两颗芯片包的写法不同）：
 *   · F1 的 `registers.c` 把每次寄存器访问都走 `ZL_HW_R/ZL_HW_W` 宏 ⇒ 直接换掉两个宏即可。
 *   · C3 的 `registers.c` 用 `registers.h` 生成的**结构体指针**（`ZL_I2C0->CTR` 之类）。
 *     所以这里：
 *       ① 先把 `registers.h` 单独包含一次（拿类型；它有 include guard，后面再包含是空操作），
 *       ② 用 `#undef`/`#define` 把每个外设指针**重定向到一块假 MMIO 窗口**（`g_mmio`），
 *          窗口从 0x60000000 起 1 MB —— 覆盖 C3 全部外设基址（GPIO/IO_MUX/I2C0/SPI2/
 *          APB_SARADC/SYSTEM/SYSTIMER/INTERRUPT_CORE0/RTC_CNTL/LEDC/UART0…），
 *       ③ 再 `#include "registers.c"`（真源码，一行未改）。
 *     这样"写寄存器"就落在 `g_mmio` 里（可以逐字节断言），而**需要模型参与**的那几个
 *     读/写点（FIFO、TRANS_DONE、ADC DONE、SYSTIMER 计数）走的是芯片包的
 *     `ZL_C3_RD32/ZL_C3_WR32` 两个入口宏 —— 这里把它们换成 `sim_read/sim_write`。
 *
 * 设备模型（都是"读/写的那一点上"驱动的，不需要线程/定时器）：
 *   · **I2C 从机**：解析命令表（RESTART/WRITE/READ/STOP/END）、地址比对、ACK/NACK、
 *     器件内部字地址指针、256 字节寄存器组、FIFO 计数；可注入 NACK/总线忙/超时/仲裁丢失/
 *     读到一半/发不完/溢出。
 *   · **SPI 移位寄存器**：按 `MS_DLEN` 从 W0..W15 取 MOSI、按脚本回 MISO、置 TRANS_DONE。
 *   · **ADC**：`ONETIME_START` 之后按通道出样本、置 `ADC1_DONE`。
 *   · **SYSTIMER**：52 位计数，每次读低 32 位**前进 step 个 tick**（默认 16 = 1µs），
 *     `UNIT0_OP` 的 UPDATE/VALUE_VALID 握手照 SVD 的行为建模。
 *
 * 断言全部打印 `PASS <名字>` / `FAIL <名字>`，最后打印 `SUMMARY pass=N fail=M`；
 * `main` 的返回码 = 是否有失败（0 = 全过）。Rust 侧再核对「pass 数 == 期望值」，
 * 避免"什么都没跑也算通过"。
 */
#include <setjmp.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "registers.h" /* 先拿类型（include guard：后面 registers.c 里再包含不会再定义宏） */

/* ── 假 MMIO 窗口：0x60000000..0x60100000（C3 的外设全在这 1 MB 里）──────────── */
#define SIM_BASE 0x60000000u
#define SIM_SIZE 0x100000u
static uint8_t g_mmio[SIM_SIZE];

#undef ZL_GPIO
#define ZL_GPIO ((zl_gpio_t *)(void *)(g_mmio + 0x4000u))
#undef ZL_IO_MUX
#define ZL_IO_MUX ((zl_io_mux_t *)(void *)(g_mmio + 0x9000u))
#undef ZL_I2C0
#define ZL_I2C0 ((zl_i2c0_t *)(void *)(g_mmio + 0x13000u))
#undef ZL_SPI2
#define ZL_SPI2 ((zl_spi2_t *)(void *)(g_mmio + 0x24000u))
#undef ZL_APB_SARADC
#define ZL_APB_SARADC ((zl_apb_saradc_t *)(void *)(g_mmio + 0x40000u))
#undef ZL_SYSTEM
#define ZL_SYSTEM ((zl_system_t *)(void *)(g_mmio + 0xC0000u))
#undef ZL_INTERRUPT_CORE0
#define ZL_INTERRUPT_CORE0 ((zl_interrupt_core0_t *)(void *)(g_mmio + 0xC2000u))
#undef ZL_SYSTIMER
#define ZL_SYSTIMER ((zl_systimer_t *)(void *)(g_mmio + 0x23000u))
#undef ZL_RTC_CNTL
#define ZL_RTC_CNTL ((zl_rtc_cntl_t *)(void *)(g_mmio + 0x8000u))
#undef ZL_LEDC
#define ZL_LEDC ((zl_ledc_t *)(void *)(g_mmio + 0x19000u))
#undef ZL_UART0
#define ZL_UART0 ((zl_uart0_t *)(void *)(g_mmio + 0x0u))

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

/* ── 位号常量（**故意在这里再写一遍**：断言不能与被测对象共用同一个宏，否则宏错了两边一起错。
 * 来源：esp-idf 的 i2c_reg.h / spi_reg.h / apb_saradc_reg.h / gpio_reg.h / io_mux_reg.h
 * （逐条与厂商 SVD 交叉核对过，见 crates/zl/tests/hal_esp32c3.rs 的「位号 = SVD」断言）。 */
#define PIN_PAD_DRIVER (1u << 2)
#define FUN_IE (1u << 9)
#define FUN_PU (1u << 8)
#define FUN_PD (1u << 7)
#define I2C_CTR_SDA_FORCE_OUT (1u << 0)
#define I2C_CTR_SCL_FORCE_OUT (1u << 1)
#define I2C_CTR_MS_MODE (1u << 4)
#define I2C_CTR_TRANS_START (1u << 5)
#define I2C_CTR_CLK_EN (1u << 8)
#define I2C_CTR_ARB_EN (1u << 9)
#define I2C_CTR_FSM_RST (1u << 10)
#define I2C_FIFO_NONFIFO_EN (1u << 10)
#define I2C_FIFO_RX_RST (1u << 12)
#define I2C_FIFO_TX_RST (1u << 13)
#define I2C_CLK_SEL_XTAL 0u
#define I2C_CLK_ACTIVE (1u << 21)
#define I2C_SR_BUS_BUSY (1u << 4)
#define I2C_SR_ARB_LOST (1u << 3)
#define I2C_SR_RXFIFO_CNT_SHIFT 8u
#define I2C_SR_TXFIFO_CNT_SHIFT 18u
#define I2C_INT_NACK (1u << 10)
#define I2C_INT_TIME_OUT (1u << 8)
#define I2C_INT_TRANS_COMPLETE (1u << 7)
#define I2C_INT_ARB_LOST (1u << 5)
#define I2C_INT_CLR_ALL 0xFFFFu
#define SPI_CMD_USR (1u << 24)
#define SPI_CMD_UPDATE (1u << 23)
#define SPI_USER_MOSI (1u << 27)
#define SPI_USER_MISO (1u << 28)
#define SPI_TRANS_DONE (1u << 12)
#define ADC_ONETIME_START (1u << 29)
#define ADC1_DONE (1u << 31)
#define SYSTIMER_OP_UPDATE (1u << 30)
#define SYSTIMER_OP_VALUE_VALID (1u << 29)

/* ── 假外设模型的状态 ─────────────────────────────────────────────────────── */
/* SYSTIMER */
static uint64_t g_ticks;      /* 52 位计数的真值 */
static uint32_t g_tick_step = 16u; /* 每次读低 32 位前进多少 tick（16 = 1µs） */
static int g_systimer_valid;

/* I2C 从机 */
static int g_i2c_present = 1;
static uint8_t g_i2c_addr7 = 0x50u;
static uint8_t g_i2c_mem[256];
static uint8_t g_i2c_ptr;
static int g_i2c_first_data;
static uint8_t g_i2c_txq[64];
static int g_i2c_txq_head;
static int g_i2c_txq_n;
static uint8_t g_i2c_rxq[64];
static int g_i2c_rxq_n;
static int g_i2c_bus_stuck;    /* 1 = BUS_BUSY 永不落（FSM 复位也不落） */
static int g_i2c_hw_timeout;   /* 1 = 执行命令表时置 TIME_OUT */
static int g_i2c_arb_lost;     /* 1 = 置 ARBITRATION_LOST */
static int g_i2c_nack_data;    /* 1 = 数据阶段 NACK */
static int g_i2c_no_progress;  /* 1 = 一个字节都不取（START 没起来） */
static int g_i2c_stall_mid;    /* 1 = 取走地址字节后卡住（事务起了头） */
static int g_i2c_rx_short;     /* 1 = RX FIFO 只放 rn-1 个字节 */
static int g_i2c_tx_not_drained; /* 1 = 完成时 TX FIFO 还留着字节 */
static int g_i2c_rx_ovf;       /* 1 = 置 RXFIFO_OVF */
static int g_i2c_cmd_runs;     /* 执行过多少次命令表（断言用） */
static char g_i2c_log[128];    /* S=起始 R=重复起始 A=地址 W=写数据 r=读数据 P=停止 */
static uint8_t g_i2c_log_val[128];
static int g_i2c_nlog;

/* SPI */
static const uint8_t *g_spi_miso;
static int g_spi_miso_n;
static int g_spi_miso_p;
static uint8_t g_spi_tx[512];
static int g_spi_ntx;
static int g_spi_blocks;       /* 传输块数（64 字节上限的分块断言） */
static int g_spi_no_done;      /* 1 = 永不置 TRANS_DONE */

/* ADC */
static const uint16_t *g_adc_script; /* 按通道号的样本 */
static int g_adc_script_n;
static uint16_t g_adc_last;
static int g_adc_no_done;      /* 1 = 永不置 ADC1_DONE */

/* ── 模型辅助 ─────────────────────────────────────────────────────────────── */
static void i2c_log_put(char tag, uint8_t v) {
  if (g_i2c_nlog < (int)sizeof(g_i2c_log) - 1) {
    g_i2c_log[g_i2c_nlog] = tag;
    g_i2c_log_val[g_i2c_nlog] = v;
    g_i2c_nlog++;
    g_i2c_log[g_i2c_nlog] = '\0';
  }
}

static void i2c_model_reset(void) {
  ZL_I2C0->SR &= ~I2C_SR_ARB_LOST; /* 注入的仲裁丢失不能留到下一笔 */
  g_i2c_nlog = 0;
  g_i2c_log[0] = '\0';
  g_i2c_txq_head = 0;
  g_i2c_txq_n = 0;
  g_i2c_rxq_n = 0;
  g_i2c_ptr = 0;
  g_i2c_first_data = 0;
  g_i2c_bus_stuck = 0;
  g_i2c_hw_timeout = 0;
  g_i2c_arb_lost = 0;
  g_i2c_nack_data = 0;
  g_i2c_no_progress = 0;
  g_i2c_stall_mid = 0;
  g_i2c_rx_short = 0;
  g_i2c_tx_not_drained = 0;
  g_i2c_rx_ovf = 0;
  g_i2c_cmd_runs = 0;
}

static void i2c_set_counts(void) {
  uint32_t sr = ZL_I2C0->SR;
  sr &= ~((0x3Fu << I2C_SR_TXFIFO_CNT_SHIFT) | (0x3Fu << I2C_SR_RXFIFO_CNT_SHIFT));
  sr |= ((uint32_t)g_i2c_txq_n & 0x3Fu) << I2C_SR_TXFIFO_CNT_SHIFT;
  sr |= ((uint32_t)g_i2c_rxq_n & 0x3Fu) << I2C_SR_RXFIFO_CNT_SHIFT;
  ZL_I2C0->SR = sr;
}

static uint8_t i2c_pop_tx(void) {
  uint8_t v = g_i2c_txq[g_i2c_txq_head % (int)sizeof(g_i2c_txq)];
  g_i2c_txq_head++;
  if (g_i2c_txq_n > 0) {
    g_i2c_txq_n--;
  }
  return v;
}

static void i2c_push_rx(uint8_t v) {
  if (g_i2c_rxq_n < (int)sizeof(g_i2c_rxq)) {
    g_i2c_rxq[g_i2c_rxq_n++] = v;
  }
}

/* 执行命令表（在**读 INT_RAW** 的那一点上被调用；语义照 esp-idf 的
 * `i2c_master_cmd_begin_static()` + `i2c_ll_master_get_event()` 的顺序）。 */
static void i2c_run_commands(void) {
  if ((ZL_I2C0->CTR & I2C_CTR_TRANS_START) == 0u) {
    return;
  }
  ZL_I2C0->CTR &= ~I2C_CTR_TRANS_START;
  ZL_I2C0->INT_RAW &= ~(ZL_I2C0->INT_CLR & I2C_INT_CLR_ALL);
  ZL_I2C0->INT_CLR = 0u;
  g_i2c_cmd_runs++;
  if (g_i2c_bus_stuck) {
    ZL_I2C0->INT_RAW |= I2C_INT_TIME_OUT;
    i2c_set_counts();
    return;
  }
  if (g_i2c_hw_timeout) {
    ZL_I2C0->INT_RAW |= I2C_INT_TIME_OUT;
    i2c_set_counts();
    return;
  }
  if (g_i2c_arb_lost) {
    ZL_I2C0->SR |= I2C_SR_ARB_LOST;
    ZL_I2C0->INT_RAW |= I2C_INT_ARB_LOST;
    i2c_set_counts();
    return;
  }
  if (g_i2c_no_progress) {
    i2c_set_counts();
    return; /* 一个字节都不取、没有任何事件 ⇒ 驱动只能走软件守卫 */
  }
  {
    int active = 0;
    int expect_addr = 0;
    int stalled = 0;
    for (uint32_t i = 0; i < 8u && stalled == 0; i++) {
      uint32_t cmd = ((volatile uint32_t *)&ZL_I2C0->COMD0)[i];
      uint32_t op = (cmd >> 11) & 0x7u;
      uint32_t n = cmd & 0xFFu;
      uint32_t ack_val = (cmd >> 10) & 1u;
      if (op == 4u) { /* END */
        break;
      }
      if (op == 6u) { /* RESTART */
        i2c_log_put(active ? 'R' : 'S', 0u);
        active = 1;
        expect_addr = 1;
        continue;
      }
      if (op == 2u) { /* STOP */
        i2c_log_put('P', 0u);
        ZL_I2C0->SR &= ~I2C_SR_BUS_BUSY;
        active = 0;
        expect_addr = 0;
        continue;
      }
      if (op == 1u) { /* WRITE */
        for (uint32_t k = 0; k < n; k++) {
          uint8_t b = i2c_pop_tx();
          if (expect_addr != 0) {
            expect_addr = 0;
            uint8_t addr7 = (uint8_t)(b >> 1);
            int rd = (b & 1u) != 0u;
            i2c_log_put('A', b);
            if (g_i2c_present == 0 || addr7 != g_i2c_addr7) {
              ZL_I2C0->INT_RAW |= I2C_INT_NACK; /* 地址阶段 NACK */
              i2c_set_counts();
              stalled = 1;
              break;
            }
            if (g_i2c_stall_mid) {
              i2c_set_counts();
              stalled = 1;
              break;
            }
            g_i2c_first_data = (rd == 0) ? 1 : 0;
          } else {
            i2c_log_put('W', b);
            if (g_i2c_nack_data) {
              ZL_I2C0->INT_RAW |= I2C_INT_NACK; /* 数据阶段 NACK */
              i2c_set_counts();
              stalled = 1;
              break;
            }
            if (g_i2c_first_data) {
              g_i2c_ptr = b;
              g_i2c_first_data = 0;
            } else {
              g_i2c_mem[g_i2c_ptr] = b;
              g_i2c_ptr = (uint8_t)(g_i2c_ptr + 1u);
            }
          }
          i2c_set_counts();
        }
        continue;
      }
      if (op == 3u) { /* READ */
        uint32_t want = n;
        if (g_i2c_rx_short && want > 0u) {
          want -= 1u; /* 注入"读回的字节数不对" */
        }
        for (uint32_t k = 0; k < want; k++) {
          uint8_t b = g_i2c_mem[g_i2c_ptr];
          g_i2c_ptr = (uint8_t)(g_i2c_ptr + 1u);
          i2c_push_rx(b);
          i2c_log_put('r', b);
        }
        (void)ack_val; /* 最后一字节的 ACK/NACK 值：从机模型不需要它 */
        i2c_set_counts();
        continue;
      }
      /* 其它操作码：模型不认识 ⇒ 什么都不做（驱动不会发） */
    }
    if (stalled != 0) {
      return;
    }
    if (g_i2c_rx_ovf) {
      ZL_I2C0->INT_RAW |= (1u << 2); /* RXFIFO_OVF */
    }
    if (g_i2c_tx_not_drained) {
      g_i2c_txq_n = 1; /* 故意留一个字节：驱动必须判 timeout-txe */
      i2c_set_counts();
    }
    ZL_I2C0->INT_RAW |= I2C_INT_TRANS_COMPLETE;
    i2c_set_counts();
  }
}

/* SPI 传输（在**读 DMA_INT_RAW** 的那一点上被调用） */
static void spi_run_block(void) {
  if ((ZL_SPI2->CMD & SPI_CMD_USR) == 0u) {
    return;
  }
  ZL_SPI2->CMD &= ~SPI_CMD_USR;
  uint32_t bitlen = (ZL_SPI2->MS_DLEN & 0x3FFFFu) + 1u;
  uint32_t n = bitlen / 8u;
  if (n > 64u) {
    n = 64u;
  }
  uint32_t words = (n + 3u) / 4u;
  for (uint32_t wi = 0; wi < words; wi++) {
    uint32_t word = ((volatile uint32_t *)&ZL_SPI2->W0)[wi];
    for (uint32_t b = 0; b < 4u; b++) {
      uint32_t i = wi * 4u + b;
      if (i >= n) {
        break;
      }
      if (g_spi_ntx < (int)sizeof(g_spi_tx)) {
        g_spi_tx[g_spi_ntx++] = (uint8_t)((word >> (b * 8u)) & 0xFFu);
      }
    }
  }
  if ((ZL_SPI2->USER & SPI_USER_MISO) != 0u) {
    for (uint32_t wi = 0; wi < words; wi++) {
      uint32_t word = 0u;
      for (uint32_t b = 0; b < 4u; b++) {
        uint32_t i = wi * 4u + b;
        if (i >= n) {
          break;
        }
        uint8_t v = 0xFFu;
        if (g_spi_miso != NULL && g_spi_miso_n > 0) {
          v = g_spi_miso[g_spi_miso_p % g_spi_miso_n];
          g_spi_miso_p++;
        }
        word |= (uint32_t)v << (b * 8u);
      }
      ((volatile uint32_t *)&ZL_SPI2->W0)[wi] = word;
    }
  }
  g_spi_blocks++;
  if (g_spi_no_done == 0) {
    ZL_SPI2->DMA_INT_RAW |= SPI_TRANS_DONE;
  }
}

/* ADC 转换（在**读 INT_RAW** 的那一点上被调用） */
static void adc_run_conversion(void) {
  if ((ZL_APB_SARADC->INT_CLR & ADC1_DONE) != 0u) {
    ZL_APB_SARADC->INT_RAW &= ~ADC1_DONE;
    ZL_APB_SARADC->INT_CLR = 0u;
  }
  if ((ZL_APB_SARADC->ONETIME_SAMPLE & ADC_ONETIME_START) == 0u) {
    return;
  }
  ZL_APB_SARADC->ONETIME_SAMPLE &= ~ADC_ONETIME_START;
  if (g_adc_no_done) {
    return;
  }
  uint32_t ch = (ZL_APB_SARADC->ONETIME_SAMPLE >> 25) & 0xFu;
  uint16_t v = 0xABCu;
  if (g_adc_script != NULL && (int)ch < g_adc_script_n) {
    v = g_adc_script[ch];
  }
  g_adc_last = v;
  ZL_APB_SARADC->SAR1DATA_STATUS = (uint32_t)v;
  ZL_APB_SARADC->INT_RAW |= ADC1_DONE;
}

/* ── 芯片包的寄存器读写入口（见 drivers.h 的说明）──────────────────────────────
 * 这两个宏必须在 `#include "registers.c"` **之前**定义：芯片包里所有"需要模型参与"的
 * 读写点都展开成 `sim_read/sim_write`。 */
static uint32_t sim_read(volatile uint32_t *p);
static void sim_write(volatile uint32_t *p, uint32_t v);
#define ZL_C3_RD32(p) sim_read((volatile uint32_t *)(p))
#define ZL_C3_WR32(p, v) sim_write((volatile uint32_t *)(p), (uint32_t)(v))

/* 真实现（一行未改）——放在两个入口宏之后就位。
 * `ZL_CHIP_HOST_TEST` 只关掉两处 RISC-V 的 `csrci/csrsi`（宿主编不了），别的一行不动。 */
#define ZL_CHIP_HOST_TEST 1
#include "registers.c"

/* ── 运行时那三个符号（真机档由 zl_rt_bare.c 提供）── */
volatile u32 zl_tick_ms;
void zl_tick_isr(void) { zl_tick_ms++; }

void zl_panic(const char *msg) {
  snprintf(g_panic_msg, sizeof(g_panic_msg), "%s", msg != NULL ? msg : "(null)");
  g_panic_caught = 1;
  longjmp(g_panic_env, 1);
}

/* ── 读写入口的实现（在 registers.c 之后定义，函数原型已在上面声明）── */
static uint32_t systimer_hi(void) { return (uint32_t)((g_ticks >> 32) & 0xFFFFFu); }
static uint32_t systimer_lo(void) { return (uint32_t)(g_ticks & 0xFFFFFFFFu); }

static uint32_t sim_read(volatile uint32_t *p) {
  if (p == &ZL_SYSTIMER->UNIT0_OP) {
    if ((*p & SYSTIMER_OP_UPDATE) != 0u) {
      *p = (*p & ~SYSTIMER_OP_UPDATE) | SYSTIMER_OP_VALUE_VALID;
      g_systimer_valid = 1;
    }
    return *p;
  }
  if (p == &ZL_SYSTIMER->UNIT0_VALUE_HI) {
    return systimer_hi();
  }
  if (p == &ZL_SYSTIMER->UNIT0_VALUE_LO) {
    /* 每次读低 32 位就前进 step 个 tick（"计数器在走"的模型） */
    g_ticks = (g_ticks + (uint64_t)g_tick_step) & 0xFFFFFFFFFFFFull;
    return systimer_lo();
  }
  if (p == &ZL_I2C0->INT_RAW) {
    i2c_run_commands();
    return *p;
  }
  if (p == &ZL_I2C0->DATA) {
    uint32_t v = 0u;
    if (g_i2c_rxq_n > 0) {
      v = g_i2c_rxq[0];
      for (int i = 1; i < g_i2c_rxq_n; i++) {
        g_i2c_rxq[i - 1] = g_i2c_rxq[i];
      }
      g_i2c_rxq_n--;
      i2c_set_counts();
    }
    return v;
  }
  if (p == &ZL_SPI2->CMD) {
    if ((*p & SPI_CMD_UPDATE) != 0u) {
      *p &= ~SPI_CMD_UPDATE; /* 自清位：配置已生效 */
    }
    return *p;
  }
  if (p == &ZL_SPI2->DMA_INT_RAW) {
    spi_run_block();
    return *p;
  }
  if (p == &ZL_APB_SARADC->INT_RAW) {
    adc_run_conversion();
    return *p;
  }
  return *p;
}

static void sim_write(volatile uint32_t *p, uint32_t v) {
  if (p == &ZL_GPIO->OUT_W1TS) {
    ZL_GPIO->OUT |= v; /* W1TS：写 1 置位（寄存器本身不保存值） */
    return;
  }
  if (p == &ZL_GPIO->OUT_W1TC) {
    ZL_GPIO->OUT &= ~v;
    return;
  }
  if (p == &ZL_GPIO->ENABLE_W1TS) {
    ZL_GPIO->ENABLE |= v;
    return;
  }
  if (p == &ZL_GPIO->ENABLE_W1TC) {
    ZL_GPIO->ENABLE &= ~v;
    return;
  }
  if (p == &ZL_SYSTIMER->UNIT0_LOAD) {
    if ((v & 1u) != 0u) {
      g_ticks = 0u;
    }
    *p = v;
    return;
  }
  if (p == &ZL_I2C0->CTR) {
    if ((v & I2C_CTR_FSM_RST) != 0u) {
      v &= ~I2C_CTR_FSM_RST; /* 自清位 */
      if (g_i2c_bus_stuck == 0) {
        ZL_I2C0->SR &= ~I2C_SR_BUS_BUSY;
      }
    }
    *p = v;
    return;
  }
  if (p == &ZL_I2C0->FIFO_CONF) {
    if ((v & I2C_FIFO_TX_RST) != 0u) {
      g_i2c_txq_head = 0;
      g_i2c_txq_n = 0;
    }
    if ((v & I2C_FIFO_RX_RST) != 0u) {
      g_i2c_rxq_n = 0;
    }
    *p = v & ~(I2C_FIFO_TX_RST | I2C_FIFO_RX_RST); /* 两位自清 */
    i2c_set_counts();
    return;
  }
  if (p == &ZL_I2C0->INT_CLR) {
    ZL_I2C0->INT_RAW &= ~v; /* W1C */
    return;
  }
  if (p == &ZL_APB_SARADC->INT_CLR) {
    ZL_APB_SARADC->INT_RAW &= ~v; /* W1C */
    return;
  }
  if (p == &ZL_I2C0->DATA) {
    if (g_i2c_txq_n < (int)sizeof(g_i2c_txq)) {
      g_i2c_txq[(g_i2c_txq_head + g_i2c_txq_n) % (int)sizeof(g_i2c_txq)] =
          (uint8_t)(v & 0xFFu);
      g_i2c_txq_n++;
    }
    i2c_set_counts();
    return;
  }
  if (p == &ZL_SPI2->CMD) {
    if ((v & SPI_CMD_UPDATE) != 0u) {
      v &= ~SPI_CMD_UPDATE; /* 自清：配置立刻生效 */
    }
    *p = v;
    return;
  }
  if (p == &ZL_SPI2->DMA_INT_CLR) {
    ZL_SPI2->DMA_INT_RAW &= ~v; /* W1C */
    return;
  }
  *p = v;
}

/* ══ 夹具辅助 ═══════════════════════════════════════════════════════════════ */
static uint32_t io_mux_of(uint32_t gpio) {
  return ((volatile uint32_t *)&ZL_IO_MUX->GPIO0)[gpio];
}
static uint32_t func_out_sel(uint32_t gpio) {
  return ((volatile uint32_t *)&ZL_GPIO->FUNC0_OUT_SEL_CFG)[gpio];
}
static uint32_t func_in_sel(uint32_t sig) {
  return ((volatile uint32_t *)&ZL_GPIO->FUNC0_IN_SEL_CFG)[sig];
}
static uint32_t pin_cfg(uint32_t gpio) { return ((volatile uint32_t *)&ZL_GPIO->PIN0)[gpio]; }
static int gpio_out_enabled(uint32_t gpio) { return (int)((ZL_GPIO->ENABLE >> gpio) & 1u); }
static uint32_t gpio_out_level(uint32_t gpio) { return (ZL_GPIO->OUT >> gpio) & 1u; }

/* 期望某段代码 panic，且消息里含 `needle` */
#define EXPECT_PANIC(name, needle, stmt)                                                          \
  do {                                                                                            \
    g_panic_caught = 0;                                                                           \
    g_panic_msg[0] = '\0';                                                                        \
    if (setjmp(g_panic_env) == 0) {                                                               \
      stmt;                                                                                       \
      printf("  (没有停机，消息为空)\n");                                                          \
      CHECK(name, 0);                                                                             \
    } else {                                                                                      \
      printf("  panic: %s\n", g_panic_msg);                                                       \
      CHECK(name, strstr(g_panic_msg, needle) != NULL);                                           \
    }                                                                                             \
  } while (0)

/* 复位假机器：清假 MMIO（再按 SVD 的复位值填几个"驱动会读改写"的寄存器） */
static void sim_reset_machine(void) {
  memset(g_mmio, 0, sizeof(g_mmio));
  /* FUNC%s_OUT_SEL_CFG 的复位值 0x80（SVD resetValue 0x00000080 = SIG_GPIO_OUT_IDX） */
  for (uint32_t i = 0; i < 26u; i++) {
    ((volatile uint32_t *)&ZL_GPIO->FUNC0_OUT_SEL_CFG)[i] = 0x80u;
  }
  /* I2C 的复位值（SVD：CTR 0x20B / FIFO_CONF 0x408B / SR 0xC000 / CLK_CONF 0x200000） */
  ZL_I2C0->CTR = 0x20Bu;
  ZL_I2C0->FIFO_CONF = 0x408Bu;
  ZL_I2C0->SR = 0xC000u;
  ZL_I2C0->CLK_CONF = 0x200000u;
  g_ticks = 0u;
  g_tick_step = 16u;
  g_systimer_valid = 0;
  g_i2c_present = 1;
  g_i2c_addr7 = 0x50u;
  memset(g_i2c_mem, 0, sizeof(g_i2c_mem));
  g_i2c_mem[0x05] = 0x55u;
  g_i2c_mem[0x06] = 0x66u;
  g_i2c_mem[0x07] = 0x77u;
  i2c_model_reset();
  g_spi_miso = NULL;
  g_spi_miso_n = 0;
  g_spi_miso_p = 0;
  g_spi_ntx = 0;
  g_spi_blocks = 0;
  g_spi_no_done = 0;
  g_adc_script = NULL;
  g_adc_script_n = 0;
  g_adc_last = 0;
  g_adc_no_done = 0;
}

/* ══ main ═══════════════════════════════════════════════════════════════════ */
int main(void) {
  sim_reset_machine();

  /* ══ 0. 引脚约定（纯函数；配对表是本包自己的约定，见 drivers.h）════════════ */
  {
    int sda = -1;
    int mosi = -1;
    int miso = -1;
    CHECK("pin/GPIO0..15 在端口 A", zl_c3_gpio_of(0u, 15u) == 15);
    CHECK("pin/GPIO16..21 在端口 B", zl_c3_gpio_of(1u, 5u) == 21);
    CHECK("pin/端口 B 的 bit6 不存在", zl_c3_gpio_of(1u, 6u) == -1);
    CHECK("pin/端口 C 不存在", zl_c3_gpio_of(2u, 0u) == -1);
    CHECK("reserved/GPIO11 = VDD_SPI", zl_c3_pin_reserved(11) == 1);
    CHECK("reserved/GPIO12..17 = 片内 Flash", zl_c3_pin_reserved(12) == 1 &&
                                                 zl_c3_pin_reserved(17) == 1);
    CHECK("reserved/GPIO18/19 = USB", zl_c3_pin_reserved(18) == 1 &&
                                           zl_c3_pin_reserved(19) == 1);
    CHECK("reserved/GPIO10 可用", zl_c3_pin_reserved(10) == 0);
    CHECK("i2c 配对/SCL=4 ⇒ SDA=5", zl_c3_i2c_pins(4, &sda) == 1 && sda == 5);
    CHECK("i2c 配对/SCL=3（奇数）⇒ 无效", zl_c3_i2c_pins(3, &sda) == 0);
    CHECK("i2c 配对/SCL=10 ⇒ SDA=11 是保留脚", zl_c3_i2c_pins(10, &sda) == 0);
    CHECK("i2c 配对/SCL=20 ⇒ SDA=21", zl_c3_i2c_pins(20, &sda) == 1 && sda == 21);
    CHECK("spi 配对/SCK=6 ⇒ MOSI=7 MISO=8",
          zl_c3_spi_pins(6, &mosi, &miso) == 1 && mosi == 7 && miso == 8);
    CHECK("spi 配对/SCK=10 ⇒ MISO=12 保留 ⇒ 无效", zl_c3_spi_pins(10, &mosi, &miso) == 0);
    CHECK("spi 配对/SCK=20 ⇒ 22 越界 ⇒ 无效", zl_c3_spi_pins(20, &mosi, &miso) == 0);
    CHECK("adc/GPIO4 = ADC1_CH4", zl_c3_adc_channel(4) == 4);
    CHECK("adc/GPIO5 = ADC2（本包不实现）", zl_c3_adc_channel(5) == -1);
  }

  /* ══ 1. 微秒时基（SYSTIMER 16 MHz）═════════════════════════════════════════ */
  {
    sim_reset_machine();
    g_ticks = 0u;
    /* ① 计数器不走 ⇒ us_now / delay_us 必须点名停机（且**不能**把"已验证"标记设上）。
     * 这条必须排在所有 us_now 之前：验证只做一次（忙着等里每次 3 次读太贵）。 */
    {
      g_tick_step = 0u;
      EXPECT_PANIC("us/计数器不计数就停机", "计数器没有在计数", zl_chip_us_now());
      EXPECT_PANIC("delay/计数器不计数就停机", "计数器没有在计数", zl_delay_us(10u));
      g_tick_step = 16u;
      g_ticks = 0u;
    }
    {
      uint32_t us = zl_chip_us_now();
      printf("  us_now(ticks=0) = %u（假计数现在 %llu）\n", us,
             (unsigned long long)g_ticks);
      /* 精确对账：µs == 真计数 / 16（模型在**返回之前**前进，所以读到的就是 g_ticks） */
      CHECK("us/起点附近（3 次读 × 16 tick = 3µs）", us <= 4u);
      CHECK("us/µs == ticks/16（用假计数的真值对账）",
            (uint64_t)us == g_ticks / 16u);
    }
    {
      g_ticks = 16000ull * 1234ull;
      uint32_t us = zl_chip_us_now();
      printf("  us_now(ticks=16000*1234) = %u\n", us);
      CHECK("us/1234ms 档的µs值", (uint64_t)us == g_ticks / 16u &&
                                       us >= 1234000u && us <= 1234010u);
    }
    {
      uint32_t a = zl_chip_us_now();
      uint32_t b = zl_chip_us_now();
      printf("  连续两次 us_now：%u → %u（差 %u；每次 1 次读 × 16 tick = 1µs）\n", a, b,
             b - a);
      CHECK("us/两次读的差 == 1µs（计数器在走）", b - a == 1u);
    }
    {
      /* 高 20 位：只有低 4 位进 µs 计数（2^36 tick 处正好是 2^32 µs 的回绕点） */
      g_ticks = (16ull << 32); /* hi = 16, lo = 0 */
      uint32_t us = zl_chip_us_now();
      printf("  us_now(hi=16,lo=0) = %u（= (16&0xF)<<28 | lo>>4）\n", us);
      CHECK("us/µs 取模 2^32（hi 的高位不进 µs、也没有 64 位除法）",
            us == (((uint32_t)((16u & 0xFu) << 28)) |
                   ((uint32_t)(g_ticks & 0xFFFFFFFFull) >> 4)));
    }
    {
      g_ticks = 0u;
      zl_delay_us(1000u);
      printf("  delay_us(1000) 前进 %llu tick（期望 >= 16000）\n", (unsigned long long)g_ticks);
      CHECK("delay/1000us 至少 16000 tick", g_ticks >= 16000ull);
      {
        uint64_t before = g_ticks;
        zl_delay_us(0u);
        CHECK("delay/0us 不前进", g_ticks == before);
      }
      {
        uint64_t before = g_ticks;
        zl_delay_us(2500u);
        printf("  delay_us(2500) 前进 %llu tick（期望 >= 40000，分块 3 次）\n",
               (unsigned long long)(g_ticks - before));
        CHECK("delay/2500us 分块后至少 40000 tick", (g_ticks - before) >= 40000ull);
      }
    }
    /* 纯函数的边界：µs = 低 32 位（取模） */
    CHECK("us/纯函数 (hi=0,lo=15) ⇒ 0", zl_c3_systimer_us(0u, 15u) == 0u);
    CHECK("us/纯函数 (hi=0,lo=16) ⇒ 1", zl_c3_systimer_us(0u, 16u) == 1u);
    CHECK("us/纯函数 (hi=1,lo=0) ⇒ 2^28",
          zl_c3_systimer_us(1u, 0u) == (1u << 28));
    CHECK("us/纯函数 (hi=16,lo=0) ⇒ 0（2^32 µs 回绕）", zl_c3_systimer_us(16u, 0u) == 0u);
  }

  /* ══ 2. I2C：初始化寄存器（逐寄存器）════════════════════════════════════════ */
  {
    sim_reset_machine();
    /* 没 init 就传数据 ⇒ 具名 not-init */
    {
      uint8_t one = 0x5Au;
      int rc = zl_i2c_write_pin(0u, 4u, 0x50u, &one, 1u);
      printf("  未初始化 write rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/未初始化 ⇒ not-init", rc == ZL_I2C_ERR_NOT_INIT);
    }
    /* 不是总线脚（奇数号 / 保留脚）⇒ no-bus */
    {
      uint8_t one = 0x5Au;
      CHECK("i2c/奇数号 SCL ⇒ no-bus",
            zl_i2c_write_pin(0u, 3u, 0x50u, &one, 1u) == ZL_I2C_ERR_NO_BUS);
      CHECK("i2c/GPIO12（Flash 脚）⇒ no-bus",
            zl_i2c_write_pin(0u, 12u, 0x50u, &one, 1u) == ZL_I2C_ERR_NO_BUS);
    }
    zl_i2c_init_pin(0u, 4u, 100000u); /* SCL=GPIO4, SDA=GPIO5 */
    printf("  I2C CTR=0x%08X CLK_CONF=0x%08X LOW=%u HIGH=0x%08X TO=0x%X\n", ZL_I2C0->CTR,
           ZL_I2C0->CLK_CONF, ZL_I2C0->SCL_LOW_PERIOD, ZL_I2C0->SCL_HIGH_PERIOD, ZL_I2C0->TO);
    CHECK("i2c/CTR = ms_mode|clk_en|force_out|arb_en（外加 CONF_UPGATE 锁存）",
          (ZL_I2C0->CTR & ~(1u << 11)) == (I2C_CTR_MS_MODE | I2C_CTR_CLK_EN |
                                           I2C_CTR_SDA_FORCE_OUT | I2C_CTR_SCL_FORCE_OUT |
                                           I2C_CTR_ARB_EN) &&
              (ZL_I2C0->CTR & (1u << 11)) != 0u);
    CHECK("i2c/CLK_CONF = XTAL 源 + 控制器时钟 + 分频 0",
          (ZL_I2C0->CLK_CONF >> 20) == 2u && (ZL_I2C0->CLK_CONF & 0xFFu) == 0u);
    CHECK("i2c/SCL_LOW_PERIOD = 199（100kHz@40MHz 的 half=200，减一）",
          ZL_I2C0->SCL_LOW_PERIOD == 199u);
    CHECK("i2c/SCL_HIGH = 102、WAIT_HIGH = 98（厂商式子：half/2-2）",
          (ZL_I2C0->SCL_HIGH_PERIOD & 0x1FFu) == 102u &&
              ((ZL_I2C0->SCL_HIGH_PERIOD >> 9) & 0x7Fu) == 98u);
    CHECK("i2c/SDA_HOLD=49 SDA_SAMPLE=99（half/4-1、half/2-1）",
          ZL_I2C0->SDA_HOLD == 49u && ZL_I2C0->SDA_SAMPLE == 99u);
    CHECK("i2c/START/RSTART/STOP 的 setup/hold = 199",
          ZL_I2C0->SCL_START_HOLD == 199u && ZL_I2C0->SCL_RSTART_SETUP == 199u &&
              ZL_I2C0->SCL_STOP_HOLD == 199u && ZL_I2C0->SCL_STOP_SETUP == 199u);
    CHECK("i2c/TO = 11|EN（floor(log2(5*200))+2）",
          ZL_I2C0->TO == (11u | (1u << 5)));
    CHECK("i2c/IO_MUX GPIO4：MCU_SEL=1 + 上拉 + 输入使能",
          (io_mux_of(4) & 0x7u) == 1u && (io_mux_of(4) & FUN_PU) != 0u &&
              (io_mux_of(4) & FUN_IE) != 0u && (io_mux_of(4) & FUN_PD) == 0u);
    CHECK("i2c/IO_MUX GPIO5 同上（SDA = SCL+1）",
          (io_mux_of(5) & 0x7u) == 1u && (io_mux_of(5) & FUN_PU) != 0u);
    CHECK("i2c/GPIO4/5 配成开漏（PINn.PAD_DRIVER=1）",
          (pin_cfg(4) & PIN_PAD_DRIVER) != 0u && (pin_cfg(5) & PIN_PAD_DRIVER) != 0u);
    CHECK("i2c/GPIO4/5 输出使能打开", gpio_out_enabled(4) == 1 && gpio_out_enabled(5) == 1);
    CHECK("i2c/矩阵输出：FUNC4=I2CEXT0_SCL_OUT_IDX(53)", func_out_sel(4) == 53u);
    CHECK("i2c/矩阵输出：FUNC5=I2CEXT0_SDA_OUT_IDX(54)", func_out_sel(5) == 54u);
    CHECK("i2c/矩阵输入：FUNC53=I2CEXT0_SCL_IN_IDX ⇒ GPIO4", func_in_sel(53) == 4u);
    CHECK("i2c/矩阵输入：FUNC54=I2CEXT0_SDA_IN_IDX ⇒ GPIO5", func_in_sel(54) == 5u);
    CHECK("i2c/外设时钟门 I2C_EXT0（PERIP_CLK_EN0 bit7）",
          (ZL_SYSTEM->PERIP_CLK_EN0 & (1u << 7)) != 0u);
    CHECK("i2c/FIFO 模式（NONFIFO_EN=0）", (ZL_I2C0->FIFO_CONF & I2C_FIFO_NONFIFO_EN) == 0u);

    EXPECT_PANIC("i2c/500kHz 点名停机", "频率不可表示", zl_i2c_init_pin(0u, 4u, 500000u));
    EXPECT_PANIC("i2c/1kHz 点名停机", "频率不可表示", zl_i2c_init_pin(0u, 4u, 1000u));
    EXPECT_PANIC("i2c/保留脚点名停机", "不是本包实现的 I2C 总线脚",
                 zl_i2c_init_pin(0u, 12u, 100000u));
    /* 400kHz 快速模式：half=50 ⇒ low=49, high=27, wait=23, tout=9 */
    zl_i2c_init_pin(0u, 4u, 400000u);
    printf("  I2C@400k LOW=%u HIGH=%u WAIT=%u TO=%u\n", ZL_I2C0->SCL_LOW_PERIOD,
           ZL_I2C0->SCL_HIGH_PERIOD & 0x1FFu, (ZL_I2C0->SCL_HIGH_PERIOD >> 9) & 0x7Fu,
           ZL_I2C0->TO & 0x1Fu);
    CHECK("i2c/400kHz：LOW=49 HIGH=27 WAIT=23 TO=9",
          ZL_I2C0->SCL_LOW_PERIOD == 49u && (ZL_I2C0->SCL_HIGH_PERIOD & 0x1FFu) == 27u &&
              ((ZL_I2C0->SCL_HIGH_PERIOD >> 9) & 0x7Fu) == 23u && (ZL_I2C0->TO & 0x1Fu) == 9u);
    zl_i2c_init_pin(0u, 4u, 100000u); /* 后面的断言回到 100kHz */
  }

  /* ══ 3. I2C：逐字节事务（写 / 读 / 写-读 / 探测）════════════════════════════ */
  {
    sim_reset_machine();
    zl_i2c_init_pin(0u, 4u, 100000u);
    {
      static const uint8_t data[3] = {0x11u, 0x22u, 0x33u};
      i2c_model_reset();
      int rc = zl_i2c_write_pin(0u, 4u, 0x50u, data, 3u);
      printf("  write rc=%d log=%s\n", rc, g_i2c_log);
      CHECK("i2c/写事务：S A0 W W W P", rc == 0 && strcmp(g_i2c_log, "SAWWWP") == 0);
      CHECK("i2c/写事务逐字节 S=0xA0 数据 11 22 33",
            g_i2c_log_val[1] == 0xA0u && g_i2c_log_val[2] == 0x11u &&
                g_i2c_log_val[3] == 0x22u && g_i2c_log_val[4] == 0x33u);
      CHECK("i2c/写的数据落进器件寄存器组（字地址 = 第一个数据字节）",
            g_i2c_mem[0x11] == 0x22u && g_i2c_mem[0x12] == 0x33u);
      CHECK("i2c/一次事务只跑一次命令表", g_i2c_cmd_runs == 1);
      CHECK("i2c/完成后 TX FIFO 排空",
            ((ZL_I2C0->SR >> I2C_SR_TXFIFO_CNT_SHIFT) & 0x3Fu) == 0u);
    }
    {
      i2c_model_reset();
      g_i2c_ptr = 0x05u;
      uint8_t buf[2] = {0u, 0u};
      int rc = zl_i2c_read_pin(0u, 4u, 0x50u, buf, 2u);
      printf("  read rc=%d log=%s buf=%02X %02X\n", rc, g_i2c_log, buf[0], buf[1]);
      CHECK("i2c/读事务：S A1 r r P", rc == 0 && strcmp(g_i2c_log, "SArrP") == 0);
      CHECK("i2c/读回 0x55 0x66（器件内部指针连续读）", buf[0] == 0x55u && buf[1] == 0x66u);
    }
    {
      i2c_model_reset();
      g_i2c_ptr = 0x05u;
      static const uint8_t w[1] = {0x05u};
      uint8_t r[2] = {0u, 0u};
      int rc = zl_i2c_write_read_pin(0u, 4u, 0x50u, w, 1u, r, 2u);
      printf("  write_read rc=%d log=%s r=%02X %02X\n", rc, g_i2c_log, r[0], r[1]);
      CHECK("i2c/写-读：S A0 W R A1 r r P（重复起始）",
            rc == 0 && strcmp(g_i2c_log, "SAWRArrP") == 0);
      CHECK("i2c/写-读读回 0x55 0x66", r[0] == 0x55u && r[1] == 0x66u);
    }
    {
      i2c_model_reset();
      CHECK("i2c/probe 有器件 ⇒ 1", zl_i2c_probe_pin(0u, 4u, 0x50u) == 1);
      printf("  probe log=%s\n", g_i2c_log);
      CHECK("i2c/probe 的事务形状 S A0 P", strcmp(g_i2c_log, "SAP") == 0);
      i2c_model_reset();
      CHECK("i2c/probe 无器件 ⇒ 0（NACK 是正常答案）",
            zl_i2c_probe_pin(0u, 4u, 0x51u) == 0);
    }
    /* ── 错误路径（每条都要具名）── */
    {
      static const uint8_t one[1] = {0x00u};
      i2c_model_reset();
      int rc = zl_i2c_write_pin(0u, 4u, 0x51u, one, 1u);
      printf("  无应答 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/地址 NACK ⇒ nack-addr", rc == ZL_I2C_ERR_NACK_ADDR);
      CHECK("i2c/错误码有可读名", strcmp(zl_i2c_error_name(rc), "nack-addr") == 0);
    }
    {
      static const uint8_t two[2] = {0x05u, 0xFFu};
      i2c_model_reset();
      g_i2c_nack_data = 1;
      int rc = zl_i2c_write_pin(0u, 4u, 0x50u, two, 2u);
      printf("  数据 NACK rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/数据 NACK ⇒ nack-data", rc == ZL_I2C_ERR_NACK_DATA);
    }
    {
      static const uint8_t one[1] = {0x00u};
      i2c_model_reset();
      g_i2c_bus_stuck = 1;
      ZL_I2C0->SR |= I2C_SR_BUS_BUSY;
      int rc = zl_i2c_write_pin(0u, 4u, 0x50u, one, 1u);
      printf("  总线忙 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/总线忙（FSM 复位也落不下来）⇒ timeout-busy",
            rc == ZL_I2C_ERR_TIMEOUT_BUSY);
      zl_i2c_init_pin(0u, 4u, 100000u); /* 重新初始化，清掉 BUS_BUSY */
    }
    {
      static const uint8_t one[1] = {0x00u};
      i2c_model_reset();
      g_i2c_hw_timeout = 1;
      int rc = zl_i2c_write_pin(0u, 4u, 0x50u, one, 1u);
      printf("  硬件超时 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/硬件 TO 位 ⇒ timeout-busy", rc == ZL_I2C_ERR_TIMEOUT_BUSY);
    }
    {
      static const uint8_t one[1] = {0x00u};
      i2c_model_reset();
      g_i2c_arb_lost = 1;
      int rc = zl_i2c_write_pin(0u, 4u, 0x50u, one, 1u);
      printf("  仲裁丢失 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/仲裁丢失 ⇒ arbitration-lost", rc == ZL_I2C_ERR_ARLO);
    }
    {
      static const uint8_t one[1] = {0x00u};
      i2c_model_reset();
      g_i2c_no_progress = 1;
      int rc = zl_i2c_write_pin(0u, 4u, 0x50u, one, 1u);
      printf("  什么都没有发生 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/START 没起来 ⇒ timeout-start", rc == ZL_I2C_ERR_TIMEOUT_START);
    }
    {
      static const uint8_t one[1] = {0x00u};
      i2c_model_reset();
      g_i2c_stall_mid = 1;
      int rc = zl_i2c_write_pin(0u, 4u, 0x50u, one, 1u);
      printf("  事务起了头没结束 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/事务起了头 ⇒ timeout-btf", rc == ZL_I2C_ERR_TIMEOUT_BTF);
    }
    {
      i2c_model_reset();
      g_i2c_ptr = 0x05u;
      g_i2c_rx_short = 1;
      uint8_t buf[2] = {0u, 0u};
      int rc = zl_i2c_read_pin(0u, 4u, 0x50u, buf, 2u);
      printf("  读回字节数不对 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/读回字节数不对 ⇒ timeout-rxne", rc == ZL_I2C_ERR_TIMEOUT_RXNE);
    }
    {
      static const uint8_t one[1] = {0x00u};
      i2c_model_reset();
      g_i2c_tx_not_drained = 1;
      int rc = zl_i2c_write_pin(0u, 4u, 0x50u, one, 1u);
      printf("  TX 没排空 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/TX FIFO 没排空 ⇒ timeout-txe", rc == ZL_I2C_ERR_TIMEOUT_TXE);
    }
    {
      i2c_model_reset();
      g_i2c_rx_ovf = 1;
      uint8_t buf[1] = {0u};
      int rc = zl_i2c_read_pin(0u, 4u, 0x50u, buf, 1u);
      printf("  RX FIFO 溢出 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/RX FIFO 溢出 ⇒ overrun", rc == ZL_I2C_ERR_OVR);
    }
    {
      /* 超过硬件 FIFO 的写事务：**具名 overrun**，不静默截断 */
      uint8_t big[33];
      for (int i = 0; i < 33; i++) {
        big[i] = (uint8_t)i;
      }
      i2c_model_reset();
      int rc = zl_i2c_write_pin(0u, 4u, 0x50u, big, 33u);
      printf("  33 字节写 rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/超长写 ⇒ overrun", rc == ZL_I2C_ERR_OVR);
      i2c_model_reset();
      rc = zl_i2c_write_pin(0u, 4u, 0x50u, big, 31u);
      CHECK("i2c/31 字节写仍可执行（FIFO 32 - 1 个地址字节）", rc == 0);
    }
    {
      /* 超长写-读：1 地址 + 30 数据 + 1 读地址 = 32（FIFO 上限）⇒ 通过；31 就超了 */
      uint8_t w[31];
      uint8_t r[1] = {0u};
      for (int i = 0; i < 31; i++) {
        w[i] = (uint8_t)i;
      }
      i2c_model_reset();
      CHECK("i2c/写-读 30+1 字节在 FIFO 内",
            zl_i2c_write_read_pin(0u, 4u, 0x50u, w, 30u, r, 1u) == 0);
      i2c_model_reset();
      CHECK("i2c/写-读 31+1 字节超 FIFO ⇒ overrun",
            zl_i2c_write_read_pin(0u, 4u, 0x50u, w, 31u, r, 1u) == ZL_I2C_ERR_OVR);
    }
    {
      /* 探针抖动：错误码名全表非空、未知码 "?" */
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
      for (unsigned i = 0; i < sizeof(codes) / sizeof(codes[0]); i++) {
        const char *n = zl_i2c_error_name(codes[i]);
        if (n == NULL || n[0] == '\0' || strcmp(n, "?") == 0) {
          ok = 0;
        }
      }
      CHECK("i2c/16 个错误码都有可读名", ok == 1);
      CHECK("i2c/未知码 ⇒ \"?\"", strcmp(zl_i2c_error_name(-999), "?") == 0);
      CHECK("i2c/错误码名字与 F1 同一口径（arbitration-lost / overrun）",
            strcmp(zl_i2c_error_name(ZL_I2C_ERR_ARLO), "arbitration-lost") == 0 &&
                strcmp(zl_i2c_error_name(ZL_I2C_ERR_OVR), "overrun") == 0);
    }
  }

  /* ══ 4. SPI：初始化（时钟/模式）＋ 逐字节传输 ═══════════════════════════════ */
  {
    sim_reset_machine();
    /* 没 init ⇒ not-init */
    {
      uint8_t tx[1] = {0x9Fu};
      uint8_t rx[1] = {0u};
      CHECK("spi/未初始化 ⇒ not-init",
            zl_spi_transfer_pin(0u, 6u, tx, rx, 1u) == ZL_SPI_ERR_NOT_INIT);
      CHECK("spi/奇数号 SCK ⇒ no-bus",
            zl_spi_transfer_pin(0u, 7u, tx, rx, 1u) == ZL_SPI_ERR_NO_BUS);
    }
    zl_spi_init_pin(0u, 6u, 1000000u, ZL_SPI_MODE0, 0u); /* SCK=6 MOSI=7 MISO=8 */
    printf("  SPI CLOCK=0x%08X USER=0x%08X MISC=0x%08X CLK_GATE=0x%X\n", ZL_SPI2->CLOCK,
           ZL_SPI2->USER, ZL_SPI2->MISC, ZL_SPI2->CLK_GATE);
    {
      /* 40MHz/(pre*n)=1MHz ⇒ pre=8,n=5（穷举的最小误差）：CLKDIV_PRE=7、CLKCNT_N=4、
       * CLKCNT_H=ceil(5/2)-1=2、CLKCNT_L=4 */
      /* 厂商 `spi_ll_master_cal_clock()` 的平手规则：误差相同取**更大的 n**
       * ⇒ 40MHz/1MHz 的解是 pre=1、n=40（不是 pre=8/n=5），h = ceil(40/2) = 20 */
      uint32_t want = (0u << 18) | (39u << 12) | (19u << 6) | 39u;
      CHECK("spi/CLOCK = 1MHz@XTAL40M（pre=1 n=40 的平手解，含 h/l）", ZL_SPI2->CLOCK == want);
      CHECK("spi/实际 SCLK = 1MHz", zl_c3_spi_eff_hz(40000000u, ZL_SPI2->CLOCK) == 1000000u);
      CHECK("spi/CLK_GATE：CLK_EN|MST_CLK_ACTIVE|MST_CLK_SEL=0(XTAL)",
            ZL_SPI2->CLK_GATE == 0x3u);
      CHECK("spi/USER 全双工（DOUTDIN=1）+ USR_MOSI/USR_MISO",
            (ZL_SPI2->USER & 1u) != 0u);
      CHECK("spi/MISC 六路硬件 CS 全关（CS0..CS5_DIS=0x3F）",
            (ZL_SPI2->MISC & 0x3Fu) == 0x3Fu);
      CHECK("spi/mode0：CK_IDLE_EDGE=0 CK_OUT_EDGE=0",
            (ZL_SPI2->MISC & (1u << 29)) == 0u && (ZL_SPI2->USER & (1u << 9)) == 0u);
      CHECK("spi/矩阵输出：SCK(6)=FSPICLK_OUT_IDX(63)", func_out_sel(6) == 63u);
      CHECK("spi/矩阵输出：MOSI(7)=FSPID_OUT_IDX(65)", func_out_sel(7) == 65u);
      CHECK("spi/矩阵输入：FUNC64(FSPIQ_IN)=GPIO8", func_in_sel(64) == 8u);
      CHECK("spi/SCK/MOSI 输出使能打开", gpio_out_enabled(6) == 1 && gpio_out_enabled(7) == 1);
      CHECK("spi/MISO 不驱动（ENABLE 位 8 = 0）", gpio_out_enabled(8) == 0);
      CHECK("spi/MISO 输入使能（FUN_IE）", (io_mux_of(8) & FUN_IE) != 0u);
      CHECK("spi/外设时钟门 SPI2（PERIP_CLK_EN0 bit6）",
            (ZL_SYSTEM->PERIP_CLK_EN0 & (1u << 6)) != 0u);
    }
    EXPECT_PANIC("spi/模式 4 点名停机", "模式必须是 0..3",
                 zl_spi_init_pin(0u, 6u, 1000000u, 4u, 0u));
    EXPECT_PANIC("spi/1kHz 太低点名停机", "频率不可表示",
                 zl_spi_init_pin(0u, 6u, 1000u, 0u, 0u));
    EXPECT_PANIC("spi/30MHz 太高点名停机", "频率不可表示",
                 zl_spi_init_pin(0u, 6u, 30000000u, 0u, 0u));
    EXPECT_PANIC("spi/保留脚（SCK=10 ⇒ MISO=12）点名停机", "不是本包实现的 SPI 总线脚",
                 zl_spi_init_pin(0u, 10u, 1000000u, 0u, 0u));

    /* 模式 1/2/3 的两位 */
    zl_spi_init_pin(0u, 6u, 1000000u, ZL_SPI_MODE1, 0u);
    CHECK("spi/mode1：CK_IDLE_EDGE=0 CK_OUT_EDGE=1",
          (ZL_SPI2->MISC & (1u << 29)) == 0u && (ZL_SPI2->USER & (1u << 9)) != 0u);
    zl_spi_init_pin(0u, 6u, 1000000u, ZL_SPI_MODE2, 0u);
    CHECK("spi/mode2：CK_IDLE_EDGE=1 CK_OUT_EDGE=1",
          (ZL_SPI2->MISC & (1u << 29)) != 0u && (ZL_SPI2->USER & (1u << 9)) != 0u);
    zl_spi_init_pin(0u, 6u, 1000000u, ZL_SPI_MODE3, 0u);
    CHECK("spi/mode3：CK_IDLE_EDGE=1 CK_OUT_EDGE=0",
          (ZL_SPI2->MISC & (1u << 29)) != 0u && (ZL_SPI2->USER & (1u << 9)) == 0u);
    zl_spi_init_pin(0u, 6u, 1000000u, ZL_SPI_MODE0, 0u);

    /* ── 传输：MOSI 序列 + MISO 回读 ── */
    {
      static const uint8_t miso[3] = {0xDEu, 0xADu, 0xBEu};
      uint8_t tx[3] = {0x01u, 0x02u, 0x03u};
      uint8_t rx[3] = {0u, 0u, 0u};
      g_spi_miso = miso;
      g_spi_miso_n = 3;
      g_spi_miso_p = 0;
      g_spi_ntx = 0;
      g_spi_blocks = 0;
      int rc = zl_spi_transfer_pin(0u, 6u, tx, rx, 3u);
      printf("  MOSI=");
      for (int i = 0; i < g_spi_ntx; i++) {
        printf("%02X ", g_spi_tx[i]);
      }
      printf("MISO=%02X %02X %02X rc=%d blocks=%d\n", rx[0], rx[1], rx[2], rc, g_spi_blocks);
      CHECK("spi/MOSI 序列逐字节", rc == 0 && g_spi_ntx == 3 &&
                                       memcmp(g_spi_tx, tx, 3) == 0);
      CHECK("spi/MISO 回读", rx[0] == 0xDEu && rx[1] == 0xADu && rx[2] == 0xBEu);
      CHECK("spi/3 字节 = 1 块（≤64）", g_spi_blocks == 1);
      CHECK("spi/传输结束后 TRANS_DONE 被清",
            (ZL_SPI2->DMA_INT_RAW & SPI_TRANS_DONE) == 0u);
    }
    {
      /* 只写（rx = NULL）：MOSI 仍然发出去 */
      uint8_t tx[2] = {0x06u, 0x00u};
      g_spi_ntx = 0;
      g_spi_blocks = 0;
      int rc = zl_spi_write_pin(0u, 6u, tx, 2u);
      CHECK("spi/write 只发不收", rc == 0 && g_spi_ntx == 2 && g_spi_tx[0] == 0x06u);
    }
    {
      /* 128 字节 ⇒ 按 64 字节分两块（W0..W15 的硬件上限），MOSI 序列完整 */
      static uint8_t tx[128];
      static uint8_t rx[128];
      for (int i = 0; i < 128; i++) {
        tx[i] = (uint8_t)(0x40 + i);
      }
      memset(rx, 0, sizeof(rx));
      g_spi_ntx = 0;
      g_spi_blocks = 0;
      g_spi_miso = NULL;
      g_spi_miso_n = 0;
      int rc = zl_spi_transfer_pin(0u, 6u, tx, rx, 128u);
      printf("  128 字节传输：blocks=%d ntx=%d\n", g_spi_blocks, g_spi_ntx);
      CHECK("spi/128 字节分 2 块（64 字节硬件上限）", rc == 0 && g_spi_blocks == 2);
      CHECK("spi/分块后 MOSI 序列逐字节完整",
            g_spi_ntx == 128 && memcmp(g_spi_tx, tx, 128) == 0);
    }
    {
      /* 传输完成位不来 ⇒ 具名 timeout-bsy */
      uint8_t tx[1] = {0x00u};
      uint8_t rx[1] = {0u};
      g_spi_no_done = 1;
      int rc = zl_spi_transfer_pin(0u, 6u, tx, rx, 1u);
      g_spi_no_done = 0;
      printf("  TRANS_DONE 不来 rc=%d (%s)\n", rc, zl_spi_error_name(rc));
      CHECK("spi/TRANS_DONE 不来 ⇒ timeout-bsy", rc == ZL_SPI_ERR_TIMEOUT_BSY);
    }
    {
      /* 错误码名：全表非空 + 未知码 "?" */
      static const int codes[] = {ZL_SPI_OK,          ZL_SPI_ERR_NO_BUS,
                                  ZL_SPI_ERR_NOT_INIT, ZL_SPI_ERR_HZ,
                                  ZL_SPI_ERR_MODE,     ZL_SPI_ERR_TIMEOUT_TXE,
                                  ZL_SPI_ERR_TIMEOUT_RXNE, ZL_SPI_ERR_TIMEOUT_BSY,
                                  ZL_SPI_ERR_MODF,     ZL_SPI_ERR_OVR};
      int ok = 1;
      for (unsigned i = 0; i < sizeof(codes) / sizeof(codes[0]); i++) {
        const char *n = zl_spi_error_name(codes[i]);
        if (n == NULL || n[0] == '\0' || strcmp(n, "?") == 0) {
          ok = 0;
        }
      }
      CHECK("spi/10 个错误码都有可读名", ok == 1);
      CHECK("spi/未知码 ⇒ \"?\"", strcmp(zl_spi_error_name(-999), "?") == 0);
      CHECK("spi/timeout-bsy 的名字", strcmp(zl_spi_error_name(ZL_SPI_ERR_TIMEOUT_BSY),
                                             "timeout-bsy") == 0);
    }
  }

  /* ══ 5. ADC1：通道/衰减/启动/读结果 ═════════════════════════════════════════ */
  {
    static const uint16_t script[5] = {0x111u, 0x222u, 0x333u, 0x444u, 0x555u};
    sim_reset_machine();
    g_adc_script = script;
    g_adc_script_n = 5;
    zl_adc_init_pin(0u, 2u); /* GPIO2 = ADC1_CH2 */
    printf("  ADC CTRL=0x%08X FSM_WAIT=0x%X CLKM=0x%08X ONETIME=0x%08X\n", ZL_APB_SARADC->CTRL,
           ZL_APB_SARADC->FSM_WAIT, ZL_APB_SARADC->CLKM_CONF, ZL_APB_SARADC->ONETIME_SAMPLE);
    CHECK("adc/CTRL：SAR_CLK_GATED=1 + SAR_CLK_DIV=1 + XPD_SAR_FORCE=0（FSM 上电）",
          (ZL_APB_SARADC->CTRL & (1u << 6)) != 0u &&
              ((ZL_APB_SARADC->CTRL >> 7) & 0xFFu) == 1u &&
              ((ZL_APB_SARADC->CTRL >> 27) & 0x3u) == 0u);
    CHECK("adc/FSM_WAIT = standby 100 | rstb 8 | xpd 5",
          ((ZL_APB_SARADC->FSM_WAIT >> 16) & 0xFFu) == 100u &&
              ((ZL_APB_SARADC->FSM_WAIT >> 8) & 0xFFu) == 8u &&
              (ZL_APB_SARADC->FSM_WAIT & 0xFFu) == 5u);
    CHECK("adc/CLKM_CONF：clk_sel=2(APB) + CLK_EN + div_num=15",
          ((ZL_APB_SARADC->CLKM_CONF >> 21) & 0x3u) == 2u &&
              (ZL_APB_SARADC->CLKM_CONF & (1u << 20)) != 0u &&
              (ZL_APB_SARADC->CLKM_CONF & 0xFFu) == 15u);
    CHECK("adc/衰减 12dB（ONETIME_ATTEN = 3）",
          ((ZL_APB_SARADC->ONETIME_SAMPLE >> 23) & 0x3u) == 3u);
    CHECK("adc/IO_MUX GPIO2：MCU_SEL=1、上下拉与输入缓冲都关",
          (io_mux_of(2) & 0x7u) == 1u && (io_mux_of(2) & (FUN_PU | FUN_PD | FUN_IE)) == 0u);
    CHECK("adc/GPIO2 不驱动（ENABLE 位 2 = 0）", gpio_out_enabled(2) == 0);
    CHECK("adc/外设时钟门 APB_SARADC（PERIP_CLK_EN0 bit28）",
          (ZL_SYSTEM->PERIP_CLK_EN0 & (1u << 28)) != 0u);
    {
      uint16_t v = zl_adc_read_pin(0u, 2u);
      printf("  ADC.Read(GPIO2) = 0x%03X（脚本 0x333）\n", v);
      CHECK("adc/单次转换读回脚本值 0x333", v == 0x333u);
      CHECK("adc/通道字段 = 2",
            ((ZL_APB_SARADC->ONETIME_SAMPLE >> 25) & 0xFu) == 2u);
      CHECK("adc/ADC1_ONETIME_SAMPLE 置起",
            (ZL_APB_SARADC->ONETIME_SAMPLE & (1u << 31)) != 0u);
      CHECK("adc/转换完成后 DONE 被清",
            (ZL_APB_SARADC->INT_RAW & ADC1_DONE) == 0u);
    }
    {
      uint16_t v = zl_adc_read_pin(0u, 4u);
      CHECK("adc/GPIO4 ⇒ 通道 4、样本 0x555", v == 0x555u &&
                                                ((ZL_APB_SARADC->ONETIME_SAMPLE >> 25) & 0xFu) ==
                                                    4u);
    }
    EXPECT_PANIC("adc/GPIO5（ADC2）点名停机", "没有 ADC1 通道", zl_adc_init_pin(0u, 5u));
    EXPECT_PANIC("adc/GPIO12 点名停机", "没有 ADC1 通道", zl_adc_read_pin(0u, 12u));
    {
      /* DONE 不来 ⇒ 点名停机（不返回假数据） */
      g_adc_no_done = 1;
      EXPECT_PANIC("adc/转换超时点名停机", "转换超时", zl_adc_read_pin(0u, 0u));
      g_adc_no_done = 0;
    }
    /* ── 扩展接口（2026-11-02）：可配分辨率（连续转换未实现 ⇒ 点名）── */
    {
      uint16_t v;
      zl_adc_init_pin_ex(0u, 2u, 8u, 0u); /* 12 位硬件 → 8 位：右移 4 */
      v = zl_adc_read_pin_ex(0u, 2u, 8u);
      printf("  ADC.Read8(GPIO2) = 0x%02X（脚本 0x333 >> 4 = 0x33）\n", v);
      CHECK("adc_ex/8 位读回 = 12 位原始码右移 4 位（0x333>>4 = 0x33）", v == 0x33u);
      zl_adc_init_pin_ex(0u, 2u, 12u, 0u);
      CHECK("adc_ex/12 位（满分辨率）读回原样 0x333", zl_adc_read_pin_ex(0u, 2u, 12u) == 0x333u);
      EXPECT_PANIC("adc_ex/分辨率 13 位超过硬件 ⇒ 点名停机", "分辨率超过硬件位数",
                   zl_adc_init_pin_ex(0u, 2u, 13u, 0u));
      EXPECT_PANIC("adc_ex/连续转换未实现 ⇒ 点名停机（不假装单次）", "未实现连续转换",
                   zl_adc_init_pin_ex(0u, 2u, 0u, 1u));
    }
  }

  /* ══ 5b. PWM 扩展接口：输出极性 invert（task-53）══════════════════════════════
   * 极性位在 GPIO 矩阵输出配置 `FUNCn_OUT_SEL_CFG` 的 `INV_SEL`（bit8，1=invert/0=not invert，
   * 出处见 chip.toml 的 [pwm] 注释 / SOURCE「PWM 极性事实」）。LEDC 本身没有极性位；
   * 老接口 `zl_pwm_init_pin()` 写 OUT_SEL（= LEDC_LS_SIG_OUT0_IDX + n = 45 + n）且不动 bit8。 */
  {
    sim_reset_machine();
    zl_pwm_init_pin(0u, 2u, 1000u); /* GPIO2 = LEDC 通道 2（本包实现的最小通道）*/
    CHECK("pwm_ex/LEDC 通道 2 的 OUT_SEL = 45+2 = 47（GPIO 矩阵接到 LEDC 输出）",
          (func_out_sel(2) & 0xFFu) == 47u);
    CHECK("pwm_ex/老接口（不写 invert）⇒ INV_SEL(bit8) = 0（非反相）",
          (func_out_sel(2) & 0x100u) == 0u);

    zl_pwm_init_pin_ex(0u, 2u, 1000u, 1u); /* 反相 */
    CHECK("pwm_ex/invert=1 ⇒ INV_SEL(bit8) 置起", (func_out_sel(2) & 0x100u) != 0u);
    CHECK("pwm_ex/invert=1 ⇒ OUT_SEL 仍是 47（读-改-写只动 bit8）",
          (func_out_sel(2) & 0xFFu) == 47u);

    zl_pwm_init_pin_ex(0u, 2u, 1000u, 0u); /* 非反相 */
    CHECK("pwm_ex/invert=0 ⇒ INV_SEL(bit8) 清掉", (func_out_sel(2) & 0x100u) == 0u);
    CHECK("pwm_ex/invert=0 ⇒ OUT_SEL 仍是 47", (func_out_sel(2) & 0xFFu) == 47u);

    EXPECT_PANIC("pwm_ex/GPIO22 不在引脚表 ⇒ 点名停机", "该引脚不在引脚表里",
                 zl_pwm_init_pin_ex(0u, 22u, 1000u, 1u));
  }

  /* ══ 6. GPIO 回归（本批没改它，但假 MMIO 窗口把它也覆盖了）═════════════════ */
  {
    sim_reset_machine();
    zl_gpio_init_pin(0u, 3u); /* GPIO3 */
    CHECK("gpio/GPIO3 IO_MUX MCU_SEL=1 + 驱动能力", (io_mux_of(3) & 0x7u) == 1u);
    CHECK("gpio/GPIO3 输出使能", gpio_out_enabled(3) == 1);
    CHECK("gpio/GPIO3 矩阵输出回到 SIG_GPIO_OUT_IDX(0x80)", func_out_sel(3) == 0x80u);
    CHECK("gpio/写之前 OUT 是低", gpio_out_level(3) == 0u);
    zl_gpio_write_pin(0u, 3u, 1u);
    CHECK("gpio/OUT_W1TS 单次置位", gpio_out_level(3) == 1u);
    zl_gpio_write_pin(0u, 3u, 0u);
    CHECK("gpio/OUT_W1TC 单次清位", gpio_out_level(3) == 0u);
    zl_gpio_init_input_pin(0u, 0u, ZL_PULL_UP);
    CHECK("gpio/输入脚上拉 + 输入使能、不驱动",
          (io_mux_of(0) & FUN_PU) != 0u && (io_mux_of(0) & FUN_IE) != 0u &&
              gpio_out_enabled(0) == 0);
    ZL_GPIO->IN = (1u << 0);
    CHECK("gpio/读 GPIO_IN（不是上次写入值）", zl_gpio_read_pin(0u, 0u) == 1u);
    ZL_GPIO->IN = 0u;
    CHECK("gpio/读低电平", zl_gpio_read_pin(0u, 0u) == 0u);
  }

  printf("\nSUMMARY pass=%d fail=%d\n", g_pass, g_fail);
  return g_fail == 0 ? 0 : 1;
}
