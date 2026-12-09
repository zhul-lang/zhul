# zhul/stc-usb-isp —— STC8H8K64U 板载 USB-ISP 烧写探针

把 `zl build` 产出的 `app.hex` 通过 **STC8H8K64U 芯片内置的 USB Bootloader** 写进 Flash：
Mac 上它枚举成一个 HID 设备 `USB-ISP`（`34BF:1001`），**不需要装驱动、不需要 STC-ISP /
AiCube-ISP、不需要串口**。协议逐字段照 `stc8usb.py` v0.2（Stefan Wagner/wagiminator，MIT，
commit 与 SHA-256 见 `SOURCE`），真机 INIT 请求/应答逐字节交叉验证过。

```console
$ zl probe flash blink8051.hex --probe zhul/stc-usb-isp          # 烧
$ zl probe flash blink8051.hex --probe zhul/stc-usb-isp --dry-run # 只打印计划
$ zl probe verify blink8051.hex --probe zhul/stc-usb-isp         # 身份复核（不是读回比对）
$ zl probe reset --probe zhul/stc-usb-isp                        # 发 FF EXIT 让芯片跑
```

## 1 怎么进下载模式（**这一步最容易忘**）

1. 拔掉 USB（和所有供电）；
2. **P3.2 / INT0 接地**；
3. 重新上电，等 Mac 上出现 `USB-ISP`（HID），再松开 P3.2。

出处：STC8H 手册 §5.1.2「硬件 USB 直接 ISP 下载」（PDF p.150 / 印刷 p.128）：
「现在 STC 的带硬件 USB 的 MCU 支持用硬件 USB 下载，因为用的是 USB-HID 通信协议，
不需要安装任何驱动」「等待 STC-ISP 下载软件中自动识别出 STC USB Writer (HID1)」。

`zl` 打开 HID 之前有 **1.5 s 的有界轮询**（每 100 ms 枚举一次），所以刚插上就运行也来得及；
插着但没进下载模式时错误里会写清上面这三步，不会只报一句"失败"。

## 2 支持的能力

| 能力 | 做什么 | 说明 |
| --- | --- | --- |
| `flash` | `00 INIT`（校验芯片 ID = `0xF784`）→ `01 BAUD_SET` + `05 BAUD_CHECK`（参考实现的握手）→ `03` 擦除整片用户 Flash → `32` 第一块 / `02` 后续块 → `FF EXIT` | 每块 ≤128 B；镜像先补 `0xFF` 到 128 B；每块应答必须 `data[0] == 02` |
| `verify` | `00 INIT` 复核芯片身份 + 重算帧计划 | **协议没有读 Flash 的命令** ⇒ `readbackChecked = false` |
| `reset` | `00 INIT` → `FF EXIT` | 让芯片离开下载模式、跑用户程序 |

**没有** `read` / `erase`（单列）：`03` 是整片擦除，已包含在 `flash` 里；这套协议没有读 Flash
的命令（`stc8usb.py` v0.2 的 8 条命令里没有，`stcgal` 也没有）。所以：

- 不把"写命令返回 `02`"说成读回对账；报告里 `readbackChecked = false`、`mismatches` 的语义
  写清是"写应答不符的块数"；
- 问 `read` / `erase` 就是点名 `E9320`（`missing = stc-usb-readback`）。

**没有** `options`：`04` 写选项字节会改时钟/复位脚/加密位，本包**一个字节都不发**，
报告固定 `optionsTouched = false`。要改选项字节请用 STC 官方工具，并明白风险。

## 3 帧与一个真实例子

```text
46 B9 6A 00 07 00 00 71 16                     # INIT（size = 1+6 = 7；parity = 6A+00+07+00 = 0x0071）
46 B9 68 00 3C …(54 B 载荷)… 17 4B 16          # INIT 应答（size = 60；parity = 68+00+3C+Σ = 0x174B）
46 B9 6A 00 0E 01 00 00 00 00 00 00 80 00 F9 16   # BAUD_SET（dummy，8 B data）
46 B9 6A 00 0B 05 00 00 5A A5 01 79 16            # BAUD_CHECK
46 B9 6A 00 0B 03 00 00 5A A5 01 77 16            # ERASE（size = 5+6 = 11；parity = 6A+0B+03+5A+A5 = 0x0177）
46 B9 6A 00 8B 32 00 00 5A A5 …(128 B 代码)…      # WRITE 第一块（size = 133+6 = 139；跨 3 个 64 B 报告）
46 B9 6A 00 07 FF 01 70 16                     # EXIT（size = 7；parity = 6A+00+07+FF = 0x0170）
```

