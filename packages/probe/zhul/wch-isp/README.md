# zhul/wch-isp —— WCH 的 ISP 串口烧写探针

把 `zl build` 产出的 `app.bin` 通过**芯片自带的 BootLoader**（WCH ISP 协议）写进 WCH 芯片
（已接的两颗：**CH592F** 与 **CH32V003F4P6**）。**不需要任何 host 工具**（不用 WCHISPTool、不用 wchisp）：帧是我们自己发的，
逐字段照 `ch32-rs/wchisp` 的原文（入库副本 + URL/ref/SHA-256 见 `SOURCE`），
并有**第二份独立实现**（`COKPOWEHEU/wch-isp`）与 CH55xtool 交叉核对同一组字段。

```console
$ zl probe flash app.bin --probe zhul/wch-isp --port /dev/cu.usbserial-XXXX
$ zl probe verify app.bin --probe zhul/wch-isp --port /dev/cu.usbserial-XXXX
$ zl probe reset --probe zhul/wch-isp --port /dev/cu.usbserial-XXXX
$ zl probe read 0 32 --probe zhul/wch-isp --port /dev/cu.usbserial-XXXX   # 只读 DataFlash
$ zl probe erase --probe zhul/wch-isp --port /dev/cu.usbserial-XXXX       # 整片 CodeFlash
```

先加 `--dry-run`：只打印计划，**连串口都不打开**，硬件不在也能成功。

## 1 怎么进下载模式（**这一节按型号，别搞反**）

**进法是每型号事实**，所以下面分两颗写。`zl` 的 `--dry-run` 计划与 `E9322`（`reason =
download-mode`）的提示里的这几句**逐字来自芯片包的 `[boot.wch-isp] activation`** —— 一颗芯片
不会有另一颗的步骤。

### 1.1 CH592F（CH59x 家族）

事实来源：WCH 官方《CH592EVT Evaluation Board Manual》§4（原文逐条见 `SOURCE` §2）：

1. **先把 PB22 接地**（评估板上就是**按住 `DOWNLOAD` 键**）——**这一步芯片不要上电**；
2. **再给板子上电**（或按 `RST`/PB23 复位）；
3. **松开**（PB22 悬空）—— 芯片就停在 BootLoader 里了；
4. 串口下载：串口线接 **PA9(TX)** / **PA8(RX)** 并共地，**115200 8N1**；
   `--port` 指对设备（`zl probe list --format json` 的 `result.serialPorts` 是候选）。

> 注意顺序：是**先按住再上电**，不是"上电之后按一下"。

### 1.2 CH32V003F4P6（CH32V00x 家族，`chip_id 0x30` / `device_type 0x21`）

**这颗没有下载引脚 —— 没有任何「把某个脚接地再上电」的进法。** 两句原文：

- WCH 官方《CH32V00x Evaluation Board Reference》V1.3 §3.3 p.7：「The tool is only used for IAP
  upgrade, the IAP program is cured in BOOT, **users can use the tool to realize IAP upgrade by
  executing jump to BOOT in the user area**」；
- `ch32-rs/wchisp` README「CH32V00x Notes」：「**ISP bootloader entry cannot be controlled via
  external pin state at reset.** Instead, user application code must instruct device to enter the
  bootloader via setting `FLASH_STATR.MODE` flag and performing a software reset」。

所以两条路（芯片包里 `activation` 写的就是这两条）：

1. **用户区代码主动跳**：置 `FLASH_STATR.MODE = 1`（RM V1.6 §16.3.4 p.173：`1` = 软件复位后进
   BOOT 区），然后软复位 —— 之后芯片停在 BootLoader 里；
2. **冷上电**：断电再上电，由用户选项字 `USER.START_MODE` 决定从 BOOT 区还是用户区起
   （RM V1.6 §16.5 p.180）——**能不能等到握手窗口，取决于这颗的选项字状态**（见 §5 的实测）。

接线与串口（两颗都一样要共地）：CH32V003 = **USART1 `PD5`(TX)** / **`PD6`(RX)**、**115200 8N1**
（官方评估板说明书 §3.3 p.7「only support serial port download (PD5, PD6)」）。

## 2 能力（`spec/probes.md` §6.9）

