# zhul/mfrc522

NXP **MFRC522**（常见 RC522 蓝板）+ MIFARE Classic 1K 卡的 NFC 驱动
（`kind = "driver"`）。协议事实全部在 `nxp/mfrc522`（SPI 地址字节、寄存器/位域、
命令集、CRC-A、卡侧帧、PICC 状态机、自检表）；本包只做**模块语义**：
初始化序列、一次命令的 SPI 事务、有界等待、具名错误、状态机迁移、参数校验。

- **不碰芯片包/板级包**：每条函数收 `Spi.Master` + 两个 `Gpio.Output`（片选 CS、
  复位 NRSTPD）。SPI 模式 0、MSB first；芯片上限 10 Mbit/s（MFRC522 §8.1.2 p.10），
  示例用 F103 能给出的 9 MHz。
- **包自身静态 RAM = 0**：状态由调用方用 `St = u8[32]` 持有；响应缓冲 `Buf = u8[18]`、
  块 `Block = u8[16]`、UID `Uid = u8[4]`、密钥 `Key = u8[6]` 也由调用方给。
- **无堆、无浮点**：时间只有 `busy_wait_us`（硬复位后的 100 µs + 1 ms，**驱动选择**）
  与**轮询次数**（命令完成等待）。
- **Crypto1 不实现**：见下文「认证与 Crypto1 的边界」。

## 接线

| 模块丝印（RC522 蓝板） | 接到 | 说明 |
| --- | --- | --- |
| SDA / CS | PB12 | 普通输出做片选（语言层 `Spi.Master` 没有片选概念） |
| SCK | PA5 | SPI1_SCK |
| MOSI | PA7 | SPI1_MOSI |
| MISO | PA6 | SPI1_MISO |
| RST | PB13 | 普通输出；驱动拉低 100 µs、释放后等 1 ms |
| IRQ | 不接 | 驱动轮询 `ComIrqReg`，不用中断 |
| 3.3V / GND | 3.3V / GND | MFRC522 芯片供电 2.5–3.6 V（数据手册 p.2）；模块排针标 3.3 V（丝印）；不要接 5 V 电平逻辑 |

**这张表是模块丝印的常见接法，不是数据手册的板级事实**：本仓库没有 RC522 模块的
官方原理图/脚位表（未入库）。MFRC522 数据手册只给**芯片**的引脚功能（§7 p.8–9），
不规定模块排针；真板上以你手上模块的丝印/原理图为准。**未验证**。

**SPI 频率 = 9 MHz**：芯片上限 "up to 10 Mbit/s"（§8.1.2 p.10）；F103 的 SPI1 在
APB2（72 MHz），`SCLK = fPCLK/2^(BR+1)`，请求 10 MHz 时 `zl_f1_spi_br` 返回
**BR=2 ⇒ 9 MHz**（BR=1 的 18 MHz 超手册）。示例声明 `hz = 9_000_000`；
`crates/zl/tests/driver_lora.rs` 已经把 `drivers.h` 编成宿主程序实测
`br(72 MHz, 10 MHz)=2`、`SCLK=9 MHz`，本例沿用同一条依据。

## 一句话用法

```zl
import "zhul/mfrc522" as nfc

periph bus: Spi.Master(mode = 0, hz = 9_000_000) on chip.pa5
periph cs:  Gpio.Output on chip.pb12
periph rst: Gpio.Output on chip.pb13

state Card = {
  st: nfc.St = 0
  out: nfc.Buf = 0
  uid: nfc.Uid = 0
  key: nfc.Key = 0
  blk: nfc.Block = 0
}

// 初始化（返回具名码；不夹取任何非法值）
fn up() {
  let rc: u8 = nfc.init(bus, cs, rst, inout state.st, 20_000u32)
  // rc == nfc.OK / ERR_BAD_VERSION / ERR_TIMEOUT
}

// 读一张 MIFARE Classic 1K 卡的块 4
fn read_card() {
  nfc.antenna_on(bus, cs, inout state.st)
  let rc: u8 = nfc.request_a(bus, cs, inout state.out, inout state.st, 20_000u32)
  if rc == nfc.OK {
    rc = nfc.anticoll(bus, cs, inout state.uid, inout state.st, 20_000u32)
  } else {
  }
  if rc == nfc.OK {
    rc = nfc.select(bus, cs, state.uid, inout state.st, 20_000u32)
  } else {
  }
  if rc == nfc.OK {
    rc = nfc.authenticate(bus, cs, 4u8, false, state.key, state.uid, inout state.st, 20_000u32)
  } else {
  }
  if rc == nfc.OK {
    rc = nfc.read_block(bus, cs, 4u8, inout state.blk, inout state.st, 20_000u32)
  } else {
  }
  // 认证后 HLTA 必须加密（MF1S50 p.6），本驱动不做 Crypto1 ⇒ 关场让卡复位
  nfc.antenna_off(bus, cs, inout state.st)
}
```

