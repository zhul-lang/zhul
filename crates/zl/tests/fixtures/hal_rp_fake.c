/* 假外设夹具：在**宿主上真跑** RP2040 芯片包的 `registers.c`（不是复制品、不是替身实现）。
 *
 * 编译/运行由 `crates/zl/tests/hal_rp.rs` 负责（`cc -DZL_CHIP_HOST_TEST -I <芯片包> -I <运行时>`）。
 *
 * 做法（与 `hal_esp32c3_fake.c` 同一套，见该文件头部的说明）：
 *   ① 先把 `registers.h` / `periph.h` 包含一次拿类型与地址常量；
 *   ② 把芯片包的两个访存入口 `ZL_RP_RD32` / `ZL_RP_WR32`（`periph.h` 里刻意分开的那两个）
 *      换成夹具的 `sim_rd32` / `sim_wr32`；GPIO 那段用的 lvalue 宏 `ZL_RP_REG32` 也指向
 *      同一块假内存；
 *   ③ 再 `#include "registers.c"`（**真源码，一行未改**，只有两道 `cpsid/cpsie` 被
 *      `ZL_CHIP_HOST_TEST` 关掉）。
 * 这样"写寄存器"落在假内存里（可以逐字节/逐位断言），而**需要设备模型参与**的那几个点
 * （I2C 的命令表与状态位、SPI 的移位器、ADC 的启动/读回、系统定时器的 64 位计数）
 * 走的是 `sim_rd32` / `sim_wr32` 两个入口。
 *
 * 设备模型（都是"读/写的那一点上"驱动的，不需要线程/定时器）：
 *   · **I2C 从机**：解析 `IC_DATA_CMD` 的命令位（CMD/STOP/RESTART）、把 `IC_TAR` 当 7 位地址、
 *     比对从机地址、可注入地址/数据 NACK、维护 16 字节寄存器组与内部字地址指针、
 *     接收 FIFO（供读方向回数据）、并把事务**逐字节记成一行日志**（`S a0 W 00 11 P` 这种形状）。
 *   · **SPI 移位器**：写 `SSPDR` 记一个 MOSI 字节、按脚本回一个 MISO 字节、置 RNE；
 *     读 `SSPDR` 取回。
 *   · **ADC**：`CS.START_ONCE` 之后按 `CS.AINSEL` 出脚本样本、置 `CS.READY`。
 *   · **系统定时器**：64 位 µs 计数，每次读 `TIMERAWL` **前进 step 个 µs**（默认 1）——
 *     于是 `zl_delay_us(n)` 会跑 n 次读、而 64 位高半的回绕对 `us_now()` 不可见
 *     （这正是被测对象承诺的语义）。
 *   · **RESETS**：`RESET_DONE` 恒为全 1（放行）；复位位本身可以被断言（记录最后写入值）。
 *
 * 断言全部打印 `PASS <名字>` / `FAIL <名字>`，最后打印 `SUMMARY pass=N fail=M`；
 * `main` 的返回码 = 是否有失败（0 = 全过）。Rust 侧再核对「pass 数 == 期望值」，
 * 避免"什么都没跑也算通过"。
 *
 * **未验证**：真板（波形、上拉、器件时序、ADC 实际读数）—— 本文件只证明寄存器序列与
 * 错误路径，不证明"接上器件就能通"。
 */
#include <setjmp.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "periph.h"    /* I2C/SPI/ADC 的偏移与位号（手写，逐条带出处）*/
#include "registers.h" /* GPIO/计时器/焊盘的偏移与位号（生成物）*/

/* ── 假 MMIO 窗口 ───────────────────────────────────────────────────────────
 * RP 的外设都在 0x40000000..0x400C0000（RESETS 0x4000c000 … TIMER0 0x400b0000），
 * SIO 在 0xD0000000。两块窗口够覆盖本包用到的全部地址。 */
#define SIM_APB_BASE 0x40000000u
#define SIM_APB_WORDS (0x00100000u / 4u)
#define SIM_SIO_BASE 0xD0000000u
#define SIM_SIO_WORDS (0x00001000u / 4u)
static uint32_t g_apb[SIM_APB_WORDS];
static uint32_t g_sio[SIM_SIO_WORDS];

static int g_pass;
static int g_fail;

static zl_reg32 *sim_cell(uint32_t addr) {
  if (addr >= SIM_APB_BASE && addr < SIM_APB_BASE + SIM_APB_WORDS * 4u) {
    return (zl_reg32 *)&g_apb[(addr - SIM_APB_BASE) / 4u];
  }
  if (addr >= SIM_SIO_BASE && addr < SIM_SIO_BASE + SIM_SIO_WORDS * 4u) {
    return (zl_reg32 *)&g_sio[(addr - SIM_SIO_BASE) / 4u];
  }
  g_fail++;
  printf("FAIL 夹具：访问了假窗口之外的地址 0x%08x（夹具要覆盖到它才谈得上断言）\n",
         (unsigned)addr);
  return (zl_reg32 *)&g_apb[0];
}

/* ── 断言 ─────────────────────────────────────────────────────────────────── */
#define CHECK(name, cond)                                                                          \
  do {                                                                                             \
    if (cond) {                                                                                    \
      g_pass++;                                                                                    \
      printf("PASS %s\n", name);                                                                   \
    } else {                                                                                       \
      g_fail++;                                                                                    \
      printf("FAIL %s\n", name);                                                                   \
    }                                                                                              \
  } while (0)

/* ── panic 捕获（芯片包用 zl_panic 做"不静默"失败）── */
static jmp_buf g_panic_env;
static char g_panic_msg[512];
static int g_panic_caught;

void zl_panic(const char *msg) {
  snprintf(g_panic_msg, sizeof g_panic_msg, "%s", msg ? msg : "(null)");
  g_panic_caught = 1;
  longjmp(g_panic_env, 1);
}

/* 运行时的两个符号（registers.c 的节拍中断入口会调）*/
void zl_tick_isr(void) {}
void zl_irq_dispatch(int idx) { (void)idx; }

/* ══ 系统定时器模型（64 位 µs 计数）════════════════════════════════════════ */
static uint64_t g_timer_us;      /* 模型里的 64 位 µs 计数 */
static uint32_t g_timer_step = 1; /* 每次读 TIMERAWL 前进多少 µs */
static uint32_t g_timer_hi_hold;  /* TIMELR/TIMERAWH 读回的高 32 位快照 */
static uint32_t g_timer_reads;    /* TIMERAWL 被读了多少次（delay_us 的消耗）*/

/* ══ I2C 模型 ══════════════════════════════════════════════════════════════ */
#define SIM_LOG_CAP 512
typedef struct {
  uint32_t enable, con, tar, hcnt, lcnt, spklen, hold, intrmask;
  uint32_t data_cmd_last;
  /* 状态位 */
  uint32_t activity, mst_activity, start_det, stop_det, rx_over;
  uint32_t abort_src;
  /* 接收 FIFO（读方向，硬件从总线上收进来的字节）*/
  uint8_t rx_fifo[16];
  uint32_t rx_count;
  /* 从机模型 */
  uint8_t slave_addr;   /* 7 位地址（0 = 不接线）*/
  uint8_t reg_ptr;      /* 器件内部字地址指针 */
  uint8_t regs[256];
  int nak_addr;         /* 注入：地址阶段无应答 */
  int nak_data;         /* 注入：数据阶段无应答 */
  int arb_lost;         /* 注入：仲裁丢失 */
  int master_dis;       /* 注入：MASTER_DIS 中止 */
  int rx_over_inject;   /* 注入：RX FIFO 溢出 */
  uint8_t rd_script[64]; /* 读方向的数据脚本 */
  uint32_t rd_len, rd_pos;
  char log[SIM_LOG_CAP];
  uint32_t log_len;
} i2c_sim;
static i2c_sim g_i2c[2];

/* 注入"卡住某个等待点"的开关（一次事务内有效，测试逐条设置）*/
enum {
  STALL_NONE = 0u,
  STALL_BUSY = 1u << 0,   /* ACTIVITY 一直是 1（总线被占）*/
  STALL_START = 1u << 1,  /* START_DET 永远不置位 */
  STALL_ADDR = 1u << 2,   /* TXFLR 永远不归零（地址发不出去）*/
  STALL_TXE = 1u << 3,    /* TFNF 一直是 0（发送 FIFO 满）*/
  STALL_TFE = 1u << 4,    /* TFE 一直是 0（最后一字节发不完）*/
  STALL_RFNE = 1u << 5,   /* RFNE 一直是 0（读不回来）*/
  STALL_STOP = 1u << 6,   /* STOP 之后 ACTIVITY 不落 */
  STALL_SPI_TNF = 1u << 7,
  STALL_SPI_RNE = 1u << 8,
  STALL_SPI_BSY = 1u << 9,
  STALL_SPI_RFF = 1u << 10,
};
static uint32_t g_stall;
static uint32_t g_resets_set_written;
static uint32_t g_resets_clr_written;

