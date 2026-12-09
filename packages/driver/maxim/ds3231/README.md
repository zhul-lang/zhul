# maxim/ds3231

DS3231（**高精度 I²C RTC**，内置 TCXO 与晶体；7 位地址 **0x68**，时间寄存器 **BCD**，温度 0.25 °C 分辨率）
的**纯协议驱动**。

- 器件事实**逐条来自数据手册**（见同目录 [`SOURCE`](SOURCE)：地址/寄存器图/BCD/12-24 制/世纪位/
  OSF/温度编码，均标了页码）。原件在 [`vendor/DS3231.pdf`](vendor/DS3231.pdf)（Maxim 19-5170 Rev 10）。
- 不认识任何芯片或板子：每条函数收一个 **`I2c.Master` 句柄**（句柄形参机制），
  所以同一份驱动可以挂在 STM32 / ESP32 / GD32 的任意一条 I²C 上。
- **不静默**：返回 `u8` **具名错误码**。`Nack` → `0xE1`、`Timeout` → `0xE2`、
  `ArbitrationLost` → `0xE3`、地址拼错 → `0xE4`（**一次事务都不发**）、参数越界 → `0xE5`。

## API

| 函数 | 事务形状 | 说明 |
| --- | --- | --- |
| `read_time(dev, addr, in reg, inout out)` | `S <0x68>+W <reg> Sr <0x68>+R <7 字节> P` | `reg[0]` 写 0x00；一次块读 7 字节得到一致快照 |
| `write_time(dev, addr, in buf)` | `S <0x68>+W <0x00> <秒> … <年> P` | `buf` 由 `pack_time` 生成（8 字节） |
| `read_temp(dev, addr, in reg, inout out)` | `S <0x68>+W <0x11> Sr <0x68>+R <2 字节> P` | 配合 `temp_q4` 得到 0.25 °C 单位 |
| `read_reg(dev, addr, in reg, inout out)` | `S <0x68>+W <reg> Sr <0x68>+R <1 字节> P` | 控制（0Eh）/ 状态（0Fh） |
| `write_reg(dev, addr, in reg, in val)` | `S <0x68>+W <reg> <value> P` | 清 OSF 就是写 `0x0F` = `0x00` |
| `pack_time(in dec, inout out) -> u8` | 纯函数 | 十进制 → 8 字节 BCD 块；越界 `0xE5` 且不写 |
| `time_args_ok(in dec) -> bool` | 纯函数 | 秒≤59/分≤59/时≤23/星期 1–7/日 1–31/月 1–12/年≤99 |
| `bcd_to_dec` / `dec_to_bcd` / `valid_bcd` | 纯函数 | BCD 编解码与范围检查 |
| `hour_24(h) -> u8` | 纯函数 | 12 小时制的 bit5 = AM/PM 折算成 0–23 |
| `temp_q4(msb, lsb) -> i16` | 纯函数 | 单位 **0.25 °C**（+25.25 °C = 101，-0.25 °C = -1） |
| `century(month)` / `oscillator_valid(status)` | 纯函数 | 世纪位 / OSF 判据 |

常量：`ADDR`（0x68）、`REG_SEC`…`REG_YEAR`、`REG_CONTROL`/`REG_STATUS`/`REG_TEMP_MSB`/`REG_TEMP_LSB`、
`ST_OSF`/`ST_EN32KHZ`/`ST_BSY`、`CTL_EOSC`/`CTL_BBSQW`/`CTL_CONV`、错误码 `OK`/`ERR_*`。

## 怎么用

```zl
import "maxim/ds3231" as rtc

periph bus: I2c.Master(speed = Fast) on board.i2c1

state S = { reg: u8[1] = [0x00u8], t: u8[7] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8] }

fn read_clock() -> u8 {
  S.reg[0] = 0x00u8                       // 从 00h 开始块读
  rtc.read_time(bus, rtc.ADDR, state.reg, state.t)
}
```

`write_time` 的 buf 先用 `pack_time` 打（顺序 = 秒、分、时、星期、日、月、年）。

## 校验与测试

```console
$ zl pkg check packages/driver/maxim/ds3231
$ zl test packages/driver/maxim/ds3231/src/lib.zl     # 11 个测试
$ cargo test -p zl --test driver_batch1                # CI 里再跑一遍（含真机档 ELF）
```

断言是**逐字节事务**（宿主档 `FakeI2c` 会把每个事务打印出来）：

```text
zl: i2c[0] txn=1 [S 0x68+W 0x00 Sr 0x68+R 0x00 0x42 0x23 0x02 0x15 0x07 0x25 P] -> Ok
zl: i2c[0] txn=1 [S 0x68+W 0x00 0x00 0x42 0x23 0x02 0x15 0x07 0x25 P] -> Ok
zl: i2c[0] txn=1 [S 0x68+W] -> Nack
zl: i2c[0] txn=1 [S 0x68+W 0x00 Sr 0x68+R] -> Timeout
```

**未验证**：真器件（没有模块、没有上拉实测）；400 kHz 下的波形、VBAT 切换、OSF 上电行为、
CONV/BSY 实际耗时都没有在硅上量过。
