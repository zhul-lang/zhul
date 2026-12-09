# `examples/uart-echo` —— 串口自检固件（UNO / GD32VF103）

配套工具：`tools/uart-selftest.py`（纯 `termios`，不需要 pyserial）。
三个档位的判据、退出码与 JSON 形状见工具文件头；本 README 只写**怎么接线、怎么烧、怎么复跑**，
以及真板上实测到的原始数字。

## 1 文件布局

- `main.zl`：Arduino UNO（ATmega328P）版，**自研 AVR 后端**（`zhul/avr`）。
  逐字节回显 + 每秒 `TICK:<n>,V:<n%100>` + `PING`→`PONG`。
- `gd32/main.zl`：GD32VF103CBT6 版，C 后端（`zhul/rv32imac`）。
  **逐字节回显**（与 UNO 版同一套协议）：USART0 **RX 中断**（`CTL0.RBNEIE`，UM Rev1.5
  §16.4.4 印刷 p.328）把字节搬进运行时的 **128 B/句柄环**，`read()` 从环里取
  （`docs/22` H9）。每拍 16 次 `pump()` = 16 kB/s，115200 的线速 11.52 kB/s ⇒ 39% 余量。
  修前它只能做「32 B 行缓冲 + 十六进制行」的回显，因为 C 后端每个 1 ms 节拍会把 USART
  字节收进行缓冲，`read()` 拿不到硬件字节（H9 的原始问题）。
- `zl.toml`：UNO 版依赖（`arduino/uno` 给 16 MHz 时钟，`microchip/atmega328p` 给
  AVR 寄存器/向量/STK500 事实）。
- `gd32/zl.toml`：GD32 版依赖（板级包只给 8 MHz `[clock]`；芯片包给 PA9/PA10 与 USART0）。

## 2 UNO：接线与烧写

UNO 的 USB 转串口在板载 ATmega16U2 上，**一根 USB 线就够**：

- TX = PD1、RX = PD0（ATmega328P 数据手册 p.3 引脚表；芯片包 `[boot.stk500]` 也是这两条）；
- 115200 8N1；
- 打开 `/dev/cu.usbserial-*` 会拉 DTR，经 100 nF 复位 UNO ⇒ Optiboot 约 1 s 后跳应用。
  工具的 `--boot-wait` 默认 1.5 s 就是等这段。

```sh
# 仓库根
./target/debug/zl build --rebuild --target zhul/avr examples/uart-echo/main.zl

cd examples/uart-echo
../../target/debug/zl probe flash ../../target/zl-build/avr-debug-uart-echo-main/app.hex \
  --probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
../../target/debug/zl probe verify ../../target/zl-build/avr-debug-uart-echo-main/app.hex \
  --probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
```

烧写器是**我们自己的 STK500 v1**（`crates/zl-probe/src/avr_stk500.rs`），不调 avrdude；
HEX 是 `zl-cgen-avr` 自己算的，不调 avr-gcc/avr-objcopy。

## 3 宿主自检（三档）

```sh
# ① 适配器回环：需要人手把 USB 转串口的 TX 与 RX 短接（拔掉 UNO，杜邦线短接）
python3 tools/uart-selftest.py --port /dev/cu.usbserial-1110 --loopback

# ② 板端回显：100 轮 × 64 B，每轮 序列号(u16 LE) + 载荷 + CRC16
python3 tools/uart-selftest.py --port /dev/cu.usbserial-1110 --echo
python3 tools/uart-selftest.py --port /dev/cu.usbserial-1110 --echo --rounds 100 --bytes 64 --json

# ③ 板端节拍流：n 严格 +1、V = n%100、间隔均值/抖动
python3 tools/uart-selftest.py --port /dev/cu.usbserial-1110 --stream --duration 10
python3 tools/uart-selftest.py --port /dev/cu.usbserial-1110 --stream --duration 10 --json
```

退出码：`0` 全过、`1` 有检查失败、`2` 用法错误、`3` 串口打不开。
`--json` 的权威字段：`ok` / `checks[]` / `stats{}` / `errors[]`。

无硬件也能跑（PTY 夹具，走同一套 `termios`/解析/判据）：

```sh
python3 tools/uart-selftest.py --fixture echo-ok --json
python3 tools/uart-selftest.py --fixture echo-drop-one --json
python3 tools/uart-selftest.py --fixture echo-corrupt-crc --json
python3 tools/uart-selftest.py --fixture echo-timeout --json
python3 tools/uart-selftest.py --fixture stream-gap --json --duration 1.2
python3 tools/uart-selftest.py --fixture stream-jitter --json --duration 1.5
python3 tools/uart-selftest.py --fixture loopback-ok --json
```

夹具的断言在 `crates/zl/tests/uart_selftest.rs`（11 条）。

## 4 协议

### 4.1 回显帧（`--echo`，raw）

每轮固定 `--bytes`（默认 64）字节：

```text
seq: u16 LE (2 B)  |  payload: (bytes-4) B  |  crc16(seq+payload): u16 LE (2 B)
```