`limit` 是**最多查多少次 IRQ**，不是毫秒数。硬件定时器被 `init` 配成 25 ms
（13.56 MHz / (2×169+1) = 40 kHz ⇒ 25 µs × 1000；MFRC522 §8.5 p.32 的例子），
所以 `limit` 要大于"25 ms 内能查的次数"：9 MHz 下每次查 = 2 字节 SPI + 开销（数 µs），
20000 次 ≈ 几十 ms，足够让 TimerIRq 先到 —— 这样"无卡"会得到 `ERR_NO_CARD`，
而不是被驱动预算误判成 `ERR_TIMEOUT`。**这是驱动选择，不是手册数字。**

## API

| 函数 | 做什么 | 关键具名错误 |
| --- | --- | --- |
| `init(spi, cs, rst, st, limit)` | 硬复位 → 软复位 → 等 PowerDown=0 → 读版本 → 定时器/调制/CRC 预置/天线 | `ERR_BAD_VERSION`、`ERR_TIMEOUT` |
| `version(spi, cs, st)` | 只读 VersionReg（0x37） | — |
| `self_test(spi, cs, rst, st, limit)` | 数字自检：64 字节与 p.82 的表逐字节比 | `ERR_SELF_TEST`、`ERR_BAD_LEN`、`ERR_TIMEOUT` |
| `request_a(spi, cs, out, st, limit)` | REQA（0x26，7 位短帧），ATQA 写进 `out`/`atqa(st)` | `ERR_NO_CARD`、`ERR_COLLISION`、`ERR_BAD_LEN`、`ERR_TIMEOUT` |
| `anticoll(spi, cs, uid, st, limit)` | ANTICOLLISION CL1（93 20），5 字节 UID+BCC，校验 BCC | `ERR_BAD_BCC`、`ERR_BAD_LEN`、`ERR_COLLISION` |
| `select(spi, cs, uid, st, limit)` | SELECT CL1（93 70 + UID + BCC + CRC），校验 SAK+CRC | `ERR_CRC`、`ERR_CASCADE`、`ERR_BAD_LEN` |
| `authenticate(spi, cs, block, key_b, key, uid, st, limit)` | 12 字节 FIFO（LoadKey）+ `MFAuthent`（0x0E），读 MFCrypto1On/ProtocolErr | `ERR_AUTH`、`ERR_BAD_CONFIG`、`ERR_NOT_SELECTED`、`ERR_TIMEOUT` |
| `read_block(spi, cs, block, out, st, limit)` | MIFARE Read（30h + 块号 + CRC），18 字节响应，校验 CRC | `ERR_CRC`、`ERR_NAK`、`ERR_NOT_AUTHENTICATED` |
| `write_block(spi, cs, block, data, st, limit)` | 两段：A0h+块号+CRC → ACK；16 字节+CRC → ACK | `ERR_NAK`、`ERR_NOT_AUTHENTICATED` |
| `halt(spi, cs, st, limit)` | HALT（50 00 + CRC）；**认证后具名拒绝** | `ERR_CRYPTO1`、`ERR_NAK`、`ERR_NOT_SELECTED` |
| `antenna_on/off(spi, cs, st)` | 开/关天线驱动（TxControlReg=0x03/0x00）；关场清 selected/认证标志 | — |
| `class_of(code)` | 三态 + 四个补充态分类 | — |
| `reset(st)` | 清 32 字节状态仓（不动硬件） | — |

getter：`initialized`/`selected`/`authenticated`/`last_error`/`last_error_reg`/`last_irq`/
`last_div_irq`/`last_coll`/`last_sak`/`last_bcc`/`rx_len`/`version_code`/`atqa`/
`auth_block`/`auth_key_b`/`crypto1_on`/`last_nak`/`last_fifo_level`/`last_command`/
`ok_count`/`error_count`/`uid_byte`。