| 能力 | 做什么 | 结果字段 |
| --- | --- | --- |
| `flash` | `ISP_KEY` → `ERASE` → 逐块 `PROGRAM`（56 B/块，末块补到 8 的倍数）→ **收尾空写** | `written` / `chunks` / `padded` / `eraseSectors` / `xorKeyChecksum` / `frames` / `mismatches` |
| `verify` | `ISP_KEY` → 逐块 `VERIFY`（**比对在芯片里做**） | `verifyMethod = "wch-isp-chip-verify"` / `readbackChecked = false` / `mismatches` |
| `reset` | `ISP_END reason=1`（复位并跑用户程序） | `reset = "run"` |
| `read` | `DATA_READ` —— **只读 DataFlash**（区域偏移，0 起算；一次 ≤ 58 字节） | `region = "data-flash"` / `bytes` |
| `erase` | `ERASE`，整片 CodeFlash（扇区数 = `flash_len / 1024`，下限 8） | `erased` / `eraseSectors` |

**没有** `halt` / `run` / `step` / `regs` / `bp` / `debug` / `write`（ISP 下载协议没有调试通道，
也没有任意写内存的命令）⇒ 问就是点名 `E9308`，**不静默换动作**。

## 3 两条**如实标注**的边界

1. **CodeFlash 读不回来**：这套协议里唯一的读命令 `DATA_READ (0xAB)` 读的是 **DataFlash**，
   **没有**读 CodeFlash 的命令 ⇒ `verify` 是**芯片内部比对**（逐块 56 字节，芯片回状态字），
   报告里 `verifyMethod = "wch-isp-chip-verify"`、`readbackChecked = false` 写清楚，
   **不假装**"读回逐字节对账"（那是 STM32 / ESP32-C3 两条线才有的能力）。
2. **内置 USB 下载没做**：CH592 还能走内置 USB（WCH 自有的 vendor USB 设备，
   VID `0x4348`/`0x1A86` ＋ PID `0x55E0`），那要引 libusb 一类的新依赖
   （本仓库硬规矩：离线即可构建、不加依赖）⇒ 本后端**只做串口**；问 USB 就点名 `E9320` +
   `missing = "usb-isp"`。`--baud` 非 115200 同样点名（`SET_BAUD` 的帧有断言，
   但"切完重开串口"这条路径**真机未验证**，不静默假装切成功）。

## 4 每型号事实来自芯片包（**不套用别的型号**）

`device_type` / `chip_id` / 进下载模式的条件 / 串口引脚写在芯片包的 `[boot.wch-isp]`：

| 芯片包 | `mcu_type` / `device_type` / `chip_id` | 进下载模式 | 串口 |
| --- | --- | --- | --- |
| `wch/ch592f` | `0x12` / `0x22` / `0x92` | **PB22 接地 → 上电/复位 → 松开**（《CH592EVT Evaluation Board Manual》§4） | UART1 `PA9`(TX)/`PA8`(RX) |
| `wch/ch32v003` | `0x11` / `0x21` / **`0x30`**（CH32V003F4P6） | **没有下载引脚**：用户区 `FLASH_STATR.MODE=1` + 软复位，或冷上电按 `USER.START_MODE`（RM V1.6 §16.3.4／§16.5） | USART1 `PD5`(TX)/`PD6`(RX) |

芯片回的 `chip_id` / `device_type` 对不上 ⇒ **点名拒绝**（`E9322` + `reason = chip-id`），
绝不"试试看"—— CH591 是 `0x91`、CH592 是 `0x92`、CH32V003F4P6 是 `0x30`（同族 F4U6/A4M6/J4M6
是 `0x31/0x32/0x33`），混了就是烧错芯片。**同一段代码不会把一颗的引脚写进另一颗的提示里**：
`--dry-run` 的计划与 `E9321`/`E9322` 的 note 都从芯片包取（`zl-wch-isp` 有一条单测钉住
「CH32V003 的提示里不出现 PB22」）。

## 5 未验证（如实标注）

**真板未验证 —— 本机没有 CH592F 板子**：`PB22 接地进 BootLoader`、串口握手、真烧与读回
都**没有在真机上跑过**。已有的可执行断言在**假串口**上逐字节核协议
（`cargo test -p zl-wch-isp`，17 条）与 CLI 离线路径
（`cargo test -p zl --test ch592f_serial`）。用户把板子插上之后，第一步建议只跑
`zl probe list --format json` 看串口、再跑 `zl probe read 0 16 ... --dry-run`。