> 上面几个短帧的字节是**手算并逐条核过**的（INIT 与 EXIT 在 `crates/zl-stc-usb/src/lib.rs`
> 的单元测试里有固定向量）；写帧的 parity 依赖 128 B 代码，这里省略。报告里 `frameHex` 给
> **每一帧的完整十六进制**（主机与芯片方向都贴），`rawRequest` / `rawResponse` 是整段。

HID 报告 64 B，短帧补 `00`；128 B 写块的帧本体是 141 B ⇒ 拆成 `64 + 64 + 13`（第三个报告后面
补 51 个 `00`）。设备侧按帧里的 `size` 字段重组 —— 这条在真板上跑通了。

## 4 `--dry-run` 的报告形状（节选）

```json
{
  "ok": true,
  "result": {
    "dryRun": true,
    "protocol": "stc-usb",
    "backend": "usb-hid",
    "vid": "0x34BF",
    "pid": "0x1001",
    "hidReportSize": 64,
    "pageSize": 128,
    "imageBytes": 79,
    "bytes": 128,
    "chunks": 1,
    "addr": "0x0000",
    "optionsTouched": false,
    "readbackChecked": false,
    "verifiedOnHardware": false,
    "plan": "usb-hid 34BF:1001（HID 64 B 报告）→ 00 INIT 识别（校验芯片 ID）→ 01 BAUD_SET + 05 BAUD_CHECK（参考实现的握手）→ 03 擦除整片用户 Flash → 1 块 WRITE（每块 ≤128 B，共 128 B：镜像 79 B + 补 FF 49 B）@0x0000 → FF EXIT 让芯片运行；共 6 帧 / 8 个 HID 报告",
    "framePlan": ["init：帧 9 B / HID 报告 1 个 / 校验和 0071 / 开头 46 B9 6A 00 07 00 00 71…", "…"]
  }
}
```

`--dry-run` **不打开 USB**：没有板子、没进下载模式也能成功。

## 5 失败与恢复（**不会变砖**）

Bootloader 在芯片的**系统 ROM** 里，主机侧任何失败都只是"这次没写进去"：

- 中途失败时本后端**不发 `EXIT`**（让芯片留在 ISP 里，可以立刻重来）；
- 拔掉 USB → **P3.2 接地 + 重新上电** → 重新进 ISP；
- 芯片 ID 不是 `0xF784` ⇒ 点名 `E9321` + `reason=chip-id-mismatch`，**一个字节都没写**；
- 应答不是 `46 B9 68` / 校验和错 / 超时 / NACK ⇒ 各自 `reason`（`framing` / `checksum` /
  `timeout` / `unexpected-byte`），原始请求与应答都在报告里。

## 6 边界（如实写）

- **只服务 STC8H8K64U**（`0xF784`）：参考实现表里另外 4 个型号没验证过，不套用。
- **没有逐字节读回**：协议没有读 Flash 的命令。
- **`OPTIONS 0x04` 不发**：布局照参考实现入库并加了断言，真机未验证（这是故意的）。
- **`BAUD_SET` / `BAUD_CHECK` 会发**：真机上省掉它们 `ERASE` 收不到应答（`docs/15` §S69）。
- **只有 macOS**：IOKit IOHID；Linux/Windows 的 HID 路径没做（按纪律不引第三方 crate）。
- **LED 是这块板的事实**：用户实测板载 LED = **P3.4，低电平点亮**（拉高灭、拉低亮）。
  `blink8051` 与 `blink_uart8051` 都点 P3.4；若换板/换脚，改示例里的 `LED_PORT` / `LED_BIT`
  即可。烧写成功与否的判据仍是报告里的每帧应答与芯片 ID（`0xF784`），不是"灯亮没亮"。