## 初始化的逐字节序列（12 个事务）

`zl test` 的 `[1/19]` 用 `FakeSpi` 逐字节断言（`-> Ok` 是 SPI 事务的结果）：

```text
[S mosi 0x02 0x0F | miso -]                 CommandReg = 0x0F（SoftReset，p.73）
[S mosi 0x82 0x00 | miso 0x00 0x20]         读 CommandReg：PowerDown=0（就绪；p.33/p.38）
[S mosi 0xEE 0x00 | miso 0x00 0x92]         读 VersionReg = 0x92（2.0 版；p.66）
[S mosi 0x54 0x80 | miso -]                 TModeReg = 0x80（TAuto=1、TPrescaler_Hi=0；p.60）
[S mosi 0x56 0xA9 | miso -]                 TPrescalerReg = 0xA9（169 ⇒ 25 µs/格；p.32/p.61）
[S mosi 0x58 0x03 | miso -]                 TReloadReg H = 0x03
[S mosi 0x5A 0xE7 | miso -]                 TReloadReg L = 0xE7（999 ⇒ 1000 格 = 25 ms；p.62）
[S mosi 0x2A 0x40 | miso -]                 TxASKReg = 0x40（Force100ASK；p.51）
[S mosi 0x22 0x21 | miso -]                 ModeReg = 0x21（TxWaitRF + CRCPreset=01b=6363h；p.48）
[S mosi 0x24 0x00 | miso -]                 TxModeReg = 0x00（106 kBd；p.48）
[S mosi 0x26 0x00 | miso -]                 RxModeReg = 0x00（106 kBd；p.49）
[S mosi 0x28 0x03 | miso -]                 TxControlReg = 0x03（Tx1RFEn|Tx2RFEn 开天线；p.50）
```

硬复位不产生 SPI 字节：`rst.low()` → `busy_wait_us(100)` → `rst.high()` →
`busy_wait_us(1000)`。手册只给 NRSTPD 低 ≥ **100 ns**（§8.8.1 p.34）与内部延时
td = **37.74 µs**（§8.8.2 p.34），晶振启动时间由晶体决定（**没有毫秒数**）；
100 µs/1 ms 是**驱动选择**。

## 一次命令的 SPI 事务（以 REQA 为例）

```text
[S mosi 0x02 0x00 | miso -]                 CommandReg = Idle
[S mosi 0x08 0x7F | miso -]                 ComIrqReg = 0x7F（Set1=0 ⇒ 清 7 个标志；p.40）
[S mosi 0x14 0x80 | miso -]                 FIFOLevelReg = 0x80（FlushBuffer；p.44）
[S mosi 0x12 0x26 | miso -]                 FIFODataReg = 0x26（REQA）
[S mosi 0x1A 0x07 | miso -]                 BitFramingReg = 0x07（TxLastBits=7，短帧；p.46）
[S mosi 0x02 0x0C | miso -]                 CommandReg = 0x0C（Transceive；p.70）
[S mosi 0x1A 0x87 | miso -]                 BitFramingReg = 0x87（StartSend|7；p.72）
[S mosi 0x88 0x00 | miso 0x00 0x30]         读 ComIrqReg：RxIRq|IdleIRq（有应答）
[S mosi 0x8C 0x00 | miso 0x00 0x00]         读 ErrorReg = 0
[S mosi 0x94 0x00 | miso 0x00 0x02]         读 FIFOLevel = 2
[S mosi 0x92 0x00 | miso 0x00 0x04]         读 FIFOData = ATQA 低字节 0x04
[S mosi 0x92 0x00 | miso 0x00 0x00]         读 FIFOData = ATQA 高字节 0x00
```

ANTICOLL（`93 20`）、SELECT（`93 70 DE AD BE EF 22 14 31`）、认证（`60 04` + 6×FF +
`DE AD BE EF`，再 `02 0E`）、READ（`30 04 AD 47`）、WRITE 两段、HALT（`50 00 03 0C`）
的逐字节迹见 `crates/zl/tests/driver_nfc.rs` 的 `assert_trace` 列表。

## 认证与 Crypto1 的边界（**只说做到的**）

1. **LoadKey 不是一条命令**：MFRC522 Table 149（p.70）没有 LoadKey。驱动把 12 字节
   写进 FIFO：`[0x60/0x61, 块号, key0..key5, uid0..uid3]`（§10.3.1.9 p.72），
   再写 `CommandReg = 0x0E`（MFAuthent）。
