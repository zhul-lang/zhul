/* 假外设夹具：在**宿主上真跑** STM32F103C8T6 芯片包的 `registers.c`（不是复制品、不是替身实现）。
 *
 * 编译/运行由 `crates/zl/tests/hal_stm32f103.rs` 负责（`cc -I <芯片包> -I <运行时>` + 运行结果）。
 *
 * 原理：`registers.c` 里每一次寄存器访问都走 `ZL_HW_R` / `ZL_HW_W`（真机档 = 一次 volatile 访存，
 * 零开销）。本夹具把这两个宏指向 `zl_sim_read()` / `zl_sim_write()`：
 *   · 地址 → **假寄存器文件**（RAM 里的 32 位字数组，按外设基址分块）；
 *   · 对 I2C / SPI / USART / ADC 这几块，写入会**驱动一个设备模型**（从机状态机、移位寄存器、
 *     接收队列、EOC/SWSTART…），于是被测代码的轮询能看到真实的标志位变化。
 *
 * 这给出的是**逐字节**证据：I2C 的起始/地址/寄存器/数据/停止、SPI 的 MOSI 序列、USART 的收发、
 * PWM 的 PSC/ARR/CCR、ADC 的通道/采样时间，以及每条错误路径的**具名错误码**。
 *
 * 断言全部打印 `PASS <名字>` / `FAIL <名字>`，最后打印 `SUMMARY pass=N fail=M`；`main` 的返回码
 * = 是否有失败（0 = 全过）。Rust 侧再核对「pass 数 == 期望值」，避免"什么都没跑也算通过"。
 */
#include <setjmp.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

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

/* ── panic 捕获（芯片包用 zl_panic 做"不静默"失败；这里把消息记下来给断言核对）── */
static jmp_buf g_panic_env;
static char g_panic_msg[256];
static int g_panic_caught;

/* ── 假寄存器文件（每块 0x400 字节）──────────────────────────────────────────── */
#define SIM_WORDS 0x100u

typedef struct {
  uint32_t base;
  uint32_t words[SIM_WORDS];
} sim_block;

/* 外设基址（与 `registers.h` 的 `#define ZL_*` 相同：这类"地址事实"在这里再写一遍是**故意的** ——
 * 断言不能与被测对象共用同一个宏，否则宏错了两边一起错）。 */
#define BASE_RCC 0x40021000u
#define BASE_AFIO 0x40010000u
#define BASE_GPIOA 0x40010800u
#define BASE_GPIOB 0x40010C00u
#define BASE_GPIOC 0x40011000u
#define BASE_ADC1 0x40012400u
#define BASE_USART1 0x40013800u
#define BASE_I2C1 0x40005400u
#define BASE_I2C2 0x40005800u
#define BASE_SPI1 0x40013000u
#define BASE_SPI2 0x40003800u
#define BASE_TIM2 0x40000000u
#define BASE_TIM3 0x40000400u

/* 寄存器偏移（同样按 RM0008/SVD 手写一遍，见芯片包 registers.c 的 svd 行号） */
#define OFF_RCC_CFGR 0x04u
#define OFF_RCC_APB2ENR 0x18u
#define OFF_RCC_APB1ENR 0x1Cu
#define OFF_GPIO_CRL 0x00u
#define OFF_GPIO_CRH 0x04u
#define OFF_GPIO_IDR 0x08u
#define OFF_GPIO_ODR 0x0Cu
#define OFF_GPIO_BSRR 0x10u
#define OFF_USART_SR 0x00u
#define OFF_USART_DR 0x04u
#define OFF_USART_BRR 0x08u
#define OFF_USART_CR1 0x0Cu
#define OFF_I2C_CR1 0x00u
#define OFF_I2C_CR2 0x04u
#define OFF_I2C_DR 0x10u
#define OFF_I2C_SR1 0x14u
#define OFF_I2C_SR2 0x18u
#define OFF_I2C_CCR 0x1Cu
#define OFF_I2C_TRISE 0x20u
#define OFF_SPI_CR1 0x00u
#define OFF_SPI_CR2 0x04u
#define OFF_SPI_SR 0x08u
#define OFF_SPI_DR 0x0Cu
#define OFF_ADC_SR 0x00u
#define OFF_ADC_CR2 0x08u
#define OFF_ADC_SMPR1 0x0Cu
#define OFF_ADC_SMPR2 0x10u
#define OFF_ADC_SQR1 0x2Cu
#define OFF_ADC_SQR3 0x34u
#define OFF_ADC_DR 0x4Cu
#define OFF_TIM_CR1 0x00u
#define OFF_TIM_EGR 0x14u
#define OFF_TIM_CCMR1 0x18u
#define OFF_TIM_CCMR2 0x1Cu
#define OFF_TIM_CCER 0x20u
#define OFF_TIM_PSC 0x28u
#define OFF_TIM_ARR 0x2Cu
#define OFF_TIM_CCR1 0x34u
#define OFF_TIM_CCR2 0x38u
#define OFF_TIM_CCR3 0x3Cu
#define OFF_TIM_CCR4 0x40u

/* I2C 的 SR1/SR2 位（RM0008 第 26 章） */
#define SR1_SB (1u << 0)
#define SR1_ADDR (1u << 1)
#define SR1_BTF (1u << 2)
#define SR1_RXNE (1u << 6)
#define SR1_TXE (1u << 7)
#define SR1_AF (1u << 10)
#define SR2_MSL (1u << 0)
#define SR2_BUSY (1u << 1)
#define CR1_START (1u << 8)
#define CR1_STOP (1u << 9)
#define CR1_ACK (1u << 10)
#define CR1_SWRST (1u << 15)

/* SPI 的 SR 位（RM0008 第 28 章） */
#define SPI_SR_RXNE (1u << 0)
#define SPI_SR_TXE (1u << 1)
#define SPI_SR_MODF (1u << 5)
#define SPI_SR_OVR (1u << 6)
#define SPI_SR_BSY (1u << 7)

/* USART 的 SR 位（RM0008 §27） */
#define USART_SR_TXE (1u << 7)
#define USART_SR_TC (1u << 6)
#define USART_SR_RXNE (1u << 5)

typedef struct {
  uint32_t base;
  uint32_t regs[SIM_WORDS];
  /* I2C 从机模型 */
  int i2c_present;      /* 0 = 这条总线上没有从机（地址阶段回 NACK） */
  uint8_t i2c_addr7;    /* 从机的 7 位地址 */
  uint8_t i2c_mem[256]; /* AT24C02 的 256 字节存储（其它器件当"寄存器组"用） */
  uint8_t i2c_ptr;      /* 器件内部字地址指针 */
  int i2c_state;        /* 0=空闲 1=等地址 2=主发（写）3=主收（读）*/
  int i2c_active;       /* 1 = 本机被寻址 */
  int i2c_first_data;   /* 刚发完地址，下一个是"字地址" */
  int i2c_sr1_read;
  int i2c_busy_stuck;   /* 1 = BUSY 永不落（总线被拉死） */
  int i2c_no_sb;        /* 1 = START 之后 SB 永不置位 */
  int i2c_ack_busy;     /* 写周期忙：接下来 N 次地址探测回 NACK */
  int i2c_arm_ack_busy; /* 下一笔写事务完成（STOP）后，把 i2c_ack_busy 装成这个值 */
  char i2c_tag[96];     /* 事务日志：S=起始 R=重复起始 A=地址 W=写数据 r=读数据 P=停止 */
  uint8_t i2c_val[96];
  int i2c_nlog;
  int i2c_starts;
  int i2c_restarts;
  int i2c_stops;
  /* SPI 模型 */
  const uint8_t *spi_miso;
  int spi_miso_n;
  int spi_n;
  int spi_ovr;
  int spi_modf;
  uint8_t spi_tx[64];
  int spi_ntx;
  /* USART 模型 */
  const uint8_t *uart_rx;
  int uart_rx_n;
  int uart_rxp;
  uint8_t uart_tx[64];
  int uart_ntx;
  uint32_t uart_err;
  int uart_sr_read;
  /* ADC 模型 */
  uint16_t adc_sample;
  int adc_eoc;
  uint16_t adc_dr;
  /* 定时器/PWM 只当寄存器文件用（断言看最终值）*/
} sim_dev;

