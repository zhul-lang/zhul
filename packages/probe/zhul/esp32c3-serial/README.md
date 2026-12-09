# `zhul/esp32c3-serial` —— ESP32-C3 的 ROM 串口烧写探针

**一句话**：把 `zl build` 产出的 `app.espimage.bin` 通过 **ESP32-C3 芯片自带 ROM 里的下载
协议**写进 Flash —— 一根 USB-C 线（芯片内置 **USB Serial/JTAG**，macOS **免驱**），
**不需要 `esptool`、不需要任何 host 工具、不需要调试探针**。

```console
$ zl build examples/blink/main.zl --release --target zhul/rv32imc   # 产出 app.espimage.bin
$ zl probe flash target/zl-build/<…>/app.espimage.bin \
      --probe zhul/esp32c3-serial --port /dev/tty.usbmodem3101
$ zl probe verify target/zl-build/<…>/app.espimage.bin \
      --probe zhul/esp32c3-serial --port /dev/tty.usbmodem3101     # 读回逐字节对账
$ zl probe reset --probe zhul/esp32c3-serial --port /dev/tty.usbmodem3101   # 硬复位（跑起来）
```

`--port` 的候选口见 `zl probe list --format json` 的 `result.serialPorts`。

## 这块探针做什么、不做什么

| 能力 | 做什么 | 用的是哪条 ROM 命令 |
| --- | --- | --- |
| `flash` | 进下载模式 → 擦除这段 → 逐块写 → 结束（**不跳转**） | `FLASH_BEGIN 0x02` / `FLASH_DATA 0x03` / `FLASH_END 0x04` |
| `verify` | 用 ROM 的**慢速读 Flash** 把刚写的字节读回来**逐字节比对** | `READ_FLASH_SLOW 0x0E`（≤64 B/次） |
| `reset` | 硬复位（RTS 脉冲） | —— |

**不声明** `erase` / `read` / `write` / `halt` / `run` / `step` / `regs` / `bp` / `debug`：
前三个要靠**厂商 flasher stub**（ROM 的整片擦除命令是 stub 专属，
`vendor/esptool-loader.py:240-241` 的 "Some commands supported by stub only"），后面几个
ROM 下载协议**根本没有**调试通道 ⇒ 问就是点名 `E9308`，**不静默换动作**。

## 进下载模式（自动化 + 手动兜底）

- **自动**：按 `esptool/reset.py` 的 `USBJTAGSerialReset`（`vendor/esptool-reset.py:110-131`）
  发 DTR/RTS 序列（`RTS=0,DTR=0` → `DTR=1` → `RTS=1` → `RTS=0,DTR=0`，中间各 100 ms），
  然后 `SYNC`（最多 7 轮 × 5 次，有界重试）。
- **手动兜底**（自动失败时错误提示里会写这一条）：**按住板上的 `BOOT` 不放 → 点一下 `RST` →
  松开 `BOOT`**（合宙官方 wiki 与 ESP-IDF 文档的步骤），然后立刻重跑命令。
  macOS 上还有一个常见坑：端口被别的程序占着（Luatools / `idf.py monitor` / 串口助手）⇒ 先关掉它。
- **`reset` 之后可能仍停在下载模式**：esptool 的文档写明走 USB Serial/JTAG 时这个复位只触发
  **核复位**、不会重新采样 boot 拉脚（`vendor/esptool-troubleshooting.html` 的
  "Leaving Download Mode in USB-Serial/JTAG Mode"）。若板子没跑起来，**按一下板上的 `RST`/EN
  键或重新插拔**即可。

## 每型号的硬件事实在哪

**不在本包**：烧写偏移、芯片识别魔数、`chip_id`、走不走内置 USB Serial/JTAG，全在**芯片包**
`packages/chip/espressif/esp32c3/chip.toml` 的 `[boot.esp-rom]` 里（来源是同一份 esptool 原文）。
`zl` 拿不到那一段就点名 `E9320` + `missing = boot.esp-rom` —— **绝不套用别的型号**
（同样地，芯片报的魔数/`chip_id` 与芯片包声明的不一致 ⇒ `reason = chip-id`，不继续烧）。

**Flash 器件容量**是**板级**事实（ESP32-C3 裸片里没有 Flash）⇒ 写在板级包的 `[flash] len`
（见 `packages/board/air2m/core_esp32c3`）；拿不到就不放行写入范围（`E9304`，**不跳过**）。

## 事实出处

逐条见同目录 [`SOURCE`](SOURCE)：`espressif/esptool@v4.8.1`（commit `8567885f…`）的六份原文
**入库**在 `vendor/`（URL + ref + SHA-256 全记），加上 Espressif 的两份官方文档。
实现 `crates/zl-esp-rom/src/lib.rs` 的**每个常量/函数**上方都标了"文件 + 行"。

## 未验证（如实标注）

- **"烧完复位真的跑起我们的 app" 未验证** ✗ —— 我们的应用镜像**缺少引导链**
  （`spec/packages.md` §4.5 的三层表：镜像格式 ✅ / 烧写偏移 ✅ / 板上启动 ❌）。
  本机实测到的是"**写进去的字节读回来逐字节相同**"。
