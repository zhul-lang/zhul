# invensense/mpu6050

MPU-6050（**六轴 IMU**：三轴加速度 + 三轴陀螺 + 温度；7 位地址 **0x68 / 0x69** 由 AD0 决定）
的**纯协议驱动**。

- **WHO_AM_I（0x75）必须读到 0x68** 才算认到器件 —— 读到别的值返回具名 `ERR_BAD_ID`，
  并把实测值留在缓冲里（不是"能读就算成功"）。
- **一次块读 14 字节**（0x3B 起：加速度 6 + 温度 2 + 陀螺 6），因为三组量必须同一采样时刻。
- 量程换算**不引入浮点**：加速度 → 毫 g（整数）、陀螺 → 0.01 º/s（整数），
  灵敏度 16384/8192/4096/2048 LSB/g 与 131/65.5/32.8/16.4 LSB/(º/s) 出自厂商数据手册。
- 出处**分两份文档，如实标**：产品规格书（PS-MPU-6000A-00）**原件已入库**；
  寄存器映射（RM-MPU-6000A-00）**没有拿到原件**（厂商门户要填表）⇒ 见 [`SOURCE`](SOURCE) 第一节第 2 条。

## API

| 函数 | 事务形状 | 说明 |
| --- | --- | --- |
| `verify_id(dev, addr, in reg, inout out)` | `S <addr>+W 0x75 Sr <addr>+R <1> P` | `OK` / `ERR_BAD_ID`(0xE6) / NACK / Timeout |
| `read_raw(dev, addr, in reg, inout out)` | `S <addr>+W 0x3B Sr <addr>+R <14> P` | `reg[0]` 写 0x3B |
| `read_reg` / `write_reg(dev, addr, reg, val)` | 1 字节读 / 2 字节写 | `write_reg` 的寄存器地址是普通 `u8` |
| `wake(dev, addr)` | `S <addr>+W 0x6B 0x01 P` | 清 SLEEP，CLKSEL = X 轴陀螺 PLL |
| `set_range(dev, addr, afs, fs)` | 两次写 0x1C、0x1B | `AFS_SEL`/`FS_SEL` 写进 bit4:3 |
| `accel_mg(raw, afs) -> i32` | 纯函数 | 毫 g |
| `gyro_dps_x100(raw, fs) -> i32` | 纯函数 | 0.01 º/s（-164 → -1000 即 -10 º/s @ FS_SEL=3） |
| `be16(hi, lo) -> i16` | 纯函数 | 大端拼字节（符号扩展手写） |
| `axis(in raw, i) -> i16` | 纯函数 | `i` = 0/2/4 加速度、6 温度、8/10/12 陀螺 |
| `valid_addr` / `gyro_sens_x10` | 纯函数 | 地址合法 / 灵敏度 ×10 |

常量：`ADDR_LOW`(0x68) / `ADDR_HIGH`(0x69) / `ID_MPU6050`(0x68) / `REG_*` / `PWR_*` / `RAW_BYTES`(14) / 错误码。

## 怎么用

```zl
import "invensense/mpu6050" as imu

periph bus: I2c.Master(speed = Fast) on board.i2c1

state S = { reg: u8[1] = [0x3Bu8], raw: u8[14] = [0u8, …], id: u8[1] = [0u8] }

fn bring_up() -> u8 {
  S.reg[0] = 0x75u8
  let rc: u8 = imu.verify_id(bus, imu.ADDR_LOW, S.reg, S.id)   // 必须是 0x68
  if rc == imu.OK { imu.set_range(bus, imu.ADDR_LOW, 0u8, 0u8) } else { rc }
}
```

**温度**只给原始值（`axis(raw, 6)`）：换算公式出自未入库的 RM 文档，本包**不猜**。

## 校验与测试

```console
$ zl pkg check packages/driver/invensense/mpu6050
$ zl test packages/driver/invensense/mpu6050/src/lib.zl    # 12 个测试
$ cargo test -p zl --test driver_batch1                    # CI 里再跑一遍（含真机档 ELF）
```

**未验证**：真器件（没有模块、没有上拉实测）；RM 文档原件未入库（寄存器地址只有"文档名 + 寄存器名"
这层出处）；温度换算故意不提供；400 kHz 波形、上电时间、自检与 DMP 固件加载都没做也没量过。
