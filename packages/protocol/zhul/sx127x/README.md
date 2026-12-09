# zhul/sx127x

Semtech **SX1276/77/78/79** 的 **LoRa 寄存器层**（`kind = "lib"`）：纯计算、不碰硬件，
因此**在开发机上就能完全断言**（不需要模块、天线、SPI、时钟）。

- **寄存器表**：地址、复位值、位域（`REG_*`、`VERSION_RESET`、`PA_DAC_BOOST20` …），
  逐条标了数据手册 Rev.4 的页码（Table 41 在 p.90–92，LoRa 位域在 p.108–115）。
- **编码公式**：频率字 `Frf = round(fRF × 2^19 / FXOSC)`（p.37）、十个带宽档位
  （Table 15 p.28）、SF 7..12（SF6 明确不支持）、编码率 4/5..4/8、功率 2..17 与
  +20 dBm（PaDac=0x87）、前导码 6..65535、RX 超时 4..1023 符号、负载 1..255。
- **状态机**：SLEEP/STANDBY/FSTX/TX/FSRX/RXCONTINUOUS/RXSINGLE/CAD（Table 16 p.36）
  与 `RegOpMode` 的 LoRa 位（只能在 Sleep 改）。
- **FIFO**：256 字节、TX/RX 基址、`RegFifoAddrPtr` 自动 +1、`RegFifoRxCurrentAddr`
  取包（p.34–35/p.41）。
- **DIO 映射**：DIO0 = RxDone(00) / TxDone(01) / CadDone(10)（Table 18 p.46）。
- **IRQ**：写 1 清零；RxTimeout/RxDone/CRC/ValidHeader/TxDone/…（p.111）。
- **有界等待的判据**：`irq_tx_done` / `irq_rx_done` / `irq_rx_timeout` /
  `irq_crc_error` / `wait_exhausted(polls, limit)`。**本包不做等待**（那是驱动层的事），
  也不假装知道"该等多少毫秒"。

## 编码公式与手册对照

| 项 | 公式（手册页） | 本包的整数写法 | 例 |
| --- | --- | --- | --- |
| 频率字 | `Frf = round(fRF × 2^19 / 32e6)`（§4.1.4 p.37；复位 0x6C8000 = 434 MHz，p.94/p.109） | `(freq_hz × 16384 + 500000) / 1000000`（u64 中间值） | 434 MHz → `0x6C8000`；433.92 MHz → `0x6C7AE1` = 7,109,345 |
| 频率步进 | `FSTEP = 32e6 / 2^19 = 61.03515625 Hz`（p.37） | `freq_hz_of(word)` 四舍五入回 Hz | 1 字 → 61 Hz；16384 字 → 1 MHz |
| 带宽 | RegModemConfig1[7:4]，0..9（Table 15 p.28） | `bw_code(bw_x10)` / `bw_of_code(code)`，单位 0.1 kHz；`bw_ok_at(freq, bw)` 另判 169 MHz Band 3 不支持 250/500 kHz（p.28 Note） | 125 kHz ↔ 7；7.8 kHz ↔ 0；500 kHz ↔ 9 |
| 扩频因子 | RegModemConfig2[7:4] = SF（Table 13 p.27） | `sf_code(sf)`，只收 7..12 | 12 → 12；6/13 → 0xFF（不支持） |
| 编码率 | RegModemConfig1[3:1] = 分母-4（Table 14 p.27） | `cr_code(cr)`，cr = 5..8 | 4/5 → 1；4/8 → 4 |
| 功率 | `Pout = 17-(15-OP)`，PaSelect=1（p.109）；+20 dBm 要 PaDac=0x87（p.105） | `pa_config(dbm)` / `pa_dac(dbm)` | 2 → 0xF0；14 → 0xFC；17 → 0xFF；20 → 0xFF + 0x87 |
| 前导码 | `PreambleLength` 6..65535（p.29/p.113） | `preamble_msb/lsb` | 8 → 0x00/0x08；65535 → 0xFF/0xFF |
| RX 超时 | `SymbTimeout` 4..1023 符号（p.40/p.113） | `symb_timeout_lsb/msb2` | 100 → 0x64 + 0b00；1023 → 0xFF + 0b11 |
| RSSI | `RSSI = -164 + Rssi`（LF，p.87） | `rssi_lf_dbm(raw)`（i16） | raw 100 → −64 dBm |
| SNR | `SNR = PacketSnr/4`（p.111） | `snr_cdb(raw)`（0.01 dB） | raw −7 → −175 cB = −1.75 dB |

