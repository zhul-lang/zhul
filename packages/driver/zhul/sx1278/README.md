# zhul/sx1278

Semtech **SX1278**（安信可 **Ra-01 / Ra-02** 模块）的 LoRa 收发驱动（`kind = "driver"`）。
协议事实全部在 `zhul/sx127x`（寄存器表/公式/状态机/DIO/IRQ）；本包只做**模块语义**：
初始化序列、FIFO 事务、TX/RX 状态迁移、有界等待、具名错误、语义结果。

- **不碰芯片包/板级包**：每条函数收 `Spi.Master` + 两个 `Gpio.Output`（片选、复位）。
  DIO0 可选、**不是必需** —— 驱动轮询 `RegIrqFlags` 判完成，所以宿主档能用 `FakeSpi`
  逐字节断言。
- **包自身静态 RAM = 0**：状态由调用方用 `St = u8[32]` 持有；收发缓冲
  `Payload = u8[255]` 也由调用方给。
- **无堆、无浮点**：时间只有 `busy_wait_us`（复位/模式切换，手册数字）与**轮询次数**
  （TX/RX 完成，有界预算，不是编出来的毫秒数）。

## 接线（Ra-01/Ra-02 模块手册 p.4）

| 模块脚 | 接到 | 说明 |
| --- | --- | --- |
| 3.3V (3) | 3.3V | 模块手册 p.7：供电电流要 **>250 mA** |
| GND (2/9/16) | GND | — |
| SCK (12) | PA5 | SPI1_SCK |
| MISO (13) | PA6 | SPI1_MISO |
| MOSI (14) | PA7 | SPI1_MOSI |
| NSS (15) | PB12 | 普通输出做片选（语言层 `Spi.Master` 没有片选概念） |
| RESET (4) | PB13 | 普通输出；驱动拉低 100 µs、释放后等 5 ms（手册 §7.2.2 p.116） |
| DIO0 (5) | 可选 | 驱动不用它（轮询 IRQ）；想用中断就接，init 后映射为 RxDone、send 时改成 TxDone |

**SPI 频率 = 9 MHz**：SX1278 上限 `FSCK ≤ 10 MHz`（数据手册 p.22 Table 11）；
F103 的 SPI1 在 APB2（72 MHz），`SCLK = fPCLK/2^(BR+1)`，请求 10 MHz 时 `zl_f1_spi_br`
返回 **BR=2 ⇒ 9 MHz**（BR=1 的 18 MHz 超手册）。所以 9 MHz 是这块板能给出的、
不超过手册上限的最高档。示例声明 `hz = 9_000_000`；`driver_lora` 测试把 `drivers.h`
编成宿主程序，断言 `br(72 MHz, 10 MHz)=2`、`SCLK=9 MHz`、`br(72 MHz, 18 MHz)=1`。

> **引脚绑定直接写在示例里**：`periph bus: Spi.Master(...) on chip.pa5`、
> `periph cs: Gpio.Output on chip.pb12`、`periph rst: Gpio.Output on chip.pb13`。
> 编译器已经修好「芯片包 import 的别名登记」（见 `docs/15` §S40），`on chip.*` 会正确
> 生成 `zl_pins[]`，不再需要 `src/pins.zl` 这层绕行。另外 PA4/PA3 不在本芯片包的
> `[pin.*]` 表里，所以片选/复位用 PB12/PB13。

## 一句话用法

```zl
import "st/stm32f103c8t6" as chip
import "zhul/sx1278" as lora

periph bus: Spi.Master(mode = 0, hz = 9_000_000) on chip.pa5
periph cs:  Gpio.Output on chip.pb12
periph rst: Gpio.Output on chip.pb13

state Radio = {
  st: lora.St = 0
  tx: lora.Payload = 0
  rx: lora.Payload = 0
}

// 初始化一次（返回具名码；不夹取任何非法值）
fn up() {
  let c: lora.Cfg = lora.config(433_920_000u32, 9u8, 1250u16, 5u8, 17u8, 8u16, 100u16)
  let rc: u8 = lora.init(bus, cs, rst, c, inout state.st)
  // rc == lora.OK / ERR_BAD_FREQ / ERR_BAD_SF / …（见下表）
}

// 发 4 字节；limit 是有界轮询预算，不是毫秒
fn tx() {
  state.tx[0] = 0xC0u8
  let rc: u8 = lora.send(bus, cs, state.tx, 4u16, inout state.st, 100_000u32)
  // ERR_TX_TIMEOUT / ERR_BAD_LEN / ERR_NOT_INIT …
}

// 收一包（RXSINGLE，硬件超时 100 符号）；没包 ⇒ ERR_RX_TIMEOUT，不是错
fn rx() {
  let rc: u8 = lora.recv(bus, cs, inout state.rx, inout state.st, 200_000u32)
  if rc == lora.OK {
    let n: u8 = lora.rx_len(inout state.st)
    // state.rx[0..n]
  } else if rc == lora.ERR_CRC {
    // 数据仍然读出来了（p.35），但包不合法
  } else {
    // ERR_RX_TIMEOUT：用 lora.last_irq(inout state.st) 区分 0x80（硬件超时）
  }
}
```