static sim_dev g_devs[] = {
    {.base = BASE_RCC},
    {.base = BASE_AFIO},
    {.base = BASE_GPIOA},
    {.base = BASE_GPIOB},
    {.base = BASE_GPIOC},
    {.base = BASE_ADC1},
    {.base = BASE_USART1},
    {.base = BASE_I2C1},
    {.base = BASE_I2C2},
    {.base = BASE_SPI1},
    {.base = BASE_SPI2},
    {.base = BASE_TIM2},
    {.base = BASE_TIM3},
};
#define NDEVS (int)(sizeof(g_devs) / sizeof(g_devs[0]))

static sim_dev *dev_of(uint32_t base) {
  for (int i = 0; i < NDEVS; i++) {
    if (g_devs[i].base == base) {
      return &g_devs[i];
    }
  }
  return NULL;
}

/* ── 内核寄存器（DWT / DEMCR）：芯片包用 `#ifndef` 让夹具改写这三个宏 ── */
static uint32_t g_core_dwt_ctrl;
static uint32_t g_core_demcr;
static uint32_t g_cycles;
static uint32_t g_cycle_step = 72u; /* 每次读 +72 = 72MHz 下 1µs（假读数）*/

static uint32_t zl_sim_cycles(void) {
  uint32_t v = g_cycles;
  g_cycles += g_cycle_step;
  return v;
}

/* ── 把 `registers.c` 的寄存器访问接到这里 ────────────────────────────────────── */
static uint32_t g_last_addr;
static uint32_t g_unknown_hits;

static sim_dev *dev_for(uint32_t addr, uint32_t *off) {
  for (int i = 0; i < NDEVS; i++) {
    if (addr >= g_devs[i].base && addr < g_devs[i].base + SIM_WORDS * 4u) {
      *off = addr - g_devs[i].base;
      return &g_devs[i];
    }
  }
  return NULL;
}

static void i2c_log(sim_dev *d, char tag, uint8_t val) {
  if (d->i2c_nlog < (int)sizeof(d->i2c_tag)) {
    d->i2c_tag[d->i2c_nlog] = tag;
    d->i2c_val[d->i2c_nlog] = val;
    d->i2c_nlog++;
  }
}

static void i2c_reset(sim_dev *d) {
  d->i2c_state = 0;
  d->i2c_active = 0;
  d->i2c_first_data = 0;
  d->i2c_sr1_read = 0;
  d->i2c_nlog = 0;
  d->i2c_starts = 0;
  d->i2c_restarts = 0;
  d->i2c_stops = 0;
  d->i2c_ptr = 0;
  d->i2c_ack_busy = 0;
  d->i2c_arm_ack_busy = 0;
  d->regs[OFF_I2C_SR1 / 4] = SR1_TXE; /* 复位后 TxE=1（RM0008：发送数据寄存器空）*/
  d->regs[OFF_I2C_SR2 / 4] = 0;
}

/* I2C 的 DR 写入：地址阶段 / 数据阶段 / 重复起始之后 */
static void i2c_write_dr(sim_dev *d, uint8_t byte) {
  if (d->i2c_state == 1) { /* 地址阶段 */
    uint8_t addr7 = (uint8_t)(byte >> 1);
    int rd = (byte & 1u) != 0u;
    i2c_log(d, 'A', byte);
    if (d->i2c_ack_busy > 0) {
      d->i2c_ack_busy--;
      d->regs[OFF_I2C_SR1 / 4] |= SR1_AF;
      d->i2c_state = 0;
      return;
    }
    if (!d->i2c_present || addr7 != d->i2c_addr7) {
      d->regs[OFF_I2C_SR1 / 4] |= SR1_AF;
      d->i2c_state = 0;
      return;
    }
    d->i2c_active = 1;
    d->regs[OFF_I2C_SR1 / 4] |= SR1_ADDR;
    d->regs[OFF_I2C_SR1 / 4] &= ~SR1_BTF;
    if (rd) {
      d->i2c_state = 3;
      d->regs[OFF_I2C_SR1 / 4] &= ~SR1_RXNE; /* ADDR 清掉之后才有第一个字节 */
    } else {
      d->i2c_state = 2;
      d->i2c_first_data = 1;
      d->regs[OFF_I2C_SR1 / 4] |= SR1_TXE;
    }
    return;
  }
  if (d->i2c_state == 2) { /* 主发：第一个字节是字地址，其余是数据 */
    i2c_log(d, 'W', byte);
    if (d->i2c_first_data) {
      d->i2c_ptr = byte;
      d->i2c_first_data = 0;
    } else {
      d->i2c_mem[d->i2c_ptr] = byte;
      d->i2c_ptr = (uint8_t)((d->i2c_ptr & 0xF8u) | ((d->i2c_ptr + 1u) & 0x07u)); /* 页内回绕 */
    }
    d->regs[OFF_I2C_SR1 / 4] &= ~SR1_BTF; /* 写 DR 清 BTF（RM0008）*/
    d->regs[OFF_I2C_SR1 / 4] |= SR1_TXE | SR1_BTF;
  }
}

static uint32_t i2c_read_dr(sim_dev *d) {
  uint8_t v = 0;
  if (d->i2c_state == 3) {
    v = d->i2c_mem[d->i2c_ptr];
    d->i2c_ptr = (uint8_t)(d->i2c_ptr + 1u); /* 连续读：指针 +1，256 处回绕 */
    i2c_log(d, 'r', v);
    d->regs[OFF_I2C_SR1 / 4] &= ~SR1_RXNE; /* 读 DR 清 RXNE（RM0008）*/
    if ((d->regs[OFF_I2C_CR1 / 4] & CR1_ACK) != 0u) {
      d->regs[OFF_I2C_SR1 / 4] |= SR1_RXNE; /* 还有下一个字节 */
    }
  }
  return (uint32_t)v;
}

static void i2c_write_cr1(sim_dev *d, uint32_t val) {
  if ((val & CR1_SWRST) != 0u) {
    i2c_reset(d);
    d->regs[OFF_I2C_CR1 / 4] = 0;
    return;
  }
  if ((val & CR1_START) != 0u) {
    if (d->i2c_state != 0 && d->i2c_state != 1) {
      d->i2c_restarts++;
      i2c_log(d, 'R', 0);
    } else {
      d->i2c_starts++;
      i2c_log(d, 'S', 0);
    }
    d->i2c_state = 1;
    d->i2c_active = 0;
    if (d->i2c_no_sb == 0) {
      d->regs[OFF_I2C_SR1 / 4] |= SR1_SB;
    }
    if (d->i2c_busy_stuck == 0) {
      d->regs[OFF_I2C_SR2 / 4] |= SR2_MSL | SR2_BUSY;
    } else {
      d->regs[OFF_I2C_SR2 / 4] |= SR2_MSL | SR2_BUSY;
    }
    val &= ~CR1_START; /* 硬件在 SB 置位后清 START */
  }
  if ((val & CR1_STOP) != 0u) {
    d->i2c_stops++;
    i2c_log(d, 'P', 0);
    if (d->i2c_arm_ack_busy > 0) {
      d->i2c_ack_busy = d->i2c_arm_ack_busy;
      d->i2c_arm_ack_busy = 0;
    }
    d->i2c_state = 0;
    d->i2c_active = 0;
    if (d->i2c_busy_stuck == 0) {
      d->regs[OFF_I2C_SR2 / 4] &= ~(SR2_MSL | SR2_BUSY);
    }
    val &= ~CR1_STOP; /* 硬件在检测到停止条件后清 STOP */
  }
  d->regs[OFF_I2C_CR1 / 4] = val;
}

