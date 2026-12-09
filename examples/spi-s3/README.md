# `examples/spi-s3` —— ESP32-S3 SPI 主机（GP-SPI2）读 3 字节 ID（**真板未验证 ✗**）

往 SPI 从机写 `0x9F`（常见的读 JEDEC ID 命令），再全双工收 3 字节，把原始 3 字节从 UART0 打出来
（`SPI-ID:` 后跟 3 个原始字节 + CRLF）。

## 构建

```sh
cargo run -p zl -- build --release --target espressif/xtensa-lx7 examples/spi-s3/main.zl
```

产物在 `target/zl-build/xtensa-release-spi-s3-main/`：`app.hex`/`app.bin`/`app.lst`/`app.espimage.bin`/
`partitions.bin`。

## 引脚（IO MUX Function2 直连，不需要 GPIO 矩阵）

| 信号 | GPIO | 出处 |
| --- | --- | --- |
| CS0 | **GPIO34** | TRM **p.493 Table 6.12-1**（Function2 = FSPICS0）|
| MOSI (FSPID) | **GPIO35** | 同上（F2 = FSPID）|
| SCLK (FSPICLK) | **GPIO36** | 同上（F2 = FSPICLK）；`Spi.Master ... on chip.gpio36` 绑的就是它 |
| MISO (FSPIQ) | **GPIO37** | 同上（F2 = FSPIQ）|

这些信号在 TRM **p.486–487 Table 6.11-1** 里标着「Direct via IO MUX = yes」⇒ 后端只写 IO_MUX 的
`MCU_SEL`，**不碰 GPIO 矩阵**。（GPIO 矩阵的信号索引表在 p.483–492，将来要换任意脚时再用。）

## 它用到的能力（都有 TRM 出处）

- GP-SPI2 `0x6002_4000`（p.409）；SPI0/SPI1 是 flash/PSRAM 专用（p.1106 §30.1）。
- 初始化：SYSCON 开时钟/复位脉冲（p.831/p.833，复位位必须软件清 p.826 注 3）→ `SPI_CLK_GATE` →
  主机模式 → `SPI_CLOCK` 分频（`f=f_APB/((PRE+1)(N+1))`，主机要求 `L=N`、`H=(N+1)/2−1`，**p.1164**）→
  `SPI_MISC`（CPOL/关 CS1..5）→ 四脚 IO_MUX。
- 传输：`SPI_W0..W15` → `SPI_MS_DATA_BITLEN` → `SPI_USER` → 复位三 AFIFO → `SPI_UPDATE` 轮询 →
  `SPI_CMD.USR`（bit24）轮询自清（**p.1153–1163**）；mode 0..3 按 **Table 30.7-1 p.1144**。
- UART 打印：`console.write` 的字符串 + 运行期 `u8` 数组（元素 `state.rx[i]`，常量下标）。

## 已知假设 / 未验证 ✗

1. **时钟树假设**：后端不配 PLL/APB，假设二级引导已配到 **80 MHz**（分频公式的分子；TRM p.533
   Table 7.2-4 + p.1165 `MST_CLK_SEL=1`）。若实际 APB 不是 80 MHz，SCLK 会按比例偏。
2. **CS 时序用复位值**（`CS_SETUP`/`CS_HOLD` 未按从机调）；**只用 CS0**（CS1..5 未接）。
3. **不支持**：DMA/分段传输、2/4/8 线模式、运行期长度（缓冲只收字符串/数组字面量/定长 `state u8[N]`，1..=64 B）。
4. **8 线 flash/PSRAM 模组上 GPIO34..37 被占用**（Datasheet **p.26 §2.3.5** P3）——那种模组要换另一组
   FSPI 脚（GPIO10..14 的 F4）或走 GPIO 矩阵（有出处但本批未接）。
5. **本机没有 S3 板、也没接从机** ⇒ 本示例一次都没在真板上跑过；证据只有构建产物与
   `cargo test -p zl-cgen-xtensa`（164 条）＋ `cargo test -p zl --test xtensa_build`（16 条）。

## 真板怎么验

CS/SCLK/MOSI/MISO → GPIO34/36/35/37；从机接一个能响应 `0x9F` 的 SPI Flash（或任何 3 字节回环从机），
打开 UART0 115200 8N1，复位后应看到 `SPI-ID:` 后跟 3 个原始字节（例如 Winbond 类 Flash 的
`EF 40 18`，具体值由从机决定）。