static void i2c_log(i2c_sim *m, const char *fmt, ...) {
  va_list ap;
  va_start(ap, fmt);
  int n = vsnprintf(m->log + m->log_len, SIM_LOG_CAP - m->log_len, fmt, ap);
  va_end(ap);
  if (n > 0) {
    m->log_len += (uint32_t)n;
    if (m->log_len > SIM_LOG_CAP - 1u) {
      m->log_len = SIM_LOG_CAP - 1u;
    }
  }
}

static uint8_t i2c_next_rd(i2c_sim *m) {
  if (m->rd_pos < m->rd_len) {
    return m->rd_script[m->rd_pos++];
  }
  return 0xA5u; /* 脚本用完：给一个确定值（测试要断言脚本值）*/
}

static void i2c_rx_push(i2c_sim *m, uint8_t b) {
  if (m->rx_count >= 16u) {
    m->rx_over = 1u;
    return;
  }
  m->rx_fifo[m->rx_count++] = b;
}

/* 一条 `IC_DATA_CMD` 写进来（命令表推进一格）。 */
static void i2c_push(i2c_sim *m, uint32_t word) {
  int is_read = (int)((word >> ZL_RP_I2C_DATA_CMD_CMD_LSB) & 1u);
  int stop = (int)((word >> ZL_RP_I2C_DATA_CMD_STOP_LSB) & 1u);
  int restart = (int)((word >> ZL_RP_I2C_DATA_CMD_RESTART_LSB) & 1u);
  uint8_t dat = (uint8_t)(word & ZL_RP_I2C_DATA_CMD_DAT_BITS);
  uint8_t addr_w = (uint8_t)((m->tar << 1u) & 0xFEu);

  if (m->activity == 0u) {
    /* 空闲 → 这条命令发出 START + 地址 */
    m->activity = 1u;
    m->mst_activity = 1u;
    if ((g_stall & STALL_START) == 0u) {
      m->start_det = 1u;
    }
    i2c_log(m, "S %02x%c", (unsigned)addr_w, is_read ? 'R' : 'W');
    if (m->slave_addr != 0u && ((addr_w >> 1u) != m->slave_addr)) {
      m->nak_addr = 1;
    }
    if (m->nak_addr) {
      m->abort_src |= 1u << ZL_RP_I2C_ABRT_7B_ADDR_NOACK_LSB;
      i2c_log(m, " NAK");
      m->activity = 0u;
      m->mst_activity = 0u;
      return;
    }
    if (is_read) {
      i2c_rx_push(m, i2c_next_rd(m));
      i2c_log(m, " r");
    } else if (m->nak_data) {
      m->abort_src |= 1u << ZL_RP_I2C_ABRT_TXDATA_NOACK_LSB;
      i2c_log(m, " %02x NAK", (unsigned)dat);
      m->activity = 0u;
      m->mst_activity = 0u;
      return;
    } else {
      i2c_log(m, " %02x", (unsigned)dat);
    }
  } else {
    if (restart) {
      m->start_det = 1u;
      i2c_log(m, " Sr %02x%c", (unsigned)addr_w, is_read ? 'R' : 'W');
      if (m->nak_addr) {
        m->abort_src |= 1u << ZL_RP_I2C_ABRT_7B_ADDR_NOACK_LSB;
        i2c_log(m, " NAK");
        m->activity = 0u;
        m->mst_activity = 0u;
        return;
      }
    }
    if (is_read) {
      i2c_rx_push(m, i2c_next_rd(m));
      i2c_log(m, " r");
    } else if (m->nak_data) {
      m->abort_src |= 1u << ZL_RP_I2C_ABRT_TXDATA_NOACK_LSB;
      i2c_log(m, " %02x NAK", (unsigned)dat);
      m->activity = 0u;
      m->mst_activity = 0u;
      return;
    } else {
      i2c_log(m, " %02x", (unsigned)dat);
    }
  }
  if (stop) {
    i2c_log(m, " P");
    m->stop_det = 1u;
    if ((g_stall & STALL_STOP) == 0u) {
      m->activity = 0u;
      m->mst_activity = 0u;
    }
  }
  if (m->arb_lost) {
    m->abort_src |= 1u << ZL_RP_I2C_ABRT_ARB_LOST_LSB;
    m->activity = 0u;
    m->mst_activity = 0u;
  }
  if (m->master_dis) {
    m->abort_src |= 1u << ZL_RP_I2C_ABRT_MASTER_DIS_LSB;
    m->activity = 0u;
    m->mst_activity = 0u;
  }
  if (m->rx_over_inject) {
    m->rx_over = 1u;
  }
}

static int i2c_of(uint32_t addr, uint32_t *off) {
  if (addr >= ZL_RP_I2C0_BASE && addr < ZL_RP_I2C0_BASE + 0x1000u) {
    *off = addr - ZL_RP_I2C0_BASE;
    return 0;
  }
  if (addr >= ZL_RP_I2C1_BASE && addr < ZL_RP_I2C1_BASE + 0x1000u) {
    *off = addr - ZL_RP_I2C1_BASE;
    return 1;
  }
  return -1;
}

/* ══ SPI 模型 ══════════════════════════════════════════════════════════════ */
typedef struct {
  uint32_t cr0, cr1, cpsr, dmacr;
  uint8_t rx_fifo[8];
  uint32_t rx_count;
  uint8_t miso_script[64];
  uint32_t miso_len, miso_pos;
  char mosi_log[SIM_LOG_CAP];
  uint32_t mosi_len;
  uint32_t dr_last;
} spi_sim;
static spi_sim g_spi[2];

static int spi_of(uint32_t addr, uint32_t *off) {
  if (addr >= ZL_RP_SPI0_BASE && addr < ZL_RP_SPI0_BASE + 0x1000u) {
    *off = addr - ZL_RP_SPI0_BASE;
    return 0;
  }
  if (addr >= ZL_RP_SPI1_BASE && addr < ZL_RP_SPI1_BASE + 0x1000u) {
    *off = addr - ZL_RP_SPI1_BASE;
    return 1;
  }
  return -1;
}

static void spi_mosi(spi_sim *m, uint8_t b) {
  if (m->mosi_len + 4u < SIM_LOG_CAP) {
    m->mosi_len += (uint32_t)snprintf(m->mosi_log + m->mosi_len, SIM_LOG_CAP - m->mosi_len,
                                      "%s%02x", (m->mosi_len == 0u) ? "" : " ", (unsigned)b);
  }
}

static uint8_t spi_miso(spi_sim *m) {
  if (m->miso_pos < m->miso_len) {
    return m->miso_script[m->miso_pos++];
  }
  return 0x5Au; /* 脚本用完：确定值 */
}

/* ══ ADC 模型 ══════════════════════════════════════════════════════════════ */
static uint32_t g_adc_cs;        /* 假 CS 寄存器 */
static uint32_t g_adc_result;    /* 假 RESULT */
static uint16_t g_adc_script[5] = {0u, 0u, 0u, 0u, 0u};
static int g_adc_err;            /* 注入 CS.ERR */
static int g_adc_never_ready;    /* 注入 "READY 永不置位" */
static uint32_t g_adc_ainsel_seen;
static uint32_t g_adc_starts;

/* ══ 读写入口（被 registers.c 的两个宏调用）══════════════════════════════════ */
static uint32_t sim_rd32(uint32_t addr);
static void sim_wr32(uint32_t addr, uint32_t v);

#undef ZL_RP_RD32
#define ZL_RP_RD32(addr) sim_rd32((uint32_t)(addr))
#undef ZL_RP_WR32
#define ZL_RP_WR32(addr, ...) sim_wr32((uint32_t)(addr), (uint32_t)(__VA_ARGS__))

#include "registers.c" /* ← 真源码（一行未改）*/

