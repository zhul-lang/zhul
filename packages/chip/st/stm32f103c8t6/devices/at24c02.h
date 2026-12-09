/* AT24C02（2 Kbit I²C EEPROM）参考驱动 —— 挂在 HAL 的 I2C 上，用来证明「HAL 真的够用」。
 *
 * ── 器件事实（逐条有出处，来源见同目录 `../../SOURCE` 的「参考器件驱动」一段）──
 *   · 容量 256 字节 × 8 位（2 Kbit），页大小 **8 字节**
 *   · 器件地址 7 位：`1010` + `A2 A1 A0` ⇒ 0x50..0x57
 *   · 写周期 tWR ≤ 5ms：写完（STOP 之后）器件在内部擦写期间**不应答**，
 *     主机要「ACK 轮询」——反复发地址，直到应答（或超时 → 具名错误）
 *   · 页写：一次写不能跨页；**跨页的地址在页内回绕**（所以驱动按页切块，不依赖回绕）
 *   · 随机读：写「字地址」（dummy write）→ **重复起始** → 地址 + R → 连续读
 *
 * ── 为什么这个文件放在芯片包里 ──
 *
 * 语言层今天**没有 `I2c` 外设种类**（`spec/stdlib.json` 的 `kinds` 里没有它，
 * `periph bus: I2c …` 报 `E9208`；`FakeI2c` 也还是「未实现」）⇒ 一个**Z**L 驱动包
 * 拿不到 I²C 句柄、也编不过，做出来只会让 `tools/check-packages.py` 的「能编译」层变红。
 * 所以这一版是**芯片包内的 C 参考驱动**：它和 `zl_i2c_*_pin()` 一起被
 * `crates/zl/tests/hal_stm32f103.rs` 的假 AT24C02 从机**逐字节断言**（页切分、回绕、
 * ACK 轮询、NACK 具名报错）。等语言层补上 `I2c` 种类 + `FakeI2c`，把它照原样翻译成
 * `packages/driver/atmel/at24c02c` 即可（函数体只有四行 I²C 调用）。
 */
#ifndef ZL_DEVICES_AT24C02_H
#define ZL_DEVICES_AT24C02_H

#include "drivers.h"

#define ZL_AT24C02_BYTES 256u     /* 2 Kbit = 256 × 8 */
#define ZL_AT24C02_PAGE_BYTES 8u  /* 页写 8 字节 */
#define ZL_AT24C02_ADDR_BASE 0x50u /* 1010b + A2A1A0 */
#define ZL_AT24C02_ADDR_MAX 0x57u

/* 写周期 ACK 轮询的预算：tWR ≤ 5ms，每次探测之间等 200µs ⇒ 32 次 = 6.4ms（留足余量）*/
#define ZL_AT24C02_ACK_POLLS 32u
#define ZL_AT24C02_ACK_POLL_US 200u

#define ZL_AT24C02_OK 0
#define ZL_AT24C02_ERR_ARG (-1)         /* 字地址/长度越界（256 字节器件） */
#define ZL_AT24C02_ERR_I2C (-2)         /* 底层 I2C 失败：zl_at24c02_last_i2c() 给具名码 */
#define ZL_AT24C02_ERR_ACK_TIMEOUT (-3) /* 写周期结束后器件一直不应答 */

typedef struct {
  uint8_t scl_port; /* HAL 用 SCL 引脚定位 I2C 总线 */
  uint8_t scl_bit;
  uint8_t addr7; /* 0x50..0x57 */
} zl_at24c02_t;

/* 初始化：校验器件地址并配置 I2C 总线（频率 100kHz 或 400kHz 由调用方按接线给）*/
void zl_at24c02_init(zl_at24c02_t *dev, uint8_t scl_port, uint8_t scl_bit, uint8_t addr7,
                     uint32_t hz);

/* 从 `mem_addr` 写 `n` 字节（自动按 8 字节页切块 + 每块后 ACK 轮询）*/
int zl_at24c02_write(const zl_at24c02_t *dev, uint8_t mem_addr, const uint8_t *data, uint16_t n);

/* 从 `mem_addr` 连续读 `n` 字节（dummy write + 重复起始 + 连续读；256 字节处回绕）*/
int zl_at24c02_read(const zl_at24c02_t *dev, uint8_t mem_addr, uint8_t *buf, uint16_t n);

/* 最近一次失败的底层 I2C 具名错误码（`ZL_I2C_ERR_*`）；0 = 没有失败 */
int zl_at24c02_last_i2c(void);

#endif /* ZL_DEVICES_AT24C02_H */