> **433.92 MHz 的 17 Hz 差不是公式错**：7,109,345 × 61.03515625 = 433,919,982.9 Hz，
> 比 433.92 MHz 低 17 Hz —— 一个字就是 61.035 Hz，这是**量化**。能整除的频率
> （434/868/915/137/1020 MHz）回读逐位相同（test 里都钉住了）。

## API 一览

| 组 | 函数 | 说明 |
| --- | --- | --- |
| 频率 | `freq_valid` / `sx1278_freq_valid` / `ra01_band_ok` | 家族 137..1020 / SX1278 137..525 / Ra-01 模块 410..525（三个判据**分开**） |
| 频率 | `freq_word` / `freq_hz_of` | 编码 / 回读（四舍五入到 Hz） |
| 带宽 | `bw_code` / `bw_of_code` / `bw_ok_at` | 0.1 kHz ↔ 0..9；不认识 ⇒ 0xFF / 0；Band 3（137..175 MHz）拒绝 250/500 kHz |
| 扩频 | `sf_valid` / `sf_code` | 7..12；SF6 不支持 |
| 编码率 | `cr_valid` / `cr_code` / `cr_of_code` | 5..8 ↔ 1..4 |
| 功率 | `power_valid` / `pa_config` / `pa_dac` | 2..17、20；18/19 拒绝 |
| 前导码 | `preamble_valid` / `preamble_msb` / `preamble_lsb` | 6..65535 |
| RX 超时 | `symb_timeout_valid` / `symb_timeout_lsb` / `symb_timeout_msb2` | 4..1023 |
| 负载 | `payload_valid` | 1..255（0 与 >255 都非法） |
| 模式 | `opmode_lora` / `mode_of_opmode` | `0x80 + mode`；>7 ⇒ 0xFF |
| IRQ | `irq_tx_done` / `irq_rx_done` / `irq_rx_timeout` / `irq_crc_error` / `irq_valid_header` / `wait_exhausted` | 位判据 + 轮询上界判据 |
| DIO | `dio0_for_mode` | TX→0x40、RX→0x00、CAD→0x80；其余 0xFF |
| 信号 | `rssi_lf_dbm` / `rssi_hf_dbm` / `snr_cdb` / `pkt_strength_cdb_lf` | i16 dBm / 0.01 dB；包强度 0.01 dBm |
| 状态 | `crc_on_payload` / `pll_timeout` / `hop_channel` / `modem_stats_*` | `RegHopChannel` / `RegModemStat` 的位 |

## 校验与测试

```console
$ zl pkg check packages/protocol/zhul/sx127x
$ zl test packages/protocol/zhul/sx127x/src/lib.zl          # 14 个 test 块
$ cargo test -p zl --test driver_lora                          # CI：协议库 + 驱动 + 示例 + 真机档
```

输出（本机实测）：

```text
运行测试：packages/protocol/zhul/sx127x/src/lib.zl
[1/14] 频率字：手册默认 434 MHz = 0x6C8000；433.92/868/915 MHz 与 61.035 Hz 步进逐位对账
…
[14/14] 寄存器地址与复位值：Table 41 的十个关键地址；版本/同步字/OpMode 的复位值
全部 14 个测试通过
```

## 资源

**包自身静态 RAM = 0 字节**（没有 `state`、没有 static 表；全部是纯函数）。
真机档的 RAM 份额只来自调用方（驱动的 `St` 32 字节 + 两块 255 字节负载缓冲）。

## 未验证

真芯片/真模块/真天线/空中收发一律未验证（没有 SX1278 模块，也没有逻辑分析仪/频谱仪）；
频率字按标称 32 MHz 晶振计算，实际晶振误差没有实测；RSSI/SNR 的绝对精度没有外部基准
（手册 p.87 Note 2 说 −164/−157 要单点校准）；SF6/隐式头/CAD/跳频/LoRaWAN 未实现。
