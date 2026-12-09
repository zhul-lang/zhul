# zhul/avr-stk500 —— AVR 的 STK500 v1 串口烧写探针

把 `zl build` 产出的 `app.bin` 通过 **AVR 上已经烧好的 Optiboot**（STK500 **v1** 协议）写进
ATmega328P（Arduino UNO 的主控）。**不需要任何 host 工具**：不用 `avrdude`、不用 `avr-gcc`、
不用 `avr-objcopy`——帧是我们自己拼、应答（`0x14` / `0x10`）是我们自己逐字节核的。

```console
$ zl probe flash  app.bin --probe zhul/avr-stk500 --port /dev/cu.usbmodem14101
$ zl probe verify app.bin --probe zhul/avr-stk500 --port /dev/cu.usbmodem14101
$ zl probe reset           --probe zhul/avr-stk500 --port /dev/cu.usbmodem14101
$ zl probe erase           --probe zhul/avr-stk500 --port /dev/cu.usbmodem14101
$ zl probe read 0x0000 128 --probe zhul/avr-stk500 --port /dev/cu.usbmodem14101
```

先加 `--dry-run`：只打印计划（端口 / 波特率 / 页大小 / 页数 / 地址 / 补几个 `0xFF`），
**连串口都不打开**，硬件不在也能成功。

## 1 怎么进引导（**Optiboot 的画风与 STM32 / WCH 都不一样**）

AVR 没有"把某个脚拉高再复位"的进法：**Optiboot 是复位后自己等一会儿**。

1. 给板子**复位**（按 `RESET` 键，或让 USB 串口的 **DTR** 拉低经 100 nF 进 `RESET`）；
2. 复位后 **约 1 秒**内，Optiboot 在串口上等 `GET_SYNC`（`0x30 0x20`）；
3. 这段时间里发 `30 20` 就进引导；超时它直接跳用户程序（`LEAVE_PROGMODE` 也是立刻跳）；

串口：**115200 8N1**，接 **PD1(TXD)**（主机 RX）/ **PD0(RXD)**（主机 TX），共地。
上面这几句**逐字来自芯片包的 `[boot.stk500] activation`**（`microchip/atmega328p`）——
不是这个包写死的，也不套用别的 AVR 型号。

> 拿不到资料时的如实说明：**AVR061**（STK500 v1 的官方协议原文）在 Microchip 的几条路径上
> 都回 **403**（见 `SOURCE` §3）⇒ 帧形状的依据是**两份互相独立的实现**（avrdude 宿主侧 +
> Optiboot 设备侧）逐字段对上，而不是"凭记忆"。Microchip 现在公开的 `doc2591.pdf` 是
> **AVR068 = v2**，帧完全不同（`0x1B` + 序号 + 长度 + 载荷 + CRC），**不拿来当 v1 的依据**。

## 2 支持的能力

| 能力 | 线上做什么 | 报告里如实写什么 |
| --- | --- | --- |
| `flash` | `GET_SYNC` → `ENTER_PROGMODE` → `CHIP_ERASE` → 每页 `LOAD_ADDRESS` + `PROG_PAGE` → `LEAVE_PROGMODE` | `pages` / `padded` / `frames`（逐帧字节账） |
| `verify` | `GET_SYNC` → `ENTER_PROGMODE` → 每页 `LOAD_ADDRESS` + `READ_PAGE` → **逐字节读回比对** | `verifyMethod = "stk500-readback"`、`readbackChecked = true`、`mismatches` |
| `reset` | `LEAVE_PROGMODE`（Optiboot 收到就跳用户程序） | — |
| `erase` | `CHIP_ERASE`（**整片**：v1 没有"按页擦"） | 给 `--addr/--len` 就点名 `E9320` |
| `read` | `LOAD_ADDRESS` + `READ_PAGE`，按 `--addr/--len` 切片 | `data`（十六进制） |

**没有** `halt` / `run` / `step` / `regs` / `bp` / `debug` / `write`：串口引导协议没有调试
通道，也没有"任意写内存"的命令 —— 问就是 `E9308`，**不静默换动作**。