/* ── 读：先让模型把状态位算出来，再返回 ─────────────────────────────────────── */
static uint32_t sim_rd32(uint32_t addr) {
  uint32_t off = 0u;
  int idx = i2c_of(addr, &off);
  if (idx >= 0) {
    i2c_sim *m = &g_i2c[idx];
    switch (off) {
    case ZL_RP_I2C_IC_STATUS: {
      uint32_t v = 0u;
      v |= (m->activity != 0u) ? (1u << ZL_RP_I2C_STATUS_ACTIVITY_LSB) : 0u;
      v |= (m->mst_activity != 0u) ? (1u << ZL_RP_I2C_STATUS_MST_ACTIVITY_LSB) : 0u;
      v |= ((g_stall & STALL_TXE) == 0u) ? (1u << ZL_RP_I2C_STATUS_TFNF_LSB) : 0u;
      v |= ((g_stall & STALL_TFE) == 0u) ? (1u << ZL_RP_I2C_STATUS_TFE_LSB) : 0u;
      v |= (m->rx_count > 0u && (g_stall & STALL_RFNE) == 0u)
               ? (1u << ZL_RP_I2C_STATUS_RFNE_LSB)
               : 0u;
      v |= (m->rx_count >= 16u) ? (1u << 4) : 0u; /* RFF */
      if ((g_stall & STALL_BUSY) != 0u) {
        v |= 1u << ZL_RP_I2C_STATUS_ACTIVITY_LSB;
      }
      return v;
    }
    case ZL_RP_I2C_IC_TXFLR:
      return ((g_stall & STALL_ADDR) != 0u) ? 1u : 0u; /* 模型是"瞬时"的：FIFO 一直是空的 */
    case ZL_RP_I2C_IC_RAW_INTR_STAT: {
      uint32_t v = 0u;
      v |= (m->start_det != 0u) ? (1u << ZL_RP_I2C_RAW_START_DET_LSB) : 0u;
      v |= (m->stop_det != 0u) ? (1u << ZL_RP_I2C_RAW_STOP_DET_LSB) : 0u;
      v |= (m->rx_over != 0u) ? (1u << ZL_RP_I2C_RAW_RX_OVER_LSB) : 0u;
      v |= (m->abort_src != 0u) ? (1u << ZL_RP_I2C_RAW_START_DET_LSB) : 0u; /* 不是本包读的位 */
      return v;
    }
    case ZL_RP_I2C_IC_TX_ABRT_SOURCE:
      return m->abort_src;
    case ZL_RP_I2C_IC_CLR_START_DET:
      m->start_det = 0u;
      return 0u;
    case ZL_RP_I2C_IC_CLR_STOP_DET:
      m->stop_det = 0u;
      return 0u;
    case ZL_RP_I2C_IC_CLR_TX_ABRT:
      m->abort_src = 0u;
      return 0u;
    case ZL_RP_I2C_IC_CLR_INTR:
      return 0u;
    case ZL_RP_I2C_IC_DATA_CMD:
      if (m->rx_count > 0u) {
        uint8_t b = m->rx_fifo[0];
        for (uint32_t i = 1u; i < m->rx_count; i++) {
          m->rx_fifo[i - 1u] = m->rx_fifo[i];
        }
        m->rx_count--;
        return (uint32_t)b;
      }
      return 0u;
    case ZL_RP_I2C_IC_ENABLE:
      return m->enable;
    default:
      break;
    }
    return *sim_cell(addr);
  }

  idx = spi_of(addr, &off);
  if (idx >= 0) {
    spi_sim *m = &g_spi[idx];
    switch (off) {
    case ZL_RP_SPI_SSPSR: {
      uint32_t v = 1u << ZL_RP_SPI_SR_TFE_LSB; /* 瞬时模型：FIFO 一直是空的 */
      v |= ((g_stall & STALL_SPI_TNF) == 0u) ? (1u << ZL_RP_SPI_SR_TNF_LSB) : 0u;
      v |= (m->rx_count > 0u && (g_stall & STALL_SPI_RNE) == 0u)
               ? (1u << ZL_RP_SPI_SR_RNE_LSB)
               : 0u;
      v |= (m->rx_count >= 8u || (g_stall & STALL_SPI_RFF) != 0u) ? (1u << ZL_RP_SPI_SR_RFF_LSB)
                                                                  : 0u;
      v |= ((g_stall & STALL_SPI_BSY) != 0u) ? (1u << ZL_RP_SPI_SR_BSY_LSB) : 0u;
      return v;
    }
    case ZL_RP_SPI_SSPDR:
      if (m->rx_count > 0u) {
        uint8_t b = m->rx_fifo[0];
        for (uint32_t i = 1u; i < m->rx_count; i++) {
          m->rx_fifo[i - 1u] = m->rx_fifo[i];
        }
        m->rx_count--;
        return (uint32_t)b;
      }
      return 0u;
    case ZL_RP_SPI_SSPCR0:
      return m->cr0;
    case ZL_RP_SPI_SSPCR1:
      return m->cr1;
    case ZL_RP_SPI_SSPCPSR:
      return m->cpsr;
    default:
      break;
    }
    return *sim_cell(addr);
  }

  if (addr == ZL_RP_ADC_BASE + ZL_RP_ADC_CS) {
    /* 有了 EN ⇒ 上电序列完成、READY 抬起来 */
    if ((g_adc_cs & (1u << ZL_RP_ADC_CS_EN_LSB)) != 0u) {
      g_adc_cs |= 1u << ZL_RP_ADC_CS_READY_LSB;
    }
    if ((g_adc_cs & (1u << ZL_RP_ADC_CS_START_ONCE_LSB)) != 0u) {
      /* 一次转换：96 个 clk_adc 之后结果进 RESULT、START_ONCE 自清 */
      uint32_t ch = (g_adc_cs & ZL_RP_ADC_CS_AINSEL_BITS) >> ZL_RP_ADC_CS_AINSEL_LSB;
      g_adc_ainsel_seen = ch;
      g_adc_starts++;
      g_adc_result = (ch < 5u) ? (uint32_t)g_adc_script[ch] : 0u;
      g_adc_cs &= ~(1u << ZL_RP_ADC_CS_START_ONCE_LSB);
      g_adc_cs |= 1u << ZL_RP_ADC_CS_READY_LSB;
      if (g_adc_err) {
        g_adc_cs |= 1u << ZL_RP_ADC_CS_ERR_LSB;
      }
    }
    if (g_adc_never_ready) {
      g_adc_cs &= ~(1u << ZL_RP_ADC_CS_READY_LSB);
    }
    *sim_cell(addr) = g_adc_cs;
    return g_adc_cs;
  }
  if (addr == ZL_RP_ADC_BASE + ZL_RP_ADC_RESULT) {
    return g_adc_result;
  }

  if (addr == ZL_RP_TIMER0_BASE + ZL_RP_TIMER_TIMERAWL) {
    uint32_t lo = (uint32_t)(g_timer_us & 0xFFFFFFFFu);
    g_timer_reads++;
    g_timer_us += (uint64_t)g_timer_step;
    return lo;
  }
  if (addr == ZL_RP_TIMER0_BASE + ZL_RP_TIMER_TIMELW) {
    /* 读 TIMELR 会锁存高半（手册 §4.6.1 对 TIMELR 的说明）；这里只记快照 */
    g_timer_hi_hold = (uint32_t)(g_timer_us >> 32u);
    return (uint32_t)(g_timer_us & 0xFFFFFFFFu);
  }
  if (addr == ZL_RP_RESETS_BASE + ZL_RP_RESETS_RESET_DONE) {
    return 0xFFFFFFFFu; /* 所有外设都已放行（不测"复位卡住"这一档）*/
  }
  return *sim_cell(addr);
}

