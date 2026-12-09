# GD32VF103 串口引导 探针包（自研后端 · 2026-10-19）

走 GD32VF103 **芯片自带 ROM 引导**（GigaDevice 的 **USART ISP**）把 `app.bin` 写进芯片，
**不需要任何调试探针，也不需要任何厂商工具**（不用 GD32 ISP Console、不用 OpenOCD/J-Link/WCH-Link）。
逐帧依据见 [`SOURCE`](SOURCE) 与 `vendor/`。

**为什么复用 `zhul/stm32-an3155` 的实现**：GD 的 USART ISP 在**帧这一层**与 ST AN3155 同构
（同步 `7F`/`79`、命令码 + 反码、`NACK=0x1F`、XOR 校验和、`31` 写块、`44` 擦除、`21` 跳转 ——
每一条都有 GD 官方原文，逐条对照见 [`SOURCE`](SOURCE) §2.2）⇒ **同一个后端、同一个协议取值
`an3155`、同一份 `crates/zl-probe-core/src/serial_bootloader.rs`**，为 GD 一行特例都没加。
差异只有三处（`SOURCE` §3）：GD 的 `Get` 命令表里**没有** `0x01`/`0x02`、擦除只报 `0x44`、
官方收尾是"BOOT0 拉低 + 复位"。

## 状态

| 项 | 值 |
| --- | --- |
| 后端/协议 | `serial-bootloader` / `an3155`（复用，不新造） |
| 能力 | `flash` `verify` `reset` `erase` `read` `write` |
| **没有**的能力 | `halt` `run` `step` `regs` `bp` `debug` —— ROM 引导没有调试通道，问就是点名 `E9308` |
| 产物 | `.bin`（`zl build` 出的 `app.bin`） |
| 引脚/串口 | **不在本包**：芯片包 `gigadevice/gd32vf103cbt6` 的 `[boot.uart]`（USART0 / PA9(TX) / PA10(RX)） |
| 帧格式 | 8E1（AN027 Table 3-1 p.7 的偶校验 + 含校验位字长） |
| 波特率 | **115200 实测可用**（全链跑过）；AN027 的官方例程用 57600；可接受范围厂商未公开 |
| 页大小 | 1KB / 128 页（UM Rev1.5 §2.2 与 Table 2-1，p.32）—— 按页擦**未实现**，问就是 `E9320` |

## 怎么用

```console
$ # 1) 接线：USB-TTL 的 RX ← 芯片 PA9(USART0_TX)，TX → 芯片 PA10(USART0_RX)，GND 共地
$ # 2) 手动进引导：BOOT0 拉高到 3.3V（BOOT1 保持低）→ 按一下 RESET（步骤见下）
$ # 3) 自查握手（会打印原始收发字节）
$ python3 tools/gd32vf103-enter-boot.py --port /dev/cu.usbserial-1110 --identify
$ # 4) 构建 + 烧写 + 读回对账 + 跳转
$ ./target/debug/zl build --release --rebuild --target zhul/rv32imac \
      --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-gd32vf103cbt6/main.zl
$ zl probe list --format json                      # result.serialPorts 里挑 --port
$ zl probe flash app.bin --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-XXXX --format json
$ zl probe verify app.bin --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-XXXX --format json
$ zl probe reset --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-XXXX --format json
```

### 需要人手的一步：进引导（软件做不到）

**依据**：GD32VF103 User Manual Rev1.5 **§1.4 Table 1-3（p.29）** —— `Boot1=0` 且 `Boot0=1`
⇒ Boot loader；引脚电平在**复位后 CK_SYS 的第 4 个上升沿**采样一次，之后引脚就自由了
（原文 `latched on the 4th rising edge of CK_SYS after a reset`）。

1. 接线：USB-TTL 的 **RX ← 芯片 PA9（USART0_TX）**、**TX → 芯片 PA10（USART0_RX）**、**GND 共地**
   （UM §1.4 p.29：引导可由 USART0 的 PA9/PA10 激活；方向见 Datasheet Table 2-6 印刷 p.30）。
2. **BOOT0 拉高到 3.3V**（板上若是 BOOT 按键就按住），**BOOT1 保持低**（接 GND）。
3. 保持 BOOT0 高，**按一下 RESET**（或断电重上电）；之后 BOOT0 可以松开。
4. 跑 `python3 tools/gd32vf103-enter-boot.py --port <串口>`：收到 `79` 就说明进引导了。