/* ── 读 ── */
static uint32_t zl_sim_read(uint32_t addr) {
  uint32_t off = 0;
  sim_dev *d = dev_for(addr, &off);
  g_last_addr = addr;
  if (d == NULL) {
    g_unknown_hits++;
    fprintf(stderr, "fake: 读未映射地址 0x%08x\n", addr);
    return 0;
  }
  if (d->base == BASE_I2C1 || d->base == BASE_I2C2) {
    if (off == OFF_I2C_SR1) {
      d->i2c_sr1_read = 1;
      return d->regs[off / 4];
    }
    if (off == OFF_I2C_SR2) {
      if (d->i2c_sr1_read != 0) {
        /* 读 SR1 再读 SR2 ⇒ 清 ADDR（RM0008）；主收时第一个字节就绪 */
        d->i2c_sr1_read = 0;
        d->regs[OFF_I2C_SR1 / 4] &= ~SR1_ADDR;
        if (d->i2c_state == 3 && d->i2c_active != 0) {
          d->regs[OFF_I2C_SR1 / 4] |= SR1_RXNE;
        }
      }
      return d->regs[off / 4];
    }
    if (off == OFF_I2C_DR) {
      return i2c_read_dr(d);
    }
    return d->regs[off / 4];
  }
  if (d->base == BASE_SPI1 || d->base == BASE_SPI2) {
    if (off == OFF_SPI_DR) {
      uint32_t v = d->regs[OFF_SPI_DR / 4];
      d->regs[OFF_SPI_SR / 4] &= ~SPI_SR_RXNE;
      d->regs[OFF_SPI_SR / 4] &= ~SPI_SR_BSY;
      return v;
    }
    if (off == OFF_SPI_SR) {
      uint32_t sr = d->regs[OFF_SPI_SR / 4];
      if (d->spi_ovr != 0) {
        sr |= SPI_SR_OVR;
      }
      if (d->spi_modf != 0) {
        sr |= SPI_SR_MODF;
      }
      return sr;
    }
    return d->regs[off / 4];
  }
  if (d->base == BASE_USART1) {
    if (off == OFF_USART_SR) {
      uint32_t sr = USART_SR_TXE | USART_SR_TC; /* 假模型是瞬时的：永远可写、永远发完 */
      if (d->uart_rxp < d->uart_rx_n) {
        sr |= USART_SR_RXNE;
      }
      sr |= (d->uart_err & 0xFu);
      d->uart_sr_read = 1;
      return sr;
    }
    if (off == OFF_USART_DR) {
      uint32_t v = 0;
      if (d->uart_sr_read != 0) {
        d->uart_err = 0; /* 读 SR 再读 DR ⇒ 清 PE/FE/NE/ORE（RM0008 §27）*/
        d->uart_sr_read = 0;
      }
      if (d->uart_rxp < d->uart_rx_n) {
        v = d->uart_rx[d->uart_rxp++];
      }
      return v;
    }
    return d->regs[off / 4];
  }
  if (d->base == BASE_ADC1) {
    if (off == OFF_ADC_SR) {
      /* 连续模式（CR2.CONT[1]=1）：模型认为"上一轮转换已完成" ⇒ EOC 恒置；
       * 单次模式：按 SWSTART 是否触发过。 */
      if ((d->regs[OFF_ADC_CR2 / 4] & (1u << 1)) != 0u) {
        return 2u;
      }
      return d->adc_eoc != 0 ? 2u : 0u; /* EOC[1] */
    }
    if (off == OFF_ADC_DR) {
      uint32_t v = d->adc_dr;
      if ((d->regs[OFF_ADC_CR2 / 4] & (1u << 1)) == 0u) {
        d->adc_eoc = 0; /* 单次：读 DR 清 EOC */
      }
      return v;
    }
    return d->regs[off / 4];
  }
  return d->regs[off / 4];
}

/* ── 写 ── */
static void zl_sim_write(uint32_t addr, uint32_t val) {
  uint32_t off = 0;
  sim_dev *d = dev_for(addr, &off);
  g_last_addr = addr;
  if (d == NULL) {
    g_unknown_hits++;
    fprintf(stderr, "fake: 写未映射地址 0x%08x = 0x%08x\n", addr, val);
    return;
  }
  if (d->base == BASE_I2C1 || d->base == BASE_I2C2) {
    if (off == OFF_I2C_CR1) {
      i2c_write_cr1(d, val);
      return;
    }
    if (off == OFF_I2C_DR) {
      i2c_write_dr(d, (uint8_t)(val & 0xFFu));
      d->regs[OFF_I2C_DR / 4] = val & 0xFFu; /* 主发时 DR 保留最后写入值（断言用）*/
      return;
    }
    if (off == OFF_I2C_SR1) {
      /* 写 0 清 AF/BERR/ARLO/OVR（其余位只读）*/
      d->regs[OFF_I2C_SR1 / 4] &= val;
      return;
    }
    d->regs[off / 4] = val;
    return;
  }
  if (d->base == BASE_SPI1 || d->base == BASE_SPI2) {
    if (off == OFF_SPI_DR) {
      uint8_t byte = (uint8_t)(val & 0xFFu);
      if (d->spi_ntx < (int)sizeof(d->spi_tx)) {
        d->spi_tx[d->spi_ntx++] = byte;
      }
      /* 移位寄存器：写进来一个字节就"换出"一个字节（MISO 脚本），置 RXNE/TXE/BSY */
      d->regs[OFF_SPI_DR / 4] =
          (d->spi_miso_n > 0) ? d->spi_miso[(d->spi_n++) % d->spi_miso_n] : 0xFFu;
      d->regs[OFF_SPI_SR / 4] |= SPI_SR_RXNE | SPI_SR_TXE | SPI_SR_BSY;
      return;
    }
    d->regs[off / 4] = val;
    return;
  }
  if (d->base == BASE_USART1) {
    if (off == OFF_USART_DR) {
      if (d->uart_ntx < (int)sizeof(d->uart_tx)) {
        d->uart_tx[d->uart_ntx++] = (uint8_t)(val & 0xFFu);
      }
      d->regs[OFF_USART_DR / 4] = val & 0x1FFu;
      return;
    }
    d->regs[off / 4] = val;
    return;
  }
  if (d->base == BASE_ADC1) {
    d->regs[off / 4] = val;
    if (off == OFF_ADC_CR2) {
      if ((val & (1u << 22)) != 0u) { /* SWSTART：一次转换立刻完成 */
        d->adc_eoc = 1;
        d->adc_dr = d->adc_sample;
        d->regs[OFF_ADC_CR2 / 4] &= ~(1u << 22);
      }
      if ((val & (1u << 3)) != 0u) { /* RSTCAL：模型立即完成 */
        d->regs[OFF_ADC_CR2 / 4] &= ~(1u << 3);
      }
      if ((val & (1u << 2)) != 0u) { /* CAL：模型立即完成 */
        d->regs[OFF_ADC_CR2 / 4] &= ~(1u << 2);
      }
    }
    return;
  }
  if (d->base == BASE_GPIOA || d->base == BASE_GPIOB || d->base == BASE_GPIOC) {
    if (off == OFF_GPIO_BSRR) {
      /* BSRR 低 16 位单次置位、高 16 位单次清位（RM0008 §9.1.5）*/
      uint32_t odr = d->regs[OFF_GPIO_ODR / 4];
      odr |= (val & 0xFFFFu);
      odr &= ~(val >> 16);
      d->regs[OFF_GPIO_ODR / 4] = odr;
      return;
    }
  }
  d->regs[off / 4] = val;
}

/* ── 被测源码（真实现，一行未改）───────────────────────────────────────────── */
#define ZL_HW_R(addr) zl_sim_read((uint32_t)(uintptr_t)(addr))
#define ZL_HW_W(addr, val) zl_sim_write((uint32_t)(uintptr_t)(addr), (uint32_t)(val))
#define ZL_CHIP_HOST_TEST 1 /* 关掉 `cpsid/cpsie`（宿主上没有这两条指令）*/
#define ZL_DWT_CTRL (g_core_dwt_ctrl)
#define ZL_DWT_CYCCNT (zl_sim_cycles())
#define ZL_DEMCR (g_core_demcr)

#include "registers.c"
#include "devices/at24c02.c"

/* 运行时那三个符号（真机档由 zl_rt_bare.c 提供；这里只给能链接的最小实现）*/
volatile u32 zl_tick_ms;
void zl_tick_isr(void) { zl_tick_ms++; }

void zl_panic(const char *msg) {
  snprintf(g_panic_msg, sizeof(g_panic_msg), "%s", msg != NULL ? msg : "(null)");
  g_panic_caught = 1;
  longjmp(g_panic_env, 1);
}

/* ── 夹具辅助 ───────────────────────────────────────────────────────────────── */
static uint32_t regs_read(uint32_t base, uint32_t off) {
  sim_dev *d = dev_of(base);
  return d != NULL ? d->regs[off / 4] : 0u;
}

static sim_dev *i2c_dev(int bus) { return dev_of(bus == 0 ? BASE_I2C1 : BASE_I2C2); }