- `payload[i] = (seq*31 + i*7 + 0xA5) & 0xFF`（覆盖各种字节值，避免全 0）；
- CRC 是 CRC-16/CCITT-FALSE（poly 0x1021、init 0xFFFF、不反转、无 xorout）；
- 宿主逐字节比对，并**独立**重算收到的 CRC；
- 失败时 `errors[0]` 给出 `round`、`offset`（第几个字节，0 基）、`expected`/`actual`
  以及十六进制形式。

### 4.2 节拍行（`--stream`）

```text
TICK:<n>,V:<n%100>\r\n
```

- `n` 是**十进制、5 位补零**（`TICK:00001,V:01`）；宿主按整数解析，所以补零不影响判据；
- `n` 只在**真的发出去**时 +1：有回显流量时固件暂停 TICK（`quiet` 计数），
  所以宿主看到的相邻两行一定差 1，不会因为暂停而跳号；
- `V` 直接取十进制数字的 `t1 t0` 两位，不做取余（AVR 后端没有除法）。

### 4.3 PING

收到 4 个字符 `PING` ⇒ 回 `PONG\r\n`（同时 `PING` 本身会被回显）。
UNO 实测：发 `PING`，收到 `50 49 4e 47 50 4f 4e 47 0d 0a`（`PINGPONG\r\n`）。

## 5 AVR 后端：非阻塞收发怎么做的

固件源码只写 `match console.read() { byte => … Empty => … }` 与
`console.write([byte])`；非阻塞在 `zl-cgen-avr` 里：

- **RX**：`USART_RX` 中断把 `UDR0` 搬进 **128 B 环**。环满 ⇒ 丢弃该字节、
  `rx_drop` 饱和 +1，并置“待发 `!` + 计数”标记（**不静默**）。
- **TX**：`console.write` 只把字节放进 **128 B 环**并打开 `UDRIE0`；
  `USART_UDRE` 中断排空。环满 ⇒ `tx_drop` 饱和 +1，并置“待发 `?` + 计数”标记。
- **`every 1ms` 每拍调 16 次 `pump()`**：16 kB/s > 115200 8N1 的 11.52 kB/s 线速，
  RX 环 128 B 够 11 ms 的流量。`pump()` 只生成一份（`CALL fn_pump`）。
- **溢出标记**：TX 环空下来时，`USART_UDRE` ISR 依次发
  `!` + `rx_drop`、`?` + `tx_drop`（各 1 字节计数，饱和 255），然后才关 `UDRIE0`。
  正常流量下这两个标记不会出现；出现就说明环满过，宿主会把它当“非期望字节”报出来。
- **有界**：两个环都是 128 B；`head/tail` 是 u8、用 `& 0x7F` 回绕；
  `rx_drop`/`tx_drop` 是 u8，饱和到 255。没有无界分配。
- **TICK 不插队**：每收到一个字节 `quiet = 0`，`every 1ms` 把它加到 200；
  `every 1s` 只有在 `quiet == 200` 时才发 TICK。于是回显期间不会有 TICK 行混进字节流。

> 本轮在 AVR 后端补/修的东西（都会在编译期点名不支持的形状，不静默降级）：
> `Uart.read()` + `match` 的 `Ok(b)`/`Empty` 两分支；`console.write([expr])` 运行期字节；
> 无参用户函数 + `CALL`；`state` 初值写进 SRAM；`if` 的 `BREQ/BRNE` 方向与 k=1；
> 二元运算/比较的 lhs 不再被右边常量求值踩掉（改用 SRAM 临时量）；
> `LD Rd,Z` 的编码（`0x8000`，不是 `LDS` 的 `0x9000`）。
> 纯字符串字面量的程序仍走原来的直写路径，`examples/blink-uno` 产物**逐字节不变**
> （已用改前备份对拍）。

## 6 真板实测（Arduino UNO，`/dev/cu.usbserial-1110`）

固件：`target/zl-build/avr-debug-uart-echo-main/app.hex`（4240 B，34 页）。
烧写：`zl probe flash` 的 STK500 帧全通（`GET_SYNC` 第 4 次才通 —— DTR 复位窗口），
`zl probe verify` 逐页读回 `mismatches=0`。

### 6.1 `--echo`（100 轮 × 64 B）

```text
checks: rounds 100/100 ｜ lost-bytes 0 ｜ bad-bytes 0 ｜ crc16 0 ｜ timeouts 0
stats: rounds_expected=100 rounds_ok=100 rounds_failed=0
       bytes_sent=6400 bytes_received=6400
       lost_bytes=0 bad_bytes=0 timeouts=0 crc_errors=0 desyncs=0
       elapsed_s=0.757 throughput_bps=8454.1
```

（吞吐是 6400 B / 0.749 s；线速上限 11520 B/s。每一轮都逐字节相等，CRC 独立重算通过。）

### 6.2 `--stream`（10 s）

```text
checks: lines 9 ｜ sequence 0 ｜ v-value 0 ｜ jitter OK
stats: lines=9 sequence_gaps=0 v_mismatches=0 bad_lines=0
       interval_mean_ms=1024.034
       interval_stdev_ms=0.099
       interval_min_ms=1023.868 interval_max_ms=1024.166
       jitter_ms=0.298 max_abs_dev_ms=0.166
```