烧完要**让应用跑起来**：把 BOOT0 **拉回低**再复位（AN027 §3.3 第 5 步 p.13 的官方做法），
或者用 `zl probe reset`（它发 `Go 0x08000000`，AN228 §6 p.14 的 JUMP）。

## 每帧都能查

报告里给逐帧字节（`result.frames`），长帧显式截断并写清总字节数：

```json
"result": {
  "protocol": "AN3155",
  "port": "/dev/cu.usbserial-XXXX",
  "frames": ["sync: 7F", "get: 00 FF", "erase-all(extended 0x44): 44 BB FF FF 00",
             "write-memory 0x08000000 256 B: 31 CE 08 00 00 00 08 FF … 共 265 B"],
  "sentBytes": 1234, "receivedBytes": 40, "chipId": null, "protocolVersion": "0x??"
}
```

> `protocol` 字段写的是 `AN3155`：那是**实现在跑的那套帧**（本包逐条对照过 GD 的原文）。
> `chipId` 只在设备真的回了 `Get ID` 时才有值 —— GD 不保证有这条命令（`SOURCE` §2.2），
> 拿不到就是 `null`，不编一个。

## 本机实测（2026-10-19，**全链跑通**）

板子：GD32VF103CBT6，串口 `/dev/cu.usbserial-1110`，**BOOT0 拉高 + RST** 进引导。
原始收发字节（`tools/gd32vf103-enter-boot.py --identify`）：

```text
发 7F        → 收 79                        # 同步成功
发 00 FF     → 收 79 0D 30 00 01 02 11 21 31 43 44 63 73 82 92 06 79
                # N=0x0D ⇒ 14 字节：版本 0x30 + 13 条命令
                # 命令表 = 00 01 02 11 21 31 43 44 63 73 82 92 06（0x01/0x02/0x43/0x44 都在）
发 02 FD     → 收 79 01 04 10 79             # PID = 0x0410
发 01 FE     → 收 79 30 00 00 79             # 版本 0x30
```

`zl` 的三步（真输出）：

```console
$ zl probe flash app.bin --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-1110
  ok=true · eraseCommand=extended-erase · written=2436 · sentBytes=2539 · receivedBytes=60
  frames: sync: 7F 7F / get: 00 FF / get-id: 02 FD / get-version: 01 FE /
          erase-all(extended 0x44): 44 BB FF FF 00 / write-memory ×10（9×256 B + 132 B）
$ zl probe verify app.bin --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-1110
  ok=true · bytes=2436 · mismatches=0          # 读回逐字节对账
$ zl probe reset --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-1110
  ok=true · reset=run · frames: go 0x08000000: 21 DE 08 00 00 00 08
  # 之后 7F 与 00 FF 都不再应答 ⇒ 芯片已离开引导、在执行 Flash 里的代码
```

**实测到一条文档里没有的行为**：`0x7F` 在**一次复位周期里只认第一次**。已同步之后，
`7F` 回 `NACK(0x1F)`，或者被当成**命令码的第一个字节**存着等反码（单个 `7F` → 静默；
再发一个 `7F` 凑成一对 → `1F`，之后 `00 FF` 正常）。实现的 `sync()` 把这两种都判成
**已同步**（NACK 是合法应答：`0x7F` 不在它的命令表里，AN228 §3 p.7），并在超时后
补发一个 `0x7F` 冲掉半帧 —— 所以 `zl` 的**每一次调用**（flash / verify / reset）都能用，
不需要每次重新按 BOOT+RST。

## 未验证（如实标注）

* **LED 是否真的在闪**：`blink` 每 100 ms 翻转 PA1，但**没有人眼确认** ⇒ 只写到
  "CPU 已离开引导、在执行 Flash 里的代码"，**不写"看到灯闪"**。
* 上面那条"`0x7F` 只认一次"与 13 条命令表**只有实测支撑、没有手册原文**（厂商没公开这颗的
  USART ISP 逐帧文档）——出处是实测，已写进 `SOURCE` §5 与芯片包 `[boot.uart]` 的 source。
* `8E1` 仍是 AN027 例程的参数（不是这颗手册原话），但**实测可用**。
* 按页擦除未实现（`erase --addr/--len` ⇒ `E9320`）。
