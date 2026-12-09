# `examples/print-uno` —— Arduino UNO 每秒打印递增计数（**真板未验证 ✗**）

复位后打一行 `UNO-PRINT`，之后每 1 秒（`every 1s`，Timer0 溢出中断）打印 `n=<十进制>` 并自增。
这条示例专门展示 **`console.write(<整数>)` 在 AVR 后端的十进制打印**（不是原始字节：`write(65u8)` 发 `"65"`，
`write([65u8])` 才发 `0x41`）。

## 构建

```sh
cargo run -p zl -- build --release --target zhul/avr examples/print-uno/main.zl
```

产物：`target/zl-build/avr-release-print-uno-main/`（**约 4.7 KB / 2385 条指令**，含 `app.hex`/`app.bin`/`app.lst`
与 STK500 烧写计划）。为什么这么大：十进制换算被**内联**在 `every` 体里（AVR 无硬件除法，10 的幂重复减法
是逐位展开的代码）；32 KB Flash 的 UNO 仍足够。

## 它用到的能力（都有出处）

| 能力 | 说明 / 出处 |
| --- | --- |
| `console.write(state.n)`（u32）| **10 的幂重复减法**：`CP/CPC` 比较 + `SUB`/`SBC` 减 + `INC` 计数 + 前导零抑制；`zl-avr-sim` 逐字节对拍 `0xFFFF_FFFF` ⇒ `"4294967295"` |
| `console.write("n=")` / `"\r\n"` | 字符串按原始字节发（直写路径等 `UDRE0`，§19.6.3 p.151）|
| `every 1s { … }` | Timer0 溢出中断；基准节拍由后端按 F_CPU 算（板级包 16 MHz）|
| ISR 现场保护 | `r0 + SREG + r16..19 + r24..27(+Z)`；十进制换算与 UART 环都在中断里安全（跨语句状态在 SRAM）|
| `state.n`（u32）| SRAM 4 字节槽；`state` 从 SRAM 0x0100 起 |

## 真板怎么验（**尚未做 ✗**）

1. 烧写（STK500 探针）：

   ```sh
   zl probe flash ../../target/zl-build/avr-release-print-uno-main/app.hex \
     --probe zhul/avr-stk500 --port /dev/cu.usbserial-XXXX
   ```

2. 串口 115200 8N1：复位后应看到 `UNO-PRINT\r\n`，之后每秒一行 `n=0`、`n=1`、…（约 1 s 一行，
   实际节拍取决于 Timer0 分频与 F_CPU 假设）。
3. 边界：让它跑到 10（位数跃迁）、100、1000（10 位需要很久）；或把初值改成 `4294967294u32`
   看 `4294967295` 的 10 位输出。

**未验证 ✗**：本机没有 UNO 板；证据 = 构建产物 + `zl-avr-sim`（USART/周期模型 45 条测试）+
`crates/zl-cgen-avr/tests/semantics.rs` 的十进制真跑对拍（37 条，含 u32 MAX）。