`1024 ms` 不是错：Timer0 基准 1 ms 的 reload 是 `round(16 MHz·1 ms/1024) = 16 tick`
⇒ 1.024 ms/拍，1000 拍 = 1.024 s。抖动 std **0.099 ms**（约 0.01%；多次运行 0.08–0.12 ms），说明节拍是稳的。

### 6.3 PING

```text
发: 50 49 4e 47 ("PING")
收: 50 49 4e 47 50 4f 4e 47 0d 0a ("PINGPONG\r\n")
```

## 7 适配器回环（`--loopback`）

**本轮未做真机回环**：需要人手拔掉 UNO，把 USB 转串口的 **TX 与 RX 短接**（同一根
杜邦线；注意不要接到 UNO 的 PD0/PD1 上）。工具已经写好并通过 PTY 夹具验证：
payload = `0..255` 全部字节值 + 256 B 递增计数 + CRC16，共 514 B；逐字节比对，
失败报索引/期望/实际。

短接后复跑：

```sh
python3 tools/uart-selftest.py --port /dev/cu.usbserial-1110 --loopback --json
```

预期 `bytes_sent=514 bytes_received=514 mismatched_bytes=0 ok=true`。
如果收到 0 字节，先查短接是否真的跨在 TX/RX 上（不是 GND），以及 `/dev/cu.*` 是否是
那只适配器。

## 8 GD32VF103：构建与烧写步骤（真板未验证）

**本轮没有第二块 GD32VF103 真板**：`/dev/cu.usbserial-1110` 上接的是 UNO。
所以 GD32 这版只做到「编译通过 + `app.bin` 产出」，**真板 `--echo`/`--stream` 未验证**，
不假装跑过。接上板子后按下面做：

1. 接线（USB-TTL）：TTL 的 **RX ← PA9**、**TX → PA10**、**GND ↔ GND**；不要接 3.3 V
   （板子自己供电）。
2. 进引导：**BOOT0 = 1、BOOT1 = 0，然后复位**（GD32VF103 User Manual Rev1.5 §1.4
   Table 1-3 p.29：复位后 CK_SYS 第 4 个上升沿采样 BOOT0/BOOT1）。软件拉不了 BOOT0，
   这一步必须人手/跳线。
3. 构建（本机 clang 带 riscv32 后端）：

   ```sh
   ./target/debug/zl build --release --rebuild --target zhul/rv32imac \
     --cc /opt/homebrew/opt/llvm/bin/clang \
     -o target/zl-build/uart-echo-gd32/app.elf examples/uart-echo/gd32/main.zl
   ```

   本轮产物：`target/zl-build/rv32imac-release-gd32-main/app.bin`（**4956 B**；H9 之前是 4272 B
   —— 多了 RX 中断搬字节 + 128 B 环那部分）。
4. 烧写/读回（`zhul/gd32vf103-usart`，AN3155；与 STK500 不是同一套帧）：

   ```sh
   cd examples/uart-echo/gd32
   ../../../target/debug/zl probe flash ../../../target/zl-build/uart-echo-gd32/app.bin \
     --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-XXXX
   ../../../target/debug/zl probe verify ../../../target/zl-build/uart-echo-gd32/app.bin \
     --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-XXXX
   ```

5. **把 BOOT0 跳回 0 再复位**，程序才从 Flash 启动。
6. 自检（**逐字节**，与 UNO 版同一档，不再需要 `--encoding hex-line`）：

   ```sh
   python3 ../../../tools/uart-selftest.py --port /dev/cu.usbserial-XXXX \
     --echo --bytes 64 --rounds 100
   python3 ../../../tools/uart-selftest.py --port /dev/cu.usbserial-XXXX \
     --stream --duration 10
   ```

   GD32 的 TICK 也是 `TICK:<n>,V:<n%100>`；节拍由 SysTimer 1 ms 推进，`every 1s`
   同样是 1000 拍。**未验证 ✗**：本机没有第二块 GD32VF103 真板，这一段的两个档位
   **一次都没在真板上跑过**；离线侧的证据见 `crates/zl/tests/gd32_uart_echo.rs`
   （真 `zl_rt_bare.c` 的 RX 环语义 8 条 ＋ 产物/生成 C 断言）。

## 9 未验证项

- **适配器回环真机**：需人手短接 TX↔RX（工具逻辑已由 PTY 夹具 + 11 条 Rust 断言覆盖）。
- **GD32VF103 真板**：无第二块板/串口；只验证了编译与 `app.bin`（4272 B），
  `--echo --encoding hex-line` 与 `--stream` 均未在真板跑过。
- **AVR 环溢出标记的真机触发**：正常 100 轮从未溢出；`!`/`?` + 计数这条路径
  只做了代码形状断言（`cargo test -p zl-cgen-avr`）+ 正常空环分支的实板回归，
  没有在真板上故意压满 128 B 环。
