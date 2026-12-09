# maxim/ds18b20

DS18B20（**1-Wire 数字温度计**，12 位 1/16 °C）驱动：**协议 + 位时序**。

## 位时序（2026-10-18 补上）

语言层这一版有了 `busy_wait_us(us)`：

| 档位 | 实现 |
| --- | --- |
| 宿主档（`zl test`） | **记录型假微秒时钟** —— 不真的 sleep，`fake_wait_us(i)` / `fake_waited_us()` 逐次与累计都能查 |
| 真机档 | 芯片包的 `zl_delay_us`（STM32F1 = **DWT 周期计数器**；没有该实现的芯片包 ⇒ **C 编译期 `#error` 点名**） |

所以位时序是**真实现**，不是宿主档专用：

| 函数 | 说明 |
| --- | --- |
| `reset(line) -> Presence` | 拉低 tRSTL 480µs → 释放 → 以 **1µs 步长**测存在脉冲，返回 `seen` + 实测的 `high_us`（tPDHIGH 15–60）与 `low_us`（tPDLOW 60–240） |
| `write_bit(line, b)` | 写 1：低 2µs（tLOW1 1–15）；写 0：低 60µs（tLOW0 60–120） |
| `read_bit(line) -> bool` | 拉低 2µs → 释放 → **12µs 处采样**（tRDV ≤ 15µs）→ 补足 60µs 时隙 |
| `write_byte(line, b)` / `read_byte(line)` | **LSB first**（1-Wire 先发最低位） |

宿主档的断言是**逐微秒的等待序列** + **假 1-Wire 从机模型**（`line.onewire([...])` /
`line.onewire_presence(high, low)`）：复位迹 = 480 + 30×1 + 120×1 + 1 = **631µs**、
写 0 低 60µs、读时隙采样点 12µs —— 都是可断言的数字，不是"看起来对"。

**电气形态：真开漏**（2026-10-18 改）—— 1-Wire 要开漏 + 外部上拉。本包的位时序函数
形参从 `Gpio.Output` 改成 **`Gpio.OpenDrain`**；STM32F1 的 `zl_gpio_init_pin_od` 把 CRL/CRH
配成 **CNF=01**（RM0008 §9.1.4 Table 20），`pin.*.caps` 也声明了 `Gpio.OpenDrain`。
宿主夹具直接断言寄存器 4 位 = `0x6`（推挽是 `0x2`）——见 `crates/zl/tests/hal_stm32f103.rs`。
**没有**"缺实现就退回推挽"的分支：芯片包没实现时，生成的 C 里 `#error` 点名。

**未验证** ✗：真板（本机没有 DS18B20，也没有逻辑分析仪）—— 外部上拉的阻值、
上拉下的边沿、从机实际 tPDHIGH/tPDLOW 分布都没有硅上数据；上面的开漏只证明**寄存器配置**
与语言层类型正确，不证明"接上器件就能通"。

## 协议纯函数（都能在开发机上断言）

| 函数 | 说明 |
| --- | --- |
| `crc8_step(crc, b) -> u8` | Dallas/Maxim CRC8 的**单字节**推进（X^8+X^5+X^4+1，LSB first） |
| `crc8(in data: u8[8]) -> u8` | 8 字节缓冲的 CRC（逐字节走 `crc8_step`） |
| `scratch_crc_ok(in sp: u8[9]) -> bool` | 暂存器 byte8 == CRC(前 8 字节) 才算读对 |
| `raw_temp(in sp) -> i16` | 原始温度（1/16 °C，二进制补码） |
| `temp_milli_c(raw) -> i32` | 毫摄氏度（`0x0191` → 25062） |
| `resolution_bits(config)` / `conv_time_ms_x100(config)` | 9/10/11/12 位与 93.75/187.5/375/750 ms |
| `presence_low_ok` / `presence_high_ok` | 存在脉冲宽度是否在 60–240 / 15–60 µs 窗口内 |
| `reset_low_ok` / `write0_ok` / `write1_ok` / `sample_ok` | 复位 ≥480 µs / 写 0 60–120 µs / 写 1 1–15 µs / 采样 ≤15 µs |
| `plan_skip_rom()` / `plan_convert_t()` / `plan_read_scratchpad()` | 字节级事务计划（CCh / 44h / BEh） |

常量：ROM 命令（`CMD_READ_ROM` 33h / `CMD_SKIP_ROM` CCh / `CMD_MATCH_ROM` 55h /
`CMD_SEARCH_ROM` F0h / `CMD_ALARM_SEARCH` ECh）、功能命令（`CMD_CONVERT_T` 44h /
`CMD_WRITE_SCRATCHPAD` 4Eh / `CMD_READ_SCRATCHPAD` BEh / `CMD_COPY_SCRATCHPAD` 48h /
`CMD_RECALL_E2` B8h / `CMD_READ_POWER_SUPPLY` B4h）、`FAMILY_CODE`(0x28)、暂存器下标
（`SCRATCH_TEMP_LSB`…`SCRATCH_CRC`）、`POWER_ON_RAW`(1360 = +85 °C)、时序常量 `T_*_US`。

## 校验与测试

```console
$ zl pkg check packages/driver/maxim/ds18b20
$ zl test packages/driver/maxim/ds18b20/src/lib.zl     # 15 个测试（7 协议 + 8 位时序/假时钟）
$ cargo test -p zl --test driver_batch1                 # CI 里再跑一遍
```

断言包括：**CRC 的公共 check 值**（"123456789" → 0xA1，对照 CRC-8/MAXIM 目录值）、
两组暂存器向量（0x14 / 0x70）+ 改错一位必须被拒、**数据手册 Table 1 的九个温度点**
（07D0/0550/0191/00A2/0008/0000/FFF8/FF5E/FE6F/FC90）、四种分辨率与转换时间、
位时序窗口判据的边界值、11 个命令字节与布局常量。

**未验证（点名）**：真器件（没有 DS18B20、没有逻辑分析仪；外部上拉与边沿没有硅上数据）；
DWT 微秒延时的实际精度；寄生供电的强上拉时序。位时序本身已实现，断言是宿主档的
**逐微秒等待序列** + 假 1-Wire 从机模型。