/* ── 写：先让模型吃掉这次写，再落到假内存 ─────────────────────────────────── */
static void sim_wr32(uint32_t addr, uint32_t v) {
  uint32_t off = 0u;
  int idx = i2c_of(addr, &off);
  if (idx >= 0) {
    i2c_sim *m = &g_i2c[idx];
    switch (off) {
    case ZL_RP_I2C_IC_DATA_CMD:
      m->data_cmd_last = v;
      i2c_push(m, v);
      return;
    case ZL_RP_I2C_IC_TAR:
      m->tar = v & 0x7Fu;
      break;
    case ZL_RP_I2C_IC_ENABLE:
      m->enable = v;
      if ((v & 1u) == 0u) {
        m->activity = 0u;
        m->mst_activity = 0u;
      }
      break;
    case ZL_RP_I2C_IC_CON:
      m->con = v;
      break;
    case ZL_RP_I2C_IC_FS_SCL_HCNT:
      m->hcnt = v;
      break;
    case ZL_RP_I2C_IC_FS_SCL_LCNT:
      m->lcnt = v;
      break;
    case ZL_RP_I2C_IC_FS_SPKLEN:
      m->spklen = v;
      break;
    case ZL_RP_I2C_IC_SDA_HOLD:
      m->hold = v;
      break;
    case ZL_RP_I2C_IC_INTR_MASK:
      m->intrmask = v;
      break;
    case ZL_RP_I2C_IC_CLR_TX_ABRT:
      m->abort_src = 0u;
      return;
    default:
      break;
    }
    *sim_cell(addr) = v;
    return;
  }

  idx = spi_of(addr, &off);
  if (idx >= 0) {
    spi_sim *m = &g_spi[idx];
    switch (off) {
    case ZL_RP_SPI_SSPDR:
      m->dr_last = v;
      spi_mosi(m, (uint8_t)(v & 0xFFu));
      if (m->rx_count < 8u) {
        m->rx_fifo[m->rx_count++] = spi_miso(m);
      }
      return;
    case ZL_RP_SPI_SSPCR0:
      m->cr0 = v;
      break;
    case ZL_RP_SPI_SSPCR1:
      m->cr1 = v;
      break;
    case ZL_RP_SPI_SSPCPSR:
      m->cpsr = v;
      break;
    case ZL_RP_SPI_SSPDMACR:
      m->dmacr = v;
      break;
    default:
      break;
    }
    *sim_cell(addr) = v;
    return;
  }

  if (addr == ZL_RP_ADC_BASE + ZL_RP_ADC_CS) {
    g_adc_cs = v;
    /* 连续模式（CS.START_MANY=1）：模型认为转换在自由运行 ⇒ READY 保持、RESULT 就是最新样本 */
    if ((v & (1u << ZL_RP_ADC_CS_START_MANY_LSB)) != 0u) {
      uint32_t ch = (v & ZL_RP_ADC_CS_AINSEL_BITS) >> ZL_RP_ADC_CS_AINSEL_LSB;
      g_adc_result = (ch < 5u) ? (uint32_t)g_adc_script[ch] : 0u;
      g_adc_cs |= 1u << ZL_RP_ADC_CS_READY_LSB;
    }
    *sim_cell(addr) = g_adc_cs;
    return;
  }
  if (addr == ZL_RP_ADC_BASE + ZL_RP_ADC_RESULT) {
    g_adc_result = v;
    *sim_cell(addr) = v;
    return;
  }
  if (addr == ZL_RP_RESETS_RESET_SET) {
    /* 写 1 到 SET 别名 = 置位（保持复位）：记一笔，同时更新 RESET 本体 */
    g_resets_set_written |= v;
    *sim_cell(ZL_RP_RESETS_BASE + ZL_RP_RESETS_RESET) |= v;
    return;
  }
  if (addr == ZL_RP_RESETS_RESET_CLR) {
    /* 写 1 到 CLR 别名 = 清位（放行）*/
    g_resets_clr_written |= v;
    *sim_cell(ZL_RP_RESETS_BASE + ZL_RP_RESETS_RESET) &= ~v;
    return;
  }
  *sim_cell(addr) = v;
}

/* ══ 断言用的辅助 ══════════════════════════════════════════════════════════ */

/* 一次会 panic 的调用：捕获 panic 并返回 1（真 panic 了）/ 0（没 panic）。 */
#define CALL_PANIC(stmt)                                                                            \
  (g_panic_caught = 0, g_panic_msg[0] = 0,                                                          \
   (setjmp(g_panic_env) == 0 ? ((void)(stmt), 0) : (g_panic_caught ? 1 : 1)))

static void reset_all(void) {
  memset(g_apb, 0, sizeof g_apb);
  memset(g_sio, 0, sizeof g_sio);
  memset(g_i2c, 0, sizeof g_i2c);
  memset(g_spi, 0, sizeof g_spi);
  g_stall = STALL_NONE;
  g_resets_set_written = 0u;
  g_resets_clr_written = 0u;
  g_adc_cs = 0u;
  g_adc_result = 0u;
  g_adc_err = 0;
  g_adc_never_ready = 0;
  g_adc_ainsel_seen = 0u;
  g_adc_starts = 0u;
  g_timer_us = 0u;
  g_timer_step = 1u;
  g_timer_reads = 0u;
  g_timer_hi_hold = 0u;
  g_panic_caught = 0;
  g_panic_msg[0] = 0;
}

static uint32_t ctrl_of(uint32_t gpio) {
  return *sim_cell(ZL_RP_IO_BANK0_BASE + 8u * gpio + 4u);
}

static uint32_t pad_of(uint32_t gpio) { return *sim_cell(ZL_RP_PADS_BANK0_BASE + 4u + 4u * gpio); }

static uint32_t funcsel_of(uint32_t gpio) {
  return (ctrl_of(gpio) & ZL_RP_GPIO_CTRL_FUNCSEL_BITS) >> ZL_RP_GPIO_CTRL_FUNCSEL_LSB;
}

/* 让从机在 addr 上应答、并准备好读脚本 */
static void slave_up(uint8_t addr, const uint8_t *script, uint32_t len) {
  i2c_sim *m = &g_i2c[0];
  m->slave_addr = addr;
  m->rd_len = (len > sizeof m->rd_script) ? (uint32_t)sizeof m->rd_script : len;
  m->rd_pos = 0u;
  memset(m->rd_script, 0, sizeof m->rd_script);
  if (script != 0 && len > 0u) {
    memcpy(m->rd_script, script, m->rd_len);
  }
}

