# zhul/ws2812

WS2812B（800 kHz 单线归零码 RGB LED）驱动：**SPI 3 位编码**、GRB、临界区整帧、
复位 ≥50 µs、具名越界错误、无 DMA。

## 为什么不是 GPIO 位拍（**先读这一节**）

WS2812B 的数据手册（`vendor/WS2812B-Adafruit.pdf`，SHA-256 `670517…`）给的窗口是：

| 参数 | 标称 | 容差 |
| --- | --- | --- |
| T0H | 0.40 µs | ±150 ns |
| T0L | 0.85 µs | ±150 ns |
| T1H | 0.80 µs | ±150 ns |
| T1L | 0.45 µs | ±150 ns |
| TH+TL | 1.25 µs | ±600 ns |
| RES 低 | > 50 µs | — |

语言层的 `busy_wait_us(u32)` 分辨率是 **1 µs**：0.40 / 0.80 µs 的高电平用整数微秒
**表达不出来**（0 µs 太短、1 µs 超过 T0H 的 0.55 µs 上限）。所以用 `busy_wait_us`
逐位凑 800 kHz 一定是**假实现**。本包改用 SPI 主机的 3 位编码：

- `0` 码 → SPI 位 `100`（高 1 位、低 2 位）
- `1` 码 → SPI 位 `110`（高 2 位、低 1 位）

F103 请求 2.4 MHz，`zl_f1_spi_br` 取不超过请求值的最小分频 ⇒ 实际 **2.25 MHz**
（每 SPI 位 444 ns），每个 WS 位 1333 ns：

| 实际 | 值 | 窗口 | 结论 |
| --- | --- | --- | --- |
| T0H | 444 ns | 250–550 | ✓ |
| T0L | 889 ns | 700–1000 | ✓ |
| T1H | 889 ns | 650–950 | ✓ |
| T1L | 444 ns | 300–600 | ✓ |
| 周期 | 1333 ns | 650–1850 | ✓ |

`busy_wait_us` 只用于**复位**（60 µs ≥ 50 µs）——那是它唯一能精确表达的部分。
SPI 连续移位不需要 DMA（一帧最多 72 字节）；**临界区**保证字节之间不被中断打断。

## API

| 函数 | 说明 |
| --- | --- |
| `encode_lo/mid/hi(b) -> u8` | 一个字节的 8 个 WS 位（MSB first）→ 3 个 SPI 字节 |
| `encode_pixel(r,g,b, out)` | 一个灯珠的 9 字节（GRB） |
| `encode_pixels(n, rgb, out) -> u8` | n 个灯珠；`ERR_EMPTY` / `ERR_TOO_MANY` |
| `send_pixel(bus, r, g, b) -> u8` | 临界区内发**恰好 9 字节** + 60 µs 复位 |
| `send_pixels(bus, n, rgb) -> u8` | 临界区内发**恰好 9n 字节**（n = 1..8）+ 复位 |
| `t0h_ok/t0l_ok/t1h_ok/t1l_ok(ns)` | 数据手册窗口判据（纯函数） |
| `spi_hz_ok(hz)` | 只接受 2.25 MHz（帧的窗口计算只对这个频率成立） |

常量：`MAX_LEDS`(8)、`RGB_BYTES`(24)、`SPI_FRAME_BYTES`(72)、`SPI_SCLK_HZ`(2 250 000)、
`T0H_NS/T0L_NS/T1H_NS/T1L_NS/TOLERANCE_NS`、`RESET_US`(60)、`OK/ERR_*`。

**颜色顺序是 GRB**（数据手册 p.5），每字节 **MSB first**；输入数组按 R,G,B 三元组排，
编码时先发 G。

## 用法

```zl
import "st/stm32f103c8t6" as chip
import "zhul/ws2812" as ws

// **必须 2.25 MHz、mode 0**（SCK 脚不用接，数据线接 MOSI = PA7）
periph bus: Spi.Master(hz = 2_250_000, mode = 0) on chip.pa7

every 1s {
  let rgb: u8[24] = [0u8, /* … 24 个 */ ]
  rgb[0] = 0x20u8   // R
  rgb[1] = 0x00u8   // G
  rgb[2] = 0x00u8   // B
  let rc: u8 = ws.send_pixels(bus, 1u8, rgb)
}
```

## 校验

```console
$ zl test packages/driver/zhul/ws2812/src/lib.zl     # 7 个测试
$ cargo test -p zl --test driver_batch2 -- ws2812        # CI：FakeSpi 事务 + 真机档 ELF + 临界区
```

`0x5A` 的逐位证据：`01011010` → `100 110 100 110 110 100 110 100` →
**`0x9A 0x6D 0x34`**（测试逐字节断言）。

## 未验证

- **真板一律未验证**：没有灯珠、没有逻辑分析仪/示波器；SPI 实际波形、灯珠是否认
  2.25 MHz 的 3 位编码、复位实际宽度都没有硅上数据。
- **5V 电平**：VIH = 0.7×VDD = 3.5 V，F103 的 3.3 V 输出**可能**不够（需电平转换）。
- 句柄频率无法运行期读取：调用方必须自己声明 2.25 MHz；`spi_hz_ok` 只是纯判据。
