# atmel/at24c02c

AT24C02C（**2 Kbit** I²C EEPROM，256 × 8 位、页 8 字节、7 位地址 0x50..0x57）的**纯协议驱动**。

- 器件事实**逐条来自数据手册**（见同目录 [`SOURCE`](SOURCE)：容量/页大小/器件地址/写周期 tWR ≤ 5ms/
  页写回绕/随机读的重复起始/顺序读回绕/ACK 轮询）。
- 不认识任何芯片或板子：每条函数收一个 **`I2c.Master` 句柄**（句柄形参机制），
  所以同一份驱动可以挂在 STM32 / ESP32 / GD32 的任意一条 I²C 上。
- **不静默**：返回 `u8` **具名错误码**，`Nack` / `Timeout` / `ArbitrationLost` / `BadAddr` 分得开
  （不是 bool、也不是"读回 0 就当成功"）。

## API

| 函数 | 事务形状 | 说明 |
| --- | --- | --- |
| `probe(bus, addr) -> bool` | `S <addr>+W P` | 有应答为真；写周期之后的 **ACK 轮询**就用它（上界由调用方给） |
| `read(bus, addr, in reg, inout out) -> u8` | `S <addr>+W <reg> Sr <addr>+R <8 字节> P` | 随机读**恰好 8 字节**（`Page` = `u8[8]`；数组形参按长度做类型检查） |
| `write_page(bus, addr, in buf) -> u8` | `S <addr>+W <buf[0]> <buf[1]> … <buf[7]> P` | `buf[0]` 是字地址，其余是数据（一页 7 字节；**跨页由调用方切**） |

错误码常量：`OK` / `ERR_NACK` / `ERR_TIMEOUT` / `ERR_ARBITRATION_LOST` / `ERR_BAD_ADDR`。
地址常量：`ADDR_MIN`（0x50）/ `ADDR_MAX`（0x57）/ `PAGE_BYTES`（8）/ `BYTES`（256）。

## 怎么用

```zl
import "atmel/at24c02c" as ee

periph bus: I2c.Master(speed = Fast) on board.i2c1      // 板级包要真的把 SCL/SDA 绑出来

state S = { reg: ee.Reg = 0, page: ee.Page = 0, out: ee.Page = 0 }

fn read_first_page() -> u8 {
  state.reg[0] = 0x00u8
  ee.read(bus, 0x50u8, state.reg, inout state.out)
}

fn write_first_page() -> u8 {
  state.page[0] = 0x00u8        // 字地址
  state.page[1] = 0xA5u8        // 数据…
  ee.write_page(bus, 0x50u8, state.page)
}

fn wait_write_cycle() {
  // tWR ≤ 5ms：轮询到应答为止（调用方给上界；本包不替你死等）
  for _ in 0..8 {
    if ee.probe(bus, 0x50u8) { return }
  }
}
```

## 校验与测试

```console
$ zl pkg check packages/driver/atmel/at24c02c
$ cargo test -p zl --test hal_stm32f103        # 含本包的宿主档逐字节事务断言
```

断言是**逐字节事务**（宿主档 `FakeI2c` 会把每个事务打印出来）：
`[S 0x50+W 0x00 Sr 0x50+R 0x11 … P] -> Ok`、无器件时 `[S 0x50+W] -> Nack`、地址拼错时 `BadAddr`。

**未验证**：真器件（没有芯片、没有上拉实测）；写周期 ACK 轮询的实际耗时未在硅上量过。
