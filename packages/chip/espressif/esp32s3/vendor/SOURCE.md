# Xtensa LX7 / ESP32-S3 官方资料（入库副本）

| 文件 | 字节 | SHA-256 | 用途 |
| --- | --- | --- | --- |
| `ESP32-S3-TRM.pdf` | 15 215 232 | `4484bf8a69035ec42a731c58c64ada6fbd1f1618c5559409f134d9ea083f444f` | Technical Reference Manual：寄存器 / 内存映射 / IO_MUX / UART / RMT |
| `ESP32-S3-Datasheet.pdf` | 1 098 115 | `2d5a7cb7fd559d8d972bd88db32669c0196d23f22d7afaafb0f63d099b589a3f` | 引脚 / 容量 / 电气；**第 1/3/4 页**已有带页码的事实（见下）|
| `ESP32-S3-Image-Format.md` | 4 964 | —（网页文本）| esptool 官方文档抓取的**镜像格式** |
| `ESP32-S3-WROOM-1-Datasheet.pdf` | 1 280 501 | `27d71971da07c280c6068d08c74720d1a25b8f20cf8494dc1765bdd28d40d435` | **模组数据手册**：**p.3** 的型号表给出 `N16R8 = Flash 16 MB (Quad SPI) + PSRAM 8 MB (Octal SPI)` ✓ |
| `esptool-targets-esp32s3.py` | 13 996 | `0bd890760cf847410985915c384423772df8f8a473d0d4bf6ae9b5a21d542082` | **esptool 的 S3 目标定义**：`IMAGE_CHIP_ID = 9`(L17)、`IROM_MAP 0x4200_0000~0x4400_0000`(L27-28)、`DROM_MAP 0x3C00_0000~0x3E00_0000`(L29-30)、`BOOTLOADER_FLASH_OFFSET = 0x0`(L44)、**`UF2_FAMILY_ID = 0xC47E5767`**(L124) |

## 已摘出的事实（带页码，可直接用）

| 事实 | 值 | 出处 |
| --- | --- | --- |
| 核 | Xtensa 32-bit **LX7 双核** | Datasheet **第 1 页**、**第 3 页** |
| GPIO | **45 个**（其中 **4 个 strapping**）| Datasheet **第 1 页**、**第 4 页** |
| ROM / SRAM | **384 KB / 512 KB**（RTC SRAM 16 KB）| Datasheet **第 4 页** |
| eFuse | 4096 bit（用户 1792 bit）| Datasheet **第 4 页** |
| 外设 | 3×UART、2×I²C、2×I²S、LCD、DVP、2×SPI | Datasheet **第 4 页** |
| 主频 | **240 MHz** | Datasheet **第 3 页** |
| 封装 | QFN56 7×7 mm | Datasheet **第 1 页** |

> **还缺（要 TRM 逐章摘，属后续批次）**：内存映射（`flash_origin`/`ram_origin`/`rom_origin`）、
> 寄存器地址、IO_MUX 引脚矩阵、UART/RMT 寄存器、中断号、S3 的 `IMAGE_CHIP_ID`（esptool 文档里应为 0x0009，落地时核）。
> ⇒ 这些是 `packages/chip/espressif/esp32s3` 的**前置**（本批已先把文档备好，包本身待下一批建）。
