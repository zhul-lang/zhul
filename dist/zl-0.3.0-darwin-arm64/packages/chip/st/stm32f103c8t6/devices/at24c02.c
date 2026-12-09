/* AT24C02 的参考实现（器件事实与出处在 at24c02.h 的文件头；HAL 出处见 ../registers.c）*/
#include "at24c02.h"

static int zl_at24c02_last_rc; /* 最近一次底层 I2C 的具名错误码（0 = 成功） */

int zl_at24c02_last_i2c(void) { return zl_at24c02_last_rc; }

void zl_at24c02_init(zl_at24c02_t *dev, uint8_t scl_port, uint8_t scl_bit, uint8_t addr7,
                     uint32_t hz) {
  if (dev == 0) {
    zl_panic("AT24C02：dev 为空");
  }
  if (addr7 < ZL_AT24C02_ADDR_BASE || addr7 > ZL_AT24C02_ADDR_MAX) {
    zl_panic("AT24C02 的 7 位地址必须是 0x50..0x57（1010b + A2A1A0）");
  }
  dev->scl_port = scl_port;
  dev->scl_bit = scl_bit;
  dev->addr7 = addr7;
  zl_at24c02_last_rc = ZL_I2C_OK;
  zl_i2c_init_pin(scl_port, scl_bit, hz);
}

/* 写周期 ACK 轮询：器件在内部擦写（tWR ≤ 5ms）期间对地址不应答。
 * 用「零字节写」（START + 地址 + STOP）探测 —— 不应答就是器件还在忙，不是接线错。 */
static int at24c02_wait_ready(const zl_at24c02_t *dev) {
  uint32_t i;
  int rc = ZL_I2C_ERR_NACK_ADDR;
  for (i = 0; i < ZL_AT24C02_ACK_POLLS; i++) {
    rc = zl_i2c_write_pin(dev->scl_port, dev->scl_bit, dev->addr7, 0, 0u);
    if (rc == ZL_I2C_OK) {
      zl_at24c02_last_rc = ZL_I2C_OK;
      return ZL_AT24C02_OK;
    }
    if (rc != ZL_I2C_ERR_NACK_ADDR) {
      /* 不是"器件忙"那一类（超时/总线错误）—— 立刻上报，不把 32 次预算耗在别的问题上 */
      zl_at24c02_last_rc = rc;
      return ZL_AT24C02_ERR_I2C;
    }
    zl_delay_us(ZL_AT24C02_ACK_POLL_US);
  }
  zl_at24c02_last_rc = rc;
  return ZL_AT24C02_ERR_ACK_TIMEOUT;
}

int zl_at24c02_write(const zl_at24c02_t *dev, uint8_t mem_addr, const uint8_t *data, uint16_t n) {
  uint16_t done = 0;
  if (dev == 0 || (data == 0 && n != 0u)) {
    zl_panic("AT24C02：dev/data 为空");
  }
  if ((uint32_t)mem_addr + (uint32_t)n > ZL_AT24C02_BYTES) {
    return ZL_AT24C02_ERR_ARG; /* 越界：不静默截断（256 字节器件） */
  }
  while (done < n) {
    /* 按页切块：一次写的范围是 [mem_addr, 页边界)（AT24C02 的页写不跨页）*/
    uint32_t page_left = ZL_AT24C02_PAGE_BYTES - ((uint32_t)mem_addr % ZL_AT24C02_PAGE_BYTES);
    uint16_t chunk = (uint16_t)(n - done);
    int rc;
    if ((uint32_t)chunk > page_left) {
      chunk = (uint16_t)page_left;
    }
    rc = zl_i2c_write_reg_pin(dev->scl_port, dev->scl_bit, dev->addr7, mem_addr, data + done,
                              chunk);
    if (rc != ZL_I2C_OK) {
      zl_at24c02_last_rc = rc;
      return ZL_AT24C02_ERR_I2C;
    }
    if (at24c02_wait_ready(dev) != ZL_AT24C02_OK) {
      return ZL_AT24C02_ERR_ACK_TIMEOUT;
    }
    done = (uint16_t)(done + chunk);
    mem_addr = (uint8_t)(mem_addr + chunk); /* uint8_t 天然回绕到 0x00（256 字节器件）*/
  }
  return ZL_AT24C02_OK;
}

int zl_at24c02_read(const zl_at24c02_t *dev, uint8_t mem_addr, uint8_t *buf, uint16_t n) {
  int rc;
  if (dev == 0 || (buf == 0 && n != 0u)) {
    zl_panic("AT24C02：dev/buf 为空");
  }
  if ((uint32_t)mem_addr + (uint32_t)n > ZL_AT24C02_BYTES) {
    return ZL_AT24C02_ERR_ARG;
  }
  rc = zl_i2c_read_reg_pin(dev->scl_port, dev->scl_bit, dev->addr7, mem_addr, buf, n);
  if (rc != ZL_I2C_OK) {
    zl_at24c02_last_rc = rc;
    return ZL_AT24C02_ERR_I2C;
  }
  zl_at24c02_last_rc = ZL_I2C_OK;
  return ZL_AT24C02_OK;
}