int main(void) {
  setvbuf(stdout, NULL, _IONBF, 0); /* 无缓冲：卡住时也能看到走到哪一条 */
  g_pass = 0;
  g_fail = 0;

  /* ══ 1. 引脚功能表（逐脚，数据手册 §1.4.3 Table 2）════════════════════════
   * 打印成机器可读的行，Rust 侧拿它和**独立抄写的表**逐脚比。 */
  for (uint32_t g = 0u; g < 30u; g++) {
    uint32_t sda = 0xFFFFu, mosi = 0xFFFFu, miso = 0xFFFFu;
    int i2c = zl_rp_i2c_pins(g, &sda);
    int spi = zl_rp_spi_pins(g, &mosi, &miso);
    int adc = zl_rp_adc_channel(g);
    printf("PIN %u i2c=%d sda=%u spi=%d mosi=%u miso=%u adc=%d\n", (unsigned)g, i2c,
           (unsigned)sda, spi, (unsigned)mosi, (unsigned)miso, adc);
  }
  /* 越界一律拒绝（不静默取模/取邻）*/
  {
    uint32_t x = 0u;
    CHECK("pin/i2c GPIO30 越界 → 0", zl_rp_i2c_pins(30u, &x) == 0);
    CHECK("pin/spi GPIO30 越界 → 0", zl_rp_spi_pins(30u, &x, &x) == 0);
    CHECK("pin/spi GPIO28（SCK+2 出界）→ 0", zl_rp_spi_pins(28u, &x, &x) == 0);
    CHECK("pin/adc GPIO25 → -1", zl_rp_adc_channel(25u) == -1);
    CHECK("pin/adc GPIO30 → -1", zl_rp_adc_channel(30u) == -1);
    CHECK("pin/adc GPIO26 → 0", zl_rp_adc_channel(26u) == 0);
    CHECK("pin/adc GPIO29 → 3", zl_rp_adc_channel(29u) == 3);
  }

  /* ══ 2. 错误码名字（与 F1 的 15 + 9 个逐个同名）════════════════════════════ */
  printf("I2CNAMES %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s\n",
         zl_i2c_error_name(ZL_I2C_OK), zl_i2c_error_name(ZL_I2C_ERR_NO_BUS),
         zl_i2c_error_name(ZL_I2C_ERR_NOT_INIT), zl_i2c_error_name(ZL_I2C_ERR_HZ),
         zl_i2c_error_name(ZL_I2C_ERR_TIMEOUT_BUSY), zl_i2c_error_name(ZL_I2C_ERR_TIMEOUT_START),
         zl_i2c_error_name(ZL_I2C_ERR_NACK_ADDR), zl_i2c_error_name(ZL_I2C_ERR_TIMEOUT_ADDR),
         zl_i2c_error_name(ZL_I2C_ERR_NACK_DATA), zl_i2c_error_name(ZL_I2C_ERR_TIMEOUT_TXE),
         zl_i2c_error_name(ZL_I2C_ERR_TIMEOUT_BTF), zl_i2c_error_name(ZL_I2C_ERR_TIMEOUT_RXNE),
         zl_i2c_error_name(ZL_I2C_ERR_TIMEOUT_STOP), zl_i2c_error_name(ZL_I2C_ERR_BERR),
         zl_i2c_error_name(ZL_I2C_ERR_ARLO), zl_i2c_error_name(ZL_I2C_ERR_OVR));
  printf("SPINAMES %s %s %s %s %s %s %s %s %s %s\n", zl_spi_error_name(ZL_SPI_OK),
         zl_spi_error_name(ZL_SPI_ERR_NO_BUS), zl_spi_error_name(ZL_SPI_ERR_NOT_INIT),
         zl_spi_error_name(ZL_SPI_ERR_HZ), zl_spi_error_name(ZL_SPI_ERR_MODE),
         zl_spi_error_name(ZL_SPI_ERR_TIMEOUT_TXE), zl_spi_error_name(ZL_SPI_ERR_TIMEOUT_RXNE),
         zl_spi_error_name(ZL_SPI_ERR_TIMEOUT_BSY), zl_spi_error_name(ZL_SPI_ERR_MODF),
         zl_spi_error_name(ZL_SPI_ERR_OVR));
  CHECK("names/未知错误码 → ?", strcmp(zl_i2c_error_name(-99), "?") == 0);

  /* ══ 3. 微秒时基（64 位计数器的低 32 位 + 回绕）════════════════════════════ */
  {
    reset_all();
    g_timer_us = 0u;
    g_timer_step = 0u;
    CHECK("us/计数 0 → 0", zl_chip_us_now() == 0u);
    g_timer_us = 0x00000000FFFFFFFFull;
    CHECK("us/低 32 位 = 0xFFFFFFFF", zl_chip_us_now() == 0xFFFFFFFFu);
    g_timer_us = 0x0000000100000000ull;
    CHECK("us/64 位跨 2^32：低半回 0", zl_chip_us_now() == 0u);
    g_timer_us = 0x0000000500000007ull;
    CHECK("us/高半非零时只读低半 = 7", zl_chip_us_now() == 7u);
    g_timer_us = 0xFFFFFFFFFFFFFFFEull;
    uint32_t a = zl_chip_us_now();
    g_timer_us = 0x0000000000000005ull; /* 64 位计数在这里回绕 */
    uint32_t b = zl_chip_us_now();
    CHECK("us/64 位回绕后无符号差 = 7", (uint32_t)(b - a) == 7u);
    /* 32 位 µs 回绕：0xFFFFFFF0 → 0x00000004 差 20 */
    g_timer_us = 0x00000000FFFFFFF0ull;
    a = zl_chip_us_now();
    g_timer_us = 0x0000000100000004ull;
    b = zl_chip_us_now();
    CHECK("us/2^32 µs 回绕的无符号差 = 20", (uint32_t)(b - a) == 20u);
    /* 读 TIMELR 能拿到高半（夹具自己验模型是 64 位的，驱动不读它）*/
    g_timer_us = 0x000000123456789Aull;
    (void)sim_rd32(ZL_RP_TIMER0_BASE + ZL_RP_TIMER_TIMELW);
    CHECK("us/模型的 64 位高半 = 0x12", g_timer_hi_hold == 0x12u);

    /* delay_us：step = 1 ⇒ 每读一次前进 1µs，等 n µs 正好读 n 次（不含起始那一次）*/
    reset_all();
    g_timer_step = 1u;
    g_timer_reads = 0u;
    zl_delay_us(0u);
    CHECK("us/delay_us(0) 一次都不读", g_timer_reads == 0u);
    g_timer_reads = 0u;
    g_timer_us = 0x00000000FFFFFFFAull; /* 起点就在 32 位回绕前 */
    zl_delay_us(10u);
    CHECK("us/delay_us(10) 跨回绕也终止", g_timer_reads == 11u);
  }

  /* ══ 4. I2C：初始化 ═══════════════════════════════════════════════════════ */
  {
    reset_all();
    zl_i2c_init_pin(0u, 5u, 100000u); /* SCL = GPIO5 ⇒ SDA = GPIO4（I2C0）*/
    i2c_sim *m = &g_i2c[0];
    CHECK("i2c/init 使能位 = 1", m->enable == 1u);
    CHECK("i2c/init IC_CON 的 SPEED = Fast", ((m->con >> ZL_RP_I2C_CON_SPEED_LSB) & 0x3u) ==
                                                 ZL_RP_I2C_CON_SPEED_FAST);
    CHECK("i2c/init IC_CON MASTER_MODE", (m->con & 1u) != 0u);
    CHECK("i2c/init IC_CON SLAVE_DISABLE", (m->con & (1u << 6)) != 0u);
    CHECK("i2c/init IC_CON RESTART_EN", (m->con & (1u << 5)) != 0u);
    CHECK("i2c/init IC_CON TX_EMPTY_CTRL", (m->con & (1u << 8)) != 0u);
    /* 132 MHz/100 kHz：period = 1320、lcnt = 792、hcnt = 528、spklen = 49、hold = 40 */
    CHECK("i2c/init HCNT = 528", m->hcnt == 528u);
    CHECK("i2c/init LCNT = 792", m->lcnt == 792u);
    CHECK("i2c/init SPKLEN = 49", m->spklen == 49u);
    CHECK("i2c/init SDA_HOLD = 40", m->hold == 40u);
    CHECK("i2c/init 水位 TX_TL/RX_TL = 0",
          *sim_cell(ZL_RP_I2C0_BASE + ZL_RP_I2C_IC_TX_TL) == 0u &&
              *sim_cell(ZL_RP_I2C0_BASE + ZL_RP_I2C_IC_RX_TL) == 0u);
    CHECK("i2c/init DMA_CR 两位都置", (*sim_cell(ZL_RP_I2C0_BASE + ZL_RP_I2C_IC_DMA_CR) & 0x3u) == 0x3u);
    CHECK("i2c/init SCL 脚 FUNCSEL = I2C", funcsel_of(5u) == ZL_RP_GPIO_FUNC_I2C);
    CHECK("i2c/init SDA 脚 FUNCSEL = I2C", funcsel_of(4u) == ZL_RP_GPIO_FUNC_I2C);
    CHECK("i2c/init SCL 焊盘 = IE|PUE|SCHMITT",
          pad_of(5u) == ((1u << ZL_RP_PAD_IE_LSB) | (1u << ZL_RP_PAD_PUE_LSB) |
                         (1u << ZL_RP_PAD_SCHMITT_LSB)));
    CHECK("i2c/init 焊盘 OD = 0（输出不禁止）", (pad_of(5u) & (1u << ZL_RP_PAD_OD_LSB)) == 0u);
    CHECK("i2c/init 复位位先置后清（I2C0 = 0x08）",
          g_resets_set_written == ZL_RP_RESETS_I2C0_BITS &&
              g_resets_clr_written == ZL_RP_RESETS_I2C0_BITS &&
              *sim_cell(ZL_RP_RESETS_BASE + ZL_RP_RESETS_RESET) == 0u);
    /* I2C1 的实例选择：SCL = GPIO15 ⇒ SDA = GPIO14、基址是 I2C1 */
    reset_all();
    zl_i2c_init_pin(0u, 15u, 400000u);
    CHECK("i2c/init GPIO15 → I2C1 使能", g_i2c[1].enable == 1u && g_i2c[0].enable == 0u);
    CHECK("i2c/init 400kHz 的 HCNT/LCNT（132/400）", g_i2c[1].hcnt == 132u && g_i2c[1].lcnt == 198u);
    CHECK("i2c/init GPIO14/15 的 FUNCSEL", funcsel_of(14u) == ZL_RP_GPIO_FUNC_I2C &&
                                               funcsel_of(15u) == ZL_RP_GPIO_FUNC_I2C);
    /* 非法引脚/频率要点名 */
    CHECK("i2c/init GPIO0（表里是 SDA 不是 SCL）→ panic",
          CALL_PANIC(zl_i2c_init_pin(0u, 0u, 100000u)) == 1);
    CHECK("i2c/init GPIO2（I2C1 SDA）→ panic", CALL_PANIC(zl_i2c_init_pin(0u, 2u, 100000u)) == 1);
    CHECK("i2c/init 端口不是 GPIO → panic", CALL_PANIC(zl_i2c_init_pin(7u, 5u, 100000u)) == 1);
    CHECK("i2c/init 频率 5kHz → panic", CALL_PANIC(zl_i2c_init_pin(0u, 5u, 5000u)) == 1);
    CHECK("i2c/init 频率 1MHz → panic", CALL_PANIC(zl_i2c_init_pin(0u, 5u, 1000000u)) == 1);
  }

  /* ══ 5. I2C：事务（逐字节事务日志）════════════════════════════════════════ */
  {
    reset_all();
    zl_i2c_init_pin(0u, 5u, 100000u);
    static const uint8_t rd[2] = {0xDEu, 0xADu};
    slave_up(0x50u, rd, 2u);
    g_i2c[0].log_len = 0u;
    g_i2c[0].log[0] = 0;
    uint8_t w[3] = {0x00u, 0x11u, 0x22u};
    int rc = zl_i2c_write_pin(0u, 5u, 0x50u, w, 3u);
    printf("i2c/写 3 字节 rc=%d log=%s\n", rc, g_i2c[0].log);
    CHECK("i2c/write rc = 0", rc == ZL_I2C_OK);
    CHECK("i2c/write 事务形状 = S a0W 00 11 22 P", strcmp(g_i2c[0].log, "S a0W 00 11 22 P") == 0);

    slave_up(0x50u, rd, 2u);
    g_i2c[0].log_len = 0u;
    g_i2c[0].log[0] = 0;
    uint8_t rb[2] = {0u, 0u};
    rc = zl_i2c_read_pin(0u, 5u, 0x50u, rb, 2u);
    printf("i2c/读 2 字节 rc=%d log=%s 数据=%02x %02x\n", rc, g_i2c[0].log, rb[0], rb[1]);
    CHECK("i2c/read rc = 0", rc == ZL_I2C_OK);
    CHECK("i2c/read 事务形状 = S a0R r r P", strcmp(g_i2c[0].log, "S a0R r r P") == 0);
    CHECK("i2c/read 数据 = DE AD", rb[0] == 0xDEu && rb[1] == 0xADu);

    slave_up(0x50u, rd, 2u);
    g_i2c[0].log_len = 0u;
    g_i2c[0].log[0] = 0;
    uint8_t w1[1] = {0xD0u};
    uint8_t rr[2] = {0u, 0u};
    rc = zl_i2c_write_read_pin(0u, 5u, 0x50u, w1, 1u, rr, 2u);
    printf("i2c/写-读 rc=%d log=%s 数据=%02x %02x（重复起始）\n", rc, g_i2c[0].log, rr[0], rr[1]);
    CHECK("i2c/write_read rc = 0", rc == ZL_I2C_OK);
    CHECK("i2c/write_read 有重复起始（Sr）", strstr(g_i2c[0].log, "Sr a0R") != 0);
    CHECK("i2c/write_read 数据 = DE AD", rr[0] == 0xDEu && rr[1] == 0xADu);

    g_i2c[0].log_len = 0u;
    g_i2c[0].log[0] = 0;
    slave_up(0x50u, rd, 2u);
    rc = zl_i2c_probe_pin(0u, 5u, 0x50u);
    printf("i2c/probe 有器件 rc=%d log=%s（probe 的事务形状 S a0 00 P）\n", rc, g_i2c[0].log);
    CHECK("i2c/probe 有器件 → 1", rc == 1);
    CHECK("i2c/probe 有器件：S a0W 00 P", strcmp(g_i2c[0].log, "S a0W 00 P") == 0);

    /* 无器件（地址不匹配 ⇒ 模型回地址 NACK）*/
    g_i2c[0].log_len = 0u;
    g_i2c[0].log[0] = 0;
    rc = zl_i2c_probe_pin(0u, 5u, 0x51u);
    printf("i2c/probe 无器件 rc=%d log=%s\n", rc, g_i2c[0].log);
    CHECK("i2c/probe 无器件 → 0（NACK 是答案，不是错误）", rc == 0);

    /* 0 字节读：不发事务 */
    g_i2c[0].log_len = 0u;
    g_i2c[0].log[0] = 0;
    CHECK("i2c/read 0 字节 = Ok 且不发事务",
          zl_i2c_read_pin(0u, 5u, 0x50u, 0, 0u) == ZL_I2C_OK && g_i2c[0].log_len == 0u);
  }

  /* ══ 6. I2C：具名错误路径（12+ 条）════════════════════════════════════════ */
  {
    reset_all();
    /* 未初始化：IC_ENABLE 没开 */
    uint8_t b[1] = {0x01u};
    CHECK("i2c/错误：未初始化 → not-init",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_NOT_INIT);
    CHECK("i2c/错误：not-init 的名字", strcmp(zl_i2c_error_name(ZL_I2C_ERR_NOT_INIT), "not-init") == 0);
    /* 不是总线脚 */
    CHECK("i2c/错误：GPIO0 不是 SCL → no-bus",
          zl_i2c_write_pin(0u, 0u, 0x50u, b, 1u) == ZL_I2C_ERR_NO_BUS);

    zl_i2c_init_pin(0u, 5u, 100000u);
    slave_up(0x50u, 0, 0u);

    /* 每个"卡住某一点"的用例都从干净的总线状态开始（上一笔超时会把模型留在半路上）*/
#define FRESH_BUS()                                                                                \
  do {                                                                                             \
    reset_all();                                                                                   \
    zl_i2c_init_pin(0u, 5u, 100000u);                                                              \
    slave_up(0x50u, 0, 0u);                                                                        \
  } while (0)
    g_stall = STALL_BUSY;
    FRESH_BUS();
    g_stall = STALL_BUSY;
    CHECK("i2c/错误：总线忙 → timeout-busy",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_TIMEOUT_BUSY);
    FRESH_BUS();
    g_stall = STALL_START;
    CHECK("i2c/错误：START 发不出 → timeout-start",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_TIMEOUT_START);
    FRESH_BUS();
    g_stall = STALL_ADDR;
    CHECK("i2c/错误：地址阶段不结束 → timeout-addr",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_TIMEOUT_ADDR);
    FRESH_BUS();
    g_stall = STALL_TXE;
    CHECK("i2c/错误：发送 FIFO 满 → timeout-txe",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_TIMEOUT_TXE);
    FRESH_BUS();
    g_stall = STALL_TFE;
    CHECK("i2c/错误：最后一字节发不完 → timeout-btf",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_TIMEOUT_BTF);
    FRESH_BUS();
    g_stall = STALL_RFNE;
    uint8_t rb[1] = {0u};
    CHECK("i2c/错误：读不回来 → timeout-rxne",
          zl_i2c_read_pin(0u, 5u, 0x50u, rb, 1u) == ZL_I2C_ERR_TIMEOUT_RXNE);
    FRESH_BUS();
    g_stall = STALL_STOP;
    CHECK("i2c/错误：STOP 后总线不空闲 → timeout-stop",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_TIMEOUT_STOP);
    g_stall = STALL_NONE;
#undef FRESH_BUS

    reset_all();
    zl_i2c_init_pin(0u, 5u, 100000u);
    g_i2c[0].slave_addr = 0x50u;
    g_i2c[0].nak_addr = 1;
    CHECK("i2c/错误：地址 NACK → nack-addr",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_NACK_ADDR);
    g_i2c[0].nak_addr = 0;
    g_i2c[0].nak_data = 1;
    CHECK("i2c/错误：数据 NACK → nack-data",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_NACK_DATA);
    g_i2c[0].nak_data = 0;
    g_i2c[0].arb_lost = 1;
    CHECK("i2c/错误：仲裁丢失 → arbitration-lost",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_ARLO);
    g_i2c[0].arb_lost = 0;
    g_i2c[0].master_dis = 1;
    CHECK("i2c/错误：其它中止（MASTER_DIS）→ bus-error",
          zl_i2c_write_pin(0u, 5u, 0x50u, b, 1u) == ZL_I2C_ERR_BERR);
    g_i2c[0].master_dis = 0;
    g_i2c[0].rx_over_inject = 1;
    uint8_t rb2[2] = {0u, 0u};
    CHECK("i2c/错误：接收溢出 → overrun",
          zl_i2c_read_pin(0u, 5u, 0x50u, rb2, 2u) == ZL_I2C_ERR_OVR);
    /* 名字逐条对账（Rust 侧也有一份，夹具这里再自证一遍）*/
    CHECK("i2c/错误：nack-addr 的名字", strcmp(zl_i2c_error_name(ZL_I2C_ERR_NACK_ADDR), "nack-addr") == 0);
    CHECK("i2c/错误：overrun 的名字", strcmp(zl_i2c_error_name(ZL_I2C_ERR_OVR), "overrun") == 0);
  }

  /* ══ 7. SPI：初始化 + 传输 + 错误路径 ═════════════════════════════════════ */
  {
    reset_all();
    zl_spi_init_pin(0u, 2u, 1000000u, 0u, 0u); /* SCK=GPIO2 ⇒ MOSI=3 / MISO=4（SPI0）*/
    spi_sim *m = &g_spi[0];
    /* 132 MHz / 1 MHz：CPSDVSR = 2、postdiv = 66 ⇒ SCR = 65 */
    CHECK("spi/init CPSDVSR = 2", m->cpsr == 2u);
    CHECK("spi/init SCR = 65（postdiv 66）", ((m->cr0 & ZL_RP_SPI_CR0_SCR_BITS) >>
                                              ZL_RP_SPI_CR0_SCR_LSB) == 65u);
    CHECK("spi/init DSS = 8 位", ((m->cr0 & 0xFu) >> ZL_RP_SPI_CR0_DSS_LSB) == ZL_RP_SPI_CR0_DSS_8BIT);
    CHECK("spi/init FRF = 0（SPI 帧）", ((m->cr0 >> ZL_RP_SPI_CR0_FRF_LSB) & 0x3u) == 0u);
    CHECK("spi/init 主机 + 使能", (m->cr1 & (1u << ZL_RP_SPI_CR1_MS_LSB)) != 0u &&
                                      (m->cr1 & (1u << ZL_RP_SPI_CR1_SSE_LSB)) != 0u);
    CHECK("spi/init 三个脚 FUNCSEL = SPI", funcsel_of(2u) == ZL_RP_GPIO_FUNC_SPI &&
                                               funcsel_of(3u) == ZL_RP_GPIO_FUNC_SPI &&
                                               funcsel_of(4u) == ZL_RP_GPIO_FUNC_SPI);
    CHECK("spi/init 焊盘 = 输入使能", pad_of(3u) == (1u << ZL_RP_PAD_IE_LSB));
    /* 模式与 SCR */
    reset_all();
    zl_spi_init_pin(0u, 10u, 4000000u, 3u, 0u); /* SPI1：SCK=10 ⇒ MOSI=11 / MISO=12 */
    CHECK("spi/init mode3 ⇒ CPOL=1/CPHA=1", ((g_spi[1].cr0 >> ZL_RP_SPI_CR0_SPO_LSB) & 1u) == 1u &&
                                                ((g_spi[1].cr0 >> ZL_RP_SPI_CR0_SPH_LSB) & 1u) == 1u);
    CHECK("spi/init mode3 落在 SPI1（基址选择）", g_spi[1].cr1 != 0u && g_spi[0].cr1 == 0u);
    reset_all();
    zl_spi_init_pin(0u, 18u, 100000u, 1u, 0u);
    CHECK("spi/init mode1 ⇒ CPOL=0/CPHA=1", ((g_spi[0].cr0 >> ZL_RP_SPI_CR0_SPO_LSB) & 1u) == 0u &&
                                                ((g_spi[0].cr0 >> ZL_RP_SPI_CR0_SPH_LSB) & 1u) == 1u);
    /* 非法参数点名 */
    CHECK("spi/init GPIO6（SCK+2 跨实例）→ panic", CALL_PANIC(zl_spi_init_pin(0u, 6u, 1000000u, 0u, 0u)) == 1);
    CHECK("spi/init 不是 SCK 的脚 → panic", CALL_PANIC(zl_spi_init_pin(0u, 0u, 1000000u, 0u, 0u)) == 1);
    CHECK("spi/init mode 4 → panic", CALL_PANIC(zl_spi_init_pin(0u, 2u, 1000000u, 4u, 0u)) == 1);
    CHECK("spi/init lsb_first → panic（PL022 没有位序位）",
          CALL_PANIC(zl_spi_init_pin(0u, 2u, 1000000u, 0u, 1u)) == 1);
    CHECK("spi/init 频率太快（> clk）→ panic", CALL_PANIC(zl_spi_init_pin(0u, 2u, 200000000u, 0u, 0u)) == 1);

    /* 传输：MOSI/MISO 逐字节 */
    reset_all();
    zl_spi_init_pin(0u, 2u, 1000000u, 0u, 0u);
    static const uint8_t miso[4] = {0xDEu, 0xADu, 0xBEu, 0xEFu};
    g_spi[0].miso_len = 4u;
    memcpy(g_spi[0].miso_script, miso, 4u);
    uint8_t tx[4] = {0x01u, 0x02u, 0x03u, 0x04u};
    uint8_t rx[4] = {0u, 0u, 0u, 0u};
    int rc = zl_spi_transfer_pin(0u, 2u, tx, rx, 4u);
    printf("spi/MOSI 序列逐字节 = %s，MISO = %02x %02x %02x %02x rc=%d\n", g_spi[0].mosi_log, rx[0],
           rx[1], rx[2], rx[3], rc);
    CHECK("spi/transfer rc = 0", rc == ZL_SPI_OK);
    CHECK("spi/transfer MOSI = 01 02 03 04", strcmp(g_spi[0].mosi_log, "01 02 03 04") == 0);
    CHECK("spi/transfer MISO = DE AD BE EF",
          rx[0] == 0xDEu && rx[1] == 0xADu && rx[2] == 0xBEu && rx[3] == 0xEFu);
    /* tx = NULL ⇒ 发 0xFF（"只读时钟"）*/
    reset_all();
    zl_spi_init_pin(0u, 2u, 1000000u, 0u, 0u);
    uint8_t rx2[2] = {0u, 0u};
    CHECK("spi/transfer tx=NULL 发 FF", zl_spi_transfer_pin(0u, 2u, 0, rx2, 2u) == ZL_SPI_OK &&
                                            strcmp(g_spi[0].mosi_log, "ff ff") == 0);
    /* write（丢掉回读）*/
    uint8_t tx2[2] = {0xA5u, 0x5Au};
    CHECK("spi/write rc = 0 且 MOSI 对", zl_spi_write_pin(0u, 2u, tx2, 2u) == ZL_SPI_OK &&
                                            strcmp(g_spi[0].mosi_log, "ff ff a5 5a") == 0);
    CHECK("spi/transfer 0 字节 = Ok", zl_spi_transfer_pin(0u, 2u, 0, 0, 0u) == ZL_SPI_OK);

    /* 错误路径 */
    reset_all();
    CHECK("spi/错误：未初始化 → not-init",
          zl_spi_write_pin(0u, 2u, tx2, 2u) == ZL_SPI_ERR_NOT_INIT);
    CHECK("spi/错误：GPIO6 不是 SCK → no-bus",
          zl_spi_write_pin(0u, 6u, tx2, 2u) == ZL_SPI_ERR_NO_BUS);
    zl_spi_init_pin(0u, 2u, 1000000u, 0u, 0u);
    g_stall = STALL_SPI_TNF;
    CHECK("spi/错误：发送 FIFO 满 → timeout-txe",
          zl_spi_write_pin(0u, 2u, tx2, 2u) == ZL_SPI_ERR_TIMEOUT_TXE);
    g_stall = STALL_SPI_RNE;
    CHECK("spi/错误：收不到 → timeout-rxne",
          zl_spi_write_pin(0u, 2u, tx2, 2u) == ZL_SPI_ERR_TIMEOUT_RXNE);
    g_stall = STALL_SPI_BSY;
    CHECK("spi/错误：移位器一直忙 → timeout-bsy",
          zl_spi_write_pin(0u, 2u, tx2, 2u) == ZL_SPI_ERR_TIMEOUT_BSY);
    g_stall = STALL_SPI_RFF;
    CHECK("spi/错误：接收 FIFO 满 → overrun", zl_spi_write_pin(0u, 2u, tx2, 2u) == ZL_SPI_ERR_OVR);
    g_stall = STALL_NONE;
    CHECK("spi/错误：MODF 的名字在（本包不会产出）",
          strcmp(zl_spi_error_name(ZL_SPI_ERR_MODF), "mode-fault") == 0);
  }

  /* ══ 8. ADC：初始化 / 通道 / 启动 / 读回 / 错误 ═════════════════════════════ */
  {
    reset_all();
    g_adc_script[0] = 0x111u;
    g_adc_script[1] = 0x333u;
    g_adc_script[2] = 0x555u;
    g_adc_script[3] = 0xFFFu;
    zl_adc_init_pin(0u, 27u);
    CHECK("adc/init CS.EN = 1", (g_adc_cs & 1u) != 0u);
    CHECK("adc/init CS.READY = 1", (g_adc_cs & (1u << ZL_RP_ADC_CS_READY_LSB)) != 0u);
    CHECK("adc/init 焊盘 IE=0/OD=1", pad_of(27u) == (1u << ZL_RP_PAD_OD_LSB));
    uint16_t v = zl_adc_read_pin(0u, 27u);
    printf("adc/单次转换读回脚本值 0x%03x（通道 %u）\n", (unsigned)v, (unsigned)g_adc_ainsel_seen);
    CHECK("adc/read GPIO27 → AINSEL = 1", g_adc_ainsel_seen == 1u);
    CHECK("adc/read 读回脚本值 0x333", v == 0x333u);
    CHECK("adc/read 触发了一次转换", g_adc_starts == 1u);
    CHECK("adc/read GPIO26 → 0x111", zl_adc_read_pin(0u, 26u) == 0x111u);
    CHECK("adc/read GPIO29 → 0xFFF", zl_adc_read_pin(0u, 29u) == 0xFFFu);
    CHECK("adc/read 的 AINSEL 逐次跟着脚走", g_adc_ainsel_seen == 3u &&
                                               ((g_adc_cs & ZL_RP_ADC_CS_AINSEL_BITS) >>
                                                ZL_RP_ADC_CS_AINSEL_LSB) == 3u);
    CHECK("adc/init GPIO25（没有通道）→ panic", CALL_PANIC(zl_adc_init_pin(0u, 25u)) == 1);
    CHECK("adc/read GPIO30（没有通道）→ panic", CALL_PANIC(zl_adc_read_pin(0u, 30u)) == 1);
    g_adc_err = 1;
    CHECK("adc/错误：CS.ERR ⇒ 点名停机（不返回未定义值）",
          CALL_PANIC(zl_adc_read_pin(0u, 26u)) == 1 && g_panic_caught == 1);
    g_adc_err = 0;
    g_adc_never_ready = 1;
    CHECK("adc/错误：转换超时 ⇒ 点名停机", CALL_PANIC(zl_adc_read_pin(0u, 26u)) == 1);
    g_adc_never_ready = 0;
    /* 换算：0xFFF/3.3V ⇒ 3299mV；0x800 ⇒ 1650mV；0 ⇒ 0 */
    printf("adc/mv 4095@3300 = %u, 2048@3300 = %u\n", (unsigned)zl_rp_adc_mv(4095u, 3300u),
           (unsigned)zl_rp_adc_mv(2048u, 3300u));
    CHECK("adc/mv 4095@3300 = 3299", zl_rp_adc_mv(4095u, 3300u) == 3299u);
    CHECK("adc/mv 2048@3300 = 1650", zl_rp_adc_mv(2048u, 3300u) == 1650u);
    CHECK("adc/mv 0 = 0", zl_rp_adc_mv(0u, 3300u) == 0u);
    CHECK("adc/mv 高 4 位被忽略（0xBFFF ⇒ 同 0xFFF）", zl_rp_adc_mv(0xBFFFu, 3300u) == 3299u);

    /* ── 扩展接口（2026-11-02）：可配分辨率 + 连续转换 ── */
    g_adc_script[1] = 0xABCu;
    zl_adc_init_pin_ex(0u, 27u, 10u, 0u);
    CHECK("adc_ex/10 位读回 = 脚本值右移 2 位（0xABC>>2 = 0x2AF）",
          zl_adc_read_pin_ex(0u, 27u, 10u) == 0x2AFu);
    zl_adc_init_pin_ex(0u, 27u, 12u, 0u);
    CHECK("adc_ex/12 位（满分辨率）读回原样 0xABC", zl_adc_read_pin_ex(0u, 27u, 12u) == 0xABCu);
    zl_adc_init_pin_ex(0u, 27u, 0u, 1u);
    CHECK("adc_ex/连续 ⇒ CS.START_MANY(bit3) 置起",
          (g_adc_cs & (1u << ZL_RP_ADC_CS_START_MANY_LSB)) != 0u);
    CHECK("adc_ex/连续第一次读 = 最新值 0xABC", zl_adc_read_pin_ex(0u, 27u, 0u) == 0xABCu);
    CHECK("adc_ex/连续第二次读仍是 0xABC 且 START_MANY 没被清",
          zl_adc_read_pin_ex(0u, 27u, 0u) == 0xABCu &&
              (g_adc_cs & (1u << ZL_RP_ADC_CS_START_MANY_LSB)) != 0u);
    zl_adc_init_pin_ex(0u, 27u, 0u, 0u);
    CHECK("adc_ex/切回单次 ⇒ CS.START_MANY 清掉",
          (g_adc_cs & (1u << ZL_RP_ADC_CS_START_MANY_LSB)) == 0u);
    CHECK("adc_ex/分辨率 13 位超过硬件 ⇒ panic",
          CALL_PANIC(zl_adc_init_pin_ex(0u, 27u, 13u, 0u)) == 1);
  }

  /* ══ 9. GPIO / 节拍回归（本批不许碰坏既有行为）════════════════════════════ */
  {
    reset_all();
    zl_gpio_init_pin(0u, 25u);
    CHECK("gpio/init 输出 FUNCSEL = SIO", funcsel_of(25u) == ZL_RP_GPIO_FUNC_SIO);
    CHECK("gpio/init 输出使能置位",
          (*sim_cell(ZL_RP_SIO_BASE + ZL_RP_GPIO_OE_SET) & (1u << 25)) != 0u);
    zl_gpio_write_pin(0u, 25u, 1u);
    CHECK("gpio/write 1 → OUT_SET(25)", *sim_cell(ZL_RP_SIO_BASE + ZL_RP_GPIO_OUT_SET) == (1u << 25));
    zl_gpio_write_pin(0u, 25u, 0u);
    CHECK("gpio/write 0 → OUT_CLR(25)", *sim_cell(ZL_RP_SIO_BASE + ZL_RP_GPIO_OUT_CLR) == (1u << 25));
    zl_gpio_init_input_pin(0u, 14u, ZL_PULL_UP);
    CHECK("gpio/init 输入带上拉（PUE，且 IE=1）",
          (pad_of(14u) & ((1u << ZL_RP_PAD_PUE_LSB) | (1u << ZL_RP_PAD_IE_LSB))) ==
              ((1u << ZL_RP_PAD_PUE_LSB) | (1u << ZL_RP_PAD_IE_LSB)));
    *sim_cell(ZL_RP_SIO_BASE + ZL_RP_GPIO_IN) = (1u << 14);
    CHECK("gpio/read 读的是 SIO.GPIO_IN", zl_gpio_read_pin(0u, 14u) == 1u);
    CHECK("gpio/read 别的位为 0", zl_gpio_read_pin(0u, 13u) == 0u);
    CHECK("gpio/错误：GPIO30 → panic", CALL_PANIC(zl_gpio_init_pin(0u, 30u)) == 1);
    CHECK("gpio/错误：端口 3 → panic", CALL_PANIC(zl_gpio_init_pin(3u, 1u)) == 1);

    /* 节拍：1 kHz（ALARM0 = now + 1000，INTE.bit0 放行）*/
    reset_all();
    g_timer_step = 0u;
    g_timer_us = 500u;
    zl_chip_tick_init(1000u);
    CHECK("tick/init 放行 ALARM0（INTE.bit0）",
          (*sim_cell(ZL_RP_TIMER0_BASE + ZL_RP_TIMER_INTE) & 1u) != 0u);
    CHECK("tick/init ALARM0 = now + 1000",
          *sim_cell(ZL_RP_TIMER0_BASE + ZL_RP_TIMER_ALARM0) == 1500u);
    CHECK("tick/错误：hz 不是 1000 → panic", CALL_PANIC(zl_chip_tick_init(2000u)) == 1);
    g_timer_us = 1234567u;
    CHECK("tick/ms = µs/1000", zl_chip_tick_ms() == 1234u);
  }

  printf("SUMMARY pass=%d fail=%d\n", g_pass, g_fail);
  return (g_fail == 0) ? 0 : 1;
}
