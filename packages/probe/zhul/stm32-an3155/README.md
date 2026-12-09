# STM32 串口引导 探针包（自研后端 · R4）

走 STM32 **芯片自带的 ROM 串口引导**（ST **AN3155**），**不需要任何调试探针** ——
只要一根 USB-TTL 与 BOOT0 跳线。协议逐帧依据见 [`SOURCE`](SOURCE) 与 `vendor/an3155.md`。

## 状态

**已实现**（`backend = "serial-bootloader"`，实现 `crates/zl-probe-core/src/serial_bootloader.rs`）：

| 项 | 值 |
| --- | --- |
| 能力 | `flash` `verify` `reset` `erase` `read` `write` |
| **没有**的能力 | `halt` `run` `step` `regs` `bp` `debug` —— ROM 引导没有调试通道，问就是点名 `E9308`（不静默换动作） |
| 产物 | `.bin`（ROM 引导按字节写；地址来自芯片包 `flash_origin` 或 `--addr`） |
| 引脚/串口 | **不在本包**：见芯片包的 `[boot.uart]`（STM32F103C8T6 = USART1 / PA9(TX) / PA10(RX)） |
| 波特率 | 1200…115200（AN3155 §2 p.6 的实测上下限）；`--baud` 不给就是 115200 |

## 怎么用

```console
$ # 1) 接线：USB-TTL 的 RX ← 芯片 PA9(TX)，TX → 芯片 PA10(RX)，共地（AN2606 Table 45 p.116）
$ # 2) BOOT0=1（BOOT1=0）后复位，芯片进 ROM 引导（AN2606 Table 2 Pattern 1 p.34）
$ zl probe list --format json                 # 看 result.serialPorts 挑 --port
$ zl flash app.bin --probe zhul/stm32-an3155 --port /dev/cu.usbserial-XXXX --format json
$ zl probe verify app.bin --probe zhul/stm32-an3155 --port /dev/cu.usbserial-XXXX --format json
$ zl probe reset --probe zhul/stm32-an3155 --port /dev/cu.usbserial-XXXX --format json   # Go：跳到应用
```

* `flash` **只擦写、不跳转**（`spec/probes.md` §8 对 `flash` 与 `reset` 的分工）；
  想让板子立刻跑起来就接着 `zl probe reset` —— 本后端会 `Go` 到应用基址（`0x08000000`）。
* 默认**整片擦除**（`Erase 0x43` 的 `FF 00 FF`，或设备认 `Extended Erase 0x44` 时用它）。
  `erase --addr/--len`（按页擦）**未实现**：页号要页大小，那是数据手册事实、芯片包没声明 ⇒
  点名 `E9320`，不猜 1 KB。
* `--port` 是唯一指定串口的方式；`--serial` 对串口设备不适用（会提示一句）。
* `--chip` 不改变引导条件：那是芯片包的 `[boot.uart]` 事实（不套用别的型号）。

## 每帧都能查

报告里给逐帧字节，方便"协议也是我们自己的"这件事可对账：

```json
"result": {
  "protocol": "AN3155",
  "port": "/dev/cu.usbserial-XXXX",
  "frames": ["sync: 7F", "get: 00 FF", "get-id: 02 FD", "get-version: 01 FE",
             "erase-all(0x43): 43 BC FF 00 FF",
             "write-memory 0x08000000 256 B: 31 CE 08 00 00 00 08 FF … 共 265 B"],
  "sentBytes": 1234, "receivedBytes": 40, "chipId": "0x0410", "protocolVersion": "0x22"
}
```

长帧**显式截断**（有 `…` 与总字节数），不发一张假的短帧。逐字节断言的数值证据在
`crates/zl-probe-core/src/serial_bootloader.rs` 的测试里（`cargo test -p zl-probe-core`）。

## 未验证（如实标注）

* **真板未验证：缺 USB-TTL**。本机没有 USB-TTL 适配器，也没有把 BOOT0 拉高的接线；
  `tools/probe-serial-check.sh` 是插上之后一键复跑的验收脚本，现在它只打印
  「未验证：缺 USB-TTL」并列出将要执行的命令（不假装跑过）。
* 克隆版 ST-Link **没有虚拟串口**（VCP）—— 别指望用 ST-Link 顶替 USB-TTL（克隆 ST-Link V2
  只有 SWD/JTAG 引脚，没有 CDC-ACM 串口）。
* 只在本机能枚举串口（macOS）；Linux 上 `available_ports` 走 libudev，而本包为不引入
  系统库依赖**关掉了**该特性 ⇒ 那里 `result.serialPorts` 可能是空表（`--port` 照样能用）。
