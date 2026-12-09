# zhul/sg90

SG90（TowerPro 9g 模拟舵机）的协议侧驱动：**角度 ↔ 脉宽** + **50 Hz 占空比量化** + 具名越界错误。

## 事实与出处

| 事实 | 值 | 出处 |
| --- | --- | --- |
| 脉宽行程 | **500–2400 µs** | Handson Technology《SG90 TowerPro Micro Servo Motor》User Guide p.1（`vendor/SG90-Servo-Handsontec.pdf`，SHA-256 `7ac977…`） |
| 中位（0°） | **1500 µs** | 同指南 p.2（"Position 0 (1.5ms pulse) is middle"） |
| 两端 | **-90°→~1 ms / +90°→~2 ms** | 同指南 p.2；本包取行程端点 500 / 2400（不超出器件行程） |
| 帧率 | **50 Hz（20 ms）** | **不在**上面那份指南里；来自 M5Stack 的 SG90 文档（"working at 50Hz"，取回 2026-10-18） |
| 死区 | 1 µs | 同指南 p.1（手册数字，本包不用它承诺分辨率） |

**中间角度是分段线性插值，不是逐度标定**：负侧 `1500 + deg×1000/90`、正侧
`1500 + deg×900/90`。端点和中位有出处，斜率是本包的选择（见 `SOURCE` 第三节）。

## API

| 函数 | 说明 |
| --- | --- |
| `pulse_us(deg) -> u16` | 角度 → 脉宽；越界 **点名 panic**（不夹取） |
| `duty_percent(us) -> u8` | 脉宽 → 50 Hz 下四舍五入的整百分比；越界 panic |
| `pulse_from_duty(percent) -> u16` | 该百分比的实际脉宽（µs） |
| `angle_to_duty(deg)` / `actual_pulse_us(deg)` | 纯函数：角度 → 百分比 / 量化后的真实脉宽 |
| `set_angle(dev, deg) -> u8` | 写 `Pwm`；返回 `OK` / `ERR_BAD_ANGLE`，**越界不写寄存器** |
| `set_pulse_us(dev, us) -> u8` | 写 `Pwm`；返回 `OK` / `ERR_BAD_PULSE` |
| `set_angle_at(dev, hz, deg)` / `set_pulse_us_at(dev, hz, us)` | 同上，并显式校验 `hz = 50`（`ERR_BAD_HZ`） |

常量：`SERVO_HZ`(50)、`PERIOD_US`(20000)、`PULSE_MIN_US`(500)、`PULSE_MID_US`(1500)、
`PULSE_MAX_US`(2400)、`ANGLE_MIN/MAX`(±90)、`ERR_BAD_ANGLE`/`ERR_BAD_PULSE`/`ERR_BAD_HZ`。

## **分辨率必须点名**（别把 1500 µs 当成真的 1500）

语言层 `Pwm.set(percent: u8)` 只有**整百分比**。50 Hz 下 1% = 200 µs，所以：

- 500 µs → 3%（实际 600 µs）
- 1500 µs → 8%（实际 1600 µs）
- 2400 µs → 12%（实际 2400 µs）

量化误差最大 **±100 µs**（正侧约 ±9°）。这是语言层的能力边界；要更细就得给 `Pwm`
增加"按比较计数值/万分比设置"的方法（**未做**）。

## 用法

```zl
import "zhul/bluepill" as board
import "zhul/sg90" as servo

periph pwm: Pwm(hz = 50) on board.pwm1   // **必须 50 Hz**

every 20ms {
  servo.set_angle(pwm, 0i16)              // 中位：请求 1500 µs，实际 1600 µs
}
```

**限制（如实登记）**：语言层没有"读取句柄配置"的方法 ⇒ `set_angle` / `set_pulse_us`
无法在运行期验证句柄真的是 50 Hz。要可点名的校验用 `set_angle_at(pwm, 50u32, deg)`。

## 校验

```console
$ zl test packages/driver/zhul/sg90/src/lib.zl     # 6 个测试
$ cargo test -p zl --test driver_batch2                # CI：真机档 ELF + --emit-c
```

## 未验证

- **真板未验证**：没有 SG90、没有示波器/逻辑分析仪；实际脉宽、死区、机械行程、
  ±100 µs 量化在真舵机上的角度偏差都没有硅上数据。
- 中间角度未逐度标定；供电/堵转电流不在本包范围。