## 3 帧长什么样（一页 128 B 的烧写，全部字节都可查）

| 帧 | 线上字节 |
| --- | --- |
| `GET_SYNC` | `30 20` → `14 10` |
| `ENTER_PROGMODE` | `50 20` → `14 10` |
| `CHIP_ERASE` | `52 20` → `14 10` |
| `LOAD_ADDRESS` 0x0080 | `55 40 00 20` → `14 10`（**字地址** = 0x0040，低字节在前） |
| `PROG_PAGE` 2 B | `64 00 02 46 AA BB 20` → `14 10`（长度**大端**，`46` = `'F'` = Flash） |
| `READ_PAGE` 4 B | `74 00 04 46 20` → `14 11 22 33 44 10` |
| `LEAVE_PROGMODE` | `51 20` → `14 10` |

出处（逐条文件 + 行号）：`crates/zl-probe/src/avr_stk500.rs` 的模块头，以及本目录
`vendor/` 的入库副本（`SOURCE` 有逐文件 SHA-256）。**同一组字节**另有第二份独立实现
（Optiboot 设备侧）对上 —— 见 `SOURCE` §4 的对照表。

## 4 事实从哪来（三条分工，与本仓库其它串口线一样）

| 事实 | 在哪 |
| --- | --- |
| 帧格式 / 命令码 / 应答 | 本包 + `crates/zl-probe/src/avr_stk500.rs`（`SOURCE` §1） |
| **每型号**页大小 / Flash 起始 / 波特率 / 引脚 / 签名 | 芯片包 `microchip/atmega328p` 的 `[boot.stk500]`（拿不到就 `E9320` + `missing = boot.stk500`） |
| 进引导的操作步骤 | 芯片包 `[boot.stk500] activation`（`--dry-run` 与 `E9321` 的提示逐字引用） |

## 5 真板实测（2026-10-20，Arduino UNO，`/dev/cu.usbserial-1110`）

| 动作 | 线上原始字节（发 → 收） | 结果 |
| --- | --- | --- |
| `GET_SYNC` ×4 | `30 20` → 前三次**无应答**，第四次 `14 10` | 通（DTR 复位把板子按进了引导窗口） |
| `READ_SIGN` | `75 20` → `14 1E 95 0F 10` | 签名 = 芯片包的 `0x1E950F` |
| `ENTER_PROGMODE` | `50 20` → `14 10` | 通 |
| `CHIP_ERASE` | `52 20` → `14 10` | 通 |
| `LOAD_ADDRESS` ×4 | `55 00 00 20` / `55 40 00 20` / `55 80 00 20` / `55 C0 00 20` → 各 `14 10` | 字地址 0/0x40/0x80/0xC0 |
| `PROG_PAGE` ×4 | `64 00 80 46 <128 B> 20` → 各 `14 10` | 442 B 写完，83 ms |
| `LEAVE_PROGMODE` | `51 20` → `14 10` | 跳用户程序 |
| `READ_PAGE` ×4（verify） | `74 00 80 46 20` → `14 <128 B> 10` | **mismatches = 0** |

烧完后程序真的在跑：USART0（115200 8N1）每秒一行 `UNO-ALIVE\r\n`，
实测相邻两行间隔 **0.9984 s**（= 100 次溢出 × 156 tick × 64 µs，与后端算出的基准周期一致）；
D13（PB5）的 0.5 s 翻转由同一个 Timer0 中断里的第二个软件计数器驱动。

**仍未验证的**：

- **D13 的可见闪烁**：**2026-10-20 用户目视确认**（烧写/读回之后每 0.5 s 翻转一次）。
  在此之前本仓库的自动化只证明"那一支代码在跑"（串口那一路每秒一行）；现在这条是
  **用户实测**口径，不是机器采集，`docs/19` §3.2 同口径登记；
- **AVR061 原文拿不到**（403）⇒ v1 的帧形状靠两份独立实现交叉核对（见上）；
- **本后端只写应用区**：引导程序（Optiboot）是板子上已经有的；用 ISP/高压编程器换引导程序
  不在本后端的能力里（问就 `E9308`）。