## API

| 函数 | 说明 |
| --- | --- |
| `config(freq_hz, sf, bw_x10, cr, power_dbm, preamble, symb_timeout) -> Cfg` | 构造配置；CRC 默认开、同步字 0x12 |
| `with_crc(cfg, enable) / with_sync(cfg, word)` | 返回修改副本（记录不能作 `inout`） |
| `validate(cfg) -> u8` | 第一个具名错误（频率→SF→带宽→编码率→功率→前导码→超时） |
| `init(spi, cs, rst, cfg, st) -> u8` | 复位 + 模式切换 + 版本校验 + 全部配置 |
| `send(spi, cs, data, n, st, limit) -> u8` | 填 FIFO → 长度 → TX → 有界等 TxDone → 清 IRQ |
| `recv(spi, cs, out, st, limit) -> u8` | RXSINGLE → 有界等 RxDone/RxTimeout → 读包 → 清 IRQ |
| `rssi(spi, cs, st) -> i16` | 当前 RSSI（dBm，LF 端口 `-164 + Rssi`） |
| `snr(spi, cs, st) -> i16` | 最近包的 SNR（**0.01 dB**，`PacketSnr × 25`） |
| `packet_status(spi, cs, st) -> PktStatus` | RSSI/SNR/CRC/PLL/长度/频道/ModemStat/IRQ 一次读齐 |
| `sleep(spi, cs, st) / standby(spi, cs, st) -> u8` | 写 `0x80` / `0x81` |
| `reset(st)` | 清 32 字节状态仓（不动硬件） |
| `initialized / last_error / last_irq / last_len / rx_len / tx_count / rx_count / error_count / mode / freq_word / frequency_hz / rssi_raw / snr_raw / modem_stat / hop_channel_byte` | 状态查询 |
| `class_of(code) -> u8` | 归到 `CLS_OK / CLS_BUSY_TIMEOUT / CLS_BAD_CONFIG`（+ `CLS_BAD_DEVICE` / `CLS_BAD_PACKET`） |

### 具名错误（**不静默、不夹取**）

| 码 | 名称 | 类 | 什么时候 |
| --- | --- | --- | --- |
| `0x00` | `OK` | `CLS_OK` | 成功 |
| `0xE1` | `ERR_BAD_FREQ` | Bad-config | 频率不在 SX1278 的 137..525 MHz |
| `0xE2` | `ERR_BAD_SF` | Bad-config | SF 不在 7..12（**SF6 也不收**，它有独立的 implicit 路径） |
| `0xE3` | `ERR_BAD_BW` | Bad-config | 带宽不是 Table 15 的十档之一；或 169 MHz Band 3（137..175）下的 250/500 kHz（p.28 Note） |
| `0xE4` | `ERR_BAD_CR` | Bad-config | 编码率分母不在 5..8 |
| `0xE5` | `ERR_BAD_POWER` | Bad-config | 功率不是 2..17 或 20 dBm（18/19 不夹到 17/20） |
| `0xE6` | `ERR_BAD_PREAMBLE` | Bad-config | 前导码不在 6..65535 |
| `0xE7` | `ERR_BAD_SYMB` | Bad-config | RX 超时不在 4..1023 符号 |
| `0xE8` | `ERR_BAD_LEN` | Bad-config | 负载 0 或 >255（超 FIFO） |
| `0xE9` | `ERR_BAD_VERSION` | Bad-device | `RegVersion != 0x12`（SPI 不通/不是 SX127x） |
| `0xEA` | `ERR_TX_TIMEOUT` | **Busy-timeout** | `limit` 次 IRQ 查询都没 TxDone |
| `0xEB` | `ERR_RX_TIMEOUT` | **Busy-timeout** | 硬件 RxTimeout 或 `limit` 用尽（`last_irq()` 区分） |
| `0xEC` | `ERR_CRC` | Bad-packet | PayloadCrcError（**数据仍读出**） |
| `0xED` | `ERR_PLL_TIMEOUT` | Bad-device | `RegHopChannel[7] = 1` |
| `0xEE` | `ERR_NOT_INIT` | Bad-config | 未 `init()` 就 `send()`/`recv()` |