static void i2c_log_dump(const char *label, sim_dev *d) {
  printf("  [%s] log=", label);
  for (int i = 0; i < d->i2c_nlog; i++) {
    printf("%c%02X ", d->i2c_tag[i], d->i2c_val[i]);
  }
  printf("(starts=%d restarts=%d stops=%d)\n", d->i2c_starts, d->i2c_restarts, d->i2c_stops);
}

/* `tags` 里每个字符对应 `val` 里的一个字节；长度 = strlen(tags) */
static int i2c_log_is(sim_dev *d, const char *tags, const uint8_t *vals) {
  int n = (int)strlen(tags);
  if (d->i2c_nlog != n) {
    return 0;
  }
  for (int i = 0; i < n; i++) {
    if (d->i2c_tag[i] != tags[i] || d->i2c_val[i] != vals[i]) {
      return 0;
    }
  }
  return 1;
}

/* 引脚配置的 4 位（CRL 管 0..7、CRH 管 8..15；RM0008 §9.1.4）*/
static uint32_t pin_cfg(uint32_t gpio_base, int bit) {
  uint32_t word = regs_read(gpio_base, bit < 8 ? OFF_GPIO_CRL : OFF_GPIO_CRH);
  int idx = bit < 8 ? bit : bit - 8;
  return (word >> (idx * 4)) & 0xFu;
}

/* 期望某段代码 panic，且消息里含 `needle` */
#define EXPECT_PANIC(name, needle, stmt)                                                           \
  do {                                                                                             \
    g_panic_caught = 0;                                                                            \
    g_panic_msg[0] = '\0';                                                                          \
    if (setjmp(g_panic_env) == 0) {                                                                 \
      stmt;                                                                                         \
      printf("  (没有停机，消息为空)\n");                                                            \
      CHECK(name, 0);                                                                                \
    } else {                                                                                          \
      printf("  panic: %s\n", g_panic_msg);                                                           \
      CHECK(name, strstr(g_panic_msg, needle) != NULL);                                              \
    }                                                                                                \
  } while (0)

