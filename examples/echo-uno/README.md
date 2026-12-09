# `examples/echo-uno` —— Arduino UNO 串口字节回环（**真板未验证 ✗**）

复位后从 USART0 打一行 `UNO-ECHO`（带 `\r\n`），之后**收到什么就回什么**，并把收到的字节数累加进
`state.n`（u16）。这是 AVR 后端"UART 收发 + 环 + 循环/`match`"能力的端到端样本。

## 构建

```sh
cargo run -p zl -- build --release --target zhul/avr examples/echo-uno/main.zl
```

产物在 `target/zl-build/avr-release-echo-uno-main/`（本示例约 **1.9 KB / 950 条指令**，
含 `app.hex`/`app.bin`/`app.lst` 与 STK500 烧写计划）。

## 它用到的能力（都有出处）

| 能力 | 说明 / 出处 |
| --- | --- |
| `console.write_line("…")` | 行结束符由运行时追加 **`\r\n`**（`spec/stdlib.md` G1）|
| `console.read()` → `u8 \| Empty` | 读接收环；`__isr_usart_rx__` 每字节入 128 B 软环，`RXC0` 由读 `UDR0` 清（数据手册 **§19.7.3 p.154**）|
| `console.write([b])` | 运行期 `u8` 写 TX：环路径由 `__isr_usart_udre__` 搬 `UDR0`（`UDRE0` 语义 **§19.6.3 p.151**）|
| `loop {}` / `match`（语句位置）| 控制流；`Empty` 分支空转一圈 |
| `state.n`（u16）| SRAM 变量区（`state` 从 SRAM 0x0100 起）|
| F_CPU | 板级包 `arduino/uno` 的 `[clock] sysclk_hz = 16 MHz`（板载 Y1）；缺了会 `E8002 what=F_CPU`，**不猜** |

## 真板怎么验（**尚未做 ✗**）

1. 烧写（STK500/自研探针，仓库根或示例目录里跑）：

   ```sh
   zl probe flash ../../target/zl-build/avr-release-echo-uno-main/app.hex      --probe zhul/avr-stk500 --port /dev/cu.usbserial-XXXX
   ```

2. 串口 115200 8N1：复位后应看到 `UNO-ECHO\r\n`；发 `hello` 应逐字节回 `hello`；
   连续发多字节不应丢（环 128 B，RX ISR 一个不丢）。
3. 边界：发 `\r\n`、发满 >128 B（应看到 `!` 标记与计数，见 AVR 环溢出约定）、发 0x00/0xFF。

**未验证 ✗**：本机没有 UNO 板；证据是构建产物 + `zl-avr-sim` 的 USART0 模型真跑
（`cargo test -p zl-avr-sim` 45 条、`cargo test -p zl-cgen-avr` semantics 33 条，含 TX 直写/环、
RX 环多字节不丢、`Empty`、UDRE ISR 排空、2 级 FIFO/时序）。