**三态**（题目要求的 Ok / Busy-timeout / Bad-config）由 `class_of()` 给出；
`CLS_BAD_DEVICE` / `CLS_BAD_PACKET` 是"不能撒谎"的两个补充态 —— 把版本错或 CRC 错
硬塞进三态里的任何一格都会误导调用方。

## 逐字节证据（`FakeSpi`，全部无硬件）

初始化（`config(433_920_000, 12, 1250, 5, 17, 8, 100)`，`FakeSpi(miso=[0x00,0x12])`）：

```text
txn=1  [S mosi 0x01 0x00 | miso -]           // RegOpMode = 0x00（FSK Sleep）
txn=2  [S mosi 0x01 0x80 | miso -]           // RegOpMode = 0x80（LoRa Sleep）→ 等 1ms
txn=3  [S mosi 0x42 0x00 | miso 0x00 0x12]   // RegVersion = 0x12
txn=4  [S mosi 0x01 0x81 | miso -]           // RegOpMode = 0x81（Standby）
txn=5  [S mosi 0x06 0x6C | miso -]           // Frf[23:16]
txn=6  [S mosi 0x07 0x7A | miso -]           // Frf[15:8]
txn=7  [S mosi 0x08 0xE1 | miso -]           // Frf[7:0]   = 0x6C7AE1 = 7,109,345
txn=8  [S mosi 0x09 0xFF | miso -]           // RegPaConfig（PA_BOOST 17 dBm）
txn=9  [S mosi 0x1D 0x72 | miso -]           // MC1：BW=125k(7)、CR=4/5(1)
txn=10 [S mosi 0x1E 0xC4 | miso -]           // MC2：SF=12、CRC on、SymbTimeout[9:8]=0
txn=11 [S mosi 0x1F 0x64 | miso -]           // SymbTimeoutLsb = 100 符号
txn=12 [S mosi 0x26 0x04 | miso -]           // MC3：AgcAutoOn
txn=13 [S mosi 0x20 0x00 | miso -]           // PreambleMsb
txn=14 [S mosi 0x21 0x08 | miso -]           // PreambleLsb = 8
txn=15 [S mosi 0x39 0x12 | miso -]           // SyncWord = 0x12
txn=16 [S mosi 0x0E 0x00 | miso -]           // FifoTxBaseAddr = 0x00
txn=17 [S mosi 0x0F 0x00 | miso -]           // FifoRxBaseAddr = 0x00
txn=18 [S mosi 0x11 0x00 | miso -]           // IrqFlagsMask = 0（全开）
txn=19 [S mosi 0x40 0x00 | miso -]           // DioMapping1：DIO0=RxDone
txn=20 [S mosi 0x12 0xFF | miso -]           // 写 1 清全部 IRQ
```

发送 4 字节（`data=11 22 33 44`，第一次查 IRQ 就 TxDone）：

```text
txn=21 [S mosi 0x01 0x81 | miso -]           // Standby（FIFO 只能在这里填）
txn=22 [S mosi 0x40 0x40 | miso -]           // DIO0 = TxDone
txn=23 [S mosi 0x0D 0x00 | miso -]           // FifoAddrPtr = TX base
txn=24 [S mosi 0x00 0x11 | miso -]           // FIFO[0]
txn=25 [S mosi 0x00 0x22 | miso -]           // FIFO[1]
txn=26 [S mosi 0x00 0x33 | miso -]           // FIFO[2]
txn=27 [S mosi 0x00 0x44 | miso -]           // FIFO[3]
txn=28 [S mosi 0x22 0x04 | miso -]           // PayloadLength = 4
txn=29 [S mosi 0x01 0x83 | miso -]           // RegOpMode = TX
txn=30 [S mosi 0x12 0x00 | miso 0x00 0x08]   // IrqFlags：TxDone
txn=31 [S mosi 0x12 0xFF | miso -]           // 清 IRQ
```