int main(void) {
  /* ══ 0. 内核态：DWT 周期计数器（µs 延时）══════════════════════════════════ */
  {
    /* ① 计数器不计数时必须点名停机（不是返回一个假延时）*/
    g_cycle_step = 0u;
    EXPECT_PANIC("delay/不计数就停机", "DWT 周期计数器没有在计数", zl_delay_init());
    g_cycle_step = 72u;
    g_cycles = 0u;
    /* ② 正常：打开 TRCENA + CYCCNTENA，延时 1000µs 必须凑够 72000 个周期 */
    zl_delay_init();
    CHECK("delay/打开 DEMCR.TRCENA", (g_core_demcr & (1u << 24)) != 0u);
    CHECK("delay/打开 DWT_CTRL.CYCCNTENA", (g_core_dwt_ctrl & 1u) != 0u);
    {
      uint32_t before = g_cycles;
      zl_delay_us(1000u);
      printf("  delay_us(1000) 消耗假周期 %u（期望 >= 72000）\n", g_cycles - before);
      CHECK("delay/1000us 至少 72000 周期", (g_cycles - before) >= 72000u);
    }
    {
      uint32_t before = g_cycles;
      zl_delay_us(0u);
      CHECK("delay/0us 不消耗周期", g_cycles == before);
    }
    /* ③ 分块：`us > 1000` 时每块 ≤1ms（`chunk = us > 1000 ? 1000 : us`），
     * 这样 `us × 周期/微秒` 永远不溢出 u32。2500µs 必须至少 180000 个假周期
     * ——既证明"真的等够了"，也证明**超过分块上界的值没有溢出成一个小数**。 */
    {
      uint32_t before = g_cycles;
      zl_delay_us(2500u);
      printf("  delay_us(2500) 消耗假周期 %u（期望 >= 180000，分块 3 次）\n",
             g_cycles - before);
      CHECK("delay/2500us 分块后至少 180000 周期", (g_cycles - before) >= 180000u);
    }
    {
      /* ④ 极大值也不许在分块乘法里溢出：1_000_000µs（=1s）至少 72 000 000 周期 */
      uint32_t before = g_cycles;
      zl_delay_us(1000000u);
      printf("  delay_us(1000000) 消耗假周期 %u（期望 >= 72000000）\n",
             g_cycles - before);
      CHECK("delay/1000000us 至少 72000000 周期", (g_cycles - before) >= 72000000u);
    }
  }

  /* ══ 1. USART：波特率、引脚复用、收发、错误位 ══════════════════════════════ */
  {
    const uint8_t rx_script[] = {0x41u, 0x42u, 0x43u};
    sim_dev *u = dev_of(BASE_USART1);
    u->uart_rx = rx_script;
    u->uart_rx_n = (int)sizeof(rx_script);
    u->uart_rxp = 0;
    u->uart_ntx = 0;

    zl_uart_init_pin(ZL_PORT_A, 9, 115200u);
    u->uart_rxp = 0; /* init 里的「读 SR + 读 DR」按 RM0008 会丢一个已收字节；这里重新装脚本 */
    printf("  BRR=0x%03X CR1=0x%04X\n", regs_read(BASE_USART1, OFF_USART_BRR),
           regs_read(BASE_USART1, OFF_USART_CR1));
    CHECK("uart/BRR=625（72MHz/115200 的分数编码）",
          regs_read(BASE_USART1, OFF_USART_BRR) == 625u);
    CHECK("uart/CR1=UE|TE|RE", regs_read(BASE_USART1, OFF_USART_CR1) == (u32)((1u << 13) | (1u << 3) | (1u << 2)));
    CHECK("uart/PA9 配成复用推挽 0xB", pin_cfg(BASE_GPIOA, 9) == 0xBu);
    CHECK("uart/PA10 配成浮空输入 0x4", pin_cfg(BASE_GPIOA, 10) == 0x4u);
    CHECK("uart/APB2ENR.USART1(bit14)", (regs_read(BASE_RCC, OFF_RCC_APB2ENR) & (1u << 14)) != 0u);

    CHECK("uart/TXE 恒可写", zl_uart_tx_ready_pin(ZL_PORT_A, 9) == 1);
    zl_uart_tx_byte_pin(ZL_PORT_A, 9, 0x4Fu);
    zl_uart_tx_byte_pin(ZL_PORT_A, 9, 0x4Bu);
    printf("  TX=%02X %02X\n", u->uart_tx[0], u->uart_tx[1]);
    CHECK("uart/发出两个字节逐字节对账",
          u->uart_ntx == 2 && u->uart_tx[0] == 0x4Fu && u->uart_tx[1] == 0x4Bu);
    zl_uart_tx_flush_pin(ZL_PORT_A, 9); /* TC 一直置位：不超时 */
    CHECK("uart/tx_flush（等 TC）", 1);

    CHECK("uart/RXNE 就绪", zl_uart_rx_ready_pin(ZL_PORT_A, 9) == 1);
    CHECK("uart/收到 0x41", zl_uart_rx_byte_pin(ZL_PORT_A, 9) == 0x41);
    CHECK("uart/收到 0x42", zl_uart_rx_byte_pin(ZL_PORT_A, 10) == 0x42); /* 绑 RX 脚也认 */
    CHECK("uart/收到 0x43", zl_uart_rx_byte_pin(ZL_PORT_A, 9) == 0x43);
    CHECK("uart/没有更多数据时返回 -1", zl_uart_rx_byte_pin(ZL_PORT_A, 9) == -1);

    u->uart_err = 0xFu; /* PE|FE|NE|ORE 全置 */
    printf("  error_bits=0x%X\n", (unsigned)zl_uart_error_bits_pin(ZL_PORT_A, 9));
    CHECK("uart/错误位 PE|FE|NE|ORE", zl_uart_error_bits_pin(ZL_PORT_A, 9) == 0xF);
    zl_uart_clear_errors_pin(ZL_PORT_A, 9);
    CHECK("uart/清错误位（读 SR + 读 DR）", zl_uart_error_bits_pin(ZL_PORT_A, 9) == 0);

    EXPECT_PANIC("uart/波特率为 0 点名停机", "串口波特率不能为 0",
                 zl_uart_init_pin(ZL_PORT_A, 9, 0u));
    EXPECT_PANIC("uart/非串口引脚点名停机", "该引脚不是串口", zl_uart_init_pin(ZL_PORT_C, 13, 115200u));
  }

  /* ══ 2. I2C + AT24C02（逐字节事务）════════════════════════════════════════ */
  {
    sim_dev *bus = i2c_dev(0);
    zl_at24c02_t eeprom;
    uint8_t payload[10] = {0x11u, 0x22u, 0x33u, 0x44u, 0x55u, 0x66u, 0x77u, 0x88u, 0x99u, 0xAAu};
    uint8_t back[10];

    memset(bus->i2c_mem, 0, sizeof(bus->i2c_mem));
    bus->i2c_present = 1;
    bus->i2c_addr7 = 0x50u;
    bus->i2c_ack_busy = 0;

    zl_at24c02_init(&eeprom, ZL_PORT_B, 6, 0x50u, 100000u);
    printf("  I2C1 CCR=%u TRISE=%u CR2.FREQ=%u CR1=0x%04X\n",
           (unsigned)regs_read(BASE_I2C1, OFF_I2C_CCR),
           (unsigned)regs_read(BASE_I2C1, OFF_I2C_TRISE),
           (unsigned)regs_read(BASE_I2C1, OFF_I2C_CR2),
           (unsigned)regs_read(BASE_I2C1, OFF_I2C_CR1));
    CHECK("i2c/CCR=180（36MHz 标准模式 100kHz）", regs_read(BASE_I2C1, OFF_I2C_CCR) == 180u);
    CHECK("i2c/TRISE=37（1000ns 上升时间 + 1）", regs_read(BASE_I2C1, OFF_I2C_TRISE) == 37u);
    CHECK("i2c/CR2.FREQ=36（APB1 的 MHz）", regs_read(BASE_I2C1, OFF_I2C_CR2) == 36u);
    CHECK("i2c/CR1=PE|ACK", regs_read(BASE_I2C1, OFF_I2C_CR1) == ((1u << 0) | (1u << 10)));
    CHECK("i2c/PB6(SCL) 复用开漏 0xF", pin_cfg(BASE_GPIOB, 6) == 0xFu);
    CHECK("i2c/PB7(SDA) 复用开漏 0xF", pin_cfg(BASE_GPIOB, 7) == 0xFu);
    CHECK("i2c/APB1ENR.I2C1(bit21)", (regs_read(BASE_RCC, OFF_RCC_APB1ENR) & (1u << 21)) != 0u);

    /* 单页写：4 字节 @0x00 —— 期望事务 = S A0 00 11 22 33 44 P，然后一次 ACK 轮询 S A0 P */
    i2c_reset(bus);
    {
      int rc = zl_at24c02_write(&eeprom, 0x00u, payload, 4u);
      static const char tags[] = "SAWWWWWPSAP";
      static const uint8_t vals[] = {0,   0xA0u, 0x00u, 0x11u, 0x22u, 0x33u,
                                     0x44u, 0,   0,    0xA0u, 0};
      printf("  write(0x00,4) rc=%d\n", rc);
      i2c_log_dump("write", bus);
      CHECK("i2c/写事务逐字节（S A0 00 11 22 33 44 P + ACK 轮询）",
            rc == 0 && i2c_log_is(bus, tags, vals));
      CHECK("i2c/写入的数据落进 0x00..0x03",
            bus->i2c_mem[0] == 0x11u && bus->i2c_mem[1] == 0x22u && bus->i2c_mem[2] == 0x33u &&
                bus->i2c_mem[3] == 0x44u);
    }

    /* 随机读：4 字节 @0x00 —— S A0 00 R A1 r r r r P */
    i2c_reset(bus);
    {
      int rc = zl_at24c02_read(&eeprom, 0x00u, back, 4u);
      static const char tags[] = "SAWRArrrrP";
      static const uint8_t vals[] = {0, 0xA0u, 0x00u, 0, 0xA1u, 0x11u, 0x22u, 0x33u, 0x44u, 0};
      printf("  read(0x00,4) rc=%d\n", rc);
      i2c_log_dump("read", bus);
      CHECK("i2c/读事务逐字节（写地址+重复起始+读地址+4 字节+停止）",
            rc == 0 && i2c_log_is(bus, tags, vals));
      CHECK("i2c/读回的数据与写入一致", back[0] == 0x11u && back[3] == 0x44u);
    }

    /* 语言层 `I2c.Master.write_read(addr, w, r)` 的形状：写 1 字节 → 重复起始 → 读 2 字节 */
    i2c_reset(bus);
    {
      static const uint8_t w[] = {0x05u};
      uint8_t r[2] = {0, 0};
      static const char tags[] = "SAWRArrP";
      static const uint8_t vals[] = {0, 0xA0u, 0x05u, 0, 0xA1u, 0x55u, 0x66u, 0};
      bus->i2c_mem[0x05] = 0x55u;
      bus->i2c_mem[0x06] = 0x66u;
      {
        int rc = zl_i2c_write_read_pin(ZL_PORT_B, 6, 0x50u, w, 1u, r, 2u);
        printf("  write_read rc=%d r=%02X %02X\n", rc, r[0], r[1]);
        i2c_log_dump("write_read", bus);
        CHECK("i2c/write_read 逐字节（写→重复起始→读）", rc == 0 && i2c_log_is(bus, tags, vals));
        CHECK("i2c/write_read 读回 0x55 0x66", r[0] == 0x55u && r[1] == 0x66u);
      }
    }

    /* 1 字节读（RM0008 主接收者的"方法 2"：先清 ACK 再清 ADDR）——纯读事务 */
    i2c_reset(bus);
    bus->i2c_ptr = 0x05u;
    {
      uint8_t one[1] = {0};
      static const char tags[] = "SArP";
      static const uint8_t vals[] = {0, 0xA1u, 0x55u, 0};
      int rc = zl_i2c_read_pin(ZL_PORT_B, 6, 0x50u, one, 1u);
      printf("  read 1 byte rc=%d v=%02X\n", rc, one[0]);
      i2c_log_dump("read1", bus);
      CHECK("i2c/1 字节读：S 0xA1 <data> P", rc == 0 && one[0] == 0x55u);
      CHECK("i2c/1 字节读的事务形状", i2c_log_is(bus, tags, vals));
    }

    /* 地址探测（语言层 `I2c.Master.probe`）：1 = 有应答、0 = 无应答 */
    i2c_reset(bus);
    CHECK("i2c/probe 有器件 ⇒ 1", zl_i2c_probe_pin(ZL_PORT_B, 6, 0x50u) == 1);
    i2c_reset(bus);
    CHECK("i2c/probe 无器件 ⇒ 0（NACK 是正常答案，不是错误）",
          zl_i2c_probe_pin(ZL_PORT_B, 6, 0x51u) == 0);

    /* 跨页写：10 字节 @0x04 ⇒ 4 字节 @0x04 + 6 字节 @0x08（两笔页写，各带一次 ACK 轮询）*/
    memset(bus->i2c_mem, 0, sizeof(bus->i2c_mem));
    i2c_reset(bus);
    bus->i2c_arm_ack_busy = 1; /* 第一笔写完后先忙一拍 ⇒ 驱动必须重试 ACK 轮询 */
    {
      int rc = zl_at24c02_write(&eeprom, 0x04u, payload, 10u);
      printf("  write(0x04,10) rc=%d starts=%d stops=%d\n", rc, bus->i2c_starts, bus->i2c_stops);
      CHECK("i2c/跨页写按 8 字节页切成两笔（starts=5 = 2 笔页写 + 3 次 ACK 轮询）",
            rc == 0 && bus->i2c_starts == 5);
      CHECK("i2c/跨页数据落点 0x04..0x0D",
            bus->i2c_mem[0x04] == 0x11u && bus->i2c_mem[0x07] == 0x44u &&
                bus->i2c_mem[0x08] == 0x55u && bus->i2c_mem[0x0D] == 0xAAu);
    }

    /* 地址回绕到 0x100 的越界必须点名（不静默截断）*/
    CHECK("at24c02/越界写被拒（0xFE+4 > 256）",
          zl_at24c02_write(&eeprom, 0xFEu, payload, 4u) == ZL_AT24C02_ERR_ARG);
    CHECK("at24c02/越界读被拒", zl_at24c02_read(&eeprom, 0xFEu, back, 4u) == ZL_AT24C02_ERR_ARG);

    /* 没有器件（地址不匹配）⇒ 具名错误码 NACK_ADDR */
    i2c_reset(bus);
    {
      int rc = zl_i2c_write_pin(ZL_PORT_B, 6, 0x51u, payload, 1u);
      printf("  write(0x51) rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/无应答 ⇒ nack-addr", rc == ZL_I2C_ERR_NACK_ADDR);
      CHECK("i2c/错误码有可读名", strcmp(zl_i2c_error_name(rc), "nack-addr") == 0);
    }

    /* 总线被拉死（BUSY 永不落）⇒ 具名超时，不是无限等 */
    i2c_reset(bus);
    bus->i2c_busy_stuck = 1;
    bus->regs[OFF_I2C_SR2 / 4] |= SR2_BUSY; /* 上电/上次异常遗留的"总线忙" */
    {
      int rc = zl_i2c_write_pin(ZL_PORT_B, 6, 0x50u, payload, 1u);
      printf("  busy stuck rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/总线忙超时 ⇒ timeout-busy", rc == ZL_I2C_ERR_TIMEOUT_BUSY);
    }
    bus->i2c_busy_stuck = 0;
    i2c_reset(bus);
    /* 软复位自恢复：SWRST 之后总线回到可用状态（返回 0 = 成功）*/
    CHECK("i2c/recover（CR1.SWRST）后可用", zl_i2c_recover_pin(ZL_PORT_B, 6) == ZL_I2C_OK);
    i2c_reset(bus);

    /* START 发不出去（SB 不置位）⇒ 具名超时 */
    bus->i2c_no_sb = 1;
    {
      int rc = zl_i2c_write_pin(ZL_PORT_B, 6, 0x50u, payload, 1u);
      printf("  no-sb rc=%d (%s)\n", rc, zl_i2c_error_name(rc));
      CHECK("i2c/START 超时 ⇒ timeout-start", rc == ZL_I2C_ERR_TIMEOUT_START);
    }
    bus->i2c_no_sb = 0;

    /* 没初始化就用（I2C2 从没 init 过）⇒ not-init */
    CHECK("i2c/未初始化 ⇒ not-init",
          zl_i2c_write_pin(ZL_PORT_B, 10, 0x50u, payload, 1u) == ZL_I2C_ERR_NOT_INIT);
    CHECK("i2c/不是 SCL 的脚 ⇒ no-bus",
          zl_i2c_write_pin(ZL_PORT_C, 13, 0x50u, payload, 1u) == ZL_I2C_ERR_NO_BUS);

    /* 写周期一直忙 ⇒ AT24C02 的 ACK 轮询超时（不是笼统的 I2C 错误）*/
    bus->i2c_arm_ack_busy = 1000; /* 写完之后器件一直忙（内部擦写不完）*/
    {
      int rc = zl_at24c02_write(&eeprom, 0x00u, payload, 1u);
      printf("  ack timeout rc=%d last_i2c=%s\n", rc, zl_i2c_error_name(zl_at24c02_last_i2c()));
      CHECK("at24c02/写周期超时 ⇒ ack-timeout", rc == ZL_AT24C02_ERR_ACK_TIMEOUT);
    }
    bus->i2c_ack_busy = 0;

    /* 频率不可表示 ⇒ 点名停机（不写一个错的分频）*/
    EXPECT_PANIC("i2c/频率超出 400kHz 点名停机", "I2C 频率不可表示",
                 zl_i2c_init_pin(ZL_PORT_B, 6, 500000u));
    EXPECT_PANIC("i2c/不是 I2C 的 SCL 点名停机", "该引脚不是 I2C 的 SCL",
                 zl_i2c_init_pin(ZL_PORT_C, 13, 100000u));
  }

  /* ══ 3. SPI：模式/位序/分频/MOSI 序列 ═══════════════════════════════════════ */
  {
    static const uint8_t miso[] = {0xDEu, 0xADu, 0xBEu};
    static const uint8_t tx[] = {0x01u, 0x02u, 0x03u};
    uint8_t rx[3] = {0, 0, 0};
    sim_dev *spi = dev_of(BASE_SPI1);
    spi->regs[OFF_SPI_SR / 4] = SPI_SR_TXE; /* 复位后 TXE=1（RM0008 第 28 章）*/
    dev_of(BASE_SPI2)->regs[OFF_SPI_SR / 4] = SPI_SR_TXE;
    spi->spi_miso = miso;
    spi->spi_miso_n = (int)sizeof(miso);
    spi->spi_n = 0;
    spi->spi_ntx = 0;
    spi->spi_ovr = 0;
    spi->spi_modf = 0;

    zl_spi_init_pin(ZL_PORT_A, 5, 1000000u, ZL_SPI_MODE0, 0u);
    printf("  SPI1 CR1=0x%04X\n", regs_read(BASE_SPI1, OFF_SPI_CR1));
    {
      uint32_t cr1 = regs_read(BASE_SPI1, OFF_SPI_CR1);
      CHECK("spi/CR1.BR=6（72MHz/128 < 1MHz）", ((cr1 >> 3) & 0x7u) == 6u);
      CHECK("spi/CR1.MSTR|SSM|SSI|SPE",
            (cr1 & ((1u << 2) | (1u << 9) | (1u << 8) | (1u << 6))) ==
                ((1u << 2) | (1u << 9) | (1u << 8) | (1u << 6)));
      CHECK("spi/mode0：CPOL=0 CPHA=0 LSBFIRST=0",
            (cr1 & ((1u << 1) | (1u << 0) | (1u << 7))) == 0u);
    }
    CHECK("spi/PA5(SCK) 复用推挽 0xB", pin_cfg(BASE_GPIOA, 5) == 0xBu);
    CHECK("spi/PA7(MOSI) 复用推挽 0xB", pin_cfg(BASE_GPIOA, 7) == 0xBu);
    CHECK("spi/PA6(MISO) 浮空输入 0x4", pin_cfg(BASE_GPIOA, 6) == 0x4u);
    CHECK("spi/APB2ENR.SPI1(bit12)", (regs_read(BASE_RCC, OFF_RCC_APB2ENR) & (1u << 12)) != 0u);

    {
      int rc = zl_spi_transfer_pin(ZL_PORT_A, 5, tx, rx, 3u);
      printf("  MOSI=");
      for (int i = 0; i < spi->spi_ntx; i++) {
        printf("%02X ", spi->spi_tx[i]);
      }
      printf("MISO=%02X %02X %02X rc=%d\n", rx[0], rx[1], rx[2], rc);
      CHECK("spi/MOSI 序列逐字节", rc == 0 && spi->spi_ntx == 3 &&
                                       memcmp(spi->spi_tx, tx, 3) == 0);
      CHECK("spi/MISO 回读", rc == 0 && memcmp(rx, miso, 3) == 0);
    }

    /* SPI2（APB1，36MHz）：400kHz ⇒ BR=6（36MHz/128=281kHz）*/
    zl_spi_init_pin(ZL_PORT_B, 13, 400000u, ZL_SPI_MODE3, 1u);
    {
      uint32_t cr1 = regs_read(BASE_SPI2, OFF_SPI_CR1);
      printf("  SPI2 CR1=0x%04X\n", cr1);
      CHECK("spi/SPI2 BR=6（36MHz 的 APB1）", ((cr1 >> 3) & 0x7u) == 6u);
      CHECK("spi/mode3：CPOL=1 CPHA=1", (cr1 & ((1u << 1) | (1u << 0))) == ((1u << 1) | (1u << 0)));
      CHECK("spi/LSBFIRST=1", (cr1 & (1u << 7)) != 0u);
      CHECK("spi/APB1ENR.SPI2(bit14)", (regs_read(BASE_RCC, OFF_RCC_APB1ENR) & (1u << 14)) != 0u);
      CHECK("spi/PB13(SCK) 复用推挽 0xB", pin_cfg(BASE_GPIOB, 13) == 0xBu);
    }

    spi->spi_ovr = 1;
    CHECK("spi/接收溢出 ⇒ overrun",
          zl_spi_transfer_pin(ZL_PORT_A, 5, tx, rx, 1u) == ZL_SPI_ERR_OVR);
    spi->spi_ovr = 0;
    CHECK("spi/不是 SCK 的脚 ⇒ no-bus",
          zl_spi_transfer_pin(ZL_PORT_C, 13, tx, rx, 1u) == ZL_SPI_ERR_NO_BUS);
    EXPECT_PANIC("spi/模式 4 点名停机", "SPI 模式必须是 0..3",
                 zl_spi_init_pin(ZL_PORT_A, 5, 1000000u, 4u, 0u));
    EXPECT_PANIC("spi/频率太低点名停机", "SPI 频率太低",
                 zl_spi_init_pin(ZL_PORT_A, 5, 1000u, 0u, 0u));
  }

  /* ══ 4. PWM：PSC/ARR/CCR/引脚映射 ═══════════════════════════════════════════ */
  {
    zl_pwm_init_pin(ZL_PORT_A, 1, 1000u); /* PA1 = TIM2_CH2 */
    CHECK("pwm/PSC=71（72MHz → 1MHz 计数）", regs_read(BASE_TIM2, OFF_TIM_PSC) == 71u);
    CHECK("pwm/ARR=999（1kHz）", regs_read(BASE_TIM2, OFF_TIM_ARR) == 999u);
    CHECK("pwm/PA1 配复用推挽 0xB", pin_cfg(BASE_GPIOA, 1) == 0xBu);
    CHECK("pwm/CCMR1 的 OC2M=110（PWM 模式 1）+ OC2PE",
          ((regs_read(BASE_TIM2, OFF_TIM_CCMR1) >> 12) & 0x7u) == 0x6u &&
              (regs_read(BASE_TIM2, OFF_TIM_CCMR1) & (1u << 11)) != 0u);
    CHECK("pwm/CCER 的 CC2E 置起", (regs_read(BASE_TIM2, OFF_TIM_CCER) & (1u << 4)) != 0u);
    CHECK("pwm/CR1 的 CEN|ARPE", (regs_read(BASE_TIM2, OFF_TIM_CR1) & ((1u << 0) | (1u << 7))) ==
                                      ((1u << 0) | (1u << 7)));
    CHECK("pwm/APB1ENR.TIM2(bit0)", (regs_read(BASE_RCC, OFF_RCC_APB1ENR) & 1u) != 0u);

    zl_pwm_write_pin(ZL_PORT_A, 1, 1000u, 25u);
    CHECK("pwm/25% ⇒ CCR2=250", regs_read(BASE_TIM2, OFF_TIM_CCR2) == 250u);
    zl_pwm_write_pin(ZL_PORT_A, 1, 2000u, 50u);
    CHECK("pwm/换到 2kHz ⇒ ARR=499", regs_read(BASE_TIM2, OFF_TIM_ARR) == 499u);
    CHECK("pwm/2kHz 50% ⇒ CCR2=250", regs_read(BASE_TIM2, OFF_TIM_CCR2) == 250u);

    /* PB0 = TIM3_CH3 / PB1 = TIM3_CH4：不同定时器、不同通道 */
    zl_pwm_init_pin(ZL_PORT_B, 0, 500u);
    CHECK("pwm/PB0=TIM3_CH3 的 ARR=1999", regs_read(BASE_TIM3, OFF_TIM_ARR) == 1999u);
    CHECK("pwm/TIM3 的 CCMR2.OC3M=110（PWM 模式 1）",
          ((regs_read(BASE_TIM3, OFF_TIM_CCMR2) >> 4) & 0x7u) == 0x6u);
    CHECK("pwm/CCER 的 CC3E 置起", (regs_read(BASE_TIM3, OFF_TIM_CCER) & (1u << 8)) != 0u);
    CHECK("pwm/PB0 复用推挽 0xB", pin_cfg(BASE_GPIOB, 0) == 0xBu);
    zl_pwm_off_pin(ZL_PORT_B, 0);
    CHECK("pwm/关通道清 CC3E", (regs_read(BASE_TIM3, OFF_TIM_CCER) & (1u << 8)) == 0u);

    EXPECT_PANIC("pwm/占空比 101 点名停机", "PWM 占空比超出 0..100",
                 zl_pwm_write_pin(ZL_PORT_A, 1, 1000u, 101u));
    EXPECT_PANIC("pwm/频率 0 点名停机", "PWM 频率不可表示", zl_pwm_init_pin(ZL_PORT_A, 1, 0u));
    EXPECT_PANIC("pwm/不支持的引脚点名停机", "该引脚不支持 PWM", zl_pwm_init_pin(ZL_PORT_C, 13, 1000u));
  }

  /* ══ 4b. PWM 扩展接口：输出极性 invert（task-53）══════════════════════════════
   * CCER 每通道 4 位：CCxE = 组内 bit0、CCxP = 组内 bit1 ⇒ TIM2_CH2 的 CC2P = bit5、
   * TIM3_CH3 的 CC3P = bit9（出处见 chip.toml 的 [pwm] 注释 / SOURCE「PWM 极性事实」）。
   * 语义：invert != 0 ⇒ 置极性位（低电平有效）；invert == 0 ⇒ 清掉（高电平有效）；
   * 其余初始化（PSC/ARR/CCMR/CCxE）与老接口完全一致。 */
  {
    zl_pwm_init_pin_ex(ZL_PORT_A, 1, 1000u, 1u); /* PA1 = TIM2_CH2，反相 */
    CHECK("pwm_ex/PA1 反相 ⇒ CCER.CC2P(bit5) 置起",
          (regs_read(BASE_TIM2, OFF_TIM_CCER) & (1u << 5)) != 0u);
    CHECK("pwm_ex/PA1 反相 ⇒ CCER.CC2E(bit4) 仍置起（老配置没被破坏）",
          (regs_read(BASE_TIM2, OFF_TIM_CCER) & (1u << 4)) != 0u);
    CHECK("pwm_ex/PA1 反相 ⇒ 仍是 TIM2 的 1kHz（PSC=71/ARR=999）",
          regs_read(BASE_TIM2, OFF_TIM_PSC) == 71u && regs_read(BASE_TIM2, OFF_TIM_ARR) == 999u);

    zl_pwm_init_pin_ex(ZL_PORT_A, 1, 1000u, 0u); /* 非反相 ⇒ 清极性位 */
    CHECK("pwm_ex/PA1 非反相 ⇒ CCER.CC2P(bit5) 清掉",
          (regs_read(BASE_TIM2, OFF_TIM_CCER) & (1u << 5)) == 0u);
    CHECK("pwm_ex/PA1 非反相 ⇒ CCER.CC2E(bit4) 仍置起",
          (regs_read(BASE_TIM2, OFF_TIM_CCER) & (1u << 4)) != 0u);

    zl_pwm_init_pin_ex(ZL_PORT_B, 0, 500u, 1u); /* PB0 = TIM3_CH3，反相 ⇒ CC3P = bit9 */
    CHECK("pwm_ex/PB0 反相 ⇒ TIM3 CCER.CC3P(bit9) 置起",
          (regs_read(BASE_TIM3, OFF_TIM_CCER) & (1u << 9)) != 0u);
    CHECK("pwm_ex/PB0 反相 ⇒ TIM3 CCER.CC3E(bit8) 仍置起",
          (regs_read(BASE_TIM3, OFF_TIM_CCER) & (1u << 8)) != 0u);

    EXPECT_PANIC("pwm_ex/不支持的引脚点名停机（_ex 走同一校验）", "该引脚不支持 PWM",
                 zl_pwm_init_pin_ex(ZL_PORT_C, 13, 1000u, 1u));
  }

  /* ══ 5. ADC：通道/采样时间/单次转换 ═════════════════════════════════════════ */
  {
    sim_dev *adc = dev_of(BASE_ADC1);
    adc->adc_sample = 0x123u;
    zl_adc_init_pin(ZL_PORT_A, 6); /* PA6 = IN6 */
    printf("  CFGR=0x%08X SMPR2=0x%08X CR2=0x%08X\n", regs_read(BASE_RCC, OFF_RCC_CFGR),
           regs_read(BASE_ADC1, OFF_ADC_SMPR2), regs_read(BASE_ADC1, OFF_ADC_CR2));
    CHECK("adc/ADCPRE=10（PCLK2/6 = 12MHz < 14MHz）",
          ((regs_read(BASE_RCC, OFF_RCC_CFGR) >> 14) & 0x3u) == 0x2u);
    CHECK("adc/PA6 配模拟输入 0x0", pin_cfg(BASE_GPIOA, 6) == 0x0u);
    CHECK("adc/APB2ENR.ADC1(bit9)", (regs_read(BASE_RCC, OFF_RCC_APB2ENR) & (1u << 9)) != 0u);
    CHECK("adc/ADON 置起", (regs_read(BASE_ADC1, OFF_ADC_CR2) & 1u) != 0u);
    CHECK("adc/校准完成（RSTCAL/CAL 都已落）",
          (regs_read(BASE_ADC1, OFF_ADC_CR2) & ((1u << 3) | (1u << 2))) == 0u);
    CHECK("adc/SMPR2 的 SMP6=101（55.5 个 ADC 时钟）",
          ((regs_read(BASE_ADC1, OFF_ADC_SMPR2) >> (3 * 6)) & 0x7u) == 5u);
    CHECK("adc/SMPR2 的 SMP3 没被误改（以前写死通道 3）",
          ((regs_read(BASE_ADC1, OFF_ADC_SMPR2) >> (3 * 3)) & 0x7u) == 0u);

    {
      uint16_t v = zl_adc_read_pin(ZL_PORT_A, 6);
      printf("  ADC.Read(PA6)=0x%03X SQR3=0x%X SQR1=0x%08X CR2=0x%08X\n", v,
             regs_read(BASE_ADC1, OFF_ADC_SQR3), regs_read(BASE_ADC1, OFF_ADC_SQR1),
             regs_read(BASE_ADC1, OFF_ADC_CR2));
      CHECK("adc/单次转换读回 0x123", v == 0x123u);
      CHECK("adc/SQR3 = 通道 6", (regs_read(BASE_ADC1, OFF_ADC_SQR3) & 0x1Fu) == 6u);
      CHECK("adc/SQR1.L=0（规则序列长度 1）",
            ((regs_read(BASE_ADC1, OFF_ADC_SQR1) >> 20) & 0xFu) == 0u);
      CHECK("adc/EXTSEL=111（SWSTART）+ EXTTRIG",
            ((regs_read(BASE_ADC1, OFF_ADC_CR2) >> 17) & 0x7u) == 0x7u &&
                (regs_read(BASE_ADC1, OFF_ADC_CR2) & (1u << 20)) != 0u);
    }
    EXPECT_PANIC("adc/没有 ADC 通道的引脚点名停机", "该引脚没有 ADC 通道",
                 zl_adc_init_pin(ZL_PORT_C, 13));

    /* ── 5b. 扩展接口 `zl_adc_init_pin_ex`：可配分辨率 + 连续转换（2026-11-02）── */
    adc->adc_sample = 0xABCu; /* 12 位原始码 */
    {
      uint16_t v;
      /* ② 分辨率 10 位：固定 12 位硬件 ⇒ 读回右移 2 位（取高位、不缩放）*/
      zl_adc_init_pin_ex(ZL_PORT_A, 6, 10u, 0u);
      CHECK("adc_ex/单次 + 10 位 ⇒ CR2.CONT 仍为 0",
            (regs_read(BASE_ADC1, OFF_ADC_CR2) & (1u << 1)) == 0u);
      v = zl_adc_read_pin_ex(ZL_PORT_A, 6, 10u);
      CHECK("adc_ex/10 位读回 = 12 位原始码右移 2 位（0xABC>>2 = 0x2AF）", v == 0x2AFu);
      /* ③ 分辨率 12 位（= 硬件满分辨率）⇒ 原样 */
      zl_adc_init_pin_ex(ZL_PORT_A, 6, 12u, 0u);
      v = zl_adc_read_pin_ex(ZL_PORT_A, 6, 12u);
      CHECK("adc_ex/12 位（满分辨率）读回原样 0xABC", v == 0xABCu);
      /* ④ 连续转换：CR2.CONT=1 + 软件触发已启动；两次读都是"最新值"且不再每次重启序列 */
      zl_adc_init_pin_ex(ZL_PORT_A, 6, 0u, 1u);
      CHECK("adc_ex/连续 ⇒ CR2.CONT(bit1) 置起",
            (regs_read(BASE_ADC1, OFF_ADC_CR2) & (1u << 1)) != 0u);
      CHECK("adc_ex/连续 ⇒ SQR3 仍是通道 6",
            (regs_read(BASE_ADC1, OFF_ADC_SQR3) & 0x1Fu) == 6u);
      v = zl_adc_read_pin_ex(ZL_PORT_A, 6, 0u);
      CHECK("adc_ex/连续第一次读 = 最新值 0xABC", v == 0xABCu);
      v = zl_adc_read_pin_ex(ZL_PORT_A, 6, 0u);
      CHECK("adc_ex/连续第二次读 = 最新值 0xABC（读 DR 不会把 CONT 清掉）",
            v == 0xABCu && (regs_read(BASE_ADC1, OFF_ADC_CR2) & (1u << 1)) != 0u);
      /* ⑤ 切回单次：CONT 被清掉（同一引脚的模式切换）*/
      zl_adc_init_pin_ex(ZL_PORT_A, 6, 0u, 0u);
      CHECK("adc_ex/切回单次 ⇒ CR2.CONT 清掉",
            (regs_read(BASE_ADC1, OFF_ADC_CR2) & (1u << 1)) == 0u);
    }
    EXPECT_PANIC("adc_ex/分辨率 13 位超过硬件 ⇒ 点名停机", "分辨率超过硬件位数",
                 zl_adc_init_pin_ex(ZL_PORT_A, 6, 13u, 0u));
  }

  /* ══ 6. GPIO（回归：输出/输入/上下拉/IDR）══════════════════════════════════ */
  {
    sim_dev *g = dev_of(BASE_GPIOA);
    zl_gpio_init_pin(ZL_PORT_C, 13);
    CHECK("gpio/PC13 推挽输出 0x2", pin_cfg(BASE_GPIOC, 13) == 0x2u);
    zl_gpio_write_pin(ZL_PORT_C, 13, 1u);
    CHECK("gpio/BSRR 单次置位（ODR 位 13 = 1）",
          (regs_read(BASE_GPIOC, OFF_GPIO_ODR) & (1u << 13)) != 0u);
    zl_gpio_write_pin(ZL_PORT_C, 13, 0u);
    CHECK("gpio/BSRR 单次清位（ODR 位 13 = 0）",
          (regs_read(BASE_GPIOC, OFF_GPIO_ODR) & (1u << 13)) == 0u);
    zl_gpio_init_input_pin(ZL_PORT_A, 0, ZL_PULL_UP);
    CHECK("gpio/PA0 上拉输入 0x8", pin_cfg(BASE_GPIOA, 0) == 0x8u);
    CHECK("gpio/上拉 ⇒ ODR 置位", (regs_read(BASE_GPIOA, OFF_GPIO_ODR) & 1u) != 0u);
    g->regs[OFF_GPIO_IDR / 4] = (1u << 0); /* 假 IDR：PA0 为高 */
    CHECK("gpio/读 IDR（不是上次写入值）", zl_gpio_read_pin(ZL_PORT_A, 0) == 1u);
    g->regs[OFF_GPIO_IDR / 4] = 0u;
    CHECK("gpio/读 IDR 低电平", zl_gpio_read_pin(ZL_PORT_A, 0) == 0u);

    /* **开漏的寄存器位**（RM0008 §9.1.4 Table 20：CNF=01 + MODE=10 ⇒ 0x6）。
     * 这 3 条是"不再静默退化成推挽"的直接证据：同样是输出，4 位配置必须不同。 */
    zl_gpio_init_pin_od(ZL_PORT_B, 12);
    CHECK("gpio/PB12 开漏输出 0x6（CNF=01）", pin_cfg(BASE_GPIOB, 12) == 0x6u);
    zl_gpio_init_pin(ZL_PORT_B, 13);
    CHECK("gpio/PB13 推挽输出 0x2（同一颗芯片的对照）", pin_cfg(BASE_GPIOB, 13) == 0x2u);
    zl_gpio_write_pin(ZL_PORT_B, 12, 0u);
    CHECK("gpio/开漏仍写 ODR（0 = 强拉低，1 = 释放）",
          (regs_read(BASE_GPIOB, OFF_GPIO_ODR) & (1u << 12)) == 0u);
    /* 开漏下 IDR 仍反映引脚真实电平（外部上拉拉高 = 1；从机拉低 = 0）*/
    {
      sim_dev *gb = dev_of(BASE_GPIOB);
      gb->regs[OFF_GPIO_IDR / 4] = (1u << 12);
      CHECK("gpio/开漏读 IDR", zl_gpio_read_pin(ZL_PORT_B, 12) == 1u);
      gb->regs[OFF_GPIO_IDR / 4] = 0u;
    }
  }

  printf("\nSUMMARY pass=%d fail=%d unknown_hits=%u\n", g_pass, g_fail, g_unknown_hits);
  return g_fail == 0 ? 0 : 1;
}