2. **成功判据**：命令结束 + `Status2Reg.MFCrypto1On = 1` + `ProtocolErr = 0`（p.73）。
   失败 ⇒ `ERR_AUTH`；卡不答 ⇒ 定时器到点 ⇒ `ERR_TIMEOUT` 并写 Idle 中止（p.70）。
3. **三遍交换与之后的加解密由 MFRC522 硬件完成**（Crypto1On=1 时它替主机加解密）。
   驱动发的是**明文命令字节**，CRC 也按明文算（MIFARE 的 CRC 在加密之前算）。
4. **Crypto1 算法不实现**：NXP 私有流密码，公开手册只说明"用于认证与加密"
   （MF1S50 §8.1 p.5、§8.2.4 p.6），没有算法描述。**本驱动不假装懂加密细节。**
5. **认证后 HALT 被具名拒绝**：MF1S50 §8.2.4 p.6 明确说 "The HLTA command needs to
   be sent encrypted to the PICC after a successful authentication in order to be
   accepted." 本驱动不做 Crypto1 ⇒ `ERR_CRYPTO1`，**不发明文帧让卡静默忽略**。
   结束会话用 `antenna_off()`：关掉天线驱动 ⇒ RF 场消失 ⇒ 卡失去供电复位
   （MFRC522 §8.6.3 p.33）。

## 具名错误与分类

三态是 `CLS_OK` / `CLS_BUSY_TIMEOUT` / `CLS_BAD_CONFIG`；三态之外还有四个补充态，
因为把"没卡""认证失败""包坏""设备坏"硬塞进三态只能撒谎：

| 码 | 值 | 含义 | 类 |
| --- | --- | --- | --- |
| `OK` | 0x00 | 成功 | `CLS_OK` |
| `ERR_BAD_CONFIG` | 0xE1 | 块号 > 63 或其它越界 | `CLS_BAD_CONFIG` |
| `ERR_BAD_LEN` | 0xE2 | 响应长度不对（不截断） | `CLS_BAD_PACKET` |
| `ERR_BAD_BCC` | 0xE3 | anticoll 的 BCC 不是前 4 字节 XOR | `CLS_BAD_PACKET` |
| `ERR_CRC` | 0xE4 | CRC-A 校验失败 | `CLS_BAD_PACKET` |
| `ERR_COLLISION` | 0xE5 | CollErr（位冲突） | `CLS_BAD_PACKET` |
| `ERR_NO_CARD` | 0xE6 | 场里没有卡（TimerIRq + FIFO 空） | `CLS_NO_CARD` |
| `ERR_TIMEOUT` | 0xE7 | `limit` 次 IRQ 查询用尽 | `CLS_BUSY_TIMEOUT` |
| `ERR_AUTH` | 0xE8 | ProtocolErr=1 或 MFCrypto1On=0 | `CLS_AUTH` |
| `ERR_NOT_INIT` | 0xE9 | 还没 `init()` | `CLS_BAD_CONFIG` |
| `ERR_BAD_VERSION` | 0xEA | VersionReg 不是 0x91/0x92 | `CLS_BAD_DEVICE` |
| `ERR_SELF_TEST` | 0xEB | 64 字节自检与表不符 | `CLS_BAD_DEVICE` |
| `ERR_NAK` | 0xEC | 卡回了 NAK（值在 `last_nak`） | `CLS_BAD_PACKET` |
| `ERR_PARITY` | 0xED | ParityErr | `CLS_BAD_PACKET` |
| `ERR_PROTOCOL` | 0xEE | ProtocolErr（非认证命令） | `CLS_BAD_PACKET` |
| `ERR_CRYPTO1` | 0xEF | 这一步需要 Crypto1（未实现） | `CLS_BAD_CONFIG` |
| `ERR_NOT_SELECTED` | 0xF0 | 还没 `select()` | `CLS_BAD_CONFIG` |
| `ERR_NOT_AUTHENTICATED` | 0xF1 | 还没认证就读/写 | `CLS_BAD_CONFIG` |
| `ERR_CASCADE` | 0xF2 | SAK 的 cascade 位=1（7 字节 UID 卡，本驱动只做 CL1） | `CLS_BAD_CONFIG` |

## 状态仓布局（`St = u8[32]`；应用只通过函数访问）

