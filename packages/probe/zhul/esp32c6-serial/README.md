# zhul/esp32c6-serial

ESP32-C6 的串口烧写探针（**外置 USB-TTL / CH343** 那种板子）。

```sh
zl flash app.espimage.bin --probe zhul/esp32c6-serial --port /dev/cu.usbmodem5CCD0033801
```

* 后端 `serial-bootloader`、协议 `esp-rom`（与 `zhul/esp32c3-serial` **同一份实现**）。
* 与 C3 探针的差别只有两处数据：`interface = "uart"`（不是芯片内置 USB Serial/JTAG）；
  复位序列走 esptool 的 **`ClassicReset`**（`reset.py:86-99`：DTR→IO0、RTS→EN），
  不是 USB-JTAG 那一套（`reset.py:110-131`）。
* 每型号事实（烧写偏移 `0x10000`、魔数 `0x2CE0806F`、`chip_id = 13`）来自芯片包
  `espressif/esp32c6` 的 `[boot.esp-rom]`；分区表的偏移/条目来自同包的 `[boot.idf]`；
  拿不到就点名 `E9320`，不套用别的型号。
* **缺省只写应用分区**：`0x0` 的二级引导与 `0x8000` 的分区表是出厂固件，本探针不碰。

## 能力（`capabilities = ["flash", "verify", "reset", "read"]`）

| 能力 | 做什么 |
| --- | --- |
| `flash` | 进下载模式 → 认芯片 → `SPI_ATTACH` → `FLASH_BEGIN/FLASH_DATA/FLASH_END` → 重进下载模式 → `READ_FLASH_SLOW` 读回逐字节对账 |
| `verify` | 只读回、逐字节比对（不写） |
| `reset` | `FLASH_BEGIN size=0` + `FLASH_END` 参数 1（跑用户代码）+ RTS 硬复位 |
| `read` | `--addr` + `--len` 从 Flash dump 字节（`result.bytes` 十六进制）。**换分区表之前先备份 `0x8000` 就靠它** |

## 连分区表一起烧（`--partition-table <bin|auto>`，2026-10-21）

```sh
# 按芯片包 [boot.idf.partition.*] 现场打包：factory 0x1E0000 + zb_storage 0x1F0000
zl flash app.espimage.bin --probe zhul/esp32c6-serial \
  --port /dev/cu.usbmodem5CCD0033801 --partition-table auto

# 先备份出厂表（0x8000 那一格），坏了好原样写回
zl probe read --probe zhul/esp32c6-serial --port /dev/cu.usbmodem5CCD0033801 \
  --addr 0x8000 --len 0x1000 --format json > pt.json
```

顺序：**分区表 @0x8000（写完读回对账）→ 另起一次下载会话 → 应用（写完读回对账）**。
"另起会话"是实测逼出来的：同一个会话里第二次 `FLASH_BEGIN` 会被 ROM 回 `status = 0xFF 0xFF`
（见 `spec/probes.md` §6.8）。

**这块板子的上限**：出厂二级引导自报 `SPI Flash Size : 2MB`，所以分区表里任何分区的结束
地址都不能超过 `0x200000`（引导日志与分区表 dump 的原文见芯片包 `SOURCE` 的 §6.1）。
器件本身是 16 MiB（板级包实测）—— 想用满得换一份 16 MB 的二级引导，本仓库不收录。

实测（2026-10-20 起，本机 ESP32-C6 rev v0.2 + CH343）：单烧应用 10 步全 ok、
`written=131120`、读回 `mismatches=0`；带分区表 14 步全 ok（`partitionTableMismatches=0`、
`mismatches=0`），复位后串口原文见 `examples/ble-advertise-c6/README.md`。逐条出处见 `SOURCE`。
