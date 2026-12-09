# bosch/bme280

BME280（**温度 + 气压 + 湿度**三合一；7 位地址 **0x76 / 0x77** 由 SDO 决定；芯片 ID **0xD0 = 0x60**）
的**纯协议驱动**。

- **芯片 ID 必须是 0x60**（BMP280 的 0x56/0x57/0x58 会被判成具名 `ERR_BAD_ID`）。
- 补偿算法**逐行照抄数据手册 §4.2.3 的整数版**，输出就是手册规定的单位：
  温度 **0.01 °C**、气压 **Q24.8 Pa**、湿度 **Q22.10 %RH**。
- **为什么用定点而不是浮点**：手册就给了整数版且推荐给 8 位单片机；Cortex-M3 没有 FPU，
  软浮点会把几 KB 拉进固件，而本包真机档要求「ELF 未定义符号 0 个」。代价是气压段必须用 i64
  （手册原话「For best possible calculation accuracy in pressure, 64 bit integer support is needed」）。
- 出处与**证据边界**都写在 [`SOURCE`](SOURCE)：标定/原始值是**合成的**，期望值由另一份独立实现
  （Python 按同一份手册公式重算）给出 —— 这是跨实现核对，**不是硅上真值**。

## API

| 函数 | 事务形状 | 说明 |
| --- | --- | --- |
| `verify_id(dev, addr, in reg, inout out)` | `S <addr>+W 0xD0 Sr <addr>+R <1> P` | `OK` / `ERR_BAD_ID`(0xE6) |
| `read_calib(dev, addr, in reg, inout out)` | `…+W 0x88 …+R <26> P` | 标定块 0x88..0xA1（0xA0 保留、0xA1 = dig_H1） |
| `read_calib_h(dev, addr, in reg, inout out)` | `…+W 0xE1 …+R <7> P` | 湿度标定 0xE1..0xE7 |
| `read_raw(dev, addr, in reg, inout out)` | `…+W 0xF7 …+R <8> P` | up[19:0] / ut[19:0] / uh[15:0] 一次读完 |
| `configure(dev, addr, osrs_h, osrs_t, osrs_p, mode)` | 先 `0xF2` 再 `0xF4` | **顺序是手册要求的**，写反不生效 |
| `reset(dev, addr)` | `…+W 0xE0 0xB6 P` | 复位后要重新读标定 |
| `t_fine_of(in cal, ut) -> i32` | 纯函数 | 温度补偿中间量（气压/湿度都要用） |
| `temp_x100(t_fine) -> i32` | 纯函数 | 0.01 °C（2495 = 24.95 °C） |
| `compensate_p(in cal, t_fine, up) -> u32` | 纯函数（i64） | Q24.8 Pa（25939246 = 101325.18 Pa） |
| `compensate_h(in cal, in calh, t_fine, uh) -> u32` | 纯函数（i32） | Q22.10 %RH（50827 = 49.64 %RH） |
| `raw_p` / `raw_t` / `raw_h` | 纯函数 | 20/20/16 位原始值拼装 |
| `cal_u16` / `cal_i16` / `sext12` / `sext8` / `calh_h2..h6` | 纯函数 | 标定字节解析（12 位与 8 位符号扩展手写） |

常量：`ADDR_GND`(0x76) / `ADDR_VDDIO`(0x77) / `CHIP_ID`(0x60) / `REG_*` / `MODE_SLEEP|FORCED|NORMAL` /
`STATUS_*` / `RESET_CMD`(0xB6) / `CALIB_BYTES`(26) / `CALIB_H_BYTES`(7) / `RAW_BYTES`(8) / 错误码。

## 怎么用

```zl
import "bosch/bme280" as bme

periph bus: I2c.Master(speed = Fast) on board.i2c1

state S = {
  reg: u8[1] = [0x00u8],
  id:  u8[1] = [0u8],
  cal: u8[26] = [0u8, …],
  ch:  u8[7] = [0u8, …],
  raw: u8[8] = [0u8, …]
}

fn start() -> u8 {
  S.reg[0] = 0xD0u8
  let rc: u8 = bme.verify_id(bus, bme.ADDR_GND, S.reg, S.id)
  S.reg[0] = 0x88u8
  let c1: u8 = bme.read_calib(bus, bme.ADDR_GND, S.reg, S.cal)
  S.reg[0] = 0xE1u8
  let c2: u8 = bme.read_calib_h(bus, bme.ADDR_GND, S.reg, S.ch)
  if rc == bme.OK { bme.configure(bus, bme.ADDR_GND, 1u8, 2u8, 5u8, bme.MODE_NORMAL) } else { rc }
}
```

## 校验与测试

```console
$ zl pkg check packages/driver/bosch/bme280
$ zl test packages/driver/bosch/bme280/src/lib.zl     # 12 个测试
$ cargo test -p zl --test driver_batch1               # CI 里再跑一遍（含真机档 ELF）
```

**未验证**：真器件（没有模块、没有上拉实测，标定值是合成的）；上电稳定/测量时间/400 kHz 波形/
IIR 滤波/湿度响应都没量过；附录 §8.1 浮点版与 §8.2 的 32 位气压替代算法没有实现。