发送超时（`limit=3`，一直 0x00）：`txn=27..29` 是三次 `[S mosi 0x12 0x00 | miso 0x00 0x00]`，
随后 `[S mosi 0x01 0x81 | miso -]`（回 Standby）+ `[S mosi 0x12 0xFF | miso -]`（清 IRQ），
返回 `ERR_TX_TIMEOUT`。

接收 3 字节（RxDone，CRC 对）：

```text
txn=21 [S mosi 0x01 0x81 | miso -]           // Standby
txn=22 [S mosi 0x40 0x00 | miso -]           // DIO0 = RxDone
txn=23 [S mosi 0x0D 0x00 | miso -]           // FifoAddrPtr = RX base
txn=24 [S mosi 0x12 0xFF | miso -]           // 清旧 IRQ
txn=25 [S mosi 0x01 0x86 | miso -]           // RXSINGLE
txn=26 [S mosi 0x12 0x00 | miso 0x00 0x40]   // IrqFlags：RxDone
txn=27 [S mosi 0x13 0x00 | miso 0x00 0x03]   // RxNbBytes = 3
txn=28 [S mosi 0x1C 0x00 | miso 0x00 0x40]   // HopChannel：CrcOnPayload
txn=29 [S mosi 0x10 0x00 | miso 0x00 0x00]   // FifoRxCurrentAddr = 0
txn=30 [S mosi 0x0D 0x00 | miso -]           // FifoAddrPtr = 0
txn=31 [S mosi 0x00 0x00 | miso 0x00 0xAA]   // 数据 0
txn=32 [S mosi 0x00 0x00 | miso 0x00 0xBB]   // 数据 1
txn=33 [S mosi 0x00 0x00 | miso 0x00 0xCC]   // 数据 2
txn=34 [S mosi 0x12 0xFF | miso -]           // 清 IRQ
txn=35 [S mosi 0x01 0x81 | miso -]           // 回 Standby
```

CRC 错：`txn=26` 的 IRQ 是 `0x60`（RxDone|PayloadCrcError），数据**照样**读出
（`0xDE 0xAD`），函数返回 `ERR_CRC`。

## 资源（真机档实测，`thumbv7m-none-eabi` / `st/stm32f103c8t6`，示例 `examples/lora-sx1278`）

| 项 | 数字 |
| --- | --- |
| `llvm-size` 的 `.text` | **11428 B**（含 `.isr_vector` 304 B；`.text` 段本身 11124 B） |
| `.data` | **0 B** |
| `.bss` | **2272 B**（运行时串口环 1024 + `zl_state` 560 + 运行时表 ~688） |
| `zl_state` | **560 B** = `St` 32 + `tx` 255 + `rx` 255 + 应用计数/状态 18 |
| 包的**静态** RAM | **0 B**（没有 `state`、没有 static 表） |
| 调用方要给的缓冲 | `St` 32 + `Payload` 2×255 = **542 B** |
| `llvm-nm -u` | **空** |

> `.bss` 里的 1024 B 是芯片运行时的串口环，不是本包的；`zl_state` 里 542 B 是调用方
> 的缓冲。**包自身静态 RAM 0** 是设计目标，也是这份数字能对上的原因。

## 校验与测试

```console
$ zl pkg check packages/driver/zhul/sx1278
$ zl test packages/driver/zhul/sx1278/src/lib.zl          # 14 个 test 块
$ zl test examples/lora-sx1278/src/main.zl                    # 6 个 test 块（FakeSpi 回放）
$ cargo test -p zl --test driver_lora                         # CI：包 + 示例 + 真机档 ELF + llvm-size
$ zl build --target thumbv7m-none-eabi examples/lora-sx1278/src/main.zl
```

本机实测输出：

```text
[1/14] init：复位 100µs + 5ms、0x00→0x80 后等 1ms、读版本 0x12、20 个事务逐条对账
…
[14/14] reset：32 字节清零；getter 的默认值（未 init 时 freq/word/rx_len 都是 0）
全部 14 个测试通过
```

## 未验证（**全部点名**）

真芯片/真模块/真天线/真实空中收发一律未验证；真板 9 MHz SPI 波形、NSS 建立/保持、
+20 dBm 档、RSSI/SNR 绝对精度、DIO0 中断路径、SF6/隐式头/CAD/跳频/LoRaWAN 都没做。
断言只证明"字节 → SPI 事务 → 寄存器状态机"与生成物/链接产物对，**不证明接上模块就能通**。
