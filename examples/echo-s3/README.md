# `examples/echo-s3` —— ESP32-S3 UART0 字节回环（**真板未验证 ✗**）

从 UART0 **RX** 读一个字节、再从 **TX** 原样写回；每回一个字节把计数加进 `state.n`。

这是"语言层能表达 echo"（2026-10-31/11-01 的 RX 单字节轮询读 ＋ TX 运行期字节）之后的
**端到端样本**：因为自研 Xtensa 后端是逐字节轮询的，这里没有中断、没有 DMA、也没有环形缓冲。

## 构建

```sh
cargo run -p zl -- build --release --target espressif/xtensa-lx7 examples/echo-s3/main.zl
```

产物（`target/zl-build/xtensa-release-echo-s3-main/`）：

| 文件 | 是什么 |
| --- | --- |
| `app.hex` / `app.bin` | 自算 Intel HEX 与同字节扁平镜像（本示例 **403 B**：代码 375 ＋ 字面池 24，125 条指令）|
| `app.lst` | 地址 ＋ 24 位指令字清单（逐条核对用）|
| `app.espimage.bin` | ESP 应用镜像（头 24 B ＋ 段表 ＋ 校验和/摘要，`chip_id=9`）—— **不是可单独启动的整片镜像** |
| `partitions.bin` | 分区表（3 条 ＋ MD5 条目，默认 app 在 `0x10000`）|
| `app.sym` / `app.map` | 符号/映射（若该目标工具链产出）|

## 它用到的能力（都在后端里有出处）

1. `keyboard.read()` → `u8 | Empty`：读 `UART_STATUS.RXFIFO_CNT`（bits 9:0，TRM **p.961**）判空；
   非空就**读** `UART_FIFO_REG` 出队（**p.928 / p.947**）。联合值用**哨兵**约定
   （`0..=255` = `Ok`，`0xFFFF_FFFF` = `Empty`），`match` 只支持**语句位置**的 `Ok(u8)+Empty`。
2. `console.write([b])`：运行期 `u8` 写 TX FIFO —— 轮询 `UART_STATUS.TXFIFO_CNT`（bits 25:16；
   先把 bits29..31 的 TXD/RTSN/DTRN 电平挤出去，再按 `cnt ≥ 64` 等空间），再 `s8i` 写
   `UART_FIFO_REG`（**p.928/947/961**）。
3. 引脚：TX = GPIO43（IO_MUX Function 0 = U0TXD，**p.494**）、RX = GPIO44（U0RXD，**p.494/514**）。

## 真板怎么验（**尚未做 ✗**）

本机没有 ESP32-S3 板；而且仓库只产**应用镜像**，S3 ROM 需要先有 ESP-IDF 的**二级引导**
（`docs/23 §7.4` 的余项），所以这份产物目前**不能单独烧成可运行固件**。等有两样东西后按下面验：

1. 一块 S3 开发板 ＋ ESP-IDF 的 `bootloader.bin`（烧到 `0x0`）＋ 本仓库产出的
   `partitions.bin`（烧到 `0x8000`）＋ `app.espimage.bin`（烧到 `0x10000`）；
2. USB 串口打开 115200 8N1：
   - 复位后应先看到 `S3-ECHO\r\n`；
   - 用串口终端发 `A`，应收到 `A`；发 `hello` 应逐字节回 `hello`；
   - 这就是"RX + TX 运行期字节"在硅上的第一次验证。
3. **已知假设（未验证 ✗）**：波特率/接收时钟假设 ROM/二级引导已配好（后端不碰
   `UART_CLKDIV`，也没做 TRM p.943 的接收使能步骤）；轮询读只依赖 FIFO 里有字节。
4. 若收到的不是原字节：先查波特率/时钟（上面那条假设），再查 RX 脚是否真的 GPIO44。

## 证据（离线，可复跑）

```sh
cargo test -p zl-cgen-xtensa              # 158 条：含 echo 字节序列、TX 满轮询、RX/u8/match
cargo test -p zl --test xtensa_build      # 15 条：含解码指令字断言 RX 出队 / TX 写入
```

**未验证 ✗**：本示例一次都没在真板上跑过。