| 偏移 | 内容 |
| --- | --- |
| +0 | 标志位（bit0 init、bit1 selected、bit2 Crypto1/认证、bit3 Key B、bit4 自检过） |
| +1 | 最近错误码 |
| +2 | 最近 ErrorReg |
| +3 | 最近 ComIrqReg |
| +4 | 最近 SAK |
| +5 | 最近 BCC（收到的原值） |
| +6 | 最近操作的块号 |
| +7 | 最近响应字节数 |
| +8 | 版本寄存器 |
| +9..+10 | 最近 ATQA（小端） |
| +11..+12 | 成功计数（u16） |
| +13..+14 | 错误计数（u16） |
| +15..+18 | 最近 UID（4 字节） |
| +19 | 最近 NAK 的 4 位值 |
| +20 | 最近 DivIrqReg |
| +21 | 最近 FIFOLevel |
| +22 | 最近 CollReg |
| +23 | 最近认证用的块号 |
| +24 | 最近认证用的密钥种类 |
| +25 | 最近一次命令码 |
| +26..+31 | 保留（0） |

## 自带测试（19 个 `zl test` 块）

`zl test packages/driver/zhul/mfrc522/src/lib.zl` ⇒ `全部 19 个测试通过`。

初始化（12 事务 / 0x91 / 坏版本 / PowerDown 不落）、REQA（7 位短帧）、ANTICOLL
（BCC 对/错/冲突）、SELECT（SAK 08 的 SAK+CRC / SAK 04 cascade）、无卡 vs 超时、
认证（12 字节 FIFO + 0x0E + Crypto1On / ProtocolErr / TimerIRq 中止）、前置状态
（未 init/未 select/未认证，0 事务）、读块（18 字节 + CRC）、写块（两段 + NAK）、
HALT（ACK / 认证后 ERR_CRYPTO1）、越界块号 + `class_of` 全码 + `reset`、
自检（表对/表错）、天线开关。

**逐字节的 MOSI/MISO 迹**在 `crates/zl/tests/driver_nfc.rs`：包内测试只能看计数/返回值，
那个测试从 `zl: spi[...]` 的输出里按顺序抽事务，逐条与手写期望比（init 12 条、
REQA 12 条、ANTICOLL 16 条、SELECT 21 条、认证 19 条、READ 31 条、WRITE 两段、
HALT 14 条）。

## 资源（真机档实测，`thumbv7m-none-eabi` / `st/stm32f103c8t6`，`examples/nfc-mfrc522`）

- `llvm-size`：**text 13216 / data 104 / bss 1712**（`.text` 段 12912 + `.isr_vector` 304）；
- `zl_state` **102 B**（St 32 + Buf 18 + Uid 4 + Key 6 + Block 16 + 计数/状态 26）；
- `.data` 的 104 B 是 `zl_state` 的非零初值（示例的 `block_no = 4`），**不是包的**；
- **包自身静态 RAM 0**：`llvm-nm -S` 里没有任何 `zhul_mfrc522*` / `nxp_mfrc522*`
  的 `.bss`/`.data` 符号（包自己的符号只有 `t` 的函数）；
- 两个包的函数合计 **6770 B**（debug 档）；`llvm-nm -u` **空**。

## 未验证

- **真芯片、真模块（RC522 蓝板）、真卡、天线、RF 场**：全部未验证。没有逻辑分析仪/
  示波器，没有上过硅。
- **Crypto1 加密链路**：本驱动不实现 Crypto1；认证后的读/写之所以能工作，是因为
  MFRC522 硬件在 MFCrypto1On=1 时替主机加解密。这条路径**没有真卡数据**。
- **模块排针/供电**：本仓库没有 RC522 模块的官方原理图；上表是丝印常见接法。
- **9 MHz SPI 波形**：NSS 建立/保持、SCLK 边沿、MISO 采样点都没有量过。
- **自检**：第 2 步的 "Config command" 在 Table 149 里不存在，驱动用 `Mem`（0001b，
  25 字节）解释；64 字节期望表照 p.82 抄，但**没有在真芯片上跑过**。
- **7 字节 UID 卡**：CL2 未实现，SAK cascade 位=1 ⇒ 具名 `ERR_CASCADE`。
- **CRC 字节顺序**：低字节在前来自 MF0ICU1 Fig 14 p.16；MFRC522 手册没有逐字写。
